"""Buildings made up to try a rule on: what it asks of each shows a person what a worked-out limit comes to, and shows
the code a rule that another one always outdoes."""

from __future__ import annotations

from collections.abc import Iterable
from functools import cache, lru_cache
from itertools import product
from typing import Any

from .expression import Unknown, Wrong, names_in, work_out
from .project import MEASURES
from .rules import AT_LEAST_OP, AT_MOST_OP, BETWEEN, PRESENT
from .wording import roles_of

#: A storey's height and a flat's area in the made-up buildings.
_STOREY, _FLAT = 3.0, 110.0
#: What a building is for, by the kinds it is of.
_USES: dict[str, tuple[str, ...]] = {
    "konut": ("konut",),
    "dükkânlı konut": ("konut", "ticaret"),
    "ticaret": ("ticaret", "umumi"),
    "umumi bina": ("umumi",),
}
#: The uses few rules speak of: a rule is tried on them where it names one, by the last of their kinds.
_RARE: dict[str, tuple[str, ...]] = {"sanayi": ("sanayi",), "küçük sanayi": ("kucuk_sanayi",), "akaryakıt istasyonu": ("umumi", "akaryakit"), "konut dışı kentsel çalışma": ("kentsel_calisma",), "pasaj": ("ticaret", "umumi", "pasaj"), "genel otopark": ("umumi", "genel_otopark")}
#: What a building of any use may be or not, as most of them are.
_MOSTLY = {"ayrik": True, "kose": False, "cikmali": True, "yagmurlama": False}


def building(storeys: int, use: str = "konut", parcel: float = 600.0, **ways: bool) -> dict[str, Any]:
    """One building's sizes and kinds, by the names a rule may use; ``ways`` are the ones of ``_MOSTLY`` it is not like
    the others in."""
    kinds, ways = (_USES | _RARE)[use], _MOSTLY | ways
    homes = "konut" in kinds
    ground = parcel * 0.35
    units = 1 if storeys <= 2 and parcel < 500 else max(1, int(ground / _FLAT)) * storeys
    lifts = 0 if storeys < 3 else 1 if storeys < 10 else 2
    out: dict[str, Any] = {m.name: 1.0 for m in MEASURES.values() if m.kind == "proje"}
    return out | {name: name in kinds for uses in (_USES, _RARE) for own in uses.values() for name in own} | ways | {
        "asansorlu": lifts > 0,
        "bitisik": not ways["ayrik"],
        "kat_adedi": storeys,
        "toplam_kat": storeys + 1,
        "bahce_kat_adedi": storeys,
        "bina_yuksekligi": _STOREY * storeys,
        "yapi_yuksekligi": _STOREY * (storeys + 1),
        "parsel_alani": parcel,
        "parsel_cephesi": round(parcel**0.5, 2),
        "parsel_derinligi": round(parcel**0.5, 2),
        "yol_sayisi": 1 + ways["kose"],
        "yan_yol_sayisi": int(ways["kose"]),
        "yan_bahce_sayisi": 2 - ways["kose"] if ways["ayrik"] else 0,
        "taban_alani": ground,
        "insaat_alani": ground * storeys,
        "taks": 0.35,
        "emsal": 0.35 * storeys,
        "bagimsiz_bolum_sayisi": units,
        "konut_sayisi": units if homes else 0,
        "ust_kat_konut_sayisi": units - units // storeys if homes else 0,
        "asansor_sayisi": lifts,
        "otopark_sayisi": units,
    }


def _named(*rules: dict[str, Any]) -> frozenset[str]:
    """What the rules hang on that is no size of every building: the kinds they name."""
    names = {n for r in rules for text in (r.get("when", ""), r["tests"][0].get("limit", 0.0)) if text for n in names_in(text)}
    return frozenset(({"ayrik"} if "bitisik" in names else set()) | names & {*_MOSTLY, *(own[-1] for own in _RARE.values())})


@cache
def _buildings(named: frozenset[str]) -> list[dict[str, Any]]:
    """Every height, use and parcel, each kind the rules name both ways."""
    storeys, parcels = (1, 2, 3, 4, 5, 6, 8, 10, 12, 16, 21, 25), (200.0, 400.0, 1000.0, 3000.0)
    uses = [*_USES, *(use for use, own in _RARE.items() if own[-1] in named)]
    either = [n for n in _MOSTLY if n in named]
    ways = [dict(zip(either, way, strict=True)) for way in product((True, False), repeat=len(either))]
    return [building(*one, **way) for *one, way in product(storeys, uses, parcels, ways)]


def _worked(when: str, limit: float | str, names: dict[str, Any]) -> float | None:
    """A limit for a building; None where it does not hold, or hangs on what no made-up building has."""
    try:
        return float(work_out(limit, names)) if not when or work_out(when, names) else None
    except (Unknown, Wrong, TypeError):
        return None


@lru_cache(maxsize=512)
def _everywhere(when: str, limit: float | str, named: frozenset[str]) -> tuple[float | None, ...]:
    return tuple(_worked(when, limit, names) for names in _buildings(named))


def _asked(rule: dict[str, Any], named: frozenset[str]) -> tuple[float | None, ...]:
    """What the rule asks of each made-up building of the kinds named."""
    return _everywhere(rule.get("when", ""), rule["tests"][0].get("limit", 0.0), named)


def holds_somewhere(rule: dict[str, Any]) -> bool:
    return any(limit is not None for limit in _asked(rule, _named(rule)))


def outdone(rules: list[dict[str, Any]]) -> dict[int, int]:
    """The rules that change nothing, each with the one that binds the same thing more tightly wherever it holds."""
    out: dict[int, int] = {}
    for i, loose in enumerate(rules):
        for j, tight in enumerate(rules):
            if i != j and j not in out and outdoes(tight, loose):
                out[i] = j
                break
    return out


def outdoes(tight: dict[str, Any], loose: dict[str, Any]) -> bool:
    """Whether a rule leaves another nothing to say: it holds wherever the other does, and never asks for less."""
    a, b = tight["tests"][0], loose["tests"][0]
    if a["measure"] != b["measure"] or a["op"] != b["op"] or a["op"] not in (AT_LEAST_OP, AT_MOST_OP):
        return False
    if tight.get("scope", "her") != loose.get("scope", "her") or not _covers(tight.get("roles", []), loose.get("roles", [])):
        return False
    # Under a limit with an exception, one without any still tells a sure breach.
    if tight.get("doubt") and not loose.get("doubt"):
        return False
    named = _named(tight, loose)
    return all(
        own is None or other is not None and (other >= own if a["op"] == AT_LEAST_OP else other <= own)
        for own, other in zip(_asked(loose, named), _asked(tight, named), strict=True)
    )


def tighter(tight: dict[str, Any], loose: dict[str, Any]) -> bool:
    """Whether a rule asks for something else than another where both hold: a limit written twice is a repeat."""
    named = _named(tight, loose)
    return any(own is not None and other != own for own, other in zip(_asked(loose, named), _asked(tight, named), strict=True))


def _covers(wide: Iterable[str], narrow: Iterable[str]) -> bool:
    """Whether what the narrow kinds name is all among the wide ones: “yan” takes in “açık yan”."""
    wide, narrow = list(wide), list(narrow)
    return not wide or bool(narrow) and all(any(set(w.split()) <= set(n.split()) for w in wide) for n in narrow)


#: The kinds only a building with homes has: a rule of them says the same with “konut” before it and without.
_OF_HOMES = {"yatak odası", "oturma odası", "mutfak", "banyo", "hol", "oda", "kiler", "balkon", "giriş", "iç merdiven", "daire girişi", "iç kapı", "balkon kapısı"}


def alike(one: list[dict[str, Any]], other: list[dict[str, Any]]) -> bool:
    """Whether two readings of a clause ask the same of every made-up building."""
    return all(mine == theirs for mine, theirs in _of_each(one, other))


def agreed(rule: dict[str, Any], other: list[dict[str, Any]]) -> bool:
    """Whether another reading has this rule: in one of its own, or in several together."""
    return any(alike([rule], [o]) for o in other) or all(mine.items() <= theirs.items() for mine, theirs in _of_each([rule], other))


def _of_each(one: list[dict[str, Any]], other: list[dict[str, Any]]) -> Iterable[tuple[dict[tuple[str, ...], Any], dict[tuple[str, ...], Any]]]:
    """What two sets of rules ask of one building after the other."""
    named = _named(*one, *other)
    asked = [[(r, _asked(r, named)) for r in rules] for rules in (one, other)]
    for n, names in enumerate(_buildings(named)):
        yield tuple(_all_asked([(r, limits[n]) for r, limits in rules], names) for rules in asked)  # type: ignore[misc]


def _all_asked(rules: list[tuple[dict[str, Any], float | None]], names: dict[str, Any]) -> dict[tuple[str, ...], Any]:
    """The tightest limit of each kind of thing in one building; under an exception and without one apart."""
    out: dict[tuple[str, ...], Any] = {}
    for rule, limit in rules:
        if limit is None:
            continue
        test = rule["tests"][0]
        own = limit if test["op"] != BETWEEN else (limit, test.get("high"))
        for kind in _kinds(test["measure"], rule.get("roles", [])):
            if kind in _OF_HOMES and not names["konut"] or kind == "normal kat" and names["kat_adedi"] == 1:
                continue
            key = (test["measure"], test["op"], kind, rule.get("scope", "her"), "istisna" if rule.get("doubt") else "")
            if test["op"] == PRESENT or key not in out:
                out[key] = own
            elif test["op"] != BETWEEN:
                out[key] = max(own, out[key]) if test["op"] == AT_LEAST_OP else min(own, out[key])
    return out


def _kinds(measure: str, roles: list[str]) -> list[str]:
    """The narrowest kinds a rule speaks of: “yan” is “açık yan” and “kapalı yan”."""
    every = roles_of(measure)
    narrow = [r for r in every if not any(r != o and set(r.split()) < set(o.split()) for o in every)]
    return [n for n in narrow if _covers(roles, [n])] or ["hepsi"]


def examples(rule: dict[str, Any]) -> list[tuple[str, float]]:
    """What a limit that changes with the building comes to for a few of them: (“5 katlı”, 3.5)."""
    limit = rule["tests"][0].get("limit", 0.0)
    if not isinstance(limit, str):
        return []
    found = [(f"{s} katlı", _worked(rule.get("when", ""), limit, building(s))) for s in (2, 4, 5, 8, 12, 21)]
    return [(name, value) for name, value in found if value is not None]
