#!/usr/bin/env python3
"""Paketle, checked apart from the packer (docs/adr/0506).

    .run/py/bin/python scripts/fixtures/package_cases.py      # with kentos.cad on the path

Runs crates/native/headless's package test (a linked picture twice, a raster with its world file, a missing file and the
links of an earlier project's bound layers; packed, the folder moved), then reads the moved package: its project file,
a DWG, is opened with kentos.cad and its document read with the independent reader (tools/kcad/kcad.py), the rest with
hashlib and json:

- the folder holds the project file, paket.json and veri/ with exactly the three copies, each byte for byte its source
  fixture;
- every relative link resolves inside the folder; the two pictures share one copy, the raster's world file sits
  beside its copy under its name;
- the missing file's link and the earlier layers' addresses are left as they were;
- paket.json (docs/adr/0350 §4) names the project file and every copy with their sizes and SHA-256s as read here.

Then the transmittal test (an external reference, an image found by a search path, a style naming an SHX font): the
reference's source is copied byte for byte, so the block's kept digest is the copy's SHA-256 and its relative path
`veri/plan.dxf`; the image's link is its copy; the manifest lists the copies and says the missing nested source and the
substituted font.
"""

import hashlib
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/kcad"))
import kcad  # noqa: E402

import kentos.cad as cad  # noqa: E402

FIX = ROOT / "fixtures"
SOURCES = {
    "veri/logo.png": FIX / "interaction/v1/logo.png",
    "veri/rgb.png": FIX / "raster/v1/files/rgb.png",
    "veri/rgb.pgw": FIX / "raster/v1/files/rgb.pgw",
}


def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def held(path):
    """The document the project file at `path` opens to, by the independent reader."""
    return kcad.read(cad.Document.open(path).to_bytes())[1]


def manifest_problems(package, project):
    """paket.json against the folder as read here."""
    problems = []
    m = json.loads((package / "paket.json").read_text("utf-8"))
    if m.get("format") != "kentos.package/1":
        problems.append(f"manifestin biçimi {m.get('format')}")
    p = m.get("project", {})
    data = (package / project).read_bytes()
    if p != {"path": project, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}:
        problems.append(f"manifestin projesi {p}")
    for f in m.get("files", []):
        b = (package / f["path"]).read_bytes()
        if f["bytes"] != len(b) or f["sha256"] != hashlib.sha256(b).hexdigest():
            problems.append(f"manifestteki {f['path']} dosyasıyla aynı değil")
    listed = sorted(f["path"] for f in m.get("files", []))
    there = sorted(str(q.relative_to(package)) for q in (package / "veri").rglob("*") if q.is_file())
    if listed != there:
        problems.append(f"manifestin dosyaları {listed} ≠ {there}")
    return problems, m


def transmittal():
    out = Path(tempfile.mkstemp(suffix=".json")[1])
    env = dict(os.environ, KENTOS_TRANSMIT_OUT=str(out), CARGO_BUILD_JOBS="3")
    run = subprocess.run(["cargo", "test", "-q", "-p", "kentos-headless", "--test", "headless",
                          "a_package_carries_the_references"], cwd=ROOT, env=env)
    if run.returncode != 0:
        return ["başsız sunucunun dış başvurulu paket testi düştü"]
    package = Path(json.loads(out.read_text("utf-8"))["package"])
    problems, m = manifest_problems(package, "ofis.dwg")
    doc = held(package / "ofis.dwg")
    tops = [b for b in doc.get("blocks", []) if "xref" in b and "parent" not in b["xref"]]
    if len(tops) != 1 or tops[0]["xref"].get("relative") != "veri/plan.dxf" \
            or tops[0]["xref"].get("digest") != sha(package / "veri/plan.dxf"):
        problems.append(f"dış başvurunun bağı {[t['xref'] for t in tops]}")
    files = [e.get("file") for e in doc["entities"] if e.get("kind") == "image"]
    if files != ["veri/logo.png"] or sha(package / "veri/logo.png") != sha(FIX / "interaction/v1/logo.png"):
        problems.append(f"resmin bağı {files}")
    left = [(x["kind"], x["why"]) for x in m.get("left", [])]
    if left != [("xref", "missing"), ("font", "substituted")]:
        problems.append(f"manifestin kalanları {left}")
    return problems


def main():
    out = Path(tempfile.mkstemp(suffix=".json")[1])
    env = dict(os.environ, KENTOS_PACKAGE_OUT=str(out), CARGO_BUILD_JOBS="3")
    run = subprocess.run(["cargo", "test", "-q", "-p", "kentos-headless", "--test", "headless",
                          "a_project_is_packed"], cwd=ROOT, env=env)
    if run.returncode != 0:
        print("başsız sunucunun paket testi düştü", file=sys.stderr)
        return 1
    package = Path(json.loads(out.read_text("utf-8"))["package"])
    problems = []
    found = sorted(str(p.relative_to(package)) for p in package.rglob("*") if p.is_file())
    want = sorted(["kadastro.dwg", "paket.json", *SOURCES])
    if found != want:
        problems.append(f"paketin dosyaları {found} ≠ {want}")
    for rel, src in SOURCES.items():
        p = package / rel
        if p.is_file() and sha(p) != sha(src):
            problems.append(f"{rel} kaynağıyla aynı değil")
    doc = held(package / "kadastro.dwg")
    files = [e.get("file") for e in doc["entities"] if "file" in e]
    if files != ["veri/logo.png", "veri/logo.png", "/yok/kayip.jpg", "veri/rgb.png"]:
        problems.append(f"bağlı dosyalar {files}")
    for f in files:
        if not f.startswith("/") and not (package / f).is_file():
            problems.append(f"{f} paketin içinde yok")
    sources = doc["settings"]["sources"]
    gp = next((s for s in sources if s["kind"] == "geopackage"), None)
    db = next((s for s in sources if s["kind"] == "postgis"), None)
    if gp is None or "relative" in gp or not gp["path"].endswith("/kadastro.gpkg"):
        problems.append(f"önceki katmanın bağı değişti: {gp}")
    if db is None or db["path"] != "postgresql://cbs@veri.belediye.local/kent" or "relative" in db:
        problems.append(f"veritabanının bağı değişti: {db}")
    manifest_problems_, manifest = manifest_problems(package, "kadastro.dwg")
    problems += manifest_problems_
    kinds = {f["path"]: (f["kind"], f["links"]) for f in manifest.get("files", [])}
    if kinds != {"veri/logo.png": ("picture", 2), "veri/rgb.png": ("picture", 1), "veri/rgb.pgw": ("sidecar", 1)}:
        problems.append(f"manifestin dosyaları {kinds}")
    problems += transmittal()
    if problems:
        print("; ".join(problems), file=sys.stderr)
        return 1
    print(f"Paket tutarlı, manifestiyle; dış başvurulu paket de: {len(SOURCES)} kopya kaynaklarıyla bayt bayt aynı, "
          "bağlar paketin içinde, kalanlar olduğu gibi")
    return 0


if __name__ == "__main__":
    sys.exit(main())
