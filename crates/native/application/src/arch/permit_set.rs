//! Ruhsat takımı (docs/adr/8037, M37): a phase's set of sheets made from the drawing in one step: the drawing's
//! particulars (`kentos_sheet::permit::PARTICULARS`) written into its variables, the ones it lacks added with their
//! defaults, then the sheets in the Mimarlar Odası's order (the information sheet, the site plan, the storeys' plans
//! from the lowest up) on the smallest A paper all the maps fit, through `cad.sheets.edit` (one undo step).
//!
//! - The plans share one ground (every storey's objects' box) at the phase's scale, so they lie over each other on
//!   paper as in the building (docs/adr/0718); a storey with no object has no sheet.
//! - The site plan draws the ground storey (with the objects on no storey, the parcel among them) at 1/500, 1/1000
//!   when 1/500 does not fit A0, around the parcel (docs/adr/8032), else the ground storey.
//! - The storeys' EK-2 codes from their elevations: K00 at ±0.00, K01 … above, B01 … below.
//! - A building's set (docs/adr/8072 §4; EK-2 §2.3: the blocks' projects prepared apart, the building code in the file
//!   name): the storeys it counts, their codes from its own ±0.00, each sheet its code (`bina_kodu`) and block
//!   (`blok_no`) of its own; the information sheet, the site plan and the tables are the parcel's as they are.
//! - A tadilat set (docs/adr/8039 §6; PAİY 4(1)(dddd), 58; the Mimarlar Odası's three techniques): each storey's plan
//!   three times, as it stands (Mevcut durum), with mevcut, iptal and ilave each drawn its own way (Tadilat projesi)
//!   and as it will stand (Yeni durum), each map linked to the set's named view of that state; the site plan to its own
//!   view of Tadilat projesi. The views are written into the project as the particulars are (a setting, no undo step).

use std::collections::BTreeSet;

use kentos_commands::{
    ArchPhase, CommandResult, Entity, NamedView, PhaseView, ProjectVariable, SheetPicture,
    SheetsEdit, SheetsEdited, VariableKind, VariableValue, ViewRecipe,
};
use kentos_domain::Document;
use kentos_sheet::permit::{self, Page, Phase};
use kentos_sheet::template::{self, PaperChoice};

use crate::checks::{Stop, error};
use crate::{ExecutionContext, sheets_edit, sheets_fit, sheets_levels};

/// What a set is made with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PermitSet {
    pub phase: Phase,
    /// Particulars written into the drawing's variables first (name, text); an empty text clears one.
    pub values: Vec<(String, String)>,
    /// The calculation tables the set's “Mimari hesap raporu” shows (their names and boxes, metres), in its order;
    /// none: no such sheet (`kentos_native_application::calc_tables::ensure` makes and finds them).
    pub tables: Vec<(String, [f64; 4])>,
    /// The lists that are sheets of their own (docs/adr/8038), after the plans: each its title (Mahal listesi), its
    /// EK-2 kind (MHL), its box (metres) and the scale it is drawn at; each on the smallest A paper it fits.
    pub lists: Vec<ListSheet>,
    /// A tadilat set (docs/adr/8039 §6): each storey's plan as Mevcut durum, Tadilat projesi and Yeni durum show it.
    pub renovation: bool,
    /// One of the program's buildings by its id (docs/adr/8072 §4): the storeys it counts (a shared one only in the
    /// building chosen for it), their EK-2 codes from its own ±0.00, its ground storey on the site plan, each sheet its
    /// building code and block; none: the project's storeys.
    pub building: Option<String>,
}

/// A tadilat set's plans of a storey (docs/adr/8039 §6), in their order: the view each is linked to and the words its
/// title adds.
pub const RENOVATION_PLANS: [(PhaseView, &str); 3] = [
    (PhaseView::Existing, "mevcut durum"),
    (PhaseView::Renovation, "tadilat projesi"),
    (PhaseView::Proposed, "yeni durum"),
];

/// Whether the drawing is a tadilat (docs/adr/8039 §6): a wall stands (Mevcut, or no state: the Tadilat projesi view
/// draws it as mevcut) and a wall, a door or a window is removed or added (İptal, İlave). Ruhsat takımı offers its
/// tadilat plans then.
pub fn renovates(doc: &Document) -> bool {
    let by_uid = |u: &str| {
        kentos_domain::Uuid::parse_str(u)
            .ok()
            .and_then(|u| doc.slot_of(u))
            .and_then(|s| doc.get(s))
    };
    let (mut stands, mut changes) = (false, false);
    for e in doc.entities() {
        if !matches!(e, Entity::Wall(_) | Entity::Opening(_)) {
            continue;
        }
        match e.phase(by_uid) {
            None | Some(ArchPhase::Existing) => stands |= matches!(e, Entity::Wall(_)),
            Some(ArchPhase::Demolish | ArchPhase::New) => changes = true,
            Some(ArchPhase::Temporary) => {}
        }
        if stands && changes {
            return true;
        }
    }
    false
}

/// The rooms a tadilat changes but that do not say so (docs/adr/8039 §6): a room without a state, or Mevcut, along
/// which a wall removed or added (İptal, İlave) runs on its storey, 30 cm or more. A room is bounded by the walls of
/// its own state (docs/adr/0798 §3): such a room keeps in Yeni durum the side the removed wall gave it, and takes in
/// Mevcut durum the new partition, so a sheet shows a wall that is not there. Their numbers and names, in the
/// drawing's order.
pub fn rooms_to_restate(doc: &Document) -> Vec<String> {
    let reach = |pts: &[kentos_commands::Vec2], grow: f64| -> Option<[f64; 4]> {
        let first = pts.first()?;
        let b = pts
            .iter()
            .fold([first.x, first.y, first.x, first.y], |b, p| {
                [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)]
            });
        Some([b[0] - grow, b[1] - grow, b[2] + grow, b[3] + grow])
    };
    // A wall's band reaches 2 cm past its faces: the rooms on either side touch it.
    let changed: Vec<(Option<&str>, [f64; 4])> = doc
        .entities()
        .filter_map(|e| match e {
            Entity::Wall(w)
                if matches!(
                    w.wall.arch.phase,
                    Some(ArchPhase::Demolish | ArchPhase::New)
                ) =>
            {
                reach(&w.wall.pts, w.wall.width / 2.0 + 0.02)
                    .map(|b| (w.wall.arch.level.as_deref(), b))
            }
            _ => None,
        })
        .collect();
    if changed.is_empty() {
        return Vec::new();
    }
    // Along it, not at a corner: the boxes meet over 30 cm.
    let along = |a: [f64; 4], b: [f64; 4]| {
        let (w, h) = (
            a[2].min(b[2]) - a[0].max(b[0]),
            a[3].min(b[3]) - a[1].max(b[1]),
        );
        w >= 0.0 && h >= 0.0 && w.max(h) >= 0.3
    };
    doc.entities()
        .filter_map(|e| {
            let Entity::Space(s) = e else { return None };
            let space = &s.space;
            if space.void || !matches!(space.arch.phase, None | Some(ArchPhase::Existing)) {
                return None;
            }
            let level = space.arch.level.as_deref();
            let b = space
                .parts
                .iter()
                .filter_map(|p| reach(&p.outer.pts, 0.0))
                .reduce(|a, b| union(Some(a), b))?;
            changed
                .iter()
                .any(|(l, w)| (l.is_none() || level.is_none() || *l == level) && along(b, *w))
                .then(|| {
                    [space.number.as_deref(), space.name.as_deref()]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .map(|n| {
                    if n.is_empty() {
                        "adsız mahal".to_owned()
                    } else {
                        n
                    }
                })
        })
        .collect()
}

/// The named view a tadilat set's maps of `what` are linked to (docs/adr/8039 §6): named by the set (“Ruhsat takımı ·
/// Mevcut durum”), the box `b` (metres) around, its recipe only the tadilat `view` and the `scale`.
fn set_view(phase: Phase, what: &str, view: PhaseView, b: [f64; 4], scale: u32) -> NamedView {
    let name = format!("{} takımı · {what}", phase.name());
    let c = centre(b);
    NamedView {
        id: kentos_commands::view_id_of_name(&name),
        name,
        center: kentos_commands::Vec2 { x: c.x, y: c.y },
        width: (b[2] - b[0]).max(0.01),
        height: (b[3] - b[1]).max(0.01),
        twist: 0.0,
        recipe: Some(ViewRecipe {
            version: 1,
            phase: Some(view),
            scale: Some(scale),
            ..Default::default()
        }),
    }
}

/// `views` with a set's `made` written in (docs/adr/8039 §6): one of the same name keeps its place, its id and the
/// rest of its recipe (a pen, black and white), its box, tadilat view and scale renewed; the others added after.
fn with_views(views: &[NamedView], made: &[NamedView]) -> Vec<NamedView> {
    let mut out = views.to_vec();
    for v in made {
        let Some(w) = out.iter_mut().find(|w| w.name == v.name) else {
            out.push(v.clone());
            continue;
        };
        let new = v.recipe.clone().unwrap_or_default();
        let r = w.recipe.get_or_insert_with(Default::default);
        r.version += 1;
        r.phase = new.phase;
        r.scale = new.scale;
        (w.center, w.width, w.height, w.twist) = (v.center, v.width, v.height, v.twist);
    }
    out
}

/// A list the set gives a sheet of its own (docs/adr/8038).
#[derive(Clone, Debug, PartialEq)]
pub struct ListSheet {
    pub title: String,
    pub kind: &'static str,
    pub bounds: [f64; 4],
    pub scale: u32,
    /// What it shows is drawn to scale (the joinery list's elevations): its title block says the scale.
    pub scaled: bool,
}

/// The structural system the künye says when the drawing has no Taşıyıcı sistem of its own (docs/adr/8146): the
/// project's declaration (docs/adr/8094), else the one every program building that declares one shares (docs/adr/8145);
/// "Kesme taş yığma (geleneksel mimari öğeli)" for a traditional one. None: nothing declared, or buildings that differ.
pub fn structure_words(doc: &Document) -> Option<String> {
    let arch = doc.settings().arch.as_ref()?;
    let words = |s: &kentos_commands::BuildingStructure| {
        if s.traditional_cut_stone() {
            format!("{} (geleneksel mimari öğeli)", s.system.label())
        } else {
            s.system.label().to_owned()
        }
    };
    if let Some(s) = &arch.structure {
        return Some(words(s));
    }
    let mut own = arch
        .program
        .buildings
        .iter()
        .filter_map(|b| b.structure.as_ref())
        .map(words);
    let first = own.next()?;
    own.all(|w| w == first).then_some(first)
}

/// [`with_particulars`] of `doc`'s variables, the work's name its name; a Taşıyıcı sistem the drawing never had, its
/// declaration's words ([`structure_words`], docs/adr/8146) unless `values` gives one.
pub fn with_particulars_of(doc: &Document, values: &[(String, String)]) -> Vec<ProjectVariable> {
    let fold = |s: &str| kentos_sheet::expr::fold(s);
    let had = doc
        .settings()
        .variables
        .iter()
        .any(|v| fold(&v.name) == fold("tasiyici_sistem"));
    let mut out = with_particulars(&doc.settings().variables, doc.name(), values);
    if !had
        && let Some(words) = structure_words(doc)
        && let Some(v) = out
            .iter_mut()
            .find(|v| fold(&v.name) == fold("tasiyici_sistem"))
        && matches!(v.value, VariableValue::Null)
    {
        v.value = VariableValue::Text(words);
    }
    out
}

/// `variables` with the particulars it lacks added (their defaults; the work's name the drawing's) and `values`
/// written over them. The dated scope decision's particulars (`kentos_digital_project::scope`, docs/adr/8063) are
/// added only when given: a drawing that never asked keeps its list.
pub fn with_particulars(
    variables: &[ProjectVariable],
    drawing: &str,
    values: &[(String, String)],
) -> Vec<ProjectVariable> {
    let fold = |s: &str| kentos_sheet::expr::fold(s);
    let mut out = variables.to_vec();
    for (name, label, default) in permit::PARTICULARS {
        if out.iter().any(|v| fold(&v.name) == fold(name)) {
            continue;
        }
        let default = match name {
            "proje_adi" => Some(drawing).filter(|d| !d.trim().is_empty()),
            _ => default,
        };
        out.push(ProjectVariable {
            name: name.to_owned(),
            label: label.to_owned(),
            kind: VariableKind::Text,
            value: default.map_or(VariableValue::Null, |d| VariableValue::Text(d.to_owned())),
        });
    }
    for input in kentos_digital_project::scope::inputs() {
        let given = values
            .iter()
            .any(|(name, text)| fold(name) == fold(&input.name) && !text.trim().is_empty());
        if given && !out.iter().any(|v| fold(&v.name) == fold(&input.name)) {
            out.push(ProjectVariable {
                name: input.name.clone(),
                label: input.label.clone(),
                kind: VariableKind::Text,
                value: VariableValue::Null,
            });
        }
    }
    if !out.iter().any(|v| fold(&v.name) == fold("notlar")) {
        out.push(ProjectVariable {
            name: "notlar".into(),
            label: "Açıklamalar".into(),
            kind: VariableKind::Text,
            value: VariableValue::Text(permit::NOTES.into()),
        });
    }
    for (name, text) in values {
        if let Some(v) = out.iter_mut().find(|v| fold(&v.name) == fold(name)) {
            let t = text.trim();
            v.value = if t.is_empty() {
                VariableValue::Null
            } else {
                VariableValue::Text(t.to_owned())
            };
        }
    }
    out
}

/// The particulars the drawing's variables leave without a value: the title block writes them `‹ad?›` and a
/// publication is held until they are given.
pub fn missing_particulars(doc: &Document) -> Vec<(&'static str, &'static str)> {
    let fold = |s: &str| kentos_sheet::expr::fold(s);
    let vars = &doc.settings().variables;
    permit::PARTICULARS
        .iter()
        .filter(|(name, _, _)| {
            !vars
                .iter()
                .any(|v| fold(&v.name) == fold(name) && !matches!(v.value, VariableValue::Null))
                && !(*name == "proje_adi" && !doc.name().trim().is_empty())
                // A Taşıyıcı sistem the drawing never had is its declaration's (docs/adr/8146).
                && !(*name == "tasiyici_sistem"
                    && !vars.iter().any(|v| fold(&v.name) == fold(name))
                    && structure_words(doc).is_some())
        })
        .map(|(n, l, _)| (*n, *l))
        .collect()
}

fn centre(b: [f64; 4]) -> kentos_sheet::GroundPoint {
    kentos_sheet::GroundPoint {
        x: b[0] + (b[2] - b[0]) / 2.,
        y: b[1] + (b[3] - b[1]) / 2.,
    }
}

/// `b`'s size on paper at 1/`scale`, mm.
fn on_paper(b: [f64; 4], scale: u32) -> [f64; 2] {
    let k = 1000.0 / f64::from(scale);
    [(b[2] - b[0]) * k, (b[3] - b[1]) * k]
}

fn union(a: Option<[f64; 4]>, b: [f64; 4]) -> [f64; 4] {
    match a {
        None => b,
        Some(a) => [
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[2].max(b[2]),
            a[3].max(b[3]),
        ],
    }
}

/// What a set is made of.
pub(crate) struct Planned {
    pub pages: Vec<Page>,
    /// The paper they go on.
    pub paper: PaperChoice,
    /// The site plan's scale, 1/N.
    pub site_scale: u32,
    /// The project's named views with a tadilat set's (docs/adr/8039 §6); none: as they are.
    pub views: Option<Vec<NamedView>>,
    /// What was left out (a list no paper holds).
    pub notes: Vec<String>,
}

/// The set's pages for `phase` (a tadilat set's when `renovation`, docs/adr/8039 §6) and the paper they go on.
pub(crate) fn pages(
    doc: &Document,
    phase: Phase,
    tables: &[(String, [f64; 4])],
    lists: &[ListSheet],
    renovation: bool,
    building: Option<&str>,
) -> Result<Planned, Stop> {
    let mut levels = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.levels.clone())
        .unwrap_or_default();
    // One of the program's buildings (docs/adr/8072 §4): the storeys it counts, their codes from its own ±0.00, each
    // sheet its EK-2 building code and block.
    let program = doc.program();
    let mut zero = 0.0;
    let mut values: Vec<(String, String)> = Vec::new();
    if let Some(id) = building {
        let Some(b) = program.building(id) else {
            return Err(Stop::failed(error(
                crate::codes::BUILDING_NOT_FOUND,
                format!(
                    "Bina programında “{id}” kimlikli bina yok. Var olan bir binanın kimliğini verin."
                ),
                Some("building".into()),
            )));
        };
        let counted = program.counted_levels(id);
        levels.retain(|l| counted.contains(&l.id.as_str()));
        zero = b.zero.unwrap_or(0.0);
        let code = b.code.clone().unwrap_or_else(|| "00".to_owned());
        values.push(("bina_kodu".to_owned(), code.clone()));
        values.push((
            "blok_no".to_owned(),
            b.code.clone().unwrap_or_else(|| b.name.clone()),
        ));
    }
    if levels.is_empty() {
        return Err(Stop::failed(error(
            crate::codes::LEVEL_NOT_FOUND,
            "Projede kat yok; ruhsat takımı için Mimari ayarları'nda kat ekleyin.".into(),
            None,
        )));
    }
    let codes = permit::level_codes(
        &levels
            .iter()
            .map(|l| (l.id.clone(), l.elevation - zero))
            .collect::<Vec<_>>(),
    );
    let code_of = |id: &str| {
        codes
            .iter()
            .find(|(l, _)| l == id)
            .map_or("KXX", |(_, c)| c.as_str())
    };
    let mut storeys: Vec<(&kentos_commands::ArchLevel, [f64; 4])> = levels
        .iter()
        .filter_map(|l| {
            sheets_levels::level_extent(doc, &BTreeSet::from([l.id.clone()])).map(|b| (l, b))
        })
        .collect();
    if storeys.is_empty() {
        return Err(Stop::failed(error(
            crate::codes::PERMIT_SET_EMPTY,
            "Katlarda çizim yok; ruhsat takımının planları boş kalırdı.".into(),
            None,
        )));
    }
    storeys.sort_by(|a, b| a.0.elevation.total_cmp(&b.0.elevation));
    let ground = storeys
        .iter()
        .find(|(l, _)| code_of(&l.id) == "K00")
        .or_else(|| storeys.iter().find(|(l, _)| l.elevation > -1e-6))
        .unwrap_or(&storeys[0]);
    let plans = storeys
        .iter()
        .fold(None, |acc, (_, b)| Some(union(acc, *b)))
        .unwrap_or(ground.1);
    // The site plan around the parcel (docs/adr/8032), else the ground storey.
    let parcel = doc
        .settings()
        .arch
        .as_ref()
        .and_then(|a| a.site.as_ref())
        .and_then(|s| s.parcel.as_deref())
        .and_then(|u| kentos_domain::Uuid::parse_str(u).ok())
        .and_then(|u| doc.slot_of(u))
        .and_then(|s| doc.get(s))
        .and_then(|e| sheets_fit::extent_of(doc, std::iter::once(e)));
    let site = parcel.map_or(ground.1, |p| union(Some(p), ground.1));
    let scale = phase.scale();
    // The tables are drawn at the plot scale's height: shown at it.
    let plot = doc.settings().plot_scale.round().max(1.0) as u32;
    let table_sizes: Vec<[f64; 2]> = tables
        .iter()
        .map(|(_, b)| on_paper(permit::padded(*b, plot), plot))
        .collect();
    let fits_tables =
        |p: kentos_sheet::Paper| table_sizes.is_empty() || permit::shelf(p, &table_sizes).is_some();
    let (paper, site_scale) = [500, 1000]
        .into_iter()
        .find_map(|s| {
            let sizes = [on_paper(plans, scale), on_paper(site, s)];
            // The smallest paper the drawings and the tables fit; the drawings' alone when the tables fit none.
            permit::PAPERS
                .into_iter()
                .find(|p| permit::fits(*p, &sizes) && fits_tables(*p))
                .map(|paper| PaperChoice {
                    paper,
                    orientation: kentos_sheet::Orientation::Landscape,
                })
                .or_else(|| permit::paper_for(&sizes))
                .map(|p| (p, s))
        })
        .ok_or_else(|| {
            Stop::failed(error(
                crate::codes::PERMIT_SET_TOO_LARGE,
                format!("Planlar 1/{scale} ölçekte A0 kâğıda sığmıyor; takımı uygulama ölçeğinde parça parça kurun."),
                Some("phase".into()),
            ))
        })?;
    // A tadilat set's views (docs/adr/8039 §6): the three plans' around every storey at the phase's scale, the site
    // plan's with the three techniques too (MO: "Projede mevcut, iptal ve ilaveler üç farklı teknikle ifade
    // edilmelidir") at its own; merged into the project's, a map's link the view it will find.
    let views = renovation.then(|| {
        let mut want: Vec<NamedView> = RENOVATION_PLANS
            .iter()
            .map(|(view, _)| set_view(phase, view.label(), *view, plans, scale))
            .collect();
        want.push(set_view(
            phase,
            "Vaziyet planı",
            PhaseView::Renovation,
            site,
            site_scale,
        ));
        let all = with_views(&doc.settings().named_views, &want);
        let found: Vec<NamedView> = want
            .iter()
            .filter_map(|w| all.iter().find(|v| v.name == w.name).cloned())
            .collect();
        (all, found)
    });
    // The layers that hold nothing but sections' placements (docs/adr/8042 §6): the site plan's and the plans' viewports do
    // not draw them, or a section placed beside the building printed on the site plan at 1/500.
    let freeze = section_layers(doc);
    let mut site_page = Page::site(Some(ground.0.id.clone()), Some(centre(site)), site_scale);
    site_page.freeze = freeze.clone();
    let mut out = vec![
        Page::info(),
        match views.as_ref().and_then(|(_, found)| found.get(3)) {
            Some(v) => site_page.linked(v.clone()),
            None => site_page,
        },
    ];
    for (l, _) in &storeys {
        let mut plan = Page::plan(&l.id, &l.name, code_of(&l.id), Some(centre(plans)), scale);
        plan.freeze = freeze.clone();
        let Some((_, found)) = &views else {
            out.push(plan);
            continue;
        };
        // Each storey's three, one after the other: its sheets EK-2's sequence 01, 02, 03.
        for (v, (_, what)) in found.iter().zip(RENOVATION_PLANS) {
            let mut page = plan.clone().linked(v.clone());
            page.title = format!("{} planı ({what})", l.name);
            out.push(page);
        }
    }
    // The roof plan after the storeys' plans (docs/adr/8044 §7; PAİY 57(2)(a), Mimarlar Odası 14.3.3 u): when a roof
    // stands over its storey's plan's cut (that plan draws its eaves dashed) and no storey over it has a plan to draw
    // it whole, a sheet of its own: every roof whole, as seen from above. Its map's storey is the highest such roof's.
    let paged: BTreeSet<&str> = storeys.iter().map(|(l, _)| l.id.as_str()).collect();
    let unseen = doc
        .entities()
        .filter_map(|e| match e {
            Entity::Roof(r) => r.roof.arch.level.as_deref().map(|l| (l, r.roof.offset)),
            _ => None,
        })
        .filter(|(level, offset)| {
            crate::roofs::over_its_storey(doc.settings(), level, *offset)
                && crate::roofs::storey_over(doc.settings(), level)
                    .is_none_or(|up| !paged.contains(up.id.as_str()))
        })
        .filter_map(|(level, _)| levels.iter().find(|l| l.id == level))
        .max_by(|a, b| a.elevation.total_cmp(&b.elevation));
    if let Some(top) = unseen {
        let mut roof = Page::roof_plan(&top.id, Some(centre(plans)), scale);
        roof.freeze = freeze.clone();
        out.push(roof);
    }
    let mut notes = Vec::new();
    // The sections after the plans (MO: planlar, kesitler, cepheler; PAİY 57(2)(a)(6); docs/adr/8042 §6): each drawn
    // section's first placement, at the scale it is drawn for (its words' size), on the smallest A paper it fits.
    let section_scale = crate::sections::scale_of(doc).round() as u32;
    let mut sections = 0;
    // The sections first, then the elevations (MO: kesitler, cepheler; docs/adr/8043).
    let mut elevations: Vec<Page> = Vec::new();
    for row in crate::sections_query::rows(doc) {
        let (Some(mark), Some(block)) = (row.mark.as_deref(), row.block.as_deref()) else {
            continue;
        };
        let placed = doc.entities().find(
            |e| matches!(e, kentos_commands::Entity::Insert(i) if i.block.to_string() == block),
        );
        let Some(bounds) = placed.and_then(|e| sheets_fit::extent_of(doc, std::iter::once(e)))
        else {
            notes.push(format!(
                "{} çizimde yerleştirilmemiş; paftası kurulmadı.",
                row.name
            ));
            continue;
        };
        let size = [on_paper(
            permit::padded(bounds, section_scale),
            section_scale,
        )];
        let Some(fields) = kentos_domain::Uuid::parse_str(mark)
            .ok()
            .and_then(|u| doc.slot_of(u))
            .and_then(|s| doc.get(s))
            .and_then(|e| match e {
                kentos_commands::Entity::ViewMark(v) => Some(v.mark.clone()),
                _ => None,
            })
        else {
            continue;
        };
        let elevation = fields.form == kentos_commands::ViewMarkForm::Elevation;
        if row.state == kentos_commands::BuildingSectionState::Stale {
            let (what, it) = if elevation {
                ("görünüşü", "Görünüşü")
            } else {
                ("kesiti", "Kesiti")
            };
            notes.push(format!(
                "{} eski: plan çıkarıldığından beri değişti; paftası eski {what} gösterir. {it} seçip Öznitelikler › \
                 Durum › Yeniden çiz ile güncelleyin",
                row.name
            ));
        }
        let (file_type, place) = if elevation {
            ("GR", crate::sections::facing(doc, &fields).code.to_owned())
        } else {
            ("KS", section_place(&fields.mark))
        };
        match permit::PAPERS
            .into_iter()
            .find(|p| permit::shelf(*p, &size).is_some())
        {
            Some(p) => {
                sections += 1;
                let page = Page::section(
                    &row.name,
                    file_type,
                    &place,
                    bounds,
                    section_scale,
                    PaperChoice {
                        paper: p,
                        orientation: kentos_sheet::Orientation::Landscape,
                    },
                    mark,
                );
                if elevation {
                    elevations.push(page);
                } else {
                    out.push(page);
                }
            }
            None => notes.push(format!(
                "{} A0 kâğıda sığmadı; paftası kurulmadı.",
                row.name
            )),
        }
    }
    out.append(&mut elevations);
    // Mimarlar Odası: "plan kesit ve görünüşlerinin … aynı ölçekte olması tercih edilmelidir".
    if sections > 0 && section_scale != scale {
        notes.push(format!(
            "Kesit ve görünüşler çizimin ölçeğinde (1/{section_scale}) basıldı, planlar 1/{scale}: yazıları ancak o \
             ölçekte doğru boydadır. Planlarla aynı ölçek için Öznitelikler › Çizim ölçeğini 1/{scale} yapıp onları \
             yeniden çizin"
        ));
    }
    // The lists after the plans (MO: mahal listesi, then the parking calculation), each on the smallest paper it fits.
    for l in lists {
        let size = [on_paper(permit::padded(l.bounds, l.scale), l.scale)];
        match permit::PAPERS
            .into_iter()
            .find(|p| permit::shelf(*p, &size).is_some())
        {
            Some(p) => out.push(Page::list(
                &l.title,
                l.kind,
                vec![(l.title.clone(), l.bounds)],
                l.scale,
                PaperChoice {
                    paper: p,
                    orientation: kentos_sheet::Orientation::Landscape,
                },
                l.scaled,
            )),
            None => notes.push(format!("{} A0 kâğıda sığmadı; paftası kurulmadı.", l.title)),
        }
    }
    // A tadilat's rooms that keep a wall that is not there on its sheets (docs/adr/8039 §6), said by name.
    if renovation {
        let rooms = rooms_to_restate(doc);
        if !rooms.is_empty() {
            notes.push(format!(
                "Tadilatta değişen ama İptal yapılmamış mahaller: {}. Her mahal kendi durumundaki duvarlarla \
                 sınırlanır; bunlar mevcut ya da yeni durum paftasında orada olmayan bir duvarı oda sınırı olarak \
                 gösterir. Bu odaları İptal yapıp yenilerini Yeni durumda çizin",
                rooms.join(", ")
            ));
        }
    }
    // The calculation sheet last (MO: the parking calculation after the drawings), when its tables fit the paper.
    if !tables.is_empty() && fits_tables(paper.paper) {
        out.push(Page::tables(tables.to_vec(), plot));
    }
    // A building's set: every sheet its building code and block (docs/adr/8072 §4).
    for page in &mut out {
        page.values = values.clone();
    }
    Ok(Planned {
        pages: out,
        paper,
        site_scale,
        views: views.map(|(all, _)| all),
        notes,
    })
}

/// The layers whose every object is a section's placement (docs/adr/8042 §6), by id.
pub fn section_layers(doc: &Document) -> Vec<String> {
    let blocks: BTreeSet<kentos_commands::BlockId> = doc
        .entities_with_uids()
        .filter(|(_, e)| matches!(e, kentos_commands::Entity::ViewMark(_)))
        .map(|(u, _)| crate::sections::block_id(u))
        .filter(|b| doc.block(*b).is_some())
        .collect();
    let is_section = |e: &kentos_commands::Entity| matches!(e, kentos_commands::Entity::Insert(i) if blocks.contains(&i.block));
    let mut layers: BTreeSet<String> = doc
        .entities()
        .filter(|e| is_section(e))
        .map(|e| e.base().layer_id.clone())
        .collect();
    for e in doc.entities() {
        if !is_section(e) {
            layers.remove(&e.base().layer_id);
        }
    }
    layers.into_iter().collect()
}

/// A section's place in its sheet's EK-2 name (2.9.3: for a section the author's three characters; Tablo 2.1: three
/// letters or digits): "BBX" for a mark "B" (its letter twice, as the section's name says B-B, filled with X; a hyphen is
/// no letter or digit, docs/adr/8066); a longer mark's first three letters or digits (EK-4 4.11's folding), filled with
/// X; "NNN" without one.
pub fn section_place(words: &str) -> String {
    let w = kentos_commands::ek4_word(words, 3);
    match w.chars().count() {
        0 => "NNN".into(),
        1 => format!("{w}{w}X"),
        _ => format!("{w:X<3}"),
    }
}

/// The set's sheets' change of the book, through `cad.sheets.edit`'s input.
pub(crate) fn edit(
    doc: &Document,
    phase: Phase,
    planned: &Planned,
) -> Result<(SheetsEdit, Vec<permit::Made>), Stop> {
    let template = template::system_template(permit::TEMPLATE).ok_or_else(|| {
        Stop::failed(error(
            "unknown_template",
            format!("“{}” sistem şablonu yok.", permit::TEMPLATE),
            Some("source".into()),
        ))
    })?;
    let (book, _) = match doc.sheets() {
        Some(s) => kentos_sheet::project::read_project_sheets(s)
            .map_err(|e| Stop::failed(error("book_unreadable", e.message, None)))?,
        None => (Default::default(), Vec::new()),
    };
    let north = doc.settings().has_system();
    let made = permit::permit_sheets(
        &book,
        template,
        phase,
        planned.paper,
        &planned.pages,
        north,
        |sheet| kentos_sheet::create::ids_for(template, sheet),
    )
    .map_err(|e| Stop::failed(error(&e.code, e.message, e.path)))?;
    let pictures = made
        .pictures
        .into_iter()
        .map(|p| {
            Ok(SheetPicture {
                sha256: p.meta.sha256,
                bytes: template::base64_decode(&p.data).ok_or_else(|| {
                    Stop::failed(error("bad_asset", "Şablon resmi okunamadı.".into(), None))
                })?,
            })
        })
        .collect::<Result<_, Stop>>()?;
    Ok((
        SheetsEdit {
            ops: made
                .ops
                .iter()
                .map(|op| serde_json::to_value(op).unwrap_or_default())
                .collect(),
            pictures,
            replace_pictures: false,
            expected_revision: None,
        },
        made.made,
    ))
}

/// What a set wrote: the change of the book, the sheets made, what was left out, the paper and the site plan's scale.
pub(crate) struct Written {
    pub edited: SheetsEdited,
    pub made: Vec<permit::Made>,
    pub notes: Vec<String>,
    pub paper: PaperChoice,
    pub site_scale: u32,
}

/// The particulars and a tadilat set's views written (settings edits, never an undo step), then the set's sheets (one
/// undo step). The sheets made, with the change's answer and what was left out.
///
/// All or nothing. The set is planned before anything is written, so a plan that is refused (no storey, an unknown
/// building, views that do not stand, a template that does not read) leaves the drawing as it was. The settings are
/// outside the undo history: when the sheets themselves are refused, the settings go back as they were.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: &PermitSet,
) -> Result<(SheetsEdited, Vec<permit::Made>, Vec<String>), String> {
    write(cx, input)
        .map(|w| (w.edited, w.made, w.notes))
        .map_err(|s| s.into_error().message)
}

/// [`execute`] with the refusal's code kept (`cad.sheets.permit`).
pub(crate) fn write(cx: &mut ExecutionContext<'_>, input: &PermitSet) -> Result<Written, Stop> {
    let planned = pages(
        cx.doc,
        input.phase,
        &input.tables,
        &input.lists,
        input.renovation,
        input.building.as_deref(),
    )?;
    if let Some(views) = &planned.views
        && let Some(why) = kentos_commands::views_problem(views)
    {
        return Err(Stop::failed(error(
            crate::codes::INTEGRITY_FAILED,
            format!("Tadilat takımının görünümleri yazılamadı: {why}"),
            None,
        )));
    }
    let (edit, made) = edit(cx.doc, input.phase, &planned)?;
    let before = cx.doc.settings().clone();
    let mut settings = before.clone();
    settings.variables = with_particulars_of(cx.doc, &input.values);
    if let Some(views) = &planned.views {
        settings.named_views = views.clone();
    }
    cx.doc.set_settings(settings);
    match sheets_edit::execute(cx, edit) {
        CommandResult::Completed { output, .. } => {
            point_marks(cx.doc, &planned.pages, &made);
            Ok(Written {
                edited: output,
                made,
                notes: planned.notes,
                paper: planned.paper,
                site_scale: planned.site_scale,
            })
        }
        refused => {
            cx.doc.set_settings(before);
            Err(match refused {
                CommandResult::Conflict { error } => Stop::conflict(error),
                CommandResult::Failed { error } | CommandResult::NeedsInput { error } => {
                    Stop::failed(error)
                }
                _ => Stop::failed(error(
                    crate::codes::INTEGRITY_FAILED,
                    "Ruhsat takımı kurulamadı.".into(),
                    None,
                )),
            })
        }
    }
}

/// Each section's mark pointed at its sheet's viewport (docs/adr/0345 §2, 8042 §6): its bubble then writes the sheet's
/// number below its letter, and renumbering the set renumbers it.
fn point_marks(doc: &mut Document, pages: &[Page], made: &[permit::Made]) {
    let mut changed = Vec::new();
    for (page, m) in pages.iter().zip(made) {
        let (Some(source), Some(frame)) = (page.source.as_deref(), m.frame.as_deref()) else {
            continue;
        };
        let Some(slot) = kentos_domain::Uuid::parse_str(source)
            .ok()
            .and_then(|u| doc.slot_of(u))
        else {
            continue;
        };
        let Some(kentos_commands::Entity::ViewMark(mut v)) = doc.get(slot).cloned() else {
            continue;
        };
        v.mark.target = Some(kentos_commands::ViewTarget {
            view: None,
            sheet: Some(m.sheet.clone()),
            item: Some(frame.to_owned()),
        });
        changed.push((slot, kentos_commands::Entity::ViewMark(v)));
    }
    if !changed.is_empty() {
        doc.update_many(changed, "Ruhsat takımı");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drawing with a layer and no storey: no set can be made of it.
    fn drawing_without_storeys() -> Document {
        let text = r#"{"format":"kentos.document","version":1,"name":"t","settings":{"srid":5256,"lengthDecimals":3,
            "areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":100},"origin":{"x":0,"y":0},
            "layers":[{"id":"a","name":"Çizim","type":"layer","visible":true,"locked":false,"expanded":true,
            "style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]}],
            "activeLayer":"a","entities":[],"styles":{"items":[],"categories":[]}}"#;
        Document::from_snapshot(
            kentos_commands::DocumentSnapshotV1::from_json(text).expect("reads"),
        )
        .expect("opens")
    }

    /// The settings are outside the undo history: a set that is refused must not have written its particulars.
    #[test]
    fn a_refused_set_writes_no_particulars() {
        let mut doc = drawing_without_storeys();
        let before = doc.settings().clone();
        let revision = doc.revision();
        let refused = execute(
            &mut ExecutionContext::new(&mut doc),
            &PermitSet {
                phase: Phase::Permit,
                values: vec![("ada".to_owned(), "101".to_owned())],
                tables: Vec::new(),
                lists: Vec::new(),
                renovation: false,
                building: None,
            },
        );
        assert!(refused.is_err(), "no storey, no set");
        assert!(
            *doc.settings() == before,
            "the particulars of a set that was not made are not written: {:?}",
            doc.settings().variables
        );
        assert_eq!(doc.revision(), revision, "nothing was written");
    }

    #[test]
    fn section_places_follow_ek_2() {
        assert_eq!(section_place("B"), "BBX");
        assert_eq!(section_place(" a "), "AAX");
        assert_eq!(section_place("A1"), "A1X");
        assert_eq!(section_place("Çık"), "CIK");
        assert_eq!(section_place(""), "NNN");
    }

    #[test]
    fn particulars_are_added_once_and_written_over() {
        let have = vec![ProjectVariable {
            name: "ada".into(),
            label: "Ada".into(),
            kind: VariableKind::Text,
            value: VariableValue::Text("101".into()),
        }];
        let out = with_particulars(
            &have,
            "Daire",
            &[
                ("parsel".into(), " 7 ".into()),
                ("ada".into(), String::new()),
            ],
        );
        let get = |n: &str| out.iter().find(|v| v.name == n).map(|v| v.value.clone());
        assert_eq!(out.iter().filter(|v| v.name == "ada").count(), 1);
        assert_eq!(
            get("ada"),
            Some(VariableValue::Null),
            "an empty text clears it"
        );
        assert_eq!(get("parsel"), Some(VariableValue::Text("7".into())));
        assert_eq!(
            get("proje_adi"),
            Some(VariableValue::Text("Daire".into())),
            "the work's name the drawing's"
        );
        assert_eq!(get("bina_kodu"), Some(VariableValue::Text("00".into())));
        assert_eq!(get("mimar"), Some(VariableValue::Null), "must be given");
        assert!(matches!(get("notlar"), Some(VariableValue::Text(_))));
        assert_eq!(out.len(), permit::PARTICULARS.len() + 1);
    }

    /// The künye's Taşıyıcı sistem from the declaration (docs/adr/8146): the project's, else the one every declaring
    /// building shares; written only when the drawing never had one, and not missing then.
    #[test]
    fn the_kunye_s_structure_is_the_declaration_s() {
        use kentos_commands::{BuildingStructure, ProgramBuilding, StructuralSystem};
        let raw: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/kcad/v2/dynamic-blocks.json"
        ))
        .unwrap();
        let mut doc = Document::from_snapshot_v2(serde_json::from_value(raw).unwrap()).unwrap();
        assert_eq!(structure_words(&doc), None);
        let mut settings = doc.settings().clone();
        let arch = settings.arch.get_or_insert_with(Default::default);
        let building = |id: &str, system, traditional| ProgramBuilding {
            id: id.into(),
            name: id.to_uppercase(),
            structure: Some(BuildingStructure {
                system,
                traditional,
            }),
            ..Default::default()
        };
        arch.program.buildings = vec![
            building("a", StructuralSystem::CutStoneMasonry, true),
            building("b", StructuralSystem::CutStoneMasonry, true),
        ];
        doc.set_settings(settings.clone());
        assert_eq!(
            structure_words(&doc).as_deref(),
            Some("Kesme taş yığma (geleneksel mimari öğeli)")
        );
        // Buildings that differ say none; the project's own declaration says it.
        let arch = settings.arch.as_mut().unwrap();
        arch.program.buildings[1] = building("b", StructuralSystem::Steel, false);
        doc.set_settings(settings.clone());
        assert_eq!(structure_words(&doc), None);
        assert!(
            missing_particulars(&doc)
                .iter()
                .any(|(n, _)| *n == "tasiyici_sistem")
        );
        settings.arch.as_mut().unwrap().structure = Some(BuildingStructure {
            system: StructuralSystem::ReinforcedConcrete,
            traditional: false,
        });
        doc.set_settings(settings.clone());
        assert!(
            !missing_particulars(&doc)
                .iter()
                .any(|(n, _)| *n == "tasiyici_sistem")
        );
        let get = |out: &[ProjectVariable]| {
            out.iter()
                .find(|v| v.name == "tasiyici_sistem")
                .map(|v| v.value.clone())
        };
        assert_eq!(
            get(&with_particulars_of(&doc, &[])),
            Some(VariableValue::Text("Betonarme".into()))
        );
        // Typed in the window, the typed words; a drawing that has its own keeps it.
        let typed = [("tasiyici_sistem".to_owned(), "Betonarme karkas".to_owned())];
        assert_eq!(
            get(&with_particulars_of(&doc, &typed)),
            Some(VariableValue::Text("Betonarme karkas".into()))
        );
        settings.variables = with_particulars_of(&doc, &typed);
        doc.set_settings(settings.clone());
        assert_eq!(
            get(&with_particulars_of(&doc, &[])),
            Some(VariableValue::Text("Betonarme karkas".into()))
        );
    }

    /// The scope decision's particulars (docs/adr/8063) join the variables only when given; a given one is written,
    /// one emptied later is cleared, not removed.
    #[test]
    fn scope_particulars_are_added_only_when_given() {
        let out = with_particulars(
            &[],
            "Daire",
            &[
                ("kullanim".into(), " konut ".into()),
                ("il_nufusu".into(), String::new()),
            ],
        );
        let get = |out: &[ProjectVariable], n: &str| {
            out.iter().find(|v| v.name == n).map(|v| v.value.clone())
        };
        assert_eq!(
            get(&out, "kullanim"),
            Some(VariableValue::Text("konut".into()))
        );
        assert_eq!(get(&out, "il_nufusu"), None, "not asked, not added");
        assert_eq!(out.len(), permit::PARTICULARS.len() + 2);
        let again = with_particulars(&out, "Daire", &[("kullanim".into(), String::new())]);
        assert_eq!(get(&again, "kullanim"), Some(VariableValue::Null));
    }

    /// A tadilat set made again (docs/adr/8039 §6) renews its views in place: their box, tadilat view and scale; the
    /// rest of a recipe the owner gave (black and white) and a view of another name stay.
    #[test]
    fn a_set_s_views_are_renewed_in_place() {
        let first = set_view(
            Phase::Permit,
            "Mevcut durum",
            PhaseView::Existing,
            [0.0, 0.0, 10.0, 6.0],
            100,
        );
        assert_eq!(first.name, "Ruhsat takımı · Mevcut durum");
        assert_eq!(
            first.recipe.as_ref().map(|r| (r.phase, r.scale)),
            Some((Some(PhaseView::Existing), Some(100)))
        );
        let mut mine = first.clone();
        mine.recipe.as_mut().unwrap().mono = true;
        let other = NamedView {
            name: "Salon".into(),
            id: String::new(),
            recipe: None,
            ..first.clone()
        };
        let have = vec![other.clone(), mine];
        let again = set_view(
            Phase::Permit,
            "Mevcut durum",
            PhaseView::Existing,
            [0.0, 0.0, 20.0, 6.0],
            50,
        );
        let out = with_views(&have, &[again]);
        assert_eq!(out.len(), 2, "renewed, not added");
        assert_eq!(out[0], other);
        let r = out[1].recipe.as_ref().unwrap();
        assert_eq!((out[1].center.x, out[1].width), (10.0, 20.0));
        assert_eq!((r.scale, r.mono, r.version), (Some(50), true, 2));
        assert!(kentos_commands::views_problem(&out).is_none());
    }
}
