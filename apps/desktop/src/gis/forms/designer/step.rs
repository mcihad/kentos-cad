//! Every event of the Formlar window (docs/adr/0403): the copy's items added, changed, moved and
//! removed; forms created, saved, published and removed; the draft kept on this device as it is edited.

use super::*;

/// How a step of the designer ended.
pub(super) enum Stepped {
    /// The window goes back as the step left it, its draft kept.
    Kept(Window),
    /// The step answered by itself: its task; the window is as the step wrote it, or closed.
    Left(Task<Message>),
    /// Not an event of this group.
    Other(Window),
}

/// A change to the form's body, when the window has one: the window is edited.
pub(super) fn edited(w: &mut Window, change: &dyn Fn(&mut FormBody)) {
    if let Some(body) = w.body.as_mut() {
        change(body);
        w.dirty = true;
    }
}

impl App {
    pub(super) fn forms_step(&mut self, event: Event) -> Task<Message> {
        let Some(w) = self.gis.forms_window.clone() else {
            return Task::none();
        };
        let fields = w
            .chosen
            .as_deref()
            .and_then(|id| self.project_forms().iter().find(|f| f.id == id))
            .map(|f| self.layer_fields_of(&f.layer))
            .unwrap_or_default();
        let chosen_item = w.item.clone();

        // One group of events, one function (plan/bakim.md BK-40); every event is named here once.
        let step: fn(&mut App, Window, Event, Vec<LayerField>, Option<String>) -> Stepped =
            match &event {
                Event::Choose(..)
                | Event::NewForm
                | Event::NewName(..)
                | Event::NewLayer(..)
                | Event::CancelNew
                | Event::Create => App::forms_list_step,
                Event::SelectItem(..)
                | Event::InspectorSection(..)
                | Event::FormSettings
                | Event::AddTab
                | Event::AddGroup
                | Event::AddNote
                | Event::AddField(..)
                | Event::NewFieldName(..)
                | Event::NewFieldKind(..)
                | Event::CreateField
                | Event::ConfirmColumn
                | Event::CancelColumn
                | Event::AddRelated
                | Event::AddReference
                | Event::RelatedFrom(..)
                | Event::Palette(..)
                | Event::DropPublish
                | Event::OpenDomains
                | Event::NewDomainForField
                | Event::LinkDomain(..)
                | Event::PropertiesScrolled(..)
                | Event::AddRelationItem(..) => App::forms_items_step,
                Event::SectionName(..)
                | Event::SaveSection
                | Event::InsertSection(..)
                | Event::CommentText(..)
                | Event::AddComment
                | Event::ResolveComment(..)
                | Event::RestoreDraft
                | Event::DropKept => App::forms_sections_step,
                Event::AddDivider
                | Event::AddAction
                | Event::PinnedTool(..)
                | Event::ActionKind(..)
                | Event::ActionStep(..)
                | Event::ActionRuns(..)
                | Event::AddAttachments
                | Event::AddLocation
                | Event::Accept(..)
                | Event::CopyItem
                | Event::PasteItem
                | Event::AddMirror => App::forms_actions_step,
                Event::Suggest(..)
                | Event::LookupLayer(..)
                | Event::LookupKey(..)
                | Event::LookupLabel(..)
                | Event::Lookup(..)
                | Event::MinSearch(..)
                | Event::AddMatch
                | Event::MatchField(..)
                | Event::MatchRecord(..)
                | Event::RemoveMatch(..)
                | Event::RelatedLayer(..)
                | Event::ShowInKind(..)
                | Event::RelatedView(..)
                | Event::RelatedAction(..)
                | Event::RelatedColumn(..)
                | Event::RelatedField(..) => App::forms_lookup_step,
                Event::Move(..)
                | Event::Drop(..)
                | Event::Fold(..)
                | Event::Undo
                | Event::Redo
                | Event::Export
                | Event::Exported(..)
                | Event::Import
                | Event::Imported(..)
                | Event::DraftKept(..)
                | Event::Audit
                | Event::Recompute
                | Event::Changes
                | Event::Flow => App::forms_order_step,
                Event::WorkflowAdd
                | Event::WorkflowRemove
                | Event::WorkflowField(..)
                | Event::WorkflowInitial(..)
                | Event::WorkflowLocked(..)
                | Event::WorkflowDraft(..)
                | Event::WorkflowLog(..)
                | Event::StepAdd
                | Event::StepRemove(..)
                | Event::StepLabel(..)
                | Event::StepFrom(..)
                | Event::StepTo(..)
                | Event::StepValid(..)
                | Event::StepReason(..) => App::forms_workflow_step,
                Event::PreviewRole(..)
                | Event::PreviewFrom(..)
                | Event::PickRecord
                | Event::Preview(..)
                | Event::RemoveItem
                | Event::Text(..)
                | Event::Widget(..)
                | Event::Required(..)
                | Event::ReadOnly(..)
                | Event::Unique(..)
                | Event::ScenarioName(..)
                | Event::RemoveScenario(..)
                | Event::SaveScenario
                | Event::Overridable(..)
                | Event::ReuseLast(..)
                | Event::Redact(..)
                | Event::CheckWarning(..)
                | Event::CheckMoment(..)
                | Event::Collapsed(..)
                | Event::ClearHidden(..)
                | Event::Steps(..)
                | Event::Scope(..)
                | Event::LanguageText(..)
                | Event::LanguageAdd
                | Event::LanguagePick(..)
                | Event::LanguageRemove(..)
                | Event::Translate(..)
                | Event::Across(..)
                | Event::Columns(..)
                | Event::RuleText(..)
                | Event::Builder(..)
                | Event::AddCheck
                | Event::RemoveCheck(..)
                | Event::Name(..) => App::forms_values_step,
                Event::Save
                | Event::Enforce(..)
                | Event::Withdraw(..)
                | Event::RemoveForm
                | Event::Cancel
                | Event::Publish
                | Event::PublishAnyway => App::forms_saving_step,
            };
        let w = match step(self, w, event, fields, chosen_item) {
            Stepped::Kept(w) => w,
            Stepped::Left(task) => return task,
            // The group named above has no arm for it: the program's fault, said.
            Stepped::Other(w) => {
                self.error("Formlar: bu işin işleyicisi eksik.");
                w
            }
        };
        // The draft kept on this device as it is edited (docs/adr/0441 §5): a crash does not lose it. Written off the
        // interface thread (draft.rs).
        let kept = match (w.dirty, w.chosen.clone(), w.body.clone()) {
            (true, Some(form), Some(body)) => {
                self.keep_form_draft(crate::forms::library::KeptDraft {
                    form,
                    name: w.name.clone(),
                    body,
                })
            }
            _ => Task::none(),
        };
        self.gis.forms_window = Some(w);
        kept
    }
}
