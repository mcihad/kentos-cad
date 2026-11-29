//! A grid's, column's, stair's and ramp's rows of docs/adr/0343 §5 in Öznitelikler: their own fields, each written
//! through `cad.arch.edit`, their level and phase, and a stair's or ramp's checks (information, never a refusal); a
//! tag's of docs/adr/0344 §5, written through `cad.tags.edit`.

use kentos_commands::{
    ArchChange, ArchInfo, ArchOperation, ArchPhase, ColumnAnchor, ColumnShape, Entity, GridBubbles,
    TagChange, TagShape,
};
use kentos_domain::Slot;
use kentos_interaction::{Format, fixed};

use super::{Choice, Editor, Row};
use crate::app::Message;
use crate::document::Document;
use crate::properties::{ArchField, Event, Field};

// The large kinds' rows, each in its own function (plan/bakim.md BK-40).
mod marks;
mod structure;

fn set(slot: Slot, c: ArchChange) -> Message {
    Message::Cad(crate::cad::Event::Properties(Event::Arch(
        slot,
        ArchOperation::Set(Box::new(c)),
    )))
}

fn pick(label: String, chosen: bool, message: Message, icon: Option<&'static str>) -> Choice {
    Choice::Pick {
        label,
        swatch: None,
        icon,
        wide: false,
        chosen,
        enabled: true,
        message,
    }
}

fn select(text: String, items: Vec<Choice>) -> Editor {
    Editor::Select {
        text,
        swatch: None,
        icon: None,
        items,
    }
}

/// A post's or a rail's rows (docs/adr/8070 §8): its IFC type, picked from IFC 4.3's list ("Dikme (POST)"), and its
/// name; a user-defined one keeps its name, else takes its old type's word.
fn member_rows(
    slot: Slot,
    m: &kentos_commands::Member,
    edit: &dyn Fn(Editor) -> Option<Editor>,
) -> Vec<Row> {
    use kentos_commands::Member;
    let shown = |t: &str| format!("{} ({t})", Member::word(t));
    let types = Member::TYPES
        .iter()
        .map(|&t| {
            let name = if t == "USERDEFINED" {
                Some(
                    m.name
                        .clone()
                        .unwrap_or_else(|| Member::word(&m.predefined).to_owned()),
                )
            } else {
                m.name.clone()
            };
            pick(
                shown(t),
                t == m.predefined,
                set(
                    slot,
                    ArchChange {
                        member: Some(Some(Member {
                            predefined: t.to_owned(),
                            name,
                        })),
                        ..Default::default()
                    },
                ),
                None,
            )
        })
        .collect();
    vec![
        Row::text("Eleman tipi", shown(&m.predefined))
            .editor(edit(select(shown(&m.predefined), types))),
        Row::text("Eleman adı", m.words())
            .editor(edit(Editor::Text(Field::Arch(slot, ArchField::MemberName)))),
    ]
}

/// Korkuluk (docs/adr/0705 §2): none, left, right or both, written by `cad.arch.edit`.
fn railings_row(
    slot: Slot,
    on: Option<kentos_commands::Railings>,
    edit: &dyn Fn(Editor) -> Option<Editor>,
) -> Row {
    let words = on.map_or("Yok", kentos_commands::Railings::words);
    let mut items = vec![pick(
        "Yok".to_owned(),
        on.is_none(),
        set(
            slot,
            ArchChange {
                railings: Some(None),
                ..Default::default()
            },
        ),
        None,
    )];
    items.extend(kentos_commands::Railings::ALL.iter().map(|&r| {
        pick(
            r.words().to_owned(),
            on == Some(r),
            set(
                slot,
                ArchChange {
                    railings: Some(Some(r)),
                    ..Default::default()
                },
            ),
            None,
        )
    }));
    Row::text("Korkuluk", words).editor(edit(select(words.to_owned(), items)))
}

/// Yangın dayanımı and its Dayanak belgesi, a door's or a stair's Acil çıkış, a roof's Kaçış yolu, a wall's or a column's
/// Taşıyıcı and Dışarıda (docs/adr/8068, 8090, 8124), written by `cad.arch.performance`: the field holds the object's own
/// class (empty takes it away); a note says the class it carries from its wall style or its type, or that none is
/// declared (missing in the model), and the basis of its own. What the model says without being told (a wall outside on
/// its storey's outline, a column of the frame carrying) is said with why, and the object's own declaration changes it.
pub(crate) fn performance_rows(doc: &Document, slot: Slot, e: &Entity, locked: bool) -> Vec<Row> {
    use kentos_native_application::arch_performance::{
        Carried, exit_of, exit_rated, external_of, external_rated, fire_rated, fire_rating_of,
        fire_stop_of, fire_stop_rated, load_bearing_of, load_bearing_rated,
    };
    if !fire_rated(e) {
        return Vec::new();
    }
    let carried = fire_rating_of(doc.settings(), e);
    let own = carried.filter(|(_, c)| *c == Carried::Own).map(|(d, _)| d);
    let mut rows = vec![
        Row::text(
            "Yangın dayanımı",
            own.map_or_else(String::new, |d| d.value.clone()),
        )
        .editor((!locked).then_some(Editor::Text(Field::Arch(slot, ArchField::FireRating)))),
    ];
    match carried {
        // Its own class's basis, typed as one line: a document's name and day; empty, the author's statement.
        Some((d, Carried::Own)) => {
            rows.push(Row::text("Dayanak belgesi", d.basis.field()).editor(
                (!locked).then_some(Editor::Text(Field::Arch(slot, ArchField::FireBasis))),
            ));
            // The field shows a document; empty, it is the author's statement, which the note says.
            if d.basis == kentos_commands::DeclaredBasis::Author {
                rows.push(Row::note(
                    "Boş: müellif beyanı. Belgeyse adı ve günü: Rapor 41 (2026-02-28).",
                ));
            }
        }
        Some((d, Carried::Type)) if matches!(e, Entity::Wall(_)) => {
            rows.push(Row::note(&format!("Duvar stilinden: {}", d.value)));
        }
        Some((d, Carried::Type)) => rows.push(Row::note(&format!("Tipinden: {}", d.value))),
        None => rows.push(Row::note(
            "Yok: modelde eksik (TS EN 13501-2: REI 120, EI 60).",
        )),
    }
    if exit_rated(e) {
        let now = exit_of(e).map(|x| x.exit);
        let words = match now {
            Some(true) => "Evet",
            Some(false) => "Hayır",
            None => "Bilinmiyor",
        };
        let items = [
            (Some(true), "Evet"),
            (Some(false), "Hayır"),
            (None, "Bilinmiyor"),
        ]
        .into_iter()
        .map(|(v, label)| {
            pick(
                label.to_owned(),
                now == v,
                Message::Cad(crate::cad::Event::Properties(Event::Exit(slot, v))),
                None,
            )
        })
        .collect();
        // A roof is an escape route (BYKHY Ek-3/B 4-a), a door or a stair an exit.
        let label = if matches!(e, Entity::Roof(_)) {
            "Kaçış yolu"
        } else {
            "Acil çıkış"
        };
        rows.push(
            Row::text(label, words).editor((!locked).then(|| select(words.to_owned(), items))),
        );
    }
    let yes_no = |v: bool| if v { "Evet" } else { "Hayır" };
    if load_bearing_rated(e) {
        let now = load_bearing_of(e).map(|x| x.bearing);
        // A column carries as the frame's unless declared (docs/adr/8124); a wall carries its style's (docs/adr/8137),
        // else it is unknown until declared.
        let read = kentos_domain::Document::bearing_reading(e);
        let style = match e {
            Entity::Wall(w) => w
                .wall
                .style
                .as_deref()
                .and_then(|id| doc.settings().wall_styles.iter().find(|s| s.id == id))
                .and_then(|s| s.load_bearing.as_ref())
                .map(|b| b.bearing),
            _ => None,
        };
        let unset = match (style, read.as_ref()) {
            (Some(v), _) => format!("Stilinden ({})", yes_no(v)),
            (None, Some(r)) => format!("Kendiliğinden ({})", yes_no(r.value)),
            (None, None) => "Bilinmiyor".to_owned(),
        };
        let words = now.map_or_else(|| unset.clone(), |v| yes_no(v).to_owned());
        let items = [
            (Some(true), "Evet".to_owned()),
            (Some(false), "Hayır".to_owned()),
            (None, unset),
        ]
        .into_iter()
        .map(|(v, label)| {
            pick(
                label,
                now == v,
                Message::Cad(crate::cad::Event::Properties(Event::LoadBearing(slot, v))),
                None,
            )
        })
        .collect();
        rows.push(
            Row::text("Taşıyıcı", &words).editor((!locked).then(|| select(words.clone(), items))),
        );
        if let Some(v) = style {
            rows.push(Row::note(match (now, v) {
                (None, true) => "Duvar stilinden: taşıyıcı.",
                (None, false) => "Duvar stilinden: taşıyıcı değil.",
                (Some(own), _) if own == v => "Beyan edildi; duvar stili de öyle.",
                (Some(_), _) => "Beyan duvar stilinin rolünü geçer.",
            }));
        }
        if let Some(r) = read {
            let read_as = if r.value {
                "taşıyıcı"
            } else {
                "taşıyıcı değil"
            };
            rows.push(Row::note(&reading_note(r.value, r.why, now, read_as)));
        }
    }
    // Dışarıda: a wall's or a slab's is changed on it; a door's or a window's is its wall's, a roof always outside.
    let uid = doc
        .model
        .uid(slot)
        .map(|u| u.to_string())
        .unwrap_or_default();
    if let Some(r) = doc.model.outside_reading(&uid, e) {
        if external_rated(e) {
            let now = external_of(e).map(|x| x.external);
            let unset = format!("Kendiliğinden ({})", yes_no(r.value));
            let words = now.map_or_else(|| unset.clone(), |v| yes_no(v).to_owned());
            let items = [
                (Some(true), "Evet".to_owned()),
                (Some(false), "Hayır".to_owned()),
                (None, unset),
            ]
            .into_iter()
            .map(|(v, label)| {
                pick(
                    label,
                    now == v,
                    Message::Cad(crate::cad::Event::Properties(Event::External(slot, v))),
                    None,
                )
            })
            .collect();
            rows.push(
                Row::text("Dışarıda", &words)
                    .editor((!locked).then(|| select(words.clone(), items))),
            );
            rows.push(Row::note(&reading_note(
                r.value,
                r.why,
                now,
                if r.value { "dışarıda" } else { "içeride" },
            )));
        } else {
            rows.push(Row::text("Dışarıda", yes_no(r.value)));
            rows.push(Row::note(&format!("Kendiliğinden: {}.", r.why)));
        }
    }
    // Yangın kesici (docs/adr/8136; BYKHY 4/pp): a wall's or a slab's declared role; Ek-3/B 10 asks EI 30 of it.
    if fire_stop_rated(e) {
        let now = fire_stop_of(e).map(|x| x.fire_stop);
        let words = match now {
            Some(true) => "Evet",
            Some(false) => "Hayır",
            None => "Bilinmiyor",
        };
        let items = [
            (Some(true), "Evet"),
            (Some(false), "Hayır"),
            (None, "Bilinmiyor"),
        ]
        .into_iter()
        .map(|(v, label)| {
            pick(
                label.to_owned(),
                now == v,
                Message::Cad(crate::cad::Event::Properties(Event::FireStop(slot, v))),
                None,
            )
        })
        .collect();
        rows.push(
            Row::text("Yangın kesici", words)
                .editor((!locked).then(|| select(words.to_owned(), items))),
        );
        if now == Some(true) {
            rows.push(Row::note("Ek-3/B 10: en az EI 30, her yüzü."));
        }
    }
    rows
}

/// The note under a reading: why the drawing reads it so; declared, whether the drawing reads it the same (`read_as`:
/// the drawing's reading in a word or two, a panel's note being two lines).
fn reading_note(read: bool, why: &str, own: Option<bool>, read_as: &str) -> String {
    match own {
        None => format!("Kendiliğinden: {why}."),
        Some(v) if v == read => "Beyan edildi; çizim de öyle okuyor.".to_owned(),
        Some(_) => format!("Beyan geçer; çizimde {read_as}."),
    }
}

/// Kat and Tadilat durumu, as a wall's and a space's.
pub(super) fn arch_rows(
    doc: &Document,
    slot: Slot,
    a: &ArchInfo,
    edit: &dyn Fn(Editor) -> Option<Editor>,
) -> Vec<Row> {
    let levels = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.levels.clone())
        .unwrap_or_default();
    let level_name = a
        .level
        .as_deref()
        .map(|id| {
            levels
                .iter()
                .find(|l| l.id == id)
                .map_or_else(|| id.to_owned(), |l| l.name.clone())
        })
        .unwrap_or_else(|| "Yok".to_owned());
    let mut items = vec![pick(
        "Yok".to_owned(),
        a.level.is_none(),
        set(
            slot,
            ArchChange {
                level: Some(None),
                ..Default::default()
            },
        ),
        None,
    )];
    items.extend(levels.iter().map(|l| {
        pick(
            l.name.clone(),
            a.level.as_deref() == Some(l.id.as_str()),
            set(
                slot,
                ArchChange {
                    level: Some(Some(l.id.clone())),
                    ..Default::default()
                },
            ),
            None,
        )
    }));
    items.push(Choice::Separator);
    items.push(Choice::Command {
        label: "Katları düzenle…",
        icon: crate::icons::from_web(Some("archSettings")),
        id: "arch.settings",
    });
    let phase = a.phase.map_or("Yok", ArchPhase::label);
    let mut phases = vec![pick(
        "Yok".to_owned(),
        a.phase.is_none(),
        set(
            slot,
            ArchChange {
                phase: Some(None),
                ..Default::default()
            },
        ),
        None,
    )];
    phases.extend(ArchPhase::ALL.iter().map(|&p| {
        pick(
            p.label().to_owned(),
            a.phase == Some(p),
            set(
                slot,
                ArchChange {
                    phase: Some(Some(p)),
                    ..Default::default()
                },
            ),
            None,
        )
    }));
    vec![
        Row::text("Kat", level_name.clone()).editor(edit(select(level_name, items))),
        Row::text("Tadilat durumu", phase).editor(edit(select(phase.to_owned(), phases))),
    ]
}

pub(super) fn separator_rows(
    doc: &Document,
    slot: Slot,
    p: &kentos_commands::PathEntity,
    locked: bool,
) -> Vec<Row> {
    let on = p.space_separator.is_some();
    let items = [true, false]
        .into_iter()
        .map(|value| {
            pick(
                (if value { "Evet" } else { "Hayır" }).into(),
                value == on,
                Message::Cad(crate::cad::Event::Properties(Event::SpaceSeparator(
                    slot, value,
                ))),
                None,
            )
        })
        .collect();
    let mut rows = vec![
        Row::text("Mahal ayırıcı", if on { "Evet" } else { "Hayır" })
            .editor((!locked).then(|| select((if on { "Evet" } else { "Hayır" }).into(), items))),
    ];
    if let Some(info) = &p.space_separator {
        rows.extend(arch_rows(doc, slot, info, &|editor| {
            (!locked).then_some(editor)
        }));
        rows.push(Row::note("Sınır kalınlığı sıfır."));
        rows.push(Row::note("Duvar metrajı yok."));
    }
    rows
}

/// The checks as rows: each a short warning and its whole words beneath as a note.
fn checks(warnings: Vec<kentos_commands::CommandWarning>) -> Vec<Row> {
    if warnings.is_empty() {
        return vec![Row::text("Denetim", "Uyuyor")];
    }
    let short = |code: &str| match code {
        "stair_short" => "Yol kısa",
        "stair_long" => "Yol uzun",
        "stair_step_rule" => "Blondel oranı dışında",
        "stair_rise_level" => "Kat yüksekliğini tutmuyor",
        "ramp_slope_mismatch" => "Eğim uymuyor",
        "ramp_no_run" => "Eğimli kol yok",
        _ => "Uyarı",
    };
    warnings
        .into_iter()
        .flat_map(|w| {
            [
                Row {
                    warn: true,
                    ..Row::text("Denetim", short(&w.code))
                },
                Row::note(&w.message),
            ]
        })
        .collect()
}

/// The rows of one grid, column, stair or ramp; editors unless its layer is locked.
pub(super) fn rows(doc: &Document, slot: Slot, e: &Entity, locked: bool, f: &Format) -> Vec<Row> {
    let edit = |editor: Editor| (!locked).then_some(editor);
    let text = |label: &'static str, v: String, which: ArchField| {
        Row::text(label, v).editor(edit(Editor::Text(Field::Arch(slot, which))))
    };
    let length = |label: &'static str, v: f64, which: ArchField| {
        Row::figure(label, f.length_bare(v))
            .unit(f.length_unit_label())
            .editor(edit(Editor::Number(Field::Arch(slot, which))))
    };
    let mut out = Vec::new();
    match e {
        Entity::Grid(g) => {
            let x = &g.grid;
            out.push(text("Etiket", x.label.clone(), ArchField::Label));
            let bubbles = GridBubbles::ALL
                .iter()
                .map(|&b| {
                    pick(
                        b.label().to_owned(),
                        b == x.bubbles,
                        set(
                            slot,
                            ArchChange {
                                bubbles: Some(b),
                                ..Default::default()
                            },
                        ),
                        None,
                    )
                })
                .collect();
            out.push(
                Row::text("Balonlar", x.bubbles.label())
                    .editor(edit(select(x.bubbles.label().to_owned(), bubbles))),
            );
            out.push(
                Row::figure("Balon çapı", fixed(x.bubble_size.unwrap_or(8.0), 1))
                    .unit("mm")
                    .editor(edit(Editor::Number(Field::Arch(
                        slot,
                        ArchField::BubbleSize,
                    )))),
            );
            // Kesik aks (docs/adr/0725 §5): its ends on paper; empty or 0 the whole grid.
            out.push(
                match x.ends {
                    Some(v) => Row::figure("Kesik uçlar", fixed(v, 1)).unit("mm"),
                    None => Row::text("Kesik uçlar", "Yok"),
                }
                .editor(edit(Editor::Number(Field::Arch(slot, ArchField::Ends)))),
            );
            if let [a, b] = x.pts.as_slice() {
                out.push(
                    Row::figure(
                        "Uzunluk",
                        f.length_bare(kentos_num::hypot(b.x - a.x, b.y - a.y)),
                    )
                    .unit(f.length_unit_label()),
                );
            }
            out.extend(arch_rows(doc, slot, &x.arch, &edit));
        }
        Entity::Column(_) => out.extend(structure::column(e, doc, slot, locked, f)),
        Entity::Stair(_) => out.extend(structure::stair(e, doc, slot, locked, f)),
        Entity::Ramp(r) => {
            let x = &r.ramp;
            out.push(length("Genişlik", x.width, ArchField::Width));
            out.push(length("Yükseklik", x.rise, ArchField::Rise));
            out.push(
                Row::figure(
                    "Eğim",
                    x.slope
                        .map_or_else(|| "Hesaplanır".to_owned(), |s| fixed(s, 2)),
                )
                .unit(if x.slope.is_some() { "%" } else { "" })
                .editor(edit(Editor::Number(Field::Arch(slot, ArchField::Slope)))),
            );
            out.push(length(
                "Başlangıç kotu",
                x.base.unwrap_or(0.0),
                ArchField::Base,
            ));
            // Its start over its level's (docs/adr/0723 §2): empty frees it, its base staying; a ramp without a level
            // has none.
            if x.arch.level.is_some() {
                out.push(match x.base_offset {
                    Some(o) => length("Kata göre", o, ArchField::BaseOffset),
                    None => Row::text("Kata göre", "Bağlı değil").editor(edit(Editor::Number(
                        Field::Arch(slot, ArchField::BaseOffset),
                    ))),
                });
            }
            out.push(length("Sahanlık", x.landing(), ArchField::Landing));
            out.push(railings_row(slot, x.railings, &edit));
            out.extend(arch_rows(doc, slot, &x.arch, &edit));
            out.extend(performance_rows(doc, slot, e, locked));
            out.extend(checks(
                kentos_native_application::arch_elements::ramp_warnings(x, ""),
            ));
        }
        // A beam (docs/adr/8041 §1): its number and sizes, how it lies on its axis, its top and underside where it
        // hangs, its material and length.
        Entity::Beam(_) => out.extend(structure::beam(e, doc, slot, locked, f)),
        // A mass (docs/adr/8178): its name, height and bottom over its storey's floor, written through `cad.arch.edit`;
        // its footprint's area, its volume, its bottom's and top's elevations, its storey.
        Entity::Mass(m) => {
            let x = &m.mass;
            out.push(text(
                "Ad",
                x.name.clone().unwrap_or_default(),
                ArchField::Label,
            ));
            out.push(length("Yükseklik", x.height, ArchField::BeamHeight));
            out.push(length("Kot farkı", x.offset, ArchField::BeamOffset));
            let ring = |r: &kentos_commands::SpaceRing| {
                let p = &r.pts;
                let n = p.len();
                ((0..n)
                    .map(|i| p[i].x * p[(i + 1) % n].y - p[(i + 1) % n].x * p[i].y)
                    .sum::<f64>()
                    / 2.0)
                    .abs()
            };
            let footprint: f64 = x
                .parts
                .iter()
                .map(|p| ring(&p.outer) - p.holes.iter().map(ring).sum::<f64>())
                .sum();
            out.push(Row::figure("Oturum alanı", f.area_bare(footprint)).unit(f.area_unit_label()));
            out.push(
                Row::figure("Hacim", kentos_num::text::comma(footprint * x.height, 2)).unit("m³"),
            );
            let levels = doc
                .model
                .settings()
                .arch
                .as_ref()
                .map(|a| a.levels.clone())
                .unwrap_or_default();
            if let Some(l) = x
                .arch
                .level
                .as_deref()
                .and_then(|id| levels.iter().find(|l| l.id == id))
            {
                let (bottom, top) = x.span(l.elevation);
                out.push(
                    Row::figure("Taban kotu", f.length_bare(bottom)).unit(f.length_unit_label()),
                );
                out.push(Row::figure("Üst kot", f.length_bare(top)).unit(f.length_unit_label()));
            }
            out.extend(arch_rows(doc, slot, &x.arch, &edit));
        }
        // A railing (docs/adr/8045 §3): its height, infill, gap, top rail and offset, how its line runs and how long it
        // is, its storey; what PAİY 38 says of its height (38/1) and gap (38/4).
        Entity::Railing(r) => {
            let x = &r.railing;
            out.push(length("Yükseklik", x.height, ArchField::BeamHeight));
            let infills = kentos_commands::RailingInfill::ALL
                .iter()
                .map(|&i| {
                    pick(
                        i.label().to_owned(),
                        i == x.infill,
                        set(
                            slot,
                            ArchChange {
                                infill: Some(i),
                                ..Default::default()
                            },
                        ),
                        None,
                    )
                })
                .collect();
            out.push(
                Row::text("Dolgu", x.infill.label())
                    .editor(edit(select(x.infill.label().to_owned(), infills))),
            );
            if let Some(gap) = x.baluster_gap() {
                out.push(length("Çubuk aralığı", gap, ArchField::RailingGap));
            }
            out.push(length("Küpeşte eni", x.width, ArchField::Width));
            out.push(length("Kot farkı", x.offset, ArchField::BeamOffset));
            out.push(Row::text(
                "Çizgisi",
                if x.closed { "Kapalı" } else { "Açık" },
            ));
            out.push(Row::figure("Uzunluk", f.length_bare(x.length())).unit(f.length_unit_label()));
            out.extend(arch_rows(doc, slot, &x.arch, &edit));
            out.extend(performance_rows(doc, slot, e, locked));
            let mut rules = Vec::new();
            if x.height < kentos_commands::RAILING_HEIGHT - 1e-9 {
                rules.push((
                    "1,10 m'den alçak",
                    "PAİY 38/1: korkuluk döşemeden en az 1,10 m yükselir.",
                ));
            }
            if x.baluster_gap()
                .is_some_and(|g| g > kentos_commands::RAILING_GAP + 1e-9)
            {
                rules.push((
                    "Aralık 0,10 m'den geniş",
                    "PAİY 38/4: boşluklardan en çok 0,10 m çaplı geçiş olur.",
                ));
            }
            if rules.is_empty() {
                out.push(Row::text("Denetim", "Uyuyor"));
            }
            for (short, long) in rules {
                out.push(Row {
                    warn: true,
                    ..Row::text("Denetim", short)
                });
                out.push(Row::note(long));
            }
        }
        Entity::Tag(_) => out.extend(marks::tag(e, doc, slot, locked)),
        Entity::ViewMark(_) => out.extend(marks::view_mark(e, doc, slot, locked)),
        _ => {}
    }
    out
}
