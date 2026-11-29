//! A table file's reading refused (plan/bakim.md BK-54): a table the input names that the file lacks, told apart from
//! a file that does not read, so a command answers `table_not_found` at the name's place without reading the words of
//! the refusal. The words are the same as before: “X” tablosu dosyada yok.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableFault {
    /// The table the input names is not in the file.
    Missing(String),
    /// The file does not read: why.
    Unreadable(String),
}

impl fmt::Display for TableFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableFault::Missing(table) => write!(f, "“{table}” tablosu dosyada yok"),
            TableFault::Unreadable(why) => f.write_str(why),
        }
    }
}

impl From<String> for TableFault {
    fn from(why: String) -> Self {
        TableFault::Unreadable(why)
    }
}

impl From<TableFault> for String {
    fn from(fault: TableFault) -> Self {
        fault.to_string()
    }
}
