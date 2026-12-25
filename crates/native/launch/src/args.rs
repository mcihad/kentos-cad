//! The command line that starts the program: `kentos-cad [--eklentisiz] [dosya]`, read with [`parse`]; the program's own
//! words (`snapshot`, `kullan`) are its own and come before this.

use std::ffi::OsString;
use std::path::PathBuf;

/// The flag that starts without extensions (docs/adr/8057 §3): not a file to open.
pub const SAFE_FLAG: &str = "--eklentisiz";

/// What the program was started with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Launch {
    /// A file to open.
    pub path: Option<PathBuf>,
    /// Started without extensions (`--eklentisiz`).
    pub safe: bool,
}

/// Reads the arguments after the program's name. A second file is refused with a sentence that says why and what to do
/// instead.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Launch, String> {
    let mut launch = Launch::default();
    for arg in args {
        if arg == SAFE_FLAG {
            launch.safe = true;
        } else if launch.path.is_some() {
            return Err(format!(
                "Tek dosya açılır; “{}” fazla. Öbür dosyayı program açıkken Dosya → Aç ile açın.",
                arg.to_string_lossy()
            ));
        } else {
            launch.path = Some(PathBuf::from(arg));
        }
    }
    Ok(launch)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(args: &[&str]) -> Vec<OsString> {
        args.iter().map(OsString::from).collect()
    }

    #[test]
    fn a_file_and_the_flag_in_either_order() {
        let want = Launch {
            path: Some(PathBuf::from("/a/paket.kek")),
            safe: true,
        };
        // Without extensions is a flag, not a file (it was read as one, the program then tried to open
        // “--eklentisiz”).
        assert_eq!(
            parse(os(&["--eklentisiz", "/a/paket.kek"])),
            Ok(want.clone())
        );
        assert_eq!(parse(os(&["/a/paket.kek", "--eklentisiz"])), Ok(want));
        assert_eq!(parse(os(&[])), Ok(Launch::default()));
    }

    #[test]
    fn a_second_file_is_refused_with_its_name() {
        let e = parse(os(&["a.kcad", "b.kcad"])).expect_err("two files");
        assert!(e.contains("“b.kcad” fazla"), "{e}");
    }
}
