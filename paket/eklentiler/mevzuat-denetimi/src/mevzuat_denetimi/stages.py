"""The order an audit goes in: the stages a reviewer works through, zoning first, and the subjects each of them holds.
A stage or a single subject can be audited, and reported, on its own."""

from __future__ import annotations

import re
from dataclasses import dataclass

from .vocabulary import fold


@dataclass(frozen=True)
class Topic:
    """A subject: what one button of the ribbon audits, ``about`` what it looks at. ``words`` find it in a clause nobody
    has sorted yet."""

    id: str
    title: str
    stage: str
    about: str = ""
    words: tuple[str, ...] = ()


@dataclass(frozen=True)
class Stage:
    id: str
    title: str
    about: str


STAGES: tuple[Stage, ...] = (
    Stage("imar", "İmar ve yaklaşma mesafeleri", "Parselin ölçüleri, yapının parseldeki yeri, bahçe mesafeleri, TAKS, KAKS ve kat adedi"),
    Stage("kutle", "Yükseklik, çatı ve çıkmalar", "Kat ve bina yükseklikleri, çıkmalar, saçak ve mahya"),
    Stage("ortak", "Giriş, merdiven ve asansör", "Bina girişi, ortak merdiven, asansör, ışıklık ve hava bacaları"),
    Stage("daire", "Bağımsız bölümler", "Odaların ölçüleri, koridorlar, kapı ve pencereler"),
    Stage("yangin", "Yangın ve kaçış", "Kaçış merdiveni, kaçış uzaklığı, çıkışlar ve yangın bölmeleri"),
    Stage("erisim", "Erişilebilirlik", "Engellinin kullanacağı rampa, kapı, koridor, merdiven, asansör, tuvalet ve otopark yeri (Erişilebilirlik Kontrol Formu)"),
    Stage("otopark", "Otopark ve sığınak", "Otopark yerlerinin sayısı ve ölçüsü, sığınak"),
    Stage("dijital", "Dijital proje (BIM)", "Katman, blok ve dosya adları, mahal numaraları, yazı, çizgi tipi ve taramalar"),
    Stage("diger", "Öteki hükümler", "Eklenen belgelerin bir konuya girmeyen hükümleri"),
)

#: In the order they are audited and reported. The first whose word stands in a clause is its subject, so the narrower
#: ones carry the more telling words.
TOPICS: tuple[Topic, ...] = (
    Topic("bahçe", "Yaklaşma mesafeleri", "imar", "Yapının ön, yan ve arka bahçe mesafeleri", ("bahce mesafe", "cekme mesafe", "yaklasma mesafe", "yaklasma sinir", "komsu mesafe", "bina derinli")),
    Topic("imar", "TAKS, KAKS ve kat adedi", "imar", "Parselin genişliği, derinliği ve alanı; taban alanı (TAKS), inşaat alanı (KAKS, emsal) ve kat adedi, imar durumundaki değerlere göre", ("taks", "kaks", "emsal", "taban alani", "kat adedi", "insaat alani", "yapi nizam", "parsel buyuk", "parsel genis", "parsel derin", "ifraz")),
    Topic("kat yüksekliği", "Kat ve bina yükseklikleri", "kutle", "Kat yükseklikleri, katların iç yüksekliği, su basman ve bina yüksekliği", ("kat yuksekli", "bina yuksekli", "ic yuksekli", "yapi yuksekli", "su basman", "subasman", "yencok", "sacak seviye")),
    Topic("çıkma", "Çıkmalar", "kutle", "Balkonların ve kapalı çıkmaların yola, yan ve arka bahçeye taşması, zeminden yüksekliği", ("cikma", "balkon", "teras")),
    Topic("çatı", "Çatı ve saçak", "kutle", "Mahya yüksekliği, çatı eğimi ve saçak genişliği", ("cati", "sacak", "mahya", "parapet")),
    Topic("kaçış", "Yangın merdiveni ve kaçış yolu", "yangin", "Kaçış merdivenlerinin sayısı, genişliği ve basamakları, kaçış uzaklıkları, çıkışlar ve yangın güvenlik holü", ("kacis", "yangin merdiven", "acil cikis", "yangin guvenlik hol", "cikis kapi")),
    Topic("yangın", "Yangın bölmeleri", "yangin", "Yangın duvarları, kapıları ve bölmeleriyle ilgili hükümler; çoğuna belgesinden bakılır", ("yangin", "itfaiye", "duman", "yagmurlama")),
    Topic("erişilebilirlik", "Engelli erişimi ve rampalar", "erisim", "Bina girişine engelli erişimi, giriş rampası, engelli tuvaleti, tekerlekli sandalyenin geçeceği yollar", ("engelli", "erisilebilir", "tekerlekli")),
    Topic("sığınak", "Sığınak", "otopark", "Sığınak gerekip gerekmediği, alanı, iç yüksekliği, tuvaleti ve çıkışları", ("siginak",)),
    Topic("otopark", "Otopark", "otopark", "Gereken otopark yeri sayısı, yerlerin ölçüleri, önlerindeki yol, rampa ve engelli yerleri", ("otopark", "park yeri", "garaj")),
    Topic("giriş", "Bina girişi", "ortak", "Bina giriş koridorunun genişliği", ("bina giris", "giris holu", "giris koridor", "rampa", "ruzgarlik")),
    Topic("merdiven", "Merdivenler", "ortak", "Ortak ve konut içi merdivenlerin kol genişliği, sahanlıkları ve basamakları", ("merdiven", "sahanlik", "basamak", "korkuluk", "kupeste")),
    Topic("asansör", "Asansör", "ortak", "Asansör zorunluluğu ve sayısı, kabin ölçüleri, sedye asansörü", ("asansor",)),
    Topic("ışıklık", "Işıklık ve hava bacası", "ortak", "Işıklık ve hava bacası ölçüleri, odaların, banyo ve tuvaletin penceresi", ("isiklik", "aydinlik", "hava baca", "bacalari", "havalandirma")),
    Topic("mahal", "Mahal ölçüleri", "daire", "Oda, mutfak, banyo ve tuvaletin en küçük alanı ve dar kenarı, hol ve koridorun genişliği", ("piyes", "yatak odasi", "oturma odasi", "mutfak", "banyo", "tuvalet", "hol ve koridor", "mahal alan", "net alan", "daire")),
    Topic("kapı", "Kapı ve pencereler", "daire", "Bina giriş, bağımsız bölüm, mahal ve balkon kapılarının genişliği", ("kapi", "pencere")),
    Topic("katman", "Katman ve blok adları", "dijital", "Katman ve blok adlarının Dijital Proje Yönetmeliği EK-4 düzenine uygunluğu", ("katman", "blok ad", "layer")),
    Topic("pafta", "Mahal numarası, yazı ve çizgi tipleri", "dijital", "Mahal numaraları ve adları, ölçü yazısı, taramalar, kesit ve aks çizgileri (Dijital Proje Yönetmeliği)", ("tarama", "mahal numara", "mahal ism", "yazi tip", "cizgi tip")),
    Topic("dosya", "Dosya adı ve düzeni", "dijital", "Dosya adının düzeni ve dosyadaki çizimler (Dijital Proje Yönetmeliği EK-2)", ("dosya ad", "dosya isim", "dijital dosya", "pafta", "antet")),
    Topic("diğer", "Öteki hükümler", "diger"),
)

_TOPIC = {t.id: t for t in TOPICS}
_ORDER = {t.id: n for n, t in enumerate(sorted(TOPICS, key=lambda t: [s.id for s in STAGES].index(t.stage)))}


@dataclass(frozen=True)
class Scope:
    """What one audit covers: every stage, one stage, or one subject."""

    id: str
    title: str
    topics: frozenset[str]


WHOLE = Scope("tam", "Tam denetim", frozenset(_TOPIC))


def scope(id: str) -> Scope:
    """“tam”, a stage by its id, or a subject by its id."""
    if id == WHOLE.id:
        return WHOLE
    stage = next((s for s in STAGES if s.id == id), None)
    if stage:
        # A stage may be named as one of its subjects (“imar”, “otopark”); its buttons say “konu:imar” for the subject.
        return Scope(stage.id, stage.title, frozenset(t.id for t in TOPICS if t.stage == stage.id))
    topic = _TOPIC[id.removeprefix("konu:")]
    return Scope(f"konu:{topic.id}", topic.title, frozenset({topic.id}))


def scopes() -> list[Scope]:
    """Everything that can be audited on its own, the wider first."""
    singles = [scope(f"konu:{t.id}") for t in sorted(TOPICS, key=lambda t: _ORDER[t.id]) if t.id != "diğer"]
    return [WHOLE, *(scope(s.id) for s in STAGES if s.id != "diger"), *singles]


def topic(id: str) -> Topic:
    return _TOPIC.get(id, _TOPIC["diğer"])


def stage_of(topic_id: str) -> Stage:
    return next(s for s in STAGES if s.id == topic(topic_id).stage)


def order(topic_id: str) -> int:
    """Where a subject stands in the audit."""
    return _ORDER.get(topic_id, len(_ORDER))


#: What a sentence that binds says; a definition or a formality has none of them.
_BINDS = re.compile(
    r"en az|en cok|en fazla|asgari|azami|zorunlu|mecburi|sarttir|gerekir|gereklidir|olamaz|yapilamaz|edilemez|verilemez|acilamaz"
    r"|asamaz|gecemez|bulunur|birakilir|yapilir|olmalidir|uygulanir|duzenlenir|yasaktir|\d\s*(?:m\b|m2|m²|cm|metre|kat\b|%)"
)

#: What any sentence that asks for something may end with: what is done, is not done, has to be or is going to be.
_ASKS = re.compile(
    r"\b\w+(?:il|ul|in|un|an|en)(?:ir|ur)\b|\b\w+(?:maz|mez)(?:lar|ler)?\b|\b\w+(?:malidir|melidir|acaktir|ecektir|acak|ecek|lidir|ludur)\b|\besastir\b|\buyulur\b"
)


def subject(title: str, text: str) -> str:
    """The subject of a clause nobody has sorted, by its words: its article's name first, then its text."""
    for said in (fold(title), fold(text)):
        found = [(said.find(word), n, t.id) for n, t in enumerate(TOPICS) for word in t.words if word in said]
        if found:
            # In a title the narrower subject; in a text the one it speaks of first.
            return min(found, key=lambda f: (f[1], f[0]) if said == fold(title) else (f[0], f[1]))[2]
    return "diğer"


def binds(text: str) -> bool:
    """Whether a clause asks for something at all."""
    return bool(_BINDS.search(fold(text)))


def asks(text: str) -> bool:
    """Whether a clause of a person's own document may ask for something. Wider than :func:`binds`, which chooses among
    a regulation's hundreds: a plan note has few, and one left out would go unseen."""
    return binds(text) or bool(_ASKS.search(fold(text)))
