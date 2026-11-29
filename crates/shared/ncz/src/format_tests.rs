//! format.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;

#[test]
fn python_arithmetic() {
    assert_eq!(py_mod(-90.0, 360.0), 270.0);
    assert_eq!(py_mod(720.0, 360.0).to_bits(), 0.0f64.to_bits());
    assert_eq!(py_mod(-0.0, 360.0).to_bits(), 0.0f64.to_bits());
    assert!(py_mod(f64::NAN, 360.0).is_nan());
    assert_eq!(py_min(f64::NAN, 1.0).to_bits(), f64::NAN.to_bits());
    assert_eq!(py_min(1.0, f64::NAN), 1.0);
    assert_eq!(py_max(2.0, 3.0), 3.0);
}

#[test]
fn the_legacy_code_page_is_latin_1_with_six_turkish_letters() {
    let bytes = [0xDD, 0xDE, 0xD0, 0xF0, 0xFD, 0xFE, 0xC7, 0x80, b'a'];
    assert_eq!(decode(&bytes), "İŞĞğışÇ\u{80}a");
    assert_eq!(strip_nul_space(b"\0 ab \0"), b"ab");
}

/// A record of a type no reader knows with nothing past its header holds no object: counted apart, not as lost
/// (the city plan NCZ: three of type 0 and the file's last, of type 14; plan/render.md RM-17).
#[test]
fn a_record_of_an_unknown_type_with_nothing_past_its_header_is_empty_not_lost() {
    // A geometry block: its tag, its size (the four bytes past it and its body, less its type's two), its type
    // twice, then its body.
    let block = |t: u8, body: &[u8]| {
        let mut b = vec![GEOMETRY];
        b.extend(u32::try_from(body.len() + 2).expect("small").to_le_bytes());
        b.extend([t, t]);
        b.extend(body);
        b
    };
    for (t, body, empty) in [
        (14u8, vec![0u8; 79], true),
        (0, vec![0, 0, 0x1e, 0, 0x35, 0x0d], false),
    ] {
        let data = block(t, &body);
        let mut header = Header::default();
        let mut parser = Parser {
            data: &data,
            mode: Mode::Entities,
            header: &mut header,
            sink: None,
            fin: None,
            span: ENTITY_SPAN,
            entity: Entity::default(),
            record: 0,
            appended: 0,
            stopped: false,
        };
        parser.parse_geometry(0, 6 + body.len(), 0);
        let t = usize::from(t);
        assert_eq!(
            (header.empty[t], header.unsupported[t]),
            if empty { (1, 0) } else { (0, 1) },
            "type {t}"
        );
    }
}

#[test]
fn a_ring_of_many_collinear_points_is_a_box() {
    // 10 × 4 metres with every side split in five: 20 vertices, four corners.
    let mut ring = Vec::new();
    for i in 0..5 {
        ring.push(Coord {
            x: f64::from(i) * 2.0,
            y: 0.0,
            z: 0.0,
        });
    }
    for i in 0..5 {
        ring.push(Coord {
            x: 10.0,
            y: f64::from(i) * 0.8,
            z: 0.0,
        });
    }
    for i in 0..5 {
        ring.push(Coord {
            x: 10.0 - f64::from(i) * 2.0,
            y: 4.0,
            z: 0.0,
        });
    }
    for i in 0..5 {
        ring.push(Coord {
            x: 0.0,
            y: 4.0 - f64::from(i) * 0.8,
            z: 0.0,
        });
    }
    ring.push(ring[0]);
    let (w, h, r) = box_metrics(&ring).expect("a box");
    assert_eq!((w, h, r), (10.0, 4.0, 0.0));
    ring[7].x += 1.0;
    assert!(box_metrics(&ring).is_none());
}
