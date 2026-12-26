//! The sheet's tools (design §11a): which tools and groups the sheet's ribbon shows, their presets, the template a new
//! sheet starts with and the gallery's order are data (`data/profile.json`).
//!
//! What a tool needs comes from the project: a coordinate system (`georeferenced`).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::error::{Result, SheetError};
use crate::kinds::{ItemKind, default_kind};
use crate::model::Item;
use crate::template::TemplateMeta;
use crate::units::RectUm;

/// What the project offers the sheet's tools.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Capabilities {
    /// The project has a coordinate system.
    #[serde(default)]
    pub georeferenced: bool,
    /// The project's plot scale: a new viewport's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot_scale: Option<u32>,
    /// The layers a new viewport starts with frozen, by their ids (docs/adr/9507 §7).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frozen_layers: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ToolDef {
    id: String,
    label: String,
    #[serde(default)]
    item: Option<String>,
    #[serde(default)]
    shortcut: Option<String>,
    #[serde(default)]
    requires: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GroupDef {
    id: String,
    label: String,
    tools: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PresetDef {
    id: String,
    label: String,
    item: serde_json::Value,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProfileDef {
    #[allow(dead_code)]
    schema: String,
    tools: Vec<ToolDef>,
    groups: Vec<GroupDef>,
    presets: BTreeMap<String, Vec<PresetDef>>,
    default_template: String,
    gallery: Vec<String>,
}

fn data() -> &'static ProfileDef {
    static P: OnceLock<ProfileDef> = OnceLock::new();
    // The crate's own file, read by a test; a broken one leaves no tool, never a panic.
    P.get_or_init(|| serde_json::from_str(include_str!("../data/profile.json")).unwrap_or_default())
}

/// Whether a tool can be used; one that cannot is not shown, with the reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ToolState {
    Enabled,
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresetInfo {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolInfo {
    pub id: String,
    pub label: String,
    /// The item kind it adds (`type`), if it adds one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shortcut: Option<String>,
    pub state: ToolState,
    /// Why it is hidden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub presets: Vec<PresetInfo>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ToolGroup {
    pub id: String,
    pub label: String,
    pub tools: Vec<ToolInfo>,
}

/// The sheet's tools with the project's capabilities applied.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Profile {
    pub groups: Vec<ToolGroup>,
    pub default_template: String,
}

fn missing_reason(cap: &str) -> &'static str {
    match cap {
        "georeferenced" => {
            "Koordinat sistemi gerekir: proje ayarlarından bir koordinat sistemi seçin."
        }
        _ => "Bu projede kullanılamaz.",
    }
}

fn has(caps: &Capabilities, cap: &str) -> bool {
    match cap {
        "georeferenced" => caps.georeferenced,
        _ => false,
    }
}

fn tool_info(t: &ToolDef, caps: &Capabilities) -> ToolInfo {
    let missing = t.requires.iter().find(|c| !has(caps, c));
    ToolInfo {
        id: t.id.clone(),
        label: t.label.clone(),
        item: t.item.clone(),
        shortcut: t.shortcut.clone(),
        state: if missing.is_some() {
            ToolState::Hidden
        } else {
            ToolState::Enabled
        },
        reason: missing.map(|c| missing_reason(c).to_owned()),
        presets: data()
            .presets
            .get(&t.id)
            .into_iter()
            .flatten()
            .map(|p| PresetInfo {
                id: p.id.clone(),
                label: p.label.clone(),
            })
            .collect(),
    }
}

/// The sheet's tools for a project with `caps`.
pub fn profile_for(caps: &Capabilities) -> Profile {
    let d = data();
    let groups = d
        .groups
        .iter()
        .map(|g| ToolGroup {
            id: g.id.clone(),
            label: g.label.clone(),
            tools: g
                .tools
                .iter()
                .filter_map(|id| d.tools.iter().find(|t| t.id == *id))
                .map(|t| tool_info(t, caps))
                .collect(),
        })
        .collect();
    Profile {
        groups,
        default_template: d.default_template.clone(),
    }
}

/// Every tool with its state, flat, in the ribbon's order.
pub fn tool_availability(caps: &Capabilities) -> Vec<ToolInfo> {
    profile_for(caps)
        .groups
        .into_iter()
        .flat_map(|g| g.tools)
        .collect()
}

/// The tool an item was made by, for its icon.
pub fn tool_of(item: &Item) -> &'static str {
    match &item.kind {
        ItemKind::Viewport(_) => "viewport",
        ItemKind::Table(_) => "table",
        ItemKind::Text(_) => "text",
        ItemKind::ScaleBar(_) => "scaleBar",
        ItemKind::NorthArrow(_) => "northArrow",
        ItemKind::Legend(_) => "legend",
        ItemKind::Picture(_) => "picture",
        ItemKind::Shape(_) => "shape",
        ItemKind::Line(_) => "line",
        ItemKind::CoordinateList(_) => "coordinateList",
        ItemKind::TitleBlock(_) => "titleBlock",
        ItemKind::Border(_) => "border",
        ItemKind::Group(_) => "group",
    }
}

/// What a new item is made from: a tool, one of its presets, the host's id and name, its frame, the viewport it reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewItem {
    pub tool: String,
    /// None: the tool's first preset, or the kind's defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
    pub id: String,
    pub name: String,
    pub frame: RectUm,
    /// The viewport a scale bar, north arrow, legend or text reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

/// A new item from a tool: the kind's defaults, the preset over them,
/// the project's plot scale for a viewport, `link` as the viewport it reads.
pub fn new_item(caps: &Capabilities, req: &NewItem) -> Result<Item> {
    let (tool, preset, id, name, frame, link) = (
        req.tool.as_str(),
        req.preset.as_deref(),
        req.id.as_str(),
        req.name.as_str(),
        req.frame,
        req.link.as_deref(),
    );
    let def = data().tools.iter().find(|t| t.id == tool).ok_or_else(|| {
        SheetError::new(
            "unknown_tool",
            format!("“{tool}” diye bir pafta aracı yok."),
        )
    })?;
    let kind_name = def.item.as_deref().ok_or_else(|| {
        SheetError::new(
            "unknown_tool",
            format!("“{}” aracı öğe eklemez.", def.label),
        )
    })?;
    let kind = default_kind(kind_name)
        .ok_or_else(|| SheetError::new("unknown_tool", format!("“{kind_name}” öğe türü yok.")))?;
    let mut item = Item::new(id, name, frame, kind);
    let presets = data().presets.get(tool);
    let chosen = match preset {
        Some(p) => Some(
            presets
                .and_then(|ps| ps.iter().find(|x| x.id == p))
                .ok_or_else(|| {
                    SheetError::new("unknown_preset", format!("“{p}” hazır biçimi yok."))
                })?,
        ),
        None => presets.and_then(|ps| ps.first()),
    };
    if let Some(p) = chosen {
        let mut v = serde_json::to_value(&item).map_err(|e| SheetError::json("Öğe", &e))?;
        crate::json::merge(&mut v, &p.item);
        item = serde_json::from_value(v).map_err(|e| {
            SheetError::new(
                "bad_preset",
                format!("“{}” hazır biçimi öğeye uymuyor: {e}", p.label),
            )
        })?;
    }
    if let (ItemKind::Viewport(m), Some(s)) = (&mut item.kind, caps.plot_scale) {
        m.view.scale = s;
        m.view.ratio = None;
    }
    if let ItemKind::Viewport(m) = &mut item.kind {
        m.freeze(&caps.frozen_layers);
    }
    if let Some(l) = link {
        match &mut item.kind {
            ItemKind::ScaleBar(s) => s.viewport = Some(l.to_owned()),
            ItemKind::NorthArrow(n) => n.viewport = Some(l.to_owned()),
            ItemKind::Legend(g) => g.viewport = Some(l.to_owned()),
            ItemKind::Text(t) => t.viewport = Some(l.to_owned()),
            _ => {}
        }
    }
    Ok(item)
}

/// The gallery's order: the templates the profile lists first, in its order, then the others in theirs.
pub fn gallery_order(templates: &[TemplateMeta]) -> Vec<String> {
    let listed = |id: &str| data().gallery.iter().position(|g| g == id);
    let mut out: Vec<(usize, &str)> = templates
        .iter()
        .map(|t| (listed(&t.id).unwrap_or(usize::MAX), t.id.as_str()))
        .collect();
    out.sort_by_key(|(at, _)| *at);
    out.into_iter().map(|(_, id)| id.to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caps(geo: bool) -> Capabilities {
        Capabilities {
            georeferenced: geo,
            plot_scale: Some(500),
            frozen_layers: Vec::new(),
        }
    }

    fn req(tool: &str, preset: Option<&str>, frame: RectUm, link: Option<&str>) -> NewItem {
        NewItem {
            tool: tool.into(),
            preset: preset.map(Into::into),
            id: "x".into(),
            name: "x".into(),
            frame,
            link: link.map(Into::into),
        }
    }

    #[test]
    fn the_data_reads() {
        let d = data();
        assert!(!d.tools.is_empty());
        for id in d.groups.iter().flat_map(|g| &g.tools) {
            assert!(d.tools.iter().any(|t| t.id == *id), "{id}");
        }
        for (tool, presets) in &d.presets {
            for p in presets {
                let made = new_item(
                    &caps(true),
                    &req(tool, Some(&p.id), RectUm::new(0, 0, 60_000, 40_000), None),
                );
                assert!(made.is_ok(), "{tool} {}: {:?}", p.id, made.err());
            }
        }
        // The first template and every listed one is the program's own.
        for id in d.gallery.iter().chain([&d.default_template]) {
            assert!(crate::template::system_template(id).is_some(), "{id}");
        }
    }

    #[test]
    fn a_tool_that_needs_a_coordinate_system_is_hidden_without_one() {
        let state = |geo: bool, id: &str| {
            tool_availability(&caps(geo))
                .into_iter()
                .find(|t| t.id == id)
                .map(|t| (t.state, t.reason.is_some()))
        };
        for id in ["northArrow", "grid"] {
            assert_eq!(state(false, id), Some((ToolState::Hidden, true)), "{id}");
            assert_eq!(state(true, id), Some((ToolState::Enabled, false)), "{id}");
        }
        assert_eq!(state(false, "viewport"), Some((ToolState::Enabled, false)));
    }

    #[test]
    fn a_new_item_takes_its_preset_and_the_plot_scale() {
        let m = new_item(
            &caps(true),
            &req("viewport", None, RectUm::new(0, 0, 100_000, 80_000), None),
        )
        .unwrap();
        assert!(matches!(&m.kind, ItemKind::Viewport(viewport) if viewport.view.scale == 500));
        let b = new_item(
            &caps(false),
            &req("border", None, RectUm::new(0, 0, 100_000, 80_000), None),
        )
        .unwrap();
        assert!(matches!(&b.kind, ItemKind::Border(x) if x.zones.is_some() && x.centring_marks));
        let n = new_item(
            &caps(true),
            &req(
                "northArrow",
                Some("k"),
                RectUm::new(0, 0, 20_000, 20_000),
                Some("m1"),
            ),
        )
        .unwrap();
        assert!(matches!(&n.kind, ItemKind::NorthArrow(x) if x.viewport.as_deref() == Some("m1")));
        assert_eq!(
            new_item(
                &caps(true),
                &req("grid", None, RectUm::new(0, 0, 10_000, 10_000), None)
            )
            .unwrap_err()
            .code,
            "unknown_tool"
        );
    }

    #[test]
    fn the_gallery_lists_the_building_sheets_first_and_a_users_own_last() {
        let mut metas: Vec<TemplateMeta> = crate::template::system_templates()
            .iter()
            .map(|t| t.meta.clone())
            .collect();
        metas.insert(
            0,
            TemplateMeta {
                id: "u:benim".into(),
                ..metas[0].clone()
            },
        );
        assert_eq!(
            gallery_order(&metas),
            [
                "sys:cad-mimari",
                "sys:mimari-ruhsat",
                "sys:genel-a3-yatay",
                "sys:genel-a4-dikey",
                "sys:rapor-sayfasi",
                "sys:cad-teknik",
                "sys:baski-kalibrasyonu",
                "u:benim",
            ]
        );
    }
}
