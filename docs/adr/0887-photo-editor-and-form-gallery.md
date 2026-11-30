# ADR 0887: Fotoğraf düzenleyici (ayrı crate) ve formda fotoğraf galerisi

Durum: Kabul edildi (30 Kasım 2026); §1–§3 crate, §4–§6 masaüstü (aşağıda, her bölümün durumu yazılı)
Plan: plan/form.md FORM-WORK-07 (ekler), FORM-MOBILE-16 (taşınabilir ek)
İlgili: ADR 0225 (nesne ekleri ve fotoğraf görüntüleyici), 0407 §1 (formun ek öğesi), 0442 §7 (ekin baytlarından
okunanlar: çekim anı, konum), 0883 (bulutta saklanan saha fotoğrafı), 9403 (sayısal temel)

## Bağlam

Sahibin isteği (30 Kasım 2026):
- Fotoğraflar formda da görünsün; tıklanınca büyük hâli açılsın.
- Döndürme, kırpma ve öbür işlemler yapılıp kaydedilebilsin.
- Bunun için hafif bir resim düzenleyici, ayrı crate olarak konsun; başka projelerde de kullanılabilsin.
- Formda fotoğraf çoksa yatay kaydırma ya da "devamı" düğmesiyle galeri olsun.

Kodda bulunanlar:
- Formun ek öğesi (`gis/forms/entry/items.rs` `attachments_box`) yalnız adları listeler (Aç, Kaldır). Küçük resim
  yoktur.
- Bilgi kartı ve Öznitelikler fotoğrafın küçük resmini gösterir; görüntüleyici büyük hâlini açar (ADR 0225).
- Masaüstünün çözücüsü (`pictures::decode`) JPEG'in EXIF yönünü uygulamaz: telefonla dik çekilmiş fotoğraf yan
  görünür.
- Çalışma alanında PNG okuyup yazan `png`, JPEG okuyan `zune-jpeg` vardır. JPEG yazan bir kodlayıcı yoktur. Kilit
  dosyasındaki `image` 0.25 yalnız iced'in içindedir ve kodlayıcıları kapalıdır.

### Üreticilerin çözümleri

- **Saha veri toplama uygulaması** (QField,
  [How to use attachments](https://docs.qfield.org/how-to/pictures),
  [project setup: pictures](https://docs.qfield.org/how-to/project-setup/pictures/)): çekilen fotoğrafın önizlemesinde
  döndürme ve aynalama. Fotoğrafın üstüne çizim ve boş kâğıda eskiz ayrı araçlardır.
- **Form tabanlı toplama uygulaması** (Survey123,
  [Draw and annotate](https://doc.arcgis.com/en/survey123/capture/field-app/drawannotate.htm)): fotoğrafın üstüne
  not çizme, karartma; döndürme bir menüde. Kırpma belgelenmemiş.
- **Fotoğraf uygulaması** (Apple Photos,
  [Crop, extend, reframe and straighten](https://support.apple.com/guide/photos/pht13f0918f0/mac)): kırpmada oran
  yan çubuktan seçilir (Kare, Özel); çevirme kırpma kipindedir; Esc kırpmadan çıkar. Asıl oran ve serbest kırpma
  [MacMost'un anlatımında](https://macmost.com/10-tips-for-cropping-in-the-mac-photos-app.html).
- **Görüntü düzenleyici** (GIMP, [Crop tool](https://docs.gimp.org/en/gimp-tool-crop.html)): sabit oran, kutunun
  içinde üçte bir ve orta çizgi kılavuzları; oran durum çubuğunda yazar.
- **JPEG:** ITU-T T.81 | ISO/IEC 10918-1 ([W3C'deki metni](https://www.w3.org/Graphics/JPEG/itu-t81.pdf)): temel kip;
  Ek K.1 örnek nicemleme tabloları, Ek K.3 tipik Huffman tabloları; kalite ölçeği IJG kitaplığınınkiyle aynı.
- **EXIF:** CIPA DC-008: IFD0'ın Orientation (0x0112) etiketi, Exif IFD'nin PixelXDimension/PixelYDimension
  (0xA002/0xA003) etiketleri, IFD1'deki küçük resim.

**KentOS kararı:** düzenleyici döndürme (çeyrek), aynalama, kırpma, parlaklık ve kontrast yapar. Fotoğrafın üstüne
çizim sonraki iştir. Hesap ayrı bir crate'tedir, arayüzü yoktur; masaüstü onu çağırır, komut, Python ve sunucu da
aynısını çağırabilir.

## Karar

### 1. `kentos-image-edit` (crates/shared/image-edit)

- **Saflık:** arayüz yok, dosya sistemi yok. Bağımlılıkları `kentos-num`, `png`, `zune-jpeg` ve `serde`; hepsi
  çalışma alanında. Yeni dış bağımlılık yok.
- **`decode(bytes)`:** PNG ya da JPEG'in pikselleri (RGBA), JPEG'in EXIF yönü uygulanmış (dik). Biçimi, EXIF'in TIFF
  baytları ve uygulanan yön de döner. En çok 100 milyon piksel.
- **`Edit` (JSON'u: `{"op":"turn","quarters":1}`):**
  - `turn` (çeyrek, -3..3; eksi sola);
  - `mirror` (`horizontal`, `vertical`);
  - `crop` (o adımdaki fotoğrafın pikselleri);
  - `adjust` (parlaklık ve kontrast, -100..100).
- **`apply`:** düzenlemeleri sırayla yapar; biri yapılamazsa hiçbiri yapılmaz ve hangisinin neden yapılamadığını söyler.
- **`encode` ve `edit`:** fotoğraf geldiği biçimde yazılır: PNG olduğu gibi, JPEG kalite 92 ile.

### 2. Parlaklık ve kontrast

Her renk kanalı `v` şu olur:

`128 + yuvarla((v − 128) × (100 + kontrast) / 100) + yuvarla(parlaklık × 255 / 100)`

- Sonuç 0–255'e sıkıştırılır.
- Yarımlar sıfırdan uzağa yuvarlanır.
- Saydamlık kanalı değişmez.

Tamsayı aritmetiğidir: her platformda aynı piksel.

### 3. JPEG yazma ve EXIF

- **Kodlayıcı (`jpeg.rs`):** crate'in kendisinindir:
  - temel kip, YCbCr 4:2:0;
  - renk dönüşümü IJG'nin tamsayı katsayılarıyla;
  - DCT tanımı (A.3.3), `kentos_num::cos`'un doğru yuvarlanmış tablosuyla sabit sırada.

  Aynı fotoğraf ve düzenlemeler her platformda aynı baytları verir.
- **EXIF korunur, doğrulanır** (CIPA DC-008):
  - yön 1 olur (pikseller zaten dik; görüntüleyici ikinci kez döndürmez);
  - piksel boyutu yenisi olur;
  - IFD1'in (bayat küçük resim) bağı kesilir;
  - öbür her şey bayt bayt kalır: çekim anı, konum, kamera.

  Güvenle yürünemeyen TIFF geri yazılmaz.

### 4. Komut: `cad.photos.edit` v1

- **Girdi:**
  - nesne (`uid`) ve ekin sırası (`index`);
  - düzenlemeler (1–64);
  - çizimin dosyası (`drawing`; bağlı dosyanın göreli yolu yanında ve projenin arama yollarında aranır);
  - kalite (JPEG, 1–100, öntanımlı 92);
  - beklenen sürüm.
- **Etki:** fotoğraf okunur, düzenlenir, kendi biçiminde yazılır. Düzenlenen hâli projenin kitaplığına "Ekler" altında,
  içeriğinden kimlikli resim olarak girer (`images_edit::library_item`). Ek onu gösterir; adı ve notu kalır.
  - Asıl fotoğraf (kitaplıktaki resim ya da dosya) değişmez.
  - Tek geri alma adımı "Fotoğrafı düzenle".
  - Kitaplığa giren resim geri alınca kalır; gömülen resim de böyledir (ADR 0092).
- **Çıktı:**
  - yazılan ek, kitaplık kimliği, biçim, boyut ve bayt sayısı;
  - düzenlenen piksellerin SHA-256'sı (`pixels`; RGBA, biçimin sıkıştırmasından önce).
  - Plan yazmadan aynısını söyler.
- **Retler, sırasıyla:**
  - `invalid_revision`, `revision_conflict`;
  - `invalid_uid`, `entity_not_found`, `layer_locked`;
  - `attachment_not_found`;
  - `photo_in_cloud` (bulutta saklanan fotoğraf, ADR 0883: düzenlenen hâli bulut yoluyla gönderilir, §6);
  - `unknown_asset`, `not_a_photo` (belge, adres);
  - `invalid_file_path`, `file_not_found`, `import_unreadable`;
  - `invalid_count`, `invalid_photo_edit`.

  Yeni kodlar: `attachment_not_found`, `not_a_photo`, `photo_in_cloud`, `invalid_photo_edit`.
- **Adı:** `cad.photos.edit`. Kataloğun kimlik kuralı (`alan.nesne.eylem`, küçük harf) `editPhoto`'yu kabul etmedi.

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS, Mimari, Harita, Yol | var | nesne ekleri her modülde var (Ekle, Adres ekle); komut CBS özelliğinin arkasında, bütün programlar onu açar (`attachments_inspect`, `images_edit` gibi) |
| Python | var | `kentos.cad.photos` (üretilen SDK); ortak durumlar Python çağrısı olarak da ayrıştırılır |
| MCP, yapay zekâ ajanı | var | katalogdan; var olanı değiştirdiği için `DESTRUCTIVE` listesinde |
| Eklenti | var | `run`/`call` ile; eklenti SDK'sının türleri değişmedi (`sdk_pack` yeşil) |
| Bulut fotoğrafı | yok (komutta) | bayt sunucudadır; masaüstü aynı crate'le düzenleyip bulut yoluyla gönderir (§6) |

### 5. Masaüstü: görüntüleyiciden düzenleyici

- **Açılış:** fotoğraf görüntüleyicisine "Düzenle" düğmesi eklendi. Nesnenin katmanı kilitliyse, fotoğraf okunamıyorsa ya
  da bulutta saklanıyorsa kapalıdır. Düğme "Fotoğrafı düzenle" penceresini açar (`cad/photo_editor.rs`).
- **Okuma:** fotoğraf arka planda, crate'le dik okunur. En çok 1 280 piksellik bir kopyası gösterilir; her düzenleme o
  kopyada hemen yeniden çizilir. Düzenlemeler fotoğrafın kendi piksellerinde tutulur; kırpma kopyaya oranla çevrilir.
- **Düzen** (30 Kasım 2026, sahibin “resim düzenleme formu çok zayıf” sözüyle yeniden kuruldu;
  `cad/photo_editor_view.rs`): solda sahne, sağda 300 px araç paneli. Pencere uygulama penceresiyle büyür
  (760–1 240 px); sahne kalan yerin tamamını alır (`Fill`). İlk sürüm sahnenin genişliğini pencerenin iç payını
  tahmin ederek hesaplıyordu; panelin sağında ~130 px boş kalıyordu (sahibin sözü: “sağ tarafta formun ciddi boşluk
  var”). Panel sığmazsa kendi içinde kayar.
- **Yakınlaştırma** (sahibin sözü: “uzaklaştırma ve yakınlaştırma göremedim”): sahne kitin yakınlaşan resmindedir
  (`widget::picture::Picture`, çizim pencerelerinin görüntüleyicisi). Tekerlek imlecin altındaki noktayı yerinde
  tutarak yakınlaştırır; sürükleme kaydırır (kırpma kutusu açıkken sol tuşu kutu aldığı için orta tuş); çift tık
  sığdırır; yakınken altta ve sağda yer çubukları belirir. Sağ üstteki grup (−, yakınlık, +, Sığdır) bu pencerede
  imleç dışarıdayken de bütün görünür: kite `Picture::bar_open` eklendi. Fotoğrafın çevresinde pay olduğundan grup
  sığdırılmış fotoğrafı örtmez. Öbür pencereler eskisi gibi yalnız yakınlığı gösterir.
- **Yakında keskinlik:** düzenlemeler en çok 1 280 piksellik kopyada hemen çizilir. Fotoğraf bu kopyanın kendi
  pikselinden büyük gösterilince 4 096 piksellik bir kopya arka planda, aynı düzenlemelerle yapılır ve gösterilir.
  4 096, her ekran kartının doku sınırının içindedir. Aynı anda tek iş yapılır; her düzenleme kopyanın kuşağını
  artırır, eski kuşağın kopyası gösterilmez. Asıl hâli de ayrı bir görünüş sayılır. Sahne kitin içinde yakınlaşmış
  boyuyla yerleşir: kutu, tutamaçlar ve kesim işaretleri yakında da incecik kalır.
- **Sahne** (`cad/photo_stage.rs`): fotoğraf, pencere zemininin tonunda bir masanın üstünde kâğıt gibi durur; köşelerinde
  kesim işaretleri vardır. Kırpma kutusu çizim alanının tutamaç dilindedir (DESIGN.md §8): köşelerde dolu kare,
  kenar ortalarında baklava, içinde üçte bir çizgileri. Kesilecek yer sahnenin zemin tonuyla örtülür. Kutunun boyu
  piksel olarak ölçü etiketi gibi yazar.
- **Panel**, bir fotoğrafın düzeltilme sırasıyla:
  - **Fotoğraf:** adı, asıl boyutu, değiştiyse yeni boyutu (ad–değer çiftleri).
  - **Döndür ve çevir:** Sola döndür, Sağa döndür, Yatay çevir, Dikey çevir; ikonlu ve yazılı düğmeler, 2 × 2.
  - **Kırp:** oran (Serbest, Asıl, 1:1, 4:3, 3:2, 16:9; dik fotoğrafta 3:4, 2:3, 9:16) ve “Kırpmaya başla”. Kutu
    seçilen orana göre fotoğrafın en büyük ortalanmış kutusu olarak açılır (her yandan %5 pay). Köşe ya da kenar
    sürüklenir, kutu içinden tutulup taşınır, dışında sürüklemek yeni kutu çizer. Oran sürüklerken de korunur, kutu
    fotoğrafın dışına taşmaz. “Uygula” keser, “Bırak” ve Esc vazgeçer. Kutu açıkken öbür araçlar bekler ve bunu
    söyler.
  - **Işık:** Parlaklık ve Kontrast, -100..100. Kaydırıcının rayında 0 ortadadır; doluluk 0'dan değere uzanır. Her
    birinin yanında değeri ve kendi Sıfırla düğmesi vardır.
  - **Yapılanlar:** düzenlemeler yapıldığı sırayla, ikonuyla ve sözle (“Sağa döndürüldü”, “Kırpıldı: 1200 × 800
    piksel”, “Işık: parlaklık +20, kontrast -10”); sonuncusu belirgindir. Altında Geri al (son düzenleme; önce ışık)
    ve Sıfırla durur.
- **Alt çubuk:** solda “Asıl hâli” (fotoğrafı düzenlemeden önceki hâliyle gösterir; yeniden basınca döner), sağda
  Vazgeç ve Kaydet. Yeni bir düzenleme düzenlenmiş hâli yeniden gösterir.
- **Kapanış:** kaydedilmemiş düzenleme varken Vazgeç, × ve Esc “Kaydedilmemiş değişiklikler”i sorar (DESIGN.md §7.9:
  kendi kaydı olan düzenleyici): Kaydetmeden kapat, Vazgeç, Kaydet ve kapat. Kutu açıkken Esc önce kutuyu bırakır.
- **İkonlar:** kataloğa `rotateLeft`, `mirrorVertical` (var olan `mirror`'ın çapraz aynası) ve `compare` eklendi.
- **Kaydet:** `cad.photos.edit`'i çalıştırır; başka hesap yazmaz. Pencere kapanır, durum satırı yeni boyutu ve asıl
  fotoğrafın değişmediğini söyler. Ret pencerede kalır, nedeni yazılır.
- **Her yerde dik:** görüntüleyicinin çözücüsü (`photo_view::decode`) artık crate'le okur. Telefonla dik çekilmiş
  fotoğraf her yerde dik görünür: Öznitelikler, Bilgi kartı, görüntüleyici, form.

### 6. Formda galeri

- Formun ek öğesinde fotoğraflar küçük resim olarak dizilir (112 × 84, `Fit::Cover`); altlarında adları ve "Kaldır"
  vardır. Sığmayınca şerit yatay kayar. Bilgi kartındaki şeridin aynısıdır.
- Küçük resme tıklayınca görüntüleyici açılır, oradan "Düzenle". Belgeler ve adresler şeridin altında eskisi gibi
  satırdır.
- Açık formun kaydının fotoğrafları çözülecekler listesindedir (`wanted_photos`).
- Küçük resim kabuğun ek modülünden gelir (`attachments::thumbnail`): modüllerin pencereleri CAD katmanına bağlanmaz
  (bağımlılık tabanı).

### Modüller (masaüstü)

| | Var mı | Gerekçe |
|---|---|---|
| CBS, Mimari, Harita, Yol | var | görüntüleyici ve ekler kabuğundur, her modülde aynı; formun galerisi formu olan her katmanda |

## Doğrulama

- **Komut:** `fixtures/commands/v1/cad.photos.edit.json`, üreteci `scripts/fixtures/photos_edit_cases.py`; KentOS kodu
  olmadan, Pillow ile, 33 durum:
  - 13 düzenleme (PNG'de pikseller birebir, JPEG'de boyut, EXIF yönü 6 olan JPEG dik), geri alma, plan;
  - 19 ret.
  - Çekirdekte yeşil. Bir beklenti bozulunca kırmızı: koşucu dosyayı gerçekten okuyor.
  - Yetenek sınaması: her ret kodu bir durumda.
  - Python çağrıları, MCP (319), Python katalog sınamaları ve eklenti SDK'sı yeşil.

- **Ortak durumlar:** `fixtures/image/v1/edit-cases.json`, üreteci `scripts/fixtures/image_edit_cases.py`; KentOS kodu
  olmadan, Pillow 13 ile.
  - 23 düzenleme ve 6 ret: döndürme, aynalama, kırpma Pillow'un kendi işlemleriyle; parlaklık ve kontrast §2'nin
    kuralı Python'da yazılarak.
  - 8 EXIF yönü: Pillow'un `ImageOps.exif_transpose`'u.
  - `cargo test -p kentos-image-edit`: hepsi piksel piksel aynı.
- **JPEG:**
  - Aynı resim her seferinde aynı baytlar.
  - Başka bir çözücü (zune-jpeg) okur.
  - `scripts/fixtures/image_edit_jpeg_check.py`: Pillow (libjpeg) KentOS'un JPEG'ini okur. Aynı resmin aynı kalitede
    (92, 4:2:0) libjpeg JPEG'iyle karşılaştırma:

    | Resim | KentOS | libjpeg |
    |---|---|---|
    | 37 × 23 | 27,39 dB, 904 B | 27,39 dB, 877 B |
    | 640 × 480 | 40,09 dB, 16 666 B | 40,10 dB, 16 940 B |

  - Sınamanın kalite alt sınırları libjpeg'in değerlerinden 0,5 dB aşağıdadır.
- **EXIF:** yönü 6 olan JPEG dik okunur. Kırpılıp yazılınca:
  - yönü 1;
  - piksel boyutu yeni;
  - küçük resim bağı 0;
  - "KentOS" üretici yazısı yerinde.
- **Masaüstü:**
  - `attachments_tests::a_photo_is_turned_cropped_brightened_and_kept_from_the_viewer`: görüntüleyiciden Düzenle;
    döndürme kenarları değiştirir; çizilen kutuyla kırpma; parlaklık; Kaydet.
    - Ek kitaplıktaki düzenlenmiş kopyayı gösterir: boyutu doğru, "Ekler" altında, adı aynı.
    - Asıl fotoğraf kitaplıkta kalır.
    - Geri alma "Fotoğrafı düzenle" adımını geri alır.
  - Ek, form, Bilgi kartı, ayarlar, katalog, modül, şerit ve bağımlılık tabanı sınamaları: 266 yeşil.
  - Resimler (iki genişlik, iki tema): `ekler-goruntuleyici` (Düzenle), `ekler-duzenle` (sağa dönmüş, aydınlatılmış),
    `ekler-duzenle-kirp` (kutu, dışı karartılmış), `form-agac` (galeri).
  - Yeni düzen (30 Kasım 2026):
    - `attachments_tests::a_photo_is_cropped_to_a_ratio_and_closing_with_edits_asks`: 4:3 kutu fotoğrafı 4:3'e ve
      en büyük kutuya keser; Esc kutuyu bırakır, pencere kalır; kaydedilmemiş düzenlemeyle Vazgeç sorar, “Vazgeç”
      kalır, “Kaydetmeden kapat” kapatır ve fotoğraf olduğu gibi kalır.
    - `photo_stage::tests`: oranın en büyük kutusu, köşe ve kenar sürükleme (serbest ve oranlı, fotoğrafın içinde
      kalarak), taşıma, imlecin neyi tuttuğu. `photo_editor_view::tests`: Yapılanlar'ın sözleri, dik fotoğrafta oranın
      dönmesi.
    - Ortak süzgeçlerle 181 sınama yeşil; `make guard` yeşil.
    - Yakınlaştırma: `attachments_tests::the_photo_zooms_with_the_wheel_and_a_sharper_copy_is_made`. Ekransız
      pencerede (1440 × 900) sahne panelden kalan genişliği alır. Sığdırılmışken büyük kopya istenmez. Tekerlek 8
      satır yakınlaştırır (yakınlık > 3), 2 048 × 1 536 piksellik kopya yapılır ve gösterilir. Döndürünce eski kopya
      bırakılır, döndürülmüş fotoğraf için 1 536 × 2 048 yeniden yapılır. Kitin görüntüleyici sınamaları (12) yeşil.
    - Yakın resimler: `attachments_tests::photo_editor_screens` (`.run/gui-evidence/foto-duzenle/`); cephe 8 kat
      büyütülmüş, kapısına yakınlaşmış, üstünde kırpma kutusu; koyu ve açık.
    - Resimler: `ekler-duzenle`, `ekler-duzenle-kirp`, yeni `ekler-duzenle-oran` (dik fotoğrafta 2:3 kutu); 1440 ×
      900 ve 1100 × 650, koyu ve açık tema. İkonlar büyütülerek denetlendi; ilk “Dikey çevir” çizimi sola bakan oka
      benzediği için `mirror`'ın çapraz aynası seçildi.

## Kalan

- Bulutta saklanan fotoğrafın düzenlenmesi. Masaüstü baytları sunucudan alıp crate'le düzenler, yeni ek olarak gönderir,
  kaydı ona bağlar. Bu dilimde görüntüleyicinin Düzenle'si bulut fotoğrafında kapalı.
- Fotoğrafın üstüne çizim ve not (QField'in eskizi, Survey123'ün açıklaması).
- Düzenleyicinin kendi tuşları (Enter ile Uygula, ok tuşlarıyla kutuyu ya da kaydırıcıyı oynatma) yok; kaydırıcılar
  klavyeyle odak almıyor.
- Kaydet, komutu arayüzün iş parçacığında çalıştırır. 12 megapiksellik bir JPEG'in yazılması üretim derlemesinde
  yaklaşık yarım saniye sürer; ölçülüp gerekirse arka plana alınacak.
