//! Parsellere böl (docs/adr/9255 §18): a block of the zoning plan laid out in parcels through
//! `cad.zoning.parcels.layout`. With the cursor over a block its parcels are shown, worked out by the command's own
//! plan, those below the regulation's least in the danger tone, their count beside the cursor; a click writes them in
//! one step “Parsellere böl”, the block's parcels of before taken away. The tool stays for the next block.
//!
//! - **Yöntem (Y)** strips square to the front, the box method (§51) or the skeleton method (§54); **Cephe (C)** a
//!   parcel's frontage; **Sıra (S)** one row or two; **Artık (A)** shared out, to the last parcel or a parcel of its
//!   own; **Cephe kenarı (K)** the longest edge facing a road, or the edge nearest the cursor. A setting the method does
//!   not read is not shown: rows and the front edge are the strips', the parcel's area not the skeleton's.
//!
//! The preview is worked out again only when the block, the drawing or the command changes (the skeleton is dearer
//! than a pointer move).

use kentos_commands::{CommandResult, Entity, ParcelMethod, ParcelRemainder, ZoningParcelsLayout};
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::zoning_layout;
use kentos_native_application::zoning_roads::number_text;

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::plan_brush;
use crate::plan_road_axis::ring_points;
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{Area, Context, Cursor, Flow, Memory, Pointer, Preview, Tag, Tone, Tool};
use crate::tool_settings::{Setting, choices};

/// Parsellere böl's id: its command is `tool.planParcels`.
pub const ID: &str = "planParcels";
pub const LABEL: &str = "Parsellere böl";

/// The remainders, by `Memory::plan_parcel_remainder`: what is typed, the name, the command's.
pub const REMAINDERS: [(&str, &str, ParcelRemainder); 3] = [
    ("esit", "Eşit cephe", ParcelRemainder::Spread),
    ("son", "Son parsele", ParcelRemainder::Last),
    ("ayri", "Ayrı parsel", ParcelRemainder::Separate),
];

/// The parcels a block would have: their rings, which are short, how many.
#[derive(Clone, Debug, Default)]
struct Ghost {
    rings: Vec<Vec<Vec2>>,
    short: Vec<bool>,
}

/// What the preview was worked out from: the block, the drawing's revision and the command.
type Worked = (kentos_domain::Slot, u64, ZoningParcelsLayout);

/// Parsellere böl.
#[derive(Clone, Debug, Default)]
pub struct PlanParcels {
    hover: Option<Vec2>,
    block: Option<kentos_domain::Slot>,
    seen: Option<Memory>,
    ghost: Option<Ghost>,
    worked: Option<Worked>,
}

/// The method Parsellere böl lays out by.
fn method_of(m: &Memory) -> ParcelMethod {
    if m.plan_parcel_skeleton {
        ParcelMethod::Skeleton
    } else if m.plan_parcel_box {
        ParcelMethod::Box
    } else {
        ParcelMethod::Strips
    }
}

impl PlanParcels {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some(*cx.memory);
    }

    fn memory(&self) -> Memory {
        self.seen.unwrap_or_default()
    }

    /// The edge of the block's ring nearest `p`: its index.
    fn nearest_edge(e: &Entity, p: Vec2) -> Option<u32> {
        let Entity::Polygon(poly) = e else {
            return None;
        };
        let n = poly.pts.len();
        (0..n)
            .map(|i| {
                let (a, b) = (poly.pts[i], poly.pts[(i + 1) % n]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let l2 = dx * dx + dy * dy;
                let k = if l2 > 0.0 {
                    (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                (
                    i,
                    kentos_num::hypot(p.x - (a.x + k * dx), p.y - (a.y + k * dy)),
                )
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .and_then(|(i, _)| u32::try_from(i).ok())
    }

    fn command(
        &self,
        slot: kentos_domain::Slot,
        p: Vec2,
        cx: &Context<'_>,
    ) -> Option<ZoningParcelsLayout> {
        let e = cx.doc.get(slot)?;
        let m = self.memory();
        Some(ZoningParcelsLayout {
            block: crate::edge::uid(cx.doc, slot),
            front: if m.plan_parcel_near {
                Self::nearest_edge(e, p)
            } else {
                None
            },
            frontage: m.plan_parcel_frontage,
            // The skeleton cuts by the frontage alone.
            area: (m.plan_parcel_area > 0.0 && method_of(&m) != ParcelMethod::Skeleton)
                .then_some(m.plan_parcel_area),
            corner_wider: m.plan_parcel_corner,
            method: method_of(&m),
            rows: m.plan_parcel_rows.clamp(1, 2),
            remainder: REMAINDERS[usize::from(m.plan_parcel_remainder).min(REMAINDERS.len() - 1)].2,
            expected_revision: None,
        })
    }

    fn work_out(&mut self, p: Vec2, cx: &Context<'_>) {
        self.block = plan_brush::area_at(p, cx);
        let input = self
            .block
            .and_then(|s| self.command(s, p, cx).map(|i| (s, i)));
        let key = input
            .as_ref()
            .map(|(s, i)| (*s, cx.doc.revision(), i.clone()));
        if key.is_some() && key == self.worked {
            return;
        }
        self.worked = key;
        self.ghost =
            input
                .map(|(_, i)| i)
                .and_then(|input| match zoning_layout::plan_in(cx.doc, &input) {
                    CommandResult::Completed { output, .. } => Some(Ghost {
                        rings: output
                            .entities
                            .iter()
                            .filter_map(|e| match e {
                                Entity::Polygon(q) => {
                                    Some(ring_points(&q.pts, q.bulges.as_deref()))
                                }
                                _ => None,
                            })
                            .collect(),
                        short: output
                            .numbers
                            .iter()
                            .map(|n| output.short.contains(n))
                            .collect(),
                    }),
                    _ => None,
                });
    }

    fn write(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(slot) = plan_brush::area_at(p, cx) else {
            cx.say(
                Level::Warn,
                "Tıklanan yerde ada yok; parsellenecek adanın içine tıklayın. Burası ada değilse önce Ada ile tanımlayın.",
            );
            return;
        };
        let Some(input) = self.command(slot, p, cx) else {
            return;
        };
        let result = zoning_layout::execute(
            &mut kentos_native_application::ExecutionContext::new(cx.doc),
            input,
        );
        if let Some(out) = points::written(result, cx) {
            let mut said = format!("Ada {} parsele bölündü.", out.numbers.len());
            if out.removed > 0 {
                said.push_str(&format!(" Önceki {} parsel kaldırıldı.", out.removed));
            }
            cx.say(Level::Success, said);
        }
        self.work_out(p, cx);
    }

    fn set(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let v = trim_white(value);
        let taken = match key {
            "W" => {
                cx.memory.plan_parcel_corner = v == "yes";
                true
            }
            "Y" => match v {
                "strips" | "Şerit" => {
                    cx.memory.plan_parcel_box = false;
                    cx.memory.plan_parcel_skeleton = false;
                    true
                }
                "box" | "Kutu" => {
                    cx.memory.plan_parcel_box = true;
                    cx.memory.plan_parcel_skeleton = false;
                    true
                }
                "skeleton" | "İskelet" => {
                    cx.memory.plan_parcel_skeleton = true;
                    true
                }
                _ => false,
            },
            // A parcel's area: “500”, “500 m²”; empty or 0: by the frontage.
            "L" => {
                let words = v
                    .trim_end_matches("m²")
                    .trim_end_matches("m2")
                    .trim()
                    .replace(',', ".");
                match if words.is_empty() {
                    Ok(0.0)
                } else {
                    words.parse::<f64>()
                } {
                    Ok(a) if a.is_finite() && (0.0..=1_000_000.0).contains(&a) => {
                        cx.memory.plan_parcel_area = a;
                        true
                    }
                    _ => false,
                }
            }
            "C" => match cx.typed_length(v.trim_end_matches('m').trim()) {
                Some(w) if w > 0.0 && w <= 2000.0 => {
                    cx.memory.plan_parcel_frontage = w;
                    true
                }
                _ => false,
            },
            "S" => match v {
                "1" | "2" => {
                    cx.memory.plan_parcel_rows = if v == "1" { 1 } else { 2 };
                    true
                }
                _ => false,
            },
            "A" => match REMAINDERS.iter().position(|(t, l, _)| *t == v || *l == v) {
                Some(i) => {
                    cx.memory.plan_parcel_remainder = i as u8;
                    true
                }
                None => false,
            },
            "K" => {
                cx.memory.plan_parcel_near = v == "near" || v == "İmlece en yakın";
                true
            }
            _ => false,
        };
        if !taken {
            cx.say(
                Level::Warn,
                "Değer okunamadı: cepheyi metre olarak, sırayı 1 ya da 2 olarak yazın.",
            );
        }
        self.see(cx);
        if let Some(h) = self.hover {
            self.work_out(h, cx);
        }
        taken
    }
}

impl Tool for PlanParcels {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        let m = self.memory();
        Prompt::new(LABEL, "parsellenecek adaya tıklayın").option_with(
            "Cephe",
            "C",
            format!("{} m", number_text(m.plan_parcel_frontage)),
        )
    }

    fn point_count(&self) -> usize {
        0
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if crate::plan_brush::said_no_blocks(cx) {
            return Flow::Exit;
        }
        self.see(cx);
        Flow::Stay
    }

    fn snaps(&self) -> bool {
        false
    }

    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn document_changed(&mut self, cx: &Context<'_>) {
        if let Some(h) = self.hover {
            self.work_out(h, cx);
        }
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        self.write(p, cx);
        true
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.hover = Some(p.raw);
        self.work_out(p.raw, cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.write(p.raw, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        match cx.typed_point(text, None, self.hover) {
            Some(p) => self.accept_point(p, cx),
            None => false,
        }
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        let m = self.memory();
        let remainder =
            REMAINDERS[usize::from(m.plan_parcel_remainder).min(REMAINDERS.len() - 1)].0;
        let items: Vec<(&str, &str)> = REMAINDERS.iter().map(|(t, l, _)| (*t, *l)).collect();
        let method = method_of(&m);
        let mut out = vec![
            Setting::choice(
                "Y",
                "Yöntem",
                choices(
                    &[
                        ("strips", "Şerit (cepheye dik)"),
                        ("box", "Kutu (düzensiz ada)"),
                        ("skeleton", "İskelet (her parsel yola)"),
                    ],
                    match method {
                        ParcelMethod::Strips => "strips",
                        ParcelMethod::Box => "box",
                        ParcelMethod::Skeleton => "skeleton",
                    },
                ),
            ),
            Setting::text("C", "Cephe", f.length(m.plan_parcel_frontage)),
        ];
        if method != ParcelMethod::Skeleton {
            out.push(Setting::text(
                "L",
                "Parsel alanı",
                if m.plan_parcel_area > 0.0 {
                    f.area(m.plan_parcel_area)
                } else {
                    "Cepheyle".into()
                },
            ));
        }
        if method == ParcelMethod::Strips {
            out.push(Setting::choice(
                "S",
                "Sıra",
                choices(
                    &[("1", "Tek sıra"), ("2", "İki sıra (arka arkaya)")],
                    if m.plan_parcel_rows == 1 { "1" } else { "2" },
                ),
            ));
        }
        if method != ParcelMethod::Box {
            out.push(Setting::toggle(
                "W",
                "Köşe parseli geniş",
                m.plan_parcel_corner,
            ));
            out.push(Setting::choice("A", "Artık", choices(&items, remainder)));
        }
        if method == ParcelMethod::Strips {
            out.push(Setting::choice(
                "K",
                "Cephe kenarı",
                choices(
                    &[("road", "Yola bakan en uzun"), ("near", "İmlece en yakın")],
                    if m.plan_parcel_near { "near" } else { "road" },
                ),
            ));
        }
        out.push(
Setting::hint(
                "H",
                "Nasıl",
                "İmleç adanın üstündeyken parseller görünür; yönetmeliğin en küçük cephesini ya da derinliğini \
                 tutmayanlar kırmızıdır. Parsel alanı yazılırsa her parsel o alanı alacak biçimde kesilir (cephe \
                 kullanılmaz); boş bırakılırsa cepheyle. Kutu yöntemi düzensiz adayı en küçük dikdörtgeninin uzun \
                 kenarına dik ortadan böle böle parsel alanına indirir, her parsel yola en az cephe kadar çıkar; \
                 parsel alanı ister. İskelet yöntemi adayı yola bakan her kenarın şeridine ayırır, köşeyi geniş \
                 yola verip dik keser, her şeridi cepheye dik böler; her parsel yola çıkar. Tık parselleri yazar, \
                 adanın önceki parselleri kalkar. Numara kuzeybatıdaki parselden saat yönündedir.",
        ));
        out
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        self.set(key, value, cx)
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut preview = Preview::default();
        let (Some(h), Some(g)) = (self.hover, &self.ghost) else {
            return preview;
        };
        for (ring, short) in g.rings.iter().zip(&g.short) {
            preview.areas.push(Area {
                rings: vec![ring.clone()],
                fill: if *short { 0.28 } else { 0.12 },
                width: 1.2,
                dash: None,
                fill_tone: if *short { Tone::Danger } else { Tone::Accent },
            });
        }
        let short = g.short.iter().filter(|s| **s).count();
        let mut lines = vec![format!("{} parsel", g.rings.len())];
        if short > 0 {
            lines.push(format!("{short} parsel yönetmeliğin altında"));
        }
        preview.tag = Some(Tag { at: h, lines });
        preview
    }
}
