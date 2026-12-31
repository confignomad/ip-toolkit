//! Tests for logic.rs. Carried over from the Python suite, plus the ASN and
//! OSPF tools. Example addresses are documentation, private or ULA only.

use super::*;

/// The message from a call that should fail.
fn err<T: std::fmt::Debug>(result: Result<T, String>) -> String {
    result.expect_err("should have been an error")
}
fn v6(text: &str) -> Ipv6Addr {
    text.parse().unwrap()
}

// ---- IPv6 Calculator ----
#[test]
fn ipv6_basic() {
    let n = calculate_ipv6("2001:db8::/32").unwrap();
    assert_eq!(compressed(n.network), "2001:db8::");
    assert_eq!(compressed(n.last()), "2001:db8:ffff:ffff:ffff:ffff:ffff:ffff");
    assert_eq!(n.total(), commas(1 << 96));
    assert_eq!(n.compressed(), "2001:db8::/32");
}

#[test]
fn ipv6_host_bits_are_cleared() {
    let n = calculate_ipv6("2001:db8::1234/64").unwrap();
    assert_eq!(n.exploded(), "2001:0db8:0000:0000:0000:0000:0000:0000/64");
}

#[test]
fn ipv6_extreme_prefixes() {
    let all = calculate_ipv6("::/0").unwrap();
    assert_eq!(all.last(), Ipv6Addr::from(u128::MAX));
    assert_eq!(all.total(), "340,282,366,920,938,463,463,374,607,431,768,211,456");
    let one = calculate_ipv6("2001:db8::1/128").unwrap();
    assert_eq!((one.network, one.total()), (one.last(), "1".to_string()));
}

#[test]
fn ipv6_errors() {
    for (text, part) in [
        ("", "Enter an IPv6 address"),
        ("2001:db8::", "Missing prefix"),
        ("192.168.1.0/24", "IPv4 address"),
        ("not-an-address/64", "Invalid IPv6 network"),
        ("2001:db8::/129", "Invalid IPv6 network"),
        ("2001:db8::/+64", "Invalid IPv6 network"),
        ("2001:db8::/64/64", "Invalid IPv6 network"),
    ] {
        assert!(err(calculate_ipv6(text)).contains(part), "{text}");
    }
}

// ---- IPv4 Calculator ----
#[test]
fn ipv4_slash24() {
    let n = calculate_ipv4("192.168.1.0/24").unwrap();
    assert_eq!(n.broadcast.to_string(), "192.168.1.255");
    assert_eq!(n.netmask.to_string(), "255.255.255.0");
    assert_eq!(n.wildcard.to_string(), "0.0.0.255");
    assert_eq!((n.total, n.usable), (256, 254));
    assert_eq!(n.first_host.to_string(), "192.168.1.1");
    assert_eq!(n.last_host.to_string(), "192.168.1.254");
}

#[test]
fn ipv4_slash31_slash32_and_slash0() {
    let p2p = calculate_ipv4("10.0.0.0/31").unwrap();
    assert_eq!((p2p.usable, p2p.last_host.to_string()), (2, "10.0.0.1".into()));
    let host = calculate_ipv4("10.0.0.5/32").unwrap();
    assert_eq!((host.usable, host.first_host.to_string()), (1, "10.0.0.5".into()));
    let all = calculate_ipv4("0.0.0.0/0").unwrap();
    assert_eq!((all.total, all.netmask.to_string()), (1 << 32, "0.0.0.0".into()));
}

#[test]
fn ipv4_accepts_a_netmask_or_wildcard() {
    for text in ["10.1.2.3/255.255.255.0", "10.1.2.3/0.0.0.255"] {
        assert_eq!(calculate_ipv4(text).unwrap().prefix, 24, "{text}");
    }
    assert!(calculate_ipv4("10.1.2.3/255.0.255.0").is_err());
}

#[test]
fn ipv4_errors() {
    for (text, part) in [
        ("", "Enter an IPv4 address"),
        ("192.168.1.1", "Missing prefix"),
        ("2001:db8::/32", "IPv6 address"),
        ("999.1.1.1/24", "Invalid IPv4 network"),
        ("10.0.0.0/33", "Invalid IPv4 network"),
        ("172.31. 16.1/27", "Invalid IPv4 network"),
    ] {
        assert!(err(calculate_ipv4(text)).contains(part), "{text}");
    }
}

#[test]
fn spaces_around_the_slash_are_ignored() {
    for text in ["172.31.16.1 /27", "172.31.16.1/ 27", " 172.31.16.1  /  27 "] {
        assert_eq!(calculate_ipv4(text).unwrap().network.to_string(), "172.31.16.0");
    }
    assert!(calculate_ipv6("2001:db8::1 / 64").is_ok());
    assert_eq!(convert_prefix_length("/ 64").unwrap().prefix, 64);
}

// ---- Random Address Generator ----
#[test]
fn random_addresses_stay_in_range() {
    for (kind, prefix, inside) in [
        (RandomKind::HostInPrefix, "2001:db8:abcd::/48", "2001:db8:abcd::/48"),
        (RandomKind::HostInPrefix, "  ", "2000::/4"),
        (RandomKind::Documentation, "", "2001:db8::/32"),
        (RandomKind::Ula, "", "fd00::/8"),
    ] {
        let net = parse_net6(inside).unwrap();
        let (list, _) = random_addresses(kind, prefix, "50").unwrap();
        assert_eq!(list.len(), 50);
        for a in &list {
            assert_eq!(Net6::new(*a, net.prefix), net);
        }
        assert!(list.iter().any(|a| *a != list[0]), "all the same");
    }
}

#[test]
fn random_errors() {
    let host = RandomKind::HostInPrefix;
    assert!(err(random_addresses(host, "2001:db8::", "")).contains("network with prefix"));
    assert!(err(random_addresses(host, "192.168.1.0/24", "")).contains("Enter an IPv6 network"));
    for count in ["0", "101", "x", "-1"] {
        assert!(err(random_addresses(host, "", count)).contains("How many"));
    }
}

// ---- Prefix Converter ----
#[test]
fn prefix_lengths() {
    for (text, count, subnets) in [
        ("0", power_of_two(128), Some(power_of_two(64))),
        ("48", power_of_two(80), Some("65,536".to_string())),
        ("/64", power_of_two(64), Some("1".to_string())),
        ("128", "1".to_string(), None),
    ] {
        let r = convert_prefix_length(text).unwrap();
        assert_eq!((r.count, r.subnets64), (count, subnets), "{text}");
    }
    let mask = convert_prefix_length("64").unwrap().mask;
    assert_eq!(exploded(mask), "ffff:ffff:ffff:ffff:0000:0000:0000:0000");
    for bad in ["", "abc", "129", "-1", "64.5", "99999999999"] {
        assert!(convert_prefix_length(bad).is_err(), "{bad}");
    }
}

#[test]
fn address_forms() {
    let a = convert_address_form("2001:0db8:0000:0000:0000:0000:0000:0001 /64").unwrap();
    assert_eq!(compressed(a), "2001:db8::1");
    assert_eq!(exploded(a), "2001:0db8:0000:0000:0000:0000:0000:0001");
    assert!(err(convert_address_form("zzz")).contains("Invalid IPv6 address"));
}

#[test]
fn compressed_follows_rfc_5952() {
    for (input, want) in [
        ("::", "::"),
        ("::1", "::1"),
        ("2001:db8:0:1:1:1:1:1", "2001:db8:0:1:1:1:1:1"), // one zero group: no "::"
        ("2001:db8:0:0:1:0:0:1", "2001:db8::1:0:0:1"),    // a tie: the first run
        ("2001:db8:0:0:1:0:0:0", "2001:db8:0:0:1::"),     // the longest run
        ("::ffff:192.168.1.1", "::ffff:c0a8:101"),        // stays hex
    ] {
        assert_eq!(compressed(v6(input)), want);
    }
}

// ---- IPv4 -> Hex and embeddings ----
#[test]
fn ipv4_hex() {
    assert_eq!(hex_colon(parse_ipv4("192.168.1.1").unwrap()), "c0:a8:01:01");
    assert_eq!(hex_colon(parse_ipv4("0.0.0.1").unwrap()), "00:00:00:01");
}

#[test]
fn one_address_tools_ignore_a_prefix() {
    for text in ["192.0.2.4/26", "192.0.2.4 /26", "192.0.2.4/"] {
        assert_eq!(parse_ipv4(text).unwrap().to_string(), "192.0.2.4");
        assert!(embed_ipv4_in_prefix("fd2b::/48", text).is_ok());
    }
    assert!(err(parse_ipv4("/26")).contains("Enter an IPv4 address"));
    assert!(err(parse_ipv4("256.0.0.1")).contains("Invalid IPv4 address"));
}

#[test]
fn ipv4_embeddings() {
    let e = embeddings("192.168.1.1".parse().unwrap());
    assert_eq!(compressed(e.nat64), "64:ff9b::c0a8:101");
    assert_eq!(compressed(e.mapped), "::ffff:c0a8:101");
    assert_eq!(e.six_to_four.compressed(), "2002:c0a8:101::/48");
    assert_eq!(compressed(e.compatible), "::c0a8:101");
}

#[test]
fn embed_in_prefix() {
    let e = embed_ipv4_in_prefix("fd2b:1a9c:7e3f:: /48", "172.31.16.1").unwrap();
    assert_eq!(compressed(e.combined), "fd2b:1a9c:7e3f::ac1f:1001");
    assert_eq!(mixed(e.combined), "fd2b:1a9c:7e3f::172.31.16.1");
    assert_eq!(compressed(Net6::new(e.example, 32).network), "2001:db8::");
    assert_eq!(v6(&mixed(e.example)), e.example);
}

#[test]
fn mixed_notation_reads_back_as_the_same_address() {
    for text in ["fd2b:1a9c:7e3f::ac1f:1001", "::ffff:c0a8:101", "::c0a8:101",
                 "2001:db8:1:2:3:4:c0a8:101", "2001:db8:0:1:2:3:c0a8:101"] {
        assert_eq!(v6(&mixed(v6(text))), v6(text), "{text}");
    }
}

#[test]
fn embed_errors() {
    for (prefix, ipv4, part) in [
        ("", "192.168.1.1", "Enter an IPv6 prefix"),
        ("fd2b::/48", "", "Enter an IPv4 address"),
        ("192.168.1.0/24", "192.168.1.1", "Prefix must be IPv6"),
        ("zzz/48", "192.168.1.1", "Invalid IPv6 prefix"),
        ("fd2b::/48", "999.1.1.1", "Invalid IPv4 address"),
    ] {
        assert!(err(embed_ipv4_in_prefix(prefix, ipv4)).contains(part));
    }
}

// ---- BGP ASN Converter ----
#[test]
fn asn_notations() {
    // (typed, asplain, asdot, asdot+)
    for (text, plain, dot, plus) in [
        ("65546", 65546, "1.10", "1.10"), // the RFC 5396 example
        ("1.10", 65546, "1.10", "1.10"),
        ("AS65000", 65000, "65000", "0.65000"),
        ("asn 0.65000", 65000, "65000", "0.65000"),
        ("65535", 65535, "65535", "0.65535"),
        ("65536", 65536, "1.0", "1.0"),
        ("4294967295", u32::MAX, "65535.65535", "65535.65535"),
    ] {
        let asn = parse_asn(text).unwrap();
        assert_eq!((asn.0, asn.asdot(), asn.asdot_plus()), (plain, dot.into(), plus.into()), "{text}");
    }
}

#[test]
fn asn_range_edges() {
    for (n, part) in [
        (0, "7607"), (1, "Public"), (112, "7534"), (23455, "Public"), (23456, "AS_TRANS"),
        (64495, "Public"), (64496, "5398"), (64511, "5398"), (64512, "Private"),
        (65534, "Private"), (65535, "7300"), (65536, "5398"), (65551, "5398"),
        (65552, "IANA"), (131071, "IANA"), (131072, "Public"), (4199999999, "Public"),
        (4200000000, "Private"), (4294967294, "Private"), (4294967295, "7300"),
    ] {
        assert!(Asn(n).range().contains(part), "{n}: {}", Asn(n).range());
    }
}

#[test]
fn asn_errors() {
    for bad in ["", "AS", "4294967296", "1.65536", "65536.1", "1.2.3", "1.", ".1", "-1", "+1", "abc"] {
        assert!(parse_asn(bad).is_err(), "{bad}");
    }
}

// ---- OSPF Area Converter ----
#[test]
fn ospf_areas() {
    for (text, want) in [
        ("0", 0), ("0.0.0.0", 0), ("10", 10), ("0.0.0.10", 10), ("area 10", 10),
        ("255", 255), ("256", 256), ("0.0.1.0", 256), ("10.0.0.0", 167_772_160),
        ("4294967295", u32::MAX), ("255.255.255.255", u32::MAX),
    ] {
        assert_eq!(parse_area(text), Ok(want), "{text}");
    }
    for bad in ["", "area", "4294967296", "10.0", "0.0.0.256", "0.0.0.0.1", "-1", "+1", "x"] {
        assert!(parse_area(bad).is_err(), "{bad}");
    }
}
