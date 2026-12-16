use flyenv_platform::interfaces;
use std::net::Ipv4Addr;
pub fn published_urls(port: u16) -> Vec<String> {
    links(port, interfaces::sorted())
}
#[cfg(test)]
fn urls(port: u16, values: impl IntoIterator<Item = (String, Ipv4Addr)>) -> Vec<String> {
    links(port, interfaces::order(values))
}
fn links(port: u16, addresses: Vec<(bool, Ipv4Addr)>) -> Vec<String> {
    let physical = addresses
        .iter()
        .take_while(|(virtual_device, _)| !virtual_device)
        .count();
    let mut links = vec![format!("http://localhost:{port}/")];
    for (_, ip) in addresses.into_iter().take(physical.max(1)) {
        let url = format!("http://{ip}:{port}/");
        if !links.contains(&url) {
            links.push(url);
        }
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
        assert_eq!(urls(8271, []), ["http://localhost:8271/"]);
    }
}
