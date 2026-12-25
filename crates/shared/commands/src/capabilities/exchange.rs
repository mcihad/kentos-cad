//! What the commands of heights given to objects and of the building's exchange files (IFC, BCF) take and how they answer (docs/adr/0253 §7): one of the parts the table
//! was cut into, in its order (docs/adr/8054 §4).

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    // Eğimle kot ver (docs/adr/1290).
    Entry {
        id: "cad.entities.grade",
        refusals: &[
            REVISION,
            &[
                "invalid_uid",
                "entity_not_found",
                "not_a_path",
                "wrong_place",
                "invalid_input",
                "elevation_missing",
                "no_intersection",
                "layer_locked",
            ],
        ],
        warnings: &[],
        targets: none,
    },
    // Referanstan kot ver (docs/adr/3780).
    Entry {
        id: "cad.entities.raise",
        refusals: &[
            REVISION,
            &[
                "invalid_uid",
                "entity_not_found",
                "not_a_path",
                "wrong_place",
                "invalid_input",
                "elevation_missing",
                "layer_locked",
            ],
        ],
        warnings: &[],
        targets: none,
    },
    // KentOS Mimari's building as IFC 4.3 (docs/adr/8047).
    Entry {
        id: "cad.arch.ifc",
        refusals: &[&["invalid_file_path", "file_exists", "invalid_ifc"]],
        warnings: &["export_losses"],
        targets: none,
    },
    // An IFC file read and described (docs/adr/8073 §6).
    Entry {
        id: "cad.ifc.inspect",
        refusals: &[&[
            "invalid_file_path",
            "ifc_unreadable",
            "ifc_object_not_found",
        ]],
        warnings: &["ifc_read_findings"],
        targets: none,
    },
    // Two revisions of an IFC model compared (docs/adr/8103).
    Entry {
        id: "cad.ifc.compare",
        refusals: &[&["invalid_file_path", "invalid_tolerance", "ifc_unreadable"]],
        warnings: &["ifc_repeated_global_id"],
        targets: none,
    },
    // Issues written as BCF (docs/adr/8103).
    Entry {
        id: "cad.bcf.write",
        refusals: &[&[
            "invalid_file_path",
            "file_exists",
            "invalid_bcf_topic",
            "ifc_unreadable",
            "ifc_object_not_found",
            "ifc_no_body",
        ]],
        warnings: &[],
        targets: none,
    },
    // Issues read from BCF (docs/adr/8103).
    Entry {
        id: "cad.bcf.read",
        refusals: &[&["invalid_file_path", "bcf_unreadable", "ifc_unreadable"]],
        warnings: &[],
        targets: none,
    },
    // Planı tanı: an exploded plan read as walls and openings (docs/adr/8048).
    Entry {
        id: "cad.arch.recognize",
        refusals: &[
            OBJECTS,
            &[
                "not_finite",
                "recognize_option",
                "plan_unrecognized",
                "level_not_found",
                "invalid_wall",
                "opening_off_wall",
            ],
            LAYER,
            REVISION,
        ],
        warnings: &["layer_locked", "plan_unrecognized", "layer_hidden"],
        targets: none,
    },
];
