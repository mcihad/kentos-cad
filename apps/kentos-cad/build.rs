//! The program's main thread has 8 MB of stack on Windows too. Its linker reserves 1 MB by default, where macOS and
//! Linux give 8 MB, and the release program overflowed it before its window opened. The stack is reserved address
//! space: pages are taken as they are used.

const MAIN_STACK: u32 = 8 << 20;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") == "windows" && target("CARGO_CFG_TARGET_ENV") == "msvc" {
        println!("cargo:rustc-link-arg-bins=/STACK:{MAIN_STACK}");
    }
}
