# ADR 9380: Blok ekle'de iki noktayla ölçek

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-39
  P2).
- **İlgili:** [ADR 9375](9375-block-insert-paper-size-and-clearance-in-architecture.md) (Boyut: gerçek boy / kâğıtta),
  [ADR 0315](0315-block-ids-layers-scales-units.md) §3 (Ölçek, Y ölçeği).

## Bağlam

Blok ekle'nin Ölçek'i yalnız yazılan sayıyı alıyordu. Çizimdeki bir uzunluğa göre ölçek vermek için kullanıcı uzunluğu
ölçüp sayıyı elle yazmak zorundaydı.

## Araştırma

- **Ortak CAD alışkanlığı:** blok yerleştirmede ölçek sorulurken ekranda iki nokta gösterilirse aralarındaki uzaklık
  ölçek olarak alınır; ölçek sayı yazılarak da verilebilir. Bu, ölçme alışkanlığıyla da örtüşür: uzunluk çizimden
  okunur, yazılmaz.
- **KentOS kararı:** Ölçek (Ö) sorulurken iki nokta (tıklama, yakalama ya da yazılan koordinat) gösterilirse
  aralarındaki uzaklık, çizim biriminde, yazılmış gibi Ölçek olur: x ve y birlikte; Boyut kâğıtta açıksa yazılan sayı
  gibi çizim ölçeğiyle çarpılır.

## Karar

1. Ölçek sorulurken birinci nokta saklanır, istem “ikinci noktayı gösterin” der; imleçle birinci nokta arasında kesikli
   çizgi ve “Ölçek …” etiketi görünür. İkinci nokta Ölçek'i verir, soru kapanır; iki nokta bir şey yerleştirmez.
2. Aynı yerdeki iki nokta ölçek vermez, uyarı söyler.
3. Esc önce birinci noktayı, sonra soruyu geri alır; ardından araç kapanır.
4. Komut değişmedi: `cad.blocks.insert` ölçeği sayı olarak alır.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| İki noktayla ölçek | var: Blok ekle ortak araçtır | var | var | var: CBS projesinin açıklama çiziminde Blok ekle vardır |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | ekranda nokta gösterme arayüzün işidir; kanallar ölçeği `cad.blocks.insert`'e sayı olarak verir, iki noktanın uzaklığını kendileri hesaplar |

## Sınırlar

- Ölçek değişince kendiliğinden küçülen ölçekli (açıklama ölçeğine bağlı) blok yerleştirmesi yok: eklenen bloğun
  açıklama ölçekleri veri modelinde yok (yazı, ölçü, kılavuz çizgi ve taramada var).

## Doğrulama

- `kentos-interaction` `block_library::olcek_by_two_points_is_their_distance`: Ö, (1, 1) ve (4, 5) → Ölçek 5; ikinci
  noktadan önce “Ölçek 5.0000” etiketi; Esc birinci noktayı geri alır; iki nokta bir şey yerleştirmez; sonraki
  tıklama bloğu 5 kat koyar.
