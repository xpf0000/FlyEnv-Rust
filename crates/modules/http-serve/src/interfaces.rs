use flyenv_platform::interfaces;
use std::net::Ipv4Addr;
pub fn published_urls(port: u16) -> Vec<String> {
    urls(port, interfaces::named_ipv4())
}
fn urls(port: u16, values: impl IntoIterator<Item = (String, Ipv4Addr)>) -> Vec<String> {
    // shared/network.ts anchors only eth at the end. A tunnel number
    // can be followed by an adapter suffix.
    let addresses = interfaces::order_with(values, |name| {
        let name = name.to_ascii_lowercase();
        name.starts_with("hyper-v")
            || [
                "tun", "tap", "ppp", "utun", "gif", "stf", "anpi", "llw", "awdl", "bridge",
            ]
            .into_iter()
            .any(|prefix| {
                name.strip_prefix(prefix)
                    .and_then(|suffix| suffix.as_bytes().first())
                    .is_some_and(u8::is_ascii_digit)
            })
    });
    let physical = addresses
        .iter()
        .take_while(|(virtual_device, _)| !virtual_device)
        .count();
    let mut links = vec![format!("http://localhost:{port}/")];
    for (_, ip) in addresses.into_iter().take(physical.max(1)) {
        links.push(format!("http://{ip}:{port}/"));
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_lan_links_as_the_original() {
        let entries = |values: &[(&str, &str)]| -> Vec<_> {
            values
                .iter()
                .map(|(name, ip)| (name.to_string(), ip.parse().unwrap()))
                .collect()
        };
        assert_eq!(
            urls(
                8271,
                entries(&[
                    ("en0", "10.0.0.1"),
                    ("utun1", "192.168.1.1"),
                    ("en2", "192.168.1.2")
                ])
            ),
            [
                "http://localhost:8271/",
                "http://192.168.1.2:8271/",
                "http://10.0.0.1:8271/"
            ]
        );
        assert_eq!(
            urls(
                8271,
                entries(&[("utun1", "10.0.0.1"), ("bridge2", "192.168.1.2")])
            ),
            ["http://localhost:8271/", "http://192.168.1.2:8271/"]
        );
        assert_eq!(
            urls(
                8271,
                entries(&[
                    ("Hyper-V", "192.168.0.1"),
                    ("uTun1extra", "192.168.0.2"),
                    ("eth0alias", "10.0.0.3"),
                    ("en1", "10.0.0.3"),
                ])
            ),
            [
                "http://localhost:8271/",
                "http://10.0.0.3:8271/",
                "http://10.0.0.3:8271/"
            ]
        );
        assert_eq!(urls(8271, []), ["http://localhost:8271/"]);
    }
}
