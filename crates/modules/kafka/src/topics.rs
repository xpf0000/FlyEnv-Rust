use super::*;
use serde::Deserialize;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Target {
    pub bin: PathBuf,
    pub java_home: PathBuf,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Create {
    bin: PathBuf,
    java_home: PathBuf,
    name: String,
    partitions: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Delete {
    bin: PathBuf,
    java_home: PathBuf,
    name: String,
}

fn bootstrap(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|l| l.starts_with("advertised.listeners="))
        .and_then(|l| l.split_once("PLAINTEXT://"))
        .map(|(_, server)| {
            server
                .split(|c: char| c == ',' || c.is_whitespace())
                .next()
                .unwrap_or("")
        })
        .filter(|v| !v.is_empty())
        .unwrap_or("127.0.0.1:9092")
}
fn reachable(server: &str) -> Result<()> {
    let error = || Error::new("brokerUnavailable", server);
    let (host, raw) = server.rsplit_once(':').unwrap_or(("", server));
    let port = raw
        .parse::<u16>()
        .ok()
        .filter(|p| *p > 0)
        .ok_or_else(error)?;
    let host = if host.is_empty() {
        "127.0.0.1"
    } else {
        host.trim_start_matches('[').trim_end_matches(']')
    };
    let end = Instant::now() + Duration::from_secs(3);
    let addresses = (host, port).to_socket_addrs().map_err(|_| error())?;
    for addr in addresses {
        if TcpStream::connect_timeout(&addr, end.saturating_duration_since(Instant::now())).is_ok()
        {
            return Ok(());
        }
    }
    Err(error())
}
fn topic(name: &str) -> Result<&str> {
    let name = name.trim();
    if !(1..=200).contains(&name.len())
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(Error::new("invalidTopicName", "Invalid Kafka topic name"));
    }
    Ok(name)
}
impl KafkaModule {
    fn topics(&self, bin: &Path, java: &Path, args: &[&str]) -> Result<String> {
        let _op = lock(&self.operation)?;
        let text = {
            let _file = lock(&self.files)?;
            let path = self.instance(bin, false)?.config;
            if path.is_symlink() || path.try_exists()? {
                flyenv_core::files::checked_private_file(&path, &self.owner.path)?;
                flyenv_core::files::read_config(&path, &self.owner.path)?.text
            } else {
                String::new()
            }
        };
        let address = bootstrap(&text);
        reachable(address)?;
        if self.java_for_launch(bin)? != java {
            return Err(Error::new("java", "Kafka Java binding changed"));
        }
        self.check_distribution(bin)?;
        let mut cmd = service::java_command(bin, &bin.with_file_name("kafka-topics.sh"), java)?;
        let (out, _) = service::execute(
            cmd.args(["--bootstrap-server", address]).args(args),
            "topics",
        )?;
        Ok(out)
    }
    pub(super) fn topic_operations(&self) -> Vec<ModuleOperation<'_>> {
        vec![
            ModuleOperation::new("fetchTopics", |a: Target| {
                let out = self.topics(&a.bin, &a.java_home, &["--list"])?;
                let mut rows = out
                    .lines()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                rows.sort_by_cached_key(|s| s.to_ascii_lowercase());
                Ok(rows)
            }),
            ModuleOperation::new("createTopic", |a: Create| {
                let name = topic(&a.name)?;
                if !(1..=100).contains(&a.partitions) {
                    return Err(Error::new(
                        "invalidTopicPartitions",
                        "Expected 1–100 partitions",
                    ));
                }
                self.topics(
                    &a.bin,
                    &a.java_home,
                    &[
                        "--create",
                        "--topic",
                        name,
                        "--partitions",
                        &a.partitions.to_string(),
                        "--replication-factor",
                        "1",
                    ],
                )?;
                Ok(true)
            }),
            ModuleOperation::new("deleteTopic", |a: Delete| {
                self.topics(
                    &a.bin,
                    &a.java_home,
                    &["--delete", "--topic", topic(&a.name)?],
                )?;
                Ok(true)
            }),
        ]
    }
}
#[test]
fn first_listener_and_topic_boundary() {
    assert_eq!(
        bootstrap(
            " advertised.listeners=SSL://aa:111,PLAINTEXT://localhost:1234,SSL://zz:5678\nadvertised.listeners=PLAINTEXT://host:1"
        ),
        "localhost:1234"
    );
    assert_eq!(
        bootstrap("listeners=PLAINTEXT://example:1"),
        "127.0.0.1:9092"
    );
    assert!(reachable("localhost:0").is_err());
    assert_eq!(topic("  a-b.c_1 ").unwrap(), "a-b.c_1");
    assert!(topic(&"a".repeat(200)).is_ok());
    for invalid in ["", "a/b", "a b", "a$", "中", &"b".repeat(201)] {
        assert!(topic(invalid).is_err())
    }
}
