"""A spline and a NURBS curve without KentOS code, in mpmath's numbers at the caller's precision (docs/adr/9407
decision 21): the shared cases' independent reference for the curves' places, Zs and lengths in plan.

- A spline's span is the Barry–Goldman pyramid of its four points (an open curve's ends mirrored) on the centripetal
  knots of their places in plan; its Z is the same pyramid of their Zs.
- A NURBS curve's point is its control points weighted by their basis functions (Cox–de Boor); its Z their Zs
  weighted alike.

Each curve is made of pieces {x, y, z: polynomial in w ∈ [0, 1], z0, z1}; a piece's length is in plan.
"""
import mpmath


def mp(v):
    return None if v is None else mpmath.mpf(v)


def poly(f, degree):
    """The coefficients (lowest first) of the polynomial of `degree` that f is on [0, 1], from its values at points
    inside it."""
    ws = [mpmath.mpf(j + 1) / (degree + 2) for j in range(degree + 1)]
    m = mpmath.matrix([[w ** k for k in range(degree + 1)] for w in ws])
    c = mpmath.lu_solve(m, mpmath.matrix([f(w) for w in ws]))
    return [c[k] for k in range(degree + 1)]


def value(c, w):
    return sum(ck * w ** k for k, ck in enumerate(c))


def slope(c, w):
    return sum(k * ck * w ** (k - 1) for k, ck in enumerate(c) if k)


def pyramid(v, t, u):
    """The Barry–Goldman pyramid of four values on knots t at u."""
    def lerp(a, b, ta, tb):
        return (a * (tb - u) + b * (u - ta)) / (tb - ta)
    a1, a2, a3 = lerp(v[0], v[1], t[0], t[1]), lerp(v[1], v[2], t[1], t[2]), lerp(v[2], v[3], t[2], t[3])
    return lerp(lerp(a1, a2, t[0], t[2]), lerp(a2, a3, t[1], t[3]), t[1], t[2])


def spline_pieces(e):
    """A spline's spans, each {x, y, z: cubic in w ∈ [0, 1], z0, z1}: the Barry–Goldman pyramids of its four points'
    places and Zs (an open curve's ends mirrored) on the centripetal knots of their places in plan, w running over the
    span's knot interval. A span built from a point without a Z has no z; its ends keep their points' own (z0, z1)."""
    pts = [(mp(q["x"]), mp(q["y"]), mp(q.get("z"))) for q in e["pts"]]
    closed, n = e.get("closed", False), len(pts)

    def mirror(a, b):
        return 2 * b[0] - a[0], 2 * b[1] - a[1], None if a[2] is None or b[2] is None else 2 * b[2] - a[2]

    def one(j):
        if closed:
            return pts[j % n]
        if j < 0:
            return mirror(pts[1], pts[0])
        if j >= n:
            return mirror(pts[n - 2], pts[n - 1])
        return pts[j]

    out = []
    for i in range(n if closed else n - 1):
        q = [one(i - 1), one(i), one(i + 1), one(i + 2)]
        t = [mpmath.mpf(0)]
        for a, b in zip(q, q[1:]):
            t.append(t[-1] + mpmath.sqrt(mpmath.hypot(b[0] - a[0], b[1] - a[1])))
        at = lambda w, t=t: t[1] + (t[2] - t[1]) * w  # noqa: E731
        piece = {c: poly(lambda w, c=c, q=q, t=t: pyramid([r[c] for r in q], t, at(w)), 3) for c in (0, 1)}
        zs = [r[2] for r in q]
        piece[2] = None if None in zs else poly(lambda w, q=q, t=t: pyramid([r[2] for r in q], t, at(w)), 3)
        out.append({"x": piece[0], "y": piece[1], "z": piece[2], "z0": q[1][2], "z1": q[2][2]})
    return out


def basis(k, i, p, u):
    """The B-spline basis function N(i, p) at u inside the domain (Cox–de Boor, 0/0 as 0)."""
    if p == 0:
        return mpmath.mpf(1) if k[i] <= u < k[i + 1] else mpmath.mpf(0)
    left = (u - k[i]) / (k[i + p] - k[i]) * basis(k, i, p - 1, u) if k[i + p] > k[i] else 0
    right = (k[i + p + 1] - u) / (k[i + p + 1] - k[i + 1]) * basis(k, i + 1, p - 1, u) if k[i + p + 1] > k[i + 1] else 0
    return left + right


def nurbs_pieces(e):
    """A NURBS curve without weights between its distinct knots, each {x, y, z: polynomial of its degree in w}: its
    control points' places and Zs weighted by their basis functions. A piece one of whose weighing points has no Z has
    no z."""
    p, k = e["degree"], [mp(v) for v in e["knots"]]
    assert "weights" not in e, "the cases' NURBS curve has none"
    ctrl = [(mp(q["x"]), mp(q["y"]), mp(q.get("z"))) for q in e["ctrl"]]
    breaks = sorted(set(k[p:len(ctrl) + 1]))
    out = []
    for a, b in zip(breaks, breaks[1:]):
        u = lambda w, a=a, b=b: a + (b - a) * w  # noqa: E731
        span = [i for i in range(len(ctrl)) if k[i] < b and k[i + p + 1] > a]
        coord = lambda c, w: sum(basis(k, i, p, u(w)) * ctrl[i][c] for i in span)  # noqa: E731
        piece = {"x": poly(lambda w: coord(0, w), p), "y": poly(lambda w: coord(1, w), p), "z": None}
        if all(ctrl[i][2] is not None for i in span):
            piece["z"] = poly(lambda w: coord(2, w), p)
        piece["z0"] = piece["z1"] = None
        out.append(piece)
    return out


def speed(c, w):
    """A piece's speed in plan at w."""
    return mpmath.hypot(slope(c["x"], w), slope(c["y"], w))


def piece_lengths(pieces):
    """Each piece's length in plan along the curve itself."""
    return [mpmath.quad(lambda w, c=c: speed(c, w), [0, 1]) for c in pieces]
