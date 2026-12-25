# Çizim ve düzenleme araçları

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Kenet, seçim ve görünüm
[kenet-secim-gorunum.md](kenet-secim-gorunum.md)'de, kısıtlar [kisit-parametre.md](kisit-parametre.md)'dedir.

## Araç ve komut

- Araç yazacağını komutla yazar; önizleme komutun hesabıdır. Katman, renk ve seçim komutun girdisinde açıktır, komut
  onları oturumdan okumaz. (0032, 0037, 0047)
- Aracın her yöntemi arayüz kaydında ve işlem manifestinde ayrı satırdır; şeridin yöntemi ilk noktadan önce verilir. (0287)
- Düzenleme bütün yazılır ya da hiç: bir nesnesi kilitliyse hepsi reddedilir. (0047)
- Nesne kümesine aynı işi yapan komutlar kilitlileri atlar ve sayar; kilitli nesnenin kopyası da yapılmaz. (0037, 0278)
- Yazılan pah, yuvarlama ve ölçek değeri onaydan önce önizlenir. (0823)
- Pencere bir seçimi ya da noktayı çizimden aldırabilir; Esc pencereyi olduğu gibi geri getirir. (0088)

## Çizmek

- Yay saat yönünün tersine saklanır, açıları verildiği gibi kalır; yarıçap yalnız sıfırdan büyük olmalıdır. (0032)
- Tek genel komut (`cad.entities.create`) birden çok türü yazar; renk nesne başınadır. (0057)
- Dikdörtgen ve düzgün çokgen (3–1024 kenar) kendi komutlarıyla halkayı hesaplar ve `cad.polygon.create`'in denetiminden
  geçer. (0290)
- Yay, daire ve elips yapımları salt okunur `cad.curves.construct`'tan gelir; araç aynı hesabı kullanır. (0289)
- Nokta yapımları salt okunur `cad.points.construct`'tadır. (0270)
- Üç noktalı yayın katsayısı ortadaki noktanın açısından hesaplanır; büyük koordinatta kararlıdır. (1071)
- Çoklu çizgide yay ikilileri, köşe başına kenar genişliği ve kenar düzenlemesi vardır. (0288)
- Çoklu çizgi aracında Kapat, Geri ve Bitir öndedir; kapanan şeklin alanı söylenir. (9366)
- İzle açıkken çizim son noktadan yeni noktaya görünen çizgileri en kısa yoldan izler. (0161)
- İki daireye teğet, dördüncü köşe ve menzil halkaları ayrı araçlardır. (0197)
- Köşe tablosu köşeleri çekirdeğin sırasıyla verir; her hücre bir geri alma adımıdır. (0172)
- Yazı yerinde kutuyla yazılır: Enter kaydeder, Esc vazgeçer, boş yazı hiçbir şey yazmaz. (0060)
- Ölçme aracı bir ölçü kutusu gösterir; kutu ölçerken canlıdır, araç bitince son ölçüyü tutar. (9328, 9351)
- Yay ve elips açıları projenin açı biriminde yazılır. (9365)

## Nokta

- CAD'de noktanın adı etiket değil, noktasına bağlı yazıdır ve noktasını izler; adsız nokta yazı yazmaz. (9314)
- Sonradan verilen ad da yazı olur (`nameText`). (9316)
- Simgesiz katmanın noktası dolu noktadır. (1540)
- Etiketi yazıya çevirmenin CAD'de yaşayan kısmı bağlı yazıdır: yazı nesnesini `labelOf` ile izler. (0175)

## Taşıma, dizi, pano

- Taşı, Kopyala, Döndür, Ölçekle ve Aynala tek komuttur (`cad.entities.transform`); girdi matris değil, insanın verdiği
  değerlerdir. Dolu taramanın deseni dönüşümde değişmez. (0037, 0291)
- Aynada yazılar okunur kalır ya da aynalanır; öntanımlısı okunurdur ve hiçbir zaman baş aşağı değildir. (0292)
- İlişkili dizide silinen öğe boş kalır, yol değişince öğeler aynı adımda yerleşir, yol silinirse dizi olduğu gibi kalır.
  (0300)
- Diziler bağımsız kopya olarak başlar, İlişkili açıkça seçilir. Patlat ilişkili dizinin bütününü açar. (0302)
- Diziyi düzenle (`cad.arrays.edit`) öğe sayısını, aralığı ve yolu değiştirir. (0301)
- Pano nesneleri çizim sırasıyla, katman yolu, blok, stil ve birimleriyle taşır; her nesne kendi katman yolundaki katmana
  gider. Sistem panosu kullanılmaz. (0056, 0309)
- Hizala ve dağıt her nesneyi tek eksende kaydırır. (0194)

## Kenar ve köşe

- Buda ve Uzat'ın sınırları ve seçimleri açıktır; sığmayan köşe atlanır ve sayılır. (0250)
- Buda ve Uzat uzantılara kadar kesebilir, çitle ve kesişen pencereyle seçebilir; gizli nesne alınmaz. (0294)
- Elips yayı kendi elipsi üzerinde uzar. (0825)
- Köşe yuvarla ve Pah iki nesnenin düz kenarlarında ve bütün köşelerde çalışır; bağımsız dairesel eğrilerde yay analitik
  bulunur, daire gizlice yaya çevrilmez. (0295, 0821)
- Kır'ın her parçası nesnenin verisini ve görünüşünü taşır. Yönü çevir ayrı komuttur. (0296)
- Esnet yalnız penceredeki köşeleri taşır; izleyen nesneler önizlemede görünür. (0254, 0297)
- Uzat-kısalt kalan köşelerin değerlerini korur. (0298)
- Böl ve Ölç gerçek yay uzunluğuyla böler, blok yerleştirip hizalayabilir. (0299)
- Delikli ve çok parçalı nesnede düzenleme tıklanan parçanındır. (0307)
- Ötele delikli alanı ve eğrileri öteler; yaklaşık sonuç ne kadar yaklaşık olduğuyla uyarır, kendini kesen kopya
  söylenir. (0293)
- Elips ve eğri paralelinde kiriş hatası sınırlanır; raporda kaynak ve kopya eşlenir. (0822)
- Patlat eşit olmayan ölçekli blokta yayları ve genişlikleri kesin eğrilerle korur. (1008)
- Patlat eğriyi sayı, aralık ya da sapma ile sıklaştırır. (0308)
- Köşe sil aynı dairenin iki yayını tek yaya birleştirir. (5000)
- Özellik kopyala yalnız seçilen özellikleri verir; öznitelik, etiket ve ek verilmez. (0304)
- Eğriyi düzenle (`cad.curves.edit`) çoklu çizgi ve NURBS'ün noktalarını, teğetlerini ve düğümlerini düzenler; geri
  almadan sonra araç eğriyi yeniden okur. (0303, 0824)

## Alan

- Alan birleştir, kesiştir, çıkar ve böl komutla yazar; sonuç nesneler kaynaktan öznitelik ve katman alır. (0065, 0069)
- Alan böl › Hedef alan istenen büyüklüğü kenara paralel kesimle ayırır. (1069)
- Alan böl'de tarama ve ölçü kendi parçasında kalır; geri alma bir adımdır. (0827)
- Biçim değiştir alanı bir hatla kırpar ya da genişletir; ikisini birden yapan hat reddedilir. (0173)
- Kapalı çoklu çizginin içine tıklamak onu kapalı nesne sayar. (9371)
- Paralel kaydır kenarı uzaklıkla ya da hedef alanla kendine paralel kaydırır; yaylı kenar kendi çemberinde kalır. (0191,
  1024)
- Topolojik düzenleme açıkken 1 µm içindeki ortak köşe ve kenar birlikte değişir; kilitli komşu yerinde kalır. (0160)
- “Kilitli komşuda durdur” açıkken ortak köşesi kilitli olan düzenleme hiç yazılmaz. (1261)
- Komşunun değişen ya da birleşen kenarın içindeki köşesi kenarla gider; yaylı kenarlar birleşmez. (3400, 4200)
- Paralel kaydır'da ortak sınır ve kenarın içindeki komşu köşeler birlikte kayar, önizleme taşınanları işaretler. (1960,
  2600, 3000)
- “Bu uzaklığı koru” kenarın uzaklığını kalıcı bağ yapar; bağlı kenar doğrudan oynatılamaz. (2580)

## Çizim sırası ve maske

- Maske alanın görünüşüdür: çizim zemininin rengiyle örter, yalnız alanda olur. (0310)
- Nesne komşusunun üstüne ya da altına alınabilir; sıra komutla yazılır. (0310)

## Ölçme, nokta ve şablon

- Yeni araçta hesap ortak çekirdekte, akış araç oturumunda, yazma ürün komutundadır; adı ve çalışma biçimi
  KentOS'undur. (0140)
- Mesafe ölç ve Alan hesapla yol aracının biçimidir, çizime yazmaz; alan ilk köşede kapanır. (0067)
- Noktanın adı, kodu ve kotu vardır; adıyla çağrılan nokta (`#101`) bulunmazsa ya da birden çoksa alınmaz ve söylenir.
  (0152)
- Nesne şablonu bir çizim reçetesidir: araç, katman, görünüş ve öznitelikler. Katmanı yoksa açılır. (0176)
