//! Proje ayarları › Birim ve ölçek (docs/adr/0626 §4, 9365): the lengths' unit and decimals, the drawing scale, the
//! areas', the angle's in the project's own terms (a CBS project's semt, a CAD project's angle from east), the preview,
//! how a point is typed, the heights; and the annotation tools' layers.

use super::*;

/// Birim ve ölçek (docs/adr/0626 §4): the lengths' unit and decimals, the drawing scale (`scale`), the areas'
/// and the angles', the preview, then the annotations' heights on paper (`heights`).
pub(super) fn units<'a>(
    s: &'a State,
    scale: Element<'a, Message>,
    heights: Element<'a, Message>,
) -> Element<'a, Message> {
    let d = &s.settings;
    let decimals = |value: u32, on: fn(u32) -> Event| {
        NumberInput::new(f64::from(value), move |v| {
            event(on(v.round().clamp(0.0, 4.0) as u32))
        })
        .range(0.0..=4.0)
        .step(1.0)
        .decimals(0)
        .width(120)
    };
    let area = Segmented::new(
        [
            Area(AreaUnit::M2),
            Area(AreaUnit::Donum),
            Area(AreaUnit::Ha),
        ],
        Area(d.area_unit),
        |a| event(Event::AreaUnit(a.0)),
    );
    let angle = Segmented::new(
        [Angle(AngleUnit::Grad), Angle(AngleUnit::Deg)],
        Angle(d.angle_unit),
        |a| event(Event::AngleUnit(a.0)),
    );
    // A local project's unit (docs/adr/0165 §2); a project with a coordinate system is in its metres.
    let local = !d.has_system();
    let unit = Segmented::new(
        [
            Unit(DrawingUnit::Mm),
            Unit(DrawingUnit::Cm),
            Unit(DrawingUnit::M),
            Unit(DrawingUnit::In),
            Unit(DrawingUnit::Ft),
        ],
        Unit(d.drawing_unit.unwrap_or_default()),
        |u| event(Event::DrawingUnit(u.0)),
    );
    let style = {
        use kentos_commands::LengthStyle as L;
        Segmented::new(
            [
                Style(L::Decimal),
                Style(L::Architectural),
                Style(L::Engineering),
                Style(L::Fractional),
            ],
            Style(d.length_style.unwrap_or(L::Decimal)),
            |s| event(Event::LengthStyle(s.0)),
        )
    };
    let f = Format::of(d);
    let preview = container(
        Column::new()
            .spacing(4)
            .push(
                text("Önizleme")
                    .font(typography::ui_strong())
                    .size(typography::body()),
            )
            .push(
                row![
                    container(label::caption("Koordinat")).width(90),
                    label::mono(f.point(kentos_render_wgpu::Vec2::new(
                        486_512.345_67,
                        4_420_118.920_61
                    )))
                ]
                .spacing(8),
            )
            .push(
                row![
                    container(label::caption("Kenar")).width(90),
                    label::mono(f.length(23.412_34))
                ]
                .spacing(8),
            )
            .push(
                row![
                    container(label::caption("Alan")).width(90),
                    label::mono(f.area(12_997.304))
                ]
                .spacing(8),
            )
            .push(
                // A CBS project's semt, a CAD project's angle from east (docs/adr/9365): as its line and its labels say.
                row![
                    container(label::caption(
                        if f.axes == kentos_interaction::Axes::Survey {
                            "Semt"
                        } else {
                            "Açı"
                        }
                    ))
                    .width(90),
                    label::mono(f.direction(132.452_137))
                ]
                .spacing(8),
            ),
    )
    .padding(10)
    .width(Fill)
    .style(style::container::bordered);
    let mut lengths = Column::new().spacing(10);
    if local {
        lengths = lengths.push(setting(
            "Çizim birimi",
            Some("Uzunluklar, koordinatlar ve alanlar bu birimle yazılır ve gösterilir; çizimin kendisi değişmez."),
            unit,
        ));
    }
    // Feet and inches (docs/adr/0262 §2): an inch or foot drawing's style, its precision a fraction's.
    let imperial = local && d.drawing_unit.is_some_and(|u| u.imperial());
    if imperial {
        lengths = lengths.push(setting(
            "Uzunluk biçimi",
            Some("Mimari 12'-6 1/2\", mühendislik 12'-6.50\", kesirli 150 1/2\"; ondalık birimin kendisiyle."),
            style,
        ));
    }
    let precision = if imperial && d.length_style.is_some() {
        Some("Kesirli biçimlerde paydanın üssü: 0 tam inç, 4 on altıda bir.")
    } else {
        Some("Koordinatlar, kenar uzunlukları ve mesafeler.")
    };
    let lengths = lengths.push(setting(
        if imperial && d.length_style.is_some() {
            "Duyarlık"
        } else {
            "Ondalık basamak"
        },
        precision,
        decimals(d.length_decimals, Event::LengthDecimals),
    ));
    // A local project in millimetres or centimetres reads its areas in the unit squared: no area unit to choose.
    let mut areas = Column::new().spacing(10);
    if f.unit == DrawingUnit::M {
        areas = areas.push(setting(
            "Alan birimi",
            Some("Parsel ve kapalı alanlarda gösterilen birim. Metrekare her zaman öznitelik panelinde de yer alır."),
            area,
        ));
    }
    let areas = areas.push(setting(
        "Ondalık basamak",
        None,
        decimals(d.area_decimals, Event::AreaDecimals),
    ));
    let column = Column::new()
        .spacing(16)
        .push(group("Uzunluk ve koordinat", lengths))
        .push(scale)
        .push(group("Alan", areas))
        .push(group(
            "Açı",
            setting("Açı birimi", Some(angle_words(&f)), angle),
        ))
        .push(preview)
        .push(Banner::info(axes_words(&f)))
        .push(heights);
    // Kalem kalınlıkları in every project (docs/adr/9369): CBS's drawing and annotation layers are weighted too.
    let column = column.push(group("Kalem kalınlıkları", super::pens::view(&s.pens)));
    if crate::catalog::effective_mode(d.workspace).id == Workspace::Cad {
        column.push(group("Araç katmanları", tool_layers(s))).into()
    } else {
        column.into()
    }
}

/// How the project's angles run, in its own terms (docs/adr/9365): a CBS project's semt from north clockwise, a CAD
/// project's angle from east anticlockwise, as its command line and labels read them.
fn angle_words(f: &Format) -> &'static str {
    match (f.axes, f.angle_unit) {
        (kentos_interaction::Axes::Survey, _) => "Semt açıları kuzeyden saat yönünde ölçülür.",
        (_, kentos_commands::AngleUnit::Grad) => {
            "Açılar doğudan (X ekseninden) saat yönünün tersine ölçülür; sağa yatay çizgi 0 g, yukarı 100 g."
        }
        (_, kentos_commands::AngleUnit::Deg) => {
            "Açılar doğudan (X ekseninden) saat yönünün tersine ölçülür; sağa yatay çizgi 0°, yukarı 90°."
        }
    }
}

/// How a point is typed in the project, its axes named as its status bar and command line name them (docs/adr/9365):
/// `Y,X` with Y east in a CBS project, `X,Y` with X east in a CAD one.
fn axes_words(f: &Format) -> String {
    format!(
        "Ondalık ayırıcı her zaman noktadır; komut satırına aynı biçimde yazılabilir ({} virgülle ayrılır: {} doğu, {} \
         kuzey; göreli {}).",
        f.pair_label(),
        f.east_label(),
        f.north_label(),
        f.relative_label()
    )
}

/// Araç katmanları (UR-003): the layer each annotation tool draws on, “Etkin katman” when none is set or the one
/// set is no longer in the drawing.
fn tool_layers(s: &State) -> Element<'_, Message> {
    use kentos_commands::AnnotationTool;
    let mut rows = Column::new().spacing(10);
    for tool in AnnotationTool::ALL {
        let current = kentos_commands::tool_layer(&s.settings.tool_layers, tool);
        let selected = current
            .and_then(|id| s.layers.iter().position(|(l, _)| l == id))
            .map_or(0, |i| i + 1);
        let choices = std::iter::once(Choice::new("Etkin katman"))
            .chain(s.layers.iter().map(|(_, path)| Choice::new(path.as_str())));
        let ids: Vec<String> = s.layers.iter().map(|(id, _)| id.clone()).collect();
        let pick = Select::new(choices, Some(selected), move |i| {
            event(Event::ToolLayer(
                tool,
                i.checked_sub(1).and_then(|i| ids.get(i).cloned()),
            ))
        });
        rows = rows.push(setting(tool.plural(), None, pick));
    }
    rows.push(label::caption(
        "Ölçü, yazı ve tarama araçları seçilen katmana çizer; katman kilitliyse araç durur ve nedenini söyler.",
    ))
    .into()
}
