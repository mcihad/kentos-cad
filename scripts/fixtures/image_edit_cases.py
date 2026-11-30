"""Writes fixtures/image/v1/edit-cases.json: kentos-image-edit's shared cases (docs/adr/0887), their pixels made here
without KentOS code: turning, mirroring and cropping by Pillow's own transposes and crop, a JPEG's EXIF orientation
made upright by Pillow's `ImageOps.exif_transpose`; brightness and contrast by the ADR's rule written out below.

- A source of 7 × 5 pixels, each channel telling where it is (one pixel half see-through).
- Each case: its edits in order (the JSON a command sends) and the pixels after them, or the words of its refusal.
- Each EXIF orientation 1–8: the pixels made upright.

Brightness and contrast (ADR 0887 §2): each colour channel `v` becomes
`128 + round((v - 128) * (100 + contrast) / 100) + round(brightness * 255 / 100)`, held to 0..255, halves rounded away
from zero; the alpha stays.

    python3 scripts/fixtures/image_edit_cases.py           # writes the file (needs Pillow)
    python3 scripts/fixtures/image_edit_cases.py --check   # compares it with the one on disk
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/image/v1/edit-cases.json"
W, H = 7, 5


def source():
    px = bytearray()
    for y in range(H):
        for x in range(W):
            alpha = 128 if (x, y) == (3, 2) else 255
            px += bytes([10 * x + 5, 20 * y + 3, (x * y * 37 + 11) % 256, alpha])
    return Image.frombytes("RGBA", (W, H), bytes(px))


def round_div(n, d):
    """n / d rounded to the nearest, halves away from zero."""
    return (n + d // 2) // d if n >= 0 else -((-n + d // 2) // d)


def adjusted(img, brightness, contrast):
    lift = round_div(brightness * 255, 100)
    table = [max(0, min(255, 128 + round_div((v - 128) * (100 + contrast), 100) + lift)) for v in range(256)]
    data = bytearray(img.tobytes())
    for i in range(0, len(data), 4):
        for k in range(3):
            data[i + k] = table[data[i + k]]
    return Image.frombytes("RGBA", img.size, bytes(data))


TURN = {1: Image.Transpose.ROTATE_270, 2: Image.Transpose.ROTATE_180, 3: Image.Transpose.ROTATE_90}


def applied(img, edits):
    for e in edits:
        op = e["op"]
        if op == "turn":
            q = e["quarters"] % 4
            if q:
                img = img.transpose(TURN[q])
        elif op == "mirror":
            img = img.transpose(Image.Transpose.FLIP_LEFT_RIGHT if e["axis"] == "horizontal"
                                else Image.Transpose.FLIP_TOP_BOTTOM)
        elif op == "crop":
            img = img.crop((e["x"], e["y"], e["x"] + e["width"], e["y"] + e["height"]))
        elif op == "adjust":
            img = adjusted(img, e["brightness"], e["contrast"])
    return img


def pixels(img):
    return {"width": img.size[0], "height": img.size[1], "rgba": img.tobytes().hex()}


def turn(q):
    return {"op": "turn", "quarters": q}


def mirror(axis):
    return {"op": "mirror", "axis": axis}


def crop(x, y, w, h):
    return {"op": "crop", "x": x, "y": y, "width": w, "height": h}


def adjust(b, c):
    return {"op": "adjust", "brightness": b, "contrast": c}


CASES = [
    ("nothing", []),
    ("a quarter right", [turn(1)]),
    ("half a turn", [turn(2)]),
    ("three quarters right", [turn(3)]),
    ("a quarter left", [turn(-1)]),
    ("half a turn left", [turn(-2)]),
    ("three quarters left", [turn(-3)]),
    ("mirrored left to right", [mirror("horizontal")]),
    ("mirrored top to bottom", [mirror("vertical")]),
    ("a crop inside", [crop(1, 1, 4, 3)]),
    ("a crop of one pixel at the last corner", [crop(6, 4, 1, 1)]),
    ("a crop of the whole", [crop(0, 0, W, H)]),
    ("brighter", [adjust(30, 0)]),
    ("darker", [adjust(-45, 0)]),
    ("more contrast", [adjust(0, 60)]),
    ("less contrast and brighter", [adjust(15, -70)]),
    ("the most of both", [adjust(100, 100)]),
    ("the least of both", [adjust(-100, -100)]),
    ("turned, then cropped in the turned pixels", [turn(1), crop(0, 2, 5, 3)]),
    ("cropped, then turned left", [crop(2, 0, 5, 4), turn(-1)]),
    ("mirrored, turned and brightened", [mirror("vertical"), turn(1), adjust(20, 10)]),
    ("four quarters back where it was", [turn(1), turn(1), turn(1), turn(1)]),
    ("both mirrors are half a turn", [mirror("horizontal"), mirror("vertical")]),
]

REFUSED = [
    ("a crop past the right edge", [crop(4, 0, 4, 2)], "fotoğrafın içinde değil"),
    ("a crop of no width", [crop(1, 1, 0, 2)], "fotoğrafın içinde değil"),
    ("a crop past the turned photo's bottom", [turn(1), crop(0, 0, 5, 8)], "2. düzenleme"),
    ("a turn of four quarters at once", [turn(4)], "-3 ile 3"),
    ("a brightness past 100", [adjust(101, 0)], "-100 ile 100"),
    ("a contrast below -100", [adjust(0, -101)], "-100 ile 100"),
]


def orientations(img):
    out = []
    for n in range(1, 9):
        tagged = img.copy()
        tagged.getexif()[0x0112] = n
        out.append({"orientation": n, **pixels(ImageOps.exif_transpose(tagged))})
    return out


def build():
    src = source()
    return {
        "format": "kentos.image-edit-cases/1",
        "source": pixels(src),
        "cases": [{"name": n, "edits": e, "expected": pixels(applied(src, e))} for n, e in CASES],
        "refused": [{"name": n, "edits": e, "says": s} for n, e, s in REFUSED],
        "orientations": orientations(src),
    }


def main():
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv:
        if OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUT} eski: python3 scripts/fixtures/image_edit_cases.py ile yeniden yazın")
        print(f"{OUT.relative_to(ROOT)} güncel")
        return
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print(f"{OUT.relative_to(ROOT)}: {len(CASES)} düzenleme, {len(REFUSED)} ret, 8 yön")


if __name__ == "__main__":
    main()
