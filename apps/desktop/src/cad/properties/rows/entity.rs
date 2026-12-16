//! One object's sections: the general rows, then its kind's own (wall.rs, space.rs, slab.rs, opening.rs,
//! arch.rs and the others), elevations, measures and where a value comes from.

use super::*;
use crate::properties::Coord;

// The large kinds' rows, each in its own function (plan/bakim.md BK-40).
mod notes;
mod roof;
mod shapes;

/// A Kot row (docs/adr/0142): the elevations as `summary` says them, in
/// metres: a value or a range beside its unit, or `kot yok`; with vertices
/// that have none, a note under it names them.
pub(super) fn elevation_row(
    label: &'static str,
    summary: Elevations,
    f: &Format,
    editor: Option<Editor>,
) -> Vec<Row> {
    let (text, unit) = summary.shown(f);
    let row = match unit {
        Some(unit) => Row::figure(label, text).unit(unit),
        None => Row::text(label, text),
    };
    let mut rows = vec![row.editor(editor)];
    rows.extend(summary.note().map(Row::note));
    rows
}

pub(super) fn v(p: kentos_commands::Vec2) -> Vec2 {
    Vec2::new(p.x, p.y)
}

/// Degrees from radians with four decimals.
pub(super) fn degrees(rad: f64) -> String {
    fixed((rad * 180.0) / std::f64::consts::PI, 4)
}

/// Degrees brought into [0, 360) with four decimals.
pub(super) fn turn(deg: f64) -> String {
    fixed(((deg % 360.0) + 360.0) % 360.0, 4)
}

/// A route's measures (docs/adr/0224 §6), read-only (the vertex table
/// writes them): a line's `M (başlangıç)` and `M (bitiş)`, a polyline's `M`
/// from its first measured vertex to its last, with a note when some
/// vertices have none; nothing for an object without a measure. The
/// numbers are the route's own, with the project's length decimals.
pub(super) fn measure_rows(e: &Entity, f: &Format) -> Vec<Row> {
    let t = |m: f64| fixed(m, f.length_decimals);
    let shown = |m: Option<f64>| m.map_or_else(|| "ölçü yok".to_owned(), t);
    match e {
        Entity::Line(l) if l.ma.is_some() || l.mb.is_some() => vec![
            Row::figure("M (başlangıç)", shown(l.ma)),
            Row::figure("M (bitiş)", shown(l.mb)),
        ],
        Entity::Polyline(p) => {
            let own = p.ms.clone().unwrap_or_else(|| vec![None; p.pts.len()]);
            let all: Vec<Option<f64>> = own
                .into_iter()
                .chain(
                    p.parts
                        .iter()
                        .flatten()
                        .flat_map(|q| q.ms.clone().unwrap_or_else(|| vec![None; q.pts.len()])),
                )
                .collect();
            let ms: Vec<f64> = all.iter().flatten().copied().collect();
            let (Some(first), Some(last)) = (ms.first(), ms.last()) else {
                return Vec::new();
            };
            let mut rows = vec![Row::figure("M", format!("{} → {}", t(*first), t(*last)))];
            if ms.len() < all.len() {
                rows.push(Row::note("(bazı köşeler ölçüsüz)"));
            }
            rows
        }
        _ => Vec::new(),
    }
}

pub(super) fn yes_no(on: bool) -> &'static str {
    if on { "Evet" } else { "Hayır" }
}

/// A polyline's one width for every edge, 0 without widths; none when its edges' differ
/// (docs/adr/0258 §2).
pub(super) fn constant_width(line: &kentos_commands::PathEntity) -> Option<f64> {
    let Some(widths) = &line.widths else {
        return Some(0.0);
    };
    let n = line.pts.len();
    let edges = if line.closed { n } else { n.saturating_sub(1) };
    let first = widths.first()?[0];
    widths
        .get(..edges)?
        .iter()
        .all(|[a, b]| *a == first && *b == first)
        .then_some(first)
}

/// `3B uzunluk` of a line or a polyline, `3B çevre` of an area, when every
/// vertex has an elevation (docs/adr/0142): the length in space beside the
/// plan one, which stays the measure of record.
pub(super) fn space_length(e: &Entity, f: &Format) -> Option<Row> {
    let (label, length) = elevation::space_length(e)?;
    Some(Row::figure(label, f.length_bare(length)).unit(f.length_unit_label()))
}

/// The “Bu değer nereden geliyor?” rows (docs/adr/1100 §5): each part's value and the level it comes from, then
/// quiet lines for the levels under it (layer, standard, block), the viewports that draw it otherwise and the reach
/// of each reset, read before anything is reset.
pub(super) fn origin_rows(
    parts: &[kentos_native_application::appearance_origin::Explained],
) -> Vec<Row> {
    let mut rows = Vec::new();
    // A theme's colour by its name, not its key (docs/adr/9366): `ink` reads Çizim rengi (tema).
    let shown =
        |v: &str| crate::view::theme_color_words(v).map_or_else(|| v.to_owned(), str::to_owned);
    for p in parts {
        rows.push(Row::text(
            p.label,
            format!("{} · {}", shown(&p.value), p.origin.label()),
        ));
        for link in p.chain.iter().filter(|l| !l.wins && l.value != "—") {
            rows.push(Row::note(&format!(
                "{}: {} · {}",
                link.origin.label(),
                shown(&link.value),
                link.note
            )));
        }
        for v in &p.viewports {
            let mut row = Row::note(&format!("Pencerede başka: {v}"));
            row.warn = true;
            rows.push(row);
        }
        for v in &p.printed {
            rows.push(Row::note(&format!("Baskıda: {v}")));
        }
        for r in &p.resets {
            rows.push(Row::note(&format!(
                "Sıfırla → {} · {} ({})",
                r.after, r.scope, r.count
            )));
        }
    }
    rows
}

/// One object's sections: Genel, Geometri, an insert's Blok öznitelikleri, and Öznitelik bilgileri when it has other attributes.
/// The rows a building element's own section starts with, in this order (docs/adr/8005, plan ADV-09): what makes it
/// the element it is, then where it stands.
pub(super) const BUILDING_MAIN: [&str; 17] = [
    "Numara",
    "Ad",
    "Tür",
    "Kalınlık",
    "Genişlik",
    "Stil",
    "Yükseklik",
    "Hiza",
    "Kat",
    "Tadilat durumu",
    // What the fire regulation and the model ask of it (docs/adr/8068, 8090), its class's basis and what the drawing
    // reads of it (docs/adr/8124); a wall's or a slab's fire stop role (docs/adr/8136).
    "Yangın dayanımı",
    "Dayanak belgesi",
    "Acil çıkış",
    "Kaçış yolu",
    "Taşıyıcı",
    "Dışarıda",
    "Yangın kesici",
];

/// A building element's own section comes first, named for it, its main rows at its top. A wall's Kalınlık, Stil,
/// Yükseklik, Hiza, Kat and Tadilat durumu were under the eight rows every object has (Tür, Katman, Renk, Çizgi kalınlığı …) and
/// further down their own section, below the joins: at 1100 × 650 and 18 px only Tür showed (plan S18). The general
/// rows follow, as they were.
pub(super) fn building_first(e: &Entity, sections: &mut Vec<Section>) {
    if !matches!(
        e,
        Entity::Wall(_)
            | Entity::Opening(_)
            | Entity::Space(_)
            | Entity::Slab(_)
            | Entity::Mass(_)
            | Entity::Stair(_)
            | Entity::Ramp(_)
            | Entity::Beam(_)
            | Entity::Railing(_)
            | Entity::Column(_)
            | Entity::Grid(_)
    ) {
        return;
    }
    let Some(i) = sections.iter().position(|s| s.id == "geometry") else {
        return;
    };
    let mut own = sections.remove(i);
    own.title = kind_title(e.kind()).into();
    // Each row with the notes under it, so a note keeps its row.
    let mut groups: Vec<Vec<Row>> = Vec::new();
    for row in std::mem::take(&mut own.rows) {
        match groups.last_mut() {
            Some(group) if row.note => group.push(row),
            _ => groups.push(vec![row]),
        }
    }
    let rank = |g: &Vec<Row>| {
        BUILDING_MAIN
            .iter()
            .position(|m| g[0].label == *m)
            .unwrap_or(BUILDING_MAIN.len())
    };
    groups.sort_by_key(rank);
    own.rows = groups.into_iter().flatten().collect();
    sections.insert(0, own);
}

/// `locked`: its layer is; the sections of an object on a locked layer are worked out as though it were not too, for
/// the rows that keep their places (`arrange::hold`).
pub(super) fn entity_sections(
    doc: &Document,
    e: &Entity,
    shown: Shown,
    locked: bool,
) -> Vec<Section> {
    let base = e.base();
    let slot = Slot(base.id);
    let layers = doc.model.layers();
    let ids = [slot];
    let edit = |editor: Editor| (!locked).then_some(editor);
    let color = Some(base.color.as_deref());
    let symbol = Some(base.symbol.as_deref());

    let mut general = vec![
        // Not Tür alone: a wall, a column, a beam and a slab have a Tür of their own, which changes.
        Row::text("Nesne türü", kind_title(e.kind())),
        Row::text(
            "Katman",
            if locked {
                format!("{} (kilitli)", layer_path(layers, &base.layer_id))
            } else {
                String::new()
            },
        )
        .editor(edit(layer_editor(doc, &ids, Some(&base.layer_id)))),
    ];
    // A record is not drawn (docs/adr/0410 §4): no colour, transparency or symbol.
    let drawn = e.has_geometry();
    if drawn {
        general.push(Row::text("Renk", color_text(color)).editor(edit(color_editor(&ids, color))));
    }
    if e.draws_lines() {
        let weight = Some(base.line_weight);
        general.push(
            Row::text("Çizgi kalınlığı", weight_text(&doc.settings().pens, weight))
                .editor(edit(weight_editor(&doc.settings().pens, &ids, weight))),
        );
        // Its own line type, its scale and transparency (docs/adr/0260).
        general.push(
            line_type_row(
                doc,
                &ids,
                Some(base.look.line_type),
                Some(base.look.line_pattern.as_deref()),
            )
            .editor_if(!locked),
        );
        general.push(line_type_scale_row(&ids, Some(base.look.line_type_scale)).editor_if(!locked));
    }
    if drawn {
        general.push(transparency_row(&ids, Some(base.look.transparency)).editor_if(!locked));
    }
    // An area's mask (docs/adr/0310 §5), where the program has masks.
    if shown.mask && matches!(e, Entity::Polygon(_)) {
        general.push(wipeout_row(&ids, Some(base.look.wipeout)).editor_if(!locked));
    }
    if drawn && takes_symbol(e) {
        general.push(
            Row::text("Sembol", symbol_text(doc, symbol)).editor(edit(symbol_editor(doc, symbol))),
        );
    }

    let (area_of, length_of) = measures(e);
    let kit = Kit {
        doc,
        slot,
        locked,
        e,
        f: Format::of(doc.settings()),
        decimals: doc.settings().area_decimals as usize,
        area_of,
        length_of,
    };
    let f = kit.f;
    let len = |label: &'static str, value: f64| kit.len(label, value);
    let metres = |label: &'static str, value: f64| kit.metres(label, value);
    let area = |m2: f64| kit.area(m2);
    // A direction as the project's type reads it: a semt, or a CAD project's angle (docs/adr/0165 §4).
    let bearing = |a: Vec2, b: Vec2| {
        Row::figure(f.direction_name(), f.direction_bare(bearing_grad(a, b)))
            .unit(f.angle_unit_label())
    };
    let number = |field: Field| kit.number(field);

    let mut geo: Vec<Row> = Vec::new();
    match e {
        Entity::Point(p) => {
            // East and north as the project's type names them (docs/adr/0165 §4).
            let (east, north) = match f.axes {
                kentos_interaction::Axes::Cad => ("X (sağa)", "Y (yukarı)"),
                kentos_interaction::Axes::Survey => ("Y (sağa)", "X (yukarı)"),
            };
            geo.push(metres(east, p.p.x).editor(number(Field::PointX(slot))));
            geo.push(metres(north, p.p.y).editor(number(Field::PointY(slot))));
            match p.parts.as_deref().filter(|ps| !ps.is_empty()) {
                // A multi-point object: how many points, and their elevations as one row (docs/adr/0174).
                Some(parts) => {
                    geo.push(Row::figure("Nokta sayısı", (parts.len() + 1).to_string()));
                    geo.extend(elevation_row(
                        "Z",
                        Elevations::of_object(e),
                        &f,
                        number(Field::Elevation(slot, Spot::All)),
                    ));
                }
                None => {
                    if let Some(z) = p.z {
                        geo.push(metres("Z", z));
                    }
                }
            }
        }
        Entity::Line(l) => {
            // Each end's elevation follows its coordinates (docs/adr/0142).
            // Each end typed as a point's coordinates are (a whole number, its unit if any).
            geo.extend([
                len("Başlangıç Y", l.a.x).editor(number(Field::Geometry(slot, Coord::StartEast))),
                len("Başlangıç X", l.a.y).editor(number(Field::Geometry(slot, Coord::StartNorth))),
            ]);
            geo.extend(elevation_row(
                "Z (başlangıç)",
                Elevations::of(&[l.za]),
                &f,
                number(Field::Elevation(slot, Spot::Start)),
            ));
            geo.extend([
                len("Bitiş Y", l.b.x).editor(number(Field::Geometry(slot, Coord::EndEast))),
                len("Bitiş X", l.b.y).editor(number(Field::Geometry(slot, Coord::EndNorth))),
            ]);
            geo.extend(elevation_row(
                "Z (bitiş)",
                Elevations::of(&[l.zb]),
                &f,
                number(Field::Elevation(slot, Spot::End)),
            ));
            geo.extend(measure_rows(e, &f));
            geo.push(metres("Uzunluk", dist(v(l.a), v(l.b))));
            geo.extend(space_length(e, &f));
            geo.push(bearing(v(l.a), v(l.b)));
        }
        Entity::Polyline(_) | Entity::Polygon(_) => geo.extend(shapes::polyline(&kit, shown)),
        // A kind in a plane: its plane's Z after its place (docs/adr/9407 decision 20).
        Entity::Circle(c) => {
            geo.extend([
                len("Merkez Y", c.c.x).editor(number(Field::Geometry(slot, Coord::CenterEast))),
                len("Merkez X", c.c.y).editor(number(Field::Geometry(slot, Coord::CenterNorth))),
            ]);
            geo.extend(kit.plane_elevation());
            geo.push(metres("Yarıçap", c.r).editor(number(Field::Geometry(slot, Coord::Radius))));
            geo.extend(area(area_of.unwrap_or(0.0)));
        }
        Entity::Arc(a) => {
            geo.extend([len("Merkez Y", a.c.x), len("Merkez X", a.c.y)]);
            geo.extend(kit.plane_elevation());
            geo.extend([
                metres("Yarıçap", a.r),
                Row::figure("Başlangıç açısı", degrees(a.a0)).unit("°"),
                Row::figure("Bitiş açısı", degrees(a.a1)).unit("°"),
                Row::figure("Yay açısı", degrees(arc_sweep(a.a0, a.a1))).unit("°"),
                metres("Yay uzunluğu", length_of.unwrap_or(0.0)),
            ]);
        }
        Entity::Ellipse(el) => {
            let a = kentos_num::hypot(el.major.x, el.major.y);
            geo.extend([len("Merkez Y", el.c.x), len("Merkez X", el.c.y)]);
            geo.extend(kit.plane_elevation());
            geo.extend([
                metres("Büyük yarı eksen", a),
                metres("Küçük yarı eksen", a * el.ratio),
                Row::figure(
                    "Eksen açısı",
                    turn(angle_deg(Vec2::new(0.0, 0.0), v(el.major))),
                )
                .unit("°"),
            ]);
            if full_ellipse(el) {
                geo.push(metres("Çevre", length_of.unwrap_or(0.0)));
                geo.extend(area(area_of.unwrap_or(0.0)));
            } else {
                let param = |rad: f64| turn((rad * 180.0) / std::f64::consts::PI);
                geo.extend([
                    Row::figure("Başlangıç parametresi", param(el.t0)).unit("°"),
                    Row::figure("Bitiş parametresi", param(el.t1)).unit("°"),
                    metres("Yay uzunluğu", length_of.unwrap_or(0.0)),
                ]);
            }
        }
        Entity::Xline(x) | Entity::Ray(x) => {
            let ray = matches!(e, Entity::Ray(_));
            let p = v(x.p);
            geo.extend([
                len(
                    if ray {
                        "Başlangıç Y"
                    } else {
                        "Geçtiği nokta Y"
                    },
                    x.p.x,
                ),
                len(
                    if ray {
                        "Başlangıç X"
                    } else {
                        "Geçtiği nokta X"
                    },
                    x.p.y,
                ),
                Row::figure("Doğrultu", turn(angle_deg(Vec2::new(0.0, 0.0), v(x.dir)))).unit("°"),
                bearing(p, Vec2::new(p.x + x.dir.x, p.y + x.dir.y)),
            ]);
        }
        // Its points' Zs together after their count (docs/adr/9407 decision 20).
        Entity::Spline(s) => {
            geo.push(Row::figure("Nokta sayısı", s.pts.len().to_string()));
            geo.extend(kit.plane_elevation());
            geo.extend([
                Row::text("Kapalı", if s.closed { "Evet" } else { "Hayır" }),
                metres("Uzunluk", length_of.unwrap_or(0.0)),
            ]);
        }
        // A wall (docs/adr/0339 §6): its width, justification, offset, style, ends, height, level and phase, each
        // written through `cad.walls.edit`; its length along its path and its body's area.
        Entity::Wall(w) => geo.extend(wall::rows(&kit, w)),
        // A grid, column, stair or ramp (docs/adr/0343 §5), a mass (docs/adr/8178): their rows below.
        Entity::Grid(_)
        | Entity::Mass(_)
        | Entity::Column(_)
        | Entity::Stair(_)
        | Entity::Ramp(_)
        | Entity::Beam(_)
        | Entity::Railing(_)
        | Entity::Tag(_)
        | Entity::ViewMark(_) => {
            geo.extend(arch::rows(doc, slot, e, locked, &f));
        }
        // A roof (docs/adr/8044 §1): what it is by its slopes, its slopes and gable ends, its eaves' and ridge's heights
        // (PAİY 40/4: the ridge at most 5.00 m over the eaves), its overhang (PAİY 42: 1.00 m), its covering, its storey.
        Entity::Roof(_) => geo.extend(roof::rows(&kit)),
        // A space (docs/adr/0342 §5): its number, name, usage, method, level, phase, height, finishes, measures and
        // boundary, each written through `cad.spaces.edit`; why it lost its walls.
        Entity::Space(sp) => geo.extend(space::rows(&kit, sp)),
        // A slab (docs/adr/0722 §6): its role, thickness, top's offset and elevation, edge and its width, material,
        // level, phase and whether Metraj sums it, each written through `cad.slabs.edit`; its area, perimeter, volume
        // and edge's length.
        Entity::Slab(sl) => geo.extend(slab::rows(&kit, sl)),
        // An opening (docs/adr/0341 §5): its form, type, width, place along its wall, side, hinge, leaves, operation,
        // swing, frame, sill, head and number, each written through `cad.openings.edit`; its wall, or why it is in none.
        Entity::Opening(o) => geo.extend(opening::rows(&kit, o)),
        // A NURBS curve (docs/adr/0259 §6): its degree, control and fit points, whether it is rational
        // and closed, its length and, closed, the area it encloses.
        Entity::Nurbs(n) => {
            geo.extend([
                Row::figure("Derece", n.degree.to_string()),
                Row::figure("Denetim noktası", n.ctrl.len().to_string()),
            ]);
            if let Some(fit) = &n.fit {
                geo.push(Row::figure("Geçiş noktası", fit.len().to_string()));
            }
            geo.extend(kit.plane_elevation());
            geo.extend([
                Row::text(
                    "Ağırlıklı",
                    if n.weights.is_some() {
                        "Evet"
                    } else {
                        "Hayır"
                    },
                ),
                Row::text("Kapalı", if n.closed { "Evet" } else { "Hayır" }),
                metres("Uzunluk", length_of.unwrap_or(0.0)),
            ]);
            if n.closed {
                geo.extend(area(kentos_interaction::enclosed(e).unwrap_or(0.0)));
            }
        }
        Entity::Dimension(_) => geo.extend(notes::dimension(&kit)),
        Entity::Hatch(h) => {
            geo.extend(hatch_rows(
                h,
                slot,
                locked,
                doc.model.settings().plot_scale,
                &f,
            ));
            geo.extend(kit.plane_elevation());
            geo.extend(scale_rows(&[e], &ids, locked));
            geo.extend(area(area_of.unwrap_or(0.0)));
        }
        Entity::Text(_) => {
            geo.extend(notes::text(&kit));
            geo.extend(kit.plane_elevation());
        }
        // Its style, size, turn and source (docs/adr/0184 §6); its cells are its editor's (a double click).
        Entity::Table(_) => geo.extend(notes::table(&kit)),
        // The block, its place, scale, turn and mirroring, through
        // `cad.entities.edit`'s properties (docs/adr/0144 §6).
        Entity::Insert(_) => geo.extend(shapes::insert(&kit)),
        // A picture's source, place, size, turn, see-through share, clip and mirror (docs/adr/0192 §4).
        Entity::Image(_) => geo.extend(shapes::image(&kit)),
        // Its file, size, bands, pixel, system, nodata and opacity (docs/adr/0204 §8).
        Entity::Raster(r) => geo.extend(raster::rows(doc, slot, r, locked, &f)),
        // Its files, points, bounds, density, system, index, look and opacity (docs/adr/0207 §9).
        Entity::PointCloud(c) => geo.extend(cloud::rows(doc, slot, c, locked, &f)),
        // A record has no geometry (docs/adr/0410): its attributes are its rows.
        Entity::Record(_) => {}
        // Its note, height, turn, arrowhead and mask, its corners and length (docs/adr/0146 §7).
        Entity::Leader(l) => {
            geo.extend(leader_rows(&[l], &ids, locked, &f));
            // Its style, arms, tips and content blocks (docs/adr/0326).
            geo.extend(multileader_rows(&doc.model, &[l], &ids, locked));
            geo.extend(scale_rows(&[e], &ids, locked));
            geo.extend(kit.plane_elevation());
            geo.push(Row::figure("Köşe sayısı", l.pts.len().to_string()));
            geo.push(metres("Uzunluk", length_of.unwrap_or(0.0)));
        }
    }

    // Where an element's values come from (docs/adr/8106 §5): its type's or its own.
    element_types::mark(doc, e, &mut geo);
    let mut sections = vec![Section {
        id: "general".into(),
        title: "Genel".into(),
        rows: general,
    }];
    // A record has no geometry (docs/adr/0410 §4): no section for it.
    if drawn {
        sections.push(Section {
            id: "geometry".into(),
            title: "Geometri".into(),
            rows: geo,
        });
    }
    // A roof's layers (docs/adr/8071 §8).
    if let Entity::Roof(r) = e {
        sections.push(roof_layers::section(&kit, &r.roof));
    }
    if drawn && doc.settings().workspace == Some(kentos_commands::Workspace::Cad) {
        if let Some(layer) = layers.get(&base.layer_id) {
            let look = kentos_commands::resolve_look(
                kentos_commands::OwnLook {
                    color: base.color.as_deref(),
                    line_weight: base.line_weight,
                    look: &base.look,
                },
                &layer.style,
                None,
            );
            let source = |from: kentos_commands::LookSource| match from {
                kentos_commands::LookSource::Own => "Nesne".to_owned(),
                kentos_commands::LookSource::Layer => {
                    format!("Katman: {}", layer_path(layers, &base.layer_id))
                }
                kentos_commands::LookSource::Block => "Blok".to_owned(),
            };
            let pattern = if let Some(name) = base.look.line_pattern.as_deref() {
                Some(name)
            } else if base.look.line_type.is_none() {
                layer.style.line_pattern.as_deref()
            } else {
                None
            };
            let type_name = pattern.map_or_else(
                || crate::ribbon_panels::line_type_text(Some(look.line_type)).to_owned(),
                str::to_owned,
            );
            let mut appearance = vec![
                Row::text("Renk", format!("{} · {}", look.color, source(look.from[0]))),
                Row::text(
                    "Saydamlık",
                    format!(
                        "%{} · {}",
                        (look.transparency * 100.0).round(),
                        if look.from[4] == kentos_commands::LookSource::Own {
                            "Nesne"
                        } else {
                            "Varsayılan"
                        }
                    ),
                ),
            ];
            if e.draws_lines() {
                appearance.insert(
                    1,
                    Row::text(
                        "Çizgi tipi",
                        format!("{type_name} · {}", source(look.from[1])),
                    ),
                );
                appearance.insert(
                    2,
                    Row::text(
                        "Çizgi kalınlığı",
                        format!(
                            "{} · {}",
                            weight_label(look.line_weight),
                            source(look.from[3])
                        ),
                    ),
                );
                appearance.push(Row::text(
                    "Çizgi tipi ölçeği",
                    format!(
                        "{} · {}",
                        plain_number(look.line_type_scale),
                        if look.from[2] == kentos_commands::LookSource::Own {
                            "Nesne"
                        } else {
                            "Varsayılan"
                        }
                    ),
                ));
            }
            sections.push(Section {
                id: "modelAppearance".into(),
                title: "Temel model görünüşü".into(),
                rows: appearance,
            });
        }
        // Where each value comes from, the standard's word on it and what a reset reaches (docs/adr/1100 §5).
        let explained = kentos_native_application::appearance_origin::explain(&doc.model, slot);
        if !explained.is_empty() {
            sections.push(Section {
                id: "valueOrigin".into(),
                title: "Bu değer nereden geliyor?".into(),
                rows: origin_rows(&explained),
            });
        }
    }
    // The kitchen run the object is part of (docs/adr/0727 §6).
    let in_run = casework::section(doc, slot, locked);
    let run_member = in_run.is_some();
    sections.extend(in_run);
    // An opening's type and its four widths (docs/adr/0772 §1, §2).
    if let Entity::Opening(o) = e {
        sections.extend(opening_types::section(doc, slot, &o.opening, &f, locked));
    }
    // A column's, beam's, slab's, roof's, railing's or stair's type (docs/adr/8106 §5).
    sections.extend(element_types::section(doc, e, locked));
    // A wall's components' and a slab's project materials (docs/adr/0785).
    sections.extend(materials::section(doc, slot, locked));
    // The room module the object is in (docs/adr/0775 §3).
    sections.extend(modules::section(doc, slot, locked));
    // The derived interior elevation the object is drawn in (docs/adr/0799 §5).
    sections.extend(elevations::section(doc, slot));
    // A section's placement or its mark: its state and Yeniden çiz (docs/adr/8042 §5).
    sections.extend(building_sections::section(doc, slot));
    // An insert's block attributes (docs/adr/0144 §7): the definition's tags in
    // its order, with what the insert shows (its value, else the default).
    let tags: Vec<(String, String)> = match e {
        Entity::Insert(i) => doc
            .model
            .block(i.block)
            .map(|b| {
                b.attributes
                    .iter()
                    .map(|a| {
                        let own = base.attrs.get(&a.tag).filter(|v| !v.is_empty());
                        let shown = own.or(a.value.as_ref()).cloned().unwrap_or_default();
                        (a.tag.clone(), shown)
                    })
                    .collect()
            })
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    // A dynamic block's parameters (docs/adr/0319 §3).
    if let Entity::Insert(i) = e {
        sections.extend(params::sections(doc, slot, i, locked));
    }
    if !tags.is_empty() {
        sections.push(Section {
            id: "blockAttrs".into(),
            title: "Blok öznitelikleri".into(),
            rows: tags
                .iter()
                .map(|(tag, value)| Row {
                    label: Cow::Owned(tag.clone()),
                    value: value.clone(),
                    numeric: looks_numeric(value),
                    unit: None,
                    editor: edit(Editor::Text(Field::Attribute(slot, tag.clone()))),
                    note: false,
                    warn: false,
                    thumb: None,
                    source: None,
                    full: None,
                    held: locked,
                })
                .collect(),
        });
    }
    // The layer's fields first, each by its kind (docs/adr/0199 §5); the keys no field names after them, as text.
    let fields = layers
        .get(&base.layer_id)
        .map(|n| n.fields.clone())
        .unwrap_or_default();
    if !fields.is_empty() {
        let mut rows = form_rows(doc.model.settings(), &base.layer_id);
        let labels = crate::features::lookup_labels(&doc.model, &base.layer_id, &fields);
        // The record's lists from other layers, chosen here as in its form (docs/adr/0404).
        let uid = doc
            .model
            .uid(slot)
            .map(|u| u.to_string())
            .unwrap_or_default();
        let lists = if locked || labels.is_empty() {
            Vec::new()
        } else {
            crate::features::record_lists(
                &doc.model,
                &base.layer_id,
                &fields,
                crate::features::ListsOf::Object(&uid),
            )
        };
        let subtypes = layers.get(&base.layer_id).and_then(|n| n.subtypes.clone());
        let groups = layers
            .get(&base.layer_id)
            .map(|n| n.contingents.clone())
            .unwrap_or_default();
        rows.extend(field_rows(
            &|name| Field::Attribute(slot, name.to_owned()),
            base,
            &fields,
            subtypes.as_ref(),
            &groups,
            locked,
            &labels,
            &lists,
        ));
        sections.push(Section {
            id: "fields".into(),
            title: "Alanlar".into(),
            rows,
        });
    }
    let survey_point = doc.settings().cad_work() == Some(kentos_commands::CadWork::Map)
        && matches!(e, Entity::Point(_));
    let others: Vec<(&String, &String)> = base
        .attrs
        .iter()
        .filter(|(key, _)| !tags.iter().any(|(tag, _)| tag == *key))
        .filter(|(key, _)| !fields.iter().any(|f| f.name == **key))
        // The point identity section owns the survey code and any attribute mirroring its name.
        .filter(|(key, value)| {
            !(survey_point
                && (key.as_str() == "Kod"
                    || (key.as_str() == "Ad"
                        && base.label.as_ref().is_none_or(|name| name == *value))))
        })
        // A run's data is its run's: its section edits it (docs/adr/0727 §5).
        .filter(|(key, _)| !(run_member && matches!(key.as_str(), "Modül" | "Tür" | "Açılma")))
        .collect();
    if !others.is_empty() {
        sections.push(Section {
            id: "attrs".into(),
            title: "Öznitelik bilgileri".into(),
            rows: others
                .into_iter()
                .map(|(key, value)| Row {
                    label: Cow::Owned(key.clone()),
                    value: value.clone(),
                    numeric: looks_numeric(value),
                    unit: None,
                    editor: edit(Editor::Text(Field::Attribute(slot, key.clone()))),
                    note: false,
                    warn: false,
                    thumb: None,
                    source: None,
                    full: None,
                    held: locked,
                })
                .collect(),
        });
    }
    building_first(e, &mut sections);
    // A CBS project's record is its values first: the fields and the other attributes above the general rows and the
    // geometry. A CAD project keeps its drawing's order.
    if doc.settings().project_type() == Some(kentos_commands::Workspace::Gis) {
        attributes_first(&mut sections);
    }
    sections
}

/// The fields and the other attributes moved to the top, in their order.
pub(super) fn attributes_first(sections: &mut Vec<Section>) {
    let (mut first, rest): (Vec<Section>, Vec<Section>) = std::mem::take(sections)
        .into_iter()
        .partition(|s| matches!(s.id.as_ref(), "fields" | "attrs"));
    first.extend(rest);
    *sections = first;
}
