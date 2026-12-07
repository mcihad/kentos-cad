//! Koordinat sistemine dönüştür (docs/adr/0201 §8): objects whose coordinates
//! are in another system moved vertex by vertex into the project's, the
//! project's datum choices taken (`crs::transform_in`, docs/adr/0168); arcs and
//! circles first become chords within 1 mm. The Zs go by the rule of Katmanın
//! koordinatlarını dönüştür (`crs_heights::object_zs`, docs/adr/9407 decision
//! 32): they pass where the vertical datum stays; otherwise the run stops with
//! the question unless the Zs are turned (Çevrilsin) or left behind
//! (Bırakılsın). An object with a vertex that has no value in the project's
//! system is not written, and the reason is said.

use kentos_commands::{HeightKind, HeightReference, ZMove, ZWay};
use kentos_geometry_core::crs::Unreached;
use kentos_geometry_core::ops::geoprocess::reproject::reproject_with;
use kentos_native_application::crs_heights::{self, Asking, Grids, Heights, ObjectZs};
use kentos_project::crs::{code, system, systems, title};
use kentos_project::systems::{choices, own};
use serde_json::json;

use super::{
    GEO_KINDS, attrs_of, features_param, geo_scopes, input_notes, layer_param, new_object, shapes,
};
use crate::types::{
    ChangeSet, EnumOption, Feedback, OutputDef, OutputKind, ParamDef, ParamKind, Resolved,
    RunContext, RunResult, Target, Tool,
};

/// Why an object was not written, as the note says it; in the order the notes come.
const REASONS: [(Unreached, &str); 4] = [
    (Unreached::Outside, "izdüşümün dışında"),
    (Unreached::NoLink, "datumlar arasında yol yok"),
    (Unreached::NoGrid, "datum seçiminin ızgarası bu cihazda yok"),
    (Unreached::OutsideGrid, "ızgaranın dışında"),
];

/// The two choices of the Zs, as the window names them.
const HEIGHTS: &str = "Nesnelerin kotları";
const ZS: &str = "Z'ler";
const TURN: &str = "Çevrilsin";
const DROP: &str = "Bırakılsın";

/// What the rule of the Zs calls the tool's inputs: the objects' heights by the choice's name, the answer by its id
/// (its values reworded by `words`).
const ASKING: Asking<'static> = Asking {
    heights: "“Nesnelerin kotları”",
    answer: "z",
};

/// The rule's words as the tool's window says them: the answer by its choice.
fn words(text: &str) -> String {
    text.replace("(z: drop)", &format!("({ZS} › {DROP})"))
        .replace("(z: geoid", &format!("({ZS} › {TURN}"))
}

pub fn tool() -> Tool {
    // The source systems: the registry's but the local one, as a sentence names them.
    let sources = systems()
        .iter()
        .filter(|s| !s.is_local())
        .map(|s| {
            let option = EnumOption::new(&s.srid.to_string(), &title(s));
            match &s.area {
                Some(area) => option.hint(area),
                None => option,
            }
        })
        .collect();
    Tool {
        id: "geometry.reproject".into(),
        label: "Koordinat sistemine dönüştür".into(),
        category: "geometry".into(),
        modules: crate::modules::placed("geometry.reproject"),
        description: "Koordinatları başka bir sistemde olan nesneleri projenin koordinat sistemine dönüştürüp yeni katmana yazar.".into(),
        help: Some([
            "Kaynak sistem, nesnelerin koordinatlarının bugün hangi sistemde olduğudur (örneğin ED50 / TM30 ile alınmış eski bir pafta); hedef her zaman projenin sistemidir. Projenin datum seçimleri (Proje ayarları › Datum dönüşümleri) uygulanır.",
            "Köşeler tek tek dönüştürülür. Yay ve daire kenarları önce 1 mm içinde doğru parçalarına çevrilir, çünkü izdüşüm daireyi daire olarak korumaz.",
            "Z'ler düşey datum aynı kalıyorsa olduğu gibi geçer: iki yan aynı düşey sistemde ya da yalnız izdüşüm değişiyor. Aynı datum başka birimdeyse Z birimle çevrilir. Düşey datum değişiyorsa Z'ler sessizce taşınmaz: Z'ler › Çevrilsin ortometrik kotu geoit modeliyle, elipsoit yüksekliğini datum kaymasıyla çevirir; Bırakılsın nesneleri Z'siz yazar. Seçilmezse araç durur ve nedenini söyler. Nesnelerin kotları, Z'lerin ne olduğunu söyler; projenin kotları Proje ayarları › Kotlar ve epok'tadır.",
            "Bir köşesi projenin sisteminde değeri olmayan nesne (dilimin çok dışında, datumlar arasında yol ya da ızgara yok) yazılmaz ve nedeniyle söylenir. Projenin koordinat sistemi yoksa araç çalışmaz.",
        ]
        .join("\n\n")),
        keywords: [
            "koordinat sistemi", "dönüştür", "izdüşüm", "datum", "reproject", "project", "ED50",
            "TUREF", "WGS 84", "transform", "kot", "geoit",
        ]
        .map(String::from)
        .to_vec(),
        aliases: ["IZDUSUMDEGISTIR", "REPROJECT"].map(String::from).to_vec(),
        icon: Some("geoReproject".into()),
        parameters: vec![
            features_param(
                "input",
                "Nesneler",
                &GEO_KINDS,
                geo_scopes(),
                "Koordinatları kaynak sistemde olan alanlar, çizgiler ve noktalar.",
            ),
            ParamDef::new("source", "Kaynak sistem", ParamKind::Choice { options: sources })
                .default_value(json!("4326"))
                .describe("Nesnelerin koordinatlarının sistemi; hedef projenin sistemidir."),
            ParamDef::new(
                "heights",
                HEIGHTS,
                // Three short names, side by side; each one's full sentence is its hint.
                ParamKind::Choice {
                    options: vec![
                        EnumOption::new("unknown", "Belirtilmemiş")
                            .hint("Z'lerin ne olduğu bilinmiyor: düşey datum değişiyorsa Z'ler çevrilemez."),
                        EnumOption::new("ellipsoidal", "Elipsoit")
                            .hint("Elipsoit yüksekliği: kaynak sistemin datumunun elipsoidinden."),
                        EnumOption::new("project", "Projeninki").hint(
                            "Projenin kotlarıyla aynı düşey sistemde (Proje ayarları › Kotlar ve epok).",
                        ),
                    ],
                },
            )
            .default_value(json!("unknown"))
            .describe("Nesnelerin Z'lerinin ne olduğu; projeninkiyle aynı düşey sistemdeyse Z'ler olduğu gibi geçer."),
            ParamDef::new(
                "z",
                ZS,
                ParamKind::Choice {
                    options: vec![
                        EnumOption::new("ask", "Sorulsun")
                            .hint("Düşey datum değişiyorsa araç durur ve nedenini söyler."),
                        EnumOption::new("geoid", TURN).hint(
                            "Ortometrik kot geoit modeliyle, elipsoit yüksekliği datum kaymasıyla çevrilir.",
                        ),
                        EnumOption::new("drop", DROP).hint("Nesneler Z'siz yazılır ve sayılarak söylenir."),
                    ],
                },
            )
            .default_value(json!("ask"))
            .describe("Düşey datum değişiyorsa Z'lere ne olacağı; Sorulsun'da araç durur ve nedenini söyler."),
            layer_param("Dönüştürülen", "#AB4ABA"),
        ],
        outputs: vec![
            OutputDef::new("moved", "Dönüştürülen nesneler", OutputKind::Features),
            OutputDef::new("count", "Yazılan nesne sayısı", OutputKind::Number),
        ],
        targets: vec![Target::Client, Target::Worker],
        validate: None,
        preview: None,
        run: Some(run),
    }
}

/// What the run says of the Zs of `n` objects written: their way, or that they were left behind.
fn z_note(zs: &ObjectZs, n: usize, feedback: &mut dyn Feedback) {
    if n == 0 {
        return;
    }
    match zs {
        ObjectZs::None => {}
        ObjectZs::Dropped => {
            if let Some(w) = zs.warning(n as u32, "z") {
                feedback.warn(words(&w.message));
            }
        }
        ObjectZs::Moved(_, how) => feedback.info(match how {
            ZWay::Kept => format!("{n} nesnenin Z'si olduğu gibi kaldı: düşey datum değişmiyor."),
            ZWay::Unit => {
                format!("{n} nesnenin Z'si projenin kot birimine çevrildi: düşey datum aynı.")
            }
            _ => format!(
                "{n} nesnenin Z'si çevrildi: ortometrik kot geoit modeliyle, elipsoit yüksekliği datum kaymasıyla."
            ),
        }),
    }
}

fn run(v: &Resolved<'_>, ctx: &RunContext<'_>, feedback: &mut dyn Feedback) -> RunResult {
    let settings = ctx.doc.settings();
    let Some(project) = own(settings).filter(|n| n.system.is_some()) else {
        return RunResult::refused(
            "Projenin koordinat sistemi yok; önce Proje ayarları'nda sistem seçin.".into(),
        );
    };
    let source = v.text("source");
    let Some((src, from)) = source
        .parse::<u32>()
        .ok()
        .and_then(system)
        .and_then(|s| Some((s, s.transform_system()?)))
    else {
        return RunResult::refused(format!("Kaynak sistem bilinmiyor: {source}."));
    };
    if src.srid == settings.srid {
        return RunResult::refused(
            "Kaynak sistem projenin sistemiyle aynı; dönüştürülecek bir şey yok.".into(),
        );
    }
    let Some(to) = project.system.as_ref() else {
        return RunResult::refused(
            "Projenin koordinat sistemi yok; önce Proje ayarları'nda sistem seçin.".into(),
        );
    };
    let input = &v.features("input").entities;
    let shapes = shapes(input);
    // The objects with Zs and what becomes of them, before anything moves.
    let ellipsoidal = HeightReference {
        kind: HeightKind::Ellipsoidal,
        vertical_srid: None,
        geoid: None,
    };
    let objects = match v.text("heights") {
        "ellipsoidal" => Some(&ellipsoidal),
        "project" => settings.heights.as_ref(),
        _ => None,
    };
    let answer = match v.text("z") {
        "geoid" => Some(ZMove::Geoid),
        "drop" => Some(ZMove::Drop),
        _ => None,
    };
    let with = shapes.iter().filter(|s| s.has_z()).count() as u32;
    let zs = match crs_heights::object_zs(&from, to, settings, objects, with, answer, &ASKING) {
        Ok(zs) => zs,
        Err(asked) => return RunResult::refused(words(&asked.message)),
    };
    let unchanged = Heights::Unchanged;
    let (heights, drop) = match &zs {
        ObjectZs::Moved(heights, _) => (heights, false),
        ObjectZs::Dropped => (&unchanged, true),
        ObjectZs::None => (&unchanged, false),
    };
    let grids = Grids::of(heights, None);
    input_notes(feedback, input, &[], true);
    feedback.progress(0.0, "Köşeler dönüştürülüyor");
    let picks = choices(settings);
    let mut moved = |p, z| crs_heights::move_point(&from, to, p, z, heights, &grids, &picks);
    let layer = &v.layer("layer").id;
    let mut add = Vec::new();
    let mut arcs = 0usize;
    let mut with_written = 0usize;
    let mut errors: Vec<Unreached> = Vec::new();
    for (e, s) in input.iter().zip(&shapes) {
        let r = reproject_with(s, &mut moved, drop);
        match r.shape {
            Some(shape) => {
                if r.chorded > 0 {
                    arcs += 1;
                }
                if s.has_z() {
                    with_written += 1;
                }
                if let Some(object) = new_object(shape, layer, attrs_of(e)) {
                    add.push(object);
                }
            }
            None => errors.extend(r.error),
        }
    }
    if arcs > 0 {
        feedback.warn(format!(
            "{arcs} nesnenin yayları 1 mm içinde doğru parçalarına çevrildi."
        ));
    }
    for (why, text) in REASONS {
        let n = errors.iter().filter(|e| **e == why).count();
        if n > 0 {
            feedback.warn(format!(
                "{n} nesnenin bir köşesi dönüştürülemedi ({text}); yazılmadı."
            ));
        }
    }
    z_note(&zs, with_written, feedback);
    let count = add.len();
    RunResult {
        changes: Some(ChangeSet {
            add,
            ..ChangeSet::default()
        }),
        outputs: [("count".to_owned(), json!(count))].into_iter().collect(),
        summary: Some(format!(
            "{count} nesne dönüştürüldü: {} → {}.",
            code(src),
            project.code
        )),
        ..RunResult::default()
    }
}
