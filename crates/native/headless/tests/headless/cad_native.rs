//! Pictures, masks, clipped inserts, masked texts and web addresses as DXF's and DWG's own objects (docs/adr/9503):
//! what a program that does not know KentOS finds in the files, by numbers worked out by hand; and the picture files
//! written beside the drawing.
use super::*;

use kentos_commands::look::Wipeout;
use kentos_commands::{ClipFrame, DwgVersion, DxfReadOptions, Entity, ImageFields, Vec2};
use kentos_headless::cad_save::{CadFile, make_in};

/// A baseline JPEG's header of 640 × 480 pixels: all that says its size.
const PHOTO: [u8; 21] = [
    0xFF, 0xD8, 0xFF, 0xC0, 0, 17, 8, 0x01, 0xE0, 0x02, 0x80, 3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1,
];
/// The sample's embedded picture: 4 × 3 pixels, named by the first of its content's SHA-256.
const LOGO: &str = "logo-00c1f77f.png";

/// The DWG versions before 2004.
const OLD: [&str; 2] = ["AC1014", "AC1015"];

fn sample(name: &str) -> Session {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures/kcad/v2")
        .join(name);
    Session::open(&crate::drawing_file::drawing_file(&path)).expect("the sample")
}

fn options() -> DxfReadOptions {
    DxfReadOptions {
        unit: Some(kentos_commands::DrawingUnit::M),
        ..Default::default()
    }
}

/// A drawing's file as another program saved it: KentOS's own data is not in it. As DXF and as every DWG version.
fn foreign(s: &Session, folder: &std::path::Path) -> Vec<(String, Vec<Entity>)> {
    let kcad = kentos_kcad::encode(&s.document().to_snapshot_v2()).expect("kcad");
    let made = make_in(
        s.document(),
        kcad,
        CadFile::Dxf,
        Some(folder),
        &mut kentos_formats::watch::Quiet,
    )
    .expect("made");
    let text = String::from_utf8(made.bytes.to_vec())
        .expect("UTF-8")
        .replace("\r\nKENTOS\r\n", "\r\nBASKA\r\n");
    let read = |bytes: &[u8]| {
        kentos_formats::dxf::read(bytes, &options())
            .expect("reads")
            .entities
    };
    let mut out = vec![("DXF".to_owned(), read(text.as_bytes()))];
    for version in DwgVersion::ALL {
        let dwg = kentos_dwg::encode(text.as_bytes(), version).expect("a DWG");
        let r = kentos_dwg::read(&dwg, &options()).expect("reads");
        out.push((version.signature().to_owned(), r.entities));
    }
    out
}

fn close(what: &str, got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} ≠ {want:?}");
    for (a, b) in got.iter().zip(want) {
        assert!((a - b).abs() < 1e-8, "{what}: {got:?} ≠ {want:?}");
    }
}

fn flat(c: &[Vec2]) -> Vec<f64> {
    c.iter().flat_map(|p| [p.x, p.y]).collect()
}

/// The sample's embedded logo, 8 × 6 m at (499 990, 4 399 990), and its linked photo, 12 × 9 m, turned by 30°,
/// mirrored, clipped and see-through.
#[test]
fn pictures_stand_where_they_were_and_their_files_are_beside_the_drawing() {
    let root = scratch("cad-native-pictures");
    for name in ["plan.dxf", "plan.dwg"] {
        let dir = root.join(&name[5..]);
        std::fs::create_dir_all(dir.join("foto")).expect("the folder");
        std::fs::write(dir.join("foto/saha.jpg"), PHOTO).expect("the photo");
        let mut s = sample("images.kcad");
        let said = s.save(Some(&dir.join(name))).expect("saves");
        // Said, and nothing lost: the file written beside the drawing.
        let about: Vec<_> = said["report"]["notes"]
            .as_array()
            .expect("notes")
            .iter()
            .filter(|n| n.to_string().to_lowercase().contains("resim"))
            .collect();
        assert_eq!(about.len(), 1, "{said}");
        assert_eq!(about[0]["severity"], "info", "{said}");
        assert!(about[0]["reason"].to_string().contains(LOGO), "{said}");
        let logo = std::fs::read(dir.join(LOGO)).expect("the embedded picture's file");
        assert_eq!(
            kentos_native_application::images_edit::picture_size(&logo),
            Some(("png", 4, 3))
        );
        assert_eq!(
            kentos_commands::encoding::sha256_hex(&logo)[..16],
            *"00c1f77f23c38466"
        );
        // It opens as the document it was: the picture is still embedded.
        let back = Session::open(&dir.join(name)).expect("opens");
        assert_eq!(
            back.document().to_snapshot_v2(),
            s.document().to_snapshot_v2()
        );
        // Saved again its file is there already, and stays.
        s.save(None).expect("saves over itself");
        assert_eq!(std::fs::read(dir.join(LOGO)).expect("the file"), logo);

        for (kind, entities) in foreign(&s, &dir) {
            let images: Vec<&ImageFields> = entities
                .iter()
                .filter_map(|e| match e {
                    Entity::Image(i) => Some(&i.image),
                    _ => None,
                })
                .collect();
            let [logo, photo] = images.as_slice() else {
                panic!("{kind}: {entities:?}")
            };
            assert_eq!(logo.file.as_deref(), Some(LOGO), "{kind}");
            close(
                &kind,
                &[logo.p.x, logo.p.y, logo.width, logo.height, logo.rotation],
                &[499_990.0, 4_399_990.0, 8.0, 6.0, 0.0],
            );
            assert_eq!(
                (logo.mirror, &logo.clip, logo.opacity),
                (false, &None, None)
            );
            assert_eq!(photo.file.as_deref(), Some("foto/saha.jpg"), "{kind}");
            close(
                &kind,
                &[
                    photo.p.x,
                    photo.p.y,
                    photo.width,
                    photo.height,
                    photo.rotation,
                ],
                &[
                    500_010.0,
                    4_399_990.0,
                    12.0,
                    9.0,
                    std::f64::consts::FRAC_PI_6,
                ],
            );
            assert_eq!((photo.mirror, photo.opacity), (true, Some(0.6)), "{kind}");
            close(
                &kind,
                &flat(photo.clip.as_ref().expect("clipped")),
                &[0.1, 0.1, 0.9, 0.1, 0.9, 0.8, 0.1, 0.8],
            );
        }
    }
    std::fs::remove_dir_all(root).expect("removed");
}

/// Another file under the embedded picture's name is not replaced: the save writes the drawing, which keeps the picture
/// in itself, and says so; an export is refused.
#[test]
fn a_different_file_under_a_picture_s_name_is_left_and_said() {
    let dir = scratch("cad-native-conflict");
    std::fs::write(dir.join(LOGO), b"another").expect("written");
    let mut s = sample("images.kcad");
    let saved = s.save(Some(&dir.join("plan.dwg"))).expect("saved");
    assert!(saved["report"].to_string().contains(LOGO), "{saved}");
    assert_eq!(
        std::fs::read(dir.join(LOGO)).expect("read"),
        b"another",
        "the other file stays"
    );
    let refused = s
        .call(json!({"command": "file.export.dxf", "input": {"path": dir.join("plan.dxf")}}))
        .expect("answers");
    assert_eq!(
        refused["error"]["code"], "picture_file_conflict",
        "{refused}"
    );
    assert_eq!(std::fs::read(dir.join(LOGO)).expect("kept"), b"another");
    assert_eq!(
        std::fs::read_dir(&dir).expect("the folder").count(),
        2,
        "the other file and the saved drawing"
    );
    std::fs::remove_dir_all(dir).expect("removed");
}

/// A linked file that is not there has no known size: its frame is written and the report says so; the export names
/// the files it puts beside the drawing.
#[test]
fn a_missing_linked_picture_is_its_frame_and_is_said() {
    let dir = scratch("cad-native-missing");
    let mut s = sample("images.kcad");
    for format in ["dxf", "dwg"] {
        let path = dir.join(format!("plan.{format}"));
        let mut input = json!({"path": path});
        if format == "dwg" {
            input["version"] = json!("AC1032");
        }
        let done = s
            .call(json!({"command": format!("file.export.{format}"), "input": input}))
            .expect("answers");
        assert_eq!(done["status"], "completed", "{done}");
        let report = &done["output"]["report"];
        assert_eq!(report["pictureFiles"][0]["file"], LOGO, "{report}");
        assert!(report["shapeResources"].is_null());
        assert!(
            report["notes"].to_string().contains("çerçevesi yazıldı"),
            "{report}"
        );
        let bytes = std::fs::read(&path).expect("the file");
        let r = if format == "dxf" {
            kentos_formats::dxf::read(&bytes, &options()).expect("reads")
        } else {
            kentos_dwg::read(&bytes, &options()).expect("reads")
        };
        let kinds: Vec<&str> = r.entities.iter().map(Entity::kind).collect();
        assert_eq!(kinds, ["image", "polyline"], "{format}");
    }
    std::fs::remove_dir_all(dir).expect("removed");
}

/// The sample's clipped inserts: one shows the inside of a rectangle, one the outside of a triangle, which the format
/// says with two.
#[test]
fn clipped_inserts_are_clipped_in_every_program() {
    let s = sample("clipping.kcad");
    for (kind, entities) in foreign(&s, &std::env::temp_dir()) {
        let clips: Vec<_> = entities
            .iter()
            .filter_map(|e| match e {
                Entity::Insert(i) => i.clipping.as_ref().map(|c| (i.p, c)),
                _ => None,
            })
            .collect();
        assert_eq!(clips.len(), 3, "{kind}: {entities:?}");
        close(
            &kind,
            &flat(&clips[0].1.boundary),
            &[0.5, -0.5, 4.0, -0.5, 4.0, 3.0, 0.5, 3.0],
        );
        // The triangle's middle is in neither half of the second insert.
        for (p, clip) in &clips[1..] {
            assert_eq!((p.x, p.y, clip.inverted), (120.0, 200.0, false), "{kind}");
            let ring = &clip.boundary;
            let (x, y) = (2.0, 1.5);
            let inside = (0..ring.len())
                .filter(|k| {
                    let (a, b) = (ring[*k], ring[(k + 1) % ring.len()]);
                    (a.y > y) != (b.y > y) && x < a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x)
                })
                .count()
                % 2;
            assert_eq!(inside, 0, "{kind}: {ring:?}");
        }
        // One switch for every frame in the file: the most any of them asks for. DWGs before 2004 have no switch, and
        // are read with the format's default: shown, not plotted.
        let frame = if OLD.contains(&kind.as_str()) {
            ClipFrame::Show
        } else {
            ClipFrame::Plot
        };
        assert!(
            clips.iter().all(|(_, c)| c.frame == frame),
            "{kind}: {clips:?}"
        );
    }
}

/// The sample's masks: a square with its frame and a triangle without; the file has one switch for both.
#[test]
fn masks_cover_in_every_program() {
    let s = sample("wipeouts.kcad");
    for (kind, entities) in foreign(&s, &std::env::temp_dir()) {
        let masks: Vec<_> = entities
            .iter()
            .filter_map(|e| match e {
                Entity::Polygon(p) if p.base.look.wipeout.is_some() => Some(p),
                _ => None,
            })
            .collect();
        assert_eq!(masks.len(), 2, "{kind}: {entities:?}");
        let mut rings: Vec<Vec<f64>> = masks.iter().map(|m| flat(&m.pts)).collect();
        rings.sort_by_key(Vec::len);
        close(&kind, &rings[0], &[12.0, 3.0, 16.0, 3.0, 14.0, 9.0]);
        close(
            &kind,
            &rings[1],
            &[4.0, 3.0, 10.0, 3.0, 10.0, 9.0, 4.0, 9.0],
        );
        assert!(
            masks
                .iter()
                .all(|m| m.base.look.wipeout == Some(Wipeout { frame: true })),
            "{kind}"
        );
    }
}

/// A masked text is a text over a background, turned as it was.
#[test]
fn a_text_s_background_goes_with_it() {
    let mut s = new_drawing();
    let layer = drawing_layer(&mut s);
    let geometry = json!({"kind": "text", "p": {"x": 500_000.0, "y": 4_400_000.0}, "text": "Zemin kat",
        "height": 0.25, "rotation": 30.0, "mask": true});
    let done = s
        .run(
            "cad.entities.create",
            None,
            Op::Execute,
            json!({"layerId": layer, "objects": [{"geometry": geometry}]}),
        )
        .expect("runs");
    assert_eq!(done["status"], "completed", "{done}");
    let dir = scratch("cad-native-mask");
    for (version, said) in [("AC1015", true), ("AC1018", false)] {
        let input = json!({"path": dir.join(format!("{version}.dwg")), "version": version});
        let done = s
            .call(json!({"command": "file.export.dwg", "input": input}))
            .expect("answers");
        let notes = done["output"]["report"]["notes"].to_string();
        assert_eq!(notes.contains("Yazı zemini"), said, "{version}: {done}");
    }
    std::fs::remove_dir_all(dir).expect("removed");
    for (kind, entities) in foreign(&s, &std::env::temp_dir()) {
        let [Entity::Text(t)] = entities.as_slice() else {
            panic!("{kind}: {entities:?}")
        };
        // DWG's MTEXT has a background from 2004 on.
        assert_eq!(t.mask, !OLD.contains(&kind.as_str()), "{kind}");
        assert_eq!(t.text, "Zemin kat");
        close(&kind, &[t.rotation], &[30.0]);
    }
}

/// The sample's parcel has a deed, a photo and an address: the address is the object's hyperlink.
#[test]
fn a_web_address_is_a_link_in_every_program() {
    let s = sample("attachments.kcad");
    for (kind, entities) in foreign(&s, &std::env::temp_dir()) {
        let links: Vec<(&str, Option<&str>)> = entities
            .iter()
            .flat_map(|e| &e.base().attachments)
            .map(|a| (a.name.as_str(), a.url.as_deref()))
            .collect();
        assert_eq!(
            links,
            [("Kurum sayfası", Some("https://kurum.example/parsel/101-5"))],
            "{kind}"
        );
    }
}

/// The project's named views are VIEW records in a DWG too: the middle on the view's own axes, how far the world is
/// turned (a view whose right is north shows it turned by 270°).
#[test]
fn named_views_are_in_the_dwg() {
    let mut snapshot = sample("images.kcad").document().to_snapshot_v2();
    snapshot.settings.named_views =
        serde_json::from_value(json!([{"name": "Doğu", "width": 60.0, "height": 40.0,
        "center": {"x": 500_000.0, "y": 4_400_000.0}, "twist": std::f64::consts::FRAC_PI_2}]))
        .expect("a view");
    let doc = kentos_domain::Document::from_snapshot_v2(snapshot.clone()).expect("a drawing");
    let kcad = kentos_kcad::encode(&snapshot).expect("kcad");
    let quiet = &mut kentos_formats::watch::Quiet;
    let made = make_in(&doc, kcad, CadFile::Dwg(DwgVersion::AC1032), None, quiet).expect("made");
    let bridge = kentos_dwg::bridge(&made.bytes, quiet).expect("decodes");
    let text = String::from_utf8_lossy(bridge.dxf()).replace('\r', "");
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let pairs: Vec<(&str, &str)> = lines
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| (p[0], p[1]))
        .collect();
    let at = pairs
        .iter()
        .position(|p| *p == ("0", "VIEW"))
        .expect("a view");
    let of = |code: &str| {
        let own = pairs[at + 1..].iter().take_while(|p| p.0 != "0");
        own.filter(|p| p.0 == code).map(|p| p.1).last()
    };
    assert_eq!(of("2"), Some("Doğu"));
    let numbers: Vec<f64> = ["10", "20", "40", "41", "50"]
        .iter()
        .map(|c| of(c).expect("a group").parse().expect("a number"))
        .collect();
    close(
        "VIEW",
        &numbers,
        &[4_400_000.0, -500_000.0, 40.0, 60.0, 270.0],
    );
}

/// Farklı kaydet into another folder (docs/adr/9510): the linked picture keeps being found, by its path from there; the
/// save says which picture went beside the drawing.
#[test]
fn a_linked_picture_is_found_after_a_save_into_another_folder() {
    let root = scratch("cad-native-moved");
    let (from, to) = (root.join("proje"), root.join("teslim/cad"));
    std::fs::create_dir_all(from.join("foto")).expect("a folder");
    std::fs::create_dir_all(&to).expect("a folder");
    std::fs::write(from.join("foto/saha.jpg"), PHOTO).expect("the photo");
    let mut s = sample("images.kcad");
    s.save(Some(&from.join("plan.dwg"))).expect("saved");
    let saved = s.save(Some(&to.join("plan.dwg"))).expect("saved elsewhere");
    let notes = saved["report"]["notes"].as_array().expect("notes").clone();
    let beside = notes
        .iter()
        .find(|n| n["what"] == "Çizimin yanına yazılan resim")
        .expect("the picture beside is said");
    assert!(beside["reason"].to_string().contains(LOGO), "{beside}");
    assert!(
        !notes
            .iter()
            .any(|n| n.to_string().contains("çerçevesi yazıldı")),
        "{notes:?}"
    );
    assert!(to.join(LOGO).is_file());
    let link = |d: &kentos_domain::Document| {
        d.entities().find_map(|e| match e {
            Entity::Image(i) => i.image.file.clone(),
            _ => None,
        })
    };
    let moved = "../../proje/foto/saha.jpg";
    assert_eq!(link(s.document()).as_deref(), Some(moved));
    let again = Session::open(&to.join("plan.dwg")).expect("opens");
    assert_eq!(link(again.document()).as_deref(), Some(moved));
    // Another program finds it too.
    let bytes = std::fs::read(to.join("plan.dwg")).expect("the file");
    let read = kentos_dwg::read(&bytes, &options()).expect("reads");
    assert!(read.entities.iter().any(|e| matches!(
        e,
        Entity::Image(i) if i.image.file.as_deref() == Some(moved)
    )));
    std::fs::remove_dir_all(root).expect("removed");
}

/// An export of some layers puts only the pictures it shows beside itself.
#[test]
fn a_partial_export_writes_only_its_own_pictures() {
    let dir = scratch("cad-native-part");
    let mut s = sample("images.kcad");
    let uid = s
        .document()
        .entities_with_uids()
        .find(|(_, e)| !matches!(e, Entity::Image(i) if i.image.asset.is_some()))
        .map(|(uid, _)| uid.to_string())
        .expect("an object that is not the embedded picture");
    let path = dir.join("parca.dwg");
    let done = s
        .call(json!({"command": "file.export.dwg", "input": {"path": path, "uids": [uid], "version": "AC1032"}}))
        .expect("answers");
    assert_eq!(done["status"], "completed", "{done}");
    assert!(done["output"]["report"]["pictureFiles"].is_null(), "{done}");
    assert_eq!(
        std::fs::read_dir(&dir).expect("the folder").count(),
        1,
        "the drawing alone"
    );
    std::fs::remove_dir_all(dir).expect("removed");
}

/// Grupla's groups are GROUP objects: another program's reading of the DXF and of every DWG has them with their names,
/// descriptions and objects, and KentOS's own file opens with them as they were (docs/adr/9508 §5).
#[test]
fn groups_are_group_objects_in_every_program() {
    let mut s = new_drawing();
    let layer = drawing_layer(&mut s);
    let line = |y: f64| json!({"geometry": {"kind": "line", "a": {"x": 0.0, "y": y}, "b": {"x": 5.0, "y": y}}});
    let done = s
        .run(
            "cad.entities.create",
            None,
            Op::Execute,
            json!({"layerId": layer, "objects": [line(1.0), line(2.0), line(3.0)]}),
        )
        .expect("runs");
    let uids: Vec<String> =
        serde_json::from_value(done["output"]["created"].clone()).expect("the ids");
    for action in [
        json!({"kind": "create", "uids": [uids[2], uids[0]], "name": "Masa takımı", "description": "Toplantı odası"}),
        json!({"kind": "create", "uids": [uids[1], uids[2]]}),
        json!({"kind": "change", "group": "*A1", "selectable": false}),
    ] {
        let done = s
            .run(
                "cad.groups.edit",
                None,
                Op::Execute,
                json!({"action": action}),
            )
            .expect("runs");
        assert_eq!(done["status"], "completed", "{done}");
    }
    // The objects of a group by their heights, as another program has them.
    let seen =
        |r: &kentos_commands::ImportResult| -> Vec<(String, Option<String>, bool, Vec<f64>)> {
            r.groups
                .iter()
                .map(|g| {
                    let heights = g
                        .members
                        .iter()
                        .map(|m| {
                            let at = (0..r.entities.len() as u32)
                                .find(|i| kentos_commands::import_placeholder(*i).to_text() == *m)
                                .expect("a read object");
                            match &r.entities[at as usize] {
                                Entity::Line(l) => l.a.y,
                                other => panic!("{other:?}"),
                            }
                        })
                        .collect();
                    (
                        g.name.clone(),
                        g.description.clone(),
                        g.selectable(),
                        heights,
                    )
                })
                .collect()
        };
    let wanted = vec![
        (
            "Masa takımı".to_owned(),
            Some("Toplantı odası".to_owned()),
            true,
            vec![3.0, 1.0],
        ),
        ("*A1".to_owned(), None, false, vec![2.0, 3.0]),
    ];
    let kcad = kentos_kcad::encode(&s.document().to_snapshot_v2()).expect("kcad");
    let quiet = &mut kentos_formats::watch::Quiet;
    let made = make_in(s.document(), kcad, CadFile::Dxf, None, quiet).expect("made");
    let text = String::from_utf8(made.bytes.to_vec())
        .expect("UTF-8")
        .replace("\r\nKENTOS\r\n", "\r\nBASKA\r\n");
    let sorted = |mut v: Vec<(String, Option<String>, bool, Vec<f64>)>| {
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    };
    let read = kentos_formats::dxf::read(text.as_bytes(), &options()).expect("reads");
    assert_eq!(sorted(seen(&read)), sorted(wanted.clone()), "DXF");
    for version in DwgVersion::ALL {
        let dwg = kentos_dwg::encode(text.as_bytes(), version).expect("a DWG");
        let read = kentos_dwg::read(&dwg, &options()).expect("reads");
        assert_eq!(
            sorted(seen(&read)),
            sorted(wanted.clone()),
            "{}",
            version.signature()
        );
    }
    // KentOS's own save and open, in both.
    let dir = scratch("cad-native-groups");
    let before = s.document().groups().to_vec();
    for name in ["gruplar.dxf", "gruplar.dwg"] {
        let path = dir.join(name);
        s.save(Some(&path)).expect("saves");
        let again = Session::open(&path).expect("opens");
        assert_eq!(again.document().groups(), before, "{name}");
    }
    std::fs::remove_dir_all(dir).expect("removed");
}
