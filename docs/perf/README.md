# Performans ölçümleri

Ölçümler betikle alınır ve buraya yazılır; elle sayı girilmez. Hedefler [ADR 0005](../adr/0005-performance-acceptance-targets.md)'tedir. ADR **taslaktır ve kullanıcı onayı bekler**; aşağıdaki karşılaştırmalar bu yüzden yalnızca kayıttır, kabul kararı değildir.

```bash
KENTOS_PERF_LABEL=after KENTOS_PERF_OUT=docs/perf \
  cargo test --release -p kentos-desktop perf::kcad -- --ignored --nocapture --test-threads=1   # KCAD v2 kaydet/aç, 1–200 000 parsel × 3 koşu
EXPRESSION_PERF_OUT=$PWD/docs/perf EXPRESSION_PERF_LABEL=yeni \
  cargo test --release -p kentos-expression --test perf -- --ignored --nocapture   # ifade motoru native: eski ve yeni, 10⁵ ve 10⁶ nesne
```

Ölçüm sırasında makinede başka ağır süreç (Vite, e2e, cargo) çalışmaz.

Web uygulamasının ve bulutun ölçümleri (açılış, paket boyu, tarayıcıda etkileşim) o parçalarla birlikte kaldırıldı; son
hâlleri `git show d52e280d4:docs/perf/<dosya>` ile okunur. Aşağıdaki tablolarda kalan “Web” sütunları tarihtir.

## IFC model eşlemesi, 100 daire (2026-11-18, `13b25c654` + dilim → ADR 8115)

- **Kaynak:** [ifc-model-2026-11-18.md](ifc-model-2026-11-18.md). Karar [ADR 8115](../adr/8115-model-mapping-off-the-window-thread.md)'tir.
- Model eşlemesi 100 dairede 3 077 → 216 ms, 20 dairede 85 → 32 ms (release, M5): emsal ölçümü her mahali kattaki bütün
  mahallerle değil, yalnız kutusu değen komşularıyla keser; alanlar aynı.
- Denetim ve kalite formu çizimin okuma kopyasıyla (0,08 ms) çalışır; eşleme pencerenin iş parçacığında değil.

## Masaüstünde büyük karma 2B çizim (2026-11-06, `e6145d28c` + dilim → ADR 1062)

- **Kaynak:** [large-desktop-2026-11-06.md](large-desktop-2026-11-06.md) (ham veri `large-desktop-{once,sonra}-2026-11-05.json`),
  kararlılık `stability-desktop-{once,sonra}-2026-11-05.json`. Karar [ADR 1062](../adr/1062-large-2d-drawing-fluency-and-stability.md)'dir.
- **Ortam:** Apple M5 (10 çekirdek), 32 GB, macOS 26.6.2, GPU Apple M5 (Metal), rustc 1.96.0, `--release` (lto thin),
  pencere 1440×900, 4× örnekleme. Veri: `perf::mixed`, tohum 19 (çizgi, yazı, daire/yay, üç kat iç içe blok, yoğun
  tarama, ölçü, uzun çizgi), 10⁴/10⁵/10⁶ nesne.
- Hedefte: yakın görünüm (1:200) kareleri, yazı girişi (en kötü yankı ≤ 16,3 ms), iptal (Esc karesi ≤ 5,1 ms, iş
  parçacığı ≤ 1,7 ms'de durur), tek düzenleme (1 000 000 nesnede 1/1470 parça, ~21 ms MİB).
- Tutmayan: uzak görünümde kaydırma/tekerlek GPU'su (10⁵: ~0,22 s, 10⁶: ~1,8 s; payın çoğu blokların 72 kirişli
  daireleri), uzak tekerlekte MİB p95 ~35 ms, açılışın ilk karesi (10⁶: 2,5 s MİB), hepsini seç (10⁶: 2,3 s).
- Düzeltilen: uzak görünümde kaydırma yazıları değiştiriyordu (10⁴'te 22 318 görünür piksel → 0); uzak kaydırmada
  MİB p95 10⁶'da 20,0 → 12,3 ms, bütçeyi aşan kare 11 → 0.

## Masaüstünde büyük seçim (2026-09-28, `5b2c6a7` → ADR 0123)

- **Kaynak:** önce [frame-desktop-parts-2026-09-28.md](frame-desktop-parts-2026-09-28.md), sonra [frame-desktop-select-2026-09-28.md](frame-desktop-select-2026-09-28.md). Karar [ADR 0123](../adr/0123-desktop-large-selection.md)'tedir.
- Hepsini seç, arayüz iş parçacığı p50: 50 000 parselde 137,7 → 92,4 ms; 100 000 parselde 241,9 → 171,1 ms. Büyük seçimin vurgusu çekirdeklerde kurulur; katmanın görünürlüğü ve kilidi katman başına bir kez aranır.
- Yeni durum: çizimi açma (ilk kare), 100 000 parselde 105 ms (depo 63, stilli katmanlar 41).

## Masaüstünde büyük stilli katmanın parçaları (2026-09-28, `6cbc2ef` → ADR 0121)

- **Kaynak:** önce [frame-desktop-after-2026-09-28.md](frame-desktop-after-2026-09-28.md), sonra [frame-desktop-parts-2026-09-28.md](frame-desktop-parts-2026-09-28.md). Karar [ADR 0121](../adr/0121-desktop-layer-parts.md)'dedir.
- **Ortam:** aşağıdaki ölçümle aynı.

| p50 | 50 000 parsel | 100 000 parsel |
|---|---|---|
| Bir nesneyi silme, arayüz iş parçacığı | 74,5 → 15,3 ms | 120,6 → 7,6 ms |
| Geri al ve yinele, arayüz iş parçacığı | 59,9 → 13,4 ms | 114,5 → 12,8 ms |
| 1:1000'de kaydırma, GPU (geri okumayla) | 18,7 → 11,4 ms | 29,3 → 13,5 ms |

- 8192 ve daha çok nesneli katman, belgedeki yerlerine göre 4096'lık parçalarda kurulur. Düzenleme yalnız kendi parçasını yeniden kurar ve yükler.
- Görünmeyen parça çizilmez.
- Partiler bütün katmanın sırasıyla çizilir: GPU aynı sayıları aynı sırayla alır.

## Masaüstünün karesi büyük çizimde (2026-09-28, `1b72b1e` → ADR 0120)

- **Kaynak:** [frame-desktop-before-2026-09-28.md](frame-desktop-before-2026-09-28.md), [frame-desktop-after-2026-09-28.md](frame-desktop-after-2026-09-28.md) (ham veri `.json`). Karar [ADR 0120](../adr/0120-desktop-frame-cost.md)'dedir.
- **Ortam:** i5-11300H, Iris Xe, 15 GB, Ubuntu 26.04.1; `--release`; pencere 1440×900, 4× örnekleme (varsayılan). Arayüz pencere açmadan Iced'in çalışma zamanının sırasıyla sürülür (`apps/desktop/src/perf/frame.rs`); GPU sütunu resmin geri okunmasını da içerir (boş çizimde ≈13 ms, pencerede yoktur).
- **Çizim:** parsel başına 20 köşeli alan, etiketli, tek katman; bütünü pencerede.

| 100 000 parsel, p50 | Arayüz iş parçacığı, önce → sonra | GPU, önce → sonra |
|---|---|---|
| İmleç çizimin üstünde | 5,64 → 0,52 ms | 173,8 → 12,4 ms |
| İmleç, hepsi seçili | 63,18 → 1,14 ms | 320,8 → 12,1 ms |
| Orta tuşla kaydırma | 6,16 → 5,87 ms | 169,5 → 172,5 ms |
| Bir nesneyi silme | 111,1 → 120,6 ms | 195,5 → 193,1 ms |

- Iced her olayda bütün pencereyi çizer. Önceden çizim alanı her karede bütün sahneyi yeniden çiziyordu; şimdi resmini tutar, üzerine gelme vurgusu üstüne çizilir. İmleç karesi çizimin boyutundan bağımsız oldu.
- Yazıların sorgusu ve çok nesneli Öznitelikler de artık her karede yeniden bulunmuyor.
- Kalanlar: kaydırmada GPU (stilli katmanın parçaları bütün katmanı kapsar), tek nesnenin düzenlenmesinde bütün stilli katmanın yeniden kurulması ve hepsini seçmek (TODOS.md PERF-08).

## İfade motoru: tipli alanlar ve şekillerden geometri (2026-09-27, `cdbb36f`)

- **Kaynak:** [expression-native-tipli-2026-09-27.md](expression-native-tipli-2026-09-27.md), expression-web-tipli-2026-09-27.md. Karar [ADR 0100](../adr/0100-expression-engine.md) §3'tedir.
- **Ortam:** öncekilerle aynı makine ve ayarlar.
- **Native:**
  - `Kat` bir kez sayı sütunu (kullanıcı alanı), bir kez metin özniteliğidir.
  - `$alan` bir kez şekillerden okunur, alan hesabı dahil (`geometry::Shapes`). Bir kez de deponun ölçü kaydıyla hesaplanır, kaydın hesabı ve tablo dahil (web'in bugünkü yolu).
  - Nesneler 10 × 10 … 13 × 13 m karelerdir.
- **Web:** kareler geometri deposundadır. “Depoda”: ifade deponun içinde değerlendirilir (`CoreStore.evaluateExpression`). “Ölçü kaydıyla”: deponun `measures` yanıtı alınır ve `exprEvaluate`'e verilir; iki kopya dahildir. Depoya JSON'la konduğu için 10⁵ nesnede ölçüldü.

| p50 | Native, 10⁶ nesne | Web, 10⁵ nesne |
|---|---|---|
| `Kat * 2 + 1`: sayı alanı / metin özniteliği | 4,3 / 22,2 ms (5,2×) | — |
| `$alan > 500`: şekillerden / ölçü kaydıyla | 16,8 / 62,8 ms (3,7×) | 19,2 / 28,1 ms (1,5×) |
| `yuvarla($alan, 2)`: şekillerden / ölçü kaydıyla | 21,0 / 66,5 ms (3,2×) | 17,3 / 24,9 ms (1,4×) |
| `$merkez_y` (yalnız şekillerden) | 29,1 ms | 19,8 ms |
| `$genişlik * $yükseklik` (yalnız şekillerden) | 29,6 ms | 21,7 ms |

- **Tipli sayı alanı:** nesne başına 4 ns. Eski motorun metinden okuduğu aynı ifade 57 ms'ydi (13×).
- **Web'de kalan süre sayfadadır:** kimliklerin dizisi, tablonun kurulması (alan okunmasa da nesne başına bir tur) ve değerlerin okunması. Depoda nesnenin kimlikle bulunması da buna eklenir.

## İfade motoru: sütun motoru (2026-09-27, `23cc8f7` → `4d2060a`)

- **Kaynak:** [expression-native-yeni-2026-09-27.md](expression-native-yeni-2026-09-27.md), expression-web-yeni-2026-09-27.md; taban aşağıda. Karar [ADR 0100](../adr/0100-expression-engine.md) §2'dedir.
- **Ortam:** tabanla aynı makine ve ayarlar.
- **Native:** eski ağaç değerlendiricisi (`tests/reference`, 23cc8f7'nin kodu) ve sütun motoru aynı koşuda, sırayla ölçüldü. İkisi aynı tabloda aynı sütunu verir.
- **Web:** eski satırı taban dosyasından, yeni satırı `4d2060a`'nın WASM paketinden. Web süresi tabloyu kurmayı, 48 MB'lık ölçü yanıtının WASM'a kopyalanmasını ve değerlerin okunmasını da kapsar. Geometri değerlerinin sınırdan geçmemesi dilim 3'ün işidir.

| 10⁶ nesne, p50 | Native eski → yeni | Web eski → yeni |
|---|---|---|
| `Nitelik = 'Arsa' ve $alan > 500` | 72,4 → 15,1 ms (4,8×) | 169,5 → 84,5 ms (2,0×) |
| `'P' \|\| doldur($sıra, 5)` | 111,3 → 74,3 ms (1,5×) | 179,7 → 135,3 ms (1,3×) |
| `metin($alan, 2) \|\| ' m²'` | 112,7 → 85,4 ms (1,3×) | 196,2 → 179,3 ms (1,1×) |
| `yuvarla($alan, 2)` | 55,5 → 9,9 ms (5,6×) | 71,5 → 31,4 ms (2,3×) |
| `$alan / 10000 > 0.05 ve $uzunluk < 400` | 73,5 → 10,6 ms (7,0×) | 116,7 → 39,5 ms (3,0×) |
| `Parsel * 2 + 1` | 62,8 → 33,2 ms (1,9×) | 176,8 → 151,3 ms (1,2×) |

- **Tek nesne** (`Expr::evaluate`, stil motorunun yolu, 10⁵ nesne): eskiyle aynı ya da hızlı (1,0–1,4×). Eskinin girişi de başka bir crate'ten çağrılır gibi satır içine alınmadan ölçülür.
- **Neden kat farkları:**
  - Sayı ve koşullarda iş sütun döngüsündedir.
  - Metin üreten ifadelerde süre metnin kendisidir: sayıdan metne, kopyalar, UTF-16 uzunlukları.
  - `Parsel * 2 + 1` her nesnede bir metni sayıya okur. Tipli sayı alanı (dilim 3) bunu kaldırır.

## İfade motoru: bugünkü motorun tabanı (2026-09-27, `23cc8f7`)

- **Kaynak:** [expression-native-eski-2026-09-27.md](expression-native-eski-2026-09-27.md), expression-web-eski-2026-09-27.md. Karar [ADR 0100](../adr/0100-expression-engine.md)'dedir; bu, ağaç değerlendiricisinin taşımadan sonraki ölçümüdür, sütunla değerlendiren motor aynı betiklerle ölçülecek.
- **Ortam:** i5-11300H, 15 GB, Ubuntu 26.04.1; native `--release`, web Node 24 ve `--profile wasm`. Native 20, web 10 koşu; p50.
- **Veri:** Parsel 1…n, Nitelik (her üçüncüsü Tarla), 0…1000 m² alan. Native süre yalnız değerlendirmedir; web süresi tabloyu kurmayı ve değerleri okumayı da kapsar.

| 10⁶ nesne, p50 | Native | Web (WASM yolu) |
|---|---|---|
| `Nitelik = 'Arsa' ve $alan > 500` | 76,8 ms | 169,5 ms |
| `'P' \|\| doldur($sıra, 5)` | 114,6 ms | 179,7 ms |
| `metin($alan, 2) \|\| ' m²'` | 109,1 ms | 196,2 ms |
| `yuvarla($alan, 2)` | 55,4 ms | 71,5 ms |
| `$alan / 10000 > 0.05 ve $uzunluk < 400` | 73,0 ms | 116,7 ms |
| `Parsel * 2 + 1` | 57,7 ms | 176,8 ms |

## KCAD v2 kaydet ve aç: tipli işçi sınırı, aşamalı açılış (2026-09-26, `82dcbb9` → `35caac8`)

- **Kaynak:** önce kcad-web-before-2026-09-26.md, [kcad-desktop-before-2026-09-26.md](kcad-desktop-before-2026-09-26.md); sonra kcad-web-after-2026-09-26.md, [kcad-desktop-after-2026-09-26.md](kcad-desktop-after-2026-09-26.md) (ham veri `.json`). Kararlar [ADR 0030](../adr/0030-kcad-v2-performance-and-recovery.md)'dadır.
- **Ortam:** i5-11300H, 15 GB, Ubuntu 26.04.1; Chrome 154 başsız, WebGL2 (ANGLE, Iris Xe), Vite geliştirme sunucusu, biçim modülü `--profile wasm`; masaüstü `--release`, her işlem kendi sürecinde. 3 koşunun ortancası.
- **Çizim:** parsel başına 20 köşeli alan, üç öznitelik ve etiket (`crates/shared/kcad/tests/measure.rs` ile aynı).

| 200 000 parsel, 96,6 MB | Önce | Sonra |
|---|---|---|
| Web Kaydet / en uzun donma / bellek artışı | 14 417 ms / 1 227 ms / 2 192 MB | 2 168 ms / 361 ms / 663 MB |
| Web Aç, çizim ekranda / en uzun donma / bellek artışı | 10 878 ms / 3 263 ms / 1 684 MB | 3 704 ms / 716 ms / 850 MB |
| Masaüstü kaydın arayüzdeki payı / yazma / bellek artışı | 176 ms / 1 418 ms / 641 MB | 18 ms / 1 049 ms / 637 MB |
| Masaüstü açma / bellek artışı | 635 ms / 448 MB | 627 ms / 367 MB |

- 100 000 parselde (48,3 MB) web Kaydet 6 436 → 1 094 ms, Aç (çizim ekranda) 4 721 → 1 781 ms. Açıştaki en uzun donma artık çizicinin ilk karesidir; masaüstünde ilk karenin sahnesi değişmedi (212 → 220 ms).
