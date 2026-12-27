"""A document's measured clauses made into rules once, by the office's language model, for a person to approve. What is
approved is judged by the code alone from then on: no question is asked of it again, and the report calls it the
institution's own rule.

The model reads one clause at a time, without a project. What it writes is held against the clause and tried on
made-up buildings: a number the clause does not write, a limit turned the wrong way, a kind no measure has and a rule
that changes nothing are sent back; a limit it passed over it has to speak of."""

from __future__ import annotations

import datetime
import re
from collections.abc import Iterable
from functools import cache
from typing import Any

from kentos import ext

from .approving import keep, planned, spared
from .auditor import OPS, SAID_OPS, SAID_SCOPES, SCOPES, scope_of
from .documents import SHIPPED, Clause, Document, load_all
from .expression import Unknown, Wrong, names_in, work_out
from .limits import Limit, limits_in, numbers_in, quoted, same
from .project import MEASURES
from .rules import AT_LEAST_OP, BETWEEN, PRESENT
from .stages import asks
from .tried import alike, building, holds_somewhere, outdone
from .vocabulary import fold, opening, shortened
from .wording import FLAGS, HOW, SIZES, limit_words, parts, role, roles_of

#: How many times a clause is read: where two readings part, a person is told to look closely.
READINGS = 2
#: The answers the model may have sent back; what is right in the next one is taken as it stands.
PATIENCE = 3
#: The most that is kept of what a person has to look at.
MOST_BY_HAND = 400

#: The sizes a rule may hang on that the model is told of; the others it may name as well.
_TOLD = ("kat_adedi", "toplam_kat", "bina_yuksekligi", "yapi_yuksekligi", "parsel_alani", "parsel_cephesi", "taban_alani", "insaat_alani", "bagimsiz_bolum_sayisi", "asansor_sayisi")
#: The numbers a worked-out limit may hold without the clause writing them: a half, a whole, a hundredth.
_FREE = {0.0, 1.0, 2.0, 100.0}
#: The units a limit of a drawing has; “3 kat” or “2 adet” may be a condition's.
_SIZED = ("m", "m²", "cm", "%")
#: The kinds of room whose names two could answer to.
_ROOM_WORDS = {"bina girişi": "apartmanın giriş holü ve koridoru", "kat holü": "ortak hol ve koridor", "hol": "dairenin holü ve koridoru", "giriş": "dairenin girişi"}
#: A clause that adds to what another one asks (“her kat için 0.50 metre artırılır”).
_ADDS = re.compile(r"\bart[i]?ril|\barttiril|\bilave\b|\beklen(?:ir|erek|mek)|\bazaltil|\bdusurul")

SYSTEM = f"""Türk imar mevzuatını bilen bir uzmansın. Sana bir yönetmeliğin ya da plan notunun tek bir hükmü verilir. İşin, hükmün \
koyduğu ölçülü sınırları, her projede kodla denetlenecek kurallara çevirmektir. Ortada bir proje yoktur: hüküm hangi \
projelerde ne istiyorsa hepsini yaz.

ADIMLAR
1. Hükmü oku: hangi ölçülere sınır koyuyor? Her sınır ayrı bir satırdır.
2. Ölçünün türleri varsa hüküm hangisini anlatıyor (yan bahçe, zemin kat, ortak merdiven, balkon kapısı)? tur alanına \
listedeki adını yaz; hepsini anlatıyorsa hepsi yaz.
3. Aynı ölçünün sınırı yapı türüne ya da kat sayısına göre değişiyorsa her biri ayrı satırdır; hangi projede geçerli \
olduğunu yalniz alanına yaz. Her projede geçerliyse yalniz boş kalır.
4. Bütün satırları tek bir kurallari_bildir çağrısında ver.

KURALLAR
- sinir yalnız hükümde yazan sayıdır, ölçünün biriminde.
- Sınır projeden hesaplanıyorsa hesap alanına işlemi yaz, sinir'i boş bırak. "4 kattan fazla her kat için 0,50 m \
eklenir" → hesap: 3.00 + 0.50 * (kat_adedi - 4), yalniz: kat_adedi > 4; eklendiği asıl ölçü başka hükümdeyse oradan \
alınır. "yüksekliğin yarısı" → hesap: bina_yuksekligi / 2.
- yalniz'daki her koşul kısa bir parçadır: kat_adedi > 4, bina_yuksekligi <= 21.50, konut, ticaret değil, ayrik. Hepsi \
birlikte sağlanmalıdır; "ya da" için ayrı satır yaz.
- Çizimden anlaşılmayan özel bir durum için gevşetilen sınır ("hava maniası varsa 2,40 m'ye düşürülebilir") ayrı satır \
değildir: asıl satırın istisna alanına yazılır. Mevcut yapılar ve "planda aksine hüküm yoksa" kaydı istisna sayılmaz; \
planı program kendisi önce alır.
- Sınırın kendisi çizimden anlaşılmayan bir duruma göre değişiyorsa ("rampa 15 cm yükseliyorsa %8, 1 m'den çok \
yükseliyorsa %5") iki satır yaz: en gevşek sınır (%8) istisnasız; en sıkı sınır (%5), istisna alanında hangi durumda \
hangi sınırın geçtiğiyle.
- Yalnız çizimden anlaşılmayan bir durumda geçerli sınır ("dengelenmiş merdivende 0,10 m") kural yapılmaz, \
elle_bakilacak alanına yazılır.
- Hüküm sayı vermeden bulunmasını istiyorsa kosul var olur.
- Hüküm her konutta bulunacak mahalleri ölçüleriyle sayıyorsa ("1 yatak odası, 2,50 m, 9,00 m²") ölçüler dairedeki en \
az bir mahal için aranır: kapsam dairede_en_az_biri olur, ayrıca var satırı yazılmaz. "Asansörlerden en az biri" gibi \
hükümlerde kapsam binada_en_az_biri olur.
- Ölçüsü listede olmayan istek ("kapı yüksekliği en az 2,10 m") kural yapılmaz, elle_bakilacak alanına kısaca \
yazılır. Tanım, izin ve usul yazılmaz. Değer uydurma.

yalniz ve hesap'ta kullanılan adlar:
{chr(10).join(f"- {n}: {MEASURES[n].about}" for n in _TOLD)}
{chr(10).join(f"- {n}: {words}" for n, (words, _, _) in FLAGS.items())}
Altında dükkân olan apartman hem konut hem ticarettir. Hüküm konut yapısını öbürlerinden ayırıyorsa konutun satırında \
yalniz: konut, ticaret değil; öbürleri için iki satır: birinde ticaret, birinde konut değil."""


@cache
def _of_topics() -> dict[str, tuple[str, ...]]:
    """The measures each subject's rules go by, as the documents that come with the extension use them."""
    out: dict[str, dict[str, None]] = {}
    for document in load_all(SHIPPED):
        for known in document.checks.values():
            mine = out.setdefault(known.get("topic", ""), {})
            for raw in known.get("conditions") or []:
                mine.update(dict.fromkeys(t["measure"] for t in raw.get("tests", [raw])))
    return {topic: tuple(names) for topic, names in out.items()}


def measures_for(known: dict[str, Any]) -> list[str]:
    """The measures a clause may limit: the ones its sorting named, their like, and those of its subject."""
    named = [n for n in known.get("measures") or [] if n in MEASURES]
    kinds = {MEASURES[n].kind for n in named} - {"proje"}
    alike = [m.name for m in MEASURES.values() if m.kind in kinds]
    return list(dict.fromkeys([*named, *_of_topics().get(known.get("topic", ""), ()), *alike]))


def to_ask(document: Document) -> list[Clause]:
    """The clauses a rule may be made of: they limit something that is measured, and no one has judged of them yet."""
    out = []
    for clause in document.clauses:
        known = document.checks.get(clause.id, {})
        if known.get("how") or known.get("code") or known.get("conditions") or known.get("rules") is not None or not asks(clause.plain):
            continue
        if known.get("measures") or any(x.unit in _SIZED or x.op for x in limits_in(clause.plain)):
            out.append(clause)
    return [c for c in out if measures_for(document.checks.get(c.id, {}))]


def propose(ctx: Any, document: Document) -> str:
    """Has the model make rules of the document's measured clauses and keeps them, waiting for a person; what was done,
    in words. What it has already made is kept when it stops in the middle."""
    clauses = to_ask(document)
    if not clauses:
        return "Kural çıkarılacak yeni hüküm yok."
    agent = ctx.ai
    model, day = agent.info().model, datetime.date.today().isoformat()
    readings: dict[str, dict[int, dict[str, Any]]] = {c.id: {} for c in clauses}
    all_of = [(c, n) for c in clauses for n in range(READINGS)]
    ctx.progress(0, len(all_of), f"{document.label}: kurallar çıkarılıyor")
    done, made = 0, []
    try:
        for (clause, n), found in agent.each(all_of, lambda one: ask(agent, document, one[0])):
            readings[clause.id][n] = found
            done += 1
            ctx.progress(done, len(all_of), f"{document.label} {clause.ref}: kural çıkarılıyor")
            if len(readings[clause.id]) == READINGS:
                document.checks[clause.id] = document.checks.get(clause.id, {"topic": "diğer"}) | _settled(readings[clause.id]) | {"model": model, "date": day}
                made.append(document.checks[clause.id])
    finally:
        if made:
            keep(document)
    rules = sum(len(k["rules"]) for k in made)
    words = f"{len(made)} ölçülü hükümden {rules} kural çıkarıldı."
    if doubtful := sum(1 for k in made if k.get("second")):
        words += f" {doubtful} hükmü iki okuma ayrı anladı."
    if none := sum(1 for k in made if not k["rules"]):
        words += f" {none} hükümden kural çıkmadı."
    return words + " Onayladığınız kural denetimde yapay zekâya sorulmadan uygulanır."


def _settled(readings: dict[int, dict[str, Any]]) -> dict[str, Any]:
    """The first reading that has rules; the other one beside it where they ask for different things."""
    first, second = (readings[n] for n in range(READINGS))
    if not first["rules"] and second["rules"]:
        first, second = second, first
    return first if alike(first["rules"], second["rules"]) else first | {"second": second["rules"]}


# ---------------------------------------------------------------- one clause
def ask(agent: ext.Agent, document: Document, clause: Clause) -> dict[str, Any]:
    """The clause's rules as the model reads them once, each with one test, and what no rule could hold."""
    desk = _Desk(document, clause, measures_for(document.checks.get(clause.id, {})))
    reply = agent.ask(desk.task(), system=SYSTEM, finish=desk.tool(), max_calls=2, max_refusals=PATIENCE + 3)
    if reply.value is None:
        return _reading(desk.made, [], f"yapay zekâ bu hükmü kurala çeviremedi: {reply.why or 'yanıt yok'}")
    return reply.value  # type: ignore[no-any-return]


def _reading(rules: list[dict[str, Any]], by_hand: Iterable[str], none: str) -> dict[str, Any]:
    """What one reading of a clause came to: its rules, what a person looks at, why there is no rule."""
    out: dict[str, Any] = {"rules": rules}
    if said := "; ".join(dict.fromkeys(by_hand)):
        out["by_hand"] = shortened(said, MOST_BY_HAND)
    if not rules:
        out["none"] = opening(none or "ölçülü bir sınır koymuyor").rstrip(".")
    return out


def _said(row: dict[str, Any]) -> str:
    """A row that could not be made a rule, for the person to make it by hand: “Ön bahçe mesafesi (en az 5)”."""
    limit = row.get("hesap") or (f"{row['sinir']:g}" if row.get("sinir") is not None else "")
    return row["ad"].strip().rstrip(".") + (f" ({OPS.get(row['kosul'], BETWEEN)} {limit})" if limit else "")


def _items(text: str) -> list[str]:
    return [part.strip().rstrip(".") for part in re.split(r";|\n", text) if part.strip(" .-")]


class _Desk:
    """One clause's question and the reading of its answer."""

    def __init__(self, document: Document, clause: Clause, measures: list[str]) -> None:
        self.document, self.clause, self.measures = document, clause, measures
        self.limits = limits_in(clause.plain)
        self.numbers = numbers_in(clause.plain)
        #: The clauses of the same paragraph, for one that adds to what they ask.
        self.beside = [c for c in document.clauses if _ADDS.search(fold(clause.plain)) and c.id != clause.id and (c.article, c.paragraph) == (clause.article, clause.paragraph) and limits_in(c.plain)][:6]
        #: The rows that were right so far.
        self.made: list[dict[str, Any]] = []
        self.sent_back = 0
        self.asked_of_rest = False

    def task(self) -> str:
        c, d = self.clause, self.document
        lines = [f"BELGE: {d.name}", f"HÜKÜM: {c.ref}" + (f", {c.title}" if c.title else ""), "METİN:", c.plain, ""]
        if self.beside:
            lines += ["AYNI FIKRANIN ÖBÜR HÜKÜMLERİ (kuralını yazma; yalnız bu hükmün eklendiği asıl ölçü için oku):"]
            lines += [f"{o.ref}: {o.plain.split(chr(10))[-1][:300]}" for o in self.beside]
            lines.append("")
        lines += ["ÖLÇÜLER (olcum alanına bu adlarla yaz):", *(f"- {n} ({MEASURES[n].unit or 'oran'}): {MEASURES[n].about}{self._kinds(n)}" for n in self.measures)]
        if any(MEASURES[n].kind == "mahal" for n in self.measures):
            rooms = roles_of("mahal_alani")
            lines.append("Mahal türleri: " + ", ".join(f"{r} ({_ROOM_WORDS[r]})" if r in _ROOM_WORDS else r for r in rooms) + ".")
        return "\n".join([*lines, "", "Bu hükmün sınırlarını kurallara çevir."])

    def _kinds(self, name: str) -> str:
        kinds = roles_of(name)
        return "" if not kinds else "; tür: mahal türü" if MEASURES[name].kind == "mahal" else f"; tür: {', '.join(kinds)}"

    def tool(self) -> ext.Tool:
        rows = ext.Field(
            "rows",
            "Her sınır için bir satır; ölçülü sınır yoksa boş liste",
            fields={
                "ad": ext.Field("text", "Kuralın kısa adı, ör. Yan bahçe mesafesi"),
                "olcum": ext.Field("choice", "Sınırlanan ölçü", options=self.measures),
                "tur": ext.Field("text", "Sınırın geçerli olduğu tür, ölçünün listedeki adıyla; bütün türlerde geçerliyse ya da ölçünün türü yoksa hepsi"),
                "kosul": ext.Field("choice", "Sınırın yönü", options=[*OPS, "arasinda"], also=SAID_OPS | {"arası": "arasinda", "aralık": "arasinda"}),
                "sinir": ext.Field("number", "Hükümde yazan sınır, ölçünün biriminde", required=False),
                "ust_sinir": ext.Field("number", "Yalnız arasinda için üst sınır", required=False),
                "hesap": ext.Field("text", "Sınır projeden hesaplanıyorsa işlemi", required=False),
                "yalniz": ext.Field("texts", "Kuralın geçerli olduğu projeler, ör. kat_adedi > 4; her projede geçerliyse boş", required=False),
                "kapsam": ext.Field("choice", "Ölçülenlerin hepsi mi, en az biri mi sağlamalı", required=False, options=list(SCOPES), also=SAID_SCOPES),
                "istisna": ext.Field("text", "Hükmün 'ancak', 'hariç' diye saydığı, çizimden görülemeyen durum", required=False),
                "alinti": ext.Field("text", "Hükümden kelimesi kelimesine kısa parça"),
            },
        )
        return ext.Tool(
            "kurallari_bildir",
            "Hükmün kurallarını bildirir ve işi bitirir.",
            self._take,
            kurallar=rows,
            elle_bakilacak=ext.Field("text", "Hükmün projede istediği ama listedeki ölçülerle denetlenemeyen şeyler, kısaca, ör. kapı yüksekliği en az 2,10 m; yoksa boş", required=False),
            neden=ext.Field("text", "Yalnız hiç kural yazmadıysan: nedeni, bir cümle", required=False),
        )

    def _take(self, kurallar: list[dict[str, Any]], elle_bakilacak: str = "", neden: str = "") -> dict[str, Any]:
        self.made, wrong, lost, rows = [], [], [], []
        for i, row in enumerate(kurallar):
            try:
                mine = self._rules(row)
            except ValueError as why:
                wrong.append(f"kurallar[{i}].{why}")
                lost.append(_said(row))
                continue
            self.made += mine
            rows += [i] * len(mine)
        loose = {} if wrong else outdone(self.made)
        if wrong:
            self._send_back(" ".join(wrong) + " Çizimden anlaşılmayan bir duruma bağlı satırı çıkar, elle_bakilacak alanına yaz. Bütün satırları düzeltilmiş olarak yeniden ver.")
            loose = outdone(self.made)
        elif loose:
            self._send_back(" ".join(self._useless(rows[i], self.made[i], rows[j]) for i, j in loose.items()) + " Bütün satırları yeniden ver.")
        by_hand = [*_items(elle_bakilacak), *lost, *(f"{self.made[i]['title']}: {limit_words(self.made[i]['tests'][0])}" for i in loose)]
        self.made = [r for i, r in enumerate(self.made) if i not in loose]
        if not self.made and not neden.strip() and not by_hand:
            self._send_back("Kural yazmadın: hükmün neden ölçülü bir sınır koymadığını neden alanına yaz ya da sınırlarını kurallara çevir.")
        # A limit the model left to a person, or gave its reason for, is spoken of already.
        spoken = numbers_in(f"{elle_bakilacak} {neden}")
        rest = [x for x in unused(self.limits, self.made) if x.value not in spoken]
        if rest and not self.asked_of_rest:
            self.asked_of_rest = True
            told = "; ".join(f"“{x.words}”" for x in rest[:4])
            self._send_back(f"Hükümde kurala girmeyen sınır var: {told}. Kuralsa onu da satır olarak ekle; bu ölçülerle denetlenemiyorsa elle_bakilacak alanına yaz. Bütün satırları yeniden ver.")
        return _reading(self.made, by_hand, neden.strip())

    def _send_back(self, why: str) -> None:
        """Has the model write it again, while its answers may be sent back."""
        self.sent_back += 1
        if self.sent_back <= PATIENCE:
            raise ext.TryAgain(why)

    def _useless(self, i: int, rule: dict[str, Any], j: int) -> str:
        return (
            f"kurallar[{i}] ({rule['title']}, {limit_words(rule['tests'][0])}) hiçbir yapıda sonucu değiştirmiyor: kurallar[{j}] aynı ölçüyü geçerli olduğu her yerde daha sıkı sınırlıyor. "
            f"Ayrı bir tür ya da ayrı projeler içinse tur ya da yalniz alanına yaz; çizimden anlaşılmayan özel bir durum içinse satırı çıkar, durumu kurallar[{j}].istisna alanına yaz."
        )

    def _rules(self, row: dict[str, Any]) -> list[dict[str, Any]]:
        """A row as a rule, or as one for each kind the plan has a value of its own for; ValueError says which field is
        wrong and how to write it."""
        name = row["olcum"]
        op = {**OPS, "arasinda": BETWEEN}[row["kosul"]]
        test: dict[str, Any] = {"measure": name, "op": op, **self._limit(row, op, MEASURES[name].unit)}
        rule: dict[str, Any] = {"title": row["ad"].strip().rstrip("."), "tests": [test]}
        try:
            roles = role(name, row.get("tur") or "")
        except ValueError as why:
            raise ValueError(f"tur: {why}") from None
        if roles:
            rule["roles"] = roles
        if (scope := scope_of(name, row.get("kapsam"))) != "her":
            rule["scope"] = scope
        if when := self._only(row.get("yalniz") or []):
            rule["when"] = when
            if not holds_somewhere(rule):
                raise ValueError(f"yalniz: “{when}” hiçbir yapıda birlikte sağlanmaz.")
        if doubt := (row.get("istisna") or "").strip():
            rule["doubt"] = doubt
        self._named(rule)
        rule |= spared(name, roles) if scope != "daire" else {}
        rule["quote"] = quoted(self.clause.plain, row["alinti"]) or self._sentence(test)
        return planned(self.clause, rule)

    def _named(self, rule: dict[str, Any]) -> None:
        """A number the rule's name speaks of has to be in the rule: “100 cm üzeri rampada” without it binds every ramp."""
        held = numbers_in(f"{rule.get('when', '')} {rule.get('doubt', '')} " + " ".join(str(t.get(k, "")) for t in rule["tests"] for k in ("limit", "high")))
        told = numbers_in(rule["title"], sure=True) & self.numbers
        lost = {n for n in told if not held & {n, n / 100, n * 100, n + 1, n - 1}}
        if lost:
            raise ValueError(f"ad alanında {min(lost):g} yazıyor ama kuralda yok: bir koşulsa yalniz alanına yaz; çizimden anlaşılmayan bir durumsa istisna alanına yaz ya da satırı çıkar.")

    def _limit(self, row: dict[str, Any], op: str, unit: str) -> dict[str, Any]:
        if op == PRESENT:
            return {}
        if op == BETWEEN:
            low, high = row.get("sinir"), row.get("ust_sinir")
            if low is None or high is None or high <= low:
                raise ValueError("sinir ve ust_sinir: arasinda için alt sınırı sinir'e, üst sınırı ust_sinir'e yaz.")
            return {"limit": self._written(low, unit, op), "high": self._written(high, unit, op)}
        if work := (row.get("hesap") or "").strip():
            return {"limit": self._worked(work, row["olcum"], op)}
        if row.get("sinir") is None:
            raise ValueError(f"sinir eksik: hükümde yazan sayıyı ver ya da hesap'a işlemini yaz. {self._figures()}")
        return {"limit": self._written(row["sinir"], unit, op)}

    def _written(self, value: float, unit: str, op: str) -> float:
        """A limit the clause writes, bound the way the clause binds it."""
        found = [x for x in self.limits if same(x, value, unit)]
        if not found and not (unit == "adet" and value in self.numbers):
            raise ValueError(f"sinir: {value:g} bu hükümde yazmıyor. {self._figures()}")
        ways = {x.op for x in found}
        if len(ways) == 1 and op != BETWEEN and (way := ways.pop()) and way != op:
            right = "en_az" if way == AT_LEAST_OP else "en_cok"
            raise ValueError(f"kosul yanlış yönde: hükümde “{found[0].words}” yazıyor; bu sınır {right}.")
        return value

    def _worked(self, work: str, measure: str, op: str) -> float | str:
        """A limit worked out from the project's sizes, from the numbers the clause and the ones beside it write."""
        work = work.replace("×", "*").replace("÷", "/").replace("−", "-")
        work = re.sub(r"(\d),(\d)", r"\1.\2", work)
        if kinds := sorted(names_in(work) & set(FLAGS)):
            raise ValueError(f"hesap: “{kinds[0]}” bir ölçü değil, yapı türüdür: her tür için ayrı satır yaz, türü yalniz alanına koy.")
        if strange := sorted(names_in(work) - set(SIZES)):
            raise ValueError(f"hesap: “{strange[0]}” diye bir ölçü yok. Kullanılabilecek adlar: {', '.join(_TOLD)}.")
        if measure in names_in(work):
            raise ValueError(f"hesap sınırladığı ölçünün kendisini ({measure}) kullanıyor: sınırı öbür ölçülerle yaz ya da satırı çıkar.")
        try:
            value = work_out(work, building(9))
        except (Wrong, Unknown, TypeError):
            raise ValueError("hesap okunamadı: yalnız sayılar, ölçü adları ve + - * / ( ) kullan, ör. 3.00 + 0.50 * (kat_adedi - 4).") from None
        beside = {n for c in self.beside for n in numbers_in(c.plain)}
        written = self.numbers | beside
        figures = [float(n) for n in re.findall(r"(?<![\w.])\d+(?:\.\d+)?", work)]
        for number in figures:
            if number not in written | _FREE and not (number.is_integer() and written & {number - 1, number + 1}):
                raise ValueError(f"hesap: {number:g} bu hükümde yazmıyor. {self._figures()}")
        if not names_in(work):
            # Worked out in numbers alone: the figure itself.
            return self._written(float(value), MEASURES[measure].unit, op)
        if self.beside and not beside & set(figures):
            raise ValueError("hesap yalnız eklenen miktarı veriyor: eklendiği asıl ölçüyü aynı fıkranın öbür hükümlerinden al ve toplamı yaz, ör. 3.00 + 0.50 * (kat_adedi - 4).")
        return work

    def _only(self, said: Iterable[str]) -> str:
        try:
            when = parts(", ".join(said))
        except ValueError as why:
            raise ValueError(f"yalniz: {why}") from None
        for figure in re.findall(r"(?<![\w.])\d+(?:\.\d+)?", when):
            number = float(figure)
            # “4 kattan fazla” may be written as five and more.
            if number not in self.numbers and not (number.is_integer() and self.numbers & {number - 1, number + 1}):
                raise ValueError(f"yalniz: {figure} bu hükümde yazmıyor. {self._figures()} {HOW}")
        return when

    def _sentence(self, test: dict[str, Any]) -> str:
        """The clause's own words round the limit, where the model quoted none."""
        value = test.get("limit")
        found = next((x for x in self.limits if isinstance(value, float) and same(x, value, MEASURES[test["measure"]].unit)), None)
        return found.words if found else " ".join(self.clause.plain.split()[:14])

    def _figures(self) -> str:
        told = [f"{x.value:g} {x.unit}".strip() + (f" ({x.op})" if x.op else "") for x in self.limits]
        return f"Hükümdeki sayılar: {', '.join(told[:16])}." if told else "Bu hükümde sayı yazmıyor."


def unused(limits: list[Limit], rules: list[dict[str, Any]]) -> list[Limit]:
    """The clause's limits no rule holds: a number with a unit, bound one way or the other, that none of them uses or
    names among its exceptions."""
    held: list[tuple[float, str]] = []
    for rule in rules:
        for test in rule["tests"]:
            unit = MEASURES[test["measure"]].unit
            for value in (test.get("limit"), test.get("high")):
                if isinstance(value, str):
                    held += [(float(n), unit) for n in re.findall(r"\d+(?:\.\d+)?", value)]
                elif value is not None:
                    held.append((value, unit))
        held += [(number, unit) for unit in _SIZED for number in numbers_in(f"{rule.get('when', '')} {rule.get('doubt', '')}")]
    return [x for x in limits if x.op and x.unit in _SIZED and not any(same(x, value, unit) for value, unit in held)]
