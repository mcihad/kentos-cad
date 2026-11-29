//! Vektör oturtma (the web's `ui/calc/FitDialog.ts`, docs/adr/0156 §7): a
//! drawing or a layer fitted to another system by control points. Each row
//! is a pair: where the point is in the drawing (source) and where it is to
//! go (target), typed, pasted from a spreadsheet or shown on the drawing;
//! Kullan leaves a pair out of the solution (its residual is still worked
//! out). The solution is the geometry core's (`ops::fit`): Helmert, affine
//! or projective by least squares, every pair's residual and m0, worked out
//! again at every change. Adla eşle fills the table with the points of the
//! same name on two layers. Uygula writes the transform through
//! `cad.entities.transform` (one undo step, Oturt) to the selected objects,
//! a layer or the whole drawing, or their copies. Parametrelerle
//! ([`params`]) gives the transform by its numbers instead. Kauçuk levha
//! ([`rubber`], docs/adr/0158) takes the used pairs as links the sheet
//! meets exactly; the table shows Helmert's residuals, the local
//! corrections, and Sabit makes a row a fixed point. What is typed stays
//! while the app runs.
//!
//! The window's parts: the form and its solution here, the words it says
//! ([`words`]: the summary, the parameters, the report), its view
//! ([`view`]) and what it does to the app ([`apply`]: Adla eşle, Uygula,
//! the picks).

mod apply;
mod params;
mod rubber;
#[cfg(test)]
mod tests;
mod view;
mod words;

pub use params::{Method, Param};

use std::collections::HashMap;

use kentos_commands::{Entity, Transform};
use kentos_domain::{Document as Model, Slot};
use kentos_geometry_core::ops::fit::{self as solver, FitError, FitKind, FitPair};
use kentos_interaction::{Format, Vec2, fixed, trim_white};
use kentos_processing::text::js_number;

use super::grid::{Col, Mark, Table};
use super::read::read_number;
use super::traverse::mm_text;
use super::{Event as Calc, event};
use crate::app::Message;
use words::kind_name;

pub const TITLE: &str = "Vektör oturtma";

/// The table's columns (the web's keys use, name, sy, sx, ty, tx, vy, vx, v).
pub const USE: usize = 0;
pub const NAME: usize = 1;
pub const SOURCE_Y: usize = 2;
pub const SOURCE_X: usize = 3;
pub const TARGET_Y: usize = 4;
pub const TARGET_X: usize = 5;
/// The residuals, worked out (millimetres, one decimal).
pub const RES_Y: usize = 6;
pub const RES_X: usize = 7;
pub const RES: usize = 8;

const COLUMNS: [Col; 9] = [
    col("Kullan", None, false),
    col("Ad", None, false),
    col("Kaynak Y", None, true),
    col("Kaynak X", None, true),
    col("Hedef Y", None, true),
    col("Hedef X", None, true),
    col("vY", Some("mm"), true),
    col("vX", Some("mm"), true),
    col("v", Some("mm"), true),
];

const fn col(label: &'static str, unit: Option<&'static str>, numeric: bool) -> Col {
    Col {
        label,
        unit,
        numeric,
    }
}

/// The objects Uygula takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Selection,
    Layer,
    All,
}

/// Which end of a pair a pick is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Source,
    Target,
}

/// The window's transforms: the core's three least-squares ones and
/// Kauçuk levha (docs/adr/0158).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Helmert,
    Affine,
    Projective,
    Rubber,
}

impl Kind {
    /// The least-squares transform the table is solved by: Kauçuk levha's
    /// residuals are Helmert's, the local corrections.
    pub fn solved_by(self) -> FitKind {
        match self {
            Kind::Helmert | Kind::Rubber => FitKind::Helmert,
            Kind::Affine => FitKind::Affine,
            Kind::Projective => FitKind::Projective,
        }
    }
}

/// What the window asks for.
#[derive(Clone, Debug)]
pub enum Event {
    /// Kontrol noktaları or Parametrelerle, and Parametrelerle's numbers.
    Method(Method),
    Param(Param, String),
    Kind(Kind),
    /// Adla eşle's layers (empty: none) and its button.
    Source(String),
    Target(String),
    Match,
    /// The objects Uygula takes, the layer when a layer's, and whether copies.
    Scope(Scope),
    Layer(String),
    Copy(bool),
    Apply,
    /// A row's source or target shown on the drawing.
    Pick(usize, Side),
    /// Sabit (Kauçuk levha): a row's target is its source.
    Fix(usize),
}

fn fit_event(e: Event) -> Message {
    event(Calc::Fit(e))
}

/// What is typed, kept while the app runs; four empty rows at first.
#[derive(Clone, Debug)]
pub struct Form {
    pub method: Method,
    /// Parametrelerle's base point and numbers.
    pub params: params::Typed,
    pub kind: Kind,
    pub rows: Vec<[String; 9]>,
    /// Adla eşle's layers: the source points' and the target points'.
    pub source: Option<String>,
    pub target: Option<String>,
    pub scope: Scope,
    pub layer: Option<String>,
    pub copy: bool,
    /// Why Uygula wrote nothing (the web's status), until the window opens again.
    pub status: Option<String>,
    /// The row and end a pick is for, while the window is closed.
    pub(super) picking: Option<(usize, Side)>,
    /// The layers holding named points, in the tree's order: id, path, how
    /// many (read when the window opens; the drawing cannot change under it).
    named: Vec<(String, String, usize)>,
    /// The solution now, the rows its pairs came from, the pairs used.
    solution: Option<Result<solver::Fit, FitError>>,
    pair_rows: Vec<usize>,
    used: usize,
    /// Kauçuk levha now: the used pairs as links and whether they give a sheet.
    links: Option<rubber::Links>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            method: Method::Points,
            params: params::Typed::default(),
            kind: Kind::Helmert,
            rows: vec![Default::default(); 4],
            source: None,
            target: None,
            scope: Scope::Selection,
            layer: None,
            copy: false,
            status: None,
            picking: None,
            named: Vec::new(),
            solution: None,
            pair_rows: Vec::new(),
            used: 0,
            links: None,
        }
    }
}

impl Table for Form {
    fn columns(&self) -> usize {
        COLUMNS.len()
    }

    fn rows(&self) -> usize {
        self.rows.len()
    }

    fn get(&self, row: usize, col: usize) -> &str {
        self.rows.get(row).map_or("", |r| r[col].as_str())
    }

    fn set(&mut self, row: usize, col: usize, text: String) {
        if let Some(r) = self.rows.get_mut(row) {
            r[col] = text;
        }
    }

    fn readonly(&self, _row: usize, col: usize) -> bool {
        col >= RES_Y
    }

    fn check(&self, col: usize) -> bool {
        col == USE
    }

    fn mark(&self, row: usize) -> Option<Mark> {
        if self.rows.get(row).is_some_and(|r| r[USE] == "0") {
            return Some(Mark::Off);
        }
        self.fit()?.m0?;
        let worst = self.worst()?;
        (self.pair_rows.get(worst) == Some(&row)).then_some(Mark::Worst)
    }

    fn insert_after(&mut self, row: usize) {
        let at = (row + 1).min(self.rows.len());
        self.rows.insert(at, Default::default());
    }

    fn can_remove(&self, _row: usize) -> bool {
        self.rows.len() > 1
    }

    fn remove(&mut self, row: usize) {
        if self.rows.len() > 1 && row < self.rows.len() {
            self.rows.remove(row);
        }
    }
}

/// A row's pair, when its four coordinates are numbers.
fn pair_of(row: &[String; 9]) -> Option<FitPair> {
    let n = |c: usize| read_number(&row[c]).filter(|v| !v.is_nan());
    Some(FitPair {
        source: Vec2::new(n(SOURCE_Y)?, n(SOURCE_X)?),
        target: Vec2::new(n(TARGET_Y)?, n(TARGET_X)?),
        used: row[USE] != "0",
    })
}

impl Form {
    /// The solution, when there is one.
    pub fn fit(&self) -> Option<&solver::Fit> {
        self.solution.as_ref()?.as_ref().ok()
    }

    /// What the drawing offers, read when the window opens (the web's
    /// `renderControls`): the layers holding named points, the chosen ones
    /// kept while they still hold some; the layer Uygula takes; Seçili with
    /// nothing selected becomes the source points' layer, in a CBS project
    /// (`cbs`) the active layer that has objects (docs/adr/9330), else Tümü.
    pub fn sync(&mut self, model: &Model, selected: usize, cbs: bool) {
        self.named = named_layers(model);
        let held = |id: &Option<String>, named: &[(String, String, usize)]| {
            id.as_ref()
                .is_some_and(|id| named.iter().any(|(l, ..)| l == id))
        };
        if !held(&self.source, &self.named) {
            self.source = self.named.first().map(|n| n.0.clone());
        }
        if !held(&self.target, &self.named) {
            self.target = self
                .named
                .get(1)
                .or(self.named.first())
                .map(|n| n.0.clone());
        }
        let layers = model.layers();
        if self
            .layer
            .as_deref()
            .is_none_or(|id| layers.get(id).is_none())
        {
            self.layer = Some(layers.active().to_owned());
        }
        // Nothing selected (GIS-038): the source points' layer, the objects measured with them. A CBS project never
        // starts on every object (docs/adr/9330): one measured layer fitted took the analyses' outputs and the other
        // layers along; it starts on the active layer that has objects, else the first that has some and is not
        // locked. Tümü only without one, and only when chosen.
        if self.scope == Scope::Selection && selected == 0 {
            match (&self.method, &self.source) {
                (Method::Points, Some(source)) => {
                    self.scope = Scope::Layer;
                    self.layer = Some(source.clone());
                }
                _ if cbs => match movable_layer(model) {
                    Some(layer) => {
                        self.scope = Scope::Layer;
                        self.layer = Some(layer);
                    }
                    None => self.scope = Scope::All,
                },
                _ => self.scope = Scope::All,
            }
        }
        self.status = None;
        self.solve();
    }

    /// The table's pairs solved again, the residuals into their cells (the web's `solve`).
    pub fn solve(&mut self) {
        let mut pairs = Vec::new();
        self.pair_rows.clear();
        for (r, row) in self.rows.iter_mut().enumerate() {
            for c in [RES_Y, RES_X, RES] {
                row[c].clear();
            }
            if let Some(pair) = pair_of(row) {
                pairs.push(pair);
                self.pair_rows.push(r);
            }
        }
        self.used = pairs.iter().filter(|p| p.used).count();
        self.solution = (!pairs.is_empty()).then(|| solver::fit(&pairs, self.kind.solved_by()));
        if let Some(Ok(fit)) = &self.solution {
            for (&r, [vx, vy, v]) in self.pair_rows.iter().zip(&fit.residuals) {
                let row = &mut self.rows[r];
                row[RES_Y] = fixed(vx * 1000.0, 1);
                row[RES_X] = fixed(vy * 1000.0, 1);
                row[RES] = fixed(v * 1000.0, 1);
            }
        }
        self.links = (self.kind == Kind::Rubber).then(|| rubber::Links::of(&pairs));
    }

    /// Kauçuk levha's local corrections: Helmert's largest residual among
    /// the used pairs and its row's name, and their mean.
    fn corrections(&self) -> Option<rubber::Corrections> {
        let fit = self.fit()?;
        let worst = self.worst()?;
        let (mut sum, mut n) = (0.0, 0.0);
        for (i, &r) in self.pair_rows.iter().enumerate() {
            if self.rows.get(r).is_some_and(|row| row[USE] != "0") {
                sum += fit.residuals[i][2];
                n += 1.0;
            }
        }
        let r = self.pair_rows[worst];
        let name = trim_white(&self.rows[r][NAME]);
        Some(rubber::Corrections {
            worst: fit.residuals[worst][2],
            who: if name.is_empty() {
                format!("{}. satır", r + 1)
            } else {
                name.to_owned()
            },
            mean: sum / n,
        })
    }

    /// Sabit (the web's `fix`): the row's target is its source, a fixed
    /// point; a row without its source keeps its target and says why.
    pub fn fix(&mut self, row: usize) -> Result<(), String> {
        let Some(r) = self.rows.get_mut(row) else {
            return Ok(());
        };
        if read_number(&r[SOURCE_Y]).is_none() || read_number(&r[SOURCE_X]).is_none() {
            return Err(format!(
                "{}. satırın kaynağı eksik; önce kaynağını yazın ya da çizimden seçin.",
                row + 1
            ));
        }
        r[TARGET_Y] = r[SOURCE_Y].clone();
        r[TARGET_X] = r[SOURCE_X].clone();
        self.solve();
        Ok(())
    }

    /// The used pair with the largest residual (its index among the pairs).
    fn worst(&self) -> Option<usize> {
        let fit = self.fit()?;
        let mut best: Option<usize> = None;
        for (i, &r) in self.pair_rows.iter().enumerate() {
            if self.rows.get(r).is_none_or(|row| row[USE] == "0") {
                continue;
            }
            if best.is_none_or(|b| fit.residuals[i][2] > fit.residuals[b][2]) {
                best = Some(i);
            }
        }
        best
    }

    /// The locked layers among the ones Uygula moves (docs/adr/9330): a locked layer's object refuses the whole move
    /// (docs/adr/0047), so Uygula waits until it is unlocked or left out.
    pub(super) fn locked_in_reach(&self, model: &Model, selection: &[Slot]) -> Vec<String> {
        let layers = model.layers();
        self.reach(model, selection)
            .0
            .into_iter()
            .map(|(id, _)| id)
            .filter(|id| layers.is_locked(id))
            .collect()
    }

    /// The target points' layer Tümü leaves where it is (GIS-038): with control points, the layer they are fitted to,
    /// when it is not the source's.
    pub(super) fn held_layer(&self) -> Option<&str> {
        (self.method == Method::Points)
            .then_some(self.target.as_deref())
            .flatten()
            .filter(|t| self.source.as_deref() != Some(*t))
    }

    /// How many objects Tümü takes: the drawing's, less the target layer's.
    pub(super) fn all_count(&self, model: &Model) -> usize {
        model.len() - self.held_layer().map_or(0, |l| model.count(l))
    }

    /// Whether Uygula has objects to take (without listing them: Tümü of a large drawing).
    fn has_targets(&self, model: &Model, selected: usize) -> bool {
        match self.scope {
            Scope::Selection => selected > 0,
            Scope::Layer => self.layer.as_deref().is_some_and(|l| model.count(l) > 0),
            Scope::All => self.all_count(model) > 0,
        }
    }

    /// The layers Uygula moves objects of, with how many, in the tree's order; and whether the target points' layer
    /// is among them (a layer or a selection asked so on purpose).
    pub(super) fn reach(&self, model: &Model, selection: &[Slot]) -> (Vec<(String, usize)>, bool) {
        let layers = model.layers();
        let counts: Vec<(String, usize)> = match (self.scope, self.layer.as_deref()) {
            (Scope::Layer, Some(l)) => vec![(l.to_owned(), model.count(l))],
            (Scope::Layer, None) => Vec::new(),
            (Scope::All, _) => layers
                .leaves()
                .into_iter()
                .map(|n| (n.id.clone(), model.count(&n.id)))
                .filter(|(id, n)| *n > 0 && Some(id.as_str()) != self.held_layer())
                .collect(),
            (Scope::Selection, _) => {
                let mut by: Vec<(String, usize)> = Vec::new();
                for e in selection.iter().filter_map(|s| model.get(*s)) {
                    let id = &e.base().layer_id;
                    match by.iter_mut().find(|(l, _)| l == id) {
                        Some((_, n)) => *n += 1,
                        None => by.push((id.clone(), 1)),
                    }
                }
                by
            }
        };
        let target = (self.method == Method::Points)
            .then_some(self.target.as_deref())
            .flatten()
            .is_some_and(|t| counts.iter().any(|(l, n)| l == t && *n > 0));
        (counts, target)
    }

    /// The objects Uygula takes by their persistent ids (the web's `targets`):
    /// the selection's, a layer's or every object, in document order.
    fn targets(&self, model: &Model, selection: &[Slot]) -> Vec<String> {
        let uid = |slot: Slot| model.uid(slot).map(|u| u.to_string());
        match (self.scope, self.layer.as_deref()) {
            (Scope::Selection, _) => selection.iter().filter_map(|&s| uid(s)).collect(),
            (Scope::Layer, Some(layer)) => model
                .by_layer(layer)
                .filter_map(|e| uid(Slot(e.base().id)))
                .collect(),
            (Scope::Layer, None) => Vec::new(),
            (Scope::All, _) => model
                .entities()
                .filter(|e| Some(e.base().layer_id.as_str()) != self.held_layer())
                .filter_map(|e| uid(Slot(e.base().id)))
                .collect(),
        }
    }

    /// Adla eşle (the web's `matchByName`): the points of the same name on
    /// the two layers become the table's pairs; a name on a layer more than
    /// once is left out. How many pairs, and how many names were left out;
    /// with no pair the table stays.
    pub fn match_by_name(&mut self, model: &Model) -> (usize, usize) {
        let (Some(source), Some(target)) = (&self.source, &self.target) else {
            return (0, 0);
        };
        let from = named_points(model, source);
        let to: HashMap<String, Vec<Vec2>> = named_points(model, target).into_iter().collect();
        let mut rows = Vec::new();
        let mut twice = 0;
        for (name, src) in from {
            let Some(dst) = to.get(&name) else {
                continue;
            };
            if src.len() > 1 || dst.len() > 1 {
                twice += 1;
                continue;
            }
            rows.push([
                "1".to_owned(),
                name,
                js_number(src[0].x),
                js_number(src[0].y),
                js_number(dst[0].x),
                js_number(dst[0].y),
                String::new(),
                String::new(),
                String::new(),
            ]);
        }
        let n = rows.len();
        if n > 0 {
            self.rows = rows;
            self.solve();
        }
        (n, twice)
    }

    /// A row's source or target shown on the drawing: its coordinates, and
    /// the name of the point it snapped to when the row has none (the web's `pick`).
    pub fn picked(&mut self, row: usize, side: Side, p: Vec2, name: Option<String>) {
        let Some(r) = self.rows.get_mut(row) else {
            return;
        };
        let (y, x) = match side {
            Side::Source => (SOURCE_Y, SOURCE_X),
            Side::Target => (TARGET_Y, TARGET_X),
        };
        r[y] = js_number(p.x);
        r[x] = js_number(p.y);
        if let Some(name) = name
            && trim_white(&r[NAME]).is_empty()
        {
            r[NAME] = name;
        }
        self.solve();
    }
}

/// What Uygula writes, and how the log says it (the web's `plan`).
struct Plan {
    transform: Transform,
    how: String,
    m0: String,
}

impl Form {
    /// The transform Uygula writes now: the solution's, or the parameters';
    /// none while there is none.
    fn plan(&self, model: &Model, format: &Format) -> Option<Plan> {
        match self.method {
            Method::Parameters => {
                let p = self.params.read(model, format).ok()?;
                Some(Plan {
                    transform: p.transform(),
                    how: "parametrelerle".to_owned(),
                    m0: String::new(),
                })
            }
            Method::Points if self.kind == Kind::Rubber => {
                let l = self.links.as_ref().filter(|l| l.error.is_none())?;
                Some(Plan {
                    transform: Transform::Rubbersheet {
                        links: l.links.clone(),
                    },
                    how: "kauçuk levhayla".to_owned(),
                    m0: String::new(),
                })
            }
            Method::Points => {
                let fit = self.fit()?;
                Some(Plan {
                    transform: transform_of(fit)?,
                    how: format!("{} dönüşümle", kind_name(self.kind)),
                    m0: fit
                        .m0
                        .map(|m0| format!(" (m0 ±{})", mm_text(m0)))
                        .unwrap_or_default(),
                })
            }
        }
    }
}

/// The layers holding named points, in the tree's order: id, path, how
/// many (the web's `choices`).
fn named_layers(model: &Model) -> Vec<(String, String, usize)> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for e in model.entities() {
        if let Entity::Point(pt) = e
            && pt
                .base
                .label
                .as_deref()
                .is_some_and(|l| !trim_white(l).is_empty())
        {
            *counts.entry(pt.base.layer_id.as_str()).or_default() += 1;
        }
    }
    let layers = model.layers();
    layers
        .leaves()
        .into_iter()
        .filter_map(|n| {
            let count = *counts.get(n.id.as_str())?;
            Some((n.id.clone(), layers.path(&n.id), count))
        })
        .collect()
}

/// A layer's named points by name, in the order their names first come.
fn named_points(model: &Model, layer: &str) -> Vec<(String, Vec<Vec2>)> {
    let mut out: Vec<(String, Vec<Vec2>)> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    for e in model.by_layer(layer) {
        let Entity::Point(pt) = e else {
            continue;
        };
        let Some(name) = pt.base.label.as_deref().map(trim_white) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let p = Vec2::new(pt.p.x, pt.p.y);
        match at.get(name) {
            Some(&i) => out[i].1.push(p),
            None => {
                at.insert(name.to_owned(), out.len());
                out.push((name.to_owned(), vec![p]));
            }
        }
    }
    out
}

/// The solution as `cad.entities.transform`'s transform (its centred form).
fn transform_of(fit: &solver::Fit) -> Option<Transform> {
    let from = kentos_commands::Vec2 {
        x: fit.from.x,
        y: fit.from.y,
    };
    let to = kentos_commands::Vec2 {
        x: fit.to.x,
        y: fit.to.y,
    };
    let p = fit.params.as_slice();
    Some(match fit.kind {
        FitKind::Helmert => {
            let [a, b] = p.try_into().ok()?;
            Transform::Similarity { from, to, a, b }
        }
        FitKind::Affine => Transform::Affine {
            from,
            to,
            m: p.try_into().ok()?,
        },
        FitKind::Projective => Transform::Projective {
            from,
            to,
            h: p.try_into().ok()?,
        },
    })
}

/// The layer a CBS project's Oturt starts on with nothing selected (docs/adr/9330): the active layer when it has objects
/// and is not locked, else the first layer in the tree's order that has; none when no layer has.
fn movable_layer(model: &Model) -> Option<String> {
    let layers = model.layers();
    let movable = |id: &str| model.count(id) > 0 && !layers.is_locked(id);
    let active = layers.active().to_owned();
    if movable(&active) {
        return Some(active);
    }
    layers
        .leaves()
        .into_iter()
        .map(|l| l.id.clone())
        .find(|id| movable(id))
}
