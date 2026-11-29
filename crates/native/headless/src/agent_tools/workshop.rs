//! The agent's extension tools: verify, the workshop's folder, reads, writes, reviews, the SDK and blueprints (agent_tools.rs re-exports it).

use super::*;

/// The folders an extension's working folder has that no package carries, not read at all (a `.venv` holds hundreds
/// of megabytes); the packer's own rules leave out the rest.
pub(super) const NOT_READ: &[&str] = &[
    ".venv",
    ".git",
    ".hg",
    ".svn",
    "__pycache__",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    ".tox",
    ".nox",
    "node_modules",
    ".ipynb_checkpoints",
];

/// `extension.verify` (plan/eklenti.md ADIM 21, docs/adr/8057 §18): an extension's working folder through
/// `kentos_extensions::verify`, or a `.kek` file through the package's check; nothing runs, nothing is written.
pub(super) fn extension_verify(host: &dyn Host, args: &Value) -> Result<Value, HeadlessError> {
    let path = match args.get("id").and_then(Value::as_str) {
        Some(id) if args.get("path").is_none() => workshop_folder(host, id)?,
        _ => std::path::PathBuf::from(text(args, "path")?),
    };
    let limits = kentos_extensions::Limits::default();
    let unreadable = |e: std::io::Error| {
        HeadlessError::new(
            "file_not_found",
            format!("{} okunamadı: {e}", path.display()),
        )
    };
    if path.is_file() {
        let bytes = std::fs::read(&path).map_err(unreadable)?;
        let opened = kentos_extensions::open(&bytes, &limits);
        let i = opened.inspection;
        let problems = with_tool_problems(i.manifest.as_ref(), &opened.files, &i.problems);
        let dry = problems.is_empty().then(|| host.dry_run(&bytes)).flatten();
        return Ok(json!({
            "valid": problems.is_empty(),
            "extension": i.manifest.as_ref().map(|m| json!({ "id": m.id, "version": m.version.to_string(), "name": m.name })),
            "digest": i.digest,
            "problems": problems,
            "warnings": i.warnings,
            "dryRun": dry,
            "next": "Paketin kaynağını doğrulamak için klasörünü verin: Python işaretleri de denetlenir.",
        }));
    }
    let files = read_folder(&path, &limits)?;
    let v = kentos_extensions::verify(&files, &limits);
    let problems = with_tool_problems(v.manifest.as_ref(), &files, &v.problems);
    let valid = problems.is_empty();
    // Kapı 3's part that runs no code: bound as the host binds it, in a registry of its own, and taken away.
    let dry = valid
        .then(|| kentos_extensions::pack(&files, &limits).ok())
        .flatten()
        .and_then(|packed| host.dry_run(&packed.bytes));
    Ok(json!({
        "valid": valid,
        "extension": v.manifest.as_ref().map(|m| json!({ "id": m.id, "version": m.version.to_string(), "name": m.name })),
        "digest": v.digest,
        "problems": problems,
        "warnings": v.warnings,
        "dryRun": dry,
        "next": match (valid, args.get("id").is_some()) {
            (true, true) => "Doğrulandı: extension.workshop.review paketler ve kullanıcının incelemesine açar.",
            (true, false) => "Doğrulandı: `kentos kek pack` paketler; kurulum kullanıcının incelemesiyle olur.",
            (false, _) => "Sorunları dosya ve satırlarıyla düzeltip yeniden doğrulayın.",
        },
    }))
}

/// A working folder's files as the packer reads them (path → bytes), what every folder has left out ([`NOT_READ`]).
pub(super) fn read_folder(
    path: &std::path::Path,
    limits: &kentos_extensions::Limits,
) -> Result<std::collections::BTreeMap<String, Vec<u8>>, HeadlessError> {
    let unreadable = |e: std::io::Error| {
        HeadlessError::new(
            "file_not_found",
            format!("{} okunamadı: {e}", path.display()),
        )
    };
    let mut files = std::collections::BTreeMap::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).map_err(unreadable)? {
            let entry = entry.map_err(unreadable)?;
            let at = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            // A link can point outside the folder: refused, as the command line's packer refuses it.
            if entry.file_type().map_err(unreadable)?.is_symlink() {
                return Err(HeadlessError::new(
                    "invalid_input",
                    format!(
                        "{} bir bağlantı (symlink): klasörün dışını gösterebilir, okunmaz ve paketlenmez.",
                        at.display()
                    ),
                ));
            }
            if at.is_dir() {
                if !NOT_READ.contains(&name.as_str()) {
                    stack.push(at);
                }
                continue;
            }
            if files.len() >= limits.entries {
                return Err(HeadlessError::new(
                    "input_too_large",
                    format!(
                        "Klasörde {} dosyadan fazlası var: bir paket bu kadarını taşımaz.",
                        limits.entries
                    ),
                ));
            }
            let Some(key) = at
                .strip_prefix(path)
                .ok()
                .and_then(|p| p.to_str())
                .map(|p| p.replace('\\', "/"))
            else {
                continue;
            };
            files.insert(key, std::fs::read(&at).map_err(unreadable)?);
        }
    }
    Ok(files)
}

/// How many bytes one file the workshop writes may have, and all of a call's.
pub(super) const WORKSHOP_FILE: usize = 512 * 1024;
pub(super) const WORKSHOP_CALL: usize = 4 * 1024 * 1024;

/// The workshop's folder of extension `id`, the id checked; whether it is there is the caller's.
pub(super) fn workshop_folder(
    host: &dyn Host,
    id: &str,
) -> Result<std::path::PathBuf, HeadlessError> {
    let root = host
        .workshop()
        .ok_or_else(|| HeadlessError::new("not_offered", "Bu bağlantının eklenti atölyesi yok."))?;
    if !kentos_extensions::manifest::is_extension_id(id) {
        return Err(HeadlessError::new(
            "invalid_input",
            format!(
                "“{id}” bir eklenti kimliği değil: ters alan adı, küçük harf, en az iki parça (tr.belediye.mezarlik)."
            ),
        ));
    }
    Ok(root.join(id))
}

/// Why `path` in `folder` goes through a link, the folder's own included (a link there could lead the write outside
/// the workshop); none when it does not.
pub(super) fn through_link(folder: &std::path::Path, path: &str) -> Option<String> {
    let mut at = folder.to_path_buf();
    let parts = std::iter::once("").chain(path.split('/'));
    for part in parts {
        if !part.is_empty() {
            at.push(part);
        }
        match std::fs::symlink_metadata(&at) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Some(format!(
                    "{} bir bağlantı (symlink): atölyede bağlantının içinden yazılmaz ve okunmaz.",
                    at.display()
                ));
            }
            Ok(_) => {}
            // What is not there yet is made by the write: no link in it.
            Err(_) => return None,
        }
    }
    None
}

/// The agent a host serves: its name and, when the host knows it, its model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Author {
    pub agent: String,
    pub model: Option<String>,
}

/// The workshop folder's manifest stamped with who wrote it (docs/adr/8057 §76, plan D17), before it is packed:
/// KentOS's word, the agent's own value replaced. Nothing when the host serves no agent or the manifest is not readable
/// (the verification then says why).
pub(super) fn stamp_author(host: &dyn Host, folder: &std::path::Path) -> Result<(), HeadlessError> {
    let Some(author) = host.author() else {
        return Ok(());
    };
    let path = folder.join(kentos_extensions::manifest::FILE);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(());
    };
    let generated = kentos_extensions::provenance::Generated {
        agent: author.agent,
        model: author.model,
        kentos: env!("CARGO_PKG_VERSION").to_owned(),
    };
    let Ok(stamped) = kentos_extensions::provenance::stamp(&text, &generated) else {
        return Ok(());
    };
    if stamped != text {
        std::fs::write(&path, stamped).map_err(|e| {
            HeadlessError::new(
                "write_failed",
                format!("{} yazılamadı: {e}", path.display()),
            )
        })?;
    }
    Ok(())
}

/// `extension.workshop.write` (docs/adr/8057 §22): an agent's files into its workshop folder, each path a package's;
/// nothing outside it, nothing run.
pub(super) fn workshop_write(host: &dyn Host, args: &Value) -> Result<Value, HeadlessError> {
    let id = text(args, "id")?;
    let folder = workshop_folder(host, id)?;
    let files = args
        .get("files")
        .and_then(Value::as_object)
        .filter(|f| !f.is_empty())
        .ok_or_else(|| {
            HeadlessError::new(
                "invalid_input",
                "files gerekli: dosya yolu → içerik (silmek için null).",
            )
        })?;
    // Every path and size checked before anything is written: a call writes all of it or none.
    let mut total = 0;
    for (path, content) in files {
        if let Some(why) = kentos_extensions::path_problem(path) {
            return Err(HeadlessError::new(
                "invalid_input",
                format!("“{path}”: {why}"),
            ));
        }
        if let Some(why) = through_link(&folder, path) {
            return Err(HeadlessError::new("invalid_input", why));
        }
        let size = match content {
            Value::String(text) => text.len(),
            Value::Null => 0,
            _ => {
                return Err(HeadlessError::new(
                    "invalid_input",
                    format!("“{path}”: içerik metin (UTF-8) ya da silmek için null olmalı."),
                ));
            }
        };
        if size > WORKSHOP_FILE {
            return Err(HeadlessError::new(
                "input_too_large",
                format!(
                    "“{path}” {size} bayt: atölyeye yazılan bir dosya en çok {WORKSHOP_FILE} bayttır."
                ),
            ));
        }
        total += size;
    }
    if total > WORKSHOP_CALL {
        return Err(HeadlessError::new(
            "input_too_large",
            format!("Bir çağrı en çok {WORKSHOP_CALL} bayt yazar; dosyaları bölün."),
        ));
    }
    // The user's own key in a file is refused before anything is written: a package carries it to whoever installs it.
    // Said by whose key it is, never by its value.
    let secrets = host.own_secrets();
    for (path, content) in files {
        let Some(text) = content.as_str() else {
            continue;
        };
        if let Some((_, whose)) = secrets
            .iter()
            .find(|(secret, _)| secret.trim().len() >= 8 && text.contains(secret.trim()))
        {
            return Err(HeadlessError::new(
                "secret_in_text",
                format!(
                    "“{path}” kullanıcının bir anahtarını içeriyor ({whose}): anahtar pakete yazılmaz, paketle onu \
                     kuran herkese gider. Kodu anahtarı kurulumdan sonra kullanıcının girdiği bir ayardan okuyacak \
                     biçimde yazın."
                ),
            ));
        }
    }
    let failed = |path: &str, e: std::io::Error| {
        HeadlessError::new("write_failed", format!("“{path}” yazılamadı: {e}"))
    };
    let (mut written, mut removed) = (Vec::new(), Vec::new());
    for (path, content) in files {
        let at = folder.join(path);
        match content.as_str() {
            Some(text) => {
                if let Some(parent) = at.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| failed(path, e))?;
                }
                std::fs::write(&at, text).map_err(|e| failed(path, e))?;
                written.push(path.clone());
            }
            None => match std::fs::remove_file(&at) {
                Ok(()) => removed.push(path.clone()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(failed(path, e)),
            },
        }
    }
    Ok(json!({
        "folder": folder.display().to_string(),
        "written": written,
        "removed": removed,
        "next": "extension.verify (id ile) doğrular; sorun kalmayınca extension.workshop.review kullanıcının incelemesine açar.",
    }))
}

/// `extension.workshop.read`: the workshop's extensions, an extension's files, or a file.
pub(super) fn workshop_read(host: &dyn Host, args: &Value) -> Result<Value, HeadlessError> {
    let limits = kentos_extensions::Limits::default();
    let Some(id) = args.get("id").and_then(Value::as_str) else {
        let root = host.workshop().ok_or_else(|| {
            HeadlessError::new("not_offered", "Bu bağlantının eklenti atölyesi yok.")
        })?;
        let mut listed = Vec::new();
        for entry in std::fs::read_dir(&root).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !entry.path().is_dir() || !kentos_extensions::manifest::is_extension_id(&name) {
                continue;
            }
            let manifest = std::fs::read(entry.path().join("manifest.json"))
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok());
            listed.push(json!({
                "id": name,
                "name": manifest.as_ref().and_then(|m| m.get("name")).cloned(),
                "version": manifest.as_ref().and_then(|m| m.get("version")).cloned(),
            }));
        }
        listed.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        return Ok(json!({ "folder": root.display().to_string(), "extensions": listed }));
    };
    let folder = workshop_folder(host, id)?;
    if !folder.is_dir() {
        return Err(HeadlessError::new(
            "unknown_object",
            format!("Atölyede “{id}” yok: extension.workshop.write ile yazın."),
        ));
    }
    match args.get("path").and_then(Value::as_str) {
        None => {
            let files = read_folder(&folder, &limits)?;
            Ok(json!({
                "folder": folder.display().to_string(),
                "files": files.iter().map(|(path, bytes)| json!({ "path": path, "bytes": bytes.len() })).collect::<Vec<_>>(),
            }))
        }
        Some(path) => {
            if let Some(why) = kentos_extensions::path_problem(path) {
                return Err(HeadlessError::new(
                    "invalid_input",
                    format!("“{path}”: {why}"),
                ));
            }
            if let Some(why) = through_link(&folder, path) {
                return Err(HeadlessError::new("invalid_input", why));
            }
            let bytes = std::fs::read(folder.join(path)).map_err(|e| {
                HeadlessError::new("file_not_found", format!("“{path}” okunamadı: {e}"))
            })?;
            let text = String::from_utf8(bytes).map_err(|_| {
                HeadlessError::new("invalid_input", format!("“{path}” metin değil (UTF-8)."))
            })?;
            Ok(json!({ "path": path, "content": text }))
        }
    }
}

/// `extension.workshop.review`: verified, packed beside its folder, opened for the user's review by the host.
pub(super) fn workshop_review(host: &mut dyn Host, args: &Value) -> Result<Value, HeadlessError> {
    let id = text(args, "id")?;
    let folder = workshop_folder(host, id)?;
    stamp_author(host, &folder)?;
    let limits = kentos_extensions::Limits::default();
    let files = read_folder(&folder, &limits)?;
    let v = kentos_extensions::verify(&files, &limits);
    let problems = with_tool_problems(v.manifest.as_ref(), &files, &v.problems);
    let Some(manifest) = v.manifest.as_ref().filter(|_| problems.is_empty()) else {
        return Ok(json!({
            "valid": false,
            "problems": problems,
            "warnings": v.warnings,
            "next": "Doğrulamadan geçmeyen eklenti paketlenmez: sorunları düzeltip yeniden deneyin.",
        }));
    };
    let packed = kentos_extensions::pack(&files, &limits).map_err(|problems| {
        HeadlessError::new(
            "invalid_input",
            problems
                .first()
                .map_or_else(|| "Paketlenemedi.".to_owned(), |p| p.message.clone()),
        )
    })?;
    let file = folder.with_file_name(format!("{id}-{}.kek", manifest.version));
    std::fs::write(&file, &packed.bytes).map_err(|e| {
        HeadlessError::new(
            "write_failed",
            format!("{} yazılamadı: {e}", file.display()),
        )
    })?;
    let opened = host.review_workshop(&file, &folder)?;
    Ok(json!({
        "valid": true,
        "package": file.display().to_string(),
        "digest": packed.digest,
        "warnings": v.warnings,
        "review": opened,
        "next": "Kullanıcı istediği yetenekleri görüp kurmaya karar verir; kurulmadan önce eklenti çalışmaz. Python \
                 katkıları kurulduktan sonra ortamı hazırlanınca çalışır. Kurulduktan sonraki değişiklikleri \
                 extension.workshop.reload uygulama kapanmadan yükler.",
    }))
}

/// `extension.workshop.reload` (plan/eklenti.md ADIM 21's `hot_reload`, docs/adr/8057 §22): the workshop's folder
/// verified as the review verifies it, then the host loads it over the installed extension; nothing when it does not
/// pass.
pub(super) fn workshop_reload(host: &mut dyn Host, args: &Value) -> Result<Value, HeadlessError> {
    let id = text(args, "id")?;
    let folder = workshop_folder(host, id)?;
    stamp_author(host, &folder)?;
    let limits = kentos_extensions::Limits::default();
    let files = read_folder(&folder, &limits)?;
    let v = kentos_extensions::verify(&files, &limits);
    let problems = with_tool_problems(v.manifest.as_ref(), &files, &v.problems);
    if v.manifest.is_none() || !problems.is_empty() {
        return Ok(json!({
            "valid": false,
            "problems": problems,
            "warnings": v.warnings,
            "next": "Doğrulamadan geçmeyen eklenti yüklenmez; kurulu hâli olduğu gibi çalışır. Sorunları düzeltip \
                     yeniden deneyin.",
        }));
    }
    let reloaded = host.reload_extension(id)?;
    Ok(json!({
        "valid": true,
        "warnings": v.warnings,
        "reloaded": reloaded,
        "next": "extension.workshop.preview kullanıcının gördüğünü yazıyla verir.",
    }))
}

/// `extension.sdk` (plan/eklenti.md ADIM 21, docs/adr/8057 §20): the SDK pack, or one of its parts.
pub(super) fn extension_sdk(args: &Value) -> Result<Value, HeadlessError> {
    use kentos_extensions::sdk_pack::{PARTS, sdk_part};
    let Some(part) = args.get("part").and_then(Value::as_str) else {
        return Ok(kentos_extensions::sdk_pack());
    };
    sdk_part(part)
        .map(|value| json!({ "part": part, "value": value }))
        .ok_or_else(|| {
            HeadlessError::new(
                "invalid_input",
                format!("“{part}” paketin bir bölümü değil: {}.", PARTS.join(", ")),
            )
        })
}

/// `extension.blueprint` (plan/eklenti.md ADIM 21, docs/adr/8057 §19): a new extension's working folder as files, valid
/// by construction; nothing is written.
pub(super) fn extension_blueprint(host: &dyn Host, args: &Value) -> Result<Value, HeadlessError> {
    use kentos_extensions::blueprint::{Ask, Contribution, blueprint};
    use kentos_extensions::manifest::Module;
    let module = match args.get("module").and_then(Value::as_str).unwrap_or("cbs") {
        "cbs" => Module::Cbs,
        "harita" => Module::Harita,
        "mimari" => Module::Mimari,
        "yol" => Module::Yol,
        other => {
            return Err(HeadlessError::new(
                "invalid_input",
                format!("“{other}” bir program değil: cbs, harita, mimari ya da yol."),
            ));
        }
    };
    let mut contributions = Vec::new();
    for word in args
        .get("contributions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let word = word.as_str().unwrap_or_default();
        contributions.push(Contribution::parse(word).ok_or_else(|| {
            HeadlessError::new(
                "invalid_input",
                format!(
                    "“{word}” bir katkı değil: command, processing, audit, expression, mapTool, schema, panel, form."
                ),
            )
        })?);
    }
    let name = text(args, "name")?;
    let ask = Ask {
        id: text(args, "id")?.to_owned(),
        name: name.to_owned(),
        summary: args
            .get("summary")
            .and_then(Value::as_str)
            .map_or_else(|| format!("{name} eklentisi."), str::to_owned),
        vertical: args.get("kind").and_then(Value::as_str) != Some("utility"),
        module,
        contributions,
    };
    let files = blueprint(&ask).map_err(|why| HeadlessError::new("invalid_input", why))?;
    // What comes next depends on where the agent writes: its workshop here, or a folder of its own.
    let next = if host.workshop().is_some() {
        format!(
            "Örnekleri isteğe göre değiştirip extension.workshop.write ile atölyeye yazın (id: {}); \
             extension.verify (id ile) doğrular; sorun kalmayınca extension.workshop.review kullanıcının \
             incelemesine açar. Kullanıcıya dosya yazdırmayın: atölye sizin.",
            ask.id
        )
    } else {
        "Dosyaları boş bir klasöre yazın; örnekleri isteğe göre değiştirin; her adımda extension.verify ile \
         doğrulayın. Kütüphane gerekirse klasörde `uv add <paket>` (pyproject.toml ve uv.lock birlikte yazılır). \
         Kurulum kullanıcının incelemesiyle olur."
            .to_owned()
    };
    // The packages it may name (docs/adr/8057 §105, D18): a name an agent makes up installs someone else's code.
    let allowed = host.allowed_packages();
    let list: Vec<Value> = kentos_extensions::python_names::suggested(allowed.as_deref())
        .into_iter()
        .map(|(name, purpose)| json!({ "name": name, "purpose": purpose }))
        .collect();
    let note = if allowed.is_some() {
        "Kurum ilkesi yalnız bu paketlere izin veriyor: başkasını eklemeyin; gerekiyorsa kullanıcıya söyleyin."
    } else {
        "Sık kullanılanlar. Listede olmayan bir paket gerekiyorsa adını uydurmayın: kullanıcıya sorun ya da `uv add` \
         ile ekleyin; kilit çözülmezse ad yanlıştır. Tanınmış bir pakete bir harf uzak ad extension.verify'da uyarı \
         verir."
    };
    Ok(json!({ "files": files, "next": next, "packages": { "list": list, "note": note } }))
}
