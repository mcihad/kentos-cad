# Mevzuat envanteri

Tarih: 26 Aralık 2026. Türkiye'de bir mimari projenin ve ruhsat dosyasının uyması gereken ya da gerekebilen kanun,
Cumhurbaşkanlığı kararnamesi, yönetmelik, tebliğ, genelge, ilke kararı, standart ve kılavuzların listesidir.
Bu bir envanterdir; hukuki görüş değildir ve bir projenin mevzuata uygun olduğunu göstermez. Madde metinleri burada
yoktur, ayrı bir işte alınacaktır.

## Nasıl okunur

- **Kimlik** (`IMAR-01` gibi) kalıcıdır: satır silinse de numara başka mevzuata verilmez, yenisi sona eklenir.
- **Ad** resmî metne bağlantıdır. Derlenmiş metin gecikebilir; son değişiklik ayrıca Resmî Gazete'den okunur.
- **İlk RG / Son değişiklik:** `gün.ay.yıl/sayı`; `M` mükerrer sayıdır. Son değişiklik, derlenmiş metindeki işaretlerden
  ve 2025–2026 Resmî Gazete taramasından alındı.
  - `görülmedi`: metinde değişiklik işareti bulunmadı. Hiç değişmediği anlamına gelmez, eski metinlerde işaret eksiktir.
  - `belirlenemedi`: değişiklik işareti okunamadı. `bakılmadı`: bakılmadı.
  - `yok`: yeni yayımlandı, sonrasında değişiklik görülmedi.
  - Kanunda değiştiren kanunun numarası yazılır. RG'si resmî listede yoksa kabul tarihi verilir.
- **Aşama:** plan, avan, ruhsat, uygulama (şantiye), iskân (yapı kullanma izni), işletme, tapu.
  **Disiplin:** Mim, İnş, Mak, Elk, Har (harita), Pey (peyzaj), Jeo (jeoloji ve zemin), Şeh (plancı), İçm (iç mimar).
- **Denetlenebilirlik:**
  - `ölçüyle`: çizimdeki geometriden hesaplanır.
  - `modelden bilgi ister`: nesneye yazılmış bilgi gerekir (kullanım, malzeme, yangın sınıfı, yatak sayısı).
  - `beyan/belge`: ayrı belge, onay ya da kişi beyanı ister.
  - `yorum`: idarenin, kurulun ya da uzmanın takdirindedir.
- **KentOS:** bugünkü kodda okunan durum: `kısmen` ya da `yok`. Paket ve maddeler kodda doğrulandı. Bütünü denetlenen
  mevzuat olmadığı için hiçbir satırda `var` yoktur; madde düzeyindeki `var` alt listelerdedir.
- **Doğrulama:**
  - `madde`: yazılan maddelerin başlığı ya da metni resmî metinde görüldü.
  - `kimlik`: ad, sayı, tarih resmî kaynakta görüldü (standartta: numarası resmî bir metinde anılıyor); maddeleri
    incelenmedi.
  - `yalnız başlık`: resmî listede başlığı görüldü, metni okunmadı.
  - `doğrulanmadı`: resmî kaynakta görülemedi.

## 2025–2026 değişiklikleri: KentOS kurallarını etkileyenler

KentOS'taki kural paketlerinin en yeni sürüm tarihi 1.7.2026'dır. Sivas satırı dışındakiler pakette yoktur ya da eski kalmıştır.

| Mevzuat | Değişiklik | KentOS'a etkisi |
|---|---|---|
| IMAR-02 PAİY | 24.12.2026/33470: 5/35; 28/8 sanayi yapısında asma kat; 57/2-b yeni belgeler (1.1.2027); 57/31 mesleki sorumluluk sigortası (1.1.2028); 58/1 esaslı tadilatta yangın ve deprem güncel mevzuata, kalanı ruhsat tarihindekine göre; 59/1 balkonda, 59/4-c terasta cam panel; 64/1 yaşam döngüsü analizi (1.1.2027); Geç. 3/10 kalktı; Ek-9 ve Ek-10 formları (1.7.2027) | `mimari-mevzuat` kat yüksekliği kuralı (28/1) 28/8'i bilmez; öbürleri için kural yok |
| IMAR-02 PAİY Geç. 7 | Ofisin konuta dönüştürülmesi: yürütmesi durduruldu (Danıştay 6. D., 12.10.2026, E.2026/3769) | kural yok; yazılacaksa bu durumla |
| YANGIN-02 yeni yangın yönetmeliği | 27.11.2026/33443; 1.1.2028'de yürürlüğe girer, bugünkünü kaldırır. Kaçış uzaklığı, merdiven sayısı, kapı, koridor, yağmurlama eşikleri değişir | bütün yangın kuralları (`arch/fire_audit.rs`, iki paket) yalnız bugünkü yönetmeliğe göre; ruhsat başvuru tarihine göre iki sürüm gerekir (yeni yönetmelik Geç. 4/2) |
| Sivas İmar Yönetmeliği (YEREL-23) | 16.5.2026/33255: 23/1-f, 28/1-b, 28/1-c, 28/1-ç, 34/1, 40/4, 41/2 değişti; 23/3 ve 40/5-f kalktı | pakette iki sürüm var, başvuru gününe göre okunur (ADR 9514): 28/1-b, c, ç ve 34/1. Okunmayan: 23/1-f (yan bahçe, kat kat) ve 41/2'nin ön bahçede yol kotu cümlesi |
| TESISAT-01 Otopark | 27.12.2025/33120: 10/1 parsel eşiği 250 → 500 m²; Ek-1 hastane 75 → 85 m² | kodda hastane satırı yok; eklenirse yeni değerle |
| TESISAT-02 Sığınak | 7.11.2025/33070: 5–8, 10, 12, 14–17, 19, 23 | kod 7/a–c ve 8'i yeni metinden okur. Resmî bina 1000 m², konaklama 50 yatak, bakım ve sağlık 25 yatak, sanayi 2000 m² istisnaları (7/b, ç, d) sorulmaz; konut dışı kişi sayısı emsal alanı yerine brüt alanla bulunur |
| ENERJI-02 Enerji performansı | 24.6.2025/32936; 16.5.2026/33255: 27/A, 27/B (en az 10 000 m² yapıda yaşam döngüsü değerlendirmesi, 1.1.2027); 25.12.2026/33471: 5/1 | kural yok |
| ENERJI-04 TS 825 | 20.2.2025/32819: yeni TS 825 zorunlu; 26.8.2008/26979 tebliğinin yerine | kural yok |
| IMAR-01, MULK-01, DENETIM-01 | 7579 sayılı Kanun (22.5.2026/33261): İmar K. 28, 40, 42, 44; Kat Mülkiyeti K. 35, 37, 70; Yapı Denetimi K. 1, 12 ve zemin etüdü kuruluşu | ölçü kuralı değişmedi; ruhsat belgeleri değişti |
| Genelge 2026/14 | 17.12.2026: zemin etüdü yalnız belgeli kuruluşça; önce pilot ilde | ruhsat belge listesi |
| DIJITAL-01, DIJITAL-02 dijital yönetmelikler | 5.8.2026/33331; ilk zorunluluk 1.9.2027 | `dijital-proje` paketinde |
| YAPI-06 hafif çelik | 17.5.2026/33256; 20.12.2026/33466 | kural yok |
| DENETIM-08 tasarım gözetimi | 24.12.2026/33470: 18/1-a ve Ek-2 Y-1 kalktı (1.1.2027) | kural yok |
| KULLANIM-02 iş yeri açma | 11.12.2025/33104 ve 10.12.2026/33456 | kural yok |

## Normlar hiyerarşisi

| Sıra | Tür | Kim çıkarır | Bu alandaki örnek |
|---|---|---|---|
| 1 | Anayasa ve kanun | TBMM | 3194, 634, 2863, 6306 |
| 2 | Cumhurbaşkanlığı kararnamesi | Cumhurbaşkanı | CBK 1 (ÇŞİDB'nin yetkileri) |
| 3 | Yönetmelik (Cumhurbaşkanı kararıyla) | Cumhurbaşkanı | yangın, turizm tesisleri |
| 4 | Yönetmelik (bakanlık, kurum) | Bakanlık | PAİY, TBDY, Otopark |
| 5 | Tebliğ | Bakanlık | TS 825 tebliği, zemin etüdü tebliği |
| 6 | Genelge, yönerge, ilke kararı | Bakanlık, kurul | PAİY genelgesi 2018/04, doğal sit ilke kararları |
| 7 | Standart | TSE | yönetmelik ya da tebliğ andığında bağlar: TS 9111, TS 825, TS 500 |
| 8 | İmar planı ve plan notu | belediye, valilik, Bakanlık | uygulama imar planı |
| 9 | Yerel imar yönetmeliği | büyükşehir ya da il belediyesi; Bakanlık onaylar, RG'de yayımlanır (3194 Ek 5, PAİY 69/1) | İstanbul, Ankara, İzmir, Sivas |

**Çatışınca hangisi uygulanır (PAİY 69'dan):**

1. PAİY'nin **değiştirilemeyen** hükümleri: birinci, ikinci, altıncı, yedinci, sekizinci, dokuzuncu bölümler, geçici
   maddeler ve 19 ile 20. maddeler (69/2). Madde numarasıyla: **1–5, 19, 20, 54–72 ve geçici maddeler.** Plan ya da
   yerel yönetmelik bunlara aykırıysa aykırı hüküm uygulanmaz. Yöreye özgü ek tanım yapılabilir.
2. Kalan maddelerde (**6–18 ve 21–53**) sıra: **plan ve plan notu → yerel yönetmelik → PAİY** (69/3).
3. Bakanlık değiştirilemeyen bir hükmü değiştirirse yerel yönetmelikte beklemeden uygulanır (69/4).
4. Kamu yatırımında önce plan, sonra PAİY uygulanır (69/5).
5. Tereddütte sıra: idare → büyükşehir belediyesi → Bakanlık (69/6).

Yangın, deprem, otopark, sığınak, asansör ve erişilebilirlik kuralları ayrı yönetmeliklerdir. Bu 69. madde sıralaması
yalnız PAİY içindir. Otopark sayısı yerelde yalnız **artırılabilir** (Otopark 8/2). Aynı ölçüye iki yönetmelik kural
koyuyorsa ikisi de sağlanır; PAİY 31/1-a buna örnektir: merdiven 1,20 m'den ve yangın hesabının genişliğinden az olamaz.

Kademeli planlarda üst plan alt planı bağlar (3194 md. 6 ve 8; IMAR-04).

## Sayılar

| Başlık | Kimlik | Kayıt | madde | kimlik | yalnız başlık | doğrulanmadı |
|---|---|---:|---:|---:|---:|---:|
| 1 İmar ve planlama | `IMAR` | 76 | 33 | 26 | 17 | 0 |
| 2 Dijital proje ve BIM | `DIJITAL` | 9 | 3 | 6 | 0 | 0 |
| 3 Yapı denetimi, müelliflik ve sorumluluk | `DENETIM` | 47 | 8 | 31 | 8 | 0 |
| 4 Yapı ve deprem | `YAPI` | 39 | 6 | 27 | 5 | 1 |
| 5 Yangın | `YANGIN` | 11 | 5 | 6 | 0 | 0 |
| 6 Erişilebilirlik | `ERISIM` | 16 | 8 | 8 | 0 | 0 |
| 7 Otopark, sığınak, asansör ve tesisat | `TESISAT` | 50 | 16 | 25 | 6 | 3 |
| 8 Enerji, çevre, su ve gürültü | `ENERJI` | 54 | 12 | 32 | 10 | 0 |
| 9 Yapı malzemeleri | `URUN` | 14 | 0 | 12 | 2 | 0 |
| 10 Koruma alanları ve kısıtlar | `KORUMA` | 72 | 25 | 41 | 5 | 1 |
| 11 Mülkiyet, tapu ve kadastro | `MULK` | 24 | 6 | 15 | 2 | 1 |
| 12 Kullanıma özel kurallar | `KULLANIM` | 120 | 60 | 53 | 4 | 3 |
| 13 Şantiye güvenliği | `SANTIYE` | 17 | 3 | 9 | 5 | 0 |
| 14 Çizim standartları | `CIZIM` | 13 | 0 | 4 | 0 | 9 |
| 15 Yerel düzey | `YEREL` | 23 | 9 | 14 | 0 | 0 |
| **Toplam** | | **585** | **194** | **309** | **64** | **18** |

## 1. İmar ve planlama

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| IMAR-01 | [İmar Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3194&MevzuatTur=1&MevzuatTertip=5) | Kanun 3194 | 9.5.1985/18749 | 7579 s. K. (22.5.2026/33261) | plan, ruhsat, iskân / hepsi | 21, 22, 26–32, 34–37, Ek 1; liste: [İmar Kanunu](#madde-imar) | ölçüyle, modelden bilgi ister, beyan/belge, yorum | yok (yalnız dolaylı) | madde |
| IMAR-02 | [Planlı Alanlar İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23722&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23722) | 3.7.2017/30113 | 24.12.2026/33470 | plan, avan, ruhsat, iskân / Mim | bütün liste: [PAİY](#madde-paiy) | ölçüyle, modelden bilgi ister, beyan/belge, yorum | kısmen: `mimari-mevzuat`, `tr-mevzuat`, `arch/regulation_audit.rs`, `railing_audit.rs` (maddeler alt listede) | madde |
| IMAR-03 | [Plansız Alanlar İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4882&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4882) | 2.11.1985/18916 M | 17.10.2024/32695 | ruhsat / Mim | 13–15, 17, 19–30, 33, 34, 36, 39 yapı; 43–61 köy ve mezra; 62–64 iskân dışı alan | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| IMAR-04 | [Mekânsal Planlar Yapım Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19788&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 19788) | 14.6.2014/29030 | 22.1.2026/33145 | plan / Şeh | 6, 7, 9 plan ilkeleri; 12 yürüme mesafeleri; 21, 23, 24, 26; 28–30; Ek-1 gösterim, Ek-2 donatı standardı | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| IMAR-05 | [Arazi ve Arsa Düzenlemeleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34305&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34305) | 22.2.2020/31047 | 13.12.2025/33106 | plan, tapu / Har, Şeh | 17–23 düzenleme ve ortaklık payı; 34 | ölçüyle, beyan/belge | yok | madde |
| IMAR-06 | [Kırsal Mahalle ve Kırsal Yerleşik Alan Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=38529&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 38529) | 15.4.2021/31455 | görülmedi | plan, ruhsat / Mim, Şeh | 5, 6, 8–11 (kırsal yerleşik alan; muafiyet ve indirim) | beyan/belge, yorum | yok | madde |
| IMAR-07 | [İmar Kanununun Ek 7 nci Maddesinin Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39747&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39747) | 5.10.2022/31974 | görülmedi | ruhsat / Mim, Pey | madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| IMAR-08 | [Plân Yapımını Yükümlenecek Müelliflerin Yeterliliği Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9836&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9836) | 7.1.2006/26046 | 20.9.2023/32315 | plan / Şeh | plan müellifi yeterliği | beyan/belge | yok | kimlik |
| IMAR-09 | [İmar Kanununun 38 inci Maddesinde Sayılan Mühendisler, Mimarlar ve Şehir Plancıları Dışında Kalan Fen Adamlarının Yetkî, Görev ve Sorumlulukları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4876&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4876) | 2.11.1985/18916 | görülmedi | ruhsat / Mim, İnş | fen adamlarının yetki sınırı | beyan/belge | yok | kimlik |
| IMAR-10 | [Tasarrufu Kısıtlanan Bina, Arsa ve Arazi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4660&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4660) | 17.11.1986/19284 | 15.5.1987/19461 | plan, ruhsat / Mim, Şeh | belli yerlerde bina ve arsa kısıtı; madde madde bakılmadı | beyan/belge, yorum | yok | kimlik |
| IMAR-11 | [Bisiklet Yolları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34025&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34025) | 12.12.2019/30976 | görülmedi | plan, uygulama / Har, Pey | 4, 7 ayrılmış yol, 9–13 (13 boyuna eğim), 15, 16, 17 park istasyonu | ölçüyle | yok | madde |
| IMAR-12 | [Yaya Yolları ve Kaldırımların Tasarım Kuralları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40855&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40855) | 7.11.2023/32362 | görülmedi | plan, uygulama / Pey, Mim | 4, 5 kaldırım şeritleri, 7 eğimi %8'i aşan yolda merdiven, 9, 11 | ölçüyle, modelden bilgi ister | yok | madde |
| IMAR-13 | [Gecekondu Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=775&MevzuatTur=1&MevzuatTertip=5) | Kanun 775 | 30.7.1966/12362 | 7534 s. K. (kabul 5.12.2024) | plan, ruhsat / Mim, Şeh | 17, 18, 19, 26 (ıslah, önleme bölgeleri, ruhsatsız yapı) | beyan/belge, yorum | yok | madde |
| IMAR-14 | [Gecekondu Kanunu Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4890&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4890) | 17.10.1966/12428 | 3.4.2012/28253 | plan, ruhsat / Mim, Şeh | 59, 65 (konut alanı üst sınırı), 70 (parsel boyutu), 73 | ölçüyle, beyan/belge | yok | madde |
| IMAR-15 | [Afet Riski Altındaki Alanların Dönüştürülmesi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6306&MevzuatTur=1&MevzuatTertip=5) | Kanun 6306 | 31.5.2012/28309 | 7566 s. K. (kabul 4.12.2025) | ruhsat / Mim, İnş | 3, 6, 6/A; Geç. 5 | beyan/belge, yorum | yok | kimlik |
| IMAR-16 | [6306 Sayılı Kanunun Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16849&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 16849) | 15.12.2012/28498 | 4.2.2026/33158 | ruhsat / Mim, İnş | 4, 5, 7, 8, 18 | beyan/belge, yorum | yok | madde |
| IMAR-17 | [Umumi Hayata Müessir Afetler Dolayısiyle Alınacak Tedbirlerle Yapılacak Yardımlara Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7269&MevzuatTur=1&MevzuatTertip=3) | Kanun 7269 | 25.5.1959/10213 | 7456 s. K. (15.7.2023/32249) | plan, ruhsat / İnş, Jeo | 2 afet bölgesi, 3 yapı yönetmeliği, 13, 15, 29 | beyan/belge, yorum | yok | madde |
| IMAR-18 | [Afet Bölgelerinde Yapılacak Yapılar Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11445&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 11445) | 14.7.2007/26582 | görülmedi | ruhsat / İnş, Mim | 4, 6 | beyan/belge, yorum | yok | madde |
| IMAR-19 | [Kıyı Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3621&MevzuatTur=1&MevzuatTertip=5) | Kanun 3621 | 17.4.1990/20495 | 7566 s. K. (kabul 4.12.2025) | plan, ruhsat / Mim, Şeh | 4 tanım, 5 genel esaslar, 6 kıyıda yapı, 7 dolgu, 8 plansız sahil şeridi | ölçüyle, beyan/belge | yok | madde |
| IMAR-20 | [Kıyı Kanununun Uygulanmasına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4897&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4897) | 3.8.1990/20594 | 24.1.2026/33147 | plan, ruhsat / Mim, Şeh | 4 sahil şeridi (en az 100 m; yapı kıyı kenar çizgisine en çok 50 m yaklaşır), 12–18 | ölçüyle, beyan/belge | yok | madde |
| IMAR-21 | [Kıyı Yapı ve Tesislerinde Plânlama ve Uygulama Sürecine İlişkin Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=14258&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 14258) | 6.7.2011/27986 | görülmedi | plan / Şeh | kıyı yapısı ve tesisi planlaması; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-22 | [Boğaziçi Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2960&MevzuatTur=1&MevzuatTertip=5) | Kanun 2960 | 22.11.1983/18229 | 3290 s. K. (kabul 22.5.1986) | plan, ruhsat / Mim, Şeh | 3, 10–13 (yetki, izin, yapı esasları) | ölçüyle, beyan/belge, yorum | yok | madde |
| IMAR-23 | [Yıpranan Tarihi ve Kültürel Taşınmaz Varlıkların Yenilenerek Korunması ve Yaşatılarak Kullanılması Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5366&MevzuatTur=1&MevzuatTertip=5) | Kanun 5366 | 5.7.2005/25866 | 7247 s. K. (kabul 18.6.2020) | plan, avan / Mim, Şeh | 2, 3, 4 (yenileme alanı, avan proje) | beyan/belge, yorum | yok | madde |
| IMAR-24 | [Yıpranan Tarihi ve Kültürel Taşınmaz Varlıkların Yenilenerek Korunması ve Yaşatılarak Kullanılması Hakkında Kanunun Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20059668&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (BKK 2005/9668) | 14.12.2005/26023 | 3.5.2019/30763 | plan, avan / Mim, Şeh | 5, 14–17 etap ve yenileme avan projesi, 22 | beyan/belge, yorum | yok | madde |
| IMAR-25 | [Toplu Konut Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2985&MevzuatTur=1&MevzuatTertip=5) | Kanun 2985 | 17.3.1984/18344 | 7579 s. K. (22.5.2026/33261) | avan / Mim | TOKİ'nin yetkisi ve toplu konut | beyan/belge | yok | kimlik |
| IMAR-26 | [Organize Sanayi Bölgeleri Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4562&MevzuatTur=1&MevzuatTertip=5) | Kanun 4562 | 15.4.2000/24021 | 7555 s. K. (kabul 20.7.2025) | plan, ruhsat, iskân / Mim, İnş | 4 (yer seçimi, plan, ruhsat ve izinlerin OSB'ce verilmesi) | beyan/belge | yok | madde |
| IMAR-27 | [Organize Sanayi Bölgeleri Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31245&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31245) | 2.2.2019/30674 | 6.11.2026/33422 | plan, ruhsat / Mim, İnş | 36–45; 42 ruhsat, 43 sanayi parselinde yapı | ölçüyle, beyan/belge | yok | madde |
| IMAR-28 | [Organize Sanayi Bölgeleri Yer Seçimi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31246&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31246) | 2.2.2019/30674 | görülmedi | plan / Şeh, Jeo | 4, 6, 7 | beyan/belge, yorum | yok | madde |
| IMAR-29 | [Endüstri Bölgeleri Kanunu (Endüstri Bölgeleri Kanunu ve Organize Sanayi Bölgeleri Kanununda Değişiklik Yapılması Hakkında Kanun)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4737&MevzuatTur=1&MevzuatTertip=5) | Kanun 4737 | 19.1.2002/24645 | 7555 s. K. (kabul 20.7.2025) | plan, ruhsat / Mim | 4/A plan, 4/Ç | beyan/belge | yok | madde |
| IMAR-30 | [Endüstri Bölgeleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=33710&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 33710) | 6.8.2019/30854 | görülmedi | plan, ruhsat / Mim | 13, 14, 16, 17 | ölçüyle, beyan/belge | yok | madde |
| IMAR-31 | [Serbest Bölgeler Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3218&MevzuatTur=1&MevzuatTertip=5) | Kanun 3218 | 15.6.1985/18785 | 7435 s. K. (kabul 26.1.2023) | plan, ruhsat / Mim | 5 | beyan/belge | yok | kimlik |
| IMAR-32 | [Serbest Bölgeler Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34473&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34473) | 10.3.1993/21520 | 6.2.2026/33160 | ruhsat / Mim | madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-33 | [Teknoloji Geliştirme Bölgeleri Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4691&MevzuatTur=1&MevzuatTertip=5) | Kanun 4691 | 6.7.2001/24454 | 7346 s. K. (kabul 21.12.2021) | plan, ruhsat / Mim | 4 (yer, plan, ruhsat) | beyan/belge | yok | madde |
| IMAR-34 | [Teknoloji Geliştirme Bölgeleri Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=22742&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 22742) | 10.8.2016/29797 | 27.3.2025/32854 | ruhsat / Mim | 20, 22, 23, 31 | ölçüyle, beyan/belge | yok | madde |
| IMAR-35 | [Tarıma Dayalı İhtisas Organize Sanayi Bölgeleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24116&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24116) | 25.11.2017/30251 | 4.10.2022/31973 | plan, ruhsat / Mim | 22–38; 28, 29 yapılaşma | ölçüyle, beyan/belge | yok | madde |
| IMAR-36 | [Yapı Kayıt Belgesi Verilmesine İlişkin Usul ve Esaslar](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24652&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 24652) | 6.6.2018/30443 | 8.5.2020/31121 | ruhsat (mevcut yapı) / Mim | 4 (31.12.2017'den önceki yapı), 5, 6, 8 kapsam dışı yerler | beyan/belge | yok | madde |
| IMAR-37 | [İskan Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5543&MevzuatTur=1&MevzuatTertip=5) | Kanun 5543 | 26.9.2006/26301 | 7421 s. K. (kabul 16.11.2022) | avan / Mim | iskân konutları | beyan/belge | yok | kimlik |
| IMAR-38 | [Köy Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=442&MevzuatTur=1&MevzuatTertip=3) | Kanun 442 | 7.4.1924/68 | 7447 s. K. (kabul 30.3.2023) | plan, ruhsat / Mim | Ek 13 köy yerleşme planı ve arsa satışı | beyan/belge | yok | kimlik |
| IMAR-39 | [İmar Planı Değişikliğine Dair Değer Artış Payı Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=42711&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 42711) | 22.11.2025/33085 | görülmedi | plan, ruhsat / Mim | 6, 7 | ölçüyle, beyan/belge | yok | madde |
| IMAR-40 | [Rüzgâr ve Güneş Enerjisine Dayalı Elektrik Üretim Tesislerinin İmar ve Ruhsat İşlemlerine İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46220&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46220) | 24.7.2026/33319 | görülmedi | plan, ruhsat / Mim, Elk | 4, 10–12 | beyan/belge | yok | madde |
| IMAR-41 | [Mimarlık, Peyzaj Mimarlığı, Mühendislik, Kentsel Tasarım Projeleri, Şehir ve Bölge Planlama ve Güzel Sanat Eserleri Yarışmaları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4716&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4716) | 24.12.2002/24973 | 13.8.2004/25552 | avan / Mim, Şeh, Pey | yarışma projesi usulü | beyan/belge | yok | kimlik |
| IMAR-42 | [Kamulaştırma Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2942&MevzuatTur=1&MevzuatTertip=5) | Kanun 2942 | 8.11.1983/18215 | 7588 s. K. (kabul 2.7.2026) | plan, tapu / Şeh, Har | plan uygulaması ve kamulaştırma | beyan/belge | yok | kimlik |
| IMAR-43 | [Taşınmaz Mal Zilyedliğine Yapılan Tecavüzlerin Önlenmesi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3091&MevzuatTur=1&MevzuatTertip=5) | Kanun 3091 | 15.12.1984/18606 | belirlenemedi | tapu | taşınmaza tecavüz | beyan/belge | yok | kimlik |
| IMAR-44 | [Kabahatler Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5326&MevzuatTur=1&MevzuatTertip=5) | Kanun 5326 | 31.3.2005/25772 M | 7593 s. K. (kabul 8.8.2026) | uygulama | işgal, gürültü, inşaat atığı kabahatleri | beyan/belge | yok | kimlik |
| IMAR-45 | [Türk Ceza Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5237&MevzuatTur=1&MevzuatTertip=5) | Kanun 5237 | 12.10.2004/25611 | 7593 s. K. (kabul 8.8.2026) | ruhsat | 184 imar kirliliği | beyan/belge | yok | kimlik |
| IMAR-46 | [İdari Yargılama Usulü Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2577&MevzuatTur=1&MevzuatTertip=5) | Kanun 2577 | 20.1.1982/17580 | belirlenemedi | ruhsat | plan ve ruhsat davalarında süre | beyan/belge | yok | kimlik |
| IMAR-47 | [İklim Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7552&MevzuatTur=1&MevzuatTertip=5) | Kanun 7552 | 9.7.2025/32951 | belirlenemedi | plan / Şeh | yerel iklim planları; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-48 | [Cumhurbaşkanlığı Teşkilatı Hakkında Cumhurbaşkanlığı Kararnamesi (Kararname Numarası: 1)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=1&MevzuatTur=19&MevzuatTertip=5) | CB Kararnamesi 1 | 10.7.2018/30474 | 31.10.2026/33416 | plan, ruhsat / hepsi | ÇŞİDB'nin görevleri (97 ve devamı): resen plan ve ruhsat | beyan/belge | yok | madde |
| IMAR-49 | [PAİY uygulama açıklamaları](https://mevzuat.csb.gov.tr/) | Genelge 2018/04 (ÇŞİDB) | 6.4.2018 | — | ruhsat / Mim | emsal dışı alan, TAKS, umumi bina ortak alanı, tadilat, Geç. 3 | ölçüyle, yorum | yok | madde |
| IMAR-50 | [Planlarda yapı yüksekliği](https://mevzuat.csb.gov.tr/) | Genelge 2006/13 (ÇŞİDB) | 19.7.2006 | — | plan / Şeh | yüksekliğin planda gösterilmesi | beyan/belge | yok | madde |
| IMAR-51 | [İmar Kanunu 27. madde uygulaması](https://mevzuat.csb.gov.tr/) | Genelge 2014/15 (ÇŞİDB) | 24.6.2014 | — | ruhsat / Mim | köyde yapı | beyan/belge, yorum | yok | madde |
| IMAR-52 | [Plan işlem numarası](https://mevzuat.csb.gov.tr/) | Genelge 2013/41 (ÇŞİDB) | 2013 | — | plan / Şeh | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-53 | [Mücavir alan](https://mevzuat.csb.gov.tr/) | Genelge 2013/22 (ÇŞİDB) | 2013 | — | plan | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-54 | [Plana esas jeolojik etüt](https://mevzuat.csb.gov.tr/) | Genelge 2011/9 (ÇŞİDB) | 2011 | — | plan / Jeo | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-55 | [28. madde uygulaması](https://mevzuat.csb.gov.tr/) | Genelge 2010/2 (ÇŞİDB) | 2010 | — | ruhsat | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-56 | [Kıyı](https://mevzuat.csb.gov.tr/) | Genelge 2010/16 (ÇŞİDB) | 2010 | — | plan / Şeh | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-57 | [Köy yerleşik alanı](https://mevzuat.csb.gov.tr/) | Genelge 2008/4 (ÇŞİDB) | 2008 | — | plan, ruhsat | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-58 | [Görüntü kirliliği](https://mevzuat.csb.gov.tr/) | Genelge 2014/26 (ÇŞİDB) | 2014 | — | ruhsat / Mim | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-59 | [Millet bahçesi](https://mevzuat.csb.gov.tr/) | Genelge 2020/16 (ÇŞİDB) | 2020 | — | plan, avan / Pey | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-60 | [Rekreatif iskele](https://mevzuat.csb.gov.tr/) | Genelge 2021/5 (ÇŞİDB) | 2021 | — | plan, avan | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-61 | [442 sayılı Köy Kanunu uygulaması](https://mevzuat.csb.gov.tr/) | Genelge 2025/6 (ÇŞİDB) | 2025 | — | plan, ruhsat | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-62 | İmar Mevzuatı Açıklamalı Soru Cevap Rehberi | Kılavuz (ÇŞİDB) | 25.9.2026 | — | ruhsat / Mim | içeriği okunmadı; Bakanlığın PAİY yorumları burada | — | yok | yalnız başlık |
| IMAR-63 | Kentsel Tasarım Projeleri Yönergesi | Yönerge (ÇŞİDB, no 58234) | 2.4.2018 | — | plan, avan / Şeh, Mim | içeriği okunmadı | — | yok | yalnız başlık |
| IMAR-64 | [Stratejik Çevresel Değerlendirme Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23492&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23492) | 8.4.2017/30032 | görülmedi | plan / Şeh | plan ve programlarda stratejik çevresel değerlendirme; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-65 | [Belediyelerin Arsa, Konut ve İşyeri Üretimi, Tahsisi, Kiralaması ve Satışına Dair Genel Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9464&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9464) | 29.9.2005/25951 | 23.5.2019/30782 | plan, avan / Mim, Şeh | belediyenin arsa, konut ve iş yeri üretimi; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-66 | [Kamunun Mülkiyetinde veya Kullanımında Olan Yerlerde Kentsel Dönüşüm ve Gelişim Alanı İlân Edilmesinin Usul ve Esaslarına İlişkin Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16324&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 16324) | 4.7.2012/28343 | bakılmadı | plan / Şeh | kamu taşınmazında kentsel dönüşüm ve gelişim alanı ilanı; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-67 | [Kıyı Tesisi Yapım Taleplerinin Değerlendirilmesine Dair Tebliğ (Tebliğ No: 2009/2)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12930&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 12930) | 15.3.2009/27170 | bakılmadı | plan, ruhsat / Mim, Şeh | kıyı tesisi yapım talebi; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-68 | [Afetlerin Genel Hayata Etkililiğine İlişkin Temel Kurallar Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4903&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4903) | 21.9.1968/13007 | görülmedi | plan / Jeo, İnş | afetin genel hayata etkili sayılması; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-69 | [Kuzey Ankara Girişi Kentsel Dönüşüm Projesi Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5104&MevzuatTur=1&MevzuatTertip=5) | Kanun 5104 | 12.3.2004/25400 | belirlenemedi | plan, ruhsat / Mim, Şeh | yalnız Kuzey Ankara Girişi proje alanı | beyan/belge | yok | kimlik |
| IMAR-70 | [Kuzey Ankara Girişi Kentsel Dönüşüm Projesi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10122&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10122) | 14.4.2006/26139 | 10.10.2006/26315 | plan, ruhsat / Mim, Şeh | yalnız Kuzey Ankara Girişi proje alanı | beyan/belge | yok | kimlik |
| IMAR-71 | [Arsa Üretimi ve Değerlendirilmesi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=1164&MevzuatTur=1&MevzuatTertip=5) | Kanun 1164 | 10.5.1969/13195 | belirlenemedi | plan, tapu | arsa üretimi; madde madde bakılmadı | beyan/belge | yok | kimlik |
| IMAR-72 | [İmar yönetmeliklerinin onayı (Ek 5)](https://mevzuat.csb.gov.tr/) | Genelge 2013/13 (ÇŞİDB) | 29.5.2013 | — | plan / Şeh | içeriği okunmadı; yerel yönetmelik için önemli | beyan/belge | yok | yalnız başlık |
| IMAR-73 | [Kıyı yapılarında planlama süreci](https://mevzuat.csb.gov.tr/) | Genelge 2010/5 (ÇŞİDB) | 5.4.2010 | — | plan / Şeh | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-74 | [Çevre düzeni planları](https://mevzuat.csb.gov.tr/) | Genelge 2008/5 (ÇŞİDB) | 6.6.2008 | — | plan / Şeh | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-75 | [Kıyı kenar çizgisi tespitleri](https://mevzuat.csb.gov.tr/) | Genelge 3621/3830 (ÇŞİDB) | 30.6.2005 | — | plan / Har, Şeh | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| IMAR-76 | [İskân dışı alanda ifraz](https://mevzuat.csb.gov.tr/) | Genelge 96061 (ÇŞİDB) | 6.12.2001 | — | plan / Har | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

<a id="madde-imar"></a>
### Madde listesi: İmar Kanunu (3194)

| Madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| 5 | Tanımlar | yapı, bina, kat, nazım ve uygulama planı | yok |
| 6, 8, 9 | Plan kademeleri, yapımı, Bakanlık yetkisi | geçerli plan ve onaylayan idare | yok |
| 15–17 | İfraz, tevhit, bitişik kamu parseli | parselin yapıya elverişliliği | yok |
| 18, 19 | Arazi ve arsa düzenlemesi | parsel düzenlemeden geçti mi | yok |
| 20, 21 | Yapı ve ruhsat zorunluluğu | hangi iş ruhsat ister | yok |
| 22 | Ruhsat başvurusu | tapu, mimari, statik, elektrik ve tesisat projeleri | yok |
| 23 | Altyapısı olmayan yerde ruhsat | bir kısmı iptal (AYM, yürürlük 13.7.2026) | yok |
| 26 | Kamu yapısı | avan projeyle ruhsat | yok |
| 27 | Köyde yapı | köy yerleşik alanında ruhsat aranmayan yapı, proje onayı | yok |
| 28 | Müellif, fenni mesul, şantiye şefi | kimlik ve yetki (7579 ile değişti) | yok |
| 29 | Ruhsat süresi | başlama 2 yıl, bitirme 5 yıl | yok |
| 30, 31 | Yapı kullanma izni | projeye uygun bitmiş yapı | yok |
| 32, 42 | Ruhsatsız yapı, yaptırım | aykırılığın türü | yok |
| 34, 35 | Yol ve kaldırım işgali; ön bahçe seviyesi | ön bahçe kaldırımın altına inemez | yok |
| 36 | Kapıcı dairesi ve sığınak | yönetmelikteki ölçü | kısmen (PAİY 44, Sığınak) |
| 37 | Otopark | yer ayrılmadan ruhsat verilmez | kısmen (Otopark Y.) |
| 39–41 | Tehlikeli yapı, umumi mahzur, muvakkat | belge | yok |
| Ek 1 | Engelliler | TSE standartlarına uyum | yok |
| Ek 2, Ek 11 | İbadet yeri, cemevi | planda yer | yok |
| Ek 5 | Yerel yönetmelik onayı | Bakanlık onayı ve RG yayımı | yok |
| Ek 6, 7, 9, 12 | Bisiklet yolu, Ek 7 uygulaması, haberleşme, 7557 ile gelen hüküm | belge | yok |
| Geç. 16, 21 | Yapı kayıt belgesi; güçlendirme izni | belge | yok |

İptaller: 18. maddede “fiilî kullanım esasına göre” (E.2026/22, K.2026/179; yürürlük 17.9.2027) ve 18–19 dolayında bir
fıkra (E.2025/237, K.2026/130; yürürlük 27.8.2027). Tarihler derlenmiş metnin notlarındandır; ikinci iptalin hangi
fıkra olduğu doğrulanmadı.

<a id="madde-paiy"></a>
### Madde listesi: Planlı Alanlar İmar Yönetmeliği (PAİY)

“Değişir” sütunu: `hayır` ise plan da yerel yönetmelik de değiştiremez (69/2).

| Madde | Konu | Ne denetlenir | Değişir | KentOS |
|---|---|---|---|---|
| 4 | Tanımlar | ara kat, bodrum, subasman, umumi bina, kullanım tanımları | hayır | kısmen: 4/1-tt, 4/1-cccc, 4/1-yyy |
| 5 | Genel ilkeler | 5/5, 5/6, 5/8 emsal dışı alan, 5/11, 5/25, 5/27, 5/35 | hayır | kısmen: 5/5, 5/6, 5/8, 5/11, 5/25 |
| 6 | Parsel büyüklüğü | en az cephe ve derinlik | evet | yok |
| 7, 8 | İfraz, tevhit, parsel | ifraza ve yapıya elverişlilik | evet | yok |
| 9 | Yol genişliğine göre kat | plan söylemiyorsa kat adedi | evet | kısmen: 9/1-c |
| 10–14 | Kotlandırma | ±0,00'ın yoldan ya da tabii zeminden alınması | evet | yok |
| 15–18 | Bahçe tesviyesi | bağımsız bölüm için kazı yasağı, dolgu | evet | yok |
| 19 | Kullanıma göre yapılaşma | kullanım ile plan fonksiyonu | hayır | yok |
| 20 | Taban alanı | TAKS ve dışında kalan alanlar | hayır | kısmen: 20/8-j |
| 21 | Katlar alanı | hangi alan sayılır | evet | kısmen (emsal çizelgesi) |
| 22 | Katlar alanına girmeyen | %30 sınırı ve istisnalar (5/8 ile) | evet | kısmen: 22/1-ç, f, g, j, k, l, m |
| 23 | Bahçe mesafeleri | ön 5, yan 3, arka 3 m; 4 kattan sonra her kat 0,50 m | evet | yok |
| 24 | Parselde birden çok bina | binalar arası uzaklık, yaklaşmaların toplamı | evet | yok |
| 25 | Eksik katlı bina | plandaki kattan az yapılması | evet | yok |
| 26 | İdarenin yükümlülüğü | — (belge) | evet | yok |
| 27 | Zorunlu mahaller | enerji odası, kazan dairesi, odunluk 5–10 m², sığınak | evet | yok |
| 28 | Kat yüksekliği | kullanıma göre en çok; iç yükseklik en az | evet | kısmen: 28/1-a, b, c, ç, d; 28/4–6 |
| 29 | Piyesler | oturma, yatak odası, mutfak, banyo, WC ölçüleri | evet | var: 29/1–4 |
| 30 | Giriş ve rampa | koridor 1,50 m, umumi binada 2,20 m; giriş kotu; rampa eğimi | evet | kısmen: 30/12 |
| 31 | Merdiven | kol 1,20 m, umumi binada 1,50 m, daire içi 1,00 m; basamak, sahanlık, ışık | evet | kısmen: 31/1-a, ç; 31/2-a, b, c; 31/6 |
| 32 | Işıklık, hava bacası | 1–6 kat 1,50 m ve 4,50 m²; 7+ kat 2,00 m ve 9,00 m²; baca 0,60 × 0,60 m | evet | kısmen: 32/2-a, 32/2-b, 32/3 |
| 33 | Bacalar | hangi mahalde duman bacası | evet | yok |
| 34 | Asansör | bodrum dâhil 3 katta yer, 4 katta zorunlu; kabin, kapı, sahanlık | evet | kısmen: 34/1, 34/2, 34/5, 34/8 |
| 35 | Akaryakıt istasyonu | uzaklık, plan | evet | yok |
| 36 | Su deposu | konutta 3 m³ (10 bölüme kadar), öbür 5, umumi ve yüksek 15, çok yüksek 30 m³ | evet | yok |
| 37 | Fosseptik | komşu sınırına 5 m | evet | yok |
| 38 | Korkuluk | 1,10 m; hangi kenarda | evet | kısmen: 38/1, 38/4 |
| 39 | Kapı, pencere | kapı 2,10 m; bina girişi 1,50, daire girişi 1,00, öbür 0,90 m | evet | kısmen: 39/1, 39/4 |
| 40 | Çatı | eğim, mahya 5,00 m, çatı arası, teras çatı | evet | kısmen: 40/4, 40/5 |
| 41 | Çıkma | 1,50 m; parsel sınırına 3,00 m; altında yükseklik | evet | kısmen: 41/1, 41/2 |
| 42 | Saçak | 1,00 m | evet | var: 42/1–3 |
| 43 | Bahçe duvarı | yolda 0,50 m, arkada 1,50 m, üstünde parmaklık 1,00 m | evet | yok |
| 44 | Kapıcı, bekçi | 40'tan çok konutta | evet | kısmen: 44/1 (emsal içinden) |
| 45 | Portik | 3,50 m yükseklik, 4,00 m derinlik | evet | yok |
| 46, 47 | Fırın, pasaj, AVM | pasaj 3,50 m, 30 m, en az 2 kapı 1,50 m | evet | yok |
| 48 | Tuvalet sayısı | iş hanı, AVM, otelde 25 kişiye; resmî ve umumi binada 50 kişiye bir | evet | yok |
| 49 | Çay ocağı | en az 3 m², baca | evet | yok |
| 50 | Yapı güvenliği | yığma, ahşap, kâgir | evet | yok |
| 51, 52 | Bodrum, müştemilat | odunluk 5–10 m²; yer | evet | yok |
| 53 | Mescit | hangi yapıda | evet | yok |
| 54–56 | Ruhsat işleri, kamu görevi | belgeler | hayır | yok |
| 57 | Yapı projeleri | 57/2 mimari proje: vaziyet, paylaşım çizelgesi, metrekare cetveli, bütün planlar, çatı planı, en az 2 kesit, görünüşler; öbür projeler | hayır | kısmen: 57/2-a-6 |
| 58 | Esaslı tadilat | hangi mevzuat uygulanır | hayır | yok |
| 59 | Ruhsat istemeyen iş | cam panel sınırları | hayır | yok |
| 60–63 | İstinat, muvakkat, haberleşme, şantiye | belge | hayır | yok |
| 64, 65 | Yapı kullanma izni | belge | hayır | yok |
| 66 | Mimari estetik komisyonu | yorum | hayır | yok |
| 67, 68 | Bakanlık denetimi, fenni mesuliyet | belge | hayır | yok |
| 69 | Uygulama sırası | yukarıdaki hiyerarşi | hayır | kısmen: yalnız Sivas ile PAİY arasında |
| Geç. 3 | Önceki plan ve ruhsatlar | 3/3 tadilat, 3/11 asansör | hayır | kısmen: Geç. 3/11 |

Öteki değişiklikler (RG sırasıyla): 30.9.2017/30196, 6.2.2018/30324, 28.7.2018/30492, 27.10.2018/30578, 1.3.2019/30701,
25.7.2019/30842, 27.12.2019/30991, 11.3.2020/31065, 23.1.2021/31373, 11.7.2021/31538, 1.8.2021/31555, 9.10.2021/31623,
25.2.2022/31761, 18.8.2022/31927, 31.12.2022/32060, 12.5.2023/32188, 12.8.2023/32277, 13.1.2024/32428, 28.1.2025/32796,
11.3.2025/32838, 13.8.2025/32985, 14.1.2026/33137, 1.7.2026/33297, 24.12.2026/33470. İptal ya da yürütmeyi durdurma
notları metnin içindedir: Geç. 5 ve 6 iptal, Geç. 7'nin yürütmesi durduruldu, 19. maddede Danıştay kararları vardır.

Uygulama genelgesi **2018/04** (6.4.2018): emsal dışı pergola ve havuz %20, asma kat boşluğu, TAKS %60, umumi binada
ortak alan, tadilatta ruhsat tarihi, Geç. 3/3.

## 2. Dijital proje ve BIM

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| DIJITAL-01 | [Mimarlık ve Mühendislik Projelerinin Dijital Olarak Hazırlanması Hakkında Yönetmelik](https://www.resmigazete.gov.tr/eskiler/2026/08/20260805-2.htm) | Yönetmelik (ÇŞİDB) | 5.8.2026/33331 | yok | ruhsat, uygulama / hepsi | bütün liste: [dijital yönetmelikler](#madde-dijital) | ölçüyle, modelden bilgi ister, beyan/belge | kısmen: `dijital-proje` (1, 4/2-3, 4/5, 6–9, 12, 13, 16, Geç. 1-2; EK-2…7, EK-9) | madde |
| DIJITAL-02 | [Mimarlık ve Mühendislik Projelerinin Elektronik Ortamda Teslimi ve Yönetilmesi Hakkında Yönetmelik](https://www.resmigazete.gov.tr/eskiler/2026/08/20260805-3.htm) | Yönetmelik (ÇŞİDB) | 5.8.2026/33331 | yok | ruhsat, iskân / hepsi | 1, 4–8; yürürlük 1.9.2028 | beyan/belge | kısmen: `dijital-proje` (1, 4/4, 8) | madde |
| DIJITAL-03 | [Elektronik İmza Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5070&MevzuatTur=1&MevzuatTertip=5) | Kanun 5070 | 23.1.2004/25355 | 7263 s. K. (kabul 28.1.2021) | ruhsat / hepsi | güvenli elektronik imza; madde madde bakılmadı | beyan/belge | yok | kimlik |
| DIJITAL-04 | [Elektronik İmza Kanununun Uygulanmasına İlişkin Usul ve Esaslar Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7224&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 7224) | 6.1.2005/25692 | 15.10.2021/31629 | ruhsat / hepsi | elektronik imza uygulaması; madde madde bakılmadı | beyan/belge | yok | kimlik |
| DIJITAL-05 | [Adres ve Numaralamaya İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10549&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10549) | 31.7.2006/26245 | 24.12.2025/33117 | iskân / Mim | 17, 26–34, 36, 42–48 (numarataj, tabela) | modelden bilgi ister, beyan/belge | yok | madde |
| DIJITAL-06 | [Nüfus Hizmetleri Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5490&MevzuatTur=1&MevzuatTertip=5) | Kanun 5490 | 29.4.2006/26153 | 7394 s. K. (kabul 8.4.2022) | iskân | adres kaydı | beyan/belge | yok | kimlik |
| DIJITAL-07 | [Kişisel Verilerin Korunması Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6698&MevzuatTur=1&MevzuatTertip=5) | Kanun 6698 | 7.4.2016/29677 | belirlenemedi | ruhsat | projede ve belgede kişisel veri | beyan/belge | yok | kimlik |
| DIJITAL-08 | [Büyük Ölçekli Harita ve Harita Bilgileri Üretim Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=201811962&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (BKK 2018/11962) | 26.6.2018/30460 M | 4.10.2025/33037 | ruhsat / Har | büyük ölçekli harita, koordinat sistemi, aplikasyon | ölçüyle, modelden bilgi ister | yok | kimlik |
| DIJITAL-09 | [Elektronik İmza ile İlgili Süreçlere ve Teknik Kriterlere İlişkin Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=8716&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 8716) | 6.1.2005/25692 | 4.10.2025/33037 | ruhsat | imza biçimi ve süreci | beyan/belge | yok | kimlik |

<a id="madde-dijital"></a>
### Madde listesi: dijital proje yönetmelikleri

| Madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| Hazırlama 1 | Kapsam | yeni binalar; en çok 2 kat ve 200 m² müstakil konut ile tarım yapısı dışında | kısmen: `dijital-proje` |
| 4/2, 4/3 | Çizim biçimi | PDF/A | var |
| 4/4, 4/5 | Bilgi yönetimi, model | TS EN ISO 19650, IFC | kısmen: 4/5 |
| 6 | Proje kodu, dosya adı | ad kuralı | var |
| 7, 8 | Antet, EK-3, EK-4, her çizim ayrı dosya | dosya ve antet | var |
| 9/1, 9/2 | Disiplin modeli, birim | çizim modelden; SI | kısmen: 9/1 |
| 10, 11 | Model, varlık adı | sınıf ve ad | kısmen (EK-5 üstünden) |
| 12 | EK-5, EK-6 | sınıf, ad, özellik | var |
| 13 | EK-7 | paylaşım ve alan çizelgesi | var |
| 14, 15 | EK-8, EK-9 | kontrol formu | kısmen: EK-9 (21 soru) |
| 16, Geç. 1–2 | Yürürlük 1.9.2027 ve kademeler | başvuru tarihi, il ve belediye nüfusu, alan | var |
| e-PYS 1, 4–8 | Elektronik teslim | yürürlük 1.9.2028 | kısmen: 1, 4/4, 8 |

Kademeler: PDF/A 1.9.2027 (il nüfusu 2 milyonu, belediye nüfusu 600 bini aşan yerde, 5 000 m²'den büyük yapı);
1.3.2029 kalanı. IFC 1.9.2029 (aynı nüfus, 10 000 m²); 1.9.2030 (belediye 400 bin); 1.9.2031 (il 1 milyon, belediye
300 bin); 1.9.2032 kalanı; 1.9.2033 konut ve ticaret+konut dışındaki yapılar. Ekler: [bim/](bim/README.md).

## 3. Yapı denetimi, müelliflik ve sorumluluk

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| DENETIM-01 | [Yapı Denetimi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4708&MevzuatTur=1&MevzuatTertip=5) | Kanun 4708 | 13.7.2001/24461 | 7579 s. K. (22.5.2026/33261) | ruhsat, uygulama, iskân / hepsi | 1 kapsam, 2 denetim kuruluşu, 3 sorumluluk, 5 bedel (500 m² eşiği), 8, 12 | ölçüyle, beyan/belge | yok | madde |
| DENETIM-02 | [Yapı Denetimi Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11951&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 11951) | 5.2.2008/26778 | 12.6.2025/32924 | ruhsat, uygulama, iskân / hepsi | 31 ve proje denetimi hükümleri; Ek-3 Form-1 Erişilebilirlik Kontrol Formu (128 soru) | ölçüyle, beyan/belge | kısmen: denetim eklentisi `belgeler/erisilebilirlik` | madde |
| DENETIM-03 | [Yapı Sahipleri ile Yapı Denetimi Hizmet Sözleşmesi İmzalayacak Yapı Denetim Kuruluşlarının Elektronik Ortamda Belirlenmesine İlişkin Usul ve Esaslara Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31091&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 31091) | 29.12.2018/30640 | 30.10.2026/33415 | ruhsat | denetim kuruluşunun elektronik seçimi | beyan/belge | yok | kimlik |
| DENETIM-04 | [Yapı Denetimi İzin Belgesi Almak İçin Yapılan Müracaatların Değerlendirilmesi ve Sıralamaya Alınmasına Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=32692&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 32692) | 30.7.2019/30847 | 30.7.2022/31908 | uygulama | izin belgesi | beyan/belge | yok | kimlik |
| DENETIM-05 | [Yapı Denetim Kuruluşlarının Faaliyetlerinin Denetlenmesi, İdari Müeyyide Uygulanması ve İdari Para Cezalarının Tahsil Edilmesinin Usûl ve Esaslarına Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40109&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 40109) | 14.3.2023/32132 | 12.6.2025/32924 | uygulama | müeyyide | beyan/belge | yok | kimlik |
| DENETIM-06 | [Yapı Müteahhitlerinin Sınıflandırılması ve Kayıtlarının Tutulması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31301&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31301) | 2.3.2019/30702 | 19.12.2026/33465 | uygulama / Mim, İnş | 6 | beyan/belge | yok | madde |
| DENETIM-07 | [Şantiye Şefleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31300&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31300) | 2.3.2019/30702 | 16.9.2025/33019 | ruhsat | şantiye şefinin üstlenebileceği iş | beyan/belge | yok | kimlik |
| DENETIM-08 | [Özellik Arz Eden Binaların Tasarım Gözetimi ve Kontrolü Hizmetlerine Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39740&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39740) | 28.9.2022/31967 | 24.12.2026/33470 | avan, ruhsat / İnş | 4 tasarım gözetimi raporu ruhsat başvurusuna eklenir | beyan/belge | yok | madde |
| DENETIM-09 | [Türkiye Bina Deprem Yönetmeliği Kapsamında Yapılacak Tasarım Gözetimi ve Kontrolü Hizmetlerine Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31196&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 31196) | 11.1.2019/30652 | 21.1.2021/31371 | avan, ruhsat / İnş | tasarım gözetimi kapsamı | beyan/belge | yok | kimlik |
| DENETIM-10 | [Yapı Malzemeleri ve Zemin Laboratuvarları Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=36055&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 36055) | 11.12.2020/31331 | 9.11.2025/33072 | uygulama / İnş, Jeo | 5 laboratuvar | beyan/belge | yok | madde |
| DENETIM-11 | [Laboratuvar İzin Belgesi Almak İçin Yapılan Müracaatların Değerlendirilmesi ve Sıralamaya Alınmasına Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=38250&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 38250) | 22.1.2021/31372 | 14.3.2023/32132 | uygulama | laboratuvar izni | beyan/belge | yok | kimlik |
| DENETIM-12 | [Mühendislik ve Mimarlık Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3458&MevzuatTur=1&MevzuatTertip=3) | Kanun 3458 | 28.6.1938/3945 | 5728 s. K. (kabul 23.1.2008) | ruhsat / Mim, İnş | 1 unvan ve yetki | beyan/belge | yok | madde |
| DENETIM-13 | [Türk Mühendis ve Mimar Odaları Birliği Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6235&MevzuatTur=1&MevzuatTertip=3) | Kanun 6235 | 4.2.1954/8625 | 6735 s. K. (13.8.2016/29800) | ruhsat | oda üyeliği | beyan/belge | yok | kimlik |
| DENETIM-14 | [Türk Mühendis ve Mimar Odaları Birliği Mimarlar Odası Serbest Mimarlık Hizmetlerini Uygulama, Tescil ve Mesleki Denetim Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=8221&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 8221) | 2.6.2005/25833 | 26.6.2010/27623 | ruhsat / Mim | serbest mimarlık bürosu, tescil | beyan/belge | yok | kimlik |
| DENETIM-15 | [Türk Mühendis ve Mimar Odaları Birliği Mimarlık-Mühendislik Hizmetleri ve Asgari Ücret-Asgari Çizim ve Düzenleme Esasları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7523&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 7523) | 23.2.2005/25736 | 1.7.2006/26215 | ruhsat / Mim | çizim ve düzenleme esasları, en az bedel | beyan/belge | yok | kimlik |
| DENETIM-16 | [TMMOB Serbest Mühendislik ve Mimarlık Hizmetleri Asgari Ücret Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5573&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 5573) | 22.4.1990/20500 | görülmedi | ruhsat / Mim | en az bedel (TMMOB) | beyan/belge | yok | kimlik |
| DENETIM-17 | [Türk Mühendis ve Mimar Odaları Birliği İnşaat Mühendisleri Odası Serbest İnşaat Mühendisliği Hizmetleri Uygulama, Tescil, Denetim ve Belgelendirme Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9577&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9577) | 30.10.2005/25981 | 11.5.2015/29352 | ruhsat / İnş | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-18 | [Türk Mühendis ve Mimar Odaları Birliği Makina Mühendisleri Odası Serbest Müşavirlik ve Mühendislik Hizmetleri ve Asgari Ücret Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13047&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 13047) | 22.11.2001/24591 | 16.12.2011/28144 | ruhsat / Mak | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-19 | [Türk Mühendis ve Mimar Odaları Birliği Makina Mühendisleri Odası Mekanik Tesisat Fenni Mesuliyet Hizmetleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15801&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15801) | 18.1.2012/28177 | görülmedi | ruhsat, uygulama / Mak | mekanik tesisat fenni mesuliyeti | beyan/belge | yok | kimlik |
| DENETIM-20 | [Türk Mühendis ve Mimar Odaları Birliği Elektrik Mühendisleri Odası Serbest Müşavir Mühendislik Hizmetleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11864&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 11864) | 18.3.2004/25406 | 13.12.2024/32751 | ruhsat / Elk | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-21 | [Türk Mühendis ve Mimar Odaları Birliği Jeoloji Mühendisleri Odası Serbest Jeoloji Mühendislik ve Müşavirlik Hizmetleri Uygulama, Büro Tescil ve Mesleki Denetim Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10703&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10703) | 18.10.2006/26323 | 22.6.2008/26914 | ruhsat / Jeo | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-22 | [Türk Mühendis ve Mimar Odaları Birliği Peyzaj Mimarları Odası Serbest Peyzaj Mimarlık Müşavirlik Hizmetleri Uygulama, Meslekî Denetim, Büroların Tescili ve Asgarî Ücret Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10034&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10034) | 21.3.2006/26115 | 15.9.2014/29120 | ruhsat / Pey | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-23 | [Türk Mühendis ve Mimar Odaları Birliği Harita ve Kadastro Mühendisleri Odası Serbest Mühendislik Müşavirlik Büroları Tescil Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10008&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10008) | 11.3.2006/26105 | 7.11.2024/32715 | ruhsat / Har | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-24 | [Türk Mühendis ve Mimar Odaları Birliği Şehir Plancıları Odası Serbest Şehircilik Hizmetleri, Büro Tescil, Mesleki Denetim ve EN Az Ücret Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15114&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15114) | 29.5.2002/24769 | 24.8.2026/33350 | plan / Şeh | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-25 | [Türk Mühendis ve Mimar Odaları Birliği İçmimarlar Odası Serbest İçmimarlık Hizmetlerini Uygulama, Tescil ve Mesleki Denetim Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12427&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12427) | 16.9.2008/26999 | görülmedi | ruhsat / İçm | büro tescili | beyan/belge | yok | kimlik |
| DENETIM-26 | [Fikir ve Sanat Eserleri Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5846&MevzuatTur=1&MevzuatTertip=3) | Kanun 5846 | 13.12.1951/7981 | 7346 s. K. (kabul 21.12.2021) | avan, ruhsat / Mim | 2, 4 eser; 16 değişiklik yasağı (madde numaraları metinde ayrıca bakılmadı) | beyan/belge, yorum | yok | kimlik |
| DENETIM-27 | [Kamu İhale Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4734&MevzuatTur=1&MevzuatTertip=5) | Kanun 4734 | 22.1.2002/24648 | 7590 s. K. (kabul 24.7.2026) | avan, uygulama / hepsi | kamu yapısı: proje ve yaklaşık maliyet | beyan/belge | yok | kimlik |
| DENETIM-28 | [Kamu İhale Sözleşmeleri Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4735&MevzuatTur=1&MevzuatTertip=5) | Kanun 4735 | 22.1.2002/24648 | 7579 s. K. (22.5.2026/33261) | uygulama | kamu sözleşmesi | beyan/belge | yok | kimlik |
| DENETIM-29 | [Mimarlık ve Mühendislik Hizmet Bedellerinin Hesabında Kullanılacak 2026 Yılı Yapı Yaklaşık Birim Maliyetleri Hakkında Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=45003&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 45003) | 3.2.2026/33157 | görülmedi | ruhsat | yapı sınıfı ve birim maliyet | modelden bilgi ister, beyan/belge | yok | kimlik |
| DENETIM-30 | [Türk Borçlar Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6098&MevzuatTur=1&MevzuatTertip=5) | Kanun 6098 | 4.2.2011/27836 | 7589 s. K. (31.7.2026/33326) | ruhsat, uygulama | eser ve hizmet sözleşmesi | beyan/belge | yok | kimlik |
| DENETIM-31 | [Çevre ve Şehircilik Bakanlığı Kamu Yapıları Denetim Hizmetleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24644&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24644) | 5.6.2018/30442 | görülmedi | uygulama / hepsi | kamu yapılarının denetimi | beyan/belge | yok | kimlik |
| DENETIM-32 | [Yetki Belgeli Yapı Ustaları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=42824&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 42824) | 4.6.2025/32920 | görülmedi | uygulama | usta yetki belgesi | beyan/belge | yok | kimlik |
| DENETIM-33 | [Türk Mühendis ve Mimar Odaları Birliği Makina Mühendisleri Odası Serbest Müşavirlik Mühendislik Büroları Tescil ve Mesleki Denetim Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13076&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 13076) | 22.11.2001/24591 | 15.7.2011/27995 | ruhsat / Mak | büro tescili ve mesleki denetim | beyan/belge | yok | kimlik |
| DENETIM-34 | [Yapı İşleri İnşaat, Makine ve Elektrik Tesisatı Genel Teknik Şartnamelerine Dair Tebliğ (Tebliğ No: YFK- 2007/1)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11415&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 11415) | 30.6.2007/26568 M | 2.12.2025/33095 | uygulama / hepsi | kamu yapım işlerinin teknik şartnamesi; 2.12.2025'te değişti | beyan/belge | yok | kimlik |
| DENETIM-35 | [Yapım İşleri Muayene ve Kabul Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12920&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12920) | 4.3.2009/27159 M | 18.5.2024/32550 | iskân (kamu) / hepsi | kabul | beyan/belge | yok | kimlik |
| DENETIM-36 | [Yapı denetimi uygulamaları](https://mevzuat.csb.gov.tr/) | Genelge 2026/6 (ÇŞİDB) | 15.6.2026 | — | ruhsat, uygulama / Mim, İnş | 7579 sonrası uygulama | beyan/belge | yok | madde |
| DENETIM-37 | [Bina kimlik sertifikası](https://mevzuat.csb.gov.tr/) | Genelge 2023/14 (ÇŞİDB) | 1.12.2023 | — | iskân | sertifikanın verilmesi | beyan/belge | yok | madde |
| DENETIM-38 | [Yapı denetimi](https://mevzuat.csb.gov.tr/) | Genelge 2023/10 (ÇŞİDB) | 2023 | — | uygulama | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| DENETIM-39 | [Bina kimlik sertifikası](https://mevzuat.csb.gov.tr/) | Genelge 2021/17 (ÇŞİDB) | 2021 | — | iskân | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| DENETIM-40 | [Elektrik ve makine mühendislerinin yetkisi](https://mevzuat.csb.gov.tr/) | Genelge 2014/16 (ÇŞİDB) | 2014 | — | ruhsat / Elk, Mak | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| DENETIM-41 | [Yapı ruhsatı](https://mevzuat.csb.gov.tr/) | Genelge 2011/4 (ÇŞİDB) | 2011 | — | ruhsat | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| DENETIM-42 | Proje Hazırlama ve Uygulama Usul ve Esasları | Yönerge (ÇŞİDB, no 552) | 6.2.2012 | — | avan, uygulama / hepsi | içeriği okunmadı | — | yok | yalnız başlık |
| DENETIM-43 | [Yapım İşleri İhaleleri Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12916&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12916) | 4.3.2009/27159 M | 13.5.2026/33252 | uygulama / hepsi | kamu yapım ihalesi; madde madde bakılmadı | beyan/belge | yok | kimlik |
| DENETIM-44 | [Danışmanlık Hizmet Alımı İhaleleri Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12911&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12911) | 4.3.2009/27159 M | 9.4.2026/33219 | avan / hepsi | kamuda proje hizmeti alımı; madde madde bakılmadı | beyan/belge | yok | kimlik |
| DENETIM-45 | [Laboratuvar uygulamaları](https://mevzuat.csb.gov.tr/) | Genelge 2026/5 (ÇŞİDB) | 16.6.2026 | — | uygulama / İnş | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| DENETIM-46 | [Ulusal yapı denetim ve elektronik beton izleme sistemleri](https://mevzuat.csb.gov.tr/) | Genelge 2026/7 (ÇŞİDB) | 15.6.2026 | — | uygulama / İnş | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| DENETIM-47 | [Kamu kurumlarına ait yapı ve tesisler](https://mevzuat.csb.gov.tr/) | Genelge 08069 (ÇŞİDB) | 20.4.1990 | — | ruhsat | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

## 4. Yapı ve deprem

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| YAPI-01 | [Türkiye Bina Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24468&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24468) | 18.3.2018/30364 M | görülmedi | avan, ruhsat / İnş, Mim | mimariyi ilgilendiren bölümler: [TBDY](#madde-tbdy) | ölçüyle, modelden bilgi ister, beyan/belge, yorum | yok | madde |
| YAPI-02 | Türkiye Deprem Tehlike Haritası ve parametre değerleri | BKK 2018/11275 | 18.3.2018/30364 M | görülmedi | avan, ruhsat / İnş, Jeo | yer koordinatından SDS, SD1, PGA | modelden bilgi ister | yok | kimlik |
| YAPI-03 | [Türkiye Bina Deprem Yönetmeliği Kapsamında Yapılacak Binalarla İlgili Uygulama Esaslarına Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=32668&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 32668) | 17.7.2019/30834 | görülmedi | ruhsat / İnş | TBDY'nin uygulaması | beyan/belge | yok | kimlik |
| YAPI-04 | [Zemin ve Temel Etüdü Uygulama Esasları ve Rapor Formatına Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31316&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 31316) | 9.3.2019/30709 | 17.2.2021/31398 | ruhsat / Jeo, İnş | 1, 2 kapsam; ekinde rapor biçimi | beyan/belge | yok | madde |
| YAPI-05 | [Çelik Yapıların Tasarım, Hesap ve Yapım Esaslarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=22822&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 22822) | 4.2.2016/29614 | 15.2.2018/30333 | ruhsat / İnş | çelik yapı; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-06 | [Hafif Çelik Binaların Tasarım, Hesap ve Yapım Esasları Hakkında Yönetmelik](https://www.resmigazete.gov.tr/eskiler/2026/05/20260517-1.htm) | Yönetmelik (ÇŞİDB) | 17.5.2026/33256 | 20.12.2026/33466 | ruhsat / İnş, Mim | madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-07 | [Bina İnşaatlarında Kullanılacak Ahşap ve Metal Esaslı Kalıpların ve Taşıyıcı Kalıp İskelelerinin Tasarım, Hesap ve Yapım Esasları Hakkında Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39236&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 39236) | 6.11.2020/31296 | görülmedi | uygulama / İnş | kalıp ve kalıp iskelesi hesabı | beyan/belge | yok | kimlik |
| YAPI-08 | [4708 Sayılı Yapı Denetimi Hakkında Kanun Kapsamında Denetimi Yürütülen Yapılara Ait Taze Betondan Numune Alınması,Deneylerinin Yapılması, Raporlanması Süreçlerinin İzlenmesi ve Denetlenmesine Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31059&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 31059) | 18.12.2018/30629 | 22.2.2024/32468 | uygulama / İnş | taze beton izleme | beyan/belge | yok | kimlik |
| YAPI-09 | [Kazı Destek Yapıları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39898&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39898) | 18.12.2022/32047 | 16.7.2026/33311 | ruhsat, uygulama / İnş, Jeo | kazı ve destek yapısı; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-10 | [Kayadan Oyma Yapıların Tasarım, Hesap ve Yapım Esaslarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23994&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23994) | 18.10.2017/30214 | görülmedi | ruhsat / İnş, Mim | 12, 15–19 (kayadan oyma yapı) | ölçüyle, beyan/belge | yok | madde |
| YAPI-11 | [Afetler Sonrası Bina Hasar Tespiti Yapılmasına İlişkin Genel Kurallar Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=47426&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 47426) | 22.6.2025/32934 | 12.11.2026/33428 | mevcut yapı / İnş, Mim | afetten sonra hasar sınıfı; madde madde bakılmadı | beyan/belge, yorum | yok | kimlik |
| YAPI-12 | [Ahşap Binaların Tasarım, Hesap ve Yapım Esaslarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=41132&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 41132) | 24.3.2024/32499 | görülmedi | ruhsat / İnş, Mim | ahşap yapı; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-13 | [Türkiye Hava Meydanı Yapıları Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34908&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34908) | 6.10.2020/31266 M | görülmedi | ruhsat / İnş | hava meydanı yapıları | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-14 | [Türkiye Kıyı ve Liman Yapıları Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34910&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34910) | 6.10.2020/31266 M | görülmedi | ruhsat / İnş | kıyı ve liman yapıları | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-15 | [Türkiye Karayolları ve Demiryolları Tünelleri ile Diğer Zemin Yapıları Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34909&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34909) | 6.10.2020/31266 M | görülmedi | ruhsat / İnş | tünel ve zemin yapıları | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-16 | [Türkiye Köprü Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34911&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34911) | 6.10.2020/31266 M | görülmedi | ruhsat / İnş | köprü ve viyadük | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-17 | [Türkiye Yalıtımlı ve Sönümleyicili Köprü ve Viyadükler Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34912&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34912) | 6.10.2020/31266 M | görülmedi | ruhsat / İnş | yalıtımlı köprü | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-18 | [Türkiye Boru Hattı Sistemleri ve Sıvı Depolama Tankları Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39262&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39262) | 7.3.2021/31416 | 5.3.2022/31769 | ruhsat / İnş | boru hattı ve depolama tankı | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-19 | [Türkiye Elektrik İletim Sistemleri ve İletişim Tesisleri Deprem Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40779&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40779) | 3.2.2021/31384 | görülmedi | ruhsat / İnş, Elk | elektrik iletim yapıları | ölçüyle, beyan/belge | yok | kimlik |
| YAPI-20 | TS 500 — Betonarme yapıların tasarım ve yapım kuralları | Standart | — | bakılmadı | ruhsat / İnş | atıf: TBDY Tablo 1.1 | ölçüyle, modelden bilgi ister | yok | kimlik |
| YAPI-21 | TS 498 — Yapı elemanlarının boyutlandırılmasında alınacak yüklerin hesap değerleri | Standart | — | bakılmadı | ruhsat / İnş | atıf: TBDY Tablo 1.1; su yalıtımı ve bina yönetmelikleri | ölçüyle, modelden bilgi ister | yok | kimlik |
| YAPI-22 | TS EN 1990 — Yapı tasarım esasları | Standart | — | bakılmadı | ruhsat / İnş | atıf: TBDY Tablo 1.1 | ölçüyle | yok | kimlik |
| YAPI-23 | TS EN 1991 serisi — Yapılar üzerindeki etkiler (kar, rüzgâr, sıcaklık, yangın) | Standart | — | bakılmadı | ruhsat / İnş | atıf: atıfı tek tek doğrulanmadı | ölçüyle | yok | doğrulanmadı |
| YAPI-24 | TS EN 1992-1-1 — Beton yapıların tasarımı | Standart | — | bakılmadı | ruhsat / İnş | atıf: TBDY Tablo 1.1 | ölçüyle | yok | kimlik |
| YAPI-25 | TS EN 1993-1-3 — Çelik yapıların tasarımı: soğuk şekillendirilmiş ince elemanlar | Standart | — | bakılmadı | ruhsat / İnş | atıf: TBDY Tablo 1.1 | ölçüyle | yok | kimlik |
| YAPI-26 | TS EN 1995-1-1 — Ahşap yapıların tasarımı | Standart | — | bakılmadı | ruhsat / İnş | atıf: TBDY Tablo 1.1 | ölçüyle | yok | kimlik |
| YAPI-27 | TS EN 1996-1-1 — Kâgir yapıların tasarımı | Standart | — | bakılmadı | ruhsat / İnş | atıf: TBDY Tablo 1.1 | ölçüyle | yok | kimlik |
| YAPI-28 | TS EN 206, TS 13515, TS EN 13670 — Beton: özellik ve üretim; beton yapıların yapımı | Standart | — | bakılmadı | uygulama / İnş | atıf: TBDY Tablo 1.1 (206, 13670); su yalıtımı yönetmeliği (13515) | beyan/belge | yok | kimlik |
| YAPI-29 | TS 708 — Betonarme çeliği | Standart | — | bakılmadı | uygulama / İnş | atıf: TBDY Tablo 1.1 | beyan/belge | yok | kimlik |
| YAPI-30 | TS EN 771-1, -3, -4, -5, -6; TS EN 12602 — Kâgir birimler; donatılı gazbeton elemanlar | Standart | — | bakılmadı | uygulama / İnş, Mim | atıf: TBDY Tablo 1.1 | beyan/belge | yok | kimlik |
| YAPI-31 | TS EN 1337-1, TS EN 15129, TS EN 12504-1, TS EN 10025 — Mesnet, deprem düzenekleri, karot, yapı çeliği | Standart | — | bakılmadı | uygulama / İnş | atıf: TBDY Tablo 1.1 | beyan/belge | yok | kimlik |
| YAPI-32 | [Zemin ve temel etüt kuruluşlarının belgelendirilmesi](https://mevzuat.csb.gov.tr/) | Genelge 2026/14 (ÇŞİDB) | 17.12.2026 | — | ruhsat / Jeo | etüt belgeli kuruluşça; önce pilot ilde | beyan/belge | yok | madde |
| YAPI-33 | [Güçlendirme izni](https://mevzuat.csb.gov.tr/) | Genelge 2020/24 (ÇŞİDB) | 24.9.2020 | — | ruhsat / İnş | İmar K. Geç. 21 | beyan/belge | yok | madde |
| YAPI-34 | [İmar Kanunu Geçici 21](https://mevzuat.csb.gov.tr/) | Genelge 2020/26 (ÇŞİDB) | 2020 | — | ruhsat / İnş | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| YAPI-35 | [Zemin etüdü rapor biçimi](https://mevzuat.csb.gov.tr/) | Genelge 2005/33 (ÇŞİDB) | 2005 | — | ruhsat / Jeo | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| YAPI-36 | Çelik yapı kılavuzu | Kılavuz (ÇŞİDB) | doğrulanmadı | — | ruhsat / İnş | içeriği okunmadı | — | yok | yalnız başlık |
| YAPI-37 | Ahşap yapı kılavuzu | Kılavuz (ÇŞİDB) | doğrulanmadı | — | ruhsat / İnş, Mim | içeriği okunmadı | — | yok | yalnız başlık |
| YAPI-38 | [Alt Yapılar İçin Afet Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11102&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 11102) | 15.2.2007/26435 | görülmedi | ruhsat / İnş, Mak | 5–7 içme suyu ve kanalizasyon tesisinin etüt ve planlaması | beyan/belge | yok | madde |
| YAPI-39 | [Mevcut kamu binalarının depreme karşı rehabilitasyonu](https://mevzuat.csb.gov.tr/) | Genelge 2013/19 (ÇŞİDB) | 31.7.2013 | — | uygulama / İnş | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

<a id="madde-tbdy"></a>
### Madde listesi: TBDY 2018, mimariyi ilgilendiren bölümler

| Bölüm | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| 1, Tablo 1.1 | Kapsam, atıf yapılan standartlar | — | yok |
| 3.1 | Kullanım sınıfı ve önem katsayısı | hastane, okul, yurt, müze BKS 1 (1,5); AVM, spor, sinema, ibadethane BKS 2 (1,2); konut, iş yeri, otel BKS 3 (1,0) | yok |
| 3.2, 3.3 | Deprem tasarım sınıfı, bina yüksekliği | DTS haritadan; yükseklik sınıfı kat ve yükseklikten | yok |
| 3.6 | Düzensizlik | planda girinti, döşeme boşluğu, düşeyde süreksizlik | yok |
| 4.9.1 | Göreli kat ötelemesi | dolgu duvar ve cephe bağlantısı | yok |
| 4.9.3 | Deprem derzi | komşu yapıyla ve bloklar arasında boşluk | yok |
| 6 | Yapısal olmayan elemanlar | cephe, asma tavan, bölme, tesisat bağlantısı | yok |
| 7.3, 7.4, 7.6 | Kolon, kiriş, perde | en küçük boyut | yok |
| 7.11–7.13 | Döşeme, dolgu duvarı hatılı, çizim kuralları | kalınlık, hatıl | yok |
| 8–10 | Önüretimli, çelik, hafif çelik | — (İnş) | yok |
| 11 | Yığma | kat sayısı, duvar kalınlığı, boşluk oranı | yok |
| 12 | Ahşap | — (İnş) | yok |
| 13, 14 | Yüksek bina, deprem yalıtımı | tasarım gözetimi | yok |
| 15 | Mevcut bina | değerlendirme ve güçlendirme | yok |
| 16 | Temel ve zemin | zemin sınıfı, etüt | yok |
| 17 | Basit binalar | kat, açıklık ve perde oranı sınırları | yok |

2027 Cumhurbaşkanlığı Yıllık Programı'nda TBDY'nin yenileneceği haberi basında görüldü; resmî metne bakılmadı.

## 5. Yangın

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| YANGIN-01 | [Binaların Yangından Korunması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=200712937&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (BKK 2007/12937) | 19.12.2007/26735 | 1.7.2025/32943 | avan, ruhsat, iskân, işletme / Mim, Mak, Elk | bütün liste: [yürürlükteki yangın yönetmeliği](#madde-yangin) | ölçüyle, modelden bilgi ister, beyan/belge, yorum | kısmen: `mimari-mevzuat`, `tr-mevzuat`, `arch/fire_audit.rs` (maddeler alt listede) | madde |
| YANGIN-02 | [Bina Yangın Yönetmeliği (yeni; 1.1.2028'de yürürlüğe girer)](https://www.resmigazete.gov.tr/eskiler/2026/11/20261127-21.pdf) | CB Kararı 12041 | 27.11.2026/33443 | yok | avan, ruhsat, iskân, işletme / Mim, Mak, Elk | bütün liste: [yeni yangın yönetmeliği](#madde-yangin-yeni) | ölçüyle, modelden bilgi ister, beyan/belge, yorum | yok | madde |
| YANGIN-03 | [Kullanım amacı değişen binalarda yangın önlemleri](https://mevzuat.csb.gov.tr/) | Genelge 2014/25 (ÇŞİDB) | 28.11.2014 | — | ruhsat / Mim | tadilat ruhsatı yeni kullanıma göre alınır | beyan/belge | yok | madde |
| YANGIN-04 | [Dış cephede yangın önlemleri](https://mevzuat.csb.gov.tr/) | Genelge 2010/7 (ÇŞİDB) | 6.4.2010 | — | ruhsat / Mim | cephe yalıtımı ve kaplaması | modelden bilgi ister, beyan/belge | yok | madde |
| YANGIN-05 | Binaların Yangından Korunması Hakkında Yönetmelik Kılavuzu | Kılavuz (ÇŞİDB) | 7.5.2026 | — | ruhsat / Mim | yürürlükteki yönetmeliğin açıklaması | ölçüyle, modelden bilgi ister | yok | madde |
| YANGIN-06 | TS EN 13501-1, -5; TS EN 13823; TS 1263 — Yapı malzemelerinin yangın sınıflandırması; dış yangında çatı; deney yöntemleri | Standart | — | bakılmadı | ruhsat, uygulama / Mim | atıf: BYKHY | modelden bilgi ister, beyan/belge | yok | kimlik |
| YANGIN-07 | TS EN 54 serisi, TS CEN/TS 54-14 — Yangın algılama ve uyarı sistemleri | Standart | — | bakılmadı | ruhsat / Elk | atıf: BYKHY | beyan/belge | yok | kimlik |
| YANGIN-08 | TS EN 671-1, -2, -3; TS EN 694 — Yangın dolapları ve hortumları | Standart | — | bakılmadı | ruhsat / Mak | atıf: BYKHY | modelden bilgi ister, beyan/belge | yok | kimlik |
| YANGIN-09 | TS EN 12259, TS EN 12845 — Yağmurlama sistemi bileşenleri ve tasarımı | Standart | — | bakılmadı | ruhsat / Mak | atıf: BYKHY | ölçüyle, beyan/belge | yok | kimlik |
| YANGIN-10 | TS ISO 14520 — Gazlı söndürme | Standart | — | bakılmadı | ruhsat / Mak | atıf: BYKHY | beyan/belge | yok | kimlik |
| YANGIN-11 | TS 862-EN 3, TS EN 1866, TS ISO 11602-2 — Taşınabilir ve tekerlekli söndürme cihazı, bakımı | Standart | — | bakılmadı | işletme / Mak | atıf: BYKHY | modelden bilgi ister, beyan/belge | yok | kimlik |

<a id="madde-yangin"></a>
### Madde listesi: Binaların Yangından Korunması Hakkında Yönetmelik (yürürlükte, 31.12.2027'ye kadar)

| Madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| 4, 8–18 | Tanımlar, kullanım sınıfları | yapının ve bölümün sınıfı | kısmen: 4/g, 4/i, 4/tt |
| 19, Ek-1 | Tehlike sınıfı | düşük, orta, yüksek | kısmen |
| 20–22 | İnşa, yerleşim, ulaşım | itfaiye yolu ve yaklaşma | kısmen: 20/3 |
| 23, Ek-3 | Stabilite | elemanın yangın dayanım süresi | kısmen: Ek-3/B, C |
| 24, Ek-4 | Kompartıman | en büyük alan, yüksek binada kat bölmesi | kısmen: 24/2, 24/4–7, Ek-4 |
| 25, 26 | Yangın duvarı, döşeme | dayanım, boşluk | kısmen: 25/1–3, 26/2, 26/4 |
| 27 | Cephe | kaplama ve yalıtım sınıfı, katlar arası dolu yüzey | yok |
| 28 | Çatı | kaplama, komşu yapı | kısmen: 28/2, 28/3 |
| 29, Ek-2 | Yapı malzemesi | yanıcılık sınıfı | kısmen: Ek-2/Ç |
| 30–33, Ek-5 | Kaçış yolu, uzaklık, kapasite, sayı | en uzak nokta, genişlik, kişi yükü | kısmen: 31/3, 32/3, 32/4, 32/6, 33/1, 33/2, 33/6-b, Ek-5/A, B |
| 34–37 | Yangın güvenlik holü, korunumlu koridor, dış geçit | hol ölçüsü, bölme | yok |
| 38–40 | Merdiven, acil çıkış, yer | çıkış sayısı, merdivenlerin aralığı | kısmen: 39/2 |
| 41–47 | Merdiven özelliği, dış, dairesel, rampa, bodrum, kapı | basamak, genişlik, kapı yönü | kısmen: 41/9, 47/2, 47/3 |
| 48 | Konut | 21,50 / 30,50 / 51,50 m eşikleri, daire içi 20 / 30 m | var: 48/1–4, 48/5-b, c, ç |
| 49 | Sağlık | yatay tahliye, koridor | kısmen: 49/1, 49/2 |
| 50 | Konaklama | oda kapısı, koridor, kaçış | kısmen: 50/1, 50/3–5 |
| 51 | Toplanma | sıra, geçit | yok |
| 52 | Fabrika, dükkân, depo, büro | çıkış | kısmen: 52 |
| 53–56 | Kazan, yakıt deposu | oda, kapı, havalandırma | kısmen: 54/2, 4, 5; 56/1 |
| 57, 58 | Mutfak, baca | davlumbaz, baca | kısmen: 58/2 |
| 59–61 | Sığınak, otopark, çatı | otopark kompartımanı, çıkış | yok |
| 62, 63 | Asansör, acil durum asansörü | kuyu, hol, sayısı | kısmen: 62/2, 4, 6, 7 |
| 64–66 | Yıldırım, trafo, jeneratör | oda, bölme | yok |
| 67–84, Ek-7 | Elektrik, aydınlatma, yönlendirme, algılama | hangi binada zorunlu | yok |
| 85–89 | Duman denetimi, basınçlandırma | merdiven ve hol | yok |
| 90–100, Ek-8 | Söndürme, depo, dolap, hidrant, yağmurlama | 96/2 zorunlu olduğu yapılar | kısmen: 96/2 |
| 101–123 | Tehlikeli madde, LPG, akaryakıt | miktar, uzaklık | yok |
| 124–137 | Sorumluluk, ekip, denetim | belge | yok |
| 138–167 | Mevcut yapılar | eski yapıya ayrı ölçüler | yok |

<a id="madde-yangin-yeni"></a>
### Madde listesi: Bina Yangın Yönetmeliği (yeni, 1.1.2028)

148 madde, 11 kısım, 15 ek. Değerler taranmış PDF'den okundu (harf tanıma); kural yazılmadan önce özgün sayfadan
yeniden okunmalıdır. KentOS'ta hiçbiri yoktur.

| Madde | Konu | Yeni ölçü |
|---|---|---|
| 8–19, Ek-1 | Kullanım ve tehlike sınıfı | — |
| 20–22 | İnşa, yerleşim, ulaşım | itfaiye aracına 45 m; yol en az 4 m |
| 23, Ek-3 | Stabilite | dayanım süreleri |
| 24, Ek-4 | Kompartıman | 21,50 ve 30,50 m eşikleri |
| 25–29, Ek-2 | Duvar, döşeme, cephe, çatı, malzeme | cephede 21,50 m eşiği, 100 cm dolu yüzey |
| 30–33, Ek-5, Ek-6 | Kaçış yolu | koridor en az 120 (sağlık 200, eğitim 150), merdiven 100 (yüksekte 120), yükseklik 220 cm |
| 34, 35 | Güvenlik holü, tahliye bekleme | hol 3–6 m² ve 1,8 m; asansör önünde 6–10 m² ve 2 m; bekleme 90 × 140 cm |
| 36, 37 | Korunumlu koridor, dış koridor | — |
| 38–40 | Merdiven sayısı, yeri | 50 kişiden çok 2, 500'den çok 3, 1000'den çok 4 çıkış |
| 41–46 | Merdiven özellikleri | basamak ≤ 17,5 ve ≥ 25 cm, baş 210 cm, kolda ≤ 17 basamak; dış merdiven ≤ 21,50 m; dairesel ≤ 9,50 m ve 25 kişi; rampa ≤ %8 |
| 47 | Kapı | en az 90 × 210 cm |
| 48 | Konut | 21,50 m'ye kadar 1; 30,50'ye kadar 2 (1'i kaçış); 51,50'ye kadar 2 kaçış (1'i holle); üstünde ikisi de holle; daire içi 20 / 30 m; 4 kata kadar serbest |
| 49–52 | Sağlık, konaklama, toplanma, endüstri, ticaret, büro | — |
| 53–58 | Kazan, yakıt, mutfak, baca | — |
| 59–61 | Sığınak, otopark, çatı arası | elektrikli araç hükümleri; 1 000 m² üstünde mekanik havalandırma; açık otoparkta en az %5 açıklık |
| 62, 63 | Asansör, acil durum asansörü | kuyuda en çok 3 kabin; konutta 51,50, öbüründe 30,50 m üstünde acil asansör, kabin en az 1,8 m² |
| 64–85, Ek-8 | Yıldırım, trafo, jeneratör, elektrik, algılama | — |
| 86–91 | Duman | — |
| 92–102, Ek-9 | Söndürme | dolap erişimi 30 m; yağmurlama: konut 51,50 m, öbür 30,50 m, otopark 300 m², konaklama 50 oda ya da 15,50 m, ticaret ve toplanma 1 000 m², endüstri 5 000 m², depo 2 000 m², sağlık 9,50 m üstünde |
| 103–125, Ek-10…15 | Tehlikeli madde, LPG, akaryakıt | — |
| 126–140 | Sorumluluk, denetim | — |
| 141, 142 | Mevcut ve tescilli yapılar | ayrı hüküm |
| 145, 147, Geç. 1–5 | Yürürlük ve geçiş | **Geç. 4/2: 1.1.2028'den önceki ruhsat başvurusu istenirse eski yönetmelikle bitirilir** |

Ek-6 kaçış uzaklığı (m; yağmurlamasız / yağmurlamalı):

| Kullanım | Tek yön | Çok yön |
|---|---|---|
| Konut | 15 / 30 | 30 / 75 |
| Büro, eğitim, yurt | 15 / 30 | 45 / 75 |
| Konaklama | 15 / 20 | 30 / 45 |
| Ticaret, toplanma, otopark ve depo | 15 / 25 | 45 / 60 |
| Sağlık | 15 / 25 | 30 / 45 |
| Endüstri | 15 / 25 | 30 / 60 |
| Yüksek tehlike | 10 / 20 | 20 / 35 |

Çıkmaz koridor 15 / 20 m.

## 6. Erişilebilirlik

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| ERISIM-01 | [Engelliler Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5378&MevzuatTur=1&MevzuatTertip=5) | Kanun 5378 | 7.7.2005/25868 | 6567 s. K. (kabul 18.11.2014) | ruhsat, iskân, işletme / Mim | 7 yapılı çevrede erişilebilirlik; Geç. 2, 3 | beyan/belge | yok | madde |
| ERISIM-02 | [Erişilebilirlik İzleme ve Denetleme Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18614&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18614) | 20.7.2013/28713 | 21.9.2016/29834 | iskân, işletme / Mim | izleme formları (yalnız var olan umumi yapı); bina, açık alan, toplu taşıma. Ruhsat projesinin formu DENETIM-02'dedir | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| ERISIM-03 | [Şehir İçi Yollar - Kaldırım ve Yaya Geçitlerinde Ulaşılabilirlik İçin Yapısal Önlemler ve İşaretlemelerin Tasarım Kuralları ile İlgili Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16602&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 16602) | 14.9.2012/28411 | görülmedi | uygulama / Pey, Mim | TS 12576 zorunlu uygulanır | ölçüyle, modelden bilgi ister | yok | madde |
| ERISIM-04 | [Şehir İçi Yollar - Yaya Yolu ve Yaya Bölgeleri Tasarım Kuralları ile İlgili Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16603&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 16603) | 14.9.2012/28411 | görülmedi | uygulama / Pey, Mim | TS 12174 zorunlu uygulanır | ölçüyle, modelden bilgi ister | yok | madde |
| ERISIM-05 | [Şehir İçi Yollar - Yaya Kaldırımlarındaki Koruyucu Engeller İçin Tasarım Kuralları ile İlgili Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16604&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 16604) | 14.9.2012/28411 | görülmedi | uygulama / Pey, Mim | TS 12716 zorunlu uygulanır | ölçüyle, modelden bilgi ister | yok | madde |
| ERISIM-06 | [Engellilere ait düzenlemeler](https://mevzuat.csb.gov.tr/) | Genelge 2013/32 (ÇŞİDB) | 2013 | — | ruhsat, iskân / Mim | TS 9111, TS 12576, TS ISO 23599, TS ISO 23600, TS EN 81-70'e uyulur | beyan/belge | yok | madde |
| ERISIM-07 | Erişilebilirlik Kılavuzu | Kılavuz (Aile ve Sosyal Hizmetler Bakanlığı (EYHGM)) | 2021 | — | avan, ruhsat, iskân / Mim | bütün liste: [erişilebilirlik](#madde-erisim) | ölçüyle, modelden bilgi ister | yok | madde |
| ERISIM-08 | TS 9111 — Engelliler ve hareket kısıtlılığı olanlar için binalarda ulaşılabilirlik gerekleri | Standart | — | bakılmadı | avan, ruhsat, iskân / Mim | atıf: PAİY, Erişilebilirlik İzleme Yönetmeliği, 45129 ve başka yönetmelikler | ölçüyle, modelden bilgi ister | yok | kimlik |
| ERISIM-09 | TS 12576 — Şehir içi yollar: kaldırım ve yaya geçitlerinde ulaşılabilirlik | Standart | — | bakılmadı | avan, uygulama / Pey | atıf: Erişilebilirlik İzleme Yönetmeliği; genelge 2013/32 | ölçüyle, modelden bilgi ister | yok | kimlik |
| ERISIM-10 | TS ISO 23599 — Görme engelliler için hissedilebilir yürüme yüzeyi işaretleri | Standart | — | bakılmadı | ruhsat, uygulama / Mim | atıf: genelge 2013/32 | modelden bilgi ister | yok | kimlik |
| ERISIM-11 | TS 12174 — Şehir içi yollar: yaya yolu ve yaya bölgeleri tasarım kuralları | Standart | — | bakılmadı | avan, uygulama / Pey | atıf: tebliğ 14.9.2012/28411 | ölçüyle, modelden bilgi ister | yok | kimlik |
| ERISIM-12 | TS 12716 — Şehir içi yollar: yaya kaldırımlarındaki koruyucu engeller | Standart | — | bakılmadı | uygulama / Pey | atıf: tebliğ 14.9.2012/28411 | ölçüyle, modelden bilgi ister | yok | kimlik |
| ERISIM-13 | TS ISO 23600 — Yaya sinyallerinde sesli ve titreşimli uyarı | Standart | — | bakılmadı | uygulama / Elk | atıf: genelge 2013/32 | beyan/belge | yok | kimlik |
| ERISIM-14 | TS 13536, TS 12460, TS 13622, TS 13882 — Erişilebilirliğin tamamlayıcı standartları (uygulama, raylı sistem, toplu taşıma; adları kılavuzdaki listede) | Standart | — | bakılmadı | avan, uygulama / Mim | atıf: Erişilebilirlik Kılavuzu | ölçüyle, modelden bilgi ister | yok | kimlik |
| ERISIM-15 | TS EN 81-70 — Engelliler dâhil yolcu asansörlerinde erişilebilirlik | Standart | — | bakılmadı | ruhsat / Mak, Mim | atıf: PAİY 34; genelge 2013/32 | ölçüyle, modelden bilgi ister | yok | kimlik |
| ERISIM-16 | [Yapılarda Özürlülerin Kullanımına Yönelik Proje Tadili Komisyonları Teşkili, Çalışma Usul ve Esasları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10189&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10189) | 22.4.2006/26147 | görülmedi | ruhsat (mevcut yapı) / Mim | 5 başvuru ve onaylı proje, 6 komisyon; Kat Mülkiyeti K. 42'ye dayanır | beyan/belge, yorum | yok | madde |

<a id="madde-erisim"></a>
### Madde listesi: erişilebilirlik

TS 9111'in metni ücretlidir ve okunmadı. Aşağıdaki başlıklar Erişilebilirlik Kılavuzu'ndandır (2021); kural yazılırken
değerler standardın kendisinden alınmalıdır. KentOS'un erişilebilirlik denetimi ölçülerini standarttan değil, onları
açıkça yazan kontrol formundan alır (DENETIM-02, Ek-3 Form-1).

| Kılavuz | Konu | Ne denetlenir |
|---|---|---|
| 1.1–1.4 | Temel ölçüler | tekerlekli sandalye yeri ve dönüşü, baş açıklığı (en az 220 cm), engelsiz geçiş |
| 1.5 | Rampa | eğim, genişlik, sahanlık, küpeşte |
| 1.6 | Merdiven | basamak, küpeşte, uyarı yüzeyi |
| 1.7 | Yürüme yüzeyi | hissedilebilir yüzey |
| 2.1, 2.2 | Bahçe girişi ve yolu | eğim en çok %5; aşarsa rampa |
| 3.1, 3.2 | Erişilebilir park yeri | sayı, genişlik, girişe uzaklık (Otopark 4/1-ı, 5/1-h-9) |
| 4.1–4.3 | Giriş rampası, bina kapısı, rüzgârlık | kapı genişliği, iki kapı arası |
| 5.1–5.4 | Daire kapısı, iç kapı, eşik, pencere | net geçiş, eşik yüksekliği |
| 6.1–6.6 | Tuvalet, donanım, pisuar, lavabo | üç tuvalet tipi, manevra alanı, tutunma çubuğu |
| sonraki bölümler | Mutfak, asansör, kaldırma platformu | kabin, düğme yüksekliği |
| 9, 10 | Alarm, işaret | görülür ve duyulur alarm, yönlendirme |

Yönetmelikteki karşılıkları: PAİY 30 (rampa), 31 (merdiven), 34 (asansör), 38, 39; 5378 md. 7 ve Geç. 2–3; Otopark 4/1-ı.

## 7. Otopark, sığınak, asansör ve tesisat

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| TESISAT-01 | [Otopark Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24408&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24408) | 22.2.2018/30340 | 27.12.2025/33120 | avan, ruhsat, iskân / Mim, Mak | bütün liste: [otopark](#madde-otopark) | ölçüyle, modelden bilgi ister, beyan/belge | kısmen: `arch/parking_audit.rs` (4/1-ç, 4/1-ı, 5/1-h, 5/1-j), `domain/provisions.rs` (Ek-1, konut, dükkân, büro) | madde |
| TESISAT-02 | [Sığınak Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4883&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4883) | 25.8.1988/19910 | 7.11.2025/33070 | avan, ruhsat, iskân / Mim, Mak | bütün liste: [sığınak](#madde-siginak) | ölçüyle, modelden bilgi ister, beyan/belge | kısmen: `arch/provisions_audit.rs`, `domain/provisions.rs` (7/a–c, 8/a, 8/c) | madde |
| TESISAT-03 | [Asansör Yönetmeliği (2014/33/AB)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=22617&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 22617) | 29.6.2016/29757 | görülmedi | ruhsat, iskân / Mak, Mim | bütün liste: [asansör](#madde-asansor) | ölçüyle, modelden bilgi ister, beyan/belge | yok (yalnız PAİY 34 sayılır) | madde |
| TESISAT-04 | [Asansör İşletme ve Bakım Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31394&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31394) | 6.4.2019/30737 | 10.2.2023/32100 | iskân, işletme / Mak | 5, 6 ruhsat makamının uygunluk kontrolü, 7 tescil, 14, 16 | beyan/belge | yok | madde |
| TESISAT-05 | [Asansör Periyodik Kontrol Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24558&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24558) | 4.5.2018/30411 | 5.8.2025/32977 | iskân, işletme / Mak | 21, 25, 26; etiket | beyan/belge | yok | madde |
| TESISAT-06 | [Asansör Piyasa Gözetimi ve Denetimi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39419&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39419) | 11.3.2022/31775 | 12.8.2025/32984 | işletme / Mak | piyasa gözetimi | beyan/belge | yok | kimlik |
| TESISAT-07 | [Asansörlerin Tasarımına İlişkin Usul ve Esaslara Dair Tebliğ (SGM: 2017/18)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23654&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 23654) | 14.6.2017/30096 | 28.3.2023/32146 | ruhsat / Mak, Mim | 5, 6 trafik hesabı, 7 asansör avan projesi, 8 uygulama projesi, 9 proje hazırlama | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| TESISAT-08 | [Doğal Gaz Piyasası Kanunu (Elektrik Piyasası Kanununda Değişiklik Yapılması ve Doğal Gaz Piyasası Hakkında Kanun)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4646&MevzuatTur=1&MevzuatTertip=5) | Kanun 4646 | 2.5.2001/24390 | 7599 s. K. (kabul 3.12.2026) | ruhsat, iskân / Mak | doğal gaz; bağlantı | beyan/belge | yok | kimlik |
| TESISAT-09 | [Gaz Yakan Cihazlara Dair Yönetmelik (2016/426/AB)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24569&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24569) | 5.5.2018/30412 | görülmedi | ruhsat / Mak | gaz yakan cihaz | beyan/belge | yok | kimlik |
| TESISAT-10 | [Basınçlı Ekipmanlar Yönetmeliği (2014/68/AB)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24436&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24436) | 3.3.2018/30349 | görülmedi | ruhsat / Mak | basınçlı ekipman, kazan | beyan/belge | yok | kimlik |
| TESISAT-11 | [Basit Basınçlı Kaplar Yönetmeliği (2014/29/AB)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23011&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23011) | 3.11.2016/29877 | görülmedi | ruhsat / Mak | basit basınçlı kap | beyan/belge | yok | kimlik |
| TESISAT-12 | [Elektrik Piyasası Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6446&MevzuatTur=1&MevzuatTertip=5) | Kanun 6446 | 30.3.2013/28603 | 7599 s. K. (kabul 3.12.2026) | ruhsat / Elk | elektrik bağlantısı, kuruluş | beyan/belge | yok | kimlik |
| TESISAT-13 | [Elektrik İç Tesisleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10391&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10391) | 4.11.1984/18565 | görülmedi | ruhsat / Elk | madde madde bakılmadı | ölçüyle, modelden bilgi ister, beyan/belge | yok | kimlik |
| TESISAT-14 | [Elektrik İç Tesisleri Proje Hazırlama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9721&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9721) | 3.12.2003/25305 | 9.2.2025/32808 | ruhsat / Elk | 7–11, 13 (proje aşamaları, içerik, çizim) | modelden bilgi ister, beyan/belge | yok | madde |
| TESISAT-15 | [Elektrik Kuvvetli Akım Tesisleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9949&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9949) | 30.11.2000/24246 | 11.5.2023/32187 | plan, ruhsat / Elk, Mim | 37 trafo havalandırması, 44 ve 46 hatlar; bina ve ağaca yaklaşma çizelgeleri (madde no ayrıca bakılmalı) | ölçüyle, beyan/belge | yok | madde |
| TESISAT-16 | [Elektrik Tesislerinde Topraklamalar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10392&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10392) | 21.8.2001/24500 | 4.12.2019/30968 | ruhsat / Elk | 5, 8, 10, 18, 25 | ölçüyle, beyan/belge | yok | madde |
| TESISAT-17 | [Elektrik Tesisleri Proje Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20383&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 20383) | 30.12.2014/29221 M | 9.2.2025/32808 | ruhsat / Elk | 10–13 proje onayı | beyan/belge | yok | madde |
| TESISAT-18 | [Elektrik Dağıtım Sistemi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39469&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39469) | 15.4.2022/31810 | görülmedi | ruhsat / Elk | trafo ve bağlantı; madde madde bakılmadı | beyan/belge | yok | kimlik |
| TESISAT-19 | [Elektrik Piyasasında Lisanssız Elektrik Üretim Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31502&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31502) | 12.5.2019/30772 | 19.10.2026/33405 | ruhsat / Elk, Mim | çatı ve cephe GES'i; madde madde bakılmadı | modelden bilgi ister, beyan/belge | yok | kimlik |
| TESISAT-20 | [Elektrik Piyasasında Depolama Faaliyetleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=38588&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 38588) | 9.5.2021/31479 | 19.10.2026/33405 | ruhsat / Elk | depolama; madde madde bakılmadı | beyan/belge | yok | kimlik |
| TESISAT-21 | [Elektrik ile İlgili Fen Adamlarının Yetki, Görev ve Sorumlulukları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=45051&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 45051) | 20.1.2026/33143 | görülmedi | ruhsat / Elk | 5, 6 yetki sınırı | beyan/belge | yok | madde |
| TESISAT-22 | [Elektronik Haberleşme Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5809&MevzuatTur=1&MevzuatTertip=5) | Kanun 5809 | 10.11.2008/27050 M | 7590 s. K. (kabul 24.7.2026) | ruhsat / Elk | haberleşme altyapısı, geçiş hakkı | beyan/belge | yok | kimlik |
| TESISAT-23 | [Sabit ve Mobil Haberleşme Altyapısı veya Şebekelerinde Kullanılan Her Türlü Kablo ve Benzeri Gerecin Taşınmazlardan Geçirilmesine İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16912&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 16912) | 27.12.2012/28510 | görülmedi | ruhsat / Elk, Mim | 17 bina içi altyapı | modelden bilgi ister, beyan/belge | yok | madde |
| TESISAT-24 | [Elektronik Haberleşme Altyapısı ve Bilgi Sistemine İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=22654&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 22654) | 13.7.2016/29769 | görülmedi | uygulama / Elk | altyapı bilgi sistemi | beyan/belge | yok | kimlik |
| TESISAT-25 | [Elektronik Haberleşme İstasyonlarına Yer Seçim Belgesinin Verilmesi ve Ücretlerinin Belirlenmesine İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24349&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24349) | 27.1.2018/30314 | görülmedi | ruhsat / Elk | 5 yer seçim belgesi | beyan/belge | yok | madde |
| TESISAT-26 | [Elektronik Haberleşme Cihazlarından Kaynaklanan Elektromanyetik Alan Şiddetinin Uluslararası Standartlara Göre Maruziyet Limit Değerlerinin Belirlenmesi, Kontrolü ve Denetimi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34522&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34522) | 21.4.2011/27912 | 9.10.2015/29497 | ruhsat / Elk | 6 güvenlik mesafesi | ölçüyle, beyan/belge | yok | madde |
| TESISAT-27 | [İyonlaştırıcı Olmayan Radyasyonun Olumsuz Etkilerinden Çevre ve Halkın Sağlığının Korunmasına Yönelik Alınması Gereken Tedbirlere İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=14134&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 14134) | 24.7.2010/27651 | görülmedi | ruhsat / Elk, Mim | 4 tanım; mesafe kuralı ayrıca bakılmalı | beyan/belge | yok | kimlik |
| TESISAT-28 | [Şarj Hizmeti Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39454&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39454) | 2.4.2022/31797 | 23.3.2026/33202 | ruhsat / Elk, Mim | 24; şarj istasyonu (Otopark 5/1-j ile birlikte) | modelden bilgi ister, beyan/belge | yok | madde |
| TESISAT-29 | [Belediye Su ve Kanalizasyon Hizmetlerinde Uyulacak Usul ve Esaslara İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16022&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 16022) | 3.4.2012/28253 | 9.8.2022/31918 | ruhsat / Mak | 5 su ve kanal hizmeti | beyan/belge | yok | madde |
| TESISAT-30 | [Mekanik tesisat](https://mevzuat.csb.gov.tr/) | Genelge 2007/11 (ÇŞİDB) | 2007 | — | ruhsat / Mak | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| TESISAT-31 | [Bina içi telefon tesisatı](https://mevzuat.csb.gov.tr/) | Genelge 23903 (ÇŞİDB) | 2001 | — | ruhsat / Elk | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| TESISAT-32 | [Radyoaktif paratonerler](https://mevzuat.csb.gov.tr/) | Genelge 864 (ÇŞİDB) | 2001 | — | ruhsat / Elk | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| TESISAT-33 | TS 9881 — Otopark tasarım kuralları | Standart | — | bakılmadı | ruhsat / Mim | atıf: Otopark Yönetmeliği, BYKHY | ölçüyle, modelden bilgi ister | yok | kimlik |
| TESISAT-34 | TS 8737 — Yapı ruhsatı formu | Standart | — | bakılmadı | ruhsat | atıf: zorunluluk tebliği kalktı (2.5.2018/30409 M); form ekleri PAİY'dedir | beyan/belge | yok | kimlik |
| TESISAT-35 | TS EN 81-20, -50; TS EN 81-40, -41, -58, -80 — Asansör ve kaldırma platformu güvenliği | Standart | — | bakılmadı | ruhsat / Mak | atıf: asansör mevzuatı, Erişilebilirlik Kılavuzu (81-20/-50 atıfı doğrulanmadı) | ölçüyle, beyan/belge | yok | doğrulanmadı |
| TESISAT-36 | TS ISO 8100-30 — Asansör sınıfları ve kuyu ölçüleri | Standart | — | bakılmadı | avan, ruhsat / Mim, Mak | atıf: asansör mevzuatı | ölçüyle | yok | kimlik |
| TESISAT-37 | TS EN 13015, TS 12255 — Asansör bakımı ve servis yeri | Standart | — | bakılmadı | işletme / Mak | atıf: asansör mevzuatı | beyan/belge | yok | kimlik |
| TESISAT-38 | TS EN 115-1, -2 — Yürüyen merdiven ve bant | Standart | — | bakılmadı | ruhsat / Mak, Mim | atıf: asansör mevzuatı | ölçüyle, beyan/belge | yok | kimlik |
| TESISAT-39 | TS EN 62305 serisi, TS 622, TS IEC 61024 — Yıldırımdan korunma | Standart | — | bakılmadı | ruhsat / Elk | atıf: elektrik mevzuatı, BYKHY | ölçüyle, beyan/belge | yok | kimlik |
| TESISAT-40 | TS HD 60364 serisi — Alçak gerilim elektrik tesisatı | Standart | — | bakılmadı | ruhsat / Elk | atıf: elektrik mevzuatı | ölçüyle, beyan/belge | yok | kimlik |
| TESISAT-41 | TS EN 12464-1 — İç mekân iş yeri aydınlatması | Standart | — | bakılmadı | ruhsat / Elk | atıf: elektrik ve iş sağlığı mevzuatı | ölçüyle | yok | kimlik |
| TESISAT-42 | TS 2166, TS EN 1856-1, -2, TS EN 13063-1, -2, TS EN 14471, TS 11388, TS 11389 — Bacalar ve bağlantıları | Standart | — | bakılmadı | ruhsat / Mak, Mim | atıf: BYKHY, BEP | ölçüyle, beyan/belge | yok | kimlik |
| TESISAT-43 | TS EN 12056-2, -3 — Bina içi cazibeli drenaj; çatı yağmur suyu | Standart | — | bakılmadı | ruhsat / Mak | atıf: su yalıtımı yönetmeliği | ölçüyle | yok | kimlik |
| TESISAT-44 | TS EN 62196-2, -3 — Elektrikli taşıt fiş ve prizleri | Standart | — | bakılmadı | ruhsat / Elk | atıf: şarj hizmeti yönetmeliği | modelden bilgi ister | yok | kimlik |
| TESISAT-45 | TS 7363, TS 6565, TS EN 1775 — Doğal gaz ve LPG iç tesisatı (adları doğrulanmadı) | Standart | — | bakılmadı | ruhsat / Mak | atıf: atıfı doğrulanmadı | ölçüyle | yok | doğrulanmadı |
| TESISAT-46 | TS 1258, TS 825 eki hesaplar, TS 2164, TS 3419, TS 3420 — Temiz su; ısıtma, havalandırma tasarımı | Standart | — | bakılmadı | ruhsat / Mak | atıf: TS 2164, 3419, 3420 BEP'te; TS 1258 atıfı doğrulanmadı | ölçüyle | yok | doğrulanmadı |
| TESISAT-47 | [Otopark](https://mevzuat.csb.gov.tr/) | Genelge 18437 (ÇŞİDB) | 1998 | — | ruhsat / Mim | içeriği okunmadı; eski yönetmelik dönemi | beyan/belge | yok | yalnız başlık |
| TESISAT-48 | Elektrikli araç şarj projesi kontrol formu kılavuzu | Kılavuz (ÇŞİDB) | doğrulanmadı | — | ruhsat / Elk | içeriği okunmadı | — | yok | yalnız başlık |
| TESISAT-49 | [Florlu Sera Gazlarına İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=41038&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 41038) | 15.10.2024/32693 | görülmedi | ruhsat / Mak | soğutma ve iklimlendirme gazları; madde madde bakılmadı | modelden bilgi ister, beyan/belge | yok | kimlik |
| TESISAT-50 | [Doğal gaz tesisatı](https://mevzuat.csb.gov.tr/) | Genelge 12925 (ÇŞİDB) | 29.7.2002 | — | ruhsat / Mak | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

<a id="madde-otopark"></a>
### Madde listesi: Otopark Yönetmeliği

| Madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| 4/1-b | Bahçe mesafesi | istisna dışında otopark olmaz | yok |
| 4/1-ç | Birim alan | binek 20 m² (manevra dâhil), kamyon ve otobüs 50 m²; yerleri planda gösterilir | var |
| 4/1-e, f | Parselinde karşılanamama | başka parsel 1500 m yarıçap ya da 2000 m yürüme; bedel | yok |
| 4/1-ı | Engelli yeri | umumi yapıda 20'de bir, en az 1 | var |
| 5/1-b–d | Yer | bodrum, yan ve arka bahçe; ön bahçe altında sınıra 3 m; ≥ 30 cm toprak örtüsü; geçiş 2,75 / 3,00 m; mekanik otopark | yok |
| 5/1-f | Sığınağın otopark olması | asıl otopark ayrıca sağlanır | yok |
| 5/1-h | Ölçüler | kapı 2,75 × 2,00 m; iç yükseklik 2,10 m; rampa %20, umumi %15, genişlik 2,75 m, iç yarıçap 2,75 m; yol 6,00 / 6,50 m; yer 2,40 × 4,90 m, engelli 3,50 m | kısmen: 5/1-h-8, 9 |
| 5/1-j | Elektrikli araç | 20 ve üstünde %5, en az 1 | var |
| 6, 7 | Bölge, genel, park et-devam et | plan | yok |
| 8, Ek-1 | Sayı | kullanıma göre; kesir yukarı; yerelde **yalnız artırılır** (büyükşehir ya da belediye meclisi; dışarıda ilgili idare); küçük parselde konutta %50'ye kadar azaltma | kısmen: konut, dükkân, banka, büro satırları |
| 9 | Beş yıllık program | — | yok |
| 10 | Ruhsat ve yapı kullanma izni | 500 m² ve altı riskli yapı parseli | yok |
| 12 | Bedel | meclisin belirlediği bölge ve tutar | yok |
| 15 | Yetki | belediye dışında il özel idaresi | yok |
| Geç. 1–4 | Önceki ruhsatlar | başvuru tarihi | yok |

<a id="madde-siginak"></a>
### Madde listesi: Sığınak Yönetmeliği

| Madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| 5, 6 | Özel ve genel; basınç ve serpinti | tür | yok |
| 7 | Hangi yapıda | muaf: 10'dan az bölümlü konut; emsal alanı 1500 m²'den az konut dışı, 1000 m²'den az resmî bina; 50 yatağa kadar konaklama; 25 yatağa kadar bakım ve sağlık; 2000 m²'den az sanayi; pazar, depo, akaryakıt | kısmen: 7/a–c |
| 8/a | Büyüklük | kişi başına net 1 m²; 1, 2, 3+ odalı konutta 2, 3, 4 kişi; yatakta %20 fazla; öbüründe emsal alanı / 20; iç yükseklik 2,40 m; 100 kişiye kadın ve erkek ayrı WC; 100 m² üstünde 2,30 m² mutfak nişi | kısmen |
| 8/b | Dış duvar ve tavan | 60 cm beton, 75 cm tuğla ya da taş, 90 cm toprak | yok |
| 8/c | Giriş | demir kapı, dik dönüş; 100 m² üstünde 2 çıkış | kısmen |
| 8/ç | Havalandırma | mekanik, süzgeç | yok |
| 10 | Genel sığınak olacak yerler | metro, AVM ve otopark bodrumu | yok |
| 12, 14 | Kayıt, ruhsat | mimari ve mekanik projede gösterim | yok |
| 13, 16, 19 | Tapu, donatım, görüş | belge | yok |

<a id="madde-asansor"></a>
### Madde listesi: asansör

| Mevzuat ve madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| PAİY 34 | Zorunluluk, sayı, kabin, kapı, sahanlık | kat sayısı ve ölçü | kısmen: 34/1, 2, 5, 8 |
| TESISAT-03 md. 8, Ek-I | Temel gerekler | kuyu dibi ve üstü boşluğu, kabin | yok |
| TESISAT-03 md. 9 | Asansörün kurulduğu bina | kuyuda asansöre ait olmayan tesisat bulunmaz | yok |
| TESISAT-03 md. 17, 19–22 | Uygunluk, CE | belge | yok |
| TESISAT-07 md. 5–9 | Trafik hesabı, avan ve uygulama projesi | sayı ve kapasite; ruhsatta avan proje | yok |
| TESISAT-04 md. 6, 7 | Binaya fenni uygunluk, tescil | ruhsat makamı kontrol eder | yok |
| TESISAT-05 | Yıllık kontrol | etiket | yok |
| yangın yönetmeliği 62, 63 | Yangın bakımından | hol, kuyu, acil durum asansörü | kısmen |

## 8. Enerji, çevre, su ve gürültü

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| ENERJI-01 | [Enerji Verimliliği Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5627&MevzuatTur=1&MevzuatTertip=5) | Kanun 5627 | 2.5.2007/26510 | 7501 s. K. (kabul 2.5.2024) | ruhsat, işletme / Mim, Mak | enerji verimliliği; madde madde bakılmadı | beyan/belge | yok | kimlik |
| ENERJI-02 | [Binalarda Enerji Performansı Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13594&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 13594) | 5.12.2008/27075 | 25.12.2026/33471 | avan, ruhsat, iskân / Mim, Mak, Elk | bütün liste: [enerji](#madde-enerji) | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| ENERJI-03 | [Binalarda Enerji Performansı Ulusal Hesaplama Yöntemine Dair Tebliğ (Tebliğ No: MHG/2017-26)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24045&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 24045) | 1.11.2017/30227 M | 25.4.2025/32881 | ruhsat, iskân / Mak | enerji kimlik belgesi hesabı | ölçüyle, modelden bilgi ister | yok | kimlik |
| ENERJI-04 | [TS 825 Binalarda Isı Yalıtım Kuralları Standardı ile İlgili Tebliğ (Tebliğ No: MHGM-2025/1)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=42347&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 42347) | 20.2.2025/32819 | görülmedi | ruhsat / Mim, Mak | TS 825'in zorunlu uygulanması | ölçüyle, modelden bilgi ister, beyan/belge | yok | kimlik |
| ENERJI-05 | [Enerji Kaynaklarının ve Enerjinin Kullanımında Verimliliğin Artırılmasına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15437&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15437) | 27.10.2011/28097 | 21.9.2024/32669 | işletme / Mak | 23 | beyan/belge | yok | madde |
| ENERJI-06 | [Merkezi Isıtma ve Sıhhi Sıcak Su Sistemlerinde Isınma ve Sıhhi Sıcak Su Giderlerinin Paylaştırılmasına İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12084&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12084) | 14.4.2008/26847 M | 8.7.2019/30825 | ruhsat, işletme / Mak | 9, 12 (gider paylaşımı, sayaç) | modelden bilgi ister, beyan/belge | yok | madde |
| ENERJI-07 | [Binalarda Su Yalıtımı Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24025&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24025) | 27.10.2017/30223 | görülmedi | ruhsat, uygulama / Mim, İnş, Mak | alt liste: [su yalıtımı](#madde-enerji) | modelden bilgi ister, beyan/belge | yok | madde |
| ENERJI-08 | [Binaların Gürültüye Karşı Korunması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23616&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23616) | 31.5.2017/30082 | 31.5.2018/30437 | ruhsat, iskân / Mim, Mak | alt liste: [gürültü](#madde-enerji) | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| ENERJI-09 | [Enerji Kimlik Belgesi Uzmanlarının Eğitim ve Denetimlerine Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=36216&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 36216) | 7.1.2021/31357 | 25.12.2026/33471 | iskân | enerji kimlik belgesi uzmanı | beyan/belge | yok | kimlik |
| ENERJI-10 | [Binalar ile Yerleşmeler İçin Yeşil Sertifika Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39565&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39565) | 12.6.2022/31864 | 28.10.2026/33414 | ruhsat, iskân / Mim, Mak | YeS-TR; gönüllü, kamu binası için ayrıca rehber; madde madde bakılmadı | modelden bilgi ister, beyan/belge | yok | kimlik |
| ENERJI-11 | [Binaların Gürültüye Karşı Korunması Hakkında Yönetmelik Kapsamında Düzenlenecek Sertifika Eğitim Programlarına Dair Tebliğ (Tebliğ No: MHG/2018-01)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24510&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 24510) | 12.4.2018/30389 | görülmedi | ruhsat | akustik uzmanlık eğitimi | beyan/belge | yok | kimlik |
| ENERJI-12 | [Çevresel Gürültü Kontrol Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39864&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39864) | 30.11.2022/32029 | görülmedi | plan, işletme / Şeh | 12, 13 | ölçüyle, beyan/belge | yok | madde |
| ENERJI-13 | [Yağmursuyu Toplama, Depolama ve Deşarj Sistemleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23689&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23689) | 23.6.2017/30105 | görülmedi | ruhsat, işletme / Mak | 10, 15, 18, 23 | ölçüyle, beyan/belge | yok | madde |
| ENERJI-14 | [Atıksu Toplama ve Uzaklaştırma Sistemleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23214&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23214) | 6.1.2017/29940 | görülmedi | ruhsat / Mak | kanal ve yağmur suyu; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| ENERJI-15 | [İçme ve Kullanma Suyu Temini ve Dağıtım Sistemleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23970&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23970) | 12.10.2017/30208 | görülmedi | ruhsat / Mak | içme suyu şebekesi; madde madde bakılmadı | beyan/belge | yok | kimlik |
| ENERJI-16 | [Kurakçıl Peyzaj Uygulamalarına İlişkin Usul ve Esaslar](https://www.resmigazete.gov.tr/eskiler/2025/10/20251018-2.pdf) | CB Kararı 10502 | 18.10.2025/33051 | görülmedi | ruhsat / Pey | madde madde bakılmadı | modelden bilgi ister, beyan/belge | yok | kimlik |
| ENERJI-17 | [Çevre Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2872&MevzuatTur=1&MevzuatTertip=5) | Kanun 2872 | 11.8.1983/18132 | 7579 s. K. (22.5.2026/33261) | plan, ruhsat / hepsi | çevre izni, ÇED, atıksu; madde madde bakılmadı | beyan/belge | yok | kimlik |
| ENERJI-18 | [Çevresel Etki Değerlendirmesi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39647&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39647) | 29.7.2022/31907 | 7.11.2026/33423 | plan, avan / hepsi | 6, 7, 15, 20; Ek-1 ve Ek-2 eşikleri | ölçüyle, beyan/belge | yok | madde |
| ENERJI-19 | [Atık Yönetimi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20644&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 20644) | 2.4.2015/29314 | 23.3.2017/30016 | işletme | atık yönetimi | beyan/belge | yok | kimlik |
| ENERJI-20 | [Sıfır Atık Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=32659&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 32659) | 12.7.2019/30829 | 9.10.2021/31623 | ruhsat, iskân, işletme / Mim | 10, 14 (bina ve yerleşke) | modelden bilgi ister, beyan/belge | yok | madde |
| ENERJI-21 | [Hafriyat Toprağı, İnşaat ve Yıkıntı Atıklarının Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5401&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 5401) | 18.3.2004/25406 | 9.10.2021/31623 | uygulama | hafriyat ve yıkıntı atığı | beyan/belge | yok | kimlik |
| ENERJI-22 | [Ambalaj Atıklarının Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=38745&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 38745) | 26.6.2021/31523 | görülmedi | işletme | ambalaj atığı | beyan/belge | yok | kimlik |
| ENERJI-23 | [Tıbbi Atıkların Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23273&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23273) | 25.1.2017/29959 | 18.8.2022/31927 | ruhsat, işletme / Mim | geçici tıbbi atık deposu; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| ENERJI-24 | [Binaların Yıkılması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39614&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39614) | 13.10.2021/31627 | 12.8.2026/33338 | uygulama / İnş, Mim | 6, 7, 10 (yıkım planı) | beyan/belge | yok | madde |
| ENERJI-25 | [Su Kirliliği Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7221&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 7221) | 31.12.2004/25687 | 23.10.2025/33056 | ruhsat / Mak | atıksu, fosseptik; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| ENERJI-26 | [Kentsel Atıksu Arıtımı Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9844&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9844) | 8.1.2006/26047 | 8.12.2023/32393 | ruhsat / Mak | arıtma | beyan/belge | yok | kimlik |
| ENERJI-27 | [Toprak Kirliliğinin Kontrolü ve Noktasal Kaynaklı Kirlenmiş Sahalara Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=14026&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 14026) | 8.6.2010/27605 | 11.7.2013/28704 | plan / Jeo | kirlenmiş saha | beyan/belge | yok | kimlik |
| ENERJI-28 | [Isınmadan Kaynaklanan Hava Kirliliğinin Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7265&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 7265) | 13.1.2005/25699 | 16.9.2026/33372 | ruhsat, işletme / Mak | 7, 8, 10–12 | beyan/belge | yok | madde |
| ENERJI-29 | [Hava Kalitesi Değerlendirme ve Yönetimi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12188&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12188) | 6.6.2008/26898 | 5.5.2009/27219 | plan | hava kalitesi | beyan/belge | yok | kimlik |
| ENERJI-30 | [Sanayi Kaynaklı Hava Kirliliğinin Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13184&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 13184) | 3.7.2009/27277 | 6.11.2020/31296 | ruhsat / Mak | baca yüksekliği; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| ENERJI-31 | [Yeraltı Suları Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=167&MevzuatTur=1&MevzuatTertip=4) | Kanun 167 | 23.12.1960/10688 | belirlenemedi | uygulama / Jeo | yeraltı suyu ve kuyu izni | beyan/belge | yok | kimlik |
| ENERJI-32 | [Sular Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=831&MevzuatTur=1&MevzuatTertip=3) | Kanun 831 | 10.5.1926/368 | belirlenemedi | ruhsat / Mak | sular | beyan/belge | yok | kimlik |
| ENERJI-33 | [Bodrum ve temelde su yalıtımı](https://mevzuat.csb.gov.tr/) | Genelge 2013/31 (ÇŞİDB) | 2013 | — | ruhsat / Mim, İnş | su yalıtımı projede gösterilir | modelden bilgi ister, beyan/belge | yok | madde |
| ENERJI-34 | [Yakıt ve yakma](https://mevzuat.csb.gov.tr/) | Genelge 2024/5 (ÇŞİDB) | 2024 | — | ruhsat / Mak | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| ENERJI-35 | TS 825 — Binalarda ısı yalıtım kuralları | Standart | — | bakılmadı | ruhsat / Mim, Mak | atıf: BEP; tebliğ 20.2.2025/32819 | ölçüyle, modelden bilgi ister | yok | kimlik |
| ENERJI-36 | TS EN ISO 6946, 10211, 14683; TS EN 12207; TS EN 16798 serisi — Isıl direnç, ısı köprüsü, hava sızdırmazlığı, iç ortam | Standart | — | bakılmadı | ruhsat / Mim, Mak | atıf: BEP | ölçüyle, modelden bilgi ister | yok | kimlik |
| ENERJI-37 | TS EN 15978, TS EN ISO 14040 — Yaşam döngüsü değerlendirmesi | Standart | — | bakılmadı | ruhsat, iskân / Mim | atıf: BEP 27/B; PAİY 64/1 | ölçüyle, modelden bilgi ister, beyan/belge | yok | kimlik |
| ENERJI-38 | TS EN ISO 717-1, -2; 10052; 16032; 16283-1, -2, -3 — Ses yalıtımının değerlendirilmesi ve yerinde ölçümü | Standart | — | bakılmadı | iskân / Mim | atıf: gürültü yönetmeliği | ölçüyle | yok | kimlik |
| ENERJI-39 | TS EN 12354-1, -2, -3; TS 9315 ISO 1996-1, -2 — Akustik hesap; çevre gürültüsü | Standart | — | bakılmadı | ruhsat / Mim | atıf: gürültü yönetmeliği | ölçüyle | yok | kimlik |
| ENERJI-40 | TS EN 1504-3, 998-1, 12390-8, 934-2, 12004-1 — Su yalıtımında kullanılan malzeme ve deneyler | Standart | — | bakılmadı | uygulama / İnş, Mim | atıf: su yalıtımı yönetmeliği | beyan/belge | yok | kimlik |
| ENERJI-41 | TS 13633, TS 13264, TS 13895, TS 13883 — Yıkım işleri | Standart | — | bakılmadı | uygulama / İnş | atıf: yıkım yönetmeliği | beyan/belge | yok | kimlik |
| ENERJI-42 | [ÇED](https://mevzuat.csb.gov.tr/) | Genelge 2026/4 (ÇŞİDB) | 2026 | — | ruhsat | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| ENERJI-43 | [Atık su projesi onayı](https://mevzuat.csb.gov.tr/) | Genelge 2025/5 (ÇŞİDB) | 2025 | — | ruhsat / Mak | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| ENERJI-44 | [Isı yalıtımı](https://mevzuat.csb.gov.tr/) | Genelge 7371 (ÇŞİDB) | 1992 | — | ruhsat / Mim, Mak | içeriği okunmadı; eski yönetmelik dönemi | beyan/belge | yok | yalnız başlık |
| ENERJI-45 | Neredeyse Sıfır Enerjili Binalar Rehberi | Kılavuz (ÇŞİDB) | doğrulanmadı | — | avan, ruhsat / Mim, Mak | içeriği okunmadı | — | yok | yalnız başlık |
| ENERJI-46 | Kamu Binaları Yeşil Sertifika Rehberi | Kılavuz (ÇŞİDB) | 2026 | — | avan / Mim | içeriği okunmadı | — | yok | yalnız başlık |
| ENERJI-47 | Yerinde içilemez su kılavuzu | Kılavuz (ÇŞİDB) | doğrulanmadı | — | ruhsat / Mak | içeriği okunmadı | — | yok | yalnız başlık |
| ENERJI-48 | [Çevre İzin ve Lisans Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20033&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 20033) | 10.9.2014/29115 | 23.2.2023/32113 | işletme | tesisin çevre izni ve lisansı; madde madde bakılmadı | beyan/belge | yok | kimlik |
| ENERJI-49 | [Koku Oluşturan Emisyonların Kontrolü Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18607&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18607) | 19.7.2013/28712 | görülmedi | avan, işletme / Mak | koku kaynağı tesisler; madde madde bakılmadı | beyan/belge | yok | kimlik |
| ENERJI-50 | [Endüstriyel Emisyonların Yönetimi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=42731&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 42731) | 14.1.2025/32782 | görülmedi | avan, işletme | büyük sanayi tesisi emisyonu; madde madde bakılmadı | beyan/belge | yok | kimlik |
| ENERJI-51 | [Atıkların Düzenli Depolanmasına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13887&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 13887) | 26.3.2010/27533 | bakılmadı | plan, avan / İnş | düzenli depolama tesisi; madde madde bakılmadı | beyan/belge | yok | kimlik |
| ENERJI-52 | [TOKİ sosyal konut projelerinde ÇED](https://mevzuat.csb.gov.tr/) | Genelge 2022/18 (ÇŞİDB) | 29.12.2022 | — | ruhsat | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| ENERJI-53 | [Yeşil alanların sulanması](https://mevzuat.csb.gov.tr/) | Genelge 2023/13 (ÇŞİDB) | 23.10.2023 | — | uygulama / Pey | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| ENERJI-54 | [Eğlence yerlerinden kaynaklanan gürültü](https://mevzuat.csb.gov.tr/) | Genelge 2011/11 (ÇŞİDB) | 13.6.2011 | — | işletme | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

<a id="madde-enerji"></a>
### Madde listesi: enerji, su yalıtımı, gürültü

| Mevzuat ve madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| BEP 5 | İlkeler | sınıf; 5/1 25.12.2026'da değişti | yok |
| BEP 7, 8 | Mimari tasarım ve uygulama | yön, gölge, doğal ışık ve havalandırma | yok |
| BEP 9, 10 | Isı yalıtımı ve projesi | kabuk U değerleri, ısı köprüsü (TS 825) | yok |
| BEP 11–20 | Tesisat | yalıtım, sızdırmazlık, otomatik kontrol (Mak) | yok |
| BEP 21, 22 | Elektrik, aydınlatma, yenilenebilir | belge | yok |
| BEP 23 | Neredeyse sıfır enerjili bina | hangi yapıda, hangi sınıf | yok |
| BEP 25–27 | Enerji kimlik belgesi | iskânda belge | yok |
| BEP 27/A, 27/B | 2026 ekleri; yaşam döngüsü | en az 10 000 m² yapıda, iskânda | yok |
| Su yalıtımı 5, 6 | İlke, projelendirme | detaylar mimari ve tesisat projesinde gösterilir | yok |
| Su yalıtımı 9–13 | Temel, döşeme, perde | sistem, drenaj | yok |
| Su yalıtımı 14–18 | Balkon ve çatı, yağmur suyu | detay, eğim, süzgeç | yok |
| Su yalıtımı 19–23 | Islak hacim | detay, yükseltme | yok |
| Su yalıtımı 24–26 | Su deposu ve havuz | detay | yok |
| Gürültü 5 | Proje ve ruhsat | yeni bina, kullanım değişikliği, esaslı tadilat; sağlanmazsa ruhsat ve iskân verilmez | yok |
| Gürültü 6, 10, 11 | Yapı elemanı, ses yalıtımı sınırı | duvar ve döşemenin değeri | yok |
| Gürültü 12–14 | İç gürültü, tesisat, yansışım | mahalin kullanımına göre sınır | yok |
| Gürültü 16, 19 | Hesap yöntemi, uzman | akustik rapor ve proje | yok |
| Gürültü 22 | Akustik sınıf | belge | yok |

## 9. Yapı malzemeleri

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| URUN-01 | [Yapı Malzemeleri Yönetmeliği (305/2011/AB)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18568&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18568) | 10.7.2013/28703 | 20.2.2026/33174 | ruhsat, uygulama / hepsi | performans beyanı ve CE işareti; madde madde bakılmadı | beyan/belge | yok | kimlik |
| URUN-02 | [Yapı Malzemelerinin Tabi Olacağı Kriterler Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13160&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 13160) | 26.6.2009/27270 | 14.4.2011/27905 | uygulama / hepsi | ulusal kriterler ve G işareti | beyan/belge | yok | kimlik |
| URUN-03 | [Yapı Malzemeleri Yönetmeliği (305/2011/AB) Kapsamında Uygulanacak Uyumlaştırılmış Teknik Şartnamelerin Duyurulması ve Eşvarlık Dönemine Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39501&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 39501) | 29.4.2022/31824 | görülmedi | uygulama | uyumlaştırılmış şartname listesi | beyan/belge | yok | kimlik |
| URUN-04 | [Yapı Malzemeleri Yönetmeliği (305/2011/AB) Kapsamında Onaylanmış Kuruluşların Görevlendirilmesi, İzlenmesi ve Denetlenmesi Hakkında Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39577&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 39577) | 17.6.2022/31869 | görülmedi | uygulama | onaylanmış kuruluş | beyan/belge | yok | kimlik |
| URUN-05 | [Yapı Malzemeleri Yönetmeliği (305/2011/AB) Kapsamında Teknik Değerlendirme Kuruluşlarının Görevlendirilmesi, İzlenmesi ve Denetlenmesi Hakkında Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39578&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 39578) | 17.6.2022/31869 | görülmedi | uygulama | teknik değerlendirme kuruluşu | beyan/belge | yok | kimlik |
| URUN-06 | [Yapı Malzemeleri Yönetmeliği (305/2011/AB) Kapsamında, Yapı Malzemelerinin Yangına Tepki Sınıflarına, Yapı Elemanlarının Yangına Dayanıklılığına, Çatı ve Çatı Kaplamalarının Dış Yangın Performansına Dair Tebliğ (MHG/2017-13)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23563&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 23563) | 5.5.2017/30057 | 29.4.2022/31824 | ruhsat, uygulama / Mim | yangına tepki ve dayanım sınıfları | modelden bilgi ister, beyan/belge | yok | kimlik |
| URUN-07 | [Yapı Malzemeleri Yönetmeliği (305/2011/AB) ve Yapı Malzemelerinin Tabi Olacağı Kriterler Hakkında Yönetmelik Kapsamındaki Yapı Malzemelerinin Tabi Olacakları Performansın Değişmezliğinin Değerlendirilmesi ve Doğrulanması Sistemleri Hakkında Tebliğ (MHG/2017-14)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23565&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 23565) | 5.5.2017/30057 | 29.4.2022/31824 | uygulama | hangi malzemeye hangi sistem | beyan/belge | yok | kimlik |
| URUN-08 | [Yapı Malzemelerinin Tabi Olacağı Kriterler Hakkında Yönetmeliğe Göre Uygunluk Teyit Sistemlerinin Uygulanmasına Dair Tebliğ (Tebliğ No: YİG/2010-02)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13778&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 13778) | 6.2.2010/27485 | görülmedi | uygulama | uygunluk teyidi | beyan/belge | yok | kimlik |
| URUN-09 | [Yapı Malzemelerinin Tabi Olacağı Kriterler Hakkında Yönetmelik Kapsamındaki Ulusal Teknik Şartnamelere Uygulanacak Geçiş Süresi Hakkında Tebliğ (Tebliğ No: MHG/2014-21)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20013&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 20013) | 29.8.2014/29103 | görülmedi | uygulama | ulusal şartnamede geçiş | beyan/belge | yok | kimlik |
| URUN-10 | [Mecburi Uygulamaya Alınan Ürünlere İlişkin Türk Standartlarına Dair Tebliğ (Tebliğ No: SGM 2022/40)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40410&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 40410) | 11.5.2023/32187 | 5.9.2025/33008 | uygulama | zorunlu Türk standartları listesi | beyan/belge | yok | kimlik |
| URUN-11 | [Çevre, Şehircilik ve İklim Değişikliği Bakanlığı Yapı Malzemeleri Piyasa Gözetimi ve Denetimi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39789&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39789) | 28.10.2022/31997 | görülmedi | uygulama | piyasa gözetimi | beyan/belge | yok | kimlik |
| URUN-12 | [Ürün Güvenliği ve Teknik Düzenlemeler Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7223&MevzuatTur=1&MevzuatTertip=5) | Kanun 7223 | 12.3.2020/31066 | belirlenemedi | uygulama | ürün güvenliği | beyan/belge | yok | kimlik |
| URUN-13 | [Beton numuneleri](https://mevzuat.csb.gov.tr/) | Genelge 2015/04 (ÇŞİDB) | 2015 | — | uygulama / İnş | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| URUN-14 | [Taze beton](https://mevzuat.csb.gov.tr/) | Genelge 2022/7 (ÇŞİDB) | 2022 | — | uygulama / İnş | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

## 10. Koruma alanları ve kısıtlar

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KORUMA-01 | [Kültür ve Tabiat Varlıklarını Koruma Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2863&MevzuatTur=1&MevzuatTertip=5) | Kanun 2863 | 23.7.1983/18113 | 7590 s. K. (kabul 24.7.2026) | plan, avan, ruhsat / Mim, Şeh | 10, 15–18 (sit ilanı, izinsiz müdahale yasağı, plan, onarım, gruplama), 57 | beyan/belge, yorum | yok | madde |
| KORUMA-02 | [Korunması Gerekli Taşınmaz Kültür Varlıklarının Yapı Esasları ve Denetimine Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=8322&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 8322) | 11.6.2005/25842 | 7.12.2014/29198 | avan, ruhsat, uygulama / Mim | 4, 6 esaslar, 9 rölöve–restitüsyon–restorasyon, 10 ek yapı, 12, 14, 15 | beyan/belge, yorum | yok | madde |
| KORUMA-03 | [Koruma Amaçlı İmar Planları ve Çevre Düzenleme Projelerinin Hazırlanması, Gösterimi, Uygulaması, Denetimi ve Müelliflerine İlişkin Usul ve Esaslara Ait Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9171&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9171) | 26.7.2005/25887 | 5.1.2017/29939 | plan, avan / Şeh, Mim | 4–6, 8, 10, 11, 14, 24, 26 (koruma amaçlı imar planı, çevre düzenleme projesi) | beyan/belge, yorum | yok | madde |
| KORUMA-04 | [Koruma Amaçlı İmar Planlarının Yapımına İlişkin Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10526&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 10526) | 23.7.2006/26237 | görülmedi | plan / Şeh | koruma amaçlı imar planı yapımı | beyan/belge | yok | kimlik |
| KORUMA-05 | [Korunması Gerekli Taşınmaz Kültür Varlıklarının ve Sitlerin Tespit ve Tescili Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15958&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15958) | 13.3.2012/28232 | 9.1.2015/29231 | avan, ruhsat / Mim | tespit ve tescil | beyan/belge | yok | kimlik |
| KORUMA-06 | [Alan Yönetimi ile Anıt Eser Kurulunun Kuruluş ve Görevleri ile Yönetim Alanlarının Belirlenmesine İlişkin Usul ve Esaslar Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9637&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9637) | 27.11.2005/26006 | 26.3.2021/31435 | plan / Şeh | alan yönetimi | beyan/belge | yok | kimlik |
| KORUMA-07 | [Taşınmaz Kültür Varlıklarına Yardım Sağlanmasına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20788&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 20788) | 27.5.2015/29368 | 6.5.2023/32182 | avan / Mim | yardım başvurusu, proje | beyan/belge | yok | kimlik |
| KORUMA-08 | [Taşınmaz Kültür Varlıklarının Korunmasına Ait Katkı Payına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=21080&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 21080) | 22.8.2015/29453 | görülmedi | avan | katkı payı | beyan/belge | yok | kimlik |
| KORUMA-09 | [Korunması Gerekli Kültür Varlıklarının Onarımları ve Restorasyonları ile Çevre Düzenlemesine İlişkin Mal ve Hizmet Alımlarına Dair Usul ve Esaslar](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5738&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (CB Kararı 5738) | 16.6.2022/31868 | 30.4.2024/32532 | avan, uygulama / Mim | ihale usulü | beyan/belge | yok | kimlik |
| KORUMA-10 | [Vakıf Kültür Varlıklarının Onarımları ve Restorasyonları ile Çevre Düzenlemesine İlişkin Mal ve Hizmet Alımlarına Dair Usul ve Esaslar](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=263&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (CB Kararı 263) | 31.10.2018/30581 | 11.5.2024/32543 | avan, uygulama / Mim | vakıf varlıklarında ihale | beyan/belge | yok | kimlik |
| KORUMA-11 | [Vakıflar Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5737&MevzuatTur=1&MevzuatTertip=5) | Kanun 5737 | 27.2.2008/26800 | 7565 s. K. (kabul 20.11.2025) | avan / Mim | vakıf kültür varlığı | beyan/belge | yok | kimlik |
| KORUMA-12 | [Kültür ve Tabiat Varlıklarını Koruma Kanunu Kapsamında Kültür ve Turizm Bakanlığına Yapılacak Başvurular ile Sunulacak Hizmetler Karşılığı Alınacak Bedellere İlişkin Usul ve Esaslar Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46353&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46353) | 27.10.2026/33413 | görülmedi | avan | başvuru ücretleri | beyan/belge | yok | kimlik |
| KORUMA-13 | [Çanakkale Savaşları Gelibolu Tarihi Alanı Hakkında Bazı Düzenlemeler Yapılmasına Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6546&MevzuatTur=1&MevzuatTertip=5) | Kanun 6546 | 28.6.2014/29044 | 7565 s. K. (kabul 20.11.2025) | plan, avan / Mim | Gelibolu Tarihî Alanı | beyan/belge | yok | kimlik |
| KORUMA-14 | [Çanakkale Savaşları Gelibolu Tarihi Alanında Yapılaşmanın ve Yapıların Kullanımının Denetimi ile Kültür ve Tabiat Varlıklarını Koruma Komisyonunun Çalışma Usul ve Esaslarına İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20481&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 20481) | 24.1.2015/29246 | 23.10.2026/33409 | avan, ruhsat / Mim | 5, 6 yapılaşma | ölçüyle, beyan/belge | yok | madde |
| KORUMA-15 | [Uludağ Alan Başkanlığı Hakkında Cumhurbaşkanlığı Kararnamesi (Kararname Numarası: 117)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=117&MevzuatTur=19&MevzuatTertip=5) | CB Kararnamesi 117 | 26.1.2023/32085 | bakılmadı | plan, avan | Uludağ Alanı | beyan/belge | yok | kimlik |
| KORUMA-16 | [Kapadokya Alanı Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7174&MevzuatTur=1&MevzuatTertip=5) | Kanun 7174 | 1.6.2019/30791 | 7464 s. K. (2.11.2023/32357) | plan, avan | Kapadokya Alanı | beyan/belge | yok | kimlik |
| KORUMA-17 | [Özel Çevre Koruma Kurumu Başkanlığı Kurulmasına Dair Kanun Hükmünde Kararname](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=383&MevzuatTur=4&MevzuatTertip=5) | KHK 383 | 13.11.1989/20341 | bakılmadı | plan, avan | özel çevre koruma bölgeleri | beyan/belge | yok | kimlik |
| KORUMA-18 | [Korunan Alanların Tespit, Tescil ve Onayına İlişkin Usul ve Esaslara Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23605&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23605) | 19.7.2012/28358 | 27.11.2026/33443 | plan / Şeh | korunan alan tespiti | beyan/belge | yok | kimlik |
| KORUMA-19 | [Korunan Alanlarda Yapılacak Planlara Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15988&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15988) | 23.3.2012/28242 | 6.12.2016/29910 | plan / Şeh | 4, 6, 10 | beyan/belge | yok | madde |
| KORUMA-20 | [Milli Parklar Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2873&MevzuatTur=1&MevzuatTertip=5) | Kanun 2873 | 11.8.1983/18132 | 7576 s. K. (kabul 11.3.2026) | plan, avan / Mim | 5, 7 ve izin hükümleri | beyan/belge | yok | madde |
| KORUMA-21 | [Milli Parklar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5413&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 5413) | 12.12.1986/19309 | 18.3.2014/28945 | plan, avan / Mim | gelişme planı; madde madde bakılmadı | beyan/belge | yok | kimlik |
| KORUMA-22 | [Turizmi Teşvik Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2634&MevzuatTur=1&MevzuatTertip=5) | Kanun 2634 | 16.3.1982/17635 | 7565 s. K. (kabul 20.11.2025) | plan, avan / Mim | 5, 6, 8, 37 (belge, bölge, tahsis) | beyan/belge | yok | madde |
| KORUMA-23 | [Kamu Taşınmazlarının Turizm Yatırımlarına Tahsisi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10517&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10517) | 21.7.2006/26235 | 1.7.2026/33297 | avan / Mim | kamu taşınmazının turizme tahsisi | beyan/belge | yok | kimlik |
| KORUMA-24 | [Orman Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6831&MevzuatTur=1&MevzuatTertip=3) | Kanun 6831 | 8.9.1956/9402 | 7584 s. K. (kabul 11.6.2026) | plan, avan / Mim | 16–18 izin, 52 özel ormanda yapı oranı, 116 | ölçüyle, beyan/belge | yok | madde |
| KORUMA-25 | [Orman Kanununun 16 ncı Maddesinin Uygulanması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40997&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40997) | 24.9.2024/32672 | 22.8.2025/32994 | plan, avan | Orman K. 16 izinleri | beyan/belge | yok | kimlik |
| KORUMA-26 | [Orman Kanununun 17 nci Maddesinin İkinci Fıkrasının Uygulanması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40966&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40966) | 11.9.2024/32659 | görülmedi | plan, avan | Orman K. 17/2 | beyan/belge | yok | kimlik |
| KORUMA-27 | [Orman Kanununun 17 nci Maddesinin Üçüncü Fıkrasının Uygulanması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39077&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39077) | 30.11.2021/31675 | 15.2.2023/32105 | plan, avan | Orman K. 17/3 | beyan/belge | yok | kimlik |
| KORUMA-28 | [Orman Kanununun 18 inci Maddesinin Uygulanması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39078&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39078) | 30.11.2021/31675 | 4.12.2026/33450 | plan, avan | Orman K. 18 | beyan/belge | yok | kimlik |
| KORUMA-29 | [Orman Kanununun 35.Maddesindeki Yapı Sistemlerinin Tesbiti ve Uygulanmasına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=848323&MevzuatTur=3&MevzuatTertip=5) | Yönetmelik (BKK 84/8323) | 9.8.1984/18484 | görülmedi | ruhsat / Mim | 3–6, 9 orman köyünde yapı | ölçüyle, beyan/belge | yok | madde |
| KORUMA-30 | [Orman Kadastrosu ve 2/B Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16778&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 16778) | 20.11.2012/28473 | 13.1.2026/33136 | plan, tapu / Har | orman kadastrosu, 2/B | beyan/belge | yok | kimlik |
| KORUMA-31 | [Devlet Ormanlarındaki Yayla Alanlarının Tespiti ve İdaresi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=17181&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 17181) | 7.3.2013/28580 | 13.2.2021/31394 | plan | yayla alanı | beyan/belge | yok | kimlik |
| KORUMA-32 | [Muhafaza Ormanlarının Ayrılması ve İdaresi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7395&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 7395) | 13.8.1984/18492 | derlenmiş metinden okunamadı | plan, avan | 12, 16 muhafaza ormanı | beyan/belge | yok | madde |
| KORUMA-33 | [Mera Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4342&MevzuatTur=1&MevzuatTertip=5) | Kanun 4342 | 28.2.1998/23272 | 7554 s. K. (kabul 19.7.2025) | plan, avan / Mim | 14 tahsis değişikliği, 20 yaylada yapı | beyan/belge | yok | madde |
| KORUMA-34 | [Mera Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5057&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 5057) | 31.7.1998/23419 | 3.5.2025/32889 | plan | mera tahsisi | beyan/belge | yok | kimlik |
| KORUMA-35 | [Toprak Koruma ve Arazi Kullanımı Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5403&MevzuatTur=1&MevzuatTertip=5) | Kanun 5403 | 19.7.2005/25880 | 7584 s. K. (kabul 11.6.2026) | plan, ruhsat / Mim | 13 tarım dışı kullanım, 20, 21 | beyan/belge | yok | madde |
| KORUMA-36 | [Tarım Arazilerinin Korunması ve Kullanılması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=45092&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 45092) | 4.4.2026/33214 | 4.8.2026/33330 | plan, ruhsat / Mim | tarımsal amaçlı yapı; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| KORUMA-37 | [Askeri Yasak Bölgeler ve Güvenlik Bölgeleri Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2565&MevzuatTur=1&MevzuatTertip=5) | Kanun 2565 | 22.12.1981/17552 | 7077 s. K. (kabul 1.2.2018) | plan, avan / Mim | 5, 8, 9, 21, 27 (yasak ve güvenlik bölgesinde yapı) | ölçüyle, beyan/belge | yok | madde |
| KORUMA-38 | [Askeri Yasak Bölgeler ve Güvenlik Bölgeleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=835949&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (BKK 83/5949) | 30.4.1983/18033 | 14.11.2026/33430 | plan, avan | bölge esasları; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| KORUMA-39 | [Türk Sivil Havacılık Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2920&MevzuatTur=1&MevzuatTertip=5) | Kanun 2920 | 19.10.1983/18196 | 7590 s. K. (kabul 24.7.2026) | plan, avan / Mim | 47 havaalanı çevresinde yapı | ölçüyle, beyan/belge | yok | madde |
| KORUMA-40 | [Haberleşme, Seyrüsefer ve Gözetim Sistemleri Mânia Kriterleri Hakkında Yönetmelik (SHY-CNS/MÂNİA)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46366&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46366) | 5.11.2026/33421 | görülmedi | plan, avan / Mim | 6 (radar 15 000 m, VOR/DME/NDB 3 000 m içinde görüş), 8, 9 | ölçüyle, beyan/belge | yok | madde |
| KORUMA-41 | [Heliport Yapım ve İşletim Yönetmeliği (SHY-14B)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=23558&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 23558) | 3.5.2017/30055 | 15.1.2019/30656 | avan, ruhsat / Mim | 5, 9 heliport | ölçüyle, beyan/belge | yok | madde |
| KORUMA-42 | [Karayolları Genel Müdürlüğünün Hizmetleri Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6001&MevzuatTur=1&MevzuatTertip=5) | Kanun 6001 | 13.7.2010/27640 | 7546 s. K. (kabul 27.3.2025) | plan, avan | 18, 19 karayolu sınırı ve kamulaştırma | beyan/belge | yok | madde |
| KORUMA-43 | [Karayolları Trafik Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2918&MevzuatTur=1&MevzuatTertip=5) | Kanun 2918 | 18.10.1983/18195 | 7590 s. K. (kabul 24.7.2026) | plan, avan | karayolu yakınında tesis izni | beyan/belge | yok | kimlik |
| KORUMA-44 | [Karayolları Trafik Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=8182&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 8182) | 18.7.1997/23053 M | 19.12.2026/33465 | plan, avan | karayolu kenarında tesis; madde madde bakılmadı | beyan/belge | yok | kimlik |
| KORUMA-45 | [Karayolları Kenarında Yapılacak ve Açılacak Tesisler Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4702&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4702) | 15.5.1997/22990 | 13.8.2022/31922 | plan, avan / Mim | 17 kavşak uzaklığı, 21, 27, 37, 40 cephe, 41 yapı yaklaşma, 42 (50 m) | ölçüyle, beyan/belge | yok | madde |
| KORUMA-46 | [Karayolu Altyapı Güvenlik Yönetimi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=47404&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 47404) | 11.12.2026/33457 | görülmedi | plan | 2, 5, 6 etki değerlendirmesi ve denetim | beyan/belge | yok | madde |
| KORUMA-47 | [Türkiye Demiryolu Ulaştırmasının Serbestleştirilmesi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6461&MevzuatTur=1&MevzuatTertip=5) | Kanun 6461 | 1.5.2013/28634 | 7297 s. K. (kabul 11.3.2021) | plan | demiryolu taşınmazı | beyan/belge | yok | kimlik |
| KORUMA-48 | [Demiryolu Hemzemin Geçitlerinde Alınacak Tedbirler ve Uygulama Esaslarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40076&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40076) | 11.2.2023/32101 | görülmedi | plan / Har | 5, 9–11, 14 hemzemin geçit | ölçüyle, beyan/belge | yok | madde |
| KORUMA-49 | [Orman Parkları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39544&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39544) | 28.5.2022/31849 | görülmedi | plan, avan | 6, 13, 14 | ölçüyle, beyan/belge | yok | madde |
| KORUMA-50 | [İçme-Kullanma Suyu Havzalarının Korunmasına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24036&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24036) | 28.10.2017/30224 | 4.8.2026/33330 | plan, avan / Mim | 9 mutlak (300 m), 10 kısa mesafeli (sonraki 700 m), 11–13 | ölçüyle, beyan/belge | yok | madde |
| KORUMA-51 | [Taşkın Yönetim Planlarının Hazırlanması, Uygulanması ve İzlenmesi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=21532&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 21532) | 12.5.2016/29710 | görülmedi | plan | taşkın yönetim planı | beyan/belge | yok | kimlik |
| KORUMA-52 | [Taşkın Sulara ve Su Baskınlarına Karşı Korunma Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4373&MevzuatTur=1&MevzuatTertip=3) | Kanun 4373 | 21.1.1943/5310 | 7297 s. K. (kabul 11.3.2021) | plan, avan | taşkından korunma | beyan/belge | yok | kimlik |
| KORUMA-53 | [Taşkın ve Rüsubat Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31468&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31468) | 3.5.2019/30763 | 2.6.2024/32564 | plan, avan | 10, 14 dere yatağı ve taşkın alanı | ölçüyle, beyan/belge | yok | madde |
| KORUMA-54 | [Sulak Alanların Korunması Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19546&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 19546) | 4.4.2014/28962 | 5.9.2026/33361 | plan, avan / Şeh | sulak alan bölgeleri ve tampon; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| KORUMA-55 | [Maden Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3213&MevzuatTur=1&MevzuatTertip=5) | Kanun 3213 | 15.6.1985/18785 | 7554 s. K. (kabul 19.7.2025) | plan, avan | maden alanında yapı | beyan/belge | yok | kimlik |
| KORUMA-56 | [Yenilenebilir Enerji Kaynaklarının Elektrik Enerjisi Üretimi Amaçlı Kullanımına İlişkin Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5346&MevzuatTur=1&MevzuatTertip=5) | Kanun 5346 | 18.5.2005/25819 | 7599 s. K. (kabul 3.12.2026) | plan | yenilenebilir enerji alanı | beyan/belge | yok | kimlik |
| KORUMA-57 | [Jeotermal Kaynaklar ve Doğal Mineralli Sular Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5686&MevzuatTur=1&MevzuatTertip=5) | Kanun 5686 | 13.6.2007/26551 | 7334 s. K. (kabul 18.7.2021) | plan, avan | jeotermal koruma alanı | beyan/belge | yok | kimlik |
| KORUMA-58 | [Sabotajlara Karşı Koruma Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=8813543&MevzuatTur=3&MevzuatTertip=5) | Yönetmelik (BKK 88/13543) | 28.12.1988/20033 | görülmedi | ruhsat, işletme | 5–7 duyarlı tesis | beyan/belge | yok | madde |
| KORUMA-59 | [Sivil Müdafaa Bakımından Şehir ve Kasaba Planlarıyla Mühim Bina ve Tesislerde Tatbik Olunacak Esaslar Hakkında Nizamname](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=411715&MevzuatTur=2&MevzuatTertip=3) | Tüzük (no 411715) | 6.7.1959/10245 | görülmedi | plan, ruhsat / Mim, Şeh | 2, 3, 5–7, 15 plan ve bina | ölçüyle, beyan/belge | yok | madde |
| KORUMA-60 | [Milli Müdafaa Mükellefiyeti Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3634&MevzuatTur=1&MevzuatTertip=3) | Kanun 3634 | 16.6.1939/4234 | belirlenemedi | plan | sığınak, savunma sanayii alanı yetkileri | beyan/belge | yok | kimlik |
| KORUMA-61 | [Tabii Afet Nedeniyle Meydana Gelen Hasar ve Tahribata İlişkin Hizmetlerin Yürütülmesine Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4123&MevzuatTur=1&MevzuatTertip=5) | Kanun 4123 | 25.7.1995/22354 | belirlenemedi | plan | afet bölgesi hizmetleri | beyan/belge | yok | kimlik |
| KORUMA-62 | [Doğal sit alanları koruma ve kullanma koşulları](https://mevzuat.csb.gov.tr/) | İlke kararı 113 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | 20.7.2022/31898; değişiklik 118 (5.11.2022/32004) | — | plan, avan / Mim | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | kimlik |
| KORUMA-63 | [Doğal sitte ruhsat değişikliği ve basit onarım](https://mevzuat.csb.gov.tr/) | İlke kararı 94 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | 25.3.2016/29664; 144–145 ile değişti (15.8.2025/32987) | — | ruhsat / Mim | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | kimlik |
| KORUMA-64 | [Anıt ağaçlar](https://mevzuat.csb.gov.tr/) | İlke kararı 117 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | yayım tarihi ayrıca bakılmalı | — | avan / Pey | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | yalnız başlık |
| KORUMA-65 | [Doğal sit alanlarına ilişkin karar](https://mevzuat.csb.gov.tr/) | İlke kararı 138 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | 26.3.2024/32501 | — | plan, avan | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | kimlik |
| KORUMA-66 | [2026 kararları](https://mevzuat.csb.gov.tr/) | İlke kararı 151–159 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | 3.11.2026/33419 | — | plan, avan | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | kimlik |
| KORUMA-67 | [Köy yerleşik alanları](https://mevzuat.csb.gov.tr/) | İlke kararı 16 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | 20.6.2012/28329 | — | plan, ruhsat | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | kimlik |
| KORUMA-68 | [Rüzgâr ve güneş enerji santralleri](https://mevzuat.csb.gov.tr/) | İlke kararı 98, 100 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | yayım tarihi ayrıca bakılmalı | — | plan, avan | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | yalnız başlık |
| KORUMA-69 | [Doğal sit ve tabiat varlığına ilişkin öbür kararlar](https://mevzuat.csb.gov.tr/) | İlke kararı 33, 47, 56, 69, 95, 103, 105, 147 (Tabiat Varlıklarını Koruma Merkez Komisyonu) | yayım tarihi ayrıca bakılmalı | — | plan, avan | karar metni ayrıca okunmalı | beyan/belge, yorum | yok | yalnız başlık |
| KORUMA-70 | Kültür Varlıklarını Koruma Yüksek Kurulu ilke kararları (kentsel, arkeolojik, tarihî sit; rölöve–restitüsyon–restorasyon; grup) | KTB; erişilemedi | — | — | plan, avan, ruhsat / Mim | — | — | yok | doğrulanmadı |
| KORUMA-71 | [Kıyıda ve koruma amaçlı planda uygulama](https://mevzuat.csb.gov.tr/) | Genelge 2008/9 (ÇŞİDB) | 2008 | — | plan / Şeh | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| KORUMA-72 | [Korunan alanlarda plan teklifi](https://mevzuat.csb.gov.tr/) | Genelge 2017/01, 2014/23 (ÇŞİDB) | 2017, 2014 | — | plan / Şeh | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

## 11. Mülkiyet, tapu ve kadastro

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| MULK-01 | [Kat Mülkiyeti Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=634&MevzuatTur=1&MevzuatTertip=5) | Kanun 634 | 2.7.1965/12038 | 7579 s. K. (22.5.2026/33261) | ruhsat, tapu / Mim, Har | bütün liste: [Kat Mülkiyeti](#madde-kmk) | ölçüyle, modelden bilgi ister, beyan/belge | kısmen: arsa payı `contracts/arch/land_share.rs` | madde |
| MULK-02 | [Toplu Yapılarda Kat Mülkiyeti ve Kat İrtifakı Tesisine Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12365&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12365) | 16.8.2008/26969 | görülmedi | tapu / Mim | 5–8 toplu yapı ve kat mülkiyeti belgeleri | beyan/belge | yok | madde |
| MULK-03 | [Tapu Sicili Tüzüğü](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20135150&MevzuatTur=2&MevzuatTertip=5) | Tüzük (no 20135150) | 17.8.2013/28738 | görülmedi | tapu | tapu kütüğü | beyan/belge | yok | kimlik |
| MULK-04 | [Tapu Planları Tüzüğü](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=200814001&MevzuatTur=2&MevzuatTertip=5) | Tüzük (no 200814001) | 27.8.2008/26980 | görülmedi | tapu / Har | tapu planı | beyan/belge | yok | kimlik |
| MULK-05 | [Tapu Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2644&MevzuatTur=1&MevzuatTertip=3) | Kanun 2644 | 29.12.1934/2892 | 7579 s. K. (22.5.2026/33261) | tapu | resmî senet, yabancıya satış | beyan/belge | yok | kimlik |
| MULK-06 | [Kadastro Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3402&MevzuatTur=1&MevzuatTertip=5) | Kanun 3402 | 9.7.1987/19512 | 7579 s. K. (22.5.2026/33261) | tapu / Har | kadastro | beyan/belge | yok | kimlik |
| MULK-07 | [Türk Medeni Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4721&MevzuatTur=1&MevzuatTertip=5) | Kanun 4721 | 8.12.2001/24607 | 7589 s. K. (31.7.2026/33326) | ruhsat, tapu | mülkiyet, komşu hakkı, irtifak (madde no ayrıca bakılmalı) | beyan/belge, yorum | yok | kimlik |
| MULK-08 | [Tapu Planlarında Yanılma Sınırının Belirlenmesi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39739&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39739) | 27.9.2022/31966 | görülmedi | tapu / Har | 7, 8 yanılma sınırı | ölçüyle | yok | madde |
| MULK-09 | [Tescile Konu Olan Harita ve Planlar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4735&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4735) | 6.8.1973/14617 | görülmedi | tapu / Har | tescile konu harita | ölçüyle, beyan/belge | yok | kimlik |
| MULK-10 | [Lisanslı Harita Kadastro Mühendisleri ve Büroları Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5368&MevzuatTur=1&MevzuatTertip=5) | Kanun 5368 | 29.6.2005/25860 | belirlenemedi | ruhsat, tapu / Har | lisanslı büro | beyan/belge | yok | kimlik |
| MULK-11 | [Lisanslı Harita Kadastro Mühendisleri ve Büroları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39015&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39015) | 25.9.2021/31609 | görülmedi | ruhsat, tapu / Har | lisanslı büro | beyan/belge | yok | kimlik |
| MULK-12 | [Kooperatifler Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=1163&MevzuatTur=1&MevzuatTertip=5) | Kanun 1163 | 10.5.1969/13195 | 7579 s. K. (22.5.2026/33261) | tapu | yapı kooperatifi | beyan/belge | yok | kimlik |
| MULK-13 | [Sağlık Bakanlığınca Kamu Özel İş Birliği Modeli ile Tesis Yaptırılması, Yenilenmesi ve Hizmet Alınması ile Bazı Kanun ve Kanun Hükmünde Kararnamelerde Değişiklik Yapılması Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6428&MevzuatTur=1&MevzuatTertip=5) | Kanun 6428 | 9.3.2013/28582 | 7186 s. K. (kabul 17.7.2019) | avan, ruhsat | kamu-özel iş birliği (sağlık) | beyan/belge | yok | kimlik |
| MULK-14 | [Bazı Yatırım ve Hizmetlerin Yap-İşlet-Devret Modeli Çerçevesinde Yaptırılması Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3996&MevzuatTur=1&MevzuatTertip=5) | Kanun 3996 | 13.6.1994/21959 | belirlenemedi | avan, ruhsat | yap-işlet-devret | beyan/belge | yok | kimlik |
| MULK-15 | [Emlak Vergisi Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=1319&MevzuatTur=1&MevzuatTertip=5) | Kanun 1319 | 11.8.1970/13576 | 7566 s. K. (kabul 4.12.2025) | iskân, tapu / Mim | 2, 4, 5, 8, 23, 33 (bildirim, yüzölçümü) | modelden bilgi ister, beyan/belge | yok | madde |
| MULK-16 | [Belediye Gelirleri Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2464&MevzuatTur=1&MevzuatTertip=5) | Kanun 2464 | 29.5.1981/17354 | 7587 s. K. (kabul 24.6.2026) | ruhsat, iskân | Ek 1–5 bina inşaat harcı; 84 harçlar | modelden bilgi ister, beyan/belge | yok | madde |
| MULK-17 | [2464 Sayılı Belediye Gelirleri Kanununun Çeşitli Harçlarla İlgili Hükümlerinin Uygulanmasına İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4675&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4675) | 21.8.1981/17435 | 23.5.2019/30782 | ruhsat | bina inşaat harcı | beyan/belge | yok | kimlik |
| MULK-18 | [2464 Sayılı Belediye Gelirleri Kanununun Harcamalara Katılma Payları ile İlgili Hükümlerinin Uygulanmasına İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4676&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4676) | 21.8.1981/17435 | 14.4.2021/31454 | ruhsat | harcamalara katılma payı | beyan/belge | yok | kimlik |
| MULK-19 | [Harçlar Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=492&MevzuatTur=1&MevzuatTertip=5) | Kanun 492 | 17.7.1964/11756 | belirlenemedi | tapu | tapu harcı | beyan/belge | yok | kimlik |
| MULK-20 | [Vaziyet planı tanzimi](https://mevzuat.csb.gov.tr/) | Genelge 2013/30 (ÇŞİDB) | 1.8.2013 | — | ruhsat, tapu / Mim | 1/200; içerik listesi, kamu binaları | modelden bilgi ister, beyan/belge | yok | madde |
| MULK-21 | [Adres ve numaralama](https://mevzuat.csb.gov.tr/) | Genelge 2023/7 (ÇŞİDB) | 2023 | — | iskân | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| MULK-22 | Üç boyutlu kadastro ve kat mülkiyeti projesi teslimi (TKGM genelgeleri) | TKGM; erişilemedi | — | — | tapu / Mim, Har | — | — | yok | doğrulanmadı |
| MULK-23 | [Ön ödemeli konut](https://mevzuat.csb.gov.tr/) | Genelge 2015/05 (ÇŞİDB) | 2015 | — | tapu | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| MULK-24 | [Tapulama ve Kadastro Paftalarının Yenilenmesi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2859&MevzuatTur=1&MevzuatTertip=5) | Kanun 2859 | 25.6.1983/18088 | belirlenemedi | tapu / Har | kadastro paftalarının yenilenmesi | beyan/belge | yok | kimlik |

<a id="madde-kmk"></a>
### Madde listesi: Kat Mülkiyeti Kanunu (634)

| Madde | Konu | Ne denetlenir | KentOS |
|---|---|---|---|
| 1, 2 | Bağımsız bölüm, eklenti tanımı | bölüm tek başına kullanılabilir mi | yok |
| 3 | Arsa payı | değerle orantı; toplam payda korunur | kısmen: arsa payı çizelgesi |
| 4 | Ortak yer | temel, taşıyıcı, merdiven, asansör, sığınak ortak yazılmış mı | yok |
| 6 | Eklenti | kömürlük, garaj, depo hangi bölümün | yok |
| 10–12 | Kuruluş ve belgeler | mimari proje, vaziyet planı, liste | yok |
| 14 | Kat irtifakı | ruhsatlı proje | yok |
| 19, 42–45 | Değişiklik, ek kat | malik onayı | yok |
| 24 | Yasak kullanımlar | meskende hastane, klinik | yok |
| 28, 35, 37 | Yönetim planı, giderler | belge | yok |
| 57–65 | Devre mülk hakkı | mesken olarak kullanılabilen bölüm | yok |
| 66–74 | Toplu yapı; 68 vaziyet planı | parseller, ortak tesis, blok konumu | yok |

## 12. Kullanıma özel kurallar

### Genel, konut, ticaret, çalışma

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-01 | [İşyeri Açma ve Çalışma Ruhsatlarına Dair Kanun Hükmünde Kararnamenin Değiştirilerek Kabulüne Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3572&MevzuatTur=1&MevzuatTertip=5) | Kanun 3572 | 17.6.1989/20198 | 7464 s. K. (2.11.2023/32357) | iskân, işletme / Mim | 5, 6 | beyan/belge | yok | madde |
| KULLANIM-02 | [İşyeri Açma ve Çalışma Ruhsatlarına İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20059207&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (BKK 2005/9207) | 10.8.2005/25902 | 10.12.2026/33456 | ruhsat, iskân, işletme / Mim | 5, 12, 22, 32; Ek-1 kullanım başına alan ve bölüm (ör. halı yıkama en az 250 m²) | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-03 | [Polis Vazife ve Salahiyet Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2559&MevzuatTur=1&MevzuatTertip=3) | Kanun 2559 | 14.7.1934/2751 | 7072 s. K. (8.3.2018/30354 M) | işletme | umuma açık yer izni | beyan/belge | yok | kimlik |
| KULLANIM-04 | [Umuma Açık Yerler ve İçkili Yerler ile Resmî veya Özel Öğretim Kurumları Arasındaki Uzaklıkların Belirlenmesine Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4797&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4797) | 3.4.2004/25422 | görülmedi | işletme / Mim | 5–7, 10 okula kapıdan kapıya 100 m | ölçüyle | yok | madde |
| KULLANIM-05 | [Perakende Ticaretin Düzenlenmesi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6585&MevzuatTur=1&MevzuatTertip=5) | Kanun 6585 | 29.1.2015/29251 | 7511 s. K. (kabul 23.5.2024) | avan, ruhsat / Mim | 3, 5, 18 AVM ve perakende | beyan/belge | yok | madde |
| KULLANIM-06 | [Alışveriş Merkezleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=21431&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 21431) | 26.2.2016/29636 | 8.5.2025/32894 | avan, ruhsat / Mim | 4 (en az 5 000 m² satış alanı), 5, 6, 7, 9 bebek bakım odası (en az 10 m²), 10 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-07 | [Perakende Ticarette Uygulanacak İlke ve Kurallar Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=22722&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 22722) | 6.8.2016/29793 | 15.10.2026/33401 | işletme | perakende | beyan/belge | yok | kimlik |
| KULLANIM-08 | [Sebze ve Meyveler ile Yeterli Arz ve Talep Derinliği Bulunan Diğer Malların Ticaretinin Düzenlenmesi Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5957&MevzuatTur=1&MevzuatTertip=5) | Kanun 5957 | 26.3.2010/27533 | 7511 s. K. (kabul 23.5.2024) | plan, avan / Mim | 3 hal yeri | beyan/belge | yok | madde |
| KULLANIM-09 | [Pazar Yerleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16358&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 16358) | 12.7.2012/28351 | 19.7.2024/32606 | avan, ruhsat / Mim | 6, 8 pazar yeri birimleri | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-10 | [Kamu Konutları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=848345&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (BKK 84/8345) | 23.9.1984/18524 | 9.12.2026 | avan / Mim | kamu konutları; 23, 26 (120 m²) | ölçüyle | yok | madde |
| KULLANIM-11 | [Toplu Konut İdaresi Başkanlığı Sosyal Konutların Süreli Tahsisi ve Yönetimi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=47398&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 47398) | 4.12.2026/33450 | görülmedi | avan | sosyal konut | beyan/belge | yok | kimlik |
| KULLANIM-12 | [Konutların Turizm Amaçlı Kiralanması Faaliyetlerinin Düzenlenmesine İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40522&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40522) | 28.12.2023/32413 | 27.10.2026/33413 | işletme / Mim | 9 | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-13 | [Konutların Turizm Amaçlı Kiralanmasına ve Bazı Kanunlarda Değişiklik Yapılmasına Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7464&MevzuatTur=1&MevzuatTertip=5) | Kanun 7464 | 2.11.2023/32357 | belirlenemedi | işletme | turizm amaçlı kiralama | beyan/belge | yok | kimlik |
| KULLANIM-14 | [İşyeri Bina ve Eklentilerinde Alınacak Sağlık ve Güvenlik Önlemlerine İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18592&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18592) | 17.7.2013/28710 | görülmedi | ruhsat, iskân / Mim, Mak | 5, Ek-1 iş yeri bina ve eklentileri | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-15 | [Gebe veya Emziren Kadınların Çalıştırılma Şartlarıyla Emzirme Odaları ve Çocuk Bakım Yurtlarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18728&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18728) | 16.8.2013/28737 | 7.9.2019/30881 | ruhsat, işletme / Mim | 13 emzirme odası ve yurt (100–150 ve üstü kadın çalışan), Ek-4 | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-16 | [Karma kullanım alanları](https://mevzuat.csb.gov.tr/) | Genelge 2014/18 (ÇŞİDB) | 25.7.2014 | — | plan, ruhsat / Mim | konut yalnız plan izin verirse; donatı | beyan/belge | yok | madde |
| KULLANIM-17 | [Kamu binaları standartları (CB genelgesi)](https://mevzuat.csb.gov.tr/) | Genelge (CB) | 12.9.2018/30533 | — | avan / Mim | ofis ve alan ölçüleri rehberde | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-18 | [Kamu yapıları](https://mevzuat.csb.gov.tr/) | Genelge 2019/15 (ÇŞİDB) | 2019 | — | avan / Mim | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| KULLANIM-19 | TS 8357 — Umumi tuvaletler: sınıflandırma ve kurallar | Standart | — | bakılmadı | ruhsat / Mim | atıf: tebliğ 5.6.2018/30442 | ölçüyle, modelden bilgi ister | yok | kimlik |
| KULLANIM-20 | TS 13811 ve iş yeri standartları (lokanta, kuaför, oto yıkama, garaj…) — Kullanıma göre iş yeri kuralları | Standart | — | bakılmadı | ruhsat, işletme / Mim | atıf: numaraları doğrulanmadı; açılacak iş yeri türüne göre tek tek aranmalı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |

### Eğitim ve barınma

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-21 | [İlköğretim ve Eğitim Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=222&MevzuatTur=1&MevzuatTertip=4) | Kanun 222 | 12.1.1961/10705 | belirlenemedi | avan | okul yeri ve yapımı | beyan/belge | yok | kimlik |
| KULLANIM-22 | [Millî Eğitim Bakanlığı Okul Öncesi Eğitim ve İlköğretim Kurumları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19942&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 19942) | 26.7.2014/29072 | 28.7.2026/33323 | avan, ruhsat / Mim | 81, 84, 89–91 | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-23 | [Millî Eğitim Bakanlığı Ortaöğretim Kurumları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18812&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18812) | 7.9.2013/28758 | 3.7.2026/33299 | avan, ruhsat / Mim | 95, 99, 101–103 | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-24 | [Özel Öğretim Kurumları Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5580&MevzuatTur=1&MevzuatTertip=5) | Kanun 5580 | 14.2.2007/26434 | 7590 s. K. (kabul 24.7.2026) | avan | özel öğretim | beyan/belge | yok | kimlik |
| KULLANIM-25 | [Millî Eğitim Bakanlığı Özel Öğretim Kurumları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15970&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15970) | 20.3.2012/28239 | 5.9.2025/33008 | avan, ruhsat / Mim | 11 (okul öncesinde öğrenci başına en az 1,5 m² bahçe), 19 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-26 | [Özel Kreş ve Gündüz Bakımevlerinin Kuruluş ve İşleyiş Esasları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20718&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 20718) | 30.4.2015/29342 | 27.12.2025/33120 | avan, ruhsat / Mim | 11, 15 bina ve yeri, 16 kapasite, 17 bina özellikleri, 19 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-27 | [Kamu Kurum ve Kuruluşlarınca 2828 Sayılı Sosyal Hizmetler Kanununa Göre Açılacak Kreş ve Gündüz Bakımevleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46190&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46190) | 27.6.2026/33293 | görülmedi | avan, ruhsat / Mim | madde madde bakılmadı | ölçüyle, modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-28 | [Yükseköğrenim Özel Barınma Hizmetleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39707&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39707) | 9.9.2022/31948 | 7.8.2026/33333 | avan, ruhsat / Mim | 6–8, 22; bina standardı Bakanlıkça ayrıca yayımlanır | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-29 | [Ortaokul ve Ortaöğretim Kurumları Özel Barınma Hizmetleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34847&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34847) | 11.9.2020/31241 | görülmedi | avan, ruhsat / Mim | 10, 14, 16 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-30 | [Gençlik ve Spor Bakanlığı Yurt Hizmetleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=38510&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 38510) | 9.4.2021/31449 | 10.11.2026/33426 | avan / Mim | 6 | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-31 | [Millî Eğitim Bakanlığı Okul Kütüphaneleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=41070&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 41070) | 23.11.2024/32731 | görülmedi | avan / Mim | okul kütüphanesi | modelden bilgi ister | yok | kimlik |
| KULLANIM-32 | [Çocuk Trafik Eğitim Parkları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4801&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4801) | 24.10.1998/23503 | görülmedi | avan / Pey | 11 trafik eğitim parkı | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-33 | [Sağlık ve eğitim yapılarında emsal](https://mevzuat.csb.gov.tr/) | Genelge 2015/09 (ÇŞİDB) | 28.10.2015 | — | plan, ruhsat / Mim | emsal hesabı | ölçüyle | yok | madde |
| KULLANIM-34 | MEB eğitim yapıları asgari tasarım standartları kılavuzu | MEB; güncel sürümüne erişilmedi | — | — | avan, ruhsat / Mim | — | — | yok | doğrulanmadı |

### Sağlık

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-35 | [Sağlık Hizmetleri Temel Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3359&MevzuatTur=1&MevzuatTertip=5) | Kanun 3359 | 15.5.1987/19461 | 7557 s. K. (24.7.2025/32965) | avan | sağlık hizmeti planlaması | beyan/belge | yok | kimlik |
| KULLANIM-36 | [Hususi Hastaneler Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2219&MevzuatTur=1&MevzuatTertip=3) | Kanun 2219 | 5.6.1933/2419 | 6514 s. K. (kabul 2.1.2014) | avan | özel hastane | beyan/belge | yok | kimlik |
| KULLANIM-37 | [Özel Hastaneler Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=41265&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 41265) | 30.1.2025/32798 | 29.8.2026/33355 | avan, ruhsat / Mim, Mak | 6, 8–10, 27; Ek-5 asgari ölçüler (%5 sapma payı) | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-38 | [Kamu Sağlık Tesisleri Ruhsatlandırma Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=33805&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 33805) | 20.9.2019/30894 | 2.4.2024/32508 | avan, ruhsat / Mim | 5–8, 11, 15 | beyan/belge | yok | madde |
| KULLANIM-39 | [Yataklı Tedavi Kurumları İşletme Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=85319&MevzuatTur=3&MevzuatTertip=5) | Yönetmelik (BKK, no 85319) | 13.1.1983/17927 M | 24.12.2026/33470 | avan, işletme / Mim | yataklı kurum işletmesi; madde madde bakılmadı | beyan/belge | yok | kimlik |
| KULLANIM-40 | [Ayakta Teşhis ve Tedavi Yapılan Özel Sağlık Kuruluşları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=42369&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 42369) | 19.4.2025/32875 | görülmedi | avan, ruhsat / Mim | 6 bina ve birimler, 8, 9 ön izin, 21 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-41 | [Ağız ve Diş Sağlığı Hizmeti Sunulan Özel Sağlık Kuruluşları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39749&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39749) | 6.10.2022/31975 | 15.12.2024/32753 | avan, ruhsat / Mim | 6 bina durumu, 7 fizikî standart, 8 muayenehane (en az 12 m²), 10, 11 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-42 | [Diyaliz Merkezleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46381&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46381) | 13.11.2026/33429 | görülmedi | avan, ruhsat / Mim, Mak | 8, 9 diyaliz | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-43 | [Tıbbi Laboratuvar Hizmetleri ve İleri Teknoloji Tıbbi Laboratuvar Uygulamaları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=42668&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 42668) | 24.10.2025/33057 | görülmedi | avan, ruhsat / Mim | 10 tıbbi laboratuvar | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-44 | [Konaklamalı Fizik Tedavi ve Rehabilitasyon Merkezleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24589&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24589) | 15.5.2018/30422 | görülmedi | avan, ruhsat / Mim | 5 | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-45 | [Kaplıcalar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=8056&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 8056) | 24.7.2001/24472 | 14.11.2012/28467 | avan, ruhsat / Mim | 11, 12, 19, 21 kaplıca | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-46 | [Hiperbarik Oksijen Tedavisi Uygulanan Özel Sağlık Kuruluşları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4809&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4809) | 1.8.2001/24480 | 3.4.2012/28253 | avan / Mim | 14, 16, 23 bölümler | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-47 | [Yataklı Sağlık Tesislerinde Acil Servis Hizmetlerinin Uygulama Usul ve Esasları Hakkında Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39719&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 39719) | 13.9.2022/31952 | 11.10.2024/32689 | avan / Mim | 7 fizikî yapı | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-48 | [Aile Hekimliği Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=17051&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 17051) | 25.1.2013/28539 | 9.4.2026/33219 | avan, ruhsat / Mim | 23 (bir hekim 60 m², her ek hekim 20 m²), 24 | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-49 | [Eczacılar ve Eczaneler Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6197&MevzuatTur=1&MevzuatTertip=3) | Kanun 6197 | 24.12.1953/8591 | 7557 s. K. (24.7.2025/32965) | avan | eczane | beyan/belge | yok | kimlik |
| KULLANIM-50 | [Eczacılar ve Eczaneler Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19569&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 19569) | 12.4.2014/28970 | 18.8.2023/32283 | iskân, işletme / Mim | 20 (en az 35 m²; bazı eczanelerde 20 m²) | ölçüyle | yok | madde |
| KULLANIM-51 | [Optisyenlik Müesseseleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19311&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 19311) | 18.1.2014/28886 | 18.8.2023/32283 | işletme / Mim | 10, 11 optisyenlik | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-52 | [Radyasyon Tesislerine ve Radyasyon Uygulamalarına İlişkin Yetkilendirmeler Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40383&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40383) | 28.10.2023/32353 | görülmedi | ruhsat / Mim, Mak | radyasyon tesisi yetkisi | beyan/belge | yok | kimlik |
| KULLANIM-53 | [Radyasyon Güvenliği Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5272&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 5272) | 24.3.2000/23999 | 28.10.2023/32353 | ruhsat / Mim | zırhlama, oda; madde madde bakılmadı | ölçüyle, beyan/belge | yok | kimlik |
| KULLANIM-54 | [İyonlaştırıcı Radyasyon ve Radyonüklit Kullanılarak Sunulan Sağlık Hizmetleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7077&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (CB Kararı 7077) | 13.4.2023/32162 | görülmedi | ruhsat / Mim | 5 bina durumu ve fizikî şart | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-55 | [Yüksek Güvenlikli Adli Psikiyatri Merkezleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=44942&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 44942) | 23.1.2026/33146 | görülmedi | avan / Mim | 6 fizikî standart | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-56 | [Özel Sağlık Tesislerinin Denetimi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40421&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40421) | 17.11.2023/32372 | görülmedi | işletme | denetim | beyan/belge | yok | kimlik |
| KULLANIM-57 | [Hastane Afet ve Acil Durum Planları (HAP) Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=34368&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 34368) | 18.3.2020/31072 | görülmedi | işletme / Mim | hastane afet planı | beyan/belge | yok | kimlik |
| KULLANIM-58 | [Hayvanları Koruma Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5199&MevzuatTur=1&MevzuatTertip=5) | Kanun 5199 | 1.7.2004/25509 | 7527 s. K. (kabul 30.7.2024) | avan | hayvan bakımevi | beyan/belge | yok | kimlik |
| KULLANIM-59 | [Hayvan Hastaneleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15625&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15625) | 21.12.2011/28149 | 8.7.2019/30825 | avan, ruhsat / Mim | 7, 8 bölümler | modelden bilgi ister | yok | madde |
| KULLANIM-60 | [Veteriner Hekim Muayenehane ve Poliklinik Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15393&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15393) | 15.10.2011/28085 | 8.3.2023/32126 | avan, ruhsat / Mim | 7 muayenehane, 10 poliklinik: bölüm ve asgari şart | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-61 | [Hayvan Sağlığı Kabini Açılış, Çalışma ve Denetlenme Usul ve Esaslarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11172&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 11172) | 8.3.2007/26456 | 3.4.2012/28253 | avan / Mim | 6 | ölçüyle, modelden bilgi ister | yok | madde |

### Sosyal hizmet

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-62 | [Sosyal Hizmetler Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2828&MevzuatTur=1&MevzuatTertip=5) | Kanun 2828 | 27.5.1983/18059 | 7578 s. K. (1.5.2026/33240) | avan | sosyal hizmet kuruluşu | beyan/belge | yok | kimlik |
| KULLANIM-63 | [Huzurevleri ile Huzurevi Yaşlı Bakım ve Rehabilitasyon Merkezleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=45129&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 45129) | 6.5.2026/33245 | görülmedi | avan, ruhsat / Mim | 5 (TS 9111 zorunlu), 6, 7, 10, 12, 16, 17 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-64 | [Özel Huzurevleri ile Huzurevi Yaşlı Bakım Merkezleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12317&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12317) | 7.8.2008/26960 | 18.6.2021/31515 | avan, ruhsat / Mim | 21–24 | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-65 | [Yaşlı Hizmet Merkezlerinde Sunulacak Gündüzlü Bakım ile Evde Bakım Hizmetleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12318&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12318) | 7.8.2008/26960 | 18.6.2021/31515 | avan, ruhsat / Mim | 22–24 | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-66 | [Engelli Bireylere Yönelik Özel Bakım Merkezleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46324&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46324) | 7.10.2026/33393 | görülmedi | avan, ruhsat / Mim | 15, 16, 22, 24 (blok başına en çok 100 kişi), 25, 52; Ek-4 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-67 | [Özel Mesleki Rehabilitasyon Merkezleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10243&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10243) | 2.5.2006/26156 | 31.7.2009/27305 | avan / Mim | 9, 10 | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-68 | [Çocuk Koruma Hizmetleri Planlama ve Çocuk Bakım Kuruluşlarının Çalışma Usul ve Esasları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39704&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39704) | 6.9.2022/31945 | 19.12.2023/32404 | avan / Mim | 8, 11 | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-69 | [Kadın Konukevlerinin Açılması ve İşletilmesi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=17002&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 17002) | 5.1.2013/28519 | 28.2.2026/33182 | avan / Mim | 8 | modelden bilgi ister, beyan/belge | yok | madde |

### Turizm, yeme içme, eğlence, spor

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-70 | [Turizm Tesislerinin Niteliklerine İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=1134&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (CB Kararı 1134) | 1.6.2019/30791 | 31.8.2026/33356 | avan, ruhsat / Mim | 18, 22, 26–31, 34, 35, 42; sınıfa göre oda, banyo, ortak alan | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-71 | [Turizm Tesislerinin Niteliklerine İlişkin Yönetmeliğin Uygulanmasına Dair Tebliğ (Tebliğ No: 2019/1)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=33994&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 33994) | 27.11.2019/30961 | 16.6.2026/33282 | avan, ruhsat / Mim | sınıflandırma formları | ölçüyle, modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-72 | [Veteriner Hizmetleri, Bitki Sağlığı, Gıda ve Yem Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5996&MevzuatTur=1&MevzuatTertip=5) | Kanun 5996 | 13.6.2010/27610 | 7584 s. K. (kabul 11.6.2026) | avan | gıda işletmesi | beyan/belge | yok | kimlik |
| KULLANIM-73 | [Gıda Hijyeni Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15592&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15592) | 17.12.2011/28145 | görülmedi | avan, işletme / Mim | gıda işletmesinin yerleşimi; madde madde bakılmadı | modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-74 | [Gıda İşletmelerinin Kayıt ve Onay İşlemlerine Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15594&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15594) | 17.12.2011/28145 | 2.4.2020/31087 | işletme | resmî kontrol | beyan/belge | yok | kimlik |
| KULLANIM-75 | [Hayvansal Gıdalar İçin Özel Hijyen Kuralları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15664&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15664) | 27.12.2011/28155 | 31.12.2023/32416 | avan, işletme / Mim | hayvansal gıda; madde madde bakılmadı | ölçüyle, modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-76 | [Küçük Kapasiteli Kesimhanelerin Genel ve Özel Hijyen Kurallarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24437&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24437) | 3.3.2018/30349 | görülmedi | avan / Mim | 15 küçük kesimhane | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-77 | [Okul Kantinlerine Dair Özel Hijyen Kuralları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=17096&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 17096) | 5.2.2013/28550 | görülmedi | işletme | okul kantini | modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-78 | [Tütün Ürünlerinin Zararlarının Önlenmesi ve Kontrolü Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4207&MevzuatTur=1&MevzuatTertip=5) | Kanun 4207 | 26.11.1996/22829 | 7151 s. K. (kabul 15.11.2018) | ruhsat, işletme / Mim | tütün içilmeyen alan | modelden bilgi ister | yok | kimlik |
| KULLANIM-79 | [Özel Beden Eğitimi ve Spor Tesisleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4191&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 4191) | 15.10.1999/23847 | 3.4.2012/28253 | avan, işletme / Mim | spor salonu ölçü ve bölümleri; madde madde bakılmadı | ölçüyle, modelden bilgi ister | yok | kimlik |
| KULLANIM-80 | [Yüzme Havuzlarının Tabi Olacağı Sağlık Esasları Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=14777&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 14777) | 6.3.2011/27866 | 15.12.2011/28143 | avan, ruhsat / Mim, Mak | 9 (çocuk havuzu en çok 50 cm), 10 fizikî mekân | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-81 | [Evlendirme Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=859747&MevzuatTur=3&MevzuatTertip=5) | Yönetmelik (BKK 85/9747) | 7.11.1985/18921 | görülmedi | avan | nikâh salonu | modelden bilgi ister | yok | kimlik |
| KULLANIM-82 | [Sivil Savunma Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=7126&MevzuatTur=1&MevzuatTertip=3) | Kanun 7126 | 13.6.1958/9931 | 5728 s. K. (kabul 23.1.2008) | ruhsat / Mim | 15 sivil savunma ve sığınak planı | beyan/belge | yok | madde |
| KULLANIM-83 | [Özel Güvenlik Hizmetlerine Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5188&MevzuatTur=1&MevzuatTertip=5) | Kanun 5188 | 26.6.2004/25504 | 7072 s. K. (8.3.2018/30354 M) | işletme | özel güvenlik | beyan/belge | yok | kimlik |

### Kültür, ibadet, mezarlık

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-84 | [Halk Kütüphaneleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15780&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15780) | 11.1.2012/28170 | görülmedi | avan / Mim | 11 kütüphane binası | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-85 | [Özel Müzeler ve Denetimleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=15817&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 15817) | 22.1.1984/18289 | 28.6.2015/29400 | avan / Mim | özel müze | modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-86 | [Vakıflar Genel Müdürlüğü Müzeler Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11076&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 11076) | 6.2.2007/26426 | 2.3.2013/28575 | avan / Mim | vakıf müzesi | modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-87 | [Kur’an Kursları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=45002&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 45002) | 31.1.2026/33154 | görülmedi | avan / Mim | 36 Kur'an kursu binası | modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-88 | [Kur’an Eğitim Merkezleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40765&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40765) | 20.4.2024/32523 | görülmedi | avan / Mim | Kur'an eğitim merkezi | modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-89 | [Camilerin Bakım Onarım Temizlik ve Çevre Tanzimi Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=9078&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 9078) | 24.5.1985/18763 | görülmedi | işletme / Mim | cami bakımı ve çevresi | beyan/belge | yok | kimlik |
| KULLANIM-90 | [Mezarlıkların Korunması Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=3998&MevzuatTur=1&MevzuatTertip=5) | Kanun 3998 | 13.6.1994/21959 | belirlenemedi | avan | mezarlıkların korunması | beyan/belge | yok | kimlik |
| KULLANIM-91 | [Mezarlık Yerlerinin İnşaası ile Cenaze Nakil ve Defin İşlemleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=13730&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 13730) | 19.1.2010/27467 | 23.5.2019/30782 | plan, avan / Mim, Pey | 7 su kaynağına 150 m (kil) / 250 m (kum), 9, 12 | ölçüyle, modelden bilgi ister, beyan/belge | yok | madde |
| KULLANIM-92 | [Umumi Hıfzıssıhha Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=1593&MevzuatTur=1&MevzuatTertip=3) | Kanun 1593 | 6.5.1930/1489 | 6745 s. K. (7.9.2016/29824) | ruhsat | 250, 251 konut ve umumi bina ruhsatında sağlık şartı | beyan/belge | yok | madde |

### Sanayi, enerji, tehlikeli madde, ulaşım

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-93 | [Petrol Piyasası Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5015&MevzuatTur=1&MevzuatTertip=5) | Kanun 5015 | 20.12.2003/25322 | 7587 s. K. (kabul 24.6.2026) | ruhsat | akaryakıt | beyan/belge | yok | kimlik |
| KULLANIM-94 | [Sıvılaştırılmış Petrol Gazları (LPG) Piyasası Kanunu ve Elektrik Piyasası Kanununda Değişiklik Yapılmasına Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5307&MevzuatTur=1&MevzuatTertip=5) | Kanun 5307 | 13.3.2005/27754 | 7555 s. K. (kabul 20.7.2025) | ruhsat | LPG | beyan/belge | yok | kimlik |
| KULLANIM-95 | [Petrol Piyasasında Uygulanacak Teknik Kriterler Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5721&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 5721) | 10.9.2004/25579 | 5.4.2024/32511 | ruhsat / Mak | petrol piyasası teknik ölçütleri | beyan/belge | yok | kimlik |
| KULLANIM-96 | [Sıvılaştırılmış Petrol Gazları (LPG) - İkmal İstasyonu – Karayolu Taşıtları İçin - Emniyet Kuralları ile İlgili Tebliğ (TS 11939) (Tebliğ No: MSG-MS-2013/44)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19170&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 19170) | 26.12.2013/28863 | görülmedi | avan, ruhsat / Mim, Mak | LPG ikmal istasyonu; TS 11939 (değişiklik tebliği 22.12.2014/29213) | ölçüyle, modelden bilgi ister | yok | kimlik |
| KULLANIM-97 | [Akaryakıt İstasyonları-Emniyet Gerekleri ile İlgili Tebliğ (TS 12820) (Tebliğ No: MSG-MS-2012/17)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16356&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 16356) | 11.7.2012/28350 | görülmedi | avan, ruhsat / Mim, Mak | akaryakıt istasyonu; TS 12820 | ölçüyle, modelden bilgi ister | yok | kimlik |
| KULLANIM-98 | [TS 1449 LPG Doldurma ve Boşaltma Kuralları – Emniyet Gerekleri Standardı ile İlgili Tebliğ (Tebliğ No: MSG-MS-2016/10)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=22935&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 22935) | 15.10.2016/29858 | görülmedi | ruhsat / Mak | LPG doldurma ve boşaltma; TS 1449 | ölçüyle | yok | kimlik |
| KULLANIM-99 | [TS 11827 İşyerleri-Yangın Söndürme Cihazlarına Bakım ve Dolum Hizmeti Veren Yerler İçin Kurallar Standardı ile İlgili Tebliğ (Tebliğ No: MSG - MS – 2018/ 7)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24476&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 24476) | 23.3.2018/30369 | görülmedi | işletme | söndürme cihazı bakım yeri; TS 11827 | modelden bilgi ister | yok | kimlik |
| KULLANIM-100 | [Büyük Endüstriyel Kazaların Önlenmesi ve Etkilerinin Azaltılması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=31298&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 31298) | 2.3.2019/30702 | görülmedi | plan, avan | büyük endüstriyel kaza; güvenlik uzaklığı | beyan/belge | yok | kimlik |
| KULLANIM-101 | [Tekel Dışı Bırakılan Patlayıcı Maddelerle Av Malzemesi ve Benzerlerinin Üretimi, İthali, Taşınması, Saklanması, Depolanması, Satışı, Kullanılması, Yok Edilmesi, Denetlenmesi Usul ve Esaslarına İlişkin Tüzük](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=8712028&MevzuatTur=2&MevzuatTertip=5) | Tüzük (no 8712028) | 29.9.1987/19589 | görülmedi | plan, ruhsat / Mim | 10 iş yeri binası tek katlı, 99 depo türleri, 102 depo özellikleri; ek sütre ve uzaklık | ölçüyle, beyan/belge | yok | madde |
| KULLANIM-102 | [Tehlikeli Maddelerin Karayoluyla Taşınması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39586&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39586) | 18.6.2022/31870 | 17.10.2026/33403 | ruhsat | tehlikeli madde taşıma | beyan/belge | yok | kimlik |
| KULLANIM-103 | [Hava Kalitesinin Korunması Amacıyla Katı Yakıtların Kontrolü Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46290&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46290) | 16.9.2026/33372 | görülmedi | ruhsat, işletme | katı yakıt | beyan/belge | yok | kimlik |
| KULLANIM-104 | [Muhtemel Patlayıcı Ortamda Kullanılan Teçhizat ve Koruyucu Sistemler ile İlgili Yönetmelik (2014/34/AB)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=22622&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 22622) | 30.6.2016/29758 | 27.6.2020/31168 | ruhsat / Elk, Mak | patlayıcı ortam donanımı | beyan/belge | yok | kimlik |
| KULLANIM-105 | [Nükleer Tesislerde Yangın Güvenliği Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40173&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40173) | 5.5.2023/32181 | görülmedi | ruhsat | nükleer tesiste yangın | beyan/belge | yok | kimlik |
| KULLANIM-106 | [Araç Muayene İstasyonlarının Açılması, İşletilmesi ve Araç Muayenesi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=36213&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 36213) | 6.1.2021/31356 | 9.10.2026/33395 | avan, ruhsat / Mim | araç muayene istasyonu | ölçüyle, modelden bilgi ister | yok | kimlik |
| KULLANIM-107 | [Karayolu Taşıma Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4925&MevzuatTur=1&MevzuatTertip=5) | Kanun 4925 | 19.7.2003/25173 | belirlenemedi | avan | karayolu taşımacılığı | beyan/belge | yok | kimlik |
| KULLANIM-108 | [Karayolu Taşıma Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24299&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24299) | 8.1.2018/30295 | 16.5.2026/33255 | avan, ruhsat / Mim | terminal, acente; madde madde bakılmadı | ölçüyle, modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-109 | [Sivil Hava Ulaşımına Açık Havaalanlarında Yer Alan Terminaller ile Sıhhi İşyerleri İçin İşyeri Açma ve Çalışma Ruhsatlarına İlişkin Yönetmelik (SHY-33B)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24438&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24438) | 3.3.2018/30349 | 10.9.2025/33013 | ruhsat | 11, 12 havaalanı terminali iş yerleri | beyan/belge | yok | madde |
| KULLANIM-110 | [Sivil Hava Ulaşımına Açık Havaalanlarında Yer Alan Gayrisıhhi İşyerleri İçin İşyeri Açma ve Çalışma Ruhsatlarına İlişkin Yönetmelik (SHY-33A)](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=12070&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 12070) | 5.4.2008/26838 | 17.2.2026/33171 | ruhsat | havaalanında gayrisıhhî iş yeri | beyan/belge | yok | kimlik |
| KULLANIM-111 | TS 13909, TS 12820, TS 11939 — Oto servis; akaryakıt ve LPG istasyonu | Standart | — | bakılmadı | avan, ruhsat / Mim, Mak | atıf: tebliğler (TS 13909'un adı doğrulanmadı) | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |

### Hayvancılık ve tarım yapısı

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-112 | [Hayvancılık İşletmelerinin Sınıflandırılmasına İlişkin Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=46335&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 46335) | 14.10.2026/33400 | görülmedi | avan, ruhsat / Mim | 7 (D sınıfı asgari şartları) | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-113 | [Tarım ve hayvancılık yapılarında etüt ve proje](https://mevzuat.csb.gov.tr/) | Genelge 2010/22 (ÇŞİDB) | 2.11.2010 | — | ruhsat / Mim | hangi projelerin isteneceği | beyan/belge | yok | madde |

### Kamu güvenliği

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| KULLANIM-114 | [Ceza ve Güvenlik Tedbirlerinin İnfazı Hakkında Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5275&MevzuatTur=1&MevzuatTertip=5) | Kanun 5275 | 29.12.2004/25685 | 7593 s. K. (kabul 8.8.2026) | avan | ceza infaz kurumu | beyan/belge | yok | kimlik |
| KULLANIM-115 | [Ceza İnfaz Kurumlarının Yönetimi ile Ceza ve Güvenlik Tedbirlerinin İnfazı Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=2324&MevzuatTur=21&MevzuatTertip=5) | Yönetmelik (CB Kararı 2324) | 29.3.2020/31083 | 12.11.2021/31657 | avan / Mim | ceza infaz kurumu yönetimi; bina ölçüsü yok | beyan/belge | yok | kimlik |
| KULLANIM-116 | [Kabul ve Barınma Merkezleri ile Geri Gönderme Merkezlerinin Kurulması, Yönetimi, İşletilmesi, İşlettirilmesi ve Denetimi Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=19614&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 19614) | 22.4.2014/28980 | görülmedi | avan / Mim | geçici merkezler (İçişleri) | modelden bilgi ister, beyan/belge | yok | kimlik |
| KULLANIM-117 | [Belediye İtfaiye Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10713&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 10713) | 21.10.2006/26326 | 18.12.2021/31693 | avan / Mim | 34 itfaiye binası | ölçüyle, modelden bilgi ister | yok | madde |
| KULLANIM-118 | Kamu Binaları Standartları Rehberi | Kılavuz (CB) | doğrulanmadı | — | avan / Mim | ofis ve mahal alanları; değerler ayrıca alınmalı | — | yok | yalnız başlık |
| KULLANIM-119 | Kamu Binaları Tasarım Rehberi I–II | Kılavuz (ÇŞİDB) | doğrulanmadı | — | avan / Mim | içeriği okunmadı | — | yok | yalnız başlık |
| KULLANIM-120 | Millet Bahçeleri Rehberi | Kılavuz (ÇŞİDB) | doğrulanmadı | — | avan / Pey, Mim | içeriği okunmadı | — | yok | yalnız başlık |

## 13. Şantiye güvenliği

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| SANTIYE-01 | [İş Sağlığı ve Güvenliği Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6331&MevzuatTur=1&MevzuatTertip=5) | Kanun 6331 | 30.6.2012/28339 | 7551 s. K. (kabul 18.6.2025) | uygulama, işletme / hepsi | iş sağlığı; 25 işin durdurulması | beyan/belge | yok | madde |
| SANTIYE-02 | [İş Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=4857&MevzuatTur=1&MevzuatTertip=5) | Kanun 4857 | 10.6.2003/25134 | belirlenemedi | uygulama | iş kanunu | beyan/belge | yok | kimlik |
| SANTIYE-03 | [Yapı İşlerinde İş Sağlığı ve Güvenliği Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18928&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18928) | 5.10.2013/28786 | 31.12.2018/30642 | ruhsat, uygulama / hepsi | 6, 9 (hazırlık koordinatörü, sağlık ve güvenlik planı), Ek-4 | ölçüyle, beyan/belge | yok | madde |
| SANTIYE-04 | [İş Ekipmanlarının Kullanımında Sağlık ve Güvenlik Şartları Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18318&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18318) | 25.4.2013/28628 | 23.12.2025/33116 | uygulama | Ek-2: 4 yüksekte çalışma, iskele | ölçüyle, beyan/belge | yok | madde |
| SANTIYE-05 | [Sağlık ve Güvenlik İşaretleri Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18829&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18829) | 11.9.2013/28762 | görülmedi | uygulama | madde madde bakılmadı | beyan/belge | yok | kimlik |
| SANTIYE-06 | [Çalışanların Patlayıcı Ortamların Tehlikelerinden Korunması Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18335&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18335) | 30.4.2013/28633 | görülmedi | ruhsat, işletme / Mak, Elk | patlayıcı ortam bölgeleri | beyan/belge | yok | kimlik |
| SANTIYE-07 | [Asbestle Çalışmalarda Sağlık ve Güvenlik Önlemleri Hakkında Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=17050&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 17050) | 25.1.2013/28539 | 16.1.2014/28884 | uygulama (söküm) | asbest | beyan/belge | yok | kimlik |
| SANTIYE-08 | [Asbest Sökümü ile İlgili Eğitim Programlarına İlişkin Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18536&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 18536) | 29.6.2013/28692 | 24.9.2020/31254 | uygulama | asbest söküm eğitimi | beyan/belge | yok | kimlik |
| SANTIYE-09 | [Çalışanların Gürültü ile İlgili Risklerden Korunmalarına Dair Yönetmelik](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=18647&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 18647) | 28.7.2013/28721 | görülmedi | uygulama | madde madde bakılmadı | beyan/belge | yok | kimlik |
| SANTIYE-10 | [İş Sağlığı ve Güvenliğine İlişkin İşyeri Tehlike Sınıfları Tebliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=16909&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 16909) | 26.12.2012/28509 | 1.4.2026/33211 | uygulama | tehlike sınıfı | beyan/belge | yok | kimlik |
| SANTIYE-11 | [Ahşap ve Ön Yapımlı Çelik ile Alüminyum Alaşımlı Bileşenlerden Oluşan Dış Cephe İş İskelelerine Dair Tebliğ](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=20055&MevzuatTur=9&MevzuatTertip=5) | Tebliğ (no 20055) | 19.9.2014/29124 | görülmedi | uygulama / İnş | dış cephe iskelesi | ölçüyle, beyan/belge | yok | kimlik |
| SANTIYE-12 | [Kazı güvenliği](https://mevzuat.csb.gov.tr/) | Genelge 2023/1, 2018/10 (ÇŞİDB) | 2023, 2018 | — | uygulama / İnş, Jeo | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| SANTIYE-13 | [Altyapı kazısı](https://mevzuat.csb.gov.tr/) | Genelge 2021/4 (ÇŞİDB) | 2021 | — | uygulama | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| SANTIYE-14 | [Ahşap iskeleler](https://mevzuat.csb.gov.tr/) | Genelge 2011/1 (ÇŞİDB) | 2011 | — | uygulama | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| SANTIYE-15 | TS EN 12810, TS EN 12811, TS EN 1004-1, TS 13662 — Cephe ve gezer iskele; ahşap iskele | Standart | — | bakılmadı | uygulama / İnş | atıf: dış cephe iskele tebliği, iş sağlığı mevzuatı | ölçüyle, beyan/belge | yok | kimlik |
| SANTIYE-16 | [İnşaatı tanıtıcı levha](https://mevzuat.csb.gov.tr/) | Genelge 4986 (ÇŞİDB) | 18.8.2011 | — | uygulama | içeriği okunmadı | beyan/belge | yok | yalnız başlık |
| SANTIYE-17 | [Şantiyelerde yapı malzemesi denetimi](https://mevzuat.csb.gov.tr/) | Genelge 2010/8 (ÇŞİDB) | 1.4.2010 | — | uygulama | içeriği okunmadı | beyan/belge | yok | yalnız başlık |

## 14. Çizim standartları

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| CIZIM-01 | TS EN ISO 216 — Kâğıt boyutları | Standart | — | bakılmadı | bütün aşamalar / hepsi | atıf: dijital hazırlama yönetmeliğinde anılır | ölçüyle, modelden bilgi ister | yok | kimlik |
| CIZIM-02 | TS 5734 ISO 9961 — Pafta katlama ve düzen (adı katalogdan ayrıca bakılmalı) | Standart | — | bakılmadı | bütün aşamalar / hepsi | atıf: yönetmelikte anılır | ölçüyle, modelden bilgi ister | yok | kimlik |
| CIZIM-03 | TS EN ISO 16739-1 — IFC | Standart | — | bakılmadı | bütün aşamalar / hepsi | atıf: dijital hazırlama yönetmeliğinde anılır | ölçüyle, modelden bilgi ister | yok | kimlik |
| CIZIM-04 | TS EN ISO 19650-1, -2 — Bilgi yönetimi | Standart | — | bakılmadı | bütün aşamalar / hepsi | atıf: dijital yönetmeliklerde anılır | ölçüyle, modelden bilgi ister | yok | kimlik |
| CIZIM-05 | TS EN ISO 128 serisi (128-1:2020, 128-2:2022, 128-3:2022) — Teknik çizim: gösterim, çizgiler, görünüş ve kesit | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-06 | TS EN ISO 5455 — Ölçekler | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-07 | TS EN ISO 7200 — Başlık bloğu (antet) alanları | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-08 | TS EN ISO 7519 — Yapı çizimleri: genel yerleşim ve montaj çizimleri | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-09 | TS EN ISO 4157-1, -2, -3 — Yapı çizimlerinde adlandırma: bina, kat, oda, parça | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-10 | TS EN ISO 13567-1, -2 — CAD katmanlarının düzeni ve adı | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-11 | TS EN ISO 9431 — Çizim alanı, yazı alanı ve başlık alanı | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-12 | ISO 9836 — Bina performansı: alan ve hacim göstergeleri | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |
| CIZIM-13 | TS EN ISO 129-1, 3098 serisi, 5457, 2553 — Ölçülendirme, yazı, pafta boyu ve çerçeve, kaynak gösterimi (KentOS notlarında yoktur; adları katalogdan bakılmalı) | Standart | — | bakılmadı | bütün aşamalar / hepsi | yalnız katalog adı; metni okunmadı | ölçüyle, modelden bilgi ister | yok | doğrulanmadı |

## 15. Yerel düzey

Yerel kural bir ek değil, ayrı bir katmandır: her il ve belediye kendi satırıyla girer, hiçbiri varsayılan değildir.
Kendi yönetmeliği olmayan yerde PAİY doğrudan uygulanır (69/1).

### Yetkili idare

| Yer | Plan | Ruhsat ve yapı kullanma izni | Yerel yönetmelik | Dayanak |
|---|---|---|---|---|
| Büyükşehirde ilçe | nazım plan 1/5.000–1/25.000 büyükşehir; uygulama planını ilçe yapar, büyükşehir onaylar | ilçe belediyesi; büyükşehir denetler, kendi projelerinde kendisi verir | büyükşehir (Bakanlık onayıyla) | YEREL-01 md. 7, 11; 3194 md. 21; PAİY 69/1 |
| İl merkezi (büyükşehir olmayan) | belediye | belediye | il belediyesi çıkarabilir; yoksa PAİY | 3194 md. 8, 21; PAİY 69/1 |
| İlçe ve belde (büyükşehir olmayan) | belediye | belediye | çıkaramaz; PAİY. Plansız ya da nüfusu 10 000'in altındaysa Plansız Alanlar Y. md. 2'ye bakılır | PAİY 69/1; IMAR-03 |
| Belediye ve mücavir alan dışı | valilik ve il özel idaresi; il genel meclisi onaylar | valilik (il özel idaresi); köy yerleşik alanında ruhsatsız, proje onayıyla | yok; plan varsa PAİY, yoksa IMAR-03 | 3194 md. 8, 27; YEREL-03 md. 10 |
| Organize sanayi bölgesi | OSB, Bakanlığın uygun görüşüyle | OSB; iş yeri açma da OSB'de | OSB plan notu ve yönetmeliği | 4562 md. 4; IMAR-27 md. 42 |
| Endüstri, teknoloji, serbest bölge | kendi kanunundaki kurum | kendi kanunundaki kurum | — | 4737, 4691, 3218 |
| ÇŞİDB'nin üstlendiği alan | Bakanlık resen | Bakanlık resen | — | 3194 md. 9; CBK 1; PAİY 56 |
| Boğaziçi öngörünüm | Boğaziçi İmar İdare Heyeti ve Müdürlüğü | aynı | 2960 | IMAR-22 |
| Sit ve tescilli yapı | koruma amaçlı plan, koruma kurulu kararı | ruhsattan önce kurul onayı | — | 2863 md. 16, 17, 57 |

### Yerel imar yönetmelikleri

Yetki kanunları ve resmî mevzuat listesinde bulunan bütün il ve büyükşehir imar yönetmelikleri (18). Büyükşehirlerden
Balıkesir, Denizli, Diyarbakır, Kahramanmaraş, Kocaeli, Malatya, Manisa, Mardin, Muğla, Samsun, Şanlıurfa, Tekirdağ ve
Trabzon'un yönetmeliği listede yoktur; belediyenin kendi sitesinden ayrıca bakılmalıdır, yoksa PAİY uygulanır.

| Kimlik | Ad (bağlantı resmî metne) | Tür ve no | İlk RG | Son değişiklik | Aşama / disiplin | Ölçülebilir maddeler | Denetlenebilirlik | KentOS | Doğrulama |
|---|---|---|---|---|---|---|---|---|---|
| YEREL-01 | [Büyükşehir Belediyesi Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5216&MevzuatTur=1&MevzuatTertip=5) | Kanun 5216 | 23.7.2004/25531 | 7446 s. K. (5.4.2023/32154) | plan, ruhsat / Şeh, Mim | 7/b, 7/c yetki; 11 imar denetimi | beyan/belge | yok | madde |
| YEREL-02 | [Belediye Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5393&MevzuatTur=1&MevzuatTertip=5) | Kanun 5393 | 13.7.2005/25874 | 7551 s. K. (kabul 18.6.2025) | plan, ruhsat / Şeh, Mim | yetki; maddeleri bakılmadı | beyan/belge | yok | kimlik |
| YEREL-03 | [İl Özel İdaresi Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5302&MevzuatTur=1&MevzuatTertip=5) | Kanun 5302 | 4.3.2005/25745 | 7521 s. K. (kabul 18.7.2024) | plan, ruhsat / Şeh | 6 görev; 10 plan onayı | beyan/belge | yok | madde |
| YEREL-04 | [On Dört İlde Büyükşehir Belediyesi ve Yirmi Yedi İlçe Kurulması ile Bazı Kanun ve Kanun Hükmünde Kararnamelerde Değişiklik Yapılmasına Dair Kanun](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=6360&MevzuatTur=1&MevzuatTertip=5) | Kanun 6360 | 6.12.2012/28489 | belirlenemedi | plan / Şeh | büyükşehir sınırı; maddeleri bakılmadı | beyan/belge | yok | kimlik |
| YEREL-05 | [İl İdaresi Kanunu](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=5442&MevzuatTur=1&MevzuatTertip=3) | Kanun 5442 | 18.6.1949/7236 | belirlenemedi | plan, ruhsat | valiliğin yetkisi; maddeleri bakılmadı | beyan/belge | yok | kimlik |
| YEREL-06 | [İstanbul İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24601&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24601) | 20.5.2018/30426 | 7.12.2018/30618 | avan, ruhsat, iskân / Mim | 30 kat yüksekliği, 36 asansör, 44 çatı | ölçüyle, modelden bilgi ister | yok | madde |
| YEREL-07 | [Ankara Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24656&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24656) | 8.6.2018/30445 | 14.3.2026/33196 | avan, ruhsat, iskân / Mim | 26 asansör, 33 kat yüksekliği, 34 çatı | ölçüyle, modelden bilgi ister | yok | madde |
| YEREL-08 | [İzmir Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=38661&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 38661) | 3.6.2021/31500 | 18.9.2021/31602 | avan, ruhsat, iskân / Mim | 36 asansör, 43 çatı | ölçüyle, modelden bilgi ister | yok | madde |
| YEREL-09 | [Bursa Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=24623&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 24623) | 27.5.2018/30433 | 14.9.2022/31953 | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-10 | [Antalya Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39787&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39787) | 27.10.2022/31996 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-11 | [Adana Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39703&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39703) | 6.9.2022/31945 | 18.12.2024/32756 | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-12 | [Gaziantep Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=26922&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 26922) | 1.11.2018/30582 | 2.8.2025/32974 | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-13 | [Konya Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=45103&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 45103) | 17.4.2026/33227 | görülmedi | avan, ruhsat, iskân / Mim | 28 kat yüksekliği, 34 asansör, 40 çatı | ölçüyle, modelden bilgi ister | yok | madde |
| YEREL-14 | [Kayseri Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39503&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39503) | 5.5.2022/31826 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-15 | [Sakarya Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=38988&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 38988) | 7.10.2021/31621 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-16 | [Eskişehir Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=45093&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 45093) | 8.4.2026/33218 | görülmedi | avan, ruhsat, iskân / Mim | 28 kat yüksekliği, 34 asansör, 40 çatı | ölçüyle, modelden bilgi ister | yok | madde |
| YEREL-17 | [Mersin Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=47408&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 47408) | 29.11.2026/33445 | görülmedi | avan, ruhsat, iskân / Mim | 31 merdiven, 34 asansör | ölçüyle, modelden bilgi ister | yok | madde |
| YEREL-18 | [Hatay Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39428&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39428) | 15.3.2022/31779 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-19 | [Erzurum Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39588&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39588) | 18.6.2022/31870 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-20 | [Van Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39504&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39504) | 5.5.2022/31826 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-21 | [Aydın Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=40945&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 40945) | 1.9.2024/32649 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-22 | [Ordu Büyükşehir Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=41086&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 41086) | 3.12.2024/32741 | görülmedi | avan, ruhsat, iskân / Mim | maddeleri incelenmedi | ölçüyle, modelden bilgi ister | yok | kimlik |
| YEREL-23 | [Sivas Belediyesi İmar Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=39823&MevzuatTur=7&MevzuatTertip=5) | Yönetmelik (no 39823) | 10.11.2022/32009 | 16.5.2026/33255 | avan, ruhsat, iskân / Mim | 22, 23, 28, 31, 34, 39–42 | ölçüyle, modelden bilgi ister | kısmen: `mimari-mevzuat` (22/k, 28/1, 34/1, 34/8, 39/1, 40/5, 42/5), 2022 ve 2026 metinleri; 31/1-a çekirdekte | madde |

### İncelenen örnek yerler

| Yer | Tür | Kendi yönetmeliği | Yokluğunda |
|---|---|---|---|
| İstanbul | büyükşehir (39 ilçe ruhsat verir) | var | — |
| Ankara | büyükşehir | var | — |
| İzmir | büyükşehir | var | — |
| Konya, Mersin, Eskişehir | büyükşehir | 2026'da yenilendi | — |
| Kadıköy | büyükşehirde ilçe | İstanbul'unki; ek belgeleri belediye ister | — |
| Sivas | il merkezi | var; listede büyükşehir olmayan tek il | PAİY |
| Burdur (belediye dışı) | il özel idaresi alanı | yok | PAİY ya da IMAR-03 |
| Sivas 1. OSB, VOSB | organize sanayi bölgesi | bölgenin kendi ekleri | IMAR-27, PAİY |

### Yerden yere değişen değerler

Metinlerden okunan örneklerdir. Plan notu bunların hepsini ayrıca değiştirebilir.

| Değer | PAİY | Farklı uygulayan yerler |
|---|---|---|
| Asansör zorunluluğu | 34: bodrum dâhil 3 katta yer, 4 katta zorunlu | İstanbul 36, İzmir 36: 3 katta zorunlu · Sivas 34: 3 katta zorunlu (en çok üç katlı tek bölümlü konut dışında) · Ankara 26: 10 kattan ya da 20 bölümden çoksa 2, 50'den çoksa 3, 100'den çoksa 4 asansör · Konya ve Eskişehir 34: plandaki kat adedine göre |
| Asansör kabini | 34 | İstanbul: dar kenar 1,10 m, 1,54 m², kapı 0,80 m, sahanlık 1,20 m · Ankara: 1,20 m, 1,80 m², 0,90 m · İzmir: aynı, sahanlık 1,50 m |
| Zemin kat yüksekliği (ticaret) | 28: 4,50; asma katlı 5,50; öbür kat 4,00 m | İstanbul 30: 4,50 / 6,00 / 4,50 · Konya: asma katlı 6,00 · Sivas 28 (2026): konutla 4,50, tümü ticaret 5,00, asma katlı 6,50 |
| Konut kat yüksekliği | 28: 3,60; 3 kata kadar 4,00 m | İstanbul: 4,00 · Eskişehir: yalnız 3,60 · Ankara 33: kat yüksekliği serbest, iç yükseklik en az 2,60 m |
| Asma kat | izin var | Eskişehir: sanayi dışında yasak |
| Çatı eğimi ve mahya | 40: mahya 5,00 m; eğimi idare belirler | İstanbul 44: %45 ve 5,00 · Ankara 34: %40, bazı yerde %50 · İzmir 43: %33 ve 5,00 · Konya 40: %45 ve 5,00 · Sivas 40: %40 ve 4,00 |
| Bahçe mesafesi | 23: ön 5, yan 3, arka 3 m; 4 kattan sonra kat başına 0,50 m | İstanbul: 5 kattan sonra · Sivas: arka, yüksekliğin yarısı ve en az 3 m · Konya: arka bahçede ayrı kurallar |
| Ortak merdiven kolu | 31: 1,20 m | İstanbul: tabanı 120 m²'den küçükse 1,10 · Sivas: 1,30 |
| Çıkma altı yüksekliği | 41 | Sivas 41/2: 2,40 m |
| Otopark sayısı | Otopark Ek-1 (en az) | belediye meclisi artırabilir; bedel bölgeleri ve tutarı da meclisin |
| Emsal dışı alanlar | 5/8 değişmez; 22 değişir | plan notu ve yerel 22. madde |
| Renk, cephe, saçak biçimi | 42, 66 (estetik komisyonu) | plan notu, kentsel tasarım rehberi; örnek değer doğrulanmadı |
| Proje takımı ve ek belge | 55, 57 (değişmez en az liste) | Kadıköy: 3 takım mimari, akustik ve iksa projesi, 1500 m² üstünde peyzaj, İSKİ onayı, atık yerleşimi · Burdur: yol, su ve kanal kotu tutanağı il özel idaresinden · VOSB: 6 takım mimari, avan proje, itfaiye onaylı yangın projesi |
| Pafta düzeni ve sırası | dijital yönetmeliğin ekleri | belediyenin kontrol listesi; dijital zorunluluk başlayana kadar yere göre |

### Yerel belgeler: her yer için toplanacaklar

- uygulama imar planı ve plan notları, varsa koruma amaçlı plan;
- yerel imar yönetmeliği ve meclis kararları (otopark sayısı ve bedeli, peyzaj eşiği, renk ve cephe);
- ruhsat ve iskân belge listesi, pafta ve klasör düzeni, harç tarifesi;
- itfaiye, su-kanal, doğal gaz ve elektrik dağıtım şirketlerinin proje onay şartları;
- imar durum belgesinin ve kot tutanaklarının biçimi.

## Kaldırılan ve yerine yenisi gelenler

Eski ruhsatlı yapıda ve tadilatta gerekebilir. PAİY 58/1'e göre (24.12.2026) esaslı tadilatta yangın ve deprem güncel
mevzuata, kalanı ruhsat tarihindeki mevzuata göre değerlendirilir.

| Kaldırılan | İlk RG | Yerine gelen | Geçiş |
|---|---|---|---|
| Tip İmar Yönetmeliği | 2.11.1985/18916 M | PAİY (yürürlük 1.10.2017) | PAİY Geç. 3 |
| Deprem Bölgelerinde Yapılacak Binalar Hakkında Yönetmelik | 6.3.2007/26454 | TBDY (1.1.2019) | önceki ruhsat başvurusu eskisiyle; madde no ayrıca bakılmalı |
| Binaların Yangından Korunması Hakkında Yönetmelik | 19.12.2007/26735 | Bina Yangın Yönetmeliği (1.1.2028) | Geç. 3, 4/2 |
| Binalarda Isı Yalıtım Yönetmeliği | 9.10.2008/27019 | BEP | — |
| TS 825 tebliği | 26.8.2008/26979 | 20.2.2025/32819 | tebliğin kendi hükmü |
| Otopark Yönetmeliği ve tebliği | 1.7.1993/21624; 30.12.1993/21804 | 22.2.2018/30340 | Geç. 1–4 |
| Asansör Yönetmeliği (95/16/AT) | 15.2.2003/25021; 31.1.2007/26420 | 2014/33/AB (29.6.2016/29757) | — |
| Asansör işletme, bakım, periyodik kontrol | 24.6.2015/29396 | TESISAT-04 ve TESISAT-05 | — |
| İmar affı: 2981 sayılı Kanun | — | 6306 md. 23 ile kalktı | kazanılmış haklar metinden okunmalı |
| 6306 uygulama yönetmeliğinin öncülü | 4.8.2012/28374 | 15.12.2012/28498 | — |
| Numaralama yönetmeliği | 21.3.1963/11361 | 31.7.2006/26245 | — |
| Yapı denetimi uygulama usulleri | 12.8.2001/24491 | 5.2.2008/26778 | — |
| Müteahhit, şantiye şefi ve usta yönetmelikleri | 27.12.2014/29218 | DENETIM-06, DENETIM-07, DENETIM-32 | — |
| TS 8737 ve TS 10970 form tebliğleri | — | PAİY ekleri | 2.5.2018/30409 M, 24.8.2019/30868 |
| ÇED Yönetmeliği | 25.11.2014/29186 | 29.7.2022/31907 | — |
| Yeşil Sertifika Yönetmeliği | 23.12.2017/30279 | 12.6.2022/31864 | — |
| Çevresel gürültü | 4.6.2010/27601 | 30.11.2022/32029 | — |
| Yapı işlerinde iş sağlığı | 23.12.2003/25325 | 5.10.2013/28786 | — |
| Elektrik tesisleri proje; topraklamalar | 16.12.2009/27434; 1.12.1979/16715 | TESISAT-17, TESISAT-16 | — |
| Elektrik dağıtım | 2.1.2014/28870 | TESISAT-18 | — |
| OSB uygulama; endüstri bölgeleri | 22.8.2009/27327; 9.2.2018/30327 | IMAR-27, IMAR-30 | — |
| Sulak alanlar | 17.5.2005/25818 | KORUMA-54 | — |
| Mesire yerleri | 5.3.2013/28578 | KORUMA-49 | — |
| Orman K. 16 ve 17/3–18 yönetmelikleri | 18.4.2014/28976 | KORUMA-25, KORUMA-27, KORUMA-28 | — |
| Özel hastaneler | 27.3.2002/24708 | KULLANIM-37 | geçici maddeleri okunmalı |
| Huzurevleri (resmî) | 21.2.2001/24325 | KULLANIM-63 | — |
| Özel huzurevi | 3.9.1997/23099 | KULLANIM-64 | — |
| Engelli özel bakım | 4.11.2016/29878 | KULLANIM-66 | geçici maddeleri okunmalı |
| Tıbbi laboratuvar | 4.6.2024/32566 | KULLANIM-43 | — |
| Radyasyon onkolojisi | 25.4.2023/32171 | doğrulanmadı | — |
| Yükseköğrenim özel barınma | 2.7.2020/31173 | KULLANIM-28 | — |
| Kur'an kursları | 7.4.2012/28257 | KULLANIM-87 | — |

## Açık sorular ve ulaşılamayan kaynaklar

- **Kültür Varlıklarını Koruma Yüksek Kurulu ilke kararları** okunamadı. Tescilli yapı ve sit projelerinde
  bağlayıcıdır; önce bunlar alınmalı.
- **TSE:** sitesi yanıt vermedi, standart kataloğu görülemedi. Standartların yürürlükteki yılı ve tam adı denetlenmedi;
  numaraların çoğu resmî metinlerdeki atıflardandır. Metinler ücretlidir.
- **Mimarlar Odası** sitesi yanıt vermedi: proje çizim ve sunum standartları ile şartnamelerin güncel sürümü
  doğrulanmadı.
- **TKGM** genelgeleri (üç boyutlu kadastro, kat mülkiyeti projesi teslimi) okunmadı.
- **MEB ve Sağlık Bakanlığı** tasarım kılavuzlarının güncel sürümleri aranmadı; bina ölçüleri çoğu yerde
  yönetmelikte değil bu kılavuzlardadır.
- **Yeni yangın yönetmeliği** taranmış PDF'dir; çizelge değerleri harf tanımayla okundu.
- **AYM iptalleri** (İmar K. 18–19): ikinci iptalin fıkrası ve yürürlük tarihi karar metninden doğrulanmalı.
- **TBDY yenilemesi:** resmî program metni okunmadı.
- `yalnız başlık` genelgelerin içeriği okunmadı; başlık yanıltabilir. Örnek: 2025/4 “Yangın Tedbirleri” yalnız atık
  tesisleri içindir, bu yüzden listeye alınmadı.
- Özel sektör şartları (elektrik ve gaz dağıtım şirketi şartnameleri, sigorta) bu listenin dışındadır.

## Tamlık denetimi

İki tür karşılaştırma yapıldı:

1. **Bakanlık listesi, makineyle:** mevzuat.csb.gov.tr'deki 2 270 kaydın adları bu dosyadaki adlarla eşlendi; eşleşmeyen
   kanun, yönetmelik, genelge ve yönergelerin adları ile adında yapıyla ilgili sözcük geçen tebliğler gözden geçirildi.
   Cumhurbaşkanı ve Bakanlar Kurulu kararları (513 kayıt, çoğu yere özel) okunmadı. Mülga, yıllık, kuruluşa ya da yere özel ve yönetsel kayıtlar alınmadı. Bu taramayla 18 mevzuat
   (proje tadili komisyonları, stratejik çevresel değerlendirme, alt yapı afet yönetmeliği, çevre izni, florlu gazlar,
   kamu ihale uygulama yönetmelikleri…) ve 15 genelge eklendi. Listede 433 genelge vardır; eski ve yönetsel
   olanlar burada yoktur.
2. **Resmî mevzuat listesi:** mevzuat.gov.tr'nin 9 831 kaydının adları başlıkların anahtar sözcükleriyle tarandı.
   Adında bu sözcükler geçmeyen bir metin gözden kaçmış olabilir.

Başlık başına bakılan öbür liste:

| Başlık | Karşılaştırılan |
|---|---|
| 1 İmar | Mekânsal Planlama Genel Müdürlüğü mevzuat ve genelge sayfaları |
| 2 Dijital | Meslekî Hizmetler Genel Müdürlüğü sayfası |
| 3 Denetim, 4 Yapı, 9 Ürün | Yapı İşleri Genel Müdürlüğü sayfaları; TBDY Tablo 1.1 (standartlar) |
| 5 Yangın | Yangın Yönetmeliği Kılavuzu (7.5.2026); yönetmeliğin standart atıfları |
| 6 Erişilebilirlik | Erişilebilirlik Kılavuzu'nun standart listesi |
| 7 Tesisat, 8 Enerji | Kadıköy Belediyesi ve VOSB ruhsat belge listeleri |
| 10 Koruma | Bakanlık listesindeki tabiat varlıkları kararları; kültür varlıkları kararlarına ulaşılamadı |
| 11 Mülkiyet, 13 Şantiye | Burdur Çevre, Şehircilik ve İklim Değişikliği İl Müdürlüğü ruhsat belge listesi |
| 12 Kullanım | bağımsız ikinci liste bulunamadı; yalnız resmî listenin ad taraması. **Tamlığı en zayıf başlıklardan biri** |
| 14 Çizim | dijital yönetmeliğin atıfları; TSE kataloğuna ulaşılamadı. **Tamlığı doğrulanmadı** |
| 15 Yerel | Kadıköy, Burdur, VOSB ve Sivas 1. OSB belge listeleri |

## Sonraki adım

1. **Yapıldı (26.12.2026):** Sivas'ın 16.5.2026 değişikliği pakette ayrı sürüm (ADR 9514); kalanı 23/1-f ve 41/2'nin yol kotu.
2. **Çekirdek metinler:** PAİY (24.12.2026 hâli), Otopark, Sığınak; kuralların çoğu bugün buradan okunuyor.
3. **Yangın:** iki yönetmelik, yürürlük tarihiyle; yenisi 1.1.2028'de başlar, o güne yetişmelidir.
4. **Erişilebilirlik ve asansör:** ölçüyle denetlenir, bugün hemen hiç yok; TS 9111 satın alınmalı.
5. **Dijital yönetmelik kademeleri,** sonra enerji, gürültü, su yalıtımı; bunlar modelde malzeme bilgisi ister.
6. **Koruma ve kullanıma özel mevzuat,** proje türü geldikçe.

Klasör önerisi (yalnız ayrım; kural biçimi ayrı iştir). Katmanlar birbirinin yerine geçebilir, her dosya yürürlük
başlangıcı ve bitişi taşır, hiçbir yer varsayılan değildir:

`mevzuat/ulusal/<kimlik>/` → `mevzuat/yerel/<il>/<belediye ya da kurum>/` → `mevzuat/plan/<il>/<idare>/<plan>/` (plan ve
plan notu) · `mevzuat/standart/` (yalnız künye) · `mevzuat/bim/` (var olan)
