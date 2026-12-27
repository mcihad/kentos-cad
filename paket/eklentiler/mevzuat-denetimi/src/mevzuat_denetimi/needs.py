"""What the building has to have by its flats and shops: the parking places of the parking regulation's annex, the people
and the square metres of the shelter regulation, and what of a shelter is drawn. Only the amounts are worked out here;
the clauses' own checks hold the drawing against them."""

from __future__ import annotations

import math
from collections import Counter
from fractions import Fraction

from .building import merge, unseen
from .coded import Found, check, place
from .floors import Floor, Home, Room
from .project import AT_LEAST, Project, Shape, Value
from .rules import KEPT, LACKING, OUTSIDE, names_of
from .vocabulary import fold, opening

#: Parking regulation, Ek-1 row 1: from this gross area up (m²) a dwelling has so many places; the row's words.
DWELLINGS = (
    (180.0, Fraction(2), "180 m² ve üzeri", "daireye 2"),
    (120.0, Fraction(1), "120–180 m²", "daireye 1"),
    (80.0, Fraction(1, 2), "80–120 m²", "2 daireye 1"),
    (0.0, Fraction(1, 3), "80 m² altı", "3 daireye 1"),
)
#: How near to a row's limit a flat's row is left open: a flat's walls are read to a centimetre or so.
NEAR = 0.5
#: Ek-1 rows 2 and 4: the words of a shop's name, how many m² one place is for, how many each has at the least.
SHOPS = (
    (("market",), 40, 0),
    (("lokanta", "restoran", "pastane", "firin", "kafe", "cafe", "kahve"), 30, 0),
    ((), 50, 1),
)
#: Shelter regulation 7: a building with fewer homes, and one with other uses under this area for the ratio, has none.
FEW, SMALL = 10, 1500.0


def add_needs(project: Project, floors: list[Floor]) -> None:
    """Writes the amounts into the project; what cannot be known from the drawing is left out, and its note says why."""
    _shelter(project, floors)
    every = [(h, max(1, len(f.part.storeys))) for f in floors for h in f.homes if h.of is None]
    # The caretaker's flat is no unit: it needs no place of its own, and its people are counted only at the most.
    homes = [(h, n) for h, n in every if not h.keeper]
    if not homes:
        return
    if names_of(project).get("umumi"):
        project.notes.append("Yapıda konut ve dükkân dışında bir kullanım var: gereken otopark ve sığınak, yönetmeliklerin o kullanım için verdiği satırdan elle bulunur.")
        return
    if any(h.item is None or not h.item.values.keys() & {"daire_brut_alani", "dukkan_brut_alani"} for h, _ in homes):
        return
    _parking(project, homes)
    _people(project, homes, [(h, n) for h, n in every if h.keeper and h.item and "oda_sayisi" in h.item.values])


# ---------------------------------------------------------------- the parking places
def _parking(project: Project, homes: list[tuple[Home, int]]) -> None:
    least = most = Fraction(0)
    rows: Counter[int] = Counter()
    shops, by_use = [], 0
    for home, times in homes:
        assert home.item is not None
        if home.kind == "daire":
            gross = home.item.values["daire_brut_alani"].amount
            low, high = (next(n for n, row in enumerate(DWELLINGS) if gross + by >= row[0]) for by in (-NEAR, NEAR))
            least, most = least + times * DWELLINGS[low][1], most + times * DWELLINGS[high][1]
            rows[low] += times
        else:
            gross, name = home.item.values["dukkan_brut_alani"].amount, fold(home.item.label)
            _, each, floor = next(s for s in SHOPS if not s[0] or any(w in name for w in s[0]))
            own = max(Fraction(floor), Fraction(round(gross, 2)) / each)
            least += times * own
            by_use += math.ceil(times * own - Fraction(1, 10**6))
            shops.append(f"{'' if times == 1 else f'{times} × '}{home.item.label} {gross:.0f} m²: {each} m²’ye 1" + (", en az 1" if floor else ""))
    said = [f"{rows[n]} daire {row[2]}: {row[3]}" for n, row in enumerate(DWELLINGS) if rows[n]] + shops
    need = math.ceil(least - Fraction(1, 10**6))
    values = {"gereken_otopark": Value(need, note="; ".join(said))}
    # The most that may be asked: a flat near a limit in the upper row, every use rounded up by itself.
    upper = max(need, math.ceil(most - Fraction(1, 10**6)) + by_use)
    if upper > need:
        values["gereken_otopark_ust"] = Value(upper, note="alanı satır sınırına yakın daireler üst satırdan, her kullanım kendi içinde yukarı yuvarlanınca")
    merge(project, values)


# ---------------------------------------------------------------- the shelter
def persons(rooms: int) -> int:
    """Shelter regulation 8/a: two people for a home of one room, three for two, four for more."""
    return 2 if rooms <= 1 else 3 if rooms == 2 else 4


def _exempt(project: Project, homes: list[tuple[Home, int]]) -> str | None:
    """Why the building needs no shelter; empty when it needs one, None when that hangs on what is not known."""
    flats = sum(times for h, times in homes if h.kind == "daire")
    shops = sum(times for h, times in homes if h.kind == "dükkân")
    if flats >= FEW:
        return ""
    if not shops:
        return f"{flats} bağımsız bölümün hepsi konut: 10’dan az bağımsız bölümlü konutta sığınak aranmaz (7/a)"
    known = project.sizes()
    built = known.get("insaat_alani")
    if built is None and "taban_alani" in known and "toplam_kat" in known:
        built = Value(known["taban_alani"].amount * known["toplam_kat"].amount)
    if built is None or built.amount >= SMALL:
        return None
    return f"{flats} konut, {shops} dükkân, bütün inşaat {built.amount:.0f} m²: emsal alanı 1500 m²’den az, sığınak aranmaz (7/{'c' if flats else 'b'})"


def _people(project: Project, homes: list[tuple[Home, int]], keepers: list[tuple[Home, int]]) -> None:
    why = _exempt(project, homes)
    if why is None:
        project.notes.append("Emsal hesabına konu alan 1500 m²’ye yakın ya da üstünde: sığınağın aranıp aranmayacağı emsal hesabı görülmeden söylenemez.")
        return
    if why:
        merge(project, {"gereken_siginak_alani": Value(0, note=why)})
        return
    least = most = 0
    for home, times in homes:
        assert home.item is not None
        values = home.item.values
        if home.kind == "daire":
            least += times * persons(int(values["yatak_odasi_sayisi"].amount))
            most += times * persons(int(values["oda_sayisi"].amount))
        else:
            # The area for the ratio, by twenty; the shop's gross area stands for it.
            people = math.ceil(values["dukkan_brut_alani"].amount / 20 - 1e-9)
            least, most = least + times * people, most + times * people
    most += sum(n * persons(int(h.item.values["oda_sayisi"].amount)) for h, n in keepers if h.item)
    said = "kişi başına 1 m²; oturma odası oda sayılmadan"
    merge(project, {"siginak_kisi_sayisi": Value(least, note="Sığınak Yönetmeliği 8/a; oturma odası oda sayılmadan"), "gereken_siginak_alani": Value(least, note=f"{least} kişi, {said}")})
    if most > least:
        merge(project, {"gereken_siginak_ust": Value(most, note=f"{most} kişi, oturma odası da oda sayılınca{', kapıcı dairesiyle' if keepers else ''}")})


def _shelter(project: Project, floors: list[Floor]) -> None:
    """The shelter drawn: its net area without its washrooms and its kitchen, and what of those opens to it."""
    found = [(r, f, max(1, len(f.part.storeys))) for f in floors for r in f.rooms if r.kind == "sığınak"]
    if not found:
        if floors:
            why = unseen(project)
            merge(project, {"siginak_alani": Value(0, AT_LEAST if why else "", why)})
        return
    net = math.fsum((r.net - math.fsum(a or 0.0 for _, _, a in r.more)) * n for r, _, n in found)
    toilets = kitchen = 0.0
    for room, floor, n in found:
        for other in _opening_to(room, floor):
            toilets += n * (other.kind == "tuvalet")
            kitchen = max(kitchen, other.net if other.kind == "mutfak" else 0.0)
        toilets += n * sum(kind == "tuvalet" for _, kind, _ in room.more)
        kitchen = max([kitchen, *(a or 0.0 for _, kind, a in room.more if kind == "mutfak")])
    shapes = [Shape("area", ring, of=("siginak_alani", "siginak_tuvalet_sayisi", "siginak_mutfak_alani")) for r, _, _ in found for ring in r.rings]
    values = {"siginak_alani": Value(round(net, 2)), "siginak_tuvalet_sayisi": Value(int(toilets)), "siginak_mutfak_alani": Value(round(kitchen, 2))}
    merge(project, values, shapes, found[0][1].index)


def _opening_to(room: Room, floor: Floor) -> list[Room]:
    """The rooms a door or a passage leads to from this one."""
    index = floor.rooms.index(room)
    others = {s for o in floor.openings if o.form != "window" and index in o.sides for s in o.sides if s is not None and s != index}
    return [floor.rooms[s] for s in sorted(others)]


@check("siginak-muafiyeti", "Sığınak zorunluluğu")
def exempt(project: Project) -> Found:
    """Shelter regulation 7: which buildings need none."""
    need = project.sizes().get("gereken_siginak_alani")
    if need is None:
        return Found([place(LACKING, "Sığınak zorunluluğu", note="Emsal hesabına konu alan ya da yapının kullanımı bilinmiyor")])
    if need.amount:
        return Found([place(OUTSIDE, "Sığınak zorunluluğu")], "Yapıda sığınak zorunludur: maddedeki ayrıcalıkların koşulu sağlanmıyor.")
    said = f"{opening(need.note)}."
    return Found([place(KEPT, "Sığınak zorunluluğu", said=said)], said)
