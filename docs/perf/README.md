# Performans ölçümleri

Ölçümler betikle alınır ve buraya yazılır; elle sayı girilmez. Hedefler [ADR 0005](../adr/performans.md)'tedir. ADR **taslaktır ve kullanıcı onayı bekler**; aşağıdaki karşılaştırmalar bu yüzden yalnızca kayıttır, kabul kararı değildir.

```bash
KENTOS_PERF_LABEL=after KENTOS_PERF_OUT=docs/perf \
  cargo test --release -p kentos-desktop perf::files_saved -- --ignored --nocapture --test-threads=1   # DWG kaydet/aç, 1–200 000 parsel × 3 koşu
```

Ölçüm sırasında makinede başka ağır süreç çalışmaz.

## IFC model eşlemesi, 100 daire (2026-11-18, `13b25c654` + dilim → ADR 8115)

- **Kaynak:** [ifc-model-2026-11-18.md](ifc-model-2026-11-18.md). Karar [ADR 8115](../adr/mimari-3b-ifc.md)'tir.
- Model eşlemesi 100 dairede 3 077 → 216 ms, 20 dairede 85 → 32 ms (release, M5): emsal ölçümü her mahali kattaki bütün
  mahallerle değil, yalnız kutusu değen komşularıyla keser; alanlar aynı.
- Denetim ve kalite formu çizimin okuma kopyasıyla (0,08 ms) çalışır; eşleme pencerenin iş parçacığında değil.

## Masaüstünde büyük karma 2B çizim (2026-11-06, `e6145d28c` + dilim → ADR 1062)

- **Kaynak:** [large-desktop-2026-11-06.md](large-desktop-2026-11-06.md) (ham veri `large-desktop-{once,sonra}-2026-11-05.json`),
  kararlılık `stability-desktop-{once,sonra}-2026-11-05.json`. Karar [ADR 1062](../adr/render.md)'dir.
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

- **Kaynak:** önce [frame-desktop-parts-2026-09-28.md](frame-desktop-parts-2026-09-28.md), sonra [frame-desktop-select-2026-09-28.md](frame-desktop-select-2026-09-28.md). Karar [ADR 0123](../adr/render.md)'tedir.
- Hepsini seç, arayüz iş parçacığı p50: 50 000 parselde 137,7 → 92,4 ms; 100 000 parselde 241,9 → 171,1 ms. Büyük seçimin vurgusu çekirdeklerde kurulur; katmanın görünürlüğü ve kilidi katman başına bir kez aranır.
- Yeni durum: çizimi açma (ilk kare), 100 000 parselde 105 ms (depo 63, stilli katmanlar 41).

## Masaüstünde büyük stilli katmanın parçaları (2026-09-28, `6cbc2ef` → ADR 0121)

- **Kaynak:** önce [frame-desktop-after-2026-09-28.md](frame-desktop-after-2026-09-28.md), sonra [frame-desktop-parts-2026-09-28.md](frame-desktop-parts-2026-09-28.md). Karar [ADR 0121](../adr/render.md)'dedir.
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

- **Kaynak:** [frame-desktop-before-2026-09-28.md](frame-desktop-before-2026-09-28.md), [frame-desktop-after-2026-09-28.md](frame-desktop-after-2026-09-28.md) (ham veri `.json`). Karar [ADR 0120](../adr/render.md)'dedir.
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
