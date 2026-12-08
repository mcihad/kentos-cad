//! The export windows answered as a usage trace uses them (plan/bakim.md BK-102): GeoJSON, KML/KMZ, GPX and Farklı
//! kaydet, by the words they show. A control already so sends nothing, one that is off sends nothing, one the window
//! does not show is refused with why; what the controls set is what the command's input says.

use kentos_commands::{ExportEncoding, ExportExisting, ExportFormat};

use super::tests::run;
use super::zs_tests::{cases, opened_setup};
use crate::app::App;
use crate::layer_export::Event as Export;
use crate::traces::Control;

/// The drawing of `cad.layers.export`'s WGS 84 cases (three layers: Kotlu, Karma, Düz) without its data layer.
fn drawing() -> App {
    let mut setup = cases("cad.layers.export.wgs84")["setup"].clone();
    setup["layers"]
        .as_array_mut()
        .expect("layers")
        .retain(|l| l["id"] != "serbest");
    opened_setup(&setup)
}

/// The control's message sent; it must send one.
fn sent(app: &mut App, control: Control<'_>) {
    let m = app
        .dialog_control(control)
        .unwrap_or_else(|why| panic!("{control}: {why}"))
        .unwrap_or_else(|| panic!("{control} sends nothing"));
    let task = app.update(m);
    crate::files_testing::drive(app, task);
}

/// Whether the control sends nothing (already so, or off).
fn quiet(app: &App, control: Control<'_>) -> bool {
    app.dialog_control(control)
        .unwrap_or_else(|why| panic!("{control}: {why}"))
        .is_none()
}

/// The scope with or without its count, the head box and a layer's box as their clicks would, the coordinates.
#[test]
fn geojson_s_scope_and_layer_boxes_answer_as_their_clicks() {
    let mut app = drawing();
    run(&mut app, "file.export.geojson");
    sent(&mut app, Control::Pick("Yazılacak nesneler", "Tümü"));
    assert!(quiet(&app, Control::Pick("Yazılacak nesneler", "Tümü (6)")));
    assert!(
        app.dialog_control(Control::Pick("Yazılacak nesneler", "Hepsi"))
            .is_err()
    );
    // Every layer in: the head box on sends nothing; off takes every one out, and Dışa aktar… is then off.
    assert!(quiet(&app, Control::Check("Bütün katmanlar", true)));
    sent(&mut app, Control::Check("Bütün katmanlar (3)", false));
    assert!(quiet(&app, Control::Check("Bütün katmanlar", false)));
    assert!(
        quiet(&app, Control::Press("Dışa aktar…")),
        "nothing to write"
    );
    sent(&mut app, Control::Check("Bütün katmanlar", true));
    // One layer out: the head box off would take every one in first, which the window has no click for.
    let karma = app.layer_path("karma");
    sent(&mut app, Control::Check(&karma, false));
    assert!(quiet(&app, Control::Check(&karma, false)));
    assert!(
        app.dialog_control(Control::Check("Bütün katmanlar", false))
            .is_err()
    );
    assert!(
        app.dialog_control(Control::Check("Yok böyle bir katman", true))
            .is_err()
    );
    assert!(!quiet(&app, Control::Press("Dışa aktar…")));
    sent(
        &mut app,
        Control::Pick("Koordinatlar", "Proje koordinatları (eski GeoJSON)"),
    );
    assert!(quiet(
        &app,
        Control::Pick("Koordinatlar", "Proje koordinatları (eski GeoJSON)")
    ));
    assert!(
        app.dialog_control(Control::Pick("Koordinatlar", "UTM"))
            .is_err()
    );
    sent(&mut app, Control::Press("Vazgeç"));
    assert!(app.exchange.is_none(), "closed");
}

/// KML/KMZ's Dosya and GPX's Çizgiler by their choices' words; the other window's field is not there.
#[test]
fn kml_s_file_and_gpx_s_lines_are_picked_by_their_words() {
    let mut app = drawing();
    run(&mut app, "file.export.kml");
    assert!(quiet(&app, Control::Pick("Dosya", "KML")));
    sent(&mut app, Control::Pick("Dosya", "KMZ (sıkıştırılmış)"));
    assert!(quiet(&app, Control::Pick("Dosya", "KMZ (sıkıştırılmış)")));
    assert!(
        app.dialog_control(Control::Pick("Çizgiler", "Rota (rte)"))
            .is_err()
    );
    sent(&mut app, Control::Press("Vazgeç"));

    run(&mut app, "file.export.gpx");
    sent(&mut app, Control::Pick("Çizgiler", "Rota (rte)"));
    assert!(quiet(&app, Control::Pick("Çizgiler", "Rota (rte)")));
    assert!(app.dialog_control(Control::Pick("Dosya", "KML")).is_err());
}

/// Farklı kaydet's fields set by their words are the command's input; a choice the format does not offer is refused.
#[test]
fn farkli_kaydet_s_fields_set_by_their_words_are_the_command_s_input() {
    let mut app = drawing();
    let _ = app.layer_export_event(Export::Open("kotlu".into(), false));
    sent(
        &mut app,
        Control::Pick("Biçim", "CSV (virgülle ayrılmış değerler)"),
    );
    sent(&mut app, Control::Fill("Dosya", "/tmp/kotlu.csv"));
    assert!(quiet(&app, Control::Fill("Dosya", "/tmp/kotlu.csv")));
    sent(&mut app, Control::Fill("Ayırıcı", ";"));
    sent(
        &mut app,
        Control::Pick("Kodlama", "Windows-1254 (Türkçe Windows)"),
    );
    sent(
        &mut app,
        Control::Check("Noktaları X ve Y sütunlarıyla yaz (WKT yerine)", true),
    );
    sent(
        &mut app,
        Control::Pick("Ne yapılsın", "Dosyanın üstüne yaz"),
    );
    assert!(
        app.dialog_control(Control::Pick("Ne yapılsın", "Katmana ekle"))
            .is_err(),
        "a table's way only for a table"
    );
    assert!(
        app.dialog_control(Control::Fill("Tablo adı", "park"))
            .is_err(),
        "no table name for a file"
    );
    sent(&mut app, Control::Pick("Z boyutu", "Yazma"));
    sent(&mut app, Control::Check("M boyutunu yaz", true));
    sent(&mut app, Control::Pick("Kapsam", "Görünümdekiler"));
    let w = app.gis.layer_export.as_ref().expect("the window");
    assert_eq!(w.extent(), crate::layer_export_extent::Extent::View);
    let input = app.export_input(w);
    assert_eq!(input.format, ExportFormat::Csv);
    assert_eq!(input.path.as_deref(), Some("/tmp/kotlu.csv"));
    assert_eq!(input.encoding, Some(ExportEncoding::Windows1254));
    assert_eq!(input.existing, Some(ExportExisting::OverwriteFile));
    assert_eq!((input.z, input.m), (Some(false), Some(true)));
    let options = input.options.expect("the options");
    assert_eq!(
        (options.separator.as_deref(), options.xy),
        (Some(";"), Some(true))
    );

    sent(&mut app, Control::Pick("Biçim", "GeoPackage"));
    sent(&mut app, Control::Fill("Tablo adı", "park"));
    sent(&mut app, Control::Check("Mekânsal dizin yap", false));
    sent(&mut app, Control::Pick("Ne yapılsın", "Katmana ekle"));
    let input = app.export_input(app.gis.layer_export.as_ref().expect("the window"));
    assert_eq!(input.name.as_deref(), Some("park"));
    assert_eq!(input.existing, Some(ExportExisting::Append));
    assert_eq!(input.options.and_then(|o| o.no_spatial_index), Some(true));
    sent(&mut app, Control::Press("Vazgeç"));
    assert!(app.gis.layer_export.is_none(), "closed");
}
