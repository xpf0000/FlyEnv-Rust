//! CloudflareTunnel.ts at c39c72d, CFP10–11. The caller owns account serialization.
//! Each attempt re-reads remote state. Completed writes survive failure or cancellation.
use super::{Rule, Zone};
use base64::{Engine, engine::general_purpose::STANDARD};
use flyenv_core::download::{read_bounded, request_io};
use flyenv_shared::{Error, Result};
use md5::{Digest, Md5};
use rand::{TryRngCore, rngs::OsRng};
use reqwest::{
    Client, Method,
    header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue},
};
use serde_json::{Value, json};
use std::time::Duration;

pub(super) struct Remote {
    pub name: String,
    pub id: String,
    pub token: String,
}

fn invalid() -> Error {
    Error::new("cloudflare_response", "Invalid Cloudflare API response")
}

pub(super) fn validate_id(id: &str) -> Result<()> {
    if !(1..=63).contains(&id.len())
        || id.starts_with('-')
        || id.ends_with('-')
        || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(Error::new("cloudflare_id", "Invalid Cloudflare identifier"));
    }
    Ok(())
}

fn domain(name: &str) -> Result<()> {
    if name.len() > 253 || name.split('.').any(|label| validate_id(label).is_err()) {
        return Err(Error::new("cloudflare_domain", "Invalid Cloudflare domain"));
    }
    Ok(())
}

pub(super) fn validate_rule(rule: &Rule) -> Result<()> {
    validate_id(&rule.zone_id)?;
    domain(&format!("{}.{}", rule.subdomain, rule.zone_name))?;
    let local = &rule.local_service;
    let bad = || Error::new("cloudflare_service", "Invalid local service address");
    if local.is_empty()
        || local.ends_with(':')
        || !local
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b))
    {
        return Err(bad());
    }
    let url = reqwest::Url::parse(&format!("http://{local}")).map_err(|_| bad())?;
    if url.port() == Some(0) {
        return Err(bad());
    }
    if let Some(host) = url.domain() {
        domain(host).map_err(|_| bad())?;
    }
    Ok(())
}

fn credential(s: &str) -> Result<&str> {
    if s.is_empty() || s.len() > 16384 || !s.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(Error::new("cloudflare_token", "Invalid Cloudflare token"));
    }
    Ok(s)
}

trait Transport {
    async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value>;
}

struct Api {
    client: Client,
    auth: HeaderValue,
}

impl Api {
    fn new(token: &str) -> Result<Self> {
        let mut auth = HeaderValue::from_str(&format!("Bearer {}", credential(token)?))
            .map_err(|_| invalid())?;
        auth.set_sensitive(true);
        // download::client follows redirects. Authenticated requests must stay at this origin.
        let client = Client::builder()
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(12))
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| Error::new("network", "Cannot initialize Cloudflare client"))?;
        Ok(Self { client, auth })
    }
}

fn decode(bytes: &[u8]) -> Result<Value> {
    let mut envelope: Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
    if envelope["success"] != true {
        return Err(Error::new(
            "cloudflare_api",
            "Cloudflare rejected the request",
        ));
    }
    envelope
        .get_mut("result")
        .filter(|v| !v.is_null())
        .map(Value::take)
        .ok_or_else(invalid)
}

impl Transport for Api {
    async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value> {
        let mut request = self
            .client
            .request(
                method,
                format!("https://api.cloudflare.com/client/v4{path}"),
            )
            .header(AUTHORIZATION, self.auth.clone())
            .header(CONTENT_TYPE, "application/json");
        if let Some(value) = body {
            request = request.body(value.to_string());
        }
        let response = request
            .send()
            .await
            .map_err(|_| Error::new("network", "Cloudflare request failed"))?;
        if !response.status().is_success() {
            return Err(Error::new(
                "cloudflare_api",
                format!("Cloudflare HTTP {}", response.status().as_u16()),
            ));
        }
        let bytes = read_bounded(response, 4 * 1024 * 1024, invalid())
            .await
            .map_err(|_| invalid())?;
        decode(&bytes)
    }
}

fn field<'a>(row: &'a Value, key: &str) -> Result<&'a str> {
    row.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(invalid)
}

fn identifier(row: &Value) -> Result<&str> {
    let id = field(row, "id")?;
    validate_id(id)?;
    Ok(id)
}

pub(super) fn zones(token: &str) -> Result<Vec<Zone>> {
    request_io(async { zones_with(&Api::new(token)?).await })
}

async fn zones_with(api: &impl Transport) -> Result<Vec<Zone>> {
    let result = api.call(Method::GET, "/zones", None).await?;
    result
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|zone| {
            let name = field(zone, "name")?;
            domain(name)?;
            let account = &zone["account"];
            Ok(Zone {
                id: identifier(zone)?.into(),
                name: name.into(),
                account_id: identifier(account)?.into(),
                account_name: field(account, "name")?.into(),
            })
        })
        .collect()
}

pub(super) fn tunnel_name(token: &str) -> Result<String> {
    // Historical lookup key only, never used as a secret.
    let hash = Md5::digest(credential(token)?.as_bytes());
    let name = format!(
        "FlyEnv-Tunnel-{:012x}",
        u64::from_be_bytes([0, 0, hash[0], hash[1], hash[2], hash[3], hash[4], hash[5]])
    );
    Ok(name)
}

pub(super) fn prepare(
    token: &str,
    account: &str,
    rules: &[Rule],
    remaining: Duration,
) -> Result<Remote> {
    request_io(async {
        tokio::time::timeout(remaining, async {
            let api = Api::new(token)?;
            let remote = fetch_with(&api, token, account).await?;
            sync_with(&api, account, &remote.id, rules).await?;
            Ok(remote)
        })
        .await
        .map_err(|_| super::actions::timeout())?
    })
}

pub(super) fn fetch(token: &str, account: &str) -> Result<Remote> {
    request_io(async { fetch_with(&Api::new(token)?, token, account).await })
}

async fn fetch_with(api: &impl Transport, token: &str, account: &str) -> Result<Remote> {
    validate_id(account)?;
    let name = tunnel_name(token)?;
    let base = format!("/accounts/{account}/cfd_tunnel");
    let list = api
        .call(
            Method::GET,
            &format!("{base}?name={name}&is_deleted=false"),
            None,
        )
        .await?;
    let (id, token) = if let Some(row) = list.as_array().ok_or_else(invalid)?.first() {
        let id = identifier(row)?;
        let value = api
            .call(Method::GET, &format!("{base}/{id}/token"), None)
            .await?;
        (
            id.to_owned(),
            credential(value.as_str().ok_or_else(invalid)?)?.to_owned(),
        )
    } else {
        let mut secret = [0u8; 32];
        OsRng
            .try_fill_bytes(&mut secret)
            .map_err(|_| Error::new("cloudflare_secret", "Cannot generate tunnel secret"))?;
        let row=api.call(Method::POST,&base,Some(json!({"name":name,"tunnel_secret":STANDARD.encode(secret),"config_src":"cloudflare"}))).await?;
        (
            identifier(&row)?.to_owned(),
            credential(field(&row, "token")?)?.to_owned(),
        )
    };
    Ok(Remote { name, id, token })
}

async fn sync_with(
    api: &impl Transport,
    account: &str,
    tunnel_id: &str,
    rules: &[Rule],
) -> Result<()> {
    validate_id(account)?;
    validate_id(tunnel_id)?;
    if rules.is_empty() {
        return Err(Error::new("cloudflare_rules", "Missing tunnel rules"));
    }
    rules.iter().try_for_each(validate_rule)?;
    let target = format!("{tunnel_id}.cfargotunnel.com");
    let mut ingress = Vec::with_capacity(rules.len() + 1);
    for rule in rules {
        let hostname = format!("{}.{}", rule.subdomain, rule.zone_name);
        let protocol = if rule.protocol == "https" {
            "https"
        } else {
            "http"
        };
        ingress.push(json!({"hostname":hostname,"service":format!("{protocol}://{}",rule.local_service),"originRequest":{"httpHostHeader":rule.local_service}}));
        let base = format!("/zones/{}/dns_records", rule.zone_id);
        let records = api
            .call(
                Method::GET,
                &format!("{base}?name={hostname}&type=CNAME"),
                None,
            )
            .await?;
        let (method, path) = match records.as_array().ok_or_else(invalid)?.first() {
            Some(record) if field(record, "content")? == target => continue,
            Some(record) => (Method::PUT, format!("{base}/{}", identifier(record)?)),
            None => (Method::POST, base),
        };
        let body = json!({"type":"CNAME","name":rule.subdomain,"content":target,"proxied":true});
        api.call(method, &path, Some(body)).await?;
    }
    ingress.push(json!({"service":"http_status:404"}));
    api.call(
        Method::PUT,
        &format!("/accounts/{account}/cfd_tunnel/{tunnel_id}/configurations"),
        Some(json!({"config":{"ingress":ingress}})),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, collections::VecDeque};

    #[derive(Default)]
    struct Fake {
        replies: RefCell<VecDeque<Result<Value>>>,
        calls: RefCell<Vec<(Method, String, Option<Value>)>>,
    }

    impl Fake {
        fn replies(values: impl IntoIterator<Item = Value>) -> Self {
            Self {
                replies: RefCell::new(values.into_iter().map(Ok).collect()),
                ..Self::default()
            }
        }
    }

    impl Transport for Fake {
        async fn call(&self, method: Method, path: &str, body: Option<Value>) -> Result<Value> {
            self.calls
                .borrow_mut()
                .push((method, path.to_owned(), body));
            self.replies
                .borrow_mut()
                .pop_front()
                .expect("unexpected API call")
        }
    }

    #[test]
    fn zones_and_existing_tunnel() -> Result<()> {
        let api = Fake::replies([
            json!([{"id":"z","name":"example.org","account":{"id":"a","name":"Account"}}]),
            json!([{"id":"first"},{"id":"other"}]),
            json!("opaque"),
        ]);
        let zones = request_io(zones_with(&api))?;
        assert_eq!(zones[0].account_name, "Account");
        assert_eq!(zones[0].account_id, "a");
        assert_eq!(zones[0].id, "z");
        assert_eq!(zones[0].name, "example.org");
        let found = request_io(fetch_with(&api, "abc", "a"))?;
        assert_eq!(found.id, "first");
        assert_eq!(found.name, "FlyEnv-Tunnel-900150983cd2");
        assert!(found.token == "opaque");
        assert_eq!(
            *api.calls.borrow(),
            vec![
                (Method::GET, "/zones".into(), None),
                (
                    Method::GET,
                    "/accounts/a/cfd_tunnel?name=FlyEnv-Tunnel-900150983cd2&is_deleted=false"
                        .into(),
                    None
                ),
                (
                    Method::GET,
                    "/accounts/a/cfd_tunnel/first/token".into(),
                    None
                ),
            ]
        );
        Ok(())
    }

    #[test]
    fn creation_requires_confirmed_absence_and_retry_rediscovers_remote() -> Result<()> {
        for bad in [json!({}), json!([{}]), json!([{"id":"../escape"}])] {
            let api = Fake::replies([bad]);
            assert!(request_io(fetch_with(&api, "abc", "a")).is_err());
        }
        let api = Fake::replies([json!([])]);
        api.replies.borrow_mut().extend([
            Err(Error::new("network", "Timeout")),
            Ok(json!([{"id":"new"}])),
            Ok(json!("retrieved")),
        ]);
        assert!(request_io(fetch_with(&api, "abc", "a")).is_err());
        let found = request_io(fetch_with(&api, "abc", "a"))?;
        assert_eq!(found.id, "new");
        let calls = api.calls.borrow();
        assert_eq!(calls[0], calls[2]);
        let (method, path, body) = &calls[1];
        assert_eq!(*method, Method::POST);
        assert_eq!(path, "/accounts/a/cfd_tunnel");
        let body = body.as_ref().unwrap();
        assert_eq!(body["name"], found.name);
        assert_eq!(body["config_src"], "cloudflare");
        assert_eq!(
            STANDARD
                .decode(field(body, "tunnel_secret")?)
                .unwrap()
                .len(),
            32
        );
        let api = Fake::replies([json!([]), json!({"id":"new","token":"created"})]);
        assert!(request_io(fetch_with(&api, "abc", "a"))?.token == "created");
        let api = Fake::replies([json!([]), json!({"id":"new"})]);
        assert!(request_io(fetch_with(&api, "abc", "a")).is_err());
        Ok(())
    }

    fn rule(label: &str, protocol: &str) -> Rule {
        Rule {
            id: label.into(),
            zone_id: "z".into(),
            zone_name: "example.org".into(),
            subdomain: label.into(),
            local_service: "localhost:8080".into(),
            protocol: protocol.into(),
        }
    }

    #[test]
    fn cname_skip_update_create_then_single_ingress() -> Result<()> {
        let rules = [rule("one", "https"), rule("two", "http"), rule("three", "")];
        let api = Fake::replies([
            json!([{"content":"t.cfargotunnel.com"}]),
            json!([{"id":"record","content":"old"}]),
            json!({}),
            json!([]),
            json!({}),
            json!({}),
        ]);
        request_io(sync_with(&api, "a", "t", &rules))?;
        let get = |name: &str| {
            (
                Method::GET,
                format!("/zones/z/dns_records?name={name}.example.org&type=CNAME"),
                None,
            )
        };
        let body = |name: &str| {
            Some(json!({"name":name,"content":"t.cfargotunnel.com","type":"CNAME","proxied":true}))
        };
        let ingress = |name: &str, protocol: &str| json!({"hostname":format!("{name}.example.org"),"service":format!("{protocol}://localhost:8080"),"originRequest":{"httpHostHeader":"localhost:8080"}});
        assert_eq!(
            *api.calls.borrow(),
            vec![
                get("one"),
                get("two"),
                (
                    Method::PUT,
                    "/zones/z/dns_records/record".into(),
                    body("two")
                ),
                get("three"),
                (Method::POST, "/zones/z/dns_records".into(), body("three")),
                (
                    Method::PUT,
                    "/accounts/a/cfd_tunnel/t/configurations".into(),
                    Some(
                        json!({"config":{"ingress":[ingress("one","https"),ingress("two","http"),ingress("three","http"),{"service":"http_status:404"}]}})
                    )
                )
            ]
        );
        Ok(())
    }

    #[test]
    fn failure_stops_dependent_writes_and_invalid_input_never_sends() {
        let rules = [
            rule("one", "http"),
            rule("two", "http"),
            rule("three", "http"),
        ];
        let api = Fake::replies([json!([]), json!({}), json!([])]);
        api.replies.borrow_mut().push_back(Err(invalid()));
        assert!(request_io(sync_with(&api, "a", "t", &rules)).is_err());
        assert_eq!(api.calls.borrow().len(), 4);
        let api = Fake::default();
        assert!(request_io(sync_with(&api, "a", "t", &[])).is_err());
        assert!(request_io(sync_with(&api, "a/../b", "t", &rules)).is_err());
        assert!(
            request_io(sync_with(
                &api,
                "a",
                "t",
                &[rule("ok", "http"), rule("invalid&x", "http")]
            ))
            .is_err()
        );
        assert!(request_io(fetch_with(&api, "a\nb", "a")).is_err());
        let error = decode(br#"{"success":false,"errors":[{"message":"sensitive"}],"result":[]}"#)
            .unwrap_err();
        assert!(!error.to_string().contains("sensitive"));
        assert!(decode(br#"{"success":true}"#).is_err());
    }
}
