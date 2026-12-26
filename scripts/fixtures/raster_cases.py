#!/usr/bin/env python3
"""GeoTIFF grids: sample files and what reading them gives, written without KentOS code.

fixtures/raster/v1/files/: GeoTIFFs written by GDAL (tiled and stripped; uncompressed, LZW, Deflate with the horizontal
and the floating point predictor, PackBits, JPEG in YCbCr; 8, 16, 32 bit integers signed and not, 32 and 64 bit floats;
chunky and planar; a palette; big endian; BigTIFF; internal overviews; PixelIsPoint; a rotated and a geographic one).

fixtures/raster/v1/cases.json: for each file its size, bands, type, place, system and nodata, and the whole image's
samples as GDAL reads them, an FNV-1a 64 hash of their little-endian bytes (bands interleaved).

    python3 scripts/fixtures/raster_cases.py          # write
    python3 scripts/fixtures/raster_cases.py --check  # compare with what is on disk
"""

import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np
from osgeo import gdal, osr

gdal.UseExceptions()

ROOT = Path(__file__).resolve().parents[2]
DIR = ROOT / "fixtures" / "raster" / "v1"
FILES = DIR / "files"
OUT = DIR / "cases.json"

DTYPES = {
    "u8": (gdal.GDT_Byte, np.uint8),
    "i8": (gdal.GDT_Int8, np.int8),
    "u16": (gdal.GDT_UInt16, np.uint16),
    "i16": (gdal.GDT_Int16, np.int16),
    "u32": (gdal.GDT_UInt32, np.uint32),
    "i32": (gdal.GDT_Int32, np.int32),
    "f32": (gdal.GDT_Float32, np.float32),
    "f64": (gdal.GDT_Float64, np.float64),
}


def fnv(data: bytes) -> str:
    h = 0xCBF29CE484222325
    for b in data:
        h ^= b
        h = (h * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{h:016x}"


def fnv_array(a: np.ndarray) -> str:
    """FNV-1a 64 of an array's little-endian bytes, row by row, bands interleaved (H × W × B)."""
    return fnv(np.ascontiguousarray(a).astype(a.dtype.newbyteorder("<"), copy=False).tobytes())


def rng(seed):
    """A small deterministic generator (an LCG), no numpy randomness so that the files never change."""
    state = [seed & 0xFFFFFFFF]

    def nxt():
        state[0] = (1664525 * state[0] + 1013904223) & 0xFFFFFFFF
        return state[0] / 2**32

    return nxt


def pattern(h, w, bands, kind, seed=1):
    r = rng(seed)
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float64)
    out = np.zeros((h, w, bands), dtype=np.float64)
    for b in range(bands):
        base = 0.5 + 0.35 * np.sin(xx / (13.0 + 7 * b)) * np.cos(yy / (9.0 + 5 * b)) + 0.15 * (xx + 2 * yy) / (w + 2 * h)
        noise = np.array([[r() for _ in range(w)] for _ in range(h)]) * 0.08 if h * w <= 120000 else 0.0
        out[:, :, b] = np.clip(base + noise, 0.0, 1.0)
    if kind == "u8":
        return np.round(out * 255).astype(np.uint8)
    if kind == "i8":
        return np.round(out * 254 - 127).astype(np.int8)
    if kind == "u16":
        return np.round(out * 65000).astype(np.uint16)
    if kind == "i16":
        return np.round(out * 3000 - 500).astype(np.int16)
    if kind == "u32":
        return np.round(out * 4.0e9).astype(np.uint32)
    if kind == "i32":
        return np.round(out * 2.0e9 - 1.0e9).astype(np.int32)
    if kind == "f32":
        return (out * 1500.0 + 200.0).astype(np.float32)
    return out * 1500.0 + 200.0


def dem(h, w, kind, seed=3):
    """Hills: a sum of gaussians and a tilt, metres."""
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float64)
    z = 850.0 + 0.02 * xx - 0.015 * yy
    r = rng(seed)
    for _ in range(9):
        cx, cy, s, a = r() * w, r() * h, 20 + r() * 60, 20 + r() * 80
        z += a * np.exp(-((xx - cx) ** 2 + (yy - cy) ** 2) / (2 * s * s))
    return z.astype(np.float32 if kind == "f32" else (np.float64 if kind == "f64" else np.int16))


def create(path, data, kind, options, geotransform=None, epsg=5256, nodata=None, overviews=None, color_table=None, point=False):
    """A GeoTIFF of `data` (H × W × B) written by GDAL."""
    h, w, b = data.shape
    drv = gdal.GetDriverByName("GTiff")
    ds = drv.Create(str(path), w, h, b, DTYPES[kind][0], options)
    if geotransform:
        ds.SetGeoTransform(geotransform)
    if epsg:
        sr = osr.SpatialReference()
        sr.ImportFromEPSG(epsg)
        ds.SetProjection(sr.ExportToWkt())
    if point:
        ds.SetMetadataItem("AREA_OR_POINT", "Point")
    for k in range(b):
        band = ds.GetRasterBand(k + 1)
        # The palette decides the photometric tag, which must be set before any pixel is written.
        if color_table is not None:
            band.SetRasterColorTable(color_table)
            band.SetRasterColorInterpretation(gdal.GCI_PaletteIndex)
        if nodata is not None:
            band.SetNoDataValue(nodata)
    for k in range(b):
        ds.GetRasterBand(k + 1).WriteArray(data[:, :, k])
    if overviews:
        ds.BuildOverviews("AVERAGE", overviews)
    ds.FlushCache()
    ds = None


# ── The cases ─────────────────────────────────────────────────────────────────────────────────────────────────────

GT = (487000.0, 0.25, 0.0, 4420100.0, 0.0, -0.25)


def make_files():
    """Writes every sample file; returns the cases' descriptions."""
    FILES.mkdir(parents=True, exist_ok=True)
    cases = []

    def tiff(name, kind, data, options, **kw):
        create(FILES / name, data, kind, options, geotransform=kw.pop("gt", GT), **kw)
        cases.append({"file": name, "kind": kind})

    tiff("rgb-deflate-overviews.tif", "u8", pattern(400, 600, 3, "u8"),
         ["TILED=YES", "BLOCKXSIZE=256", "BLOCKYSIZE=256", "COMPRESS=DEFLATE", "PREDICTOR=2"], overviews=[2, 4])
    tiff("gray-lzw-strips.tif", "u8", pattern(257, 333, 1, "u8", seed=2), ["COMPRESS=LZW", "BLOCKYSIZE=7"])
    tiff("u16-packbits-big-endian.tif", "u16", pattern(300, 300, 1, "u16", seed=4),
         ["COMPRESS=PACKBITS", "ENDIANNESS=BIG"])
    d = dem(300, 400, "i16").astype(np.int16)[:, :, None]
    d[5:9, 10:30, 0] = -32768
    tiff("i16-dem-tiled128.tif", "i16", d,
         ["TILED=YES", "BLOCKXSIZE=128", "BLOCKYSIZE=128", "COMPRESS=DEFLATE", "PREDICTOR=2"], nodata=-32768)
    f = dem(260, 300, "f32")[:, :, None]
    f[100:104, 200:260, 0] = -9999.0
    tiff("f32-dem-predictor3-bigtiff.tif", "f32", f,
         ["TILED=YES", "COMPRESS=DEFLATE", "PREDICTOR=3", "BIGTIFF=YES"], nodata=-9999.0)
    tiff("f64-planar.tif", "f64", pattern(70, 90, 2, "f64", seed=5), ["INTERLEAVE=BAND"])
    ct = gdal.ColorTable()
    for i in range(256):
        ct.SetColorEntry(i, ((i * 7) % 256, (i * 13) % 256, (255 - i) % 256, 255))
    tiff("palette-lzw.tif", "u8", (pattern(260, 260, 1, "u8", seed=6) // 16).astype(np.uint8), ["COMPRESS=LZW"],
         color_table=ct)
    tiff("rgb-jpeg-ycbcr.tif", "u8", pattern(256, 512, 3, "u8", seed=7),
         ["TILED=YES", "COMPRESS=JPEG", "PHOTOMETRIC=YCBCR", "JPEG_QUALITY=90"])
    tiff("pixel-is-point.tif", "u8", pattern(64, 80, 1, "u8", seed=8), [], point=True)
    tiff("rotated.tif", "u16", pattern(90, 120, 1, "u16", seed=9), ["COMPRESS=DEFLATE"],
         gt=(487000.0, 0.5, 0.1, 4420100.0, 0.1, -0.5))
    tiff("geographic.tif", "f32", dem(50, 60, "f32")[:, :, None], [], gt=(33.0, 0.001, 0.0, 39.5, 0.0, -0.001), epsg=4326)
    tiff("i8.tif", "i8", pattern(40, 50, 1, "i8", seed=10), [])
    tiff("u32.tif", "u32", pattern(40, 50, 1, "u32", seed=11), ["COMPRESS=LZW"])
    tiff("i32-two-bands.tif", "i32", pattern(40, 50, 2, "i32", seed=12), ["COMPRESS=DEFLATE", "PREDICTOR=2"])
    # The last band: a mask (RGB with ALPHA=YES: ExtraSamples 2) or data (a 4-band satellite image: ExtraSamples 0).
    tiff("rgba-alpha.tif", "u8", pattern(48, 64, 4, "u8", seed=15), ["PHOTOMETRIC=RGB", "ALPHA=YES"])
    tiff("u16-four-bands.tif", "u16", pattern(48, 64, 4, "u16", seed=16), ["COMPRESS=DEFLATE"])
    tiff("no-place.tif", "u8", pattern(30, 40, 3, "u8", seed=13), [], gt=None, epsg=None)
    # A large one without overviews: its pyramid is worked out (levels 1, 2) from level 0.
    tiff("u8-large-stripped.tif", "u8", pattern(700, 900, 1, "u8", seed=14), ["COMPRESS=DEFLATE", "BLOCKYSIZE=16"])

    return cases


def describe(case):
    ds = gdal.Open(str(FILES / case["file"]))
    band = ds.GetRasterBand(1)
    gt = ds.GetGeoTransform(can_return_null=True)
    srs = ds.GetSpatialRef()
    epsg = None
    geographic = False
    if srs is not None:
        code = srs.GetAuthorityCode(None)
        epsg = int(code) if code else None
        geographic = bool(srs.IsGeographic())
    nodata = band.GetNoDataValue()
    samples = np.stack([ds.GetRasterBand(k + 1).ReadAsArray() for k in range(ds.RasterCount)], axis=2)
    h, w, b = samples.shape
    out = {
        "file": case["file"],
        "info": {
            "width": w,
            "height": h,
            "bands": b,
            "sample": case["kind"],
            "affine": list(gt) if gt else None,
            "epsg": epsg,
            "geographic": geographic,
            "nodata": None if nodata is None else ("nan" if math.isnan(nodata) else nodata),
        },
    }
    if "jpeg" not in case["file"]:  # refused by its name: no samples to compare
        out["fnv"] = fnv_array(samples)
    return out


def build(write_files):
    cases = make_files() if write_files else json.loads(OUT.read_text())["cases"]
    if not write_files:
        cases = [{"file": c["file"], "kind": c["info"]["sample"]} for c in cases]
    described = [describe(c) for c in cases]
    return {
        "format": "kentos.raster-cases",
        "version": 1,
        "gdal": gdal.__version__,
        "cases": described,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if args.check:
        data = build(write_files=False)
        on_disk = json.loads(OUT.read_text())
        data["gdal"] = on_disk.get("gdal")
        if json.dumps(data, sort_keys=True) != json.dumps(on_disk, sort_keys=True):
            print(f"{OUT.relative_to(ROOT)} farklı; yeniden yazın.", file=sys.stderr)
            sys.exit(1)
        print(f"{OUT.relative_to(ROOT)} güncel ({len(data['cases'])} dosya).")
        return
    data = build(write_files=True)
    OUT.write_text(json.dumps(data, ensure_ascii=False, indent=1) + "\n")
    print(f"{OUT.relative_to(ROOT)} yazıldı ({len(data['cases'])} dosya).")


if __name__ == "__main__":
    main()
