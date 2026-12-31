// build.rs runs *before* the program is compiled (Cargo does this
// automatically). It reads the exact library versions out of Cargo.lock so
// the "Rust Libraries" page is always correct. On Windows it also puts the
// app icon into the .exe.

fn main() {
    let lock = std::fs::read_to_string("Cargo.lock").unwrap_or_default();
    for (package, variable) in [("eframe", "EFRAME_VERSION"), ("getrandom", "GETRANDOM_VERSION")] {
        println!("cargo:rustc-env={variable}={}", version_of(&lock, package));
    }
    windows_icon();

    // Run this again only when one of these changes.
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=assets/icon.ico");
}

/// Windows: put assets/icon.ico in the .exe. If the Windows resource compiler
/// isn't installed, warn instead of failing: the app still works, and the
/// .exe just shows the default icon.
#[cfg(windows)]
fn windows_icon() {
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/icon.ico");
    if let Err(error) = resource.compile() {
        println!("cargo:warning=Could not add the .exe icon: {error}");
    }
}

#[cfg(not(windows))]
fn windows_icon() {}

/// Cargo.lock lists each package as `name = "x"` followed by `version = "y"`.
/// If a package is listed more than once, the last (newest) one is ours.
fn version_of(lock: &str, package: &str) -> String {
    let wanted = format!("name = \"{package}\"");
    let mut lines = lock.lines();
    let mut version = String::from("?");
    while let Some(line) = lines.next() {
        if line == wanted
            && let Some(v) = lines.next().and_then(|l| l.strip_prefix("version = "))
        {
            version = v.trim_matches('"').to_string();
        }
    }
    version
}
