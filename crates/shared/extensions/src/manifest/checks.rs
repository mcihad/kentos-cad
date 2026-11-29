//! A manifest's checks: compatibility, dependencies, entry points, Python, contributions and capabilities (manifest.rs's Manifest).

use super::*;

impl Manifest {
    /// Every rule that needs nothing but the manifest: the problems, then the warnings (what works but should be
    /// mended).
    pub fn check(&self) -> (Vec<Problem>, Vec<Problem>) {
        let mut c = Checker {
            m: self,
            problems: Vec::new(),
            warnings: Vec::new(),
        };
        let m = self;
        if !is_extension_id(&m.id) {
            c.add(
                "manifest_id",
                "/id",
                format!(
                    "Kimlik “{}” ters alan adı biçiminde değil: küçük İngilizce harf, rakam ve tire; noktayla ayrılmış en az \
                     iki parça (ör. tr.ornek.mebis).",
                    m.id
                ),
            );
        }
        match Version::parse(&m.version) {
            None => c.add(
                "manifest_version",
                "/version",
                format!(
                    "Sürüm “{}” anlamsal sürüm değil: MAJOR.MINOR.PATCH (ör. 1.0.0; önizleme için 1.1.0-beta.1).",
                    m.version
                ),
            ),
            Some(_) if m.version.contains('+') => c.add(
                "manifest_version",
                "/version",
                "Sürümdeki yapı eki (+…) sürümü ayırt etmez; iki farklı paket aynı sürüm görünürdü. Eki silin.",
            ),
            Some(_) => {}
        }
        c.line("/name", "Ad", &m.name, 80);
        c.line("/summary", "Özet", &m.summary, 160);
        if let Some(description) = &m.description {
            if description.trim().is_empty() {
                c.add(
                    "manifest_text",
                    "/description",
                    "Açıklama boş; yazın ya da alanı silin.",
                );
            } else if description.chars().count() > 4000 {
                c.add(
                    "manifest_text",
                    "/description",
                    "Açıklama en çok 4000 karakter olur.",
                );
            } else if description.as_bytes().windows(2).any(|w| {
                w[0] == b'<' && (w[1].is_ascii_alphabetic() || w[1] == b'/' || w[1] == b'!')
            }) {
                c.add(
                    "manifest_html",
                    "/description",
                    "Açıklama düz metindir; HTML etiketleri gösterilmez. Etiketleri silin.",
                );
            }
        }
        if m.authors.is_empty() {
            c.add(
                "manifest_authors",
                "/authors",
                "Yazar listesi boş; en az bir ad yazın.",
            );
        }
        for (i, author) in m.authors.iter().enumerate() {
            c.line(&format!("/authors/{i}"), "Yazar", author, 100);
            if author.contains('@') {
                c.add(
                    "manifest_authors",
                    format!("/authors/{i}"),
                    "Yazarda e-posta var; e-posta pakete girmez (kişisel veri). İletişimi katalog hesabı doğrular.",
                );
            }
        }
        if let Some(publisher) = &m.publisher_id
            && (!is_local_id(publisher) || publisher.len() < 2)
        {
            c.add(
                "manifest_publisher",
                "/publisherId",
                format!("Yayımcı “{publisher}” olmaz: küçük İngilizce harf, rakam ve tire (ör. ornek-belediye)."),
            );
        }
        if let Some(problem) = spdx_problem(&m.license) {
            c.add("manifest_license", "/license", problem);
        }
        c.path("/licenseFile", &m.license_file, None);
        if let Some(changelog) = &m.changelog_file {
            c.path("/changelogFile", changelog, None);
        }
        if let Some(icon) = &m.icon {
            c.path("/icon", icon, Some(".svg"));
        }
        for (field, link) in [
            ("homepage", &m.links.homepage),
            ("source", &m.links.source),
            ("issues", &m.links.issues),
        ] {
            if let Some(link) = link {
                c.link(&format!("/links/{field}"), link);
            }
        }
        if m.keywords.len() > 20 {
            c.add(
                "manifest_keyword",
                "/keywords",
                "En çok 20 anahtar sözcük olur.",
            );
        }
        let mut seen = BTreeSet::new();
        for (i, keyword) in m.keywords.iter().enumerate() {
            c.line(&format!("/keywords/{i}"), "Anahtar sözcük", keyword, 40);
            if !seen.insert(keyword.to_lowercase()) {
                c.add(
                    "manifest_keyword",
                    format!("/keywords/{i}"),
                    format!("“{keyword}” iki kez yazılmış."),
                );
            }
        }
        if m.modules.is_empty() {
            c.add(
                "manifest_modules",
                "/modules",
                "Program listesi boş; mimari, harita, cbs ya da yol yazın.",
            );
        }
        if m.modules.iter().collect::<BTreeSet<_>>().len() != m.modules.len() {
            c.add(
                "manifest_modules",
                "/modules",
                "Bir program iki kez yazılmış.",
            );
        }
        if m.runtimes.is_empty() {
            c.add(
                "manifest_runtimes",
                "/runtimes",
                "Çalışma ortamı listesi boş; desktop, headless ya da cloud yazın.",
            );
        }
        if m.runtimes.iter().collect::<BTreeSet<_>>().len() != m.runtimes.len() {
            c.add(
                "manifest_runtimes",
                "/runtimes",
                "Bir çalışma ortamı iki kez yazılmış.",
            );
        }
        self.check_compatibility(&mut c);
        self.check_dependencies(&mut c);
        if let Some(schema) = &m.schema_file {
            c.path("/schemaFile", schema, Some(".json"));
        }
        if let Some(l10n) = &m.l10n {
            if !is_language(&l10n.default) {
                c.add(
                    "manifest_l10n",
                    "/l10n/default",
                    format!("“{}” bir dil kodu değil (ör. tr, en, pt-BR).", l10n.default),
                );
            }
            for (language, file) in &l10n.files {
                let at = format!("/l10n/files/{}", segment(language));
                if !is_language(language) {
                    c.add(
                        "manifest_l10n",
                        &at,
                        format!("“{language}” bir dil kodu değil (ör. tr, en, pt-BR)."),
                    );
                } else if *language == l10n.default {
                    c.add(
                        "manifest_l10n",
                        &at,
                        format!(
                            "“{language}” varsayılan dil; manifest zaten bu dilde, çevirisi olmaz."
                        ),
                    );
                }
                c.path(&at, file, Some(".json"));
            }
        }
        if let Some(deprecation) = &m.deprecation {
            c.line(
                "/deprecation/message",
                "Emeklilik notu",
                &deprecation.message,
                300,
            );
            if let Some(next) = &deprecation.replaced_by
                && (!is_extension_id(next) || *next == m.id)
            {
                c.add(
                    "manifest_deprecation",
                    "/deprecation/replacedBy",
                    format!("“{next}” yerine geçen başka bir eklentinin kimliği olmalı."),
                );
            }
        }
        let ids = self.check_entrypoints(&mut c);
        self.check_python(&mut c);
        let requested: BTreeSet<Capability> =
            m.requested_capabilities.iter().map(|r| r.id).collect();
        self.check_contributions(&mut c, &ids, &requested);
        self.check_capabilities(&mut c);
        if m.entrypoints.is_empty() && m.contributions.is_empty() {
            c.add(
                "manifest_empty",
                "",
                "Paket hiçbir şey eklemiyor: bir komut, form, veri kaynağı ya da yerleşik komuta bağlı bir şerit \
                 düğmesi ekleyin.",
            );
        }
        if let Some(generated) = &m.generated {
            c.problems.extend(generated.problems(FILE));
        }
        (c.problems, c.warnings)
    }

    pub(super) fn check_compatibility(&self, c: &mut Checker<'_>) {
        let compatibility = &self.compatibility;
        let protocol = compatibility.sdk_protocol;
        if protocol.min == 0 || protocol.min > protocol.max {
            c.add(
                "manifest_compat",
                "/compatibility/sdkProtocol",
                format!(
                    "Eklenti arayüzü aralığı {}–{} olmaz: en az 1, “min” “max”tan büyük olmaz.",
                    protocol.min, protocol.max
                ),
            );
        }
        if let Some(range) = &compatibility.kentos {
            let read = |c: &mut Checker<'_>, field: &str, text: &Option<String>| {
                text.as_deref().and_then(|text| {
                    let version = Version::parse(text);
                    if version.is_none() {
                        c.add(
                            "manifest_compat",
                            format!("/compatibility/kentos/{field}"),
                            format!("KentOS sürümü “{text}” anlamsal sürüm değil (ör. 0.2.0)."),
                        );
                    }
                    version
                })
            };
            let min = read(c, "min", &range.min);
            let max = read(c, "maxExclusive", &range.max_exclusive);
            if range.min.is_none() && range.max_exclusive.is_none() {
                c.add(
                    "manifest_compat",
                    "/compatibility/kentos",
                    "KentOS aralığı boş; “min” ya da “maxExclusive” yazın ya da alanı silin.",
                );
            }
            if let (Some(min), Some(max)) = (min, max)
                && min >= max
            {
                c.add(
                    "manifest_compat",
                    "/compatibility/kentos",
                    format!("KentOS aralığı boş: {min} ile {max} öncesi arasında sürüm yok."),
                );
            }
        }
        if compatibility
            .operating_systems
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != compatibility.operating_systems.len()
        {
            c.add(
                "manifest_compat",
                "/compatibility/operatingSystems",
                "Bir işletim sistemi iki kez yazılmış.",
            );
        }
    }

    pub(super) fn check_dependencies(&self, c: &mut Checker<'_>) {
        let mut seen = BTreeSet::new();
        for (i, dependency) in self.dependencies.extensions.iter().enumerate() {
            let at = format!("/dependencies/extensions/{i}");
            if !is_extension_id(&dependency.id) {
                c.add(
                    "manifest_dependency",
                    format!("{at}/id"),
                    format!(
                        "“{}” bir eklenti kimliği değil (ör. tr.ornek.kent-temel).",
                        dependency.id
                    ),
                );
            } else if dependency.id == self.id {
                c.add(
                    "manifest_dependency_cycle",
                    format!("{at}/id"),
                    "Eklenti kendisine bağımlı olamaz.",
                );
            } else if !seen.insert(dependency.id.as_str()) {
                c.add(
                    "manifest_dependency",
                    format!("{at}/id"),
                    format!(
                        "“{}” iki kez yazılmış; tek kayıtta birleştirin.",
                        dependency.id
                    ),
                );
            }
            if VersionReq::parse(&dependency.version).is_none() {
                c.add(
                    "manifest_dependency",
                    format!("{at}/version"),
                    format!(
                        "Sürüm aralığı “{}” okunamadı: virgülle ayrılmış koşullar (ör. “>=1.2, <2”, “^1.2”, “~1.2.3”).",
                        dependency.version
                    ),
                );
            }
        }
    }

    /// The entrypoints' own rules; their local ids and kinds, ids unique across them and the data sources.
    pub(super) fn check_entrypoints<'m>(&'m self, c: &mut Checker<'_>) -> BTreeMap<&'m str, Kind> {
        let e = &self.entrypoints;
        let mut ids: BTreeMap<&str, Kind> = BTreeMap::new();
        let mut claim = |c: &mut Checker<'_>, at: String, id: &'m str, kind: Kind| {
            c.local_id(&format!("{at}/id"), id);
            if let Some(&other) = ids.get(id) {
                c.add(
                    "manifest_duplicate_id",
                    format!("{at}/id"),
                    format!(
                        "“{id}” kimliği hem bir {} hem bir {} için kullanılmış; katkı kimlikleri pakette tektir.",
                        other.words(),
                        kind.words()
                    ),
                );
            } else {
                ids.insert(id, kind);
            }
        };
        for (i, entry) in e.commands.iter().enumerate() {
            let at = format!("/entrypoints/commands/{i}");
            claim(c, at.clone(), &entry.id, Kind::Command);
            c.line(&format!("{at}/title"), "Başlık", &entry.title, 80);
            if let Some(icon) = &entry.icon {
                c.icon(&format!("{at}/icon"), icon);
            }
            c.handler(&format!("{at}/handler"), &entry.handler);
        }
        for (i, entry) in e.map_tools.iter().enumerate() {
            let at = format!("/entrypoints/mapTools/{i}");
            claim(c, at.clone(), &entry.id, Kind::MapTool);
            c.line(&format!("{at}/title"), "Başlık", &entry.title, 80);
            if let Some(icon) = &entry.icon {
                c.icon(&format!("{at}/icon"), icon);
            }
            c.handler(&format!("{at}/handler"), &entry.handler);
            match (entry.template_width_m, entry.template_length_m) {
                (None, None) => {}
                (Some(w), Some(l)) => {
                    if !matches!(
                        entry.capture,
                        Capture::Rectangle | Capture::OrientedRectangle
                    ) {
                        c.add(
                            "manifest_map_tool",
                            &at,
                            "Şablon ölçüsü yalnız dikdörtgen yakalamada (rectangle, orientedRectangle) olur.",
                        );
                    }
                    if !(w.is_finite()
                        && l.is_finite()
                        && w > 0.0
                        && l > 0.0
                        && w <= 1000.0
                        && l <= 1000.0)
                    {
                        c.add(
                            "manifest_map_tool",
                            &at,
                            "Şablon ölçüleri metre cinsinden 0'dan büyük ve en çok 1000 olur.",
                        );
                    }
                }
                _ => c.add(
                    "manifest_map_tool",
                    &at,
                    "Şablonun eni ile boyu birlikte yazılır (templateWidthM ve templateLengthM).",
                ),
            }
            for (j, layer) in entry.snap_layers.iter().enumerate() {
                if !is_schema_name(layer) {
                    c.add(
                        "manifest_map_tool",
                        format!("{at}/snapLayers/{j}"),
                        format!(
                            "“{layer}” bir katman şeması adı değil: küçük harf, rakam ve alt çizgi."
                        ),
                    );
                }
            }
        }
        for (i, entry) in e.processing.iter().enumerate() {
            let at = format!("/entrypoints/processing/{i}");
            claim(c, at.clone(), &entry.id, Kind::Processing);
            c.path(
                &format!("{at}/descriptor"),
                &entry.descriptor,
                Some(".tool.json"),
            );
            c.handler(&format!("{at}/handler"), &entry.handler);
        }
        for (i, entry) in e.audits.iter().enumerate() {
            let at = format!("/entrypoints/audits/{i}");
            claim(c, at.clone(), &entry.id, Kind::Audit);
            c.line(&format!("{at}/title"), "Başlık", &entry.title, 80);
            c.handler(&format!("{at}/handler"), &entry.handler);
        }
        for (i, entry) in e.expressions.iter().enumerate() {
            let at = format!("/entrypoints/expressions/{i}");
            claim(c, at.clone(), &entry.id, Kind::Expression);
            if let Some(title) = &entry.title {
                c.line(&format!("{at}/title"), "Başlık", title, 80);
            }
            c.handler(&format!("{at}/handler"), &entry.handler);
            expression_examples(c, &at, &entry.examples);
        }
        for (i, entry) in e.panels.iter().enumerate() {
            let at = format!("/entrypoints/panels/{i}");
            claim(c, at.clone(), &entry.id, Kind::Panel);
            c.line(&format!("{at}/title"), "Başlık", &entry.title, 80);
            c.path(
                &format!("{at}/definition"),
                &entry.definition,
                Some(".panel.json"),
            );
        }
        for (i, entry) in e.forms.iter().enumerate() {
            let at = format!("/entrypoints/forms/{i}");
            claim(c, at.clone(), &entry.id, Kind::Form);
            c.path(
                &format!("{at}/definition"),
                &entry.definition,
                Some(".kform"),
            );
        }
        for (i, source) in self.contributions.data_sources.iter().enumerate() {
            claim(
                c,
                format!("/contributions/dataSources/{i}"),
                &source.id,
                Kind::DataSource,
            );
        }
        ids
    }

    pub(super) fn check_python(&self, c: &mut Checker<'_>) {
        let handlers = self.handlers();
        match &self.python {
            None if !handlers.is_empty() => c.add(
                "manifest_python_missing",
                handlers[0].0.clone(),
                "Katkılar Python işlevi çağırıyor ama “python” alanı yok: projectFile (pyproject.toml) ve lockFile \
                 (uv.lock) yazın.",
            ),
            None => {}
            Some(python) => {
                if handlers.is_empty() {
                    c.warn(
                        "manifest_python_unused",
                        "/python",
                        "Python projesi var ama hiçbir katkı onu çağırmıyor; “python” alanını ve dosyalarını silin.",
                    );
                }
                c.path("/python/projectFile", &python.project_file, Some("pyproject.toml"));
                c.path("/python/lockFile", &python.lock_file, Some("uv.lock"));
                let folder = |p: &str| p.rsplit_once('/').map_or("", |(f, _)| f).to_owned();
                if folder(&python.project_file) != folder(&python.lock_file) {
                    c.add(
                        "manifest_python",
                        "/python/lockFile",
                        "uv.lock, pyproject.toml ile aynı klasörde olmalı.",
                    );
                }
                for (key, feature) in &python.optional_features {
                    let at = format!("/python/optionalFeatures/{}", segment(key));
                    c.local_id(&at, key);
                    if !is_extra(&feature.extra) {
                        c.add(
                            "manifest_python",
                            format!("{at}/extra"),
                            format!(
                                "“{}” bir Python ek bağımlılık grubu adı değil: küçük harf, rakam ve tire.",
                                feature.extra
                            ),
                        );
                    }
                    c.line(&format!("{at}/label"), "Seçenek adı", &feature.label, 60);
                }
            }
        }
    }

    pub(super) fn check_contributions(
        &self,
        c: &mut Checker<'_>,
        ids: &BTreeMap<&str, Kind>,
        requested: &BTreeSet<Capability>,
    ) {
        let contributions = &self.contributions;
        if self.kind == ExtensionKind::Utility && !contributions.ribbon_tabs.is_empty() {
            c.add(
                "manifest_utility_tab",
                "/contributions/ribbonTabs",
                "Yardımcı (utility) eklenti şerit sekmesi açamaz; düğmelerini sağ tık menüsüne koyun ya da “kind”ı \
                 “vertical” yapın.",
            );
        }
        let mut tabs = BTreeSet::new();
        for (i, tab) in contributions.ribbon_tabs.iter().enumerate() {
            let at = format!("/contributions/ribbonTabs/{i}");
            c.local_id(&format!("{at}/id"), &tab.id);
            if !tabs.insert(tab.id.as_str()) {
                c.add(
                    "manifest_duplicate_id",
                    format!("{at}/id"),
                    format!("“{}” sekmesi iki kez tanımlanmış.", tab.id),
                );
            }
            c.line(&format!("{at}/label"), "Sekme adı", &tab.label, 40);
            if !self.modules.contains(&tab.module) {
                c.add(
                    "manifest_tab_module",
                    format!("{at}/module"),
                    format!(
                        "Sekme “{}” programında ama bu program “modules” listesinde yok.",
                        tab.module.id()
                    ),
                );
            }
            if tab.panels.is_empty() {
                c.add(
                    "manifest_tab_empty",
                    format!("{at}/panels"),
                    "Sekmede hiç panel yok.",
                );
            }
            for (j, panel) in tab.panels.iter().enumerate() {
                let at = format!("{at}/panels/{j}");
                c.line(&format!("{at}/label"), "Panel adı", &panel.label, 40);
                if panel.items.is_empty() {
                    c.add(
                        "manifest_tab_empty",
                        format!("{at}/items"),
                        "Panelde hiç düğme yok.",
                    );
                }
                for (k, item) in panel.items.iter().enumerate() {
                    let at = format!("{at}/items/{k}");
                    let found = targets(
                        &item.command,
                        &item.map_tool,
                        &item.processing,
                        &item.audit,
                        &item.panel,
                        &item.form,
                        &item.data_source,
                    );
                    c.item(&at, found, item.builtin.as_deref(), ids);
                    if let Some(label) = &item.label {
                        c.line(&format!("{at}/label"), "Düğme adı", label, 40);
                    }
                    if item.builtin.is_some() && item.label.is_none() {
                        c.add(
                            "manifest_item_label",
                            &at,
                            "Yerleşik komuta bağlı düğmenin adı (label) yazılır; sekmede neyi açtığı görünsün.",
                        );
                    }
                    if let Some(icon) = &item.icon {
                        c.icon(&format!("{at}/icon"), icon);
                    }
                    if let Some(when) = &item.when {
                        c.when(&format!("{at}/when"), when, requested);
                    }
                }
            }
        }
        for (i, item) in contributions.context_menus.iter().enumerate() {
            let at = format!("/contributions/contextMenus/{i}");
            let found = targets(
                &item.command,
                &item.map_tool,
                &item.processing,
                &item.audit,
                &item.panel,
                &item.form,
                &item.data_source,
            );
            c.item(&at, found, item.builtin.as_deref(), ids);
            if let Some(label) = &item.label {
                c.line(&format!("{at}/label"), "Menü adı", label, 60);
            }
            if item.builtin.is_some() && item.label.is_none() {
                c.add(
                    "manifest_item_label",
                    &at,
                    "Yerleşik komuta bağlı menü öğesinin adı (label) yazılır.",
                );
            }
            if let Some(icon) = &item.icon {
                c.icon(&format!("{at}/icon"), icon);
            }
            if let Some(when) = &item.when {
                c.when(&format!("{at}/when"), when, requested);
            }
        }
        reach::check(self, c);
        let hosts: BTreeSet<&str> = self
            .requested_capabilities
            .iter()
            .filter(|r| r.id == Capability::Network)
            .flat_map(|r| r.hosts.iter().map(String::as_str))
            .collect();
        for (i, source) in contributions.data_sources.iter().enumerate() {
            let at = format!("/contributions/dataSources/{i}");
            c.line(&format!("{at}/title"), "Başlık", &source.title, 80);
            match (source.kind, &source.url, &source.file) {
                (DataSourceKind::Geopackage, None, Some(file)) => c.path(&format!("{at}/file"), file, Some(".gpkg")),
                (DataSourceKind::Geopackage, _, _) => c.add(
                    "manifest_data_source",
                    &at,
                    "GeoPackage kaynağı paketteki bir .gpkg dosyasını gösterir: “file” yazın, “url” yazmayın.",
                ),
                (_, Some(url), None) => match url_host(url) {
                    Err(problem) => c.add("manifest_data_source", format!("{at}/url"), problem),
                    Ok((host, secure)) => {
                        if !hosts.contains(host.as_str()) {
                            c.add(
                                "manifest_data_source_host",
                                format!("{at}/url"),
                                format!(
                                    "Kaynağın sunucusu “{host}” “network” yeteneğinin “hosts” listesinde yok; kullanıcı \
                                     eklentinin nereye bağlandığını kurmadan önce görmeli. Listeye ekleyin."
                                ),
                            );
                        }
                        if !secure {
                            c.warn(
                                "manifest_link_insecure",
                                format!("{at}/url"),
                                format!("“{url}” şifresiz (http); servis https veriyorsa onu yazın."),
                            );
                        }
                        if url.len() > 2000 {
                            c.add("manifest_data_source", format!("{at}/url"), "Adres en çok 2000 karakter olur.");
                        }
                    }
                },
                _ => c.add(
                    "manifest_data_source",
                    &at,
                    "Servis kaynağı adresini “url” ile verir; “file” yalnız GeoPackage içindir.",
                ),
            }
            if source.kind.names_layers() && source.layers.is_empty() {
                c.add(
                    "manifest_data_source",
                    format!("{at}/layers"),
                    "Servisin hangi katmanı açılacak: “layers” listesine en az bir katman adı yazın.",
                );
            }
            for (j, layer) in source.layers.iter().enumerate() {
                c.line(&format!("{at}/layers/{j}"), "Katman adı", layer, 200);
            }
            if let Some(crs) = &source.crs {
                let ok = crs.split_once(':').is_some_and(|(authority, code)| {
                    !authority.is_empty()
                        && authority
                            .bytes()
                            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                        && !code.is_empty()
                        && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')
                });
                if !ok {
                    c.add(
                        "manifest_data_source",
                        format!("{at}/crs"),
                        format!("“{crs}” bir koordinat sistemi kimliği değil (ör. EPSG:5254)."),
                    );
                }
            }
            if let Some(attribution) = &source.attribution {
                c.line(
                    &format!("{at}/attribution"),
                    "Kaynak gösterme",
                    attribution,
                    200,
                );
            }
            if let Some(note) = &source.license_note {
                c.line(&format!("{at}/licenseNote"), "Lisans notu", note, 500);
            }
        }
    }

    pub(super) fn check_capabilities(&self, c: &mut Checker<'_>) {
        let mut seen = BTreeSet::new();
        for (i, request) in self.requested_capabilities.iter().enumerate() {
            let at = format!("/requestedCapabilities/{i}");
            let id = request.id;
            if !seen.insert(id) {
                c.add(
                    "manifest_capability_duplicate",
                    format!("{at}/id"),
                    format!("“{}” iki kez istenmiş; tek kayıtta birleştirin.", id.id()),
                );
            }
            if !id.scopes().contains(&request.scope) {
                let allowed: Vec<&str> = id.scopes().iter().map(|s| s.id()).collect();
                c.add(
                    "manifest_capability_scope",
                    format!("{at}/scope"),
                    format!(
                        "“{}” “{}” kapsamında istenmez; geçerli kapsamlar: {}.",
                        id.id(),
                        request.scope.id(),
                        allowed.join(", ")
                    ),
                );
            }
            let reason = request.reason.trim();
            if reason.is_empty() {
                c.add(
                    "manifest_capability_reason",
                    format!("{at}/reason"),
                    format!(
                        "“{}” için gerekçe yok; kullanıcıya neden gerektiğini kısa bir Türkçe cümleyle yazın.",
                        id.id()
                    ),
                );
            } else {
                c.line(&format!("{at}/reason"), "Gerekçe", &request.reason, 120);
            }
            if id == Capability::Network {
                if request.hosts.is_empty() {
                    c.add(
                        "manifest_capability_network",
                        format!("{at}/hosts"),
                        "“network” hangi sunuculara bağlanacağını “hosts” ile söyler (ör. harita.ornek.bel.tr).",
                    );
                }
                let mut hosts = BTreeSet::new();
                for (j, host) in request.hosts.iter().enumerate() {
                    if !is_host(host) {
                        c.add(
                            "manifest_capability_network",
                            format!("{at}/hosts/{j}"),
                            format!(
                                "“{host}” bir sunucu adı değil: küçük harfli, noktalı alan adı ya da IPv4 adresi; şema, \
                                 yol ve joker (*) yazılmaz."
                            ),
                        );
                    } else if !hosts.insert(host.as_str()) {
                        c.add(
                            "manifest_capability_network",
                            format!("{at}/hosts/{j}"),
                            format!("“{host}” iki kez yazılmış."),
                        );
                    }
                }
                if request.sends_data_to_ai.is_none() {
                    c.add(
                        "manifest_capability_network",
                        format!("{at}/sendsDataToAi"),
                        "“network” dış bir yapay zekâ servisine veri gönderip göndermediğini söyler: sendsDataToAi \
                         true ya da false.",
                    );
                }
            } else if !request.hosts.is_empty() || request.sends_data_to_ai.is_some() {
                c.add(
                    "manifest_capability_network",
                    &at,
                    "“hosts” ve “sendsDataToAi” yalnız “network” yeteneğinde yazılır.",
                );
            }
        }
        let needed = self.needed_capabilities();
        let missing: Vec<String> = needed
            .iter()
            .filter(|(capability, _)| !seen.contains(capability))
            .map(|(capability, why)| format!("{} ({why})", capability.id()))
            .collect();
        if !missing.is_empty() {
            c.add(
                "manifest_capability_missing",
                "/requestedCapabilities",
                format!(
                    "Katkılar istenmemiş yetenek kullanıyor; kullanıcı kurmadan önce hepsini görmeli. Gerekçesiyle \
                     ekleyin: {}.",
                    missing.join("; ")
                ),
            );
        }
        for (i, request) in self.requested_capabilities.iter().enumerate() {
            if request.id.is_contribution() && !needed.contains_key(&request.id) {
                c.warn(
                    "manifest_capability_unused",
                    format!("/requestedCapabilities/{i}"),
                    format!(
                        "“{}” isteniyor ama onu kullanan katkı yok; silin.",
                        request.id.id()
                    ),
                );
            }
        }
    }

    /// The capabilities what the manifest adds needs, with the reason in words.
    pub(super) fn needed_capabilities(&self) -> BTreeMap<Capability, &'static str> {
        let e = &self.entrypoints;
        let k = &self.contributions;
        let mut needed = BTreeMap::new();
        for (yes, capability, why) in [
            (
                !k.ribbon_tabs.is_empty(),
                Capability::UiRibbonTab,
                "şerit sekmesi",
            ),
            (
                !k.context_menus.is_empty(),
                Capability::UiContextMenu,
                "sağ tık menüsü",
            ),
            (!e.panels.is_empty(), Capability::UiPanel, "panel"),
            (
                !e.processing.is_empty(),
                Capability::ProcessingProvider,
                "İşlemler aracı",
            ),
            (!e.audits.is_empty(), Capability::AuditProvider, "denetim"),
            (
                !e.expressions.is_empty(),
                Capability::ExpressionProvider,
                "ifade işlevi",
            ),
            (!e.map_tools.is_empty(), Capability::MapTool, "harita aracı"),
            (
                !k.data_sources.is_empty(),
                Capability::DataSource,
                "veri kaynağı",
            ),
            (
                k.data_sources.iter().any(|s| s.url.is_some()),
                Capability::Network,
                "servis adresi olan veri kaynağı",
            ),
        ] {
            if yes {
                needed.insert(capability, why);
            }
        }
        needed
    }
}
