//! The Bloklar panel's library operations (docs/adr/0314 §3), each through `cad.blocks.edit`: Kopyasını oluştur
//! (a copy named “… kopya”, the next free name), Dışa aktar… (a block or every block with those they insert, as a
//! `.kblok` file: the `kentos.blocks` text), Blokları al… (a `.kblok` file's definitions; a name the drawing has is
//! kept and said). Bloğu dosyaya yaz… (WBLOCK) and Başka çizimden yeniden tanımla… write and read drawing files
//! through `file.export.block` and `file.import.block` (docs/adr/0316 §3).

use std::path::PathBuf;

use iced::Task;
use kentos_commands::{
    BlockEditOperation, BlockFileMode, BlockId, BlocksEdit, BlocksEdited, CommandResult,
    ExportBlock, ImportBlock,
};
use kentos_native_application::{ExecutionContext, blocks_edit, file_import_block};

use crate::app::{App, Message};
use crate::blocks_panel::Event;
use crate::command_rows::{CommandRow, command_row};
use kentos_interaction::Level;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Bloğu dosyaya yaz and Başka çizimden yeniden tanımla (blocks_files.rs, docs/adr/0316 §3).
    command_row!("block.writeFile", |app, _id| {
        if let Some(id) = app.block_at_hand() {
            return app.blocks_write_file(id);
        }
    }),
    command_row!("block.redefineFromFile", |app, _id| {
        if let Some(id) = app.block_at_hand() {
            return app.blocks_redefine_from(id);
        }
    }),
    // KentOS's own blocks (blocks_files.rs, docs/adr/0318 §4).
    command_row!("block.library", |app, _id| app.blocks_builtin()),
    // Sabit bloğa çevir (docs/adr/0319 §4).
    command_row!("block.freeze", |app, _id| app.blocks_freeze()),
    command_row!("dimension.space", |app, _id| app.dimensions_edit(|uids| {
        let mut uids = uids.into_iter();
        let base = uids.next().unwrap_or_default();
        kentos_commands::DimensionEdit::Space {
            base,
            uids: uids.collect(),
            spacing: None,
        }
    })),
    command_row!("dimension.break", |app, _id| {
        let before = app.document.as_ref().map(|d| d.model.revision());
        app.dimensions_edit(|uids| kentos_commands::DimensionEdit::Break {
            uids,
            objects: None,
        });
        // The breaks are where the crossings are now; they do not follow a crossing object that moves.
        if app.document.as_ref().map(|d| d.model.revision()) != before {
            app.say(
                        kentos_interaction::Level::Info,
                        "Ölçü çizgileri şu anki kesişimlerde kırıldı. Kesen nesne taşınırsa kırma onu izlemez: Kırmayı kaldır, sonra yeniden Kır.".to_owned(),
                    );
        }
    }),
    command_row!("dimension.unbreak", |app, _id| {
        app.dimensions_edit(|uids| kentos_commands::DimensionEdit::Unbreak { uids })
    }),
    command_row!("block.sync", |app, _id| {
        if let Some(id) = app.block_at_hand() {
            app.blocks_sync(id, false);
        }
    }),
    command_row!("block.card", |app, _id| {
        if let Some(id) = app.block_at_hand() {
            app.open_block_card(id);
        }
    }),
    // Blokları dışa aktar and Blokları al (blocks_files.rs, docs/adr/0314 §3).
    command_row!("block.export", |app, _id| app.blocks_export(None)).enabled(|app, _id| {
        let doc = app.document.as_ref().map(|doc| &doc.model);
        doc.is_some_and(|d| !d.blocks().is_empty())
    }),
    command_row!("block.import", |app, _id| app.blocks_import())
        .enabled(|app, _id| app.document.is_some()),
];

pub(crate) fn input(operation: BlockEditOperation) -> BlocksEdit {
    BlocksEdit {
        publication: None,
        clear_publication: None,
        dynamic: None,
        sync: None,
        renames: None,
        rename_nested: None,
        remove_tags: None,
        values: None,
        looks: None,
        tag: None,
        at: None,
        category: None,
        tags: None,
        description: None,
        element: None,
        operation,
        block: None,
        name: None,
        uids: None,
        base: None,
        replace: None,
        layer_id: None,
        attributes: None,
        blocks: None,
        library: None,
        units: None,
        rescale: None,
        entities: None,
        expected_revision: None,
    }
}

impl App {
    /// `cad.blocks.edit` on the drawing; a refusal said.
    pub(crate) fn blocks_command(&mut self, input: BlocksEdit) -> Option<BlocksEdited> {
        let doc = self.document.as_mut()?;
        match blocks_edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { output, .. } => Some(output),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                self.warn(error.message);
                None
            }
            _ => None,
        }
    }

    /// Kopyasını oluştur: “<ad> kopya”, then “<ad> kopya 2” … until the drawing has none of the name.
    pub(crate) fn blocks_duplicate(&mut self, id: BlockId) {
        let Some(doc) = &self.document else { return };
        let Some(name) = doc.model.block(id).map(|b| b.name.clone()) else {
            return;
        };
        let base = format!("{name} kopya");
        let free = (1..)
            .map(|n| {
                if n == 1 {
                    base.clone()
                } else {
                    format!("{base} {n}")
                }
            })
            .find(|n| doc.model.block_named(n).is_none())
            .unwrap_or(base);
        let edit = BlocksEdit {
            block: Some(id),
            name: Some(free.clone()),
            ..input(BlockEditOperation::Duplicate)
        };
        if self.blocks_command(edit).is_some() {
            self.say(
                Level::Info,
                format!("“{name}” bloğunun kopyası “{free}” oluşturuldu."),
            );
        }
    }

    /// Birim ▸ (docs/adr/0315 §4): the unit the block is drawn in, its size kept, or with `rescale` its numbers.
    pub(crate) fn blocks_units(
        &mut self,
        id: BlockId,
        units: kentos_commands::BlockUnits,
        rescale: bool,
    ) {
        let Some(name) = self
            .document
            .as_ref()
            .and_then(|d| d.model.block(id))
            .map(|b| b.name.clone())
        else {
            return;
        };
        let edit = BlocksEdit {
            block: Some(id),
            units: Some(units),
            rescale: rescale.then_some(true),
            ..input(BlockEditOperation::Units)
        };
        if let Some(done) = self.blocks_command(edit)
            && !done.changed.is_empty()
        {
            let how = if rescale {
                "sayıları korunarak, boyu birimlerin oranıyla değişti"
            } else {
                "boyu korundu"
            };
            self.say(
                Level::Info,
                format!("“{name}” bloğunun birimi {}: {how}.", units.word()),
            );
        }
    }

    /// Dışa aktar…: where the file goes, asked.
    pub(crate) fn blocks_export(&mut self, id: Option<BlockId>) -> Task<Message> {
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let name = id
            .and_then(|id| doc.model.block(id).map(|b| b.name.clone()))
            .unwrap_or_else(|| format!("{} blokları", doc.model.name()));
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Blokları dışa aktar")
                    .add_filter("KentOS blok dosyası (.kblok)", &["kblok"])
                    .set_file_name(format!("{name}.kblok"))
                    .save_file()
                    .await?;
                Some(crate::document::with_kind(file.path().to_path_buf(), "dwg"))
            },
            move |path| Message::Cad(crate::cad::Event::BlocksPanel(Event::Exported(id, path))),
        )
    }

    /// The file written: the block's (or every block's) definitions with those they insert.
    pub(crate) fn blocks_exported(&mut self, id: Option<BlockId>, path: Option<PathBuf>) {
        let Some(path) = path else { return };
        let edit = BlocksEdit {
            blocks: id.map(|id| vec![id]),
            ..input(BlockEditOperation::Export)
        };
        let Some(text) = self.blocks_command(edit).and_then(|d| d.library) else {
            return;
        };
        match std::fs::write(&path, text) {
            Ok(()) => self.say(
                Level::Info,
                format!("Bloklar {} dosyasına yazıldı.", path.display()),
            ),
            Err(e) => self.warn(format!(
                "{} yazılamadı: {e}. Başka bir yer seçin.",
                path.display()
            )),
        }
    }

    /// Blokları al…: which file, asked.
    pub(crate) fn blocks_import(&mut self) -> Task<Message> {
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Blokları al")
                    .add_filter("KentOS blok dosyası (.kblok)", &["kblok"])
                    .pick_file()
                    .await?;
                let bytes = file.read().await;
                Some((
                    file.file_name(),
                    String::from_utf8_lossy(&bytes).into_owned(),
                ))
            },
            |read| Message::Cad(crate::cad::Event::BlocksPanel(Event::Imported(read))),
        )
    }

    /// The file's definitions taken in, in one undo step; the names kept said.
    pub(crate) fn blocks_imported(&mut self, read: Option<(String, String)>) {
        let Some((file, text)) = read else { return };
        let edit = BlocksEdit {
            library: Some(text),
            ..input(BlockEditOperation::Import)
        };
        let Some(done) = self.blocks_command(edit) else {
            return;
        };
        let mut words = format!("{file}: {} blok alındı", done.added.len());
        if !done.skipped.is_empty() {
            words.push_str(&format!(
                "; çizimde adı olan {} blok olduğu gibi kaldı ({})",
                done.skipped.len(),
                done.skipped.join(", ")
            ));
        }
        words.push('.');
        self.say(Level::Info, words);
    }

    /// KentOS blok kitaplığı (docs/adr/0318 §4): KentOS's own blocks taken in by name, in one undo step; the names
    /// the drawing has kept and said; the Bloklar panel shown.
    /// `block.library` (Donatı › Kitaplık, Ekle › Blok kitaplığı; UR-024): Bloklar › Kitaplık opened at its libraries,
    /// KentOS's own among them; the drawing is not changed by looking.
    pub(crate) fn blocks_builtin(&mut self) {
        self.show_blocks_panel();
        self.cad.blocks_panel.library_shown = true;
        self.cad.blocks_panel.library.at = None;
        self.cad.blocks_panel.library.open = None;
        // KentOS's own library opened.
        self.cad.blocks_panel.library.builtin = Some(crate::blocks_library::BUILTIN);
    }

    /// A library KentOS gives › Tanımlarının hepsini çizime al: the shown library's definitions in one undo step,
    /// those whose names the drawing has left as they are.
    pub(crate) fn blocks_take_builtin(&mut self) {
        let library = self
            .cad
            .blocks_panel
            .library
            .builtin
            .unwrap_or("kentos-temel");
        let edit = BlocksEdit {
            name: Some(library.into()),
            ..input(BlockEditOperation::Import)
        };
        let Some(done) = self.blocks_command(edit) else {
            return;
        };
        let mut words = format!("KentOS kitaplığı: {} blok alındı", done.added.len());
        if !done.skipped.is_empty() {
            words.push_str(&format!(
                "; çizimde adı olan {} blok olduğu gibi kaldı ({})",
                done.skipped.len(),
                done.skipped.join(", ")
            ));
        }
        words.push_str("; geri almak için ⌘Z/Ctrl+Z.");
        self.say(
            Level::Info,
            crate::keys::shown(&words.replace("⌘Z/Ctrl+Z", "Ctrl+Z")),
        );
    }

    /// Sabit bloğa çevir (docs/adr/0319 §4): the selected dynamic blocks' inserts made inserts of plain blocks drawing
    /// what they drew, through `cad.blocks.freeze`, one undo step; the new blocks said.
    /// Ölçü aralığı, Ölçüyü kır and Kırmayı kaldır on the selected dimensions (docs/adr/0321 §4), the first the base.
    pub(crate) fn dimensions_edit(
        &mut self,
        make: impl FnOnce(Vec<String>) -> kentos_commands::DimensionEdit,
    ) {
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let slots = self.selection.ids().to_vec();
        let said = kentos_interaction::properties::edit_dimensions(&mut doc.model, &slots, make);
        for words in said {
            self.warn(&words);
        }
    }

    pub(crate) fn blocks_freeze(&mut self) {
        use kentos_commands::{CommandResult, Entity};
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let uids: Vec<String> = self
            .selection
            .ids()
            .iter()
            .filter(|s| matches!(doc.model.get(**s), Some(Entity::Insert(_))))
            .filter_map(|s| doc.model.uid(*s))
            .map(|u| u.to_string())
            .collect();
        if uids.is_empty() {
            self.warn("Dinamik bir bloğun yerleştirmesini seçin; Sabit bloğa çevir onu çizdiği hâliyle düz bir bloğa geçirir.");
            return;
        }
        let input = kentos_commands::BlocksFreeze {
            uids,
            name: None,
            expected_revision: None,
        };
        let ran = kentos_native_application::blocks_freeze::execute(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            input,
        );
        match ran {
            CommandResult::Completed { output, warnings } => {
                let names: Vec<String> = output
                    .blocks
                    .iter()
                    .map(|b| format!("“{}”", b.name))
                    .collect();
                let inserts: usize = output.blocks.iter().map(|b| b.inserts.len()).sum();
                self.say(
                    Level::Success,
                    format!(
                        "{inserts} yerleştirme sabit bloğa çevrildi: {}. Parametreleri kalktı; çizdikleri değişmedi.",
                        names.join(", ")
                    ),
                );
                for w in warnings {
                    self.warn(w.message);
                }
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => self.warn(error.message),
            CommandResult::Queued { .. } | CommandResult::Cancelled => {}
        }
    }

    /// The block a ribbon command works on: the selected insert's, else the Bloklar panel's chosen row.
    pub(crate) fn block_at_hand(&mut self) -> Option<BlockId> {
        let doc = self.document.as_ref()?;
        let mut ids = self.selection.ids().iter();
        let selected = match (ids.next(), ids.next()) {
            (Some(slot), None) => match doc.model.get(*slot) {
                Some(kentos_commands::Entity::Insert(i)) => Some(i.block),
                _ => None,
            },
            _ => None,
        };
        let id = selected.or(self
            .cad
            .blocks_panel
            .focused
            .filter(|b| doc.model.block(*b).is_some()));
        if id.is_none() {
            self.warn("Bir bloğun yerleştirmesini seçin ya da Bloklar panelinde bir blok seçin.");
        }
        id
    }

    /// Bloğu dosyaya yaz…: where the drawing goes, asked.
    pub(crate) fn blocks_write_file(&mut self, id: BlockId) -> Task<Message> {
        let Some(name) = self
            .document
            .as_ref()
            .and_then(|d| d.model.block(id).map(|b| b.name.clone()))
        else {
            return Task::none();
        };
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Bloğu dosyaya yaz")
                    .add_filter("DWG çizimi (.dwg)", &["dwg"])
                    .add_filter("DXF çizimi (.dxf)", &["dxf"])
                    .set_file_name(format!("{name}.dwg"))
                    .save_file()
                    .await?;
                Some(file.path().to_path_buf())
            },
            move |path| Message::Cad(crate::cad::Event::BlocksPanel(Event::FileChosen(id, path))),
        )
    }

    /// The block's objects written as a drawing of their own, its base at the origin (`file.export.block`).
    pub(crate) fn blocks_file_chosen(&mut self, id: BlockId, path: Option<PathBuf>) {
        let Some(path) = path else { return };
        let Some(doc) = self.document.as_ref() else {
            return;
        };
        let name = doc
            .model
            .block(id)
            .map(|b| b.name.clone())
            .unwrap_or_default();
        // The dialog asked before a file there is written over.
        let input = ExportBlock {
            path: path.display().to_string(),
            block: Some(id),
            uids: None,
            base: None,
            overwrite: true,
        };
        match kentos_headless::file_commands::export_block(&doc.model, &input) {
            Ok(done) => self.say(
                Level::Success,
                format!(
                    "“{name}” bloğu {} dosyasına yazıldı: {} nesne{}, taban noktası başlangıçta.",
                    path.display(),
                    done.objects,
                    if done.blocks > 0 {
                        format!(", {} iç blok", done.blocks)
                    } else {
                        String::new()
                    }
                ),
            ),
            Err(e) => self.warn(format!("Blok yazılamadı: {}", e.message)),
        }
    }

    /// Başka çizimden yeniden tanımla…: which drawing, asked.
    pub(crate) fn blocks_redefine_from(&mut self, id: BlockId) -> Task<Message> {
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Başka çizimden yeniden tanımla")
                    .add_filter("Çizimler (.dwg, .dxf)", &["dwg", "dxf"])
                    .pick_file()
                    .await?;
                Some(file.path().to_path_buf())
            },
            move |path| {
                Message::Cad(crate::cad::Event::BlocksPanel(Event::RedefineChosen(
                    id, path,
                )))
            },
        )
    }

    /// The other drawing's block of this name in its place, one undo step; the inserts show it.
    pub(crate) fn blocks_redefine_chosen(&mut self, id: BlockId, path: Option<PathBuf>) {
        let Some(path) = path else { return };
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let Some(name) = doc.model.block(id).map(|b| b.name.clone()) else {
            return;
        };
        let input = ImportBlock {
            path: path.display().to_string(),
            mode: BlockFileMode::Blocks,
            name: None,
            names: Some(vec![name.clone()]),
            replace: Some(true),
            source_unit: None,
            category: None,
            expected_revision: None,
        };
        match file_import_block::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { output, .. } => {
                let inserts = doc
                    .model
                    .entities()
                    .filter(|e| matches!(e, kentos_commands::Entity::Insert(i) if i.block == id))
                    .count();
                if output.changed.contains(&id) {
                    self.say(
                        Level::Success,
                        format!(
                            "“{name}” bloğu {} çizimindekiyle yeniden tanımlandı; {inserts} yerleştirmesi yeni hâlini gösteriyor. Tek adımda geri alınır.",
                            file_name_of(&path)
                        ),
                    );
                } else {
                    self.say(
                        Level::Info,
                        format!(
                            "“{name}” bloğu {} çizimindekiyle aynıydı.",
                            file_name_of(&path)
                        ),
                    );
                }
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => self.warn(error.message),
            _ => {}
        }
    }
}

fn file_name_of(path: &std::path::Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}
