//! The GIS layer's windows as the shell asks them (plan/bakim.md BK-30): a window's title and a usage trace's answer,
//! and what goes when the shell closes it. The shell has one arm each for `Dialog::Gis`; the windows' own arms are
//! here.

use crate::app::{App, Dialog, Message};
use crate::gis;
use crate::gis::GisDialogKind;
use crate::traces::Control;

impl App {
    /// A GIS window's title, as a usage trace names it.
    pub(crate) fn gis_dialog_title(&self, kind: GisDialogKind) -> String {
        match kind {
            GisDialogKind::AttributeValues => crate::attribute_values::VALUES_TITLE.to_owned(),
            GisDialogKind::LayerMerge => crate::layer_merge::MERGE_TITLE.to_owned(),
            GisDialogKind::DataProfile => crate::data_profile::PROFILE_TITLE.to_owned(),
            GisDialogKind::SourceStatus => crate::source_status::STATUS_TITLE.to_owned(),
            GisDialogKind::LayerFields => crate::layer_fields::FIELDS_TITLE.to_owned(),
            GisDialogKind::TopologyRules => crate::topology::rules::RULES_TITLE.to_owned(),
            GisDialogKind::AddressData => crate::address::data::TITLE.to_owned(),
            GisDialogKind::AddressProviders => crate::address::providers::TITLE.to_owned(),
            GisDialogKind::TimeLayer => crate::temporal::layer::TITLE.to_owned(),
            GisDialogKind::Sensors => crate::temporal::sensors::TITLE.to_owned(),
            GisDialogKind::LayerFilter => crate::layer_filters::TITLE.to_owned(),
            GisDialogKind::FieldsWrite => crate::features::write::TITLE_CALC.to_owned(),
            GisDialogKind::LayerInfo => crate::layer_info::TITLE.to_owned(),
            GisDialogKind::DatasetInfo => crate::dataset_window::TITLE.to_owned(),
            GisDialogKind::Labelling => crate::labelling::TITLE.to_owned(),
            GisDialogKind::Scenario => self.scenario_title(),
            GisDialogKind::Forms => crate::forms::designer::TITLE.to_owned(),
            GisDialogKind::FormEntry => crate::forms::entry::TITLE.to_owned(),
            GisDialogKind::Relations => crate::forms::relations::TITLE.to_owned(),
            GisDialogKind::Joins => crate::joins_window::TITLE.to_owned(),
            GisDialogKind::EventLinks => crate::event_links_window::TITLE.to_owned(),
            GisDialogKind::TableStyles => crate::forms::table_styles::TITLE.to_owned(),
            GisDialogKind::Subtypes => crate::forms::subtypes::TITLE.to_owned(),
            GisDialogKind::Contingents => crate::forms::contingents::TITLE.to_owned(),
            GisDialogKind::LayerRules => crate::forms::layer_rules::TITLE.to_owned(),
            GisDialogKind::LayerIndexes => crate::forms::layer_indexes::TITLE.to_owned(),
            GisDialogKind::Domains => crate::forms::domains::TITLE.to_owned(),
            GisDialogKind::FormAudit => crate::forms::audit::TITLE.to_owned(),
            GisDialogKind::FeaturesCode => crate::features_window::TITLE.to_owned(),
            GisDialogKind::FeaturesReconcile => crate::features_reconcile_window::TITLE.to_owned(),
            GisDialogKind::Impact => crate::impact_window::TITLE.to_owned(),
            GisDialogKind::DataCompare => crate::data_compare::COMPARE_TITLE.to_owned(),
            GisDialogKind::LayerExport => self.layer_export_title(),
            other => format!("{:?}", Dialog::Gis(other)),
        }
    }

    /// The message a usage trace's `control` on a GIS window sends.
    pub(crate) fn gis_dialog_control(
        &self,
        kind: GisDialogKind,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        match kind {
            GisDialogKind::AttributeValues => self.attribute_values_control(control),
            GisDialogKind::LayerMerge => self.layer_merge_control(control),
            GisDialogKind::LayerTranslate => self.layer_translate_control(control),
            GisDialogKind::DataProfile => self.data_profile_control(control),
            GisDialogKind::SourceStatus => self.source_status_control(control),
            GisDialogKind::LayerFields => self.layer_fields_control(control),
            GisDialogKind::TopologyRules => self.topology_rules_control(control),
            GisDialogKind::AddressData => self.address_data_control(control),
            GisDialogKind::AddressProviders => self.address_providers_control(control),
            GisDialogKind::TimeLayer => self.time_layer_control(control),
            GisDialogKind::LayerFilter => self.layer_filter_control(control),
            GisDialogKind::LayerInfo => self.layer_info_control(control),
            GisDialogKind::DatasetInfo => self.dataset_info_control(control),
            GisDialogKind::Labelling => self.labelling_control(control),
            GisDialogKind::Scenario => self.scenario_control(control),
            GisDialogKind::Forms => self.forms_control(control),
            GisDialogKind::FormEntry => self.form_entry_control(control),
            GisDialogKind::Relations => self.relations_control(control),
            GisDialogKind::Joins => self.joins_control(control),
            GisDialogKind::EventLinks => self.event_links_control(control),
            GisDialogKind::TableStyles => self.table_styles_control(control),
            GisDialogKind::Subtypes => self.subtypes_control(control),
            GisDialogKind::Contingents => self.contingents_control(control),
            GisDialogKind::LayerRules => self.layer_rules_control(control),
            GisDialogKind::LayerIndexes => self.layer_indexes_control(control),
            GisDialogKind::Domains => self.domains_control(control),
            GisDialogKind::FormAudit => self.form_audit_control(control),
            GisDialogKind::FeaturesCode => self.features_code_control(control),
            GisDialogKind::FeaturesReconcile => self.features_reconcile_control(control),
            GisDialogKind::Impact => self.impact_control(control),
            GisDialogKind::Reproject => self.reproject_control(control),
            GisDialogKind::DataCompare => self.data_compare_control(control),
            GisDialogKind::LayerExport => self.layer_export_control(control),
            other => Err(format!(
                "{:?} penceresi izden yanıtlanamıyor",
                Dialog::Gis(other)
            )),
        }
    }

    /// A GIS window closed by the shell (`close_dialog` has taken it off the screen): what it holds goes, or a
    /// question over it goes first and the window stays.
    pub(crate) fn gis_dialog_closed(&mut self, kind: GisDialogKind) {
        match kind {
            // The answer that changes nothing (revisions.rs `cancel`).
            GisDialogKind::Processing => {
                self.gis.processing.dialog = None;
                self.gis.processing.batch = None;
            }
            // A question or a rename closes first; picking for Katman stili goes back to it.
            // Changes are asked about first; the window under it comes back (style/designer/).
            // A menu, a carried tool and a question go first; changes are asked about (processing/designer/).
            GisDialogKind::ModelDesigner => {
                self.dialog = Some(Dialog::Gis(gis::GisDialogKind::ModelDesigner));
                self.designer_close();
            }
            // A window over it, a question, then unsaved changes are asked about (style/svgedit/).
            // Blok ekle's point is dropped; the tool waits for the next.
            GisDialogKind::AttributeValues => self.attribute_values_closed(),
            GisDialogKind::LayerMerge => self.gis.layer_merge = None,
            GisDialogKind::TimeLayer => self.gis.time.layer = None,
            GisDialogKind::Sensors => self.gis.time.sensors = None,
            GisDialogKind::LayerFilter => self.gis.layer_filter = None,
            GisDialogKind::FieldsWrite => self.gis.features.write = None,
            GisDialogKind::LayerInfo => self.gis.layer_info = None,
            GisDialogKind::DatasetInfo => self.gis.dataset_info = None,
            GisDialogKind::Labelling => self.gis.labelling = None,
            GisDialogKind::Scenario => self.gis.time.scenario = None,
            // The value list's window first, then Alanlar.
            GisDialogKind::LayerFields
                if self
                    .gis
                    .layer_fields
                    .as_ref()
                    .is_some_and(crate::layer_fields::Window::listing) =>
            {
                let _ = self.layer_fields_event(crate::layer_fields::Event::ListCancel);
                self.dialog = Some(Dialog::Gis(gis::GisDialogKind::LayerFields));
            }
            GisDialogKind::LayerFields => self.gis.layer_fields = None,
            GisDialogKind::TopologyRules => self.gis.topology_rules = None,
            GisDialogKind::DataCompare => self.gis.data_compare = None,
            GisDialogKind::PointBatch => self.gis.points.close_batch(),
            // Formla düzenle: its Vazgeç, which asks first when something was typed (docs/adr/0443 §6).
            GisDialogKind::FormEntry => {
                self.dialog = Some(Dialog::Gis(gis::GisDialogKind::FormEntry));
                let _ = self.form_entry_event(crate::forms::entry::Event::Cancel);
            }
            _ => {}
        }
    }
}
