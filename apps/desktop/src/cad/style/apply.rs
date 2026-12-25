//! What a drawing does with the library's symbols: an object's own symbol taken away, the items it refers to carried in
//! the project, and the colours symbols are drawn with.

use kentos_commands::{EntitiesSetProperties, PropertiesOperation};
use kentos_domain::Slot;
use kentos_native_style::library::Source;

use crate::app::App;
use crate::command_rows::{CommandRow, command_row};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("style.clearSymbol", |app, _id| {
    let said = app.assign_symbol(None);
    app.output(said);
})
.enabled(|app, _id| {
    let doc = app.document.as_ref().map(|doc| &doc.model);
    doc.is_some_and(|d| {
        app.selection
            .ids()
            .iter()
            .any(|&s| d.get(s).is_some_and(|e| e.base().symbol.is_some()))
    })
})];

impl App {
    /// Gives (or takes away) the selected objects' own symbol in one undo step,
    /// through `cad.entities.set`; locked layers are skipped and counted (`assignSymbol`).
    pub(crate) fn assign_symbol(&mut self, id: Option<&str>) -> String {
        let name = id.map_or_else(String::new, |id| {
            self.cad
                .styles
                .library
                .get(id)
                .map_or_else(|| id.to_owned(), |(i, _)| i.name().to_owned())
        });
        let Some(doc) = &mut self.document else {
            return "Açık çizim yok.".into();
        };
        let model = &mut doc.model;
        let mut locked = 0;
        let mut slots: Vec<Slot> = Vec::new();
        for &slot in self.selection.ids() {
            let Some(e) = model.get(slot) else { continue };
            if e.base().symbol.as_deref() == id {
                continue;
            }
            if model.layers().is_locked(&e.base().layer_id) {
                locked += 1;
            } else {
                slots.push(slot);
            }
        }
        let before = model.generation();
        let mut said = Vec::new();
        if !slots.is_empty() {
            let input = EntitiesSetProperties {
                line_pattern: None,
                line_type: None,
                line_type_scale: None,
                transparency: None,
                wipeout: None,
                uids: kentos_interaction::properties::uids_of(model, &slots),
                layer_id: None,
                color: None,
                line_weight: None,
                symbol: Some(id.map(str::to_owned)),
                attrs: None,
                label: None,
                operation: PropertiesOperation::Symbol,
                expected_revision: None,
                unlink: false,
                name_text: false,
                attachments: None,
            };
            // The step keeps the symbol's name, “Sembol: …”: the command knows no library.
            let label = if id.is_some() {
                format!("Sembol: {name}")
            } else {
                "Sembolü kaldır".to_owned()
            };
            said = model
                .transact(&label, |m| {
                    Ok::<_, ()>(kentos_interaction::properties::set_properties(m, input))
                })
                .unwrap_or_default();
        }
        let done = if model.generation() == before {
            0
        } else {
            slots.len()
        };
        let skipped = if locked > 0 {
            format!("; kilitli katmandaki {locked} nesne atlandı")
        } else {
            String::new()
        };
        let mut text = match id {
            Some(_) => format!("{done} nesneye “{name}” verildi{skipped}."),
            None => format!("{done} nesnenin sembolü kaldırıldı{skipped}."),
        };
        // What the command said besides (a hidden layer, a refusal).
        for s in said {
            text.push(' ');
            text.push_str(&s);
        }
        text
    }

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
