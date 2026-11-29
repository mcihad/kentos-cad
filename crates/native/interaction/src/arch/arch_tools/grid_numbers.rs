//! Aksları numarala: the grid numbering tool (arch_tools.rs re-exports it).

use super::*;

// ── Aksları numarala ───────────────────────────────────────────────────────────────────────────────────────────

/// Aksları numarala.
#[derive(Clone, Debug)]
pub struct GridNumberTool {
    pub(super) start: String,
    pub(super) picked: Vec<Slot>,
    pub(super) ask: bool,
    pub(super) hover: Option<Vec2>,
    pub(super) drawn: Preview,
}

impl Default for GridNumberTool {
    fn default() -> Self {
        Self {
            start: "A".into(),
            picked: Vec::new(),
            ask: false,
            hover: None,
            drawn: Preview::default(),
        }
    }
}

impl GridNumberTool {
    pub fn new() -> Self {
        Self::default()
    }

    pub(super) fn made(&self, cx: &Context<'_>) -> Option<ArchEdit> {
        let uids: Option<Vec<String>> = self
            .picked
            .iter()
            .map(|s| cx.doc.uid(*s).map(|u| u.to_string()))
            .collect();
        Some(ArchEdit {
            uids: uids?,
            operation: ArchOperation::Renumber {
                start: self.start.clone(),
            },
            expected_revision: None,
        })
    }

    pub(super) fn see(&mut self, cx: &Context<'_>) {
        self.drawn = Preview::default();
        if self.picked.is_empty() {
            return;
        }
        let Some(input) = self.made(cx) else { return };
        let (made, _, _) = planned(arch_edit::plan_in(cx.doc, &input), |p| p.elements);
        drawn(&made, &mut self.drawn);
    }
}

impl Tool for GridNumberTool {
    fn point_count(&self) -> usize {
        self.picked.len()
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        if self.picked.pop().is_some() {
            self.see(cx);
            return true;
        }
        false
    }

    fn id(&self) -> &'static str {
        GRID_NUMBER_ID
    }

    fn label(&self) -> &'static str {
        "Aksları numarala"
    }

    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn snaps(&self) -> bool {
        false
    }

    fn prompt(&self) -> Prompt {
        if self.ask {
            return Prompt::new("Aksları numarala", "ilk etiketi yazın (A ya da 1 gibi)")
                .option("Geri", "G");
        }
        let step = if self.picked.is_empty() {
            "aksları sırayla tıklayın"
        } else {
            "sıradaki aksı tıklayın, Enter ile numaralayın"
        };
        Prompt::new("Aksları numarala", step)
            .option_with("Başlangıç", "B", self.start.clone())
            .option("Bitir", "Enter")
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.raw);
        cx.selection.set_hover(grid_at(p.raw, cx));
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if let Some(slot) = grid_at(p.raw, cx)
            && !self.picked.contains(&slot)
        {
            self.picked.push(slot);
            self.see(cx);
        }
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let key = upper_tr(trim_white(text));
        if self.ask {
            if key != "G" && !trim_white(text).is_empty() {
                self.start = trim_white(text).to_owned();
            }
            self.ask = false;
            self.see(cx);
            return true;
        }
        if key == "B" {
            self.ask = true;
            return true;
        }
        false
    }

    fn takes_words(&self) -> bool {
        self.ask
    }

    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.ask {
            self.ask = false;
            return true;
        }
        if self.picked.pop().is_some() {
            self.see(cx);
            return true;
        }
        false
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if self.picked.is_empty() {
            return Flow::Exit;
        }
        if let Some(input) = self.made(cx) {
            let n = input.uids.len();
            let result = arch_edit::execute(&mut ExecutionContext::new(cx.doc), input);
            if points::written(result, cx).is_some() {
                cx.say(Level::Success, format!("{n} aks numaralandı."));
            }
        }
        self.picked.clear();
        self.see(cx);
        Flow::Stay
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut out = self.drawn.clone();
        out.tag = self.hover.map(|at| Tag {
            at,
            lines: vec![format!("{} aks seçildi", self.picked.len())],
        });
        out
    }
}
