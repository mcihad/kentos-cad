# Mimari: denetim, mevzuat ve teslim

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Denetim

- Mimari denetim (`cad.arch.audit`) salt okunurdur; alt panelde Denetim sekmesindedir. (0703)
- Kapsam kat ya da nesnedir. Kalıcı istisna `arch.auditExceptions`'tadır ve nesnenin özeti tutmayınca düşer. (0732)
- Düzeltme bir KentOS komutudur; önce okuma kopyasında önizlenir, tek geri alma adımıdır. (0732, 8064)
- Mevzuat kuralları ayrı gruptadır; her bulgu maddesini ve Resmî Gazete'sini söyler. (8033)
- Eksik ya da okunamayan girdi sonucu değiştirebiliyorsa sonuç "teyit gerekli"dir; tahmin yapılmaz. (8063)
- Kural seti başvuru gününe göre seçilir; gün yoksa tahmin edilmez. Bulgunun bir durumu vardır. (8078)

## Mevzuat denetimi eklentisi (9522, 27 Aralık 2026)

Projenin imar planına ve yapı mevzuatına uygunluğunu bir Python eklentisi denetler
([paket/eklentiler/mevzuat-denetimi](../../paket/eklentiler/mevzuat-denetimi/README.md)): kurum onu programdan bağımsız
günceller, kendi yönetmeliğine uyarlar. Çekirdek yalnız genel yetenek verir (ajan, resim, olgular, panel; 9521, 8057 §127–128).

- **§1 Aşamalar.** Sıra `stages.py`'dadır ve inceleme sırasıdır: imar ve yaklaşma mesafeleri, yükseklik ve çıkma, giriş ve
  merdiven, bağımsız bölümler, yangın, erişilebilirlik, otopark ve sığınak, dijital proje. Her aşamanın ve her konunun
  şeritte kendi düğmesi, kendi saklanan denetimi ve kendi raporu vardır; şerit, komutlar ve panel bu tablodan üretilir. (9522)
- **§2 Model yorumlar, kod ölçer.** Dil modeline her seferinde tek hüküm ve çizimden ölçülenler verilir; hükmün bu projede
  hangi ölçüye hangi sınırı koyduğunu söyler, karşılaştırmayı kod yapar. Hükümde yazmayan sınır, ters yönlü koşul, hükümde
  geçmeyen alıntı ve ölçüyle çelişen sonuç geri çevrilir. Sonuca varmayan hüküm uzman incelemesidir, uygun sayılmaz. (9522)
- **§3 Hazır kurallar.** Gelen belgelerin ölçülebilen hükümlerinin kuralı `denetimler.json`'dadır ve ajansız çalışır;
  varsayılan yöntem önce onlardır. Yöntem “ikisi birden” seçilince modelle karşılaştırılır, ayrılık raporda yazar. (9522)
- **§4 Belge veridir.** Yönetmelik, plan notu ve kurum kuralı aynı biçimdedir (`belge.json`, `metin.txt`,
  `denetimler.json`). Belediyenin yönetmeliği kendi yerinde geçerlidir (`place`): kurumun adında o yer geçince kullanılır,
  kişi yine açıp kapatır. İlk örnek Sivas'tır. Kurum paketi belgeleri, kuralları ve kurum bilgisini tek dosyada taşır. (9522)
- **§5 Bir kez sorulur.** Yorum, hükmün metniyle ve projenin hükmü ayıran yanlarıyla (kullanım, nizam, ölçülerin
  hükümdeki sayılara göre yeri) saklanır; benzer projede sorulmaz. Kişinin kararı bulguya yazılır ve aynı bulgu sürdükçe
  kalır; “uygun” denmesi saklanan yorumu siler. (9522)
- **§6 Resim.** Bulgu, planın resminde kırmızıyla işaretlenir; çizime yazılmaz. `Document.picture` resmi kendi
  çözünürlüğünde, noktası noktasına çizer: önce baskının 300 dpi'sinde boyayıp küçültüyordu. Yazdır penceresinin
  önizlemesi de böyledir. (9522)
- **§7 Emin olunmayan söylenir.** Ölçü yalnız üst ya da alt sınırsa hüküm ona göre kesinleşir ya da incelemeye kalır;
  çizimde olmayan bilgi “eksik”, rapor ve tesisat isteyen hüküm “belgesinden bakılacak”tır. Koridor, geçilen yerin en
  dar ölçüsüdür; nişin ağzı ve duvardaki açıklık koridor değildir.
  Bir parçası ölçülemeyen hüküm uygun değil “bilgi eksik”tir. (9522)
- **§8 Bir hüküm bir kez söylenir.** Aynı ölçüde plan ve plan notu, kurumun yazdığı kural, belediyenin yönetmeliği, PAİY
  sırasıyla uygulanır; alttakinin aynı ölçüsü “uygun” diye de yazılmaz, aynı belge isteği bir kez listelenir.
  PAİY 69'un değiştirilemez saydığı maddeleri ile yangın ve dijital proje yönetmelikleri kimseye yer vermez. Yalnız modelin
  okuduğu hüküm, hazır kuralın bulduğu aykırılığı silmez: inceleme olur. (9522)
- **§9 Bahçenin kat sayısı yükseklikten bulunur** (3,00 m bir kat; 2,50 m'yi aşan artık bir kat: PAİY 23/1-d). Çıkma,
  üzerinde durduğu bahçenin yaklaşma sınırından ölçülür. Merdivenin kata vardığı sahanlık ara sahanlıktan ayrı ölçüdür. (9522)
- **§10 Rapor PDF'tir** (`reportlab`, BSD; resim `pillow`, HPND; okuma `pypdf`, BSD): eklentinin kendi ortamındadır,
  programa bağımlılık katmaz. Madde metni, ölçülen, istenen, işaretli yer, kişinin kararı ve önceki denetime göre
  değişen birlikte yazılır. (9522)

Kanıt: örnek apartmanın (`samples/mevzuat_ornek.py`) bilinen 17 imar ve 7 dijital proje aykırılığının hepsi bulunur,
başka aykırılık bulunmaz; 9 katlısı yangın yönetmeliğinin altı hükmüne daha takılır. Kurum Sivas olunca aynı apartmanın
yan bahçesi yalnız belediyenin maddesiyle söylenir, arka bahçesi de kalır (6,60 m; istenen h/2 = 6,75 m). Tam denetim
(27 resim ve PDF dahil) i5-13500'de, yayın derlemesinde 11,1 sn'den 5,5 sn'ye indi.

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Denetim aşamaları | yok: sonraki dilimde eklenti komutu çalıştırma ile | yok: aynı | yok: betik `cad.arch.audit`'i çağırır | var |
| Eski kural denetimi (`cad.arch.audit`) | var | var | var | var |

Kaynaklar: PAİY (RG 3.7.2017/30113, son değişiklik RG 24.12.2026/33470), BYKHY (RG 19.12.2007/26735, son değişiklik
RG 1.7.2025/32943), Dijital Proje Yönetmeliği ve ekleri (RG 5.8.2026/33331), Sivas Belediyesi İmar Yönetmeliği
(RG 10.11.2022/32009, değişiklik RG 16.5.2026/33255).

## Yapı yönetmeliği

- Piyeslerin ölçüleri, eksik piyes, hol genişliği, kat yüksekliği ve kapılar denetlenir. (8033)
- Merdiven, rampa, korkuluk ve asansör denetlenir; yerel yönetmelik ikinci katmandır. (8034, 8096)
- Emsal dışı alanların 22. madde sınırları (kapıcı dairesi, depo eklentisi, kütüphane, merdiven evi) alan hesabının
  içindedir. (8079, 8147)
- Emsal dışı bodrum kullanımları 5/8 listesinden okunur. (8148)
- Hol ve koridor en dar yerinden ölçülür; sağlık yapısının kendi kuralları vardır. (8110, 8112)
- Subasman, çıkma, çatı ve saçak kuralları çizimden ölçülür; saçak parsel sınırına göre de denetlenir. (8152, 8153,
  8158, 8159, 8161)
- Çıkmadan sonra gelen saçak ve çatı örtüsünü aşan duvarlar kendi kurallarıyla denetlenir. (8164, 8165)
- Tahvilde n katın yüksekliği 1,20 m + zemin katın en çok yüksekliği + (n − 1) × normal katınkidir; aşılması kaldı
  değil uzman incelemesidir. (8157)

## İmar planı

- Plan notları projenin verisidir; sıra parsel, belediye, ulusal kuraldır. (8084)
- Bölge `ArchSettings.zone`'dadır; plan kararının kullanımından ya da binanın kendi bölgesinden okunur. (8085, 8143,
  8144)
- Plan kararının değerleri tek onayla İmar durumu'na ve Plan notları'na alınır; yapı nizamı da oradadır. (8140, 8141)
- Planın bina yüksekliği ve kat adedi, çatı, çıkma ve bodrum notları denetlenir; bina kendi plan notlarını
  taşıyabilir. (8098, 8160, 8162, 8163)

## Yangın

- Kaçış uzaklığı, genişliği ve kişi yükü denetlenir; yürüyüş kapının kendisine ölçülür. (8035, 8111)
- Yangın ve performans bilgisi beyandır: değer dayanağıyla birlikte tutulur (`cad.arch.performance`). (8068, 8124)
- Dayanım süreleri Ek-3/B ve C'den gelir; kompartıman ayrımları ölçülür ve Ek-4 alanıyla karşılaştırılır. (8081, 8082)
- Katlar arasında açık kalan boşluklar kompartımanları birleştirir ve ayrıca denetlenir. (8086)
- Şaft, asansör ve çatı denetlenir; asansör kuyusunun havalandırması max(0,1 m²; kesitin 0,025'i) kadardır. (8087,
  8135)
- Korunumlu şaft, yangın kesici ve asma tavanın dayanımı ayrı kurallardır. (8089, 8136)
- Malzemenin yanıcılık sınıfı, mahal kaplamaları, iç yalıtım, çatının yanıcılığı ve oturduğu döşeme denetlenir. (8091,
  8134, 8138, 8139, 8151)
- Bodruma inen asansörün holü, çift kanatlı giriş ve döner kapı kendi kurallarıyladır. (8092, 8093)
- Yağmurlama projenin beyanıyla geçer; kazan dairesi ve yakıt deposu mahalin adından tanınır, ayrımları denetlenir.
  (8108, 8113)
- Pakette yönetmeliğin 28/1-c, 39/1, 49, 50 ve 52. maddeleri de vardır. (8083, 8107, 8156)
- Sivas'ın 16.5.2026 değişikliği (RG 33255) ayrı sürümdür: başvurusu o günden önce olan proje 10.11.2022 metniyle, sonra
  olan yenisiyle okunur (28/1-b, c, ç; 34/1). Değişikliğin geçiş hükmü yoktur. 28/1-b'nin 4,50 m'si karma alanda konutu
  olan binanın zemin katına okunur; o zemin kat konutsa metin ayrı sınır yazmaz, yine 4,50 m okunur. Okunmayan: 23/1-f
  (yan bahçe, kat kat) ve 41/2'nin yol kotu cümlesi; 40/4'ün 4,00 m'si zaten 40/5-g'den okunur. Kanallar: Denetim,
  `cad.arch.audit`, Python, MCP, ajan ve eklenti aynı paketi çağırır (hepsi var). (9514)

## Dijital proje ve teslim

- Kural veridir: yönetmelik eklerinin satırları `mevzuat/bim/` dökümünden betikle üretilir, elle yazılmaz ve kaynağını
  taşır. (8062 §1)
- Teslim kapsamı kararı Python kuralıdır; tarih ve eşikler veridir, girdiler künyeden gelir. (8063 §1)
- EK-3 ve EK-4 kuralları Python'dadır, olguları Rust verir (`kentos.auditFacts`). (8064 §1)
- 2B ruhsat paketinin dosyaları `teslim-listesi.csv`'de sayılır ve bağımsız doğrulanır. (8066)
- Teslim kaydı `cad.delivery.edit` ile yazılır. (8099)
- Gelen paketi inceleme (`file.review.package`) salt okunurdur; kararı Python kuralı verir. (8104)
- TKGM'nin 3B bina modeli, standart belge gelene kadar ertelendi. (8109)
