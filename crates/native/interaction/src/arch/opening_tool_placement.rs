//! Ephemeral precision-placement controls for the existing opening tools.
//! Geometry and measurements come from the native creation plan.
use super::*;
use crate::tool_settings::choices;
use kentos_commands::{OpeningDistanceReference as Reference, OpeningFields, OpeningFrom};

#[derive(Clone, Debug, Default)]
pub(super) struct Placement {
    pub from: OpeningFrom,
    pub reference: Reference,
    pub two_points: bool,
    pub copy: bool,
    pub first: Option<(Slot, Vec2)>,
    pub format: Format,
    pub info: Vec<String>,
    pub side_point: Option<Vec2>,
}
impl Placement {
    pub fn method_label(&self) -> &'static str {
        if self.copy {
            "Örnekten al"
        } else if self.two_points {
            "İki pervaz"
        } else {
            "Tek tık"
        }
    }
    pub fn end_label(&self) -> &'static str {
        match self.from {
            OpeningFrom::Near => "Yakın uç",
            OpeningFrom::Start => "Başlangıç",
            OpeningFrom::End => "Bitiş",
        }
    }
    pub fn reference_label(&self) -> &'static str {
        match self.reference {
            Reference::Jamb => "Yakın pervaz",
            Reference::Center => "Merkez",
            Reference::Hinge => "Menteşe",
        }
    }
}
impl OpeningTool {
    pub(super) fn placement_choices(&self, key: &str) -> Option<Vec<OptionChoice>> {
        let p = &self.placement;
        Some(match key {
            "B" => choices(
                &[
                    ("single", "Tek tık"),
                    ("two", "İki pervaz"),
                    ("copy", "Örnekten al"),
                ],
                if p.copy {
                    "copy"
                } else if p.two_points {
                    "two"
                } else {
                    "single"
                },
            ),
            "F" => choices(
                &[
                    ("near", "Yakın uç"),
                    ("start", "Başlangıç"),
                    ("end", "Bitiş"),
                ],
                match p.from {
                    OpeningFrom::Near => "near",
                    OpeningFrom::Start => "start",
                    OpeningFrom::End => "end",
                },
            ),
            "R" => choices(
                &[
                    ("jamb", "Yakın pervaz"),
                    ("center", "Merkez"),
                    ("hinge", "Menteşe"),
                ],
                match p.reference {
                    Reference::Jamb => "jamb",
                    Reference::Center => "center",
                    Reference::Hinge => "hinge",
                },
            ),
            _ => return None,
        })
    }
    pub(super) fn placement_input(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        let value = match key {
            "G" if self.placement.copy => return self.placement_configure("B", "single", cx),
            "B" => {
                if self.placement.two_points {
                    "copy"
                } else if self.placement.copy {
                    "single"
                } else {
                    "two"
                }
            }
            "F" => match self.placement.from {
                OpeningFrom::Near => "start",
                OpeningFrom::Start => "end",
                OpeningFrom::End => "near",
            },
            "R" => match self.placement.reference {
                Reference::Jamb => "center",
                Reference::Center => "hinge",
                Reference::Hinge => "jamb",
            },
            _ => return false,
        };
        self.placement_configure(key, value, cx)
    }
    pub(super) fn placement_configure(
        &mut self,
        key: &str,
        value: &str,
        cx: &mut Context<'_>,
    ) -> bool {
        match (key, value) {
            ("B", "single" | "two" | "copy") => {
                self.placement.first = None;
                self.placement.two_points = value == "two";
                self.placement.copy = value == "copy";
            }
            ("F", "near" | "start" | "end") => {
                self.placement.from = match value {
                    "start" => OpeningFrom::Start,
                    "end" => OpeningFrom::End,
                    _ => OpeningFrom::Near,
                }
            }
            ("R", "jamb" | "center" | "hinge") => {
                self.placement.reference = match value {
                    "center" => Reference::Center,
                    "hinge" => Reference::Hinge,
                    _ => Reference::Jamb,
                }
            }
            ("A", _) => {
                let Some(slot) = value.parse().ok().and_then(|uid| cx.doc.slot_of(uid)) else {
                    return false;
                };
                return self.take_sample(slot, cx);
            }
            _ => return false,
        }
        self.ask = None;
        self.see(cx);
        true
    }
    pub(super) fn sample_at(&self, at: Vec2, cx: &Context<'_>) -> Option<Slot> {
        cx.spatial.hits(at, cx.pick_tolerance()).into_iter().find(
            |s| matches!(cx.doc.get(*s),Some(Entity::Opening(o)) if o.opening.form==self.form),
        )
    }
    pub(super) fn take_sample(&mut self, slot: Slot, cx: &mut Context<'_>) -> bool {
        let Some(Entity::Opening(o)) = cx
            .doc
            .get(slot)
            .filter(|e| matches!(e,Entity::Opening(o) if o.opening.form==self.form))
        else {
            return false;
        };
        if let Some(style) = &o.opening.style
            && !builtin_opening_types()
                .iter()
                .any(|t| &t.id == style && t.form == self.form)
        {
            cx.say(
                Level::Warn,
                "Örneğin kayıtlı açıklık türü bulunamıyor; mevcut ayarlar korundu.",
            );
            return false;
        }
        self.kind = o.opening.style.clone();
        self.width = Some(o.opening.width);
        self.placement.copy = false;
        self.placement.two_points = false;
        self.placement.first = None;
        self.see(cx);
        cx.say(
            Level::Success,
            "Örnekten tür ve genişlik alındı; yerleştirilecek duvarı seçin.",
        );
        true
    }
    pub(super) fn describe(&mut self, o: &OpeningFields, cx: &Context<'_>) {
        let f = &self.placement.format;
        if let Some(m) = kentos_native_application::opening_placement::measure(cx.doc, o) {
            self.placement
                .info
                // The opening's width, as its panel names it (docs/adr/8003); “Duvar · En” read as the wall's.
                .push(format!("Genişlik {}", f.length(m.width)));
            self.placement.info.push(format!(
                "Net köşe payı: Baş {} · Son {}",
                f.length(m.start_clear),
                f.length(m.end_clear)
            ));
            if self.form == OpeningForm::Door {
                self.placement.info.push(format!(
                    "Açılma: {} · Menteşe: {}",
                    match o.side {
                        OpeningSide::Left => "Sol",
                        OpeningSide::Right => "Sağ",
                    },
                    if o.hand == OpeningHand::Start {
                        "Baş"
                    } else {
                        "Son"
                    }
                ));
            }
            // A special door's drum, pockets and clear width (docs/adr/0777).
            if self.form == OpeningForm::Door && o.operation.is_special() {
                let s = o.sizes();
                let mut parts = Vec::new();
                if let Some(d) = s.drum {
                    parts.push(format!("Tambur {}", f.length(d)));
                }
                for p in &s.pockets {
                    parts.push(format!(
                        "Cep {} {}",
                        f.length(p.length),
                        if p.at_end { "sonda" } else { "başta" }
                    ));
                }
                if let Some(c) = s.clear {
                    parts.push(format!("Net geçiş {}", f.length(c)));
                }
                self.placement
                    .info
                    .push(format!("{}: {}", o.operation.label(), parts.join(" · ")));
            }
            // A three- or four-leaf sliding door's layout, tracks and clear width (docs/adr/0792 §1).
            if self.form == OpeningForm::Door
                && o.operation == kentos_commands::OpeningOperation::Slide
                && o.leaves > 2
            {
                let s = o.sizes();
                let mut parts = Vec::new();
                if let (Some(p), Some(t)) = (&s.panels, s.tracks) {
                    parts.push(format!("{p} · {t} ray"));
                }
                if let Some(c) = s.clear {
                    parts.push(format!("Net geçiş {}", f.length(c)));
                }
                self.placement.info.push(format!(
                    "{} {} kanat: {}",
                    o.operation.label(),
                    o.leaves,
                    parts.join(" · ")
                ));
            }
            // A niche's or flue's place across its wall (docs/adr/0719).
            if let Some((near, far)) = o.recess_in(m.thickness) {
                let face = match o.side {
                    OpeningSide::Left => "Sol yüz",
                    OpeningSide::Right => "Sağ yüz",
                };
                self.placement.info.push(if o.form == OpeningForm::Flue {
                    format!(
                        "{face} · yüzden {} · derinlik {}",
                        f.length(near),
                        f.length(far - near)
                    )
                } else {
                    format!(
                        "{face} · derinlik {} / duvar {}",
                        f.length(far),
                        f.length(m.thickness)
                    )
                });
            }
        }
        // Whether plan cuts it: a window, a bare opening, a niche or a flue only across the project's cut height
        // (docs/adr/0719 §2, 3012).
        if o.form.cut_by_height() {
            let cut = cx.doc.settings().plan_cut();
            self.placement.info.push(if o.cut_in_plan(cut) {
                format!("Planda kesilir ({} kesme yüksekliği)", f.length(cut))
            } else {
                format!(
                    "Planda kesik çizgi: kesme yüksekliği ({}) dışında",
                    f.length(cut)
                )
            });
        }
    }
}

impl OpeningTool {
    pub(super) fn placement_settings(&self, f: &Format) -> Vec<crate::tool_settings::Setting> {
        use crate::tool_settings::{Setting, choices};
        let Some(kind) = builtin_opening_types()
            .into_iter()
            .find(|t| self.kind.as_ref() == Some(&t.id))
            .or_else(|| {
                builtin_opening_types()
                    .into_iter()
                    .find(|t| t.form == self.form)
            })
        else {
            return Vec::new();
        };
        let mut distance =
            Setting::text("U", "Uçtan uzaklık", f.length(self.distance.unwrap_or(0.0)));
        distance.editable = !self.middle;
        let mut rows = vec![
            Setting::choice("T", "Tür", self.option_choices("T")),
            // Numara (docs/adr/0714): Otomatik, a number to start at, Yok.
            Setting::text("N", "Numara", self.number_shown()),
            Setting::text("E", "Genişlik", f.length(self.width.unwrap_or(kind.width))),
            Setting::choice(
                "O",
                "Yerleştirme",
                choices(
                    &[
                        ("free", "Serbest"),
                        ("distance", "Uçtan uzaklık"),
                        ("center", "Ortala"),
                    ],
                    if self.middle {
                        "center"
                    } else if self.distance.is_some() {
                        "distance"
                    } else {
                        "free"
                    },
                ),
            ),
            distance,
        ];
        rows.insert(0, Setting::choice("B", "Yöntem", self.option_choices("B")));
        rows.push(Setting::choice("F", "Duvar ucu", self.option_choices("F")));
        rows.push(Setting::choice(
            "R",
            "Ölçü noktası",
            self.option_choices("R"),
        ));
        if self.placement.two_points || self.placement.copy {
            rows.retain(|row| !matches!(row.key, "E" | "O" | "U" | "F" | "R"));
        } else if self.middle {
            // The remembered offset does not apply to a centred opening.
            rows.retain(|row| !matches!(row.key, "U" | "F" | "R"));
        }
        // A niche's or flue's depth and face, a flue's distance from it; a form plan cuts by its heights its sill and
        // head (docs/adr/0719).
        if self.form.is_recess() {
            rows.push(Setting::text("D", "Derinlik", self.depth_shown()));
            rows.push(Setting::choice("Y", "Yüz", self.option_choices("Y")));
            if self.form == OpeningForm::Flue {
                rows.push(Setting::text("Z", "Yüzden uzaklık", self.inset_shown()));
            }
        }
        if self.by_height() {
            rows.push(Setting::text("L", "Alt kot", self.height_shown(true)));
            rows.push(Setting::text("Ü", "Üst kot", self.height_shown(false)));
        }
        if self.form == OpeningForm::Door {
            rows.push(Setting::choice(
                "Y",
                "Açılma yanı",
                self.option_choices("Y"),
            ));
            rows.push(Setting::choice(
                "M",
                "Menteşe",
                choices(
                    &[("start", "Baş"), ("end", "Son")],
                    if self.hand == OpeningHand::Start {
                        "start"
                    } else {
                        "end"
                    },
                ),
            ));
        }
        rows
    }
    pub(super) fn apply_settings(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        if key == "N" {
            return self.set_numbering(value, cx);
        }
        if matches!(key, "B" | "F" | "R" | "A") {
            return self.placement_configure(key, value, cx);
        }
        if matches!(key, "T" | "Y") {
            return self.choose_option(key, value, cx);
        }
        if matches!(key, "D" | "Z" | "L" | "Ü") {
            return self.configure_height(key, value, cx);
        }
        match (key, value) {
            ("O", "free" | "distance" | "center") => {
                self.middle = value == "center";
                if value == "free" {
                    self.distance = None;
                }
                if value == "distance" {
                    self.distance = Some(self.distance.unwrap_or(0.0));
                }
            }
            ("M", "start" | "end") if self.form == OpeningForm::Door => {
                self.hand = if value == "start" {
                    OpeningHand::Start
                } else {
                    OpeningHand::End
                };
            }
            ("E" | "U", _) => {
                let Some(v) = cx.typed_length(value).filter(|v| v.is_finite()) else {
                    cx.say(Level::Warn, "Bir uzunluk yazın: 900mm veya 0.9m gibi.");
                    return false;
                };
                if (key == "E" && !(v > 0.0 && v <= 100.0)) || (key == "U" && v < 0.0) {
                    cx.say(
                        Level::Warn,
                        "Genişlik 0–100 m arasında, uzaklık sıfır veya pozitif olmalı.",
                    );
                    return false;
                }
                if key == "E" {
                    self.width = Some(v);
                } else {
                    // In the visible field zero is a real flush-to-end distance.
                    // Legacy command-line U / 0 still clears its old offset mode.
                    self.distance = Some(v);
                }
            }
            _ => return false,
        }
        self.see(cx);
        true
    }
}

impl OpeningTool {
    /// Derinlik, Yüzden uzaklık, Alt kot or Üst kot given in the settings: a length; Yüzden's “Ortada” (or empty)
    /// centres a flue, Alt's and Üst's “Türün” (or empty) takes the type's again.
    fn configure_height(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let folded = trim_white(value).to_lowercase();
        let back = folded.is_empty() || folded.ends_with("türün") || folded == "ortada";
        let ask = match key {
            "D" => Ask::Depth,
            "Z" => Ask::Inset,
            "L" => Ask::Sill,
            _ => Ask::Head,
        };
        if back {
            match ask {
                Ask::Depth => self.depth = None,
                Ask::Inset => self.inset = Some(None),
                Ask::Sill => self.sill = None,
                _ => self.head = None,
            }
            self.see(cx);
            return true;
        }
        let Some(v) = cx.typed_length(value).filter(|v| v.is_finite()) else {
            cx.say(Level::Warn, "Bir uzunluk yazın: 10cm veya 0.10m gibi.");
            return false;
        };
        if !self.take_height(ask, v, cx) {
            return false;
        }
        self.see(cx);
        true
    }
}

/// Keep a native refusal readable beside the pointer at large UI text sizes.
/// The full diagnostic is preserved, with breaks only at word boundaries.
pub(super) fn error_lines(label: &str, why: &str) -> Vec<String> {
    let mut lines = vec![label.to_owned()];
    let mut line = String::new();
    let mut length = 0;
    for word in why.split_whitespace() {
        let count = word.chars().count();
        if length > 0 && length + count + 1 > 64 {
            lines.push(std::mem::take(&mut line));
            length = 0;
        }
        if length > 0 {
            line.push(' ');
            length += 1;
        }
        line.push_str(word);
        length += count;
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}
