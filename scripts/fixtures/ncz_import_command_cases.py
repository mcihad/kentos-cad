"""Writes fixtures/commands/v1/file.import.ncz.json: the shared cases of `file.import.ncz` (docs/adr/0138; plan/bakim.md
BK-101).

Written without KentOS code, from the ADR, the DXF import's rules (docs/adr/0257 §3, whose cases'
helpers are used here) and the NCZ files' generator (ncz_reference.py, which says what each file holds):

- the files are fixtures/formats/v1/ncz/10-komut.ncz (no system named), 11-komut-tm36.ncz (TUREF / TM36, EPSG:5256)
  and 12-komut-tm33.ncz (TUREF / TM33, EPSG:5255), each two layers: DUVAR, a line and a circle; YAZI, a line;
- an NCZ's numbers are metres, northing first in the file: a point (north, east) is x = east, y = north here; its
  closed runs are areas whatever the project, so the output says `closedPolylines: area`;
- each layer onto the drawing layer `layers` names, else onto the drawing's layer of the same name (case and Turkish
  marks aside), else onto a new layer, the new ones in a group named after the file (as the DXF's cases say);
- a file in a system other than the project's is not taken in without `reproject` (crs_mismatch); one in the
  project's, or a local project, takes the numbers as they are; its system is `srid` when given, else the one it names;
- the options a DXF has and an NCZ does not (fileUnit, scaleReference, explodeBlocks, closedPolylines) are refused
  with import_option_unsupported, before the revision and the file;
- the refusals in the DXF's order and words, the format's name in them.

    python3 scripts/fixtures/ncz_import_command_cases.py           # writes the cases
    python3 scripts/fixtures/ncz_import_command_cases.py --check   # compares them with the ones on disk
"""
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).resolve().parent))
import dxf_import_command_cases as dxf  # noqa: E402  (the drawings and the routing rules)
import ncz_reference as ncz  # noqa: E402  (what the files hold)

OUT = ROOT / "fixtures/commands/v1/file.import.ncz.json"
FOLDER = "formats/v1/ncz"
PLAIN = f"{FOLDER}/10-komut.ncz"
TM36 = f"{FOLDER}/11-komut-tm36.ncz"
TM33 = f"{FOLDER}/12-komut-tm33.ncz"
SEEDS = {PLAIN: ncz.seed_command, TM36: lambda: ncz.seed_command(5256), TM33: lambda: ncz.seed_command(5255)}
LAYERS = ["DUVAR", "YAZI"]


def at(north_east) -> dict:
    """A file's point (north, east) as the drawing has it."""
    north, east = north_east
    return dxf.p(east, north)


def objects(targets: dict, skip: set) -> dict:
    """The fields these cases look at, from slot 2 (the drawing's point is 1), in the file's order."""
    out = []
    if "DUVAR" not in skip:
        a, b = ncz.COMMAND_DUVAR_LINE
        (centre, radius) = ncz.COMMAND_DUVAR_CIRCLE
        out.append({"kind": "line", "layerId": targets["DUVAR"], "a": at(a), "b": at(b)})
        out.append({"kind": "circle", "layerId": targets["DUVAR"], "c": at(centre), "r": radius})
    if "YAZI" not in skip:
        a, b = ncz.COMMAND_YAZI_LINE
        out.append({"kind": "line", "layerId": targets["YAZI"], "a": at(a), "b": at(b)})
    return {str(2 + i): o for i, o in enumerate(out)}


def completed(rel: str, doc: dict, *, layers: dict | None = None, group_name: str | None = None,
              skip: list | None = None, op: str = "execute", reproject: bool = False,
              srid: int | None = None) -> dict:
    """The step importing `rel` into `doc` and what it gives."""
    name = rel.rsplit("/", 1)[1]
    data = SEEDS[rel]()
    taken = dxf.tree_ids(doc)
    routed = {dxf.fold(k): v for k, v in (layers or {}).items()}
    skipped = {dxf.fold(s) for s in (skip or [])}
    targets, made = {}, []
    for source in LAYERS:
        if source in skipped:
            continue
        if source in routed:
            targets[source] = routed[source]
            continue
        same = [l for l in doc["layers"] if l["type"] == "layer" and dxf.fold(l["name"]) == source]
        if same:
            targets[source] = same[0]["id"]
        else:
            targets[source] = dxf.fresh_id(source, taken)
            made.append({"id": targets[source], "name": source})
    group_id = None
    if made:
        g = name if group_name is None else group_name.strip()
        if g:
            found = [n for n in doc["layers"] if n["type"] == "group" and dxf.fold(n["name"]) == dxf.fold(g)]
            group_id = found[0]["id"] if found else dxf.fresh_id(g, taken)
    fields = objects(targets, skipped)
    output = {
        "file": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(),
        "unit": {"used": 6, "name": "metre", "source": "metres", "factor": 1.0, "assumed": False},
        "closedPolylines": "area",
        "objects": len(fields), "targets": targets, "layers": made, "blocks": 0,
        "textStyles": 0, "dimensionStyles": 0, "report": "$any", "revision": "$current",
    }
    if group_id:
        output["group"] = group_id
    step = {"op": op, "input": {"path": f"$fixture:{rel}"},
            "result": {"status": "completed", "output": output, "warnings": []}}
    for key, value in (("layers", layers), ("group", group_name), ("skipLayers", skip)):
        if value is not None:
            step["input"][key] = value
    if srid is not None:
        step["input"]["srid"] = srid
    if reproject:
        step["input"]["reproject"] = True
    if op == "execute":
        expect = {"ids": [1, *range(2, 2 + len(fields))], "fields": fields, "revision": "changed", "canUndo": True}
        if made:
            nodes = {m["id"]: {"name": m["name"], "type": "layer", "parent": group_id} for m in made}
            if group_id and group_id not in dxf.tree_ids(doc):
                nodes[group_id] = {"name": name if group_name is None else group_name.strip(), "type": "group",
                                   "parent": None}
            expect["nodes"] = nodes
    else:
        expect = {"ids": [1], "revision": "same", "canUndo": False}
    step["expect"] = expect
    return step


def unsupported(key: str, value) -> dict:
    """An option an NCZ does not have, refused before anything is read."""
    return dxf.failed({"path": f"$fixture:{PLAIN}", key: value}, "import_option_unsupported",
                      f"NCZ'de {key} yok: birimi metredir, blokları yerleştirme, kapalı çizgileri alan olarak gelir. "
                      f"{key} vermeyin.", key)


def cases() -> list:
    out = []

    def case(name: str, steps: list, doc: dict | None = None) -> None:
        c = {"name": name, "steps": steps}
        if doc is not None:
            c["setup"] = doc
        out.append(c)

    m = dxf.setup()
    crs = dxf.setup(None)
    # The layers (docs/adr/0257 §3): DUVAR onto the drawing's Duvar, YAZI a new layer in the file's group.
    case("Yerel projeye: DUVAR çizimin Duvar katmanına, YAZI dosyanın adındaki grupta yeni katman; sayılar metre",
         [completed(PLAIN, m)])
    case("Koordinat sistemli (CBS) projeye, sistemi bildirmeyen dosya: sayılar olduğu gibi",
         [completed(PLAIN, crs)], crs)
    case("plan dosyayı okur, hiçbir şey yazmaz, execute'un aynısını söyler", [completed(PLAIN, m, op="plan")])
    case("validate", [{"op": "validate", "input": {"path": f"$fixture:{PLAIN}"},
                       "result": {"status": "completed", "output": None, "warnings": []},
                       "expect": {"ids": [1], "revision": "same", "canUndo": False}}])
    case("Tek geri alma adımı: “NCZ: 10-komut.ncz”, geri alınca nesneler ve katmanlar gider",
         [completed(PLAIN, m), {"op": "undo", "returns": "NCZ: 10-komut.ncz",
                                "expect": {"ids": [1], "canUndo": False, "canRedo": True}}])
    bare = dxf.setup(duvar=None)
    case("Çizimde aynı adlı katman yok: iki yeni katman dosyanın adındaki grupta", [completed(PLAIN, bare)], bare)
    case("group boş: yeni katmanlar ağacın üstünde", [completed(PLAIN, bare, group_name="")], bare)
    with_group = dxf.setup(duvar=None, mimari=True)
    case("group var olan grubu adıyla bulur (büyük küçük harf ayırmadan)",
         [completed(PLAIN, with_group, group_name="MİMARİ")], with_group)
    case("group yoksa açılır", [completed(PLAIN, bare, group_name="Mimari")], bare)
    case("layers DUVAR'ı ve YAZI'yı Çizim katmanına yönlendirir (kaynak adı büyük küçük harf ayırmadan)",
         [completed(PLAIN, m, layers={"Duvar": "cizim", "yazı": "cizim"})])
    case("skipLayers YAZI'yı dışarıda bırakır: yalnız DUVAR'ın nesneleri, yeni katman yok",
         [completed(PLAIN, m, skip=["yazi"])])
    # The system the file names.
    case("Projenin sistemini (TUREF / TM36) bildiren dosya: çevrilmeden, olduğu gibi", [completed(TM36, crs)], crs)
    case("Sistem bildiren dosya yerel projeye: sayılar olduğu gibi", [completed(TM36, m)])
    case("reproject, dosya projenin sisteminde: çevrilecek bir şey yok, olduğu gibi",
         [completed(TM36, crs, reproject=True)], crs)
    mismatch = dxf.failed({"path": f"$fixture:{TM33}"}, "crs_mismatch",
                          "Dosya EPSG:5255 sisteminde, proje EPSG:5256'de: reproject ile projenin sistemine çevirin.",
                          "reproject")
    case("Başka sistemi (TUREF / TM33) bildiren dosya reproject'siz: crs_mismatch", [mismatch], crs)
    case("plan da reddeder: başka sistemi bildiren dosya reproject'siz", [{**mismatch, "op": "plan"}], crs)
    case("srid dosyanın sistemini söyler: TM33 bildiren dosya projenin sisteminde (srid 5256) diye, olduğu gibi",
         [completed(TM33, crs, srid=5256)], crs)
    case("srid'in söylediği sistem projeninkinden başka, reproject'siz: crs_mismatch", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "srid": 5255}, "crs_mismatch",
        "Dosya EPSG:5255 sisteminde, proje EPSG:5256'de: reproject ile projenin sistemine çevirin.", "reproject")], crs)
    case("Yerel projede reproject: crs_mismatch (çevrilecek sistem yok)", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "reproject": True}, "crs_mismatch",
        "Projenin koordinat sistemi yok (yerel proje): çevrilecek bir sistem yok. reproject vermeyin; koordinatlar "
        "olduğu gibi alınır.", "reproject")])
    case("Sistemi bilinmeyen dosya reproject ile, srid'siz: crs_mismatch", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "reproject": True}, "crs_mismatch",
        "Dosyanın koordinat sistemi bilinmiyor: srid ile verin.", "srid")], crs)
    # The options an NCZ does not have.
    case("fileUnit: import_option_unsupported", [unsupported("fileUnit", "mm")])
    case("scaleReference: import_option_unsupported",
         [unsupported("scaleReference", {"sourceLength": 1.0, "realLength": 2.0})])
    case("explodeBlocks: import_option_unsupported", [unsupported("explodeBlocks", True)])
    case("closedPolylines: import_option_unsupported", [unsupported("closedPolylines", "line")])
    # Refusals, in the DXF's order.
    case("Göreli yol: invalid_file_path", [dxf.failed({"path": "10-komut.ncz"}, "invalid_file_path",
         "“10-komut.ncz” mutlak bir dosya yolu değil; okunacak dosyanın tam yolunu verin (/klasör/ad.ncz).", "path")])
    case("Klasör: invalid_file_path", [dxf.failed({"path": f"$fixture:{FOLDER}"}, "invalid_file_path",
         f"$fixture:{FOLDER} bir klasör; okunacak NCZ dosyasının adını da verin.", "path")])
    case("Geçersiz beklenen sürüm: invalid_revision", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "expectedRevision": "on iki"}, "invalid_revision",
        "Beklenen sürüm “on iki” geçerli bir sürüm değil; sürüm “12” gibi bir tamsayı yazısıdır. Sürümü belgeden ya da "
        "komutun planından alın.", "expectedRevision")])
    case("Çizim değişmiş: revision_conflict, hiçbir şey okunmaz", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "expectedRevision": "99"}, "revision_conflict",
        "Çizim bu komut hazırlandıktan sonra değişti; hiçbir şey yazılmadı. Komutu çizimin şimdiki hâline göre yeniden "
        "hazırlayın.", "expectedRevision", kind="conflict", revision="$current")])
    case("Dosya yok: file_not_found", [dxf.failed({"path": f"$fixture:{FOLDER}/yok.ncz"}, "file_not_found",
         f"$fixture:{FOLDER}/yok.ncz yok; dosyanın yolunu denetleyin.", "path")])
    case("NCZ değil: import_unreadable (okuyucunun nedeniyle)", [dxf.failed(
        {"path": "$fixture:commands/v1/file.import.dxf.json"}, "import_unreadable", "$any", "path")])
    case("layers olmayan katmana: layer_not_found", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "layers": {"DUVAR": "yok"}}, "layer_not_found",
        "“yok” kimlikli katman çizimde yok; “DUVAR” katmanının nesnelerini var olan bir katmanın kimliğine yönlendirin.",
        "layers.DUVAR")])
    case("layers bir gruba: not_a_layer", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "layers": {"DUVAR": "grup"}}, "not_a_layer",
        "“Grup” bir grup; nesneler yalnız katmana konur. Grubun altındaki bir katmanı verin.", "layers.DUVAR")])
    case("layers kilitli katmana: layer_locked", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "layers": {"DUVAR": "kilitli"}}, "layer_locked",
        "“Kilitli” katmanı kilitli; kilidi Katmanlar panelinden açın ya da başka bir katman verin.", "layers.DUVAR")])
    locked = dxf.setup(duvar_locked=True)
    case("Aynı adlı katman kilitli: layer_locked", [dxf.failed(
        {"path": f"$fixture:{PLAIN}"}, "layer_locked",
        "Dosyanın “DUVAR” katmanı çizimdeki aynı adlı “Duvar” katmanına gider ama o katman kilitli. Kilidi açın, katmanı "
        "skipLayers ile dışarıda bırakın ya da layers ile başka bir katmana yönlendirin.", "layers")], locked)
    case("Bütün katmanlar dışarıda: nothing_to_import", [dxf.failed(
        {"path": f"$fixture:{PLAIN}", "skipLayers": ["duvar", "YAZI"]}, "nothing_to_import",
        "10-komut.ncz dosyasının seçilen katmanlarında nesne yok; skipLayers'ı denetleyin.", "skipLayers")])
    return out


def build() -> str:
    doc = {
        "format": "kentos.command-cases",
        "version": 1,
        "command": "file.import.ncz",
        "commandVersion": 1,
        "title": "NCZ içe aktar",
        "note": "Written by scripts/fixtures/ncz_import_command_cases.py from docs/adr/0138, the DXF import's rules and "
                "the NCZ files' generator (ncz_reference.py); do not edit by hand.",
        "setup": dxf.setup(),
        "cases": cases(),
    }
    return json.dumps(doc, ensure_ascii=False, indent=2) + "\n"


def main() -> int:
    text = build()
    bad = [rel for rel, seed in SEEDS.items() if (ROOT / "fixtures" / rel).read_bytes() != seed()]
    if bad:
        print(f"NCZ dosyaları üreteçlerinkiyle aynı değil: {', '.join(bad)} (ncz_reference.py)", file=sys.stderr)
        return 1
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print("file.import.ncz durumları yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)",
                  file=sys.stderr)
            return 1
        print(f"file.import.ncz durumları güncel: {len(json.loads(text)['cases'])} durum.")
        return 0
    OUT.write_text(text, encoding="utf-8")
    print(f"yazıldı: {OUT.relative_to(ROOT)} ({len(json.loads(text)['cases'])} durum)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
