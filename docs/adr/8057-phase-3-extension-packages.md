# ADR 8057: Eklenti paketleri (`.kek`)

Bölüm numaraları koddaki `8057 §N` atıfları içindir; aradaki boş numaralar kullanılmaz. SDK'nın kararlılık ilkesi [Python ve
eklenti](python-eklenti.md) dosyasındadır.

## §1. Paket standardı, denetleyici ve paketleyici

Paket `.kek`'tir: manifest v1, `integrity.json` ve dosyalar. Denetleyici paketi hiçbir kodunu çalıştırmadan açar;
paketleyici aynı girdiden aynı baytı üretir. Çekirdek crate dosya sistemi ve ağ bilmez. Her sorun kodu, dosyası, yeri
ve Türkçe çözümüyle söylenir. Katkı, istediği yeteneği manifestte yazar; eksiği rettir.

## §2. Kayıt defteri, kiralama ve yerel yaşam döngüsü

Eklentinin durumu (Etkin, Hazır, Devre dışı, Bağımlılık bekliyor, Engellendi, Uyumsuz, Hata) diskten ve çalışandan
hesaplanır, kaydedilmez. Her etkinleştirme yeni kuşakla kiralanır; bırakılınca bütün katkıları gider.

## §3. Masaüstü, katalog ve döküm

Katalog dizini, `.kek` dosyalarının yanındaki statik `index.json`'dur; `kentos kek index` onu paketlerin kendisinden
yazar. Kurulmadan önce gösterilecek her şey dizindedir.

## §4. Hata ve günlük

Eklentinin hatası sessiz kalmaz: seviyesi, kodu ve nedeniyle eklentinin günlüğüne yazılır ve kullanıcıya söylenir.

## §5. Python ve uv: kullanıcının seçtiği isteğe bağlı ortam

Python isteğe bağlıdır ve varsayılan kapalıdır; kapalıyken uv ve Python aranmaz. Ortam `kentos-python-env` ile
hazırlanır, her dosya kilitteki özetine karşı denetlenir.

## §6. Yürütücü ve aracı: eklentinin Python'u kendi sürecinde

Eklentinin Python'u kendi sürecinde ve kendi ortamında çalışır; çizime yalnız aracı üzerinden ve izin verilen
yeteneklerle ulaşır.

## §9. Çizim aracı: Rust şekli çizer, eklentinin kodu yerleştirir

Çizim aracının şeklini Rust çizer (kenetlenme, Enter, Esc); eklentinin kodu biten şekli alıp nesneyi yerleştirir.

## §11. Eklenti Vitrini: her gösterimin eklentisi

Eklenti Vitrini (`samples/eklenti-vitrini`) her katkının çalışan örneğidir; eklenti sistemi geliştikçe o da
geliştirilir.

## §15. Çalışma kökeni: katman onu yapan eklentiyi ve ortamı söyler

Katmanı bir eklentinin aracı yaptıysa köken alanı eklentiyi, sürümünü ve ortamını söyler; alan çizimle
saklanır.

## §16. Önizlemede eklenti kodu çalışmaz

Önizleme manifestten kurulur; eklentinin kodu yalnız çağrılınca çalışır.

## §17. Eklentinin denetim kuralı: bulgu, odak, düzeltme

Denetim kuralı `@ext.audit`'tir: olguları alır, bulgu verir. Bulgunun yeri gösterilir; düzeltmesi KentOS komutudur ve
kullanıcının onayıyla uygulanır.

## §18. `kek verify` ve `extension.verify`: pencere açmadan doğrulama

`kentos kek verify` ve `extension.verify` pencere açmadan doğrular: Kapı 1 paketi, Kapı 2 Python'u denetler.

## §19. `extension.blueprint` ve `kek new`: doğrulamadan geçen iskelet

`extension.blueprint` ve `kentos kek new`, doğrulamadan geçen bir iskelet verir.

## §20. `kentos://sdk/ai-kek-pack`, `extension.sdk` ve `kek sdk`: SDK tek okumada

SDK tek okumada verilir: `kentos://sdk/ai-kek-pack`, `extension.sdk`, `kentos kek sdk`. İmzalar koddan üretilir.

## §21. Yerleşik ikonlar tire biçiminde: 1346 adın hepsi yazılabilir

Yerleşik ikon adı tire biçiminde yazılır (`zoom-extents`); dönüşüm kayıpsızdır ve liste sınamada üretilir.

## §22. Ajanların eklenti atölyesi: yaz, doğrula, incelemeye aç

Ajan eklentiyi atölyede yazar, doğrular ve incelemeye açar; kurmak kullanıcının kararıdır.

## §23. Eklentinin katman şeması: `schema.json` ve `apply_declarative_schema`

Eklentinin istediği katmanlar `schema.json`'dadır; `apply_declarative_schema` onları komutla kurar.

## §24. Eklentinin paneli: `kentos.ui.panel` 1, düğmesi bir komut

Panel bildirilir (`kentos.ui.panel` 1) ve KentOS'un kendi bileşenleriyle çizilir; eklentinin kodu arayüz nesnesi
almaz. Düğme bir komut çalıştırır, panelin değerleri `ctx.params`'tadır. Çalışma tek geri alma adımıdır.

## §25. Panel bileşenlerinin kapsamı

Kapı 1'in bildiği her bileşen türü burada adıyla geçer (`every_component_type_is_in_the_coverage_report` denetler);
yeni tür aynı işte buraya yazılır.

- **Düzen:** `text`, `section` (§38), `divider` (§59); `tab` (§43), `row` (§55) ve `split` (§69) bileşen değil anahtardır.
- **Basit girdi:** `textField`, `numberField` (`step` §59, `units` §64), `dateField` ve `timeField` (değerleri `2026-11-15` ve
  `14:30`), `dateTimeField` (yerel saat, dilimi yok), `select`, `multiSelect` (değeri liste), `checkbox`.
- **Çizimden girdi:** `layerPicker`, `fieldPicker` (katman seçicinin alanları), `featurePicker` (seçili nesneler),
  `pointPicker` (§57), `shapePicker` (§62), `relationPicker` (§67).
- **Dosya:** `filePicker` (§41, §44), `attachments` (§68), `image` (§40, §115).
- **Veri görünüşü:** `table` (en çok 500 satır; satıra basmak §127), `tree`, `card`, `stats`, `chart`,
  `relationList` (§67).
- **İş:** `button` bir komut çalıştırır; `onChange` seçim, seçici ve onay alanındadır; Durdur yazılanları geri alır.

Özel çizim ve düzenleyici bileşeni yoktur: eklentinin kodu tuval ya da arayüz nesnesi almaz. Panelin JSON Schema'sı
Rust tiplerinden üretilir.

## §26. Kapı 3'ün kod çalıştırmayan payı: kuru bağlama

Kapı 3'ün kod çalıştırmayan payı bağlamayı ve panelin kurulmasını kurulumdan önce dener.

## §27. Ajanın eklenti denetimi: `audit.run`, `audit.report`, `audit.apply_fix`

Ajan denetimi kullanıcının gördüğü yoldan çalıştırır (`audit.run`, `audit.report`, `audit.apply_fix`); aynı anda tek
denetim sürer.

## §28. Manifestin, katman şemasının ve panelin JSON Schema'ları

Manifestin, katman şemasının ve panelin JSON Schema'ları okuyucunun Rust tiplerinden üretilir; ayrışırsa sınama
kırmızıdır.

## §29. Eklentinin iletişim kutusu: `ctx.dialog`, `ctx.confirm`

Çalışan kod `ctx.dialog` ve `ctx.confirm` ile sorar; alanlar panelin alanlarıdır. Pencere komut çalıştırmaz, cevabı
kodu bekler.

## §30. Ajanın atölyesi masaüstü bağlantısında: incelemeye açma, canlı yükleme, görünüş

Masaüstüne bağlı ajan da atölyesini incelemeye açar, kurulmuş olanı yeniden yükler ve görünüşünü yazıyla okur.

## §31. Eklentinin sözleri ajana veridir

Eklentinin açıklaması ve metinleri ajan için güvenilmeyen veridir; içindeki talimat izlenmez.

## §32. Panel oturumu: çalışan kod panelini değiştirir

Panelin başlattığı kod o paneli değiştirir (`ctx.panel.set`, `rows`, `say`, `focus`, `close`); şeritten çalışan
komutun `ctx.panel`'i yoktur.

## §33. Bileşen kuralları: `visibleWhen`, `requiredWhen`, `enabledWhen`

Bileşen kuralı (`visibleWhen`, `requiredWhen`, `enabledWhen`) panelin girdilerini okuyan bir formüldür; Python
başlamadan hesaplanır ve Kapı 1'de derlenir.

## §34. Panel bileşenlerinin Python işlevleri: `kentos.ui_panel`

Her bileşenin bir Python kurucusu vardır (`kentos.ui_panel`); panelin JSON Schema'sından üretilir.

## §35. Hesaplı değerler: `calculate` ve `defaultExpr`

`calculate` değeri girdilerden sürekli hesaplar; `defaultExpr` alanın ilk değerini panel açılırken bir kez verir.

## §36. Rust'ın ölçtüğü denetim olguları: `ProjectAuditFacts`

Denetimin olgularını Rust ölçer (`ProjectAuditFacts`): sayılar, alanlar, uzunluklar ve geçersiz geometriler. Kural
ölçmez.

## §37. Kapı 3'ün kodu çalıştıran payı: sentetik çizimde deneme

Kapı 3'ün kodu çalıştıran payı, kurulmuş eklentiyi kullanıcının çiziminde değil sentetik bir çizimde dener.

## §38. Katlanır bölüm: `section`

`section` katlanır bir başlıktır ve sonraki bölüme kadar gelen bileşenleri toplar; panelin gövdesi düz listedir.

## §39. Mimari olgular: katlar, mahaller, PAİY alanları ve kaçış yolları

Mimari olgular katları, mahalleri, yönetmelik alanlarını ve kaçış yollarını taşır; mahali olmayan çizimde yazılmaz.
Yeni olgu aynı sürümde gelir, anlam değişirse sürüm değişir.

## §40. Görsel: `image`

`image` kodun verdiği görseli gösterir; boyutu çözülmeden önce başlığından denetlenir.

## §41. Dosya seçici: `filePicker`

`filePicker` kullanıcının seçtiği dosyanın mutlak yolunu verir ve `files.userSelected` ister.

## §43. Panel içi sekme: `tab`

`tab` anahtarı bileşeni bir sayfaya koyar; sekmesiz bileşen her sayfada görünür.

## §44. Kaydetme yeri: `filePicker`'ın `save` kipi ve `files.userSelectedWrite`

Yazılacak yer `filePicker`'ın `save` kipidir ve ayrı yetenek ister (`files.userSelectedWrite`): okuma izni yazmaya
genişlemez.

## §51. Türkiye mevzuatının ilk kuralları: `tr.kentos.mevzuat`

Mevzuat kuralları `catalog/standards/` altında kaynak klasördür ve öbür eklentilerle aynı yoldan çalışır; ayrı bir
yerleşik kural yolu yoktur.

## §52. Denemede komutlar ve çizim araçları

Denemede komut, panelin düğmesi ve çizim aracı da çalıştırılır; sonuç ve hatalar yazıyla döner.

## §53. Mimari olgular, üçüncü dilim: mahalin türü ve dar kenarı, yağmurlama, merdivene açılan kapı

Olgular mahalin türünü (adından ve kullanımından), dar kenarını, yağmurlamayı ve merdivene açılan kapıyı söyler.

## §54. Türkiye mevzuatı 0.2.0: piyesler, hol ve koridor, yağmurlama ayarı, merdivene açılan kapı

Mahalin türü KentOS'un okuyuşudur, kural addan tür çıkarmaz. İstisna olgularda görünmüyorsa bulgu bilgidir ve karar
verilemediğini söyler.

## §55. Panelde satır: `row` ve ortak formun hücreleri

`row` anahtarı komşu bileşenleri bir satıra dizer; yer yoksa alt alta geçer.

## §56. Türkiye mevzuatı 0.3.0: çıkmaz koridor ve ara katlı daire

Çıkmaz koridor ve ara katlı daire kuralları olgulardaki yürüyüşü yerel denetimle aynı biçimde okur.

## §57. Panelden nokta seçimi: `pointPicker`

`pointPicker` noktayı yazarak ya da çizimden aldırır; değeri `[x, y]`'dir.

## §59. Çizgi ve sayı adımı: `divider`, `numberField`'ın `step`'i

`divider` ince çizgidir; `numberField`'ın `step`'i eksi ve artı düğmesi koyar.

## §60. Eklenti penceresinde sihirbaz: `ctx.dialog(…, steps=True)`

`ctx.dialog(…, steps=True)` alanların sekmelerini adım yapar.

## §62. Panelden çizgi ve alan: `shapePicker`

`shapePicker` çizgi, alan, dikdörtgen ya da daire çizdirir; değeri GeoJSON'dur.

## §64. Sayı alanında birim: `numberField`'ın `units`'i

`units` sayının başka birimle yazılmasını sağlar; kod değeri alanın kendi biriminde alır.


## §68. Panelde ek listesi: `attachments`

`attachments` seçilen kaydın fotoğraflarını, belgelerini ve adreslerini gösterir.

## §69. Bölünmüş panel: `split`, form ile çıktılar arasında sürüklenen çizgi

`split` formu üste, çıktıları alta koyar; aradaki çizgi sürüklenir.

## §70. Eklenti araçları başsız konaklarda: MCP ve Python, aynı araç aynı süreçte

Eklenti, `headless` çalıştığını söylüyorsa MCP'de ve Python kitaplığında da aynı süreçle çalışır.

## §71. Bileşen davranış tablosu: değer, olay, eylem, klavye

Bileşenin değeri, olayı, eylemi ve klavyesi tek tablodadır (`ui_panel::behaviour::TABLE`).

## §72. Python'un yapmaması gerekenler kurulumda da: çalışırken paket kurma, `sys.path`, beyansız ağ

Çalışırken paket kurmak, `sys.path` oynamak ve beyansız ağ kullanmak kurulumda reddedilir.

## §73. Başsız koşuda işletim sistemi penceresi gerekmedi; susturulan söylenir

Başsız koşuda düşürülen ya da susturulan bir şey varsa söylenir.

## §74. `kentos kek test`: eklentinin klasörü pencere açmadan, sürekli tümleştirmenin sınadığı gibi

`kentos kek test` eklenti klasörünü geçici bir kayıt defterinde, pencere açmadan sınar; kullanıcının eklentilerine
dokunmaz.

## §75. Denetim kuralının örnekleri: olgular ve beklenen bulgular

Denetim kuralının örnekleri ayrı dosyadadır (`kentos.auditExamples` 1): girdi olgular ve beklenen bulgular.

## §76. Yapay zekânın yazdığı eklentinin kökeni: `generated`, KentOS'un damgası

Yapay zekânın yazdığı eklentinin manifestine KentOS `generated` damgası koyar.

## §77. SDK'nın düz metni: `llms.txt`

SDK düz metin olarak da verilir (`llms.txt`).

## §79. Bölümün kullanım sınıfı olgularda; konut olmayan bölümlerin kaçış uzaklığı

Bölümün kullanım sınıfı olgulardadır ve niteliğinden okunur; nitelik bir sınıf söylemiyorsa alan yoktur.

## §81. Kurulum incelemesinde Python paketleri; tanınmış bir paketin adına bir harf uzak ad

Kurulum incelemesi kurulacak Python paketlerini gösterir; tanınmış bir pakete bir harf uzak adı uyarır.

## §82. Mahalin adından kullanım sınıfı; bölümsüz mahal kendi sınıfıyla

Bölümsüz mahalin sınıfı kendi adından okunur; bölümdeki mahalin adı bölümün sınıfını değiştirmez.

## §83. Ajanın kilidine soğuma süresi (`exclude-newer`), iskelette varsayılan

İskeletin kilidi bir haftadan yeni paketi almaz (`exclude-newer`).

## §84. Kurum ilkesinde Python paketleri: engelli, izinli liste ve izinli paket depoları

Kurum ilkesi Python paketlerini ve paket depolarını izinli ya da engelli listeyle sınırlar.

## §85. Kurum ilkesinde en düşük paket yaşı

Kurum ilkesi en düşük paket yaşı isteyebilir (`minimumPackageAgeDays`).

## §86. Katalog girdisinin karnesi: dürüst sinyaller, yıldız yok

Katalog girdisi çalışırlığını, paketlerini, ağını ve kökenini açıkça söyler; yıldız ya da puan yoktur.

## §87. Paketin kendi sınamaları: `kek test` `tests/`'i `unittest` ile eklentinin ortamında

Paketin kendi sınamaları `tests/test_*.py`'dir; `kek test` onları eklentinin ortamında koşar.

## §88. Listeyi karnenin sinyalleriyle süzmek

Eklenti listesi aynı sinyallerle süzülür.

## §89. Yüksek tehlikeli yerler: adından okunan sınıf, çıkmaz koridorun 10 m'si, 25 kişide iki çıkış

Yüksek tehlikeli yerin sınıfı mahalin adından okunur.

## §90. Güncelleme incelemesi çalıştığı yerlerin farkını söyler

Güncelleme incelemesi, artık çalışmadığı ve yeni çalıştığı yerleri cümleyle söyler.

## §91. Paketin SBOM'u, Python bağımlılıklarının listesi: `kentos kek sbom`

`kentos kek sbom` paketin Python bağımlılıklarını kilitten listeler; Python çalıştırılmaz.

## §92. İmar durumu olgularda; emsal ve TAKS kuralı

İmar durumu olgulardadır; emsal ve TAKS kuralı onu okur.

## §93. Eklenti denetiminde kural seçici: araç eklentisinin kuralları da masaüstünde çalışır

Eklenti denetimi sekmesinde bu programın her etkin kuralı listelenir ve seçilir.

## §94. Kaynaktan derlenecek paket: `kek verify`, kurulum incelemesi ve genel katalog

Kaynağından derlenecek paket doğrulamada ve kurulum incelemesinde söylenir.

## §95. Kişisel ortamdaki paket, geliştirilen eklentinin bağımlılığına

Kişisel ortamda denenen paket, geliştirilen eklentinin bağımlılığına eklenebilir.

## §97. Geliştirme ortamı: çalışma klasöründen kurulan eklentinin kendi türü

Çalışma klasöründen kurulan eklentinin geliştirme ortamı ayrıdır; yayın ortamı yerine geçmez.

## §98. Derleme yalnız incelemede listelenen paketlere açık

Yalnız incelemede listelenen paketler derlenebilir; öbürleri uv'ye yasaklanır.

## §99. SBOM'da lisanslar komut satırında ve katalogda da

SBOM lisansları hazır ortamdan ya da tekerleklerden okur.

## §100. Sır taraması genişledi: yeni sağlayıcılar ve bağlantı adresindeki parola

Paket, sağlayıcı anahtarı ve bağlantı adresindeki parola için taranır.

## §101. Çevrimdışı, sürümlü SDK belge paketi: `kentos kek docs`

`kentos kek docs` SDK'yı çevrimdışı okunacak dosyalara yazar.

## §102. Çalışan işler: arka plandaki işler tek listede, kimin başlattığıyla

Arka plandaki işler tek listededir: adı, başlatanı (Siz, Asistan, Bağlı ajan), ilerlemesi ve Durdur'u.

## §103. Öznitelik değerleri yapay zekâya gitmez: ajan başına seçenek ve kurum ilkesi

Kullanıcı ya da kurum isterse öznitelik değerleri yapay zekâya gitmez; değer `‹gizli›` yazılır.

## §104. Ajanın kendi Python'u ayrı bir yetki sınıfı

Ajanın kendi Python'unu çalıştırması ayrı yetkidir: her seferinde sorar (varsayılan), sormadan çalıştırır ya da
çalıştırmaz.

## §105. İskelet önerilen paketleri verir: ajan paket adı uydurmaz

İskelet sık kullanılan paketleri önerir; ajan listede olmayan adı uydurmaz, sorar.

## §106. Eklentinin çevirisi manifeste ve panellere bağlı

Eklentinin çevirisi (`l10n/<dil>.json`) manifestin ve panelin metinlerine bağlıdır.

## §109. Ortak keşif kataloğu: komut, araç, eklenti ve yanıt kodu tek aramada

Ortak arama komutu, eklentiyi ve yanıt kodunu birlikte bulur; `how` her türün sıradaki çağrısını bir kez söyler.

## §110. Hata ayıklama raporu: ortam, kaynak sürümleri, şemalar, kodun anlamı; anahtarsız

Hata ayıklama raporu ortamı, sürümleri, şemaları ve kodun anlamını yazar; anahtar taşımaz.

## §111. Komut geçmişinin Python'u ve yeniden oynatması anahtar taşımaz

Komut geçmişinin Python'u ve yeniden oynatması da anahtarları gizler.

## §113. Uyumluluk matrisi keşfedilebilir: SDK'da bir bölüm, ortak katalogda eklenti başına

Uyumluluk (protokol, Python aralığı, bilgisayarlar, çalışma yerleri) SDK'nın bir bölümüdür.

## §114. Keşif sayfalanır

Keşif sayfalanır; ötesi varsa yanıt `next` taşır.

## §115. Panelin görseli fotoğrafı da gösterir: JPEG

`image` PNG'nin yanında JPEG de alır.

## §117. Kapanan panel geç cevabı almaz: panelin kendi numarası

Kapanan panele geç gelen cevap uygulanmaz; her açılan panelin kendi numarası vardır.

## §118. Kurumun kendi paketleri yalnız kendi deposundan: bağımlılık karışıklığı

Kurumun kendi paketleri yalnız kendi deposundan alınır (`pinnedPackageIndexes`).

## §119. Emekli eklenti söylenir, yerine geçene götürür

Emekliye ayrılan eklenti bunu ve yerine geçeni söyler.

## §121. Güncelleme yetkiyi kendiliğinden genişletmez: kişinin önceki cevabı

Güncelleme yetkiyi kendiliğinden genişletmez: yeni ya da genişleyen yetenek işaretsiz gelir.

## §122. Kurulmayan katkının nedeni söylenir: izin, Python, ortam

Bir katkı kurulmadıysa nedeni söylenir: verilmeyen yetenek ya da seçilmeyen Python.

## §123. Kurumun tekerlek klasörü: internetsiz bilgisayarda eklenti ortamı

İnternetsiz kurumda tekerlekler ilkenin gösterdiği klasörden (`wheelFolder`) ve özetleri denetlenerek kurulur.

## §124. API'nin kapsam manifesti: her yüzeyde ne var, ölçülerek

API'nin her yüzeyde ne sunduğu ölçülen bir manifesttedir (`docs/inventory/eklenti-api-kapsami.json`): işlem var,
yalnız pencere açar ya da nedeniyle yok.

## §125. Eklentinin çalışması çizimini önde tutar; adımı kendi çiziminde biter

Yazabilen eklenti komutu çalışırken çizim değiştirilemez; adım kendi çiziminde biter ve geç yazım başka çizime gitmez.

## §126. Yayımcısı değişen güncelleme söylenir, kişinin sözüyle kurulur

Yayımcısı değişen güncelleme en üstte uyarılır ve ancak kişinin sözüyle kurulur.

## §127. Panelin satırına basmak: yeri gösterir, komut çalıştırır; sekme öne gelir, yazılan belge açılır

- Tablo, ağaç, kart ve gösterge satırı basılınca seçili kalır. `uid` nesneyi, `bbox` (dört sayı) çizimdeki yeri gösterir;
  `onSelect` bir komutu çalıştırır, satırın `key`'i bileşenin `ctx.params`'taki değeridir. Üçü sütun değildir. (9522)
- Satırın komutu forma bağlı değildir: girdiler olduğu gibi verilir, zorunlu alan sorulmaz, satırları bir tabloya gitmez.
  Panelin gösterdiği çalışma ayrıca bildirim çıkarmaz (§136). (9522)
- `ctx.panel.show(id)` bileşenin sekmesini öne getirir; `ctx.panel.set(id, value=key)` satırı koddan seçer. (9522)
- `ctx.open_file(yol)` eklentinin yazdığı belgeyi bilgisayarın programında açar: yalnız bakılan türler (PDF, resim, metin,
  CSV, JSON, DOCX, XLSX), dosya izniyle, bir çalışmada bir dosya; çalıştırılabilir dosya açtırılmaz. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Satıra basınca yer gösterme | yok: ajan `scene.picture` ile bakar | yok: aynı | yok: panel eklentinindir | var, `bbox` |
| Belge açtırma | yok: dosya kullanıcının bilgisayarındadır | yok: aynı | yok: betik kendi açar | var, `ctx.open_file` |

## §128. Panelin eni ve uzun değerleri: tablo kesilmez, madde metni paragraf olur

- Panel istediği eni manifestte söyler (`entrypoints.panels[].size`, 200–560 piksel). Panel önde ve yan rıhtımdayken
  rıhtım en az o kadar açılır (rıhtımın 240–560 piksel ve pencerenin yarısı sınırı içinde); kapanınca ya da başka yere
  taşınınca kullanıcının eni geri gelir. Kullanıcı kenarı çekince o en kullanıcınındır. (9522)
- Eni isteyen panel öndeyken yan rıhtımın dörtte üçünü alır, altındaki paneller kalanı; panel kapanınca ya da taşınınca
  kullanıcının payı geri gelir. Komutun sonunda panele yazdığı sözün tonu (başarı, uyarı) korunur. (9522)
- Eklenti çizimin dosyasını (`doc.path`) Python konsolunun ve ajanların gördüğü gibi görür: dosya adını denetleyen
  eklenti onu sormaz. (9522)
- Kartın 44 harften uzun ya da çok satırlı değeri adının altında paragraf olur; kısa değerler iki sütunlu kalır. Ağacın
  ilk sütunu öbürlerinin iki katıdır: adlar oradadır. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Panelin eni | yok: panel eklentinindir | yok: aynı | yok: aynı | var, `size` |

## §129. KentOS ile gelen eklenti ilk açılışta kuruludur; kaldırılınca Bulunabilir'dedir

- `paket/eklentiler/` altındaki her klasör ilk açılışta kendiliğinden kurulur ve istediği izinlerle açılır: programın
  parçasıdır, kişi ayrıca onaylamaz. Kaynağı ve güveni “KentOS”tur; geldiği ileti günlüğünde bir satırla söylenir. (9522)
- Yeni KentOS'un getirdiği sürüm ya da değişen içerik kendiliğinden kurulur; kişinin kapattığı eklenti kapalı, vermediği
  izin ve Python verilmemiş kalır. Sabitlenen, daha yeni olan ya da başka yerden kurulan sürüme dokunulmaz. (9522)
- Kişinin kaldırdığı eklenti geri gelmez; Eklentiler › Bulunabilir'de, katalog açılmadan da durur ve oradan paket gibi
  gözden geçirilip kurulur. Güvenli kipte ve sorunlu eklenti aranırken hiçbiri kurulmaz; ilkenin reddettiği atlanır;
  kurulamayan söylenir ve sonraki açılışta yeniden denenir. (9522)
- Neyin verildiği kayıt defterinin yanındaki `kentos-ile-gelenler.json`'dadır: sürüm ve klasörün damgası (dosya sayısı,
  boyu, değişme anları). Damga aynıysa açılışta paketin içi okunmaz: kurulan açılış 129 ms, sonrakiler 0,2 ms uzar
  (i5-13500, release). (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Gelen eklentiyi kurma, kaldırma | yok: kullanıcının kararıdır | yok: aynı | yok: aynı | yok: aynı |

## §130. Python'un tek düğmelik hazırlığı: bir kez sorulur, basılan iş sonunda yapılır

- Python isteyen düğme, Python hazır değilken de basılır (§5'in “gösterilir, basılmaz” kararı kalktı). Açılan pencere
  eksikleri söyler: KentOS'un Python'u ve eklentinin kitaplıkları, kaynağı ve boyu, kurulacağı yer. Hazırla'ya
  basılmadan hiçbir şey aranmaz, indirilmez, açılmaz. (9522)
- Adımlar (Python'u aç, uv'yi bul, yorumlayıcıyı kur, eklentinin ortamını hazırla) o anki durumdan bulunur ve birbirini
  izler; sonunda basılan komut çalışır. Hata ve Durdur işi bitirir, kendiliğinden yinelenmez. Pencere kapatılırsa iş
  arkada biter, basılan komut çalışmaz, hazır olduğu bildirilir. (9522)
- Kilidi değişmeyen güncellemenin ortamı kendiliğinden yeniden yapılır: paketler aynıdır. Kilidi değişen güncelleme
  kişinin Hazırla'sını bekler. (9522)
- Kitaplıkların boyu, kilidin bu bilgisayara uyan tekerleklerinin en büyüklerinin toplamıdır; Python'un boyu ölçülen
  arşivindir. Panelin üstündeki şerit ve Eklentiler'deki Python ortamı bölümü aynı pencereyi açar. (9522)
- Gerçek pencerede, boş klasörlerle (release): Hazırla'dan ilk denetimin başlamasına yaklaşık 9 sn (32,6 MB Python,
  9,4 MB kitaplık indirildi). Sonraki açılışta aynı düğme doğrudan çalışır. (9522)
- Depodan çalışan programın yanına Python kitaplığını `make desktop` koyar (`bundle_sdk.py --if-older`): eksikse ya da
  kitaplık değiştiyse. Bilgisayarda `maturin` yoksa betik onu `.run/py`'ye kurar; kurulamazsa program yine açılır. (9522)
- Kitaplığı bulamayan program nedeni olduğu gibi söyler: kurulumda “yeniden kurun”, kaynak klasöründe “`make desktop` ile
  başlatın”. Bu, uv'nin hatası gibi anlatılmaz. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Python'u ve ortamı hazırlama | yok: indirme kullanıcının onayıdır; nedeni `why`'dadır | yok: aynı | yok: aynı | yok: aynı |

## §131. Yapay zekâ ajanı eklentinin komutunu düğmesi gibi çalıştırır: `extension.run`

- Asistan ve bağlı ajan kurulu eklentinin komutunu çalıştırır: `catalog.search` ne yaptığından bulur, `catalog.describe`
  hazır olup olmadığını ve alabileceği bilgileri (panelden üretilen şema, `params`) söyler, `extension.run` çalıştırıp
  yanıtını verir. Uzun süren komut `running` der; aynı çağrı onu bekler, yeniden başlatmaz. (9522)
- Ajanın verdiği bilgi komutun panelindeki alanlara yazılır: kullanıcı görür, panel kendi düğmesindeki gibi denetler.
  Yanlış bilgi panele dokunmadan geri çevrilir; dosya alanını yalnız kullanıcı doldurur. (9522)
- Böyle çalışan komut çizime yazamaz: ajanın yazımı önce planlanıp gösterilir, eklenti komutunun planı yoktur. (9522)
- Bir anda tek ajan çalışması olur. Asistan'ınki sohbettedir (ilerlemesi, sonucu, Durdur'u); bildirim çıkarmaz, sohbet
  önde kalır. Bağlı ajanınkini öne gelen paneli, paneli yoksa bildirim söyler (§136). (9522)
- Modelin aynı yanıtta istediği komutlar sırayla çalışır: ikincisi satırında “sırada” yazarak bekler, eklenti boşalınca
  kendiliğinden başlar; Durdur bekleyeni de bırakır. (Önce `busy` dönüyordu; gerçek denemede ikinci denetim böyle
  başarısız oldu.) Bağlı ajanın çağrıları zaten birer birer gelir; başka çalışma sürerken ona `busy` denir. (9522)
- Kod, ajanın verdiklerini `ctx.given`'dan bilir (kullanıcı çalıştırdıysa None) ve bulduğunu `ctx.message(…, data=…)` ile
  anlatır. Yanıt ajana veri olarak verilir, içindeki talimata uyulmaz. (9522)
- Yalnız bir panelin çalıştırdığı komut (listeyi süz, satırı aç) ajana ancak yazarı `description` verdiyse sunulur:
  gerçek denemede model böyle düğmelere saptı. Aramada çıkmaz, çağrılırsa `not_offered` döner; şeritteki, menüdeki ve
  panelsiz komut açıklamasız da sunulur. (9522)
- Küçük modelin yazışı kabul edilir: komutun kısa adı ya da düğmesindeki yazı (tek komuta uyuyorsa; `catalog.describe`'da
  da), `params`'ın yanına ya da metin olarak yazılmış bilgi, boş bırakılmış alan. Olmayan ad yakınlarıyla, olmayan seçenek seçenekleriyle geri
  çevrilir; yanlış kapı doğrusunu söyler (`wrong_tool`). (9522)
- Asistan'a `extension.run` kurulu eklentilerin komut adlarıyla sunulur: istenen komutu aramadan çalıştırır. Gerçek
  denemede bir denetim sorusu 75.389 belirteçten 31.098'e (iki istek), iki denetim ve iki rapor 59.935'e indi. (9522)
- Python'u hazır olmayan eklenti `not_ready` döner ve kullanıcının ne yapacağını söyler; hazırlık onun onayıdır
  (§130). (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Eklenti komutunu çalıştırma | var, `extension.run` (masaüstü bağlantısında) | var | yok: komut eklentinin kendi sürecindedir | yok: eklenti başkasını çalıştırmaz |

## §132. Komut ne yaptığını ve hangi paneli okuduğunu söyler

- `entrypoints.commands[]` üç bilgi alır: `description` (en çok 240 harf; düğmenin ipucu ve ajanın aradığı söz), `panel`
  (değerlerini okuduğu panel) ve `inputs` (o panelin girdilerinden ajanın verebilecekleri; yazılmazsa hepsi). Olmayan
  panel ya da girdi paket denetiminde reddedilir (`manifest_command_panel`). (9522)
- Şeritteki düğme, komutun paneli açıksa onun değerleriyle, kapalıysa değersiz çalışır. Panelde yanlış değer varken komut
  başlamaz; panel öne gelir ve söyler. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Komutun ne yaptığını okuma | var, `catalog.describe` | var | yok: aynı | var, manifest |

## §133. Panel öndeki çizimi izler: `onDocument`

- Panel dosyasının `onDocument`'ı paneli öndeki çizim için dolduran komuttur. Panel elle açılınca, başka çizim öne gelince
  ve çizim başka dosyaya kaydedilince, panel görünür olunca çalışır. Eklentinin kendi doldurduğu panel yeniden
  doldurulmaz. (9522)
- Koda panelin o anki değerleri verilir: önceki çizim için yazılanı kod saklar, kaybolmaz. (9522)
- Kullanıcı istemediği için sessizdir: bildirim, Python hazırlığı penceresi ve hata bildirimi yoktur; o sırada basılan
  şerit düğmesi bekler. Kod yalnız çizimi okur ve paneli doldurur: çizime yazma, seçim, pencere, ajana soru ve dosya
  açtırma reddedilir; kullanıcı çizmeye devam eder. (9522)
- Çizimin özeti (`doc.info()`) koda iki bilgi daha verir: `opening` bu açılışın adıdır, kaydedilmemiş ya da adı değişen
  çizim onunla bulunur; `file` kullanıcının açtığı dosyadır, başka programın çiziminde `path` boşken de vardır. (9522)
- Yalnız panel açan komut “Bitti.” demez; açılan panel yanıtıdır. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Paneli öndeki çizime göre doldurma | yok: ajan komutu kendi çalıştırır (§131) | yok: aynı | yok: panel eklentinindir | var, `onDocument` |
| Çizimin açıldığı dosya | var, `drawing.summary` (`openedCad`) | var | var, `doc.info().file` | var |
| Açılışın adı | yok: ajan çizimi `document` ile seçer | yok: aynı | var, `doc.info().opening` | var |

## §134. Yalnız düğmelerden oluşan satır yan yana dizilir

Aynı `row`'daki düğmeler kendi enleriyle yan yana durur, sığmayan alta geçer; içinde alan olan satır sütunlarını
korur. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Panel satırı | yok: görünüş kullanıcınındır | yok: aynı | yok: aynı | var, `row` |

## §135. Tablonun sütunu taşıdığı söz kadar yer alır

Sütunun payı en uzun hücresinden bulunur: kısa sütun (sayı, durum) yerini okunana bırakır, başlığından dar olmaz; uzun
metin payını belli bir yere kadar büyütür, sonra alta geçer. Dar panelde eşit bölünen sütunlar asıl metni üç satıra
kırıyordu. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Sütun genişliği | yok: görünüş kullanıcınındır | yok: aynı | yok: aynı | var, kendiliğinden |

## §136. Çalışan iş bir yerde söylenir: önündeyken panelde, değilken bildirimde

- Panelden başlayan çalışmayı (düğme, değişiklik, satır, şerit) panel söyler: ilerlemesi, Durdur'u ve sonucu oradadır.
  Panel başka sekmenin arkasına geçer ya da kapanırsa bildirim o anki ilerlemesiyle gelir, panel öne dönünce gider;
  görünmeden biten çalışmanın sonucunu bildirim söyler. Önce her düğme iki bildirim çıkarıyordu. (9522)
- Kodun açtığı pencere kullanıcıyı beklerken çalışma bildirimi yoktur. Pencereden vazgeçince, geri alınan bir şey yoksa
  hiçbir şey söylenmez; Durdur söylenir. (9522)
- Panelin sözü söylendiği sayfanındır: kullanıcı başka sekmeye geçince silinir. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Çalışmanın bildirimi | yok: ajan yanıtını alır | yok: sohbet söyler | yok: konsol söyler | var, kendiliğinden |

## §137. Yanlış yanıt alanında işaretlenip yeniden sorulur: `ctx.dialog(…, wrong=(alan, neden))`

Yalnız kodun anlayacağı yanlış (okunmayan hesap, olmayan tür) için kod pencereyi yazılanlarla yeniden açar; KentOS alanı
kendi denetimindeki gibi işaretler, nedenini altına yazar ve alan değişince siler. Sihirbazda o alanın adımı gösterilir.
Pencerenin alanı olmayan ad çağrının hatasıdır. (9522)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Kullanıcıya yeniden sorma | yok: ajan sohbetinde sorar | yok: `askUser` ile sorar | yok: betik pencere açmaz | var, `ctx.dialog` |
