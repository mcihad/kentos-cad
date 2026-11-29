#!/usr/bin/env python3
"""Moves the arms of the desktop runner's match to their features' rows (plan/bakim.md BK-32).

An arm of `App::run_arm` (apps/desktop/src/shell/app/commands.rs) that names its ids and calls a method of `App`
becomes a `command_row!` of `ROWS` in the file that defines that method (shell/command_rows.rs), and the file's rows are named
in the program's list (apps/desktop/src/command_list.rs). The arm's text moves as it is: `self` becomes `app`, a
`return Some(…)` its value.

    python3 scripts/dev/command_move.py --list            what would move, and where
    python3 scripts/dev/command_move.py --under cad/      moves the arms whose target is under cad/
    python3 scripts/dev/command_move.py --to FILE ID…     moves these ids' arms to FILE, whatever they call

Left where they are, for a hand: an arm with a guard or without ids, an arm that calls no method of `App`, a
method defined in more than one file, a target that has rows already. Run `cargo fmt --all` after it.

The script stays in the repository while the move lasts; it goes when `run_arm` is empty.
"""
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "apps/desktop/src"
RUNNER = SRC / "shell/app/commands.rs"
LIST = SRC / "command_list.rs"
ARM = "            "

# Names the runner's file has in scope (`use super::*` of app.rs) that a feature's file may not.
QUALIFY = {
    "Task": "iced::Task",
    "Mode": "kentos_ui::theme::Mode",
    "Message": "crate::app::Message",
    "Dialog": "crate::app::Dialog",
    "COMMAND_INPUT": "crate::app::COMMAND_INPUT",
    "Self": "crate::app::App",
    "operation": "iced::widget::operation",
}


def closing(text, start):
    """The index of the bracket that closes the one opened just before `start`."""
    depth, i, in_string = 0, start, False
    while True:
        c = text[i]
        if in_string:
            if c == "\\":
                i += 2
                continue
            in_string = c != '"'
        elif c == '"':
            in_string = True
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                return i
            depth -= 1
        i += 1


def arms_of(text):
    """(start, end, comment lines, arm lines) of every arm of `run_arm`'s match, in order."""
    a = text.index("pub(crate) fn run_arm")
    start = text.index("        match id {\n", a) + len("        match id {\n")
    end = text.index("\n        }\n        Some(Task::none())", start) + 1
    arms, current, comments, at = [], None, [], start
    for line in text[start:end].splitlines(keepends=True):
        opens = re.match(ARM + r'("|_ |[a-z_]+ if |crate::)', line) is not None
        if line.startswith(ARM + "//"):
            comments.append((at, line))
        elif opens:
            if current:
                arms.append(current)
            first = comments[0][0] if comments else at
            current = {"start": first, "comments": [c for _, c in comments], "lines": [line]}
            comments = []
        elif current:
            current["lines"] += [c for _, c in comments] + [line]
            comments = []
        at += len(line)
        if current:
            current["end"] = at if not comments else comments[0][0]
    if current:
        arms.append(current)
    return arms


def definitions():
    """Method of `App` → the files that define it."""
    found = defaultdict(list)
    for path in sorted(SRC.rglob("*.rs")):
        if "tests" in path.relative_to(SRC).parts:
            continue
        for m in re.finditer(
            r"^\s*(?:pub(?:\([a-z: ]+\))? )?fn ([a-z_0-9]+)(?:<[^>]*>)?\(\s*&(?:mut )?self", path.read_text(), re.M
        ):
            found[m.group(1)].append(path)
    return found


def module_of(path):
    """`a::b` of a file, and the `mod` declarations that must be visible from the crate's root."""
    lib = (SRC / "lib.rs").read_text()
    top = {m.group(1): m.group(2) for m in re.finditer(r'#\[path = "([^"]+)"\]\s*(?:pub(?:\([a-z]+\))? )?mod ([a-z_0-9]+);', lib)}
    rel = path.relative_to(SRC).as_posix()
    if rel in top:
        return top[rel], []
    name = path.parent.name if path.name == "mod.rs" else path.stem
    folder = path.parent.parent if path.name == "mod.rs" else path.parent
    for parent in (folder / "mod.rs", folder.with_suffix(".rs")):
        if parent.exists() and parent != path:
            above, opened = module_of(parent)
            return f"{above}::{name}", opened + [(parent, name)]
    raise SystemExit(f"{rel}: its module is not found")


def body_of(arm):
    """(ids, guard, the arm's right side without its last comma)."""
    text = "".join(arm["lines"])
    head, _, rest = text.partition("=>")
    ids = re.findall(r'"([A-Za-z0-9_.]+)"', head)
    plain = re.fullmatch(r'\s*"[A-Za-z0-9_.]+"(\s*\|\s*"[A-Za-z0-9_.]+")*\s*', head) is not None
    return ids, not plain, rest.strip().removesuffix(",").strip()


def as_row(arm):
    ids, _, rest = body_of(arm)
    # `return Some(x)` gives x: the row's handler returns the task itself.
    out, i = [], 0
    for m in re.finditer(r"\breturn Some\(", rest):
        end = closing(rest, m.end())
        out.append(rest[i : m.start()] + "return " + rest[m.end() : end])
        i = end + 1
    rest = "".join(out) + rest[i:]
    if rest.startswith("return ") and ";" not in rest:
        rest = rest[len("return ") :]
    # A block that only returns is its value; one that ends by returning ends with the value.
    only = re.fullmatch(r"\{\s*return ([^;]*);\s*\}", rest, re.S)
    if only:
        rest = only.group(1)
    last = re.search(r"\breturn ([^;]*);(\s*\})$", rest, re.S)
    if last and rest.startswith("{") and rest[: last.start()].count("{") - rest[: last.start()].count("}") == 1:
        rest = rest[: last.start()] + last.group(1) + last.group(2)
    # A name the body binds again is not the command's id.
    if re.search(r"\bSome\(id\)|\blet id\b|\|id\|", rest):
        rest = rest + "/*id*/"
    rest = re.sub(r"(?<![\w.])self\b", "app", rest)
    for short, full in QUALIFY.items():
        rest = re.sub(rf"(?<![\w:.]){short}\b(?=::|\b)", full, rest)
    rebound = rest.endswith("/*id*/")
    rest = rest.removesuffix("/*id*/")
    uses = re.search(r"(?<![\w.\"])id\b", re.sub(r'"(?:[^"\\]|\\.)*"', '""', rest))
    name = "id" if uses and not rebound else "_id"
    comments = "".join("    " + c.strip() + "\n" for c in arm["comments"])
    # A row for each id of the arm: rustfmt lays a `row!(…)` out, so the text needs no care here.
    return comments + "".join(f'    command_row!("{i}", |app, {name}| {rest}),\n' for i in ids)


def main():
    args = sys.argv[1:]
    listing = "--list" in args
    under = args[args.index("--under") + 1] if "--under" in args else None
    to = None
    wanted = set()
    if "--to" in args:
        at = args.index("--to")
        to, wanted = SRC / args[at + 1], set(args[at + 2 :])
    runner = RUNNER.read_text()
    defined = definitions()
    moves, left = defaultdict(list), []
    for arm in arms_of(runner):
        ids, guarded, rest = body_of(arm)
        if to is not None:
            if ids and set(ids) <= wanted and not guarded:
                moves[to].append(arm)
            continue
        if guarded or not ids:
            left.append((ids or ["?"], "a guard or a rule"))
            continue
        calls = [c for c in re.findall(r"(?<![\w.])self\s*\.\s*([a-z_0-9]+)\(", rest) if c in defined]
        if not calls:
            left.append((ids, "calls no method of App"))
            continue
        files = defined[calls[0]]
        if len(files) != 1:
            left.append((ids, f"{calls[0]} is defined in {len(files)} files"))
            continue
        if files[0] == RUNNER:
            left.append((ids, "its method is the runner's own"))
            continue
        moves[files[0]].append(arm)
    if under is not None:
        moves = {f: a for f, a in moves.items() if f.relative_to(SRC).as_posix().startswith(under)}
    if listing:
        for path, arms in sorted(moves.items()):
            print(f"{len(arms):3} {path.relative_to(SRC)}")
        for ids, why in left:
            print(f"    left: {', '.join(ids)}: {why}")
        print(sum(len(a) for a in moves.values()), "arms would move to", len(moves), "files;", len(left), "left")
        return
    taken, lines = [], []
    for path, arms in sorted(moves.items()):
        text = path.read_text()
        rows = "".join(as_row(arm) for arm in arms)
        if "static ROWS" in text:
            opened = re.search(r"pub\(crate\) static ROWS: &\[CommandRow\] = &\[\n", text)
            if not opened:
                print(f"left: {path.relative_to(SRC)} has rows of another shape")
                continue
            at = text.index("];", opened.end())
            text = text[:at] + rows + text[at:]
        else:
            uses = list(re.finditer(r"^use [^;]*;\n", text, re.M))
            at = uses[-1].end() if uses else 0
            if not uses:
                doc = re.match(r"(//![^\n]*\n)+", text)
                at = doc.end() if doc else 0
            block = "use crate::command_rows::{CommandRow, command_row};\n\n/// The commands this file runs (command_rows.rs).\npub(crate) static ROWS: &[CommandRow] = &[\n"
            block += rows + "];\n"
            text = text[:at] + block + text[at:]
            module, opened = module_of(path)
            for parent, name in opened:
                source = parent.read_text()
                private = re.search(rf"^(\s*)mod {name};", source, re.M)
                if private:
                    parent.write_text(source[: private.start()] + f"{private.group(1)}pub(crate) mod {name};" + source[private.end() :])
                    if parent == path:
                        text = path.read_text()
            lines.append(f"    crate::{module}::ROWS,\n")
        path.write_text(text)
        taken += arms
        print(f"{len(arms):3} → {path.relative_to(SRC)}")
    runner = RUNNER.read_text()
    for arm in sorted(taken, key=lambda a: -a["start"]):
        runner = runner[: arm["start"]] + runner[arm["end"] :]
    RUNNER.write_text(runner)
    listed = LIST.read_text()
    at = listed.index("];", listed.index("pub(crate) static ROWS"))
    LIST.write_text(listed[:at] + "".join(lines) + listed[at:])
    print(len(taken), "arms moved;", len(arms_of(RUNNER.read_text())), "left in the runner")


if __name__ == "__main__":
    main()
