//! A JPEG's EXIF (TIFF bytes in its APP1 segment, CIPA DC-008): its orientation read, and the copy written back with
//! an edited photo made true for the new pixels: the orientation upright (1), the pixel size the new one, the second
//! image (the embedded thumbnail, which still shows the photo as it was) no longer linked. Everything else stays
//! byte for byte: the capture time, the place, the camera. A TIFF that cannot be walked safely is not written back.

/// The TIFF bytes of `jpeg`'s EXIF segment, when it has one before its first scan.
pub(crate) fn app1(jpeg: &[u8]) -> Option<&[u8]> {
    let mut i = 2;
    while i + 4 <= jpeg.len() {
        if jpeg[i] != 0xFF {
            return None;
        }
        let marker = jpeg[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        // The scan or the end: no APP segment after them.
        if marker == 0xDA || marker == 0xD9 {
            return None;
        }
        let len = usize::from(u16::from_be_bytes([jpeg[i + 2], jpeg[i + 3]]));
        if len < 2 || i + 2 + len > jpeg.len() {
            return None;
        }
        let payload = &jpeg[i + 4..i + 2 + len];
        if marker == 0xE1 && payload.starts_with(b"Exif\0\0") {
            return Some(&payload[6..]);
        }
        i += 2 + len;
    }
    None
}

/// A TIFF's byte order.
#[derive(Clone, Copy)]
struct Order {
    little: bool,
}

impl Order {
    fn of(tiff: &[u8]) -> Option<Order> {
        match tiff.get(..4)? {
            [b'I', b'I', 42, 0] => Some(Order { little: true }),
            [b'M', b'M', 0, 42] => Some(Order { little: false }),
            _ => None,
        }
    }

    fn u16(self, b: &[u8], at: usize) -> Option<u16> {
        let s: [u8; 2] = b.get(at..at + 2)?.try_into().ok()?;
        Some(if self.little {
            u16::from_le_bytes(s)
        } else {
            u16::from_be_bytes(s)
        })
    }

    fn u32(self, b: &[u8], at: usize) -> Option<u32> {
        let s: [u8; 4] = b.get(at..at + 4)?.try_into().ok()?;
        Some(if self.little {
            u32::from_le_bytes(s)
        } else {
            u32::from_be_bytes(s)
        })
    }

    fn put_u16(self, b: &mut [u8], at: usize, v: u16) -> Option<()> {
        let s = b.get_mut(at..at + 2)?;
        s.copy_from_slice(&if self.little {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        });
        Some(())
    }

    fn put_u32(self, b: &mut [u8], at: usize, v: u32) -> Option<()> {
        let s = b.get_mut(at..at + 4)?;
        s.copy_from_slice(&if self.little {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        });
        Some(())
    }
}

/// An IFD's entries (each its tag, type and where its 12 bytes start) and where the next IFD's offset is.
type Entries = (Vec<(u16, u16, usize)>, usize);

/// An IFD's entries: each its tag, type and where its 12 bytes start; and where the next IFD's offset is.
fn entries(tiff: &[u8], o: Order, at: usize) -> Option<Entries> {
    let n = usize::from(o.u16(tiff, at)?);
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let e = at + 2 + k * 12;
        out.push((o.u16(tiff, e)?, o.u16(tiff, e + 2)?, e));
    }
    let next = at + 2 + n * 12;
    tiff.get(next..next + 4)?;
    Some((out, next))
}

const ORIENTATION: u16 = 0x0112;
const EXIF_IFD: u16 = 0x8769;
const PIXEL_X: u16 = 0xA002;
const PIXEL_Y: u16 = 0xA003;
const SHORT: u16 = 3;
const LONG: u16 = 4;

/// The orientation a TIFF says (1 when it says none, or not readably).
pub(crate) fn orientation(tiff: &[u8]) -> u16 {
    (|| {
        let o = Order::of(tiff)?;
        let ifd0 = o.u32(tiff, 4)? as usize;
        let (list, _) = entries(tiff, o, ifd0)?;
        let (_, kind, e) = list.into_iter().find(|(t, _, _)| *t == ORIENTATION)?;
        (kind == SHORT).then(|| o.u16(tiff, e + 8)).flatten()
    })()
    .filter(|v| (1..=8).contains(v))
    .unwrap_or(1)
}

/// The TIFF made true for an edited photo `width` × `height` (see the module); none when it cannot be walked safely.
pub(crate) fn upright(tiff: &[u8], width: u32, height: u32) -> Option<Vec<u8>> {
    let o = Order::of(tiff)?;
    let mut out = tiff.to_vec();
    let ifd0 = o.u32(tiff, 4)? as usize;
    let (list, next) = entries(tiff, o, ifd0)?;
    // The thumbnail's IFD unlinked.
    o.put_u32(&mut out, next, 0)?;
    for (tag, kind, e) in list {
        match tag {
            ORIENTATION if kind == SHORT => o.put_u16(&mut out, e + 8, 1)?,
            EXIF_IFD if kind == LONG => {
                let at = o.u32(tiff, e + 8)? as usize;
                let (exif, _) = entries(tiff, o, at)?;
                for (tag, kind, e) in exif {
                    let value = match tag {
                        PIXEL_X => width,
                        PIXEL_Y => height,
                        _ => continue,
                    };
                    match (kind, u16::try_from(value)) {
                        (SHORT, Ok(v)) => {
                            o.put_u16(&mut out, e + 8, v)?;
                            o.put_u16(&mut out, e + 10, 0)?;
                        }
                        // A SHORT too small for the new size becomes a LONG in its place.
                        (SHORT | LONG, _) => {
                            o.put_u16(&mut out, e + 2, LONG)?;
                            o.put_u32(&mut out, e + 8, value)?;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    Some(out)
}
