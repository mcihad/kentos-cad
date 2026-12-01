# ADR 9386: Harita işaretlerinin blok kitaplığı ve modüle göre Kitaplık

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-39
  P2'nin son parçası).
- **İlgili:**
  - [ADR 9375](9375-block-insert-paper-size-and-clearance-in-architecture.md): Boyut kâğıtta.
  - [ADR 9385](9385-annotative-block-inserts.md): Ölçekli.
  - [ADR 9120](9120-bohhbuy-sign-library.md): BÖHHBÜY stil kitaplığı.
  - [ADR 0318](0318-dynamic-blocks-and-library.md) §4: KentOS'un blok kitaplıkları.
  - CLAUDE.md §25 kural 2: her yüzey modül modül yerleşir.

## Bağlam

Harita projesinde Ekle › Kitaplık yalnız “KentOS temel blokları”nı gösteriyordu: masa, sandalye, yatak gibi mobilya ve
donatı. Haritanın işaretleri yoktu: direk, ağaç, rögar, yangın musluğu, poligon ve nirengi noktası, sınır taşı.
İnceleme iki şey istiyordu:

- kitaplık modüle göre süzülsün: Harita'da harita işaretleri, Mimari'de mobilya ve donatı;
- 1:1000 Harita projesinde kâğıtta 4 mm'lik bir direk tek seçimle 4 m konsun, ölçek 1:500'e çevrilince 2 m'ye insin.

## Araştırma

- **İşaretlerin ölçüsü:** Büyük Ölçekli Harita ve Harita Bilgileri Üretim Yönetmeliği Ek-3 (RG 26.06.2018/30460 Mük.)
  her işaretin 1/500–1/2000 çizimini kâğıt milimetresiyle verir. KentOS'un BÖHHBÜY stil kitaplığı bu ölçüleri işaret
  işaret Resmî Gazete'nin taramalarından okumuştu (`scripts/style/bohhbuy_library.py`, ADR 9120). Bloklar aynı ölçülerden
  çizildi; yeni değer uydurulmadı.
  - Ölçüsü yazılmamış birkaç değer stil kitaplığında çizimden ölçülmüştü. Bunlar aynen alındı: vana sapı, nivelman
    noktasının iç dairesi (1,6 mm), numaranın ve kotun yeri.
- **İnceleme listesinin Ek-3 karşılıkları:**
  - direk: 2001 Telefon direği, 2002 Elektrik direği, 2003 Cadde ve sokak lambası, 2030 Bayrak direği, 0825 Pilon;
  - rögar: 2027 Rögar kapağı, 0621 Havalandırma bacası;
  - yangın musluğu: 2036 Yangın vanası; ayrıca 0827 Vana;
  - ağaç: 1424 Tek ağaç, 1422 Büyük münferit ağaç (iğne yapraklı);
  - kontrol noktaları: 2401–2405, numarası ve kotuyla (2601–2605: numara 2 mm, kot 1,5 mm);
  - sınır taşı: 2022 Hudut taşı (devlet); ayrıca 2035 Km taşı.
- **Ek-3'te karşılığı olmayanlar:**
  - Parselin köşe taşının işareti yoktur. Köşe noktası balastrodur, Harita'nın nokta stili olarak durur (ADR 9315).
  - Kuzey oku ve antet dışındaki pafta işaretlerinin (kareaj artısı gibi) ölçüsü bulunan kaynaklarda yazmıyor. Bu
    dilimde çizilmedi.
- **Ortak CAD alışkanlığı:** kâğıt ölçüsünde çizilen sembol bloğu çizim ölçeğiyle büyütülerek yerleştirilir;
  açıklama ölçeğine bağlı olanı ölçek değişince kâğıttaki boyunu korur.

## Karar

1. **Kitaplık:** `catalog/v1/blocks/kentos-harita.kblok`, 18 blok. Betiği `scripts/blocks/map_library.py` (`--check`).
   - Her blok kâğıttaki boyunda, metre birimindedir (2 mm = 0,002). Kalemleri işaretin kendi kalınlığıdır (0,2, 0,16,
     0,4 mm). Dolu nokta, yarıçapı kalınlığında iki yarım daireden kapalı çoklu çizgidir.
   - Kategoriler: Harita › Direkler, Altyapı, Bitki örtüsü, Kontrol noktaları, Sınır ve yol taşları.
   - Etiketler aramaya girer: “hidrant”, “yangın musluğu”, “menhol”, “sınır taşı”.
   - Kontrol noktalarının NO (2 mm) ve KOT (1,5 mm) öznitelikleri vardır. Vananın CİNS özniteliği (1,6 mm) altındadır.
   - Kimlikleri `0192f5b1-0000-7000-8000-<Ek-3 numarası>` biçimindedir.
2. **KentOS'un kitaplıkları:** `BUILTIN_LIBRARIES`'e `kentos-harita` eklendi (`blocks_library::MAP_SIGNS`).
   `cad.blocks.edit import`'un `name`'i onu da alır; alanın belgesi üç adı sayar.
3. **Modüle göre Kitaplık** (§25 kural 2): modül profiline `block_libraries` eklendi. Kitaplık bu sırayla listeler;
   `block.library` ilkini açar.
4. **Yerleştirme:** harita işaretinden bir blok seçilince yalnız o tanım çizime alınır. Blok ekle **Boyut kâğıtta** ve
   **Ölçekli** açık başlar: 1:1000'de çarpan 1000'dir, çizim ölçeği 1:500 olunca 500. Listede işaretin çizim
   ölçeğindeki boyu yazar: “1 × 6 m (1:1000)”.

| İş | Mimari | Harita | Yol | CBS | Proje yokken |
|---|---|---|---|---|---|
| KentOS temel blokları (mobilya, donatı) | var | yok: harita işareti değil | yok | yok | var |
| KentOS harita işaretleri | yok: plan donatısı değil, Mimari'nin paftası kendi işaretlerini çizer | var | var: güzergâh ölçmesinin direk, rögar, km taşı işaretleri | yok: Kitaplık ve Blok ekle CAD'indir, CBS noktayı sembolle çizer | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var | `cad.blocks.edit` `{operation: import, name: kentos-harita}` kitaplığı alır; `cad.blocks.insert` işareti `scale` = çizim ölçeği ve `annotative: true` ile koyar |
| Eklenti | var | aynı iki komut `run`/`call` ile |

## Sınırlar

- İşaretlerin kâğıt rengi dolgusu (çizginin altını örten beyaz) blokta yoktur. Stil kitaplığının işareti onu çizer, blok
  yalnız çizgileri çizer.
- Ek-3'ün 277 işaretinin hepsi blok değildir. İnceleme listesindekiler ve yakın akrabaları alındı. Öbürleri stil
  kitaplığında nokta sembolü olarak durur (Sembol yerleştir, ADR 9377).
- Pafta işaretleri (kareaj artısı ve benzerleri) kaynak bulunana kadar yoktur.

## Doğrulama

- `scripts/blocks/map_library.py --check`: dosya betikle aynı. Her işaret 1 cm'nin içinde; kimlikler tek.
- `cad.blocks.edit` ortak durumları (betikle, KentOS kodu olmadan): `name: kentos-harita` 18 bloğu kimlikleriyle alır.
  Bilinmeyen adın iletisi üç kitaplığı sayar.
- `kentos-desktop` `fixture_library_tests`:
  - `a_map_sign_goes_in_at_its_paper_size_and_follows_the_drawing_scale`: 1:1000'de Elektrik direği yalnız kendi
    tanımıyla alınır, Blok ekle Boyut kâğıtta ve Ölçekli açık başlar, tıklama çarpanı 1000 ve `at` 1000 olan
    yerleştirmeyi yazar. Çizim ölçeği 1:500 olunca çarpan 500 olur. Arama “hidrant” ile Yangın vanası'nı bulur,
    “lavabo” ile bir şey bulmaz.
  - `map_sign_library_screens`: resimler `.run/gui-evidence/kullanim-9386/`.
- `kentos-cad` `module_surface_tests::kitaplik_lists_the_module_s_block_libraries`: her programın listesi ve
  `block.library`'nin açtığı kitaplık. Yüzey matrisinde programla kentos-cad aynı listeyi verir.
