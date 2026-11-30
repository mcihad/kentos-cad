//! Nesne ekleri on the desktop (docs/adr/0225): the attachments' views and
//! writes (Adres ekle, Eki düzenle, Kaldır, Göm, Dosya ekle), Bilgi kartı ve
//! eylemler, the card and the actions filled for an object, Eylemler ▸, and
//! Konumlu fotoğraflar over the EXIF fixtures. Bilgi's clicks are the shared
//! trace's (fixtures/interaction/v1/identify.json). Test code only.

use crate::gis;
use std::path::PathBuf;

use kentos_commands::{AttachmentKind, Entity};
use kentos_domain::Slot;

use crate::app::{App, Dialog, Message, Picker};
use crate::attachment_scenes::opened;
use crate::attachments::Event;
use crate::files_testing::{app_with_drawing, drive, last_said, scratch};

fn scene() -> App {
    let mut app = app_with_drawing();
    opened(&mut app);
    app
}

fn attachments(app: &App, slot: Slot) -> Vec<kentos_commands::Attachment> {
    app.document
        .as_ref()
        .and_then(|d| d.model.get(slot))
        .map(|e| e.base().attachments.clone())
        .unwrap_or_default()
}

fn undo(app: &mut App) -> Option<String> {
    app.document.as_mut().and_then(|d| d.model.undo())
}

fn fixture(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(path)
}

#[test]
fn the_views_say_where_each_attachment_is() {
    let app = scene();
    let views = app.attachment_views(Slot(1));
    let seen: Vec<(AttachmentKind, &str, Option<&str>)> = views
        .iter()
        .map(|v| (v.kind, v.source.as_str(), v.key.as_deref()))
        .collect();
    assert_eq!(seen.len(), 4);
    assert_eq!(seen[0].0, AttachmentKind::Photo);
    assert_eq!(seen[0].1, "Gömülü fotoğraf (320×240 piksel)");
    assert!(seen[0].2.is_some_and(|k| k.starts_with("asset:resim-")));
    // The deed beside the drawing is found; a document has no photo key.
    assert_eq!(
        seen[2],
        (
            AttachmentKind::Document,
            "Bağlı dosya: tapu-101-5.pdf",
            None
        )
    );
    assert_eq!(
        seen[3],
        (
            AttachmentKind::Link,
            "https://imar.example.org/ada/101/parsel/5",
            None
        )
    );
}

#[test]
fn an_address_is_added_edited_and_removed_one_step_each() {
    let mut app = scene();
    app.selection.set([Slot(4)]);
    let _ = app.update(Message::Run("attachment.addLink"));
    assert!(app.shows(&crate::attachments::ATTACHMENT));
    assert_eq!(app.attachment_title(), crate::attachments::LINK_TITLE);
    // No address yet: Kaydet writes nothing.
    let _ = app.attachment_event(Event::FormSave);
    assert!(attachments(&app, Slot(4)).is_empty());
    assert!(app.shows(&crate::attachments::ATTACHMENT));
    // Not http or https: still nothing.
    let _ = app.attachment_event(Event::FormUrl("ftp://imar.example.org/x".to_owned()));
    let _ = app.attachment_event(Event::FormSave);
    assert!(attachments(&app, Slot(4)).is_empty());
    // An address without a name takes its host.
    let _ = app.attachment_event(Event::FormUrl(
        "https://imar.example.org/ada/101/parsel/8".to_owned(),
    ));
    let _ = app.attachment_event(Event::FormSave);
    let list = attachments(&app, Slot(4));
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "imar.example.org");
    assert_eq!(
        list[0].url.as_deref(),
        Some("https://imar.example.org/ada/101/parsel/8")
    );
    assert_eq!(app.dialog, None);
    // Düzenle: its name and a note of two lines.
    let _ = app.attachment_event(Event::Edit(Slot(4), 0));
    assert_eq!(app.attachment_title(), crate::attachments::EDIT_TITLE);
    let _ = app.attachment_event(Event::FormName("İmar durumu".to_owned()));
    let _ = app.attachment_event(Event::FormNote(iced::widget::text_editor::Action::Edit(
        iced::widget::text_editor::Edit::Paste(std::sync::Arc::new(
            "Satır bir\nsatır iki".to_owned(),
        )),
    )));
    let _ = app.attachment_event(Event::FormSave);
    let list = attachments(&app, Slot(4));
    assert_eq!(list[0].name, "İmar durumu");
    assert_eq!(list[0].note.as_deref(), Some("Satır bir\nsatır iki"));
    let _ = app.attachment_event(Event::Remove(Slot(4), 0));
    assert!(attachments(&app, Slot(4)).is_empty());
    // Three steps, each “Ekler”, back to none.
    assert_eq!(undo(&mut app).as_deref(), Some("Ekler"));
    assert_eq!(attachments(&app, Slot(4))[0].name, "İmar durumu");
    assert_eq!(undo(&mut app).as_deref(), Some("Ekler"));
    assert_eq!(attachments(&app, Slot(4))[0].name, "imar.example.org");
    assert_eq!(undo(&mut app).as_deref(), Some("Ekler"));
    assert!(attachments(&app, Slot(4)).is_empty());
}

#[test]
fn an_attachment_wants_one_object_on_an_open_layer() {
    let mut app = scene();
    assert!(!app.available("attachment.add"));
    app.selection.set([Slot(1), Slot(2)]);
    assert!(!app.available("attachment.addLink"));
    let _ = app.attachment_command("attachment.addLink");
    assert_eq!(
        last_said(&app),
        "Ek tek bir nesneye eklenir: bir nesne seçin."
    );
    assert_eq!(app.dialog, None);
    // A locked layer's object takes none.
    let doc = app.document.as_mut().expect("open");
    doc.model.toggle_layer_locked("parsel");
    app.selection.set([Slot(4)]);
    let _ = app.attachment_command("attachment.add");
    assert_eq!(
        last_said(&app),
        "“Parsel” katmanı kilitli; nesnesine ek eklenemez. Kilidi Katmanlar panelinden açın."
    );
}

#[test]
fn files_are_linked_beside_the_drawing_and_a_photo_is_embedded() {
    let dir = scratch("ekler");
    let drawing = dir.join("cizim.kcad");
    let photos = dir.join("foto");
    std::fs::create_dir_all(&photos).expect("a folder");
    let photo = photos.join("cephe.jpg");
    std::fs::copy(fixture("exif/v1/konum.jpg"), &photo).expect("the photo");
    let mut app = scene();
    app.document.as_mut().expect("open").path = Some(drawing);
    app.selection.set([Slot(4)]);
    app.picker = Picker::File(photo.clone());
    let task = app.attachment_command("attachment.add");
    drive(&mut app, task);
    let list = attachments(&app, Slot(4));
    assert_eq!(list.len(), 1);
    // Under the drawing's folder: relative, so the folder moves with it.
    assert_eq!(list[0].file.as_deref(), Some("foto/cephe.jpg"));
    assert_eq!(list[0].name, "cephe.jpg");
    assert_eq!(list[0].kind(), AttachmentKind::Photo);
    assert_eq!(
        last_said(&app),
        "“cephe.jpg” bağlandı: dosya çizime kopyalanmadı; çizimi taşırken onu da taşıyın."
    );
    // Göm: the photo in the project's library under Ekler, the attachment embedded, one step.
    let _ = app.attachment_event(Event::Embed(Slot(4), 0));
    let list = attachments(&app, Slot(4));
    let asset = list[0].asset.clone().expect("embedded");
    assert!(list[0].file.is_none());
    let doc = app.document.as_ref().expect("open");
    let item = doc
        .model
        .styles()
        .items
        .iter()
        .find(|it| it.get("id").and_then(|v| v.as_str()) == Some(asset.as_str()))
        .expect("in the library");
    assert_eq!(item["path"], serde_json::json!(["Ekler"]));
    assert_eq!(item["format"], "jpeg");
    assert_eq!(undo(&mut app).as_deref(), Some("Ekler"));
    assert_eq!(
        attachments(&app, Slot(4))[0].file.as_deref(),
        Some("foto/cephe.jpg")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_card_and_the_actions_are_filled_for_the_object() {
    let app = scene();
    let doc = app.document.as_ref().expect("open");
    let card = app.slot_card(Slot(1)).expect("a card");
    assert_eq!(card.title, "Parsel 101/5");
    assert_eq!(
        card.rows,
        vec![
            ("Mahalle".to_owned(), "Kızılay".to_owned()),
            ("Nitelik".to_owned(), "Kargir ev ve bahçesi".to_owned()),
            ("Malik".to_owned(), "Özel".to_owned()),
        ]
    );
    assert_eq!(
        card.text.as_deref(),
        Some("Hesaplanan alan: 320 m²\nÇevre: 72 m")
    );
    // The layer without a card: the kind, the label and the record's name (docs/adr/9160), every attribute by name.
    let road = app.slot_card(Slot(8)).expect("a card");
    assert_eq!(road.title, "Çoklu çizgi · Gül Sokak");
    assert_eq!(road.rows, vec![("Ad".to_owned(), "Gül Sokak".to_owned())]);
    // The place is WGS 84's: the address encodes nothing it does not have to.
    let actions = app.slot_actions(Slot(1));
    assert_eq!(actions.len(), 2);
    let e = doc.model.get(Slot(1)).expect("the parcel");
    let (lat, lon) = app.place_of(e).expect("a place");
    assert!(
        (39.9..40.0).contains(&lat) && (32.8..32.9).contains(&lon),
        "{lat} {lon}"
    );
    let lat = kentos_geometry_core::display::fixed(lat, 8);
    let lon = kentos_geometry_core::display::fixed(lon, 8);
    assert_eq!(
        actions[0].target.as_deref(),
        Some(
            format!("https://www.openstreetmap.org/?mlat={lat}&mlon={lon}#map=19/{lat}/{lon}")
                .as_str()
        )
    );
    assert_eq!(
        actions[0].kind,
        kentos_expression::template::TargetKind::Address
    );
    assert_eq!(
        actions[1].target.as_deref(),
        Some("belgeler/tapu-101-5.pdf")
    );
    assert_eq!(
        actions[1].kind,
        kentos_expression::template::TargetKind::File
    );
    // Documents and pictures open; a program does not.
    assert!(crate::object_info::opens(std::path::Path::new(
        "belgeler/tapu-101-5.pdf"
    )));
    assert!(crate::object_info::opens(std::path::Path::new("FOTO.JPG")));
    assert!(!crate::object_info::opens(std::path::Path::new("kur.sh")));
    assert!(!crate::object_info::opens(std::path::Path::new(
        "setup.exe"
    )));
}

#[test]
fn a_target_that_is_no_address_and_no_file_is_not_opened() {
    let mut app = scene();
    let action = crate::object_info::ObjectAction {
        name: "Betik".to_owned(),
        target: Some("javascript:alert(1)".to_owned()),
        error: None,
        kind: kentos_expression::template::target_kind("javascript:alert(1)"),
    };
    app.run_action(&action);
    assert_eq!(
        last_said(&app),
        "“Betik” eyleminin hedefi açılmadı: “javascript:alert(1)” http, https ya da mailto adresi ya da dosya yolu değil."
    );
    app.open_document("Kurulum", "kur.exe");
    assert!(
        last_said(&app).starts_with("“Kurulum” açılmadı: "),
        "{}",
        last_said(&app)
    );
}

#[test]
fn the_layer_card_window_writes_through_its_command() {
    let mut app = scene();
    app.selection.set([Slot(10)]);
    let _ = app.open_layer_info(Some("foto".to_owned()));
    assert_eq!(app.dialog, Some(Dialog::Gis(gis::GisDialogKind::LayerInfo)));
    assert_eq!(
        app.dialog_title().as_deref(),
        Some(crate::layer_info::TITLE)
    );
    let fill = |app: &mut App, label: &'static str, words: &'static str| {
        let message = app
            .dialog_control(crate::traces::Control::Fill(label, words))
            .expect("the field")
            .expect("a message");
        let _ = app.update(message);
    };
    // A broken template: Kaydet does nothing.
    fill(&mut app, "Başlık", "{Ad");
    assert!(
        app.dialog_control(crate::traces::Control::Press("Kaydet"))
            .expect("the button")
            .is_none()
    );
    fill(&mut app, "Başlık", "Fotoğraf {Ad}");
    fill(&mut app, "Alanlar", "Tarih, Kamera");
    let save = app
        .dialog_control(crate::traces::Control::Press("Kaydet"))
        .expect("the button")
        .expect("on");
    let _ = app.update(save);
    assert_eq!(app.dialog, None);
    let card = app.slot_card(Slot(10)).expect("a card");
    assert_eq!(card.title, "Fotoğraf IMG_0412");
    assert_eq!(
        card.rows,
        vec![
            ("Tarih".to_owned(), "2024-05-17T10:32:05+03:00".to_owned()),
            ("Kamera".to_owned(), "Canon EOS R5".to_owned()),
        ]
    );
    assert_eq!(
        last_said(&app),
        "“Fotoğraflar” katmanının bilgi kartı ve eylemleri yazıldı."
    );
    assert_eq!(undo(&mut app).as_deref(), Some("Bilgi kartı"));
    assert_eq!(app.slot_card(Slot(10)).expect("a card").title, "IMG_0412");
}

#[test]
fn the_drawing_menu_offers_the_layers_actions() {
    let mut app = scene();
    let hover = |app: &mut App, p: [f64; 2]| crate::tools_scenes::hover(app, p);
    hover(&mut app, [-6.0, 2.0]);
    assert_eq!(app.selection.hover(), Some(Slot(1)));
    assert!(app.menu_actions().is_some());
    // The building's layer has none.
    hover(&mut app, [-14.0, 8.0]);
    assert_eq!(app.selection.hover(), Some(Slot(5)));
    assert!(app.menu_actions().is_none());
}

#[test]
fn geotagged_photos_become_points_with_their_photos() {
    let mut app = scene();
    let files = ["konum.jpg", "gps-saati.jpg", "gpssiz.jpg", "yarim-gps.jpg"]
        .into_iter()
        .map(|name| {
            let path = fixture(&format!("exif/v1/{name}"));
            crate::exchange::photo_import::PhotoFile {
                name: name.to_owned(),
                bytes: std::fs::read(&path).expect("the fixture").into(),
                path,
            }
        })
        .collect();
    app.photo_import_now(files);
    let plan = app
        .photo_import_state()
        .and_then(|s| s.plan())
        .expect("placed")
        .clone();
    assert_eq!(plan.placed.len(), 2);
    assert_eq!(plan.skipped.len(), 2);
    assert_eq!(
        plan.skipped[0].message,
        "gpssiz.jpg: Fotoğrafta GPS konumu yok. Eklenmedi."
    );
    // Linked by default: outside the drawing's folder, the whole path.
    assert!(
        plan.placed[0]
            .attachment
            .file
            .as_deref()
            .is_some_and(|f| f.ends_with("exif/v1/konum.jpg"))
    );
    // Gömülü: the photos' images instead, into the library when they are written.
    let _ = app.update(Message::Exchange(Box::new(
        crate::exchange::Event::PhotoImport(crate::exchange::photo_import::Event::Embed),
    )));
    let plan = app
        .photo_import_state()
        .and_then(|s| s.plan())
        .expect("placed")
        .clone();
    let asset = plan.placed[0].attachment.asset.clone().expect("embedded");
    let before = app
        .document
        .as_ref()
        .map_or(0, |d| d.model.entities().count());
    let _ = app.update(Message::Exchange(Box::new(
        crate::exchange::Event::PhotoImport(crate::exchange::photo_import::Event::Run),
    )));
    let doc = app.document.as_ref().expect("open");
    assert_eq!(doc.model.entities().count(), before + 2);
    let made: Vec<&Entity> = doc.model.entities().skip(before).collect();
    let Entity::Point(p) = made[0] else {
        panic!("a point");
    };
    assert_eq!(p.base.label.as_deref(), Some("konum"));
    assert_eq!(p.base.attrs.get("Yön").map(String::as_str), Some("135.25"));
    assert_eq!(p.base.attachments[0].asset.as_deref(), Some(asset.as_str()));
    assert!(
        doc.model
            .styles()
            .items
            .iter()
            .any(|it| it.get("id").and_then(|v| v.as_str()) == Some(asset.as_str()))
    );
    assert!(app.exchange.is_none());
    assert_eq!(undo(&mut app).as_deref(), Some("Konumlu fotoğraflar"));
}

/// One card opened: its title, rows and text, its actions and its attachments
/// (docs/adr/0225 §7: ≤ 16 ms; release, by hand).
#[test]
#[ignore = "timing; run with --ignored --nocapture in release"]
fn a_card_opens_in_a_frame() {
    let app = scene();
    let mut best = f64::INFINITY;
    for _ in 0..200 {
        let start = std::time::Instant::now();
        let card = app.slot_card(Slot(1)).expect("a card");
        let actions = app.slot_actions(Slot(1));
        let views = app.attachment_views(Slot(1));
        std::hint::black_box((card, actions, views));
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
    }
    println!("Bilgi kartı: bir kartın açılması {best:.3} ms");
    assert!(best <= 16.0, "{best} ms");
}

/// A linked document renamed: its row says it is missing and where it was looked for; Yeni yol seç… links it again
/// where it is now, its name kept, one step “Ekler”; a found one says it is linked, not copied.
#[test]
fn a_moved_linked_file_is_said_missing_and_linked_again_where_it_is() {
    let dir = scratch("ek-yol");
    let drawing = dir.join("cizim.kcad");
    let doc_path = dir.join("rapor.txt");
    std::fs::write(&doc_path, "rapor").expect("a document");
    let mut app = scene();
    app.document.as_mut().expect("open").path = Some(drawing);
    app.selection.set([Slot(4)]);
    app.picker = Picker::File(doc_path.clone());
    let task = app.attachment_command("attachment.add");
    drive(&mut app, task);
    let notes = |app: &App| -> Vec<String> {
        crate::properties::rows::attachments::sections(app, Slot(4))
            .into_iter()
            .flat_map(|s| s.rows)
            .filter(|r| r.note)
            .map(|r| r.value.clone())
            .collect()
    };
    assert!(
        notes(&app).iter().any(|n| n == "Bağlı: çizimle taşıyın."),
        "{:?}",
        notes(&app)
    );
    let moved = dir.join("rapor-yeni.txt");
    std::fs::rename(&doc_path, &moved).expect("renamed");
    let views = app.attachment_views(Slot(4));
    assert_eq!(
        views[0].linked.as_ref().map(|(_, missing)| *missing),
        Some(true)
    );
    assert!(
        notes(&app).iter().any(|n| n == "Bulunamadı: Yeni yol seç…"),
        "{:?}",
        notes(&app)
    );
    app.picker = Picker::File(moved.clone());
    let task = app.attachment_event(Event::Relink(Slot(4), 0));
    drive(&mut app, task);
    let list = attachments(&app, Slot(4));
    assert_eq!(list[0].file.as_deref(), Some("rapor-yeni.txt"));
    assert_eq!(list[0].name, "rapor.txt", "its name kept");
    assert_eq!(
        app.attachment_views(Slot(4))[0]
            .linked
            .as_ref()
            .map(|(_, m)| *m),
        Some(false)
    );
    assert_eq!(undo(&mut app).as_deref(), Some("Ekler"));
    assert_eq!(
        attachments(&app, Slot(4))[0].file.as_deref(),
        Some("rapor.txt")
    );
}

/// Fotoğrafı düzenle (docs/adr/0887 §5): Düzenle in the viewer opens the photo upright; a turn, a crop drawn over it
/// and a brighter look are shown at once and kept by Kaydet through `cad.photos.edit`: the attachment names the edited
/// copy in the library, its name kept; one undo step takes it back; the photo it was stays in the library.
#[test]
fn a_photo_is_turned_cropped_brightened_and_kept_from_the_viewer() {
    use crate::photo_editor::Event as Ed;
    let mut app = scene();
    let before = attachments(&app, Slot(1));
    let at = before
        .iter()
        .position(|a| a.kind() == AttachmentKind::Photo)
        .expect("a photo");
    let old = before[at].asset.clone().expect("embedded");
    let _ = app.attachment_event(Event::Open(Slot(1), at));
    let task = app.attachment_event(Event::EditPhoto(Slot(1), at));
    drive(&mut app, task);
    assert!(
        app.photo_viewer.is_none(),
        "the viewer gives way to the editor"
    );
    let (loaded, (w, h), _) = app.photo_editor_now().expect("the editor");
    assert!(loaded && w > 0 && h > 0, "the photo is read");
    let edit = |app: &mut App, e: Ed| {
        let task = app.attachment_event(Event::PhotoEditor(e));
        drive(app, task);
    };
    edit(&mut app, Ed::Turn(1));
    assert_eq!(
        app.photo_editor_now().unwrap().1,
        (h, w),
        "turned: its sides swap"
    );
    // Kırp: the left half of the turned photo, its full height.
    edit(&mut app, Ed::Crop(true));
    edit(&mut app, Ed::CropBox([0.0, 0.0, 0.5, 1.0]));
    edit(&mut app, Ed::CropApply);
    let half = (h as f32 * 0.5).round() as u32;
    assert_eq!(app.photo_editor_now().unwrap().1, (half, w));
    edit(&mut app, Ed::Brightness(20));
    assert_eq!(
        app.photo_editor_now().unwrap().2,
        3,
        "turn, crop and the brightness"
    );
    edit(&mut app, Ed::Save);
    assert!(app.photo_editor.is_none(), "saved: the window closes");
    let after = attachments(&app, Slot(1));
    let new = after[at].asset.clone().expect("embedded");
    assert_ne!(new, old, "the attachment names the edited copy");
    assert_eq!(after[at].name, before[at].name);
    let doc = app.document.as_ref().expect("open");
    let item = |id: &str| {
        doc.model
            .styles()
            .items
            .iter()
            .find(|it| it.get("id").and_then(|v| v.as_str()) == Some(id))
            .cloned()
    };
    let kept = item(&new).expect("in the library");
    assert_eq!(
        (kept["width"].as_u64(), kept["height"].as_u64()),
        (Some(u64::from(half)), Some(u64::from(w)))
    );
    assert_eq!(kept["path"], serde_json::json!(["Ekler"]));
    assert!(item(&old).is_some(), "the photo it was stays");
    assert_eq!(undo(&mut app).as_deref(), Some("Fotoğrafı düzenle"));
    assert_eq!(
        attachments(&app, Slot(1))[at].asset.as_deref(),
        Some(old.as_str())
    );
}

/// Fotoğrafı düzenle's Kırp held to 4:3 lays out the largest 4:3 box and crops the photo to 4:3; Esc while the box is
/// out lets the box go; with an edit unsaved, Vazgeç asks (Kaydedilmemiş değişiklikler): Vazgeç stays, Kaydetmeden
/// kapat closes and keeps the photo as it was.
#[test]
fn a_photo_is_cropped_to_a_ratio_and_closing_with_edits_asks() {
    use crate::photo_editor::{Answer, Event as Ed, Ratio};
    let mut app = scene();
    let before = attachments(&app, Slot(1));
    let at = before
        .iter()
        .position(|a| a.kind() == AttachmentKind::Photo)
        .expect("a photo");
    let old = before[at].asset.clone();
    let task = app.attachment_event(Event::EditPhoto(Slot(1), at));
    drive(&mut app, task);
    let edit = |app: &mut App, e: Ed| {
        let task = app.attachment_event(Event::PhotoEditor(e));
        drive(app, task);
    };
    let (_, (w, h), _) = app.photo_editor_now().expect("the editor");
    edit(&mut app, Ed::Ratio(Ratio::FourThree));
    edit(&mut app, Ed::Crop(true));
    edit(&mut app, Ed::Cancel);
    assert!(
        app.photo_editor.is_some(),
        "Esc lets the box go, the window stays"
    );
    assert_eq!(app.photo_editor_now().unwrap().2, 0, "nothing cropped");
    edit(&mut app, Ed::Crop(true));
    edit(&mut app, Ed::CropApply);
    let (_, (cw, ch), n) = app.photo_editor_now().unwrap();
    assert_eq!(n, 1, "one crop");
    let (long, short) = (f64::from(cw.max(ch)), f64::from(cw.min(ch)));
    assert!(
        (long / short - 4.0 / 3.0).abs() < 0.01,
        "{cw} × {ch} is 4:3"
    );
    assert!(cw <= w && ch <= h);
    let (sx, sy) = (f64::from(cw) / f64::from(w), f64::from(ch) / f64::from(h));
    assert!(
        (sx - 0.9).abs() < 0.01 || (sy - 0.9).abs() < 0.01,
        "the largest box less its margin: {cw} × {ch} of {w} × {h}"
    );
    edit(&mut app, Ed::Cancel);
    assert!(
        app.photo_editor.as_ref().is_some_and(|e| e.asking),
        "unsaved: Vazgeç asks"
    );
    edit(&mut app, Ed::Answer(Answer::Stay));
    assert!(
        app.photo_editor.as_ref().is_some_and(|e| !e.asking),
        "Vazgeç stays"
    );
    edit(&mut app, Ed::Cancel);
    edit(&mut app, Ed::Answer(Answer::Discard));
    assert!(app.photo_editor.is_none(), "Kaydetmeden kapat closes");
    assert_eq!(
        attachments(&app, Slot(1))[at].asset,
        old,
        "the photo is as it was"
    );
}

/// The views of the zooming pictures on the screen, with their bounds.
struct Zooms(
    std::sync::Arc<std::sync::Mutex<Vec<(kentos_ui::widget::picture::View, iced::Rectangle)>>>,
);

impl iced::advanced::widget::Operation for Zooms {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn iced::advanced::widget::Operation<()>),
    ) {
        operate(self);
    }

    fn custom(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        bounds: iced::Rectangle,
        state: &mut dyn std::any::Any,
    ) {
        if let Some(view) = state.downcast_ref::<kentos_ui::widget::picture::View>() {
            self.0.lock().unwrap().push((*view, bounds));
        }
    }
}

/// Fotoğrafı düzenle zooms: the wheel over the photo zooms it about the pointer (the kit's zooming picture); past the
/// shown copy's own pixels a larger copy is made off the thread and shown, and an edit makes it again for the new
/// look. A photo larger than the shown copy stands in for a phone's (2048 × 1536 against 1280).
#[test]
fn the_photo_zooms_with_the_wheel_and_a_sharper_copy_is_made() {
    use crate::photo_editor::Event as Ed;
    use kentos_ui::snapshot::{Input, Snapshot};
    let mut app = scene();
    app.window_size = iced::Size::new(1440.0, 900.0);
    let at = attachments(&app, Slot(1))
        .iter()
        .position(|a| a.kind() == AttachmentKind::Photo)
        .expect("a photo");
    let task = app.attachment_event(Event::EditPhoto(Slot(1), at));
    drive(&mut app, task);
    let (w, h) = (2048u32, 1536u32);
    let rgba = (0..w * h)
        .flat_map(|i| [(i % w % 256) as u8, (i / w % 256) as u8, 128, 255])
        .collect();
    let big = kentos_image_edit::Raster {
        width: w,
        height: h,
        rgba,
    };
    let task = app.attachment_event(Event::PhotoEditor(Ed::Loaded(Slot(1), at, Ok((w, h, big)))));
    drive(&mut app, task);
    let mut snapshot = Snapshot::new(iced::Size::new(1440.0, 900.0)).expect("a renderer");
    let mut update = |app: &mut App, m: Message| {
        let task = app.update(m);
        drive(app, task);
    };
    snapshot.settle(&mut app, App::view, &mut update);
    let zooms = |snapshot: &mut Snapshot, app: &App| {
        let found = Zooms(Default::default());
        let kept = found.0.clone();
        snapshot.operate(app.view(), Box::new(found));
        let out = kept.lock().unwrap().clone();
        out
    };
    let (view, bounds) = zooms(&mut snapshot, &app)[0];
    assert_eq!(view.zoom, 1.0, "fitted at first");
    assert!(
        bounds.width > 700.0,
        "the stage takes the width the panel leaves: {bounds:?}"
    );
    let ed = app.photo_editor.as_ref().expect("the editor");
    assert!(ed.detail.is_none(), "fitted, the shown copy is enough");
    let centre = iced::Point::new(bounds.center_x(), bounds.center_y());
    snapshot.input(&mut app, App::view, &mut update, Input::Scroll(centre, 8.0));
    let (view, _) = zooms(&mut snapshot, &app)[0];
    assert!(view.zoom > 3.0, "the wheel zooms: {view:?}");
    let ed = app.photo_editor.as_ref().expect("the editor");
    let detail = ed
        .detail_now()
        .expect("zoomed past the copy: the larger copy is made");
    assert_eq!((detail.width, detail.height), (w, h));
    update(&mut app, crate::photo_editor::msg(Ed::Turn(1)));
    assert!(
        app.photo_editor.as_ref().unwrap().detail_now().is_none(),
        "the edit: not the look now"
    );
    snapshot.settle(&mut app, App::view, &mut update);
    let detail = app
        .photo_editor
        .as_ref()
        .unwrap()
        .detail_now()
        .expect("made again for the turned photo");
    assert_eq!((detail.width, detail.height), (h, w));
}

/// Fotoğrafı düzenle zoomed, for the owner (`.run/gui-evidence/foto-duzenle/`): the façade made eight times larger
/// with its edges kept (a phone's photo stands in), zoomed with the wheel on its door; then Kırp's box over the zoomed
/// photo. Dark and light.
///
/// ```text
/// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib attachments_tests::photo_editor_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn photo_editor_screens() {
    use crate::photo_editor::Event as Ed;
    use kentos_ui::snapshot::{Input, Snapshot};
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../.run/gui-evidence/foto-duzenle");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (theme, name) in [("dark", "koyu"), ("light", "acik")] {
        let mut app = scene();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        app.window_size = iced::Size::new(1440.0, 900.0);
        let list = attachments(&app, Slot(1));
        let at = list
            .iter()
            .position(|a| a.kind() == AttachmentKind::Photo)
            .expect("a photo");
        let source = crate::attachments::photo_key(&list[at])
            .and_then(|k| app.photo_source(&k))
            .expect("its bytes");
        let small = crate::photo_view::bytes_of(&source)
            .and_then(|b| crate::photo_view::upright(&b))
            .expect("the photo reads");
        let k = 8u32;
        let (w, h) = (small.width * k, small.height * k);
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let i = (((y / k) * small.width + x / k) * 4) as usize;
                rgba.extend_from_slice(&small.rgba[i..i + 4]);
            }
        }
        let big = kentos_image_edit::Raster {
            width: w,
            height: h,
            rgba,
        };
        let task = app.attachment_event(Event::EditPhoto(Slot(1), at));
        drive(&mut app, task);
        let task =
            app.attachment_event(Event::PhotoEditor(Ed::Loaded(Slot(1), at, Ok((w, h, big)))));
        drive(&mut app, task);
        let task = app.attachment_event(Event::PhotoEditor(Ed::Brightness(10)));
        drive(&mut app, task);
        let mut snapshot = Snapshot::new(iced::Size::new(1440.0, 900.0)).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let task = app.update(m);
            drive(app, task);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let shot = |snapshot: &mut Snapshot, app: &mut App, file: &str| {
            let path = out.join(format!("{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&path)
                .expect("writes the picture");
            println!("{}", path.display());
        };
        shot(&mut snapshot, &mut app, "sigdirilmis");
        let found = Zooms(Default::default());
        let kept = found.0.clone();
        snapshot.operate(app.view(), Box::new(found));
        let (_, bounds) = kept.lock().unwrap()[0];
        // The door: left of the middle, low.
        let door = iced::Point::new(
            bounds.x + bounds.width * 0.45,
            bounds.y + bounds.height * 0.55,
        );
        snapshot.input(&mut app, App::view, &mut update, Input::Scroll(door, 7.0));
        shot(&mut snapshot, &mut app, "yakin");
        let task = app.attachment_event(Event::PhotoEditor(Ed::Crop(true)));
        drive(&mut app, task);
        snapshot.settle(&mut app, App::view, &mut update);
        shot(&mut snapshot, &mut app, "yakin-kirp");
    }
}
