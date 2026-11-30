# ADR 9375: Blok ekle'de Boyut: gerçek boy ya da kâğıtta; ön boşluk denetimi yalnız Mimari'de

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-39
  P2).
- **İlgili:** [ADR 0144](0144-blocks.md) (Blok ekle), [ADR 0726](0726-block-library-real-size.md) (gerçek boy, donatı).

## Bağlam

Blok ekle yalnız sayısal Ölçek, Y ölçeği, Dönüş ve Aynala sunuyordu; bloğun boyunu kâğıtta milimetre olarak verip çizim
ölçeğine göre ölçeklemenin yolu yoktu. İmleç etiketindeki “Önde 10.000 m içinde engel yok” Mimari'nin donatı önü
denetimi, Harita projesinde de görünüyordu.

## Araştırma

- **Harita alışkanlığı (inceleme):** pafta işaretleri kâğıttaki boyuyla düşünülür; 1:1000'de 4 mm'lik direk 4 m'dir.
- **KentOS kararı:** kâğıtta boy, gerçek boyun çizim ölçeğiyle çarpımıdır (bloğun birimi gerçek boyda zaten metreye
  çevrilir; 4 mm'lik blok 0.004 m, kâğıtta 1:1000'de 4 m). Yazılan çarpan yerleştirmeye olduğu gibi gider: ölçek sonradan
  değişince yerleştirme kendiliğinden küçülmez (yerleştirmenin ölçekli olması veri modelinde yok).

## Karar

- Blok ekle'de **Boyut (Z): gerçek boy | kâğıtta (1:N)**: kâğıtta seçiliyken Ölçek ve Y ölçeği çizim ölçeğiyle (N)
  çarpılarak önizlenir ve `cad.blocks.insert`'e yazılır; ayar oturum boyunca kalır.
- Donatının ön boşluk satırı (“Ön boşluk …”, “Önde … engel yok”) yalnız Mimari projesinde görünür.
- **Yapılmayan (G30-39'un kalanı):** iki noktayla ölçek, ölçek değişince küçülen ölçekli yerleştirme (yerleştirmenin
  veri modeline alan ve .kcad'e adlı uzantı ister) ve kitaplığın modüle göre süzülmesi (Harita'nın direk, ağaç, rögar,
  nirengi gibi işaretlerinin blokları kaynağıyla hazırlanmadan süzülecek içerik yok).

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Boyut: gerçek boy / kâğıtta | var | var | var | yok (Blok ekle CAD'indir) |
| Ön boşluk satırı | var | yok (oda donatısının denetimi) | yok | yok |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.blocks.insert`'in `scale`'i aynı çarpanı alır; araç yalnız hesaplar. |

## Doğrulama

- `kentos-interaction` `block_library::boyut_kagitta_scales_the_block_by_the_drawing_scale`; program izleri Boyut ile
  (`block-insert`, `block-define`, `block-insert-file`, `usage-blocks`, `template-tools`); masaüstü ve Mimari paketinin
  bütün sınamaları.
