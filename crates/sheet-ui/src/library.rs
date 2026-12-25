//! The templates as the gallery shows them (docs/sheet/design.md §11, §13): where a card comes from, its badge, what
//! the gallery offers for it, and which template a sheet was made from.

use crate::store::StoredTemplate;

/// Where a card comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSource {
    /// The program's own, read-only.
    System,
    /// Kept on this device.
    Device,
}

impl CardSource {
    pub(crate) fn badge(self) -> Badge {
        match self {
            CardSource::System => Badge::System,
            CardSource::Device => Badge::Device,
        }
    }
}

/// A card's badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    System,
    Device,
}

impl Badge {
    pub fn label(self) -> &'static str {
        match self {
            Badge::System => "Sistem",
            Badge::Device => "Bu cihazda",
        }
    }

    /// What it means, for its tooltip.
    pub fn tip(self) -> &'static str {
        match self {
            Badge::System => "Uygulamayla gelir; salt okunurdur.",
            Badge::Device => "Bu cihazda saklanan şablonunuz.",
        }
    }
}

impl crate::designer::Designer {
    /// The template a sheet was made from, as this device knows it: its name and revision, by its id among the
    /// system's and the templates kept here.
    pub fn template_of(
        &self,
        origin: &kentos_sheet::model::TemplateOrigin,
    ) -> Option<(String, u32)> {
        let id = origin.template_id.as_str();
        let meta = kentos_sheet::template::system_templates()
            .iter()
            .map(|t| &t.meta)
            .find(|m| m.id == id)
            .or_else(|| self.kept(id).map(|r| &r.template.meta))?;
        Some((meta.name.clone(), meta.revision))
    }

    /// The template kept here under `id`.
    pub(crate) fn kept(&self, id: &str) -> Option<&StoredTemplate> {
        self.user_templates.iter().find(|r| r.id == id)
    }

    /// “Yeni sürüm var”: a newer revision of the sheet's template is kept here. The sheet does
    /// not change by itself (applying it comes in a later phase).
    pub fn template_newer(&self, sheet: &kentos_sheet::model::Sheet) -> bool {
        sheet.origin.as_ref().is_some_and(|o| {
            self.template_of(o)
                .is_some_and(|(_, revision)| revision > o.revision)
        })
    }
}

/// What the gallery offers for a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplateAction {
    Use,
    Duplicate,
    Edit,
    Delete,
}

impl TemplateAction {
    /// The actions under a card's details, in order (Kullan is the window's own button).
    pub const DETAILS: [TemplateAction; 3] = [
        TemplateAction::Duplicate,
        TemplateAction::Edit,
        TemplateAction::Delete,
    ];

    /// What it is called for a card; none: not offered (a system template is read-only: used, copied, edited as a
    /// copy).
    pub fn label(self, source: CardSource) -> Option<&'static str> {
        let system = source == CardSource::System;
        match self {
            TemplateAction::Use => Some("Kullan"),
            TemplateAction::Duplicate if system => Some("Şablonlarıma kopyala"),
            TemplateAction::Duplicate => Some("Çoğalt"),
            TemplateAction::Edit if system => Some("Kopyasını düzenle"),
            TemplateAction::Edit => Some("Düzenle"),
            TemplateAction::Delete => (!system).then_some("Sil"),
        }
    }

    /// What it does, for its tooltip.
    pub fn tip(self) -> &'static str {
        match self {
            TemplateAction::Use => {
                "Seçili şablondan yeni bir pafta yapar; seçilen kâğıda kısıtlarıyla yerleşir."
            }
            TemplateAction::Duplicate => {
                "Şablonun bir kopyasını şablonlarınıza (Benim, bu cihazda) alır."
            }
            TemplateAction::Edit => {
                "Şablonu pafta olarak açar; Şablon olarak kaydet ile geri yazılır. Sistem şablonu değişmez: kopyası kaydedilir."
            }
            TemplateAction::Delete => "Şablonu siler; ondan yapılmış paftalar kalır.",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_template_is_read_only() {
        let label = |a: TemplateAction, s| a.label(s);
        assert_eq!(label(TemplateAction::Delete, CardSource::System), None);
        assert_eq!(
            label(TemplateAction::Edit, CardSource::System),
            Some("Kopyasını düzenle")
        );
        assert_eq!(
            label(TemplateAction::Duplicate, CardSource::System),
            Some("Şablonlarıma kopyala")
        );
        assert_eq!(
            label(TemplateAction::Edit, CardSource::Device),
            Some("Düzenle")
        );
        assert_eq!(
            label(TemplateAction::Delete, CardSource::Device),
            Some("Sil")
        );
    }
}
