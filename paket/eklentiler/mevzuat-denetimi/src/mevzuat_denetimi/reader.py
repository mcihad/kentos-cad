"""The whole drawing read into a :class:`Project`: on a copy, so that the drawing itself is never touched."""

from __future__ import annotations

from collections import Counter, defaultdict
from collections.abc import Callable, Collection, Mapping
from typing import Any

from .access import count_access, read_ways
from .building import add_totals, read_facts, read_site, written
from .digital import read_file
from .escape import read_escape
from .floors import Floor
from .homes import count_homes, join_storeys, read_homes
from .needs import add_needs
from .parking import read_places
from .project import MEASURES, TYPED, Project, Value
from .ramps import read_ramps
from .rules import metres
from .section import read_sections
from .sheets import Thing, parts_of, things_of
from .stages import WHOLE
from .vocabulary import FACADE, FLOOR, OTHER, SECTION, SITE, TABLE, fold, storey_key, within

Say = Callable[[str], None]

#: What a plan is read from; its texts and dimensions stay out of KentOS's recognition.
_DRAWN = {"line", "polyline", "polygon", "arc", "circle", "insert", "hatch", "solid"}
_WALLS = ("duvar", "wall", "perde", "bolme")


#: The subjects read from the file itself, and the ones among them no wall has to be found for.
_OF_FILE, _FILE_ONLY = {"katman", "pafta", "dosya"}, {"katman", "dosya"}
#: The subjects that ask about a flat as a whole: its area, its rooms, the way out of it.
_OF_HOMES = {"kaçış", "erişilebilirlik", "otopark", "sığınak", "mahal", "diğer"}


def read_project(doc: Any, say: Say = lambda _: None, topics: Collection[str] = WHOLE.topics, facts: Mapping[str, str] | None = None) -> Project:
    """Reads what the audit of ``topics`` asks for; what could not be found is told in the project's notes, never
    guessed. ``facts`` are the person's own, before what the drawing writes."""
    from kentos.cad import CommandFailed, arch, spaces

    copy = doc.copy()
    project = Project(facts=dict(facts or {}))
    things = things_of(copy)
    if not things:
        project.notes.append("Çizim boş.")
        return project
    parts = parts_of(things)
    project.parts = [p for p, _ in parts]
    say(f"Paftada {len(parts)} çizim bulundu")
    layer = next(iter(copy.layers())).id
    serial: dict[str, int] = defaultdict(int)
    for part, group in parts:
        if part.kind == OTHER and any(w in fold(t.layer) for t in group for w in _WALLS):
            part.kind, part.title, part.storeys = FLOOR, part.title or "Kat planı", ["Zemin kat"]
    if _OF_FILE & set(topics):
        # Before anything is found in it: what KentOS makes on the copy is not the file's.
        project.file = read_file(copy, parts, things)
        project.file.name = doc.file.name if doc.file else ""
    if set(topics) <= _FILE_ONLY:
        return project
    for index, (part, group) in enumerate(parts):
        project.texts += [(w, ((t.box[0] + t.box[2]) / 2, (t.box[1] + t.box[3]) / 2), index) for t in group for w in t.words]
    read_sections(project, [(n, part, group) for n, (part, group) in enumerate(parts) if part.kind == SECTION])
    outlines: dict[int, list] = {}
    floors = []
    for index, (part, group) in enumerate(parts):
        if part.kind != FLOOR:
            continue
        say(f"{part.title}: duvarlar, kapılar ve mahaller bulunuyor")
        known = {t.uid for t in group}
        ready = [t for t in group if t.kind in ("wall", "opening", "space")]
        if not any(t.kind == "wall" for t in ready):
            drawn = [t.uid for t in group if t.kind in _DRAWN]
            try:
                arch.recognize(copy, uids=drawn, keep_sources=True)
            except CommandFailed as refused:
                project.notes.append(f"{part.title}: duvar bulunamadı ({refused}). Duvarlar “DUVAR” adlı bir katmanda olmalı.")
                continue
        floors.append((index, part, group, known))
    if floors and not any(t.kind == "space" for t in things):
        try:
            spaces.discover(copy, layer_id=layer, scope="project")
        except CommandFailed as refused:
            project.notes.append(f"Mahaller bulunamadı: {refused}")
    say("Ölçülüyor")
    measured, clears = _facts(copy)
    made = [(r.uid, r.entity.to_json()) for r in copy.entities()]
    plans = []
    for index, part, group, _ in floors:
        found = [(u, d) for u, d in made if d["kind"] in ("wall", "opening", "space") and _lies(d, part.box)]
        floor = Floor(project, part, index, group, serial)
        floor.read(found, measured, clears)
        plans.append(floor)
        outlines[index] = floor.outline
    join_storeys(project, plans)
    for floor in plans:
        floor.write()
    if plans:
        over = {f.index for f in plans if f.raised}
        project.flags["cikmali"] = any(i.part in over for i in project.of("çıkma"))
    count_homes(project, plans)
    count_access(project, plans)
    if plans and _OF_HOMES & set(topics):
        say("Daireler ve kaçış yolları ölçülüyor")
        walks = read_homes(copy, project, plans)
        if walks and "kaçış" in topics:
            read_escape(project, plans, walks)
        if walks and "erişilebilirlik" in topics:
            read_ways(project, plans, walks)
    drawn = [(i, p, g) for i, (p, g) in enumerate(parts) if p.kind == SITE] or [(i, p, g) for i, p, g, _ in floors[:1]]
    sites = [s for i, p, g in drawn if (s := read_site(project, p, i, g, outlines.get(i)))]
    _projections_to_parcel(project, outlines)
    read_places(copy, project, sites, plans, serial)
    read_ramps(project, sites, plans, serial)
    _tables(project, parts)
    ground = next((outlines[i] for i, p, _, _ in floors if any(storey_key(s) == "z" for s in p.storeys)), None)
    add_totals(project, ground)
    if {"otopark", "sığınak", "diğer"} & set(topics):
        add_needs(project, plans)
    _check(project)
    return project


def _facts(copy: Any) -> tuple[dict[str, dict], dict[str, float]]:
    """KentOS's own measures of the rooms (net area, narrow side) and the doors' net widths."""
    try:
        facts = copy.audit_facts()["project"]
    except Exception:  # noqa: BLE001 — without them the rooms are measured from their rings
        return {}, {}
    rooms = {r["uid"]: r for r in (facts.get("architecture") or {}).get("rooms", [])}
    doors = {d["uid"]: d["clear"] for d in (facts.get("building") or {}).get("doors", []) if d.get("clear")}
    return rooms, doors


def _lies(data: dict, box: tuple[float, float, float, float]) -> bool:
    points = data.get("pts") or data.get("place") or data["parts"][0]["outer"]["pts"]
    x = sum(p["x"] for p in points) / len(points)
    y = sum(p["y"] for p in points) / len(points)
    return box[0] - 0.5 <= x <= box[2] + 0.5 and box[1] - 0.5 <= y <= box[3] + 0.5


def _projections_to_parcel(project: Project, outlines: dict[int, list]) -> None:
    """How near a balcony comes to the parcel's side, over the garden it stands in: its plan is laid on the site plan
    where the two outlines agree."""
    from .geometry import box_of, edge_to_ring

    gardens = project.of("bahçe")
    if not gardens:
        return
    built = box_of(p for g in gardens for p in [g.shapes[0].points[1]])
    for item in project.of("çıkma"):
        plan = box_of(outlines.get(item.part, []))
        if plan is None or built is None:
            continue
        if abs((built[2] - built[0]) - (plan[2] - plan[0])) > 0.3 or abs((built[3] - built[1]) - (plan[3] - plan[1])) > 0.3:
            continue
        dx, dy = built[0] - plan[0], built[1] - plan[1]
        ring = [(x + dx, y + dy) for x, y in item.shapes[0].points]
        reaches = [(edge_to_ring(tuple(g.shapes[1].points), ring)[0], g) for g in gardens]
        # It stands in the garden it takes the most from; the side it only lies near is the building's own matter.
        reach, garden = max(reaches, key=lambda t: t[1].values["cekme_mesafesi"].amount - t[0])
        item.side = garden.role
        where = _yonde(garden.label)
        item.values["cikma_sinir_mesafesi"] = Value(round(reach, 3), note=f"{where}nin sınırına ölçüldü")
        item.values["cikma_cephe_mesafesi"] = Value(garden.values["cekme_mesafesi"].amount, note=where)


def _yonde(garden: str) -> str:
    """“Ön bahçe (güney)” within a sentence: “güney yönündeki ön bahçe”."""
    name, _, way = garden.rstrip(")").partition(" (")
    return f"{way} yönündeki {within(name)}" if way else within(name)


def _tables(project: Project, parts: list[tuple[Any, list[Thing]]]) -> None:
    for kind in (TABLE, SITE, FLOOR, OTHER, FACADE):
        for part, group in parts:
            if part.kind == kind:
                read_facts(project, group)


def _check(project: Project) -> None:
    """Tells what is missing for a whole audit, and where the drawing's own words do not agree."""
    kinds = Counter(p.kind for p in project.parts)
    if not kinds[SITE] and not project.of("bahçe"):
        project.notes.append("Vaziyet planı bulunamadı: bahçe mesafeleri ve taban alanı denetlenemez. Başlığına “VAZİYET PLANI” yazın.")
    if not kinds[SECTION]:
        project.notes.append("Kesit bulunamadı: kat yükseklikleri denetlenemez. Başlığına “KESİT” yazın, kotları ve kat adlarını gösterin.")
    if not kinds[FLOOR]:
        project.notes.append("Kat planı bulunamadı. Başlığına “ZEMİN KAT PLANI”, “NORMAL KAT PLANI” gibi adını yazın.")
    unnamed = [i for i in project.of("mahal") if i.role == "adsız" and i.values["mahal_alani"].amount > 2]
    if unnamed:
        project.notes.append(f"{len(unnamed)} mahallin adı yok ya da tanınmadı; cinsine bağlı ölçüler onlarda denetlenmez.")
    for name, measure, drawn in _BOTH:
        said, found = written(project, name), project.sizes().get(measure)
        if said is None or found is None or found.note == TYPED:
            continue
        unit = MEASURES[measure].unit
        if abs(said - found.amount) > (0.005 * found.amount if unit == "m²" else 0):
            project.notes.append(f"{name} çizimde {metres(said, unit)} yazılı, {drawn} {metres(found.amount, unit)}: ikisi birbirini tutmuyor.")


#: What a sheet both writes and shows, and how the second is found.
_BOTH = (
    ("Parsel alanı", "parsel_alani", "çizilen parsel"),
    ("Taban alanı", "taban_alani", "çizilen yapı oturumu"),
    ("Bağımsız bölüm sayısı", "bagimsiz_bolum_sayisi", "planlarda bulunan"),
)
