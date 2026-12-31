# IP Toolkit

> **Version 0.9.1 (alpha)** - the Rust version, and the supported one.
> The original Python version is on the
> [`Python` branch](https://github.com/confignomad/ip-toolkit/tree/Python) and is no longer
> supported.

A dark-themed desktop app bundling nine small **IPv4, IPv6, BGP and OSPF tools** into
one window: subnet math, random address generation, IPv4-in-IPv6 embeddings, and
AS number and area ID conversion. Built to be *useful and educational*: results come
with plain-English notes and the relevant RFC references.

One program file, with no Python or other runtime to install.

![IP Toolkit screenshot](docs/screenshot.png)

## Download

Ready-made programs are on the
[Releases page](https://github.com/confignomad/ip-toolkit/releases), so you don't need
Rust installed:

- **Windows:** `ip-toolkit.exe`. Download it and run it, there is no installer. It isn't
  code-signed, so SmartScreen may warn about an unrecognized app the first time: choose
  **More info > Run anyway**. On a work PC that blocks it, ask IT to allow it.
- **Linux** (64-bit Intel/AMD, Ubuntu 22.04, Debian 12 or newer): `ip-toolkit-linux`.
  Run `chmod +x ip-toolkit-linux` once, then `./ip-toolkit-linux`.

GitHub Actions builds both from the source in this repo.

## Tools

Pick one from the **Tools** menu. The app opens on the **IPv6 Calculator**.

| Tool | What it does |
|------|--------------|
| **BGP ASN Converter** *(new)* | 16-bit and 32-bit AS numbers between asplain, asdot and asdot+, plus hex and what the number is reserved for. |
| **Embed IPv4 in Prefix** | Place an IPv4 into an IPv6 prefix's low 32 bits, shown in hex and dotted-IPv4 forms, with a documentation-range example. |
| **IPv4 Calculator** | Network ID, broadcast, netmask, wildcard, usable hosts, host range (handles `/31` and `/32`). Takes `/24`, `/255.255.255.0` or `/0.0.0.255`. |
| **IPv4 → Hex** | An IPv4 address as colon-hex (`c0:a8:01:01`), packed hex, `0x` form, and decimal. |
| **IPv4-in-IPv6 Embeddings** | NAT64 and IPv4-mapped, plus the historical 6to4 / IPv4-compatible forms, and why this isn't a real "conversion." |
| **IPv6 Calculator** | Network, first/last address, prefix length, total count, compressed + exploded forms. |
| **OSPF Area Converter** *(new)* | Area IDs between decimal and dotted (`10` ↔ `0.0.0.10`), plus hex. |
| **Prefix Converter** | Prefix length → address count, hex netmask, and `/64` count; or compressed ↔ exploded address forms. |
| **Random Address Generator** | 1-100 random addresses from your own prefix, documentation space (`2001:db8::/32`) or ULA space (`fd00::/8`). Blank prefix → global unicast (`2000::/4`). |

### BGP AS numbers

AS numbers started as 16 bits (0-65535, RFC 4271). RFC 6793 widened them to 32 bits
(0-4294967295). RFC 5396 names the ways to write them:

| Notation | 65000 | 65546 |
|----------|-------|-------|
| **asplain** (the standard form) | `65000` | `65546` |
| **asdot** | `65000` | `1.10` |
| **asdot+** | `0.65000` | `1.10` |

Type any of them, with or without `AS` in front.

### OSPF areas

An OSPF area ID is a 32-bit number, in both OSPFv2 (RFC 2328) and OSPFv3 (RFC 5340).
Decimal and dotted are two ways to write the same value, so `area 10` and
`area 0.0.0.10` match. Areas 0-255 only fill the last octet: area 10 is `0.0.0.10`,
not `10.0.0.0`, and area 256 is `0.0.1.0`.

## Build and run

You need [Rust](https://rustup.rs) (1.95 or newer).

```bash
git clone -b rust https://github.com/confignomad/ip-toolkit.git
cd ip-toolkit

cargo run               # build and run
cargo test              # run the tests
cargo build --release   # target/release/ip-toolkit(.exe)
```

In **Sublime Text**, open `ip-toolkit.sublime-project` and press Ctrl+B.

### Where things are

| File | What's in it |
|------|--------------|
| `src/logic.rs` | The math. No GUI code. |
| `src/logic_tests.rs` | Tests for the math. |
| `src/report.rs` | The text each tool shows, and the ≡ menu pages. |
| `src/main.rs` | The window. |
| `assets/` | The app icon: `icon.ico` for the `.exe`, `icon-window.png` for the window. |

## Tips
- Press **Enter** in any field to run the tool.
- Spaces around the `/` are ignored, so `172.31.16.1 /27` works.
- Tools that take one IPv4 address ignore a pasted prefix: `192.0.2.4/26` is read as
  `192.0.2.4`.
- **Ctrl +** / **Ctrl −** / **Ctrl 0** zoom the whole window. Display scaling is
  automatic on Windows and Linux, so the Python version's `IP_TOOLKIT_SCALING`
  setting is gone.
- Right-click a field for **Cut / Copy / Paste / Select All**.
- **Guard rail:** networks are never listed out, only first, last and total, so even
  a `/0` can't hang the app.

## Example addresses

> **Note:** All example IPv6 addresses in this project use the documentation prefix
> `2001:db8::/32` (RFC 3849) or ULA space (`fc00::/7`, RFC 4193). They are examples
> only. Replace them with your own addressing.

Every address in this project is private (RFC 1918), ULA (RFC 4193) or set aside for
documentation (RFC 5737, RFC 3849), apart from the well-known protocol prefixes the
tools explain. AS numbers are private or documentation ones (RFC 6996, RFC 5398).

## Standards referenced

- **IPv4 / IPv6:** RFC 8200, 4291, 5952, 4193, 3849, 6052 (NAT64), 3056 (6to4),
  7526 (6to4 anycast deprecation), 4632 (CIDR), 3021 (`/31` links)
- **BGP AS numbers:** RFC 4271, 6793, 5396, 5398, 6996, 7300, 7607, 7534, 1997, 8092
- **OSPF areas:** RFC 2328, 5340

## Libraries

| Library | Used for | License |
|---------|----------|---------|
| [eframe / egui](https://github.com/emilk/egui) | Window and interface | MIT or Apache-2.0 |
| [getrandom](https://github.com/rust-random/getrandom) | Random numbers | MIT or Apache-2.0 |
| [winresource](https://github.com/BenjaminRi/winresource) | Puts the icon in the `.exe` (build only, Windows) | MIT |

Everything they pull in is under a permissive license too (`cargo deny check licenses`
checks this against `deny.toml`). egui's built-in fonts are under OFL-1.1 and the
Ubuntu Font License.

## Credits
* **Concept and design:** Ron Staples
* **Vibe programming:** Claude AI

## License
[MIT](LICENSE) - free to use, modify and distribute, with attribution and no warranty.
