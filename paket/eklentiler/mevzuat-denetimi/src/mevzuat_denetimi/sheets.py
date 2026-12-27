"""Which drawings a sheet holds: the site plan, the floor plans, the section, the zoning table, each by where its lines
lie together and by its title."""

from __future__ import annotations

import math
from collections import defaultdict
from dataclasses import dataclass, field
from typing import Any

from .geometry import Box, Point, box_of, centre, grown, in_box, join, within
from .project import Part
from .vocabulary import FLOOR, OTHER, SITE, TABLE, fold, layer_role, storeys_of, title_kind


@dataclass
class Thing:
    """One object of the drawing, read once: its kind, layer, places and words."""

    uid: str
    kind: str
    layer: str
    points: list[Point]
    box: Box
    data: dict[str, Any]
    words: list[str] = field(default_factory=list)
    height: float = 0.0


def _points(value: Any, out: list[Point]) -> None:
    if isinstance(value, dict):
        if len(value) == 2 and "x" in value and "y" in value:
            out.append((value["x"], value["y"]))
            return
        for key, inner in value.items():
            if key not in ("major", "attrs", "arch"):
                _points(inner, out)
    elif isinstance(value, list):
        for inner in value:
            _points(inner, out)


def things_of(doc: Any) -> list[Thing]:
    """The drawing's objects with their places; a curve by the box it lies in."""
    names = {layer.id: layer.name for layer in doc.layers()}
    out = []
    for record in doc.entities():
        data = record.entity.to_json()
        points: list[Point] = []
        _points(data, points)
        if not points:
            continue
        box = box_of(points)
        assert box is not None
        if data["kind"] == "circle":
            box = grown(box, data.get("r", 0.0))
        elif data["kind"] == "arc":
            points = _arc(data)
            box = box_of(points) or box
        elif data["kind"] == "ellipse":
            box = grown(box, math.hypot(data["major"]["x"], data["major"]["y"]))
        words = [data["text"]] if data["kind"] == "text" else []
        if data["kind"] == "insert":
            words = [v for v in data.get("attrs", {}).values() if v.strip()]
        lines = [line.strip() for w in words for line in w.splitlines() if line.strip()]
        out.append(Thing(record.uid, data["kind"], names.get(data["layerId"], ""), points, box, data, lines, data.get("height", 0.0)))
    return out


def _arc(data: dict[str, Any]) -> list[Point]:
    """An arc's two ends and the furthest points it passes, counter-clockwise."""
    (x, y), r, start = (data["c"]["x"], data["c"]["y"]), data["r"], data["a0"]
    sweep = (data["a1"] - start) % (2 * math.pi) or 2 * math.pi
    quarter = math.pi / 2
    turns = [start, start + sweep] + [n * quarter for n in range(math.ceil(start / quarter), math.floor((start + sweep) / quarter) + 1)]
    return [(x + r * math.cos(a), y + r * math.sin(a)) for a in turns]


def _cells(thing: Thing, size: float) -> set[tuple[int, int]]:
    """The cells an object passes through; a large ring takes its outline's cells, not the ones it surrounds."""
    cells = set()
    ps = thing.points
    if thing.kind in ("line", "polyline", "polygon", "wall") and len(ps) > 1:
        run = [*ps, ps[0]] if thing.kind == "polygon" else ps
        for (ax, ay), (bx, by) in zip(run, run[1:], strict=False):
            steps = max(1, int(math.hypot(bx - ax, by - ay) / size) + 1)
            for i in range(steps + 1):
                t = i / steps
                cells.add((math.floor((ax + (bx - ax) * t) / size), math.floor((ay + (by - ay) * t) / size)))
        return cells
    x0, y0, x1, y1 = thing.box
    if (x1 - x0) * (y1 - y0) > 400 * size * size:
        return {(math.floor(x / size), math.floor(y / size)) for x, y in ps}
    for i in range(math.floor(x0 / size), math.floor(x1 / size) + 1):
        for j in range(math.floor(y0 / size), math.floor(y1 / size) + 1):
            cells.add((i, j))
    return cells


def _groups(things: list[Thing], gap: float) -> list[list[Thing]]:
    """The objects that lie together: no gap wider than ``gap`` between them."""
    size = gap / 2
    owner: dict[tuple[int, int], int] = {}
    parent = list(range(len(things)))

    def find(i: int) -> int:
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for index, thing in enumerate(things):
        for cell in _cells(thing, size):
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    other = owner.get((cell[0] + dx, cell[1] + dy))
                    if other is not None:
                        parent[find(index)] = find(other)
            owner.setdefault(cell, index)
    groups = defaultdict(list)
    for index, thing in enumerate(things):
        groups[find(index)].append(thing)
    return list(groups.values())


def _titles(things: list[Thing]) -> list[tuple[Thing, str, str]]:
    return [(t, word, kind) for t in things for word in t.words if (kind := title_kind(word))]


def _split(things: list[Thing], gap: float) -> list[list[Thing]]:
    """Groups with one title each: a group of several is parted again with a smaller gap, at last by the nearest title."""
    out = []
    for group in _groups(things, gap):
        titles = _titles(group)
        if len(titles) < 2 or len(group) == len(things) and gap < 0.3:
            out.append(group)
            continue
        if gap >= 0.6:
            parts = _split(group, gap / 2)
            if sum(1 for p in parts if _titles(p) and _is_drawing(p)) >= 2:
                out.extend(parts)
                continue
        nearest = defaultdict(list)
        for thing in group:
            c = centre(thing.box)
            best = min(range(len(titles)), key=lambda i: math.dist(c, centre(titles[i][0].box)))
            nearest[best].append(thing)
        out.extend(nearest.values())
    return out


def _is_frame(thing: Thing, titles: list[tuple[Thing, str, str]]) -> bool:
    """A sheet's border: a ring round two titles or more, which would tie every drawing in it together."""
    return thing.kind in ("polygon", "polyline") and sum(within(t.box, thing.box) for t, _, _ in titles) >= 2


def _looks_like_table(group: list[Thing]) -> bool:
    words = " ".join(fold(w) for t in group for w in t.words)
    return sum(k in words for k in ("taks", "kaks", "emsal", "kat adedi", "yapi nizami", "insaat alani")) >= 2


def _is_drawing(group: list[Thing]) -> bool:
    """Whether objects that lie together are a drawing of their own, no loose title or note. One with a title may be a
    few lines alone: a parcel, the building on it and its road."""
    return (
        len(group) > 12
        or _looks_like_table(group)
        or bool(_titles(group))
        and any(t.kind != "text" and layer_role(t.layer) and min(t.box[2] - t.box[0], t.box[3] - t.box[1]) > 1.0 for t in group)
    )


def _gathered(groups: list[list[Thing]]) -> list[list[Thing]]:
    """The groups, a loose title put together with the few lines nearest to it until they make a drawing: a parcel whose
    road and title stand apart. A title nearest to a whole drawing stays one that is given to it."""
    left = [(g, join(t.box for t in g)) for g in groups]
    for group in groups:
        while _titles(group) and not _is_drawing(group):
            box = join(t.box for t in group)
            assert box is not None
            near = min((g for g in left if g[0] is not group), key=lambda g: _gap(box, g[1]), default=None)
            if near is None or _is_drawing(near[0]) or _titles(near[0]):
                break
            group.extend(near[0])
            left = [g for g in left if g is not near]
    return [g for g, _ in left]


def parts_of(things: list[Thing]) -> list[tuple[Part, list[Thing]]]:
    """The sheet's drawings with their objects, the site plan first, the storeys from below."""
    titles = _titles(things)
    loose = [t for t in things if not _is_frame(t, titles)]
    groups = _gathered(_split(loose, 5.0))
    whole = [g for g in groups if _is_drawing(g)]
    # A title or a note that lies apart belongs to the drawing it is nearest to.
    for group in groups:
        if any(group is g for g in whole) or not whole:
            continue
        box = join(t.box for t in group)
        assert box is not None
        near = min(whole, key=lambda g: _gap(box, join(t.box for t in g)))
        near.extend(group)
    out = []
    for group in whole or groups:
        box = join(t.box for t in group)
        assert box is not None
        named = sorted(_titles(group), key=lambda t: -t[0].height)
        if named:
            _, title, kind = named[0]
        elif _looks_like_table(group):
            title, kind = "İmar durumu", TABLE
        else:
            title, kind = "", OTHER
        out.append((Part(kind, title, box, storeys_of(title) if kind == FLOOR else []), group))
    order = {SITE: 0, FLOOR: 1}
    return sorted(out, key=lambda p: (order.get(p[0].kind, 2), p[0].box[0]))


def _gap(a: Box, b: Box | None) -> float:
    if b is None:
        return math.inf
    dx = max(b[0] - a[2], a[0] - b[2], 0.0)
    dy = max(b[1] - a[3], a[1] - b[3], 0.0)
    return math.hypot(dx, dy)


def texts_in(things: list[Thing], box: Box) -> list[tuple[str, Point, float]]:
    return [(w, centre(t.box), t.height) for t in things for w in t.words if in_box(centre(t.box), box)]
