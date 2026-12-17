#!/usr/bin/env python3
"""The shared cases of `cad.zoning.analysis` (Plan analizi), docs/adr/9255 §15, without KentOS code.

    python3 scripts/fixtures/zoning_analysis_cases.py           # writes the file
    python3 scripts/fixtures/zoning_analysis_cases.py --check   # writes nothing; compares

Writes fixtures/commands/v1/cad.zoning.analysis.json. The plan is 300 × 200 m at a large coordinate, one vehicle road
10 m wide down its middle (x 145–155), six rectangular decision areas either side and a seventh outside the boundary;
every area, centroid and distance is a rectangle's, worked out here. What the ADR says, by hand:

- The plan's area is its boundary's; a decision area counts when its centroid is inside it (the others are warned of);
  the roads are the plan's area the decision areas leave plus the areas of a road's use (yol, yaya-yolu).
- The area table: the rules' groups in order, each group's uses in its order, a use shown when it has an area or a
  decision area; the roads in the row yol; the areas without a use apart. Shares are over the plan's area.
- Population = Σ (area × KAKS × the use's dwelling share) / the floor area a person is given; KAKS absent, TAKS × kat;
  neither: not counted and named. The dwelling share: 1 for konut, gelisme-konut, yerlesik-konut; 0.3 for
  ticaret-konut and ticaret-turizm-konut (MPYY m.21/10). Net density over Σ area × share, gross over the plan's area,
  in people a hectare.
- EK-2's column by the district's population (else the plan's own, with a warning); a population between two columns
  takes the next, with a warning. Required = people × m² a person; provided = the row's uses' areas; difference =
  provided − required.
- Green: the district row's area over people; the public uses' share of it against 0.75.
- Walking: a dwellings' area is served when its centroid is within the distance of a facility's area (every decision
  area of the drawing, inside the plan or not), as the crow flies; the share by area.
- DOP: the roads and the rules' uses over the plan's area; over 0.45 is over. A selection has neither roads nor DOP.

The rules (groups, shares, EK-2, walking, DOP) are the data file catalog/v1/profiles/imar-plani-analiz.json.
"""

import copy
import json
import math
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import zoning_check_cases as zc  # noqa: E402
import zoning_roads_cases as zr  # noqa: E402

OUT = ROOT / "fixtures" / "commands" / "v1" / "cad.zoning.analysis.json"
RULES = json.loads((ROOT / "catalog/v1/profiles/imar-plani-analiz.json").read_text("utf-8"))
PROFILE = json.loads((ROOT / "catalog/v1/profiles/imar-plani.json").read_text("utf-8"))
LABELS = {v["code"]: v["label"] for v in next(d for d in PROFILE["domains"] if d["id"] == "plan-kullanim")["values"]}
P = zr.P
W, H = 300.0, 200.0
DISTRICT = ("district_population_missing",
            "İlçenin projeksiyon nüfusu verilmedi; EK-2'nin sütunu planın kendi nüfusuyla seçildi (açıklama 1 ilçe nüfusunu ister).",
            "districtPopulation")


# ── The drawing ───────────────────────────────────────────────────────────────────────────────────────────────


def rect_entity(eid, box, layer, attrs, part=None):
    x0, y0, x1, y1 = box
    e = {"kind": "polygon", "id": eid, "layerId": layer, "attrs": dict(attrs),
         "pts": [P(x0, y0), P(x1, y0), P(x1, y1), P(x0, y1)]}
    if part:
        e["planPart"] = part
    return e


# Each decision area: id, box, attributes, part (block, area, or none on the decision layer).
AREAS = [
    (3, (0, 0, 145, 100), {"KararKimlik": "K1", "Kullanim": "gelisme-konut", "KAKS": "1.2"}, "block"),
    (4, (0, 100, 70, 200), {"KararKimlik": "K2", "Kullanim": "park"}, "area"),
    (5, (70, 100, 145, 200), {"KararKimlik": "K3", "Kullanim": "ilkokul"}, "block"),
    (6, (155, 0, 300, 100), {"KararKimlik": "K4", "Kullanim": "ticaret-konut", "TAKS": "0.4", "KatAdedi": "5"}, "block"),
    (7, (155, 100, 230, 200), {"KararKimlik": "K5", "Kullanim": "cami"}, "block"),
    (8, (230, 100, 300, 200), {"KararKimlik": "K6"}, "block"),
    (9, (400, 0, 450, 50), {"KararKimlik": "K7", "Kullanim": "cocuk-bahcesi"}, None),
]


ROAD = ([(150.0, 0.0), (150.0, H)], 10.0)


def drawing(areas=None, boundary=True, boundary_part=True, level="uip", settings=None, road=True):
    areas = AREAS if areas is None else areas
    out = []
    if boundary:
        b = rect_entity(1, (0, 0, W, H), "plan", {"PlanKimlik": "P1", "Seviye": level},
                        "boundary" if boundary_part else None)
        out.append(b)
    if road:
        out.append({"kind": "polyline", "id": 2, "layerId": "yollar", "attrs": {"Genislik": "10", "Tur": "tasit"},
                    "planPart": "road", "pts": [P(*q) for q in ROAD[0]]})
    for eid, box, attrs, part in areas:
        out.append(rect_entity(eid, box, "karar", attrs, part))
    s = zr.setup(out)
    s["settings"].update(settings or {})
    return s


def with_attrs(changes, drop=None):
    """AREAS with attributes changed by id (`drop`: fields taken away by id)."""
    out = []
    for eid, box, attrs, part in AREAS:
        a = dict(attrs)
        a.update(changes.get(eid, {}))
        for f in (drop or {}).get(eid, ()):
            a.pop(f, None)
        out.append((eid, box, a, part))
    return out


# ── The reference ─────────────────────────────────────────────────────────────────────────────────────────────


def area_of(box):
    x0, y0, x1, y1 = box
    return float((x1 - x0) * (y1 - y0))


def centroid(box):
    x0, y0, x1, y1 = box
    return ((x0 + x1) / 2.0, (y0 + y1) / 2.0)


def distance(p, box):
    """From a point to a rectangle: 0 inside."""
    x0, y0, x1, y1 = box
    dx = max(x0 - p[0], 0.0, p[0] - x1)
    dy = max(y0 - p[1], 0.0, p[1] - y1)
    return math.hypot(dx, dy)


def network_walk(p, box, roads):
    """Along the roads (docs/adr/9255 §30): into the nearest point of the axes, along them (Dijkstra over the axes
    cut where they meet), out to the box from a road it fronts (no farther than half the width + 1 mm)."""
    pieces = [(a, b, w / 2) for pts, w in roads for a, b in zip(pts, pts[1:]) if a != b]
    if not pieces:
        return math.inf
    nodes, index = [], {}

    def node(q):
        if q not in index:
            index[q] = len(nodes)
            nodes.append(q)
        return index[q]

    def cross(a, b, c, d):
        rx, ry, sx, sy = b[0] - a[0], b[1] - a[1], d[0] - c[0], d[1] - c[1]
        den = rx * sy - ry * sx
        if den == 0:
            return None
        qx, qy = c[0] - a[0], c[1] - a[1]
        t, u = (qx * sy - qy * sx) / den, (qx * ry - qy * rx) / den
        return (t, u) if 0 <= t <= 1 and 0 <= u <= 1 else None

    along = [[(0.0, node(a)), (1.0, node(b))] for a, b, _ in pieces]
    for i in range(len(pieces)):
        for j in range(i + 1, len(pieces)):
            (a, b, _), (c, d, _) = pieces[i], pieces[j]
            h = cross(a, b, c, d)
            if h:
                q = (a[0] + (b[0] - a[0]) * h[0], a[1] + (b[1] - a[1]) * h[0])
                q = next((e for e in (a, b, c, d) if math.dist(e, q) == 0), q)
                n = node(q)
                along[i].append((h[0], n))
                along[j].append((h[1], n))
    links = {n: [] for n in range(len(nodes))}
    half_of = [0.0] * len(nodes)
    for (a, b, half), lst in zip(pieces, along):
        lst.sort()
        for (_, m), (_, n) in zip(lst, lst[1:]):
            if m != n:
                d = math.dist(nodes[m], nodes[n])
                links[m].append((n, d))
                links[n].append((m, d))
        for _, n in lst:
            half_of[n] = max(half_of[n], half)

    def foot(q, a, b):
        dx, dy = b[0] - a[0], b[1] - a[1]
        t = max(0.0, min(1.0, ((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / (dx * dx + dy * dy)))
        return t, (a[0] + dx * t, a[1] + dy * t)

    entry = min(range(len(pieces)), key=lambda i: math.dist(p, foot(p, *pieces[i][:2])[1]))
    t0, f0 = foot(p, *pieces[entry][:2])
    into = math.dist(p, f0)
    dist = [math.inf] * len(nodes)
    for (s, m), (e, n) in zip(along[entry], along[entry][1:]):
        if s <= t0 <= e:
            dist[m] = min(dist[m], into + math.dist(f0, nodes[m]))
            dist[n] = min(dist[n], into + math.dist(f0, nodes[n]))
    done = set()
    while len(done) < len(nodes):
        m = min((n for n in range(len(nodes)) if n not in done), key=lambda n: dist[n])
        if dist[m] == math.inf:
            break
        done.add(m)
        for n, d in links[m]:
            dist[n] = min(dist[n], dist[m] + d)
    tol = 1e-3
    best = into + distance(f0, box) if distance(f0, box) <= pieces[entry][2] + tol else math.inf
    for n, q in enumerate(nodes):
        if distance(q, box) <= half_of[n] + tol:
            best = min(best, dist[n] + distance(q, box))
    x0, y0, x1, y1 = box
    corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    for i, (a, b, half) in enumerate(pieces):
        shares = [foot(c, a, b)[0] for c in corners]
        for k in range(4):
            h = cross(a, b, corners[k], corners[(k + 1) % 4])
            if h:
                shares.append(h[0])
        for t in shares:
            q = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
            d = distance(q, box)
            if d > half + tol:
                continue
            cost = min((dist[n] + math.dist(nodes[n], q) for (s, m), (e, n2) in zip(along[i], along[i][1:])
                        if s <= t <= e for n in (m, n2)), default=math.inf)
            if i == entry:
                cost = min(cost, into + math.dist(f0, q))
            best = min(best, cost + d)
    return best


def number(attrs, f):
    v = attrs.get(f)
    try:
        return float(v.replace(",", ".")) if v is not None else None
    except ValueError:
        return None


def analysis(areas=None, uids=None, boundary=True, person_area=35.0, district=None, level="uip", walking=None,
             road_axes=(ROAD,)):
    areas = AREAS if areas is None else areas
    every = [{"id": eid, "uid": zc.uid(eid), "box": box, "use": attrs.get("Kullanim", "").strip(),
              "area": area_of(box), "c": centroid(box), "attrs": attrs} for eid, box, attrs, part in areas]
    warnings = []
    if uids is not None:
        chosen = [d for d in every if d["id"] in uids]
        plan_area = sum(d["area"] for d in chosen)
        scope = "selection"
    elif boundary:
        inside = [d for d in every if 0 < d["c"][0] < W and 0 < d["c"][1] < H]
        outside = [d for d in every if d not in inside]
        if outside:
            warnings.append(("outside_plan", f"{len(outside)} karar alanı plan sınırının dışında; hesaba katılmadı.",
                             None))
        chosen = inside
        plan_area = W * H
        scope = "plan"
    else:
        chosen = every
        plan_area = sum(d["area"] for d in every)
        scope = "plan"

    def share(a):
        return a / plan_area if plan_area > 0 else 0.0

    def used(code):
        ds = [d for d in chosen if d["use"] == code]
        return (sum(d["area"] for d in ds), len(ds))

    roads = RULES["roads"]
    painted = sum(used(r)[0] for r in roads)
    if scope == "selection":
        road_area = None
    elif boundary:
        road_area = max(plan_area - sum(d["area"] for d in chosen), 0.0) + painted
    else:
        road_area = painted
    groups = []
    for g in RULES["groups"]:
        uses = []
        for code in g["uses"]:
            if code == "yol" and road_area is not None:
                area, n = road_area, sum(used(r)[1] for r in roads)
            elif code in roads and road_area is not None:
                continue
            else:
                area, n = used(code)
            if area > 0 or n > 0:
                uses.append({"code": code, "label": LABELS[code], "area": area, "share": share(area), "areas": n})
        area = sum(u["area"] for u in uses)
        groups.append({"id": g["id"], "label": g["label"], "area": area, "share": share(area), "uses": uses})
    none_area, none_n = used("")
    unassigned = {"code": "", "label": "Kullanımsız", "area": none_area, "share": share(none_area),
                  "areas": none_n}
    # Population.
    shares = {r["use"]: r["share"] for r in RULES["residential"]}
    floor, home_ground, without = 0.0, 0.0, []
    for d in chosen:
        if d["use"] not in shares:
            continue
        r = shares[d["use"]]
        home_ground += d["area"] * r
        far = number(d["attrs"], "KAKS")
        if far is None:
            t, k = number(d["attrs"], "TAKS"), number(d["attrs"], "KatAdedi")
            far = t * k if t is not None and k is not None else None
        if far is None:
            without.append(d["uid"])
        else:
            floor += d["area"] * far * r
    if without:
        warnings.append(("far_missing", f"{len(without)} konut alanının KAKS'ı (ya da TAKS'ı ve kat adedi) yok; nüfusa katılmadı.",
                         None))
    people = floor / person_area
    population = {"people": people, "personArea": person_area, "floorArea": floor, "residentialArea": home_ground}
    if home_ground > 0:
        population["netDensity"] = people * 10000.0 / home_ground
    if plan_area > 0:
        population["grossDensity"] = people * 10000.0 / plan_area
    population["withoutFar"] = without
    # EK-2.
    if district is not None:
        basis, by = "district", float(district)
    else:
        warnings.append(DISTRICT)
        basis, by = "plan", people
    cols = RULES["columns"]
    col = next((i for i, c in enumerate(cols) if by >= c["from"] and (c.get("to") is None or by <= c["to"])), None)
    if col is None:
        col = next(i for i, c in enumerate(cols) if c["from"] > by)
        warnings.append(("standards_gap", f"EK-2 bu nüfusa bir sütun vermiyor; {cols[col]['label']} sütunu alındı.",
                         None))

    def provided(uses):
        return sum(used(u)[0] for u in uses)

    rows = []
    for s in RULES["standards"]:
        pp = s["perPerson"][col]
        req = people * pp
        prov = provided(s["uses"])
        rows.append({"id": s["id"], "label": s["label"], "perPerson": pp, "required": req, "provided": prov,
                     "difference": prov - req})
    standards = {"column": cols[col]["label"], "population": by, "basis": basis, "rows": rows}
    std = {s["id"]: s["uses"] for s in RULES["standards"]}
    g_area = provided(std[RULES["green"]["standard"]])
    pub = provided(RULES["green"]["public"])
    green = {"area": g_area}
    if people > 0:
        green["perPerson"] = g_area / people
    green["publicArea"] = pub
    if g_area > 0:
        green["publicShare"] = pub / g_area
        green["publicOk"] = pub / g_area >= RULES["green"]["least"]
    green["provinceArea"] = provided(std[RULES["green"]["province"]])
    # Walking.
    homes = [d for d in chosen if d["use"] in shares]
    home_area = sum(d["area"] for d in homes)
    network = walking == "network" and bool(road_axes)
    if walking == "network" and not road_axes:
        warnings.append(("walking_no_roads",
                         "Planda yol yok; yürüme mesafeleri kuş uçuşu ölçüldü. Yol ağı üstünden ölçmek için yolları Yol ile çizin.",
                         "walking"))
    walking = []
    for w in RULES["walking"]:
        fac = [d for d in every if d["use"] in w["uses"]]
        served, unserved = 0.0, []
        for h in homes:
            reach = (lambda f: network_walk(h["c"], f["box"], list(road_axes))) if network else \
                (lambda f: distance(h["c"], f["box"]))
            if any(reach(f) <= w["distance"] for f in fac):
                served += h["area"]
            else:
                unserved.append(h["uid"])
        row = {"id": w["id"], "label": w["label"], "distance": w["distance"], "facilities": len(fac)}
        if home_area > 0:
            row["served"] = served / home_area
        row["unserved"] = unserved
        walking.append(row)
    out = {"scope": scope, "level": level, "planArea": plan_area, "areas": len(chosen), "groups": groups,
           "unassigned": unassigned}
    if scope == "plan":
        out["roadShare"] = share(road_area)
    out.update({"population": population, "standards": standards, "green": green, "walking": walking})
    if network:
        out["walkingMeasure"] = "network"
    if scope == "plan":
        dop = road_area + sum(used(u)[0] for u in RULES["dop"]["uses"] if u not in roads)
        out["dop"] = {"area": dop, "share": share(dop), "over": share(dop) > RULES["dop"]["most"]}
    out["revision"] = "$current"
    return out, [warning(*w) for w in warnings]


def warning(code, message, path):
    w = {"code": code, "message": message}
    if path is not None:
        w["path"] = path
    return w


# ── The cases ─────────────────────────────────────────────────────────────────────────────────────────────────

IDS = [1, 2] + [a[0] for a in AREAS]
BASE = drawing()


def case(name, setup_, step_input, *ref_args, **ref_kw):
    out, warnings = analysis(*ref_args, **ref_kw)
    return {"name": name, "setup": setup_, "steps": [
        {"op": "execute", "input": step_input, "result": zr.completed(out, warnings), "within": 1e-9,
         "relative": True, "expect": zr.unchanged(sorted(e["id"] for e in setup_["entities"]))}]}


def refused(name, step_input, code, message, path, non_finite=None, setup_=None):
    c = zr.refused(name, step_input, code, message, path, IDS, non_finite)
    c["setup"] = setup_ if setup_ is not None else BASE
    return c


def cases():
    out = []
    out.append(case("Bütün plan: alanlar, nüfus, EK-2, yeşil, yürüme, yol payı ve DOP; ilçe nüfusu yok", BASE, {}))
    out.append(case("Yol ağı üstünden yürüme: yola cephesi olmayan çocuk bahçesine ulaşılmaz", BASE,
                    {"walking": "network"}, walking="network"))
    out.append(case("Kuş uçuşu açıkça istenir: öntanımlı ile aynı", BASE, {"walking": "straight"}))
    out.append(case("Seçilen konut yol ağı üstünden", BASE, {"uids": [zc.uid(3)], "walking": "network"},
                    uids=[3], walking="network"))
    out.append(case("Yolu olmayan planda yol ağı: kuş uçuşu, uyarıyla", drawing(road=False), {"walking": "network"},
                    walking="network", road_axes=()))
    out.append(case("İlçe nüfusu 120.000: EK-2'nin ikinci sütunu", BASE, {"districtPopulation": 120000},
                    district=120000))
    out.append(case("İlçe nüfusu 200.000: üçüncü sütun", BASE, {"districtPopulation": 200000}, district=200000))
    out.append(case("İlçe nüfusu 600.000: son sütun", BASE, {"districtPopulation": 600000}, district=600000))
    out.append(case("İlçe nüfusu 500.500: tablonun boşluğu, sonraki sütun uyarıyla", BASE,
                    {"districtPopulation": 500500}, district=500500))
    out.append(case("Kişi başına 40 m² verilince nüfus azalır", BASE, {"personArea": 40}, person_area=40.0))
    design = {"zoningPlan": {"design": {**zr.DESIGN, "personArea": 50.0, "districtPopulation": 90000}}}
    out.append(case("Planın ayarı: kişi başına 50 m², ilçe nüfusu 90.000", drawing(settings=design), {},
                    person_area=50.0, district=90000))
    no_far = with_attrs({}, drop={3: ("KAKS",)})
    out.append(case("KAKS'ı olmayan konut alanı nüfusa katılmaz, adıyla", drawing(no_far), {}, no_far))
    out.append(case("Seçilen iki alan: yol payı ve DOP yok", BASE, {"uids": [zc.uid(3), zc.uid(5)]},
                    uids=[3, 5]))
    out.append(case("Seçilen yalnız konut: yürüme bütün plandaki donatıya bakar", BASE,
                    {"uids": [zc.uid(6)], "districtPopulation": 50000}, uids=[6], district=50000))
    mescit = with_attrs({8: {"Kullanim": "mescit"}})
    out.append(case("Mescit 150 m: uzaktaki konut alanı adıyla", drawing(mescit), {"districtPopulation": 50000},
                    mescit, district=50000))
    green_heavy = with_attrs({6: {"Kullanim": "ilkokul"}, 8: {"Kullanim": "park"}})
    out.append(case("Donatı ağırlıklı plan: DOP %45'i aşar; konut payı yalnız bir alan", drawing(green_heavy),
                    {"districtPopulation": 50000}, green_heavy, district=50000))
    rekreasyon = with_attrs({4: {"Kullanim": "rekreasyon"}, 8: {"Kullanim": "park"}})
    out.append(case("Yeşilin kamuya ait payı %75'in altında", drawing(rekreasyon), {"districtPopulation": 50000},
                    rekreasyon, district=50000))
    province = with_attrs({8: {"Kullanim": "kent-ormani"}})
    out.append(case("Kent ormanı il bütününün eki sayılır", drawing(province), {"districtPopulation": 50000},
                    province, district=50000))
    out.append(case("Sınırsız plan: alan karar alanlarının toplamı, yol yalnız boyanan", drawing(boundary=False), {},
                    boundary=False))
    old = drawing(boundary_part=False)
    out.append(case("Eski çizim: sınır profilin katmanında, rolü yok", old, {}))
    out.append(case("Nazım plan: kademe nip", drawing(level="nip"), {"districtPopulation": 50000}, district=50000,
                    level="nip"))
    yaya = with_attrs({8: {"Kullanim": "yaya-yolu"}})
    out.append(case("Yaya yolu yolun satırına katılır", drawing(yaya), {"districtPopulation": 50000}, yaya,
                    district=50000))
    karma = with_attrs({3: {"Kullanim": "ticaret-turizm-konut"}})
    out.append(case("Ticaret-turizm-konut da %30 konut sayılır", drawing(karma), {"districtPopulation": 50000}, karma,
                    district=50000))
    out += [
        refused("Seçim boş", {"uids": []}, "no_entities", "Analiz edilecek ada yok. En az bir nesnenin kalıcı kimliğini verin.",
                "uids"),
        refused("Kimlik UUID değil", {"uids": ["K1"]}, "invalid_uid",
                "“K1” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.",
                "uids[0]"),
        refused("Olmayan nesne", {"uids": [zc.uid(99)]}, "entity_not_found",
                f"“{zc.uid(99)}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin.",
                "uids[0]"),
        refused("Yol karar alanı değil", {"uids": [zc.uid(3), zc.uid(2)]}, "not_a_decision",
                "Nesne imar planının bir adası, elle alanı ya da karar alanı değil; analiz karar alanlarını okur.",
                "uids[1]"),
        refused("Kişi başına alan 0", {"personArea": 0}, "invalid_input",
                "Kişi başına inşaat alanı 0'dan büyük, en çok 1000 m² olmalı; verilen 0.", "personArea"),
        refused("Kişi başına alan 1500 m²", {"personArea": 1500}, "invalid_input",
                "Kişi başına inşaat alanı 0'dan büyük, en çok 1000 m² olmalı; verilen 1500.", "personArea"),
        refused("Kişi başına alan sonlu değil", {"personArea": 35}, "not_finite",
                zr.not_finite_text("Kişi başına inşaat alanı", "m² olarak sonlu bir sayı verin."), "personArea",
                {"personArea": "NaN"}),
        refused("İlçe nüfusu 0", {"districtPopulation": 0}, "invalid_input",
                "İlçe nüfusu 0 olamaz; ilçenin projeksiyon nüfusunu verin ya da alanı boş bırakın.",
                "districtPopulation"),
    ]
    empty = zr.setup([rect_entity(1, (0, 0, W, H), "plan", {"PlanKimlik": "P1", "Seviye": "uip"}, "boundary")])
    nothing = zr.refused("Karar alanı olmayan çizim", {}, "no_plan_areas",
                         "İmar planının karar alanı yok; önce yolları çizin ya da adalara kullanım verin.", None, [1])
    nothing["setup"] = empty
    out.append(nothing)
    return out


def document():
    return {"format": "kentos.command-cases", "version": 1, "command": "cad.zoning.analysis", "commandVersion": 1,
            "title": "Plan analizi",
            "note": "Written by scripts/fixtures/zoning_analysis_cases.py from docs/adr/9255 §15; do not edit by hand.",
            "setup": BASE, "cases": cases()}


def main():
    text = json.dumps(document(), ensure_ascii=False, indent=2) + "\n"
    if "--check" in sys.argv[1:]:
        if not OUT.exists() or OUT.read_text(encoding="utf-8") != text:
            print(f"{OUT.relative_to(ROOT)} eski: betiği yazma kipinde koşun.")
            sys.exit(1)
        print("zoning analysis cases match")
        return
    OUT.write_bytes(text.encode("utf-8"))
    print(f"{len(document()['cases'])} cases written: {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
