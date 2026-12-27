"""Layer names by the digital project regulation's EK-4: what of a name is not the template's, and the name it should
have. A name whose words tell what the layer holds is renamed from them; the others are asked of the language model,
which chooses from the regulation's own codes."""

from __future__ import annotations

import json
import re
from functools import lru_cache
from importlib import resources
from typing import Any

from kentos import ext

from .project import Layer
from .vocabulary import fold, listed

#: EK-4 4.10: the longest third field.
LONGEST = 15
#: What may follow the template's fields: a hatch layer's “-T” (4.14.5), a depth 1–4 (4.14.3), and the state words
#: KentOS writes for a renovation.
_ENDS = {"T", "1", "2", "3", "4", "MEVCUT", "IPTAL", "ILAVE", "GECICI"}
_ASCII = str.maketrans("çğıöşüâîûÇĞİÖŞÜÂÎÛ", "cgiosuaiuCGIOSUAIU")
#: Endings a short word may carry and still be itself: “kapılar”, “aksı”.
_ENDINGS = ("lar", "ler", "lari", "leri", "i", "u", "si", "su")
#: Words that say nothing of what a layer holds.
_EMPTY = {"ve", "ile", "kat", "kati", "plan", "plani", "cizgi", "cizgisi", "cizgileri", "layer", "katman", "genel", "mimari", "mim", "arch", "a", "s", "m", "mm"}
#: What a thing is made of says what it is only when nothing else does: “kolon betonarme” is a column.
_MATERIALS = {"betonarme", "beton"}

#: More words for the regulation's items, and the ones it has no item for: those are its “Genel” (XXXX: what belongs to
#: the whole sheet, as texts and marks) and its “Diğer” (DIGR).
_MORE: tuple[tuple[str, str, tuple[str, ...]], ...] = (
    ("MM", "DUVA", ("wall", "walls", "bolme", "perde", "parapet")),
    ("MM", "KAPI", ("door", "doors")),
    ("MM", "PENC", ("window", "windows", "glazing")),
    ("MM", "TEFR", ("tefris", "mobilya", "furniture", "furn", "esya", "donati", "vitrifiye", "armatur", "tezgah")),
    ("MM", "AKSS", ("eksen", "grid", "axis")),
    ("MM", "KOLN", ("column", "columns")),
    ("MM", "TASI", ("kiris", "beam", "betonarme", "beton", "struktur")),
    ("MM", "MERD", ("basamak", "sahanlik", "stair", "stairs")),
    ("MM", "DOSM", ("slab", "floor")),
    ("MM", "ZMNK", ("parke", "seramik", "zemin kaplamasi")),
    ("MM", "BITK", ("agac", "peyzaj", "yesil alan", "cim")),
    ("MM", "KORK", ("kupeste", "railing")),
    ("MM", "ISLH", ("islak",)),
    ("MM", "CVRE", ("cevre duzeni", "bahce")),
    ("HR", "ADPL", ("parsel", "arsa", "ada")),
    ("HR", "KMPL", ("komsu parsel", "komsu")),
    ("HR", "CKMS", ("cekme", "yaklasma", "imar cekme")),
    ("MM", "XXXX", ("olcu", "dimension", "dim", "yazi", "text", "kot", "mahal", "kesit", "gorunus", "antet", "baslik", "tablo", "lejant", "kuzey", "sembol", "isaret", "yardimci", "pafta", "etiket", "tarama", "hatch")),
    ("MM", "DIGR", ("cikma", "balkon", "otopark", "yapi", "bina", "saft", "havuz", "siginak")),
)
#: The groups whose own word stays in the name: “KOT” is MM-XXXX-KOT, “OTOPARK” MM-DIGR-OTOPARK.
_KEEP_WORD = {"XXXX", "DIGR"}


@lru_cache(maxsize=1)
def codes() -> dict[str, Any]:
    """The regulation's tables: disciplines, items, rooms, storeys, faces, the file's name."""
    return json.loads(resources.files(__package__).joinpath("veri/ek-kodlari.json").read_text(encoding="utf-8"))


def plain(text: str) -> str:
    """As 4.11 writes a name: upper case, C G I O S U for the Turkish letters."""
    return text.translate(_ASCII).upper()


def _second(discipline: str) -> dict[str, str]:
    """The codes a discipline's second field is taken from."""
    tables = codes()
    return tables["items"].get(discipline) or tables["subdisciplines"].get(discipline) or {}


def table_of(discipline: str) -> str:
    return {"MM": "2.3", "IM": "2.4", "ST": "2.5", "MK": "2.6", "EE": "2.7", "HR": "2.8", "AL": "2.9", "PY": "2.10", "ZE": "2.11"}.get(discipline, "2.2")


def fault(name: str) -> tuple[str, bool] | None:
    """What of a layer's name is not the template's and whether that is sure; None for a name that keeps it. A code
    that stands in no table is no sure fault: 4.7 lets the author make one."""
    said = []
    wrong = [word for word, is_so in (("boşluk", " " in name), ("küçük harf", name != name.upper() and any(c.islower() for c in name)), ("Türkçe harf", name != name.translate(_ASCII))) if is_so]
    if wrong:
        said.append(f"{listed(wrong)} var (4.11)")
    fields = plain(name).replace(" ", "").split("-")
    if any(not re.fullmatch(r"[A-Z0-9]+", f) for f in fields):
        said.append("alanlar yalnız orta tireyle ayrılan harf ve rakam olmalı (4.11)")
        fields = [f for f in (re.sub(r"[^A-Z0-9]", "", f) for f in fields) if f] or [""]
    while len(fields) > 3 and fields[-1] in _ENDS:
        fields.pop()
    tables = codes()
    if fields[0] not in tables["disciplines"]:
        said.append("disiplin ve öge kodu yok (Tablo 4.1)")
        return "; ".join(said), True
    known = _second(fields[0])
    landscape = tables["templates"].get(fields[0]) == "peyzaj"
    least = 3
    if len(fields) < 2 or not (fields[1] in known or re.fullmatch(r"[A-Z]{4}", fields[1])):
        what = "alt disiplin" if fields[0] in tables["subdisciplines"] else "öge"
        said.append(f"{what} kodu yok (Tablo {table_of(fields[0])})")
    elif len(fields) < least:
        said.append("öge alanı yok (Tablo 4.3)" if landscape else "malzeme, tip ya da gösterim alanı yok (Tablo 4.1)")
    elif len(fields) > least + landscape:
        said.append("üçten çok alan var (Tablo 4.1)")
    elif landscape and not re.fullmatch(r"[A-Z]{4}", fields[2]):
        said.append(f"öge alanı “{fields[2]}” dört harf olmalı (Tablo 4.3)")
    else:
        if len(fields[-1]) > LONGEST:
            said.append(f"son alan {len(fields[-1])} karakter; en çok {LONGEST} olur (4.10)")
        if known and fields[1] not in known and not said:
            return f"{fields[1]} Tablo {table_of(fields[0])}’te yok; tabloda karşılığı bulunmayan bir ögeyse uygundur (4.7)", False
    return ("; ".join(said), True) if said else None


# ---------------------------------------------------------------- the name it should have
@lru_cache(maxsize=1)
def _phrases() -> list[tuple[str, str, str]]:
    """What a layer's words are looked up in, the longest first and a bare material last: the regulation's own names,
    then the usual ones."""
    out = [(fold(name), "MM", code) for code, name in codes()["items"]["MM"].items() if code not in _KEEP_WORD]
    out += [(fold(name), "HR", code) for code, name in codes()["items"]["HR"].items() if code not in _KEEP_WORD | {"LJNT"}]
    out += [(fold(word), discipline, code) for discipline, code, words in _MORE for word in words]
    return sorted(dict.fromkeys(out), key=lambda p: (p[0] in _MATERIALS, -len(p[0])))


def _is(word: str, part: str) -> bool:
    return word == part or len(part) >= 5 and word.startswith(part) or word in {part + end for end in _ENDINGS}


def _detail(words: list[str]) -> str:
    out = ""
    for word in words:
        if word not in _EMPTY and len(out) + len(word) <= LONGEST:
            out += word.upper()
    return out or "GENEL"


def _by_words(name: str) -> str:
    words = re.findall(r"[a-z]+|\d+", fold(name))
    for phrase, discipline, code in _phrases():
        parts = phrase.split()
        for i in range(len(words) - len(parts) + 1):
            if all(_is(w, p) for w, p in zip(words[i : i + len(parts)], parts, strict=True)):
                rest = words if code in _KEEP_WORD else words[:i] + words[i + len(parts) :]
                return f"{discipline}-{code}-{_detail(rest)}"
    return ""


#: What a drawing brought in from another file puts before its layers: “zemin$0$DUVAR”, “zemin|DUVAR”.
_BROUGHT = re.compile(r"^.*(\$\d+\$|\|)")


def better(layer: Layer) -> str:
    """The name a layer should have, from its own words; empty when they do not tell. A layer of hatches alone gets the
    hatch layer's “-T”."""
    own = _BROUGHT.sub("", layer.name)
    name = plain(own)
    name = re.sub(r"[ _]+", "-", name.strip()) if "-" not in name else re.sub(r"\s+", "", name)
    # A field left empty, and one longer than a name takes.
    name = "-".join(f if n < 2 else f[:LONGEST] for n, f in enumerate(f for f in name.split("-") if f))
    found = fault(name)
    if found is not None:
        fields = name.split("-")
        known = _second(fields[0])
        if len(fields) == 2 and fields[1] in known:
            name = f"{name}-GENEL"
        elif len(fields) >= 3 and known and fields[1] not in known and (near := _near(fields[1], known)):
            name = "-".join([fields[0], near, *fields[2:]])
        else:
            name = _by_words(own)
    if name and layer.hatches == layer.count > 0 and not name.endswith("-T"):
        name += "-T"
    return name if name and fault(name) is None else ""


def _near(code: str, known: dict[str, str]) -> str:
    """The table's code a mistyped one was meant to be: one letter apart, and of several the one whose own name the
    letters are from (DUVR: “duvar”, not “duvar kaplama”)."""
    close = [k for k in known if len(k) == len(code) and sum(a != b for a, b in zip(k, code, strict=True)) == 1]
    if len(close) > 1:
        letters = "".join(f"{re.escape(c)}.*" for c in code.lower())
        close = sorted((k for k in close if re.match(letters, fold(known[k]))), key=lambda k: len(known[k]))[:1]
    return close[0] if len(close) == 1 else ""


# ---------------------------------------------------------------- the ones asked
_SYSTEM = """Mimari CAD çizimlerinin katman adlarını yönetmeliğin kodlarına çevirirsin. Sana katman adları ve katmanda ne \
çizildiği verilir. Her katman için listedeki öge kodlarından en uygununu seç ve ardından malzemeyi, tipi ya da gösterimi \
tek sözcükle yaz (en çok 15 harf, Türkçe harfsiz, bilinmiyorsa GENEL). Yazı, ölçü, işaret ve pafta ögeleri XXXX'tir; \
listede karşılığı olmayan yapı ögeleri DIGR. Adından ve içindekilerden ne olduğu anlaşılmıyorsa öge BILINMIYOR olur; \
uydurma."""


def ask(agent: ext.Agent, layers: list[Layer], known: dict[str, str]) -> None:
    """Asks the names nothing is known of, all in one question; ``known`` keeps the answers by the name's words."""
    left = [x for x in layers if not x.better and fault(x.name) is not None]
    for layer in left:
        layer.better = known.get(fold(layer.name), "")
    left = [x for x in left if not x.better][:60]
    if not left:
        return
    table = codes()["items"]["MM"]
    by_name = {x.name: x for x in left}

    def take(satirlar: list[dict[str, str]]) -> dict[str, str]:
        out = {}
        for row in satirlar:
            layer = by_name.get(row["katman"])
            if layer is None or row["oge"] == "BILINMIYOR":
                continue
            name = f"MM-{row['oge']}-{_detail(re.findall(r'[a-z]+|[0-9]+', fold(row.get('tip') or '')))}"
            if layer.hatches == layer.count > 0:
                name += "-T"
            if fault(name) is None:
                out[layer.name] = name
        return out

    rows = ext.Field(
        "rows",
        "Her katman için bir satır",
        fields={
            "katman": ext.Field("choice", "Katmanın listede yazan adı", options=list(by_name)),
            "oge": ext.Field("choice", "Öge kodu", options=[*table, "BILINMIYOR"]),
            "tip": ext.Field("text", "Malzeme, tip ya da gösterim, tek sözcük", required=False),
        },
    )
    finish = ext.Tool("adlari_bildir", "Katmanların öge kodlarını bildirir ve işi bitirir.", take, satirlar=rows)
    task = "\n".join(
        [
            "ÖGE KODLARI:",
            ", ".join(f"{code} {name}" for code, name in table.items()),
            "",
            "KATMANLAR (adı: içindekiler):",
            *(f"- {x.name}: {contents(x)}" for x in left),
        ]
    )
    reply = agent.ask(task, system=_SYSTEM, finish=finish, max_calls=3)
    for name, value in (reply.value or {}).items():
        by_name[name].better = value
        known[fold(name)] = value


_KINDS = {"line": "çizgi", "polyline": "çoklu çizgi", "polygon": "kapalı alan", "arc": "yay", "circle": "daire", "text": "yazı", "hatch": "tarama", "insert": "blok", "dimension": "ölçü", "wall": "duvar", "opening": "kapı ya da pencere", "space": "mahal"}


def contents(layer: Layer) -> str:
    """“24 çizgi, 6 yazı”."""
    ranked = sorted(layer.kinds.items(), key=lambda k: -k[1])
    return ", ".join(f"{n} {_KINDS.get(kind, 'başka nesne')}" for kind, n in ranked[:4]) or "boş"
