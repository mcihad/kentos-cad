"""The judging: a condition of a clause against the project's measures. The language model says which measure a clause
limits and how; whether each door and each room keeps it is worked out here, always the same way."""

from __future__ import annotations

import re
from collections import defaultdict
from dataclasses import dataclass, field
from typing import Any

from .expression import Unknown, work_out
from .project import AT_LEAST, AT_MOST, MEASURES, Item, Project, Value
from .vocabulary import fold, listed, number, storey_key, within

AT_LEAST_OP, AT_MOST_OP, BETWEEN, PRESENT = "en az", "en çok", "arasında", "var"
#: How near to a limit still keeps it: a millimetre, what a drawing's own coordinates are good for.
SLACK = 0.001

KEPT, BROKEN, REVIEW, LACKING, OUTSIDE = "uygun", "aykırı", "inceleme", "bilgi eksik", "kapsam dışı"


@dataclass
class Test:
    measure: str
    op: str
    limit: float | str = 0.0
    high: float | str | None = None


@dataclass
class Condition:
    title: str
    tests: list[Test]
    roles: list[str] = field(default_factory=list)
    #: “her”: each item keeps it. “daire”: each flat has at least one that keeps all the tests. “bina”: the building has.
    #: “yarı”: on each storey half of them keep all the tests, and one at the least.
    scope: str = "her"
    when: str = ""
    #: The plan's own value that goes before this limit, by its name among the project's facts.
    plan: str = ""
    #: When a flat may lack such a room.
    spare: str = ""
    advice: str = ""
    #: An exception the drawing cannot show, in words (“basınçlandırma varsa aranmaz”): a breach is then only to be
    #: looked at.
    doubt: str = ""
    #: What is said when the drawing has none of the things the rule speaks of, where the rule then asks for nothing.
    absent: str = ""
    #: When the project cannot do without such a thing: it is then missing from the drawing, not absent.
    needed: str = ""
    #: The clause's own words the limit was read from.
    quote: str = ""

    @classmethod
    def of(cls, raw: dict[str, Any]) -> Condition:
        tests = [Test(t["measure"], t["op"], t.get("limit", 0.0), t.get("high")) for t in raw.get("tests", [raw])]
        return cls(
            raw["title"],
            tests,
            list(raw.get("roles", [])),
            raw.get("scope", "her"),
            raw.get("when", ""),
            raw.get("plan", ""),
            raw.get("spare", ""),
            raw.get("advice", ""),
            raw.get("doubt", ""),
            raw.get("absent", ""),
            raw.get("needed", ""),
            raw.get("quote", ""),
        )

    def raw(self) -> dict[str, Any]:
        out: dict[str, Any] = {"title": self.title, "tests": [{k: v for k, v in vars(t).items() if v is not None} for t in self.tests]}
        for name in ("roles", "scope", "when", "plan", "spare", "advice", "doubt", "absent", "needed", "quote"):
            if (value := getattr(self, name)) and value != "her":
                out[name] = value
        return out


@dataclass
class Outcome:
    """What one item, or one flat, came to under one condition."""

    state: str
    condition: Condition
    item: Item | None = None
    test: Test | None = None
    value: Value | None = None
    limit: float | None = None
    high: float | None = None
    note: str = ""
    by_plan: bool = False
    #: Only the language model tied this place to the clause, beside its ready check.
    read: bool = False
    #: What was found and what is asked, in words, where it is no measure; ``cells`` is its row in a table of its own.
    said: str = ""
    asked: str = ""
    cells: list[str] = field(default_factory=list)


def metres(value: float, unit: str) -> str:
    """A measure as Turkish writes it: “2,60 m”, “1.248,40 m²”, “%33,3”, “%6,25”, “0,385”, “4”."""
    if unit == "adet" and float(value).is_integer():
        return f"{int(value)}"
    if unit == "%":
        # A ramp's slope is asked to a hundredth (100/16), a roof's is not.
        fine = abs(value) < 10 and abs(value * 10 - round(value * 10)) > 0.05
        return _written(value, unit, 2 if fine else 0 if abs(value - round(value)) < 0.05 else 1)
    places = 1 if unit == "cm" else 3 if unit != "m²" and abs(value * 100 - round(value * 100)) > 0.05 else 2
    return _written(value, unit, places)


def _written(value: float, unit: str, places: int) -> str:
    figure = f"{value:,.{places}f}".translate(str.maketrans(".,", ",."))
    return f"%{figure}" if unit == "%" else f"{figure} {unit}".strip()


#: The units of what can be there or not: how many, how large, how much apart.
_NONE = ("adet", "m²", "cm")


def told_as(measure: str, value: float) -> str:
    """A measured value in words; a count, an area or a difference of nothing is “yok”."""
    unit = MEASURES[measure].unit
    return "yok" if not value and unit in _NONE else metres(value, unit)


def wanted(test: Test, limit: float, high: float | None = None) -> str:
    unit = MEASURES[test.measure].unit if test.measure in MEASURES else ""
    if test.op == PRESENT:
        return "bulunmalı"
    if test.op == AT_MOST_OP and unit in _NONE and not limit:
        return "olmamalı"
    if test.op == BETWEEN and high is not None:
        return f"{metres(limit, unit)} – {metres(high, unit)}"
    return f"{test.op} {metres(limit, unit)}"


def asked_of(o: Outcome) -> str:
    """What the rule asks of this place."""
    return o.asked or (wanted(o.test, o.limit, o.high) if o.test and o.limit is not None else "")


def measured(o: Outcome) -> str:
    """What was found, a measure with as many decimals as tell it from the limit it does not keep."""
    if o.value is None or o.test is None:
        return o.said
    if o.test.op == PRESENT and not o.value.amount:
        return "yok"
    unit = MEASURES[o.test.measure].unit
    text = told_as(o.test.measure, o.value.amount)
    if o.state != BROKEN or unit == "adet" or o.limit is None:
        return text
    for places in (3, 4):
        if text not in (metres(o.limit, unit), metres(o.high, unit) if o.high is not None else ""):
            break
        text = _written(o.value.amount, unit, places)
    return text


#: The plan's own values under the names a limit may use.
PLAN_NAMES = {
    "plan_taks": "TAKS",
    "plan_kaks": "KAKS",
    "plan_kat_adedi": "Kat adedi",
    "plan_yuksekligi": "Yençok",
    "plan_on_bahce": "Ön bahçe",
    "plan_yan_bahce": "Yan bahçe",
    "plan_arka_bahce": "Arka bahçe",
}


#: The uses that are no dwelling though they name one: “konut dışı kentsel çalışma alanı”.
_NO_HOME = re.compile(r"\b(?:konut|mesken)\s*(?:disi|harici)\w*")
_HOMES = re.compile(r"\b(?:konut|mesken|lojman|apartman|villa)")
_SHOPS = re.compile(r"\b(?:ticar|dukkan|magaza|market|ofis|buro|is ?hani|is ?merkez|carsi|pasaj|avm\b|alisveris|lokanta|restoran|kafe)")
#: What the zoning regulation calls a public building (4/1-jjjj) besides a building of shops and offices alone; one that
#: people live in as well is kept for no public.
_PUBLIC = re.compile(
    r"\b(?:umumi|resmi|kamu\b|belediye|adliye|ibadet|cami\b|camii|mescit|cemevi|kilise|\w*okul|kres|egitim|universite|fakulte|saglik|hastane|poliklinik|huzurevi|"
    r"sinema|tiyatro|opera|muze|kutuphane|konferans|kultur|gazino|dugun|eglence|m?otel|pansiyon|yurt|yurdu|spor\b|(?:genel|umumi|bolge|katli) otopark|akaryakit|dinlenme|terminal|otogar|istasyon)"
)


#: A building that is a car park for everyone, what the parking regulation calls “umumi otopark”: not the one a public
#: building has for itself.
_CAR_PARK = re.compile(r"\b(?:genel|umumi|bolge|katli) otopark")


def other_use(project: Project) -> bool:
    """Whether the building is for something besides homes, shops and offices, by what is written of it."""
    return bool(_PUBLIC.search(fold(project.facts.get("Kullanım", ""))))


def names_of(project: Project) -> dict[str, Any]:
    """The names a limit may use: the project's values, and what kind of building it is."""
    out: dict[str, Any] = {}
    out.update({name: value.amount for name, value in project.sizes().items()})
    use = fold(project.facts.get("Kullanım", ""))
    rooms = {i.role for i in project.of("mahal")}
    if use or rooms:
        shops = bool(_SHOPS.search(use)) or "dükkân" in rooms
        homes = bool(_HOMES.search(_NO_HOME.sub(" ", use))) or not use and "yatak odası" in rooms
        out["konut"], out["ticaret"] = homes, shops
        out["umumi"] = not homes and (shops or bool(_PUBLIC.search(use)))
        small = "kucuk sanayi" in use
        out["kucuk_sanayi"], out["sanayi"] = small, "sanayi" in use and not small
        out["akaryakit"], out["kentsel_calisma"] = "akaryakit" in use, "kentsel calisma" in use
        out["genel_otopark"] = bool(_CAR_PARK.search(use))
        out["pasaj"] = "pasaj" in use or "pasaj" in rooms
    out |= project.flags
    if "asansor_sayisi" in out:
        out["asansorlu"] = out["asansor_sayisi"] > 0
    ramps = any(i.role == "giriş rampası" for i in project.of("rampa"))
    if ramps or project.of("bahçe"):
        # The site plan would show one.
        out["rampali"] = ramps
    # Without a word of it there is none: the stricter limits hold.
    out["yagmurlama"] = fold(project.facts.get("Yağmurlama sistemi", "")).startswith(("var", "evet"))
    for name, fact in PLAN_NAMES.items():
        if (value := plan_value(project, fact)) is not None:
            out[name] = value
    order = fold(project.facts.get("Yapı nizamı", ""))
    if order:
        out["ayrik"], out["bitisik"] = "ayrik" in order, "bitisik" in order or "blok" in order
    return out


#: The heights a building is called high from (BYKHY 4), and the highest storey the zoning regulation knows (28).
_HIGH, _TALLEST_STOREY = 21.50, 5.50


def kinds_of(project: Project) -> dict[str, Any]:
    """The names an “only when” may use: a building without a section whose storeys cannot come to a high one is not
    high, whatever its height is. The height stands for no measure and is never shown."""
    names = names_of(project)
    storeys = names.get("toplam_kat")
    if storeys and storeys * _TALLEST_STOREY <= _HIGH:
        for name in ("bina_yuksekligi", "yapi_yuksekligi"):
            names.setdefault(name, storeys * _TALLEST_STOREY)
    return names


def plan_value(project: Project, name: str) -> float | None:
    return number(project.facts[name]) if name and name in project.facts else None


def judge(value: Value, test: Test, limit: float, high: float | None) -> str:
    """One measure against one limit. A value that is only an upper bound proves a breach of a least size, never that
    it is kept; one that is only a lower bound proves the opposite."""
    v, bound = value.amount, value.bound
    if test.op == PRESENT:
        return KEPT if v > 0 else REVIEW if bound == AT_LEAST else BROKEN
    slack = SLACK if MEASURES[test.measure].unit in ("m", "m²") else 1e-6
    if test.op == AT_LEAST_OP:
        short = v < limit - slack
        sure = bound != AT_MOST or value.least is not None and value.least >= limit - slack
        return (REVIEW if bound == AT_LEAST else BROKEN) if short else KEPT if sure else REVIEW
    if test.op == AT_MOST_OP:
        over = v > limit + slack
        return (REVIEW if bound == AT_MOST else BROKEN) if over else REVIEW if bound == AT_LEAST else KEPT
    assert high is not None
    return KEPT if limit - 0.05 <= v <= high + 0.05 else BROKEN


def settle(outcomes: list[Outcome]) -> str:
    """What a clause comes to when its conditions are taken together: it is kept only when every part of it that
    concerns the project was judged."""
    states = {o.state for o in outcomes}
    return next((s for s in (BROKEN, REVIEW, LACKING, KEPT) if s in states), OUTSIDE)


def matches(item: Item, roles: list[str]) -> bool:
    """Whether a rule speaks of this thing: by its role, by the garden it stands over, or by both (“kapalı yan”)."""
    own = {fold(n) for n in (item.role, item.side, f"{item.role} {item.side}")}
    return not roles or any(fold(r) in own for r in roles)


def _limits(condition: Condition, names: dict[str, Any], kinds: dict[str, Any], own: float | None) -> list[tuple[float, float | None]] | None:
    """The condition's limits worked out with these values; None when it does not hold for them."""
    if condition.when and not work_out(condition.when, kinds):
        return None
    # What the clause asks where the plan is silent need not be known where the plan has its own value.
    first = [own if own is not None and not n else work_out(t.limit, names) for n, t in enumerate(condition.tests)]
    return [(limit, None if t.high is None else work_out(t.high, names)) for limit, t in zip(first, condition.tests, strict=True)]


#: What a limit asks about that is no measure.
ASKED = {
    "konut": "Yapının kullanımı",
    "ticaret": "Yapının kullanımı",
    "umumi": "Yapının kullanımı",
    "sanayi": "Yapının kullanımı",
    "kucuk_sanayi": "Yapının kullanımı",
    "akaryakit": "Yapının kullanımı",
    "kentsel_calisma": "Yapının kullanımı",
    "genel_otopark": "Yapının kullanımı",
    "pasaj": "Yapının kullanımı",
    "kose": "Parselin baktığı yollar",
    "cikmali": "Kat planlarındaki çıkmalar",
    "asansorlu": "Asansör",
    "rampali": "Giriş rampası",
    "ayrik": "Yapı nizamı",
    "bitisik": "Yapı nizamı",
    "yagmurlama": "Yağmurlama sistemi",
    "zemin_katta": "Kat",
} | {
    name: f"İmar durumunda {within(fact)}" for name, fact in PLAN_NAMES.items()
}


def check(project: Project, condition: Condition) -> list[Outcome]:
    """The condition over every item it speaks of; one outcome that says what is missing when it cannot be judged. A
    limit may hang on another measure of the same thing: a landing is as deep as its flight is wide."""
    names, kinds = names_of(project), kinds_of(project)
    own = plan_value(project, condition.plan)
    first = condition.tests[0]
    items = [i for i in project.having(first.measure) if matches(i, condition.roles)]
    try:
        if not items and condition.absent and not _unmeasured(project, condition, kinds) and not (condition.needed and work_out(condition.needed, kinds)):
            return [Outcome(OUTSIDE, condition, note=condition.absent)]
        if condition.scope == "yarı" and items:
            return _half(condition, items, names, kinds, own) or [Outcome(OUTSIDE, condition)]
        if condition.scope != "her" or not items:
            limits = _limits(condition, names, kinds, own)
            if limits is None:
                return [Outcome(OUTSIDE, condition)]
            if condition.scope == "daire":
                return _per_flat(project, condition, limits, kinds)
            if items:
                return _best(condition, items, limits)
            return [Outcome(LACKING, condition, test=first, limit=limits[0][0], high=limits[0][1], note=_missing(condition, first), by_plan=own is not None)]
    except Unknown as unknown:
        return [_unknown(condition, str(unknown))]
    out: list[Outcome] = []
    unread: dict[str, None] = {}
    for item in items:
        try:
            mine = _own_names(item)
            limits = _limits(condition, names | mine, kinds | mine, own)
        except Unknown as unknown:
            unread[str(unknown)] = None
            continue
        for test, (limit, high) in zip(condition.tests, limits or [], strict=False):
            value = item.values.get(test.measure)
            if value is None:
                continue
            out.append(_outcome(condition, item, test, value, limit, high, own is not None))
    return out or [_unknown(condition, name) for name in unread] or [Outcome(OUTSIDE, condition)]


def _own_names(item: Item) -> dict[str, Any]:
    """What a limit may hang on of the thing itself: its other measures, and whether it is on the ground floor."""
    return {n: v.amount for n, v in item.values.items()} | {"zemin_katta": storey_key(item.storey) == "z"}


def _missing(condition: Condition, test: Test) -> str:
    """What the drawing lacks to judge the rule by: “asansör kapısı genişliği”, “kapı genişliği (daire girişi)”."""
    what = within(MEASURES[test.measure].title) if test.measure in MEASURES else test.measure
    return what + (f" ({', '.join(condition.roles)})" if condition.roles else "")


#: Which drawing shows a kind of thing, by what else is read from it: a section, the site plan, a floor plan.
_SHOWN_WITH = {"saçak": "kat", "kat": "kat", "kulübe": "bahçe", "bahçe": "bahçe"} | dict.fromkeys(
    ("mahal", "kapı", "merdiven", "asansör", "ışıklık", "hava bacası", "daire", "dükkân", "çıkma"), "mahal"
)


def _unmeasured(project: Project, condition: Condition, names: dict[str, Any]) -> bool:
    """Whether nobody can say that what the rule speaks of is not there: the drawing that would show it is missing, or it
    is drawn and only this measure is not, as with a stair whose landing could not be read."""
    kind = MEASURES[condition.tests[0].measure].kind
    if kind in _SHOWN_WITH and not project.of(_SHOWN_WITH[kind]):
        return True

    def bound(item: Item) -> bool:
        try:
            return not condition.when or bool(work_out(condition.when, names | _own_names(item)))
        except Unknown:
            return True

    return bool(condition.roles) and any(matches(i, condition.roles) and bound(i) for i in project.of(kind))


def _outcome(condition: Condition, item: Item, test: Test, value: Value, limit: float, high: float | None, by_plan: bool = False) -> Outcome:
    """One value against one limit; what an exception the drawing cannot show may allow is only to be looked at."""
    state, note = judge(value, test, limit, high), value.note
    if state == BROKEN and condition.doubt:
        state, note = REVIEW, condition.doubt
    return Outcome(state, condition, item, test, value, limit, high, note, by_plan)


def _unknown(condition: Condition, name: str) -> Outcome:
    title = MEASURES[name].title if name in MEASURES else ASKED.get(name, name)
    return Outcome(LACKING, condition, note=f"{title} bilinmiyor")


def _per_flat(project: Project, condition: Condition, limits: list[tuple[float, float | None]], names: dict[str, Any]) -> list[Outcome]:
    """Each flat has at least one room that keeps every test: the one that comes nearest is judged, a further one is
    asked for nothing."""
    flats: dict[tuple[str, int, str], list[Item]] = defaultdict(list)
    rooms = project.of("mahal")
    many = any(r.home or r.unit for r in rooms)
    if not many and names.get("konut") is False:
        return [Outcome(OUTSIDE, condition, note="Yapıda konut yok")]
    for room in rooms:
        if room.home:
            flats[room.home, -1, room.unit].append(room)
        elif room.unit or not many:
            flats["", room.part, room.unit].append(room)
    out = []
    for (_, _, unit), mine in flats.items():
        count = sum(1 for r in mine if r.role in ("yatak odası", "oturma odası", "oda"))
        own = [r for r in mine if matches(r, condition.roles)]
        if not own:
            spare = condition.spare and work_out(condition.spare, {**names, "oda_sayisi": count})
            if not spare:
                who = Item("", "mahal", f"{unit or 'Konut'}: {within(condition.title)}", storey=mine[0].storey, unit=unit, part=mine[0].part, shapes=[s for r in mine for s in r.shapes if s.kind == "area"][:1])
                out.append(Outcome(REVIEW, condition, who, condition.tests[0], limit=limits[0][0], note=f"{listed(condition.roles)} adıyla bir mahal bulunamadı"))
            continue
        out += _best(condition, own, limits)
    return out


def _half(condition: Condition, items: list[Item], names: dict[str, Any], kinds: dict[str, Any], own: float | None) -> list[Outcome]:
    """On each storey half of the things, one at the least, keep every test: the ones that come nearest are judged, and
    what the others keep is shown as well. What is not drawn of one that has to keep it is told as missing."""
    storeys: dict[tuple[int, str], list[Item]] = defaultdict(list)
    for item in items:
        storeys[item.part, item.storey].append(item)
    out: list[Outcome] = []
    for mine in storeys.values():
        judged = []
        for item in mine:
            limits = _limits(condition, names | _own_names(item), kinds | _own_names(item), own)
            results = []
            for test, (limit, high) in zip(condition.tests, limits or [], strict=False):
                value = item.values.get(test.measure)
                lacking = Outcome(LACKING, condition, test=test, limit=limit, high=high, note=_missing(condition, test))
                results.append(lacking if value is None else _outcome(condition, item, test, value, limit, high, own is not None))
            if results:
                judged.append(results)
        judged.sort(key=lambda results: sum(r.state != KEPT for r in results))
        asked = max(1, len(mine) // 2)
        out += [r for n, results in enumerate(judged) if n < asked or all(r.state == KEPT for r in results) for r in results]
    return out


def _best(condition: Condition, items: list[Item], limits: list[tuple[float, float | None]]) -> list[Outcome]:
    """At least one of the items keeps every test: the one that comes nearest is judged. What the others keep is shown
    as well; what they do not keep is no fault of theirs."""
    judged = []
    for item in items:
        results = []
        for test, (limit, high) in zip(condition.tests, limits, strict=True):
            value = item.values.get(test.measure)
            if value is not None:
                results.append(_outcome(condition, item, test, value, limit, high))
        judged.append((sum(r.state != KEPT for r in results), results))
    judged.sort(key=lambda j: j[0])
    return judged[0][1] + [r for _, results in judged[1:] if all(r.state == KEPT for r in results) for r in results]
