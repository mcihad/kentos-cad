# Mimari: denetim, mevzuat ve teslim

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Denetim

- Mimari denetim (`cad.arch.audit`) salt okunurdur; alt panelde Denetim sekmesindedir. (0703)
- Kapsam kat ya da nesnedir. Kalıcı istisna `arch.auditExceptions`'tadır ve nesnenin özeti tutmayınca düşer. (0732)
- Düzeltme bir KentOS komutudur; önce okuma kopyasında önizlenir, tek geri alma adımıdır. (0732, 8064)
- Mevzuat kuralları ayrı gruptadır; her bulgu maddesini ve Resmî Gazete'sini söyler. (8033)
- Eksik ya da okunamayan girdi sonucu değiştirebiliyorsa sonuç "teyit gerekli"dir; tahmin yapılmaz. (8063)
- Kural seti başvuru gününe göre seçilir; gün yoksa tahmin edilmez. Bulgunun bir durumu vardır. (8078)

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
