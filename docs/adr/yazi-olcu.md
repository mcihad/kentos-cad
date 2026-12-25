# Yazı, ölçü, kılavuz ve alan

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Yazı

- Hiza yazının hangi noktasının `p` olduğunu söyler; genişlik çarpanı ve zemin (maske) ayrı alanlardır. (0145)
- Çok satırlı yazı satır sonu taşır, kutusunda sözcük sözcük sarılır; satırların yeri ortak çekirdektedir. (0182)
- Paragraf düzeni, kesirler ve liste yazının `layout`'unda, yazı tipi eşlemesi stilindedir; eşdeğer yazı tipi söylenir.
  (0324)
- Eğri boyunca yazının her harfi eğrinin teğetine göre döner; metin değişmeden kalır. (0196)
- Yazı ve ölçü stilleri kimlikle bağlıdır; stil kaydedilince alanı stilin eski değerindeki nesneler izler, elle ayrılanlar
  kalır. (0183, 0322)
- Çizimin yazı tipi Arial ve Times New Roman'dır; yeni proje Arial ile açılır, eski dosya Barlow'da kalır. (9311)
- `.shx` stilli yazı, ölçü değeri, kılavuz notu, tablo hücresi ve blok yazısı fontun gömülü çizgileriyle çizilir;
  çizilemeyen karakter hata olarak söylenir. (1020, 1022, 1023, 1025, 1125)
- Big Font ve unifont dosyaları okunur. (1120)
- Koordinat yazımı satırları şablondur ve `|` ile ayrılır; nokta ve köşelere uygulanır. (0185)
- Alanlar yazıdaki değerin kaynağına bağıdır; belge her adımda yeniler, kopan kaynak söylenir. (0325 §2)

## Boy ve ölçek

- Çizim ölçeği değişince ölçeği izleyen yazı, ölçü ve kılavuz yeni boyunu alır; elle verilen yükseklik kalır. (0205)
- Ölçekli açıklama nesnesi ölçek başına görünüşünü taşır; var olan nesne kendiliğinden ölçekli olmaz. (0323)
- Paftadaki haritanın ölçeği çizim ölçeğinden ayrı seçilir ve iki yöne aktarılabilir. (0206)

## Ölçü

- Ölçü çizdiği nesneye bağlanır; nesne değişince izler, yapısı değişip yeri bulunamazsa bağ kopar ve ölçü işaretlenir.
  (0249)
- Yeri olmayan ölçü noktası kuralla izler; Buda, kestiği nesnenin bağlı noktalarını parçalarında arar. Seçili ölçünün
  canlı bağları çizimde gösterilir. (0320)
- Ölçüyü oluşturan ve düzenleyen işler komuttur (`cad.dimensions.create`, `cad.dimensions.edit`); zincir ve baz ölçüsü de.
  (0255, 0320, 0321)
- Elle yazılan metinde `<>` ölçülen değerdir; yazılan değer ile ölçülen değer ayrıdır. (0321)
- Koordinat, yay uzunluğu, kırıklı yarıçap, semt ve eğim ayrı ölçü türleridir. (0147)
- Merkez işareti ve eksen çizgisi bağlandığı eğriyi ya da kenarları izler. (0322)
- Açıklığın genişliği ve merkezi kendi başvuru noktalarıdır (iki jamb ve ortası). (0694)
- NURBS üzerindeki ölçü eğrinin kendisini izler. (0826)
- İşlem ölçünün bağını değiştirdiyse yeni bağ işlemin yeni geometrisinden çözülür. (0868)
- Ölçü değerinin yazımı tek kuraldır; gürültü basamağı önce 7 haneye yuvarlanır, sonra gösterim basamağına. (0149)
- Açıklama denetimi kopan uçları ve üst üste gelen açıklamaları bulur; önizleme yakındaki en çok 128 nesneye bakar. (0913)

## Kılavuz

- Kılavuz ilk köşesi ok ucu, son köşesi kolun başı olan bir yoldur; notu isteğe bağlıdır. (0146)
- Birden çok kolu, blok içeriği ve kendi stili olabilir; kolların ucu bir nesneye bağlanır. (0326)

## Araç ve yerleşim

- Ölçülendirme hizalı, doğrusal, açı, yarıçap ve çap biçimlerini tek araçta sunar. (0061)
- Çizimin yazıları, ölçüleri ve yardımcı çizgileri ekranda da çekirdeğin yerleşiminden çizilir. (0055)
- Yazı düzenleyicisi görünen harfi bütün siler; üst ve alt simge, kesir ve tolerans gerçek harf boyuyla yerleşir.
  (0914)
- Yeni yazı yerleşimi açık profille seçilir (`layout.engine`); alan yoksa eski düzen korunur. (0914)
- Mimari yazının (mahal, döşeme, açıklık) şablonu, biçimi ve kolu araç panelinde görünür; hazır içerik örnekleri
  sunulur. (0685, 0693)
