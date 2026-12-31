//! Turns results from logic.rs into the text shown in the output box, plus
//! the pages behind the ≡ menu. Lines stay within 74 columns.

use crate::logic::{self, commas, compressed, exploded, mixed, RandomKind};

const GITHUB: &str = "https://github.com/confignomad/ip-toolkit";
// `env!` reads values while the program is compiled, from Cargo.toml.
const VERSION: &str = env!("CARGO_PKG_VERSION");
const LICENSE: &str = env!("CARGO_PKG_LICENSE");

/// Every report is either text to show or an error message to show.
type Report = Result<String, String>;

pub fn ipv6(text: &str) -> Report {
    // `?` means: if this is an Err, stop here and return it.
    let n = logic::calculate_ipv6(text)?;
    let mut out = format!(
        "\
Network address : {first}
Prefix length   : /{prefix}
First address   : {first}
Last address    : {last}
Total addresses : {total}

Compressed      : {short}
Exploded        : {long}",
        first = compressed(n.network),
        prefix = n.prefix,
        last = compressed(n.last()),
        total = n.total(),
        short = n.compressed(),
        long = n.exploded(),
    );
    // Over 1,024 addresses (shorter than /118).
    if n.prefix < 118 {
        out += "

(Guard rail: far too many addresses to list. This tool
reports first, last and the total only; it never enumerates.)";
    }
    Ok(out)
}

pub fn ipv4(text: &str) -> Report {
    let n = logic::calculate_ipv4(text)?;
    Ok(format!(
        "\
Network ID      : {}
Broadcast       : {}
Netmask         : {}
Wildcard        : {}
Prefix length   : /{}
Total addresses : {}
Usable hosts    : {}
Host range      : {} - {}",
        n.network,
        n.broadcast,
        n.netmask,
        n.wildcard,
        n.prefix,
        commas(n.total.into()),
        commas(n.usable.into()),
        n.first_host,
        n.last_host,
    ))
}

pub fn random(kind: RandomKind, prefix: &str, count: &str) -> Report {
    let (list, scope) = logic::random_addresses(kind, prefix, count)?;
    let mut out = format!("Generated {} random address(es)\nRange: {scope}\n", list.len());
    for address in list {
        out += &format!("\n  {}", compressed(address));
    }
    if kind == RandomKind::Ula {
        out += "

Note: ULAs are fc00::/7 (RFC 4193). Only the fd00::/8 half
(L bit = 1, self-assigned) is usable; the fc00::/8 half is
reserved with no defined allocation, so it is not used.";
    }
    Ok(out)
}

pub fn prefix_length(text: &str) -> Report {
    let r = logic::convert_prefix_length(text)?;
    Ok(format!(
        "\
Prefix length   : /{}
Address count   : {}
Netmask (hex)   : {}
/64 subnets     : {}",
        r.prefix,
        r.count,
        exploded(r.mask),
        r.subnets64.as_deref().unwrap_or("n/a (prefix longer than /64)"),
    ))
}

pub fn address_form(text: &str) -> Report {
    let a = logic::convert_address_form(text)?;
    Ok(format!("Compressed : {}\nExploded   : {}", compressed(a), exploded(a)))
}

pub fn ipv4_hex(text: &str) -> Report {
    let v4 = logic::parse_ipv4(text)?;
    let number = u32::from(v4);
    Ok(format!(
        "\
IPv4 address : {v4}
Hex (colon)  : {}
Hex (packed) : {number:08x}
0x form      : 0x{number:08X}
Decimal      : {}",
        logic::hex_colon(v4),
        commas(number.into()),
    ))
}

pub fn embeddings(text: &str) -> Report {
    let v4 = logic::parse_ipv4(text)?;
    let e = logic::embeddings(v4);
    Ok(format!(
        "\
IPv4 address: {v4}

Note: IPv4 and IPv6 are separate address spaces -- there is no real
'conversion'. These are special formats that EMBED an IPv4 address
inside IPv6 for specific purposes. (For two hosts to talk, the
modern answer is dual-stack, not an embedding.)

=== Currently used ===

NAT64 well-known prefix   (RFC 6052)
    {nat64}   ( = 64:ff9b::{v4} )
    Lets an IPv6-only client reach an IPv4-only server via a NAT64
    gateway. Actively deployed (e.g. mobile carriers, IPv6-only
    networks). This is the embedding that matters today.

IPv4-mapped   (RFC 4291, sec. 2.5.5.2)
    {mapped}   ( = ::ffff:{v4} )
    Used INSIDE a single dual-stack host: the sockets API uses it so
    IPv6 code can accept IPv4 connections. Seen in logs; never routed.

=== Historical / deprecated (do not use) ===

6to4 prefix   (RFC 3056; anycast relays deprecated by RFC 7526)
    {six_to_four}
    Old auto-tunnel of IPv6 over an IPv4-only network.

IPv4-compatible   (RFC 4291, sec. 2.5.5.1 -- DEPRECATED)
    {compatible}   ( = ::{v4} )
    Obsolete transition format. Must not be used; shown to identify it.",
        nat64 = compressed(e.nat64),
        mapped = compressed(e.mapped),
        six_to_four = e.six_to_four.compressed(),
        compatible = compressed(e.compatible),
    ))
}

pub fn embed(prefix: &str, ipv4: &str) -> Report {
    let e = logic::embed_ipv4_in_prefix(prefix, ipv4)?;
    Ok(format!(
        "\
IPv4 address    : {}
IPv4 as hex     : {}  ({:08x})
Into prefix     : {}

Embedded (hex)  : {}
Embedded (IPv4) : {}

Note: a cosmetic layout -- the embedded bits carry no protocol
meaning unless the prefix is a translation prefix (NAT64 / mapped).

Example, documentation range (RFC 3849) -- random each click:
    {}
    {}",
        e.ipv4,
        logic::hex_colon(e.ipv4),
        u32::from(e.ipv4),
        e.net.compressed(),
        compressed(e.combined),
        mixed(e.combined),
        compressed(e.example),
        mixed(e.example),
    ))
}

pub fn asn(text: &str) -> Report {
    let asn = logic::parse_asn(text)?;
    let (high, low) = asn.halves();
    let size = if asn.fits_16_bit() {
        "16-bit (0-65535), works with every BGP router"
    } else {
        "32-bit (65536 and up), needs RFC 6793 support"
    };
    let mut out = format!(
        "\
asplain (decimal) : {}
asdot             : {}
asdot+            : {}
Hex               : 0x{:08X}

Size              : {size}
Range             : {}
Math              : {high} x 65536 + {low} = {}
",
        asn.0,
        asn.asdot(),
        asn.asdot_plus(),
        asn.0,
        asn.range(),
        asn.0,
    );
    if !asn.fits_16_bit() {
        out += &format!(
            "
Older 16-bit-only routers see AS {} (AS_TRANS) instead; the real
number travels alongside in AS4_PATH (RFC 6793).

Standard communities (RFC 1997) only have room for a 16-bit ASN.
Use large communities (RFC 8092) with this one.
",
            logic::AS_TRANS,
        );
    }
    out += "
RFC 4271  BGP-4, the original 16-bit AS number field
RFC 6793  32-bit (four-octet) AS numbers
RFC 5396  asplain, asdot and asdot+; asplain is the standard form";
    Ok(out)
}

pub fn ospf_area(text: &str) -> Report {
    let area = logic::parse_area(text)?;
    let dotted = std::net::Ipv4Addr::from(area);
    let kind = if area == 0 { "Backbone area" } else { "Non-backbone area" };
    let mut out = format!(
        "\
Area (decimal) : {area}
Area (dotted)  : {dotted}
Hex            : 0x{area:08X}
Type           : {kind}

Both forms are the same 32-bit area ID, so a router using one
and a neighbor using the other still match.
"
    );
    if (1..=255).contains(&area) {
        // The classic mix-up: the number goes in the LAST octet.
        out += &format!(
            "
Areas 0-255 only fill the last octet: area {area} is {dotted},
not {area}.0.0.0 (that is area {}). They are not a separate
older format.
",
            area << 24,
        );
    }
    out += "
RFC 2328  OSPFv2, area ID is 32 bits, 0 is the backbone (C.2)
RFC 5340  OSPFv3 for IPv6, same 32-bit area ID";
    Ok(out)
}

// ---------------------------------------------------------------------------
// ≡ menu pages
// ---------------------------------------------------------------------------

pub fn about() -> String {
    format!(
        "\
IP Toolkit

Concept and design by Ron Staples
Vibe programming by Claude AI

First draft  : Thursday, June 25, 2026 (Python)
Rust rewrite : Thursday, December 31, 2026
Version      : {VERSION} (alpha)
License      : {LICENSE}

Small IPv4, IPv6, BGP and OSPF tools for network engineers.
Pick one from the Tools menu."
    )
}

pub fn libraries() -> String {
    format!(
        "\
Rust libraries used:

  eframe / egui {:<8} - window, menus, dark theme, zoom
  getrandom {:<12} - random numbers from the operating system
  std::net (built in)    - IPv4 / IPv6 address parsing",
        env!("EFRAME_VERSION"),
        env!("GETRANDOM_VERSION"),
    )
}

pub fn github() -> String {
    format!("GitHub:\n\n  {GITHUB}")
}

pub fn rfcs() -> String {
    "\
RFC References

IPv4 and IPv6
  RFC 8200 - Internet Protocol, Version 6 (IPv6) Specification
  RFC 4291 - IPv6 Addressing Architecture
  RFC 5952 - Recommendation for IPv6 Address Text Representation
  RFC 4193 - Unique Local IPv6 Unicast Addresses
  RFC 3849 - IPv6 Address Prefix Reserved for Documentation
  RFC 6052 - IPv6 Addressing of IPv4/IPv6 Translators (NAT64)
  RFC 3056 - Connection of IPv6 Domains via IPv4 Clouds (6to4)
  RFC 7526 - Deprecating the Anycast Prefix for 6to4 Relay Routers
  RFC 4632 - Classless Inter-Domain Routing (CIDR)
  RFC 3021 - Using 31-Bit Prefixes on IPv4 Point-to-Point Links

BGP AS numbers
  RFC 4271 - A Border Gateway Protocol 4 (BGP-4)
  RFC 6793 - BGP Support for Four-Octet AS Number Space
  RFC 5396 - Textual Representation of AS Numbers
  RFC 5398 - AS Number Reservation for Documentation Use
  RFC 6996 - AS Reservation for Private Use
  RFC 7300 - Reservation of Last AS Numbers
  RFC 7607 - Codification of AS 0 Processing
  RFC 7534 - AS112 Nameserver Operations
  RFC 1997 - BGP Communities Attribute
  RFC 8092 - BGP Large Communities Attribute

OSPF areas
  RFC 2328 - OSPF Version 2
  RFC 5340 - OSPF for IPv6 (OSPFv3)"
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window opens wide enough for this many characters.
    const COLUMNS: usize = 74;

    #[test]
    fn everything_fits_the_window() {
        let widest_v4 = "192.168.100.100";
        let widest_v6 = "fd2b:1a9c:7e3f:aaaa:bbbb:cccc:dddd:eeee";
        for text in [
            ipv6("::/0").unwrap(),
            ipv6(&format!("{widest_v6}/128")).unwrap(),
            ipv4("0.0.0.0/0").unwrap(),
            random(RandomKind::Ula, "", "5").unwrap(),
            random(RandomKind::HostInPrefix, &format!("{widest_v6}/120"), "1").unwrap(),
            prefix_length("0").unwrap(),
            address_form(widest_v6).unwrap(),
            ipv4_hex(widest_v4).unwrap(),
            embeddings(widest_v4).unwrap(),
            embed(&format!("{widest_v6}/96"), widest_v4).unwrap(),
            asn("4294967294").unwrap(),
            asn("65000").unwrap(),
            ospf_area("255").unwrap(),
            ospf_area("4294967295").unwrap(),
            about(),
            libraries(),
            github(),
            rfcs(),
        ] {
            for line in text.lines() {
                assert!(line.chars().count() <= COLUMNS, "too wide: {line}");
            }
        }
    }

    #[test]
    fn as_trans_note_only_for_32_bit() {
        assert!(asn("1.10").unwrap().contains("AS_TRANS"));
        assert!(!asn("65000").unwrap().contains("AS4_PATH"));
    }

    #[test]
    fn low_areas_explain_the_last_octet() {
        assert!(ospf_area("10").unwrap().contains("not 10.0.0.0 (that is area 167772160)"));
        assert!(!ospf_area("0").unwrap().contains("last octet"));
        assert!(!ospf_area("256").unwrap().contains("last octet"));
    }
}
