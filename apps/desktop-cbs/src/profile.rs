//! KentOS GIS's profile (docs/adr/9195 §5, §6): every tab but Denetim and CAD denetimi; every panel but Bloklar,
//! Gezgin and the map's and road's own; Senaryo too; time, scenarios and typed layers; Katman stili's thematic
//! renderers; every layer menu entry, the data's edit session, the move into a table and the counts too; no blocks and
//! no polyline widths in the tools (Böl's Blok, Çoklu çizgi's Genişlik, the grip menu's Kenar genişliği…), nor a
//! polyline's Genişlik and an area's Maske in Öznitelikler; its new projects in metres. Every surface is placed by a
//! match with no arm for the rest (module_profile.rs).

use kentos_commands::ProjectType;
use kentos_interaction::ToolOption;
use kentos_interaction::point_calc::CalcKind;

use crate::app::Panel;
use crate::bottom::BottomTab;
use crate::layer_entries::LayerEntry;
use crate::module_profile::{ModuleProfile, ProgramWords};
use crate::module_surfaces::{AppSetting, Cell, Formats, PropertyRows, SourceSection};
use crate::project::settings::Section as ProjectSection;

/// KentOS GIS.
pub(crate) struct Gis;

impl ModuleProfile for Gis {
    fn bottom(&self, tab: BottomTab) -> bool {
        use BottomTab as T;
        match tab {
            T::History
            | T::Coords
            | T::Points
            | T::Table
            | T::Statistics
            | T::Chart
            | T::Search
            | T::Address
            | T::Topology
            | T::ExtAudit
            | T::ServiceInfo
            | T::Works
            | T::Messages
            | T::Python => true,
            // A building's audit and a drawing's quality are the CAD programs'.
            T::Audit | T::CadInspection => false,
        }
    }

    fn panel(&self, panel: Panel) -> bool {
        use Panel as P;
        match panel {
            // Şablonlar' object templates are a CBS's feature templates too (docs/adr/0176 §4, 9195 §5).
            P::Layers
            | P::Processing
            | P::Templates
            | P::Sources
            | P::Assistant
            | P::Extension
            | P::Properties => true,
            // Plan analizi reads a CAD drawing's decision areas; a GIS project's zoning data is a typed layer
            // (docs/adr/9255 §15).
            P::Blocks
            | P::Navigator
            | P::RoadProject
            | P::MapWork
            | P::MapSurvey
            | P::PlanAnalysis => false,
        }
    }

    fn cell(&self, cell: Cell) -> bool {
        match cell {
            Cell::MapCrs | Cell::SecondCrs | Cell::Topology | Cell::Overlap | Cell::Scenario => {
                true
            }
            // A CBS project's Kalınlık stays in Görünüm (docs/adr/9185).
            Cell::Level | Cell::LineWeights => false,
        }
    }

    fn project_section(&self, section: ProjectSection) -> bool {
        use ProjectSection as S;
        match section {
            S::General | S::Units | S::Crs | S::Heights | S::Survey | S::Variables => true,
            S::Arch => false,
        }
    }

    fn setting(&self, setting: AppSetting) -> bool {
        match setting {
            AppSetting::Geographic | AppSetting::FormOnCreate | AppSetting::NewProjects => true,
            AppSetting::NewProjectType | AppSetting::NewProjectUnit => false,
            // Where a new CBS project opens (docs/adr/0886 §4).
            AppSetting::NewProjectStart => true,
            // The user's keys and names are the person's, every program's (docs/adr/9308).
            AppSetting::Shortcuts => true,
            // Labels are a CBS's (docs/adr/9316).
            AppSetting::PointLabels => true,
            // A data layer's geometry column gives the Zs, not a choice (docs/adr/9407 decision 35, 49).
            AppSetting::DrawZ => false,
        }
    }

    fn layer_entry(&self, entry: LayerEntry) -> bool {
        use LayerEntry as E;
        match entry {
            E::Activate
            | E::Visibility
            | E::Lock
            | E::Freeze
            | E::Plot
            // The mobile viewer shows every module's project (docs/adr/9197 §2.2, 9198).
            | E::Mobile
            | E::Order
            | E::Service
            | E::Refresh
            | E::SelectObjects
            | E::ZoomTo
            | E::Export
            | E::Migrate
            | E::Counts
            | E::Color
            | E::LineType
            | E::LineWeight
            | E::Style
            | E::Labels
            | E::StyleFiles
            | E::Sld
            | E::Qml
            | E::MapLibre
            | E::Impact
            | E::Fields
            | E::Forms
            | E::Info
            | E::Dataset
            | E::Filter
            | E::Time
            | E::Statistics
            | E::Chart
            | E::Kind
            | E::Crs
            | E::Source
            | E::Snap
            | E::Scenario
            | E::Rename
            | E::Add
            | E::Duplicate
            | E::Merge
            | E::Remove
            // A CBS layer's summary (docs/adr/9350).
            | E::Properties => true,
        }
    }

    fn source_section(&self, section: SourceSection) -> bool {
        match section {
            SourceSection::Databases | SourceSection::Services => true,
        }
    }

    fn rows(&self, rows: PropertyRows) -> bool {
        match rows {
            PropertyRows::Crs
            | PropertyRows::Services
            | PropertyRows::Survey
            | PropertyRows::Topology => true,
            PropertyRows::Mask | PropertyRows::Separators | PropertyRows::MapWork => false,
        }
    }

    fn formats(&self) -> Formats {
        Formats::All
    }

    fn parcels(&self) -> bool {
        true
    }

    fn sheet(&self) -> ProjectType {
        ProjectType::Gis
    }

    fn cloud(&self) -> Option<ProjectType> {
        Some(ProjectType::Gis)
    }

    fn upload(&self) -> ProjectType {
        ProjectType::Gis
    }

    fn hidden_calc(&self) -> &'static [CalcKind] {
        &[]
    }

    fn left_out(&self) -> &'static [ToolOption] {
        // Z ile çiz too: a data layer's objects take their dimension from its geometry column (docs/adr/9407 §4,
        // decision 35).
        &[ToolOption::Blocks, ToolOption::Widths, ToolOption::DrawZ]
    }

    fn thematic(&self) -> bool {
        true
    }

    fn library_hidden(&self) -> &'static [&'static str] {
        &[]
    }

    fn block_libraries(&self) -> &'static [&'static str] {
        // Kitaplık and Blok ekle are the CAD modules' (a CBS project draws its points with symbols).
        &[]
    }

    fn project_tree(&self) -> (&'static str, &'static str) {
        (
            "Yol projesi",
            "Projede yol kaynağı yok: Arazi sekmesinden yüzey, Güzergâh'tan aks oluşturun.",
        )
    }

    fn program(&self) -> ProgramWords {
        ProgramWords {
            makes: "Koordinat sistemi ve ölçekle CBS projesi",
            opens: "KentOS GIS projesi ya da GeoPackage; CAD çizimleri kendi programında açılır",
            asks: "CBS projesi: il, dilim ve proje adı",
            new_title: "Yeni CBS projesi",
        }
    }

    fn stores_projects(&self) -> bool {
        true
    }

    fn program_tab(&self) -> Option<&'static str> {
        None
    }
}
