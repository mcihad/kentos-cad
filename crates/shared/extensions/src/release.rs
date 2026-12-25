//! What a package's Python lock installs: each locked package's version, source, files and upload time, read from the
//! package's own `pyproject.toml` and `uv.lock`. The install review lists them, an update's difference and the
//! organisation's policy (the least package age, the pinned indexes) read them (docs/adr/8057 §81, §85).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::integrity::sha256_hex;
use crate::manifest::PythonProject;
use crate::python::{Toml, normalized, parse_toml};

/// The index most packages come from: a package from it is named by its version alone.
const DEFAULT_INDEX: &str = "registry https://pypi.org/simple";

/// A package the lock installs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LockedPackage {
    pub version: String,
    /// Where it comes from, as the lock says: `registry https://pypi.org/simple`, `git https://…`.
    pub source: String,
    /// The SHA-256 of its distribution files' hashes, sorted: the same version with other files differs.
    pub files: String,
    /// When its newest file was put on the index, as the lock says it (`upload-time`, RFC 3339); none when the lock
    /// does not say (a repository's, an address's). What the organisation's least package age reads (docs/adr/8057 §85).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploaded: Option<String>,
}

impl LockedPackage {
    /// From the Python Package Index, as most packages are.
    pub fn from_the_index(&self) -> bool {
        self.source == DEFAULT_INDEX
    }
}

/// What a Python project's lock installs, the project itself left out, by normalised name: the install review's list
/// and an update's difference (docs/adr/8057 §81). None when its files are missing or not read.
pub fn locked_packages(
    project: &PythonProject,
    files: &BTreeMap<String, Vec<u8>>,
) -> Option<BTreeMap<String, LockedPackage>> {
    let own = match toml(files, &project.project_file)? {
        Toml::Table(root) => match root.get("project") {
            Some(Toml::Table(p)) => match p.get("name") {
                Some(Toml::Str(name)) => Some(normalized(name)),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    };
    let mut packages = BTreeMap::new();
    if let Toml::Table(root) = toml(files, &project.lock_file)?
        && let Some(Toml::Array(list)) = root.get("package")
    {
        for entry in list {
            let Toml::Table(p) = entry else { continue };
            let Some(Toml::Str(name)) = p.get("name") else {
                continue;
            };
            let name = normalized(name);
            if own.as_deref() == Some(name.as_str()) {
                continue;
            }
            let version = match p.get("version") {
                Some(Toml::Str(v)) => v.clone(),
                _ => String::new(),
            };
            let package = LockedPackage {
                version,
                source: source(p.get("source")),
                files: distribution_hashes(p),
                uploaded: newest_upload(p),
            };
            packages.insert(name, package);
        }
    }
    Some(packages)
}

fn text<'a>(files: &'a BTreeMap<String, Vec<u8>>, path: &str) -> Option<&'a str> {
    files.get(path).and_then(|b| std::str::from_utf8(b).ok())
}

fn toml(files: &BTreeMap<String, Vec<u8>>, path: &str) -> Option<Toml> {
    parse_toml(text(files, path)?).ok()
}

/// A lock entry's `source` table as one line: `registry https://pypi.org/simple`.
fn source(value: Option<&Toml>) -> String {
    match value {
        Some(Toml::Table(table)) => table
            .iter()
            .map(|(kind, v)| match v {
                Toml::Str(s) => format!("{kind} {s}"),
                other => format!("{kind} {}", canonical(other)),
            })
            .collect::<Vec<_>>()
            .join(", "),
        Some(other) => canonical(other),
        None => String::new(),
    }
}

/// The newest `upload-time` of a package's files, compared as instants (the lock writes fractions of a second with
/// as many digits as it has, so the text alone does not order them).
fn newest_upload(package: &BTreeMap<String, Toml>) -> Option<String> {
    let wheels: &[Toml] = match package.get("wheels") {
        Some(Toml::Array(wheels)) => wheels,
        _ => &[],
    };
    package
        .get("sdist")
        .into_iter()
        .chain(wheels)
        .filter_map(|file| match file {
            Toml::Table(f) => match f.get("upload-time") {
                Some(Toml::Str(at)) => seconds_of(at).map(|s| (s, at.clone())),
                _ => None,
            },
            _ => None,
        })
        .max_by_key(|(s, _)| *s)
        .map(|(_, at)| at)
}

/// Seconds since 1970 of an RFC 3339 instant in UTC (`2026-10-10T20:05:31.422Z`); its fraction left out.
pub fn seconds_of(at: &str) -> Option<i64> {
    let b = at.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let num = |from: usize, to: usize| at.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (hour, minute, second) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    if !at.ends_with('Z') || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Days from 1970-01-01 (Howard Hinnant's days_from_civil).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn distribution_hashes(package: &BTreeMap<String, Toml>) -> String {
    let wheels: &[Toml] = match package.get("wheels") {
        Some(Toml::Array(wheels)) => wheels,
        _ => &[],
    };
    let mut hashes: Vec<&str> = package
        .get("sdist")
        .into_iter()
        .chain(wheels)
        .filter_map(|file| match file {
            Toml::Table(f) => match f.get("hash") {
                Some(Toml::Str(hash)) => Some(hash.as_str()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    hashes.sort_unstable();
    sha256_hex(hashes.join("\n").as_bytes())
}

/// A TOML value written one way, tables in key order: what two files' contents are compared by.
fn canonical(value: &Toml) -> String {
    fn write(value: &Toml, out: &mut String) {
        let quoted = |s: &str| serde_json::to_string(s).unwrap_or_default();
        match value {
            Toml::Str(s) => out.push_str(&quoted(s)),
            Toml::Int(i) => out.push_str(&i.to_string()),
            Toml::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Toml::Other(s) => {
                out.push('~');
                out.push_str(&quoted(s));
            }
            Toml::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write(item, out);
                }
                out.push(']');
            }
            Toml::Table(table) => {
                out.push('{');
                for (i, (key, item)) in table.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    out.push_str(&quoted(key));
                    out.push(':');
                    write(item, out);
                }
                out.push('}');
            }
        }
    }
    let mut out = String::new();
    write(value, &mut out);
    out
}

#[cfg(test)]
mod tests {
    /// An instant read as the lock writes it: the newest of a package's files, fractions of any length (docs/adr/8057 §85).
    #[test]
    fn an_upload_time_is_read_as_an_instant() {
        assert_eq!(super::seconds_of("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            super::seconds_of("2026-11-16T00:00:00Z"),
            Some(1_794_787_200)
        );
        assert_eq!(
            super::seconds_of("2000-03-01T12:30:15.5Z"),
            Some(951_913_815)
        );
        assert_eq!(super::seconds_of("2026-11-16"), None);
        assert_eq!(super::seconds_of("2026-13-01T00:00:00Z"), None);
        let lock = "version = 1\nrevision = 3\nrequires-python = \">=3.12\"\n\n[[package]]\nname = \"proje\"\nversion = \"0.1.0\"\n\
                    source = { virtual = \".\" }\ndependencies = [{ name = \"ornek\" }]\n\n[[package]]\nname = \"ornek\"\n\
                    version = \"1.0\"\nsource = { registry = \"https://pypi.org/simple\" }\nsdist = { url = \"https://x/o.tar.gz\", \
                    hash = \"sha256:aa\", size = 1, upload-time = \"2026-10-10T20:02:43.45Z\" }\nwheels = [\n    { url = \
                    \"https://x/o.whl\", hash = \"sha256:bb\", size = 1, upload-time = \"2026-10-10T20:02:43.4Z\" },\n    { url = \
                    \"https://x/o2.whl\", hash = \"sha256:cc\", size = 1, upload-time = \"2026-10-10T20:05:31.422Z\" },\n]\n";
        let project = crate::manifest::PythonProject {
            project_file: "pyproject.toml".into(),
            lock_file: "uv.lock".into(),
            optional_features: Default::default(),
        };
        let files = std::collections::BTreeMap::from([
            (
                "pyproject.toml".to_owned(),
                b"[project]\nname = \"proje\"\nversion = \"0.1.0\"\n".to_vec(),
            ),
            ("uv.lock".to_owned(), lock.as_bytes().to_vec()),
        ]);
        let packages = super::locked_packages(&project, &files).expect("read");
        assert_eq!(
            packages["ornek"].uploaded.as_deref(),
            Some("2026-10-10T20:05:31.422Z")
        );
    }
}
