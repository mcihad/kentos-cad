"""The words of Turkish architectural drawings: what a layer holds, what a room is, what a sheet's title names. A name
no list knows stays as it is written; nothing is guessed from it."""

from __future__ import annotations

import re

_FOLD = str.maketrans("çğıöşüâîûÇĞİIÖŞÜÂÎÛ", "cgiosuaiucgiiosuaiu")


def fold(text: str) -> str:
    """Lower case without the Turkish marks, one blank between the words: what names are compared by."""
    return " ".join(text.translate(_FOLD).lower().split())


def lower(text: str) -> str:
    """Lower case by Turkish: “DİKDÖRTGEN IŞIKLIK” → “dikdörtgen ışıklık”."""
    return text.replace("I", "ı").replace("İ", "i").lower()


def sentence(text: str) -> str:
    """Lower case with a capital first letter, by Turkish: “ZEMİN KAT” → “Zemin kat”; a section's letters stay as they
    are: “A-A KESİTİ” → “A-A kesiti”."""
    words = [w if re.fullmatch(r"\w(-\w)+", w) else lower(w) for w in text.split()]
    return opening(" ".join(words))


def within(text: str) -> str:
    """A name as it stands inside a sentence: “Işıklık alanı” → “ışıklık alanı”, “TAKS” as it is."""
    if len(text) < 2 or not text[1].islower():
        return text
    return {"I": "ı", "İ": "i"}.get(text[0], text[0].lower()) + text[1:]


def opening(text: str) -> str:
    """The same words at a sentence's head: “içinden geçilen” → “İçinden geçilen”, “ışıklık” → “Işıklık”."""
    return {"ı": "I", "i": "İ"}.get(text[:1], text[:1].upper()) + text[1:]


def listed(words: list[str]) -> str:
    """“a, b ve c”."""
    return " ve ".join(p for p in (", ".join(words[:-1]), words[-1]) if p) if words else ""


def shortened(text: str, most: int) -> str:
    """The text on one line, cut after a whole word where it is longer than ``most``."""
    flat = " ".join(text.split())
    return flat if len(flat) <= most else flat[:most].rsplit(" ", 1)[0] + " …"


#: The numbers a clause writes in words, by Turkish: without its marks “ön” would be ten.
NUMBER_WORDS = {w: n for n, w in enumerate(("sıfır", "bir", "iki", "üç", "dört", "beş", "altı", "yedi", "sekiz", "dokuz", "on"))} | {"yirmi": 20, "otuz": 30}
#: The ones that are a word of their own as well: “bir kapı”, “zemin altı”.
NUMBERS_TOO = frozenset({"bir", "iki", "altı", "on"})


# ---------------------------------------------------------------- layers
LAYERS: tuple[tuple[str, tuple[str, ...]], ...] = (
    ("table", ("tablo", "cetvel", "antet")),
    ("parking", ("otopark", "park yeri", "arac")),
    ("parcel", ("parsel", "arsa", "mulkiyet", "ada sinir")),
    ("road", ("yol", "kaldirim", "tretuvar", "bordur", "cadde", "sokak", "refuj")),
    ("level", ("kot", "nivo", "seviye")),
    ("section", ("kesit",)),
    ("projection", ("cikma", "balkon", "sacak")),
    ("stair", ("merdiven", "basamak")),
    ("building", ("yapi", "bina", "taban", "oturum")),
)


def layer_role(name: str) -> str:
    """What a layer holds by its name; empty when its name says nothing."""
    plain = fold(name).replace("_", " ").replace("-", " ")
    for role, words in LAYERS:
        if any(word in plain for word in words):
            return role
    return ""


# ---------------------------------------------------------------- rooms
#: A room's kind and the words that name it, the more telling first.
ROOMS: tuple[tuple[str, tuple[str, ...]], ...] = (
    ("asansör", ("asansor",)),
    ("rampa", ("rampa",)),
    ("merdiven", ("merdiven",)),
    ("ışıklık", ("isiklik", "aydinlik")),
    ("hava bacası", ("hava baca", "saft", "havalandirma baca", "tesisat baca")),
    ("bina girişi", ("bina giris", "apartman giris", "ana giris", "giris holu", "giris koridoru", "ruzgarlik")),
    ("yangın güvenlik holü", ("guvenlik hol", "yangin hol", "ygh")),
    ("kat holü", ("kat holu", "kat koridoru", "ortak hol", "ortak koridor", "sahanlik")),
    ("sığınak", ("siginak",)),
    ("banyo", ("banyo", "dus", "yikanma")),
    ("tuvalet", ("wc", "tuvalet", "lavabo")),
    ("bekçi odası", ("bekci", "guvenlik")),
    ("yatak odası", ("yatak", "ebeveyn", "cocuk od", "genc od", "misafir od", "bebek od")),
    ("oturma odası", ("salon", "oturma", "yasam")),
    ("mutfak", ("mutfak", "yemek pisirme")),
    ("balkon", ("balkon", "teras", "veranda", "loca")),
    ("pasaj", ("pasaj",)),
    ("hol", ("hol", "koridor", "antre", "gecis")),
    ("kiler", ("kiler",)),
    ("depo", ("depo", "sandik", "komurluk", "ardiye")),
    ("dükkân", ("dukkan", "magaza", "isyeri", "is yeri", "ticari", "ofis", "buro", "market", "supermarket", "lokanta", "restoran", "kafe", "cafe", "kahvehane", "pastane", "banka", "eczane", "kuafor")),
    ("otopark", ("otopark", "garaj")),
    ("teknik hacim", ("kazan", "tesisat", "enerji odasi", "elektrik odasi", "su deposu", "hidrofor")),
    ("ortak alan", ("ortak alan", "bisiklet", "cop oda", "toplanti", "cok amacli")),
    ("oda", ("oda", "calisma", "giyinme", "camasir", "yemek")),
    ("giriş", ("giris",)),
)

#: The kinds that belong to the whole building, not to a flat.
COMMON = {"asansör", "merdiven", "ışıklık", "hava bacası", "bina girişi", "yangın güvenlik holü", "kat holü", "sığınak", "teknik hacim", "ortak alan", "bekçi odası", "pasaj"}

#: What stands apart from the flats and the shops it opens to, though a house may have one of its own.
APART = COMMON | {"otopark", "rampa"}

_WORD = re.compile(r"[a-z]{2,}")


def room_kind(name: str) -> str:
    """A room's kind by its name; empty when no list knows it."""
    plain = fold(name)
    for kind, words in ROOMS:
        for word in words:
            at = plain.find(word)
            # A word starts where a word starts: “hol” is not in “alkol”.
            if at >= 0 and (at == 0 or not plain[at - 1].isalpha()):
                return _of_shelter(plain) if kind == "sığınak" else kind
    return ""


def _of_shelter(plain: str) -> str:
    """The shelter's own room, or what serves it: “SIĞINAK GİRİŞİ” and “SIĞINAK WC” are none of its area."""
    other = room_kind(re.sub(r"\bsiginak\w*", " ", plain))
    return "kat holü" if other in ("giriş", "hol", "bina girişi") else other or "sığınak"


def is_name(text: str) -> bool:
    return bool(_WORD.search(fold(text)))


AREA = re.compile(r"(\d+(?:[.,]\d+)?)\s*m\s*(?:²|2|\^2)", re.IGNORECASE)
UNIT = re.compile(r"\b(?:da[iı]re|ba[gğ][iı]ms[iı]z b[oö]l[uü]m|b\.?\s?b\.?)\s*(?:no)?\s*[:.]?\s*(\d[\d\s,.–-]*)", re.IGNORECASE)


def number(text: str) -> float | None:
    """The first number of a text, with a point or a comma."""
    found = re.search(r"[+-]?\d+(?:[.,]\d+)?", text.replace("±", ""))
    return float(found.group().replace(",", ".")) if found else None


_PERCENT = re.compile(r"(?:%|\byuzde)\s*(\d+(?:[.,]\d+)?)|(\d+(?:[.,]\d+)?)\s*%")


def percent(text: str) -> float | None:
    """The percentage a text writes: “ÇATI EĞİMİ %45”, “% 33,3 EĞİM”, “8%”."""
    found = _PERCENT.search(fold(text))
    return float((found[1] or found[2]).replace(",", ".")) if found else None


# ---------------------------------------------------------------- the sheets' titles
SITE, FLOOR, SECTION, FACADE, ROOF, TABLE, OTHER = "vaziyet", "kat", "kesit", "görünüş", "çatı", "tablo", "diğer"

_TITLES: tuple[tuple[str, re.Pattern[str]], ...] = (
    (SITE, re.compile(r"\bvaziyet( plani)?\b|\byerlesim plani\b")),
    (ROOF, re.compile(r"\bcati( kati)? plani\b")),
    (FLOOR, re.compile(r"\bkat(i|lar|lari)?( mimari)? plani\b|\bplan \+?\d")),
    (SECTION, re.compile(r"\bkesit(i)?\b")),
    (FACADE, re.compile(r"\b(gorunus(u)?|cephe(si)?)\b")),
)


def title_kind(text: str) -> str:
    """What a sheet's title names; empty for a text that is no title."""
    plain = fold(text)
    if len(plain) > 60:
        return ""
    for kind, pattern in _TITLES:
        if pattern.search(plain):
            return kind
    return ""


_COUNTED = {"birinci": "1.", "ikinci": "2.", "ucuncu": "3.", "dorduncu": "4.", "besinci": "5.", "altinci": "6.", "yedinci": "7.", "sekizinci": "8.", "dokuzuncu": "9.", "onuncu": "10."}


def _numbered(plain: str) -> str:
    """“birinci kat” as “1. kat”."""
    return re.sub(rf"\b({'|'.join(_COUNTED)})\b", lambda m: _COUNTED[m[1]], plain)


def storeys_of(title: str) -> list[str]:
    """The storeys a floor plan's title names: “1. 2. 3. NORMAL KAT PLANI” names three."""
    plain = _numbered(fold(title))
    if "bodrum" in plain:
        numbers = re.findall(r"\d+", plain)
        return [f"{n}. bodrum kat" for n in numbers] or ["Bodrum kat"]
    if "zemin" in plain:
        return ["Zemin kat"]
    if "asma" in plain:
        return ["Asma kat"]
    span = re.search(r"(\d+)\s*[.]?\s*[-–]\s*(\d+)", plain)
    if span and int(span[1]) < int(span[2]) <= int(span[1]) + 60:
        return [f"{n}. kat" for n in range(int(span[1]), int(span[2]) + 1)]
    numbers = [n for n in re.findall(r"\d+", plain) if int(n) < 100]
    if numbers:
        return [f"{n}. kat" for n in numbers]
    return ["Normal kat"] if "normal" in plain else [sentence(title)]


def storey_key(name: str) -> str:
    """A storey's name as it is matched between the plans and the section."""
    plain = _numbered(fold(name))
    if "bodrum" in plain:
        n = re.search(r"\d+", plain)
        return f"b{n.group() if n else 1}"
    if "zemin" in plain:
        return "z"
    if "asma" in plain:
        return "a"
    n = re.search(r"\d+", plain)
    return n.group() if n else plain
