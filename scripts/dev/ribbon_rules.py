#!/usr/bin/env python3
"""The ribbon's rules, read from the catalog (usage review G30-44 … G30-49, docs/adr/9390). In each module's program
(Mimari, Harita, Yol, CBS) every tab of the ribbon, as its works show it:

- holds at most 40 commands: its buttons (a split or a drop-down is one) and the commands under its groups' corners;
- has no group of a single button: a group is large buttons or full columns of three small ones;
- has no run of small buttons that leaves a column half empty (the kit gives the first one or two the large form, the
  catalog says so itself);
- says no button's name twice;
- has no list (a drop-down, a family's split, a group's corner) of more than 12 commands without its sections;
- has no drop-down of two commands or fewer: they are buttons (a split's arrow may offer two ways of its own job).

The contextual tabs a selection opens keep the same rules but the 40 (they are a selection's own few).

    python3 scripts/dev/ribbon_rules.py            # the rules; fails on a broken one
    python3 scripts/dev/ribbon_rules.py --report   # every tab's count and groups
"""
import json
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOG = ROOT / "catalog" / "v1"
MOST = 40
LONG = 12


def load():
    ribbon = json.loads((CATALOG / "ribbon.json").read_text(encoding="utf-8"))
    desktop = json.loads((CATALOG / "desktop.json").read_text(encoding="utf-8"))
    modules = json.loads((CATALOG / "modules.json").read_text(encoding="utf-8"))["modules"]
    commands = {c["id"]: c for c in desktop["commands"]}
    # A tool's methods join a split that holds it, and make its plain button a split (reading.rs `place_methods`).
    methods = {}
    for m in desktop["methods"]:
        methods.setdefault(m["command"], []).append(m)
    return ribbon, desktop["layout"]["splits"], commands, modules, methods


def shows(works, work):
    return work is None or not works or work in works


def in_mode(modes, mode):
    return not modes or mode in modes


def name(commands, cid):
    c = commands.get(cid)
    if not c:
        return cid
    return (c.get("short") or c["title"]).rstrip("…")


class Ribbon:
    """One module's ribbon as its program shows it."""

    def __init__(self, module, ribbon, splits, commands, methods):
        self.id = module["id"]
        self.methods = methods
        self.mode = "gis" if module.get("projectType") == "gis" else "cad"
        works = module.get("cadWorks") or []
        self.work = works[0] if works else None
        self.splits = splits
        self.commands = commands
        self.tabs = [self.tab(t) for t in ribbon["tabs"][self.mode] if shows(t.get("works", []), self.work)]
        self.tabs = [t for t in self.tabs if t["groups"]]
        contextual = [c for c in ribbon["contextual"] if in_mode(c.get("modes", []), self.mode)]
        self.contextual = [t for t in (self.tab(c) for c in contextual) if t["groups"]]

    def keeps(self, thing):
        return shows(thing.get("works", []), self.work) and in_mode(thing.get("modes", []), self.mode)

    def tab(self, raw):
        groups = []
        for panel in raw["panels"]:
            if not self.keeps(panel):
                continue
            items = [i for i in (self.item(x) for x in panel["items"] if self.keeps(x)) if i]
            corner = []
            for entry in panel.get("overflow", []):
                if isinstance(entry, str):
                    corner.append(("command", entry))
                elif "header" in entry:
                    corner.append(("header", entry["header"]))
                elif self.keeps(entry):
                    corner.append(("command", entry["command"]))
            # A header with nothing under it in this program goes.
            corner = [e for k, e in enumerate(corner)
                      if e[0] == "command" or (k + 1 < len(corner) and corner[k + 1][0] == "command")]
            if not items and not any(k == "command" for k, _ in corner):
                continue
            label = panel.get("workLabels", {}).get(self.work, panel["label"])
            groups.append({"label": label, "items": items, "corner": corner})
        return {"id": raw["id"], "label": raw["label"], "groups": groups}

    def item(self, raw):
        if "builtin" in raw:
            return {"kind": "builtin", "label": raw["builtin"], "size": "large", "list": []}
        if "command" in raw:
            own = self.methods.get(raw["command"], [])
            if any(m.get("option") for m in own):
                rows = [("command", raw["command"])] * (1 + len(own))
                return {"kind": "split", "label": name(self.commands, raw["command"]), "size": raw["size"],
                        "methods": True, "list": rows}
            return {"kind": "command", "label": name(self.commands, raw["command"]), "size": raw["size"],
                    "list": [], "id": raw["command"]}
        if "split" in raw:
            split = raw["split"]
            entries = self.splits[split]["split"] if isinstance(split, str) else split
            entry_works = raw.get("entryWorks", {})
            entries = [e for e in entries if shows(entry_works.get(e.get("label"), e.get("works", [])), self.work)
                       and in_mode(e.get("modes", []), self.mode)]
            if not entries:
                return None
            # A family the program shows with one tool and no methods is that tool's plain button (reading.rs).
            if len(entries) == 1 and not entries[0].get("option") and not any(
                    m.get("option") for m in self.methods.get(entries[0]["command"], [])):
                return {"kind": "command", "label": name(self.commands, entries[0]["command"]), "size": raw["size"],
                        "list": [], "id": entries[0]["command"]}
            key = raw.get("key") or (self.splits[split].get("key") if isinstance(split, str) else "")
            first = entries[0]
            methods = all(e["command"] == first["command"] for e in entries)
            if (key or "").startswith("arch"):
                label = first["label"]
            else:
                label = first.get("title") or name(self.commands, first["command"])
            rows = [(e["command"], e.get("group")) for e in entries]
            # Each tool's methods the split leaves out, after its last entry and under its group.
            for tool in dict.fromkeys(e["command"] for e in entries):
                taken = {e.get("option") for e in entries if e["command"] == tool}
                extra = [m for m in self.methods.get(tool, []) if m.get("option") and m["option"] not in taken]
                if extra:
                    at = len(rows) - [c for c, _ in rows][::-1].index(tool)
                    rows[at:at] = [(tool, rows[at - 1][1])] * len(extra)
            # A group's title before its first row (the list's sections).
            listed, last = [], None
            for command, group in rows:
                if group and group != last:
                    listed.append(("header", group))
                last = group
                listed.append(("command", command))
            return {"kind": "split", "label": label.rstrip("…"), "size": raw["size"], "methods": methods,
                    "list": listed}
        if "menu" in raw:
            rows = []
            for block in raw.get("blocks", []):
                if not self.keeps(block):
                    continue
                if block["label"]:
                    rows.append(("header", block["label"]))
                rows.extend(("command", i) for i in block["items"])
            if not any(k == "command" for k, _ in rows):
                return None
            return {"kind": "menu", "label": raw["menu"], "size": raw["size"], "list": rows}
        return None


def count(tab):
    return sum(len(g["items"]) + sum(1 for k, _ in g["corner"] if k == "command") for g in tab["groups"])


def broken(ribbon, contextual=False):
    """Each broken rule of a module's ribbon, said."""
    out = []
    for tab in ribbon.contextual if contextual else ribbon.tabs:
        where = f"{ribbon.id} › {tab['label']}"
        total = count(tab)
        if not contextual and total > MOST:
            out.append(f"{where}: {total} komut (en çok {MOST})")
        labels = Counter(i["label"] for g in tab["groups"] for i in g["items"] if i["kind"] != "builtin")
        for label, n in labels.items():
            if n > 1:
                out.append(f"{where}: “{label}” {n} kez")
        for g in tab["groups"]:
            at = f"{where} › {g['label']}"
            if len(g["items"]) == 1 and g["items"][0]["kind"] != "builtin":
                out.append(f"{at}: tek düğmelik grup")
            run = 0
            for item in g["items"] + [None]:
                if item is not None and item["size"] == "small":
                    run += 1
                    continue
                if run % 3:
                    out.append(f"{at}: {run} küçük düğme, sütun yarım")
                run = 0
            lists = [(i["label"], i["list"]) for i in g["items"] if i["list"]] + [("köşe", g["corner"])]
            for label, rows in lists:
                n = sum(1 for k, _ in rows if k == "command")  # a tool's methods are rows of their own
                heads = sum(1 for k, _ in rows if k == "header")
                if n > LONG and heads < 2:
                    out.append(f"{at} › {label}: {n} komut bölümsüz")
            # A drop-down of two is two buttons; a split's arrow offers its button's other ways, two of them too.
            for i in g["items"]:
                n = len({c for k, c in i["list"] if k == "command"})
                if i["kind"] == "menu" and n <= 2:
                    out.append(f"{at} › {i['label']}: {n} seçenekli liste (düğme olsun)")
    return out


def report(ribbon):
    for tab in ribbon.tabs:
        print(f"  {tab['label']:14} {count(tab):3} komut, {len(tab['groups'])} grup")
        for g in tab["groups"]:
            corner = sum(1 for k, _ in g["corner"] if k == "command")
            names = ", ".join(i["label"] + ("*" if i["size"] in ("large", "lead") else "") for i in g["items"])
            print(f"      {g['label']:22} {len(g['items']):2}+{corner:<2} {names}")


def main() -> int:
    raw, splits, commands, modules, methods = load()
    ribbons = [Ribbon(m, raw, splits, commands, methods) for m in modules]
    if "--report" in sys.argv:
        for ribbon in ribbons:
            print(ribbon.id)
            report(ribbon)
    wrong = [w for r in ribbons for w in broken(r) + broken(r, contextual=True)]
    wrong = list(dict.fromkeys(wrong))
    if wrong:
        print("Şeridin kuralları çiğnendi (scripts/ui/ribbon.py, ADR 9390):", file=sys.stderr)
        for w in wrong:
            print(f"  {w}", file=sys.stderr)
        return 1
    print(f"Şerit: {len(ribbons)} modülün her sekmesi kurallara uyuyor.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
