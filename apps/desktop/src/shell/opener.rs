//! A file opened in the computer's own program for it: a written PDF, a linked picture, a folder, an address. The shell's
//! and the drawing core's windows ask for it here.

use std::path::Path;

/// Opens a file in the system's viewer, or an address in the browser (no package: the
/// platform's own opener), its process waited on beside the app.
#[cfg(not(any(test, feature = "testing")))]
pub(crate) fn open_with_viewer(path: &Path) -> std::io::Result<()> {
    use std::process::Command;
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", ""]).arg(path);
        c
    };
    #[cfg(target_os = "macos")]
    let mut command = {
        let mut c = Command::new("open");
        c.arg(path);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = {
        let mut c = Command::new("xdg-open");
        c.arg(path);
        c
    };
    let mut child = command.spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(any(test, feature = "testing"))]
thread_local! {
    /// The files the tests' app opened in the viewer (none is launched in a test).
    pub(crate) static OPENED: std::cell::RefCell<Vec<std::path::PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(any(test, feature = "testing"))]
pub(crate) fn open_with_viewer(path: &Path) -> std::io::Result<()> {
    OPENED.with(|o| o.borrow_mut().push(path.to_owned()));
    Ok(())
}
