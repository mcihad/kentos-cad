# D. Türkiye'de bir imar planı programla nasıl çiziliyor

Okuma tarihi: 16 Aralık 2026. Kapsam: uygulama imar planı (UİP, 1/1000) ve nazım imar planı (NİP, 1/5000).
Durum: TASLAK 2 (16.12.2026). Bölüm 1–9 yazıldı; her dayanak §9'daki bir kaynağa bağlandı. Açık kalanlar §9.3'tedir.

İşaretler: **[B]** belgede okundu, **[R]** ekran resminde ya da paftada görüldü, **[Ç]** birden çok belgeden çıkarım,
**DOĞRULANAMADI** kaynağı bulunamadı. Köşeli parantezdeki **T1–T39** §9.1'deki adresli kaynaklardır, **Y1–Y6** yaygın yerli
programın §9.2'deki belgeleridir. "Yaygın yerli program" = Türkiye'de en çok kullanılan yerli CAD/CBS programı; adı ve adresi
bilerek yazılmadı.

## 1. Baştan sona iş sırası

Beş bağımsız kaynak aynı sırayı verir: İller Bankası'nın plan süreci (uzmanlık tezi, 2018) [T13], bir OSB'nin imar planı
teknik şartnamesi [T14], YTÜ Planlama 6 stüdyosu [T15], yaygın yerli programın adım adım öğreticisi (Nisan 2026) [Y4] ve
bakanlık programının eğitim izlencesi [T11].

| # | Adım | Girdi | Çıktı | Dikkat edilen | Zaman / hata | Kaynak |
|---|---|---|---|---|---|---|
| 1 | Altlık | onaylı ve koordinatlı halihazır, kadastro, üst ölçek plan, meri plan | tek koordinat sisteminde üst üste duran altlık | halihazırın güncelliği, koordinat birliği, enerji hatlarının işlenmiş olması | yüksek: kadastro ile halihazır farklı ölçek ve sistemden gelir | T14, T23, T24 |
| 2 | Eşikler | jeolojik-jeoteknik etüt (UA, ÖA, AJE, UOA), kurum görüşleri, eğim | eşik sentezi paftası | her kurum görüşü bir analiz paftası; OSB şartnamesinde AJE ve UOA yapılaşmaya açılmaz | orta: görüşlerin plana aktarılmadığı sonradan çıkar | T14, T25, T26 |
| 3 | Plan onama sınırı | karar, kadastro | kapalı tek alan | tek ve kapalı; rapor, DOP ve e-Plan kapsamı buradan okunur | düşük, ama yoksa teslim durur | T14, T17 |
| 4 | Nüfus ve yoğunluk hedefi | NİP, projeksiyon | hedef nüfus, donatı ihtiyacı | EK-2 nüfus bandı | orta | T1, Y1 |
| 5 | Yol aksları | NİP yolları, eğim, mevcut yollar, kadastro yolları | kademeli yol ağı | ucu açık yol kalmaz, süreklilik, eğim | yüksek: bütün sonraki adımlar buna bağlı | T14, T17, Y4 |
| 6 | Yol kenarları | genişlik, kaldırım, refüj | ada kenarı, kaldırım, refüj çizgileri | toplam genişlik kaldırım ve refüjü içerir | orta | T10, Y2 |
| 7 | Kavşak ve köşeler | kesişimler | kırılmış ya da yuvarlanmış köşeler | her köşe aynı kural | **çok yüksek: her kesişim tek tek** | Y1, T17 |
| 8 | Adalar ve kullanım | kapalı alanlar | kullanım verilmiş adalar | boşluk ve bindirme yok | yüksek: her ada tek tek | T10, Y4 |
| 9 | Yapılaşma koşulu | yoğunluk, nizam | adada yerleşim ve yapılaşma işareti | adada tek koşul; farklı koşul = ada ayrım çizgisi (§7.2) | **çok yüksek: her ada tek tek, iki ayrı işaret** | Y1, Y6, T5 |
| 10 | Yapı yaklaşma sınırı | ön, yan, arka çekme | ada içinde kesik çizgi/alan | yol cephesine göre değişir | yüksek: elle paralel çizgi | T3, T14, Y1 |
| 11 | Donatı, DOP denetimi | adalar, nüfus | tablolar, eksik listesi | EK-2 ve DOP sınırı | orta; eksik çıkarsa 5–9'a dönülür | T1, T17, Y1 |
| 12 | Kadastro eşleşmesi | kadastro | küçük kaydırmalar | az parsel bölme, fiili bina, tek malikte kamu alanı | yüksek | T23, T24 |
| 13 | Parselasyon önerisi (isteğe bağlı) | en küçük parsel, cephe, derinlik | ifraz çizgileri | en az cephe ve derinlik | yüksek: parsel parsel | Y5, T23 |
| 14 | Yazı ve işaretler | genişlikler, ada no, adlar | yol genişliği, ada numarası, adlar | yazı üst üste gelmez; kırmızı kot paftaya yazılmaz, onaylı yol projesinden gelir | yüksek | T2, T3, T7 |
| 15 | Plan notu ve lejant | kullanılan gösterimler | pafta lejantı, not metni | yalnız plandakiler | orta | Y1, T34 |
| 16 | Pafta ve rapor | pafta bölümü | 1/1000 paftalar, açıklama raporu | rapor ile pafta aynı sayıyı söyler | orta | T13, T27 |
| 17 | e-Plan teslimi | PlanGML, GeoTIFF, KML, ekler | plan işlem numarası (PİN) | şema, topoloji, öznitelik | **çok yüksek: kontrol–düzelt döngüsü** | T5, T6, Y6 |
| 18 | Meclis, 1 ay askı, itiraz | itirazlar | düzeltilmiş plan | en çok itiraz yol ve yapılaşma koşuluna | – | T8, T13, T32 |

Satır 14 için not: önceki taslakta bu satırda "kırmızı kot" vardı. Kırmızı kot, uygulama imar planındaki yolun hesaplardan
sonraki kullanıma hazır kotudur; kotlandırma için yolun yapılmış ya da yol projesinin onaylanıp kırmızı kot çalışmasının
yapılmış olması gerekir [B, T7, md. 4 ve 11]. EK-1a, EK-1d ve EK-1e'de kırmızı kot gösterimi yoktur [B, T2, T3], incelenen
paftalarda da görülmedi [R, §7]. Kot plan paftasının değil, yol projesinin işidir [Ç].

Kaynaktaki dayanaklar:

- İller Bankası süreci: araştırma ve sentez → 1/5000 ve 1/1000 tasarı → yerinde inceleme ve düzeltme raporu → kesin plan →
  çizim tekniğine göre denetim → meclis → 1 ay askı → itirazların bir defada işlenmesi [B, T13, §4.2].
- OSB şartnamesi: onama sınırı → onaylı koordinatlı halihazır → jeolojik uygunluk → kurum görüşleriyle eşik sentezi →
  alternatifler → NİP (ada bazında) → UİP (ada, parsel, yol, çekme mesafesi) → plan notu → teslim. Kural: "ucu açık, gidiş
  güzergâhı belirsiz yol bırakılmaz" [B, T14].
- YTÜ Planlama 6: NİP kararı → UİP ölçeğine aktarma → mahalle şemaları → ada çözümü, yol enkesiti, kütle etüdü, yoğunluk →
  plana aktarma → not, rapor, hesap [B, T15].
- Yaygın programın öğreticisi ve bakanlık programının eğitimi: proje → altlık → **yol** → kavşak/köşe → **kullanım** →
  **işaretler** → lejant, not → hesap → pafta → PlanGML [B, Y4, T11].

## 2. Çizimin çekirdeği

### 2.1 Yol aksı

- Plancı yolu **aksından** çizer: nokta nokta tıklar; genişlik, kaldırım ve refüj yan paneldedir, çizim sürerken değişir
  [B, Y2, T10, T17].
- Yaygın yerli program: "aksis" ile çizimde sol ve sağ taraf ayrı sekmedir, **yarı genişlik** girilir (17 m yol → 8,50).
  Kaldırım, refüj, kalınlık, cephe türü (önerilen, korunan, düzeltilen) da taraf başına sorulur; tutma noktası yol, kaldırım
  ya da refüj kenarına alınabilir. Arazi modeli varsa imleçle boykesit ve enkesit izlenir [B, R, Y2].
- İkinci yol: önceden çizilmiş çizgiyi "paralel" ile yola çevirmek. İş bitince eski çizgiyi kullanıcı siler [B, Y2].
- Bakanlığın ücretsiz programı: aynı panel (sol, sağ ve refüj sekmeleri), Esc bitirir [B, T10].
- Türk bir araştırmacı-geliştiricinin (Geophilo) QGIS eklentisi (açık kaynak, §4.2): yol tipi, şerit sayısı ve genişliği,
  refüj, sol/sağ kaldırım, köşe yarıçapı; enkesit panelde gerçek oranıyla çizilir; aks imleçle önizlenir; uç 0,5 m'den yakınsa
  aksa bağlanır, 2 m'ye kadar kısa kalan uzatılır; Shift açı kilidi (15, 30, 45, 90) [B, T17].

### 2.2 Yol kenarı (ada kenarı)

- Kenar akstan **üretilir**, elle çizilmez: ada kenarı = ±genişlik/2; kaldırım = ada kenarından içeri kaldırım kadar;
  refüj = ±refüj/2. Taşıt yolu = yol − kaldırımlar − refüj [B, T10, T17].
- Yaygın programda kenar çizgileri ayrı katmanlara düşer (ada kenarı, kaldırım, refüj, yaya yolu). Çizgi kalınlığı UİP'te
  toplam genişliğin onda biridir (program kendisi hesaplar) [B, Y1]; bakanlık programı da aynı kuralı uygular [B, T10].
  EK-1e cephe çizgisinin kalınlığını "yol genişliğine göre" ister ve örneklerinde taşıt yolu 1 mm, bölünmüş taşıt yolu 1,6 mm,
  otoyol 2,5 mm verir; kaldırım ve refüj çizgisi 0,3 mm'dir [B, T3, s. 45–46, 147–151]. Onda bir kuralı bu değerleri 10, 16
  ve 25 m'lik yollar için verir; EK-1e örneklerin genişliğini yazmaz [Ç]. PlanGML'de ada kenarı kalınlığı veridir
  (`AdaKenari.CizgiKalinligi`) [B, T5].
- Yolun genişliği sonradan değişirse "Yol Düzenle" iki seçenek sunar: kullanım alanı sabit kalsın ya da yol sabit kalsın
  [B, Y1].

### 2.3 Kavşak köşesi

- Yaygın program: her kesişime **tek tek** daire çizilir (merkez, yarıçap). Sorulanlar: ada köşesi kırma (dik ve yatay
  mesafe, örnek 5), kaldırım yuvarlatma yarıçapı (örnek 5), "Oto" (yarıçap açıdan ve kaldırımdan bulunur). Kenarlar kesilir
  [B, R, Y1].
- Kavşaksız köşe için ayrı komut: kır (örnek 3×3), yuvarlat (örnek 2), serbest; iki çizgi işaretlenir, **artan çizgi elle
  silinir**. Refüj ucu kapatma ayrı komuttur [B, Y1].
- QGIS eklentisi: kavşak kendiliğinden açılır, köşe yuvarlanır. Ada kenarı R, kaldırım bordürü R + kaldırım genişliği (eş
  merkezli); öntanımlı R = 3 m. Gerekçesi: onaylı 1/1000 planlarda ada köşesi yaylarının ortancası 2–3 m [B, T17,
  geliştiricinin ölçümü]. Önceki sürümlerin öntanımlısı 8 m, bu planlardaki yayların en büyük onda birine girer [B, T17].
  Yayımlanmış paftalarda geniş yolların kesişiminde büyük yay görülür [R, T32; §7].
- Köşe kırığının ya da yayın ölçüsü paftaya yazılmaz; plan notları ada köşesini düzeltmeyi belediyeye bırakır [R, B, T29,
  T31; §7.2].

### 2.4 Yol genişliği yazısı

- Genişlik yol üstüne konan **daire içindeki sayıdır**: tam kısım ortada, küsurat sağ üstte altı çizili [B, R, T2, T3 s. 151;
  §7].
- Yaygın program: ayrı "Yol" işareti penceresi; "Genişliği Yoldan Oku" iki ada kenarından ölçer (kenarlar paralel
  olmalıdır), "Yola Paralel", "Yol genişliğine göre boyla". Her yola tek tek konur [B, Y1].
- QGIS eklentisi (NİP): daire çapı = genişlik × 1,40, merkezi aks üstünde; tam kısım ortada, küsurat sağ üstte altı çizili ve
  iki haneli (12 → "12" ve "00"). **Ata** düğmesi bütün ağa kendiliğinden koyar: genişliği komşusundan farklı her yola bir
  tane, en uzun parçanın ortasına; elle eklenen ve kaldırılan korunur. Aks taşınınca işaret de gider [B, T17]. EK-1e UİP için
  daire çapı vermez [B, T3].

### 2.5 Yapılaşma koşulu işareti

İki ayrı işaret vardır; ikisi de adanın içinde durur [B, R, T2, Y1].

| İşaret | İçinde ne yazar | Örnek |
|---|---|---|
| Yerleşim (nizam) | nizam harfi ve kat, üstte ön, altta yan (varsa arka) çekme | A-2, B-5, BL-8; üst 5, alt 3 |
| Yapılaşma – emsal | emsal ve en çok yükseklik | E=1.50 / Yençok=3 Kat |
| Yapılaşma – TAKS/KAKS | TAKS/KAKS kesri, istenirse en az değerler | 0.40/0.80; 0.25-0.50/2.00 |

- EK-1d'de yerleşim dairesinde yalnız ön (üstte) ve yan (altta) bahçe vardır; arka bahçe yaygın programın penceresinde sorulur
  [B, T2 s. 2, Y1]. EK-1e'ye göre bu daireler 18 mm çaplı, yazı 5 mm, çizgi 0,4 mm'dir ve geometri türleri "öznitelik"tir
  [B, T3 s. 39–43].
- Nizam: bitişik B, ayrık A, blok BL, ikiz, ayrık ikiz, serbest [B, Y1]. EK-1d'de A, B, BL; PlanGML'de ayrık, bitişik, blok,
  ikiz, serbest [B, T2, T5].
- Yürürlükteki yönetmelikte Yençok, eski planlarda Hmax yazılır [B, T2, Y1]. EK-1d Yençok'u **metreyle** gösterir
  ("Yençok = …m"); paftalarda kat ve "Serbest" de yazılır (§7.2) [B, R, T2, T36–T39]. Tablodaki "Yençok=3 Kat" örneği bu
  uygulamadandır.
- Yaygın programda pencere doldurulur, işaret imlecin ucuna gelir, **her adaya bir kez tıklanır**; sonra öbür pencere [B, Y1].
- Bakanlık programında işaret adaya konunca adanın özniteliği yazılır, öznitelik değişince işaret değişir [B, T10].
- PlanGML'de de koşul kullanım alanının özniteliğidir: `Taks`, `EmsalKaks`, `KatAdedi`, `YapiYuksekligi` (türü: değer,
  serbest, geçerli değil), `OnBahceMesafesi`, `YanBahceMesafesi`, `YapiDuzeni`; işaretin yeri `SembolPoz` alanında tutulur
  [B, T5].

### 2.6 Yapı yaklaşma sınırı

- Yaygın programın plan sekmesinde bu sınırı çekmelerden üreten komut kılavuzda yoktur. Kılavuz yalnız çizilmiş çizgilerin
  teslimden önce alana çevrilmesini anlatır [B, Y1, Y6]. Otomatik üretimi: DOĞRULANAMADI.
- e-Plan denetimi bu sınırı, kaldırımı ve refüjü **kapalı alan** ister; çizgi hatadır [B, Y6]. Şemada yapı yaklaşma sınırı
  (`YapiYaklasmaSiniri`) ile kaldırım ve refüj (`DigerYolNesneleri`) çoklu poligondur; mesafe yazısı için ayrıca çizgi ve
  mesafe taşıyan `YapiYaklasmaMes` vardır [B, T5]. EK-1e: çoklu poligon, 0,4 mm, 10 mm çizgi, 2 mm ara, arada nokta [B, T3
  s. 44].

### 2.7 Zaman yiyen adımlar

1. Kavşaklar ve köşeler: kesişim başına pencere + iki tık + artık çizgi temizliği [B, Y1].
2. Ada başına üç iş: kullanım ver, yerleşim işareti, yapılaşma işareti [B, Y1, Y4].
3. Yol genişliği işaretlerini tek tek koymak [B, Y1].
4. Yapı yaklaşma sınırını elle paralel çizgiyle kurmak, sonra alana çevirmek [B, Y1, Y6].
5. Parselleri tek tek ayırmak (öğreticideki 17 parsellik ada yaklaşık 47 adım) [B, Y5].
6. e-Plan denetiminin bulduklarını ayıklamak [B, Y6, T10].
7. Aks sonradan değişince 1–4'ü baştan yapmak: yaygın programda ada ve işaret aksa bağlı değildir [Ç, Y1, T17].

## 3. Yaygın yerli program ayrıntısı

(Kılavuz 8.4 sürümü, sayfalar Şubat–Ekim 2025; sürüm notları 3 Kasım 2026; öğretici Nisan 2026. Hepsi 16.12.2026'da okundu.
Kaynak: Y1–Y6.)

### 3.1 Plan sekmesi

[B, Y1]

- **Plan:** yeni plan (şablon: yürürlükteki yönetmelik, eski, özel), proje değişkenleri, plan dönüştür, kademe dönüştür.
- **Hesap:** alan dağılımı, donatı, mevcut yapılaşma, nüfus (1000, 5000), nüfus kontrolü, DOP, projeksiyon, yürüme mesafesi.
- **Çizim:** yol (aksis, paralel), yaya yolu, yaya geçidi, bisiklet yolu, kavşak, yol düzenle, kalınlık.
- **Düzenleme:** ada/kaldırım köşesi, köşe düzelt, refüj kapat, yol yuvarlat.
- **Semboller:** yerleşim, yapılaşma, yoğunluk, kişi başı inşaat alanı, yol, plan notu, alan sembolü üret, ad üret, toplu düzenle.
- **E-Plan:** PlanGML'e aktar. **3B:** yapılaşma koşulundan kütle.
- Bu sekmede **ada üreten ve yapı yaklaşma sınırı üreten komut yoktur**; adanın kullanımı yandaki katman ağacından verilir.

### 3.2 Adım adım: girdi → çıktı

[B, Y1, Y4]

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

Ayrıntılar: yol alanı = plan sınırı − kullanım alanları toplamıdır; boşluk ve bindirme sessizce yol alanına girer [B, Y2].
Yürüme mesafesi kuş uçuşu dairedir [B, Y2]. Yerleşim penceresinde boş alan boşaltılmazsa "0" yazılır; ön girilmeden arka
girilemez [B, Y1]. 8.1 sürümünden önce yol çizerken her tıkta bütün çizim yeniden çiziliyordu [B, Y3].

### 3.3 Parselasyon (imar uygulama modülü)

[B, R, Y5]

- Önce ada (çiz ya da var olanı ilişkilendir), sonra ayırma yöntemleri: dik (kenara dik, alan), paralel (alan), serbest (iki
  nokta), sabit noktadan (cephe ve alan), cephe/açı (cephe m ve açı, öntanımlı 100 grad), paralel mesafe, iç alan, kalan.
- Sırt sırta ada: önce ortadan böl ("bu parsel yeniden bölünecek"), sonra iki sırayı ayrı ayrı böl. Eşit bölme ve "cepheden eşit
  böl" komutu kılavuzda yoktur; her parsel tek tek ayrılır.
- Sonrası: numara ver, dengele (yanılma sınırı), kısa kırıkları temizle, birleştir, yola terk, yoldan ihdas.
- **Yol dengelemesi:** sayısallaştırmada yol genişliği plandaki değerden sapar; genişlik girilir, ada köşeleri tek tek yola
  yaslanır, bağlı öbür çizgiler değişmez.

### 3.4 PlanGML denetimleri

[B, Y6]

Projeksiyon; çift nesne; topoloji (kendini kesen, yinelenen köşe); bozuk nesne (0 alan, boş yazı); işaret katmanları; işaret
içeriği (daire ve yazıdan elle yapılmış yol işareti reddedilir); kaldırım, refüj ve yapı yaklaşma **alan** olmalı; işaret adanın
üstünde durmalı; katman–kod eşleşmesi; **adada en çok bir yerleşim ve bir yapılaşma işareti, farklı değer varsa işaret silinir ya
da ada bölünür**; öznitelik; bakanlık şeması. "Ayıkla" hatalı nesneyi ayrı katmana taşır, düzeltmez.

Bakanlığın doğrulama sayfası yalnız `.gml` dosyası alır ve şema paketine bağlanır [B, T6]; şema, koşulu kullanım alanının
özniteliği yaptığı için "adada tek koşul" kuralı şemanın doğal sonucudur [Ç, T5].

## 4. Öbür araçlar

### 4.1 Bakanlığın ücretsiz masaüstü programı (PlanCBS)

- Bakanlık 2015'te PlanGML ile birlikte "ücretsiz masaüstü CBS yazılımı ve PlanCBS planlama modülü"nü ve bir doğrulama servisini
  duyurdu [B, T9]. Eğitimini MapCodeX'in üreticisi (RKSoft) veriyor; izlence PlanCBS'yi MapCodeX'e giriş olarak anlatıyor
  [B, T11, T12].
- Akış: veri kaynağı → plan bilgileri → yol (sol, sağ, refüj sekmeleri) → köşe (oto yuvarlama/kırma) → **Nesne Doldur** (katmanı
  seç, yollarla çevrili boşluğa tıkla → alan ve gösterim) → işaretler → plan notu → hesap → GML [B, T10, T11].
- İyi yanı: işaret ile adanın özniteliği birbirine bağlıdır. Kötü yanı: GML denetimi yalnız "başarılı/başarısız" der [B, T10].
- Yardım kılavuzunun özgün adresi bugün açılmıyor; arşiv kopyası 2017'dendir [B, T10].

### 4.2 QGIS: "planx" eklentileri (Geophilo; açık kaynak, Türkçe)

Çizim akışı KentOS'un istediğine en yakın örnek, 1/5000 için yazılmış "PLN3113 NİP" stüdyosunun **Plan Çiz** sayfasıdır
[B, T17, kılavuz 1.15.0, Kasım 2026]:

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

Sınırı: eklenti deposundaki sayfada yayımlanmış sürüm görünmüyor ve sayfa bakımcının engellendiğini yazıyor; kılavuz ve kaynak
açık [B, T17, T18]. 1/1000 araç seti (aks → platform → kavşak → poligon → cephe → yoğunluk → EK-2 → DOP) ayrı bir eklentidir ve
adım adım katman üretir [B, T18]. Üçüncü eklenti (MPYY Studio) bakanlığın XSD şemasından birebir GeoPackage çalışma alanı kurar
[B, T19].

### 4.3 CAD ve CBS'nin birlikte kullanımı

Bir ilçe belediyesi planı veritabanında tutar; değişiklik sınırı çizilir, sınırın içi çizim dosyasına iner, alışılmış çizim
araçlarıyla değişir, tek adımda veritabanına döner [B, T22, 2018]. Plan değişikliği için iyi bir model: bütün planı değil yalnız
sınırın içini düzenlemek.

### 4.4 Öbür yerli ürünler

- BelsisCAD plan modülü: yol, kaldırım, ada kenarı, refüj, yaya yolu; yönetmelik gösterimi; alan dağılımı, nüfus; eğim, bakı
  [B, T20].
- X3CAD: AutoCAD eklentisi; emsal/TAKS ve pafta, mimari ağırlıklı [B, T21].
- AutoCAD'de UİP için yaygın bir hazır LISP paketi ve Eghas'ın plan çizimi: DOĞRULANAMADI.

## 5. Tipik hatalar ve geri dönüş sebepleri

### 5.1 Çizimde

[B, Y6, T17, T10, T14]

- Bitişik kullanımlar arasında boşluk ya da bindirme; çift nesne; kendini kesen alan.
- Yol ucu aksa değmiyor; yol bir kesimde daralıyor; ucu açık yol.
- Kapalı olmayan ada: kullanım verilemiyor.
- İşaret adanın dışında; bir adada iki farklı koşul; işaret daire ve yazıyla elle yapılmış.
- Yapı yaklaşma, kaldırım, refüj çizgi bırakılmış.

### 5.2 Planın kendisinde

- Planların çoğu kadastrosu işlenmemiş harita üstüne çizilir; uygulamada kadastro ile tutmaz [B, T24, "18. madde
  uygulamalarında karşılaşılan güçlükler"].
- Yol eğimi yapılamayacak kadar yüksek; ada köşesi uçuruma düşüyor; yol binaların üstünden geçiyor; enerji hattı işlenmemiş [B,
  T23, N. Akyol].
- Ada çok geniş: 75–80 m genişlikte ada ikiye bölünse de parsel 40 m derin, en az 560–640 m² olur; küçük kadastro parsellerinin
  sahiplerine müstakil parsel verilemez [B, T23, N. Akyol].
- Ada biçimi düzgün değil; parseller ve binalar kullanışsız [B, T23].
- Lejanttaki koşul ile adanın eni, boyu çelişiyor: koşul o adada yapı yapılmasına izin vermiyor [B, T24].
- Kadastro ile imar hattı arasındaki 1–3 m kayma o kadar olağandır ki plan notları belediyeye düzeltme yetkisi verir: Alanya
  1 m, Ordu (Gülyalı) ve Yalova 2 m, Suşehri 3 m [B, T30, T29, T35, T31].

### 5.3 Meclis ve komisyonda

- Pafta ile rapor birbirini tutmuyor; dosya eksik [B, T27, Diyarbakır 23.03.2026]. Kurum görüşünün hükümleri paftaya ve rapora
  plan notu olarak işlenmemiş [B, T25, Diyarbakır 19.12.2025].
- Nüfus hesabının yöntemi yazılmamış; donatı EK-2'nin altında; üst ölçek plana aykırı; kurum görüşü ya da güncel jeolojik etüt
  yok; yol genişlikleri azaltılmış, bağlantılar kopmuş; eğime uymayan yol ve ada [B, T26, Diyarbakır 23.01.2026 ve ekindeki
  itirazlar].
- NİP ile UİP uyumsuz [B, T28, Diyarbakır Kasım 2023].
- İller Bankası'nın 12 planına gelen 773 itiraz talebi: uygun bulunmayan 540 talebin %26'sı yolun kaldırılması, kaydırılması ya da
  daraltılması, %25'i yapılaşma koşulu, %15'i kat artışı, %14'ü donatının kaldırılması, %11'i kullanım değişikliği, %9'u plan
  dışı alan [B, T13, Çizelge 5.1–5.2]. Ders: plan en çok yolundan ve koşulundan değişir.

## 6. Elle eskiz yöntemi

- Analiz paftaları → **leke etüdü** (kullanım lekeleri) ve seçenekler → ulaşım şeması → 1/5000–1/2000 plan → 1/1000: önce genel
  yaklaşım ve ulaşım, sonra donatı ve konut tipolojisi [B, T16, bir mimarlık bölümünün şehircilik projesi yönergesi; eskizler el
  çizimiyle istenir].
- YTÜ: ada çözümü, yol enkesiti ve kütle etüdü birlikte; kütle plana sonra aktarılır [B, T15].

## 7. Yayımlanmış plan örnekleri

Beş plan belediyelerin askı ilanlarından ve plan açıklama raporlarından seçildi; paftalar 16.12.2026'da indirilip ekranda
büyütülerek okundu. e-Plan'dan pafta alınamadı: e-plan.gov.tr o gün yanıt vermedi; bakanlığın doğrulama sayfası açık ama yalnız
GML yükleme alanıdır [T6]. Karşılaştırma ölçüsü 22.01.2026 tarihli EK-1d ve EK-1e'dir; EK-1'in bütün sürümleri bakanlığın plan
gösterimleri sayfasındadır [T2, T3, T4]. Alan dağılımı ve nüfus sayıları başka bir notta; burada çizimin nasıl göründüğü var.
Kişi adları (imza, müellif) bilerek yazılmadı.

### 7.1 Beş plan

**Araklı (Trabzon), askı paftası, Kasım 2026** [T32]. Merkez Mahallesi 605 ada 56 parsel ile 745 ada 528–530 parseller, 1/1000
revizyon UİP değişikliği; büyükşehir meclisi 15.10.2026/674; askı 26.11–26.12.2026 [B]. Meri plan ile değişiklik yan yana,
1/1000, kuzey oku.

- Yol genişliği daire içinde tam sayı: 7, 10, 12, 15; küsurat yok; yol boyunca ayrıca "YOL" yazılı [R].
- Yapılaşma alanın içinde üç satır: "E=2.60 / Yençok=28.00 / 8 Kat"; resmî kurum adasında "E=1.00 / Yençok=16.00 / 4 Kat";
  kullanım kodu (TİCK) dikdörtgen içinde. Yerleşim (nizam) dairesi yok [R].
- Yapı yaklaşma sınırı yalnız resmî kurum adasında: kesik çizgi, kenarlarında "5" [R].
- Köşeler: 15 m'lik yolların kavşağında ada köşeleri büyük yayla dönülmüş; resmî kurum adasının iki köşesi pah; hiçbirinde ölçü
  yazılı değil [R].
- Kadastro parselleri ince kırmızı çizgi ve numarasıyla (ör. 745/529) planın altında; değişiklik onama sınırı kalın kesik çizgi
  [R].
- Plan hükümleri iki madde: onama sınırının neyi kapsadığı ve "açıklanmayan hususlarda meri imar planı hükümleri ile meri imar
  yönetmeliği hükümleri geçerlidir" [B].
- Künye kutusu: il, ilçe, mahalle, ada, parsel; meclis kararı ve askı süresi; harita mühendisi ve şehir plancısı imzası [R].

**Şalpazarı (Trabzon), karşılaştırmalı pafta, Haziran 2026** [T33]. Askı sayfası Kireç Mahallesi 108 ada 7–8 ve 109 ada 1, 25
parsellerdeki değişikliği anlatır: belediye meclisi 03.04.2026/27, büyükşehir meclisi 10.06.2026/415 (değiştirilerek); askı
30.06–29.07.2026 [B]. Sayfaya bağlı paftanın künyesinde ise Çamkiriş ve Dereköy mahalleleri, pafta G42-A-09-B-2-C ve iki yolun
kamulaştırma planları yazıyor: ilan ile pafta künyesi uyuşmuyor [R]. "Mevcut plan" ve "öneri plan" yan yana, 1/1000.

- Yol genişliği daire içinde tam kısım, sağ üstte altı çizili iki hane küsurat: 5⁰⁰, 7⁰⁰, 12⁰⁰ [R].
- Yerleşim dairesinde yalnız nizam ve kat: "A – 3", "A – 5", "B – 5"; çekme değeri yazılmamış [R].
- Yapılaşma: TAKS/KAKS daire içinde kesir ("0.30 / 0.90", "0.30 / 1.50"); emsalli adalarda dairesiz "E=2.40" ya da
  "E=1.50 / Yençok=16.00" [R].
- Yapı yaklaşma: telekom adasında ince çizgi, kenarlarda 5, 5 ve 3 [R].
- Ayrıca "ÖA-1", "ÖA-2" önlemli alan yazıları, enerji nakil hattı (ENH) kırmızı kesik çizgiyle, kadastro numaraları (ör. 105/37)
  [R].
- Lejant dört satır: plan değişikliği onama sınırı, kadastral parsel sınırı, taşıt yolu, yaya yolu ve bölgesi. Plan notu tek
  madde: "Açıklanmayan hususlarda ilgili kanun, yönetmelik ve meri imar planı hükümlerine uyulacaktır." [R]

**Bayındır (İzmir), tam pafta, 2026** [T34]. Çınardibi Mahallesi 184 ada 7 parsel, belediye hizmet alanı (atıksu arıtma
tesisi), 1/1000 UİP; büyükşehir meclisi 09.02.2026/04.172, onay 24.04.2026; PİN UİP-351132097; askı 09.06.2026'dan itibaren 30
gün [B]. Örneklerin içinde tek tam pafta (L19-a-21-a-2-d):

- Pafta düzeni: pafta adı üstte, komşu pafta adları dört kenarda, kenarlarda koordinat değerleri, ızgara artıları, pafta indeksi
  [R].
- Altlık: 2024 hava fotoğraflarından üretilmiş halihazır (eş yükselti eğrileri, kot değerleri, çatı sınırından binalar) ve
  kadastro; künyesinde "TUREF'e bağlı 2005.0 epoğu, GRS80 elipsoidi, TM izdüşümü" ve halihazırın onay tarihi (28.03.2024) [R].
- Lejant yalnız kullanılanlardan ve EK-1 gruplarıyla: Sınırlar (plan onama sınırı: daire zinciri), Kentsel çalışma alanları
  (BHA), Açık ve yeşil alanlar (pasif yeşil), Teknik altyapı–Karayolları (taşıt yolu, 1. derece kentiçi yol; örnek "12⁰⁰ 10⁰⁰"),
  Afet ve tehlikeli alanlar (önlemli alan: kırmızı üçgenler) [R].
- Alanda "E:1.00", "ÖA-2", "ÖA-5.1"; yapı yaklaşma sınırı kesik-noktalı çizgi ve "5"; yol üstünde "10⁰⁰" dairesi; yolun plan
  dışına devamı büyük okla gösterilmiş [R].
- Plan notları beş madde: taban alanı, yükseklik, saçak, kitle, bahçe tesviyesi ve kot alma noktası özel projeye bırakılmış;
  yapı yaklaşma mesafeleri içinde istinat duvarı, rampa, merdiven yer alabilir; jeolojik-jeoteknik etüdün sonuç ve önerilerine
  (onay 08.07.2024) ve DSİ görüşüne (06.12.2021) uyulur; ilgili mevzuat listesi; belirtilmeyen hususlarda 3194 [B].

**Yalova merkez, UİP revizyonu plan açıklama raporu, Mart 2026** [T35]. Bahçelievler, Rüstempaşa, Süleymanbey ve Fevziçakmak
mahalleleri; revizyon kararı belediye meclisi 02.12.2025/326 [B]. Rapor meri plan ile revizyonu kesit kesit yan yana koyar:

- Yol: 5⁰⁰, 6⁰⁰, 9⁵⁰, 14⁵⁰ (iki hane küsurat, altı çizili) [R]; 4–5 m'lik bir yol 5 m'ye çıkarılmış [B].
- Yerleşim: "B-6", "B-4"; ön bahçesi 0 yapılan adalarda dairenin üstüne "0" eklenmiş ("0 / B-6"); raporda "ön bahçe çekme
  mesafesinin 0 metre olacak şekilde imar planına işlenmiştir" yazıyor [R, B].
- Ayrım çizgisi: aynı adada farklı koşullu iki kısım (B-6 ile B-4) ince düz çizgiyle ayrılıyor; çizgi parsel sınırlarını izliyor
  [R]. Hüküm 2.1.41: fonksiyon ayrım çizgileri kadastro sınırları doğrultusunda şematik çizilmiştir ve imar durumu aşamasında
  onaylı kadastroya göre kesinleşir [B].
- Hüküm 2.1.8: blok nizamlı adalarda plandaki ölçüler ve blok çizgileri kütle değil, hangi parsellerin bloklaşacağını gösteren
  şematik gösterimdir [B].
- Öbür hükümler: 2 m'ye kadar ada kenarı–mülkiyet uyuşmazlığını müdürlük giderir (2.1.2); emsal verilmeyen parselde katlar alanı
  TAKS × kat adedidir (2.1.10); arka bahçe kat sayısına göre 3–6,25 m (2.1.5); taşıyıcı sistem, beton sınıfı ve temel tipi
  kuralları da plan hükmü olarak yazılmış (2.1.12–2.1.24) [B].

**Hopa (Artvin), UİP ve NİP değişikliği plan raporu, 2026** [T36]. Kuledibi ve Ortahopa mahallelerinde ilave alanlı değişiklik
[B]. Rapordaki pafta resmi düşük çözünürlüklü; okunanlar aşağıda, bulanık olan işaretli:

- Yerleşim dairesi EK-1d'deki gibi üç satır: üstte 5 (ön bahçe), ortada A-2, altta 3 (yan bahçe); yanında ikinci dairede
  "0.20 / 0.40" [R].
- Belediye hizmet alanında "E=1.20, Yençok=3 kat": Yençok kat cinsinden [R, bulanık].
- Yapı yaklaşma sınırı konut adalarında da ada kenarına paralel kesik-noktalı çizgi; köşelerde kırık [R, bulanık].
- Yol genişliği bir kısım yolda daire yerine köşeleri yuvarlak dikdörtgen içinde (7⁰⁰, 10⁰⁰, 12⁰⁰) [R].
- Genel hükümler altı madde; 2007 tarihli deprem ve afet bölgeleri yönetmeliklerine atıf yapıyor [B]. Aynı konuda Okmeydanı
  planı (2022) 18.03.2018 tarihli Türkiye Bina Deprem Yönetmeliği'ni anıyor [B, T37].

### 7.2 Konu konu

| Konu | Yönetmelik ne der | Paftalarda ne görülüyor | Kaynak |
|---|---|---|---|
| Köşe kırığı | EK-1d ve EK-1e köşe ölçüsü vermez | Ölçü hiçbir paftada yazılı değil; geniş yolların kavşağında büyük yay, donatı adasında pah, Bursa Yıldırım'da pahlı ada köşeleri [R]. Plan notu düzeltmeyi belediyeye bırakır: "trafik güvenliği açısından ada köşelerinde plan değişikliği yapılmaksızın düzeltme" (Suşehri); kamu alanında toplam alanın %1'ini geçmeden ada kenarı düzeltme (Ordu/Gülyalı) [B]. Ölçülmüş tek değer: onaylı planlarda yay ortancası 2–3 m (eklenti geliştiricisi) [B] | T2, T3, T17, T29, T31, T32, T39 |
| Yol genişliği | Daire, ortada tam kısım, sağ üstte altı çizili küsurat [B] | Çoğunda iki hane küsurat (5⁰⁰, 9⁵⁰, 14⁵⁰, 25⁰⁰); Araklı'da küsuratsız ve "YOL" yazılı; Hopa'da yer yer dikdörtgen; Okmeydanı'nda yol uçlarında gidilen mahallenin adıyla büyük ok [R] | T3, T32–T37 |
| Yerleşim işareti | 18 mm daire, 5 mm yazı; ortada nizam–kat, üstte ön, altta yan bahçe [B] | Çoğunlukla yalnız nizam–kat (A-3, B-5, BL-10); ön bahçe ancak değişince (Yalova "0 / B-6") ya da tam üç satır (Hopa "5 / A-2 / 3") [R] | T2, T3, T33, T35–T37 |
| Yapılaşma işareti | TAKS üstte, KAKS altta, aynı daire; emsal dairesiz "E="; Yençok metreyle, "Y" 7 mm, "ençok" 4 mm [B] | TAKS/KAKS kesri daire içinde; "E=…" dairesiz. Yençok metre (Araklı 28.00, Şalpazarı 16.00), kat (Hopa "3 kat", Okmeydanı notu "YENÇOK=10 KAT", Aliağa ilanı "Yençok: 4 Kat") ya da "Serbest" (Bursa Yıldırım, 2016 onaylı) [R, B] | T2, T3, T32, T33, T36, T37, T38, T39 |
| Ada ayrım çizgisi | EK-1d'de bu adla ayrı gösterim yok; yakın olanlar kademe hattı (0,5 mm düz) ve ifraz hattı (0,3 mm, 2 mm çizgi 2 mm ara); PlanGML'de ikisi de ada kenarı çizgisinin türü (`IfrazHatti`, `KademeHatti`) [B] | Aynı adadaki farklı koşul ince düz çizgiyle ayrılır, çizgi parsel sınırını izler; hüküm "şematik" der [R, B]. Literatürde "ada ayırma çizgisi" adıyla geçer [B, T23] | T2, T3, T5, T23, T35 |
| Yapı yaklaşma sınırı | Çoklu poligon; 0,4 mm, 10 mm çizgi, 2 mm ara, arada nokta [B] | Çoğunlukla donatı ve özel alanlarda, kenarında metre sayısıyla (5; 5-5-3); Hopa'da konut adalarında da. Konut adalarında çekme çoğu kez yalnız yerleşim işaretinde ya da plan notunda (Yalova 2.1.5–2.1.7) [R, B] | T3, T5, T32–T36 |
| Lejant | Pafta yalnız plandaki gösterimleri taşır [B, Y1] | Bayındır'da EK-1 gruplarıyla beş grup; Şalpazarı'nda dört satır; Okmeydanı'nda "Lejand" başlığıyla sınırlar, kullanım, yol kademeleri [R] | T33, T34, T37 |
| Pafta künyesi | — | Bayındır: pafta adı, komşu paftalar, koordinatlar, halihazır künyesi, PİN, onay kutusu; askı paftalarında il–ilçe–mahalle–ada–parsel, meclis kararı, askı tarihleri [R] | T32–T34 |

Plan notu örnekleri:

| Plan | Notların genişliği | Çizime dokunan hükümler | Kaynak |
|---|---|---|---|
| Şalpazarı 2026 | 1 madde | yalnız "açıklanmayan hususlarda kanun, yönetmelik ve meri plan" | T33 |
| Araklı 2026 | 2 madde | onama sınırının kapsamı; açıklanmayan hususlarda meri plan ve yönetmelik | T32 |
| Bayındır 2026 | 5 madde | yapılaşmanın özel projeye bırakılması; yapı yaklaşma mesafesi içinde istinat, rampa, merdiven; etüt ve DSİ görüşü | T34 |
| Hopa 2026 | 6 genel hüküm | plan, rapor ve hükümler bir bütündür; 2007 tarihli yönetmeliklere atıf | T36 |
| Yalova 2026 | onlarca hüküm | 2 m uyuşmazlık; ayrım ve blok çizgileri şematik; TAKS × kat; arka bahçe; taşıyıcı sistem | T35 |
| Okmeydanı 2022 | genel ve özel hükümler | paftada kütleler kenar ölçüleriyle (ör. 50 m, 54 m) çizili, hüküm onları şematik sayar; Yençok = 10 kat; kentsel tasarım projesi onaylanmadan mimari proje ve ruhsat yok [R, B] | T37 |
| Ordu, Gülyalı 2026 | komisyon raporunda | genişliği yazılmamış yolun ölçüsü plandan alınır; 2 m kadastro kayması; kamu alanında %1'e kadar ada kenarı düzeltme | T29 |
| Suşehri 2023 | özel hükümler | 3 m uyuşmazlık ve yolu 3 m'ye kadar genişletme; ada köşesinde trafik güvenliği için düzeltme | T31 |
| Alanya, Payallar | K.14 | 1 m'yi geçmeyen uyumsuzlukta tadilatsız uygulama | T30 |

### 7.3 Sınırlar

- Beş plan küçük bir örneklem: ikisi askı paftası, biri tam pafta, ikisi rapor içindeki pafta kesitleri.
- Hopa raporundaki pafta resmi düşük çözünürlüklü; okunanlar "bulanık" diye işaretlendi.
- Köşe kırığı ve yay ölçüleri paftalardan ölçülmedi: taranmış ya da küçültülmüş paftada ölçek doğrulanmadan ölçmek güvenilir değil.
- e-Plan'dan pafta ve GML indirilemedi.

## 8. KentOS için dersler

Zaman kazandıracak yerler:

1. **Yolu aksından, bir kerede.** Plancı aksı çizer; genişlik, kaldırım, refüj, cephe türü ve köşe kuralı panelde durur. Ada
   kenarı, kaldırım ve refüj alanları (PlanGML'de çoklu poligon) ve cephe çizgisinin kalınlığı akstan üretilir, hepsi tek geri
   almadır. Elle paralel çizmek ve artık çizgi silmek kalkar (§2.1–2.3) [T3, T5, T10, T17, Y1].
2. **Kavşak ve köşe toplu.** Kesişim kendiliğinden kavşak olur; köşe kuralı (yarıçap ya da pah) proje ayarıdır, kesişim başına
   pencere açılmaz; istisna sonradan tek kavşağa verilir. Bugün en çok zamanı bu adım yiyor (§2.3, §2.7) [T17, Y1].
3. **Ada, yolların kapattığı yüzdür.** Ada elle kapatılmaz; aks taşınınca yeniden kurulur, kullanımı ve koşulu korunur; bölünen
   adanın parçaları bilgiyi taşır. Boşluk ve bindirme yapı gereği olmaz (§3.2, §4.2) [T17].
4. **İşaret, adanın özniteliğidir.** Yerleşim ve yapılaşma işareti ayrı nesne değil, kullanım alanının özniteliklerinin
   (TAKS, KAKS/emsal, kat, yükseklik, ön ve yan bahçe, nizam; yeri ayrı alanda) görünümüdür; EK-1e de bunları öznitelik sayar.
   "Adada tek koşul" kuralı böylece kendiliğinden sağlanır; ada başına üç iş, paletle ya da boyacıyla tek işe iner (§2.5, §3.4)
   [T3, T5, T10, T17].
5. **Yol genişliği işareti toplu ve kuralına göre.** Genişliği komşusundan farklı her yol parçasına bir işaret; elle eklenen ve
   kaldırılan korunur; biçim EK-1e'deki gibi: daire, tam kısım, altı çizili iki hane küsurat (§2.4, §7.2) [T3, T17].
6. **Yapı yaklaşma sınırı çekmelerden ve doğrudan alan.** Ön, yan, arka çekme ve yol cephesinden sınır üretilir, çoklu poligon
   yazılır, kenarına mesafe konur; "çizgiyi alana çevir" adımı kalkar (§2.6) [T3, T5, Y1].
7. **Canlı bilanço, satırdan nesneye denetim.** Alan dağılımı, nüfus ve EK-2 açığı çizim sürerken görünür. Denetim listesi ucu
   açık ya da yakalanmamış yolu, kapalı olmayan ya da kullanımsız adayı, adadaki ikinci koşulu, çizgi kalmış kaldırım, refüj ve
   yapı yaklaşmayı, şema dışı değeri gösterir; her satır nesneye götürür ve nedenini söyler. Bakanlık programı yalnız
   "başarılı/başarısız" der, yaygın program hatalıyı ayrı katmana taşır; ikisi de plancıyı aramaya bırakır (§3.4, §4.1, §5.1)
   [T6, T10, T14, T17, Y6].

Hata önleyecek yerler:

8. **Pafta, rapor ve not tek kaynaktan.** Komisyon iadelerinin başında pafta–rapor uyumsuzluğu ve kurum görüşünün plan notuna
   işlenmemesi geliyor. Rapordaki tablolar, paftanın lejantı (yalnız kullanılanlar, EK-1 gruplarıyla) ve plan notu aynı
   veriden üretilmeli; her kurum görüşünün plan notundaki karşılığı listede görünmeli (§5.3, §7.2) [T25, T26, T27, T34].
9. **Pafta künyesi projeden dolar.** Pafta adı, komşu paftalar, koordinat ızgarası, halihazırın künyesi (datum, epok, izdüşüm,
   üretim ve onay tarihi), PİN ve onay kutusu projenin bilgisinden gelir (Bayındır örneği) [T34]. Şalpazarı'ndaki ilan–pafta
   künyesi uyuşmazlığı gibi yanlışlar tek kaynaktan doldurulunca kalkar [T33].

Asla kendiliğinden yapmaması gerekenler:

10. **Kadastroya ve altlığa sessiz dokunmamalı.** Planla kadastro arasındaki 1–3 m'lik farkı plan notu belediyeye bırakır
    (Alanya 1 m, Ordu/Gülyalı ve Yalova 2 m, Suşehri 3 m). Program bu farkı kendiliğinden kaydırmamalı, yola yaslamamalı; plan
    sınırı ile kullanım toplamı arasındaki farkı da sessizce yol alanına yazmamalı (yaygın programda böyle, §3.2). Farkı gösterip
    karar istemeli [T29, T30, T31, T35, Y2].
11. **Yönetmelikte olmayan değeri kural diye koymamalı.** Köşe yarıçapı ya da pahı, Yençok'un birimi ve arka bahçe ulusal metinde
    sabit değil: EK-1d Yençok'u metreyle gösterir, paftalarda kat ve "Serbest" de yazılır; köşe ölçüsü paftaya yazılmaz, plan
    notu düzeltmeyi belediyeye bırakır. Bunlar görünür proje ayarı olmalı, programın öntanımlısı plancıya gösterilmeli; Yençok'u
    "kat" yazılmış eski bir plan alınırken birim sorulmalı (§2.5, §7.2) [T2, T3, T5, T17, T29, T31, T36–T39].
12. **Plan kararı vermemeli.** Eşik verisi (önlemli alan, AJE, UOA), kurum görüşleri ve plan notu kütüphanesi öneri ve uyarıdır:
    program alanı kendiliğinden yapılaşmaya kapatmaz ya da açmaz, notun yönetmelik atfını kendiliğinden güncellemez (Hopa 2026'da
    2007, Okmeydanı 2022'de 2018 tarihli deprem yönetmeliği anılıyor; program yalnız atfın tarihini gösterir), kırmızı kotu plan
    paftasına koymaz: o, yol projesinin işidir (§1, §7) [T7, T14, T36, T37].

## 9. Kaynaklar

Bütün adresler 16.12.2026'da yeniden denendi; durumları §9.3'tedir. Sayfa numaraları belgenin kendi numaralarıdır.

### 9.1 Adresli kaynaklar

Mevzuat ve bakanlık:

- **T1** — Mekânsal Planlar Yapım Yönetmeliği, birleştirilmiş metin (RG 14.06.2014/29030 ve değişiklikleri), EK-2 dahil.
  https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.19788.pdf
- **T2** — MPYY EK-1d "Uygulama İmar Planı Gösterimleri", 22.01.2026 değişikliği (RG 33145). Çevre, Şehircilik ve İklim
  Değişikliği Bakanlığı. https://webdosya.csb.gov.tr/v2/mpgm/2026/01/20260122-2-4-Ek1d-Uygulama-mar-Plan-Gosterimler-20260122155140.pdf
- **T3** — MPYY EK-1e "Mekânsal Planlar Detay Katalogları", 22.01.2026 değişikliği; s. 39–46 yapı düzeni ve yoğunlukları,
  s. 147–151 karayolları. https://webdosya.csb.gov.tr/v2/mpgm/2026/01/20260122-2-5-Ek1e-Mekansal-Planlar-Detay-Kataloglari-20260122155150.pdf
- **T4** — Mekânsal Planlama Genel Müdürlüğü, "Plan Gösterimleri" sayfası (bütün EK-1 sürümleri ve EK-2 tablosu).
  https://mpgm.csb.gov.tr/plan-gosterimleri-4926
- **T5** — PlanGML XSD şema paketi 1.1.7 (`uip.V.1.1.7.xsd`, dosya tarihi 07.09.2026: `Yolorta`, `AdaKenari`, `DigerYolNesneleri`,
  `YapiYaklasmaSiniri`, `YapiYaklasmaMes`, `AbstractKatliYapi`, `AbstractYapilasma`). https://eplan.csb.gov.tr/e-plan/doc/planGMLShema_1_7.zip
- **T6** — e-Plan Otomasyon Sistemi, "GML Veri Doğrulama" sayfası. https://eplan.csb.gov.tr/e-plan/html/validateGML.html
- **T7** — Planlı Alanlar İmar Yönetmeliği, birleştirilmiş metin; md. 4 (kırmızı kot tanımı), md. 11 (yoldan kotlandırma).
  https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.23722.pdf
- **T8** — 3194 sayılı İmar Kanunu (RG 09.05.1985/18749), md. 8. https://www.mevzuat.gov.tr/MevzuatMetin/1.5.3194.pdf
- **T9** — Çevre ve Şehircilik Bakanlığı, "e-Plan Otomasyon Sistemi" sunumu, Dünya CBS Günü Zirve ve Sergi Etkinliği,
  18–19 Kasım 2015, Ankara. https://webdosya.csb.gov.tr/db/cbsgunu/webmenu/webmenu15758.pdf
- **T10** — Bakanlık, "Plan CBS Masaüstü Uygulaması Yardım Kılavuzu", sürüm 1.0 (bulut-kbs.gov.tr). Özgün adres açılmıyor;
  Internet Archive kopyaları, 21.12.2017:
  - plan verilerinin hazırlanması (yol: sol/sağ/refüj sekmeleri, Esc, kalınlık, köşe kırma ve yuvarlatma):
    https://web.archive.org/web/20171221143858/http://www.bulut-kbs.gov.tr:80/giris/content/plan/dosya/PlanCBS_HTML_V.1.0/plan_verilerinin_haz_rlanmas_.htm
  - çizim işlemleri (Yol Çiz, ada kenarı/kaldırım/refüj tabakaları, kalınlık = genişlik/10, taşıt yolu hesabı):
    https://web.archive.org/web/20171221143706/http://www.bulut-kbs.gov.tr:80/giris/content/plan/dosya/PlanCBS_HTML_V.1.0/cizim_islemleri.htm
  - nesne doldur: https://web.archive.org/web/20171221143756/http://www.bulut-kbs.gov.tr:80/giris/content/plan/dosya/PlanCBS_HTML_V.1.0/nesne_doldur_islemi.htm
  - sembol (akıllı sembol ile öznitelik bağı): https://web.archive.org/web/20171221145829/http://www.bulut-kbs.gov.tr:80/giris/content/plan/dosya/PlanCBS_HTML_V.1.0/sembol.htm
  - GML aktarım işlemleri (doğrulama "başarılı/başarısız"): https://web.archive.org/web/20171221143736/http://www.bulut-kbs.gov.tr:80/giris/content/plan/dosya/PlanCBS_HTML_V.1.0/gml_aktar_m_islemleri.htm
  - hesap işlemleri: https://web.archive.org/web/20171221143741/http://www.bulut-kbs.gov.tr:80/giris/content/plan/dosya/PlanCBS_HTML_V.1.0/hesap_islemleri.htm
- **T11** — RKSoft/MapCodeX, "PlanCBS ve PlanGML Eğitim Programı (EP-1 / EP-2 / EP-3 / EP-4 Düzeyi)", "Mart ayı eğitimi" (yıl
  yazmıyor). http://mapcodex.com/mapcodexweb/Content/plangml-mart.pdf
- **T12** — RKSoft, MapCodeX "PlanX" planlama modülü sayfası (tarih yazmıyor). https://mapcodex.com/MapCodeXWeb/Solution/Planing

Tez, şartname ve ders belgeleri:

- **T13** — Esra Taşar, "İmar Planı Sürecinde Yerel Halk Katılımı ve İlan-Askı-İtiraz Aşamasının Planlar Üzerindeki Etkisi",
  İller Bankası A.Ş. uzmanlık tezi, Mart 2018 (§4.2 plan süreci; Çizelge 5.1–5.2 itirazlar).
  https://www.ilbank.gov.tr/userfiles/files/uzmanliktezleri/14769.pdf
- **T14** — Marmaraereğlisi Organize Sanayi Bölgesi, "İmar Planı Teknik Şartnamesi" (tarih yazmıyor).
  https://www.marsab.org.tr/site/assets/files/1705/imar_plani_teknik_sartname.pdf ; aynı hükümleri taşıyan "OSB İmar Planı
  Şartnamesi" kopyası (ticari bir sitede): https://kobitek.com/osb-imar-sartnamesi
- **T15** — Yıldız Teknik Üniversitesi, Şehir ve Bölge Planlama Bölümü, SBP3052 Planlama 6 ders bilgi paketi (tarih yazmıyor).
  https://bologna.yildiz.edu.tr/index.php?aid=89&id=5551&pid=0&r=course%2Fview
- **T16** — İstanbul Yeni Yüzyıl Üniversitesi, Mimarlık, "MIM241 Şehircilik ve İmar Hukuku Dersi / Şehircilik Projesi"
  yönergesi, 2023–2024 bahar yarıyılı. https://cmspanel.yeniyuzyil.edu.tr/uploaded/files/MIM241-sehircilik-ve-imar-Hukuku-Yonergesi.pdf?v=638754733827667202

QGIS eklentileri:

- **T17** — Geophilo (Yusuf Eminoğlu), "PLN3113 NİP ve Kentsel Analiz Stüdyosu" kılavuzu, sürüm 1.15.0, revizyon Kasım 2026:
  https://geophilo.com/pln3113_nip/ ; eklenti deposu sayfası: https://plugins.qgis.org/plugins/pln3113_nip/ ; kaynak kod:
  https://gitlab.com/geophilo1/pln3113_nip
- **T18** — Geophilo, "planX — UİP Araç Seti" kılavuzu, v1.2.14, Ağustos 2026: https://geophilo.com/planx_uip_arac_seti/manual.html ;
  eklenti deposu sayfası: https://plugins.qgis.org/plugins/planx_uip_arac_seti/
- **T19** — Yusuf Eminoğlu, "PlanX MPYY Studio" (sürüm 1.0.5, 13.11.2026), kaynak ve README.
  https://github.com/YusufEminoglu/planx_mpyy_studio

Öbür ürünler ve uygulama yazıları:

- **T20** — BelsisCAD Plan modülü sayfası (tarih yazmıyor). https://www.belsiscad.com.tr/Urun/Plan/2
- **T21** — X3CAD ürün sayfası, AutoCAD için imar ve pafta eklentisi (tarih yazmıyor). https://x3cad.com/
- **T22** — Ömer Ü., "CAD ve GIS'in Birlikte Kullanımı: Uygulama İmar Planı Üretimi", LinkedIn makalesi, 27.11.2018 (bir ilçe
  belediyesindeki uygulama). https://tr.linkedin.com/pulse/cad-ve-gisin-birlikte-kullan%C4%B1m%C4%B1-uygulama-imar-plan%C4%B1-%C3%BCretimi-%C3%BCnsal

Hata, iade ve plan notu kaynakları:

- **T23** — Nihat Akyol, "İmar Uygulamalarında Karşılaşılan Sorunlar" (tarih yazmıyor; kaynakçası 1990'a kadar).
  https://imarkadastro.com/userfiles/file/Makaleler/imar_uygulamalarinda_karsilasilan_sorunlar.pdf
- **T24** — M. Faruk Demir (editör), "3194 sayılı İmar Kanunu'nun 18. maddesi uyarınca yapılacak arsa ve arazi düzenlemeleri ile
  ilgili yönetmelik, 18. madde uygulamalarında karşılaşılan güçlükler, 16. maddeye başvuru koşulları ve dava süreçleri" (tarih
  yazmıyor). http://www.imarkadastro.com/userfiles/file/Dokuman/18_Uygulamasinda_Karsilasilan_Guclukler.pdf
- **T25** — Diyarbakır Büyükşehir Belediyesi İmar Komisyonu raporu, 19.12.2025, rapor no 09 (adresteki ad "2026 Ocak").
  https://www.diyarbakir.bel.tr/uploads/2026_ocak_ayi_komisyon_raporu_81d73086fb.pdf
- **T26** — aynı komisyonun raporu, 23.01.2026, rapor no 08 (adresteki ad "2026 Şubat").
  https://www.diyarbakir.bel.tr/uploads/2026_subat_ayi_komisyon_raporu_8426e8e726.pdf
- **T27** — aynı komisyonun raporu, 23.03.2026, rapor no 05 (adresteki ad "2026 Nisan").
  https://www.diyarbakir.bel.tr/uploads/2026_nisan_ayi_komisyon_raporu_94fabdccd8.pdf
- **T28** — Diyarbakır Büyükşehir Belediyesi, Kasım 2023 meclis komisyon raporları.
  https://www.diyarbakir.bel.tr/uploads/2023_Kasim_Ayi_Komisyon_Raporu_2_43d99a2ae3_acf9936d58.pdf
- **T29** — Ordu Büyükşehir Belediye Meclisi İmar ve Bayındırlık Komisyonu raporu 2026/34, 06.02.2026 (Gülyalı plan notları:
  md. 32, 35, 53, 54, 57). https://www.ordu.bel.tr/upload/files/imar-ve-bayindirlik-komisyon-raporu/imar-ve-bayindirlik-komisyon-raporu_1206.pdf
- **T30** — Alanya Belediyesi, mahalle UİP plan notları kitapçığı, Payallar Mahallesi plan hükümleri revizyonu, K.14 (s. 60;
  tarih yazmıyor). https://www.alanya.bel.tr/Documents/plan/files/basic-html/page60.html
- **T31** — İller Bankası A.Ş. Mekânsal Planlama Dairesi Başkanlığı, "Suşehri (Sivas) İlave + Revizyon İmar Planı Plan Açıklama
  Raporu", Eylül 2023 (özel hükümler 2–3). https://susehri.bel.tr/belge/2023-103/susehri_PlanAciklamaRaporu.pdf

Yayımlanmış plan örnekleri (§7):

- **T32** — Araklı Belediyesi, "1/1000 Ölçekli Uygulama İmar Planı (Merkez Mahallesi)" duyurusu, Kasım 2026:
  https://arakli.bel.tr/1-1000-olcekli-uygulama-imar-plani-merkez-mahallesi/ ; askı paftası:
  https://arakli.bel.tr/wp-content/uploads/2026/11/aski-paftasi.pdf
- **T33** — Şalpazarı Belediyesi, UİP değişikliği askı ilanı (askı 30.06–29.07.2026): https://salpazari.bel.tr/Duyuru/8/aski-ilani ;
  bağlı karşılaştırmalı pafta: https://salpazari.bel.tr/upload/files/Karsilastirmali_UIP_PlanTeklifi_DuzenlenmisSekli.pdf
- **T34** — Bayındır Belediyesi, imar planı ilanları (UİP-351132097): http://www.bayindir.bel.tr/hizmetler/imar-plani/33 ;
  plan paftası: https://bayindir.bel.tr//storage/photos/7/plan.pdf
- **T35** — Yalova Belediyesi İmar ve Şehircilik Müdürlüğü, "Bahçelievler, Rüstempaşa, Süleymanbey ve Fevziçakmak Mahallelerine
  İlişkin 1/1000 Ölçekli Uygulama İmar Planı Revizyonu Plan Açıklama Raporu", Mart 2026.
  https://www.yalova.bel.tr/upload/imarplanlari/jiJ3LgJGmKBJY8s.pdf
- **T36** — Hopa Belediyesi, "1/1000 Ölçekli Uygulama İmar Planı Değişikliği ve 1/5000 Ölçekli Nazım İmar Planı Değişikliği
  Plan Raporu" (Kuledibi ve Ortahopa mahalleleri), 2026. https://hopa.bel.tr/wp-content/uploads/2026/02/PLAN-RAPORU-23.pdf
- **T37** — Beyoğlu Belediyesi, "Okmeydanı 3550 Ada 1 Parsel 1/1000 Ölçekli Uygulama İmar Planı Plan Açıklama Raporu", Haziran
  2022 (dosya adındaki tarih). https://beyoglu.bel.tr/wp-content/uploads/2022/06/1000_UI%CC%87P_RAPOR_090622_SON.pdf
- **T38** — Aliağa Belediyesi, "1/1000 Ölçekli Uygulama İmar Planı Değişikliği Askı İlanı" (askı 12.08–10.09.2026).
  https://www.aliaga.bel.tr/duyuru/1-1000-olcekli-uygulama-imar-plani-degisikligi-aski-ilani/219
- **T39** — Bursa Yıldırım, "Mevlana, Ulus, Yavuzselim, Arabayatağı, Çınarönü ve Hacivat Mahalleleri 1/1000 Ölçekli Uygulama
  İmar Planı Revizyon Plan Araştırma ve Açıklama Raporu" (il müdürlüğü duyurusu, 19.03.2018; Harita 47: 12.01.2016 onaylı plan).
  https://webdosya.csb.gov.tr/db/bursa/duyurular/3-1000-uygulama-imar-plani-plan-aciklama-raporu-20180319115421.pdf

### 9.2 Yaygın yerli programın belgeleri (bilerek adressiz)

- **Y1** — plan modülü kılavuzu, sürüm 8.4 (sayfa tarihleri 20.02.2025–09.10.2025).
- **Y2** — aynı kılavuzun "Yol Çizim Teknikleri" ve "Hesap" PDF belgeleri (29.01.2025).
- **Y3** — sürüm notları (8.4.0: 16.10.2025; 8.4.1: 03.11.2026).
- **Y4** — adım adım plan öğreticisi (sayfa tarihleri 22–24.04.2026).
- **Y5** — imar uygulama (parselasyon) modülü kılavuzu (sayfa tarihleri 2020–2025) ve öğreticisi (24–25.04.2026).
- **Y6** — PlanGML aktarım ve denetim sayfaları (09.10.2025).

### 9.3 Doğrulama durumu

- 16.12.2026'da yeniden açıldı ve yanıt verdi: T1–T9 ve T11–T39 (T6 eplan.csb.gov.tr adresinden). Aynı sayfanın e-plan.gov.tr
  kopyası ve T10'un özgün adresi açılmadı; T10 arşiv kopyalarının altısı da açıldı.
- Önceki taslakta yalnız arama özetine dayanan, bu turda içeriği yeniden okunarak doğrulananlar: T9 (ücretsiz masaüstü yazılım),
  T21 (X3CAD'in AutoCAD eklentisi olduğu), T22 (yazının tarihi ve iş akışı), T25 (kurum görüşünün plan notuna işlenmemesi), T30
  (1 m hükmü), T33 (ilan ile pafta künyesinin uyuşmaması).
- Bu turda düzeltilenler: §1 satır 14 "kırmızı kot" (T7, T2, T3'e göre paftanın yazısı değil); §2.3'te kaynağı bulunamayan "ana
  yolla birleşen ara sokakta büyük yarıçap" cümlesi, kaynaklı cümleyle değiştirildi; §2.5 Yençok birimi (T2'ye göre metre); §5.2
  kayma aralığı 1–2 m'den 1–3 m'ye (T31).
- Kaynağa bağlanamayanlar: bakanlığın akıllı şehir ekosistemi veri bankasındaki PlanCBS sayfası (önceki turda zaman aşımı); bir
  meslek odasının eğitim duyurusu (sayfada içerik yok). Notta bunlara dayanan cümle yok.
- DOĞRULANAMADI kalanlar: §2.6 yaygın programda yapı yaklaşma sınırını çekmelerden üreten komut; §4.4 AutoCAD için yaygın hazır
  LISP paketi ve Eghas'ın plan çizimi; paftalardaki köşe kırığı ölçüleri (§7.3).
