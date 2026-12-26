//! A drawing as a DXF file (docs/adr/0252): the objects by layer in the
//! tree's order and the writer's input as the desktop's DXF dışa aktar
//! builds it — layers with their groups, a dimension without its own text
//! with the value its look writes, the blocks the objects place, a local
//! project's unit, the project's text and dimension styles — so a script, an
//! agent and the window write the same file (`kentos_formats::dxf::write`).

use std::collections::BTreeMap;

use kentos_commands::{AngleUnit, DxfWriteInput, DxfWriteLayer, Entity, LayerNodeType};
use kentos_domain::Document;
use kentos_native_application::cad_layouts::SheetItems;
use kentos_project::format::Format;

/// Shared wording for the desktop's preview and the native export report.
pub const DXF_SPACE_CHOICES_WARNING: &str = "Mahal ad/kullanım listeleri ve kat numara önekleri DXF'e yazılmaz; yeniden açıldığında öneri olarak gelmez. Bu proje tercihlerini Kaydet'in yazdığı DWG ve DXF dosyaları korur.";

/// Objects by layer: the tree's order, then layers the tree does not have
/// (their objects go to DXF layer 0), empty ones left out.
pub fn by_layer<'a>(
    doc: &Document,
    objects: impl IntoIterator<Item = &'a Entity>,
) -> Vec<(String, Vec<&'a Entity>)> {
    let mut out: Vec<(String, Vec<&Entity>)> = doc
        .layers()
        .leaves()
        .iter()
        .map(|l| (l.id.clone(), Vec::new()))
        .collect();
    let mut at: BTreeMap<String, usize> = out
        .iter()
        .enumerate()
        .map(|(i, (id, _))| (id.clone(), i))
        .collect();
    for e in objects {
        let id = &e.base().layer_id;
        match at.get(id) {
            Some(&i) => out[i].1.push(e),
            None => {
                at.insert(id.clone(), out.len());
                out.push((id.clone(), vec![e]));
            }
        }
    }
    out.retain(|(_, list)| !list.is_empty());
    out
}

/// A layer as the writer receives it (the groups above it, outermost first).
fn write_layer(doc: &Document, id: &str) -> Option<DxfWriteLayer> {
    let layers = doc.layers();
    let l = layers.get(id)?;
    if l.kind != LayerNodeType::Layer {
        return None;
    }
    let mut path = Vec::new();
    let mut up = layers.parent(id);
    while let Some(group) = up {
        path.insert(0, group.name.clone());
        up = layers.parent(&group.id);
    }
    Some(DxfWriteLayer {
        line_pattern: l.style.line_pattern.clone(),
        plot: (!layers.printed(id)).then_some(false),
        frozen: layers.is_frozen(id).then_some(true),
        id: id.to_owned(),
        name: l.name.clone(),
        path,
        color: l.style.color.clone(),
        visible: layers.is_on(id),
        locked: layers.is_locked(id),
        line_type: l.style.line_type,
        line_weight: l.style.line_weight,
        line_weight_default: l.style.default_weight(),
        transparency: l.style.transparency,
        description: l.description.clone(),
        viewport_frozen: viewport_frozen(doc, id).then_some(true),
    })
}

/// Whether the layer or a group above it starts frozen in a new viewport (docs/adr/9507 §7).
fn viewport_frozen(doc: &Document, id: &str) -> bool {
    let layers = doc.layers();
    let mut at = layers.get(id);
    while let Some(n) = at {
        if n.viewport_frozen == Some(true) {
            return true;
        }
        at = layers.parent(&n.id);
    }
    false
}

/// Every layer of the drawing, empty ones too, in the tree's order: a saved drawing's (docs/adr/9507 §1).
pub(crate) fn every_layer(doc: &Document) -> Vec<DxfWriteLayer> {
    doc.layers()
        .leaves()
        .iter()
        .filter_map(|l| write_layer(doc, &l.id))
        .collect()
}

/// What a DWG before 2004 does not hold of `doc`'s masked texts: its MTEXT has no background (docs/adr/9503).
pub(crate) fn mask_loss(
    doc: &Document,
    version: kentos_commands::DwgVersion,
) -> Option<kentos_commands::ReportItem> {
    use kentos_commands::DwgVersion::{AC1014, AC1015};
    let masked = || {
        doc.entities()
            .filter(|e| matches!(e, Entity::Text(t) if t.mask))
            .count()
    };
    let count = matches!(version, AC1014 | AC1015).then(masked)?;
    (count > 0).then(|| kentos_commands::ReportItem {
        severity: Some(kentos_commands::ReportSeverity::Warning),
        details: Vec::new(),
        what: "Yazı zemini".into(),
        count: u32::try_from(count).unwrap_or(u32::MAX),
        reason: "DWG 2000 ve öncesi yazının zeminini taşımaz; başka programlar zeminsiz gösterir. DWG 2004 ya da sonrasını seçin.".into(),
        lines: Vec::new(),
    })
}

/// The whole drawing as Kaydet writes it (docs/adr/9510): every layer, the ones without objects too, and which item
/// each object of its sheets is.
pub fn whole_input(doc: &Document) -> (DxfWriteInput, Vec<SheetItems>) {
    let (mut input, sheets) = named_input(doc, &by_layer(doc, doc.entities()));
    input.layers = every_layer(doc);
    // What DXF cannot say of a polyline is said in the report; the KentOS document keeps it.
    input.allow_polyline_loss = true;
    (input, sheets)
}

/// The writer's input for `chosen` (from [`by_layer`]).
pub fn dxf_input(doc: &Document, chosen: &[(String, Vec<&Entity>)]) -> DxfWriteInput {
    named_input(doc, chosen).0
}

fn named_input(
    doc: &Document,
    chosen: &[(String, Vec<&Entity>)],
) -> (DxfWriteInput, Vec<SheetItems>) {
    // Design options (docs/adr/0788 §5): DXF gets the drawing as it shows, the main model and each set's primary;
    // the other options are not written and are said.
    let option_out = doc.option_out();
    let mut entities: Vec<Entity> = chosen
        .iter()
        .flat_map(|(_, list)| list.iter().map(|e| (*e).clone()))
        .collect();
    let before_options = entities.len();
    entities.retain(|e| !option_out.contains(&kentos_domain::Slot(e.base().id)));
    let left_out_options = before_options - entities.len();
    // The tadilat görünümü (docs/adr/8039 §4), as design options: DXF gets the drawing as it shows. What the view hides
    // is not written and is said; an opening not written cuts no wall, a wall not written joins none, so the walls are
    // as that state stands. Tümü writes everything, each object on its state's layer.
    let view = doc
        .settings()
        .arch
        .as_ref()
        .and_then(|a| a.phase_view)
        .unwrap_or_default();
    let phase_hidden: std::collections::HashSet<u32> = if view == kentos_commands::PhaseView::All {
        std::collections::HashSet::new()
    } else {
        let by_uid = |u: &str| {
            kentos_domain::Uuid::parse_str(u)
                .ok()
                .and_then(|u| doc.slot_of(u))
                .and_then(|s| doc.get(s))
        };
        doc.entities()
            .filter(|e| e.look_in(view, by_uid) == kentos_commands::PhaseLook::Hidden)
            .map(|e| e.base().id)
            .collect()
    };
    let before_phase = entities.len();
    entities.retain(|e| !phase_hidden.contains(&e.base().id));
    let left_out_phase = before_phase - entities.len();
    // The document's draw order crosses layer boundaries. Grouping is only
    // for the layer chooser, never a reason to repaint one whole layer on top.
    let order: std::collections::HashMap<_, _> = doc
        .entities()
        .enumerate()
        .map(|(i, e)| (e.base().id, i))
        .collect();
    entities.sort_by_key(|e| order.get(&e.base().id).copied().unwrap_or(usize::MAX));
    // A dynamic block's inserts as the plain blocks they draw (docs/adr/0319 §5): DXF has no place for KentOS's
    // parameters and actions.
    let (mut blocks, mut notes) =
        kentos_native_application::block_variants::plain_for_export(doc.blocks(), &mut entities);
    // Tile hatches (docs/adr/9388): DXF's hatch holds line families only; an SVG's tiles go as a block's inserts, an\n    // image's as the boundary alone, said.
    notes.extend(kentos_native_application::hatch_tiles_export::for_export(
        doc,
        &mut entities,
        &mut blocks,
    ));
    let chosen_slots: std::collections::HashSet<_> = entities.iter().map(|e| e.base().id).collect();
    let recipe_count = doc
        .dimension_sets()
        .iter()
        .filter(|set| {
            set.members.iter().any(|member| {
                doc.slot_of(kentos_domain::Uuid::from_bytes(member.uid.0))
                    .is_some_and(|slot| chosen_slots.contains(&slot.0))
            })
        })
        .count();
    if recipe_count > 0 {
        notes.push(kentos_commands::ReportItem {
            severity: Some(kentos_commands::ReportSeverity::Warning), details: Vec::new(),
            what: "İlişkili duvar ölçü grubu".into(),
            count: u32::try_from(recipe_count).unwrap_or(u32::MAX),
            reason: "Ölçülerin mevcut geometrisi yazıldı; duvar ölçü grubunun kaynak tarifi ve otomatik üye ekleme/kaldırma davranışı DXF'e yazılmaz. Grubu Kaydet'in yazdığı DWG ve DXF dosyaları korur.".into(),
            lines: Vec::new(),
        });
    }
    if left_out_phase > 0 {
        notes.push(kentos_commands::ReportItem {
            severity: Some(kentos_commands::ReportSeverity::Warning),
            details: Vec::new(),
            what: "Tadilat görünümünün gizlediği nesne".into(),
            count: u32::try_from(left_out_phase).unwrap_or(u32::MAX),
            reason: format!(
                "Çizim {} görünümünde; bu görünümün gizlediği nesneler DXF'e yazılmadı, duvarlar o durumdaki gibi kesildi. Bütün durumları kendi katmanlarıyla yazmak için Tadilat ▾ › Tümü'nde dışa aktarın.",
                view.label()
            ),
            lines: Vec::new(),
        });
    }
    if left_out_options > 0 {
        notes.push(kentos_commands::ReportItem {
            severity: Some(kentos_commands::ReportSeverity::Warning),
            details: Vec::new(),
            what: "Birincil olmayan tasarım seçeneği".into(),
            count: u32::try_from(left_out_options).unwrap_or(u32::MAX),
            reason: "Çizim her kümenin birincil seçeneğini gösterir; öbür seçeneklerin nesneleri DXF'e yazılmadı, seçenek kümeleri de yazılmaz. Seçenekleri Kaydet'in yazdığı DWG ve DXF dosyaları korur.".into(),
            lines: Vec::new(),
        });
    }
    // Room modules (docs/adr/0775 §6): DXF gets the instances' objects as they are drawn; the definition, the links,
    // the exceptions and the numbering rules stay in KCAD.
    let in_module: std::collections::HashSet<String> = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| {
            a.modules
                .iter()
                .flat_map(|m| {
                    m.instances
                        .iter()
                        .flat_map(|i| i.members.iter().map(|o| o.uid.clone()))
                })
                .collect()
        })
        .unwrap_or_default();
    let instances: std::collections::HashSet<(String, String)> = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| {
            a.modules
                .iter()
                .flat_map(|m| {
                    m.instances
                        .iter()
                        .filter(|i| {
                            i.members.iter().any(|o| {
                                kentos_domain::Uuid::parse_str(&o.uid)
                                    .ok()
                                    .and_then(|u| doc.slot_of(u))
                                    .is_some_and(|s| chosen_slots.contains(&s.0))
                            })
                        })
                        .map(|i| (m.id.clone(), i.id.clone()))
                })
                .collect()
        })
        .unwrap_or_default();
    if !instances.is_empty() && !in_module.is_empty() {
        notes.push(kentos_commands::ReportItem {
            severity: Some(kentos_commands::ReportSeverity::Warning),
            details: Vec::new(),
            what: "Oda modülü örneği".into(),
            count: u32::try_from(instances.len()).unwrap_or(u32::MAX),
            reason: "Örneklerin nesneleri çizildiği gibi yazıldı; modülün kaynak tanımı, örneklerin bağı, yerel istisnaları ve numara kuralı DXF'e yazılmaz. Modülü Kaydet'in yazdığı DWG ve DXF dosyaları korur.".into(),
            lines: Vec::new(),
        });
    }
    // Annotative annotations (docs/adr/0323 §5): DXF gets each as its own scale draws it.
    let scaled = entities
        .iter()
        .filter(|e| kentos_commands::annotative_of(e).is_some())
        .count();
    if scaled > 0 {
        notes.push(kentos_commands::ReportItem {
                severity: None,
                details: Vec::new(),
            what: "Ölçekli açıklama".into(),
            count: u32::try_from(scaled).unwrap_or(u32::MAX),
            reason: "Kendi ölçeğindeki hâliyle yazıldı; diğer ölçekleri ve oradaki yerleri DXF'e yazılmadı.".into(),
            lines: Vec::new(),
        });
    }
    // Constraints and parameters (docs/adr/0338 §4): DXF gets the geometry as solved; the format's constraint objects
    // are not written, so another program does not keep them.
    let constraints = doc.constraints();
    if !constraints.constraints.is_empty() {
        notes.push(kentos_commands::ReportItem {
                severity: None,
                details: Vec::new(),
            what: "Kısıt".into(),
            count: u32::try_from(constraints.constraints.len()).unwrap_or(u32::MAX),
            reason: format!(
                "Geometri çözülmüş hâliyle yazıldı; kısıtlar ve {} parametre DXF'e yazılmadı, başka programda düzenlenebilir kısıt olarak gelmez.",
                constraints.parameters.len()
            ),
            lines: Vec::new(),
        });
    }
    let (layouts, layout_notes, sheets) = kentos_native_application::cad_layouts::export_named(doc);
    notes.extend(layout_notes);
    let settings = doc.settings();
    if settings
        .arch
        .as_ref()
        .is_some_and(|a| a.has_space_choices())
    {
        notes.push(kentos_commands::ReportItem {
            severity: Some(kentos_commands::ReportSeverity::Warning),
            details: Vec::new(),
            what: "Mahal proje tercihleri".into(),
            count: 1,
            reason: DXF_SPACE_CHOICES_WARNING.into(),
            lines: Vec::new(),
        });
    }
    let format = Format::of(settings);
    // What a dimension without its own text shows (project units): its
    // block draws it, the dimension keeps no text.
    let mut dimension_values = BTreeMap::new();
    for e in &entities {
        if let Entity::Dimension(d) = e
            && let Some(l) = kentos_formats::dxf::dimension_layout(d)
        {
            // A text written over the value shows it where it says `<>` (docs/adr/0321 §3).
            dimension_values.insert(
                d.base.id,
                format.dimension_value(
                    l.prefix,
                    l.unit,
                    l.value,
                    &d.look,
                    d.text.as_deref().filter(|t| !t.is_empty()),
                ),
            );
        }
    }
    // The objects' ids: an associative hatch goes out with its boundary objects' handles (docs/adr/0333 §3).
    let uids = entities
        .iter()
        .filter_map(|e| {
            let id = e.base().id;
            doc.uid(kentos_domain::Slot(id))
                .map(|u| (id, kentos_commands::EntityId(u.into_bytes())))
        })
        .collect();
    // DXF stores a shape number, never its LIN name. Resolve only explicitly
    // embedded resources; this builder does not search the user's filesystem.
    let mut line_types = settings.line_types.clone();
    for p in &mut line_types {
        for shape in p.elements.iter_mut().filter_map(|e| e.shape.as_mut()) {
            let id = kentos_commands::shape_resource::id(
                kentos_commands::shape_resource::source_name(&shape.file),
            );
            let Some(resource) = doc.styles().items.iter().find(|i| {
                i["id"].as_str() == Some(id.as_str())
                    && kentos_commands::shape_resource::is_resource(i)
            }) else {
                continue;
            };
            let Ok(bytes) = kentos_commands::shape_resource::read(resource) else {
                continue;
            };
            let Ok(file) = kentos_geometry_core::text::shx::ShapeFile::read(&bytes) else {
                continue;
            };
            if let Some(number) = file.number(&shape.name) {
                shape.name = number.to_string();
                shape.file = resource["file"].as_str().unwrap_or_default().to_owned();
            }
        }
    }
    let (pictures, picture_notes) = crate::cad_picture_files::of(doc, &entities);
    notes.extend(picture_notes);
    let input = DxfWriteInput {
        pictures,
        views: settings.named_views.clone(),
        allow_polyline_loss: false,
        active_layer: Some(doc.layers().active().to_owned()),
        layouts,
        // The project's own detail for its walls (docs/adr/0339 §4); absent: by the scale.
        wall_detail: settings.arch.as_ref().and_then(|a| a.detail),
        // The project's plan cut height (docs/adr/8012); absent: 1.10.
        cut_height: settings.arch.as_ref().and_then(|a| a.cut_height),
        uids,
        annotations: Default::default(),
        notes,
        // The project's line types and their scale (docs/adr/0313 §6).
        line_type_scale: settings.line_type_scale,
        attribute_display: settings.attribute_display,
        line_types,
        entities,
        layers: chosen
            .iter()
            .filter_map(|(id, _)| write_layer(doc, id))
            .collect(),
        scale: settings.plot_scale,
        length_decimals: settings.length_decimals,
        grads: settings.angle_unit == AngleUnit::Grad,
        dimension_values,
        // The writer takes those the objects place (docs/adr/0144 §5).
        blocks,
        // A local project's drawing goes out in its unit (docs/adr/0165 §2).
        unit: (!settings.has_system()).then(|| settings.unit()),
        // The project's styles as STYLE and DIMSTYLE records (docs/adr/0183 §7).
        text_styles: settings.text_styles.clone(),
        dimension_styles: settings.dimension_styles.clone(),
        // The project's table styles as TABLESTYLE objects (docs/adr/1128 §3).
        table_styles: settings.table_styles.clone(),
        // The object groups as GROUP objects (docs/adr/9508 §5).
        groups: kentos_native_application::groups_edit::present(doc, doc.groups()),
    };
    (input, sheets)
}
