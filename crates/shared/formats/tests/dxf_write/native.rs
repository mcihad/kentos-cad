//! Pictures, masks, clipped inserts, masked texts, web addresses and named views as the format's own objects
//! (docs/adr/9502): the groups are written by hand from the format's reference, not taken from the writer.

use kentos_contracts::look::Wipeout;
use kentos_contracts::{
    Attachment, ClipFrame, DxfPicture, ImageEntity, ImageFields, InsertClip, NamedView,
};

use super::*;

const E0: f64 = 500_000.0;
const N0: f64 = 4_400_000.0;

fn picture(change: impl FnOnce(&mut ImageFields)) -> Entity {
    let mut image = ImageFields {
        p: v(E0, N0),
        width: 40.0,
        height: 20.0,
        rotation: 0.0,
        mirror: false,
        asset: None,
        file: Some("resimler/cephe.png".into()),
        clip: None,
        opacity: None,
        z: None,
    };
    change(&mut image);
    Entity::Image(ImageEntity {
        base: base("yapi"),
        image,
    })
}

/// 400 × 200 pixels: one is 0.1 m a side.
fn with_picture(entities: Vec<Entity>) -> DxfWriteInput {
    let mut input = input(entities);
    input.pictures.insert(
        "file:resimler/cephe.png".into(),
        DxfPicture {
            path: "resimler/cephe.png".into(),
            width: 400,
            height: 200,
        },
    );
    input
}

fn reals(e: &[(i32, &str)], codes: &[i32]) -> Vec<f64> {
    codes
        .iter()
        .map(|c| {
            let g = group(e, *c).unwrap_or_else(|| panic!("no group {c}: {e:?}"));
            g.trim().parse().expect("a number")
        })
        .collect()
}

fn all(e: &[(i32, &str)], code: i32) -> Vec<f64> {
    e.iter()
        .filter(|g| g.0 == code)
        .map(|g| g.1.trim().parse().expect("a number"))
        .collect()
}

fn close(got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{got:?} ≠ {want:?}");
    for (a, b) in got.iter().zip(want) {
        assert!((a - b).abs() < 1e-9, "{got:?} ≠ {want:?}");
    }
}

/// What a report says of the objects (the fixture's layers have theme colours, which is said too).
fn said(r: &ExportReport) -> Vec<String> {
    r.notes
        .iter()
        .chain(&r.skipped)
        .filter(|n| n.what != "Katman rengi")
        .map(|n| format!("{}: {}", n.what, n.reason))
        .collect()
}

/// The file as another program saves it: KentOS's data gone.
fn without_kentos(text: &str) -> String {
    text.replace("\r\nKENTOS\r\n", "\r\nBASKA\r\n")
}

/// Objects read, as they were given: their numbers and layers' ids aside.
fn plain(list: &[Entity]) -> Vec<Entity> {
    list.iter()
        .map(|e| {
            let mut e = e.clone();
            let b = e.base_mut();
            b.id = 0;
            b.layer_id.clear();
            e
        })
        .collect()
}

#[test]
fn a_picture_is_an_image_of_its_file_wherever_it_stands() {
    use std::f64::consts::FRAC_PI_2;
    let quarter = vec![v(0.5, 0.5), v(1.0, 0.5), v(1.0, 1.0), v(0.5, 1.0)];
    let given = vec![
        picture(|_| {}),
        // A quarter turn: the pixels run up, their columns west.
        picture(|i| i.rotation = FRAC_PI_2),
        // Mirrored: the picture's own lower left corner is the frame's upper left, its pixels run down.
        picture(|i| {
            i.mirror = true;
            i.z = Some(12.5);
        }),
        picture(|i| {
            i.clip = Some(quarter);
            i.opacity = Some(0.4);
        }),
        // A turn whose cosine is no short number, all at once.
        picture(|i| {
            i.p = v(E0 + 0.1, N0 + 1.0 / 3.0);
            i.rotation = 0.7;
            i.mirror = true;
            i.clip = Some(vec![v(0.1, 0.2), v(0.9, 0.3), v(0.4, 0.8)]);
        }),
    ];
    let (text, report) = write(&with_picture(given.clone()));
    assert_eq!(said(&report), Vec::<String>::new());
    let p = pairs(&text);
    let images = entities_of(&p, "IMAGE");
    assert_eq!(images.len(), 5);
    let place = [10, 20, 30, 11, 21, 31, 12, 22, 32, 13, 23];
    close(
        &reals(&images[0], &place),
        &[E0, N0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.1, 0.0, 400.0, 200.0],
    );
    close(
        &reals(&images[1], &place),
        &[E0, N0, 0.0, 0.0, 0.1, 0.0, -0.1, 0.0, 0.0, 400.0, 200.0],
    );
    close(
        &reals(&images[2], &place),
        &[
            E0,
            N0 + 20.0,
            12.5,
            0.1,
            0.0,
            0.0,
            0.0,
            -0.1,
            0.0,
            400.0,
            200.0,
        ],
    );
    // The whole picture is two corners, half a pixel round the pixels' middles; no clipping.
    close(
        &reals(&images[0], &[70, 280, 283, 71, 91]),
        &[11.0, 0.0, 0.0, 1.0, 2.0],
    );
    close(&all(&images[0], 14), &[-0.5, 399.5]);
    close(&all(&images[0], 24), &[-0.5, 199.5]);
    // The upper right quarter, y down from the top, closed by its first corner; faded by 60 %.
    close(
        &reals(&images[3], &[70, 280, 283, 71, 91]),
        &[15.0, 1.0, 60.0, 2.0, 5.0],
    );
    close(&all(&images[3], 14), &[199.5, 399.5, 399.5, 199.5, 199.5]);
    close(&all(&images[3], 24), &[99.5, 99.5, -0.5, -0.5, 99.5]);

    // One IMAGEDEF for the file, a reactor for each picture, and the dictionary that names it.
    let definitions = entities_of(&p, "IMAGEDEF");
    let [definition] = definitions.as_slice() else {
        panic!("{definitions:?}")
    };
    assert_eq!(group(definition, 1), Some("resimler/cephe.png"));
    close(
        &reals(definition, &[90, 10, 20, 280]),
        &[0.0, 400.0, 200.0, 1.0],
    );
    let reactors = entities_of(&p, "IMAGEDEF_REACTOR");
    assert_eq!(reactors.len(), 5);
    for (image, reactor) in images.iter().zip(&reactors) {
        assert_eq!(group(image, 340), group(definition, 5));
        assert_eq!(group(image, 360), group(reactor, 5));
        assert_eq!(group(reactor, 330), group(image, 5));
    }
    let root = &entities_of(&p, "DICTIONARY")[0];
    let entry = |list: &[(i32, &str)], name: &str| -> String {
        let at = list
            .iter()
            .position(|g| *g == (3, name))
            .expect("the entry");
        list[at + 1].1.to_owned()
    };
    let named = entry(root, "ACAD_IMAGE_DICT");
    let dictionary = entities_of(&p, "DICTIONARY")
        .into_iter()
        .find(|d| group(d, 5) == Some(&named))
        .expect("the pictures' dictionary");
    assert_eq!(
        Some(entry(&dictionary, "cephe").as_str()),
        group(definition, 5)
    );
    entry(root, "ACAD_IMAGE_VARS");

    // Read by KentOS: the same pictures, exactly.
    let r = read(&text);
    assert_eq!(plain(&r.entities), plain(&given));
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    // Read from a file that lost KentOS's data: the same places to a nanometre.
    let r = read(&without_kentos(&text));
    assert_eq!(r.entities.len(), 5);
    for (e, g) in r.entities.iter().zip(&given) {
        let (Entity::Image(e), Entity::Image(g)) = (e, g) else {
            panic!("{e:?}")
        };
        let (e, g) = (&e.image, &g.image);
        assert_eq!((&e.file, e.mirror, e.z), (&g.file, g.mirror, g.z));
        close(
            &[e.p.x, e.p.y, e.width, e.height, e.rotation],
            &[g.p.x, g.p.y, g.width, g.height, g.rotation],
        );
        assert_eq!(e.opacity, g.opacity);
        let flat = |c: &Option<Vec<Vec2>>| -> Vec<f64> {
            c.iter().flatten().flat_map(|p| [p.x, p.y]).collect()
        };
        close(&flat(&e.clip), &flat(&g.clip));
    }
}

#[test]
fn a_picture_without_a_known_size_is_its_frame_and_that_is_said() {
    let (text, report) = write(&input(vec![picture(|_| {})]));
    let p = pairs(&text);
    assert!(entities_of(&p, "IMAGE").is_empty() && !text.contains("ACAD_IMAGE_DICT"));
    let note = report.notes.iter().find(|n| n.what == "Resim");
    assert!(
        note.is_some_and(|n| n.reason.contains("çerçevesi yazıldı")),
        "{report:?}"
    );
    let r = read(&text);
    let [Entity::Polyline(frame)] = r.entities.as_slice() else {
        panic!("{:?}", r.entities)
    };
    assert!(frame.closed && frame.pts.len() == 4);
}

fn mask(pts: Vec<Vec2>, bulges: Option<Vec<f64>>, frame: bool) -> Entity {
    let mut base = base("yazi");
    base.look.wipeout = Some(Wipeout { frame });
    Entity::Polygon(PathEntity {
        space_separator: None,
        ms: None,
        base,
        pts,
        bulges,
        holes: None,
        zs: None,
        parts: None,
        closed: false,
        widths: None,
    })
}

#[test]
fn a_mask_is_a_wipeout() {
    // A triangle in a box of 8 × 4 m: the boundary is in the box's own unit square, its middle at 0, y down.
    let triangle = vec![v(E0, N0), v(E0 + 8.0, N0), v(E0 + 2.0, N0 + 4.0)];
    let round = vec![
        v(E0, N0 + 10.0),
        v(E0 + 6.0, N0 + 10.0),
        v(E0 + 6.0, N0 + 13.0),
    ];
    let given = vec![
        mask(triangle.clone(), None, true),
        mask(round, Some(vec![0.0, 0.5, 0.0]), true),
    ];
    let (text, report) = write(&input(given.clone()));
    assert_eq!(said(&report), Vec::<String>::new());
    let p = pairs(&text);
    let wipeouts = entities_of(&p, "WIPEOUT");
    assert_eq!(wipeouts.len(), 2);
    close(
        &reals(
            &wipeouts[0],
            &[10, 20, 11, 21, 12, 22, 13, 23, 70, 280, 71, 91],
        ),
        &[E0, N0, 8.0, 0.0, 0.0, 4.0, 1.0, 1.0, 7.0, 1.0, 2.0, 4.0],
    );
    close(&all(&wipeouts[0], 14), &[-0.5, 0.5, -0.25, -0.5]);
    close(&all(&wipeouts[0], 24), &[0.5, 0.5, -0.5, 0.5]);
    // Its arc is drawn with points.
    assert!(all(&wipeouts[1], 14).len() > 6);
    let variables = entities_of(&p, "WIPEOUTVARIABLES");
    assert_eq!(group(&variables[0], 70).map(str::trim), Some("1"), "framed");

    let r = read(&text);
    assert_eq!(plain(&r.entities), plain(&given));
    let r = read(&without_kentos(&text));
    let [Entity::Polygon(first), Entity::Polygon(_)] = r.entities.as_slice() else {
        panic!("{:?}", r.entities)
    };
    assert_eq!(first.base.look.wipeout, Some(Wipeout { frame: true }));
    let flat = |c: &[Vec2]| -> Vec<f64> { c.iter().flat_map(|p| [p.x, p.y]).collect() };
    close(&flat(&first.pts), &flat(&triangle));
}

/// A block of a 10 × 10 square, its base at (2, 1), and an insert of it clipped by a 4 × 2 rectangle.
fn clipped(inverted: bool) -> (DxfWriteInput, Vec<Vec2>) {
    let line = |a: Vec2, b: Vec2| {
        Entity::Line(LineEntity {
            ma: None,
            mb: None,
            base: base(""),
            a,
            b,
            za: None,
            zb: None,
        })
    };
    let square = vec![
        line(v(0.0, 0.0), v(10.0, 0.0)),
        line(v(10.0, 0.0), v(10.0, 10.0)),
        line(v(10.0, 10.0), v(0.0, 10.0)),
        line(v(0.0, 10.0), v(0.0, 0.0)),
    ];
    let ring = vec![v(3.0, 4.0), v(7.0, 4.0), v(7.0, 6.0), v(3.0, 6.0)];
    let mut one = insert("yapi", 1, v(E0, N0), 2.0, 0.5, true);
    if let Entity::Insert(i) = &mut one {
        i.clipping = Some(InsertClip {
            boundary: ring.clone(),
            inverted,
            frame: ClipFrame::Show,
        });
    }
    let mut input = input(vec![one]);
    input.blocks = vec![definition(1, "Kare", v(2.0, 1.0), square)];
    (input, ring)
}

/// The filter an INSERT names, by the handles from its extension dictionary on.
fn filter_of<'a>(p: &[(i32, &'a str)], insert: &[(i32, &'a str)]) -> Vec<(i32, &'a str)> {
    let dictionaries = entities_of(p, "DICTIONARY");
    let named = |handle: &str, name: &str| -> &'a str {
        let d = dictionaries
            .iter()
            .find(|d| group(d, 5) == Some(handle))
            .expect("a dictionary");
        let at = d.iter().position(|g| *g == (3, name)).expect("its entry");
        d[at + 1].1
    };
    let at = insert
        .iter()
        .position(|g| *g == (102, "{ACAD_XDICTIONARY"))
        .expect("an extension dictionary");
    let filter = named(named(insert[at + 1].1, "ACAD_FILTER"), "SPATIAL");
    entities_of(p, "SPATIAL_FILTER")
        .into_iter()
        .find(|f| group(f, 5) == Some(filter))
        .expect("the filter")
}

#[test]
fn a_clipped_insert_has_a_spatial_filter() {
    let (input, ring) = clipped(false);
    let (text, report) = write(&input);
    assert_eq!(said(&report), Vec::<String>::new());
    let p = pairs(&text);
    let inserts = entities_of(&p, "INSERT");
    assert_eq!(inserts.len(), 1);
    let filter = filter_of(&p, &inserts[0]);
    // The corners in the block's own coordinates, its plane the block's, on, no cut in front or behind.
    close(&all(&filter, 10), &[3.0, 7.0, 7.0, 3.0]);
    close(&all(&filter, 20), &[4.0, 4.0, 6.0, 6.0]);
    close(
        &reals(&filter, &[70, 210, 220, 230, 11, 21, 31, 71, 72, 73]),
        &[4.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    );
    let same = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    close(&all(&filter, 40), &[same, same].concat());

    let r = read(&text);
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    // The file's version has a frame shown or not, no “shown but not plotted”: that is in KentOS's data.
    for (text, frame) in [
        (text.clone(), ClipFrame::Show),
        (without_kentos(&text), ClipFrame::Plot),
    ] {
        let r = read(&text);
        let [Entity::Insert(i)] = r.entities.as_slice() else {
            panic!("{:?}", r.entities)
        };
        let clip = i.clipping.as_ref().expect("clipped");
        assert_eq!((&clip.boundary, clip.inverted), (&ring, false));
        assert_eq!(clip.frame, frame);
    }
}

/// An external reference is clipped as a block is.
#[test]
fn a_clipped_external_reference_has_a_spatial_filter() {
    let (mut input, ring) = clipped(false);
    input.blocks[0].xref = Some(
        serde_json::from_value(
            serde_json::json!({"path": "vaziyet.dwg", "kind": "attach", "digest": ""}),
        )
        .expect("a source"),
    );
    let (text, _) = write(&input);
    let p = pairs(&text);
    let inserts = entities_of(&p, "INSERT");
    assert_eq!(inserts.len(), 1);
    close(&all(&filter_of(&p, &inserts[0]), 10), &[3.0, 7.0, 7.0, 3.0]);
    let r = read(&text);
    let [Entity::Insert(i)] = r.entities.as_slice() else {
        panic!("{:?}", r.entities)
    };
    assert_eq!(i.clipping.as_ref().map(|c| &c.boundary), Some(&ring));
}

/// Another program's filter: its corners in the drawing's own coordinates, the matrix taking them to the block. The
/// insert stands at (500 000, 4 400 000) unturned, twice as large, its block's base at (2, 1): the drawing's
/// (500 002, 4 400 006)–(500 010, 4 400 010) is the block's (3, 4)–(7, 6).
#[test]
fn another_program_s_filter_comes_through_its_matrices() {
    let (mut input, _) = clipped(false);
    if let Entity::Insert(i) = &mut input.entities[0] {
        (i.rotation, i.mirror) = (0.0, false);
    }
    let text = without_kentos(&write(&input).0);
    let start = text
        .find("\r\nSPATIAL_FILTER\r\n  5\r\n")
        .expect("the filter");
    let from = start + text[start..].find(" 70\r\n").expect("its corners");
    let to = from + text[from..].find("  0\r\n").expect("its end");
    let mut own = String::from(
        " 70\r\n2\r\n 10\r\n500002\r\n 20\r\n4400006\r\n 10\r\n500010\r\n 20\r\n4400010\r\n",
    );
    own.push_str("210\r\n0\r\n220\r\n0\r\n230\r\n1\r\n 11\r\n0\r\n 21\r\n0\r\n 31\r\n0\r\n 71\r\n1\r\n 72\r\n0\r\n 73\r\n0\r\n");
    let to_block = [
        0.5,
        0.0,
        0.0,
        2.0 - E0 / 2.0,
        0.0,
        0.5,
        0.0,
        1.0 - N0 / 2.0,
        0.0,
        0.0,
        0.5,
        0.0,
    ];
    let same = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    for x in to_block.iter().chain(&same) {
        own.push_str(&format!(" 40\r\n{x}\r\n"));
    }
    let text = format!("{}{own}{}", &text[..from], &text[to..]);
    let r = read(&text);
    let [Entity::Insert(i)] = r.entities.as_slice() else {
        panic!("{:?}", r.entities)
    };
    let clip = i.clipping.as_ref().expect("clipped");
    let flat: Vec<f64> = clip.boundary.iter().flat_map(|p| [p.x, p.y]).collect();
    close(&flat, &[3.0, 4.0, 7.0, 4.0, 7.0, 6.0, 3.0, 6.0]);
}

#[test]
fn a_clipping_that_keeps_the_outside_is_two_inserts_and_reads_back_as_one() {
    let (input, ring) = clipped(true);
    let (text, report) = write(&input);
    assert!(
        report.notes.iter().any(|n| n.what == "Kırpma"),
        "{report:?}"
    );
    let p = pairs(&text);
    let inserts = entities_of(&p, "INSERT");
    assert_eq!(inserts.len(), 2);
    // Together the two boundaries are a box about the block without the hole's 8 m²; neither has the hole's middle.
    let mut total = 0.0;
    for i in &inserts {
        let f = filter_of(&p, i);
        let (xs, ys) = (all(&f, 10), all(&f, 20));
        let n = xs.len();
        let twice: f64 = (0..n)
            .map(|k| xs[k] * ys[(k + 1) % n] - xs[(k + 1) % n] * ys[k])
            .sum();
        total += (twice / 2.0).abs();
        let mut inside = false;
        for k in 0..n {
            let (a, b) = ((xs[k], ys[k]), (xs[(k + 1) % n], ys[(k + 1) % n]));
            if (a.1 > 5.0) != (b.1 > 5.0) && 5.0 < a.0 + (5.0 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                inside = !inside;
            }
        }
        assert!(!inside, "the hole's middle is shown");
    }
    close(&[total], &[900.0 - 8.0]);

    let r = read(&text);
    let [Entity::Insert(i)] = r.entities.as_slice() else {
        panic!("{:?}", r.entities)
    };
    let clip = i.clipping.as_ref().expect("clipped");
    assert_eq!((&clip.boundary, clip.inverted), (&ring, true));
    // Another program's save: the two halves it shows, each clipped.
    let r = read(&without_kentos(&text));
    assert_eq!(r.entities.len(), 2);
    for e in &r.entities {
        assert!(matches!(e, Entity::Insert(i) if i.clipping.as_ref().is_some_and(|c| !c.inverted)));
    }
}

/// A project in millimetres: the file's numbers are a thousand times the metres, KentOS's come back in metres.
#[test]
fn a_millimetre_project_s_pictures_and_clippings_are_in_millimetres() {
    let (mut input, ring) = clipped(false);
    let near = |e: &mut Entity| match e {
        Entity::Insert(i) => i.p = v(5.0, 7.0),
        Entity::Image(i) => i.image.p = v(1.5, 2.5),
        _ => {}
    };
    let mut one = picture(|i| {
        i.width = 4.0;
        i.height = 2.0;
    });
    near(&mut one);
    input.entities.push(one);
    input.entities.iter_mut().for_each(near);
    input.pictures = with_picture(Vec::new()).pictures;
    input.unit = Some(DrawingUnit::Mm);
    let (text, _) = write(&input);
    let p = pairs(&text);
    let image = &entities_of(&p, "IMAGE")[0];
    close(
        &reals(image, &[10, 20, 11, 22]),
        &[1500.0, 2500.0, 10.0, 10.0],
    );
    let filter = filter_of(&p, &entities_of(&p, "INSERT")[0]);
    close(&all(&filter, 10), &[3000.0, 7000.0, 7000.0, 3000.0]);
    for text in [text.clone(), without_kentos(&text)] {
        let r = dxf::read(
            text.as_bytes(),
            &DxfReadOptions {
                unit: Some(DrawingUnit::Mm),
                ..DxfReadOptions::default()
            },
        )
        .expect("read");
        for e in &r.entities {
            match e {
                Entity::Insert(i) => {
                    let clip = i.clipping.as_ref().expect("clipped");
                    let flat =
                        |c: &[Vec2]| -> Vec<f64> { c.iter().flat_map(|p| [p.x, p.y]).collect() };
                    // The corners stay in the definition's coordinates: the drawing's metres over the insert's scale.
                    let block = r.blocks.iter().find(|b| b.id == i.block).expect("block");
                    let Some(Entity::Line(side)) = block.entities.first() else {
                        panic!("{:?}", block.entities)
                    };
                    let per = (side.b.x - side.a.x) / 10.0;
                    let want: Vec<f64> = flat(&ring).iter().map(|x| x * per).collect();
                    close(&flat(&clip.boundary), &want);
                    close(&[i.scale * per], &[2.0]);
                }
                Entity::Image(i) => close(
                    &[i.image.p.x, i.image.p.y, i.image.width, i.image.height],
                    &[1.5, 2.5, 4.0, 2.0],
                ),
                other => panic!("{other:?}"),
            }
        }
    }
}

/// A masked text is an MTEXT whose background is the drawing's (90 = 3: a fill, the window's colour), a little larger
/// than its box (45).
#[test]
fn a_masked_text_is_an_mtext_with_a_background() {
    let input = fixture_input("texts");
    let (text, report) = write(&input);
    assert!(
        !report.notes.iter().any(|n| n.what == "Yazı zemini"),
        "{report:?}"
    );
    let p = pairs(&text);
    let masked = entities_of(&p, "MTEXT");
    let given: Vec<&TextEntity> = input
        .entities
        .iter()
        .filter_map(|e| match e {
            Entity::Text(t) if t.mask => Some(t),
            _ => None,
        })
        .collect();
    assert_eq!((masked.len(), given.len()), (2, 2));
    for (m, t) in masked.iter().zip(given) {
        let flags = reals(m, &[90])[0] as i64;
        assert_eq!(flags & 3, 3, "a fill of the background's colour");
        let round = reals(m, &[45])[0];
        assert!((1.0..=5.0).contains(&round));
        assert!(
            group(m, 1).is_some_and(|s| s.contains(t.text.trim())),
            "{m:?}"
        );
        // A paragraph that never wraps.
        close(&reals(m, &[41]), &[0.0]);
    }
}

#[test]
fn a_web_address_is_the_format_s_hyperlink() {
    let mut e = Entity::Line(LineEntity {
        ma: None,
        mb: None,
        base: base("yapi"),
        a: v(E0, N0),
        b: v(E0 + 1.0, N0),
        za: None,
        zb: None,
    });
    e.base_mut().attachments = vec![Attachment {
        name: "Kapı föyü".into(),
        asset: None,
        file: None,
        url: Some("https://example.com/kapi?no=12".into()),
        note: None,
    }];
    let (text, _) = write(&input(vec![e.clone()]));
    let p = pairs(&text);
    let line = &entities_of(&p, "LINE")[0];
    let at = line
        .iter()
        .position(|g| *g == (1001, "PE_URL"))
        .expect("a link");
    assert_eq!(
        line[at + 1..],
        [
            (1000, "https://example.com/kapi?no=12"),
            (1002, "{"),
            (1000, "Kapı föyü"),
            (1002, "}")
        ]
    );
    let registered = entities_of(&p, "APPID");
    assert!(registered.iter().any(|a| group(a, 2) == Some("PE_URL")));
    assert_eq!(plain(&read(&text).entities), plain(&[e]));
    // A file with no address registers no such application.
    let (text, _) = write(&input(vec![picture(|_| {})]));
    assert!(!text.contains("PE_URL"));
}

/// A view turned a quarter: the screen's right is north, so the world stands turned back by it (270°) and the view's
/// middle (500 000, 4 400 000) is (4 400 000, −500 000) on its own axes.
#[test]
fn named_views_are_view_records() {
    let view = |name: &str, twist: f64| NamedView {
        id: String::new(),
        name: name.into(),
        center: v(E0, N0),
        width: 60.0,
        height: 40.0,
        twist,
        recipe: None,
    };
    let mut input = input(vec![picture(|_| {})]);
    input.views = vec![
        view("Zemin", 0.0),
        view("Doğu", std::f64::consts::FRAC_PI_2),
    ];
    let (text, _) = write(&input);
    let p = pairs(&text);
    let views = entities_of(&p, "VIEW");
    let of = [10, 20, 40, 41, 50, 11, 21, 31];
    assert_eq!(group(&views[0], 2), Some("Zemin"));
    close(
        &reals(&views[0], &of),
        &[E0, N0, 40.0, 60.0, 0.0, 0.0, 0.0, 1.0],
    );
    assert_eq!(group(&views[1], 2), Some("Doğu"));
    close(
        &reals(&views[1], &of),
        &[N0, -E0, 40.0, 60.0, 270.0, 0.0, 0.0, 1.0],
    );
}
