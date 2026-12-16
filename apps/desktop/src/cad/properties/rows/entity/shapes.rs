//! The rows of a polyline or polygon, a block insert and an image of Öznitelikler (entity.rs asks; plan/bakim.md BK-40).

use super::*;

/// A polyline's or a polygon's rows: its measures, widths, closing and what it separates.
pub(super) fn polyline(kit: &Kit, shown: Shown) -> Vec<Row> {
    let (Entity::Polyline(p) | Entity::Polygon(p)) = kit.e else {
        return Vec::new();
    };
    let doc = kit.doc;
    let slot = kit.slot;
    let locked = kit.locked;
    let e = kit.e;
    let f = kit.f;
    let area_of = kit.area_of;
    let length_of = kit.length_of;
    let edit = |editor: Editor| (!locked).then_some(editor);
    let metres = |label: &'static str, value: f64| kit.metres(label, value);
    let area = |m2: f64| kit.area(m2);
    let number = |field: Field| kit.number(field);
    let mut geo = Vec::new();
    let polygon = matches!(e, Entity::Polygon(_));
    if !polygon
        && ((shown.separators && doc.settings().workspace == Some(kentos_commands::Workspace::Cad))
            || p.space_separator.is_some())
    {
        geo.extend(arch::separator_rows(doc, slot, p, locked));
    }
    // A multi-part area's corners, parts and holes are every part's (docs/adr/0143).
    let parts = p.parts.as_deref().unwrap_or(&[]);
    let corners = p.pts.len() + parts.iter().map(|q| q.pts.len()).sum::<usize>();
    geo.push(Row::figure("Köşe sayısı", corners.to_string()));
    if !parts.is_empty() {
        geo.push(Row::figure("Parça sayısı", (parts.len() + 1).to_string()));
    }
    // A room separator has no height and no width: both keep their rows and say so.
    let separates = p.space_separator.is_some();
    let heights = elevation_row(
        "Z",
        Elevations::of_object(e),
        &f,
        if separates {
            None
        } else {
            number(Field::Elevation(slot, Spot::All))
        },
    );
    geo.extend(heights.into_iter().map(|row| {
        if separates && !row.note {
            row.held_by("Ayırıcıdan")
        } else {
            row
        }
    }));
    geo.extend(measure_rows(e, &f));
    geo.push(metres(
        if polygon { "Çevre" } else { "Uzunluk" },
        length_of.unwrap_or(0.0),
    ));
    geo.extend(space_length(e, &f));
    // A one-part polyline's Kapalı and Genişlik; a closed one encloses an area, shown,
    // while it has none of its own (docs/adr/0258).
    if let Entity::Polyline(line) = e
        && parts.is_empty()
    {
        let closings = Editor::Select {
            text: yes_no(line.closed).to_owned(),
            swatch: None,
            icon: None,
            items: [true, false]
                .into_iter()
                .map(|on| Choice::Pick {
                    label: yes_no(on).to_owned(),
                    swatch: None,
                    icon: None,
                    wide: false,
                    chosen: line.closed == on,
                    enabled: true,
                    message: Message::Cad(crate::cad::Event::Properties(Event::PolylineClosed(
                        vec![slot],
                        on,
                    ))),
                })
                .collect(),
        };
        geo.push(Row::text("Kapalı", yes_no(line.closed)).editor(edit(closings)));
        // Its widths where the program has a polyline's widths (docs/adr/0802).
        if shown.widths {
            let width = match constant_width(line) {
                Some(w) => metres("Genişlik", w),
                None => Row::text("Genişlik", "Değişken"),
            };
            geo.push(if separates {
                width.held_by("Ayırıcıdan")
            } else {
                width.editor(number(Field::PolylineWidth(slot)))
            });
        }
        if line.closed {
            geo.extend(area(kentos_interaction::enclosed(e).unwrap_or(0.0)));
        }
    }
    if polygon {
        // Net area: the holes (adalar) are taken out already.
        let holes = p.holes.iter().flatten().count()
            + parts
                .iter()
                .map(|q| q.holes.iter().flatten().count())
                .sum::<usize>();
        if holes > 0 {
            geo.push(Row::figure("Ada (delik)", holes.to_string()));
        }
        // A one-part boundary whose edges cross (a bow tie) bounds no area: said, not a 0 shown as one.
        let pts: Vec<kentos_geometry_core::Vec2> = p
            .pts
            .iter()
            .map(|q| kentos_geometry_core::Vec2::new(q.x, q.y))
            .collect();
        let crossings = if parts.is_empty() {
            kentos_geometry_core::geom::intersect::ring_self_crossings(&pts, p.bulges.as_deref())
                .len()
        } else {
            0
        };
        if crossings > 0 {
            geo.push(Row::text("Alan", "Hesaplanamaz"));
            geo.push(Row::note(&format!("Kenarlar {crossings} yerde kesişiyor.")));
        } else {
            geo.extend(area(area_of.unwrap_or(0.0)));
        }
    }
    geo
}

/// A block insert's rows: its block, scale, rotation and its definition's values.
pub(super) fn insert(kit: &Kit) -> Vec<Row> {
    let Entity::Insert(i) = kit.e else {
        return Vec::new();
    };
    let doc = kit.doc;
    let slot = kit.slot;
    let locked = kit.locked;
    let e = kit.e;
    let f = kit.f;
    let edit = |editor: Editor| (!locked).then_some(editor);
    let len = |label: &'static str, value: f64| kit.len(label, value);
    let number = |field: Field| kit.number(field);
    let mut geo = Vec::new();
    let name = doc
        .model
        .block(i.block)
        .map_or_else(|| "(tanımsız)".to_owned(), |b| b.name.clone());
    let blocks = Editor::Select {
        text: name.clone(),
        swatch: None,
        icon: None,
        items: doc
            .model
            .blocks()
            .iter()
            .map(|b| Choice::Pick {
                label: b.name.clone(),
                swatch: None,
                icon: None,
                wide: false,
                chosen: b.id == i.block,
                enabled: true,
                message: Message::Cad(crate::cad::Event::Properties(Event::InsertBlock(
                    slot, b.id,
                ))),
            })
            .collect(),
    };
    let yes_no = |m: bool| if m { "Evet" } else { "Hayır" };
    let mirror = Editor::Select {
        text: yes_no(i.mirror).to_owned(),
        swatch: None,
        icon: None,
        items: [true, false]
            .into_iter()
            .map(|m| Choice::Pick {
                label: yes_no(m).to_owned(),
                swatch: None,
                icon: None,
                wide: false,
                chosen: m == i.mirror,
                enabled: true,
                message: Message::Cad(crate::cad::Event::Properties(Event::InsertMirror(slot, m))),
            })
            .collect(),
    };
    // Its level (docs/adr/0733 §1): a level chosen goes to it as Kat ver writes it.
    let levels = doc
        .model
        .settings()
        .arch
        .as_ref()
        .map(|a| a.levels.clone())
        .unwrap_or_default();
    if !levels.is_empty() {
        let shown = i.arch.level.as_deref().map_or_else(
            || "Yok".to_owned(),
            |id| {
                levels
                    .iter()
                    .find(|l| l.id == id)
                    .map_or_else(|| id.to_owned(), |l| l.name.clone())
            },
        );
        let items = levels
            .iter()
            .map(|l| Choice::Pick {
                label: l.name.clone(),
                swatch: None,
                icon: None,
                wide: false,
                chosen: i.arch.level.as_deref() == Some(l.id.as_str()),
                enabled: !locked,
                message: Message::Cad(crate::cad::Event::Properties(Event::Levels(
                    vec![slot],
                    l.id.clone(),
                ))),
            })
            .collect();
        geo.push(Row::text("Kat", shown.clone()).editor(edit(Editor::Select {
            text: shown,
            swatch: None,
            icon: None,
            items,
        })));
    }
    geo.extend([
        Row::text("Blok", name).editor(edit(blocks)),
        len("Konum Y", i.p.x).editor(number(Field::InsertX(slot))),
        len("Konum X", i.p.y).editor(number(Field::InsertY(slot))),
    ]);
    // Its plane's Z after its place: its pieces' base (docs/adr/9407 decisions 19 and 20).
    geo.extend(kit.plane_elevation());
    geo.extend([
        // One factor, or its own y factor beside the x one (docs/adr/0315 §3).
        Row::figure(
            if i.y_scale.is_some() {
                "X ölçeği"
            } else {
                "Ölçek"
            },
            fixed(i.scale, 4),
        )
        .editor(number(Field::InsertScale(slot))),
        Row::figure("Y ölçeği", fixed(i.y_scale.unwrap_or(i.scale), 4))
            .editor(number(Field::InsertYScale(slot))),
        Row::figure("Dönüş", degrees(i.rotation))
            .unit("°")
            .editor(number(Field::InsertTurn(slot))),
        Row::text("Aynalı", yes_no(i.mirror)).editor(edit(mirror)),
    ]);
    let blocks = kentos_native_application::blocks::core_blocks(doc.model.blocks());
    if let Some([x0, y0, x1, y1]) =
        kentos_native_application::blocks::placed_box_in(&doc.model, &blocks, e)
    {
        geo.extend([len("Kutu eni (Y)", x1 - x0), len("Kutu boyu (X)", y1 - y0)]);
    }
    // Physical dimensions along the block's own axes; same active pieces, clip and layer gates.
    // Rotation is removed only for this read, so local dimensions and world-axis envelope stay distinct.
    if let Some(def) = doc.model.block(i.block) {
        let mut local = i.clone();
        local.p = kentos_commands::Vec2 { x: 0., y: 0. };
        local.rotation = 0.;
        if let Some([x0, y0, x1, y1]) = kentos_native_application::blocks::placed_box_in(
            &doc.model,
            &blocks,
            &Entity::Insert(local),
        ) {
            geo.push(Row::text(
                "En × boy",
                format!(
                    "{} × {} {}",
                    f.length_bare(x1 - x0),
                    f.length_bare(y1 - y0),
                    f.length_unit_label()
                ),
            ));
        }
        geo.push(Row::text(
            "Bloğun birimi",
            kentos_interaction::block_insert::unit_words(def.units),
        ));
    }
    geo
}

/// An image's rows: its file, size, place and look.
pub(super) fn image(kit: &Kit) -> Vec<Row> {
    let Entity::Image(im) = kit.e else {
        return Vec::new();
    };
    let doc = kit.doc;
    let slot = kit.slot;
    let locked = kit.locked;
    let len = |label: &'static str, value: f64| kit.len(label, value);
    let metres = |label: &'static str, value: f64| kit.metres(label, value);
    let number = |field: Field| kit.number(field);
    let mut geo = Vec::new();
    let i = &im.image;
    let (source, linked) = match (&i.asset, &i.file) {
        (Some(a), _) => (crate::pictures::asset_words(&doc.model, a), false),
        (None, Some(path)) => {
            let search = &doc.model.settings().xref_paths;
            (
                crate::pictures::file_words(path, doc.path.as_deref(), search),
                true,
            )
        }
        _ => ("—".to_owned(), false),
    };
    // Göm and Yeniden bağla… (docs/adr/0350 §1), both by `cad.images.edit`.
    let pick = |label: &str, message: Message| Choice::Pick {
        label: label.to_owned(),
        swatch: None,
        icon: None,
        wide: false,
        chosen: false,
        enabled: true,
        message,
    };
    let mut choices = Vec::new();
    if linked {
        choices.push(pick(
            "Göm",
            Message::Cad(crate::cad::Event::Properties(Event::EmbedImage(slot))),
        ));
    }
    choices.push(pick(
        "Yeniden bağla…",
        Message::Cad(crate::cad::Event::Xrefs(
            crate::xrefs_window::Event::RelinkImage(slot),
        )),
    ));
    let embed = (!locked).then(|| Editor::Select {
        text: source.clone(),
        swatch: None,
        icon: None,
        items: choices,
    });
    let yes_no = |m: bool| if m { "Evet" } else { "Hayır" };
    geo.extend([
        Row::text("Kaynak", source).editor(embed),
        len("Konum Y", i.p.x).editor(number(Field::ImageX(slot))),
        len("Konum X", i.p.y).editor(number(Field::ImageY(slot))),
    ]);
    // Its plane's Z after its place (docs/adr/9407 decision 20).
    geo.extend(kit.plane_elevation());
    geo.extend([
        metres("Genişlik", i.width).editor(number(Field::ImageWidth(slot))),
        metres("Yükseklik", i.height).editor(number(Field::ImageHeight(slot))),
        Row::figure("Dönüş", degrees(i.rotation))
            .unit("°")
            .editor(number(Field::ImageTurn(slot))),
        Row::figure(
            "Saydamlık",
            fixed((1.0 - i.opacity.unwrap_or(1.0)) * 100.0, 0),
        )
        .unit("%")
        .editor(number(Field::ImageClear(slot))),
        Row::text("Kırpma", if i.clip.is_some() { "Var" } else { "Yok" }),
        Row::text("Aynalı", yes_no(i.mirror)),
    ]);
    geo
}
