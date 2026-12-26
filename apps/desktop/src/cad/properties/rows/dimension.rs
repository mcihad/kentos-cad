//! A dimension's rows of docs/adr/0147 §7 in Öznitelikler, for one dimension
//! or the dimensions of a selection: Zemin; its
//! lines' colours, weights and types and its value's colour (docs/adr/0205
//! §6); an ordinate's Koordinat (Y or X); a slope's two elevations; an arc
//! length's radius and angle, shown only. Each row is the dimensions' common
//! value, or “*DEĞİŞİK*”; a change writes them in one step “Değiştir”, those
//! that already have the value left out. On a locked layer the rows only show.

use kentos_commands::{DimensionEntity, DimensionStyle, Entity, LineType};
use kentos_domain::Slot;
use kentos_interaction::{Format, dimension_layout, dist};

use super::{Choice, Editor, Row, v};
use crate::app::Message;
use crate::properties::{DimensionOp, Event, Field, Part};
use crate::ribbon_panels::{LINE_TYPES, line_colors, weight_text};

const MIXED: &str = kentos_ui::widget::property_grid::VARIES;
/// A line's colour when its look names none: the object's.
const OBJECT_COLOR: &str = "Nesnenin rengi";
/// A line's weight when its look names none.
const HAIRLINE: &str = "Kılcal";

/// A colour's name among the line colours, else its value.
pub(crate) fn line_color_name(v: Option<&str>) -> String {
    match v {
        None => OBJECT_COLOR.to_owned(),
        Some(v) => line_colors()
            .find(|(_, c)| c.eq_ignore_ascii_case(v))
            .map_or_else(|| v.to_uppercase(), |(name, _)| name.to_owned()),
    }
}

/// A part's colour, weight and type fields of a look.
fn color_of(d: &DimensionEntity, part: Part) -> Option<&str> {
    match part {
        Part::Line => d.look.dim_line_color.as_deref(),
        Part::Ext => d.look.ext_color.as_deref(),
        Part::Value => d.look.text_color.as_deref(),
    }
}

fn weight_of(d: &DimensionEntity, part: Part) -> Option<f64> {
    match part {
        Part::Line => d.look.dim_line_weight,
        Part::Ext | Part::Value => d.look.ext_weight,
    }
}

fn type_of(d: &DimensionEntity, part: Part) -> LineType {
    match part {
        Part::Line => d.look.dim_line_type,
        Part::Ext | Part::Value => d.look.ext_line_type,
    }
    .unwrap_or(LineType::Continuous)
}

/// A line's colour row: the object's, or one of the line colours (one of
/// another program's as it is), the swatch beside it.
fn color_row(
    label: &'static str,
    part: Part,
    dims: &[&DimensionEntity],
    slots: &[Slot],
    locked: bool,
) -> Row {
    let c = common(dims, |d| color_of(d, part).map(str::to_uppercase));
    let text = c
        .as_ref()
        .map_or_else(|| MIXED.to_owned(), |c| line_color_name(c.as_deref()));
    let pick =
        |label: String, swatch: Option<String>, chosen: bool, color: Option<String>| Choice::Pick {
            label,
            swatch,
            icon: None,
            wide: false,
            chosen,
            enabled: true,
            message: Message::Cad(crate::cad::Event::Properties(Event::DimensionLineColor(
                slots.to_vec(),
                part,
                color,
            ))),
        };
    let mut items = vec![
        pick(OBJECT_COLOR.to_owned(), None, c == Some(None), None),
        Choice::Separator,
    ];
    items.extend(line_colors().map(|(name, value)| {
        pick(
            name.to_owned(),
            Some(value.to_owned()),
            c == Some(Some(value.to_uppercase())),
            Some(value.to_owned()),
        )
    }));
    let editor = Editor::Select {
        text: text.clone(),
        swatch: c.clone().flatten(),
        icon: None,
        items,
    };
    Row::text(label, text).editor((!locked).then_some(editor))
}

/// A line's weight row on paper: a hairline, or one of the drawing's
/// (another program's among them).
fn weight_row(
    label: &'static str,
    part: Part,
    dims: &[&DimensionEntity],
    slots: &[Slot],
    locked: bool,
) -> Row {
    let w = common(dims, |d| weight_of(d, part));
    let name = |w: Option<f64>| w.map_or_else(|| HAIRLINE.to_owned(), weight_text);
    let text = w.map_or_else(|| MIXED.to_owned(), name);
    // The shared list (docs/adr/9369), the one in use among them.
    let weights = crate::ribbon_panels::weights::WeightChoices::of(&[], w.flatten()).all();
    let pick = |value: Option<f64>| Choice::Pick {
        label: name(value),
        swatch: None,
        icon: None,
        wide: false,
        chosen: w == Some(value),
        enabled: true,
        message: Message::Cad(crate::cad::Event::Properties(Event::DimensionLineWeight(
            slots.to_vec(),
            part,
            value,
        ))),
    };
    let mut items = vec![pick(None), Choice::Separator];
    items.extend(weights.into_iter().map(|x| pick(Some(x))));
    let editor = Editor::Select {
        text: text.clone(),
        swatch: None,
        icon: None,
        items,
    };
    Row::text(label, text).editor((!locked).then_some(editor))
}

/// A line's type row: continuous (none) or another.
fn type_row(
    label: &'static str,
    part: Part,
    dims: &[&DimensionEntity],
    slots: &[Slot],
    locked: bool,
) -> Row {
    let t = common(dims, |d| type_of(d, part));
    let name = |t: LineType| {
        LINE_TYPES
            .iter()
            .find(|(x, _)| *x == t)
            .map_or("", |(_, l)| *l)
    };
    let text = t.map_or(MIXED, name);
    let editor = select(
        text,
        LINE_TYPES.iter().map(|(x, l)| {
            (
                *l,
                t == Some(*x),
                Event::DimensionLineType(
                    slots.to_vec(),
                    part,
                    (*x != LineType::Continuous).then_some(*x),
                ),
            )
        }),
    );
    Row::text(label, text).editor((!locked).then_some(editor))
}

/// The value every dimension has, or none when they differ (NaN never matches).
fn common<T: PartialEq>(
    dims: &[&DimensionEntity],
    of: impl Fn(&DimensionEntity) -> T,
) -> Option<T> {
    let first = of(dims[0]);
    dims[1..].iter().all(|d| of(d) == first).then_some(first)
}

/// Whether an ordinate reads the east (X): its angle 0 or none; 90 reads the north (Y).
pub(crate) fn is_east_axis(angle: Option<f64>) -> bool {
    angle.unwrap_or(0.0) == 0.0
}

fn on_off(on: bool) -> &'static str {
    if on { "Açık" } else { "Kapalı" }
}

/// A drop-down of `choices`: each one's label, whether it is the value, and its event.
fn select(text: &str, choices: impl IntoIterator<Item = (&'static str, bool, Event)>) -> Editor {
    Editor::Select {
        text: text.to_owned(),
        swatch: None,
        icon: None,
        items: choices
            .into_iter()
            .map(|(label, chosen, event)| Choice::Pick {
                label: label.to_owned(),
                swatch: None,
                icon: None,
                wide: false,
                chosen,
                enabled: true,
                message: Message::Cad(crate::cad::Event::Properties(event)),
            })
            .collect(),
    }
}

pub(super) fn rows(
    dims: &[&DimensionEntity],
    slots: &[Slot],
    locked: bool,
    f: &Format,
    levels: &[kentos_commands::ArchLevel],
) -> Vec<Row> {
    if dims.is_empty() {
        return Vec::new();
    }
    let edit = |editor: Editor| (!locked).then_some(editor);
    let mask = common(dims, |d| d.mask);
    let mask_text = mask.map_or(MIXED, on_off);
    let mut rows = vec![Row::text("Zemin", mask_text).editor(edit(select(
        mask_text,
        [true, false].map(|on| {
            (
                on_off(on),
                mask == Some(on),
                Event::DimensionMask(slots.to_vec(), on),
            )
        }),
    )))];
    // Its references first (docs/adr/0249 §3): the point methods' points follow places on objects.
    if let Some(text) = common_relation(dims) {
        let any = dims.iter().any(|d| d.refs.is_some());
        let row = Row::text("İlişki", &text);
        rows.insert(
            0,
            if any {
                row.editor(edit(select(
                    &text,
                    [("Serbest bırak", false, Event::DimensionFree(slots.to_vec()))],
                )))
            } else {
                row
            },
        );
    }
    // Its measured value, options, moved value and breaks (docs/adr/0321).
    rows.extend(option_rows(dims, slots, locked, f));
    // Its lines (docs/adr/0205 §6): the dimension line's (and its
    // arrowheads'), the extension lines', the value's colour.
    rows.extend([
        color_row("Çizgi rengi", Part::Line, dims, slots, locked),
        weight_row("Çizgi kalınlığı", Part::Line, dims, slots, locked),
        type_row("Çizgi tipi", Part::Line, dims, slots, locked),
        color_row("Uzatma rengi", Part::Ext, dims, slots, locked),
        weight_row("Uzatma kalınlığı", Part::Ext, dims, slots, locked),
        type_row("Uzatma tipi", Part::Ext, dims, slots, locked),
        color_row("Değer rengi", Part::Value, dims, slots, locked),
    ]);
    // An ordinate's axis: its east (0) or its north (90).
    if dims
        .iter()
        .all(|d| d.style == Some(DimensionStyle::Ordinate))
    {
        let (east, north) = (f.east_label(), f.north_label());
        let axis = common(dims, |d| if is_east_axis(d.angle) { east } else { north });
        let text = axis.unwrap_or(MIXED);
        rows.push(Row::text("Koordinat", text).editor(edit(select(
            text,
            [(east, 0.0), (north, 90.0)].map(|(name, angle)| {
                (
                    name,
                    axis == Some(name),
                    Event::DimensionAxis(slots.to_vec(), angle),
                )
            }),
        ))));
    }
    // A slope's two elevations, metres.
    if dims.iter().all(|d| d.style == Some(DimensionStyle::Slope)) {
        for (label, second) in [("Birinci kot", false), ("İkinci kot", true)] {
            let z = common(dims, |d| {
                if second { d.zb } else { d.za }.unwrap_or(f64::NAN)
            });
            let row = match z {
                Some(z) => Row::figure(label, f.length_bare(z)).unit(f.length_unit_label()),
                None => Row::text(label, MIXED),
            };
            let field = if second {
                Field::DimensionZb(slots.to_vec())
            } else {
                Field::DimensionZa(slots.to_vec())
            };
            rows.push(row.editor(edit(Editor::Number(field))));
        }
    }
    // A Kot's value, its level and its offset from it (docs/adr/0721 §2).
    if dims
        .iter()
        .all(|d| d.style == Some(DimensionStyle::Elevation))
    {
        rows.extend(kot_rows(dims, slots, locked, f, levels));
    }
    // An arc length's radius and the arc's angle, shown only.
    if dims
        .iter()
        .all(|d| d.style == Some(DimensionStyle::ArcLength))
    {
        let radius_of = |d: &DimensionEntity| d.c.map_or(f64::NAN, |c| dist(v(d.a), v(c)));
        let radius = common(dims, radius_of);
        // The layout's value is the arc's length: its angle is that over its radius.
        let sweep = common(dims, |d| {
            dimension_layout(&Entity::Dimension(Box::new(d.clone())))
                .map_or(f64::NAN, |l| l.value / radius_of(d))
        });
        rows.push(match radius {
            Some(r) => Row::figure("Yarıçap", f.length_bare(r)).unit(f.length_unit_label()),
            None => Row::text("Yarıçap", MIXED),
        });
        rows.push(match sweep {
            Some(s) => Row::figure("Açı", f.angle_bare(s)).unit(f.angle_unit_label()),
            None => Row::text("Açı", MIXED),
        });
    }
    rows
}

/// A Kot's rows (docs/adr/0721 §2): over several, Kot, their value (read only while bound: the level gives it; one
/// Kot's is its measured value's row); Kat ▾, the level it follows (Yok: its own value, kept as it is); Fark, its
/// offset from that level, while the Kots share one.
fn kot_rows(
    dims: &[&DimensionEntity],
    slots: &[Slot],
    locked: bool,
    f: &Format,
    levels: &[kentos_commands::ArchLevel],
) -> Vec<Row> {
    let edit = |editor: Editor| (!locked).then_some(editor);
    let bound = dims.iter().any(|d| d.level.is_some());
    let mut out = Vec::new();
    if dims.len() > 1 {
        let value = match common(dims, |d| d.za.unwrap_or(f64::NAN)) {
            Some(z) => Row::figure("Kot", f.length_bare(z)).unit(f.length_unit_label()),
            None => Row::text("Kot", MIXED),
        };
        out.push(if bound {
            value
        } else {
            value.editor(edit(Editor::Number(Field::DimensionZa(slots.to_vec()))))
        });
    }
    if levels.is_empty() && !bound {
        return out;
    }
    let id = common(dims, |d| d.level.as_ref().map(|l| l.id.clone()));
    let offset = common(dims, |d| d.level.as_ref().and_then(|l| l.offset));
    let name = |id: &str| {
        levels
            .iter()
            .find(|l| l.id == id)
            .map_or_else(|| format!("{id} (projede yok)"), |l| l.name.clone())
    };
    const OWN: &str = "Yok (kendi kotu)";
    let text = match &id {
        Some(Some(i)) => name(i),
        Some(None) => OWN.to_owned(),
        None => MIXED.to_owned(),
    };
    // A level chosen keeps the offset the Kots share.
    let kept = offset.flatten();
    let pick = |label: String, chosen: bool, level: Option<kentos_commands::DimensionLevel>| {
        Choice::Pick {
            label,
            swatch: None,
            icon: None,
            wide: false,
            chosen,
            enabled: true,
            message: Message::Cad(crate::cad::Event::Properties(Event::DimensionEdit(
                slots.to_vec(),
                DimensionOp::Level(level),
            ))),
        }
    };
    let mut items = vec![pick(OWN.to_owned(), id == Some(None), None)];
    items.extend(levels.iter().map(|l| {
        pick(
            l.name.clone(),
            id.as_ref()
                .is_some_and(|i| i.as_deref() == Some(l.id.as_str())),
            Some(kentos_commands::DimensionLevel {
                id: l.id.clone(),
                offset: kept,
            }),
        )
    }));
    out.push(Row::text("Kat", &text).editor(edit(Editor::Select {
        text,
        swatch: None,
        icon: None,
        items,
    })));
    if let Some(Some(_)) = id {
        let row = match offset {
            Some(o) => {
                Row::figure("Fark", f.length_bare(o.unwrap_or(0.0))).unit(f.length_unit_label())
            }
            None => Row::text("Fark", MIXED),
        };
        out.push(row.editor(edit(Editor::Number(Field::DimensionLevelOffset(
            slots.to_vec(),
        )))));
    }
    out
}

/// How many measured points a dimension's kind binds (docs/adr/0249 §3): two for the point methods, one for an
/// ordinate (its other point is the leader's end); none for the kinds taken from an object.
fn bindable(d: &DimensionEntity) -> usize {
    match d.style {
        None | Some(DimensionStyle::Linear | DimensionStyle::Azimuth | DimensionStyle::Slope) => 2,
        Some(DimensionStyle::Ordinate | DimensionStyle::Elevation) => 1,
        _ => 0,
    }
}

/// A dimension's İlişki: Bağlı (2/2), Kısmen bağlı (1/2), Kopuk: köşe silindi, Serbest; none for a kind that binds
/// nothing.
pub(super) fn relation(d: &DimensionEntity) -> Option<String> {
    let total = bindable(d);
    if total == 0 {
        return None;
    }
    let Some(refs) = &d.refs else {
        return Some("Serbest".into());
    };
    if let Some(why) = refs.each().find_map(|(_, r)| r.broken.as_deref()) {
        return Some(format!("Kopuk: {}", kentos_commands::broken_words(why)));
    }
    let live = refs.each().count();
    Some(if live >= total {
        format!("Bağlı ({live}/{total})")
    } else {
        format!("Kısmen bağlı ({live}/{total})")
    })
}

/// The dimensions' common İlişki, “*DEĞİŞİK*” when they differ; none when one binds nothing.
fn common_relation(dims: &[&DimensionEntity]) -> Option<String> {
    let all: Vec<String> = dims.iter().map(|d| relation(d)).collect::<Option<_>>()?;
    let first = all.first()?.clone();
    Some(if all.iter().all(|r| *r == first) {
        first
    } else {
        MIXED.to_owned()
    })
}

/// A dimension's measured value, its options, its moved value and its breaks (docs/adr/0321): Ölçülen değer (one
/// dimension), Sığdırma, Yuvarlama, Sıfırlar, Alternatif birim, Tolerans with its values, Değerin yeri, Kırmalar; each
/// change one `cad.dimensions.edit`.
fn option_rows(dims: &[&DimensionEntity], slots: &[Slot], locked: bool, f: &Format) -> Vec<Row> {
    use kentos_commands::{
        AltUnits, DecimalMark, DimensionFit, DimensionOptions, DimensionTolerance, DimensionZeros,
        ToleranceKind,
    };
    let edit = |editor: Editor| (!locked).then_some(editor);
    let mut rows = Vec::new();
    // What the geometry measures, apart from a written value (docs/adr/0321 §3).
    if let [d] = dims
        && let Some(l) = dimension_layout(&Entity::Dimension(Box::new((*d).clone())))
    {
        let measured = f.dimension_value(l.prefix, l.unit, l.value, &d.look, None);
        if l.unit == "none" {
            return rows;
        }
        rows.push(Row::text("Gerçek ölçü", measured));
        if d.text
            .as_deref()
            .is_some_and(|t| !t.is_empty() && !t.contains("<>"))
        {
            rows.push(Row::text("Yazı durumu", "Elle değiştirilmiş"));
        }
    }
    let options = common(dims, |d| {
        d.look.options.as_deref().cloned().unwrap_or_default()
    });
    let Some(o) = options else {
        rows.push(Row::text("Ölçü seçenekleri", MIXED));
        return rows;
    };
    let with = |change: &dyn Fn(&mut DimensionOptions)| {
        let mut next = o.clone();
        change(&mut next);
        Event::DimensionEdit(
            slots.to_vec(),
            DimensionOp::Options((!next.is_empty()).then_some(next)),
        )
    };
    let fit_name = |fit: Option<DimensionFit>| match fit {
        None => "İçeride",
        Some(DimensionFit::Auto) => "Otomatik",
        Some(DimensionFit::Outside) => "Dışarıda",
    };
    let fits = [None, Some(DimensionFit::Auto), Some(DimensionFit::Outside)];
    rows.push(Row::text("Sığdırma", fit_name(o.fit)).editor(edit(select(
        fit_name(o.fit),
        fits.map(|fit| (fit_name(fit), o.fit == fit, with(&|n| n.fit = fit))),
    ))));
    rows.push(
        match o.round {
            Some(r) => Row::figure("Yuvarlama", f.length_bare(r)).unit(f.length_unit_label()),
            None => Row::text("Yuvarlama", "Yok"),
        }
        .editor(edit(Editor::Number(Field::DimensionRound(slots.to_vec())))),
    );
    let zeros_name = |z: Option<DimensionZeros>| match z {
        None => "Göster",
        Some(DimensionZeros::Trailing) => "Sondakileri bastır",
        Some(DimensionZeros::Leading) => "Baştakini bastır",
        Some(DimensionZeros::Both) => "İkisini bastır",
    };
    let zeros = [
        None,
        Some(DimensionZeros::Trailing),
        Some(DimensionZeros::Leading),
        Some(DimensionZeros::Both),
    ];
    rows.push(
        Row::text("Sıfırlar", zeros_name(o.zeros)).editor(edit(select(
            zeros_name(o.zeros),
            zeros.map(|z| (zeros_name(z), o.zeros == z, with(&|n| n.zeros = z))),
        ))),
    );
    // How the value's decimals are written (docs/adr/9517).
    let mark_name = |m: Option<DecimalMark>| match m {
        None => "Nokta",
        Some(DecimalMark::Comma) => "Virgül",
    };
    rows.push(
        Row::text("Ondalık işareti", mark_name(o.decimal_mark)).editor(edit(select(
            mark_name(o.decimal_mark),
            [None, Some(DecimalMark::Comma)].map(|m| {
                (
                    mark_name(m),
                    o.decimal_mark == m,
                    with(&|n| n.decimal_mark = m),
                )
            }),
        ))),
    );
    if dims
        .iter()
        .all(|d| d.style == Some(DimensionStyle::Angular))
    {
        const PLACES: [&str; 9] = ["0", "1", "2", "3", "4", "5", "6", "7", "8"];
        let places_name = |d: Option<u32>| {
            d.map_or("Otomatik", |d| {
                PLACES.get(d as usize).copied().unwrap_or(MIXED)
            })
        };
        let places = std::iter::once(None).chain((0..PLACES.len() as u32).map(Some));
        rows.push(
            Row::text("Açı basamağı", places_name(o.angle_decimals)).editor(edit(select(
                places_name(o.angle_decimals),
                places.map(|d| {
                    (
                        places_name(d),
                        o.angle_decimals == d,
                        with(&|n| n.angle_decimals = d),
                    )
                }),
            ))),
        );
    }
    let alt_name = |a: Option<AltUnits>| a.map_or("Yok", |a| a.unit.mark());
    let alts = [
        None,
        Some(kentos_commands::DrawingUnit::Mm),
        Some(kentos_commands::DrawingUnit::Cm),
        Some(kentos_commands::DrawingUnit::M),
        Some(kentos_commands::DrawingUnit::In),
        Some(kentos_commands::DrawingUnit::Ft),
    ];
    rows.push(
        Row::text("Alternatif birim", alt_name(o.alt)).editor(edit(select(
            alt_name(o.alt),
            alts.map(|u| {
                let a = u.map(|unit| AltUnits {
                    unit,
                    decimals: o.alt.and_then(|a| a.decimals),
                });
                (
                    u.map_or("Yok", |u| u.mark()),
                    o.alt.map(|a| a.unit) == u,
                    with(&|n| n.alt = a),
                )
            }),
        ))),
    );
    let kind_name = |k: Option<ToleranceKind>| match k {
        None => "Yok",
        Some(ToleranceKind::Symmetric) => "Simetrik (±)",
        Some(ToleranceKind::Deviation) => "Sapma (+ −)",
        Some(ToleranceKind::Limits) => "Sınırlar",
    };
    let kind = o.tolerance.map(|t| t.kind);
    let kinds = [
        None,
        Some(ToleranceKind::Symmetric),
        Some(ToleranceKind::Deviation),
        Some(ToleranceKind::Limits),
    ];
    rows.push(Row::text("Tolerans", kind_name(kind)).editor(edit(select(
        kind_name(kind),
        kinds.map(|k| {
            let t = k.map(|kind| DimensionTolerance {
                kind,
                upper: o.tolerance.map_or(0.0, |t| t.upper),
                lower: (kind != ToleranceKind::Symmetric)
                    .then(|| o.tolerance.and_then(|t| t.lower).unwrap_or(0.0)),
                decimals: o.tolerance.and_then(|t| t.decimals),
            });
            (kind_name(k), kind == k, with(&|n| n.tolerance = t))
        }),
    ))));
    if let Some(t) = o.tolerance {
        rows.push(
            Row::figure("Üst sapma", f.length_bare(t.upper))
                .unit(f.length_unit_label())
                .editor(edit(Editor::Number(Field::DimensionTolerance(
                    slots.to_vec(),
                    true,
                )))),
        );
        if t.kind != ToleranceKind::Symmetric {
            rows.push(
                Row::figure("Alt sapma", f.length_bare(t.lower.unwrap_or(0.0)))
                    .unit(f.length_unit_label())
                    .editor(edit(Editor::Number(Field::DimensionTolerance(
                        slots.to_vec(),
                        false,
                    )))),
            );
        }
    }
    let moved = dims.iter().any(|d| d.text_shift.is_some());
    let place = if moved { "Taşınmış" } else { "Yerinde" };
    let row = Row::text("Değerin yeri", place);
    rows.push(if moved && slots.len() == 1 {
        row.editor(edit(select(
            place,
            [(
                "Yerine döndür",
                false,
                Event::DimensionEdit(slots.to_vec(), DimensionOp::Home),
            )],
        )))
    } else {
        row
    });
    let breaks: usize = dims.iter().map(|d| d.breaks.len()).sum();
    let text = if breaks == 0 {
        "Yok".to_owned()
    } else {
        format!("{breaks} kırma")
    };
    let row = Row::text("Kırmalar", &text);
    rows.push(if breaks > 0 {
        row.editor(edit(select(
            &text,
            [(
                "Kırmayı kaldır",
                false,
                Event::DimensionEdit(slots.to_vec(), DimensionOp::Unbreak),
            )],
        )))
    } else {
        row
    });
    rows
}
