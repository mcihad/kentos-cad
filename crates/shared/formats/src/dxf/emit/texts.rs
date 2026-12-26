//! Texts, their frames, attribute definitions and MTEXT written (emit.rs's Emitter).

use super::*;

impl<'l> Emitter<'l> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn text(
        &mut self,
        ctx: &Ctx,
        ext: P3,
        p: P3,
        p2: Option<P3>,
        height: f64,
        rotation: f64,
        text: &str,
        halign: i64,
        valign: i64,
        width: f64,
        style: &str,
        b: EntityBase,
        e: &Parsed,
    ) {
        let words = text_codes(&caret_decode(text));
        if words.trim().is_empty() {
            // An attribute with no value draws nothing and loses nothing (docs/adr/9227): said, not counted lost.
            if e.name == "ATTRIB" {
                return self.note(
                    "Blok özniteliği (ATTRIB)",
                    "değeri boş; çizilecek yazısı yok",
                    e.line,
                );
            }
            // Nor does an empty text (docs/adr/9231): TEKNOKENT MİMARİ counted 303 of them "not taken".
            return self.note("Yazı (TEXT)", "boş; çizilecek yazısı yok", e.line);
        }
        let t = Text {
            ext,
            p,
            p2,
            height,
            rotation,
            text,
            halign,
            valign,
            width,
            style,
        };
        match self.text_frame(ctx, &t, &words, e) {
            Ok(frame) => {
                let paragraph = Paragraph {
                    fields: kept_fields(e, &words),
                    ..Paragraph::default()
                };
                self.push_text(&frame, words, false, paragraph, b)
            }
            Err(why) => self.skip(&e.name, why, e.line),
        }
    }

    /// The capital share of the face the STYLE record `style` names (docs/adr/8046 §3); a text naming none is
    /// Standard's. None for an SHX font or a file without the record.
    pub(super) fn capitals(&self, style: &str) -> Option<f64> {
        let key = if style.trim().is_empty() {
            "STANDARD".to_owned()
        } else {
            style.to_uppercase()
        };
        self.lib
            .text_records
            .get(&key)
            .and_then(super::super::styles::StyleRecord::capitals)
    }

    /// Where a text stands (docs/adr/0145 §7; `words` its decoded text): a
    /// justified one (72 and 73, an attribute's 72 and 74) on its alignment
    /// point, 11 (10 when the file has none), with that alignment; an aligned
    /// (72 = 3) or fitted (72 = 5) one from 10 towards 11, its height or its
    /// width factor worked out from its width in Arimo, and said. Its width
    /// factor is its 41 when that may be one (else 1, said). Why not, when it
    /// cannot be placed.
    pub(super) fn text_frame(
        &mut self,
        ctx: &Ctx,
        t: &Text<'_>,
        words: &str,
        e: &Parsed,
    ) -> Result<Frame, &'static str> {
        let raw = if t.height > 0.0 {
            t.height
        } else {
            self.lib
                .style_heights
                .get(&t.style.to_uppercase())
                .copied()
                .unwrap_or(0.0)
        };
        if !(raw > 0.0) {
            return Err("yazı yüksekliği yok");
        }
        // The file's height is its capitals' in its STYLE's face: KentOS's em over the face's share (docs/adr/8046 §3);
        // KentOS's own exactly while the file still has what it wrote.
        let share = self.capitals(t.style);
        let kept = e.meta.as_ref().and_then(|m| m.height);
        let mut height = super::super::capitals::back(raw, share, kept);
        let Some(m) = ocs(ctx, t.ext, t.p[2]) else {
            return Err(BAD_EXTRUSION);
        };
        // Its plane's Z (docs/adr/9407 decision 27): its point's, in its own plane.
        let z = Self::ocs_plane_z(ctx, t.ext, e, t.p);
        let mut width_factor = t.width;
        if !width_factor_ok(width_factor) {
            self.note(
                "Yazı genişliği (41)",
                "0'dan büyük ve en çok 100 olmayan genişlik çarpanı yerine 1 alındı",
                e.line,
            );
            width_factor = 1.0;
        }
        let start = v(t.p[0], t.p[1]);
        let second = t.p2.map(|q| v(q[0], q[1]));
        if t.halign == justify::ALIGNED || t.halign == justify::FIT {
            let mut rotation = t.rotation;
            let em = text_em(words);
            if let Some(q) = second {
                let run = hypot(q.x - start.x, q.y - start.y);
                if run > 0.0 && em > 0.0 {
                    rotation = deg(atan2(q.y - start.y, q.x - start.x));
                    if t.halign == justify::ALIGNED {
                        height = run / (em * width_factor);
                        self.note(
                            "Hizalı yazı (72 = 3)",
                            "iki noktasının arasına yerleşti; yüksekliği yazının Arimo'daki genişliğinden hesaplandı",
                            e.line,
                        );
                    } else {
                        width_factor = (run / (em * height)).min(MAX_WIDTH_FACTOR);
                        self.note(
                            "Sığdırılmış yazı (72 = 5)",
                            "iki noktasının arasına yerleşti; genişlik çarpanı yazının Arimo'daki genişliğinden hesaplandı",
                            e.line,
                        );
                    }
                }
            }
            return Ok(Frame {
                m,
                anchor: start,
                rotation,
                height,
                align: None,
                width_factor,
                z,
            });
        }
        let align = justify::align_of(t.halign, t.valign);
        // DXF writers write a justified text's start (10) as it draws it; where the text stands is 11. Another
        // program finds its baseline a share of the file's height (the capitals') under 11, KentOS a share of its em:
        // KentOS's point is that much higher (docs/adr/8046 §3), its own exactly while the file has it where KentOS put
        // it.
        let anchor = match align {
            Some(a) => {
                let at = second.unwrap_or(start);
                let up = crate::blocks::core_align(a).map_or(0.0, |c| c.up());
                let drop = super::super::capitals::drop(up, height, share);
                let kept_at = e.meta.as_ref().and_then(|m| m.at);
                let (x, y) = super::super::capitals::point_back(
                    (at.x, at.y),
                    crate::math::sin_cos_deg(t.rotation),
                    drop,
                    kept_at,
                );
                v(x, y)
            }
            None => start,
        };
        Ok(Frame {
            m,
            anchor,
            rotation: t.rotation,
            height,
            align,
            width_factor,
            z,
        })
    }

    /// An attribute definition (ATTDEF, docs/adr/0144 §7). In a block read as a
    /// definition it is one of the definition's attributes: its tag, prompt,
    /// default and modes (docs/adr/9510), placed as a text is (docs/adr/0145 §7:
    /// an aligned or fitted one measured by its default, else its tag); one
    /// without a tag, or with a tag taken before, is left out and said.
    /// Outside a definition (the drawing, an opened block) a constant one is
    /// the text it shows and any other is no drawing object: nothing, as ever
    /// (an insert's ATTRIBs carry the values).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn attribute_definition(
        &mut self,
        ctx: &Ctx,
        t: &Text<'_>,
        tag: &str,
        prompt: &str,
        mut options: kentos_contracts::AttributeOptions,
        lines: Option<&Kind>,
        b: EntityBase,
        e: &Parsed,
    ) {
        const WHAT: &str = "Blok öznitelik tanımı (ATTDEF)";
        let defines = self.defining && ctx.definition && ctx.tf.is_identity();
        if options.constant && !defines {
            if options.invisible {
                return;
            }
            self.note(
                "Sabit öznitelik (ATTDEF)",
                "değeri değişmeyen öznitelik yazı olarak alındı",
                e.line,
            );
            return self.text(
                ctx, t.ext, t.p, t.p2, t.height, t.rotation, t.text, t.halign, t.valign, t.width,
                t.style, b, e,
            );
        }
        if !defines {
            return;
        }
        let tag = tag.trim();
        if tag.is_empty() {
            return self.skip(WHAT, "etiketi yok", e.line);
        }
        // Docs/adr/4800: the name KentOS kept for a tag DXF's tags could not hold, while the file's tag is still it.
        let named = self.named.get(&tag.to_uppercase()).cloned();
        let tag = named.as_deref().unwrap_or(tag);
        if self.out.attributes.iter().any(|a| a.tag == tag) {
            let why = format!("“{tag}” etiketi blokta ikinci kez var; ilki alındı");
            return self.skip(WHAT, &why, e.line);
        }
        // A multiline one is as its embedded MTEXT stands (docs/adr/9510).
        if let Some(text) = lines.and_then(|l| self.lines_text(ctx, t.ext, l, e)) {
            let prompt = text_codes(&caret_decode(prompt));
            options.box_width = text.paragraph.box_width;
            // A definition without a default shows its tag.
            let default = (!t.text.trim().is_empty()).then(|| text.text.clone());
            self.out.attributes.push(AttributeDefinition {
                options,
                tag: tag.to_owned(),
                prompt: (!prompt.trim().is_empty()).then_some(prompt),
                value: default,
                p: text.p,
                height: text.height,
                rotation: text.rotation,
                align: text.align,
                width_factor: text.width_factor,
            });
            return;
        }
        options.multiline = false;
        let value = text_codes(&caret_decode(t.text));
        let words = if value.trim().is_empty() {
            tag.to_owned()
        } else {
            value.clone()
        };
        let placed = self.text_frame(ctx, t, &words, e).map(|f| {
            let mapped = mapped_text(f.m, f.anchor, f.rotation, f.height);
            (mapped, f)
        });
        match placed {
            Err(why) => self.skip(WHAT, why, e.line),
            Ok((None, _)) => self.skip(WHAT, BAD_EXTRUSION, e.line),
            Ok((Some((p, rotation, height, widen)), f)) => {
                let prompt = text_codes(&caret_decode(prompt));
                self.out.attributes.push(AttributeDefinition {
                    options,
                    tag: tag.to_owned(),
                    prompt: (!prompt.trim().is_empty()).then_some(prompt),
                    value: (!value.trim().is_empty()).then_some(value),
                    p,
                    height,
                    rotation,
                    align: f.align,
                    width_factor: width_factor_of(f.width_factor * widen),
                });
            }
        }
    }

    /// A multiline attribute's lines as a multi-line text.
    pub(super) fn lines(&mut self, ctx: &Ctx, ext: P3, lines: &Kind, b: EntityBase, e: &Parsed) {
        if let Kind::MText {
            p,
            height,
            attach,
            xdir,
            rotation,
            text,
            width,
            spacing,
            fill,
            style,
        } = lines
        {
            self.mtext(
                ctx, ext, *p, *height, *attach, *xdir, *rotation, text, *width, *spacing, *fill,
                style, b, e,
            );
        }
    }

    /// [`Self::lines`] as the text it is, nothing drawn.
    fn lines_text(
        &mut self,
        ctx: &Ctx,
        ext: P3,
        lines: &Kind,
        e: &Parsed,
    ) -> Option<kentos_contracts::TextEntity> {
        let start = self.out.entities.len();
        self.lines(ctx, ext, lines, base("0", None, None), e);
        let made = self
            .out
            .entities
            .pop()
            .filter(|_| self.out.entities.len() == start)?;
        match made {
            Entity::Text(t) => Some(t),
            _ => None,
        }
    }

    /// Where and how an insert of the block `name` shows its attributes away from their definitions (docs/adr/9510):
    /// a movable one's point, in the definition's coordinates, and each one's own text options, colour and weight.
    pub(super) fn shown_attributes(
        &mut self,
        ctx: &Ctx,
        insert: &Parsed,
        name: &str,
        placed: &Placed,
        attribs: &[Parsed],
    ) -> Shown {
        let mut out = Shown::default();
        let Some((base, defined)) = self.attribute_points.get(&name.to_uppercase()).cloned() else {
            return out;
        };
        let [sx, sy, _] = placed.scale;
        if sx == 0.0 || sy == 0.0 {
            return out;
        }
        let (own_color, own_weight) = (self.color_of(insert, ctx), self.weight_of(insert, ctx));
        for a in attribs {
            let Kind::Text {
                p,
                p2,
                height,
                rotation,
                text,
                halign,
                valign,
                width,
                style,
                tag,
                lines,
                locked,
                ..
            } = &a.kind
            else {
                continue;
            };
            let wanted = tag.trim().to_uppercase();
            let Some(d) = defined.iter().find(|d| d.file == wanted) else {
                continue;
            };
            let mut look = kentos_contracts::AttributeLook {
                text: None,
                color: self
                    .color_of(a, ctx)
                    // By block is the insert's own, as none is.
                    .filter(|c| {
                        own_color.as_ref() != Some(c) && c != kentos_contracts::colour::BY_BLOCK
                    }),
                line_weight: self.weight_of(a, ctx).filter(|w| own_weight != Some(*w)),
            };
            let multi = lines
                .as_deref()
                .and_then(|l| self.lines_text(ctx, a.common.extrusion, l, a));
            let seen = if let Some(t) = multi {
                Some((t.p, t.rotation, t.height, t.width_factor, t.align))
            } else if matches!(*halign, justify::ALIGNED | justify::FIT) {
                None
            } else {
                let words = text_codes(&caret_decode(text));
                // The width KentOS writes a definition's text of this value with (docs/adr/8046 §2) is no width of
                // its own.
                let fitted = super::super::writer::arial_fit(&words, false)
                    .map(|fit| (d.text.width_factor.unwrap_or(1.0) * fit * 1e6).round() / 1e6);
                let fitted = fitted.is_some_and(|w| (w - *width).abs() < 2e-6);
                let t = Text {
                    ext: a.common.extrusion,
                    p: *p,
                    p2: *p2,
                    height: *height,
                    rotation: *rotation,
                    text,
                    halign: *halign,
                    valign: *valign,
                    width: *width,
                    style,
                };
                self.text_frame(ctx, &t, &words, a).ok().and_then(|f| {
                    let (p, rotation, height, widen) =
                        mapped_text(f.m, f.anchor, f.rotation, f.height)?;
                    let factor = if fitted {
                        d.text.width_factor
                    } else {
                        width_factor_of(f.width_factor * widen)
                    };
                    Some((p, rotation, height, factor, f.align))
                })
            };
            let Some((world, rotation, height, width_factor, align)) = seen else {
                keep_look(&mut out, d, look);
                continue;
            };
            // The points compare only when both are the same corner of the text.
            if d.movable && !*locked && same_corner(d.text.align, align, sx * sy < 0.0) {
                note_moved(
                    &mut out.places,
                    (&d.tag, d.p),
                    world,
                    height * 1e-3,
                    (base, placed),
                );
            }
            // Its options in the definition's coordinates: only where the insert keeps a text's shape and reading.
            if sx > 0.0 && (sx - sy).abs() <= 1e-9 * sx {
                let t = kentos_contracts::AttributeText {
                    height: height / sx,
                    rotation: (rotation - placed.rotation).rem_euclid(360.0),
                    align,
                    width_factor,
                };
                look.text = (!same_text(&t, &d.text)).then_some(t);
            }
            keep_look(&mut out, d, look);
        }
        out
    }

    /// The tags a block's attribute definitions show (visible, not constant):
    /// an insert of it shows their ATTRIBs itself (docs/adr/0144 §7).
    pub(super) fn defined_tags(&self, name: &str) -> HashSet<String> {
        let Some(block) = self.lib.blocks.get(&name.to_uppercase()) else {
            return HashSet::new();
        };
        block
            .entities
            .iter()
            .filter_map(|x| match &x.kind {
                Kind::Text {
                    prompt: Some(_),
                    hidden: false,
                    constant: false,
                    tag,
                    ..
                } if !tag.trim().is_empty() => Some(tag.trim().to_owned()),
                _ => None,
            })
            .collect()
    }

    /// A text where `f` stands it; `mask`: over a mask of its own (an
    /// MTEXT's background fill; KentOS's data gives a TEXT's); `paragraph`:
    /// a multi-line text's box width (the file's, along its baseline),
    /// spacing and formats (docs/adr/0182 §5).
    pub(super) fn push_text(
        &mut self,
        f: &Frame,
        text: String,
        mask: bool,
        paragraph: Paragraph,
        b: EntityBase,
    ) {
        let Some((p, rotation, height, widen)) = mapped_text(f.m, f.anchor, f.rotation, f.height)
        else {
            return;
        };
        // The box widens as the baseline does: its height's scale times the widening (1 unturned, unscaled).
        let along = height / f.height * widen;
        self.push(Entity::Text(TextEntity {
            annotative: None,
            base: b,
            p,
            text,
            height,
            rotation,
            align: f.align,
            width_factor: width_factor_of(f.width_factor * widen),
            mask,
            label_of: None,
            label_scale: None,
            paragraph: Paragraph {
                box_width: paragraph.box_width.map(|w| w * along),
                ..paragraph
            }
            .into(),
            face: Default::default(),
            path: None,
            z: f.z,
        }));
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn mtext(
        &mut self,
        ctx: &Ctx,
        ext: P3,
        p: P3,
        height: f64,
        attach: i64,
        xdir: Option<P3>,
        rotation: Option<f64>,
        text: &str,
        width: f64,
        spacing: f64,
        fill: i64,
        style: &str,
        b: EntityBase,
        e: &Parsed,
    ) {
        let content = mtext_content(&caret_decode(text));
        if content.text.trim().is_empty() {
            return self.note(
                "Çok satırlı yazı (MTEXT)",
                "boş; çizilecek yazısı yok",
                e.line,
            );
        }
        let raw = if height > 0.0 {
            height
        } else {
            self.lib
                .style_heights
                .get(&style.to_uppercase())
                .copied()
                .unwrap_or(0.0)
        };
        if !(raw > 0.0) {
            return self.skip("Çok satırlı yazı (MTEXT)", "yazı yüksekliği yok", e.line);
        }
        // Its 40, line spacing and indents are in its capitals' height in its STYLE's face: KentOS's em, spacing and
        // indents over or times the share (docs/adr/8046 §3); KentOS's own exactly while the file has what it wrote.
        let share = self.capitals(style);
        let kept = e.meta.as_ref();
        let height = super::super::capitals::back(raw, share, kept.and_then(|m| m.height));
        // Direction: the x axis vector (world), else the rotation (radians) in the object plane.
        let dir = match (xdir, rotation) {
            (Some(x), _) if hypot(x[0], x[1]) > 0.0 => {
                let l = hypot(x[0], x[1]);
                v(x[0] / l, x[1] / l)
            }
            (_, Some(r)) => {
                let Some(o) = ocs_tf(ext, 0.0) else {
                    return self.skip("Çok satırlı yazı (MTEXT)", BAD_EXTRUSION, e.line);
                };
                let d = o.linear(v(cos(r), sin(r)));
                let l = hypot(d.x, d.y).max(f64::MIN_POSITIVE);
                v(d.x / l, d.y / l)
            }
            _ => v(1.0, 0.0),
        };
        let angle = deg(atan2(dir.y, dir.x));
        // Its attachment point is a share of the file's height (the capitals') over its first baseline in another
        // program, of KentOS's em in KentOS: KentOS's point is that much higher (docs/adr/8046 §3), its own exactly
        // while the file has it where KentOS put it.
        let drop =
            super::super::capitals::drop(super::super::capitals::attach_up(attach), height, share);
        let (ax, ay) = super::super::capitals::point_back(
            (p[0], p[1]),
            (dir.y, dir.x),
            drop,
            kept.and_then(|m| m.at),
        );
        // One multi-line text (docs/adr/0182 §5): its attachment point is its
        // box's (the first line's top, the box's middle or bottom; left,
        // centre or right), its width the box's, 44 its line spacing.
        // A text of one line KentOS wrote as an MTEXT for its mask (docs/adr/9503): its own place while the file's is
        // still the one it wrote.
        let one = kept
            .and_then(|m| m.one_line.as_deref())
            .and_then(|json| serde_json::from_str::<super::super::writer::OneLine>(json).ok())
            .filter(|o| {
                let turned = (o.rotation - angle).rem_euclid(360.0);
                (o.at.x, o.at.y, o.size) == (p[0], p[1], raw)
                    && (turned < 1e-9 || 360.0 - turned < 1e-9)
            });
        let (anchor, angle, height, align) = match one {
            Some(o) => (o.p, o.rotation, o.height, o.align),
            None => (v(ax, ay), angle, height, Some(justify::attachment(attach))),
        };
        let frame = Frame {
            m: ctx.tf,
            anchor,
            rotation: angle,
            height,
            align,
            width_factor: content.width_factor.unwrap_or(1.0),
            // Its point is in the world (docs/adr/9407 decision 27): its Z is its plane's while the plane is level.
            z: (ext[0] == 0.0 && ext[1] == 0.0)
                .then(|| Self::plane_z(ctx.full, e, p))
                .flatten(),
        };
        // Its layout (docs/adr/0324 §4): KentOS's own data whole (columns too) when the file has it and it holds,
        // else MTEXT's first paragraph format.
        let box_width = (width.is_finite() && width > 0.0).then_some(width);
        let kept_layout = e
            .meta
            .as_ref()
            .and_then(|m| m.layout.as_deref())
            .and_then(|json| serde_json::from_str::<kentos_contracts::ParagraphLayout>(json).ok())
            .filter(|l| !l.is_plain() && l.problem(box_width.is_some()).is_none());
        // MTEXT's paragraph format is in its 40s: KentOS's em times the share.
        let from_file = |l: kentos_contracts::ParagraphLayout| kentos_contracts::ParagraphLayout {
            indent: l
                .indent
                .map(|v| super::super::capitals::from_file(v, share)),
            left_indent: l
                .left_indent
                .map(|v| super::super::capitals::from_file(v, share)),
            tabs: l
                .tabs
                .iter()
                .map(|v| super::super::capitals::from_file(*v, share))
                .collect(),
            ..l
        };
        let layout = kept_layout
            .or(content.layout.map(from_file))
            .filter(|l| l.problem(box_width.is_some()).is_none())
            .map(Box::new);
        let paragraph = Paragraph {
            fields: kept_fields(e, &content.text),
            layout,
            box_width,
            line_spacing: (spacing.is_finite() && spacing > 0.0)
                .then(|| {
                    super::super::capitals::spacing_back(
                        spacing,
                        share,
                        kept.and_then(|m| m.spacing),
                    )
                })
                .flatten()
                .map(|s| s.clamp(MIN_LINE_SPACING, MAX_LINE_SPACING)),
            runs: content.runs,
        };
        // A background fill (90: 1 its colour, 2 the drawing's) is a mask; 16 is a frame alone.
        let mask = fill & 3 != 0;
        self.push_text(&frame, content.text, mask, paragraph, b);
        if !content.dropped.is_empty() {
            self.note(
                "Çok satırlı yazı (MTEXT)",
                &format!(
                    "biçimlendirmesinden kaldırılan: {}",
                    content.dropped.join(", ")
                ),
                e.line,
            );
        }
    }
}

/// Whether an ATTRIB's text options are its definition's, to what a file's digits and a font's measure leave.
fn same_text(a: &kentos_contracts::AttributeText, b: &kentos_contracts::AttributeText) -> bool {
    let turn = (a.rotation - b.rotation).rem_euclid(360.0);
    let (w, u) = (a.width_factor.unwrap_or(1.0), b.width_factor.unwrap_or(1.0));
    (a.height - b.height).abs() <= 1e-5 * b.height
        && turn.min(360.0 - turn) <= 1e-4
        && a.align == b.align
        && (w - u).abs() <= 1e-4
}

/// The insert's own look of the attribute, when it says something and can be kept.
fn keep_look(out: &mut Shown, d: &Defined, look: kentos_contracts::AttributeLook) {
    if !look.is_empty() && look.problem().is_none() {
        out.looks.insert(d.tag.clone(), look);
    }
}

/// Whether an insert's text with the alignment `seen` stands on the point its definition's `defined` names: in a
/// `mirrored` insert a text that stays readable is held by the corner across.
fn same_corner(
    defined: Option<kentos_contracts::TextAlign>,
    seen: Option<kentos_contracts::TextAlign>,
    mirrored: bool,
) -> bool {
    let shares = |a: Option<kentos_contracts::TextAlign>| {
        a.map_or((0.0, 0.0), |a| (a.along(), a.up().max(0.0)))
    };
    let ((a, u), (b, w)) = (shares(defined), shares(seen));
    defined == seen || mirrored && ((a == b && u + w == 1.0) || (a + b == 1.0 && u == w))
}

/// Keeps an attribute's point `world` in its definition's coordinates when it is farther than `far` (a thousandth of
/// its height) from where the definition puts it.
fn note_moved(
    out: &mut std::collections::BTreeMap<String, Vec2>,
    (name, at): (&str, Vec2),
    world: Vec2,
    far: f64,
    (base, placed): (Vec2, &Placed),
) {
    let (sn, cs) = crate::math::sin_cos_deg(placed.rotation);
    let [sx, sy, _] = placed.scale;
    let (x, y) = (world.x - placed.p[0], world.y - placed.p[1]);
    let local = v(
        base.x + (cs * x + sn * y) / sx,
        base.y + (cs * y - sn * x) / sy,
    );
    if hypot(local.x - at.x, local.y - at.y) * sx.abs().max(sy.abs()) > far {
        out.insert(name.to_owned(), local);
    }
}
