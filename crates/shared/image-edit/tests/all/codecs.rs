//! The bytes: a PNG back as it went, a JPEG read by another decoder close to its pixels and the same on every write,
//! a JPEG's EXIF kept and made true for the edited pixels.

use kentos_image_edit::{Edit, Format, Raster, decode, edit, encode, format_of};

/// A smooth picture `w` × `h` with a sharp line through it: what a photo is like.
fn picture(w: u32, h: u32) -> Raster {
    let mut rgba = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let edge = if x == w / 3 { 200 } else { 0 };
            rgba.extend_from_slice(&[
                ((x * 255) / w.max(1)) as u8,
                ((y * 255) / h.max(1)) as u8,
                (((x + y) * 127) / (w + h)).saturating_add(edge) as u8,
                255,
            ]);
        }
    }
    Raster::new(w, h, rgba).expect("a raster")
}

/// The peak signal-to-noise ratio of `b` against `a`, colour channels only, in dB.
fn psnr(a: &Raster, b: &Raster) -> f64 {
    let mut sum = 0.0;
    let mut n = 0.0;
    for (p, q) in a
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.rgba.as_chunks::<4>().0)
    {
        for k in 0..3 {
            let d = f64::from(p[k]) - f64::from(q[k]);
            sum += d * d;
            n += 1.0;
        }
    }
    let mse = sum / n;
    10.0 * (255.0 * 255.0 / mse).log10()
}

#[test]
fn a_png_comes_back_pixel_for_pixel() {
    let mut r = picture(19, 11);
    r.rgba[3] = 40;
    let bytes = encode(&r, Format::Png, None, 90).expect("written");
    assert_eq!(format_of(&bytes), Some(Format::Png));
    let back = decode(&bytes).expect("read");
    assert_eq!((back.format, back.raster), (Format::Png, r));
}

#[test]
fn a_jpeg_is_read_by_another_decoder_close_to_its_pixels_and_the_same_each_time() {
    // Neither side a multiple of 16: the edges are repeated into the last blocks. The least each quality may give is
    // libjpeg's own JPEG of this picture at that quality, 4:2:0, less half a decibel (Pillow 13, 30 November 2026:
    // 27.39, 26.91, 27.48 and 17.88 dB; the one-pixel blue line is what 4:2:0 loses).
    let r = picture(37, 23);
    for (quality, least) in [(92u8, 26.89), (75, 26.41), (100, 26.98), (1, 17.38)] {
        let bytes = encode(&r, Format::Jpeg, None, quality).expect("written");
        assert_eq!(
            bytes,
            encode(&r, Format::Jpeg, None, quality).unwrap(),
            "the same bytes"
        );
        let back = decode(&bytes).expect("zune-jpeg reads it");
        assert_eq!((back.raster.width, back.raster.height), (37, 23));
        let db = psnr(&r, &back.raster);
        assert!(db >= least, "quality {quality}: {db:.1} dB");
    }
}

/// A TIFF (little-endian): IFD0 with Make “KentOS”, Orientation and the Exif IFD's place, then the Exif IFD with the
/// pixel size, then an empty IFD1 the IFD0 links (a thumbnail's place).
fn tiff(orientation: u16, w: u16, h: u16) -> Vec<u8> {
    let mut t = Vec::new();
    let u16le = |t: &mut Vec<u8>, v: u16| t.extend_from_slice(&v.to_le_bytes());
    let u32le = |t: &mut Vec<u8>, v: u32| t.extend_from_slice(&v.to_le_bytes());
    t.extend_from_slice(b"II");
    u16le(&mut t, 42);
    u32le(&mut t, 8);
    // IFD0 at 8: three entries, then the next IFD at 88.
    u16le(&mut t, 3);
    for (tag, kind, count, value) in [
        (0x010F, 2, 7, 50),
        (0x0112, 3, 1, u32::from(orientation)),
        (0x8769, 4, 1, 58),
    ] {
        u16le(&mut t, tag);
        u16le(&mut t, kind);
        u32le(&mut t, count);
        u32le(&mut t, value);
    }
    u32le(&mut t, 88);
    t.extend_from_slice(b"KentOS\0\0");
    // The Exif IFD at 58: the pixel size.
    u16le(&mut t, 2);
    for (tag, value) in [(0xA002u16, w), (0xA003, h)] {
        u16le(&mut t, tag);
        u16le(&mut t, 3);
        u32le(&mut t, 1);
        u16le(&mut t, value);
        u16le(&mut t, 0);
    }
    u32le(&mut t, 0);
    // IFD1 at 88: empty.
    u16le(&mut t, 0);
    u32le(&mut t, 0);
    t
}

/// `jpeg` with an APP1 EXIF segment of `tiff` right after its start.
fn with_exif(jpeg: &[u8], tiff: &[u8]) -> Vec<u8> {
    let mut out = jpeg[..2].to_vec();
    out.extend_from_slice(&[0xFF, 0xE1]);
    out.extend_from_slice(&((tiff.len() + 8) as u16).to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend_from_slice(tiff);
    out.extend_from_slice(&jpeg[2..]);
    out
}

fn le16(t: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([t[at], t[at + 1]])
}

#[test]
fn a_phones_turned_photo_is_read_upright_and_written_back_with_its_exif_made_true() {
    // A camera held upright: the pixels stored 32 × 16, EXIF 6 says turn a quarter right.
    let stored = picture(32, 16);
    let plain = encode(&stored, Format::Jpeg, None, 95).expect("written");
    let bytes = with_exif(&plain, &tiff(6, 32, 16));
    let photo = decode(&bytes).expect("read");
    assert_eq!(photo.orientation, 6);
    assert_eq!(
        (photo.raster.width, photo.raster.height),
        (16, 32),
        "upright"
    );
    // Cropped to its top half and written back.
    let crop = Edit::Crop {
        x: 0,
        y: 0,
        width: 16,
        height: 16,
    };
    let (out, format) = edit(&bytes, &[crop], 92).expect("edited");
    assert_eq!(format, Format::Jpeg);
    let again = decode(&out).expect("read again");
    assert_eq!(
        again.orientation, 1,
        "upright now: no viewer turns it twice"
    );
    assert_eq!((again.raster.width, again.raster.height), (16, 16));
    let t = again.exif.expect("the EXIF kept");
    assert_eq!(&t[50..56], b"KentOS", "the camera's words stay");
    assert_eq!(le16(&t, 30), 1, "orientation");
    assert_eq!(
        (le16(&t, 68), le16(&t, 80)),
        (16, 16),
        "the pixel size the new one"
    );
    assert_eq!(
        u32::from_le_bytes([t[46], t[47], t[48], t[49]]),
        0,
        "the thumbnail no longer linked"
    );
}

#[test]
fn neither_a_png_nor_a_jpeg_is_said() {
    let e = decode(b"GIF89a....").unwrap_err();
    assert!(e.to_string().contains("yalnız PNG ve JPEG"), "{e}");
    let e = decode(&[0xFF, 0xD8, 0xFF, 0xDB, 0, 4, 1]).unwrap_err();
    assert!(e.to_string().contains("okunamadı"), "{e}");
}

/// Writes the test picture as a PNG and as this crate's JPEG at 92 into `.run/image-edit/`, for Pillow to read and to
/// write at the same quality (scripts/fixtures/image_edit_jpeg_check.py).
#[test]
#[ignore = "files for the Pillow check, run by hand"]
fn files_for_the_independent_jpeg_check() {
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.run/image-edit");
    std::fs::create_dir_all(&out).expect("a folder");
    for (name, r) in [("resim", picture(37, 23)), ("buyuk", picture(640, 480))] {
        std::fs::write(
            out.join(format!("{name}.png")),
            encode(&r, Format::Png, None, 92).unwrap(),
        )
        .unwrap();
        std::fs::write(
            out.join(format!("{name}.jpg")),
            encode(&r, Format::Jpeg, None, 92).unwrap(),
        )
        .unwrap();
    }
    println!("{}", out.display());
}
