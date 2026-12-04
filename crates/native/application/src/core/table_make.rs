//! A new table's geometry (Tablo ekle, docs/adr/0184 §3–§6): its cells at a corner, every row and column as the
//! geometry core's sizes fit its words in the project's typeface. The interaction layer's table tools and the
//! application layer's calculation tables (Ruhsat takımı) make their tables here.

use kentos_commands::{EntityBase, EntityGeometry, TableAlign, TableGrid, TableSource, TextFace};
use kentos_domain::Document;
use kentos_geometry_core::Vec2;
use kentos_geometry_core::ops::table::{self as rules, Cells};

use crate::geometry::{drawing_font, entity_of, shape};

/// A blank table's columns, text heights wide (Boş tablo: room to type in).
pub const BLANK_COLUMN: f64 = 8.0;

/// What a new table looks like besides its cells: its heading row, text
/// height, face, lines and frame width (Tablo ekle's choices).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub header: bool,
    pub height: f64,
    pub face: TextFace,
    pub grid: Option<TableGrid>,
    pub frame: Option<f64>,
}

/// A new table of `cells` with its top left corner at `p`, as `look` says,
/// from `source`; every row and column as the core's sizes fit its words in
/// the project's typeface, a blank table's columns `BLANK_COLUMN` heights
/// wide (Tablo ekle).
pub fn new_table(
    doc: &Document,
    cells: &Cells,
    look: &Look,
    p: Vec2,
    source: Option<TableSource>,
) -> EntityGeometry {
    let n = cells.cells.len();
    let m = cells.cells.first().map_or(0, Vec::len);
    let aligns: Option<Vec<TableAlign>> = cells.aligns.iter().any(|a| a != "left").then(|| {
        cells
            .aligns
            .iter()
            .map(|a| TableAlign::from_name(a).unwrap_or_default())
            .collect()
    });
    let mut geometry = EntityGeometry::Table {
        styles: None,
        formulas: None,
        fields: None,
        p: kentos_commands::Vec2 { x: p.x, y: p.y },
        rotation: 0.0,
        height: look.height,
        rows: vec![look.height; n],
        columns: vec![look.height; m],
        cells: cells.cells.clone(),
        merges: Vec::new(),
        aligns,
        header: look.header,
        grid: look.grid,
        frame: look.frame,
        face: look.face.clone(),
        source,
        table_style: None,
        z: None,
    };
    fit(doc, &mut geometry);
    if cells.cells.iter().all(|r| r.iter().all(String::is_empty))
        && let EntityGeometry::Table { columns, .. } = &mut geometry
    {
        *columns = vec![BLANK_COLUMN * look.height; m];
    }
    geometry
}

/// A table geometry's rows and columns fitted to its words (Yazıya sığdır).
pub fn fit(doc: &Document, geometry: &mut EntityGeometry) {
    let font = drawing_font(doc.settings().drawing_font);
    let base = EntityBase {
        look: Default::default(),
        id: 0,
        layer_id: String::new(),
        color: None,
        attrs: Default::default(),
        label: None,
        symbol: None,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    };
    let Some(sizes) = rules::sizes(&shape(&entity_of(geometry, base)), font) else {
        return;
    };
    if let EntityGeometry::Table { rows, columns, .. } = geometry {
        *rows = sizes.rows;
        *columns = sizes.columns;
    }
}
