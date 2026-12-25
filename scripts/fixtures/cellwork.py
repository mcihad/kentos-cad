"""Areas with straight edges along east and north on whole metres, as sets of unit cells: the reference the area
cases are written with, without KentOS code and without a rounding. An area is the set of cells whose centres are inside
it; its corners are the cell corners where one or three of the four cells round it are in, or two across; its parts the
4-connected groups of cells, its holes the groups of empty cells the outside does not reach."""


def inside(ring, cx, cy):
    """Even-odd test of a cell centre (half-integers: never on an edge)."""
    n, c = len(ring), False
    for i in range(n):
        (x0, y0), (x1, y1) = ring[i], ring[(i + 1) % n]
        if (y0 > cy) != (y1 > cy) and cx < x0 + (cy - y0) * (x1 - x0) / (y1 - y0):
            c = not c
    return c


def cells(ring):
    xs = [p[0] for p in ring]
    ys = [p[1] for p in ring]
    return {(x, y) for x in range(min(xs), max(xs)) for y in range(min(ys), max(ys)) if inside(ring, x + 0.5, y + 0.5)}


def corners(cs):
    out = set()
    xs = [c[0] for c in cs]
    ys = [c[1] for c in cs]
    for x in range(min(xs), max(xs) + 2):
        for y in range(min(ys), max(ys) + 2):
            a, b, c, d = (x - 1, y - 1) in cs, (x, y - 1) in cs, (x - 1, y) in cs, (x, y) in cs
            k = a + b + c + d
            if k in (1, 3) or (k == 2 and a == d):
                out.add((x, y))
    return out


def groups(cs):
    left, out = set(cs), []
    while left:
        seed = left.pop()
        group, todo = {seed}, [seed]
        while todo:
            x, y = todo.pop()
            for q in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if q in left:
                    left.discard(q)
                    group.add(q)
                    todo.append(q)
        out.append(group)
    return out


def holes(cs):
    xs = [c[0] for c in cs]
    ys = [c[1] for c in cs]
    box = {(x, y) for x in range(min(xs) - 1, max(xs) + 2) for y in range(min(ys) - 1, max(ys) + 2)}
    empty = box - cs
    return [g for g in groups(empty) if not any(c[0] in (min(xs) - 1, max(xs) + 1) or c[1] in (min(ys) - 1, max(ys) + 1)
                                                 for c in g)]


def boundary_edges(cs):
    """The unit edges between a cell in and one out, as pairs of corners."""
    out = []
    for (x, y) in cs:
        for (dx, dy), e in (((0, -1), ((x, y), (x + 1, y))), ((0, 1), ((x, y + 1), (x + 1, y + 1))),
                            ((-1, 0), ((x, y), (x, y + 1))), ((1, 0), ((x + 1, y), (x + 1, y + 1)))):
            if (x + dx, y + dy) not in cs:
                out.append(e)
    return out


def on_boundary(cs, p, own_corners):
    """Whether p lies on the cells' boundary and is not one of its corners."""
    if p in own_corners:
        return False
    return any(p in e for e in boundary_edges(cs))
