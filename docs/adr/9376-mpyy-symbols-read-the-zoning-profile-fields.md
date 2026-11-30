# ADR 9376: MPYY yapı düzeni sembolleri imar planı profilinin alan adlarını okur

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-42
  P2).
- **İlgili:** imar planı profili (`catalog/v1/profiles/imar-plani.json`, karar alanı), sistem kitaplığı
  (`crates/native/style/assets/system-library.kstil`, MPYY › … › Yapı düzeni ve yoğunlukları).

## Bağlam

Kitaplığın Kat adedi, Ayrık/Bitişik/Blok düzen, Emsal, Bina yüksekliği, Ön ve Yan bahçe mesafesi sembolleri `[Düzen]`,
`[Kat]`, `[Ön bahçe]`, `[Yan bahçe]`, `[Emsal]` ve `[Yençok]` alanlarını okuyordu; profilin karar alanının karşılıkları
`Nizam`, `KatAdedi`, `OnCekme`, `YanCekme`, `KAKS` ve `Hmax`. Profile bağlı bir karar alanına verilen sembol “…  -n”,
“…m” yer tutucularıyla çiziliyordu.

## Karar

- **Tek tablo profildir:** semboller profilin alan adlarını okur (`[Nizam]`, `[KatAdedi]`, `[OnCekme]`, `[YanCekme]`,
  `[TAKS]`, `[KAKS]`, `[Hmax]`); takma adlar (Yapı nizamı, Kat adedi) eşleşme sayılmaz. Emsal sembolü ve KAKS/Emsal
  sembolü `[KAKS]`'ı okur (profilde emsal KAKS'tır). Nizam'ın kodları (A, İ, B, BL) sembolün “A-4” yazımına uyar.
- Kitaplık penceresinin önizleme değerleri (`preview::SAMPLE_ATTRS`) aynı adlarla.
- Bağın sınaması `crates/native/style/tests/all/mpyy_profile.rs`'tedir: bu sembollerin okuduğu her alan profilin bir
  alanıdır. `fixtures/style/v1/cases.json` derleyicinin rastgele durumlarıdır, kitaplığı okumaz; bağ orada değil
  kitaplıkla profili birlikte okuyan bu sınamada tutulur.
- Kitaplıkta arka bahçe mesafesi sembolü yoktur; profilin `ArkaCekme`'si sembolsüz kalır (gösterimi kaynağından
  alınmadan sembol eklenmez).

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| MPYY sembollerinin profil alanlarını okuması | yok (imar planı profili yok) | var | yok | var (imar planı profili) |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | Sembol stil kitaplığındadır; her kanal aynı kitaplıkla çizer. |

## Doğrulama

- `kentos-native-style` `mpyy_profile::mpyy_building_symbols_read_the_profile_s_field_names`; masaüstü ve Harita
  paketinin bütün sınamaları.
