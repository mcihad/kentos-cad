//! One length unit in another, exactly, and every length of a drawing's
//! objects and block definitions put in it (docs/adr/0165 §2, docs/adr/0256
//! §1). Geometry is in metres; a local project's drawing unit is where the
//! user meets the numbers. A scale is a ratio of whole numbers (`mul ÷
//! div`), each exact in a float64: a millimetre is ÷1000, an inch ×254
//! ÷10000, as a value typed in a local project's unit is turned into metres.
//!
//! What a scale puts in the new unit: coordinates, lengths, radii, the
//! heights and sizes of texts, dimensions, leaders and tables, elevations,
//! a hatch's spacing and its pattern's metres per unit, a picture's and a
//! raster's frame, a curved text's curve, a paragraph's box, block
//! definitions with their attribute definitions. What it leaves: angles,
//! ratios (bulges, a dimension's and a leader's sizes, which are times
//! their height), an insert's own scale (its definition is scaled with the
//! drawing), paper sizes (pen widths), a route's measures (M, the route's
//! own unit) and a point cloud's points, which are in its files.

use crate::{
    AreaPart, AttributeDefinition, BlockDefinition, Bounds, DrawingUnit, Entity, HatchPatternType,
    RingGeometry, Vec2,
};

/// What every number of the command catalog's schemas is in (docs/adr/0256
/// §3): its `x-unit` is one of these, on the number or on the field holding
/// it (a point's `x`, `y` take the unit of the field that is the point).
/// Directions are counter-clockwise from the plane's east (x) axis unless a
/// field says otherwise.
pub const UNITS: &[(&str, &str)] = &[
    (
        "length",
        "Projenin düzleminde uzunluk ya da koordinat: metre, coğrafi sistemde derece (units.length).",
    ),
    (
        "area",
        "Projenin düzleminde alan: m², coğrafi sistemde derece² (units.area).",
    ),
    ("elevation", "Düşey metre: kot, z, yükseklik."),
    ("volume", "Hacim: m³ (alan × düşey metre)."),
    (
        "volume-m",
        "Taşıma momenti: m³·m (hacim × taşıma uzaklığı).",
    ),
    ("discharge", "Debi: m³/s."),
    ("velocity", "Hız: m/s."),
    ("rainfall", "Yağış şiddeti: mm/sa."),
    (
        "area-per-person",
        "Bir kişiye düşen alan: m²/kişi (imar planının donatı standartları, kişi başına yeşil alan).",
    ),
    (
        "density",
        "Nüfus yoğunluğu: kişi/ha (imar planının net ve brüt yoğunluğu).",
    ),
    ("money", "Para: tanımın para biriminde."),
    (
        "money/volume",
        "Birim fiyat: para / m³, tanımın para biriminde.",
    ),
    (
        "money/volume-km",
        "Taşıma birim fiyatı: para / (m³·km), tanımın para biriminde.",
    ),
    (
        "m",
        "Her sistemde metre: izdüşümün parametreleri, ölçme doğrulukları.",
    ),
    ("measure", "Rotanın ölçüsü (M), rotanın kendi biriminde."),
    (
        "constraint",
        "Ölçü kısıtının değeri: uzunlukta metre, açıda radyan.",
    ),
    (
        "parameter",
        "Kısıt parametresinin kendi biriminde: uzunluk çizim biriminde, açı projenin açı biriminde, sayı birimsiz.",
    ),
    (
        "paper-mm",
        "Kâğıtta milimetre: kalınlık, kâğıttaki yazı yüksekliği, pafta boyları.",
    ),
    ("paper-um", "Kâğıtta mikrometre; 1000 µm = 1 mm."),
    (
        "symbol-size",
        "Yerleştirilen sembolün boyu: yanındaki unit paper ise kâğıtta milimetre (çizim ölçeğiyle yere çevrilir), world ise metre.",
    ),
    (
        "mdeg",
        "Derecenin binde biri; kâğıtta saat yönünde pozitif.",
    ),
    ("dpi", "Bir inçteki piksel sayısı."),
    (
        "frame-millionths",
        "Öğe çerçevesinin milyonda biri; çerçeve boyuyla ölçeklenir.",
    ),
    ("px", "Ekranda mantıksal piksel."),
    (
        "deg",
        "Derece; yön ise doğudan saat yönünün tersine (alanın açıklaması başkasını söylemiyorsa).",
    ),
    (
        "rad",
        "Radyan; yön ise doğudan saat yönünün tersine (alanın açıklaması başkasını söylemiyorsa).",
    ),
    ("azimuth-deg", "Kuzeyden saat yönünde derece."),
    (
        "survey-angle",
        "Ölçme açısı girdinin unit'inde, yoksa projenin açı biriminde (grad ya da derece); saat yönünde.",
    ),
    (
        "1",
        "Birimsiz sayı: çarpan, oran, büküm, saydamlık (0–1), ağırlık, öncelik, katsayı.",
    ),
    ("percent", "Yüzde (0–100)."),
    (
        "station-grade",
        "Km (m) ve o km'deki eğim oranı çifti: dever çizelgesinin kırık noktaları.",
    ),
    (
        "grade",
        "Eğim oranı: düşey bölü yatay, birimsiz; 0,02 %2'dir. Boyuna eğim, enine eğim ve dever bununla yazılır, ekranda yüzdeye açıkça çevrilir.",
    ),
    ("ppm", "Milyonda bir."),
    (
        "pattern",
        "Tarama deseninin tanımının birimi; taramanın ölçeğiyle çarpılınca metre.",
    ),
    ("count", "Adet."),
    ("index", "0'dan başlayan sıra."),
    ("id", "Çizimdeki yuva numarası (kalıcı kimlik değil)."),
    (
        "insunits",
        "DXF'in $INSUNITS birim kodu: 1 inç, 2 fit, 4 mm, 5 cm, 6 m, 21 ABD ölçme fiti …; 0 birimsiz.",
    ),
    (
        "epsg",
        "Koordinat sisteminin EPSG kodu; 0: yok (yerel proje).",
    ),
    ("scale", "Ölçeğin paydası: 1:N'nin N'si."),
    ("zoom", "Karo düzeyi."),
    ("bytes", "Bayt."),
    ("version", "Sürüm numarası."),
    (
        "value",
        "Verinin kendi birimi: rasterin değeri, kuralın eşiği, alanın değeri.",
    ),
    ("km/h", "Kilometre bölü saat."),
    ("t/m3", "Yoğunluk: ton bölü metreküp."),
    (
        "m2/s",
        "Metre başına debi: m³/s bölü metre, birim genişlikten geçen su (yolu aşan suyun metresi).",
    ),
    ("m/s2", "Metre bölü saniye kare: ivme ve yavaşlama."),
    (
        "m/s3",
        "Metre bölü saniye küp: ivmenin değişme hızı (klotoidde konfor).",
    ),
    ("s", "Saniye."),
    (
        "m2",
        "Metre kare: bir konum kovaryansının ve varyansının birimi (σ²).",
    ),
    (
        "day-min",
        "Günün dakikası: 0 gece yarısı, 1440 ertesi gece yarısı (07:30 450'dir).",
    ),
    ("system", "Adı verilen koordinat sisteminin kendi birimi."),
    ("arcsec", "Yay saniyesi (″)."),
    (
        "year",
        "Ondalık yıl: koordinat epoku (2023.5 yılın ortası).",
    ),
    (
        "m/yr",
        "Yılda metre: bir noktanın hızı, yer merkezli X, Y, Z (TUSAGA-Aktif istasyonlarının yayımlanan hızları gibi).",
    ),
    (
        "size-unit",
        "Birimi yanındaki sizeUnit alanının söylediği: piksel ya da projenin uzunluğu.",
    ),
    (
        "px/length",
        "Görünümün ölçeği: ekran pikseli bölü projenin uzunluk birimi (px/m).",
    ),
    ("ms", "Milisaniye: bir işin süresi."),
    (
        "1/m",
        "Eğrilik: metrede dönüş (radyan bölü metre), 1/yarıçap; sola dönüş artı.",
    ),
    (
        "m/%",
        "Düşey kurbun K değeri: yatay metre bölü yüzde eğim farkı.",
    ),
    ("1/m2", "Yoğunluk: metrekare başına sayı (nokta bölü m²)."),
    ("t", "Ton: kütle (1000 kg)."),
    ("kg", "Kilogram: kütle."),
    ("kW", "Kilovat: güç."),
    ("kWh", "Kilovatsaat: iş ve enerji."),
    ("min", "Dakika."),
    ("h", "Saat."),
    ("L", "Litre: yakıt."),
    (
        "L/kWh",
        "Litre bölü kilovatsaat: motorun özgül yakıt tüketimi.",
    ),
    ("L/h", "Litre bölü saat: rölantide yakıt."),
    ("kg/L", "Kilogram bölü litre: yakıtın litresinin salımı."),
    ("volume/h", "Saatte hacim: üretim."),
    (
        "W/m2K",
        "Isıl geçirgenlik: watt bölü metrekare kelvin (TS 825'in U değeri).",
    ),
];

/// Whether `unit` is one of [`UNITS`].
pub fn is_unit(unit: &str) -> bool {
    UNITS.iter().any(|(u, _)| *u == unit)
}

/// The unit a DXF's `$INSUNITS` code names, in metres, and its name; none
/// for a drawing without units (0) and the codes DXF does not define.
/// The ratios are the definitions: an inch is 25.4 mm, a US survey foot
/// 1200/3937 m (docs/adr/0165 §2, docs/adr/0257 §1).
pub fn insunits(code: i64) -> Option<(Scale, &'static str)> {
    let s = |mul: f64, div: f64| Scale { mul, div };
    Some(match code {
        1 => (s(254.0, 10_000.0), "inç"),
        2 => (s(3048.0, 10_000.0), "fit"),
        3 => (s(1_609_344.0, 1000.0), "mil"),
        4 => (s(1.0, 1000.0), "milimetre"),
        5 => (s(1.0, 100.0), "santimetre"),
        6 => (Scale::ONE, "metre"),
        7 => (s(1000.0, 1.0), "kilometre"),
        8 => (s(254.0, 1e10), "mikroinç"),
        9 => (s(254.0, 1e7), "binde bir inç"),
        10 => (s(9144.0, 10_000.0), "yarda"),
        11 => (s(1.0, 1e10), "angstrom"),
        12 => (s(1.0, 1e9), "nanometre"),
        13 => (s(1.0, 1e6), "mikrometre"),
        14 => (s(1.0, 10.0), "desimetre"),
        15 => (s(10.0, 1.0), "dekametre"),
        16 => (s(100.0, 1.0), "hektometre"),
        17 => (s(1e9, 1.0), "gigametre"),
        18 => (s(149_597_870_700.0, 1.0), "astronomik birim"),
        19 => (s(9_460_730_472_580_800.0, 1.0), "ışık yılı"),
        // 648 000 / π astronomical units, as the float64 nearest to it.
        20 => (s(3.085_677_581_491_367e16, 1.0), "parsek"),
        21 => (s(1200.0, 3937.0), "ABD ölçme fiti"),
        22 => (s(100.0, 3937.0), "ABD ölçme inci"),
        23 => (s(3600.0, 3937.0), "ABD ölçme yardası"),
        24 => (s(6_336_000.0, 3937.0), "ABD ölçme mili"),
        _ => return None,
    })
}

/// The greatest common divisor.
fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// `value × mul ÷ div`: one length unit in another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub mul: f64,
    pub div: f64,
}

impl Scale {
    pub const ONE: Scale = Scale { mul: 1.0, div: 1.0 };

    /// A local project's unit in metres: a value in `u` × this is metres.
    pub fn from_unit(u: DrawingUnit) -> Scale {
        let (mul, div) = u.metres();
        Scale { mul, div }
    }

    /// Metres in a local project's unit.
    pub fn to_unit(u: DrawingUnit) -> Scale {
        let (mul, div) = u.metres();
        Scale { mul: div, div: mul }
    }

    /// What keeps a drawing's numbers when its unit goes from `from` to
    /// `to` (docs/adr/0256 §1): the metres a number stood for in `from`
    /// become the metres it stands for in `to`. The units' ratio of whole
    /// numbers in lowest terms: ×1000 from mm to m, ÷10 from cm to mm,
    /// ×127 ÷5 from mm to in (docs/adr/0262 §1).
    pub fn keeping_numbers(from: DrawingUnit, to: DrawingUnit) -> Scale {
        let ((fm, fd), (tm, td)) = (from.metres(), to.metres());
        // Whole numbers below 2^53: exact in a float64, and in a u64.
        let (mul, div) = ((tm * fd) as u64, (td * fm) as u64);
        let g = gcd(mul, div).max(1);
        Scale {
            mul: (mul / g) as f64,
            div: (div / g) as f64,
        }
    }

    /// A value in the scale's unit.
    pub fn apply(self, v: f64) -> f64 {
        if self.mul == 1.0 {
            v / self.div
        } else if self.div == 1.0 {
            v * self.mul
        } else {
            v * self.mul / self.div
        }
    }

    /// The factor as one number (its rounding when neither part is 1).
    pub fn factor(self) -> f64 {
        self.mul / self.div
    }

    pub fn is_one(self) -> bool {
        self.mul == self.div
    }

    fn point(self, p: &mut Vec2) {
        p.x = self.apply(p.x);
        p.y = self.apply(p.y);
    }

    fn points(self, pts: &mut [Vec2]) {
        for p in pts {
            self.point(p);
        }
    }

    fn heights(self, zs: &mut Option<Vec<Option<f64>>>) {
        for z in zs.iter_mut().flatten().flatten() {
            *z = self.apply(*z);
        }
    }

    fn height(self, z: &mut Option<f64>) {
        if let Some(z) = z {
            *z = self.apply(*z);
        }
    }

    fn ring(self, r: &mut RingGeometry) {
        self.points(&mut r.pts);
        self.heights(&mut r.zs);
    }

    fn part(self, a: &mut AreaPart) {
        self.points(&mut a.pts);
        self.heights(&mut a.zs);
        for h in a.holes.iter_mut().flatten() {
            self.ring(h);
        }
    }
}

/// Every coordinate and length of `e` in the scale's unit: its heights too, a plane's Z and a curve's points' Zs
/// (docs/adr/9407 decision 27).
pub fn scale_entity(e: &mut Entity, s: Scale) {
    if let Some(z) = e.plane_z_mut() {
        s.height(z);
    }
    match e {
        Entity::Point(p) => {
            s.point(&mut p.p);
            s.height(&mut p.z);
            for part in p.parts.iter_mut().flatten() {
                s.point(&mut part.p);
                s.height(&mut part.z);
            }
        }
        Entity::Line(l) => {
            s.point(&mut l.a);
            s.point(&mut l.b);
            s.height(&mut l.za);
            s.height(&mut l.zb);
        }
        Entity::Polyline(p) | Entity::Polygon(p) => {
            s.points(&mut p.pts);
            s.heights(&mut p.zs);
            for h in p.holes.iter_mut().flatten() {
                s.ring(h);
            }
            for a in p.parts.iter_mut().flatten() {
                s.part(a);
            }
            // A polyline's widths are lengths in the drawing (docs/adr/0258 §2).
            for w in p.widths.iter_mut().flatten().flatten() {
                *w = s.apply(*w);
            }
        }
        Entity::Circle(c) => {
            s.point(&mut c.c);
            c.r = s.apply(c.r);
        }
        Entity::Arc(a) => {
            s.point(&mut a.c);
            a.r = s.apply(a.r);
        }
        Entity::Ellipse(el) => {
            s.point(&mut el.c);
            s.point(&mut el.major);
        }
        Entity::Spline(sp) => {
            s.points(&mut sp.pts);
            s.heights(&mut sp.zs);
        }
        // Knots and weights have no unit; fit points and the tolerance are lengths, tangents directions.
        Entity::Nurbs(n) => {
            s.points(&mut n.ctrl);
            s.heights(&mut n.zs);
            if let Some(f) = &mut n.fit {
                s.points(f);
            }
            s.heights(&mut n.fit_zs);
            if let Some(t) = &mut n.fit_tolerance {
                *t = s.apply(*t);
            }
        }
        Entity::Xline(c) | Entity::Ray(c) => s.point(&mut c.p),
        Entity::Text(t) => {
            s.point(&mut t.p);
            t.height = s.apply(t.height);
            if let Some(w) = &mut t.paragraph.box_width {
                *w = s.apply(*w);
            }
            if let Some(layout) = &mut t.paragraph.layout
                && let Some(columns) = &mut layout.columns
            {
                columns.height = s.apply(columns.height);
            }
            // The curve is in the text's own frame, metres (docs/adr/0196 §1).
            if let Some(path) = &mut t.path {
                s.points(&mut path.pts);
            }
        }
        Entity::Dimension(d) => {
            s.point(&mut d.a);
            s.point(&mut d.b);
            if let Some(c) = &mut d.c {
                s.point(c);
            }
            d.offset = s.apply(d.offset);
            d.height = s.apply(d.height);
            s.height(&mut d.za);
            s.height(&mut d.zb);
            if let Some(shift) = &mut d.text_shift {
                shift.along = s.apply(shift.along);
                shift.across = s.apply(shift.across);
            }
            scale_dimension_look(&mut d.look, s);
        }
        Entity::Hatch(h) => {
            s.points(&mut h.ring);
            for hole in h.holes.iter_mut().flatten() {
                s.points(hole);
            }
            // Only lines are apart by a length; the other kinds' spacing is 1 and unread.
            if matches!(
                h.pattern.kind,
                HatchPatternType::Lines | HatchPatternType::Cross
            ) {
                h.pattern.spacing = s.apply(h.pattern.spacing);
            }
            // A pattern's metres per unit of its definition: its definition stays.
            if let Some(scale) = &mut h.pattern.scale {
                *scale = s.apply(*scale);
            }
            if let Some(a) = &mut h.assoc {
                s.point(&mut a.seed);
            }
            // The exact boundary (docs/adr/0328 §1): its points, an ellipse's centre and axis, a curve's control
            // points; bulges, ratios, parameters, knots and weights have no length.
            for l in h.boundary.iter_mut().flatten() {
                s.points(&mut l.pts);
                for c in l.curves.iter_mut().flatten().flatten() {
                    match c {
                        crate::HatchCurve::Ellipse { c, major, .. } => {
                            s.point(c);
                            s.point(major);
                        }
                        crate::HatchCurve::Nurbs { ctrl, .. } => s.points(ctrl),
                    }
                }
            }
        }
        // Its definition is scaled with the drawing: its own scale stays.
        Entity::Insert(i) => s.point(&mut i.p),
        Entity::Leader(l) => {
            s.points(&mut l.pts);
            for arm in &mut l.arms {
                s.points(&mut arm.pts);
            }
            l.height = s.apply(l.height);
        }
        Entity::Table(t) => {
            s.point(&mut t.p);
            t.height = s.apply(t.height);
            for x in t.rows.iter_mut().chain(t.columns.iter_mut()) {
                *x = s.apply(*x);
            }
            if let Some(w) = &mut t.frame {
                *w = s.apply(*w);
            }
        }
        // Its clip is in its own fractions: unchanged (docs/adr/0192 §1).
        Entity::Image(i) => {
            s.point(&mut i.image.p);
            i.image.width = s.apply(i.image.width);
            i.image.height = s.apply(i.image.height);
        }
        // Its corner and its pixels' steps: every number of its affine is a length (docs/adr/0204 §2).
        Entity::Raster(r) => {
            for v in &mut r.raster.affine {
                *v = s.apply(*v);
            }
        }
        // Its path, width, offset, components' thicknesses and height are lengths (docs/adr/0339 §1).
        Entity::Wall(e) => {
            let w = &mut e.wall;
            s.points(&mut w.pts);
            w.width = s.apply(w.width);
            w.offset = s.apply(w.offset);
            for c in &mut w.components {
                if let Some(t) = &mut c.thickness {
                    *t = s.apply(*t);
                }
            }
            s.height(&mut w.height);
        }
        // Its place along its wall, width, frame, jambs and heights are lengths (docs/adr/0341 §1).
        Entity::Opening(e) => {
            let o = &mut e.opening;
            o.at = s.apply(o.at);
            o.width = s.apply(o.width);
            if let Some(f) = &mut o.frame {
                *f = s.apply(*f);
            }
            s.points(&mut o.place);
            s.height(&mut o.sill);
            s.height(&mut o.head);
        }
        // Its rings and seed are lengths, its height a height (docs/adr/0342 §1).
        Entity::Space(e) => {
            let f = &mut e.space;
            for part in &mut f.parts {
                s.points(&mut part.outer.pts);
                for h in &mut part.holes {
                    s.points(&mut h.pts);
                }
            }
            if let Some(p) = &mut f.seed {
                s.points(std::slice::from_mut(p));
            }
            s.height(&mut f.height);
        }
        // A mass's footprint is lengths, its height and bottom heights (docs/adr/8178).
        Entity::Mass(e) => {
            let f = &mut e.mass;
            for part in &mut f.parts {
                s.points(&mut part.outer.pts);
                for h in &mut part.holes {
                    s.points(&mut h.pts);
                }
            }
            let mut height = Some(f.height);
            s.height(&mut height);
            f.height = height.unwrap_or(f.height);
            let mut offset = Some(f.offset);
            s.height(&mut offset);
            f.offset = offset.unwrap_or(f.offset);
        }
        // A slab's outline and edge are lengths, its thickness and top heights (docs/adr/0722).
        Entity::Slab(e) => {
            let f = &mut e.slab;
            for part in &mut f.parts {
                s.points(&mut part.outer.pts);
                for h in &mut part.holes {
                    s.points(&mut h.pts);
                }
            }
            let mut thickness = Some(f.thickness);
            s.height(&mut thickness);
            f.thickness = thickness.unwrap_or(f.thickness);
            let mut offset = Some(f.offset);
            s.height(&mut offset);
            f.offset = offset.unwrap_or(f.offset);
            if let Some(edge) = &mut f.edge {
                edge.width = s.apply(edge.width);
                for r in &mut edge.runs {
                    s.points(&mut r.pts);
                }
            }
        }
        // Their paths and sizes are lengths, their rises and levels heights; a bubble is on paper (docs/adr/0343 §1).
        Entity::Grid(e) => s.points(&mut e.grid.pts),
        Entity::Column(e) => {
            let c = &mut e.column;
            s.point(&mut c.at);
            c.width = s.apply(c.width);
            if let Some(d) = &mut c.depth {
                *d = s.apply(*d);
            }
        }
        // Its axis and sizes are lengths, its top a height (docs/adr/8041 §1).
        Entity::Beam(e) => {
            let f = &mut e.beam;
            s.points(&mut f.pts);
            f.width = s.apply(f.width);
            f.height = s.apply(f.height);
            let mut offset = Some(f.offset);
            s.height(&mut offset);
            f.offset = offset.unwrap_or(f.offset);
        }
        // Its eaves are lengths, its offset a height, its slopes ratios (docs/adr/8044 §1).
        Entity::Roof(e) => {
            let f = &mut e.roof;
            s.points(&mut f.pts);
            let mut offset = Some(f.offset);
            s.height(&mut offset);
            f.offset = offset.unwrap_or(f.offset);
            f.thickness = f.thickness.map(|t| s.apply(t));
            f.overhang = f.overhang.map(|o| s.apply(o));
        }
        // Its line, height, top rail and gap are lengths, its offset a height (docs/adr/8045 §3).
        Entity::Railing(e) => {
            let f = &mut e.railing;
            s.points(&mut f.pts);
            f.height = s.apply(f.height);
            f.width = s.apply(f.width);
            f.gap = f.gap.map(|g| s.apply(g));
            let mut offset = Some(f.offset);
            s.height(&mut offset);
            f.offset = offset.unwrap_or(f.offset);
        }
        Entity::Stair(e) => {
            let f = &mut e.stair;
            s.points(&mut f.pts);
            f.width = s.apply(f.width);
            f.riser_height = s.apply(f.riser_height);
            f.tread = s.apply(f.tread);
            if let Some(l) = &mut f.landing {
                *l = s.apply(*l);
            }
        }
        Entity::Ramp(e) => {
            let f = &mut e.ramp;
            s.points(&mut f.pts);
            f.width = s.apply(f.width);
            f.rise = s.apply(f.rise);
            s.height(&mut f.base);
            if let Some(l) = &mut f.landing {
                *l = s.apply(*l);
            }
        }
        // Its place is a length, its words' height on paper (docs/adr/0344 §1).
        Entity::Tag(e) => {
            s.point(&mut e.tag.at);
            if let Some(a) = &mut e.tag.anchor {
                s.point(a);
            }
        }
        // Its points, radius and bubble are lengths, its words' height on paper (docs/adr/0345 §1).
        Entity::ViewMark(e) => {
            s.points(&mut e.mark.points);
            if let Some(a) = &mut e.mark.at {
                s.point(a);
            }
            s.height(&mut e.mark.radius);
        }
        // A cloud's points are in its files, which no unit scales (docs/adr/0207 §11).
        Entity::PointCloud(_) | Entity::Record(_) => {}
    }
    if let Some(Some(a)) = crate::annotative_field(e) {
        for entry in &mut a.scales {
            if let Some(p) = &mut entry.point {
                s.point(p);
            }
            s.height(&mut entry.offset);
            if let Some(shift) = &mut entry.text_shift {
                shift.along = s.apply(shift.along);
                shift.across = s.apply(shift.across);
            }
        }
    }
}

/// Model lengths in the value's formatting; arrow and gap ratios stay unchanged.
pub fn scale_dimension_look(look: &mut crate::DimensionLook, s: Scale) {
    if let Some(options) = &mut look.options {
        s.height(&mut options.round);
        if let Some(tolerance) = &mut options.tolerance {
            tolerance.upper = s.apply(tolerance.upper);
            s.height(&mut tolerance.lower);
        }
    }
}

/// Details in the referenced definition's coordinates, when that definition is scaled too.
/// Kept separate from `scale_entity`: scaling an individual parent block leaves its
/// referenced definitions unchanged, and must keep these coordinates unchanged as well.
pub fn scale_insert_details(i: &mut crate::InsertEntity, s: Scale) {
    for p in i.attribute_places.values_mut() {
        s.point(p);
    }
    if let Some(clip) = &mut i.clipping {
        s.points(&mut clip.boundary);
    }
}

/// A dynamic insert's stored values are in its definition's coordinates. Angles, flags and names stay.
pub fn scale_insert_parameters(i: &mut crate::InsertEntity, d: &crate::DynamicBlock, s: Scale) {
    for p in &d.parameters {
        if let Some(value) = i.parameters.get_mut(p.name()) {
            scale_parameter_value(value, p, s);
        }
    }
}

fn scale_parameter_value(value: &mut crate::ParamValue, p: &crate::BlockParameter, s: Scale) {
    match (p, value) {
        (crate::BlockParameter::Linear { .. }, crate::ParamValue::Number(v)) => *v = s.apply(*v),
        (_, crate::ParamValue::Point(p)) => s.point(p),
        _ => {}
    }
}

/// A block definition in the scale's unit: its base point, its objects and
/// its attribute definitions, so that an insert, scaled with them, places
/// the same drawing.
pub fn scale_block(b: &mut BlockDefinition, s: Scale) {
    s.point(&mut b.base);
    for e in &mut b.entities {
        scale_entity(e, s);
    }
    for a in &mut b.attributes {
        scale_attribute(a, s);
    }
}

/// Whole-drawing unit correction also scales dynamic definition coordinates and rules.
/// Expressions are conjugated by the application using its expression lexer.
pub fn scale_dynamic_block(b: &mut BlockDefinition, s: Scale) {
    if let Some(d) = &mut b.dynamic {
        use crate::{BlockAction as A, BlockParameter as P};
        let parameters = d.parameters.clone();
        for (name, value) in &mut d.type_values {
            if let Some(p) = parameters.iter().find(|p| p.name() == name) {
                scale_parameter_value(value, p, s);
            }
        }
        for p in &mut d.parameters {
            match p {
                P::Linear { from, to, rule, .. } | P::Polar { from, to, rule, .. } => {
                    s.point(from);
                    s.point(to);
                    s.height(&mut rule.min);
                    s.height(&mut rule.max);
                    s.height(&mut rule.step);
                    for value in &mut rule.list {
                        *value = s.apply(*value);
                    }
                }
                P::Angle { center, .. } => s.point(center),
                P::Point { at, .. } => s.point(at),
                P::Flip { a, b, .. } => {
                    s.point(a);
                    s.point(b);
                }
                P::Lookup { rows, .. } => {
                    for row in rows {
                        for (name, value) in &mut row.values {
                            if let Some(p) = parameters.iter().find(|p| p.name() == name) {
                                scale_parameter_value(value, p, s);
                            }
                        }
                    }
                }
                P::Visibility { .. } => {}
            }
        }
        for action in &mut d.actions {
            match action {
                A::Stretch { min, max, .. } => {
                    s.point(min);
                    s.point(max);
                }
                A::Array { spacing, .. } => *spacing = s.apply(*spacing),
                _ => {}
            }
        }
    }
}

fn scale_attribute(a: &mut AttributeDefinition, s: Scale) {
    s.point(&mut a.p);
    a.height = s.apply(a.height);
}

/// A box in the scale's unit.
pub fn scale_bounds(b: &mut Bounds, s: Scale) {
    b.min_x = s.apply(b.min_x);
    b.min_y = s.apply(b.min_y);
    b.max_x = s.apply(b.max_x);
    b.max_y = s.apply(b.max_y);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The factor keeping the numbers is one whole number each way, so a
    /// value goes there and back unchanged.
    /// Inches and feet keep the numbers by their ratio in lowest terms
    /// (docs/adr/0262 §1): an inch is 25.4 mm, a foot 12 inches.
    #[test]
    fn inches_and_feet_keep_the_numbers_by_their_ratio() {
        use DrawingUnit::{Ft, In, M, Mm};
        for (from, to, mul, div) in [
            (Mm, In, 127.0, 5.0),
            (In, Mm, 5.0, 127.0),
            (In, Ft, 12.0, 1.0),
            (Ft, M, 1250.0, 381.0),
        ] {
            let s = Scale::keeping_numbers(from, to);
            assert_eq!((s.mul, s.div), (mul, div), "{from:?} → {to:?}");
        }
        assert_eq!(Scale::from_unit(In).apply(10.0), 0.254);
        assert_eq!(Scale::from_unit(Ft).apply(1.0), 0.3048);
    }

    #[test]
    fn keeping_the_numbers_is_one_whole_factor() {
        use DrawingUnit::{Cm, M, Mm};
        let cases = [
            (Mm, M, 1000.0, 1.0),
            (M, Mm, 1.0, 1000.0),
            (Cm, Mm, 1.0, 10.0),
            (Mm, Cm, 10.0, 1.0),
            (Cm, M, 100.0, 1.0),
            (M, Cm, 1.0, 100.0),
            (M, M, 1.0, 1.0),
        ];
        for (from, to, mul, div) in cases {
            let s = Scale::keeping_numbers(from, to);
            assert_eq!((s.mul, s.div), (mul, div), "{from:?} → {to:?}");
            let back = Scale::keeping_numbers(to, from);
            for v in [0.1, 4.0, 1234.567, -0.003] {
                assert_eq!(back.apply(s.apply(v)), v, "{v} {from:?} → {to:?} → back");
            }
        }
        // The shown number stays: 4000 mm is 4 m of geometry; kept as 4000 m it is 4000 m.
        let g = Scale::from_unit(Mm).apply(4000.0);
        assert_eq!(g, 4.0);
        assert_eq!(Scale::keeping_numbers(Mm, M).apply(g), 4000.0);
    }
}
