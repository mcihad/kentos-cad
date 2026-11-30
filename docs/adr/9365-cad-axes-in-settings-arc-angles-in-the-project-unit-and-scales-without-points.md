# ADR 9365: Proje ayarları CAD eksenini söyler; Yay ve Elips açıyı proje biriminde alır; ölçeklerde nokta yok

- **Durum:** kabul edildi (2026-11-30). Kaynak: kullanım incelemesi, 30 Kasım 2026, dördüncü tur
  (`gis-eksik-30-11-2026.md`, G30-18 P2, G30-19 P2, G30-20 P3).
- **İlgili:** [ADR 0165](0165-project-types-cad-gis.md) §4 (CAD ve CBS eksenleri), [ADR 0626](0626-units-scale-and-true-size-texts.md)
  §4 (Birim ve ölçek), [ADR 9327](9327-one-scale-and-data-extents.md) (görünüm ölçeğinin sözü), [ADR 9403](9403-numeric-base.md).

## Bağlam

- **G30-18:** Harita (CAD) projesinde Proje ayarları › Birim ve ölçek “Y,X virgülle ayrılır”, “Semt açıları kuzeyden
  saat yönünde ölçülür” diyor, önizlemede “Semt” gösteriyordu; oysa proje `Axes::Cad` ile X doğu, açı doğudan saat
  yönünün tersinedir (durum çubuğu, komut satırı, etiketler).
- **G30-19:** Yay açıyı her zaman derece alıyor (`radians(n)`), istem “(derece, …)” yazıyor, etiket `°` gösteriyordu;
  Grad projesinde `100` bir çeyrek değil 100° yay çiziyordu. Elipsin açıları da öyle.
- **G30-20:** ölçekler binlik ayracı olarak nokta kullanıyordu (`1:2.858`); uzunlukların ondalık ayracı da nokta
  olduğundan “iki virgül sekiz” okunabiliyordu. Yüzeyler ayrıydı: `1:1.000`, `1:1000`.

## Araştırma

- **ISO 80000-1 (Nicelikler ve birimler, sayıların yazımı):** uzun sayılarda rakamlar üçlü gruplara ince boşlukla
  ayrılır; nokta ve virgül ondalık işareti için kullanılır, gruplamada kullanılmaz; dört basamaklıda gruplama
  gerekmez.
- **Gözlem:** aynı ekranda uzunluk ve koordinatlar noktayı ondalık ayracı olarak kullanıyor (`176.224 m`); ölçekte
  aynı işaretin binlik ayracı olması belirsizlik yaratıyor (incelemenin bulgusu).
- **KentOS kararı:** açıklama ve örnek, projenin `Format`'ından (eksen, açı birimi) üretilir; tek hesap kaynağı
  `Format::angle_from_typed`/`Format::angle`'dır. Ölçek tek yazımla: `kentos_num::text::scale_number`.

## Karar

### 1. Proje ayarları (G30-18)

- **Açı birimi açıklaması:** CBS'de “Semt açıları kuzeyden saat yönünde ölçülür.”; CAD'de “Açılar doğudan (X
  ekseninden) saat yönünün tersine ölçülür; sağa yatay çizgi 0°, yukarı 90°.” (Grad'da 0 g, 100 g).
- **Önizleme:** CBS'de “Semt”, CAD'de “Açı” satırı, değer `Format::direction` ile.
- **Bant:** “… komut satırına aynı biçimde yazılabilir (X,Y virgülle ayrılır: X doğu, Y kuzey; göreli @dX,dY).” —
  `pair_label`, `east_label`, `north_label`, `relative_label`'dan.
- Harita için Türk ölçmeciliğinin Y,X sırası ayrı bir proje seçeneği olarak bu kararda eklenmedi (durum çubuğu, komut
  satırı, Öznitelikler ve etiketlerle birlikte değişmesi gerekir); açık iş olarak kalır.

### 2. Yay ve Elips açıları (G30-19)

- Yazılan açı (yay açısı, başlangıçtaki yön; elipsin başlangıç ve bitiş açısı, döndürme) `Format::angle_from_typed` ile
  proje biriminden okunur; Grad projesinde `100` bir çeyrektir.
- İstem birimi söyler (“yay açısını yazın ya da gösterin (g, saat yönünün tersine)”; Elips'te “(büyük eksenden, g)”,
  döndürme “0 ile 99.33 g arası”); önizleme etiketi ve “Yay eklendi” iletisi `Format::angle` ile (“100.0000 g”).
  Derece projesinde davranış aynıdır.

### 3. Ölçek yazımı (G30-20)

- `kentos_num::text::scale_number`: rakamlar arasında nokta yok; 10 000'den başlayarak binler bölünmez boşlukla
  (`1:1000`, `1:2858`, `1:25 000`, `1:1 000 000`).
- Kullananlar: `kentos_project::wizard::scale_text` (durum çubuğu, görünüm ölçeği, ölçek listeleri, Öznitelikler'in
  Görünüm ölçeği), masaüstünün `project::scale_label` (Öznitelikler'in Çizim ölçeği, proje paneli), paftanın ölçek alanı
  (`text_fields`, `ProjectValue::Scale`). Yazılan ölçek eskisi gibi noktalı da okunur.
- Sabitler: `fixtures/shell/v1/ribbon.json` (üreteci `scripts/fixtures/ribbon_cases.py` yeni kuralla) ve
  `fixtures/project/v1/wizard.json` yenilendi; bu bir kural değişikliğidir.

### 4. Modüller ve kanallar

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Ayarların eksen ve açı sözü | var (CAD) | var (CAD) | var (CAD) | var (CBS sözüyle) |
| Yay ve Elips açıları proje biriminde | var | var | var | var (çizim araçları olan yerde) |
| Ölçek yazımı | var | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var (değişmedi) | `cad.curves.construct` radyan alır; birim çevirisi aracın girişindedir. Pafta alanı aynı yazımı döndürür. |
| Eklenti | var (değişmedi) | Aynı. |

## Doğrulama

- `map_drawing_tools_tests::the_arc_reads_its_angle_in_the_projects_unit` (Grad'da 100 → çeyrek yay, “100.0000 g”);
  `kentos_num::text` `a_scale_has_no_point_between_its_digits`; `wizard` `scales_are_written_without_a_point…`;
  `scale_summary`, `screen_scale` beklentileri yeni yazımla.
- Resim `.run/gui-evidence/kullanim-9365/01-birim-ve-olcek-*.png`.

## Açık

- Harita'da Y,X (doğu Y) sırası proje seçeneği olarak yok.
- Etiketleme penceresinin ölçek aralığı sözü (`labelling`) kendi yazımını korur (CBS etiketinin ölçek aralığı).
