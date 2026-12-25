//! The bands of texts too small to read and what a table's cells are painted from.

use super::*;

impl Labels<'_> {
    /// The bands painted, taken, a colour and thickness together in the order they first came (docs/adr/0626 §6).
    pub(super) fn band_looks(&self) -> Vec<(Color, f32, Vec<[Point; 2]>)> {
        let bands = std::mem::take(&mut *self.bands.borrow_mut());
        let mut by_look: Vec<(Color, f32, Vec<[Point; 2]>)> = Vec::new();
        for band in bands {
            match by_look
                .iter_mut()
                .find(|(c, w, _)| *c == band.color && *w == band.thick)
            {
                Some((_, _, segments)) => segments.push(band.line),
                None => by_look.push((band.color, band.thick, vec![band.line])),
            }
        }
        by_look
    }

    /// What a table's cells in `part` are painted from besides their places (docs/adr/0786 §3): their words, the
    /// table's face, height, colour, styles and merges, as one number; none for a part of anything else.
    pub(super) fn cells_print(
        &self,
        slot: Slot,
        part: &[(LabelSpot, Grow)],
        tables: &RefCell<HashMap<usize, u64>>,
    ) -> Option<u64> {
        let Some(Entity::Table(t)) = self.doc.get(slot) else {
            return None;
        };
        let look = *tables
            .borrow_mut()
            .entry(t as *const _ as usize)
            .or_insert_with(|| {
                let mut h = QuickHasher::default();
                format!(
                    "{:?}{:?}{:?}{:?}{:?}",
                    t.face, t.base, t.styles, t.merges, t.aligns
                )
                .hash(&mut h);
                // Its table style's cells too (docs/adr/1126 §3): a changed style draws it again.
                let style = t
                    .table_style
                    .as_deref()
                    .and_then(|id| self.doc.settings().table_styles.iter().find(|s| s.id == id));
                format!("{:?}{style:?}", t.table_style).hash(&mut h);
                (t.height.to_bits(), t.header).hash(&mut h);
                h.finish()
            });
        let mut h = QuickHasher::default();
        h.write_u64(look);
        for (spot, _) in part {
            let LabelSpot::Cell { row, col, line, .. } = spot else {
                return None;
            };
            (row, col, line, t.cells.get(*row).and_then(|r| r.get(*col))).hash(&mut h);
        }
        Some(h.finish())
    }

    /// The colour an object's layer gives its text: its layer's (none without a layer).
    pub(super) fn layer_color_of(&self, slot: Slot) -> Option<String> {
        let entity = self.doc.get(slot)?;
        let layer = self.doc.layers().get(&entity.base().layer_id);
        self.layer_color(layer).map(str::to_owned)
    }
}
