# D. Türkiye'de bir imar planı programla nasıl çiziliyor

Okuma tarihi: 16 Aralık 2026. Kapsam: uygulama imar planı (UİP, 1/1000) ve nazım imar planı (NİP, 1/5000).
Durum: TASLAK 1 (okunanlar yazıldı; yayımlanmış plan örnekleri ve gösterim ekleri tamamlanıyor).

İşaretler: **[B]** belgede okundu, **[R]** ekran resminde ya da paftada görüldü, **[Ç]** birden çok belgeden çıkarım,
**DOĞRULANAMADI** kaynağı bulunamadı. "Yaygın yerli program" = Türkiye'de en çok kullanılan yerli CAD/CBS programı; adı ve
adresi bilerek yazılmadı.

## 1. Baştan sona iş sırası

Dört bağımsız kaynak aynı sırayı verir: İller Bankası'nın plan süreci (uzmanlık tezi, 2018), bir OSB'nin imar planı teknik
şartnamesi, YTÜ Planlama 6 stüdyosu, yaygın yerli programın adım adım öğreticisi (Nisan 2026) ve bakanlık programının
eğitim izlencesi.

| # | Adım | Girdi | Çıktı | Dikkat edilen | Zaman / hata |
|---|---|---|---|---|---|
| 1 | Altlık | onaylı ve koordinatlı halihazır, kadastro, üst ölçek plan, meri plan | tek koordinat sisteminde üst üste duran altlık | halihazırın güncelliği, koordinat birliği, enerji hatlarının işlenmiş olması | yüksek: kadastro ile halihazır farklı ölçek ve sistemden gelir |
| 2 | Eşikler | jeolojik-jeoteknik etüt (UA, ÖA, AJE, UOA), kurum görüşleri, eğim | eşik sentezi paftası | her kurum görüşü bir analiz paftası; AJE ve UOA yapılaşmaya açılmaz | orta: görüşlerin plana aktarılmadığı sonradan çıkar |
| 3 | Plan onama sınırı | karar, kadastro | kapalı tek alan | tek ve kapalı; rapor, DOP ve e-Plan kapsamı buradan okunur | düşük, ama yoksa teslim durur |
| 4 | Nüfus ve yoğunluk hedefi | NİP, projeksiyon | hedef nüfus, donatı ihtiyacı | EK-2 nüfus bandı | orta |
| 5 | Yol aksları | NİP yolları, eğim, mevcut yollar, kadastro yolları | kademeli yol ağı | ucu açık yol kalmaz, süreklilik, eğim | yüksek: bütün sonraki adımlar buna bağlı |
| 6 | Yol kenarları | genişlik, kaldırım, refüj | ada kenarı, kaldırım, refüj çizgileri | toplam genişlik kaldırım ve refüjü içerir | orta |
| 7 | Kavşak ve köşeler | kesişimler | kırılmış ya da yuvarlanmış köşeler | her köşe aynı kural | **çok yüksek: her kesişim tek tek** |
| 8 | Adalar ve kullanım | kapalı alanlar | kullanım verilmiş adalar | boşluk ve bindirme yok | yüksek: her ada tek tek |
| 9 | Yapılaşma koşulu | yoğunluk, nizam | adada yerleşim ve yapılaşma işareti | adada tek koşul; farklı koşul = ada ayrım çizgisi | **çok yüksek: her ada tek tek, iki ayrı işaret** |
| 10 | Yapı yaklaşma sınırı | ön, yan, arka çekme | ada içinde kesik çizgi/alan | yol cephesine göre değişir | yüksek: elle paralel çizgi |
| 11 | Donatı, DOP denetimi | adalar, nüfus | tablolar, eksik listesi | EK-2 ve DOP sınırı | orta; eksik çıkarsa 5–9'a dönülür |
| 12 | Kadastro eşleşmesi | kadastro | küçük kaydırmalar | az parsel bölme, fiili bina, tek malikte kamu alanı | yüksek |
| 13 | Parselasyon önerisi (isteğe bağlı) | en küçük parsel, cephe, derinlik | ifraz çizgileri | en az cephe ve derinlik | yüksek: parsel parsel |
| 14 | Yazı ve işaretler | genişlikler, kot, ada no | yol genişliği, kırmızı kot, adlar | yazı üst üste gelmez | yüksek |
| 15 | Plan notu ve lejant | kullanılan gösterimler | pafta lejantı, not metni | yalnız plandakiler | orta |
| 16 | Pafta ve rapor | pafta bölümü | 1/1000 paftalar, açıklama raporu | rapor ile pafta aynı sayıyı söyler | orta |
| 17 | e-Plan teslimi | PlanGML, GeoTIFF, KML, ekler | plan işlem numarası (PİN) | şema, topoloji, öznitelik | **çok yüksek: kontrol–düzelt döngüsü** |
| 18 | Meclis, 1 ay askı, itiraz | itirazlar | düzeltilmiş plan | en çok itiraz yol ve yapılaşma koşuluna | – |

Kaynaktaki dayanaklar:

- İller Bankası süreci: araştırma ve sentez → 1/5000 ve 1/1000 tasarı → yerinde inceleme ve düzeltme raporu → kesin plan →
  çizim tekniğine göre denetim → meclis → 1 ay askı → itirazların bir defada işlenmesi [B, uzmanlık tezi 2018].
- OSB şartnamesi: onama sınırı → onaylı koordinatlı halihazır → jeolojik uygunluk → kurum görüşleriyle eşik sentezi →
  alternatifler → NİP (ada bazında) → UİP (ada, parsel, yol, çekme mesafesi) → plan notu → teslim. Kural: "ucu açık, gidiş
  güzergâhı belirsiz yol bırakılmaz" [B].
- YTÜ Planlama 6: NİP kararı → UİP ölçeğine aktarma → mahalle şemaları → ada çözümü, yol enkesiti, kütle etüdü, yoğunluk →
  plana aktarma → not, rapor, hesap [B].
- Yaygın programın öğreticisi ve bakanlık programının eğitimi: proje → altlık → **yol** → kavşak/köşe → **kullanım** →
  **işaretler** → lejant, not → hesap → pafta → PlanGML [B].

## 2. Çizimin çekirdeği

### 2.1 Yol aksı

- Plancı yolu **aksından** çizer: nokta nokta tıklar; genişlik, kaldırım ve refüj yan paneldedir, çizim sürerken değişir.
- Yaygın yerli program: "aksis" ile çizimde sol ve sağ taraf ayrı sekmedir, **yarı genişlik** girilir (17 m yol → 8,50).
  Kaldırım, refüj, kalınlık, cephe türü (önerilen, korunan, düzeltilen) da taraf başına sorulur; tutma noktası yol, kaldırım
  ya da refüj kenarına alınabilir. Arazi modeli varsa imleçle boykesit ve enkesit izlenir [B, R].
- İkinci yol: önceden çizilmiş çizgiyi "paralel" ile yola çevirmek. İş bitince eski çizgiyi kullanıcı siler [B].
- Bakanlığın ücretsiz programı: aynı panel, Esc bitirir [B].
- Türk plancı-akademisyenin QGIS eklentisi (açık kaynak, §4.2): yol tipi, şerit sayısı ve genişliği, refüj, sol/sağ kaldırım,
  köşe yarıçapı; enkesit panelde gerçek oranıyla çizilir; aks imleçle önizlenir; uç 0,5 m'den yakınsa aksa bağlanır, 2 m'ye
  kadar kısa kalan uzatılır; Shift açı kilidi (15, 30, 45, 90) [B].

### 2.2 Yol kenarı (ada kenarı)

- Kenar akstan **üretilir**, elle çizilmez: ada kenarı = ±genişlik/2; kaldırım = ada kenarından içeri kaldırım kadar;
  refüj = ±refüj/2. Taşıt yolu = yol − kaldırımlar − refüj [B].
- Yaygın programda kenar çizgileri ayrı katmanlara düşer (ada kenarı, kaldırım, refüj, yaya yolu). Çizgi kalınlığı UİP'te
  toplam genişliğin onda biridir (program kendisi hesaplar) [B].
- Yolun genişliği sonradan değişirse "Yol Düzenle" iki seçenek sunar: kullanım alanı sabit kalsın ya da yol sabit kalsın [B].

### 2.3 Kavşak köşesi

- Yaygın program: her kesişime **tek tek** daire çizilir (merkez, yarıçap). Sorulanlar: ada köşesi kırma (dik ve yatay
  mesafe, örnek 5), kaldırım yuvarlatma yarıçapı (örnek 5), "Oto" (yarıçap açıdan ve kaldırımdan bulunur). Kenarlar kesilir
  [B, R].
- Kavşaksız köşe için ayrı komut: kır (örnek 3×3), yuvarlat (örnek 2), serbest; iki çizgi işaretlenir, **artan çizgi elle
  silinir**. Refüj ucu kapatma ayrı komuttur [B].
- QGIS eklentisi: kavşak kendiliğinden açılır, köşe yuvarlanır. Ada kenarı R, kaldırım bordürü R + kaldırım genişliği (eş
  merkezli); öntanımlı R = 3 m. Gerekçesi: onaylı 1/1000 planlarda ada köşesi yaylarının ortancası 2–3 m [B, geliştiricinin
  ölçümü]. Ana yolla birleşen ara sokakta büyük yarıçap geçerlidir.

### 2.4 Yol genişliği yazısı

- Genişlik yol üstüne konan **daire içindeki sayıdır** [B, R].
- Yaygın program: ayrı "Yol" işareti penceresi; "Genişliği Yoldan Oku" iki ada kenarından ölçer (kenarlar paralel
  olmalıdır), "Yola Paralel", "Yol genişliğine göre boyla". Her yola tek tek konur [B].
- QGIS eklentisi (NİP): daire çapı = genişlik × 1,40, merkezi aks üstünde; tam kısım ortada, küsurat sağ üstte altı çizili ve
  iki haneli (12 → "12" ve "00"). **Ata** düğmesi bütün ağa kendiliğinden koyar: genişliği komşusundan farklı her yola bir
  tane, en uzun parçanın ortasına; elle eklenen ve kaldırılan korunur. Aks taşınınca işaret de gider [B].

### 2.5 Yapılaşma koşulu işareti

İki ayrı işaret vardır; ikisi de adanın içinde durur [B, R].

| İşaret | İçinde ne yazar | Örnek |
|---|---|---|
| Yerleşim (nizam) | nizam harfi ve kat, üstte ön, altta yan (varsa arka) çekme | A-2, B-5, BL-8; üst 5, alt 3 |
| Yapılaşma – emsal | emsal ve en çok yükseklik | E=1.50 / Yençok=3 Kat |
| Yapılaşma – TAKS/KAKS | TAKS/KAKS kesri, istenirse en az değerler | 0.40/0.80; 0.25-0.50/2.00 |

- Nizam: bitişik B, ayrık A, blok BL, ikiz, ayrık ikiz, serbest [B].
- Yürürlükteki yönetmelikte Yençok, eski planlarda Hmax yazılır [B].
- Yaygın programda pencere doldurulur, işaret imlecin ucuna gelir, **her adaya bir kez tıklanır**; sonra öbür pencere.
- Bakanlık programında işaret adaya konunca adanın özniteliği yazılır, öznitelik değişince işaret değişir [B].

### 2.6 Yapı yaklaşma sınırı

- Yaygın programın plan sekmesinde bu sınırı çekmelerden üreten komut kılavuzda yoktur. Kılavuz yalnız çizilmiş çizgilerin
  teslimden önce alana çevrilmesini anlatır. Otomatik üretimi: DOĞRULANAMADI.
- e-Plan denetimi bu sınırı, kaldırımı ve refüjü **kapalı alan** ister; çizgi hatadır [B].

### 2.7 Zaman yiyen adımlar

1. Kavşaklar ve köşeler: kesişim başına pencere + iki tık + artık çizgi temizliği.
2. Ada başına üç iş: kullanım ver, yerleşim işareti, yapılaşma işareti.
3. Yol genişliği işaretlerini tek tek koymak.
4. Yapı yaklaşma sınırını elle paralel çizgiyle kurmak, sonra alana çevirmek.
5. Parselleri tek tek ayırmak (öğreticideki 17 parsellik ada yaklaşık 47 adım).
6. e-Plan denetiminin bulduklarını ayıklamak.
7. Aks sonradan değişince 1–4'ü baştan yapmak: yaygın programda ada ve işaret aksa bağlı değildir [Ç].

## 3. Yaygın yerli program ayrıntısı

(Kılavuz 8.4 sürümü, sayfalar Şubat–Ekim 2025; sürüm notları 3 Kasım 2026; öğretici Nisan 2026. Hepsi 16.12.2026'da okundu.)

### 3.1 Plan sekmesi

- **Plan:** yeni plan (şablon: yürürlükteki yönetmelik, eski, özel), proje değişkenleri, plan dönüştür, kademe dönüştür.
- **Hesap:** alan dağılımı, donatı, mevcut yapılaşma, nüfus (1000, 5000), nüfus kontrolü, DOP, projeksiyon, yürüme mesafesi.
- **Çizim:** yol (aksis, paralel), yaya yolu, yaya geçidi, bisiklet yolu, kavşak, yol düzenle, kalınlık.
- **Düzenleme:** ada/kaldırım köşesi, köşe düzelt, refüj kapat, yol yuvarlat.
- **Semboller:** yerleşim, yapılaşma, yoğunluk, kişi başı inşaat alanı, yol, plan notu, alan sembolü üret, ad üret, toplu düzenle.
- **E-Plan:** PlanGML'e aktar. **3B:** yapılaşma koşulundan kütle.
- Bu sekmede **ada üreten ve yapı yaklaşma sınırı üreten komut yoktur**; adanın kullanımı yandaki katman ağacından verilir.

### 3.2 Adım adım: girdi → çıktı

| Adım | Sorulan | Üretilen | Kullanıcıya kalan |
|---|---|---|---|
| Yeni plan | şablon | katman, hat tipi, tarama, işaret, plan notu | doğru şablonu bilmek |
| Proje değişkenleri | ad, il/ilçe, ölçek, onay, PİN, kademe, kişi başı inşaat alanı (25 m²), nüfus | rapor ve pafta alanları | – |
| Yol çiz (aksis) | sol/sağ yarı genişlik, kaldırım, refüj, kalınlık, cephe | ada kenarı, kaldırım, refüj çizgileri | kademe bilinmiyorsa yine sorulur |
| Yol çiz (paralel) | var olan çizgi | aynı | eski çizgiyi silmek |
| Kavşak | kırma, yarıçap, oto; daire | kesilmiş, yuvarlanmış köşeler | her kesişime ayrı |
| Köşe | kır, yuvarlat, serbest; iki çizgi | köşe | artık çizgiyi silmek |
| Kullanım ver | ağaçtan kalem, kapalı alana tık | alan, renk, tarama, öznitelik | alan kapalı değilse kapatmak |
| Yerleşim | nizam, kat, ön, yan, arka | ada içinde işaret | her adaya tık |
| Yapılaşma | emsal, Yençok ya da TAKS/KAKS | ada içinde işaret | her adaya tık |
| Yol işareti | genişlik (yoldan oku) | daire içinde sayı | her yola tık |
| Alan sembolü, ad üret | oran, yazı boyu | bütün adalara işaret ve ad | çakışmaları taşımak |
| Plan notu | – | genel ve kullanıma göre hazır hükümler | düzenlemek |
| Lejant | kademe şablonu | lejant | "boş tabakaları temizle" |
| Hesaplar | sınır | tablo (ekran, Excel), ada üstünde nüfus ve inşaat alanı | etiketi eksik kullanım hesaba girmez |
| Pafta | indeks, şablon | lejant, kuzey oku, ölçek, ızgara, bilgiler | – |
| PlanGML | 12 denetim | GML, GeoTIFF, KML | hataları elle düzeltmek |

Ayrıntılar: yol alanı = plan sınırı − kullanım alanları toplamıdır; boşluk ve bindirme sessizce yol alanına girer [B].
Yürüme mesafesi kuş uçuşu dairedir [B]. Yerleşim penceresinde boş alan boşaltılmazsa "0" yazılır; ön girilmeden arka girilemez
[B]. 8.1 sürümünden önce yol çizerken her tıkta bütün çizim yeniden çiziliyordu [B, sürüm notu].

### 3.3 Parselasyon (imar uygulama modülü)

- Önce ada (çiz ya da var olanı ilişkilendir), sonra ayırma yöntemleri: dik (kenara dik, alan), paralel (alan), serbest (iki
  nokta), sabit noktadan (cephe ve alan), cephe/açı (cephe m ve açı, öntanımlı 100 grad), paralel mesafe, iç alan, kalan [B, R].
- Sırt sırta ada: önce ortadan böl ("bu parsel yeniden bölünecek"), sonra iki sırayı ayrı ayrı böl. Eşit bölme ve "cepheden eşit
  böl" komutu kılavuzda yoktur; her parsel tek tek ayrılır [B].
- Sonrası: numara ver, dengele (yanılma sınırı), kısa kırıkları temizle, birleştir, yola terk, yoldan ihdas [B].
- **Yol dengelemesi:** sayısallaştırmada yol genişliği plandaki değerden sapar; genişlik girilir, ada köşeleri tek tek yola
  yaslanır, bağlı öbür çizgiler değişmez [B].

### 3.4 PlanGML denetimleri

Projeksiyon; çift nesne; topoloji (kendini kesen, yinelenen köşe); bozuk nesne (0 alan, boş yazı); işaret katmanları; işaret
içeriği (daire ve yazıdan elle yapılmış yol işareti reddedilir); kaldırım, refüj ve yapı yaklaşma **alan** olmalı; işaret adanın
üstünde durmalı; katman–kod eşleşmesi; **adada en çok bir yerleşim ve bir yapılaşma işareti, farklı değer varsa işaret silinir ya
da ada bölünür**; öznitelik; bakanlık şeması. "Ayıkla" hatalı nesneyi ayrı katmana taşır, düzeltmez [B].

## 4. Öbür araçlar

### 4.1 Bakanlığın ücretsiz masaüstü programı (PlanCBS)

- Akış: veri kaynağı → plan bilgileri → yol (sol, sağ, refüj sekmeleri) → köşe (oto yuvarlama/kırma) → **Nesne Doldur** (katmanı
  seç, yollarla çevrili boşluğa tıkla → alan ve gösterim) → işaretler → plan notu → hesap → GML [B].
- İyi yanı: işaret ile adanın özniteliği birbirine bağlıdır. Kötü yanı: GML denetimi yalnız "başarılı/başarısız" der [B].

### 4.2 QGIS: "planx" eklentileri (Geophilo; açık kaynak, Türkçe)

Çizim akışı KentOS'un istediğine en yakın örnek, 1/5000 için yazılmış "PLN3113 NİP" stüdyosunun **Plan Çiz** sayfasıdır [B]:

1. Yol aksını çiz → taşıt yolu, refüj, kaldırım, kavşak köşeleri ve ada kenarı akstan üretilir.
2. **Yolların kapattığı her blok kendiliğinden ada olur** (turuncu kesik çizgi, "fonksiyonu seçilmemiş"); yeni yoldan sonra
   çevresindeki adalar seçili gelir. Ada ile yol ortak sınırı paylaşır; boşluk ve bindirme olmaz.
3. Kullanım: paletten düğmeye bas, adalara tıkla; ya da stil boyacısı (bir adadan al, öbürlerine ver).
4. Aks taşınınca çevresi yeniden kurulur; adanın kullanımı ve bilgileri korunur. Yol adayı bölerse parçalar aynı bilgiyi taşır.
   Silinen ada geri gelince bilgisi de gelir.
5. Kavşak çözümü sonradan seçilir: tam erişimli (öntanımlı), damla adalı, dönel, katlı, sağ giriş–sağ çıkış.
6. Plan bilançosu canlıdır: alan, alt-üst nüfus, EK-2 açığı son kayıttan 3 saniye sonra yenilenir.
7. Denetim listesi: satıra tıkla, nesneye git. Aranan: yakalanmamış yol ucu, örtüşen aks, cephesiz ada, ince ada, kullanımsız ada.
8. Pafta: yalnız paftadaki türlerden lejant, kuzey oku, ölçek çubuğu, künye.
9. Yardımcılar: paralel yol, dik yol, uzat/kırp, enkesit aktar, yol sil, ada böl, ada birleştir, eşit böl, yeşil şerit.
10. Bir yol işlemi bütün katmanlarda tek geri almadır.

Sınırı: eklenti deposundaki sayfada yayımlanmış sürüm görünmüyor; kılavuz ve kaynak açık [B]. 1/1000 araç seti (aks → platform →
kavşak → poligon → cephe → yoğunluk → EK-2 → DOP) ayrı bir eklentidir ve adım adım katman üretir [B].

### 4.3 CAD ve CBS'nin birlikte kullanımı

Bir ilçe belediyesi planı veritabanında tutar; değişiklik sınırı çizilir, sınırın içi çizim dosyasına iner, alışılmış çizim
araçlarıyla değişir, tek adımda veritabanına döner [B]. Plan değişikliği için iyi bir model: bütün planı değil yalnız sınırın içini
düzenlemek.

### 4.4 Öbür yerli ürünler

- BelsisCAD plan modülü: yol, kaldırım, ada kenarı, refüj, yaya yolu; yönetmelik gösterimi; alan dağılımı, nüfus; eğim, bakı [B].
- X3CAD: AutoCAD eklentisi; emsal/TAKS ve pafta, mimari ağırlıklı [B].
- AutoCAD'de UİP için yaygın bir hazır LISP paketi ve Eghas'ın plan çizimi: DOĞRULANAMADI.

## 5. Tipik hatalar ve geri dönüş sebepleri

### 5.1 Çizimde

- Bitişik kullanımlar arasında boşluk ya da bindirme; çift nesne; kendini kesen alan.
- Yol ucu aksa değmiyor; yol bir kesimde daralıyor; ucu açık yol.
- Kapalı olmayan ada: kullanım verilemiyor.
- İşaret adanın dışında; bir adada iki farklı koşul; işaret daire ve yazıyla elle yapılmış.
- Yapı yaklaşma, kaldırım, refüj çizgi bırakılmış.

### 5.2 Planın kendisinde

- Planların çoğu kadastrosu işlenmemiş harita üstüne çizilir; uygulamada kadastro ile tutmaz [B, "18. madde uygulamalarında
  karşılaşılan güçlükler"].
- Yol eğimi yapılamayacak kadar yüksek; ada köşesi uçuruma düşüyor; yol binaların üstünden geçiyor; enerji hattı işlenmemiş [B,
  N. Akyol].
- Ada çok geniş: 75–80 m genişlikte ada ikiye bölünse de parsel 40 m derin, en az 560–640 m² olur; küçük kadastro parsellerinin
  sahiplerine müstakil parsel verilemez [B, N. Akyol].
- Ada biçimi düzgün değil; parseller ve binalar kullanışsız [B].
- Lejanttaki koşul ile adanın eni, boyu çelişiyor: koşul o adada yapı yapılmasına izin vermiyor [B].
- Kadastro ile imar hattı arasındaki 1–2 m kayma o kadar olağandır ki plan notları belediyeye 2 m'ye kadar düzeltme yetkisi verir
  [B, Ordu 2026; Alanya için 1 m].

### 5.3 Meclis ve komisyonda

- Pafta ile rapor birbirini tutmuyor; plan notu paftaya işlenmemiş; dosya eksik [B, Diyarbakır 2026].
- Nüfus hesabının yöntemi yazılmamış; donatı EK-2'nin altında; üst ölçek plana aykırı; kurum görüşü ya da güncel jeolojik etüt
  yok; yol genişlikleri azaltılmış, bağlantılar kopmuş; eğime uymayan yol ve ada [B, Diyarbakır 2026 itirazları].
- NİP ile UİP uyumsuz [B, Diyarbakır 2023].
- İller Bankası'nın 12 planına gelen 773 itiraz talebi: uygun bulunmayan 540 talebin %26'sı yolun kaldırılması, kaydırılması ya da
  daraltılması, %25'i yapılaşma koşulu, %15'i kat artışı, %14'ü donatının kaldırılması, %11'i kullanım değişikliği, %9'u plan
  dışı alan [B]. Ders: plan en çok yolundan ve koşulundan değişir.

## 6. Elle eskiz yöntemi

- Analiz paftaları → **leke etüdü** (kullanım lekeleri) ve seçenekler → ulaşım şeması → 1/5000–1/2000 plan → 1/1000: önce genel
  yaklaşım ve ulaşım, sonra donatı ve konut tipolojisi [B, bir mimarlık bölümünün şehircilik projesi yönergesi; eskizler el
  çizimiyle istenir].
- YTÜ: ada çözümü, yol enkesiti ve kütle etüdü birlikte; kütle plana sonra aktarılır [B].

## 7. Yayımlanmış plan örnekleri

(tamamlanıyor)

## 8. KentOS için dersler

(tamamlanıyor)
