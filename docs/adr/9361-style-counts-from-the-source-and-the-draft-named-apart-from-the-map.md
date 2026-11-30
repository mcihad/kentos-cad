# ADR 9361: Katman stilinde kaynak sayıları her açılışta, sayılmamış sıfır yok; taslak ile harita ayrı adlarla

- **Durum:** kabul edildi (2026-11-30). Kaynak: CBS kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`,
  G30-06 P2, G30-07 P3; üçüncü turun Stil editörü · Vazgeç önerisi).
- **İlgili:** [ADR 9110](9110-classes-from-the-source.md) §1 (veri katmanının değerleri kaynaktan),
  [ADR 9357](9357-labels-and-layer-style-windows-second-round.md), DESIGN.md §7.9.1 (kapanış sorusu).

## Bağlam

- **G30-06:** kaydedilmiş kategorili stil, Katman özellikleri › Stil › Stil ayarlarını aç ile açılınca Nesne sütunu
  `0 / 0 / 0` gösteriyordu; Değerlerden sınıfla gerçek `1 / 2 / 0`'ı veriyordu. Neden: pencere yalnız katman menüsünden
  (`Event::Open`) açılınca kaynak sayımı başlıyordu; Katman özellikleri ve `style.layerStyle` komutu pencereyi sayımsız
  açıyordu. Sayım yokken de sütun 0 yazıyordu: hesaplanıyor, sayılamadı ve gerçek sıfır ayrılmıyordu.
- **G30-07:** sembol penceresinin “Uygula”sı sembolü stil taslağına alıyor, ana pencerenin “Uygula”sı haritaya
  yazıyordu. İlk bildirim “Sembol katman stiline uygulandı” derken ana pencere “Değişiklikler henüz uygulanmadı”
  diyordu. Harita, uygulamadan sonra modal pencerenin arkasında kalıyordu.
- **Üçüncü tur:** kapanış sorusunun ortadaki “Vazgeç”i düzenlemeye dönüyor, altbilginin “Vazgeç”i pencereyi kapatıyordu.

## Araştırma

- **QGIS, Katman Stili paneli:** stil yan panelde düzenlenir, harita açık kalır; “Canlı güncelleme” açıkken her
  değişiklik haritaya hemen geçer, kapalıyken “Uygula” ile
  ([Layer Styling Panel](https://docs.qgis.org/latest/en/docs/user_manual/introduction/general_tools.html#layer-styling-panel)).
- **QGIS, kategorili sembolleştirme:** “Sınıflandır” sayıları katmandan sayar; sayılar sınıfları değiştirmeden
  “Sayıları göster” ile yenilenir
  ([Categorized renderer](https://docs.qgis.org/latest/en/docs/user_manual/working_with_vector/vector_properties.html#categorized-renderer)).
- **KentOS kararı:** sayım pencerenin açılışının parçasıdır (hangi yoldan açılırsa); sayılmamış değer sayı gibi
  gösterilmez. Taslak ile harita eylemleri ayrı adlarla anılır; harita, pencereyi bir çubuğa indirerek görülür
  (stil uygulaması komutla, geri alınabilir yazılır; canlı güncelleme her değişikliği geri alma adımı yapacağı için
  seçilmedi).

## Karar

### 1. Sayılar (G30-06)

- **Her açılış sayar:** `App::open_layer_style_counted` pencereyi açar ve veri katmanının sınıf alanını kaynaktan
  okur. Katman menüsü, Katman özellikleri ve `style.layerStyle` hep bundan geçer.
- **Sayılmamış:** veri katmanında kaynağın bu alan için sayısı yoksa Nesne hücresi sayı yerine şunu yazar:
  `…` okunuyor, `?` okunamadı, `—` sorulmadı (ifade, tablo alanı değil). Kategorisiz kalanların uyarısı sayı gelene
  kadar çıkmaz.
- **Satır:** sınıfların altında “Nesne sayıları kaynaktan hesaplanıyor…”, “… sayılamadı: <neden>”, “… sayıldı.” ve
  **Sayıları yenile** (kaynak yeniden okunur; sınıflar, elle verilen adlar ve semboller değişmez).

### 2. Taslak ve harita (G30-07)

- **Sembol penceresi:** katman stilinin yuvası için açılınca kaydetme düğmesi **Sembolü kullan**; kapanış sorusu
  “Kullanılmamış değişiklikler … stil taslağına alınmamış …”. Bildirim “Sembol stil taslağına alındı · Haritaya geçmesi
  için Katman stili penceresinde Haritaya uygula ya da Tamam'a basın.” (projeye ya da haritaya yazıldığını söylemez).
- **Katman stili:** **Haritaya uygula** (taslağı yazar, pencere açık kalır), durum “Taslak haritaya uygulanmadı:
  Haritaya uygula ya da Tamam.”.
- **Haritaya bak:** pencere çizim alanının altında bir çubuğa iner (“Katman stili: <katman> · taslak haritaya
  uygulanmadı”, Pencereye dön, Haritaya uygula, Tamam); taslak korunur, harita görünür.
- **Kapanış sorusu:** ortadaki düğme **Düzenlemeye dön**.
- İz (trace) adları: “Haritaya uygula” (eski “Uygula” da), “Haritaya bak”, “Pencereye dön”.

### 3. Modüller

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Kaynak sayımı, sayılmamış sözü, Sayıları yenile | yok: veri katmanı CBS'nindir (CAD'de katman verisi çizimdedir, sayım çizimden) | yok: aynı | yok: aynı | var |
| Sembolü kullan, Haritaya uygula, Haritaya bak, Düzenlemeye dön | var: Katman stili her modülde | var | var | var |

### 4. Kanallar

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var (değişmedi) | Stilin yazılması `cad.layers.style` komutudur; bu karar pencerenin sözünü ve açılışını değiştirir. |
| Eklenti | var (değişmedi) | Aynı komut. |

## Doğrulama

- `source_values_tests::opened_from_layer_properties_the_counts_are_the_sources_and_never_a_false_naught`: stil
  uygulanır, kapanır, Katman özellikleri › Stil ayarlarını aç ile açılır: okuma hemen başlar, sütun “…”; sonra
  `2 / 2 / 0`; Sayıları yenile adları ve sembolleri korur; başarısız okuma “?” ve nedenini söyler.
- `layer_style::tests::the_draft_and_the_map_are_named_apart_and_the_map_is_seen_from_a_bar`.
- Resimler `screens_9361` (`.run/gui-evidence/kullanim-9361/`).
