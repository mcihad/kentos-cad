//! The rows of a column, a stair and a beam of Öznitelikler (arch.rs asks; plan/bakim.md BK-40).

use super::*;

/// A column's rows: its section, size, levels, type and structure.
pub(super) fn column(e: &Entity, doc: &Document, slot: Slot, locked: bool, f: &Format) -> Vec<Row> {
    let Entity::Column(c) = e else {
        return Vec::new();
    };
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
    let x = &c.column;
    // Kolon or Dikme (docs/adr/8070 §8): a post is a member, written as an IfcMember.
    let kind = if x.member.is_some() { "Dikme" } else { "Kolon" };
    let kinds = [
        ("Kolon", None),
        ("Dikme", Some(kentos_commands::Member::post())),
    ]
    .into_iter()
    .map(|(label, member)| {
        let chosen = member.is_some() == x.member.is_some();
        pick(
            label.to_owned(),
            chosen,
            set(
                slot,
                ArchChange {
                    member: Some(member),
                    ..Default::default()
                },
            ),
            None,
        )
    })
    .collect();
    out.push(Row::text("Tür", kind).editor(edit(select(kind.to_owned(), kinds))));
    if let Some(m) = &x.member {
        out.extend(member_rows(slot, m, &edit));
    }
    let shapes = ColumnShape::ALL
        .iter()
        .map(|&s| {
            pick(
                s.label().to_owned(),
                s == x.shape,
                set(
                    slot,
                    ArchChange {
                        shape: Some(s),
                        // An L takes legs half its sides until they are typed (docs/adr/0725 §3).
                        legs: (s == ColumnShape::LShape && x.legs.is_none())
                            .then(|| [x.depth() / 2.0, x.width / 2.0]),
                        ..Default::default()
                    },
                ),
                None,
            )
        })
        .collect();
    out.push(
        Row::text("Biçim", x.shape.label())
            .editor(edit(select(x.shape.label().to_owned(), shapes))),
    );
    out.push(length(
        if x.shape == ColumnShape::Round {
            "Çap"
        } else {
            "En"
        },
        x.width,
        ArchField::Width,
    ));
    if x.shape != ColumnShape::Round {
        out.push(length("Boy", x.depth(), ArchField::Depth));
    }
    // Its own height (docs/adr/8070 §8); empty: its storey's.
    out.push(
        Row::figure(
            "Yükseklik",
            x.height.map_or_else(String::new, |v| f.length_bare(v)),
        )
        .unit(f.length_unit_label())
        .editor(edit(Editor::Number(Field::Arch(
            slot,
            ArchField::OwnHeight,
        )))),
    );
    if x.height.is_none() {
        out.push(Row::note("Boş: katın yüksekliği"));
    }
    if let Some([a, b]) = x.legs {
        out.push(length("Alt kol kalınlığı", a, ArchField::LegA));
        out.push(length("Sol kol kalınlığı", b, ArchField::LegB));
    }
    if x.shape != ColumnShape::Round {
        out.push(
            Row::figure("Dönüş", fixed(x.rotation.to_degrees(), 2))
                .unit("°")
                .editor(edit(Editor::Number(Field::Arch(slot, ArchField::Turn)))),
        );
    }
    // Hiza (docs/adr/0725 §2): which point of its box its place is; its place stays, its body moves.
    let anchors = ColumnAnchor::ALL
        .iter()
        .map(|&a| {
            pick(
                a.label().to_owned(),
                a == x.anchor,
                set(
                    slot,
                    ArchChange {
                        anchor: Some(a),
                        ..Default::default()
                    },
                ),
                None,
            )
        })
        .collect();
    out.push(
        Row::text("Hiza", x.anchor.label())
            .editor(edit(select(x.anchor.label().to_owned(), anchors))),
    );
    out.push(text(
        "Kolon türü",
        x.kind.clone().unwrap_or_default(),
        ArchField::Type,
    ));
    out.push(text(
        "Etiket",
        x.tag.clone().unwrap_or_default(),
        ArchField::Tag,
    ));
    let fill = |on: bool| {
        set(
            slot,
            ArchChange {
                fill: Some(on),
                ..Default::default()
            },
        )
    };
    let shown = if x.fill { "Dolu" } else { "Boş" };
    out.push(Row::text("Dolgu", shown).editor(edit(select(
        shown.to_owned(),
        vec![
            pick("Dolu".into(), x.fill, fill(true), None),
            pick("Boş".into(), !x.fill, fill(false), None),
        ],
    ))));
    // Its material (docs/adr/8041 §2): one section with a wall's layer of the same material.
    out.push(text(
        "Malzeme",
        x.material_name().to_owned(),
        ArchField::Material,
    ));
    let tied = if x.grids.is_some() {
        x.place.clone().unwrap_or_else(|| "Bağlı".into())
    } else {
        "Bağlı değil".into()
    };
    let mut items = Vec::new();
    if x.grids.is_some() {
        items.push(pick(
            "Bağı kopar".to_owned(),
            false,
            Message::Cad(crate::cad::Event::Properties(Event::Arch(
                slot,
                ArchOperation::Detach,
            ))),
            Some("gridNumber"),
        ));
    }
    let row = Row::text("Akslar", tied.clone());
    out.push(if items.is_empty() {
        row
    } else {
        row.editor(edit(select(tied, items)))
    });
    if let Some(b) = x.broken {
        out.push(Row {
            warn: true,
            ..Row::text("Durum", b.words())
        });
    }
    out.extend(arch_rows(doc, slot, &x.arch, &edit));
    out.extend(performance_rows(doc, slot, e, locked));
    out
}

/// A stair's rows: its run, steps, widths, levels and railings.
pub(super) fn stair(e: &Entity, doc: &Document, slot: Slot, locked: bool, f: &Format) -> Vec<Row> {
    let Entity::Stair(s) = e else {
        return Vec::new();
    };
    let edit = |editor: Editor| (!locked).then_some(editor);
    let length = |label: &'static str, v: f64, which: ArchField| {
        Row::figure(label, f.length_bare(v))
            .unit(f.length_unit_label())
            .editor(edit(Editor::Number(Field::Arch(slot, which))))
    };
    let mut out = Vec::new();
    let x = &s.stair;
    // A curved stair's arc (docs/adr/0709): its walking line's radius and turn, its tread on its inner side.
    let arc = match x.pts[..] {
        [a, b] => kentos_geometry_core::geom::bulge::bulge_arc(
            kentos_geometry_core::vec2::Vec2::new(a.x, a.y),
            kentos_geometry_core::vec2::Vec2::new(b.x, b.y),
            x.bulge(),
        ),
        _ => None,
    };
    let shape = match (&arc, x.pts.len()) {
        // Going up a counter-clockwise stair one turns left.
        (Some(a), _) => format!(
            "Döner, {}° {}",
            fixed(a.sweep.abs().to_degrees(), 0),
            if a.sweep < 0.0 { "sağa" } else { "sola" }
        ),
        (None, 3) => "L".to_owned(),
        (None, 4) => "U".to_owned(),
        _ => "Düz".to_owned(),
    };
    out.push(Row::text("Biçim", shape));
    out.push(length("Genişlik", x.width, ArchField::Width));
    if let Some(a) = &arc {
        out.push(Row::figure("Yarıçap", f.length_bare(a.r)).unit(f.length_unit_label()));
    }
    out.push(
        Row::figure("Rıht sayısı", x.risers.to_string())
            .editor(edit(Editor::Number(Field::Arch(slot, ArchField::Risers)))),
    );
    out.push(length("Rıht", x.riser_height, ArchField::RiserHeight));
    out.push(length("Basamak", x.tread, ArchField::Tread));
    match &arc {
        // Measured on its walking line; shorter on its inner side, no landings (no turns).
        Some(a) => {
            out.push(
                Row::figure(
                    "İç basamak",
                    f.length_bare(x.tread * (a.r - x.width / 2.0) / a.r),
                )
                .unit(f.length_unit_label()),
            );
            // Its centre post (docs/adr/0724 §3): empty removes it.
            out.push(match x.post {
                Some(d) => length("Merkez direği", d, ArchField::Post),
                None => Row::text("Merkez direği", "Yok")
                    .editor(edit(Editor::Number(Field::Arch(slot, ArchField::Post)))),
            });
        }
        // A stair that turns (docs/adr/8045 §1): a landing at each turn, or its treads balanced either side.
        None if x.pts.len() >= 3 => {
            use kentos_geometry_core::geom::arch::{winder_treads, winders_for};
            let core = kentos_formats::arch_elements::core_stair(x);
            let kentos_geometry_core::entity::Shape::Stair { pts, stair } = &core else {
                return out;
            };
            // Balanced: the fewest winders that keep every tread 0.10 m wide at its inner side (PAİY 31/2-c).
            let fewest = winders_for(pts, stair, 0.10);
            let turn = |winders: Option<u32>| {
                set(
                    slot,
                    ArchChange {
                        winders: Some(winders),
                        landing: winders.is_some().then_some(None),
                        ..Default::default()
                    },
                )
            };
            let shown = if x.winders.is_some() {
                "Balansmanlı"
            } else {
                "Sahanlık"
            };
            let mut choices = vec![pick(
                "Sahanlık".into(),
                x.winders.is_none(),
                turn(None),
                None,
            )];
            if let Some(n) = fewest.or(x.winders.map(f64::from)) {
                choices.push(pick(
                    "Balansmanlı".into(),
                    x.winders.is_some(),
                    turn(Some(x.winders.unwrap_or(n as u32))),
                    None,
                ));
            }
            out.push(Row::text("Dönüş", shown).editor(edit(select(shown.to_owned(), choices))));
            match x.winders {
                Some(n) => {
                    out.push(
                        Row::figure("Balansman basamağı", n.to_string())
                            .editor(edit(Editor::Number(Field::Arch(slot, ArchField::Winders)))),
                    );
                    // Its narrowest tread at the inner side (PAİY 31/2-c: at least 0.10 m).
                    if let Some(narrow) = winder_treads(pts, stair)
                        .iter()
                        .map(|(_, inner, _)| *inner)
                        .reduce(f64::min)
                    {
                        out.push(
                            Row::figure("En dar iç basamak", f.length_bare(narrow))
                                .unit(f.length_unit_label()),
                        );
                    }
                }
                None => out.push(length("Sahanlık", x.landing(), ArchField::Landing)),
            }
        }
        None => out.push(length("Sahanlık", x.landing(), ArchField::Landing)),
    }
    out.push(railings_row(slot, x.railings, &edit));
    out.push(
        Row::figure(
            "Toplam yükseklik",
            f.length_bare(f64::from(x.risers) * x.riser_height),
        )
        .unit(f.length_unit_label()),
    );
    // Its rise following its level's height (docs/adr/0724 §1); a stair without a level has none to follow.
    if x.arch.level.is_some() {
        let bind = |on: bool| {
            set(
                slot,
                ArchChange {
                    height_from_level: Some(on),
                    ..Default::default()
                },
            )
        };
        let shown = if x.height_from_level {
            "Kat yüksekliği"
        } else {
            "Kendi"
        };
        out.push(Row::text("Yükseklik", shown).editor(edit(select(
            shown.to_owned(),
            vec![
                pick(
                    "Kat yüksekliği".into(),
                    x.height_from_level,
                    bind(true),
                    None,
                ),
                pick("Kendi".into(), !x.height_from_level, bind(false), None),
            ],
        ))));
    }
    out.extend(arch_rows(doc, slot, &x.arch, &edit));
    out.extend(performance_rows(doc, slot, e, locked));
    out.extend(checks(
        kentos_native_application::arch_elements::stair_warnings(&doc.model, x, ""),
    ));
    out
}

/// A beam's rows: its section, size, levels, type and structure.
pub(super) fn beam(e: &Entity, doc: &Document, slot: Slot, locked: bool, f: &Format) -> Vec<Row> {
    let Entity::Beam(b) = e else {
        return Vec::new();
    };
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
    let x = &b.beam;
    out.push(text(
        "Numara",
        x.tag.clone().unwrap_or_default(),
        ArchField::Tag,
    ));
    // Kiriş, lento ya da hatıl (docs/adr/8041 §3); Kayıt, a rail (docs/adr/8070 §8): a beam that is a member.
    let mut roles: Vec<Choice> = kentos_commands::BeamRole::ALL
        .iter()
        .map(|&r| {
            pick(
                r.label().to_owned(),
                r == x.role && x.member.is_none(),
                set(
                    slot,
                    ArchChange {
                        role: Some(r),
                        member: x.member.is_some().then_some(None),
                        ..Default::default()
                    },
                ),
                None,
            )
        })
        .collect();
    roles.push(pick(
        "Kayıt".to_owned(),
        x.member.is_some(),
        set(
            slot,
            ArchChange {
                role: (x.role != kentos_commands::BeamRole::Beam)
                    .then_some(kentos_commands::BeamRole::Beam),
                member: Some(Some(kentos_commands::Member::rail())),
                ..Default::default()
            },
        ),
        None,
    ));
    let kind = if x.member.is_some() {
        "Kayıt"
    } else {
        x.role.label()
    };
    out.push(Row::text("Tür", kind).editor(edit(select(kind.to_owned(), roles))));
    if let Some(m) = &x.member {
        out.extend(member_rows(slot, m, &edit));
    }
    out.push(length("Genişlik", x.width, ArchField::Width));
    out.push(length("Yükseklik", x.height, ArchField::BeamHeight));
    let justify = kentos_commands::WallJustify::ALL
        .iter()
        .map(|&j| {
            pick(
                j.label().to_owned(),
                j == x.justify,
                set(
                    slot,
                    ArchChange {
                        justify: Some(j),
                        ..Default::default()
                    },
                ),
                None,
            )
        })
        .collect();
    out.push(
        Row::text("Hiza", x.justify.label())
            .editor(edit(select(x.justify.label().to_owned(), justify))),
    );
    // A lintel or a bond beam sits at its height over its storey's floor; a beam hangs, its offset from its slab.
    if x.role == kentos_commands::BeamRole::Beam && x.base_offset.is_none() {
        out.push(length("Kot farkı", x.offset, ArchField::BeamOffset));
    } else {
        out.push(
            Row::figure(
                "Kattan yükseklik",
                x.base_offset.map_or_else(String::new, |v| f.length_bare(v)),
            )
            .unit(f.length_unit_label())
            .editor(edit(Editor::Number(Field::Arch(slot, ArchField::BeamBase)))),
        );
        out.push(Row::note(if x.base_offset.is_some() {
            "Alt yüzü katın döşemesinden"
        } else {
            "Boş: üst döşemeden asılır"
        }));
    }
    // A rail's rise (docs/adr/8130): a sloped member's end over its start, with its slope.
    if x.member.is_some() {
        out.push(
            Row::figure(
                "Yükselme",
                x.rise.map_or_else(String::new, |v| f.length_bare(v)),
            )
            .unit(f.length_unit_label())
            .editor(edit(Editor::Number(Field::Arch(
                slot,
                ArchField::MemberRise,
            )))),
        );
        match x.rise {
            Some(_) => out.push(Row::text(
                "Eğim",
                format!(
                    "{} (%{})",
                    f.angle(kentos_num::atan(x.grade().abs())),
                    f.percent(x.grade().abs() * 100.0)
                ),
            )),
            None => out.push(Row::note("Boş: düz; eğimli eleman iki noktadır")),
        }
    }
    if let Some(top) = doc.model.beam_top(x) {
        out.push(Row::figure("Üst kot", f.length_bare(top)).unit(f.length_unit_label()));
        out.push(Row::figure("Alt kot", f.length_bare(top - x.height)).unit(f.length_unit_label()));
    }
    out.push(text(
        "Malzeme",
        x.material_name().to_owned(),
        ArchField::Material,
    ));
    out.push(Row::figure("Uzunluk", f.length_bare(x.length())).unit(f.length_unit_label()));
    out.extend(arch_rows(doc, slot, &x.arch, &edit));
    out.extend(performance_rows(doc, slot, e, locked));
    out
}
