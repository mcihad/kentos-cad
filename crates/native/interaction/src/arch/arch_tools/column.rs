//! Kolon: the column tool (arch_tools.rs re-exports it).

use super::*;

// ── Kolon ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// Kolon.
#[derive(Clone, Debug)]
pub struct ColumnTool {
    pub(super) shape: ColumnShape,
    pub(super) width: f64,
    pub(super) depth: Option<f64>,
    /// An L's legs typed (docs/adr/0725 §3); none: half its sides.
    pub(super) legs: Option<[f64; 2]>,
    pub(super) turn: f64,
    /// Which point of its box stands where it is put (docs/adr/0725 §2).
    pub(super) anchor: ColumnAnchor,
    pub(super) tag: Option<String>,
    pub(super) hover: Option<Vec2>,
    pub(super) ask: Option<Ask>,
    pub(super) drawn: Preview,
    pub(super) why: Option<String>,
    pub(super) place: Option<String>,
    /// Dikme (docs/adr/8070 §8): a post, a member of type POST, of its own height and material.
    pub(super) post: bool,
    /// A post's own height; none: its storey's.
    pub(super) height: Option<f64>,
    /// A post's material; none: Betonarme, as a column's.
    pub(super) material: Option<String>,
}

impl Default for ColumnTool {
    fn default() -> Self {
        Self {
            shape: ColumnShape::Rect,
            width: 0.3,
            depth: Some(0.5),
            legs: None,
            turn: 0.0,
            anchor: ColumnAnchor::Center,
            tag: None,
            hover: None,
            ask: None,
            drawn: Preview::default(),
            why: None,
            place: None,
            post: false,
            height: None,
            material: None,
        }
    }
}

impl ColumnTool {
    pub fn new() -> Self {
        Self::default()
    }

    pub(super) fn depth_option(&self) -> (&'static str, &'static str) {
        if self.post {
            ("Kesit boyu", "O")
        } else {
            ("Boy", "Y")
        }
    }

    /// Dikme (docs/adr/8070 §8): 10/10 Çelik until changed, KentOS's own first values; its storey's height until one is
    /// typed.
    pub fn post() -> Self {
        Self {
            width: 0.1,
            depth: Some(0.1),
            post: true,
            material: Some("Çelik".into()),
            ..Self::default()
        }
    }

    /// Its name: Kolon or Dikme.
    pub(super) fn name(&self) -> &'static str {
        if self.post { "Dikme" } else { "Kolon" }
    }

    /// Its objects' layer kind (docs/adr/8008, 8070 §8).
    pub(super) fn kind(&self) -> crate::arch_layer::Kind {
        if self.post {
            crate::arch_layer::Kind::Post
        } else {
            crate::arch_layer::Kind::Column
        }
    }

    /// The crossing of two grids shown nearest `at` within reach: the grids' ids.
    pub(super) fn crossing_at(at: Vec2, cx: &Context<'_>) -> Option<[String; 2]> {
        let reach = cx.pick_tolerance() * CROSSING_REACH;
        let grids = grids_shown(cx);
        let mut best: Option<(f64, [String; 2])> = None;
        for (i, (_, ua, ea)) in grids.iter().enumerate() {
            for (_, ub, eb) in &grids[i + 1..] {
                for p in arch::grid_crossings(ea, eb) {
                    let d = kentos_num::hypot(p.x - at.x, p.y - at.y);
                    if d <= reach && best.as_ref().is_none_or(|(b, _)| d < *b) {
                        best = Some((d, [ua.clone(), ub.clone()]));
                    }
                }
            }
        }
        best.map(|(_, g)| g)
    }

    pub(super) fn round(&self) -> bool {
        self.shape == ColumnShape::Round
    }

    /// An L's legs: typed, else half its depth and half its width.
    pub(super) fn legs_now(&self) -> Option<[f64; 2]> {
        (self.shape == ColumnShape::LShape).then(|| {
            self.legs
                .unwrap_or([self.depth.unwrap_or(self.width) / 2.0, self.width / 2.0])
        })
    }

    pub(super) fn column(&self, at: Vec2, cx: &Context<'_>) -> NewColumn {
        NewColumn {
            at: Some(points::wire(at)),
            grids: Self::crossing_at(at, cx).map(|g| g.to_vec()),
            shape: (self.shape != ColumnShape::Rect).then_some(self.shape),
            width: self.width,
            depth: if self.round() { None } else { self.depth },
            legs: self.legs_now(),
            anchor: (self.anchor != ColumnAnchor::Center).then_some(self.anchor),
            rotation: (self.turn != 0.0).then_some(self.turn),
            tag: None,
            // Its inside darkened, as Mimarlar Odası asks of a bearing element on a plan (§14.5.3 i); at 1:20 its
            // concrete is TS 5319's SN46 instead (docs/adr/8014). A post is not the frame's: not darkened.
            fill: Some(!self.post),
            // A post's own height, material and type (docs/adr/8070 §8).
            height: self.height.filter(|_| self.post),
            material: self.material.clone().filter(|_| self.post),
            member: self.post.then(kentos_commands::Member::post),
            // Etkin kat (docs/adr/0713).
            arch: cx.new_arch(),
            ..NewColumn::default()
        }
    }

    pub(super) fn made(
        &self,
        columns: Vec<NewColumn>,
        crossings: Option<ColumnCrossings>,
        cx: &Context<'_>,
    ) -> ColumnsCreate {
        ColumnsCreate {
            // The columns' layer (docs/adr/8008); a post's Diğer (docs/adr/8070 §8).
            layer_id: crate::arch_layer::planned(&self.kind(), cx),
            columns,
            crossings,
            tag_start: self.tag.clone(),
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            expected_revision: None,
        }
    }

    pub(super) fn see(&mut self, cx: &Context<'_>) {
        self.drawn = Preview::default();
        self.why = None;
        self.place = None;
        let Some(at) = self.hover else { return };
        let input = self.made(vec![self.column(at, cx)], None, cx);
        let (made, why, _) = planned(columns_create::plan_in(cx.doc, &input), |p| p.columns);
        self.place = made.iter().find_map(|e| match e {
            Entity::Column(c) => c.column.place.clone(),
            _ => None,
        });
        drawn(&made, &mut self.drawn);
        self.why = why;
    }

    pub(super) fn write(&mut self, input: ColumnsCreate, cx: &mut Context<'_>) {
        let mut out = None;
        let kind = self.kind();
        crate::arch_layer::writing(&kind, cx, |layer, cx| {
            let input = ColumnsCreate {
                layer_id: layer.to_owned(),
                ..input
            };
            let result = columns_create::execute(&mut ExecutionContext::new(cx.doc), input);
            out = points::written(result, cx);
            out.is_some()
        });
        if let Some(out) = out {
            let n = out.ids.len();
            cx.say(
                Level::Success,
                format!("{n} {} konuldu.", self.kind().what()),
            );
            if let Some(t) = &self.tag {
                let mut next = t.clone();
                for _ in 0..n {
                    next = kentos_commands::next_label(&next);
                }
                self.tag = Some(next);
            }
        }
    }
}

impl Tool for ColumnTool {
    fn layer_kind(&self, _cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        Some(self.kind())
    }

    fn point_count(&self) -> usize {
        0
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn id(&self) -> &'static str {
        if self.post { POST_ID } else { COLUMN_ID }
    }

    fn label(&self) -> &'static str {
        self.name()
    }

    fn cursor(&self) -> Cursor {
        Cursor::Cross
    }

    fn prompt(&self) -> Prompt {
        if let Some(ask) = self.ask {
            return Prompt::new(self.name(), ask_words(ask)).option("Geri", "G");
        }
        let fmt = |v: f64| v.to_string();
        let mut p = Prompt::new(
            self.name(),
            if self.post {
                "dikmenin yerine tıklayın"
            } else {
                "kolonun merkezine ya da iki aksın kesişimine tıklayın"
            },
        )
        .option_with("Biçim", "B", self.shape.label())
        .option_with("En", "E", fmt(self.width));
        if !self.round() {
            let (label, key) = self.depth_option();
            p = p
                .option_with(label, key, self.depth.map_or_else(|| fmt(self.width), fmt))
                .option_with("Açı", "D", fmt(self.turn.to_degrees()));
        }
        if let Some([a, b]) = self.legs_now() {
            p = p.option_with("L kolları", "L", format!("{} {}", fmt(a), fmt(b)));
        }
        p = p.option_with("Hiza", "H", self.anchor.label());
        if self.post {
            // A post's own height and material (docs/adr/8070 §8).
            p = p
                .option_with(
                    "Yükseklik",
                    "Y",
                    self.height.map_or_else(|| "Kat".into(), fmt),
                )
                .option_with(
                    "Malzeme",
                    "M",
                    self.material.clone().unwrap_or_else(|| "Betonarme".into()),
                );
        }
        p = p.option_with(
            "İlk etiket",
            "K",
            self.tag.clone().unwrap_or_else(|| "Yok".into()),
        );
        if !self.post {
            p = p.option("Aks kesişimleri", "A");
        }
        p.option("Bitir", "Enter")
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.world);
        self.see(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.accept_point(p.world, cx);
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        let input = self.made(vec![self.column(p, cx)], None, cx);
        self.write(input, cx);
        self.see(cx);
        true
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let key = upper_tr(trim_white(text));
        if let Some(ask) = self.ask {
            if key == "G" {
                self.ask = None;
                return true;
            }
            match ask {
                Ask::Label => {
                    let t = trim_white(text);
                    self.tag = (!t.is_empty()).then(|| t.to_owned());
                }
                Ask::Turn => match parse_number(text) {
                    Some(d) => self.turn = d.to_radians(),
                    None => return true,
                },
                Ask::Legs => {
                    self.configure("L", text, cx);
                    return true;
                }
                Ask::OwnHeight => {
                    self.configure("Y", text, cx);
                    return true;
                }
                Ask::Material => {
                    self.configure("M", text, cx);
                    return true;
                }
                _ => match cx.typed_length(text).filter(|v| *v > 0.0) {
                    Some(v) if ask == Ask::Width => self.width = v,
                    Some(v) => self.depth = Some(v),
                    None => return true,
                },
            }
            self.ask = None;
            self.see(cx);
            return true;
        }
        match key.as_str() {
            // Dikdörtgen → Daire → L → Dikdörtgen.
            "B" => {
                self.shape = match self.shape {
                    ColumnShape::Rect => ColumnShape::Round,
                    ColumnShape::Round => ColumnShape::LShape,
                    ColumnShape::LShape => ColumnShape::Rect,
                }
            }
            "E" => self.ask = Some(Ask::Width),
            key if key == self.depth_option().1 && !self.round() => self.ask = Some(Ask::Depth),
            "D" if !self.round() => self.ask = Some(Ask::Turn),
            "L" if self.shape == ColumnShape::LShape => self.ask = Some(Ask::Legs),
            // The next of its box's nine points.
            "H" => {
                let all = ColumnAnchor::ALL;
                let at = all.iter().position(|a| *a == self.anchor).unwrap_or(0);
                self.anchor = all[(at + 1) % all.len()];
            }
            "K" => self.ask = Some(Ask::Label),
            "Y" | "Ü" if self.post => self.ask = Some(Ask::OwnHeight),
            "M" if self.post => self.ask = Some(Ask::Material),
            "A" if !self.post => {
                let grids: Vec<String> = grids_shown(cx).into_iter().map(|(_, u, _)| u).collect();
                if grids.len() < 2 {
                    cx.say(
                        Level::Warn,
                        "Kesişim için çizimde en az iki görünen aks olmalı.",
                    );
                    return true;
                }
                let crossings = ColumnCrossings {
                    grids,
                    shape: (self.shape != ColumnShape::Rect).then_some(self.shape),
                    width: self.width,
                    depth: if self.round() { None } else { self.depth },
                    legs: self.legs_now(),
                    anchor: (self.anchor != ColumnAnchor::Center).then_some(self.anchor),
                    rotation: (self.turn != 0.0).then_some(self.turn),
                    kind: None,
                    fill: None,
                    arch: cx.new_arch(),
                };
                let input = self.made(Vec::new(), Some(crossings), cx);
                self.write(input, cx);
            }
            _ => {
                if let Some(p) = cx.typed_point(text, None, self.hover) {
                    return self.accept_point(p, cx);
                }
                return false;
            }
        }
        self.see(cx);
        true
    }

    fn takes_words(&self) -> bool {
        self.ask.is_some()
    }

    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        self.ask.take().is_some()
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        let mut rows = vec![
            Setting::choice(
                "B",
                "Biçim",
                crate::tool_settings::choices(
                    &ColumnShape::ALL.map(|s| (s.name(), s.label())),
                    self.shape.name(),
                ),
            ),
            Setting::text(
                "E",
                if self.round() { "Çap" } else { "En" },
                f.length(self.width),
            ),
        ];
        if !self.round() {
            let (label, key) = self.depth_option();
            rows.push(Setting::text(
                key,
                label,
                f.length(self.depth.unwrap_or(self.width)),
            ));
        }
        if let Some([a, b]) = self.legs_now() {
            rows.push(Setting::text(
                "L",
                "L kolları",
                if self.legs.is_some() {
                    format!("{} {}", f.plain(a), f.plain(b))
                } else {
                    format!("Yarısı ({} {})", f.plain(a), f.plain(b))
                },
            ));
        }
        if !self.round() {
            rows.push(Setting::text(
                "D",
                "Açı",
                format!("{}°", crate::fixed(self.turn.to_degrees(), 2)),
            ));
        }
        rows.push(Setting::choice(
            "H",
            "Hiza",
            crate::tool_settings::choices(
                &ColumnAnchor::ALL.map(|a| (a.name(), a.label())),
                self.anchor.name(),
            ),
        ));
        if self.post {
            rows.push(Setting::text(
                "Y",
                "Yükseklik",
                self.height
                    .map_or_else(|| "Katın yüksekliği".into(), |h| f.length(h)),
            ));
            rows.push(Setting::text(
                "M",
                "Malzeme",
                self.material.clone().unwrap_or_else(|| "Betonarme".into()),
            ));
        }
        rows.push(Setting::text(
            "K",
            "İlk etiket",
            self.tag.clone().unwrap_or_else(|| "Yok".into()),
        ));
        rows.push(if self.post {
            Setting::hint(
                "T",
                "Dikme",
                "Pergola, saçak ya da cephe dikmesi: çerçevenin kolonu değildir, IFC'de eleman (dikme) olarak yazılır. \
                 Yüksekliği boşsa katın yüksekliğidir.",
            )
        } else {
            Setting::hint(
                "T",
                "Kolon",
                "Tıklanan nokta kolonun hiza noktasıdır; iki aksın kesişimine yakın tıklanırsa kolon o noktasıyla \
                 kesişime bağlanır, aks taşınınca izler. L kolonun kolları kutusunun alt ve sol yanıdır.",
            )
        });
        if let Some(why) = &self.why {
            rows.push(Setting::notice("W", "Konamıyor", why.clone()));
        }
        rows
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        self.settings(&Format::default())
            .into_iter()
            .find(|s| s.key == key)
            .map_or_else(Vec::new, |s| s.choices)
    }

    fn choose_option(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        self.configure(key, value, cx)
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let words = upper_tr(trim_white(value));
        let ok = match key {
            "B" => match ColumnShape::ALL
                .iter()
                .find(|s| s.name() == value || upper_tr(s.label()) == words)
            {
                Some(s) => {
                    self.shape = *s;
                    true
                }
                None => false,
            },
            "H" => match ColumnAnchor::ALL
                .iter()
                .find(|a| a.name() == value || upper_tr(a.label()) == words)
            {
                Some(a) => {
                    self.anchor = *a;
                    true
                }
                None => false,
            },
            key if key == "E" || key == self.depth_option().1 => {
                match cx.typed_length(value).filter(|v| v.is_finite() && *v > 0.0) {
                    Some(v) if key == "E" => {
                        self.width = v;
                        true
                    }
                    Some(v) => {
                        self.depth = Some(v);
                        true
                    }
                    None => false,
                }
            }
            "L" => {
                if words.is_empty() || words.starts_with("YARI") {
                    self.legs = None;
                    true
                } else {
                    let read: Option<Vec<f64>> = value
                        .split(|c: char| c.is_whitespace() || c == ';')
                        .filter(|t| !t.is_empty())
                        .map(|t| cx.typed_length(t).filter(|v| v.is_finite() && *v > 0.0))
                        .collect();
                    match read.as_deref() {
                        Some([a, b]) => {
                            self.legs = Some([*a, *b]);
                            true
                        }
                        Some([a]) => {
                            self.legs = Some([*a, *a]);
                            true
                        }
                        _ => false,
                    }
                }
            }
            "D" => match parse_number(trim_white(value).trim_end_matches('°'))
                .filter(|v| v.is_finite())
            {
                Some(d) => {
                    self.turn = d.to_radians();
                    true
                }
                None => false,
            },
            "K" => {
                let t = trim_white(value);
                self.tag = (!t.is_empty() && words != "YOK").then(|| t.to_owned());
                true
            }
            // A post's own height (docs/adr/8070 §8): empty or Kat its storey's.
            "Y" | "Ü" if self.post => {
                if words.is_empty() || words.starts_with("KAT") {
                    self.height = None;
                    true
                } else {
                    match cx.typed_length(value).filter(|v| v.is_finite() && *v > 0.0) {
                        Some(v) => {
                            self.height = Some(v);
                            true
                        }
                        None => false,
                    }
                }
            }
            "M" if self.post => {
                let t = trim_white(value);
                self.material = (!t.is_empty() && words != "BETONARME").then(|| t.to_owned());
                true
            }
            _ => false,
        };
        if ok {
            self.ask = None;
            self.see(cx);
        } else {
            cx.say(
                Level::Warn,
                match key {
                    "Y" | "Ü" if self.post => "Dikmenin yüksekliği sıfırdan büyük bir uzunluk olmalı; boş: katın yüksekliği.",
                    "L" => "L kolonun iki kolunu sıfırdan büyük uzunluklar olarak boşlukla yazın (0.25 0.30); boş: yarısı.",
                    "E" | "O" | "Y" => "Kolon ölçüsü sıfırdan büyük bir uzunluk olmalı.",
                    "D" => "Dönüşü derece olarak bir sayıyla yazın; örneğin 30.",
                    _ => "Geçerli bir değer seçin.",
                },
            );
        }
        ok
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut out = self.drawn.clone();
        let name = self.name();
        out.tag = self.hover.map(|at| Tag {
            at,
            lines: match (&self.why, &self.place) {
                (Some(why), _) => vec![name.into(), why.clone()],
                (None, Some(p)) => vec![format!("{name} · {p}")],
                _ => vec![name.into()],
            },
        });
        out.tag_tone = if self.why.is_some() {
            Tone::Danger
        } else {
            Tone::Accent
        };
        out
    }
}
