# A — Mekânsal Planlar Yapım Yönetmeliği (MPYY), ekleri, e-Plan ve PlanGML

**Okuma tarihi: bütün kaynaklar 16.12.2026'da okundu.** Her değerin yanında madde ya da ek numarası ve köşeli ayraçta
kaynak vardır ([K1], [K2] …). Kaynak adı tıklanınca URL açılır; tam URL listesi 14. bölümdedir.

İşaretler:

- İşaretsiz değer birincil resmî metinde okundu (mevzuat.gov.tr, Resmî Gazete, Bakanlık).
- **(HESAP)**: kaynakta yazmaz, bu notta toplanmış ya da çıkarılmıştır.
- **(İKİNCİL)**: resmî olmayan bir kopyadan okundu.
- **(MEVZUAT DEĞİL)**: açık kaynaklı bir eklentinin kendi kabulü ya da verisi.
- **DOĞRULANAMADI**: kaynak açılmadı ya da bulunamadı. Toplu liste 13. bölümdedir.

> **Durum (16.12.2026):** ara sürüm. Bölüm 1–12 yazıldı. Kalan: bisiklet yolu genişliğinin yönetmelik ekinden okunması, organize
> sanayi bölgesi imar planı şartnamesinin başka bir resmî kopyası, kaynak adreslerinin son denetimi.

---

## 0. Önce bunlar: en çok kullanılacak sayılar

| Kural | Değer | Dayanak |
|---|---|---|
| Plan ölçekleri | Nazım imar planı (NİP) 1/5.000; büyükşehirde 1/5.000 ile 1/25.000 arası her ölçek. Uygulama imar planı (UİP) 1/1.000 | MPYY m.4/1-i, 4/1-k [K1] |
| Açık ve yeşil alan (ilçe) | 10 m²/kişi; bunun en az %75'i kamuya ait, düzenleme ortaklık payına (DOP) tabi çocuk bahçesi, oyun alanı, park, meydan ve semt spor alanı | EK-2 ve Açıklama 9 [K2] |
| Açık ve yeşil alan (il bütünü) | +5 m²/kişi; toplam 15 m²/kişi | EK-2 ve Açıklama 10 [K2] |
| Eğitim, sağlık, sosyal-kültürel, ibadet, teknik altyapı | Nüfus grubuna göre; tam tablo 5. bölümde | EK-2 [K2] |
| Yürüme mesafesi (takriben) | 500 m: çocuk bahçesi, oyun alanı, açık semt spor alanı, aile sağlık merkezi, kreş, anaokulu, ilkokul. 1.000 m: ortaokul. 2.500 m: lise. 250 m küçük cami, 400 m orta (semt) cami, 150 m mescit | MPYY m.12/2, 12/3 [K1] |
| Gelişme alanında en dar yol | Yaya yolu 3,00 m; trafik yolu 10,00 m | MPYY m.26/6-c [K1] |
| Parselin yola çıkışı (mahreç) | 7,00 m'den dar yoldan alınamaz | MPYY m.26/6-c [K1] |
| Kat artışında karşılıklı cephe aralığı | K = [(Y1 + Y2) / 2] + 7,00 m | MPYY m.26/5-b [K1] |
| Çıkmaz yol | Taşıt geri dönüş kurbu olmadan açılamaz | MPYY m.26/6-ç [K1] |
| Bisiklet yolu | Plansız alanın yeni planında ayrılmış bisiklet yolu zorunlu; en az 1,30 m + emniyet mesafesi (0,60–1,75 m) | Bisiklet Yolları Yönetmeliği m.4/5, 4/8, Ek-1 [K15] |
| Karma kullanımda konut oranı | Planda yazılmamışsa en fazla %30 sayılır | MPYY m.21/10 [K1] |
| Yapı yüksekliği | "Yençok: serbest" yazılamaz; sanayi alanı, ileri atıksu arıtma tesisi, ibadethane alanı ve tarımsal amaçlı silo hariç | İmar Kanunu m.8/b [K9] |
| Plan İşlem Numarası (PİN) | Onaydan önce alınır; kesinleşen her paftanın önyüzüne PİN, onay tarihi ve sayısı yazılır, pafta mühürlenir | MPYY m.32/2, 32/6 [K1] |
| Sayısal teslim | Teklif aşamasında PlanGML yüklenmeden PİN verilmez (20 Şubat 2021'den beri) | Bakanlık raporu, Temmuz 2024, §5.1.1 [K8] |

### 0.1 Yönetmeliğin değişiklik tarihçesi

Resmî metnin sonundaki liste beş değişiklik sayar. Listede **2021 tarihli bir değişiklik yoktur** [K1].

| Resmî Gazete | Ne değişti | Nereden okundu |
|---|---|---|
| 14.06.2014 / 29030 | İlk yayım. EK-1b (mekânsal strateji planı gösterimleri) hâlâ 2014 metnidir | [K1], [K2] |
| 17.05.2017 / 30069 | m.11/2, 27/1-f, 30/1, geçici 2/1; **EK-2 tablosu değişti**. EK-2 o günden beri aynıdır | [K3] |
| 13.03.2022 / 31777 | m.3, 7/1-m, 21/15, 30. madde; EK-1a, 1c, 1ç, 1d, 1e yenilendi; Bakanlık adı | [K1]; eklerin yenilendiği bilgisi (İKİNCİL) |
| 11.05.2023 / 32187 | m.21/16 (motokurye araç parkı) ve "Motokurye Park Alanı" gösterimi | [K1]; gösterim bilgisi (İKİNCİL) |
| 07.06.2024 / 32569 | Afet ve iklim riskine ilişkin hükümler: m.4/1-b, 7/1-ğ, 8/3, 8/10, 9/2, 21/6, 21/7, 21/9, 21/17, 23/6-d, 23/6-v, 24/10-i | [K1]; m.1, 14/1-b, 19/1-h, 19/2-i ve eklere eklenen gösterimler (İKİNCİL) |
| **22.01.2026 / 33145** | m.5/1-f (kültürel tesis alanına cemevi yapıları eklendi); **EK-1a, 1c, 1ç, 1d, 1e bütünüyle yenilendi** | [K4] |

22.01.2026'nın getirdiği yeni gösterimler (Bakanlık duyurusu [K4]): Cemevi Alanı (EK-1d); Kentsel Arkeolojik Sit, Tuzla,
Mania Planı, Sınır Kapısı, Doğal ve Ekolojik Yapısı Korunacak Alan, Ekolojik Öneme Sahip Alan, Su Ulaşım Bağlantısı, Afet
Lojistik Alanı, Sokak Hayvanları Barınağı (EK-1a); Elektronik Haberleşme Altyapı Alanı (EK-1ç). 22.01.2026'dan sonra
yayımlanmış bir MPYY değişikliği aramada bulunmadı (16.12.2026).

---

## 1. Tanımlar

### 1.1 MPYY'nin tanımladığı kavramlar [K1]

| Kavram | Tanımın özü | Madde |
|---|---|---|
| Mekânsal plan kademeleri | Mekânsal strateji planı → çevre düzeni planı → nazım imar planı → uygulama imar planı. Her plan yürürlükteki üst kademeye uymak zorundadır | m.4/1-h, 6/1, 6/2 |
| Mekânsal strateji planı (MSP) | 1/250.000, 1/500.000 ya da daha üst ölçek; şematik ve grafik dil | m.4/1-ı |
| Çevre düzeni planı (ÇDP) | 1/50.000 ya da 1/100.000; bölge, havza ya da il düzeyi | m.4/1-c |
| Nazım imar planı (NİP) | Arazi parçalarının genel kullanışı, bölge tipleri, gelecekteki nüfus yoğunlukları, gelişme yön ve büyüklükleri, altyapı alanları, ulaşım sistemleri. Varsa kadastral durum işlenmiş, onaylı halihazır harita üzerinde, plan notları ve ayrıntılı raporla bütün. 1/5.000; büyükşehirde 1/5.000–1/25.000 | m.4/1-i |
| Uygulama imar planı (UİP) | NİP'e uygun, 1/1.000, onaylı halihazır harita üzerinde; içeriği 2.1'de | m.4/1-k |
| Koruma amaçlı imar planı | 2863 sayılı Kanun uyarınca hazırlanan nazım ve uygulama imar planı | m.4/1-ğ |
| Bütünleşik kıyı alanları planı | 1/25.000 ya da 1/50.000; kademelenmenin dışındadır, imar planlarını yönlendirir | m.4/1-b, 6/6 |
| Kentsel tasarım projesi | Kütle ve yapılanma düzeni, açık alan, taşıt, otopark, yaya ilişkileri; uygun ölçek | m.4/1-g |
| Ulaşım ana planı | Ulaşım sistemi, ağ, standart ve kapasite; kademelenmenin dışında, planlara girdi | m.4/1-j, 6/7 |
| Sosyal altyapı alanları | Eğitim, sağlık, dinî, kültürel ve idari tesisler, açık ve kapalı spor tesisleri; park, çocuk bahçesi, oyun alanı, meydan, rekreasyon alanı gibi açık ve yeşil alanlar | m.5/1-i |
| Teknik altyapı alanları | Elektrik, petrol ve doğalgaz iletim hatları, içme suyu, arıtma, kanalizasyon, atık işleme, trafo, enerji, ulaştırma ve haberleşme tesisleri ile **açık ya da kapalı otopark** | m.5/1-k |
| Öbür kullanım tanımları | Belediye hizmet alanı (a), çalışma alanları (b), endüstri bölgesi (c), endüstriyel gelişme bölgesi (ç), gar ve istasyon (d), küçük sanayi (e), kültürel tesis (f, 2026'da cemevi eklendi), lojistik bölge (g), otogar (ğ), resmî kurum (h), sanayi (ı), sosyal tesis (j), toplu işyerleri (l) | m.5/1 |
| Plan bütünü | Pafta, gösterim, plan notları ve plan raporu bir bütündür | m.7/1-b |
| Plan raporu | Ayrı bir maddedir; içeriği 10.3'te | m.9 |
| Plan İşlem Numarası | Tanım maddesi yok; onaydan önce Bakanlık sisteminden alınması zorunlu | m.32/2 |

### 1.2 MPYY'nin tanımlamadığı kavramlar

MPYY imar adası, imar parseli, yapı yaklaşma mesafesi, TAKS, KAKS, yapı nizamı, park, çocuk bahçesi, rekreasyon, plan notu ve
plan sınırı için tanım vermez. m.5/2, planlı alanlar imar yönetmeliğinin tanımlarına uyulmasını ister [K1]. Aşağıdaki
tanımlar bu yüzden başka metinlerdendir; program bunları MPYY'ye atfetmemelidir.

| Kavram | Tanımın özü | Dayanak |
|---|---|---|
| İmar adası | İmar planındaki esaslara göre meydana gelen ada | İmar Kanunu m.5 [K9] |
| İmar parseli | İmar adaları içindeki kadastro parsellerinin Kanun, plan ve yönetmelik esaslarına göre düzenlenmiş şekli | İmar Kanunu m.5 [K9] |
| Kadastro adası, kadastro parseli | Kadastro yapıldığı zaman var olan ada; o adadaki tescilli parsel | İmar Kanunu m.5 [K9] |
| Yerleşme alanı | İmar planı sınırı içindeki yerleşik ve gelişme alanlarının tümü | İmar Kanunu m.5 [K9]; PAİY m.4/1-üüüü [K10] |
| Yapı yaklaşma mesafesi | Yapının yola ve komşu parsellere en fazla yaklaşabileceği mesafe; planda yoksa PAİY'den | PAİY m.4/1-şşşş [K10] |
| Yapı nizamı | Ayrık, bitişik ya da blok. İkili ve ikiz nizam blok sayılır | PAİY m.4/1-pppp [K10] |
| TAKS | Taban alanının imar parseli alanına oranı | PAİY m.4/1-cccc [K10] |
| KAKS (emsal) | Yapının inşa edilen tüm kat alanlarının toplamının imar parseli alanına oranı. **KAKS ile emsal aynı tanımdır** | PAİY m.4/1-tt [K10] |
| Taban alanı ve emsal hesabının tabanı | Net imar parseli alanı | PAİY m.5/5 [K10] |
| Bina yüksekliği | Kot alınan noktadan saçak seviyesine kadar, planda ya da yönetmelikte öngörülen yükseklik | PAİY m.4/1-n [K10] |
| Ön, yan, arka bahçe | Ön: bina ön cephe hattı ile parsel ön cephesi arası (yola cephesi olan bütün bahçeler ön bahçedir). Yan: ön ve arka dışında kalan. Arka: ön bahçeye komşu olmayan arka cephe ile arka parsel sınırı arası | PAİY m.4/1-jjj, nnnn, b [K10] |
| Kademe hattı | Bir parselde farklı kat, yükseklik, yoğunluk, nizam ya da kullanımı ayıran plan çizgisi | PAİY m.4/1-mm [K10] |
| İfraz hattı | Parselin ifraz edileceği, planla belirlenen hat | PAİY m.4/1-jj [K10] |
| Yeşil alanlar | Oyun bahçesi, çocuk bahçesi, dinlenme, gezinti, piknik, eğlence, rekreasyon ve rekreaktif alanların toplamı | PAİY m.4/1-vvvv [K10] |
| Çocuk bahçesi | Oyun ve dinlenme; toplam 6 m²'yi geçmeyen büfe, süs havuzu, pergola ve genel tuvalet dışında tesis yapılamaz | PAİY m.4/1-vvvv-1 [K10] |
| Park | Yeşil bitki örtüsüyle dinlenme alanı; 19. maddedeki kullanımlar da olabilir | PAİY m.4/1-vvvv-2 [K10] |
| Piknik ve eğlence (rekreasyon) alanı | Kent içinde ve çevresinde günübirlik kullanıma yönelik, planla belirlenen yer | PAİY m.4/1-vvvv-3 [K10] |
| Millet bahçesi | Afette toplanma alanı da olabilen büyük yeşil alan; ölçütleri Bakanlığın rehberinde | PAİY m.4/1-vvvv-4 [K10] |
| Umumi hizmet alanı | Okul, yol, meydan, park, otopark, çocuk bahçesi, yeşil saha, ibadet yeri, karakol, pazar yeri, semt spor alanı gibi kamusal hizmete ayrılan alan | PAİY m.4/1-kkkk [K10] |

- **Mesire yeri, meydan ve semt spor alanı** için MPYY'de, İmar Kanunu m.5'te ve PAİY m.4'te ayrı tanım bulunmadı; adları
  kullanım listelerinde ve EK-1 ile EK-2'de geçer.
- **Plan notu ve plan sınırı** için de bu üç metinde tanım bulunmadı. Plan sınırının tek biçim kuralı gösterimdir (8.4).

---

## 2. Planda nelerin gösterilmesi zorunlu

### 2.1 Uygulama imar planı (1/1.000)

Dayanak m.4/1-k ve m.24/4 [K1]. **m.24/4 belirlenmesi gerekenleri kısa sayar:** ayrık, bitişik ya da blok yapı nizamı; TAKS;
KAKS; emsal; bina yüksekliği; yapı yaklaşma mesafeleri.

| Öğe | Zorunlu mu | Dayanak |
|---|---|---|
| Yapı adaları ve kullanımları | Evet | m.4/1-k |
| Yapı nizamı (ayrık, bitişik, blok) | Evet | m.4/1-k, 24/4 |
| Bina yüksekliği | Evet. Gösterim kuralı da kesindir: yükseklik simgesine metre ya da kat adedi yazılmış olmak zorundadır | m.4/1-k, 24/4; EK-1d notu [K2] |
| TAKS, KAKS ya da emsal | Evet | m.4/1-k, 24/4 |
| Yapı yaklaşma mesafesi | Evet | m.4/1-k, 24/4 |
| Ön cephe hattı, ifraz hattı, kademe hattı, ada ayrım çizgisi | Tanımda sayılır | m.4/1-k |
| Taşıt, yaya ve bisiklet yolları; ulaşım ilişkileri | Evet | m.4/1-k |
| Park, meydan; kentsel, sosyal ve teknik altyapı alanları | Evet | m.4/1-k |
| Uygulama etapları | Evet, tanımda sayılır | m.4/1-k |
| Kadastral durum | Varsa işlenmiş olmalı | m.4/1-k, 21/1 |
| Onaylı halihazır harita altlığı | Evet, en son onaylı olan | m.4/1-k, 21/1 |
| Onaylı kıyı kenar çizgisi | Kıyıda zorunlu | m.21/1 |
| Sağlık koruma bandı, güvenlik bölgesi, koruma kuşakları | Mevzuatta varsa gösterilir | m.21/5 |
| Tescilli varlıklar, koruma alanları | Ayrıntılı gösterilir | m.24/8 |
| Parsel büyüklüğü, parsel cephesi ve derinliği, arka cephe hattı, yol kotu ve altındaki kat adedi, bağımsız bölüm sayısı | **Yalnız gerektiğinde** | m.4/1-k |
| Karma kullanımda kullanım oranları, otopark, yeşil alan ayrıntısı, gerekirse bağımsız bölüm sayısı | Plan raporunda **ve** plan notlarında yazılır | m.9/5 |
| Özel proje alanında nüfus ya da yapı yoğunluğu, kullanım ve yapılaşma | Evet | m.21/11 |
| Motokurye araç parkı | Her araç için 1 × 2 m; ulaşım trafik etüdü şartıyla | m.21/16 |
| Afet ve acil durumda gereken açık alan ve yol | Gözetilir | m.21/13 |
| Erişilebilirlik (engelli, çocuk, yaşlı) tasarım ilkeleri | Geliştirilmesi esastır | m.24/6 |
| Yaya ve bisiklet yolları ile bisiklet park yerleri ilkeleri | Geliştirilmesi esastır | m.24/7 |
| Otopark | Ulaşım planına ve trafik yoğunluğuna göre semt ya da bölge otoparkı düzenlenir | m.11/6 |

MPYY **yol genişliğinin** planda sayıyla yazılmasını ayrı bir fıkrada istemez. Yol genişliği gösterimi EK-1d'de vardır (8.3) ve
PlanGML'de `YolGenisligi` zorunlu alandır (9.3). Yoğunluk da UİP'nin zorunlu öğesi olarak sayılmaz; NİP'in öğesidir.

### 2.2 Planda verilmeyen değerin yerine ne geçer

MPYY bunu düzenlemez; PAİY düzenler [K10]. Program, planda boş bırakılan alan için şu öntanımlıları göstermelidir:

| Planda yoksa | Geçerli olan | Dayanak |
|---|---|---|
| Yapı nizamı | Ayrık nizam | PAİY m.8/5 |
| TAKS (ayrık ve blokta) | En fazla %40 | PAİY m.5/6 (Değişik: RG-1/7/2026-33297) |
| KAKS | Yapı yaklaşma mesafelerine göre bulunan taban alanı × kat adedi (TAKS %40 tabanı üzerinden); uygulamada TAKS %60'ı geçemez | PAİY m.5/6 |
| Emsal | Taban alanı kat sayısı × kat adedi | PAİY m.21/4 |
| Ön bahçe ve yol kenarı, kamusal alana komşu bahçe | En az 5,00 m | PAİY m.23/1-a |
| Yan bahçe, arka bahçe | En az 3,00 m; 4 katın üzerindeki her kat için +0,50 m (park alanına komşu cephe hariç) | PAİY m.23/1-b, c, ç |

### 2.3 Nazım imar planı

- İçerik: genel kullanış biçimleri, bölge tipleri, **gelecekteki nüfus yoğunlukları**, gelişme yön ve büyüklükleri, sosyal ve
  teknik altyapı alanları, ulaşım sistemleri (m.4/1-i [K1]).
- NİP'te uygulama planının ayrıntı kararları alınmaz (m.23/1). NİP üzerinden ölçü alınarak uygulama yapılamaz (m.7/1-d).
- Plan, başka kademedeki bir planın büyütülmesi ya da küçültülmesiyle elde edilemez (m.7/1-e). **Programda NİP'i ölçekleyip
  UİP üretme düğmesi olmamalıdır; NİP yalnız altlık ve denetim kaynağı olabilir.**
- NİP'te karma kullanım olan alan UİP'te ayrıştırılır (m.24/9).
- UİP, NİP'teki donatının yerini ve büyüklüğünü; toplam standardın altına düşmeden, hizmet etki alanı içinde kalarak ve kurum
  görüşüyle değiştirebilir (m.24/2).
- UİP'te küçük alanlı donatı (çocuk bahçesi, yeşil alan, otopark, cep otoparkı, aile sağlık merkezi, mescit, karakol, muhtarlık,
  trafo …) eklemek NİP'e aykırı sayılmaz (m.24/3).

### 2.4 Plandan önce tamamlanacak işler

| İş | Kural | Dayanak [K1] |
|---|---|---|
| Eşik analizi | Zorunlu; plan kararının temel altlığı | m.22/3 |
| Jeolojik-jeoteknik ya da mikrobölgeleme etüdü | Onaylısı yoksa plan hazırlanamaz ve onaylanamaz; yerleşime uygunluk haritasına uyulur | m.21/6, 21/7 |
| Kurum görüşleri | 30 gün; uzun çalışma gerekiyorsa en çok 30 gün daha. Süre geçerse olumsuz görüş yok sayılır | m.8/2 |
| Kadastro ve halihazır altlığı | Varsa kadastral durum işlenmiş, en son onaylı halihazır | m.21/1 |
| NİP'in kesinleşmesi | NİP kesinleşmeden UİP onaylanamaz; aynı idare yetkiliyse eş zamanlı olabilir | m.21/2 |

---

## 3. Yol ve ulaşım

### 3.1 MPYY'nin sayısal kuralları [K1]

| Kural | Değer | Dayanak |
|---|---|---|
| Gelişme alanında yaya yolu | En az 3,00 m | m.26/6-c |
| Gelişme alanında trafik yolu | En az 10,00 m | m.26/6-c |
| Yerleşik alanda | Aynı ölçülere mülkiyet ve yapılaşmanın elverdiği ölçüde uyulur | m.26/6-c |
| Parsel mahreci | 7,00 m'den dar yoldan alınamaz | m.26/6-c |
| Devamlı yol | Belli bir kesimde şerit sayısı azaltılamaz, yol daraltılamaz | m.26/6-a |
| Yol kaydırma | Mülkiyet ve yapılaşma dikkate alınır | m.26/6-b |
| Çıkmaz yol | Taşıt geri dönüş kurbu olmadan ihdas edilemez. **Kurbun ölçüsü verilmez** | m.26/6-ç |
| Karayolları Genel Müdürlüğünün yolları | Kurumun görüşüne uyulur | m.26/6-d |
| Yol ve kaldırım genişliği | Trafik hacmine, yeni kullanımın trafik üretme ve çekmesine göre belirlenir | m.26/6-e |
| Yaya, engelli ve bisiklet payının artırılması | Şerit sayısı azalmadan ve TSE'ye uyularak, NİP değişmeden UİP'te yapılabilir | m.24/5 |
| Ada biçimi | İmar yolları, adalar çok küçük ve parçalı olmayacak biçimde düzenlenir | m.21/14 |
| Ulaşım sistemi | Araç trafiğini azaltan, toplu taşıma ve yaya öncelikli; park et-devam et ve durak çevresinde otopark kararı | m.21/12 |
| Otopark | Ulaşım planı, trafik yoğunluğu ve bölgenin durumu dikkate alınır | m.11/6 |

**Dikkat:** 3,00 / 7,00 / 10,00 m kuralı "İmar planı değişiklikleri" maddesindedir (m.26). Metni "İmar planlarındaki gelişme
alanlarında …" diye başlar. Yeni yapılan planda da ölçüt olarak kullanılması benim önerimdir; hangi planı bağladığı idareyle
doğrulanmalıdır.

**MPYY'de olmayanlar:** yol kademelerine göre genişlik tablosu, bisiklet yolu genişliği (3.2'deki yönetmelikte var), en küçük kurp
yarıçapı, kavşak açısı, kavşak aralığı, en uzun ada boyu, kaldırım genişliği, en büyük boyuna eğim. Bunlar için program "MPYY"
dememelidir.

### 3.2 MPYY dışındaki yol kuralları

| Konu | Değer | Dayanak |
|---|---|---|
| Devlet ve il yolu kenarında yapı yaklaşma (karayolu sınır çizgisinden) | Yer üstü akaryakıt, sıvılaştırılmış gaz ve tehlikeli madde depoları en az 50 m; ticari, eğitim, sağlık, dinî, kültürel ve benzeri binalar en az 25 m; mesken, büfe ve ikinci derece yapılar en az 5 m. Yönetmelikten önce onaylı 1/1.000 planların hükümleri saklıdır | Karayolları Kenarında Yapılacak ve Açılacak Tesisler Hakkında Yönetmelik m.41 [K12] |
| Planda kat adedi yazılmamış **eski** planlarda yol genişliğine göre kat | ≤7 m: 2; ≤10: 3; ≤12: 4; ≤15: 5; ≤20: 6; ≤25: 8; ≤35: 10; ≤50: 14; >50: 18 kat | PAİY m.9/1-a [K10]; yalnız 01.10.2017'den önceki planlarda |

**Bisiklet yolu (Bisiklet Yolları Yönetmeliği, RG 12.12.2019/30976 [K15]).** MPYY genişlik vermez, bu yönetmelik verir ve imar
planını doğrudan bağlar:

| Kural | Değer | Dayanak [K15] |
|---|---|---|
| Plansız alanda yapılan **yeni** imar planı | Ayrılmış bisiklet yolu ve bisiklet park istasyonu içermek zorundadır | m.4/5 |
| Planlı alanda | Ayrılmış bisiklet yolu için uygulama imar planı değişikliği gerekir (paylaşımlı yol, şerit ve parkur hariç) | m.4/5 |
| Gösterim | Bisiklet yolları ve park istasyonları uygulama imar planında gösterilir | m.4/4 |
| Yeri | Taşıt yolu ile kaldırım arasında olması esastır; tek yönlü yol taşıt yolunun sağında | m.4/7 |
| Planda gösterilen genişlik | Asgari bisiklet yolu genişliği + emniyet mesafesi toplamından az olamaz | m.4/8 |
| Tek yönlü ayrılmış yol ve bisiklet şeridi | En az 130 cm (90 cm şerit + iki yanda 20 cm çizgi) | Ek-1 Şekil-1 … 7 |
| Çift yönlü kesit | 230 cm; yalnız kırsal bisiklet bandı için çizilmiştir. Şehir içi çift yönlü ayrılmış yolun kendi kesiti ekte yok | Ek-1 Şekil-10 |
| Emniyet mesafesi, 50 km/sa yolda | Aynı seviyede 75 cm (refüjle 60 cm); kaldırım seviyesinde 60 cm; yol boyu parklanma varsa 100 cm | m.7/2; Ek-1 Şekil-2, 3 |
| Emniyet mesafesi, 70 km/sa yolda | 120 cm; refüj ya da yeşil bantla 100 cm; kaldırım seviyesinde 100 cm | m.7/3; Ek-1 Şekil-4, 5 |
| Emniyet mesafesi, 70 km/sa üstünde | 175 cm; refüj ya da yeşil bantla 150 cm; kaldırım seviyesinde 150 cm | m.7/4; Ek-1 Şekil-6, 7 |
| Boyuna eğim | %5'i geçmemesi esastır. Arazi zorlarsa: %5–6 için 240 m, %7 için 120 m, %8 için 90 m, %9 için 60 m, %10 için 30 m uzunluğa kadar | m.13/1; Ek-3 Tablo-2 |
| Yalnız bisiklet köprüsü ve tüneli | Tek yön 250 cm, çift yön 400 cm | m.12/4; Ek-1 Şekil-12, 13 |

Planda ayrılacak en az genişlik **(HESAP, m.4/8'den)**: tek yönlü ayrılmış yol için 50 km/sa'lık yolda 1,90 m (kaldırım seviyesi ya da
refüj) ile 2,05 m; 70 km/sa'te 2,30–2,50 m; 70 km/sa üstünde 2,80–3,05 m. Yönetmeliğin sonradan değiştiğine dair bir kayıt aramada
bulunmadı; birleştirilmiş metni ayrıca okunmadı.

Demiryolu kenarı yapı yaklaşma mesafesi için metre veren bir mevzuat bulunmadı: **DOĞRULANAMADI**. MPYY yalnız
"Demiryolları Koruma Kuşağı" gösterimini verir (EK-1d, EK-1e [K2]); genişliğini vermez.

---

## 4. Yürüme mesafeleri (m.12) [K1]

| Donatı | Takriben mesafe | Fıkra |
|---|---|---|
| Çocuk bahçesi, oyun alanı, açık semt spor alanı, aile sağlık merkezi, kreş, anaokulu, ilkokul | 500 m | m.12/2 |
| Ortaokul | 1.000 m | m.12/2 |
| Lise | 2.500 m | m.12/2 |
| Küçük cami | 250 m | m.12/3 |
| Orta (semt) cami | 400 m | m.12/3 |
| Mescit (yerleşik ya da hareketli nüfusa göre) | 150 m | m.12/3 |

- **Nasıl hesaplanır:** metin "yaya olarak ulaşılması gereken hizmet etki alanı" der (m.12/2, 12/3). Kuş uçuşu mu, yol ağı mı
  olduğunu söylemez. Topoğrafya, yapılaşma, yoğunluk, mevcut doku ve doğal ile yapay eşikler dikkate alınır (m.12/1).
- **Artırılabildiği haller (m.12/4):** brüt yoğunluğu 100 kişi/ha ve daha az olan yerleşim; dağınık kırsal yerleşme; yerleşik
  alanda uygun alan bulunamaması; ulaşımı zorlaştıran doğal ya da yapay eşik.
- **Park** 12. maddenin listesinde yoktur; büyük cami için de mesafe verilmez.
- Tasarım sonucu: erişim analizi yol ağı üzerinden ve kuş uçuşu olarak ikisini de göstermeli, "takriben" olduğu için eşiği biraz
  aşan parseli hata değil uyarı saymalıdır.

---

## 5. EK-2: asgari sosyal ve teknik altyapı standartları

**Tablonun resmî adı:** "Farklı Nüfus Gruplarında Asgari Sosyal ve Teknik Altyapı Alanlarına İlişkin Standartlar ve Asgari Alan
Büyüklükleri Tablosu". **Yürürlükteki hâli: Değişik RG-17/5/2017-30069.** 2022, 2023, 2024 ve 2026 değişiklikleri EK-2'ye
dokunmadı [K1], [K4].

**Doğrulama:** iki ayrı resmî kopya karşılaştırıldı; mevzuat.gov.tr'nin ek dosyası [K2] ve 17.05.2017 tarihli Resmî Gazete'nin
taranmış eki [K3]. Bütün hücreler ve 13 açıklama aynıdır. Aşağıdaki tablo hücre hücre ek dosyasından üretildi.

| Altyapı | 0–75.000 m²/kişi | 0–75.000 asgari birim alan (m²) | 75.001–150.000 m²/kişi | 75.001–150.000 asgari birim alan (m²) | 150.001–500.000 m²/kişi | 150.001–500.000 asgari birim alan (m²) | 501.000+ m²/kişi | 501.000+ asgari birim alan (m²) |
|---|---|---|---|---|---|---|---|---|
| **Eğitim:** anaokulu | 0,5 | 1.500–3.000 | 0,5 | 1.500–3.000 | 0,6 | 1.500–3.000 | 0,6 | 2.000–4.000 |
| İlkokul | 2 | 5.000–8.000 | 2 | 5.000–8.000 | 2 | 5.000–8.000 | 2 | 5.000–8.000 |
| Ortaokul | 2 | 6.000–10.000 | 2 | 6.000–10.000 | 2 | 6.000–10.000 | 2 | 6.000–10.000 |
| Gündüzlü lise | 2 (ortak) | 6.000–10.000 | 2 (ortak) | 6.000–10.000 | 2 (ortak) | 6.000–10.000 | 2 (ortak) | 6.000–10.000 |
| Yatılı lise | ″ | 10.000–15.000 | ″ | 10.000–15.000 | ″ | 10.000–15.000 | ″ | 10.000–15.000 |
| Endüstri meslek lisesi, çok programlı lise | ″ | 10.000–25.000 | ″ | 10.000–25.000 | ″ | 10.000–25.000 | ″ | 10.000–25.000 |
| Özel eğitim, rehabilitasyon ve rehberlik merkezleri | ″ | 2.000–4.000 | ″ | 2.000–4.000 | ″ | 2.000–4.000 | ″ | 2.000–4.000 |
| Halk eğitim merkezi, olgunlaşma enstitüsü | ″ | 3.000–5.000 | ″ | 3.000–5.000 | ″ | 3.000–5.000 | ″ | 3.000–5.000 |
| **Açık ve yeşil alan, ilçe sınırları dahilinde:** çocuk bahçesi, park, meydan, semt spor alanı, botanik parkı, mesire yeri, rekreasyon (toplam) | 10 | — | 10 | — | 10 | — | 10 | — |
| **Açık ve yeşil alan, il sınırları bütününde:** hayvanat bahçesi, kent ormanı, ağaçlandırılacak alan, fuar-panayır-festival alanı, hipodrom (toplam) | 5 | — | 5 | — | 5 | — | 5 | — |
| **Sağlık:** aile sağlık merkezi | 1,5 (ortak) | 750–2.000 | 1,5 (ortak) | 750–2.000 | 1,5 (ortak) | 750–2.000 | 1,6 (ortak) | 750–2.000 |
| Basamak sağlık tesisleri | ″ | 3.000 | ″ | 3.000 | ″ | 3.000 | ″ | 3.000 |
| Ağız ve diş sağlığı merkezi | ″ | ünit başına 110 | ″ | ünit başına 110 | ″ | ünit başına 110 | ″ | ünit başına 110 |
| Doğum ve çocuk bakım evi; devlet hastanesi; ihtisas, eğitim ve araştırma hastanesi; fizik tedavi ve rehabilitasyon hastanesi | ″ | yatak başına 130 | ″ | yatak başına 130 | ″ | yatak başına 130 | ″ | yatak başına 130 |
| Sağlık kampüsü | ″ | yatak başına 220 | ″ | yatak başına 220 | ″ | yatak başına 220 | ″ | yatak başına 220 |
| **Sosyal ve kültürel tesisler** | 0,75 | — | 1 | — | 1,25 | — | 1,5 | — |
| **İbadet yeri:** küçük | 0,5 (ortak) | 1.000 | 0,5 (ortak) | 1.000 | 0,75 (ortak) | 1.000 | 0,75 (ortak) | 1.000 |
| Orta | ″ | 2.500 | ″ | 2.500 | ″ | 2.500 | ″ | 2.500 |
| Büyük ibadet yeri ve külliyesi | ″ | 10.000 | ″ | 10.000 | ″ | 15.000 | ″ | 15.000 |
| **Teknik altyapı** (yol ve otopark hariç) | 1 | — | 1,25 | — | 1,5 | — | 2 | — |

"(ortak)": değer, altındaki ″ işaretli satırlarla birlikte tek birleşik hücredir. "—": tabloda değer yok. Yatak ve ünit başına değerler m²dir.

Okuma notları:

- **Lise satırı tek değerdir.** 2 m²/kişi; gündüzlü lise, yatılı lise, meslek lisesi, özel eğitim ve halk eğitim satırlarının
  ortak değeridir (birleşik hücre). Ayrı ayrı 2 m² değildir.
- **Sağlık satırı tek değerdir.** 1,5 (501.000+ için 1,6) m²/kişi bütün sağlık tesislerinin ortak değeridir.
- **Açık ve yeşil alanda asgari birim alan yoktur.** Tablo çocuk bahçesi ya da park için en küçük alan vermez.
- **Sosyal-kültürel tesis ve teknik altyapıda da asgari birim alan yoktur.** Teknik altyapının büyüklüğünü ilgili idare belirler
  (Açıklama 12).
- **Üst sınırda boşluk:** üçüncü grup 500.000'de biter, dördüncü 501.000'de başlar. 500.001–500.999 için tablo bir şey söylemez;
  Resmî Gazete'nin taramasında da böyledir. Program bu aralıkta 501.000+ grubunu önerip uyarı vermelidir (benim önerim).

Kişi başına toplamlar **(HESAP)**:

| Toplam | 0–75.000 | 75.001–150.000 | 150.001–500.000 | 501.000+ |
|---|---|---|---|---|
| Eğitim (anaokulu + ilkokul + ortaokul + lise grubu) | 6,5 | 6,5 | 6,6 | 6,6 |
| Bütün satırlar, il bütünündeki 5 m² hariç | 20,25 | 20,75 | 21,60 | 22,45 |
| Bütün satırlar, il bütünündeki 5 m² dâhil | 25,25 | 25,75 | 26,60 | 27,45 |

### 5.1 EK-2'nin 13 açıklaması (metniyle) [K2]

1. Standartlara ilişkin alan hesabında; öncelikle varsa üst kademe mekansal planlarda belirlenen ilçe projeksiyon nüfusunun yer aldığı veya kent bütününe yönelik nazım imar planında belirlenen ilçe projeksiyon nüfusunun bulunduğu nüfus grubundaki standartlara uyulur.
2. Büyükşehir belediye sınırları içerisinde yerleşme bütünlüğü gösteren, komşu ilçe belediyeleri ile bütünleşen ilçe belediyelerinde altyapı alanları bir bütün olarak hesaplanabilir.
3. Lise, Anadolu Lisesi, Ticaret Lisesi, Kız Meslek Lisesi, İmam Hatip Lisesi gündüzlü liseler kapsamındadır
4. Fen Lisesi, Anadolu Öğretmen Lisesi, Sosyal Bilimler Lisesi, Otelcilik ve Turizm Meslek Lisesi Güzel Sanatlar Lisesi ve Spor Lisesi yatılı liseler kapsamındadır.
5. İş Uygulama Okulu, Mesleki Eğitim ve Rehberlik ve Araştırma Merkezleri özel eğitim, rehabilitasyon ve rehberlik merkezleri kapsamındadır.
6. Aile Sağlık Merkezi 1. Basamak Sağlık Tesisi olarak değerlendirilecektir.
7. Toplum Sağlığı Merkezi, Acil Sağlık Merkezi,112 Acil Sağlık Merkezi ve İstasyonları Basamak Sağlık Tesisleri içinde yer alır.
8. İmar planlarında ayrılmış bulunan ve kamu niteliği taşıyan Kreş + Anaokulu, İlköğretim, Ortaöğretim, Sağlık Tesisi, Kültürel Tesis, Sosyal Tesis Alanları; imar planı değişikliği yapılmak suretiyle bu kullanımların başına "ÖZEL" ibaresi getirilmek, kamu ve özel altyapı oranları ilgili yatırımcı Bakanlık veya kamu kuruluşunca belirlenmek kaydıyla, bu tabloda belirtilen kişi başına asgari standart değerinin içinde yer alır.
9. İlçe sınırları dahilinde; komşuluk, mahalle, semt ölçeğinde veya kent bütünü ile yerleşme alanlarında açık ve yeşil alan standartları; çocuk bahçesi, oyun alanı, park, meydan, semt spor alanı, botanik parkı, mesire yeri ve rekreasyon için 10 m²/kişi olarak uygulanacak olup, bu standardın uygulanmasında kamuya ait; düzenleme ortaklık payına tabi çocuk bahçesi, oyun alanı, park, meydan ve semt spor alanları oranı toplamı %75'in altına düşürülemez.
10. İl bütününde olmak üzere; açık ve yeşil alanlar standardına hayvanat bahçesi, kent ormanı, ağaçlandırılacak alan, fuar-panayır-festival alanı ve hipodrom alanı için 5 m²/kişi ilave edilmek suretiyle açık ve yeşil alanlar standardı toplam 15 m²/kişi olarak hesap edilerek uygulanır. İmar planı değişikliklerinde bu kullanımların kaldırılması halinde eşdeğerlik aranmaz, ancak bu kullanımlar, aynı açık ve yeşil alanlar donatı grubu içindeki diğer kullanımlara dönüştürülebilir.
11. 6306 sayılı Afet Riski Altındaki Alanların Dönüştürülmesi Hakkında Kanun uyarınca yapılacak planlarda, plan kararı ile tayin edilen standartlar ve gösterimler, planda veya ilgili yönetmeliğinde tayin edilmemiş ise gerekli görülmesi halinde bu standartlar uygulanır.
12. Teknik altyapı alanlarının büyüklükleri ilgili idarelerce belirlenecektir.
13. Sosyal ve teknik altyapı alanları; ilgili Bakanlıkların yönetmelik, yönerge, genelge, tebliğ gibi düzenlemelerinde belirlenen asgari alan büyüklükleri dikkate alınmak kaydı ile bu Yönetmelikteki standartlarda belirlenen asgari alan büyüklüklerine tabi olmaksızın imar planlarında belirlenebilir.

### 5.2 EK-2'nin uygulanışı

| Kural | Dayanak |
|---|---|
| Plan yapımında ve değişikliğinde bu asgari standart ve büyüklüklere uyulur | m.11/1 [K1] |
| Çevre düzeni planı kentsel asgari standart belirleyebilir | m.11/2 [K1] |
| Yerleşik alanda eğitim, sağlık ve ibadet için asgari **büyüklük** sağlanamıyorsa, kurumun teklifi ya da görüşüyle plan belirler (kişi başına değer değişmez) | m.11/3 [K1] |
| Sit alanında standartlar koruma amaçlı imar planıyla belirlenir | m.11/4 [K1] |
| Yazlık, dönemlik konut alanında nüfus sürekli yerleşecekmiş gibi hesaplanır | m.11/5 [K1] |
| Nüfus grubu, **plan alanının değil ilçenin projeksiyon nüfusuna** göre seçilir | EK-2 Açıklama 1 [K2] |
| Özel kreş, okul, sağlık, kültürel ve sosyal tesis kişi başına standardın içinde sayılır (oranı kurum belirler) | EK-2 Açıklama 8 [K2] |

---

## 6. Nüfus ve yoğunluk

**MPYY nüfusun nasıl hesaplanacağına dair formül vermez.** Kişi başına inşaat alanı, aile büyüklüğü, konut başına m² ya da
emsal–nüfus dönüşümü MPYY'de, EK-1'de ve EK-2'de yoktur. Var olan hükümler:

| Hüküm | Dayanak |
|---|---|
| NİP, bölgelerin gelecekteki nüfus yoğunluklarını gösterir | m.4/1-i [K1] |
| Nüfus analizi ve projeksiyonu yapılabilir (araştırma aşaması) | m.8/8 [K1] |
| NİP için demografik yapı verisi toplanır | m.23/6-k [K1] |
| UİP için mevcut nüfus yoğunluğu ve dağılımı verisi toplanır | m.24/10-e [K1] |
| **Net nüfus yoğunluğu:** "net yapı alanı"ndaki hektar başına kişi | EK-1d notları [K2] |
| **Brüt nüfus yoğunluğu:** yeşil alan, sosyal ve teknik altyapı ve iç yolları da içeren "brüt yapı alanı"ndaki hektar başına kişi | EK-1ç notları [K2] |
| Dönemlik konutta nüfus sürekli sayılır | m.11/5 [K1] |
| Standart grubu ilçe projeksiyon nüfusundan seçilir | EK-2 Açıklama 1 [K2] |

NİP'in brüt yoğunluk sınıfları (EK-1ç, EK-1e [K2]):

| Konut | Yoğunluk | Brüt yoğunluk | RGB | Tarama (NİP) |
|---|---|---|---|---|
| Mevcut | Çok yüksek | 601 ki̇şi̇/ha üstünde | 140/84/26 | 0,2 mm; 2 mm aralıklı dikey tarama |
| Mevcut | Yüksek | 301-600 ki̇şi̇/ha | 181/127/0 | 0,2 mm; 3 mm aralıklı dikey tarama |
| Mevcut | Orta | 151-300 ki̇şi̇/ha | 227/186/69 | 0,2 mm; 4 mm aralıklı dikey tarama |
| Mevcut | Düşük | 51-150 ki̇şi̇/ha | 255/211/127 | 0,2 mm; 5 mm aralıklı dikey tarama |
| Mevcut | Seyrek | 50 ki̇şi̇/ha altinda | 255/223/179 | 0,2 mm; 6 mm aralıklı dikey tarama |
| Geli̇şme | Çok yüksek | 401 ki̇şi̇/ha üstünde | 242/210/0 | 0,2 mm; 2 mm aralıklı yatay tarama |
| Geli̇şme | Yüksek | 251-400 ki̇şi̇/ha | 255/238/69 | 0,2 mm; 3 mm aralıklı yatay tarama |
| Geli̇şme | Orta | 121-250 ki̇şi̇/ha | 255/250/112 | 0,2 mm; 4 mm aralıklı yatay tarama |
| Geli̇şme | Düşük | 51-120 ki̇şi̇/ha | 255/254/168 | 0,2 mm; 5 mm aralıklı yatay tarama |
| Geli̇şme | Seyrek | 50 ki̇şi̇/ha altinda | 255/255/209 | 0,2 mm; 6 mm aralıklı yatay tarama |

**Tasarım sonucu:** program nüfusu hesaplayabilir, ama kişi başına inşaat alanını, emsal dışı payı ve konut oranını **kullanıcıya
sormalı**, öntanımlıyı "kabul" diye göstermeli, raporda kabulü yazmalıdır. Tek mevzuat öntanımlısı m.21/10'dur: karma
kullanımda oran yazılmamışsa konut en fazla %30.

---

## 7. Plan değişikliği (m.26 ve İmar Kanunu ek 8) 

### 7.1 MPYY m.26 [K1]

| Konu | Kural | Fıkra |
|---|---|---|
| Genel | Plan ana kararını, sürekliliği, bütünlüğü ve donatı dengesini bozmaz; kamu yararı, teknik ve nesnel gerekçe | 26/1 |
| Standart | Yürürlükteki planın donatı standardını düşüren değişiklik yapılamaz | 26/2 |
| Donatının kaldırılması, küçültülmesi | Zorunluluk şartı; yatırımcı kurumun görüşü; **aynı hizmet etki alanında eşdeğer alan** (yüzölçümü ve konum korunur). Yol hariç | 26/3-a, b |
| Donatının yerinin değişmesi | Aynı uygulama etabı ya da bölgesinde kalır; yaya erişim mesafesi dikkate alınır; yeni alan tesise elverişli olmalıdır | 26/3-b |
| Kaldırılan yol | DOP'tan elde edilen alanların toplamının altına düşmeden park, çocuk bahçesi, meydan gibi alana aktarılabilir | 26/3-c |
| DOP alanının kamu ortaklık payına (KOP) dönüşmesi | Aynı etki alanında eşdeğer DOP alanı ayrılır | 26/3-c |
| Kat ya da yükseklik artışı | Siluet, doku, güneş ve yönlenme olumsuz etkilenmez | 26/4 |
| Nüfus artışı (emsal, kat, ifraz şartı değişince) | Artan nüfusun gerektirdiği donatı, standartlara uygun olarak, değişiklik alanına hizmet edecek biçimde ayrılır | 26/5-a |
| Kat artışı | **K = [(Y1 + Y2) / 2] + 7,00 m**; K karşılıklı bina cepheleri arasındaki asgari uzaklık, Y1 ve Y2 yolun iki yanındaki yapı yükseklikleri (m). Nüfus artışından bağımsız, bütün yollarda | 26/5-b |
| Parsel birleştirme ve yapı düzeni değişikliğiyle gelen kat artışı | Aynı formül | 26/5-c |
| Yol daraltma, genişletme, güzergâh | 3.1'deki kurallar | 26/6 |
| Yoğunluk artışı ya da ulaşımı etkileyen değişiklik | Kentsel teknik altyapı etki değerlendirmesi raporu | 26/7 |
| Rapor | Gerekçeyi ve gereklilik analizini anlatan plan raporu zorunlu | 9/4 |

**Ek donatı hesabı (HESAP):** MPYY formül yazmaz. m.26/5-a ile EK-2'den çıkan işlem şudur: *artan nüfus × EK-2'nin ilgili nüfus
grubundaki m²/kişi değeri*, her satır için ayrı. Örnek: 1.000 kişi artış, 0–75.000 grubu → 10.000 m² açık ve yeşil alan (en az
7.500 m²'si Açıklama 9'daki DOP'a tabi alanlar), 6.500 m² eğitim, 1.500 m² sağlık, 750 m² sosyal-kültürel, 500 m² ibadet,
1.000 m² teknik altyapı. Çıkan alan tesisin asgari birim alanından küçükse ne yapılacağını yönetmelik söylemez.

### 7.2 İmar Kanunu ek madde 8 (MPYY'den üstün, 2020 ve 2024) [K9]

- Parsel bazında nüfusu, yapı yoğunluğunu, kat adedini ya da bina yüksekliğini artıran değişiklik **yapılamaz** (fonksiyon
  değişikliği hariç). Bir fonksiyon parsel bazında konuta dönüştürülemez.
- Ada bazında artış için ada **en az 1.000 m²** olmalıdır; gereken kültürel, sosyal ve teknik altyapı **adanın merkezine en
  fazla 500 m yarıçaplı alanda** karşılanır.
- Değişiklik teklifinde sosyal ve teknik altyapı etki değerlendirme raporu zorunludur.
- Değer artışının %90'ı değer artış payı olarak alınır.

---

## 8. Gösterimler (EK-1a … EK-1e) [K2]

### 8.1 Eklerin yapısı

| Ek | Konu | Yürürlükteki hâl |
|---|---|---|
| EK-1a | Ortak gösterimler (bütün kademeler) | Değişik RG-22/1/2026-33145 |
| EK-1b | Mekânsal strateji planı gösterimleri | 2014 |
| EK-1c | Çevre düzeni planı gösterimleri | 22.01.2026 |
| EK-1ç | Nazım imar planı gösterimleri | 22.01.2026 |
| EK-1d | Uygulama imar planı gösterimleri | 22.01.2026 |
| EK-1e | Detay kataloğu: 351 kayıt; her birinde sınıf, alt sınıf, simge, tarama, RGB, sınır tipi ve kademeye göre geometri | 22.01.2026 |

- Bakanlıkça ilan edilmeyen gösterim planda kullanılamaz (m.10/3 [K1]). Programın gösterim kütüphanesi kapalı liste olmalıdır;
  kullanıcı yeni gösterim ekleyemez, yalnız Bakanlığın ilan ettiği seçilir.
- Simge boyu: ÇDP 5 mm, NİP 7 mm, UİP 10 mm (EK-1a notları). Oran ve okunabilirlik korunursa ölçeklenebilir.

### 8.2 Yapı düzeni gösterimi (EK-1d, EK-1e)

Yapılaşma koşulları bir **daire** içinde yazılır (çapı 18 mm, çizgisi 0,4 mm, yazı 5 mm). Eklerde çarpı biçiminde bir gösterim
yoktur; uygulamada görülen çarpı biçiminin resmî karşılığı bulunmadı.

| Öğe | Resmî yazılış | Yer |
|---|---|---|
| Ayrık düzen | `A-n` (n: kat adedi) | Dairenin ortası, sol: düzen, sağ: kat |
| Bitişik düzen | `B-n` | Aynı |
| Blok düzen | `BL-n` | Aynı |
| Ön bahçe mesafesi | `n` | Dairenin üstü |
| Yan bahçe mesafesi | `n` | Dairenin altı |
| TAKS | Sayı | Daire içindeki yatay çizginin üstü |
| KAKS / emsal | Sayı | Yatay çizginin altı |
| Emsal (tek başına) | `E = …` | Yazı 5 mm |
| Bina yüksekliği | `Yençok = … m` | "Y" 7 mm, "ençok" 4 mm |

- **Arka bahçe için gösterim yoktur.** PlanGML'de de alanı yoktur (9.3). Arka bahçe ancak yapı yaklaşma sınırı çizilerek ya da plan
  notuyla verilir; verilmezse PAİY m.23 geçer (2.2).
- "Serbest" ve "ikiz" düzenin EK-1d'de simgesi yoktur; PlanGML'in kod listesinde vardır (`Serbest`, `Ikiz`).

### 8.3 Yollar (EK-1d, EK-1e)

- UİP'te yol **gerçek genişliğiyle** çizilir. NİP'te sınıfına göre çizilir (otoyol, 1. derece, 2. derece).
- **Yol genişliği simgesi:** yolun üstünde daire; içinde metre tam sayı, ondalığı üstte ve altı çizili (10 ⁰⁰ gibi).
- Cephe çizgisi kalınlığı (UİP, siyah): otoyol 2,5 mm; bölünmüş taşıt yolu 1,6 mm; taşıt yolu 1 mm; yaya yolu 0,4 mm. Kaldırım
  255/0/0 ve refüj 99/186/82, 0,3 mm. NİP'te cephe çizgisi 0,8 mm.
- Bisiklet yolu: yola dik 0,3 mm çizgiler, 3 mm aralıkla.

### 8.4 Sınırlar ve çizgiler

Tablo EK-1e'nin kayıtlarından üretildi; "UİP çizgisi" ve "NİP çizgisi" sütunları kataloğun sözleridir.

| Resmî ad | Çizgi RGB | UİP çizgisi | NİP çizgisi |
|---|---|---|---|
| ÜLKE SINIRI | 0/0/0 | 1.2 mm / 1 cm çizgi, 0.5 cm dik çizgi, 3 mm çaplı daire | 1.2 mm / 1 cm çizgi, 0.5 cm dik çizgi, 3 mm çaplı daire |
| İL SINIRI | 0/0/0 | 1 mm / 1 cm çizgi, 1 mm ara, 1 mm çapında nokta | 1 mm / 1 cm çizgi, 1 mm ara, 1 mm çapında nokta |
| İLÇE SINIRI | 0/0/0 | 0.8 mm; 1 cm çizgi, 2 mm ara, 1 mm çapında 2 nokta | 0.8 mm; 1 cm çizgi, 2 mm ara, 1 mm çapında 2 nokta |
| BELEDİYE SINIRI | 0/0/0 | 0.8 mm; 2 mm çapında nokta, 1 cm çizgi, 2 mm çapında nokta, 2 adet 1 mm aralı, 1 mm çaplı nokta, 1 mm ara | 0.8 mm; 2 mm çapında nokta, 1 cm çizgi, 2 mm çapında nokta, 2 adet 1 mm aralı, 1 mm çaplı nokta, 1 mm ara |
| MÜCAVİR ALAN SINIRI | 0/0/0 | 0.8 mm; 2 mm çapında nokta, 1 cm çizgi, 2 mm çapında nokta, 3 adet 1 mm aralı, 1 mm çaplı nokta, 1 mm ara | 0.8 mm; 2 mm çapında nokta, 1 cm çizgi, 2 mm çapında nokta, 3 adet 1 mm aralı, 1 mm çaplı nokta, 1 mm ara |
| KÖY SINIRI | 0/0/0 | 0.7 mm / 1 cm çizgi, 2 mm ara 1 mm çapında 3 nokta | 0.7mm / 1 cm çizgi, 2 mm ara 1 mm çapında 3 nokta |
| MAHALLE SINIRI | 0/0/0 | 0.7 mm; 1 cm çizgi, 2 mm ara, 4 adet 1 mm aralı, 1 mm çaplı nokta | — |
| PLAN ONAMA SINIRI | 0/92/230 | 0.3 mm / 5 mm çapında 2.5 mm ara ile içi boş daire | 0.3 mm / 4 mm çapında 2.5 mm ara ile içi boş daire |
| PLAN DEĞİŞİKLİĞİ ONAMA SINIRI | 0/0/0 | 0.6 mm / 1 cm çizgi, 1 mm ara, 0.6 mm çapında nokta | 0.6 mm / 1 cm çizgi, 1 mm ara, 0.6 mm çapında nokta |
| ETAPLAMA SINIRI | 0/92/230 | 0.3 mm 5 mm çapında 2.5 mm ara ile 1 dolu 1 boş daire | 0.3 mm / 4 mm çapında 2.5 mm ara ile 1 dolu 1 boş daire |
| KENTSEL TASARIM PROJESİ SINIRI | 0/92/230 | 0.3 mm 5 mm çapında 2.5 mm ara ile 1 dolu 1 boş daire | — |
| KIRSAL YERLEŞİK ALAN SINIRI | — | — | 0.3 mm / 4 mm çapında 2.5 mm ara ile 1 dolu 1 boş daire |
| ÖZEL PROJE ALANI SINIRI | 0/92/230 | 0.3 mm; 4mm çapında 2.5 mm ara ile içi dolu; daire, 2.5 mm çizgi | 0.3 mm; 4mm çapında 2.5 mm ara ile içi dolu; daire, 2.5 mm çizgi |
| SAHİL ŞERİDİ | 255/0/0 | 0.6 mm Tespit edilen koordinat noktaları arası düz çizgi koordinat noktalarına 2mm çapında dolu daire | 0.6 mm Tespit edilen koordinat noktaları arası düz çizgi koordinat noktalarına 2mm çapında dolu daire |
| KIYI KENAR ÇİZGİSİ | 255/0/0 | 0.6 mm Tespit edilen koordinat noktaları arası düz çizgi koordinat noktalarına 2mm çapında boş daire | 0.6 mm Tespit edilen koordinat noktaları arası düz çizgi koordinat noktalarına 2mm çapında boş daire |
| YAPI YAKLAŞMA SINIRI | 0/0/0 | 0.4 mm 10 mm uzunluk 2mm aralıklı kesik çizgi arası nokta. | — |
| KADEME HATTI | 0/0/0 | 0.5 mm / Düz çizgi | — |
| İFRAZ HATTI | 0/0/0 | 0.3 mm / 2mm çizgi 2 mm ara | — |
| KORUNAN CEPHE ÇİZGİSİ | — | Yol genişliğine göre / 2 mm çizgi, 2 mm ara | — |
| DÜZELTİLEN CEPHE ÇİZGİSİ | — | Yol genişliğine göre / 7 mm çizgi, 2 mm ara | — |
| ÖNERİLEN CEPHE ÇİZGİSİ | — | Yol genişliğine göre / Düz çizgi | — |
| KARAYOLLARI YOL KENARI KORUMA KUŞAĞI | 255/0/0 | 0.3 mm; 7mm düz çizgi aralıklı 3mm uzunluğunda çarpı; ** Uygun aralıklarla sınır üzerine YKK yazılacak | — |
| DEMİRYOLLARI KORUMA KUŞAĞI | 255/0/0 | 0.3 mm / 7mm düz çizgi aralıklı 3mm uzunluğunda çarpı; ** Uygun aralıklarla sınır üzerine DKK yazılacak | — |
| SAĞLIK KORUMA BANDI | 255/0/0 | 0.3 mm / 7mm düz çizgi aralıklı 3mm uzunluğunda çarpı; ** Uygun aralıklarla sınır üzerine SKB yazılacak | — |
| ENERJİ NAKİL HATTI KORUMA KUŞAĞI | 255/0/0 | 0.3 mm / 7mm düz çizgi aralıklı 3mm uzunluğunda çarpı; ** Uygun aralıklarla sınır üzerine ENH yazılacak | — |
| ERİŞME KONTROLLÜ KARAYOLU (OTOYOL) | — | ÇİZGİ KALINLIĞIı: Cephe Çizgisi 2.5 mm, Kaldırım ve Refüj çizgileri 0.3 mm GERÇEK ÖLÇÜLERİNDE ÇİZİLECEKTİR. (ÇİZİMLER GERÇEK YOL GENİŞLİKLERİNE GÖRE ÇİZİLMEMİŞTİR.) | ÇİZGİ KALINLIĞIı: Cephe Çizgisi 0.8 mm, Kaldırım ve Refüj çizgileri 0.3 mm GERÇEK ÖLÇÜLERİNDE ÇİZİLECEKTİR. (ÇİZİMLER GERÇEK YOL GENİŞLİKLERİNE GÖRE ÇİZİLMEMİŞTİR.) |
| BİRİNCİ DERECE YOL | — | — | ÇİZGİ KALINLIĞIı: Cephe Çizgisi 0.8 mm, Kaldırım ve Refüj çizgileri 0.3 mm GERÇEK ÖLÇÜLERİNDE ÇİZİLECEKTİR. (ÇİZİMLER GERÇEK ÖLÇÜLERİ İLE ÇİZİLMEMİŞTİR.) |
| İKİNCİ DERECE YOL | — | — | ÇİZGİ KALINLIĞIı: Cephe Çizgisi 0.8 mm, Kaldırım çizgiSi 0.3 mm GERÇEK ÖLÇÜLERİNDE ÇİZİLECEKTİR. (ÇİZİMLER GERÇEK ÖLÇÜLERİ İLE ÇİZİLMEMİŞTİR.) |
| BÖLÜNMÜŞ TAŞIT YOLU | CEPHE ÇİZGİSİ 0/0/0 / KALDIRIM 255/0/0 / REFÜJ 99/186/82 | ÇİZGİ KALINLIĞIı: Cephe çizgisi 1.6 mm, Kaldırım ve Refüj çizgileri 0.3 mm (Çizimler gerçek yol genişliklerine göre çizilmemiştir.) | — |
| TAŞIT YOLU | CEPHE ÇİZGİSİ 0/0/0 / KALDIRIM 255/0/0 | ÇİZGİ KALINLIĞIı: Cephe çizgisi 1 mm, Kaldırım ve Refüj çizgileri 0.3 mm (Çizimler gerçek ölçüleri ile çizilmemiştir.) | — |
| BİSİKLET YOLU | 0/0/0 | 0.3 mm 3 mm aralıklı paralel düz çizgiler ile yola dik olacak şekilde tarama (Yol Çizimi Gerçek Ölçüleri İle Çizilmemiştir.) | — |
| TÜNEL | — | Gerçek ölçüleri ile çizilir. | Gerçek ölçüleri ile çizilir. |
| YAYA YOLU VE BÖLGESİ | 0/0/0 | ÇİZGİ KALINLIĞIı: Cephe Çizgisi 0.4 mm (Çizimler Gerçek Ölçüleri İle Çizilmemiştir.) | — |
| KÖPRÜ | 0/0/0 | Gerçek ölçüleri ile çizilir. | — |
| YAYA ÜST GEÇİDİ | 0/0/0 | Gerçek ölçüleri ile çizilir. | — |
| YAYA ALT GEÇİDİ | 0/0/0 | Gerçek ölçüleri ile çizilir. Yeraltındaki izleri 2mm çizgi, 1mm ara bırakılarak çizilir. | — |
| ENERJİ NAKİL HATTI | — | 0.4 mm / 10 mm aralıklı 30 ˚ açılı şekildeki obje | 0.4 mm / 20 mm aralıklı 30 ˚ açılı şekildeki obje |

- **Ada ve parsel numarası** için EK-1'de gösterim yoktur. Ada, kullanım alanı ve cephe çizgisiyle belli olur; kadastro altlığı
  halihazırla gelir. Kadastro çizgisinin biçimi harita üretim yönetmeliğindedir: parsel sınırı 0,3 mm siyah (BÖHHBÜY m.78/1-ı
  [K11]).

### 8.5 Uygulama imar planının alan kullanımları

EK-1e'de UİP gösterimi olan alan kullanımları; ad, simge, renk ve tarama katalogdan üretildi. "PlanGML" sütunu benim
eşleştirmemdir: kod değerlerinin şemada bulunduğu betikle denetlendi, ama eşleştirmenin kendisi resmî bir tablodan alınmadı.
Simge sütununda "resim" yazan satırın simgesi çizimdir (dosyaları `src\ek1e_media`, `src\ek1d_media`).

**Konut**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| YERLEŞİK KONUT ALANI | — | 140/84/26 | — | — | `Konut` / `YerlesikKonut` |
| GELİŞME KONUT ALANI | — | 255/250/38 | — | — | `Konut` / `GelismeKonut` |

**Kentsel çalışma**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| ORGANİZE SANAYİ BÖLGESİ HİZMET VE DESTEK ALANI (HDA) | OSBHDA | 224/190/230 | 0.2 mm; 2 mm ara ile karolaj | evet | `KentselCalisma` / `OSBHizmetDestekAlani` |
| İMALATHANE TESİS ALANI | — | 241/133/233 | 0.3 mm; 5 ve 10 mm ara ile 45 derece çapraz tarama | — | `KentselCalisma` / `ImalathaneTesisAlani` |
| TİCARET ALANI | T1 T2 T3 | 224/0/33 | 0.3 mm; 4 mm ara ile karolaj | evet | `KentselCalisma` / `TicaretAlani` |
| TİCARET-KONUT ALANI | TİCK | 227/186/69 | 0.3 mm; 4 mm ara ile karelaj | evet | `KentselCalisma` / `TicaretKonutAlani` |
| TİCARET-TURİZM ALANI | TİCT | 255/115/0 | 0.3 mm; 4 mm ara ile karelaj | evet | `KentselCalisma` / `TicaretTurizmAlani` |
| TİCARET-TURİZM-KONUT ALANI | TİCTK | 255/117/0 | 0.3 mm; 3 mm ara ile karelaj | evet | `KentselCalisma` / `TicaretTurizmKonutAlani` |
| TOPTAN TİCARET ALANI | TT | 224/0/33 | 0.3 mm; 4 mm ara ile karelaj | — | `KentselCalisma` / `ToptanTicaretAlani` |
| BELEDİYE HİZMET ALANI | BHA | 102/153/205 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `FonksiyonluCalisma` / `BelediyeHizmetAlani` |
| İDARİ HİZMET ALANI | İHA | 102/153/205 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | — | `KentselCalisma` / `IdariHizmetAlani` |
| RESMİ KURUM ALANI | resim | 102/153/205 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | — | `FonksiyonluCalisma` / `ResmiKurumAlani` |
| AKARYAKIT VE SERVİS İSTASYONU ALANI | resim | 255/56/0 | 0.3 mm; 3 mm ara ile karelaj | evet | `KentselCalisma` / `AkaryakitServisIstasyonu` |
| SANAYİ ALANI | — | 170/102/205 | 0.2 mm; 4 mm ara ile 45 derece çapraz tarama | evet | `KentselCalisma` / `SanayiAlani` |
| KÜÇÜK SANAYİ ALANI | resim | 170/102/205 | 0.2 mm; 7 mm aralıklı, 1 mm tarama çiftleri ile 45 derece çapraz tarama, 135 derece tek tarama, | evet | `KentselCalisma` / `KucukSanayiAlani` |
| DEPOLAMA ALANI | resim | 194/158/215 | 0.2 mm 1 mm tarama çiftleri ile 45 derece karelaj çiftler arası mesafe 5 mm | evet | `KentselCalisma` / `DepolamaAlani` |
| LOJİSTİK TESİS ALANI | resim | 194/158/215 | 0.2 mm 1 mm tarama çiftleri ile 45 derece karelaj çiftler arası mesafe 5 mm | evet | `KentselCalisma` / `LojistikTesisAlani` |
| TOPLU İŞYERLERİ | — | 224/0/33 | 0.2 mm 1 mm tarama çiftleri ile 45 derece karelaj çiftler arası mesafe 3 mm | evet | `FonksiyonluCalisma` / `TopluIsyeri` |
| PAZAR ALANI | resim | 224/0/33 | 0.3 mm; 6 mm ara ile 45 derece karelaj | evet | `KentselCalisma` / `PazarAlani` |
| TARIM VE HAYVANCILIK TESİS ALANI | — | 233/250/190 | 0.2 mm 1 mm tarama çiftleri ile karelaj çiftler arası mesafe 5 mm | evet | `KentselCalisma` / `TarimHayvancilikTesisAlani` |
| SU ÜRÜNLERİ ÜRETİM VE YETİŞTİRME TESİSİ | resim | — | — | evet | `KentselCalisma` / `SuUrunleriUretimYetistirmeTesisi` |
| ASKERİ ALAN | resim | 168/168/0 | 0.2 mm; 1 mm aralıklı dikey çift çizgiler, çift çizgiler arası 5 mm | evet | `KentselCalisma` / `AskeriAlan` |
| BETON SANTRALİ | BS | 170/102/205 | 0.3 mm; 6 mm ara ile 45 derece karelaj | evet | `KentselCalisma` / `BetonSantrali` |
| TUZLA ALANI | — | 184/242/248 | 0.4 mm; 5*5 mm ara ile karolaj merkezlerinde noktalama | evet | `KentselCalisma` / `TuzlaAlani` |

**Özel kanunla ilan edilen çalışma alanları**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| TEKNOLOJİ GELİŞTİRME BÖLGESİ | resim | 102/153/205 | 1.2 mm 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `IlanEdilenClsmaAlan` / `TeknolojiGelistirmeBolgesi` |
| SERBEST BÖLGE | resim | 102/153/205 | 1.2 mm 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `IlanEdilenClsmaAlan` / `SerbestBolge` |
| ORGANİZE SANAYİ BÖLGESİ | resim | 170/102/205 | 0.2 mm; 1 mm tarama çiftleri ile 45 derece çapraz tarama çiftler arası mesafe 5 mm | evet | `IlanEdilenClsmaAlan` / `Osb` |
| ENDÜSTRİ BÖLGESİ | resim | 170/102/205 | 0.2 mm; 1 mm tarama çiftleri ile 45 derece çapraz tarama çiftler arası mesafe 5 mm | evet | `IlanEdilenClsmaAlan` / `EndustriBolgesi` |
| ENDÜSTRİYEL GELİŞME BÖLGESİ | EGB | 232/190/255 | 0.2 mm; 1 mm tarama çiftleri ile 45 derece çapraz tarama çiftler arası mesafe 5 mm | evet | `KentselCalisma` / `EndustriyelGelismeBolgesi` |

**Turizm**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| (adsız kayıt; golf alanı) | resim | 161/194/114 | 0.3 mm / 6 mm çapında serbest noktalama 18 mm karolaj / merkezlerinde (şaşırtmalı sıra) (ölçeğine göre sembol) | evet | `TurizmAlani` / `GolfAlani` |
| PANSİYON ALANI | resim | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `PansiyonAlani` |
| APART OTEL ALANI | resim | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `ApartOtelAlani` |
| OTEL ALANI | OTEL | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `OtelAlani` |
| MOTEL ALANI | MOT | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `MotelAlani` |
| HOSTEL ALANI | HOS | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `HostelAlani` |
| TATİL KÖYÜ ALANI | TKA | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `TatilKoyuAlani` |
| SAĞLIK ODAKLI TATİL KÖYÜ | SOTK | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `SaglikOdakliTatilKoyu` |
| TERMAL TURİZM ALANI | TTA | 255/173/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `TermalTurizmAlani` |
| KAMPİNG ALANI | resim | 255/173/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `KampingAlani` |
| GÜNÜBİRLİK TESİS ALANI | resim | 255/173/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | evet | `TurizmAlani` / `GunubirlikTesisAlani` |
| KIŞ SPORLARI VE KAYAK TESİSİ ALANI | resim | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `KisSporlariKayakTesisAlani` |
| EKOTURİZM/KIRSAL TURİZM | ET/K | 255/115/0 | 0.3 mm; 6 mm çapında serbest noktalama 18 mm karolaj merkezlerinde (şaşırtmalı sıra) | — | `TurizmAlani` / `EkoTurizmKirsalTurizmTesisAlani` |

**Eğitim**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| ANAOKULU ALANI | ANA | 0/143/255 | 0.8 mm; 5 mm karolaj merkezlerinde noktalama | — | `EgitimTesisAlani` / `AnaokuluAlani` |
| İLKOKUL ALANI | İLK | 0/143/255 | 0.8 mm; 5 mm karolaj merkezlerinde noktalama | — | `EgitimTesisAlani` / `IlkokulAlani` |
| ORTAOKUL ALANI | ORTA | 0/143/255 | 0.8 mm; 5 mm karolaj merkezlerinde noktalama | — | `EgitimTesisAlani` / `OrtaokulAlani` |
| LİSE ALANI | LİSE | 0/143/255 | 0.8 mm; 5 mm karolaj merkezlerinde noktalama | — | `EgitimTesisAlani` / `LiseAlani` |
| ÖZEL EĞİTİM ALANI | Ö | 0/143/255 | 0.8 mm; 5 mm karolaj merkezlerinde noktalama | — | `EgitimTesisAlani` / `OzelEgitimAlani` |
| MESLEKİ VE TEKNİK ÖĞRETİM TESİSİ ALANI | MESLEK | 0/143/255 | 0.8 mm; 5 mm karolaj merkezlerinde noktalama | — | `EgitimTesisAlani` / `MeslekiTeknikOgretimTesisAlani` |
| YÜKSEK ÖĞRETİM ALANI | Ü | 0/143/255 | 0.8 mm; 10 mm karolaj merkezlerinde noktalama | evet | `EgitimTesisAlani` / `YuksekOgretimAlani` |
| HALK EĞİTİM MERKEZİ | HEM | 0/143/255 | 0.8 mm; 5 mm karolaj merkezlerinde noktalama | — | `EgitimTesisAlani` / `HalkEgitimMerkezi` |

**Sağlık**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| SAĞLIK TESİSİ ALANI | S | 0/169/230 | 0.8 mm; 7 mm karolaj merkezlerinde noktalama | — | `SaglikTesisAlani` / `SaglikTesisAlani` |
| ÖZEL SAĞLIK TESİSİ ALANI | ÖZEL | 0/169/230 | 0.8 mm; 7 mm karolaj merkezlerinde noktalama | — | `SaglikTesisAlani` / `OzelSaglikTesisiAlani` |
| HASTANE | HAST | 0/169/230 | 0.8 mm; 7 mm karolaj merkezlerinde noktalama | — | `SaglikTesisAlani` / `Hastane` |
| AİLE SAĞLIĞI MERKEZİ | ASM | 0/169/230 | 0.8 mm; 7 mm karolaj merkezlerinde noktalama | — | `SaglikTesisAlani` / `AileSagligiMerkezi` |

**Sosyal ve kültürel**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| SOSYAL TESİS ALANI | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | evet | `SosyalKulturelAlan` / `SosyalTesisAlani` |
| KÜLTÜREL TESİS ALANI | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | evet | `SosyalKulturelAlan` / `KulturelTesisAlani` |
| AÇIK SPOR TESİSİ ALANI | resim | 137/205/102 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `SosyalKulturelAlan` / `AcikSporTesisiAlani` |
| SEMT SPOR ALANI | — | 137/205/102 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | evet | `SosyalKulturelAlan` / `SemtSporAlani` |
| KAPALI SPOR TESİSİ ALAN | — | 137/205/102 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `SosyalKulturelAlan` / `KapaliSporTesisiAlani` |
| KREŞ, GÜNDÜZ BAKIMEVİ | KREŞ | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `SosyalKulturelAlan` / `KresGunduzBakimevi` |
| YURT ALANI | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `SosyalKulturelAlan` / `YurtAlani` |
| KONGRE VE SERGİ MERKEZİ ALANI | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `SosyalKulturelAlan` / `KongreSergiMerkeziAlani` |
| YAŞLI BAKIMEVİ ALANI | YBA | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `SosyalKulturelAlan` / `YasliBakimeviAlani` |
| ŞEFKAT EVLERİ ALANI | ŞEA | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `SosyalKulturelAlan` / `SefkatEvleriAlani` |
| CEMEVİ ALANI | CEMEVİ | 102/153/205 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | **yok** |
| SOKAK HAYVANLARI BARINAĞI ALANI | resim | 154/207/25 | 1.2 mm; 10 mm aralıklı karolaj merkezlerinde noktalama | evet | `SosyalKulturelAlan` / `SokakHayvanlariBarinagiAlani` |

**İbadet**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| CAMİ | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `IbadetAlani` / `Cami` |
| MESCİT | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `IbadetAlani` / `Mescit` |
| KİLİSE | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `IbadetAlani` / `Kilise` |
| ŞAPEL | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `IbadetAlani` / `Sapel` |
| SİNAGOG (HAVRA) | resim | 115/212/255 | 1.2 mm; 7 mm karolaj merkezlerinde noktalama | — | `IbadetAlani` / `SinagogHavra` |

**Açık ve yeşil alanlar**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| REKREAKTİF ALAN | resim | 36/186/34 | 0.4 mm; Serbest noktalama | evet | `AcikYesilAlan` / `RekreatifAlan` |
| PARK | PARK | 36/156/34 | 0.4 mm; Serbest noktalama | — | `AcikYesilAlan` / `Park` |
| ÇOCUK BAHÇESİ VE OYUN ALANI | resim | 36/156/34 | 0.4 mm; Serbest noktalama | — | `AcikYesilAlan` / `CocukBahcesiOyunAlani` |
| PASİF YEŞİL ALAN | — | 99/186/82 | 0.4 mm; Serbest noktalama | evet | `AcikYesilAlan` / `PasifYesilAlan` |
| MİLLET BAHÇESİ | MB | 36/156/34 | 0.3 mm Serbest noktalama | evet | `AcikYesilAlan` / `MilletBahcesi` |
| REKREASYON ALANI | resim | 36/156/34 | 0.4 mm; Serbest noktalama | evet | `AcikYesilAlan` / `RekreasyonAlani` |
| FUAR, PANAYIR VE FESTİVAL/GÖSTERİ ALANI | resim | 36/156/34 | 0.4 mm; Serbest noktalama | evet | `AcikYesilAlan` / `FuarPanayirFestivalAlani` |
| MESİRE YERİ | resim | 36/156/34 | 0.4 mm; Serbest noktalama | evet | `AcikYesilAlan` / `MesireYeri` |
| HAYVANAT BAHÇESİ | resim | 36/156/34 | 1,2 mm; 10 mm karolaj merkezlerinde noktalama | — | `AcikYesilAlan` / `HayvanatBahcesi` |
| HİPODROM | resim | 36/156/34 | 1,2 mm; 10 mm karolaj merkezlerinde noktalama | — | `AcikYesilAlan` / `Hipodrom` |
| MEYDAN | resim | 255/229/207 | — | — | `AcikYesilAlan` / `Meydan` |
| BAKI VE SEYİR TERASI | resim | 36/156/34 | 0.4 mm / Serbest noktalama | — | `AcikYesilAlan` / `BakiSeyirTerasi` |
| KENT ORMANI | resim | 99/186/82 | 0.3 mm / 10 mm karolaj merkezlerinde 3 mm kenarlı içi boş eşkenar üçgen | evet | `AcikYesilAlan` / `KentOrmani` |
| ARBORETUM - BOTANİK PARKI | resim | 36/156/34 | 0.4 mm / Serbest noktalama | — | `AcikYesilAlan` / `ArboretumBotanikParki` |
| AĞAÇLANDIRILACAK ALAN | resim | 99/186/82 | 0.3 mm / 10 mm karolaj merkezlerinde 3 mm kenarlı içi boş eşkenar üçgen | evet | `AcikYesilAlan` / `AgaclandirilacakAlan` |
| MEZARLIK ALANI | resim | 99/186/82 | 0.4 mm / Serbest noktalama | evet | `AcikYesilAlan` / `MezarlikAlani` |
| KORUNACAK BAHÇE | resim | 99/186/82 | 0.4 mm / Serbest noktalama | — | `AcikYesilAlan` / `KorunacakBahce` |

**Karayolu tesisleri, duraklar**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| ELEKTRİKLİ ARAÇ ŞARJ İSTASYONU | EA + resim | 178/178/178 | — | evet | `KarayoluTesisleri` / `ElektrikliAracSarjIstasyonAlani` |
| TERMİNAL (OTOGAR) | resim | 255/56/0 | 0.2 mm; 3 mm ara ile karelaj | evet | `Durak` / `TerminalOtogar` |
| GENEL OTOPARK ALANI | resim | 178/178/178 | — | evet | `KarayoluTesisleri` / `GenelOtopark` |
| KATLI OTOPARK | Pk | 178/178/178 | — | evet | `KarayoluTesisleri` / `KatliOtoparkAlani` |
| TIR, KAMYON, MAKİNE PARKI VE GARAJ ALANI | resim | 255/56/0 | 0.2 mm; 3 mm ara ile karolaj | evet | `KarayoluTesisleri` / `TirKamyonMakinaParkGarajAlani` |
| BİSİKLET PARKI | resim | 255/229/207 | — | — | `KarayoluTesisleri` / `BisikletParki` |
| ANA İSTASYON (GAR) | resim | 178/178/178 | 0.2 mm; Dik tarama çiftleri, çiftler arası 5 mm tarama arası 5mm çiftler içinde 30 derecelik 1 mm aralıklı çizgiler | evet | `Durak` / `AnaIstasyonGar` |
| ARA İSTASYON | resim | 178/178/178 | 0.2 mm; Dik tarama çiftleri, çiftler arası 2 mm tarama arası 5mm çiftler içinde 330 derecelik 1 mm aralıklı çizgiler | — | `Durak` / `AraIstasyon` |
| RAYLI TOPLU TAŞIMA İSTASYONU | resim | 178/178/178 | — | evet | `Durak` / `RayliTopluTasimaIstasyonu` |
| HAVAİ HAT İSTASYONU | resim | 178/178/178 | 0.2 mm; Dik tarama çiftleri, çiftler arası 2 mm tarama arası 5mm çiftler içinde 330 derecelik 1 mm aralıklı çizgiler | evet | `Durak` / `HavaiHatIstasyonu` |
| HAVARAY İSTASYONU | resim | 178/178/178 | 0.2 mm; Dik tarama çiftleri, çiftler arası 2 mm tarama arası 5mm çiftler içinde 330 derecelik 1 mm aralıklı çizgiler | evet | `Durak` / `HavarayIstasyonu` |
| TOPLUTAŞIM TÜRLERİ ARASI DEĞİŞİM VE AKTARMA ALANI | resim | 178/178/178 | — | evet | `TopluTasimTurleriArasiDegisimAktarmaAlani` |
| MOTOKURYE PARK ALANI | resim | 255/183/185 | — | evet | **yok** |

**Enerji, su, atık**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| YAPAY ADA | resim | 225/225/225 | — | evet | `YapayAda` |
| ENERJİ ÜRETİM ALANI | resim | 171/171/200 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiUretim` / `EnerjiUretimAlani` |
| NÜKLEER ENERJİ SANTRALİ ALANI | resim | 171/171/200 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | — | `EnerjiUretim` / `NukleerEnerjiSantralAlani` |
| TERMİK SANTRAL ALANI | resim | 171/171/200 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | — | `EnerjiUretim` / `TermikSantralAlani` |
| YENİLENEBİLİR ENERJİ KAYNAKLARINA DAYALI ÜRETİM TESİSİ ALANI | resim | 171/171/200 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiUretim` / `YenilenebilirEnerjiKaynaginaDayaliUretimTesisAlani` |
| REGÜLATÖR ALANI | resim | 194/158/215 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiDagitimDepolama` / `RegulatorAlani` |
| TÜRBİN ALANI | resim | 194/158/215 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiDagitimDepolama` / `TurbinAlani` |
| DOĞALGAZ İLETİM/DAĞITIM TESİSİ ALANI | resim | 194/158/215 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiDagitimDepolama` / `DogalgazDagitimTesisAlani` |
| YANICI PARLAYICI ve PATLAYICI MADDELER ÜRETİM VE DEPO ALANI | resim | 194/158/215 | 0.2 mm; 1 mm tarama çiftleri ile 45 derece çapraz tarama, 135 derece tek tarama ara mesafe 12 mm | evet | `EnerjiDagitimDepolama` / `YaniciParlayiciPatlayiciMaddeUretimDepoAlani` |
| ENERJİ DEPOLAMA ALANI | EDA + resim | 194/158/215 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiDagitimDepolama` / `EnerjiDepolamaAlani` |
| AKARYAKIT ÜRÜNLERİ DEPOLAMA ALANI | A + resim | 194/158/215 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | — | `EnerjiDagitimDepolama` / `AkaryakitUrunDepolamaAlani` |
| RAFİNERİ-PETROKİMYA TESİSİ ALANI | resim | 194/158/215 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiDagitimDepolama` / `RafineriPetroKimyaTesisiAlani` |
| TRAFO ALANI | resim | 178/178/178 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | — | `EnerjiDagitimDepolama` / `TrafoAlani` |
| ELEKTRONİK HABERLEŞME ALTYAPI ALANI | resim | 178/178/178 | 0.2 mm; 6 mm aralıklı yatay çizgiler ve 2 mm aralıklı 45 derecelik çizgiler | evet | `EnerjiDagitimDepolama` / `ElektronikHaberlesmeAltyapiAlani` |
| SU KAYNAKLARI TOPLAMA YERİ (KAPTAJ ALANI) | resim | 178/178/178 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `SuKaptaj` |
| İÇME SUYU TESİSLERİ ALANI (DEPOLAMA-ARITMA-TERFİ MERKEZİ) | resim | 178/178/178 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `IcmesuTesis` (tür: `IcmesuTur`) |
| ATIKSU TESİSLERİ ALANI (ARITMA-TERFİ MERKEZİ) | resim | 178/178/178 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `AtiksuTesis` (tür: `AtiksuTur`) |
| KATI ATIK TESİSLERİ ALANI (BOŞALTMA, BERTARAF, İŞLEME, TRANSFER VE DEPOLAMA) | resim | 178/178/178 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `KatiAtikTesis` (tür: `KatiAtikTur`) |
| ATIK GERİ KAZANIM TESİSLERİ ALANI | — | 178/178/178 | 0.4 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `AtikGeriKazTesAlani` |
| TEHLİKELİ ATIK TESİSLERİ ALANI (BERTARAF VE DEPOLAMA) | resim | 178/178/178 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `TehlikeliTesis` (tür: `TehlikeTur`) |
| TEKNİK ALTYAPI ALANI | resim | 178/178/178 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `TeknikAltyapi` (tür: `AltyapiTur`) |
| SU YÜZEYİ | — | 115/223/235 | — | evet | `SuYuzeyi` (tür: `SuYuzeyiTip`) |
| VAHŞİ ÇÖP DEPOLAMA REHABİLİTASYON VE KAPATMA ALANI | resim | 178/178/178 | 1.2 mm; 7*7 mm ara ile karolaj merkezlerinde noktalama | evet | `KatiAtikTesis` (tür: `KatiAtikTur`) |

**Afet**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| AFET ARAMA KURTARMA HİZMET LOJİSTİK MERKEZLERİ ALANI | resim | 221/221/221 | İlgili alana uygun büyüklükte sembol kullanılacak | evet | `AfetHizmetAlani` / `AfetLojistikAlani` |
| YAPI YASAKLI ALAN | YYA | şeffaf | 0.2 mm; 60 derecelik 1 mm aralıklı üçlü çizgi, çizgiler arası 8 mm | evet | `AfetTehlikeliAlanlar` / `YapiYasakliAlan` |
| TAŞKINA MARUZ ALAN | resim | 245/122/122 | 0.2 mm; 10 mm uzunluğunda 3 mm aralıklı yatay kesik şaşırtmalı çizgiler | evet | `AfetTehlikeliAlanlar` / `TaskinaMaruzAlan` |
| HEYELAN ALANI | HA | şeffaf | 0.2 mm; 60 derecelik 1 mm aralıklı üçlü çizgi, çizgiler arası 8 mm | — | `AfetTehlikeliAlanlar` / `HeyelanAlani` |
| ÖNLEMLİ ALAN | resim | şeffaf | — | evet | `OnlemliAlan` (tür: `OnlemliTip`) |
| KENTSEL RİSK ALANI | KRA(….) yangın-orman yangını- endüstriyel/kimyasal kaza vs. belirtilir. | — | 0.2 mm; 60 derecelik 1 mm aralıklı üçlü çizgi, çizgiler arası 8 mm | evet | `AfetTehlikeliAlanlar` / `KentselRiskAlani` |
| TSUNAMİ RİSKLİ ALAN | resim | 225/225/225 | 0.2 mm; 315 derecelik 3 mm aralıklı 10 mm uzunluğunda kesik şaşırtmalı çizgiler | evet | `AfetTehlikeliAlanlar` / `TsunamiRiskliAlan` |
| KÜTLE HAREKETİ RİSKLİ ALAN | KHRA(….) kaya/çığ/heyelan/obruk vs. belirtilir. | şeffaf | 0.2 mm; 10 mm uzunluğunda 3 mm aralıklı yatay kesik şaşırtmalı çizgiler | evet | `AfetTehlikeliAlanlar` / `KutleHareketiRiskliAlan` |
| FAY SAKINIM ZONU/TAMPON ALANI | — | şeffaf | 0.2 mm; 60 derecelik 1 mm aralıklı üçlü çizgi, çizgiler arası 8 mm | evet | `AfetTehlikeliAlanlar` / `FaySakinimZonuAlani` |

**Bugünkü kullanımı sürdürülerek korunacak alanlar**

| Resmî ad | Simge | Dolgu RGB | Tarama (UİP) | NİP'te | PlanGML sınıfı / kodu |
|---|---|---|---|---|---|
| EKOLOJİK ÖNEME SAHİP ALAN | — | — | 0.3 mm; 1 cm karolaj merkezlerinde diken taraması | evet | `AraziKullanimiDevamEttirilerekKorunacakAlanlar` / `EkolojikOnemeSahipAlan` |
| ORMAN ALANI | — | 34/139/34 | 0.3 mm; 10 mm karolaj merkezlerinde 3 mm kenarlı içi dolu eşkenar üçgen | evet | `Orman` |
| ZEYTİNLİK ALAN | — | 233/250/190 | 0.2 mm; 8 mm karelaj merkezlerinde 1 mm çapında içi dolu daireler | evet | `Tarim` / `Zeytinlik` |
| MERA ALANI | — | 112/184/0 | 0.2 mm; 8 mm karelaj merkezinde 2mm*2mm büyüklüğünde artı işareti | evet | `Mera` (tür: `MeraTip`) |
| DOĞAL KARAKTERİ KORUNACAK ALAN | — | 180/215/158 | 0.3 mm; 10 mm karolaj merkezlerinde 3 mm kenarlı diken taraması | evet | `DogalKarakter` / `Diger` |
| DOĞAL VE EKOLOJİK YAPISI KORUNACAK ALAN | — | 102/153/205 | 0.3 mm; 10 mm karolaj merkezlerinde 3 mm kenarlı diken taraması | evet | `AraziKullanimiDevamEttirilerekKorunacakAlanlar` / `DogalVeEkolojikAlan` |
| MAKİLİK- FUNDALIK ALAN | resim | 180/215/158 | 0.3 mm; 5 mm yatay tarama | evet | `DogalKarakter` / `MakilikFundalik` |
| DENİZ KAPLUMBAĞALARI ÜREME VE KORUMA ALANI | resim | şeffaf | 0.4 mm; 12 mm aralıklı 60 derecelik paralel çizgi | evet | (eşleştirilmedi) |
| KUMSAL- PLAJ | resim | 255/229/207 | 0.4 mm; Serbest noktalama | evet | `KumsalPlaj` |
| AKDENİZ FOKU YAŞAM ALANI | resim | şeffaf | 0.4 mm; 12 mm aralıklı 60 derecelik paralel çizgi | evet | (eşleştirilmedi) |
| TARIMSAL NİTELİKLİ ALAN | resim | 233/250/190 | 0.2 mm; 8 mm karelaj merkezlerinde 1 mm çapında içi boş daireler | — | `Tarim` / `TarımsalNitelikliAlan` |
| ÖRTÜ ALTI TARIM ARAZİSİ | resim | 233/250/190 | 0.2 mm; 8 mm karelaj merkezlerinde 1 mm çapında içi boş daireler, daireler arası yatay ve dikey tarama | — | `Tarim` / `OrtuAltiTarim` |
| ORGANİK TARIM ALANI | resim | 233/250/190 | 0.2 mm; 8 mm karolaj merkezlerinde 1 mm çapında içi boş daireler | — | `Tarim` / `OrganikTarim` |

### 8.6 Nazım imar planının yalnız kendinde olan gösterimleri

| Resmî ad | Simge | RGB | Tarama | Sınır çizgisi |
|---|---|---|---|---|
| MEVCUT PLANDAKİ DURUMU KORUNACAK ALAN SINIRI | K | — | — | 0.5 mm / 1 cm çizgi, 2 mm ara,1 cm çizgi |
| YENİDEN DÜZENLENECEK ALAN SINIRI | Y | — | — | 0.5 mm / 1 cm çizgi, 2 mm ara,1 cm çizgi |
| SAĞLIKLAŞTIRMA ALANI SINIRI | S | — | — | 0.5 mm / 1 cm çizgi, 2 mm ara,1 cm çizgi |
| KIRSAL YERLEŞİK ALAN SINIRI | — | şeffaf | — | 0.3 mm / 4 mm çapında 2.5 mm ara ile 1 dolu 1 boş daire |
| KENTSEL DÖNÜŞÜM VE GELİŞİM PROJE ALANI SINIRI | — | şeffaf | — | 0.3 mm / 4 mm çapında bir dolu bir boş daireler, 5 mm çizgi |
| RİSKLİ ALAN SINIRI | — | — | — | 0.5 mm 5 mm çizgi 1 mm ara; ** Uygun aralıklarla sınır üzerine RA yazılacak |
| REZERV YAPI ALANI SINIRI | — | — | — | 0.5 mm 5 mm çizgi 1 mm ara; ** Uygun aralıklarla sınır üzerine RYA yazılacak |
| YENİLEME ALANI SINIRI | — | — | — | 0.5 mm 5 mm çizgi 1 mm ara; ** Uygun aralıklarla sınır üzerine YENİLEME yazılacak |
| STATÜSÜ ÖZEL KANUNLARLA BELİRLENEN ALAN SINIRI | — | şeffaf | — | 0.3 mm 4.5 mm çaplı daire içerisinde 3 mm'lik boş eşkenar üçgen, 2mm ara, 7 mm çizgi |
| MERKEZİ İŞ ALANI (MİA) (1.DERECE MERKEZ) | MİA | 224/0/33 | 0.2 mm; 2 mm ara ile karolaj | — |
| KAMU HİZMET ALANI | KHA | 102/153/205 | 0.4 mm; 5*5 mm ara ile karolaj merkezlerinde noktalama | — |
| KONUT DIŞI KENTSEL ÇALIŞMA ALANI | resim | 224/0/33 | 0.3 mm; 2 ve 5 mm ara ile 45 derece çapraz tarama | — |
| TURİZM ALANI | — | 255/115/0 | 0.2 mm; 4 mm çapında serbest noktalama 12 mm karolaj merkezlerinde (şaşırtmalı sıra) | — |
| TARIM ALANI | — | 233/250/190 | 0.2 mm; 5 mm karelaj merkezlerinde 1 mm çapında içi boş daireler | — |
| EĞİTİM ALANI | — | 0/143/255 | 0.4 mm; 5 mm karolaj merkezlerinde noktalama | — |
| SAĞLIK ALANI | — | 0/169/230 | 0.4 mm; 4 mm karolaj merkezlerinde noktalama | — |
| ÖZEL SOSYAL ALTYAPI ALANI | Ö | 0/169/230 | 0.4 mm; 4 mm karolaj merkezlerinde noktalama | — |
| SPOR ALANI | resim | 137/205/102 | 0.4 mm; 4 mm karolaj merkezlerinde noktalama | — |
| İBADET ALANI | İA | 115/212/255 | 0.4 mm; 4 mm karelaj merkezlerinde noktalama | — |
| PARK VE YEŞİL ALAN | PARK | 36/156/34 | 0.3 mm; Serbest noktalama | — |
| AFETE MARUZ BÖLGE | resim | 245/122/122 | — | 0.3 mm / 1 mm aralıkla 3 mm kenar uzunluğunda tabanları eksik 3 adet eşkenar üçgen, 7 mm boşluk, üçgenlerin köşesinden geçen tabanlarına paralel düz çizgi |
| BİRİNCİ DERECE YOL | TİPİ (NİP) | — | ÇİZGİ KALINLIĞIı: Cephe Çizgisi 0.8 mm, Kaldırım ve Refüj çizgileri 0.3 mm GERÇEK ÖLÇÜLERİNDE ÇİZİLECEKTİR. (ÇİZİMLER GERÇEK ÖLÇÜLERİ İLE ÇİZİLMEMİŞTİR.) | — |
| İKİNCİ DERECE YOL | TİPİ (NİP) | — | ÇİZGİ KALINLIĞIı: Cephe Çizgisi 0.8 mm, Kaldırım çizgiSi 0.3 mm GERÇEK ÖLÇÜLERİNDE ÇİZİLECEKTİR. (ÇİZİMLER GERÇEK ÖLÇÜLERİ İLE ÇİZİLMEMİŞTİR.) | — |

### 8.7 Resmî eklerin kendi içindeki çelişkiler

| Kullanım | Bir ekte | Öbür ekte |
|---|---|---|
| Termal turizm alanı | 255/115/0 (EK-1d) | 255/173/0 (EK-1e) |
| Depolama ve lojistik | 224/0/33 (EK-1ç) | 194/158/215 (EK-1d, EK-1e) |
| Doğal ve ekolojik yapısı korunacak alan | 209/255/155 (EK-1a) | 102/153/205 (EK-1e) |
| Seyrek mevcut konut | Yazısı 225/223/179 (EK-1ç) | Hücre dolgusu ve EK-1e 255/223/179 |

EK-1e'nin 117 numaralı tablosunun başlığı yoktur; rengine ve simgesine göre golf alanıdır (benim yorumum).

---

## 9. EK-1e, e-Plan Otomasyon Sistemi ve PlanGML

### 9.1 Plan sisteme nasıl yüklenir

Dayanak: Bakanlık CBS Genel Müdürlüğünün çalışma heyeti raporu, Temmuz 2024, §5.1.1 [K8]; İmar Kanunu m.8/b ve 8/ç [K9].

1. Plan, plan değişikliği ve revizyon Bakanlığın elektronik ortamına yüklenir ve oradan PİN alır (İmar Kanunu m.8/b; 7221 sayılı
   Kanun, RG 20.02.2020).
2. PİN, plan meclise ya da Bakan onayına gitmeden **önce** alınır (rapor §5.1.1; MPYY m.32/2).
3. Teklif aşamasında PlanGML yüklemek 20 Şubat 2021'den beri zorunludur; yoksa teklif yüklenemez ve PİN verilmez.
4. PİN için yüklenenler:

| Veri | Biçim |
|---|---|
| Plan sınırı | `.kml` |
| GML verisi | `.xml` (rapor böyle yazar) |
| Vektör çizim | `.ncz` ya da `.mdb` |
| Raster plan | GeoTIFF |
| Plan notları ve rapor | `.pdf`, `.doc` vb. |

- **Uzantı çelişkisi:** Bakanlığın doğrulama sayfası "Sadece gml uzantılı dosyalar desteklenir" der [K6]; rapor `.xml` yazar. İki
  uzantı da kaydedilebilmelidir.
- Kesinleşen plan; notlar, rapor, onay kararı, askı tutanakları ve jeolojik etütle birlikte en geç 15 gün içinde CBS ortamında, il
  müdürlüğüne gönderilir (m.34/4 [K1]). Coğrafi verinin sayısal üretimi zorunludur (m.34/5 [K1]; İmar Kanunu m.8/ç [K9]).

### 9.2 Şema nereden indirilir

| Ne | Adres |
|---|---|
| Bakanlığın doğrulama sayfası (GML yüklenip şemaya göre denetlenir) | https://eplan.csb.gov.tr/e-plan/html/validateGML.html |
| PlanGML XSD paketi 1.1.7 (UİP, NİP, ÇDP; koruma ve özel çevre koruma sürümleri MUİP, MNİP, MÇDP) | https://eplan.csb.gov.tr/e-plan/doc/planGMLShema_1_7.zip |
| Ulusal veri standardı (TUCBS Arazi Kullanımı teması, sürüm 2.0) | https://tucbs.gov.tr/wp-content/uploads/2026/01/TUCBS_AK_v2.pdf |

- Paketin sha256'sı `7776af3edf8ceb4945e0f64f97bad681462e58282a5071a6820b9b76d7ca4b6b`. UİP ve NİP şemalarının dosya tarihi 07.09.2026'dır.
- "M" ile başlayan şemaların (MUİP, MNİP, MÇDP) ne için olduğuna dair resmî bir açıklama bulunmadı: **DOĞRULANAMADI**. Bunlarda
  `YeniKod`, `MinimumParselBuyuklugu`, `MinimumParselCephesi`, `Kutle` gibi ek alanlar vardır.
- PlanGML, TUCBS Yürütme Kurulunun 20.08.2020 tarihli 3 numaralı kararıyla (RG 18.09.2020/31248 mükerrer) standart oldu [K14].

### 9.3 Uygulama imar planı şeması (uip.V.1.1.7.xsd) [K5]

- GML 2.1.2; ad alanı `www.csb.gov.tr`. Kök öğe `FeatureCollection`, nesneler `featureMember` içinde.
- 96 nesne sınıfı. **Ada sınıfı, parsel sınıfı, nüfus alanı ve arka bahçe alanı yoktur.** İmar adası, kullanım alanının kendi
  çokgenidir (ör. `Konut`); yol alan değil, genişliği yazılı **orta çizgidir** (`Yolorta`).
- Ortak alan kümeleri (aşağıdaki tabloda kısaltıldı):
  - **KATLI** = `Adi`\*, `EmsalKaks`\* (double), `EmsalKaksTip`\*, `KatAdedi`\* (int), `Taks`\* (double), `TaksTip`\*,
    `YapiYuksekligi`\* (double), `YapiYuksekligiTip`\*, `MudahaleYontemi`, `SembolPoz`
  - **YAPILAŞMA** = KATLI + `OnBahceMesafesi`\* (double), `YanBahceMesafesi`\* (double), `YapiDuzeni`\*
  - Yıldız: şemada zorunlu. `…Tip` alanlarının değeri `Serbest`, `GecerliDegil` ya da `Deger`.
- Değer verilmeyen bir kat adedi ya da emsal için alan yine yazılır; `…Tip` alanı `GecerliDegil` olur. Katın kendi `…Tip` alanı
  yoktur, bu yüzden kat adedi her yapılaşma nesnesinde bir sayı ister.

| Sınıf | Geometri | Alanlar |
|---|---|---|
| `AcikYesilAlan` | alan | KATLI + `AcikYesilTip`\* (`AcikYesilTip`) |
| `AfetTehlikeliAlanlar` | alan | `AfetTip` (`AfetTip`) |
| `AdaKenari` | çizgi | `AdaKenariCizgiTip`\* (`AdaKenariCizgiTip`), `CizgiKalinligi`\* (double) |
| `AtiksuSistemi` | çizgi | `AtiksuSistemTip`\* (`AtiksuSistemTip`) |
| `AtiksuTesis` | alan | KATLI + `AtiksuTur`\* (`AtiksuTur`) |
| `AskeriYasakBolge` | alan | `Adi`\* (metin) |
| `BelediyeSiniri` | alan | `Adi`\* (metin), `IlceKod`\* (int), `IlKod`\* (int) |
| `BisikletYolu` | çizgi | `Genislik`\* (double) |
| `BogaziciSinirlari` | alan | `BogaziciBolgeTip`\* (`BogaziciBolgeTip`) |
| `BuyuksehirSiniri` | alan | `Adi`\* (metin), `IlKod`\* (int) |
| `Demiryolu` | çizgi | `DemirTip`\* (`DemirTip`), `GuzergahAdi`\* (metin) |
| `DenizUlasimBaglanti` | çizgi | `GuzergahAdi`\* (metin) |
| `DigerOzelSinir` | alan | alan yok |
| `DigerYolNesneleri` | alan | `DigerYolNesneTip`\* (`DigerYolNesneTip`) |
| `DogalKarakter` | alan | `DogalKarakterTip` (`DogalKarakterTip`), `Tip`\* (metin) |
| `DonusumKonutAlanlari` | alan | `Adi`\* (metin), `DonusumTip`\* (`DonusumTip`), `IlanTarihi`\* (dateTime) |
| `Durak` | alan (tek) | KATLI + `DurakTip`\* (`DurakTip`) |
| `EgitimTesisAlani` | alan | YAPILAŞMA + `EgitimTesisTip`\* (`EgitimTesisTip`), `MulkiyetTip`\* (`MulkiyetTip`) |
| `EnerjiDagitimDepolama` | alan | KATLI + `EnerjiTesisTip`\* (`EnerjiTesisTip`) |
| `EnerjiNakilHatti` | çizgi | `Gerilim` (`GerilimKw`) |
| `EnerjiUretim` | alan | KATLI + `EnerjiTip` (`EnerjiTip`), `KuruluGuc`\* (long) |
| `EtaplamaSiniri` | alan | `EtapAdi`\* (metin) |
| `FonksiyonluCalisma` | alan | YAPILAŞMA + `FonksiyonAdi`\* (metin), `FonksiyonluCalismaTip`\* (`FonksiyonluCalismaTip`) |
| `HavaalaniHavaKoridoru` | alan | alan yok |
| `HavayoluTesisleri` | alan | KATLI + `HavaTip`\* (`HavaTip`) |
| `IbadetAlani` | alan | YAPILAŞMA + `IbadetTip`\* (`IbadetTip`) |
| `IcmeKullanmaSuyuKoruma` | alan | `HavzaAdi`\* (metin), `KorumaDerecesi`\* (`KorumaDerecesi`) |
| `IcmesuAnaHat` | çizgi | `Adi`\* (metin) |
| `IcmesuTesis` | alan | KATLI + `IcmesuTur` (`IcmesuTur`) |
| `IlSiniri` | alan | `Adi`\* (metin), `IlKod`\* (int), `NutKodD1`\* (int), `NutKodD2`\* (int), `NutKodD3`\* (int), `UlkeKod`\* (int) |
| `IlanEdilenClsmaAlan` | alan | YAPILAŞMA + `IlanEdilenCalismaTip`\* (`IlanEdilenCalismaTip`), `IlanTarihi`\* (dateTime) |
| `IlceSiniri` | alan | `Adi`\* (metin), `IlKod`\* (int), `IlceKod`\* (int) |
| `IletimHatti` | çizgi | `EnerjiHatTip`\* (`EnerjiHatTip`) |
| `ImarHakkiAktarimSiniri` | alan | alan yok |
| `JeotermalKaynak` | nokta | `Adi`\* (metin) |
| `KarayoluTesisleri` | alan | KATLI + `KaraTesisTip`\* (`KaraTesisTip`) |
| `KatiAtikTesis` | alan | KATLI + `KatiAtikTur` (`KatiAtikTur`) |
| `KentselCalisma` | alan | YAPILAŞMA + `CalismaTip`\* (`CalismaTip`) |
| `KentselImge` | nokta | `Adi`\* (metin) |
| `KentselTasarimProjeSiniri` | alan | `Adi`\* (metin) |
| `KiyiKenarCizgisi` | çizgi | `OnamaTarihi`\* (dateTime) |
| `KiyiKorumaYapilari` | alan | `KiyiKorumaTip`\* (`KiyiKorumaTip`) |
| `KiyiYapilari` | alan | KATLI + `KiyiYapiTip`\* (`KiyiYapiTip`) |
| `Konut` | alan | YAPILAŞMA + `KonutTip`\* (`KonutTip`) |
| `KopruGecit` | çizgi | `GecitTip`\* (`GecitTip`), `Genislik`\* (double) |
| `KorumaKusaklari` | alan | `KusakTip`\* (`KusakTip`) |
| `KoySiniri` | alan | `Adi`\* (metin), `IlKod`\* (int) |
| `KumsalPlaj` | alan | alan yok |
| `MahalleSiniri` | alan | `Adi`\* (metin), `IlKod`\* (int) |
| `ManiaSiniri` | çizgi (çoklu) | `Yukseklik` (double) |
| `ManiaPlani` | alan | `Yukseklik` (double) |
| `Mera` | alan | `MeraSinif` (`MeraSinif`), `MeraTip`\* (`MeraTip`) |
| `MilliPark` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime), `MilliParkTip`\* (`MilliParkTip`) |
| `MucavirAlanSiniri` | alan | `Adi`\* (metin), `IlceKod`\* (int), `IlKod`\* (int) |
| `OckBolge` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime) |
| `OckHassasAlan` | alan | `Adi`\* (metin), `HassaslikDerecesi`\* (`HassaslikDerecesi`) |
| `OnlemliAlan` | alan | `OnlemliTip`\* (`OnlemliTip`) |
| `Orman` | alan | alan yok |
| `OzelEkosistem` | alan | `EkosistemTip`\* (`EkosistemTip`), `TurAdi`\* (metin) |
| `PlanDegisiklikSiniri` | alan | `Pin`\* (double), `PlanAdi`\* (metin), `DegismeSebepTip` (`DegismeSebepTip`) |
| `PlanNotu` | geometrisiz | `Aciklama`\* (metin) |
| `PlanSiniri` | alan | `Pin`\* (double), `PlanAdi`\* (metin), `Nitelik` (`NitelikTip`) |
| `SaglikTesisAlani` | alan | YAPILAŞMA + `SaglikTip`\* (`SaglikTip`) |
| `SahilSeridi` | çizgi | alan yok |
| `SitAlanlari` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime), `SitTip`\* (`SitTip`) |
| `SogutmaSuyuAlmaHatti` | çizgi | alan yok |
| `SosyalKulturelAlan` | alan | YAPILAŞMA + `MulkiyetTip`\* (`MulkiyetTip`), `SosyalKulturelTip`\* (`SosyalKulturelTip`) |
| `SozlesmeKoruma` | alan | `AlanAdi`\* (metin), `IlanTarihi`\* (dateTime), `SozlesmeAdi`\* (metin) |
| `SuKaptaj` | alan | KATLI |
| `SuYuzeyi` | alan | `Adi`\* (metin), `SuYuzeyiTip` (`SuYuzeyiTip`) |
| `SulakAlan` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime), `SulakTip`\* (`SulakTip`) |
| `Tarim` | alan | `EmsalKaks`\* (double), `EmsalKaksTip`\* (`DegerTip`), `MinimumIfraz`\* (metin), `TarimTip`\* (`TarimTip`), `YapiYuksekligi`\* (double), `YapiYuksekligiTip`\* (`DegerTip`) |
| `TehlikeliTesis` | alan | KATLI + `TehlikeTur` (`TehlikeTur`) |
| `TeknikAltyapi` | alan | KATLI + `AltyapiTur` (`AltyapiTur`) |
| `AtikGeriKazTesAlani` | alan | KATLI |
| `TescilliAlan` | alan | `Adi`\* (metin), `EnvanterNo`\* (double), `PlanFonksiyonu`\* (metin), `TescilTarihi`\* (dateTime), `TescilTip`\* (`TescilTip`) |
| `TmKtkgbAlan` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime) |
| `TopluTasimTurleriArasiDegisimAktarmaAlani` | alan | KATLI |
| `TopluTasimaHatti` | çizgi | `TopluHatTip`\* (`TopluHatTip`) |
| `TurizmAlani` | alan | YAPILAŞMA + `TurizmTip`\* (`TurizmTip`) |
| `UlkeSiniri` | alan | `Adi`\* (metin), `UlkeKod`\* (int) |
| `YapiYaklasmaSiniri` | alan | alan yok |
| `YapiYaklasC` | çizgi | `Mesafe` (double) |
| `YayaYolu` | çizgi | `Genislik`\* (double) |
| `Yolorta` | çizgi | `YolGenisligi`\* (double), `YolTip`\* (`YolTip`) |
| `YoreselMimariKoruma` | alan | `Adi`\* (metin) |
| `YapayAda` | alan | `Adi`\* (metin) |
| `OzelProjeAlanSiniri` | alan | alan yok |
| `YeraltiSuKaynakKoruma` | alan | alan yok |
| `SulamaHatti` | alan | alan yok |
| `TunelEtkiAlani` | alan | alan yok |
| `SuUlasimBaglantisi` | çizgi | `Adi` (metin) |
| `AraziKullanimiDevamEttirilerekKorunacakAlanlar` | alan | `AraziKorumaKullanimTip`\* (`AraziKorumaKullanimTip`) |
| `OzelKanunlarlaBelirlenenAlan` | nokta | `Adi`\* (metin), `OzelKanunAlanTip`\* (`OzelKanunAlanTip`) |
| `AfetHizmetAlani` | alan | `AfetHizmetTip`\* (`AfetHizmetTip`) |
| `YapiYaklasmaMes` | çizgi | `YapiYaklasmaMesafesi` (double) |

### 9.4 Uygulama imar planı kod listeleri [K5]

Kod değerleri **harfi harfine** yazılır; şemadaki yazım hataları da öyledir (`OrtaMesafeliKorumaAani`, `TarımsalNitelikliAlan`).

| Kod listesi | Değerler |
|---|---|
| `TurizmTip` | `PansiyonAlani`, `ApartOtelAlani`, `OtelAlani`, `MotelAlani`, `HostelAlani`, `TatilKoyuAlani`, `SaglikOdakliTatilKoyu`, `TermalTurizmAlani`, `KampingAlani`, `GunubirlikTesisAlani`, `GolfAlani`, `KisSporlariKayakTesisAlani`, `EkoTurizmKirsalTurizmTesisAlani` |
| `DigerYolNesneTip` | `Refuj`, `Kaldirim` |
| `KorumaDerecesi` | `MutlakKorumaAlani`, `KisaMesafeliKorumaAlani`, `OrtaMesafeliKorumaAani`, `UzunMesafeliKorumaAlani` |
| `SulakTip` | `SulakAlanBolgesi`, `SulakAlanTamponBolgesi`, `SulakAlanEkolojikEtkilenmeBolgesi`, `SulakAlanMutlakKorumaBolgesi`, `SulakAlanOzelHukumBolgesi`, `SulakAlanSiniri` |
| `TopluHatTip` | `RayliTopluTasimaYerUstu`, `HavaiHat`, `RayliTopluTasimaYerAlti`, `Havaray` |
| `GecitTip` | `Kopru`, `YayaUstGecit`, `YayaAltGecit`, `Tunel` |
| `EkosistemTip` | `FloraFauna`, `EkolojikKoruma`, `EndemikBiyotop`, `AkdenizFoku`, `DenizKaplumbagasi` |
| `MilliParkTip` | `TabiatParkiAlani`, `TabiatiKorumaAlani`, `MilliPark`, `YabanHayatiKorumaGelistirmeAlani` |
| `IcmesuTur` | `Depolama`, `Aritma`, `TerfiMerkezi` |
| `DogalKarakterTip` | `Agaclik`, `KayalikTaslik`, `Calilik`, `Kumul`, `MakilikFundalik`, `SazlikBataklik`, `Diger`, `Tuzla` |
| `FonksiyonluCalismaTip` | `TopluIsyeri`, `BelediyeHizmetAlani`, `ResmiKurumAlani` |
| `NitelikTip` | `Plan`, `Revizyon`, `Ilave`, `IlaveRevizyon` |
| `DegismeSebepTip` | `Resen`, `Talep`, `Mahkeme`, `Itiraz` |
| `BogaziciBolgeTip` | `BogaziciEtkilenmeBolgeSiniri`, `BogaziciGeriGorunumBolgeSiniri`, `BogaziciOnGorunumBolgeSiniri` |
| `DonusumTip` | `TopluKonutAlanlari`, `GecekonduOnlemeBolgesi` |
| `DegerTip` | `Serbest`, `GecerliDegil`, `Deger` |
| `AdaKenariCizgiTip` | `Onerilen`, `Korunan`, `Duzeltilen`, `IfrazHatti`, `KademeHatti` |
| `YolTip` | `Otoyol`, `BolunmusTasit`, `TasitYol` |
| `DemirTip` | `Demiryolu`, `HizliTrenHat`, `TriyajAlani` |
| `KaraTesisTip` | `GenelOtopark`, `TirKamyonMakinaParkGarajAlani`, `BisikletParki`, `KatliOtoparkAlani`, `ElektrikliAracSarjIstasyonAlani` |
| `HavaTip` | `HavalimaniHavaalani`, `HelikopterInisAlani` |
| `DurakTip` | `AnaIstasyonGar`, `AraIstasyon`, `TerminalOtogar`, `RayliTopluTasimaIstasyonu`, `HavaiHatIstasyonu`, `HavarayIstasyonu` |
| `KiyiYapiTip` | `TersaneAlani`, `KonteynerLimani`, `KruvaziyerLimani`, `RoRoLimani`, `YatLimani`, `BalikciBarinagi`, `TekneImalCekekYeri`, `GemiSokumYeri`, `Iskele`, `Rihtim`, `Barinak`, `DolfenPlatform`, `TekneImalBakimYeri`, `DenizInisRampasi` |
| `KiyiKorumaTip` | `Dalgakiran`, `Kopru`, `Menfez`, `IstinatDuvari`, `Mendirek`, `Mahmuz`, `KiyiKoruma` |
| `YapiDuzenTip` | `Ayrik`, `Bitisik`, `Blok`, `Serbest`, `Ikiz` |
| `KonutTip` | `YerlesikKonut`, `GelismeKonut` |
| `CalismaTip` | `TicaretAlani`, `TicaretKonutAlani`, `TicaretTurizmAlani`, `ToptanTicaretAlani`, `IdariHizmetAlani`, `AkaryakitServisIstasyonu`, `SanayiAlani`, `EndustriyelGelismeBolgesi`, `KucukSanayiAlani`, `DepolamaAlani`, `LojistikTesisAlani`, `PazarAlani`, `TarimHayvancilikTesisAlani`, `AskeriAlan`, `BetonSantrali`, `1KademeTicaretAlani`, `2KademeTicaretAlani`, `3KademeTicaretAlani`, `SuUrunleriUretimYetistirmeTesisi`, `TicaretTurizmKonutAlani`, `ImalathaneTesisAlani`, `OSBHizmetDestekAlani`, `TuzlaAlani` |
| `EgitimTesisTip` | `AnaokuluAlani`, `IlkokulAlani`, `OrtaokulAlani`, `LiseAlani`, `OzelEgitimAlani`, `MeslekiTeknikOgretimTesisAlani`, `YuksekOgretimAlani`, `HalkEgitimMerkezi` |
| `SaglikTip` | `SaglikTesisAlani`, `OzelSaglikTesisiAlani`, `Hastane`, `AileSagligiMerkezi` |
| `IbadetTip` | `Cami`, `Mescit`, `Kilise`, `Sapel`, `SinagogHavra` |
| `SosyalKulturelTip` | `SosyalTesisAlani`, `KulturelTesisAlani`, `SefkatEvleriAlani`, `AcikSporTesisiAlani`, `KapaliSporTesisiAlani`, `KresGunduzBakimevi`, `YurtAlani`, `KongreSergiMerkeziAlani`, `YasliBakimeviAlani`, `SemtSporAlani`, `OzelSosyalTesisAlani`, `OzelKulturelTesisAlani`, `OzelAcikSporTesisiAlani`, `OzelKapaliSporTesisiAlani`, `SokakHayvanlariBarinagiAlani` |
| `AcikYesilTip` | `Park`, `CocukBahcesiOyunAlani`, `PasifYesilAlan`, `RekreasyonAlani`, `FuarPanayirFestivalAlani`, `MesireYeri`, `HayvanatBahcesi`, `Hipodrom`, `Meydan`, `BakiSeyirTerasi`, `KentOrmani`, `ArboretumBotanikParki`, `AgaclandirilacakAlan`, `MezarlikAlani`, `KorunacakBahce`, `RekreatifAlan`, `MilletBahcesi` |
| `SitTip` | `1DereceArkeolojikSit`, `2DereceArkeolojikSit`, `3DereceArkeolojikSit`, `KesinKorunacakHassasAlan`, `NitelikliDogalKorumaAlani`, `SurdurulebilirKorumaKontrolluKullanimAlani`, `KentselSit`, `TarihiSit`, `SitEtkilesimAlani`, `1DereceDogalSit`, `2DereceDogalSit`, `3DereceDogalSit`, `KentselArkeolojikSit` |
| `HassaslikDerecesi` | `OckBolgesiHassasAlanA`, `OckBolgesiHassasAlanB`, `OckBolgesiHassasAlanC` |
| `TescilTip` | `TescilliAnitYapi`, `TescilliBina`, `TescilliParsel`, `TescilliTabiatVarligi` |
| `TarimTip` | `Zeytinlik`, `OrtuAltiTarim`, `OrganikTarim`, `TarımsalNitelikliAlan` |
| `MeraSinif` | `CokIyi`, `Iyi`, `Orta`, `Kotu` |
| `MeraTip` | `Mera`, `Yaylak`, `Kislak`, `Cayir`, `Otlak` |
| `KusakTip` | `NukleerEnerjiKorumaKusagi`, `HavaalaniKorumaKusagi`, `KarayoluKorumaKusagi`, `BoruHattiKorumaKusagi`, `SuKanaliKorumaKusagi`, `IcmesuyuKorumaKusagi`, `YeraltiSuKorumaKusagi`, `DemiryoluKorumaKusagi`, `JeotermalKorumaKusagi`, `YaniciPatlayiciMaddeKorumaKusagi`, `SaglikKorumaBandi`, `EnerjiNakilHattiKorumaKusagi` |
| `AfetTip` | `YapiYasakliAlan`, `HeyelanAlani`, `TaskinaMaruzAlan`, `KentselRiskAlani`, `TsunamiRiskliAlan`, `KutleHareketiRiskliAlan`, `FaySakinimZonuAlani` |
| `OnlemliTip` | `OnlemliAlan`, `1DereceOnlemliAlan`, `2DereceOnlemliAlan`, `3DereceOnlemliAlan`, `4DereceOnlemliAlan`, `5DereceOnlemliAlan` |
| `EnerjiTip` | `NukleerEnerjiSantralAlani`, `TermikSantralAlani`, `YenilenebilirEnerjiKaynaginaDayaliUretimTesisAlani`, `EnerjiUretimAlani` |
| `EnerjiTesisTip` | `RegulatorAlani`, `TurbinAlani`, `DogalgazDagitimTesisAlani`, `YaniciParlayiciPatlayiciMaddeUretimDepoAlani`, `AkaryakitUrunDepolamaAlani`, `TrafoAlani`, `ElektronikHaberlesmeAltyapiAlani`, `RafineriPetroKimyaTesisiAlani`, `EnerjiDepolamaAlani`, `YenilenebilirEnerjiKaynaginaDayaliUretimTesisAlani` |
| `EnerjiHatTip` | `BoruHatti`, `DogalgazBoruHatti`, `AkaryakitBoruHatti`, `IletimTuneli`, `CebriBoruHatti` |
| `GerilimKw` | `34.5`, `154`, `380` |
| `AtiksuTur` | `Aritma`, `TerfiMerkezi` |
| `KatiAtikTur` | `Bosaltma`, `Bertaraf`, `Isleme`, `Transfer`, `Depolama`, `VahsiCopDepolamaVeKapatmaAlani` |
| `AltyapiTur` | `Enerji`, `Icmesuyu`, `Atiksu`, `KatiAtik`, `Kanalizasyon`, `Ulastirma`, `Haberlesme` |
| `AtiksuSistemTip` | `AtiksuAnaKollektoru`, `AtiksuDerinDenizDesarjHatti` |
| `TehlikeTur` | `Bertaraf`, `Depolama` |
| `SuYuzeyiTip` | `Gol`, `Golet`, `NehirDere`, `Deniz`, `Baraj` |
| `MulkiyetTip` | `Ozel`, `Kamu` |
| `OzelKanunAlanTip` | `SinirKapisi` |
| `AfetHizmetTip` | `AfetLojistikAlani` |
| `IlanEdilenCalismaTip` | `TeknolojiGelistirmeBolgesi`, `SerbestBolge`, `Osb`, `EndustriBolgesi` |
| `AraziKorumaKullanimTip` | `DogalVeEkolojikAlan`, `EkolojikOnemeSahipAlan` |

### 9.5 Nazım imar planı şeması (nip.V.1.1.7.xsd) [K5]

87 nesne sınıfı. Kullanım sınıfları yalnız `Adi` ve tür taşır; emsal, kat ve bahçe alanları yoktur. Yoğunluk iki sınıftadır:
`MevcutKonut` ve `GelismeKonut` (yoğunluk sınıfı + `YogunlukDeger`). Yaya yolu, bisiklet yolu ve yapı yaklaşma sınıfı yoktur.

| Sınıf | Geometri | Alanlar |
|---|---|---|
| `AcikYesilAlan` | alan | `YesilTip`\* (`YesilTip`) |
| `AfetTehlikeliAlanlar` | alan | `AfetTip` (`AfetTip`) |
| `AskeriYasakBolge` | alan | `Adi`\* (metin) |
| `AtiksuTesis` | alan | `Adi`\* (metin), `AtiksuTur`\* (`AtiksuTur`) |
| `AtikGeriKazTesAlani` | alan | alan yok |
| `AdaKenari` | çizgi | `AdaKenariCizgiTip`\* (`AdaKenariCizgiTip`), `CizgiKalinligi`\* (double) |
| `BelediyeSiniri` | alan | `Adi`\* (metin), `IlceKod`\* (int), `IlKod`\* (int) |
| `BogaziciSinirlari` | alan | `BogaziciBolgeTip`\* (`BogaziciBolgeTip`) |
| `BoruHatti` | çizgi | `EnerjiHatTip` (`EnerjiHatTip`) |
| `BuyuksehirSiniri` | alan | `Adi`\* (metin), `Ilkod`\* (int) |
| `Demiryolu` | çizgi | `DemirTip`\* (`DemirTip`), `GuzergahAdi`\* (metin) |
| `DenizUlasimBaglantisi` | çizgi | alan yok |
| `DigerOzelSinir` | alan | `KanunAdi`\* (metin), `KanunNumarasi`\* (metin) |
| `DigerYolNesneleri` | alan | `DigerYolNesneTip`\* (`DigerYolNesneTip`) |
| `DogalKarakter` | alan | `DogalKarakterTip` (`DogalKarakterTip`) |
| `DonusumKonutAlanlari` | alan | `Adi`\* (metin), `DonusumTip`\* (`DonusumTip`), `IlanTarihi`\* (dateTime) |
| `EgitimTesisAlani` | alan | `Adi`\* (metin), `EgitimTesisTip`\* (`EgitimTesisTip`) |
| `EnerjiDagitimDepolama` | alan | `EnerjiTesisTip`\* (`EnerjiTesisTip`) |
| `EnerjiNakilHatti` | çizgi | `Gerilim` (`GerilimKw`) |
| `EnerjiUretim` | alan | `EnerjiTip` (`EnerjiTip`), `KuruluGuc`\* (long) |
| `EtaplamaSiniri` | alan | `EtapAdi`\* (metin) |
| `GelismeKonut` | alan | `GelismeKonutAlaniYogunluk`\* (`GelismeKonutAlaniYogunlukTip`), `YogunlukDeger`\* (long) |
| `HavaalaniHavaKoridoru` | alan | alan yok |
| `HavaalaniHavalimani` | alan | `Adi`\* (metin) |
| `IbadetAlani` | alan | `Adi`\* (metin), `IbadetTip`\* (`IbadetTip`) |
| `IcmeKullanmaSuyuKoruma` | alan | `HavzaAdi`\* (metin), `KorumaDerecesi`\* (`KorumaDerecesi`) |
| `IcmesuAnaHat` | çizgi | `Adi`\* (metin) |
| `IcmesuTesis` | alan | `Adi`\* (metin), `IcmesuTur` (`IcmesuTur`) |
| `IlSiniri` | alan | `Adi`\* (metin), `Ilkod`\* (int), `NutKodD1`\* (int), `NutKodD2`\* (int), `NutKodD3`\* (int), `UlkeKod`\* (int) |
| `IlanEdilenClsmaAlan` | alan | `Adi`\* (metin), `IlanEdilenCalismaTip`\* (`IlanEdilenCalismaTip`), `IlanTarihi`\* (dateTime) |
| `IlceSiniri` | alan | `Adi`\* (metin), `Ilkod`\* (int), `IlceKod`\* (int) |
| `ImarHakkiAktarimSiniri` | alan | alan yok |
| `KarayoluTesisleri` | alan | `KarayoluTesisTip`\* (`KarayoluTesisTip`) |
| `KatiAtikTesis` | alan | `Adi`\* (metin), `KatiAtikTur` (`KatiAtikTur`) |
| `KentselCalisma` | alan | `Adi`\* (metin), `CalismaTip`\* (`CalismaTip`) |
| `KentselDonusumSinirlari` | alan | `Adi`\* (metin), `KentselDonusumSinirlariTip`\* (`KentselDonusumSiniriTip`) |
| `KiyiKenarCizgisi` | çizgi | `OnamaTarihi`\* (dateTime) |
| `KiyiKorumaYapilari` | alan | `KiyiKorumaTip`\* (`KiyiKorumaTip`) |
| `KiyiYapilari` | alan | `Adi`\* (metin), `KiyiYapiTip`\* (`KiyiYapiTip`) |
| `KoySiniri` | alan | `Adi`\* (metin), `Ilkod`\* (int) |
| `KumsalPlaj` | alan | alan yok |
| `ManiaSiniri` | çizgi (çoklu) | `Yukseklik` (double) |
| `ManiaPlani` | alan | `Yukseklik` (double) |
| `Mera` | alan | `MeraSinif` (`MeraSinif`), `MeraTip`\* (`MeraTip`) |
| `MevcutKonut` | alan | `MevcutKonutYogunluk`\* (`MevcutKonutAlaniYogunlukTip`), `YogunlukDeger`\* (long) |
| `MilliPark` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime), `MilliParkTip`\* (`MilliParkTip`) |
| `MucavirAlanSiniri` | alan | `Adi`\* (metin), `IlceKod`\* (int), `IlKod`\* (int) |
| `MudahaleSiniri` | alan | `MudahaleSiniriTip`\* (`MudahaleSiniriTip`) |
| `OckBolge` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime) |
| `OckHassasAlan` | alan | `Adi`\* (metin), `HassaslikDerecesi`\* (`HassaslikDerecesi`) |
| `OnlemliAlan` | alan | `OnlemliTip`\* (`OnlemliTip`) |
| `Orman` | alan | alan yok |
| `OzelEkosistem` | alan | `EkosistemTip`\* (`EkosistemTip`), `TurAdi`\* (metin) |
| `YapayAda` | alan | `Adi`\* (metin) |
| `OzelProjeAlanSiniri` | alan | alan yok |
| `KirsalYerlesikAlanSinir` | alan | alan yok |
| `PlanDegisiklikSiniri` | alan | `Pin`\* (double), `PlanAdi`\* (metin), `DegismeSebep` (`DegismeSebepTip`) |
| `PlanNotu` | geometrisiz | `Aciklama`\* (metin) |
| `PlanSiniri` | alan | `Pin`\* (double), `PlanAdi`\* (metin), `Nitelik` (`NitelikTip`) |
| `RayliTopluTasimaHatti` | çizgi | `RayliHatTip`\* (`RayliHatTip`) |
| `SaglikTesisAlani` | alan | `Adi`\* (metin), `SaglikTip`\* (`SaglikTip`) |
| `SahilSeridi` | çizgi | alan yok |
| `SitAlanlari` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime), `SitTip`\* (`SitTip`) |
| `SogutmaSuyuAlmaHatti` | çizgi | alan yok |
| `SosyalKulturelAlan` | alan | `Adi`\* (metin), `SosyalKulturelTip`\* (`SosyalKulturelTip`) |
| `SozlesmeKoruma` | alan | `AlanAdi`\* (metin), `IlanTarihi`\* (dateTime), `SozlesmeAdi`\* (metin) |
| `StatusuOzelKanunlarlaBelirlenenAlanlar` | alan | `Adi`\* (metin) |
| `SuKaptaj` | alan | alan yok |
| `SulamaHatti` | alan | alan yok |
| `SuYuzeyi` | alan | `Adi`\* (metin), `SuYuzeyiTip` (`SuYuzeyiTip`) |
| `SulakAlan` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime), `SulakTip`\* (`SulakTip`) |
| `Tarim` | alan | `Emsal`\* (double), `EmsalTip`\* (`DegerTip`), `MinimumIfraz`\* (long), `TarimTip`\* (`TarimTip`), `YapiYuksekligi`\* (double), `YapiYuksekligiTip`\* (`DegerTip`) |
| `TehlikeliTesis` | alan | `Adi`\* (metin), `TehlikeTur` (`TehlikeTur`) |
| `TeknikAltyapi` | alan | `Adi`\* (metin), `AltyapiTur` (`AltyapiTur`) |
| `Terminal` | alan | `TerminalTip`\* (`TerminalTip`) |
| `TmKtkgbAlan` | alan | `Adi`\* (metin), `IlanTarihi`\* (dateTime) |
| `TopluTasimaAktarimAlani` | alan | `Adi`\* (metin) |
| `Tunel` | çizgi | `Genislik`\* (double) |
| `TurizmAlani` | alan | `Adi`\* (metin), `TurizmTip`\* (`TurizmTip`) |
| `UlkeSiniri` | alan | `Adi`\* (metin), `UlkeKod`\* (int) |
| `Yolorta` | çizgi | `YolGenisligi`\* (double), `YolTip`\* (`YolTip`) |
| `YeraltiSuKaynakKoruma` | alan | alan yok |
| `SuUlasimBaglantisi` | çizgi | `Adi` (metin) |
| `AraziKullanimiDevamEttirilerekKorunacakAlanlar` | alan | `AraziKorumaKullanimTip`\* (`AraziKorumaKullanimTip`) |
| `OzelKanunlarlaBelirlenenAlan` | nokta | `Adi`\* (metin), `OzelKanunAlanTip`\* (`OzelKanunAlanTip`) |
| `AfetHizmetAlani` | alan | `AfetHizmetTip`\* (`AfetHizmetTip`) |
| `YolDuzenlemeAlanlari` | alan | `YolDuzenlemeAlanTip`\* (`YolDuzenlemeAlanTip`) |

NİP'in UİP'ten farklı kod listeleri:

| Kod listesi | Değerler |
|---|---|
| `TurizmTip` | `GunubirlikTesisAlani`, `TurizmAlani`, `GolfTurizmAlani` |
| `DigerYolNesneTip` | `TasitYolu`, `Refuj`, `Kaldirim` |
| `MevcutKonutAlaniYogunlukTip` | `CokYuksek601HAUstunde`, `Yuksek301-600HA`, `Orta151-300HA`, `Dusuk51-151HA`, `Seyrek50HAAltinda` |
| `KorumaDerecesi` | `MutlakKorumaAlani`, `KisaMesafeliKorumaAlani`, `OrtaMesafeliKorumaAlani`, `UzunMesafeliKorumaAlani` |
| `RayliHatTip` | `HavaiHat`, `Havaray`, `RayliTopluTasimaHatti` |
| `MudahaleSiniriTip` | `MevcutPlandakiDurumuKorunacakAlanSiniri`, `YenidenDuzenlenecekAlanSiniri`, `SagliklastirmaAlanSiniri` |
| `EkosistemTip` | `FloraFauna`, `EkolojikKoruma`, `AkdenizFoku`, `DenizKaplumbagasi` |
| `DogalKarakterTip` | `Agaclik`, `Taslik`, `Calilik`, `Kayalik`, `Kumul`, `MakilikFundalik`, `SazlikBataklik`, `Diger`, `Tuzla` |
| `DegismeSebepTip` | `resen`, `talep`, `mahkeme`, `itiraz` |
| `KentselDonusumSiniriTip` | `RiskliAlanSiniri`, `RezervYapiAlanSiniri`, `YenilemeAlanSiniri` |
| `DonusumTip` | `TopluKonutAlanlari`, `GecekonduOnlemeBolgesi`, `KentselDonusumProjeAlani` |
| `YolTip` | `ErismeKontrolluKarayoluOtoyol`, `2DereceYol`, `1DereceYol` |
| `DemirTip` | `Demiryolu`, `HizliTrenHatti`, `TriyajAlani` |
| `KarayoluTesisTip` | `GenelOtopark`, `TirKamyonMakinaParkGarajAlani`, `KatliOtoparkAlani`, `ElektrikliAracSarjIstasyonAlani` |
| `TerminalTip` | `AnaIstasyonGar`, `TerminalOtogar`, `RayliTopluTasimaIstasyonu`, `HavaiHatIstasyonu`, `HavarayIstasyonu` |
| `CalismaTip` | `MerkeziIsAlani`, `TicaretAlani`, `TicaretKonutAlani`, `TicaretTurizmAlani`, `TicaretTurizmKonutAlani`, `BelediyeHizmetAlani`, `KamuHizmetAlani`, `KonutDisiKentselCalismaAlani`, `AkaryakitServisIstasyonuAlani`, `SanayiAlani`, `EndustriyelGelismeBolgesi`, `KucukSanayiAlani`, `DepolamaAlani`, `LojistikTesisAlani`, `TopluIsyerleri`, `TarimHayvancilikTesisAlani`, `AskeriAlan`, `1DereceTicaretAlani`, `2DereceTicaretAlani`, `3DereceTicaretAlani`, `PazarAlani`, `SuUrunleriUretimVeYetistirmeTesisi`, `BetonSantrali`, `OSBHizmetDestekAlani`, `TuzlaAlani` |
| `KiyiYapiTip` | `TersaneAlani`, `KonteynerLimani`, `KruvaziyerLimani`, `RoRoLimani`, `YatLimani`, `BalikciBarinagi`, `TekneImalCekekYeri`, `Iskele`, `TekneImalBakimYeri`, `DenizInisRampasi`, `Liman` |
| `KiyiKorumaTip` | `Dalgakiran`, `Kopru`, `Menfez`, `IstinatDuvari`, `Mendirek`, `Mahmuz` |
| `GelismeKonutAlaniYogunlukTip` | `CokYuksek401HAUstunde`, `Yuksek251-400HA`, `Orta121-250HA`, `Dusuk51-120HA`, `Seyrek50HAAltinda` |
| `EgitimTesisTip` | `OzelEgitimAlani`, `EgitimAlani`, `YuksekOgretimAlani` |
| `SaglikTip` | `SaglikTesisAlani`, `OzelSaglikTesisiAlani` |
| `IbadetTip` | `Cami`, `Mescit`, `Kilise`, `Sapel`, `SinagogHavra`, `IbadetAlani` |
| `SosyalKulturelTip` | `SosyalTesisAlani`, `KulturelTesisAlani`, `OzelSosyalAltyapiAlani`, `SporAlani`, `OzelKulturelTesisAlani`, `OzelSporAlani`, `SemtSporAlani`, `OzelSosyalTesisAlani`, `SokakHayvanlariBarinagiAlani` |
| `YesilTip` | `ParkVeYesilAlan`, `PasifYesilAlan`, `RekreasyonAlani`, `FuarPanayirFestivalAlani`, `MesireYeri`, `KentOrmani`, `AgaclandirilacakAlan`, `MezarlikAlani`, `RekreatifAlan`, `MilletBahcesi` |
| `SitTip` | `1DereceArkeolojikSit`, `2DereceArkeolojikSit`, `3DereceArkeolojikSit`, `KesinKorunacakHassasAlan`, `NitelikliDogalKorumaAlani`, `SurdurulebilirKorumaKontrolluKullanimAlani`, `KentselSit`, `1DereceDogalSit`, `2DereceDogalSit`, `3DereceDogalSit`, `TarihiSit`, `KentselArkeolojikSit` |
| `TarimTip` | `Zeytinlik`, `TarimAlani` |
| `AfetTip` | `YapiYasakliAlan`, `TaskinaMaruzAlan`, `AfeteMaruzBolge`, `KentselRiskAlani`, `TsunamiRiskliAlan`, `KutleHareketiRiskliAlan`, `FaySakinimZonuAlani` |
| `EnerjiTip` | `NukleerEnerjiSantralAlani`, `TermikSantralAlani`, `YenilenebilirEnerjiKaynaginaDayaliUretimTesisAlani` |
| `EnerjiTesisTip` | `RegulatorAlani`, `TurbinAlani`, `DogalgazIletimDagitimTesisiAlani`, `YaniciParlayiciPatlayiciMaddeUretimDepoAlani`, `EnerjiDepolamaAlani`, `RafineriAlani`, `RafineriPetroKimyaTesisiAlani`, `YenilenebilirEnerjiKaynaginaDayaliUretimTesisAlani` |
| `EnerjiHatTip` | `PetrolBoruHatti`, `DogalgazBoruHatti` |
| `SuYuzeyiTip` | `Gol`, `Golet`, `NehirDere`, `Baraj`, `Deniz` |
| `YolDuzenlemeAlanTip` | `KavsakDuzenlemeAlani`, `TasitKontrolluBolge`, `YayaBolgesi` |

### 9.6 Şemada olmayan yeni gösterimler

| Gösterim | EK-1'de | PlanGML 1.1.7'de |
|---|---|---|
| Cemevi alanı | Var (RG 22.01.2026, EK-1d) | **Yok**; 14 XSD dosyasının hiçbirinde "cemevi" geçmez |
| Motokurye park alanı | Var (RG 11.05.2023) | **Yok** |
| Elektronik haberleşme altyapı alanı | Var (NİP'e 22.01.2026'da eklendi) | UİP'te var (`EnerjiTesisTip`); NİP'in listesinde yok |
| Tuzla, sınır kapısı, afet lojistik, mania planı, su ulaşım bağlantısı, sokak hayvanları barınağı, kentsel arkeolojik sit | Var (22.01.2026) | Var (1.1.7'de geldi) |

Cemevi ya da motokurye parkı çizen plan PlanGML'e nasıl yazılır sorusunun resmî cevabı bulunmadı: **DOĞRULANAMADI**.

### 9.7 Topoloji, doğruluk ve biçim kuralları [K7]

MPYY'de ve EK-1e'de topoloji kuralı yoktur. Bulunan tek resmî metin ulusal veri standardıdır (TUCBS Arazi Kullanımı v2.0);
kuralları **tavsiye** niteliğindedir.

| Kural | Dayanak |
|---|---|
| Arazi kullanımı nesneleri birbiriyle örtüşmez, aralarında boşluk kalmaz; her kural için uyum yüzdesi bildirilir | §7.1.6, Tavsiye 12 (s. 301) |
| Aynı yerde birden çok çokgen hatadır | §7.1.1 |
| Konum doğruluğu: 1/1.000'de 0,5 m; 1/5.000'de 2,5 m; 1/25.000'de 12,5 m | §7.1.7, Tavsiye 13 (s. 302) |
| Yalnız doğrusal geometri; **yay ve eğri kırık çizgiye çevrilir** | §5.7.1.5, §5.10.1.5 |
| Ondalıkta virgül, yanlış alan türü, `DateTime` olmayan tarih biçim hatasıdır | §7.1.5 |
| İmar adası, planda kentsel işlevi ve yapılaşma koşulu tanımlanan çokgendir | §2.4 |
| Plan süreci değerleri: askıda, devam ediyor, itiraz, yürürlükte, yürürlükte değil | §5.7 |

### 9.8 Açık kaynaklı eklenti şemayı nasıl kurmuş (planx_mpyy_studio) [K13]

Depo, `e32d166b` işlemi (13.11.2026, sürüm 1.0.5) okundu. **Bu bölüm MEVZUAT DEĞİLDİR**; yalnız bir uygulamanın seçimleridir.

- **Resmî şema çalışma alanı:** her PlanGML sınıfı bir tablo, her alan bir sütun, kod listeleri açılır liste. Renkler Bakanlığın
  e-Plan SLD kümesinden (`styles/mpyy_sld`, 519 dosya). Şema tanımı `styles/mpyy_schema.json`; XSD'nin sha256'sını taşır.
- **"Yerel UİP" çalışma alanı** (`forms/yerel_uip/template.json`), belediye pratiğine yakın, az katmanlı düzen:

| Katman | Geometri | Alanlar |
|---|---|---|
| `uip-alanlar` | Çoklu çokgen | `id1`, `ustkonugrup`, `id2`, `uipfonksiyon`, `nizam`, `yanbahce`, `taks`, `kaks`, `onbahce`, `katadedi`, `yencok`, `emsal`, `id3`, `uip_tabaka`, `yapiYaklasmaMesafesi`, `yapiYaklasmaDurumu`, `Tarihilk`, `Tarihson`, `Kullanici`, `AlanM2` |
| `uip_cizgiler` | Çoklu çizgi | `uipfonksiyon`, `yolTipi`, `yolGenislik`, `cepheKalinlik`, `kaldirimGenislik`, `refujGenislik`, `SolSeritSayisi`, `SagSeritSayisi`, `yolGenislik2`, `Kullanici`, `Uzunluk(m)`, `Tarihilk`, `Tarihson` |
| `uip-notasyonlar` | Nokta | `ustkonugrup`, `uipfonksiyon`, `sembolTipi`, `yolGenislik`, `nizam`, `katadedi`, `onbahce`, `yanbahce`, `taks`, `kaks`, `emsal`, `yencok`, `yolTipi` |
| `yapi_yaklasma` | Çizgi | — |
| `uipPolygonTable`, `uipLineTable` | Arama tablosu | `id1`, `ust_konu_grup`, `id2`, `uip_fonksiyon`, `id3`, `uip_tabaka` |

- **"Yerel NİP"**: `alanlar-5000` (`nipfonksiyon`, `AlanHa`, `ALT_SNR`, `UST_SNR`, `ALT_NUFUS`, `UST_NUFUS` …), `cizgiler_5000_v2`,
  `yollar_ve_Adalar_icin_cizgiler`, `yolgenisliksembol` (`YolGenislik`, `YolTamsayi`), `5000_revizyon_planonama_snr`.
- **Nüfus iki sınırlıdır:** NİP alanında en az ve en çok yoğunluk (`ALT_SNR`, `UST_SNR`) ile en az ve en çok nüfus birlikte tutulur.
- 22.01.2026'nın şemada olmayan gösterimlerini ayrı tutar (`resources/mpyy_2026_additions.json`).

CAD tabaka adları (eklentinin arama tablosundan; resmî bir liste değildir):

| Grup kodu ve adı | Sayı | İşlev = tabaka |
|---|---|---|
| 101000 AÇIK VE YEŞİL ALANLAR | 17 | AĞAÇLANDIRILACAK ALAN = `PL_AGACLANDIRILACAK`; ARBORETUM - BOTANİK PARKI = `PL_ARBORETUM_ALANI`; ÇOCUK BAHÇESİ VE OYUN ALANI = `PL_COCUK_BAHCESI`; FUAR, PANAYIR VE FESTİVAL ALANI = `PL_FUAR`; HAYVANAT BAHÇESİ = `PL_HAYVANAT_BAHCESI`; HİPODROM = `PL_HIPODROM`; KENT ORMANI = `PL_KENT_ORMANI`; KORUNACAK BAHÇE = `PL_KORUNACAK_BAHCE`; MESİRE YERİ = `PL_MESIRE_YERI`; MEYDAN = `PL_MEYDAN`; MEZARLIK ALANI = `PL_MEZARLIK`; MİLLET BAHÇESİ = `PL_MILLET_BAHCESI`; PARK = `PL_PARK`; PASİF YEŞİL ALAN = `PL_PASIF_YESIL`; REKREASYON ALANI = `PL_REKREASYON`; REKREAKTİF ALAN = `PL_REKREATIF_ALAN`; BAKI VE SEYİR TERASI = `PL_SEYIR_TERASI` |
| 102000 AFET TEHLİKELİ ALANLAR | 4 | HEYELAN ALANI = `KST_HEYELAN`; ÖNLEMLİ ALAN = `KST_ONLEMLI_ALAN`; TAŞKINA MARUZ ALAN = `KST_TASKIN`; YAPI YASAKLI ALAN = `KST_YAPI_YASAK` |
| 103000 BUGÜNKÜ ARAZİ KULLANIMI DEVAM ETTİRİLEREK KORUNACAK ALANLAR | 11 | AKDENİZ FOKU YAŞAM ALANI = `PL_AKDENIZ_FOKU_YASA`; DENİZ KAPLUMBAĞALARI ÜREME VE KORUMA ALANI = `PL_DENIZ_KAPLM_KORU`; DOĞAL KARAKTERİ KORUNACAK ALAN = `PL_DOGAL_KARKT_KORU`; KUMSAL-PLAJ = `PL_KUMSAL_PLAJ`; MAKİLİK- FUNDALIK ALAN = `PL_MAKI_FUNDA`; MERA ALANI = `PL_MERA_ALANI`; ORGANİK TARIM ALANI = `PL_ORGANIK_TARIM`; ORMAN ALANI = `PL_ORMAN_ALANI`; ÖRTÜ ALTI TARIM ARAZİSİ = `PL_ORTU_ALTI_TARIM`; TARIMSAL NİTELİKLİ ALAN = `PL_TARIMSAL_ALAN`; ZEYTİNLİK ALAN = `PL_ZEYTINLIK_ALAN` |
| 104000 DEMİRYOLLARI | 2 | ANA İSTASYON (GAR) = `PL_ANA_ISTASYON`; ARA İSTASYON = `PL_ARA_ISTASYON` |
| 120000 DENİZYOLLARI | 18 | BALIKÇI BARINAĞI = `PL_BALIKCI_BARINAK`; BARINAK = `PL_BARINAK`; TEKNE İMAL VE ÇEKEK YERİ = `PL_CEKEK_YERI`; DOLFEN/PLATFORM = `PL_DOLFEN_PLATFORM`; GEMİ SÖKÜM YERİ = `PL_GEMI_SOKUM`; DENİZ İNİŞ RAMPASI = `PL_INIS_RAMPA`; İSKELE = `PL_ISKELE`; KIYI KORUMA YAPILARI = `PL_KIYI_KORUMA`; KONTEYNER LİMANI = `PL_KONTEYNER_LIMAN`; KRUVAZİYER LİMANI = `PL_KRUVAZIYER_LIMAN`; MAHMUZ = `PL_MAHMUZ`; MENFEZ = `PL_MENFEZ`; RIHTIM = `PL_RIHTIM`; RO RO LİMANI = `PL_RO_RO_LIMAN`; TEKNE İMAL VE BAKIM YERİ = `PL_TEKNE_IMAL`; TERSANE ALANI = `PL_TERSANE_ALANI`; YAT LİMANI = `PL_YAT_LIMANI`; LİMAN = `YOK` |
| 105000 EĞİTİM TESİSLERİ ALANI | 9 | ANAOKULU ALANI = `PL_ANAOKULU`; HALK EĞİTİM MERKEZİ = `PL_HALK_EGITIM`; İLKOKUL ALANI = `PL_ILKOKUL_ALANI`; LİSE ALANI = `PL_LISE_ALANI`; ORTAOKUL ALANI = `PL_ORTAOKUL_ALANI`; ÖZEL ANAOKULU ALANI = `PL_OZEL_ANAOKULU`; ÖZEL EĞİTİM ALANI = `PL_OZEL_EGITIM`; MESLEKİ VE TEKNİK ÖĞRETİM TESİSİ ALANI = `PL_TEKNIK_OGRETIM`; YÜKSEK ÖĞRETİM ALANI = `PL_YUKSEKOGRETIM` |
| 106000 ENERJI ÜRETİM DAĞITIM VE DEPOLAMA | 13 | AKARYAKIT ÜRÜNLERİ DEPOLAMA ALANI = `PL_AKARYAKIT_DEPO`; DOĞALGAZ / DAĞITIM TESİSİ ALANI = `PL_DOGALGAZ_DAGITIM`; ENERJİ ÜRETİM ALANI = `PL_ENERJI_URETIM`; ELEKTRONİK HABERLEŞME ALTYAPI ALANI = `PL_HABERLESME_ALTYPI`; NÜKLEER ENERJİ SANTRALİ ALANI = `PL_NUKLEER_SANTRAL`; REGÜLATÖR ALANI = `PL_REGULATOR_ALANI`; TERMİK SANTRAL ALANI = `PL_TERMIK_SANTRAL`; TRAFO ALANI = `PL_TRAFO_ALANI`; TÜRBİN ALANI = `PL_TURBIN_ALANI`; YANICI PARLAYICI VE PATLAYICI MADDELER ÜRETİM VE DEPO ALANI = `PL_YANICI_MADDE_DEPO`; YENİLENEBİLİR ENERJİ KAYNAKLARINA DAYALI ÜRETİM TESİSİ ALANI = `PL_YENILENEBILIR_EN`; ENERJİ DEPOLAMA ALANI = `PL_ENERJI_DEPOLAMA`; RAFİNERİ-PETROKİMYA TESİSİ ALANI = `PL_ENERJI_DEPOLAMA` |
| 107000 HAVAYOLLARI | 2 | HAVAALANI/HAVALİMANI = `PL_HAVAALANI`; HELİKOPTER İNİŞ ALANI = `PL_HELIKOPTER_INIS` |
| 108000 İBADET ALANLARI | 5 | CAMİ = `PL_CAMI`; KİLİSE = `PL_KILISE`; MESCİT = `PL_MESCIT`; ŞAPEL = `PL_SAPEL`; SİNAGOG (HAVRA) = `PL_SINAGOG` |
| 109000 KARAYOLLARI | 6 | BİSİKLET PARKI = `PL_BISIKLET_PARKI`; TERMİNAL (OTOGAR) = `PL_OTOGAR`; GENEL OTOPARK ALANI = `PL_OTOPARK`; TIR, KAMYON, MAKİNE PARKI VE GARAJ ALANI = `PL_TIR_PARKI`; KATLI OTOPARK = `YOK`; ELEKTRİKLİ ARAÇ ŞARJ İSTASYONU = `YOK` |
| 110000 KENTSEL ÇALIŞMA ALANLARI | 24 | ASKERİ ALAN = `PL_ASKERI_ALAN`; AKARYAKIT VE SERVİS İSTASYONU ALANI = `PL_BAKIM_AKARYAKIT`; BETON SANTRALİ = `PL_BETON_SANTRALI`; BELEDİYE HİZMET ALANI = `PL_BHA`; DEPOLAMA ALANI = `PL_DEPOLAMA`; ENDÜSTRİYEL GELİŞME BÖLGESİ = `PL_ENDUSTRIYEL_GEL`; İDARİ HİZMET ALANI = `PL_IHA`; İMALATHANE TESİS ALANI = `PL_IMALATHANE`; TİCARET - KONUT ALANI = `PL_KONUT_TICARET`; KÜÇÜK SANAYİ ALANI = `PL_KUCUK_SANAYI`; LOJİSTİK TESİS ALANI = `PL_LOJISTIK_TESIS`; PAZAR ALANI = `PL_PAZAR_ALANI`; RESMİ KURUM ALANI = `PL_RESMI_KURUM`; SANAYİ TESİS ALANI = `PL_SANAYI_TESIS`; SU ÜRÜNLERİ ÜRETİM VE YETİŞTİRME TESİSİ = `PL_SU_URUNLERI`; TARIM VE HAYVANCILIK TESİS ALANI = `PL_TARIM_HAYVANCILIK`; TİCARET-TURİZM-KONUT ALANI = `PL_TIC_TURZM_KNT`; TİCARET ALANI = `PL_TICARET`; T1 TİCARET ALANI = `PL_TICARET_T1`; T2 TİCARET ALANI = `PL_TICARET_T2`; T3 TİCARET ALANI = `PL_TICARET_T3`; TİCARET - TURİZM ALANI = `PL_TICARET_TURIZM`; TOPLU İŞYERLERİ = `PL_TOPLU_ISYERLERI`; TOPTAN TİCARET ALANI = `PL_TOPTAN_TICARET` |
| 111000 KENTSEL TOPLU TAŞIMA GÜZERGAHLARI | 4 | HAVAİ HAT İSTASYONU = `PL_HAVAI`; HAVARAY İSTASYONU = `PL_HAVARAY_ISTASYONU`; RAYLI TOPLU TAŞIMA İSTASYONU = `PL_RAY_ISTASYON`; TOPLU TAŞINIM TÜRLERİ ARASI DEĞİŞİM VE AKTARMA ALANI = `PL_TT_AKTARMA` |
| 112000 KONUT ALANLARI / YERLEŞİM ALANLARI | 2 | GELİŞME KONUT ALANI = `PL_GELISME_KONUT`; YERLEŞİK KONUT ALANI = `PL_KONUT` |
| 113000 KORUNACAK ALANLAR | 29 | 1. DERECE ARKEOLOJİK SİT ALANI = `KA_1DER_ARK_SIT`; 1. DERECE DOĞAL SİT ALANI = `KA_1DER_DGL_SIT`; 2. DERECE ARKEOLOJİK SİT ALANI = `KA_2DER_ARK_SIT`; 2. DERECE DOĞAL SİT ALANI = `KA_2DER_DGL_SIT`; 3. DERECE ARKEOLOJİK SİT ALANI = `KA_3DER_ARK_SIT`; 3. DERECE DOĞAL SİT ALANI = `KA_3DER_DGL_SIT`; EKOLOJİK NİTELİĞİ KORUNACAK ALAN = `KA_EKOLOJIK_KORU`; HASSAS ENDEMİK BİYOTOP ALANI = `KA_ENDEMIK_BIYOTOP`; KORUNMASI GEREKLİ FLORA VE FAUNA ALANI = `KA_FLORA_FAUNA`; KENTSEL SİT ALANI = `KA_KENTSEL_SIT`; KESİN KORUNACAK HASSAS ALAN = `KA_KESIN_KOR_HAS`; NİTELİKLİ DOĞAL KORUMA ALANI = `KA_NITELIKLI_DOG_KOR`; ÖÇK BÖLGESİ HASSAS ALAN (A) = `KA_OCK_A`; ÖÇK BÖLGESİ HASSAS ALAN (B) = `KA_OCK_B`; ÖÇK BÖLGESİ HASSAS ALAN (C) = `KA_OCK_C`; ÖZEL ÇEVRE KORUMA BÖLGESİ (ÖÇK) = `KA_OZEL_CEVRE_KORUMA`; SÜRDÜRÜLEBİLİR KORUMA VE KONTROLLÜ KULLANIM ALANI = `KA_SURDURULEBILIR_KO`; TABİATI KORUMA ALANI = `KA_TABIATI_KORUMA`; TARİHİ SİT ALANI = `KA_TARIHI_SIT`; ULUSLARARASI SÖZLEŞMELERLE BELİRLENEN KORUMA ALAN SINIRI = `KA_ULUSLARARASI_KOR`; YABAN HAYATI KORUMA VE GELİŞTİRME ALANI = `KA_YABAN_HAYATI_KORU`; YÖRESEL MİMARİ ÖZELLİKLERİ KORUNACAK ALAN = `KA_YOR_MIMARI_KORU`; MİLLİ PARK = `PL_MILLI_PARK`; TABİAT PARKI ALANI = `PL_TABIAT_PARKI`; TESCİLLİ ANIT YAPI = `TESCILLI_ANIT_YAPI`; TESCİLLİ BİNA = `TESCILLI_BINA`; TESCİLLİ PARSEL = `TESCILLI_PARSEL`; TESCİLLİ TABİAT VARLIĞI = `TESCILLI_TAB_VARLIGI`; SİT ETKİLEŞİM GEÇİŞ ALANI SINIRI = `SNR_SEG` |
| 114000 ÖZEL KANUNLARLA BELİRLENEN ALAN VE SINIRLAR | 13 | ASKERİ YASAK VE GÜVENLİK BÖLGESİ = `KST_ASKERI_YASAK`; ENDÜSTRİ BÖLGESİ = `PL_ENDUSTRI_BOL`; ORGANİZE SANAYİ BÖLGESİ = `PL_OSB`; SERBEST BÖLGE = `PL_SERBEST_BOLGE`; TEKNOLOJİ GELİŞTİRME BÖLGESİ = `PL_TGB`; BOĞAZİÇİ GERİ GÖRÜNÜM BÖLGESİ SINIRI = `SNR_BOGAZ_GERI_GOR`; BOĞAZİÇİ ÖN GÖRÜNÜM BÖLGESİ SINIRI = `SNR_BOGAZ_ON_GOR`; BOĞAZİÇİ ETKİLENME BÖLGESİ SINIRI = `SNR_BOGAZICI_ETKILNM`; DİĞER ÖZEL KANUNLARLA BELİRLENEN ALAN SINIRLARI = `SNR_DIGER_OZL`; GECEKONDU ÖNLEME BÖLGESİ SINIRI = `SNR_GOB`; TOPLU KONUT ALANI SINIRI = `SNR_TKA`; TURİZM MERKEZİ/KÜLTÜR VE TURİZM KORUMA VE GELİŞİM ALT BÖLGE SINIRI = `SNR_TURIZM_KORUMA`; SAHİL ŞERİDİ = `SNR_SAHIL_SERIDI` |
| 115000 SAĞLIK TESİSLERİ ALANI | 4 | AİLE SAĞLIĞI MERKEZİ = `PL_AILE_SAGL_MER`; HASTANE = `PL_HASTANE`; ÖZEL SAĞLIK TESİSİ ALANI = `PL_OZEL_SAGLIK_TES`; SAĞLIK TESİSİ ALANI = `PL_SAGLIK_TESISI` |
| 116000 SOSYAL VE KÜLTÜREL TESİS ALANI | 15 | AÇIK SPOR TESİSİ ALANI = `PL_ACIK_SPOR_TES`; KAPALI SPOR TESİSİ ALANI = `PL_KAPALI_SPOR_TES`; KONGRE VE SERGİ MERKEZİ ALANI = `PL_KONGRE_SERGI`; KREŞ, GÜNDÜZ BAKIMEVİ = `PL_KRES_BAKIMEVI`; KÜLTÜREL TESİS ALANI = `PL_KULTUREL_TESIS`; ÖZEL AÇIK SPOR TESİSİ ALANI = `PL_O_ACIK_SPOR_TES`; ÖZEL KAPALI SPOR TESİSİ ALANI = `PL_O_KAPALI_SPOR_TES`; ÖZEL KREŞ, GÜNDÜZ BAKIMEVİ = `PL_O_KRES_BAKIMEVI`; ÖZEL KÜLTÜREL TESİS ALANI = `PL_O_KULTUREL_TESIS`; ÖZEL SOSYAL TESİS ALANI = `PL_OZEL_SOSYAL_TESIS`; ÖZEL YURT ALANI = `PL_OZEL_YURT_ALANI`; ŞEFKAT EVLERİ ALANI = `PL_SEFKAT_EVI`; SOSYAL TESİS ALANI = `PL_SOSYAL_TESIS`; YAŞLI BAKIMEVİ ALANI = `PL_YASLI_BAKIMEVI`; YURT ALANI = `PL_YURT_ALANI` |
| 117000 SU - ATIKSU VE ATIK SİSTEMLERİ | 9 | ATIKSU TESİSLERİ ALANI (ARITMA, TERFİ MERKEZİ) = `PL_ATIKSU_TESISI`; İÇME SUYU TESİSLERİ ALANI (DEPOLAMA, ARITMA, TERFİ MERKEZİ) = `PL_ICME_SUYU_TESIS`; KATI ATIK TESİSLERİ ALANI (BOŞALTMA, BERTARAF, İŞLEME, TRANSFER VE DEPOLAMA) = `PL_KATI_ATIK_TESISI`; SU KAYNAKLARI TOPLAMA YERİ (KAPTAJ ALANI) = `PL_SU_KAY_TOPLAMA`; SU YÜZEYİ = `PL_SU_YUZEYI`; TEHLİKELİ ATIK TESİSLERİ ALANI (BERTARAF VE DEPOLAMA) = `PL_TEHLIKELI_ATIK_TE`; TEKNİK ALTYAPI ALANI = `PL_TEKNIK_ALTYAPI`; YAPAY ADA = `PL_YAPAY_ADA`; ATIK GERİ KAZANIM TESİSLERİ ALANI = `YOK` |
| 118000 TURİZM ALANLARI | 14 | APART OTEL ALANI = `PL_APART_OTEL`; GOLF ALANI = `PL_GOLF_ALANI`; GÜNÜBİRLİK TESİS ALANI = `PL_GUNUBIRLIK_TESIS`; HOSTEL ALANI = `PL_HOSTEL_ALANI`; KAMPİNG ALANI = `PL_KAMPING_ALANI`; KIŞ SPORLARI VE KAYAK TESİSİ ALANI = `PL_KIS_SPORLARI`; MOTEL ALANI = `PL_MOTEL_ALANI`; OTEL ALANI = `PL_OTEL_ALANI`; PANSİYON ALANI = `PL_PANSIYON_ALANI`; SAĞLIK ODAKLI TATİL KÖYÜ = `PL_SAGLIK_TATIL_KOYU`; TATİL KÖYÜ ALANI = `PL_TATIL_KOYU`; TERMAL TURİZM ALANI = `PL_TERMAL_TURIZM`; GOLF TURİZMİ = `YOK`; EKOTURİZM/KIRSAL TURİZM = `YOK` |
| 119000 YAPI SINIRLAMASI GETİRİLEREK KORUNACAK ALANLAR | 25 | BORU HATTI KORUMA KUŞAĞI = `KST_BORU_HATTI_KORU`; DEMİRYOLLARI KORUMA KUŞAĞI = `KST_DEMIRYOLU_KORU`; ENERJİ NAKİL HATTI KORUMA KUŞAĞI = `KST_ENERJI_NAKIL_HAT`; HAVA ALANI HAVA KORİDORU = `KST_HAVA_KORIDORU`; HAVAALANI/HAVALİMANI KORUMA KUŞAĞI = `KST_HAVAALANI_KORUMA`; İÇME SUYU ANA İLETİM HATTI KORUMA KUŞAĞI = `KST_ICME_SUYU_KORU`; JEOTERMAL KORUMA KUŞAĞI = `KST_JEOTERMAL_KORU`; KARAYOLLARI YOL KENARI KORUMA KUŞAĞI = `KST_KARAYOLU_KORUMA`; İÇME VE KULLANMA SUYU KISA MESAFELİ KORUMA ALANI = `KST_KORUMA_KISA`; İÇME VE KULLANMA SUYU MUTLAK KORUMA ALANI = `KST_KORUMA_MUTLAK`; İÇME VE KULLANMA SUYU ORTA MESAFELİ KORUMA ALANI = `KST_KORUMA_ORTA`; İÇME VE KULLANMA SUYU UZUN MESAFELİ KORUMA ALANI = `KST_KORUMA_UZUN`; NÜKLEER ENERJİ ÜRETİM ALANI KORUMA KUŞAĞI = `KST_NUKLEER_EN_KORU`; SAĞLIK KORUMA BANDI = `KST_SAGLIK_KORUMA`; SU KANALLARI KORUMA KUŞAĞI = `KST_SU_KANAL_KORUMA`; SULAK ALAN BÖLGESİ = `KST_SULAK_ALAN_BOLGE`; SULAK ALAN EKOLOJİK ETKİLENME BÖLGESİ = `KST_SULAK_EKO_ETKI`; SULAK ALAN MUTLAK KORUMA BÖLGESİ = `KST_SULAK_MUTLAK`; SULAK ALAN ÖZEL HÜKÜM BÖLGESİ = `KST_SULAK_OZEL_HUKUM`; SULAK ALAN TAMPON BÖLGESİ = `KST_SULAK_TAMPON`; YANICI PARLAYICI VE PATLAYICI MADDELER KORUMA KUŞAĞI = `KST_YANICI_PATLAYICI`; YER ALTI SU KAYNAKLARI KORUMA KUŞAĞI = `KST_YERALTI_SUYU_KOR`; YER ALTI SU KAYNAKLARI KORUMA ALANLARI = `KST_YSK_KORUMA_ALANI`; SULAK ALAN SINIRI = `SNR_SULAK_ALAN`; TÜNEL ETKİ ALANI = `YOK` |
| 121000 İDARİ SINIRLAR | 7 | BELEDİYE SINIRI = `SNR_BELEDIYE`; İL SINIRI = `SNR_IL`; İLÇE SINIRI = `SNR_ILCE`; KÖY SINIRI = `SNR_KOY`; MAHALLE SINIRI = `SNR_MAHALLE`; MÜCAVİR ALAN SINIRI = `SNR_MUCAVIR`; ÜLKE SINIRI = `SNR_ULKE` |
| 122000 PLANLAMA SINIRLARI | 7 | ETAPLAMA SINIRI = `SNR_ETAPLAMA`; İMAR HAKKI AKTARIM ALANI SINIRI = `SNR_IMAR_HAKKI_AKT`; KENTSEL TASARIM PROJESİ SINIRI = `SNR_KENTSEL_TASARIM`; ÖZEL PROJE ALANI SINIRI = `SNR_OZEL_PROJE_ALANI`; PLAN DEĞİŞİKLİĞİ ONAMA SINIRI = `SNR_PLAN_DEGISIKLIGI`; PLAN ONAMA SINIRI = `SNR_PLANONAMA`; YAPI YAKLAŞMA SINIRI = `SNR_YAPIYAK` |
| 123000 SOSYAL ALT YAPI ALANLARI | 1 | SOKAK HAYVANLARI BARINAĞI ALANI = `YOK` |
| 104000 DEMİRYOLLARI | 3 | DEMİRYOLU = `HAT_DEMIRYOLU`; HIZLI TREN HATTI = `HAT_HIZLI_TREN`; KATAR DÜZENLEME (TRİYAJ) ALANI = `HAT_TRIYAJ` |
| 120000 DENİZYOLLARI | 1 | DENİZ ULAŞIM BAĞLANTISI = `SNR_DENIZ_ULASIM` |
| 106000 ENERJI ÜRETİM DAĞITIM VE DEPOLAMA | 6 | AKARYAKIT BORU HATTI = `HAT_AKARYAKIT_BORU`; BORU HATTI = `HAT_BORU_HATTI`; CEBRİ BORU HATTI = `HAT_CEBRI_BORU`; DOĞALGAZ BORU HATTI = `HAT_DOGALGAZ`; ENERJİ NAKİL HATTI = `HAT_ENERJI_NAKIL_HAT`; İLETİM TÜNELİ = `HAT_ILETIM_TUNELI` |
| 111000 KENTSEL TOPLU TAŞIMA GÜZERGAHLARI | 3 | HAVAİ HAT = `HAT_HAVAI`; HAVARAY = `HAT_HAVARAY`; RAYLI TOPLU TAŞIMA HATTI = `HAT_RAYLI_TOPLU_TAS` |
| 114000 ÖZEL KANUNLARLA BELİRLENEN ALAN VE SINIRLAR | 2 | KIYI KENAR ÇİZGİSİ = `SNR_KIYI_KENAR`; SAHİL ŞERİDİ = `SNR_SAHIL_SERIDI` |
| 132000 YAPI DÜZENİ VE YOĞUNLUKLARI | 5 | İFRAZ HATTI = `HAT_IFRAZ`; KADEME HATTI = `HAT_KADEME`; KORUNAN CEPHE ÇİZGİSİ = `YOK`; DÜZELTİLEN CEPHE ÇİZGİSİ = `YOK`; ÖNERİLEN CEPHE ÇİZGİSİ = `YOK` |
| 117000 SU - ATIKSU VE ATIK SİSTEMLERİ | 4 | İÇME SUYU ANA HATTI = `HAT_ANA_ICME_SUYU`; ATIK SU DERİN DENİZ DEŞARJ HATTI = `HAT_ATIKSU_DESARJ`; ATIK SU ANA KOLLEKTÖRÜ = `HAT_ATIKSU_KOLLEKTOR`; SOĞUTMA SUYU ALMA HATTI = `HAT_SOGUTMA_SUYU` |
| 119000 YAPI SINIRLAMASI GETİRİLEREK KORUNACAK ALANLAR | 2 | MANİA PLANI = `SNR_MANIA_PLAN`; HAVAALANI HAVA KORİDORU = `KST_HAVA_KORIDORU` |
| 130000 ÖZEL ÇİZGİLER | 2 | ADAKENARI = `ADAKENARI`; KALDIRIM = `KALDIRIM` |
| 133000 KARAYOLLARI | 5 | ERİŞME KONTROLLÜ KARAYOLU (OTOYOL) = `HAT_OTOYOL`; BÖLÜNMÜŞ TAŞIT YOLU = `YOK`; TAŞIT YOLU = `YOK`; BİSİKLET YOLU = `YOK`; YAYA YOLU VE BÖLGESİ = `YOK` |

`YOK`: eklentinin tablosunda tabaka adı verilmemiş satır. NİP tablosunda 169 işlev vardır (`forms/yerel_nip/lookups.json`).

**Eklentinin mevzuatta karşılığı olmayan kabulleri** (kopyalanmamalı):

| Kabul | Nerede | Mevzuat ne der |
|---|---|---|
| Konut başına 100 m², hane 3,2 kişi, öntanımlı KAKS 1,2 ve TAKS 0,35 | `core/capacity_engine.py` | MPYY'de yok |
| Karma kullanımda %60 konut | `core/capacity_engine.py` | m.21/10: oran yazılmamışsa en fazla %30 |
| 1/1.000 pafta 500 × 500 m, 1/5.000 pafta 2.500 × 2.000 m | `core/pafta_index.py` | Pafta bölümlemesi coğrafi bölümlemedir (10.1) |

Eklentinin denetimleri (fikir olarak): geçersiz geometri; parsel örtüşmesi > 0,05 m²; yapının parsel dışına taşması > 0,1 m²;
çekme mesafesi ihlali > 0,5 m²; "Yençok: Serbest" yazılması; m.31–35'in belge ve tarihleri (`core/qc_engine.py`,
`core/plan_submission.py`).

---

## 10. Pafta ve teslim

### 10.1 Pafta bölümlemesi, boyut ve kenar bilgisi

**MPYY pafta bölümlemesini, boyutunu ve başlık düzenini düzenlemez.** Plan onaylı halihazır üzerine çizildiği için (m.21/1) pafta
düzeni halihazırın düzenidir: Büyük Ölçekli Harita ve Harita Bilgileri Üretim Yönetmeliği (BÖHHBÜY) [K11].

| Konu | Kural | Dayanak [K11] |
|---|---|---|
| Bölümleme | 1/5.000 ülke paftası esas. Kenarlar ikiye bölünerek 1/5.000 → dört 1/2.000; 1/2.000 → dört 1/1.000; 1/1.000 → dört 1/500 | m.73/1 |
| Adlandırma | 1/5.000: `G25-d-01-d`; 1/2.000: `G25-d-01-d-1`; 1/1.000: `G25-d-01-d-1-a`; 1/500: `G25-d-01-d-1-a-2` | m.73/2, ek-9 |
| Köşe koordinatı | Paftalar **kareler ağına paralel dikdörtgen değildir**; köşeleri coğrafi bölümlemeden gelir (ek-9 örneğinde her köşenin Y ve X'i farklıdır) | ek-9 |
| Pafta boyutu | 70 cm × 90 cm | m.75 |
| Kareler ağı | 100 mm aralık; kesim noktaları 5 mm artı, kenar çizgisi 0,18 mm | m.77/1-a, b |
| Pafta numarası | Üst kenarın 10 mm yukarısında, ortada, 7 mm yazı | m.77/1-c |
| Komşu pafta numarası | 3 mm yazı, kenarın 3 mm dışında, ortada | m.77/1-ç |
| Koordinat yazısı | X değerleri sol boşlukta, Y değerleri alt boşlukta, 2,5 mm | m.77/1-d |
| Komşu pafta indeksi | Sol üstte 30 × 40 mm; paftanın adı da yazılır | m.77/1-e, ek-10 |
| Datum bilgisi | Sol altta elipsoit, datum, başlangıç epoğu, projeksiyon | m.78/1-j |

1/1.000 paftanın büyüklüğü (HESAP, ek-9'daki örnekten): `G25-d-01-d-1-a` için kuzey-güney kenarı yaklaşık 694 m, doğu-batı kenarı
yaklaşık 528 m. Boylamda 22,5″, enlemde 22,5″ dilime uyar; doğu-batı kenarı enleme göre değişir.

### 10.2 Plan paftasının yüzü ve lejant

| Öğe | Kural | Dayanak [K1] |
|---|---|---|
| PİN, onay tarihi ve sayısı, mühür | Kesinleşen her paftanın önyüzünde zorunlu | m.32/6 |
| Müellif imzası | İmzasız plan karar merciine sunulamaz | m.31/3 |
| Lejant (gösterim) | Ekler EK-1a…1e'ye uygun; ilan edilmeyen gösterim kullanılamaz | m.10/2, 10/3 |
| Plan notları | Pafta, gösterim, not ve rapor bir bütündür | m.7/1-b |
| Plan adı | MPYY'de yazım kuralı yok. PlanGML'de `PlanAdi` ve `Pin` zorunlu alandır; ad onaydaki resmî addır | [K5]; TUCBS §5.10 [K7] |

Paftada başlık kutusu, kuzey oku, ölçek çubuğu ve lejantın yeri için MPYY'de kural bulunmadı.

### 10.3 Plan raporu (m.9) [K1]

Planın türüne, ölçeğine ve kapsamına göre: vizyon, amaç, hedef ve stratejiler; koruma-kullanma esasları; alan kullanım kararları;
yoğunluk ve yapılaşma esasları; uygulama ilkeleri ve eylem planları; açık ve yeşil alan sistemi; ulaşım; erişilebilirlik;
gerektiğinde koruma, sağlıklaştırma ve yenileme alanlarının etaplaması; **alan kullanım dağılımı tablosu**; doğal afet
tehlikeleri ve varsa kentsel riskler için önlemler (m.9/2). Plan değişikliğinde gerekçeyi ve gereklilik analizini anlatan rapor
zorunludur (m.9/4). Araştırma sonuçları ayrı rapor olabilir (m.9/3).

Alan kullanım dağılımı tablosunun **sütunlarını MPYY belirlemez.** Denetim için gereken sütunlar EK-2'den çıkar (benim önerim):
kullanım adı, alan (m² ve ha), toplam içindeki oran (%), kişi başına m², EK-2 asgarisi, fark.

### 10.4 Onay ve teslim süreci [K1]

| Adım | Süre ya da kural | Dayanak |
|---|---|---|
| Eksik belge | 30 gün içinde tamamlanmak üzere iade | m.31/1 |
| Sunulamayacak teklif | Plan paftası, notu, raporu ya da müellif imzası yoksa | m.31/3 |
| Maliki bulunamayan alan | Planlanan alanın %20'sini aşamaz | m.31/4 |
| PİN | Onaydan önce | m.32/2 |
| Onay | Notlar, rapor ve ekler paftayla birlikte onaylanmış sayılır | m.32/5 |
| İlan | Onaydan sonra en geç 15 iş günü içinde, 30 gün askıda ve internet sayfasında | m.33/1 |
| Plan değişikliğinin duyurusu | Muhtarlık panosunda ve değişiklik alanında en az 2 tabelayla, 30 gün | İmar Kanunu m.8/b [K9] |
| İtiraz | Askı süresinde; süre dolunca en geç 30 gün içinde karar merciine, orada en geç 30 gün içinde karar | m.33/4, 33/5 |
| Kesinleşme | İtiraz yoksa askı sonunda; itiraz reddedilirse ret kararı tarihinde | m.33/4 |
| Bakanlığa gönderme | Kesinleşmeden sonra en geç 15 gün; CBS ortamında, Bakanlığın veri yapısında | m.34/4, 35/2 |
| İmar uygulaması | UİP kesinleşmeden yapılamaz | m.32/1 |

**Organize sanayi bölgesi (OSB) planları ayrı bir şartnameye bağlıdır:** "OSB İmar Planı Şartnamesi" (Sanayi ve Teknoloji Bakanlığı;
kabul ve yürürlük 01.06.2020, Resmî Gazete dışında yayımlanmış). Bakanlığın adresi (sanayi.gov.tr) isteği reddettiği için metin
okunamadı. Arama özetinde 1/1.000 paftaların ITRF'te, ayrı dosyalarda teslim edildiği ve bütünleşik bir bilgi paftası istendiği
yazıyor: **DOĞRULANAMADI**.

---

## 11. Programın denetleyebileceği kurallar

Yukarıdaki maddelerden, bir çizim denetimine dönebilecek olanlar. "Hata" mevzuatın kesin sözüne, "uyarı" takdire bağlı ya da
"takriben" olan kurala dayanır; ayrım benim önerimdir.

| Denetim | Düzey | Dayanak |
|---|---|---|
| EK-2'nin her satırında m²/kişi yeterli mi (nüfus grubu ilçe projeksiyonundan) | Hata | m.11/1; EK-2 Açıklama 1 |
| DOP'a tabi açık ve yeşil alan ≥ 10 m²/kişinin %75'i | Hata | EK-2 Açıklama 9 |
| Tesis alanı ≥ asgari birim alan | Uyarı (m.11/3 ve Açıklama 13 istisnası var) | EK-2 |
| Gelişme alanında yaya yolu ≥ 3,00 m, trafik yolu ≥ 10,00 m | Hata (gelişme), uyarı (yerleşik) | m.26/6-c |
| Parsel ≥ 7,00 m'lik bir yola cepheli | Hata | m.26/6-c |
| Yeni planda ayrılmış bisiklet yolu ve bisiklet park istasyonu var; genişliği ≥ 1,30 m + emniyet mesafesi | Hata | Bisiklet Yolları Yönetmeliği m.4/5, 4/8 [K15] |
| Çıkmaz yolun ucunda geri dönüş kurbu var | Hata (ölçü kullanıcıdan) | m.26/6-ç |
| Yol boyunca genişlik ve şerit sayısı sürekli | Hata (değişiklikte) | m.26/6-a |
| Kat artışında K ≥ (Y1 + Y2)/2 + 7,00 | Hata (değişiklikte) | m.26/5-b |
| Donatı erişim mesafesi | Uyarı | m.12 |
| Karma kullanımda konut oranı yazılı; yoksa %30 ile hesap | Uyarı | m.21/10 |
| Yapılaşma koşulu eksik ada (nizam, TAKS ya da KAKS/emsal, yükseklik, yaklaşma mesafesi) | Hata | m.24/4 |
| "Yençok: serbest" | Hata (dört istisna dışında) | İmar Kanunu m.8/b |
| Kullanım alanları örtüşmüyor, plan sınırı içinde boşluk yok | Hata | TUCBS §7.1.6 (tavsiye) |
| Yalnız EK-1 gösterimi kullanılmış | Hata | m.10/3 |
| Çok küçük ve parçalı ada | Uyarı (eşik kullanıcıdan) | m.21/14 |
| Kaldırılan donatıya eşdeğer alan | Hata (değişiklikte) | m.26/3-b |
| Kaldırılan yolun DOP toplamı | Hata (değişiklikte) | m.26/3-c |
| Parsel bazında yoğunluk ya da kat artışı | Hata (değişiklikte) | İmar Kanunu ek m.8 |
| PlanGML'in zorunlu alanları dolu, kodlar listede | Hata | XSD [K5] |
| Yaylar kırık çizgiye çevrilmiş | Dışa aktarmada kendiliğinden | TUCBS §5.10.1.5 |

---

## 12. Şaşırtıcı bulgular

1. EK-2 2017'den beri değişmedi; 2021'de MPYY değişikliği hiç olmadı. 2026 değişikliği yalnız gösterimleri ve kültürel tesis
   tanımını değiştirdi.
2. MPYY imar adasını, yapı yaklaşma mesafesini, TAKS'ı ve parkı tanımlamaz; nüfus formülü de vermez.
3. Asgari yol genişlikleri yeni plan maddesinde değil, plan **değişikliği** maddesindedir (m.26/6-c).
4. Yapılaşma koşulunun resmî simgesi dairedir, çarpı değildir; arka bahçenin simgesi de PlanGML alanı da yoktur.
5. PlanGML'de ada ve parsel sınıfı yoktur; yol, genişliği yazılı orta çizgidir. Bu, yolu eksenden üreten bir araçla doğrudan uyumludur.
6. Cemevi ve motokurye parkı yürürlükte olan gösterimlerdir, ama PlanGML 1.1.7'de karşılıkları yoktur.
7. Resmî eklerin renkleri dört yerde birbiriyle çelişir (8.7).
8. EK-2'nin nüfus gruplarında 500.001–500.999 arası tanımsızdır.
9. MPYY bisiklet yolunu yalnız "esas" sayar, ama Bisiklet Yolları Yönetmeliği plansız alanın yeni planında ayrılmış bisiklet yolunu
   **zorunlu** kılar ve planda gösterilecek en az genişliği verir (3.2).

---

## 13. Doğrulanamayanlar ve okunamayan kaynaklar

| Konu | Durum |
|---|---|
| Demiryolu kenarı yapı yaklaşma mesafesi | **DOĞRULANAMADI**; aramada metre veren bir mevzuat bulunmadı |
| OSB İmar Planı Şartnamesi'nin pafta ve teslim hükümleri | **DOĞRULANAMADI**; sanayi.gov.tr isteği reddetti, abonelikli kopya yalnız künyeyi gösterdi |
| Şehir içi çift yönlü ayrılmış bisiklet yolunun en az genişliği | **DOĞRULANAMADI**; yönetmeliğin ekinde kendi kesiti yok (3.2) |
| Cemevi ve motokurye parkının PlanGML'e nasıl yazılacağı | **DOĞRULANAMADI**; şemada yok, açıklama bulunmadı |
| "M" ile başlayan PlanGML şemalarının amacı | **DOĞRULANAMADI** |
| e-Plan kullanıcı kılavuzu (V1.0, V2.0) | Barındıran adres açılmadı; içeriği okunmadı |
| Bakanlığın dosya sunucusu (webdosya.csb.gov.tr): e-Plan uzmanlık tezi, ek PDF'leri | Sertifikası doğrulanamadı; denetim kapatılmadı, dosyalar okunmadı |
| cbs.csb.gov.tr e-Plan sayfası | Sunucu hatası (500) |
| RG 18.09.2020/31248 mükerrer, karar eki | 10 MB sınırını aştı; varlığı Bakanlık duyurusundan ve TUCBS listesinden doğrulandı [K14] |
| 2022, 2023 ve 2024 değişikliklerinin kendi Resmî Gazete metinleri | İkincil kopyadan okundu; konsolide resmî metindeki "Değişik" ve "Ek" notlarıyla uyumlu |
| Çarpı biçimli yapı düzeni gösterimi | Yürürlükteki EK-1'de yok |
| Çıkmaz yol dönüş kurbunun yarıçapı | MPYY vermez |
| EK-1'deki simge resimlerinin tamamı | EK-1d'nin yapı düzeni ve yol simgelerine bakıldı; öbür simge resimleri tek tek incelenmedi |

---

## 14. Kaynaklar (hepsi 16.12.2026'da okundu)

Birincil resmî kaynaklar:

| No | Kaynak | Adres |
|---|---|---|
| K1 | Mekânsal Planlar Yapım Yönetmeliği, yürürlükteki birleştirilmiş metin (RG 14.06.2014/29030; son değişiklik 22.01.2026/33145) | https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.19788.pdf (sayfası: https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19788&MevzuatTur=7&MevzuatTertip=5) |
| K2 | Yönetmeliğin ekleri: EK-1a, 1b, 1c, 1ç, 1d, 1e, EK-2 | https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.19788-ek.zip |
| K3 | RG 17.05.2017/30069: değişiklik metni ve EK-2'nin basılı hâli | https://www.resmigazete.gov.tr/eskiler/2017/05/20170517-2.htm , https://www.resmigazete.gov.tr/eskiler/2017/05/20170517-2-1.pdf |
| K4 | RG 22.01.2026/33145 değişikliği ve Bakanlık duyurusu | https://www.resmigazete.gov.tr/eskiler/2026/01/20260122-2.htm (bu sayfanın çıktısı şuradan okundu: https://www.etonet.org.tr/uploads/cf/d12b933bc5.pdf); https://mpgm.csb.gov.tr/mekansal-planlar-yapim-yonetmeligi-degisikligi-22-ocak-2026-duyuru-469824 |
| K5 | PlanGML XSD paketi 1.1.7 (Çevre, Şehircilik ve İklim Değişikliği Bakanlığı) | https://eplan.csb.gov.tr/e-plan/doc/planGMLShema_1_7.zip |
| K6 | e-Plan GML doğrulama sayfası | https://eplan.csb.gov.tr/e-plan/html/validateGML.html |
| K7 | TUCBS Arazi Kullanımı Teması Veri Tanımlama Dokümanı, sürüm 2.0 | https://tucbs.gov.tr/wp-content/uploads/2026/01/TUCBS_AK_v2.pdf |
| K8 | Bakanlık CBS Genel Müdürlüğü, elektronik imza platformu çalışma heyeti raporu, Temmuz 2024 | https://tucbs.gov.tr/wp-content/uploads/2025/01/Calisma-Heyeti_CBS_ElktImza_Platform.pdf |
| K9 | 3194 sayılı İmar Kanunu | https://www.mevzuat.gov.tr/MevzuatMetin/1.5.3194.pdf |
| K10 | Planlı Alanlar İmar Yönetmeliği (PAİY), son değişiklik RG 01.07.2026/33297 | https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.23722.pdf |
| K11 | Büyük Ölçekli Harita ve Harita Bilgileri Üretim Yönetmeliği (BKK 30.04.2018, 2018/11962) | https://www.mevzuat.gov.tr/MevzuatMetin/21.5.201811962.pdf |
| K12 | Karayolları Kenarında Yapılacak ve Açılacak Tesisler Hakkında Yönetmelik | https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.4702.pdf |
| K14 | Bakanlık duyurusu: PlanGML için belirlenen standartlar (RG 18.09.2020/31248 mükerrer) | https://akillisehirler.csb.gov.tr/2020/09/21/mekansal-planlarda-akilli-plan-verisi-gml-kullanimi-icin-belirlenen-standartlar-resmi-gazetede-yayimlandi/ |
| K15 | Bisiklet Yolları Yönetmeliği (RG 12.12.2019/30976) ve ekleri | https://www.resmigazete.gov.tr/eskiler/2019/12/20191212-1.htm ; ekleri https://www.resmigazete.gov.tr/eskiler/2019/12/20191212-1-1.pdf |

Mevzuat olmayan ve ikincil kaynaklar:

| No | Kaynak | Adres |
|---|---|---|
| K13 | planx_mpyy_studio, açık kaynaklı eklenti; `e32d166b` işlemi (13.11.2026) | https://github.com/YusufEminoglu/planx_mpyy_studio |
| — | 2022 değişikliğinin metni (İKİNCİL) | lexpera.com.tr |
| — | 2023 ve 2024 değişikliklerinin metni (İKİNCİL) | alomaliye.com |

[K1]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.19788.pdf
[K2]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.19788-ek.zip
[K3]: https://www.resmigazete.gov.tr/eskiler/2017/05/20170517-2-1.pdf
[K4]: https://www.resmigazete.gov.tr/eskiler/2026/01/20260122-2.htm
[K5]: https://eplan.csb.gov.tr/e-plan/doc/planGMLShema_1_7.zip
[K6]: https://eplan.csb.gov.tr/e-plan/html/validateGML.html
[K7]: https://tucbs.gov.tr/wp-content/uploads/2026/01/TUCBS_AK_v2.pdf
[K8]: https://tucbs.gov.tr/wp-content/uploads/2025/01/Calisma-Heyeti_CBS_ElktImza_Platform.pdf
[K9]: https://www.mevzuat.gov.tr/MevzuatMetin/1.5.3194.pdf
[K10]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.23722.pdf
[K11]: https://www.mevzuat.gov.tr/MevzuatMetin/21.5.201811962.pdf
[K12]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.4702.pdf
[K13]: https://github.com/YusufEminoglu/planx_mpyy_studio
[K14]: https://akillisehirler.csb.gov.tr/2020/09/21/mekansal-planlarda-akilli-plan-verisi-gml-kullanimi-icin-belirlenen-standartlar-resmi-gazetede-yayimlandi/
[K15]: https://www.resmigazete.gov.tr/eskiler/2019/12/20191212-1.htm
