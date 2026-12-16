# E. Dünyadaki araçlar yol → ada → kullanım → parsel işini nasıl yaptırıyor; hangi etkileşim hızlandırıyor

16 Aralık 2026. Pay: dünyadaki araçlar ve etkileşim. Mevzuat ve değerler öbür notlardadır; burada geçen sayılar ya
aracın kendi öntanımlısıdır ya da örnektir, imar değeri değildir.

**İşaretler**

| İşaret | Anlamı |
|---|---|
| [B] | Üreticinin kullanım belgesi, okundu |
| [P] | Üreticinin tanıtım sayfası ya da blogu, okundu; iddia üreticinindir |
| [M] | Makale, tez ya da açık kaynak kod, okundu |
| [Ö] | Yalnız arama özetinden; sayfanın kendisi açılmadı ya da açılamadı |
| [K] | Kullanıcı yakınması (forum, inceleme sitesi); hepsi arama özetinden, tekil görüş sayılmalı |
| [S] | Benim sayımım, çıkarımım ya da önerim |
| DOĞRULANAMADI | Kaynak bulunamadı ya da belge o ayrıntıyı söylemiyor |

Kaynak kısaltmaları (CE1, C2…) §15'teki listede adresiyle durur.

---

## 0. On satırda sonuç

1. **En hızlı araçlarda yol eksendir, genişlik onun özelliğidir, ada ise eksenlerin kapattığı gözdür.** Kullanıcı ada
   çizmez; halka kapanınca ada kendiliğinden doğar, halka açılınca gider (CityEngine [CE1, CE10]; TestFit [TF1];
   CityCAD [CC2]).
2. **Kavşak bir araç değildir.** İyi araçların hepsinde yol yolu kesince kavşak kendiliğinden oluşur (CE1, IW1, TF3, CA1,
   CS1). Ayrı kavşak aracı isteyenler (ConceptStation, Vectorworks [Ö]) ve bizim bugünkü “Kavşak temizle” adımı eski
   kalıptır.
3. **Yol değişince ada ve parsel canlı izler.** Civil 3D'de bu yoktur: yol kuşağı parseli eksen değişince güncellenmez,
   belgesi elle düzeltme yolu önerir (C7 [B]).
4. **Parsel bölme bir “deneme”dir, bir işlem değil:** değer değişir, önizleme değişir, Enter yazar (C2, AU4, AP1).
   Parametreler araçtan araca neredeyse aynıdır: cephe, derinlik, alan, yan çizginin yönü, uç parseli, artık (§1.3).
5. **Artık her zaman sorulur ya da söylenir:** hepsine yay, sona ekle, ayrı parsel yap (C1, CA1, G3, AP1).
6. **Kullanım fırçadır:** türü seç, adaya tıkla ya da sürükle; önce silmek gerekmez (AU1, CS2, GP1, UF1).
7. **Atamadan önce etkisi görünür:** solda şimdiki, sağda sonraki nüfus, konut, alan (UF1).
8. **Gösterge tek kuralla çalışır:** seçim yoksa bütün plan, seçim varsa yalnız seçim (AU3). Sayıya tıklayınca nasıl
   hesaplandığı açılır. Aşım **kırmızı yazıdır, engel değildir** (MO1).
9. **Algoritma:** ada için eksen çizgesinin gözleri + kenar başına öteleme + köşe yuvarlama; olmadığında Boole yedeği.
   Parsel için kesim çizgilerini üretip adayı tek seferde bölmek (iskelet orta hattı ve cepheye dik kesimler); düzensiz
   büyük adada dikdörtgen kutuyla özyineli bölme.
10. **Kaçınılacak:** ön koşul pencereleri, ayrı temizlik adımı, eksenle bağı kopan yol alanı, “çözüm yok” deyip susmak,
    yeniden üretince kaybolan öznitelik.

---

## 1. Karşılaştırma tabloları

### 1.1 Araç × adım

| Araç | Yol neyin nesi | Genişlik nasıl verilir | Kavşak | Ada | Eksen taşınınca | Parsel | Kullanım | Canlı ölçü | Uyarı |
|---|---|---|---|---|---|---|---|---|---|
| **CityEngine** | Eksen çizgesi (düğüm, kenar) | Enkesit galerisi; kenarda tutamaç; sayı | Kendiliğinden (kesişmede düğüm) | **Kendiliğinden**, halka kapanınca | Ada ve parsel **yeniden** | Özyineli, ofset, iskelet; ada başına | Kural, öznitelik | Rapor bölümü (emsal) | Çakışan parça kırmızı kesikli; aşan yapı kırmızı |
| **TestFit Urban Planner** | Kesiti olan yol | Yol kitaplığından kesit seç, çiz | Kendiliğinden | **Kendiliğinden** | “Her adayı yeni kenarına göre yeniden keser” [P] | Sert ya da esnek parsel | Ada başına | Emsal, örtü, yoğunluk: ada ve bütün plan | Otopark koşulu tutmazsa sağ altta **kırmızı yazı** [TF5] |
| **Giraffe** (Subdivide Site) | Üretilen ya da çizilen eksen | Bir sayı (6 m öntanımlı) | Üretimden | **Kendiliğinden** | Alan taşınınca ayarlar kalır | Hedef cephe ya da alan, en azlar | Ada tıkla: parsele bölünsün mü, bütün mü kalsın | Parselde cephe ve alan etiketi; pano | Desteklenmeyen biçim değiştirilmeden döner |
| **OpenSite Designer** | “Driveway” (yol kuşağı genişliğiyle) | ROW ayarı | DOĞRULANAMADI | Alan içinde dolaylı | DOĞRULANAMADI | Alan çizilince **kendiliğinden** | Yok | Ekranda düzenlenebilir ölçü etiketleri | DOĞRULANAMADI |
| **Carlson Lot Network** | Eksen dosyası | Yol başına iki yan öteleme | Kendiliğinden, köşe yarıçapı ayrı | Parsel üretiminde dolaylı | Dosya değişince kendiliğinden işler (ayar) | En zengin parametre takımı | Parsel türü | Alan etiketleri | Yapı yerleşimi denetimi |
| **InfraWorks** | Eksen + stil | Stilden; doğrudan değişmez [K] | Kendiliğinden; 2,5 m'den çok kot farkında köprü/tünel | **Yok** | Yol ve kavşak | Yok (DOĞRULANAMADI) | Yok | Uzunluk, alan tablosu | — |
| **Forma** (Site Design) [Ö] | Genişliği olan **alan** | Çizerken | Yok | Yok: arsa sınırından yolu çıkararak | Her yol için yinelenir | Yok | Alan türü | Sağ panelde alan ölçüleri, kullanıcı oranı | — |
| **Civil 3D** | Güzergâh; yol kuşağı ayrı **alan** | Pencerede iki yan mesafe | Kuşakta köşe: yok, yay, pah | Site topolojisinden; çizgi her şeyi böler | Kuşak **güncellenmez** | En ayrıntılı; kaydırma ve döndürme çizgisi | Parsel stili | Parsel etiketi; kullanıma göre toplam yok [K] | “Çözüm bulunamadı” |
| **ArcGIS Urban** | Yok (parselde yol boşluğu) | “Subtract path” genişliği | Yok | Yok | Yok | Çizgiyle böl, ızgara, yol boşluğu çıkar | Çiz ya da **parselleri boya** | Pano: plan ya da seçim | Uygun olmayan bölgede etiket, nedeni açılır |
| **Vectorworks** | Ayrı yol nesneleri [Ö] | Nesne ayarı | Ayrı parça; T yalnız 90° [Ö] | Yok | Yok | Parsel çizgisi: semt ve mesafe | Yok | Kenar etiketi, kapanış kenarı kendiliğinden | — |
| **CityCAD** [CC2] | 2B çizgi ya da DXF, eksen sayılır | DOĞRULANAMADI | DOĞRULANAMADI | **Kendiliğinden** (güzergâhların çevrelediği alan) | Yol, kaldırım ve ada tanımı her an değişir | DOĞRULANAMADI | Ada tanımı **boyanır** | Alan ve yoğunluk anında, alttaki panellerde | Danışman paneli: kullanıcının eşiği aşılınca |
| **Modelur** | Yok | — | — | Çizilen yüzey ada olur | — | Yok | Ada başına öntanımlı kullanım | Emsal, örtü, yükseklik | Aşan değer **kırmızı**, engellemez |
| **3D Cityplanner** | Üretilen ağ | Yol türü ayarı | Üretimden | Üretimden (blok büyüklüğü) | Kaydettikten sonra elle | Yerleşim türü + derinlik | Mahalle profili, konut karışımı | Proje istatistikleri | — |
| **Cities: Skylines II** (kıyas) | Eksen | Yol türü | Kendiliğinden | Yol boyu hücreler | — | Hücre | **Doldur, pencere, fırça** | Gösterge katmanı kendiliğinden | Uygunsuz yer katmanda |
| **KentOS bugün** (§12) | **Alan** + isteğe bağlı eksen | G, K, R seçenekleri; canlı önizleme var | Ayrı araç: Kavşak temizle | Ayrı araç: İçine tıklayarak alan | İzlemez | Elle çizim; Alanla böl; İfraz bekliyor | Karar alanı özniteliği | Senaryo ölçüleri penceresi | İmar denetimi penceresi |

### 1.2 Aynı işin tık sayısı

**İş A:** kapalı bir plan sınırının içine birbirini kesen iki yol çiz; dört ada çıksın.
**İş B:** sonra bir yolu 10 m'den 15 m'ye çıkar ve biraz kaydır.
Sayım benimdir [S]; belgelerdeki adımlardan yapıldı, araçlar çalıştırılmadı.

| Araç | İş A | İş B |
|---|---|---|
| CityEngine | Sınır da yol olmalı: sınırı sıfır genişlikli kapalı yol olarak izle (köşe sayısı + kapanış, genişliği 0 yap [CE15]); sonra G, 2 tık + Enter, 2 tık + Enter. **4 tık + 2 Enter + sınır için ek iş.** Ada ve parsel birlikte gelir | Bir tutamaç sürüklemesi ya da bir sayı + bir sürükleme. Ada ve parsel kendiliğinden |
| Cities: Skylines II | Izgarada **3 tık** ile çok ada [CS1] | Yol türü değiştir: yolun üstüne tık |
| TestFit | Yol tipi 1 tık, sonra yolları çiz; kavşak kendiliğinden; **yol halkası kapanınca arsa oluşur** [TF7]. Tam tık sayısı yazılmamış | Yolu sürükle ya da kesitini değiştir; yapılar değerlerini koruyarak uyar [TF5] |
| Giraffe | Üç düğümü bağla (bir kez), alanı ver, dış yol kenarını tıkla: ağ, ada ve parsel bir anda. Kendi yolun için Add Road | Değeri yaz; alan taşınınca ada ayarları kalır [G1] |
| OpenSite | Alan: içine 1 tık (“Fill Flood”); yol: en az 2 tık; parseller kendiliğinden [B1] | DOĞRULANAMADI |
| Civil 3D | İki güzergâh, sonra yol kuşağı penceresi (parsel seç, iki mesafe, iki köşe ayarı) | Kuşak güncellenmez: ötele + tutamaçla elle düzelt [C7] |
| ArcGIS Urban | Her yol için: parsel seç, Subtract path, genişlik yaz, çiz, OK; ikinci yol iki parçaya ayrı ayrı | Geri al ve yeniden |
| Forma [Ö] | Her yol için: çiz, arsa sınırını seç, Subtract, yolu seç | Yeniden |
| **KentOS bugün** | Plan yolu: 2 tık + Enter, 2 tık + Enter; Kavşak temizle: seç + Enter; İçine tıklayarak alan: 4 tık. **En az 10 tık, 3 komut** | Yolu sil, yeniden çiz, kavşağı temizle, adaları yeniden oluştur |
| **KentOS hedefi** [S] | **4 tık + 2 Enter, tek komut;** sınır kendiliğinden kenar sayılır | Seç + genişliği yaz, ya da kenar tutamacı; bir sürükleme |

### 1.3 Parselasyon seçenekleri

“—”: okunan belgede yok.

| Seçenek | Civil 3D [C1] | Carlson [CA1] | OpenSite [B2] | CityEngine [CE10] | Giraffe [G1–G3] | ArcGIS Pro [AP1] |
|---|---|---|---|---|---|---|
| En az / hedef alan | En az alan | Hedef alan + tolerans | En az alan | En az, en çok (yaklaşık) | Hedef alan **ya da** cephe; mutlak en azlar | Hedef alan ya da pay |
| En az cephe | Var | Var | Var | İskelette hedef cephe | Var | Genişlik |
| Cephe nerede ölçülür | Cepheden içeride bir çizgide (açılır) | İstenirse çekme çizgisinde | Cepheden içeride; **kurpta kiriş boyunca** | — | — | — |
| Derinlik | En az ve en çok | En az ve en çok | En çok | Ofset genişliği = derinlik | Parsel derinliği (15 m) | — |
| Arka kenar | — | En az arka mesafe | — | — | — | — |
| Köşe parseli | — | DOĞRULANAMADI | — | Geniş yol ya da uzun yol öncelikli | İç ve uç parselin hedefi ayrı | — |
| Yan çizginin yönü | Açı ya da mutlak yön | Cepheye dik, arkaya dik, açı | — | Yola dik | — | Kenar seç ya da iki nokta |
| Artık | Ayrı parsel / sona ekle / hepsine yay | Ayrı uç / hepsine eşit / sona ekle / arka çizgi üret | Alan yetmezse **cepheyi kendiliğinden büyütür** | En azın altını komşuyla birleştirir | Esnet (açık) ya da dolgu parseli | Eşit yay / ek parça; genişlikte komşuya kat |
| Çok çözüm varsa | En kısa cephe ya da en küçük alan | — | — | — | — | — |
| Yapı sığıyor mu | — | Yapı yerleşimi denetimi, çekme içi en az alan | Yapı genişliği ve derinliği | — | Çekmelerden yapı zarfı | — |
| Önizleme | Var; değer değişince yenilenir | Yeniden işler | Alan çizilince | Anında | Anında, parselde etiket | Var |
| Tek parsel düzeltme | Kaydırma ve döndürme çizgisi | Kaydırılan yan çizgi | Kendiliğinden yerleşim kapatılır | Kenar sürükle | Ada tıkla, hedef değiştir | — |

### 1.4 Kullanım atama

| Araç | Nasıl atanır | Nasıl değiştirilir | Dikkat çeken |
|---|---|---|---|
| ArcGIS Urban [AU1] | Bölge çiz ya da **parsellerin üstünü boya** (Shift ile ayrık parseller); tür listesi yazınca süzülür | Yenisi üstüne gelince eskisinin yerini alır; bölge tıkla → Modify | **Birleştir** anahtarı: aynı türden komşular tek bölge olur. Çizgiyle böl |
| Cities: Skylines II [CS2] | **Doldur** (bitişik bütün hücreler), **pencere**, **fırça** (tek hücre) | Önce silmek gerekmez; aynı araçla sağ tık siler | Araç açılınca o türün uygunluk katmanı kendiliğinden açılır |
| UrbanFootprint [UF1] | Parselleri seç (elle ya da süzgeçle), tür seç, “Paint 4 features” düğmesi | Yeniden boya; değerler nesne başına ezilebilir | Kartta solda şimdiki, sağda **boyadıktan sonraki** nüfus, konut, çalışan, alan |
| GeoPlanner [GP1] | Simge paletinden tür; tık, dikdörtgen ya da kement | Yeniden boya | Boyanan nesne türünü ve **öntanımlı değerlerini** alır, boş kalmaz |
| Giraffe [G1, G4] | Dikdörtgen, omurga ya da çokgen çiz; alt bölmede ada tıkla | Özellik bölmesi | Türün üstünde yükseklik, örtü, emsal, iş sayısı durur |
| Modelur [MO1] | Adanın öntanımlı kullanımı | **Sync**: değerleri adalar arasında kopyala; Select All | Yeni ada bütün planın değerlerini alır |
| CityCAD [CC2] | Ada tanımını adaların üstüne boya | Yeniden boya; tanım değişince model değişir | Sık kullanılan yapı düzeni kitaplıktan sürüklenir |
| BBSoft (Almanya) [DE4] | Alan + plan işareti; tarama işaretle birlikte gelir | Dönüşüm tablosu | Lejant ve alan istatistiği kendiliğinden |

### 1.5 Canlı gösterge

| Araç | Nerede | Seçim ne yapar | Sayıya tıklayınca | Uyarı |
|---|---|---|---|---|
| ArcGIS Urban [AU3] | Yan panel; başlıktaki düğmeyle | Seçim yok: çalışma alanı. Seçim var: yalnız seçim | Grafik, açıklama, **hesap yöntemi**, dağılım; haritada gölgelenir | Hesaplanamayan ölçü hata gösterir. Sınırda kısmen kalan parsel sayılmaz, etiketle söylenir, üstüne gelince haritada yanar |
| TestFit [TF1] | Panelde | Ada ve bütün plan yan yana | DOĞRULANAMADI | — |
| Modelur [MO1] | Ada sekmesi | Ada | — | Aşan değer kırmızı, uyunca siyah; boş değer denetimi kapatır |
| UrbanFootprint [UF1] | Seçim kartları | Seçim | — | Önce ve sonra |
| CityEngine [CE12] | Denetçi'nin raporları | Seçili | — | Sınırı aşan yapı parçası kırmızı |
| Giraffe [G5] | Pano | Proje | — | — |
| CityCAD [CC2] | Alttaki çözümleme panelleri | Grup ya da etaba göre süzme | — | “Danışman” paneli, kullanıcının eşiği aşılınca |

---

## 2. Yol çizilince adanın kendiliğinden doğduğu araçlar

### 2.1 CityEngine: en olgun örnek

**Çizim [CE1, CE2, CE13]**
- `G` ya da düğme aracı açar. İlk tık başlar, her tık köşe, çift tık ya da Enter bitirir. `Shift+G` serbest el: bas,
  sürükle, bırak.
- **Uzunluk kilidi:** “Segment Length” kutusuna çizmeden önce ya da çizerken sayı yazılır, Enter uygular; kilit düğmesi
  açar kapar.
- Kenet: yol ekseni, düğüm, şekil köşesi ve kenarı, kılavuzlar, paralel ve dik. `Shift` basılıyken kenet kapanır.
- Var olan yola çift tık köşe ekler.
- **“Komşudan al” (Re-use settings from neighbors):** var olan bir yolu uzatan yeni yol onun genişliğini ve kesitini
  alır.
- **“Kesişimleri kes” (Intersect Segments):** geçtiği her yolda düğüm açar.
- **Yol bir alanı kapatınca ada kendiliğinden oluşur.**
- Çizerken genişliğin hayalet olarak görünüp görünmediğini belge söylemiyor: DOĞRULANAMADI. Çizildikten sonra şerit ve
  kaldırım yüzeyleri kendiliğinden güncellenir.

**Genişlik [CE4, CE5, CE6]**
- Tutamaçlar: küçük yeşil dikdörtgenler yolu ve her kaldırımı ayrı ayrı, büyük yeşil hepsini birlikte değiştirir;
  `Shift` simetrik yapar. **Uzaktan bakınca yalnız büyük tutamaç görünür.**
- Street Designer (`V+E`): şerit kenarına gelince tutamaç çıkar, sürüklenir (belgedeki örnek: 7 m şerit 10 m, 13 m yol
  16 m olur); ya da Denetçi'de sayı yazılır.
- **Enkesit galerisi [CE6]:** yolları seç, galeride kesite tıkla, hepsine uygulanır. Yolu seçip “Create new” ile kesit yapılır;
  “Update” kesiti seçili yoldan yeniler; “Select in Viewport” onu kullanan bütün yolları seçer; ada göre aranır. Kesit silinince
  onu kullanan yollar olduğu gibi kalır. Yeni sahne hazır kesitlerle gelir (2025.0'da 15 [CE14, Ö]). Üstüne gelince önizleme
  olup olmadığını belge söylemiyor.

**Kavşak [CE7, CE8]**
- Tür: düz kavşak, öncelikli (Junction), dönel kavşak, otoyol. Ana yol 3 ve daha çok kolda tutamaçla seçilir.
- Köşe yarıçapı (Curb Radius) kavşağa; “Curb Radii” düğmesiyle **her köşeye ayrı**. Köşe biçimi yay ya da düz.
- Dar açı: “Intersection Angle Minimum” altındaki yollar birbirinden uzağa bükülür.

**Sonradan düzenleme [CE10]**
- Yol taşınınca ada biçimi kendiliğinden değişir. Halkayı açan parça silinince ada yok olur.
- Parseller ada içindeki göreli yerine göre eşlenir (barisentrik koordinatla); benzer yerdeki parsel aynı sıra
  numarasını ve tohumu korur, öznitelikleri kalır.
- Bölme ayarı ada başınadır.

**Hata [CE8, CE9, CE11]**
- İki düğüm çok yakınsa yüzey üretilemez: parça **kırmızı kesikli** çizilir. Düğümü silmek ya da sarı diskinden sürüklemek işareti
  kaldırır.
- “Cleanup Graph” düzeltir: kesişimleri kes, düğümleri çizgiye oturt (dar yol geniş yola), yakın düğümleri birleştir,
  çakışanı çöz. Yalnız seçime uygulanır.

**Sürtünme**
- Plan sınırı ada kenarı sayılmaz. Urban iş akışında sınır **elle, sıfır genişlikli yol** olarak izlenir, sonuç sabit
  şekle çevrilir, eski parseller elle silinir, parsel kenarları yeniden atanır; yanlış senaryonun üstüne yazma riski
  ayrıca uyarılır [CE15].
- Öğrenmesi zor [K]; güçlü makine ister [K].

**KentOS'un alacağı davranış**
1. Halka kapanınca ada doğar; **plan sınırı kendiliğinden kenar sayılır** (sıfır genişlikli yol çizdirilmez).
2. Uzatılan yol komşusunun tipini alır; imlecin yanında söylenir (“15 m, komşudan”).
3. Enkesit galerisi: kart = kesit resmi + ad + toplam genişlik; “bu tipteki bütün yolları seç”.
4. Kenar tutamacı; uzaktan yalnız toplam genişlik tutamacı.
5. Köşe yarıçapı yol tipinden gelir, tek köşede ezilebilir.
6. Öznitelik yeniden üretimde korunur (göreli yer + örtüşme).
7. Ayrı “temizle” komutu yok: düğümleme çizimin içindedir. İçe aktarılan ağ için denetim listesi kalır.

### 2.2 TestFit Urban Planner

**Akış [TF1, P]:** üreticinin anlattığı altı adım: yol kesitlerini tanımla → kütle ekle → imar koşulu → yolları düzenle →
irtifak → ayarla. Yol, imar, irtifak ve kütle tek modeldedir.
- Yol türü listesi: ara sokak, dar yol, sokak, cadde, parkway, otoyol; kendi kitaplığınızdan.
- **Çizim [TF5, P]:** Roads aracı → soldaki “Sections” menüsünden tip → görünümde çiz. Önerilen sıra: önce çevreye geniş caddeler,
  sonra içeri doğru sokaklar, en son ara sokaklar. Kavşaklar kendiliğinden. Özel kesit “Roads Editor”da: otopark, kaldırım,
  bisiklet yolu, yeşil bant.
- **Kapanınca:** yol halkası kapanınca arsa tanımlanır [TF7, P].
- **Elle düzenleme [TF7, P]:** yol parçasına sağ tık sürüklenebilir nokta ekler; yolun ortasını tutup çekmek yolu kıvırır; kesitteki
  şeridin yeri üç çizgili tutamaçla değişir. Sınır çizerken ilk noktaya tıklayıp uzunluk yazılabilir. Yazının tarihindeki
  sınır: 16 yol, her biri 16 parça.
- Yol değişince yapılar kaybolmaz, girilen değerleri koruyarak uyar [TF5, P].
- Sonradan: “bir sokağı genişlet, her ada yeniden kütlelenir”; taşınan yol “etkilenen her adayı yeni kenarına göre
  yeniden keser” [TF1, P].
- Ölçüler: ada ve bütün plan için emsal, örtü, yoğunluk, her düzenlemede canlı.
- Organik mahalle: “dallanma” kaydırıcısı; uçlarda çıkmaz sokak başı kendiliğinden; yarıçap bütün için ya da tek tek
  [TF4, P]. Plan ve 3B yan yana, bölücü sürüklenir.
- Esnek parsel: köşeye ve dik olmayan kenara uyar; görsel altında sert çözüm 207, esnek çözüm 235 parsel [TF2, P; koşullar
  açıklanmıyor]. Kenarlar yakındaki yoldan ön, yan, arka diye kendiliğinden adlanır.
- Uyarı: otopark koşulu tutmazsa sağ altta kırmızı yazı [TF5, P]. Yakınma: elle düzenleme kipi ve küçük düzensiz arsalar zor
  [K]. Ayrıntılı yardım sayfaları oturum istiyor, okunamadı.

**KentOS'un alacağı davranış**
1. Sekmenin düğmeleri iş sırasıyla dizilir (Yol → Ada → Kullanım → Yapılaşma → Parsel → Donatı); **sıra zorunlu
   değildir**, istenen adımdan başlanır.
2. Ada kenarı hangi yola bakıyorsa “ön” odur; ada kartında yolun genişliğiyle yazar. Kullanıcı kenar türü atamaz,
   yalnız düzeltir.
3. Çıkmaz sokak başı kendiliğinden gelir, yarıçapı tipten.
4. Yolun ortasını çekmek yolu kıvırır (KentOS'un kenar ortası tutamacıyla aynı kural, DESIGN.md §9). **Yol ve parça sayısında
   sınır yok:** hedef bir şehrin planıdır.

### 2.3 Giraffe Subdivide Site

**Girdi ve sonuç [G1, B]:** alan verilir; yollar, çıkmaz sokaklar ve adalar birden üretilir. Altı değer: parsel derinliği
15 m, yol 6 m, en uzun ada kenarı 100 m (aşılınca ara yol), çıkmaz sokak başı 12 m çap, çıkmaz en çok 50 m, ve dış yola
bakan kenarlar.
- Yerleşim mantığı açık yazılı: iç yollar **iki sıra parsel derinliği** arayla; uzun ada ara yolla kesilir; dış kenara bir
  sıra parsel.
- **Düzenleme kipi:** mavi ada parsele bölünür, gri ada bütün kalır (park gibi bir kullanım verilir). Kenarın ortasındaki
  ok tıklanınca o kenar “yola bakar / bakmaz” olur. Üretilen yola tık **yolu siler, adalar birleşir**; yerinde kırmızı
  çarpılı hayalet kalır, tıklanınca yol geri gelir.
- Ada ayarı alan taşınınca kalır; geri dönüş simgesi öntanımlıya döndürür.
- Sürtünme: önce üç düğümlü bir akış kurmak gerekir; beta.

**KentOS'un alacağı davranış**
1. **Izgara** seçeneği: ada derinliği = 2 × parsel derinliği olarak verilir, en uzun ada kenarı aşılınca ara yol konur.
   Kullanıcı yol aralığı hesaplamaz.
2. Ada kenarının ortasında “buradan cephe alınır” oku; tek tıkla açılır kapanır.
3. Silinen yolun hayaleti: yalnız aracın içinde, adım bitene kadar; sonrası Ctrl+Z.

### 2.4 OpenSite Designer (Bentley)

- **Parceling Area [B1, B]:** nokta nokta çiz, var olan şekli seç ya da **içine tıkla (Fill Flood)**. Sonra içinden yol
  (driveway) geçir; parseller öntanımlı değerlerle kendiliğinden oluşur. Yollardan biri alanın kenarını kesmelidir.
- Değerler [B2]: en çok derinlik, en az alan, en az cephe, cephenin ölçüldüğü mesafe; alan yetmezse cephe kendiliğinden
  büyür. Yapı genişliği, derinliği ve çekmeler de aynı takımda.
- **Ekranda ölçü düzenleme [B3]:** alan tıklanınca güncel ayarları gösteren ölçü etiketleri çıkar; etikete tıklanıp yeni
  değer yazılınca **alandaki bütün parsellere** uygulanır. Yaklaştıkça daha çok etiket görünür.
- Tek parsel için “kendiliğinden yerleştir” kapatılır.
- Yol düzenlenince parsellerin nasıl davrandığı belgede yok: DOĞRULANAMADI. “500 parsel 1 saatte” bir pazarlama
  sözüdür [B6, Ö].

**KentOS'un alacağı davranış**
1. Parselleme önizlemesinde cephe, derinlik ve alan etiketi **tıklanıp yazılır**; değer o adanın bütün parsellerine gider.
2. Yaklaştıkça ayrıntı: uzakta ada başına parsel sayısı ve ortalama alan, yakında her parselin cephe × derinliği.

### 2.5 Carlson Lot Network

- Plan sınırı (kapalı çizgi) + eksen dosyaları; yol başına iki yan öteleme; **kavşaklar kendiliğinden bulunur**, her
  köşenin yarıçapı ayrı, yeni kavşak öntanımlı yarıçapı alır; çıkmaz sokak başı yolun başına ya da sonuna eklenir [CA1].
- “Process On Updated Design Files”: ağdaki her düzenlemede kendiliğinden yeniden işler.
- “ROW Snap Boundary Tolerance”: sınıra dik gelmeyen yolun ucunda kalan küçük aralığı kapatır.
- Sürtünme: ayar dosyası, eksen dosyası ve pencereler gerekir. Aynı işin klasik yolu belgede yaklaşık on iki ayrı adımdır:
  öteleme ve kavşak, çıkmaz sokak, parsel dizme, yan çizgi kaydırma, çizgi kırma, yeniden dizme… [CA3]

**KentOS'un alacağı davranış**
1. Parametre takımı (§1.3) ve artık seçenekleri buradan.
2. Plan sınırına yaklaşan yol ucu, yolun **bütün genişliğiyle** sınıra kadar uzatılır; uçta üçgen boşluk kalmaz.
3. Yol ucuna “çıkmaz başı” bir tıkla eklenir, türü seçilir.

### 2.6 Cities: Skylines II: hız ölçütü

Oyun bir meslek aracı değildir; ama meslekten olmayan birinin de yol ağı çizebildiği bir arayüzdür, hız için iyi bir
kıyastır [S].
- **Izgara üç tıkta [CS1, P]:** birinci tık köşe, ikinci genişlik, üçüncü uzunluk; uzunluk ayarlanırken ızgara görünür.
- **Paralel kip:** ikinci yol sabit, değiştirilebilir uzaklıkta birlikte çizilir; öbür kiplerle birleşir.
- **Değiştir (Replace):** var olan yolun türü üstüne tıklanarak değişir; silip çizmek gerekmez.
- Sağ tık son basamağı geri alır. Kesişim kendiliğinden. Dönel kavşak var olan kavşağın üstüne konur.
- Tasarım ilkesi [CS3]: “yol” ile “yol aracı” ayrıldı; basit yol tipiyle bütün şehir kurulabilir, karmaşıklık isteğe
  bağlı.

**KentOS'un alacağı davranış**
1. Izgara: 3 tık; önizlemede “4 × 3 = 12 ada, ada 100 × 50 m”.
2. **Paralel yol:** bir yola yaklaşıp ada derinliğini yazınca eksen doğru yere oturur (yarım genişlikler hesaba katılır).
3. Tip değiştirme fırçası: galeriden tip seç, yollara tıkla.

### 2.7 CityCAD ve 3D Cityplanner

- CityCAD [CC2 okundu; CC1 Ö]: yollar düz ya da eğri 2B çizgiden ya da DXF'ten eksen olarak alınır; program **çevrelenen alanları
  bulup ada yapar**. Ada tanımları (park, yoğunluğu değişen konut, büro, sanayi…) **adaların üstüne boyanır**; hazır yapı düzenleri
  kişisel kitaplıktan sürüklenir. Yoğunluk değişince model değişir; alan ve yoğunluk alttaki panellerde anında. “Danışman”
  paneli kullanıcının eşiği aşılınca uyarır. Genişlik ve kavşağın nasıl verildiği DOĞRULANAMADI.
- 3D Cityplanner [3D1, B]: beş adımlı sihirbaz: sınır çiz → yol ağı (var olanı koru ya da üret: doğal, ızgara, dairesel,
  rasgele; ada büyüklüğü) → mahalle profili, **seçenekler haritada gezilir** → parsel yerleşimi ve derinlik, konut karışımı
  → Kaydet ve düzenle. Alandaki mevcut yapıların silineceği baştan uyarılır.

**KentOS'un alacağı davranış:** boş planda üç yol sunulur: yol çiz, ızgara kur, **mevcut çizgileri yol yap** (CityCAD'in yolu;
halihazırı ya da eski planı olan büro için en hızlısı). Sihirbaz zorunlu değildir.

### 2.8 Adanın kendiliğinden doğmadığı araçlar ve dersi

- **InfraWorks [IW1, B]:** stil kataloğundan 1 tık; başlangıç, her dönüşte tık, çift tık bitirir. Yol yola değince köşeler
  eklenir, yollar kavşakta birleşir. Üst üste geçen ve 2,5 m'den çok kot farkı olan yollarda köprü ya da tünel.
  **Kavşak düzenleme [IW5, B]:** kavşağın bir köşesi seçilir, tutamacı sürüklenince dönüş yarıçapı değişir; her köşe ayrı;
  “öntanımlıya dön” oku var; büyük taşıt seçilince kavşak ona göre büyür.
  **Yakınma [K]:** planlama yolunun genişliği doğrudan değişmez [IW2]; parçalı yola çevirince kavşak dağılıyor, halka yol yok
  [IW3]; büyük veride yavaş [IW4].
  **Ders:** genişlik stile gömülmez, ayrı ve açık bir değerdir; köşe tutamacı ve “öntanımlıya dön” alınır.
- **Forma Site Design [FO1, Ö]:** yol genişliği olan bir yüzeydir; arsa sınırından “çıkar” denerek alt arsalar yapılır; her
  yol için yinelenir. **Ders:** “çıkar” işlemi kullanıcıya yaptırılmaz.
- **Forma Street Design (kapalı beta, AU 2026) [FO4, Ö]:** parametrik kentsel sokak ve kavşak; güzergâh, kurp yarıçapı ve şerit
  genişliği canlı değişir, plan ve enkesit birlikte güncellenir; dönüş zarfı; Civil 3D'ye aktarma. **Ders:** plan ve enkesit tek nesnenin iki görünüşüdür.
- **Civil 3D [C6–C8, B]:** yol kuşağı, güzergâhtan iki yana mesafe ve köşe temizliğiyle parsel olarak üretilir; güzergâh
  değişince güncellenmez. Parseller bir “site” kabındadır; içinden geçen her çizgi parseli böler; başka kaptaki parselle
  ilişki kurulmaz, taşınınca ilişki kopar. **Ders:** gizli kap kavramı ve bağı kopuk türev nesne yok.
- **ArcGIS Urban [AU4, B]:** yol yok; parselden genişliği yazılan bir şerit çıkarılır. Izgaraya bölme hücre ölçüsünü
  yazarken önizler. **Ders:** yazdıkça önizleme.
- **Vectorworks [V1 B, V2 Ö]:** parsel çizgisi semt ve mesafeyle sırayla girilir; kapanış kenarı kendiliğinden çizilir ve
  ölçülür. Yollar ayrı nesneler, kavşak ayrı parça. **Ders:** ölçüyle girişte kapanış kenarı ve hatası gösterilir.
- **ConceptStation [B5, Ö]:** yol şablonla yerleşir, kavşak ayrı araçla konur. **Ders:** ayrı kavşak aracı yok.

---

## 3. Kullanım boyama fırçası: ayrıntı ve bizim davranışımız

**Araçlardan**
- *ArcGIS Urban [AU1]:* Zoning → Add boundary → “painting over parcels” → türü listeden seç (yazınca ad ve açıklamada
  arar) → parsellerin üstünden sürükle → OK. `Shift` ayrık parselleri de alır. Birleştir açıksa aynı türden bitişikler tek
  bölge olur. Bölgeler çakışamaz; yenisi eskisinin yerini alır. Bölge çizgiyle bölünür.
- *Cities: Skylines II [CS2]:* aynı palet, üç uç: doldur, pencere, fırça. Tür değiştirmek için önce silmek gerekmez;
  silmek için ayrı araç yoktur. Araç açılınca ilgili gösterge katmanı kendiliğinden açılır.
- *UrbanFootprint [UF1]:* seç → tür seç → kart şimdiki ve **sonraki** değerleri yan yana gösterir → düğme kaç nesneye
  uygulanacağını söyler (“Paint 4 features”). Değerler nesne başına ezilebilir.
- *GeoPlanner [GP1]:* tık, dikdörtgen, kement; boyanan nesne türün öntanımlı değerlerini alır, boş kalmaz.
- *Modelur [MO1]:* yeni ada bütün planın öntanımlılarını alır; “Sync” bir adanın değerlerini öbürlerine kopyalar.

**KentOS'un alacağı davranış [S]**

| Durum | Davranış |
|---|---|
| Seçim **var**, palette kullanıma tık | Seçili adaların hepsine atar; tek geri alma adımı; palet açık kalır |
| Seçim **yok**, palette kullanıma tık | Fırça açılır. Adaya tık atar; basılı sürükleme geçilen adaları boyar; boş yerden pencere, içindekileri alır. Esc kapatır |
| İmleç adanın üstünde | Ada o kullanımın renginde önizlenir; yanında “Konut → Park” ve değişen göstergeler: “Konut 18,42 → 17,98 ha · Yeşil 6,1 → 6,7 m²/kişi” |
| Örnekten alma | “Örnek al” seçeneği: bir adaya tıkla, kullanımı (ve istenirse yapılaşma koşulunu) fırçaya yükle |
| Değiştirme | Üstüne boyanır; önce silmek gerekmez. Paletin ilk seçeneği “Kullanımsız” |
| Ada içinde iki kullanım | Fırçanın “Böl” seçeneği: ada içine çizgi çek, iki yan ayrı kullanım alır |
| Araç açılınca | Bütün adalar kullanım renginde; kullanımı olmayanlar taralı ve sayısı yazılı (“7 adanın kullanımı yok”); sayıya tık onlara gider |
| Öntanımlı değer | Kullanımla gelen yapılaşma değeri “öneri” diye işaretli durur; elle onaylanana ya da değiştirilene kadar öyle kalır (boş ile 0 karışmaz) |
| Arama | Komut satırına ada ya da kısaltma yazılır (`PARK`); palet süzülür, Enter seçer |

Sayı tuşları palete verilmez: KentOS'ta rakam komut satırına koordinat yazmaya başlar (DESIGN.md §9).

---

## 4. Parselasyon: ayrıntı ve bizim davranışımız

**En öğretici akış: Civil 3D kaydırma çizgisi [C2, B]**
1. Parametreler penceresine on kadar değer (belge örneği: alan 7000, cephe 40, cephe 20 içeride ölçülsün, derinlik 50–200,
   artık son parsele). Altta şema, hangi ölçünün ne olduğunu çizer.
2. Parselin alan etiketine tık; cephenin başına ve sonuna tık (cephe **sarı** çizilir); açı `90`.
3. Önizleme gelir; Enter kabul eder, sıradaki parselin önizlemesi gelir. **Bu sırada en az alan değiştirilince önizleme
   yenilenir.**
4. Kendiliğinden kip aynı cephedeki bütün parselleri birden önerir; belge kendisi uyarır: bazı çizgiler yerine oturmaz,
   sonradan düzeltilir. Düzgün ve simetrik alanda iyi çalışır; düzensizde önce arka hat çizilip alan şeritlere bölünmelidir
   [C5, B].
5. Cephe kurbun başından başlarsa “çözüm yok” [C2, B].

**Carlson Lot Layout [CA2, B]:** komut satırında her adımda **kalan alan** yazar ve iki giriş arasında geçilir: `Quit /
Frontage / alan yaz <öntanımlı>`; `F` cephe girişine döner. Parsel öndeki çizginin çizim yönünde dizilir; ters çıkarsa
çizgiyi ters çevirmek gerekir.

**Giraffe Subdivide Mix [G3, B]:** birkaç parsel boyu ve yüzdesi; bir yüzde değişince öbürleri 100'e tamamlanır. Aynı karışım
**her zaman aynı sırayı** verir. “Esnet” açıkken artık paylaştırılır. İkiden çok kola ayrılan biçim desteklenmez, girdi
değişmeden döner.

**ArcGIS Pro Divide [AP1, B]:** üç yöntem: kaça bölünsün, her parça kaç m² olsun, her parça kaç metre olsun. Yön kenara
tıklayarak ya da iki noktayla. Artık: “eşit dağıt” ya da “ek parça”. Önizleme anahtarı. Bir işlemde en çok 100 parça.

**KentOS'un alacağı davranış [S]**
1. **Adaya tık → sonuç hemen görünür.** Öntanımlılar yapılaşma koşulundan (en az cephe, derinlik) gelir. Enter yazar.
2. Sağ panelde altı değer: en az cephe, en az derinlik, hedef alan **ya da parsel sayısı**, köşe parsel cephesi, artık,
   eşit cephe / eşit alan. Panel altında küçük şema.
3. Parselin içinde: cephe × derinlik = alan. Koşula uymayan **kırmızı** ve nedeni yazılı (“cephe 11,80 m < 14,00 m”).
4. Artık öntanımlısı “hepsine yay”; panelde ne olduğu yazılır: “4,00 m artık 6 parsele yayıldı (14,00 → 14,67 m)”.
5. Çizgi sürüklenince iki yanın alanı canlı; parsel alanına çift tıklayıp değer yazınca çizgi o alanı verecek yere kayar.
6. Toplu: 30 ada seçilir, hepsi parsellenir; olmayanlar listeye düşer, işlem durmaz.
7. **“Çözüm yok” yok:** en yakın sonuç gösterilir ve hangi koşulun tutmadığı söylenir.
8. Cephenin çizim yönü, kurbun başı, parselin hangi kapta olduğu gibi sırlar kullanıcıya yansımaz.
9. Sonuç kararlıdır: aynı ada ve aynı değerler her zaman aynı parselleri verir; rasgelelik yok.

---

## 5. Canlı gösterge paneli: ayrıntı ve bizim davranışımız

**ArcGIS Urban [AU3, B]:** başlıkta düğme. Seçim yoksa çalışma alanı, seçim varsa yalnız seçim. Sınırda kısmen kalan
parseller sayılmaz; bunu bir uyarı etiketi söyler, üstüne gelince haritada yanarlar. Ölçüye tıklayınca grafik, açıklama,
**hesap yöntemi** ve dağılım açılır; harita katkıya göre gölgelenir. Gösterilecek ölçüler ve grafik türü seçilir.
Hesaplanamayan ölçü hata verir.

**Modelur [MO1, B]:** sınır aşılınca yazı kırmızı, uyunca siyah; hiçbir şeyi engellemez; değeri silmek denetimi kapatır.

**UrbanFootprint [UF1, P]:** önce ve sonra yan yana.

**KentOS'un alacağı davranış [S]**
1. Plan sekmesi açıkken çizimin altında ya da sağ panelin başında **tek satırlık şerit** hep görünür:
   `Plan 48,20 ha · Yol %21,4 · Konut 18,42 ha · Nüfus 7 340 · Yeşil 6,1 m²/kişi (3,9 eksik) · 7 ada kullanımsız`.
2. Seçim yapılınca aynı şerit seçimi anlatır; başına “Seçim: 3 ada” yazar.
3. Sayıya tık: formülü, girdileri ve katkı verenler; haritada yanarlar. Nüfusun nereden geldiği (konut alanı × emsal ÷ kişi
   başına inşaat) tek bakışta görünür.
4. Yetersizlik kırmızı yazı + **eksik miktar**; engel değildir. Uyarı iletisi ya da pencere çıkmaz.
5. Hesaplanamayan değer “—” ve nedeni (“2 adada emsal yok”); **hiçbir zaman 0 yazılmaz**.
6. Sınırda kalan ya da sayılmayan alanlar söylenir.
7. Fırça ve parselleme sırasında şerit “şimdi → sonra” gösterir.
8. Güncelleme komut bitince 0,1 s içinde (§9.5).

---

## 6. Almanya ve Fransa

**Almanya [DE1 B; DE2, DE3 Ö; DE4, DE5 P]**
- İlke **Flächenschluss**: plan yüzeyleri boşluksuz, çakışmasız, ortak kenarları birebir aynı. Bremen kılavuzu köşelerin
  tutarlı alınmasını, boşluk ve çakışmada en çok **0,002 m** hatayı, kadastro sınırının **bütün köşeleriyle** alınmasını ister;
  doğrulayıcı yazılım ve uzman denetimi birlikte.
- BBSoft: yüzey plan işaretiyle kendiliğinden taranır, işaret ölçeğe uyar, lejant ve alan istatistiği kendiliğinden,
  mantık denetimi hata listesi verir, yinelenen yüzeyi önler.
- GeoAS: kullanım ve yoğunluk menüden, lejant kendiliğinden, alan istatistiği tek tıkla.
- Yolun eksenden üretilmesi ya da adanın kendiliğinden doğması bu araçların belgelerinde görülmedi: DOĞRULANAMADI. Araçlar
  tasarımdan çok **sayısallaştırma ve uygunluk** içindir.

**Fransa [FR1–FR3, Ö]:** PLU için ulusal veri standardı (CNIG) ve eklentiler: bölge, hüküm ve bilgi katmanlarını şablona göre
doldurma, sürümleme. Çizim kolaylığı anlatan belge bulunamadı: DOĞRULANAMADI.

**KentOS'un alacağı davranış**
1. Ortak sınır **bir kez** saklanır; ada, kullanım ve parsel komşusuyla aynı köşeleri paylaşır. Boşluk ve çakışma kuruluştan
   olmaz; denetim yalnız içe aktarılan veri içindir.
2. Kadastro sınırı sessizce oynatılmaz; plan çizgisi ona oturuyorsa bütün köşeleriyle oturur.
3. Tarama, işaret ve lejant kullanımdan kendiliğinden gelir.

---

## 7. Öbür araçlar

- **Hektar [HE1, Ö]:** değerlerden hacimler, alan ve oran göstergeleri. Etkileşimi DOĞRULANAMADI.
- **Delve [DE-L, Ö]:** girdi + kısıt + öncelik → sıralanmış seçenekler. Bugünkü durumu DOĞRULANAMADI.
- **Blocktype [BL1, BL2, Ö]:** yerleşim, sosyal konut, açık alan ve otopark kurallarına göre canlı denetlenir. Yol ve parsel
  çizimi DOĞRULANAMADI.
- **KREAX:** bu adla bir planlama yazılımı bulunamadı: DOĞRULANAMADI.
- **Trimble:** eksenden parsel üretimi DOĞRULANAMADI.
- **Grasshopper ile öğretici akış [AL17]:** eksenler iki yana yarım genişlik ötelenir, yüzey yapılır, plan sınırı bunlarla
  bölünür, parçalar yol ve ada diye ayıklanır, sonra parsel bileşeni. Belgenin kendi uyarısı: hataların çoğu veri ağacı
  kurulumundan; büyük alanda yavaş. **Ders:** doğru algoritma kullanıcıya kurdurulmaz.
- **Boşluk nerede [S]:** okunan araçların hiçbiri yoldan ada üretmeyi, kullanım boyamayı ve kişi başına donatıyı canlı
  göstermeyi **resmî plan çizimiyle aynı yerde** yapmıyor. Üretken araçlar resmî çizimi, resmî araçlar üretken çizimi bilmiyor.
  KentOS'un önde olabileceği yer burasıdır.

---

## 8. En iyi etkileşim örüntüleri

KentOS'un bugünkü tuş düzeni korunur (DESIGN.md §9): Enter ve sağ tık bitirir, Esc geri alır ya da çıkar, rakam komut
satırına yazar, seçenekler tek harftir. Aşağıdaki öneriler buna göre uyarlandı [S].

| # | Örüntü | Kim yapıyor | KentOS'ta |
|---|---|---|---|
| 1 | **Gerçek genişlikte canlı yol**, yanında uzunluk, açı, genişlik | Oyunlarda ızgara önizlemesi [CS1]; uzunluk kilidi [CE1] | Plan yolu'nda canlı alan var. Eklenecek: bağlanacağı düğüm, yuvarlanmış köşe ve **doğacak adanın** önceden görünmesi |
| 2 | **Enkesit galerisi** | [CE6, TF5, IW1] | Tip kartı: kesit resmi, ad, toplam genişlik. `T` listeyi açar, yazınca süzülür |
| 3 | **Komşudan al** | [CE1] | Uzatılan ya da değilen yolun tipi gelir; imleç yanında söylenir; `T` ile değişir |
| 4 | **Kesişince kavşak, kapanınca ada** | [CE1, TF3, CA1, IW1] | Ayrı araç yok; plan sınırı kenar sayılır |
| 5 | **Sürükleyince canlı yeniden kurma**, öznitelik yerinde | [CE10, TF1, AL4] | Eksen köşesi, kenarı ya da düğüm sürüklenir; yalnız etkilenen adalar yenilenir |
| 6 | **Genişlik tutamacı**; uzakta tek, yakında ayrıntılı | [CE4, CE5] | Kenar tutamacı iki yanı birlikte açar; `Shift` yalnız o yanı. Seçiliyken sağ panelde ya da komut satırında sayı yazılır |
| 7 | **Üç tıkla ızgara, yazılan derinlikle paralel yol** | [CS1, G1] | `I` Izgara; `P` Paralel: ada derinliği yazılır, yarım genişlikler hesaba katılır |
| 8 | **Boya fırçası:** tık, sürükle, pencere; önce silmek yok | [CS2, AU1, GP1] | §3 |
| 9 | **Örnekten al, eşle** | [MO1] Sync | “Örnek al”: adayı göster, kullanım ve koşul fırçaya yüklensin |
| 10 | **Önce → sonra** | [UF1] | Fırça, genişlik ve parsellemede gösterge “18,42 → 17,98” yazar |
| 11 | **Önizle, değiştir, Enter** | [C2, AU4, AP1] | Parselleme kendiliğinden önizlenir; değer değiştikçe yenilenir |
| 12 | **Ekrandaki ölçüye tıkla, yaz** | [B3] | Parsel, yol ve ada etiketleri düzenlenir; değer kapsamı yanında yazar (“bu adanın parselleri”) |
| 13 | **Kalan alanı söyle, iki girişten birini al** | [CA2] | Komut satırı: “Kalan 1 240,00 m² · alan yazın ya da Cephe (C)” |
| 14 | **Hep görünen gösterge şeridi** | [AU3] | §5 |
| 15 | **Kırmızı yazı + neden + oraya git**, engel yok | [MO1, CE8, AU1, TF5] | Panelde bulgu; tık yakınlaştırır. Çizimde sorunlu parça kırmızı kesikli |
| 16 | **Geri alma iki düzeyde** | [CS1] son basamak | Araç içinde Esc son noktayı alır (var). Bitince bir hareket = bir Ctrl+Z: yol, kavşak, ada ve parsel **birlikte** |
| 17 | **Boş durum yol gösterir** | [IN5] | §9.4 |
| 18 | **Zorlamayan adım kılavuzu** | [TF1], sihirbaz [3D1] | §9.4 |

Öbür ürünlerden iki küçük ayrıntı: dinamik girişte `Tab` mesafe ile açı arasında geçer, yazılan değer kilitlenir [IN1, Ö];
çizerken, taşırken ya da ölçeklerken yazılan sayı ölçüyü verir [IN2, B]. KentOS'ta yol çizerken sayı uzunluktur, genişlik `G`
iledir; bu ayrım korunur, çünkü iki sayının karışması en pahalı hatadır [S].

---

## 9. KentOS için önerilen davranış (senaryo) [S]

### 9.1 Sekmenin iskeleti

Yedi büyük düğme, iş sırasıyla: **Sınır · Yol · Ada · Kullanım · Yapılaşma · Parsel · Donatı.** Her biri bir araçtır,
pencere açmaz; değerler sağ panelde ve komut satırındadır. Sıra önerilir, zorlanmaz. Kavşak, refüj, uç biçimi ve temizlik
ayrı düğme değil, Yol'un seçenekleri ve tutamaçlarıdır.

### 9.2 Yol çizimi, an an

| An | Kullanıcı | Ekranda |
|---|---|---|
| 0 | Plan › Yol | Son tip seçili. Komut satırı: “yolun ilk noktası [Tip (T): 10 m · Genişlik (G) · Izgara (I) · Paralel (P)]” |
| 1 | İmleç bir yolun ucuna gelir | Düğüm halkası; “15 m, komşudan” |
| 2 | 1. tık, hareket | Yol gerçek genişliğinde, kaldırımıyla; imleç yanında `84,20 m · 90° · 15 m` |
| 3 | İmleç karşı yola ya da sınıra değer | Köşeler yuvarlanmış; **kapanacak adalar açık dolguyla ve alanıyla görünür** (“Ada 4 320 m²”) |
| 4 | 2. tık | Var olan yola ya da sınıra değen tık yolu bitirir (seçenek: **Değince bitir**, açık); boşa tık köşe ekler, Enter bitirir |
| 5 | — | “Yol eklendi: 84,20 m, 15 m. 2 ada doğdu, 1 ada bölündü.” Araç açık kalır, sıradaki yol beklenir |
| 6 | Ctrl+Z | Yol, kavşak ve adalar birlikte geri gelir |

“Değince bitir” bir öneridir; gerçek pencerede denenmeden kabul edilmemeli.

### 9.3 Sonradan düzenleme

| İstek | Nasıl | Sonuç |
|---|---|---|
| Yolu kaydır | Eksen kenarını sürükle | Bağlı uçlar düğümde birlikte gider; bırakınca tek adım |
| Genişlet | Kenar tutamacı, ya da seç + sayı, ya da galeriden tip | Kaç ada ve parselin daraldığı söylenir; en az cepheyi ya da derinliği tutmayan parsel kırmızı |
| Tipin genişliğini değiştir | Galeri kartı → genişlik | O tipteki bütün yollar; önce sayı sorulmaz, kaç yol etkilendiği yazılır |
| Yolu kıvır | Eksen kenarının ortasını çek [TF7] | Kurp; ada kenarı yay olur |
| Köşe yarıçapı | Köşe tutamacı [IW5, CE7] | Yalnız o köşe; “tipe dön” ile geri |
| Yolu sil | Sil | Adalar birleşir; büyük adanın değerleri kalır, kaybolan değer söylenir (“Ada 12'nin Park kullanımı kalktı”) |
| Yol bir adayı böldü | — | İki ada da kullanımı ve koşulu alır; yalnız kesilen parseller yeniden bölünür |
| Ada elle düzeltildi | Ada köşesi sürüklendi | “Elle” işareti; yol değişince sessizce ezilmez, farkı gösterilir |
| Mevcut çizgiler var | Çizgileri seç → Yol yap | Eksen sayılır, düğümlenir, uymayan uçlar listelenir |

### 9.4 Boş durum ve adım kılavuzu

Boş durumun üç kuralı [IN5]: durumu söyle, o alanın ne işe yaradığını öğret, doğrudan işe götüren düğme koy.
- **Sınır yok:** “Plan sınırı yok.” Düğmeler: *Sınır çiz* · *Seçili çizgiden al* · *Seçili parsellerden birleştir*.
- **Yol yok:** *Yol çiz* · *Izgara kur* · *Mevcut çizgileri yol yap*.
- **Adım listesi** (sağ panel): her satır bir araç başlatır ve durumunu yazar; hiçbiri ötekini kilitlemez.
  `✓ Sınır 48,20 ha · ✓ Yol 12 eksen · ● Ada 34 (7 kullanımsız) · ○ Yapılaşma 0/34 · ○ Parsel · ○ Donatı 3 eksik`.
- Pencere, sihirbaz, hoş geldin ekranı yok.

### 9.5 Hız hedefi

- 0,1 s içindeki yanıt kullanıcıya “ben yaptım” hissi verir; doğrudan elle oynatma için sınır budur [IN4].
- StreetGen tek bir sokağı komşularıyla yaklaşık 200 ms'de üretiyor, bütün Paris'i 10 dakikanın altında [AL5, M].
- Lipp ve arkadaşları 3 000 parsel ve 560 sokakta, uzamsal indeks olmadan, eski bir dört çekirdekli işlemcide saniyede
  yaklaşık 15 kare veriyor [AL4, M].
- **Hedef [S]:** sürüklerken her karede yalnız değişen kenarlara komşu adalar kurulur; bırakınca ada, parsel ve gösterge
  0,1 s içinde. Bütün planı yeniden hesaplamak hiçbir zaman imleç yolunda olmaz.

### 9.6 Kabul ölçüleri (tık sayısı) [S]

| İş | En çok |
|---|---|
| Kapalı sınırda kesişen iki yol, dört ada | 4 tık + 2 Enter, tek araç (“Değince bitir” tutulursa Enter da yok) |
| On iki adalık ızgara | 3 tık |
| 10 m yolu 15 m yap | 1 tık + genişlik değeri + Enter |
| Otuz adaya aynı kullanım | 1 pencere seçimi + 1 tık |
| Bir adayı parselle | 1 tık + Enter |
| Parselin alanını kesin değere getir | Çift tık + sayı + Enter |
| Yol 5 m kayınca ada, parsel ve göstergenin yenilenmesi | Kullanıcı işi yok |

### 9.7 Önce hangisi [S]

| Sıra | İş | Neden önce |
|---|---|---|
| 1 | Yol = eksen + tip; düğüm; adanın doğması; tek geri alma | Öbür her şey buna dayanır; tık sayısını en çok bu düşürür |
| 2 | Kullanım fırçası ve gösterge şeridi | Parsele bağlı değil; plancı sonucu ilk burada görür |
| 3 | Yol düzenleme: tutamaçlar, tip galerisi, ızgara, paralel yol | 1'in üstüne kurulur; değişikliğin korkusunu kaldırır |
| 4 | Parselleme: önce şerit, sonra iskelet, en son OBB | Düzgün adaların çoğunu şerit çözer |
| 5 | Mevcut çizgiyi yol yap; elle ada; senaryo karşılaştırma | Var olan işi olan büro için geçiş yolu |

---

## 10. Yol ağından ada üretme algoritması

### 10.1 Hangi girdide hangi yol

| Girdi | Yöntem |
|---|---|
| Kullanıcı eksen çiziyor | **Eksen çizgesinin gözleri + kenar ötelemesi** (§10.2). Asıl yol budur |
| Yol kenarları çizgi olarak var (halihazır, içe aktarılan) | Çizgilerin kapattığı gözler doğrudan ada; ya da iki kenarın ortasından eksen türet, ağa bağla |
| Yol alan olarak var, eksen yok | Plan sınırı eksi yol alanlarının birleşimi: bir kez. Sonradan izlemesi isteniyorsa eksen türetilir |
| Ada elle çizilecek | Çizilir, “elle” işaretlenir; yolla çakışırsa söylenir, oynatılmaz |

StreetGen aynı iki katmanı kullanır: eksen topolojisinden göz, sonra yol yüzeyinin çıkarılması; yol yüzeyi üretilemeyen yerde
ada sınırı eksenden geçer, sonuç yine çıkar [AL5]. Yalnız koridorların birleşimiyle çalışmanın bilinen kusuru: üç kollu
kavşakta yüzeyler ortayı kapatmayabilir [AL6].

### 10.2 Tarif

1. **Kaynak.** Düğüm; kenar (doğru ve yay parçalı eksen, tip, sol ve sağ yarım genişlik ayrı). Plan sınırı, yarım genişliği
   sıfır ve kilitli kenarlar olarak çizgeye girer.
2. **Düğümleme, çizerken.** Kenetle tutulan uç düğüm olur; geçilen her eksen bölünür. T'de geçen yol iki kenara ayrılır ama
   “geçen yol” bağı saklanır. Kenetlenmeden yaklaşmış uç **sessizce birleştirilmez**: “Uç 8 cm kısa” bulgusu, tek tıkla
   düzelir.
3. **Gözler.** Her düğümde çıkan kenarlar teğet açısına göre sıralanır; teğet eşitse eğrilik karar verir. Yarım kenarlar
   gezilir; her kapalı dönüş bir göz. Dış göz ada değildir. Ada içindeki ayrık halka, içinde durduğu göze delik olur.
4. **Öteleme.** Gözün her kenarı o yandaki yarım genişlik kadar içeri: doğru → paralel doğru, yay → eş merkezli yay.
5. **Köşe.** Ardışık iki ötelemenin kesişimi. Farklı genişlikte ayrı kural gerekmez. Eksenler θ açısıyla buluşuyor, yarım
   genişlikler h₁ ve h₂ ise köşenin düğümden uzaklığı:
   `s₁ = (h₂ + h₁·cos θ) / sin θ`, `s₂ = (h₁ + h₂·cos θ) / sin θ`.
6. **Köşe biçimi.** Yay, pah ya da keskin; tipten gelir, köşede ezilir. Yayın teğet boyu `t = r / tan(θ/2)`.
7. **Sığma.** Kenarda kalan boy = kenar − iki uçtaki s − iki uçtaki t. Eksiye düşerse yarıçap sığan en büyük değere indirilir
   **ve söylenir** (StreetGen de yarıçapı sığana indirir [AL5]).
8. **Geçerlilik.** Halka kendini kesmiyor, alanı artı, gözün içinde. Değilse **yedek:** göz − yol alanlarının birleşimi; ada
   yine çıkar, “kontrol gerekli” ve nedeniyle.
9. **Eşleme.** Yeni gözler eskileriyle örtüşme alanına göre eşlenir; kimlik, numara, kullanım ve koşul taşınır. Bölünen ada
   ikisine verir; birleşende büyük olan kalır, kaybolan söylenir.
10. **Yalnız değişen.** Değişen kenarların iki yanındaki gözler ve onların düğümleri yenilenir; kalan adaya dokunulmaz.

**Denetim örneği** (h₁ = 5 m, h₂ = 7,5 m, r = 5 m; hesap benim, sınamaya konabilir):

| θ | s₁ | s₂ | t |
|---|---|---|---|
| 90° | 7,500 | 5,000 | 5,000 |
| 60° | 11,547 | 10,104 | 8,660 |
| 30° | 23,660 | 22,990 | 18,660 |
| 15° | 47,638 | 47,309 | 37,979 |
| 5° | 143,203 | 143,094 | 114,519 |

Son satır tuzağı gösterir: 5°'de köşe 143 m ileridedir.

### 10.3 Özel düğümler

| Durum | Kural | Tuzak |
|---|---|---|
| Farklı genişlikler | 5. adım yeter | Köşe açıortayda değildir; açıortay varsayan kod yanlış yere koyar |
| **T kavşak** | Geçen yolun karşı kenarı kesintisiz; yan yolda iki köşe | Karşı kenarda 180° köşe: kesişim kararsız. Aynı doğru ve aynı genişlik birleştirilir. Geniş yol dar yola dikken StreetGen'de çıkıntı kalıyor [AL5] |
| Yol ortasında genişlik değişimi | Basamak ya da geçiş boyu (simetrik, sol, sağ) [AL5] | İki kollu düğüm genel kurala girerse kesişim yok |
| Beş ve daha çok kol | Ardışık çiftler, aynı kural | Dar açılı komşu kollarda köşe uzağa kaçar: sınırla ve pahla |
| Dar açılı ayrılma | Ada burnu en küçük yarıçapla yuvarlanır | Neredeyse paralel yollar aşırı büyük kavşak verir [AL6] |
| **Çıkmaz sokak** | Uç: düz, yarım daire, daire başı, çekiç; ada U biçiminde sarılır | Yolun iki yanı **aynı** gözdedir; gözü silmemeli |
| Halka yol (aynı düğüme dönen) | İki ucu ayrı say | “En yakın kesişim” aramak yanlış uca gider [AL7]; StreetGen'de bütün ada kavşak sanıldı [AL5] |
| Birbirine çok yakın iki kavşak | Önce yarıçap düşür; olmuyorsa “tek kavşak yapılsın mı” diye **sor** | Kendiliğinden birleştirme zincirleme hata verdi [AL6] |
| Dönel kavşak | Düğüm yerine daire yol ve orta ada | Kollar daireye bağlanır, düğüme değil |
| Sınıra dayanan yol | Uç yarım genişlik kadar dışarı uzatılıp sınırla kesilir | Eğik gelişte uçta üçgen boşluk [CA1] |
| Sınır boyunca yol | Eksen sınırın üstünde mi, yolun tamamı içeride mi: seçenek | Sınır ile eksen çakışınca çift kenar |

### 10.4 Sayısal tuzaklar

| Tuzak | Belirti | Karşılık |
|---|---|---|
| Büyük koordinat | Kuzey 4 480 000 m'de son basamak 9·10⁻¹⁰ m; ham koordinatla alan çarpımının son basamağı yaklaşık 0,0005 m² | Ada başına yerel başlangıç |
| Yakın paralel | Köşe 1/sin θ ile kaçar | Uzaklık sınırı; açı eşiği yerine **yer değiştirme** eşiği |
| Yayı kirişe çevirmek | Yay parçalanınca birleşim yanlış çıktı [AL5] | Kesin yay; kiriş yalnız çizimde |
| Çakışan eksenler | Çift kenar, sıfır alanlı göz | Üst üste gelen parça tek kenar |
| Küçük yarıçaplı kurp | Yarım genişlik yarıçaptan büyükse iç kenar ters döner | İç yay düşer, komşular kesişir |
| Sıra bağımlılığı | Aynı ağ başka sırada başka sonuç | Kimliğe göre sıralı gezme |
| Kapanma | Ada + yol ≠ plan | Ortak kenar bir kez; her kurulumda toplam denetimi |
| Boole yedeğinin sağlamlığı | Kayan noktada kendini kesen sonuç | Kesinlik artırılarak yeniden deneme; bir kitaplık sırasıyla kayan nokta, kenetli, ızgaraya yuvarlamalı dener [AL10, Ö] |

### 10.5 Sınama kümesi

Artı (eşit ve farklı genişlik); T; geniş yol dar yola T; 5 kol; 15° ayrılma; çıkmaz sokak; halka yol; iki yakın kavşak;
kurplu eksen; sınıra eğik gelen yol; ayrık iç halka; iki yolun kısmen çakışması. Her birinde: ada sayısı, alanların toplamı,
köşe koordinatları, çizim sırasından bağımsızlık, kaydet-aç sonrası aynı sonuç.

---

## 11. Parsel bölme algoritması

### 11.1 Hangi adada hangi yöntem

| Ada | Yöntem | Neden |
|---|---|---|
| Uzun, düzgün, iki parsel derinliğinde | **Şerit:** orta hat + cepheye dik kesim | İskeletin en yalın hali; sonuç önceden bilinir |
| Eğri kenarlı, çıkmazlı, organik | **İskelet** | Halka ve çıkmaz mahallelerde üçü içinde en iyisi [AL3]; her parsel yola bakar |
| Sığ (iki sıra sığmıyor) | Tek sıra; cephe kullanıcının ya da geniş yolun yanı | Giraffe tek sırayı kendiliğinden açar [G1] |
| Çok derin | Çevre şeridi (ofset) + iç alan; ya da ara yol öner | Ofset genişliği = parsel derinliği [CE10] |
| Büyük, düzensiz; sanayi, ticaret | **Dikdörtgen kutuyla özyineli (OBB)**, yola çıkış zorunlu | Alanı yedi ada türünün yedisinde, genişliği dördünde en iyi tutturdu [AL3] |
| Kesin alan istenen tek parsel | Kaydırma çizgisi (hedef alan) | Kapalı çözüm var (§12) |
| Karışık parsel boyları | Cephe boyunca sırayla dizme | Giraffe karışımı [G3] |

**Beklentiyi doğru kurun:** Montreal'de her tür için 30 ada üstünde yapılan karşılaştırmada en iyi algoritma bile gerçek
parsellere istatistikçe benzeyen sonucu adaların ancak **%20–50'sinde** verdi [AL3]. Kendiliğinden bölme bir başlangıçtır;
elle düzeltmenin kolaylığı en az algoritma kadar önemlidir.

Ayrıntı [AL3]: halka ve çıkmaz: iskelet %32, OBB %30, kutu + ızgara %9. Eğri ızgara: OBB %20 ve %30. Düz ızgara, eşit parsel:
OBB %27; farklı parsel: kutu + ızgara %41. Parçalı ızgara: OBB %21; farklı parsel: kutu + ızgara %48.

### 11.2 Yöntemlerin artısı eksisi

| | İskelet | OBB | Ofset | Şerit |
|---|---|---|---|---|
| Yola çıkış | Kuruluştan | Ayrıca zorlanır; iç parsel üretebilir [AL2] | Kuruluştan | Kuruluştan |
| Kesimin yönü | Yola dik | Kutunun yönü; yola dik olmayabilir | Yola dik | Yola dik |
| Cephe | Doğrudan değer | Yalnız durma sınırı [AL3] | Doğrudan | Doğrudan |
| Alan | Dolaylı | Doğrudan | Dolaylı | İkisi de |
| Arka hat | Düzgün ve ortak | Kırık olabilir | Ofset çizgisi | Düzgün |
| Komşu düzenlemeye duyarlık | Bütün ada biçimine bağlı | Yerel; uzak değişiklikten az etkilenir | Bütün ada | Düşük |
| Sayısal zorluk | Yüksek (§11.6) | Düşük | Orta | Düşük |

Orta eksen (medial axis) kullanılmaz: eğri yaylar ve sivri köşeler üretir [AL2].

OBB ayrıntısı tezde yorum satırına alınmış bir taslaktan okundu; CityEngine belgesi [CE10] ve karşılaştırma [AL3] aynı yöntemi
doğruluyor. Vanegas ve arkadaşlarının 2012 makalesinin kendisi açılamadı (dosya sınırı); yöntem ortak yazarın tezinden [AL2].

### 11.3 Tarif: şerit ve iskelet

Girdi: ada (doğru ve yay), kenar başına “yola bakar” ve yol genişliği; en az cephe, en az derinlik, hedef alan ya da sayı,
köşe cephesi, artık kuralı.

1. **Sınıflandır.** En büyük iç çemberin çapı adanın derinliğidir (düzgün adada tam, düzensizde yaklaşık); iki sıra, tek sıra, çok derin ya da “olmaz” (nedeniyle).
2. **Cepheler.** Aynı yola bakan ardışık kenarlar tek cephe olur (kurbun kirişleri de).
3. **Orta hat.** İskelet, en çok derinlik D'ye kadar: yola bakan kenar yürür, bakmayan durur. D büyükse orta hat, küçükse
   ortada iç alan kalır; tek parametreyle ikisi arasında geçilir [AL2].
4. **Köşeyi dikleştir.** İskeletin köşedeki eğik kenarı bir yana verilir: öntanımlı **geniş yol**, eşitse uzun kenar [CE10].
   Köşeye tıklayınca öbür yana geçer. Böylece köşe parseli dik kenarlı olur.
5. **Dağıt.** Cephe boyu L, köşe cephesi K, en az cephe W:
   `n = ⌊(L − 2K) / W⌋`, artık `e = (L − 2K) − n·W`.
   Hepsine yay: `W′ = W + e/n`. Sona ekle: son parsel `W + e`. Ayrı bırak: `e` genişliğinde parça (en azı tutmaz, öyle
   işaretlenir). Köşelere ver: `K′ = K + e/2`. Kurplu cephede en az cephe, içeride bir çizgide ve kiriş boyunca ölçülür
   [B2, C1]: seçenek olarak sunulur, hangisinin kullanıldığı yazılır.
6. **Kesim.** Cephenin o noktadaki dikine. Adanın bir köşesine çok yakınsa köşeye oturtulur ve söylenir.
7. **Eşit alan** istenirse 5 yerine: kesim cephe boyunca kaydırılır, birikmiş alan hedefe gelince durur. İki köşe arasında
   alan ikinci derecedendir, kapalı çözülür.
8. **Kesimleri adaya uygula.** Parseller ayrı çokgen olarak üretilmez; **bütün kesim çizgileri ada üstünde tek düzenlemede**
   uygulanır. Ortak kenar tek, toplam alan adanınkine tam eşit, kurplu cephe yay kalır. İskelet yalnız çizgi yeri verir;
   sayısal kusuru parsele geçmez [S].
9. **Ayıkla.** En azın altındaki ya da üçgen kalan, en uzun ortak kenarlı komşuyla birleşir; yinelenir [AL2, CE10]. Birleşme
   söylenir.
10. **Denetle.** Her parsel: yola çıkış, cephe, derinlik, alan, köşe cephesi; tutmayan kırmızı, nedeniyle.

**Örnek** (örnek sayılar, imar değeri değil): ada 120 × 50 m, W = 14, K = 16, D = 25. Sıra başına `⌊88/14⌋ = 6` iç parsel,
artık 4,00 m, yeni cephe 14,667 m, iç parsel 366,67 m², köşe 400,00 m². Ada 16 parsel, toplam 6 000,00 m². Köşe r = 5 m
yuvarlanınca her köşe parseli 5,37 m² küçülür: hesapta görülmeli.

### 11.4 Tarif: OBB

1. En küçük alanlı dikdörtgen; uzun kenarına dik, ortasından böl.
2. Çizgi bir köşeye yakınsa köşeye oturt.
3. Parçalardan biri yola çıkmıyorsa bölmeyi 90° döndür; yine olmuyorsa bölme.
4. Alan hedef aralığına girince ya da cephe en aza inince dur.
5. Rasgele kaydırma (CityEngine'de düzensizlik değeri) KentOS'ta **olmaz**: plan belgesidir, aynı girdi aynı sonucu verir [S].

### 11.5 Eşit cephe mi eşit alan mı; düzenlemeden sonra ne olur

- İskelet cepheyi eşitler; incelenen mahallelerden birinde tasarımcılar **alanı** eşitlemişti ve algoritmada bunu seçecek
  değer yoktu; yazar eklenmesini öneriyor [AL2]. KentOS ikisini de sunar.
- Ada biraz değişince parseller **biçim değiştirerek** izler (ortalama değer koordinatları); çok değişince yalnız o ada yeniden
  bölünür; kullanıcının koruduğu parsel kalır; öznitelik geometriden ayrı, çapasıyla saklanır ve nesne silinince en yakın aynı
  türe geçer [AL4].
- **KentOS kuralı [S]:** elle düzeltilmemiş ada yeniden bölünür. Elle düzeltilmiş adada parseller oranla izler ve “gözden
  geçir” işareti alır; sessizce yeniden bölünmez.

### 11.6 İskeletin sayısal tuzakları [AL8]

- Neredeyse aynı anda olan olaylar sırayı şaşırtır: küçük zaman aralığındaki olaylar birlikte işlenir.
- Aynı doğru üstündeki kenarlar ve çok dar açılar: köşenin hızı belirsiz ya da sonsuz.
- Yakın köşeleri birleştirmek çoğu kez yeni sorun açar.
- Bir kitaplıkta iskeletin adanın dışına taştığı bildirilmiş [AL9, Ö].
- **KentOS'a özgü:** hazır iskelet, aynı doğru üstünde farklı hızlı iki kenarı **reddeder** (`Collinear`). İmarda bu sıradan bir
  durumdur: ada kenarının bir bölümü yola, devamı komşu parsele bakar. Çözüm: iskeletten önce o noktadan cepheye dik bir
  kesimle adayı ikiye ayırmak.

### 11.7 Daha yeni çalışmalar

- Yol ve parseli **birlikte** üretme (2024) [AL12]: alan sıradüzenli ikiye bölünür, her parsel yola çıksın diye çizge
  aramasıyla yol eklenir, sonra ikisi birlikte iyileştirilir. Girdi: istenen parsel sayısı, halka ya da çıkmaz düzeni, yön.
- Alanı sıradüzenli bölerek düzen üretme (2013) [AL13, Ö].
- Voronoi ve genetik algoritmayla parselleme (2024) [AL14]: 4,2 dakika; etkileşimli kullanım için yavaş.

KentOS'un ilk sürümü için gereksizdir; “bu alana 120 parsel sığdır” gibi bir özellik ileride bunlardan beslenir [S].

---

## 12. KentOS'ta hazır olan ve eksik olan

Depo yalnız okundu, hiçbir dosya değişmedi.

| İhtiyaç | Bugün | Eksik |
|---|---|---|
| Genişlikli yol çizimi | `crates/native/interaction/src/road/plan_road.rs`: canlı alan önizlemesi; Tür, Genişlik, Kaldırım, Refüj, Eksen; Esc son noktayı alır | Ağ yok: yollar birbirini tanımıyor. Yazılan alan eksenle bağını yitiriyor. Eksende yay ADR 0198'de kapsam dışı |
| Kavşak | Kavşak temizle: seçilen alanları birleştirir, iç köşeleri yuvarlar (`crates/shared/geometry-core/src/ops/road.rs`) | Ayrı adım olması. Yaylı köşe bırakılıyor; sığmayan yarıçap bırakılıyor (küçültülmüyor) |
| Gözler, birleşim, fark, bölme | `geom/arrangement.rs`, `geom/overlay.rs`, `geom/region.rs`: yaylar kesin, delikler var | Göz ile eksen kenarı arasında kimlik bağı |
| Çizgilerden alan | `ops/polygonize.rs`: gözleri ve boşta kalan uçları söyler | — |
| Yaylı öteleme | `geom/offset.rs` (köşe uzaması en çok 4 kat, sonrası pah) | İki yana farklı genişlik, kenar kimliği |
| İskelet | `geom/roof_skeleton.rs`: **kenar başına hız**, 0 olabilir; çatı için yazılmış | Paket içine kapalı; tek halka, düz kenar; kaba kuvvet (köşe sayısının küpü); §11.6'daki ret |
| Hedef alana kesim | `ops/area_cut.rs`: kapalı çözüm, seçilen kenara paralel | Düz kenarlı tek halka; cepheye dik kesim yok |
| Topoloji temizliği | `ops/topology/`: kullanıcının verdiği toleransla | — |
| Parsel bölme aracı | `tool.subdivide` (İfraz) katalogda **bekliyor** | Araç |
| İmar kararı ve denetim | `cad.zoning.*`: karar alanı, denetim, işaret, plan değişikliği taslağı | Canlı gösterge, fırça |

**En önemli fark:** bugün yol bir **alandır** ve eksen isteğe bağlı bir çizgidir. Öncü araçlarda kaynak **eksendir**, alan
türevidir. Sekmeyi yeniden tasarlarken verilecek ilk karar budur [S].

---

## 13. Kullanıcı yakınmaları ve KentOS'un kaçınacakları

| Yakınma ya da belgenin kendi uyarısı | Nerede | KentOS kuralı |
|---|---|---|
| Yol kuşağı eksen değişince güncellenmiyor | Civil 3D [C7, B] | Türetilen nesnenin bağı kopmaz |
| Yol genişletme gibi küçük bir değişiklik bütün parsellere elle yayılıyor | Civil 3D öncesi araçlar [C15, Ö] | Tek kaynak, tek geri alma adımı |
| Parsel başka kaba taşınınca ilişkiler karışıyor; ortak kenarlar gidiyor; hayalet parseller; bozulan “site” | Civil 3D [C9; C10–C12, K] | Gizli kap yok; ortak kenar bir kez |
| “Çözüm yok”; kurbun başından başlayan cephe | Civil 3D [C2 B, C13 K] | En yakın sonuç + tutmayan koşul |
| Bir kullanıcı parsel nesnesi yerine düz çizgi çizmeyi yeğliyor | Civil 3D [C13, K] | Araç düz çizgiyi de kabul eder: çizgiden yol, çizgiyle böl |
| Kullanıma göre alan toplamı alınamıyor | Civil 3D [C14, K] | Gösterge şeridi ve tablo hazır |
| Plan sınırını sıfır genişlikli yolla izlemek; sonucu sabitlemek; eskileri elle silmek | CityEngine + Urban [CE15] | Sınır kenardır; sabitleme yok |
| Öğrenmesi zor, güçlü makine | CityEngine [K] | Tek araç, dört seçenek |
| Kavşak çevrilince dağılıyor; genişlik değişmiyor | InfraWorks [IW2, IW3, K] | Kavşak türevdir; genişlik açık değer |
| Çok köşeli sınır ve çok parsel yavaş | ArcGIS Urban [AU5, B] | Yalnız değişen ada; uzamsal indeks |
| Kırpılan parsel çok parçalı kalıyor, kenar türü sıfırlanıyor | ArcGIS Urban [AU4, AU5, B] | Parça ayrı ada olur; kenar türü yoldan gelir |
| Elle düzenleme zor, küçük düzensiz arsa çözülmüyor | TestFit [K] | Üretilen her çizgi elle sürüklenir |
| Düğümlü akış kurmak | Giraffe, Grasshopper [G1, AL17] | Akış kurulmaz, araç vardır |
| Çizgi yönü yanlışsa sonuç ters | Carlson [CA2, CA3, B] | Çizim yönü sonucu değiştirmez |
| On iki ayrı adım | Carlson [CA3, B] | Yol → ada tek adım |

**Kısa yasak listesi [S]:** ön koşul penceresi · ayrı kavşak ve temizlik aracı · sessiz birleştirme · yola çıkmayan parsel ·
rasgele sonuç · yeniden üretince silinen öznitelik · hesaplanamayan yerde 0 · parsel başına pencere · toplam için dışarıda tablo.

---

## 14. DOĞRULANAMADI

- CityEngine: çizerken genişliğin hayalet önizlemesi; değerlerin çoğunun öntanımlısı (belge yazmıyor).
- ArcGIS Urban: yoldan ada üretimi (belgede yok; iş CityEngine'e bırakılıyor).
- TestFit: parsel değerlerinin adları; tam tık sayısı; 207 ve 235 parselin hangi koşulda çıktığı. Yardım sitesi oturum istiyor.
- OpenSite: yol düzenlenince parsellerin yeniden kurulması; köşe parseli. ConceptStation: adım adım kavşak.
- Forma: sayfalar açılmadı; bilgiler arama özetinden. Street Design beta'nın parsele etkisi bilinmiyor.
- InfraWorks: yol boyunca parsel. Vectorworks: yoldan ada. Trimble: eksenden parsel.
- CityCAD: yol genişliği, kavşak, parsel. Hektar, Delve, Blocktype: etkileşim ayrıntısı. KREAX: böyle bir ürün bulunamadı.
- Alman ve Fransız araçları: çizimi hızlandıran davranışlar; WS LANDCAD ayrıntısı.
- Kullanıcı yakınmaları tekil yorumlardır, ölçüm değildir.
- Cities: Skylines II sayfası çizerken canlı uzunluktan söz etmiyor.

---

## 15. Kaynaklar

**CityEngine.** CE1 [B] https://doc.arcgis.com/en/cityengine/2026.1/help/street-creation-polygonal-street.htm ·
CE2 [B] https://doc.arcgis.com/en/cityengine/2026.1/help/street-creation-freehand-street.htm ·
CE3 [B] https://doc.arcgis.com/en/cityengine/2026.1/help/help-grow-a-street.htm ·
CE4 [B] https://doc.arcgis.com/en/cityengine/2023.1/help/help-edit-street-curves.htm ·
CE5 [B] https://doc.arcgis.com/en/cityengine/latest/help/street-designer-edit-lanes.htm ·
CE6 [B] https://doc.arcgis.com/en/cityengine/latest/help/street-designer-street-configuration.htm ·
CE7 [B] https://doc.arcgis.com/en/cityengine/2026.1/help/help-intersection-parameters.htm ·
CE8 [B] https://doc.arcgis.com/en/cityengine/latest/help/help-street-and-crossing-shapes.htm ·
CE9 [B] https://doc.arcgis.com/en/cityengine/latest/help/help-cleanup-streets.htm ·
CE10 [B] https://doc.arcgis.com/en/cityengine/latest/help/help-layers-block-parameters.htm ·
CE11 [B] https://doc.arcgis.com/en/cityengine/latest/tutorials/tutorial-4-import-streets.htm ·
CE12 [B] https://doc.arcgis.com/en/cityengine/latest/tutorials/tutorial-16-urban-planning.htm ·
CE13 [B] https://doc.arcgis.com/en/cityengine/latest/help/help-graph-overview.htm ·
CE14 [Ö] https://www.esri.com/arcgis-blog/products/city-engine/design-planning/an-introduction-to-street-designer ·
CE15 [P] https://resources.esri.ca/news-and-updates/extending-arcgis-urban-with-cityengine-generating-parcels-subdivisions ·
yorumlar [K] https://www.g2.com/products/arcgis-cityengine/reviews , https://www.capterra.com/p/145353/CityEngine/

**ArcGIS Urban ve Pro.** AU1 [B] https://doc.esri.com/en/arcgis-urban/latest/help/help-zoning.html ·
AU2 [B] https://doc.esri.com/en/arcgis-urban/latest/help/help-create-plan.html ·
AU3 [B] https://doc.esri.com/en/arcgis-urban/latest/help/help-metrics-plan.html ·
AU4 [B] https://doc.esri.com/en/arcgis-urban/latest/help/help-edit-parcels.html ·
AU5 [B] https://doc.esri.com/en/arcgis-urban/latest/get-started/get-started-known-limitations.html ·
AP1 [B] https://pro.arcgis.com/en/pro-app/3.6/help/editing/divide-a-polygon-by-a-value.htm ·
GP1 (GeoPlanner) [B] https://doc.arcgis.com/en/geoplanner/latest/documentation/create-features.htm

**Autodesk.** IW1 [B] https://help.autodesk.com/cloudhelp/ENU/InfraWorks-Basics/files/GUID-41A0A0C2-C3AD-4C07-98C8-6CBDB9B1CBF3.htm ·
IW2 [K] https://forums.autodesk.com/t5/infraworks-forum/edit-conceptual-road-width/td-p/12015515 ·
IW3 [K] https://forums.autodesk.com/t5/infraworks-forum/infraworks-2020-component-roads-and-intersections/m-p/9564868 ·
IW4 [K] https://www.g2.com/products/autodesk-infraworks-360/reviews ·
IW5 [B] https://help.autodesk.com/cloudhelp/2016/ENU/InfraWorks-UpdatedTutorials/files/GUID-64F4F3C5-1D28-4CA1-974E-3B469E963CC5.htm ·
FO1 [Ö] https://autodesk.com/learn/ondemand/course/conceptual-design-with-autodesk-forma/unit/2ZO1fPUXog95hCzCvIXJ6w ·
FO2 [Ö] https://www.autodesk.com/learn/ondemand/tutorial/area-metrics-in-forma ·
FO4 [Ö] https://www.autodesk.com/blogs/design-with-forma/introducing-autodesk-forma-street-design/ ,
https://www.autodesk.com/blogs/design-with-forma/what-autodesk-forma-announced-au-2026/ ·
C1 [B] https://help.autodesk.com/cloudhelp/2015/ENU/Civil3D-UserGuide/files/GUID-E57675BB-8D82-4D51-9C43-93B2B680AAED.htm ·
C2 [B] https://help.autodesk.com/cloudhelp/2017/ENU/Civil3D-Tutorials/files/GUID-35AC8372-274B-4EC0-927E-29B2B8C9D614.htm ·
C3 [B] https://help.autodesk.com/cloudhelp/2025/ENU/Civil3D-Tutorials/files/GUID-4B39807D-7EA5-4B1D-A19A-9A02DAFE822A.htm ·
C4 [B] https://help.autodesk.com/cloudhelp/2022/ENU/Civil3D-BestPractices/files/GUID-3CDF021C-D93C-476C-B509-348D92C30343.htm ·
C5 [B] https://help.autodesk.com/cloudhelp/2015/ENU/Civil3D-BestPractices/files/GUID-E24C0939-BBF5-4C10-BC1A-3E037D4E5352.htm ·
C6 [B] https://help.autodesk.com/cloudhelp/2015/ENU/Civil3D-UserGuide/files/GUID-C2ED8AE5-2E70-4482-A41A-517AF700FE60.htm ·
C7 [B] https://help.autodesk.com/cloudhelp/2022/ENU/Civil3D-BestPractices/files/GUID-3AFF94E5-D458-4384-A0FC-6EECF1FE0C56.htm ·
C8 [B] https://help.autodesk.com/cloudhelp/2022/ENU/Civil3D-BestPractices/files/GUID-506B9DAF-83C0-4DF2-9265-CFD113E748FC.htm ·
C9 (eğitim kurumu, okundu) https://vdci.edu/learn/civil-3d/understanding-parcel-interactions-and-site-migration-in-civil-3d ·
C10 [K] https://forums.augi.com/archive/index.php/t-176661.html ·
C11 [K] https://forums.autodesk.com/t5/civil-3d-forum/workflow-to-remove-ghost-parcels/td-p/6690960 ·
C12 [K] https://forums.autodesk.com/t5/civil-3d-forum/need-help-corrupt-sites/m-p/8073132 ·
C13 [K] https://forums.autodesk.com/t5/civil-3d-forum/trouble-with-parcels/m-p/9205711 ·
C14 [K] https://forums.autodesk.com/t5/civil-3d-forum/parcel-areas-total-table/m-p/5736822 ·
C15 [Ö] https://www.oreilly.com/library/view/mastering-autocad-civil/9781118124475/9781118124475c05.xhtml ·
IN1 [Ö] https://help.autodesk.com/cloudhelp/2022/ENU/AutoCAD-LT-MAC/files/GUID-3EBD4C17-F0A5-49FA-B131-4AABE2E727DB.htm

**Bentley, Vectorworks, Carlson.** B1 [B] https://docs.bentley.com/LiveContent/web/OpenSite%20Designer-v4/en/GUID-5348F2E5-7590-4152-9AD1-DE4B2B6AB86A.html ·
B2 [B] https://docs.bentley.com/LiveContent/web/OpenSite%20Designer-v5/en/GUID-EED41859-6031-4705-B47A-B509E199B150.html ·
B3 [B] https://docs.bentley.com/LiveContent/web/OpenRoads%20Designer%20CONNECT-v12/en/GUID-64CC7905-F65B-4A72-8653-C99D3F166E12.html ·
B4 [B] https://docs.bentley.com/LiveContent/web/OpenSite%20Designer-v4/en/GUID-6945320B-BC8B-4B35-B1DB-6007E10F1091.html ·
B5 [Ö] https://docs.bentley.com/LiveContent/web/OpenRoads%20ConceptStation%20Help-v15/en/GUID-E026712D-AEDB-41FE-8B29-FF45355BC149.html ·
B6 [Ö] https://blog.bentley.com/?p=46679 ·
V1 [B] https://app-help.vectorworks.net/2026/eng/VW2026_Guide/SiteModel3/Creating_property_lines.htm ·
V2 [Ö] https://app-help.vectorworks.net/2024/eng/VW2024_Guide/SiteModel2/Creating_a_roadway_with_the_Vectorworks_Landmark_commands.htm ·
CA1 [B] https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Survey/Area_layout/LotNet_Road_Network/Lotnet_Road_Network.html ·
CA2 [B] https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Survey/Area_layout/Lot_Layout/Lot_Layout.htm ·
CA3 [B] https://files.carlsonsw.com/mirror/manuals/Carlson_2022/source/Tutorials/Lesson_4_Intersections_and_Subdivisions/Lesson_4_Intersections_and_Subdivisions.htm

**TestFit, Giraffe ve öbürleri.** TF1 [P] https://www.testfit.io/product/urban-planner ·
TF2 [P] https://www.testfit.io/blog/testfit-5-20-higher-yield-subdivisions-with-flexible-parcels ·
TF3 [P] https://www.testfit.io/blog/testfit-4-7-urban-planner-new-massing-tool ·
TF4 [P] https://www.testfit.io/blog/testfit-5-23-realistic-residential-layouts-with-organic-subdivisions ·
TF5 [P] https://www.testfit.io/blog/urban-plan-with-testfit ·
TF7 [P] https://testfit.io/blog/testfit-tips-tricks-hacks-to-become-a-power-user ·
TF8 [P] https://testfit.io/release/2020-release/testfit-2-5 ·
yorumlar [K] https://www.capterra.com/p/232707/TestFit/ , https://www.g2.com/products/testfit/reviews ·
G1 [B] https://intercom.help/giraffe-knowledgebase/en/articles/17629719-subdivide-site ·
G2 [B] https://intercom.help/giraffe-knowledgebase/en/articles/12551979-subdivide-lots ·
G3 [B] https://intercom.help/giraffe-knowledgebase/en/articles/17665820-subdivide-mix ·
G4 [B] https://intercom.help/giraffe-knowledgebase/en/articles/12037835-land-use-tool ·
G5 (dergi, okundu) https://aecmag.com/technology/giraffe-for-urban-planning/ ·
MO1 [B] https://modelur.github.io/docs/reference/city_block ·
3D1 [B] https://3dcityplanner.tawk.help/article/title-creating-comprehensive-masterplans-in-3d-city-planner ·
UF1 [P] https://urbanfootprint.com/blog/product/introducing-painting-2-0/ ·
CC1 [Ö] https://www.planetizen.com/node/39940 · CC2 (dergi, okundu) https://aecmag.com/news/citycad-20/ ·
HE1 [Ö] https://iagenerative.numeum.fr/voir/320512-parametric-solutions/ ·
DE-L [Ö] https://www.archdaily.com/949392/sidewalk-labs-reimagines-urban-planning-with-new-delve-generative-design-tool ·
BL1 [Ö] https://digitalplanningdirectory.org/?p=2097 ·
BL2 [Ö] https://hmlandregistry.blog.gov.uk/2023/07/10/how-blocktype-makes-it-easier-to-understand-housing-development-potential/ ·
CS1 [P] https://paradoxinteractive.com/games/cities-skylines-ii/features/road-tools ·
CS2 [P] https://www.paradoxinteractive.com/games/cities-skylines-ii/features/zones-signature-buildings ·
CS3 (dergi, okundu) https://gamedeveloper.com/design/how-colossal-order-turned-roads-into-the-backbone-of-cities-skylines-ii

**Almanya ve Fransa.** DE1 [B] https://bau.bremen.de/sixcms/media.php/13/Handreichung_XPlanung_SBMS_Vers_1_0.pdf ·
DE2 [Ö] https://www.staedteregion-aachen.de/fileadmin/user_upload/A_62/Dateien/Geodaten/Pflichtenheft_Xplanung.pdf ·
DE3 [Ö] https://d2vw8mc5mcb3gm.cloudfront.net/fileadmin/chemnitz/media/unsere-stadt/stadtentwicklung/bauleitplanung/Pflichtenheft_XPlanung_Chemnitz_Version1_0.pdf ·
DE4 [P] https://bbsoft.de/cont/cont_bauleitplanung.php?lang=en ·
DE5 [P] https://www.geoas.de/de/geodaten/fachmodul-pdf/bebauungsplan+12 ·
FR1 [Ö] https://cnig.gouv.fr/IMG/pdf/231220_standard_cnig_plu_v2024-01.pdf ·
FR2 [Ö] https://plugins.qgis.org/plugins/maj_plu_cnig/ · FR3 [Ö] https://plugins.qgis.org/plugins/plui_versionning/

**Etkileşim.** IN2 [B, sayfanın ilk bölümü] https://help.sketchup.com/en/using-measurements-box ·
IN4 (okundu) https://www.nngroup.com/articles/website-response-times/ ·
IN5 (okundu) https://nngroup.com/articles/empty-state-interface-design

**Algoritma.** AL1 (açılamadı, dosya sınırı) Vanegas, Kelly, Weber, Halatsch, Aliaga, Müller 2012, *Procedural Generation of Parcels
in Urban Modeling*, Computer Graphics Forum 31(2), DOI 10.1111/j.1467-8659.2012.03047.x, https://www.cs.purdue.edu/cgvlab/papers/aliaga/eg2012.pdf ·
AL2 [M] aynı yöntemin ortak yazarın tezindeki bölümü https://raw.githubusercontent.com/twak/unwritten_tex/master/14-parcels/parcels.tex (tez: https://theses.gla.ac.uk/4975) ·
AL3 [M] Wiseman ve Patterson 2015, CIRRELT-2015-26 https://www.cirrelt.ca/DocumentsTravail/CIRRELT-2015-26.pdf ·
AL4 [M] Lipp, Scherzer, Wonka, Wimmer 2011 https://www.cg.tuwien.ac.at/research/publications/2011/lipp2011a/lipp2011a-draft.pdf ·
AL5 [M] StreetGen https://arxiv.org/pdf/1801.05741 ·
AL6 [M] https://a-b-street.github.io/docs/tech/map/geometry/index.html ·
AL7 [M] https://github.com/a-b-street/osm2streets/tree/main/osm2streets/src/geometry ·
AL8 [M] https://djewsbury.github.io/2021/07/straightskeleton1 ·
AL9 [Ö] https://github.com/CGAL/cgal/issues/123 ·
AL10 [Ö] https://locationtech.github.io/jts/javadoc/org/locationtech/jts/operation/overlayng/OverlayNGRobust.html ·
AL12 (proje sayfası okundu) Chen, Song, Ortner 2024 https://sutd-cgl.github.io/supp/Publication/projects/2024-EG-UrbanModeling/index.html ·
AL13 [Ö] Yang, Wang, Vouga, Wonka 2013, ACM TOG 32(6) https://peterwonka.net/Publications/pdfs/2013.SGA.Yongliang.UrbanPattern.pdf ·
AL14 (büyük bölümü okundu) https://www.mdpi.com/2220-9964/13/7/224 ·
AL17 (okundu) https://smorgasbord.cdp.arch.columbia.edu/modules/5-computational-design-modeling-in-grasshopper/5-4-street-grid/

**KentOS deposu (okundu):** `docs/adr/0198-plan-roads.md`, `catalog/v1/ribbon.json` (Plan sekmesi), `catalog/v1/desktop.json`,
`crates/shared/geometry-core/src/geom/roof_skeleton.rs`, `geom/arrangement.rs`, `geom/region.rs`, `geom/offset.rs`, `ops/road.rs`,
`ops/area_cut.rs`, `ops/polygonize.rs`, `ops/topology/mod.rs`, `crates/native/interaction/src/road/plan_road.rs`, `DESIGN.md` §9.
