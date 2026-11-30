#!/usr/bin/env python3
"""The shared cases of `cad.photos.edit` (docs/adr/0887 §4).

    python3 scripts/fixtures/photos_edit_cases.py           # writes the file (needs Pillow)
    python3 scripts/fixtures/photos_edit_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.photos.edit.json without KentOS code, from ADR 0887:

- the photo is read upright (a JPEG's EXIF orientation applied: Pillow's `ImageOps.exif_transpose`), the edits made in
  order (Pillow's transposes and crop; brightness and contrast by the ADR's integer rule, written out below), and the
  edited pixels' SHA-256 is that of their RGBA bytes; a PNG's pixels are exact, so the case says them; a JPEG's depend on
  the decoder, so its case says only its size;
- the edited copy is a library picture the attachment names, its name and note kept (its id is its bytes', which the
  encoder makes: `$any`); one undo step; the photo it was not changed;
- the refusals in the contract's order: the revision, the object, its layer, the attachment, the photo's bytes, the
  edits and the quality.

The photos are the repository's fixtures; `image/v1/yan.jpg` (8 × 4 pixels, EXIF orientation 6) and the embedded PNG are
made here.
"""
import base64
import hashlib
import io
import json
import os
import sys
from pathlib import Path

from PIL import Image, ImageOps

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.photos.edit.json"
SIDE = ROOT / "fixtures" / "image" / "v1" / "yan.jpg"
sys.path.insert(0, str(Path(__file__).resolve().parent))
os.environ["KENTOS_NO_MAIN"] = "1"
from assets_check_cases import fx, real  # noqa: E402

CHECK = "--check" in sys.argv[1:]
UID_MISSING = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4999"
CLOUD = "cloud:0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4777"
DRAWING = fx("image/v1/ekler.kcad")


# ── The photos ───────────────────────────────────────────────────────────

def facade():
    """The embedded photo: 6 × 4 pixels, each telling where it is, one half see-through."""
    px = bytearray()
    for y in range(4):
        for x in range(6):
            px += bytes([40 * x + 3, 60 * y + 7, (x * 31 + y * 17) % 256, 128 if (x, y) == (2, 1) else 255])
    return Image.frombytes("RGBA", (6, 4), bytes(px))


def png_bytes(img):
    buf = io.BytesIO()
    img.save(buf, "PNG")
    return buf.getvalue()


def side_photo():
    """yan.jpg: stored 8 × 4, EXIF orientation 6 (turn a quarter right to view): 4 × 8 upright."""
    if CHECK and SIDE.exists():
        return
    img = Image.new("RGB", (8, 4), (200, 120, 40))
    exif = Image.Exif()
    exif[0x0112] = 6
    SIDE.parent.mkdir(parents=True, exist_ok=True)
    img.save(SIDE, "JPEG", quality=90, exif=exif.tobytes())


side_photo()
FACADE = facade()
FACADE_PNG = png_bytes(FACADE)
FACADE_ITEM = {"kind": "asset", "id": "foto-cephe", "name": "Cephe", "path": ["Ekler"], "format": "png",
               "data": "data:image/png;base64," + base64.b64encode(FACADE_PNG).decode(), "width": 6, "height": 4}


# ── The edits, as the ADR says ───────────────────────────────────────────

def round_div(n, d):
    return (n + d // 2) // d if n >= 0 else -((-n + d // 2) // d)


def adjusted(img, b, c):
    lift = round_div(b * 255, 100)
    table = [max(0, min(255, 128 + round_div((v - 128) * (100 + c), 100) + lift)) for v in range(256)]
    data = bytearray(img.tobytes())
    for i in range(0, len(data), 4):
        for k in range(3):
            data[i + k] = table[data[i + k]]
    return Image.frombytes("RGBA", img.size, bytes(data))


TURN = {1: Image.Transpose.ROTATE_270, 2: Image.Transpose.ROTATE_180, 3: Image.Transpose.ROTATE_90}


def applied(img, edits):
    for e in edits:
        if e["op"] == "turn":
            q = e["quarters"] % 4
            img = img.transpose(TURN[q]) if q else img
        elif e["op"] == "mirror":
            img = img.transpose(Image.Transpose.FLIP_LEFT_RIGHT if e["axis"] == "horizontal"
                                else Image.Transpose.FLIP_TOP_BOTTOM)
        elif e["op"] == "crop":
            img = img.crop((e["x"], e["y"], e["x"] + e["width"], e["y"] + e["height"]))
        elif e["op"] == "adjust":
            img = adjusted(img, e["brightness"], e["contrast"])
    return img


def upright(path):
    img = Image.open(real(path))
    return ImageOps.exif_transpose(img).convert("RGBA")


def turn(q):
    return {"op": "turn", "quarters": q}


def mirror(a):
    return {"op": "mirror", "axis": a}


def crop(x, y, w, h):
    return {"op": "crop", "x": x, "y": y, "width": w, "height": h}


def adjust(b, c):
    return {"op": "adjust", "brightness": b, "contrast": c}


# ── The drawing ──────────────────────────────────────────────────────────

def layer(i, name, locked=False):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": locked, "expanded": True,
            "style": {"color": "fg", "lineType": "continuous", "lineWeight": 0.25}, "children": []}


ATTACHMENTS = [
    {"name": "Cephe", "asset": "foto-cephe", "note": "Kuzey cephesi"},
    {"name": "Konum fotoğrafı", "file": "../../exif/v1/konum.jpg"},
    {"name": "Yan çekilmiş", "file": "yan.jpg"},
    {"name": "Plan", "file": "../../attachments/v1/plan.pdf"},
    {"name": "Belediye", "url": "https://example.org/kayit"},
    {"name": "Saha", "asset": CLOUD},
    {"name": "Kayıp", "asset": "resim-0000000000000000"},
    {"name": "Yok", "file": "yok.jpg"},
    {"name": "Sahte", "file": "../../attachments/v1/sahte.jpg"},
]


def setup():
    square = [{"x": 500020.0, "y": 4400000.0}, {"x": 500030.0, "y": 4400000.0}, {"x": 500030.0, "y": 4400010.0},
              {"x": 500020.0, "y": 4400010.0}]
    return {"format": "kentos.document", "version": 1, "name": "Ekler",
            "settings": {"srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                         "plotScale": 1000, "workspace": "gis"},
            "origin": {"x": 500000.0, "y": 4400000.0},
            "layers": [layer("bina", "Bina"), layer("kilitli", "Kilitli", locked=True)], "activeLayer": "bina",
            "entities": [
                {"kind": "polygon", "id": 1, "layerId": "bina", "attrs": {}, "pts": square,
                 "attachments": ATTACHMENTS},
                {"kind": "point", "id": 2, "layerId": "kilitli", "attrs": {}, "p": {"x": 500040.0, "y": 4400005.0},
                 "attachments": [{"name": "Cephe", "asset": "foto-cephe"}]},
            ],
            "styles": {"items": [FACADE_ITEM], "categories": []}}


cases = []


def written(index, before):
    """The attachments after the photo at `index` was edited: embedded, its name and note kept."""
    out = [dict(a) for a in ATTACHMENTS]
    kept = {"name": before["name"], "asset": "$any"}
    if "note" in before:
        kept["note"] = before["note"]
    out[index] = kept
    return out


def done(name, index, edits, *, img, exact, fmt, extra=None, more_steps=()):
    """A case that edits: the answer, one undo step, the attachment embedded."""
    after = applied(img, edits)
    a = ATTACHMENTS[index]
    attachment = {"name": a["name"], "asset": "$any"}
    if "note" in a:
        attachment["note"] = a["note"]
    inp = {"uid": "$uidOf:1", "index": index, "edits": edits, "drawing": DRAWING, **(extra or {})}
    cases.append({"name": name, "steps": [
        {"op": "execute", "input": inp,
         "result": {"status": "completed", "output": {
             "uid": "$uidOf:1", "index": index, "attachment": attachment, "asset": "$any", "format": fmt,
             "width": after.size[0], "height": after.size[1], "size": "$any",
             "pixels": hashlib.sha256(after.tobytes()).hexdigest() if exact else "$any", "revision": "$current"},
             "warnings": []},
         "expect": {"canUndo": True, "revision": "changed", "fields": {"1": {"attachments": written(index, a)}}}},
        *more_steps,
    ]})


def refused(name, inp, code, message, path, status="failed", extra=None):
    error = {"code": code, "message": message, "path": path}
    if extra:
        error.update(extra)
    step = {"op": "execute", "input": inp, "result": {"status": status, "error": error}}
    if status == "failed":
        step["expect"] = {"canUndo": False, "revision": "same"}
    cases.append({"name": name, "steps": [step]})


def base(index=0, edits=None, **more):
    return {"uid": "$uidOf:1", "index": index, "edits": edits if edits is not None else [turn(1)], "drawing": DRAWING,
            **more}


# ── Edits ────────────────────────────────────────────────────────────────

PNG = dict(img=FACADE, exact=True, fmt="png")
done("gömülü PNG sağa döner: boyu yer değiştirir, pikseller birebir", 0, [turn(1)], **PNG)
done("gömülü PNG sola döner", 0, [turn(-1)], **PNG)
done("yarım tur", 0, [turn(2)], **PNG)
done("soldan sağa aynalanır", 0, [mirror("horizontal")], **PNG)
done("yukarıdan aşağıya aynalanır", 0, [mirror("vertical")], **PNG)
done("kırpılır: o adımdaki piksellerle", 0, [crop(1, 1, 4, 2)], **PNG)
done("parlaklık ve kontrast: saydamlık değişmez", 0, [adjust(25, 40)], **PNG)
done("döndürülür, döndürülmüş hâlinden kırpılır, koyulaştırılır", 0, [turn(1), crop(0, 1, 3, 4), adjust(-30, 0)],
     **PNG)
done("sıfır çeyrek: fotoğraf olduğu gibi yeniden saklanır", 0, [turn(0)], **PNG)
done("geri alınınca ek eski fotoğrafı gösterir", 0, [mirror("horizontal")], **PNG,
     more_steps=[{"op": "undo", "returns": "Fotoğrafı düzenle",
                  "expect": {"canRedo": True, "fields": {"1": {"attachments": ATTACHMENTS}}}}])
JPEG = dict(exact=False, fmt="jpeg")
done("bağlı JPEG çizimin klasöründen okunur, düzenlenen hâli gömülür; asıl dosya değişmez", 1, [turn(1)],
     img=upright(fx("exif/v1/konum.jpg")), **JPEG)
done("EXIF yönü 6 olan JPEG dik okunur", 2, [turn(0)], img=upright(fx("image/v1/yan.jpg")), **JPEG)
done("JPEG kalitesi verilebilir", 1, [crop(0, 0, 4, 3)], img=upright(fx("exif/v1/konum.jpg")), **JPEG,
     extra={"quality": 60})

# ── Plan writes nothing ──────────────────────────────────────────────────

after = applied(FACADE, [turn(1)])
cases.append({"name": "plan yazmadan söyler", "steps": [
    {"op": "plan", "input": base(),
     "result": {"status": "completed", "output": {
         "uid": "$uidOf:1", "index": 0, "attachment": {"name": "Cephe", "asset": "$any", "note": "Kuzey cephesi"},
         "asset": "$any", "format": "png", "width": after.size[0], "height": after.size[1], "size": "$any",
         "pixels": hashlib.sha256(after.tobytes()).hexdigest(), "revision": "$current"}, "warnings": []},
     "expect": {"canUndo": False, "revision": "same", "fields": {"1": {"attachments": ATTACHMENTS}}}}]})

# ── Refusals, in the contract's order ───────────────────────────────────

refused("sürüm sayı değil", base(expectedRevision="x"), "invalid_revision", "$any", "expectedRevision")
refused("sürüm eski", base(expectedRevision="999"), "revision_conflict",
        "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden "
        "hazırlayın.", "expectedRevision", status="conflict", extra={"revision": "$current"})
refused("kimlik UUID değil", {**base(), "uid": "bina-1"}, "invalid_uid",
        "“bina-1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir "
        "(01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi).", "uid")
refused("nesne çizimde yok", {**base(), "uid": UID_MISSING}, "entity_not_found",
        f"“{UID_MISSING}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin "
        "kimliğini verin.", "uid")
refused("kilitli katmandaki nesnenin fotoğrafı değişmez", {**base(), "uid": "$uidOf:2"}, "layer_locked",
        "Nesne kilitli “Kilitli” katmanında; kilitli katmandaki nesnenin fotoğrafı değişmez. Katmanın kilidini açın.",
        "uid")
refused("o sırada ek yok", base(index=9), "attachment_not_found",
        "Nesnenin 10. eki yok: 9 eki var (sıra 0'dan başlar).", "index")
refused("belge fotoğraf değil", base(index=3), "not_a_photo",
        "“Plan” bir belge; yalnız PNG ve JPEG fotoğraflar düzenlenir.", "index")
refused("adres fotoğraf değil", base(index=4), "not_a_photo",
        "“Belediye” bir adres; yalnız PNG ve JPEG fotoğraflar düzenlenir.", "index")
refused("bulutta saklanan fotoğraf burada düzenlenmez", base(index=5), "photo_in_cloud",
        "“Saha” bulutta saklanan bir fotoğraf; düzenlenen hâli bulut projesinin içinden, fotoğrafın penceresinden "
        "gönderilir.", "index")
refused("kitaplıkta olmayan fotoğraf", base(index=6), "unknown_asset",
        "“Kayıp” fotoğrafı projenin kitaplığında yok (resim-0000000000000000); eki yeniden ekleyin.", "index")
refused("çizimin dosyası yokken göreli yol", {k: v for k, v in base(index=1).items() if k != "drawing"},
        "invalid_file_path",
        "“../../exif/v1/konum.jpg” göreli bir yol, ama çizimin dosyası yok; mutlak yolu verin ya da çizimi önce "
        "kaydedin.", "index")
refused("dosya yok", base(index=7), "file_not_found", "$any", "index")
refused("adı JPEG ama içi değil", base(index=8), "import_unreadable",
        "sahte.jpg PNG ya da JPEG değil ya da bozuk; resim olarak okunamadı.", "index")
refused("düzenleme yok", base(edits=[]), "invalid_count",
        "Bir çağrıda 1 ile 64 arasında düzenleme yapılır; 0 verildi.", "edits")
refused("64'ten çok düzenleme", base(edits=[turn(1)] * 65), "invalid_count",
        "Bir çağrıda 1 ile 64 arasında düzenleme yapılır; 65 verildi.", "edits")
refused("kalite sıfır", base(quality=0), "invalid_photo_edit",
        "JPEG kalitesi 1 ile 100 arasında olmalı; 0 verildi.", "quality")
refused("döndürülmüş fotoğrafın dışına taşan kırpma", base(edits=[turn(1), crop(0, 0, 6, 4)]),
        "invalid_photo_edit",
        "2. düzenleme: kırpılan alan (0, 0; 6 × 4 piksel) fotoğrafın içinde değil; fotoğraf o adımda 4 × 6 piksel.",
        "edits")
refused("parlaklık 100'ü aşar", base(edits=[adjust(101, 0)]), "invalid_photo_edit",
        "1. düzenleme: parlaklık ve kontrast -100 ile 100 arasında olmalı (101, 0 verildi).", "edits")
refused("bir seferde dört çeyrek", base(edits=[turn(4)]), "invalid_photo_edit",
        "1. düzenleme: döndürme -3 ile 3 çeyrek arasında olmalı (4 verildi).", "edits")


# ── The file ─────────────────────────────────────────────────────────────

def compact(v):
    return json.dumps(v, ensure_ascii=False, separators=(", ", ": "))


def build():
    out = ["{", '  "format": "kentos.command-cases",', '  "version": 1,',
           '  "command": "cad.photos.edit",', '  "commandVersion": 1,', '  "title": "Fotoğrafı düzenle",',
           f'  "note": {compact("Written by scripts/fixtures/photos_edit_cases.py from docs/adr/0887 §4 with Pillow, without KentOS code; do not edit by hand.")},',
           f'  "setup": {compact(setup())},', '  "cases": [']
    blocks = []
    for c in cases:
        lines = ["    {", f'      "name": {compact(c["name"])},', '      "steps": [']
        lines.append(",\n".join(f"        {compact(s)}" for s in c["steps"]))
        lines.append("      ]")
        lines.append("    }")
        blocks.append("\n".join(lines))
    out.append(",\n".join(blocks))
    out.append("  ]")
    out.append("}")
    return "\n".join(out) + "\n"


def main():
    text = build()
    if CHECK:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUT.relative_to(ROOT)} güncel değil")
        print(f"{len(cases)} durum tutarlı")
        return
    OUT.write_text(text, encoding="utf-8")
    print(f"{len(cases)} durum yazıldı")


main()
