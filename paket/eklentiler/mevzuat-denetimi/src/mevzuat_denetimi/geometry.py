"""Plane geometry the reader needs, on plain ``(x, y)`` pairs in metres."""

from __future__ import annotations

import math
from collections.abc import Iterable, Sequence

Point = tuple[float, float]
Box = tuple[float, float, float, float]


def box_of(points: Iterable[Point]) -> Box | None:
    xs, ys = [], []
    for x, y in points:
        xs.append(x)
        ys.append(y)
    return (min(xs), min(ys), max(xs), max(ys)) if xs else None


def join(boxes: Iterable[Box | None]) -> Box | None:
    real = [b for b in boxes if b is not None]
    if not real:
        return None
    return (min(b[0] for b in real), min(b[1] for b in real), max(b[2] for b in real), max(b[3] for b in real))


def grown(box: Box, by: float) -> Box:
    return (box[0] - by, box[1] - by, box[2] + by, box[3] + by)


def in_box(p: Point, box: Box) -> bool:
    return box[0] <= p[0] <= box[2] and box[1] <= p[1] <= box[3]


def within(inner: Box, outer: Box) -> bool:
    return inner[0] >= outer[0] and inner[1] >= outer[1] and inner[2] <= outer[2] and inner[3] <= outer[3]


def centre(box: Box) -> Point:
    return ((box[0] + box[2]) / 2, (box[1] + box[3]) / 2)


def area(ring: Sequence[Point]) -> float:
    """The ring's area, whichever way it turns."""
    twice = 0.0
    for (ax, ay), (bx, by) in zip(ring, [*ring[1:], ring[0]], strict=True):
        twice += ax * by - bx * ay
    return abs(twice) / 2


def inside(ring: Sequence[Point], p: Point) -> bool:
    hit = False
    for (ax, ay), (bx, by) in zip(ring, [*ring[1:], ring[0]], strict=True):
        if (ay > p[1]) != (by > p[1]) and p[0] < ax + (p[1] - ay) * (bx - ax) / (by - ay):
            hit = not hit
    return hit


def distance(a: Point, b: Point) -> float:
    return math.hypot(b[0] - a[0], b[1] - a[1])


def nearest_on(a: Point, b: Point, p: Point) -> Point:
    """The point of the segment a–b nearest to ``p``."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    square = dx * dx + dy * dy
    if square == 0:
        return a
    t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / square))
    return (a[0] + t * dx, a[1] + t * dy)


def edges(ring: Sequence[Point]) -> list[tuple[Point, Point]]:
    return [(a, b) for a, b in zip(ring, [*ring[1:], ring[0]], strict=True) if distance(a, b) > 1e-6]


def edge_to_ring(edge: tuple[Point, Point], ring: Sequence[Point]) -> tuple[float, Point, Point]:
    """How near a ring comes to an edge: the distance, the place on the edge and the place on the ring."""
    best = (math.inf, edge[0], ring[0])
    for p in ring:
        q = nearest_on(*edge, p)
        best = min(best, (distance(p, q), q, p))
    for a, b in edges(ring):
        for p in edge:
            q = nearest_on(a, b, p)
            best = min(best, (distance(p, q), p, q))
    return best


def to_ring(p: Point, ring: Sequence[Point]) -> float:
    """A point's distance to a ring's nearest edge."""
    return min(distance(p, nearest_on(a, b, p)) for a, b in edges(ring))


def _crossing(p: Point, way: Point, a: Point, b: Point) -> float | None:
    """How far along ``way`` (a unit vector) from ``p`` an edge is met."""
    ex, ey = b[0] - a[0], b[1] - a[1]
    cross = way[0] * ey - way[1] * ex
    if abs(cross) < 1e-12:
        return None
    dx, dy = a[0] - p[0], a[1] - p[1]
    return (dx * ey - dy * ex) / cross if 0 <= (dx * way[1] - dy * way[0]) / cross <= 1 else None


def free_way(p: Point, way: Point, rings: Sequence[Sequence[Point]]) -> float:
    """How far one walks from ``p`` along ``way`` before every ring is left: to the wall opposite, through what is
    open between two of them."""
    met = {t for ring in rings for a, b in edges(ring) if (t := _crossing(p, way, a, b)) is not None and t > 0}
    gone = 0.0
    for stop in sorted(met):
        at = (gone + stop) / 2
        # Two rings that touch leave a hair between them.
        if stop - gone > 0.02 and not any(inside(ring, (p[0] + way[0] * at, p[1] + way[1] * at)) for ring in rings):
            break
        gone = stop
    return gone


def to_first(p: Point, way: Point, rings: Iterable[Sequence[Point]]) -> float:
    """How far the first edge of any ring lies from ``p`` along ``way`` (a unit vector); infinite when none does."""
    met = (_crossing(p, way, a, b) for ring in rings for a, b in edges(ring))
    return min((t for t in met if t is not None and t > 1e-6), default=math.inf)


def crossed(path: Sequence[Point], lines: Iterable[tuple[Point, Point]]) -> list[tuple[float, Point]]:
    """Where a path crosses each line: how far along it, and the place."""
    out = []
    kept = list(lines)
    gone = 0.0
    for a, b in zip(path, path[1:], strict=False):
        long = distance(a, b)
        if long < 1e-9:
            continue
        way = ((b[0] - a[0]) / long, (b[1] - a[1]) / long)
        for line in kept:
            t = _crossing(a, way, *line)
            if t is not None and 0 <= t <= long:
                out.append((gone + t, (a[0] + way[0] * t, a[1] + way[1] * t)))
        gone += long
    return sorted(out)


def along(p: Point, way: Point) -> float:
    """How far a point lies in a direction."""
    return p[0] * way[0] + p[1] * way[1]


def middle(ring: Sequence[Point]) -> Point:
    """The ring's centre of area; its box's centre when that falls outside it."""
    twice = cx = cy = 0.0
    for (ax, ay), (bx, by) in edges(ring):
        cross = ax * by - bx * ay
        twice += cross
        cx += (ax + bx) * cross
        cy += (ay + by) * cross
    if abs(twice) > 1e-9:
        p = (cx / (3 * twice), cy / (3 * twice))
        if inside(ring, p):
            return p
    box = box_of(ring)
    assert box is not None
    return centre(box)


def outward(edge: tuple[Point, Point], ring: Sequence[Point]) -> Point:
    """The unit normal of a ring's edge that points out of the ring."""
    (ax, ay), (bx, by) = edge
    length = distance(edge[0], edge[1])
    n = ((by - ay) / length, -(bx - ax) / length)
    m = ((ax + bx) / 2, (ay + by) / 2)
    step = 1e-3
    return (-n[0], -n[1]) if inside(ring, (m[0] + n[0] * step, m[1] + n[1] * step)) else n


def hull(points: Iterable[Point]) -> list[Point]:
    """The convex hull, counter-clockwise."""
    ps = sorted(set(points))
    if len(ps) < 3:
        return ps

    def half(run: Iterable[Point]) -> list[Point]:
        out: list[Point] = []
        for p in run:
            while len(out) >= 2 and (out[-1][0] - out[-2][0]) * (p[1] - out[-2][1]) <= (out[-1][1] - out[-2][1]) * (
                p[0] - out[-2][0]
            ):
                out.pop()
            out.append(p)
        return out[:-1]

    return half(ps) + half(reversed(ps))


def outer_edges(rings: Sequence[Sequence[Point]]) -> list[tuple[Point, Point]]:
    """The edges of the rings' union: the parts of each ring's edges that no other ring covers."""
    out = []
    for i, ring in enumerate(rings):
        others = [r for j, r in enumerate(rings) if j != i]
        for a, b in edges(ring):
            length = distance(a, b)
            u = ((b[0] - a[0]) / length, (b[1] - a[1]) / length)
            n = outward((a, b), ring)
            cuts = {0.0, length}
            for other in others:
                for p in other:
                    t = (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]
                    if 0 < t < length:
                        cuts.add(t)
            stops = sorted(cuts)
            start = None
            for t0, t1 in zip(stops, stops[1:], strict=False):
                m = (t0 + t1) / 2
                probe = (a[0] + u[0] * m + n[0] * 2e-3, a[1] + u[1] * m + n[1] * 2e-3)
                free = t1 - t0 > 1e-6 and not any(inside(o, probe) for o in others)
                if free and start is None:
                    start = t0
                if start is not None and (not free or t1 == length):
                    end = t1 if free else t0
                    out.append(((a[0] + u[0] * start, a[1] + u[1] * start), (a[0] + u[0] * end, a[1] + u[1] * end)))
                    start = None
    return out


#: A gap no longer than this between two walls' ends is an opening in a wall, not a corridor.
OPENING = 0.25
#: A dead end shorter than this is a niche: nobody walks into it.
NICHE = 0.90


def narrowest(rings: Sequence[Sequence[Point]]) -> tuple[float, tuple[Point, Point]] | None:
    """How narrow a corridor gets, and the line across it there: the least distance between two walls that face each
    other where one walks between them. That is a stretch open at both its ends (beside a column too), or a dead end
    long enough to lead somewhere; a niche in the wall and an opening through one are neither."""
    walls = outer_edges(rings)
    normals = []
    for a, b in walls:
        length = distance(a, b)
        n = (-(b[1] - a[1]) / length, (b[0] - a[0]) / length)
        m = ((a[0] + b[0]) / 2 + n[0] * 2e-3, (a[1] + b[1]) / 2 + n[1] * 2e-3)
        # Into the room.
        normals.append(n if any(inside(r, m) for r in rings) else (-n[0], -n[1]))
    best = None
    for i, (a, b) in enumerate(walls):
        n, length = normals[i], distance(a, b)
        u = ((b[0] - a[0]) / length, (b[1] - a[1]) / length)
        for j in range(i + 1, len(walls)):
            if n[0] * normals[j][0] + n[1] * normals[j][1] > -0.999:
                continue
            c, d = walls[j]
            apart = (c[0] - a[0]) * n[0] + (c[1] - a[1]) * n[1]
            if apart < 0.3 or best is not None and apart >= best[0] - 1e-9:
                continue
            t0, t1 = sorted(((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]) for p in (c, d))
            t0, t1 = max(t0, 0.0), min(t1, length)
            through = all(
                any(inside(r, (a[0] + u[0] * t + n[0] * apart / 2, a[1] + u[1] * t + n[1] * apart / 2)) for r in rings)
                for t in (t0 - 0.03, t1 + 0.03)
            )
            if t1 - t0 < (OPENING + 1e-6 if through else max(NICHE, 0.75 * apart)):
                continue
            clear = all(
                any(inside(r, (a[0] + u[0] * t + n[0] * h, a[1] + u[1] * t + n[1] * h)) for r in rings)
                for t in (t0 + (t1 - t0) * k for k in (0.02, 0.26, 0.51, 0.76, 0.98))
                for h in (apart * k for k in (0.03, 0.27, 0.51, 0.76, 0.97))
            )
            if clear:
                m = (t0 + t1) / 2
                foot = (a[0] + u[0] * m, a[1] + u[1] * m)
                best = (apart, (foot, (foot[0] + n[0] * apart, foot[1] + n[1] * apart)))
    return best
