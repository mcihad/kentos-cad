# KentOS CAD kılavuzu — §0 Güncel karar özeti: Harita

> §0'ın bir alanı ([dizin](00-guncel-karar-ozeti.md)). Harita modülünün kararları (çoğu MAP planının maddeleri): ölçme, GNSS, kadastro, imar, arazi, nokta bulutu, paftada kalite. Yeni karar bu dosyanın başına yazılır; en yenisi üsttedir.

- **Parsellere böl'ün iskelet yöntemi: yola bakan her kenar iskeletteki şeridini alır, köşe geniş yola verilip
  dikleştirilir, her parsel yola çıkar; çatı iskeleti projeksiyonlu koordinatlarda da çalışır (18 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §54).**

- **Kullanım fırçası imlecin yanında kullanımın nüfusa, EK-2'ye ve yeşil alana etkisini söyler; hesap analizin
  kendisi (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §53).**

- **Parsellere böl'ün kutu yöntemi: düzensiz ada en küçük kutusunun uzun kenarına dik ortadan böle böle hedef alana
  iner, her parsel yola çıkar (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §51).**

- **Yol alanları yolu izler: çizilmiş kaldırım ve refüjler plan değişen adımda yeniden hesaplanır, nesneleri kalır
  (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §50).**

- **Yol alanları: kaldırım ve refüj e-Plan için kapalı alan olarak çizilir; kaldırım adanın yola bakan kenarlarının
  ötelemesidir (`cad.zoning.roads.areas`; 17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md)
  §47).**

- **Yolun enkesiti: kaldırım, refüj ve bisiklet şeridi yolun öznitelikleridir, Yol düzenle'de yazılır; kaldırım 2,25
  m'den, şerit 1,30 m'den darsa uyarı (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md)
  §46).**

- **Paralel yol kavisli yola da çizer: yay aynı merkezli yaydır (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §45).**

- **Yol'da Yay (A): sonraki parçalar öncekine teğet yay (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §44).**

- **Analizi çizime işaretle: Plan analizi'nin dışarıda bıraktığı konut alanları sınırları ve eksikleriyle çizime
  yazılır, yeniden işaretlenince eskiler kalkar (`cad.zoning.marks.write`; 17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §43).**

- **Paralel yol kırık yola da çizer: köşeler gönye, uçlar en yakın yola ya da sınıra kadar (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §42).**

- **Yol'da Değince bitir: yola ya da sınıra değen nokta yolu bitirir; öntanımlı kapalı (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §41).**

- **Bölünen adanın numarası parseli çok olan parçada kalır; öbür parçanın parselleri yeni numarayı alır (TKGM 2025/4
  m.13/1; 17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §40).**

- **Çıkmaz yol uyarısı: ucu bir yola ya da sınıra varmayan, dönüş dairesi olmayan taşıt yolu MPYY m.26/6-ç ile
  söylenir (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §38).**

- **Bölünen adanın yeni parçası planın sıradaki ada numarasını alır, eski numara eski nesnede kalır; iki ada aynı
  numarayı taşımaz (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §37).**

- **Bir yola bir yazı: aynı genişlik ve türdeki yolu dümdüz sürdüren parça, orada başka yol buluşmuyorsa ikinci
  genişlik yazısını almaz (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §36).**

- **İkiz ve blokta bitişik yan: Yapı yaklaşma sınırı blokta komşu parsellerin ortak yanını, ikizde numara eşlerinin
  (1–2, 3–4) ortak yanını 0 alır (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §35).**

- **Köşe parseli (PAİY m.6/2): iki kenarı yola bakan parsel ön + yan + 6 m ister; Parsellere böl › Köşe parseli geniş
  uç şeridi ön − yan bahçe kadar genişletir (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §34).**

- **Parsellere böl hedef alanla (`area`, Parsellere böl › Parsel alanı): şeritler her parsel o alanı alacak yerden
  kesilir, cephe kullanılmaz (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §33).**

- **Adaları numarala (`cad.zoning.blocks.number`, Ada › Adaları numarala · son ada no): kuzeybatıdan saat yönünde,
  mahallenin son numarasından devam; sıra ağırlıklı merkez çevresindeki açıyla (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §32).**

- **Kesilen parseller yol kenarına kırpılır: Yol düzenle › Parselleri kırp (`trimParcels`), parselin adada kalan
  en büyük parçası, numarası korunur (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §31).**

- **Yol ağı üstünden yürüme (`cad.zoning.analysis` `walking: network`, Plan analizi › Yürüme mesafesi › Ölçü):
  yollar boyunca en kısa yol, donatıya cephe aldığı yoldan; öntanımlı kuş uçuşu (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §30).**

- **Ada elle tanımlanır (`cad.zoning.blocks.define`, Plan › İmar planı çiz › Ada): çizgilerle çevrili alanın içine
  tık orayı Karar alanları katmanında numaralı ada yapar; Kullanım, Yapılaşma, Parsel ona çalışır. Plandaki yeri ›
  Sınır köşelerle doğrudan çizer; adasız planda ada isteyen araçlar ne yapılacağını söyler (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §28–29).**

- **Plan notları (`cad.zoning.notes.write`, Plan analizi › Plan notları): notlar çizimdeki PLAN NOTLARI bloğudur,
  yazının özniteliklerinden geri okunur; panelde satır satır yazılır, boşaltılan silinir (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §27).**

- **Adım listesi: Plan analizi panelinin başında Sınır, Yol, Ada, Yapılaşma, Parsel, Donatı; her satır durumunu
  yazar ve aracını başlatır, boş çizimde de görünür (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §26).**

- **Planın ayarları (`cad.zoning.design.set`, Plan analizi panelinin ilk bölümü): köşe kuralı (tarihî, yerleşik,
  gelişme, çalışma alanı; adalar yeniden kırılır), kişi başına alan, ilçe nüfusu (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §25).**

- **Çizgiden yol: Plandaki yeri'nde nesneler seçiliyken Enter seçilen yeri hepsine tek adımda verir (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §24).**

- **Paralel yol (Plan › İmar planı çiz › Yol düzenle ▾ › Paralel yol): düz bir yola, tıklanan yanda ada derinliği
  kadar ötede paralel yol; uçları sınıra ya da öbür yollara varır; `cad.zoning.roads.create` ile yazar (17 Aralık
  2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §23).**

- **Yol düzenle (`cad.zoning.roads.edit`, Plan › İmar planı çiz › Yol düzenle): çizilmiş yola yeni genişlik, tür ya
  da dönüş dairesi; adalar izler, bağlı genişlik yazısı yeni değeri yazar; önizleme kaç adanın değişeceğini ve kaç
  parsele girileceğini söyler, parseller yeniden bölünmez. Plan analizi İmar planı grubuna geçti (17 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §22).**

- **İmar planı lejandı (`cad.zoning.legend`, Plan › İmar planı › Lejant): yalnız planda olan kullanımlar, MPYY
  lejandının grup adları altında, plandaki dolgularıyla 8H × 7H örnekler; Plan notları katmanına, yeniden çizilen
  eskisinin yerini alır (17 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §21).**

- **Yol genişliği işareti yolla birlikte: Yol ve Yol ızgarası (`signLayerId`) her yolun bağlı işaretini aynı adımda
  koyar, kavşaklar arasındaki en uzun parçanın ortasına; araçta “Genişlik yazısı” anahtarı (16 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §20).**

- **Yapı yaklaşma sınırı (`cad.zoning.setbacks.draw`, Plan › İmar planı çiz › Yaklaşma): yola bakan kenar ön (köşede
  iki), karşısı arka, kalanlar yan; mesafeler adanın çekmeleri, yoksa PAİY m.23; kesik çizgi `yapi-yaklasma`
  katmanında; yapılaşabilir alan TAKS × parsel alanıyla karşılaştırılır, küçük olan geçerli (16 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §19).**

- **Parsellere böl (`cad.zoning.parcels.layout`, Plan › İmar planı çiz › Parsel): ada cepheye dik şeritlerle, tek ya da
  iki sıra; artık eşit, sona ya da ayrı; numara kuzeybatıdan saat yönünde; PAİY m.6'yı tutmayan parsel uyarıyla ve
  önizlemede kırmızı; önceki parseller aynı adımda kalkar (16 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §18).**

- **Yol ızgarası (`cad.zoning.roads.grid`, Plan › İmar planı çiz › Izgara): köşe, ilk kenarın ucu ve derinlik; yollar ada
  boyu + genişlik ve ada derinliği + genişlik arayla, adalar yolların kenarları arasında ölçülür; kenarlarda yol
  isteğe bağlı; tek adım. Yolun ekseni tutamakla taşınınca adalar izler (16 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §17).**

- **Plan analizi (`cad.zoning.analysis`, salt okunur): alan tablosu (konut, çalışma, sosyal altyapı, açık ve yeşil,
  teknik altyapı ve ulaşım; yol dahil), nüfus (Σ alan × KAKS × konut payı / kişi başına alan; karma %30), EK-2'nin
  satırları ilçe nüfusunun sütunuyla, kişi başına yeşil ve kamu payı (%75), MPYY m.12'nin yürüme mesafeleri (kuş
  uçuşu), yol payı ve DOP tahmini (%45). Kurallar `catalog/v1/profiles/imar-plani-analiz.json`'da kaynaklarıyla. Plan ›
  İmar planı çiz › Analiz paneli çizim ve seçim değiştikçe yeniler, eksiği uyarı renginde gösterir (16 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md) §15–16).**

- **İmar planının adaları fırçayla boyanır: Kullanım (`tool.planUse`) ve Yapılaşma koşulu (`tool.planConditions`)
  tıklanan ya da sürüklenerek geçilen adalara tek adımda yazar (`cad.zoning.areas.assign`); Shift'le tıklanan adanın
  değerleri fırçaya alınır. Kullanım listesi MPYY'nin lejantıdır (83 kod, eski 17'si geçerli; “Ticaret-konut alanı”),
  ada kullanımının MPYY sembolünü alır, rengi yönetmeliğinkidir. Koşulun işareti adaya bağlı konur; boş değerin yanında
  PAİY'nin uyguladığı söylenir, yazılmaz (16 Aralık 2026; [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md)
  §12–14).**

- **İmar planı yollarından çizilir: yol bir eksendir, genişliği özniteliğidir (`Genislik`); kavşak, köşe kırığı
  (öntanımlı 20 m'den dar yolda 5 m, öbüründe 7 m; planın kuralı) ve adalar kendiliğinden çıkar. Plandaki yer nesnenin
  rolüdür (`look.planPart`: sınır, yol, bölme çizgisi, ada, elle alan, kenar), katmanı değil; `.kcad`'in adlı uzantısı
  `kentos.plan-parts`. Adalar yol değişince aynı adımda izler, kararlarını korur; elle değiştirilen ada elle alan olur.
  Plan sekmesinin İmar planı çiz grubu: Yol (`cad.zoning.roads.create`; çizerken doğacak adalar görünür) ve Plandaki yeri
  (`cad.zoning.parts.set`: sınır, yol, bölme çizgisi, elle alan); planın ilk yolu profilin katmanlarını ve planın
  ayarını kendiliğinden açar. Kullanım fırçası, analiz ve parselasyon plan/imar.md'de (16 Aralık 2026;
  [ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md)).**

- **Geometri motorunda XYZ: ölçme noktaları ve köşeler Y X Z taşır. Çizim aracında “Z ile çiz” seçilir. Eksik kot
  çizim denetiminde bulunur ve onarılır. Hata elipsi ve ağ dengelemesi ortak lineer cebir temelinden hesaplanır.
  Uygulama bekliyor (2 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md), [ADR 9406](../adr/9406-linear-algebra-base.md),
  plan/geometri.md).**

- **Desenin kategorisi (Desen menüsünde Proje › kategori) ve kişisel desen kitaplığı (`<kullanıcı>/desenler/
  kisisel.kdesen`; Tarama desenleri › Kişisel kitaplık: kaydet, projeye kopyala, sil); `.kcad`'in adlı uzantısı
  `kentos.hatch-pattern-categories` (1 Aralık 2026, G30-35;
  [ADR 9389](../adr/9389-hatch-pattern-categories-and-personal-library.md)).**

- **SVG ve görüntü karolu desen: kitaplığın SVG çizimi sıra sıra (aralık, kaydırma) ya da görüntüsü kenar kenara;
  stil motorunun desen ve görüntü dolgusuyla çizilir; DXF'e SVG karolar blok yerleştirmesi, görüntü karo sınır olarak
  gider; `.kcad`'in adlı uzantısı `kentos.hatch-tiles` (1 Aralık 2026, G30-35;
  [ADR 9388](../adr/9388-svg-and-raster-tile-hatch-patterns.md)).**

- **Seçimden desen oluştur: çizimde bir kutuya çizilen doğrular ve noktalar kafes hesabıyla PAT ailesi olur
  (`cad.hatchpatterns.edit` `fromObjects`, `geom::tile_pattern`); desen düzenleyicide açılır, Kaydet yazar (1 Aralık
  2026, G30-35; [ADR 9387](../adr/9387-hatch-pattern-from-a-drawn-tile.md)).**

- **KentOS harita işaretleri: BÖHHBÜY Ek-3 ölçüsünde 18 işaret bloğu (direk, rögar, vana, ağaç, kontrol noktaları,
  taşlar) kâğıtta ölçülü ve Ölçekli konur; Kitaplık modülün profilinden (`block_libraries`): Mimari mobilya, Harita
  ve Yol harita işaretleri (1 Aralık 2026, G30-39; [ADR 9386](../adr/9386-map-sign-block-library-by-module.md)).**

- **Ölçekli blok yerleştirme: Boyut kâğıtta açıkken Ölçekli (L) bloğu çizim ölçeğine bağlar, ölçek değişince
  kâğıttaki boyu korunur; `.kcad`'in adlı uzantısı `kentos.annotative-inserts` (1 Aralık 2026, G30-39;
  [ADR 9385](../adr/9385-annotative-block-inserts.md)).**

- **NCZ'nin yol ve fonksiyon adı nesneleri işaret; Bağla fonksiyon adının kapalı alanından karar alanı kurar; profilde
  en az TAKS ve KAKS (1 Aralık 2026, G30-43;
  [ADR 9384](../adr/9384-ncz-road-and-function-signs-function-areas-and-least-ratios.md)).**

- **İmar planının yol genişliği, plan notu ve fonksiyon adı işaretleri; Boş değerli sembol bulgusu; bağlı işarete çift
  tıklama; Senaryo ölçüleri'nde taban alanı (1 Aralık 2026, G30-41;
  [ADR 9383](../adr/9383-zoning-road-note-and-name-signs-and-plan-calculations.md)).**

- **Taramanın arka planı (`look.background`, `.kcad` `kentos.hatch-backgrounds`, DXF HATCHBACKGROUNDCOLOR) ve Desen'de
  mekânsal plan gösterimlerinin 181 çizgi taraması, rengi ve arka planıyla (1 Aralık 2026, G30-36;
  [ADR 9382](../adr/9382-mpyy-hatches-and-hatch-background.md)).**

- **MPYY yapı düzeni işaretleri dengeli: düzen solda, tire ortada, kat adedi sağda; üst ve alt satır eşit uzaklıkta;
  Yençok tek satırda (1 Aralık 2026; [ADR 9381](../adr/9381-mpyy-building-order-signs-laid-out-evenly.md)).**

- **Blok ekle'de iki noktayla ölçek: Ölçek sorulurken gösterilen iki noktanın uzaklığı ölçek olur (1 Aralık 2026,
  G30-39; [ADR 9380](../adr/9380-block-insert-scale-by-two-points.md)).**

- **NCZ planının yerleşim ve yapılaşma akıllı nesneleri imar işareti olarak alınır (MPYY işaretli nokta, değerleri imar
  planı profilinin alanları, gerçek boyda); karar katmanı varsa içe aktarmanın ardından Sembolleri bağla ile karar
  alanına bağlanır (1 Aralık 2026, G30-43; [ADR 9379](../adr/9379-ncz-smart-objects-as-zoning-signs.md)).**

- **İmar sembolü: yerleşim ve yapılaşma işaretleri karar alanına bağlı, değerlerini ondan okur; alan değişince aynı
  adımda değişir, silinince gider; Sembolleri bağla; denetimde dört bulgu; `.kcad`'in üçüncü adlı uzantısı
  `kentos.symbol-of` (1 Aralık 2026, G30-41; [ADR 9378](../adr/9378-zoning-signs-bound-to-decision-areas.md)).**

- **Sembol yerleştir: kitaplığın nokta sembolü kendi boyu ve dönüşüyle, sembol, çizim ya da blok olarak; `.kcad`'in
  ikinci adlı uzantısı `kentos.symbol-places` (1 Aralık 2026, G30-38;
  [ADR 9377](../adr/9377-place-a-library-symbol.md)).**

- **MPYY yapı düzeni sembolleri profilin alan adlarını okur (1 Aralık 2026, G30-42;
  [ADR 9376](../adr/9376-mpyy-symbols-read-the-zoning-profile-fields.md)).**

- **Blok ekle'de Boyut: gerçek boy / kâğıtta; ön boşluk yalnız Mimari'de (1 Aralık 2026, G30-39 kısmen;
  [ADR 9375](../adr/9375-block-insert-paper-size-and-clearance-in-architecture.md)).**

- **Klasörü olmayan blok kitaplığı söylenir ve listeden çıkarılır (1 Aralık 2026, G30-40;
  [ADR 9374](../adr/9374-missing-block-library-folders.md)).**

- **Tarama deseni tasarlayıcısı (1 Aralık 2026, G30-35 kısmen; [ADR 9373](../adr/9373-hatch-pattern-designer.md)).**
  - Yeni desen…, Düzenle…, Kopyala ve düzenle…: aileler satır satır, canlı önizleme; `cad.hatchpatterns.edit add/remove`.
  - Kalan: seçimden desen, SVG ve raster karo türleri, kişisel kitaplık.

- **Desen menüsü gruplu; Kullanıcı tanımlı aralık çizimde; Renk; desen penceresi kitaplığı sayar ve kopyalar (1 Aralık
  2026, G30-36 kısmen, G30-37; [ADR 9372](../adr/9372-hatch-pattern-groups-user-defined-lines-and-the-patterns-window.md)).**
  - Kullanıcı tanımlı: Çizgili/Çapraz `basis: world`, Ölçek = Aralık × 1000 / 3; Renk (N) taramanın kendi rengi.
  - Kalan: MPYY gösterimlerinin taramaları ve Arka plan rengi.

- **Kapalı çoklu çizginin içine tarama (1 Aralık 2026, G30-34; [ADR 9371](../adr/9371-hatch-inside-a-closed-polyline.md)).**
  - `Store::enclosing` çoklu çizgiyi alanın kuralıyla (`areas_of_entity`) tanır: kapalı ve ucu başına dönen; içinden
    geçen çizgi sayılmaz. İletiler “kapalı alan, kapalı çoklu çizgi, daire ya da kapalı eğri”.

- **Bölünmüş görünümün başlıkları aynı ve adlı; Genel bakış ve Büyüteç taşınır, kalır, yoldan çekilir (1 Aralık 2026,
  G30-31/32; [ADR 9370](../adr/9370-split-view-headers-and-movable-overview-and-magnifier.md)).**
  - Her görünümde gösterilen ve ölçek, “Tema: …”, bağ; tek seçenek düz yazı, her liste ipuçlu.
  - Kartlar adlarının satırından sürüklenir (`overviewX/Y`, `magnifierX/Y`); Büyüteç resmine gelen imleçten kaçar, Genel
    bakış yanında çalışılırken solar.

- **Kalınlık listeleri DXF'in 24 değeri ve Diğer…; projenin kalem kalınlıkları; ekrandaki kalınlık çarpanı (1 Aralık
  2026, G30-27; [ADR 9369](../adr/9369-line-weight-lists-own-weights-pens-and-screen-factor.md)).**
  - Ortak `kentos_contracts::line_weights`: DXF'in 24 değeri, ISO 128 dizisi, en yakın DXF değeri, kalemler. Listeler
    (Öznitelikler, şerit, katman, ölçü, stil) `ribbon_panels::weights`'ten; Diğer… (`weight_ask`) DXF notuyla.
  - `settings.pens` ve `cad.settings.set`'in `pens`'i: kalınlığı değişen kalem nesneleri ve katmanları götürür (tek
    adım “Kalem kalınlıkları”); .kcad'in ilk adlı uzantısı `kentos.pens`. `graphics.lineWeightScale` ekranda çarpar.

- **Çizgi kalınlığının boyu; şeritte grubun adı yalnız başlık, seyrek araçlar Diğer ⌄'de (30 Kasım 2026, G30-26,
  G30-28/29/30; [ADR 9367](../adr/9367-line-weight-size-paper-true-or-screen.md),
  [ADR 9368](../adr/9368-ribbon-more-button-view-settings-and-same-choices.md)).**
  - `graphics.lineWeightSize`: Kâğıt kalınlığı (uzakta 1/1,5/2,5 px kademeleri), Gerçek boy, Ekranda sabit; pafta
    hep kâğıt genişliği. Görünüş'te Çizgi kalınlığı ▾, Yazıların boyu'nun dört değeri ayarlarla aynı adla.
  - Görünüş'ün ayar düğmesi Çizim motoru'na açılır (`view.engineSettings`); Tam ekran Paneller'de görünür.

- **Çoklu çizginin Kapat/Geri/Bitir'i önde; kapalı şeklin alanı söylenir; macOS kısayolları ⌘/⌥ (30 Kasım 2026,
  G30-21…25, G30-33; [ADR 9366](../adr/9366-polyline-options-areas-said-tags-mac-keys-and-colour-words.md)).**
  - Kapalı çoklu çizgi çevre ve alanı söyler, sonraki ilk adımda “son alan”; sıfır uzunlukta etiket yok.
  - Başlangıç, Menülerde ara, şerit daraltma, ayarlar ve hızlı erişim ipuçları `keys::shown`; tema rengi adıyla.

- **CAD ekseni ayarlarda; Yay ve Elips açısı proje biriminde; ölçekte nokta yok (30 Kasım 2026, G30-18/19/20;
  [ADR 9365](../adr/9365-cad-axes-in-settings-arc-angles-in-the-project-unit-and-scales-without-points.md)).**
  - Birim ve ölçek'in açı açıklaması, önizlemesi ve bandı projenin `Format`'ından: CAD'de X,Y (X doğu), açı doğudan
    saat yönünün tersine.
  - Yay ve Elips yazılan açıyı proje biriminden okur, birimi söyler. Ölçekler `1:1000`, `1:25 000`
    (`kentos_num::text::scale_number`).

- **Nokta, Nokta katmanına; Mac'te ⌫ siler; Yay ve Elips'in yöntemi görünür (30 Kasım 2026, G30-15/16/17;
  [ADR 9364](../adr/9364-map-point-layer-mac-backspace-and-named-methods.md)).**
  - Standart Nokta katmanı varsa Nokta oraya yazar, satırda Katman (T); T etkin katmana geçer, oturum boyunca kalır.
  - macOS'ta ⌫ seçimi siler (seçim varken, komut sürmezken). Yöntemli bölünmüş düğmenin yüzü “Yay · B-M-A” der,
    listede işaretli; Yay'ın ilk istemi yöntemin adıyla başlar.

- **KentOS Harita: iş yapısı ve kaynak kaydı (6 Kasım 2026; [plan/map-cad.md](../../plan/map-cad.md) MAP-01, [ADR 1200](../../docs/adr/1200-map-work-structure-and-provenance.md)).**
  Harita projesinin `settings.mapWork`'ü (`.kcad` şema 188): öğeler (kampanya, referans, çalışma, tasarım,
  denetim, teslim; katmanları ve varsa dosyası ile SHA-256 revizyonu) ve türetme kayıtları (nesneler, kaynak öğe,
  revizyon, işlem). Anlam katman profilinde (nesne katmanının ya da üstündeki grubun öğesinin), ilişki kayıttadır; yeni
  nesne türü yok. `map.work.query`/`.edit`; Harita işi paneli ve Öznitelikler'in Kaynağı bölümü yalnız Harita'da.
  Onay ofisin teslim kaydıdır, kurum onayı değildir. Komutların kaydı kendiliğinden yazması sonraki iştir.
  [ADR 1201](../../docs/adr/1201-map-work-relative-files-relink-and-contextual-tools.md): öğe dosyasının göreli yolu
  (şema 193; açılışta, `map.work.query drawing`'de, Paketle ve `cad.assets.check`'te), yeniden bağlamada aynı içeriği
  yükleyen dış başvurunun da geçmesi, `release` (Bağımsız yap), bağlamsal sekmelerde yalnız Harita'nın **Harita işi**
  paneli (Kaynağını göster, Bağımsız yap) ve panelde Seçimi türet. Bağlı GeoPackage'ın bağı geri alma dışında kaldığı için
  yeniden bağlamaya katılmaz, uyarılır.

- **Ölçeklerin özeti ve `cad.crs.factors` (6 Kasım 2026; MAP-02, [ADR 1231](../../docs/adr/1231-scale-summary-and-crs-factors.md)).**
  Durum çubuğunun ölçek menüsünde (CAD ve CBS) alt menü: çizim ölçeği, ekran, projeksiyon/yükseklik/birleşik çarpan;
  yerel projede yok. Python/MCP için salt okunur `cad.crs.factors`.

- **Topolojik düzenlemede kilitli komşuda durdur (6 Kasım 2026; MAP-07, [ADR 1261](../../docs/adr/1261-topological-editing-stops-at-a-locked-neighbour.md)).**
  `drafting.topologyStopOnLocked` (ilk değer kapalı: ADR 0160'taki ayırma); açıkken kilitli komşuyla paylaşılan sınır
  hiç yazılmaz, `shared_boundary_locked`.

- **Saha kodları ve Kodla çiz (6 Kasım 2026; MAP-04, [ADR 1360](../../docs/adr/1360-field-codes-and-kodla-ciz.md)).**
  Veri profilinin sınıflarında `codes`; yerleşik `harita-varliklari` profili; `map.features.code` (Harita + GIS).

- **GNSS baz ağı dengelemesi (6 Kasım 2026; MAP-05, [ADR 1380](../../docs/adr/1380-gnss-baseline-network-adjustment.md)).**
  `cad.survey.baselines` salt okunur: korelasyonlu ECEF bazlar, sabit/ağırlıklı kontrol, minimal datum, m0/χ²/Baarda.

- **Aday uzlaştırma (7 Kasım 2026; MAP-04, [ADR 1760](../../docs/adr/1760-asset-candidate-reconciliation.md)).**
  `map.features.reconcile`: iki kaynağın adayları yarıçapla gruplanır (uyuşan, tek, çelişen, var olan); tek kabul,
  çelişki düzeltme ister; adaylar `Eşleştirme` (8 Kasım 2026'ya dek `Uzlaştırma`) ile işaretlenir ve tekrar okunmaz; köken öznitelikte; `.kcad` değişmedi.

- **Arşivden GNSS ağı (7 Kasım 2026; MAP-03/05, [ADR 1740](../../docs/adr/1740-gnss-network-from-archive.md)).**
  `.kcad` şema 199 (`mapSurvey`'de `bz-N` baz, `bn-N` bilinen nokta, `da-N` dengeleme; `method: network`); GVX 1.0
  okuyucu; `map.survey.network` iki aşama (serbest, bilinen noktalara dayalı), BÖHHBÜY C1/C2/C3 kural paketi
  (`catalog/v1/rules/gnss-ag-bohhbuy-2018.json`); `map.survey.edit network` kabul (uyuşumsuzda, düşen testte, aynı ağda
  ret); masaüstü Ölçme › GNSS arşivi › Ağı dengele.

- **Harita'da proje ağacı (7 Kasım 2026; MAP-20, [ADR 1720](../../docs/adr/1720-map-project-tree-and-rebuild.md)).**
  `.kcad` şema 198 (Harita'nın `road.drawings`/`autoRebuild`, sıfır hattı çizimi); `road.project.*` Harita'yı kabul
  eder; sıfır hattı iki yüzeyin damgasıyla tutulur.

- **Geçirimsiz alan ve erişim (7 Kasım 2026; MAP-10, [ADR 2040](../../docs/adr/2040-impact-impervious-and-access.md)).**
  `cad.scenarios.impact` + `impervious` (kullanıcının payları) ve `access` (kullanıcının uzaklığı; ağırlık merkezinden
  çekirdeğin kesin uzaklığı); değer verilmezse ölçü yok; ret `invalid_input`.

- **Yol devamlılığı ve üst plan kapsaması (7 Kasım 2026; MAP-09, [ADR 2020](../../docs/adr/2020-zoning-road-continuity-and-upper-plan.md)).**
  `cad.zoning.check` + `outsideUpper` (alt plan üst planın dışında) ve `roadGap` (kopuk yol aksı; Yollar katmanı
  isteğe bağlı); sarkan uç kuralı bağlantı olarak kendi katmanının alanlarını alır, plan sınırları yolların katmanına konur.

- **Sınır grafiği (7 Kasım 2026; MAP-08, [ADR 2000](../../docs/adr/2000-parcel-boundary-graph.md)).** `cad.parcels.boundaries`
  salt okunur: köşeler, sınırlar (iki yanındaki parsel), komşuluk; sorunlar `missingVertex`, `splitCorner`, `overlap`;
  kimlikler geometriden türetilir, kalıcı kayıt değil; Parsel alan denetimi › Sınır grafiği….

- **Topoloji denetimi İşlem araç kutusunda (7 Kasım 2026; MAP-07, [ADR 1980](../../docs/adr/1980-topology-check-in-processing.md)).**
  İşlem aracı `topology.check` (Topolojiyi kurallarla denetle) `cad.topology.check`'in denetimini
  (`topology_check::check_on`) salt okunur çalıştırır: bulgular tabloda, nesneler seçili; komutu
  `processing.run.topology.check` additions.json'da.

- **Paralel kaydırmada ortak sınır (7 Kasım 2026; MAP-06, [ADR 1960](../../docs/adr/1960-parallel-shift-shared-boundary.md)).**
  `cad.shapes.edit` › `edgeShift` + `topology`: komşu parsel ve çizgi uçları aynı adımda kayar, toplam alan korunur,
  `neighbours` boyları söyler; kilitli komşu `neighbour_locked` / `shared_boundary_locked`; çekirdek kuralı: kabarıklığı
  değişen kenar düzenleme sonrası uçlarıyla adlandırılır (yaylı ortak kenar).

- **İş grafiği (7 Kasım 2026; MAP-20, [ADR 1940](../../docs/adr/1940-project-graph.md)).** `road.project.graph` salt
  okunur: katman → yüzey → çizim → pafta kenarları, çizimin tarifi (komut, sürüm, girdi, kaynak damgaları o zaman/şimdi);
  güncel olmayan çizimi gösteren pafta teslim edilemez; pafta zemini baskı denetimiyle ortak (`map_ground`,
  `drawing_within`); Proje ağacı › İş grafiği…; işlem sürümü ve çıktı revizyonu henüz kayıtta yok.

- **Saha paketi (7 Kasım 2026; MAP-19, [ADR 1920](../../docs/adr/1920-field-package.md)).** `cad.field.package`: tasarım
  (noktalar, çizgiler, yüzey) tek `.zip`'te; revizyon, Uygulama kontrolünün tasarım özeti, kalıcı kimlikler, EPSG,
  epok, kot sistemi, yalnız verilen sınırlar ve notlar; sayılar yuvarlanmaz; ret `invalid_field_package`; çizim değişmez.

- **Uygulama kontrolü (7 Kasım 2026; MAP-19, [ADR 1700](../../docs/adr/1700-asbuilt-check.md)).** `cad.asbuilt.check`
  salt okunur: ölçülen ↔ tasarım noktası/yüzeyi/çizgisi; sınırlar kullanıcının; `designDigest`/`designChanged`; ret
  `invalid_asbuilt_check`.

- **Paftada koordinat bilgisi (7 Kasım 2026; MAP-18, [ADR 1680](../../docs/adr/1680-sheet-coordinate-facts.md)).**
  `kentos_project::facts`; pafta `@datum`, `@elipsoit`, `@projeksiyon`, `@kot_sistemi`, `@epok`, `@ikinci_sistem`,
  `@epsg_kodu` (ayrılmış değil); baskı bulgusu `crs_text_mismatch`.

- **Dışa aktarma kaybı denetimi (7 Kasım 2026; MAP-17, [ADR 1660](../../docs/adr/1660-exchange-round-trip-check.md)).**
  `file.exchange.check` (headless): KentOS yazıcısı + okuyucusuyla gidiş-dönüş; `numeric` ve `losses` ayrı; ret
  `exchange_unreadable`; GeoParquet'in yay merkezi ilk noktaya göreli.

- **Paftada kuzey bilgisi (7 Kasım 2026; MAP-18, [ADR 1900](../../docs/adr/1900-sheet-north-facts.md)).** Pafta yazısı
  `@yakinsama`, `@manyetik_sapma` (WMM2025, paftanın tarihinde), `@grid_manyetik` okur: bağlı haritanın ya da ilk
  haritanın merkezinde, kuzey diyagramının sözleri ve toplamıyla; bilinmeyen boştur.

- **Destek matrisi (7 Kasım 2026; MAP-17, [ADR 1880](../../docs/adr/1880-exchange-support-matrix.md)).**
  `file.exchange.matrix`: açık çizimin altı biçimle gidiş-dönüşü, on özellik satırı (korunur, yaklaşık, dönüşür,
  eklenir, kaybolur); her sütun file.exchange.check'in cevabı; pencerede Tüm biçimler.

- **Hat profili (7 Kasım 2026; MAP-16, [ADR 1860](../../docs/adr/1860-pipe-run-profile.md)).** `cad.pipes.profile`: bir
  borudan akış yönünde hattın boykesiti (zemin, akar, tepe, bacalar, dokuz bant), değerler denetiminkiler, çizim yol
  boykesitinin kurallarıyla (×10, 2,5 mm); ret `invalid_pipe_run`; Boru hattı denetimi penceresinde Hat profilini çiz.

- **Boru hattı denetimi (7 Kasım 2026; MAP-16, [ADR 1640](../../docs/adr/1640-gravity-pipe-check.md)).** `cad.pipes.check`
  salt okunur: altyapı ağının boruları cazibeli hat; örtü/eğim sınırları kullanıcınındır (EK-1 okunamadı, değer yok);
  birim hatası önerilir, düzeltilmez; retler `invalid_pipe_check`, `not_a_pipe_network`.

- **Kazı ve dolgu bölgeleri (7 Kasım 2026; MAP-15, [ADR 1840](../../docs/adr/1840-cut-and-fill-zones.md)).**
  `road.terrains.cutfill`: farkın bölgeleri delikli alan (bantlı ya da kazı/dolgu), alan ve hacim öznitelikte, toplamlar
  compare'inki; çizim iki yüzeyle tutulur, `.kcad` şema 205; sıfır payı 1 nm, halka kuralı 1 µm; ret `no_cut_fill`.

- **Sıfır hattı (7 Kasım 2026; MAP-15, [ADR 1620](../../docs/adr/1620-cut-fill-zero-line.md)).** `road.terrains.zeroline`:
  iki yüzeyin kazı-dolgu sınırı, 3B çoklu çizgi, tek adım; ret `no_zero_line`.

- **Hacim yöntemi ve katsayılar (7 Kasım 2026; MAP-15, [ADR 1600](../../docs/adr/1600-surface-volume-method-and-factors.md)).**
  `road.terrains.compare`: `method` tin | grid (+`cell`), ızgarada `exact` TIN yanında; `cutFactor`/`fillFactor` →
  `adjusted`, geometrik hacim değişmez; katsayı kullanıcınındır.

- **Harita projesinde tesviye ve drenaj (7 Kasım 2026; MAP-15, [ADR 1580](../../docs/adr/1580-map-project-grading-and-drainage.md)).**
  `road.platforms.*` ve `road.drainage.*` Harita'da da; `.kcad` şema 197 harita projesinin `road.platforms`'ını yazar.

- **Yüzey düzenlemeleri (7 Kasım 2026; MAP-14, [ADR 1560](../../docs/adr/1560-terrain-surface-edits.md)).**
  `TerrainSurfaceDef.edits` (addPoint, setHeight, addEdge, removeTriangle) her kuruluşta sırayla; yapılamayan
  `left`'te `edits[k]`; `.kcad` şema 196; Arazi yüzeyleri › Düzenlemeler çizimden seçimle.

- **Noktanın görünüşü ve düzenlenişi (6 Kasım 2026, sahibinin isteği; [ADR 1540](../../docs/adr/1540-point-display-and-editing.md)).**
  Simgesiz katmanın noktası dolu nokta; Giriş'te büyük Nokta; Görünüm'de Nokta adları/kodları (`graphics.pointNames`,
  `graphics.pointCodes`); listede seçili satırın Ad/Kod'u tek tıkla; Çift noktaları ayıkla › Ayıklananlar: Katmana taşı;
  üstteki kutu “Menülerde ara”.

- **Harita projesinde arazi yüzeyi (6 Kasım 2026; MAP-14, [ADR 1520](../../docs/adr/1520-map-project-terrain-surfaces.md)).**
  `road.terrains.*` Harita'da da çalışır (`holds_surfaces`); `.kcad` şema 195 harita projesinin yalnız `road.surfaces`'ını
  yazar; eğri aralığı BÖHHBÜY m. 78(1)(c)'ye göre ölçekten başlar.

- **Tarama uyumu denetimi (6 Kasım 2026; MAP-13, [ADR 1500](../../docs/adr/1500-scan-overlap-check.md)).**
  `cad.pointclouds.overlap` (Harita + CBS, salt okunur): şeritler arası RMSDz ve KOH_Z, kural paketi
  `catalog/v1/rules/lidar-uyum.json` (şerit sınırı örnek, Türk mevzuatında yok).

- **Tarama kaydı denetimi (7 Kasım 2026; MAP-13, [ADR 1800](../../docs/adr/1800-scan-registration-check.md)).**
  `cad.pointclouds.register` (Harita + CBS, salt okunur): vokselli nokta-düzlem ICP (Low 2004); dönüşüm tarifi ve 4×4
  matris, önce/sonra RMS, güç ve yatay güç (düz zemin), güvenilir kapsam (`lidar-uyum` örnek sınırı), kontrol KOH_Z'si.

- **Pafta eş yükselti eğrileri (7 Kasım 2026; MAP-14, [ADR 1820](../../docs/adr/1820-sheet-contours-by-article-78.md)).**
  `road.terrains.sheetcontours` (Harita + Yol, tek adım): BÖHHBÜY m. 78(1)(c)–(g)/Ek-3 kural paketi
  `catalog/v1/rules/esyukselti-bohhbuy-2018.json`; dik/düz üçgen kuralı, maskeli kot yazısı, detay kesme.

- **Ortofoto doğruluk denetimi (6 Kasım 2026; MAP-12, [ADR 1480](../../docs/adr/1480-orthophoto-accuracy-check.md)).**
  `cad.orthophoto.check` (raster sekmesi, salt okunur): bağımsız denetim noktaları, BÖHHBÜY m. 91(2)/54 kural paketi
  `catalog/v1/rules/ortofoto-bohhbuy-2018.json`.

- **İki ortofotonun karşılaştırılması (7 Kasım 2026; MAP-12, [ADR 1780](../../docs/adr/1780-two-orthophotos-compared.md)).**
  `cad.orthophoto.compare` (raster sekmesi › Karşılaştır, salt okunur): aynı noktaların kayması, sistematik kayma; sınır
  paketin `mosaic`'i × iri YÖA (m. 67(6), paket sürüm 2); arazi noktalarıyla her görüntünün kendi denetimi.

- **Düzenleme dağıtım taslağı (6 Kasım 2026; MAP-11, [ADR 1460](../../docs/adr/1460-readjustment-distribution-draft.md)).**
  `cad.readjustment.distribute` (Harita + CBS, salt okunur, hep taslak): oranlar kural paketinin verisi, sayılar kesin.

- **Düzenleme kapsamı (7 Kasım 2026; MAP-11, [ADR 2060](../../docs/adr/2060-readjustment-scope-and-separation-sheet.md)).**
  `cad.readjustment.scope` (Harita + CBS, salt okunur): seçili düzenleme sınırına giren parseller, ayırma çapının
  sayıları ve Yönetmelik m. 31'e göre esas alan; belirsizde esas yok. Pencere esasları kayıtlara yazar.

- **Harita işinde içerik revizyonu ve onay damgası (8 Kasım 2026; MAP-01, [ADR 2080](../../docs/adr/2080-map-work-content-revision-and-approval-stamp.md)).**
  Dosyası olmayan öğenin revizyonu tuttuğu nesnelerin özetidir (`kentos.work-content/1`): tasarımdan türetilir, değişince
  kayıt güncel değil. Onay revizyonu damgalar (`.kcad` şema 206); sonra değişen öğe “Onay eskidi”. Yalnız Harita.

- **İçe aktarmada birim bir kez (8 Kasım 2026; MAP-02, [ADR 2100](../../docs/adr/2100-import-unit-once-heights-and-raised-blocks.md)).**
  DXF/DWG okuyucusu birimi bir kez uygular (ezdxf'le beş birimde sınandı). Kotlu bloğun yükseltilmiş ya da Z'de
  ölçeklenmiş yerleştirmesi patlatılır, kotları dosyadaki yerinde; düz sembolün Z'si notla söylenir. CAD + CBS.

- **GNSS ağı ölçme epokunda (8 Kasım 2026; MAP-03, [ADR 2120](../../docs/adr/2120-network-at-the-measurement-epoch.md)).**
  Ölçme epoku girdiden ya da bazların gözlem zamanlarından; bilinen noktalar arazi ölçümünün hız ızgarasıyla oraya
  taşınır (BÖHHBÜY 15(1)(a)), ızgarasızken ret. Harita + CBS.

- **Alan adaylarının örtüşmeyle uzlaştırılması (8 Kasım 2026; MAP-04, [ADR 2140](../../docs/adr/2140-area-candidates-by-overlap.md)).**
  Bina izi ve yeşil alan adayları kesişim/birleşim oranı 0,5'i aşınca (PASCAL VOC) bir gruptur; en güvenilir iz
  Örtüşme ile yazılır. Harita; komut Python ve MCP'de.

- **GNSS ağında Madde 15(1)(c) (8 Kasım 2026; MAP-05, [ADR 2160](../../docs/adr/2160-network-similarity-article-15-1-c.md)).**
  Üç ya da daha çok bilinen noktada verilen ve serbest koordinatlar arasında 3B benzerlik; ölçeğin t testi ve C1'in
  ±3 ppm sınırı (kural paketi sürüm 2). Harita + CBS.

- **Eğimle kot ver'de aralık sahneden (8 Kasım 2026; MAP-06, [ADR 2180](../../docs/adr/2180-grade-range-picked-on-the-drawing.md)).**
  Sahneden seç iki tıkla başlangıç ve bitiş köşesini alır; komut numarayla aynı kalır. CAD (Harita + Yol).

- **Topoloji bulguları hata katmanında (8 Kasım 2026; MAP-07, [ADR 2200](../../docs/adr/2200-topology-findings-on-an-error-layer.md)).**
  Topolojiyi kurallarla denetle istenirse bulguları yerlerinde halka nokta olarak yazar: nesnelerin kalıcı kimlikleri
  ve bulgunun anahtarıyla, tek geri alma adımı (QGIS Check validity, ArcGIS Export Topology Errors). Harita + Yol + CBS.

- **Sınır grafiği çizimde, yaylı sınırda eksik köşe (8 Kasım 2026; MAP-08, [ADR 2220](../../docs/adr/2220-boundary-graph-on-the-drawing-and-arc-corners.md)).**
  `missingVertex` yayda da aranır (çembere 1 µm, kirişin yay yanında). Çizimde göster sorun halkalarını, K ve S
  numaralarını çizimin üstünde bırakır, çizim değiştikçe yeniler; İşareti kaldır siler. Komut ADR 2000'deki gibi.

- **İmar planında yola giren karar (8 Kasım 2026; MAP-09, [ADR 2240](../../docs/adr/2240-zoning-decision-inside-road-width.md)).**
  `cad.zoning.check`'in `roadWidth`'i: genişliği yazılmış yolun şeridine (aksın iki yanında yarı genişlik) yolun
  planının yol olmayan kararı giremez (PAİY m. 9(1)(b)). Harita + CBS.

- **Senaryo ölçülerinde erişim çizimde (8 Kasım 2026; MAP-10, [ADR 2260](../../docs/adr/2260-scenario-access-on-the-drawing.md)).**
  Cevapta `reach` erişen, erişmeyen ve hedef alanları adlandırır; Erişimi çizimde göster senaryonun tarafını yeşil,
  kırmızı ve kesikli çerçeveyle bırakır, İşareti kaldır siler. Harita + CBS.

- **Ayırma çapının parçaları ve koordinatları (8 Kasım 2026; MAP-11, [ADR 2280](../../docs/adr/2280-separation-sheet-parts-and-coordinates.md)).**
  `cad.readjustment.scope` kısmen giren parselin parçalarını kanonik halkalarla verir (m. 13(2)); Ayırma çapı görünümü
  köşeleri Y, X ile listeler, Çapı çizime yaz parçaları “Ayırma çapı” katmanına tek adımda yazar. Harita + CBS.

- **Ayırma çapı paftaları (8 Kasım 2026; MAP-11, [ADR 2680](../../docs/adr/2680-separation-sheets.md)).**
  `cad.readjustment.sheets`: kısmen giren her parsel için `sys:ayirma-capi` paftası; noktalar parsel başına numaralı,
  “Ayırma çapı noktaları › Ada/Parsel” katmanında; fark kesin, girmeyen kısma kalan m. 31(2); tek adım. Harita + CBS.

- **Tarama kaydında kaba hatayı atan ağırlıklar (8 Kasım 2026; MAP-13, [ADR 2300](../../docs/adr/2300-scan-registration-robust-weights.md)).**
  `cad.pointclouds.register`'ın `robust`'u: Huber (k 1,345, ölçek 1,4826 × ortanca |artık|) ya da kırpılmış ICP
  (kullanıcının payı); cevapta ağırlık raporu; Tarama kaydı'nda Ağırlık satırı. Harita + CBS.

- **Tarama kaydında kenar ve örtülme ayıklaması (8 Kasım 2026; MAP-13, [ADR 2700](../../docs/adr/2700-scan-registration-rejections.md)).**
  `cad.pointclouds.register`'ın `reject`'i: sabit taramanın kenarındaki (PCL açı ölçütü, erişim yarıçapı) ve normalleri
  kullanıcının açısından çok ayrılan eşleşmeler her adımın dışında; cevapta sayılar; Ayıkla satırı. Harita + CBS.

- **Pafta eğrilerinde tepe ve çukur kotları (8 Kasım 2026; MAP-14, [ADR 2320](../../docs/adr/2320-sheet-summit-and-pit-heights.md)).**
  `road.terrains.sheetcontours`'un `spots`'u (m. 78(1)(ğ)): en içteki kapalı eğrinin içindeki en yüksek ya da en alçak
  köşe, detay içindeki sayılmadan, kotu dm'ye kadar (Ek-3 0004, paket sürüm 2). Şev üstü ve dibi yok. Harita.

- **Yardımcı eğrinin 5/1 mm deseni (8 Kasım 2026; MAP-14, [ADR 2720](../../docs/adr/2720-auxiliary-contour-pattern.md)).**
  `cad.entities.create`'e `linePattern` (proje çizgi tipi adıyla); kural paketinde `auxiliaryPattern` (Ek-3 0003);
  pafta eğrileri yardımcı eğriyi “Yardımcı eğri (paket)” tipiyle çizer, tip yoksa ekler. Harita + Yol.

- **Kazı ve dolgu bölgelerinin yazısı ve miktar tablosu (8 Kasım 2026; MAP-15, [ADR 2340](../../docs/adr/2340-cut-fill-zone-labels-and-quantity-table.md)).**
  `road.terrains.cutfill`'in `labels`'ı (tür ve hacim, iç noktada) ve `table`'ı (bölgeler, kazı, dolgu, net); tutulan
  çizimle birlikte yeniden çizilir. Harita + Yol.

- **Kazı ve dolgu bölgesinin en derin yeri (8 Kasım 2026; MAP-15, [ADR 2740](../../docs/adr/2740-cut-fill-zone-deepest-places.md)).**
  `road.terrains.cutfill`: her bölgenin en derin yeri ve derinliği çekirdeğin parça köşelerinden (1 nm içinde eşitse en
  batı, sonra en güney); `depths` nokta ve “derinlik/yükseklik” yazısı; Fark'ta En derin yer. Harita + Yol.

- **Başka bir altyapı ağının borularına açıklık (8 Kasım 2026; MAP-16, [ADR 2360](../../docs/adr/2360-pipe-clearance-to-another-network.md)).**
  `cad.pipes.check`'in `clearance`'ı: kesişimde düşey açıklık ve üstteki boru, kesişmeyen çiftte yatay açıklık; en az
  açıklıklar ve üst taraf kullanıcının, iç çaplarla (et kalınlığı katılmaz). Harita + Yol + CBS.

- **Hat profilinde kesişen borular (8 Kasım 2026; MAP-16, [ADR 2760](../../docs/adr/2760-crossing-pipes-in-the-pipe-profile.md)).**
  `cad.pipes.profile`'ın `crossing`'i: başka ağın hattı planda kesen boruları açıklığın kurallarıyla, `crossings`'te
  uzaklık, akar ve çapla; akarı bilinen her biri çap × abartı elips (çapsızı nokta), üstünde ad ve akar kotu; kotsuz
  boru çizilmez. Boru hattı denetimi'nde kesişen borular kutusu. Harita + Yol + CBS.

- **Dışa aktarma denetiminde bloklar, tablolar ve ilişkiler (8 Kasım 2026; MAP-17, [ADR 2380](../../docs/adr/2380-exchange-blocks-tables-relations.md)).**
  `file.exchange.check` blok tanımı ve ilişki olmadan kurulan kopyaya okur; blockChanged, tableChanged, relationLost;
  matriste Bloklar, Tablolar, İlişkiler. DXF tabloyu KentOS XDATA'sıyla taşır, başka program çizgi ve yazı görür.

- **Teslim paketinde devir dosyaları (8 Kasım 2026; MAP-17, [ADR 2780](../../docs/adr/2780-delivery-package-open-files.md)).**
  `file.package`'ın `exchange`'i: paketin nesneleri açık biçimlerde `devir/`'e, her dosya teslim edildiği hâliyle geri
  okunur; matris ve denetimler cevapta ve `paket.json`'da, Türkçesi `devir/devir-raporu.csv`'de (sözler
  `kentos_commands::exchange_words`'te ortak); Paketle'de Devir dosyaları. CAD + CBS.

- **Paftada ölçme kalite notu (8 Kasım 2026; MAP-18, [ADR 2400](../../docs/adr/2400-sheet-survey-quality-note.md)).**
  `@konum_dogrulugu`, `@yukseklik_dogrulugu`, `@ag_dengelemesi`, `@olcme_kalitesi` projenin GNSS arşivinden
  (`kentos_project::survey_facts`); arşivsiz projede baskı denetimi `survey_quality_missing` der. CAD + CBS.

- **Haritanın gösterdiği noktaların kalitesi (8 Kasım 2026; MAP-18, [ADR 2800](../../docs/adr/2800-map-scoped-survey-quality.md)).**
  Not ve değerler haritanın çerçevesinin yerdeki köşeleri içindeki kabul noktalarından (`survey_facts_where`,
  `kentos_plot::survey_scope`, `RenderInputs.map_surveys`); bağlı yazı haritasınınkini, bağsız yazı ilk haritanınkini
  okur; nokta göstermeyen harita bunu söyler. CAD + CBS.

- **Dönen kaydın kendi saha paketiyle denetlenmesi (8 Kasım 2026; MAP-19, [ADR 2420](../../docs/adr/2420-field-record-checked-with-its-package.md)).**
  `cad.asbuilt.check`'in `package`'ı: özet beklenen olur, boş sınırlar paketten, sistem/epok/kot farkı söylenir
  (dönüştürülmez). Harita + Yol + CBS.

- **Kaydın kendi paketinin tasarımıyla denetlenmesi (8 Kasım 2026; MAP-19, [ADR 2820](../../docs/adr/2820-record-checked-with-its-package-design.md)).**
  `cad.asbuilt.check`'in `packageDesign`'ı: tasarım paketin noktaları ve çizgileri, özetine geri okunarak; katmanlar
  yalnız çizimdeki değişimi söyler. Uygulama kontrolü'nde paketin tasarımıyla. Harita + Yol + CBS.

- **Çizim kaydında işlem sürümü ve çıktı revizyonu (8 Kasım 2026; MAP-20, [ADR 2840](../../docs/adr/2840-drawing-record-version-and-revision.md)).**
  `RoadDrawingDef`'in `version` ve `revision`'ı, `.kcad` şema 209; İş grafiği'nin tarifinde `made`/`revision`, masaüstünde
  Revizyon sütunu. Eski kayıtta yok, tahmin edilmez. Harita + Yol.

- **Ortofoto dikiş ölçümü dikiş hattı boyunca (8 Kasım 2026; MAP-12, [ADR 2860](../../docs/adr/2860-orthophoto-seam-along-a-drawn-line.md)).**
  `cad.orthophoto.compare`'in `seam.line`'ı: yerler hattın başından adım aralıklı, örtüşmedekiler ölçülür; `station`,
  `seam.line` (uzunluk, yerler, dışarıdakiler). Ortofoto karşılaştırması'nda Dikiş hattı. CAD + CBS.

- **Harita işinde onaydan sonra değişen nesneler (8 Kasım 2026; MAP-01, [ADR 2880](../../docs/adr/2880-map-work-objects-changed-since-approval.md)).**
  Onay dosyasız öğenin nesnelerini özetleriyle tutar (`approvedObjects`, listenin özeti damgadır; `.kcad` şema 210).
  Onayı eskimiş öğenin `changes`'i eklenen, silinen ve değişen nesneleri sayar; Harita işi'nde Değişenler satırı onları
  seçer. Yalnız Harita.

- **Ölçme çarpanları çizginin kendi yüksekliğinde (9 Kasım 2026; MAP-02, [ADR 2900](../../docs/adr/2900-survey-factors-at-each-line-s-own-height.md)).**
  `cad.crs.factors`'ta `heights`, `elevations` (kotlar projenin kotlarıyla ve geoit modeliyle elipsoit yüksekliğine;
  tahmin yok) ve `lines`. Kutupsal alım ve `cad.survey.points` her alımı uçlarının ortalama elipsoit yüksekliğinde
  indirir; pencerede h sütunu. CAD + CBS.

- **GNSS arşivi panelinde bazlar ve dengelemeler (9 Kasım 2026; MAP-03, [ADR 2920](../../docs/adr/2920-archive-panel-baselines-and-adjustments.md)).**
  Bazlar, Bilinen noktalar ve Dengelemeler grupları; satırlar noktaları seçer, düğmeler nedenle dışlar ya da geri alır;
  sonradan dışlanan bazı olan dengeleme güncel değil. Sözleşme değişmedi. Yalnız Harita.

- **Detay eşleştirmede ızgara dizini (9 Kasım 2026; MAP-04, [ADR 2940](../../docs/adr/2940-reconcile-grid-index.md)).**
  `map.features.reconcile` yalnız kutuları buluşan çiftleri dener ve var olan varlığı ızgaradan arar; cevap bütün
  çiftlerinkiyle aynı, süre doğrusal (debug, 10 000 kümede 38 s'den 0,25 s'ye). Harita.

- **Hata elipsleri çizimde (9 Kasım 2026; MAP-05, [ADR 2960](../../docs/adr/2960-network-error-ellipses-drawn.md)).**
  `map.survey.edit network`'ün `ellipses`'i: kabulde her noktanın elipsi büyütülerek, büyük ekseni meridyen
  yakınsaması çıkarılmış yönde, aynı adımda ve dayanan kaydıyla çizilir; Ağ dengelemesi'nde Hata elipsleri. Harita.

- **Eğimle kot ver'de aralık çizimde (9 Kasım 2026; MAP-06, [ADR 2980](../../docs/adr/2980-grade-range-marked-on-the-drawing.md)).**
  Pencere açıkken başlangıç ve bitiş köşeleri halkalı, aradaki yol (yayıyla) vurgulu; Sahneden seç'te bitiş beklenirken
  yalnız başlangıç. Komut değişmedi. CAD (Harita + Yol).

- **Paralel kaydır önizlemesinde birlikte kayan komşu köşeler (9 Kasım 2026; MAP-07, [ADR 3000](../../docs/adr/3000-shift-preview-marks-carried-vertices.md)).**
  Topolojik düzenleme açıkken yer değiştirecek her komşu köşe gideceği yerde halkalı, etiket sayısını söyler. Komut
  değişmedi. CAD + CBS'nin tipli katman düzenlemesi.

- **Sınır grafiği'nde satır çizimde (9 Kasım 2026; MAP-08, [ADR 3020](../../docs/adr/3020-boundary-graph-row-on-the-drawing.md)).**
  Tabloda seçilen satıra Çizimde göster gider ve onu vurgu renginde öne çıkarır (sınır eğrisi boyunca, köşe ve sorun
  çift halkayla); kimliğiyle tutulur. Komut değişmedi. Harita + CBS'nin tipli parsel katmanı.

- **Yola giren kısımlar çizimde (9 Kasım 2026; MAP-09, [ADR 3040](../../docs/adr/3040-road-width-overlaps-hatched.md)).**
  İmar planı denetiminin Seç ve göster'i yol genişliğine giren karar ve parsel kısımlarını İşareti kaldır'a dek tarar;
  özet parsel başına toplamı (birden çok yoldan) söyler. Komutun cevabı aynı. Harita + CBS.

- **Altyapıya yakınlık çizimde (9 Kasım 2026; MAP-10, [ADR 3060](../../docs/adr/3060-infrastructure-nearness-on-the-drawing.md)).**
  `cad.scenarios.impact`'in `near`'ı yakın/uzak alanları ve hatları kimlikleriyle verir; Senaryo ölçüleri'nde
  Altyapıyı çizimde göster. Yakınlıktır, kapasite ya da bağlantı hakkı değil. Harita + CBS.

- **Dış parçaların parsel numaraları (9 Kasım 2026; MAP-11, [ADR 3080](../../docs/adr/3080-separation-sheet-outside-part-numbers.md)).**
  `cad.readjustment.sheets`'in `numbers`'ı: dışarıda kalan parçalara verilmiş numaralar Kısımlar'da (m. 13(3));
  Ayırma çapı görünümünde Dış parça no kutusu. KentOS numara vermez; tescil bildirimi TKGM'nin biçimini bekler. Harita + CBS.

- **Dönüşüm uygula (9 Kasım 2026; MAP-13, [ADR 3100](../../docs/adr/3100-apply-a-transform-to-a-point-cloud.md)).**
  İşlemler aracı `pointcloud.transform`: bulut 16 sayılık afin matrisle yeni dosyaya taşınır (kaynağın ızgarası, yarım
  sıfırdan uzağa); Tarama kaydı'nda Buluta uygula kaydın matrisini getirir. Kaynak ve koordinat sistemi değişmez. Harita + CBS.

- **Şev üstü ve dibi kotları (9 Kasım 2026; MAP-14, [ADR 3120](../../docs/adr/3120-sheet-slope-top-and-bottom-heights.md)).**
  `road.terrains.sheetcontours`'un `slopes`'u: şevlerin üst ve dip çizgilerinin köşeleri, kotları yüzeyden dm'ye
  (m. 78(1)(ğ)); Pafta eğrileri'nde Şevler (ğ) satırı. Aralık ya da eşik uydurulmaz. Harita + Yol.

- **Stok hacmi (9 Kasım 2026; MAP-15, [ADR 3140](../../docs/adr/3140-stockpile-volume-over-a-boundary-base.md)).**
  `road.terrains.stockpile` (salt okunur): yığının hacmi sınırının köşelerinden çizilen tabana göre (en alçak, en yüksek,
  ortalama, eğimli düzlem, kot; Pix4D'nin tabanları); Arazi › Analiz › Stok hacmi. Geometrik hacimdir. Harita + Yol.

- **Boru kesişimleri planda (9 Kasım 2026; MAP-16, [ADR 3160](../../docs/adr/3160-pipe-crossings-on-the-drawing.md)).**
  Boru hattı denetimi'nde Kesişimleri göster: kesişimler ve yakın geçişler açıklıklarıyla, komutun bulgusunun renginde;
  İşareti kaldır'a dek kalır, çizim değişince yeniden hesaplanır. Komut değişmedi. Harita + Yol + CBS.

- **Paketin ızgaraları (9 Kasım 2026; MAP-17, [ADR 3180](../../docs/adr/3180-delivery-package-grids.md)).**
  Paketle projenin adladığı NTv2, geoit ve hız ızgaralarını cihazın kütüphanesinden `izgaralar/<SHA-256>` olarak taşır
  (dosya türü `grid`); bulunmayanı ayarın yeriyle söyler. CAD + CBS.

- **Kalite notu kırpma şekliyle (9 Kasım 2026; MAP-18, [ADR 3200](../../docs/adr/3200-sheet-survey-quality-by-clip-shape.md)).**
  Haritanın ölçme kalitesi notu çerçeve yerine haritanın kırpma şeklinin (dikdörtgen, çokgen, atlas nesnesi) gösterdiği
  noktalarla; içerilme kesin yüklemle. CAD + CBS.

- **İzlemede dönemlerden doğru ve iki eşik (10 Kasım 2026; MAP-19, [ADR 4840](../../docs/adr/4840-monitoring-trend-and-thresholds.md)).**
  İzleme dizisine `trend` (güven): üç ya da daha çok günlü dönemde noktanın doğu, kuzey ve kot doğrusu, σ'ları, Student
  t'yle anlamlı hareket (`fit`); `thresholds` (uyarı, alarm) her noktaya `state` ve `exceeded`. Eşikler kullanıcının,
  yönetmelik değeri yok. Uygulama kontrolü › İzleme › Dönem dizisi. Harita + Yol + CBS.

- **Atlas sayfasının görünüşü (10 Kasım 2026; MAP-18, [ADR 4820](../../docs/adr/4820-atlas-page-look.md)).**
  `file.export.atlas` sayfalar yapılınca her sayfanın `look`'u (çizdiğinin SHA-256'sı, yayının damgaları dışarıda) ve
  değişen sayfanın `changes[].look`'u (same: yalnız çizmediği değişti); kayıtta da. CAD + CBS.

- **Kurum eşlemesinde ad dönüşümünün biçimi (11 Kasım 2026; MAP-17, [ADR 5180](../../docs/adr/5180-institution-name-form.md)).**
  Eşlemenin `names`'i (`lowerCamelCase`: TUCBS VTS §5.2.3; `upperSnakeCase`: BÖHHBÜY Ek-1'in yazımı, kural değil;
  `letters` keep ya da ascii) eşlemenin yazmadığı alan adlarını yazar; eşlemenin kendi adları önce. Yazılamayan ya da
  katlanmış adla çakışan ad eşlemeyi geçersiz kılar. `cad.profiles.names` salt okunur tablo; Veri profili › Kurum adları,
  Biçimi eşlemeye yaz. Ek-1 kodları türetilmez, eşlemede yazılır. CAD + CBS.

- **Tanımlı özniteliğin boşluklu etiketinin geri adı (10 Kasım 2026; MAP-17, [ADR 4800](../../docs/adr/4800-dxf-defined-attribute-name-back.md)).**
  Etiketi adından başka yazılan ATTDEF'in KentOS verisinde `tagname`; geri okumada tanım ve eklemelerin değerleri adı alır,
  dosya kazanır (büyük harfli etiket uyar, değişen etiket ad olur ve söylenir). İstem ad kaynağı değil. CAD + CBS.

- **Dış çap, hattın dış duvarı, kanal yönetmeliklerinin kural paketi (10 Kasım 2026; MAP-16, [ADR 4780](../../docs/adr/4780-pipe-outer-diameter-own-walls-and-sewer-rules.md)).**
  `diameter.outer` (et = (dış − iç) / 2; etle uyuşmazsa `wallMismatch`); hat profilinde kendi borularının dış duvarları;
  `cad.pipes.check`'in `rules`'u `catalog/v1/rules/kanal-csb-2017.json`'dan (atıksu EK-1, yağmursuyu Çizelge 1.4):
  yazılmayan sınırlar paketten, `class`, `noRule`, `exceptionalSlope`, `longSpan`. Boru hattı denetimi › Kural. Harita +
  Yol + CBS.

- **Ayırma çapında sığmayan numara kılavuzla dışarıda (10 Kasım 2026; MAP-11, [ADR 4680](../../docs/adr/4680-separation-number-on-a-leader.md)).**
  `cad.readjustment.sheets`'in `numberLeader`'ı: numara tam boyda sığmazsa küçültülmeden, yatay, kılavuzla dışarıda
  (uç parçanın etiket yeri, iniş doğu sınırdan bir boy öte); cevapta `leader`. Düzenleme › Ayırma çapı › Sığmayan
  numara. Harita ve CBS.

- **Senaryo ölçülerinde ağ üzerinden erişim, eğim haritası, ölçüler çizimde (11 Kasım 2026; MAP-10, [ADR 5060](../../docs/adr/5060-scenario-network-access-slope-map-and-record.md)).**
  `cad.scenarios.impact`'in `access.network`/`connect`'i (projenin Ağlar'daki ağı boyunca; merkez ağa bağlanır,
  kullanıcının sınırından uzaksa ağa bağlanamaz, eksik; yollar `reach`'te) ve `slope.map`'i (parçalar sınıfıyla); yeni
  `cad.scenarios.record` (Ölçüleri çizime yaz: tablo, damgalar öznitelikte, `.kcad` şeması aynı); `records` tablonun
  güncel ya da eskimiş olduğunu söyler. Senaryo ölçüleri › Erişim ağı / bağlanma, Eğimi çizimde göster. Harita + CBS.

- **Dışarıdaki numaranın çakışma denetimi; değer esaslı dağıtım (11 Kasım 2026; MAP-11, [ADR 5080](../../docs/adr/5080-separation-number-clear-and-value-distribution.md)).**
  `cad.readjustment.sheets`'in kılavuzlu numarası en yakın temiz yere (1–3 boy; doğu, batı, kuzey, güney, ara yönler):
  çizimin gösterilen çizgileri, alan sınırları, yazıları, kılavuzları, noktaları ve paftanın öbür numaraları engel;
  temiz yer yoksa en aza değen yer, `clear`/`clashes` ve `number_crowded`. `cad.readjustment.distribute`'a `basis: value`:
  kütle değer oranında (BauGB § 56–57), değerler ve kaynakları kullanıcının, her cevapta `value_basis_not_a_rule`
  (yönetmelikte kural değil). Harita ve CBS.

- **Senaryo ölçülerinde eğim sınıfları ve bakı (10 Kasım 2026; MAP-10, [ADR 4660](../../docs/adr/4660-scenario-slope-classes-and-aspect.md)).**
  `cad.scenarios.impact`'in `slope.classes`'ı (kullanıcının sınırları, %) ve `slope.aspect`'i (sekiz yön ve Düz, ArcGIS'in
  Surface Aspect'i) ölçü satırları olarak. Senaryo ölçüleri › Eğim sınıfları (%) / bakı. Harita + CBS.

- **İmar denetiminde sembol uyuşmazlığı; hata katmanları GeoPackage'a (10 Kasım 2026; MAP-09, [ADR 4640](../../docs/adr/4640-zoning-symbol-mismatch-and-error-geopackage.md)).**
  `cad.zoning.check`'in `symbolMismatch`'i (sembol karardan, tablo ADR 4240'ın); imar ve topoloji hata katmanları İşlem'in
  Sonucun yeri ile GeoPackage tablosu olur, çizim değişmez. Harita + CBS.

- **Plan değişikliği taslağı; sembol seçimleri projede (11 Kasım 2026; MAP-09, [ADR 5040](../../docs/adr/5040-zoning-plan-change-draft-and-kept-symbols.md)).**
  `.kcad` şema 250 `settings.zoningPlan`: `cad.zoning.symbolize`'ın `keep`'i
  seçimleri projede saklar, saklı seçim tablodan önce okunur (`from` `project`, geçersizi `kept_symbol_ignored`); yeni
  `cad.zoning.draft` taslağı (plan, sürüm, MPYY m. 9(4) gerekçesi, alanın önce ve sonra değeri) saklar ya da siler,
  yürürlükteki karar alanlarına yazmaz; kullanıma göre alanlar ve m. 26 konuları (`infrastructureLess`, `densityUp`,
  `heightUp`); denetimin `draftStale`'i. Taslak onaylı değişiklik değildir. Harita + CBS.

- **İfrazda komşunun sınırının bölünmesi (10 Kasım 2026; MAP-08, [ADR 4620](../../docs/adr/4620-subdivision-splits-neighbour-boundary.md)).**
  `cad.parcels.record`: yeni köşe güncel komşunun düz sınırının içindeyse (1 µm) ve parçalar belgenin sınırlarıysa
  sınır bölünür, komşunun halkası parçaları alır, eski sınır kapanır; `boundariesSplit`, `neighbours`. Harita + CBS.

- **Belge taslağı ve onayı, belgedeki kenar ölçüleri, yaylı sınırın bölünmesi (11 Kasım 2026; MAP-08, [ADR 5020](../../docs/adr/5020-parcel-document-drafts-lengths-and-arc-split.md)).**
  `cad.parcels.record`'un `lengths`'i (ya da alanın Kenar ölçüleri (m)'si) belgenin kenar ölçülerini yazar; `cad.parcels.records`
  her ölçüyü sınırın boyuyla BÖHHBÜY m. 48(1)'in d = 0,05 + 0,001·S m sınırına göre okur (`overLimit`). `draft` belgeyi
  taslak yazar, güncel kayıt değişmez; `cad.parcels.approve` dışarıda verilen onayı yazar (taslak sıradaki numarayla
  belge olur; KentOS onay vermez), `cad.parcels.withdraw` taslağı kaldırır. Yeni köşe komşunun yaylı sınırının çemberine
  düşerse yay bölünür. `.kcad` şema 249. Harita + CBS.

- **Köşe sil'de aynı dairenin iki yayı tek yay (11 Kasım 2026; MAP-07, [ADR 5000](../../docs/adr/5000-vertex-delete-joins-arcs-of-one-circle.md)).**
  `cad.entities.vertex`'in `joinArcs`'ı (uzunluk toleransı, yalnız Köşeyi sil): aynı yöne dönen, merkez ve yarıçapı
  tolerans içinde iki yay süpürmeleri toplanarak tek yay olur; olmazsa kenar düz, `arcs_not_joined` uyarısı. Aynı yayları
  paylaşan komşu Topolojik düzenlemeyle tek yayı alır (`Change::Join`). Masaüstünde tutamaç menüsü, Köşe ekle/sil aracı
  ve Köşe tablosunun Sil'i (silinen dizinin yayları) Topolojik temizlik'in toleransını verir. Köşe tablosu açıkken nesnenin her kenarında köşelerin gidiş yönüne ok (yalnız
  görünüm, §7). CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi.

- **Topoloji bulgusunun Öznitelikler'den işaretlenmesi (10 Kasım 2026; MAP-07, [ADR 4600](../../docs/adr/4600-topology-findings-marked-from-attributes.md)).**
  Öznitelikler › Topoloji: Gerekçe satırı ve bulgunun durumu açılır listede (`cad.topology.exceptions`); çoklu seçimde
  bulgular duruma göre sayılır. Komut değişmedi. Harita + CBS.

- **Kot araçlarında çok parçalı nesne (11 Kasım 2026; MAP-06, [ADR 4980](../../docs/adr/4980-range-on-any-part-and-ring.md)).**
  `cad.entities.grade`, `cad.entities.raise` ve `cad.entities.drape`'in `range`'i `part` ve `ring` alır: çok parçalı nesnenin herhangi bir
  parçasının dış halkası ya da deliği; öbür halkalar olduğu gibi; olmayan parça ya da delik `wrong_place`. Eğimle kot
  ver › Halka; Sahneden seç'in ilk tıklaması halkayı seçer. CAD (Harita + Yol).

- **Yüzeyden kot ver'de göreli kot ve aralık (10 Kasım 2026; MAP-06, [ADR 4580](../../docs/adr/4580-drape-relative-height-and-range.md)).**
  `cad.entities.drape`'in `offset`'i (yüzeyin kotu artı fark) ve `range`'i (tek nesnenin köşe aralığı, dış halka; kırık
  noktası yalnız aradaki kenarlarda); yeni `wrong_place`. Eğimle kot ver › Yüzeyden › Kot farkı ve Aralık. Kotlar yüzeye
  bağlı kalmaz. CAD (Harita + Yol).

- **GNSS ağının seyrek çözümü (10 Kasım 2026; MAP-05, [ADR 4560](../../docs/adr/4560-gnss-network-sparse-solution.md)).**
  `gnss::adjust`: ters Cuthill–McKee sırası, zarfında Cholesky, Takahashi ile seçili ters; 1500 bilinmeyen sınırı yerine
  zarf en çok 30 milyon girdi (19 600 istasyon 6 s, sürüm). GNSS baz ağı özeti ağın büyüklüğünü söyler. Harita + CBS.

- **GNSS ağının dayanıklı kestirimi (11 Kasım 2026; MAP-05, [ADR 4960](../../docs/adr/4960-gnss-network-robust-estimation.md)).**
  `cad.survey.baselines`'ın `robust`'u (huber | danish, c; öntanım 1,5 / 2,0): yinelemeli yeniden ağırlıklandırma,
  bazın tümüne tek çarpan, standart artık bileşenlerin |v|/σ'sının en büyüğü; 10⁻⁹'da durur (en çok 100 adım). Baz
  silinmez; cevapta `factor` ve `robust`. GNSS baz ağı › Dayanıklı kestirim, Ağırlık çarpanı sütunu. Oturumlu ağda ve
  `map.survey.network`'te yok. Harita + CBS.

- **Katalog geçiş raporu (11 Kasım 2026; MAP-04, [ADR 4940](../../docs/adr/4940-catalog-migration-report.md)).**
  `cad.profiles.compare` (salt okunur): eski ve yeni katalog (veri profili); sınıf kalıcı kimliğiyle, yoksa saha
  kodlarıyla izlenir (same, changed, renamed, split, merged, retired, added); alanlar, liste kodları ve Detay
  eşleştirmenin kayıtlı kararları nesne sayılarıyla, karar isteyenler işaretli. Taşımaz. Katalog geçiş raporu… (Ölçme ›
  Noktalar ▾; CBS Veri › Standart). Harita + CBS.

- **Detay eşleştirmede kayıtlı kararların yeniden uygulanması (10 Kasım 2026; MAP-04, [ADR 4540](../../docs/adr/4540-reapply-recorded-reconcile-decisions.md)).**
  `map.features.reconcile`'in `reapply`'ı: yeni çıkarımın kararsız adayı aynı kaynağın yakınındaki eşleştirilmiş
  adayının notundaki kararı alır (gruplama kuralı, en yakını); çıktı `reapplied`, yeni not önceki notu anar. Detay
  eşleştirme › Önceki kararlar. Harita.

- **GNSS baz oturumlarının korelasyonları, yeni noktaların hızı, sınırın projede saklanması (11 Kasım 2026; MAP-03, [ADR 4920](../../docs/adr/4920-gnss-sessions-new-point-velocity-kept-limits.md)).**
  GVX'in SESSION/CCM_BLOCK'ları baz oturumu `bo-N` olarak saklanır (şema 248); `map.survey.network` ve `edit network`'te
  `correlations: session` oturumu tam kovaryansıyla dengeler, bazlar korelasyonlu w-testiyle sınanır (verilmezse `none`,
  söylenir); `velocities` yeni noktaların hızını arazi ölçümünün hız ızgarasından okur, kabul edilen nokta ızgaranın adı
  ve SHA-256'sıyla tutar (hız uydurulmaz); `edit tolerance` kabul farkı sınırını kaynağıyla projeye yazar, `places`
  onu okur. GNSS ağ dengelemesi › Oturum korelasyonları, Yeni noktaların hızı; GNSS arşivi › Projeye yaz. Harita + CBS.

- **Bilinen noktanın kabul farkı sınırı (10 Kasım 2026; MAP-03, [ADR 4520](../../docs/adr/4520-known-place-tolerance.md)).**
  `map.survey.query`'nin `tolerance`'ı (`places` ile): yatay ve düşey sınır; yerde `horizontal` ve `beyond`. GNSS
  arşivi › Kabul farkı sınırı (oturumluk). Harita.

- **Poligon hesabında karşılıklı başucu açıları (10 Kasım 2026; MAP-02, [ADR 4500](../../docs/adr/4500-traverse-reciprocal-zenith-angles.md)).**
  `cad.survey.points`'in `heights.back`'i: geri nişanlı kenarın kot farkı iki yönün ortalaması (k düşer), aynı iki uç
  arasındaki çiftin k'sı `refractions`'ta (Baselga vd. 2014, denklem 11). Poligon hesabı › Karşılıklı. CAD + CBS.

- **EPSG'nin kullanım alanı çokgenleri; ölçülen k (10 Kasım 2026; MAP-02, [ADR 4900](../../docs/adr/4900-crs-area-polygons-and-measured-refraction.md)).**
  Kayıttaki sistemlerin alanı EPSG çokgeniyle denetlenir (`fixtures/crs/v1/area-polygons.json`, v13.106, IOGP'nin);
  çokgeni kutusu olanlarda ve ED50 / UTM 35N'de kutu. `cad.survey.points`'te `refraction` (çiftlerin ortalaması),
  `cad.settings.set`'te `refraction`; Poligon hesabında Projeye yaz. CAD + CBS.

- **Harita işinde tipli katman profili, köşe köşe kayma ve silinenin şekli (10 Kasım 2026; MAP-01, [ADR 4880](../../docs/adr/4880-map-work-typed-layer-profile-shift-and-removed-shape.md)).**
  Öğenin veri profili (`profile`, şema 247): `map.work.edit profile` sınıfların katmanını ve alanlarını ekler, öğeye
  katar; bulgusu olan öğe onaylanmaz (`approval_profile`). `changes.objects[].shift`: köşe köşe en büyük kayma, KOH,
  kesin Hausdorff (`shape_shift`). Değişenler silinenleri de çizer, kaymaları tabloda gösterir. Yalnız Harita.

- **Onaydan sonra geometrisi değişenin onaylanan şekli (10 Kasım 2026; MAP-01, [ADR 4480](../../docs/adr/4480-map-work-approved-shape-in-the-drawing.md)).**
  `map.work.query`'nin değişen nesnesinde `approved` (geometrisi değiştiyse); Harita işi › Değişenler onaylanan şekli
  kesik çizgiyle çizimin üstünde gösterir (approved_layer.rs). Yalnız Harita.

- **Dikiş ölçümü dikiş çokgenlerinin ortak sınırı boyunca (10 Kasım 2026; MAP-12, [ADR 4460](../../docs/adr/4460-orthophoto-seam-along-seamline-polygons.md)).**
  `cad.orthophoto.compare`'in `seam.polygons`'ı: iki görüntünün mozaikteki dikiş çokgenlerinin 1 mm içindeki ortak
  sınırı boyunca yerler (`seam.shared`, her yerin `part`'ı). Ortofoto karşılaştırması › Seçili çokgenleri al. CAD + CBS.

- **Aks boyunca kesit; kesitler ve malzeme bölgeleri çizimde (10 Kasım 2026; MAP-15, [ADR 4760](../../docs/adr/4760-sections-along-an-axis-and-materials-drawn.md)).**
  `road.terrains.compare`'in kesit yöntemi çizimdeki bir eksen boyunca da ölçer (`axis`, `left`, `right`, `corners`;
  kurpta yarıçap doğrultusunda). `road.terrains.cutfill` kesitleri (`sections`: çizgi, km, alanlar, `start`, kübaj
  cetveli) ve malzeme bölgelerini (`materials`: adı ve hacmi, malzeme tablosu) yazar. Yüzey analizi › Fark › Kesit:
  Eksen, genişlikler, Eksen noktalarında da, Başlangıç km. Harita + Yol.

- **Kataloğa taşı (12 Kasım 2026; MAP-04, [ADR 5340](../../docs/adr/5340-carry-data-between-catalogs.md)).**
  Yeni `cad.profiles.carry`: raporun sınıf izlemesiyle nesneler yeni sınıfın katmanına (bölünen sınıfınkiler kendi saha
  koduyla, kalkanınkiler yerinde), hedef katman yoksa alanlarıyla açılır; değerler taşınır, silinmez; tek adım. Katalog
  geçiş raporu › Kataloğa taşı. Harita + CBS.

- **Oturumun bağımsız bazları ve blokları (12 Kasım 2026; MAP-03, [ADR 5320](../../docs/adr/5320-independent-baselines-and-session-blocks.md)).**
  `map.survey.query`'de oturumdaki bazın `independent`'i (n − 1, kısadan uzuna yayılan ağaç); `map.survey.edit`
  `independent` bağımlıları dengelemeden çıkarır. GNSS ağ dengelemesi › Bazlar'da Bağımsız, Oturumlar sekmesi,
  Bağımsız bazları seç. Harita + CBS.

- **Datum dönüşümünün alan çokgeni ve haritası; atlamalı nivelman (12 Kasım 2026; MAP-02, [ADR 5300](../../docs/adr/5300-datum-operation-area-polygon-and-leapfrog-levelling.md)).**
  Datum işlemlerinin alanı EPSG 1237'nin çokgeniyle okunur (`operation_region`, kaydın `area.extent`'i); Proje ayarları ›
  Koordinat sistemi › Kullanım alanı haritası. `cad.survey.adjust` kot ağında `leapfrog` (alet iki noktanın arasında,
  `fieldbook::leapfrog`); Kot ağı dengelemesi › Atlamalı nivelman. CAD + CBS.

- **Harita işinde kayma sınırı ve önerilen profil (12 Kasım 2026; MAP-01, [ADR 5280](../../docs/adr/5280-map-work-shift-limit-and-suggested-profile.md)).**
  `map.work.query`'nin `limit`'i: kendi değer, BÖHHBÜY m. 46(1), m. 78(1)(h) × ölçek ya da Yanılma Sınırı m. 9(1)
  tablosu (`catalog/v1/rules/konum-dogrulugu-2022.json`); `shift.beyond`, `over`, `changes.beyond`. `suggest`: profil
  sınıfının `work`'ü öğe türünü söyler, kurum profili de önerir. Harita işi › Önerilen, Kayma sınırı. Yalnız Harita.

- **Birleşme çizgisi ağı ve NoData'dan ayak izi (11 Kasım 2026; MAP-12, [ADR 5260](../../docs/adr/5260-seamline-network-and-footprint-from-nodata.md)).**
  Yeni `cad.orthophoto.network` (2–50 ortofoto; her yer, onu kaplayan görüntülerden ayak izinin merkezi en yakın olanın;
  `junctions`) ve `cad.orthophoto.footprint` (NoData olmayan piksellerin sınırı, 4 komşuluk; `hull` dışbükey zarf).
  Mozaik birleşme çizgisi › İki görüntü | Ağ | Ayak izi. CAD + CBS.

- **Tarifin katmanının değer bileşimleri, kuralları, dizinleri ve formları; eksik alanlar (11 Kasım 2026; MAP-20, [ADR 5240](../../docs/adr/5240-recipe-layer-rules-forms-and-missing-fields.md)).**
  `road.project.graph`'ın tarifi katmanın `contingents`, `rules`, `indexes` ve formlarının taslağını (`forms`) taşır;
  `road.project.produce` eklediği katmana verir (form taslak, kimliği doluysa `-2`; `formsAdded`); `addFields` bulunan
  katmana tarifin eksik alanlarını ekler (`fieldsAdded`, `recipe_layer_fields_added`). İş grafiği › Bulunan katman. Harita + Yol.

- **İzleme incelemesinin kaydı, eşiklerin kaynağı, zaman grafiği (11 Kasım 2026; MAP-19, [ADR 5220](../../docs/adr/5220-monitoring-review-record-and-time-chart.md)).**
  Yeni `cad.asbuilt.review`: izleme işi eşikleri ve kaynağıyla, noktaların durumu, okunan noktaların özeti ve inceleyenin
  beyanıyla (rol, unvan, ad, gün, ibare, imza) `settings.monitoringReviews`'a; `current` özetten; `.kcad` şema 245.
  İzleme penceresinde Eşiklerin kaynağı, İnceleme bölümü ve Grafik. KentOS yetkiyi ve imzayı doğrulamaz. Harita + Yol + CBS.

- **Dengelemenin sonucu projede saklanır (11 Kasım 2026; MAP-18, [ADR 5200](../../docs/adr/5200-kept-survey-adjustments.md)).**
  `cad.survey.adjust`'ın `keep`'i sonucu (noktalar, σ, f, m0, test) `settings.surveyAdjustments`'a aynı adımda yazar;
  `.kcad` şema 252; ağ pencerelerinde Projede sakla.

- **Hat profilinde kesişen borunun taraması (11 Kasım 2026; MAP-16, [ADR 5160](../../docs/adr/5160-crossing-pipe-fill-choice.md)).**
  `cad.pipes.profile`'ın `crossing.hatch`'i: `wall` (öntanım, halka), `inside`, `whole`, `none`; masaüstünde Kesişen
  borunun taraması. Harita + Yol + CBS.

- **Kesik koni formülü ve Brükner değeri (11 Kasım 2026; MAP-15, [ADR 5140](../../docs/adr/5140-frustum-formula-and-bruckner-value.md)).**
  `formula: frustum` iki kesit arasında L/3·(A₀ + A₁ + √(A₀·A₁)) (karşılaştırma ve kazı-dolgu kesitleri); kazı-dolgu
  kesitlerinde `mass`: birikimli kazı × `cutFactor` − birikimli dolgu × `fillFactor`, cetvelde Brükner sütunu. Harita + Yol.

- **Kesit kontrolü; m. 63(2) ızgarasının taban noktası ve dönmesi (11 Kasım 2026; MAP-14, [ADR 5120](../../docs/adr/5120-section-check-and-turned-built-up-grid.md)).**
  `road.terrains.sectioncheck` (salt okunur): iki kontrol noktası arasındaki kesitte noktaların kotu kesitin kestiği iki
  komşu eğri arasında enterpolasyonla; KOH 1,5 · KOH_Z'yle (m. 93(1)(c)), aralık paketin 20 m'siyle (m. 93(1)(b),
  paket sürüm 5); uyarılar `section_check_exceeded`, `section_spacing_exceeded`. `builtUp.origin` ve `rotation`
  ızgarayı kaydırır ve döndürür. Katman damgası katman dizininden. Harita + Yol.

- **Pafta eğrileri kayıtlı çizim; m. 63(2) kotları ve m. 93(1)(c) karşılaştırması (10 Kasım 2026; MAP-14, [ADR 4740](../../docs/adr/4740-kept-sheet-contours-and-built-up-heights.md)).**
  `road.terrains.sheetcontours` çizimi yüzeyin ve okuduğu katmanların damgasıyla tutulur (yeni kaynak türü `layer`),
  eskir ve yeniden üretilir. Yalnız değişeni yaz sırayı korur: aynı renkli yazısız çizgiler kalır, maskeli yazı ve nokta
  bir çizgi yazılınca yeniden yazılır; Proje ağacı'ndaki kutu projenin ayarıdır (`road.rebuildWhole`, `road.project.edit`
  `regional`; kendiliğinden yeniden üretim de uyar; `.kcad` şema 246). `builtUp`: yollarda ve yerleşik alanda paftada
  2 cm'de bir kot; `check`: seçilen noktaların ölçülen kotu yüzeyle m. 93(1)(c)'nin sınırına göre (uyarı
  `section_check_exceeded`). Pafta eğrileri › Yerleşik alan (63/2). Harita + Yol.

- **Bulutun dosyasız konumu, Euler açıları, ağda dış döngü (11 Kasım 2026; MAP-13, [ADR 5100](../../docs/adr/5100-point-cloud-pose-euler-and-network-rounds.md)).**
  Nokta bulutu dosyasının çizimdeki konumu dosya başına, dosya yazılmadan tutulur (`.kcad` şema 251 `sources[].pose`,
  katı dönüşüm); yeni `cad.pointclouds.place` (matris, eksen ve açı, Euler açıları; Konumu kaldır; tek geri alma adımı).
  Euler sözleşmesi OGC GeoPose 1.0 Basic-YPR: ENU, z → y′ → x″, derece = R = Rz·Ry·Rx (Sapma, Yunuslama, Yatış). Komutlar,
  çizim ve XYZ sor konumu izler; Dönüşüm uygula onu dosyaya yazar, öbür araçlar reddeder. Tarama ağı'na `rounds` (dış
  döngü) ve Nesnede tut. Kontrol noktaları ağa henüz girmez. Harita + CBS.

- **Tarama ağı dengelemesi (10 Kasım 2026; MAP-13, [ADR 4720](../../docs/adr/4720-scan-network-adjustment.md)).**
  Yeni `cad.pointclouds.network`: üç ve daha çok tarama bir GNSS ağı gibi birlikte dengelenir; bağlar Tarama kaydı gibi
  kaydedilip normal matrisleriyle ağırlıklanır, sabit taramalar yerinde kalır; döngü kapanmaları ve her taramanın yatay
  gücü söylenir. Nokta bulutu › Tarama ağı; Dönüşüm uygula taramayı matrisiyle taşır. Harita + CBS.

- **Birleşme çizgisi ve mozaik elemanlarının KentOS'ta kurulması (10 Kasım 2026; MAP-12, [ADR 4700](../../docs/adr/4700-orthophoto-seamline-polygons-built.md)).**
  Yeni `cad.orthophoto.seamlines`: iki ortofotonun birleşme çizgisi ve mozaik elemanları (TUCBS Ortogörüntü), eşit uzaklık
  (Voronoi; Pan ve ark. 2009, düz kesimler kesin) ya da radyometrik fark (en büyük farkın en küçüğü, sonra en az maliyet;
  arama bandı, geçilmeyecek alanlar); tek geri alma adımında Mozaik elemanları katmanına. Raster › Birleşme çizgisi.
  Terimler: birleşme çizgisi, mozaik elemanı, ayak izi (TUCBS “ayakizi”), kayıklık; Ortofoto karşılaştırması'nın “dikiş”
  sözleri de değişti. Mevzuat çizginin yerine kural koymaz (BÖHHBÜY m. 67(6)). CAD + CBS.

- **Yedi çizimin kendi hesabının içinde durması; tarifin katmanının alanları (10 Kasım 2026; MAP-20, [ADR 4860](../../docs/adr/4860-stop-within-seven-drawings-and-recipe-layer-fields.md)).**
  Etiket, boykesit, otokorkuluk, menfez, kavşak, platform ve boru hattı profili çizimleri durdurmayı kendi hesabının
  içinde duyar. Tarif katmanın alanlarını (bağlı tablonun sütunu hariç), değer listelerini ve alt türlerini taşır;
  Tariften üret aynı değerli listeye bağlar, başka değerlinin yanına “<ad>_1” ekler. Harita + Yol.

- **Tarifin katmanının saydamlığı, türü ve Yazdır'ı (10 Kasım 2026; MAP-20, [ADR 4440](../../docs/adr/4440-recipe-layer-transparency-type-and-print.md)).**
  İş grafiği'nin tarifi katmanın saydamlığını ve karışım kipini (maskesiz), türünü ve Yazdır'ını taşır; Tariften üret
  eklediği katmana verir. Çizimin nesnesini katmanının türü tutmuyorsa `layer_geometry_mismatch`, plan da. Harita + Yol.

- **İzlemenin dönem dizisi (10 Kasım 2026; MAP-19, [ADR 4420](../../docs/adr/4420-monitoring-series-of-epochs.md)).**
  `cad.asbuilt.check`'in izleme işinde `epochs` ve `date`: her nokta ilk ölçüldüğü döneme göre izlenir (`tracks`),
  günlerle ortalama hız. Uygulama kontrolü › İzleme › Önceki dönemler. Harita + Yol + CBS.

- **Atlasın güncelleme PDF'i (10 Kasım 2026; MAP-18, [ADR 4400](../../docs/adr/4400-atlas-update-pdf-of-changed-pages.md)).**
  `file.export.atlas`'ın `changedOnly`'si: yalnız değişen ve yeni sayfalar, kendi numaralarıyla (PDF sayfa etiketleri),
  `written`; kayıt bütün atlasın; `atlas_unchanged`. CAD + CBS.

- **Boşluklu öznitelik adının ATTRIB etiketi (10 Kasım 2026; MAP-17, [ADR 4380](../../docs/adr/4380-dxf-attribute-tag-for-a-name-with-a-space.md)).**
  Tanımı olmayan öznitelik “_” etiketli görünmez ATTRIB, adı KentOS verisinde (`tagname`); geri okumada dosya kazanır.
  CAD + CBS.

- **Kesişen borunun dış duvarı (10 Kasım 2026; MAP-16, [ADR 4360](../../docs/adr/4360-crossing-pipe-outer-wall-and-live-check.md)).**
  `cad.pipes.profile` kesişen ağın `diameter.wall`'unu okur: dış elips ve arası dolu halka (kesin sınır), `wall`
  cevapta. Boru hattı denetimi açıkken çizim değişince yeniden okunur. Harita + Yol + CBS.

- **Karşılaştırmada kesit yöntemi (10 Kasım 2026; MAP-15, [ADR 4340](../../docs/adr/4340-surface-comparison-by-sections.md)).**
  `road.terrains.compare`'in `method: sections`'ı: eksene dik paralel kesitler, alanlar kesin integral, hacim ortalama
  alan ya da prizmoidal (ortadaki gerçek kesit); kesin TIN yanında. Yüzey analizi › Fark › Kesit. Harita + Yol.

- **Yalnız değişeni yaz (10 Kasım 2026; MAP-14, [ADR 4320](../../docs/adr/4320-regional-redraw-of-surface-drawings.md)).**
  `road.project.rebuild`'in `regional`'ı: çizim kopyada yeniden yapılıp tam karşılaştırılır; aynı çıkan yazılmaz, çizgi
  çiziminde aynı çıkan çizgiler kimliğiyle kalır, öbür değişen çizim bütün; `kept`, `region`. Proje ağacı'nda Yalnız
  değişeni yaz (öntanımlı açık). Harita + Yol.

- **Nokta bulutunda eksen ve açı (10 Kasım 2026; MAP-13, [ADR 4300](../../docs/adr/4300-point-cloud-axis-angle.md)).**
  Dönüşüm uygula'da Eksen ve açı: Rodrigues satırları sabit sırayla, merkez çevresinde, öteleme; tek matris olarak
  geçmişe. Euler açıları yok (sırası kaynakta yazılı değil). Harita + CBS.

- **Dış parçanın numarası parçaya sığar (9 Kasım 2026; MAP-11, [ADR 4280](../../docs/adr/4280-separation-number-fitted-in-its-part.md)).**
  `cad.readjustment.sheets`'in `numberHeight`'ı (kâğıtta mm): numara parçanın içinde yazı; yatay ya da en uzun kenarı
  boyunca, onda bir adımlarla küçülür; `labels`'ta boy, dönüş, pay, sığma. Harita ve CBS.

- **Senaryo ölçülerinde arazi eğimi (9 Kasım 2026; MAP-10, [ADR 4260](../../docs/adr/4260-scenario-terrain-slope.md)).**
  `cad.scenarios.impact`'in `slope`'u: yüzey üçgenlerinin düzleminden alan ağırlıklı ortalama eğim, kullanıcının
  eşiğiyle dik alan ve payı, yüzey dışı alan (veri eksiği). Harita + CBS.

- **Sembolü karardan ver (9 Kasım 2026; MAP-09, [ADR 4240](../../docs/adr/4240-zoning-symbol-from-decision.md)).**
  `cad.zoning.symbolize`: karar alanının MPYY sembolü kademesi ve Kullanım'ından (KentOS'un ad eşlemesi
  `imar-plani-semboller.json` ya da kullanıcının seçimi); karar hiç yazılmaz. Harita + CBS.

- **Parsel kayıtları (9 Kasım 2026; MAP-08, [ADR 4220](../../docs/adr/4220-parcel-register-documents-and-boundaries.md)).**
  Çizimden ayrı `settings.parcelRegister` (`.kcad` şema 216): belgeler, parseller ve paylaşılan sınırlar (halka sınır
  zinciri). `cad.parcels.record` belge yazar ve kapatır, `cad.parcels.records` çizimle okur. Harita + CBS.

- **Köşe sil'de birleşen kenarın içindeki köşeler (9 Kasım 2026; MAP-07, [ADR 4200](../../docs/adr/4200-vertex-delete-carries-inner-vertices.md)).**
  Topolojik düzenleme açıkken Köşe sil iki düz kenarı birleştirince içlerindeki komşu köşeler birleşen kenarın aynı boy
  payına gider (`topology_edit::merged`); açık yolun ucu ve yay eskisi gibi. CAD (Harita + Yol) + CBS.

- **Yüzeyden kot ver (9 Kasım 2026; MAP-06, [ADR 4180](../../docs/adr/4180-elevations-from-surface.md)).**
  Yeni `cad.entities.drape`: her köşe projenin arazi yüzeyinin kotunu alır, dışındaki korur; `breaks` ile TIN
  kenarlarında ara kırık noktaları; yeni `off_surface`. Eğimle kot ver › Hedef Yüzeyden. CAD (Harita + Yol).

- **Hata elipsi etiketinin boş yere konması (9 Kasım 2026; MAP-05, [ADR 4160](../../docs/adr/4160-network-ellipse-label-places.md)).**
  Etiket önce doğuda; elips, çubuk ya da önceki etikete düşerse QGIS'in kartografik sırasıyla ilk boş yerde, yoksa
  doğuda çakışıyor; `labelsMoved`, `labelsCrowded`. Harita.

- **Detay eşleştirmenin kararları inceleme notu (9 Kasım 2026; MAP-04, [ADR 4140](../../docs/adr/4140-reconcile-decisions-as-review-notes.md)).**
  Tutan her karar çözülmüş bir inceleme notudur (`decision`, yazar, `reviewedAt`, adaya ve varlığa damgalı);
  varlık `İnceleme`/`Gözden geçiren` taşımaz; `.kcad` şema 215. Harita + CBS.

- **Bilinen noktanın projedeki kendi yeri (9 Kasım 2026; MAP-03, [ADR 4120](../../docs/adr/4120-known-point-own-place-in-the-project.md)).**
  `map.survey.query`'nin `places`'i: `knownPlaces` (epok önce kendi hızıyla ya da hız ızgarasıyla, sonra zincir; kabul
  noktasına fark ya da neden). GNSS arşivi'nde kabul noktası olmayan baz ucu bilinen noktanın yerinden üçgenle. Harita.

- **Poligon hesabında trigonometrik kotlar (9 Kasım 2026; MAP-02, [ADR 4100](../../docs/adr/4100-traverse-trigonometric-heights.md)).**
  `cad.survey.points`'in poligonunda `work.heights`: başucu açısı, alet ve işaret yüksekliğiyle
  Δh = S·cot z + i − t + (1 − k)·S²/2R; kot kapanması uzunluklarla dağıtılır (`heightMisclosure`); projeksiyona
  indirmede her kenar kendi H + N ortalamasında. Poligon hesabı › Kotlar. CAD + CBS.

- **Onaylı hâline getir (9 Kasım 2026; MAP-01, [ADR 4080](../../docs/adr/4080-map-work-restore-as-approved.md)).**
  Yeni `map.work.restore`: onaylı öğenin silinen nesneleri aynı kimlikle, değişenleri onaylanan değerleriyle geri gelir;
  eklenenler kalır. Harita işi › Değişenler'de ↺. Yalnız Harita.

- **Dikiş ölçümünde dönük birinci görüntü (9 Kasım 2026; MAP-12, [ADR 4060](../../docs/adr/4060-orthophoto-seam-on-a-turned-first-grid.md)).**
  `seam.resample`'da dönük birinci ızgaranın kendisidir: yerler onun piksel merkezleri, kayma doğu ve kuzey;
  `seam.turned`. Kuzeye bakan birincide hesap aynen. CAD + CBS.

- **Tarifin katmanının grubu ve tam stili; çizimlerin içinde durdurma (9 Kasım 2026; MAP-20, [ADR 4040](../../docs/adr/4040-recipe-layer-groups-style-and-stop-within-drawings.md)).**
  Tarif katmanın gruplarını, bütün stilini ve proje çizgi türünü taşır; Tariften üret katmanı gruplarına ekler.
  Enkesit, istinat duvarı, eş yükselti, kazı-dolgu ve sıfır hattı kendi hesabının içinde ilerler ve durur. Harita + Yol.

- **Uygulama kontrolünde yüzeye en yakın uzaklık (9 Kasım 2026; MAP-19, [ADR 4020](../../docs/adr/4020-asbuilt-nearest-distance-to-surface.md)).**
  `cad.asbuilt.check` her noktanın yüzeye en kısa 3B uzaklığını (`nearest`, işareti düşey farkınki) ve yerini verir;
  `surfaceBy: nearest` sınırı ona uygular. Harita + Yol + CBS.

- **Atlasın kaynak kaydı ve değişen sayfalar (9 Kasım 2026; MAP-18, [ADR 4000](../../docs/adr/4000-atlas-update-from-its-record.md)).**
  Atlası PDF yap PDF'in yanına `<ad>.kaynaklar.json` yazar; `previous` ile her sayfa önceki atlasa göre same, changed
  (nedenleriyle), new; gone. CAD + CBS.

- **DXF'te tanımı olmayan öznitelikler (9 Kasım 2026; MAP-17, [ADR 3980](../../docs/adr/3980-dxf-attributes-without-definition.md)).**
  Blok ekinin tanımı olmayan öznitelikleri görünmez ATTRIB (`70 = 1`) olarak yazılır; adı etiket olamayan ya da çok
  satırlı olan KentOS verisinde kalır, söylenir. CAD + CBS.

- **Boru hattı denetiminde et kalınlığı (9 Kasım 2026; MAP-16, [ADR 3960](../../docs/adr/3960-pipe-wall-thickness.md)).**
  `cad.pipes.check`'in çapına `wall`: örtü borunun dış tepesinden (Civil 3D'nin), açıklıklar dıştan dışa; etsiz boru
  `noWall`. Harita + Yol + CBS.

- **Stokta köşelerden üçgenlenmiş taban (9 Kasım 2026; MAP-15, [ADR 3940](../../docs/adr/3940-stockpile-triangulated-base.md)).**
  `road.terrains.stockpile`'a `triangulated`: köşeler kotlarıyla kısıtlı Delaunay'la üçgenlenir, hacim parça parça kesin
  tümlenir; dört köşe bir çemberdeyse notta söylenir. Harita + Yol.

- **Yüzey yapıştırma (9 Kasım 2026; MAP-14, [ADR 3920](../../docs/adr/3920-terrain-surface-paste.md)).**
  Tarifin düzenlemelerine Yüzey yapıştır (`paste`): başka bir yüzeyin üçgenleri aynen gelir, altında kalan kayıtlar
  gider; döngü yalnız tariflerden söylenir; `.kcad` şema 214. Harita + Yol.

- **Nokta bulutunda son dönüşümü geri alma (9 Kasım 2026; MAP-13, [ADR 3900](../../docs/adr/3900-point-cloud-undo-last-transform.md)).**
  Dönüşüm uygula › Son dönüşümü geri al: geçmişin son matrisinin tersi uygulanır, adım geçmişten düşer. Harita + CBS.

- **Dış parça numarasının retinde parselin adı ve nedeni (9 Kasım 2026; MAP-11, [ADR 3880](../../docs/adr/3880-outside-part-number-refusal-names-the-parcel.md)).**
  `cad.readjustment.sheets` ve Dış parça no, numara alamayan parseli Ada/Parsel adıyla ve nedeniyle söyler. Harita ve
  CBS.

- **Altyapı bağları katmanda (9 Kasım 2026; MAP-10, [ADR 3860](../../docs/adr/3860-scenario-links-drawn-on-a-layer.md)).**
  Yeni İşlem aracı Altyapı bağlarını çiz (`scenarios.links`): senaryo ölçüsünün bağları “Altyapı bağları” katmanına
  çizgi olarak, tek geri alma adımı. Harita + CBS.

- **İmar denetimi İşlem araç kutusunda, bölgeler hata katmanında (9 Kasım 2026; MAP-09, [ADR 3840](../../docs/adr/3840-zoning-check-in-processing-and-error-layer.md)).**
  Yeni İşlem aracı İmar planını denetle (`zoning.check`); Bulguları hata katmanına yaz yola giren her bölgeyi “İmar
  bulguları” katmanına alan olarak yazar, tek geri alma adımı. Harita + CBS.

- **Sınır grafiği çizimde: kirişli yayın şeridi, tek sözde sorunlar (9 Kasım 2026; MAP-08, [ADR 3820](../../docs/adr/3820-boundary-graph-strip-and-shared-rings.md)).**
  Çizimde göster kirişli yayın şeridini boyar; ekranda halkası buluşan sorunlar tek halka ve sayılı tek söz olur.
  Sözleşme değişmez. Harita + CBS.

- **Seçili nesnenin topoloji bulguları (9 Kasım 2026; MAP-07, [ADR 3800](../../docs/adr/3800-topology-findings-of-the-selected-object.md)).**
  `cad.topology.check`'in `uids` süzgeci; Öznitelikler'de tek nesnenin Topoloji bölümü (son denetimden, düğmesi sekmeyi
  bulguda açar) ve Formla düzenle'de kaydın bulguları. Harita + CBS.

- **Referanstan kot ver (9 Kasım 2026; MAP-06, [ADR 3780](../../docs/adr/3780-raise-lower-by-reference.md)).**
  Yeni `cad.entities.raise` (Civil 3D'nin Raise/Lower by Reference'ı): köşe referanstan eğimle ya da kot farkıyla kot
  alır, nesnenin bütün kotları aynı farkla kayar. Eğimle kot ver › Hedef Referanstan. CAD (Harita + Yol).

- **Hata elipslerinin etiketi (9 Kasım 2026; MAP-05, [ADR 3760](../../docs/adr/3760-network-ellipse-labels.md)).**
  `map.survey.edit network`'ün `ellipses.labels`'ı her elipsin doğusuna yarı eksenleri (kot çubuğuyla kot yarı
  aralığını da) mm olarak yazar; boy kâğıtta 2,5 mm × ölçek paydası / 1000; Ağ dengelemesi'nde Etiket. Harita.

- **Detay eşleştirmenin sürüm derlemesinde ölçümü (9 Kasım 2026; MAP-04, [ADR 3740](../../docs/adr/3740-reconcile-measured-in-a-release-build.md)).**
  `map.features.reconcile`'ın planı sürümde 40 000 kümede 0,215 s, 100 000 kümede 0,567 s (debug 1,042 ve 2,676 s);
  aynı commit ve veri, Apple M5. Kod değişmedi. Harita.

- **GNSS ağının haritada görünüşü (9 Kasım 2026; MAP-03, [ADR 3720](../../docs/adr/3720-gnss-network-drawn-on-the-map.md)).**
  GNSS arşivi › Bazlar › Ağı göster: iki ucu kabul noktası olan bütün bazlar haritada, dışlanan kırmızı noktalı; hiçbir
  şey yazılmaz. Harita.

- **Koordinat dönüştür'de nokta başına karar (9 Kasım 2026; MAP-02, [ADR 3700](../../docs/adr/3700-coordinate-transform-point-by-point-areas.md)).**
  `cad.crs.transform`'un `flagged`'i her noktanın dışında kaldığı kullanım alanlarını (kaynak, dönüşüm, hedef) söyler;
  nokta yine dönüştürülür; kenara 10⁻⁹° yakın nokta kenarda. Pencerede Alan dışı sütunu. CAD + CBS.

- **Onayın nesnelerin değerlerini tutması (9 Kasım 2026; MAP-01, [ADR 3680](../../docs/adr/3680-map-work-approved-values.md)).**
  Onay `approvedValues`'i yazar (özetin alındığı metin, en çok 4 MiB; `.kcad` şema 213); `map.work.query` değişen
  özniteliğin adını, onaylanan ve şimdiki değerini, silinen nesnenin onaylanan hâlini söyler. Yalnız Harita.

- **Dikişte ikinci görüntünün yeniden örneklenmesi (9 Kasım 2026; MAP-12, [ADR 3660](../../docs/adr/3660-orthophoto-seam-resampled-onto-the-first-grid.md)).**
  `cad.orthophoto.compare`'in `seam.resample`'ı: pikselleri farklı boyda ya da dönük ikinci görüntü birincinin ızgarasına
  kübik evrişimle örneklenir, ölçüm birincinin pikselleriyle; dönük birinci reddedilir. CAD + CBS.

- **Tarifin katmanları adıyla, çizimin içinde durdurma (9 Kasım 2026; MAP-20, [ADR 3640](../../docs/adr/3640-recipe-layers-and-stop-within-a-drawing.md)).**
  Tarif çizimin katmanının tanımını taşır; Tariften üret katmanı `layers` ile verilen, adıyla bulunan ya da tanımıyla
  eklenen katmana çizer (iki aynı adlı: sorulur); önce önizleme. Koridorun şevli planı durdurmayı kesitler arasında duyar.
  Harita + Yol.

- **Uygulama kontrolünün iş türleri ve izleme (9 Kasım 2026; MAP-19, [ADR 3620](../../docs/adr/3620-asbuilt-job-kinds-and-monitoring.md)).**
  `cad.asbuilt.check`'e `kind` (as-built, aplikasyon, izleme) ve `control`: izlemede bu dönem önceki dönemle adla
  karşılaştırılır (fark = hareket; yüzey, çizgi, yer, paket reddedilir), oynayan kontrol noktası söylenir. Harita + Yol + CBS.

- **Atlas sayfalarının kaynak dökümü (9 Kasım 2026; MAP-18, [ADR 3600](../../docs/adr/3600-atlas-page-sources.md)).**
  `file.export.atlas`'ın cevabında her sayfanın kaynakları (kendi nesnesi önce, haritaların sayfadaki zeminine değenler) ve
  nesne özetleri; Atlası PDF yap önizlemesinde Kaynak sütunu. CAD + CBS.

- **Paketten açılan projede ızgaralar bulunur (9 Kasım 2026; MAP-17, [ADR 3580](../../docs/adr/3580-package-grids-found-on-opening.md)).**
  Açılışta adlanan ızgara çekirdekte, kitaplıkta, yoksa yanındaki `izgaralar/`'da (SHA-256 denetimiyle) aranır ve
  çekirdeğe okunur; kitaplık yazılmaz. CAD + CBS.

- **Hat profili ağıyla tutulur (9 Kasım 2026; MAP-16, [ADR 3560](../../docs/adr/3560-pipe-profile-kept-with-its-network.md)).**
  Yeni kaynak türü ağ; ağ değişince profil Proje ağacında güncel değil, yeniden üretilir; `.kcad` şema 212. Tutulan
  çizimlerin nesne damgası artık `id`'siz (kaydedip açınca “elle değişti” hatası giderildi). Harita + Yol.

- **Yüzey farkında malzeme bölgeleri (9 Kasım 2026; MAP-15, [ADR 3540](../../docs/adr/3540-material-zones-in-a-surface-comparison.md)).**
  `road.terrains.compare`'e `zones` (malzemenin adı, kapalı sınır, kendi kazı/dolgu katsayıları): her bölgede kesin TIN–TIN
  farkı, bölge dışı ve malzemeye göre katsayılı toplam; bölgeler örtüşemez. Harita + Yol.

- **Pafta eğrilerinde seçilen noktaların kotları (9 Kasım 2026; MAP-14, [ADR 3520](../../docs/adr/3520-sheet-chosen-point-heights.md)).**
  `road.terrains.sheetcontours`'a `points` (m. 78(1)(ğ)'nin “gerekli görülen diğer noktalar”ı): kendi kotu varsa o,
  yoksa yüzeyden; yalnız kot yazısı; not en büyük ölçü–yüzey farkını söyler. Harita + Yol.

- **Bulutta ters matris ve dönüşüm geçmişi (9 Kasım 2026; MAP-13, [ADR 3500](../../docs/adr/3500-point-cloud-inverse-and-history.md)).**
  Dönüşüm uygula'da Tersini uygula (`Affine::inverse`, sabit hesap sırası); yazılan bulut Kaynak ve Dönüşümler
  özniteliklerini taşır, zincirde geçmiş büyür. Harita + CBS.

- **Ayırma çapında dış parçanın numarası çizimde (9 Kasım 2026; MAP-11, [ADR 3480](../../docs/adr/3480-separation-sheet-piece-numbers-drawn.md)).**
  Numaralı dış parça parselin “dış parçalar” katmanında alan olarak (Parsel, Kısım, ParselNo) ve içinde numaralı
  noktayla; Koordinat listesi yalnız köşeleri okur; cevapta `labels`. Harita + CBS.

- **Senaryoda alanın en yakın hatta bağı (9 Kasım 2026; MAP-10, [ADR 3460](../../docs/adr/3460-scenario-area-to-nearest-line.md)).**
  `cad.scenarios.impact`'in `near`'ı her ölçülen alanı en yakın altyapı nesnesine bağlar (nesne, merkez, en yakın yer,
  uzaklık; eşitlerde çizimde önce gelen); Çizimde göster bağları çizer. Harita + CBS.

- **İmar denetiminde bölgeler cevapta (9 Kasım 2026; MAP-09, [ADR 3440](../../docs/adr/3440-zoning-regions-in-the-answer.md)).**
  `cad.zoning.check`'in yol genişliği ve yola giren parsel bulguları sayılan örtüşme parçalarını `regions`'ta taşır
  (kanonik halkalar); Python ve MCP çizebilir. Harita + CBS.

- **Kirişlerle çizilmiş yay (9 Kasım 2026; MAP-08, [ADR 3420](../../docs/adr/3420-boundary-arc-drawn-with-chords.md)).**
  Sınır grafiğinde `approxArc`: yayı köşeleri yayda (1 µm ya da `arcTolerance`) duran bir sınır zinciriyle çizen komşu;
  şeridin alanı ve en geniş yeri; zincirin köşeleri ayrıca eksik köşe sayılmaz. Harita + CBS.

- **Değişen kenarın içindeki komşu köşeler (9 Kasım 2026; MAP-07, [ADR 3400](../../docs/adr/3400-inner-vertices-follow-a-changed-edge.md)).**
  Topolojik düzenlemede tutamaç, Köşe tablosu, Esnet ve köşe komutu kenarın içindeki komşu köşeleri kenarın aynı kesrine
  taşır (`topology_follow::neighbours`); yayı değişen kenarda komşu parçalar yayın parçası olur. CAD + CBS.

- **Eğimle kot ver'de yüksek/alçak nokta (9 Kasım 2026; MAP-06, [ADR 3380](../../docs/adr/3380-grade-high-low-point.md)).**
  `cad.entities.grade`'in `ahead`/`back`'i: başlangıçtan ve bitişten iki eğimin kesiştiği yere köşe (yay çemberinde
  kalır), iki kola göre kotlar; paralel ya da aralık dışı `no_intersection`. Pencerede Hedef › Yüksek/alçak nokta. CAD.

- **Kot çubuğu (9 Kasım 2026; MAP-05, [ADR 3360](../../docs/adr/3360-network-height-bars-drawn.md)).** Ağ kabulünde
  elipslerle birlikte her noktanın kot yarı aralığı, elipsle aynı büyütmede çentikli düşey çubuk (`ellipses.heights`).
  Harita.

- **Detay eşleştirmede yaylı aday (9 Kasım 2026; MAP-04, [ADR 3340](../../docs/adr/3340-reconcile-arc-candidates.md)).**
  Çoklu çizginin yayları yay olarak ölçülür (Hausdorff'a yayın sekizde birleri, yaya kesin uzaklık); kutular yayın
  şişkinliğini tutar. Harita.

- **GNSS bazı haritada (9 Kasım 2026; MAP-03, [ADR 3320](../../docs/adr/3320-gnss-baseline-drawn-on-the-map.md)).**
  GNSS arşivi › Bazlar satırı bazı iki ucunun kabul noktaları arasında geçici kesikli çizgi, ok ve uzunlukla çizer;
  İşareti kaldır ile gider. Harita.

- **Aplikasyon'da çizginin kendi yüksekliği (9 Kasım 2026; MAP-02, [ADR 3300](../../docs/adr/3300-stakeout-lines-at-their-own-height.md)).**
  Kotlu hedefin çizgisi istasyonla hedefin elipsoit yüksekliklerinin ortalamasında (ADR 2900'ün kuralı); kotsuz hedef
  ortalamada; h sütunu. CAD + CBS.

- **Onaydan sonra neyin değiştiği (9 Kasım 2026; MAP-01, [ADR 3280](../../docs/adr/3280-map-work-changed-object-parts.md)).**
  Onay her nesnenin geometri, öznitelik, katman ve görünüş özetini tutar (`approvedParts`, `.kcad` şema 211);
  `changes` değişen parçaları söyler. Yalnız Harita.

- **Dikişte çift kübik piksel altı ve yaylı hat (9 Kasım 2026; MAP-12, [ADR 3260](../../docs/adr/3260-orthophoto-seam-bicubic-and-arcs.md)).**
  `seam.subpixel: bicubic` ikinci görüntüyü kübik evrişimle (Keys, a = −1/2) yeniden örnekler; dikiş hattının yayları
  yay boyunca ölçülür. CAD + CBS.

- **Tariften üret (9 Kasım 2026; MAP-20, [ADR 3240](../../docs/adr/3240-produce-a-recipe-in-another-project.md)).**
  `road.project.produce` İş grafiği'nin tarifini başka projede çizer: kaynaklar adlarıyla, katman kimliğiyle; var olan
  çizim bırakılır; adıyla istenenler hepsi ya da hiçbiri. İş grafiği'nde Tariften üret…. Harita + Yol.

- **Saha paketinin yüzeyi (9 Kasım 2026; MAP-19, [ADR 3220](../../docs/adr/3220-field-package-surface.md)).** Paket
  yüzeyin kendisini `yuzey.xml` (LandXML TIN, SHA-256'sı bildirgede) olarak taşır; paketin tasarımıyla kontrolde yüzey
  farkı paketin yüzeyiyle, `surfaceChanged` çizimin yüzeyinin değiştiğini söyler. Harita + Yol + CBS.

- **Yeniden üretim bir iş (8 Kasım 2026; MAP-20, [ADR 2440](../../docs/adr/2440-rebuild-as-a-job-progress-and-stop.md)).**
  `road.project.rebuild` iş olarak ilerler ve durur (durdurulan hiçbir şey yazmaz); proje ağacında ilerleme çubuğu ve
  Durdur; GUI, Python ve MCP aynı sonucu verir. Harita + Yol.

- **Dikiş ölçümü (8 Kasım 2026; MAP-12, [ADR 2460](../../docs/adr/2460-orthophoto-seam-measured-in-the-images.md)).**
  `cad.orthophoto.compare`'in `seam`'i: örtüşmede NCC ve parabolle piksel altı kayma, yer durumları (ok, low, edge,
  flat), m. 67(6) sınırı; pikseller aynı boyda ve dönüksüz olmalı. CAD + CBS.

- **Rolüne göre bağlamsal araçlar (8 Kasım 2026; MAP-01, [ADR 2480](../../docs/adr/2480-contextual-tools-by-object-role.md)).**
  Şerit panelinin `roles` alanı (surface, network, zoning): seçimin hepsi o roldeyse Yüzey, Altyapı, İmar panelleri;
  pencereler seçimin yüzeyi ya da ağıyla açılır (`selection_roles.rs`). Harita + Yol.

- **Katmanın koordinatlarını dönüştürmenin önizlemesi (8 Kasım 2026; MAP-02, [ADR 2500](../../docs/adr/2500-reproject-preview-shifts-and-reasons.md)).**
  `cad.layers.reproject`'in cevabı (plan da) nesne başına kayma, EPSG kullanım alanlarının notları, toplu kayma ve
  zincirin kararıdır; ret her nedeni sayısıyla söyler (yazı, daire, yay artık “sistemin dışında” değil). Masaüstünde
  Koordinat sistemi ▸ Dönüştür önizleme penceresi açar, Uygula yazar. Harita + CBS.

- **Bilinen noktanın kendi hızı (8 Kasım 2026; MAP-03, [ADR 2520](../../docs/adr/2520-known-point-own-velocity.md)).**
  `bn-N`'nin yer merkezli hızı (m/yıl, epokuyla) noktayı ölçme epokuna doğrusal taşır (IERS 2010 §4.1.2); yoksa hız
  ızgarası. `moved[].by`; `.kcad` şema 207. Ağ ızgarasız da dengelenir, yeni noktaların karara dönmesi ızgara ister.
  Harita + CBS.

- **Detay eşleştirmede alan kuralları ve alan girişi (8 Kasım 2026; MAP-04, [ADR 2540](../../docs/adr/2540-reconcile-field-rules-and-entry.md)).**
  `map.features.reconcile` varlığın değerlerini sınıf katmanının alan kurallarından (`check_value`) geçirir, kanonik
  yazar; uymayan `invalid`'de nedeniyle, grup yazılmaz. Pencerede Alan gir (listeden seçim). Harita.

- **Haritacılığın kelimeleriyle üç ad (8 Kasım 2026, sahibin onayıyla).** Adayları uzlaştır → **Detay eşleştirme** (işaret
  özniteliği Eşleştirme; eski Uzlaştırma okunur), Arşivden ağ dengelemesi → **GNSS ağ dengelemesi**, katman menüsünde
  Sistem ata / Yeniden izdüşür → Koordinat sistemi ▸ **Tanımla / Dönüştür**, raster için **Rasteri projenin sistemine
  çevir**. Kimlikler aynı, eski adlar arama takma adı. Kayıt ADR 2500, 2540, 2560.

- **GNSS ağında güven bölgesi (8 Kasım 2026; MAP-05, [ADR 2560](../../docs/adr/2560-network-confidence-regions.md)).**
  Yeni noktaların hata elipsi (yarı eksenler √χ²₂, yön, kotun aralığı √χ²₁) sınıfın güveninde, yoksa 0,95; dairede yön
  yok. Pencerede özet ve Noktalar sütunu. Harita + CBS.

- **Paralel kaydır'da referans ve Bu uzaklığı koru (8 Kasım 2026; MAP-06, [ADR 2580](../../docs/adr/2580-parallel-shift-reference-and-kept-distance.md)).**
  `edgeShift`'in `reference`'ı kenarı başka bir düz kenara uzaklıkla getirir; `keep` uzaklığı harita bağı yazar (sınır
  kenarı `boundary`, mimari bağların çözümüyle izler; dönen referans, kilitli komşu, çelişki hiçbir şey yazmaz). `.kcad`
  şema 208. Araçta Referans (R), Koru (K). CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi.

- **Ortak kenarın ortasındaki köşeler (8 Kasım 2026; MAP-07, [ADR 2600](../../docs/adr/2600-shared-edge-junctions-and-inner-vertices.md)).**
  Paralel kaydır'ın Topolojik düzenlemesi kenarın içindeki komşu köşeleri (üçlü birleşim, ara köşe, delik, çizgi ucu)
  kenarla taşır (`carried`); kısalan kenarın dışına düşen ve yayın ortasındaki köşe açıklamayla reddedilir.

- **Sınır grafiğinde yay ile kiriş uyuşmazlığı (8 Kasım 2026; MAP-08, [ADR 2620](../../docs/adr/2620-boundary-arc-chord-mismatch.md)).**
  `cad.parcels.boundaries`'in `arcChord` sorunu: aynı iki köşe arasında yay ile kiriş (ya da iki farklı yay); iki sınır,
  şeridin alanı ve ortadaki ayrılış. Pencerede Fark sütunu. Harita + CBS.

- **İmar planı denetiminde yola giren parsel (8 Kasım 2026; MAP-09, [ADR 2640](../../docs/adr/2640-zoning-parcel-inside-road-width.md)).**
  `cad.zoning.check`'in `roadParcel`'i: yolun planda yazılan genişliğine giren parsel katmanı parseli, alanı ve
  Ada/Parsel'iyle; yasal sonuç iddia edilmez. Harita + CBS.

- **Senaryo ölçülerinde altyapıya yakınlık (8 Kasım 2026; MAP-10, [ADR 2660](../../docs/adr/2660-scenario-infrastructure-proximity.md)).**
  `cad.scenarios.impact`'in `infrastructure`'ı: altyapı katmanındaki en yakın nesneye kullanıcının uzaklığında olan
  alan ve payı; senaryonun değiştirdiği katmanda her taraf kendi hattıyla. Harita + CBS.

- **Senaryo ölçüleri (6 Kasım 2026; MAP-10, [ADR 1440](../../docs/adr/1440-design-alternative-impact.md)).** Eski adı
  Alternatif etkisi (sahibin isteğiyle 7 Kasım 2026'da değişti). `cad.scenarios.impact` (Harita + CBS, salt okunur):
  senaryo ↔ mevcut durum, birimli ölçüler, değişen kararlar, taban damgasıyla eskime; tek puan yok.

- **İmar planı denetimi (6 Kasım 2026; MAP-09, [ADR 1420](../../docs/adr/1420-zoning-plan-typed-check.md)).**
  Yerleşik `imar-plani` profili ve `cad.zoning.check` (Harita + CBS, salt okunur); karar renkten değil tipli değerden;
  MPYY/PlanGML uygunluğu iddia edilmez.

- **Parsel alan denetimi (6 Kasım 2026; MAP-08, [ADR 1400](../../docs/adr/1400-parcel-area-check-and-identity.md)).**
  `cad.parcels.check` (Harita + CBS, salt okunur): hesap alanı ↔ tapu alanı, 2022 Yönetmeliği Madde 8(2) yanılma
  sınırı; parsel kimliği il/ilçe/mahalle/ada/parsel birlikte (`cad.parcels.create` de numarayı adada arar).

- **Taşınma raporu (6 Kasım 2026; MAP-07, [ADR 1262](../../docs/adr/1262-topology-clean-move-report.md)).**
  `cad.topology.clean` (Harita + CBS): Topolojik temizlik komut olarak, her taşınma ve kabul eşiğiyle; araç nesnelerini
  `topology_clean.rs`'ten alır. Formlar her zaman alt alta değil: kısa ve birbirine ait denetimler bir satırda.

- **Eğimle kot ver (6 Kasım 2026; MAP-06, [ADR 1290](../../docs/adr/1290-grade-between-vertices.md)).** `cad.entities.grade`
  (CAD: Harita, Yol). Pencereler kitin `Form`'uyla: tek etiket sütunu, eşit genişlikte kutular.
