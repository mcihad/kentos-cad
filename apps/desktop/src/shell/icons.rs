//! The interface catalog's icons (`catalog/v1/desktop.json`): the catalog carries their SVG
//! (docs/adr/0054) and KentOS UI draws them. A name the catalog does not have takes the
//! closest KentOS UI icon by meaning, and an unknown name the plain button
//! glyph.

use std::collections::HashMap;
use std::sync::OnceLock;

use kentos_ui::icon::Icon;

/// The catalog's icon set, name → SVG markup (the catalog keeps it when it loads).
static WEB: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

/// Keeps the catalog's icon set; the first set kept stays.
pub fn keep_web_set(icons: HashMap<&'static str, &'static str>) {
    let _ = WEB.set(icons);
}

/// The catalog's SVG of an icon, when it has one of that name.
pub fn web_markup(name: &str) -> Option<&'static str> {
    WEB.get()?.get(name).copied()
}

pub fn from_web(name: Option<&str>) -> Icon {
    let Some(name) = name else {
        return Icon::Button;
    };
    // A plan legend's hatch sample is drawn from its pattern (docs/adr/9382): the catalog keeps the library's alone.
    web_markup(name)
        .or_else(|| kentos_interaction::hatch_options::swatch_markup(name))
        .map_or_else(|| closest(name), Icon::Svg)
}

/// The KentOS UI icon closest in meaning to a web icon.
fn closest(name: &str) -> Icon {
    match name {
        // Selection and view
        "select" => Icon::Select,
        "pan" | "move" => Icon::Pan,
        "zoomExtents" => Icon::ZoomExtents,
        "zoomIn" | "zoomWindow" => Icon::ZoomIn,
        "zoomOut" => Icon::ZoomOut,
        "zoomSelection" | "stakeout" | "surveyStakeout" => Icon::Target,
        "deselect" => Icon::ClearSelection,
        "selectAll" => Icon::SelectAll,
        "invertSelection" => Icon::InvertSelection,
        "selectExpression" | "search" => Icon::Search,
        "eye" => Icon::Eye,
        "fullscreen" => Icon::Maximize,
        "moon" | "sun" => Icon::Contrast,
        "grid" | "toolbox" => Icon::Grid,
        "snap" => Icon::Magnet,
        "ortho" | "polar" | "tracking" | "surveyPolar" | "surveyForward" | "surveyResection"
        | "surveyTraverse" => Icon::Crosshair,
        "panelBottom" => Icon::ViewRows,
        "panelRight" | "dock" => Icon::ViewColumns,
        "ribbon" => Icon::Tabs,
        "chevronUp" => Icon::ChevronUp,
        // Files and project
        "fileNew" | "modelNew" => Icon::DocumentNew,
        "fileOpen" | "folder" | "folderAdd" => Icon::Open,
        "save" => Icon::Save,
        "saveAs" => Icon::SaveAs,
        "export" | "cloudUpload" => Icon::Export,
        "import" => Icon::Import,
        "print" | "sheet" => Icon::Print,
        "history" => Icon::Clock,
        "trash" | "erase" => Icon::Eraser,
        // Editing
        "undo" => Icon::Undo,
        "redo" => Icon::Redo,
        "copy" | "cut" | "paste" | "pasteOriginal" => Icon::Copy,
        // Drawing
        "line" | "xline" | "ray" | "parallel" | "perpIn" | "perpOut" | "lengthen" | "extend"
        | "trim" | "break" => Icon::Line,
        "polyline" | "spline" | "join" | "toPolyline" | "offset" | "vertex" => Icon::Polyline,
        "polygon" | "area" | "areaUnion" | "areaIntersect" | "areaSubtract" | "areaSplit"
        | "partsJoin" | "partsSplit" | "boundary" | "toArea" | "parcel" | "subdivide" | "hatch"
        | "revcloud" => Icon::Polygon,
        "rectangle" | "rectangle3" | "regularPolygon" | "array" | "arrayPolar" | "align" => {
            Icon::Rectangle
        }
        "circle" | "arc" | "ellipse" | "donut" | "fillet" | "chamfer" => Icon::Circle,
        "point" | "spot" | "divide" | "numberVertices" => Icon::Point,
        "text" | "penTool" | "edit" => Icon::Type,
        "dimension" | "measure" | "edgeLengths" | "scale" | "stretch" | "rotate" | "mirror"
        | "explode" => Icon::Ruler,
        // Layers, style, data
        "layers" | "layerAdd" | "layerStyle" => Icon::Layers,
        "styles" | "symbolAssign" | "symbolClear" | "lineWeight" => Icon::Drop,
        "legend" => Icon::Legend,
        "table" | "parcelReport" => Icon::Table,
        "fieldCalc" | "processing" => Icon::Hash,
        "contours" | "profile" | "slope" | "volume" => Icon::Cube,
        "crs" | "crsQuery" | "crsTransform" | "crsSecond" | "cloud" | "server" | "signIn"
        | "signOut" => Icon::Globe,
        "projectType" | "modeCad" | "modeGis" | "modePlan3d" | "modeDisaster" => Icon::Layout,
        // Help and settings
        "info" => Icon::Info,
        "keyboard" | "terminal" => Icon::Terminal,
        "settings" => Icon::Properties,
        "conflict" => Icon::Warning,
        _ => Icon::Button,
    }
}

#[cfg(test)]
mod tests {
    use kentos_ui::icon::{Icon, svg_elements};

    use crate::catalog::catalog;

    /// Every icon of the catalog's set is drawn whole (no element the reader
    /// skips), and every command, tool, method and split icon the catalog names
    /// comes from that set.
    #[test]
    fn the_catalogs_icons_are_drawn_whole_and_every_named_one_is_there() {
        let _ = catalog();
        let set = super::WEB.get().expect("the catalog's icon set");
        assert!(set.len() > 150, "{} icons", set.len());
        for (name, markup) in set {
            let written = ["<path", "<rect", "<circle", "<ellipse"]
                .iter()
                .map(|tag| markup.matches(tag).count())
                .sum::<usize>();
            assert_eq!(svg_elements(markup), written, "{name}: {markup}");
        }
        let inventory: serde_json::Value =
            serde_json::from_str(include_str!("../../../../catalog/v1/desktop.json"))
                .expect("reads");
        let mut named = Vec::new();
        for list in ["commands", "tools", "methods"] {
            for item in inventory[list].as_array().into_iter().flatten() {
                named.extend(item["icon"].as_str());
            }
        }
        // The ribbon's panels and split buttons name theirs too (a method's own icon).
        let mut ribbon = Vec::new();
        icons_in(&inventory["layout"], &mut ribbon);
        named.extend(ribbon);
        assert!(named.len() > 100);
        for name in named {
            assert!(
                super::web_markup(name).is_some(),
                "{name} is not in the web's set"
            );
        }
        // And every icon this crate asks for by its name.
        for (file, name) in asked("from_web(Some(\"") {
            assert!(
                super::web_markup(&name).is_some(),
                "{file}: {name} is not in the web's set"
            );
        }
        for (file, name) in asked("svg_icon(\"") {
            assert!(
                crate::style::svgedit::known_icon(&name),
                "{file}: {name} is not an icon"
            );
        }
        // A command's icon is the web's drawing.
        let save = catalog().get("file.save").expect("Kaydet");
        assert!(matches!(save.icon, Icon::Svg(_)), "{:?}", save.icon);
    }

    /// Every `icon` a part of the inventory names.
    fn icons_in<'a>(value: &'a serde_json::Value, out: &mut Vec<&'a str>) {
        match value {
            serde_json::Value::Object(map) => {
                for (key, v) in map {
                    match (key.as_str(), v.as_str()) {
                        ("icon", Some(name)) => out.push(name),
                        _ => icons_in(v, out),
                    }
                }
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| icons_in(v, out)),
            _ => {}
        }
    }

    /// The names this crate's sources give right after `call`, with their files.
    fn asked(call: &str) -> Vec<(String, String)> {
        fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("the sources").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    sources(&path, out);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        sources(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut files,
        );
        let mut out = Vec::new();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("a source");
            for (at, _) in text.match_indices(call) {
                let rest = &text[at + call.len()..];
                if let Some(end) = rest.find('"') {
                    out.push((file.display().to_string(), rest[..end].to_owned()));
                }
            }
        }
        assert!(!out.is_empty(), "no {call}");
        out
    }
}

/// Small icons as the app draws them, for the owner's eye (their edges at 14, 16 and 20 px): a few of the web's set
/// beside KentOS UI's own, dark on white and light on dark. Not a test of correctness and not run by default:
///
/// ```text
/// KENTOS_SNAPSHOT_BACKEND=wgpu cargo test -p kentos-desktop icons::screens -- --ignored --nocapture
/// ```
///
/// The picture goes to `.run/shots/ikon-kenarlari.png`.
#[cfg(test)]
mod screens {
    use iced::widget::{Column, Row, container};
    use iced::{Color, Element, Size, Theme};
    use kentos_ui::icon::{Icon, icon};
    use kentos_ui::snapshot::Snapshot;

    const WEB: [&str; 12] = [
        "sector",
        "geoBuffer",
        "regularPolygon",
        "snapCentroid",
        "rotate",
        "polygonToLine",
        "concaveHull",
        "boundingGeometry",
        "circle",
        "move",
        "extend",
        "offset",
    ];
    const OWN: [Icon; 10] = [
        Icon::ZoomIn,
        Icon::Search,
        Icon::Globe,
        Icon::Calendar,
        Icon::Clock,
        Icon::Magnet,
        Icon::Layers,
        Icon::Undo,
        Icon::Crosshair,
        Icon::ChevronDown,
    ];

    fn grid<'a>(background: Color, ink: Color) -> Element<'a, ()> {
        let mut rows = Column::new().spacing(10).padding(10);
        for size in [14.0, 16.0, 20.0] {
            let mut row = Row::new().spacing(10);
            for name in WEB {
                row = row.push(icon(super::from_web(Some(name))).size(size));
            }
            for own in OWN {
                row = row.push(icon(own).size(size));
            }
            rows = rows.push(row);
        }
        container(rows)
            .style(move |_| container::Style {
                background: Some(background.into()),
                text_color: Some(ink),
                ..container::Style::default()
            })
            .into()
    }

    #[test]
    #[ignore = "a picture for the owner, run by hand"]
    fn icon_edges() {
        // The catalog keeps the web's set (the inventory's icons).
        let _ = crate::catalog::catalog();
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
        std::fs::create_dir_all(&out).expect("a folder for the pictures");
        let mut snapshot = Snapshot::new(Size::new(700.0, 260.0)).expect("a renderer");
        let view = Column::new()
            .push(grid(Color::WHITE, Color::from_rgb8(0x1f, 0x29, 0x37)))
            .push(grid(
                Color::from_rgb8(0x1b, 0x1f, 0x26),
                Color::from_rgb8(0xe6, 0xe6, 0xe6),
            ));
        let file = out.join("ikon-kenarlari.png");
        snapshot
            .render(view.into(), &Theme::Light)
            .save(&file)
            .expect("writes the picture");
        println!("{} ({})", file.display(), snapshot.renderer_name());
    }
}
