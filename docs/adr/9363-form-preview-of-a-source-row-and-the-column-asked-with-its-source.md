# ADR 9363: Form önizlemesi seçili kaynak satırıyla; veri kaynağına sütun ekleme hedefi ve zamanıyla sorulur

- **Durum:** kabul edildi (2026-11-30). Kaynak: CBS kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`,
  G30-11 P2 ve üçüncü turdaki yeniden doğrulaması, G30-12 P3).
- **İlgili:** [ADR 9325](9325-form-design-steps-and-names.md) (adımlar ve roller), [ADR 9318](9318-data-layer-columns.md)
  (Yeni alan veri katmanında sütun ekler), [ADR 0403](0403-form-designer-and-entry-extras.md) §3 (önizleme), [ADR 9159](9159-read-only-row-in-its-form.md).

## Bağlam

- **G30-11:** GeoPackage katmanının satırı tablodan ya da haritadan seçiliyken tasarımcının önizlemesi Boş kayıt
  gösteriyordu; önizleme yalnız çizim nesnesinin seçimini okuyordu, veri katmanının satırını değil. Boş önizleme
  açılınca da “Örnek kayıtla dene” tamamlandı işaretleniyordu. Pencereden kayıt seçmenin yolu yoktu.
- **G30-12:** Yeni alan › Oluştur veri katmanında tabloya sütunu hemen ekliyordu; onay hangi dosyanın değişeceğini ve
  bunun form yayınından önce olduğunu söylemiyordu; sonuç, kaynağın değiştiğini taslağınkinden ayırmıyordu.

## Araştırma

- **QGIS, öznitelik formu:** form tasarımcısı (Drag and Drop Designer) formu katmanın gerçek bir öğesinde açarak dener;
  alan eklemek katmanın veri sağlayıcısına hemen yazar (“Add field” düzenleme oturumunda ya da doğrudan)
  ([Attributes Form](https://docs.qgis.org/latest/en/docs/user_manual/working_with_vector/vector_properties.html#attributes-form-properties)).
- **KentOS kararı:** önizlemenin kaynağı açıkça seçilir (Boş kayıt, Seçili kayıt); seçili kayıt çizim nesnesi de veri
  katmanının satırı da olabilir ve hangisi olduğu söylenir. Kaynağı değiştiren iş, hedefi ve zamanıyla sorulur.

## Karar

### 1. Önizleme kaynağı (G30-11)

- **Önizleme kaynağı:** Boş kayıt · Seçili kayıt; **Kayıt seç…** formun katmanının tablosunu açar, orada (ya da
  haritada) seçilen satır önizlenir.
- **Seçili kayıt:** formun katmanından seçili çizim nesnesi; yoksa veri katmanının tablosunda seçili satır (haritada
  seçmek de aynı seçimdir). Satırın değerleri kaynaktan okunur (`data_selection`), gelince önizleme yenilenir.
  Önizleme `kentos_native_application::forms::preview_row_screen` ile tasarlanan taslağın gövdesiyle kurulur.
- **Söz:** “Örnek kayıt: “parseller” katmanının 2 numaralı kaydı, kaynaktaki değerleriyle.”; formun başı
  “Kaynaktaki kayıt · fid 2 · parseller”. Seçili kayıt yoksa “Seçili kayıt yok: … Kayıt seç…'e basın. Şimdilik boş
  kayıt gösteriliyor.”
- **Roller:** aynı satır Düzenleyen, Veri girişi ve Okuyan rolleriyle gösterilir; kayıt değişince önceki önizlemede
  yazılanlar taşınmaz.
- **Örnek kayıtla dene:** yalnız gerçek kayıt (çizim nesnesi ya da kaynak satırı) önizlenince ya da önizlemeden senaryo
  kaydedilince işaretlenir; boş kayıt saymaz.

### 2. Veri kaynağına sütun (G30-12)

- Veri katmanında Yeni alan başlığı “Yeni alan (veri kaynağının tablosuna sütun)”, düğme **Veri kaynağına sütun
  ekle…** (kendi satırında).
- **Onay:** Kaynak (GeoPackage dosyası ya da veritabanının sunucusu), Tablo, Sütun (ad · tür), Ne zaman (“Şimdi, form
  yayınından önce: onaylayınca kaynağa yazılır.”), boş kalacak satır sayısı ve uyarı: “Form taslağından vazgeçseniz de
  sütun kaynakta kalır …”.
- **Sonuç:** “Sütun kaynakta oluşturuldu · Form alanı taslakta: …” hem iletide hem Yeni alan'ın altında kalır (yeni ad
  yazılınca kalkar).

### 3. Modüller ve kanallar

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Önizleme kaynağı, kaynak satırı, sütun onayı | yok: formlar ve veri katmanları CBS'nindir | yok: aynı | yok: aynı | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var (değişmedi) | Sütun `cad.layers.columns` ile eklenir; önizleme tasarımcının penceresidir, kanalların form sınaması (`cad.forms.test`) aynı kuralları koşar. |
| Eklenti | var (değişmedi) | Aynı komut. |

## Doğrulama

- `forms::row_target_tests::the_designers_preview_shows_the_row_chosen_with_its_values_under_each_role`: boş önizleme
  denendi sayılmaz; Kayıt seç… tabloyu açar; 22. satır seçilince değerleri kaynaktakiyle aynı, denendi işaretli; üç rol;
  Boş kayıt satırı bırakır.
- `design_steps_tests` (boş kayıt sayılmaz, seçili nesneyle sayılır), `source_columns_tests` (sonuç sözü ve
  `column_done`).
- Resimler `source_columns_tests::screens_9363` (`.run/gui-evidence/kullanim-9363/`).

## Açık

- Gerçek pencerede denenmedi. Rol önizlemesi sunucu yetkisinin sınaması değildir (sunucu sınamaları ayrıdır).
