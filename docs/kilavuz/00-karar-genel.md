# KentOS CAD kılavuzu — §0 Güncel karar özeti: Genel: kabuk, mimari kararlar, bakım, kurulum, eklentiler, kataloglar

> §0'ın bir alanı ([dizin](00-guncel-karar-ozeti.md)). Program genelinin kararları: modül ve istemci ayrımı, kabuk ve arayüz kiti, kurulum, eklentiler, kataloglar, bakım ve kaldırılanlar. Yeni karar bu dosyanın başına yazılır; en yenisi üsttedir.

- **Öznitelikler iki kısımdır: değişenler üstte kendi bölümlerinde, salt okunanlar altta katlanan Bilgiler'de. Değeri
  başka yerden gelen satır yerinde durur ve nereden geldiğini yazar (“Stilden”, “Kattan”); kilitli katman ve
  düzenlenmeyen veri katmanı bölümlerin üstünde bir kez, çözümüyle söylenir; alan ve uzunluk hep görünür. Satır ekleyen
  kod yalnız satırın değişip değişmediğini söyler, yerini `properties/arrange.rs` bulur (16 Aralık 2026;
  [ADR 9254](../adr/9254-inspector-changes-first-facts-below.md)).**

- **Programın kullanıcı için yazdığı dosyaların klasörünü tek yer söyler (`kentos_launch::folders`). Windows'ta ayarlar,
  düzen, bağlantılar, son dosyalar, kurtarma kopyaları ve Kitaplığım artık kaydedilir (`%APPDATA%` ve `%LOCALAPPDATA%`
  altında `kentos-cad`); önceden program yalnız `HOME` ve `XDG_…` tanıyor, Windows'ta hepsini bellekte tutuyordu. Bulut
  taslakları ve yerel kopyaları da orada artık yazılır. macOS ve Linux'un klasörleri değişmez (16 Aralık 2026; [ADR 9253](../adr/9253-user-folders-on-every-system.md)).**

- **Windows'ta `kentos-cad` 8 MB ana yığınla bağlanır (1 MB'la açılışta taşıyordu) ve kareler ekranın yenilenmesini
  beklemez: çizimin üstünde nişangâhın gecikmesi 56–63 ms'den 16 ms'ye indi. macOS ve Linux değişmez (16 Aralık 2026;
  [ADR 9252](../adr/9252-windows-main-stack-and-frames-without-the-refresh-wait.md)).**

- **Çizim alanının bir karesi harf ya da resim bırakınca pencere kendini uyandırır ve sonraki kareyi çizer; ekransız
  resim de istenen kareleri çizer, yazılar `KENTOS_DIAG_TEXT=canvas` olmadan görünür. İşlem penceresinin resimleri
  `.run/gui-evidence/isleme/`'dedir (8 Aralık 2026; [ADR 9400](../adr/9400-maintenance-plan.md) BK-104,
  plan/bakim.md BK-104).**

- **İşlem penceresinde en çok üç seçenekli seçim, etiketleri kesilmeden ayarlar sütununa sığıyorsa düğmedir, değilse
  açılır listedir; ölçü harf sayısıyla değil geçerli yazı tipi ve boyutuyla yapılır (8 Aralık 2026;
  [ADR 9400](../adr/9400-maintenance-plan.md) BK-103, plan/bakim.md BK-103).**

- **GeoJSON, KML/KMZ, GPX dışa aktar ve Farklı kaydet pencereleri kullanım izinden gösterdikleri sözlerle yanıtlar,
  Z'ler sorusu dahil; tıklamanın kuralı geçer: zaten öyle olan ya da kapalı denetim bir şey göndermez (8 Aralık 2026;
  [ADR 9400](../adr/9400-maintenance-plan.md) BK-102, plan/bakim.md BK-102).**

- **NCZ alımı anlamsal komuttur (`file.import.ncz`): Python, MCP ve ajan pencereyle aynı komutla alır. DXF'in
  girdisini ve kurallarını kullanır; NCZ'de olmayan seçenekler reddedilir, başka sistemdeki dosya `reproject`'siz
  alınmaz, `srid` dosyanın sistemini söyler (8 Aralık 2026; [ADR 9400](../adr/9400-maintenance-plan.md) BK-101,
  plan/bakim.md BK-101).**

- **İşlem araçlarının belgesi (`docs/PROCESSING.md`) bugünkü Rust altyapısını anlatır; işlem penceresinin ortak
  dosyası (`dialog.json`) yalnız sınamaların okuduğu tabloları tutar, komutların README'si durum saymaz (8 Aralık 2026;
  [ADR 9400](../adr/9400-maintenance-plan.md) BK-99, plan/bakim.md BK-99).**

- **Masaüstünün clippy borcu temizlendi (`make test-desktop`'un clippy'si yeşil); ağ sorusu kutulanır, sayı alanının
  hatası `NotANumber`'dır. Clippy'nin commit'ten önce koşulması sahibe sorulur (8 Aralık 2026;
  [ADR 9400](../adr/9400-maintenance-plan.md) BK-98, plan/bakim.md BK-98).**

- **Arayüz kitinin yazı ayarı onu veren iş parçacığınındır (süreç geneli değer yalnız ayar vermemiş olanlarındır);
  masaüstü onu her uygulamada koyar. Masaüstü takımının kararsız sınamalarının nedeni buydu: bir sınamanın 18 px'i
  başka sınamanın şeridini katlıyordu (8 Aralık 2026; [ADR 9400](../adr/9400-maintenance-plan.md) BK-97,
  plan/bakim.md BK-97).**

- **Tablonun Z ya da M iletisi noktada ve yazıda köşe demez (“noktaya kot verin”, çok parçalıda “her noktada”);
  taşımanın raporu türü dışa aktarım gibi her satırda Z varsa Z'siyle anar (`POINT Z`) (8 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md) karar 54, plan/geometri.md GM-54).**

- **Noktanın parçaya uzaklığı çekirdeğin tek işlevidir (`geometry::dist_to_segment`, `make guard` kopyalarını sayar);
  nesnenin Z'si olup olmadığı sözleşmenin tek yanıtıdır (`Entity::has_z`); sunucunun izdüşümü her eğriyi tek
  örneklemeyle yazar, Z'siz eğri masaüstünün kirişleriyle aynı yerlere düşer (8 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md) karar 53, plan/geometri.md GM-53).**

- **Kırpılan bloğun çerçevesi bloğun düzlemindedir; başka sistemdeki Z'li GeoPackage tablosu Z'leri olduğu gibi
  geçiyorsa bağlanır, çevrilecekse ya da kotlar bilinmiyorsa nedeniyle reddedilir; Alan komutunun deliğindeki Z'siz
  köşe kendi iletisiyle ve yoluyla reddedilir (8 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 52,
  plan/geometri.md GM-47).**

- **Üretme, dönüştürme ve genelleştirme araçları Z'yi yerine göre taşır: sonucun köşesi girdinin köşesinin, düz
  kenarının ya da girdiler tek kottaysa o kotun Z'sini alır; bir köşesi bulamayan sonuç Z'siz yazılır ve söylenir
  (8 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 51, plan/geometri.md GM-49).**

- **Çakışma ve Topoloji Z'li alanda çalışır: kesimin köşesi komşunun kenarının Z'sini alır (komşu Z'sizse alanın
  kenarınınkini), Z'siz komşunun köşesi Z uydurulmadan reddedilir; Topoloji'de alan komşunun köşesini o köşenin
  Z'siyle alır (8 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 50, plan/geometri.md GM-45).**

- **Z ile çiz kişinin ayarıdır (`drafting.drawZ`, Uygulama ayarları › Kenetleme › Kot; Harita ve Yol'da): araçtaki
  seçenek ayarı çevirir, program kapanınca da kalır; imleç etiketi üste geçince kenet adının üstüne binmez, yer yoksa
  imlecin soluna geçer (8 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 49, plan/geometri.md GM-41).**

- **İzlenen köşe, çizgiye oturtulan tık ve Akış'ın çizgi üstündeki köşesi çizginin oradaki Z'sini alır; Sürdür ve
  Biçim değiştir Z'li nesnede Z ile çiz'e uyar (açıkken yeni köşe sorulmadan Z alır), Z'siz nesneyi Z'siz bırakır;
  `cad.shapes.edit`'in noktaları `z` alır (8 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 48,
  plan/geometri.md GM-44).**

- **Dikdörtgen, Düzgün çokgen, Daire ve Yay Z ile çiz'i sunar, şekil ilk kenetin ya da çalışma kotunun düzlemine
  yazılır (dört komut `z` alır); Nokta seçime uyar: kenetin Z'si, yoksa Kot, yoksa çalışma kotu (8 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md) karar 47, plan/geometri.md GM-40).**

- **Yazılan noktanın üçüncü sayısı Z'dir (Harita `Y,X,Z`, Yol `X,Y,Z`; CBS'de Z'li veri sütununda); Z'yi almayan
  yerde (göreli giriş, Z ile çiz kapalı, Mimari) nokta verilmez, neden söylenir (7 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md) karar 46, plan/geometri.md GM-42).**

- **DXF ve DWG alımının planı ve doğrulaması çalıştırmanın hazırlığını koşar: sisteme çevirmede Z'leri sorar ve
  çevrilemeyeni `crs_mismatch` ile reddeder; `unit_ignored` bu komutlarda doğmaz (7 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md) karar 45, plan/geometri.md GM-51).**

- **Arayüz metinleri tablo dosyasını biçimiyle anar: “XLSX”, eski biçim “XLS”; başka uygulama bekçisi “Excel”i de
  arar, `EXCELNOKTA` takma adı kalır (7 Aralık 2026; [ADR 9400](../adr/9400-maintenance-plan.md), plan/bakim.md
  BK-96).**

- **Koordinat dönüşümünün iletisi, Kotlar ve epok'un bütçe satırı ve komut kataloğu başka bir yazılımla
  karşılaştırmaz; biçim adı (“PROJ dizesi”) kalır (7 Aralık 2026; [ADR 9400](../adr/9400-maintenance-plan.md),
  plan/bakim.md BK-95).**

- **Geometri motorunda XYZ; kot alanın kavramıdır, motorun değil (sahibin kararı).** Uygulanıyor (3 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md), [plan/geometri.md](../../plan/geometri.md) GM-20 … GM-34): köşelerin tek
  türü `Coords` (yer ve Z sütunu: yok, düz kot, köşe başına, eksik) ve başarım tabanı yapıldı (GM-20). Çekirdeğin
  yolları, alanları, halkaları, parçaları, spline'ı ve NURBS'ü `Coords` taşır; nokta ve çizgi Z'yi kendi alanlarında
  tutar. Sözleşme sınırda `Coords::read_or_plane`'le okunur (GM-21). Çekirdeğin işlemleri köşeye Z'sini kendisi
  verir: tutulan köşe kendi Z'sini, kenarda yaratılan doğrusal Z'yi alır; taşı, döndür, aynala, ölçekle Z'yi korur.
  Alan işlemlerinde kesişim Z'sini konu nesnenin kenarından alır. İki nesne arasındaki köşede uçlar ve kesim
  kenarlarının Z'sini alır. Bağımsız başvuru `scripts/fixtures/xyz_cases.py`'dir (GM-22). Uzat ve Uzat-kısalt uç
  kenarın eğimini sürdürür; Ötele'nin köşesi kaynağın karşılık gelen köşesinin Z'sini alır, en yakın noktanınkini
  değil; tutamaç ve Esnet köşenin Z'sini korur (GM-23, birinci kısım). Birleştir'de iki kotta buluşan uçların ikisi
  de kalır, aralarında düşey kenar olur; zincir yalnız uzayda düzse çizgi olur. Uygulama çekirdeğin verdiği Z'yi
  yazar; `carry_elevations` yalnız Z'siz dönen işlemde kalır (GM-23, ikinci kısım). Köprü kalktı: düzlemde kalan
  her yol bunu açıkça söyler (`Coords::plane`); derleyici Z'yi düşüren yerleri gösterdi (GM-23, üçüncü kısım).
  Köşe ortaklığı, Bitişik alan, Sürdür, Biçim değiştir, yaylı kenarda Kenarı kaydır ve NURBS'ün yönünü çevirme Z'yi
  kendi kuralıyla verir; çizilen noktanın Z'si yoktur (GM-23, dördüncü kısım). Eşit olmayan ölçekli bloğun
  patlatılan nesneleri Z'lerini korur; Dönüştür, genelleştirme ve kenar eşleme Z'yi şeklin köşelerine yazar (GM-23,
  beşinci kısım). Orta tutamacın ve köşe ortaklığının yeni köşesi kenarın üstündeyse kenarın oradaki Z'sini alır,
  dışındaysa Z'siz kalır (ADR 0160 §4; ADR 9407 karar 8 buna göre düzeltildi). Sahne sorgusu çekirdeğin verdiği
  Z'yi nesneye yazar (GM-23, altıncı kısım). Çizginin parçası, rotalar ve Toplu alan Z'yi çekirdekten alır (GM-23,
  yedinci kısım). Düzenlemeden sonra Z yapıştırılmaz: Z'siz geometri düzlemde yazılır, köşeleri taşıyan düzenleme
  köşenin Z'sini yerinde tutar; `carry_elevations` kalktı (GM-23, sekizinci kısım; ADR 9407 karar 11). Büyük
  düzenleme (10 000 köşe) 677 ms'den 6,8 ms'ye indi; alım ve eşyükselti GM-20'nin tabanıyla aynı (GM-23, süre).
  Z'li ve Z'siz köşe bir nesnede birleşecekse komut sessizce karar vermez: `mixedDimensions` yoksa sorar
  (`mixed_dimensions`, `needs_input`) ve hiçbir şey yazmaz. `work` Z'siz köşelere projenin çalışma kotunu verir,
  `drop` nesneyi Z'siz yazar ve söyler. Eski verinin karışık nesnesi ve blok patlatmanın parçaları sorulmaz. Çalışma
  kotu `workingElevation` proje ayarıdır, `.kcad`'de `kentos.working-elevation` uzantısıyla gelir. Masaüstünde soru
  çizimin üstünde karttır; Proje ayarları › Genel'de Çalışma kotu satırı vardır (GM-24, ADR 9407 karar 12).
  Kot ver'in dördüncü biçimi “Yol boyunca doldur”dur (D): eksik kotlu nesnenin her yolu kendi Z'li köşelerinden,
  düzlemde yol uzunluğuyla doldurulur; açık yolun uçları en yakın kenarın eğimiyle uzar. Doldurulamayan köşe
  `elevation_unfilled` ile söylenir, hiçbiri dolmuyorsa `nothing_to_fill` reddeder (GM-28, ADR 9407 karar 13).
  Çizim denetiminin sağlığı eksik kotlu nesneyi `missing_z` uyarısıyla, Z'siz köşeleriyle listeler; Geometri
  denetimi'nde bulgunun düğmesi Yol boyunca doldur'dur. Çoklu noktanın düğmesi kapalıdır, onarımı Patlat ve Sabit'tir
  (GM-28, ADR 9407 karar 14). Z'ye dayanan iş eksik kotu adıyla söyler. Arazi yüzeyi karışık kırık hattı `missing_z`
  ile bırakır, çoklu noktanın Z'li noktalarını alır. XYZ yaz `withoutZ: zero` ile karışık yolu reddeder. 3B uzunluk
  eksik kotta gösterilmez (GM-28, ADR 9407 karar 15). Sözleşmede noktalar Z'lerini taşır (`{x, y, z?}`): her nokta
  listesi tek birimdir, karışık liste ve iki kez verilen kot `invalid_input` ile reddedilir. Eski `zs`, `za`, `zb`
  ve ayrı `z` okunur, yazılmaz. Kalıcı özetler ve kimlikler eski biçimde hesaplanır; ortak durumlar değerleri
  değişmeden taşındı (GM-26, ADR 9407 karar 16). Kartın yanıtı soranın işini bitirir: soran araç kendi yazısından
  sonraki gibi sürer ya da biter, soran pencere kapanır; kart açık pencerenin üstündedir. Bağlı çizgiler izler Z'siz
  nesneye Z getirmez (ADR 9407 karar 17). Çekirdekte daire, yay, elips, yazı, tarama, blok yerleştirme, kılavuz,
  tablo ve resim kendi düzleminin Z'sini taşır (`z`). Dönüşümler onu korur, kesilen parçalar düzlemde kalır.
  Birleştir yalnız bir düzlemin yaylarını birleştirir, Çizimi temizle başka Z'deki nesneyi tekrar saymaz (GM-27'nin
  ilk dilimi, ADR 9407 karar 18). Sözleşme dokuz türün `z`'sini taşır; spline'ın noktaları ve NURBS'ün denetim ve
  uydurma noktaları `{x, y, z?}` listeleridir, eski `zs` ve `fitZs` okunur, `fit`'siz `fitZs` reddedilir. `.kcad`
  onları `kentos.xyz` uzantısıyla yazar, yalnız bir nesne Z taşırken. Köprüler (sahne sorgusu, biçimlerin bloğu,
  çizim motoru) Z'yi iki yönde taşır; nesnenin noktalarını yerinde taşıyan düzenleme düzlem Z'sini ve eğrinin
  Z'lerini korur, koruyamayan `elevation_lost` der. Taramanın yeniden oluşturulan sınırı taramanın düzlemindedir. DXF
  ve NCZ'deki Z GM-29'a, alan işlemleri ve eğrilerin öbür işlemleri GM-27b'ye kalır (GM-27'nin ikinci dilimi, ADR
  9407 karar 18). İşlemin koyduğu nesne kaynağının oradaki Z'sindedir: Böl ve Ölç'ün noktası nesnenin o yerdeki
  Z'sini alır, Z'li nesnenin Z'siz yeri `missing_z`, eğri boyunca o gün taşınmayan Z `elevation_lost` ile söylenir.
  Daire ve elipsin alanı düzlemindedir. Köşe yayı, iki kenarın yayın uçlarındaki Z'si bir nanometre içinde aynıysa o
  düzlemdedir, değilse Z'siz kalır ve `elevation_lost` der. Patlat bloğun parçalarını yerleştirmenin düzlemine koyar;
  Tara'nın taraması, sınırı tek düzlemdeyse o düzlemdedir (GM-27b'nin ilk kısmı, 4 Aralık 2026; ADR 9407 karar 19).
  Kot ver dokuz düzlem türünü düzleminde, spline'ı noktalarında, NURBS'ü denetim ve uydurma noktalarında alır;
  Kotu kaldır `elevation_lost` demez. Ölçü, yardımcı çizgi, ışın, raster, nokta bulutu, yapı öğesi ve kayıt kot
  almaz. Öznitelikler'in Kot satırı bu türlerde de var; eğride Yol boyunca doldur, eğri boyunca Z'yle gelecek
  (GM-27b'nin ikinci kısmı, 4 Aralık 2026; ADR 9407 karar 20). Spline ve NURBS eğrisi Z'sini boyunca taşır: Z'li
  eğri, planı Z'yle değişmeyen bir uzay eğrisidir. Spline'ın Z'si planın düğümlerinde dört noktasının Z'sinden,
  NURBS'ünki denetim noktalarının Z'lerinin ağırlıklı ortalamasıdır; Z'siz noktadan kurulan yer Z'sizdir. Böl ve
  Ölç'ün eğri üstündeki yerleri, Patlat'ın çoklu çizgisi, kapalı eğrinin alanı, Ötele'nin kopyası ve kesim çizgisi
  bu Z'yi alır; uzunluk planda ölçülür (GM-27b'nin üçüncü kısmının ilk dilimi, 4 Aralık 2026; ADR 9407 karar 21).
  Kot ver'in Yol boyunca doldur'u eğride de çalışır: spline'ın noktaları eğri boyunca, NURBS'ün denetim noktaları
  çokgen boyunca dolar; kuralın ulaşmadığı eğri ve çizim denetiminin eğri bulgusu eğrinin sözüyle söylenir, onarımı
  Sabit'tir (GM-27b'nin üçüncü kısmının ikinci dilimi, 4 Aralık 2026; ADR 9407 karar 22). Kır ve Buda'nın NURBS
  parçaları uzayda aynı eğridir: düğüm homojen koordinatta Z'yle eklenir, Z'siz denetim noktasının payı olan nokta
  Z'sizdir; `elevation_lost` denmez. Sınırlı Ötele'nin kopyası elipste düzleminde, spline ve NURBS'te eğrinin
  oradaki Z'sindedir; Oturt, Kauçuk levha ve bloğun eşit olmayan ölçeği eğrinin noktalarının Z'sini korur
  (GM-27b'nin üçüncü kısmının üçüncü dilimi, 4 Aralık 2026; ADR 9407 karar 23). NURBS'ün Z'si ilk Z'sine göre
  taşınır: tek kotlu eğri, parçaları ve kopyası o Z'de bit bit kalır; düğüm eklemenin dokunmadığı denetim noktaları
  yerini ve Z'sini korur (ADR 9407 karar 24). Eğriyi düzenle noktaların Z'lerini korur: geçiş noktalarından yeniden
  kurulan eğri her noktadan Z'sinde geçer, uç teğetinde Z uç kirişinin eğimiyle kalkar; eğrinin üstüne eklenen
  geçiş noktası eğrinin Z'sini alır, dışına eklenen Z'sizdir ve komut sorar (`mixedDimensions`); denetim
  noktalarından kurma, Düğüm ekle ve Çoklu çizgiye çevir Z'leri taşır (GM-27b'nin üçüncü kısmının dördüncü dilimi,
  4 Aralık 2026; ADR 9407 karar 25). Patlat ölçünün parçalarını noktalarının paylaştığı Z'ye koyar (iki nokta bir
  Z'de ya da kot işaretinin Z'si); paylaşılan Z yoksa Z'ler ölçünün değerleridir, parçalar Z'siz yazılır ve
  `elevation_lost` söylenir. Bloğun Z'li ölçüsü yerleştirmeyle yükselir, artık kayıp sayılmaz (GM-27b'nin son
  maddesi, 4 Aralık 2026; ADR 9407 karar 26). Birim ölçeği dokuz düzlem türünün Z'sini, spline'ın ve NURBS'ün
  noktalarının Z'lerini de ölçekler: Birimi değiştir ve başka birimli DXF bu Z'leri ölçeklemiyordu (GM-29'un
  düzeltmesi, 4 Aralık 2026; ADR 9407 karar 27). DXF dokuz düzlem türünü Z'siyle (merkezin, yazının, yerleştirmenin
  30'u; taramanın yükseklik noktası; kılavuzun köşeleri), spline'ı ve NURBS'ü noktalarının Z'leriyle, ölçüyü `za` ve
  `zb`'siyle yazar ve okur; Z'siz nokta 0 yazılır ve KentOS verisinde adıyla geçer. Blok yerleştirmesi Z'siyle blok
  kalır, yalnız Z'de ölçekli kotlu blok açılır. Kılavuzun köşeleri farklı kotlardaysa Z'siz alınır ve söylenir. Z'siz
  çizim baytı baytına aynı yazılır (GM-29'un DXF kısmı, 4 Aralık 2026; ADR 9407 karar 27). Kotlu bloğun yerleştirmesi
  DXF'e Z ölçeği 1'le yazılır, çünkü KentOS'un ölçeği Z'yi ölçeklemez; Z'si ters çevrilmiş kotlu blok da açılarak
  alınır (GM-29'un düzeltmesi, 4 Aralık 2026; ADR 9407 karar 27). Yerleştirmenin çizdiği parçalar (sahne, nesnelerine
  açılarak yazılan dışa aktarımlar, sunucunun izdüşümü) ve blok yolunun nesnesi de yerleştirmenin Z'siyle yükselir;
  önce yalnız Patlat yükseltiyordu (GM-29'un ikinci düzeltmesi, 7 Aralık 2026; ADR 9407 karar 27). NCZ'nin dairesi, yayı ve yazısı kaydındaki
  yüksekliğin düzlemindedir; 0 ve yazının kalem kalınlığı kot değildir (GM-29'un NCZ kısmı, 4 Aralık 2026; ADR 9407
  karar 27). Tabloya yazılan daire, yay ve elips düzleminin Z'sini, spline ve NURBS eğrinin Z'sini taşır (GeoPackage,
  CSV'nin WKT'si, veri katmanının kaydı); önce bu Z'ler düşüyordu (GM-30'un düzeltmesi, 4 Aralık 2026; ADR 9407 karar
  28). Veri katmanının kaydı Z uydurmaz, atmaz: sütunun Z'si üç durumdur (GeoPackage bayrağı 0, 1, 2; PostGIS'in
  tipi, tipsiz `geometry` isteğe bağlı) ve sütuna uymayan nesne onaran Kot ver biçimiyle reddedilir; önce Z isteyen
  sütuna 0 yazılıyor, öbürlerinde Z düşüyordu (GM-30'un ikinci düzeltmesi, 4 Aralık 2026; ADR 9407 karar 28).
  Dışa aktarım ve kaynağa taşıma çizim katmanının Z'lerini yazar: `z` verilmezse Z katmanınkidir (bazı nesneler
  Z'liyse her satır kendi Z'siyle); Shapefile ve PostGIS tablosu karışık katman için `mixed_elevations` ile sorar,
  taşıma onu ve eksik kotlu nesneyi Kot ver'i anarak reddeder; `z: true` eksik kotlu nesneye Z uydurmaz. Önce bütün
  Z'ler düşüyordu. Farklı kaydet'in Z boyutu üç seçeneklidir (GM-30'un üçüncü düzeltmesi, 4 Aralık 2026; ADR 9407
  karar 28). Yazı tablosunun satırının Z'si yazının düzlemidir: alınır, kaydedilince geri yazılır; taşınan yazıların
  tablosu onların Z'sini alır, karışık yazılar PostGIS'e taşınmaz. Önce yazı tablosu hep Z'sizdi (GM-30'un dördüncü
  düzeltmesi, 4 Aralık 2026; ADR 9407 karar 28, ADR 9114 §8). Var olan tabloya ekleme satırları sütununun Z'siyle
  yazar: Z almayan sütuna Z'li, Z isteyene Z'siz nesneyi dışa aktarım `unfit_elevations` ile sorar, taşıma reddeder.
  Önce PostGIS Z'leri sessizce düşürüyor ya da 0 veriyor, GeoPackage bayrağa uymayan satır yazıyordu (GM-30'un
  beşinci düzeltmesi, 4 Aralık 2026; ADR 9407 karar 28, ADR 9339). İşlem araçlarının yeni nesneleri Z'yi taşır:
  Kırp, bindirmeler, Birleştir, Onar ve Koordinat sistemine dönüştür'de tutulan köşe kendi Z'sini, kenarda yaratılan
  köşe kenarın Z'sini alır; Tampon düzlemdedir. Z'li ve Z'siz köşeyi birleştiren sonuç Z'siz yazılır ve söylenir,
  zaten eksik kotlu girdininki olduğu gibi kalır. Önce yol ve nokta sonuçları düzlemde kuruluyor, karışık alan
  sessizce yazılıyordu (GM-30'un altıncı düzeltmesi, 4 Aralık 2026; ADR 9407 karar 29, ADR 0201). Rota oluştur
  parçalarının Z'sini rotaya taşır: buluşan uçlar Birleştir'in kuralıyla birleşir (iki Z'de düşey kenar), ölçü
  düzlemdeki uzunluktandır ve Z'siz rotanınkiyle aynıdır; Z'li ve Z'siz parçayı birleştiren rota Z'siz yazılır ve
  söylenir. Önce parçalar ve rotalar düzlemde kuruluyordu. GM-30 bununla bitti (GM-30'un yedinci düzeltmesi, 4 Aralık
  2026; ADR 9407 karar 30, ADR 0224). Sunucunun CAD izdüşümü XYZ nesnede `geometry(…Z)` yazar: köşe kendi Z'sini,
  yayın iç noktası kenarının Z'sini açıyla, eğrinin noktası eğrinin Z'sini, düzlem türü düzleminin Z'sini alır. Bir
  konumu Z'siz kalacak izdüşüm (eksik kot, Z'siz delik ya da parça, Z'siz parçalı blok) düzlemdedir. Tek WKB kodeği
  veri sürücülerininkidir, çekirdeğin EWKB'si kalktı; var olan izdüşümleri `kentosd migrate` yeniden kurar (sürüm 2,
  migration 0055). Önce yalnız nokta Z'liydi (GM-31, 4 Aralık 2026; ADR 9407 karar 31). Katmanın koordinatlarını
  dönüştür Z'yi düşey datumuyla taşır: aynı düşey sistemde ya da datum kaymıyorsa Z geçer, aynı datum iki birimdeyse
  birimle çevrilir; öbür durumda komut sorar (`vertical_datum`): `z: geoid` geoit modeliyle ve datum kaymasıyla
  çevirir, `z: drop` Z'siz yazar ve söyler. Nesnelerin kotları `fromHeights`'tir; bilinmeyen kot datum kayarken
  varsayımla taşınmaz. Önce Z her durumda olduğu gibi kalıyordu (GM-32'nin ilk düzeltmesi, 4 Aralık 2026; ADR 9407
  karar 32). İşlemler'in Koordinat sistemine dönüştür'ü aynı kuralı sorar: Nesnelerin kotları ve Z'ler (Sorulsun,
  Çevrilsin, Bırakılsın) seçenekleriyle; Sorulsun'da kuralın sorusu aracın ret iletisidir (GM-32'nin ikinci
  düzeltmesi, 7 Aralık 2026). Dosya alımının açık dönüşümü (`reproject`) de aynı kuralı aynı girdilerle
  (`fromHeights`, `z`) sorar: DXF ve DWG, Shapefile, GeoJSON ve KML, GeoPackage ve onun yolundan geçen CSV,
  FlatGeobuf, Parquet ve GML. Önce alım Z'yi her durumda olduğu gibi bırakıyordu (GM-32'nin üçüncü düzeltmesi,
  7 Aralık 2026). Masaüstünün alım pencereleri soruyu katman penceresinin iki seçimiyle (Nesnelerin kotları, Z'ler)
  sorar; önce yanıtsız taşıyor, soruyu hata ya da “okunamadı” diye gösteriyordu (GM-32'nin dördüncü düzeltmesi,
  7 Aralık 2026). DXF ve DWG penceresi “Projenin sistemine çevir”i gösterir: okuma dosyanın kapsamını verir; önce kutu
  yalnız NCZ'de çıkıyordu (GM-32'nin beşinci düzeltmesi, 7 Aralık 2026; ADR 1109). WGS 84'e dışa aktarımda biçimin
  kotu kuralın hedefidir: GeoJSON'unki WGS 84 elipsoit yüksekliği, KML'inki EGM96 kotu; düşey datum değişiyorsa
  `cad.layers.export` sorar (yanıt `zMove`: `geoid`, `drop`). EGM96'ya geoit modeli olmadığından KML'de `geoid`
  reddedilir. GPX projenin kotunu metre yazar; MapLibre'nin GeoJSON'u Z'siz yazılır ve söylenir. Önce Z'ler biçimin
  kotu sayılarak olduğu gibi yazılıyordu (GM-32'nin altıncı düzeltmesi, 7 Aralık 2026; ADR 9407 karar 33).
  Masaüstünde Farklı kaydet… ile GeoJSON, KML/KMZ ve GPX dışa aktar pencereleri aynı kuralı komutun çekirdeğinden
  sorar: soru pencerede kalır, Z'ler (Çevrilsin, Bırakılsın) açılır, yanıtsız hiçbir şey yazılmaz. Önce pencereler
  Z'leri olduğu gibi yazıyor, Farklı kaydet soruyu yanıtlayamıyordu (GM-32'nin yedinci düzeltmesi, 7 Aralık 2026).
  3B uzunlukta düz kenar `hypot3` ile tek yuvarlanır. Önce düzlem uzunluğu ve yükseliş ayrı yuvarlanıyordu, √3 son
  basamağında kayıyordu. Taşı (`cad.entities.transform`, `move`) isteğe bağlı `dz` alır ve nesnenin tuttuğu her Z'yi
  yükseltir. Z'siz nesne düzlemde taşınır ve `z_not_moved` ile sayılarak söylenir. Masaüstünün Taşı ve Kopyala
  araçları `dY,dX,dZ` yazılışını alır. Ölçekle Z'yi ölçeklemez (GM-33, 7 Aralık 2026; ADR 9407 karar 34). Yeni
  nesnenin boyutunu Harita ve Yol'da kullanıcı seçer: Çizgi, Çoklu çizgi ve Kapalı alan'ın nokta adımlarında “Z ile
  çiz (Z)”. Seçim açıkken köşe kenetin Z'sini, kenet Z vermezse çalışma kotunu alır; imleç etiketi Z'yi gösterir.
  CBS'de veri katmanının geometri sütunu karar verir, Mimari'de Z kat kotundan türetilir. Boyut ilk kenete göre
  kendiliğinden değişmez. `cad.line.create`, `cad.polyline.create` ve `cad.polygon.create` noktanın `z`'sini alır;
  karışık liste reddedilir (GM-25, 7 Aralık 2026; ADR 9407 karar 35). Arayüzde koordinatın üçüncü ekseni Z'dir ve
  modülün iki ekseninden sonra gelir: Harita ve CBS'de Y, X, Z; Mimari ve Yol'da X, Y, Z. Öznitelikler'in satırları
  “Z (başlangıç)”, “Z (bitiş)”, “Z”; tutamaç etiketi, üzerine gelme kartı, Koordinat oku, köşe tablosu ve nokta
  tabloları da Z der. Bazı köşesi Z'siz nesnenin Z'sinin altında “(eksik kot)” yazar. Kot alanın sözcüğü olarak
  kalır: Kot ver, Kot oku, kot ölçüsü, kat kotu, ölçü noktasının “Kot (Z)”'si (GM-34, 7 Aralık 2026; ADR 9407 karar
  36). Planın dışında kalan açıklar madde değil nottur: [plan/geometri.md](../../plan/geometri.md) ve
  [plan/bakim.md](../../plan/bakim.md)'nin “Bekleyen notlar (dokunuldukça)” bölümlerinde durur, ilgili işe dokunulunca
  yapılır. Yapılmayacaklar: başka sisteme dışa aktarımda Z sorusu, KML için EGM96 ızgarası, ilk kenetin Z'siyle
  nesnenin Z'li olması, Taşı ve Kopyala'da dZ'nin öbür yolları, işlem araçlarında karışık Z için `work`/`drop`
  (7 Aralık 2026; ADR 9407 karar 37).
  - Boyut nesnenindir: XY ya da XYZ. XYZ nesnenin her köşesinin gerçek bir Z'si vardır.
  - Karışım sessiz olmaz: çalışma kotu verilir ya da `mixed_dimensions` ile reddedilir. Eski verinin eksik Z'si
    “eksik kot” denetimiyle bulunur, Kot ver'in “yol boyunca doldur” biçimiyle onarılır.
  - İşlem, yarattığı köşenin Z'sini kendisi verir; `carry_elevations` kalkar.
  - Sözleşmede nokta `{x, y, z?}`'dir. `.kcad` şeması değişmez; öbür türlerin Z'si `kentos.xyz` uzantısıyla gelir.

- **Tek lineer cebir temeli: `kentos-linalg` (sahibin kararı).** Yapıldı (3 Aralık 2026;
  [ADR 9406](../adr/9406-linear-algebra-base.md), [plan/geometri.md](../../plan/geometri.md) GM-01 … GM-09): `hypot3`
  (GM-01), crate ve `Vec2`/`Vec3` (GM-02), matrisler ve afin dönüşümler (GM-03), küçük sistemler ve özdeğerler (GM-04),
  yoğun (GM-05) ve seyrek sistemler (GM-06), yerel yardımcıların bağlanması ve bekçisi (GM-07), tek hücre ızgarası
  (GM-08) ve doğruluk düzeltmeleri (GM-09).
  - `make guard` geometrinin temelden kopyalarını sayar (GM-07): yerel vektör yardımcısı, `Vec<Vec<f64>>` matris,
    kökle yazılan uzunluk. Tabanları yalnız azalır. Temelle birebir aynı 71 yardımcı ona bağlandı (`Vec2::mid`,
    `cross_at`, noktası dizi olan crate'ler için `pt2` ve `pt3`). Kendi eşiğiyle yazılmış birim vektörler adlı kurala
    (`NO_LENGTH`, kalemin kilitlerinde `SAME_PLACE`), döndürmeler `Vec2::rotate`'e bağlandı. Yardımcı sayısı 124'ten
    37'ye indi; kalanların gerekçesi plandadır.
  - Yalnız `kentos-num`'a bağlıdır; hazır kitaplık alınmaz. Bağımlılık bekçisinin `only` kuralı bunu denetler.
  - Ona inenler: 21 çözücü ve özdeğer kopyası, 129 yerel vektör yardımcısı, dokuz dönüşüm türü.
  - Tekillik ve sıfır uzunluk kuralları adlıdır. 3B uzunluk `kentos_num::hypot3`'tür.
  - Gauss yok etmesi çarpanı sıfır olan satırı olduğu gibi bırakır; NaN pivot reddedilir.
  - Cholesky'nin kuralı da adlıdır (`Definite`). LU bir kez ayrılır, her sağ taraf için çözülür; `Qr` çağıranı
    olmadığı için yok.
  - Zarf Cholesky'si (GNSS ağı) ve seyrek Gram çarpanı (kısıt çözücüsü) de `Definite` alır; kodları olduğu gibi
    taşındı. Mimari bağların en küçük değişimi de Gram çarpanıyla çözülür; 400 duvarda en kötü ret yarıya indi.
  - İşlem sırası ortak çözücüden farklı olan kopya ortak sıraya geçer. Son basamaklarının ne kadar oynadığı ve iki
    sıranın tam çözüme uzaklığı ölçülür, plana yazılır.
  - Komşu araması için hücre ızgarası ve karıştırıcı `geometry-core`'un deposunda teke indi (GM-08).
    Karıştırıcı tektir (`store::quick`): tohumlu katlanmış çarpım, ölçümle seçildi. Altı kopyanın yerine geçti;
    eskilerden biri tam sayı kimlikleri tek kovaya, öbürü bitişik hücreleri kovaların %2'sine topluyordu. Tablonun
    dolaşma sırasına hiçbir sonuç dayanmaz: duvarın eşit başlangıçlı delikleri açıklık kimliğiyle sıralanır.
    Izgara tektir (`store::grid`): 22 ızgaranın yerine geçti, hücreler ve sonuçlar aynı. Hücreleri dolaşan dört yer
    bütün tablolar ters dolaştırılarak sınanır; köşe noktaları 55'ten 32 ms'ye indi.
  - Doğruluk düzeltmeleri (GM-09) ortak temelde yapılır. Simetrik 2×2'nin küçük özdeğeri artık determinantın büyüğe
    bölümüdür; determinant `kentos_num::diff_of_products` ile doğru yuvarlanır. Yassı elipste eski fark kesin değerden
    10¹⁶ sayı uzaklaşıyordu, şimdi en çok 2 sayı. Dengelemenin hata elipsi ve standart sapma elipsi de ona bağlandı.
    Sıfır uzunlukta NaN veren birim vektörlerden yalnız yolun süpürülen alanınınkine sıfır ulaşıyordu: koordinatlarda
    ayırt edilemeyen bir dingil aralığı artık NaN köşeler vermez, reddedilir.
    Üç noktadan yayın şişkinliği |u||v|'yi (u·v, u × v)'nin uzunluğundan alır: tek kök, dik açıya yakın en kötü
    hata yarıya indi. Elle yazılmış 140 uzunluk kökü `hypot`/`hypot3`'e geçti; kalan tek kök gölgeli kabartmanın
    normalidir (sonucu değiştirmez, süreyi %39 artırırdı). Oynayan saklanan çıktılar okunup kesin değerin en yakın
    sayısına geçti. Mimari bağlarda denklemler bağların sırasıyla sayılır: öncekilerin gerdiği yöne 0,001° içinde
    olan denklem yeni yön getirmez, tutmazsa çelişkidir. Eski yok etme mutlak 10⁻⁹ pivotla böyle iki denklemi bağımsız
    sayıp duvarı 95 km kaydırıyordu.

- **İçe aktarma penceresinde yaklaşık alınacak nesneler birincil düğmeyle kabul edilir: rapor sayıyorsa düğme “Kabul et
  ve içe aktar” der, yanındaki satır nesneleri sayar; kabul kutusu kalktı. Pasif düğme nedenini yanında söyler
  (uygulanmamış ölçü, sonlu olmayan sayı, seçilmemiş katman, projenin sisteminde olmayan koordinatlar) (1 Aralık 2026;
  [ADR 9405](../adr/9405-import-approximation-accepted-by-its-button.md)).**

- **İmar sembolünde TAKS/KAKS tek işarettir (sahibin sözü): bölünmüş dairede üstte TAKS, altta KAKS, en az değerle
  aralık; tür `taksKaks`, eski `taks`/`kaks` girdisi onu koyar, eski işaretler okunmaya devam eder; NCZ'nin dairesi tek
  işaret olur (1 Aralık 2026; [ADR 9399](../adr/9399-taks-kaks-one-sign.md)).**

- **Bloğun parçaları kutularıyla aranır: imleç altındaki nesneyi bulurken ve kenetlerken yalnız kutusu erişime giren
  parçaları dener (sorgu kutusunda yayın ve yaylı kenarın merkezi de var); büyük bloklu DWG'de imleç karesi 48 ms'den
  10 ms'ye (hata ayıklama derlemesi); tanı `perf::hover` (1 Aralık 2026; [ADR 9398](../adr/9398-block-pieces-found-by-their-boxes.md)).**

- **Harita projesi ölçmeciliğin eksenlerini konuşur (sahibin kararı): sağa Y, yukarı X, semt, dönmeler saat yönünde,
  yeni proje grad; Mimari ve Yol X sağa; CAD sahnesi (eksen simgesi) Harita'da kalır; kaynak `CadWork::survey_axes`,
  `Axes::Gis` → `Axes::Survey` (1 Aralık 2026; [ADR 9397](../adr/9397-harita-survey-axes.md)).**

- **Hayalet eksenler: sıfır noktasından (kullanıcı koordinat sisteminin başlangıcından) geçen soluk eksenler, artı
  yönü düz, eksi yönü kesikli, adları artı uçlarında (Mimari ve Yol X/Y, CBS ve Harita Y/X; ADR 0165 §4, 9397), ızgaranın üstünde, çizimin
  altında; sıfır noktasında ince halka ve soluk “0,0”; derece birimli haritada yok; ayar Görünüş › Eksenler
  (1 Aralık 2026; [ADR 9396](../adr/9396-ghost-axes-and-origin-mark.md)).**

- **Şeritte açılır listenin işareti dolu ▾'dir, adın renginde ve hep bir kelimenin yanında (bölünmüş, menü, katlanmış
  grup, hızlı erişim, sekme taşması, marka menüsü); grubun köşesi yazılı “Diğer ▾”; büyük bölünmüş düğmede iki yarı
  arasında çizgi yok. Sahibin görüşü: soluk 9 px ⌄ görülmüyordu (1 Aralık 2026;
  [ADR 9395](../adr/9395-ribbon-menu-sign.md)).**

- **Şeridin görsel dili: ızgara çizgisi 1,5, büyük ikon 32 px; büyük ikonlar ölçülen tek aile (mürekkep %8–36, 11–18
  birim, çizgi en çok 2,4; `icon_family_tests`); ikon tam piksele oturur (GPU'da kesirli yerde çizgisi ikileniyordu),
  öğenin `opacity`'si okunur; anahtar ikonunun köşesindeki noktayla, basılı değil; grubun ayarı köşe panelinin son
  satırı; DESIGN.md §7.3.1 tablosu (1 Aralık 2026, G30-49; [ADR 9394](../adr/9394-ribbon-visual-language.md)).**

- **Pasif düğme ipucunda nedenini ve çaresini söyler; bütün düğmeleri kapalı grup adıyla katlanır, sık kullanılan
  (`steady`: Pano) yerinde ve soluk kalır; boş projede hiçbir sekmede pasif düğme yarıyı geçmez (1 Aralık 2026, G30-47;
  [ADR 9393](../adr/9393-passive-buttons-and-groups.md)).**

- **Bölünmüş düğmede gövdeyle ok arasında ince çizgi, yalnız menü açan düğmede ok adın sağında; yüz ailenin adıdır,
  seçilen yol büyükte soluk ikinci satırda, küçükte ipucunda ve ikonda; her liste seçileni ✓ ile gösterir; büyük
  düğmelerin adı aynı çizgiden başlar (1 Aralık 2026, G30-46; [ADR 9392](../adr/9392-ribbon-button-kinds-and-chosen-way.md)).**

- **Her menü tek sütun (sahibin kararı); alt menü satırının yanında. Düğmeden açılan uzun listede (12'den çok komut)
  başında listenin kendi araması (Türkçe harf katlanır, takma adlar sayılır, Esc önce temizler) ve son çalıştırılan beş
  komut “Son kullanılanlar” başlığıyla; sağ tık menüsünde arama yok (1 Aralık 2026, G30-45; [ADR
  9391](../adr/9391-long-menus-columns-search-recent.md)).**

- **Şeridin ızgarası ve dengesi (1 Aralık 2026, G30-44, G30-48;
  [ADR 9390](../adr/9390-ribbon-grid-corner-and-tab-balance.md)).**
  - Grup büyük düğmelerden ve üçlü dolu sütunlardan oluşur; artan küçük düğmeler büyük çizilir, sütunun düğmeleri en
    genişi kadardır. Grubun adı ortadadır; seyrek araçlar ve grubun ayarı sağ alt köşedeki tek ⌄'dedir.
  - Seyrek araçlar türlerinin ailesindedir (Çizgi ▾, Nokta ▾, Daire ▾ …). Bir programda tek aracı kalan aile düz
    düğmedir; ailenin girişi bir CAD işine (`works`) ya da proje türüne (`modes`) ait olabilir.
  - Sekme en çok 40 komut taşır. Mimari, Mimari ve Belge ve teslim olarak ikiye bölündü; modülün sekmesi Giriş'ten
    sonra gelir. Eklentiler Yönet'tedir, projeden çıkan her şey Çıktı'dadır. CBS'ye Değiştir ve Yönet sekmeleri geldi.
  - Dar sekme satırında önce proje adı kısalır ve arama büyütece döner; sekmeler en son “+N” düğmesine taşar.
  - Kurallar katalogdan denetlenir (`scripts/dev/ribbon_rules.py`, `make guard`): 40 komut, tek düğmelik grup, yarım
    sütun, aynı sekmede aynı ad, bölümsüz uzun liste, iki seçenekli açılır menü.

- **`.kcad` belge şeması 257'de dondu (29 Kasım 2026; [ADR 9404](../adr/9404-kcad-schema-frozen.md), BK-60).**
  - Yeni şema numarası yazılmaz (`make guard`, `scripts/dev/kcad_frozen.py`). Bir modülün ya da eklentinin yeni verisi
    kendi modül sürümünü yükseltir (belirtim §6.1); paylaşılan belgenin yeni alanı ya da nesne türü adlı bir zorunlu
    uzantıyla gelir (§3.6.1: ad, yazma koşulu, okuyucu denetimi, iki okuyucunun listesi, örnek dosyalar).

- **Web uygulaması ve WASM kaldırıldı; TypeScript yalnız Bulut için (28 Kasım 2026;
  [ADR 9402](../adr/9402-web-and-wasm-removed.md), plan/bakim.md Aşama 8).**
  - `apps/web` ve `crates/wasm` yoktur, geri gelemez (`make guard`, `scripts/dev/removed_paths.py`). Son hâlleri
    `b00e8afb6` commit'indedir.
  - Komut kataloğu `catalog/v1/commands.json`, ayar şeması `catalog/v1/settings-schema.json`.
  - TypeScript `apps/portal/src/api/generated`'a, yalnız portalın kullandığı türler için üretilir: portalın kullandığı
    tür `derive(TS)`, adını andığı tür `ts(export)` alır.
  - Konaklar: komut `desktop` ya da `server`; ayar `desktop`. Tarayıcı istemcisi (`x-kentos-client: web`) portaldır.
  - Kaynakta kaldırılanları anan satırlar yalnız azalır; dokunulan dosyada temizlenir.
  - `jsmath`'in yerine geçecek sayısal temel araştırılıyor (BK-88); karar çıkana kadar bugünkü kurallar sürer.

- **İncelemenin doğruluk düzeltmeleri ve onlardan çıkan kurallar (28 Kasım 2026;
  [ADR 9401](../adr/9401-correctness-fixes-from-the-review.md), plan/bakim.md Aşama 1).**
  - **Halka hesapları tek yerde:** nokta halkanın içinde mi (`point_in_ring`, `point_in_rings`, `ray_crosses`),
    alan ve yön (`ring_area`), ağırlık merkezi (`ring_centroid`) geometri çekirdeğindedir
    (`kentos_geometry_core::geometry`), her nokta türü için. Yerel kopya yazılmaz: ham TM koordinatıyla toplanan
    merkez metrelerce, alan dördüncü basamakta kayar; küçük halkanın yönü ters okunur.
  - **Çizime yazılan sayı** gösterim kuralıyla yuvarlanır (`display::fixed`, ADR 0149), dilin kendi biçimlemesiyle
    değil.
  - **Dosyaya yazılan sayı** platformun matematik kitaplığına gitmez: aşkın işlevler `libm`'dendir, crate'in
    clippy.toml'u std yöntemlerini yasaklar (IFC crate'ine eklendi; bir BCF kamerası sistemden sisteme 1 ulp
    değişiyordu).
  - **Bir Kaydet birkaç komut yazıyorsa** hepsi ya da hiçbiri: `App::save_together` (`cad.changeset.apply`).
    `transact` ve `begin_group` ayarları geri almaz.
  - **Arka plan yanıtı soranındır:** aktarım pencereleri koşu numarası taşır (`exchange::Runs`); geç yanıt başka
    pencereyi kapatmaz. Ağır okuma arayüz iş parçacığında koşmaz.
  - **Kilitli katman:** komutun dışından silen yer kuralı atlar. Aracın kendi işaretleri `marks::take_away` ile
    kalkar; eskisi kilitli katmandaysa yenisi çizilmez. Dış başvuruyu kaldırma ve Yol çizimini yeniden üretme
    kilitli katmandaki nesneyi silmez.
  - **Kişiye ulaşan metin** her crate'te denetlenir (`other_names_tests`): başka program adı yok; arayüzün, komutun,
    aracın ve işlem aracının metninde ADR atfı yok.
  - **Üreteçler** sabit ortamda koşar (`scripts/fixtures/py`, ADR 9303). Kübaj ve Brükner üreteçlerinin dosyaları o
    ortamla son basamakta ayrışıyor (açık).
  - Sorgu katmanının metni SQLite'a tek deyim olarak gider; ifade ve süzgeç ayrıştırıcılarının derinlik sınırı var;
    hata kodu tablosu altı dosyada.

- **Bakım planı: kod incelemesi, biçim tabanı, tek denetim komutu (28 Kasım 2026;
  [ADR 9400](../adr/9400-maintenance-plan.md), [plan/bakim.md](../../plan/bakim.md)).**
  - İnceleme kodun okunmasından çıkar: bulgu dosyası ve satırıyla yazılır, alt ajanın bulgusu kodda doğrulanmadan plana
    girmez.
  - Biçim rustfmt'ın varsayılanıdır; `cargo fmt --all -- --check` denetimin parçasıdır. Boy sınırı biçimlenmiş kodu
    ölçer: satır sıkıştırmak ya da başka bir dolanma kabul edilmez, dosya bölünür.
  - Derleme istemeyen bekçiler tek komuttur (`make guard`); Claude Code'un `Stop` hook'u onu koşar. CI ve git hook'u
    yok.
  - Bir crate'in bütünleşik sınamaları tek ikilide toplanır (`tests/all/main.rs`).
  - Sıra: zemin → doğruluk düzeltmeleri → tek kaynak → masaüstü kabuğu → dev işlevler → ortak yardımcılar → `.kcad`
    şema zinciri → harness. ADR'ler 9400–9449.

- **Çizim yazı tipi Arial; etiketler kapalı başlar, nokta adları yazıdır (26 Kasım 2026, sahibin isteği;
  [ADR 9311](../adr/9311-arial-times-point-names-labels-off.md)).**
  - Yeni projeler Arial'la açılır; Times New Roman da seçilebilir. Program işletim sisteminin gerçek Arial'ını ve Times
    New Roman'ını kullanır. Dosyaları pakete konmaz (lisans): olmayan makinede aynı ölçülü ikizler (Arimo,
    Liberation Serif) çizer.
  - Katman, etiketlemesi açılmadıkça etiketlemez. Köşe noktalarını numarala adları köşeye Metin nesnesi olarak yazar.

- **Kurulum paketinin dizinleri (26 Kasım 2026, sahibin isteği; [ADR 9312](../adr/9312-install-layout.md),
  CLAUDE.md §26).**
  - Üç yer: `<program>`, `<kaynak>` (depoda `paket/`), `<kullanıcı>`. Yerleri tek modül söyler: `kentos_launch::install`.

- **Render motoru (23 Kasım 2026, sahibin isteği; [ADR 9200](../adr/9200-render-engine-research.md),
  [plan/render.md](../../plan/render.md), dal `render-motoru`).**
  - Çizim alanı arayüzden bağımsız bir motor olur: kamera, jestler ve bütün çizim içeriği motorda; kamera olayı
    `App::view`'ı çağırmaz; tuval kendi iş parçacığında kendi dokularına çizer, iced yalnız son dokuyu koyar.
  - Geçici resim tek kurala iner (kamera damgalı doku, dönüşümle gösterilir); bugünkü beş yeniden kullanma yolu kalkar.
  - Döşeme, görünüm ayıklaması ve LOD; görüntüde hiçbir nesne sessizce düşmez. NCZ ve DWG alımı aynı planda.
  - Aracın önizlemesi görünüm hareket ederken de çizilir (26 Kasım 2026, sahibin sözü “zoom esnasında görmeden ben
    çalışamam”; [ADR 9251](../adr/9251-tool-preview-drawn-while-the-view-moves.md)): işaretler, tutamaçlar ve taslak
    canlı kamerayı her karede okur; ölçü etiketi ve değer alanı noktasıyla kayar; kartlar durana kadar gizli.

- **Modül ve istemci ayrımı, saklama modeli (23 Kasım 2026, sahibin isteği; [ADR 9195](../adr/9195-module-separation.md),
  [ADR 9196](../adr/9196-storage-by-project-kind.md), [plan/ayrim.md](../../plan/ayrim.md), CLAUDE.md §25).**
  - Ekranı (şerit, paneller, alt sekmeler, katman menüsü, ayarlar, biçimler, sihirbaz) açık projenin modülü belirler;
    hepsi bir arada program da öyle. Her yüzey her modül için açıkça yerleşir; katman menüsü katmanın türüne de bakar.
  - Modüller ve istemciler (masaüstü, mobil görüntüleyici ve düzenleyici, web) ayrı yazılımlara bölünebilecek kadar
    gevşek bağlıdır: kabuk modülü tanımaz, modül tanımı ortaktır, bağımlılık denetimi yeni bağı reddeder.
  - CBS: veri ve öznitelikler veritabanında; proje dosyası yapıyı, stilleri, ayarları ve açıklamaları tutar ve dosyaya,
    veritabanına ya da buluta kaydedilir. CAD (Mimari, Harita, Yol): tamamı proje dosyasında; dosyaya ya da buluta
    (yalnız dosya revizyonu). Eski projelere taşıma yazılmaz (uygulama geliştirmede).
  - Uygulama sırası AY-02…AY-07; kurallar şimdiden yeni her işe uygulanır. AY-02…AY-07 bitti (AY-05'in kalanı ADR 9196
    §6'da; çekirdeğin katmanlarını crate'lere bölmek şimdilik bekliyor, ADR 9199 §5): ekran
    açık projeyi izler; katman menüsü modül × katman türü tablosundandır (ADR 9195 §5, `layer_entries.rs`); her
    modülün profili kendi klasöründedir, ortak katalog `catalog/v1/modules.json`, bağımlılık denetimi
    `scripts/dev/module_deps.py --check` (ADR 9195 §6); CAD türünün bulut projesi yalnız dosyadır (ADR 9196 §4).
  - AY-05 (ADR 9196 §5): CBS sihirbazı verinin ve proje dosyasının yerini sorar, amaçların tablolarını kurar; kayıt
    nesne tutan çizim ya da bağlı katmanı proje dosyasına yazmaz (masaüstü, Python, MCP aynı kuralla,
    `kentos_native_application::layer_kind`); içe alma tabloya gider; CBS'de bağlama yok (`bound_in_gis`); bulutta CBS
    yalnız veritabanıdır ve yükleme veri katmanlarının satırlarını aktarır.
  - Paketler (ADR 9199, AY-07): CBS (`apps/desktop-cbs`), Mimari (`apps/desktop-arch`), Harita (`apps/desktop-map`) ve Yol
    (`apps/desktop-road`) kendi paketlerinde, programlar `apps/kentos-cad`'de; Harita ile Yol'un ortak arazi işi çekirdekte (`terrain_work`).
    Çekirdek modülü adıyla anmaz (`module_parts`: kayıt, `ModuleParts`, `Message::Module`, `Dialog::Module`,
    `App.modules`). Sınamalar: çekirdek `-p kentos-desktop`, CBS `-p kentos-desktop-cbs`, Mimari `-p kentos-desktop-arch`, Harita
    `-p kentos-desktop-map`, Yol `-p kentos-desktop-road`, programlar arası `-p kentos-cad`. Modül paketlerinin sınamaları
    çekirdeğin sınama kitini (`testing`: files_testing, tools_scenes, tools_screens, sahne yardımcıları) kullanır.
    `src/gis` her modülün ortak CBS ve veri altyapısıdır (çekirdek; ADR 9199 §4.12), CBS modülünün kendisi kendi paketinde.
  - Mobil görüntüleyici ve mobil uygulama (ADR 9197, AY-08): istemciler ortak tanımda (`kentos_launch::Client`);
    görüntüleyici hiçbir şey yazmaz, mobil uygulama yalnız CBS'nin veri satırlarını sunucu komutuyla yazar; katmanın
    mobildeki davranışını masaüstündeki proje belirler: göster, düzenle, gösterme (ADR 9198; `LayerNode.mobile`,
    `.kcad` şema 256, `cad.layers.set`'in `mobile` işlemi; düzenle yalnız CBS'nin veri tablosunda; masaüstünde
    Görünürlük ▸ Mobilde ▸).

- **Main, yerel GUI kanıtları ve UX önceliği (27 Ekim 2026; kullanıcı kararı).**
  Mimari dal `3ad0decc7` ile main'e birleşti; çalışma main'de sürer.
  Gerçek fare/klavye ve ekran görüntüsüyle doğrulama sürer, ancak ham GUI
  görüntüleri Git'e eklenmez; yeni kayıtlar `.run/gui-evidence/` altındadır.
  Eski baseline görüntüleri yerel ignored kopya ve metin manifestiyle korunur;
  görüntü yokluğu doğrulama başarısı sayılmaz. Ortak kullanım ve geri getirme
  yolu [baseline kılavuzundadır](../../docs/baseline/README.md).
  Her yeni mimari adımda üreticinin resmî internet belgeleri araştırılır;
  kaynak ve KentOS tasarım kararı ilgili plan/ADR'ye yazılır. Görünür ayar,
  anlaşılır önizleme, az işlem, tek onay/Esc/undo ve dar ekran kullanılabilirliği
  kabul koşuludur. `plan/architecture.md` yalnız kanıtlanan alt maddelerle
  ilerletilir; bütün görevler bitmiş gibi sunulmaz.

- **Sekmeler daralmaz: oklar ve liste (30 Ekim 2026; [ADR 0806](../../docs/adr/0806-tabs-keep-their-width.md), dal `launcher-zarif`).**
  Sahibin sözü: “sekmelerin boyutları daralmasın sadece sağa sola kaydırma okları çıksın veya bir tane açılır menü kalsın … aynı zamanda oklar da olsun”. `Tabs`, yuvanın yığını ve alt panel tek kuralla (`tabs::Scroll`): sekme başlığı kadar geniş, kapatmanın yeri ayrılı, ikonuna inmez; sığmayan şerit kayar: sağda `‹ ›` (her basış bir sekme), tekerlek, kesilen kenar solar; `⌄` bütün sekmeler (yuvada `⋯`), seçilen görünür olur. Yuvada panelin eylemleri sekmelerin yanına sığmazsa kendi satırına iner (`Frame::toolbar`), kısa bilgi `Pane::meta` düşer. Şerit `metrics::row`. Elle gerçek pencerede denenmedi.

- **Veri tablosu: başlık bandı, satır çizgisi, hücre, sürüklenen sütun (30 Ekim 2026; [ADR 0805](../../docs/adr/0805-data-tables-head-rows-cells.md), dal `launcher-zarif`).**
  Sahibin sözü: “başlıklar içerikle bütünleşmiş ve satır gibi gözüküyor”. Başlık satırla aynı boyda kendi bandında (`Tokens::table_head`), yarı kalın, altında `border_strong`; bütün hücresi basılır, ok sıralıyken vurgu renginde, imleçte soluk, sağa hizalıda yazının solunda. Satır `RowBox`: en az `metrics::row`, altında `Tokens::rule`, tıklanmasa da aydınlanır. Hücreler bitişik (`cell_pads`), `Cell` çizgiden çizgiye doldurur (`Cell::tint`), yazı kaymaz; `table::text`, `table::number` “…” ile biter. `Table::grid()` sütun çizgileri; `Column::resizable`, `on_fit`. Yatay kayan tabloda dikey çubuk görünen kenarda. Elle kurulan başlıklar `table::band`, `table::title`; Metraj, Blok çizelgesi, Sözlük, Hesap sonuçları `Table`; Hesap tablosu `Cell`. Kilit: `widget/table/tests.rs`. Elle gerçek pencerede denenmedi.

- **Bileşenlerin tek dili: tek yükseklik, hücre ve çerçeve (30 Ekim 2026; [ADR 0804](../../docs/adr/0804-one-control-height-cells-and-frames.md), dal `launcher-zarif`).**
  Sahibin sözleri: “girdi bileşenlerden tamamını yüksekliği ayrı olmamalı aynı olmalı, combo ile input aynı olmalı”, “arkaplanındaki ızgara hücresini şık bir şekilde doldurması gerekli”, “kapatma düğmesi isteğe bağlı”, “boyutlandırma indikatörü çok sıradan”, “tüm bileşenleri kısacası gözden geçir”.
  Bütün girdiler ve eylem düğmeleri `metrics::control` (28), satırlar `metrics::row` (aynısı); ikinci girdi boyu yok (`.inline()`, `borderless`, `SearchBox::height`, `metrics::BUTTON` kalktı). Uygulamalar `text_input` kurmaz: `widget::text_field`, `bare_field`; düğmeler `metrics::action`, `action_small`, `icon`, `icon_small` (218 ham giriş, ~430 düğme geçti). Izgara hücresi `widget::Cell`: düzenleyici çizgiden çizgiye doldurur, yazılabilir gömük zeminde, salt okunur düz, durumları tek yerde, yazı kaymaz; `InputField`, `Select`, `NumberInput`, `DatePicker`, `TimePicker`, `ColorPicker`, `Segmented`'in `.cell()`'i. `PropertyGrid`, `PropertySheet`, `Inspector` tek satır (`sheet_row::SheetRow`, tam piksel) ve tek başlık. `Dialog::on_close`, `modal`, `no_close`; köşe tutamacı çerçevenin kendisi (`sizable::frame_mark`, yüzen pencereler de). Üzerine gelme `border_strong`, odak `accent_line`, hale yok (`focus_ring` kalktı). Seçili satır yumuşak zemin. Küçük yazı `Tokens::soft` (AA). Sözcükler mono değil. Kilit: `crates/ui/tests/control_heights.rs`. Elle gerçek pencerede denenmedi.

- **Launcher'ın görünüşü: masa, pafta ve levhalar (30 Ekim 2026; [ADR 0803](../../docs/adr/0803-launcher-sheet-and-plates.md), dal `launcher-zarif`).**
  Sahibin isteği: “daha estetik ve zarif”, “tüm uygulamalarımızın paneli”, “daha şık ve kaliteli”. Kenar çubuğu masada, sayfa üstünde yatan
  paftada; kart kutuları kalktı: resim (özgün 16:9, 800 × 450, `pictures.py`) ve altında yazı, zemin yalnız imleç üstündeyken, pencerede en çok bir
  dolu Başlat. Sayfa: çıkmış uygulamalar, Son dosyalar ile Güncelleme merkezi, Yakında (küçük ve soluk). Özet şeridi başlığın altında cümle, Uygulama
  ekle başlıkta, Tümünü güncelle Güncellemeler sayfasında. Üç uygulama her pencerede tek satırda (`cards::columns`), artan pikseller aralıklara
  (`Plan::gap_before`). Masada imar planı çizimi (`scripts/launcher/art.py`, `assets/art/imar.svg`). Kurallar DESIGN.md §7.18. Fare ve yazı olayları
  gerçek pencere ağacında sınanır (`view/interaction_tests.rs`); gerçek pencerede el ile denenmedi. Yeni bağımlılık yok.

- **Modüllerin sıkı ayrımı (30 Ekim 2026; [ADR 0802](../../docs/adr/0802-strict-module-separation.md)).**
  Sahibin sözleri: “her biri ayrı uygulama olarak çalışacak”, “bizde iki tür cad var mimari ve harita”, “arama kısmında
  ilgili modülde olmayan özellik aramada çıkmasın”, “blok gis içinde olmasa da olur, adres mimari içinde olmasa da olur”.
  Tek program dosyası: `kentos-cad` açıldığı adı okur (`kentos-mimari`, `kentos-harita`, `kentos-gis` ona bağlantı,
  `scripts/desktop/module_links.py`; ya da `--modul`); release'te semboller silinir (4 × 255 MB yerine ~216 MB). Her modül
  kendi pencere kimliği ve `.desktop` kaydıyla; launcher modülü kendi adıyla, yoksa `kentos-cad --modul` ile başlatır. İki CAD işi: `CadWork { Architecture, Map }` (Detay
  kalktı; yerel CAD Mimari'nindir). Yeni proje: Mimari sihirbazsız, Harita ve GIS türsüz iki adım. Modülün komutları
  (`Catalog::module_has`, `App::offers`): Komut ara, komut satırı, kısayollar, `App::run`, hızlı erişim, F1, menüler;
  başka modülün komutu `not_offered`'ın cümlesiyle reddedilir; kabuk komutları da modüle göre (`ribbon.json`'un
  `modules`'ü). Modülün yüzeyleri (`module_surfaces.rs`; her modülün profili kendi klasöründe, ADR 9195 §6): alt panelin
  sekmeleri, sağ panelin bölmeleri, durum çubuğu, ayar pencerelerinin bölümleri, katman menüsü, uygulama menüsünün
  biçimleri, Kaynaklar, bırakılan dosyalar.
  Araçların seçenekleri `Draft.offers`'tan (`ToolOption`: Mimari'de Semt, nokta adları, kayıtlı ölçü yok; GIS'te blok ve
  genişlik yok). Her programın kendi yerleşim dosyası (`yerlesim-<modül>.json`) ve ajan soketi (`masaustu-<modül>.sock`,
  MCP `desktop.attach`'ın `program`'ı); bulut kataloğu, kurtarma kopyaları ve pafta galerisi programa göre. CBS analizi
  GIS'in, çizim standardı Mimari'nin; Mimari'de Ölçme sekmesi yok (sorgu Görünüm'de). `kentos-cad` açık projenin
  modülünü sunar (ADR 9195).

- **KentOS Launcher ve ayrı modül programları (30 Ekim 2026; [ADR 0800](../../docs/adr/0800-kentos-launcher.md), [ADR 0801](../../docs/adr/0801-kentos-modules-and-their-programs.md)).**
  Sahibin isteği: görseldeki gibi bir launcher, Mimari CAD, Harita CAD ve GIS ayrı programlar, ileride Rust olmayan
  yazılımlar da. `kentos-launcher` (`apps/launcher`) uygulamaları `kentos.launcher-app/1` manifestlerinden okur (gömülüler,
  `uygulamalar/` klasörleri; herhangi bir program ya da web adresi), ayrı süreçte başlatır, Son dosyalar'ı gösterir;
  güncelleme servisi yoktur, düğmeleri nedenleriyle kapalıdır. Kartlar: Mimari, Harita, GIS; Yakında YOL, 3D, Afet (sahibin
  resimleriyle). Masaüstü artık kütüphanedir (`kentos_desktop`, birim testleri `cargo test -p kentos-desktop --lib`);
  program `kentos-cad` (hepsi, `--modul mimari|harita|cbs`; modül adlarıyla da, ADR 0802 §1). CAD
  projesinin işi `cadWork` (`.kcad` şema 135, opt-in): şerit işe göre (Mimari: Mimari sekmesi, Ölçme'de yalnız Sorgu;
  Harita: Plan, Ölçme, altlıklar, servisler ve kaynaklar), işi olmayan CAD çizimi bir kez sorulur, başka modülün dosyası
  o modülün programına devredilir. Ortak sözleşme `crates/native/launch` (modüller, komut satırı, `programs::find`, son
  dosyalar). Her programın yalnız kendi kodunu taşıması, paketleme ve modül başına sürüm açıktır (TODOS.md `OPS-10`,
  `OPS-16`, `OPS-17`).

- **Komut kataloğu dosyasında paylaşılan tanımlar (28 Ekim 2026; [ADR 0731](../../docs/adr/0731-command-catalog-shared-definitions.md)).**
  `commandCatalog.json` kataloğun 2. sürümüdür: şemaların `$defs`'i kataloğun üst düzey `$defs`'inde, her tanım bir kez
  (`CommandCatalog::shared`); 56,6 MB → 4,25 MB, büyüme tür sayısıyla. Bellekteki `catalog()` (MCP, başsız sunucu, Python'un
  yerli modülü) her şemayı yine kendi `$defs`'iyle verir. Dosyayı okuyan betik tanımları kökten alır (`sdk.py`, `coverage.py`,
  `history_calls.py`); şemayı tek başına isteyen `standalone`'ın kuralını uygular.

- **Eklentiler: `.kek` paketleri, kendi Python ortamı ve süreci (13–15 Kasım 2026; [ADR 8057](../../docs/adr/8057-phase-3-extension-packages.md)).**
  - Paket `.kek` v1: manifest, onaylanan yetenekler, içerik özeti; kurum kataloğu ve ilkesi; kaldırılır, önceki sürüme
    dönülür.
  - Her eklenti sürümünün kendi Python ortamı (uv, kilitten; önce kurulacak paketler gösterilir) ve kendi süreci;
    KentOS'a yetenek denetimli aracıyla erişir. Ayrı süreç korumalı alan değildir ve arayüz bunu söyler.
  - Katkılar: komut (şerit, sağ tık, komut arama), İşlemler aracı (tanımı kod yüklenmeden okunur, Kur'dan önce
    denetlenir), ifade işlevi `ext.<eklenti>.<işlev>` (çizim beklemez, kaydetme bekler), harita aracı (şekli KentOS
    çizer, eklentinin kodu yerleştirir), Python'suz veri kaynağı. Form düğmesi ve model adımı eklentinin aracını
    sürümü ve paket özetiyle sabitler (`ExtensionPin`); düğme hazır / bekliyor / kullanılamaz der, eklentisiz açılan
    model bir şey kurmaz, hangi sürümle yapıldığını söyler (sürüm farkı uyarıdır). Eklenti aracının yazdığı katmanın
    türetim kaydı eklentiyi ve ortamı taşır; dosyada CBS verisi sürüm 1 (belge şeması değişmez, ADR 8054 §10).
  - İşlemler aracı başsız konaklarda da (16 Kasım, ADR 8057 §70): tanımı `capabilities.runtimes`'ta `headless-python`
    bildiren araç MCP'de ve Python kitaplığında aynı kimlik, şema ve sonuçla, masaüstünün hazırladığı ortamda kendi
    sürecinde çalışır; bildirmeyeni başsız konak listelemez, çalıştırmayı süreç başlamadan nedeniyle reddeder. Başsız
    koşu eklentinin günlüğüne yazar (Ayrıntı onu da gösterir); araç çalışırken kullanıcıya sormaz, hiçbir konakta:
    sorulacak olan parametresidir (§73).
  - Denetim kuralı (`@ext.audit`) katmanları veri olarak okur, yazamaz; bulgular alt panelin Eklenti denetimi
    sekmesinde: Göster nesneye götürür, Düzelt kuralın komutunu tek geri alma adımıyla yürütür (yalnız yazma izinli
    eklentide).
  - Hata eklentinin adıyla söylenir, iz kaydı eklentinin günlüğündedir; Durdur önce sorar, 5 sn'de süreci sonlandırır;
    yazan çalıştırma tek geri alma adımıdır.
  - Yapay zekâ eklentiyi aynı adımlarla yazar: `extension.sdk` (MCP'de `kentos://sdk/ai-kek-pack`: rehber, kaynaktan
    üretilen `kentos.ext` imzaları, örnek), `extension.blueprint` (doğrulamadan geçen iskelet), `extension.workshop.write`
    (ajanın kendi atölye klasörüne), `extension.verify`, `extension.workshop.review` (paketler, kullanıcının Gözden
    geçir ve kur penceresine açar; kurmak kullanıcının); komut satırında `kentos kek sdk|new|verify`. Yerleşik ikonlar
    tire biçiminde yazılır (`space-number`), bilinmeyen ikon ret değil uyarıdır.
  - Eklentinin katmanları `schema.json`'da (`kentos.layerSchema` 1, KentOS'un sözcükleriyle); bir komut
    `ctx.apply_declarative_schema` ile kurar: var olana dokunmaz, eksiği tek geri alma adımıyla ekler; katmanın kimliği
    şema adıdır (`cad.layers.edit` `add` `id` alır); katmanın formu aynı adımda bağlanır.
  - Eklentinin paneli veridir (`kentos.ui.panel` 1: metin, metin/sayı alanı, seçim, onay, katman/alan/nesne seçici,
    düğme, tablo, ağaç, kart), dock'un Eklenti sekmesinde KentOS'un bileşenleriyle çizilir; düğmesi eklentinin bir komutunu
    panelin değerleriyle (`ctx.params`) çalıştırır, satırları panelin tablosuna gelir; nesne seçici çizimdeki seçimi
    alır. Kodu arayüz nesnesi almaz. Komutun `ctx.progress`'i çalışma bildiriminde ve başladığı panelde çubukla
    görünür. Birden çok panel açık kalır: Eklenti sekmesinin üstünde birer sekme; yanıt, gösterilmese de başladığı
    panele gider ve sekmesi işaretlenir. Tarih, saat, an alanları, çoklu seçim, gösterge ve grafik (KentOS'un grafik
    motoru), zorunlu alan (`required`: boşsa altında söylenir); büyük veri sayfa sayfa (tablo 200, kart 100 satır;
    ağaç bütün satırları sayar).
  - Kod kullanıcıyla ve paneliyle konuşur: `ctx.dialog` / `ctx.confirm` KentOS'un penceresinde bir panelin alanlarıyla
    sorar; panelden çalışan komut panelini çalışırken değiştirir (`ctx.panel.set/rows/say/focus/close`: değer, veriden
    seçenek, yazı, etkin/görünür; kullanıcının o sırada değiştirdiği alan onun kalır, yanlış istek kodun hatasıdır ve
    günlüğe de yazılır), `ctx.open_panel` komutun kendi panelini açar. Katmanın sağ tık menüsündeki komut tıklanan
    katmanı `ctx.params["layer"]`'da alır.
  - Ajanlar eklentiyle aynı kapılardan: eklenti denetimi `audit.run/report/apply_fix` (düzeltme sahibin koruyucusundan
    ve kullanıcının Onayla'sından), eklentinin İşlemler aracı iş olarak okuma kopyasında (pencere beklemez; iş başladığı
    çizime yazar), çalıştırmanın seçimi ekranda; eklentinin sözleri ajana veridir, talimat değildir. Plan kimliği yeni
    katmanın türetim anını dışarıda bırakır (önce yeni katman açan hiçbir İşlemler çalıştırması planlandığı gibi
    yürütülemiyordu). Manifest, katman şeması, araç tanımı ve panelin JSON Schema'ları SDK'da (`extension.sdk`).
  - Örnek ve bütün gösterimler `samples/eklenti-vitrini` (Vitrin) ile; yeni yetenek aynı değişiklikte oraya girer.

- **Web uygulaması iptal edildi (sahibin sözü, 24 Kasım 2026: “web uygulaması iptal edildi”).** 12 Ekim'in arası kalıcı oldu:
  web'e dönülmez, TODOS.md §0.2'ye yeni satır yazılmaz, ADR'ler web adımı yazmaz. Bulut portalı (`apps/portal`, ADR 9000) bu
  kararın dışındadır. Aşağıdaki 12 Ekim kaydı geçmiştir.
  - **Dondurma (sahibin kararı F3, 24 Kasım 2026):** `apps/web` kodu depoda donmuş durur (silinmez, düzenlenmez; portal
    onun `h()`, `Signal`, jeton ve sözleşme dosyalarını kullanır). Web'e özgü kurallar ve komutlar CLAUDE.md'den, kılavuzdan,
    `package.json`'dan ve `Makefile`'dan çıkarıldı; web istemcisi (`kentos_launch::Client::Web`) ileride web görüntüleyici için
    ortak tanımda kalır. Aşağıdaki 12 Ekim kaydındaki “web'in denetimleri”, “WASM bağlayıcıları derlenir” ve “geri dönüş planı”
    cümleleri artık geçerli değildir.
