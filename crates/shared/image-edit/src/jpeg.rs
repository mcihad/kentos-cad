//! A baseline JPEG encoder (ITU-T T.81 | ISO/IEC 10918-1): 8-bit YCbCr, the colour halved both ways (4:2:0, a
//! camera's own), the example quantization tables of Annex K.1 scaled to the quality as the IJG library scales them,
//! the typical Huffman tables of Annex K.3. The colour is turned with the IJG library's integer coefficients; the DCT
//! is its definition (A.3.3) in a fixed order of operations on a table of correctly rounded cosines, so every platform
//! writes the same bytes. An APP1 segment carries the photo's EXIF when it has one, else APP0 says JFIF.

use std::sync::OnceLock;

use crate::Raster;
use crate::raster::div_round;

/// The zigzag order: the natural (row by row) place of each coefficient, in the order written.
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20,
    13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59,
    52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];

/// Annex K.1, table K.1: luminance, row by row.
const LUMA_Q: [u16; 64] = [
    16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57, 69, 56,
    14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64, 81, 104, 113,
    92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
];

/// Annex K.1, table K.2: chrominance, row by row.
const CHROMA_Q: [u16; 64] = [
    17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99, 99, 99,
    47, 66, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
];

/// Annex K.3: each table's code counts by length (1–16 bits), then its symbols.
const DC_LUMA_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
const DC_CHROMA_BITS: [u8; 16] = [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
const DC_VALS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const AC_LUMA_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d];
const AC_LUMA_VALS: [u8; 162] = [
    0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61, 0x07,
    0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52, 0xd1, 0xf0,
    0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25, 0x26, 0x27, 0x28,
    0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49,
    0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68, 0x69,
    0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89,
    0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7,
    0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5,
    0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2,
    0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
    0xf9, 0xfa,
];
const AC_CHROMA_BITS: [u8; 16] = [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77];
const AC_CHROMA_VALS: [u8; 162] = [
    0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61, 0x71,
    0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33, 0x52, 0xf0,
    0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18, 0x19, 0x1a, 0x26,
    0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48,
    0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64, 0x65, 0x66, 0x67, 0x68,
    0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87,
    0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5,
    0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3,
    0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda,
    0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8, 0xe9, 0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8,
    0xf9, 0xfa,
];

/// A table scaled to `quality` (1–100) as the IJG library scales it: below 50 by 5000/q %, from 50 by (200 − 2q) %,
/// held to 1–255.
fn scaled(table: &[u16; 64], quality: u8) -> [u16; 64] {
    let q = u32::from(quality.clamp(1, 100));
    let scale = if q < 50 { 5000 / q } else { 200 - 2 * q };
    table.map(|t| ((u32::from(t) * scale + 50) / 100).clamp(1, 255) as u16)
}

/// A Huffman table's codes and their lengths, by symbol.
struct Huffman {
    code: [u16; 256],
    size: [u8; 256],
}

/// The canonical codes of a table (Annex C): lengths in order, each next code one more, a longer one doubled.
fn huffman(bits: &[u8; 16], vals: &[u8]) -> Huffman {
    let mut h = Huffman {
        code: [0; 256],
        size: [0; 256],
    };
    let (mut code, mut k) = (0u16, 0usize);
    for (len, &n) in bits.iter().enumerate() {
        for _ in 0..n {
            let symbol = usize::from(vals[k]);
            h.code[symbol] = code;
            h.size[symbol] = len as u8 + 1;
            code += 1;
            k += 1;
        }
        code <<= 1;
    }
    h
}

/// The entropy-coded bits, a 0xFF byte followed by a 0x00 (F.1.2.3).
struct Bits {
    out: Vec<u8>,
    acc: u32,
    n: u32,
}

impl Bits {
    fn put(&mut self, code: u32, len: u32) {
        if len == 0 {
            return;
        }
        self.acc = (self.acc << len) | (code & ((1 << len) - 1));
        self.n += len;
        while self.n >= 8 {
            let byte = (self.acc >> (self.n - 8)) as u8;
            self.out.push(byte);
            if byte == 0xFF {
                self.out.push(0);
            }
            self.n -= 8;
        }
        self.acc &= (1 << self.n) - 1;
    }

    /// The last byte filled with ones.
    fn flush(&mut self) {
        if self.n > 0 {
            let pad = 8 - self.n;
            self.put((1 << pad) - 1, pad);
        }
    }
}

/// The DCT's basis, `c[k][n] = C(k)/2 · cos((2n + 1)kπ/16)` with `C(0) = 1/√2`, else 1 (A.3.3).
fn basis() -> &'static [[f64; 8]; 8] {
    static BASIS: OnceLock<[[f64; 8]; 8]> = OnceLock::new();
    BASIS.get_or_init(|| {
        let mut c = [[0.0; 8]; 8];
        for (k, row) in c.iter_mut().enumerate() {
            let ck = if k == 0 {
                std::f64::consts::FRAC_1_SQRT_2
            } else {
                1.0
            };
            for (n, v) in row.iter_mut().enumerate() {
                let angle = (2 * n + 1) as f64 * k as f64 * std::f64::consts::PI / 16.0;
                *v = ck / 2.0 * kentos_num::cos(angle);
            }
        }
        c
    })
}

/// A block's quantized coefficients (natural order): its 64 samples less 128 through the DCT, each divided by its
/// step and rounded to the nearest, halves away from zero; an AC coefficient held to ±1023 (the typical tables' last
/// category).
fn quantized(samples: &[i32; 64], q: &[u16; 64]) -> [i32; 64] {
    let c = basis();
    let mut rows = [[0.0f64; 8]; 8];
    for (y, row) in rows.iter_mut().enumerate() {
        for (u, out) in row.iter_mut().enumerate() {
            let mut s = 0.0;
            for x in 0..8 {
                s += c[u][x] * f64::from(samples[y * 8 + x]);
            }
            *out = s;
        }
    }
    let mut out = [0i32; 64];
    for v in 0..8 {
        for u in 0..8 {
            let mut s = 0.0;
            for (y, row) in rows.iter().enumerate() {
                s += c[v][y] * row[u];
            }
            let x = s / f64::from(q[v * 8 + u]);
            let r = if x >= 0.0 {
                (x + 0.5).floor()
            } else {
                -((-x + 0.5).floor())
            } as i32;
            out[v * 8 + u] = if v == 0 && u == 0 {
                r
            } else {
                r.clamp(-1023, 1023)
            };
        }
    }
    out
}

/// How many bits a value's magnitude takes (its category, F.1.2.1).
fn category(v: i32) -> u32 {
    32 - v.unsigned_abs().leading_zeros()
}

/// A value's bits in its category: a negative one as its one's complement.
fn magnitude(v: i32, cat: u32) -> u32 {
    if v >= 0 {
        v as u32
    } else {
        (v - 1) as u32 & ((1 << cat) - 1)
    }
}

/// One block written (F.1.2): its DC as the difference from the component's last, its AC as runs of zeros and values.
fn block(bits: &mut Bits, coef: &[i32; 64], last: &mut i32, dc: &Huffman, ac: &Huffman) {
    let diff = coef[0] - *last;
    *last = coef[0];
    let cat = category(diff);
    bits.put(
        u32::from(dc.code[cat as usize]),
        u32::from(dc.size[cat as usize]),
    );
    bits.put(magnitude(diff, cat), cat);
    let mut run = 0u32;
    for &at in &ZIGZAG[1..] {
        let v = coef[at];
        if v == 0 {
            run += 1;
            continue;
        }
        while run > 15 {
            bits.put(u32::from(ac.code[0xF0]), u32::from(ac.size[0xF0]));
            run -= 16;
        }
        let cat = category(v);
        let symbol = ((run << 4) | cat) as usize;
        bits.put(u32::from(ac.code[symbol]), u32::from(ac.size[symbol]));
        bits.put(magnitude(v, cat), cat);
        run = 0;
    }
    if run > 0 {
        bits.put(u32::from(ac.code[0]), u32::from(ac.size[0]));
    }
}

/// The YCbCr planes of a raster (the IJG library's coefficients, 16-bit fixed point, rounded), its alpha left out.
fn planes(r: &Raster) -> [Vec<i32>; 3] {
    let n = r.width as usize * r.height as usize;
    let (mut y, mut cb, mut cr) = (
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
    );
    for p in r.rgba.as_chunks::<4>().0 {
        let (red, green, blue) = (i32::from(p[0]), i32::from(p[1]), i32::from(p[2]));
        y.push((19595 * red + 38470 * green + 7471 * blue + 32768) >> 16);
        cb.push((-11059 * red - 21709 * green + 32768 * blue + (128 << 16) + 32767) >> 16);
        cr.push((32768 * red - 27439 * green - 5329 * blue + (128 << 16) + 32767) >> 16);
    }
    [y, cb, cr]
}

fn segment(out: &mut Vec<u8>, marker: u8, body: &[u8]) {
    out.extend_from_slice(&[0xFF, marker]);
    out.extend_from_slice(&((body.len() + 2) as u16).to_be_bytes());
    out.extend_from_slice(body);
}

fn table_spec(out: &mut Vec<u8>, class_id: u8, bits: &[u8; 16], vals: &[u8]) {
    out.push(class_id);
    out.extend_from_slice(bits);
    out.extend_from_slice(vals);
}

/// The raster as a baseline JPEG at `quality`, with `exif` (TIFF bytes) in APP1 when given and when it fits a segment.
/// None for a raster wider or taller than a JPEG's 65 535 pixels.
pub(crate) fn encode(r: &Raster, quality: u8, exif: Option<&[u8]>) -> Option<Vec<u8>> {
    let (w16, h16) = (u16::try_from(r.width).ok()?, u16::try_from(r.height).ok()?);
    if w16 == 0 || h16 == 0 {
        return None;
    }
    let (lq, cq) = (scaled(&LUMA_Q, quality), scaled(&CHROMA_Q, quality));
    let mut out = vec![0xFF, 0xD8];
    match exif.filter(|t| t.len() + 6 + 2 <= usize::from(u16::MAX)) {
        Some(tiff) => {
            let mut body = b"Exif\0\0".to_vec();
            body.extend_from_slice(tiff);
            segment(&mut out, 0xE1, &body);
        }
        None => segment(
            &mut out,
            0xE0,
            &[b'J', b'F', b'I', b'F', 0, 1, 1, 0, 0, 1, 0, 1, 0, 0],
        ),
    }
    let mut dqt = vec![0x00];
    dqt.extend(ZIGZAG.iter().map(|&i| lq[i] as u8));
    dqt.push(0x01);
    dqt.extend(ZIGZAG.iter().map(|&i| cq[i] as u8));
    segment(&mut out, 0xDB, &dqt);
    let [wh, wl] = w16.to_be_bytes();
    let [hh, hl] = h16.to_be_bytes();
    segment(
        &mut out,
        0xC0,
        &[8, hh, hl, wh, wl, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1],
    );
    let mut dht = Vec::new();
    table_spec(&mut dht, 0x00, &DC_LUMA_BITS, &DC_VALS);
    table_spec(&mut dht, 0x10, &AC_LUMA_BITS, &AC_LUMA_VALS);
    table_spec(&mut dht, 0x01, &DC_CHROMA_BITS, &DC_VALS);
    table_spec(&mut dht, 0x11, &AC_CHROMA_BITS, &AC_CHROMA_VALS);
    segment(&mut out, 0xC4, &dht);
    segment(&mut out, 0xDA, &[3, 1, 0x00, 2, 0x11, 3, 0x11, 0, 63, 0]);

    let (dcl, acl) = (
        huffman(&DC_LUMA_BITS, &DC_VALS),
        huffman(&AC_LUMA_BITS, &AC_LUMA_VALS),
    );
    let (dcc, acc) = (
        huffman(&DC_CHROMA_BITS, &DC_VALS),
        huffman(&AC_CHROMA_BITS, &AC_CHROMA_VALS),
    );
    let [y, cb, cr] = planes(r);
    let (w, h) = (r.width as usize, r.height as usize);
    // A sample past the edge repeats the edge's (A.2.4 leaves the padding to the encoder).
    let at = |plane: &[i32], x: usize, y: usize| plane[y.min(h - 1) * w + x.min(w - 1)];
    let mut bits = Bits {
        out: Vec::new(),
        acc: 0,
        n: 0,
    };
    let mut last = [0i32; 3];
    let mut samples = [0i32; 64];
    for my in (0..h).step_by(16) {
        for mx in (0..w).step_by(16) {
            for (bx, by) in [(0, 0), (8, 0), (0, 8), (8, 8)] {
                for (i, s) in samples.iter_mut().enumerate() {
                    *s = at(&y, mx + bx + i % 8, my + by + i / 8) - 128;
                }
                block(
                    &mut bits,
                    &quantized(&samples, &lq),
                    &mut last[0],
                    &dcl,
                    &acl,
                );
            }
            for (k, plane) in [&cb, &cr].into_iter().enumerate() {
                for (i, s) in samples.iter_mut().enumerate() {
                    let (x, yy) = (mx + 2 * (i % 8), my + 2 * (i / 8));
                    let sum = at(plane, x, yy)
                        + at(plane, x + 1, yy)
                        + at(plane, x, yy + 1)
                        + at(plane, x + 1, yy + 1);
                    *s = div_round(sum, 4) - 128;
                }
                block(
                    &mut bits,
                    &quantized(&samples, &cq),
                    &mut last[k + 1],
                    &dcc,
                    &acc,
                );
            }
        }
    }
    bits.flush();
    out.extend_from_slice(&bits.out);
    out.extend_from_slice(&[0xFF, 0xD9]);
    Some(out)
}
