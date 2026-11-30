//! The review notes' undo step (docs/adr/1000 §3), the pattern tables' (docs/adr/1002 §4) and the bound layers' links'
//! (docs/adr/9196 §6). Notes live in the project's settings, which are otherwise outside
//! the model's undo (`Document::set_settings`); a note's change is a step of its own, “İnceleme notu”, so that undo
//! and redo take a note back or bring it again like an object.

use std::sync::Arc;

use kentos_contracts::ReviewNote;

use crate::{Document, history::Op};

impl Document {
    /// Replaces the bound layers' links and their bases as one undo step named `label` (inside an open transaction or
    /// group, part of it): a layer moved into a data source drops its bind with its objects, and undo brings both
    /// back. Nothing happens when they are the same.
    pub fn set_source_links(
        &mut self,
        links: Vec<kentos_contracts::SourceLink>,
        bases: Vec<kentos_contracts::SourceBase>,
        label: &str,
    ) {
        if self.settings.sources == links && self.settings.source_bases == bases {
            return;
        }
        let settings = Arc::make_mut(&mut self.settings);
        let before = Arc::new((
            std::mem::replace(&mut settings.sources, links),
            std::mem::replace(&mut settings.source_bases, bases),
        ));
        let after = Arc::new((
            self.settings.sources.clone(),
            self.settings.source_bases.clone(),
        ));
        self.record(vec![Op::SourceLinks { before, after }], label);
    }

    /// Replaces the review notes as one undo step named `label` (inside an open transaction or group, part of it).
    /// Nothing happens when they are the same.
    pub fn set_review_notes(&mut self, notes: Vec<ReviewNote>, label: &str) {
        if self.settings.review_notes == notes {
            return;
        }
        let before = Arc::new(std::mem::replace(
            &mut Arc::make_mut(&mut self.settings).review_notes,
            notes,
        ));
        let after = Arc::new(self.settings.review_notes.clone());
        self.record(vec![Op::ReviewNotes { before, after }], label);
    }
}

impl Document {
    /// Replaces the project's line types and hatch patterns as one undo step named `label` (inside an open step,
    /// part of it; docs/adr/1002 §4). Nothing happens when they are the same.
    pub fn set_pattern_tables(
        &mut self,
        line_types: Vec<kentos_contracts::LineTypeDef>,
        hatch_patterns: Vec<kentos_contracts::HatchPatternDef>,
        label: &str,
    ) {
        if self.settings.line_types == line_types && self.settings.hatch_patterns == hatch_patterns
        {
            return;
        }
        let before = Arc::new((
            self.settings.line_types.clone(),
            self.settings.hatch_patterns.clone(),
        ));
        let after = Arc::new((line_types, hatch_patterns));
        self.record(vec![Op::PatternTables { before, after }], label);
    }

    /// Replaces the approved sheet template revisions as one undo step named `label` (inside an open step, part of
    /// it; docs/adr/1100 §3). Nothing happens when they are the same.
    pub fn set_approved_sheet_templates(
        &mut self,
        templates: Vec<kentos_contracts::ApprovedSheetTemplate>,
        label: &str,
    ) {
        if self.settings.approved_sheet_templates == templates {
            return;
        }
        let before = Arc::new(std::mem::replace(
            &mut Arc::make_mut(&mut self.settings).approved_sheet_templates,
            templates,
        ));
        let after = Arc::new(self.settings.approved_sheet_templates.clone());
        self.record(vec![Op::ApprovedSheetTemplates { before, after }], label);
    }
}
