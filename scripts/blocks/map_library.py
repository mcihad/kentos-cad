#!/usr/bin/env python3
"""KentOS's map sign blocks (docs/adr/9386): the point signs a large-scale map is drawn with (poles, manholes, valves,
trees, control points, boundary stones), as blocks, from the sizes of the Büyük Ölçekli Harita ve Harita Bilgileri
Üretim Yönetmeliği's Ek-3 (RG 26.06.2018/30460 Mük.). The sizes are the ones KentOS's BÖHHBÜY style library read from
the Gazette's scans (scripts/style/bohhbuy_library.py, docs/adr/9120): each block is that sign's 1/500–1/2000 drawing.

    python3 scripts/blocks/map_library.py           # writes catalog/v1/blocks/kentos-harita.kblok
    python3 scripts/blocks/map_library.py --check   # writes nothing; compares

Every block is drawn at its size on paper, in metres (2 mm is 0.002): Blok ekle's Boyut kâğıtta multiplies it by the
drawing scale (1:1000 makes a 1 mm circle 1 m) and Ölçekli keeps it that size on paper when the scale changes. Pens are
the sign's (0.2 mm, 0.16 mm, 0.4 mm), paper millimetres that do not grow with the block. A filled dot is a closed
polyline of two half circles as wide as its radius. The point of the sign is the block's base, as the style library's
sign: a pole's place is its small circle, a valve's its circle.
"""
import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "catalog" / "v1" / "blocks" / "kentos-harita.kblok"
MM = 0.001
SOURCE = "BÖHHBÜY Ek-3"
PAPER = "Kâğıt ölçüsündedir: Boyut kâğıtta ile çizim ölçeğinde konur, Ölçekli açıkken ölçek değişince kâğıttaki boyunu korur."


def P(x, y):
    """A point `x`, `y` millimetres on paper, in the block's metres."""
    return {"x": round(x * MM, 9), "y": round(y * MM, 9)}


class Sign:
    def __init__(self, number, name, category, tags, measures):
        self.data = {"id": f"0192f5b1-0000-7000-8000-{int(number):012d}", "name": name, "base": P(0, 0),
                     "entities": [], "description": f"{SOURCE} {number}: {measures} {PAPER}", "units": "m",
                     "card": {"category": category, "tags": tags, "version": 1}}
        BLOCKS.append(self)

    def add(self, kind, pen, **fields):
        e = {"kind": kind, "id": len(self.data["entities"]) + 1, "layerId": "", "attrs": {}}
        if pen is not None:
            e["lineWeight"] = pen
        e.update(fields)
        self.data["entities"].append(e)
        return self

    def seg(self, x0, y0, x1, y1, pen=0.2):
        return self.add("line", pen, a=P(x0, y0), b=P(x1, y1))

    def path(self, pts, pen=0.2, closed=False):
        fields = {"pts": [P(*p) for p in pts]}
        if closed:
            fields["closed"] = True
        return self.add("polyline", pen, **fields)

    def ring(self, d, pen=0.2, x=0.0, y=0.0):
        return self.add("circle", pen, c=P(x, y), r=round(d / 2 * MM, 9))

    def dot(self, d=0.3, x=0.0, y=0.0):
        """A filled dot `d` mm across: two half circles about its middle, as wide as its radius."""
        q = d / 4
        return self.add("polyline", None, pts=[P(x - q, y), P(x + q, y)], bulges=[1.0, 1.0], closed=True,
                        widths=[[round(d / 2 * MM, 9)] * 2] * 2)

    def square(self, side, pen=0.2, turn=0.0):
        h = side / 2
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        pts = [(x * c - y * s, x * s + y * c) for x, y in ((-h, -h), (h, -h), (h, h), (-h, h))]
        return self.path(pts, pen, closed=True)

    def half(self, d, pen=0.2, down=False, y=0.0):
        """A half circle `d` mm across standing on its diameter at height `y` (hanging from it when `down`)."""
        r = d / 2
        a0, a1 = (math.pi, 2 * math.pi) if down else (0.0, math.pi)
        self.add("arc", pen, c=P(0, y), r=round(r * MM, 9), a0=a0, a1=a1)
        return self.seg(-r, y, r, y, pen)

    def label(self, tag, prompt, size, x, y, align):
        """An attribute written `size` mm high, its `align` point at (`x`, `y`)."""
        self.data.setdefault("attributes", []).append(
            {"tag": tag, "prompt": prompt, "p": P(x, y), "height": round(size * MM, 9), "rotation": 0.0,
             "align": align})
        return self


BLOCKS: list[Sign] = []
POLES, UTILITY, TREES, CONTROL, BOUNDS = ("Harita/Direkler", "Harita/Altyapı", "Harita/Bitki örtüsü",
                                         "Harita/Kontrol noktaları", "Harita/Sınır ve yol taşları")


def pole_foot(s, d=1.0):
    return s.ring(d).dot(0.25)


# ── Poles (2001–2003, 2030, 0825): a small circle where the pole stands, the stem up from it ──
pole_foot(Sign("2001", "Telefon direği", POLES, ["direk", "telefon"],
               "1 mm çaplı daire (direğin yeri), 5 mm sap, ucuna yakın eğik kısa çizgi; 0,2 mm.")) \
    .seg(0, 0.5, 0, 5.5).seg(-0.5, 4.2, 0.5, 5.0)
pole_foot(Sign("2002", "Elektrik direği", POLES, ["direk", "elektrik"],
               "1 mm çaplı daire, 5 mm sap, ucunda 2 mm kol ve kolun ucunda küçük üçgen (izolatör); 0,2 mm.")) \
    .seg(0, 0.5, 0, 5.5).seg(0, 5.5, 2, 5.5).seg(2, 5.5, 2, 5.1).path([(1.7, 5.1), (2.3, 5.1), (2, 4.6)], closed=True)
pole_foot(Sign("2003", "Cadde ve sokak lambası", POLES, ["lamba", "aydınlatma", "direk"],
               "1 mm çaplı daire, 5 mm sap, ucunda 2 mm çaplı yarım daire (lamba); 0,2 mm.")) \
    .seg(0, 0.5, 0, 5.5).half(2, down=True, y=6.5)
pole_foot(Sign("2030", "Bayrak direği", POLES, ["bayrak", "direk"],
               "1,5 mm çaplı daire, yanından 4 mm direk; 0,2 mm."), 1.5).seg(0.75, 0, 0.75, 4)
Sign("0825", "Pilon", POLES, ["pilon", "enerji", "direk"],
     "4 × 4 mm kare, köşeden köşeye çarpı; 0,16 mm. Tabanı 1 m²'den büyük enerji direkleri.") \
    .square(4, 0.16).seg(-2, -2, 2, 2, 0.16).seg(-2, 2, 2, -2, 0.16)

# ── Utilities (2027, 0621, 0827, 2036) ──
Sign("2027", "Rögar kapağı", UTILITY, ["rögar", "kanalizasyon", "menhol"], "2 mm çaplı, içi artılı daire; 0,2 mm.") \
    .ring(2).seg(-1, 0, 1, 0).seg(0, -1, 0, 1)
Sign("0621", "Havalandırma bacası", UTILITY, ["baca", "havalandırma", "kanalizasyon"],
     "2 × 2 mm kare, ortasında nokta; 0,2 mm. Toprak altı su yolları ve kanalizasyonun bacası.").square(2).dot(0.3)
Sign("0827", "Vana", UTILITY, ["vana", "su", "doğal gaz"],
     "3 mm çaplı, içi çarpılı daire, altında 3 mm sap; 0,16 mm. Vananın cinsi altına 1,6 mm yazılır.") \
    .ring(3, 0.16).seg(-1.0607, -1.0607, 1.0607, 1.0607, 0.16).seg(-1.0607, 1.0607, 1.0607, -1.0607, 0.16) \
    .seg(0, -1.5, 0, -4.5, 0.16).label("CİNS", "Vananın cinsi", 1.6, 0, -5.6, "middleCenter")
Sign("2036", "Yangın vanası", UTILITY, ["yangın", "vana", "hidrant", "yangın musluğu"],
     "4 mm sap ve 2 mm iki kol (Y); 0,2 mm.") \
    .seg(0, -2.7, 0, 1.3).seg(0, 1.3, -1.41, 2.71).seg(0, 1.3, 1.41, 2.71)

# ── Trees (1424, 1422) ──
Sign("1424", "Tek ağaç", TREES, ["ağaç", "tek", "yapraklı"], "1,5 mm çaplı daire, altından sağa 1,5 mm kuyruk; 0,2 mm.") \
    .ring(1.5).seg(0, -0.75, 1.5, -0.75)
Sign("1422", "Büyük münferit ağaç (iğne yapraklı)", TREES, ["ağaç", "iğne yapraklı", "münferit", "çam"],
     "7 mm gövde, üstünde üst üste iki ok ucu, ayağında ağacın yerini gösteren küçük daire; 0,2 mm.") \
    .seg(0, 0, 0, 7).path([(-0.8, 5.6), (0, 7), (0.8, 5.6)]).path([(-1, 3.2), (0, 5), (1, 3.2)]).ring(0.4)

# ── Control points (2401–2405) with their number above and height below (2601–2605: 2 mm and 1,5 mm) ──
NUMBER = "numarası 2 mm, kotu 1,5 mm yazılır."
NO, KOT = ("NO", "Noktanın numarası", 2), ("KOT", "Noktanın kotu", 1.5)


def numbered(s, above, below):
    return s.label(*NO, 0, above, "middleCenter").label(*KOT, 0, below, "middleCenter")


h = 3.0
numbered(Sign("2401", "Nirengi noktası", CONTROL, ["nirengi", "kontrol noktası"],
              f"3 mm yüksek eşkenar üçgen, ortasında nokta; 0,2 mm. Üstüne numarası, altına kotu: {NUMBER}")
         .path([(0, 2 * h / 3), (h / math.sqrt(3), -h / 3), (-h / math.sqrt(3), -h / 3)], closed=True).dot(0.3), 3.6, -2.3)
numbered(Sign("2402", "Poligon noktası", CONTROL, ["poligon", "kontrol noktası"],
              f"2,5 mm çaplı daire, ortasında nokta; 0,2 mm. Üstüne numarası, altına kotu: {NUMBER}")
         .ring(2.5).dot(0.3), 2.9, -2.5)
numbered(Sign("2403", "Yardımcı poligon noktası", CONTROL, ["poligon", "yardımcı", "kontrol noktası"],
              f"2 mm çaplı daire, ortasında nokta; 0,2 mm. Üstüne numarası, altına kotu: {NUMBER}")
         .ring(2).dot(0.3), 2.6, -2.3)
numbered(Sign("2404", "Nivelman noktası", CONTROL, ["nivelman", "röper", "kontrol noktası"],
              f"3 mm çaplı iç içe iki daire (içteki 1,6 mm), ortasında nokta; 0,2 mm. Üstüne numarası, altına kotu: "
              f"{NUMBER}").ring(3).ring(1.6).dot(0.3), 3.1, -2.8)
Sign("2405", "Duvar madeni röperi", CONTROL, ["röper", "duvar", "kontrol noktası"],
     f"3 mm çaplı yarım daire, içinde nokta; 0,2 mm; tabanı duvarın yüzüne oturur. Üstüne numarası, sağına kotu: "
     f"{NUMBER}").half(3).dot(0.3, 0, 0.4) \
    .label(*NO, 0, 2.8, "middleCenter").label(*KOT, 1.9, 0.6, "middleLeft")

# ── Boundary and road stones (2022, 2035) ──
Sign("2022", "Hudut taşı (devlet)", BOUNDS, ["hudut", "sınır taşı", "devlet"],
     "3 mm çaplı, ortasından çizgi geçen daire; 0,4 mm.").ring(3, 0.4).seg(-1.5, 0, 1.5, 0, 0.4)
Sign("2035", "Km taşı veya levhası", BOUNDS, ["kilometre", "taş", "levha", "yol"],
     "Kenarı 3 mm eşkenar dörtgen, ortasında nokta; 0,2 mm.").square(3, turn=45).dot(0.3)

LIBRARY = {"format": "kentos.blocks", "version": 5, "blocks": [b.data for b in BLOCKS]}
TEXT = json.dumps(LIBRARY, ensure_ascii=False, indent=1) + "\n"

# Every sign is a few millimetres on paper: none wider or taller than 1 cm, none drawn in metres by mistake.
for b in BLOCKS:
    for e in b.data["entities"]:
        for key in ("a", "b", "c"):
            if key in e:
                assert abs(e[key]["x"]) < 0.01 and abs(e[key]["y"]) < 0.01, (b.data["name"], e)
assert len({b.data["id"] for b in BLOCKS}) == len(BLOCKS)


def main():
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != TEXT:
            sys.exit("catalog/v1/blocks/kentos-harita.kblok güncel değil")
        print(f"harita işaret kitaplığı tutarlı: {len(BLOCKS)} blok")
        return
    OUT.write_text(TEXT, encoding="utf-8")
    print(f"harita işaret kitaplığı yazıldı: {len(BLOCKS)} blok")


main()
