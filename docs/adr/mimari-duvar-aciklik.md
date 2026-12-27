# Mimari: duvar, kapı, pencere ve ölçüleri

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Duvar

- Duvar kendi nesne türüdür (`wall`): yolu, kalınlığı, hizası ve ötelemesi saklanır; yüzleri bunlardan türetilir. Seçme,
  kenet ve tutamak duvarı bütün görür. (0339 §1)
- Stil bileşenleriyle duvarı tanımlar; KentOS'un yerleşik stilleri ofis şablonudur. (0339)
- Bileşenin önceliği vardır (1–9, küçük olan güçlü); birleşimi bu öncelik çözer. (0340 §1)
- Uçları 1 mm içinde buluşan duvarlar köşe yapar, ucu başka duvarın gövdesine giren duvar saplanır; temizlik duvar başına
  kapatılabilir. (0340)
- Düğümdeki geçiş kararı duvarın ucunda saklanır (`startPass`, `endPass`); kalınlık değişirken sabit kalacak yüz seçilir
  (`keep`). (0771 §1, §2)
- Birleşimde yay kendi çemberinde uzar. (8071 §1)
- Duvarın yüksekliği tek kuraldır (`Document::wall_height`): kendi yüksekliği varsa o, yoksa kat zinciri. (8040 §1)
- Duvar stilinin taşıyıcılığı (Evet, Hayır, dayanağı) yazılır; duvarın kendi beyanı stilinkinden önce gelir. (8137, 8090)
- Dış cephe silmesi ve harpuşta, kaplama olan kiriş bandıdır (`covering`). (8173)
- Giydirme cephede kapı ve pencere ızgaranın hücresini doldurur; araç açıklığı yazmadan önce hücreye oturtur. (8129)

## Çizme ve düzenleme

- Dikdörtgen duvar iç ölçü, dış ölçü ya da eksenle verilir; yokluğu iç ölçüdür. (0656)
- Kapalı çizgiden duvar yapılır; ortak odalarda sınırlar tek duvar ağına çevrilir, aynı sınır iki odanın birden iç ölçüsü
  olamaz. (0666, 0667)
- Büyük ağda çakışık kenar ön kontrolde reddedilir; kaynak köşe sayısı 200 000'i geçemez. (0669)
- Ölçülü bölme bir kaynak kenarı izler, yaylı kenar da kaynak olabilir. (0657, 0734)
- Bölmenin ölçüsü bağ olarak tutulabilir: net yüzler ya da eksenler arası; yaylı kaynakta bağ reddedilir. (8049)
- Oda aracı duvarı, mahali ve adını tek adımda yazar. (8021) Duvar çizilirken “Kapanınca mahal” açıksa kapanan duvar
  mahaliyle birlikte yazılır. (8022)
- Esc duvar zincirini korur: çizilen parçalar Enter'daki gibi yazılır, ikinci Esc araçtan çıkar. (8001)
- Aracın kalınlık, hiza ve benzeri seçenekleri imlecin yanındaki kutudadır; Tab sırasıyla gezilir. (8018)
- Kenet işareti bina diliyle söyler: Duvar yüzü, Duvar ekseni, Çekirdek yüzü, Açıklık kenarı. (8020)
- Duvarın iki yanındaki mesafe geçici ölçüdür: yazılan değer duvarı kaydırır, kilit bağ kurar, + kalıcı ölçü yazar. (0710,
  0770, 8019)
- Aksa mesafe de geçici ölçüdür; hangi referansın kullanıldığı kullanıcının seçimidir ve tutulur. (0728)
- Ölçü değerinde uzunluk birimiyle yazılır (`3 m`, `10 cm`); sınır dışı metin uzunluk sayılmaz. (0661, 0676)
- Duvar yerini değiştirince bağlı odalar ve kısıtlar izler; reddedilen bağ yerinde vurgulanır ve oradan kaldırılır. (0770,
  0780, 0790, 0797)

## Kapı, pencere, boşluk

- Açıklık duvarına bağlıdır; duvarı silinirse ya da açıklık taşarsa işaretlenir (`hostGone`, `offWall`). (0341)
- Yerleştirme duvar ucundan, iki pervazla ya da örnekten yapılır; mesafenin başlangıcı pervaz, merkez ya da menteşedir.
  (0662)
- Dağıtım aralığı net ya da merkezden, ya da duvara sığdırılarak verilir; hepsi aynı açıklık komutundadır. (0665)
- Tutamak aynı `Rehost` komutunu kullanır, Python ve ajan da aynı girdiyi verir. (0663)
- Açıklığın iki yan mesafesi geçici ölçüdür ve değeriyle taşınır. (0701)
- Tip projenindir; tipten gelen değeri örnek değiştirebilir. Yeni tip sürümü istisnaları korur, kilitli katmandakini
  atlar, sığmayanı reddeder ve hepsini sayar. (0772)
- Net geçiş ve kanadın taradığı alan başka duvar, kolon ya da kapıyla çakışıyorsa bildirilir. (0772, 0787)
- Döner, cebe giren ve katlanır kapı ile kayar kapının bindirmesi, XOX düzeni ve eşit olmayan iki kanat ayrı açılış
  türleridir; cep duvarın metrajından düşülür. (0777, 0787, 0792, 0807)
- Niş, baca ve tesisat boşluğu açıklık biçimleridir; plan kesmesinin altında ya da üstünde kalmaları gösterimi belirler.
  (0719)
- Kasalar, kanatlar ve pervaz ölçeğe göre çizilir; 1:200'de açılma yayı çizilmez, pervaz 1:50'den itibaren görünür. (8010)
- Numara yerleştirirken kendiliğinden verilir ya da yazılır, “Yok” seçilebilir. (0714)
- Doğrama kodu tipin üstündedir; etikette kod ve ölçü ayrı değerlerdir. (8028)

## Çizim dili

- Kalın ve ince parça oranı ISO 128-23'ündür; kalınlık nesnenin kaleminin payıdır, mutlak değer değildir. (8009)
- Çizgi grubu ölçeğe göre seçilir; kalem 1:50'deki genişliği sayılır, DXF nesnenin kendi kalınlığını yazar. (8013)
- Tarama malzemesi TS 5319'un simgeleridir; kolon 1:20'de betonarme taramasıyla çizilir. (8014)
- Duvar ayrıntısı yakınlaştırmaya göre seçilebilir; ayrıntı açıkça yazılmışsa o kalır. (0696)
- Kesme yüksekliği her yerden aynı ayardır; kesmenin üstündeki pencere üst çizgileriyle, duvar açıklığı planda gösterilir.
  (8012)
- Tadilat durumu grafik diliyle ayrılır: mevcut, yıkılacak ve yeni parçalar görünüme göre çizilir. (8039, 0346 §2)

## Ölçü dizileri

- Duvarın yüzü boyunca ölçü dizisi kalıcı tariftir: dizinin üyeleri aynı kimlikle yenilenir. (0695)
- Kapalı ve çok kenarlı duvarda dizi, ölçtüğü kenarı da taşır. (0700)
- Bir kesen çizgiyle iç ölçü zinciri yazılır; çizgiden geçen her yer ölçüye girer, sonradan eklenen duvar zincire
  katılmaz. (0711)
- Cephe, duvar grubu ve mahal ölçü dizileri kaynaklarını ve üyelerini saklar; paftadaki ölçeğe göre yazı yeri üye başına
  tutulur. (0729, 0730)
- Planı ölçülendir dış duvarları kendi bulur ve cephe başına sıralar kurar; olmayan sıra boş kalır. (8026)

## Planı tanıma

- Patlatılmış DXF ya da DWG planında duvar bantları paralel çizgilerden, açıklık boşluktan ya da silme maskesinden
  bulunur; sonuç duvar ve açıklık nesneleridir. (8048)
- Kapının yayı boşluğu kapatmalıdır; yaysız kanat yalnız boşluğun üstünde duruyorsa o boşluğundur: söveye bitişik duran
  kanat yandaki kapınındır. (8048, 9521)
- Yayı ve açık kanadı çizilmemiş, panelleri duvar boyunca uzanan kapı sürme kapıdır; kanat sayısı panellerinden sayılır,
  net geçişi buna göre çıkar. Panelleri eğik duran katlanır kapı eskisi gibi okunur. (8048, 9522 §28)

## Çizgiden duvar ve evre

- Çizgiden duvar (`cad.walls.convert`) katı girdide alır; verilmezse katsız çalışır. (0668)
- Kilitli altlıktan, kaynağı koruyarak duvar yapılabilir; duvar altlığın katmanına yazılmaz. (0798 §3)
- Yeni oda yıkılacak duvarla, var olan oda yeni bölmeyle sınırlanmaz. (0798 §3)
