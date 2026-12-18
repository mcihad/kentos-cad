# ADR 9255: İmar planı yollarından çizilir: aks ve genişlik çizilir, kavşak, köşe kırığı ve adalar kendiliğinden çıkar

Tarih: 16 Aralık 2026. Durum: kabul edildi. İlk dilim (çekirdek hesap ve dosya biçimi), ikinci dilim (izleme, Yol ve
Plandaki yeri komutları ve araçları, şeridin İmar planı çiz grubu) ve üçüncü dilim (MPYY'nin ayrıntılı kullanım
listesi, Kullanım ve Yapılaşma koşulu fırçaları) dördüncü dilim (`cad.zoning.analysis` ve Plan analizi paneli) beşinci dilimin ilk parçası (Yol ızgarası) altıncı dilimin ilk parçası (Parsellere böl) ve yedinci dilimin ilk parçası (Yapı yaklaşma sınırı) yapıldı;
sonraki dilimlerin sırası ve kabul ölçüleri
[plan/imar.md](../../plan/imar.md)'dedir.

İlgili (üçüncü dilim): [ADR 4240](4240-zoning-symbol-from-decision.md) (sembol karardan; tablo burada büyüdü),
[ADR 8143](8143-zone-from-plan-use.md) (Mimari'nin bölgesi plan kullanımından).

İlgili: [ADR 0198](0198-plan-roads.md) (Plan yolu), [ADR 1420](1420-zoning-plan-typed-check.md) (tipli imar planı ve
`cad.zoning.check`), [ADR 5040](5040-zoning-plan-change-draft-and-kept-symbols.md) (imar planının proje verisi),
[ADR 9378](9378-zoning-signs-bound-to-decision-areas.md) (karar alanına bağlı işaret),
[ADR 9383](9383-zoning-road-note-and-name-signs-and-plan-calculations.md) (yol genişliği işareti),
[ADR 9404](9404-kcad-schema-frozen.md) (dondurulmuş şema, adlı uzantı), [ADR 9403](9403-numeric-base.md) (sayısal temel).
Araştırma (beşi de 16 Aralık 2026'da okunan kaynaklarla):
[mekânsal planlar](../research/2026-12-16-imar-plani-mekansal-planlar.md),
[imar, DOP ve harita mevzuatı](../research/2026-12-16-imar-plani-imar-dop-harita.md),
[geometri ve hesaplar](../research/2026-12-16-imar-plani-geometri-hesap.md),
[Türkiye'deki çizim pratiği](../research/2026-12-16-imar-plani-turkiye-pratigi.md),
[dünyadaki araçlar ve etkileşim](../research/2026-12-16-imar-plani-dunya-araclari.md).

## Sorun

Sahibin bildirdiği (16 Aralık 2026): Harita'nın Plan sekmesi kullanıcıyı belli bir katmana zorluyor; TAKS, KAKS gibi
işaretler yalnız o katmandaki alana konabiliyor; yol aksının, ada kenarının nasıl çizileceğine dair hiçbir şey yok.
İstenen: bir imar planının mevzuata göre ve en kolay biçimde sıfırdan nasıl çizildiğini araştırıp sekmeyi baştan
tasarlamak; yol, ada, parsel, hesaplar, yeşil alan, analiz.

Gerçek pencerede bulunanlar (Windows 10, debug program, boş Harita projesi ve plan sınırı):

- Sekmede iş sırası olmayan 30'a yakın küçük düğme var (Yol, Ada ve parsel, İmar planı, Alan işlemleri, Plan yazıları,
  Topoloji).
- Plan yolu ile kesişen iki yol çizilince “0” katmanında üst üste binmiş iki dikdörtgen kalıyor: kavşak, eksen ve ada
  yok, uçlar sınırın dışına taşıyor. Kavşak ayrı bir adımdır (Kavşak temizle).
- Karar vermek için İmar planı denetimi açılıp “Profili uygula” ile katman kurulmalı, alanlar o katmana elle çizilmeli,
  öznitelikler elle yazılmalı. Karar katmanı ve yol katmanı katmanın adıyla bulunuyor
  (`zoning_signs::decision_layer_of`, `road_layer_of`): zorlamanın kaynağı bu.

## Araştırma

Ayrıntı ve kaynaklar beş nottadır; kararı belirleyenler:

- **İş sırası** (dört bağımsız kaynak aynı sırayı verir): altlık, eşikler, plan sınırı, nüfus hedefi, yol aksları, yol
  kenarları, kavşak ve köşeler, adalar ve kullanım, yapılaşma koşulu, yapı yaklaşma sınırı, donatı ve DOP denetimi,
  kadastro eşleşmesi, parselasyon, yazılar, plan notu ve lejant, pafta ve rapor, e-Plan teslimi.
- **Zaman yiyen adımlar** (Türkiye pratiği §2.7): her kavşağın köşesi tek tek; her adaya üç iş (kullanım, yerleşim
  işareti, yapılaşma işareti); yol genişliği yazıları tek tek; yapı yaklaşma sınırı elle paralel çizgiyle; parseller tek
  tek; e-Plan bulgularını ayıklamak; aks sonradan değişince hepsini baştan yapmak, çünkü ada ve işaret aksa bağlı değil.
- **En hızlı araçlarda** (CityEngine, TestFit, CityCAD; dünyadaki araçlar §0): yol bir eksendir, genişlik onun
  özelliğidir; ada eksenlerin kapattığı gözdür ve kendiliğinden doğar; kavşak bir araç değildir; yol değişince ada ve
  parsel canlı izler (Civil 3D'nin en çok yakınılan eksiği budur); kullanım bir fırçadır; gösterge seçim yoksa bütün
  planı, varsa seçimi sayar, aşımı kırmızı yazar ama engellemez.
- **Mevzuat:** Mekânsal Planlar Yapım Yönetmeliği (MPYY) gelişme alanında yaya yolunu en az 3,00 m, taşıt yolunu en az
  10,00 m ister, 7,00 m'den dar yoldan parsel cephe alamaz, dönüş kurbu olmayan çıkmaz yol açılamaz (m.26/6); uygulama
  imar planında adaların kullanımı, nizam, TAKS, KAKS ya da emsal, yükseklik, yapı yaklaşma mesafesi gösterilir
  (m.4/1-k, m.24/4); yürüme mesafeleri m.12'de, kişi başına donatı alanları EK-2'dedir (17.05.2017'den beri aynı).
  Planda değer verilmezse Planlı Alanlar İmar Yönetmeliği'nin öntanımlıları geçer (ayrık nizam, TAKS en çok 0,40, ön
  bahçe 5,00 m, yan ve arka 3,00 m).
- **Köşe kırığı:** Türkiye'de uygulama planında ada köşesi düz çizgiyle kırılır ve her kenar baktığı yolun genişliğine
  göre geri çekilir. Ülke çapında bir mevzuat ölçüsü bulunamadı; en açık dayanak İstanbul Büyükşehir Belediyesi Ulaşım
  Daire Başkanlığı'nın 07.06.2012 tarihli kararıdır (gelişme alanında 20 m'den dar yola bakan kenar en az 5 m, öbürü en az
  7 m; Ekim 2025 tarihli bir komisyon raporunda hâlâ kullanılıyor). Belediyeden belediyeye değişir.
- **Nüfus:** MPYY formül vermez. Plan raporları nüfusu emsal alanından kişi başına inşaat alanıyla bulur; okunan
  raporlarda bu değer 30 ile 50 m² arasındadır. Program tek değer dayatmaz, değeri planın kabulü olarak sorar ve yazar.

## Karar

1. **Yol bir eksendir; genişliği onun özelliğidir.** Kullanıcı yolun eksenini çizer (doğru, çoklu çizgi, yay, daire).
   Değerleri nesnenin öznitelikleridir, `imar-plani` profilinin ASCII adlarıyla: `Genislik` (iki ada kenarı arası,
   m), `Tur` (`tasit`, `servis`, `yaya`, `bisiklet`), `DonusYaricapi` (serbest uçtaki dönüş dairesi, m). Öznitelikler
   paneli, çoklu düzenleme, denetim, işaretler, senaryolar ve GeoPackage aynı adları okur.
2. **Bir nesnenin plandaki yeri onun rolüdür, katmanı değil.** Nesnenin görünüşünde `planPart`: `boundary` (plan
   sınırı), `road` (yol aksı), `divider` (ada ayrım ya da bölme çizgisi), `block` (yolların bıraktığı, program çıkarır),
   `area` (elle çizilen ya da elle değiştirilen alan; adalar onun çevresinden geçer), `edge` (sınırsız planda yolların
   dış kenarı, program çıkarır). Rol her katmanda olur; katman kullanıcınındır. Plan hiçbir şeyi katman adından bulmaz.
   Yeni adalar ve kenarlar planın ayarındaki katmanlara gider (`design.blockLayer`, `design.edgeLayer`).
3. **Yolun kapladığı yer** (`ops/plan_roads.rs`): eksenin her parçası yolun genişliğinde bir şerittir; bir noktada
   buluşan şeritler birbirine göre kesilir: yönlerine göre komşu iki şerit tek köşe paylaşır, birbirine dönen
   kenarlarının kesişimi. Böylece kavşak kendiliğinden kapanır, yanında bir şey kalmaz; dönemeçin dış yanı, dar yola
   yatık biten geniş yol ve üç genişlikli kavşak aynı kuraldan çıkar. 1 mm'den yakın uçlar ve köşeler tek noktadır.
   El ile çizilen uç, başka bir yola ya da sınıra kendi yarı genişliğinden az kalmışsa ya da onu o kadar geçmişse oraya
   varmak istenmiştir: öbür yolun eksenine uzar ya da geri çekilir, sınırı tamamen aşar. Dönüş dairesi isteyen uç
   olduğu yerde kalır ve ucunda yarıçapı kadar daire açılır.
4. **Köşe kırığı** (`geom/ring_corners.rs`): iki taşıt yolu arasındaki ada köşesi, her kenar baktığı yolun genişliğine
   göre geri çekilerek düz kırılır, ya da büyük ölçüyle yay olur. 30°'den az dönen köşe yolun dönemecidir, kırılmaz. Yaya
   ve bisiklet yolundaki köşe kırılmaz. Kenarın sığdıramadığı iki köşe birlikte tek oranla küçülür; sonuç halkanın
   nereden başladığına bağlı değildir. Öntanımlı kural İstanbul'un 2012 kararının gelişme alanı satırıdır: yol 20 m'den
   darsa 5 m, değilse 7 m. Kural planın ayarıdır (`design.corners`; en çok 10 basamak, ölçü 0–100 m); program onu
   mevzuat diye sunmaz.
5. **Adalar** (`ops/plan_blocks.rs`): plan sınırından yolların kapladığı yer ve elle çizilen alanlar çıkarılır, köşeler
   kurala göre kırılır, adalar içlerindeki bölme çizgileriyle bölünür. Ucu adanın içinde kalan bölme çizgisi gösterdiği
   yöne, ilk değdiği kenara ya da çizgiye uzar (yol sonradan daralınca kısa kalmasın). 1 m²'den küçük parça ada sayılmaz,
   sayısı söylenir. Her halka en alt köşesinden başlar (x, sonra y, 0,1 mm'ye) ve adalar bu sırayla verilir: aynı plan
   çizgilerin çizilme sırası ne olursa olsun aynı adaları verir. Sınırı olmayan planda adalar yolların kapattığı
   gözlerdir; yolların dış kenarı ayrıca verilir.
6. **Planın ayarı** (`settings.zoningPlan.design`): köşe kuralı, ada ve kenar katmanları, kişi başına inşaat alanı
   (öntanımlı 35 m²; raporların 30–50 aralığında; nüfus nerede yazılırsa orada “kabul” diye anılır) ve EK-2'nin
   sütununu seçen ilçe projeksiyon nüfusu (yoksa planın kendi nüfusu).
7. **Dosya biçimi:** `.kcad`'in adlı zorunlu uzantısı **`kentos.plan-parts`** nesnenin `planPart`'ını ve
   `settings.zoningPlan.design`'ı getirir; yazıcı adı yalnız biri kullanıldığında yazar, şema değişmez. Rol yalnız
   çizimin nesnesinde ve kendi türlerinde olur (`plan_part_problem`: sınır alan, kapalı çizgi ya da daire; yol ve bölme
   çizgisi doğru, çoklu çizgi, yay; yol ayrıca daire; ada, alan ve kenar kapalı alan). Bağımsız Python okuyucusu ve örnek
   yazıcısı aynı kuralı bilir. Bulut veritabanı projesinde sunucu rolü nesnenin `look` sütununda saklar ve aynı kuralla
   denetler: düz çizginin ve alanın kaynağı geometrisidir, `look` tutmasa rol sessizce yitip giderdi (`symbolOf`'un
   BK-91'deki dersi; sütunun kısıtı yalnız biçimdir, göç gerekmez).
8. **İzleme** (`domain plan_follow.rs`, ikinci dilim): plan parçası eklenen, silinen ya da değişen (bir adanın yalnız
   değeri ya da katmanı değişmişse değil) ya da planın ayarı değişen her adımın sonunda adalar ve kenarlar bütün plandan
   yeniden çıkarılır, değişiklik aynı geri alma adımına katılır; izleyici bağlı yazılardan, işaretlerden, taramalardan ve
   ölçülerden önce koşar, onlar adayı izler. Aynı yerde kalan ada yazılmaz (1 µm). Öbürlerinde her eski ada en çok
   örtüştüğü yeni adaya gider ve nesnesini korur: kimliği, kararı (öznitelikleri) ve ona bağlı işaretler yerinde kalır,
   yalnız biçimi değişir. Eşit örtüşmede adaların sırası seçer (örtüşme µm²'ye yuvarlanır; son basamak seçmez). Eski
   nesnesi olmayan yeni ada, en çok örtüştüğü eski adanın kararını alır, kararın kendi kimliği (`KararKimlik`) hariç;
   hiçbiriyle örtüşmeyen boş doğar. Hiçbir yeni adanın almadığı eski ada, bağlı işaretleriyle gider. Biçimi elle değişen
   ada, yolların bıraktığı adalardan biri değilse (bütün plan taşınmadıysa) `area` olur: adalar onun çevresinden geçer,
   yol değişince ezilmez. Yeni adalar planın ada katmanına, yoksa sınırın, yoksa bir yolun katmanına gider.
10. **Komutlar:** `cad.zoning.roads.create` v1 (Yol) yolları eksenleriyle yazar (tek adım “Yol”): çoklu çizgi, `planPart`
    `road`, `Genislik`, `Tur`, `DonusYaricapi` (0 yok sayılır); katman verilmezse planın yol katmanı. Gelişme alanında
    taşıt ve servis yolu 10 m'den, yaya yolu 3 m'den darsa `plan_road_narrow` uyarısı (MPYY m.26/6-c), yol yine yazılır.
    `cad.zoning.parts.set` v1 (Plandaki yeri) çizilmiş nesnelere yerini verir ya da alır (tek adım “Plandaki yeri”):
    ada ve kenar verilmez (`plan_part_derived`); türü uymayan, açık çizgi sınır ya da kapalı çizgi bölme çizgisi
    reddedilir (`not_a_plan_part`); genişliksiz yol reddedilir (`plan_road_width`); kilitli katmandaki atlanır. İkisi de
    adaları yazmaz, izleyici yazar; planları adaların sayısını, Yol'unki adaların kendisini verir. Planın ilk yolu ya da
    parçası, çizimde yoksa `imar-plani` profilinin katmanlarını, alanlarını ve değer listelerini (Profili uygula'nın
    kendi yazımıyla) ve planın ayarını aynı adımda açar: adalar Karar alanları'na, kenarlar Yollar'a. Böylece İmar
    planı denetimi, İmar sembolü ve senaryolar adaları karar alanı olarak tanır; kullanıcı katman seçmez.
11. **Araçlar ve şerit:** **Yol** (`tool.planRoadAxis`): eksen tıklanır ya da yazılır; Genişlik (hazır 7, 10, 12, 15, 20,
    25, 30 m; imlecin yanındaki alan da alır), Tür ve Dönüş dairesi Öznitelikler'de; çizerken komutun planı doğacak
    adaları dolgulu gösterir ve etikette ada sayısını ve farkını yazar; Enter ya da sağ tık yazar, araç sıradaki yolu
    bekler; dar yolda panel uyarır. **Plandaki yeri** (`tool.planPart`): nesnenin kenarına tıklanır ya da yeri yazılır;
    Yer (Sınır, Yol, Bölme çizgisi, Elle alan, Planda değil) panelde; planın sınırı yoksa Sınır'la başlar. Plan
    sekmesinin başında **İmar planı çiz** grubu ikisini taşır; Plan yolu ve kavşak araçları **Yol alanı** grubunda kalır.
9. **Sekme** (sonraki dilimler): iş sırasıyla Sınır, Yol, Ada, Kullanım, Yapılaşma, Parsel, Analiz. Pencere açmayan
   araçlar; değerler sağ panelde ve komut satırında. Kavşak, köşe ve temizlik ayrı düğme değildir. Ayrıntı
   plan/imar.md'de.
12. **Kullanım listesi MPYY'nin lejantıdır** (üçüncü dilim, sahibin sözü 16 Aralık 2026: “MPYY'nin ayrıntılı listesine
    genişlet”). `imar-plani` profilinin `plan-kullanim` listesi 17 koddan 83'e çıktı: eski kodların hepsi geçerli kalır
    (konut, ticaret, sanayi, eğitim… eski çizim ve plan okunur), yenileri MPYY EK-1d'nin uygulama imar planı lejant
    adlarıdır (Gelişme ve Yerleşik konut alanı, Ticaret-turizm, Anaokulu, İlkokul, Ortaokul, Lise, Aile sağlığı merkezi,
    Kreş, Cami, Mescit, Semt spor, Çocuk bahçesi ve oyun alanı, Pasif yeşil alan, Kent ormanı, Otel, Terminal…).
    `ticaret-konut`'un adı MPYY'nin yazdığı “Ticaret-konut alanı” oldu (eski “Ticaret + konut alanı” yine okunur).
    Ad lejantınki olduğundan sembol tablosu (`scripts/cad/zoning_symbols.py`, ADR 4240'ın kuralı: adı aynı yazılan tek
    sembol) uygulama planında 74, nazım planda 28 kullanımı eşler; eşi olmayan eski kodlar (konut, eğitim, dini, yeşil…)
    sembolsüz kalır, kullanıcı seçer. Mimari'nin bölgesi (ADR 8143) listeyi profilden okur: Gelişme ve Yerleşik konut
    alanı konut bölgesidir (PAİY 28/1-c), listenin öbür yeni kullanımları 28/1'in kat yüksekliği vermediği bölge.
13. **`cad.zoning.areas.assign` v1** (Kullanım ve yapılaşma koşulu): adalara ve elle alanlara (karar katmanındaki
    yolsuz çizilmiş alanlara da) kullanım ve koşul tek adımda yazılır. `use` profilin kodu; nesne kullanımın planın
    kademesindeki (sınırın `Seviye`'si, yoksa uygulama planı) MPYY alan sembolünü alır: projede saklanan seçim (ADR
    5040), yoksa tablo; ikisi de yoksa sembolü kalkar ve `use_without_symbol` uyarısı. Böylece adanın rengi katman
    stilinden değil kullanımından gelir. `order`, `floors`, `height`, `taks`, `kaks`, `front`, `side`, `rear` profilin
    alanlarına (`Nizam`, `KatAdedi`, `Hmax`, `TAKS`, `KAKS`, `OnCekme`, `YanCekme`, `ArkaCekme`) sayı yazımıyla yazılır:
    verilmeyen alana dokunulmaz, `null` alanı kaldırır. Sınırlar sözleşmenin var olan sayılarıdır (TAKS 0'dan büyük en
    çok 1, KAKS en çok 50, Hmax en çok 1000 m, kat 1–200; çekme 0 ile 100 m, bitişik nizamın yan çekmesi 0 olabilir).
    `signLayerId` verilirse koşulu verilen adaya o türden bağlı işareti yoksa İmar sembolü'nün Toplu'su gibi işaret
    konur (nizam, kat ya da ön ve yan çekme Yerleşim; TAKS ya da KAKS TAKS/KAKS; Hmax Yençok); bağlı işaret yeni
    değerleri izleyiciyle kendiliğinden gösterir (ADR 9378). Projenin kullanım listesi eskiyse profilin eksik
    kullanımları aynı adımda eklenir. Adım kullanım verilince “Kullanım”, yalnız koşulda “Yapılaşma koşulu”.
14. **Fırçalar** (Plan › İmar planı çiz): **Kullanım** (`tool.planUse`) ve **Yapılaşma koşulu**
    (`tool.planConditions`). Adanın içine tıklanır ya da basılı tutulup adaların üstünden geçilir; bırakınca geçilen
    bütün adalar tek komutla, tek geri alma adımıyla boyanır. Önizleme geçilen adaları koyu, imlecin altındakini açık
    doldurur; etiket adanın şimdiki ve sonraki kullanımını ya da koşullarını yazar (“Konut alanı → Park”,
    “A-3 · TAKS 0,30 → A-4 · TAKS 0,30”). Shift ile tıklanan adanın kullanımı ya da koşulları fırçaya alınır (biçim
    boyacısı). Kullanım listesi panelde ve komut satırında MPYY'nin lejant grupları başlığıyla ve her kullanımın
    yönetmelik rengiyle; kullanım adıyla, koduyla ya da tek kullanımın başladığı harflerle yazılır (`ilk` İlkokul
    alanı); Kullanımsız kaldırır. Yapılaşma koşulu'nda boş değer yazılmaz, `-` kaldırır; boş değerlerin yanında PAİY'nin
    uyguladığı söylenir (nizam yoksa ayrık 8/5; TAKS ayrık ve blokta en çok 0,40, KAKS verilip TAKS verilmemişse 0,60
    5/6; KAKS yoksa TAKS × kat, iki değer verilmişse çarpımı; kat ve yükseklik yoksa yol genişliğine göre 9; çekme
    yoksa ön 5, yan ve arka 3 m, 4 katın üstündeki her kat yan ve arkaya 0,50 m 23). Bu öntanımlılar yazılmaz.
    İşaretler (açık) koşulun işaretini etkin katmana koyar. Yol alanı grubu üç küçük düğme oldu (Plan yolu, Kavşak
    temizle, Refüj kapat); Orta hat grubun taşma menüsünde.

15. **Plan analizi: `cad.zoning.analysis` v1** (salt okunur; dördüncü dilim). Kurallar KentOS'un tablosudur
    (`catalog/v1/profiles/imar-plani-analiz.json`, her biri kaynağıyla); hesap karar alanlarındandır, hiçbir şey yazılmaz.
    - **Plan alanı** sınırınkidir (sınır parçası; yoksa profilin sınır katmanındaki alanlar; o da yoksa karar alanlarının
      toplamı). Ağırlık merkezi sınırın içinde olan karar alanı sayılır, dışındakiler `outside_plan` uyarısıyla
      söylenir. **Yol** planın karar alanlarının bıraktığı yer ile yol ve yaya yolu kullanımlı alanların toplamıdır
      (köşe kırıkları yoldadır); yol payı ona göre.
    - **Alan tablosu** plan raporlarının sırasıyla beş gruptur: Konut; Çalışma (ticaret, karma, turizm, sanayi, resmî ve
      belediye); Sosyal altyapı (eğitim, sağlık, sosyal ve kültürel, spor, ibadet); Açık ve yeşil alanlar (mezarlık
      dahil; semt spor EK-2'nin yeşil satırında olduğu için burada); Teknik altyapı ve ulaşım (yol dahil). Kullanımsız
      alan ayrı satırdır; paylar plan alanının.
    - **Nüfus** (MPYY formül vermez; plan raporlarının yolu): Σ alan × KAKS × konut payı / kişi başına inşaat alanı.
      KAKS yoksa TAKS × kat (PAİY 5/6); ikisi de yoksa alan nüfusa katılmaz ve adıyla söylenir (`far_missing`). Konut
      payı konut alanlarında 1, ticaret-konut ve ticaret-turizm-konutta 0,30 (MPYY m.21/10'un en çoğu). Net yoğunluk
      konuta düşen alanın (Σ alan × pay), brüt yoğunluk plan alanının hektarına.
    - **EK-2:** sütun ilçenin projeksiyon nüfusuyla (açıklama 1; komutun girdisi, yoksa planın ayarı), o da yoksa planın
      kendi nüfusuyla seçilir ve söylenir (`district_population_missing`); 500.001–500.999 tabloda yok, sonraki sütun
      alınır ve söylenir (`standards_gap`). Satırlar EK-2'nin birleşik hücreleriyle: anaokulu, ilkokul, ortaokul, lise
      grubu (lise, meslek, özel eğitim, halk eğitim; açıklama 3–5), ilçenin açık ve yeşil alanı (çocuk bahçesi, park,
      meydan, semt spor, botanik parkı, mesire, rekreasyon; açıklama 9), il bütününün eki (hayvanat bahçesi, kent
      ormanı, ağaçlandırılacak, fuar, hipodrom; açıklama 10), sağlık (özel sağlık dahil; açıklama 8), sosyal ve kültürel
      (MPYY lejantının bu grubundakiler, semt spor hariç), ibadet, teknik altyapı (yol ve otopark hariç). Gereken =
      nüfus × m²/kişi, ayrılan = satırın kullanımlarının alanı, fark = ayrılan − gereken; yuvarlanmaz.
    - **Yeşil alan:** kişi başına ilçe yeşili ve kamuya ait, DOP'a tabi olanların (çocuk bahçesi, park, meydan, semt
      spor) payı; %75'in altı kırmızıdır (açıklama 9). Genel “Yeşil alan” ve “Pasif yeşil alan” standarda sayılmaz.
    - **Yürüme mesafesi (MPYY m.12):** konut ve karma alanın ağırlık merkezi, kullanımın herhangi bir alanına (planın
      dışındakiler de) kuş uçuşu mesafe içindeyse hizmet alır; pay konut alanının alanıyla, dışında kalanlar adıyla.
      Satırlar: çocuk bahçesi, semt spor, aile sağlığı merkezi, kreş, anaokulu, ilkokul 500 m; ortaokul 1.000 m; lise
      2.500 m; cami 400 m (orta; küçük caminin 250 m'si büyüklük yazılmadığı için kullanılmaz); mescit 150 m.
    - **DOP tahmini:** yol ile AADHY m.14/2'nin kullanımlarının alanı / plan alanı; %45'i aşarsa `over` (3194 m.18).
      Gerçek DOPO kadastro parselleriyle hesaplanır; bu bir tahmindir.
    - Seçim verilirse yalnız o karar alanları; yol payı ve DOP verilmez, yürüme bütün plandaki donatıya bakar. İki yeni
      birim: m²/kişi (`area-per-person`) ve kişi/ha (`density`).
16. **Plan analizi paneli** (Plan › İmar planı çiz › Analiz, `map.planAnalysis`): Harita'nın yuvasında, Katmanlar'ın
    yanında bir sekme. Çizimin sürümü ya da seçim değişince komutu yeniden okur; seçili karar alanı varsa yalnız onlar
    (“Seçilen 2 karar alanı”), yoksa bütün plan. Bölümler katlanır: Alan dağılımı (grup ve kullanım satırları, alan ve
    pay, kullanımsız alan, yol payı), Nüfus ve yoğunluk, Donatı (EK-2; ayrılan / gereken), Açık ve yeşil alan, Yürüme
    mesafesi, DOP tahmini. Her bölümün başında formülü ve dayanağı yazar; eksik, aşım ve kullanımsız alan uyarı
    rengindedir; yürüme satırı ve KAKS'sız konut satırı dışarıda kalan alanları seçip gösterir. Panel hesap yapmaz;
    sayılar projenin biçimiyle (alan birimi, ondalık) yazılır, rakamlar kesilmez (ızgaranın ölçü satırı; uyarı renkli
    biçimi kite eklendi).
17. **Yol ızgarası: `cad.zoning.roads.grid` v1** (beşinci dilim): bir dikdörtgen üstünde yollar, `cad.zoning.roads.create`
    gibi yazılır, tek adım “Yol ızgarası”, adalar aynı adımda. Dikdörtgenin ilk kenarı köşeden `along`'a, öbür kenarı
    `depth` kadar solunda (eksi: sağında). İlk kenara paralel yollar `blockDepth + width`, dik yollar `blockLength +
    crossWidth` arayla: her tam ada yolların kenarları arasında ada boyu × ada derinliğidir (plan raporları adayı böyle
    ölçer). `edges` yoksa ilk yol kenardan bir ada ve yarım yol içeride, yalnız bütünüyle içeride kalan yol çizilir
    (plan sınırı dış adaların kenarıdır); `edges` ile dikdörtgenin her kenarında da yol vardır, son sıra kısa kalabilir.
    Araç (`tool.planRoadGrid`): köşe, ilk kenarın ucu, derinlik; üçüncü noktada yollar ve doğacak adalar komutun
    planından görünür (yol ve ada sayısıyla), derinlik sayı olarak da yazılır. Ada boyu ve derinliği (öntanımlı 100 ×
    40 m, aracın kolaylığı, kural değil), genişlik ve tür Yol'unkiyle ortak, kenarlarda yol panelde.
    **Eksen tutamakla düzenlenir:** yol bir çoklu çizgidir; seçilip ucu ya da köşesi tutamakla taşınınca adalar
    izleyiciyle aynı adımda yeniden çıkar (“Tutamaçla düzenle”), ayrı bir araç gerekmez.

18. **Parsellere böl: `cad.zoning.parcels.layout` v1** (altıncı dilim): ada cepheye dik şeritlerle bölünür, tek adım
    “Parsellere böl”. Cephe adanın dış halkasının verilen kenarı, yoksa yola bakan (kenarın ortası yol ekseninden yarım
    genişlik uzakta) en uzun kenar, o da yoksa en uzun kenar. Şeritler cephe genişliğinde: `spread` artığı eşit dağıtır
    (⌊uzunluk / cephe⌋ eşit parsel, hiçbiri cepheden dar değil), `last` son parsele verir, `separate` ayrı parsel yapar;
    iki sırada ada derinliğinin ortasından da bölünür (arka sıra öbür yola bakar). Parseller `parsel` katmanına (yoksa
    aynı adımda açılır) `cad.parcels.create`'in öznitelikleriyle (Ada, Mahalle, Pafta adadan; Nitelik Arsa; Parsel ve
    yazısı numara) yazılır; numara ada çevresinde saat yönünde (ön sıra cephe boyunca, arka sıra geri dönerek)
    kuzeybatıdaki parselden 1 (AADHY m.21; kuzeybatı ağırlık merkezinin y − x'i en büyük olan). Adanın önceki
    parselleri (ağırlık merkezi adada) aynı adımda kalkar. PAİY m.6'nın en küçük cephesi ve derinliği: konut ve ticaret
    için 6 m (≤ 4 kat; 4'ün üstündeki her kat +0,60; 10 kattan 12 m) artı nizamın istediği yan bahçeler (ayrık iki, ikiz
    ve blok bir, bitişik yok; 3 m, 4'ün üstündeki her kat +0,50), derinlik 13 m artı ön bahçe (`OnCekme`, yoksa 5 m);
    sanayi 30, akaryakıt 40 m. Tutmayan parsel `parcel_below_least` uyarısıyla numarasıyla söylenir, yine bölünür (köşe
    parselin fazladan ön bahçesi bu dilimde sayılmaz). Araç (`tool.planParcels`): imleç adanın üstündeyken parseller
    komutun planından görünür, tutmayanlar tehlike renginde; tık yazar; cephe, sıra, artık ve cephe kenarı (yola bakan
    en uzun ya da imlece en yakın) panelde.
19. **Yapı yaklaşma sınırı: `cad.zoning.setbacks.draw` v1** (yedinci dilim): her parselin sınırı içine çizilir, tek adım.
    Parsel `parsel` katmanının alanıdır; ada verilirse parselleri (ağırlık merkezi adada). Yola bakan kenar ön (köşe
    parselde iki), ilk önün karşısına bakan (dış normali ilk önünkiyle −0,5'ten küçük açı yapan) arka, kalanlar yan;
    yola bakmayan parselde en uzun kenar ön sayılır ve söylenir (cephesiz parsel olmaz). Mesafeler parselin ağırlık
    merkezinin içinde kaldığı adanın `OnCekme`, `YanCekme`, `ArkaCekme`'si, yoksa PAİY m.23: ön 5, yan ve arka 3 m ve 4'ün
    üstündeki her kat 0,50; bitişik nizamda yan 0 (ikiz ve blokta iki yan da çekilir: hangi yanın bitişik olduğu adada
    yazılı değil). Sınır parselin kenarlarının içe ötelenmesiyle kesilir (dışbükey parselde tam), `yapi-yaklasma`
    katmanına (yoksa aynı adımda açılır, kesik çizgi) kapalı çizgi olarak Ada ve Parsel'le yazılır, önceki sınır kalkar.
    Her parsel için yapılaşabilir alan ve TAKS × parsel alanı verilir; küçük olan geçerlidir (PAİY 20/3). Araç
    (`tool.planSetbacks`): parsele tık, Shift'le adanın bütün parselleri.
20. **Yol genişliği işareti yolla birlikte** (yedinci dilimin ikinci parçası): `cad.zoning.roads.create` ve
    `cad.zoning.roads.grid` `signLayerId` alır; her yolun İmar sembolü › Yol genişliği işareti yola bağlı olarak aynı
    adımda o katmana konur (çıktıda `signs`, tek geri alma). Yer yolun uçları ve planın öbür yol eksenleriyle
    kesişmeleri arasındaki en uzun parçanın ortasıdır (eşitlerde yolun başından ilki): işaret kavşağın üstüne değil,
    iki kavşak arasındaki yola düşer; yön yol boyuncadır, yazı dik okunur. Yol ve Yol ızgarası araçlarında
    “Genişlik yazısı” anahtarı (öntanımlı açık) işareti etkin katmana koydurur. Bağlı işaret yolun değerlerini izler
    (ADR 9378); yerini de izler (17 Aralık 2026): yolun ekseni bir adımda değişince (tutamak, düzenleme, hangi komut
    olursa) yola bağlı nokta yolun boyunun aynı payında, eksenin solundan aynı uzaklıkta kalır ve yolla döner (yazı dik
    okunur); çekirdeğin sembol izleyicisi yapar (`road_sign_follow.rs`), değişiklik adıma katılır, tek geri alma.
    Bunun için Yol'un koyduğu işaret düz yolda da boyunu (`symbolPlace`, 3,5 mm) yazar; boyu yazılı olmayan işaret
    (İmar sembolü'nün düz yola koyduğu) yerini izler, dönüşünü izlemez.
21. **İmar planı lejandı: `cad.zoning.legend` v1** (yedinci dilimin üçüncü parçası): planın lejandı tıklanan yere,
    yalnız plandakilerle. Satırlar karar alanlarının taşıdığı kullanımlardır (sayıları ve net alanları çıktıda);
    sıraları ve başlıkları Kullanım'ın paletininki (§12): sembolü olanlar sistem kitaplığındaki yerleriyle, kitaplık
    klasörünün adı (MPYY lejandının grubu) başlık olarak; sembolü olmayanlar profilin sırasıyla, bilinmeyen kod
    yazıldığı gibi, ikisi de “Diğer” altında. Her kullanım bir örnek alandır: kullanımın kademedeki alan sembolüyle
    çizilen çokgen (planda nasıl görünüyorsa öyle; sembolün işareti içine sığsın diye 8H × 7H, H kâğıtta 2,5 mm) ve
    adı. Nesneler “İmar lejandı” özniteliğini taşır; yeniden çizilen lejant eskisini aynı adımda kaldırır (ADR 9401
    §10'un kuralı, Renk planı lejandınınki). Araç (`tool.planLegend`, Plan › İmar planı › Lejant) lejandı Plan notları
    katmanına (yoksa etkin katmana) koyar; kullanım yoksa söyleyip çıkar.
22. **Yol düzenle: `cad.zoning.roads.edit` v1** (beşinci dilimin ikinci parçası): çizilmiş yollara yeni genişlik,
    tür ya da dönüş dairesi (0 kaldırır), tek adım “Yol düzenle”. Adalar adım sonunda çizilen yoldaki gibi izler (§8:
    eski ada en çok örtüştüğü yeni adada nesnesini ve kararını korur); yola bağlı genişlik işareti yeni değeri yazar
    (ADR 9378). Değişikliğin ne yaptığı yapılmadan söylenir: planın yeni adaları, biçimi değişen ada sayısı
    (`changedBlocks`: köşe noktaları eskilerinden birininkiyle aynı olmayan yeni adalar; düzenleme aynı kenarlardan aynı
    sayıları çıkarır) ve yeni genişliğin girdiği parseller (`parcels`, `parcels_cut` uyarısı: yeni adaların dışında
    kalan alanı öncekinden 0,01 m²'den çok artan parsel; önceden yola taşan parsel öbür yolun genişliğiyle sayılmaz).
    Parseller yeniden bölünmez (IMAR-06'nın kalanı). Değer değişmiyorsa hiçbir şey yazılmaz. Kilitli katmandaki bir
    yol bütünü reddeder. Araç (`tool.planRoadEdit`, Plan › İmar planı çiz › Yol düzenle) Yol'un genişlik seçimini
    paylaşır; imleç yolun üstündeyken yeni adalar kesik çizgiyle ve etiketinde “Taşıt yolu 15 → 20 m · 4 ada değişir ·
    2 parsele girer” görünür (parsele giriyorsa uyarı renginde); tık yazar, araç sıradaki yolu bekler. Plan analizi
    şeritte İmar denetimi ve Lejant'ın yanına geçti (İmar planı grubu).
23. **Paralel yol** (`tool.planRoadParallel`, beşinci dilimin üçüncü parçası): düz bir yolun imleç hangi yanındaysa o
    yanda, ekseni `derinlik + (yolun genişliği + yeni genişlik) / 2` ötede paralel yol: aradaki ada kenardan kenara
    `derinlik` derindir (Yol ızgarasının Ada derinliği, öntanımlı 40 m). Doğrusu boyunca imlecin iki yanındaki en
    yakın durakta biter: planın sınırının kenarı ya da başka bir yolun ekseni (orada kavşak olur); durak yoksa kaynak
    yolun boyu kadardır. Kırık ve kavisli yola paralel yol çizilmez, söylenir. Yeni komut yoktur: yol
    `cad.zoning.roads.create` ile yazılır (adım “Yol”, Yol'un genişliği, türü, dönüş dairesi ve genişlik yazısıyla);
    önizleme bırakacağı adaları komutun planından gösterir. Şeritte Yol düzenle ile bir açılır düğmededir (“Yol
    düzenle ▾”), Yol ve Izgara büyük kalsın diye.
24. **Çizgiden yol**: Plandaki yeri'nde nesneler seçiliyken Enter seçilen yeri hepsine tek adımda verir
    (`cad.zoning.parts.set`'e bütün kimlikler; Yol'da Yol aracının genişliği ve türüyle), seçim harcanır, araç kalır;
    seçim yoksa Enter aracı bitirir. Bir çizimin var olan yol eksenleri böyle bir kerede alınır. Yeni komut yoktur.
    Yolun bir yere varmayan ucunun söylenmesi kalan iştir.
25. **Planın ayarları: `cad.zoning.design.set` v1**: planın köşe kuralı, kişi başına inşaat alanı ve ilçenin
    projeksiyon nüfusu (0 kaldırır), tek adım “Planın ayarları”. Köşe kuralı hazır kuraldan (`preset`) ya da verilen
    kuraldan (`corners`) gelir; hazır kurallar §4.2'nin tablosudur (İstanbul BB Ulaşım Daire Başkanlığı 07.06.2012
    kararının satırları): tarihi 20 m'den dar yola bakan kenar 3 m, öbürü 5 m; yerlesik 15 m'den dar 3 m, öbürü 5 m;
    gelisme 20 m'den dar 5 m, öbürü 7 m (öntanımlı); calisma her yolda 12 m. Yeni kural adaları adım sonunda yeniden
    kırar (plan ayarlarını izler, §8; adalar nesnelerini ve kararlarını korur); çıktı ve plan ayarların yeni hâlini,
    kural hazır kurallardan biriyse adını, ada sayısını ve biçimi değişen ada sayısını verir (Yol düzenle'nin sayısı,
    `Document::plan_faces_by` ile yazmadan). Aralık dışı değer `invalid_plan_design` (planın kendi denetiminin sözü ve
    alanın yolu), planı olmayan proje `no_zoning_plan`. Arayüz: Plan analizi panelinin ilk bölümü “Planın ayarları”:
    Köşe kuralı (dört hazır kural; verilen kural “Planın kuralı” görünür), Kişi başına alan, İlçe nüfusu (binlik
    noktalarıyla yazılabilir, boş kaldırır); değişiklik hemen yazılır, analiz yeniden okunur, “ilçe nüfusu verilmedi”
    uyarısı nüfus verilince kalkar. Köşe başına istisna kalan iştir.
26. **Adım listesi** (plan/imar.md §3.3): Plan analizi panelinin başında, planın nerede durduğu, her adım bir satır ve
    onu yapan araç: Sınır (alanı; yoksa “Sınır çiz”), Yol (eksen sayısı; yoksa Yol ve Izgara), Ada (sayısı ve
    kullanımsızları; Kullanım), Yapılaşma (koşullu adalar / adalar; Yapılaşma), Parsel (sayısı; Parsel), Donatı
    (EK-2'nin eksik satırları). Bitmiş onay, yarım uyarı, başlanmamış daire işaretiyle. Boş çizimde de görünür: oradan
    başlanır (sihirbaz ve hoş geldin penceresi yok). Sayımlar ortak çekirdektedir (`zoning_steps::read`; sınır analizin
    sınırı, adalar karar alanları, yapılaşma KAKS, TAKS ya da kat adedi yazılı olan), panel saymaz; düğmeler araç
    komutlarını çalıştırır. Yeni ürün komutu yoktur (yalnız okur).
27. **Plan notları: `cad.zoning.notes.write` v1**: planın notları (plan hükümleri) çizimdeki not bloğudur: başlık
    “PLAN NOTLARI” ve notların tek çok satırlı yazısı (her not kendi satırında “n. not”, kutu genişliğinde sarılır).
    Notlar yazının `Not 1`, `Not 2`… özniteliklerinde durur ve oradan geri okunur (`zoning_notes::notes`): proje
    dosyasının biçimine yeni alan gerekmez (ADR 9404'ün donmuş şeması korunur). Yer `at`, yoksa eski bloğun, yoksa
    plan sınırının sağ üst köşesinin 2H doğusu; katman `layerId`, yoksa eski bloğun, yoksa profilin Plan notları
    katmanı. Yeniden yazılınca eski blok aynı adımda kalkar (ADR 9401 §10); boş liste bloğu kaldırır. Arayüz: Plan
    analizi › Plan notları: her not bir satır, en altta Yeni not; değiştirilen, boşaltılan (silinir) ya da eklenen not
    bütün listeyi tek adımda yeniden yazar; değişmeyen not hiçbir şey yazmaz.
28. **Boş plan ve sınırın doğrudan çizilmesi** (sahibin sözü, 17 Aralık 2026: “tıkladığınız yerde ada yok diyor, ada
    nedir ve nasıl oluşturulur”): Plandaki yeri › Sınır önce çizilmiş bir çizgi beklemez; çizgi olmayan yere tık sınırın
    köşesidir, Enter kapatır (en az üç), Geri tuşu son köşeyi alır, Esc bırakır; çokgen çizilir ve planın sınırı
    yapılır, tek adım “Plan sınırı” (`cad.entities.create` ve `cad.zoning.parts.set` bir grupta). Ada isteyen araçlar
    (Kullanım, Yapılaşma koşulu, Parsellere böl, Yapı yaklaşma sınırı) planda hiç ada yokken adanın ne olduğunu ve
    nasıl tanımlanacağını söyleyip çıkar; adanın dışına tıklanınca da Ada aracını gösterir.

29. **Ada: `cad.zoning.blocks.define` v1** (aynı gün, sahibin sözü: “ada nedir ve nasıl tanımlanır sen anlamıyorsun,
    burada ada tanımlama nerede”): ada elle de tanımlanır. Çizgilerin (yol kenarları, parsel sınırları, kapalı bir
    çizgi) kapattığı bölgenin içine tık, `cad.entities.boundary`'nin bulduğu bölgeyi (içteki kapalı çizgiler delik)
    planın Karar alanları katmanına `Ada` numarasıyla yazar; orada karar alanıdır ve Kullanım, Yapılaşma koşulu,
    Parsellere böl, Plan analizi ona yoldan çıkan adaya çalıştığı gibi çalışır. Numara verilen (1–20 karakter), yoksa
    karar alanlarının en büyük tam sayı numarasının bir fazlası, o da yoksa 1. Zaten ada olan yere tık
    `already_a_block` (numarası söylenir); çizimde planın katmanları yoksa aynı adımda açılır (ilk yolun açtığı gibi).
    Adanın plandaki yeri yoktur (yolların izleyicisine girmez): elle tanımlanan ada yol değişince değişmez. Araç
    (`tool.planBlock`, Plan › İmar planı çiz › Ada, Yol'un yanında büyük düğme): imleç altındaki bölge “Ada 3 ·
    10.000 m²” ile gösterilir, ada olan yerde “Zaten ada · Ada 7”; Ada no yazılırsa sıradakine o verilir. Şeritte
    grup sekiz düğmede kalsın diye Parsellere böl ile Yapı yaklaşma sınırı “Parsel ▾” altına geçti.
30. **Yol ağı üstünden yürüme** (`cad.zoning.analysis`'in `walking: network` seçeneği; öntanımlı kuş uçuşu, bugünkü
    sonuçlar değişmez): ağ planın yol eksenleridir, kesiştikleri ya da değdikleri yerde bölünür. Konut alanının
    ağırlık merkezi ağın en yakın noktasına düz girer (kendi adasının içinden), yollar boyunca en kısa yoldan
    (Dijkstra) gider, donatı alanına cephe aldığı bir yoldan çıkar: alanın eksene uzaklığı yarım yol genişliğinden
    (ve 1 mm hesap payından, `FRONT_TOLERANCE`) çok değilse; başka bir adanın içinden kestirme yoktur. Çıkış adayları
    ağın düğümleri, alanın köşelerinin parçalar üstündeki ayakları ve parçaların alan kenarlarıyla kesişmeleridir
    (bir parçanın çokgene en yakın noktası bunlardan biridir). Yola cephesi olmayan donatıya ulaşılamaz. Yolu olmayan
    planda kuş uçuşu ölçülür, `walking_no_roads` uyarısıyla. Çıktıda `walkingMeasure: network`. Plan analizi ›
    Yürüme mesafesi'nde “Ölçü: Kuş uçuşu / Yol ağı üstünden” seçimi (panelin seçimi, çizime yazılmaz). Yaya yolları
    planın yolu olarak çizildiyse ağa girer.
31. **Kesilen parseller yol kenarına kırpılır** (`cad.zoning.roads.edit`'in `trimParcels` seçeneği): yeni genişliğin
    girdiği parseller aynı adımda yeni adalara kırpılır (her birinin adaların içinde kalan en büyük parçası; numarası
    ve öznitelikleri kalır); yolun bütünüyle aldığı parsel olduğu gibi kalır, adıyla söylenir. Çıktı ve plan
    `trimmed`; kırpılacak parsel kilitli katmandaysa bütün iş reddedilir. Yol düzenle aracında “Parselleri kırp”
    anahtarı (öntanımlı açık). Parseller yeniden bölünmez: cephe ve derinlik ölçüleri değişen parsel Parsellere böl'le
    yeniden bölünür.
32. **Adaları numarala: `cad.zoning.blocks.number` v1** (AADHY m.21: düzenleme sahasının kuzeybatısından saat yönünde,
    mahallenin son ada numarasından devam): “saat yönünde” sabit bir kurala çevrildi: adaların ağırlık merkezleri,
    alanlarıyla ağırlıklı ortak merkezlerinin çevresinde, en kuzeybatıdaki adadan (kuzey eksi doğu en büyük) başlayarak
    saat yönündeki açılarına göre; aynı yöndekilerden merkeze yakın olan önce, sonra çizimin sırası. `after`
    mahallenin son numarasıdır (kadastronun izleme cetvelinden, TKGM 2025/4 m.17; numaralar planındır). `Ada`
    özniteliği yazılır, numarası zaten öyle olan ada değişmez; kilitli katmandaki ada bütünü reddeder. Araç: Ada ›
    “Adaları numarala · son ada no” alanına yazılan sayı bütün adaları ondan sonra numaralar.
33. **Parsellere böl hedef alanla** (`cad.zoning.parcels.layout`'un `area` seçeneği): bir parselin alanı verilince
    cephe kullanılmaz; şerit kesimleri adanın o çizgiye kadarki alanının k × sıra × alana (eşit dağıtımda k × toplam
    / n'ye) eriştiği yerdedir, aralık 64 kez ikiye bölünerek bulunur (adanın alanı çizgiyle artar). Artık kuralları
    (eşit, son, ayrı) aynıdır; düzgün olmayan adada eşit alanlı parsellerin cepheleri eşit değildir. Alan 0'dan büyük,
    en çok adanın bir sırası kadardır. Araç: Parsellere böl › Parsel alanı (boşsa cepheyle).
34. **Köşe parseli** (Planlı Alanlar İmar Yönetmeliği m.6/2: köşe parselde yol yanındaki yan bahçe yerine ön bahçe
    mesafesi alınır): Parsellere böl iki kenarı yola bakan parseli (Yapı yaklaşma sınırı'nın ölçüsüyle: kenar ortası
    eksenden yarım genişlik, 5 cm) köşe parseli sayar; en küçük cephesi ayrık nizamda ön + yan + 6 m (2–4 katta 14 m),
    ikiz ve blokta ön + 6 m, bitişikte 6 m; uyarı iki ölçüyü de söyler (“12 m, köşe parselde 14 m”). `cornerWider`
    (Parsellere böl › Köşe parseli geniş) cephe kipinde yola bakan uçtaki şeridi ön bahçe − yan bahçe kadar genişletir;
    kalan uzunluk artık kuralıyla bölünür.
35. **İkiz ve blokta bitişik yan** (Yapı yaklaşma sınırı): blok nizamlı adada parselin adanın başka bir parseliyle
    ortak yan kenarı bitişiktir (0); uçtaki parsel (blok başı) dış yanında yan bahçe alır, PAİY m.6'nın blok başı
    cephesiyle tutarlı. İkiz nizamda parseller numaralarıyla eşleşir (1 ile 2, 3 ile 4 …; programın kuralı, Parsellere
    böl'ün numaralamasıyla eşler yan yanadır) ve eşlerin ortak yan kenarı 0'dır. Ortak kenar: kenarın ortası öbür
    parselin bir kenarı üstünde (1e-6 m). Arka arkaya iki parselin ortak kenarı arkadır, çekilir.
36. **Bir yola bir yazı**: aynı genişlik ve türdeki bir yolu ucundan dümdüz sürdüren yol (yönleri 1°'den az sapar,
    `STRAIGHT_ON`), orada üçüncü bir yol buluşmuyorsa ikinci bir genişlik yazısı almaz; öbür yolun yazısı (bağlı ya da
    aynı adımda konan) ikisinindir. Parça parça çizilen yol tek yazı taşır; kavşakta, dönemeçte ya da genişlik veya
    tür değişince yol yazısını alır.
37. **Bölünen adanın numarası** (TKGM 2025/4 m.13/1): yol bir adayı bölünce eski nesne (en çok örtüşen parça) numarasını
    korur; ayrılan yeni parça kararı alır ama numarayı almaz: sayısal numara yerine planın sıradaki numarası (adaların
    ve elle alanların en büyük tam sayı numarasının bir fazlası) yazılır, sayısal olmayan numara kopyalanmaz. Böylece
    iki ada aynı numarayı taşımaz. Yönetmeliğin “eski numara parsel sayısı en çok olan parçada kalır” kuralı (örtüşme
    yerine parsel sayısı) kalan iştir.
38. **Çıkmaz yol uyarısı** (MPYY m.26/6-ç: taşıt dönüş kurbu olmadan çıkmaz yol açılamaz; kurbun ölçüsü verilmez):
    Yol, planın sınırı varken ucu başka bir yolun eksenine ya da plan sınırına kendi yarı genişliği içinde varmayan,
    dönüş dairesi olmayan taşıt ya da servis yoluna `plan_road_dead_end` uyarısı verir; yol yine çizilir. Yaya ve
    bisiklet yolu ile sınırı olmayan plan (kenarı yollarının bittiği yerdir) uyarı almaz; Yol ızgarası'nın yolları
    dikdörtgeninde bittiği için uyarı onun yazımında verilmez. Çizgiden yol (`cad.zoning.parts.set`) aynı denetimi
    yapar: yol olan çizgilerin her biri planın öbür yollarıyla ve birbiriyle karşılaştırılır.
39. **Silinen adanın söylenmesi:** Yol, Paralel yol ve Yol düzenle, yazdıkları adımda kararı (kullanımı) olan bir
    adayı ya da alanı kaldırırsa iletileri onu adıyla söyler (“Kararıyla kalkan ada: Ada 105, İlkokul alanı.”) ve
    uyarı düzeyine geçer; adım geri alınabilir. Bu aracın iletisidir: komutun çıktısı değişmez (izleyici kaldırılan
    adayı adımın sonunda siler, §2).
40. **Bölünen adanın numarası parseli çok olan parçada** (TKGM 2025/4 m.13/1): yol bir adayı bölünce eski ada
    nesnesi (kimliği, numarası, kararının kimliği) içinde eski adanın parsellerinden en çoğunu tutan parçaya gider;
    parsel sayısı eşitse ya da parsel yoksa örtüşmesi çok olana (§37). Parsel, planın parçası olmayan, `Parsel`
    numarası taşıyan çokgendir; hangi parçada olduğu dış halkasının ağırlık merkezinden bilinir. Sıradaki numarayı alan
    parçanın parselleri (`Ada`'sı eski numara olanlar) aynı adımda yeni numarayı alır; adım geri alınınca hepsi döner.
41. **Değince bitir:** Yol'un Öznitelikler'inde “Değince bitir” anahtarı vardır (kısa adı B). Açıkken ilkinden sonraki
    nokta bir yolun eksenine (kendi ya da o yolun yarı genişliğinden, hangisi büyükse, yakın) ya da plan sınırına
    (kendi yarı genişliğinden yakın) değerse yol o noktada yazılır, Enter gerekmez; boşa tık köşe ekler. Değme ölçüsü
    çıkmaz yol uyarısınınkiyle aynıdır (`zoning_roads::meets_plan`). Plan, öntanımlının gerçek pencerede denenmeden açık
    yapılmamasını ister: öntanımlı kapalıdır. Araç işidir: komut aynı `cad.zoning.roads.create`'tir; Python, MCP ve
    ajan yolu noktalarıyla verir.
42. **Kırık yola paralel yol:** Paralel yol kırık (köşeli) yola da paralel çizer: imlecin yanı yolun ona en yakın
    parçasına göre bulunur; yeni eksen yolun bütün ekseninin ötelenmişidir (köşeler gönye, sivri köşe pahlı; ortak
    geometri çekirdeğinin ötelemesi), uçları dümdüz sürer ve imlecin iki yanında en yakın durduran yerde (plan sınırı ya
    da başka yolun ekseni) kesilir. Kavisli (bükümlü) yola paralel yol çizilmez, araç söyler. Araç işidir: komut aynı
    `cad.zoning.roads.create`'tir.
43. **Analizi çizime işaretle: `cad.zoning.marks.write` v1:** Plan analizi'nin dışarıda bıraktığı konut alanları
    (bir yürüme kuralının `unserved`'ı, KAKS'sız konut `population.withoutFar`) çizimde kalıcı işaret alır: alanın her
    dış halkası boyunca kapalı çizgi ve içinde satırları, dışında kaldığı her yürüme mesafesi kuralların sırasıyla
    (“İlkokul 500 m dışında”), KAKS'ı yoksa “KAKS yok”. Satırlar 1,5H arayla, ortaları alanın ağırlık merkezinde
    (merkez dışarıdaysa kenarlardan en uzak noktada); H yazı yüksekliğidir (öntanımlı 2,5 kâğıt mm). Hesap analizin
    kendisidir (`zoning_analysis::analyse`): işaret komutu yeniden hesaplamaz, panel ve kanallar aynı sonucu yazar.
    Nesneler “Plan analizi” özniteliğini taşır; yeniden işaretlenince eskiler aynı adımda kalkar (docs/adr/9401 §10);
    dışarıda kalan yoksa yalnız eskiler kalkar, eski de yoksa hiçbir şey yazılmaz, adım açılmaz. Panelde Plan
    analizi › Yürüme mesafesi'nin başında “Çizimde: Dışarıda kalanları işaretle” (panelin ölçüsüyle, Plan notları
    katmanına; yoksa etkin katmana). Çizgi ada sınırının içindedir (§48).
44. **Yay eksenli yol araçta:** Yol'da Yay (A) açıkken sonraki parçalar, önceki parçaya teğet yaydır: yalnız bitiş
    noktası tıklanır; büküm, teğetle kirişin arasındaki açının yarısının tanjantıdır (bir sonraki yay bu yayın bitiş
    teğetinden sürer). İlk parça düzdür (teğeti yoktur); geriye dönen nokta (teğetle 178°'den çok açı) alınmaz, araç
    söyler. Önizleme yayı çizer, uzunluk yay boyudur; komut aynı `cad.zoning.roads.create`'tir (`bulges`), Python,
    MCP ve ajan yolu bükümleriyle verir. Kavisli yola paralel yol hâlâ çizilmez.
45. **Kavisli yola paralel yol:** Paralel yol yaylı yola da paralel çizer: yeni eksen yolun bütün ekseninin
    bükümlü ötelemesidir (ortak geometri çekirdeğinin `offset_bulge_path`'i; yay aynı merkezli yaydır), uçları
    teğetleri boyunca dümdüz 20 km sürer ve imlecin iki yanında en yakın durduran yerde kesilir; kesilen yayın bükümü
    kalan açısındandır. Durduranlar plan sınırı ile öbür yolların eksenleridir; yaylı yolun ekseni yayı boyunca
    durdurur. Yayın içinde ada derinliği yayın yarıçapını aşarsa paralel yol çizilmez, araç söyler. Aynı doğrultuda
    süren düz parçalar tek parçadır (gereksiz köşe yazılmaz). Uzatma 20 km'dir: daha uzunu yer ölçüsünün son
    basamaklarını yitirir (10⁶ m'de dört basamak), sınamada fazladan köşe olarak görüldü.
46. **Yolun enkesiti: kaldırım, refüj, bisiklet şeridi** (ilk adım: öznitelikler). Kaynaklar: kaldırımın ölçüsü
    Yaya Yolları ve Kaldırımların Tasarım Kuralları Hakkında Yönetmelik'te (RG 07.11.2023/32362, yürürlük 01.07.2024)
    Ek-2 Tablo-1'dedir: yol sınıfına (sokak, cadde, bulvar) ve çevreye göre 2,25–5,50 m, en darı konut alanında sokak
    2,25 m; bisiklet şeridi Bisiklet Yolları Yönetmeliği m.4/8 ve Ek-1'e göre tek yönde en az 1,30 m, emniyet mesafesi
    ayrıca (araştırma notu `docs/research/2026-12-16-imar-plani-geometri-hesap.md` §1.3, `…-mekansal-planlar.md` §3.2).
    `cad.zoning.roads.edit` `sidewalk` (her yandaki kaldırım), `median` (ortadaki refüj), `cycle` (her yandaki bisiklet
    şeridi) alır; yolun öznitelikleri `Kaldirim`, `Refuj`, `BisikletSeridi`'dir, 0 kaldırır. İki kaldırım, refüj ve iki
    şerit taşıt yoluna yer bırakmalıdır (yoksa `plan_road_width`); 2,25 m'den dar kaldırıma `sidewalk_narrow`, 1,30
    m'den dar şeride `cycle_narrow` uyarısı. Tablonun sınıf ve çevre ayrımı program tarafından sorulmaz (yolun
    kademesi tutulmaz, §5): en darı uyarının eşiğidir. Yol düzenle'de Kaldırım, Refüj ve Bisiklet şeridi alanları
    (boş: yolun kendi değeri). Adalar değişmez: yolun genişliği blok kenarları arasıdır. Kalan: e-Plan'ın istediği
    kapalı alanlar (kaldırım ve refüj çokgenleri) ve Yol'un kendi alanları.
47. **Yol alanları: `cad.zoning.roads.areas` v1** (e-Plan kaldırımı ve refüjü kapalı alan ister; çizgi hatadır, araştırma
    notu `docs/research/2026-12-16-imar-plani-turkiye-pratigi.md`). Alanlar yolların enkesitinden (§46) çizilir, ayrı
    bir veri değildir:
    - **Kaldırım** adanın çevresidir: adanın bir yola bakan her kenarı (ortası eksenden yarı genişlik kadar uzakta,
      milimetreyle) o yolun kaldırımı kadar dışarı ötelenir; hiçbir yola bakmayan ama bir yolun yarı genişliği ve
      kaldırımı içinde kalan kenar (köşe kırığı) en geniş böyle kaldırım kadar; plan sınırındaki kenar kalır. Ardışık
      ötelenen kenarlar doğrularının kesiştiği yerde buluşur, yay aynı merkezli yaydır (ortak çekirdeğin
      `geom::space::moved_ring`'i, mahallerin yöntemiyle aynı; dışa açıldı). Kaldırım bu halkanın adadan arta
      kalanıdır. Bordür köşesi böylece ada köşesinin kaldırım kadar ötesidir (araştırma notunun eş merkezli kuralı).
    - **Refüj** yolun ekseni çevresinde refüj genişliğinde şerittir, öbür yolların şeritleri (kendi genişlikleri,
      uçları en geniş yolun yarısı kadar uzatılmış) çıkarılır: kavşakta açılır, T kavşağında yan yolun genişliğince.
    - Halkalar saat yönünün tersine, en alt köşeden; parçalar en alt köşelerine göre; önce kaldırımlar (ada sırası),
      sonra refüjler (yol sırası). Nesneler “Yol alanı” (kaldırım, refüj) özniteliğini taşır; yeniden çizilince
      eskiler aynı adımda kalkar. Bisiklet şeridinin kapalı alanı çizilmez (e-Plan istemez; şerit öznitelik kalır).
    - Şeritte Plan › İmar planı › Yol alanları (`map.planRoadAreas`): planın yol katmanına (yoksa etkin katmana).
    Yol değişince alanlar kendiliğinden izler (§50). Kalan: e-Plan sınıf adları (PlanGML XSD'si bekleniyor).
48. **İşaret çizgisi ada sınırının içinde:** Analizi çizime işaretle'nin çizgisi alanın halkasından yazı
    yüksekliğinin yarısı kadar içeridedir (ortak çekirdeğin `moved_ring`'iyle, her kenar aynı uzaklıkta); ada sınırının
    üstüne düşüp görünmez olmaz. Alan buna dar gelirse (ötelenen bir kenar ters dönerse) halkanın kendisi çizilir.
49. **Köşe başına istisna: öneri, sahibin kararını bekler.** Köşe kuralı bugün planındır (§25): her köşe, baktığı
    iki yolun genişliğine göre kuralın ölçüsünü alır. Bir köşeye başka ölçü vermenin üç yolu tartıldı:
    - **A. Yolun özniteliği** `KoseOlcusu` (m; 0 köşesiz): bu yola bakan kenarların ölçüsü kuralın yerine geçer.
      Öznitelik serbest olduğu için `.kcad` şeması değişmez (ADR 9404 korunur); çekirdeğin `PlanRoad`'ına isteğe
      bağlı bir alan, Yol düzenle'ye bir değer. Kabadır: yolun bütün köşeleri birlikte değişir.
    - **B. Köşe istisnası nesnesi:** kavşağın köşesine konan bir nokta (planın yeni parçası “köşe”) ölçüsüyle; adalar
      yeniden kırılınca o noktaya en yakın köşe onun ölçüsünü alır. Tam köşe başınadır, ama `PlanPart`'a yeni değer
      belgenin paylaşılan şemasına yeni alandır: ADR 9404 §3'e göre adlı zorunlu uzantı (`kentos.zoning-corners`),
      iki okuyucunun listesi ve iki örnek dosya ister.
    - **C. Adanın özniteliği** (köşenin sırası ve ölçüsü): ada nesnesi izleyiciyle korunur, ama ada biçim değişince
      köşelerin sırası kayar; istisna yanlış köşeye geçer. Seçilmez.
    Öneri: önce A (şemasız, hemen yapılabilir, çoğu istisna bir yolun bütününe ilişkindir: tarihî doku, dar sokak),
    tam köşe başına gerekirse B uzantıyla. Karar sahibindir; verilene kadar madde açık kalır.
50. **Yol alanları yolu izler:** alan hesabı ortak çekirdektedir (`ops::plan_road_areas`; komut ve izleyici aynı
    işlevi çağırır). Belgenin izleyicisi, adaların izleyicisinden hemen sonra (`follow_into`): adım planın bir parçasını
    değiştirdiyse ve çizimde “Yol alanı” taşıyan nesne varsa alanları yeni adalardan ve yolların enkesitinden yeniden
    hesaplar; n'inci kaldırım nesnesi n'inci kaldırımı, n'inci refüj n'inci refüjü alır (nesneler ve kimlikleri
    kalır), fazlası ilk alanın katmanına eklenir, eksik kalanı silinir; hepsi aynı geri alma adımındadır. Kilitli
    katmandaki alanlara dokunulmaz. Alan çizilmemişse izleyici hiçbir şey yapmaz (yalnız plan değişen adımda tek tarama).
51. **Kutu yöntemi (düzensiz ada):** `cad.zoning.parcels.layout`'un `method: box`'ı (araştırma notunun §11.4 tarifi;
    hesap çekirdekte `ops::parcel_box`): parça, en küçük alanlı döndürülmüş kutusunun (çekirdeğin `min_area_box`'ı)
    uzun kenarına dik, kutunun ortasından ikiye kesilir; yarılardan biri yola en az cephe (`frontage`) kadar çıkmıyorsa
    kesim çeyrek döner (uzun kenar boyunca), o da olmuyorsa parça bölünmez; parça hedef alanın (`area`, gerekir) iki
    katından küçük kalınca durur. Parçalar sırayla kesilir (kuyruk); rasgele kaydırma yoktur, aynı ada aynı parselleri
    verir. Numara: parselin en uzun yol cephesinin ortasının ada halkasındaki yerine göre saat yönünde, kuzeybatıdaki
    parselden (AADHY m.21'in sırası). PAİY m.6 denetiminde kutu parselinin cephesi yola bakan boyu, derinliği alanının
    cepheye oranıdır. Parsellere böl › Yöntem: Şerit ya da Kutu. Yola hiç bakmayan ada reddedilir. İskelet yöntemi
    §54'tedir.
52. **Üç noktalı yay:** Yol'un Yay seçeneği üç kiplidir (A ile döner): kapalı, teğet (§44), üç nokta. Üç noktada
    bir noktadan sonraki ilk tık yayın geçeceği noktadır (köşe değildir), sonraki tık bitişi; büküm üç noktadan açısız
    hesaplanır (çekirdeğin `bulge_via`'sı, ADR 0288). Üç nokta bir doğru üstündeyse araç söyler ve bitişi almaz; Esc önce
    geçiş noktasını kaldırır. İlk parça da üç noktalı olabilir.
53. **Kullanımın etkisi imlecin yanında:** Kullanım fırçası imlecin altındaki adaya seçilen kullanım verilirse plana
    ne olacağını etiketinde söyler: nüfus değişirse “Nüfus a → b kişi”, dengesi değişen EK-2 satırları (ilk üçü,
    “İlkokul: 1.200 m² eksik → 8.300 m² fazla”), kişi başına yeşil alan. Hesap analizin kendisidir
    (`zoning_analysis::what_if`: bütün planın analizi bugün ve o adanın kullanımı başka okunarak); ada, kullanım ya da
    çizim değişince yeniden hesaplanır. Fırçanın ada bulamadığında söylediği iletinin eksik noktası da düzeldi.
54. **İskelet yöntemi (her parsel yola):** `cad.zoning.parcels.layout`'un `method: skeleton`'ı (araştırma notunun §11.3
    tarifi; hesap çekirdekte `ops::parcel_skeleton`, iskelet çatının iskeletidir: `geom::roof_skeleton`). Yola bakan her
    kenar adanın içine aynı hızla yürür, bakmayan (plan sınırı) durur; her yol kenarının iskelet yüzü onun şerididir.
    Aynı yola bakıp 30°'den az dönen ardışık kenarlar tek cephedir (köşe kuralının yol dönemeci ölçüsü, §4). İki cephe
    sola dönen bir köşede buluşunca köşe geniş yola verilir; genişlikler eşitse uzun cepheye, o da eşitse halkada önce
    gelene. Köşeyi kaybeden şerit, köşenin köşegeninin öbür ucundan kendi cephesine dik kesilir ve köşe tarafı kazanana
    geçer (tarifin “köşeyi dikleştir” adımı): köşe parseli dik kenarlı olur, iki yola bakar. Dikmenin ayağı kaybedenin
    kenarından taşıyorsa ya da kenarın öbür ucunun kaybettiğini aşıyorsa o köşe dikleşmez. Her şerit, cephesinin kendisine
    kalan boyunca `frontage` aralıkla cepheye dik kesilir; artık şerit yöntemindeki gibi paylaştırılır, `cornerWider`
    köşeyi alan uçları köşe parselinin fazlası kadar genişletir. Yola çıkmayan parça en uzun ortak kenarlı komşusuna
    katılır. Kırık ya da yuvarlatılmış köşe (yola bakmayan, iki yol kenarı arasında sola dönen kenar; uçları keskin
    köşeden planın köşe kuralının en büyük ölçüsünden uzak değil, yay ise iki kenara teğet ve yarıçapı o ölçüyü
    aşmıyor) iskelet için keskin köşeye döner, parseller sonunda adaya kesilir: köşe parseli kırığı kaybeder (tarifin
    örneğindeki gibi). Öbür yaylar dışlarından düz kenarlarla sarılır. Numara ve PAİY m.6 denetimi kutu yöntemindeki
    gibidir; cephe parselin kendi cephesi boyunca ölçülür. Retler: parsel alanı verilirse (iskelet cepheyle böler),
    cephe 0 ya da eksiyse, ada delikliyse, yola hiç bakmıyorsa, yola bakan kenar bakmayanla bir doğru üstünde sürüyorsa
    (çekirdeğin iskeleti bu durumu reddeder, araştırma notunun §11.6'sı), 500 parseli aşarsa. Parsellere böl › Yöntem:
    Şerit, Kutu ya da İskelet; İskelet'te Parsel alanı, Sıra ve Cephe kenarı ayarları gizlenir. Kalan: eşit alan
    (tarifin 7. adımı), en çok derinlik (iç alan bırakmak) ve köşeye tıklayınca öbür yola geçirmek.

## Modüller ve kanallar

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Yollardan ada çıkarmak (`planBlocks`) | yok: imar planı Harita'nın işidir; vaziyet planı parsel aracını kullanır | var | yok: Yol modülü mühendislik koridoru tasarlar, imar planı çizmez | yok: CBS'de imar verisi veritabanındaki tipli katmandadır; çizim nesneleri CBS proje dosyasına yazılmaz |
| `planPart` ve `design`'ın `.kcad`'de okunup yazılması | var: ortak çekirdek | var | var | var: ortak çekirdek okur; CBS projesi çizim nesnesi yazmaz |

| İkinci dilimin işi | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| İzleme (adalar yollarla aynı adımda) | var: ortak çekirdek; rolü olan nesne yoksa hiç koşmaz | var | var: ortak çekirdek | var: ortak çekirdek |
| `cad.zoning.roads.create`, `cad.zoning.parts.set` | yok: komut Harita'nın işidir (`mod-map`) | var | yok: Yol modülü koridor tasarlar | yok: CBS'de çizim nesnesi proje dosyasına yazılmaz; imar verisi tipli katmandadır |
| Yol ve Plandaki yeri araçları, İmar planı çiz grubu | yok | var: Plan sekmesi | yok | yok |

| Üçüncü dilimin işi | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| MPYY'nin kullanım listesi (`imar-plani` profili, sembol tablosu) | var: bölge (ADR 8143) listeyi profilden okur | var | yok: Yol modülü imar kararı yazmaz | var: profil CBS'nin tipli katmanına da uygulanır, değer listesi aynı |
| `cad.zoning.areas.assign` | yok: komut Harita'nın işidir (`mod-map`); vaziyet planı imar kararını okur, yazmaz | var | yok | yok: CBS'de karar alanının değerleri tipli katmanın satırıdır, düzenleme oturumuyla yazılır |
| Kullanım ve Yapılaşma koşulu araçları | yok | var: Plan › İmar planı çiz | yok | yok |

| Dördüncü dilimin işi | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| `cad.zoning.analysis` (salt okunur) | yok: vaziyet planı tek parseli çizer, planın donatısını hesaplamaz | var | yok | yok: CBS'de imar verisi tipli katmandadır; analizi oradaki sorgular ve raporlar yapar |
| Plan analizi paneli ve Analiz düğmesi | yok | var: yuvada, Plan › İmar planı çiz | yok: Yol modülü imar planı çizmez | yok: çizimin karar alanlarını okur |

| Beşinci dilimin işi | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| `cad.zoning.roads.grid` ve Yol ızgarası aracı | yok: imar planı Harita'nın işidir | var: Plan › İmar planı çiz | yok: Yol modülü koridor tasarlar | yok: CBS'de çizim nesnesi proje dosyasına yazılmaz |
| `cad.zoning.parcels.layout` ve Parsellere böl aracı | yok: vaziyet planı tek parseli alır, bölmez | var: Plan › İmar planı çiz | yok | yok: CBS'de parsel verisi tipli katmanın satırıdır |
| `cad.zoning.blocks.number` (Ada › Adaları numarala) | yok | var | yok | yok |
| `cad.zoning.blocks.define` ve Ada aracı | yok: imar planı Harita'nın işidir | var: Plan › İmar planı çiz › Ada | yok | yok: CBS'de ada tipli katmanın satırıdır |
| Sınırın doğrudan çizilmesi (Plandaki yeri › Sınır) | yok | var | yok | yok |
| `cad.zoning.notes.write` ve Plan notları (Plan analizi paneli) | yok: Mimari'nin notları paftadadır | var: Plan analizi › Plan notları | yok | yok |
| Adım listesi (Plan analizi panelinin başı) | yok | var: Plan analizi | yok | yok |
| `cad.zoning.design.set` ve Planın ayarları (Plan analizi paneli) | yok: imar planı Harita'nın işidir | var: Plan analizi › Planın ayarları | yok | yok: CBS'de imar planı yollarından çizilmez |
| Paralel yol aracı (`cad.zoning.roads.create`'i çağırır) | yok: imar planı Harita'nın işidir | var: Plan › İmar planı çiz › Yol düzenle ▾ | yok: Yol modülünün yolu koridordur | yok |
| `cad.zoning.roads.edit` ve Yol düzenle aracı | yok: imar planı Harita'nın işidir | var: Plan › İmar planı çiz | yok: Yol modülünün yolu koridordur, enkesitle düzenlenir | yok: CBS'de çizim nesnesi proje dosyasına yazılmaz |
| `cad.zoning.legend` ve Lejant aracı | yok: Mimari'nin lejantları kendi işinindir (Renk planı, Malzeme) | var: Plan › İmar planı | yok | yok: CBS'de lejant katman stilinden gelir |
| `cad.zoning.roads.areas` ve Yol alanları düğmesi | yok: imar planı Harita'nın işidir; Mimari'nin vaziyet planı yolu çizmez | var: Plan › İmar planı | yok: Yol modülünün kaldırımı enkesitin parçasıdır, koridorla çizilir | yok: CBS'de çizim nesnesi proje dosyasına yazılmaz |
| `cad.zoning.marks.write` ve Dışarıda kalanları işaretle (Plan analizi paneli) | yok: vaziyet planı planın donatısını hesaplamaz | var: Plan analizi › Yürüme mesafesi | yok: Yol modülü imar planı çizmez | yok: CBS'de analiz tipli katmanın sorgusudur; çizim nesnesi proje dosyasına yazılmaz |
| `cad.zoning.setbacks.draw` ve Yapı yaklaşma sınırı aracı | yok: Mimari'nin yapı yaklaşma sınırı kendi vaziyet planındadır (imar durumu) | var: Plan › İmar planı çiz | yok | yok |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python | var | `kentos.cad.zoning.roads.create`, `kentos.cad.zoning.roads.grid`, `kentos.cad.zoning.parcels.layout`, `kentos.cad.zoning.setbacks.draw`, `kentos.cad.zoning.legend`, `kentos.cad.zoning.roads.edit`, `kentos.cad.zoning.design.set`, `kentos.cad.zoning.notes.write`, `kentos.cad.zoning.blocks.define`, `kentos.cad.zoning.blocks.number`, `kentos.cad.zoning.parts.set`, `kentos.cad.zoning.areas.assign`, `kentos.cad.zoning.analysis`, `kentos.cad.zoning.marks.write`, `kentos.cad.zoning.roads.areas` katalogdan üretilir; aynı komut, aynı denetim ve sonuç |
| MCP ve yapay zekâ ajanı | var | Katalogdan; yazan üçü `DESTRUCTIVE` (adaları yeniden biçimlendirir ya da siler, Plandaki yeri nesneyi değiştirir, Kullanım ve yapılaşma koşulu adanın değerlerinin ve sembolünün üstüne yazar); Plan analizi salt okunur; Analizi çizime işaretle ve Yol alanları eskilerini sildiği için `DESTRUCTIVE` |
| Eklenti | var | `run`/`call` ile aynı komutlar; adaları ve işaretlerin değerlerini izleyici yazar |

## Seçilmeyenler

- **Yolun alanını çizmek (bugünkü Plan yolu):** alan eksenle bağını yitirir; kavşak ayrı bir adım olur; genişlik
  değişince her şey elle yeniden çizilir.
- **Katman adına göre rol:** sahibin yakındığı zorlamanın kendisi; bir çizimin katman düzenini plana bağlar.
- **Kesişim başına kavşak penceresi:** pratikte en çok zaman yiyen adım; iyi araçların hiçbirinde yok.
- **Köşeyi yuvarlamak öntanımlı olarak:** Türkiye'deki planlar kırık çizer; yay bir seçenektir.
- **Tek bir köşe ölçüsü:** ölçü yolun genişliğine bağlıdır ve kenardan kenara farklıdır.
- **Rolleri ayrı bir proje tablosunda tutmak:** nesne silinince, kopyalanınca, dosyadan dosyaya gidince tablo ile çizim
  ayrışır; görünüşteki bağ (`symbolOf` gibi) nesneyle gider.

## Sınırlar

- Bugünkü Plan yolu, Kavşak temizle ve İmar planı denetimi olduğu gibi çalışır; Plan yolu'nun çizdiği alanlar plan
  parçası değildir.
- Birleşen adalarda kaybolan karar söylenmiyor; komutun sonucu adaların sayısını verir, hangi kararın gittiğini vermez.
- Silinen ada aynı adımda yeniden doğar (yolların bıraktığı yerdir), kararıyla ama kararın kimliği olmadan; bunu
  söyleyen ya da silmeyi reddeden bir ileti yok (ada silinmez, Kullanım'la kullanımı verilir).
- İmar planı denetimi yapılaşmasız saydığı kullanımları (park, yeşil alan, meydan, yol) genişletmedi: çocuk bahçesi,
  pasif yeşil alan gibi yeni yeşil kullanımlar için TAKS ve KAKS ister. Hangi kullanımın yapılaşmasız olduğu, EK-2'nin
  donatı gruplarıyla birlikte, kaynağıyla Plan analizi'nde (IMAR-04) karara bağlanır.
- Kullanım listesindeki renk örneği düz dolgu rengidir; taramalı sembollerin (eğitim, sağlık, park…) deseni listede
  görünmez, çizimde görünür.
- Fırçanın sürüklemesi adaların içinden geçer: yolun üstünden geçmek ara vermez, aynı basışta öbür adaya geçilir.
- “Değince bitir” öntanımlı kapalıdır (§41): gerçek pencerede denenince öntanımlısı kararlaştırılır. Yay araçta
  teğet ya da üç noktalıdır (§44, §52); yarıçapı verilen yay yoktur.
- Yolun kaldırımı, refüjü ve bisiklet şeridi (e-Plan bunları kapalı alan ister) yolun öznitelikleri olarak sonraki
  dilimdedir; bugün yolun kapladığı yer tek parçadır.
- Köşe kuralında alan türüne göre (tarihî, yerleşik, gelişme, çalışma) ayrı tablo yok; plan tek kural taşır. 90°'den çok
  sapan köşede uyarı yok.
- Nüfus, donatı ve yürüme mesafesi hesabı, parselasyon ve DOP sonraki dilimlerdedir.

## Doğrulama

- Bağımsız kaynak: `scripts/fixtures/plan_block_cases.py` → `fixtures/plan-blocks/v1/cases.json` (30 durum). Kurallar
  bu ADR'den yazıldı; her adanın kenarları elle söylenir (yolun sol ya da sağ yanı, dönüş dairesi, sınır, elle alan,
  bölme çizgisi) ve aralarına ne geldiği (hiçbir şey, yay, kırık); betik yalnız komşu iki kenarı kesiştirir. Durumlar:
  kesişen ve T yollar, farklı genişlikler, yay eksenli yol, dönemeç, sınırı aşan ve kısa kalan uç, dönüş dairesi, yaya
  yolu, elle alan, bölme çizgisi, köşesi sığmayan kısa kenar, sınırsız plan, büyük koordinat. Çekirdek bunlara 1 µm
  içinde uyar (`cargo test -p kentos-geometry-core --test all -- plan_blocks`); yolların sırası ve yönü sonucu
  değiştirmez.
- Süre (16 Aralık 2026, `65e11dc84` üstündeki çalışma ağacı, release, Windows 10, i5-13500; 110 × 60 m'lik ızgara,
  her beşinci yol 20 m, öbürleri 10 m, 0,21 rad döndürülmüş, 500 000 / 4 400 000 civarında, sınırlı, köşe kuralı
  öntanımlı; on denemenin en iyisi):

  | Yol parçası | Ada | Kırılan köşe | Süre |
  |---|---|---|---|
  | 14 | 64 | 196 | 1,38 ms |
  | 30 | 256 | 900 | 5,51 ms |
  | 46 | 576 | 2.116 | 13,28 ms |
  | 480 (her ada kenarı ayrı yol) | 256 | 900 | 10,44 ms |
  | 1.104 | 576 | 2.116 | 24,60 ms |
  | 3.120 | 1.600 | 6.084 | 79,50 ms |

  Bütün planı her adımda yeniden çıkarmak bir uygulama imar planı için yeter; izleme önce bütünü hesaplar, yerel
  hesap gerekmez.
- `kentos-contracts` (`look`, `zoning_plan`): rolün türleri, blok tanımında olmaması, JSON adı; tasarımın her kuralı.
- `kentos-kcad`: `plan-parts.kcad` örneği ve beş bozuk dosya (uzantısız, bilinmeyen rol, yol alan üstünde, ada çizgi
  üstünde, blok tanımında); `python3 scripts/fixtures/kcad_v2_reference.py --check`.
- İkinci dilim: `kentos-domain` `plan_follow` (6 sınama): sınırı kesen yol iki ada bırakır, tek geri alma; kesişen yol
  adaları böler, köşeleri kırar, karar iki yarıya geçer, kimliği eski nesnede kalır; kayan ve genişleyen yol adaları
  aynı nesnelerde yeniden biçimler, silinen yol adaları birleştirir; elle değiştirilen ada `area` olur ve adalar onun
  çevresinden geçer; bütün planın taşınması adaları korur; sınırsız planda kapalı yol halkası ada ve kenar verir.
- Ortak durumlar: `cad.zoning.roads.create` (29) ve `cad.zoning.parts.set` (25), `scripts/fixtures/zoning_roads_cases.py`:
  adaların halkaları ADR'nin kuralından elle (dikdörtgen sınır, eksene paralel yollar, kırık köşeler, delikli ada, bölme
  çizgisi), KentOS kodu yok; yetenek denetimi (her kod bir durumda ya da nedeniyle erişilmeyenler listesinde). İzleyiciye
  bilerek konan bir hata (bölünen adanın yeni yarısında karar kimliği kalır) durumu kırmızıya döndürdü.
- `kentos-interaction` `plan_roads`: Plandaki yeri kapalı çizgiyi tıklanınca sınır yapar ve planı açar; Yol yazılan
  genişlikle çizer, çizerken önizleme doğacak adayı doldurur, iki ada tek adımda, tek geri alma; dar yol uyarıyla
  çizilir, 200 m'yi aşan genişlik reddedilir.
- Resimler (`tools_screens`, koyu ve açık tema, 1440×900 ve 1100×650, `.run/shots/arac-imar-*`): Yol çizerken,
  iki yolla dört ada ve açılan İmar planı katmanları, üçüncü yolun önizlemesi, Plandaki yeri. Gerçek pencerede fareyle
  kabul bu dilimde yapılamadı (bilgisayar kontrolü masaüstü uygulamasında kurulmamıştı, ekran kapalıydı).
- Üçüncü dilim, ortak durumlar: `cad.zoning.areas.assign` (43), `scripts/fixtures/zoning_areas_cases.py`: kullanım ve
  sembolü (tablodan, projede saklanan seçimden, nazım planın tablosundan, kademede sembolü olmayanda uyarıyla),
  kaldırma, koşullar ve sayı yazımı, çekmeler (0 dahil), kullanım ve koşul birlikte, işaretler (kare alanın merkezinde
  kayıklarıyla; yalnız TAKS'ta yalnız TAKS/KAKS; bağlı işaret varken ikincisi yok ve var olan yeni değeri gösterir;
  gizli katmanda uyarıyla), eski kullanım listesinin büyümesi, değişmeyen ada (adım yok), plan ve her ret; profil ve
  sembol tablosu veridir, KentOS kodu yok. Komuta bilerek konan hata (saklanan seçimin tablonun arkasına düşmesi) durumu
  kırmızıya döndürdü. Kullanım listesi büyüyünce denetim, taslak ve Sembolü karardan ver durumlarındaki “listede
  olmayan kullanım” örneği `otel`'den `bilinmeyen`'e geçti (otel artık listede); denetimin iletilerinde karma alanın adı
  “Ticaret-konut alanı” oldu.
- `kentos-interaction` `plan_uses` (3 sınama): sürükleme iki adaya tek adımda kullanım ve MPYY sembolü verir, tek geri
  alma; kullanım başıyla yazılır; Shift'le tıklanan adanın kullanımı fırçaya alınır, adasız yere tık yazmaz; Yapılaşma
  koşulu panelde yazılan değerleri ve iki işareti koyar, boş değer dokunmaz, `-` kaldırır, ikinci işaret konmaz,
  sayı olmayan değer reddedilir. `kentos-contracts` bölge sınaması MPYY'nin konut alanlarını ve yeni adları okur.
- Dördüncü dilim, ortak durumlar: `cad.zoning.analysis` (28), `scripts/fixtures/zoning_analysis_cases.py`: 300 × 200 m'lik
  planın dikdörtgen alanları, ağırlık merkezleri ve uzaklıkları betikte elle; bütün plan (alan tablosu, nüfus, EK-2,
  yeşil, yürüme, yol payı, DOP), ilçe nüfusunun dört sütunu ve tablonun boşluğu, kişi başına alan (girdi ve planın
  ayarı), KAKS'sız konut alanı, seçim, mescidin 150 m'si, DOP'un aşılması, yeşilin kamu payının düşmesi, il bütününün
  eki, sınırsız ve eski çizim, nazım plan, yaya yolu, ticaret-turizm-konut ve her ret; göreli 1e-9 içinde. Nüfusa bilerek
  konan hata (karma kullanımın konut payını yok saymak) durumları kırmızıya döndürdü. Kuralların dosyası
  `kentos-commands` sınamasıyla denetlenir: her kod profilin, her kullanım tek grupta, her satırda dört sütun.
- `kentos-desktop-map` `plan_analysis_panel_tests` (2 sınama): panel bütün planı, seçilen iki alanı (yol seçimde olsa da)
  ve çizim değişince yeniden okur; yürüme satırının düğmesi iki konut alanını seçer. `kentos-cad` panel matrisi
  Harita'nın Plan analizi'ni yuvaya koyduğunu, öbür programların koymadığını sınar. Resimler (`screens`, açık 1440×900
  ve koyu 1100×650; `.run/gui-evidence/plan-analizi-*`): alan dağılımı ve EK-2 bölümü, seçimle.
- Beşinci dilim: `cad.zoning.roads.grid` (23 ortak durum), `scripts/fixtures/zoning_grid_cases.py`: yolların yeri ADR'nin
  aralık kuralıyla, adalar yol şeritlerinin arasındaki dikdörtgenler, köşe her iki yanı taşıt yoluna bakınca kırık;
  kenardan içeride iki yol, eksi derinlik, çeyrek döndürülmüş ızgara, sekiz ada, ayrı dik genişlik, kenar yolları ve kısa
  son sıra, dar yol uyarısı, gizli katman ve her ret. İlk yolun başlangıcından yarım genişliği atan bilerek konan hata
  yedi durumu kırmızıya döndürdü. `kentos-interaction` `plan_roads`: üç tıkla dört ada, önizlemede dört ada, tek geri
  alma; yolun ucu tutamakla taşınınca iki ada eğik yolu izler, tek geri alma. Resim: `arac-imar-yol-izgarasi-*`.
- Altıncı dilim: `cad.zoning.parcels.layout` (25 ortak durum), `scripts/fixtures/zoning_layout_cases.py`: dışbükey ada yarım
  düzlemlerle kırpılarak parseller elle, numaralar kuralla, en küçükler ADR'den; tek ve iki sıra, üç artık kuralı,
  verilen cephe kenarı, dar parsel uyarısı, bitişik, 8 kat, ön çekme, park, sanayi, köşesi kırık ada, önceki parsellerin
  kalkması ve her ret. En küçük cephedeki kat artışını 0,50'ye indiren bilerek konan hata durumu kırmızıya döndürdü.
  `kentos-interaction` `plan_roads`: imleç adada on altı parsel gösterir, tık numaralı yazar, tek sırayla yeniden
  bölmek on altıyı kaldırıp sekiz yazar, tek geri alma. Resim: `arac-imar-parsel-*`.
- Kutu yöntemi: `cad.zoning.parcels.layout`'a beş durum ve üç ret (46), başvuru `zoning_layout_cases.py`'nin
  `box_layout`'u (dışbükey zarf, en küçük kutu, yarı düzlemle kırpma, halka boyunca sıra; KentOS kodu yok): dikdörtgen
  ada, en az cephenin bölmeyi durdurması, eğik ada, köşesi kırık ada, iki yola bakan ada. Kesimlerin sırası bilerek
  çevrilince iki yola bakan ada kırmızıya döndü (tek yola bakan adada yola çıkma kuralı iki sırayı da aynı kesime
  zorladığı için o durumlar yakalamıyordu; bu yüzden eklendi).
- İskelet yöntemi: `cad.zoning.parcels.layout`'a dokuz durum ve beş ret (60), başvuru `zoning_layout_cases.py`'nin
  `skeleton_layout`'u (KentOS kodu yok; dışbükey adada iskelet yüzü, en az uzaklık/hız alt zarfı olarak yarı düzlemlerle
  kırpılır, kinetik iskeletten bağımsız): dört yanı yol, geniş kuzey yolu, plan sınırına dayanan ada, artık son ve ayrı,
  köşe parseli geniş, kırık köşeli ada (5 ve 7 m'lik kırıklar keskinleşir), kuralın ölçüsünden büyük kırık (dikleşmez),
  sanayi. Köşenin kazananı bilerek ters çevrilince geniş yol durumu, kaybedenin cephe başı bilerek sıfırlanınca iki durum
  kırmızıya döndü. `kentos-interaction` `plan_roads`: dört yolun bıraktığı kırık köşeli 70 × 50 m adada İskelet 15 m
  cepheyle sekiz parsel (köşeler 425, öbürleri 437,5 m²), yönteme uymayan ayarlar gizli; kırığın keskinleşmesi bilerek
  kapatılınca kırmızıya döndü. `kentos-geometry-core` `parcel_skeleton` ve `roof_skeleton`: aynı adanın ve çatının
  projeksiyonlu koordinatlarda (487 km doğu, 4 420 km kuzey) aynı sonucu; düzeltmeden önce çatı sınaması kırmızıydı
  (bütün yüzler boş çıkıyordu).
- Yol alanları yolu izler: `cad.zoning.roads.edit`'e bir durum (41): yol 12 m olunca iki kaldırım nesnesi yeni
  kenarlara kayar, kimlikleri kalır. İzleyici bilerek kapatılınca durum kırmızıya döndü.
- Yol alanları: `cad.zoning.roads.areas` (22 ortak durum), `scripts/fixtures/zoning_road_areas_cases.py`: kaldırım
  halkası düz kenarlarda doğruların kesişimiyle elle, refüj eksene dik şeritlerle; tek yol, kesişen yollar ve köşe
  kırıkları, tek yolun kaldırımı, farklı kaldırım ve refüj, iki yol arasındaki adanın iki parçası, eskilerin kalkması,
  plan, retler. Köşe kırığının ölçüsü bilerek kapatılınca üç durum kırmızıya döndü. kentos-desktop-map
  `yol_alanlari_draws_the_sidewalks_on_the_road_layer`.
- Yolun enkesiti: `cad.zoning.roads.edit`'e dokuz durum (40): kaldırım, dar kaldırım uyarısı, refüj ve şerit, dar
  şerit uyarısı, 0 kaldırır, genişlikle birlikte, yolu dolduran enkesit ret, sonlu olmayan ve aralık dışı değerler;
  kentos-interaction `plan_roads::yol_duzenle_writes_the_sidewalk_and_the_median`. Dolu enkesit denetimi bilerek
  kapatılınca ret durumu kırmızıya döndü.
- Kullanımın etkisi: kentos-interaction `plan_roads::kullanim_says_what_the_use_does_to_the_plan_before_the_click`
  (doğu adası KAKS 1 konut, batıya İlkokul: satır eksikten fazlaya). Varsayım bilerek yok sayılınca kırmızıya döndü.
- Üç noktalı yay: kentos-interaction `plan_roads::yay_through_a_point_draws_the_arc_by_three_points` (sehim 10,
  yarım kiriş 20: büküm −0,5; Esc geçiş noktasını alır). Geçiş noktası bilerek yok sayılınca kırmızıya döndü.
- Yay: kentos-interaction `plan_roads::yay_draws_an_arc_tangent_to_the_part_before` (çeyrek çember, büküm
  −(√2 − 1), önizlemenin ortası yarıçap 40'ta). Bükümün işareti bilerek çevrilince kırmızıya döndü.
- Kırık yola paralel: kentos-interaction `plan_roads::paralel_yol_follows_a_broken_road_with_its_bend` (köşesi
  (100, 50) olan yolun 50 m ötesi; uçlar ve gönye köşesi bağımsız hesapla). Köşe bilerek atlanınca kırmızıya döndü.
  İlk sınamanın yolu (80, 0)–(100, 50)–(120, 100) tek doğru üstündeydi, kırık değildi; §45'te gerçek kırıkla
  yeniden yazıldı.
- Kavisli yola paralel: `plan_roads::paralel_yol_follows_a_curved_road_with_an_arc_about_the_same_centre` (yayın
  içinde ret; dışında x = 50'den yarıçapı 90 yaya, y = 100'de kesilir, bükümü bağımsız hesapla). Yayın bükümü
  bilerek sıfırlanınca kırmızıya döndü.
- Analizi çizime işaretle: `cad.zoning.marks.write` (25 ortak durum), `scripts/fixtures/zoning_marks_cases.py`:
  hangi alanın dışarıda kaldığı Plan analizi'nin bağımsız başvurusundan (`zoning_analysis_cases.py`), satırlar,
  yerleri, eski işaretlerin kalkması, plan, retler; kentos-desktop-map
  `marking_writes_the_dwellings_left_outside_on_the_notes_layer_once`; resimler `plan-analizi-yurume-*`,
  `plan-analizi-isaretli-*`. “KAKS yok” satırı bilerek değiştirilince durumu kırmızıya döndü.
- Değince bitir: kentos-interaction `plan_roads::a_road_ends_where_it_meets_a_road_when_asked` (kapalıyken yola
  değen nokta köşedir; açıkken yazar; boşa tık köşedir). Yazım bilerek kaldırılınca kırmızıya döndü.
- Parsel sayısı: `cad.zoning.roads.create`'e bir durum (36): üç parsellik üst parça 101'i tutar, tek parsellik alt
  parça ve parseli 206 olur. Parsel sayımı bilerek kapatılınca durum kırmızıya döndü; planın bütün komutlarının
  durumları yeşil.
- Çıkmaz yol: `cad.zoning.roads.create`'in çıkmaz yol durumu uyarıyı aldı, çıkmaz yaya yolu almaz (35);
  `cad.zoning.parts.set`'e iki durum: dönüş dairesiz çizgi uyarı alır, dairesiyle almaz (27). Denetim bilerek
  kapatılınca ikisinin uyarı durumu kırmızıya döndü.
- Bölünen adanın numarası: `cad.zoning.roads.create`'e bir durum (34): 101 ve 205 numaralı iki ada yatay yolla
  bölününce eskiler 101 ve 205'i korur, yeniler 206 ve 207 olur. Numarayı kopyalatan bilerek konan hata durumu
  kırmızıya döndürdü; bütün imar komutlarının durumları yeşil.
- Bir yola bir yazı: `cad.zoning.roads.create`'e üç durum (33): iki parçalı yol tek yazı, türü başka parça ayrı yazı,
  üçüncü yolun kestiği yerde her parça yazısını alır. Kuralı kapatan bilerek konan hata ilk durumu kırmızıya döndürdü.
- Bitişik yan: `cad.zoning.setbacks.draw`'a üç durum (23): yola dizili üç parsel, ikizde 1–2 eş (ortak yanları 0,
  3'ün iki yanı 3 m), blokta komşular 0 ve uçlar dışta 3 m, ayrıkta hepsi 3 m. Eşleşmeyi bozan bilerek konan hata ikiz
  durumunu kırmızıya döndürdü.
- Köşe parseli: `cad.zoning.parcels.layout`'a beş durum (38), adanın kuzeyinde yan yolla: uçtaki 12,5 m'lik parsel
  14 m'yi tutmaz; genişletilen uç şerit 16 m; eşit dağıtımda kalanlar eşit; yan yol yoksa genişleme yok; bitişikte 6 m.
  Köşe kuralını kaldıran bilerek konan hata durumları kırmızıya döndürdü.
- Hedef alan: `cad.zoning.parcels.layout`'a beş durum ve üç ret (33), referansın kesimleri kırpılan çokgenin alanı
  üstünden ayrı bir ikiye bölmeyle; eğik kenarlı adada eşit alanlı parseller. İkiye bölmeyi dört adıma indiren bilerek
  konan hata beş durumu kırmızıya döndürdü. `plan_roads`: 2 000 m² ile 95 × 100 m'lik ada dört 2 375 m²'lik parsel.
- Adaları numarala: `cad.zoning.blocks.number` (20 ortak durum), `scripts/fixtures/zoning_block_numbers_cases.py`:
  kuralın ayrı yazılmış hesabıyla; 3 × 2 ızgarada 4, 5, 6, 3, 2, 1 sırası (kuzeybatıdan halka), son numaradan devam,
  alt küme, 4 × 2 ve 3 × 3 ızgara, aynı yönde iki ada, büyük adanın merkezi çekmesi, eski numaraların değişmesi, plan,
  değişmeyen numara ve her ret. Yakını önce alan kuralı ters çeviren bilerek konan hata iki durumu kırmızıya döndürdü.
  `plan_roads`: Ada aracında son ada no 120 iki adayı 121–122 yapar, tek geri alma.
- Parsellerin kırpılması: `cad.zoning.roads.edit`'e üç durum (30): 16 m'de yola komşu iki parsel x = 92'de biter,
  uzaktaki kalır; parsele girmeyen daraltma hiçbir parseli değiştirmez; kilitli parsel katmanı bütünü reddeder.
  Kırpılan halkayı yazmayan bilerek konan hata durumları kırmızıya döndürdü.
- Yol ağı üstünden yürüme: `cad.zoning.analysis`'e dört durum (32), `zoning_analysis_cases.py`'nin ayrı yazılmış ağ
  hesabıyla (Dijkstra, çıkış adayları); K1'den camiye 132,5 m (kuş uçuşu 50), yola cephesi olmayan çocuk bahçesine
  ulaşılmaz (kuş uçuşu 327,5), yolsuz planda uyarıyla kuş uçuşu. `kentos-native-application` `zoning_walk`: kavşaktan
  dolaşan yürüyüş 250 m (adanın içinden kestirme yok; elle hesap önce 260 yazmıştı, sınama yakaladı). Cephe şartını
  kaldıran bilerek konan hata yol ağı durumlarını kırmızıya döndürdü.
- Ada: `cad.zoning.blocks.define` (23 ortak durum), `scripts/fixtures/zoning_blocks_cases.py`: çizgilerle iki kare,
  bölgeler ve numaralar elle; soldaki kare Ada 1, verilen numara, boşlukların atılması, en büyük numaranın bir fazlası,
  sayı olmayan numara, delik, gizli katman, katmanları olmayan çizim (aynı adımda açılır), plan, ikinci ada ve her ret.
  Sıradaki numarayı bozan bilerek konan hata üç durumu kırmızıya döndürdü. `kentos-interaction` `plan_roads`: iki kare
  Ada 1 ve Ada 105, ada olan yere tık söylenir, tek geri alma, Kullanım tanımlanan adayı boyar; sınır köşelerle çizilir
  (Geri tuşu, Enter, tek geri alma) ve adasız planda Kullanım ne yapılacağını söyler. Resim: `arac-imar-ada-*`.
- Plan notları: `cad.zoning.notes.write` (32 ortak durum), `scripts/fixtures/zoning_notes_cases.py`: yer, katman,
  yerleşim ve öznitelikler elle; üç not, tek not, verilen yer ve katman, 3,5 mm (köşeden 2H = 7 m: elle hesap önce
  sabit 5 m yazmıştı, durum yakaladı), boşlukların atılması, eski bloğun kalkması, boş liste, sınırsız çizim, iki plan,
  ikinci yazım ve her ret. Satır biçimini bozan bilerek konan hata on üç durumu kırmızıya döndürdü. `plan_analysis_panel_tests`:
  panelden ekleme, değiştirme, boşaltma, değişmeyen not, tek geri alma. Resim: `plan-analizi-notlar-*`.
- Adım listesi: `kentos-desktop-map` `plan_analysis_panel_tests`: analizin ortak planında sınır 60.000 m², bir yol,
  yedi karar alanı (biri kullanımsız, ikisi koşullu), parsel yok; boş çizimde hiçbiri. Resim: `plan-analizi-bos-*`
  (boş plan: Sınır çiz, Yol, Izgara).
- Planın ayarları: `cad.zoning.design.set` (22 ortak durum), `scripts/fixtures/zoning_design_cases.py`: dört adanın
  kırık köşeleri hazır kuralların ölçüleriyle elle; tarihî, yerleşik, çalışma alanı, 16 m'lik yollarda yerleşik
  (köşe yine 5 m, adalar değişmez: elle hesap önce yanlış kurulmuştu, durum bunu yakaladı), verilen kural, aynı kural
  (yazılmaz), kişi başına alan, ilçe nüfusu verme ve kaldırma, köşesiz plan, plan ve her ret. `kentos-desktop-map`
  `plan_analysis_panel_tests`: panelden hazır kural, “150.000” nüfus ve boşla kaldırma (uyarı gelir, gider), sayı
  olmayan alan reddedilir, tek geri alma. Resim: `plan-analizi-*` (bölüm en üstte).
- Çizgiden yol: `kentos-interaction` `plan_roads`: iki çizgi seçili, Yer Yol, Enter: iki yol, üç ada, “2 nesne planın
  yol oldu. Planda 3 ada.”, seçim boş, tek geri alma.
- Paralel yol: komutu `cad.zoning.roads.create`'dir (ortak durumları onundur). `kentos-interaction` `plan_roads`:
  10 m'lik yolun batısına, 40 m derinlik ve 12 m genişlikle tık, yeni yolun ekseni x = 49'da, sınırın güney
  kenarından kuzey kenarına; önizlemede üç ada; tek geri alma “Yol”. Resim: `arac-imar-paralel-yol-*`.
- Yol düzenle: `cad.zoning.roads.edit` (27 ortak durum), `scripts/fixtures/zoning_road_edit_cases.py`: adalar
  `zoning_roads_cases.py`'nin elle halkalarıyla; genişletme ve daraltma, yalnız tür, dönüş dairesinin yazılması ve
  kalkması, iki yolun birinde yalnız iki ada, iki yol bir adımda, aynı genişlikte hiçbir şey yazılmaması, kesilen ve
  kesilmeyen parseller, önceden yola taşan parsel, bağlı işaretin yeni genişliği, iki plan ve her ret. Her adayı
  değişmiş sayan bilerek konan hata beş durumu, “öncesi”ni unutan hata taşan parsel durumunu kırmızıya döndürdü.
  `kentos-interaction` `plan_roads`: etiket “Taşıt yolu 10 → 16 m · 2 ada değişir”, tık yazar, tek geri alma.
  Resim: `arac-imar-yol-duzenle-*`.
- Lejant: `cad.zoning.legend` (27 ortak durum), `scripts/fixtures/zoning_legend_cases.py`: satırlar, sıra, gruplar
  ve yerleşim kitaplık dosyasından ve sembol tablosundan elle; tek kullanım, aynı gruptan iki, sembolsüz ve bilinmeyen
  kod, nazım planın sembolleri, karar katmanının çokgeni, karar katmanındaki yazı, delikli ada, eski lejandın
  kalkması, ikinci çizim, plan ve her ret. “Diğer” başlığını bozan bilerek konan hata on iki durumu kırmızıya döndürdü.
  `kentos-interaction` `plan_uses`: kullanımsız planda araç söyleyip çıkar; iki adaya ilkokul verilince lejant dört
  nesne, ikinci yerleştirme eskisinin yerini alır, tek geri alma. Resim: `arac-imar-lejant-*`.
- Yolu izleyen işaret: `kentos-domain` `road_sign_follow` (payı ve uzaklığı elle: kuzeye giden yolun ortasının 2 m
  solu, doğuya dönen iki kat uzun yolda (100, 2)); `kentos-interaction` `plan_roads`: yolun ucu tutamakla (100, 100)'den
  (140, 100)'e, işaret (100, 50)'den (120, 50)'ye ve atan2(100, 40) açısına, geri alınca yerine. İzlemeyi kapatan
  bilerek konan hata sınamayı kırmızıya döndürdü.
- Yol genişliği işareti: `cad.zoning.roads.create`'e bir, `cad.zoning.roads.grid`'e bir ortak durum (ızgaranın
  işaretlerinin yeri `zoning_grid_cases.py`'de kesişmelerden elle); işareti yolun ortasına geri koyan bilerek konan
  hata ızgara durumunu kırmızıya döndürdü. Resim: `arac-imar-yol-genisligi-*` (15 m ve 12 m yollar boyunca, kavşağın
  dışında).
- Yedinci dilim: `cad.zoning.setbacks.draw` (20 ortak durum), `scripts/fixtures/zoning_setbacks_cases.py`: kenarların sınıfı
  ve yarım düzlem kırpması elle; yola bakan ve bakmayan parsel, adanın bütün parselleri, TAKS'ın küçük olduğu,
  bitişik ve ikiz nizam, adanın çekmeleri, 8 kat, köşe parselin iki önü, çekmelere yetmeyen parsel, adada olmayan
  parsel, önceki sınırın kalkması ve her ret. Ön bahçeyi 6 m yapan bilerek konan hata on bir durumu kırmızıya döndürdü.
  `kentos-interaction` `plan_roads`: Shift'li tık adanın her parseline bir sınır çizer, tek geri alma. Resim:
  `arac-imar-yapi-yaklasma-*`.
- `kentos-application` `cad::tests::a_plan_part_is_in_the_look_of_an_object_whose_geometry_is_its_source`: düz yol
  ekseni ve ada geometrisi kaynak olarak saklanır, rolleri `look`'ta kalır ve geri okunur; yazıdaki rol reddedilir.
  Sunucu rolü unutunca sınamanın kırmızıya döndüğü görüldü.
