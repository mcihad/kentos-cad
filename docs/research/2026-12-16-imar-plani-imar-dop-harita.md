# B — İmar, DOP ve harita üretimi mevzuatı: “Plan” sekmesi için sayısal kurallar

Okuma tarihi: **16 Aralık 2026** (aşağıdaki bütün kaynaklar bu tarihte indirildi ve okundu). Kaynak bağlantıları her
değerin yanındadır; tam liste, Resmî Gazete (RG) künyeleri ve SHA-256 özetleri §I'dadır.

İşaretler:

- **[T]** türetildi: mevzuatta basılı değildir, basılı kurallardan benim hesabımdır. Arayüzde mevzuat hükmü gibi sunulmaz.
- **DOĞRULANAMADI**: birincil kaynakta bulunamadı ya da okunamadı (§H).
- İşaretsiz her sayı, yanındaki maddenin yürürlükteki metnindedir.

Depodaki `docs/research/2026-11-16-tr-mevzuat-denetim-kurallari.md` notu tekrarlanmadı; bu not plan çizimi, parselasyon ve
DOP hesabı içindir.

---

## 0. Plan sekmesinin adımlarına göre kısa sonuç

| Adım | Programın uygulayacağı kural | Dayanak |
|---|---|---|
| Altlık | TUREF (ITRF96, 2005.0 epoğu), GRS80, Transvers Mercator, 3°'lik dilim; onaylı halihazır harita üzerine | [BÖHHBÜY 7/1, 10/1][bohhbuy]; [3194 md. 5][ik] |
| Yol | Planda yapı yaklaşma mesafesi yoksa yol cephesinde 5.00 m; itfaiye yolu ≥ 4 m, çıkmazda ≥ 8 m | [PAİY 23/1-a][paiy]; [BYKHY 22/3][bykhy] |
| Ada | Yeni planlanan bitişik nizam adanın uzunluğu ≤ 75 m; orman sınırına bitişik parsel olmaz, arada ≥ 10 m yol | [BYKHY 21/3, 21/7][bykhy] |
| Kullanım | Plan kararı; DOP'a giren kullanımlar kapalı bir listedir | [AADHY 14/2][aadhy] |
| Yapılaşma koşulu | Nizam, TAKS, KAKS/emsal, bina yüksekliği, yapı yaklaşma mesafesi planla verilir; verilmezse PAİY'in varsayılanları | [MPYY 24/4][mpyy]; [PAİY 5/6, 8/5, 23, 28][paiy] |
| Parselasyon | Asgari genişlik ve derinlik (PAİY md. 6), yola cephesiz parsel yok, asgari parselin altında parsel yok | [PAİY 6, 5/14][paiy]; [AADHY 17/1-b][aadhy]; [3194 md. 8/ğ][ik] |
| DOP | DOPO = DOP toplamı ÷ düzenlemeye giren toplam yüzölçüm; yedi ondalık basamak; en çok %45 | [AADHY 4/1-ç, 4/1-d][aadhy]; [TKGM 2025/4 md. 24/6][tkgm] |
| Numara | Ada: sahanın kuzeybatısından saat yönünde, son ada numarasından devam. Parsel: adanın kuzeybatısından 1'den, saat yönünde | [AADHY 21][aadhy]; [TKGM 2025/4 md. 17–18][tkgm] |

**Öncelik sırası.** PAİY'in parsel ölçüsü, kat adedi, bahçe mesafesi ve kat yüksekliği hükümleri “planda aksine hüküm yoksa”
uygulanır. [PAİY 69/2][paiy]: 1, 2, 6, 7, 8 ve 9. **bölümler**, geçici maddeler ile 19. ve 20. **maddeler** planla ve belediye imar
yönetmeliğiyle değiştirilemez; kalanı değiştirilebilir. Madde 6, 9, 23 ve 28 bu yasağın dışındadır; yani değerler **plana ve
belediyeye göre ayarlanabilir veri** olmalı, koda gömülmemelidir. 2026'da Ankara (14.3.2026), Eskişehir (8.4.2026), Konya
(17.4.2026), Sivas (16.5.2026) ve Mersin (29.11.2026) belediyelerinin imar yönetmelikleri RG'de yayımlandı ya da değişti (§F).

---

## A. Planlı Alanlar İmar Yönetmeliği (PAİY)

RG 3.7.2017/30113; son değişiklikler 14.1.2026/33137 ve 1.7.2026/33297. Metin: [PAİY][paiy].

### A.1 Tanımlar ve planda değer yoksa uygulanan varsayılanlar

| Kavram | Kural | Madde |
|---|---|---|
| TAKS | taban alanı ÷ imar parseli alanı | [4/1-cccc][paiy] |
| KAKS (emsal) | katlar alanı (emsale konu kat alanları toplamı) ÷ imar parseli alanı | [4/1-tt][paiy] |
| Hesap alanı | TAKS ve emsal **net imar parseli alanı** üzerinden hesaplanır | [5/5][paiy] |
| Yapı inşaat alanı | ışıklık ve avlular hariç; bodrum, asma kat, çatı arası, teras, balkon, açık çıkma ve ortak alanlar dâhil bütün katların alanı | [4/1-oooo][paiy] |
| Emsal harici üst sınır | emsale dâhil edilmeyen alanların toplamı ≤ emsale esas alanın %30'u (istisnaları aynı fıkrada) | [5/8][paiy] |
| Bina yüksekliği | kot alınan noktadan saçak seviyesine kadar | [4/1-n][paiy] |
| Yapı yüksekliği | bodrum, asma kat ve çatı arası dâhil bütün katların toplam yüksekliği | [4/1-tttt][paiy] |
| Yüksek yapı | bina yüksekliği > 21.50 m ya da yapı yüksekliği > 30.50 m | [4/1-aaaaa][paiy] |
| Çok yüksek yapı | bina yüksekliği > 51.50 m ya da yapı yüksekliği > 60.50 m | [4/1-aaaaa][paiy] |
| Subasman | ±0.00 kotunun altına düşemez, +1.20 kotunun üstüne çıkamaz | [4/1-yyy][paiy] |
| Yapı nizamı | 1) ayrık, 2) bitişik, 3) blok; **ikili (ikiz) nizam blok nizam sayılır** | [4/1-pppp][paiy] |
| Planda nizam yoksa | **ayrık nizam** uygulanır | [8/5][paiy] |
| Ön bahçe | parselin yola cephesi olan **bütün** bahçeleri ön bahçedir | [4/1-jjj][paiy] |
| Arka bahçe | ön bahçeye komşuluğu olmayan, arka cephe ile arka komşu parsel sınırı arası | [4/1-b][paiy] |
| Parsel cephesi | parselin yola bakan kenarı; birden çok yola cepheli parselde planda belirtilmemişse **geniş yolun** kenarı; yollar eşitse ve köşe başındaysa **dar kenar** ön cephedir | [4/1-kkk][paiy] |
| Parsel derinliği | parsel ön cephe hattına arka cephe köşe noktalarından indirilen diklerin uzunluklarının **ortalaması** | [4/1-lll][paiy] |
| Bina derinliği | ön cephe hattı ile arka cephe hattının en uzak noktası arasındaki, ön cepheye dik uzaklık | [4/1-l][paiy] |
| Varsayılan bina derinliği, blok boyu | **Yürürlükteki PAİY'de sayı yoktur.** Blok nizamda blok ölçüsü planla verilir; 20/7'ye göre blok ölçüsü çıkmalar hariç bütün katların ölçüsüdür | [4/1-pppp, 20/2, 20/7][paiy] |
| TAKS verilmemişse (ayrık, blok) | TAKS ≤ **%40** | [5/6][paiy] (RG 1.7.2026/33297) |
| KAKS verilmiş, TAKS verilmemişse | yaklaşma mesafelerine uymak koşuluyla TAKS ≤ **%60** | [5/6][paiy] |
| KAKS verilmemişse | katlar alanı = TAKS × kat adedi (× parsel alanı) | [21/4, 5/6][paiy] |
| TAKS ile bahçe mesafesi çelişirse | TAKS ile bulunan taban alanı ile bahçe mesafelerinden çıkan taban alanının **küçük olanı** | [20/3][paiy] |
| Bodrum ve taşkın | taşkın alanında iskân edilen katlar kret kotunun en az 1.50 m üstünde | [5/10][paiy] |

### A.2 İmar parselinin asgari ölçüleri (md. 6; planda farklı hüküm yoksa)

**Genişlik** — [PAİY 6/2][paiy]; n = kat adedi

| Kullanım, kat | Bitişik | Blok başı | Ayrık |
|---|---|---|---|
| Konut, ticaret; n ≤ 4 (6/2-a-1) | 6.00 | yan bahçe + 6.00 (¹) | yan bahçeler toplamı + 6.00 |
| Konut, ticaret; 5 ≤ n ≤ 9 (6/2-a-2, RG 12.5.2023/32188) | üstteki + 0.60 · (n − 4) | üstteki + 0.60 · (n − 4) | üstteki + 0.60 · (n − 4) |
| Konut, ticaret; n ≥ 10 (6/2-a-3) | 12.00 | yan bahçe + 12.00 | yan bahçeler toplamı + 12.00 |
| Yalnız 1 katlı dükkân yapılacak ticaret ve küçük sanayi (6/2-b) | 5.00 | yan bahçe + 5.00 | yan bahçeler toplamı + 5.00 |
| Sanayi (6/2-c) | 30.00 | 30.00 | 30.00 |
| Akaryakıt istasyonu (6/2-ç) | 40.00 | 40.00 | 40.00 |
| Konut dışı kentsel çalışma alanı (6/2-d) | 40.00 | 40.00 | 40.00 |

(¹) Resmî metinde bu satır “Yan bahçe mesafesi 6.00 metreden” diye basılıdır, “+” yoktur. RG'nin
[3.7.2017 tarihli ilk metninde](https://www.resmigazete.gov.tr/eskiler/2017/07/20170703-8.htm) de böyledir. Öbür bütün satırlarda “+”
vardır; toplama olarak okunması benim yorumumdur.

Köşe parselde yol tarafındaki yan bahçe yerine **o yolun ön bahçe mesafesi** alınır: [6/2-e][paiy].

**Derinlik** — [PAİY 6/3][paiy]

| Kullanım | Ön bahçesiz | Ön bahçeli |
|---|---|---|
| Konut, ticaret (6/3-a) | 13.00 | ön bahçe + 13.00 |
| Ticaret, yalnız 1 katlı dükkân (6/3-b) | 5.00 | ön bahçe + 5.00 |
| Küçük sanayi (6/3-c) | 6.00 | ön bahçe + 6.00 |
| Sanayi (6/3-ç) | 30.00 | 30.00 |
| Akaryakıt istasyonu (6/3-d) | 40.00 | 40.00 |
| Konut dışı kentsel çalışma alanı (6/3-e) | 40.00 | 40.00 |

**Alan:** yalnız konut dışı kentsel çalışma alanında ≥ 2000 m² ([6/4][paiy]). Öbür kullanımlar için PAİY'de asgari alan sayısı
yoktur; plan notu verir. Ölçüye uymayan arsaya yeni ya da ilave yapı ruhsatı düzenlenmez ([6/5][paiy]).

**[T] Varsayılan bahçe mesafeleriyle (md. 23) hazır değerler.** Varsayım: yan bahçe = 3.00 + 0.50 · max(0, n − 4), ön bahçe 5.00.

| Kat (n) | Bitişik | Blok başı | Ayrık | Ayrık, köşe parsel |
|---|---|---|---|---|
| 1–4 | 6.00 | 9.00 | 12.00 | 14.00 |
| 5 | 6.60 | 10.10 | 13.60 | 15.10 |
| 6 | 7.20 | 11.20 | 15.20 | 16.20 |
| 7 | 7.80 | 12.30 | 16.80 | 17.30 |
| 8 | 8.40 | 13.40 | 18.40 | 18.40 |
| 9 | 9.00 | 14.50 | 20.00 | 19.50 |
| 10 | 12.00 | 18.00 | 24.00 | 23.00 |

Ön bahçeli konut ve ticaret parselinin asgari derinliği 5.00 + 13.00 = 18.00 m **[T]**.

### A.3 Bahçe mesafeleri (md. 23; planda aksine hüküm yoksa)

| Kenar | Mesafe | Madde |
|---|---|---|
| Ön bahçe, yol kenarına rastlayan bahçe, **kamusal alana komşu** bahçe | ≥ 5.00 m | [23/1-a][paiy] |
| Yan bahçe | ≥ 3.00 m | [23/1-b][paiy] |
| Arka bahçe | ≥ 3.00 m | [23/1-c][paiy] |
| 4 katın üzerindeki her kat için, yan ve arka | + 0.50 m; zemin üstünde kalan bodrum katlar da sayılır. **Park alanına komşu cephede bu artış uygulanmaz** | [23/1-ç][paiy] |
| Hesapta kullanılan kat adedi | o cephede kısmen ya da tamamen zemin altında kalan katlar hariç, katların **toplam yüksekliği ÷ 3**; 2.50 m'yi aşan artık 1 kat sayılır | [23/1-d][paiy] |
| Artış kat kat uygulanabilir | her kat için ayrı değerlendirilebilir (kademeli cephe) | [23/1-f][paiy] |
| Görünen yükseklik ≥ 60.50 m | ön, yan ve arkada ≥ 15.00 m; 60.50 m'den sonra her kat için + 0.50 m | [23/1-g][paiy] |
| Çok yüksek yapının az katlı (≤ 5 kat) ana kitlesi | parsel sınırına 10.00 m'ye kadar yaklaşabilir; yükselen blok ≥ 15.00 m + 0.50 m/kat | [23/1-ğ][paiy] |
| Aynı parselde 60.50 m'lik binalar arası | 20.00 m; 60.50 m'den sonra her 3.00 m yükseklik için + 0.50 m | [23/1-ğ][paiy] |
| Ortak kitle üstündeki bloklar arası | iki yan bahçenin toplamı | [23/1-h][paiy] |
| Bir parselde birden çok bina | aralarındaki uzaklık, her birinin yaklaşma mesafelerinin toplamı | [24/2][paiy] |

**Formül [T]** (H: o cephede zemin üstünde kalan katların toplam yüksekliği, m):

```text
n   = floor(H / 3) + (H - 3·floor(H / 3) > 2.50 ? 1 : 0)
yan = arka = 3.00 + 0.50 · max(0, n − 4)          (park cephesinde artış yok)
ön  = 5.00
H ≥ 60.50 ise ön = yan = arka = 15.00 + 0.50 · (60.50'den sonraki kat sayısı)
```

Hesap katı, gerçek kattan büyük çıkabilir. 3.60 m kat yüksekliğiyle **[T]**:

| Gerçek kat | H (m) | Hesap katı n | Yan ve arka (m) |
|---|---|---|---|
| 4 | 14.40 | 4 | 3.00 |
| 5 | 18.00 | 6 | 4.00 |
| 6 | 21.60 | 7 | 4.50 |
| 7 | 25.20 | 8 | 5.00 |
| 8 | 28.80 | 9 | 5.50 |
| 9 | 32.40 | 10 | 6.00 |
| 10 | 36.00 | 12 | 7.00 |

Bahçede yapılabilenler: yan ve arka bahçenin altında su deposu, otopark ve zorunlu sığınak; ön bahçenin altında parsel sınırına
3.00 m'den fazla yaklaşmadan otopark ([23/2][paiy]). Bahçenin her 30 m²'si için bir ağaç ([23/6][paiy]). Çıkma ≤ 1.50 m, yan ve
arkada parsel sınırına en az 3.00 m ([41][paiy]). Zemin terası yan ve arkada sınıra 3.00, önde 3.50 m'den fazla yaklaşamaz
([4/1-ccccc][paiy]).

### A.4 Yapı yaklaşma sınırı nasıl çıkar **[T]**

Tanım: yapı yaklaşma mesafesi planda, planda yoksa yönetmelikte belirlenen mesafedir ([4/1-şşşş][paiy]). Program için yöntem:

1. Parselin her kenarı sınıflanır: yol, kamusal alan, park, yan komşu, arka komşu. Yola bakan **her** kenar ön bahçedir.
2. Kenar başına mesafe: plandaki yapı yaklaşma değeri; yoksa A.3 formülü.
3. Her kenar kendi mesafesi kadar içe ötelenir; yarı düzlemlerin kesişimi yapılaşabilir alandır.
4. Nizama göre ortak kenarlar: bitişikte iki yan 0; blok başında bir yan 0; ikizde ortak kenar 0.
5. Karayolu, kıyı, enerji hattı, orman ve itfaiye kısıtları (§E) aynı biçimde kesişime eklenir.
6. Sonuç alan, TAKS × parsel alanı ile karşılaştırılır; **küçük olan** geçerlidir ([20/3][paiy]).

Bahçe mesafesi kat adedine bağlı olduğundan sınır, seçilen Yençok ile birlikte yeniden hesaplanmalıdır; 23/1-f uyarınca kat
kat farklı sınır da çizilebilir.

### A.5 Kat yüksekliği, bina yüksekliği (Yençok) ve kat adedi

Kat yüksekliği döşeme üstünden döşeme üstüne ölçülür. Planda daha fazlası belirlenmemişse **en çok** ([28/1][paiy]):

| Bölge | Zemin kat | Asma katlı zemin | Öbür katlar |
|---|---|---|---|
| Ticaret (28/1-a) | 4.50 | 5.50 | 4.00 |
| Ticaretin de yapılabildiği karma alan (28/1-b) | 4.50 | 5.50 | konut 3.60; konut dışı 4.00 |
| Konut (28/1-c) | 3.60 | – | 3.60 |
| Konut, bodrum hariç ≤ 3 katlı bina (28/1-c, RG 12.8.2023/32277) | 4.00 | – | 4.00 |
| Zemini ticaret olabilen konut (28/1-ç) | 4.50 | – | 3.60 |
| Konutta kesme taş yığma, zemin dâhil ≤ 3 kat (28/1-d) | 4.50 | – | 4.50 |

- İskân edilen katların iç yüksekliği ≥ 2.60 m; hava maniası olan ve kat adedi planla belirlenen parselde 2.40 m ([28/4][paiy]).
- Bu kat yükseklikleri dikkate alınmadan bina yüksekliği verilmiş planda bina yüksekliği = kat yüksekliği × kat adedi ile
  bulunabilir; adadaki parsellerin en az dörtte üçü plana göre yapılaşmışsa mevcut teşekkül esas alınır ([28/2][paiy]).
- Plandaki kat adedi ve bina yüksekliği aşılamaz ([5/11][paiy]). Planda “yençok: serbest” yazılamaz; istisnası sanayi, ileri
  atıksu arıtma, ibadethane ve tarımsal silodur ([3194 md. 8][ik]).
- **Kat adedi ya da yükseklik hiç verilmemişse** (yönetmelikten önceki planlarda) yol genişliğine göre en çok kat
  ([9][paiy]):

| Yol genişliği (m) | ≤ 7 | 7–10 | 10–12 | 12–15 | 15–20 | 20–25 | 25–35 | 35–50 | > 50 |
|---|---|---|---|---|---|---|---|---|---|
| En çok kat | 2 | 3 | 4 | 5 | 6 | 8 | 10 | 14 | 18 |

  Ön bahçe, yeşil alan, refüj, meydan, otopark, demiryolu ve kanal yol genişliğine katılmaz ([9/1-b][paiy]).
- 3.50 m'yi aşan kot farkında kademe; kademe cephesi ≥ 4.50 m ([10–18][paiy]).

### A.6 İfraz, tevhit ve yola cephe

| Kural | Madde |
|---|---|
| İfrazla **yola cephesi olmayan parsel oluşturulamaz**; cephesiz parsele ruhsat verilmez | [5/14][paiy] |
| Kamuya ait bir yola cephesi olmadan yapı ve parsel oluşturulamaz | [3194 md. 8/ğ][ik] |
| Parselasyon planı tescil edilmeden ifraz, tevhit ve ruhsat yok (koruma amaçlı plan ve AADHY 7 istisnaları) | [5/12, 5/13][paiy]; [3194 md. 15][ik]; [TKGM 2025/4 md. 12/45][tkgm] |
| Plan değişikliğiyle umumi hizmete ayrılan yer kamuya geçmeden ifraz ve tevhit yok | [7/1][paiy] |
| İfraz ve tevhitten önce ada bazında etüt (binaların şematik konumuyla) | [7/2][paiy] |
| Elverişsiz parselde malikler 3 ay içinde anlaşamazsa idare resen işlem yapar | [7/3][paiy] |
| Yolu kapanan, ada ortasında kalan cephesiz parsel ifraz edilemez | [7/4][paiy] |
| Tevhitten sonra taban ve katlar alanı eski parsellerin toplamını geçemez | [7/9][paiy] |
| Farklı nizam ya da kullanımdaki parseller, farklı yoldan cephe alan ara parseller ve ifraz hattıyla ayrılanlar tevhit edilemez | [7/10][paiy] |
| Sınır düzeltmesi amaçlı ifraz ve tevhitte asgari ifraz şartı aranmaz | [7/13][paiy] |
| Müstakil kalan küçük parsele yapı izni verilebilir | [8/4][paiy] |

### A.7 Kullanıma göre yapılaşma (md. 19; planla ve belediye yönetmeliğiyle değiştirilemez)

| Kullanım | Kural | Madde |
|---|---|---|
| Park | ≥ 1000 m² ise 1 kat, ≤ 4.50 m; yapıların taban toplamı ≤ %3, her biri ≤ 15 m² | [19/1-c][paiy] |
| Park ≥ 2500 m² | alanın ≥ %4'ü erişilebilir çocuk oyun alanı | [19/1-c][paiy] |
| Park ≥ 5000 m² | kamu sağlık tesisi: taban ≤ 250, inşaat ≤ 500 m², 2 kat, 7.50 m (2500–5000 m²'de 125 / 250 m²) | [19/1-c][paiy] |
| Rekreasyon | yapı ≤ %5, spor ve oyun alanı ≤ %5 | [19/1-ç][paiy] |
| Spor tesisi, stadyum | ticari kullanım ≤ %20 | [19/1-d, e][paiy] |
| Konut | 15.000 m² inşaat ve 150 bağımsız bölüm aşılırsa gündüz bakımevi; 25.000 m² ve 250 aşılırsa aile sağlığı merkezi (120 m² + her 500 konut için 50 m²) | [19/1-f][paiy] |
| Karma kullanım | konut oranı ve donatı planla belirlenir | [19/1-ğ][paiy] |

---

## B. Parselasyon ve DOP: 3194 sayılı Kanun, AADHY ve TKGM 2025/4

AADHY: RG 22.2.2020/31047; son değişiklikler 11.9.2025/33014 ve 13.12.2025/33106 ([metin][aadhy]). TKGM “Tescile Konu Harita ve
Planların Yapımı ve Kontrolü Genelgesi” 2025/4: 12.5.2025, 20.10.2025 Olur'uyla değişik; kadastro müdürlüğünün kontrol ettiği kurallar
([metin][tkgm], [ekleri][tkgmek]).

### B.1 Kanunun sürece koyduğu süreler ve sınırlar

| Kural | Madde |
|---|---|
| Plan bir ay ilan edilir; itiraz 15 gün içinde karara bağlanır; Plan İşlem Numarası alınır | [3194 md. 8][ik] |
| Nüfusu 10.000'i aşan yerde imar planı zorunludur | [3194 md. 7][ik] |
| İmar planından sonra 3 ay içinde 5 yıllık imar programı | [3194 md. 10][ik] |
| Parselasyon planı, imar planının kesinleşmesinden itibaren **5 yıl** içinde yapılır | [3194 md. 18][ik]; [AADHY 9/2][aadhy] |
| Parselasyon encümence onaylanır, **1 ay** askıda kalır, sonra kesinleşir ve resen tescil edilir | [3194 md. 19][ik]; AADHY'de askı 30 gün: [AADHY 26][aadhy] |
| İfraz ve tevhit: encümen onayı 30 gün, 15 gün içinde tapuya, tescil 1 ay | [3194 md. 16][ik] |
| Yoğunluk artıran parsel bazında plan değişikliği yapılamaz; ≥ 1000 m² adada ada bazında olur; donatı ada merkezine ≤ 500 m | [3194 Ek md. 8][ik] |
| Gelişme alanında ruhsat için onaylı parselasyon ile yol, su ve pis su altyapısı gerekir | [3194 md. 23][ik] |
| Köy yerleşik alanında 27. maddenin kuralları | [3194 md. 27][ik] |

### B.2 DOP'un üst sınırı ve DOP'a giren alanların tam listesi

**Üst sınır:** düzenlemeden önceki yüzölçümün **%45'i** ([3194 md. 18/2][ik]; [AADHY 4/1-ç][aadhy]).

**Liste ve sıra** ([AADHY 14/2][aadhy]; kanundaki karşılığı [3194 md. 18/3][ik]). DOP %45'i aşarsa kesinti **bu sırayla**
%45'te durur ([AADHY 15/1][aadhy]):

1. a) yol, meydan, park, otopark, çocuk bahçesi/çocuk parkı, yeşil alan
2. b) ibadet yeri, karakol, Millî Eğitim Bakanlığına bağlı öğretime yönelik eğitim tesisi, kamuya ait kreş ve gündüz bakımevi
3. c) pazar yeri, semt spor alanı, şehir içi toplu taşıma istasyonu ve durağı
4. ç) Sağlık Bakanlığına bağlı sağlık tesisi
5. d) otoyol hariç erişme kontrollü yol, su yolu
6. e) bölgenin geneline hizmet veren spor alanı
7. f) belediye hizmet alanı, sosyal ve kültürel tesis alanı
8. g) kamu hizmeti için kullanılan teknik altyapı ve trafo alanı
9. ğ) rekreasyon alanı, mesire alanı, özel tesis yapılmasına konu olmayan ağaçlandırılacak alan
10. h) resmî kurum alanı
11. ı) planla belirlenen diğer umumi ve kamu hizmet alanları
12. i) mezarlık, otogar

**Listeye girmeyen ya da ayrı işleyen durumlar**

| Durum | Kural | Madde |
|---|---|---|
| Kapanan imar ve kadastro yolları | DOP'a ayrılan toplam alandan **önce düşülür**; ihdas edilip parsel olarak uygulamaya alınamaz | [3194 md. 18][ik]; [AADHY 14/4][aadhy]; [TKGM 2025/4 md. 24/7, 25/a-7][tkgm] |
| Kapanan yol DOP alanından fazlaysa | artan kısım belediye, köy ya da Hazine adına tescil edilir | [AADHY 14/5][aadhy] |
| Bağış ve tahsis | toplam umumi alandan düşülür | [AADHY 14/8][aadhy] |
| Taşkın kontrol tesisi | önce Hazineden; yetmezse %45'i aşmamak üzere DOP'tan | [3194 md. 18][ik]; [AADHY 14/3][aadhy] |
| Daha önce DOP alınmış parsel | bir parselden bir kez DOP alınması esastır; hesaba katılmaz. Yoğunluk ya da nüfus artışı varsa yeni orana **tamamlama**, toplam ≤ %45 | [3194 md. 18][ik]; [AADHY 16/5][aadhy] |
| Daha önce bedelsiz terk | yeni DOP'a tamamlama yapılır | [AADHY 14/6][aadhy] |
| Aynı amaçla tahsisli kamu yeri, kamulaştırılmış yer | DOP alınmaz | [AADHY 16/4][aadhy] |
| Üzerindeki yapı yüzünden DOP alınamayan parsel | DOP bedele dönüşür | [AADHY 16/1][aadhy]; [3194 md. 18][ik] |
| %45'i aşan kısım | sırasıyla tescil harici, belediye, kamu ve Hazine taşınmazlarından; kalan için imar hakkı aktarımı ya da kamulaştırma | [AADHY 15/2][aadhy]; [3194 md. 13][ik] |

**KOP.** Yürürlükteki liste 10.7.2019'dan sonra kamu tesislerini DOP'un içine aldı; ayrı bir “kamu ortaklık payı” kesintisi AADHY'de
yoktur. Eski uygulamalardan kalan KOP parselleri için yalnız geçiş hükmü vardır ([AADHY 17/3][aadhy]).

**Geri dönüşüm fıkrası:** Anayasa Mahkemesi 18. maddenin geri dönüşüm fıkrasını 4.6.2026'da iptal etti (E.2025/237, K.2026/130); iptal
27.8.2027'de yürürlüğe girer ([3194 md. 18, dipnot][ik]).

### B.3 DOPO formülü ve hesap sırası

**Basılı kural:** DOPO, toplam DOP miktarının düzenlemeye giren kadastro ya da imar parsellerinin toplam yüzölçümüne oranıdır; virgülden
sonra **yedi basamak** ([AADHY 4/1-d][aadhy]; [TKGM 2025/4 md. 24/6][tkgm]).

**Sıra [T]** (basılı maddelerden sıralandı; “tahsis = alan × (1 − DOPO)” cümlesi yönetmelikte bu biçimde yazmaz, 4/1-d ile özet
cetveli tanımından çıkar):

| # | İşlem | Dayanak |
|---|---|---|
| 1 | Her parselin uygulamaya esas yüzölçümü: fark yanılma sınırı içindeyse tescilli, dışındaysa düzeltilmiş alan. Kısmen giren parselde **giren kısmın hesaplanan** alanı; hata dışarıda kalan kısımda bırakılır | [AADHY 31/1–2][aadhy] |
| 2 | A = DOP alınacak parsellerin giren alanları toplamı (DOP'u alınmış ve DOP alınmayacak parseller ayrı tutulur) | [AADHY 4/1-d, 16/4–5][aadhy] |
| 3 | D = düzenleme sahasında B.2 listesindeki alanların toplamı | [AADHY 14/2][aadhy] |
| 4 | D′ = D − kapanan yollar − bağış ve tahsis | [AADHY 14/4, 14/8][aadhy] |
| 5 | DOPO = D′ / A, 7 basamak | [AADHY 4/1-d][aadhy] |
| 6 | DOPO ≤ 0.45 denetimi; aşıyorsa B.2 sırasıyla kesip kalanını 15. maddeye göre karşılamak | [AADHY 15][aadhy] |
| 7 | Parsel başına DOP = a · DOPO; tahsis = a − DOP = a · (1 − DOPO) | [T] |
| 8 | Denge: her parselde tahsis + DOP + bedelsiz terk ya da kamulaştırma = tescilli alan; toplamda Σ tahsis = özel mülkiyete ayrılan imar parselleri toplamı | [TKGM 2025/4 md. 25/a-3, 25/a-10][tkgm]; [1973 Yön. md. 41][ty73] |

1973 tarihli Tescile Konu Olan Harita ve Planlar Yönetmeliği uygulama öncesi ve sonrası toplamların **“aynen uygunluğunu”** ister
([md. 41][ty73]): tolerans yoktur, yuvarlama artığı dağıtılmalıdır.

- Yedi basamağın etkisi **[T]**: 100 hektarlık (10⁶ m²) sahada oranın yuvarlanmasından doğan toplam fark en çok 10⁶ × 0.5·10⁻⁷ = 0.05 m².
- Yuvarlama **yönü** (yarım yukarı, çift basamağa…) hiçbir metinde yoktur: DOĞRULANAMADI.

Kendi sayılarımla örnek **[T]**: A = 100 000.00, D = 48 000.00, kapanan yol 6 000.00 → D′ = 42 000.00, DOPO = 0.4200000; 5 000.00 m²
parselin DOP'u 2 100.00, tahsisi 2 900.00 m².

### B.4 Düzenleme sınırının geçirilmesi

| Kural | Madde |
|---|---|
| Düzenleme sahası bir müstakil imar adasından küçük olamaz | [AADHY 9/4][aadhy] |
| Teşekkül etmiş adada istisna | [AADHY 9/5][aadhy] |
| Düzenleme sahaları arasında DOPO'nun dengeli olması gözetilir | [AADHY 9/3][aadhy] |
| a) İskân sahasının bittiği yerde sınır, iskân sınırından geçirilir | [AADHY 10/2-a][aadhy] |
| b) İskân içinde yollardan geçirilir; yola cephesiz parsel oluşturulmaz | [AADHY 10/2-b][aadhy] |
| c) Sınır bir parseli bölüyorsa, başka imar adasına girmeyen dış parçalar içeri alınır | [AADHY 10/2-c][aadhy] |
| ç) Park, meydan, yeşil alan, rekreasyon, ağaçlandırma, mezarlık ve otoparkta sınır, DOPO'ya göre uygun yerden geçirilir | [AADHY 10/2-ç][aadhy] |
| Orman, mera ve sit alanının dış sınırı ile kıyı kenar çizgisi sınır olarak alınır | [AADHY 10/3][aadhy] |
| Bitişikte tek başına kalamayacak parsel dışarıda bırakılamaz | [AADHY 10/4][aadhy] |
| Uygulama, güncel mahalle ya da köy birimine göre yapılır | [TKGM 2025/4 md. 24/1][tkgm] |
| Saha ilan edildiğinde tapuya belirtme konur; sonra ifraz ve tevhit yapılmaz | [AADHY 12][aadhy] |

### B.5 Tahsis (dağıtım) ilkeleri, tam ve hisseli parsel

| İlke | Madde |
|---|---|
| Yer öncelikle parselin **bulunduğu yerden**; yeri umumi alana denk geliyorsa en yakınından | [AADHY 17/1-a][aadhy]; [3194 md. 18][ik] |
| Planda ve yönetmelikte belirlenen asgari parselin altında parsel oluşturulmaz | [AADHY 17/1-b][aadhy] |
| Korunacak yapı tam ve hissesiz bir parselde bırakılır | [AADHY 17/1-c][aadhy] |
| Hisse ancak muvafakatle ya da fiilî durum tutanağıyla ayrılır | [AADHY 17/1-d][aadhy] |
| Müstakil parsel verilemeyen miktar, mümkün olduğunca **tek parselde** hisselendirilir | [AADHY 17/1-e][aadhy] |
| Hisse paydası imar parselinin yüzölçümüdür; pay tam sayı çıkmazsa payda, pay tam sayı olacak biçimde hesaplanır | [AADHY 32/1][aadhy] |
| Özel kullanım parselinin cinsi “arsa”; umumi ve kamu alanının cinsi plandaki kullanımıdır | [AADHY 33/1][aadhy]; [TKGM 2025/4 md. 25/a-13][tkgm] |
| Bir imar adası tek parsel olabilir | [AADHY 21][aadhy] |
| İmar hakkı aktarımı: %45 bedelsiz terk koşulu; alıcı parselde artış ≤ %30; %20 mahsup; iki lisanslı değerleme raporu | [AADHY 38/A–C][aadhy]; [3194 md. 13][ik] |

### B.6 Ada ve parsel numarası

| Kural | Madde |
|---|---|
| Ada numarası düzenleme sahasının kuzeybatısından başlar, **saat yönünde**, mahalledeki son numaradan devam eder; aynı mahallede tektir; yalnız sayıdır (harf, romen rakamı, taksim yok) | [AADHY 21][aadhy] |
| Parsel numarası adanın kuzeybatısından **1'den**, saat yönünde | [AADHY 21][aadhy]; [TKGM 2025/4 md. 18/1][tkgm]; görsel örnek [Örnek-14][tkgmek] |
| Ada numarası **kadastro müdürlüğünün ada izleme cetvelinden alınır**; belediyelerde izleme ilçe merkezlidir | [TKGM 2025/4 md. 12/15, 17/2–3][tkgm] |
| Tescil edilmeyen işleme verilmiş numara başka işlemde kullanılmaz | [TKGM 2025/4 md. 12/15][tkgm] |
| Ada bölünürse eski numara parsel sayısı en çok olan parçada kalır; ötekiler son ada numarasını izler | [TKGM 2025/4 md. 13/1][tkgm] |
| Adalar birleşirse parsel sayısı en çok olan adanın numarası kalır | [TKGM 2025/4 md. 14/1][tkgm] |
| İfrazda eski parsel numarası iptal edilir, parçalar adanın son parsel numarasını izler; tevhitte yeni parsel son numarayı izler | [TKGM 2025/4 md. 18/2, 18/4][tkgm] |
| Yola, parka ya da yeşile kısmî terkte parselin numarası korunur | [TKGM 2025/4 md. 18/3][tkgm] |
| Ayırma çaplı parselin giren ve girmeyen kısımları son numarayı izleyen numaralar alır | [TKGM 2025/4 md. 18/5][tkgm] |
| Park ve yeşil alan gibi tescile tabi olmayan alana **numara verilir ama tescil edilmez**; yola terk edilen yere numara verilmez | [TKGM 2025/4 md. 12/27, 27/2][tkgm] |

Programın sonucu **[T]**: ada numarası otomatik üretilebilir ama “son ada numarası” kullanıcıdan istenmeli ve numaralar geçici
sayılmalıdır.

### B.7 Parselasyon planında bulunacaklar ve cetveller

**Dosya içeriği** ([AADHY 22/1][aadhy]): açıklama raporu, değişiklik formu, onaylı 1/1000 uygulama imar planı ve sayısal verisi, tapu kayıtları,
mülkiyet raporu, düzenleme sınırı krokisi, ada bölüm krokisi, ayırma çapı, ihdas krokisi, DOPO hesabı, özet cetveli (Ek-1), mal
sahipleri araştırma ve özet formu (Ek-2), tescile esas dağıtım cetveli (Ek-3), tescil sayfası (Ek-4), alan hesapları ve dengelemeleri,
ada röleve krokileri, parselasyon paftası, sayısal veri, kurum görüşleri.

**Pafta** ([AADHY 20/1][aadhy]): BÖHHBÜY'e göre, 1/1000. Üstünde kesik çizgiyle kadastro parselleri, imar adaları ve parselleri, numaralar, düzenleme
sınırı, kullanım kararları ve yol genişlikleri bulunur. Yol dengelemesi plandaki genişliğe göre yapılır. Kadastro sınırları **siyah kesik
çizgidir** ve köşelerine daire konmaz ([TKGM 2025/4 md. 12/32][tkgm]); kadastro paftası yerine geçecek haritada parsel köşeleri 0.75 mm
çaplı dairedir ([md. 20/1][tkgm]).

**Kadastronun istediği belgeler** ([TKGM 2025/4 ekleri, “İstenilen ve Düzenlenen Belgeler”][tkgmek], parselasyon sütunu): encümen kararı; değişiklik
haritaları yapım ve kontrol bilgileri; ölçü krokisi; uygulama alanı krokisi; yeni pafta; ayırma çapı; sayısal veri; **koordinat özetli alan
hesabı cetveli**; GNSS verisi ve çizelgesi; yer kontrol noktaları; koordinat dönüşüm hesabı; yapı-muhdesat cetveli; irtifak hakkı
cetveli; tescile esas dağıtım cetvelleri; tescil sayfası; **D.O.P.O. hesap cetveli**; özet cetvelleri; kontrol formları; tescil bildirimi; imar
planı notları. Büro kontrol formu (Ek-4) ayrıca “ayırma çapı, özet, **tahsis**, dağıtım cetvelleri”ni sayar.

D.O.P.O. hesap cetveli ve tahsis cetveli istenir, ama **resmî bir form (sütun listesi) yayımlanmamıştır**; AADHY'nin ekleri yalnız aşağıdaki
altı formdur. Formların hepsinde ihtiyaca göre sütun eklenip çıkarılabileceği yazar.

| Form ([AADHY ekleri][aadhyek]) | Sütunlar |
|---|---|
| Ek-1 Özet Cetveli | Ada/Parsel, Alan, EskiDop, Eski-Hesaplanan DOP, Eski Dop Mik., Dopo, Eski Dop Mik., HisseN, HisseD, Kamu, Bağış, D.Girmeyen, Dopal, Dopalma, Dop_ref, Dop, İlave Terk, İ.Tahsis, Ada/parsel alan |
| Ek-2 Mal Sahipleri Araştırma ve Özet Formu (kadastro parseline sıralı) | Başlık: Toplam Alan, Toplam Pay, Top. Kamulaştırma, Top. Düz.Girmeyen, Top. Düz.Giren, Toplam Ada Alanı, D.O.Payı Oranı. Kadastro: SNO, Sayfa, Ada/Parsel, Alan, Malik, Baba Adı, HisseN, HisseD, Hisse, Pay, EskiDopo, EskiDopoMik, DopMik, İlave Dop Mik., Tahsis, İstimlak, Bağış, Dop, Eskidop, Dopal, Kamu. İmar: Ada/Par, Alanı, Pay, Hisse, Açıklama (Kad), Açıklama (İmar), Cinsi, PaftaNo |
| Ek-3 Tescile Esas Dağıtım Cetveli (imar parseline sıralı) | SNO, Ada/Parsel, Alan, Malik, Baba Adı, HisseN, HisseD, Hissesi, Pay, EskiDopo, EskiDopoMik, D.Giren, Dgirmeyen, DopMik, Tahsis, İstimlak, Bağış, Dop, Eskidop, Eski-Hesaplanan DOP, Dopal, Kamu, İlave Dop Mik.; imar: Ada/Par, Alanı, Pay, Blokalan, Hisse, Açıklama (Kad), Açıklama (İmar), Cinsi, PaftaNo |
| Ek-4 Tescil Sayfası | İl, İlçe, Köy/Mah., Belediye, Pafta No, Sayfa No, Ada No; Cilt, Sayfa, Parsel No, Alan (**he., m², dm²**), Cinsi, Hisse, Kadastro (Ada, Parsel, Cilt, Sayfa), Maliki, Babası, Beyanlar, Açıklamalar |
| Ek-5 Yapı-Muhdesat Cetveli | yapının ve muhdesatın bulunduğu eski ada/parsel ile uygulamadan sonraki ada/parsel |
| Ek-6 İrtifak Hakkı Cetveli | ada, parsel, tescilli ve yeni hesaplanan yüzölçümü, fark, yanılma sınırı, yeni ada/parsel, irtifak yüzölçümü, düşünceler |

Umumi alanların sistemde oluşması için özet ve dağıtım cetvelinde uygun biçimde (genelgenin örneği: 0/9999) gösterilmesi gerekir
([TKGM 2025/4 md. 25/a-14][tkgm]).

### B.8 Kadastronun reddettiği haller (programın ön denetimi)

- DOPO %45'i geçiyor ya da yanlış hesaplanmış, idare düzeltmiyor: parselasyon haritası reddedilir ([TKGM 2025/4 md. 25/a-4][tkgm]).
- Uygulama alanındaki parsellerin hepsi uygulamaya alınmamış ya da dış parsellerle kenarlaşma sorunu var ([md. 25/a-1, a-2][tkgm]).
- Yeni parseller imar planına, plan notlarına ya da imar yönetmeliğine uymuyor: düzeltme için bir ay, sonra iade ([md. 12/4][tkgm]).
- Arazi kontrolünde detay noktalarının en az **%5'i** ölçülür; münferit ayırma ve terkte tamamı ([md. 12/12][tkgm]).

### B.9 Resmî örneklerdeki sayılar (sınama verisi adayı)

Genelgenin eklerinde koordinatı ve alanı basılı iki örnek var. Alanları basılı koordinatlardan Gauss formülüyle kendim yeniden hesapladım:

| Örnek ([ekler][tkgmek]) | Basılı alan (m²) | Benim hesabım (m²) | Fark |
|---|---|---|---|
| Örnek-2 ayırma çapı, A parçası (182,181,180,202,203,204,205) | 2845.56 | 2845.6674 | +0.11 |
| Örnek-2, B parçası (205,204,203,206,207,208) | 2978.32 | 2978.2801 | −0.04 |
| Örnek-2, iki parçanın toplamı | 5823.88 | 5823.9475 | +0.07 |
| Örnek-17 düzenleme sınırı (57 nokta) | 27396.46 | 27396.6772 | +0.22 |

Koordinatlar örneklerde santimetreye, alanlar desimetrekareye yazılmış. Fark, örneklerin basılandan daha çok basamakla hesaplanmış olmasıyla
uyumludur **[T]**; bu yüzden basılı koordinattan desimetrekaresine kadar aynı sonucu beklemek yanlıştır.

**Çelişki:** Örnek-2 tapu farkını (4.12 m²) **uygulamaya giren** A parçasına eklemiş (2845.56 + 4.12 = 2849.68), girmeyen B'ye hiç eklememiş.
[AADHY 31/2][aadhy] ise tersini söyler: giren kısım **hesaplanan** alanıyla uygulamaya girer, hata **dışarıda kalan** kısımda bırakılır. Yönetmelik
genelgeden üst normdur; program yönetmeliği uygulamalı, çıktıda bu seçimi yazmalıdır.

---

## C. Büyük Ölçekli Harita ve Harita Bilgileri Üretim Yönetmeliği (BÖHHBÜY)

BKK 30.4.2018/2018/11962; RG 26.6.2018/30460 (mükerrer); değişiklik RG 4.10.2025/33037 ([metin][bohhbuy]).

**Önemli sonuç:** BÖHHBÜY'de imar planından yol orta çizgisi, ada köşesi ya da parsel köşesi **hesaplama yöntemi yoktur**; imar adası ve
parseli numaralama yönü ve alan yuvarlama kuralı da yoktur. Yönetmelik koordinat sistemini, doğruluğu, paftayı ve projenin araziye
uygulanmasını düzenler. Numaralama AADHY 21 ile TKGM 2025/4 md. 13–18'de, alan kuralı AADHY 31 ile Yanılma Sınırı Yönetmeliğindedir.

### C.1 Altlık ve koordinat sistemi

| Kural | Madde |
|---|---|
| Büyük ölçek: 1/5000 ve daha büyük | [1/1-a][bohhbuy] |
| Üç boyutlu koordinat TUREF'te; yükseklik Helmert ortometrik, güncel Türkiye jeoit modeliyle | [1/1-b][bohhbuy] |
| GRS80: a = 6378137.0 m, f = 1/298.257222101 | [7/1][bohhbuy] |
| ED50 (Hayford): a = 6378388.0 m, f = 1/297.0 | [7/1][bohhbuy] |
| TUREF = ITRF96, 2005.0 epoğu | [7/1][bohhbuy]; pafta için [TKGM 2025/4 md. 20/2][tkgm] |
| Düzlem koordinat: Transvers Mercator, **3 derecelik dilim** | [10/1][bohhbuy] |
| Tescil edilecek parsel koordinatının bu sistemde üretilmesi zorunludur | [TKGM 2025/4 md. 36/2][tkgm] |
| Sorumlu: harita mühendisi | [4/1][bohhbuy] |
| Uygulama imar planı, onaylı halihazır harita üzerine (varsa kadastro işlenmiş) çizilir | [3194 md. 5][ik] |

### C.2 Doğruluk ve koordinat basamağı

| Kural | Madde |
|---|---|
| Detay alımı: hektarda ≥ 25 nokta; yol ve sokak eğimini verecek noktalar da alınır | [45/1-c][bohhbuy] |
| Yatay ve düşey doğruluk 7 cm (dâhil) | [46/1][bohhbuy] |
| Cephe kontrolü: d = 0.05 + 0.001 · S (m) | [48/1][bohhbuy] |
| İki bağımsız ölçü farkı ≤ 8 cm | [48/2][bohhbuy] |
| Koordinat **santimetre duyarlığında** hesaplanır | [50/1][bohhbuy] |
| Uzunluk GRS80'e ve izdüşüm düzlemine indirgenir | [46/6][bohhbuy] |

### C.3 Pafta

| Kural | Madde |
|---|---|
| 1/5000 → 4 × 1/2000 → 4 × 1/1000 → 4 × 1/500 | [73/1][bohhbuy] |
| Ad: G25-d-01-d (1/5000), G25-d-01-d-1 (1/2000), G25-d-01-d-1-a (1/1000), G25-d-01-d-1-a-2 (1/500); alt parçalar sol üstten saat yönünde | [73, Ek-9][bohhbuy] |
| Pafta 70 × 90 cm | [75][bohhbuy] |
| Karelaj 100 mm aralıklı; artı 5 mm, çizgi 0.18 mm. Pafta numarası 7 mm, komşu pafta numarası 3 mm, koordinat yazısı 2.5 mm; sol üstte 30 × 40 mm pafta indeksi | [77, Ek-10][bohhbuy] |
| Eş yükseklik aralığı: 1/5000'de 5 m, 1/2000'de 2 m, 1/1000 ve 1/500'de 1 m; çizgi 0.13 mm, her beşte bir 0.25 mm | [78/1-c, d][bohhbuy] |
| Çizim doğruluğu 0.2 mm | [78/1-h][bohhbuy] |
| Parsel sınırı 0.3 mm siyah; köşe ve kırık 0.75 mm daire | [78/1-ı][bohhbuy] |
| Sol altta elipsoit, datum, epok ve projeksiyon yazılır | [78/1-j][bohhbuy] |

### C.4 Planın ve parselasyonun araziye uygulanması (md. 80)

| Kural | Bent |
|---|---|
| Mülkiyet sınırlarının aplikasyonu TKGM esaslarına göre | [80/1-c][bohhbuy] |
| Plan ve projeler için uygulama planı ve krokisi hazırlanır | [80/1-ç][bohhbuy] |
| Uygulama değerleri fiziksel yüzeye dönüştürülür | [80/1-e][bohhbuy] |
| Elektronik uzunluk ölçer 3 mm + 3 ppm, açı 10cc; uzunluk ≤ 500 m | [80/1-f][bohhbuy] |
| GNSS'te baz ≤ 5 km | [80/1-ğ][bohhbuy] |
| **Ada köşeleri, proje ana eksenleri ve karakteristik noktalar (some, To, TF) koordinatla** uygulanır; yersel yöntemde en az üç kontrol noktasının iki ayrı çiftinden, GNSS'te en az iki kontrol noktasından; fark ≤ 8 cm (dâhil) | [80/1-h][bohhbuy] |
| Öbür noktalar koordinatla ya da yerel yöntemle | [80/1-ı][bohhbuy] |
| Uygulamadan sonra röleve | [80/1-i][bohhbuy] |
| Nokta tesisleri Ek-4'e göre; ayrıca TKGM 2025/4 Örnek-24 | [80/1-j][bohhbuy]; [TKGM 2025/4 md. 12/11][tkgm] |

### C.5 Eski sistemden dönüşüm (md. 79) ve kontrol

Güven düzeyi 0.95, uyuşum 9 cm, en büyük düzeltme 14 cm, yerel ağda en az 4 ortak nokta, dış çerçeve alanın en az %60'ı, ekstrapolasyon
yok ([79][bohhbuy]). Kontrol: paftaların en az %10'u ([92][bohhbuy]); detayda KOH_XY (cm) ≤ −1.665·10⁻⁶·S² + 0.01745·S − 1.166 (S: ölçek paydası),
KOH_Z ≤ 1.33 · KOH_XY ([91/2][bohhbuy]). 1/1000'de 14.62 cm **[T]**.

### C.6 Katalog, özel işaret ve değişim biçimi

Ek-1 katalogda: MA 0001 ada, 0002 parsel, 0003 mülkiyet sınırı, 0004 parsel köşe noktası, 0005 irtifak; KY 0002 karayolu, 0004 refüj, 0005
kaldırım, 0006 otopark, 0007 kavşak, 0008 meydan. Öznitelik adları: ADA_NUMARASI, KAT_ADEDI, KAT_ALANI (KAKS), TABAN_ALANI (TAKS),
TAPU_YUZOLCUMU, OLCU_HESAP_FARK, TECVIZ_SINIRI ([Ek-1][bohhbuy]). Ek-2: UVDF (XML) değişim biçimi. Ek-3: özel işaret sınıfları (1000 sınırlar, 1200
yapılar, 2600 yazı; 2611 kat adedi, 2612 ada no, 2613 parsel no). **Plan gösterimleri burada değil, MPYY Ek-1'dedir** ve Ek-1a, 1c, 1ç, 1d,
1e [22.1.2026/33145](https://www.resmigazete.gov.tr/eskiler/2026/01/20260122-2.htm) ile değişti.

### C.7 Alan hesabı, yanılma sınırı ve yuvarlama

Tapu Planlarında Yanılma Sınırının Belirlenmesi Hakkında Yönetmelik, RG 27.9.2022/31966 ([metin][yanilma]).

- Alan, köşe koordinatlarından Gauss formülüyle: 2F = Σ (yₙ₊₁ − yₙ)(xₙ₊₁ + xₙ) ([8/5][yanilma]).
- Alan desimetrekare mertebesinde (iki basamak) kullanılır ([8/2][yanilma]); tescil sayfasında da sütunlar he., m², dm²'dir ([AADHY Ek-4][aadhyek]).
- m² ya da dm²'ye yuvarlamadan doğan fark yanılma sınırı içinde sayılır ([8/4][yanilma]).
- Sayısal yöntemle üretilmiş planda nokta konum doğruluğu 0.09 m ([9][yanilma]).
- Aplikasyonda yanılma sınırı, üretim ve aplikasyon hatalarının karesel ortalamasıdır ([11][yanilma]).
- Arşiv onaylı geometride alan yanılma sınırı, artan oranlı ([8/2][yanilma]):

| Alan (m²) | Dilimin oranı | Dilim sonunda en çok (m²) |
|---|---|---|
| 0–10 | 0.05 | 0.50 |
| 11–100 | 0.02 | 2.3 |
| 101–500 | 0.01 | 6.3 |
| 501–1000 | 0.005 | 8.8 |
| 1001–5000 | 0.004 | 24.8 |
| 5001–25 000 | 0.003 | 84.8 |
| > 25 000 | 0.0015 | 84.8 + 0.0015 · (A − 25 000) |

---

## D. Otopark Yönetmeliği

RG 22.2.2018/30340; son değişiklik 27.12.2025/33120 ([metin][otopark], [Ek-1][otoparkek]).

### D.1 Plan ölçeğinde kurallar

| Kural | Madde |
|---|---|
| Birim park alanı: binek araç **≥ 20 m²** (manevra dâhil); kamyon ve otobüs ≥ 50 m² (manevra hariç) | [4/1-ç][otopark] |
| İmar ve parselasyon planında parsel büyüklüğü otoparkı karşılayacak biçimde belirlenir | [4/1-d][otopark] |
| Ortak ya da ada içi otopark, 1500 m yarıçap ya da 2000 m yürüme içinde; olmazsa bedelle bölge otoparkı | [4/1-f][otopark] |
| Giriş ve çıkış yasağı: demiryolu hemzemin geçidine 40 m, sinyalize kavşağa 20 m | [4/1-g][otopark] |
| Engelli: her 20 yerden 1'i, en az 1 | [4/1-ı][otopark] |
| Bisiklet ve motosiklet: en az %1 | [4/1-i][otopark] |
| Yol üstü park yeri ≥ 2.50 × 5.50 m; engelli 30'da 1 | [4/1-o][otopark] |
| Uygulama imar planına otopark, cep otoparkı ve yol boyu otopark eklemek nazım plan değişikliği gerektirmez | [6/1][otopark]; [MPYY 24/3][mpyy] |
| Yol, meydan ve yeşil alanın altı otopark olarak planlanabilir | [6/4][otopark] |
| Bölge ve genel otoparkta ve alışveriş merkezinde ≥ %10 elektrikli araç yeri; ≥ 20 yerlik zorunlu otoparkta ≥ %5 | [6/5, 5/1-j][otopark] |
| Otopark yerleri 5 yıllık imar programına alınır | [9][otopark] |

### D.2 Kullanıma göre asgari sayı (Ek-1)

Alan esası: meskende bağımsız bölümün **brüt** alanı; açık tesiste parsel alanı; öbürlerinde emsal hesabına konu alan ([8/3][otopark]). Kesir bir üste
tamamlanır ([8/4][otopark]). Karma kullanımda her kullanım ayrı hesaplanır ([8/5][otopark]). Yerel idare sayıyı artırabilir; cephesi < 9 m ya da
alanı < 250 m² olan parselde konut ihtiyacı %50'ye kadar azaltılabilir ([8/2][otopark]). Tablo: [Ek-1][otoparkek].

| Kullanım | Bir otopark yeri |
|---|---|
| Konut < 80 m² | 3 daireye 1 |
| Konut 80–120 m² | 2 daireye 1 |
| Konut 120–180 m² | daireye 1 |
| Konut ≥ 180 m² | daireye **2** |
| Dükkân, mağaza, banka; büro | 50 m² (bağımsız bölüm başına en az 1) |
| Market | 40 m² |
| Alışveriş merkezi; sauna, hamam | 35 m² |
| Otel 4–5 yıldız | 3 oda (> 10.000 m² ise ayrıca 1 yükleme alanı) |
| Öbür otel, hostel | 5 oda |
| Motel | oda sayısının %80'i |
| Tatil köyü, pansiyon, termal | 4 oda |
| Apart | 2 ünite |
| Lokanta, pastane, kahvehane, bilardo | 30 m² |
| Gazino, diskotek, düğün salonu, birahane | 20 m² |
| Tiyatro, sinema, konferans | 10 oturma yeri |
| Kütüphane | 30 oturma yeri |
| Kapalı spor salonu | 20 oturma yeri |
| Kapalı yüzme havuzu | 100 m² ya da 20 oturma yeri |
| Üniversite | 200 m² |
| İlk ve orta öğretim, özel okul, yaygın eğitim, Kuran kursu, huzurevi | 300 m² |
| Yurt, kreş | 400 m² |
| Hastane | 85 m²; yatak başına 2 büyük çıkarsa o (RG 27.12.2025/33120) |
| Birinci basamak sağlık | 125 m² |
| İbadet yeri | 100 m² |
| Kamu kurumu | 75 m² |
| Sanayi, depolama, toptan ticaret | 200 m² (bağımsız bölüm başına en az 1) |
| Küçük sanayi | 125 m² |
| Oto sanayi sitesi | 40 m² |
| Endüstri bölgesi | 500 m² |
| Toptancı hali | 75 m² |
| Açık: lunapark, çay bahçesi 50; rekreasyon 300; açık spor, semt pazarı 75; açık havuz 30 | m² (parsel alanı) |

### D.3 Park yeri ve giriş geometrisi (md. 5)

| Öğe | Ölçü | Madde |
|---|---|---|
| Binek park yeri | 2.40 × 4.90 m | [5/1-h][otopark] |
| Kamyonet | 3.00 × 6.00 m | [5/1-h][otopark] |
| Kamyon, otobüs | 4.00 × 12.00 m | [5/1-h][otopark] |
| Engelli yerinin kısa kenarı | ≥ 3.50 m | [5/1-h][otopark] |
| 90° dönüşlü iç yol | ≥ 6.00 m (umumide 6.50; 15'ten az araçlık otoparkta tek yön 4.90) | [5/1-h][otopark] |
| Giriş | genişlik ≥ 2.75, yükseklik ≥ 2.00; içeride ≥ 2.10 m | [5/1-h][otopark] |
| Rampa | eğim ≤ %20 (umumi ve ağır vasıtada %15); genişlik ve iç yarıçap ≥ 2.75 m | [5/1-h][otopark] |
| Arka bahçe otoparkına geçiş | yan bahçe ≥ 3.00 m ya da bina içinden ≥ 2.75 m | [5/1-c][otopark] |
| Ön bahçe otoparkı | ön bahçe 5.00 m'den büyükse, bina cephesinden 2 m sonrası | [5/1-ç][otopark] |

### D.4 Bölge otoparkı ihtiyacı

**Kişi ya da hektar başına resmî bir formül yoktur.** MPYY EK-2'nin standart tablosunda teknik altyapı satırı açıkça “Yol ve Otopark hariç”tir (m²/kişi:
1.00 / 1.25 / 1.50 / 2.00, nüfus gruplarına göre) ([MPYY EK-2][mpyyek]). MPYY yalnız yerleşik ve hareketli nüfusun doğuracağı trafik
yoğunluğuna göre semt ya da bölge otoparkı düzenlenmesini ister ([MPYY 11/6][mpyy]). Otopark Yönetmeliğinin geçici 1. maddesi bölge
otoparkını projeksiyon nüfusunun otopark ihtiyacına bağlar ([geçici 1][otopark]).

Öneri **[T]**: ihtiyaç (araç) = Σ kullanım başına Ek-1 sayısı (brüt alan = net parsel alanı × emsal; konutta ortalama daire büyüklüğünden);
alan = (ihtiyaç − parselinde karşılanan) × 20 m². Arayüzde “hesap önerisi” olarak sunulmalı, mevzuat sayısı gibi değil.

---

## E. Plan çizimini etkileyen öbür sayılar

### E.1 Yangın: Binaların Yangından Korunması Hakkında Yönetmelik (RG 19.12.2007/26735; md. 21–22 RG 20.11.2021/31665)

| Kural | Madde |
|---|---|
| Farklı işlevdeki bölgeler arasında yeşil kuşak | [21/1][bykhy] |
| **Yeni planlanan bitişik nizam adanın uzunluğu ≤ 75 m** | [21/3][bykhy] |
| İtfaiye yeri: kişi başına 0.05 m² | [21/4][bykhy] |
| Orman alanına bitişik parsel oluşturulamaz; orman sınırı ile parsel arasında ≥ 10 m genişliğinde yol | [21/7][bykhy] |
| İtfaiye aracının yaklaşabildiği son noktadan cephenin her noktasına yatay ≤ 45 m | [22/2][bykhy] |
| İç ulaşım yolu ≥ 4 m; çıkmaz sokakta ≥ 8 m | [22/3][bykhy] |
| Dönemeç iç yarıçapı ≥ 11 m, dış yarıçapı ≥ 15 m | [22/3][bykhy] |
| Eğim ≤ %6; düşey kurp R ≥ 100 m; serbest yükseklik ≥ 4 m; taşıma ≥ 15 ton (10 ton arka dingil) | [22/3][bykhy] |
| Hidrant aralığı 50 / 100 / 125 / 150 m (çok riskli / riskli / orta / az riskli) | [95/3][bykhy] |
| Hidrant binadan 5–15 m; taban alanları toplamı > 5000 m² olan ayrı yerleşimde dış hidrant zorunlu | [95/4, 95/7][bykhy] |

### E.2 Karayolu kenarı (RG 15.5.1997/22990; son 13.8.2022/31922)

Bütün mesafeler **karayolu sınır çizgisinden** ölçülür ([3][karayolu]).

| Kural | Belediye dışı | Belediye ve mücavir alan içi |
|---|---|---|
| Yapı yaklaşma: yer üstü tehlikeli madde deposu | 50 m ([26][karayolu]) | 50 m ([41][karayolu]) |
| Yapı yaklaşma: ana bina, ticari, eğitim, sağlık, dinî yapı | 25 m ([26][karayolu]) | 25 m ([41][karayolu]) |
| Yapı yaklaşma: ikinci derece yapı, mesken | 5 m ([26][karayolu]) | 5 m ([41][karayolu]) |
| Cephe: akaryakıt, terminal | 75 m iki yönlü devlet, 45 bölünmüş devlet, 55 il yolu, 40 öbürleri ([21][karayolu]) | 40 m ([40][karayolu]) |
| Cephe: öbür tesisler | 30 m; tolerans %2 ([21][karayolu]) | 20 m ([40][karayolu]) |
| Kavşağa en az uzaklık | 200 / 150 / 100 / 50 m ([17][karayolu]) | 100 / 75 / 50 m ([37][karayolu]) |
| Toplayıcı yol bağlantıları arası | ≥ 1 km ([15][karayolu]) | – |

Yönetmelikten önce onaylanmış 1/1000 planların mesafeleri saklıdır ([41][karayolu]). Sınır çizgisine 50 m içinde tesis ve geçiş yolu izni ister
([2918 md. 17–18][ktk]).

### E.3 Kıyı (3621 sayılı Kanun; yönetmelik RG 3.8.1990/20594, son 24.1.2026/33147)

| Kural | Madde |
|---|---|
| Sahil şeridi: kıyı kenar çizgisinden kara yönünde yatay **≥ 100 m** | [Kanun 4][kiyi]; [Yön. 4, 16][kiyiy] |
| Yapılar kıyı kenar çizgisine **en çok 50 m** yaklaşır; arada yalnız yaya yolu, gezinti, dinlenme, seyir ve rekreaktif alan; taşıt yolu yapı yaklaşma sınırının gerisinde | [Kanun 5][kiyi] |
| Planlama için kıyı kenar çizgisinin tespiti zorunludur | [Kanun 5][kiyi] |
| Sahil şeridinde plan yoksa yapı yok; plan varsa konaklama hariç günübirlik | [Kanun 8][kiyi] |
| Birinci bölüm (ilk 50 m) açık alan; yeni taşıt yolu açılamaz | [Yön. 16–17][kiyiy] |
| İkinci bölümde günübirlik: emsal ≤ 0.20, 1 kat, H ≤ 4.50 m (asma katlı 5.50 m) | [Yön. 17][kiyiy] |
| Suni göl ve baraj gölünde sahil şeridi hükümleri uygulanmaz | [Yön. 4][kiyiy] |

### E.4 Sığınak (RG 25.8.1988/19910; köklü değişiklik 7.11.2025/33070)

| Kural | Madde |
|---|---|
| Sığınak emsale girmez; yer üstündeki ve kısmen gömülü olanı TAKS'a girer | [6][siginak] |
| Muafiyet: < 10 bağımsız bölümlü konut; emsale konu alanı < 1500 m² olan konut dışı; < 1000 m² resmî; < 2000 m² sanayi | [7][siginak] |
| Kişi başına ≥ 1 m² net; konutta kişi: 1 odalı 2, 2 odalı 3, 3 ve üstü 4; konaklamada yatak + %20; öbürlerinde emsale konu alan ÷ 20 | [8/1-a][siginak] |
| **Yeni millet bahçesi ≥ 15 000 m² ise alanın ≥ %3'ü genel sığınak** | [10][siginak] |
| Genel sığınak yeri AFAD'ın uygun görüşüyle imar planına işlenir | [15][siginak] |

### E.5 Enerji nakil hattı (Elektrik Kuvvetli Akım Tesisleri Yönetmeliği, RG 30.11.2000/24246)

**Yatay** — iletkenin en büyük salınımında yapının en çıkıntılı yerine ([44/i, Çizelge 5][ekat]):

| Gerilim (kV) | ≤ 1 | ≤ 36 | ≤ 72.5 | ≤ 170 | ≤ 420 |
|---|---|---|---|---|---|
| Yatay uzaklık (m) | 1 | 2 | 3 | 4 | 5 |

**Düşey** — en büyük salgıda, m ([44/h, Çizelge 8][ekat]); * yalıtılmış kabloda 0.5 m azalır:

| Altındaki yer | 0–1 | 1–17.5 | 36 | 72.5 | 170 | 420 kV |
|---|---|---|---|---|---|---|
| Köy ve şehir içi yol | 5.5* | 7 | 7 | 7 | 8 | 12 |
| Şehirler arası karayolu | 7 | 7 | 7 | 7 | 9 | 12 |
| Otoyol | 14 | 14 | 14 | 14 | 14 | 14 |
| Çıkılabilen düz damlı yapı | 2.5 | 3.5 | 3.5 | 4 | 5 | 8.7 |
| Çıkılmayan eğik damlı yapı | 2 | 3 | 3 | 3.5 | 5 | 8.7 |
| Ağaç | 1.5 | 2.5 | 2.5 | 3 | 3 | 5 |
| Tarla, çayır, otlak | 5* | 6 | 6 | 6 | 7 | 9.5 |

Bunlar **iletkenden** ölçülür, hat ekseninden değil. Plana çizilecek koridor = direk konsolu + salınım + Çizelge 5; konsol ve salınım
projeye bağlıdır. İrtifak ya da koridor genişliği bu yönetmelikte yoktur: DOĞRULANAMADI (hattı işleten kurumdan istenir).

---

## F. 2026 değişiklikleri (RG günlük fihristi, 1.1.2026–16.12.2026 taraması)

1.1.2026–16.12.2026 arasındaki her günün fihristi (3344 başlık, boş gün yok) anahtar sözcükle tarandı.

| RG tarihi | Değişiklik | Plana etkisi |
|---|---|---|
| [14.1.2026/33137](https://www.resmigazete.gov.tr/eskiler/2026/01/20260114-1.htm) | PAİY | işlendi (§A) |
| [22.1.2026/33145](https://www.resmigazete.gov.tr/eskiler/2026/01/20260122-2.htm) | MPYY: md. 5/1-f (cemevi) ve **EK-1a, 1c, 1ç, 1d, 1e gösterimleri** | plan gösterimleri yeni eklerden alınmalı |
| [24.1.2026/33147](https://www.resmigazete.gov.tr/eskiler/2026/01/20260124-3.htm) | Kıyı Kanunu Uygulama Yönetmeliği | işlendi (§E.3) |
| [22.5.2026](https://www.resmigazete.gov.tr/eskiler/2026/05/20260522-1.htm) | 7579 sayılı Kanun (3194'te de değişiklik) | işlendi (§B) |
| [1.7.2026/33297](https://www.resmigazete.gov.tr/eskiler/2026/07/20260701-7.htm) | PAİY 5/6, 22/2… | işlendi (§A.1) |
| [24.7.2026](https://www.resmigazete.gov.tr/eskiler/2026/07/20260724-16.htm) | Rüzgâr ve güneş santrallerinin imar ve ruhsat işlemleri (yeni yönetmelik) | yalnız bu santrallerin planı; parselasyonu yine AADHY ve BÖHHBÜY'e göre (md. 9) |

AADHY, BÖHHBÜY, Otopark, Sığınak, Yangın ve Karayolu Kenarı yönetmeliklerinde 2026'da değişiklik başlığı bulunmadı.

---

## H. Doğrulanamayanlar ve çelişkiler

1. **Enerji nakil hattının irtifak ya da koridor genişliği** — DOĞRULANAMADI. Yönetmelikte yalnız iletken uzaklıkları var.
2. **Bölge otoparkı için kişi ya da hektar başına resmî sayı** — yok (MPYY EK-2 otoparkı dışarıda bırakıyor). D.4'teki yöntem türetildi.
3. **Plandan yol ekseni, ada köşesi ve parsel köşesi hesaplama yöntemi** — BÖHHBÜY'de, AADHY'de ve TKGM 2025/4'te yok. Yalnız köşelerin
   koordinatla uygulanması ve kontrolü düzenlenmiş.
4. **Yuvarlama yönü** (alan ve DOPO) — hiçbir metinde yok. Basamak sayısı var: DOPO 7, alan 2 (dm²), koordinat 2 (cm).
5. **D.O.P.O. hesap cetveli ve tahsis cetvelinin resmî sütunları** — belge olarak isteniyor, form yayımlanmamış.
6. **Varsayılan bina derinliği ve blok boyu** — yürürlükteki PAİY'de yok.
7. **PAİY 6/2-a-1 blok başı satırı** — “+” RG'nin ilk metninde de basılmamış; toplama okuması yorumdur.
8. **Çelişki: ayırma çapında hatanın yeri** — AADHY 31/2 dışarıda kalan kısma, TKGM Örnek-2 giren kısma yazıyor (§B.9).
9. **Belediye imar yönetmelikleri** okunmadı; değerleri PAİY'den farklı olabilir.

---

## I. Kaynaklar

[paiy]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.23722.pdf
[ik]: https://www.mevzuat.gov.tr/MevzuatMetin/1.5.3194.pdf
[aadhy]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.34305.pdf
[aadhyek]: https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34305&MevzuatTur=7&MevzuatTertip=5
[tkgm]: https://mevzuat.tkgm.gov.tr/XydfED458VgerXzdswWeq23.aspx?Id=2746
[tkgmek]: https://mevzuat.tkgm.gov.tr/XzgqwEdjhbsghtYYunasdahFGJks22juytg.aspx?Id=2746
[ty73]: https://mevzuat.tkgm.gov.tr/XydfED458VgerXzdswWeq23.aspx?Id=631
[bohhbuy]: https://www.mevzuat.gov.tr/MevzuatMetin/21.5.201811962.pdf
[yanilma]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.39739.pdf
[mpyy]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.19788.pdf
[mpyyek]: https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19788&MevzuatTur=7&MevzuatTertip=5
[otopark]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.24408.pdf
[otoparkek]: https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24408&MevzuatTur=7&MevzuatTertip=5
[bykhy]: https://www.mevzuat.gov.tr/MevzuatMetin/21.5.200712937.pdf
[karayolu]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.4702.pdf
[ktk]: https://www.mevzuat.gov.tr/MevzuatMetin/1.5.2918.pdf
[kiyi]: https://www.mevzuat.gov.tr/MevzuatMetin/1.5.3621.pdf
[kiyiy]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.4897.pdf
[siginak]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.4883.pdf
[ekat]: https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.9949.pdf
