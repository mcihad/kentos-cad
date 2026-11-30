# ADR 9371: Kapalı çoklu çizginin içine tıklanınca Tarama onu kapalı nesne sayar

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-34
  P1).
- **İlgili:** [ADR 0062](0062-desktop-hatch-tool.md) (Tarama), [ADR 0254](0254-semantic-stretch-break-join-divide-boundary-hatch.md)
  §7 (`cad.entities.hatch`), [ADR 0258](0258-closed-and-wide-polylines.md) §1 (kapalı çoklu çizgi),
  [ADR 0329](0329-hatch-regions-gaps-and-hatch-edit.md) (bölgeler).

## Bağlam

Kapalı çoklu çizginin (Çoklu çizgi'nin Kapat'ı) içine **Sınır: kapalı nesne** kipinde tıklayınca tarama olmuyor,
ileti “kapalı bir alan, daire ya da kapalı eğri yok” diyordu. Tıklanan noktayı çevreleyen en küçük kapalı nesneyi
bulan `Store::enclosing` alanı, daireyi, tam elipsi, kapalı eğriyi ve NURBS'ü tanıyor, çoklu çizgiyi tanımıyordu;
oysa nesnenin alanı (`areas_of_entity`) kapalı çoklu çizgiyi ve ucu başına dönen açık çoklu çizgiyi alan sayıyordu.
Harita çizimlerinde parsel, yapı ve ada sınırlarının çoğu kapalı çoklu çizgidir.

## Araştırma

- **Kural kaynağı:** ADR 0258 §1 kapalı çoklu çizginin son köşesini ilkine son yayın kenarıyla bağlar; alanı ve
  çevresi bu halkadandır. Tarama aynı halkayı doldurmalıdır; başka bir “kapalı” tanımı kurulmaz.
- **KentOS kararı:** kapalı nesnenin ne olduğunu alanın kuralı söyler (`areas_of_entity`): Tarama, alan sorgusu ve
  içine tıklamayla seçim aynı bulucudan geçer.

## Karar

- `Store::enclosing` çoklu çizgiyi `areas_of_entity`'nin halkasıyla tanır: kapalı çoklu çizgi (yaylı kenarlarıyla,
  son yay kapanış kenarı) ve ucu başına (`CLOSE_TOL`) dönen açık çoklu çizgi. Halka kendini kesiyorsa içerisi, alanların
  kuralıyla (çift-tek) aynıdır. Çoklu çizginin içinden geçen çizgi Kapalı nesne kipinde sınır sayılmaz: bütün içi
  taranır. Aynı bulucuyu kullanan içine tıklamayla seçim (`pick_objects`) de kapalı çoklu çizgiyi seçer.
- İletiler: “Tıklanan noktayı çevreleyen kapalı bir alan, kapalı çoklu çizgi, daire ya da kapalı eğri yok.” (araç),
  `cad.entities.hatch` ve `cad.hatches.edit`'in `not_enclosed`'ı ve Çoklu tara'nın `not_closed`'ı aynı sözle.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Kapalı çoklu çizginin içine tarama, içine tıklamayla seçim | var | var | var | var (çizim katmanları) |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.entities.hatch`'in `region: point`'i aynı bulucudan geçer (ortak durumlar). |

## Doğrulama

- `cad.entities.hatch` ortak durumları: kapalı çoklu çizginin içi, onu kesen çizgiye rağmen bütün olarak; ucu başına
  dönen açık çoklu çizgi (`scripts/fixtures/region_command_cases.py`, `fixtures/commands/v1/cad.entities.hatch.json`).
- `kentos-interaction` `hatch::a_click_in_a_polyline_back_at_its_start_fills_it`.
- Aynı dilim önceki dilimlerin etkileşim sınamalarındaki beklentileri yeni davranışa getirdi: Yay ve Elips açılarının
  proje biriminde okunması (ADR 9365; `fixtures/curve-methods/v1/tools.json` gradla), yöntemin ilk istemde adıyla
  söylenmesi (ADR 9364), Çoklu çizginin Kapat/Geri/Bitir sırası (ADR 9366).
