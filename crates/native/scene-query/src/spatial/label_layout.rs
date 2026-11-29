//! Labels laid out, printed and placed (spatial.rs's Spatial).

use super::*;

impl Spatial {
    /// What a view from `min` to `max` at `scale` pixels per unit draws as
    /// text, in the document's order (`Store::labels`, the web's
    /// `drawLabels`): dimension values, text objects and object labels on
    /// visible layers, near the view, readable at this size and inside
    /// their label style's scale range.
    ///
    /// The objects' labels are the label engine's (docs/adr/0212 §3.8): a
    /// frame, then its lines, letters and callout.
    pub fn labels(
        &self,
        min: Vec2,
        max: Vec2,
        scale: f64,
        options: PlaceOptions,
    ) -> Vec<LabelSpot> {
        let view = Bounds {
            min_x: min.x,
            min_y: min.y,
            max_x: max.x,
            max_y: max.y,
        };
        let shown = self.store.labels(&view, scale, None, options);
        shown
            .records
            .as_chunks::<LABEL_STRIDE>()
            .0
            .iter()
            .filter_map(|r| self.spot(r, &shown.texts))
            .collect()
    }

    /// Exact paper labels; a viewport's layer mask applies before placing or reserving obstacles.
    pub fn labels_print(
        &self,
        min: Vec2,
        max: Vec2,
        scale: f64,
        options: PlaceOptions,
        shown: &dyn Fn(&str) -> bool,
    ) -> Vec<LabelSpot> {
        let view = Bounds {
            min_x: min.x,
            min_y: min.y,
            max_x: max.x,
            max_y: max.y,
        };
        let labels = self.store.labels_print(&view, scale, options, Some(shown));
        labels
            .records
            .as_chunks::<LABEL_STRIDE>()
            .0
            .iter()
            .filter_map(|r| self.spot(r, &labels.texts))
            .collect()
    }

    /// The labels as the view shows them under `size` (docs/adr/0205 §5):
    /// each with how it grows (its factor, 1 as it is, and the point it grows
    /// about); a grown text that would cover another is left out. `keep`:
    /// the main view's, kept for `label_at`.
    pub fn labels_shown(
        &self,
        min: Vec2,
        max: Vec2,
        scale: f64,
        size: LabelSize,
        options: PlaceOptions,
        keep: bool,
    ) -> Vec<(LabelSpot, Grow)> {
        self.labels_shown_in(min, max, scale, size, options, keep, None)
    }

    /// [`Spatial::labels_shown`] for a view with a theme (docs/adr/0523 §2): the labels of the layers `tree`
    /// shows, whatever the active view shows; none, the store's.
    #[allow(clippy::too_many_arguments)]
    pub fn labels_shown_in(
        &self,
        min: Vec2,
        max: Vec2,
        scale: f64,
        size: LabelSize,
        options: PlaceOptions,
        keep: bool,
        tree: Option<&LayerTree>,
    ) -> Vec<(LabelSpot, Grow)> {
        self.labels_shown_near(min, max, scale, size, options, keep, tree, None)
    }

    /// [`Spatial::labels_shown_in`] with a table's cells left out when their words start outside `cells` (but its
    /// first, docs/adr/0786 §2): what a view that draws only near itself asks.
    #[allow(clippy::too_many_arguments)]
    pub fn labels_shown_near(
        &self,
        min: Vec2,
        max: Vec2,
        scale: f64,
        size: LabelSize,
        options: PlaceOptions,
        keep: bool,
        tree: Option<&LayerTree>,
        cells: Option<Bounds>,
    ) -> Vec<(LabelSpot, Grow)> {
        self.label_parts(min, max, scale, size, options, keep, tree, cells)
            .iter()
            .cloned()
            .collect()
    }

    /// [`Spatial::labels_shown_near`] in parts (docs/adr/0786 §1): object by object under true sizes and the
    /// paper's, then the label engine's labels. The main view (`keep`) takes the part of an object its last ask met
    /// and the drawing has not changed since as it was, typed as it was.
    #[allow(clippy::too_many_arguments)]
    pub fn label_parts(
        &self,
        min: Vec2,
        max: Vec2,
        scale: f64,
        size: LabelSize,
        options: PlaceOptions,
        keep: bool,
        tree: Option<&LayerTree>,
        cells: Option<Bounds>,
    ) -> LabelParts {
        let view = Bounds {
            min_x: min.x,
            min_y: min.y,
            max_x: max.x,
            max_y: max.y,
        };
        // The main view (`keep`) places where its labels last were when that is free: a pan of a few pixels moves
        // the labels with the ground (docs/adr/0533 §3).
        let before = keep.then(|| self.prior.borrow().clone());
        let mut memo = keep.then(|| self.label_memo.borrow_mut());
        let visible = |id: &str| tree.is_none_or(|t| t.is_visible(id));
        let shown = self.store.labels_shown_parts(
            &view,
            scale,
            None,
            size,
            options,
            tree.map(|_| &visible as &dyn Fn(&str) -> bool),
            before.as_ref(),
            cells.as_ref(),
            memo.as_deref_mut(),
        );
        if keep {
            *self.prior.borrow_mut() = shown.prior;
        }
        let typed = |records: &[f64], texts: &[String]| -> Vec<(LabelSpot, Grow)> {
            records
                .as_chunks::<LABEL_SHOWN_STRIDE>()
                .0
                .iter()
                .filter_map(|r| {
                    let grow = Grow {
                        k: r[LABEL_STRIDE],
                        anchor: Vec2::new(r[LABEL_STRIDE + 1], r[LABEL_STRIDE + 2]),
                    };
                    self.spot(&r[..LABEL_STRIDE], texts)
                        .map(|spot| (spot, grow))
                })
                .collect()
        };
        // An object's part typed again only when the store read it again (docs/adr/0786 §1).
        let mut kept = keep.then(|| self.label_typed.borrow_mut());
        let mut parts = Vec::with_capacity(shown.parts.len());
        for (_, part) in &shown.parts {
            if part.records.is_empty() {
                continue;
            }
            // The store's part by its address: the memo holds it, so the address is never another part's.
            let at = Arc::as_ptr(&part.records) as *const () as usize;
            let fresh = || -> SpotPart { typed(&part.records, &[]).into() };
            let spots = match kept.as_deref_mut() {
                Some(k) => {
                    let entry = k.typed.get(&at);
                    match entry {
                        Some((records, spots)) if Arc::ptr_eq(records, &part.records) => {
                            let spots = spots.clone();
                            k.met.push(at);
                            spots
                        }
                        _ => {
                            let spots = fresh();
                            k.typed.insert(at, (part.records.clone(), spots.clone()));
                            k.met.push(at);
                            spots
                        }
                    }
                }
                None => fresh(),
            };
            parts.push(spots);
        }
        if let Some(k) = kept.as_deref_mut() {
            let met: HashSet<usize> = std::mem::take(&mut k.met).into_iter().collect();
            k.typed.retain(|id, _| met.contains(id));
        }
        let mut placed = Vec::with_capacity(shown.placed.records.len() / LABEL_STRIDE);
        for r in shown.placed.records.as_chunks::<LABEL_STRIDE>().0.iter() {
            if let Some(spot) = self.spot(r, &shown.placed.texts) {
                placed.push((
                    spot,
                    Grow {
                        k: 1.0,
                        anchor: Vec2::new(r[2], r[3]),
                    },
                ));
            }
        }
        if keep {
            *self.kept.borrow_mut() = (shown.placed.records, LABEL_STRIDE, scale);
        }
        LabelParts {
            survey_names: shown.placed.survey_names,
            parts,
            placed: placed.into(),
        }
    }

    /// How many objects the main view's last ask of its labels took as kept and how many it read (docs/adr/0786 §1).
    pub fn labels_taken(&self) -> (usize, usize) {
        self.label_memo.borrow().taken()
    }

    /// Forgets the main view's kept text records: its next ask reads every object (a test's whole answer).
    pub fn forget_labels(&self) {
        self.label_memo.borrow_mut().clear();
        *self.label_typed.borrow_mut() = Typed::default();
    }

    pub(super) fn unicode(
        &self,
        id: f64,
        piece: Option<f64>,
        shape: &Shape,
    ) -> Option<Rc<UnicodeText>> {
        let place = kentos_geometry_core::entity::TextPlace::of(shape)?;
        if !place.is_unicode() {
            return None;
        }
        let item = self.store.get(id)?;
        let key = (id.to_bits(), piece.map_or(usize::MAX, |p| p as usize));
        let font = self.store.font();
        let expanded = item.expanded.as_ref().map(Arc::downgrade);
        let mut memo = self.unicode_memo.borrow_mut();
        memo.round = memo.round.wrapping_add(1);
        let round = memo.round;
        if let Some(entry) = memo.entries.get_mut(&key) {
            let same_expanded = match (&entry.expanded, &expanded) {
                (None, None) => true,
                (Some(a), Some(b)) => std::sync::Weak::ptr_eq(a, b),
                _ => false,
            };
            if entry.stamp == item.stamp() && entry.font == font && same_expanded {
                entry.round = round;
                return Some(entry.text.clone());
            }
        }
        if let Some(old) = memo.entries.remove(&key) {
            memo.ops -= old.ops;
        }
        let text = UnicodeText::of(shape, font)?;
        let ops = text.contours.iter().map(Vec::len).sum::<usize>();
        while memo.entries.len() >= 128 || memo.ops + ops > 1_000_000 {
            let oldest = memo
                .entries
                .iter()
                .min_by_key(|(_, e)| e.round)
                .map(|(k, _)| *k);
            let Some(old) = oldest.and_then(|k| memo.entries.remove(&k)) else {
                break;
            };
            memo.ops -= old.ops;
        }
        memo.ops += ops;
        memo.entries.insert(
            key,
            UnicodeKept {
                stamp: item.stamp(),
                font,
                expanded,
                text: text.clone(),
                round,
                ops,
            },
        );
        Some(text)
    }

    /// One label record, typed.
    pub(super) fn spot(&self, r: &[f64], texts: &[String]) -> Option<LabelSpot> {
        {
            {
                let slot = slot(r[0])?;
                let at = Vec2::new(r[2], r[3]);
                let what = r[1];
                Some(if what == LABEL_PLACED {
                    LabelSpot::Placed {
                        slot,
                        at,
                        angle: r[4],
                        width: r[5],
                        height: r[6],
                        class: r[7] as u16,
                        state: r[8] as u32,
                    }
                } else if what == LABEL_PLACED_LINE {
                    LabelSpot::PlacedLine {
                        slot,
                        at,
                        angle: r[4],
                        size: r[5],
                        text: texts.get(r[6] as usize).cloned().unwrap_or_default(),
                    }
                } else if what == LABEL_PLACED_LETTER {
                    LabelSpot::PlacedLetter {
                        slot,
                        at,
                        angle: r[4],
                        size: r[5],
                        letter: texts
                            .get(r[6] as usize)
                            .and_then(|t| t.chars().nth(r[7] as usize))
                            .unwrap_or(' '),
                        advance: r[8],
                    }
                } else if what == LABEL_PLACED_CALLOUT {
                    LabelSpot::PlacedCallout {
                        slot,
                        from: at,
                        to: Vec2::new(r[4], r[5]),
                    }
                } else if what == LABEL_DIMENSION {
                    LabelSpot::Dimension {
                        slot,
                        at,
                        angle: r[4],
                        value: r[5],
                        unit: DIMENSION_UNITS
                            .get(r[6] as usize)
                            .copied()
                            .unwrap_or("length"),
                        prefix: DIMENSION_PREFIXES.get(r[7] as usize).copied().unwrap_or(""),
                        mask: r[8] == 1.0,
                    }
                } else if what == LABEL_TEXT || what == LABEL_LEADER {
                    LabelSpot::Text {
                        slot,
                        at,
                        rotation: r[4],
                        width_factor: r[5],
                        mask: r[6],
                    }
                } else if what == LABEL_PIECE_TEXT || what == LABEL_PIECE_LEADER {
                    let piece = self.piece(r[0], r[6])?;
                    // The text piece whole, placed: what an SHX font lays out (docs/adr/1020).
                    let placed = self.placed_text(r[0], r[6]);
                    let ink = PieceInk::of(&piece);
                    let (text, attribute, face) = match piece.shape {
                        Shape::Text { text, face, .. } => (text, piece.attribute, face),
                        // A leader's note among a block's pieces (docs/adr/0146 §5).
                        Shape::Leader {
                            text: Some(text), ..
                        } => (text, None, Default::default()),
                        _ => return None,
                    };
                    LabelSpot::PieceText {
                        slot,
                        at,
                        rotation: r[4],
                        height: r[5],
                        text,
                        attribute,
                        width_factor: r[7],
                        mask: r[8],
                        face,
                        placed,
                        ink,
                    }
                } else if what == LABEL_LINE {
                    LabelSpot::Line {
                        slot,
                        at,
                        rotation: r[4],
                        height: r[5],
                        width_factor: r[6],
                        start: r[7] as usize,
                        end: r[8] as usize,
                        piece: None,
                        face: None,
                        unicode: self
                            .store
                            .get(r[0])
                            .and_then(|it| self.unicode(r[0], None, &it.shape)),
                        placed: None,
                        ink: PieceInk::default(),
                    }
                } else if what == LABEL_PIECE_LINE {
                    let piece = self.piece(r[0], r[6])?;
                    let ink = PieceInk::of(&piece);
                    let shape = piece.shape;
                    let unicode = self.unicode(r[0], Some(r[6]), &shape);
                    let Shape::Text {
                        text,
                        width_factor,
                        runs,
                        face,
                        ..
                    } = shape
                    else {
                        return None;
                    };
                    LabelSpot::Line {
                        slot,
                        at,
                        rotation: r[4],
                        height: r[5],
                        width_factor: width_factor.unwrap_or(1.0),
                        start: r[7] as usize,
                        end: r[8] as usize,
                        piece: Some(std::rc::Rc::new((text, runs.unwrap_or_default()))),
                        face: Some(face),
                        unicode,
                        placed: self.placed_text(r[0], r[6]),
                        ink,
                    }
                } else if what == LABEL_PARAGRAPH_MASK {
                    // Its text's slant: the object's own, or a block's piece's (its place, d).
                    let lean = match self.store.get(r[0]).map(|it| &it.shape) {
                        Some(Shape::Text { face, .. }) => face.lean(),
                        Some(Shape::Insert { .. }) => match self.piece(r[0], r[7]).map(|p| p.shape)
                        {
                            Some(Shape::Text { face, .. }) => face.lean(),
                            _ => 0.0,
                        },
                        _ => 0.0,
                    };
                    LabelSpot::ParagraphMask {
                        slot,
                        at,
                        rotation: r[4],
                        width: r[5],
                        height: r[6],
                        lean,
                        placed: match self.store.get(r[0]).map(|it| &it.shape) {
                            Some(Shape::Insert { .. }) => self.placed_text(r[0], r[7]),
                            _ => None,
                        },
                    }
                } else if what == LABEL_CELL {
                    LabelSpot::Cell {
                        slot,
                        at,
                        rotation: r[4],
                        row: r[5] as usize,
                        col: r[6] as usize,
                        bold: r[7] == 1.0,
                        line: r[8] as usize,
                    }
                } else if what == LABEL_PIECE_DIMENSION {
                    let Shape::Dimension {
                        text,
                        style,
                        angle,
                        look,
                        ..
                    } = self.piece(r[0], r[6])?.shape
                    else {
                        return None;
                    };
                    let (unit, prefix) = dimension_measure(style.as_deref(), angle);
                    LabelSpot::PieceDimension {
                        slot,
                        at,
                        angle: r[4],
                        value: r[5],
                        height: r[7],
                        text: text.filter(|t| !t.is_empty()),
                        unit,
                        prefix,
                        mask: r[8] == 1.0,
                        look: *look,
                    }
                } else {
                    return None;
                })
            }
        }
    }

    /// Piece `place` of the insert `id`'s effective definition, as indexed by the label records.
    /// A block's text piece as the insert places it (the store's expanded shape; the block's own piece is in the
    /// block's coordinates): what an SHX font lays out (docs/adr/1020, 1022).
    pub(super) fn placed_text(&self, id: f64, place: f64) -> Option<Box<Shape>> {
        self.store
            .get(id)?
            .expanded
            .as_deref()?
            .shapes
            .get(place as usize)
            .filter(|s| matches!(s, Shape::Text { .. }))
            .cloned()
            .map(Box::new)
    }
}
