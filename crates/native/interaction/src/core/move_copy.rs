//! Taşı and Kopyala on the selection-first base ([`crate::modify`])
//! (docs/adr/0037), with the rules of docs/adr/0291:
//!
//! - the objects (the selection, or picked first), a base point, then the
//!   target: clicked, or typed (`@dX,dY` from the base, a distance along the
//!   cursor);
//! - Yer değiştirme (Y), or Enter at the base point: the displacement typed
//!   at once (`dX,dY` or `@dX,dY`, a polar `@d<a` in the project's way; a
//!   third number its rise, `dX,dY,dZ`, docs/adr/9407 decision 34), Enter the
//!   last one used; Enter with none the tool leaves;
//! - Taşı moves the selection there and leaves; Kopyala leaves a copy at
//!   every point until a confirm (Bitir, Enter), or one only with Kip (P)
//!   Tek, which stays for the next copies;
//! - Kopyala's Dizi (A): a count (the originals among them), then the second
//!   point: the copies a displacement apart along it, or with Sığdır (S)
//!   sharing it, the last on the point (`cad.entities.array`'s line).
//!
//! Written through `cad.entities.transform` (a displacement, its `dz` the
//! rise), one undo step per move or copy, “Taşı” or “Kopyala”; says “2 nesne
//! taşındı: ΔY 12.500  ΔX -7.250” (and “ΔZ 1.500” with a rise). The ghosts
//! and the length beside the cursor show the plan's move.

use kentos_commands::{ArrayLayout, Transform};
use kentos_geometry_core::geom::affine::{Affine, translation};
use kentos_geometry_core::geometry::dist;
use kentos_geometry_core::tools::editing::line_array_transforms;
use kentos_geometry_core::tools::point_text::{split_rise, trim_white};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::made::Made;
use crate::modify::{Modify, Stages, array_selection, transform_selection};
use crate::points::plain_number;
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow};

/// The move tool's id: its command is `tool.move`.
pub const MOVE_ID: &str = "move";
pub const MOVE_LABEL: &str = "Taşı";
/// The copy tool's id: its command is `tool.copy`.
pub const COPY_ID: &str = "copy";
pub const COPY_LABEL: &str = "Kopyala";

/// Enter for the second point: the first one's coordinates are the displacement.
pub(crate) const BASE_AS_DISPLACEMENT: &str = "İlk noktayı yer değiştirme say";

/// Kopyala's Dizi: its count once typed, and whether the copies share the displacement.
#[derive(Clone, Copy, Debug, Default)]
struct Array {
    count: Option<u32>,
    fit: bool,
}

/// The move tool's stages; with `copy`, the copy tool's.
#[derive(Clone, Debug, Default)]
pub struct Move {
    copy: bool,
    base: Option<Vec2>,
    /// Yer değiştirme: the displacement is typed, no base point given.
    displacement: bool,
    array: Option<Array>,
    /// Kip: one copy, then the tool leaves (the session remembers it).
    single: bool,
    /// The last displacement used (the session's), offered at Enter: east, north and up.
    last: Option<[f64; 3]>,
    /// The copies written since the base point.
    made: Made,
    /// The project's units, as of the last event.
    format: Option<Format>,
}

impl Move {
    /// Taşı.
    pub fn tool() -> Modify<Self> {
        Modify::with(Self::default())
    }

    /// Kopyala.
    pub fn copy_tool() -> Modify<Self> {
        Modify::with(Self {
            copy: true,
            ..Self::default()
        })
    }

    /// The base point as a displacement: what Enter for the second point uses (docs/adr/9505 §5). In the drawing's
    /// UCS, as the point reads there.
    fn base_displacement(&self, cx: &Context<'_>) -> Option<Vec2> {
        let origin = cx.frame().to_world(Vec2::new(0.0, 0.0));
        self.base.map(|b| Vec2::new(b.x - origin.x, b.y - origin.y))
    }

    /// Moves or copies the selection by (`dx`, `dy`) and `dz` up (0: the Zs stay); with Dizi, the line of copies in
    /// plan. Leaves after a move, a single copy or a displacement typed; a copy goes on.
    fn apply(&mut self, dx: f64, dy: f64, dz: f64, cx: &mut Context<'_>) -> Flow {
        let f = cx.format();
        if let Some(Array {
            count: Some(count),
            fit,
        }) = self.array
        {
            let layout = ArrayLayout::Line { count, dx, dy, fit };
            // Kopyala's Dizi stays independent copies (docs/adr/0302).
            if let Some(n) = array_selection(layout, false, cx) {
                cx.memory.last_displacement = Some([dx, dy, 0.0]);
                let line = format!(
                    "{n} kopya diziye yerleştirildi: {count} yer, Δ{} {}  Δ{} {}{}",
                    f.east_label(),
                    f.length_bare(dx),
                    f.north_label(),
                    f.length_bare(dy),
                    if fit { " (sığdırıldı)" } else { "" }
                );
                cx.say(Level::Success, line);
            }
            self.array = None;
            return if self.single || self.displacement {
                Flow::Exit
            } else {
                Flow::Stay
            };
        }
        let rise = (dz != 0.0).then_some(dz);
        let transform = Transform::Move { dx, dy, dz: rise };
        let done = transform_selection(transform, self.copy, cx);
        let written = done.is_some();
        if let Some(n) = done {
            cx.memory.last_displacement = Some([dx, dy, dz]);
            let done = if self.copy {
                "kopyalandı"
            } else {
                "taşındı"
            };
            let up = rise.map_or(String::new(), |dz| format!("  ΔZ {}", f.length_bare(dz)));
            let line = format!(
                "{n} nesne {done}: Δ{} {}  Δ{} {}{up}",
                f.east_label(),
                f.length_bare(dx),
                f.north_label(),
                f.length_bare(dy)
            );
            cx.say(Level::Success, line);
        }
        if self.copy && !self.single && !self.displacement {
            if written {
                self.made.note(cx);
            }
            Flow::Stay
        } else {
            Flow::Exit
        }
    }
}

/// A displacement typed as `dX,dY`, `@dX,dY` or `@d<a`: the vector from the origin; with a third number, `dX,dY,dZ`,
/// its rise in the project's unit (docs/adr/9407 decision 34), else 0.
pub(crate) fn typed_displacement(text: &str, cx: &mut Context<'_>) -> Option<[f64; 3]> {
    let (plan, dz) = match split_rise(text) {
        Some((pair, rise)) => {
            let f = cx.format();
            (pair, rise.metres(|n| f.to_metres(n)))
        }
        None => (text, 0.0),
    };
    let t = trim_white(plan);
    let t = t.strip_prefix(['@', '#']).unwrap_or(t);
    let origin = Vec2::new(0.0, 0.0);
    let p = cx.typed_point(&format!("@{t}"), Some(origin), None)?;
    // A difference, not a place the next `@` is measured from.
    cx.locks.typed.set(None);
    Some([p.x, p.y, dz])
}

impl Stages for Move {
    fn id(&self) -> &'static str {
        if self.copy { COPY_ID } else { MOVE_ID }
    }

    fn label(&self) -> &'static str {
        if self.copy { COPY_LABEL } else { MOVE_LABEL }
    }

    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        self.base = None;
        self.displacement = false;
        self.array = None;
        self.made = Made::default();
        self.see(cx);
        Flow::Stay
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.single = cx.memory.copy_single;
        self.last = cx.memory.last_displacement;
        self.format = Some(cx.format());
    }

    fn anchor(&self) -> Option<Vec2> {
        self.base
    }

    fn prompt(&self, n: usize) -> Prompt {
        let label = self.label();
        if self.displacement {
            let last = match (self.last, self.format) {
                (Some([x, y, z]), Some(f)) => {
                    let up = if z != 0.0 {
                        format!(",{}", f.length_bare(z))
                    } else {
                        String::new()
                    };
                    format!(" (Enter: {},{}{up})", f.length_bare(x), f.length_bare(y))
                }
                _ => String::new(),
            };
            return Prompt::new(
                label,
                format!("yer değiştirmeyi yazın: dX,dY ya da dX,dY,dZ{last}"),
            )
            .option(
                if self.last.is_some() {
                    "Son yer değiştirmeyi uygula"
                } else {
                    "İşlem yapmadan bitir"
                },
                "Enter",
            );
        }
        if let Some(a) = self.array {
            return match a.count {
                None => Prompt::new(label, "dizideki öğe sayısını yazın (asıllar dahil)"),
                Some(c) => Prompt::new(
                    label,
                    format!("dizinin ikinci noktasını belirtin ({c} yer)"),
                )
                .option_with("Sığdır", "S", if a.fit { "açık" } else { "kapalı" })
                .also("Fit"),
            }
            .option("Kopya yerleştirmeye dön", "Enter");
        }
        match self.base {
            None => {
                let prompt = Prompt::new(label, format!("{n} nesne için temel noktayı belirtin"))
                    .option("Yer değiştirme", "Y")
                    .also("Displacement")
                    .option("Koordinat farkı gir", "Enter");
                if self.copy {
                    prompt
                        .option_with("Kip", "P", if self.single { "tek" } else { "çoklu" })
                        .also("mOde")
                } else {
                    prompt
                }
            }
            Some(_) if self.copy => {
                let prompt = Prompt::new(label, "ikinci noktayı belirtin")
                    .option("Dizi", "A")
                    .also("Array");
                if self.made.any() {
                    prompt
                        .option("Geri", "G")
                        .also("Undo")
                        .option("Bitir", "Enter")
                        .also("Exit")
                } else {
                    prompt.option(BASE_AS_DISPLACEMENT, "Enter")
                }
            }
            Some(_) => {
                Prompt::new(label, "ikinci noktayı belirtin").option(BASE_AS_DISPLACEMENT, "Enter")
            }
        }
    }

    fn point(&mut self, p: Vec2, cx: &mut Context<'_>) -> Flow {
        if self.displacement {
            return Flow::Stay;
        }
        let Some(base) = self.base else {
            self.base = Some(p);
            return Flow::Stay;
        };
        if self.array.is_some_and(|a| a.count.is_none()) {
            return Flow::Stay;
        }
        if dist(base, p) < 1e-12 && self.array.is_some() {
            return Flow::Stay;
        }
        self.apply(p.x - base.x, p.y - base.y, 0.0, cx)
    }

    fn typed(&mut self, text: &str, cx: &mut Context<'_>) -> Option<Flow> {
        let key = upper_tr(trim_white(text));
        if self.displacement {
            let [dx, dy, dz] = typed_displacement(text, cx)?;
            return Some(self.apply(dx, dy, dz, cx));
        }
        if let Some(a) = &mut self.array {
            if a.count.is_none() {
                let n = plain_number(text)?;
                if !(n.fract() == 0.0 && (2.0..=10_000.0).contains(&n)) {
                    cx.say(
                        Level::Warn,
                        "Adet 2 ile 10 000 arasında bir tam sayı olmalı; asıllar da sayılır.",
                    );
                    return Some(Flow::Stay);
                }
                a.count = Some(n as u32);
                return Some(Flow::Stay);
            }
            if key == "S" {
                a.fit = !a.fit;
                return Some(Flow::Stay);
            }
            return None;
        }
        match (self.base, key.as_str()) {
            (None, "Y") => {
                self.displacement = true;
                Some(Flow::Stay)
            }
            (None, "P") if self.copy => {
                self.single = !self.single;
                cx.memory.copy_single = self.single;
                Some(Flow::Stay)
            }
            (Some(_), "A") if self.copy => {
                self.array = Some(Array::default());
                Some(Flow::Stay)
            }
            // The newest copy goes, when the drawing has not changed since.
            (Some(_), "G") if self.made.any() => {
                self.made.take_back(cx);
                Some(Flow::Stay)
            }
            _ => None,
        }
    }

    /// Enter: at the base point, Yer değiştirme (the default); in it, the last displacement, or with none
    /// the tool leaves; in Dizi, back to the copies; after a base point, the base as the displacement, and once
    /// something was copied the tool leaves (docs/adr/9505 §5).
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if self.array.is_some() {
            self.array = None;
            return Flow::Stay;
        }
        if self.displacement {
            return match self.last {
                Some([dx, dy, dz]) => self.apply(dx, dy, dz, cx),
                None => Flow::Exit,
            };
        }
        if self.base.is_none() {
            self.displacement = true;
            return Flow::Stay;
        }
        if self.made.any() {
            return Flow::Exit;
        }
        // One displacement, and the tool leaves: a copy so made does not go on.
        match self.base_displacement(cx) {
            Some(d) => {
                self.displacement = true;
                self.apply(d.x, d.y, 0.0, cx)
            }
            None => Flow::Exit,
        }
    }

    fn preview(&self, hover: Vec2) -> Option<Affine> {
        self.base
            .map(|base| translation(hover.x - base.x, hover.y - base.y))
    }

    fn previews(&self, hover: Option<Vec2>) -> Vec<Affine> {
        let (Some(base), Some(hover)) = (self.base, hover) else {
            return Vec::new();
        };
        let (dx, dy) = (hover.x - base.x, hover.y - base.y);
        match self.array {
            Some(Array {
                count: Some(count),
                fit,
            }) => line_array_transforms(f64::from(count), dx, dy, fit),
            Some(_) => Vec::new(),
            None => vec![translation(dx, dy)],
        }
    }

    fn tag(&self, hover: Vec2, format: &Format) -> Vec<String> {
        self.base
            .map(|base| vec![format.length(dist(base, hover))])
            .unwrap_or_default()
    }
}
