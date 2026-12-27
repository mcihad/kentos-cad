"""One clause asked of the office's language model. The model reads the clause and says what it limits; the tools
measure and compare; what the model concludes is held against what the tools found before it counts."""

from __future__ import annotations

import re
from collections import defaultdict
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any

from kentos import ext

from .documents import Clause, Document
from .expression import Unknown, Wrong, names_in, work_out
from .limits import limits_in, same
from .project import MEASURES, Item, Project
from .rules import (
    AT_LEAST_OP,
    AT_MOST_OP,
    BROKEN,
    KEPT,
    LACKING,
    OUTSIDE,
    PRESENT,
    REVIEW,
    Condition,
    Outcome,
    Test,
    check,
    matches,
    metres,
    names_of,
    wanted,
)
from .vocabulary import fold, number, opening, within

SYSTEM = """Sen Türkiye'de ruhsat projelerini inceleyen bir mimari proje denetçisisin. Sana tek bir mevzuat hükmü ve \
projenin çizimden ölçülmüş değerleri verilir. İşin, hükmün bu projede sağlanıp sağlanmadığını bulmaktır.

ADIMLAR
1. Hükmü oku: hangi ölçüyü, hangi yönde (en az, en çok) ya da yalnız bulunmasını mı istiyor? Sınırı kaç?
2. Hükmün koşulu bu projede yoksa (başka bir yapı türü, daha çok kat) sonuç kapsam_disi olur; karşılaştırma yapma.
3. Projeye uyan bütün sınırları tek bir karsilastir çağrısında ver. Karşılaştırmayı araç yapar; sen hesap yapma.
4. Aracın sonucuna göre hemen sonuc_bildir'i çağır.
Ölçülen değerler soruda yazılıdır; çoğu hüküm iki araç çağrısıyla biter.

KURALLAR
- sinir yalnız hükümde yazan sayıdır. Hüküm hesap istiyorsa sonucu sinir'e, işlemi hesap'a yaz.
- İmar durumunda aynı ölçü için yazan değer hükmün sayısının yerine geçer; o zaman sinir'e onu yaz.
- Hüküm yapı türüne ya da kat sayısına göre başka başka sınır yazıyorsa yalnız bu projeye uyanı kullan.
- "Her konutta bulunur", "en az bir oda" gibi hükümlerde kapsam dairede_en_az_biri olur; öbürlerinde hepsi.
- Hükmün istediği ölçü listede yoksa sonuç bilgi_eksik olur; neyin eksik olduğunu yaz. Değer uydurma.
- alinti, hükümden kelimesi kelimesine kısa bir parçadır.
- gerekce ve oneri mimarın anlayacağı bir iki kısa Türkçe cümledir."""

_OPS = {"en_az": AT_LEAST_OP, "en_cok": AT_MOST_OP, "var": PRESENT}
_SCOPES = {"hepsi": "her", "dairede_en_az_biri": "daire"}
_RESULTS = {"uygun": KEPT, "aykiri": BROKEN, "bilgi_eksik": LACKING, "kapsam_disi": OUTSIDE}


def _meaning(**words: str) -> dict[str, str]:
    """The other words a model writes for an option, separated by commas, by the word."""
    return {word.strip(): option for option, listed in words.items() for word in listed.split(",")}


_SAID_OPS = _meaning(
    en_az="en azından, asgari, minimum, min, az olamaz, küçük olamaz, ≥, >=, >",
    en_cok="en fazla, azami, maksimum, maks, max, fazla olamaz, geçemez, aşamaz, ≤, <=, <",
    var="mevcut, bulunur, bulunmalı, olmalı, zorunlu",
)
_SAID_SCOPES = _meaning(
    hepsi="tümü, tüm, her biri, hepsinde, bütün, her",
    dairede_en_az_biri="daire, dairede bir, her dairede, her dairede bir, en az biri, her konutta, dairede",
)
_SAID_RESULTS = _meaning(
    uygun="sağlanıyor, uyuyor, uygundur, olumlu",
    aykiri="uygun değil, uygun değildir, sağlanmıyor, uymuyor, olumsuz, ihlal",
    bilgi_eksik="eksik, yetersiz bilgi, belirsiz, ölçülemiyor, veri yok",
    kapsam_disi="uygulanmaz, uygulanmıyor, geçerli değil, ilgisiz, muaf",
)


@dataclass
class Verdict:
    """What a clause came to."""

    document: Document
    clause: Clause
    state: str
    outcomes: list[Outcome] = field(default_factory=list)
    conditions: list[Condition] = field(default_factory=list)
    reason: str = ""
    #: The clause's own words the judgement rests on.
    quotes: list[str] = field(default_factory=list)
    advice: str = ""
    lacking: str = ""
    #: Who judged: “kural” (a ready check), “model”, “öğrenilen” (a check learnt and approved).
    by: str = "kural"
    #: Whether the ready check and the model came to the same; None when only one of them judged.
    agree: bool | None = None
    note: str = ""
    #: A limit was worked out in numbers from this project's own sizes: the reading is no other project's.
    exact: bool = False
    calls: int = 0
    tokens: tuple[int, int, int] = (0, 0, 0)
    trail: list[str] = field(default_factory=list)
    #: The columns its places are told in, where they are no measures.
    heads: tuple[str, ...] = ()
    widths: tuple[float, ...] = ()


class Desk:
    """The tools of one clause's conversation, and what they found so far."""

    def __init__(self, project: Project, document: Document, clause: Clause) -> None:
        self.project, self.document, self.clause = project, document, clause
        self.limits = limits_in(clause.plain)
        self.names = names_of(project)
        self.outcomes: list[Outcome] = []
        self.conditions: list[Condition] = []
        self.used: list[tuple[float, str]] = []
        self.exact = False
        self.looked = False
        known = document.checks.get(clause.id, {}).get("measures") or []
        self.measures = [n for n in known if project.having(n)] or [m.name for m in project.measures()]
        self.lacking = [MEASURES[n].title for n in known if n in MEASURES and not project.having(n)]

    # -------------------------------------------------------------- the question
    def task(self) -> str:
        c, d = self.clause, self.document
        lines = [
            f"BELGE: {d.name}" + (f" ({d.short})" if d.short else ""),
            f"HÜKÜM: {c.ref}" + (f", {c.title}" if c.title else ""),
            "METİN:",
            c.plain,
            "",
            f"PROJE: {describe(self.project)}",
            "",
            "ÇİZİMDEN ÖLÇÜLENLER (araçlara bu adlarla ver):",
            *(f"- {self._measure_line(n)}" for n in self.measures),
        ]
        if self.lacking:
            lines.append(f"Çizimde ölçülemeyenler: {', '.join(self.lacking)}.")
        lines += ["", "Bu hüküm bu projede sağlanıyor mu?"]
        return "\n".join(lines)

    def _measure_line(self, name: str) -> str:
        """A measure with what the drawing has of it, by kind: most clauses are judged from this alone."""
        m = MEASURES[name]
        kinds: dict[str, list[float]] = defaultdict(list)
        for i in self.project.having(name):
            kinds[f"{i.role} {i.side}".strip()].append(i.values[name].amount)
        head = f"{name}: {m.about.split('; tür:')[0]}"
        told = []
        for role, values in kinds.items():
            span = metres(min(values), m.unit)
            if max(values) > min(values):
                span += f" – {metres(max(values), m.unit)}"
            count = f" ({len(values)} tane)" if len(values) > 1 else ""
            told.append(f'{role}: {span}{count}' if role else f"{span}{count}")
        return f"{head}: {told[0]}" if len(told) == 1 and "" in kinds else f"{head}; tur | değer:" + "".join(f"\n    {t}" for t in told)

    # -------------------------------------------------------------- the tools
    def tools(self) -> tuple[list[ext.Tool], ext.Tool]:
        choice = ext.Field("choice", "Ölçünün adı", options=self.measures)
        rows = ext.Field(
            "rows",
            "Hükmün bu projeye uyan her sınırı için bir satır",
            fields={
                "olcum": choice,
                "tur": ext.Field("text", "Yalnız bir tür için: listedeki tur adlarından biri", required=False),
                "kosul": ext.Field("choice", "Hüküm en az mı, en çok mu diyor; sayı vermeden yalnız bulunmasını istiyorsa var", options=list(_OPS), also=_SAID_OPS),
                "sinir": ext.Field("number", "Hükümde yazan sınır, ölçünün biriminde (var için yazılmaz)", required=False),
                "kapsam": ext.Field("choice", "Ölçülenlerin hepsi mi, her dairede en az biri mi sağlamalı", required=False, options=list(_SCOPES), also=_SAID_SCOPES),
                "neden": ext.Field("text", "Bu sınır bu projeye neden uyuyor, birkaç sözcük"),
                "hesap": ext.Field("text", "sinir hükümden hesaplandıysa işlemi, ör. 3.00 + 0.50 * 2", required=False),
            },
        )
        look = ext.Tool("olc", "Bir ölçünün değerlerini yer yer, tek tek verir. Yalnız sorudaki özet yetmezse kullan.", self._list, olcum=choice, tur=ext.Field("text", "Yalnız bir tür", required=False))
        compare = ext.Tool("karsilastir", "Hükmün sınırlarını çizimden ölçülen değerlerle karşılaştırır; uyanları sayar, aykırı olanları adıyla verir.", self._compare, kosullar=rows)
        search = ext.Tool("yazi_ara", "Çizimdeki yazılarda bir sözü arar (ör. rampa, sığınak, yangın merdiveni).", self._search, aranan=ext.Field("text", "Aranan söz"))
        finish = ext.Tool(
            "sonuc_bildir",
            "Hükmün sonucunu bildirir ve işi bitirir.",
            self._finish,
            sonuc=ext.Field("choice", "Karar", options=list(_RESULTS), also=_SAID_RESULTS),
            gerekce=ext.Field("text", "Kararın nedeni, bir iki cümle"),
            alinti=ext.Field("text", "Hükümden kelimesi kelimesine kısa parça"),
            oneri=ext.Field("text", "Aykırıysa mimar ne yapmalı, bir cümle", required=False),
            istisna=ext.Field("text", "Aykırı görünen ölçü hükmün bir istisnasına giriyorsa o istisna", required=False),
            eksik=ext.Field("text", "Bilgi eksikse çizimde neyin gösterilmesi gerektiği", required=False),
        )
        return [compare, look, search], finish

    def _role(self, measure: str, said: str | None) -> list[str]:
        if not said:
            return []
        roles = sorted({r for i in self.project.having(measure) for r in (i.role, i.side, f"{i.role} {i.side}".strip()) if r})
        plain = {fold(r): r for r in roles}
        out = []
        for part in re.split(r"[,;/]| ve | veya ", said):
            word = fold(part)
            if not word or word in ("hepsi", "tumu", "tum"):
                continue
            found = plain.get(word) or next((r for f, r in plain.items() if word in f or f in word), None)
            if found is None:
                raise ext.TryAgain(f"{measure} için “{part.strip()}” diye bir tür yok. Türler: {', '.join(roles)}. Türü yazmazsan hepsi alınır.")
            out.append(found)
        return out

    def _list(self, olcum: str, tur: str | None = None) -> dict[str, Any]:
        self.looked = True
        roles = self._role(olcum, tur)
        items = [i for i in self.project.having(olcum) if matches(i, roles)]
        return {"olcum": olcum, "degerler": _grouped(items, olcum)}

    def _search(self, aranan: str) -> dict[str, Any]:
        self.looked = True
        word = fold(aranan)
        found = [(t, self.project.parts[n].title or self.project.parts[n].kind) for t, _, n in self.project.texts if word in fold(t)]
        return {"aranan": aranan, "bulunan": [f"{t} ({where})" for t, where in found[:20]] or "çizimde böyle bir yazı yok"}

    def _compare(self, kosullar: list[dict[str, Any]]) -> dict[str, Any]:
        if not kosullar:
            raise ext.TryAgain("kosullar boş: her sınır için bir satır ver.")
        self.looked = True
        made: dict[tuple[str, tuple[str, ...]], Condition] = {}
        # One wrong row does not cost the right ones: they are compared, and it alone is asked again.
        wrong = []
        for i, row in enumerate(kosullar):
            try:
                self._take(i, row, made)
            except ext.TryAgain as refused:
                wrong.append(str(refused))
        if not made:
            raise ext.TryAgain(" ".join(wrong))
        answers = []
        for condition in made.values():
            if any(condition.raw() == c.raw() for c in self.conditions):
                continue
            outcomes = check(self.project, condition)
            self.conditions.append(condition)
            self.outcomes += outcomes
            answers.append(_told(condition, outcomes))
        out: dict[str, Any] = {"sonuclar": answers or "bu karşılaştırmalar yapılmıştı; sonuçları aynı"}
        left = [x.words for x in self.limits if x.op and x.unit in ("m", "m²", "cm") and not any(same(x, v, u) for v, u in self.used)]
        if left:
            out["hukumdeki_oteki_sinirlar"] = left[:6]
            out["not"] = "Ötekilerden bu projeye uyan varsa onları da karşılaştır, yoksa sonuc_bildir'i çağır."
        if wrong:
            out["alinmayan_satirlar"] = wrong
            out["not"] = "Alınmayan satır bu projeye uyuyorsa yalnız onu düzeltip yeniden ver; uymuyorsa verme, sonuc_bildir'i çağır."
        return out

    def _take(self, i: int, row: dict[str, Any], made: dict[tuple[str, tuple[str, ...]], Condition]) -> None:
        """A row as a condition among the ones ``made``; :class:`ext.TryAgain` says what is wrong with it."""
        measure = MEASURES[row["olcum"]]
        op = _OPS[row["kosul"]]
        limit = 0.0 if op == PRESENT else self._limit(i, row, measure.unit)
        roles = self._role(measure.name, row.get("tur"))
        scope = _SCOPES[row.get("kapsam") or "hepsi"]
        if measure.kind != "mahal":
            scope = "her"
        key = (scope, tuple(roles)) if scope == "daire" else (f"her{i}", tuple(roles))
        title = f"{opening(', '.join(roles))}: {within(measure.title)}" if roles else measure.title
        if key in made:
            made[key].tests.append(Test(measure.name, op, limit))
        else:
            made[key] = Condition(title, [Test(measure.name, op, limit)], roles, scope)

    def _limit(self, i: int, row: dict[str, Any], unit: str) -> float | str:
        """The limit as the clause writes it, or as the model worked it out from the clause's numbers."""
        value, work = row.get("sinir"), row.get("hesap")
        if value is None:
            raise ext.TryAgain(f"kosullar[{i}].sinir eksik: hükümde yazan sayıyı ver. {self._numbers()}")
        if any(number(v) == value for v in self.project.facts.values()):
            self.used.append((value, unit))
            return value
        found = next((x for x in self.limits if same(x, value, unit)), None)
        if found is None and work and names_in(work) | set(re.findall(r"\d", work)):
            try:
                worked = work_out(work, self.names)
            except Unknown as unknown:
                raise ext.TryAgain(f"kosullar[{i}].hesap: “{unknown}” diye bir değer yok. Sayılarla yaz, ör. 3.00 + 0.50 * 2.") from None
            except Wrong:
                raise ext.TryAgain(f"kosullar[{i}].hesap okunamadı: yalnız sayılar ve + - * / ( ) kullan, ör. 3.00 + 0.50 * 2.") from None
            numbers = [float(n) for n in re.findall(r"\d+(?:\.\d+)?", work)]
            if not any(same(x, n, unit) for x in self.limits for n in numbers):
                raise ext.TryAgain(f"kosullar[{i}].hesap hükümdeki bir sayıdan başlamalı. {self._numbers()}")
            if abs(float(worked) - value) > 0.005:
                raise ext.TryAgain(f"kosullar[{i}]: “{work}” işlemi {float(worked):g} eder, sinir'e {value:g} yazdın. Doğrusunu ver.")
            self.used.append((value, unit))
            if names_in(work):
                return work
            self.exact = True
            return float(worked)
        if found is None:
            raise ext.TryAgain(f"kosullar[{i}].sinir: {value:g} bu hükümde yazmıyor. {self._numbers()} Hüküm sayı vermeden bulunmasını istiyorsa kosul var olur.")
        op = _OPS[row["kosul"]]
        # The same number may stand in the clause twice, bound both ways.
        if found.op and all(x.op == found.op for x in self.limits if same(x, value, unit)) and found.op != op:
            right = "en_az" if found.op == AT_LEAST_OP else "en_cok"
            raise ext.TryAgain(f"kosullar[{i}].kosul yanlış yönde: hükümde “{found.words}” yazıyor; bu sınır {right}.")
        self.used.append((value, unit))
        return value

    def _numbers(self) -> str:
        told = [f"{x.value:g} {x.unit}".strip() + (f" ({x.op})" if x.op else "") for x in self.limits]
        return f"Hükümdeki sayılar: {', '.join(told[:16])}." if told else "Bu hükümde sayı yazmıyor; ölçüyle denetlenemiyorsa bilgi_eksik ya da kapsam_disi bildir."

    # ---------------------------------------------------------------- the end
    def _finish(self, sonuc: str, gerekce: str, alinti: str, oneri: str = "", istisna: str = "", eksik: str = "") -> Verdict:
        state = _RESULTS[sonuc]
        quote = self._quote(alinti)
        broken = [o for o in self.outcomes if o.state == BROKEN]
        doubt = [o for o in self.outcomes if o.state == REVIEW]
        judged = [o for o in self.outcomes if o.state in (KEPT, BROKEN, REVIEW)]
        note = ""
        if state == KEPT:
            if not judged:
                raise ext.TryAgain("Karşılaştırma yapmadan uygun denemez: önce karsilastir'i çağır. Ölçülebilecek bir şey yoksa bilgi_eksik ya da kapsam_disi bildir.")
            if broken and not istisna:
                raise ext.TryAgain(f"karsilastir {len(broken)} aykırı ölçü buldu ({_short(broken)}). Sonuç aykiri olmalı; hükmün bir istisnasına giriyorsa istisna alanına yaz.")
            if broken:
                state, note = REVIEW, f"Dil modeli bir istisna gösterdi: {istisna}"
            elif doubt:
                state = REVIEW
        elif state == BROKEN and not broken:
            if doubt:
                state = REVIEW
            else:
                raise ext.TryAgain("Aykırı demek için aykırı bir ölçü göster: sınırı karsilastir'e ver. Karşılaştırmalar uyuyorsa sonuç uygun olmalı.")
        elif state in (LACKING, OUTSIDE):
            if broken:
                raise ext.TryAgain(f"karsilastir aykırı ölçü buldu ({_short(broken)}); sonuç {sonuc} olamaz. Aykiri bildir ya da istisna yazıp uygun bildir.")
            if state == LACKING and not eksik and not self.looked:
                raise ext.TryAgain("Neyin eksik olduğunu eksik alanına yaz (ör. “tavan yüksekliği kesitte gösterilmeli”).")
        return Verdict(
            self.document,
            self.clause,
            state,
            list(self.outcomes) if state in (KEPT, BROKEN, REVIEW) else [],
            list(self.conditions),
            reason=gerekce,
            quotes=[quote],
            advice=oneri if state in (BROKEN, REVIEW) else "",
            lacking=eksik,
            by="model",
            note=note,
            exact=self.exact,
        )

    def _quote(self, said: str) -> str:
        """The clause's own words the model points at, found in the clause as they stand."""
        flat = " ".join(self.clause.plain.split())
        words = " ".join(said.replace("…", " ").replace("...", " ").strip(" \"“”'").split())
        at = fold(flat).find(fold(words))
        if len(words.split()) >= 3 and at >= 0 and len(fold(flat)) == len(flat):
            return flat[at : at + len(words)]
        # Quoted with a word left out: the longest run of its words that stands in the clause.
        parts, plain = fold(words).split(), fold(flat)
        best: list[str] = []
        for i in range(len(parts)):
            for j in range(len(parts), i + max(3, len(best)), -1):
                if " ".join(parts[i:j]) in plain:
                    best = parts[i:j]
                    break
        if len(best) >= 4 and len(best) * 2 >= len(parts):
            at = plain.find(" ".join(best))
            return flat[at : at + len(" ".join(best))] if len(plain) == len(flat) else " ".join(best)
        raise ext.TryAgain(f"alinti hükümde geçmiyor. Hükümden olduğu gibi kopyala, ör. “{' '.join(flat.split()[:8])}”.")


def _short(outcomes: list[Outcome]) -> str:
    told = [f"{o.item.id} {metres(o.value.amount, MEASURES[o.test.measure].unit)}" for o in outcomes[:4] if o.item and o.value and o.test]
    return ", ".join(told) + (" …" if len(outcomes) > 4 else "")


def _grouped(items: list[Item], measure: str) -> list[dict[str, Any]]:
    """The items with their values, those alike in one row: a typical storey's rooms say the same thing."""
    unit = MEASURES[measure].unit
    rows: dict[tuple[str, str], list[Item]] = defaultdict(list)
    for i in items:
        rows[i.label, metres(i.values[measure].amount, unit)].append(i)
    out = []
    for (label, value), group in list(rows.items())[:40]:
        row: dict[str, Any] = {"ad": label, "deger": value}
        row["yer"] = "; ".join(dict.fromkeys(i.place for i in group if i.place)) or None
        if len(group) > 1:
            row["adet"] = len(group)
        out.append({k: v for k, v in row.items() if v})
    return out


def _told(condition: Condition, outcomes: list[Outcome]) -> dict[str, Any]:
    """A comparison's answer for the model: counts, and the breaches by name."""
    first = outcomes[0]
    if first.state in (LACKING, OUTSIDE):
        return {"kosul": condition.title, "sonuc": first.note or "bu projede uygulanmıyor"}
    out: dict[str, Any] = {"kosul": condition.title, "istenen": "; ".join(dict.fromkeys(wanted(o.test, o.limit, o.high) for o in outcomes if o.test and o.limit is not None))}
    by = defaultdict(list)
    for o in outcomes:
        by[o.state].append(o)
    out["uygun"] = len(by[KEPT])
    for state, name in ((BROKEN, "AYKIRI"), (REVIEW, "kesin_degil")):
        rows: dict[tuple[str, str], int] = defaultdict(int)
        for o in by[state]:
            if o.item:
                value = metres(o.value.amount, MEASURES[o.test.measure].unit) if o.value and o.test else o.note
                rows[f"{o.item.label} ({o.item.place})" if o.item.place else o.item.label, value] += 1
        if rows:
            out[name] = [f"{label}: {value}" for (label, value) in list(rows)[:12]]
            if len(rows) > 12:
                out[name].append(f"… {len(rows) - 12} tane daha")
    if by[REVIEW] and by[REVIEW][0].note:
        out["kesin_degil_nedeni"] = by[REVIEW][0].note
    return out


def describe(project: Project) -> str:
    """The project in a sentence or two, for every question."""
    names, facts = names_of(project), project.facts
    parts = []
    if use := facts.get("Kullanım"):
        parts.append(f"kullanım {use}")
    elif names.get("konut"):
        parts.append("konut")
    if order := facts.get("Yapı nizamı"):
        parts.append(f"{order} nizam")
    for name, words in (("kat_adedi", "{} kat"), ("bagimsiz_bolum_sayisi", "{} bağımsız bölüm"), ("asansor_sayisi", "{} asansör")):
        if name in names:
            parts.append(words.format(int(names[name])))
    if "bina_yuksekligi" in names:
        parts.append(f"bina yüksekliği {metres(names['bina_yuksekligi'], 'm')}")
    plan = [f"{k} {facts[k]}" for k in ("TAKS", "KAKS", "Kat adedi", "Yençok", "Ön bahçe", "Yan bahçe", "Arka bahçe") if k in facts]
    return ", ".join(parts) + "." + (f" İmar durumunda yazan: {', '.join(plan)}." if plan else "")


def audit(agent: ext.Agent, project: Project, document: Document, clause: Clause, watch: Callable[[str], None] | None = None) -> Verdict:
    """Asks the clause of the model; never “uygun” when the model did not get to an end: that is a person's to look at."""
    desk = Desk(project, document, clause)
    tools, finish = desk.tools()
    reply = agent.ask(desk.task(), system=SYSTEM, tools=tools, finish=finish, max_calls=8, max_refusals=4, watch=(lambda c: watch(c.name)) if watch else None)
    verdict = reply.value
    if verdict is None:
        verdict = Verdict(document, clause, REVIEW, list(desk.outcomes), list(desk.conditions), by="model", note=f"Dil modeli sonuca varamadı: {reply.why or 'yanıt yok'}")
    verdict.calls = len(reply.calls)
    verdict.tokens = (reply.usage.input, reply.usage.cached, reply.usage.output)
    verdict.trail = [f"{c.name} {c.input} → {c.result}" for c in reply.calls]
    return verdict
