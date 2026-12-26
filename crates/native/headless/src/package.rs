//! Paketle (`file.package`, docs/adr/0506): the project with the files it uses, in one folder. The plan walks the
//! drawing's snapshot for every linked file (linked images and rasters with their world files, point cloud files, linked
//! tables, attachments), names each copy once under `veri/`, rewrites the links to the copies and encodes the project
//! file; the write copies the files into a temporary folder, reads each back against its SHA-256, writes the project
//! file whole and renames the folder into place. Missing files and addresses stay as they are, each said.
//!
//! External references' sources go too (docs/adr/0350 §4), byte for byte so their digests hold; linked images and
//! rasters, and the sources, are looked for with the project's search paths (`links::find_in`). A text style drawn in a
//! substitute face is said as left out; KentOS's own faces come with it. `paket.json` lists all of it. `leaveOut` keeps
//! an object's files or an external reference's source out (docs/adr/0596 §3, `package_leave`).
//!
//! A layer of an earlier project bound to a GeoPackage or a database keeps its link as the file says it: its source is
//! not read, not copied and is said as left.
//!
//! Asked (`exchange`, docs/adr/2780), the package's objects go in DXF too, made and tried back in the scratch folder
//! (`package_exchange`) and copied into `devir/` like the rest; its matrix in the answer and `paket.json`.
//!
//! The grids the project names (docs/adr/3180: the datum choices' NTv2 grids, the heights' geoid model, the survey
//! campaigns' velocity grids) go from the device's grid library into `izgaralar/` under their SHA-256, their notes
//! beside them; a grid named without its SHA-256 or not kept on this device is left out, said.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use kentos_commands::encoding::{sha256_hex, sha256_reader_hex};
use kentos_commands::{
    CommandWarning, DocumentSnapshotV2, FontMatch, FontsReport, LeftWhy, MAX_PACKAGE_NAME,
    PackageLeft, PackageProject, PackageWay, PackagedFile, PackagedKind, ProjectPackaged,
    SourceKind, codes,
};
use kentos_domain::Document;
use kentos_native_application::links::find_in;
use serde_json::Value;

use crate::file_commands::Refused;
use crate::files;
use crate::package_leave::{Leave, Scratch};

/// The folder the copies go into, in the package.
const DATA: &str = "veri";

/// The folder the grids go into, in the package (docs/adr/3180), as the device's library names them.
const GRIDS: &str = "izgaralar";

/// The manifest's name in the package and its format (docs/adr/0350 §4).
pub const MANIFEST: &str = "paket.json";
pub const MANIFEST_FORMAT: &str = "kentos.package/1";

/// A raster's files beside it, by the extension added to its stem or to its whole name.
const WORLD_FILES: &[&str] = &[
    "wld", "pgw", "pngw", "jgw", "jpgw", "jpegw", "tfw", "tifw", "tiffw", "gfw", "bpw",
];
const WHOLE_NAME_SIDECARS: &[&str] = &["aux.xml", "ovr"];

fn refuse(code: &str, message: impl Into<String>, path: &str) -> Refused {
    Box::new(kentos_commands::CommandError {
        code: code.to_owned(),
        message: message.into(),
        path: Some(path.to_owned()),
        ..Default::default()
    })
}

/// A package planned: what to write and where.
pub struct Planned {
    pub output: ProjectPackaged,
    pub warnings: Vec<CommandWarning>,
    target: PathBuf,
    name: String,
    project: Vec<u8>,
    manifest: Vec<u8>,
    /// Each copy: the file it is copied from and its path in the package.
    copies: Vec<(PathBuf, String)>,
    /// The open files, made for the plan; removed with it (docs/adr/2780).
    _scratch: Option<Scratch>,
}

impl Planned {
    pub(crate) fn manifest_bytes(&self) -> &[u8] {
        &self.manifest
    }
}

/// The copies named so far.
#[derive(Default)]
pub(crate) struct Copies {
    /// A file copied (its path as found) → its index in `list`.
    by_source: BTreeMap<PathBuf, usize>,
    /// Names taken in `veri/`, folded to lower case (a case-insensitive disk keeps them apart too).
    names: BTreeSet<String>,
    list: Vec<(PathBuf, String, PackagedKind, u32)>,
    /// An open file made for the package (its path in it, docs/adr/2780) → the command that wrote it.
    made: BTreeMap<String, String>,
}

impl Copies {
    /// The package path of `from`'s copy, named once: `veri/name`, `veri/name-2` … when the name is another file's.
    pub(crate) fn take(&mut self, from: &Path, kind: PackagedKind) -> String {
        if let Some(&i) = self.by_source.get(from) {
            self.list[i].3 += 1;
            return self.list[i].1.clone();
        }
        let file = from
            .file_name()
            .map_or_else(|| "dosya".to_owned(), |n| n.to_string_lossy().into_owned());
        let (stem, ext) = match file.rfind('.') {
            Some(i) if i > 0 => (file[..i].to_owned(), file[i..].to_owned()),
            _ => (file.clone(), String::new()),
        };
        let mut name = file.clone();
        let mut n = 2;
        while self.names.contains(&name.to_lowercase()) {
            name = format!("{stem}-{n}{ext}");
            n += 1;
        }
        self.names.insert(name.to_lowercase());
        let rel = format!("{DATA}/{name}");
        self.by_source.insert(from.to_path_buf(), self.list.len());
        self.list.push((from.to_path_buf(), rel.clone(), kind, 1));
        rel
    }

    /// A raster's world and auxiliary files beside `from`, copied under the names its copy `rel` gives them.
    fn sidecars(&mut self, from: &Path, rel: &str) {
        let Some(dir) = from.parent() else {
            return;
        };
        let file = from
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let stem = Path::new(&file)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let copy = rel.rsplit('/').next().unwrap_or(rel).to_owned();
        let copy_stem = Path::new(&copy)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut found: Vec<(PathBuf, String)> = Vec::new();
        for ext in WORLD_FILES {
            for e in [ext.to_string(), ext.to_uppercase()] {
                let p = dir.join(format!("{stem}.{e}"));
                if p.is_file() {
                    found.push((p, format!("{copy_stem}.{ext}")));
                    break;
                }
            }
        }
        for ext in WHOLE_NAME_SIDECARS {
            let p = dir.join(format!("{file}.{ext}"));
            if p.is_file() {
                found.push((p, format!("{copy}.{ext}")));
            }
        }
        for (p, name) in found {
            if self.by_source.contains_key(&p) || !self.names.insert(name.to_lowercase()) {
                continue;
            }
            self.by_source.insert(p.clone(), self.list.len());
            self.list
                .push((p, format!("{DATA}/{name}"), PackagedKind::Sidecar, 1));
        }
    }
}

/// The project file's name: `name`, else the drawing's; a DWG unless the name says DXF.
fn file_name(input: &PackageProject, doc: &Document) -> Result<String, Refused> {
    let given = input.name.as_deref().map(str::trim);
    let base = match given {
        Some(n) => {
            if n.is_empty() || n == "." || n == ".." || n.contains(['/', '\\', '\0']) {
                return Err(refuse(
                    codes::INVALID_FILE_PATH,
                    format!("“{n}” bir dosya adı değil; klasör ayırıcısı olmadan bir ad verin."),
                    "name",
                ));
            }
            n.to_owned()
        }
        None => {
            let cleaned: String = doc
                .name()
                .chars()
                .map(|c| {
                    if matches!(c, '/' | '\\' | ':' | '\0') || c.is_control() {
                        '-'
                    } else {
                        c
                    }
                })
                .collect();
            let cleaned = cleaned.trim().trim_matches('.').to_owned();
            if cleaned.is_empty() {
                "proje".to_owned()
            } else {
                cleaned
            }
        }
    };
    let name = if crate::cad_save::CadFile::of(Path::new(&base)).is_some() {
        base
    } else {
        format!("{base}.dwg")
    };
    if name.chars().count() > MAX_PACKAGE_NAME {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!("Proje dosyasının adı {MAX_PACKAGE_NAME} harften uzun."),
            "name",
        ));
    }
    Ok(name)
}

/// The folder: absolute, its parent there, itself not there or an empty folder.
pub(crate) fn target(path: &str) -> Result<PathBuf, Refused> {
    let p = Path::new(path);
    if path.trim().is_empty() || !p.is_absolute() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!("“{path}” mutlak bir klasör yolu değil; paketin klasörünün tam yolunu verin."),
            "path",
        ));
    }
    if !p.parent().is_some_and(Path::is_dir) {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "{path} klasörünün bulunacağı klasör yok; önce onu açın ya da başka bir yol verin."
            ),
            "path",
        ));
    }
    if p.exists() {
        let empty = p.is_dir() && fs::read_dir(p).is_ok_and(|mut d| d.next().is_none());
        if !empty {
            return Err(refuse(
                codes::FILE_EXISTS,
                format!(
                    "{path} var ve boş bir klasör değil; paket boş ya da olmayan bir klasöre yapılır."
                ),
                "path",
            ));
        }
    }
    Ok(p.to_path_buf())
}

/// A linked file's place: absolute as kept, else from the project's folder; none when relative and no folder.
fn place(kept: &str, from: Option<&Path>) -> Option<PathBuf> {
    let p = Path::new(kept);
    if p.is_absolute() {
        return Some(p.to_path_buf());
    }
    from.map(|f| f.join(p))
}

/// The plan: the copies named, the links rewritten, the project file encoded.
pub fn plan(doc: &Document, input: &PackageProject) -> Result<Planned, Refused> {
    plan_reading(doc, input, true)
}

/// [`plan`]; `read`: whether the open files are made (a validate makes none, docs/adr/2780).
pub fn plan_reading(
    doc: &Document,
    input: &PackageProject,
    read: bool,
) -> Result<Planned, Refused> {
    let target = target(&input.path)?;
    plan_at(doc, input, target, read)
}
/// A child delivery is planned before its parent is exposed; encoded absolute links name the final child.
pub(crate) fn plan_nested(doc: &Document, input: &PackageProject) -> Result<Planned, Refused> {
    let outer = target(&input.path)?;
    plan_at(doc, input, outer.join("kaynaklar"), true)
}
fn plan_at(
    doc: &Document,
    input: &PackageProject,
    target: PathBuf,
    read: bool,
) -> Result<Planned, Refused> {
    let name = file_name(input, doc)?;
    let from = match input.from.as_deref() {
        Some(f) if !(Path::new(f).is_absolute() && Path::new(f).is_dir()) => {
            return Err(refuse(
                codes::INVALID_FILE_PATH,
                format!(
                    "“{f}” var olan bir klasörün mutlak yolu değil; proje dosyasının klasörünü verin."
                ),
                "from",
            ));
        }
        Some(f) => Some(PathBuf::from(f)),
        None => None,
    };
    // A bound layer's source is never read here: only its link, kept as it is.
    for (way, at) in [
        (input.geopackages, "geopackages"),
        (input.databases, "databases"),
    ] {
        if way.is_some_and(|w| w != PackageWay::Keep) {
            return Err(refuse(
                codes::INVALID_INPUT,
                "Bağlı katmanın kaynağını (GeoPackage, veritabanı) pakete kopyalamak ya da gömmek desteklenmiyor: \
                 bağ olduğu gibi kalır. Alanı vermeyin ya da keep verin.",
                at,
            ));
        }
    }
    // What is left out (docs/adr/0596 §3).
    let leave = Leave::read(doc, &input.leave_out)?;
    // The open files' question (docs/adr/2780): its tolerance and layers, before anything is made.
    if let Some(ask) = &input.exchange {
        crate::package_exchange::asked(doc, ask)?;
    }
    let snapshot = doc.to_snapshot_v2();
    let mut value = serde_json::to_value(&snapshot)
        .map_err(|e| refuse(codes::FILE_UNWRITABLE, e.to_string(), "path"))?;
    let mut copies = Copies::default();
    let mut left: Vec<PackageLeft> = Vec::new();
    let from_ref = from.as_deref();
    let search = doc.settings().xref_paths.clone();
    // The references' sources the package copies, for the resources they define (docs/adr/1111 §1).
    let mut sources_found: Vec<(String, PathBuf)> = Vec::new();
    // Objects, the drawing's (named by their lasting ids) and the blocks' (by the block's id).
    let uids: Vec<String> = snapshot.uids.iter().map(ToString::to_string).collect();
    if let Some(Value::Array(list)) = value.get_mut("entities") {
        for (k, e) in list.iter_mut().enumerate() {
            let at = uids.get(k).cloned().unwrap_or_default();
            let out = leave.objects.contains(&at);
            walk_entity(e, &at, out, from_ref, &search, &mut copies, &mut left);
        }
    }
    if let Some(Value::Array(blocks)) = value.get_mut("blocks") {
        for b in blocks.iter_mut() {
            // An external reference: its source copied, its link the copy; its content is the source's.
            if b.get("xref").is_some_and(Value::is_object) {
                let name = b
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                if let Some(x) = b.get_mut("xref") {
                    if leave.xrefs.contains(&name) {
                        left.push(PackageLeft {
                            kind: PackagedKind::Xref,
                            path: x
                                .get("path")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned(),
                            why: LeftWhy::Excluded,
                            at: format!("xref:{name}"),
                            objects: None,
                        });
                    } else {
                        xref(
                            x,
                            &name,
                            from_ref,
                            &search,
                            &target,
                            &mut copies,
                            &mut left,
                            &mut sources_found,
                        );
                    }
                }
                continue;
            }
            let at = format!(
                "blok:{}",
                b.get("id").and_then(Value::as_str).unwrap_or_default()
            );
            if let Some(Value::Array(list)) = b.get_mut("entities") {
                for e in list.iter_mut() {
                    walk_entity(e, &at, false, from_ref, &search, &mut copies, &mut left);
                }
            }
        }
    }
    // The links of bound layers in earlier projects, kept as they are and said.
    for link in &doc.settings().sources {
        left.push(PackageLeft {
            kind: PackagedKind::Source,
            path: link.path.clone(),
            why: if link.kind == SourceKind::Postgis {
                LeftWhy::Database
            } else {
                LeftWhy::Kept
            },
            at: link.id.clone(),
            objects: None,
        });
    }
    if let Some(Value::Array(layers)) = value.get("layers") {
        data_links(layers, &mut left);
    }
    grid_files(
        &value,
        kentos_native_application::crs_models::device_dir().as_deref(),
        &mut copies,
        &mut left,
    );
    // The typefaces: KentOS's own faces come with it; a style naming another is drawn in a substitute.
    let (fonts, _) = kentos_native_application::fonts_report::report(doc, &FontsReport::default());
    for f in &fonts.styles {
        if matches!(f.how, FontMatch::Shx | FontMatch::Missing) && !f.embedded {
            left.push(PackageLeft {
                kind: PackagedKind::Font,
                path: f.file.clone().unwrap_or_default(),
                why: LeftWhy::Substituted,
                at: format!("stil:{}", f.name),
                objects: None,
            });
        }
    }
    let packed: DocumentSnapshotV2 = serde_json::from_value(value).map_err(|e| {
        refuse(
            codes::FILE_UNWRITABLE,
            format!("paketin projesi kurulamadı: {e}"),
            "path",
        )
    })?;
    let kind = crate::cad_save::CadFile::of(Path::new(&name))
        .ok_or_else(|| refuse(codes::INVALID_FILE_PATH, crate::cad_save::NOT_SAVED, "name"))?;
    let project = crate::cad_save::of_snapshot(packed, kind).map_err(|e| {
        refuse(
            codes::FILE_UNWRITABLE,
            format!("paketin projesi yazılamadı: {}", e.message),
            "path",
        )
    })?;
    // The open files (docs/adr/2780): the package's objects (what is left out stays out) in each format asked, made and
    // tried back in the scratch folder, then copied like every other file. A validate makes none.
    let mut exchange = None;
    let mut scratch: Option<Scratch> = None;
    if let (Some(ask), true) = (&input.exchange, read) {
        let dir = scratch.insert(Scratch::new()?).0.clone();
        let stem = Path::new(&name)
            .file_stem()
            .map_or_else(|| "proje".to_owned(), |s| s.to_string_lossy().into_owned());
        let made = crate::package_exchange::make(doc, ask, &dir, &stem)?;
        for (file, rel, command) in made.files {
            copies.made.insert(rel.clone(), command);
            copies.list.push((file, rel, PackagedKind::Exchange, 0));
        }
        exchange = Some(made.matrix);
    }
    let mut files_out = Vec::with_capacity(copies.list.len());
    let mut bytes = project.len() as u64;
    let mut planned = Vec::with_capacity(copies.list.len());
    for (from, rel, kind, links) in &copies.list {
        let read = fs::File::open(from).and_then(sha256_reader_hex);
        let (size, sha) = read.map_err(|e| {
            refuse(
                codes::FILE_UNWRITABLE,
                format!("{} okunamadı: {e}", from.display()),
                "path",
            )
        })?;
        bytes += size;
        // A copy names the file it came from; an open file made for the package, the command that wrote it.
        let source = copies
            .made
            .get(rel)
            .cloned()
            .unwrap_or_else(|| from.display().to_string());
        files_out.push(PackagedFile {
            path: rel.clone(),
            from: source,
            kind: *kind,
            bytes: size,
            sha256: sha,
            links: *links,
            table: None,
            rows: None,
        });
        planned.push((from.clone(), rel.clone()));
    }
    let mut warnings = Vec::new();
    if !left.is_empty() {
        let said: Vec<String> = left
            .iter()
            .map(|l| {
                let why = match l.why {
                    LeftWhy::Missing => "yerinde yok",
                    LeftWhy::Database => "veritabanı",
                    LeftWhy::Address => "adres",
                    LeftWhy::Substituted => "yerine başka yüzle çizilir",
                    LeftWhy::Unreadable => "okunamadı",
                    LeftWhy::Kept => "bağlı bırakıldı",
                    LeftWhy::Excluded => "dışarıda bırakıldı",
                };
                format!("{} ({why})", l.path)
            })
            .collect();
        warnings.push(CommandWarning {
            code: codes::PACKAGE_LEFT.into(),
            message: format!(
                "{} bağ pakete kopyalanmadı, olduğu gibi kaldı: {}.",
                left.len(),
                said.join(", ")
            ),
            path: None,
        });
    }
    // Every typeface, shape file, line type, hatch pattern and plot style, and how the package has it (docs/adr/1111).
    let (resources, missing) = crate::package_resources::report(doc, &sources_found);
    warnings.extend(missing);
    // What the open files lose (docs/adr/2780), said once.
    warnings.extend(exchange.as_ref().and_then(crate::package_exchange::losses));
    let project_path = target.join(&name);
    let project_sha256 = sha256_hex(&project);
    let manifest = manifest_of(
        &name,
        project.len() as u64,
        &project_sha256,
        &files_out,
        &left,
        &fonts.faces,
        &resources,
        exchange.as_ref(),
    );
    bytes += manifest.len() as u64;
    Ok(Planned {
        output: ProjectPackaged {
            path: target.display().to_string(),
            project: project_path.display().to_string(),
            project_bytes: project.len() as u64,
            project_sha256,
            files: files_out,
            left,
            embedded: Vec::new(),
            manifest: target.join(MANIFEST).display().to_string(),
            manifest_sha256: sha256_hex(&manifest),
            faces: fonts.faces,
            resources,
            exchange,
            bytes,
        },
        warnings,
        target,
        name,
        project,
        manifest,
        copies: planned,
        _scratch: scratch,
    })
}

/// Each data layer of an earlier project in the snapshot's tree (groups' `children` inside): its link stays in the
/// project file and is said, a GeoPackage as kept, a database as the database it is.
fn data_links(layers: &[Value], left: &mut Vec<PackageLeft>) {
    for node in layers {
        if let Some(Value::Array(children)) = node.get("children") {
            data_links(children, left);
        }
        let Some(data) = node.get("data").filter(|d| d.is_object()) else {
            continue;
        };
        let text = |v: &Value, key: &str| {
            v.get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        left.push(PackageLeft {
            kind: PackagedKind::Source,
            path: text(data, "address"),
            why: if text(data, "driver") == "gpkg" {
                LeftWhy::Kept
            } else {
                LeftWhy::Database
            },
            at: format!("veri:{}", text(node, "id")),
            objects: None,
        });
    }
}

/// A grid the project names: its SHA-256 (none when the setting gives none), its name, the setting naming it and the
/// extensions the library keeps such a grid with.
type NamedGrid = (Option<String>, String, String, &'static [&'static str]);

/// The grids the project names (docs/adr/3180), in the settings' order: each datum choice's NTv2 grid
/// (`datumTransforms[i].grid`), the heights' geoid model (`heights.geoid`), each survey campaign's velocity grid
/// (`mapSurvey.campaigns[i].velocity`).
fn named_grids(value: &Value) -> Vec<NamedGrid> {
    let text = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let mut out: Vec<NamedGrid> = Vec::new();
    if let Some(Value::Array(list)) = value.pointer("/settings/datumTransforms") {
        for (i, t) in list.iter().enumerate() {
            if let Some(g) = t.get("grid").filter(|g| g.is_object()) {
                let name = text(g, "file")
                    .or_else(|| text(t, "name"))
                    .unwrap_or_default();
                out.push((
                    text(g, "id"),
                    name,
                    format!("datumTransforms[{i}].grid"),
                    &["gsb"],
                ));
            }
        }
    }
    if let Some(g) = value
        .pointer("/settings/heights/geoid")
        .filter(|g| g.is_object())
    {
        out.push((
            text(g, "sha256"),
            text(g, "name").unwrap_or_default(),
            "heights.geoid".to_owned(),
            &["gtx", "tif"],
        ));
    }
    if let Some(Value::Array(list)) = value.pointer("/settings/mapSurvey/campaigns") {
        for (i, c) in list.iter().enumerate() {
            if let Some(g) = c.get("velocity").filter(|g| g.is_object()) {
                let at = format!("mapSurvey.campaigns[{i}].velocity");
                out.push((
                    text(g, "sha256"),
                    text(g, "name").unwrap_or_default(),
                    at,
                    &["tif", "gtx"],
                ));
            }
        }
    }
    out
}

/// The grids the project names (docs/adr/3180), from the device's grid library `dir`: each copied once as
/// `izgaralar/<SHA-256>.<ext>` (its links the times it is named) with its note `<SHA-256>.json` beside it when the
/// library has one. A grid named without a SHA-256, or not in the library, is left out with the setting naming it.
fn grid_files(value: &Value, dir: Option<&Path>, copies: &mut Copies, left: &mut Vec<PackageLeft>) {
    let mut done: BTreeMap<String, usize> = BTreeMap::new();
    for (id, name, at, exts) in named_grids(value) {
        let id = id.filter(|i| kentos_native_application::crs_models::is_sha256(i));
        if let Some(&k) = id.as_ref().and_then(|i| done.get(i)) {
            copies.list[k].3 += 1;
            continue;
        }
        let found = id.as_ref().zip(dir).and_then(|(i, d)| {
            exts.iter()
                .map(|e| (d.join(format!("{i}.{e}")), *e))
                .find(|(p, _)| p.is_file())
        });
        let (Some(id), Some((path, ext))) = (id, found) else {
            left.push(PackageLeft {
                kind: PackagedKind::Grid,
                path: name,
                why: LeftWhy::Missing,
                at,
                objects: None,
            });
            continue;
        };
        done.insert(id.clone(), copies.list.len());
        let note = path.with_extension("json");
        copies
            .list
            .push((path, format!("{GRIDS}/{id}.{ext}"), PackagedKind::Grid, 1));
        if note.is_file() {
            copies
                .list
                .push((note, format!("{GRIDS}/{id}.json"), PackagedKind::Grid, 0));
        }
    }
}

/// `paket.json` (docs/adr/0350 §4): the project file, every copy and every link left out, the faces drawn; keys in a
/// fixed order, no time, so the same drawing gives the same manifest.
#[allow(clippy::too_many_arguments)]
fn manifest_of(
    name: &str,
    bytes: u64,
    sha256: &str,
    files: &[PackagedFile],
    left: &[PackageLeft],
    faces: &[kentos_commands::DrawingFont],
    resources: &[kentos_commands::PackageResource],
    exchange: Option<&kentos_commands::ExchangeMatrixed>,
) -> Vec<u8> {
    let mut manifest = serde_json::json!({
        "format": MANIFEST_FORMAT,
        "project": { "path": name, "bytes": bytes, "sha256": sha256 },
        "files": files,
        "left": left,
        "faces": faces,
    });
    // The resources' report (docs/adr/1111 §1), only when there are any: a package of none keeps its manifest.
    if !resources.is_empty() {
        manifest["resources"] = serde_json::json!(resources);
    }
    // The open files' matrix and checks (docs/adr/2780), only when asked.
    if let Some(m) = exchange {
        manifest["exchange"] = serde_json::json!(m);
    }
    let mut out = serde_json::to_vec_pretty(&manifest).unwrap_or_default();
    out.push(b'\n');
    out
}

/// An external reference's source (its block's `xref`), copied byte for byte (its digest holds) and its link made the
/// copy: `path` the copy in the package, `relative` `veri/…`; or left out, missing.
#[allow(clippy::too_many_arguments)]
fn xref(
    x: &mut Value,
    name: &str,
    from: Option<&Path>,
    search: &[String],
    target: &Path,
    copies: &mut Copies,
    left: &mut Vec<PackageLeft>,
    found: &mut Vec<(String, PathBuf)>,
) {
    let path = x
        .get("path")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let relative = x.get("relative").and_then(Value::as_str).map(str::to_owned);
    let digest = x
        .get("digest")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    // Found as the reference finds it (docs/adr/1060 §6): a fallback of the same name is copied only when its bytes
    // are the ones last loaded, never another drawing that happens to share the name.
    match kentos_native_application::xrefs::found_source_in(
        &path,
        relative.as_deref(),
        &digest,
        from,
        search,
    )
    .at
    {
        Some(at) => {
            found.push((name.to_owned(), at.clone()));
            let rel = copies.take(&at, PackagedKind::Xref);
            let abs = rel
                .split('/')
                .fold(target.to_path_buf(), |p, part| p.join(part));
            x["path"] = Value::String(abs.display().to_string());
            x["relative"] = Value::String(rel);
        }
        None => left.push(PackageLeft {
            kind: PackagedKind::Xref,
            path,
            why: LeftWhy::Missing,
            at: format!("xref:{name}"),
            objects: None,
        }),
    }
}

/// One object's links: its file (an image or a raster, looked for with the search paths too), a point cloud's files,
/// a linked table, its attachments.
#[allow(clippy::too_many_arguments)]
fn walk_entity(
    e: &mut Value,
    at: &str,
    out: bool,
    from: Option<&Path>,
    search: &[String],
    copies: &mut Copies,
    left: &mut Vec<PackageLeft>,
) {
    let at = at.to_owned();
    let raster = e.get("kind").and_then(Value::as_str) == Some("raster");
    let picture = matches!(
        e.get("kind").and_then(Value::as_str),
        Some("image" | "raster")
    );
    let link = |slot: &mut Value,
                kind: PackagedKind,
                sidecars: bool,
                looks: &[String],
                copies: &mut Copies,
                left: &mut Vec<PackageLeft>| {
        let Some(kept) = slot.as_str().map(str::to_owned) else {
            return;
        };
        // Left out as asked (docs/adr/0596 §3): not copied, the link as it is.
        if out {
            left.push(PackageLeft {
                kind,
                path: kept,
                why: LeftWhy::Excluded,
                at: at.clone(),
                objects: None,
            });
            return;
        }
        let found = if looks.is_empty() {
            place(&kept, from)
        } else {
            find_in(&kept, None, from, looks).at
        };
        match found {
            Some(p) if p.is_file() => {
                let rel = copies.take(&p, kind);
                if sidecars {
                    copies.sidecars(&p, &rel);
                }
                *slot = Value::String(rel);
            }
            _ => left.push(PackageLeft {
                kind,
                path: kept,
                why: LeftWhy::Missing,
                at: at.clone(),
                objects: None,
            }),
        }
    };
    if let Some(slot) = e.get_mut("file") {
        let looks: &[String] = if picture { search } else { &[] };
        link(slot, PackagedKind::Picture, raster, looks, copies, left);
    }
    if let Some(url) = e.get("url").and_then(Value::as_str) {
        left.push(PackageLeft {
            kind: PackagedKind::Picture,
            path: url.to_owned(),
            why: LeftWhy::Address,
            at: at.clone(),
            objects: None,
        });
    }
    if let Some(Value::Array(parts)) = e.get_mut("sources") {
        for part in parts.iter_mut() {
            if let Some(slot) = part.get_mut("file") {
                link(slot, PackagedKind::Picture, false, &[], copies, left);
            }
            if let Some(url) = part.get("url").and_then(Value::as_str) {
                left.push(PackageLeft {
                    kind: PackagedKind::Picture,
                    path: url.to_owned(),
                    why: LeftWhy::Address,
                    at: at.clone(),
                    objects: None,
                });
            }
        }
    }
    if let Some(slot) = e.pointer_mut("/source/path") {
        link(slot, PackagedKind::Table, false, &[], copies, left);
    }
    if let Some(Value::Array(list)) = e.get_mut("attachments") {
        for a in list.iter_mut() {
            if let Some(slot) = a.get_mut("file") {
                link(slot, PackagedKind::Attachment, false, &[], copies, left);
            }
        }
    }
}

/// Writes the package planned: the copies and the project file into a temporary folder beside the target, each copy
/// read back against its SHA-256, then the folder renamed into place. Nothing is left on a failure.
pub fn write(planned: &Planned) -> Result<(), Refused> {
    write_at(planned, &planned.target, None)
}
pub(crate) fn write_into(
    planned: &Planned,
    to: &Path,
    progress: Option<&kentos_native_application::jobs::Progress>,
) -> Result<(), Refused> {
    target(&to.display().to_string())?;
    write_at(planned, to, progress)
}
fn write_at(
    planned: &Planned,
    target: &Path,
    progress: Option<&kentos_native_application::jobs::Progress>,
) -> Result<(), Refused> {
    let stop = || {
        if progress.is_some_and(kentos_native_application::jobs::Progress::stopped) {
            Err(refuse(
                "cancelled",
                "Kaynak paketi iptal edildi; teslim oluşturulmadı.",
                "path",
            ))
        } else {
            Ok(())
        }
    };
    let total = planned.copies.len() as u64 + 2;
    let parent = target.parent().unwrap_or(Path::new("."));
    let leaf = target
        .file_name()
        .map_or_else(|| "paket".to_owned(), |n| n.to_string_lossy().into_owned());
    let temp = parent.join(format!(".{leaf}.paketleniyor-{}", std::process::id()));
    let fail = |what: String| refuse(codes::FILE_UNWRITABLE, what, "path");
    let _ = fs::remove_dir_all(&temp);
    let result = (|| {
        fs::create_dir_all(&temp)
            .map_err(|e| fail(format!("{} açılamadı: {e}", temp.display())))?;
        stop()?;
        if let Some(p) = progress {
            p.set(0, total);
        }
        for (n, ((from, rel), meant)) in
            planned.copies.iter().zip(&planned.output.files).enumerate()
        {
            stop()?;
            let to = rel.split('/').fold(temp.clone(), |p, part| p.join(part));
            // `veri/`, `devir/`, `izgaralar/`: each folder is made by its first copy.
            if let Some(folder) = to.parent() {
                fs::create_dir_all(folder)
                    .map_err(|e| fail(format!("{} açılamadı: {e}", folder.display())))?;
            }
            fs::copy(from, &to)
                .map_err(|e| fail(format!("{} kopyalanamadı: {e}", from.display())))?;
            let (size, sha) = fs::File::open(&to)
                .and_then(sha256_reader_hex)
                .map_err(|e| fail(format!("{} geri okunamadı: {e}", to.display())))?;
            if size != meant.bytes || sha != meant.sha256 {
                return Err(fail(format!(
                    "{} kopyalanırken değişti ya da kopyası aynı değil; paket yapılmadı. Dosyayı kullanan programı kapatıp yeniden deneyin.",
                    from.display()
                )));
            }
            if let Some(p) = progress {
                p.set(n as u64 + 1, total);
            }
        }
        stop()?;
        files::write_bytes(&planned.project, &temp.join(&planned.name))
            .map_err(|e| fail(e.message))?;
        if let Some(p) = progress {
            p.set(total - 1, total);
        }
        stop()?;
        let manifest = temp.join(MANIFEST);
        fs::write(&manifest, &planned.manifest)
            .map_err(|e| fail(format!("{} yazılamadı: {e}", manifest.display())))?;
        let back = fs::read(&manifest)
            .map_err(|e| fail(format!("{} geri okunamadı: {e}", manifest.display())))?;
        if sha256_hex(&back) != planned.output.manifest_sha256 {
            return Err(fail(format!(
                "{} yazılırken değişti; paket yapılmadı.",
                manifest.display()
            )));
        }
        stop()?;
        if let Some(p) = progress {
            p.set(total, total);
        }
        if target.is_dir() {
            fs::remove_dir(target)
                .map_err(|e| fail(format!("{} kaldırılamadı: {e}", target.display())))?;
        }
        fs::rename(&temp, target)
            .map_err(|e| fail(format!("{} yerine konamadı: {e}", target.display())))
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_taken_once_each() {
        let mut c = Copies::default();
        assert_eq!(
            c.take(Path::new("/a/cephe.png"), PackagedKind::Picture),
            "veri/cephe.png"
        );
        assert_eq!(
            c.take(Path::new("/b/CEPHE.png"), PackagedKind::Picture),
            "veri/CEPHE-2.png"
        );
        assert_eq!(
            c.take(Path::new("/a/cephe.png"), PackagedKind::Picture),
            "veri/cephe.png"
        );
        assert_eq!(c.list[0].3, 2);
        assert_eq!(
            c.take(Path::new("/c/README"), PackagedKind::Attachment),
            "veri/README"
        );
    }

    /// docs/adr/3180: the grids the settings name, from a library folder: the geoid and the NTv2 grid copied under their
    /// SHA-256 (the geoid's note too), the geoid named twice copied once with two links; the velocity grid the library
    /// lacks and a geoid named without its SHA-256 left out with the settings naming them.
    #[test]
    fn the_grids_the_project_names_come_from_the_library() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures");
        let dir = std::env::temp_dir().join(format!("kentos-package-grids-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("a folder");
        let put = |file: &str, ext: &str| {
            let bytes = fs::read(root.join(file)).expect("a fixture");
            let id = sha256_hex(&bytes);
            fs::write(dir.join(format!("{id}.{ext}")), &bytes).expect("written");
            id
        };
        let geoid = put("geoid/v1/tg.gtx", "gtx");
        fs::write(dir.join(format!("{geoid}.json")), r#"{"kind":"geoid"}"#).expect("a note");
        let ntv2 = put("geodesy/v1/ntv2/tr.gsb", "gsb");
        let velocity = "a".repeat(64);
        let value = serde_json::json!({ "settings": {
            "datumTransforms": [{ "from": "ED50", "to": "TUREF", "name": "Bölge", "grid": { "id": ntv2, "file": "tr.gsb", "size": 1 } }],
            "heights": { "kind": "orthometric", "geoid": { "name": "TG-20", "sha256": geoid } },
            "mapSurvey": { "campaigns": [
                { "id": "k-1", "name": "Bir", "velocity": { "name": "Hız", "sha256": velocity } },
                { "id": "k-2", "name": "İki", "velocity": { "name": "TG-20 yine", "sha256": geoid } }
            ] }
        } });
        let (mut copies, mut left) = (Copies::default(), Vec::new());
        grid_files(&value, Some(&dir), &mut copies, &mut left);
        let got: Vec<(String, u32)> = copies.list.iter().map(|c| (c.1.clone(), c.3)).collect();
        assert_eq!(
            got,
            [
                (format!("izgaralar/{ntv2}.gsb"), 1),
                (format!("izgaralar/{geoid}.gtx"), 2),
                (format!("izgaralar/{geoid}.json"), 0)
            ]
        );
        assert!(copies.list.iter().all(|c| c.2 == PackagedKind::Grid));
        let said: Vec<(&str, &str)> = left
            .iter()
            .map(|l| (l.path.as_str(), l.at.as_str()))
            .collect();
        assert_eq!(said, [("Hız", "mapSurvey.campaigns[0].velocity")]);
        // A geoid named without its SHA-256: left out, no library looked in.
        let unnamed = serde_json::json!({ "settings": { "heights": { "kind": "orthometric", "geoid": { "name": "TG-20" } } } });
        let (mut copies, mut left) = (Copies::default(), Vec::new());
        grid_files(&unnamed, Some(&dir), &mut copies, &mut left);
        assert!(copies.list.is_empty());
        assert_eq!(
            left.iter().map(|l| l.at.as_str()).collect::<Vec<_>>(),
            ["heights.geoid"]
        );
        let _ = fs::remove_dir_all(dir);
    }
}
