# Girdi, kenet, seçim, tutamaç ve görünüm

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Görsel kurallar DESIGN.md'dedir.

## Tuş ve komut satırı

- Tuş sırayla ilk sahibine gider: açık metin alanı ya da pencere, IME, kısayollar, değer başlatan karakter, komut
  satırı. (0018, 9504)
- Harf araç başlatmaz: çizim alanında yazılan harf komut satırına gider, Enter ya da Boşluk çalıştırır. Çalışan komutun
  seçeneği de böyle verilir; seçenek alınınca klavye çizime döner. (9504, 0018'in harf kuralının yerine)
- İlk karakter değer alanına tam bir kez girer; Enter ya da Boşluk boştayken son komutu yineler. (0018)
- Araç oturumu belgeden, ekrandan ve çizim yardımlarından ayrıdır; istem veri olarak gelir, metin ayrıştırılmaz. (0021)
- Komut satırı sırasıyla yöntem adını, tam takma adı, tam başlığı ve adın başını dener; bir bağlamda bir ad iki şeyi
  anlatamaz. (0281)
- Standart komut adları (`aliases-classic.json`, 396 ad) her zaman açıktır. Sıra: kullanıcının adı, standart ad,
  Mimari'nin adı, KentOS'un adı. Yazılan ad aynen eşleşiyorsa listenin önerdiği değil o çalışır. (9504, 0282'nin yerine)
- Standart tuşlar: F3 kenet, F7 ızgara, F8 dik, F9 ızgaraya kenet, F10 kutupsal, F11 izleme; Ctrl+1 özellikler, Ctrl+9
  komut satırı, Ctrl+0 tam ekran, Ctrl+N yeni, Ctrl+J yinele. (9504)
- Kullanıcı tuş ve takma ad verebilir: bir tuş bir komutundur, tutulan tuşlar ve işletim sisteminin tuşları verilmez. (9308)
- Şeffaf komut (kaydır, yakınlaştır, ölç) çalışan komutu bozmaz; bitince komut kaldığı yerden sürer. (0283)
- Nokta hesaplayıcı çalışan komutu askıya alır; bulunan nokta komuta tıklanmış gibi gider. (0083, 0188)
- Komut geçmişi her çağrıyı okunur başlığıyla gösterir; Python kodu ve tekrar oynatma girdisi alınabilir. (0284)
- Uzunlukta birim ve parantezli hesap yazılabilir (`1mm`, `(2*3)`); sayı ile birim arasında boşluk yoktur. (0266)

## Kenet ve çizim yardımları

- Öncelik sırası: koordinat kilidi, doğrultu kilidi, dik açı, kenet ve nesne izleme, Orto, kutupsal izleme, imleç.
  Shift Orto'yu geçici çevirir. (0268)
- Açı, sapma, paralel, dik ve X/Y kilitleri vardır; kilit nokta konunca gider, Esc önce kilidi kaldırır, kilidin çerçevesi
  ekranda yazılır. (0166, 0267)
- Kenet türleri `snap.*` ayarlarındandır; ağırlık merkezi, uzantı, paralel ve karelaj da vardır. (0163)
- Ekleme noktası ve yayın çeyreği ayrı kenet türleridir. (0269)
- Kenet basma anında yeniden alınır: hareketin eski kenedi yazılmaz. (0273)
- Tab adaylar arasında dolaşır; işaret türü, nesneyi ve sırayı söyler. Kenet açıklığı ayardır. (0271)
- Bloğun parçalarına kendi nesneleri gibi kenetlenilir; ekleme noktası en dıştaki yerleştirmenindir ve gizli katmandaki
  yerleştirmeye kenetlenilmez. (0274)
- `cad.snap.find` keneti nesnesi ve alt yeriyle verir; ilişkili ölçü aynı başvuruya bağlanır. (0272)
- Kenetten gelen eğri yeri nesnenin sırasıyla ilk kenarındadır; iki uçlu aralığın uçları ayrı izlenir. (0263)
- Nesne izleme ve geçici izleme noktası son noktadan hizalar verir. (0085, 0270)

## Seçim

- Seçim tek açık sorgudur (`cad.entities.select`): kutu, çit, çokgen, daire ve ifade aynı kuralı kullanır. (0275, 0187)
- Gizli katmandaki ve süzgeçten geçmeyen nesne hiçbir seçimde yoktur; kilitli olan seçilir ama değişmez, nedeni söylenir.
  (0278)
- Üst üste nesnelerde tıklama sırayla dolaşır; Ctrl (macOS ⌘) ile alt nesne seçilir. (0276)
- Tıklamanın isabeti en yakından aranır; kenar bulunmazsa imleci içeren en küçük alan alınır. (9234)
- 20 000 nesneyi aşan seçimin vurgusu geometri deposundaki kutulardan çizilir; 25 000'i aşınca Öznitelikler yalnız sayıyı ve
  türleri gösterir. (1027)
- Büyük seçimde Öznitelikler değişen ortak değerleri düzenler, kilitlileri atlar ve sayar. (0286)

## Tutamaç

- Düz kenarın ortası yeni köşe açar, yaylı kenarınki yayı yeni noktadan geçirir. (0068)
- Tutamaç menüleri ve köşe işleri `cad.entities.vertex` ile yazar. (0074, 0279)
- Shift ile birden çok tutamaç sıcak olur; sıcak tutamacın kipleri Esnet, Taşı, Döndür, Ölçekle ve Aynala'dır, K kopya
  ekler. (0280)
- Kutunun köşeleri çizimin noktalarıdır: kaydırma ve yakınlaştırma seçim kutusunu bozmaz. (0277)

## Görünüm

- Görünüm geçmişi her pencerenin kendisinindir. (0141)
- Tümünü göster çizimin geri kalanından çok uzaktaki nesneleri kutuya almaz ve bunu söyler. (9203)
- Adlı görünümler projenin ayarıdır ve dönüşü taşır; bölünmüş görünümde her görünümün kendi kamerası vardır. (0285)
- Görünüm alanı dörde kadar bölünür; Bağla görünümleri etkin olanın merkezine ve ölçeğine bağlar, kaydırmalı
  karşılaştırma iki görünümle olur. (0637, 0523)
- Her görünümün ekran ölçeği `1:N` yazılır; çizimin ölçeğinden ayrı ve tek biçimdedir. (9327)
- Kullanıcı koordinat sistemi projenin ayarıdır; dünya UCS'i (0, 0) ve 0'dır; nesneden alınabilir. (0261)
- Saydamlık ve renk kipi görünüm ayarıdır; vurgu rengi değişmez. (0195)
- Genel bakış ve Büyüteç açılıp kapanan kartlardır, taşınır ve yerinde kalır. (0181, 9370)
- Koordinatın sıfırı ekranda tek biçimde işaretlenir. (9396)
