"""What the panels' fields may hold: their ids, names and choices. The commands read them by these, and the panels' own
files are written from them (scripts/mevzuat/denetim_arayuzu.py)."""

from __future__ import annotations

from .rules import AT_LEAST_OP, AT_MOST_OP, BETWEEN, BROKEN, KEPT, LACKING, OUTSIDE, REVIEW
from .stages import STAGES, TOPICS, WHOLE, scope

#: The value of a choice nothing is chosen in; no word, or an agent told “yağmurlama yok” would leave it to the drawing.
NONE = "-"

#: How an audit is made, as the person chooses it.
WAYS = {
    "once-kural": "Hazır kurallar, kalanını yapay zekâ",
    "ikisi": "İkisi birden, karşılaştırarak",
    "kural": "Yalnız hazır kurallar",
}

#: What the results' list shows: a choice's name and the states it lets through.
SHOWN: dict[str, tuple[str, tuple[str, ...]]] = {
    "sorun": ("Aykırı ve incelenecek", (BROKEN, REVIEW)),
    "eksik": ("Çizimde bilgisi eksik", (LACKING,)),
    "uygun": ("Uygun", (KEPT,)),
    "belge": ("Belgesinden bakılacak", ()),
    "hepsi": ("Hepsi", (BROKEN, REVIEW, LACKING, KEPT, OUTSIDE)),
}

#: The project's facts a person may write: the field's id, the fact's name, its choices.
CHOSEN = {
    "kullanim": ("Kullanım", ("Konut", "Konut ve ticaret", "Ticaret", "Umumi bina")),
    "nizam": ("Yapı nizamı", ("Ayrık", "Bitişik", "Blok")),
    "yagmurlama": ("Yağmurlama sistemi", ("Var", "Yok")),
}
#: The ones written as a number, with their units.
TYPED = {
    "taks": ("TAKS", ""),
    "kaks": ("KAKS", ""),
    "kat_adedi": ("Kat adedi", ""),
    "yencok": ("Yençok", "m"),
    "on_bahce": ("Ön bahçe", "m"),
    "yan_bahce": ("Yan bahçe", "m"),
    "arka_bahce": ("Arka bahçe", "m"),
    "parsel_alani": ("Parsel alanı", "m²"),
}

#: The report's fields that are the project's own.
REPORT = ("proje", "yer", "parsel", "muellif", "aciklama")

#: The subjects each of these facts bears on: without it their audit has only the regulation's own limits to go by.
WANTED = {
    "kullanim": frozenset({"imar", "kat yüksekliği", "kaçış", "asansör", "otopark", "sığınak"}),
    "nizam": frozenset({"bahçe", "çıkma"}),
    "yagmurlama": frozenset({"kaçış"}),
    "taks": frozenset({"imar"}),
    "kaks": frozenset({"imar"}),
    "kat_adedi": frozenset({"imar"}),
    "yencok": frozenset({"kat yüksekliği"}),
    "on_bahce": frozenset({"bahçe"}),
    "yan_bahce": frozenset({"bahçe"}),
    "arka_bahce": frozenset({"bahçe"}),
    "parsel_alani": frozenset({"imar", "otopark"}),
}

#: How an institution's own rule limits a measure, and where it holds.
LIMITS = {AT_LEAST_OP: "En az", AT_MOST_OP: "En çok", BETWEEN: "Arasında"}
WHERE = {
    NONE: "Her projede",
    "konut": "Konutta",
    "ticaret": "Ticaret olan binada",
    "umumi": "Umumi binada",
    "asansorlu": "Asansörlü binada",
    "ayrik": "Ayrık nizamda",
    "bitisik": "Bitişik ve blok nizamda",
}


def subjects() -> list[tuple[str, str]]:
    """Everything that can be audited on its own, each stage with its subjects under it: the scope's id and its name."""
    out = [(WHOLE.id, WHOLE.title)]
    for n, stage in enumerate((s for s in STAGES if s.id != "diger"), start=1):
        out.append((stage.id, f"{n}. {stage.title}"))
        own = [t for t in TOPICS if t.stage == stage.id]
        if len(own) > 1:
            out += [(scope(f"konu:{t.id}").id, f"– {t.title}") for t in own]
    return out
