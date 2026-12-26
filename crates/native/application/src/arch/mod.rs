//! The modules of this folder: Mimari's commands (feature `mod-arch`) and the few of them every program reaches. Each
//! is named from the crate's root as
//! before (`crate::registry`, not this module's path): lib.rs re-exports what is declared here.
//!
//! A new file of the folder is declared here, in its place by name, behind the discipline's feature unless every
//! program reaches it (tests/all/module_features.rs lists those).

// Mimari denetim (docs/adr/0703).
pub mod arch_audit;
pub mod arch_bonds;
#[path = "dispatch.rs"]
pub(crate) mod arch_dispatch;
// Döşeme ve Döşemeyi düzenle (docs/adr/0722).
pub mod arch_edit;
pub mod arch_elements;
// Paralel kaydır'ın referansı ve Bu uzaklığı koru (docs/adr/2580).
pub mod arch_exceptions;
pub mod arch_form_answers;
// Binanın IFC 4.3'ü: kentos-ifc'in bağdaştırıcısı (docs/adr/8047).
pub mod arch_ifc;
pub mod arch_performance;
// IFC dosyalarının koordinat sistemi ve harita dönüşümü: binanın ve yolun ortak kaynağı (docs/adr/8072 §3).
pub mod arch_recognize;
#[path = "walk.rs"]
pub mod arch_walk;
// Sorunları BCF olarak yazar ve okur (docs/adr/8103).
pub mod bcf_exchange;
pub mod box_grid;
pub mod calc_tables;
pub mod casework_edit;
pub mod casework_run;
pub mod color_legend;
// Dijital proje denetimi: EK-9'un modelin cevapladığı soruları (docs/adr/8047 §9).
// Kolonun geçici ölçüleri (docs/adr/0712).
pub mod column_distances;
// Son teslim edilen model (docs/adr/8116): the delivered package's model read as it went, the form's facts from it.
pub mod delivered_model;
pub mod delivery_compare;
pub mod delivery_edit;
// Kapı ve pencere tipleri (docs/adr/0772).
pub(crate) mod door_audit;
pub(crate) mod edge_shift_reference;
pub mod element_types_edit;
pub mod elevation;
// Türetilmiş çizim: oda iç görünüşü (docs/adr/0799).
pub mod elevations;
pub mod elevations_edit;
pub mod elevations_query;
pub mod elevator_cabins;
pub mod fire_audit;
pub mod fire_marks;
// İki IFC revizyonunu GlobalId ile karşılaştırır (docs/adr/8103).
pub mod form_host;
pub mod ifc_compare;
pub mod ifc_facts;
// Bir IFC dosyasını okuyup anlatır: görüntüleyicinin okuma yüzü (docs/adr/8073 §6).
pub(crate) mod edge_bonds;
pub(crate) mod grid_refs;
pub mod ifc_inspect;
pub mod joinery_audit;
pub mod legends;
pub mod levels_assign;
pub mod material_quantities;
pub mod materials_edit;
pub mod modules_edit;
pub mod modules_query;
pub mod north;
pub mod opening_codes;
pub mod opening_distances;
pub mod opening_placement;
pub(crate) mod opening_types;
pub mod opening_types_edit;
pub(crate) mod openings;
pub mod openings_create;
pub mod openings_edit;
pub mod openings_query;
pub mod options_edit;
pub mod options_query;
pub mod parking_audit;
pub mod permit_set;
pub mod program_check;
pub mod program_edit;
pub mod provisions_audit;
pub mod railing_audit;
pub mod railing_voids;
pub mod regulation_audit;
pub mod review_notes;
pub mod revisions;
pub mod roof_audit;
pub mod roof_walls;
pub mod roofs;
pub mod schedules;
pub mod sections;
pub mod sections_edit;
pub mod sections_query;
pub mod shadows;
pub mod sheets_permit;
pub mod site_ground;
pub mod site_set;
pub mod slab_quantities;
pub mod slabs;
pub mod slabs_create;
pub mod slabs_edit;
pub mod spaces;
pub mod spaces_create;
pub mod spaces_discover;
pub mod spaces_edit;
pub mod spaces_finish;
pub mod spaces_number;
pub mod spaces_quantities;
pub mod spaces_separators;
pub mod table_schedule;
pub mod tags;
pub(crate) mod template_review;
pub mod templates_apply;
pub mod underlay_check;
pub mod underlay_edit;
pub mod viewmarks;
pub mod views_edit;
pub mod wall_distances;
pub(crate) mod wall_reference;
pub mod walls;
pub mod walls_create;
pub mod walls_edit;
pub mod walls_from_lines;
pub mod walls_joins;
pub mod walls_partition;
pub mod walls_rectangle;
