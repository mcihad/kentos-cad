"""The red pencil: what breaks a rule is marked on a picture of the plan, never in the drawing. The plan turns grey, so
that red is the audit's alone; a distance gets its line, a room or a door its outline, each with the number its row in
the report carries and what was measured there."""

from __future__ import annotations

import io
import math
import os
from collections import defaultdict
from collections.abc import Iterable, Sequence
from dataclasses import dataclass, field
from functools import lru_cache
from pathlib import Path
from typing import Any

from .geometry import Box, Point, box_of
from .project import Item, Project, Shape
from .rules import BROKEN, Outcome, asked_of, measured

RED, AMBER = (200, 24, 32), (184, 104, 0)
WHITE, INK = (255, 255, 255), (32, 32, 36)
#: The least part of the plan a picture shows, in metres: a door alone says nothing of where it is.
LEAST_VIEW = 9.0
#: How high a picture is at most where it is shown as wide as the page (``report_pdf``), by that width: a taller one is
#: shown smaller there, and what is written on it is written larger to be read.
TALL = 0.61


@dataclass
class Mark:
    """One place on a picture: its number, its thing, and what was measured there."""

    number: int
    item: Item
    label: str
    wanted: str = ""
    sure: bool = True
    shapes: list[Shape] = field(default_factory=list)
    #: More numbers for the same place: another rule it breaks.
    also: list[int] = field(default_factory=list)


@dataclass
class Picture:
    title: str
    png: bytes
    marks: list[Mark]


def marks_of(outcomes: Iterable[Outcome], first: int = 1) -> list[Mark]:
    """A mark for each place that breaks a rule or is to be looked at; one place's measures stand on one mark."""
    out: dict[tuple[int, str, str], Mark] = {}
    for o in outcomes:
        if o.item is None or not (shapes := _shapes(o)):
            continue
        key = (o.item.part, o.item.id, o.item.label)
        told = measured(o)
        sure = o.state == BROKEN
        if key in out:
            mark = out[key]
            mark.sure |= sure
            if told and told not in mark.label:
                mark.label, mark.wanted = f"{mark.label}; {told}" if mark.label else told, ""
        else:
            asked = asked_of(o) if o.value or o.said else ""
            mark = out[key] = Mark(0, o.item, told, asked, sure)
        for shape in shapes:
            if shape not in mark.shapes:
                mark.shapes.append(shape)
    marks = sorted(out.values(), key=lambda m: (m.item.part, not m.sure))
    for n, mark in enumerate(marks, start=first):
        mark.number = n
    return marks


def _shapes(o: Outcome) -> list[Shape]:
    """What shows this measure: an area for an area, the line for a width where there is one."""
    assert o.item is not None
    areas = [s for s in o.item.shapes if s.kind == "area"]
    if o.test and o.test.measure == "mahal_alani":
        return areas
    # A walked way or a shape of one measure alone shows only with that measure.
    return [s for s in o.item.shapes if not s.of or o.test and o.test.measure in s.of]


def pictures(doc: Any, project: Project, marks: Sequence[Mark], *, side: int = 1500, whole: bool = False) -> list[Picture]:
    """The marked pictures, one for each drawing of the sheet the marks lie on; ``whole`` shows all of that drawing."""
    by: dict[int, list[Mark]] = defaultdict(list)
    for mark in marks:
        by[mark.item.part].append(mark)
    out = []
    for index, group in sorted(by.items()):
        part = project.parts[index] if 0 <= index < len(project.parts) else None
        limit = part.box if part else None
        # A boundary only shows which side is meant: it does not widen the view.
        around = _view([p for m in group for s in m.shapes if s.kind != "edge" for p in s.points], limit)
        if around is None:
            continue
        if limit and (whole or _area(around) > 0.45 * _area(limit)):
            around = limit
        around = (around[0] - 0.4, around[1] - 0.4, around[2] + 0.4, around[3] + 0.4)
        photo = doc.picture(bbox=around, side=side)
        out.append(Picture(part.title if part else "", _draw(photo, group, around), group))
    return out


def _view(points: list[Point], limit: Box | None) -> Box | None:
    """The part of the plan round some points: with room on every side, never thinner than it can be read."""
    box = box_of(points)
    if box is None:
        return None
    x0, y0, x1, y1 = box
    grow = max(1.2, 0.12 * max(x1 - x0, y1 - y0))
    # On a site plan as wide as a street, more of the plan than in a flat.
    least = max(LEAST_VIEW, 0.55 * (limit[2] - limit[0])) if limit else LEAST_VIEW
    wide, high = max(least, x1 - x0 + 2 * grow), max(least * 0.66, y1 - y0 + 2 * grow)
    wide, high = max(wide, high * 1.1), max(high, wide * 0.45)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    view = [cx - wide / 2, cy - high / 2, cx + wide / 2, cy + high / 2]
    if limit is None:
        return (view[0], view[1], view[2], view[3])
    for low, up in ((0, 2), (1, 3)):
        a, b = limit[low], limit[up]
        if view[up] - view[low] >= b - a:
            view[low], view[up] = a, b
        else:
            shift = max(0.0, a - view[low]) - max(0.0, view[up] - b)
            view[low] += shift
            view[up] += shift
    return (view[0], view[1], view[2], view[3])


def _area(box: Box) -> float:
    return (box[2] - box[0]) * (box[3] - box[1])


# ---------------------------------------------------------------- drawing
def _draw(photo: Any, marks: list[Mark], around: Box | None = None) -> bytes:
    from PIL import Image, ImageDraw

    # In grey and a little lighter: a drawing has red lines of its own.
    base = Image.open(io.BytesIO(bytes(photo))).convert("L").point(lambda v: 40 + v * 215 // 255).convert("RGBA")
    scale = max(base.size) / 1500
    veil = Image.new("RGBA", base.size, (0, 0, 0, 0))
    paint = ImageDraw.Draw(veil)
    lines: list[tuple[Mark, list[Point]]] = []
    walks: list[tuple[Mark, list[Point]]] = []
    boxes: list[tuple[float, float, float, float]] = []
    # What is to be looked at lies under what is surely broken.
    for mark in sorted(marks, key=lambda m: m.sure):
        color = RED if mark.sure else AMBER
        for shape in mark.shapes:
            if shape.kind == "around":
                continue
            pts = [photo.pixel(x, y) for x, y in shape.points]
            if shape.kind == "area" and len(pts) >= 3:
                paint.polygon(pts, fill=(*color, 46))
                paint.line([*pts, pts[0], pts[1]], fill=(*color, 255), width=max(2, round(3.4 * scale)), joint="curve")
            elif shape.kind == "edge" and len(pts) == 2:
                paint.line(pts, fill=(*color, 110), width=max(3, round(8 * scale)))
            elif shape.kind == "line" and len(pts) == 2:
                lines.append((mark, pts))
            elif shape.kind == "path" and len(pts) >= 2:
                walks.append((mark, pts))
            else:
                x, y = pts[0]
                r = 16 * scale
                paint.ellipse((x - r, y - r, x + r, y + r), outline=(*color, 255), width=max(2, round(4 * scale)))
        box = _own(photo, mark)
        if box:
            boxes.append(box)
    for mark, (a, b) in lines:
        _measure_line(paint, a, b, RED if mark.sure else AMBER, scale)
    for mark, pts in walks:
        _walk(paint, pts, RED if mark.sure else AMBER, scale)
    base = Image.alpha_composite(base, veil)
    paint = ImageDraw.Draw(base)
    taken: list[tuple[float, float, float, float]] = []
    high = min(base.height, photo.pixel(around[0], around[1])[1] - photo.pixel(around[2], around[3])[1]) if around else base.height
    # A few places leave room to write them so that the panel, which shows the picture small, can be read too.
    few = len(marks) <= 6
    letters = max(scale, high / TALL / 1500) * (1.3 if few else 1.0)
    for mark in sorted(marks, key=lambda m: not m.sure):
        told = mark.label if len(marks) <= 24 else ""
        if told and mark.wanted and few:
            told = f"{told}  ({mark.wanted})"
        _tag(paint, photo, mark, told, boxes, taken, base.size, letters if told else scale)
    if around:
        # The sheet's empty margins round the part that was asked for.
        (x0, y1), (x1, y0) = photo.pixel(around[0], around[1]), photo.pixel(around[2], around[3])
        frame = [max(0, round(x0)), max(0, round(y0)), min(base.width, round(x1)), min(base.height, round(y1))]
        for tag in taken:
            frame = [max(0, min(frame[0], round(tag[0]) - 4)), max(0, min(frame[1], round(tag[1]) - 4)), min(base.width, max(frame[2], round(tag[2]) + 4)), min(base.height, max(frame[3], round(tag[3]) + 4))]
        if frame[2] - frame[0] > 50 and frame[3] - frame[1] > 50:
            base = base.crop(tuple(frame))
    out = io.BytesIO()
    base.convert("RGB").quantize(colors=96, dither=0).save(out, "PNG", optimize=True)
    return out.getvalue()


def _own(photo: Any, mark: Mark) -> Box | None:
    """Where the mark stands on the picture; a boundary's edge only shows which side is meant."""
    return box_of(photo.pixel(x, y) for s in mark.shapes if s.kind not in ("edge", "around") for x, y in s.points)


def _measure_line(paint: Any, a: Point, b: Point, color: tuple[int, int, int], scale: float) -> None:
    """A distance as a dimension: its line, an arrow at each end where there is room, else a tick."""
    length = math.dist(a, b)
    width = max(2, round(4 * scale))
    paint.line([a, b], fill=(*color, 255), width=width)
    if length < 1:
        return
    ux, uy = (b[0] - a[0]) / length, (b[1] - a[1]) / length
    size = 13 * scale
    for (x, y), way in ((a, 1), (b, -1)):
        if length > 4 * size:
            tip = [(x, y)]
            for turn in (1, -1):
                tip.append((x + way * ux * size * 1.7 - turn * uy * size * 0.62, y + way * uy * size * 1.7 + turn * ux * size * 0.62))
            paint.polygon(tip, fill=(*color, 255))
        paint.line([(x - uy * size, y + ux * size), (x + uy * size, y - ux * size)], fill=(*color, 255), width=width)


def _walk(paint: Any, pts: list[Point], color: tuple[int, int, int], scale: float) -> None:
    """A walked way: a dot where it begins, a line round its corners, an arrow where it ends."""
    width, r = max(3, round(5 * scale)), 8 * scale
    paint.line(pts, fill=(*color, 255), width=width, joint="curve")
    x, y = pts[0]
    paint.ellipse((x - r, y - r, x + r, y + r), fill=(*color, 255))
    b = pts[-1]
    a = next((p for p in reversed(pts[:-1]) if math.dist(p, b) > 1), None)
    if a is None:
        return
    length, size = math.dist(a, b), 15 * scale
    ux, uy = (b[0] - a[0]) / length, (b[1] - a[1]) / length
    paint.polygon([(b[0] + ux * size * 0.6, b[1] + uy * size * 0.6), *((b[0] - ux * size * 1.2 - t * uy * size * 0.75, b[1] - uy * size * 1.2 + t * ux * size * 0.75) for t in (1, -1))], fill=(*color, 255))


def _tag(paint: Any, photo: Any, mark: Mark, told: str, boxes: list, taken: list, size: tuple[int, int], scale: float) -> None:
    """The number in its red disc, with the measure beside it, where it hides the least."""
    color = RED if mark.sure else AMBER
    face, bold = font(round(21 * scale)), font(round(22 * scale), bold=True)
    numbers = [mark.number, *mark.also]
    r = 17 * scale
    discs = 2 * r * len(numbers)
    wide = discs + (paint.textlength(told, font=face) + 15 * scale if told else 0)
    high = 2 * r
    own = _own(photo, mark)
    if own is None:
        return
    x0, y0, x1, y1 = own
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    gap = 7 * scale
    places = [
        (cx - wide / 2, cy - high / 2),
        (cx - wide / 2, y0 - high - gap),
        (cx - wide / 2, y1 + gap),
        (x1 + gap, cy - high / 2),
        (x0 - wide - gap, cy - high / 2),
        (x1 + gap, y0 - high - gap),
        (x0 - wide - gap, y0 - high - gap),
        (x1 + gap, y1 + gap),
        (x0 - wide - gap, y1 + gap),
    ]
    roomy = x1 - x0 > wide + 2 * gap and y1 - y0 > high * 1.6 and all(s.kind == "area" for s in mark.shapes)

    def cost(at: tuple[int, Point]) -> float:
        n, (x, y) = at
        me = (x, y, x + wide, y + high)
        out = max(0.0, -x) + max(0.0, -y) + max(0.0, me[2] - size[0]) + max(0.0, me[3] - size[1])
        over = sum(_overlap(me, t) for t in taken)
        hidden = sum(_overlap(me, b) for b in boxes)
        return out * 1e4 + over * 60 + (0 if n == 0 and roomy else hidden * 2 + (1e5 if n == 0 else 0)) + n

    _, (x, y) = min(enumerate(places), key=cost)
    if not (x0 - gap <= x + wide / 2 <= x1 + gap and y0 - gap <= y + high / 2 <= y1 + gap):
        paint.line([(min(max(cx, x), x + wide), min(max(cy, y), y + high)), (min(max(x + wide / 2, x0), x1), min(max(y + high / 2, y0), y1))], fill=(*color, 255), width=max(1, round(2 * scale)))
    taken.append((x, y, x + wide, y + high))
    if told:
        paint.rounded_rectangle((x + discs - r, y + 2 * scale, x + wide, y + high - 2 * scale), radius=5 * scale, fill=(*WHITE, 255), outline=(*color, 255), width=max(1, round(1.6 * scale)))
        paint.text((x + discs + 6 * scale, y + r), told, font=face, fill=(*INK, 255), anchor="lm")
    for n in numbers:
        paint.ellipse((x, y, x + 2 * r, y + 2 * r), fill=(*color, 255), outline=(*WHITE, 255), width=max(1, round(1.6 * scale)))
        paint.text((x + r, y + r), str(n), font=bold if n < 100 else font(round(16 * scale), bold=True), fill=(*WHITE, 255), anchor="mm")
        x += 2 * r


def _overlap(a: Sequence[float], b: Sequence[float]) -> float:
    return max(0.0, min(a[2], b[2]) - max(a[0], b[0])) * max(0.0, min(a[3], b[3]) - max(a[1], b[1])) / 100


# ---------------------------------------------------------------- faces
def font_file(bold: bool = False) -> Path | None:
    """The interface's own face, which has every Turkish letter."""
    root = os.environ.get("KENTOS_RESOURCES_DIR")
    if not root:
        return None
    for family in ("NotoSans", "Roboto", "Inter"):
        path = Path(root) / "fonts" / "arayuz" / f"{family}-{'SemiBold' if bold else 'Regular'}.ttf"
        if path.exists():
            return path
    return None


@lru_cache(maxsize=32)
def font(size: int, bold: bool = False) -> Any:
    from PIL import ImageFont

    path = font_file(bold)
    return ImageFont.truetype(str(path), size) if path else ImageFont.load_default(size)
