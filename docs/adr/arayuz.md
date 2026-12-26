# Arayüz

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Ölçü ve görünüş kuralları
[DESIGN.md](../../DESIGN.md) belgesindedir.

## Kabuk ve ayarlar

- Tek kabuk şerittir: menü çubuğu, araç çubuğu ve kayan araç kutusu yoktur. (0155 §1)
- Bileşenler KentOS UI'dadır (`crates/ui`); uygulama onları kullanır, kendi kopyasını yazmaz. (0016)
- Komutun adı, ikonu ve yeri katalogdan gelir; kabuk komutları oradan okur. (0017, 0054)
- Ayar tiplidir. Sıra varsayılan, kullanıcı, cihaz, oturumdur; en özel katmanın geçerli değeri istenen değerdir.
  (0023)
- Yerleşim `yerlesim.json`'da saklanır; okunmayan alan varsayılanını alır, yazma son değişiklikten 250 ms sonradır.
  (0115)
- Proje son görünümünde açılır; görünüm bu bilgisayarda yeri başına saklanır. (0886 §5)
- Yeni proje ve proje ayarları taslak üzerinde çalışır. (0049)
- Uygulama menüsü, Başlangıç ve son dosyalar tek menüdedir; büyük yazıda menü kayar ve pencereye sığar. (0050, 0697)
- Tema, vurgu, yazı tipi, yazı boyu, köşe ve gölge ayardır; seçiciler örneğini gösterir. (0126, 0127, 0128, 0129)
- F4 ve F2 panelleri, tam ekran görünümü değiştirir; ikinci basış önceki düzeni geri koyar. (0058)
- Aç önce dosyayı sorar, sonra ekrandaki kaydedilmemiş değişikliği. (9347 §2)
- Önkoşulu eksik dosya eylemi kapalıdır ve nedenini söyler. (9342 §1)
- Seçime sığdır ve Katmana sığdır görünüm komutudur; görünüm ölçeği çizim ölçeğinden ayrı söylenir. (9343 §2)
- Bölünmüş görünümde her görünüm kendi ölçeğini yazar; bağ yok, merkez ya da ikisi birden seçilir. Görünüm ayarı
  çizimi değiştirmez. (0576)
- Kaydırmalı karşılaştırma iki görünümledir; üç ya da dört görünümde kapalıdır. (9337 §1)

## Şerit

- Sekmeler yaygın CAD düzenindedir: Giriş, Ekle, Açıklama, Parametrik, Görünüm, Yönet, Çıktı, Ek araçlar; sonra
  Mimari ve Belge ve teslim. Giriş'in grupları Çizim, Değiştir, Açıklama, Katmanlar, Blok, Özellikler, Yardımcı
  araçlar, Pano'dur. (9504)
- Bir komut Giriş'te ve uzman sekmesinde birlikte bulunabilir. Bir sekmede en çok 40 düğme görünür; köşe listeleri
  sayılmaz. (9504, 0622 §3'ün yerine)
- Dosya işleri uygulama menüsündedir. Hızlı erişim: Yeni, Aç, Kaydet, Farklı kaydet, Yazdır, Geri al, Yinele. (9504)
- Çizgi, yazı, ölçü, blok ve karışık seçimde ekrandaki sekme değişmez, seçimin sekmesi yanında durur. Tarama, resim ve
  Mimari'nin nesneleri kendi sekmesini öne getirir: araçları yalnız oradadır. (9504)
- Düğme yazılıdır: ikon ve ad birlikte görünür. (0622 §3)
- Seçim, türüne göre bağlamsal sekme açar; seçimin sayısını ve komutlarını da orası taşır. (0622 §4, 0089)
- Mimari'nin iki sekmesi vardır: Mimari (Duvar, Yerleştir, Mahal ve donatı, Düzenle, Proje) ve Belge ve teslim. (0658,
  9390)
- Ana araçlar en son küçülür; düğme kendi adı kadar yer tutar. (9300 §3)
- Grup büyük düğmelerden ve üçlü dolu küçük sütunlardan oluşur; tek düğmelik grup yoktur. (9390 §1)
- Seyrek araçlar grubun köşesindeki "Diğer ▾" panelindedir; bir komuta en çok iki tıkla ulaşılır. (9368, 9391, 9395)
- "Diğer ▾" yalnız şeritte yeri olmayan araçları ve grubun ayarını gösterir; görünen araç orada yinelenmez (sahibin isteği,
  26 Aralık 2026). Tek düğmeye katlanan grubun paneli bütün araçlarını gösterir: o zaman hiçbiri şeritte değildir. (9513)
- Bölünmüş düğmenin yüzü ailenin adını taşır, seçilen yol altında yazılır; yalnız menü açan düğmenin çizgisi yoktur.
  (9392, 9364 §3)
- Pasif düğme nedenini ve çaresini söyler; bütünüyle pasif grup katlanır. (9393)
- İkonlar tek ailedir: ızgarası, çizgi ağırlığı ve tam piksele oturması ölçülür. (9394, 8016)
- 12'den çok komutu olan menü uzundur; başında kendi araması durur. (9391)
- Dar pencerede sığmayan sekmeler "⋯" menüsündedir; açık sekme ve bağlam sekmeleri kalır. (8005)
- Hızlı erişim çubuğuna komut eklenir ve çıkarılır; şeridin sağ tık menüsü bunu yapar. (0117)
- F6 ya da tek başına Alt harf ipuçlarını açar; daraltılmış şerit çizimin üstünde açılır, çizim oynamaz. (0118)
- "Komut ara" önce takma ada, sonra ada göre sıralar ve komutun yerini gösterir. (0077)
- Şeridin ve ayar penceresinin aynı seçeneği aynı adı taşır. (9368)
- Görünüm sekmesi tema, zemin ve yazı seçimlerini taşır. (0051, 0064)

## Çizim alanı ve komut satırı

- Sağ tık menüyü açar; adımın seçeneği yoksa Enter'dır (Uygulama ayarlarında hep Enter yapılabilir). Shift ile sağ tık
  tek seferlik keneti açar. (9509, 0059'un yerine)
- Tek seferlik kenet seçildiği komut sürdükçe geçerlidir ve sonraki tıkta düşer. (0059)
- İstemin Enter seçeneği o aşamada ne yapacağını söyler. (0812)
- Aşama metni ve varsayılan değer okunur kalır; sığmayan seçenek Diğer menüsüne girer, kısalan açıklama ipucunda
  okunur. (0813)
- Değer beklenirken sahneye tıklama belgeye yazmaz ve aşamayı bırakmaz. (0814)
- İmleç işaretleri: komutta artı ya da seçme kutusu. Kuzey oku ve ölçek çubuğu çizimin üstündedir. (0110)
- Izgara (F7) yuvarlak dünya değerlerine oturur. (0080)
- Bilgi kartı ve ipucu çizimden taşmaz; uzun metin kendi genişliğinde kayar. (0082)
- Basış, bırakış ve tekerin yeri aynı olay teslimindeki son hareketin konumundan gelir. (0664)
- Kısayol tuşu metin kutusuna harf yazmaz; komut satırı ve hücre odaktayken de komut çalışır. (0683, 1086)
- macOS'ta ⌫, seçim varken ve komut sürmüyorken Sil'dir. (9364 §2)
- Günlük alt paneldedir: satırda saat, düzey ve ileti vardır; son ileti durum çubuğundadır. (0114)
- Ayrıntısı bilinmeyen bir değişiklik geçmişte "Çizim güncellendi" diye görünür. (0854)

## Öznitelikler ve katman paneli

- Öznitelikler ürün komutlarıyla yazar (`cad.entities.set`); kilitli nesne düzenlenmez. (0063, 0066)
- Değişmeyen nesne yazılmaz; değer alınmazsa gösterilene döner. (0063, 0066)
- Özellikler panelinin bölümleri sabit sıradadır: Genel, Geometri, Metin ve türün kendi başlıkları, Çeşitli; salt
  okunan satır kendi bölümündedir. (9509, 9254'ün yerine)
- Yapı elemanının kendi alanları önce gelir. (8005)
- Alt panelin Arama sekmesi nesnenin adında, yazısında, blok adında ve özniteliklerinde arar; Türkçe büyük küçük harf
  katlanır, `*` kalıptır. Satıra tıklamak nesneyi seçer ve ona yakınlaşır; yazılan koordinata gider. (0178 §1–§6)
- Uzunluk alanı birim ekini okur (`40 cm`); ölçü kesilmeden okunur. (0675, 0677)
- Satır bir birimdir: hücre değer sütununu doldurur, kısalan metin "…" ile biter ve ipucunda tamamı okunur. (0747,
  0748)
- Araç başlayınca panel kendi ayarlarının başına gelir. (0686)
- Yeni nesnenin rengi, çizgi tipi ve kalınlığı şeritten seçilir ve girdiye açıkça yazılır. (0089)
- Katman ağacı aranır (Türkçe harf kuralıyla) ve klavyeyle gezilir. (0075)

## Pencere ve bileşen

- Pencere boyutlandırılır, tam ekran olur ve boyunu hatırlar; hiçbir boyda ve yazı boyunda taşmaz. (0746, 0749)
- Uzun gövde kayar, başlık ve eylemler yerinde kalır. (0698)
- Girdi ve eylem düğmesi tek yüksekliktedir (`metrics::CONTROL`, 28); 22'lik boy yalnız satır içi düğmenindir. (0804
  §1) Satır 24'tür (`metrics::ROW`; 9519, 0804'ün “satır kontrolle aynı boydadır” kuralının yerine).
- Tablo kitin veri tablosudur: başlık bandı, satır çizgisi, bitişik hücre, sürüklenen sütun. (0805, 0938)
- Sekme daralmaz; sığmayan şerit kayar ve liste sunar. (0806)
- Tab ve Shift+Tab açık pencerenin içinde gezer; form öğeleri klavyeyle çalışır. (0400)
- Çizim alanlı pencere `Picture` görüntüleyicisini kullanır: yakınlaştırma yeniden üretmedir, resim kaydedilir. (0937)
- Yazılan her harf kendi karesinde çizilir. (0976)
- Kaydedilmemiş değişikliği olan düzenleyici sorarak kapanır: kaydetmeden kapat, vazgeç, kaydet ve kapat. (8006)
- Hakkında penceresi modülün adını, logosunu ve sürümünü gösterir; ikon ve logo tek kaynaktandır. (0819)
- Yaklaşık alınacak nesneler birincil düğmenin basışıyla kabul edilir; pasif düğme nedenini yanında söyler. (9405)
- Kullanıcının okuduğu metinde başka uygulama adı ve ADR atfı yoktur; bekçi sınaması denetler. (9304)

## Standart CAD düzeni (9504)

Başka bir CAD programından gelen kişi komut adlarını, tuşları ve şeridi bildiği yerde bulur (sahibin isteği, 26 Aralık
2026). Arayüzde başka programın adı geçmez.

**Kaynaklar:** AutoCAD 2026 yardımı, kökü `https://help.autodesk.com/cloudhelp/2026/ENU/`: kısayol tuşları
`AutoCAD-Customization/files/GUID-B6A9C126-230D-47F5-8973-464BC80E3736.htm`, takma ad dosyası
`AutoCAD-DidYouKnow/files/GUID-D2B4BF16-B1F7-4EF2-89AF-88ACE85FAD73.htm`, komut penceresi
`AutoCAD-Core/files/GUID-BB0C3E79-66AF-4557-9140-D31B4CF3C9CF.htm`. Yardım takma ad listesinin kendisini yazmaz; liste
herkese açık üç kopyanın karşılaştırılmasından çıkarıldı. Türkçe sekme ve grup adları KentOS'un çevirisidir, resmî bir
Türkçe sürüm yoktur.

| Kanal | Var/yok | Gerekçe |
|---|---|---|
| Masaüstü | var | ad, tuş ve şerit |
| Python, MCP, ajan, eklenti | yok | komutlar anlamsal kimliğiyle çağrılır; ad ve tuş yalnız arayüzündür, yapılan iş değişmez |

## Sekmeler, Özellikler ve ekran (9509)

Kaynak aynı yardımın kullanıcı arabirimi, Properties paleti, durum çubuğu, sağ tık menüsü ve bağlamsal sekme
sayfalarıdır (9504'teki kök).

- **Özellikler paleti:** adı ve komutu Özellikler'dir; “öznitelik” yalnız blok özniteliğidir. Karışık değer
  `*DEĞİŞİK*` yazar. Seçim yokken ilk bölüm yeni nesnelerin güncel değerleridir ve oradan değişir. Yay, elips ve
  yardımcı çizginin merkezi, yarıçapı, açıları ve taban noktası düzenleme komutuyla yazılır.
- **Şeritteki katman, renk, çizgi tipi ve kalınlık listeleri** seçiliye uygulanır, seçim yokken günceli kurar. Katman
  satırındaki açık, dondurulmuş ve kilit işaretleri kendi başına basılır; liste açık kalır. Saydamlık ve çizgi tipi
  ölçeği yalnız seçiliye uygulanır: yeni nesne onları katmanından alır.
- **Çizim sekmeleri** tek çizimde de görünür; sağ tık menüsü vardır. Pafta sekmesinde × yoktur; paftayı silmek sağ tık
  menüsündedir ve geri alınır.
- **Süren işin sekmesi:** tarama, dizi, metin düzenleyici ve blok düzenleyici sürerken kendi sekmesi öne gelir, bitince
  şerit geri verilir. Araçlarınki o adımın seçeneklerinden kurulur, ayrı bir liste tutulmaz. Başka sekmeye geçen, iş
  bitene dek orada kalır. Bağlamsal sekmeler ayarı kapalıysa öne gelmez, yanda durur.
- **Parametrik** iki gruptur: Geometrik ve Boyutsal. Yalnız adı yazılı yöntemlerden oluşan liste, öbür yöntemlerle
  kendiliğinden doldurulmaz.
- **Durum çubuğu**: MODEL (paftada KÂĞIT) düğmesi yardımcıların önündedir; yardımcılar alışılmış sıradadır, türü ya da adımı olanın ▾ listesi vardır.
  ☰ hangi hücrelerin görüneceğini seçer. Dik açı ve Saydamlık kapalı gelir.
- **Çizim alanında** sol üstte görünüm denetimi (`[−] [Üst] [2B çizgi]`), sağda gezinme çubuğu durur; ikisi de
  Görünüm'den kapanır.
- **Sağ tık menüsü** boştayken: yinele, Son girdiler ▸, Pano ▸, Yalıt ▸, düzenleme ya da gezinme, Bul ve değiştir, en altta seçim
  varsa Özellikler, yoksa Uygulama ayarları.

| Kanal | Var/yok | Gerekçe |
|---|---|---|
| Masaüstü | var | sekme, palet, menü, çubuk |
| Python, MCP, ajan, eklenti | yok | yalnız yerleşimdir; paletin ve listelerin yazdığı her değer var olan komuttan gider (`cad.entities.set`, `cad.entities.edit`, `cad.layers.edit`), kanallar onu zaten çağırır |

## Sıkı yan paneller ve tablo başlığı (9519)

Sahibin isteği (26 Aralık 2026): sağdaki paneller kaba duruyor, katman tablosu yana kayıyor, tablonun başlığı arayüzün
kalanına aykırı.

- **Ölçüm (320 px panel, önce ve sonra):** katman tablosunun ilk satırından önce 121 px kontrol vardı, 65 px kaldı; on iki
  sütunun toplamı panelin iki katından genişti, şimdi hiçbir panel genişliğinde yatay çubuk çıkmaz.
- **Satır 24 px'tir** (28'di): tablo, ağaç, özellik ızgarası, açılır liste. Girdi, düğme ve sekme şeridi 28 kalır.
- **Tablo başlığı** özellik ızgarasının bölüm başlığıyla aynı zemindedir; yazısı ikincil tonda, ayraçları kısa ve
  sessizdir. Bütün tablolar bu başlığı kullanır.
- **Katman tablosunun sütunları panele sığar.** Yer ihtiyaç sırasıyla verilir: ad, durum, açık, dondur, kilit, renk örneği,
  yazdır, istenen öğe sayısı ve kenet, rengin adı, çizgi tipi, kalınlık, saydamlık, açıklama, yeni pencerede dondur.
  Sığmayan sütun seçili kalır, panel genişleyince görünür; dipteki “+n sütun” ve başlığın menüsü bunu söyler. Bütün değerler
  satırın sağ tık menüsünden de değişir. “Panele sığdır” kapatılınca her sütun kendi genişliğindedir ve tablo yana kayar.
  Tercih bu bilgisayarındır (`fit:` anahtarı); önceki yerleşim sütunları ve sırasıyla okunur, genişlikleri yenilenir.
- **Katmanlar'ın ve Bloklar'ın düğmeleri** arama satırındadır. Yeni grup, blok ve dizi arama, içe ve dışa aktarma, temizleme
  `⋯` menüsündedir; komutları aynıdır.
- **Kaydırma çubuğu** nötr tondadır, vurgu rengine yalnız üzerine gelince geçer.

| Kanal | Var/yok | Gerekçe |
|---|---|---|
| Masaüstü | var | görünüm |
| Python, MCP, ajan, eklenti | yok | yalnız görünüştür; komut, veri ve sonuç değişmedi |
