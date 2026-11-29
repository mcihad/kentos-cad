//! Profile files imported into the project (profile_files.rs re-exports it).

use super::*;

// ── Import ──────────────────────────────────────────────────────────────────────────────────────────────────────

pub mod import {
    use super::*;

    /// Where the import puts what it brings.
    enum Target {
        File(PathBuf),
        Drawing(ProjectProfileFile),
    }

    /// What the import will write and say.
    struct Planned {
        out: ProfileImported,
        bytes: Vec<u8>,
        target: Target,
        warnings: Vec<CommandWarning>,
    }

    /// A path the input gives for a file to read: absolute, or from the drawing's folder.
    fn source_path(text: &str, drawing: Option<&str>) -> Result<PathBuf, Stop> {
        let t = text.trim();
        if t.is_empty() {
            return Err(fail(
                codes::INVALID_FILE_PATH,
                "Dosya yolu boş; bir JSON dosyasının yolunu verin.".into(),
                "source",
            ));
        }
        let p = Path::new(t);
        if p.is_absolute() {
            return Ok(p.to_path_buf());
        }
        match drawing
            .map(str::trim)
            .map(Path::new)
            .filter(|d| d.is_absolute())
            .and_then(Path::parent)
        {
            Some(folder) => Ok(crate::source_places::resolve(folder, &t.replace('\\', "/"))),
            None => Err(fail(
                codes::INVALID_FILE_PATH,
                format!(
                    "“{t}” göreli bir yol, ama çizimin dosyası yok; mutlak yolu verin ya da çizimi önce kaydedin."
                ),
                "source",
            )),
        }
    }

    fn drawing_folder(drawing: Option<&str>) -> Result<PathBuf, Stop> {
        let Some(folder) = folder_of(drawing) else {
            return Err(fail(
                codes::INVALID_FILE_PATH,
                format!(
                    "Profil çizimin dosyasının yanındaki “{PROFILE_FOLDER}” klasörüne yazılır; çizimin dosyası yok. Çizimi önce kaydedin ya da dosyasının mutlak yolunu (drawing) verin."
                ),
                "drawing",
            ));
        };
        match folder.parent() {
            Some(p) if p.is_dir() => Ok(folder),
            _ => Err(fail(
                codes::INVALID_FILE_PATH,
                "Çizimin klasörü yok; profil yazılamaz.".into(),
                "drawing",
            )),
        }
    }

    fn refuse_parsed((code, why): (&'static str, String), path: &str) -> Stop {
        fail(code, why, path)
    }

    /// What `kind` is called in the words.
    fn noun(kind: ProfileFileKind) -> &'static str {
        match kind {
            ProfileFileKind::Profile => "profili",
            ProfileFileKind::Mapping => "eşlemesi",
        }
    }

    /// The shadow warning, when the other place keeps one of the same name and kind.
    fn shadow(
        shelf: Shelf<'_>,
        store: ProfileStore,
        kind: ProfileFileKind,
        name: &str,
        path: &str,
    ) -> Option<CommandWarning> {
        match store {
            ProfileStore::Drawing => shelf.folder_file(kind, name).map(|file| {
                warn(
                    codes::PROFILE_SHADOWED,
                    format!(
                        "Çizimin “{PROFILE_FOLDER}” klasöründe de {} var; komutlar çizimin içindekini okur.",
                        file.display()
                    ),
                    Some(path.into()),
                )
            }),
            ProfileStore::Folder => shelf.carried(kind, name).map(|_| {
                warn(
                    codes::PROFILE_SHADOWED,
                    format!(
                        "Çizimin içinde de “{name}” {} var; komutlar onu okur, klasördeki bu dosyayı değil.",
                        noun(kind)
                    ),
                    Some(path.into()),
                )
            }),
        }
    }

    /// Where the import writes: the folder beside the drawing's file, or the drawing.
    enum Place {
        Folder(PathBuf),
        Drawing,
    }

    fn check(shelf: Shelf<'_>, doc: &Document, input: &ProfilesImport) -> Result<Planned, Stop> {
        let given = usize::from(input.source.is_some())
            + usize::from(input.profile.is_some())
            + usize::from(input.mapping.is_some());
        if given != 1 {
            return Err(fail(
                codes::PROFILE_SOURCE_MISSING,
                "İçe aktarılacak tek bir kaynak verin: bir JSON dosyası (source), profil (profile) ya da eşleme (mapping).".into(),
                "source",
            ));
        }
        checks::revision(doc, input.expected_revision.as_deref())?;
        let store = input.store.unwrap_or_default();
        let drawing = input.drawing.as_deref();
        let source = match &input.source {
            Some(t) => Some(source_path(t, drawing)?),
            None => None,
        };
        let place = match store {
            ProfileStore::Folder => Place::Folder(drawing_folder(drawing)?),
            ProfileStore::Drawing => Place::Drawing,
        };
        let parsed = if let Some(path) = &source {
            if !path.is_file() {
                return Err(fail(
                    codes::FILE_NOT_FOUND,
                    format!("{} dosyası yok.", path.display()),
                    "source",
                ));
            }
            let value =
                read_json(path).map_err(|why| fail(codes::INVALID_PROFILE, why, "source"))?;
            parse(value).map_err(|e| refuse_parsed(e, "source"))?
        } else if let Some(p) = &input.profile {
            check_profile(p).map_err(|e| refuse_parsed(e, "profile"))?;
            Parsed::Profile(Box::new(p.clone()))
        } else if let Some(m) = &input.mapping {
            mapping_shape(m).map_err(|e| refuse_parsed(e, "mapping"))?;
            Parsed::Mapping(m.clone())
        } else {
            unreachable!("one source is given")
        };
        let overwrite = input.overwrite == Some(true);
        let mut warnings = Vec::new();
        let (kind, name, title, release, classes, migrations, at, bytes) = match &parsed {
            Parsed::Profile(p) => {
                if !profile_file_name_ok(&p.name) {
                    return Err(fail(
                        codes::INVALID_PROFILE,
                        format!(
                            "“{}” projenin profilinin adı olamaz: küçük harf, rakam ve tire, en çok 64 (dosyanın adı olur).",
                            p.name
                        ),
                        "profile",
                    ));
                }
                if builtin_profile(&p.name).is_some() {
                    return Err(fail(
                        codes::PROFILE_NAME_TAKEN,
                        format!(
                            "“{}” KentOS'un kendi profilinin adı; projenin profiline başka bir ad verin.",
                            p.name
                        ),
                        "profile",
                    ));
                }
                (
                    ProfileFileKind::Profile,
                    p.name.clone(),
                    p.title.clone(),
                    p.release,
                    p.classes.len() as u32,
                    p.migrations.len() as u32,
                    "profile",
                    pretty(p.as_ref()),
                )
            }
            Parsed::Mapping(m) => {
                match find_profile(shelf, &m.profile) {
                    Some(p) => {
                        if let Some(why) = mapping_problem(m, &p) {
                            return Err(fail(
                                codes::INVALID_PROFILE_MAPPING,
                                format!("Eşleme geçersiz: {why}"),
                                "mapping",
                            ));
                        }
                        let through = kentos_commands::through(&p, m);
                        if let Some(why) = profile_problem(&through) {
                            return Err(fail(
                                codes::INVALID_PROFILE_MAPPING,
                                format!(
                                    "Eşleme geçersiz: profil eşlemeyle okununca tutmuyor: {why}"
                                ),
                                "mapping",
                            ));
                        }
                    }
                    None => warnings.push(warn(
                        codes::MAPPING_UNCHECKED,
                        format!(
                            "“{}” profili bulunamadı; eşlemenin adları profille denetlenmedi.",
                            m.profile
                        ),
                        Some("mapping".into()),
                    )),
                }
                (
                    ProfileFileKind::Mapping,
                    m.name.clone(),
                    m.title.clone(),
                    0,
                    m.classes.len() as u32,
                    0,
                    "mapping",
                    pretty(m),
                )
            }
        };
        // The release of the one kept already, when it is a profile that reads; whether one is kept at all.
        let held = |release_of: Option<u32>,
                    exists: bool,
                    place: &str,
                    kept: &str|
         -> Result<(Option<u32>, bool), Stop> {
            if !exists {
                return Ok((None, false));
            }
            if !overwrite {
                match (kind, release_of) {
                    (ProfileFileKind::Profile, Some(r)) if r > release => {
                        return Err(fail(
                            codes::PROFILE_DOWNGRADE,
                            format!(
                                "{place} “{name}” profili {r}. sürümde; içe aktarılan {release}. sürüm daha eski. Üzerine yazmak için overwrite verin."
                            ),
                            "profile",
                        ));
                    }
                    (ProfileFileKind::Profile, Some(r)) if r < release => {}
                    _ => {
                        let code = if store == ProfileStore::Folder {
                            codes::FILE_EXISTS
                        } else {
                            codes::PROFILE_EXISTS
                        };
                        let same = if kind == ProfileFileKind::Profile {
                            "aynı sürümün "
                        } else {
                            ""
                        };
                        return Err(fail(
                            code,
                            format!("{kept}; {same}üzerine yazmak için overwrite verin."),
                            at,
                        ));
                    }
                }
            }
            Ok((release_of, true))
        };
        let (previous, replaced, out_path, target) = match place {
            Place::Folder(folder) => {
                let target = folder.join(file_name(kind, &name));
                let only_folder = Shelf::folder(drawing);
                let release_of = match kind {
                    ProfileFileKind::Profile if target.is_file() => {
                        load_profile(only_folder, &name)
                            .ok()
                            .flatten()
                            .map(|h| h.release)
                    }
                    _ => None,
                };
                let (previous, replaced) = held(
                    release_of,
                    target.is_file(),
                    "Projedeki",
                    &format!("{} var", target.display()),
                )?;
                (
                    previous,
                    replaced,
                    Some(target.display().to_string()),
                    Target::File(target),
                )
            }
            Place::Drawing => {
                if bytes.len() > MAX_PROFILE_TEXT_BYTES {
                    return Err(fail(
                        codes::INVALID_PROFILE,
                        format!(
                            "“{name}” {} bayt; çizimin içinde en çok {MAX_PROFILE_TEXT_BYTES} bayt olur. Profiller klasörüne alın.",
                            bytes.len()
                        ),
                        at,
                    ));
                }
                let kept = shelf.carried(kind, &name);
                if kept.is_none() && shelf.carried.len() >= MAX_PROJECT_PROFILE_FILES {
                    return Err(fail(
                        codes::INVALID_PROFILE,
                        format!(
                            "Çizim en çok {MAX_PROJECT_PROFILE_FILES} profil ve eşleme taşır; birini kaldırın ya da profiller klasörüne alın."
                        ),
                        at,
                    ));
                }
                let release_of = match (kind, kept) {
                    (ProfileFileKind::Profile, Some(f)) => match read_carried(f) {
                        Ok(Parsed::Profile(p)) => Some(p.release),
                        _ => None,
                    },
                    _ => None,
                };
                let (previous, replaced) = held(
                    release_of,
                    kept.is_some(),
                    "Çizimin içindeki",
                    &format!("Çizimin içinde “{name}” {} var", noun(kind)),
                )?;
                let text = String::from_utf8(bytes.clone()).unwrap_or_default();
                (
                    previous,
                    replaced,
                    None,
                    Target::Drawing(ProjectProfileFile {
                        kind,
                        name: name.clone(),
                        text,
                    }),
                )
            }
        };
        if replaced {
            let place = match store {
                ProfileStore::Folder => "Projedeki",
                ProfileStore::Drawing => "Çizimin içindeki",
            };
            warnings.push(warn(
                codes::PROFILE_REPLACED,
                match (kind, previous) {
                    (ProfileFileKind::Profile, Some(r)) => format!(
                        "{place} “{name}” profili {r}. sürümden {release}. sürüme değiştirildi."
                    ),
                    (ProfileFileKind::Profile, None) => format!(
                        "{place} “{name}” profilinin okunamayan {} yenisiyle değiştirildi.",
                        match store {
                            ProfileStore::Folder => "dosyası",
                            ProfileStore::Drawing => "kopyası",
                        }
                    ),
                    (ProfileFileKind::Mapping, _) => {
                        format!("{place} “{name}” eşlemesi değiştirildi.")
                    }
                },
                Some(at.into()),
            ));
        }
        warnings.extend(shadow(shelf, store, kind, &name, at));
        Ok(Planned {
            out: ProfileImported {
                kind,
                name,
                title,
                release,
                previous_release: previous,
                classes,
                migrations,
                store,
                path: out_path,
                replaced,
                bytes: bytes.len() as u64,
            },
            bytes,
            target,
            warnings,
        })
    }

    /// A file's text: indented JSON ending in a newline.
    fn pretty<T: serde::Serialize>(value: &T) -> Vec<u8> {
        let mut text = serde_json::to_string_pretty(value).unwrap_or_default();
        text.push('\n');
        text.into_bytes()
    }

    pub fn validate(cx: &ExecutionContext<'_>, input: &ProfilesImport) -> CommandResult<()> {
        let shelf = Shelf::of(cx.doc, input.drawing.as_deref());
        match check(shelf, cx.doc, input) {
            Ok(p) => CommandResult::Completed {
                output: (),
                warnings: p.warnings,
            },
            Err(stop) => stop.into(),
        }
    }

    /// What execute would write; writes nothing.
    pub fn plan(
        cx: &ExecutionContext<'_>,
        input: &ProfilesImport,
    ) -> CommandResult<ProfileImported> {
        let shelf = Shelf::of(cx.doc, input.drawing.as_deref());
        match check(shelf, cx.doc, input) {
            Ok(p) => CommandResult::Completed {
                output: p.out,
                warnings: p.warnings,
            },
            Err(stop) => stop.into(),
        }
    }

    /// The file's bytes written at `target` whole or not at all: beside it, read back as the readers will, then moved
    /// over it. The folder is made when it is not there.
    fn write_file(target: &Path, bytes: &[u8]) -> Result<(), String> {
        let folder = target.parent().ok_or("klasörü yok")?;
        std::fs::create_dir_all(folder)
            .map_err(|e| format!("{} açılamadı: {e}", folder.display()))?;
        let mut tmp = target.as_os_str().to_owned();
        tmp.push(".kentos-yaziliyor");
        let tmp = PathBuf::from(tmp);
        let done = (|| -> Result<(), String> {
            std::fs::write(&tmp, bytes)
                .map_err(|e| format!("{} yazılamadı: {e}", tmp.display()))?;
            let back = std::fs::read(&tmp)
                .map_err(|e| format!("{} geri okunamadı: {e}", tmp.display()))?;
            if back != bytes {
                return Err("yazılan dosya geri okununca aynı çıkmadı".into());
            }
            std::fs::rename(&tmp, target)
                .map_err(|e| format!("{} yerine konamadı: {e}", target.display()))
        })();
        if done.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        done
    }

    /// Checks `input` again and writes the file, or puts the copy into the drawing's settings (an edit, not an undo
    /// step: the settings keep none, docs/adr/0735 §3); the journal keeps the command's own row.
    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: ProfilesImport,
    ) -> CommandResult<ProfileImported> {
        crate::call::recorded(
            cx,
            kentos_commands::CAD_PROFILES_IMPORT,
            kentos_commands::CAD_PROFILES_IMPORT_VERSION,
            input,
            write_execute,
        )
    }

    fn write_execute(
        cx: &mut ExecutionContext<'_>,
        input: ProfilesImport,
    ) -> CommandResult<ProfileImported> {
        let shelf = Shelf::of(cx.doc, input.drawing.as_deref());
        let p = match check(shelf, cx.doc, &input) {
            Ok(p) => p,
            Err(stop) => return stop.into(),
        };
        match p.target {
            Target::File(target) => {
                if !cx.dry()
                    && let Err(why) = write_file(&target, &p.bytes)
                {
                    return fail(
                        codes::FILE_UNWRITABLE,
                        format!("Profil yazılamadı: {why}. Dosya olduğu gibi kaldı."),
                        "drawing",
                    )
                    .into();
                }
            }
            Target::Drawing(file) => {
                let mut settings = cx.doc.settings().clone();
                settings.profile_files =
                    with_profile_file(std::mem::take(&mut settings.profile_files), file);
                cx.doc.set_settings(settings);
            }
        }
        CommandResult::Completed {
            output: p.out,
            warnings: p.warnings,
        }
    }
}
