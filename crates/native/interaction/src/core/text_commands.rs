//! Yazıları ölçekle and Yazı yaslaması (docs/adr/9508): the selected texts given a height or a factor about their own
//! points, or another point of their boxes, by `cad.texts.edit`. The texts are selected first or picked; the others of
//! the selection are left and said.

use kentos_commands::{Entity, TextAlign, TextEdit, TextsEdit};
use kentos_native_application::{ExecutionContext, texts_edit};

use crate::Vec2;
use crate::log::Level;
use crate::modify::{Modify, Stages};
use crate::points;
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow};
use crate::trim_white;

/// Yazıları ölçekle's id: its command is `tool.textScale`.
pub const SCALE_ID: &str = "textScale";
/// Yazı yaslaması's id: its command is `tool.textJustify`.
pub const JUSTIFY_ID: &str = "textJustify";

/// The points a text is justified to: the option's name, its key, the alignment (none: the left of the baseline).
const POINTS: [(&str, &str, Option<TextAlign>); 12] = [
    ("Sol", "L", None),
    ("Orta", "C", Some(TextAlign::BaselineCenter)),
    ("Sağ", "R", Some(TextAlign::BaselineRight)),
    ("Üst sol", "TL", Some(TextAlign::TopLeft)),
    ("Üst orta", "TC", Some(TextAlign::TopCenter)),
    ("Üst sağ", "TR", Some(TextAlign::TopRight)),
    ("Orta sol", "ML", Some(TextAlign::MiddleLeft)),
    ("Tam orta", "MC", Some(TextAlign::MiddleCenter)),
    ("Orta sağ", "MR", Some(TextAlign::MiddleRight)),
    ("Alt sol", "BL", Some(TextAlign::BottomLeft)),
    ("Alt orta", "BC", Some(TextAlign::BottomCenter)),
    ("Alt sağ", "BR", Some(TextAlign::BottomRight)),
];

/// One of the two commands after its selection.
#[derive(Clone, Debug)]
pub struct TextCommand {
    justify: bool,
    /// Yazıları ölçekle takes a factor instead of a height.
    factor: bool,
    uids: Vec<String>,
}

impl TextCommand {
    pub fn scale() -> Modify<Self> {
        Self::of(false)
    }

    pub fn justify() -> Modify<Self> {
        Self::of(true)
    }

    fn of(justify: bool) -> Modify<Self> {
        Modify::with(Self {
            justify,
            factor: false,
            uids: Vec::new(),
        })
    }

    fn write(&self, edit: TextEdit, cx: &mut Context<'_>) -> Flow {
        let result = texts_edit::execute(
            &mut ExecutionContext::new(cx.doc),
            TextsEdit {
                edit,
                expected_revision: None,
            },
        );
        let Some(done) = points::written(result, cx) else {
            return Flow::Stay;
        };
        let n = done.changed.len();
        cx.say(
            Level::Success,
            match (n, self.justify) {
                (0, _) => "Yazılar zaten böyle; değişen yok.".to_owned(),
                (n, true) => format!("{n} yazının yaslaması değişti; yazılar yerinde."),
                (n, false) => format!("{n} yazının yüksekliği değişti."),
            },
        );
        Flow::Exit
    }
}

impl Stages for TextCommand {
    fn id(&self) -> &'static str {
        if self.justify { JUSTIFY_ID } else { SCALE_ID }
    }

    fn label(&self) -> &'static str {
        if self.justify {
            "Yazı yaslaması"
        } else {
            "Yazıları ölçekle"
        }
    }

    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        let all = cx.selection.len();
        self.uids = cx
            .selection
            .ids()
            .iter()
            .filter(|slot| matches!(cx.doc.get(**slot), Some(Entity::Text(_))))
            .filter_map(|slot| cx.doc.uid(*slot))
            .map(|uid| uid.to_string())
            .collect();
        if self.uids.is_empty() {
            cx.say(
                Level::Warn,
                "Seçimde yazı yok; yazıları seçip yeniden deneyin.",
            );
            return Flow::Exit;
        }
        if self.uids.len() < all {
            cx.say(
                Level::Info,
                format!("{} nesne yazı değil, değişmeyecek.", all - self.uids.len()),
            );
        }
        Flow::Stay
    }

    fn anchor(&self) -> Option<Vec2> {
        None
    }

    fn snaps(&self) -> bool {
        false
    }

    fn prompt(&self, _n: usize) -> Prompt {
        if self.justify {
            return POINTS.iter().fold(
                Prompt::new(self.label(), "yaslama noktasını seçin"),
                |prompt, (name, key, _)| prompt.option(name, key),
            );
        }
        if self.factor {
            Prompt::new(self.label(), "yüksekliklerin çarpanını yazın").option("Yükseklik", "Y")
        } else {
            Prompt::new(self.label(), "yeni yazı yüksekliğini yazın").option("Çarpan", "S")
        }
    }

    fn point(&mut self, _p: Vec2, _cx: &mut Context<'_>) -> Flow {
        Flow::Stay
    }

    fn typed_points(&self) -> bool {
        false
    }

    fn takes_points(&self) -> bool {
        false
    }

    fn typed(&mut self, text: &str, cx: &mut Context<'_>) -> Option<Flow> {
        let t = upper_tr(trim_white(text));
        let uids = self.uids.clone();
        if self.justify {
            let (_, _, align) = POINTS.iter().find(|(_, key, _)| *key == t)?;
            return Some(self.write(
                TextEdit::Justify {
                    uids,
                    align: *align,
                },
                cx,
            ));
        }
        if t == "S" || t == "Y" {
            self.factor = t == "S";
            return Some(Flow::Stay);
        }
        let (n, metres) = points::plain_value(text, cx)?;
        let edit = if self.factor {
            TextEdit::Scale { uids, factor: n }
        } else {
            TextEdit::Height {
                uids,
                height: metres,
            }
        };
        Some(self.write(edit, cx))
    }

    /// Enter without an answer leaves the texts as they are.
    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn preview(&self, _hover: Vec2) -> Option<kentos_geometry_core::geom::affine::Affine> {
        None
    }
}
