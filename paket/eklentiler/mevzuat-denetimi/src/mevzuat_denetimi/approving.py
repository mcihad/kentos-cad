"""The person's word on the rules of a document's clauses: approved, corrected, written by hand, or left out. A clause
goes by its rules once all of them are approved; until then it is asked of the language model as any other."""

from __future__ import annotations

import re
from collections.abc import Iterator
from contextlib import contextmanager
from typing import Any

from .documents import Clause, Document
from .files import write_json
from .project import MEASURES
from .rules import BETWEEN, PRESENT
from .tried import holds_somewhere, outdoes, tighter
from .vocabulary import fold, opening
from .wording import formula, parts, role, rule_words

#: Why a clause no rule is wanted of is audited no more, or is left to a person where the clause's own words are not
#: kept for them.
LEFT_OUT, BY_HAND = "kurum denetimden çıkardı", "elle bakılacak"
#: What a sorted document knows of a clause that its rules bring with them.
_OF_RULES = ("rules", "by_hand", "none", "second", "model", "date", "conditions", "paper")

#: A clause that stands back where the plan has its own value.
_PLAN_FIRST = re.compile(r"\bplan\w* (?:\w+ ){0,3}(?:aksine|belirlenme|belirtilme|gosterilme|yoksa)")
_PLANS = {("cekme_mesafesi", "ön"): "Ön bahçe", ("cekme_mesafesi", "yan"): "Yan bahçe", ("cekme_mesafesi", "arka"): "Arka bahçe", ("kat_adedi", ""): "Kat adedi", ("bina_yuksekligi", ""): "Yençok", ("taks", ""): "TAKS", ("emsal", ""): "KAKS"}
#: What a building may do without, by the kind of thing a measure is of.
_SPARED = {"çıkma": "Çizimde çıkma yok", "rampa": "Çizimde rampa yok", "ışıklık": "Yapıda ışıklık yok", "hava bacası": "Yapıda hava bacası yok", "otopark": "Çizimde otopark yeri yok", "asansör": "Yapıda asansör yok", "dükkân": "Yapıda dükkân yok"}
#: The kinds a building may do without though it has the others: with the project that cannot.
_SPARED_KINDS = {
    "ortak merdiven": "toplam_kat > 1 and bagimsiz_bolum_sayisi > 1",
    "normal kat": "kat_adedi > 1",
    "bodrum kat": "",
    "asma kat": "",
    "iç merdiven": "",
    "yangın merdiveni": "",
    "balkon kapısı": "",
    "otopark kapısı": "",
    "ortak alan kapısı": "",
}


# ---------------------------------------------------------------- what a clause's rules have come to
def waits(known: dict[str, Any]) -> bool:
    """Whether a rule of the clause waits for a person: until then the audits go by none of them."""
    return any(not r.get("ok") for r in known.get("rules") or [])


def decided(known: dict[str, Any]) -> None:
    """After a person's word on a rule: with every one approved they become the clause's ready check, and what no rule
    could hold is what the report has a person look at."""
    known.pop("conditions", None)
    known.pop("paper", None)
    if known.get("rules") and not waits(known):
        known["conditions"] = joined(known["rules"])
        known.pop("second", None)
        if by_hand := known.get("by_hand"):
            known["paper"] = {"why": by_hand}


def forget(known: dict[str, Any]) -> None:
    """The clause is as it was before it was read: it is read again with the ones that never were."""
    for name in _OF_RULES:
        known.pop(name, None)


def leave_out(known: dict[str, Any]) -> None:
    """The clause is audited no more, whatever it asks."""
    known |= {"how": "ilgisiz", "why": LEFT_OUT}


def leave_to_person(known: dict[str, Any]) -> None:
    """The clause is not asked of the model again: the report has a person look at it."""
    known |= {"how": "belge", "why": known.get("by_hand") or BY_HAND, "person": True}


def take_back(known: dict[str, Any]) -> None:
    """The clause is audited again, by its rules or by the model."""
    for name in ("how", "why", "person"):
        known.pop(name, None)


def is_left_out(known: dict[str, Any]) -> bool:
    return known.get("how") == "ilgisiz" and known.get("why") == LEFT_OUT


def is_left_to_person(known: dict[str, Any]) -> bool:
    return bool(known.get("person"))


def joined(rules: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """The rules as conditions: what is asked of one room of a flat, or of one lift, is asked of it together."""
    out: list[dict[str, Any]] = []
    for rule in rules:
        rule = {k: v for k, v in rule.items() if k != "ok"}
        one = rule.get("scope") in ("daire", "bina")
        same_thing = next((o for o in out if one and all(o.get(k) == rule.get(k) for k in ("scope", "roles", "when"))), None)
        if same_thing is None:
            out.append({**rule, "tests": list(rule["tests"])})
        else:
            same_thing["tests"] += rule["tests"]
            if same_thing["title"] != rule["title"]:
                same_thing["title"] = opening((rule.get("roles") or [same_thing["title"]])[0])
    return out


def keep(document: Document) -> None:
    """Writes what is known of the document's clauses beside it."""
    assert document.folder is not None
    write_json(document.folder / "denetimler.json", {"about": "Hükümlerin konusu ve kuralları.", "clauses": document.checks})


def against(document: Document) -> dict[tuple[str, int], str]:
    """The rules that leave another clause's rule nothing to say, and the ones so left, each with the other in words. A
    regulation seldom writes a limit that never binds: one of the two was misread. The same limit written twice is no
    fault."""
    by_measure: dict[str, list[tuple[Clause, int, dict[str, Any]]]] = {}
    for clause in document.clauses:
        known = document.checks.get(clause.id, {})
        for n, rule in enumerate([] if known.get("how") else known.get("rules") or []):
            by_measure.setdefault(rule["tests"][0]["measure"], []).append((clause, n, rule))
    out: dict[tuple[str, int], str] = {}
    for mine in by_measure.values():
        for one, n, tight in mine:
            for other, m, loose in mine:
                if one is not other and outdoes(tight, loose) and not outdoes(loose, tight) and tighter(tight, loose):
                    out.setdefault((one.id, n), f"{other.ref}: {rule_words(loose)}")
                    out.setdefault((other.id, m), f"{one.ref}: {rule_words(tight)}")
    return out


# ---------------------------------------------------------------- a rule written by hand
class WrongField(ValueError):
    """What is wrong in a rule's form and how to write it, with the argument of ``written`` it was given in."""

    def __init__(self, field: str, why: str) -> None:
        super().__init__(why)
        self.field = field


@contextmanager
def _in_field(name: str) -> Iterator[None]:
    try:
        yield
    except ValueError as why:
        raise WrongField(name, str(why)) from None


def written(clause: Clause | None, before: dict[str, Any] | None, *, title: str, measure: str, roles: str = "", op: str, limit: str = "", high: str = "", scope: str = "her", when: str = "", doubt: str = "") -> list[dict[str, Any]]:
    """A rule as a person writes it in a form, one for each kind the plan has a value of its own for. What the form does
    not ask stays as it was ``before``; :class:`WrongField` says what is wrong with it."""
    if not title.strip():
        raise WrongField("title", "Kurala bir ad yazın: raporda bu adla görünür.")
    test: dict[str, Any] = {"measure": measure, "op": op}
    if op != PRESENT:
        with _in_field("limit"):
            test["limit"] = _limit(limit, "Kuralın sınırını yazın.")
    if op == BETWEEN:
        with _in_field("high"):
            test["high"] = _limit(high, "Arasında için üst sınırı da yazın.")
            if isinstance(test["limit"], float) and isinstance(test["high"], float) and test["high"] <= test["limit"]:
                raise ValueError("Üst sınır alt sınırdan büyük olmalı.")
    with _in_field("roles"):
        kinds = role(measure, roles)
    rule: dict[str, Any] = {"title": title.strip().rstrip("."), "tests": [test]}
    if kinds:
        rule["roles"] = kinds
    if scope == "daire" and MEASURES[measure].kind == "mahal" or scope == "bina" and MEASURES[measure].kind != "proje":
        rule["scope"] = scope
    with _in_field("when"):
        if only := parts(when):
            rule["when"] = only
            if not holds_somewhere(rule):
                raise ValueError(f"“{when}” hiçbir yapıda birlikte sağlanmaz.")
    if doubt.strip():
        rule["doubt"] = doubt.strip()
    if before is not None and before["tests"][0]["measure"] == measure and before.get("roles", []) == kinds:
        rule |= {k: before[k] for k in ("plan", "spare", "advice", "absent", "needed", "quote") if k in before}
        return [rule]
    if rule.get("scope") != "daire":
        rule |= spared(measure, kinds)
    if clause is None:
        return [rule]
    rule["quote"] = (before or {}).get("quote") or " ".join(clause.plain.split()[:14])
    return planned(clause, rule)


def _limit(text: str, missing: str) -> float | str:
    if not text.strip():
        raise ValueError(missing)
    return formula(text)


def planned(clause: Clause, rule: dict[str, Any]) -> list[dict[str, Any]]:
    """The rule of a clause that stands back for the plan's own value: one for each kind the plan has a value for."""
    test = rule["tests"][0]
    if test["op"] == PRESENT or not _PLAN_FIRST.search(fold(clause.plain)):
        return [rule]
    plans = [(r, _PLANS.get((test["measure"], r))) for r in rule.get("roles") or [""]]
    if not any(plan for _, plan in plans):
        return [rule]
    return [rule | ({"roles": [r]} if r else {}) | ({"plan": plan} if plan else {}) for r, plan in plans]


def spared(measure: str, roles: list[str]) -> dict[str, str]:
    """What is said when the drawing has none of the things a rule speaks of, where a building may do without them."""
    kind = MEASURES[measure].kind
    named = roles and all(r in _SPARED_KINDS for r in roles)
    if kind == "mahal":
        return {"absent": f"Çizimde {' ya da '.join(roles) or 'mahal'} bulunamadı"}
    if named:
        needed = " or ".join(f"({n})" if " " in n else n for n in dict.fromkeys(_SPARED_KINDS[r] for r in roles) if n)
        return {"absent": f"Yapıda {' ya da '.join(roles)} yok"} | ({"needed": needed} if needed else {})
    return {"absent": _SPARED[kind]} if kind in _SPARED else {}
