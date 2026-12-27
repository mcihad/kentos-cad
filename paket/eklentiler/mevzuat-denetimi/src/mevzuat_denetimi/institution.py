"""An institution's own set-up: its name and emblem on the reports, the rules it writes itself, and the one file that
carries all of it from one computer to another."""

from __future__ import annotations

import json
import re
import shutil
import zipfile
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Any

from .documents import RULES, Document
from .project import MEASURES
from .rules import AT_LEAST_OP, AT_MOST_OP, BETWEEN
from .stages import topic
from .store import Store, known, read_json, slug, write_json
from .vocabulary import ROOMS, within

FORMAT = "kentos.mevzuat.kurum"
#: What the set-up file holds of the extension's folder. The drawings audited and their results stay where they are.
CARRIED = ("kurum.json", "ayarlar.json", "ogrenilen.json", "amblem.png", "belgeler/")
#: A set-up larger than this is refused: a wrong file, or one made to fill the disk.
MOST_BYTES = 200_000_000

_ROLES = re.compile(r"tür: (.+)$")


@dataclass
class Institution:
    name: str = ""
    unit: str = ""
    inspector: str = ""


def institution(store: Store) -> Institution:
    return known(Institution, read_json(store.root / "kurum.json"))


def save_institution(store: Store, made: Institution, emblem: str = "") -> None:
    """Keeps the institution's words, and its emblem as a small picture of its own: the file chosen may go."""
    if emblem:
        from PIL import Image

        with Image.open(emblem) as picture:
            picture = picture.convert("RGBA")
            picture.thumbnail((600, 600))
            store.root.mkdir(parents=True, exist_ok=True)
            picture.save(emblem_of(store))
    write_json(store.root / "kurum.json", asdict(made))


def emblem_of(store: Store) -> Path:
    return store.root / "amblem.png"


# ---------------------------------------------------------------- its own rules
def roles_of(measure: str) -> list[str]:
    """The kinds a measure tells apart: a room's, or the ones its own words list (“tür: ön, yan, arka”)."""
    m = MEASURES[measure]
    if m.kind == "mahal":
        return [kind for kind, _ in ROOMS]
    found = _ROLES.search(m.about)
    return [r.strip() for r in found[1].split(",")] if found else []


def add_rule(store: Store, *, title: str, subject: str, measure: str, op: str, limit: float, high: float | None = None, role: str = "", when: str = "", basis: str = "") -> str:
    """Writes one rule of the institution's own; its name in the document. What is wrong with it is said in words."""
    if not title.strip():
        raise ValueError("Kurala bir ad yazın: raporda bu adla görünür.")
    if op == BETWEEN and (high is None or high <= limit):
        raise ValueError("Arasında için üst sınırı da yazın; alt sınırdan büyük olmalı.")
    folder = store.own_documents / RULES
    about = read_json(folder / "belge.json") or {"name": "Kurum kuralları", "short": "Kurum kuralı", "kind": "yerel", "source": "kurumun yazdığı kurallar"}
    checks = read_json(folder / "denetimler.json").get("clauses", {})
    lines = _lines(folder)
    number = max((int(n) for n in lines), default=0) + 1
    m = MEASURES[measure]
    bound = {AT_LEAST_OP: f"en az {limit:g}", AT_MOST_OP: f"en çok {limit:g}", BETWEEN: f"{limit:g} ile {high or 0:g} arasında"}[op]
    text = f"{title.strip()}: {within(m.title)}{f' ({role})' if role else ''} {bound} {'' if m.unit == 'adet' else m.unit}".rstrip() + "."
    lines[str(number)] = text + (f" Dayanak: {basis.strip().rstrip('.')}." if basis.strip() else "")
    condition: dict[str, Any] = {"title": title.strip(), "measure": measure, "roles": [role] if role else [], "op": op, "limit": limit, "quote": text}
    if op == BETWEEN:
        condition["high"] = high
    if when:
        condition["when"] = when
    checks[str(number)] = {"topic": topic(subject).id, "measures": [measure], "conditions": [condition]}
    _write_rules(folder, about, lines, checks)
    return str(number)


def drop_rule(store: Store, number: str) -> None:
    folder = store.own_documents / RULES
    lines, checks = _lines(folder), read_json(folder / "denetimler.json").get("clauses", {})
    lines.pop(number, None)
    checks.pop(number, None)
    if lines:
        _write_rules(folder, read_json(folder / "belge.json"), lines, checks)
    else:
        shutil.rmtree(folder, ignore_errors=True)


def own_rules(store: Store) -> Document | None:
    return next((d for d in store.documents() if d.id == RULES), None)


def _lines(folder: Path) -> dict[str, str]:
    try:
        text = (folder / "metin.txt").read_text(encoding="utf-8")
    except OSError:
        return {}
    return {m[1]: m[2] for line in text.split("\n") if (m := re.match(r"(\d+)\. (.+)$", line))}


def _write_rules(folder: Path, about: dict[str, Any], lines: dict[str, str], checks: dict[str, Any]) -> None:
    write_json(folder / "belge.json", about)
    write_json(folder / "denetimler.json", {"about": "Kurumun panelden yazdığı kurallar.", "clauses": checks})
    (folder / "metin.txt").write_text("\n".join(f"{n}. {t}" for n, t in lines.items()) + "\n", encoding="utf-8")


# ---------------------------------------------------------------- one file for every computer of the institution
def write_pack(store: Store, path: Path) -> int:
    """The institution's documents, rules, readings and words in one file; how many documents it carries."""
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as pack:
        pack.writestr("paket.json", json.dumps({"format": FORMAT, "version": 1, "name": institution(store).name}, ensure_ascii=False))
        for file in sorted(p for p in store.root.rglob("*") if p.is_file()):
            name = file.relative_to(store.root).as_posix()
            if name in CARRIED or name.startswith("belgeler/"):
                pack.write(file, name)
        return len({n.split("/")[1] for n in pack.namelist() if n.startswith("belgeler/")})


def read_pack(store: Store, path: Path) -> tuple[str, int]:
    """Takes an institution's set-up in: its name and how many documents came. The person's other own documents stay;
    one with the same name is replaced by the institution's."""
    wrong = "Bu dosya bir kurum paketi değil: Kurum ayarları'ndan yazılmış paketi seçin."
    try:
        with zipfile.ZipFile(path) as pack:
            head = json.loads(pack.read("paket.json"))
            names = [n for n in pack.namelist() if _carried(n)]
            if head.get("format") != FORMAT:
                raise ValueError(wrong)
            if sum(pack.getinfo(n).file_size for n in names) > MOST_BYTES:
                raise ValueError("Paket çok büyük; bir kurum paketi bu boyda olmaz.")
            fresh = {n.split("/")[1] for n in names if n.startswith("belgeler/")}
            for id in fresh:
                shutil.rmtree(store.own_documents / id, ignore_errors=True)
            for name in names:
                target = store.root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(pack.read(name))
    except (OSError, KeyError, ValueError, zipfile.BadZipFile) as error:
        raise ValueError(str(error) if isinstance(error, ValueError) and "aket" in str(error) else wrong) from error
    return str(head.get("name") or ""), len(fresh)


def _carried(name: str) -> bool:
    """A file of a set-up and nowhere else: no name in the pack leads out of the extension's folder."""
    parts = name.split("/")
    if name in CARRIED:
        return not name.endswith("/")
    return len(parts) == 3 and parts[0] == "belgeler" and parts[1] == slug(parts[1]) and parts[2] in ("belge.json", "metin.txt", "denetimler.json")
