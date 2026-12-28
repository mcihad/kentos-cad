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

## Standart komut dili (9505)

Komut satırına alışık kullanıcı hangi yanıtı yazacağını yeniden öğrenmesin diye sıra, varsayılan ve anahtar, komut adları
gibi (9504) yaygın CAD programının belgelediği biçimdedir. Bilerek ayrılınan yerler aşağıda söylenir.

- Koordinat (§1): imleç girişi (`drafting.cursorInput`) açıkken ve komutun son noktası varken `x,y` ve `d<a` son noktadan
  ölçülür, `#x,y` ve `#d<a` mutlaktır; ilk nokta her zaman mutlaktır, imleç girişi kapalıyken `x,y` hep mutlaktır.
  `@x,y` ikisinde de görelidir, tek başına `@` son noktadır (komutlar arasında da), `*x,y` kullanıcı koordinat sistemi
  açıkken dünyanındır, `.5` ve `5.` sayıdır. `#ad` koordinat olmadıkça adlı noktadır. Değer kutusu, önizleme ve komut
  satırı aynı okuyucudan geçer; Python ve MCP gerçek koordinat alır, değişmez. (9505)
- Araya yazılan sözler (§2): nokta sorulurken END, MID, CEN, GCE, NOD, QUA, INT, EXT, INS, PER, TAN, NEA, PAR ve NON yalnız
  sonraki noktanın kenedidir; FROM tabandan ölçer, TK eksenler boyunca izler, TT izleme noktası, M2P ve MTP iki noktanın
  ortasıdır. `'ad` görünüm, çizim yardımı, yardım ve ölçme komutlarını çalışan komutun üstünde açar. Başka komutun adı
  tek başına yazılınca komut başlamaz, nasıl geçileceği söylenir; Daire gibi standartta tek nesneyle biten bir araç
  nesnesini yazıp yenisini beklerken yazılan ad ise komutunu başlatır. (9505)
- Seçenek anahtarı (§3): Türkçe harf kalır, standart harf ve sözcük de (`C`, `Close`) aynı seçeneği verir. Aynı istemde
  seçeneğin kendi harfi önce gelir; onun için başka bir seçeneğin standart harfiyle çakışan Türkçe harfler değişti:
  Çoklu çizgide Uzunluk L, Akış Ş, yayda Düz L; Dikdörtgende Döndür R; Buda ve Uzat'ta Tüm kenarlar A, Uzantılar E, Çit Ç;
  Ötele'de Tolerans O. Bir sınama bu komutların istemlerinde çakışma arar. (9505)
- Açılış kenetleri (§4): uç, merkez, kesişim ve uzantı açık, öbürleri kapalıdır; çeyrek nokta ayrı bir türdür
  (`snap.quadrant`). Nesne izleme ve kutupsal izleme açıktır, kutupsal adım 90°'dir. (9505)
- Soru sırası (§5): Çizgi ilk noktada Enter'la son noktadan sürer. Daire son yarıçapı, Döndür son açıyı önerir. Buda
  ve Uzat Geri alır. Taşı, Kopyala ve Esnet'te ikinci noktada Enter ilk noktayı yer değiştirme sayar; Kopyala Geri'yi,
  Esnet pencereden sonra Enter'ı alır. Aynala en son “kaynak nesneler silinsin mi?” diye sorar, varsayılanı Hayır'dır.
  Ötele önce mesafeyi (yazılan, iki nokta ya da Enter) sorar, Katman ve Çoklu seçenekleri vardır. Köşe yuvarla ve
  Pah'ta boyut ilk adımın seçeneğidir (R, M) ve biliniyorsa ikinci tıkla uygulanır; Shift keskin köşe yapar. Düzgün
  çokgen kenar sayısıyla başlar (4). Yazı yüksekliği ve açıyı bir çalıştırmada bir kez sorar. Pencere yakınlaştır `2X`
  gibi ölçeği ve seçeneklerini alır. (9505)
- Bilerek ayrı kalanlar (§6): boyut bilinmiyorken yuvarlama ve pah fareyle çekilir (Fareyle, F). Çokgenin merkezi kenar
  sayısı sorulurken de tıklanabilir. Çizim araçları bir nesneden sonra yenisini bekler; standart araç biterdi. (9505)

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

- Seçim tek açık sorgudur (`cad.entities.select`): kutu, çit, çokgen, daire ve koşul aynı kuralı kullanır. (0275, 0187)
- Gizli katmandaki ve süzgeçten geçmeyen nesne hiçbir seçimde yoktur; kilitli olan seçilir ama değişmez, nedeni söylenir.
  (0278)
- Üst üste nesnelerde tıklama sırayla dolaşır; Ctrl (macOS ⌘) ile alt nesne seçilir. (0276)
- Tıklamanın isabeti en yakından aranır; kenar bulunmazsa imleci içeren en küçük alan alınır. (9234)
- 20 000 nesneyi aşan seçimin vurgusu geometri deposundaki kutulardan çizilir; 25 000'i aşınca Öznitelikler yalnız sayıyı ve
  türleri gösterir. (1027)
- Büyük seçimde Öznitelikler değişen ortak değerleri düzenler, kilitlileri atlar ve sayar. (0286)
- Komut yokken tıklanan nesne öncekinin yerini alır, Shift ekler ya da çıkarır, boş yere tıklamak seçimi bırakır.
  Basılı sürüklemek pencere çizer: soldan sağa içindekiler, sağdan sola dokunduğu da; düğme bırakılınca biter, imleci
  izleyen açık bir pencere kalmaz. (9506; sahip, 28 Aralık 2026)
- Komut nesne sorarken her seçim eklenir, Shift çıkarır; boş yere tıklamak iki tıklı pencerenin ilk köşesidir ve
  toplananı bozmaz. Shift'in eklemeye alışmış eli seçim kaybetmez: seçilenlerin hiçbiri kümede değilse Shift de ekler.
  (9506)
- Esc önce çizilen bölgeyi, sonra seçimi bırakır. Süzgecin ya da Otomatik seçim'in reddettiği nesneye tıklamak seçimi
  değiştirmez, nedeni söylenir. (9506)
- Davranışı üç ayar yönetir: `drafting.pickFirst` (önce seçim, sonra komut), `drafting.pickAdd` (komut yokken de seçime
  ekle) ve `drafting.pickDrag` (`window` sürükleyerek pencere, `clicks` iki tıkla pencere, `lasso` kement, `both` iki
  tıkla pencere ve kement; kementte Boşluk pencere, çit ve kesen arasında gezer). (9506)
- Varsayılan, üreticininkinden bilerek ayrılır: orada her tıklama ekler (PICKADD 2) ve boş yere tıklamak imleci izleyen
  bir pencere açar (PICKDRAG 2). 26 Aralık'ta böyle başladı; sahip ilk denemesinde seçimin hiç bitmediğini, düğme basılı
  kalmış gibi sürdüğünü gördü. O düzene alışkın olan `PICKADD 2` ve `PICKDRAG 2` yazar ya da Ayarlar › Kenetleme'den
  seçer; komut içindeki sıra zaten bildiği gibidir. `PICKDRAG 3` KentOS'un değeridir: sürükleyerek pencere. (9506; sahip,
  28 Aralık 2026)
- Nesne isteyen her soru aynı kuralla toplar ve yazılanı alır: W, C, F, WP, CP, L (son), P (önceki), ALL, R (çıkar),
  A (ekle), U (geri), G (adı yazılan grup, 9508); Türkçe adları da geçer. Her seçimden sonra “N bulundu, toplam M.” denir, Enter bitirir.
  (9506)
- Komut bitince ya da bırakılınca seçim kalkar, P onu geri verir. Birleştir, Patlat, Parçala, Blok oluştur ve alan araçları
  gibi sonuç üreten komutlarda sonuç seçili kalır. Komuta hazır verilen ve kullanılmayan seçim, yerine başlayan komuta
  geçer; komutun kendi topladığı geçmez. (9506)
- Sil de önce toplar, Enter hepsini tek geri alma adımında siler; seçim varken ve Delete tuşunda hemen siler. Esnet'te
  pencereden sonra Enter gerekir, yeni pencere öncekinin yerini alır. (9506)
- Dolgusuz katmandaki kapalı çizginin, dairenin ve elipsin içi boştur: seçim için kenarına tıklanır, içinden pencere
  başlar. Dolgulu katmanın, taramanın, duvarın ve bloğun içi seçilir. Alan araçları (birleştir, kesiştir, çıkar, böl, çevir)
  alanı içine tıklayınca da alır: gösterilen alanın kendisidir. (9506; 9234'ün seçimdeki yerine)
- Çift tıklama nesnenin düzenleyicisini açar: yazı, ölçü ve kılavuzda yerinde alan, tabloda hücre penceresi, çoklu çizgi
  ve NURBS'te Eğriyi düzenle, taramada Taramayı düzenle, özniteliksiz blokta blok düzenleyicisi, ötekilerde
  Özellikler. Aynı nesnenin iki ayrı yerine hızlı tıklamak ve Shift'li tıklama çift tıklama sayılmaz.
  Düzenleyici bırakılınca nesne seçili kalmaz. (9506)
- Kaynak: üreticinin 2026 yardımı, [seçim](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Core/files/GUID-0DD5DA73-9DC5-4424-8FED-7BBE3BE52A4D.htm),
  [PICKDRAG](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Core/files/GUID-46CBF4EF-E210-447D-AE6E-793249551640.htm), [PICKADD](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Core/files/GUID-47C2A568-30EE-4F07-916F-884CDE25CBCA.htm),
  [PICKAUTO](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Core/files/GUID-7BAAA374-8409-4296-B520-C5355941C836.htm), [PICKFIRST](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Core/files/GUID-258E01D5-83E8-40EB-9662-78C626A60844.htm).
  (9506)

Kanallar (9506). Seçim oturumun durumudur, dosyaya yazılmaz; işi yapan komut her kanalda aynıdır.

| Kanal | Bölgeyle, türle seçme (`cad.entities.select`) | Silme, taşıma, döndürme | Tıklama, kement, yazılan harf, tutamaç kipi |
|---|---|---|---|
| Python | var | var | yok: imleç ve soru sırası arayüzündür, sonucu aynı komutla alınır |
| MCP | var | var | yok: aynı neden |
| Yapay zekâ ajanı | var | var | yok: aynı neden |
| Eklenti | var | var | yok: aynı neden |

## Tutamaç

- Düz kenarın ortası yeni köşe açar, yaylı kenarınki yayı yeni noktadan geçirir. (0068)
- Tutamaç menüleri ve köşe işleri `cad.entities.vertex` ile yazar. (0074, 0279)
- Shift ile birden çok tutamaç sıcak olur; sıcak tutamacın kipleri Esnet, Taşı, Döndür, Ölçekle ve Aynala'dır, K kopya
  ekler. (0280)
- Sıcak tutamaçta Enter ve Boşluk sırayla Esnet, Taşı, Döndür, Ölçekle ve Aynala'ya geçer; tıklama ya da yazılan nokta
  uygular. C (K da) kopyalar, B taban noktası, R başvuru, U geri, X çıkar; kip adları ST, MO, RO, SC, MI de yazılır.
  Kapı, pencere ve mahal tutamaçlarında kip yoktur, Enter yerleştirir. (9506, 0280'in Enter'ının yerine;
  [kaynak](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-DidYouKnow/files/GUID-BBEA1F71-EB16-4D49-80D9-970A6909F508.htm))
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
