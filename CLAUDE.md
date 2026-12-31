# CLAUDE.md - IP Toolkit

Project rules for Claude. The workspace rules in `..\CLAUDE.md` also apply.
`..\MarkdownCFG` is the style reference: same author, also Rust and egui.

## What it is

A small desktop app with nine IPv4, IPv6, BGP and OSPF tools in one window.

- **Stack:** Rust (edition 2024, 1.95 or newer), eframe/egui 0.38 with the `glow`
  renderer, getrandom 0.4. Address parsing is the standard library.
- **Targets:** Windows and Linux.
- **Goals:** useful and educational, one small program file, few dependencies.
  Ron is learning Rust: keep the code commented and easy to follow.
- **License:** MIT. Every dependency must be on the `deny.toml` allow-list.

## Branches

- `rust`: the supported version. All work happens here.
- `Python`: the old Python version (0.8.0), no longer supported. Leave it alone, and
  don't merge the two: `rust` removes the Python files.

## Build and test

```
cargo run                      # debug build + run
cargo test                     # all tests must pass
cargo clippy --all-targets     # must be warning-free
cargo build --release          # target\release\ip-toolkit.exe
cargo deny check licenses      # needs cargo-deny installed
```

## Releasing

`.github/workflows/build.yml` builds Windows and Linux on GitHub when a `v*` tag is
pushed, and publishes them on the Releases page only if both pass.

1. Set the version in `Cargo.toml` and the README, and run `cargo build` so
   `Cargo.lock` follows (the workflow uses `--locked`).
2. Rewrite `.github/release-notes.md` for the new version.
3. Commit and push `rust`, then `git tag v<version>` and `git push origin v<version>`.
   The tag must match `Cargo.toml`, or the build stops.

0.x versions are published as pre-releases. Releases are public: ask before tagging.

## Where things are

| File | What's in it |
|------|--------------|
| `src/logic.rs` | The math. No GUI code. |
| `src/logic_tests.rs` | Tests for the math. |
| `src/report.rs` | The text each tool shows, and the menu pages. |
| `src/main.rs` | The window. |
| `build.rs` | Reads library versions from `Cargo.lock` for the Rust Libraries page, and puts the icon in the `.exe`. |
| `assets/` | The app icon, drawn by `..\ip-toolkit-app\scripts\make-icons.py`. |

The version number lives in `Cargo.toml`, and the About page reads it from there.
The README repeats it, so update both.

## Decisions to keep

**Networking**
- OSPF area IDs have always been 32-bit. 0-255 is not an older format, it only fills
  the last octet (area 10 = `0.0.0.10`). Don't add an "old 256 format".
- RFC 7526 deprecated only the 6to4 anycast relays, not 6to4 itself (RFC 3056).
- IPv4-mapped addresses are shown in hex next to the dotted form, on purpose.
- Networks are never enumerated: first, last and total only.

**Interface**
- App icon = "IP" on a toolbox (Ron's choice), the same as in the web app. This app has its
  own icon, not the brand mark MarkdownCFG uses.
- Output lines stay within 74 columns. A test in `report.rs` checks this, so add any
  new tool or menu page to it.
- egui's text font has no "≡" or "→", so `App::new` adds Hack as a fallback font.
- A right-click in a field must keep the selection, so Cut and Copy work.
- The About page keeps: "Concept and design by Ron Staples", "Vibe programming by
  Claude AI", the first draft date, version and license.

## Before any commit or push

This repo is public.

- Run `py ..\_tools\prepush_check.py --all` and show the result. It always lists
  `docs/screenshot.png`: look at the image, and that one is fine if it shows only
  example values.
- No work or employer references, in any file or commit message.
- No public IPv4 or IPv6 addresses. Use RFC 1918, ULA and documentation ranges.
- Ask before pushing.
