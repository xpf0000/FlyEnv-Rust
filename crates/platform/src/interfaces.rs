use nix::{ifaddrs::getifaddrs, net::if_::InterfaceFlags};
use std::net::Ipv4Addr;

pub fn addresses() -> Vec<Ipv4Addr> {
    sorted().into_iter().map(|(_, ip)| ip).collect()
}
pub fn sorted() -> Vec<(bool, Ipv4Addr)> {
    order(named_ipv4())
}

pub fn named_ipv4() -> impl Iterator<Item = (String, Ipv4Addr)> {
    getifaddrs().into_iter().flatten().filter_map(|interface| {
        if interface.flags.contains(InterfaceFlags::IFF_LOOPBACK) {
            return None;
        }
        let address = interface.address?.as_sockaddr_in()?.ip();
        Some((interface.interface_name, address))
    })
}
pub fn order(interfaces: impl IntoIterator<Item = (String, Ipv4Addr)>) -> Vec<(bool, Ipv4Addr)> {
    order_with(interfaces, |_| false)
}

pub fn order_with(
    interfaces: impl IntoIterator<Item = (String, Ipv4Addr)>,
    additional_virtual: impl Fn(&str) -> bool,
) -> Vec<(bool, Ipv4Addr)> {
    let mut addresses = interfaces
        .into_iter()
        .map(|(name, ip)| (is_virtual(&name) || additional_virtual(&name), ip))
        .collect::<Vec<_>>();
    addresses.sort_by_cached_key(|&(virtual_device, ip)| {
        (virtual_device, std::cmp::Reverse(priority(ip)))
    });
    addresses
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
