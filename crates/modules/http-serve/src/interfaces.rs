use nix::{ifaddrs::getifaddrs, net::if_::InterfaceFlags};
use std::net::Ipv4Addr;

pub fn published_urls(port: u16) -> Vec<String> {
    let interfaces = getifaddrs().into_iter().flatten().filter_map(|interface| {
        if interface.flags.contains(InterfaceFlags::IFF_LOOPBACK) {
            return None;
        }
        let address = interface.address?.as_sockaddr_in()?.ip();
        Some((interface.interface_name, address))
    });
    urls(port, interfaces)
}

fn urls(port: u16, interfaces: impl IntoIterator<Item = (String, Ipv4Addr)>) -> Vec<String> {
    let mut addresses = interfaces
        .into_iter()
        .map(|(name, ip)| (is_virtual(&name), ip))
        .collect::<Vec<_>>();
    addresses.sort_by_cached_key(|&(virtual_device, ip)| {
        (virtual_device, std::cmp::Reverse(priority(ip)))
    });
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

fn is_virtual(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    [
        "vmnet",
        "vmware",
        "virtualbox",
        "vboxnet",
        "wsl",
        "hv-",
        "v ethernet",
        "docker",
        "br-",
        "veth",
        "lo",
        "pseudo",
    ]
    .into_iter()
    .any(|prefix| name.starts_with(prefix))
        || [
            "eth", "tun", "tap", "ppp", "utun", "gif", "stf", "anpi", "llw", "awdl", "bridge",
        ]
        .into_iter()
        .any(|prefix| {
            name.strip_prefix(prefix).is_some_and(|suffix| {
                !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
            })
        })
}

fn priority(ip: Ipv4Addr) -> u8 {
    match ip.octets() {
        [192, 168, ..] => 100,
        [10, ..] => 90,
        [172, 16..=31, ..] => 80,
        [172, ..] => 20,
        [100, 64..=127, ..] => 30,
        [169, 254, ..] => 10,
        [127, ..] => 0,
        _ => 50,
    }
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
