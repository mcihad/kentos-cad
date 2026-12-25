//! What a drawing does with the library's items: those it refers to carried in the project, and an edit of the library
//! written.

use kentos_native_style::library::Source;

use crate::app::App;

impl App {
    /// Takes the items of Kitaplığım the drawing still refers to into the project under their own ids (docs/adr/9317),
    /// before it is saved, printed or published: the file, the paper and another computer then draw what the screen
    /// draws. Says which were taken.
    pub(crate) fn take_along_styles(&mut self) {
        let Some(doc) = &self.document else {
            return;
        };
        let refs = kentos_native_application::library_refs::library_refs(&doc.model);
        let taken = self.cad.styles.library.take_along(refs);
        if taken.is_empty() {
            return;
        }
        self.library_changed(Source::Project);
        let names: Vec<String> = taken
            .iter()
            .filter_map(|id| self.cad.styles.library.get(id))
            .map(|(item, _)| format!("“{}”", item.name()))
            .collect();
        self.output(format!(
            "Kitaplığım'dan projeye alındı: {}.",
            names.join(", ")
        ));
    }

    /// After an edit of the library: Kitaplığım to its file, the project's part into the drawing.
    pub(crate) fn library_changed(&mut self, source: Source) {
        let doc = self.document.as_mut().map(|d| &mut d.model);
        if let Some(problem) = self.cad.styles.changed(source, doc) {
            self.warn(problem);
        }
    }

    /// The drawing's theme colours as symbols read them (`fg`, `ink`, `paper`).
    pub(crate) fn style_palette(&self) -> kentos_native_style::StylePalette {
        let p = crate::viewport::palette(self.canvas());
        let hex =
            |c: kentos_render_wgpu::Rgba8| format!("#{:02X}{:02X}{:02X}", c.0[0], c.0[1], c.0[2]);
        kentos_native_style::StylePalette {
            fg: hex(p.fg),
            fg_dim: hex(p.fg_dim),
            ink: hex(p.ink),
            paper: hex(p.background),
        }
    }
}
