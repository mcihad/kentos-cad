"""Buildings made up to try a rule on: what it asks of each shows a person what a worked-out limit comes to, and shows
the code a rule that another one always outdoes."""

from __future__ import annotations

from collections.abc import Iterable
from functools import cache
from itertools import product
from typing import Any

from .expression import Unknown, Wrong, work_out
from .project import MEASURES
from .rules import AT_LEAST_OP, AT_MOST_OP, BETWEEN, PRESENT
from .wording import roles_of

#: A storey's height and a flat's area in the made-up buildings.
_STOREY, _FLAT = 3.0, 110.0
_USES = {"konut": (True, False, False), "dükkânlı konut": (True, True, False), "ticaret": (False, True, False), "umumi bina": (False, False, True)}


def building(storeys: int, use: str = "konut", parcel: float = 600.0, detached: bool = True, sprinkled: bool = False) -> dict[str, Any]:
    """One building's sizes and kinds, by the names a rule may use."""
    homes, shops, public = _USES[use]
    ground = parcel * 0.35
    units = 1 if storeys <= 2 and parcel < 500 else max(1, int(ground / _FLAT)) * storeys
    lifts = 0 if storeys < 3 else 1 if storeys < 10 else 2
    out: dict[str, Any] = {m.name: 1.0 for m in MEASURES.values() if m.kind == "proje"}
    return out | {
        "konut": homes,
        "ticaret": shops,
        "umumi": public,
        "asansorlu": lifts > 0,
        "yagmurlama": sprinkled,
        "ayrik": detached,
        "bitisik": not detached,
        "kat_adedi": storeys,
        "toplam_kat": storeys + 1,
        "bahce_kat_adedi": storeys,
        "bina_yuksekligi": _STOREY * storeys,
        "yapi_yuksekligi": _STOREY * (storeys + 1),
        "parsel_alani": parcel,
        "parsel_cephesi": round(parcel**0.5, 2),
        "taban_alani": ground,
        "insaat_alani": ground * storeys,
        "taks": 0.35,
        "emsal": 0.35 * storeys,
        "bagimsiz_bolum_sayisi": units,
        "ust_kat_konut_sayisi": units - units // storeys if homes else 0,
        "asansor_sayisi": lifts,
        "otopark_sayisi": units,
    }


@cache
def _buildings() -> list[dict[str, Any]]:
    storeys, parcels, either = (1, 2, 3, 4, 5, 6, 8, 10, 12, 16, 21, 25), (200.0, 400.0, 1000.0, 3000.0), (True, False)
    return [building(*one) for one in product(storeys, _USES, parcels, either, either)]


def _worked(when: str, limit: float | str, names: dict[str, Any]) -> float | None:
    """A limit for a building; None where it does not hold, or hangs on what no made-up building has."""
    try:
        return float(work_out(limit, names)) if not when or work_out(when, names) else None
    except (Unknown, Wrong, TypeError):
        return None


@cache
def _everywhere(when: str, limit: float | str) -> tuple[float | None, ...]:
    return tuple(_worked(when, limit, names) for names in _buildings())


def _asked(rule: dict[str, Any]) -> tuple[float | None, ...]:
    """What the rule asks of each made-up building."""
    return _everywhere(rule.get("when", ""), rule["tests"][0].get("limit", 0.0))


def holds_somewhere(rule: dict[str, Any]) -> bool:
    return any(limit is not None for limit in _asked(rule))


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
    return all(
        own is None or other is not None and (other >= own if a["op"] == AT_LEAST_OP else other <= own)
        for own, other in zip(_asked(loose), _asked(tight), strict=True)
    )


def _covers(wide: Iterable[str], narrow: Iterable[str]) -> bool:
    """Whether what the narrow kinds name is all among the wide ones: “yan” takes in “açık yan”."""
    wide, narrow = list(wide), list(narrow)
    return not wide or bool(narrow) and all(any(set(w.split()) <= set(n.split()) for w in wide) for n in narrow)


#: The kinds only a building with homes has: a rule of them says the same with “konut” before it and without.
_OF_HOMES = {"yatak odası", "oturma odası", "mutfak", "banyo", "hol", "oda", "kiler", "balkon", "giriş", "iç merdiven", "daire girişi", "iç kapı", "balkon kapısı"}


def alike(one: list[dict[str, Any]], other: list[dict[str, Any]]) -> bool:
    """Whether two readings of a clause ask the same of every made-up building."""
    return all(_all_asked(one, n, names) == _all_asked(other, n, names) for n, names in enumerate(_buildings()))


def agreed(rule: dict[str, Any], other: list[dict[str, Any]]) -> bool:
    """Whether another reading has this rule: in one of its own, or in several together."""
    return any(alike([rule], [o]) for o in other) or all(_all_asked([rule], n, names).items() <= _all_asked(other, n, names).items() for n, names in enumerate(_buildings()))


def _all_asked(rules: list[dict[str, Any]], n: int, names: dict[str, Any]) -> dict[tuple[str, ...], Any]:
    """The tightest limit of each kind of thing in the building ``n``; under an exception and without one apart."""
    out: dict[tuple[str, ...], Any] = {}
    for rule in rules:
        if (limit := _asked(rule)[n]) is None:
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
