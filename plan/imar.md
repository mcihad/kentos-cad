# KentOS İmar planı: yoldan adaya, adadan analize

Belge tarihi: **16 Aralık 2026**. Sürüm: **taslak 1**. Karar: [ADR 9255](../docs/adr/9255-zoning-plan-drawn-from-its-roads.md).
Araştırma (16 Aralık 2026'da okunan kaynaklarla; değerlerin dayanağı oradadır):
[mekânsal planlar](../docs/research/2026-12-16-imar-plani-mekansal-planlar.md) (MPYY, ekleri, e-Plan),
[imar, DOP ve harita](../docs/research/2026-12-16-imar-plani-imar-dop-harita.md) (PAİY, 3194/18, AADHY, TKGM 2025/4,
BÖHHBÜY, otopark), [geometri ve hesaplar](../docs/research/2026-12-16-imar-plani-geometri-hesap.md),
[Türkiye'deki çizim pratiği](../docs/research/2026-12-16-imar-plani-turkiye-pratigi.md),
[dünyadaki araçlar](../docs/research/2026-12-16-imar-plani-dunya-araclari.md).

Bu belge Harita modülünün **Plan** sekmesinin baştan tasarımıdır: bir plancının ya da harita mühendisinin bir şehrin
uygulama imar planını (1/1000) sıfırdan, mevzuata göre ve en az işle çizmesi, analizini çıkarması. `IMAR-*` iş
kimlikleri bu belgeye aittir; `[x]` yapıldı ve kanıtlandı, `[ ]` yapılacak. [map-cad.md](map-cad.md)'nin MAP-09
(tipli imar planı), MAP-10 (senaryo) ve MAP-11 (arazi düzenlemesi) maddeleri geçerlidir; bu belge onların çizim
yüzünü kurar.

## 1. İlkeler

1. **Plancı yolu çizer, gerisini program çıkarır.** Yol bir eksendir, genişliği onun özelliğidir. Ada, kavşak, köşe
   kırığı ve yolun kenarı kendiliğinden çıkar ve yol değişince aynı geri alma adımında yenilenir.
2. **Katman zorlanmaz.** Bir nesnenin plandaki yeri rolüdür (`planPart`): sınır, yol, bölme çizgisi, ada, elle alan,
   kenar. Rol her katmanda olur.
3. **Pencere yok, sıra önerilir.** Her düğme bir araçtır; değerleri araç sürerken Öznitelikler'de ve komut satırındadır.
   Sekme iş sırasıyla dizilir ama hiçbir adım ötekini kilitlemez.
4. **Etki önce görünür.** Yol çizilirken doğacak adalar alanlarıyla; kullanım verilmeden önce nüfusa ve donatıya etkisi;
   parsel bölünmeden önce parseller görünür.
5. **Sayı kaynağını söyler.** Her hesap tıklanınca formülünü, kabulünü ve dayanağını gösterir. Aşım kırmızı yazılır,
   engellemez. Mevzuat olmayan değer (köşe kırığı, kişi başına inşaat alanı) “planın kabulü” diye anılır, “MPYY” diye
   değil.
6. **Tek geri alma.** Bir yol, onun doğurduğu kavşak, adalar ve işaretler tek adımdır.

## 2. Bir plan nasıl çizilir

Kullanıcının yolu; her adımın dayanağı §4'tedir.

| # | Kullanıcı | Program |
|---|---|---|
| 1 | Altlığı açar (halihazır, kadastro, üst plan; Harita'nın öbür sekmeleri) | Projenin koordinat sistemi; altlık katmanları kilitli tutulabilir |
| 2 | **Sınır:** plan onama sınırını çizer ya da var olan kapalı çizgiyi tıklar | Rol `boundary`; alanı ve çevresi durum çubuğunda |
| 3 | **Yol:** ekseni tıklar; genişlik ve tür araçta | Yol gerçek genişliğinde görünür; kavşak kendiliğinden; kapanacak adalar alanlarıyla önizlenir; Enter ya da başka yola değen tık yolu bitirir; adalar doğar |
| 4 | **Ada:** gerekirse bölme çizgisi çizer, elle alan ayırır | Ada bölünür ya da alanın çevresinden geçer; değerleri en çok örtüşen eski adadan |
| 5 | **Kullanım:** paletten kullanımı seçer, adalara tıklar ya da sürükler | Ada MPYY renginde boyanır; gösterge anında değişir |
| 6 | **Yapılaşma:** nizam, kat, TAKS, KAKS ya da emsal, çekmeleri yazar, adalara tıklar | Yerleşim ve yapılaşma işaretleri adaya bağlı konur; boş değer PAİY'in öntanımlısıyla gösterilir |
| 7 | **Parsel:** adaya tıklar, cephe ve derinliği verir | Parseller önizlenir; en küçük ölçüyü tutmayan kırmızı; Enter yazar |
| 8 | **Analiz:** paneli açık tutar | Alan dağılımı, nüfus, EK-2 ihtiyacı ve karşılanan, yeşil alan, yürüme mesafesi, yol payı, DOP tahmini |
| 9 | **Çıktı:** yol genişliği yazıları, plan notları, lejant, pafta | Yazılar yola bağlı; lejant yalnız plandaki kullanımlar |

## 3. Sekmenin düzeni

### 3.1 Şerit

Büyük düğmeler iş sırasıyla: **Sınır · Yol · Ada · Kullanım · Yapılaşma · Parsel · Analiz**; arkasında küçük bir
**Yazı ve çıktı** grubu. Kavşak, refüj, uç biçimi ve temizlik ayrı düğme değil, Yol'un seçenekleri ve tutamaçlarıdır.

| Grup | Büyük düğme | Küçük düğmeler |
|---|---|---|
| Sınır | Plan sınırı | — |
| Yol | Yol | Yol ızgarası; Çizgiden yol; Plan yolu (eski, kaldırımlı alan) |
| Ada | Bölme çizgisi | Elle alan; Ada numarala |
| Kullanım | Kullanım | Damlalık (bir adanın kullanımını al) |
| Yapılaşma | Yapılaşma koşulu | İmar sembolü; Bağla (ADR 9378) |
| Parsel | Parsellere böl | Parsel oluştur; İçine tıklayarak alan; Parsel raporu |
| Analiz | Plan analizi | İmar denetimi; Senaryo oluştur ve ölçüleri |
| Yazı ve çıktı | — | Yol genişliği yazıları; Plan notu; Lejant |

Bugünkü sekmenin yerini bulamayanlar: **Alan işlemleri** (birleştir, çıkar, böl, delik…) bir alan seçilince açılan
**Alan** sekmesinde zaten vardır, Plan'dan çıktı (IMAR-02); **Topoloji** Yönet sekmesine gidecek; **Kavşak temizle** ve
**Refüj kapat** yalnız eski Plan yolu çizimleri içindir, **Yol alanı** grubunda kaldı. Taşınan her düğme yeni yerinde de aynı komuttur (§25 kural 2: modülün profili).

### 3.2 Araçlar

**Plan sınırı** (`tool.planBoundary`). Kapalı çizgi ya da alan çizer; ya da Seç (S) ile var olan kapalı nesneye
tıklanır, rolü `boundary` olur. Planın tek sınırı vardır: yenisi eskisinin rolünü (sorarak) devralır.

**Yol** (`tool.planRoadAxis`). Komut satırı: “yolun ilk noktası [Genişlik (G) · Tür (T) · Dönüş (D) · Izgara (I)]”.

| An | Kullanıcı | Ekranda |
|---|---|---|
| 0 | Plan › Yol | Son genişlik ve tür seçili; Öznitelikler'de Genişlik hazır değerleri (7, 10, 12, 15, 20, 25, 30 m ve yazılan), Tür, Dönüş dairesi, Değince bitir |
| 1 | İmleç bir yolun ucuna ya da eksenine gelir | Yakalama; “15 m, komşudan”: uzatılan yol komşusunun genişliğini önerir |
| 2 | 1. tık, imleç hareketi | Yol gerçek genişliğinde; imleç yanında uzunluk, açı, genişlik |
| 3 | İmleç karşı yola ya da sınıra değer | Kavşak kapanmış, köşeler kırılmış; doğacak adalar açık dolguyla ve alanıyla (“Ada 4.320 m²”) |
| 4 | 2. tık | Var olan yola ya da sınıra değen tık yolu bitirir (Değince bitir açıksa); boşa tık köşe ekler; Enter bitirir |
| 5 | — | Durum çubuğu: “Yol eklendi: 84,20 m, 15 m. 2 ada doğdu, 1 ada bölündü.” Araç açık kalır |
| 6 | Ctrl+Z | Yol, kavşak, adalar ve işaretler birlikte geri |

MPYY'nin alt sınırları uyarıdır: gelişme alanında taşıt yolu 10 m'den, yaya yolu 3 m'den dar; 7 m'den dar yola
cepheli ada; dönüş dairesi olmayan çıkmaz yol (m.26/6).

**Yol ızgarası** (`tool.planRoadGrid`): iki köşe ve yön; aralıklar (ada boyu ve derinliği) ve genişlik; önizleme bütün
ızgarayı ve adaları gösterir; bir Enter. On iki adalık ızgara üç tıktır.

**Çizgiden yol** (`cad.zoning.parts.set`): seçili çizgiler yol olur (genişlik sorulur); uymayan uçlar listelenir. Bir
çizimin var olan yol eksenleri böyle alınır.

**Bölme çizgisi** (`tool.planDivider`): adayı böler (ada ayrım çizgisi, farklı koşul ya da kullanım sınırı); ucu
adanın içinde kalırsa ilk değdiği kenara uzar.

**Elle alan** (`tool.planArea`): elle çizilen alan (park, cami alanı…); adalar onun çevresinden geçer. Elle köşesi
taşınan ada da `area` olur ve “elle” diye işaretlenir; yol değişince sessizce ezilmez, farkı gösterilir.

**Kullanım** (`tool.planUse`): fırça. Öznitelikler'de kullanımların listesi MPYY EK-1d'nin sırasıyla, lejant
gruplarının başlığıyla ve renkleriyle (Konut alanları, Kentsel çalışma alanları, Turizm, Eğitim, Sağlık, Sosyal ve
kültürel, İbadet, Açık ve yeşil alanlar…). Tıklanan ya da sürüklenen her ada boyanır; sürükleme tek geri alma
adımıdır. Önce silmek gerekmez. Shift'le tıklanan adanın kullanımı fırçaya alınır; kullanım başıyla yazılır (`ilk`).
İmleç adanın üstündeyken etiket adanın şimdiki ve sonraki kullanımını yazar; nüfus ve donatı etkisi IMAR-04'le.

**Yapılaşma koşulu** (`tool.planConditions`): Nizam (A, B, BL, ikiz), Kat adedi ya da Yençok, TAKS, KAKS ya da Emsal,
Ön, Yan, Arka çekme. KAKS yazılmazsa TAKS × kat önerilir. Adaya tıklanınca değerler yazılır ve yerleşim ile yapılaşma
işaretleri adaya bağlı konur (ADR 9378; TAKS/KAKS tek işarettir, ADR 9399). Boş değer PAİY'in öntanımlısıyla
gösterilir (§4.4) ama yazılmaz.

**Parsellere böl** (`tool.planParcels`): adaya tıklanır; Cephe, Derinlik, Alan, yan çizginin yönü, uç parseli ve artık
(hepsine yay, sona ekle, ayrı parsel) seçenektir; önizleme değer değiştikçe yenilenir; PAİY m.6'nın en küçük cephe ve
derinliğini tutmayan parsel kırmızı; Enter yazar. Numara adanın kuzeybatısından saat yönünde 1'den (AADHY m.21).

**Plan analizi** (`map.planAnalysis`): sağdaki yuvada canlı panel (§4.9). Seçim yoksa bütün plan, varsa seçilen adalar.

### 3.3 Boş durum ve adım listesi

Plan analizi panelinin başında adım listesi durur; her satır aracını başlatır ve durumunu yazar:
`✓ Sınır 48,20 ha · ✓ Yol 12 eksen · ● Ada 34 (7 kullanımsız) · ○ Yapılaşma 0/34 · ○ Parsel · ○ Donatı 3 eksik`.
Sınır yoksa: “Plan sınırı yok.” ve iki düğme: Sınır çiz, Seçili çizgiden al. Yol yoksa: Yol çiz, Izgara kur,
Çizgilerden yol yap. Sihirbaz ve hoş geldin penceresi yok.

### 3.4 Kabul ölçüleri

| İş | En çok |
|---|---|
| Kapalı sınırda kesişen iki yol, dört ada | 4 tık + 2 Enter, tek araç |
| On iki adalık ızgara | 3 tık |
| 10 m yolu 15 m yapmak | 1 tık + değer + Enter |
| Otuz adaya aynı kullanım | 1 pencere seçimi + 1 tık |
| Bir adayı parsellemek | 1 tık + Enter |
| Yol 5 m kayınca ada, parsel ve göstergenin yenilenmesi | kullanıcının işi yok |
| Yol çizilirken önizleme | her karede, 500 adalık planda takılmadan |

## 4. Hesaplar ve dayanakları

### 4.1 Yol

| Kural | Değer | Dayanak |
|---|---|---|
| Gelişme alanında taşıt yolu | en az 10,00 m | MPYY m.26/6-c |
| Gelişme alanında yaya yolu | en az 3,00 m | MPYY m.26/6-c |
| Parselin cephe alabileceği yol | en az 7,00 m | MPYY m.26/6-c |
| Çıkmaz yol | taşıt dönüş kurbu olmadan açılamaz; kurbun ölçüsü verilmez | MPYY m.26/6-ç |
| Devamlı yol | daraltılamaz, şerit azaltılamaz | MPYY m.26/6-a |
| Dönüş dairesi (öneri) | yarıçap 9,00 m (yalnız otomobil 6,25 m) | ders notu; geometri §2.4 |
| İtfaiye | iç ulaşım yolu ≥ 4 m, çıkmazda ≥ 8 m | Binaların Yangından Korunması Yön. m.22/3 |
| Bisiklet yolu | plansız alanın yeni planında zorunlu; tek yön en az 1,30 m + emniyet | Bisiklet Yolları Yön. m.4/5, 4/8 |
| Kaldırım (yol sınıfına ve çevreye göre) | 2,25–5,50 m | Yaya Yolları ve Kaldırımlar Yön. (2024) Ek-2 Tablo-1 |

Kademe ile genişlik arasında bağlayıcı bir tablo yoktur. Hazır değerler planlarda görülen genişliklerdir: 7 (ortak
yüzeyli servis), 10, 12, 15, 20, 25, 30 m. Program kademe sormaz; Tür taşıt, servis, yaya, bisiklettir.

**Yolun kapladığı yer:** eksenin her parçası genişliği kadar bir şerittir; kavşakta komşu şeritler birbirine dönen
kenarlarının kesişiminde buluşur (ADR 9255 §3). Kaldırım ve refüj (e-Plan kapalı alan ister) yolun öznitelikleri
olarak IMAR-05'tedir.

### 4.2 Köşe kırığı

Ada köşesi, iki taşıt yolunun arasında, her kenar baktığı yolun genişliğine göre geri çekilerek düz kırılır.
Planın kuralı (`design.corners`) basamaklıdır: “yol B m'den darsa S m”, en sonda öbürleri. Öntanımlı: **20 m'den dar
yola bakan kenar 5 m, öbürü 7 m** (İstanbul BB Ulaşım Daire Başkanlığı, 07.06.2012, gelişme alanı satırı). Aynı kararın
öbür satırları hazır kural olarak sunulur:

| Alan türü | Geniş yola bakan kenar | Dar yola bakan kenar |
|---|---|---|
| Tarihî alan | yol ≥ 20 m → 5 m | yol < 20 m → 3 m |
| Yerleşik alan | yol ≥ 15 m → 5 m | yol < 15 m → 3 m |
| Gelişme alanı, kentsel dönüşüm | yol ≥ 20 m → 7 m | yol < 20 m → 5 m |
| Konut dışı çalışma alanı | 12 m | 12 m |

- Kırık yerine yay seçilebilir: yarıçap iki ölçünün büyüğü.
- 30°'den az dönen köşe yolun dönemecidir; yaya ve bisiklet yolundaki köşe kırılmaz.
- Kenarın sığdıramadığı iki köşe birlikte tek oranla küçülür; küçülen köşe sayısı söylenir.
- 90° köşede kenar çekmesi c ise kırık boyu c·√2 (c = 5 → 7,07 m); açı θ ve kenarlar c1, c2 için
  L² = c1² + c2² − 2·c1·c2·cos θ; kesilen alan ½·c1·c2·sin θ.
- Ülke çapında mevzuat ölçüsü yoktur; kural belediyenin ulaşım kararından ya da plan notundan gelir. Program kuralı
  “planın kuralı” diye yazar.

### 4.3 Ada

- Ada = plan sınırı − yolların kapladığı yer − elle alanlar; köşeler kırılmış; bölme çizgileriyle bölünmüş
  (ADR 9255 §5).
- Ölçü önerisi (uyarı, engel değil): yeni bitişik nizam adanın uzunluğu ≤ 75 m (eski belediye yönetmelikleri; bugün
  BYKHY 21/3); ön bahçeli çift sıra parselli adanın derinliği en az 36 m (PAİY m.6/3: 5 + 13 m, iki sıra); MPYY m.21/14
  adaların çok küçük ve parçalı olmamasını ister.
- Ada numarası: düzenleme sahasının kuzeybatısından saat yönünde, mahallenin son ada numarasından devam (AADHY m.21;
  numara kadastro müdürlüğünün izleme cetvelinden alınır, TKGM 2025/4 m.17). Program son numarayı sorar ve
  numaraları geçici sayar.

### 4.4 Kullanım ve yapılaşma koşulu

- Kullanım listesi ve renkleri MPYY EK-1d'dendir (22.01.2026 değişikliğiyle; renkler RGB, ör. gelişme konut
  255/250/38, ticaret 224/0/33, eğitim 0/143/255, park 36/156/34). EK-1d ile EK-1e'nin çeliştiği renklerde EK-1d
  alınır (mekânsal planlar notu §8.7).
- Uygulama imar planında her adada belirlenir (MPYY m.4/1-k, m.24/4): nizam, TAKS, KAKS ya da emsal, bina yüksekliği
  (metre ya da kat; “Yençok: serbest” yazılamaz, İmar Kanunu m.8/b), yapı yaklaşma mesafeleri.
- Planda yoksa geçerli olan (PAİY; program boş değerin yanında gösterir, yazmaz):

  | Değer | Öntanımlı | Dayanak |
  |---|---|---|
  | Nizam | ayrık | PAİY m.8/5 |
  | TAKS (ayrık, blok) | en çok 0,40 | PAİY m.5/6 |
  | Ön bahçe, yol kenarı, kamusal alana komşu bahçe | 5,00 m | PAİY m.23/1-a |
  | Yan ve arka bahçe | 3,00 m; 4 katın üstündeki her kat +0,50 m (parka bakan cephe hariç) | PAİY m.23/1-b, c, ç |
  | Emsal | TAKS × kat | PAİY m.21/4 |

- Karma kullanımda oran yazılmamışsa konut en çok %30 sayılır (MPYY m.21/10).
- İşaretler: yerleşim (nizam-kat, ön ve yan çekme) ve yapılaşma (TAKS/KAKS ya da E, Yençok) adaya bağlıdır, değer
  değişince aynı adımda değişir (ADR 9378, 9399).

### 4.5 Parsel

| Kural | Değer | Dayanak |
|---|---|---|
| En küçük cephe, konut ve ticaret, ≤ 4 kat | bitişik 6,00; blok başı yan bahçe + 6,00; ayrık yan bahçeler + 6,00 | PAİY m.6/2-a |
| 5–9 kat | her kat için +0,60 m | PAİY m.6/2-a-2 |
| ≥ 10 kat | 12,00 m esaslı | PAİY m.6/2-a-3 |
| Sanayi; akaryakıt; konut dışı çalışma | 30; 40; 40 m | PAİY m.6/2 |
| En küçük derinlik, konut ve ticaret | ön bahçesiz 13,00; ön bahçeli ön bahçe + 13,00 | PAİY m.6/3 |
| Köşe parsel | yol tarafındaki yan bahçe yerine ön bahçe | PAİY m.6/2-e |
| Yola cephe | cephesiz parsel yok | PAİY m.6; AADHY m.10/2-b |
| Numara | adanın kuzeybatısından 1'den, saat yönünde | AADHY m.21; TKGM 2025/4 m.18 |

Hazır en küçük cepheler (öntanımlı bahçelerle): 1–4 kat bitişik 6,00 / blok başı 9,00 / ayrık 12,00 / ayrık köşe
14,00 m; 8 kat 8,40 / 13,40 / 18,40 / 18,40 m; 10 kat 12,00 / 18,00 / 24,00 / 23,00 m.

Bölme yöntemi (dünyadaki araçlar §11): düzgün adada şerit (cepheye dik kesimler, eşit cephe ya da eşit alan); düzensiz
adada iskelet orta hattı; büyük düzensiz adada yönlü kutuyla özyineli bölme. Artık her zaman söylenir.

### 4.6 Nüfus

MPYY formül vermez; plan raporlarının yolu:

- Nüfus = Σ (ada alanı × KAKS × konut oranı) / kişi başına inşaat alanı.
- Konut oranı: konut 1; karma kullanımda plan notundaki oran, yoksa en çok 0,30 (MPYY m.21/10).
- Kişi başına inşaat alanı planın kabulüdür (`design.personArea`, öntanımlı 35 m²; okunan raporlar 30–50 m²).
  Nüfusun yazıldığı her yerde kabul de yazılır.
- Net yoğunluk (kişi/ha) = 10.000 × KAKS / kişi başına inşaat alanı (net yapı alanında, MPYY EK-1d notu); brüt
  yoğunluk = nüfus / (konut + yol + donatı alanı).
- Örnek: 35 m²/kişi ve KAKS 1,05 → net 300 kişi/ha (Ataşehir 1/5000, 2026).

### 4.7 Donatı ve yeşil alan (EK-2)

Sütun, **ilçenin** projeksiyon nüfusuyla seçilir (EK-2 açıklama 1; `design.districtPopulation`, yoksa planın nüfusu ve
uyarı). m²/kişi:

| Donatı | 0–75.000 | 75.001–150.000 | 150.001–500.000 | 501.000+ |
|---|---|---|---|---|
| Anaokulu | 0,5 | 0,5 | 0,6 | 0,6 |
| İlkokul | 2 | 2 | 2 | 2 |
| Ortaokul | 2 | 2 | 2 | 2 |
| Lise grubu (tek değer) | 2 | 2 | 2 | 2 |
| Açık ve yeşil alan, ilçe | 10 | 10 | 10 | 10 |
| Açık ve yeşil alan, il bütünü (ek) | 5 | 5 | 5 | 5 |
| Sağlık (tek değer) | 1,5 | 1,5 | 1,5 | 1,6 |
| Sosyal ve kültürel | 0,75 | 1 | 1,25 | 1,5 |
| İbadet (tek değer) | 0,5 | 0,5 | 0,75 | 0,75 |
| Teknik altyapı (yol ve otopark hariç) | 1 | 1,25 | 1,5 | 2 |

- **Gereken** = nüfus × m²/kişi; **ayrılan** = o kullanımdaki adaların alanı; fark eksi ise kırmızı.
- **Yeşil alan:** ilçe ölçeğinde 10 m²/kişi (çocuk bahçesi, oyun alanı, park, meydan, semt spor, botanik parkı,
  mesire, rekreasyon); bunun en az %75'i kamuya ait ve DOP'a tabi olanlardan (çocuk bahçesi, oyun alanı, park, meydan,
  semt spor; açıklama 9). İl bütününde +5 m²/kişi (hayvanat bahçesi, kent ormanı, ağaçlandırılacak alan, fuar,
  hipodrom; açıklama 10).
- En küçük birim alanlar (anaokulu 1.500–3.000 m², ilkokul 5.000–8.000 m², ortaokul ve lise 6.000–10.000 m², aile
  sağlığı merkezi 750–2.000 m², küçük ibadet yeri 1.000 m²…) ada başına denetlenir; yerleşik alanda kurum görüşüyle
  küçülebilir (MPYY m.11/3), bu yüzden uyarıdır.
- 500.001–500.999 nüfusu tablo söylemez: 501.000+ sütunu alınır ve söylenir.

### 4.8 Yürüme mesafesi (MPYY m.12)

| Donatı | Mesafe |
|---|---|
| Çocuk bahçesi, oyun alanı, açık semt spor, aile sağlığı merkezi, kreş, anaokulu, ilkokul | 500 m |
| Ortaokul | 1.000 m |
| Lise | 2.500 m |
| Küçük cami / orta cami / mescit | 250 / 400 / 150 m |

Metin “takriben” der ve yolun mu kuş uçuşunun mu olduğunu söylemez: analiz ikisini de gösterir, eşiği biraz aşan ada
uyarıdır. Brüt yoğunluğu 100 kişi/ha ve altındaki yerleşimde mesafe artırılabilir (m.12/4).

### 4.9 Plan analizi paneli

Seçim yoksa bütün plan, seçim varsa seçilen adalar. Her sayı tıklanınca formülünü, kabulünü ve dayanağını açar.

1. **Adım listesi** (§3.3).
2. **Alan dağılımı:** kullanım | alan (m²) | ha | %; gruplar plan raporlarının sırasıyla: KONUT, ÇALIŞMA, SOSYAL
   ALTYAPI, AÇIK VE YEŞİL, TEKNİK ALTYAPI (yol dahil), DİĞER; GENEL TOPLAM = plan alanı, %100. Kullanımsız adalar ayrı
   satırda.
3. **Nüfus ve yoğunluk** (§4.6), kabulüyle.
4. **Donatı:** EK-2'nin her satırı için gereken, ayrılan, fark (§4.7).
5. **Yeşil alan:** kişi başına, DOP'a tabi payı.
6. **Yürüme mesafesi:** her donatı türü için mesafesi içindeki konut adalarının oranı; dışında kalan adalar çizimde
   işaretlenir.
7. **Yol payı:** yolların kapladığı alan / plan alanı (gerçek planlarda uygulamada %23–35).
8. **DOP tahmini:** DOP'a giren kullanımların toplamı / plan alanı; %45'i geçerse kırmızı. Gerçek DOPO kadastroyla
   (MAP-11) hesaplanır; panel “tahmin” der.

### 4.10 DOP

DOP'a giren kullanımlar kapalı listedir (AADHY m.14/2, sırasıyla): yol, meydan, park, otopark, çocuk bahçesi, yeşil
alan; ibadet yeri, karakol, MEB eğitim tesisi, kamu kreşi; pazar yeri, semt spor, toplu taşıma istasyonu; Sağlık
Bakanlığı tesisi; erişme kontrollü yol (otoyol hariç), su yolu; bölge spor alanı; belediye hizmet, sosyal ve kültürel
tesis; kamu teknik altyapısı ve trafo; rekreasyon, mesire, ağaçlandırılacak alan; resmî kurum; öbür umumi alanlar;
mezarlık, otogar. Üst sınır düzenleme öncesi yüzölçümün %45'i (3194 m.18). DOPO = (DOP alanları − kapanan yollar −
bağış) / DOP alınacak parsellerin alanı, yedi basamak (AADHY m.4/1-d). Dağıtım ve yuvarlama MAP-11'dedir.

### 4.11 Programın söylemediği

- Bir planın mevzuata uygun olduğunu söylemez: denetim bulgu listesidir; onay kurumundur.
- NİP'i büyütüp UİP üretmez (MPYY m.7/1-e).
- Köşe kırığını, kişi başına inşaat alanını, ada boyunu mevzuat diye anmaz.

## 5. Veri modeli

- **Rol** (`look.planPart`, `.kcad` `kentos.plan-parts`): `boundary`, `road`, `divider`, `block`, `area`, `edge`.
  `block` ve `edge` programındır; öbürlerini kullanıcı çizer.
- **Yolun değerleri:** `Genislik`, `Tur`, `DonusYaricapi` (sözleşmede `PLAN_ROAD_*`).
- **Adanın değerleri:** `imar-plani` profilinin karar alanı adları (`Kullanim`, `Nizam`, `TAKS`, `KAKS`, `KatAdedi`,
  `Hmax`, `OnCekme`, `YanCekme`, `ArkaCekme`, `PlanNotlari`…): Öznitelikler, denetim, işaretler, senaryo ve GeoPackage
  aynı adları okur.
- **Planın ayarı** (`settings.zoningPlan.design`): köşe kuralı, ada ve kenar katmanı, kişi başına inşaat alanı, ilçe
  nüfusu.
- **İzleme:** plan parçası değişen adımın sonunda adalar ve kenarlar yeniden çıkarılır (ADR 9255 §8).
- **Komutlar** (adlar IMAR-02'de kesinleşir): `cad.zoning.roads.create`, `cad.zoning.parts.set`,
  `cad.zoning.areas.assign`, `cad.zoning.parcels.layout`, `cad.zoning.analysis` (salt okunur). Her biri katalog, ≥ 20
  ortak durum ve bağımsız kaynak, Python, MCP, yapay zekâ ajanı, eklenti, modül tablosuyla.

## 6. Dilimler

### IMAR-01: Çekirdek hesap ve dosya biçimi [x]

- [x] Yolun kapladığı yer, kavşak, uçların yerleşmesi, dönüş dairesi (`ops/plan_roads.rs`).
- [x] Köşe kırığı ve yay, kenar başına ölçü, sığmayan köşenin küçülmesi (`geom/ring_corners.rs`).
- [x] Adalar: sınır, elle alan, bölme çizgisi, sınırsız plan, sıra (`ops/plan_blocks.rs`, `planBlocks`).
- [x] Bağımsız kaynak: 30 durum (`scripts/fixtures/plan_block_cases.py`).
- [x] Rol ve planın ayarı sözleşmede ve `.kcad`'de (`kentos.plan-parts`), bağımsız okuyucu ve örnek dosyalar.
- [x] Sunucu rolü bulut veritabanı projesinde nesnenin `look` sütununda saklar ve dosyanın kuralıyla denetler.
- [x] Süre ölçümü: 1.600 ada 79,5 ms (ADR 9255 Doğrulama).

### IMAR-02: Sınır ve Yol: ilk çizilebilen plan [~]

- [x] İzleme (`domain plan_follow.rs`): adalar ve kenarlar aynı adımda; kararın taşınması; elle değiştirilen ada `area`;
  bütün planın taşınması adaları korur.
- [x] `cad.zoning.roads.create` (29 ortak durum) ve `cad.zoning.parts.set` (25); Python, MCP, ajan, eklenti.
- [x] Araçlar Yol (`tool.planRoadAxis`; önizleme komutun planından: doğacak adalar dolgulu, ada sayısı ve farkı) ve
  Plandaki yeri (`tool.planPart`: Sınır, Yol, Bölme çizgisi, Elle alan, Planda değil).
- [x] İlk yolda ya da parçada profilin katmanlarının ve planın ayarının aynı adımda açılması.
- [x] Şeritte İmar planı çiz grubu (Yol, Plandaki yeri); Plan yolu ve kavşak araçları Yol alanı grubunda.
- [ ] Gerçek pencerede §3.4'ün ilk satırı (4 tık + 2 Enter): ekransız resimler çekildi; gerçek fareyle kabul, bilgisayar
  kontrolü masaüstü uygulamasında kurulunca.
- [x] Sınırı araçta çizmek: Plandaki yeri › Sınır köşelerle (ADR 9255 §28).
- [x] Silinen adanın söylenmesi: yol araçları kararıyla kalkan adayı adıyla söyler (ADR 9255 §39).
- [x] “Değince bitir”: Yol › Öznitelikler, öntanımlı kapalı (ADR 9255 §41). Kalan: gerçek pencerede denenip
  öntanımlısının kararı.
- [x] Yay eksenli yol araçta: Yol › Yay (A): teğet ya da üç nokta (ADR 9255 §44, §52). Kalan: yarıçapı verilen yay.

### IMAR-03: Kullanım fırçası ve yapılaşma koşulu [~]

- [x] Kullanım listesi ve renkleri EK-1d'den: profilin listesi 17 koddan 83'e (eski kodlar geçerli; yeniler MPYY'nin
  lejant adları), sembol tablosu UİP'de 74, NİP'te 28 kullanımı eşler (ADR 9255 §12).
- [x] `cad.zoning.areas.assign` (43 ortak durum): kullanım, nizam, kat, Hmax, TAKS, KAKS, ön, yan, arka çekme; çok ada,
  tek adım; verilmeyene dokunulmaz, `null` kaldırır; Python, MCP, ajan, eklenti.
- [x] Kullanım ve Yapılaşma koşulu fırçaları (tık ya da sürükleme tek adım; Shift'le adadan alma; lejant grupları ve
  renk örnekleriyle liste; başıyla yazılan kullanım); şeritte İmar planı çiz grubunda.
- [x] Adanın rengi kullanımının MPYY sembolünden (katman stili değil); işaretler koşulla konur, bağlı işaret izler.
- [x] Boş değerin yanında PAİY öntanımlısı (8/5, 5/6, 9, 23; TAKS × kat çarpımıyla); yazılmaz.
- [x] İmleç yanında adanın nüfusa ve donatıya etkisi, analizin kendisiyle (ADR 9255 §53).
- [ ] Gerçek pencerede fareyle kabul (bilgisayar kontrolü kurulunca); yapılaşmasız kullanımların kaynağıyla
  belirlenmesi (denetim çocuk bahçesine TAKS sorar).

### IMAR-04: Plan analizi paneli [~]

- [x] `cad.zoning.analysis` (salt okunur, 28 ortak durum): alan tablosu, nüfus ve yoğunluk, EK-2, yeşil alan ve kamu
  payı, yürüme mesafesi, yol payı, DOP tahmini; kurallar `catalog/v1/profiles/imar-plani-analiz.json`'da kaynaklarıyla
  (ADR 9255 §15); Python, MCP, ajan.
- [x] Yuvadaki panel (Plan › İmar planı › Analiz): seçime göre; eksik ve aşım uyarı renginde; her bölümün formülü
  ve dayanağı; yürümede ve KAKS'sızda dışarıda kalan adaları seçip gösteren düğme.
- [x] Panelden ilçe nüfusunu ve kişi başına alanı yazmak: Planın ayarları (ADR 9255 §25).
- [x] Adım listesi (§3.3): panelin başında, boş çizimde de; her satır aracını başlatır (ADR 9255 §26).
- [x] Dışarıda kalan adaların çizimde kalıcı işareti: `cad.zoning.marks.write` (25 ortak durum), Plan analizi ›
  Yürüme mesafesi › Dışarıda kalanları işaretle (ADR 9255 §43); çizgi ada sınırının yarım yazı boyu içinde (§48).
- [x] Bağımsız kaynak: elle hesaplanmış örnek plan (alan, nüfus, EK-2, yürüme, DOP).
- [x] Yol ağı üstünden yürüme mesafesi: `walking: network`, Plan analizi › Yürüme mesafesi › Ölçü (ADR 9255 §30);
  öntanımlı kuş uçuşu.

### IMAR-05: Yol düzenleme [~]

- [x] Eksenin tutamaçları: yol çoklu çizgidir, tutamakla taşınınca adalar aynı adımda izler (sınandı).
- [x] Genişliği değiştirince etkilenen ada ve parsel sayısı: `cad.zoning.roads.edit` (27 ortak durum),
  `tool.planRoadEdit` (Plan › İmar planı çiz › Yol düzenle), ADR 9255 §22; kesilen parseller yol kenarına kırpılır
  (§31); kırpılan parseller Parsellere böl'le yeniden bölünür, ileti bunu söyler.
- [x] Yol ızgarası (`cad.zoning.roads.grid`, 23 ortak durum; `tool.planRoadGrid`, üç tık).
- [x] Ada derinliğinde paralel yol: `tool.planRoadParallel` (`cad.zoning.roads.create` ile), ADR 9255 §23; kırık yola
  da (§42), kavisli yola da (§45).
- [x] Çizgiden yol: Plandaki yeri'nde çizgiler seçiliyken Enter hepsini tek adımda yol yapar (ADR 9255 §24); Yol bir
  yere varmayan, dönüş dairesi olmayan taşıt yolunu çıkmaz yol uyarısıyla söyler; Çizgiden yol da (§38).
- [~] Kaldırım, refüj, bisiklet şeridi yolun öznitelikleri olarak: `cad.zoning.roads.edit` (`sidewalk`, `median`,
  `cycle`), Yol düzenle'nin alanları, yönetmeliklerin en darına uyarı (ADR 9255 §46); kapalı kaldırım ve refüj
  alanları `cad.zoning.roads.areas` (22 ortak durum), Plan › Yol alanı › Yol alanları (§47); çizilmiş alanlar yol ve
  adalar değişince aynı adımda izler (§50).
- [x] Köşe kuralının hazır satırları (§4.2): `cad.zoning.design.set` (22 ortak durum), Plan analizi › Planın
  ayarları (ADR 9255 §25); ilçe nüfusu ve kişi başına alan da orada. Kalan: köşe başına istisna; seçenekler ve öneri
  ADR 9255 §49'da (A: yolun özniteliği, şemasız; B: köşe nesnesi, adlı uzantı ister), sahibin kararını bekler.

### IMAR-06: Parselasyon [~]

- [x] `cad.zoning.parcels.layout` şerit yöntemi (25 ortak durum): cephe, tek ya da iki sıra, artık (eşit, son, ayrı),
  cephe kenarı; numara kuzeybatıdan saat yönünde; `tool.planParcels` önizlemeli tek tık.
- [x] Alan hedefli bölme: `area` (Parsellere böl › Parsel alanı), ADR 9255 §33.
- [x] Köşe parselin fazladan ön bahçesi: köşe parseli m.6/2 ölçüsüyle denetlenir, `cornerWider` uç şeridi genişletir
  (ADR 9255 §34).
- [x] Kutu yöntemi (düzensiz ada): `method: box`, Parsellere böl › Yöntem › Kutu (ADR 9255 §51).
- [~] İskelet yöntemi (her parsel yola): `method: skeleton`, Parsellere böl › Yöntem › İskelet; köşe geniş yola verilip
  dikleştirilir, kırık köşe kuralın ölçüsü içindeyse keskinleşip parsel adaya kesilir (ADR 9255 §54). Kalan: eşit alan,
  en çok derinlik (iç alan), köşeye tıklayınca öbür yola geçirmek.
- [~] Parseller adayı izler: yol genişleyince kesilen parseller yeni yol kenarına kırpılır (`trimParcels`, Yol düzenle
  › Parselleri kırp; ADR 9255 §31). Yeniden bölme Parsellere böl'dür (adanın eski parsellerini kaldırıp yenilerini
  böler); Yol düzenle'nin iletisi bunu söyler. Kalan: tutamakla taşınan yolda kırpma.
- [x] PAİY m.6'nın en küçük ölçüleri kırmızı (Parsellere böl'ün önizlemesi ve `parcel_below_least`, §18).

### IMAR-07: Yapı yaklaşma sınırı ve yazılar [x]

- [x] Çekmelerden yapı yaklaşma sınırı (ön, yan, arka; köşe parselde iki ön; TAKS ile karşılaştırma):
  `cad.zoning.setbacks.draw` (23 ortak durum), `tool.planSetbacks`; ikiz ve blokta bitişik yan (ADR 9255 §35).
- [x] Yol genişliği yazıları kendiliğinden: Yol ve Yol ızgarası her yola bağlı işaretini aynı adımda koyar, kavşaklar
  arasındaki en uzun parçanın ortasına (`signLayerId`, ADR 9255 §20); yol taşınınca işaret yolun boyundaki yerini
  korur ve yolla döner; aynı genişlikte dümdüz süren parçalar tek yazı taşır (ADR 9255 §36).
- [x] Lejant yalnız plandakilerle: `cad.zoning.legend` (27 ortak durum), `tool.planLegend` (Plan › İmar planı ›
  Lejant), ADR 9255 §21.
- [x] Plan notu: `cad.zoning.notes.write` (32 ortak durum), Plan analizi › Plan notları (ADR 9255 §27).

### IMAR-09: Ada tanımı ve boş plan [x]

- [x] Ada elle tanımlanır: `cad.zoning.blocks.define` (23 ortak durum), `tool.planBlock` (Plan › İmar planı çiz ›
  Ada); çizgilerle çevrili alanın içine tık, numarası kendiliğinden (ADR 9255 §29).
- [x] Sınır doğrudan çizilir (Plandaki yeri › Sınır, köşeler ve Enter); ada isteyen araçlar adasız planda yol gösterir
  (ADR 9255 §28).
- [x] Ada numarası kuzeybatıdan saat yönünde, son numaradan devam: `cad.zoning.blocks.number` (20 ortak durum), Ada ›
  Adaları numarala (ADR 9255 §32). Bölünen adanın yeni parçası sıradaki numarayı alır (§37); eski numara parseli çok
  olan parçada kalır, öbür parçanın parselleri yeni numarayı alır (TKGM 2025/4 m.13/1, §40).

### IMAR-08: DOP ve teslim [~]

- [x] DOP tahmini panelde (Plan analizi › DOP tahmini, §16). Kalan: gerçek DOPO MAP-11 ile.
- [ ] PlanGML aktarımı (TODOS GIS-41). Araştırma ve öneri:
  [docs/research/2026-12-17-plangml.md](../docs/research/2026-12-17-plangml.md). Resmî XSD paketi bekleniyor (Bakanlığın
  yayımladığı adres 17 Aralık 2026'da 404, e-Plan doğrulama sayfası yanıt vermedi); `uip.V.1.1.7` adı resmî dosyadan
  doğrulanmadı.

## 7. Açık sorular

- Köşe kuralının alan türüne göre tabloları (tarihî, yerleşik, gelişme, çalışma) tek planda karışık olabilir mi; ada
  başına alan türü mü, plan başına mı?
- “Değince bitir” gerçek pencerede denenmeden öntanımlı yapılmaz.
- Kullanım listesinin genişlemesi `imar-plani` profilinin `Kullanim` alanını değiştirir; eski kodlar (17) korunur,
  yeniler eklenir: profilin sürümü.
- Yürüme mesafesinin yol ağı üstünden hesabı yaya yollarını da ister: planın yolu olarak çizilen yaya yolu ağa girer
  (ADR 9255 §30); hangi ölçünün öntanımlı olacağı açık (bugün kuş uçuşu).
