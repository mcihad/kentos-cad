//! The extensions KentOS brings (docs/adr/8057 §129): each a folder under the installation's `eklentiler`, put into
//! the user's registry at a start, so what comes with the program is there without a file or a catalog.
//!
//! - **Given once:** the first start that finds a folder installs it, enabled, with everything it asks for: it comes with
//!   the program the user installed, and runs with no more than the program itself. The user may turn it off, leave a
//!   capability out or remove it; one removed stays removed (it can be put back from the manager).
//! - **It follows the program:** a folder that changed is installed over what the program gave before, whether or not its
//!   version grew (a checkout's folder changes under one version). What the user left out stays left out. A version the
//!   user pinned, and a newer one than the program brings, stay.
//! - **The user's own source stands:** the same id installed from a file, a working folder or an organisation's catalog is
//!   theirs; the program does not write over it (D2).
//! - **Cheap when nothing changed:** a start only looks at the folder's names, sizes and dates; what was given, and what
//!   the folder looked like then, is in `kentos-ile-gelenler.json` beside the registry.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use kentos_extensions::catalog::{self, CatalogEntry};
use kentos_extensions::manifest::{self, Manifest};
use kentos_extensions::version::Version;
use kentos_extensions::{Limits, Problem};
use serde::{Deserialize, Serialize};

use super::{Choice, Registry};
use crate::store::{self, Grant, Source, SourceKind};

/// What was given, beside the registry.
const GIVEN: &str = "kentos-ile-gelenler.json";
const FORMAT: &str = "kentos.bundled-extensions";

/// An extension's folder in the installation.
#[derive(Clone, Debug)]
pub struct Bundled {
    pub folder: PathBuf,
    pub manifest: Manifest,
}

/// What a start put in: a first install, an update from another version, or the same version with other content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub id: String,
    pub name: String,
    pub version: String,
    /// The version installed before; none at the first install.
    pub previous: Option<String>,
    /// Why it was not put in; the next start tries again.
    pub problem: Option<Problem>,
}

/// What the program gave and how its folder looked then.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Given {
    version: String,
    stamp: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GivenFile {
    format: String,
    schema_version: u32,
    given: BTreeMap<String, Given>,
}

/// The extensions in `dir`, the installation's `eklentiler`, by id. A folder without a readable manifest is not one.
pub fn list(dir: &Path) -> Vec<Bundled> {
    let mut found: Vec<Bundled> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter_map(|folder| {
            let text = fs::read_to_string(folder.join(manifest::FILE)).ok()?;
            let manifest = Manifest::read(&text).ok()?;
            Some(Bundled { folder, manifest })
        })
        .collect();
    found.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    found
}

impl Bundled {
    /// Its folder's name, which names it in the manager's list.
    pub fn name(&self) -> String {
        self.folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// Where it comes from, as the registry keeps it. The folder's name, not its path: an installation moves (a mounted
    /// image, a checkout), what it brings stays the same.
    pub fn source(&self) -> Source {
        Source {
            kind: SourceKind::Bundled,
            location: self.name(),
        }
    }

    /// Its package, as an install reads it.
    pub fn package(&self) -> Result<Vec<u8>, Vec<Problem>> {
        let files = store::read_files(&self.folder).map_err(|p| vec![p])?;
        kentos_extensions::pack(&files, &Limits::default()).map(|packed| packed.bytes)
    }

    /// Its files' number, sizes and dates: another stamp, another content.
    fn stamp(&self) -> String {
        let (mut count, mut bytes, mut dates) = (0u64, 0u64, 0u128);
        let mut left = vec![self.folder.clone()];
        while let Some(at) = left.pop() {
            for entry in fs::read_dir(&at).into_iter().flatten().flatten() {
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.is_dir() {
                    left.push(entry.path());
                    continue;
                }
                count += 1;
                bytes += meta.len();
                let date = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                dates = dates.wrapping_add(date);
            }
        }
        format!("{count}.{bytes}.{dates}")
    }
}

/// Those of `dir` that `installed` does not name, as the manager lists a catalog's: read from their packages.
pub fn entries(dir: &Path, installed: impl Fn(&str) -> bool) -> Vec<CatalogEntry> {
    let packages: Vec<(String, Vec<u8>)> = list(dir)
        .into_iter()
        .filter(|b| !installed(&b.manifest.id))
        .filter_map(|b| Some((b.name(), b.package().ok()?)))
        .collect();
    catalog::index("KentOS", &packages, &Limits::default())
        .map(|made| made.packages)
        .unwrap_or_default()
}

fn read_given(root: &Path) -> BTreeMap<String, Given> {
    fs::read_to_string(root.join(GIVEN))
        .ok()
        .and_then(|text| serde_json::from_str::<GivenFile>(&text).ok())
        .filter(|file| file.format == FORMAT)
        .map(|file| file.given)
        .unwrap_or_default()
}

fn write_given(root: &Path, given: BTreeMap<String, Given>) -> Result<(), Problem> {
    let file = GivenFile {
        format: FORMAT.to_owned(),
        schema_version: 1,
        given,
    };
    let text = serde_json::to_string_pretty(&file).unwrap_or_default();
    store::write_atomic(&root.join(GIVEN), text.as_bytes())
}

impl Registry {
    /// Puts in what the installation's folder `dir` brings and the user's registry does not have as it is now, before a
    /// start runs the extensions; says what it did. Nothing on a start without extensions, nor while a culprit is being
    /// looked for: its rounds compare the same set.
    pub fn take_bundled(&mut self, dir: &Path) -> Vec<Taken> {
        if self.options.safe_mode || self.bisect.is_some() {
            return Vec::new();
        }
        let root = self.layout.root.clone();
        let mut given = read_given(&root);
        let mut taken = Vec::new();
        for bundled in list(dir) {
            let id = bundled.manifest.id.clone();
            let stamp = bundled.stamp();
            if !self.wants(&bundled, given.get(&id), &stamp) {
                continue;
            }
            let mut said = Taken {
                name: bundled.manifest.name.clone(),
                version: bundled.manifest.version.clone(),
                previous: None,
                problem: None,
                id,
            };
            match self.put_in(&bundled) {
                Ok(previous) => {
                    said.previous = previous;
                    let now = Given {
                        version: said.version.clone(),
                        stamp,
                    };
                    given.insert(said.id.clone(), now);
                    said.problem = write_given(&root, given.clone()).err();
                }
                Err(problem) => said.problem = Some(problem),
            }
            taken.push(said);
        }
        taken
    }

    /// Whether the program puts `bundled` in now.
    fn wants(&self, bundled: &Bundled, given: Option<&Given>, stamp: &str) -> bool {
        // What the organisation refuses is not tried, nor written down as given: allowed later, it comes.
        let refused = self
            .options
            .policy
            .as_ref()
            .is_some_and(|p| p.refusal(&bundled.manifest, SourceKind::Bundled).is_some());
        if refused {
            return false;
        }
        let Some(entry) = self.file.extensions.get(&bundled.manifest.id) else {
            return given.is_none();
        };
        let older = Version::parse(&bundled.manifest.version) < Version::parse(&entry.active);
        entry.source.kind == SourceKind::Bundled
            && entry.pinned.is_none()
            && !older
            && given.is_none_or(|g| g.stamp != stamp)
    }

    /// Installs `bundled`; the version it took the place of, none at the first install.
    fn put_in(&mut self, bundled: &Bundled) -> Result<Option<String>, Problem> {
        let first = |problems: Vec<Problem>| {
            problems
                .into_iter()
                .next()
                .unwrap_or_else(|| store::problem("registry_invalid", "Paket okunamadı."))
        };
        let bytes = bundled.package().map_err(first)?;
        let id = &bundled.manifest.id;
        let before = self
            .file
            .extensions
            .get(id)
            .map(|e| (e.grant.clone(), e.enabled));
        let asked_before = self.manifest(id).map(Manifest::capabilities);
        // Everything it asks for, but what the user left out of the version before.
        let left_out = |c: &kentos_extensions::manifest::Capability| match (&before, &asked_before)
        {
            (Some((grant, _)), Some(asked)) => asked.contains(c) && !grant.capabilities.contains(c),
            _ => false,
        };
        let choice = Choice {
            grant: Grant {
                capabilities: bundled
                    .manifest
                    .capabilities()
                    .into_iter()
                    .filter(|c| !left_out(c))
                    .collect(),
                python: before.as_ref().is_none_or(|(grant, _)| grant.python),
            },
            enable: before.as_ref().is_none_or(|(_, enabled)| *enabled),
            replace_source: false,
        };
        self.install(&bytes, &bundled.source(), &choice)
            .map(|installed| installed.previous)
            .map_err(first)
    }
}
