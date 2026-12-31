//! The math behind every tool. No GUI code here, so `cargo test` covers it
//! without a window.
//!
//! Every function returns `Result<T, String>`: `Ok(value)` when it worked,
//! `Err(message)` with text to show the user when it didn't. (The Python
//! version returned a dict with an "error" key; this is Rust's way.)
//!
//! Guard rail: nothing here ever lists the addresses in a network. An IPv6
//! network can hold quintillions, so we only work out the first, the last
//! and the total.

use std::net::{Ipv4Addr, Ipv6Addr};

/// The most random addresses one click may generate.
pub const MAX_RANDOM: usize = 100;

// ---------------------------------------------------------------------------
// Tidying what was typed
// ---------------------------------------------------------------------------

/// Trim, and drop spaces around the "/" ("10.0.0.1 /24" -> "10.0.0.1/24").
/// A space inside the address itself is left alone, so it is still an error.
fn tidy(text: &str) -> String {
    text.split('/').map(str::trim).collect::<Vec<_>>().join("/")
}

/// Just the address, for tools that take one address:
/// "192.0.2.4 /26" -> "192.0.2.4".
fn address_part(text: &str) -> &str {
    text.split('/').next().unwrap_or("").trim()
}

/// Read a whole number made of digits only. Rust's own `parse` would also
/// accept a leading "+", which makes no sense in any of these fields.
fn digits(text: &str) -> Option<u32> {
    let ok = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if ok { text.parse().ok() } else { None }
}

// ---------------------------------------------------------------------------
// Number and address formatting
// ---------------------------------------------------------------------------

/// 1234567 -> "1,234,567"
pub fn commas(n: u128) -> String {
    let plain = n.to_string();
    let mut out = String::new();
    for (i, c) in plain.chars().enumerate() {
        if i > 0 && (plain.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 2 to the power of `bits`, with commas. 2^128 (a whole /0) is one more
/// than a u128 can hold, so that one value is written out.
pub fn power_of_two(bits: u32) -> String {
    match 1u128.checked_shl(bits) {
        Some(n) => commas(n),
        None => "340,282,366,920,938,463,463,374,607,431,768,211,456".to_string(),
    }
}

/// Shortest form, always in hex: "::ffff:c0a8:101".
///
/// Rust's own formatting switches to dotted IPv4 for IPv4-mapped addresses
/// ("::ffff:192.168.1.1"). The tools show both forms side by side, so this
/// one has to stay hex.
pub fn compressed(address: Ipv6Addr) -> String {
    join_groups(&address.segments(), None)
}

/// Every digit written out: "2001:0db8:0000:...".
pub fn exploded(address: Ipv6Addr) -> String {
    address.segments().map(|g| format!("{g:04x}")).join(":")
}

/// The last 32 bits written as IPv4: "fd2b:1a9c:7e3f::172.31.16.1".
pub fn mixed(address: Ipv6Addr) -> String {
    let v4 = Ipv4Addr::from(u128::from(address) as u32);
    join_groups(&address.segments()[..6], Some(v4))
}

/// Join 16-bit groups with ":", replacing the longest run of two or more
/// zero groups with "::" (RFC 5952). `tail` goes on the end if given.
fn join_groups(groups: &[u16], tail: Option<Ipv4Addr>) -> String {
    // Find the longest run of zeros; the first one wins a tie.
    let (mut start, mut len) = (0, 0);
    let mut i = 0;
    while i < groups.len() {
        let run = groups[i..].iter().take_while(|g| **g == 0).count();
        if run > len {
            (start, len) = (i, run);
        }
        i += run.max(1);
    }

    let mut parts: Vec<String> = groups.iter().map(|g| format!("{g:x}")).collect();
    parts.extend(tail.map(|v4| v4.to_string()));
    if len < 2 {
        return parts.join(":");
    }
    format!("{}::{}", parts[..start].join(":"), parts[start + len..].join(":"))
}

// ---------------------------------------------------------------------------
// Networks
// ---------------------------------------------------------------------------

/// An IPv6 network: the first address and the prefix length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Net6 {
    pub network: Ipv6Addr,
    pub prefix: u32,
}

impl Net6 {
    /// Clears the host bits, so any address in the network gives the same Net6.
    pub fn new(address: Ipv6Addr, prefix: u32) -> Self {
        let network = Ipv6Addr::from(u128::from(address) & !host_bits6(prefix));
        Net6 { network, prefix }
    }

    pub fn last(&self) -> Ipv6Addr {
        Ipv6Addr::from(u128::from(self.network) | host_bits6(self.prefix))
    }

    /// Total addresses, with commas.
    pub fn total(&self) -> String {
        power_of_two(128 - self.prefix)
    }

    pub fn compressed(&self) -> String {
        format!("{}/{}", compressed(self.network), self.prefix)
    }

    pub fn exploded(&self) -> String {
        format!("{}/{}", exploded(self.network), self.prefix)
    }

    /// One random address inside this network.
    fn random(&self) -> Result<Ipv6Addr, String> {
        let host = random_u128()? & host_bits6(self.prefix);
        Ok(Ipv6Addr::from(u128::from(self.network) | host))
    }
}

/// The host part of an IPv6 address as a mask of 1s. Shifting a u128 by all
/// 128 bits isn't allowed in Rust, so /128 falls back to 0 (no host bits).
fn host_bits6(prefix: u32) -> u128 {
    u128::MAX.checked_shr(prefix).unwrap_or(0)
}

/// The same for IPv4. This is also the wildcard mask.
fn host_bits4(prefix: u32) -> u32 {
    u32::MAX.checked_shr(prefix).unwrap_or(0)
}

/// Read "address/prefix" as IPv6, already tidied.
fn parse_net6(text: &str) -> Result<Net6, String> {
    let (address, prefix) = text.split_once('/').ok_or("missing prefix")?;
    let address: Ipv6Addr =
        address.parse().map_err(|_| format!("'{address}' is not an IPv6 address"))?;
    match digits(prefix) {
        Some(p) if p <= 128 => Ok(Net6::new(address, p)),
        _ => Err(format!("'/{prefix}' is not a prefix length 0-128")),
    }
}

/// Is the part before the "/" an IPv4 (or IPv6) address? Used to point
/// people to the right tool.
fn is_v4(text: &str) -> bool {
    address_part(text).parse::<Ipv4Addr>().is_ok()
}
fn is_v6(text: &str) -> bool {
    address_part(text).parse::<Ipv6Addr>().is_ok()
}

/// IPv6 Calculator.
pub fn calculate_ipv6(text: &str) -> Result<Net6, String> {
    let text = tidy(text);
    if text.is_empty() {
        return Err("Enter an IPv6 address with a prefix, e.g. 2001:db8::/32".into());
    }
    if !text.contains('/') {
        return Err("Missing prefix. Use CIDR form, e.g. 2001:db8::/64".into());
    }
    if is_v4(&text) {
        return Err("That is an IPv4 address. Use the IPv4 Calculator tool.".into());
    }
    parse_net6(&text).map_err(|e| format!("Invalid IPv6 network: {e}"))
}

/// Everything the IPv4 Calculator shows.
#[derive(Debug)]
pub struct Net4 {
    pub network: Ipv4Addr,
    pub broadcast: Ipv4Addr,
    pub netmask: Ipv4Addr,
    pub wildcard: Ipv4Addr,
    pub prefix: u32,
    pub total: u64,
    pub usable: u64,
    pub first_host: Ipv4Addr,
    pub last_host: Ipv4Addr,
}

/// IPv4 prefix from "24", a netmask "255.255.255.0" or a wildcard "0.0.0.255".
fn parse_prefix4(text: &str) -> Option<u32> {
    if let Some(p) = digits(text) {
        return (p <= 32).then_some(p);
    }
    let mask = u32::from(text.parse::<Ipv4Addr>().ok()?);
    // A netmask is 1s then 0s; a wildcard is 0s then 1s. Try each length.
    // The netmask is tried first, so 0.0.0.0 means /0.
    (0..=32)
        .find(|p| mask == !host_bits4(*p))
        .or_else(|| (0..=32).find(|p| mask == host_bits4(*p)))
}

/// IPv4 Calculator.
pub fn calculate_ipv4(text: &str) -> Result<Net4, String> {
    let text = tidy(text);
    if text.is_empty() {
        return Err("Enter an IPv4 address with a prefix, e.g. 192.168.1.0/24".into());
    }
    let Some((address, prefix_text)) = text.split_once('/') else {
        return Err("Missing prefix. Use CIDR form, e.g. 192.168.1.0/24".into());
    };
    if is_v6(&text) {
        return Err("That is an IPv6 address. Use the IPv6 Calculator tool.".into());
    }
    let address: Ipv4Addr = address
        .parse()
        .map_err(|_| format!("Invalid IPv4 network: '{address}' is not an IPv4 address"))?;
    let prefix = parse_prefix4(prefix_text).ok_or_else(|| {
        format!("Invalid IPv4 network: '/{prefix_text}' is not a prefix length 0-32 or a mask")
    })?;

    let wildcard = host_bits4(prefix);
    let first = u32::from(address) & !wildcard;
    let last = first | wildcard;
    let total = 1u64 << (32 - prefix);
    // /31 is a point-to-point link (RFC 3021) and /32 a single host:
    // neither gives up addresses for a network ID and broadcast.
    let (usable, first_host, last_host) =
        if prefix >= 31 { (total, first, last) } else { (total - 2, first + 1, last - 1) };

    Ok(Net4 {
        network: first.into(),
        broadcast: last.into(),
        netmask: (!wildcard).into(),
        wildcard: wildcard.into(),
        prefix,
        total,
        usable,
        first_host: first_host.into(),
        last_host: last_host.into(),
    })
}

// ---------------------------------------------------------------------------
// Random Address Generator
// ---------------------------------------------------------------------------

/// What kind of random address to make.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RandomKind {
    HostInPrefix,
    Documentation,
    Ula,
}

impl RandomKind {
    pub const ALL: [RandomKind; 3] =
        [RandomKind::HostInPrefix, RandomKind::Documentation, RandomKind::Ula];

    pub fn label(self) -> &'static str {
        match self {
            RandomKind::HostInPrefix => "Host in prefix",
            RandomKind::Documentation => "Documentation",
            RandomKind::Ula => "ULA",
        }
    }
}

/// 128 random bits from the operating system.
fn random_u128() -> Result<u128, String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| format!("No random numbers available: {e}"))?;
    Ok(u128::from_ne_bytes(bytes))
}

/// Make `count` random addresses. Returns them with a line describing the range.
pub fn random_addresses(
    kind: RandomKind,
    prefix_text: &str,
    count_text: &str,
) -> Result<(Vec<Ipv6Addr>, String), String> {
    let count = match count_text.trim() {
        "" => 1,
        text => digits(text)
            .map(|n| n as usize)
            .filter(|n| (1..=MAX_RANDOM).contains(n))
            .ok_or_else(|| format!("'How many' must be a number 1-{MAX_RANDOM}."))?,
    };

    let (net, scope) = match kind {
        RandomKind::Documentation => (
            Net6::new(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0), 32),
            "documentation range (2001:db8::/32, RFC 3849)".to_string(),
        ),
        RandomKind::Ula => (
            Net6::new(Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 0), 8),
            "unique local (fd00::/8)".to_string(),
        ),
        RandomKind::HostInPrefix => {
            let text = tidy(prefix_text);
            if text.is_empty() {
                (
                    Net6::new(Ipv6Addr::new(0x2000, 0, 0, 0, 0, 0, 0, 0), 4),
                    "blank prefix -> global unicast (2000::/4)".to_string(),
                )
            } else if !text.contains('/') {
                return Err("Enter a network with prefix, e.g. 2001:db8::/64".into());
            } else if is_v4(&text) {
                return Err("Enter an IPv6 network, e.g. 2001:db8::/64".into());
            } else {
                let net = parse_net6(&text).map_err(|e| format!("Invalid IPv6 network: {e}"))?;
                (net, format!("within {}", net.compressed()))
            }
        }
    };

    // collect() on Results stops at the first Err, or gives one Ok(list).
    let list = (0..count).map(|_| net.random()).collect::<Result<Vec<_>, _>>()?;
    Ok((list, scope))
}

// ---------------------------------------------------------------------------
// Prefix Converter
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub struct PrefixInfo {
    pub prefix: u32,
    pub count: String,
    pub mask: Ipv6Addr,
    /// How many /64s fit; None when the prefix is longer than /64.
    pub subnets64: Option<String>,
}

pub fn convert_prefix_length(text: &str) -> Result<PrefixInfo, String> {
    let text = tidy(text);
    let number = text.trim_start_matches('/');
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Enter a prefix length 0-128, e.g. 64".into());
    }
    let prefix =
        digits(number).filter(|p| *p <= 128).ok_or("Prefix length must be 0-128")?;
    Ok(PrefixInfo {
        prefix,
        count: power_of_two(128 - prefix),
        mask: Ipv6Addr::from(!host_bits6(prefix)),
        subnets64: (prefix <= 64).then(|| power_of_two(64 - prefix)),
    })
}

pub fn convert_address_form(text: &str) -> Result<Ipv6Addr, String> {
    let text = address_part(text);
    text.parse().map_err(|_| format!("Invalid IPv6 address: '{text}'"))
}

// ---------------------------------------------------------------------------
// IPv4 to hex, and IPv4 inside IPv6
// ---------------------------------------------------------------------------

/// Read one IPv4 address; a prefix after it is ignored.
pub fn parse_ipv4(text: &str) -> Result<Ipv4Addr, String> {
    let text = address_part(text);
    if text.is_empty() {
        return Err("Enter an IPv4 address, e.g. 192.168.1.1".into());
    }
    text.parse().map_err(|_| format!("Invalid IPv4 address: '{text}'"))
}

/// "c0:a8:01:01"
pub fn hex_colon(v4: Ipv4Addr) -> String {
    v4.octets().map(|b| format!("{b:02x}")).join(":")
}

/// The four ways an IPv4 address gets written inside an IPv6 one.
#[derive(Debug)]
pub struct Embeddings {
    pub nat64: Ipv6Addr,
    pub mapped: Ipv6Addr,
    pub six_to_four: Net6,
    pub compatible: Ipv6Addr,
}

pub fn embeddings(v4: Ipv4Addr) -> Embeddings {
    let bits = u128::from(u32::from(v4));
    let nat64 = u128::from(Ipv6Addr::new(0x64, 0xff9b, 0, 0, 0, 0, 0, 0));
    Embeddings {
        nat64: (nat64 | bits).into(),
        mapped: (0xffff_0000_0000 | bits).into(),
        six_to_four: Net6::new(((0x2002 << 112) | (bits << 80)).into(), 48),
        compatible: bits.into(),
    }
}

#[derive(Debug)]
pub struct Embedded {
    pub ipv4: Ipv4Addr,
    pub net: Net6,
    pub combined: Ipv6Addr,
    /// The same IPv4 address in a random documentation subnet (RFC 3849).
    pub example: Ipv6Addr,
}

/// Put an IPv4 address in the low 32 bits of an IPv6 prefix.
pub fn embed_ipv4_in_prefix(prefix_text: &str, ipv4_text: &str) -> Result<Embedded, String> {
    let prefix_text = tidy(prefix_text);
    if prefix_text.is_empty() {
        return Err("Enter an IPv6 prefix, e.g. fd2b:1a9c:7e3f::/48".into());
    }
    if address_part(ipv4_text).is_empty() {
        return Err("Enter an IPv4 address, e.g. 192.168.1.1".into());
    }
    if is_v4(&prefix_text) {
        return Err("Prefix must be IPv6, e.g. 2001:db8:abcd::/48".into());
    }
    // No "/" means a single address, the same as /128.
    let with_prefix =
        if prefix_text.contains('/') { prefix_text } else { format!("{prefix_text}/128") };
    let net = parse_net6(&with_prefix).map_err(|e| format!("Invalid IPv6 prefix: {e}"))?;
    let ipv4 = parse_ipv4(ipv4_text)?;

    let low32 = u128::from(u32::from(ipv4));
    let place = |base: u128| Ipv6Addr::from((base >> 32 << 32) | low32);

    // 2001:db8:XXXX:YYYY:: with two random groups, to look realistic.
    let random = random_u128()?;
    let doc = u128::from(Ipv6Addr::new(0x2001, 0xdb8, random as u16, (random >> 16) as u16, 0, 0, 0, 0));

    Ok(Embedded { ipv4, net, combined: place(net.network.into()), example: place(doc) })
}

// ---------------------------------------------------------------------------
// BGP ASN Converter
// ---------------------------------------------------------------------------

/// AS_TRANS: what a router that only knows 16-bit ASNs sees in place of a
/// 32-bit one (RFC 6793).
pub const AS_TRANS: u32 = 23456;

/// A BGP AS number. Always 32 bits inside; small ones also fit in 16.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Asn(pub u32);

impl Asn {
    pub fn fits_16_bit(self) -> bool {
        self.0 <= 0xffff
    }
    /// The upper and lower 16 bits.
    pub fn halves(self) -> (u32, u32) {
        (self.0 >> 16, self.0 & 0xffff)
    }
    /// asdot+: always "high.low", even for 16-bit numbers (0.65000).
    pub fn asdot_plus(self) -> String {
        let (high, low) = self.halves();
        format!("{high}.{low}")
    }
    /// asdot: plain below 65536, "high.low" from there up.
    pub fn asdot(self) -> String {
        if self.fits_16_bit() { self.0.to_string() } else { self.asdot_plus() }
    }

    /// What the number is set aside for. From IANA's "Special-Purpose AS
    /// Numbers" and "AS Numbers" registries.
    pub fn range(self) -> &'static str {
        match self.0 {
            0 => "Reserved, must not be used (RFC 7607)",
            112 => "AS112 project, DNS sink (RFC 7534)",
            AS_TRANS => "AS_TRANS, 16-bit stand-in (RFC 6793)",
            64496..=64511 | 65536..=65551 => "Documentation / examples (RFC 5398)",
            64512..=65534 | 4_200_000_000..=4_294_967_294 => "Private use (RFC 6996)",
            65535 | u32::MAX => "Reserved, last ASN (RFC 7300)",
            65552..=131071 => "Reserved by IANA",
            _ => "Public range",
        }
    }
}

/// Read an ASN in any notation: 65550, 1.14, 0.65000, AS65550.
pub fn parse_asn(text: &str) -> Result<Asn, String> {
    let upper = text.trim().to_ascii_uppercase();
    let number = upper.strip_prefix("ASN").or(upper.strip_prefix("AS")).unwrap_or(&upper).trim();
    if number.is_empty() {
        return Err("Enter an AS number, e.g. 65550 or 1.14".into());
    }
    if let Some((high, low)) = number.split_once('.') {
        return match (digits(high), digits(low)) {
            (Some(h @ 0..=65535), Some(l @ 0..=65535)) => Ok(Asn((h << 16) | l)),
            _ => Err("Dotted form is high.low, each 0-65535, e.g. 1.14".into()),
        };
    }
    digits(number)
        .map(Asn)
        .ok_or_else(|| "An AS number is 0-4294967295, or high.low, e.g. 1.14".into())
}

// ---------------------------------------------------------------------------
// OSPF Area Converter
// ---------------------------------------------------------------------------

/// Read an OSPF area ID as decimal (10) or dotted (0.0.0.10).
/// It is one 32-bit number either way (RFC 2328, RFC 5340).
pub fn parse_area(text: &str) -> Result<u32, String> {
    let lower = text.trim().to_ascii_lowercase();
    let id = lower.strip_prefix("area").unwrap_or(&lower).trim();
    if id.is_empty() {
        return Err("Enter an OSPF area, e.g. 10 or 0.0.0.10".into());
    }
    if id.contains('.') {
        return id
            .parse::<Ipv4Addr>()
            .map(u32::from)
            .map_err(|_| "Dotted form is four numbers 0-255, e.g. 0.0.0.10".into());
    }
    digits(id).ok_or_else(|| "An area is 0-4294967295, or dotted, e.g. 0.0.0.10".into())
}

#[cfg(test)]
#[path = "logic_tests.rs"]
mod tests;
