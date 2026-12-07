#!/usr/bin/env python3
"""The shared cases of cad.layers.reproject's objects with Zs (docs/adr/9407 decision 32, plan/geometri.md GM-32).

    python3 scripts/fixtures/layer_reproject_z_cases.py           # writes fixtures/commands/v1/cad.layers.reproject.z.json
    python3 scripts/fixtures/layer_reproject_z_cases.py --check   # compares

No KentOS code. The drawing is layer_crs_cases.py's with the project's heights said: orthometric, Antalya height, the
synthetic TG geoid (geoid_cases.py's grid, fixtures/geoid/v1/tg.gtx), and a GPS fix with its Z. A Z passes as it is
where its vertical datum stays: one vertical system, or a datum that does not shift (TUREF's projections, WGS 84's null
way into TUREF). One vertical datum in two units turns by the units' metres. Otherwise the move asks (`vertical_datum`);
answered `geoid`, the position and its height go PROJ's 3D way: geoid_cases.record's pipeline (the Helmert in
Earth-centred coordinates, `vgridshift` with the grids under their SHA-256 names), checked a second way (PROJ's 3D
operation, the script's own bilinear N, H = h − N); an ellipsoidal project's heights ride the 3D Helmert
(crs_vertical_cases.proj_3d). A position without a Z goes PROJ's horizontal way. Answered `drop`, the objects are
written without their Zs. Coordinates and heights within 1 mm (the layer cases' `within`); the second way within 1e-6 m.
"""

import json
import shutil
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import crs_vertical_cases as cv  # noqa: E402
import geoid_cases as G  # noqa: E402
import layer_crs_cases as L  # noqa: E402
import xyz_wire  # noqa: E402
import pyproj  # noqa: E402
from pyproj import Transformer  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures/commands/v1/cad.layers.reproject.z.json"
PROJECT = L.PROJECT
TG = G.TG
EGM = G.model("egm-1.gtx", "EGM (sentetik, 1°)")
PROJECT_HEIGHTS = G.PROJECT_HEIGHTS
ELL = {"kind": "ellipsoidal"}
GPSZ = (32.8597, 39.9334, 912.4)
NOT_HERE = {"name": "EGM2008 (bu cihazda yok)", "sha256": "ab" * 32}
VERTICAL_NAMES = {5775: "Antalya height", 3855: "EGM2008 height", 5714: "MSL height", 8050: "MSL height (ft)"}


def ortho(v, g=None):
    h = {"kind": "orthometric", "verticalSrid": v}
    if g:
        h["geoid"] = g
    return h


def title(h):
    """A height reference as KentOS's words name it."""
    if h["kind"] == "ellipsoidal":
        return "elipsoit yüksekliği"
    t = f"ortometrik, {VERTICAL_NAMES[h['verticalSrid']]} (EPSG:{h['verticalSrid']})"
    if h.get("geoid"):
        t += f", geoit {h['geoid']['name']}"
    return t


def setup():
    s = L.setup()
    s["name"] = "Kaynak sistemleri, kotlar"
    s["settings"]["heights"] = PROJECT_HEIGHTS
    s["layers"].insert(-1, L.layer("gpsz", "GPS kotlu"))
    s["layers"].insert(-1, L.layer("alanz", "Kotlu alan"))
    s["entities"].append({"kind": "point", "id": 20, "layerId": "gpsz", "attrs": {},
                          "p": {"x": GPSZ[0], "y": GPSZ[1]}, "z": GPSZ[2]})
    # An area of the old sheet with its corners' Zs, its hole's too (each ring its own list).
    s["entities"].append({"kind": "polygon", "id": 21, "layerId": "alanz", "attrs": {"ada": "102"},
                          "pts": [{"x": x, "y": y + 500.0} for x, y in L.RING], "zs": [880.0, 880.5, 881.0, 881.5],
                          "holes": [{"pts": [{"x": x, "y": y + 500.0} for x, y in L.HOLE],
                                     "zs": [879.0, 879.25, 879.5, 879.75]}]})
    return s


ENTS = setup()["entities"]


def of_layer(layer_id):
    return {str(e["id"]): e for e in ENTS if e["layerId"] == layer_id}


# ── The ways ───────────────────────────────────────────────────────────────────────────────────────────────────────


def unit(src, k):
    return lambda x, y, z: (L.moved(src, x, y), None if z is None else z * k)


def through_geoids(src, from_g, to_g):
    """The heights' way through the geoids (none: an ellipsoidal side): PROJ's pipeline of the record, checked by PROJ's
    3D operation and the script's own N."""
    pipeline = Transformer.from_pipeline(G.record(src, PROJECT, False, from_g, to_g, None)["pipeline"])
    t3 = cv.proj_3d(src, PROJECT)

    def move(x, y, z):
        if z is None:
            return L.moved(src, x, y), None
        px, py, pz = pipeline.transform(x, y, z)
        lon, lat = G.geographic(src, x, y)
        h = z + (G.own_n(G.file_of(from_g), lon, lat) if from_g else 0.0)
        ox, oy, oh = t3(x, y, h)
        if to_g:
            tlon, tlat = G.geographic(PROJECT, ox, oy)
            oh -= G.own_n(G.file_of(to_g), tlon, tlat)
        assert abs(ox - px) < 1e-6 and abs(oy - py) < 1e-6 and abs(oh - pz) < 1e-6, (ox - px, oy - py, oh - pz)
        return {"x": px, "y": py}, pz
    return move


def ellipsoidal(src):
    """An ellipsoidal height riding the 3D Helmert into the project's ellipsoid (PROJ's 3D operation)."""
    t3 = cv.proj_3d(src, PROJECT)

    def move(x, y, z):
        if z is None:
            return L.moved(src, x, y), None
        ox, oy, oh = t3(x, y, z)
        return {"x": ox, "y": oy}, oh
    return move


# ── The cases ──────────────────────────────────────────────────────────────────────────────────────────────────────


def moves(layer_id, src, move, how, inp=None, drop=False, grids=None):
    """The move of a layer: its answer (the chain naming the geoid `grids` the Zs go through) and the objects it
    writes."""
    inp = {"layer": layer_id, "from": src, **(inp or {})}
    written = {k: L.moved_entity(e, move, drop) for k, e in of_layer(layer_id).items()}
    return L.step(inp, L.answered(layer_id, src, move, how, ENTS, grids), {"revision": "changed", "entities": written},
                  within=L.WITHIN)


# The geoid grids the chain names when the Zs are turned through them (plan/geometri.md GM-52).
TG_GRIDS = [G.chain_grid(TG)]


def heights_set(h):
    """The project's heights said otherwise first (cad.settings.set; its own cases are its file's)."""
    return {"op": "execute", "command": "cad.settings.set", "input": {"heights": h},
            "result": {"status": "completed", "output": "$any", "warnings": "$any"}, "expect": L.CHANGED}


def refused(inp, code, message, path):
    return L.step({"layer": "eski", "from": 2322, **inp}, L.failed(code, message, path))


def asks_known(a, b):
    return L.asked(f"1 nesnenin Z'si var ve Z'lerin düşey datumu değişiyor: {title(a)} → {title(b)}. Z'ler sessizce "
                   "taşınmaz: çevrilsin (z: geoid; ortometrik kot geoit modeliyle, elipsoit yüksekliği datum "
                   "kaymasıyla) ya da bırakılsın (z: drop).")


def cases():
    eski = of_layer("eski")
    geoid = {"fromHeights": ELL, "z": "geoid"}
    return [
        L.case("ED50'den, nesnelerin kotları söylenmemiş: datum değişiyor, komut projenin kotlarını anarak sorar",
               L.step({"layer": "eski", "from": 2322}, L.asked(
                   "1 nesnenin Z'si var ve datum değişiyor; nesnelerin Z'lerinin ne olduğu söylenmedi (projenin "
                   f"kotları: {title(PROJECT_HEIGHTS)}). Z'lerin ne olduğunu söyleyin (fromHeights; projeninkiyle "
                   "aynıysa olduğu gibi geçer, değilse çevrilir) ya da Z'leri bırakın (z: drop). Z'ler bir varsayımla "
                   "taşınmaz."))),
        L.case("nesnelerin kotları projeninkiyle aynı düşey sistemde (Antalya): datum değişse de Z'ler olduğu gibi",
               moves("eski", 2322, L.plane(2322), "kept", {"fromHeights": ortho(5775)})),
        L.case("elipsoit yüksekliği, yanıtsız: düşey datum değişiyor, sorar",
               L.step({"layer": "eski", "from": 2322, "fromHeights": ELL}, asks_known(ELL, PROJECT_HEIGHTS))),
        L.case("elipsoit yüksekliği, z: geoid: datum kaymasıyla TUREF'in elipsoidine, TG-20 geoidiyle Antalya kotuna; "
               "plan aynı, geri alma Z'leri geri getirir",
               {"op": "plan", "input": {"layer": "eski", "from": 2322, **geoid},
                "result": L.answered("eski", 2322, through_geoids(2322, None, TG), "geoid", ENTS, TG_GRIDS),
                "expect": L.SAME, "within": L.WITHIN},
               moves("eski", 2322, through_geoids(2322, None, TG), "geoid", geoid, grids=TG_GRIDS),
               {"op": "undo", "returns": "Katmanın koordinatlarını dönüştür", "expect": {"entities": eski}}),
        L.case("iki ortometrik sistem, iki geoit (EGM2008 kotu EGM geoidiyle → Antalya kotu TG-20'yle), z: geoid",
               moves("eski", 2322, through_geoids(2322, EGM, TG), "geoid",
                     {"fromHeights": ortho(3855, EGM), "z": "geoid"}, grids=[G.chain_grid(EGM), G.chain_grid(TG)])),
        L.case("Z'ler bırakılır (z: drop): nesnelerin kotları söylenmese de, nokta Z'siz",
               moves("eski", 2322, L.plane(2322), "dropped", {"z": "drop"}, drop=True)),
        L.case("TUREF / TM33'ten: datum değişmiyor, kotlar söylenmese de Z'ler olduğu gibi",
               moves("eski", 5255, L.plane(5255), "kept")),
        L.case("WGS 84'ten (TUREF'e boş dönüşüm): datum kaymıyor, Z olduğu gibi",
               moves("gpsz", 4326, L.plane(4326), "kept")),
        L.case("elipsoit yüksekliğindeki proje: ED50'nin elipsoit yükseklikleri z: geoid ile 3B Helmert'le",
               heights_set(ELL),
               moves("eski", 2322, ellipsoidal(2322), "geoid", geoid)),
        L.case("elipsoit yüksekliğindeki proje, TUREF / TM33'ten: datum kaymıyor, elipsoit yüksekliği olduğu gibi",
               heights_set(ELL),
               moves("eski", 5255, L.plane(5255), "kept", {"fromHeights": ELL})),
        L.case("proje MSL (m), nesneler MSL (ft): aynı düşey datum, Z'ler birimle çevrilir",
               heights_set(ortho(5714)),
               moves("eski", 2322, unit(2322, 0.3048), "unit", {"fromHeights": ortho(8050)})),
        L.case("ret: proje elipsoit yüksekliğinde, nesnelerin ortometrik kotunun geoidi yok",
               heights_set(ELL),
               refused({"fromHeights": ortho(5775), "z": "geoid"}, "geoid_required",
                       f"Z'ler çevrilemiyor ({title(ortho(5775))} → {title(ELL)}): nesnelerin ortometrik kotlarının "
                       "geoit modeli SHA-256'sıyla söylenmedi. Geoit ızgarasını Proje ayarları › Izgaralar'a ekleyip "
                       "adını ve özetini verin ya da Z'leri bırakın (z: drop).", "fromHeights.geoid")),
        L.case("ret: projenin ortometrik kotunun geoidi yok",
               heights_set(ortho(5775)),
               refused(geoid, "geoid_required",
                       f"Z'ler çevrilemiyor ({title(ELL)} → {title(ortho(5775))}): projenin ortometrik kotlarının "
                       "geoit modeli söylenmedi. Geoit modelini Proje ayarları › Kotlar ve epok'ta seçin ya da Z'leri "
                       "bırakın (z: drop).", "z")),
        L.case("ret: iki düşey datum, nesnelerinkinin geoidi yok",
               refused({"fromHeights": ortho(5714), "z": "geoid"}, "vertical_unsupported",
                       f"Z'ler iki ayrı düşey datum arasında çevrilmeli ({title(ortho(5714))} → "
                       f"{title(PROJECT_HEIGHTS)}): bunun için iki yanın da geoit modeli SHA-256'sıyla gerekir. "
                       "Kotlar yaklaşık bir yolla çevrilmez; geoit modellerini söyleyin ya da Z'leri bırakın "
                       "(z: drop).", "fromHeights.geoid")),
        L.case("kotlu çizgi, elipsoit yüksekliği, z: geoid: her köşe kendi Z'siyle",
               moves("kotlu", 2322, through_geoids(2322, None, TG), "geoid", geoid, grids=TG_GRIDS)),
        L.case("kotlu delikli alan, z: geoid: dış halkanın ve deliğin köşeleri kendi Z'leriyle",
               moves("alanz", 2322, through_geoids(2322, None, TG), "geoid", geoid, grids=TG_GRIDS)),
        L.case("kotlu delikli alan, z: drop: dış halka ve delik Z'siz",
               moves("alanz", 2322, L.plane(2322), "dropped", {"z": "drop"}, drop=True)),
        L.case("Z'siz katman: Z sorulmaz, yanıt verilse de bir şey söylemez",
               moves("parsel", 2322, L.plane(2322), None, {"z": "drop"})),
        L.case("nesnelerin kotu unknown türüyle: söylenmemiş sayılır, sorar",
               L.step({"layer": "eski", "from": 2322, "fromHeights": {"kind": "unknown"}}, L.asked(
                   "1 nesnenin Z'si var ve datum değişiyor; nesnelerin Z'lerinin ne olduğu söylenmedi (projenin "
                   f"kotları: {title(PROJECT_HEIGHTS)}). Z'lerin ne olduğunu söyleyin (fromHeights; projeninkiyle "
                   "aynıysa olduğu gibi geçer, değilse çevrilir) ya da Z'leri bırakın (z: drop). Z'ler bir varsayımla "
                   "taşınmaz."))),
        L.case("plan da sorar: elipsoit yüksekliği, yanıtsız",
               {"op": "plan", "input": {"layer": "eski", "from": 2322, "fromHeights": ELL},
                "result": asks_known(ELL, PROJECT_HEIGHTS), "expect": L.SAME}),
        L.case("ret: nesnelerin düşey sistemi KentOS'un bildiklerinden değil",
               refused({"fromHeights": ortho(9999)}, "invalid_heights",
                       "Nesnelerin kotları: EPSG:9999 KentOS'un bildiği düşey sistemlerden değil (Antalya, EGM2008, "
                       "EGM96, MSL, Karadeniz).", "fromHeights.verticalSrid")),
        L.case("ret: nesnelerin geoit ızgarası bu cihazda yok",
               refused({"fromHeights": ortho(3855, NOT_HERE), "z": "geoid"}, "geoid_missing",
                       f"“{NOT_HERE['name']}” geoit modelinin ızgarası ({NOT_HERE['sha256'][:12]}…) bu cihazın ızgara "
                       "kitaplığında yok. Izgarayı Proje ayarları › Izgaralar'a ekleyin; daha düşük doğruluklu bir "
                       "yola geçilmez.", "fromHeights.geoid")),
    ]


def build():
    # PROJ reads the grids by the names the record gives them: their SHA-256.
    tmp = Path(tempfile.mkdtemp(prefix="kentos-layer-z-"))
    for name in ("tg.gtx", "egm-1.gtx"):
        shutil.copy(G.GRIDS / name, tmp / f"{G.sha(G.GRIDS / name)}.{G.ext(name)}")
    pyproj.datadir.append_data_dir(str(tmp))
    try:
        return {"format": "kentos.command-cases", "version": 1, "command": "cad.layers.reproject",
                "commandVersion": 1, "title": "Koordinat sistemi ▸ Dönüştür: Z'li nesneler ve düşey datum",
                "note": "ADR 9407 karar 32. Proje TUREF / TM36, Antalya kotu (sentetik TG geoidi); ızgaralar "
                        "fixtures/geoid/v1'de. Z düşey datum aynıysa olduğu gibi geçer, değişiyorsa komut sorar: "
                        "geoid yanıtında konum ve kot PROJ'un 3B yoluyla (vgridshift, ızgaralar SHA-256 adlarıyla) ve "
                        "ikinci yoldan (PROJ'un 3B işlemi, betiğin kendi N'i), drop yanıtında nesneler Z'siz. 1 mm "
                        "içinde. Bağımsız başvuru: scripts/fixtures/layer_reproject_z_cases.py.",
                "grids": {"tg.gtx": TG["sha256"], "egm-1.gtx": EGM["sha256"]},
                "setup": setup(), "cases": cases()}
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    text = json.dumps(xyz_wire.wire(build()), ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        if OUT.read_text() != text:
            print(f"{OUT.relative_to(ROOT)} güncel değil", file=sys.stderr)
            return 1
        print(f"{OUT.name}: tutarlı")
        return 0
    OUT.write_text(text)
    print(f"{OUT.relative_to(ROOT)}: {len(json.loads(text)['cases'])} durum yazıldı")
    return 0


if __name__ == "__main__":
    sys.exit(main())
