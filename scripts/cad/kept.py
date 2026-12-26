#!/usr/bin/env python3
"""What a save keeps of a CAD file (docs/adr/9510).

Every DWG and DXF given (by default the repository's fixtures and samples) is opened and saved by the `kept` example of
kentos-headless, once with nothing changed and once with one object moved, one added and one removed, and the saved
file's records are compared with the source's by their handles. The tables say, by kind, how many records the source
has, how many the save has and how many are there as they were. A DXF saved is also read by ezdxf, whose audit must
find nothing the source does not have.

    python3 scripts/cad/kept.py [--whole] [--as VERSION] [--files FILE...] [--json OUT] [--against BEFORE]

`--whole` measures the file written from the drawing alone, which is what a save did before.
`--as AC1015` makes a DWG of that version of each DXF first and measures that one: how a version keeps every kind of
object (`scripts/fixtures/dxf_kinds_drawing.py`). The DWG is made and read by the one codec, so what it reads and
writes wrong alike is not seen here.
`--against` compares with an earlier `--json`, file by file: records lost or won, audit findings more or fewer.
Run it with a Python that has ezdxf for the audit; without one the audit is left out and said.
"""

from __future__ import annotations

import argparse
import collections
import json
import pathlib
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
PLACES = ["fixtures", "samples"]


def drawings() -> list[pathlib.Path]:
    out = []
    for place in PLACES:
        for kind in ("*.dwg", "*.dxf"):
            out += sorted((ROOT / place).rglob(kind))
    return out


def run(files: list[pathlib.Path], out: pathlib.Path, *flags: str) -> list[dict]:
    done = subprocess.run(
        ["cargo", "run", "-q", "--offline", "-p", "kentos-headless", "--example", "kept", "--",
         *flags, "--out", str(out), *map(str, files)],
        cwd=ROOT, stdout=subprocess.PIPE, text=True,
    )
    if done.returncode:
        raise SystemExit(f"the kept example stopped with {done.returncode}")
    return [json.loads(line) for line in done.stdout.splitlines() if line.startswith("{")]


def audit(path: pathlib.Path) -> dict[str, int] | None:
    try:
        import ezdxf
        from ezdxf import recover
    except ImportError:
        return None
    try:
        doc, first = recover.readfile(str(path))
        found = doc.audit()
    except Exception as e:  # What the audit itself stumbles on is a finding too: the source's is compared with it.
        return {f"unreadable: {type(e).__name__}: {e}": 1}
    return dict(collections.Counter(f"{e.code}" for e in [*first.errors, *first.fixes, *found.errors, *found.fixes]))


def table(rows: list[dict]) -> None:
    kinds: dict[str, list[int]] = collections.defaultdict(lambda: [0, 0, 0])
    for r in rows:
        for kind, counts in r.get("lost", {}).items():
            for i, n in enumerate(counts):
                kinds[kind][i] += n
    for kind, (was, now, same) in sorted(kinds.items(), key=lambda k: k[1][2] - k[1][0]):
        print(f"  {kind:40} {was:8} {now:8} {same:8}")


def told(r: dict) -> str:
    """A file's result in a few words."""
    if "refused" in r:
        return f"refused: {r['refused']}"
    found = sum(r["audit"]["saved"].values()) if "audit" in r else "-"
    return f"{r['same']}/{r['records']} records, audit {found}"


def named(r: dict) -> str:
    """The repository's file by its path; another's, or a DWG made here, by its name."""
    path = pathlib.Path(r["file"])
    return str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else path.name


def against(before: dict, now: dict) -> None:
    for name in now:
        old = {named(r): r for r in before.get(name, [])}
        moved = 0
        for r in now[name]:
            file = named(r)
            was = old.get(file)
            if was is None:
                print(f"  {name} {file}: new, {told(r)}")
            elif told(was) != told(r):
                moved += 1
                print(f"  {name} {file}: {told(was)} → {told(r)}")
                if "lost" in was and "lost" in r:
                    for kind in sorted({*was["lost"], *r["lost"]}):
                        a, b = was["lost"].get(kind), r["lost"].get(kind)
                        if a != b:
                            print(f"      {kind}: {a or 'kept'} → {b or 'kept'}")
        print(f"{name}: {moved} files moved")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--whole", action="store_true")
    parser.add_argument("--files", nargs="*", type=pathlib.Path)
    parser.add_argument("--as", dest="version")
    parser.add_argument("--json", type=pathlib.Path)
    parser.add_argument("--against", type=pathlib.Path)
    args = parser.parse_args()
    files = [f.resolve() for f in args.files] if args.files else drawings()
    flags = [*(["--whole"] if args.whole else []), *(["--as", args.version] if args.version else [])]
    everything = {}
    for name, change in (("untouched", []), ("edited", ["--edit"])):
        with tempfile.TemporaryDirectory() as out:
            rows = run(files, pathlib.Path(out), *flags, *change)
            worse = []
            for r in rows:
                made = pathlib.Path(r.get("saved") or "-")
                if made.suffix.lower() == ".dxf":
                    was, now = audit(pathlib.Path(r["file"])), audit(made)
                    if was is None or now is None:
                        worse = None
                        break
                    r["audit"] = {"source": was, "saved": now}
                    more = sorted(code for code, n in now.items() if n > was.get(code, 0))
                    if more:
                        worse.append((r["file"], more))
        everything[name] = rows
        kept = [r for r in rows if "refused" not in r]
        records, same = sum(r["records"] for r in kept), sum(r["same"] for r in kept)
        print(f"{name}: {len(kept)} of {len(rows)} files saved, {same} of {records} records as they were")
        print(f"  {'kind':40} {'source':>8} {'saved':>8} {'same':>8}")
        table(rows)
        for r in rows:
            if "refused" in r:
                print(f"  {pathlib.Path(r['file']).name}: {r['refused']}")
        if worse is None:
            print("  ezdxf is not installed: no audit")
        else:
            print(f"  ezdxf audit: {len(worse)} files worse than their source")
            for file, codes in worse:
                print(f"    {pathlib.Path(file).name}: {', '.join(codes)}")
    if args.against:
        against(json.loads(args.against.read_text(encoding="utf-8")), everything)
    if args.json:
        args.json.write_text(json.dumps(everything, ensure_ascii=False, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
