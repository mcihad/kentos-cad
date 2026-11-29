//! An institution's own data profile (docs/adr/0558; plan/gis.md CBS-34's remainder).
//!
//! [`import`] is `cad.profiles.import`: a profile or a mapping the user brings, checked and kept as a file of the
//! project's `profiller` folder beside the drawing (written beside its place, read back, then moved there).
//! [`list`] is `cad.profiles.list`: KentOS's profiles, the drawing's and the folder's. [`remove`] is
//! `cad.profiles.remove`: a profile or a mapping the drawing carries inside its file (docs/adr/0735) taken out. A
//! profile or a mapping is kept in the folder or, with `store: drawing`, inside the drawing's own file (the settings'
//! `profileFiles`); of a name both keep, the drawing's is read ([`Shelf`]). [`migrate`] is `cad.profiles.migrate`: the
//! project's data moved from one release of a profile to a later one by the steps the profile lists, as one undo step
//! “Profil göçü”, the values that did not fit reported by value. The shared cases are
//! `fixtures/commands/v1/cad.profiles.{import,list,migrate}.json` (`scripts/fixtures/profile_files_cases.py`).

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use kentos_commands::{
    BUILTIN_PROFILES, CommandResult, CommandWarning, ConvertFail, DataProfile, Entity, FieldDomain,
    LayerField, LossKind, MAPPING_FORMAT, MAPPING_SUFFIX, MAX_LOSS_UIDS, MAX_MAPPING_ITEMS,
    MAX_PROFILE_TEXT_BYTES, MAX_PROJECT_PROFILE_FILES, MULTIPLE_JOIN, MappingClass, MigratedStep,
    MigrationLoss, MigrationStep, PROFILE_FOLDER, PROFILE_FORMAT, PROFILE_SUFFIX, ProfileClass,
    ProfileFileKind, ProfileImported, ProfileListed, ProfileMapping, ProfileRemoved, ProfileSource,
    ProfileStore, ProfilesImport, ProfilesList, ProfilesListed, ProfilesMigrate, ProfilesMigrated,
    ProfilesRemove, ProjectProfileFile, builtin_profile, check_value, fold_name, follow_domains,
    mapping_problem, profile_file_name_ok, profile_problem, trim_white, with_profile_file,
};
use kentos_domain::{Document, Slot};

use crate::ExecutionContext;
use crate::checks::{self, Stop, fail};
use crate::codes;
use crate::profiles::{self, Place};

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod importing;
mod removing;
pub use importing::*;
pub use removing::*;

/// The undo step's name.
pub const STEP: &str = "Profil göçü";

/// The largest profile or mapping file read.
const MOST_BYTES: u64 = 4 * 1024 * 1024;

fn warn(code: &str, message: String, path: Option<String>) -> CommandWarning {
    CommandWarning {
        code: code.into(),
        message,
        path,
    }
}

// ── The project's folder ───────────────────────────────────────────────────────────────────────────────────────

/// The `profiller` folder beside the drawing's file; none when the drawing has no (absolute) file.
pub(crate) fn folder_of(drawing: Option<&str>) -> Option<PathBuf> {
    let t = drawing?.trim();
    let p = Path::new(t);
    if t.is_empty() || !p.is_absolute() {
        return None;
    }
    Some(p.parent()?.join(PROFILE_FOLDER))
}

fn read_json(path: &Path) -> Result<serde_json::Value, String> {
    let len = std::fs::metadata(path)
        .map_err(|e| format!("{} okunamadı: {e}", path.display()))?
        .len();
    if len > MOST_BYTES {
        return Err(format!(
            "{} {} MB; en çok {} MB okunur.",
            path.display(),
            len / 1_048_576,
            MOST_BYTES / 1_048_576
        ));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{} okunamadı: {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("JSON okunamadı: {e}"))
}

/// A profile that holds: its format, its version, and everything else `profile_problem` asks.
fn check_profile(p: &DataProfile) -> Result<(), (&'static str, String)> {
    if p.format != PROFILE_FORMAT {
        return Err((
            codes::UNKNOWN_PROFILE_FORMAT,
            format!("Profilin biçimi “{}”; “{PROFILE_FORMAT}” olmalı.", p.format),
        ));
    }
    if p.version != 1 {
        return Err((
            codes::UNSUPPORTED_PROFILE_VERSION,
            format!(
                "Profilin biçim sürümü {}; bu KentOS 1. sürümü okur.",
                p.version
            ),
        ));
    }
    match profile_problem(p) {
        Some(why) => Err((
            codes::INVALID_PROFILE,
            format!("Veri profili geçersiz: {why}"),
        )),
        None => Ok(()),
    }
}

/// What a mapping must hold without its profile at hand: its format and version, a plain name, a title, classes.
fn mapping_shape(m: &ProfileMapping) -> Result<(), (&'static str, String)> {
    if m.format != MAPPING_FORMAT {
        return Err((
            codes::UNKNOWN_PROFILE_FORMAT,
            format!(
                "Eşlemenin biçimi “{}”; “{MAPPING_FORMAT}” olmalı.",
                m.format
            ),
        ));
    }
    if m.version != 1 {
        return Err((
            codes::UNSUPPORTED_PROFILE_VERSION,
            format!(
                "Eşlemenin biçim sürümü {}; bu KentOS 1. sürümü okur.",
                m.version
            ),
        ));
    }
    let bad = |why: String| {
        Err((
            codes::INVALID_PROFILE_MAPPING,
            format!("Eşleme geçersiz: {why}"),
        ))
    };
    if !profile_file_name_ok(&m.name) {
        return bad(format!(
            "“{}” eşleme adı olamaz: küçük harf, rakam ve tire, en çok 64.",
            m.name
        ));
    }
    if m.title.trim().is_empty() {
        return bad("Eşlemenin başlığı boş olamaz.".into());
    }
    if (m.classes.is_empty() && m.names.is_none()) || m.classes.len() > MAX_MAPPING_ITEMS {
        return bad(format!(
            "Eşlemede 1 ile {MAX_MAPPING_ITEMS} arası sınıf olur."
        ));
    }
    Ok(())
}

/// A JSON value read as a profile or a mapping, by its `format` and `version`.
enum Parsed {
    Profile(Box<DataProfile>),
    Mapping(ProfileMapping),
}

fn parse(value: serde_json::Value) -> Result<Parsed, (&'static str, String)> {
    let format = value
        .get("format")
        .and_then(|f| f.as_str())
        .map(str::to_owned);
    let version = value.get("version").and_then(serde_json::Value::as_u64);
    match format.as_deref() {
        Some(PROFILE_FORMAT) => {
            if version != Some(1) {
                return Err((
                    codes::UNSUPPORTED_PROFILE_VERSION,
                    format!(
                        "Profilin biçim sürümü {}; bu KentOS 1. sürümü okur.",
                        version.map_or("yok".to_owned(), |v| v.to_string())
                    ),
                ));
            }
            let p: DataProfile = serde_json::from_value(value).map_err(|e| {
                (
                    codes::INVALID_PROFILE,
                    format!("Veri profili geçersiz: {e}"),
                )
            })?;
            check_profile(&p)?;
            Ok(Parsed::Profile(Box::new(p)))
        }
        Some(MAPPING_FORMAT) => {
            if version != Some(1) {
                return Err((
                    codes::UNSUPPORTED_PROFILE_VERSION,
                    format!(
                        "Eşlemenin biçim sürümü {}; bu KentOS 1. sürümü okur.",
                        version.map_or("yok".to_owned(), |v| v.to_string())
                    ),
                ));
            }
            let m: ProfileMapping = serde_json::from_value(value).map_err(|e| {
                (
                    codes::INVALID_PROFILE_MAPPING,
                    format!("Eşleme geçersiz: {e}"),
                )
            })?;
            mapping_shape(&m)?;
            Ok(Parsed::Mapping(m))
        }
        _ => Err((
            codes::UNKNOWN_PROFILE_FORMAT,
            format!(
                "Dosyanın biçimi tanınmıyor: veri profili için “{PROFILE_FORMAT}”, eşleme için “{MAPPING_FORMAT}” yazılı olmalı."
            ),
        )),
    }
}

// ── Where the project's profiles are ───────────────────────────────────────────────────────────────────────────

/// Where a project's own profiles and mappings are: inside the drawing (the settings' `profileFiles`, docs/adr/0735)
/// and in the `profiller` folder beside its file (docs/adr/0558). Of a name and kind both have, the drawing's is read.
#[derive(Clone, Copy)]
pub struct Shelf<'a> {
    /// The drawing's own file, an absolute path: its folder is beside it.
    pub drawing: Option<&'a str>,
    /// What the drawing carries, in its order.
    pub carried: &'a [ProjectProfileFile],
}

impl<'a> Shelf<'a> {
    /// The open drawing's: what it carries, and the folder beside its file.
    pub fn of(doc: &'a Document, drawing: Option<&'a str>) -> Self {
        Shelf {
            drawing,
            carried: &doc.settings().profile_files,
        }
    }

    /// The folder alone.
    pub fn folder(drawing: Option<&'a str>) -> Self {
        Shelf {
            drawing,
            carried: &[],
        }
    }

    /// The drawing's profile or mapping of `name`.
    pub fn carried(&self, kind: ProfileFileKind, name: &str) -> Option<&'a ProjectProfileFile> {
        self.carried
            .iter()
            .find(|f| f.kind == kind && f.name == name)
    }

    /// The folder's file of `name`, when it is there.
    pub fn folder_file(&self, kind: ProfileFileKind, name: &str) -> Option<PathBuf> {
        if !profile_file_name_ok(name) {
            return None;
        }
        let path = folder_of(self.drawing)?.join(file_name(kind, name));
        path.is_file().then_some(path)
    }

    /// The names of the profiles or the mappings the drawing carries, for a refusal's words.
    fn carried_names(&self, kind: ProfileFileKind) -> Vec<&'a str> {
        self.carried
            .iter()
            .filter(|f| f.kind == kind)
            .map(|f| f.name.as_str())
            .collect()
    }
}

/// A profile's or a mapping's file name in the folder.
pub fn file_name(kind: ProfileFileKind, name: &str) -> String {
    match kind {
        ProfileFileKind::Profile => format!("{name}{PROFILE_SUFFIX}"),
        ProfileFileKind::Mapping => format!("{name}{MAPPING_SUFFIX}"),
    }
}

/// The words a list of the drawing's profiles (or mappings) adds to a refusal: none when it carries none.
pub(crate) fn carried_words(shelf: Shelf<'_>, kind: ProfileFileKind) -> String {
    let names = shelf.carried_names(kind);
    let what = match kind {
        ProfileFileKind::Profile => "profiller",
        ProfileFileKind::Mapping => "eşlemeler",
    };
    if names.is_empty() {
        String::new()
    } else {
        format!("; çizimin içindeki {what}: {}", names.join(", "))
    }
}

/// What the drawing's copy of `name` is: read from its text as a folder file is read, its name the one it is kept by.
fn read_carried(f: &ProjectProfileFile) -> Result<Parsed, String> {
    let what = match f.kind {
        ProfileFileKind::Profile => "profili",
        ProfileFileKind::Mapping => "eşlemesi",
    };
    let value: serde_json::Value = serde_json::from_str(&f.text).map_err(|e| {
        format!(
            "Çizimin içindeki “{}” {what} JSON olarak okunamadı: {e}",
            f.name
        )
    })?;
    let parsed = parse(value).map_err(|(_, why)| why)?;
    match (&parsed, f.kind) {
        (Parsed::Profile(p), ProfileFileKind::Profile) if p.name != f.name => Err(format!(
            "Çizimin içindeki “{}” profilinin kendi adı “{}”; aynı olmalı.",
            f.name, p.name
        )),
        (Parsed::Mapping(m), ProfileFileKind::Mapping) if m.name != f.name => Err(format!(
            "Çizimin içindeki “{}” eşlemesinin kendi adı “{}”; aynı olmalı.",
            f.name, m.name
        )),
        (Parsed::Mapping(_), ProfileFileKind::Profile) => Err(format!(
            "Çizimin içindeki “{}” bir veri profili değil, eşleme.",
            f.name
        )),
        (Parsed::Profile(_), ProfileFileKind::Mapping) => Err(format!(
            "Çizimin içindeki “{}” bir eşleme değil, veri profili.",
            f.name
        )),
        _ => Ok(parsed),
    }
}

/// The project's profile of `name`: the drawing's copy, else the folder's file; none when neither has one; why not,
/// when the one found does not read or does not hold. The name inside is the one it is kept by.
pub(crate) fn load_profile(shelf: Shelf<'_>, name: &str) -> Result<Option<DataProfile>, String> {
    if !profile_file_name_ok(name) {
        return Ok(None);
    }
    if let Some(f) = shelf.carried(ProfileFileKind::Profile, name) {
        return match read_carried(f)? {
            Parsed::Profile(p) => Ok(Some(*p)),
            Parsed::Mapping(_) => unreachable!("read_carried holds the kind"),
        };
    }
    let Some(path) = shelf.folder_file(ProfileFileKind::Profile, name) else {
        return Ok(None);
    };
    match parse(read_json(&path)?).map_err(|(_, why)| why)? {
        Parsed::Profile(p) if p.name == name => Ok(Some(*p)),
        Parsed::Profile(p) => Err(format!(
            "{} dosyasının içindeki profilin adı “{}”; dosya adıyla aynı olmalı.",
            path.display(),
            p.name
        )),
        Parsed::Mapping(_) => Err(format!(
            "{} bir veri profili değil, eşleme.",
            path.display()
        )),
    }
}

/// The project's mapping of `name`, as [`load_profile`] reads a profile.
pub(crate) fn load_mapping(shelf: Shelf<'_>, name: &str) -> Result<Option<ProfileMapping>, String> {
    if !profile_file_name_ok(name) {
        return Ok(None);
    }
    if let Some(f) = shelf.carried(ProfileFileKind::Mapping, name) {
        return match read_carried(f)? {
            Parsed::Mapping(m) => Ok(Some(m)),
            Parsed::Profile(_) => unreachable!("read_carried holds the kind"),
        };
    }
    let Some(path) = shelf.folder_file(ProfileFileKind::Mapping, name) else {
        return Ok(None);
    };
    match parse(read_json(&path)?).map_err(|(_, why)| why)? {
        Parsed::Mapping(m) if m.name == name => Ok(Some(m)),
        Parsed::Mapping(m) => Err(format!(
            "{} dosyasının içindeki eşlemenin adı “{}”; dosya adıyla aynı olmalı.",
            path.display(),
            m.name
        )),
        Parsed::Profile(_) => Err(format!(
            "{} bir eşleme değil, veri profili.",
            path.display()
        )),
    }
}

/// A profile by name: KentOS's, else the drawing's copy, else the folder's file.
pub fn find_profile(shelf: Shelf<'_>, name: &str) -> Option<DataProfile> {
    builtin_profile(name).or_else(|| load_profile(shelf, name).ok().flatten())
}

/// A project's mapping by name: the drawing's copy, else the folder's file.
pub fn find_mapping(shelf: Shelf<'_>, name: &str) -> Option<ProfileMapping> {
    load_mapping(shelf, name).ok().flatten()
}

// ── List ────────────────────────────────────────────────────────────────────────────────────────────────────────

pub mod list {
    use super::*;

    /// What the list says of one of the project's profiles or mappings, read or not.
    fn item(
        shelf: Shelf<'_>,
        kind: ProfileFileKind,
        source: ProfileSource,
        name: &str,
        path: Option<&Path>,
        loaded: Result<Parsed, String>,
    ) -> ProfileListed {
        let mut item = ProfileListed {
            kind,
            source,
            name: name.to_owned(),
            title: String::new(),
            release: 0,
            classes: 0,
            migrations: 0,
            profile: None,
            path: path.map(|p| p.display().to_string()),
            problem: None,
            shadowed: false,
        };
        match loaded {
            Ok(Parsed::Profile(p)) => {
                item.title = p.title.clone();
                item.release = p.release;
                item.classes = p.classes.len() as u32;
                item.migrations = p.migrations.len() as u32;
            }
            Ok(Parsed::Mapping(m)) => {
                item.title = m.title.clone();
                item.classes = m.classes.len() as u32;
                // A mapping that does not hold for its profile is listed with why.
                item.problem =
                    find_profile(shelf, &m.profile).and_then(|p| mapping_problem(&m, &p));
                item.profile = Some(m.profile.clone());
            }
            Err(why) => item.problem = Some(why),
        }
        item
    }

    /// The built-in profiles, the drawing's and the folder's files (a window reads them as the command does).
    pub fn run(carried: &[ProjectProfileFile], input: &ProfilesList) -> ProfilesListed {
        let shelf = Shelf {
            drawing: input.drawing.as_deref(),
            carried,
        };
        let mut items = Vec::new();
        for (name, _) in BUILTIN_PROFILES {
            let Some(p) = builtin_profile(name) else {
                continue;
            };
            items.push(ProfileListed {
                kind: ProfileFileKind::Profile,
                source: ProfileSource::Builtin,
                name: (*name).to_owned(),
                title: p.title.clone(),
                release: p.release,
                classes: p.classes.len() as u32,
                migrations: p.migrations.len() as u32,
                profile: None,
                path: None,
                problem: None,
                shadowed: false,
            });
        }
        for f in carried {
            items.push(item(
                shelf,
                f.kind,
                ProfileSource::Drawing,
                &f.name,
                None,
                read_carried(f),
            ));
        }
        let folder = folder_of(input.drawing.as_deref());
        if let Some(dir) = &folder
            && let Ok(read) = std::fs::read_dir(dir)
        {
            let mut found: Vec<(String, ProfileFileKind, PathBuf)> = Vec::new();
            for entry in read.flatten() {
                let file = entry.file_name().to_string_lossy().into_owned();
                let (name, kind) = if let Some(n) = file.strip_suffix(PROFILE_SUFFIX) {
                    (n, ProfileFileKind::Profile)
                } else if let Some(n) = file.strip_suffix(MAPPING_SUFFIX) {
                    (n, ProfileFileKind::Mapping)
                } else {
                    continue;
                };
                if name.is_empty() || !entry.path().is_file() {
                    continue;
                }
                found.push((name.to_owned(), kind, entry.path()));
            }
            found.sort_by(|a, b| (a.0.as_str(), a.1).cmp(&(b.0.as_str(), b.1)));
            let only_folder = Shelf::folder(input.drawing.as_deref());
            for (name, kind, path) in found {
                let loaded = match kind {
                    ProfileFileKind::Profile => load_profile(only_folder, &name)
                        .and_then(|o| o.ok_or_else(|| "dosya okunamadı".to_owned()))
                        .map(|p| Parsed::Profile(Box::new(p))),
                    ProfileFileKind::Mapping => load_mapping(only_folder, &name)
                        .and_then(|o| o.ok_or_else(|| "dosya okunamadı".to_owned()))
                        .map(Parsed::Mapping),
                };
                let mut listed = item(
                    shelf,
                    kind,
                    ProfileSource::Project,
                    &name,
                    Some(&path),
                    loaded,
                );
                listed.shadowed = shelf.carried(kind, &name).is_some();
                items.push(listed);
            }
        }
        ProfilesListed {
            items,
            folder: folder.map(|f| f.display().to_string()),
        }
    }

    pub fn validate(_cx: &ExecutionContext<'_>, _input: &ProfilesList) -> CommandResult<()> {
        CommandResult::Completed {
            output: (),
            warnings: Vec::new(),
        }
    }

    pub fn plan(cx: &ExecutionContext<'_>, input: &ProfilesList) -> CommandResult<ProfilesListed> {
        CommandResult::Completed {
            output: run(&cx.doc.settings().profile_files, input),
            warnings: Vec::new(),
        }
    }

    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: ProfilesList,
    ) -> CommandResult<ProfilesListed> {
        CommandResult::Completed {
            output: run(&cx.doc.settings().profile_files, &input),
            warnings: Vec::new(),
        }
    }
}
