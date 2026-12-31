// build.rs runs *before* the program is compiled (Cargo does this
// automatically). It reads the exact library versions out of Cargo.lock so
// the "Rust Libraries" page is always correct.

fn main() {
    let lock = std::fs::read_to_string("Cargo.lock").unwrap_or_default();
    for (package, variable) in [("eframe", "EFRAME_VERSION"), ("getrandom", "GETRANDOM_VERSION")] {
        println!("cargo:rustc-env={variable}={}", version_of(&lock, package));
    }
    println!("cargo:rerun-if-changed=Cargo.lock");
}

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
