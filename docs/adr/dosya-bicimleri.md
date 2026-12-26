# Dosya biçimleri: DWG, DXF, KentOS belgesi, PDF, NCZ ve paket

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Kaydet yalnız DWG ve DXF yazar
(9501, 9502); içlerindeki KentOS belgesinin bayt düzeni [kcad-v2.md](../specs/kcad-v2.md)'dedir.

## Proje dosyası (9502)

- Proje dosyası yalnız DWG ya da DXF'tir: Kaydet, blok yazma, paket ve yayın klasörü bu ikisini yazar.
- KentOS belgesinin kodlaması iç kodlama olarak kalır: Kaydet'in yazdığı DWG ve DXF onu taşır (9501), kurtarma kopyası
  (`*.kurtarma`) onunla yazılır. Python'un `to_bytes` ve `from_bytes`'ı bellekteki durumdur, dosya değildir.
- Ortak durumların kaynak çizimleri bağımsız üreteçlerin yazdığı belgelerdir (`fixtures/**/*.kcad`); kullanıcının açtığı
  hâlleri yanlarındaki `.dxf`'tir (`cargo run -p kentos-headless --example ornek_dxf`).

| Kanal | DWG ve DXF aç, kaydet |
|---|---|
| Pencere | var |
| Python (`Document.open`, `save`) | var |
| MCP (`drawing.open`, `drawing.save`) | var |
| Eklenti | yok: dosya işleri eklentiye kapalıdır |

## KentOS belgesinin kodlaması

- Sürümlü binary anlık görüntüdür; içinde sorgu dizini ya da işlem günlüğü yoktur. (0011)
- Yük KentOS CBOR profilidir ve belirlenimlidir: en kısa tam sayı, sıralı anahtar, float her zaman binary64. Okuyucu
  katıdır; bilinmeyen zorunlu uzantı açık hatadır. (0025)
- Sınırlar: yük 2³⁰ bayt, derinlik 64, dizi ve eşlem 2²⁴ öğe. (0025)
- Belge şeması 257'de donmuştur. Paylaşılan belgenin yeni alanı ya da türü adlı zorunlu uzantıyla (`kentos.<konu>`), modül
  ya da eklenti verisi kendi modül sürümüyle gelir; yazıcı uzantının adını yalnız içerik varsa yazar. (9404)
- Kayıtta dosya kodlandıktan sonra geri çözülüp özgün belgeyle karşılaştırılır; nesneler tipli sütunlarla geçer. (0030)

## Bütün okuyucular ve yazıcılar

- Okuyucu ve yazıcı saf Rust crate'idir (`kentos-formats`). Hiçbir girdi paniğe yol açmaz; girdinin çarpımıyla büyüyen iş
  sınırlanır ve sınıra varılınca raporda söylenir. (0009)
- Yazıcı geri okununca aynı float64'ü veren en kısa ondalığı yazar. (0009)
- Okuma ve yazma arayüz iş parçacığında koşmaz; dışa aktarma kaydetme değildir, kaydedilmemiş durumu değiştirmez. (0048)
- Alınmayan her şey türü, sayısı, nedeni ve örnek kaynağıyla (tanıtıcı, satır) raporlanır. (0587)
- Okuyucunun birim, düzlem, blok, katman ve kâğıt kararları raporun yapılı bir bölümündedir. (1010)
- Çoklu çizginin kaybı (genişlik, düşey kenar) açık kabul ister; kabul “Kabul et ve içe aktar” düğmesinin basışıdır.
  Pasif düğme nedenini yanında söyler. (0588, 9405)
- Aç, yeni proje gerektirmeden DWG, DXF ve NCZ açar; dış dosya kendi çiziminde açılır ve ilk kayıt
  yeni bir dosya adı sorar. (0624, 9501)
- Dışa aktarma kaybı denetimi (`file.exchange.check`) dosyayı bir kopyadan yazıp boş bir kopyaya geri okur; köşe konumu,
  eğri biçimi, uzunluk ve alan ayrı ölçülür, anlamsal kayıp ayrıca sayılır. Açık çizim değişmez. (1660, 1096)
- Denetim blokların, tabloların ve ilişkilerin değişmesini de söyler; destek matrisi (`file.exchange.matrix`) biçimlerin ne
  koruduğunu özellik özellik gösterir. (2380, 1880)
- Seçili nesneler kimlikleri, katmanları, blokları ve kitaplık öğeleriyle başka çizime verilir ve alınır. (0193)

## Birim

- Dosyanın birimi bir kez uygulanır: koordinat, kot, yarıçap, yazı boyu ve iç içe blok aynı çarpanla gelir. Kotlu bloğun
  yükseltilmiş yerleştirmesi patlatılır, düz bloğunki blok kalır. (2100)
- Birimi bilinmeyen dış çizim kendiliğinden yerleştirilmez: birim seçilene kadar “Bu birimle aç” pasiftir ve pencere
  çizimin metre olarak boyunu gösterir. Python ve MCP aynı yolu `fileUnit` ile kullanır. (0818 §1)
- Kullanıcı bilinen bir uzunluk verebilir (`scaleReference`); önizleme ve yazma aynı hesaptandır. (0621)
- Her blok tanımı kendi birimiyle normalleştirilir. (0589 §2, 0257)
- Metreden başka birim bildirip koordinatları ülkenin ölçme ızgarasında olan dosya metre okunur; koordinat sistemi
  atanmaz, birim masaüstünde sorulur. (9210)
- Yazılarının ortanca boyu bildirilen birimde milimetrenin altında kalan dosya da metre okunur ve sorulur; bildirilen birim
  raporda kalır. (9213)
- İçe aktarma koordinatları istenirse projenin sistemine taşır. (1109)

## DWG ve DXF'e kaydetmek (9501)

- Kaydet ve Farklı kaydet DWG ve DXF yazar; yeni çizimde ilk önerilen DWG'dir. Dosya iki şeyi birlikte taşır: her
  programın okuduğu sıradan nesneler ve kök sözlüğün `KENTOS` sözlüğünde KentOS belgesinin bütün baytları (`BELGE` künyesi ve
  256 KiB'lik `BELGE_0001`… parçaları). `BAG`, çizimin her nesnesinin dosyadaki kayıtlarının tanıtıcılarıdır (9510).
- Künyede çizimin dosyadan geri okunan hâlinin özeti durur (sayılar 7 ondalıkla). Açarken özet yeniden hesaplanır: aynıysa
  belge KentOS verisidir ve birebir döner; değişikse çizim başka programın bıraktığı hâliyle açılır ve bu söylenir.
- Kayıt yazılanı geri okur: çizim de belge de tutmazsa dosyaya dokunulmaz. Önceki dosya `<ad>.bak` olarak kalır. Var olan DWG
  sürümünü korur, yeni DWG 2018 biçimindedir (AC1032).
- Kaydet, çizimin açıldığı dosyanın içine yazar (9510). Çizimin açılmadığı başka bir DWG ya da DXF'nin, açıldıktan sonra
  başka programda değişen dosyanın ve içine yazılamayan dosyanın üzerine yazmaz (`source_overwrite`). Farklı kaydet kaynağın yanında “<ad> (KentOS)” önerir. NCZ yalnız okunur.
- Öbür programların eksik ya da farklı göreceği veriler türleriyle bir kez, liste değişince yeniden söylenir; Python ve MCP'de
  cevabın `report`'undadır.
- Çizgi tiplerinin ve yazı stillerinin gömülü SHX dosyaları çizimin yanına yazılır. Yazılamayanı (bozuk dosya, dosyada
  olmayan şekil, klasörde aynı adlı başka dosya) kayıt durdurmaz: atlanır ve raporda söylenir, çizim onu kendi içinde korur.
  Dışa aktarma aynı durumda reddeder.
- Dış başvurunun kendi nesneleri DWG'ye yazılmaz, yalnız adı ve yolu yazılır; yazım denetimi onları saymaz.
- Ölçüm (26 Aralık 2026, release, 13th Gen Intel(R) Core(TM) i5-13500, 100.000 çizgi; tek koşu): DWG kaydet 2,2 sn, aç 0,8 sn, 3,8 MB; DXF kaydet
  1,3 sn, aç 0,6 sn, 33 MB. Kayıt arayüz iş parçacığında koşmaz ve durdurulur. (`cad_save::timing`)
- Kurtarma kopyası KentOS belgesinin kodlamasıyla yazılır. Dışa aktarma ayrı iştir ve KentOS belgesini taşımaz.
- Sınama: `fixtures/kcad/v2`'nin bütün çizimleri DXF ve DWG'ye yazılıp birebir geri açılır; kodekle üç sürümde yeniden kaydedilen
  sekiz çizim de belgesini korur. Başka bir CAD programında denenmedi (DWG-07).

| Kanal | Aç | Kaydet | Yol |
|---|---|---|---|
| Arayüz | var | var | `cad_open::open_in`, `cad_save::make` |
| Python | var | var | `Document.open`, `Document.save` (`Session`) |
| MCP ve ajan | var | var | `drawing.open`, `drawing.save` (`Session`) |
| Eklenti | yok | yok | dosya işleri eklentiye kapalıdır (§9.2) |

## Öbür programların kendi nesneleri (9503)

Kaynak: DXF başvurusunun IMAGE, IMAGEDEF, WIPEOUT, SPATIAL_FILTER, MTEXT ve VIEW grupları; sahibin isteği “DWG ile uyumsuz
olanı uyumlu kılacak bir teknik geliştir” (26 Aralık 2026).

- Resim IMAGE olarak yazılır (IMAGEDEF, IMAGEDEF_REACTOR, ACAD_IMAGE_DICT, RASTERVARIABLES): yeri, boyu, dönüşü, aynası,
  kırpması ve saydamlığı (solma, tam yüzde). Bağlı resim yolunu korur. Gömülü resim çizimin yanına
  `<ad>-<içeriğin SHA-256'sının ilk 8 basamağı>.png|jpg` olarak yazılır. O adda başka bir dosya varsa o dosya
  değişmez: dışa aktarma reddedilir (`picture_file_conflict`), Kaydet ise resmi dışarıda bırakıp çizimi yazar ve söyler.
- IMAGE piksel boyunu ister: bağlı dosya bulunamazsa yalnız çerçevesi yazılır ve söylenir. Göreli yol, yazılan dosyanın
  klasöründen aranır; öbür programlar da oradan arar.
- Okurken IMAGE bağlı resimdir. Dosyası adlandırılmamış, PNG ya da JPEG olmayan, eğik, kenarları dik olmayan, dışı gösterilen ve blok
  içindeki resim çerçeve kalır, nedeni söylenir.
- Maske WIPEOUT olur; her parçası ayrı WIPEOUT'tur, yayı çizildiği noktalarla yazılır. Adalı maskeyi biçim taşımaz: sınırı yazılır,
  söylenir. Çerçeve bütün dosyada tek ayardır: biri gösteriyorsa hepsi gösterir (kırpmanın çerçevesi de, `$XCLIPFRAME`).
- Kırpılmış yerleştirme ve dış başvuru SPATIAL_FILTER taşır. Biçim yalnız içi gösterir: dışı gösteren kırpma, bloğun sınırın üstünü ve
  altını gösteren iki yerleştirmesi olur; KentOS tek yerleştirme olarak geri okur.
- Zeminli tek satırlı yazı MTEXT olur (90, 63, 45); TEXT'in zemini yoktur. KentOS yine tek satırlı yazı okur.
  DWG 2000 ve öncesinde MTEXT'in de zemini yoktur: söylenir.
- Nesnenin ilk web adresi köprüdür (`PE_URL`); adlı görünümler VIEW kaydıdır, yalnız yazılır.
- KentOS'un kendi sayıları nesnenin genişletilmiş verisindedir ve yalnız dosyanın nesnesi hâlâ onları söylerken kullanılır.

| Kanal | Yaz | Oku | Yol |
|---|---|---|---|
| Arayüz | var | var | `cad_save::make_in`, DXF/DWG dışa aktar; `cad_open::open_in` |
| Python | var | var | `Document.save`, `file.export.dxf`, `file.export.dwg` |
| MCP ve ajan | var | var | `drawing.save`, aynı komutlar |
| Eklenti | yok | yok | Dosya işleri eklentiye kapalıdır |

## Açılan dosyanın içine kaydetmek (9510)

Kaynak: DXF başvurusunun nesne, sözlük ve öznitelik (ATTRIB, ATTDEF: 70, 280, gömülü MTEXT) ve görünüm penceresi (VIEWPORT:
12, 17, 45, 51) grupları.

- Açılan DWG ya da DXF, çizimin temelidir. Kayıtta açılıştaki çizim ve şimdiki çizim aynı yazıcıyla yazılıp kayıt kayıt
  karşılaştırılır; yalnız fark dosyaya girer. KentOS'un okumadığı nesne, sözlük, genişletilmiş veri, başlık değişkeni ve
  tablo kaydı olduğu gibi kalır; değişen kaydın KentOS'un bilmediği grupları da kalır. Tanıtıcılar ve dosyanın sürümü korunur.
- DWG'de karşılaştırma kodeğin verdiği DXF metninde yapılır; değişen kayıtlar tanıtıcılarıyla çözülmüş DWG'ye taşınır.
  Kodeğin kendi ürettiği üç kayıt (tablo stilinin hücre stili eşlemesi, sözlüğü ve `ACDB_RECOMPOSE_DATA`) aynı içerikle
  yeni tanıtıcı alır.
- Değişmiş sayılan nesne bütünüyle yeniden kurulmaz: yalnız katmanı değişenin yalnız katmanı yazılır. Açarken parçalarına
  ayrılan nesne (eşit olmayan ölçekli blok, hücreleri okunmayan tablo) parçası düzenlenince parçalarıyla yazılır.
- İçine yazmak için dosyanın 2000 biçiminde ya da sonrasında olması, her kaydında tekil tanıtıcı bulunması ve tablolarıyla kök
  sözlüğünün tam olması gerekir. Değilse dosya yalnız okunur, Farklı kaydet istenir. Kayıtta fark dosyaya giremezse dosya
  bütün yazılır, neden raporda söylenir. Önceki dosya `<ad>.asil.bak`'tır (adı doluysa `<ad>.2.asil.bak`…): içindeki okunmayan
  veriler yalnız orada kaldığı için sonraki kayıtlar ona dokunmaz (9516). Öbür kayıtlarda önceki dosya `<ad>.bak`'tır.
- Kapalı çoklu çizgi, bloktaki de, tek kapalı nesne olarak açılır; sınaması bütün örnek dosyalarda koşar.
- Ölçüm (26 Aralık 2026, release, 13th Gen Intel(R) Core(TM) i5-13500, 190.000 nesne, 20.000'i öznitelikli blok, üç
  düzenleme; tek koşu): 40 MB DXF 1,8 sn'de açılır, 4,8 sn'de içine kaydedilir; aynı çizimin 9,3 MB DWG'si 2,3 sn'de açılır,
  9,2 sn'de kaydedilir ve içindeki KentOS belgesiyle 19,1 MB olur. Açma, kaydetme ve karşılaştırmanın en yüksek belleği DXF'te
  1,4 GB, DWG'de 1,7 GB'tır.
- Gruplar da kayıt kayıt girer: yapılan grup dosyanın ACAD_GROUP sözlüğüne eklenir (yoksa sözlük kurulur), üyesi, adı ya da
  açıklaması değişenin yalnız o parçası değişir, dağıtılanın kaydı ve üyelerindeki bağı kalkar. Değişmeyen grup ve grubun
  KentOS'un okumadığı üyeleri olduğu gibi kalır.
- Ölçüm: `scripts/cad/kept.py` (`crates/native/headless/examples/kept.rs`) depodaki 218 DWG ve DXF'i açıp kaydeder, kayıtları
  tür tür karşılaştırır, DXF'i ezdxf'in denetiminden geçirir; `--against` önceki ölçümle dosya dosya karşılaştırır.
  İçine yazılabilen 42 dosyanın (5 DWG, 37 DXF) 11.824 kaydından düzenlemesiz kayıtta 11.782'si olduğu gibi kalır; kalan 42'si
  her dosyanın KentOS belgesini adlandıran kök sözlüğüdür. Üç düzenlemeden sonra 11.715'i kalır. ezdxf denetiminde
  kaynağından kötü çıkan dosya yoktur. Kalan dosyaların 153'ü eksik tablolu ya da tanıtıcısız küçük örnektir, yalnız okunur;
  21'i KentOS'un kaynaksız kendi dosyasıdır, bütün yazılır; ikisi okunamaz (biri kesik, biri AC1033).
- Her nesne türünden bir tane taşıyan çizim (`scripts/fixtures/dxf_kinds_drawing.py`, 65 tür) DXF'in altı sürümünde ve
  kodeğin yazdığı yedi DWG sürümünde kök sözlük dışında bütün kalır. DWG'yi yazan da okuyan da aynı kodektir: bu ölçü
  kodeğin iki yönde birden yaptığı yanlışı görmez.
- Başka programların yazdığı 35 DWG'de (kodeğin sınama dosyaları, R14–2018, depoda durmaz) düzenlemesiz kayıtta kodek şunları
  değiştirir: tarih değişkenleri 1 ms geriler, boş çizimin `$EXTMIN`/`$EXTMAX`'ı 0 olur, sınıfların kullanım sayısı yeniden
  sayılır; açıklama ölçekli nesnelerde 2004 biçiminin MTEXT'i tanımlı yüksekliğini (46, genişletilmiş veride kalır), 2007
  biçiminin MULTILEADER bağlamı kılavuz çizgisinin çizgi tipini ve ok boyunu yitirir.
- Kodeğin `59c3e8e1`'den `32197fc9`'a geçişi aynı dosyalarda ölçüldü: önceden kalan her kayıt yine kalır, kötüleşen dosya
  yoktur; DWG başına 42 başlık değişkeni daha okunur ve kalır. Çevremizdeki üç düzeltme yerinde kalır, kodekte aynı kusur
  sürer: sabit genişliğin köşelere yazılması, R14 nesnesinin kalınlığı, SAB dönüşümünün okunması. (9510, 9512)
- Başka klasöre kaydedilen çizimin göreli resim bağları yeni klasöre göre yazılır, resim bulunur. Kısmi dışa aktarma yalnız
  kullandığı resimleri yazar. Çizimin yanına yazılan resimler raporda adlarıyla söylenir.
- Dönük görünüm penceresinin 51'i kâğıttaki çizimi saat yönünün tersine döndürür, KentOS'un dönüşü saat yönündedir:
  işaret çevrilir ve bakılan nokta (12, 17) döndürülerek bulunur.
- Öznitelik kipleri iki yönlüdür: görünmez, sabit, doğrulanan, önceden dolu (70) ve yeri kilitli (280). Çok satırlı öznitelik
  AC1032'de gömülü MTEXT'tir; daha eski sürümde satırları birleştirilir ve söylenir. Taşınmış özniteliğin yeri ATTRIB'den
  okunur. DWG 2004 ve öncesi yer kilidini taşımaz: çizimin özeti onu saymaz.

| Kanal | Dosyanın içine kaydet | Yol |
|---|---|---|
| Arayüz | var | `shell/saving.rs`, `cad_save::make_in` |
| Python | var | `Document.save` |
| MCP ve ajan | var | `drawing.save` |
| Eklenti | yok | dosya işleri eklentiye kapalıdır (§9.2) |

## Başka programın ölçüleri (9517)

Kaynak: DXF başvurusunun DIMENSION, DIMSTYLE ve DSTYLE (`ACAD` genişletilmiş verisi) grupları.

- Başka programın doğrusal, hizalı, yarıçap, çap, üç noktalı ve iki çizgili açı ölçüsü KentOS ölçüsü olarak açılır. Koşul
  gösterilen değerdir: KentOS'un yazacağı değer, boşluklar dışında, ölçünün dosyadaki bloğunda yazanla aynı olmalıdır. Bloğu
  dosyada olmayan ölçü noktaları ve stiliyle alınır; önceden atılıyordu.
- Koşul tutmazsa ölçü eskisi gibi bloğunun çizgileri ve değeriyle alınır, nedeni raporda bir kez söylenir: noktaları eksik;
  stili KentOS'un çizmediğini çiziyor (gizli ya da sabit boylu uzatma çizgisi, ayrı oklar, tolerans, alternatif birim); değer
  başka; değer ölçü çizgisi boyunca değil. Yarımı çifte yuvarlayan programın değeri de böyledir: KentOS yarımı büyüğe yuvarlar.
  Kâğıttaki ölçüler blok kalır.
- Stilin çarpanı (DIMLFAC) çizimin birimiyle KentOS'un birimine çevrilir: milimetre çizimde 0,001 metredir. Bir birime
  denk gelmeyen çarpanın ölçüsü blok kalır.
- Ölçü seçeneklerine iki alan eklendi: ondalık işareti (`decimalMark`, yoksa nokta) ve açı basamağı (`angleDecimals`, yoksa
  bugünkü kural). Öznitelikler'de “Ondalık işareti” ve “Açı basamağı” satırlarıdır. DXF'e DIMDSEP, DIMADEC, DIMRND, DIMZIN ve
  DIMAZIN olarak yazılır. KentOS belgesindeki yeri `kentos.dimension-numbers` uzantısıdır (docs/specs/kcad-v2.md).
- Ölçünün değerini yazan tek işlev `kentos_formats::dimension_text::dimension_value`'dur; çizim, okuyucu ve yazıcı onu çağırır.
- Bağımsız dayanak `scripts/fixtures/dimension_foreign_cases.py`'dir: ezdxf ile 35 ölçü yazar (santimetre ve milimetre çizim),
  beklenen değer ezdxf'in bloğa yazdığı değerdir. 26'sı ölçü olarak, 9'u bloğuyla açılır; proje cm, mm ve m iken aynıdır.

| Kanal | Ondalık işareti ve açı basamağı | Yol |
|---|---|---|
| Arayüz | var | Öznitelikler, `cad.dimensions.edit` |
| Python | var | `cad.dimensions.edit`, `DimensionOptions` |
| MCP ve ajan | var | aynı komut |
| Eklenti | var | aynı komut |

## Dinamik blok kopyaları ve blok dizileri (9518)

Kaynak: DXF başvurusunun BLOCK_RECORD, INSERT (70, 71, 44, 45) grupları ve `AcDbBlockRepBTag` genişletilmiş verisi.

- Değeri değiştirilmiş dinamik bloğun yerleştirmesi dosyada adsız bir kopyayı (`*U12`) gösterir. Kopya KentOS'ta bloktur ve
  yerleştirmesi blok yerleştirmesidir; önceden çizgilerine ayrılıyordu. Adı, kopyanın kaynağı ve numarasıdır: “Kapı U12”.
  Kaynağını söylemeyen adsız bloğun adı “Adsız U12”dir. Hiçbir yerleştirmenin göstermediği kopya ile ölçünün ve tablonun
  kendi çizimi blok listesine girmez.
- Dinamik parametreler KentOS'ta değiştirilmez: blok dosyadaki o anki biçimiyledir, raporda söylenir.
- Açılan dosyanın içine kaydederken kopya dosyadaki adını (`*U12`), kaynağına bağını ve değişmemiş yerleştirmelerinin
  verisini korur. Hangi bloğun hangi kopya olduğu ada göre değil, içindeki kayıtların tanıtıcılarına göre bulunur; ad
  değiştirilirse dosyadaki kopya da yeni adı alır. KentOS'ta çoğaltılan yerleştirme aynı kopyayı gösterir ama dinamik
  verisi yoktur. Bütün yazılan dosyada kopya, KentOS'taki adıyla sıradan bloktur.
- Satırlı sütunlu yerleştirme (MINSERT) her gözü ayrı yerleştirme olarak açılır; aralık yerleştirmeyle döner, ölçeklenmez,
  özniteliğin yeri gözle birlikte kayar. Gözlerinden biri değişmedikçe dosyada tek kayıt kalır; değişince altı gözlü dizi altı
  INSERT olur. Kırpılmış dizi ve 10.000 gözden büyük dizi eskisi gibi çizgilerine ayrılır.
- Bağımsız dayanak `scripts/fixtures/dxf_dynamic_blocks.py`'dir (ezdxf): yerler orada hesaplanır; DXF ve ondan yapılan DWG
  açılır, düzenlenir, kaydedilir ve yeniden açılır.

| Kanal | Aç ve içine kaydet | Yol |
|---|---|---|
| Arayüz | var | `cad_open::open_in`, `cad_save::make_in` |
| Python | var | `Document.open`, `Document.save` |
| MCP ve ajan | var | `drawing.open`, `drawing.save` |
| Eklenti | yok | dosya işleri eklentiye kapalıdır |

## DXF

- INSERT dönüşümü üç baz vektörüyle, kotlar dahil tam uygulanır; eğik blok hiyerarşisi korunmaz, patlatılır. (0625)
- LAYOUT ve kâğıt uzayı nesneleri gerçek paftaya, 2B görünüm pencereleri `CadViewport`'a gelir; iki yönlüdür. (0587)
- SPLINE analitik NURBS olarak okunur. (0587)
- Eşit olmayan ölçekte yaylı, açık, genişliksiz çoklu çizgi ikinci derece rasyonel B-spline olur; kapalı yaylı alan kesin
  değildir. Açılış kotları kendiliğinden silmez, düzleme indirme ayrı komuttur. (1061)
- Tablo stilleri TABLESTYLE olarak yazılır ve okunur; ACAD_TABLE hücreleri okunmaz, bloğuyla çizilir. (1128)
- Dinamik bloğun ve bağlı ölçünün davranışı DXF/DWG'de kaybolur; pencere bunu dosya yolundan önce söyler. (0865)
- Tanımı olmayan blok özniteliği görünmez ATTRIB olarak yazılır. (3980)
- Boşluklu öznitelik adı etikette `_` ile yazılır, asıl adı XDATA'dadır; geri okumada dosyanın etiketi kazanır. Aynı kural
  tanımlı öznitelikte de geçerlidir. (4380, 4800)
- Aç en çok 1 GiB okur ve dosyanın sırasıyla ilk bir milyon nesneyi alır; kalanı sayısıyla söyler. (9211)
- Uzun çizgi tipi deseni sessizce kesilmez; LIN'in 12 öğe sınırını aşan desen LIN'e yazılmaz. (1001)
- Parçalardan oluşan tarama sınırı uçlarından birleştirilir. (9230)
- Görüş doğrultusuna dik çember doğru parçası olur; OLE nesnesi çerçevesiyle gelir, içeriği alınmaz. (9231)
- DXF ve DWG aynı adlarla ve aynı yazı genişliğiyle açılsın diye katman profili uygulanır; mimari katman adları EK-4'ün
  `MM-ÖĞE-GÖSTERİM` biçimindedir. (8046)
- Resim adları ve tarama desenleri çizimin kod sayfasında yazılır. (9401 §3.1)

## DWG

- DWG, OpenCADCodec (MPL-2.0) Git bağımlılığıyla okunur ve yazılır; codec sürümü iki yerde birlikte kilitlenir. (0586)
- Kodek 26 Aralık 2026'da `59c3e8e1`'e güncellendi. İki sürüm depodaki DXF'lerin yedi DWG sürümüyle ve kodeğin kendi örnekleriyle
  karşılaştırıldı (1.476 sonuç; `cargo run -p kentos-dwg --example roundtrip`): sütunlu ve çok ölçekli yazı bütün gelir, kapalı
  eğrinin dikişi düzelir, R14 kılavuzunun son noktası düşmez, R14 yazısına uydurma 0 mm kalınlık yazılmaz. Kodek genel görünüm
  penceresi olmayan yerleşime onu ekler; yazım denetimi yalnız bunu kabul eder, başka her fark rettir. Dört örnek iki sürümde de
  yazılamaz.
- Sonuna kadar okunan DWG açılır: çözülemeyen kayıt ret değil, rapor satırıdır. Dosya sınırı 256 MiB, köprünün sınırı
  1 GiB'dir; DWG olmayan dosya ne olduğuyla söylenir. (8053)
- Sahibin `acadrust` deposu asıl projeyle güncel tutulur: `scripts/dev/acadrust_sync.sh` geliştirme oturumunda saatte en
  çok bir kez bakar ve depoyu yalnız ileri alır; sahibin kendi commit'i varsa dokunmaz, söyler. `Cargo.lock` kendiliğinden
  ilerlemez: codec'in yeni sürümü ayrı bir commit'te, aynı dosyalarda önce ve sonra ölçülerek ve sınanarak alınır. (9512)
- REGION'ın her düzlemsel yüzü delikleriyle alan, WIPEOUT maske olur. (9227; görüntü 9503)
- Okunmayan DGN çizgi stilleri, onları kullanan nesne sayısıyla raporlanır. (9229)
- Okunmayan nesneler atılınca nesne dizini küçültülür; köprü metni hızlanır, içeriği aynı kalır. (9215)

## PDF okuma

- `file.import.pdf` sayfayı ya da bölgesini tek geri alma adımında alır. Eğriler toleransla düzleştirilir; PDF'in taşımadığı
  her içe almada notla söylenir. (0352)
- Kırpma yolları uygulanır; boyanan her parça o andaki kırpmalarla kesilir. (1113)

## NCZ

- NCZ okuyucusu GPL-2.0-or-later bir kaynaktan taşındı: yazar izin verene dek onu içeren hiçbir derleme, masaüstü dahil,
  dağıtılmaz (sahibin kararı, 28 Eylül 2026). (0138 §2)
- NCZ okuyucusu ayrı saf crate'tir (`kentos-ncz`), yalnız okur; alınamayanlar türü, sayısı ve Türkçe nedeniyle söylenir.
  Siyaha ya da beyaza çok yakın renk mürekkep sayılır. (0138)
- Alınmayan kayıt grubu nedenini ve ilkinin yerini söyler. Uçları çakışan geniş yay daire olur; sıfır yarıçaplı daire
  noktaya çevrilmez. (9209)
- Bir planın NCZ'si ile aynı planın DXF'i katman katman karşılaştırıldı: ortak nesneler aynıdır, NCZ'nin akıllı nesneleri
  DXF'te yoktur. (9216)
- Numarası yalnız etiketinde olan parsele numara yazısı konur; aynı numara parselin içinde yazılıysa konmaz. (9217)
- Sembol noktası kodunu `Sembol` özniteliğinde taşıyan noktadır; akıllı nesneler (yerleşim, yapılaşma, yol, not, fonksiyon
  adı) daire, çizgi ve yazı olarak çizilir, değerleri ilk nesnenin öznitelikleridir. Plan gösterimlerinin işaretleri
  kaldırıldı (sahibin kararı, 26 Aralık 2026). (9511; yerine geçtiği: 9218, 9219, 9378, 9379, 9383, 9384, 9399)

## Paket

- Paketle (`file.package`) klasörü bütün yazar ya da hiç; paketin bırakmadığı bağlar yerinde kalır ve tek tek söylenir.
  (0506)
- Bulunamayan ve okunamayan bağlı dosya ayrı sayılır; eksik varken paket “bütün” denmez. (1103)
- Rapor yazı tipi, SHX, çizgi tipi, desen ve baskı stillerini kullananlarıyla listeler. (1111)
- İstenirse çizimin başka biçimlere yazılmış hâli `devir/` altına konur ve kayıp raporu o dosyalardan çıkar. (2780)

## Fotoğraf

- Fotoğraf düzenleyici ayrı crate'tir (`image-edit`); düzenleme işlem listesidir ve EXIF korunur. (0887)
