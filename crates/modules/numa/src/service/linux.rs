//! Mirror Numa/Ports.ts, including background listeners. Invalid configuration
//! belongs to Numa. Discovery never repairs or rewrites a user document.
use flyenv_platform::helper::low_port::port_from_address;
use std::{collections::BTreeSet, fs, io::Read, os::unix::ffi::OsStrExt, path::Path};
use toml_edit::DocumentMut;

pub(super) fn ports(config: &DocumentMut) -> Vec<u16> {
    let mut set = BTreeSet::new();
    let value = |section: &str, key: &str| config.get(section)?.get(key);
    let mut add_addr = |address: &str| {
        if let Some(port) = port_from_address(address, 53) {
            set.insert(port);
        }
    };
    match value("server", "bind_addr") {
        None => add_addr("0.0.0.0:53"),
        Some(item) => {
            if let Some(addr) = item.as_str() {
                add_addr(addr)
            }
            if let Some(list) = item.as_array() {
                for addr in list.iter().filter_map(|item| item.as_str()) {
                    add_addr(addr)
                }
            }
        }
    }
    let mut add = |section, key, default| {
        let port = match value(section, key) {
            None => Some(default),
            Some(item) => item.as_integer().and_then(|n| u16::try_from(n).ok()),
        };
        if let Some(port) = port.filter(|n| *n != 0) {
            set.insert(port);
        }
    };
    let enabled = |section| value(section, "enabled").and_then(|item| item.as_bool());
    add("server", "api_port", 5380);
    if enabled("proxy") != Some(false) {
        add("proxy", "port", 80);
        add("proxy", "tls_port", 443);
    }
    if enabled("dot") != Some(false) {
        add("dot", "port", 853)
    }
    if enabled("mobile") == Some(true) {
        add("mobile", "port", 8765)
    }
    set.into_iter().collect()
}

// Ordinary processes can be inspected by the desktop itself. For a child
// with CAP_NET_BIND_SERVICE, the same check runs inside its own supervisor.
pub(super) fn matches_command(pid: u32, bin: &Path, config: &Path) -> bool {
    let base = Path::new("/proc").join(pid.to_string());
    if !fs::read_link(base.join("exe")).is_ok_and(|exe| exe == bin) {
        return false;
    }
    let Ok(file) = fs::File::open(base.join("cmdline")) else {
        return false;
    };
    let mut expected = bin.as_os_str().as_bytes().to_vec();
    expected.push(0);
    expected.extend(config.as_os_str().as_bytes());
    expected.push(0);
    let mut bytes = Vec::new();
    file.take(expected.len() as u64 + 1)
        .read_to_end(&mut bytes)
        .is_ok()
        && bytes == expected
}

#[test]
fn all_implicit_and_explicit_ports_follow_the_original_configuration() {
    let read = |text: &str| ports(&text.parse().unwrap());
    assert_eq!(read(""), [53, 80, 443, 853, 5380]);
    assert_eq!(
        read(
            r#"
        [server]
        bind_addr = ["[::1]:5353","unix:/tmp/dns","fd:1","127.0.0.1:5353","1234","localhost:6000-6010"]
        api_port=70000
        [proxy]
        enabled=false
        [dot]
        enabled=false
        [mobile]
        enabled=true
    "#
        ),
        [1234, 5353, 6000, 8765]
    );
    assert_eq!(
        read(
            r#"
        [server]
        bind_addr="localhost"
        api_port=54
        [proxy]
        port=0
        tls_port=8443
        [dot]
        port=1853
        [mobile]
        port=11
    "#
        ),
        [53, 54, 1853, 8443]
    );
}
