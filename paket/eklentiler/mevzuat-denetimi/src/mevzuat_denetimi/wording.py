"""A rule as a person reads it and writes it: the measure and its limit in words, and the projects it holds in as short
parts (“kat adedi > 4”, “ayrık nizam”) that anyone can write and the code works out."""

from __future__ import annotations

import re
from typing import Any

from .expression import Unknown, Wrong, names_in, work_out
from .project import MEASURES
from .rules import Test, metres, wanted
from .vocabulary import ROOMS, fold, listed, within

#: What kind of project a rule may hold in, by its name in an expression: how it is said, how the others are, and the
#: words that mean it.
FLAGS: dict[str, tuple[str, str, tuple[str, ...]]] = {
    "konut": ("konutu olan yapı", "konutu olmayan yapı", ("konut", "mesken")),
    "ticaret": ("dükkânı olan yapı", "dükkânı olmayan yapı", ("ticar", "dukkan", "isyeri", "is yeri", "buro", "ofis")),
    "umumi": ("umumi bina", "umumi olmayan bina", ("umumi", "kamu")),
    "sanayi": ("sanayi yapısı", "sanayi yapısı olmayan yapı", ("sanayi", "fabrika", "imalathane")),
    "kucuk_sanayi": ("küçük sanayi yapısı", "küçük sanayi yapısı olmayan yapı", ("kucuk sanayi",)),
    "akaryakit": ("akaryakıt istasyonu", "akaryakıt istasyonu olmayan yapı", ("akaryakit", "benzin istasyon")),
    "kentsel_calisma": ("konut dışı kentsel çalışma yapısı", "konut dışı kentsel çalışma yapısı olmayan yapı", ("konut disi kentsel calisma", "kentsel calisma")),
    "genel_otopark": ("genel otopark", "genel otopark olmayan yapı", ("genel otopark", "umumi otopark", "bolge otopark")),
    "pasaj": ("pasajı olan yapı", "pasajı olmayan yapı", ("pasaj",)),
    "kose": ("köşe başı parsel", "köşe başı olmayan parsel", ("kose basi", "kose parsel", "kosede", "kose")),
    "cikmali": ("çıkması olan yapı", "çıkması olmayan yapı", ("cikma", "balkon")),
    "asansorlu": ("asansörlü yapı", "asansörsüz yapı", ("asansor",)),
    "ayrik": ("ayrık nizam", "ayrık olmayan nizam", ("ayrik",)),
    "bitisik": ("bitişik nizam", "bitişik olmayan nizam", ("bitisik", "blok")),
    "yagmurlama": ("yağmurlama sistemi olan yapı", "yağmurlama sistemi olmayan yapı", ("yagmurlama", "sprink")),
}

#: The sizes a rule may hang on, the ones regulations name first.
SIZES = tuple(m.name for m in MEASURES.values() if m.kind == "proje")
_SHORT = (("kat adedi", "kat_adedi"), ("kat sayisi", "kat_adedi"), ("kat", "kat_adedi"), ("yukseklik", "bina_yuksekligi"), ("parsel", "parsel_alani"))

_NUMBER = r"(\d+(?:[.,]\d+)?)"
_SIGNS = {">=": ">=", "≥": ">=", "=>": ">=", "<=": "<=", "≤": "<=", "=<": "<=", ">": ">", "<": "<", "==": "==", "=": "=="}
_SPAN = re.compile(rf"{_NUMBER}\s*(?:m|m2|m²)?\s*(?:[-–…]|ile|ila)\s*{_NUMBER}")
#: What the words round a number say of it, the longer first: “en az 5”, “5 ve üzeri”, “4’ten fazla”, “3’e kadar”.
_SAID = (
    (">=", re.compile(rf"en az\s*{_NUMBER}|{_NUMBER}\D*\bve (?:daha )?(?:uzeri|ustu|fazla|cok|yukari)")),
    ("<=", re.compile(rf"en (?:cok|fazla)\s*{_NUMBER}|{_NUMBER}\D*\b(?:kadar|gecmeyen|asmayan|ve (?:daha )?(?:alti|az))")),
    (">", re.compile(rf"{_NUMBER}\D*\b(?:fazla|cok|buyuk|yuksek|asan|gecen|ustu|uzeri)")),
    ("<", re.compile(rf"{_NUMBER}\D*\b(?:az|kucuk|alcak|alti)\b")),
)

#: The words that turn a kind of project round: “ticaret değil”, “asansörsüz”, “konut dışı”.
_NOT = re.compile(r"\bdegil|\bolmayan|\bharic|\bdisi|\w{4}s[iu]z\b|^not\b|^!")
_OR = re.compile(r"\bya da\b|\bveya\b|\byahut\b|\bor\b|\|")
#: What to write, for whoever wrote what cannot be read.
HOW = "Şöyle yazın: kat adedi > 4, bina yüksekliği <= 21.50, parsel alanı 250-600, konut, ticaret değil, ayrık nizam."


def part(text: str) -> str:
    """One condition a person or the model wrote, as the expression it is; ValueError says what is wrong with it."""
    plain = fold(text).replace("’", "'").strip(" .")
    if _OR.search(plain):
        raise ValueError(f"“{text}” iki ayrı durumdur: “ya da” ile ayrılan her durum için ayrı kural yazın.")
    if not re.search(r"\d", plain):
        found = {n: max(said, key=len) for n, (_, _, words) in FLAGS.items() if (said := [w for w in words if w in plain])}
        # “küçük sanayi” speaks of no other industry, “konut dışı kentsel çalışma” of no dwelling.
        names = [n for n, word in found.items() if not any(word in other and word != other for other in found.values())]
        if len(names) != 1:
            raise ValueError(f"“{text}” anlaşılmadı. {HOW}")
        rest = plain.replace(found[names[0]], "x" * len(found[names[0]]))
        return f"not {names[0]}" if _NOT.search(rest) else names[0]
    size = _size(plain)
    if size is None:
        raise ValueError(f"“{text}” hangi ölçüyü sınırlıyor, anlaşılmadı. {HOW}")
    rest = plain.replace(size, " ").replace("m2", "m²")
    figures = re.findall(_NUMBER, rest)
    if len(figures) > (2 if _SPAN.search(rest) else 1):
        raise ValueError(f"“{text}” birden çok koşul: her birini ayrı yazın. {HOW}")
    if found := _SPAN.search(rest):
        low, high = (_figure(n) for n in found.groups())
        return f"{size} >= {low} and {size} <= {high}"
    sign = next((s for s in _SIGNS if s in rest), None)
    if sign and (found := re.search(_NUMBER, rest[rest.index(sign) :])):
        return f"{size} {_SIGNS[sign]} {_figure(found[1])}"
    for op, said in _SAID:
        if found := said.search(rest):
            return f"{size} {op} {_figure(next(g for g in found.groups() if g))}"
    if found := re.search(_NUMBER, rest):
        return f"{size} == {_figure(found[1])}"
    raise ValueError(f"“{text}” anlaşılmadı. {HOW}")


def parts(text: str) -> str:
    """Several of them, separated by commas, semicolons or “ve”, all of which have to hold; empty for none."""
    # A comma between two digits is a decimal's.
    found = [p for p in re.split(r";|\n|,(?!\d)|\s+ve\s+(?!\w*\s*(?:üzeri|üstü|fazla|çok|altı|az|yukarı))|\s+and\s+", text) if p.strip()]
    return " and ".join(dict.fromkeys(part(p) for p in found))


def _figure(text: str) -> str:
    return f"{float(text.replace(',', '.')):g}"


def _size(plain: str) -> str | None:
    """The size a text names: by its name, by its title, or as it is called for short."""
    for name in sorted(SIZES, key=len, reverse=True):
        if name in plain:
            return name
    for name in sorted(SIZES, key=lambda n: -len(MEASURES[n].title)):
        if fold(MEASURES[name].title) in plain:
            return name
    return next((name for word, name in _SHORT if re.search(rf"\b{word}", plain)), None)


# ---------------------------------------------------------------- in words
_PART = re.compile(r"(\w+) (>=|<=|>|<|==) (-?[\d.]+)")
_SHOWN = {">=": "≥", "<=": "≤", ">": ">", "<": "<", "==": "="}


def only_words(when: str) -> str:
    """The projects a rule holds in: “kat adedi > 4 ve ayrık nizam”; what is no list of parts stands as it is written."""
    said = []
    for one in when.split(" and ") if when else []:
        found = _PART.fullmatch(one)
        if found and found[1] in MEASURES:
            m = MEASURES[found[1]]
            said.append(f"{within(m.title)} {_SHOWN[found[2]]} {metres(float(found[3]), m.unit)}")
        elif one.removeprefix("not ") in FLAGS:
            said.append(FLAGS[one.removeprefix("not ")][one.startswith("not ")])
        else:
            return formula_words(when)
    return listed(said)


def formula_words(text: str) -> str:
    """A worked-out limit with its measures by their names: “3,00 + 0,50 × (kat adedi − 4)”."""
    said = {n: within(MEASURES[n].title) if n in MEASURES else FLAGS[n][0] if n in FLAGS else n for n in names_in(text)}
    text = re.sub(r"[a-z_]+", lambda word: said.get(word[0], word[0]), text)
    text = re.sub(r"(\d)\.(\d)", r"\1,\2", text)
    return text.replace("*", "×").replace(" - ", " − ").replace("/", "÷")


def figure_words(limit: float | str) -> str:
    """A limit alone, as a person writes it in a form: “3,5”, “3,00 + 0,50 × (kat adedi − 4)”."""
    return formula_words(limit) if isinstance(limit, str) else f"{limit:.10g}".replace(".", ",")


def limit_words(test: dict[str, Any]) -> str:
    """A test's limit: “en az 3,00 m”, “en az 3,00 + 0,50 × (kat adedi − 4) m”."""
    limit, unit = test.get("limit", 0.0), MEASURES[test["measure"]].unit
    if isinstance(limit, str):
        return f"{test['op']} {formula_words(limit)} {'' if unit == 'adet' else unit}".rstrip()
    return wanted(Test(test["measure"], test["op"], limit, test.get("high")), limit, test.get("high"))


def rule_words(raw: dict[str, Any]) -> str:
    """A rule in a sentence, without its name: “bahçe (çekme) mesafesi (yan) en az 3,00 m; yalnız kat adedi > 4”."""
    said = []
    for test in raw.get("tests", [raw]):
        said.append(f"{within(MEASURES[test['measure']].title)}{_of(raw)} {limit_words(test)}")
    words = "; ".join(said)
    if one := {"daire": "her dairede en az biri", "bina": "binada en az biri", "yarı": "her katta en az yarısı"}.get(raw.get("scope", "")):
        words += f"; {one}"
    if when := raw.get("when"):
        words += f"; yalnız {only_words(when)}"
    if doubt := raw.get("doubt"):
        words += f"; istisna: {doubt}"
    return words


def _of(raw: dict[str, Any]) -> str:
    return f" ({listed(list(raw['roles']))})" if raw.get("roles") else ""


# ---------------------------------------------------------------- the kinds of a measure
def roles_of(measure: str) -> list[str]:
    """The kinds a measure tells apart: “yan” of a garden's, a room's own."""
    m = MEASURES[measure]
    return [kind for kind, _ in ROOMS] if m.kind == "mahal" else list(m.roles)


def role(measure: str, said: str) -> list[str]:
    """The kinds a text names among the measure's own; empty for all of them. ValueError lists them when one is not."""
    known = {fold(r): r for r in roles_of(measure)}
    out: list[str] = []
    for one in re.split(r"[,;/]| ve | veya | ya da ", said):
        word = fold(one)
        if not word or word in ("hepsi", "tumu", "tum", "butun turler", "yok", "-"):
            continue
        found = known.get(word) or next((r for f, r in known.items() if word in f or f in word), None)
        if found is None:
            named = ", ".join(known.values())
            raise ValueError(f"“{one.strip()}” diye bir tür yok. " + (f"Türler: {named}." if named else "Bu ölçünün türü yoktur; boş bırakın."))
        out.append(found)
    return list(dict.fromkeys(out))


def formula(text: str) -> float | str:
    """A limit as a person writes it: a number, or a sum with the building's sizes by their names (“3,00 + 0,50 × (kat
    adedi − 4)”). ValueError says what is wrong with it."""
    for sign, own in (("×", "*"), ("÷", "/"), ("−", "-"), ("–", "-")):
        text = text.replace(sign, own)
    plain = re.sub(r"(\d),(\d)", r"\1.\2", fold(text)).replace("m²", "").strip(" .")
    plain = re.sub(r"(?<=\d)\s*(?:m2|m)\b|%\s*(?=\d)|(?<=\d)\s*%", "", plain)
    if re.fullmatch(r"\d+(?:\.\d+)?", plain):
        return float(plain)
    for name in sorted(SIZES, key=lambda n: -len(MEASURES[n].title)):
        plain = plain.replace(fold(MEASURES[name].title), name)
    how = "Bir sayı ya da hesap yazın, ör. 3,00 + 0,50 × (kat adedi − 4)."
    try:
        value = work_out(plain, dict.fromkeys(SIZES, 9.0))
    except (Unknown, Wrong, TypeError):
        raise ValueError(f"“{text}” okunamadı. {how}") from None
    if not isinstance(value, int | float) or isinstance(value, bool):
        raise ValueError(f"“{text}” okunamadı. {how}")
    return plain if names_in(plain) else float(value)
