# ADR 9358: İşlem sonucunun GeoPackage hedefi: çakışma dosyada mı tabloda mı, çıkış yolları ve yazılan sonucun eylemi

- **Durum:** kabul edildi (2026-11-30). Kaynak: CBS kullanım incelemesi, 30 Kasım 2026
  (`gis-eksik-30-11-2026.md`, G30-01 P2, G30-02 P2). Sahibin sözü: “gis-eksik-30-11-2026.md maddelerini sırayla yap”.
- **İlgili:** [ADR 9354](9354-processing-sink-target-words-and-history.md) (önce hedef, pencerenin dilinde çakışma,
  kart), [ADR 0592](0592-processing-from-sources-to-databases.md) §3, [ADR 0549](0549-processing-into-existing-geopackage.md).

## Bağlam

- **G30-01:** var olan bir GeoPackage'a farklı tablo adıyla, Tablolar: Yeni ve Varsa üzerine yaz kapalıyken yazılınca
  ret “Başka dosya seçin ya da Varsa üzerine yaz'ı açın” diyordu: kullanıcıyı dosyanın bütününü silmeye yönlendiriyordu.
  Güvenli yol (Tablolar › Tablo ekle) yalnız açılır listede bulunuyordu; “Yeni”nin yeni dosya demek olduğu
  yazmıyordu; çakışmanın dosyada mı tabloda mı olduğu yazmadan önce görülmüyordu.
- **G30-02:** başarıdan sonra alt çubuk başarıyı söylüyor, Katman olarak ekle ve Dosya konumunu aç ise formun başındaki
  kartta, kaydırılmadan görünmeyen yerde kalıyordu. Kart, dosyada başka tablolar varken hangisinin ekleneceğini
  söylemiyordu.

## Araştırma

- **QGIS, vektör katmanı farklı kaydet:** dosya varsa ve katman yoksa “The file already exists. Do you want to
  overwrite it or add a new layer to it?” sorulur (Overwrite File, Add New Layer); katman da varsa Overwrite File,
  Overwrite Layer, Append to Layer seçenekleri katmanı adıyla ayırır (`QgsVectorLayerSaveAsDialog::accept`).
- **QGIS, İşleme:** çıktı GeoPackage'a yazılırken var olan dosyaya yeni katman eklenir, aynı adlı katman
  değiştirilir; çıktı isteğe göre projeye eklenir
  ([algoritma penceresi](https://docs.qgis.org/latest/en/docs/user_manual/processing/toolbox.html#the-algorithm-dialog)).
- **KentOS kararı:** dosya ile tablo çakışması ayrı söylenir; varsayılan çıkış yolu dosyaya tablo eklemektir, dosyanın
  üzerine yazmak değil. Değiştirme yalnız adı söylenen tabloya dokunur. Başarının eylemi başarıyı söyleyen satırdadır.

## Karar

### 1. Yazmadan önce ne var (G30-01)

- **Okuma:** GeoPackage hedefinde yol, yer ve kip değişince (ve her çalıştırmadan sonra) yoldaki dosya okunur
  (`AtPath`: yok, tablolarıyla GeoPackage, okunamayan dosya). Tablo adları `gpkg_contents`'tendir; ad karşılaştırması
  SQLite'ınki gibi büyük küçük harf ayırmaz (ASCII).
- **Kipler:** dosyada “Yeni dosya”, “Dosyaya tablo ekle”, “Tabloyu değiştir”. Veritabanında adlar aynı kalır (Yeni,
  Tablo ekle, Tabloyu değiştir).
- **Not:** Tablolar satırının altında, Çalıştır'dan önce:

| Durum | Söz | Düğmeler |
|---|---|---|
| Dosya var, Yeni dosya | “Çakışma dosyada: sonuc.gpkg zaten var (1 tablo: “Merkezler”). Yeni dosya bu dosyaya yazmaz; tabloyu bu dosyaya ekleyin ya da başka dosya seçin.” | Bu dosyaya tablo ekle · Başka dosya seç… |
| Dosya var, Yeni dosya, Varsa üzerine yaz açık | “Varsa üzerine yaz açık: sonuc.gpkg bütün tablolarıyla (…) silinip yeniden yazılır. …” (tehlike) | Bu dosyaya tablo ekle |
| Dosyaya tablo ekle, ad dosyada var | “Çakışma tabloda: “Merkezler” tablosu sonuc.gpkg dosyasında var. Başka bir tablo adı yazın ya da yalnız bu tabloyu değiştirin; dosyanın öbür tabloları değişmez.” | “Merkezler” tablosunu değiştir · Başka dosya seç… |
| Dosyaya tablo ekle, ad yok | “Merkezler 2” sonuc.gpkg dosyasına eklenir; dosyadaki öbür tablolar (“Merkezler”) değişmez. | — |
| Tabloyu değiştir | “sonuc.gpkg: “Merkezler” yenisiyle değiştirilir; öbür tablolar (…) değişmez.” | — |
| Dosya yok, ekle ya da değiştir | “sonuc.gpkg yok: tablo eklenecek GeoPackage'ı seçin ya da yeni dosya yazın.” | Yeni dosya yaz · Dosya seç… |
| GeoPackage değil | “… GeoPackage olarak okunamadı: …. Başka dosya seçin.” | Başka dosya seç… |

- **Ret sözleri:** `FILE_EXISTS` “Çakışma dosyada: … zaten var. Tabloyu bu dosyaya eklemek için Tablolar'da Dosyaya
  tablo ekle'yi seçin ya da başka dosya seçin. Dosyaya dokunulmadı.” `TABLE_EXISTS` “Çakışma tabloda: “…” tablosu …
  dosyasında var. Başka bir tablo adı yazın ya da yalnız bu tablo için Tablolar'da Tabloyu değiştir'i seçin.”
  Üzerine yazma, retin önerdiği yol değildir; anahtarın kendisi sonucunu söyler.
- **Retten sonra:** alt çubuk aynı çıkışı düğme olarak sunar (Bu dosyaya tablo ekle; tek tablo çakışmasında “X”
  tablosunu değiştir). Hedef değişince eski ret satırdan kalkar, not yenisini söyler.

### 2. Yazdıktan sonra (G30-02)

- **Alt çubuk:** başarı satırının yanında “Katman olarak ekle: Merkezler 2” (çok tabloda “Katman olarak ekle: 2
  tablo”); eklenince “Katman olarak eklendi”.
- **Kaydırma:** yazan çalıştırmadan sonra form başına döner; kart görünür.
- **Kart:** “Yazılan tablolar” bu çalıştırmanınkiler, “Dosyada ayrıca” dosyanın dokunulmayan tabloları
  (“(değişmedi)”); düğme ekleyeceği tabloyu adıyla söyler.

### 3. Modüller

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Dosya hedefinde not, kip adları, ret sözleri, alt çubuk eylemleri | yok: Mimari'de İşlemler yoktur | var: İşlemler ve Sonucun yeri Harita'da da vardır | var: aynı | var |

### 4. Kanallar

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var (değişmedi) | `cad.processing.run` aynı `sink.mode` ve kodlarla (`FILE_EXISTS`, `TABLE_EXISTS`) çalışır; kanalın sözü kanalın alanlarını anar (ADR 9354 §2). Bu karar yalnız pencerenin sözünü ve düğmelerini değiştirir; komut ve sonucu aynıdır. |
| Eklenti | yok | İşlem aracını çalıştırmak eklentiye kapalıdır (ADR 9310). |

## Doğrulama

- `processing::sink_tests::a_file_there_offers_adding_a_table_and_a_written_run_offers_its_layer_on_the_line`: yeni
  dosya yazılır, alt çubuk “Katman olarak ekle: Merkezler”; farklı adla Yeni dosya'da not çakışmayı dosyada söyler,
  çalıştırma reddedilir, alt çubuğun Bu dosyaya tablo ekle'si kipi değiştirir ve reddi kaldırır; ikinci tablo eklenir,
  dosyada iki tablo durur, kart öbür tabloyu söyler; aynı ad tabloda çakışır, Değiştir onu adlandırır; alt çubuktan
  eklenen tablo 4 satırlı veri katmanıdır.
- Resimler: `usage_pictures_9358` (`.run/gui-evidence/kullanim-9358/`): dosyada çakışma, eklenecek tablo, tabloda
  çakışma, yazıldı (kart ve alt çubuk).

## Açık

- Gerçek pencerede fare ve klavyeyle deneme yapılmadı; resimler ekransız çizimdir.
- Veritabanı hedefinde şemadaki tablolar önceden okunmaz (bağlantı ister); çakışma çalıştırmada söylenir.
