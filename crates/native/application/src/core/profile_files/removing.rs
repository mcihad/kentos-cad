//! Profile files removed and migrated (profile_files.rs re-exports it).

use super::*;

// ── Remove ──────────────────────────────────────────────────────────────────────────────────────────────────────

pub mod remove {
    use super::*;

    /// What the removal takes out and says.
    struct Planned {
        out: ProfileRemoved,
        warnings: Vec<CommandWarning>,
    }

    fn check(doc: &Document, input: &ProfilesRemove) -> Result<Planned, Stop> {
        checks::revision(doc, input.expected_revision.as_deref())?;
        let shelf = Shelf::of(doc, input.drawing.as_deref());
        let kind = input.kind;
        let name = input.name.as_str();
        let folder_file = shelf.folder_file(kind, name);
        let Some(kept) = shelf.carried(kind, name) else {
            let besides = match &folder_file {
                Some(path) => format!(
                    " Klasördeki {} bu komutla silinmez; dosyayı klasörden kaldırın.",
                    path.display()
                ),
                None => String::new(),
            };
            return Err(match kind {
                ProfileFileKind::Profile => fail(
                    codes::UNKNOWN_PROFILE,
                    format!("Çizimin içinde “{name}” profili yok.{besides}"),
                    "name",
                ),
                ProfileFileKind::Mapping => fail(
                    codes::UNKNOWN_MAPPING,
                    format!("Çizimin içinde “{name}” eşlemesi yok.{besides}"),
                    "name",
                ),
            });
        };
        let mut warnings = Vec::new();
        if kind == ProfileFileKind::Profile && folder_file.is_none() {
            // The mappings that name the profile, the drawing's and the folder's; none of them is checked from now on.
            let mut naming: Vec<String> = Vec::new();
            for f in shelf
                .carried
                .iter()
                .filter(|f| f.kind == ProfileFileKind::Mapping)
            {
                if let Ok(Parsed::Mapping(m)) = read_carried(f)
                    && m.profile == name
                {
                    naming.push(m.name.clone());
                }
            }
            if let Some(dir) = folder_of(input.drawing.as_deref())
                && let Ok(read) = std::fs::read_dir(&dir)
            {
                let mut found: Vec<String> = read
                    .flatten()
                    .filter_map(|e| {
                        e.file_name()
                            .to_string_lossy()
                            .strip_suffix(MAPPING_SUFFIX)
                            .map(str::to_owned)
                    })
                    .filter(|n| shelf.carried(ProfileFileKind::Mapping, n).is_none())
                    .collect();
                found.sort();
                for n in found {
                    if let Ok(Some(m)) = load_mapping(Shelf::folder(input.drawing.as_deref()), &n)
                        && m.profile == name
                    {
                        naming.push(m.name.clone());
                    }
                }
            }
            for m in naming {
                warnings.push(warn(
                    codes::PROFILE_STILL_NAMED,
                    format!(
                        "“{m}” eşlemesi “{name}” profilini adlandırıyor; profilin başka kopyası kalmadı, eşleme profille denetlenemez."
                    ),
                    Some("name".into()),
                ));
            }
        }
        Ok(Planned {
            out: ProfileRemoved {
                kind,
                name: name.to_owned(),
                bytes: kept.text.len() as u64,
                folder_path: folder_file.map(|p| p.display().to_string()),
            },
            warnings,
        })
    }

    pub fn validate(cx: &ExecutionContext<'_>, input: &ProfilesRemove) -> CommandResult<()> {
        match check(cx.doc, input) {
            Ok(p) => CommandResult::Completed {
                output: (),
                warnings: p.warnings,
            },
            Err(stop) => stop.into(),
        }
    }

    pub fn plan(
        cx: &ExecutionContext<'_>,
        input: &ProfilesRemove,
    ) -> CommandResult<ProfileRemoved> {
        match check(cx.doc, input) {
            Ok(p) => CommandResult::Completed {
                output: p.out,
                warnings: p.warnings,
            },
            Err(stop) => stop.into(),
        }
    }

    /// The copy taken out of the drawing's settings: an edit, not an undo step (docs/adr/0735 §3); the journal keeps
    /// the command's own row.
    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: ProfilesRemove,
    ) -> CommandResult<ProfileRemoved> {
        crate::call::recorded(
            cx,
            kentos_commands::CAD_PROFILES_REMOVE,
            kentos_commands::CAD_PROFILES_REMOVE_VERSION,
            input,
            write_execute,
        )
    }

    fn write_execute(
        cx: &mut ExecutionContext<'_>,
        input: ProfilesRemove,
    ) -> CommandResult<ProfileRemoved> {
        let p = match check(cx.doc, &input) {
            Ok(p) => p,
            Err(stop) => return stop.into(),
        };
        let mut settings = cx.doc.settings().clone();
        settings
            .profile_files
            .retain(|f| !(f.kind == input.kind && f.name == input.name));
        cx.doc.set_settings(settings);
        CommandResult::Completed {
            output: p.out,
            warnings: p.warnings,
        }
    }
}

// ── Migrate ─────────────────────────────────────────────────────────────────────────────────────────────────────

pub mod migrate {
    use super::*;

    /// The steps to run, in order, with the migration each belongs to, after the checks that need no drawing.
    struct Chain {
        profile: DataProfile,
        from: u32,
        to: u32,
        steps: Vec<(u32, u32, MigrationStep)>,
        /// The institution's mapping the steps are read through (docs/adr/0647 §4).
        mapping: Option<ProfileMapping>,
    }

    fn chain(doc: &Document, input: &ProfilesMigrate) -> Result<Chain, Stop> {
        let shelf = Shelf::of(doc, input.drawing.as_deref());
        let profile = profiles::profile_only(input.name.as_deref(), input.profile.as_ref(), shelf)?;
        let from = input.from;
        let to = input.to.unwrap_or(profile.release);
        if from == 0 || to <= from || to > profile.release {
            return Err(fail(
                codes::INVALID_MIGRATION,
                format!(
                    "{from}. sürümden {to}. sürüme göç olmaz: hedef kaynaktan büyük ve en çok profilin sürümü ({}) olmalı.",
                    profile.release
                ),
                if input.to.is_some() { "to" } else { "from" },
            ));
        }
        let mut steps = Vec::new();
        for release in from..to {
            let Some(m) = profile.migrations.iter().find(|m| m.from == release) else {
                return Err(fail(
                    codes::MIGRATION_GAP,
                    format!(
                        "“{}” profilinde {release}. sürümden {}. sürüme göç yok; {from}. ile {to}. sürüm arasında kesintisiz yol kurulamaz.",
                        profile.name,
                        release + 1
                    ),
                    "from",
                ));
            };
            for (i, s) in m.steps.iter().enumerate() {
                steps.push((release, i as u32, s.clone()));
            }
        }
        let mapping = profiles::mapping_for(
            &profile,
            input.mapping.as_ref(),
            input.mapping_name.as_deref(),
            shelf,
        )?;
        Ok(Chain {
            profile,
            from,
            to,
            steps,
            mapping,
        })
    }

    fn check(doc: &Document, input: &ProfilesMigrate) -> Result<Chain, Stop> {
        let c = chain(doc, input)?;
        checks::revision(doc, input.expected_revision.as_deref())?;
        Ok(c)
    }

    /// A step as it was run.
    struct Outcome {
        layer: Option<String>,
        applied: bool,
        objects: u32,
        note: String,
        warning: Option<(&'static str, String)>,
        losses: Vec<Loss>,
    }

    impl Outcome {
        fn skipped(layer: Option<String>, note: String) -> Self {
            Outcome {
                layer,
                applied: false,
                objects: 0,
                note,
                warning: None,
                losses: Vec::new(),
            }
        }

        fn missing(layer: Option<String>, note: String) -> Self {
            Outcome {
                warning: Some((codes::MIGRATION_STEP_SKIPPED, note.clone())),
                ..Outcome::skipped(layer, note)
            }
        }

        fn locked(layer: &str, name: &str) -> Self {
            let note = format!(
                "“{name}” katmanı kilitli; adım atlandı. Kilidi Katmanlar panelinden açın."
            );
            Outcome {
                warning: Some((codes::PROFILE_LAYER_SKIPPED, note.clone())),
                ..Outcome::skipped(Some(layer.to_owned()), note)
            }
        }
    }

    /// Objects whose value did not fit, by layer, field, how it ended and the value.
    struct Loss {
        layer: String,
        layer_name: String,
        field: String,
        kind: LossKind,
        value: String,
        uids: Vec<String>,
        count: u32,
    }

    fn refuse(why: impl Into<String>) -> Stop {
        fail(codes::LAYER_REFUSED, why.into(), "profile")
    }

    fn here(doc: &Document, path: &[String]) -> Result<Place, Stop> {
        Ok(profiles::find(doc.layers().nodes(), path))
    }

    /// The name of a layer, for a message.
    fn name_of(doc: &Document, id: &str) -> String {
        doc.layers()
            .get(id)
            .map_or_else(|| id.to_owned(), |n| n.name.clone())
    }

    fn words(path: &[String]) -> String {
        profiles::path_words(path)
    }

    fn run_step(
        doc: &mut Document,
        profile: &DataProfile,
        step: &MigrationStep,
        touched: &mut HashSet<Slot>,
    ) -> Result<Outcome, Stop> {
        match step {
            MigrationStep::RenameLayer { layer, to } => rename_layer(doc, layer, to),
            MigrationStep::RenameField { layer, from, to } => {
                rename_field(doc, layer, from, to, touched)
            }
            MigrationStep::ChangeFieldType {
                layer,
                field,
                on_fail,
            } => change_type(doc, profile, layer, field, *on_fail, touched),
            MigrationStep::MapValues { layer, field, map } => {
                map_values(doc, layer, field, map, touched)
            }
            MigrationStep::RetireCode {
                domain,
                code,
                replace_with,
            } => retire_code(doc, domain, code, replace_with.as_deref(), touched),
            MigrationStep::RenameDomain { domain, to } => rename_domain(doc, domain, to),
        }
    }

    /// docs/adr/0647 §3: the project's list takes the new id; every field linked to it follows, its codes and the
    /// objects' values stay.
    fn rename_domain(doc: &mut Document, domain: &str, to: &str) -> Result<Outcome, Stop> {
        let (old, to) = (domain.trim(), to.trim());
        let domains = doc.settings().domains.clone();
        let Some(d) = domains.iter().find(|d| d.id == old) else {
            if domains.iter().any(|d| d.id == to) {
                return Ok(Outcome::skipped(
                    None,
                    format!("“{old}” değer listesi zaten “{to}” kimliğiyle duruyor."),
                ));
            }
            return Ok(Outcome::missing(
                None,
                format!("Projede “{old}” değer listesi yok; adım atlandı."),
            ));
        };
        let name = d.name.clone();
        if domains.iter().any(|d| d.id == to) {
            return Err(fail(
                codes::DOMAIN_EXISTS,
                format!(
                    "“{name}” listesinin kimliği “{to}” olamaz: projede bu kimlikte bir liste var."
                ),
                "profile",
            ));
        }
        // The linked fields as they are, each taking the new id once the list has it.
        let relinked: Vec<(String, Vec<LayerField>)> = doc
            .layers()
            .leaves()
            .into_iter()
            .filter(|n| n.fields.iter().any(|f| f.domain.as_deref() == Some(old)))
            .map(|n| {
                let fields = n
                    .fields
                    .iter()
                    .map(|f| {
                        let mut f = f.clone();
                        if f.domain.as_deref() == Some(old) {
                            f.domain = Some(to.to_owned());
                        }
                        f
                    })
                    .collect();
                (n.id.clone(), fields)
            })
            .collect();
        let linked: usize = relinked
            .iter()
            .map(|(_, fs)| {
                fs.iter()
                    .filter(|f| f.domain.as_deref() == Some(to))
                    .count()
            })
            .sum();
        let next: Vec<FieldDomain> = domains
            .iter()
            .map(|x| {
                let mut x = x.clone();
                if x.id == old {
                    x.id = to.to_owned();
                }
                x
            })
            .collect();
        doc.set_domains(next, STEP).map_err(|r| refuse(r.0))?;
        for (layer, fields) in relinked {
            doc.set_layer_fields(&layer, fields, &[])
                .map_err(|r| refuse(r.0))?;
        }
        Ok(Outcome {
            layer: None,
            applied: true,
            objects: 0,
            note: format!(
                "“{name}” listesinin kimliği “{to}” oldu; {linked} alan yeni kimliğe bağlandı."
            ),
            warning: None,
            losses: Vec::new(),
        })
    }

    // ── A migration read through an institution's mapping (docs/adr/0647 §4) ─────────────────────────────────

    /// `path` taken through the chain's layer renames after the `k`th step: its name at the target release.
    fn final_path(steps: &[(u32, u32, MigrationStep)], k: usize, path: &[String]) -> Vec<String> {
        let mut cur = path.to_vec();
        for (_, _, s) in &steps[k + 1..] {
            if let MigrationStep::RenameLayer { layer, to } = s
                && *layer == cur
                && let Some(last) = cur.last_mut()
            {
                *last = to.trim().to_owned();
            }
        }
        cur
    }

    /// The profile's class whose layer `path` (at the `k`th step) becomes.
    fn class_at<'a>(c: &'a Chain, k: usize, path: &[String]) -> Option<&'a ProfileClass> {
        let last = final_path(&c.steps, k, path);
        c.profile.classes.iter().find(|x| x.layer == last)
    }

    /// The class's field `name` (at the `k`th step) as the target release calls it.
    fn final_field(c: &Chain, k: usize, class: &ProfileClass, name: &str) -> String {
        let mut cur = name.to_owned();
        for j in k + 1..c.steps.len() {
            if let MigrationStep::RenameField { layer, from, to } = &c.steps[j].2
                && *from == cur
                && class_at(c, j, layer).is_some_and(|x| x.id == class.id)
            {
                cur = to.clone();
            }
        }
        cur
    }

    fn mapped_class<'a>(m: &'a ProfileMapping, class: &ProfileClass) -> Option<&'a MappingClass> {
        m.classes.iter().find(|x| x.class == class.id)
    }

    fn mapped_name<'a>(mc: &'a MappingClass, field: &str) -> Option<&'a str> {
        mc.fields
            .iter()
            .find(|f| f.profile == field)
            .map(|f| f.name.as_str())
    }

    /// The layer the institution keeps at `path`, for a step's report.
    fn layer_id(doc: &Document, path: &[String]) -> Option<String> {
        match profiles::find(doc.layers().nodes(), path) {
            Place::Layer(id) => Some(id),
            _ => None,
        }
    }

    /// The `k`th step as it runs on the institution's names, or the outcome of a step the mapping makes moot.
    fn translate(
        doc: &Document,
        c: &Chain,
        m: &ProfileMapping,
        k: usize,
    ) -> Result<MigrationStep, Outcome> {
        let step = &c.steps[k].2;
        match step {
            MigrationStep::RetireCode { .. } | MigrationStep::RenameDomain { .. } => {
                Ok(step.clone())
            }
            MigrationStep::RenameLayer { layer, to } => {
                let mut renamed = layer.clone();
                if let Some(last) = renamed.last_mut() {
                    *last = to.trim().to_owned();
                }
                match class_at(c, k, &renamed).and_then(|class| mapped_class(m, class)) {
                    Some(mc) if !mc.layer.is_empty() => {
                        let last = final_path(&c.steps, k, &renamed);
                        Err(Outcome::skipped(
                            layer_id(doc, &mc.layer),
                            format!(
                                "Eşleme “{}” katmanına “{}” adını veriyor; ad değişmez.",
                                words(&last),
                                words(&mc.layer)
                            ),
                        ))
                    }
                    _ => Ok(step.clone()),
                }
            }
            MigrationStep::RenameField { layer, from, to } => {
                let Some((class, mc)) =
                    class_at(c, k, layer).and_then(|class| Some((class, mapped_class(m, class)?)))
                else {
                    return Ok(step.clone());
                };
                let at = if mc.layer.is_empty() {
                    layer.clone()
                } else {
                    mc.layer.clone()
                };
                let last = final_field(c, k, class, to);
                if let Some(name) = mapped_name(mc, &last) {
                    return Err(Outcome::skipped(
                        layer_id(doc, &at),
                        format!("Eşleme “{last}” alanına “{name}” adını veriyor; ad değişmez."),
                    ));
                }
                Ok(MigrationStep::RenameField {
                    layer: at,
                    from: from.clone(),
                    to: to.clone(),
                })
            }
            MigrationStep::ChangeFieldType {
                layer,
                field,
                on_fail,
            } => {
                let Some((class, mc)) =
                    class_at(c, k, layer).and_then(|class| Some((class, mapped_class(m, class)?)))
                else {
                    return Ok(step.clone());
                };
                let at = if mc.layer.is_empty() {
                    layer.clone()
                } else {
                    mc.layer.clone()
                };
                let last = final_field(c, k, class, &field.name);
                let mut next: LayerField = (**field).clone();
                if let Some(codes) = mc.codes.iter().find(|x| x.field == last) {
                    let (followed, _) =
                        follow_domains(std::slice::from_ref(&next), &c.profile.domains);
                    next = followed.into_iter().next().unwrap_or(next);
                    next.domain = None;
                    let named = |code: &str| {
                        codes
                            .codes
                            .iter()
                            .find(|x| x.profile == code)
                            .map(|x| x.name.clone())
                    };
                    if let Some(values) = &mut next.values {
                        for v in values.iter_mut() {
                            if let Some(n) = named(&v.code) {
                                v.code = n;
                            }
                        }
                    }
                    if let Some(d) = &next.default
                        && let Some(n) = named(d)
                    {
                        next.default = Some(n);
                    }
                }
                if let Some(name) = mapped_name(mc, &last) {
                    next.id = Some(last.clone());
                    next.name = name.to_owned();
                }
                Ok(MigrationStep::ChangeFieldType {
                    layer: at,
                    field: Box::new(next),
                    on_fail: *on_fail,
                })
            }
            MigrationStep::MapValues { layer, field, map } => {
                let Some((class, mc)) =
                    class_at(c, k, layer).and_then(|class| Some((class, mapped_class(m, class)?)))
                else {
                    return Ok(step.clone());
                };
                let at = if mc.layer.is_empty() {
                    layer.clone()
                } else {
                    mc.layer.clone()
                };
                let last = final_field(c, k, class, field);
                let codes = mc.codes.iter().find(|x| x.field == last);
                let code = |v: &str| {
                    codes
                        .and_then(|cs| cs.codes.iter().find(|x| x.profile == v))
                        .map_or_else(|| v.to_owned(), |x| x.name.clone())
                };
                let map = map
                    .iter()
                    .map(|x| {
                        let mut x = x.clone();
                        x.from = code(&x.from);
                        x.to = code(&x.to);
                        if let Some(w) = &x.when_field
                            && let Some(n) = mapped_name(mc, &final_field(c, k, class, w))
                        {
                            x.when_field = Some(n.to_owned());
                        }
                        x
                    })
                    .collect();
                Ok(MigrationStep::MapValues {
                    layer: at,
                    field: mapped_name(mc, &last).map_or_else(|| field.clone(), str::to_owned),
                    map,
                })
            }
        }
    }

    fn rename_layer(doc: &mut Document, path: &[String], to: &str) -> Result<Outcome, Stop> {
        let to = to.trim();
        let id = match here(doc, path)? {
            Place::Layer(id) => id,
            Place::Blocked(_) | Place::Missing(..) => {
                let mut renamed: Vec<String> = path.to_vec();
                if let Some(last) = renamed.last_mut() {
                    *last = to.to_owned();
                }
                return Ok(match here(doc, &renamed)? {
                    Place::Layer(id) => Outcome::skipped(
                        Some(id),
                        format!("“{}” katmanı zaten “{to}” adıyla duruyor.", words(path)),
                    ),
                    _ => Outcome::missing(
                        None,
                        format!("“{}” katmanı çizimde yok; adım atlandı.", words(path)),
                    ),
                });
            }
        };
        let current = name_of(doc, &id);
        if current.trim() == to {
            return Ok(Outcome::skipped(
                Some(id),
                format!("“{current}” katmanı zaten bu adda."),
            ));
        }
        let mut renamed: Vec<String> = path.to_vec();
        if let Some(last) = renamed.last_mut() {
            *last = to.to_owned();
        }
        match here(doc, &renamed)? {
            Place::Layer(other) | Place::Blocked(other) if other != id => {
                return Err(refuse(format!(
                    "“{current}” katmanı “{to}” adını alamaz: aynı yerde bu adda bir katman ya da grup var."
                )));
            }
            _ => {}
        }
        doc.rename_layer(&id, to);
        Ok(Outcome {
            layer: Some(id),
            applied: true,
            objects: 0,
            note: format!("“{current}” katmanı “{to}” oldu."),
            warning: None,
            losses: Vec::new(),
        })
    }

    /// The layer a step works on when it can: its id and name; the outcome that leaves the step out, otherwise.
    fn layer_of(
        doc: &Document,
        path: &[String],
    ) -> Result<Result<(String, String), Outcome>, Stop> {
        Ok(match here(doc, path)? {
            Place::Layer(id) => {
                let name = name_of(doc, &id);
                if doc.layers().is_locked(&id) {
                    Err(Outcome::locked(&id, &name))
                } else {
                    Ok((id, name))
                }
            }
            _ => Err(Outcome::missing(
                None,
                format!("“{}” katmanı çizimde yok; adım atlandı.", words(path)),
            )),
        })
    }

    fn rename_field(
        doc: &mut Document,
        path: &[String],
        from: &str,
        to: &str,
        touched: &mut HashSet<Slot>,
    ) -> Result<Outcome, Stop> {
        let (id, name) = match layer_of(doc, path)? {
            Ok(x) => x,
            Err(o) => return Ok(o),
        };
        let fields = doc
            .layers()
            .get(&id)
            .map(|n| n.fields.clone())
            .unwrap_or_default();
        let Some(at) = fields.iter().position(|f| f.name == from) else {
            return Ok(if fields.iter().any(|f| f.name == to) {
                Outcome::skipped(
                    Some(id),
                    format!("“{name}” katmanının “{from}” alanı zaten “{to}” adıyla duruyor."),
                )
            } else {
                Outcome::missing(
                    Some(id),
                    format!("“{name}” katmanında “{from}” alanı yok; adım atlandı."),
                )
            });
        };
        if fields.iter().any(|f| f.name == to) {
            return Err(refuse(format!(
                "“{name}” katmanında “{from}” alanı “{to}” adını alamaz: bu adda bir alan zaten var."
            )));
        }
        let mut next = fields;
        next[at].name = to.to_owned();
        let holders: Vec<Slot> = doc
            .by_layer(&id)
            .filter(|e| e.base().attrs.contains_key(from))
            .map(|e| Slot(e.base().id))
            .collect();
        doc.set_layer_fields(&id, next, &[(from.to_owned(), to.to_owned())])
            .map_err(|r| refuse(r.0))?;
        let objects = holders.len() as u32;
        touched.extend(holders);
        Ok(Outcome {
            layer: Some(id),
            applied: true,
            objects,
            note: format!(
                "“{name}” katmanında “{from}” alanı “{to}” oldu; {objects} nesnenin değeri taşındı."
            ),
            warning: None,
            losses: Vec::new(),
        })
    }

    fn change_type(
        doc: &mut Document,
        profile: &DataProfile,
        path: &[String],
        field: &LayerField,
        on_fail: ConvertFail,
        touched: &mut HashSet<Slot>,
    ) -> Result<Outcome, Stop> {
        let (id, name) = match layer_of(doc, path)? {
            Ok(x) => x,
            Err(o) => return Ok(o),
        };
        let fields = doc
            .layers()
            .get(&id)
            .map(|n| n.fields.clone())
            .unwrap_or_default();
        let Some(at) = fields.iter().position(|f| f.name == field.name) else {
            return Ok(Outcome::missing(
                Some(id),
                format!(
                    "“{name}” katmanında “{}” alanı yok; adım atlandı.",
                    field.name
                ),
            ));
        };
        // A field that links a list the project lacks takes the profile's list of that id, in this step.
        let mut added_domain = None;
        if let Some(d) = &field.domain
            && !doc.settings().domains.iter().any(|x| x.id == *d)
            && let Some(own) = profile.domains.iter().find(|x| x.id == *d)
        {
            let mut all = doc.settings().domains.clone();
            all.push(own.clone());
            doc.set_domains(all, STEP).map_err(|r| refuse(r.0))?;
            added_domain = Some(own.name.clone());
        }
        let mut new = field.clone();
        if new.id.is_none() {
            new.id = fields[at].id.clone();
        }
        let (followed, _) = follow_domains(std::slice::from_ref(&new), &doc.settings().domains);
        let shown = followed.into_iter().next().unwrap_or_else(|| new.clone());
        if fields[at] == shown {
            return Ok(Outcome::skipped(
                Some(id),
                format!(
                    "“{name}” katmanının “{}” alanı zaten bu tanımda.",
                    field.name
                ),
            ));
        }
        // Each value through the new rule (a required field does not turn a blank away: blanks stay blank).
        let loose = LayerField {
            required: false,
            ..shown.clone()
        };
        let mut writes: Vec<(Slot, Entity)> = Vec::new();
        let mut losses: BTreeMap<(String, bool), (Vec<String>, u32)> = BTreeMap::new();
        for (uid, e) in doc.by_layer_with_uids(&id) {
            let Some(v) = e.base().attrs.get(&field.name) else {
                continue;
            };
            if trim_white(v).is_empty() {
                continue;
            }
            match check_value(&loose, v) {
                Ok(c) if c == *v => {}
                Ok(c) => {
                    let mut next = e.clone();
                    next.base_mut().attrs.insert(field.name.clone(), c);
                    writes.push((Slot(e.base().id), next));
                }
                Err(_) => {
                    let clear = on_fail == ConvertFail::Clear;
                    let entry = losses.entry((v.clone(), clear)).or_default();
                    entry.1 += 1;
                    if entry.0.len() < MAX_LOSS_UIDS {
                        entry.0.push(uid.to_string());
                    }
                    if clear {
                        let mut next = e.clone();
                        next.base_mut()
                            .attrs
                            .insert(field.name.clone(), String::new());
                        writes.push((Slot(e.base().id), next));
                    }
                }
            }
        }
        let mut next_fields = fields;
        next_fields[at] = new;
        doc.set_layer_fields(&id, next_fields, &[])
            .map_err(|r| refuse(r.0))?;
        let objects = writes.len() as u32;
        touched.extend(writes.iter().map(|(s, _)| *s));
        if !writes.is_empty() {
            doc.update_many(writes, STEP);
        }
        let unfit: u32 = losses.values().map(|(_, n)| *n).sum();
        let losses = losses
            .into_iter()
            .map(|((value, clear), (uids, count))| Loss {
                layer: id.clone(),
                layer_name: name.clone(),
                field: field.name.clone(),
                kind: if clear {
                    LossKind::Cleared
                } else {
                    LossKind::Kept
                },
                value,
                uids,
                count,
            })
            .collect();
        let mut note = format!(
            "“{name}” katmanının “{}” alanı {} oldu; {objects} nesnenin değeri yazıldı",
            field.name,
            kind_text(&shown)
        );
        if unfit > 0 {
            note.push_str(&format!(", {unfit} nesnenin değeri yeni kurala uymadı"));
        }
        if let Some(d) = added_domain {
            note.push_str(&format!("; projeye “{d}” değer listesi eklendi"));
        }
        note.push('.');
        Ok(Outcome {
            layer: Some(id),
            applied: true,
            objects,
            note,
            warning: None,
            losses,
        })
    }

    fn kind_text(f: &LayerField) -> String {
        kentos_commands::kind_word(f.kind)
    }

    /// A value with each of its codes recoded by `change` (a multiple field's parts one by one); none when none changes.
    fn recode(
        f: Option<&LayerField>,
        value: &str,
        change: &dyn Fn(&str) -> Option<String>,
    ) -> Option<String> {
        if f.is_some_and(LayerField::holds_many) {
            let parts: Vec<&str> = value
                .split(';')
                .map(trim_white)
                .filter(|p| !p.is_empty())
                .collect();
            let mut changed = false;
            let mut out: Vec<String> = Vec::new();
            for p in parts {
                let n = match change(p) {
                    Some(n) => {
                        changed = true;
                        n
                    }
                    None => p.to_owned(),
                };
                if !n.is_empty() && !out.contains(&n) {
                    out.push(n);
                }
            }
            changed.then(|| out.join(MULTIPLE_JOIN))
        } else {
            change(value)
        }
    }

    fn map_values(
        doc: &mut Document,
        path: &[String],
        field: &str,
        map: &[kentos_commands::ValueMap],
        touched: &mut HashSet<Slot>,
    ) -> Result<Outcome, Stop> {
        let (id, name) = match layer_of(doc, path)? {
            Ok(x) => x,
            Err(o) => return Ok(o),
        };
        let held = doc
            .layers()
            .get(&id)
            .and_then(|n| n.fields.iter().find(|f| f.name == field).cloned());
        let Some(held) = held else {
            return Ok(Outcome::missing(
                Some(id),
                format!("“{name}” katmanında “{field}” alanı yok; adım atlandı."),
            ));
        };
        let mut writes: Vec<(Slot, Entity)> = Vec::new();
        for e in doc.by_layer(&id) {
            let attrs = &e.base().attrs;
            let Some(v) = attrs.get(field) else { continue };
            let change = |code: &str| -> Option<String> {
                // A condition is more specific than none: the conditional recodes are tried first.
                let hit = |conditional: bool| {
                    map.iter().find(|m| {
                        m.from == code
                            && m.when_field.is_some() == conditional
                            && match (&m.when_field, &m.when_equals) {
                                (Some(f), Some(eq)) => attrs.get(f).is_some_and(|x| x == eq),
                                _ => true,
                            }
                    })
                };
                hit(true).or_else(|| hit(false)).map(|m| m.to.clone())
            };
            if let Some(n) = recode(Some(&held), v, &change)
                && n != *v
            {
                let mut next = e.clone();
                next.base_mut().attrs.insert(field.to_owned(), n);
                writes.push((Slot(e.base().id), next));
            }
        }
        let objects = writes.len() as u32;
        if writes.is_empty() {
            return Ok(Outcome::skipped(
                Some(id),
                format!("“{name}” katmanının “{field}” alanında değişecek değer yok."),
            ));
        }
        touched.extend(writes.iter().map(|(s, _)| *s));
        doc.update_many(writes, STEP);
        Ok(Outcome {
            layer: Some(id),
            applied: true,
            objects,
            note: format!(
                "“{name}” katmanının “{field}” alanında {objects} nesnenin değeri yeniden kodlandı."
            ),
            warning: None,
            losses: Vec::new(),
        })
    }

    fn retire_code(
        doc: &mut Document,
        domain: &str,
        code: &str,
        replace_with: Option<&str>,
        touched: &mut HashSet<Slot>,
    ) -> Result<Outcome, Stop> {
        let domains = doc.settings().domains.clone();
        let key = fold_name(domain.trim());
        let Some(d) = domains
            .iter()
            .find(|d| d.id == domain)
            .or_else(|| domains.iter().find(|d| fold_name(d.name.trim()) == key))
        else {
            return Ok(Outcome::missing(
                None,
                format!("Projede “{domain}” değer listesi yok; adım atlandı."),
            ));
        };
        let Some(values) = &d.values else {
            return Ok(Outcome::missing(
                None,
                format!("“{}” değer listesinin kodları yok; adım atlandı.", d.name),
            ));
        };
        let Some(old) = values.iter().find(|v| v.code == code) else {
            return Ok(Outcome::missing(
                None,
                format!(
                    "“{}” değer listesinde “{code}” kodu yok; adım atlandı.",
                    d.name
                ),
            ));
        };
        if let Some(r) = replace_with
            && !values.iter().any(|v| v.code == r)
        {
            return Ok(Outcome::missing(
                None,
                format!(
                    "“{}” değer listesinde yerine konacak “{r}” kodu yok; adım atlandı.",
                    d.name
                ),
            ));
        }
        // The values of the fields that link the list.
        let mut writes: Vec<(Slot, Entity)> = Vec::new();
        let mut locked: Vec<String> = Vec::new();
        if let Some(r) = replace_with {
            let linked: Vec<(String, String, LayerField)> = doc
                .layers()
                .leaves()
                .into_iter()
                .flat_map(|n| {
                    n.fields
                        .iter()
                        .filter(|f| f.domain.as_deref() == Some(d.id.as_str()))
                        .map(|f| (n.id.clone(), n.name.clone(), f.clone()))
                        .collect::<Vec<_>>()
                })
                .collect();
            for (layer, layer_name, f) in &linked {
                let change = |c: &str| (c == code).then(|| r.to_owned());
                let mut layer_writes = Vec::new();
                for e in doc.by_layer(layer) {
                    let Some(v) = e.base().attrs.get(&f.name) else {
                        continue;
                    };
                    if let Some(n) = recode(Some(f), v, &change)
                        && n != *v
                    {
                        let mut next = e.clone();
                        next.base_mut().attrs.insert(f.name.clone(), n);
                        layer_writes.push((Slot(e.base().id), next));
                    }
                }
                if layer_writes.is_empty() {
                    continue;
                }
                if doc.layers().is_locked(layer) {
                    locked.push(layer_name.clone());
                } else {
                    writes.extend(layer_writes);
                }
            }
        }
        let name = d.name.clone();
        let retired_already = old.retired;
        let mut next: Vec<FieldDomain> = domains.clone();
        for x in &mut next {
            if x.id == d.id {
                kentos_commands::retire_in(x, code);
            }
        }
        let objects = writes.len() as u32;
        touched.extend(writes.iter().map(|(s, _)| *s));
        if !writes.is_empty() {
            doc.update_many(writes, STEP);
        }
        doc.set_domains(next, STEP).map_err(|r| refuse(r.0))?;
        let applied = objects > 0 || !retired_already;
        let mut note = if retired_already && objects == 0 {
            format!("“{name}” listesinin “{code}” kodu zaten kullanımdan kalkmış.")
        } else if retired_already {
            format!("“{name}” listesinin “{code}” kodu zaten kullanımdan kalkmıştı.")
        } else {
            format!("“{name}” listesinin “{code}” kodu kullanımdan kaldırıldı.")
        };
        if let Some(r) = replace_with
            && objects > 0
        {
            note.push_str(&format!(" {objects} nesnenin değeri “{r}” oldu."));
        }
        let warning = (!locked.is_empty()).then(|| {
            (
                codes::PROFILE_LAYER_SKIPPED,
                format!(
                    "{} katmanı kilitli; değerleri “{}” koduyla kaldı.",
                    locked.join(", "),
                    code
                ),
            )
        });
        Ok(Outcome {
            layer: None,
            applied,
            objects,
            note,
            warning,
            losses: Vec::new(),
        })
    }

    /// Runs the chain's steps on `doc`.
    fn run(doc: &mut Document, c: &Chain) -> Result<(ProfilesMigrated, Vec<CommandWarning>), Stop> {
        let mut steps = Vec::new();
        let mut losses: Vec<MigrationLoss> = Vec::new();
        let mut warnings = Vec::new();
        let mut touched: HashSet<Slot> = HashSet::new();
        let mut unfit = 0u32;
        let mut samples: Vec<String> = Vec::new();
        let group = doc.begin_group(STEP);
        for (k, (migration, index, step)) in c.steps.iter().enumerate() {
            let read = match &c.mapping {
                Some(m) => translate(doc, c, m, k),
                None => Ok(step.clone()),
            };
            let ran = match read {
                Ok(s) => run_step(doc, &c.profile, &s, &mut touched),
                Err(moot) => Ok(moot),
            };
            let out = match ran {
                Ok(o) => o,
                Err(stop) => {
                    doc.cancel_group(group);
                    return Err(stop);
                }
            };
            if let Some((code, message)) = &out.warning {
                warnings.push(warn(
                    code,
                    message.clone(),
                    Some(format!("migrations/{migration}/steps/{index}")),
                ));
            }
            for l in out.losses {
                unfit += l.count;
                if samples.len() < 5 {
                    samples.push(format!("“{}”", l.value));
                }
                let verb = match l.kind {
                    LossKind::Kept => "olduğu gibi bırakıldı",
                    LossKind::Cleared => "boşaltıldı",
                };
                losses.push(MigrationLoss {
                    migration: *migration,
                    step: *index,
                    layer: l.layer.clone(),
                    field: l.field.clone(),
                    kind: l.kind,
                    message: format!(
                        "“{}” katmanının “{}” alanındaki “{}” değeri yeni kurala uymuyor ({} nesne); {verb}.",
                        l.layer_name, l.field, l.value, l.count
                    ),
                    value: l.value,
                    uids: l.uids,
                    count: l.count,
                });
            }
            steps.push(MigratedStep {
                migration: *migration,
                index: *index,
                kind: step.kind().to_owned(),
                layer: out.layer,
                applied: out.applied,
                objects: out.objects,
                note: out.note,
            });
        }
        doc.end_group(group);
        if unfit > 0 {
            warnings.push(warn(
                codes::VALUES_UNFIT,
                format!(
                    "{unfit} nesnenin değeri yeni kurala uymadı ({}); göçün raporunda değer değer yazılı. Formla düzenle ya da Öznitelik tablosuyla düzeltin.",
                    samples.join(", ")
                ),
                Some("losses".into()),
            ));
        }
        let changed = steps.iter().any(|s| s.applied);
        Ok((
            ProfilesMigrated {
                changed,
                from: c.from,
                to: c.to,
                steps,
                losses,
                objects: touched.len() as u32,
                revision: doc.revision().to_string(),
                mapping: c.mapping.as_ref().map(|m| m.name.clone()),
            },
            warnings,
        ))
    }

    pub fn validate(cx: &ExecutionContext<'_>, input: &ProfilesMigrate) -> CommandResult<()> {
        checks::passed(check(cx.doc, input))
    }

    /// The preview: the same run on a reading copy; the drawing stays.
    pub fn plan(
        cx: &ExecutionContext<'_>,
        input: &ProfilesMigrate,
    ) -> CommandResult<ProfilesMigrated> {
        plan_in(cx.doc, input)
    }

    pub fn plan_in(doc: &Document, input: &ProfilesMigrate) -> CommandResult<ProfilesMigrated> {
        let c = match check(doc, input) {
            Ok(c) => c,
            Err(stop) => return stop.into(),
        };
        let mut copy = doc.reading_copy();
        match run(&mut copy, &c) {
            Ok((mut output, warnings)) => {
                output.revision = doc.revision().to_string();
                CommandResult::Completed { output, warnings }
            }
            Err(stop) => stop.into(),
        }
    }

    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: ProfilesMigrate,
    ) -> CommandResult<ProfilesMigrated> {
        crate::call::recorded(
            cx,
            kentos_commands::CAD_PROFILES_MIGRATE,
            kentos_commands::CAD_PROFILES_MIGRATE_VERSION,
            input,
            write_execute,
        )
    }

    fn write_execute(
        cx: &mut ExecutionContext<'_>,
        input: ProfilesMigrate,
    ) -> CommandResult<ProfilesMigrated> {
        let c = match check(cx.doc, &input) {
            Ok(c) => c,
            Err(stop) => return stop.into(),
        };
        checks::completed_with(run(cx.doc, &c))
    }
}
