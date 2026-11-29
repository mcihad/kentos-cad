//! EK-9's model quality control form's rows (docs/adr/8074 §3) for the commands that write the form again (Ruhsat
//! takımı, `cad.sheets.permit`): the answers are the standards package's, a Python rule the application layer does not
//! run. A program that runs it (the desktop, the MCP server, the Python module) registers the rows once at start
//! (`kentos_headless::quality_form::register`); where none is registered, a set whose drawing has the form is refused.

use std::sync::OnceLock;

use kentos_domain::Document;

/// The form's rows under its header for the drawing as it is now.
pub type FormRows = fn(&Document) -> Result<Vec<Vec<String>>, String>;

static ROWS: OnceLock<FormRows> = OnceLock::new();

/// Registers the host's rows; the first registration stays.
pub fn register(rows: FormRows) {
    let _ = ROWS.set(rows);
}

/// Why the form is not written: this program runs no standards package.
pub const NO_RULES: &str = "Bu ortam standart paketlerini çalıştırmıyor; model kalite kontrol formunun yanıtları \
                            yazılamaz. Takımı masaüstünden, MCP sunucusundan ya da Python'dan kurun.";

/// The form's rows for `doc` by the registered host, [`NO_RULES`] without one.
pub fn rows(doc: &Document) -> Result<Vec<Vec<String>>, String> {
    match ROWS.get() {
        Some(rows) => rows(doc),
        None => Err(NO_RULES.to_owned()),
    }
}
