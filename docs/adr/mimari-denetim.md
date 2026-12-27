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
  geçmeyen alıntı ve ölçüyle çelişen sonuç geri çevrilir. Sonuca varmayan hüküm uzman incelemesidir, uygun sayılmaz.
  Deneme (DeepSeek, kurmaca 11 maddelik plan notu): konulara ayırma tek çağrı, 3,9 sn; tam denetim 8 hükmü 19 turda sordu,
  26,2 sn sürdü ve nota konan dört aykırılığın dördünü buldu; ikinci denetim hiç sormadan 5,7 sn'de aynı sonucu verdi. (9522)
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
  PAİY 69'un değiştirilemez saydığı maddeleri ile yangın, otopark, sığınak ve dijital proje yönetmelikleri kimseye yer
  vermez; yerelin daha sıkı isteği (Otopark 8/2) onların yanında ayrıca denetlenir. Yalnız modelin okuduğu hüküm, hazır
  kuralın bulduğu aykırılığı silmez: inceleme olur. (9522)
- **§9 Bahçenin kat sayısı yükseklikten bulunur** (3,00 m bir kat; 2,50 m'yi aşan artık bir kat: PAİY 23/1-d). Çıkma,
  üzerinde durduğu bahçenin yaklaşma sınırından ölçülür. Merdivenin kata vardığı sahanlık ara sahanlıktan ayrı ölçüdür. (9522)
- **§10 Rapor PDF'tir** (`reportlab`, BSD; resim `pillow`, HPND; okuma `pypdf`, BSD): eklentinin kendi ortamındadır,
  programa bağımlılık katmaz. Madde metni, ölçülen, istenen, işaretli yer, kişinin kararı ve önceki denetime göre
  değişen birlikte yazılır. Uzun hükmün yalnız ölçüyü taşıyan cümleleri alıntılanır, atlanan yer “…” ile görünür. (9522)
- **§11 Kesit.** Katı döşemesi belirler: kot yazıları arasında döşemenin üstünde duran kattır, kapı ve denizlik kotu kat
  sayılmaz. Yazı çizginin üstünde durabilir (en çok 0,60 m). Birden çok kesitte en çok katı gösteren, ölçekli çizilmiş
  olan önce gelir; öbürü eksik katı tamamlar, ayrı söylediği yükseklik kendi adıyla ayrıca denetlenir. Tabii zemin
  yazısından, yazı yoksa bodrumun üstündeki ya da −1,50 m'ye kadarki adsız kottan bulunur. (9522)
- **§12 Bağımsız bölüm katlar arasında birdir.** Mutfağı olmayan ve kat holüne kapısı açılmayan mahaller altındaki, yoksa
  üstündeki daireye aittir. Brüt alan KentOS'un kendi ölçüsüdür (PAİY 4/1-ğ); balkon, ışıklık ve hava bacası girmez. (9522)
- **§13 Otopark.** Yer; dikdörtgenden, çizgilerden ya da araç sembolünden okunur; çizilen sayı yazılanla karşılaştırılır.
  Gereken sayı Ek-1'in konut ve ticaret satırlarındandır. Satır sınırına 0,5 m²'den yakın dairenin satırı açık bırakılır:
  en az ve en çok birlikte hesaplanır, arada kalan incelemedir. Bir katın planı yoksa sayı “en az”dır. 250 m²'den küçük
  ya da cephesi 9 m'den dar parselde yarısı aranır, kalanı incelemedir (8/2). Yerin bahçesi, önündeki yol (doğrudan yola
  açılan yerde aranmaz), kapı ve rampa ölçülür. Konut ve dükkân dışındaki kullanımın sayısı elle bulunur. (9522)
- **§14 Sığınak.** Kişi sayısı 8/a'dandır (1 odalı 2, 2 odalı 3, daha çoğu 4 kişi); oturma odası sayılmadan ve sayılarak
  iki ayrı sonuç verirse arası incelemedir. Bağımsız bölümü ondan az konutta ve 1.500 m²'den az karma yapıda aranmaz (7).
  Tuvalet ve mutfak nişi alandan düşülür. Kapalı otoparkı olan yapıda eksik alan aykırı değil incelemedir: otopark sığınak
  niteliğinde yapılabilir (14). (9522)
- **§15 Rampa ve engelli erişimi.** Rampa adından, yoksa genişliğinden ve eğiminden tanınır; eğimi yazılandır. 30/12'nin
  eğimi yükselmeye bağlıdır: %8,3'ü geçen aykırı, %5–8,3 arası yükselme bilinmeden incelemedir. (9522)
- **§16 KentOS ile gelir.** Eklenti programın parçasıdır: ilk açılışta kurulu ve açıktır, kaldırılırsa geri gelmez
  (8057 §129). Python'u, ilk denetim düğmesine basılınca tek “Hazırla” ile kurulur ve denetim kendiliğinden başlar
  (8057 §130). Kurumun belgeleri, kuralları ve kararları eklentinin güncellenmesinden etkilenmez. (9522)
- **§17 Panel, dolduğu çizime aittir.** Başka çizim öndeyken panelin bilgisi, sonucu ve raporu o çizim için kullanılmaz;
  denetim yeniden yapılınca panel yeni çizimin olur. (9522)
- **§18 Asistan da denetler.** Şeritteki her denetim ajanın komutudur (8057 §131): Asistan ya da bağlı ajan istenen
  konununkini çalıştırır. Yanıt kısa ama tamdır: her bulgunun maddesi, ölçülen ve istenen, yeri, yapılacak iş; 30'dan
  çoksa kalanların sayısı ve onları anlatan aşama. (İlk biçimi 16 bulguyu anlatıp kalanını sayıyordu; gerçek denemede
  model kalanı aramaya çıktı.) `panel-ac` son denetimi yeniden denetlemeden okutur. Hükmü yine eklenti verir, model
  aktarır. Çizimde yazmayan imar bilgisi `askUser`'dadır: kullanıcının söylediği aynı komuta verilir, panelde görünür ve
  o çizim için saklanır. Ajanın yazdığı 0 alınmaz: küçük model bilmediğine 0 yazar, 0 m bahçe de her uzaklığı
  geçirirdi. Raporu `rapor-yaz` yazar: son denetiminkini, `kapsam` verilirse onunkini; yanıtı çizimin öbür denetimlerini
  de sayar, ajan istenen her raporu ayrı yazar. Var olan dosyanın üstüne yazmaz, yeni ad verir. (9522)
- **§19 Panel öndeki çizimi gösterir.** Bilgiler ve denetimler çizimin dosyasıyla saklanır, kaydedilmemiş çizimde
  açılışıyla (8057 §133). Başka çizim öne gelince yazılanlar kendi çiziminde kalır. İlk kayıtta hepsi yeni dosyaya geçer;
  “Farklı kaydet”te yenisine kopyalanır, eskisi de kalır; üstüne yazılan dosyanınki gider. (9522)
- **§20 Eklenen belgenin ölçülü hükmü kural olur.** Dil modeli her hükmü bir kez okur ve kuralı önerir; kod onu kurar,
  hükümde yazmayan sınırı ve hiçbir yapıyı ayırmayan kuralı 384 kurmaca yapıda deneyip geri çevirir. Hüküm iki kez okutulur,
  ayrılan okuma kuralın yanında yazar; başka maddeyle birlikte doğru olamayan kural da işaretlenir. Kuralı kişi tek tek
  onaylar (Öneriler sayfası), düzeltir ya da kendi yazar. Onaylanan hüküm artık ajansız ve hep aynı kuralla denetlenir,
  kurum paketiyle onaylı taşınır; onaylanmayan eskisi gibi ajana sorulur ve sonuç onu sayar. (9522)
- **§21 Toplu onay yoktur.** Elle yazılmış kuralı olan 30 Sivas hükmü denendi (DeepSeek, 121 çağrı, 252 sn): 15'inin
  kuralı birebir aynı çıktı; iki okumanın birleştiği 22 hükümden 9'u da elle yazılandan ayrıydı. Kurmaca 14 maddelik plan
  notu 21 sn'de 13 kurala çevrildi; onaylanınca ajansız denetim 6 sn sürdü ve notun altı maddesine aykırılık yazdı. (9522)
- **§22 Belgenin yeni metni eskisinin yerine geçer.** Sözü değişmeyen hükmün konusu, kuralı ve onayı kalır, maddenin
  numarası değişse de; yalnız değişen ve yeni hüküm okunur. (9522)
- **§23 Parselin kendisi de denetlenir** (PAİY 6/2–4). Genişlik ön cephenin uzunluğu, derinlik arka köşelerden ön cephe
  hattına inen diklerin ortalamasıdır; parça parça çizilmiş, aynı yöne bakan ve 2 m'den az geri duran cephe tektir.
  Köşe başında dar kenar cephedir, yola bakan yanda ön bahçe ölçüsü aranır, arka bahçe yoktur (4/1-b). En az ölçü
  belgedeki formüldür, kod yalnız ölçer: kurum değiştirebilir. Komşusu yapılaşmış parselde ya da planın kendi ölçüsünde
  aranmadığından (8/4) eksik ölçü aykırılık değil incelemedir. (9522)
- **§24 Ortak ve küçük yapılar.** Kapıcı dairesi, bekçi odası, kontrol kulübesi ve pasaj içlerinde yazan addan tanınır.
  Kapıcı dairesi bağımsız bölüm sayılmaz: otopark gerektirmez, sığınakta yalnız kişi sayısının üst okumasına girer. Su
  basman, saçak genişliği, çıkmanın zeminden yüksekliği ve dükkânların tuvaleti de ölçülür. Kulübenin parsel büyüklüğü
  (44/4) 23/5'le çeliştiği için incelemedir. Elle bakılan: bahçe duvarı (43/1), saçağın parsel sınırı (42/2), çatıyı aşan
  baca ve duvarlar (40/5). Çatı terasları (40/12) sorulmaz; çatı planı okunmuyor. (9522)
- **§25 “Yok” demek için bakılmış olmak gerekir.** Bir şey, ancak onu gösterecek çizim okunduysa yoktur; çizimi olmayan
  ya da çizilip ölçülemeyen “bilgi eksik”tir. Daire hükümleri (29, 30/1, 32/1) dükkâna sorulmaz; merdiven, hol ve üst kat
  hükümleri tek katlı yapıda aranmaz. (İlk biçimi pasajlı bir yapıda dükkânlardan yatak odası ve mutfak istiyordu.) (9522)
- **§26 Az çizgili çizim de çizimdir.** Başlığı olan ve parsel, yapı, yol gibi tanınan bir katmanda çizgi taşıyan küçük
  vaziyet planı kendi resmine girer; önce yanındaki kat planına katılıyor, resim okunmaz küçülüyordu. (9522)
- **§27 Sınır, hesabını söyler.** Formülden gelen sınır projenin değerleriyle yazılır: “6,00 + 0,60 × (5 − 4) + (3,00 +
  0,50 × (5 − 4)) × 2 = 13,60 m”. Yalnız alınan değer yazılır: planın kendi ölçüsü varsa o. Kurumun yazdığı formül de
  böyle anlatılır. Parselin ölçüsü bütün parselde gösterilir; dik resmin yazısı, sayfada küçüldüğü kadar büyütülür, en
  çok altı yer işaretli resminki panelin küçük resminde de okunur. (9522)
- **§28 Erişilebilirlik, kontrol formunun sorularıyla denetlenir.** Belge, Yapı Denetimi Uygulama Yönetmeliği'nin Ek-3
  Form-1'idir: ruhsat projesinde doldurulan form odur ve TS 9111'in ölçülerini kendisi yazar. (İzleme ve Denetleme
  Yönetmeliği'nin formu yalnız var olan umumi binalar içindir, alınmadı.) 128 sorunun 24'ü çizimden ölçülür: giriş, hol
  ve kapılar, giriş rampası, merdiven, asansörün kapısı, kabini, önü ve yolu, engelli tuvaleti ve otopark yeri. Öbürleri
  nereye bakılacağıyla listelenir. İki kata ve 200 m²'ye kadar olan müstakil yapıda sorulmaz (4708 s. K. 1). (9522)
  - Form yönetmeliği yineler: aynı ölçüyü en az onun kadar isteyen madde varsa bulgu o maddeyle, iki sorusu aynı şeyi
    soruyorsa ilkiyle bir kez yazılır. Aşama tek başına denetlenince hepsi formun sorusuyla söylenir.
  - “Umumi bina” PAİY 4/1-jjjj'dedir: iş hanı, büro, pasaj, çarşı, okul, otel… umumidir; konutu olan yapı değildir.
    Rampada %15 ve yolda 6,50 m (Otopark 5/1-h) yalnız umumi otoparkındır; umumi binanın kendi otoparkına uygulanmaz.
  - Giriş rampasının sınırı yüksekliğinden bulunur (PAİY 30/12); yüksekliği, uzunluğu ile yazılı eğiminin çarpımıdır.
    9 m'den uzun rampada arada sahanlık olur, yüksekliği bilinmez: her yükseklikte dik olan aykırıdır, öbürü incelenir.
  - Asansörün kapısı ve önü asansöründür, kapılar arasında sayılmaz. Panelleri çizilen kapı sürgülüdür, önünde 1,20 m
    yeter; kanatlı kapı 1,50 m ister. Hiçbiri çizilmemişse sürgülü sayılır ve bu yazılır. Birden çok asansörde her
    katta yarısı, en az biri yeter. (8048)

Kanıt: `samples/mevzuat_ornek.py` üç yapı çizer ve her birinin bilinen aykırılıklarını yazar; tam denetim hepsini bulur,
başka aykırılık bulmaz. Dört katlısında 19 ölçü ve 7 dijital proje kuralı; 9 katlısında yangın, otopark ve sığınaktan
sekiz ölçü daha; bodrumlusunda (kapalı otopark, sığınak, iki rampa) ilkinin iç ölçüleri ve sekiz ölçü. Kurum Sivas olunca
ilkinin yan bahçesi yalnız belediyenin maddesiyle söylenir, arka bahçesi de kalır (6,60 m; istenen h/2 = 6,75 m).
Sınama iki yapı daha çizer: köşe başında kapıcı daireli ve kulübeli ev, pasajlı tek katlı dükkânlar. İkisinde de bilinen
aykırılıklar bulunur, başkası bulunmaz; Sivas'ta dükkânın 0,80 m'lik tuvalet kapısı aykırı değildir (39/1). Pasajda iki
engelli tuvaleti ve bir engelli yeri aranır. Asansör kapısı altı ayrı biçimde çizilip okunur. Tam
denetim (resimler ve PDF dahil) i5-13500'de, yayın derlemesinde 11,1 sn'den 5,5 sn'ye indi.

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Denetim aşamaları, PDF raporu | var, `extension.run` | var | yok: betik `cad.arch.audit`'i çağırır | var |
| Belge, kural ve kurum ayarı | yok: dosyayı ve kurumun kuralını kişi seçer | yok: aynı | yok: aynı | var |
| Önerilen kuralı onaylama, düzeltme | yok: neye göre denetleneceğini kişi onaylar | yok: aynı | yok: aynı | var |
| Eski kural denetimi (`cad.arch.audit`) | var | var | var | var |

Yeni ölçü ve hükümler aynı denetim komutlarından geçer: kanalların durumu değişmez, kurum onları kendi kuralında da kullanır.

Hazır kural (yanında belgesinden bakılan) sayısı: PAİY 44 (20), Sivas 45 (24), BYKHY 20 (22), Otopark 12 (8), Sığınak
3 (5), Erişilebilirlik Formu 24 (109). İki imar yönetmeliğinde son eklenenler 34/8, 34/9 ve 48/1; asansörün kapısı ve önü
34/2'de, giriş rampasının yüksekliğine göre eğimi 30/12'dedir.

Kaynaklar: PAİY (RG 3.7.2017/30113, son değişiklik RG 24.12.2026/33470), BYKHY (RG 19.12.2007/26735, son değişiklik
RG 1.7.2025/32943), [Otopark Yönetmeliği](https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.24408.pdf) ve
[Ek-1'i](https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.24408-Ek.docx) (RG 22.2.2018/30340, son değişiklik
RG 27.12.2025/33120), [Sığınak Yönetmeliği](https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.4883.pdf)
(RG 25.8.1988/19910, son değişiklik RG 7.11.2025/33070), Dijital Proje Yönetmeliği ve ekleri (RG 5.8.2026/33331), Sivas
Belediyesi İmar Yönetmeliği (RG 10.11.2022/32009, değişiklik RG 16.5.2026/33255),
[Yapı Denetimi Uygulama Yönetmeliği](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=11951&MevzuatTur=7&MevzuatTertip=5)
Ek-3 Form-1 (RG 5.2.2008/26778, form RG 30.5.2019/30789, son değişiklik RG 12.6.2025/32924),
[4708 sayılı Kanun](https://www.mevzuat.gov.tr/mevzuatmetin/1.5.4708.htm) 1. madde.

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
