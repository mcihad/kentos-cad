//! The product command catalog (docs/adr/0013), built over the commands' types: the descriptors are
//! `kentos_contracts::catalog`'s.
//!
//! `cargo test -p kentos-commands` compares the catalog with
//! `catalog/v1/commands.json` and fails on a
//! difference; after a deliberate change, `KENTOS_WRITE_CATALOG=1` rewrites
//! the file (read the diff before committing). The file holds the catalog's
//! shared form (`CommandCatalog::shared`, docs/adr/0731): each definition once,
//! in its top-level `$defs`.

pub use kentos_contracts::catalog::*;

#[cfg(feature = "schema")]
mod annotation;
#[cfg(feature = "schema")]
mod arch;
#[cfg(feature = "schema")]
mod arch_project;
#[cfg(feature = "schema")]
mod data;
#[cfg(feature = "schema")]
mod drawing;
#[cfg(feature = "schema")]
mod files;
#[cfg(feature = "schema")]
mod gis;
#[cfg(feature = "schema")]
mod map;
#[cfg(feature = "schema")]
mod map_zoning;
#[cfg(feature = "schema")]
mod project;
#[cfg(feature = "schema")]
mod protocol;
#[cfg(feature = "schema")]
mod road;
#[cfg(feature = "schema")]
mod road_field;
// Every command's id, version and types, once (types.rs): the descriptors and the tests take them from it.
#[cfg(feature = "schema")]
mod types;

#[cfg(feature = "schema")]
fn schema<T: schemars::JsonSchema>() -> serde_json::Value {
    schemars::schema_for!(T).to_value()
}

/// The catalog, with schemas derived from the contract types.
#[cfg(feature = "schema")]
pub fn catalog() -> CommandCatalog {
    let mut commands = project::descriptors();
    commands.extend(drawing::descriptors());
    commands.extend(arch::descriptors());
    commands.extend(data::descriptors());
    commands.extend(arch_project::descriptors());
    commands.extend(annotation::descriptors());
    commands.extend(road::descriptors());
    commands.extend(map::descriptors());
    commands.extend(road_field::descriptors());
    commands.extend(gis::descriptors());
    // Recipe metadata and its source/member objects travel in the same transaction (ADR0695).
    let mut live_changes = commands[0].clone();
    live_changes.version = crate::PROJECT_CHANGES_DIMENSION_SETS_VERSION;
    live_changes.title = "Proje değişiklikleri ve ilişkili ölçüler".into();
    live_changes.summary.push_str(" v2 dimensionSets tarifini, kaynak ve üye nesneleriyle aynı transaction içinde kabul eder; boş liste tarifleri kaldırır. v1 dimensionSets alanını reddeder. Sunucu desteği /v1/health projectChangesVersions ile öğrenilir.");
    commands.push(live_changes);
    // Wall dimension sets (docs/adr/0695) come after the cloud's second version, where the catalog has them.
    commands.extend([
        annotation::cad_dimension_sets_create(),
        annotation::cad_dimension_sets_edit(),
        annotation::cad_dimension_sets_query(),
    ]);
    commands.extend(protocol::descriptors());
    commands.extend(files::descriptors());
    for d in &mut commands {
        if d.capabilities.is_none() {
            d.capabilities = crate::capabilities::capabilities_of(&d.id);
        }
    }
    CommandCatalog {
        format: CATALOG_FORMAT.into(),
        version: CATALOG_VERSION,
        defs: Default::default(),
        commands,
        codes: crate::codes::CODES
            .iter()
            .map(|c| CatalogCode {
                code: c.code.into(),
                kind: match c.kind {
                    crate::codes::CodeKind::Failed => "failed",
                    crate::codes::CodeKind::Conflict => "conflict",
                    crate::codes::CodeKind::NeedsInput => "needsInput",
                    crate::codes::CodeKind::Warning => "warning",
                    crate::codes::CodeKind::FailedOrWarning => "failedOrWarning",
                    crate::codes::CodeKind::Host => "host",
                }
                .into(),
                retryable: c.retryable,
                meaning: c.meaning.into(),
            })
            .collect(),
        protocol: crate::capabilities::PROTOCOL_CODES
            .iter()
            .map(|c| (*c).to_owned())
            .collect(),
        units: crate::units::UNITS
            .iter()
            .map(|(unit, meaning)| CatalogUnit {
                unit: (*unit).into(),
                meaning: (*meaning).into(),
            })
            .collect(),
        effects: crate::change_effects::CHANGE_EFFECTS
            .iter()
            .map(crate::change_effects::CatalogEffect::from)
            .collect(),
    }
}

#[cfg(all(test, feature = "schema"))]
mod tests {
    /// docs/adr/0256 §3: every number of every command's input, output and
    /// plan says its unit, on itself or on the field holding it; and each
    /// unit is one the catalog explains.
    #[test]
    fn every_number_names_its_unit() {
        use serde_json::Value;
        use std::collections::BTreeSet;

        /// The types that take their unit from the field holding them: a
        /// missing unit is the holder's, as the holder's field is annotated.
        const HELD: [&str; 2] = ["Vec2", "Bounds"];

        #[allow(clippy::too_many_arguments)]
        fn walk(
            s: &Value,
            defs: &serde_json::Map<String, Value>,
            unit: Option<&str>,
            at: &str,
            held: Option<&str>,
            seen: &mut BTreeSet<(String, Option<String>, Option<String>)>,
            missing: &mut BTreeSet<String>,
            wrong: &mut BTreeSet<String>,
        ) {
            let Some(map) = s.as_object() else {
                return;
            };
            if map.contains_key("const") || map.contains_key("enum") {
                return;
            }
            let own = map.get("x-unit").and_then(Value::as_str);
            if let Some(u) = own
                && !crate::units::is_unit(u)
            {
                wrong.insert(format!("{at}: {u}"));
            }
            let unit = own.or(unit);
            let numeric = |t: &Value| matches!(t.as_str(), Some("number" | "integer"));
            let is_number = match map.get("type") {
                Some(Value::Array(ts)) => ts.iter().any(numeric),
                Some(t) => numeric(t),
                None => false,
            };
            if is_number && unit.is_none() {
                missing.insert(held.unwrap_or(at).to_owned());
            }
            if let Some(r) = map.get("$ref").and_then(Value::as_str) {
                let name = r.rsplit('/').next().unwrap_or_default().to_owned();
                let held = if HELD.contains(&name.as_str()) {
                    Some(held.unwrap_or(at))
                } else {
                    None
                };
                if seen.insert((
                    name.clone(),
                    unit.map(str::to_owned),
                    held.map(str::to_owned),
                )) && let Some(def) = defs.get(&name)
                {
                    walk(def, defs, unit, &name, held, seen, missing, wrong);
                }
            }
            if let Some(Value::Object(props)) = map.get("properties") {
                for (k, v) in props {
                    walk(
                        v,
                        defs,
                        unit,
                        &format!("{at}.{k}"),
                        held,
                        seen,
                        missing,
                        wrong,
                    );
                }
            }
            for k in ["items", "additionalProperties"] {
                if let Some(v) = map.get(k) {
                    walk(v, defs, unit, at, held, seen, missing, wrong);
                }
            }
            for k in ["anyOf", "oneOf", "allOf", "prefixItems"] {
                for v in map.get(k).and_then(Value::as_array).into_iter().flatten() {
                    walk(v, defs, unit, at, held, seen, missing, wrong);
                }
            }
        }

        let (mut missing, mut wrong) = (BTreeSet::new(), BTreeSet::new());
        for d in super::catalog().commands {
            for (part, schema) in [
                ("input", Some(&d.input)),
                ("output", Some(&d.output)),
                ("plan", d.plan.as_ref()),
            ] {
                let Some(schema) = schema else {
                    continue;
                };
                let empty = serde_json::Map::new();
                let defs = schema
                    .get("$defs")
                    .and_then(Value::as_object)
                    .unwrap_or(&empty);
                let mut seen = BTreeSet::new();
                walk(
                    schema,
                    defs,
                    None,
                    &format!("{}:{part}", d.id),
                    None,
                    &mut seen,
                    &mut missing,
                    &mut wrong,
                );
            }
        }
        assert!(
            wrong.is_empty(),
            "units the catalog does not explain: {wrong:#?}"
        );
        assert!(
            missing.is_empty(),
            "{} numbers without a unit (x-unit): {missing:#?}",
            missing.len()
        );
    }

    use super::*;
    use crate::ProjectPermission;
    use std::path::PathBuf;

    fn catalog_file() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../catalog/v1/commands.json")
    }

    #[test]
    fn ids_are_unique_lowercase_and_examples_fit_their_input_type() {
        let c = catalog();
        let mut seen = std::collections::BTreeSet::new();
        for d in &c.commands {
            assert!(
                seen.insert((&d.id, d.version)),
                "{} v{} twice",
                d.id,
                d.version
            );
            assert!(
                d.id.split('.').count() >= 2
                    && d.id
                        .split('.')
                        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_lowercase())),
                "{}: alan.nesne.eylem, lowercase ASCII",
                d.id
            );
            assert!(!d.hosts.is_empty(), "{}: listed without a host", d.id);
            assert!(
                d.input.get("$schema").is_some() && d.output.get("$schema").is_some(),
                "{}: schemas",
                d.id
            );
            // A command an app runs plans too; one only the server runs does not.
            let local = d.hosts.iter().any(|h| matches!(h, CommandHost::Desktop));
            assert_eq!(
                d.plan.as_ref().is_some_and(|p| p.get("$schema").is_some()),
                local,
                "{}: a plan schema exactly when an app runs it",
                d.id
            );
            // Permissions are the fixed names of docs/adr/0015.
            for p in &d.permissions {
                assert!(
                    ProjectPermission::ALL.iter().any(|k| k.name() == p),
                    "{}: unknown permission {p}",
                    d.id
                );
            }
            for e in &d.examples {
                // Each command's example must parse as its own input type.
                let parsed = super::types::input_parses(d.id.as_str(), &e.input)
                    .unwrap_or_else(|| panic!("{}: add its row to catalog/types.rs", d.id));
                parsed.unwrap_or_else(|err| panic!("{}: {}: {err}", d.id, e.title));
                // And an example's output its output type.
                if let Some(output) = &e.output {
                    let parsed =
                        super::types::output_parses(d.id.as_str(), output).unwrap_or_else(|| {
                            panic!("{}: add its output type to catalog/types.rs", d.id)
                        });
                    parsed.unwrap_or_else(|err| panic!("{}: {}: output: {err}", d.id, e.title));
                }
            }
        }
    }

    /// The file's form (docs/adr/0731): the schemas' definitions once, in the catalog's `$defs`; each schema read
    /// back whole is the one the catalog builds, so nothing is lost on the way.
    #[test]
    fn the_shared_catalog_gives_back_every_schema() {
        let c = catalog();
        let shared = c.shared().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(shared.version, CATALOG_SHARED_VERSION);
        assert!(!shared.defs.is_empty());
        for (whole, part) in c.commands.iter().zip(&shared.commands) {
            for (a, b) in [
                (Some(&whole.input), Some(&part.input)),
                (Some(&whole.output), Some(&part.output)),
                (whole.plan.as_ref(), part.plan.as_ref()),
            ] {
                let (Some(a), Some(b)) = (a, b) else {
                    assert_eq!(a.is_some(), b.is_some(), "{}", whole.id);
                    continue;
                };
                assert!(
                    b.get("$defs").is_none(),
                    "{}: a schema keeps its $defs",
                    whole.id
                );
                assert_eq!(
                    &shared
                        .standalone(b)
                        .unwrap_or_else(|e| panic!("{}: {e}", whole.id)),
                    a,
                    "{}: the schema read back from the shared catalog",
                    whole.id
                );
            }
        }
        assert_eq!(shared.standalone_all().unwrap_or_else(|e| panic!("{e}")), c);
        // Every definition is some schema's: the file carries no orphan.
        let mut used = std::collections::BTreeSet::new();
        for d in &c.commands {
            for s in [Some(&d.input), Some(&d.output), d.plan.as_ref()]
                .into_iter()
                .flatten()
            {
                for name in s
                    .get("$defs")
                    .and_then(serde_json::Value::as_object)
                    .into_iter()
                    .flatten()
                {
                    used.insert(name.0.clone());
                }
            }
        }
        assert_eq!(used, shared.defs.keys().cloned().collect());
    }

    #[test]
    fn generated_catalog_file_is_current() {
        let shared = catalog().shared().unwrap_or_else(|e| panic!("{e}"));
        let text = format!(
            "{}\n",
            serde_json::to_string_pretty(&shared).expect("the catalog serializes")
        );
        let path = catalog_file();
        if std::env::var("KENTOS_WRITE_CATALOG").as_deref() == Ok("1") {
            std::fs::write(&path, &text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            return;
        }
        let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            on_disk == text,
            "{} is out of date: run `KENTOS_WRITE_CATALOG=1 cargo test -p kentos-commands catalog`, read the diff, commit it",
            path.display()
        );
    }
}
