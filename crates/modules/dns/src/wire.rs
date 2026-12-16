//! DNS2 response semantics and the A-only Tangerine resolver used by FlyEnv.
//! Each listener owns its resolver. Requests run inside the caller's task, so
//! stopping that listener drops outstanding requests and their private cache.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use flyenv_core::download::{network, read_bounded};
use flyenv_shared::{Error, Result};
use hickory_proto::{
    op::{Edns, Message, MessageType, OpCode, Query, ResponseCode},
    rr::{
        DNSClass, Name, RData, Record, RecordType,
        rdata::{A, opt::EdnsOption},
    },
};
use reqwest::{Client, Url};
use std::{
    collections::HashMap,
    net::{Ipv4Addr, Ipv6Addr},
    sync::Mutex,
    time::{Duration, Instant},
};

type Rows = Vec<(Ipv4Addr, u32)>;

pub(super) struct Question(Message);

impl Question {
    pub(super) fn parse(packet: &[u8]) -> Option<Self> {
        let request = Message::from_vec(packet).ok()?;
        if request.message_type() != MessageType::Query
            || request.op_code() != OpCode::Query
            || request.truncated()
            || request.query()?.name().is_root()
        {
            return None;
        }
        Some(Self(request))
    }

    pub(super) fn name(&self) -> String {
        self.0.queries()[0]
            .name()
            .to_ascii()
            .trim_end_matches('.')
            .to_owned()
    }

    pub(super) fn reply(&self, rows: &[(Ipv4Addr, u32)]) -> Option<Vec<u8>> {
        let name = self.0.query()?.name();
        let mut response = Message::new();
        response
            .set_message_type(MessageType::Response)
            .set_id(self.0.id())
            .set_op_code(self.0.op_code())
            .set_recursion_desired(self.0.recursion_desired())
            .add_queries(self.0.queries().iter().cloned());
        for &(ip, ttl) in rows {
            response.add_answer(Record::from_rdata(name.clone(), ttl, RData::A(A(ip))));
        }
        response.to_vec().ok()
    }
}

fn endpoint(server: &str) -> Result<Url> {
    let invalid = || Error::new("config", "resolveServer requires a DNS server address");
    let server = server.trim();
    if server.is_empty()
        || server.contains(['/', '\\', '?', '#', '@'])
        || server.contains(char::is_whitespace)
    {
        return Err(invalid());
    }
    let host = match server.parse::<Ipv6Addr>() {
        Ok(ip) => format!("[{ip}]"),
        Err(_) => server.to_owned(),
    };
    Url::parse(&format!("https://{host}/dns-query")).map_err(|_| invalid())
}

// dohdec sends ID 0, RD and EDNS with a 4096-byte payload and 128-byte padding.
fn encode(name: &Name) -> Option<String> {
    let mut packet = Message::new();
    let mut edns = Edns::new();
    edns.set_max_payload(4096);
    packet
        .set_id(0)
        .set_recursion_desired(true)
        .add_query(Query::query(name.clone(), RecordType::A))
        .set_edns(edns);
    let size = packet.to_vec().ok()?.len() + 4;
    let padding = size.next_multiple_of(128) - size;
    packet
        .extensions_mut()
        .as_mut()?
        .options_mut()
        .insert(EdnsOption::Unknown(12, vec![0; padding]));
    Some(URL_SAFE_NO_PAD.encode(packet.to_vec().ok()?))
}

struct Answer {
    rows: Rows,
    received: Instant,
    lifetime: u32,
}

impl Answer {
    fn decode(packet: &[u8], name: &Name) -> Option<Self> {
        let reply = Message::from_vec(packet).ok()?;
        let query = reply.query()?;
        if reply.message_type() != MessageType::Response
            || reply.id() != 0
            || reply.op_code() != OpCode::Query
            || query.name() != name
            || query.query_type() != RecordType::A
            || query.query_class() != DNSClass::IN
            || reply.response_code() != ResponseCode::NoError
        {
            return None;
        }
        let rows = reply
            .answers()
            .iter()
            .filter_map(|r| match r.data() {
                RData::A(A(ip)) if r.dns_class() == DNSClass::IN => Some((*ip, r.ttl())),
                _ => None,
            })
            .collect();
        // CNAMEs can expire before the address they point at.
        let lifetime = match reply.answers().iter().map(Record::ttl).min() {
            _ if reply.truncated() => 0,
            Some(n @ 0..=86_400) => n,
            _ => 300,
        };
        Some(Self {
            rows,
            received: Instant::now(),
            lifetime,
        })
    }

    fn remaining(&self, now: Instant) -> Option<Rows> {
        let age = now.saturating_duration_since(self.received);
        let seconds = (age.as_secs_f64() + 0.5) as u32;
        if seconds >= self.lifetime {
            return None;
        }
        Some(
            self.rows
                .iter()
                .map(|&(ip, ttl)| (ip, ttl.saturating_sub(seconds)))
                .collect(),
        )
    }
}

pub(super) struct Upstream {
    client: Client,
    servers: Mutex<Vec<Url>>,
    cache: Mutex<HashMap<Name, Answer>>,
}

impl Upstream {
    pub(super) fn new(servers: &[String]) -> Result<Self> {
        let mut urls = Vec::new();
        for server in servers {
            let url = endpoint(server)?;
            if !urls.contains(&url) {
                urls.push(url);
            }
        }
        if urls.is_empty() {
            urls.extend([endpoint("1.1.1.1")?, endpoint("1.0.0.1")?]);
        }
        let client = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(network)?;
        Ok(Self {
            client,
            servers: Mutex::new(urls),
            cache: Mutex::default(),
        })
    }

    pub(super) async fn resolve(&self, name: &str) -> Rows {
        let Ok(mut name) = Name::from_ascii(name) else {
            return Vec::new();
        };
        name.set_fqdn(true);
        let key = name.to_lowercase();
        if let Ok(cache) = self.cache.lock()
            && let Some(rows) = cache
                .get(&key)
                .and_then(|entry| entry.remaining(Instant::now()))
        {
            return rows;
        }
        let Some(encoded) = encode(&name) else {
            return Vec::new();
        };
        let Some(packet) = self.fetch(&encoded).await else {
            return Vec::new();
        };
        let Some(answer) = Answer::decode(&packet, &name) else {
            return Vec::new();
        };
        if answer.lifetime == 0 {
            return answer.rows;
        }
        let rows = answer.rows.clone();
        if let Ok(mut cache) = self.cache.lock() {
            // Keep long-running instances bounded even with one-off queries.
            if cache.len() >= 4096 {
                cache.retain(|_, a| a.received.elapsed().as_secs() < u64::from(a.lifetime));
            }
            if cache.len() < 4096 {
                cache.insert(key, answer);
            }
        }
        rows
    }

    async fn fetch(&self, encoded: &str) -> Option<Vec<u8>> {
        const MIME: &str = "application/dns-message";
        let servers = self.servers.lock().ok()?.clone();
        for server in servers {
            let mut url = server.clone();
            url.query_pairs_mut().append_pair("dns", encoded);
            let mut rotate = false;
            for seconds in [5, 10, 20, 40] {
                let result = self
                    .client
                    .get(url.clone())
                    .timeout(Duration::from_secs(seconds))
                    .header("Accept", MIME)
                    .header("Content-Type", MIME)
                    .send()
                    .await;
                match result {
                    Ok(response) if response.status().is_success() => {
                        if let Ok(packet) = read_bounded(
                            response,
                            65_535,
                            Error::new("dns", "DNS message too large"),
                        )
                        .await
                        {
                            return Some(packet);
                        }
                        rotate = true;
                    }
                    Ok(response) => {
                        let status = response.status().as_u16();
                        rotate |= status >= 429;
                        if !matches!(
                            status,
                            408 | 413 | 429 | 500 | 502 | 503 | 504 | 521 | 522 | 524
                        ) {
                            break;
                        }
                    }
                    Err(e) if e.is_connect() || e.is_timeout() => continue,
                    Err(_) => break,
                }
            }
            if rotate
                && let Ok(mut order) = self.servers.lock()
                && let Some(index) = order.iter().position(|url| url == &server)
            {
                order[index..].rotate_left(1);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(name: &str, id: u16, kind: RecordType) -> Question {
        let mut msg = Message::new();
        msg.set_id(id)
            .set_recursion_desired(true)
            .add_query(Query::query(Name::from_ascii(name).unwrap(), kind));
        Question::parse(&msg.to_vec().unwrap()).unwrap()
    }

    #[test]
    fn response_echoes_question_and_only_supplies_in_a_records() {
        let request = query("FlyEnv.test.", 987, RecordType::AAAA);
        assert_eq!(request.name(), "FlyEnv.test");
        let ip = Ipv4Addr::new(192, 0, 2, 7);
        let bytes = request.reply(&[(ip, 60)]).unwrap();
        let reply = Message::from_vec(&bytes).unwrap();
        assert_eq!(reply.message_type(), MessageType::Response);
        assert_eq!(reply.id(), 987);
        assert!(reply.recursion_desired());
        assert!(!reply.recursion_available());
        assert_eq!(reply.queries(), request.0.queries());
        assert_eq!(reply.answers()[0].data(), &RData::A(A(ip)));
        assert_eq!(reply.answers()[0].ttl(), 60);
        assert_eq!(reply.answers()[0].dns_class(), DNSClass::IN);
        assert!(Question::parse(&bytes).is_none());
        assert!(Question::parse(&[0; 12]).is_none());
        assert!(Question::parse(&[0u8; 3]).is_none());
        let empty = Message::from_vec(&request.reply(&[]).unwrap()).unwrap();
        assert!(empty.answers().is_empty());
    }

    #[test]
    fn doh_query_has_tangerine_defaults() {
        let name = Name::from_ascii("app.test.").unwrap();
        let encoded = encode(&name).unwrap();
        assert!(!encoded.contains(['+', '/', '=']));
        let bytes = URL_SAFE_NO_PAD.decode(encoded).unwrap();
        assert_eq!(bytes.len() % 128, 0);
        let request = Message::from_vec(&bytes).unwrap();
        assert_eq!(request.id(), 0);
        assert!(request.recursion_desired());
        assert_eq!(request.max_payload(), 4096);
        assert_eq!(request.query().unwrap().query_type(), RecordType::A);
        assert_eq!(request.query().unwrap().name(), &name);
    }

    #[test]
    fn ttl_decrements_each_record_and_expires_at_the_shortest() {
        let name = Name::from_ascii("app.test.").unwrap();
        let request = query("APP.test", 0, RecordType::A);
        let rows = [(Ipv4Addr::LOCALHOST, 20), (Ipv4Addr::new(192, 0, 2, 53), 5)];
        let bytes = request.reply(&rows).unwrap();
        let entry = Answer::decode(&bytes, &name).unwrap();
        assert_eq!(entry.lifetime, 5);
        assert_eq!(
            entry.remaining(entry.received + Duration::from_secs(2)),
            Some(vec![(rows[0].0, 18), (rows[1].0, 3)])
        );
        assert!(
            entry
                .remaining(entry.received + Duration::from_secs(5))
                .is_none()
        );
        assert!(Answer::decode(&bytes, &Name::from_ascii("other.test.").unwrap()).is_none());
        let long = request.reply(&[(Ipv4Addr::LOCALHOST, 86_401)]).unwrap();
        assert_eq!(Answer::decode(&long, &name).unwrap().lifetime, 300);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cache_is_scoped_to_the_listener_and_key_is_case_insensitive() {
        let resolver = Upstream::new(&[]).unwrap();
        assert_eq!(resolver.servers.lock().unwrap().len(), 2);
        // A cache miss during this test must never contact a public resolver.
        resolver.servers.lock().unwrap().clear();
        let other = Upstream::new(&["127.0.0.1:8443".into(), "127.0.0.1:8443".into()]).unwrap();
        assert_eq!(other.servers.lock().unwrap().len(), 1);
        assert_eq!(endpoint("::1").unwrap().as_str(), "https://[::1]/dns-query");
        assert!(endpoint("user@127.0.0.1").is_err());
        assert!(endpoint("localhost/path").is_err());
        let rows = vec![(Ipv4Addr::LOCALHOST, 60)];
        resolver.cache.lock().unwrap().insert(
            Name::from_ascii("app.test.").unwrap(),
            Answer {
                rows: rows.clone(),
                received: Instant::now(),
                lifetime: 60,
            },
        );
        assert!(other.cache.lock().unwrap().is_empty());
        assert_eq!(resolver.resolve("APP.test").await, rows);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn truncated_body_retries_then_switches_resolver() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let first = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let second = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let url = |listener: &TcpListener| {
            Url::parse(&format!(
                "http://{}/dns-query",
                listener.local_addr().unwrap()
            ))
            .unwrap()
        };
        let fallback = url(&second);
        // Keep transport failures local, with no system proxy or TLS dependency.
        let resolver = Upstream {
            client: Client::builder().no_proxy().build().unwrap(),
            servers: Mutex::new(vec![url(&first), fallback.clone()]),
            cache: Mutex::default(),
        };
        let worker = std::thread::spawn(move || {
            for (listener, body) in [
                (&first, "x"),
                (&first, "x"),
                (&first, "x"),
                (&first, "x"),
                (&second, "ok"),
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut buf = [0; 4096];
                let n = stream.read(&mut buf).unwrap();
                assert!(buf[..n].starts_with(b"GET /dns-query?dns=fixture "));
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 2\r\n\r\n{body}"
                )
                .unwrap();
            }
        });
        let bytes = tokio::time::timeout(Duration::from_secs(5), resolver.fetch("fixture"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(bytes, b"ok");
        worker.join().unwrap();
        assert_eq!(resolver.servers.lock().unwrap()[0], fallback);
    }
}
