struct IpV4 {
    address: String,
}

struct IpV6 {
    address: String,
}

enum IpAddr {
    V4(IpV4),
    V6(IpV6),
}

fn main() {
    let ip_v4_address = IpV4 {
        address: String::from("127.0.0.1"),
    };

    let ip_v6_address = IpV6 {
        address: String::from("::1"),
    };

    let ip_v4 = IpAddr::V4(ip_v4_address);

    let ip_v6 = IpAddr::V6(ip_v6_address);
}
