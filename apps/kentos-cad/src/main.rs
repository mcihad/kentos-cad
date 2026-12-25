//! The program: `kentos-cad [--eklentisiz] [dosya]`, and its own words (`snapshot`, `kullan`). The architecture
//! package's parts are registered before the window starts (docs/adr/9199 §3.1).

fn main() -> std::process::ExitCode {
    kentos_desktop_arch::register();
    kentos_desktop::program_main(std::env::args_os())
}
