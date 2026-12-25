//! The program's tests (docs/adr/9199 §4.2): every command's handler, the usage traces, the start page's words, with
//! Mimari's parts registered as `kentos-cad` registers them. The module package's own windows are tested in its package,
//! the core's in the core.

// The core's modules under their own names (`crate::app` …), as these tests were written inside the core's crate.
#[allow(unused_imports)]
use kentos_desktop::*;

ctor::declarative::ctor! {
    #[ctor(unsafe)]
    fn register() {
        kentos_desktop_arch::register();
    }
}

mod mixed_notice_tests;
mod program_tests;
mod start_words_tests;
