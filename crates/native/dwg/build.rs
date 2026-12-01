// The DWG codec's version and revision, as the workspace's Cargo.lock records them: acadrust comes from its
// repository's main and is never pinned (docs/adr/8053), so the revision a build took is the lock's. The reports name
// it (a DWG read's “Kodek”, a DWG written's `codec.revision`); a constant had kept naming a revision long left behind.
use std::path::PathBuf;

fn main() {
    let lock = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default())
        .join("../../../Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock.display());
    let text = std::fs::read_to_string(&lock).unwrap_or_default();
    let (version, revision) =
        codec(&text).unwrap_or_else(|| ("bilinmiyor".into(), "bilinmiyor".into()));
    println!("cargo:rustc-env=KENTOS_ACADRUST_VERSION={version}");
    println!("cargo:rustc-env=KENTOS_ACADRUST_REVISION={revision}");
}

/// The lock's acadrust package: its version and the revision after the `#` of its Git source.
fn codec(lock: &str) -> Option<(String, String)> {
    let package = lock
        .split("[[package]]")
        .find(|p| p.lines().any(|l| l.trim() == r#"name = "acadrust""#))?;
    let field = |key: &str| {
        package
            .lines()
            .find_map(|l| l.trim().strip_prefix(key))
            .map(|v| v.trim().trim_matches('"').to_owned())
    };
    let version = field("version = ")?;
    let revision = field("source = ")?.rsplit_once('#')?.1.to_owned();
    Some((version, revision))
}
