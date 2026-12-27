"""The numbers a clause sets, read from its words: “… 1.20 metreden az olamaz” is at least 1,20 m. What the language
model says a clause limits is held against this."""

from __future__ import annotations

import re
from dataclasses import dataclass

from .rules import AT_LEAST_OP, AT_MOST_OP
from .vocabulary import NUMBER_WORDS, NUMBERS_TOO, fold, lower

_NUMBER = re.compile(
    r"(?<![\d/.,-])(?:(%|\byüzde)\s*)?(\d+(?:[.,]\d+)?)\s*(m2|m²|metrekare|metre|santimetre|cm|mm|m\b|%|kat\b|adet\b)?(?![\d/])", re.IGNORECASE
)
_LEAST_AFTER = re.compile(
    r"\b(az|düşük|küçük|dar|kısa|alçak|altında|aşağı)\s+(olamaz|olmamak|olmayacak|olmaması|olmaz|yapılamaz|bırakılamaz)|fazla\s+yaklaş|düşürülemez|düşürülebilir|kadar düşür"
)
_MOST_AFTER = re.compile(
    r"\b(fazla|büyük|yüksek|geniş|çok|üstünde|üzerinde|yukarı)\s+(olamaz|olmamak|olmayacak|olmaması|olmaz|yapılamaz|taşamaz)|aşamaz|aşmamak|aşmayan|aşmayacak|geçemez|geçmemek|geçmeyen|geçmeyecek"
)
_LEAST_BEFORE = re.compile(r"\b(en az|asgari|minimum|min\.)\s*(\S+\s+){0,3}$")
_MOST_BEFORE = re.compile(r"\b(en fazla|en çok|azami|maksimum|maks\.|max\.)\s*(\S+\s+){0,3}$")
#: “…, en fazla;” over a list: every number under it is bound that way.
_LEAST_LIST = re.compile(r"\b(en az|asgari)( [a-zçğıöşü]+){0,2}\s*[;:]$")
_MOST_LIST = re.compile(r"\b(en fazla|en çok|azami)( [a-zçğıöşü]+){0,2}\s*[;:]$")

UNITS = {"metrekare": "m²", "m2": "m²", "m²": "m²", "metre": "m", "m": "m", "santimetre": "cm", "cm": "cm", "mm": "mm", "%": "%", "kat": "kat", "adet": "adet"}
_TO_METRES = {"m": 1.0, "cm": 0.01, "mm": 0.001}


@dataclass(frozen=True)
class Limit:
    value: float
    unit: str
    #: “en az”, “en çok”, or empty when the words do not tell.
    op: str
    words: str


def limits_in(text: str) -> list[Limit]:
    """Every number of a clause with its unit, the way it binds and the words round it."""
    lines = [re.sub(r"^\s*(\(\d+\)|[a-zçğıöşü]{1,5}\)|\d+\))\s", "", line) for line in text.split("\n")]
    flat = " ".join(" ".join(lines).split())
    head = lower(" ".join(lines[0].split()))
    over = AT_LEAST_OP if _LEAST_LIST.search(head) else AT_MOST_OP if _MOST_LIST.search(head) else ""
    out = []
    for found in _NUMBER.finditer(flat):
        unit = "%" if found[1] else UNITS.get(lower(found[3] or ""), "")
        after = re.split(r"(?<=[a-zçğıöşü])[.](?:\s|$)", lower(flat[found.end() : found.end() + 240]))[0]
        before = lower(flat[max(0, found.start() - 45) : found.start()])
        least, most = _LEAST_BEFORE.search(before), _MOST_BEFORE.search(before)
        if not least and not most:
            a, b = _LEAST_AFTER.search(after), _MOST_AFTER.search(after)
            # The nearer of the two is the number's own.
            least, most = (a, None) if a and (not b or a.start() < b.start()) else (None, b)
        op = AT_LEAST_OP if least and not most else AT_MOST_OP if most and not least else over
        around = flat[max(0, found.start() - 60) : found.end() + 40].strip()
        out.append(Limit(float(found[2].replace(",", ".")), unit, op, around))
    return out


def numbers_in(text: str, sure: bool = False) -> set[float]:
    """Every number a clause writes, in figures or in words (“dört kattan fazla”); ``sure``: without the words that may
    be no number."""
    figures = {float(n.replace(",", ".")) for n in re.findall(r"\d+(?:[.,]\d+)?", text)}
    return figures | {float(NUMBER_WORDS[w]) for w in re.findall(r"\w+", lower(text)) if w in NUMBER_WORDS and not (sure and w in NUMBERS_TOO)}


def quoted(text: str, said: str) -> str | None:
    """The clause's own words the model points at, as they stand in it; None when they do not."""
    flat = " ".join(text.split())
    words = " ".join(said.replace("…", " ").replace("...", " ").strip(" \"“”'").split())
    plain = fold(flat)
    at = plain.find(fold(words))
    if len(words.split()) >= 3 and at >= 0 and len(plain) == len(flat):
        return flat[at : at + len(words)]
    # Quoted with a word left out: the longest run of its words that stands in the clause.
    parts = fold(words).split()
    best: list[str] = []
    for i in range(len(parts)):
        for j in range(len(parts), i + max(3, len(best)), -1):
            if " ".join(parts[i:j]) in plain:
                best = parts[i:j]
                break
    if len(best) < 4 or len(best) * 2 < len(parts):
        return None
    at = plain.find(" ".join(best))
    return flat[at : at + len(" ".join(best))] if len(plain) == len(flat) else " ".join(best)


def same(limit: Limit, value: float, unit: str) -> bool:
    """Whether a clause's number is the one meant: in the measure's own unit or in another of the same kind."""
    if abs(limit.value - value) < 1e-9:
        return True
    if limit.unit in _TO_METRES and unit in _TO_METRES:
        return abs(limit.value * _TO_METRES[limit.unit] - value * _TO_METRES[unit]) < 1e-9
    return False
