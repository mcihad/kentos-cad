"""The shared product command cases (fixtures/commands/v1) through the typed
Python layer: every step's input read into its generated type, sent by the
wrapper, its answer read back into the generated types and written again,
then compared with the case, as the desktop
(crates/native/application/tests/all/fixtures.rs) compares it.
The format is in fixtures/commands/README.md.

One difference is by design: JSON carries no NaN or ±∞, so a step whose
`nonFinite` puts them into the input is refused here by the SDK before it
reaches the command (`InvalidInput`, `not_finite`), and nothing is written.
"""

from __future__ import annotations

import collections
import json
import keyword
import os
import math
import re
import hashlib
import importlib.util
import shutil
import tempfile
import unittest
from pathlib import Path
from typing import Any

# STAC searches are answered from the recorded folder (docs/adr/0528 §2): no network in a shared case. The native
# module reads the variable when it loads, so it is set before the import.
os.environ.setdefault("KENTOS_STAC_RECORDED", str(Path(__file__).resolve().parents[2] / "fixtures/services/v1/stac"))

# The geoid models and velocity grids of the shared cases (docs/adr/0631), as a device's grid folder keeps them: under
# their SHA-256. The native module reads `KENTOS_GRID_DIR` when a call names one.
_GRIDS = Path(tempfile.mkdtemp(prefix="kentos-grids-"))
for _f in (Path(__file__).resolve().parents[2] / "fixtures/geoid/v1").iterdir():
    _bytes = _f.read_bytes()
    (_GRIDS / f"{hashlib.sha256(_bytes).hexdigest()}{_f.suffix}").write_bytes(_bytes)
os.environ["KENTOS_GRID_DIR"] = str(_GRIDS)

import kentos.cad as cad  # noqa: E402
import kentos.cad._runtime as cad_runtime  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
# The catalog's queries: commands that write nothing (docs/adr/0741 §1).
QUERIES = {
    c["id"]
    for c in json.loads((ROOT / "catalog/v1/commands.json").read_text("utf-8"))["commands"]
    if c.get("effect") == "query"
}
# Read the actual persisted metadata, independently of the command being tested.
_KCAD_SPEC = importlib.util.spec_from_file_location("command_case_kcad", ROOT / "tools/kcad/kcad.py")
assert _KCAD_SPEC is not None and _KCAD_SPEC.loader is not None
_KCAD = importlib.util.module_from_spec(_KCAD_SPEC)
_KCAD_SPEC.loader.exec_module(_KCAD)
# `KENTOS_CASES_ONLY=cad.rasters,cad.walls` runs only the files whose names hold one of the words (the desktop's rule).
ONLY = [w for w in os.environ.get("KENTOS_CASES_ONLY", "").split(",") if w]
FILES = sorted(p for p in (ROOT / "fixtures/commands/v1").glob("*.json") if not ONLY or any(w in p.name for w in ONLY))
# The folder `$tmp:name` files are written in (a command that writes a file, docs/adr/0517): the run's own.
TMP = Path(tempfile.mkdtemp(prefix="kentos-cases-"))


def kml_styles(text: str) -> dict[str, Any]:
    """A KML file's styles and its placemarks' (docs/adr/9112 §4), as the Rust runner sums them up: each style's icon
    colour and scale, line colour and width, polygon colour, fill and outline as written; each placemark's style URL."""
    import xml.etree.ElementTree as ET

    k = "{http://www.opengis.net/kml/2.2}"
    root = ET.fromstring(text)

    def text_of(node: Any, name: str) -> str | None:
        found = node.find(k + name)
        return None if found is None else (found.text or "")

    styles: dict[str, Any] = {}
    for st in root.iter(k + "Style"):
        entry: dict[str, Any] = {}
        icon, line, poly = st.find(k + "IconStyle"), st.find(k + "LineStyle"), st.find(k + "PolyStyle")
        if icon is not None:
            entry["icon"] = {"color": text_of(icon, "color"), "scale": text_of(icon, "scale")}
        if line is not None:
            entry["line"] = {"color": text_of(line, "color"), "width": text_of(line, "width")}
        if poly is not None:
            entry["poly"] = {"color": text_of(poly, "color"), "fill": text_of(poly, "fill"), "outline": text_of(poly, "outline")}
        styles[st.get("id") or ""] = entry
    placemarks = [text_of(p, "styleUrl") for p in root.iter(k + "Placemark")]
    return {"styles": styles, "placemarks": placemarks}


def paths(value: str) -> str:
    """`$fixture:` and `$tmp:` paths made absolute, anywhere in a text."""
    value = re.sub(r"\$fixture:(\S+)", lambda m: str(ROOT / "fixtures" / m.group(1)), value)
    return re.sub(r"\$tmp:(\S+)", lambda m: str(TMP / m.group(1)), value)


class Case:
    def __init__(self, command: str, setup: dict[str, Any], steps: list[dict[str, Any]], at: str) -> None:
        self.wrapper = cad.command(command)
        # A bound layer's file in the setup is a fixture's path (docs/adr/0503).
        setup_text = re.sub(r"\$fixture:([^\s\"]+)", lambda m: str(ROOT / "fixtures" / m.group(1)), json.dumps(setup))
        # A file the case puts in its own folder (a map work item's moved file, docs/adr/1201 §1), as the desktop's
        # runner fills it in.
        setup_text = re.sub(r"\$tmp:([^\s\"]+)", lambda m: json.dumps(str(TMP / m.group(1)))[1:-1], setup_text)
        if setup.get("version") == 2:
            # A drawing of the file's v2 form carries its objects' persistent ids (docs/adr/0576 §3): written by the
            # independent KCAD v2 writer, then opened as a file.
            import sys

            sys.path.insert(0, str(ROOT / "scripts/fixtures"))
            import kcad_v2_reference as kr

            # The header names the extensions the drawing uses (a zoning sign's `symbolOf`, a pen, a symbol's size).
            content = json.loads(setup_text)
            self.doc = cad.Document.from_bytes(kr.container(kr.document(content), extensions=kr.extensions_of(content)))
        else:
            self.doc = cad.Document.from_bytes(setup_text.encode())
        info = self.doc.info()
        assert not info.dirty and not info.can_undo, f"{at}: the setup is not clean"
        self.steps = steps
        self.at = at
        self.revisions: dict[str, str] = {}
        self.uids: dict[str, str] = {}
        # Block ids taken by `captureBlock`, and the setup's (docs/adr/0144).
        self.blocks: dict[str, str] = {}
        self.setup_blocks = [b.id for b in self.doc.blocks()]
        # The layer the last command added or would add (`$layer`, docs/adr/0208 §15).
        self.layer: str | None = None
        # The layers the last command that added any added or would add, by their number (`$layer:1` …, docs/adr/0210 §11).
        self.fresh: list[str] = []

    def held(self) -> tuple[str, bool, bool, bool]:
        """What a step that writes nothing leaves as it was: the revision, the dirty flag, undo and redo."""
        i = self.doc.info()
        return (i.revision, i.dirty, i.can_undo, i.can_redo)

    def layer_ids(self) -> set[str]:
        out: set[str] = set()
        stack = list(json.loads(self.doc._session.layers()))
        while stack:
            node = stack.pop()
            out.add(node["id"])
            stack.extend(node.get("children") or [])
        return out

    def slots(self) -> dict[int, cad.Record]:
        return {r.entity.id: r for r in self.doc.entities(page_size=10_000)}

    def block_named(self, name: str) -> cad.BlockDefinition | None:
        """The drawing's block of that name, Turkish case folded."""
        key = fold(name)
        return next((b for b in self.doc.blocks() if fold(b.name) == key), None)

    def fill(self, value: Any, at: str) -> Any:
        if isinstance(value, str):
            # “$$…” is the text “$…” itself (a change set's reference to a step, docs/adr/0253 §8).
            if value.startswith("$$"):
                return value[1:]
            # Whatever the command gives (compared by `same`).
            if value == "$any":
                return value
            # A fixture file's absolute path, anywhere in a text (docs/adr/0257 §3).
            if "$fixture:" in value or "$tmp:" in value:
                return paths(value)
            if value.startswith("$blockOf:"):
                block = self.block_named(value[len("$blockOf:"):])
                assert block is not None, f"{at}: {value}: no such block"
                return block.id
            if value.startswith("$block:"):
                return self.blocks[value[len("$block:"):]]
            if value.startswith("$uidOf:") and value[len("$uidOf:"):].isdigit():
                slot = int(value[len("$uidOf:"):])
                record = self.slots().get(slot)
                assert record is not None, f"{at}: no object in slot {slot}"
                return record.uid
            if "$uidOf:" in value:
                # Inside a text (a finding's key names its objects, docs/adr/0732 §1): each `$uidOf:12` its slot's id.
                slots = self.slots()

                def uid_of(m: re.Match[str]) -> str:
                    record = slots.get(int(m.group(1)))
                    assert record is not None, f"{at}: no object in slot {m.group(1)}"
                    return record.uid

                return re.sub(r"\$uidOf:(\d+)", uid_of, value)
            if value.startswith("$constraint:"):
                # The drawing's constraint at this place now (docs/adr/0335).
                k = int(value[len("$constraint:"):])
                constraints = self.doc.constraints().get("constraints", [])
                assert k < len(constraints), f"{at}: {value}: no constraint {k}"
                return constraints[k]["id"]
            if value.startswith("$array:"):
                # The drawing's associative array at this place now (docs/adr/0301).
                k = int(value[len("$array:"):])
                arrays = self.doc.arrays()
                assert k < len(arrays), f"{at}: {value}: no array {k}"
                return arrays[k]["id"]
            if "$uid:" in value:
                return re.sub(r"\$uid:([A-Za-z0-9_-]+)", lambda m: self.uids[m.group(1)], value)
            if value.startswith("$layer:"):
                k = int(value[len("$layer:"):])
                assert 1 <= k <= len(self.fresh), f"{at}: {value}: the last command added {len(self.fresh)} layers"
                return self.fresh[k - 1]
            if value == "$layer":
                assert self.layer is not None, f"{at}: $layer: no command added a layer"
                return self.layer
            if value.startswith("$"):
                name = value[1:]
                return self.doc.revision if name == "current" else self.revisions[name]
            return value
        if isinstance(value, list):
            return [self.fill(v, at) for v in value]
        if isinstance(value, dict):
            return {k: self.fill(v, at) for k, v in value.items()}
        return value

    def run(self) -> None:
        for i, step in enumerate(self.steps):
            at = f"{self.at} › {i + 1} {step['op']}"
            before = self.doc.revision
            op = step["op"]
            if op in ("validate", "plan", "execute"):
                self.command(step, at)
            elif op in ("undo", "redo"):
                label = self.doc.undo() if op == "undo" else self.doc.redo()
                if "returns" in step:
                    assert label == step["returns"], f"{at}: returned {label!r}"
            elif op == "reopen":
                # The project saved as a .kcad file and opened again (docs/adr/1260 §5): what follows runs on what the
                # file keeps, the undo chain gone.
                self.doc = cad.Document.from_bytes(self.doc.to_bytes())
                before = self.doc.revision
            elif op == "captureRevision":
                self.revisions[step["as"]] = self.doc.revision
            elif op == "captureUid":
                self.uids[step["as"]] = self.slots()[step["id"]].uid
            elif op == "captureCasework":
                # A kitchen run's id, by its place in the drawing's runs (docs/adr/0727 §6).
                _, snapshot = _KCAD.read(self.doc.to_bytes())
                self.uids[step["as"]] = snapshot["casework"][step.get("index", 0)]["id"]
            elif op == "copyFile":
                # A file changed by someone else between two steps (another program's edit of a bound table, docs/adr/0538).
                assert step["to"].startswith("$tmp:"), f"{at}: “to” is not a $tmp: file"
                target = Path(paths(step["to"]))
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(paths(step["from"]), target)
            elif op == "moveFile":
                # A file moved, deleted or put back between two steps (a source not where its link says, docs/adr/0740).
                assert step["from"].startswith("$tmp:") and step["to"].startswith("$tmp:"), f"{at}: not $tmp: files"
                target = Path(paths(step["to"]))
                target.parent.mkdir(parents=True, exist_ok=True)
                os.replace(paths(step["from"]), target)
            elif op == "readFile":
                # A file a command wrote, read back (docs/adr/9106): its text whole, its JSON, or its Windows-1254 text.
                data = Path(paths(step["from"])).read_bytes()
                kind = step.get("as", "text")
                if kind == "json":
                    got: Any = json.loads(data)
                elif kind == "windows1254":
                    got = data.decode("cp1254")
                elif kind == "kmlStyles":
                    got = kml_styles(data.decode("utf-8"))
                else:
                    got = data.decode("utf-8")
                # With `within`, its numbers within it (a position the reference moves by another pipeline).
                same(got, step["returns"], f"{at}: {step['from']}", step.get("within"))
            elif op == "captureBlock":
                block = self.block_named(step["name"])
                assert block is not None, f"{at}: no block {step['name']}"
                self.blocks[step["as"]] = block.id
            else:
                raise AssertionError(f"{at}: unknown op {op}")
            self.check(step.get("expect"), before, at, step.get("within"))

    def command(self, step: dict[str, Any], at: str) -> None:
        # A step may run another command first (a dimension tied before it is broken, docs/adr/0296).
        wrapper = cad.command(step["command"]) if "command" in step else self.wrapper
        filled = self.fill(step["input"], at)
        if wrapper.id == "cad.arch.ifc" and isinstance(filled, dict) and filled.get("compartments") is None:
            # The cases are the command's; this host gives a call without compartments the standards package's
            # (docs/adr/8088), so the case's "none given" is said as none.
            filled = {**filled, "compartments": []}
        try:
            typed = wrapper.input_type.from_json(filled)
        except (cad.DecodeError, KeyError, TypeError) as e:
            self.untyped(step, wrapper, filled, at, e)
            return
        if "nonFinite" in step:
            put_non_finite(typed, step["nonFinite"])
            before = self.doc.revision
            try:
                wrapper.run(self.doc, typed, op=step["op"])
            except cad.InvalidInput as e:
                assert e.code == "not_finite", f"{at}: {e}"
            else:
                raise AssertionError(f"{at}: a non-finite number crossed the JSON boundary")
            assert self.doc.revision == before, f"{at}: written"
            return
        layers_before = self.layer_ids()
        held = self.held()
        if step.get("relaxConstraints"):
            # The write relaxes the constraints (docs/adr/0337 §1).
            with self.doc.relaxed():
                outcome = wrapper.run(self.doc, typed, op=step["op"])
        else:
            outcome = wrapper.run(self.doc, typed, op=step["op"])
        got = wire(outcome)
        # A plan, a validation, a query's execute and a refused one leave the drawing as it was (docs/adr/0741 §1).
        why = writes_nothing(step, wrapper, got)
        if why:
            assert self.held() == held, f"{at}: {why} çizimi değiştirdi: önce {held}, sonra {self.held()}"
        want = json.loads(json.dumps(step["result"]))
        if want == "$any":
            # A step that only prepares the case (a dimension tied before the command, docs/adr/0296): any answer.
            return
        # `$layer:K`: the layers the command added (execute) or would add (plan), ids the tree did not have, by their
        # number (docs/adr/0210 §11); a command that adds none leaves the last ones.
        fresh = sorted({s for s in strings(got) if re.fullmatch(r"layer-\d+", s) and s not in layers_before}, key=lambda s: int(s[6:]))
        if fresh:
            after = self.layer_ids()
            wrong = [f for f in fresh if (f in after) != (step["op"] == "execute")]
            assert not wrong, f"{at}: new layers {wrong} {'missing from' if step['op'] == 'execute' else 'in'} the tree"
            self.fresh = fresh
        # `$layer`: the layer the command added (execute) or would add (plan): an id the tree did not have.
        for path in (("output", "layer"), ("output", "node", "id")):
            w: Any = want
            g: Any = got
            for part in path:
                w = w.get(part) if isinstance(w, dict) else None
                g = g.get(part) if isinstance(g, dict) else None
            if w != "$layer":
                continue
            fresh = (
                isinstance(g, str)
                and re.fullmatch(r"layer-\d+", g) is not None
                and g not in layers_before
                and (g in self.layer_ids()) == (step["op"] == "execute")
            )
            assert fresh, f"{at}: {'.'.join(path)}: {g!r} is not a new layer's id"
            self.layer = g
        if want.get("output", {}) and isinstance(want.get("output"), dict) and want["output"].get("uid") == "$uid":
            uid = got["output"]["uid"]
            slot = got["output"]["id"]
            assert self.slots()[slot].uid == uid, f"{at}: output.uid {uid} is not slot {slot}'s"
            want["output"]["uid"] = uid
        # “$uid” in a list of ids (cad.records.create, docs/adr/0410): each the persistent id of the slot beside it.
        wanted = want.get("output") if isinstance(want.get("output"), dict) else {}
        if isinstance(wanted.get("uids"), list) and "$uid" in wanted["uids"]:
            slots = self.slots()
            for i, w in enumerate(wanted["uids"]):
                if w != "$uid":
                    continue
                uid, slot = got["output"]["uids"][i], got["output"]["ids"][i]
                assert slots[slot].uid == uid, f"{at}: output.uids[{i}] {uid} is not slot {slot}'s"
                wanted["uids"][i] = uid
        # “$uid” in `added` (cad.sensors.ingest, docs/adr/0646 §4): each the persistent id of an object the drawing holds.
        if isinstance(wanted.get("added"), list) and "$uid" in wanted["added"]:
            held = {r.uid for r in self.slots().values()}
            for i, w in enumerate(wanted["added"]):
                if w != "$uid":
                    continue
                uid = got["output"]["added"][i]
                assert uid in held, f"{at}: output.added[{i}] {uid} is not an object of the drawing"
                wanted["added"][i] = uid
        same(got, self.fill(want, at), f"{at}: result", step.get("within"), bool(step.get("relative")))

    def untyped(self, step: dict[str, Any], wrapper: Any, filled: Any, at: str, why: Exception) -> None:
        """A step whose input is not of the command's type (an assignment without its target's kind, docs/adr/1130),
        or whose old `zs` is not one per vertex, which points cannot hold (docs/adr/9407 decision 16): the typed layer
        cannot build it, so a program using it never sends it. Only a refusal for `invalid_input` or
        `invalid_elevations` may be such a step; the input as it is goes to the host, whose answer must be the case's
        and write nothing."""
        want = json.loads(json.dumps(step["result"]))
        refused = (
            isinstance(want, dict)
            and want.get("status") == "failed"
            and want.get("error", {}).get("code") in ("invalid_input", "invalid_elevations")
        )
        assert refused, f"{at}: the typed layer cannot read the input ({type(why).__name__}: {why})"
        held = self.held()
        answer = self.doc._command(wrapper.id, wrapper.version, step["op"], filled)
        got = wire(cad_runtime.outcome(wrapper.id, answer, None))
        assert self.held() == held, f"{at}: ret çizimi değiştirdi: önce {held}, sonra {self.held()}"
        same(got, self.fill(want, at), f"{at}: result")

    def check(self, expect: dict[str, Any] | None, before: str, at: str, within: float | None = None) -> None:
        if not expect:
            return
        info = self.doc.info()
        for key, want in expect.items():
            if key == "ids":
                same([r.entity.id for r in self.doc.entities(page_size=10_000)], want, f"{at}: ids")
            elif key == "entities":
                slots = self.slots()
                for slot, entity in want.items():
                    record = slots.get(int(slot))
                    same(None if record is None else record.entity.to_json(), self.block_ids(entity, at), f"{at}: object {slot}", within)
            elif key == "fields":
                # Only the fields named of each object, each whole (docs/adr/0257 §3); a Z by its point's name
                # (`field_of`).
                slots = self.slots()
                for slot, fields in want.items():
                    record = slots.get(int(slot))
                    assert record is not None, f"{at}: no object in slot {slot}"
                    data = record.entity.to_json()
                    for k, v in fields.items():
                        same(field_of(data, k), self.block_ids(v, at), f"{at}: object {slot}.{k}", within)
            elif key == "nodes":
                # Only the fields named of each layer-tree node; `parent` the group it is in (docs/adr/0257 §3).
                found: dict[str, tuple[dict[str, Any], str | None]] = {}
                stack = [(n, None) for n in json.loads(self.doc._session.layers())]
                while stack:
                    node, parent = stack.pop()
                    found[node["id"]] = (node, parent)
                    stack.extend((c, node["id"]) for c in node.get("children") or [])
                for id, fields in want.items():
                    assert id in found, f"{at}: no node {id}"
                    node, parent = found[id]
                    for k, v in fields.items():
                        same(parent if k == "parent" else node.get(k), v, f"{at}: node {id}.{k}")
            elif key in ("canUndo", "canRedo", "dirty"):
                flag = {"canUndo": info.can_undo, "canRedo": info.can_redo, "dirty": info.dirty}[key]
                assert flag == want, f"{at}: {key} {flag}"
            elif key == "revision":
                moved = "same" if self.doc.revision == before else "changed"
                assert moved == want, f"{at}: revision {moved}"
            elif key == "uids":
                slots = self.slots()
                for slot, name in want.items():
                    uid = slots[int(slot)].uid
                    if name == "new":
                        assert uid not in self.uids.values(), f"{at}: {slot} is not new"
                    else:
                        assert self.uids[name] == uid, f"{at}: {slot} is not {name}"
            elif key == "blocks":
                got = []
                for b in self.doc.blocks():
                    data = b.to_json()
                    data.pop("id")
                    got.append(data)
                # An insert names a block whose id the case cannot know by `$blockOf:Ad` (docs/adr/0316 §3).
                same(got, self.block_ids(want, at), f"{at}: blocks")
            elif key == "constraintKinds":
                # The drawing's constraints' kinds in order and its parameters (docs/adr/0337).
                got_kinds = [k["rule"]["kind"] for k in self.doc.constraints().get("constraints", [])]
                same(got_kinds, want, f"{at}: constraintKinds")
            elif key == "parameters":
                same(self.doc.constraints().get("parameters", []), want, f"{at}: parameters")
            elif key == "arrays":
                # The associative arrays in order, each without its id; the block and the items by `$blockOf:Ad` and
                # `$uidOf:12` (docs/adr/0300).
                got = []
                for a in self.doc.arrays():
                    a = dict(a)
                    a.pop("id")
                    got.append(a)
                same(got, self.block_ids(want, at), f"{at}: arrays")
            elif key == "dimensionSets":
                # Every persisted recipe field, including identities, row places,
                # suppressed segments and broken sources (docs/adr/0695).
                _, snapshot = _KCAD.read(self.doc.to_bytes())
                same(snapshot.get("dimensionSets", []), self.fill(want, at), f"{at}: dimensionSets", within)
            elif key == "casework":
                # The drawing's kitchen runs in order, each without its id (docs/adr/0727 §5).
                _, snapshot = _KCAD.read(self.doc.to_bytes())
                got = [{k: v for k, v in r.items() if k != "id"} for r in snapshot.get("casework", [])]
                same(got, self.fill(want, at), f"{at}: casework", within)
            elif key == "blockFields":
                # Only the fields named of each block by its name; `$inserts` the names of the blocks its inserts
                # place, `$count` how many objects it has (docs/adr/0726 §2).
                for name, fields in want.items():
                    block = self.block_named(name)
                    assert block is not None, f"{at}: no block {name}"
                    data = block.to_json()
                    for k, v in fields.items():
                        if k == "$inserts":
                            names = {b.id: b.to_json()["name"] for b in self.doc.blocks()}
                            have = [names.get(e["block"]) for e in data.get("entities", []) if e.get("kind") == "insert"]
                        elif k == "$count":
                            have = len(data.get("entities", []))
                        else:
                            have = data.get(k)
                        same(have, v, f"{at}: {name}.{k}", within)
            elif key == "blockIds":
                for name, id in want.items():
                    block = self.block_named(name)
                    assert block is not None, f"{at}: no block {name}"
                    if id == "new":
                        assert block.id not in self.setup_blocks and block.id not in self.blocks.values(), f"{at}: {name} is not new"
                    else:
                        assert block.id == self.fill(id, at), f"{at}: {name} is {block.id}"
            elif key == "layers":
                # The layer tree, every node whole; `$layer` the one a command added (docs/adr/0208 §15).
                same(json.loads(self.doc._session.layers()), self.fill(want, at), f"{at}: layers")
            elif key == "connections":
                # The project's connections (docs/adr/0208 §2).
                settings = json.loads(self.doc._session.summary())["settings"]
                same(settings.get("connections", []), want, f"{at}: connections")
            elif key == "networks":
                # The project's networks (docs/adr/0209 §2).
                settings = json.loads(self.doc._session.summary())["settings"]
                same(settings.get("networks", []), want, f"{at}: networks")
            elif key in ("activeLayer", "name"):
                # The active layer and the drawing's name (docs/adr/0248 §2, §5).
                same(json.loads(self.doc._session.summary())[key], self.fill(want, at), f"{at}: {key}")
            elif key == "settings":
                # The project's settings, only the keys given; an absent one is None (docs/adr/0248).
                settings = json.loads(self.doc._session.summary())["settings"]
                for k, v in want.items():
                    same(settings.get(k), self.fill(v, at), f"{at}: settings.{k}")
            elif key == "styleNames":
                # The text and dimension styles without their ids: a new one's is a UUIDv7 (docs/adr/0312 §3).
                settings = json.loads(self.doc._session.summary())["settings"]
                strip = lambda rows: [{k: v for k, v in r.items() if k != "id"} for r in rows]
                got = {"text": strip(settings.get("textStyles", [])), "dimension": strip(settings.get("dimensionStyles", []))}
                same(got, want, f"{at}: styleNames")
            elif key == "sheets":
                # The sheet book's sheets as the command lists them (docs/adr/0252 §2).
                same(json.loads(self.doc._session.summary())["sheets"], want, f"{at}: sheets")
            elif key in ("plotProfiles", "sheetProfiles"):
                # The book's plot profiles, and the profile each sheet's plot settings name (docs/adr/1130), as the
                # saved file holds them (tools/kcad/kcad.py): no book, no profiles.
                _, snapshot = _KCAD.read(self.doc.to_bytes())
                book = (snapshot.get("sheets") or {}).get("book") or {}
                if key == "plotProfiles":
                    got = book.get("plotProfiles", [])
                else:
                    got = {s["id"]: ((s.get("plot") or {}).get("settings") or {}).get("profile") for s in book.get("sheets", [])}
                same(got, want, f"{at}: {key}")
            elif key in ("homeView", "origin"):
                # Where the view opens and the drawing's anchor (docs/adr/0256 §1).
                same(json.loads(self.doc._session.summary())[key], want, f"{at}: {key}")
            elif key == "library":
                # The project's style library, each item's id, kind, name and path (docs/adr/0314 §3).
                same(json.loads(self.doc._session.summary())["library"], want, f"{at}: library")
            elif key == "xrefs":
                # A named definition's external reference without its objects' ids (docs/adr/0351 §2).
                for name, w in want.items():
                    block = self.block_named(name)
                    got = None
                    if block is not None:
                        got = block.to_json().get("xref")
                        if isinstance(got, dict):
                            got = {k: v for k, v in got.items() if k != "objects"}
                    same(got, self.block_ids(w, at), f"{at}: {name} dış başvurusu")
            elif key == "road":
                # A road project's terrain surfaces' definitions (plan/road.md Y2.3); None: none.
                settings = json.loads(self.doc._session.summary())["settings"]
                road = settings.get("road")
                # What the road commands drew (docs/adr/0911 §1) is compared only where a case names it.
                if isinstance(road, dict) and not (isinstance(want, dict) and ("drawings" in want or "autoRebuild" in want)):
                    road = {k: v for k, v in road.items() if k not in ("drawings", "autoRebuild")} or None
                same(road, want, f"{at}: road", within)
            elif key == "linearEvents":
                # The project's links of event layers to their routes (docs/adr/0569 §2).
                settings = json.loads(self.doc._session.summary())["settings"]
                same(settings.get("linearEvents", []), want, f"{at}: linearEvents")
            elif key == "addressLocators":
                # The project's address data (docs/adr/0229 §2).
                settings = json.loads(self.doc._session.summary())["settings"]
                same(settings.get("addressLocators", []), want, f"{at}: addressLocators")
            elif key == "shapes":
                # An area's shape whatever corner its rings start from (docs/adr/0622 §9).
                slots = self.slots()
                for slot, w in want.items():
                    record = slots.get(int(slot))
                    assert record is not None, f"{at}: no object in slot {slot}"
                    # A corner's Z is compared where the case gives the corners theirs (docs/adr/9407 decision 50).
                    with_z = any(isinstance(c, list) and len(c) == 3 for c in w.get("corners") or [])
                    same(shape_summary(record.entity.to_json(), with_z), w, f"{at}: object {slot} shape")
            else:
                raise AssertionError(f"{at}: unknown expectation {key}")

    def block_ids(self, value: Any, at: str) -> Any:
        """An expected object with its block ids (`$blockOf:Ad`, `$block:name`) and the persistent ids of the objects it
        names (`$uidOf:12`: a linked text's object, docs/adr/0175 §4; `$uid:name`: a captured one, a relation's
        parent, docs/adr/0405) and an external reference's source file (`$fixture:`, docs/adr/0348) filled in; nothing else
        is a placeholder."""
        if isinstance(value, str):
            placeholder = (
                value.startswith(("$blockOf:", "$block:", "$uidOf:", "$uid:", "$layer:", "$$"))
                or "$fixture:" in value
                or "$tmp:" in value
                or "$uidOf:" in value
            )
            return self.fill(value, at) if placeholder else value
        if isinstance(value, list):
            return [self.block_ids(v, at) for v in value]
        if isinstance(value, dict):
            return {k: self.block_ids(v, at) for k, v in value.items()}
        return value


def writes_nothing(step: dict[str, Any], wrapper: Any, got: dict[str, Any]) -> str | None:
    """Why the step must write nothing: its op, its refusal or the command's effect; None when it may write."""
    if step["op"] == "validate":
        return "doğrulama"
    if step["op"] == "plan":
        return "plan"
    if got.get("status") in ("failed", "conflict", "needsInput"):
        return "ret"
    if wrapper.id in QUERIES:
        return "sorgu"
    return None


def strings(value: Any) -> list[str]:
    """Every string in a JSON value."""
    if isinstance(value, str):
        return [value]
    if isinstance(value, list):
        return [s for v in value for s in strings(v)]
    if isinstance(value, dict):
        return [s for v in value.values() for s in strings(v)]
    return []


def fold(name: str) -> str:
    """A block name as names are compared: Turkish I (I → ı, İ → i), then lower case, character by character."""
    return "".join("ı" if c == "I" else "i" if c == "İ" else c.lower() for c in name)


def wire(outcome: cad.Outcome[Any]) -> dict[str, Any]:
    """The typed answer written back as the wire's CommandResult."""
    if outcome.error is not None:
        e = outcome.error
        error: dict[str, Any] = {"code": e.code, "message": e.message}
        if e.path is not None:
            error["path"] = e.path
        if e.revision is not None:
            error["revision"] = e.revision
        # The objects a refusal names (docs/adr/0253 §7), and whether trying again may help.
        if e.uids:
            error["uids"] = list(e.uids)
        if e.retryable:
            error["retryable"] = True
        # A constraint_conflict's bonds in the way (docs/adr/0780 §1).
        if e.bonds:
            error["bonds"] = [b.to_json() for b in e.bonds]
        return {"status": outcome.status, "error": error}
    notes = []
    for n in outcome.warnings:
        note: dict[str, Any] = {"code": n.code, "message": n.message}
        if n.path is not None:
            note["path"] = n.path
        notes.append(note)
    output = outcome.output.to_json() if outcome.output is not None else None
    return {"status": outcome.status, "output": output, "warnings": notes}


def shape_summary(entity: dict[str, Any], with_z: bool = False) -> dict[str, Any]:
    """An area's every ring corner sorted, its net area (to a millionth), its parts and holes: as the Rust runner's. A
    corner's Z rides with it where it has one and `with_z` asks for it (docs/adr/9407 decision 50)."""

    def ring(pts: Any) -> list[tuple[float, float, float | None]]:
        return [(p["x"], p["y"], p.get("z") if with_z else None) for p in pts or []]

    def area(r: list[tuple[float, float, float | None]]) -> float:
        if not r:
            return 0.0
        ox, oy = r[0][0], r[0][1]
        n = len(r)
        return abs(sum((r[i][0] - ox) * (r[(i + 1) % n][1] - oy) - (r[(i + 1) % n][0] - ox) * (r[i][1] - oy)
                       for i in range(n))) / 2.0

    outers = [ring(entity.get("pts"))]
    holes = [ring(h.get("pts")) for h in entity.get("holes") or []]
    for part in entity.get("parts") or []:
        outers.append(ring(part.get("pts")))
        holes.extend(ring(h.get("pts")) for h in part.get("holes") or [])
    net = sum(area(r) for r in outers) - sum(area(r) for r in holes)
    corners = sorted((p for r in outers + holes for p in r), key=lambda c: (c[0], c[1]))
    return {"corners": [[x, y] if z is None else [x, y, z] for x, y, z in corners], "area": round(net * 1e6) / 1e6,
            "parts": len(outers),
            "holes": len(holes)}


def field_of(data: dict[str, Any], name: str) -> Any:
    """An object's field a case names (`expect.fields`), None when it has none. A Z named without its point is named by
    the point (docs/adr/9407 decision 16): `p.z`, `a.z`, `b.z` the point's Z, None without one; `pts.z` the path's Zs,
    one per vertex (None for one without), None when no vertex has one."""
    if name == "pts.z":
        pts = data.get("pts")
        if isinstance(pts, list) and any("z" in p for p in pts):
            return [p.get("z") for p in pts]
        return None
    if name in ("p.z", "a.z", "b.z"):
        point = data.get(name[0])
        return point.get("z") if isinstance(point, dict) else None
    return data.get(name)


def same(got: Any, want: Any, at: str, within: float | None = None, relative: bool = False) -> None:
    """Equal as JSON, numbers as numbers (the file's 1 is 1.0); an expected "$any" takes whatever is there (a reader's
    report, docs/adr/0257 §3). With `within`, numbers within it of each other (a transcendental value the reference
    rounds once, docs/adr/0289 §4); with `relative` too, within it of the expected number's size, at least 1 (a haul
    fleet's seconds, litres and ratios, docs/adr/0936 §2)."""
    if want == "$any":
        return
    if isinstance(want, dict):
        assert isinstance(got, dict) and set(got) == set(want), f"{at}: {json.dumps(got)} != {json.dumps(want)}"
        for k in want:
            same(got[k], want[k], f"{at}.{k}", within, relative)
    elif isinstance(want, list):
        assert isinstance(got, list) and len(got) == len(want), f"{at}: {json.dumps(got)} != {json.dumps(want)}"
        for i, (a, b) in enumerate(zip(got, want)):
            same(a, b, f"{at}[{i}]", within, relative)
    elif isinstance(want, (int, float)) and not isinstance(want, bool):
        assert isinstance(got, (int, float)) and not isinstance(got, bool), f"{at}: {got!r} != {want!r}"
        if within is None:
            assert got == want, f"{at}: {got!r} != {want!r}"
        else:
            limit = within * max(abs(want), 1.0) if relative else within
            assert abs(got - want) <= limit, f"{at}: {got!r} != {want!r} (±{limit})"
    else:
        assert got == want, f"{at}: {got!r} != {want!r}"


NON_FINITE = {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf}


def put_non_finite(value: Any, table: dict[str, str]) -> None:
    """NaN or ±∞ at each path of the typed input (`pts[1].y`, `r`,
    `transform.center.x`, `changes[0].geometry.pts[1].x`). A point is a
    tuple (Vec2): its holder takes a new one."""
    for path, text in table.items():
        number = NON_FINITE[text]
        *head, last = in_points(value, re.findall(r"[A-Za-z0-9_]+|\[\d+\]", path))
        if last in ("x", "y") and head:
            *outer, key = head
            holder = _walk(value, outer)
            point = _get(holder, key)
            if isinstance(point, cad.Vec2):
                _set(holder, key, point._replace(**{last: number}))
                continue
        _set(_walk(value, head), last, number)


def in_points(value: Any, parts: list[str]) -> list[str]:
    """A case that sends a drawing object's Z in an old field (`geometry.za`, `geometry.zs[1]`, a point's `z`) names it
    there; the SDK reads the old fields into the points (docs/adr/9407 decision 16), so the typed input holds it in its
    point: `geometry.a.z`, `geometry.pts[1].z` (a line's `zs[0]` and `zs[1]` are its `a.z` and `b.z`), `p.z`."""
    *head, last = parts
    if last.startswith("[") and head and head[-1] == "zs":
        base, old, index = head[:-1], "zs", last
    else:
        base, old, index = head, last, None
    holder = _walk(value, base)
    if old not in ("zs", "za", "zb", "z") or hasattr(holder, old):
        return parts
    if old in ("za", "zb") and hasattr(holder, old[1]):
        return base + [old[1], "z"]
    if old == "z" and hasattr(holder, "p"):
        return base + ["p", "z"]
    if old == "zs" and index is not None:
        if hasattr(holder, "pts"):
            return base + ["pts", index, "z"]
        if hasattr(holder, "a") and hasattr(holder, "b"):
            return base + [("a", "b")[int(index[1:-1])], "z"]
    return parts


def _walk(value: Any, parts: list[str]) -> Any:
    for p in parts:
        value = _get(value, p)
    return value


def _get(value: Any, part: str) -> Any:
    return value[int(part[1:-1])] if part.startswith("[") else getattr(value, _py(part))


def _set(value: Any, part: str, new: Any) -> None:
    if part.startswith("["):
        value[int(part[1:-1])] = new
    else:
        setattr(value, _py(part), new)


def _py(name: str) -> str:
    """`layerId` → `layer_id`; a Python keyword gets a trailing underscore, as the generated types name it (`from_`)."""
    s = re.sub(r"(?<=[a-z0-9])([A-Z])", r"_\1", name).lower()
    return s + "_" if keyword.iskeyword(s) else s


class CommandCases(unittest.TestCase):
    def test_every_case_through_the_typed_layer(self) -> None:
        self.assertTrue(FILES)
        problems = []
        cases = 0
        for path in FILES:
            fixture = json.loads(path.read_text(encoding="utf-8"))
            self.assertEqual((fixture["format"], fixture["version"]), ("kentos.command-cases", 1))
            if fixture.get("host")=="headless-file":
                if fixture.get('runner')=='publish-update':
                    from publish_update_cases import run_fixture
                elif fixture['command']=='file.publish.sheets':
                    from publish_cases import run_fixture
                elif fixture['command']=='file.preflight.sheets':
                    from preflight_cases import run_fixture
                elif fixture['command']=='file.package':
                    from file_package_cases import run_fixture
                elif fixture['command']=='file.recover':
                    from file_recover_cases import run_fixture
                else:
                    # Recorded, not failed at once: a failure here stopped the loop and every file after this one in
                    # order went unchecked (the road.* files, behind file.package, for a while).
                    problems.append(f"{path.name}: Dosya komutunun bağımsız Python koşucusu yok: {fixture['command']}")
                    continue
                # A file runner stops at its first failing case; recorded so the files after it are still played.
                try:
                    cases += run_fixture(fixture)
                except AssertionError as e:
                    cases += 1
                    problems.append(f"{path.name}: {e}")
                continue
            wrapper = cad.command(fixture["command"])
            self.assertEqual(wrapper.version, fixture["commandVersion"])
            for case in fixture["cases"]:
                cases += 1
                at = f"{path.name} › {case['name']}"
                try:
                    Case(fixture["command"], case.get("setup", fixture["setup"]), case["steps"], at).run()
                except (AssertionError, cad.KentosError, KeyError, TypeError, ValueError) as e:
                    problems.append(f"{at}: {type(e).__name__}: {e}")
        if not ONLY:
            self.assertGreaterEqual(cases, 300)
        # Each file's count first: the first 40 alone hid which later files failed.
        per_file = collections.Counter(p.split(" › ")[0].split(":")[0] for p in problems)
        files = "\n".join(f"  {n} {name}" for name, n in sorted(per_file.items()))
        self.assertEqual(problems, [], f"{len(problems)} of {cases} cases failed, by file:\n{files}\n" + "\n".join(problems[:40]))


if __name__ == "__main__":
    unittest.main()
