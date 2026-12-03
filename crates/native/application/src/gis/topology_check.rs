//! `cad.topology.check` (docs/adr/0589): the project's topology rules run over the drawing, read only. The objects are
//! those of the layers the rules name; a bound layer's part (docs/adr/0510) takes the rows of its source round the
//! area (the band, docs/adr/0578) as neighbours, so a finding between a part's object and a row outside it is found; a
//! finding of the rows outside alone is not the part's and is left out. When a part's neighbours cannot all be read
//! the check says it is not complete. Each finding has its lasting key (docs/adr/0524 §1); the check's stamp is the
//! state it saw. An exception bound to its objects' geometry (schema 99) lapses once the geometry changes. A fix of
//! one finding is previewed: the objects it changes, their measures before and after, the bound sources it touches.
//! The desktop's Topoloji tab gathers and checks through [`gather`] and [`run`].
//!
//! A data layer the rules name (docs/adr/9101, 9124) is checked over its whole table: every row read from its source
//! with its whole geometry, whatever part of it the map shows, but the rows the drawing holds (taken or deleted in its
//! edit session), which are checked as the drawing has them. Each row is named by its layer and key; one the drawing
//! does not hold by a lasting id of its source, table and key. A source that cannot be read leaves its layer
//! unchecked, said, never clean.

use std::collections::{BTreeMap, HashMap};

use kentos_commands::{
    CommandResult, CommandWarning, SourceLink, TOPOLOGY_CHECK_LIMIT, TOPOLOGY_CHECK_LIMIT_MAX,
    TopologyCheck, TopologyChecked, TopologyException, TopologyFinding, TopologyFindingState,
    TopologyFixChange, TopologyFixPreview, TopologyFixSource, TopologyGap, TopologySourceStamp,
    TopologyStamp, Vec2, rule_digest,
};
use kentos_domain::{Document, Slot, Uuid};
use kentos_geometry_core::entity::{Shape, entity_area, entity_bounds, entity_length};
use kentos_geometry_core::ops::topology_rules::{
    self as core, Checked, Exception, Finding, Kind, Objects, Rule, fix, incremental,
};
use sha2::{Digest, Sha256};

use crate::ExecutionContext;
use crate::checks::{Stop, error};
use crate::codes;
use crate::geometry::{edit_geometry, shape};

/// The objects a check looks at: the drawing's (with their slots) first, then the rows read round bound parts.
#[derive(Clone, Debug, Default)]
pub struct Gathered {
    pub shapes: Vec<Shape>,
    pub layers: Vec<String>,
    pub uids: Vec<String>,
    /// Each object's slot in the drawing; none for a row outside a part.
    pub slots: Vec<Option<Slot>>,
    /// The rules checked, as the project names them and as the core takes them.
    pub rules: Vec<kentos_commands::TopologyRule>,
    pub core_rules: Vec<Rule>,
    pub tolerance: f64,
    /// The exceptions that hold, and the marks (exceptions and errors) whose objects' geometry or rule changed since
    /// they were marked.
    pub exceptions: Vec<Exception>,
    pub lapsed: Vec<Exception>,
    /// Every review mark of the project (docs/adr/1260 §1), with what it decided, why and whether it still holds.
    pub reviews: Vec<Reviewed>,
    /// Rules whose layer or other layer the project does not have.
    pub missing: usize,
    /// How many of the objects are the drawing's.
    pub drawn: usize,
    /// Each object's data layer row, its layer and key (docs/adr/9124); none for an object of no data layer's table (a
    /// drawing's own, a new row, a bound part's).
    pub rows: Vec<Option<(String, i64)>>,
    /// What each data layer's source gave.
    pub sources_read: Vec<SourceRows>,
    pub incomplete: Vec<TopologyGap>,
    pub stamp: TopologyStamp,
}

/// A data layer's table as a check read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceRows {
    pub layer: String,
    /// The source and table read (docs/adr/9171): a layer bound to another since makes the findings old.
    pub address: String,
    pub table: String,
    /// The source as it was read: a file's size and last write ([`data_fingerprint`]), a database table's counters of
    /// rows added, changed and deleted ([`database_mark`], docs/adr/9182); none for a source that keeps neither.
    pub fingerprint: Option<String>,
    /// Rows the source gave.
    pub read: usize,
    /// Of them, the rows the drawing holds (checked as it has them) and those it deletes.
    pub held: usize,
    /// Rows left out: without geometry, or one the project's system cannot take.
    pub skipped: usize,
    /// Rows checked: those read and kept, and the drawing's rows of the layer.
    pub checked: usize,
}

/// A review mark as the check takes it (docs/adr/1260 §1).
#[derive(Clone, Debug, PartialEq)]
pub struct Reviewed {
    pub mark: Exception,
    /// Confirmed as an error (else an exception).
    pub error: bool,
    pub reason: Option<String>,
    /// Why it no longer holds: its objects' geometry or its rule changed; none while it holds.
    pub lapse: Option<Lapse>,
}

/// Why a mark lapsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lapse {
    Geometry,
    Rule,
}

impl Gathered {
    pub fn objects(&self) -> Objects<'_> {
        Objects {
            shapes: &self.shapes,
            layers: &self.layers,
            uids: &self.uids,
        }
    }

    /// A finding's lasting key (docs/adr/0524 §1).
    pub fn key(&self, f: &Finding) -> String {
        let uids: Vec<&str> = f
            .objects
            .iter()
            .map(|&k| self.uids.get(k).map_or("", String::as_str))
            .collect();
        let rule = self.core_rules.get(f.rule).map_or("", |r| r.id.as_str());
        incremental::finding_key(rule, &uids, f.at, self.tolerance)
    }

    /// Whether the object is a row outside a part.
    pub fn outside(&self, k: usize) -> bool {
        self.slots.get(k).is_some_and(Option::is_none) && !self.in_source(k)
    }

    /// Whether the object is a data layer's row the drawing does not hold: read from its source for the check
    /// (docs/adr/9124); a fix changing it waits until the row is taken into the drawing.
    pub fn in_source(&self, k: usize) -> bool {
        self.slots.get(k).is_some_and(Option::is_none)
            && self.rows.get(k).is_some_and(Option::is_some)
    }

    /// How many objects the rules looked at: the drawing's and the data layers' rows, not the rows round bound parts.
    pub fn checked(&self) -> usize {
        (0..self.shapes.len()).filter(|&k| !self.outside(k)).count()
    }

    /// The digest of the objects' geometry (docs/adr/0589 §3), in the finding's order.
    pub fn digest(&self, objects: &[usize]) -> String {
        digest_of(objects.iter().filter_map(|&k| self.shapes.get(k)))
    }

    /// Whether `f` is the finding a lapsed exception was marked on: its rule, its objects, its place.
    pub fn lapsed(&self, f: &Finding) -> bool {
        let rule = self.core_rules.get(f.rule).map_or("", |r| r.id.as_str());
        self.lapsed.iter().any(|x| self.same(x, rule, f))
    }

    /// Whether the exception `x` names `f`: its rule, its objects in order and, unless it covers them anywhere, its
    /// place.
    pub fn same(&self, x: &Exception, rule: &str, f: &Finding) -> bool {
        x.rule == rule
            && x.objects.len() == f.objects.len()
            && x.objects
                .iter()
                .zip(&f.objects)
                .all(|(u, &k)| self.uids.get(k).is_some_and(|v| v == u))
            && (x.anywhere || kentos_num::hypot(x.at.x - f.at.x, x.at.y - f.at.y) <= self.tolerance)
    }

    /// The review mark that names `f`: one that holds first, else a lapsed one.
    pub fn review(&self, f: &Finding) -> Option<&Reviewed> {
        let rule = self.core_rules.get(f.rule).map_or("", |r| r.id.as_str());
        let naming = |r: &&Reviewed| self.same(&r.mark, rule, f);
        self.reviews
            .iter()
            .filter(naming)
            .find(|r| r.lapse.is_none())
            .or_else(|| self.reviews.iter().find(|r| naming(r)))
    }

    /// Where `f` is in its life cycle (docs/adr/1260 §1): an exception (the core marked it), a confirmed error, a mark
    /// that lapsed, or not reviewed.
    pub fn state(&self, f: &Finding) -> TopologyFindingState {
        if f.exception {
            return TopologyFindingState::Exception;
        }
        match self.review(f) {
            Some(r) if r.lapse.is_none() && r.error => TopologyFindingState::Error,
            Some(r) if r.lapse.is_some() => TopologyFindingState::Lapsed,
            _ => TopologyFindingState::Open,
        }
    }
}

/// The digest of shapes' geometry: the SHA-256 of their canonical JSON one after another, its first 8 bytes in
/// lowercase hexadecimal. The Zs are beside their places, as the contract wrote them before they were in the points
/// (docs/adr/9407 decision 16): a finding's digest a project keeps stays as it was.
pub fn digest_of<'a>(shapes: impl Iterator<Item = &'a Shape>) -> String {
    let mut h = Sha256::new();
    for s in shapes {
        let text = edit_geometry(s.clone())
            .and_then(|g| kentos_commands::zs_beside(|| serde_json::to_value(g)).ok())
            .map(|v| kentos_commands::canonical::canonical_json(&v))
            .unwrap_or_default();
        h.update(text.as_bytes());
        h.update([0u8]);
    }
    h.finalize()[..8]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn sixteen(bytes: &[u8]) -> String {
    let d = Sha256::digest(bytes);
    d[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// The project's rules as the core takes them.
pub fn core_rules(rules: &[kentos_commands::TopologyRule]) -> Vec<Rule> {
    rules
        .iter()
        .filter_map(|r| {
            Some(Rule {
                id: r.id.clone(),
                kind: Kind::of_key(r.kind.key())?,
                layer: r.layer.clone(),
                other: r.other.clone(),
                value: r.value,
            })
        })
        .collect()
}

/// The objects of the layers the rules (`only`: those of these ids; none: all) name, the rows round their bound
/// parts, the exceptions that hold and those that lapsed, and the state seen.
pub fn gather(doc: &Document, only: Option<&[String]>) -> Gathered {
    let settings = doc.settings().topology.clone().unwrap_or_default();
    let rules: Vec<kentos_commands::TopologyRule> = settings
        .rules
        .iter()
        .filter(|r| only.is_none_or(|ids| ids.contains(&r.id)))
        .cloned()
        .collect();
    let leaves: Vec<String> = doc.layers().leaves().iter().map(|n| n.id.clone()).collect();
    let missing = rules
        .iter()
        .filter(|r| {
            !leaves.contains(&r.layer) || r.other.as_ref().is_some_and(|o| !leaves.contains(o))
        })
        .count();
    let mut named: Vec<&str> = Vec::new();
    for r in &rules {
        for l in std::iter::once(r.layer.as_str()).chain(r.other.as_deref()) {
            if !named.contains(&l) {
                named.push(l);
            }
        }
    }
    let mut g = Gathered {
        tolerance: settings.tolerance(),
        core_rules: core_rules(&rules),
        missing,
        ..Gathered::default()
    };
    for (uid, e) in doc.entities_with_uids() {
        let layer = e.base().layer_id.as_str();
        if named.contains(&layer) {
            g.shapes.push(shape(e));
            g.layers.push(layer.to_owned());
            g.uids.push(uid.to_string());
            g.slots.push(Some(Slot(e.base().id)));
            g.rows
                .push(doc.taken_key(layer, uid).map(|k| (layer.to_owned(), k)));
        }
    }
    g.drawn = g.shapes.len();
    // The data layers the rules name: their tables whole, from their sources (docs/adr/9124).
    for layer in &named {
        if let Some(node) = doc.layers().get(layer).filter(|n| n.data.is_some()) {
            source_rows(doc, node, &mut g);
        }
    }
    // The bound layers the rules name, in the rules' order of their layers.
    let mut sources = Vec::new();
    for layer in &named {
        let Some(link) = doc.settings().sources.iter().find(|s| s.layer == *layer) else {
            continue;
        };
        let band = band_of(doc, link, &mut g);
        sources.push(TopologySourceStamp {
            layer: link.layer.clone(),
            revision: link.revision.clone(),
            band,
        });
    }
    // The marks: one bound to its objects' geometry holds while that geometry is the same, one bound to its rule's
    // version while the rule is the same (docs/adr/1260 §1, §3).
    let versions: HashMap<&str, String> = settings
        .rules
        .iter()
        .map(|r| (r.id.as_str(), rule_digest(r)))
        .collect();
    let place: HashMap<&str, usize> = g
        .uids
        .iter()
        .enumerate()
        .map(|(k, u)| (u.as_str(), k))
        .collect();
    let mut exceptions = Vec::new();
    let mut lapsed = Vec::new();
    let mut reviews = Vec::new();
    for x in &settings.exceptions {
        let core = mark_of(x);
        let now: Option<Vec<usize>> = core
            .objects
            .iter()
            .map(|u| place.get(u.as_str()).copied())
            .collect();
        let lapse = match (&x.digest, now) {
            (Some(d), Some(objects)) if *d != g.digest(&objects) => Some(Lapse::Geometry),
            _ => x
                .rule_digest
                .as_ref()
                .filter(|d| versions.get(x.rule.as_str()).is_some_and(|v| v != *d))
                .map(|_| Lapse::Rule),
        };
        if lapse.is_some() {
            lapsed.push(core.clone());
        } else if x.is_exception() {
            exceptions.push(core.clone());
        }
        reviews.push(Reviewed {
            mark: core,
            error: !x.is_exception(),
            reason: x.reason.clone(),
            lapse,
        });
    }
    g.exceptions = exceptions;
    g.lapsed = lapsed;
    g.reviews = reviews;
    g.rules = rules;
    g.stamp = TopologyStamp {
        revision: doc.revision().to_string(),
        rules: rules_digest(doc, only),
        sources,
    };
    g
}

/// A project's mark as the core takes it.
pub fn mark_of(x: &TopologyException) -> Exception {
    Exception {
        rule: x.rule.clone(),
        objects: x.objects.iter().map(|id| id.to_text()).collect(),
        at: kentos_geometry_core::vec2::Vec2::new(x.at.x, x.at.y),
        anywhere: x.anywhere(),
    }
}

/// The digest of the rules a check runs (`only`: those of these ids; none: all), the tolerance, the exceptions and the
/// quality profile:
/// the stamp's `rules`, which another check with the same rules has too.
pub fn rules_digest(doc: &Document, only: Option<&[String]>) -> String {
    let settings = doc.settings().topology.clone().unwrap_or_default();
    let rules: Vec<&kentos_commands::TopologyRule> = settings
        .rules
        .iter()
        .filter(|r| only.is_none_or(|ids| ids.contains(&r.id)))
        .collect();
    let mut v = serde_json::json!({
        "rules": rules,
        "tolerance": settings.tolerance(),
        "exceptions": settings.exceptions,
    });
    if let Some(p) = &settings.profile {
        v["profile"] = serde_json::json!(p);
    }
    sixteen(kentos_commands::canonical::canonical_json(&v).as_bytes())
}

/// A database table's mark asked of its server (docs/adr/9182): its counters of rows added, changed and deleted, which
/// any session's write moves (after the server's own short delay). A round trip: off the interface's thread. None for
/// a file (its mark is [`data_fingerprint`]'s), a view or query, or a server that cannot be asked.
pub fn database_mark(data: &kentos_commands::DataLayer) -> Option<String> {
    if data.driver == "gpkg" {
        return None;
    }
    let source = kentos_data::registry().source(&data.address).ok()?;
    source.change_mark(&data.table).ok().flatten()
}

/// A data layer's file as it stands (docs/adr/9171): its size and last write, with its write-ahead log's when it has
/// one (a GeoPackage written but not yet folded in), so any write to it changes this; none for a source that is not a
/// file (a database), whose mark is [`database_mark`]'s.
pub fn data_fingerprint(data: &kentos_commands::DataLayer) -> Option<String> {
    if data.driver != "gpkg" {
        return None;
    }
    let of = |path: &str| {
        let m = std::fs::metadata(path).ok()?;
        let at = m
            .modified()
            .ok()?
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos();
        Some(format!("{}:{at}", m.len()))
    };
    let file = of(&data.address)?;
    Some(match of(&format!("{}-wal", data.address)) {
        Some(wal) => format!("{file};{wal}"),
        None => file,
    })
}

/// A data layer's table as the check takes it: every row the drawing does not hold, read whole from its source in the
/// project's system, named by a lasting id of its source, table and key; a gap when the source cannot be read.
fn source_rows(doc: &Document, node: &kentos_commands::LayerNode, g: &mut Gathered) {
    let Some(data) = &node.data else {
        return;
    };
    let held = doc.data_hidden(&node.id);
    let drawn = g
        .layers
        .iter()
        .take(g.drawn)
        .filter(|l| **l == node.id)
        .count();
    // The source as it is before it is read: a write after the read makes the findings old (docs/adr/9171); a
    // database's counters asked of its server, the check being off the interface's thread (docs/adr/9182).
    let fingerprint = data_fingerprint(data).or_else(|| database_mark(data));
    match crate::data_write::all_rows(node, doc.settings(), &held, &|| false) {
        Ok(read) => {
            let kept = read.rows.len();
            for (key, e) in read.rows {
                g.shapes.push(shape(&e));
                g.layers.push(node.id.clone());
                g.uids.push(
                    crate::geopackage::data_row_uid(&data.address, &data.table, key).to_string(),
                );
                g.slots.push(None);
                g.rows.push(Some((node.id.clone(), key)));
            }
            if read.skipped > 0 && !read.why.is_empty() {
                g.incomplete.push(TopologyGap {
                    layer: node.id.clone(),
                    reason: format!(
                        "{} satırın geometrisi projenin sistemine çevrilemedi ve denetlenmedi ({}).",
                        read.skipped,
                        read.why.join("; ")
                    ),
                });
            }
            g.sources_read.push(SourceRows {
                layer: node.id.clone(),
                address: data.address.clone(),
                table: data.table.clone(),
                fingerprint,
                read: read.read,
                held: held.len(),
                skipped: read.skipped,
                checked: kept + drawn,
            });
        }
        Err(why) => g.incomplete.push(TopologyGap {
            layer: node.id.clone(),
            reason: format!("kaynağı okunamadı, katman denetlenemedi: {why}."),
        }),
    }
}

/// The rows round `link`'s part taken as neighbours; the digest of what was read; a gap when they could not all be.
fn band_of(doc: &Document, link: &SourceLink, g: &mut Gathered) -> Option<String> {
    let extent = link.extent?;
    let band = crate::sources::band_of(&extent);
    // A part's object reaching out of the band has neighbours no read gave.
    let beyond = g
        .shapes
        .iter()
        .zip(&g.layers)
        .filter(|(s, l)| {
            *l == &link.layer && {
                let b = entity_bounds(s);
                b.min_x < band[0] || b.min_y < band[1] || b.max_x > band[2] || b.max_y > band[3]
            }
        })
        .count();
    if beyond > 0 {
        g.incomplete.push(TopologyGap {
            layer: link.layer.clone(),
            reason: format!(
                "parçanın {beyond} nesnesi okunan bandın dışına uzanıyor; oradaki komşuları okunmadı. Alanı genişletin."
            ),
        });
    }
    match crate::sources::band_rows(doc, link)? {
        Ok(rows) => {
            let mut sorted: Vec<(String, String)> = rows
                .iter()
                .map(|(u, e)| (u.to_string(), digest_of(std::iter::once(&shape(e)))))
                .collect();
            sorted.sort();
            let digest = sixteen(
                sorted
                    .iter()
                    .map(|(u, d)| format!("{u}:{d};"))
                    .collect::<String>()
                    .as_bytes(),
            );
            for (uid, e) in rows {
                g.shapes.push(shape(&e));
                g.layers.push(link.layer.clone());
                g.uids.push(uid.to_string());
                g.slots.push(None);
                g.rows.push(None);
            }
            Some(digest)
        }
        Err(why) => {
            g.incomplete.push(TopologyGap {
                layer: link.layer.clone(),
                reason: format!("alanın dışındaki komşular okunamadı: {why}."),
            });
            None
        }
    }
}

/// The rules over what was gathered; the findings of rows outside the parts alone left out.
pub fn run(g: &Gathered) -> Checked {
    run_watched(g, &core::Unwatched).unwrap_or_default()
}

/// `run` watched (docs/adr/0756): how far it has come said as it goes; none when it was asked to stop.
pub fn run_watched(g: &Gathered, watch: &dyn core::Watch) -> Option<Checked> {
    let mut found = core::check_watched(
        &g.objects(),
        &g.core_rules,
        g.tolerance,
        &g.exceptions,
        watch,
    )?;
    found
        .findings
        .retain(|f| f.objects.is_empty() || f.objects.iter().any(|&k| !g.outside(k)));
    Some(found)
}

/// A command's check watched by its job (docs/adr/0756): the job's stop, its progress in thousandths.
pub(crate) struct JobWatch<'a, 'b>(pub(crate) &'a ExecutionContext<'b>);

impl core::Watch for JobWatch<'_, '_> {
    fn progress(&self, done: f64) {
        self.0.progress((done * 1000.0) as u64, 1000);
    }

    fn stopped(&self) -> bool {
        self.0.stopped()
    }
}

fn count(n: usize) -> u32 {
    n.min(u32::MAX as usize) as u32
}

/// A data layer's row read from its source, in words: ““parseller” katmanının 2 anahtarlı satırını”.
pub fn source_row_words(doc: &Document, g: &Gathered, k: usize) -> String {
    match g.rows.get(k).cloned().flatten() {
        Some((layer, key)) => format!(
            "“{}” katmanının {key} anahtarlı satırını",
            doc.layers()
                .get(&layer)
                .map_or(layer.as_str(), |n| n.name.as_str())
        ),
        None => "bir satırı".to_owned(),
    }
}

/// A finding as the command says it.
pub fn finding_out(g: &Gathered, f: &Finding) -> TopologyFinding {
    let rule = g.core_rules.get(f.rule);
    TopologyFinding {
        key: g.key(f),
        rule: rule.map_or_else(String::new, |r| r.id.clone()),
        kind: rule.map_or_else(String::new, |r| r.kind.key().to_owned()),
        problem: f.problem.to_owned(),
        uids: f
            .objects
            .iter()
            .filter_map(|&k| g.uids.get(k).cloned())
            .collect(),
        outside: f
            .objects
            .iter()
            .filter(|&&k| g.outside(k))
            .filter_map(|&k| g.uids.get(k).cloned())
            .collect(),
        at: Vec2 {
            x: f.at.x,
            y: f.at.y,
        },
        measure: f.measure,
        measure_kind: f.measure_kind.map(|m| m.key().to_owned()),
        fixes: f.fixes.iter().map(|s| (*s).to_owned()).collect(),
        exception: f.exception,
        lapsed: g.state(f) == TopologyFindingState::Lapsed,
        state: g.state(f),
        reason: g.review(f).and_then(|r| r.reason.clone()),
    }
}

/// What a fix of `f` would do; why it cannot.
pub fn preview(
    doc: &Document,
    g: &Gathered,
    f: &Finding,
    key: &str,
) -> Result<TopologyFixPreview, String> {
    let Some(fix_key) = f.fixes.iter().copied().find(|k| *k == key) else {
        return Err(format!(
            "Bu bulgu “{key}” düzeltmesini sunmuyor; sunduğu düzeltmeler: {}.",
            if f.fixes.is_empty() {
                "yok".to_owned()
            } else {
                f.fixes.join(", ")
            }
        ));
    };
    let changes = fix(&g.objects(), &g.core_rules, f, fix_key)?;
    if changes.iter().any(|c| g.outside(c.object)) {
        return Err(
            "Bu düzeltme alanın dışındaki bir satırı değiştirir; alanı genişletip satırı çalışma kopyasına alın."
                .to_owned(),
        );
    }
    if let Some(words) = changes
        .iter()
        .find(|c| g.in_source(c.object))
        .map(|c| source_row_words(doc, g, c.object))
    {
        return Err(format!(
            "Bu düzeltme {words} değiştirir; satır çizimde değil. Katmanı düzenlemeye açıp satırı alın (Düzenlemeyi başlat, \
             sonra satırı seçin), sonra düzeltin."
        ));
    }
    let mut out = Vec::with_capacity(changes.len());
    let mut by_layer: BTreeMap<String, u32> = BTreeMap::new();
    for c in &changes {
        let (Some(uid), Some(layer), Some(before)) = (
            g.uids.get(c.object),
            g.layers.get(c.object),
            g.shapes.get(c.object),
        ) else {
            continue;
        };
        *by_layer.entry(layer.clone()).or_default() += 1;
        let area = entity_area(before);
        let (area_after, length_after) = match &c.shape {
            Some(s) => (entity_area(s), entity_length(s)),
            None => (None, None),
        };
        out.push(TopologyFixChange {
            uid: uid.clone(),
            layer: layer.clone(),
            removed: c.shape.is_none(),
            area_before: area,
            area_after: area.and(area_after),
            length_before: if area.is_none() {
                entity_length(before)
            } else {
                None
            },
            length_after: if area.is_none() { length_after } else { None },
        });
    }
    let sources = by_layer
        .into_iter()
        .filter_map(|(layer, rows)| {
            let link = doc.settings().sources.iter().find(|s| s.layer == layer)?;
            Some(TopologyFixSource {
                layer,
                table: link.table.clone(),
                rows,
            })
        })
        .collect();
    Ok(TopologyFixPreview {
        key: String::new(),
        fix: fix_key.to_owned(),
        changes: out,
        sources,
    })
}

/// The objects `uids` asks the findings of (docs/adr/3800), each in the drawing; none when it asks every finding.
fn objects_asked(doc: &Document, uids: Option<&[String]>) -> Result<Option<Vec<Uuid>>, Stop> {
    let Some(uids) = uids else { return Ok(None) };
    if uids.is_empty() {
        return Err(Stop::failed(error(
            codes::INVALID_INPUT,
            "Nesne listesi (uids) boş: bulguları istenen nesnelerin kalıcı kimliklerini verin ya da uids'i hiç vermeyin.".into(),
            Some("uids".into()),
        )));
    }
    let mut of = Vec::with_capacity(uids.len());
    for (i, id) in uids.iter().enumerate() {
        if !crate::checks::is_uid_text(id) {
            return Err(Stop::failed(error(
                codes::INVALID_UID,
                format!("“{id}” geçerli bir nesne kimliği değil."),
                Some(format!("uids[{i}]")),
            )));
        }
        match Uuid::parse_str(id)
            .ok()
            .filter(|u| doc.slot_of(*u).is_some())
        {
            Some(u) => of.push(u),
            None => {
                return Err(Stop::failed(error(
                    codes::ENTITY_NOT_FOUND,
                    format!("“{id}” kimlikli nesne çizimde yok."),
                    Some(format!("uids[{i}]")),
                )));
            }
        }
    }
    Ok(Some(of))
}

/// What the command answers; why not.
fn check_in(
    doc: &Document,
    input: &TopologyCheck,
    watch: &dyn core::Watch,
) -> Result<(TopologyChecked, Vec<CommandWarning>), Stop> {
    let limit = input.limit.unwrap_or(TOPOLOGY_CHECK_LIMIT);
    if limit == 0 || limit > TOPOLOGY_CHECK_LIMIT_MAX {
        return Err(Stop::failed(error(
            codes::INVALID_LIMIT,
            format!("Liste sınırı 1 ile {TOPOLOGY_CHECK_LIMIT_MAX} arasında bir tam sayı olmalı."),
            Some("limit".into()),
        )));
    }
    let known: Vec<&str> = doc
        .settings()
        .topology
        .as_ref()
        .map(|t| t.rules.iter().map(|r| r.id.as_str()).collect())
        .unwrap_or_default();
    if let Some(ids) = &input.rules {
        for (i, id) in ids.iter().enumerate() {
            if !known.contains(&id.as_str()) {
                return Err(Stop::failed(error(
                    codes::TOPOLOGY_RULE_NOT_FOUND,
                    format!("Projede “{id}” kimlikli topoloji kuralı yok."),
                    Some(format!("rules[{i}]")),
                )));
            }
        }
    }
    let of = objects_asked(doc, input.uids.as_deref())?;
    let g = gather(doc, input.rules.as_deref());
    let found = run_watched(&g, watch).ok_or(Stop::Cancelled)?;
    let preview = match &input.preview {
        None => None,
        Some(ask) => {
            let Some(f) = found.findings.iter().find(|f| g.key(f) == ask.key) else {
                return Err(Stop::failed(error(
                    codes::FINDING_NOT_FOUND,
                    format!(
                        "Çizimin bugünkü denetiminde “{}” anahtarlı bulgu yok; önce cad.topology.check ile denetleyin.",
                        ask.key
                    ),
                    Some("preview.key".into()),
                )));
            };
            let mut p = preview(doc, &g, f, &ask.fix).map_err(|why| {
                Stop::failed(error(
                    codes::FIX_UNAVAILABLE,
                    why,
                    Some("preview.fix".into()),
                ))
            })?;
            p.key = ask.key.clone();
            Some(p)
        }
    };
    // The findings asked for (docs/adr/3800): every one, or those naming one of `uids`' objects.
    let kept: Vec<(&Finding, TopologyFinding)> = found
        .findings
        .iter()
        .map(|f| (f, finding_out(&g, f)))
        .filter(|(_, out)| {
            of.as_ref().is_none_or(|of| {
                out.uids
                    .iter()
                    .any(|u| Uuid::parse_str(u).is_ok_and(|u| of.contains(&u)))
            })
        })
        .collect();
    let exceptions = kept.iter().filter(|(_, f)| f.exception).count();
    let lapsed = kept.iter().filter(|(_, f)| f.lapsed).count();
    let errors = kept
        .iter()
        .filter(|(_, f)| f.state == TopologyFindingState::Error)
        .count();
    // Of the lapsed, those whose objects' geometry is the same: their rule changed.
    let by_rule = kept
        .iter()
        .filter(|(f, _)| {
            g.state(f) == TopologyFindingState::Lapsed
                && g.review(f).is_some_and(|r| r.lapse == Some(Lapse::Rule))
        })
        .count();
    let findings: Vec<TopologyFinding> = kept.into_iter().map(|(_, f)| f).collect();
    let total = findings.len();
    // The rows round bound parts; the data layers' rows read from their sources are objects the rules looked at.
    let neighbours = (0..g.shapes.len()).filter(|&k| g.outside(k)).count();
    let mut warnings: Vec<CommandWarning> = g
        .incomplete
        .iter()
        .map(|gap| CommandWarning {
            code: codes::TOPOLOGY_INCOMPLETE.into(),
            message: format!(
                "“{}” katmanının denetimi eksik: {} Katman temiz sayılmaz.",
                doc.layers()
                    .get(&gap.layer)
                    .map_or(gap.layer.as_str(), |n| n.name.as_str()),
                gap.reason
            ),
            path: None,
        })
        .collect();
    if lapsed > by_rule {
        warnings.push(CommandWarning {
            code: codes::EXCEPTION_LAPSED.into(),
            message: format!(
                "{} istisnanın nesnelerinin geometrisi istisna yapıldıktan sonra değişti; bulguları yeniden açık. Gözden geçirip yeniden istisna yapın ya da düzeltin.",
                lapsed - by_rule
            ),
            path: None,
        });
    }
    if by_rule > 0 {
        warnings.push(CommandWarning {
            code: codes::EXCEPTION_LAPSED.into(),
            message: format!(
                "{by_rule} işaretin kuralı işaretlendikten sonra değişti; bulguları yeniden değerlendirilmeli."
            ),
            path: None,
        });
    }
    Ok((
        TopologyChecked {
            findings: findings.into_iter().take(limit as usize).collect(),
            total: count(total),
            open: count(total - exceptions),
            exceptions: count(exceptions),
            lapsed: count(lapsed),
            errors: count(errors),
            rules: count(g.rules.len()),
            missing: count(g.missing),
            objects: count(g.checked()),
            neighbours: count(neighbours),
            complete: g.incomplete.is_empty(),
            incomplete: g.incomplete.clone(),
            stamp: g.stamp.clone(),
            preview,
        },
        warnings,
    ))
}

/// Read-only, for a host that reads the drawing outside a command (İşlem araç kutusu's Topolojiyi kurallarla denetle,
/// docs/adr/1980): the command's answer and warnings, stopping when `stopped` says so; a refusal in its words.
pub fn check_on(
    doc: &Document,
    input: &TopologyCheck,
    stopped: &dyn Fn() -> bool,
) -> Result<(TopologyChecked, Vec<CommandWarning>), String> {
    struct Stops<'a>(&'a dyn Fn() -> bool);
    impl core::Watch for Stops<'_> {
        fn progress(&self, _: f64) {}
        fn stopped(&self) -> bool {
            (self.0)()
        }
    }
    check_in(doc, input, &Stops(stopped)).map_err(crate::checks::words)
}

pub fn validate(cx: &ExecutionContext<'_>, input: &TopologyCheck) -> CommandResult<()> {
    crate::checks::passed(check_in(cx.doc, input, &JobWatch(cx)))
}

pub fn plan(cx: &ExecutionContext<'_>, input: &TopologyCheck) -> CommandResult<TopologyChecked> {
    crate::checks::completed_with(check_in(cx.doc, input, &JobWatch(cx)))
}

/// Read-only: the same answer as the plan.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: TopologyCheck,
) -> CommandResult<TopologyChecked> {
    plan(cx, &input)
}

/// The exception a finding is marked with: its rule, its objects, its place, its objects' geometry and its rule's
/// version (docs/adr/1260 §3); no decision, reason or scope (the caller adds them).
pub fn exception_of(g: &Gathered, f: &Finding) -> Option<TopologyException> {
    let rule = g.core_rules.get(f.rule)?.id.clone();
    let objects = f
        .objects
        .iter()
        .map(|&k| {
            g.uids
                .get(k)
                .and_then(|u| kentos_commands::EntityId::parse(u))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(TopologyException {
        rule,
        objects,
        at: Vec2 {
            x: f.at.x,
            y: f.at.y,
        },
        digest: Some(g.digest(&f.objects)),
        decision: None,
        reason: None,
        rule_digest: g.rules.get(f.rule).map(rule_digest),
        scope: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Progress;

    fn drawing() -> Document {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../fixtures/commands/v1/cad.topology.check.json"
        );
        let fixture: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).expect("case file"))
                .expect("case json");
        let snapshot: kentos_commands::DocumentSnapshotV2 =
            serde_json::from_value(fixture["setup"].clone()).expect("setup");
        Document::from_snapshot_v2(snapshot).expect("setup")
    }

    /// docs/adr/0756 §2: a check running as a job stops when its job is asked to, and answers `cancelled`, not a part of
    /// its findings; unasked it answers in full, its progress said to the end.
    #[test]
    fn a_job_asked_to_stop_answers_cancelled() {
        let mut doc = drawing();
        let progress = Progress::default();
        progress.stop();
        let cx = ExecutionContext {
            doc: &mut doc,
            store: None,
            call: None,
            job: Some(&progress),
            library: None,
        };
        assert!(
            matches!(
                plan(&cx, &TopologyCheck::default()),
                CommandResult::Cancelled
            ),
            "a stopped job's check answers cancelled"
        );

        let progress = Progress::default();
        let cx = ExecutionContext {
            doc: &mut doc,
            store: None,
            call: None,
            job: Some(&progress),
            library: None,
        };
        match plan(&cx, &TopologyCheck::default()) {
            CommandResult::Completed { output, .. } => assert_eq!(output.total, 3),
            other => panic!("the check answered {other:?}"),
        }
        assert_eq!(progress.fraction(), Some(1.0));
    }
}
