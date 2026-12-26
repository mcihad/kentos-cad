#!/usr/bin/env python3
"""The shared cases of `cad.groups.edit` (Grupla, Grubu çöz, Grubu düzenle; docs/adr/9508 §5).

    python3 scripts/fixtures/groups_command_cases.py           # writes the file
    python3 scripts/fixtures/groups_command_cases.py --check   # writes nothing; compares

Written from ADR 9508 §5 with Python's standard library, no KentOS code. A small model of the drawing's groups is kept
here: each action changes it, and the answer and what the next step lists are read from the model.

- create: the objects in the input's order, each once, in a new group at the end of the list; without a name the first
  free `*A` number. An object may be in several groups, one on a locked layer too.
- change: the name, the description (empty: none), whether picking an object picks the group, the objects joining at the
  end and leaving; a group left without objects goes.
- dissolve: the groups named and every group an object is in; none: refused.
- names are one whatever the case, Turkish I as Turkish. An object deleted is not listed; its undo brings it back.
"""
import copy
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.groups.edit.json"


def layer(i, name, locked=False):
    return {"id": i, "name": name, "type": "layer", "visible": True, "locked": locked, "expanded": True,
            "style": {"color": "ink", "lineType": "continuous", "lineWeight": 0.25}, "children": []}


def line(i, layer_id="cizim"):
    return {"kind": "line", "id": i, "layerId": layer_id, "attrs": {}, "a": {"x": 0.0, "y": float(i)},
            "b": {"x": 5.0, "y": float(i)}}


SETUP = {
    "format": "kentos.document", "version": 1, "name": "Gruplar",
    "settings": {"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
                 "plotScale": 100, "workspace": "cad"},
    "origin": {"x": 0.0, "y": 0.0},
    "layers": [layer("cizim", "Çizim"), layer("kilitli", "Kilitli", locked=True)],
    "activeLayer": "cizim", "entities": [line(1), line(2), line(3), line(4), line(5, "kilitli")],
    "styles": {"items": [], "categories": []},
}
LABELS = {"create": "Grupla", "change": "Grubu düzenle", "dissolve": "Grubu çöz"}


def key(name):
    return "".join("ı" if c == "I" else "i" if c == "İ" else c.lower() for c in name)


class Drawing:
    """The groups: lists of (name, description, selectable, object numbers)."""

    def __init__(self):
        self.groups = []

    def at(self, name):
        return next(i for i, g in enumerate(self.groups) if key(g["name"]) == key(name))

    def free(self):
        taken = {g["name"] for g in self.groups}
        n = 1
        while f"*A{n}" in taken:
            n += 1
        return f"*A{n}"

    def act(self, a):
        """What the action changes; the names answered."""
        kind = a["kind"]
        if kind == "create":
            g = {"name": a.get("name") or self.free(), "members": list(dict.fromkeys(a["uids"]))}
            if a.get("description"):
                g["description"] = a["description"]
            self.groups.append(g)
            return [g["name"]]
        if kind == "change":
            i = self.at(a["group"])
            before = copy.deepcopy(self.groups[i])
            g = self.groups[i]
            g["name"] = a.get("name", g["name"])
            if "description" in a:
                g.pop("description", None)
                if a["description"]:
                    g["description"] = a["description"]
            if "selectable" in a:
                g.pop("selectable", None)
                if not a["selectable"]:
                    g["selectable"] = False
            g["members"] = [m for m in g["members"] if m not in a.get("remove", [])]
            g["members"] += [m for m in a.get("add", []) if m not in g["members"]]
            if not g["members"]:
                del self.groups[i]
            return [g["name"]] if g != before else []
        if kind == "dissolve":
            going = {self.at(n) for n in a.get("groups", [])}
            going |= {i for i, g in enumerate(self.groups) if set(g["members"]) & set(a.get("uids", []))}
            names = [g["name"] for i, g in enumerate(self.groups) if i in going]
            self.groups = [g for i, g in enumerate(self.groups) if i not in going]
            return names
        return []

    def listed(self):
        return [{**g, "members": [uid(m) for m in g["members"]]} for g in self.groups]


def uid(i):
    return f"$uidOf:{i}" if isinstance(i, int) else i


def wired(a):
    return {k: [uid(x) for x in v] if k in ("uids", "add", "remove") else v for k, v in a.items()}


def failed(code, path, status="failed", **more):
    return {"status": status, "error": {"code": code, "message": "$any", "path": path, **more}}


cases = []


def case(name, *steps, note=None):
    """Steps: an action (execute), ("plan", action), ("undo", label), ("redo", label), ("refuse", action, code, path)."""
    d, history, future, out = Drawing(), [], [], []
    for s in steps:
        if isinstance(s, dict) or s[0] == "plan":
            plan = not isinstance(s, dict)
            a = s[1] if plan else s
            before = copy.deepcopy(d.groups)
            after = Drawing()
            after.groups = copy.deepcopy(d.groups)
            changed = after.act(a)
            step = {"op": "plan" if plan else "execute", "input": {"action": wired(a)},
                    "result": {"status": "completed", "output": {"changed": changed, "groups": after.listed(),
                                                                 "revision": "$current"}, "warnings": []}}
            if plan or not changed:
                step["expect"] = {"revision": "same", "canUndo": bool(history)}
            else:
                history.append((LABELS[a["kind"]], before))
                future.clear()
                step["expect"] = {"revision": "changed", "canUndo": True}
                d = after
            out.append(step)
        elif s[0] == "undo":
            label, before = history.pop()
            future.append((label, d.groups))
            d.groups = before
            out.append({"op": "undo", "returns": label, "expect": {"canUndo": bool(history), "canRedo": True}})
            out.append(listing(d, bool(history)))
        elif s[0] == "redo":
            label, after = future.pop()
            history.append((label, d.groups))
            d.groups = after
            out.append({"op": "redo", "returns": label, "expect": {"canUndo": True}})
            out.append(listing(d, True))
        else:
            _, a, result = s
            out.append({"op": "execute", "input": a if "action" in a else {"action": wired(a)}, "result": result,
                        "expect": {"revision": "same", "canUndo": bool(history)}})
    c = {"name": name, "steps": out}
    if note:
        c["note"] = note
    cases.append(c)


def listing(d, undoable):
    return {"op": "execute", "input": {"action": {"kind": "query"}},
            "result": {"status": "completed", "output": {"changed": [], "groups": d.listed(), "revision": "$current"},
                       "warnings": []},
            "expect": {"revision": "same", "canUndo": undoable}}


def create(*uids, **more):
    return {"kind": "create", "uids": list(uids), **more}


def change(group, **more):
    return {"kind": "change", "group": group, **more}


def dissolve(*uids, groups=None):
    return {"kind": "dissolve", **({"uids": list(uids)} if uids else {}), **({"groups": groups} if groups else {})}


QUERY = {"kind": "query"}
NONE = "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f"

case("adsız grup *A1 olur; geri al ve yinele", create(1, 2), ("undo",), ("redo",))
case("adlı ve açıklamalı grup", create(1, 2, name="Masa takımı", description="Toplantı odası"), QUERY)
case("tekrarlanan nesne bir kez; sıra verildiği gibi", create(3, 1, 3, 2))
case("adsız gruplar boş kalan ilk numarayı alır", create(1), create(2), create(3), dissolve(groups=["*A2"]), create(4))
case("bir nesne iki grupta olabilir", create(1, 2, name="a"), create(2, 3, name="b"), QUERY)
case("kilitli katmandaki nesne de gruplanır", create(1, 5))
case("tek nesneli grup", create(4, name="tek"))
case("plan yazmaz", ("plan", create(1, 2)), QUERY)
case("grubun adı ve açıklaması değişir", create(1, 2, name="Salon"), change("salon", name="Oda", description="Kuzey"), ("undo",))
case("yalnız harf büyüklüğü değişen ad kendi adıdır", create(1, name="ışık"), change("IŞIK", name="Işık"))
case("boş açıklama açıklamayı kaldırır", create(1, name="a", description="x"), change("a", description=""))
case("nesne katılır ve ayrılır", create(1, 2, name="a"), change("a", add=[3, 1], remove=[2]), ("undo",))
case("grup seçilmez yapılır, yeniden seçilir", create(1, 2, name="a"), change("a", selectable=False), change("a", selectable=True))
case("son nesnesi ayrılan grup çözülür", create(1, name="a"), change("a", remove=[1]), ("undo",))
case("değişmeyen düzenleme adım yazmaz", create(1, 2, name="a"), change("a", add=[1], remove=[4]))
case("nesnelerin bütün grupları çözülür", create(1, 2, name="a"), create(2, 3, name="b"), create(4, name="c"), dissolve(2), ("undo",))
case("adıyla çözülür, harf büyüklüğü fark etmez", create(1, 2, name="Isıtma"), dissolve(groups=["ISITMA"]))
case("adla ve nesneyle birlikte çözülür", create(1, name="a"), create(2, name="b"), create(3, name="c"), dissolve(3, groups=["a"]))
case("grupsuz çizimde liste boştur", QUERY)
case("nesne verilmedi", ("refuse", create(), failed("no_entities", "uids")))
case("kimlik UUID değil", ("refuse", create("nokta"), failed("invalid_uid", "uids[0]")))
case("olmayan nesne", ("refuse", create(1, NONE), failed("entity_not_found", "uids[1]")))
case("boş ad", ("refuse", create(1, name="  "), failed("invalid_group", "action.name")))
case("* ile başlayan ad yalnız adsız gruplarındır", ("refuse", create(1, name="*Masa"), failed("invalid_group", "action.name")))
case("256 karakterlik ad", ("refuse", create(1, name="a" * 256), failed("invalid_group", "action.name")))
case("iki satırlık açıklama", ("refuse", create(1, description="a\nb"), failed("invalid_group", "action.description")))
case("ad başka grupta", create(1, name="Işık"), ("refuse", create(2, name="IŞIK"), failed("group_exists", "action.name")))
case("yeni ad başka grupta", create(1, name="a"), create(2, name="b"), ("refuse", change("a", name="B"), failed("group_exists", "action.name")))
case("olmayan grup düzenlenmez", ("refuse", change("yok", name="a"), failed("group_not_found", "action.group")))
case("olmayan grup çözülmez", create(1, name="a"), ("refuse", dissolve(groups=["a", "yok"]), failed("group_not_found", "action.group")))
case("gruptaki nesne yok", create(1, name="a"), ("refuse", dissolve(2), failed("not_grouped", "action.uids")))
case("çözülecek şey verilmedi", ("refuse", dissolve(), failed("no_entities", "uids")))
case("geçersiz beklenen sürüm", ("refuse", {"action": {"kind": "query"}, "expectedRevision": "dün"}, failed("invalid_revision", "expectedRevision")))
case("beklenen sürüm tutmazsa çakışma", ("refuse", {"action": {"kind": "query"}, "expectedRevision": "999"},
                                         failed("revision_conflict", "expectedRevision", "conflict", revision="$current")))


def main():
    doc = {"format": "kentos.command-cases", "version": 1, "command": "cad.groups.edit", "commandVersion": 1,
           "title": "Grupla", "note": "Written by scripts/fixtures/groups_command_cases.py from docs/adr/9508 §5; do not edit by hand.",
           "setup": SETUP, "cases": cases}
    text = json.dumps(doc, ensure_ascii=False, indent=1) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            sys.exit(f"{OUT.relative_to(ROOT)} güncel değil")
        print(f"{len(cases)} durum tutarlı")
        return
    OUT.write_text(text, encoding="utf-8")
    print(f"{len(cases)} durum yazıldı")


main()
