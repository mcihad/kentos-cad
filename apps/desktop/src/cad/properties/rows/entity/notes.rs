//! The rows of the annotation objects of Öznitelikler: a dimension, a text, a table (entity.rs asks; plan/bakim.md BK-40).

use super::*;

/// A dimension's rows: its kind's measure, its text, its offset and its style's values.
pub(super) fn dimension(kit: &Kit) -> Vec<Row> {
    let Entity::Dimension(d) = kit.e else {
        return Vec::new();
    };
    let doc = kit.doc;
    let slot = kit.slot;
    let locked = kit.locked;
    let e = kit.e;
    let f = kit.f;
    let ids = [slot];
    let edit = |editor: Editor| (!locked).then_some(editor);
    let metres = |label: &'static str, value: f64| kit.metres(label, value);
    let bearing = |a: Vec2, b: Vec2| {
        Row::figure(f.direction_name(), f.direction_bare(bearing_grad(a, b)))
            .unit(f.angle_unit_label())
    };
    let number = |field: Field| kit.number(field);
    let mut geo = Vec::new();
    let set_member = doc
        .model
        .uid(slot)
        .and_then(|uid| doc.model.dimension_set_of_item(uid));
    let style = d.style.unwrap_or(DimensionStyle::Aligned);
    // Named for the dimension: what the object is (Nesne türü) is beside it under Bilgiler.
    geo.push(Row::text(
        "Ölçü türü",
        match style {
            DimensionStyle::Aligned => "Hizalı",
            DimensionStyle::Linear => "Doğrusal",
            DimensionStyle::Angular => "Açı",
            DimensionStyle::Radius => "Yarıçap",
            DimensionStyle::Diameter => "Çap",
            DimensionStyle::Ordinate => "Koordinat",
            DimensionStyle::ArcLength => "Yay uzunluğu",
            DimensionStyle::Jogged => "Kırıklı yarıçap",
            DimensionStyle::Azimuth => "Semt",
            DimensionStyle::Slope => "Eğim",
            DimensionStyle::CenterMark => "Merkez işareti",
            DimensionStyle::CenterLine => "Eksen çizgisi",
            DimensionStyle::Elevation => "Kot",
        },
    ));
    // What it measured, by its unit (docs/adr/0147 §2).
    match dimension_layout(e) {
        Some(l) if l.unit == "angle" => geo.push(
            Row::figure(
                if style == DimensionStyle::Azimuth {
                    "Ölçülen semt"
                } else {
                    "Ölçülen açı"
                },
                f.angle_bare(l.value),
            )
            .unit(f.angle_unit_label()),
        ),
        Some(l) if l.unit == "percent" => {
            geo.push(Row::figure("Ölçülen eğim", f.percent(l.value)).unit("%"))
        }
        // docs/adr/0322: a mark's curve or axis, a level's elevation.
        Some(l) if l.unit == "none" => geo.push(metres(
            if style == DimensionStyle::CenterMark {
                "Eğrinin yarıçapı"
            } else {
                "Eksenin uzunluğu"
            },
            l.value,
        )),
        // A Kot bound to a level reads it (docs/adr/0721 §2): its value is shown only.
        Some(l) if l.unit == "level" => {
            let kot = metres("Kot", l.value);
            geo.push(if d.level.is_some() {
                kot.held_by("Kattan")
            } else {
                kot.editor(number(Field::DimensionZa(vec![slot])))
            })
        }
        Some(l) if l.unit == "coordinate" => geo.push(metres(
            if l.prefix == "Y=" {
                "Ölçülen Y"
            } else {
                "Ölçülen X"
            },
            l.value,
        )),
        Some(l) => geo.push(metres(
            match style {
                DimensionStyle::Diameter => "Ölçülen çap",
                DimensionStyle::Radius | DimensionStyle::Jogged => "Ölçülen yarıçap",
                _ => "Ölçülen uzunluk",
            },
            l.value,
        )),
        None => {}
    }
    if style == DimensionStyle::Aligned {
        geo.push(bearing(v(d.a), v(d.b)));
    }
    // An ordinate and a level have no offset; a jogged radius's is where its jog is.
    if !matches!(style, DimensionStyle::Ordinate | DimensionStyle::Elevation) {
        geo.push(
            metres(
                match style {
                    DimensionStyle::Angular => "Yay yarıçapı",
                    DimensionStyle::Radius | DimensionStyle::Diameter => "Dışa uzantı",
                    DimensionStyle::Jogged => "Kırık uzaklığı",
                    DimensionStyle::CenterMark | DimensionStyle::CenterLine => "Uzantı",
                    _ => {
                        if set_member.is_some() {
                            "Sıra uzaklığı"
                        } else {
                            "Ötelenme"
                        }
                    }
                },
                set_member
                    .and_then(|(set, index)| {
                        doc.model
                            .dimension_set_row_offset(set, set.members[index].row)
                            .ok()
                    })
                    .unwrap_or(d.offset),
            )
            .editor(number(Field::DimensionOffset(slot))),
        );
    }
    // Ölçü stili, a CAD project's (docs/adr/0183 §6).
    geo.extend(style_rows(
        doc.model.settings(),
        false,
        &[d.look.dim_style.as_ref()],
        &ids,
        locked,
    ));
    geo.extend(override_rows(&[&d.look.overrides], &ids, locked));
    geo.extend(scale_rows(&[e], &ids, locked));
    geo.extend([
        metres("Yazı yüksekliği", d.height).editor(number(Field::DimensionHeight(slot))),
        Row::text("Yazı", d.text.clone().unwrap_or_default())
            .editor(edit(Editor::Text(Field::DimensionText(slot)))),
    ]);
    // Zemin, an ordinate's axis, a slope's elevations, an arc length's radius and angle (docs/adr/0147 §7).
    let levels = doc
        .model
        .settings()
        .arch
        .as_ref()
        .map_or(&[][..], |a| a.levels.as_slice());
    let mut own = dimension::rows(&[d], &ids, locked, &f, levels);
    if set_member.is_some() {
        // Letting go is explicit for a recipe; freeing just one reference would be recreated.
        if let Some(relation) = own.iter_mut().find(|row| row.label == "İlişki") {
            relation.editor = Some(Editor::Select {
                text: relation.value.clone(),
                swatch: None,
                icon: None,
                items: vec![Choice::Action {
                    label: "Diziyi bağımsız ölçülere dönüştür",
                    icon: "dimension",
                    message: (!locked).then_some(Message::Cad(crate::cad::Event::Properties(
                        Event::DimensionSet(slot, "detach"),
                    ))),
                }],
            });
        }
        geo.extend(dimension_set::rows(doc, slot, locked));
    }
    // İlişki right under its kind: whether the dimension follows its objects (docs/adr/0249 §3).
    if let Some(i) = own.iter().position(|r| r.label == "İlişki") {
        geo.insert(1.min(geo.len()), own.remove(i));
    }
    // A Kot's Kat and Fark right under its value: the level it reads (docs/adr/0721 §2).
    if let Some(at) = geo.iter().position(|r| r.label == "Kot") {
        for (k, label) in ["Kat", "Fark"].into_iter().enumerate() {
            if let Some(i) = own.iter().position(|r| r.label == label) {
                geo.insert(at + 1 + k, own.remove(i));
            }
        }
    }
    geo.extend(own);
    geo
}

/// A text's rows: its content, height, angle, justification and style.
pub(super) fn text(kit: &Kit) -> Vec<Row> {
    let Entity::Text(t) = kit.e else {
        return Vec::new();
    };
    let doc = kit.doc;
    let slot = kit.slot;
    let locked = kit.locked;
    let e = kit.e;
    let ids = [slot];
    let edit = |editor: Editor| (!locked).then_some(editor);
    let len = |label: &'static str, value: f64| kit.len(label, value);
    let metres = |label: &'static str, value: f64| kit.metres(label, value);
    let number = |field: Field| kit.number(field);
    let mut geo = Vec::new();
    // Yazı stili, a CAD project's (docs/adr/0183 §6).
    geo.extend(style_rows(
        doc.model.settings(),
        true,
        &[t.face.text_style.as_ref()],
        &ids,
        locked,
    ));
    geo.extend(override_rows(&[&t.face.overrides], &ids, locked));
    geo.extend(scale_rows(&[e], &ids, locked));
    geo.extend([
        // A multi-line text's lines and formats are its editor's (a double click,
        // docs/adr/0182 §4): here they only show, ⏎ its breaks.
        if crate::paragraph_editor::is_paragraph(t) {
            Row::text("Metin", t.text.replace('\n', " ⏎ ")).held_by("Düzenleyicide")
        } else {
            Row::text("Metin", t.text.clone()).editor(edit(Editor::Text(Field::Text(slot))))
        },
        metres("Yükseklik", t.height).editor(number(Field::TextHeight(slot))),
        Row::figure("Açı", fixed(t.rotation, 2))
            .unit("°")
            .editor(number(Field::TextAngle(slot))),
    ]);
    // Hiza, Genişlik çarpanı and Zemin (docs/adr/0145 §6).
    geo.extend(text_rows(&[t], &ids, locked));
    // Bağlı nesne (docs/adr/0175 §4).
    geo.extend(link_rows(&doc.model, &[t], &ids, locked));
    // Alanlar (docs/adr/0325 §4).
    geo.extend(text_field_rows(&doc.model, t, slot, locked));
    // Along a curve, its curve's length (docs/adr/0196 §4).
    if let Some(path) = &t.path {
        let curve = kentos_native_application::geometry::core_curve(path);
        let p = kentos_geometry_core::Vec2::new(t.p.x, t.p.y);
        geo.push(metres("Eğri", curve.length(p, t.rotation)));
        // The curve is the text's own, taken when it was written (UR-037): said, not found out later.
        geo.push(Row::text(
            "Kaynak eğri",
            "Bağlı değil: yazının kendi kopyası".to_owned(),
        ));
    }
    geo.extend([len("Konum Y", t.p.x), len("Konum X", t.p.y)]);
    geo
}

/// A table's rows: its size, its style and its cells' source.
pub(super) fn table(kit: &Kit) -> Vec<Row> {
    let Entity::Table(t) = kit.e else {
        return Vec::new();
    };
    let doc = kit.doc;
    let slot = kit.slot;
    let locked = kit.locked;
    let ids = [slot];
    let edit = |editor: Editor| (!locked).then_some(editor);
    let len = |label: &'static str, value: f64| kit.len(label, value);
    let metres = |label: &'static str, value: f64| kit.metres(label, value);
    let number = |field: Field| kit.number(field);
    let mut geo = Vec::new();
    geo.extend(style_rows(
        doc.model.settings(),
        true,
        &[t.face.text_style.as_ref()],
        &ids,
        locked,
    ));
    geo.extend(table_style_row(doc.model.settings(), t, &ids, locked));
    geo.extend([
        Row::figure("Satır sayısı", t.rows.len().to_string()),
        Row::figure("Sütun sayısı", t.columns.len().to_string()),
        metres("Yazı yüksekliği", t.height).editor(number(Field::TextHeight(slot))),
        Row::figure("Açı", fixed(t.rotation, 2))
            .unit("°")
            .editor(number(Field::TextAngle(slot))),
        metres("Genişlik", t.columns.iter().sum()),
        metres("Derinlik", t.rows.iter().sum()),
        Row::text("Kaynak", crate::tables::source_words(t)),
        len("Konum Y", t.p.x),
        len("Konum X", t.p.y),
    ]);
    // Its plane's Z after its place (docs/adr/9407 decision 20).
    geo.extend(kit.plane_elevation());
    // A schedule's settings and file (docs/adr/0733 §5, §7).
    if let (Some(TableSource::Schedule { of, .. }), Some(uid)) = (&t.source, doc.model.uid(slot)) {
        let uid = uid.to_string();
        let items = vec![
            Choice::Action {
                label: "Çizelge ayarları…",
                icon: "settings",
                message: (!locked).then(|| {
                    Message::Cad(crate::cad::Event::Properties(Event::Schedule(
                        crate::properties::ScheduleAsk::Settings(uid.clone()),
                    )))
                }),
            },
            Choice::Action {
                label: "Dosyaya yaz…",
                icon: "tableFile",
                message: Some(Message::Cad(crate::cad::Event::Properties(
                    Event::Schedule(crate::properties::ScheduleAsk::Export(uid.clone())),
                ))),
            },
        ];
        geo.push(
            Row::text("Çizelge", of.label()).editor(edit(Editor::Select {
                text: of.label().to_owned(),
                swatch: None,
                icon: None,
                items,
            })),
        );
    }
    geo
}
