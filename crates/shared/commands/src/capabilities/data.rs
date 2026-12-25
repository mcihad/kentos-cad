//! What the commands of references, rasters, sensors, point clouds, meshes and views take and how they answer (docs/adr/0253 §7): one of the parts the table
//! was cut into, in its order (docs/adr/8054 §4).

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    // External references (docs/adr/0348).
    Entry {
        id: "cad.xrefs.edit",
        refusals: &[
            &[
                "xref_not_found",
                "nested_xref",
                "not_finite",
                "invalid_scale",
            ],
            LAYER,
            &[
                "invalid_file_path",
                "file_not_found",
                "import_unreadable",
                "pdf_page_not_found",
                "xref_cycle",
                "xref_empty",
                "block_refused",
            ],
            &["not_an_underlay", "invalid_underlay"],
            REVISION,
        ],
        warnings: &[
            "objects_left_out",
            "layer_hidden",
            "pdf_left_out",
            "ties_break",
        ],
        targets: none,
    },
    Entry {
        id: "cad.xrefs.list",
        refusals: &[],
        warnings: &[],
        targets: none,
    },
    // Resmin kaynağı (docs/adr/0350 §1).
    Entry {
        id: "cad.images.edit",
        refusals: &[
            &[
                "no_entities",
                "invalid_uid",
                "entity_not_found",
                "not_an_image",
                "layer_locked",
                "nothing_to_embed",
            ],
            &["invalid_file_path", "file_not_found", "import_unreadable"],
            REVISION,
        ],
        warnings: &["layer_locked"],
        targets: || vec![target(None, &["image"], &[], Some("not_an_image"), None)],
    },
    // Kırp (docs/adr/0351 §1).
    Entry {
        id: "cad.inserts.clip",
        refusals: &[
            &[
                "no_entities",
                "invalid_uid",
                "entity_not_found",
                "not_an_insert",
                "layer_locked",
                "invalid_clipping",
                "not_clipped",
            ],
            REVISION,
        ],
        warnings: &["layer_locked", "clip_empty"],
        targets: || vec![target(None, &["insert"], &[], Some("not_an_insert"), None)],
    },
    // Bağlı dosyaların durumu (docs/adr/0349 §2).
    Entry {
        id: "cad.assets.check",
        refusals: &[],
        warnings: &[],
        targets: none,
    },
    // Pafta seti (docs/adr/0347 §1).
    Entry {
        id: "cad.sheets.set",
        refusals: &[&["entity_not_found", "book_unreadable"]],
        warnings: &[],
        targets: none,
    },
    // Proje gezgini (docs/adr/0778).
    Entry {
        id: "cad.navigator.read",
        refusals: &[&["entity_not_found", "book_unreadable"]],
        warnings: &[],
        targets: none,
    },
    // Work templates (docs/adr/0346 §1).
    Entry {
        id: "cad.templates.apply",
        refusals: &[
            &[
                "unknown_template",
                "invalid_template_unit",
                "template_settings_conflict",
                "unit_needs_local",
                "book_unreadable",
            ],
            SHEET_CORE,
            REVISION,
        ],
        warnings: &["template_unit_kept"],
        targets: none,
    },
    // Duvar birleşimleri (docs/adr/0340 §2): read-only.
    Entry {
        id: "cad.walls.joins",
        refusals: &[&["invalid_uid", "entity_not_found", "not_a_wall"]],
        warnings: &[],
        targets: || vec![target(None, &["wall"], &[], Some("not_a_wall"), None)],
    },
];
