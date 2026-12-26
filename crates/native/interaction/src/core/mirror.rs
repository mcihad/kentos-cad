//! Aynala: the web's `MirrorTool` on
//! its `SelectionFirstTool` base ([`crate::modify`]), step for step
//! (docs/adr/0037):
//!
//! - the objects, then the two points of the axis;
//! - then “kaynak nesneler silinsin mi?” (docs/adr/9505 §5): Hayır, the default, adds mirrored copies and the
//!   originals stay; Evet turns the originals themselves over, in place;
//! - Yazılar (Y): okunur (the default) or aynalı
//!   (docs/adr/0292), kept for the session with the grip mode's.
//!
//! Written through `cad.entities.transform` (a reflection across the axis;
//! copies unless Evet was answered), one undo step, “Aynala”; says “2
//! nesnenin simetriği kopya olarak oluşturuldu.” and leaves. The texts are
//! the policy's, arcs stay counter-clockwise: the shared core's rules.

use kentos_commands::Transform;
use kentos_geometry_core::geom::affine::{Affine, mirror};
use kentos_geometry_core::geometry::dist;
use kentos_geometry_core::tools::point_text::trim_white;

use crate::Vec2;
use crate::grip_edit::{mirror_text, texts_word};
use crate::log::Level;
use crate::modify::{Modify, Stages, transform_selection};
use crate::points::{SAME, wire};
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow, Preview, Stroke};

/// The mirror tool's id: its command is `tool.mirror`.
pub const ID: &str = "mirror";
pub const LABEL: &str = "Aynala";

/// The mirror tool's stages.
#[derive(Clone, Debug, Default)]
pub struct Mirror {
    p1: Option<Vec2>,
    /// The axis's second point, once given: then the originals' fate is asked (docs/adr/9505 §5).
    p2: Option<Vec2>,
    /// Yazılar (docs/adr/0292): the texts turn with the mirror; the session's.
    text_mirrored: bool,
}

impl Mirror {
    pub fn tool() -> Modify<Self> {
        Modify::with(Self::default())
    }

    /// Writes the reflection across the axis: copies, or with `erase` the originals in place.
    fn write(&mut self, erase: bool, cx: &mut Context<'_>) -> Flow {
        let (Some(a), Some(b)) = (self.p1, self.p2) else {
            return Flow::Exit;
        };
        let t = Transform::Mirror {
            a: wire(a),
            b: wire(b),
            text: Some(mirror_text(self.text_mirrored)),
        };
        if let Some(n) = transform_selection(t, !erase, cx) {
            let how = if erase {
                "alındı; kaynaklar yerinde değiştirildi"
            } else {
                "kopya olarak oluşturuldu"
            };
            cx.say(Level::Success, format!("{n} nesnenin simetriği {how}."));
        }
        Flow::Exit
    }
}

impl Stages for Mirror {
    /// The ghosts are copies until the last question is answered Evet.
    fn edits_sources(&self) -> bool {
        false
    }

    /// Not at the last question.
    fn takes_points(&self) -> bool {
        self.p2.is_none()
    }

    fn snaps(&self) -> bool {
        self.p2.is_none()
    }

    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        self.p1 = None;
        self.p2 = None;
        self.text_mirrored = cx.memory.mirror_text_mirrored;
        Flow::Stay
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.text_mirrored = cx.memory.mirror_text_mirrored;
    }

    fn anchor(&self) -> Option<Vec2> {
        self.p1.filter(|_| self.p2.is_none())
    }

    /// The axis, while the last question waits.
    fn overlay(&self) -> Preview {
        let axis = self.p1.zip(self.p2);
        Preview {
            strokes: axis
                .map(|(a, b)| Stroke::solid(vec![a, b], false))
                .into_iter()
                .collect(),
            ..Preview::default()
        }
    }

    fn prompt(&self, _n: usize) -> Prompt {
        if self.p2.is_some() {
            return Prompt::new(LABEL, "kaynak nesneler silinsin mi? (Enter: hayır)")
                .option("Evet", "E")
                .also("Yes")
                .option("Hayır", "H")
                .also("No");
        }
        let step = if self.p1.is_some() {
            "simetri ekseninin ikinci noktasını belirtin"
        } else {
            "simetri ekseninin ilk noktasını belirtin"
        };
        Prompt::new(LABEL, step).option_with("Yazılar", "Y", texts_word(self.text_mirrored))
    }

    fn point(&mut self, p: Vec2, cx: &mut Context<'_>) -> Flow {
        let Some(p1) = self.p1 else {
            self.p1 = Some(p);
            return Flow::Stay;
        };
        if self.p2.is_some() {
            return Flow::Stay;
        }
        if dist(p1, p) < SAME {
            // The axis needs two places: said, the first point and the selection kept.
            cx.say(
                Level::Warn,
                "Simetri ekseninin iki noktası farklı olmalı; ikinci noktayı yeniden belirtin.",
            );
            return Flow::Stay;
        }
        self.p2 = Some(p);
        Flow::Stay
    }

    /// Enter at the last question keeps the originals, as the default says; before it the tool leaves.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        self.write(false, cx)
    }

    fn typed(&mut self, text: &str, cx: &mut Context<'_>) -> Option<Flow> {
        match upper_tr(trim_white(text)).as_str() {
            "E" if self.p2.is_some() => return Some(self.write(true, cx)),
            "H" if self.p2.is_some() => return Some(self.write(false, cx)),
            "Y" if self.p2.is_none() => {
                self.text_mirrored = !self.text_mirrored;
                cx.memory.mirror_text_mirrored = self.text_mirrored;
            }
            _ => return None,
        }
        Some(Flow::Stay)
    }

    fn preview(&self, hover: Vec2) -> Option<Affine> {
        let p1 = self.p1?;
        let hover = self.p2.unwrap_or(hover);
        (dist(p1, hover) > SAME).then(|| mirror(p1, hover))
    }
}
