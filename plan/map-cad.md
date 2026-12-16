# KentOS Harita CAD — modern harita mühendisliği ve üretim planı

İnceleme tarihi: **31 Ekim 2026**. İncelenen kod tabanı:
`5cabec02be37cd9b175f0764e3aafcfc8d89f90e` (`main`).

Bu belge **tam olarak 20 ana geliştirme maddesi** içerir. Kapsam yalnız imar
değildir: güncel ölçüm verisinin yönetilmesi, hassas harita çizimi, sayısal
kadastro, planlama, ortofoto/LiDAR, mühendislik yüzeyleri, saha tasarımı,
altyapı, uygulama kontrolü ve kurumsal teslim birlikte ele alınır.

**Sahibin 31 Ekim kararı:** yeni hedefler modern veri toplama ve sayısal üretim
üzerine kurulacaktır. Eski haritacılık teknikleri, elle yürütülen tarihsel
hesap iş akışları ve eski cihazlara özel yeni araçlar bu yol haritasına
alınmaz. Mevcut dosyaların okunabilmesi ve verinin korunması uyumluluk işidir;
eski yöntemi yeniden geliştirme hedefi değildir. GNSS/RTK/PPK/PPP, LiDAR,
fotogrametri, sensör kalite bilgisi, ilişkili tasarım ve açık veri standartları
esas alınır. Bir algoritmanın yaşından çok bugün gerekli olup olmadığı ve
doğrulanabilirliği önemlidir; sağlam geometri ve belirsizlik hesabı korunur.

Bu teslim araştırma ve plandır. Ürün kodu, `CLAUDE.md`, diğer planların
tamamlanma işaretleri ve başka ajanın çalışma alanındaki değişiklikleri
değiştirilmemiştir. Aşağıdaki maddelerin tamamı **açıktır**; mevcut temellerin
listelenmesi bu yeni kabul kapsamlarının tamamlandığı anlamına gelmez.

## Durum özeti (12 Kasım 2026)

Hiçbir madde `[x]` değildir: her maddenin kabulü gerçek veri, cihaz ya da yetkili kabul de ister. Her maddenin en az iki
dilimi `main`'dedir; ayrıntısı maddenin tarihli notlarında ve ADR'sindedir. **Sıradaki** sütunu sahibini beklemeden
yapılabilecek işi, son sütun sahibini, cihazı ya da kurumu bekleyeni söyler. Turlar her satırın ilk işini MAP-01'den
sırayla alır; sekizinci tur 10 Kasım'da MAP-12 ile bitti (ADR 4080–4460), dokuzuncu tur MAP-01'le başladı
(ADR 4480–4860), onuncu tur 11 Kasım'da MAP-12 ile bitti (ADR 4880–5260), on birinci tur 12 Kasım'da MAP-01'le
başladı (ADR 5280–).

| Madde | Dilimler (ADR) | Sıradaki (sahibini beklemez) | Sahibini, cihazı ya da kurumu bekler |
| --- | --- | --- | --- |
| MAP-01 İş yapısı | 1200, 1201, 2080, 2480, 2880, 3280, 3680, 4080, 4480, 4880, 5280 | sınırın projede saklanması; aplikasyon yanılma sınırı (m. 11) | nesnenin üretim yönteminin kaydı ve Ek-1 URETIM_YONTEMI eşlemesi (kurum kodları); içe aktarmanın türetme kaydını kendiliğinden yazması (sahip kararı); gerçek projede GUI kabulü; onaydan sonra eklenenleri de silen tam onaylı hâl (sahip kararı) |
| MAP-02 Koordinat zinciri | 1230, 1231, 2100, 2500, 2900, 3300, 3700, 4100, 4500, 4900, 5300 | kurulumdan kırılma kestirimi; karşılıklı-eşzamanlı ve atlamalının birleşimi | haritada il sınırları (idari sınır verisi); zamana bağlı Helmert'in resmî parametreleri; resmî TUREF hız alanı; geoit doğruluğu |
| MAP-03 GNSS arşivi | 1340, 1740, 2120, 2520, 2920, 3320, 3720, 4120, 4520, 4920, 5320 | işleme istatistiğiyle ağırlıklı bağımsız baz seçimi; oturumsuz bazların eş zamanlılığı; C2/C3 “en az iki bağımsız baz” denetimi | canlı RTK/NTRIP; gerçek alıcı kabulü; resmî hız alanı |
| MAP-04 Nesne kataloğu | 1360, 1760, 2140, 2540, 2940, 3340, 3740, 4140, 4540, 4940, 5340 | kurumun alan ve kod eşlemesiyle değerlerin çevrilmesi; geometrisi değişen sınıfın nesnelerinin çevrilmesi | AI çıkarımı; gerçek çıkarımın adaylarıyla ölçüm |
| MAP-05 Ağ kalitesi | 1380, 1740, 2160, 2560, 2960, 3360, 3760, 4160, 4560, 4960 | ağırlıklı benzerlik; bölümlü dengeleme; kabulde dayanıklı kestirim | deformasyon için gerçek seri |
| MAP-06 Sahnede tasarım | 1290, 1960, 2180, 2580, 2980, 3380, 3780, 4180, 4580, 4980 | dönen ve yaylı referansın bağı; yüzeye bağlı (dinamik) kot; Paralel kaydır'da çok parçalı nesne | — |
| MAP-07 Topoloji | 1261, 1262, 1980, 2200, 2600, 3000, 3400, 3800, 4200, 4600, 5000 | tutamaçla birden çok nesne; gidiş okunun anahtarı ve ilk/son köşe rengi | büyük veri ölçümü |
| MAP-08 Kadastro | 1400, 2000, 2220, 2620, 3020, 3420, 3820, 4220, 4620, 5020 | semt ve yarıçap ölçüleri, ölçülerden alan ve kapanma; kenar ölçülerinin pencerede girilmesi | erişim denetimli hak/pay; resmî kapsam |
| MAP-09 İmar | 1420, 2020, 2240, 2640, 3040, 3440, 3840, 4240, 4640, 5040 | taslakta geometri ve plan notu değişikliği; EK-2 standartları denetimde | resmî şema ve eşleme |
| MAP-10 Senaryo ölçüleri | 1440, 2040, 2260, 2660, 3060, 3460, 3860, 4260, 4660, 5060 | süreyle (hız, yürüme profili) erişim; bakının haritası, derece birimi, özel bakı sınıfları; eskiyen tabloyu yerinde yeniden yazma | — |
| MAP-11 Arazi düzenlemesi | 1460, 2060, 2280, 2680, 3080, 3480, 3880, 4280, 4680, 5080 | yaylı parçada yay boyunca yazı; noktaların etiketleri engel; değer esasında yeni parselin değeri ve parayla denkleştirme (kaynak ve veri beklenir) | çapın tescil bildirimi (biçimi yönetmelikte yok, TKGM'ninki); m. 8(5) tablosu (resim); ikinci kabul: anonim gerçek örnek ve yetkili uzman |
| MAP-12 Ortofoto | 1480, 1780, 2460, 2860, 3260, 3660, 4060, 4460, 4700, 5260 | ağda radyometrik fark ve kenar algılama; çekimin nadir yeri merkez olarak; alfa bandı ve maskeden ayak izi | türeyen nesnenin kaynağa izi (MAP-01 sahip kararı); DSM/DTM için gerçek veri |
| MAP-13 LiDAR | 1500, 1800, 2300, 2700, 3100, 3500, 3900, 4300, 4720, 5100 | kontrol noktalarının ağa ölçü olarak girmesi (düzlem kotu düşey gözlem; kontrol datum); dosyaları farklı konumlu sanal bulutta Dönüşüm uygula ve öbür İşlemler araçlarının konumu okuması | gerçek veri ölçümü (süre, bellek, yoğunluk) |
| MAP-14 Yüzey | 1520, 1560, 1820, 2320, 2720, 3120, 3520, 3920, 4320, 4740, 5120 | kesitin çizimde gösterilmesi ve projede saklanması | gerçek veri ölçümü (karolu hesap) |
| MAP-15 Tesviye | 1580, 1600, 1620, 1840, 2340, 2740, 3140, 3540, 3940, 4340, 4760, 5140 | kesit sayfaları (kesitin kendi çizimi) ve UVDF §6.4 dışa aktarımı; Netcad'in ek kesitleri (üçgen kenarı, ekseni kesen çizgi); Brükner diyagramı | — |
| MAP-16 Altyapı | 1640, 1860, 2360, 2760, 3160, 3560, 3960, 4360, 4780, 5160 | yol kaplamasının (yüzey kaplaması) profilde gösterimi; uç çizgisi | EPANET/SWMM (hız, doluluk); iç çap mı anma çapı mı (idarenin kataloğu) |
| MAP-17 Veri devri | 1660, 1880, 2380, 2780, 3180, 3580, 3980, 4380, 4800, 5180 | kodların ve katman adlarının kurum biçimi (TUCBS GKM §9.5.2.5, VTS katman adı) | DXF'te TABLE yazımı (doğrulama yolu: AutoCAD ya da bağımsız okuyucu); Ek-1 ve havuz.xml'in hazır eşlemesi (resmî dosya bekler) |
| MAP-18 Pafta | 1320, 1680, 1900, 2400, 2800, 3200, 3600, 4000, 4400, 4820, 5200 | paftada kalite tablosu (dengeleme kaydından); önizlemede görünüş | kurum eksen adları; resmî profil kapısı |
| MAP-19 Saha | 1700, 1920, 2420, 2820, 3220, 3620, 4020, 4420, 4840, 5220 | kayıttaki eşiklerin forma alınması; incelemenin raporu ve paftaya yazılması; grafikte Δ3D ve birden çok nokta | canlı cihaz; cihaz biçimleri; onay evreleri ve e-imzanın doğrulanması (kurum altyapısı) |
| MAP-20 Yeniden üretim | 1720, 1940, 2440, 2840, 3240, 3640, 4040, 4440, 4860, 5240 | bulunan katmana tarifin bileşimlerini, kurallarını, dizinlerini ve formlarını ekleme seçeneği; formun yayımının taşınması | bütçe (gerçek veriyle ölçüm) |

## İnceleme yöntemi ve bulguların sınırı

- Aşağıdaki kaynakçada **35 ayrı birincil web kaynağının içeriği** incelendi:
  üretici belgeleri, açık standartlar ve açık kaynak depoları. Arama sonuçları,
  açılamayan sayfalar ve aynı sayfanın tekrar açılması bu sayıya katılmadı.
- Netcad için GIS, NetSurf, Netmap, Planet, Netpro, Netkamu ve Nettop birlikte
  değerlendirildi. Dünyadaki karşılıklar için Civil 3D, Bentley OpenCities Map
  ve OpenSite, Trimble Business Center, 12d, ArcGIS Pro/Urban, QGIS ve GRASS
  incelendi. Ticari ürünler burada kurularak veya lisanslı uygulamalarında
  denenerek karşılaştırılmış sayılmaz.
- Kod incelemesinde sözleşme, hesap çekirdeği, komut işleyicisi, kalıcılık,
  masaüstü yüzeyi ve otomasyon yolları ayrıldı. Önemli bulgular aşağıda
  **K01–K45** ile dosya/işlev ve sabit commit bağlantısına bağlandı. Bir
  menünün veya eski planın işaretli olması tek başına uygulama kanıtı sayılmadı.
- QGIS'in gelişmiş çizim arayüzündeki gerçek kısıt/kenetleme çağrısı ve GRASS'ın
  temizleme araçlarını hangi sırada yürüttüğü de kaynak kodundan okundu.
  Böylece piyasa incelemesi yalnız ürün özellik listelerine dayanmadı.
- Bu oturumda derleme, hesap testi, saha testi veya güncel GUI kabulü
  çalıştırılmadı. Kodun bulunması kalite kabulü değildir. Her maddenin kendi
  kabul senaryosu ve belgenin sonundaki ortak teslim koşulları uygulanacaktır.
- Kapalı kaynak ürünlerin veri yapısı, GPU çekirdeği veya sayısal yöntemi
  açıklanmadığında bunlar hakkında çıkarım yapılmadı. Aşağıdaki mimari
  tercihler **KentOS için öneridir**; rakiplerin iç uygulamasının tarifi değildir.

## Korunacak kararlar ve diğer planlarla sınır

- KentOS Harita, KentOS GIS ve KentOS Mimari ayrımı korunur. CAD projesi ile
  CBS projesi görünüm düğmesiyle birbirine dönüştürülmez. Ortak hesap ve veri
  yetenekleri paylaşılır; veri devri açık dönüşüm/türetme işlemiyle yapılır.
- [ADR 0626](../docs/adr/0626-units-scale-and-true-size-texts.md) ve mevcut
  modül davranışı korunur: yeni Harita projesi metre ve gerçek koordinatla
  başlar. Model birimi, giriş birimi, yer/projeksiyon oranı, çizim/pafta
  ölçeği ve kamera yakınlaştırması birbirine karıştırılmaz.
- [ADR 0228](../docs/adr/0228-web-pause-desktop-and-cloud-first.md) gereği
  teslim masaüstü, ortak Rust, gereken bulut yolları, Python ve MCP içindir.
  Paylaşılan sözleşmeler gelecekte web/mobilce kullanılabilir; bu belge web
  geliştirmesini yeniden başlatmaz.
- [TODOS.md](../TODOS.md) içindeki `HYB-24` ertelenmiştir: gerçek GNSS alıcısı
  olmadan canlı cihaz entegrasyonu yapılmış veya doğrulanmış sayılmaz.
  Dosya/replay, veri sözleşmesi ve çevrimdışı kalite çalışmaları ayrı teslimdir.
- Aynı dosyadaki `GIS-06` ve `GIS-07` sahibiyle ayrı çalışılacak ve yol
  haritasının sonuna bırakılacaktır. Bu rapor resmî ifraz, tevhit, dağıtım,
  kamulaştırma veya kurum kabulünü erkene almaz. Araştırma ve teknik taslak
  üretimi, resmî sonuç üretme yetkisi anlamına gelmez.
- `NCZ-01` dağıtım kapısı korunur. İlgili kaynak için lisans/izin çözülmeden
  NCZ okuyucusunu içeren derleme dağıtılmaz. Yeni format araştırması bu kararı
  kendiliğinden kaldırmaz.
- [cad.md](cad.md) genel çizim/dosya/pafta yeteneklerinin;
  [gis.md](gis.md) ortak CBS verisinin; [road.md](road.md) yol geometrisi,
  koridor ve yol metrajının; [3d.md](3d.md) 3B sahne ve Digital Twin'in
  ayrıntılı planıdır. Burada aynı motorlar için ikinci uygulama oluşturulmaz.
  [form.md](form.md), [python.md](python.md) ve [plugins.md](plugins.md) form,
  Python ve `.kek` eklenti sözleşmelerinin sahipliğini korur.

## Piyasa karşılaştırmasından çıkan ürün yönü

| İncelenen ürün / teknoloji | Belgede gözlenen yaklaşım | KentOS için sonuç |
| --- | --- | --- |
| Netcad GIS, NetSurf, Netpro | CAD/CBS verisi, arazi ve yol üretimi ayrı uzmanlık akışlarıyla ele alınıyor. [S01], [S02], [S05] | Her şeyi şeride eklemek yerine kaynak, tasarım, denetim ve teslim arasında izlenebilir iş akışı kur. |
| Netmap, Planet, Netkamu, Nettop | Parsel, plan, kamulaştırma ve toplulaştırma yalnız çizimden oluşmuyor; ilişkili tablolar ve denetimler var. [S03], [S04], [S06], [S07] | Geometriye renk ve serbest metin eklemek alan modeli kurmakla aynı değildir. Hukuki kurallar ayrı sürümlensin. |
| Civil 3D | Ölçüm veritabanı çizimden ayrılıyor; yüzey sınırlarının türü ve işlem sırası sonuç için önemli. [S08], [S09] | Ham ölçümden türetilmiş noktayı ve yüzeyin kaynak tarifini sakla; sadece son üçgenleri kaydetme. |
| Bentley OpenCities Map / OpenSite | Şema ve kurallı harita verisi ile ilişkili saha tasarımı öne çıkıyor. [S10], [S11] | MicroStation tabanlı ekosistemi yalnız genel CAD komutlarıyla kıyaslama; harita nesnesinin anlamını ve tasarım etkisini incele. |
| Trimble Business Center / 12d | GNSS işleme, ağ kalitesi, bulut kaydı, nesne çıkarımı ve tasarımla gerçekleşenin karşılaştırılması bir üretim zinciri oluşturuyor. [S12]–[S16] | Sadece nokta dosyası açmak modern ölçüm sistemi sayılmaz; kalite, zaman, sensör ve kaynak bağı gereklidir. |
| ArcGIS Pro / Urban | Parsel ağı dengelemesinde analiz ile uygulama ayrılıyor; plan alternatifleri mevcut durumdan ayrılabiliyor. [S17]–[S19] | Önce farkı ve belirsizliği göster, sonra kontrollü uygula. Senaryo ana veriyi sessiz değiştirmesin. |
| QGIS / GRASS gerçek kodu | Çizim kısıtları ortak hizalama çağrısına taşınıyor; temizlik işlemleri açık sıra ve parametreyle uygulanıyor. [S21], [S23] | UI'da ayrı matematik yazma; onarım tarifini, sırasını, etkisini ve geri almasını görünür kıl. |
| PROJ, COPC, STAC, GeoParquet, OGC standartları | Datum/zaman, seçmeli büyük veri erişimi ve makinece okunabilir veri anlamı birbirinden farklı sözleşmeler. [S25], [S26], [S28], [S31]–[S34] | Tek bir dosyayı veya güzel 3B görünümü bütün mühendislik verisinin yerine koyma. |

Ürün sayfalarında belirtilen hızlar, doğruluklar ve mevzuat uyumu KentOS için
kanıt değildir. Açık kaynak incelemek de doğrudan kod kopyalama veya yeni
bağımlılık ekleme kararı değildir; lisans ve bakım değerlendirmesi uygulama
tasarımında yapılır.

## Koddan doğrulanan mevcut temel

Bağlantılar yukarıdaki sabit commit'e gider. Satır, işlevin veya ilgili veri
modelinin başlangıcını gösterir; çalışma alanında başka ajanın değişmekte olan
satırları bu kanıta karıştırılmamıştır. “Sınır”, belirtilen yolun sınırıdır;
bütün depoda benzer hiçbir iş bulunmadığı iddiası değildir.

| Kanıt | Okunan kaynak ve gözlenen davranış / sınır |
| --- | --- |
| K01 | [module_surfaces.rs][K01]: Harita yüzeyi metre, gerçek koordinat, kaynaklar, ölçme ve topoloji sunuyor; GIS'in zaman/senaryo/tematik yüzeyinden farklı. Yeni araçların nereye geleceği bu ayrımdan tasarlanmalı. |
| K02 | [document.rs — CadWork][K02] ve [DocumentSnapshotV2][K03]: Mimari/Harita işi ve proje ayarları kalıcı. Snapshot içinde ayrı bir ölçüm kampanyası veya düzenlenebilir mühendislik yüzeyi koleksiyonu tanımlı değil. |
| K04 | [crs/operation.rs][K04], `operation_with`: geoit ve hız ızgarası adımlarını da içeren işlem açıklaması mevcut. “Düşey dönüşüm hiç yok” diye yeniden iş açılmamalı. |
| K05 | [crs/geoid.rs][K05], `NodeGrid`, `read_gtx`, `transform_point`: geoit N, ENU hız, epok ve kapsam dışı retleri var. Resmî bir ızgaranın temini/kullanım hakkı bundan farklı bir konu. |
| K06 | [crs/ground.rs][K06], `grid_factor`, `point_scale`, `line_factors`, `ground_measures`: projeksiyon ve yer indirgemesi mevcut. Ortak kalite/sonuç kaydına bağlanması ve UX tutarlılığı incelenecek. |
| K07 | [wgpu/lib.rs][K07] ve [styled/gpu.rs][K08]: CPU f64; GPU'da yerel orijin ve yüksek/düşük f32 parçaları mevcut. Hassasiyet çözümü sıfırdan eklenmeyecek; yeni 3B/veri yolları bu değişmezi koruyacak. |
| K09 | [formats.rs — GnssPoint][K09] ve [gnss/nmea.rs][K10]: zaman, fix, uydu, HDOP, geoit ve yükseklikler okunabiliyor; RTK sabit/kayan ayrımı var. Bu sözleşme ham GNSS gözlemi, baz vektörü ve tam kovaryans modeli değil. |
| K11 | [fieldbook/mod.rs][K11]: editör durumu uygulama açıkken tutuluyor. [survey_points.rs][K12], `new_objects`: hesap sonucu genel Point ve Ad/Tür/Z özniteliklerine yazılıyor; bunlar kalıcı ölçüm kampanyasının yerine geçmiyor. |
| K13 | [adjust/horizontal.rs][K13], `KnownPoint`, `NetRow`, `NetworkInput`: mevcut yatay ağ doğrultu/mesafe modeli. [adjust/mod.rs][K14] 1.500 bilinmeyen sınırı koyuyor; [linalg.rs][K15] yoğun normal matris/Cholesky kullanıyor. Artık, doğruluk ve elips temeli zaten var. |
| K16 | [edge_shift.rs][K16]: hedef alanla kenar kaydırma var; yaylı kenar/komşu ve çok parçalı nesne açık ret kapsamı. Genel eğrisel/ilişkili harita tasarımı bu sınırlı işlemle tamamlanmış sayılmaz. |
| K17 | [topology_rules/mod.rs][K17]: 13 kural ve uzamsal dizin var. [incremental.rs][K18], `recheck_watched`: etkilenen kapsamı yeniden denetleme ve durdurma desteği de var. Yeni iş “topoloji ekle” değildir. |
| K19 | [parcels.rs][K19], `base`, `number_of`: parsel genel polygon ve altı öznitelikle üretiliyor; verilen yinelenen numara uyarıyla kabul edilebiliyor. Kalıcı hukuki kayıt, ortak sınır ve hak modeli bu yoldan çıkarılamaz. |
| K20 | [native/style/system.rs][K20]: masaüstü MPYY'yi içeren gömülü stil kitaplığını okuyor. Bu, tipli plan kararları ve PlanGML profil doğrulayıcısının bulunduğunu göstermez. |
| K21 | [scenarios_edit.rs][K21]: kaynak katmanlara `replaces` bağıyla senaryo kopyası ve tek adımda uygulama var. Mevcut Harita yüzeyi senaryo hücresini göstermiyor; GIS senaryo altyapısı tekrar yazılmayacak. |
| K22 | [rasters_georef.rs][K22], `fit`, `prepare`, `validate/plan/execute`: oturtma ve hazırlama mevcut. [STAC modülü][K23] katalog, tarih, erişim ve hazırlama; [COG yazımı][K24] karoları seçmeli erişime uygun yerleştirme sağlıyor. |
| K25 | [pointcloud/ops/mod.rs][K25], [ground.rs][K26] ve [query.rs][K27]: akan kayıt işlemleri, SMRF zemin sınıflama ve kaynak kayıt bilgisini sorgulama var. Bunlar kayıt/şerit dengelemesi veya semantik nesne çıkarımı paketi değil. |
| K28 | [delaunay.rs][K28]: exact yön/incircle predicate ve half-edge temeli var. [raster/contours.rs][K29] DEM'den marching squares eğrisi üretiyor. Kırık hatlı, tariften yeniden kurulan mühendislik TIN'i ayrı iş. |
| K30 | [cad_meshes.rs][K30]: UGRID/NetCDF mesh sorgusu, alan istatistiği ve profil var; komutlar salt okunur. Okunabilir mesh ile düzenlenebilir tasarım yüzeyi aynı yetenek değil. |
| K31 | [network.rs][K31]: çizimden türetilen analiz ağı tasarım güzergâhından açıkça ayrılıyor. [LRS çekirdeği][K32] M değerli/yaylı güzergâh sunuyor; bu da düşey kurp ve koridor tasarımı değildir. |
| K33 | [gis_derive.rs][K33] ve [gis_takeback.rs][K34]: kimlik/özetle izlenebilir CAD→GIS türetme ve kontrollü geri alma var. İki tarafta değişmiş kaynak reddediliyor; eğrinin kirişlere dönüşmesinin kaybı bildiriliyor. |
| K35 | [xref.rs][K35]: kaynak özeti ve yüklenmiş içerik korunuyor; kaynak değişikliği sessiz alınmıyor. Dosya bağı yönetimi zaten var. |
| K36 | [atlas.rs][K36], `atlas_plan`, [display/map.rs][K37] ve [pdf/geo.rs][K38]: atlas, koordinat çerçevesi ve coğrafi PDF temeli mevcut. [preflight.rs][K39] bulguları kod, önem ve düzeltmeyle taşıyor. |
| K40 | [processing/lib.rs][K40]: salt okunur girdi → ChangeSet → tek Undo; model birden çok aracı bağlayabiliyor. [server/jobs.rs][K41] lease, fence, iptal, kota ve revizyon korumalı sonuç yazımı içeriyor. |
| K42 | [job_cache.rs][K42]: çıktı önbelleği revizyon, erişim, kullanıcı/gün ve yazılım damgasına bağlı. Genel yeniden üretilebilir mühendislik bağımlılık grafiğinin var olduğu sonucu buradan çıkarılamaz. |
| K43 | [headless/dispatch.rs][K43], [python/lib.rs][K44] ve [mcp/tools.rs][K45]: ortak katalog/işleyici, Python ve MCP temeli mevcut. Her yeni Harita işinin bütün yüzeylerde eksiksiz olması ayrıca doğrulanmalı. |

## 20 ana geliştirme maddesi

### MAP-01 — Harita işini kaynak, tasarım, denetim ve teslim etrafında düzenle [ ]

**Öncelik:** P0. **Kod dayanağı:** [K01], [K02], [K03].
**Araştırma:** Netcad'in uzmanlık modülleri ve OpenCities'in şema yaklaşımı,
tek bir kalabalık CAD şeridinin bütün iş akışını anlatmaya yetmediğini
gösteriyor. [Netcad GIS][S01], [OpenCities Map][S10]

- Harita projesine anlaşılır bir iş yapısı getir: ölçüm kampanyaları,
  referans kaynaklar, çalışma verisi, tasarımlar, kontrol sonuçları ve teslim
  paketleri. Bunlar dosya uzantısına göre dağılmış pencerelerden erişilebilir
  proje öğelerine dönüşsün; mevcut Katmanlar/Kaynaklar/İşlemler korunarak bağlansın.
- Kaynağı, kaynaktan türetilmiş nesneyi ve kullanıcının bağımsız çizimini
  özelliklerde ayır. Nesne kimliği, kaynak revizyonu, üretim işlemi ve güncellik
  bilgisi birlikte erişilsin. Her geometriyi yeni özel entity türüne çevirmek
  yerine hangi anlamın sözleşme/ilişki/katman profilinde tutulacağı tasarlansın.
- Nokta, yüzey, plan alanı veya altyapı öğesi seçildiğinde yalnız ilgili
  bağlamsal araçlar gelsin. Ağır toplu araçlar İşlemler'de kalsın; şeritte işe
  giriş ve sık kullanılan düzenlemeler yer alsın. Araç arama aynı kayıtları kullansın.
- Tipli ölçüm/plan/varlık katmanları tür ve alan kurallarını uygulasın; serbest
  CAD çalışma katmanları korunabilsin. Bilinmeyen kaynak veya eksik CRS için
  kullanıcıyı her adımda tekrar sorgulayan bir proje akışı tasarlanmasın.
- İşin durumu “taslak / denetlenecek / onaylı teslim revizyonu” gibi açık
  kapsamla tutulabilsin. Teknik kontrolü geçen sonuç otomatik kurum onayı almasın.

**CBS ortaklığı:** kaynak kimliği, tipli veri profili, güncellik ve kontrol
sonucu ortak sözleşmedir. Harita'nın CAD çizim araçları ve GIS'in tematik/
senaryo yüzeyi kendi programında kalır; ortaklık proje türünü değiştirmez.

**Kabul:** aynı projede GNSS kaydı, ortofoto, CAD referansı ve tasarım yüzeyi
eklendiğinde her nesnenin kaynağı bulunabilsin. Kaynak taşınınca tek yerden
yeniden bağlansın; güncel olmayan türevler gösterilsin. Kaydet–aç ve salt
okunur kullanıcı aynı ilişkiyi korusun; mevcut Mimari/GIS yüzeyleri değişmesin.

**6 Kasım 2026 — MAP-01.1 (dal `map-01-is-yapisi`, [ADR 1200](../docs/adr/1200-map-work-structure-and-provenance.md)).**
Kanıtlanan alt maddeler: (1) iş yapısı — `settings.mapWork` (`.kcad` şema 188): altı türde öğe
(kampanya, referans, çalışma, tasarım, denetim, teslim), katmanları ve varsa dosyası (SHA-256 revizyonu); masaüstünde
yalnız Harita'da Harita işi paneli, Katmanlar/Kaynaklar/İşlemler yerinde. (2) Kaynak / türetilmiş / bağımsız çizim —
anlam katman profilinde, ilişki türetme kaydında (nesne, kaynak öğe, revizyon, işlem), yeni nesne türü yok; Öznitelikler'in
Kaynağı bölümü kimliği, kaynak revizyonunu, işlemi ve güncelliği birlikte gösterir. (5) Durum taslak / denetlenecek /
onaylı teslim revizyonu: ofisin kaydı, kurum onayı değil; güncel olmayan türevi taşıyan öğe onaylanmaz. Kabulden
kanıtlananlar: aynı projede GNSS kampanyası, ortofoto, CAD altlığı ve tasarım yüzeyi; her nesnenin kaynağı bulunur;
kaynağın yeni yeri tek komutla (öğe ve onu gösteren raster/resim tek geri alma adımında) bağlanır; içeriği değişen
kaynağın türevleri “Güncel değil”; kaydet–aç ve salt okunur okuma aynı ilişkiyi verir; Mimari, GIS ve Yol'da panel
ve satırlar yok. `map.work.query` 22, `map.work.edit` 40 ortak durum (bağımsız `scripts/fixtures/map_work_cases.py`).
**Açık:** içe aktarma ve çizim komutlarının türetme kaydını kendiliğinden yazması (bugün `derive` açık komutla), dış
başvuru ve bağlı kaynağın öğeyle aynı yerden yeniden bağlanması, dosyasız öğe revizyonu ve teslim damgası, seçime göre
bağlamsal araçlar (alt madde 3), tipli katman kuralları (alt madde 4), göreli yollar, gerçek kullanıcı projesinde GUI
kabulü. Madde `[ ]` kalır.

**6 Kasım 2026 — MAP-01.2 ([ADR 1201](../docs/adr/1201-map-work-relative-files-relink-and-contextual-tools.md)).**
Kapsam işareti: **yalnız Harita (CAD)** — harita işi `cadWork: map` projesinin ayarıdır; komutlar yalnız Harita'nın
bağlamsal panellerindedir, KentOS GIS/Mimari/Yol sunmaz. **Ortak (Harita + CBS):** göreli yol kuralı, dosya arama
(`links::find`), Paketle ve `cad.assets.check`. Araştırma: AutoCAD `REFPATHTYPE` (varsayılan göreli), QGIS/ArcGIS Pro
göreli kaynak yolu, ArcGIS Pro'nun kırık bağları tek yerden onarması, Civil 3D'nin seçime göre bağlamsal sekmesi ve Launch
Pad'i, veri başvurusunun promote'u; Netcad'in bu konuda resmî belgesi bulunamadı. Düzeltilen hata: harita işi dosyası
yalnız mutlak yol taşıdığından klasörüyle taşınan ya da Paketle'yle gönderilen projede bütün kaynak öğeler “Dosyası yok”
oluyordu. Kanıtlanan alt maddeler: (a) öğe dosyasının göreli yolu (`.kcad` şema 193): kayıtta yazılır, açılışta içeriği
aynıysa alınır, `map.work.query drawing` göreli yolu ve arama yollarını dener (`via`, `at`), Paketle kopyalar,
`cad.assets.check` listeler; (b) tek yerden yeniden bağlama aynı içeriği yükleyen dış başvuruyu da geçirir, ötekini ve
bağlı GeoPackage'ı uyarıyla bırakır; (c) `release` (Bağımsız yap); (d) alt madde 3'ün ilk parçası: Seçim/Nokta/Çizgi/
Alan/Raster bağlamsal sekmelerinde Harita işi paneli (Kaynağını göster, Bağımsız yap; seçimin rolüne göre açık/kapalı) ve
panelde Seçimi türet; sahibin düzeltmesiyle arayüzde “kampanya” yok (Arazi ölçümleri, Altlıklar, Denetimler, Teslimler) ve
panelin üstü tek araç satırı. Ortak durumlar `map.work.query` 27, `map.work.edit` 48 (bağımsız `map_work_cases.py`;
Python koşucusundaki `$tmp:` hatası düzeltildi, 21 eski Python düşüşü kapandı). **Açık:**
içe aktarmanın türetme kaydını kendiliğinden yazması (sahip kararı), bağlı GeoPackage'ın geri alınabilir yeniden bağlanması,
nesne türüne göre (yüzey, plan alanı, altyapı) ayrı bağlamsal araçlar, tipli katman kuralları, dosyasız öğe revizyonu.
Madde `[ ]` kalır.

**8 Kasım 2026, üçüncü tur — Dosyasız öğenin içerik revizyonu ve onay damgası ([ADR 2080](../docs/adr/2080-map-work-content-revision-and-approval-stamp.md)).**
Kapsam işareti: **yalnız Harita (CAD)**; nesne özeti Harita + CBS ortak. Araştırma: W3C PROV (revizyon ve türetme),
Git'in içerik adlandırması (aynı içerik aynı özet; ağaç girdileri), Civil 3D veri kısayollarının güncel değil işareti ve
Synchronize'ı, ISO 19650 ortak veri ortamında kapıların ve revizyon değişikliklerinin kaydı (Hong Kong DEVB).
Kanıtlanan:
- dosyası olmayan öğenin (tasarım, teslim) içerik revizyonu `kentos.work-content/1`: tuttuğu nesnelerin özetlerinden,
  okunurken;
- tasarımdan türetme: içerik değişince kayıt güncel değil; tasarımın kendi nesnesi ondan türetilmez (`own_content`);
- onay revizyonu damgalar (`approved`, `.kcad` şema 206); sonra değişen öğe “Onay eskidi”, Yeniden onayla bugünkü
  revizyonu damgalar; onaydan çıkınca damga kalkar; kaydet–aç aynı damgayı korur;
- `map.work.query` 30, `map.work.edit` 54 ortak durum (bağımsız `map_work_cases.py`), Python ve MCP; Harita işi
  panelinde ipucu, hap ve Seçimi türet'te tasarım.

Açık: nesne türüne göre bağlamsal araçlar, tipli katman profili, onaydan sonra hangi nesnelerin değiştiği, içe
aktarmanın kendi kaydı (sahip kararı), güncel olmayan türevin yeniden üretimi. Madde `[ ]` kalır.

**8 Kasım 2026, dördüncü tur — rolüne göre bağlamsal araçlar ([ADR 2480](../docs/adr/2480-contextual-tools-by-object-role.md)).**
Kapsam: **Harita + Yol** (yüzey, altyapı), **Harita** (imar). Araştırma: Civil 3D'nin bağlamsal sekmeleri seçili
nesnenin komutlarını taşır. Kanıtlanan: seçimin rolleri (yüzey kaynağı, altyapı ağının parçası, imar planı nesnesi;
hepsi aynı rolü taşıyorsa); şeridin bağlamsal sekmelerinde Yüzey, Altyapı ve İmar panelleri yalnız o rolde; Arazi
yüzeyleri, Pafta eğrileri, Yüzey analizi ve Boru hattı denetimi seçimin kendi yüzeyi ya da ağıyla açılır; masaüstü
testleri ve resimler. Açık: tipli katman profili, onaydan sonra değişen nesneler (şema 207), parsel rolü.

**8 Kasım 2026, beşinci tur — onaydan sonra değişen nesneler ([ADR 2880](../docs/adr/2880-map-work-objects-changed-since-approval.md)).**
Kapsam: **Harita (CAD)**. Araştırma: ArcGIS Pro'nun sürüm farkları (katman başına sayı; eklenen, silinen, güncellenen;
listeden seçme), AutoCAD'in DWG Compare'i. Kanıtlanan: onay dosyasız öğenin nesnelerini özetleriyle tutar
(`approvedObjects`, listenin özeti damgadır, `.kcad` şema 210); onayı eskimiş öğenin `changes`'i eklenen, silinen ve
değişen nesneleri sayar, bugün olanların kimliklerini verir; `map.work.query` 32, `map.work.edit` 55 ortak durum, MCP;
Harita işi panelinde Değişenler satırı onları seçer. Açık: değişenin neyinin değiştiği, silinenin onaylı hâli,
dosyalı öğede nesne başına fark, tipli katman profili.

**9 Kasım 2026, altıncı tur — değişen nesnenin neyinin değiştiği ([ADR 3280](../docs/adr/3280-map-work-changed-object-parts.md)).**
Kapsam: **yalnız Harita (CAD)**. Dayanak: ArcGIS Pro'nun sürüm farkları (güncellenen nesnede öznitelik ve geometri
ayrı). Kanıtlanan: onay her nesnenin dört parçasının (geometri, öznitelik, katman, görünüş) 16 haneli özetini
`approvedParts`'ta tutar (`.kcad` şema 211, bağımsız okuyucu ve yazıcı, 1710 dosya); `map.work.query`'nin `changes`'i
parça sayılarını ve her değişen nesnenin değişen parçalarını söyler; Harita işi'nde ipucu ve durum çubuğu. 90 ortak
durum, sözleşme testi, MCP, masaüstü. Açık: tipli katman profili, silinenin onaylı hâli, değişen özniteliğin adı.

**9 Kasım 2026, yedinci tur — onayın nesnelerin değerlerini tutması ([ADR 3680](../docs/adr/3680-map-work-approved-values.md)).**
Kapsam: **yalnız Harita (CAD)**. Dayanak: ArcGIS Pro'nun arşiv geçmişi (nesnenin her hâli tarih aralığıyla saklanır; eski
hâl saklanmadıkça “ne idi” söylenemez) ve sürüm farkları. Kanıtlanan: onay `approvedValues`'i de yazar (her nesnenin
özetinin alındığı metin; SHA-256'sı özettir; birlikte en çok 4 MiB); `map.work.query`'nin `changes`'inde değişen
özniteliklerin adı, onaylanan ve şimdiki değeri (`attributes`, `attachments`) ve silinen nesnelerin onaylanan hâli
(`removedObjects`); `.kcad` şema 213 (Rust ve bağımsız okuyucu, üç bozuk örnek, 1717 dosya aynı); sözleşme testleri;
edit 57, query 36 bağımsız durum, bağımsız okuyucuyla Python testi, MCP; Harita işi'nde durum çubuğu ve ipucu. Açık:
silineni onaylı hâline geri getirme, geometri farkının çizimde gösterilmesi, tipli katman profili.

**9 Kasım 2026, sekizinci tur — Onaylı hâline getir ([ADR 4080](../docs/adr/4080-map-work-restore-as-approved.md)).**
Kapsam: **yalnız Harita (CAD)**. Dayanak: ArcGIS'in Restore Rows'u (satırları ortak ata sürümünden, nesne kimlikleriyle
geri getirir) ve ADR 0026 (silinen kimlik yeniden oluşturulabilir). Kanıtlanan: yeni komut `map.work.restore`: onaylı
öğenin silinen nesneleri aynı kalıcı kimlikle onaylanan değeriyle yeniden oluşur, değişen ya da başka katmana taşınanlar
onaylanan değerine döner, eklenenler kalır ve sayılır; tek adım, hepsi ya da hiçbiri; `uids` ile yalnız seçilenler;
dört yeni ret kodu (onaylı değil, değerleri yok, onaylı nesne değil, geri getirilecek yok) ve katman denetimleri; 28
bağımsız durum (Rust, Python), bağımsız okuyucuyla Python testi, MCP; Harita işi'nde Değişenler satırında ↺ düğmesi.
Geri gelen nesne türetme kaydında adlıysa kayıt yeniden tamamlanır. Açık: geometri farkının çizimde gösterilmesi, tipli
katman profili, eklenenleri de silen tam onaylı hâl (sahip kararı).

**10 Kasım 2026, dokuzuncu tur — geometrisi değişen nesnenin onaylanan şekli çizimde ([ADR 4480](../docs/adr/4480-map-work-approved-shape-in-the-drawing.md)).**
Kapsam: **yalnız Harita (CAD)**. Dayanak: ArcGIS Pro'nun dal sürümü farklarındaki Change Display görüntüleyicisi
(seçili nesnenin geometrisi haritada Current, Target ya da Common ancestor hâliyle karşılaştırılır). Kanıtlanan:
`map.work.query`'nin değişen nesnesinde geometrisi değiştiyse onaylanan hâli (`approved`, onay değerleri tuttuysa);
Harita işi › Değişenler değişenleri seçerken geometrisi değişenlerin onaylanan şeklini çizimin üstünde temanın uyarı
rengiyle kesik çizgiyle gösterir, seçim durdukça. 2 yeni bağımsız durum (query 38), bağımsız okuyucuyla Python testi,
MCP, masaüstü. Açık: köşe köşe kayma, silinenin şekli, tipli katman profili, eklenenleri de silen tam onaylı hâl
(sahip kararı).

**10 Kasım 2026, onuncu tur — tipli katman profili, köşe köşe kayma ve silinenin şekli ([ADR 4880](../docs/adr/4880-map-work-typed-layer-profile-shift-and-removed-shape.md)).**
Kapsam: **yalnız Harita (CAD)**. Dayanak: BÖHHBÜY katman adı tanımlamaz (Ek-1 detay kodu ve öznitelikleri); Netcad'de
tipli katman bir uzamsal tablodur (kolon, veri türü, gerekli, geometri türü); ArcGIS Pro'nun farklar görünümü silineni de
gösterir ama sayısal kayma vermez. Kanıtlanan: öğenin veri profili (`profile`, `.kcad` şema 247) — `map.work.edit
profile` sınıfların katmanını ve alanlarını ekleyip öğeye katar, öbür katmanlar serbest kalır; sorguda sınıflar,
bulgular, serbest katmanlar; bulgusu olan öğe onaylanmaz (`approval_profile`). Değişen nesnede `shift`: köşe köşe en
büyük kayma, KOH ve kesin Hausdorff uzaklığı (ortak çekirdek); Değişenler silinenlerin şeklini de çizer, kaymaları
tabloda gösterir. 11 yeni bağımsız durum (query 41, edit 65), şema 247 örnekleri, Python, MCP, masaüstü. Açık: öğe
türüne göre önerilen profil, kaymanın resmî değerle karşılaştırılması, eklenenleri de silen tam onaylı hâl (sahip
kararı).

**12 Kasım 2026, on birinci tur — kayma sınırı ve önerilen profil ([ADR 5280](../docs/adr/5280-map-work-shift-limit-and-suggested-profile.md)).**
Kapsam: **yalnız Harita (CAD)**. Dayanak: Yanılma Sınırı Yönetmeliği m. 9(1) tablosu (resim olarak yayımlandı, büyütülüp
okundu; boş hücreler, m. 9(3)), BÖHHBÜY m. 46(1) ve 78(1)(h); öğe türüne göre profil için resmî kural yok, benzer
uygulamada kurum şablonu paylaşılan yerde durur. Kanıtlanan: `map.work.query`'nin `limit`'i (kendi değer, detay konumu,
çizim doğruluğu × ölçek, üretim yöntemi ve ölçek; değerler `catalog/v1/rules/konum-dogrulugu-2022.json`'da; tutmayan
ölçek ve boş hücre `invalid_input`); kaymanın `beyond`'u (eşlenen köşede en büyük köşe kayması, değilse Hausdorff),
`over`'ı, `changes.beyond`, öğenin `why`'ı; sınır içinde olmak teknik hata yargısı değildir. `suggest`: profil sınıfının
`work`'ü öğe türlerini söyler; KentOS'un, çizimin içindeki ve klasördeki (kurumun) profilleri önerir. Masaüstü Harita işi
› Önerilen (tek adımda verir), Kayma sınırı (tabloda Sınır sütunu). 30 yeni bağımsız durum (query 71; değerler betiğe
yönetmelikten ayrıca yazıldı), Python, MCP, masaüstü. Açık: sınırın projede saklanması, m. 11 aplikasyon yanılma sınırı,
nesnenin üretim yöntemi ve m. 9(2) (kurum kodları), eklenenleri de silen tam onaylı hâl (sahip kararı).


### MAP-02 — Hassasiyet, koordinat, epok ve ölçeği tek güvenilir zincire bağla [ ]

**Öncelik:** P0. **Kod dayanağı:** [K04]–[K08], [K09].
**Araştırma:** PROJ düşey ızgara ve zamana bağlı deformasyonu ayrı işlemler
olarak tanımlar; bunlar ekran ölçeği değildir. [PROJ vgridshift][S25],
[PROJ deformation][S26]

- Mevcut geoit/hız ızgarası ve yer–projeksiyon hesabını genişletirken
  işlem kaydına yatay/düşey CRS, eksen/birim, koordinat epoğu, kullanılan
  ızgara özeti/sürümü, kapsam ve doğruluk dayanağını bağla. Uygulamanın
  desteklediği CRS ailesi açık olsun; kayıtlı her EPSG kodu çözülebiliyor varsayılmasın.
- UI, Python, MCP, sorgu, düzenleme ve dışa aktarma aynı koordinat
  sözleşmesini kullansın. Birime çevrilmiş ekran metni yeniden hesap kaynağı
  olmasın. Alan/uzunluk için düzlem, elipsoit veya yer hesabı açıkça seçilsin.
- Model f64, sağlam geometrik predicate ve gerektiğinde kesin kayıtlı sayı
  politikası korunsun. GPU'ya mevcut yerel orijin + hi/lo f32 yolu üzerinden
  gidilsin. Yeni 3B karo, bulut veya seçim yolu büyük koordinatı doğrudan tek
  f32'ye indirip sonra ölçüm sonucu üretmesin.
- Ölçek anlatımını sadeleştir: çizim/pafta ölçeği anotasyonu etkiler; kamera
  zoom'u geometriyi etkilemez; projeksiyon/yer faktörü yalnız tanımlı ölçme
  hesabını etkiler. İçe aktarmadaki birim kararı bir kez uygulansın; ikinci
  kez blok, yazı veya kot ölçeklenmesin. Ayrıntı özelliklerde, günlük kullanımda
  tek anlaşılır özet olsun.
- Izgara bulunamadığında, kapsam dışına çıkıldığında veya epok belirsizken
  “başarılı hassas dönüşüm” sonucu üretilmesin. Önizleme farkları ve nedenleri
  göstersin; kaynak veri üzerine sessiz CRS ataması yapılmasın.

**CBS ortaklığı:** CRS işlemi, ölçüm semantiği, hata/uyarı ve kaynak kaydı
Harita ve GIS'te aynı çekirdekten gelir. GIS ekran etiketi ile CAD gerçek
boylu metin render davranışı birleştirilmez.

**Kabul:** yaklaşık E=500.000/N=4.400.000 m çevresinde milimetrelik fark,
uzak iki bölge, yerel→gerçek koordinat ve epok/geoit örnekleri bağımsız
başvuruyla sınansın. Zoom/pan, render orijini değişimi ve save–reopen ölçüm
sonucunu değiştirmesin. Sayısal bütçe her işlem için tanımlansın; sadece f64
kullanılmış olması doğruluk kanıtı sayılmasın.

**6 Kasım 2026 ilerlemesi ([ADR 1230](../docs/adr/1230-coordinate-chain-epoch-grids-and-budget.md)), madde açık:**
`cad.crs.transform`'un cevabı koordinat zincirini taşır: iki tarafın yatay sistemi (kod, aile, datum, birim, KentOS'un
ve EPSG'nin eksen sırası, WGS 84 datum topluluğunun 2 m'si), düşey sistemi, epoku ve epokun nereden geldiği; okunan
ızgaraların türü, SHA-256'sı, düğüm kutusu ve projenin doğruluğu; her adımın doğruluk dayanağı; `complete`/`limited`
kararı ve nedenleri (`chain_limited` uyarısı); sayısal bütçe (1e-6 m, 1e-9°, 1e-6 m kot). Kayıtta olmayan proje kodu
`unsupported_srid` ile reddedilir. Kanıtlananlar: E=500 000/N=4 400 000'de milimetre, Edirne–Hakkari, yerel → gerçek,
hız ızgarasıyla epok, geoit ve ızgara dışı, tek yanda epok PROJ'a karşı 21 yeni ve 53 genişlemiş ortak durumla
(`crs_chain_cases.py`, `crs_vertical_cases.py`, `geoid_cases.py`); zoom/pan, çizim orijini değişimi ve `.kcad`
kaydet–aç ölçüyü ve İçine tıkla halkasını bit bit değiştirmez (masaüstü `coordinate_chain_tests`); işlem başına bütçe
tablosu ADR 1230 §4'te. Açık: ölçek anlatımının tek özeti ve içe aktarmada birimin bir kez uygulandığının sınaması;
sorgu/düzenleme/dışa aktarmanın aynı zinciri taşıması; önizlemede nokta başına fark; geoit ve hız modelinin doğruluğu;
zamana bağlı Helmert ve resmî TUREF hız alanı; web.

**6 Kasım 2026 — MAP-02.2 ([ADR 1231](../docs/adr/1231-scale-summary-and-crs-factors.md)): ölçek anlatımının tek özeti.**
Kapsam işareti: **Harita + CBS** (Yol da; Mimari'nin yerel projesinde yok). Araştırma: Civil 3D'nin Units and Zone /
Transformation ayrımı ve birleşik çarpanı, Trimble Access'in zemin ölçek çarpanı. Kanıtlanan: durum çubuğunun ölçek
menüsünde (CAD'de çizim ölçeği, CBS'de görünüm ölçeği) **Ölçeklerin özeti ▸** alt menüsü — çizim ölçeği, ekran, ekranın
ortasında projeksiyon ölçeği, yükseklik ve birleşik çarpan (ppm ile), uzunlukların indirilip indirilmediği; satır değeri
panoya kopyalar; zoom yalnız ekran satırını değiştirir. Python/MCP için salt okunur `cad.crs.factors` (24 ortak durum,
PROJ'un `get_factors`'ına karşı 10⁻⁹). Açık: içe aktarmada birimin kot ve iç içe blokta bir kez uygulandığının sınaması,
ölçme pencerelerinin çarpanı bu komuttan okuması, sorgu/düzenleme/dışa aktarmanın aynı zinciri taşıması, nokta başına
fark önizlemesi, geoit/hız modeli doğruluğu, zamana bağlı Helmert.

**8 Kasım 2026, üçüncü tur — İçe aktarmada birim bir kez ([ADR 2100](../docs/adr/2100-import-unit-once-heights-and-raised-blocks.md)).**
Kapsam işareti: **CAD + CBS** (ortak DXF okuyucusu; DWG de ondan geçer). Araştırma: Autodesk DXF Reference'ın INSERT'i
(yerleştirmenin Z'si 30, Z ölçeği 43), ezdxf'in iç içe blok yerleştirmesi (`recursive_decompose`) bağımsız başvuru.
Kanıtlanan:
- milimetre, santimetre, inç, ayak ve metre çizimlerinde (3B çizgi, kotlu nokta, yükseltili çoklu çizgi, daire, yay,
  yazılar, iç içe dönük, ölçekli, yükseltilmiş bloklar, yükseltilmiş düz sembol) her nokta, kot, yarıçap ve yazı boyu
  ezdxf'inki çarpı birim, 1 nm içinde (`dxf_units_once_cases.py`);
- bulunan kusur: tutulan yerleştirmenin yüksekliği ve Z ölçeği yoktu; tanımın içindeki yükseltilmiş yerleştirmenin Z'si
  sessizce düşüyordu. Artık kotlu bloğun yükseltilmiş ya da Z'de ölçeklenmiş yerleştirmesi patlatılır, kotları
  dosyadaki yerinde (KAPI'nin noktası 1,5 değil 101,5); düz sembolün Z'si tanımın içinde de söylenir;
- DXF içe aktar penceresinde not ve resim.

Açık: ölçme pencerelerinin çarpanı `cad.crs.factors`'tan, sorgu/düzenleme/dışa aktarmanın aynı zinciri taşıması, nokta
başına fark önizlemesi, daire/yay/yazının kotu, farklı blok birimiyle kotlu blok, zamana bağlı Helmert. Madde `[ ]` kalır.

**8 Kasım 2026, dördüncü tur — Katmanın koordinatlarını dönüştürmenin önizlemesi ([ADR 2500](../docs/adr/2500-reproject-preview-shifts-and-reasons.md)).**
Kapsam işareti: **Harita + CBS**. Araştırma: IOGP GN7-1 (kullanım alanı kutusu yaklaşık, dönüşüm seçmede alanın veriyle
tutarlılığı), PROJ'un işlem seçimi (nokta işlemin kullanım alanıyla karşılaştırılır), QGIS'in datum dönüşümü penceresi
(adayın doğruluğu ve kullanım alanı). Kanıtlanan:
- `cad.layers.reproject`'in cevabı önizlemedir (plan da): nesne başına ilk noktanın şimdiki ve yeni yeri, kayması,
  noktalarının en küçük ve en büyük kayması; EPSG kullanım alanlarının notları (kaynak sistem, datum dönüşümü, projenin
  sistemi; kutular PROJ'un veritabanından, `fixtures/crs/v1/areas.json`); toplu kayma; Koordinat dönüştür'ün aynı iki
  sistem için zincir kararı. PROJ'a karşı 24 ortak durum (3 yeni), Rust ve Python;
- bulunan kusur: yazı, daire, yay ya da blok içeren katman “sistemin dışında” diye reddediliyordu ve katalog yayların
  çevrildiğini söylüyordu. Artık ret her nedeni sayısıyla söyler, katalog düzeltildi;
- masaüstünde Koordinat sistemi ▸ Dönüştür (eski adı Yeniden izdüşür) önizleme penceresi açar (tablo, uyarılar, Uygula/Vazgeç, retteki nesneleri seç); MCP'de
  plan ve ret.

Açık: ölçme pencerelerinin çarpanı `cad.crs.factors`'tan, Koordinat dönüştür'de nokta başına karar, sorgu/düzenleme/dışa
aktarmanın aynı zinciri taşıması, yazı ve bloğun yeniden izdüşümü, daire/yay/yazının kotu, zamana bağlı Helmert. Madde
`[ ]` kalır.

**9 Kasım 2026, beşinci tur — ölçme çarpanları çizginin kendi yüksekliğinde ([ADR 2900](../docs/adr/2900-survey-factors-at-each-line-s-own-height.md)).**
Kapsam: **CAD + CBS**. Araştırma: NGS'nin SPCS2022 yöntemleri (yükseklik çarpanı R/(R + h), h noktanın elipsoit
yüksekliği). Kanıtlanan: `cad.crs.factors`'ta `heights` (noktaların elipsoit yükseklikleri), `elevations` (çizimin
kotları projenin kotlarıyla ve geoit modeliyle elipsoit yüksekliğine; tahmin yok, `heights_unknown`, `geoid_required`,
`geoid_missing`) ve `lines` (çizginin ölçeği, uçlarının ortalama yüksekliğinde yükseklik çarpanı); 43 ortak durum,
MCP. Kutupsal alım ve `cad.survey.points` her alımı istasyonla noktanın elipsoit yüksekliklerinin ortalamasında
indirir (çekirdeğin `undulations`'ı, PROJ'a karşı üç yeni durum); pencerede h sütunu, çarpanlar komutunkiyle aynı.
Açık: Poligon hesabı ve Aplikasyon'da kotlu çizgi, Koordinat dönüştür'de nokta başına karar, zamana bağlı Helmert.

**9 Kasım 2026, altıncı tur — Aplikasyon'da çizginin kendi yüksekliği ([ADR 3300](../docs/adr/3300-stakeout-lines-at-their-own-height.md)).**
Kapsam: **CAD + CBS**. Dayanak: ADR 2900'ün kuralı (yükseklik çarpanı çizginin elipsoit yüksekliğinde). Kanıtlanan:
çekirdeğin `surveyStakeout`'u istasyonun ve hedeflerin kotlarını ve ayrımlarını alır; kotlu hedefin çizgisi uçlarının
elipsoit yüksekliklerinin ortalamasında, kotsuz hedef ortalamada (`height`); masaüstünde kotlar çizimin noktalarından,
h sütunu ve not. PROJ 9.5.1 ile üç yeni bağımsız durum (eski sayılar aynı), masaüstünde `cad.crs.factors` ile aynı
çarpan. Açık: Poligon'da trigonometrik kotla bacağın yüksekliği, Koordinat dönüştür'de nokta başına karar, zamana bağlı
Helmert.

**9 Kasım 2026, yedinci tur — Koordinat dönüştür'de nokta başına karar ([ADR 3700](../docs/adr/3700-coordinate-transform-point-by-point-areas.md)).**
Kapsam: **CAD + CBS**. Dayanak: IOGP GN 7-1 §5.7 ve §6.5, PROJ'un işlem seçimi (ADR 2500'ün okuması). Kanıtlanan:
`cad.crs.transform`'un `flagged`'i: her nokta kaynak sistemin, datum dönüşümünün ve hedef sistemin kullanım alanına
karşı okunur, dışındaki notlarıyla söylenir, yine dönüştürülür (`outside_area`); kenara 10⁻⁹° yakın nokta kenarda
(Bulunan: PROJ ile KentOS'un ters izdüşümü orta meridyende kenarı farklı okuyordu), aynı kural katmanın dönüştürülmesinde;
dört yeni bağımsız durum, üç üretici aynı kuralı paylaşır (78 durum), bağımsız Python testi, MCP; Koordinat dönüştür
penceresinde tek noktanın uyarısı ve listenin Alan dışı sütunu. Açık: Poligon'da trigonometrik kot, çokgen kullanım
alanları, zamana bağlı Helmert (resmî parametre bekler).

**9 Kasım 2026, sekizinci tur — Poligon hesabında trigonometrik kotlar ([ADR 4100](../docs/adr/4100-traverse-trigonometric-heights.md)).**
Kapsam: **CAD + CBS**. Dayanak: İTÜ Topografya Bölüm 8'in K_B = K_A + i − t + S·cot z + (1 − k)·S²/2r kuralı, Trimble
Access'in düzeltmeler sayfası, KentOS'un k ve 6 371 000 m kuralı (ADR 0169 §3). Kanıtlanan: çekirdeğin `traverse`'ü
başucu açısı, alet ve işaret yüksekliğiyle kot farklarını, kot kapanmasını (uzunluklarla orantılı dağıtılır) ve yeni
noktaların kotlarını verir; uzunluklar projeksiyona indiriliyorsa her kenar uçlarının H + N ortalamasında indirilir;
`cad.survey.points`'in `work.heights`'ı ve `heightMisclosure`'ı; üç bağımsız üreticide dokuz yeni durum (eski sayılar
aynı), bağımsız Python testi, MCP; masaüstünde Kotlar anahtarı, üç sütun, kot alanları, H sütunu ve özet; TG-20
projesinde kenarın çarpanları `cad.crs.factors`'ınkiyle aynı. Açık: karşılıklı başucu açıları, kot kapanması toleransı
(kaynak bekler), çokgen kullanım alanları, zamana bağlı Helmert.

**10 Kasım 2026, dokuzuncu tur — Poligon hesabında karşılıklı başucu açıları ([ADR 4500](../docs/adr/4500-traverse-reciprocal-zenith-angles.md)).**
Kapsam: **CAD + CBS**. Dayanak: Baselga, García-Asenjo ve Garrigues (J. Surv. Eng. 2014): eş zamanlı karşılıklı başucu
gözlemleri kırılma katsayısının en hassas belirlenme yolu, kapalı biçim k = ½ sin Z_A′ + ½ sin Z_B′ + (2R/s) cos((Z_A′ +
Z_B′)/2); İTÜ'nün tek yönlü kuralı (ADR 4100). Kanıtlanan: `heights.back` ile geri nişanlı kenarın kot farkı iki tek
yönlü farkın ortalaması (k düşer); iki nişan aynı iki uç arasındaysa (i = t′, t = i′) çiftin k'sı (`refractions`); tek
yönlü kenarlar proje k'sıyla. Yüksek duyarlıklı başvuruda yeni çağrı (120), `cad.survey.points`'te 5 yeni durum (40),
Python (proje k'sı değişince kotlar aynı), MCP; Poligon hesabı'nda Karşılıklı anahtarı ve üç geri nişan sütunu.
Açık: ölçülen k'nın projeye önerilmesi, kot kapanması toleransı (kaynak bekler), çokgen kullanım alanları, zamana bağlı
Helmert.

**10 Kasım 2026, onuncu tur — EPSG'nin kullanım alanı çokgenleri; ölçülen k ([ADR 4900](../docs/adr/4900-crs-area-polygons-and-measured-refraction.md)).**
Dayanak: EPSG'nin TM30 alanı karadır (Marmara dışarıda), kutusu bütün şerit; EPSG koşulları veriyi değiştirmeden pakete
koymaya izin verir; Netcad'in Projeksiyon Parametreleri kullanım alanı göstermez. Kanıtlanan: kayıttaki 18 sistemin
EPSG çokgenleri (11 alan, v13.106, değiştirilmeden; ED50 / UTM 35N'ninki 1 MB, kutusu okunur) ve noktaların bunlarla
denetlenmesi (`cad.crs.transform`, `cad.layers.reproject`, Koordinat dönüştür); `cad.survey.points`'te çiftlerin k'sının
ortalaması (`refraction`), `cad.settings.set`'in `refraction`'ı, Poligon hesabında Projeye yaz. Bağımsız başvurular,
Python, MCP, masaüstü. Açık: datum dönüşümlerinin çokgeni, atlamalı nivelman, zamana bağlı Helmert'in resmî parametreleri
(sahip/kurum).

**12 Kasım 2026, on birinci tur — datum dönüşümünün alan çokgeni ve haritası; atlamalı nivelman ([ADR 5300](../docs/adr/5300-datum-operation-area-polygon-and-leapfrog-levelling.md)).**
Kapsam: **CAD + CBS**. Dayanak: EPSG'nin dört Türkiye işleminin (1783, 1784, 5260, 5261) kullanımı alan 1237, çokgeni
taşınanla aynı (845 köşe); BÖHHBÜY m. 28(1)(f), 29(1) (atlamalı yöntem için ayrı kural yok); ortadan yöntemde alet
yüksekliği düşer, dengeli nişanda eğrilik ve kırılma götürülür. Kanıtlanan: işlem kaydı alan kodunu taşır, noktalar
datum dönüşümünün alanında 1237'nin çokgeniyle okunur (`cad.crs.transform`, `cad.layers.reproject`, Koordinat
dönüştür), kaydın `area.extent`'i; Proje ayarları › Koordinat sistemi'nde Kullanım alanı haritası (sistemin alanı dolu,
dönüşümün alanı kesikli); `cad.survey.adjust`'un kot ağında `leapfrog` (geri ve ileri nişan, k ile; alet yüksekliği
düşer; çekirdeğin `fieldbook::leapfrog`'u); Kot ağı dengelemesi'nde Atlamalı nivelman tablosu. Bağımsız başvurular
(adjust 11, transform 1 yeni durum), Python, MCP, masaüstü. Açık: kurulumdan kırılma kestirimi, il sınırları, zamana bağlı
Helmert (sahip/kurum).


### MAP-03 — Modern ölçüm kampanyası ve GNSS veri arşivi kur [ ]

**Öncelik:** P0 veri modeli; P1 çevrimdışı işleme. **Kod:** [K09]–[K12], [K03].
**Araştırma:** Civil 3D gözlem/kontrol/ekipman verisini çizimden ayırır;
TBC baz işleme öncesinde oturum, anten ve yörünge seçimlerini ele alır.
[Survey Databases][S08], [GNSS baseline processing][S12]

- Kampanya, oturum, sensör/anten, operatör, zaman aralığı, orijinal veri
  dosyası, koordinat/epok ve kalite kaydını kalıcı modelde tasarla. Ham
  gözlem, sağlayıcının çözümü ve projeye kabul edilen nokta ayrı kimlikler taşısın.
- Mevcut GPX/NMEA okuyucusunu yeniden yazma. Fix/float, uydu/HDOP ve
  yükseklik bilgisini koruyan içe aktarmayı kampanyaya bağla. HDOP'u metre
  cinsinden doğruluk veya “RTK sabit” bilgisini tek başına doğruluk garantisi sayma.
- Modern GNSS için RINEX ve çözüm/baz vektörü değişim profilleri belirle;
  anten yüksekliği/referansı, düzeltme kaynağı, yaş/gecikme, zaman sistemi,
  tam kovaryans ve işleme raporunu taşı. Önce denetlenebilir sonuç alışverişi
  teslim edilsin; PPK/PPP çözücüsü adaptörü ayrı doğruluk/lisans değerlendirmesiyle gelsin.
- Aynı işaretin farklı günlerdeki ölçülerini üstüne yazma. “Son ölçülen”,
  “kabul edilen” ve “dengelemeye giren” çözümler anlaşılır olsun; veri dışlama
  nedeni ve yeniden işleme tarifi saklansın. Kalitesiz ölçüyü kayıttan silmeden dışlayabilsin.
- Canlı RTK/NTRIP ve sensör bağlantısı opsiyonel adaptördür. Önce kayıtlı
  oturum replay'i, kesilen veri, float'a düşüş ve zaman atlaması sınansın;
  gerçek alıcı kapısı açılmadan canlı ürün özelliği teslim edildiği yazılmasın.

**CBS ortaklığı:** kabul edilmiş ölçü noktaları, kalite ve kaynak ilişkileri
GIS'te okunup yetkili formdan incelenebilmeli. GNSS arşivi ve dönüşüm aynı
çekirdektir; GIS'e çizim karnesi penceresi taşımak zorunlu değildir.

**Kabul:** bir noktaya iki oturum ve iki çözüm bağla; anten/epok kararını
değiştirip yeniden üret. Eski rapor korunurken hangi nokta ve yüzeyin
güncelliğini yitirdiği görülsün. Kapat–aç, eksik kaynak ve iptal hiçbir ham
veriyi kaybetmesin. Gerçek donanım kabulü ayrıca beklesin.

**6 Kasım 2026 — MAP-03.1 (dal `map-03-gnss-kampanya`, [ADR 1340](../docs/adr/1340-gnss-campaign-archive.md)), madde açık.**
CAD/GIS işareti: arşivin düzenlenmesi (GNSS arşivi paneli, Ölçüm oturumu ekle, `map.survey.edit`) yalnız KentOS
Harita'nın; kabul edilen noktalar ve kalitesi (Kabul edilen noktalar, Öznitelikler › GNSS ölçümü, `map.survey.query`)
Harita ve GIS'in. Kanıtlanan alt maddeler: (1) kalıcı model `settings.mapSurvey` (`.kcad` şema 194, geçici numara):
arazi ölçümü (harita işi öğesine yalnız kimliğiyle bağlı; epok kararı, hız ızgarası), ölçüm oturumu (işaret, zaman ve
zaman sistemi, alıcı, anten: ARP'ye düşey ya da eğik √(S²−R²)−offset, operatör, orijinal dosya SHA-256'sıyla, ham
ölçümler), çözüm (alıcı, işlenmiş, PPP; çerçeve ve epok, uygulanmış anten yüksekliği, fix, epok/uydu/HDOP, σ, tam
kovaryans, düzeltme kaynağı ve yaşı, işleme raporu, yeniden işleme tarifi), kabul edilen nokta (sonucu ve eski
sonuçları) ve dayanan; ham ölçüm, sağlayıcının çözümü ve kabul edilen nokta ayrı kimliklerdedir. (2) Mevcut GPX/NMEA
okuyucusu yeniden yazılmadan oturuma bağlandı (fix, uydu, HDOP, yükseklikler korunur; HDOP birimsiz, RTK sabit
doğruluk garantisi sayılmaz). (3) RINEX 2.11/3.05/4.00 gözlem başlığı okunur (işaret, alıcı, anten ve DELTA H/E/N,
ilk/son gözlem zamanı ve zaman sistemi, aralık); işlenmiş/PPP çözümü kovaryansı ve raporuyla alınır. (4) Aynı işaretin
günleri ayrı oturumdur; son ölçülen, kabul edilen ve dengelemeye giren ayrı görünür; çözüm nedeniyle silinmeden
dışlanır; anten ya da epok kararı değişince nokta güncel değildir, yeniden üretme eski sonucu korur, nesneyi taşır ve
ona dayanan yüzeyi güncel değil gösterir. (5) Kayıtlı oturum oynatması: kesik satır, RTK sabitten düşüş ve zaman
atlaması sayılır. Kabulden kanıtlananlar: bir noktaya iki oturum ve iki çözüm; anten kararı değişip yeniden üretildi
(eski rapor korundu, yüzey güncel değil); epok kararı hız ızgarasıyla yeniden üretildi, ızgarasız reddedildi;
kapat–aç (`.kcad`), eksik kaynak dosyası ve kapatılan dosya penceresi ham veriyi kaybetmez. `map.survey.query` 22,
`map.survey.edit` 73 ortak durum (bağımsız `scripts/fixtures/map_survey_cases.py`: kurallar ADR'den, RINEX sütunlarla,
NMEA `gnss_nmea_cases.py` ile, projeye taşıma PROJ ile). **Açık:** baz vektörü ve tam kovaryanslı ağ dengelemesi
(`adjust` bugün işarettir), dış merkezli anten indirgemesi ve ANTEX, RINEX gözlemlerinin kendisi, PPK/PPP çözücü
adaptörü, GGA'nın düzeltme yaşı, dayanan kaydının yüzey komutlarınca kendiliğinden yazılması, gerçek kullanıcı
projesinde GUI kabulü, web. Canlı RTK/NTRIP (HYB-24) ertelendi; gerçek alıcı kabulü ayrıca bekler. Madde `[ ]` kalır.

**7 Kasım 2026 — Arşivden GNSS ağı ([ADR 1740](../docs/adr/1740-gnss-network-from-archive.md)), MAP-03.2 ve MAP-05.2
birlikte.** Kapsam: **Harita + CBS** (düzenleme ve pencere Harita'nın; `map.survey.network` Harita ve CBS'nin, salt
okunur). Araştırma:
- NGS'nin GVX 1.0 belgesi: işaretten işarete ECEF vektörü, SD/P korelasyon matrisi, GPS zamanı;
- TBC: dengelenmiş koordinat ek kayıtla son değer olur, karşılaştırma raporu;
- Leica Infinity: önce iç kısıtlı, sonra kısıtlı dengeleme, sonuç “saklanınca” yazılır;
- BÖHHBÜY Madde 15, 20, 22: tek noktaya dayalı serbest dengeleme ve uyuşumsuz baz testi, sonra TUSAGA-Aktif'e dayalı
  dengeleme; C1/C2/C3 baz ve nokta σ sınırları; güven 0,95.

Kanıtlanan alt maddeler:
- **Model:** arşivde baz vektörü (`bz-N`, tam kovaryans, dosyası ve kimliği, dışlama, dengeleme seçimi), bilinen nokta
  (`bn-N`, sabit ya da σ'lı) ve dengeleme kaydı (`da-N`: bazlar, bilinen noktalar, tutulan nokta, çarpan, sınıf, iki
  aşamanın m0'ı ve serbestliği). `.kcad` şema 199; bağımsız okuyucu da.
- **Veri alışverişi:** GVX 1.0 ve KentOS baz metninden içe aktarma.
- **“Dengelemeye giren”:** artık gerçekten dengelemeye giriyor.
- **Kabulden kanıtlanan:** anten ya da epok değil, bir baz dışlanınca ağın noktaları güncel değil, nedeni yazılı.

Ortak durumlar: `map.survey.network` 30, `map.survey.edit`'e 33 yeni (bağımsız `map_survey_network_cases.py`).
**Açık:** GVX oturum çapraz korelasyonları, bilinen noktaların hız ızgarasıyla ölçme epokuna taşınması, arşiv
panelinde bazlar, gerçek kullanıcı projesinde GUI kabulü, web. Madde `[ ]` kalır.

**8 Kasım 2026, üçüncü tur — Ağ ölçme epokunda ([ADR 2120](../docs/adr/2120-network-at-the-measurement-epoch.md)).**
Kapsam işareti: **Harita + CBS** (pencere ve kabul Harita'nın). Araştırma: BÖHHBÜY Madde 15(1)(a) ve (ç), TUREF'in 2005,0
epoku, PROJ deformation, GVX'in GPS zamanı. Kanıtlanan:
- ölçme epoku girdiden ya da bazların gözlem zamanlarının ortasından;
- 2005,0'daki TUSAGA-Aktif/C1 koordinatları arazi ölçümünün hız ızgarasıyla oraya taşınır (`moved`: kaç yıl, doğu,
  kuzey, yukarı kayma); farklı epoklu bilinen noktalar bir arada; ızgarasızken madde iletisiyle ret;
- yeni noktalar karara döner, kabul kaydı ölçme epokunu tutar;
- 36 + 34 ortak durum (PROJ'la bağımsız), Python, MCP; pencerede Ölçme epoku kutusu, özet satırı, Taşınma sütunu.

Açık: bilinen noktanın kendi hızı, oturum başına epok, GVX oturum korelasyonları, arşiv panelinde bazlar, resmî TUREF
hız alanı. Madde `[ ]` kalır.

**8 Kasım 2026, dördüncü tur — Bilinen noktanın kendi hızı ([ADR 2520](../docs/adr/2520-known-point-own-velocity.md)).**
Kapsam işareti: **Harita + CBS**. Araştırma: IERS Conventions (2010) Bölüm 4 §4.1.2 ve (4.13) (istasyon konumu =
referans epokundaki konum + (t − t₀)·hız), BÖHHBÜY 15(1)(a), GVX 1.0'ın SESSION/CCM_BLOCK yapısı (sonraki iş için).
Kanıtlanan:
- bilinen noktanın yer merkezli hızı (VX, VY, VZ, m/yıl; yeni birim `m/yr`), epokuyla; ağ onu ızgaradan önce kullanır,
  `moved[].by` velocity ya da grid. Hız ızgarası olmayan arazi ölçümünde 2005,0'daki TUSAGA-Aktif koordinatlarıyla ağ
  artık dengelenir; yeni noktaların 2005,0 kararına dönmesi yine ızgara ister (söylenir);
- `.kcad` şema 207 (Rust, bağımsız okuyucu, başvuru yazıcısı; örnek ve üç bozuk dosya);
- 41 + 135 ortak durum PROJ'la bağımsız (kendi hızı ızgaranın hızıyken iki yol 0,2 mm içinde aynı), Python, MCP;
  pencerede Hız satırı, özette ve Taşınma sütununda yol.

Açık: GVX oturum korelasyonları (korelasyonlu gözlemde baz testinin kararı), yeni noktaların hızı, doğu/kuzey/yukarı
hız ve PSD, arşiv panelinde bazlar, resmî hız alanı. Madde `[ ]` kalır.

**9 Kasım 2026, beşinci tur — arşiv panelinde bazlar, bilinen noktalar ve dengelemeler ([ADR 2920](../docs/adr/2920-archive-panel-baselines-and-adjustments.md)).**
Kapsam: **Harita**. Araştırma: TBC'de GNSS vektörleri Project Explorer'da seçilen öğelerdir. Kanıtlanan: GNSS arşivi
panelinde Bazlar (uzunluk, σ, dosya, dengelemede/dışlandı), Bilinen noktalar (sabit/ağırlıklı, epok, hız) ve
Dengelemeler (sonradan dışlanan baz ya da bilinen nokta varsa güncel değil); satırlar ilgili noktaları seçer, düğmeler
nedenle dışlar ya da geri alır, dengelemeninki Ağ dengelemesi'ni açar; masaüstü testi ve resimler. Sözleşme değişmedi.
Açık: GVX oturum korelasyonları ve korelasyonlu baz testi, yeni noktaların hızı, bazın haritada çizilmesi.

**9 Kasım 2026, altıncı tur — bazın haritada çizilmesi ([ADR 3320](../docs/adr/3320-gnss-baseline-drawn-on-the-map.md)).**
Kapsam: **Harita**. Dayanak: Trimble Business Center'da vektörler plan görünüşünde iki noktası arasında, okla ve
uzunluğuyla. Kanıtlanan: Bazlar satırı iki ucun kabul noktalarını seçer ve bazı haritada kesikli çizgi, bitişinde ok,
ortasında “bz-N · uzunluk m” olarak bırakır; uçlar noktaların bugünkü yeri; kabul noktası olmayan uç söylenir; İşareti
kaldır ile gider; hiçbir şey yazılmaz. Masaüstü testi ve resimler. Açık: bilinen noktanın kendi yerinden çizim, bütün
ağın görünüşü, GVX korelasyonları, yeni noktaların hızı.

**9 Kasım 2026, yedinci tur — GNSS ağının haritada görünüşü ([ADR 3720](../docs/adr/3720-gnss-network-drawn-on-the-map.md)).**
Kapsam: **Harita**. Dayanak: TBC'nin vektörleri grafik görünümde seçmesi ve devre dışı vektörün dengelemeye girmemesi.
Kanıtlanan: GNSS arşivi › Bazlar'ın Ağı göster düğmesi iki ucu kabul noktası olan bütün bazları haritada birlikte çizer,
dışlananı kırmızı noktalı; uçlar seçilir, çizilemeyenler sayılır, İşareti kaldır hepsini kaldırır; sözleşme değişmedi.
Açık: bilinen noktanın kendi yerinden bazın çizilmesi, GVX oturum korelasyonları, yeni noktaların hızı.

**9 Kasım 2026, sekizinci tur — Bilinen noktanın projedeki kendi yeri ([ADR 4120](../docs/adr/4120-known-point-own-place-in-the-project.md)).**
Kapsam: **Harita**. Dayanak: TBC'de noktanın birden çok koordinatı ve nokta karşılaştırma raporu; Trimble Access'in
ITRF koordinatını işin epokuna taşıması. Kanıtlanan: `map.survey.query`'nin `places`'i her bilinen noktanın projedeki
yerini verir (epoku önce kendi hızıyla ya da hız ızgarasıyla, `moved`; sonra zincir), işaretin kabul noktasına farkını
ya da yeri olmama nedenini; PROJ'la altı yeni bağımsız durum (eski sayılar aynı), bağımsız Python testi, MCP; masaüstünde
bazın kabul noktası olmayan ucu bilinen noktanın yerinden (üçgen, adıyla) çizilir, Ağı göster sekiz bazı birden
gösterir, satırın ipucu yeri ve kaymayı söyler. Açık: kabul noktası farkının kullanıcı toleransı, GVX oturum
korelasyonları, yeni noktaların hızı.

**10 Kasım 2026, dokuzuncu tur — bilinen noktanın kabul noktasına farkı için kullanıcının sınırı ([ADR 4520](../docs/adr/4520-known-place-tolerance.md)).**
Kapsam: **Harita**. Dayanak: TBC'nin nokta karşılaştırma raporu (yatay ve düşey tolerans, aşan çift kırmızı; değerleri
kullanıcı verir). Kanıtlanan: `map.survey.query`'nin `tolerance`'ı (`places` ile): her karşılaştırılan yer yatay
uzaklığını taşır, sınırla `beyond`; değerlendirecek bir şeyi olmayan yer söylenmez; dört ret. 8 yeni bağımsız durum
(36), Python, MCP; GNSS arşivi'nde Kabul farkı sınırı satırı, aşan satır uyarı rengiyle. Açık: sınırların projede
saklanması (şema), GVX oturum korelasyonları, yeni noktaların hızı.

**11 Kasım 2026, onuncu tur — GNSS baz oturumlarının korelasyonları, yeni noktaların hızı, sınırın projede saklanması ([ADR 4920](../docs/adr/4920-gnss-sessions-new-point-velocity-kept-limits.md)).**
Kapsam: **Harita + CBS** (pencere Harita'nın). Araştırma: Netcad önce (wiki açılamadı, TLS; ürün sayfasında GNSS ağı yok),
GVX 1.0 Ek A (dokuz korelasyon satır satır, n(n − 1)/2 blok), korelasyonun ihmali üzerine iki J. Surv. Eng. makalesi,
Baarda/Teunissen'in korelasyonlu w-testi, BÖHHBÜY m. 15, 19, 21 (2025), 22, 103(1)(c), Geçici Madde 2. Kanıtlanan:
- GVX okuyucusu oturumları okur; arşivde baz oturumu `bo-N` (bazları, blokları, dosyası); eksik bloklu oturum saklanır ve
  söylenir, iki vektör anmayan alınmaz; `remove` `bo-N`'i çıkarır, oturumdaki bazı ve dengelemedeki oturumu çıkarmaz;
- `correlations: session`: oturumun dengelemeye giren bazları 3n×3n tam kovaryansıyla; **baz testi kararı:** bazlar kendi
  bileşenleri üzerinde korelasyonlu w-testiyle (w = |Pv|ᵢ/√(PQvvP)ᵢᵢ), sıraya bağlı değil; eksik blok ve pozitif tanımsız
  matris gerekçeli ret; cevap hangi korelasyonun kullanıldığını söyler, dengeleme kaydı oturumları tutar;
- `velocities`: yeni noktaların hızı arazi ölçümünün hız ızgarasından (koordinat zinciriyle bir yıl), ızgaranın adı ve
  SHA-256'sıyla kabul edilen noktada; ızgarasız ret (hız uydurulmaz);
- kabul farkı sınırı kaynağıyla projede (`edit tolerance`), `places` saklı sınırı okur; `.kcad` şema 248 (bağımsız okuyucu,
  başvuru yazıcısı, örnek ve dört bozuk dosya; bilinmeyen sürüm örneği 249);
- bağımsız başvuru (numpy GLS, PROJ): network 54 (13 yeni), edit'in ağ durumları 62 (16 yeni), query 3 yeni; bozma denemesi
  iki değeri yakaladı; Python (bağımsız `.kcad` okuyucusuyla), MCP; masaüstünde Oturum korelasyonları, Yeni noktaların
  hızı, Bazlar'da Oturum, GNSS arşivi'nde Kaynak ve Projeye yaz; resimler `.run/gui-evidence/gnss-oturum-hiz-4920/`.
Açık: bağımsız baz önerisi, oturum bloklarının pencerede gösterilmesi, HGM hız modelinin dosyası (sahibin işi, beklemede),
web (TODOS §0.2). Madde `[ ]` kalır.

**12 Kasım 2026, on birinci tur — oturumun bağımsız bazları ve blokları ([ADR 5320](../docs/adr/5320-independent-baselines-and-session-blocks.md)).**
Kapsam: **Harita + CBS**. Dayanak: BÖHHBÜY'de C1 ağı bağımsız bazlardan, C2/C3 en az iki bağımsız bazla (seçim
yazılmaz); n alıcının oturumunda n − 1 bağımsız baz, bağımlılar dengelemeden çıkarılır (ölçme yazılımı yardımı, GEOG 862).
Kanıtlanan: `map.survey.query`'de oturumdaki bazın `independent`'i (kısadan uzuna yayılan ağaç); `map.survey.edit`
`independent` bağımsızları dengelemeye alır, bağımlıları çıkarır (tek adım); GNSS ağ dengelemesi'nde Bazlar › Bağımsız
sütunu, Oturumlar sekmesi (blokların dokuz korelasyonu) ve Bağımsız bazları seç. Bağımsız başvuru (edit 144), Python,
MCP, masaüstü. Açık: işleme istatistiğiyle seçim, oturumsuz bazların eş zamanlılığı, C2/C3 denetimi; canlı RTK ve gerçek
alıcı (sahip/cihaz).


### MAP-04 — Semantik nesne kataloğu ve kontrollü otomatik harita üretimi sağla [ ]

**Öncelik:** P1. **Kod dayanağı:** [K12], [K20], [K25]–[K27].
**Araştırma:** TBC nokta bulutundan çıkarılan öğeyi kod ve özniteliği olan
nesneye dönüştürüyor; yalnız renklendirme ayrı bir yetenek.
[Point feature extraction][S15], [Scanning and point clouds][S14]

- Yol kenarı, bordür, bina izi, kapı/adres, direk, rögar, vana, ağaç ve
  kontrol noktası gibi belediye varlıkları için sürümlü katalog tanımla:
  kalıcı tür kodu, geometri/Z gereksinimi, zorunlu alan, domain, ilişki,
  sembol ve kalite kuralları. Katalog proje/kurum dosyasında taşınabilsin.
- Mevcut domain/form/profil altyapısını kullan. Katman adı, nesne etiketi ve
  sembol kimliği nesnenin gerçek türünün yerine geçmesin. Aynı varlık birden
  çok kaynakta görüldüğünde eşleme kimliği ve uyuşmazlık kaydı olsun.
- LiDAR/ortofoto destekli yarı otomatik çıkarımı önce aday olarak üret:
  kaynak bölge/kayıt, yöntem/model sürümü, güven/kalite bilgisi, gözden
  geçiren kişi ve düzeltme saklansın. Belirsiz aday sessiz kesin varlığa dönüşmesin.
- Çizgi/alan çıkarımında devamlılık, kesişim, yükseklik sıçraması ve
  örtülmüş bölüm ayrı işaretlensin. “Görüntüde görünmüyor” durumunda varsayılan
  kesin geometri uydurulmasın. Toplu kabul/ret ve kaynağa gitme mümkün olsun.
- Kurum katalog düzenleyicisi örnek nesneyle sonucu önizletsin; katalog
  değişikliği mevcut veri için geçiş raporu üretsin. AI modeli indirme/çalıştırma
  isteğe bağlı, iptal edilebilir ve verinin nereye gittiği anlaşılır olsun.

**CBS ortaklığı:** tür, domain, form, ilişki, varlık kimliği ve çıkarım
inceleme katmanı GIS'te de kullanılacaktır. Harita çizim sunumu ile GIS
tematik gösterimi aynı semantik verinin ayrı temsilleri olur.

**Kabul:** aynı sokağın bulutundan ve ortofotosundan gelen direk/bordür
adaylarını uzlaştır; yinelenen varlığı önle, eksik zorunlu alanı bul,
yanlış sınıfı düzelt. Model/katalog değiştiğinde kabul edilmiş insan
düzeltmeleri korunabilsin; işlemin tamamı bir kez geri alınabilsin.

**6 Kasım 2026 — MAP-04.1 ([ADR 1360](../docs/adr/1360-field-codes-and-kodla-ciz.md)): saha kodları ve Kodla çiz.**
Kapsam işareti: **Harita + CBS** (Mimari ve Yol'da yok). Araştırma: TBC'nin özellik kodu kütüphanesi (FXL, denetim
kodları), Civil 3D'nin açıklama anahtarları, OpenCities Map'in şemalı özellikleri; Netcad'in kod tablosu ve BÖHHBÜY obje
kataloğunun metni bulunamadı. Yeni katalog kurulmadı: veri profilinin sınıflarına saha kodları (`codes`) eklendi, yerleşik
**Harita varlıkları** profili (kontrol noktası, rögar, vana, direk, ağaç, kapı, bordür, yol kenarı, duvar, bina izi, yeşil
alan) geldi; `map.features.code` kodlu noktaları sınıfın katmanına koyar, BRD1/BRD2 gibi dizileri çoklu çizgi, K ile
kapanan alan dizilerini alan yapar (B/K/S denetim kodları). 26 ortak durum (bağımsız `map_features_cases.py`), masaüstü
penceresi ve Profili uygula. Açık: sembol/blok, eğri denetim kodları, iki kaynaktan aday eşleme ve inceleme, AI çıkarım,
katalog değişikliğinin geçiş raporu.

**7 Kasım 2026 — MAP-04.2: iki kaynaktan aday uzlaştırma ([ADR 1760](../docs/adr/1760-asset-candidate-reconciliation.md)).**
Kapsam: **Harita** (pencere ve yazma); komut Python ve MCP'de. Araştırma:
- Esri Detect Feature Changes: arama mesafesiyle eşleme; N, D ve NC işaretleri; sonucun gözden geçirilmesi;
- Esri Detect Objects'in güven puanı ve NMS'i: yineleneni siler; KentOS silmez, işaretler.

Kanıtlanan alt maddeler:
- `map.features.reconcile` nokta ve çizgi adaylarını Harita varlıkları profilinin sınıflarıyla gruplar. Gruplar uyuşan
  (iki kaynak bir sınıfta), tek, çelişen ve zaten var olandır. Yinelenen aday işaretlenir; eksik zorunlu alan bulunur.
- Belirsiz aday sessizce kesin varlığa dönüşmez: tek kaynak kabul ister, çelişki düzeltme ister.
- Kabul edilmiş insan düzeltmeleri korunur: aday `Eşleştirme` (8 Kasım 2026'ya dek `Uzlaştırma`) ile işaretlenir ve bir daha okunmaz. Kabul edilmiş
  varlığın yanındaki yeni aday yeni varlık yapmaz.
- Köken (Kaynaklar, Adaylar, Yayılım, İnceleme) özniteliktedir.
- İşlemin tamamı tek geri alma adımıdır.
- Kabulden kanıtlanan: aynı sokağın LiDAR ve ortofoto adaylarıyla yinelenen önlendi, KapiNo eksiği bulundu, ağaç adayı
  direğe düzeltildi.
- 25 bağımsız durum (`map_features_reconcile_cases.py`); masaüstü Detay eşleştirme (eski adı Adayları uzlaştır; Ölçme › Noktalar).

**Açık:** alan sınıfları, inceleme kaydının özniteliğe değil ayrı kayda yazılması ve katalog geçiş raporu, AI çıkarımı,
pencerede eksik alan girişi, büyük veri. Madde `[ ]` kalır.

**8 Kasım 2026, üçüncü tur — Alan adaylarının örtüşmeyle uzlaştırılması ([ADR 2140](../docs/adr/2140-area-candidates-by-overlap.md)).**
Kapsam işareti: **Harita** (pencere ve yazma); komut Python ve MCP'de. Araştırma: PASCAL VOC'un tespit ölçütü (örtüşme
oranı 0,5'i aşmalı, Everingham ve ark. 2010 §4.4), Esri Compute Accuracy For Object Detection'ın IoU eşiği. Katalog
geçiş raporu `cad.profiles.migrate`'te (plan ile) zaten vardır. Kanıtlanan:
- bina izi ve yeşil alan adayları kesişim/birleşim oranıyla eşlenir (`overlap`, öntanımlı 0,5); en güvenilir iz yazılır
  ve Örtüşme ile işaretlenir;
- var olan binanın üstündeki aday yeni varlık yapmaz; bina/yeşil alan çelişkisi, nokta çizilmiş bina, alan çizilmiş
  direk ayrılır;
- 30 ortak durum (shapely ile bağımsız), Python, MCP; pencerede Yarıçap, örtüşme satırı ve Örtüşme sütunu.

Açık: inceleme kaydının ayrı tutulması, pencerede eksik alan girişi, büyük aday kümesinde dizin, yay uzaklığı, AI
çıkarımı. Madde `[ ]` kalır.

**8 Kasım 2026, dördüncü tur — Alan kuralları ve pencerede alan girişi ([ADR 2540](../docs/adr/2540-reconcile-field-rules-and-entry.md)).**
Kapsam işareti: **Harita** (pencere ve yazma); komut Python ve MCP'de. Araştırma: QGIS'in öznitelik formu kısıtları (sert
kısıt uyulmadıkça kaydettirmez, uymayan alanın yanında neden), KentOS'un alan kuralı (ADR 0199, `check_value`).
Kanıtlanan:
- bulunan kusur: uzlaştırma varlığı sınıf katmanının alan kurallarından geçmeden yazılıyordu (“Atıksu” şebeke
  listesinde yokken yazılırdı, etiket kod yerine kalırdı). Artık adayların ve kararların değerleri katmanın alanlarından
  geçer, kanonik yazılışıyla yazılır; uymayan grubun `invalid`'inde nedeniyle söylenir, grup yazılmaz;
- pencerede Alan gir: eksik ya da kurala uymayan alanların formu, listeli alan listeden seçilir; Alan sütunu ve özet
  nedenleri söyler;
- 35 ortak durum (5 yeni; alanlı sınıf katmanları, profilin uygulanması gibi), Python, MCP.

Açık: inceleme kaydının ayrı tutulması, büyük aday kümesinde dizin, yay uzaklığı, AI çıkarımı. Madde `[ ]` kalır.

**9 Kasım 2026, beşinci tur — büyük aday kümesinde ızgara dizini ([ADR 2940](../docs/adr/2940-reconcile-grid-index.md)).**
Kapsam: **Harita**. Dayanak: CLAUDE.md §6.2; bir çiftin yakınlığı kutularının buluşmasını gerektirir. Kanıtlanan: kutu
ızgarası (her çift bir kez, sol alt köşe kuralı), eşleştirmede yalnız uzanımları buluşan çiftler ve var olan varlığın
ızgaradan aranması; cevap bütün çiftlerinkiyle aynı (35 ortak durum, 3000 kümelik test). Ölçüm (debug, M5): 10 000
kümede 38,2 s'den 0,246 s'ye, 40 000 kümede 1,02 s. Açık: ayrı inceleme kaydı, yaylı aday, sürüm derlemesinde ölçüm.

**9 Kasım 2026, altıncı tur — yaylı aday ([ADR 3340](../docs/adr/3340-reconcile-arc-candidates.md)).** Kapsam:
**Harita**. Dayanak: ArcGIS Pro'nun Densify'ı (yay ölçülmeden önce kendisiyle temsil edilir), DXF'in bulge'ı.
Kanıtlanan: `map.features.reconcile` çoklu çizginin yaylarını yay olarak ölçer: Hausdorff'un noktaları köşeler ve her
yayın sekizde birleri, yaya uzaklık kesin; kutular yayın şişkinliğini tutar; yazılan varlık yayıyla. Başvuruda iki yeni
durum (kirişindeki düz çizgiyle eşleşmeyen yay; köşeleriyle çizilmiş eşiyle uyuşan yay), MCP, masaüstü. Açık: ayrı
inceleme kaydı, sürüm derlemesinde ölçüm, AI çıkarımı.

**9 Kasım 2026, yedinci tur — sürüm derlemesinde ölçüm ([ADR 3740](../docs/adr/3740-reconcile-measured-in-a-release-build.md)).**
Kapsam: **Harita**. Aynı commit ve veriyle debug ve sürüm: 40 000 küme (88 000 aday) 1,042 s ve 0,215 s; 100 000 küme
(220 000 aday) 2,676 s ve 0,567 s; iki derlemede grup sayıları aynı, süre doğrusala yakın. Kod değişmedi. Açık: gerçek
çıkarımın adaylarıyla ölçüm, ayrı inceleme kaydı, AI çıkarımı.

**9 Kasım 2026, sekizinci tur — kararlar ayrı inceleme kaydı olarak ([ADR 4140](../docs/adr/4140-reconcile-decisions-as-review-notes.md)).**
Kapsam: **Harita + CBS**. Dayanak: ArcGIS Data Reviewer'ın sonuç tablosu (nesneden ayrı kayıt: nesnenin kimliği, oturum,
gözden geçiren, tarih) ve hata sonuçlarının yaşam döngüsü. Kanıtlanan: Detay eşleştirmenin tutan her kararı nesneden
ayrı, çözülmüş bir inceleme notudur (yazarı gözden geçiren, zamanı `reviewedAt`, adaya ve varlığa damgalarıyla bağlı,
yapılandırılmış `decision`); varlık `İnceleme` ve `Gözden geçiren` taşımaz; `.kcad` şema 215 (bağımsız yazıcı ve
okuyucu 1727 dosyada uyuşur); 44 bağımsız durum, Python, MCP, masaüstünde İnceleme notları kaydı gösterir. Açık:
kayıtlı kararların yeniden uygulanması ve katalog geçiş raporu, AI çıkarımı ve gerçek çıkarımla ölçüm (dış kaynak).

**10 Kasım 2026, dokuzuncu tur — kayıtlı kararların yeni çıkarıma yeniden uygulanması ([ADR 4540](../docs/adr/4540-reapply-recorded-reconcile-decisions.md)).**
Kapsam: **Harita**. Dayanak: ArcGIS Pro'da hata sonuçlarının yaşam döngüsü (istisna olarak işaretlenen nesne gelecekte
yeni hata olarak işaretlenmez). Kanıtlanan: `reapply` ile yeni çıkarımın kararsız adayı, aynı kaynağın yakınındaki
(komutun gruplama kuralı ve kullanıcının yarıçapı ya da örtüşme oranı) eşleştirilmiş adayının çözülmüş notundaki kararı
alır: en yakını, eşitlikte küçük numaralı not; çalıştırmada verilen karar önce gelir; çıktı `reapplied`, yeni not
önceki notu anar. 48 bağımsız durum (4 yeni), Python, MCP, masaüstünde Önceki kararlar anahtarı ve özeti. Açık: katalog
geçiş raporu, AI çıkarımı ve gerçek çıkarımla ölçüm (dış kaynak).

**11 Kasım 2026, onuncu tur — katalog geçiş raporu ([ADR 4940](../docs/adr/4940-catalog-migration-report.md)).**
Kapsam: **Harita + CBS**. Dayanak: TUCBS GKM §9.3, §14.5, §17, §19 (kalıcı kimlik; değişen ve kalkan öğe kayıtta
kalır), BÖHHBÜY Ek-2 §3.1.1 ve §7; şemalar arası eşlemede önce tür sonra özellik (hale studio), alan tanımlarının ve
satır başına farkın karşılaştırılması (ArcGIS Pro Feature Compare); Netcad wiki sertifika yüzünden açılamadı, VGA'nın
önce/sonra raporu okundu. Kanıtlanan:
- `cad.profiles.compare` (salt okunur): eski ve yeni katalog; her eski sınıf kalıcı kimliğiyle, yoksa saha kodlarıyla
  izlenir (aynı, değişti, yeniden adlandırıldı, bölündü, birleşti, kalktı, yeni); addan ya da konumdan tahmin yok;
- tek hedefe giden sınıfın alanları (kalktı, türü ya da listesi değişti, zorunlu oldu, yeni), değer listelerinin kodları
  (kalktı, kullanımdan kalktı, etiketi değişti, yeni), her satırda çizimin nesneleri ve “karar ister”;
- kabul edilmiş insan düzeltmeleri: Detay eşleştirmenin kayıtlı kararları korunur, sınıfıyla sürer, alanı kalkar,
  sınıfı kalkar ya da bölünür diye satır satır söylenir;
- 21 bağımsız durum (`profile_compare_cases.py`), Python, MCP; masaüstünde Katalog geçiş raporu… (Ölçme › Noktalar ▾,
  CBS Veri › Standart), dört tablo ve Karar isteyenleri seç.

Açık: iki katalog arasında rapordan göç adımları üretip uygulamak (taşıma), AI çıkarımı ve gerçek çıkarımla ölçüm
(sahibin bekleyen işleri). Madde `[ ]` kalır.

**12 Kasım 2026, on birinci tur — Kataloğa taşı ([ADR 5340](../docs/adr/5340-carry-data-between-catalogs.md)).**
Kapsam: **Harita + CBS**. Dayanak: alan eşlemeli ekleme ve alan yeniden düzenleme araçları hedef şemayı korur, satır
satır kodla dağıtım belgelenmemiş; BÖHHBÜY kod göçü için kural koymaz. Kanıtlanan: yeni `cad.profiles.carry` raporun
sınıf izlemesini uygular (aynı, değişen, yeniden adlandırılan, birleşen sınıfın nesneleri yeni sınıfın katmanına; bölünen
sınıfınkiler kendi saha koduyla; kalkan sınıfınkiler yerinde, uyarı `catalog_objects_left`); hedef katman yoksa
alanlarıyla açılır; tek adım, ya hep ya hiç (`layer_locked`, `layer_refused`, `nothing_to_set`); Katalog geçiş raporu'nda
Kataloğa taşı. 26 bağımsız durum, Python, MCP, masaüstü. Açık: kurumun alan ve kod eşlemesi, geometrisi değişen sınıf,
AI çıkarımı (sahip).


### MAP-05 — Üç boyutlu belirsizlik ve büyük ağ kalite yönetimini geliştir [ ]

**Öncelik:** P1. **Kod dayanağı:** [K13]–[K15], [K04]–[K06].
**Araştırma:** TBC ağ sonuçlarında kovaryans/kalite ve yeniden hesap etkisini
gösterir; DynAdjust 3B jeodezik ağlar için incelenebilecek açık referanstır.
[Adjust Network][S13], [DynAdjust][S24]

- Mevcut yatay/kot en küçük kareler ve artık/elips hesaplarını koru.
  Yeni kapsam GNSS baz vektörü, korelasyonlu XYZ/ENU kovaryansı, 3B kontrol
  ve datum kısıtlarıdır. Kaynaktaki belirsizlik ile kullanıcının varsaydığı
  önsel belirsizlik ayrı gösterilsin; bilinmeyen değer sıfır hata olmasın.
- Serbest/kısmen bağlı ağ ve rank eksikliği için açık datum stratejisi
  tasarla. Aykırı gözlem otomatik silinmesin; robust seçenek, ağırlık değişimi,
  test varsayımı ve kullanıcı dışlaması raporda ayırt edilsin.
- Yoğun normal matrisi büyüterek ölçeklemeye çalışma. Seyrek yapı,
  koşulluluk, seçili kovaryans çözümü ve büyük ağın bölümlü işlenmesini
  bağımsız doğruluk ve bellek ölçümüyle değerlendir. Küçük ağda mevcut
  sonuçla eşdeğerlik, büyük ağda kestirilen bellek/CPU sınırı aransın.
- Analiz sonucu önce fark vektörü, artık, kontrol noktası etkisi ve
  güven bölgesiyle gösterilsin. Kullanıcı kabul ettiğinde seçilen çözüm
  yazılsın; bağlı geometri/yüzeyler değişiklik grafiğine girsin.
- Farklı epoklu kampanyalar ve deformasyon izlemede ortak referans ve
  belirsizlik hesaba katılsın. Bir görüntü farkı veya iki XYZ farkı kendiliğinden
  istatistiksel anlamlı deformasyon sayılmasın.

**CBS ortaklığı:** kontrol noktası, artık/fark vektörü, güven bölgesi ve
zaman serisi GIS'te katman/sorgu olarak erişilebilir. Tek dengeleme ve
datum motoru kullanılır; GIS'e ikinci çözücü yazılmaz.

**Kabul:** bağımsız 3B ağ başvurusuyla sabit/ağırlıklı kontrol,
korelasyonlu baz, eksik datum ve aykırı ölçü sınansın. Analiz kaynak veriyi
değiştirmesin; kabul ve Undo bütün etkileri kapsasın. 1.500 bilinmeyeni
aşan hedef veri için gerçek bellek/süre raporu olmadan ölçeklenebilirlik işaretlenmesin.

**6 Kasım 2026 — MAP-05.1 ([ADR 1380](../docs/adr/1380-gnss-baseline-network-adjustment.md)): GNSS baz ağı dengelemesi.**
Kapsam işareti: **Harita + CBS** (Mimari ve Yol'da yok). Araştırma: TBC'nin minimal/tam kısıtlı ağ akışı, χ² ve
referans faktörü, vektör ağırlık ölçeği; GVX; DynAdjust. Kanıtlanan: korelasyonlu ECEF kovaryanslı baz vektörleri
(Cholesky ile korelasyonsuz), sabit ve ağırlıklı 3B kontrol, minimal datum, m0/χ²/Baarda (kaba hata silinmez,
işaretlenir), istasyonların doğu/kuzey/yukarı sapmaları; analiz hiçbir şey yazmaz. `cad.survey.baselines` (25 ortak
durum, numpy/scipy/pyproj bağımsız başvurusu), GNSS baz ağı penceresi. Açık: seyrek çözüm ve büyük ağ ölçümü, robust
kestirim, iç kısıtlı serbest ağ, GVX/SINEX, arşivden ağ kurma, kabul edilen çözümün yazılması, deformasyon.

**7 Kasım 2026 — MAP-05.2: arşivden ağ ve kabul ([ADR 1740](../docs/adr/1740-gnss-network-from-archive.md)).** Kapsam:
**Harita + CBS**. Kanıtlanan:
- **Kaynak ve önsel belirsizlik ayrı:** bilinen noktanın σ'sı kuzey/doğu/yukarı verilir, ECEF'te ilişkili kovaryansa
  döner. Çekirdek tam kovaryanslı ağırlıklı istasyonu öğrendi.
- **İki aşama:** tek noktaya dayalı serbest dengeleme ve bilinen noktalara dayalı dengeleme; her ikisinde χ² ve Baarda.
  Sınıfın güveni varsa (C1: 0,95) test onunla yapılır.
- **Analiz:** fark vektörü (kabul edilmiş noktadan dx, dy, dz) ve güven bölgesi (σ kuzey/doğu/yukarı); kaynak veri
  değişmez.
- **Kabul:** uyuşumsuz ölçü ya da düşen model testiyle reddedilir. Kabulde `da-N`, yeni noktalar ve eski sonucu
  korunarak taşınan noktalar ile ona dayananların güncelliği tek geri alma adımıdır. Aynı ağ ikinci kez kabul edilmez.
- **Sınıf:** BÖHHBÜY C1/C2/C3 baz ve nokta sınırları veri olarak (kural paketi).

Kabulün “kabul ve Undo bütün etkileri kapsasın” satırı kanıtlandı (ortak durumlar ve masaüstü testi). **Açık:** seyrek
çözüm ve 1500 bilinmeyen üstü ölçüm, robust kestirim, Madde 15(1)(c) benzerlik dönüşümü, deformasyon. Madde `[ ]`
kalır.

**8 Kasım 2026, üçüncü tur — Madde 15(1)(c)'nin benzerlik dönüşümü ([ADR 2160](../docs/adr/2160-network-similarity-article-15-1-c.md)).**
Kapsam işareti: **Harita + CBS**. Araştırma: BÖHHBÜY Madde 15(1)(c) ve (d) metni (Çanakkale kopyası, s. 6967), Horn 1987
mutlak yöneltme, Student t. Kanıtlanan:
- üç ya da daha çok bilinen noktada verilen ve serbest koordinatlar arasında 3B benzerlik (Gauss–Newton, kesin en küçük
  kareler);
- ölçeğin t testi 0,95 güvende (çekirdeğe Student t nicemi; scipy'yle 10⁻⁹);
- C1'in |1 − λ| ≤ 3 ppm sınırı kural paketinde veri (sürüm 2); sınıf sonucu ve uyarı;
- 38 ortak durum (Horn ile bağımsız), Python, MCP; pencerede benzerlik satırı ve Artık sütunu.

Açık: ağırlıklı benzerlik, robust kestirim, seyrek çözüm ve büyük ağ, deformasyon. Madde `[ ]` kalır.

**8 Kasım 2026, dördüncü tur — Noktaların güven bölgesi ([ADR 2560](../docs/adr/2560-network-confidence-regions.md)).**
Kapsam işareti: **Harita + CBS**. Araştırma: TBC'nin hata elipsi tanımı (sözlüğün %95 çarpanı 2,1447 yazılmış; dağılımın
değeri √χ²₂ = 2,4477), BÖHHBÜY 15(1)(d). Kanıtlanan:
- çekirdek her istasyonun doğu, kuzey, yukarı kovaryansını verir; `map.survey.network` sabit tutulmayan her işaretin hata
  elipsini (yarı eksenler, yön, kotun aralığı) sınıfın güveninde (yoksa 0,95) yazar; dairede yön verilmez;
- pencerede özet satırı ve Noktalar'da Güven bölgesi sütunu (yön semt olarak);
- 42 ortak durum (1 yeni, 30° dönük sapmalarla), numpy'nin özdeğerleriyle bağımsız; Python, MCP.

Açık: elipslerin çizimde gösterimi, robust kestirim, seyrek çözüm, ağırlıklı benzerlik. Madde `[ ]` kalır.

**9 Kasım 2026, beşinci tur — hata elipsleri çizimde ([ADR 2960](../docs/adr/2960-network-error-ellipses-drawn.md)).**
Kapsam: **Harita**. Dayanak: ADR 2560'ın semti coğrafi kuzeyden, haritanın yukarısı ızgara kuzeyi; aradaki meridyen
yakınsaması `System::true_north`'tan. Kanıtlanan: `map.survey.edit network`'ün `ellipses`'i (katman, büyütme 1–100 000):
ağ kabul edilirken her noktanın hata elipsi aynı adımda, büyük ekseni semt − yakınsama yönünde çizilir, kb-N dayanan
kaydıyla; Ağ dengelemesi'nde Hata elipsleri satırı; 117 ortak durum (4 yeni, yakınsama betikte PROJ'la), MCP, masaüstü
testi ve resimler. Açık: kotun aralığı ve elips etiketi, robust kestirim, seyrek çözüm, ağırlıklı benzerlik.

**9 Kasım 2026, altıncı tur — kot yarı aralığının çubukla gösterimi ([ADR 3360](../docs/adr/3360-network-height-bars-drawn.md)).**
Kapsam: **Harita**. Dayanak: TBC'nin dengeleme resimleri yatay ve düşey hatayı birlikte gösterir. Kanıtlanan:
`ellipses.heights` ile kabul her noktanın kot yarı aralığını elipsle aynı büyütmede, uçlarında çentikli düşey çubuk
olarak çizer, elipslerle aynı dayanan kaydında; cevapta `bars`; Ağ dengelemesi'nde Kot çubuğu kutusu. Yeni bağımsız
durum, MCP, masaüstü. Açık: elipsin etiketi, robust kestirim, seyrek çözüm, ağırlıklı benzerlik.

**9 Kasım 2026, yedinci tur — hata elipslerinin etiketi ([ADR 3760](../docs/adr/3760-network-ellipse-labels.md)).**
Kapsam: **Harita**. Dayanak: TBC'de elipsler hatanın büyüklüğünü ve yönünü gösterir, sayılar raporda okunur; paftada
okunan çizim yazıyı ister. Kanıtlanan: `ellipses.labels` ile kabul her elipsin doğusuna “a 3.0 · b 1.1 mm” (kot
çubuğuyla “· h ±” de) yazar, kâğıtta `labelHeight` mm (verilmezse 2,5) × ölçek paydası / 1000 boyunda, elipslerle aynı
dayanan kaydında; cevapta `labels`; yükseklik 0 reddedilir; Ağ dengelemesi'nde Etiket kutusu. 3 yeni bağımsız durum
(121), MCP, masaüstü ve resimler. Açık: etiketin komşu elipsle çakışınca kaydırılması, robust kestirim, seyrek çözüm,
ağırlıklı benzerlik.

**9 Kasım 2026, sekizinci tur — etiketin boş yere konması ([ADR 4160](../docs/adr/4160-network-ellipse-label-places.md)).**
Kapsam: **Harita**. Dayanak: QGIS'in nokta etiketinin kartografik yerleşimi (sağ üst, sol üst, sağ alt, sol alt, sağ
orta, sol orta, üst, alt; engel nesneler; gerekirse çakışma). Kanıtlanan: elips etiketi önce doğuda; oraya elips, kot
çubuğu ya da önceki etiket düşerse sırayla ilk boş yerde, hiçbiri boş değilse doğuda çakışıyor sayılır; kutu çizimin
yazı tipiyle ölçülür, elips kendi ekseninde birim çembere ölçeklenerek sınanır; cevapta `labelsMoved`, `labelsCrowded`.
fontTools'la ölçen bağımsız başvuruda yeni durum (N1'in etiketi 15 m ötedeki N6 yüzünden sağ üstte), Python, MCP,
masaüstü ve resimler; eski etiket durumları aynı. Açık: robust kestirim, seyrek çözüm, ağırlıklı benzerlik.

**10 Kasım 2026, dokuzuncu tur — GNSS ağının seyrek çözümü ve büyük ağ ölçümü ([ADR 4560](../docs/adr/4560-gnss-network-sparse-solution.md)).**
Kapsam: **Harita + CBS**. Dayanak: FIG 2021'de DynAdjust'ın büyük ağ notu (darboğaz normal matrisin tersi; aşamalı
bloklar), SciPy'nin ters Cuthill–McKee'si, sparseinv'in Takahashi denklemleri. Kanıtlanan: `gnss::adjust` istasyonları
ters Cuthill–McKee sırasına koyar, normal matrisi ve çarpanını zarfında tutar, tersin yalnız okunan girdilerini Takahashi
denklemleriyle hesaplar; 1500 bilinmeyen sınırı kalktı, zarf 30 milyon girdiyle sınırlı; “bağlı değil” adı yoğun
çarpanınkiyle aynı. Ölçüm (M5, sürüm): 2 500 istasyon 0,13 s, 10 000 istasyon 1,5 s, 19 600 istasyon 6,0 s. Bütün GNSS
ortak durumları aynı; 676 istasyonluk ağ numpy'yle (Python), MCP'de ve GNSS baz ağı penceresinde. Açık: bölümlü
dengeleme, düzlem ve nivelman ağlarının seyrek çözümü, robust kestirim, ağırlıklı benzerlik.

**11 Kasım 2026, onuncu tur — GNSS ağının dayanıklı kestirimi ([ADR 4960](../docs/adr/4960-gnss-network-robust-estimation.md)).**
Kapsam: **Harita + CBS**. Dayanak: BÖHHBÜY m. 15, 28, 40, 79 (“uygun test”, 0,95; yöntem adı yok; uyuşumsuz ölçü
yeniden ölçülür), Boz ve Gökalp FIG 2006 (GPS baz bileşenlerinde Huber, Danimarka, IGG-III; c 1,5–2 s0), açık kaynak bir
eklentinin IRLS kodu (bazın tümüne tek çarpan; Huber 1,5, Danimarka 2,0). Kanıtlanan: `cad.survey.baselines`'ın
`robust {method, c}`'si; bazın standart artığı bileşenlerinin |v|/σ'sının en büyüğü (eklentinin q_vv'li biçimi örnek
ağda dörtlü döngüye girdi, ölçüldü); çarpan birikmez, 10⁻⁹'da durur; baz silinmez, cevapta `factor` ve `robust`
(adım, oturdu mu, düşen sayısı). 6 yeni bağımsız durum (31), 64 istasyonluk ağ numpy IRLS'iyle (Python), MCP, GNSS baz
ağı penceresinde Dayanıklı kestirim satırı ve Ağırlık çarpanı sütunu, resimler. Açık: ağırlıklı benzerlik, bölümlü
dengeleme, `map.survey.network` kabulünde ve düzlem/nivelman ağlarında dayanıklı kestirim, IGG-III.

### MAP-06 — Kesin ve ilişkili harita tasarımını doğrudan sahnede yap [ ]

**Öncelik:** P0 temel etkileşim; P1 ileri ilişkiler. **Kod:** [K16], [K06], [K43].
**Araştırma:** QGIS'in gelişmiş çizim kodu açı/mesafe/X/Y/Z/M kısıtlarını
ortak hizalama çağrısında topluyor. Bu, UI ile komutun ayrı matematik
uygulamasını önlemek için somut örnektir. [QGIS gerçek kaynak kodu][S21]

- Mevcut kenetleme, kesin giriş ve kısıt altyapısını Harita'nın gerçek
  koordinatlarına uygula: referans çizgi/kenar, paralellik, diklik, teğet,
  öteleme, hedef kot/eğim ve seçilmiş geometriye bağlı mesafe.
  Giriş her zaman birimini ve referansını anlaşılır göstersin.
- “Şimdi bu değere getir” ile “bu ilişkiyi koru” farklı olsun. Kalıcı
  ilişki kullanıcı kararıyla kurulsun; serbest CAD nesnesi fark etmeden
  mühendislik modelinin bağlı öğesine dönüşmesin.
- Düz kenarla sınırlı mevcut alan/kenar işlemini olduğu gibi koru.
  Eğrisel ve çok parçalı kapsam yeni matematik/kabul işi olarak açılsın;
  yay doğruluğunu düşürüp sessiz kirişlere dönüştürerek çözülmesin.
- Önizleme hareket edecek nesneyi, sabit kalacak referansı, komşu sınır ve
  kot etkisini göstersin. Çelişkide hangi ilişkinin neden çözülemediği
  sahnede bulunsun; otomatik tolerans büyütme veya bağ koparma yapılmasın.
- Tek Enter/sağ tuş Onayla tek işlem, Esc sıfır yazım olsun. Sayısal
  alanlarda yazarken her tuşta bütün çizim hesaplanmasın; yerel taslak ve
  kontrollü önizleme kullanılsın. Araçlar mevcut sağ tuş/Undo sözleşmesini korusun.

**CBS ortaklığı:** kesin çizim yardımcıları ve uygun geometrik ilişkiler
GIS'in tipli katman düzenlemesinde de kullanılmalı. Örneğin bir çizgi
katmanında alan üretmeye çalışan UI/API aynı tür kuralını uygulamalı.

**Kabul:** gerçek koordinatta yaylı bordür/ada kenarı ve bağlı varlık
üzerinde mesafeli düzenleme yap; bağımsız geometri başvurusuyla karşılaştır.
Kaynak kısıtı değiştir, kilitli komşu ve çelişkili ilişkiyi dene. Çift onay,
imleç sıçraması, ölçekten doğan konum değişimi ve kısmi Undo olmamalı.

**Yaylı kenarda paralel kaydırma (6 Kasım 2026, [ADR 1024](../docs/adr/1024-parallel-shift-on-arcs.md)):**
Paralel kaydır artık yaylı kenarı (aynı merkezli yay) ve yay komşusunu (kendi çemberinde) kaydırır; hiçbir yay kirişe
dönmez, hedef alan yaylı durumda ikiye bölmeyle bulunur, düz durum aynen kalır. Harita koordinatında yaylı bordür dahil
12 yeni durum bağımsız mpmath başvurusuyla (50 basamak) sınandı; etkileşim izi ve resim bakıldı. Kalıcı ilişki, ortak
sınır, kot/eğim hedefi ve çok parçalı nesne açık; madde `[ ]` kalır.

**6 Kasım 2026 — Eğimle kot ver ([ADR 1290](../docs/adr/1290-grade-between-vertices.md)).** Kapsam işareti: **CAD (Harita
+ Yol)**. Araştırma: Civil 3D özellik çizgisinin Set Grade/Slope Between Points'i; parselin güzergâhı kendiliğinden
izlemediği (kalıcı ilişki ayrı karardır, ADR 0334 kısıtları). Kanıtlanan: hedef kot/eğim alt maddesi — `cad.entities.grade`
iki köşe arasına bitiş kotu ya da eğimle, yaylı kenarda yay boyunca kot verir (21 ortak durum), pencere Çizgi/Alan
sekmesinde. Formlar sahibin isteğiyle tek etiket sütunlu düzene geçti. Açık: köşeleri sahneden seçmek, kalıcı ilişkiyi
kurmak, ortak sınır, çok parçalı nesne.

**7 Kasım 2026, ikinci tur — Paralel kaydırmada ortak sınır ([ADR 1960](../docs/adr/1960-parallel-shift-shared-boundary.md)).**
Kapsam: **CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi**. Araştırma: Netcad'in Dokunan seçeneği, QGIS
Topological editing, ArcGIS Pro Map Topology (ADR 0160'ın kaydı). Kanıtlanan: `cad.shapes.edit` › `edgeShift` Topolojik
düzenleme açıkken (`topology`) ortak köşe ve kenarı paylaşan komşuları aynı adımda kaydırır; komşu parsel verdiğini
söyler (`neighbours`), iki alanın toplamı korunur; kilitli komşu ayrılır ve söylenir ya da Kilitli komşuda durdur ile
hiçbir şey yazılmaz; harita koordinatında yaylı ortak kenar dahil (50 basamaklı yay başvurusu). Bulunan çekirdek kusuru
(uçları kayan yayın kabarıklığı komşuya gitmiyordu) düzeltildi. Araç önizlemede komşuları ve komşu alanın yeni boyunu
gösterir. Açık: kalıcı ilişki, çok parçalı nesne, köşeyi sahneden seçmek.

**8 Kasım 2026, üçüncü tur — Eğimle kot ver'de aralığın sahneden seçilmesi ([ADR 2180](../docs/adr/2180-grade-range-picked-on-the-drawing.md)).**
Kapsam işareti: **CAD (Harita + Yol)**. Araştırma: Civil 3D'nin Set Grade/Slope Between Points'i noktaları çizimde ister.
Kanıtlanan: Sahneden seç iki tıkla başlangıç ve bitiş köşesini alır (seçim açıklığında en yakın köşe), pencere aralıkla
ve önizlemeyle döner, köşelerin yeri yardım satırında; uzak tıklama söylenir, Esc pencereye döner; komut aynı
(`cad.entities.grade`, numarayla). Açık: seçilen köşelerin sahnede işareti, kalıcı ilişki, çok parçalı nesne.

**8 Kasım 2026, dördüncü tur — Paralel kaydır'da referans ve Bu uzaklığı koru ([ADR 2580](../docs/adr/2580-parallel-shift-reference-and-kept-distance.md)).**
Kapsam işareti: **CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi**. Araştırma: Civil 3D 2026'nın güzergâha bağlı
özellik çizgisi (kendiliğinden güncellenir, bağlıyken doğrudan düzenlenmez), OpenRoads'un öteleme kuralı ve Remove Rules.
Kanıtlanan: kalıcı ilişki alt maddesinin ilk parçası. `cad.shapes.edit` › `edgeShift`'in `reference`'ı kenarı başka bir
nesnenin düz kenarına uzaklıkla getirir (şimdi bu değere getir); `keep` uzaklığı harita bağı olarak yazar (bu ilişkiyi
koru). Sınır kenarı (`boundary`) mimari bağların doğrusal çözümüyle izler, komşular Paralel kaydır'ın kuralıyla uzar ya da
kısalır; dönen referans, kilitli komşu, doğrudan düzenleme ve çelişen iki bağ hiçbir şey yazmadan, yoldaki bağı söyleyerek
reddedilir; `.kcad` şema 208. 22 ortak durum (harita koordinatında, kesirlerle), MCP, masaüstü (Referans R, Koru K, Enter
şimdikini korur) ve resimler. Açık: dönen referansı izleyen bağ, yaylı bağ, ortak sınırlı izleme, çok parçalı nesne,
seçilen köşelerin sahnede işareti.

**9 Kasım 2026, beşinci tur — Eğimle kot ver'de aralığın çizimde işareti ([ADR 2980](../docs/adr/2980-grade-range-marked-on-the-drawing.md)).**
Kapsam: **CAD (Harita + Yol)**. Araştırma: Civil 3D'nin Set Grade/Slope Between Points'i aralığı çizimde iki noktayla
alır. Kanıtlanan: pencere açıkken başlangıç ve bitiş köşeleri Köşe tablosununki gibi halkalanır, aradaki yol (yayı yay
boyunca) vurgu renginde çizilir; Sahneden seç'te bitiş beklenirken yalnız başlangıç; kapanınca kalkar; masaüstü testi ve
resimler. Komut değişmedi. Açık: çok parçalı nesne, dönen ve yaylı referans bağı, yüksek/alçak nokta ekleme.

**9 Kasım 2026, altıncı tur — Eğimle kot ver'de yüksek/alçak nokta ([ADR 3380](../docs/adr/3380-grade-high-low-point.md)).**
Kapsam: **CAD (Harita + Yol)**. Araştırma: Civil 3D'nin Insert High/Low Elevation Point'i (başlangıçtan ileri, bitişten
geri eğim; kesişme yoksa çözüm yok) ve Grading Elevation Editor'ün geri eğimi. Kanıtlanan: `cad.entities.grade`'in
`ahead` ve `back`'i iki eğimin kesiştiği yere köşe ekler (yaylı kenarda iki yarı aynı çemberde, çizgi çoklu çizgi olur;
ara köşeye düşerse eklenmez), noktaya kadar ileri, sonra geri eğimle kot verir; paralel ya da aralık dışı kesişme
`no_intersection`. 14 yeni ortak durum (bağımsız başvuru), Python, MCP, masaüstü (Hedef › Yüksek/alçak nokta, önizlemede
noktanın yeri ve halkası) ve resimler. Açık: çok parçalı nesne, dönen ve yaylı referans bağı, eğimle yükselt/alçalt.

**9 Kasım 2026, yedinci tur — Referanstan kot ver ([ADR 3780](../docs/adr/3780-raise-lower-by-reference.md)).**
Kapsam: **CAD (Harita + Yol)**. Araştırma: Civil 3D'nin Raise/Lower by Reference'ı (referans noktası, çizgi üstünde
nokta, eğim, oran ya da kot farkı; referans etkin kalır) ve Raise/Lower'ı. Kanıtlanan: yeni `cad.entities.raise` köşeye
referansın kotu artı eğim × yatay uzaklık (ya da artı kot farkı) verir, nesnenin öbür bütün kotları (delikler, parçalar)
aynı farkla kayar, kotsuz köşeler kotsuz kalır; tek geri alma adımı. 27 bağımsız durum, Python, MCP (yıkıcı listesinde,
Eğimle kot ver de), masaüstü (Eğimle kot ver › Hedef Referanstan; Hedef ilk satırda; iki tıkla referans ve köşe; referans
sonraki nesne için kalır) ve resimler. Açık: yüzeyden kot alma, çok parçalı nesne, dönen ve yaylı referans bağı.

**9 Kasım 2026, sekizinci tur — Yüzeyden kot ver ([ADR 4180](../docs/adr/4180-elevations-from-surface.md)).**
Kapsam: **CAD (Harita + Yol)**. Araştırma: Civil 3D'nin Elevations From Surface'ı (her köşe yüzeyin kotunu alır; Insert
Intermediate Grade Break Points TIN çizgilerini kestiği yerlere kot noktası ekler; kotlar dinamik değil). Kanıtlanan: yeni
`cad.entities.drape` noktanın, çizginin, çoklu çizginin ve alanın her köşesine (parçalar, delikler) yüzeyin kotunu
verir, dışındaki kendi kotunu korur; `breaks` ile düz kenarlar TIN kenarlarında bölünür (yay, çizgi, ölçülü çizgi
bölünmez); yeni `off_surface`; tek geri alma adımı. Delaunay'ı elle kuran 21 bağımsız durum, Python, MCP (yıkıcı),
masaüstünde Eğimle kot ver › Hedef Yüzeyden ve resimler. Açık: yüzeye göreli kot, çok parçalı nesne, dönen ve yaylı
referans bağı.

**10 Kasım 2026, dokuzuncu tur — Yüzeyden kot ver'de yüzeye göreli kot ve köşe aralığı ([ADR 4580](../docs/adr/4580-drape-relative-height-and-range.md)).**
Kapsam: **CAD (Harita + Yol)**. Araştırma: Civil 3D'nin Set Elevations From Surface'ı (Relative Elevation to Surface
farkı, Partial) ve göreli özellik çizgileri (dinamik; yüzey değişince farkı korur). Kanıtlanan: `cad.entities.drape`'in
`offset`'i alınan her kotu (ara kırık noktaları dahil) yüzeyin kotu artı fark yapar; `range` tek nesnenin köşe aralığına
kot verir, kırık noktası yalnız aradaki kenarlara girer (dış halka; kapanış kenarı, delik, öbür parçalar dışarıda);
yeni `wrong_place` reddi. 34 bağımsız durum (13 yeni), Python, MCP, masaüstünde Kot farkı ve Aralık (Sahneden seç,
çizimde işaret) ve resimler. Açık: yüzeye bağlı (dinamik) kot, çok parçalı nesne, dönen ve yaylı referans bağı.

**11 Kasım 2026, onuncu tur — Kot araçlarında çok parçalı nesne ([ADR 4980](../docs/adr/4980-range-on-any-part-and-ring.md)).**
Kapsam: **CAD (Harita + Yol)**. Araştırma: BÖHHBÜY Ek-2 UVDF'in GRUP tipi ve boşluk alanı; QGIS'in köşe adresi (part,
ring, vertex) ve köşe düzenleyicisinin aralığı; Netcad'in wiki'si TLS hatasıyla okunamadı. Kanıtlanan: çok parçalı nesne
alt maddesinin kot araçlarındaki parçası. `cad.entities.drape`'in `range`'i, `cad.entities.grade` ve `cad.entities.raise`
`part` ile `ring` alır (0 ilk parça ve dış halka, 1'den sonraki parçalar ve delikler); aralık o halkanın köşeleridir (yüksek/alçak
noktanın köşesi o halkaya eklenir; Referanstan'ın köşesi o halkanındır), öbür halkalar olduğu gibi kalır; olmayan parça
ya da delik `wrong_place`. Üç komutta 24 yeni bağımsız durum (43, 43, 34; iki parçalı, delikli alanlar, iki parçalı
çoklu çizgiler), bozma denemesi, Python, MCP, masaüstünde her Hedef'te Halka listesi ve Sahneden seç'in köşe
tıklamasının halkayı seçmesi, çizimde işaret ve resimler. Açık: Paralel kaydır'da çok parçalı nesne (bugün “önce
Parçalara ayır” der), yüzeye bağlı (dinamik) kot, dönen ve yaylı referans bağı.

### MAP-07 — Topolojik üretimi açıklanabilir kalite sürecine dönüştür [ ]

**Öncelik:** P0. **Kod dayanağı:** [K17], [K18], [K19].
**Araştırma:** GRASS temizleme araçlarının sıra ve eşiklerini açık tutar;
kodda birbirini izleyen işlemlerin topolojiyi hangi aşamada kurduğu görülür.
[v.clean belgesi][S22], [v.clean kaynak kodu][S23]

- Mevcut 13 kuralı, artımlı denetimi ve iptal desteğini kullan. Yeni iş;
  kurum/iş profili, bulgunun yaşam döngüsü, ortak sınır düzenlemesinin etkisi
  ve tekrar üretilebilir onarım tarifidir.
- Hata, bilinçli istisna ve henüz değerlendirilmeyen bulgu ayrışsın.
  İstisna nesne kimliği, kural sürümü, gerekçe ve kapsam taşısın; geometri
  değişince istisnanın hâlâ geçerli olup olmadığı yeniden değerlendirilsin.
- CAD yakınlık toleransı, koordinatın depolama hassasiyeti ve kurumun
  kabul eşiği ayrı olsun. Büyük toplu snap/temizleme orijinal ölçüm
  koordinatlarını sessiz yuvarlamasın; taşınan toplam/maksimum mesafe raporlansın.
- Ortak sınırın bir kez düzenlenmesi bütün yetkili komşularda atomik
  uygulansın. Kilitli/yetkisiz komşu, yay, delik, üçlü birleşim ve çoklu
  köşe durumlarında kısmi tutarsız veri yerine açıklanabilir ret/önizleme verilsin.
- Onarımın sırası ve parametreleri kaydedilsin. Önce/sonra farkı, alan
  etkisi, etkilenen varlıklar ve kaynak gözlemden sapma görülsün; toplu
  düzeltme kör bir “hepsini onar” düğmesi olmasın.

**CBS ortaklığı:** kural motoru, bulgu/istisna kaydı, ortak sınır ve toplu
onarım Harita/GIS'te aynıdır. GIS'te de Processing, veri formu ve MCP
üzerinden aynı denetim sonucu erişilir.

**Kabul:** komşu yaylı alanlar, delikli alan, kilitli komşu ve kaynak
değişimiyle artımlı/tam denetim sonuçları eşleşsin. İptal kaynak geometriyi
değiştirmesin. Bir onarım tarifi yeniden açılan projede aynı bulgulara
uygulandığında aynı değişiklik kümesini üretsin.

**İlerleme (6 Kasım 2026, dal `map-07-topoloji-kalite`, [ADR 1260](../docs/adr/1260-topology-quality-review-and-repair-recipe.md)):**
kanıtlanan alt maddeler: bulgunun yaşam döngüsü (`state`: değerlendirilmedi, hata, istisna, yeniden değerlendir) ve
`cad.topology.exceptions`'ın `error`/`reason`/`scope`'u; işaretin nesne kimliği, geometri özeti, kural sürümü
(`ruleDigest`), gerekçesi ve kapsamı, geometri ya da kural değişince düşmesi; kurum/iş kalite profili (ad, depolama
hassasiyeti, kabul eşiği; tolerans hassasiyetin en az iki katı) ve profilin gerekçe istemesi; `cad.topology.repair`
onarım tarifi (adım sırası ve düzeltmesi, adım öncesi yeniden denetim, nesne başına alan önce/sonra, bit bit yerinde
kalan ve taşınan kaynak köşe, en uzak/toplam taşınma, alan farkı, önce/sonra açık bulgu; istisna, kilitli komşu ve kabul
eşiği retleri; tek geri alma adımı); `.kcad` şema 189; masaüstü Durum sütunu, Gerekçe, Hata işaretle, Tarifle
onar ve kural penceresinde profil. Kabulün üç satırı: yaylı komşu, delikli alan ve yeniden okunan komşu ile artımlı/tam
denetim eşitliği (`topology_quality.rs`; kilitli komşu tarif retiyle ortak durumda); iptalin kaynak geometriyi
değiştirmemesi (`topology_repair::tests`); yeniden açılan projede aynı tarifin aynı değişiklik kümesi (ortak durum
`reopen`). **Açık:** ortak sınırın bütün yetkili komşularda atomik düzenlenmesi ve kilitli/yetkisiz komşu, yay, delik,
üçlü birleşim, çoklu köşe için açıklanabilir ret; büyük toplu snap/temizliğin (ADR 0148) taşınma raporu; bağlı kaynak
satırının değiştiği artımlı denetimin uygulama düzeyinde (band) sınanması; GIS Processing/veri formu yolu; GUI'de
gerçek fare/klavye ile tarif akışı kanıtı ve büyük veri ölçümü. Madde açık kalır.

**6 Kasım 2026 — kilitli komşuda durdur ([ADR 1261](../docs/adr/1261-topological-editing-stops-at-a-locked-neighbour.md)).**
Kapsam işareti: **Harita + CBS**. Araştırma: QGIS ve ArcGIS Pro'da topolojik düzenleme yalnız düzenlenebilir katmanları
taşır (kilitli komşu ayrılır). KentOS ikisini de sunar: ilk değer bugünkü ayırma; **Kilitli komşuda durdur** açıkken
tutamaç, Köşe tablosu, Esnet ve `cad.entities.vertex` kilitli komşuyla paylaşılan sınırı hiç yazmaz
(`shared_boundary_locked`). Açık: yetkisiz komşu, önizlemede kilitli komşunun vurgusu, yay/delik/üçlü birleşim.

**6 Kasım 2026 — taşınma raporu ([ADR 1262](../docs/adr/1262-topology-clean-move-report.md)).** Kapsam işareti:
**Harita + CBS**. Araştırma: AutoCAD Map 3D Drawing Cleanup'ın hata listesi ve işaretleri; ArcGIS Integrate'in taşınmayı
raporlamadığı (önce/sonra karşılaştırma önerir). Kanıtlanan: büyük toplu temizliğin taşınma raporu — `cad.topology.clean`
ADR 0148'in temizliğini komut yapar; her taşınma, nesne başına yerinde kalan/taşınan köşe, en uzak ve toplam taşınma,
alan/boy farkı, kabul eşiğini aşan taşınma (yazma reddeder); Taşınma raporu penceresi ve CSV (20 ortak durum, Rust ve
Python). Açık: ortak sınırın atomik düzenlenmesi, taşınmaların sahnede işaretlenmesi, büyük veri ölçümü.

**7 Kasım 2026, ikinci tur — Topoloji denetimi İşlem araç kutusunda ([ADR 1980](../docs/adr/1980-topology-check-in-processing.md)).**
Kapsam: **Harita + Yol + CBS**. Araştırma: GRASS v.clean'in açık sırası, QGIS'in Check validity / Topology Checker'ının
araç kutusundan, modelden ve betikten çalışması. Kanıtlanan: “Topolojiyi kurallarla denetle” İşlem aracı
`cad.topology.check`'in kendi denetimini (`topology_check::check_on`, iptal edilebilir) salt okunur çalıştırır;
bulgular kural, sorun, durum, nesneler, yer, ölçü ve gerekçeyle tabloda, bulgulu nesneler seçili; ortak İşlem
durumları elle hesaplanan bulgularla (doğrudan ve kopya üstünde); masaüstü penceresi. Ortak sınırın atomik düzenlenmesi
yaylı ortak kenar dahil ADR 1960 ile geldi. Açık: veri formu yolu, hata katmanı, taşınmaların sahnede işaretlenmesi,
üçlü birleşim ve çoklu köşe reddi, büyük veri ölçümü.

**8 Kasım 2026, üçüncü tur — bulgular hata katmanında ([ADR 2200](../docs/adr/2200-topology-findings-on-an-error-layer.md)).**
Kapsam: **Harita + Yol + CBS**. Araştırma: QGIS Check validity'nin nokta hata çıktısı, ArcGIS Pro Export Topology
Errors'ın hata sınıfları ve alanları. Kanıtlanan: Topolojiyi kurallarla denetle'de “Bulguları hata katmanına yaz”;
tablodaki her bulgu yerinde halka nokta olarak “Topoloji bulguları”na, kural, sorun, durum, nesnelerin kalıcı
kimlikleri, ölçü, gerekçe ve bulgunun anahtarıyla; tek geri alma adımı. Ortak durum (anahtar Python'da yeniden yazıldı,
topoloji çizimi v2), MCP ve masaüstü. Açık: veri formu yolu, taşınmaların sahnede işaretlenmesi, üçlü birleşim ve
çoklu köşe reddi, büyük veri ölçümü; hata katmanının GeoPackage/PostGIS'e yazılması.

**8 Kasım 2026, dördüncü tur — ortak kenarın ortasındaki köşeler ([ADR 2600](../docs/adr/2600-shared-edge-junctions-and-inner-vertices.md)).**
Kapsam: **CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi**. Araştırma: ArcGIS Pro'nun “topologically connected
edges stretch and remain connected”ı, QGIS'in ortak köşe ve kenarı komşularda da taşıması. Bulunan kusur: Paralel kaydır'ın
ortak sınırı kenarın ortasındaki komşu köşeyi bırakıyordu (üçlü birleşim kırılıyor, komşunun ara köşesi V oluyor, T ile
bağlanan çizgi kopuyordu). Kanıtlanan: kenarın içindeki görünen komşu köşeleri (üçlü birleşim, ara köşe, delik, çizgi ucu,
Noktalar da ile nokta) kenara dik aynı uzaklıkla kayar, `carried` sayısı; kısalan kenarın dışına düşen köşe ve yaylı
kenarın ortasındaki köşe açıklamayla reddedilir; kilitli komşunun köşesi ayrılır ya da durdurur. 21 ortak durum, MCP,
masaüstü ve resimler. Açık: tutamaç ve Esnet'te kenar içindeki köşe, veri formu yolu, taşınmaların sahnede
işaretlenmesi, büyük veri ölçümü.

**9 Kasım 2026, beşinci tur — Paralel kaydır önizlemesinde birlikte kayan komşu köşeler ([ADR 3000](../docs/adr/3000-shift-preview-marks-carried-vertices.md)).**
Kapsam: **CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi**. Kanıtlanan: önizleme, komutun kendi kuralının
yazacağı komşu şekillerinden, yer değiştirecek her komşu köşeyi gideceği yerde bir halkayla işaretler, etiket sayısını
söyler (üçlü birleşimli sahnede dört köşe); test pencereyi bir kez çizip tıklar (eskiden önizleme 0 m'de kalıyordu).
Komut değişmedi. Açık: tutamaç ve Esnet'te kenar içindeki köşe, veri formu yolu, büyük veri ölçümü.

**9 Kasım 2026, altıncı tur — değişen kenarın içindeki komşu köşeler ([ADR 3400](../docs/adr/3400-inner-vertices-follow-a-changed-edge.md)).**
Kapsam: **CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi**. Araştırma: ArcGIS Pro'nun “Stretch topology
proportionately” (bağlı kenarların göreli boyları korunur) ve Edit topological vertices, ArcMap'in orantılı esnetmesi.
Kanıtlanan: tutamaç, Köşe tablosu, Esnet ve köşe komutunda Topolojik düzenleme açıkken ucu taşınan ya da yayı değişen
kenarın içindeki komşu köşeler (üçlü birleşim, T ile bağlanan uç, komşunun ara köşesi, deliğin kenarı, Noktalar da ile
nokta) kenarın aynı kesrine gider; yayı değişen kenarda komşunun kenar parçaları yeni yayın parçası olur; seçimsiz
Esnet'te esnetilen öbür nesnenin T köşesi de taşınır, sınır ayrılmaz; kilitli komşu ADR 2600'deki gibi. 40 ortak durum
(bağımsız başvuru), Python, MCP, masaüstü (tutamaç ve Köşe tablosu, ileti) ve resimler. Açık: Köşe sil'de birleşen
kenarın içindeki köşe, tutamaçla birden çok nesne, veri formu yolu, büyük veri ölçümü.

**9 Kasım 2026, yedinci tur — seçili nesnenin topoloji bulguları ([ADR 3800](../docs/adr/3800-topology-findings-of-the-selected-object.md)).**
Kapsam: **Harita + CBS**. Araştırma: ArcGIS Pro'nun Error Inspector'ı (kural, sınıf, istisna, kapsam süzgeçleri; bulgudan
nesneye) ve QGIS Topology Checker (kurala göre süzgeç; nesnenin formunda hata yok). Kanıtlanan (veri formu yolu):
`cad.topology.check`'in `uids`'i yalnız o nesneleri anan bulguları ve onların sayılarını verir; Öznitelikler'de tek
nesnenin Topoloji bölümü son denetimden okunur (denetlenmedi, bulgu yok, çizim değişti; düğme sekmeyi bulguda açar);
Formla düzenle'nin başında kaydın bulguları. 12 yeni bağımsız durum (35), Python, MCP, masaüstü ve resimler. Açık:
Öznitelikler'den işaretleme, Köşe sil'de birleşen kenarın içindeki köşe, tutamaçla birden çok nesne, büyük veri ölçümü.

**9 Kasım 2026, sekizinci tur — Köşe sil'de birleşen kenarın içindeki komşu köşeler ([ADR 4200](../docs/adr/4200-vertex-delete-carries-inner-vertices.md)).**
Kapsam: **CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi**. Araştırma: ArcGIS Pro'nun “Stretch topology
proportionately”si ve Edit topological vertices (silmenin komşulara yansımasını yazmıyor). Kanıtlanan: Topolojik
düzenleme açıkken Köşe sil iki düz kenarı birleştirince eski kenarların içindeki komşu köşeler (T ile bağlanan uç,
üçlü birleşim, ara köşe, Noktalar da ile nokta) birleşen kenarın, eski kenarların boy payındaki yerine gider; açık
yolun ucu ve yaylı kenar eskisi gibi; kilitli komşu ADR 3400'deki gibi. 6 yeni bağımsız durum (26), Python, MCP,
masaüstü (Köşe tablosunda Kaldır, ileti) ve resimler. Açık: yaylı kenarların birleşmesi, tutamaçla birden çok nesne,
köşenin gidişine ok, Öznitelikler'den işaretleme, büyük veri ölçümü.

**10 Kasım 2026, dokuzuncu tur — bulgunun Öznitelikler'den işaretlenmesi ve çoklu seçimin bulgu sayıları ([ADR 4600](../docs/adr/4600-topology-findings-marked-from-attributes.md)).**
Kapsam: **Harita + CBS**. Araştırma: ArcGIS Pro'nun Error Inspector'ı (Mark as Exception X, Clear Exception E; haritada
açılır menü; nesnenin panelinden yönetim yok). Kanıtlanan: Öznitelikler › Topoloji'de Gerekçe satırı (sekmeninkiyle
aynı) ve her bulgunun durumu açılır listede (Değerlendirilmedi, Hata, İstisna); seçim `cad.topology.exceptions`'la
yazılır, yeniden denetlenir, sekmenin seçimi değişmez; çoklu seçimde bulgular duruma göre sayılır (ortak bulgu bir kez).
Komut değişmedi. Masaüstü testi ve resimler. Açık: köşenin gidişine ok, tutamaçla birden çok nesne, yaylı kenarların
birleşmesi, büyük veri ölçümü.

**11 Kasım 2026, onuncu tur — Köşe sil'de aynı dairenin iki yayı tek yay; köşenin gidişine ok ([ADR 5000](../docs/adr/5000-vertex-delete-joins-arcs-of-one-circle.md)).**
Kapsam: **CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi**. Araştırma: ArcMap parsel kumaşının Merge Courses'u
(yaylar için yarıçap yüzdesi ya da merkez uzaklığı ölçütü; birleşen çizgide komşunun ucu “line point”), ArcGIS Pro'nun
Simplify By Straight Lines And Circular Arcs'ı (yayları birleştirmez); mevzuatta hüküm yok, UVDF'te yay yönü anlamlı.
Kanıtlanan: `cad.entities.vertex`'in `joinArcs`'ı ile aynı yöne dönen, merkezleri ve yarıçapları tolerans içinde iki yay
süpürmeleri toplanarak tek yay olur (büküm (b₁ + b₂)/(1 − b₁b₂)); ayrık, ters yönlü ya da tam daireyi aşan yaylarda kenar
düz ve `arcs_not_joined`; aynı yayları paylaşan komşu Topolojik düzenlemeyle tek yayı alır. Masaüstünde tutamaç menüsü ve
Köşe ekle/sil aracı Topolojik temizlik'in toleransıyla. 8 yeni bağımsız durum (93), çekirdek, Python, MCP, masaüstü ve resimler. Köşe tablosu açıkken tablonun nesnesinin
her kenarında köşelerin gidiş yönüne ok (BÖHHBÜY Ek-3 notu 2: çizgi işaretinin yanı yöne bağlı); masaüstü testi ve
resim. Köşe tablosunda Sil'de silinen dizinin yayları da tek yay olur. Açık: gidiş okunun anahtarı ve ilk/son köşe
rengi, tutamaçla birden çok nesne, büyük veri ölçümü.

### MAP-08 — Sayısal kadastro için kayıt, sınır ve tarihçeyi ayır [ ]

**Öncelik:** P1 teknik veri modeli; resmî işlemler son aşama kapısında.
**Kod:** [K19], [K17], [K09]. **Araştırma:** ArcGIS parsel ağında kayıtlı
ölçü ile geometrik koordinatı ve analiz ile uygulamayı ayırıyor.
[Parcel least squares][S17], [Analyze / apply][S18]

- Mevcut parsel polygonunu ortadan kaldırmadan sayısal parsel modelini
  tasarla: parsel kimliği, kaynak kayıt/belge, sınır ve köşe ilişkisi,
  ölçülmüş/kayıtlı değer, geçerlilik zamanı ve önceki/sonraki nesne bağı.
- Ortak sınır yalnız iki polygonun tesadüfen çakışan koordinatları
  olmasın. Mantıksal sınır kimliği üzerinden komşuluk ve kaynağı izlenebilsin;
  CAD/GIS geometrisi bunun denetlenebilir temsili olsun.
- Geometrik alan, kaynakta yazan alan ve kurumca kabul edilen alan
  farklı değerler olarak kalsın. Bir hesap güncellemesi kayıtlı alanı veya
  belgeyi değiştirmesin. Aynı il/ilçe/mahalle/ada/parsel bağlamında kimlik
  kontrolü tasarlansın; yalnız parsel numarası tekil varsayılmasın.
- Hak, pay, yükümlülük ve belge ilişkileri erişim kontrollü ayrı kayıtlar
  olsun. Kişisel bilgiler geometri dağıtılırken veya AI sorgulanırken
  varsayılan olarak bütün kullanıcılara açılmasın.
- Değişiklik taslağı ile onaylanmış kayıt ayrışsın. Birleştirme/bölme
  geçmişi ve kaynak uyuşmazlığı veri modelinde tasarlanabilir; resmî işlem
  kuralları bu maddenin teknik modeli hazır diye etkinleştirilmez.

**CBS ortaklığı:** parsel kimliği, ortak sınır grafiği, kayıt/hak ilişkisi,
tarihçe ve erişim denetimi GIS'te de kullanılmalı. Aynı belediyede CAD ve
GIS için çelişen iki parsel/hak veritabanı kurulmaz.

**Kabul:** aynı parselin iki farklı ölçüm ve belge revizyonunu tut; bir
sınır güncellendiğinde komşuluk ve geometrik alan değişsin, kaynak belge
değeri değişmesin. Yetkisiz kullanıcı malik/pay verisini sorgu, dışa aktarım
ve MCP ile alamamalı. Kabul resmî tescil uygunluğu iddiası içermez.

**6 Kasım 2026 — Parsel alan denetimi ([ADR 1400](../docs/adr/1400-parcel-area-check-and-identity.md)).** Kapsam işareti:
**Harita + CBS**. Araştırma: Tapu Planlarında Yanılma Sınırının Belirlenmesi Hakkında Yönetmelik (RG 27.09.2022/31966)
Madde 4, 7, 8; Madde 8(2) tablosu üç ikincil kaynaktan (resmî metinle karşılaştırma bekliyor); Netcad'in tapu alanını baz
alan özeti. Kanıtlanan: geometrik ve kayıtlı alan ayrı — `cad.parcels.check` hesap alanını tapu alanıyla (yazıldığı gibi)
karşılaştırır, fark ve yanılma sınırı, dört durum; kimlik İl/İlçe/Mahalle/Ada/Parsel birlikte, yinelenen ve kimliksiz
parsel (21 ortak durum). K19 düzeltildi: `cad.parcels.create` yinelenen numarayı ve sıradaki numarayı adanın içinde arar.
Açık: kalıcı parsel kaydı (belge, geçerlilik, tarihçe), mantıksal ortak sınır, erişim denetimli hak/pay, geçici
koordinatlı yöntem.

**7 Kasım 2026, ikinci tur — Sınır grafiği ([ADR 2000](../docs/adr/2000-parcel-boundary-graph.md)).** Kapsam: **Harita +
CBS** (parsel katmanı olan her proje). Araştırma: ArcGIS parsel ağının parsel, sınır ve köşeyi ayrı öğe tutması.
Kanıtlanan: `cad.parcels.boundaries` parsellerin sınırlarını grafik olarak okur: köşeler (K…), sınırlar (S…: iki
yanındaki parsel, boy, yay), parsellerin sınırları ve komşuları; ortak sınırın yalnız koordinat çakışması olduğu yerler
sorun olarak: komşuda eksik köşe (T birleşimi), 1 µm'den yakın ayrık köşe, bir yanda iki parsel; kimlikler geometriden
türetilir (kalıcı kayıt değil); 24 bağımsız durum (Rust, Python); Parsel alan denetiminden açılan Sınır grafiği
penceresi. Açık: kalıcı parsel kaydı ve sınır kimliği, erişim denetimli hak/pay, sahnede gösterim, yaylı sınırda eksik
köşe.

**8 Kasım 2026, üçüncü tur — sınır grafiği çizimde, yaylı sınırda eksik köşe ([ADR 2220](../docs/adr/2220-boundary-graph-on-the-drawing-and-arc-corners.md)).**
Kapsam: ADR 2000'deki gibi (komut Harita + Yol + CBS + Mimari). Araştırma: QGIS Topology Checker'ın hataları tuvalde
göstermesi, ArcGIS Pro parsel ağının öntanımlı topoloji kuralları, AutoCAD'in kabarıklık tanımı. Kanıtlanan:
`missingVertex` yaylı sınırda da (yayın çemberine 1 µm, kirişin yay yanında; başvuru çemberi uçlardan ve ortadan
mpmath'le bulur), 28 ortak durum, MCP; Sınır grafiği'nde Çizimde göster: sorun halkaları ve adları, K ve S numaraları
ekranda seyreltilerek, çizim değiştikçe yeniden, İşareti kaldır'a dek. Açık: kalıcı parsel kaydı ve sınır kimliği,
tablodaki satırın çizimde vurgulanması, yay ile kiriş uyuşmazlığı, erişim denetimli hak/pay, resmî kapsam.

**8 Kasım 2026, dördüncü tur — yay ile kiriş uyuşmazlığı ([ADR 2620](../docs/adr/2620-boundary-arc-chord-mismatch.md)).**
Kapsam: ADR 2000'deki gibi. Araştırma: ArcGIS Pro parsel ağının örtme, bindirmeme ve boşluksuzluk kuralları, AutoCAD'in
kabarıklık tanımı, dairesel segment. Bulunan açık: aynı iki köşe arasında bir yanda yay, öbür yanda kiriş iki ayrı tek
yanlı sınır sayılıyor, aradaki şerit söylenmiyordu. Kanıtlanan: `arcChord` sorunu (kabarıklıkları farklı iki sınır),
iki sınırın adı, şeridin alanı (segmentlerin işaretli farkı) ve ortadaki ayrılış; pencerede Fark sütunu, çizimde
halka. 4 yeni ortak durum (yayın çemberi mpmath'le), MCP, masaüstü ve resimler. Açık: kalıcı parsel kaydı ve sınır
kimliği, tablodaki satırın çizimde vurgulanması, yayı kirişlerle yaklaşık çizen komşu, erişim denetimli hak/pay.

**9 Kasım 2026, beşinci tur — Sınır grafiği'nde satırın çizimde öne çıkarılması ([ADR 3020](../docs/adr/3020-boundary-graph-row-on-the-drawing.md)).**
Kapsam: ADR 2000'deki gibi. Kanıtlanan: tabloda satıra basılınca seçilir; Çizimde göster satırın yerine gider ve onu
vurgu renginde öne çıkarır (sınır eğrisi boyunca, köşe ve sorun çift halkayla, adıyla), kimliğiyle tutulur ve çizim
değişince yeniden bulunur; masaüstü testi ve resimler. Komut değişmedi. Açık: kalıcı parsel kaydı ve sınır kimliği,
yaklaşık yay, aynı yerdeki sorunların üst üste binen sözleri, erişim denetimli hak/pay.

**9 Kasım 2026, altıncı tur — kirişlerle çizilmiş yay ([ADR 3420](../docs/adr/3420-boundary-arc-drawn-with-chords.md)).**
Kapsam: ADR 2000'deki gibi. Araştırma: ArcGIS Pro'nun Densify'ı (yayın kirişlerle temsili ve en büyük sapma), parsel
ağının örtmeme ve boşluksuzluk kuralları, dairesel segment. Kanıtlanan: `approxArc` sorunu: yay sınırının iki köşesi
arasında, köşeleri yayın üstünde (1 µm'de ya da kullanıcının `arcTolerance`'ında) duran sınır zinciri; şeridin alanı ve en
geniş yeri; zincirin köşeleri ayrıca eksik köşe sayılmaz; yayın kendi parçalarından oluşan zincir yayın bölünmesidir,
eksik köşe kalır. 6 yeni ortak durum (mpmath başvurusu), Python, MCP, masaüstü (uzaklık kutusu, Fark sütunu) ve resimler.
Açık: kalıcı parsel kaydı ve sınır kimliği, aynı yerdeki sözler, zincirin çizimde vurgusu, erişim denetimli hak/pay.

**9 Kasım 2026, yedinci tur — kirişli yayın şeridi, aynı yerdeki sorunlar tek sözde ([ADR 3820](../docs/adr/3820-boundary-graph-strip-and-shared-rings.md)).**
Kapsam: **Harita + CBS**. Araştırma: QGIS'in Point Cluster Renderer'ı (yakın noktalar sayısıyla tek işarette, yerleri
değişmez). Kanıtlanan: Çizimde göster kirişli yayın şeridini (yay ile zincirin arası) soluk tehlike renginde doldurur,
yayı şeridin genişliğine göre ince noktalar (alanı sorununkiyle %1 içinde); ekranda halkası buluşan sorunlar tek halka
ve tek söz olur (“Komşuda eksik köşe (2) · Çakışan kenar”), yakınlaşınca ayrılır. Sözleşme değişmedi; masaüstü testi
ve resimler. Açık: kalıcı parsel kaydı ve sınır kimliği (saklanan veri modeli), erişim denetimli hak/pay.

**9 Kasım 2026, sekizinci tur — Parsel kayıtları: belge, tarihçe ve kalıcı sınır kimliği ([ADR 4220](../docs/adr/4220-parcel-register-documents-and-boundaries.md)).**
Kapsam: **Harita + CBS** (komutlar alanı olan her projede). Araştırma: ArcGIS Pro parsel ağının kayıtları (Created
By Record, Retired By Record, tarihî parsel, kayıt üzerinden soy, Stated Area, komşu kullanmayınca tarihî olan çizgi),
TopoJSON'un ters yay indisi. Kanıtlanan: `.kcad` şema 216'da çizimden ayrı parsel kayıtları (belgeler, sınırlar,
parseller; halka sınır zinciri); `cad.parcels.record` belge yazar (alanlardan parsel, önceki parselleri kapatır,
aynı köşeli ve yaylı kenar aynı sınır, kimsenin kullanmadığı sınır kapanır; 6 yeni ret kodu), `cad.parcels.records`
kayıtları çizimle okur (kayıttaki ve çizimdeki alan, durum, komşular, önceki ve sonraki parseller, sınırın çizili
olup olmadığı). Kabul teknik olarak: aynı parselin iki ölçümü ve belgesi tutulur; sınır taşınınca geometrik alan,
kaydedilince komşuluk değişir, belgenin değeri değişmez. 36 + 22 bağımsız durum, Python, MCP, masaüstü (Parsel alan
denetimi › Parsel kayıtları…) ve resimler. Açık: ifrazda komşunun sınırının bölünmesi, kenarın belgedeki ölçüleri,
belge taslağı ile onaylı kayıt, erişim denetimli hak/pay.

**10 Kasım 2026, dokuzuncu tur — ifrazda komşunun sınırının yeni köşede bölünmesi ([ADR 4620](../docs/adr/4620-subdivision-splits-neighbour-boundary.md)).**
Kapsam: **Harita + CBS**. Araştırma: ArcGIS Pro'nun parseli tarihî yaparken güncel komşuyla paylaşılan çizgiyi bölmesi
(komşu çakışan güncel çizgileri alır, asıl çizgi tarihî) ve Split parcels. Kanıtlanan: `cad.parcels.record`, belgenin
yeni köşeleri (1 µm kuralı) güncel bir komşunun düz sınırının içine düşüp parçalar belgenin sınırlarıysa sınırı böler;
komşunun halkası parçaları sırayla (ters yürüyende ters ve eksi) alır, eski sınır kapanır; cevapta `boundariesSplit`,
`neighbours`. 38 + 23 bağımsız durum (3 yeni, eski ifraz durumu bölmeyle değişti), Python, MCP, masaüstü (planın sözü)
ve resimler. Açık: yaylı sınırın bölünmesi, kenarın belgedeki ölçüleri, belge taslağı ile onaylı kayıt, erişim
denetimli hak/pay.

**11 Kasım 2026, onuncu tur — belge taslağı ve onayı, belgedeki kenar ölçüleri, yaylı sınırın bölünmesi ([ADR 5020](../docs/adr/5020-parcel-document-drafts-lengths-and-arc-split.md)).**
Kapsam: **Harita + CBS**. Dayanak: BÖHHBÜY m. 48(1) (cephe farkı d = 0,05 + 0,001·S m, metinden okundu), PAİY m. 4(1)(a)
(aplikasyon krokisinde kenar ölçüleri), Tapu Plânları Tüzüğü m. 5(2), 10, 11 ve Genelge 2025/4 (kontrol ve onay kurumda;
KentOS onay vermez); ArcGIS Pro'nun COGO ölçü planı (ölçü kenarın, belgenin değeri). Kanıtlanan: `cad.parcels.record`'un
`lengths`'i (ya da alanın Kenar ölçüleri (m)'si) ve `draft`'ı; `cad.parcels.records`'un ölçü satırları (fark, m. 48(1)
sınırı, `overLimit`) ve taslakları; yeni `cad.parcels.approve` (dışarıda verilen onay yazıldığı gibi; taslak sıradaki
numarayla belge olur) ve `cad.parcels.withdraw`; yeni köşe komşunun yaylı sınırının çemberine düşerse yay bölünür;
`.kcad` şema 249. 54 + 26 + 25 + 21 bağımsız durum, bağımsız `.kcad` okuyucusu, Python, MCP, masaüstü (Taslak olarak yaz,
Seçili belge, Sınırlar'da Belgede ve Fark (sınır)) ve resimler. Açık: semt ve yarıçap ölçüleri, ölçülerden alan ve
kapanma, kenar ölçülerinin pencerede girilmesi, erişim denetimli hak/pay.

### MAP-09 — İmarı sembol çiziminden tipli ve denetlenebilir plan modeline taşı [ ]

**Çizim yüzü (16 Aralık 2026):** planın yollarından çizilmesi (yol aksı ve genişliği; kavşak, köşe kırığı ve adalar
kendiliğinden; rol nesnede, katman zorlanmaz), kullanım fırçası, yapılaşma koşulu, parselasyon ve analiz
[imar.md](imar.md)'nin IMAR-* maddeleridir ([ADR 9255](../docs/adr/9255-zoning-plan-drawn-from-its-roads.md)).

**Öncelik:** P1. **Kod dayanağı:** [K20], [K19], [K33].
**Araştırma:** Planet plan verisi/denetimiyle, XPlanung makinece okunur
model ve doğrulama ayrımıyla değerli karşılıklardır. XPlanung Türkiye için
PlanGML şeması değildir. [Planet][S04], [XPlanung FAQ][S20]

- Plan, plan bölgesi, karar/işlev alanı, yapılaşma koşulu, ulaşım/koruma
  sınırı, plan notu ve dayanak belgeyi tipli nesne/ilişki olarak tanımla.
  Mevcut MPYY sembolünü bunlara bağla; renkten veya taramadan anlam tahmin etme.
- Plan seviyesi, sürümü, taslak/onay/yürürlük durumu ve üst/alt plan
  ilişkisi saklansın. Plan değişikliği kaynak revizyona bağlı taslak
  oluştursun; yürürlükteki veriyi doğrudan değiştirmesin.
- Kullanım türü, yoğunluk/kapasite, yükseklik, yapı yaklaşma ve özel
  koşulları birimli alan/domain olarak işle. Uygulanamayan veya bilinmeyen
  değer boş/0 ile aynı sayılmasın; plan notunun hangi alana uygulandığı belli olsun.
- Türkiye PlanGML için yürürlükteki resmî şema ve kurum profilini uygulama
  öncesi edinip sürümünü sabitle. Genel GML okuyucusunu yeniden yazma;
  şema eşleme, kod listesi, plan seviyesi, ilişki ve geometri denetimi ekle.
  Şema doğrulaması ile planlama/mevzuat denetimi ayrı sonuçlar versin.
- Alan sınırı, karar çelişkisi, eksik plan notu, kopuk yol devamlılığı ve
  üst/alt plan tutarsızlığı sahnede bulunabilsin. Kullanıcı bulgudan ilgili
  karar, kaynak belge ve etkilenen alanlara gidebilsin.

**CBS ortaklığı:** plan nesneleri, kod listeleri, durum, not/belge bağı ve
doğrulama zorunlu ortak veridir. GIS sorgu/servis/analiz olarak tüketmeli;
Harita hassas çizim ve plan düzenleme yüzeyini sunmalıdır.

**Kabul:** örnek planı sembol + tipli karar + plan notuyla kur, başka
profilli kaynağı eşle. Sembol değişikliği plan kararını değiştirmesin.
Desteklenen resmî profil için bağımsız doğrulayıcıyla sonuç karşılaştırılsın;
edinilmeyen veya doğrulanmayan profil “uyumlu” diye listelenmesin.

**6 Kasım 2026 — İmar planı denetimi ([ADR 1420](../docs/adr/1420-zoning-plan-typed-check.md)).** Kapsam işareti:
**Harita + CBS**. Araştırma: Bakanlığın plan standartları sayfası (MPYY ekleri, PlanGML doğrulama projesi; XSD
edinilemedi), QGIS planx_mpyy_studio (MPYY 1.1.7 alanları ve denetimleri, ikincil), Netcad Planet, PAİY tanımları.
Kanıtlanan: tipli plan nesneleri — yerleşik `imar-plani` profili (plan sınırı: kademe/durum/sürüm/üst plan/dayanak;
karar alanı: kullanım, nizam, birimli TAKS/KAKS/kat/Hmax/çekme, planda verilmeyen değerler, plan notları; plan notu;
yol aksı) ve `cad.zoning.check` (15 bulgu türü: boş ≠ 0 ≠ verilmeyen, karar çelişkisi, kararsız kısım, plan dışı,
eksik/anılmayan not, üst/alt plan kademesi; 28 ortak durum), pencere Seç ve göster ile sahnede. Açık: resmî şema ve
eşleme, plan değişikliği taslağı, üst plan sınırı kapsaması, yol devamlılığı, sembolün karardan seçilmesi.

**7 Kasım 2026, ikinci tur — Yol devamlılığı ve üst plan kapsaması ([ADR 2020](../docs/adr/2020-zoning-road-continuity-and-upper-plan.md)).**
Kapsam: **Harita + CBS**. Araştırma: MPYY'nin alt kademenin üst kademe içinde olması (ADR 1420'nin kaydı), planx'in yol
sürekliliği denetimi. Kanıtlanan: `cad.zoning.check` iki bulgu türü aldı: `outsideUpper` (alt planın üst planın sınırı
dışındaki parçası, alanıyla) ve `roadGap` (Yollar katmanı varsa yol aksının ne yola ne plan sınırına değen ucu, yeriyle);
ikisi de topoloji çekirdeğinin kurallarıyla; eski çizimlerin bulguları değişmez; 34 bağımsız durum (Rust, Python);
pencerede Üst plan dışına taşma ve Kopuk yol, yol kimliğiyle ve Seç ve göster ile. Açık: resmî şema ve eşleme, plan
değişikliği taslağı, sembolün karardan seçilmesi.

**8 Kasım 2026, üçüncü tur — yola giren karar ([ADR 2240](../docs/adr/2240-zoning-decision-inside-road-width.md)).**
Kapsam: **Harita + CBS**. Araştırma: Planlı Alanlar İmar Yönetmeliği m. 9(1)(b) (yolun genişliği planda yazılandır),
ArcGIS Pro'nun “Must Not Overlap With” kuralı. Kanıtlanan: `cad.zoning.check`'e `roadWidth`: genişliği yazılmış yolun
şeridi (aksın iki yanında yarı genişlik, uçlar düz) yolun planının yol olmayan kararlarıyla çakışmamalı; yolun planı en
uzun kenarının ortasını içine alan en alt kademeli plan; 40 ortak durum, MCP, masaüstü (Yola giren karar, Alan
grubu). Açık: yolun parselle tutarlılığı, plan değişikliği taslağı, sembolün karardan seçilmesi, resmî şema ve eşleme.

**8 Kasım 2026, dördüncü tur — yola giren parsel ([ADR 2640](../docs/adr/2640-zoning-parcel-inside-road-width.md)).**
Kapsam: **Harita + CBS**. Araştırma: Planlı Alanlar İmar Yönetmeliği m. 9(1)(b), ArcGIS Pro'nun “Must Not Overlap With”ı,
İmar Kanunu md. 18 (resmî metin okunamadı, ikincil). Kanıtlanan: `cad.zoning.check`'e `roadParcel`: genişliği yazılmış
yolun şeridi parsel katmanındaki parsellerle (hangi planda olursa olsun) çakışmamalı; çakışan alan, yol ve Ada/Parsel;
yasal sonuç iddia edilmez. 6 yeni ortak durum (46), MCP, masaüstü (Yola giren parsel, Alan grubu, Nesne sütununda
Ada/Parsel) ve resimler. Açık: plan değişikliği taslağı, sembolün karardan seçilmesi, resmî şema ve eşleme.

**9 Kasım 2026, beşinci tur — yola giren kısımlar çizimde ve parsel başına toplam ([ADR 3040](../docs/adr/3040-road-width-overlaps-hatched.md)).**
Kapsam: **Harita + CBS**. Kanıtlanan: denetimin yan işlevi (`zoning_check::with_regions`) yol genişliği ve yola giren
parsel bulgularının çekirdekteki örtüşme bölgelerini verir (komutun cevabı aynı); Seç ve göster onları çizimde tehlike
renginde tarar, İşareti kaldır'a dek, her bölge ayrı (üst üste binenler birbirini silmez); özet yola giren parselleri
toplam alanlarıyla, birden çok yoldan girenleri sayıyla söyler; masaüstü testi (üçüncü yolla 101/2: 275 m², 2 yoldan)
ve resimler. Açık: bölgelerin komutun cevabına girmesi, plan değişikliği taslağı, sembolün karardan seçilmesi.

**9 Kasım 2026, altıncı tur — yola giren bölgeler cevapta ([ADR 3440](../docs/adr/3440-zoning-regions-in-the-answer.md)).**
Kapsam: **Harita + CBS**. Araştırma: ArcGIS Pro'nun Export Topology Errors'ı (hatanın geometrisi ayrı sınıfta) ve Error
Inspector'ı. Kanıtlanan: `cad.zoning.check`'in yol genişliği ve yola giren parsel bulguları sayılan örtüşme parçalarını
`regions`'ta taşır (dış halka saat yönünün tersine, en alttaki köşeden, düz köşeler atılmış; bölgeler ilk köşelerine göre);
başvuru parçaların sınırını hücrelerden izler; U biçimli yolun iki yerden girdiği yeni durum (47 durum), Python, MCP,
masaüstü (Alan hücresinde parça sayısı) ve resimler. Açık: plan değişikliği taslağı, sembolün karardan seçilmesi,
bölgelerin hata katmanına yazılması, resmî şema ve eşleme.

**9 Kasım 2026, yedinci tur — imar denetimi İşlem araç kutusunda, bölgeler hata katmanında ([ADR 3840](../docs/adr/3840-zoning-check-in-processing-and-error-layer.md)).**
Kapsam: **Harita + CBS**. Dayanak: ADR 2200'ün okuması (QGIS Check validity'nin hata çıktısı, ArcGIS Export Topology
Errors'un alan hataları). Kanıtlanan: yeni İşlem aracı İmar planını denetle (`zoning.check`, `cad.zoning.check`'in
denetimi): tablo, seçim; Bulguları hata katmanına yaz ile yola giren her bölge “İmar bulguları” katmanına alan olarak
(tür, kalıcı kimlikler, bulgu alanı, 1/2, ileti), tek geri alma adımı; tür sözleri ortak katmanda. 3 İşlem durumu
(komutun bağımsız başvurusundan), Python, MCP, masaüstü ve resimler. Açık: plan değişikliği taslağı, sembolün
karardan seçilmesi, hata katmanının GeoPackage'a yazılması, resmî şema ve eşleme.

**9 Kasım 2026, sekizinci tur — Sembolü karardan ver ([ADR 4240](../docs/adr/4240-zoning-symbol-from-decision.md)).**
Kapsam: **Harita + CBS**. Araştırma: QGIS'in Categorized renderer'ı (sembol verinin ayrık değerlerinden, sınıfsız
değer varsayılan sınıfta). Kanıtlanan: KentOS'un tablosu (`imar-plani-semboller.json`: kademenin MPYY alan
sembollerinden adı kullanımla aynı yazılan tek sembol; UİP 8, NİP 5 kullanım; öbürleri açık) ve `cad.zoning.symbolize`:
karar alanının sembolü planının kademesi ve Kullanım'ından, kullanıcının seçimi önce; yalnız sembol yazılır, karar
hiç; yanlış sembollü alan kararının sembolünü alır. 26 bağımsız durum, Python, MCP, masaüstü (İmar planı denetimi ›
Sembolleri karardan ver…) ve resimler. Açık: seçimlerin projede saklanması, plan değişikliği taslağı, hata katmanının
GeoPackage'a yazılması, resmî şema ve eşleme.

**10 Kasım 2026, dokuzuncu tur — sembol uyuşmazlığı; hata katmanlarının GeoPackage'a yazılması ([ADR 4640](../docs/adr/4640-zoning-symbol-mismatch-and-error-geopackage.md)).**
Kapsam: **Harita + CBS**. Dayanak: ADR 4240'ın kuralı (sembol karardan; sembolden karar okunmaz), OGC GeoPackage
§2.1.3'ün geometri biçimi. Kanıtlanan: `cad.zoning.check`'in yeni `symbolMismatch`'i karar alanının kitaplık sembolü
KentOS'un tablosunun kararına verdiği değilse çıkar (sembolsüz alan, eşi olmayan kullanım değerlendirilmez); İmar
planını denetle ve Topolojiyi kurallarla denetle'nin hata katmanları İşlem'in Sonucun yeri ile GeoPackage tablosu olur
(alan ve nokta, projenin SRID'i), çizim değişmez. 51 bağımsız durum (4 yeni), testin kendi GeoPackage okuyucusuyla
Python, MCP, masaüstü ve resimler. Açık: seçimlerin projede saklanması, plan değişikliği taslağı, resmî şema ve eşleme.

**11 Kasım 2026, onuncu tur — plan değişikliği taslağı; sembol seçimleri projede ([ADR 5040](../docs/adr/5040-zoning-plan-change-draft-and-kept-symbols.md)).**
Kapsam: **Harita + CBS**. Dayanak: Mekânsal Planlar Yapım Yönetmeliği m. 4, 9(4), 26, 31–34 (değişiklik 22.01.2026),
Netcad Planet'in Proje Değişkenleri ve sembol Hatırla'sı (resimler). Kanıtlanan: `.kcad` şema 250 `settings.zoningPlan`
(seçimler ve taslaklar; bağımsız okuyucu); `cad.zoning.symbolize`'ın `keep`'i seçimleri tek geri alma adımında projede
saklar, saklı seçim tablodan önce okunur, geçersizi uyarıyla okunmaz; `cad.zoning.check`'in `symbolMismatch`'i saklı
seçimi okur, yeni `draftStale`; yeni `cad.zoning.draft`: taslak planı, çizimin sürümünü, gerekçeyi (m. 9(4), yoksa ret)
ve her alanın önce/sonra değerini saklar, yürürlükteki karar alanlarına yazmaz; kullanıma göre alanlar (toplam korunur)
ve m. 26'nın konuları (altyapı alanı küçülüyor, yoğunluk ve yükseklik artıyor; eşdeğerlik değerlendirilmez). 33 + 6 + 5
bağımsız durum, Python, MCP, masaüstü (Plan değişikliği taslağı… penceresi; Seçimleri projede sakla) ve resimler.
Taslak onaylı değişiklik değildir. Açık: taslakta geometri ve plan notu değişikliği, EK-2 standartları, resmî şema ve
eşleme.

### MAP-10 — Plan ve saha alternatiflerini ölçülebilir etkiyle karşılaştır [ ]

**Öncelik:** P1. **Kod dayanağı:** [K21], [K30], [K31], [K40].
**Araştırma:** ArcGIS Urban'da çalışma alanı/alternatifler mevcut durumdan
ayrılabiliyor; OpenSite ilişkili saha tasarımına odaklanıyor.
[Create a plan][S19], [OpenSite][S11]

- GIS'teki senaryo temelini kullanarak Harita tasarım alternatifinin
  sınırını tanımla: yalnız tasarım öğeleri ve referans aldığı mevcut durum
  revizyonu. GIS'in bütün zaman/senaryo arayüzü Harita'ya topluca kopyalanmasın.
- Donatı, kullanım alanı, nüfus/kapasite, yaya erişimi, arazi eğimi,
  altyapıya yakınlık, geçirimsizlik ve bilinen risk katmanları için kaynaklı
  karşılaştırma üret. Ölçüm birimi, analiz tarihi ve varsayımlar sonuçla taşınsın.
- Metraj/alan değişiminin hangi karar veya geometri değişikliğinden
  kaynaklandığı izlenebilsin. Ana veri değişince alternatif güncelliği
  bozulduğunu göstersin; otomatik olarak yeni veriye uymuş sayılmasın.
- Yerleşim/yükseklik zarfı gibi hafif 3B değerlendirmeleri [3d.md](3d.md)
  altyapısıyla ilişkilendir. Bu gösterim ruhsatlı BIM, mühendislik güvenlik
  analizi veya afet simülasyonu sonucu diye sunulmasın.
- Karşılaştırma tablo, harita ve raporda aynı sayıyı kullansın. Tek bir
  puanla “en iyi plan” seçmek yerine ölçütler, ağırlıklar, kısıtlar ve
  veri eksikleri anlaşılır olsun. AI önerisi mevcut duruma kendiliğinden uygulanmasın.

**CBS ortaklığı:** senaryo, analiz modeli, ağ/alan istatistikleri ve
rapor verisi GIS ile ortak. Harita'daki düzenlenebilir tasarım nesnesi
ile GIS'teki analitik çıktı sahipliği açık kalmalıdır.

**Kabul:** iki alternatifte bir yol/yeşil alan kararını değiştir; alan,
erişim ve arazi işi farklarını yeniden üret. Taban veriyi güncelleyip eski
sonucun neden geçersiz olduğunu göster. Yanlış birimli veya eksik risk
verisiyle kesin uygunluk sonucu verilmesin.

**6 Kasım 2026 — Alternatif etkisi, 7 Kasım'dan beri Senaryo ölçüleri ([ADR 1440](../docs/adr/1440-design-alternative-impact.md)).** Kapsam işareti:
**Harita + CBS**. Araştırma: ArcGIS Urban plan panosu (alan, FAR, türetilmiş ölçüler; senaryoları yan yana, tek puansız).
Kanıtlanan: alternatifin sınırı (senaryonun yerine geçen tasarım katmanları ve mevcut durum), birimli ve yöntemli ölçüler
(alan, uzunluk, inşaat alanı = alan × KAKS), kullanıma göre alanlar, anahtarla izlenen değişen kararlar, veri eksikleri
ve varsayımlar, taban damgasıyla eskime (`cad.scenarios.impact`, 21 ortak durum; kabuldeki yol/yeşil alan değişikliği).
Açık: damganın çizimde saklanması, erişim/eğim/altyapı/geçirimsizlik/risk ölçüleri, zarf ve harita gösterimi.

**7 Kasım 2026, ikinci tur — Geçirimsiz alan ve erişim ([ADR 2040](../docs/adr/2040-impact-impervious-and-access.md)).**
Kapsam: **Harita + CBS**. Araştırma: ArcGIS Urban'ın tek puansız yan yana ölçüleri; geçirimsizlik payı ve erişim
uzaklığının kurum kararı olduğu (KentOS değer vermez). Kanıtlanan: `cad.scenarios.impact` istenince geçirimsiz alanı
(Σ alan × kullanıcının payı; payı verilmeyen kullanım eksik) ve erişimi (ağırlık merkezi hedef kullanıma düz uzaklıkta
olan alan ve payı, yaylar kesin; hedefi olmayan taraf eksik) verir; 30 bağımsız durum (Rust, Python); pencerede
“Ölçüler (değerler sizin)” bölümü. Açık: eğim, altyapıya yakınlık, risk, ağ üzerinden erişim, damganın çizimde
saklanması, zarf ve harita gösterimi.

**8 Kasım 2026, üçüncü tur — erişim çizimde ([ADR 2260](../docs/adr/2260-scenario-access-on-the-drawing.md)).**
Kapsam: **Harita + CBS**. Araştırma: ArcGIS Urban'ın göstergeyi görünümde açması. Kanıtlanan: `cad.scenarios.impact`
erişim sorulunca `reach` ile erişen, erişmeyen ve hedef alanları iki tarafta da kalıcı kimlikleriyle adlandırır (ortak
durumlar, MCP); Senaryo ölçüleri'nde Erişimi çizimde göster senaryonun erişimini yeşil, kırmızı ve kesikli çerçeveyle
çizimde bırakır, çizim değiştikçe yeniden, İşareti kaldır'a dek. Açık: mevcut durumun gösterimi, ağ üzerinden erişim
(ağ oluşturucusu işlem katmanında), eğim, altyapıya yakınlık, damganın çizimde saklanması.

**8 Kasım 2026, dördüncü tur — altyapıya yakınlık ([ADR 2660](../docs/adr/2660-scenario-infrastructure-proximity.md)).**
Kapsam: **Harita + CBS**. Araştırma: ArcGIS Pro'nun Near aracı (en yakın nesneye düzlemsel uzaklık), ArcGIS Urban'ın tek
puansız ölçüleri; uzaklığın kurum kararı olduğu (KentOS değer vermez). Kanıtlanan: `cad.scenarios.impact`'in
`infrastructure`'ı: ölçülen alanların ağırlık merkezi altyapı katmanındaki en yakın nesneye verilen uzaklıktaysa
alanı ve payı; senaryonun yerine geçtiği katmanda her taraf kendi hattıyla; boş katman eksik; “hattın kapasitesi ya da
bağlantı hakkı değildir”. 7 yeni ortak durum (37), MCP, masaüstü (Altyapı katmanı / uzaklığı, ölçülen kullanımlar) ve
resimler. Açık: eğim, ağ üzerinden erişim, damganın çizimde saklanması, altyapıya yakınlığın çizimde gösterimi.

**9 Kasım 2026, beşinci tur — altyapıya yakınlık çizimde ([ADR 3060](../docs/adr/3060-infrastructure-nearness-on-the-drawing.md)).**
Kapsam: **Harita + CBS**. Kanıtlanan: `cad.scenarios.impact`'in `near`'ı (iki tarafta yakın ve uzak alanlar, altyapı
katmanının nesneleri; kimlikleriyle), üreteçte bağımsız; 37 ortak durum, Python, MCP; Senaryo ölçüleri'nde Altyapıyı
çizimde göster (yakın yeşil, uzak kırmızı, hat vurgulu, İşareti kaldır'a dek); masaüstü testi ve resimler. Açık: eğim,
ağ üzerinden erişim, damganın çizimde saklanması, en yakın hatta bağ çizgisi.

**9 Kasım 2026, altıncı tur — alanın en yakın hatta bağı ([ADR 3460](../docs/adr/3460-scenario-area-to-nearest-line.md)).**
Kapsam: **Harita + CBS**. Araştırma: QGIS 3.40'ın Join attributes by nearest'i (uzaklık, iki nesnenin en yakın noktaları,
Kartezyen). Kanıtlanan: `cad.scenarios.impact`'in `near`'ında `baseLinks`/`alternativeLinks`: her ölçülen alanın
en yakın altyapı nesnesi, ağırlık merkezi, nesnenin en yakın yeri ve uzaklık (eşitlerde çizimde önce gelen); Altyapıyı
çizimde göster bağları kesikli çizgiyle ve uzaklıkla çizer. Ortak durumlar (bağımsız başvuru, kesin eşitlik dahil),
Python, MCP, masaüstü ve resimler. Açık: eğim, ağ üzerinden erişim, damganın çizimde saklanması, bağların katmana
yazılması.

**9 Kasım 2026, yedinci tur — altyapı bağları katmanda ([ADR 3860](../docs/adr/3860-scenario-links-drawn-on-a-layer.md)).**
Kapsam: **Harita + CBS**. Dayanak: QGIS'in Join attributes by nearest'i ve en kısa çizgi aracı. Kanıtlanan: yeni İşlem
aracı Altyapı bağlarını çiz (`scenarios.links`): `cad.scenarios.impact`'in bağları (alanın ağırlık merkezinden en yakın
hattın en yakın yerine) “Altyapı bağları” katmanına çizgi olarak, taraf, alan, hat ve uzaklıkla, tek geri alma adımı;
boyu olmayan bağ söylenir. 2 İşlem durumu (komutun bağımsız başvurusundan), Python, MCP, masaüstü ve resimler. Açık:
ağ üzerinden erişim, eğim, damganın çizimde saklanması.

**9 Kasım 2026, sekizinci tur — arazi eğimi ([ADR 4260](../docs/adr/4260-scenario-terrain-slope.md)).**
Kapsam: **Harita + CBS** (eğim yüzeyi olan projede). Araştırma: ArcGIS Pro'nun Surface Slope'u (üçgenin normalinden,
yüzde = düşey/yatay). Kanıtlanan: `cad.scenarios.impact`'in `slope`'u (yüzey, kullanıcının dik eşiği, kullanımlar):
alanların yüzey üçgenlerine düşen parçalarının alan ağırlıklı ortalama eğimi, dik alan ve payı, yüzeyin dışındaki alan
(veri eksiği). 8 yeni bağımsız durum (45; kesin kesirli kırpma), Python (ızgara integrali), MCP, masaüstü (Senaryo
ölçüleri'nde Eğim yüzeyi / dik eşik) ve resimler. Açık: ağ üzerinden erişim, damganın çizimde saklanması, eğim
sınıfları ve bakı.

**10 Kasım 2026, dokuzuncu tur — eğim sınıfları ve bakı ([ADR 4660](../docs/adr/4660-scenario-slope-classes-and-aspect.md)).**
Kapsam: **Harita + CBS** (eğim yüzeyi olan projede). Araştırma: ArcGIS Pro'nun Surface Slope'u (kullanıcının sınıf
sınırları) ve Surface Aspect'i (sekiz yön, eğimsiz yüz “No Slope”). Kanıtlanan: `cad.scenarios.impact`'in
`slope.classes`'ı (kullanıcının artan sınırları, her sınıf alt sınırını tutar) ve `slope.aspect`'i (üçgenin eğiminin
indiği yön, sekiz yön ve Düz) ölçü satırları olarak; yeni `slope.classes` reddi. 50 bağımsız durum (5 yeni), Python
(ızgara integrali), MCP, masaüstü (Eğim sınıfları (%) / bakı) ve resimler. Açık: haritada gösterim, ağ üzerinden
erişim, damganın çizimde saklanması.

**11 Kasım 2026, onuncu tur — ağ üzerinden erişim, eğim haritası, ölçüler çizimde ([ADR 5060](../docs/adr/5060-scenario-network-access-slope-map-and-record.md)).**
Kapsam: **Harita + CBS**. Araştırma: QGIS 3.44'ün Service area'sı (“Maximum point distance from network”: uzaktaki nokta
yönlendirilemez), ArcGIS Pro'nun servis alanı, Civil 3D'nin eğim analizi ve gösterge tablosu (Dynamic/Static).
Kanıtlanan: `cad.scenarios.impact`'in `access.network`/`connect`'i (projenin Ağlar'daki ağı, senaryonun yerine geçtiği
ağ katmanı kendi tarafında; merkez ağa bağlanır, kullanıcının sınırından uzaksa ağa bağlanamaz ve eksik; uzaklık iki
bağlanma ve ağdaki en kısa yol; `reach`'te yollar), `slope.map`'i (parçalar sınıf ve bakıyla, toplamları sınıf
ölçüsü), `scenarioStamp` ve `records`; yeni `cad.scenarios.record` (Ölçüleri çizime yaz: tablo, damgalar öznitelikte,
şema aynı, tek adım). 11 yeni bağımsız durum (61) ve 22 kayıt durumu, bozma denemesi, Python (elle yürünen ağ), MCP,
masaüstü (Erişim ağı / bağlanma, Eğimi çizimde göster ve anahtarı, Ölçüleri çizime yaz; tablo eskiyince özet söyler)
ve resimler. Açık: süreyle erişim, bakının haritası ve derece, eskiyen tabloyu yerinde yeniden yazma.

### MAP-11 — Arazi yönetimi işlemlerini sürümlü ve denetlenebilir taslaklarla ele al [ ]

**Öncelik:** P2; `GIS-06/GIS-07` gereği en son, sahibiyle ayrı kapsam.
**Kod:** [K19], [K21], [K40]. **Araştırma:** Netmap, Netkamu ve Nettop
geometriyle birlikte dağıtım/hak/tablo iş akışlarını ele alıyor.
[Netmap][S03], [Netkamu][S06], [Nettop][S07]

- Düzenleme, kamulaştırma/irtifak ve arazi toplulaştırması için ortak
  teknik çekirdek tasarla: giriş kayıtları, kapsam geometrisi, değer/hak
  ilişkisi, öneri senaryosu, denetim, itiraz/düzeltme ve teslim revizyonu.
  Bunları yalnız poligon kesme araçları olarak tanımlama.
- Sayı semantiği açık olsun: geometrik alan, kayıtlı alan, pay/payda,
  dağıtım değeri ve parasal değer farklı türlerdir. Paylarda rasyonel,
  parasal/dağıtım değerlerinde tanımlı decimal/rounding politikası kullan;
  UI'daki yuvarlanmış sayılar yeniden hesap girdisi olmasın.
- Kural paketi ülke/kurum, kaynak belge, yürürlük ve sürüm taşısın.
  Hiçbir kanuni oran/sınır kaynak koduna isimsiz sabit olarak gömülmesin.
  Güncel hukuk ve kurum süreçleri doğrulanmadan resmî uygunluk kararı verilmesin.
- Dağıtım veya öneri üretimi kısıtları, hedef fonksiyonu, çözümsüzlük
  nedenini ve hangi hak sahibinin nasıl etkilendiğini gösterebilsin.
  Sonuç tekrarlanabilir taslak olsun; kullanıcı incelemesi ve yetkili
  onayı olmadan kabul edilmiş kayıtların yerine geçmesin.
- Belge/kişisel veri yetkileri, sürüm karşılaştırma, toplam kontrolü ve
  sayısal artığın nereye dağıtıldığı raporda izlenebilsin. Kuruma gönderim,
  bu plan kapsamında otomatik dış işlem olarak tasarlanmasın.

**CBS ortaklığı:** geometri kapsamı, hak/kayıt, profil kuralları, senaryo,
inceleme ve kontrollü rapor erişimi GIS'te ortak kullanılacaktır. Resmî
işlemlerin açılması her iki program için aynı kurumsal kapıya bağlıdır.

**Kabul:** önce sentetik veriyle toplam alan/pay/değer korunumunu ve
kesin yuvarlamayı bağımsız hesapla doğrula. Daha sonra sahibiyle seçilecek
anonim gerçek örneği yetkili uzman/kurumla karşılaştır. Bu ikinci kabul
olmadan madde tamamlanamaz ve “resmî işlem hazır” denemez.

**6 Kasım 2026 — Düzenleme dağıtım taslağı ([ADR 1460](../docs/adr/1460-readjustment-distribution-draft.md)).** Kapsam
işareti: **Harita + CBS**. Araştırma: 3194/18 ve Arazi ve Arsa Düzenlemeleri Hakkında Yönetmelik (DOP %45'e kadar, oran
yedi basamak; ikincil kaynaklar), Netcad Netmap/Netkamu/Nettop. Kanıtlanan (kabulün ilk adımı): kural paketi veri olarak
(kurum, belge, yürürlük, sürüm, oran, sayı politikası; kodda oran yok), kesin pay ve ondalıkla kesinti/net/hak, artığın
kime gittiği, toplamın kesin korunumu; sonuç hep taslak (`cad.readjustment.distribute`, 30 ortak durum, Python fractions).
Açık: değer esaslı dağıtım, kamulaştırma/toplulaştırma, kapsam geometrisi, itiraz/sürüm, yetkiler ve ikinci kabul.

**7 Kasım 2026 — Düzenleme kapsamı ve ayırma çapının sayıları ([ADR 2060](../docs/adr/2060-readjustment-scope-and-separation-sheet.md)).**
Kapsam işareti: **Harita + CBS**. Araştırma: Arazi ve Arsa Düzenlemeleri Hakkında Yönetmelik'in Resmî Gazete metni
(m. 4/c-f, 13, 31) ve m. 31(3)'ün güncel atfı (2022 Yanılma Sınırı Yönetmeliği, ADR 1400'ün çizelgesi). Kanıtlanan:
düzenleme sınırına giren parseller (`cad.readjustment.scope`, 31 ortak durum, kesirle kırpan bağımsız başvuru); tescilli
ve hesaplanan yüzölçümü, fark, yanılma sınırı, giren ve girmeyen kısım, dış parça sayısı; esas alan (tamamı girende
tescilli, kısmen girende giren kısmın hesaplananı, hata girmeyende); belirsiz durumda esas yok (yanılma sınırı dışı,
kayıt yok, politikadan ince, girmeyen hatayı taşımıyor, şerit); masaüstünde seçili sınırdan Kapsam ve Esas alanları
kayıtlara yaz; Python ve MCP. Açık: m. 8(5) yanılma sınırı, ayırma çapının çizimi, değer esaslı dağıtım,
kamulaştırma/toplulaştırma, itiraz/sürüm, yetkiler ve ikinci kabul.

**8 Kasım 2026, üçüncü tur — ayırma çapının parçaları ve koordinatları ([ADR 2280](../docs/adr/2280-separation-sheet-parts-and-coordinates.md)).**
Kapsam: **Harita + CBS**. Dayanak: Arazi ve Arsa Düzenlemeleri Hakkında Yönetmelik m. 4(c), 13(2), 13(3) (ADR 2060'ın
okuduğu metin). Kanıtlanan: `cad.readjustment.scope` kısmen giren parselin parçalarını sınırları ve koordinatlarıyla
verir (kanonik halkalar: dış saat yönünün tersine, delik saat yönünde, en batı-güney köşeden, doğrusal köşe yok);
bağımsız başvuru dışarıdaki parçayı hücrelerin birleşimiyle kurar (L ve delikli parça durumları); MCP; masaüstünde
Ayırma çapı görünümü (köşe köşe Y, X) ve Çapı çizime yaz (yeni katmana tek adım). Açık: çapın paftası, değer esaslı
dağıtım; m. 8(5)'in tablosu resim olarak duruyor, ikinci kabul uzman ister.

**8 Kasım 2026, dördüncü tur — ayırma çapı paftaları ([ADR 2680](../docs/adr/2680-separation-sheets.md)).** Kapsam:
**Harita + CBS**. Dayanak: Yönetmelik m. 4(1)(c), 13(1)–(4), 22(1)(ğ), 31(2) (Resmî Gazete PDF'i, 8 Kasım 2026); Civil 3D
Map Check raporu. Kanıtlanan: kapsam parçaların köşelerini parsel başına numaralar (ortak köşe tek numara, tolerans
yok); `cad.readjustment.sheets` kısmen giren her parsel için bir pafta yapar (`sys:ayirma-capi`, A4 dikey): noktalar
parselin kendi katmanında etiketli, harita standart ölçekte sığar ve öbür parsellerin noktalarını dondurur, koordinat
listesi parselin katmanını okur, Yüzölçümleri tablosu fark kesin ve girmeyen kısma kalan (m. 31/2) ile, Kısımlar
sınırları nokta numaralarıyla; tek geri alma; 29 ortak durum, Python korunum testi, MCP; masaüstünde Çapın paftaları.
Açık: tescil bildirimi, dış parçaların numarası, değer esaslı dağıtım, m. 8(5), ikinci kabul.

**9 Kasım 2026, beşinci tur — dışarıda kalan parçaların parsel numaraları ([ADR 3080](../docs/adr/3080-separation-sheet-outside-part-numbers.md)).**
Kapsam: **Harita + CBS**. Dayanak: Yönetmelik m. 13(3) (dışarıda kalan her parça parsel numarası verilerek tescil
edilir; numaranın kuralı yazılmaz, m. 21(4) imar parselleri içindir), m. 22(1)(ğ) ve Ek-1–Ek-6 (tescil bildiriminin
biçimi yok); TÜRMOB kopyası, 9 Kasım 2026. Kanıtlanan: `cad.readjustment.sheets`'e `numbers`: kısmen giren parselin dış
parçalarına verilmiş numaralar Kısımlar'da adın yanında (“Girmeyen 1 · parsel 101/24”); dört ret (sayı, kısmen girmeyen
parsel, aynı numara, boş); 34 ortak durum, MCP; masaüstünde Dış parça no kutusu (“101/10: 101/24, 101/25; …”);
şablonun Kısım sütunu 31 mm. KentOS numara vermez. Açık: tescil bildirimi (TKGM'nin biçimi), numaranın çizimde yazılması,
değer esaslı dağıtım, m. 8(5), ikinci kabul.

**9 Kasım 2026, altıncı tur — dış parçanın numarası çizimde ([ADR 3480](../docs/adr/3480-separation-sheet-piece-numbers-drawn.md)).**
Kapsam: **Harita ve CBS**. Araştırma: yönetmeliğin m. 13(3)'ü (dış parçalar aynı çapta, her biri numarasıyla tescil;
numaranın çapta yeri yazılmaz). Kanıtlanan: `cad.readjustment.sheets` numaralı her dış parçayı parselin “dış parçalar”
katmanına yazar: parça alan olarak (Parsel, Kısım, ParselNo) ve içinde numarasıyla etiketli nokta (orta yükseklikteki
yatay çizginin parçanın içindeki en geniş aralığının ortası); çapın Koordinat listesi yalnız köşeleri okur; cevapta
`labels`. Ortak durumlar (bağımsız başvuru, yeni durum), Python, MCP, masaüstü ve resimler. Açık: yazının dar parçaya
sığması, değer esaslı dağıtım, tescil bildirimi.

**9 Kasım 2026, yedinci tur — dış parça numarasının retinde parselin adı ve nedeni ([ADR 3880](../docs/adr/3880-outside-part-number-refusal-names-the-parcel.md)).**
Kapsam: **Harita ve CBS**. Kanıtlanan: `cad.readjustment.sheets` kısmen girmeyen parsele numara verilince parseli
Ada/Parsel adıyla ve nedeniyle söyler (kapsamda tamamen içeride, tamamen dışarıda, kapsamda değil; adı olmayan nesne
kimlikle); masaüstünün Dış parça no'su aynı sözlerle. 3 yeni bağımsız durum (38), Rust, Python, masaüstü ve resim.
Açık: numara yazısının dar parçaya sığması, tescil bildirimi.

**9 Kasım 2026, sekizinci tur — dış parçanın numarası parçaya sığar ([ADR 4280](../docs/adr/4280-separation-number-fitted-in-its-part.md)).**
Kapsam: **Harita ve CBS**. Dayanak: yönetmelik numaranın yerini ve boyunu söylemez; ADR 0145'in yazı kutusu.
Kanıtlanan: `cad.readjustment.sheets`'e `numberHeight` (kâğıtta mm, kullanıcının): numara nokta yerine parçanın
içinde bir yazı; önce yatay, sonra en uzun düz kenarı boyunca, sığana dek onda bir adımlarla küçülür (kutu çizimin
yazı tipiyle ölçülür); hiçbiri sığmazsa `fits` false. 5 yeni bağımsız durum (43; yazı tipi dosyadan elle okunur),
Python (fontTools), MCP, masaüstü (Numara yazısı (mm)) ve resimler. Açık: sığmayan numaranın kılavuzla dışarıda
yazılması, tescil bildirimi, değer esaslı dağıtım.

**10 Kasım 2026, dokuzuncu tur — sığmayan numaranın kılavuzla dışarıda yazılması ([ADR 4680](../docs/adr/4680-separation-number-on-a-leader.md)).**
Kapsam: **Harita ve CBS**. Araştırma: ArcGIS Pro'nun içine sığmayan alan etiketini dışarıda, yatay, sınırdan etiket
aralığı kadar uzakta yerleştirmesi. Kanıtlanan: `cad.readjustment.sheets`'in `numberLeader`'ı ile numara yalnız tam
boyda denenir; sığmazsa küçültülmeden, yatay, ucu parçanın etiket yerinde, çizgisi parçanın doğu sınırından bir boy
öteye uzanan bir kılavuzla dışarıda yazılır; cevapta `leader`. 46 bağımsız durum (3 yeni), Python, MCP, masaüstü
(Sığmayan numara anahtarı) ve resimler. Açık: dışarıdaki notun çakışma denetimi, değer esaslı dağıtım (resmî metinde
kural yok).

**11 Kasım 2026, onuncu tur — dışarıdaki numaranın çakışma denetimi; değer esaslı dağıtım ([ADR 5080](../docs/adr/5080-separation-number-clear-and-value-distribution.md)).**
Kapsam: **Harita ve CBS**. Araştırma: yönetmelik ve BÖHHBÜY'de numaranın dışarıda yazılması ve çakışma için hüküm
yok; dağıtım alan esaslı (m. 17). ArcGIS Pro'nun iç/sınır ağırlığı ve “en az ağırlığa” yerleştirmesi; BauGB § 56–57
(resmî Alman metni: kütle eski değerlerin oranında). Netcad wiki giriş istiyor, okunmadı. Kanıtlanan:
`cad.readjustment.sheets`'in kılavuzlu numarası en yakın temiz yere (1–3 boy; doğu, batı, kuzey, güney, ara yönler):
engeller çizimin gösterilen çizgileri, alan sınırları, yazıları, kılavuzları, noktaları ve paftanın öbür numaraları;
temiz yer yoksa en aza değen yer, `clear`/`clashes` ve `number_crowded` uyarısı (52 bağımsız durum, 6 yeni; ADR 4680'in
kuzeydeki numarası artık batıda). `cad.readjustment.distribute`'a kullanıcının seçtiği `basis: value`: kütle
parsellere değerleri oranında, değerler ve kaynakları kullanıcının, her cevapta `value_basis_not_a_rule` (44 durum, 14
yeni). Python, MCP, masaüstü (Dağıtım esası, Değerlerin kaynağı, CSV'de değer sütunu) ve resimler. Açık: yaylı parçada
yay boyunca yazı, noktaların etiketleri, değer esasında yeni parselin değeri ve parayla denkleştirme.

### MAP-12 — Ortofoto ve görüntü kaynaklarını kalite kontrollü üretime bağla [ ]

**Öncelik:** P1. **Kod dayanağı:** [K22]–[K24], [K04], [K40].
**Araştırma:** STAC veri varlığının zaman/kaynak/metadatasını, GeoParquet
analitik aktarımda koordinat anlamını taşır; bunlar doğruluk sertifikası
değildir. [STAC][S33], [GeoParquet 1.1][S34]

- Mevcut COG, STAC, GCP/oturtma ve yeniden örnekleme yollarını koru.
  Ortofoto üreticisi, uçuş/çekim zamanı, GSD, CRS/epok, düşey kaynak,
  denetim noktası doğruluğu ve işleme raporu kaynak kaydına bağlansın.
- Modern fotogrametri araçlarından gelen ortofoto/DSM/DTM ve kalite
  raporları için aktarım profili oluştur. Baştan tam bir fotogrametri
  motoru yazmak yerine önce kanıtlı çıktıyı doğru tüketme ve denetleme sağlansın.
- Otomatik görüntü eşleme/yeniden hizalama aday kontrol noktaları
  üretsin; uyum için kullanılan noktalarla bağımsız denetim noktaları
  ayrışsın. RMSE, yönlü hata ve kapsam dışı davranış görülsün; yalnız
  görüntü güzel çakıştı diye kaynak koordinatlar değiştirilmesin.
- CAD çizgisi ve semantik varlık çıkarımında görüntü çözünürlüğü,
  örtülme ve kaynak doğruluğu hesaba katılsın. Bir piksel seçimi milimetre
  hassasiyetli ölçü gibi sunulmasın; elle gözden geçirme kaynak bağıyla kaydedilsin.
- Uzak büyük rasterde kapsam/zaman filtresi, erişim süresi dolması,
  yerel çevrimdışı paket ve kaynak yenileme akışı tamamlanmış yeteneklerle
  bütünleşsin. Orijinal veriyi tekrar tekrar tam indirmeye dayalı bir UX kurulmasın.

**CBS ortaklığı:** kaynak keşfi/erişimi, kalite bandı, raster hazırlama,
maske, koordinat işlemi ve türetilen katman GIS'te de aynı altyapıyı kullanır.
Harita için ayrı raster okuyucu veya katalog kurulmaz.

**Kabul:** zamanları farklı iki ortofotoyu bağımsız kontrol noktalarıyla
karşılaştır; yanlış CRS, düşey veri ve erişilemeyen kaynak durumlarını dene.
Görüntüden türeyen nesne kaynağa izlenebilsin. İptal ve çevrimdışı açılış
orijinal dosyayı değiştirmesin; yanlış kalite sonucu üretmesin.

**6 Kasım 2026 — Ortofoto doğruluk denetimi ([ADR 1480](../docs/adr/1480-orthophoto-accuracy-check.md)).** Kapsam
işareti: **CAD + CBS** (raster bağlam sekmesi). Araştırma: BÖHHBÜY (RG 26.06.2018/30460 Mük.) m. 54, 61(2), 67(5)-(6),
91 resmî metinden; Pix4D kalite raporu (GCP ile bağımsız denetim noktası ayrımı); ASPRS Edition 2 (RMSE, en az 30
nokta). Kanıtlanan: uyum ve bağımsız denetim noktaları ayrı, KOH_X,Y/KOH_Z, ortalama (yönlü) ve en büyük hata, m. 91(2)
sınırları ve m. 54 YÖA kural paketiyle (veri), yarım piksel altı uyarısı, yanlış CRS reddi (`cad.orthophoto.check`,
27 ortak durum). Açık: iki zamanlı ortofoto karşılaştırması ve mozaik kayıklığı, otomatik eşleme, kalite raporu
aktarımı, türeyen nesnenin izi, DSM/DTM.

**7 Kasım 2026 — MAP-12.2: iki ortofotonun karşılaştırılması ([ADR 1780](../docs/adr/1780-two-orthophotos-compared.md)).**
Kapsam: **CAD + CBS** (raster bağlam sekmesi); komut Python ve MCP'de. Araştırma:
- BÖHHBÜY m. 67(6): mozaikteki ortofotolar arasındaki kayıklık ±2·YÖA;
- ASPRS 2014 ve 2024: dikiş hattı uyumsuzluğu sınıf RMSE'sinin iki katı (ikincil kaynak);
- ArcGIS Pro'nun denetim noktası sapması ve Metashape'in iki dönemi ortak işaretle hizalaması; ikisi de iki zamanı
  noktalarla karşılaştırmaz.

Kanıtlanan alt maddeler:
- `cad.orthophoto.compare` iki görüntüde okunan aynı noktaların kaymasını, sistematik kaymayı ve kaymaların KOH'unu verir.
- Nokta başına sınır kural paketinin verisidir (`mosaic` × iri YÖA); paket `mosaic` vermiyorsa ret.
- Arazi noktalarıyla her görüntü ayrıca denetlenir; yanlış CRS reddedilir.
- İki zamanın farkı deformasyon diye sunulmaz.
- Kabulden kanıtlanan: zamanları farklı iki ortofoto bağımsız kontrol noktalarıyla karşılaştırıldı.
- 29 bağımsız durum (`orthophoto_compare_cases.py`); masaüstü Raster sekmesi › Karşılaştır.

**Açık:** düşey veri (DSM/DTM) ve erişilemeyen kaynak durumları, görüntüden türeyen nesnenin kaynağa izi, otomatik
eşleme, dikiş hattının kendiliğinden ölçülmesi, kalite raporu aktarımı. Madde `[ ]` kalır.

**8 Kasım 2026, üçüncü tur — dikiş ölçümü ([ADR 2460](../docs/adr/2460-orthophoto-seam-measured-in-the-images.md)).**
Kapsam: **CAD + CBS**. Araştırma: Debella-Gilo ve Kääb 2011 (normalize çapraz korelasyon, piksel altı yollar: görüntü
ara değeri en iyi, parabol daha az doğru), BÖHHBÜY m. 67(6). Kanıtlanan: `cad.orthophoto.compare`'e `seam`: örtüşmede
adım adım yerler, birinci görüntünün parçası ikincide sıfır ortalamalı NCC ile aranır, tepe parabolle piksel altına
inceltilir; yer durumu ok, low, edge, flat; ok yerlerin kayması ve m. 67(6) sınırı. Üç sentetik GeoTIFF bağımsız
başvuruda bayt bayt yazılır; bilinen kayma 0,05 piksel içinde bulunur (en büyük hata 0,027 piksel); 40 ortak durum,
MCP; Ortofoto karşılaştırması'nda Dikiş ölçümü satırı ve Dikiş tablosu. Açık: çift kübik piksel altı, yeniden
örnekleme, çizilmiş dikiş hattı boyunca ölçüm, görüntüden türeyen nesnenin izi, DSM/DTM, kalite raporu aktarımı.


**8 Kasım 2026, dördüncü tur — dikiş hattı boyunca ölçüm ([ADR 2860](../docs/adr/2860-orthophoto-seam-along-a-drawn-line.md)).**
Kapsam: **CAD + CBS** (raster). Araştırma: ArcGIS Pro'nun mozaik dikiş hatları (her görüntünün kullanılan bölümü,
hesaplanan ya da elle düzenlenen hat). Kanıtlanan: `cad.orthophoto.compare`'in `seam.line`'ı: yerler çizilmiş hattın
başından adım aralıklı, örtüşmedekiler ölçülür, dışındakiler sayılır, her yerin hat boyunca uzaklığı; dört ret;
45 ortak durum, MCP; Ortofoto karşılaştırması'nda Dikiş hattı satırı ve Hat (m) sütunu. Açık: yaylı hat, çift kübik
piksel altı, yeniden örnekleme, mozaiğin çokgenlerinden hat.

**9 Kasım 2026, beşinci tur — çift kübik piksel altı ve yaylı dikiş hattı ([ADR 3260](../docs/adr/3260-orthophoto-seam-bicubic-and-arcs.md)).**
Kapsam: **CAD + CBS** (raster). Dayanak: Debella-Gilo ve Kääb 2011 (görüntünün ara değeri korelasyon yüzeyine eğri
uydurmaktan doğru), Keys 1981 (kübik evrişim, a = −1/2), DXF'in bulge'ı. Kanıtlanan: `seam.subpixel: bicubic`: ikinci
görüntü kübik evrişimle yeniden örneklenir, tepe 1/8 sonra 1/64 piksellik ızgarada aranır; aynı 20 yerde bilinen
kaymadan en büyük sapma parabolle 0,108, çift kübikle 0,019 piksel. Yaylı dikiş hattı: yerler yay boyunca, yay boyu
uzaklık; ret kalktı. 48 ortak durum, MCP, Piksel altı seçimi. Açık: yeniden örnekleme, türeyen nesnenin izi, mozaiğin
dikiş çokgenleri.

**9 Kasım 2026, altıncı tur — ikinci görüntünün birincinin ızgarasına yeniden örneklenmesi ([ADR 3660](../docs/adr/3660-orthophoto-seam-resampled-onto-the-first-grid.md)).**
Kapsam: **CAD + CBS** (raster). Dayanak: ArcGIS Pro'nun Resample'ı (CUBIC: en yakın 16 hücre merkezinden düzgün eğri),
Keys 1981. Kanıtlanan: `seam.resample`: pikselleri farklı boyda ya da dönük ikinci görüntü her yerin bloğunda
birincinin piksel merkezlerine, dönüşümünün tersiyle taşınıp kübik evrişimle örneklenir; bloğu ikincinin dışına taşan
yer dışarıda; cevapta `resampled`, notta söylenir; dönük birinci reddedilir. 0,08 m pikselli ve 9° dönük iki yeni
sentetik GeoTIFF (dönüş ModelTransformationTag'de), temiz yerlerde bilinen kaymadan en büyük sapma 0,047 ve 0,017
piksel; 53 ortak durum, sıra değişince kaymanın tersine döndüğü bağımsız Python testi, MCP; Ortofoto karşılaştırması'nda
Yeniden örnekleme kutusu. Açık: türeyen nesnenin izi, mozaiğin dikiş çokgenleri, dönük birinci görüntü.

**9 Kasım 2026, yedinci tur — dönük birinci görüntü ızgaranın kendisi ([ADR 4060](../docs/adr/4060-orthophoto-seam-on-a-turned-first-grid.md)).**
Kapsam: **CAD + CBS** (raster). Dayanak: GDAL'ın raster veri modelindeki afin dönüşüm (GT(2), GT(4) dönük görüntüde sıfır
değil; piksel merkezi 0,5). Kanıtlanan: `seam.resample`'da dönük birinci artık reddedilmez: yerler onun piksel merkezleri
(afinin tersiyle), pikselleri yere afinin kendisiyle; penceresi görüntüden taşan yer dışarıda; ikinci ona kübik
evrişimle örneklenir; cevapta `turned`, notta söylenir; kuzeye bakan birincide hesap aynen. Dönük birinci ve kuzeye
bakan ya da 0,08 m'lik ikinciyle üç yeni durum (56): temiz yerlerde en büyük sapma parabolde 0,053, çift kübikte 0,0075
ve 0,0083 piksel; testin kendi ters afiniyle Python testi, MCP, masaüstünde özet. Açık: türeyen nesnenin izi (MAP-01
kararı), mozaiğin dikiş çokgenleri.

**10 Kasım 2026, sekizinci tur — dikiş ölçümü iki görüntünün dikiş çokgenlerinin ortak sınırı boyunca ([ADR 4460](../docs/adr/4460-orthophoto-seam-along-seamline-polygons.md)).**
Kapsam: **CAD + CBS** (raster). Dayanak: ArcGIS Pro'nun mozaik dikiş hatları (her görüntüye bir çokgen, görüntünün
kullanılan bölümü; örtüşme kalmaz), Export Mosaic Dataset Geometry (dikiş hatlarını nesne sınıfı olarak yazar), Build
Seamlines; KentOS'un sınırda 1 mm'si (ADR 0200). Kanıtlanan: `seam.polygons`: iki dikiş çokgeninin ortak sınırı
(birincinin halkalarının ikincininkilere 1 mm içinde oturan parçaları, birincinin sırasıyla) bulunur, yerler her
parçanın başından adım aralıklı, her yer parçasıyla; cevapta `seam.shared`; yedi ret. 11 yeni bağımsız durum (67):
ortak sınır çizilmiş hattın kendisiyken yerler hat durumununki, öbür sıra, iki parça, 0,4 mm; ortak kenarlar ve
santimetrelik örneklemeyle okuyan Python testi, MCP; Ortofoto karşılaştırması'nda Seçili çokgenleri al. Açık: türeyen
nesnenin izi (MAP-01 kararı), dikiş çokgenlerinin KentOS'ta kurulması.

**10 Kasım 2026, dokuzuncu tur — birleşme çizgisinin ve mozaik elemanlarının KentOS'ta kurulması ([ADR 4700](../docs/adr/4700-orthophoto-seamline-polygons-built.md)).**
Kapsam: **CAD + CBS** (raster). Terimler TUCBS Ortogörüntü'den (RG 09.07.2020) ve BÖHHBÜY m. 67(6)'dan: birleşme çizgisi
(seamline), mozaik elemanı (görüntünün mozaikte kullanılan bölümü), ayak izi (TUCBS'de “ayakizi”; kapsama alanı sınırlayıcı
dikdörtgendir), radyometrik fark, kayıklık; sahibin düzeltmesiyle Ortofoto karşılaştırması'nın “dikiş” sözleri de değişti
(Kayıklık ölçümü, Birleşme çizgisi, Seçili mozaik elemanlarını al). Dayanak: ArcGIS Pro Build Seamlines, Pan ve ark. 2009
(örtüşmeli alan Voronoi diyagramı, dörtgen örtüşmede AEFC), Chon ve ark. 2010 (önce en büyük farkın en küçüğü, sonra
Dijkstra); mevzuat: BÖHHBÜY m. 67(6) ortak alanda radyometrik düzeltme ister, çizginin yerine kural koymaz; TUCBS'nin mozaik
elemanları örtüşmez ve görüntü kaynaklıdır; USGS/ASPRS: çizgi çatıyı kesmez. Kanıtlanan: yeni `cad.orthophoto.seamlines`
iki ortofotonun birleşme çizgisini ve mozaik elemanlarını kurar (ayak izleri raster sınırları ya da dışbükey alanlar):
eşit uzaklık (Voronoi) çizgisi iki görüntünün kendi bölgelerinden eşit uzak (düz kesimler kesin, parabol kesimi aralıkla;
uçlar sınırların kesiştiği ya da ortak sınırdaki eşit uzak nokta); radyometrik fark çizgisi eşit uzaklık uçları arasında
en büyük farkı en küçük, sonra en az maliyetli hücre yolu (hücre, arama bandı, geçilmeyecek alanlar: bina); iki eleman tek
geri alma adımında Mozaik elemanları katmanına, `Görüntü` özniteliğiyle. 44 bağımsız durum (dönüm yerleri başvuruda yoğun
tarama ve ikiye bölmeyle, KentOS'ta doğruların kesişimiyle), çekirdek testleri, Python (yazılan elemanlar Ortofoto
karşılaştırması'nın ortak sınırında çizginin kendisi), MCP, masaüstü Raster › Birleşme çizgisi. Açık: ikiden çok görüntünün
birleşme çizgisi ağı, kenar algılama, NoData'dan ayak izi; türeyen nesnenin izi sahip kararını bekler.

**11 Kasım 2026, onuncu tur — ikiden çok görüntünün birleşme çizgisi ağı; NoData'dan ayak izi ([ADR 5260](../docs/adr/5260-seamline-network-and-footprint-from-nodata.md)).**
Kapsam: **CAD + CBS**. Dayanak: ArcGIS Pro Build Seamlines (her ayak izine bir çizgi; bakış noktasına en yakın
sıralama; Geometry, Voronoi, Edge detection yöntemleri) ve Build Footprints / gdal_footprint (geçerli piksellerin
sınırı); BÖHHBÜY birleşme çizgisine kural koymaz. Kanıtlanan: yeni `cad.orthophoto.network` 2–50 ortofotonun mozaik
elemanlarını kurar (her yer onu kaplayan görüntülerden ayak izinin merkezi en yakın olanın; düğümler üç ya da daha çok
elemanın ortak köşesi, üç merkezde çevrel merkez); yeni `cad.orthophoto.footprint` NoData olmayan piksellerin sınırını
(4 komşuluk, delik ve parçalarıyla) ya da dışbükey zarfını çizer; 25 + 21 bağımsız durum (shapely; görüntüler bayt bayt),
Python, MCP; masaüstünde Mozaik birleşme çizgisi › İki görüntü | Ağ | Ayak izi. Açık: ağda radyometrik fark ve kenar
algılama, nadir yeri, alfa ve maske. Madde `[ ]` kalır.

### MAP-13 — LiDAR ve mobil haritalamayı ölçülebilir nesne üretimine taşı [ ]

**Öncelik:** P1; 3B sahne [3d.md](3d.md) ile ortak. **Kod:** [K25]–[K28], [K07].
**Araştırma:** COPC seçmeli erişim için hiyerarşi tanımlar; TBC kaydı,
sınıflamayı, çıkarımı ve gerçekleşen–tasarım farkını ayrı işler olarak
sunar. PDAL SMRF mevcut zemin süzgeci için açık başvurudur.
[COPC][S31], [TBC scanning][S14], [PDAL SMRF][S27]

- Mevcut LAS/LAZ/COPC, akan işlemler, zemin sınıflama ve kayıt sorgusunu
  kullan. Önce ihtiyaçlı yeni kapsamı ayır: kayıt/şerit uyumu, kesit/düzlem
  üzerinde düzenleme, kaynak bazlı sınıf düzeltmesi ve semantik çizgi/nesne çıkarımı.
- Kaydın kimliği dosya özeti + kalıcı kayıt konumundan üretilebilsin.
  LAS `Point Source ID` alanı tek başına bütün noktaların benzersiz kimliği
  sanılmasın. Kaynak sınıfı ile kullanıcının değişikliği ayrı tutulabilsin.
- Otomatik kayıt/ICP sonucunda kontrol noktası, örtüşme, artık,
  güvenilir kapsam ve dönüşüm tarifi raporlansın. SLAM/IMU yörüngesi,
  zaman eşleşmesi ve global kontrol bilinmiyorsa bulut “ölçüye kesin hazır” sayılmasın.
- Görsel LOD ve ölçüm/çıkarım ayrı yetenek olsun: kamera önizlemesi
  seyrek olabilir; kullanıcı nokta/mesafe/kesit sorguladığında tanımlı
  tam kaynak kapsamı okunsun. GPU önizleme sonucunun doğruluk sınırı açık olsun.
- Büyük bulutta görünür karo, öncelik, RAM/VRAM bütçesi ve iptal
  korunsun. Gaussian splatting veya foto-gerçekçi mesh eklenirse görsel
  temsil olarak bağlansın; fiziksel LiDAR/geometri ve kontrol doğruluğunun
  yerine ölçüm otoritesi yapılmasın.
- Kent ölçeğinde fotogrametrik mesh ve varlık bağlamı gerekiyorsa 3D
  Tiles 1.1 akışı [3d.md](3d.md) ile ortak değerlendirilsin. COPC'nin tam
  kayıt ölçümüyle 3B içerik akışının görevleri ayrı kalsın. [OGC 3D Tiles][S32]
- Yeni E57/diğer tarama kaynakları veya öğrenilmiş sınıflama gerekiyorsa
  ayrı sağlayıcı/eklenti yeteneği olarak değerlendirilip sözleşme, lisans,
  doğruluk ve performans kapısından geçsin; mevcut biçim desteği yeniden yazılmasın.

**CBS ortaklığı:** tam kayıt sorgusu, bölge/istatistik, sınıflama,
çıkarım sonucu ve kaynak/kalite bilgisi GIS'te de Processing olarak bulunur.
Yalnız Harita'ya özel dosya içinde saklanmış görünmez analiz sonucu oluşmaz.

**Kabul:** eğimli zemin, bordür, örtülmüş yol ve çoklu tarama içeren veriyle
işle. LOD değişirken ölçülen noktanın kimliği/değeri değişmesin. Kaynak
sınıfları korunsun, düzeltme geri alınsın; kayıt ve nesne çıkarımı bağımsız
kontrolle değerlendirilsin. Gerçek veri/süre/bellek raporu olmadan “milyar nokta hızlı” denmesin.

**6 Kasım 2026 — Tarama uyumu denetimi ([ADR 1500](../docs/adr/1500-scan-overlap-check.md)).** Kapsam işareti:
**Harita + CBS**. Araştırma: BÖHHBÜY LiDAR'a ölçüt vermiyor (yalnız m. 7(1)(h) tanım; m. 91(2) KOH_Z ürün için); USGS LBS
QL2 şeritler arası RMSDz ≤ 8 cm (örnek, bağlayıcı değil); TBC/Cyclone/TerraMatch'te kayıt ve şerit uyumu ayrı iş.
Kanıtlanan: iki taramanın tam çözünürlükte, hücre düzlemleriyle (eğim fark sayılmaz) RMSDz, sistematik kayma, en kötü
hücreler; GNSS kontrol noktalarında her taramanın KOH_Z'si; kontrolsüz bulut “ölçüye kesin hazır” sayılmaz
(`cad.pointclouds.overlap`, 26 ortak durum: eğimli zemin, kaymış şerit, yoldaki araç). Açık: ICP/kayıt, kalıcı kayıt
kimliği, sınıf düzeltme katmanı, kesit düzenleme, çıkarım, gerçek veri ölçümü.

**7 Kasım 2026 — MAP-13.2: tarama kaydı denetimi ([ADR 1800](../docs/adr/1800-scan-registration-check.md)).** Kapsam:
**Harita + CBS** (nokta bulutu bağlam sekmesi); komut Python ve MCP'de. Araştırma:
- CloudCompare ICP: durma ölçütleri, son RMS yalnız kullanılan noktalardan, 4×4 matris;
- Cyclone REGISTER 360: bulutlar arası hata, örtüşme, strength; yalnız onlara güvenilmemesi;
- Low 2004: nokta-düzlem ICP'nin doğrusal en küçük karesi.

Kanıtlanan alt maddeler:
- `cad.pointclouds.register` ikinci taramayı birinciye nokta-düzlem ICP ile oturtur ve raporlar: dönüşüm tarifi
  (merkez, ω φ κ, öteleme, 4×4 matris), önce/sonra RMS, örtüşme payı, geometrinin gücü, güvenilir kapsam hücreleri,
  kontrol noktalarında önce/sonra KOH_Z.
- Düz zeminde yatay kaymanın belirsizliği söylenir; kontrolsüz kayıt ölçüye kesin hazır sayılmaz.
- Bulut taşınmaz (salt okunur).
- Kabulden kanıtlanan: kayıt bağımsız kontrolle değerlendirildi (KOH_Z 5,0 → 0,5 cm); eğimli zemin ve çoklu tarama
  durumları.
- 31 bağımsız durum (`pointcloud_register_cases.py`); masaüstü Nokta bulutu sekmesi › Tarama kaydı.

**Açık:** dönüşümün buluta uygulanması, çoklu tarama demeti, kaba hatalı eşleşmeyi atan ağırlıklar, kalıcı kayıt
kimliği ve sınıf düzeltme katmanı, kesit düzenleme, çıkarım, gerçek veri ölçümü. Madde `[ ]` kalır.

**8 Kasım 2026, üçüncü tur — kaba hatayı atan ağırlıklar ([ADR 2300](../docs/adr/2300-scan-registration-robust-weights.md)).**
Kapsam: **Harita + CBS**. Araştırma: MathWorks `robustfit` (Huber k 1,345, %95 verim, s = MAD/0,6745), CloudCompare'in
“Final overlap”i (kırpılmış ICP). Kanıtlanan: `cad.pointclouds.register`'a `robust`: her adımda Huber ağırlıkları
(ölçek 1,4826 × ortanca |artık|) ya da en iyi eşleşmelerin kullanıcının verdiği payı; cevapta son adımın ölçeği ve
hafifletilen eşleşmeler; 0,5 m yüksek yamalı yeni taramada düz ICP 2,4 cm kayarken Huber 0,9 mm, kırpılmış 0,1 mm
(40 ortak durum, eski 31'i aynı); MCP; Tarama kaydı'nda Ağırlık satırı. Açık: dönüşümün buluta uygulanması, çoklu
tarama demeti, kenar ve örtülme ayıklaması, gerçek veriyle ölçüm.

**8 Kasım 2026, dördüncü tur — kenar ve örtülme ayıklaması ([ADR 2700](../docs/adr/2700-scan-registration-rejections.md)).**
Kapsam: **Harita + CBS**. Araştırma: PCL `CorrespondenceRejectorSurfaceNormal` (iki bulutun normalleri, eşik
kullanıcının) ve `BoundaryEstimation` (teğet düzlemde açı ölçütü, öntanımlı π/2, yarıçapla arama). Kanıtlanan:
`cad.pointclouds.register`'a `reject`: sabit noktası kenarda olan (erişim içindeki komşuların yönlerinde 90°'den büyük
boşluk) ve normalleri kullanıcının açısından çok ayrılan eşleşmeler her adımın dışında; cevapta sayılar. Yalnız ikinci
taramada duvar: düz ICP 5 cm kayar, 30° düzeltir; bordür arkası gölge (m²'de 24 nokta): düz ICP 2 cm kayar, kenar
düzeltir (52 ortak durum, eski 40'ı aynı); MCP; Tarama kaydı'nda Ayıkla satırı. Seyrek taramada kenar ölçütü çok eşleşme
atar (voksel yoğunluğa göre seçilmeli). Açık: dönüşümün buluta uygulanması, çoklu tarama demeti, gerçek veriyle ölçüm.

**9 Kasım 2026, beşinci tur — dönüşümün buluta uygulanması ([ADR 3100](../docs/adr/3100-apply-a-transform-to-a-point-cloud.md)).**
Kapsam: **Harita + CBS**. Araştırma: PDAL filters.transformation (16 sayılık satır sıralı matris, `invert`, mekânsal
başvuruya dokunmaz), CloudCompare Apply Transformation (alt satır 0 0 0 1, ters seçeneği, nesnenin dönüşüm geçmişi).
Kanıtlanan: İşlemler aracı `pointcloud.transform` (Dönüşüm uygula): noktalar afin matrisle taşınır, kaynağın ızgarasına
yarım sıfırdan uzağa yuvarlanır, öbür alanlar aynen; LAS, LAZ, COPC; kutunun köşeleriyle yazmadan önce ızgara denetimi;
beş ret; özet ortanın kayması ve dönüklük; 11 yeni ortak durum (41), Python, MCP; Tarama kaydı'nda Buluta uygula, yeniden
kayıtta RMS, kot ve KOH_Z aynı kalır. Açık: ters matris, nesnenin dönüşüm geçmişi, normallerin döndürülmesi, çoklu tarama
demeti, gerçek veriyle ölçüm.

**9 Kasım 2026, altıncı tur — ters matris ve nesnenin dönüşüm geçmişi ([ADR 3500](../docs/adr/3500-point-cloud-inverse-and-history.md)).**
Kapsam: **Harita + CBS**. Araştırma: PDAL filters.transformation'ın `invert`'ü, CloudCompare'in Apply Transformation'ı
(tersi kutusu) ve Transformation history'si. Kanıtlanan: `Affine::inverse` sabit sırayla (kofaktör bölü determinant,
satır satır; öteleme tersin satırlarıyla), Dönüşüm uygula'da Tersini uygula; yazılan bulut nesnesi Kaynak (zincirin ilk
dosyası) ve Dönüşümler (uygulanan matrisler, en yenisi sonda) özniteliklerini taşır. Üç yeni ortak durum (noktalar bayt
bayt; 44 durum), Python, MCP (zincirlenen geçmiş), masaüstü (geri gelen tarama) ve resim. Açık: çoklu tarama demeti,
eksen-açı ya da Euler girişi, dönüşümün dosyasız nesnede tutulması, gerçek veri ölçümü.

**9 Kasım 2026, yedinci tur — son dönüşümü geri alma ([ADR 3900](../docs/adr/3900-point-cloud-undo-last-transform.md)).**
Kapsam: **Harita + CBS**. Dayanak: CloudCompare'in geçmiş matrisinin tersiyle eski yere dönmesi. Kanıtlanan: Dönüşüm
uygula'nın Son dönüşümü geri al'ı bulutun geçmişindeki son matrisin tersini uygular, matris yazılmaz; o adım geçmişten
düşer (kalmazsa Dönüşümler yazılmaz); geçmişsiz bulutta ret. 3 yeni bağımsız durum (47; noktalar bayt bayt), Python,
MCP, masaüstü ve resimler. Açık: çoklu tarama demeti, eksen-açı/Euler girişi, gerçek veri ölçümü.

**10 Kasım 2026, sekizinci tur — dönüşümün eksen ve açıyla verilmesi ([ADR 4300](../docs/adr/4300-point-cloud-axis-angle.md)).**
Kapsam: **Harita + CBS**. Araştırma: CloudCompare'in Apply Transformation'ı (eksen ve açı derece; Euler açılarının
sırası belgede yazmıyor, bu yüzden eklenmedi). Kanıtlanan: Dönüşüm uygula'da Dönüşüm = Eksen ve açı: eksen, açı (sağ
el kuralı), merkez (boş: bulutun kutusunun ortası), öteleme; çekirdek Rodrigues satırlarını sabit sırayla ve Tarama
kaydı'nın tarifiyle tek matrise çevirir, geçmişe matris yazılır; üç ret. 6 yeni bağımsız durum (53; noktalar bayt
bayt), Python (kuaterniyonla), MCP, masaüstü ve resimler. Açık: çoklu tarama demeti, dönüşümün dosyasız nesnede
tutulması, gerçek veri ölçümü, Euler açıları (kaynak).

**10 Kasım 2026, dokuzuncu tur — tarama ağı dengelemesi ([ADR 4720](../docs/adr/4720-scan-network-adjustment.md)).**
Kapsam: **Harita + CBS** (nokta bulutu). Dayanak: Leica Cyclone REGISTER 360'ın demeti (bağların hatası ve örtüşmesi,
Constraint List), FARO/E57'nin nesnedeki konumu, KentOS'un GNSS ağ dengelemesi (bazlar ölçü, noktalar bilinmeyen);
mevzuat: TKGM yersel LİDAR esasları (oturumda iki kontrol noktası, m. 46(4) ±15 cm); çok taramalı kaydın artığına resmî
sınır yok. Kanıtlanan: yeni `cad.pointclouds.network` üç ve daha çok taramayı birlikte kaydeder: her bağ Tarama kaydı gibi
kaydedilir, ölçüsü ve normal matrisi ağın merkezine taşınır, sabit olmayan taramaların düzeltmeleri en küçük karelerle
(Cholesky) dengelenir; her taramanın matrisi ve yatay gücü, bağların artığı ve kayması, döngülerin kapanmaması. Huber
ağırlığıyla bilinen kaymalar 1 cm içinde (ağırlıksızda çatı kenarları 2,5 cm saptırır). 22 bağımsız durum, çekirdek
testleri, Python (döngüde artıklar kapanmamayı siler), MCP, masaüstü Nokta bulutu › Tarama ağı. Açık: dönüşümün dosyasız
nesnede tutulması, dış döngü ve kontrol noktalarının ağa girmesi; Euler açıları artık kaynaklı.

**11 Kasım 2026, onuncu tur — dosyasız konum, Euler açıları, ağda dış döngü ([ADR 5100](../docs/adr/5100-point-cloud-pose-euler-and-network-rounds.md)).**
Kapsam: **Harita + CBS** (nokta bulutu). Dayanak: OGC GeoPose 1.0 Requirement 13 (ENU, dönmüş z → y′ → x″, derece) ve
CloudCompare'in `initFromParameters` kaynağı (Tait-Bryan Z1Y2X3, R = Rz·Ry·Rx) aynı matrisi verir; E57, RIEGL SOP, PTX,
FARO konumu tarama başına tutar; Türk resmî metinlerinde Euler sırası yok. Kanıtlanan:
- konum dosya başına (`.kcad` şema 251, `sources[].pose`, katı dönüşüm); yeni `cad.pointclouds.place` (matris, eksen ve
  açı, Euler açıları; konumdan sonra; Konumu kaldır; tek geri alma adımı); sorgu, bölge, profil, uyum, kayıt, ağ, çizim
  ve XYZ sor konumu izler; Dönüşüm uygula konumu dosyaya yazar, öbür araçlar nedeniyle reddeder;
- Dönüşüm uygula'ya Euler açıları (Sapma Z, Yunuslama Y, Yatış X);
- `cad.pointclouds.network`'e `rounds` (dış döngü: bağlar her turda taramaların bir önceki turdaki yerinden yeniden
  kaydedilir; turların kayması 374 → 5,2 → 0,84 → 0,3 mm, gürültü tabanında kalır; bilinen kaymalara uzaklık ~5 mm,
  veriden);
- 26 yeni bağımsız durum (place), işlemlerde 6 yeni (59), ağda 5 yeni (27), `.kcad` örneği ve üç bozuk dosya; Python,
  MCP, masaüstü Nokta bulutu › Bulutu konumla, Tarama ağı'nda Nesnede tut ve Dış döngü (tur); resimler
  `.run/gui-evidence/map-13-10/`.

Açık: kontrol noktalarının ağa ölçü olarak girmesi; dosyaları farklı konumlu sanal bulutta Dönüşüm uygula; gerçek veri
ölçümü. Madde `[ ]` kalır.

### MAP-14 — Kırık hatlı ve kaynağı izlenen mühendislik yüzeyi geliştir [ ]

**Öncelik:** P1, MAP-02/03/07 üzerine. **Kod:** [K28]–[K30], [K03].
**Araştırma:** NetSurf araziyi üretim kaynağı olarak kullanıyor; Civil 3D
sınırın türü ve işlem sırasının etkisini açıklar. [NetSurf][S02],
[Surface Boundaries][S09]

- Mevcut Delaunay motoru üzerine kalıcı yüzey tarifi tasarla: kaynak
  nokta kümeleri, kabul edilmiş sınıflar, kırık hat, dış/iç sınır, maskeler,
  düzenleme adımları ve sürüm. Son üçgen listesi tek kaynak olmasın.
- Constrained Delaunay/kırık hat ekleme, çakışan kot, aynı XY farklı Z,
  çok yakın nokta, tekrarlı nokta ve geçersiz sınır politikasını açıklaştır.
  2.5B z=f(x,y) TIN ile düşey/üst üste yüzey içeren gerçek 3B mesh ayrı yetenek olsun.
- Nokta ekle/sil/kot değiştir, kenar değiştir, üçgen dışla, sınır/kırık
  hat düzenle ve yüzey birleştir işlemleri geçmişten yeniden üretilebilsin.
  Bir görsel gizleme kararı analizden veri çıkarma kararıyla karıştırılmasın.
- Kaynak değiştiğinde yalnız etkilenen bölge yeniden kurulabilsin;
  kaynakları eksik veya eski olan yüzey durumunu söylesin. Tüm bağlı
  kontur, profil, hacim ve pafta sonuçları aynı yüzey revizyonuna bağlansın.
- Mevcut DEM kontur/analizini kullan; TIN konturu gerekiyorsa analitik
  üçgen kesişiminden üret. Yumuşatma yalnız sunum türevi olsun; orijinal
  yüzeyi ve hesap kotunu değiştirmesin. Kontur sıklığı kalite belirsizliğini saklamasın.
- CPU doğruluk modeli ve GPU görüntü/hesap hızlandırması ayrışsın.
  Tile sınırında çatlak, komşu yüzeyde dikiş ve bellek sınırı gerçek
  büyük veriyle sınansın. Kod içindeki 400 milyon nokta sabiti performans kanıtı değildir.

**CBS ortaklığı:** yüzey kaynağı, sorgu, kontur, türev raster ve kalite
GIS'te de tüketilir. UGRID/NetCDF mesh okuyucusu korunur; düzenlenebilir
mühendislik yüzeyiyle aynı sözleşmeymiş gibi genişletilmez.

**6 Kasım 2026 — Harita projesinde arazi yüzeyi ([ADR 1520](../docs/adr/1520-map-project-terrain-surfaces.md)).**
Kapsam işareti: **Harita + Yol** (CBS yüzeyi analiz sekmesinden tüketir). Araştırma: BÖHHBÜY m. 6(1)(l) SAM'ı üçgensel
biçimde tanımlar, m. 45(1)(c) ≥ 25 nokta/ha, m. 63 ve m. 78(1)(c–g) eş yükseklik eğrisi (aralık ölçeğe bağlı, her
beşinci kalın); NetSURF yüzeyi harita üretiminin kaynağı yapar; Civil 3D yüzeyi tanım listesidir. Kanıtlanan: yol'un
yüzey tarifi ve bütün `road.terrains.*` komutları Harita projesinde çalışır, Arazi sekmesinin Yüzey/Analiz/İşlemler
panelleri Harita'da açılır (Tesviye, Drenaj Yol'da kalır); `.kcad` şema 195 harita projesinin yalnız yüzeylerini
yazar; eğri aralığı m. 78(1)(c)'ye göre ölçekten başlar. Açık: düzenleme adımları ve geçmişten yeniden üretim, aynı
XY/farklı Z raporu, bölgesel yeniden kurma ve revizyon bağı, m. 78(1)(e–g) kartografik kurallar, gerçek veri ölçümü.

**7 Kasım 2026 — Yüzey düzenlemeleri ([ADR 1560](../docs/adr/1560-terrain-surface-edits.md)).** Kapsam: **Harita +
Yol**. Araştırma: Civil 3D yüzey tanımının Edits listesi (Add Point, Modify Point, Add Line, Swap Edge…), BricsCAD TIN
tanımları; BÖHHBÜY m. 63(1) morfoloji, m. 45(1)(c) karakteristik noktalar. Kanıtlanan: tarifin sıralı `edits`'i (nokta
ekle, kot değiştir, kenar ekle/çevir, üçgen sil) her kuruluşta kaynaklardan sonra uygulanır; yapılamayan silinmez,
nedeniyle söylenir; `.kcad` şema 196; 17+1 bağımsız (Triangle) durum; masaüstünde çizimden seçimli dört araç, silinen
üçgen çizimde görünür. Açık: sınır/kırık hattın pencereden düzenlenmesi, yüzey birleştir, bölgesel yeniden kurma ve
revizyon bağı, düzenlemeyi kapatma.

**7 Kasım 2026 — MAP-14.2: pafta eş yükselti eğrileri ([ADR 1820](../docs/adr/1820-sheet-contours-by-article-78.md)).**
Kapsam: **Harita + Yol**; komut Python ve MCP'de. Araştırma: BÖHHBÜY 2018 m. 78(1)(c)–(g) ve Ek-3 0001–0005 resmî
metinden (aralık, 0,25/0,13 mm, 2 ve 20 mm eşikleri, 200 mm'de 1,4 mm kot yazısı, kesik yardımcı eğri, detay kesmeme).

Kanıtlanan alt maddeler:
- `road.terrains.sheetcontours` eğrileri paftaya m. 78'e göre çizer: dik yerde yalnız kalın, düz yerde yarım aralıkta
  yardımcı eğri (üçgen başına), kalın eğrilere maskeli kot yazısı (üstü yokuşa), detay katmanlarının kapalı nesneleri
  kesilir; değerler kural paketinin verisi.
- Görsel gizleme veri çıkarmaz: yazının boşluğu maskedir, eğri bölünmez; yüzey ve hesap kotu değişmez.
- Çekirdeğin seviye izlemesine üçgen süzgeci eklendi; mevcut eğriler bit bit aynı.
- 27 bağımsız durum (`road_sheet_contour_cases.py`, Triangle); masaüstü Arazi › Yüzey › Pafta eğrileri.

**Açık:** yardımcı eğrinin 5/1 mm deseni, çift çizgili detayın kenar çizgilerinden tanınması, yazı genişliğine göre
gerçek boşluk, yeniden çizimde tutulması, m. 78(1)(ğ) karakteristik kotlar; düzenleme adımlarının kapatılması, yüzey
birleştirme, bölgesel yeniden kurma. Madde `[ ]` kalır.

**Kabul:** bordür kırık hattı, gölet deliği, şev, aynı XY/farklı Z ve
kaynak nokta revizyonu içeren yüzey kur. Kırık hat korunumu, sınır dışı
üçgenler, kot sorgusu ve kontur bağımsız başvuruyla doğrulansın. Save–reopen
ve tariften yeniden kurma aynı sonucu versin; iptalde eski geçerli yüzey kalsın.

**8 Kasım 2026, üçüncü tur — tepe ve çukur kotları ([ADR 2320](../docs/adr/2320-sheet-summit-and-pit-heights.md)).**
Kapsam: **Harita** (Arazi › Yüzey). Dayanak: BÖHHBÜY m. 78(1)(ğ) (PDF'in metni 8 Kasım 2026'da okundu), Ek-3 0004.
Kanıtlanan: `road.terrains.sheetcontours`'a `spots`: en içteki kapalı kalın ya da ara eğrinin içindeki en yüksek
(çukurda en alçak) yüzey köşesi, detayın içindeki köşe sayılmadan, kotu dm'ye kadar; paket sürüm 2 `spotHeight` 1,2 mm;
yeni çanak yüzeyiyle çukur durumu; 32 ortak durum, MCP; Pafta eğrileri'nde kutu. Açık: şev üstü ve dibi kotları,
yardımcı eğrinin 5/1 mm deseni (komutun nesne biçimi önce `linePattern` almalı), yüzey birleştirme.

**8 Kasım 2026, dördüncü tur — yardımcı eğrinin 5/1 mm deseni ([ADR 2720](../docs/adr/2720-auxiliary-contour-pattern.md)).**
Kapsam: **Harita + Yol**. Dayanak: BÖHHBÜY Ek-3 0003 (5 mm çizgi, 1 mm boşluk), ADR 0313'ün proje çizgi tipleri.
Kanıtlanan: `cad.entities.create`'in nesnesi `linePattern` alır (ADR 0313'ün kuralı; olmayan ad `line_type_not_found`);
kural paketine `auxiliaryPattern` (sürüm 3); `road.terrains.sheetcontours` yardımcı eğrileri “Yardımcı eğri (paket)”
proje çizgi tipiyle çizer, tip yoksa ekler (proje ayarı, geri almada kalır), varsa projedekini kullanır; create 86,
pafta eğrileri 36 ortak durum, MCP (`.kcad` geri okuması), masaüstü testi ve resim (1:1000'de 5 m / 1 m). Açık: şev
üstü ve dibi kotları, yüzey birleştirme, bölgesel yeniden kurma.

**9 Kasım 2026, beşinci tur — şev üstü ve dibi kotları ([ADR 3120](../docs/adr/3120-sheet-slope-top-and-bottom-heights.md)).**
Kapsam: **Harita + Yol**. Dayanak: BÖHHBÜY m. 78(1)(ğ) (şev, dip ve üstlerindeki karakteristik noktalar, kotları dm'ye
kadar; yönetmelik hangi noktanın karakteristik olduğunu söylemez), Ek-3 0004. Kanıtlanan: `road.terrains.sheetcontours`'a
`slopes` (üst ve dip katmanları): çizgi ve çoklu çizgilerin köşeleri, ortak köşe bir kez, kot yüzeyden, yüzeyin dışındaki
köşe sayılır; tepe ve çukurdan sonra `slopeTop`, `slopeBottom`; üç ret; 44 ortak durum (36'dan), Python, MCP; masaüstünde
Şevler (ğ) satırı, katmanlar adlarından. Açık: ölçmecinin seçtiği öbür noktalar, yüzey birleştirme, bölgesel yeniden kurma.

**9 Kasım 2026, altıncı tur — ölçmecinin seçtiği noktaların kotları ([ADR 3520](../docs/adr/3520-sheet-chosen-point-heights.md)).**
Kapsam: **Harita + Yol**. Dayanak: BÖHHBÜY m. 78(1)(ğ) (“gerekli görülen diğer noktalar” işaretlenerek kotları dm'ye
kadar; hangileri olduğunu yönetmelik söylemez), m. 63, Ek-3 0004; Civil 3D 2023 kılavuzu (yüzeyden kot ile noktanın kendi
kotu ayrı, değiştirmek açık komut). Kanıtlanan: `road.terrains.sheetcontours`'a `points` (nokta katmanları): kendi kotu
varsa o (yüzeyinki `surface`'ta), yoksa yüzeyden; aynı yer bir kez; kotsuz ve yüzey dışındaki nokta sayılır; yalnız kot
yazısı yazılır; not en büyük farkı ve yerini söyler; `chosen` türü şevlerden sonra; iki ret; 49 ortak durum (44'ten),
Python, MCP; masaüstünde Seçilen noktalar (ğ) satırı. Açık: yüzey birleştirme, bölgesel yeniden kurma, fark eşiği ve
m. 63(2) yerleşimi (kaynak beklenir).

**9 Kasım 2026, yedinci tur — yüzey yapıştırma ([ADR 3920](../docs/adr/3920-terrain-surface-paste.md)).** Kapsam:
**Harita + Yol**. Dayanak: Civil 3D 2023 “To Paste Surfaces” (yapıştırılan, kapladığı kısmın yerine geçer; Edits'e Paste
Surface öğesi olarak eklenir), OpenRoads “Create Complex Terrain Model” (Merge ortak alanda birincil modelin verisini
atar, ortak kenarların çevresini yeniden üçgenler; sıra kritik); ikisi 9 Kasım 2026'da okundu. Kanıtlanan: tarifin sıralı
düzenlemelerine `paste` (projenin başka bir yüzeyi): kaplanan kayıtlar ve dış çizgiye değen kırık hat parçaları gider,
yapıştırılanın köşeleri ve kenarları gelir, üçgenleri aynen kurulur; sonraki düzenlemeler köşelerine de uygulanır;
olmayan, döngüye giren (yalnız tariflerden karar) ve kurulamayan yüzey söylenir, kendini yapıştırma ret; yapıştırılan
değişince yapıştıran eskir; `.kcad` şema 214; 7 + 1 bağımsız durum (Triangle, kesirler; dolgunun üçgenlemesinin tekliği
doğrulanır), Python `road.paste`, MCP; masaüstünde Düzenlemeler'e Yapıştırılacak yüzey ve Yüzey yapıştır. Açık: bölgesel
yeniden kurma, fark eşiği ve m. 63(2) yerleşimi (kaynak beklenir).

**10 Kasım 2026, sekizinci tur — yalnız değişenin yazılması ([ADR 4320](../docs/adr/4320-regional-redraw-of-surface-drawings.md)).**
Kapsam: **Harita + Yol**. Dayanak: Esri ArcGIS Pro “Edit a terrain dataset” (kirli alan karo tabanlı, kurma karoyu ve
sekiz komşusunu işler) ve ArcMap “Displaying dirty areas of a terrain”, Civil 3D 2025 (eskime, Rebuild, Rebuild -
Automatic); üçü 10 Kasım 2026'da okundu. KentOS üçgenleri saklamaz (ADR 0900 §10); saklanan, yüzeyden çizilenlerdir.
Kanıtlanan: `road.project.rebuild`'e `regional`: çizim kopyada yeniden yapılıp tam karşılaştırılır; aynı çıkan çizim
yazılmaz (kaydın damgası yenilenir), çizgi çiziminde (tek renk ve saydamlıkta yazısız çizgiler) aynı çıkan çizgiler
kimliği ve yeriyle kalır, değişenler yazılır, öbür değişen çizim bütün; cevapta `kept` ve `region` (değişen bölgenin
kutusu); sonuç bütün yeniden çizimle nesne nesne aynı (kayıt özeti ve damgalar dahil); 23 bağımsız durum (Triangle,
kesirli eğriler, belgenin nesne sırası), Python, MCP; masaüstünde Proje ağacı'nda **Yalnız değişeni yaz** (öntanımlı
açık). Açık: pafta eğrilerinin kayıtlı çizim olması, kendiliğinden yeniden üretimin yalnız değişeni yazması, karolu
hesap (gerçek veri), fark eşiği ve m. 63(2) yerleşimi (kaynak beklenir).

**10 Kasım 2026, dokuzuncu tur — pafta eğrileri kayıtlı çizim; m. 63(2) kotları ve m. 93(1)(c) karşılaştırması ([ADR 4740](../docs/adr/4740-kept-sheet-contours-and-built-up-heights.md)).**
Kapsam: **Harita + Yol**. Dayanak: BÖHHBÜY m. 63(2), 91(2), 93(1) (10 Kasım 2026'da okundu; 2025 değişikliği bu
maddeleri değiştirmedi); Civil 3D'nin Spot Levels On Grid ve Create Points – Surface › On Grid'i, OpenRoads'un kurallı
arazi modeli, ArcGIS Pro'nun canlı ve bağsız eğrisi. Kanıtlanan: pafta eğrileri yüzeyin ve okuduğu katmanların (yeni
`layer` kaynağı: geometrinin damgası) damgasıyla kayıtlı çizimdir, eskir ve yeniden üretilir; yalnız değişeni yaz
kuralı sırayı korur (aynı renkli yazısız çizgiler serbest, maskeli yazı ve nokta sırasını korur) ve elle de
kendiliğinden de projenin ayarıdır (`rebuildWhole`, `road.project.edit`'in `regional`'ı, `.kcad` şema 246);
`builtUp` ile yollarda ve yerleşik alanın ızgarasında paftada 2 cm'de bir kot (paketin `heightEvery`'si); seçilen
noktaların ölçülen kotu yüzeyle m. 93(1)(c)'nin 1,5 · KOH_Z sınırına göre karşılaştırılır (`check`, uyarı
`section_check_exceeded`); 71 bağımsız durum (22 yeni), regional ve proje durumları, `.kcad` örneği, Python, MCP,
masaüstünde Yerleşik alan (63/2) satırı ve özet. Açık: katman damgasının dizinden okunması, ızgaranın taban noktası,
kesit kontrolünün kendisi, karolu hesap (gerçek veri).

**11 Kasım 2026, onuncu tur — kesit kontrolü; m. 63(2) ızgarasının taban noktası ve dönmesi ([ADR 5120](../docs/adr/5120-section-check-and-turned-built-up-grid.md)).**
Kapsam: **Harita + Yol**. Dayanak: BÖHHBÜY m. 93(1)(a)–(c) ve 63(2) (metinden, 11 Kasım 2026); Civil 3D'nin ızgara
noktaları (taban noktası, hücre, isteğe bağlı dönme). Kanıtlanan: yeni `road.terrains.sectioncheck` (iki kontrol
noktası arasında kesit; kotlar eğrilerden enterpolasyonla; KOH 1,5 · KOH_Z'yle, aralık 20 m'yle; `outside`, `offLine`,
`noContour`; yeni uyarı `section_spacing_exceeded`, ret `not_a_height_point`), paket sürüm 5 (`spacing`),
`builtUp.origin`/`rotation`, katman damgası katman dizininden. 35 + 74 bağımsız durum, Python, MCP, masaüstü (Izgara
(63/2) satırı, Kesit kontrolü… penceresi) ve resimler. Açık: kesitin çizimde gösterilmesi ve projede saklanması, karolu
hesap (gerçek veri).

### MAP-15 — Saha kotlandırması, profil ve kazı/dolguyu aynı tasarıma bağla [ ]

**Öncelik:** P1; tam yol/koridor için [road.md](road.md) esas. **Kod:** [K30]–[K32], [K40].
**Araştırma:** OpenSite ilişkili saha/tesviye tasarımı, Netpro yol ve
kesit/metraj akışı sunuyor. Bunların bütünü bir polylineda M değeri
tutmakla elde edilmez. [OpenSite][S11], [Netpro][S05]

- Meydan, otopark, park, platform, şev ve basit bağlantı rampası için
  hedef kot/eğim, referans kenar/yüzey ve gün ışığına çıkış gibi ilişkili
  tasarım öğeleri oluştur. Düşey değer yalnız serbest öznitelik olmasın.
- Mevcut LRS/istasyon ve mesh profilini tekrar kullan. Bir profil;
  güzergâh ve yüzey revizyonunu, istasyon tanımını, düşey abartıyı ve kot
  referansını bilsin. Boy/en kesit tek seferlik çizgi çıktısından canlı türeve taşınsın.
- Tasarım ile mevcut yüzeyin karşılaştırmasını tanımlı ortak kapsamda
  yap. TIN–TIN, raster veya kesit yöntemi seçildiyse yöntem, çözünürlük,
  eksik alan ve sayısal hata sınırı raporda bulunsun; farklı sonuçlar
  açıklamasız aynı “hacim” başlığı altında sunulmasın.
- Kazı/dolgu sınırı, sıfır hattı, malzeme bölgesi, kabarma/sıkışma
  katsayısı ve stok sahası ayrı parametre olsun. Geometrik hacim ile
  iş/malzeme miktarı ve maliyet farklı hesaplar olarak tutulabilsin.
- Akış yönü/çukur/su birikme denetimi yüzey kalitesini ve çıkış
  sınırını dikkate alsın. Basit eğim analizi hidrolik taşkın simülasyonu
  diye sunulmasın; ilgili çözücü/afet işi [3d.md](3d.md) ile bağlansın.
- Yol yatay/düşey güzergâhı, dever, şablon ve koridor için paralel
  motor yazma. Ortak yüzey ve tasarım bağı üzerinden road planının
  yeteneklerini Harita projesinde kullanılabilir hale getir.

**CBS ortaklığı:** yüzey/profil sorgusu, kazı-dolgu bölgeleri, miktar
tablosu, kaynak ve kapsam GIS'te analiz aracı/katmanı olarak kullanılmalı.
GIS'in tematik fark haritası aynı hesap sonucunu göstermeli.

**Kabul:** bir platformun kotunu değiştir; şev, kesit, hacim ve rapor
birlikte güncellensin. Delikli/örtüşmeyen yüzeylerde kapsam ve dışlanan
bölge açıklansın. Basit prizmatik örnekte analitik hacim; gerçek örnekte
bağımsız yöntem karşılaştırması yap. İptal ve Undo bütün türevleri kapsasın.

**7 Kasım 2026 — Harita projesinde tesviye ve drenaj ([ADR 1580](../docs/adr/1580-map-project-grading-and-drainage.md)).**
Kapsam: **Harita + Yol**. Araştırma: OpenSite saha tasarımını yoldan ayrı sunar (arazi, kazı/dolgu, drenaj); Civil 3D
grading koridordan bağımsız; Planlı Alanlar İmar Yönetmeliği tabii/tesviye edilmiş zemin. Kanıtlanan: platform (taban
kotu, eğim/yön, şevler, gün ışığı, dengeleme) ve drenaj (gölet, damla, havza, debi) Harita projesinde; `.kcad` şema 197
harita projesinin platformlarını yazar; Arazi sekmesinin Tesviye ve Drenaj panelleri Harita'da. Açık: hacim yöntemi ve
hata sınırı raporu, kabarma/sıkışma ve malzeme, stok sahası, canlı kesit türevi.

**7 Kasım 2026 — Hacim yöntemi ve katsayılar ([ADR 1600](../docs/adr/1600-surface-volume-method-and-factors.md)).**
Kapsam: **Harita + Yol** (CBS aynı hesabı tüketir). Araştırma: Civil 3D Volumes Dashboard (kazı/dolgu katsayısı,
düzeltilmiş ve düzeltilmemiş hacim ayrı); KTŞ 2013'te hacim dönüşüm katsayısı yok, değer uydurulmadı. Kanıtlanan:
`road.terrains.compare` `method` (tin | grid+cell), ızgarada kesin TIN–TIN hacmi yanında (yöntem farkı açık),
`cutFactor`/`fillFactor` ile ayrı `adjusted`; 15 bağımsız durum. Açık: kesit yöntemi, malzeme bölgesi, stok, sıfır
hattının çizimi, tematik fark haritası.

**7 Kasım 2026 — Sıfır hattı ([ADR 1620](../docs/adr/1620-cut-fill-zero-line.md)).** Kapsam: **Harita + Yol**.
Araştırma: Civil 3D hacim yüzeyinin sıfır eğrisi, OpenSite'ın kazı/dolgu ayrımı. Kanıtlanan: `road.terrains.zeroline`
iki yüzeyin farkının sıfır olduğu çizgileri tabanın kotuyla 3B çoklu çizgi yazar (tek adım “Sıfır hattı”), çakışan alanı
söyler; 23 bağımsız durum; Fark'ta Sıfır hattını çiz. Açık: kazı/dolgu bölgelerinin alan olarak yazılması, canlı
güncelleme.

**7 Kasım 2026, ikinci tur — Kazı ve dolgu bölgeleri ([ADR 1840](../docs/adr/1840-cut-and-fill-zones.md)).** Kapsam:
**Harita + Yol** (CBS aynı sayıları öznitelikten okur). Araştırma: ArcGIS Surface Difference (Volume/SArea/Code
çokgenleri, aynı sınıfın bitişik parçaları tek çokgen), Civil 3D Volumes Dashboard (datumla bantlama), OpenRoads
Create Cut Fill Volumes. Kanıtlanan: `road.terrains.cutfill` farkın bölgelerini delikli alan olarak yazar (bantsız
kazı/dolgu ya da `interval` bantları), alan ve hacim öznitelikte, bölgelerin hacmi `road.terrains.compare`'in kesin
hacmi; çakışık alan bölge olmaz; çizim iki yüzeyin damgasıyla tutulur (yüzey değişince eskir, yeniden üretilir),
`.kcad` şema 205; 33 bağımsız durum (shapely ile birleştirme, proje koordinatlarında da); Fark'ta Kazı ve dolgu
bölgelerini çiz. Açık: malzeme bölgesi, stok sahası, bölge yazısı ve miktar tablosu, kesit yöntemi.

**8 Kasım 2026, üçüncü tur — bölge yazısı ve miktar tablosu ([ADR 2340](../docs/adr/2340-cut-fill-zone-labels-and-quantity-table.md)).**
Kapsam: **Harita + Yol**. Araştırma: Civil 3D Volumes Dashboard'un “Insert Cut/Fill Summary”si (güncellenmeyen blok
tablo), GEOS'un InteriorPointArea'sı. Kanıtlanan: `road.terrains.cutfill`'e `labels` (bölgenin içine tür ve hacim,
çekirdeğin iç noktasında) ve `table` (bölgeler, kazı, dolgu, net; iki ondalık; Tablo aracının sütun sığdırmasıyla);
ikisi de tutulan çizimin parçası, yüzey değişince yeniden çizilir; 38 ortak durum (GEOS'la aynı yer), MCP; Fark'ta
Bölgelere satırı. Açık: bölgenin derinlik yazısı, malzeme bölgesi, stok sahası, kesit yöntemi.

**8 Kasım 2026, dördüncü tur — bölgenin en derin yeri ([ADR 2740](../docs/adr/2740-cut-fill-zone-deepest-places.md)).**
Kapsam: **Harita + Yol**. Dayanak: örtüşme parçasında farkın doğrusallığı (uç değer köşede), Civil 3D'nin kot
aralıklı hacim yüzeyi. Kanıtlanan: çekirdek her bölgenin en derin yerini parçalarının köşelerinden verir (1 nm içinde
eşitse en batı, sonra en güney); `road.terrains.cutfill`'de `deepest`/`depth` ve istenince `depths` (nokta ve
“derinlik/yükseklik” yazısı); 44 ortak durum (shapely'li başvuru), MCP; Fark'ta En derin yer kutusu. Açık: malzeme
bölgesi, stok sahası, kesit yöntemi.

**9 Kasım 2026, beşinci tur — stok hacmi ([ADR 3140](../docs/adr/3140-stockpile-volume-over-a-boundary-base.md)).**
Kapsam: **Harita + Yol**. Araştırma: Pix4D'nin hacim tabanları (üçgenlenmiş, eğimli düzlem, ortalama, en alçak, en yüksek,
verilen kot; kazı tabanın üstü, dolgu altı, toplam ikisi) ve taban seçimi önerisi. Kanıtlanan: `road.terrains.stockpile`
(salt okunur): sınırın dış köşelerinin yüzeydeki kotlarından yatay ya da eğimli (düşey en küçük kareler) taban ya da
verilen kot; yüzeyin üçgenleri sınırın halkalarıyla kırpılır, farkın sıfırında bölünür, doğrusal fark kesin tümlenir;
yeni ret kodu `invalid_stockpile`, uyarı `terrain_no_data`; 25 ortak durum (kesin kesirli başvuru), Python, MCP;
masaüstünde Arazi › Analiz › Stok hacmi. Açık: üçgenlenmiş taban, çizimde gösterim, hacmin hata tahmini, malzeme bölgesi,
kesit yöntemi.

**9 Kasım 2026, altıncı tur — malzeme bölgeleri ([ADR 3540](../docs/adr/3540-material-zones-in-a-surface-comparison.md)).**
Kapsam: **Harita + Yol**. Araştırma: Civil 3D Volumes Dashboard'un sınırlı hacimleri (Add Bounded Volume: sınır nesnesi,
satırında kazı/dolgu katsayısı ve düzeltilmiş hacim); katsayı ve malzeme adı kullanıcının. Kanıtlanan:
`road.terrains.compare`'e `zones` (ad, kapalı sınır, kendi katsayıları): bindirme parçalarının üçgenleri bölgeyi kırpar,
fark momentlerle kesin tümlenir; bölgeler 1 mm²'den çok örtüşemez; `zones`, `rest` (bölge dışı) ve `zoned` (malzemeye
göre katsayılı toplam); taşan bölgeye uyarı; 24 durumluk ayrı dosya (shapely'li başvuru), Python, MCP; Fark'ta Malzeme
bölgeleri satırı (katmanın kapalı nesneleri, ad ve katsayılar öznitelikten), tablo ve çubuklar. Açık: kesit yöntemi,
üçgenlenmiş taban, bölgelerin çizime yazılması.

**9 Kasım 2026, yedinci tur — stokta köşelerden üçgenlenmiş taban ([ADR 3940](../docs/adr/3940-stockpile-triangulated-base.md)).**
Kapsam: **Harita + Yol**. Dayanak: Pix4D'nin hacim tabanları (Triangulated: bütün köşeler bağlanır; sınır görünüyor ve
çevre düz değilse önerilen taban), ADR 3140'ın okuması. Kanıtlanan: `road.terrains.stockpile`'a `triangulated`: dış
köşeler yüzeydeki kotlarıyla çekirdeğin kısıtlı Delaunay'ıyla halkanın içinde üçgenlenir, her üçgen kendi düzlemi;
hacim yüzey üçgeni × taban üçgeni parçalarında kesin tümlenir; cevapta düzlem yerine üçgenler; dört köşe bir çemberdeyse
köşegen notta söylenir; 5 yeni bağımsız durum (30; Triangle, kesirler, üçgenlemenin tekliği doğrulanır), Python (kendi
hesabıyla), MCP; masaüstünde Taban › Üçgenlenmiş. Açık: kesit yöntemi, bölgelerin çizime yazılması.

**10 Kasım 2026, sekizinci tur — karşılaştırmada kesit yöntemi ([ADR 4340](../docs/adr/4340-surface-comparison-by-sections.md)).**
Kapsam: **Harita + Yol**. Dayanak: Civil 3D 2024 “About Analyzing Sectional Volumes” (Average End Area, Prismoidal:
ortada ek kesit, Composite; 10 Kasım 2026'da okundu), yolun `kentos.end-area/1` ve `kentos.prismoidal/1`'i (ADR 0906).
Kanıtlanan: `road.terrains.compare`'e `method: sections`: semti verilen eksene dik paralel kesitler (`interval`,
`azimuth`), her kesitin kazı ve dolgu alanı iki yüzeyin ortak yerinde farkın kesin integrali (sıfırda bölünür), hacim
ortalama alan ya da `formula: prismoidal` ile ortadaki gerçek kesitle; kesin TIN `exact`'te yanında, plan alanları
TIN'in; dokuz ret; 27 bağımsız durum (kafes yüzeylerde kesin integral), çekirdekte analitik sınama (düzlemde ortalama alan
kesin, üçgen planda prizmoidal kesin), Python (testin kapalı formülleri), MCP; masaüstünde Fark › Yöntem › Kesit, kesit
alanları grafiği ve Kesitler tablosu. Açık: malzeme bölgelerinin ve kesitlerin çizime yazılması, aks boyunca kesit.

**10 Kasım 2026, dokuzuncu tur — aks boyunca kesit; kesitlerin ve malzeme bölgelerinin çizime yazılması ([ADR 4760](../docs/adr/4760-sections-along-an-axis-and-materials-drawn.md)).**
Kapsam: **Harita + Yol**. Dayanak: KGM 2019 teknik şartnamesi (enkesit aralığı, genişlik, kübaj), ÇŞB pozlarının kazı
sınıfları; Netcad'in Enkesit Çiz penceresi ve Enkesitlerden Hacim Hesabı cetveli (ekran resimleri kaydedildi), Civil
3D'nin örnek çizgileri, OpenRoads'un End Area Volumes Report'u. Kanıtlanan: `road.terrains.compare`'e çizimdeki eksen
(`axis`, `left`, `right`, `corners`: kurpta yarıçap doğrultusunda, köşede açıortaya dik kesit; boy aks boyunca;
çekirdek `volume_sections::along_axis`); `road.terrains.cutfill`'e `sections` (kesit çizgisi, solda km, sağda alanlar,
`start`, Netcad'in sütunlarıyla kübaj cetveli) ve `materials` (bölgelerin içine adı ve hacimleri, malzeme tablosu;
taşan malzeme uyarılır); aks ve sınır katmanları çizimin kaynağı; 43 + 58 bağımsız durum, Python, MCP, masaüstünde
Eksen, Sola/Sağa genişlik, Eksen noktalarında da, Başlangıç km. Açık: kesit sayfaları, kesik koni formülü ve Brükner,
Netcad'in ek kesitleri.

**11 Kasım 2026, onuncu tur — kesik koni formülü ve Brükner değeri ([ADR 5140](../docs/adr/5140-frustum-formula-and-bruckner-value.md)).**
Kapsam: **Harita + Yol**. Dayanak: KGM 2019 şartnamesi (yarma kabarma ya da sıkışma katsayısıyla, Brükner); Netcad'in
Enkesitlerden Hacim Hesabı (yöntemler ve Brükner Değeri sütunu, resim yeniden incelendi). Kanıtlanan: `formula: frustum`
(L/3·(A₀ + A₁ + √(A₀·A₁))) karşılaştırmada ve kazı-dolgu kesitlerinde; kazı-dolgu kesitlerinde `mass` (birikimli kazı ×
kabarma − birikimli dolgu × katsayı) ve cetvelin Brükner sütunu; 46 + 62 bağımsız durum, çekirdek testi, Python katmanı,
masaüstünde Formül › Kesik koni ve resim. Açık: kesit sayfaları ve UVDF §6.4, ek kesitler, Brükner diyagramı; KGM ve
DSİ yöntemleri (formül açık kaynakta yok).

### MAP-16 — Akıllı altyapı tasarımı ile ağ analizini birleştir [ ]

**Öncelik:** P1 teknik envanter/tasarım; P2 uzman çözücüler. **Kod:** [K31], [K32], [K40].
**Araştırma:** EPANET basınçlı su, SWMM drenaj/hidroloji hesapları için
farklı motorlardır. Mevcut grafik ağında izleme yapmak bu çözümleri
sağlamaz. [EPANET][S29], [SWMM][S30]

- Su/atıksu/yağmursuyu ve uygun enerji/telekom varlıkları için tipli
  hat/düğüm, sabit varlık kimliği, kot/derinlik, çap/malzeme, işletme
  durumu ve bağlantı portu modeli tasarla. Branşman ve servis bağlantısı
  çizim çizgisinden ve analiz kenarından ayırt edilsin.
- Hat profili; zemin yüzeyi, boru taban/eksen kotu, eğim, kapak/akar
  kotu ve örtü koşullarını birlikte göstersin. Plan veya kot değişince
  profil ve çakışma denetimi güncellensin.
- Mevcut ağ/tracing/kapatma/servis alanı yeteneklerini koru. Geometrik
  kesişim ile fiziksel bağlantı aynı sayılmasın; farklı seviyedeki
  geçiş, vana/anahtar durumu ve port bağlantısı anlamlı olsun.
- Hidrolik/hidrolojik analiz isteğe bağlı adaptör/Processing aracı
  olarak gelsin. Girdi eşleme, birimler, sınır koşulları, çözücü sürümü,
  yakınsamama, sonuç zamanı ve kalibrasyon bilgisi kayıtlı olsun.
  Sonuç katmanı üretmeden önce hata/girdi raporu görülsün.
- Diğer disiplinlerle yatay/düşey açıklık ve yüzey kaplaması denetlensin.
  Tasarlanan, uygulanan ve ölçülmüş durum ayrı revizyonlardır; tüm
  katmanları birleştirip işletme verisini taslakla değiştirme.

**CBS ortaklığı:** varlık modeli, portlar, bağlantı, işletme durumu,
analiz girdisi/sonucu ve bakım formu GIS'te de kullanılmalı. Harita profil/
hassas tasarım; GIS işletme ve tematik inceleme yüzeyini sağlar.

**Kabul:** küçük drenaj ve basınçlı su örneklerini ayrı çalıştır;
bağlantısız hat, ters eğim, yetersiz örtü ve yanlış birimi yakala.
Girdi/sonucu motorun bağımsız örneğiyle doğrula. Yakınsamayan analiz
başarılı diye sahneye yazılmasın; iptal UI'ı ve ana veriyi kilitlemesin.

**7 Kasım 2026 — Boru hattı denetimi ([ADR 1640](../docs/adr/1640-gravity-pipe-check.md)).** Kapsam: **Harita + Yol +
CBS**. Araştırma: Civil 3D'nin Cover and Slope ve Pipe Drop Across Structure kuralları; yönetmeliğin sayısal sınırları
(Atıksu Toplama ve Uzaklaştırma Sistemleri Hakkında Yönetmelik EK-1) bakanlık sunucusunun sertifikası doğrulanamadığı
için okunamadı, İller Bankası şartnamesine de erişilemedi: sınırlar kullanıcınındır, KentOS değer koymaz. Kanıtlanan:
`cad.pipes.check` bir altyapı ağının borularını cazibeli hat olarak denetler: bağlantısız parça, bacasız uç, ters eğim,
eğimsiz, çıkışı girişten yüksek baca, örtü (yüzeyden her TIN kenarı kesişiminde ya da kapak kotundan), cm/mm ya da
derinlik yazılmış kot, başka birimde yazılmış çap; 30 bağımsız durum; Boru hattı denetimi penceresi. Açık: basınçlı su
(EPANET) ve SWMM adaptörleri, hat profili, disiplinler arası açıklık, tasarlanan/uygulanan/ölçülen revizyonlar, EK-1
değerlerinin kural paketi.

**7 Kasım 2026, ikinci tur — Hat profili ([ADR 1860](../docs/adr/1860-pipe-run-profile.md)).** Kapsam: **Harita + Yol +
CBS**. Araştırma: Türk kanalizasyon boykesiti (çap, eğim, boy, akar, zemin, derinlik; düşey ölçek yatayın 10 katı),
Civil 3D'nin Pipe Data bandı; İller Bankası şartnamesine yine erişilemedi. Kanıtlanan: `cad.pipes.profile` bir borudan
akış yönünde hattı izler (bitiş borusu, çıkış ya da çatal), değerleri boru hattı denetiminin kurallarıyla okur ve
boykesiti yol boykesitinin kurallarıyla çizer: çerçeve ve kot ızgarası, zemin, akar ve tepe, bacalar, dokuz bant; 35
bağımsız durum (çizilen nesneler sayılır); Boru hattı denetimi penceresinde Hat profilini çiz. Açık: profilin canlı
güncellenmesi, disiplinler arası açıklık, EPANET/SWMM adaptörleri, tasarlanan/uygulanan/ölçülen revizyonlar.

**8 Kasım 2026, üçüncü tur — başka bir ağın borularına açıklık ([ADR 2360](../docs/adr/2360-pipe-clearance-to-another-network.md)).**
Kapsam: **Harita + Yol + CBS**. Araştırma: Civil 3D'nin Interference Check'i (iki ağ arasında fiziksel çakışma ve 3B
yakınlık uzaklığı), Utah R309-550-7 (kesişimde su üstte, paralelde yatay uzaklık, kenardan kenara); Türk şartnamesinin
değeri okunamadı, sınırlar kullanıcının. Kanıtlanan: `cad.pipes.check`'e `clearance`: planda kesişimde düşey açıklık
(üstteki akar − alttaki tepe, üstteki iç çapın ortasıyla), kesişmeyen çiftte kesin en kısa yatay uzaklık eksi
yarıçaplar, istenen üst tarafın denetimi; bulgular clash, closeCrossing, wrongSide, closeAlongside; yaylı borular dahil;
44 ortak durum (mpmath), MCP; Boru hattı denetimi'nde Diğer ağ satırları, Kesişim ve Yakın geçiş tabloları. Açık: yüzey
kaplaması, 3B en kısa uzaklık, et kalınlığı, kesişimlerin çizimde ve hat profilinde gösterilmesi, profilin canlı
güncellenmesi.

**8 Kasım 2026, dördüncü tur — hat profilinde kesişen borular ([ADR 2760](../docs/adr/2760-crossing-pipes-in-the-pipe-profile.md)).**
Kapsam: **Harita + Yol + CBS**. Araştırma: Civil 3D'nin profil görünüşünde kesişen borusu (doğru kotunda; iç duvar, dış
duvar ve tarama bileşenleri; kilometre ve kot yazan Crossing Profile etiketi). Kanıtlanan: `cad.pipes.profile`'a
`crossing`: başka ağın hattı planda kesen boruları açıklığın kurallarıyla bulunur, akarlarıyla ve çaplarıyla listelenir;
akarı bilinen her biri akarından yukarı çap genişliğinde, çap × abartı yüksekliğinde elips (çapsızı nokta), üstünde ad
ve akar kotu; kotsuz boru listede kalır, çizilmez; 47 ortak durum (mpmath), MCP; Boru hattı denetimi'nde Diğer ağ
seçilince Hat profili satırında kesişen borular kutusu. Açık: kesişen borunun dış duvarı ve taraması (et kalınlığı),
kesişimlerin planda gösterilmesi, yüzey kaplaması, profilin canlı güncellenmesi.

**9 Kasım 2026, beşinci tur — kesişimlerin planda gösterilmesi ([ADR 3160](../docs/adr/3160-pipe-crossings-on-the-drawing.md)).**
Kapsam: **Harita + Yol + CBS**. Araştırma: Civil 3D'nin girişim denetimi (stil tabanlı işaret ya da 3B; ağ değişince
“eski”, elle yeniden çalıştırılır). Kanıtlanan: Boru hattı denetimi'nde Kesişimleri göster: her kesişim çift halka ve
düşey açıklığıyla, her yakın geçiş kesikli çizgi ve açıklığıyla; renk komutun o yerdeki bulgusu (çakışma, yakın kesişim,
yanlış taraf kırmızı; bilinmeyen turuncu; öbürü yeşil); İşareti kaldır'a dek kalır, çizim değişince yeniden hesaplanır
(eskimez). Komut değişmedi. Açık: kesişen borunun dış duvarı, seçili satırın öne çıkarılması, yüzey kaplaması, profilin
canlı güncellenmesi.

**9 Kasım 2026, altıncı tur — hat profilinin ağıyla tutulması ([ADR 3560](../docs/adr/3560-pipe-profile-kept-with-its-network.md)).**
Kapsam: **Harita + Yol + CBS** (tutma Harita ve Yol'da). Araştırma: Civil 3D'de planda yapılan değişiklik profil
görünüşündeki parçalara yansır; Bentley'in profil koşusu yardımı güncellemeyi söylemez. Kanıtlanan: yeni kaynak türü ağ
(tanımı ve katmanlarındaki nesneler); `cad.pipes.profile` ağıyla (zemin yüzeyi ve kesişen ağla da) tutulur, ağ değişince
eskir, `road.project.rebuild` ve kendiliğinden yeniden üretim çizer; proje ağacında ve İş grafiğinde ağ düğümü; `.kcad`
şema 212; tutulan çizimlerin kaydedilip açılınca “elle değişti” görünmesi düzeltildi (nesnelerin damgası `id`'siz); 73
proje ağacı durumu, Python, MCP, masaüstü. Açık: yüzey kaplaması, kesişen borunun dış duvarı, denetimin açık pencerede
yeniden okunması.

**9 Kasım 2026, yedinci tur — et kalınlığı ([ADR 3960](../docs/adr/3960-pipe-wall-thickness.md)).** Kapsam: **Harita +
Yol + CBS**. Dayanak: Civil 3D'nin boru özellikleri (en az ve en çok örtü borunun bütün boyunca “dış tepesinden başvuru
yüzeyine”) ve Cover and Gradient kuralı (en çok örtü yalnız denetim); ikisi 9 Kasım 2026'da okundu. Kanıtlanan:
`cad.pipes.check`'in çapına `wall` (et kalınlığının özniteliği, çapın biriminde; diğer ağınkine de): örtü dış tepeden,
düşey ve yatay açıklık dıştan dışa; etsiz boru `noWall` ile söylenir; `coverTo` `outside`; 5 bağımsız durum (49; eskiler
bayt bayt aynı), Python (kendi hesabıyla), MCP; masaüstünde iki ağın Et kutusu, öznitelik borulardan bulunur. Açık:
profilde kesişen borunun dış duvarı, dış çap özniteliği, yüzey kaplaması (anlamı belirsiz), denetimin açık pencerede
yeniden okunması.

**10 Kasım 2026, sekizinci tur — kesişen borunun dış duvarı; denetimin yeniden okunması ([ADR 4360](../docs/adr/4360-crossing-pipe-outer-wall-and-live-check.md)).**
Kapsam: **Harita + Yol + CBS**. Dayanak: Civil 3D 2015 “Profile Tab (Pipe Style Dialog Box)” (Crossing Pipe Hatch
Options: iç duvara, dış duvara, yalnız duvar alanı; duvar ölçüsü parçanın boyutlarından), 10 Kasım 2026'da okundu.
Kanıtlanan: `cad.pipes.profile` kesişen ağın `diameter.wall`'unu okur: cevapta her kesişen borunun eti, çizimde aynı
merkezli dış elips ve iki elips arası kesin sınırlı dolu halka, yazı dış tepenin üstünde, dış alt ve tepe kotları
çerçevede; 5 yeni bağımsız durum (52; eskiler değişmedi), Python (testin kendi geometrisi), MCP; masaüstünde Diğer ağın
Et'iyle çizilen profil ve ileti; Boru hattı denetimi açıkken çizim değişince sonucunu yeniden okur. Açık: hattın kendi
borularının dış duvarı, dış çap özniteliği.

**10 Kasım 2026, dokuzuncu tur — dış çap, hattın dış duvarı, EK-1 kural paketi ([ADR 4780](../docs/adr/4780-pipe-outer-diameter-own-walls-and-sewer-rules.md)).**
Kapsam: **Harita + Yol + CBS**; maddenin bütün sıradaki işi. Dayanak: Atıksu Toplama ve Uzaklaştırma Sistemleri
Hakkında Yönetmelik (RG 06.01.2017/29940) EK-1 ve EK-2, Yağmursuyu Toplama, Depolama ve Deşarj Sistemleri Hakkında
Yönetmelik (RG 23.06.2017/30105) EK-1 Çizelge 1.4, RG'nin metinlerinden 10 Kasım 2026'da okundu; Civil 3D'nin “Outside
Pipe Walls”'u. Kanıtlanan: `diameter.outer` (et = (dış − iç) / 2; etle birlikte uyuşmazsa `wallMismatch`, et yok);
`cad.pipes.profile` hattın kendi borularının dış alt ve dış tepe çizgileri (ince kırmızı), örtü dış tepeden;
`catalog/v1/rules/kanal-csb-2017.json` (atıksu: 4 eğim sınıfı, 2,70 m, baca aralığı; yağmursuyu: Çizelge 1.4'ün 14 çapı,
1,2 m) ve `cad.pipes.check`'in `rules`'u: yazılmayan sınırlar paketten, `class`, yeni bulgular `noRule`,
`exceptionalSlope`, `longSpan`; 15 + 7 bağımsız durum (64, 59; değerler betikte elle yazılı, paketle karşılaştırılır),
Python, MCP; masaüstünde Dış çap kutusu, Kural satırı, tabloda Sınıf ve Eğim sınırı. “Yüzey kaplaması”nın anlamı
bulundu: hendeğin üstündeki yol kaplaması (m. 16, EK-2). Açık: taramanın türü, yol kaplamasının profilde gösterimi,
hız/doluluk (hidrolik), EPANET/SWMM.

**11 Kasım 2026, onuncu tur — kesişen borunun taraması seçilir ([ADR 5160](../docs/adr/5160-crossing-pipe-fill-choice.md)).**
Kapsam: **Harita + Yol + CBS**. Dayanak: Civil 3D'nin borunun taraması (iç alan, bütün boru, yalnız duvar); yönetmelikler
profilde taramayı düzenlemez. Kanıtlanan: `cad.pipes.profile`'ın `crossing.hatch`'i (`wall` öntanım, `inside`, `whole`,
`none`); 65 bağımsız durum (6 yeni), masaüstünde Kesişen borunun taraması ve resimler. Açık: yol kaplamasının profilde
gösterimi, uç çizgisi, hidrolik.

### MAP-17 — Modern ve kayıp raporlu CAD/CBS veri devri sağla [ ]

**Öncelik:** P0 mevcut aktarımı koruma; P1 mühendislik profilleri.
**Kod:** [K33]–[K35], [K09], [K23]. **Araştırma:** InfraGML ölçüm/ekipman,
arazi bölümü ve mühendislik verisi için parçalı model sunar; her altyapı
tipini kapsayan tek format değildir. [InfraGML][S28], [GeoParquet][S34]

- Mevcut CAD açma, birim/CRS eşleme, xref, GIS türetme ve geri alma
  yollarını koru. Tam/koşullu destek matrisi nesne ve özellik düzeyinde
  olsun: eğri, Z/M, metin/blok, stil, ilişki, kimlik, kalite ve kaynak.
- DWG/DXF/NCZ mevcut desteklerinin sınırlarını raporla; güncel üretim
  dosyalarını aksatan sorunları [cad.md](cad.md) ile tek iş listesinde
  gider. Tarihsel cihaz biçimlerini yeni ürün hedefi yapma. NCZ dağıtım
  kapısını koru. Bir okuyucunun bulunması aynı biçimde kusursuz
  yazıcı/round-trip garantisi sayılmasın.
- Yeni ihtiyaçlarda önce GeoPackage/GeoParquet, COG/COPC, sürümlü
  GML/profil ve mühendislik model değişimini değerlendir. LandXML gibi
  sahada yaşayan değişim biçimi gerekiyorsa sınırlı dönüştürücü olsun;
  KentOS'un iç veri modelini eski biçime göre şekillendirme.
- InfraGML/IFC gibi adaylar için tam standart desteği vaat etmek yerine
  gereken alt modeli ve işveren/kurum profilini seç. Dönüşen, korunan,
  yaklaşıklaştırılan ve kaybolan bilgi her aktarımda açıklansın.
- Kaynak–türev eşlemesi ve iki yönlü değişiklik çatışması mevcut
  digest/revizyon denetiminden geçsin. Eğrinin kirişleşmesi, yükseklik
  kaybı veya ilişki kopması açık kullanıcı kararı olmadan uygulanmasın.
- Teslim paketi çizim + bağlı kaynaklar + kullanılan profil/ızgara
  bilgisi + kayıp/kalite raporu taşısın. Gizli anahtar, imzalı URL ve
  yetkisiz kişisel veri pakete kopyalanmasın.

**CBS ortaklığı:** ortak kaynak/kimlik, açık format sağlayıcıları,
profil eşleme ve kayıp raporu zorunludur. Bu iş CAD↔GIS doğrudan mod
değişimini yeniden getirmez; kontrollü veri devrini güçlendirir.

**Kabul:** yay/Z/M/blok/ilişki içeren gerçek koordinatlı veri için
KentOS→dış biçim→KentOS karşılaştırması yap. Sayısal hata ve semantik
kayıplar ayrı raporlansın. Hem kaynak hem türev değiştiğinde geri alma
çatışma versin; kaybolan dış kaynakta proje açılabilsin.

**7 Kasım 2026 — Dışa aktarma kaybı denetimi ([ADR 1660](../docs/adr/1660-exchange-round-trip-check.md)).** Kapsam: **CAD + CBS**
(her modül). Kanıtlanan: `file.exchange.check` çizimi GeoPackage, GeoParquet, FlatGeobuf, GML, Shapefile ya da DXF'e
KentOS'un yazıcısıyla yazıp okuyucusuyla geri okur; sayısal sapma (köşe kayması, kot, ölçü, uzunluk, alan) ile anlamsal
kayıplar (yazılmayan, tür, kiriş, Z/M, öznitelik, stil, kimlik, fazla) ayrı raporlanır. Altı biçim GDAL `ogrinfo` ve
ezdxf ile bağımsız sınandı. Denetim GeoParquet yazıcısında büyük koordinatta küçük dairenin 0,41 mm kayan kirişlerini
buldu, düzeltildi. Açık: blok, ilişki ve tablo nesneleri, teslim paketinin kayıp raporu, kaynak–türev çatışması, LandXML/IFC
alt modelleri.

**7 Kasım 2026, ikinci tur — Destek matrisi ([ADR 1880](../docs/adr/1880-exchange-support-matrix.md)).** Kapsam: **CAD +
CBS** (her modül). Kanıtlanan: `file.exchange.matrix` açık çizimi altı biçimin her biriyle file.exchange.check'in
gidiş-dönüşünden geçirir ve on satırda (nesneler, tür, eğriler, Z, M, öznitelikler, stil, kimlik, köşe konumu, fazla)
korunan, yaklaşıklaşan, dönüşen, eklenen ve kaybolanı verir; örnek çizimin matrisi ADR 1660'ın tablosudur; Python'da
her hücre kuralıyla ayrıca sınanır, GDAL testleri aynen geçer; pencerede Tüm biçimler. Açık: blok/ilişki/tablo örnekleri,
teslim paketinin matrisi taşıması, kurum profilleri.

**8 Kasım 2026, üçüncü tur — bloklar, tablolar ve ilişkiler ([ADR 2380](../docs/adr/2380-exchange-blocks-tables-relations.md)).**
Kapsam: **CAD + CBS** (her modül). Araştırma: OGC 18-000 (GeoPackage ilişkili tabloları), AutoCAD DXF TABLE varlığı.
Bulunan: denetimin boş kopyası özgünün blok tanımlarını ve ilişkilerini taşıyordu, okuyucu kurmasa da geri okunmuş
görünüyordu. Kanıtlanan: boş kopya blok tanımı ve ilişki olmadan kurulur; yeni kayıplar blockChanged (tanım, taban,
nesneler, ölçek, dönüklük), tableChanged (hücreler, boylar, birleşik hücreler), relationLost (kurulmayan ya da anahtarı
ana nesneye ulaşmayan ilişki); matrise Bloklar, Tablolar, İlişkiler satırları; ikinci örnek çizim devir-blok.json:
blok ve tablo yalnız DXF'te, ilişki yalnız GeoPackage'da korunur; GDAL ilişkili tabloları, ezdxf bloğu ve tablonun
anonim bloğunu bağımsız okur; MCP. Açık: teslim paketinin matrisi taşıması, DXF'te TABLE ve ATTRIB yazımı (başka
programlar tabloyu bugün çizgi ve yazı olarak görür), kurum profilleri.

**8 Kasım 2026, dördüncü tur — teslim paketinde devir dosyaları ([ADR 2780](../docs/adr/2780-delivery-package-open-files.md)).**
Kapsam: **CAD + CBS** (her modül). Araştırma: AutoCAD eTransmit (rapor pakette), MicroStation Create Package, QGIS
Package layers; hiçbiri açık biçime dönüşün kaybını pakete koymaz. Kanıtlanan: `file.package`'a `exchange`: paketin
nesneleri istenen açık biçimlerde `devir/`'e yazılır, her dosya teslim edildiği hâliyle geri okunur (denetim o dosyanın
kendisidir), destek matrisi ve denetimler cevapta ve `paket.json`'da, Türkçesi `devir/devir-raporu.csv`'de; korunmayanlar
`export_losses`; dışarıda bırakılan katman açık dosyalara da girmez; GDAL, ezdxf, hashlib ve csv ile bağımsız 5 test,
MCP; Paketle'de Devir dosyaları. Bulunan: öznitelik tanımlı blokların ATTRIB'i DXF'te zaten yazılıyor (ADR 2380'in notu
düzeltildi). Açık: DXF'te TABLE, tanımı olmayan ek özniteliklerinin ATTRIB'i, paketin ızgara bilgisi, kurum profilleri.

**9 Kasım 2026, beşinci tur — paketin ızgaraları ([ADR 3180](../docs/adr/3180-delivery-package-grids.md)).** Kapsam:
**CAD + CBS**. Araştırma: PROJ'un kaynak dosyaları (ızgaralar makinenin klasörlerinde aranır; en iyi dönüşümün ızgarası
yoksa ayara göre hata ya da sessiz kabul). Kanıtlanan: Paketle projenin adladığı ızgaraları (datum seçiminin NTv2'si,
yüksekliklerin geoidi, kampanyaların hız ızgarası) cihazın kütüphanesinden `izgaralar/<SHA-256>.<uzantı>` olarak, notlarıyla
taşır; yeni dosya türü `grid`; adı olup dosyası olmayan ızgara ayarının yeriyle bırakılır ve söylenir; Rust birim testi,
bağımsız Python (hashlib), MCP; masaüstü iletisi ızgara sayısını söyler. Açık: paketten açılan projede ızgaraların
kendiliğinden bulunması, DXF'te TABLE ve ATTRIB.

**9 Kasım 2026, altıncı tur — paketten açılan projede ızgaraların bulunması ([ADR 3580](../docs/adr/3580-package-grids-found-on-opening.md)).**
Kapsam: **CAD + CBS**. Araştırma: PROJ ızgarayı çalışma klasöründe de arar. Kanıtlanan: dosyadan açılışta projenin
adladığı her ızgara çekirdekte, cihazın kitaplığında, yoksa proje dosyasının yanındaki `izgaralar/`'da (SHA-256'sı
denetlenerek) aranır ve oradan çekirdeğe okunur; kitaplık yazılmaz; masaüstü iletisi ve başsız özetin `grids`'i;
çekirdek birim testi, MCP (tek başına ret, paketten cevap), bağımsız Python, masaüstü. DXF'te TABLE: ACAD_TABLE AutoCAD
ya da bağımsız bir okuyucuyla doğrulanamadığı için açık kaldı. Açık: ATTRIB, TABLE.

**9 Kasım 2026, yedinci tur — tanımı olmayan öznitelikler görünmez ATTRIB ([ADR 3980](../docs/adr/3980-dxf-attributes-without-definition.md)).**
Kapsam: **CAD + CBS**. Dayanak: AutoCAD DXF başvurusunun ATTRIB'i (etiket boşluk içermez; 70'in 1. biti görünmez), 9 Kasım
2026'da okundu. Kanıtlanan: blok ekinin bloğunda tanımı olmayan öznitelikleri, adı DXF etiketi olarak aynen yazılabilen
ve değeri tek satır olanlar, INSERT'in görünmez ATTRIB'i olarak yazılır ve KentOS verisinden çıkar; öbürleri KentOS
verisinde kalır, raporda söylenir; gidiş-dönüş aynen; yazıcı testleri, ezdxf'li bağımsız Python, MCP. Açık: boşluklu
adların etiketi, DXF'te TABLE (doğrulama yolu bekler).

**10 Kasım 2026, sekizinci tur — boşluklu öznitelik adının ATTRIB etiketi ([ADR 4380](../docs/adr/4380-dxf-attribute-tag-for-a-name-with-a-space.md)).**
Kapsam: **CAD + CBS**. Dayanak: AutoCAD DXF başvurusu (ATTRIB etiketi boşluk içermez, 70 bit 1 görünmez; ADR 3980'in
okuması), ADR 0144 §7'nin tanım etiketi kuralı. Kanıtlanan: tanımı olmayan, değeri tek satır her öznitelik görünmez
ATTRIB: boşluklu ad “_” ile, büyük küçük harf çakışması “_2” ile, adı eklemenin KentOS verisinde (`tagname`), söylenir;
geri okumada dosya kazanır (değer ATTRIB'in, silinen ATTRIB bir şey getirmez, adı başka ATTRIB'de olan etiket kalır,
etiket büyük küçük harf ayırmadan); yazıcı testleri (yeni kural testi; işlenmiş baytlar değişmedi), ezdxf ile bağımsız
okuma, MCP. Açık: tanımlı özniteliğin boşluklu etiketinin geri adı.

**10 Kasım 2026, dokuzuncu tur — tanımlı özniteliğin boşluklu etiketinin geri adı ([ADR 4800](../docs/adr/4800-dxf-defined-attribute-name-back.md)).**
Kapsam: **CAD + CBS**; maddenin sıradaki işinin bütünü. Dayanak: AutoCAD DXF başvurusu (ATTDEF grup 2 etiket boşluk
içermez, grup 3 istem), AutoCAD'in öznitelik tanımı ve BATTMAN'i (etiket büyük harfe çevrilir, değişir), TUCBS'nin okunur
ad ile teknik ad ayrımı; 10 Kasım 2026'da okundu. Kanıtlanan: etiketi adından başka yazılan ATTDEF'in KentOS verisinde
`tagname` (etiket, ad), söylenir; geri okumada dosya kazanır: tanım ve eklemelerinin değerleri adı alır, büyük harfli
etiket de uyar, başka programda değişen etiket ad olur ve söylenir, kaydı silinen etiket kalır, adı başka ATTDEF'te olan
alınmaz; istem ad kaynağı değil; yazıcı ve okuyucu testleri (blocks.dxf'e yalnız kayıt eklendi), bağımsız denetçi (ADR
3980'den beri eskimiş ATTRIB denetimi de düzeltildi; 11 dosya geçer), ezdxf ile bağımsız okuma ve düzenleme, MCP;
masaüstünde DXF gidiş-dönüşünde öznitelik ve blok kaybı yok. Açık: kurum profilinde ad dönüşümünün biçimi, DXF'te TABLE.

**11 Kasım 2026, onuncu tur — kurum eşlemesinde ad dönüşümünün biçimi ([ADR 5180](../docs/adr/5180-institution-name-form.md)).**
Kapsam: **CAD + CBS**; maddenin sıradaki işinin bütünü. Dayanak: TUCBS VTS §5.2.3 (öznitelik adı lowerCamelCase,
kısaltmalar kalır) ve GKM §9.5.2.5, tema dokümanlarının örnekleri (`tucbsNo`, `araziKullanimiDurumu5000`); BÖHHBÜY Ek-1
öznitelik kodları (büyük harf, ASCII, “_”; yazım, kural değil; koddan türetilemez) ve Ek-2 UVDF §4.4.1.2 (kolon adı veri
tabanının kabulüne bırakılır); QGIS Refactor fields ve FME BulkAttributeRenamer; 10–11 Kasım 2026'da okundu. Kanıtlanan:
kurum eşlemesine isteğe bağlı `names` (`lowerCamelCase` ya da `upperSnakeCase`; `letters` keep ya da ascii): eşlemenin
yazmadığı alan adları biçimle yazılır, eşlemenin kendi adları önce; yalnız biçimden oluşan sınıfsız eşleme; yazılamayan ad
ve Türkçe katlanmış adla çakışan ad eşlemeyi geçersiz kılar (içe aktarma, uygula, denetle reddeder); `cad.profiles.names`
salt okunur tablo (profil, biçim, eşleme; unfit, clash, holds); Veri profili › Kurum adları, Biçimi eşlemeye yaz; KentOS
kodu olmadan yazılmış 32 ortak durum (VTS ve Ek-1 örnekleri dahil), Python, MCP, masaüstü testleri ve resimleri. Açık:
kodların ve katman adlarının biçimi, DXF etiketinin kurum biçimi, Ek-1'in hazır eşlemesi, DXF'te TABLE.

### MAP-18 — Harita anotasyonu, pafta ve teslimi tek revizyondan üret [ ]

**Öncelik:** P0 mevcut okunurluk; P1 üretim bağları. **Kod:** [K20], [K36]–[K39].
**Araştırma:** Netcad/NetSurf üretim akışı ve açık veri yaklaşımının sonucu,
hesap–harita–belgenin aynı kaynağı göstermesidir. Bu KentOS için
tasarım kararıdır. [Netcad GIS][S01], [NetSurf][S02]

- Mevcut pafta/atlas/GeoPDF/ön denetimi yeniden yazma. Yüzey, parsel,
  plan, ölçüm kalite kaydı, profil ve altyapıdan gelen anotasyon/tabloları
  kalıcı kaynak kimliği ve revizyonuna bağla.
- Kot, nokta/varlık adı, eğri kotu, kenar/alan değeri, istasyon ve
  plan koşulunu uygun görünüş tarifiyle üret. CAD gerçek boylu metni ve
  GIS dinamik etiketini ayır; zoom'da kaybolup gelen ölçü veya çift ölçek UX'i yaratma.
- Harita grid'i, gerekiyorsa ikinci koordinat sistemi, kuzey türü,
  ölçek çubuğu, datum/epok ve kalite notları aynı proje bilgisinden gelsin.
  UI'daki eksen adları ile dış kurumun teslim adlandırması açıkça eşlensin.
- Mühendislik nesnesi güncellenince etkilenen pafta/tablolar listelensin.
  Son yayındaki kaynak revizyonu ile güncel model farkı görülsün;
  eski paftaya yeni tarih basarak güncelmiş gibi yayınlama.
- Resmî profil çıktısı kapısı genel pafta üretiminden ayrı olsun.
  Eksik/erişilemeyen kaynak, güncelliğini yitirmiş analiz, okunmayan anotasyon
  ve kayıp font/stil teslim öncesi bulguya dönüşsün.
- Büyük pafta seti iptal edilebilir arka plan işi olarak hazırlansın;
  yalnız değişen sayfaların yeniden üretimi ve teslim paketi manifesti
  mevcut atlas/job altyapısına bağlansın.

**CBS ortaklığı:** şablon, atlas, grid, rapor verisi, kaynak revizyonu ve
ön denetim GIS'te de aynı sistemdir. Harita ve GIS aynı kabul edilmiş
veri için farklı alan/metraj değeri basmamalıdır.

**Kabul:** 1:500/1:1000/1:5000 görünüşlerde aynı veriyle çıktı üret;
zoom boyunca yazı/ölçü, grid ve çizgi konumu gözle denetlensin. Bir
yüzey/parsel revizyonu yalnız ilgili sayfaları güncellesin. PDF'deki
koordinat/ölçü bağımsız okuyucuda sınansın; resmî profil onaysızken genel çıktı çalışabilsin.

**6 Kasım 2026, ilk dilim (ADR 1320, dal `map-18-pafta-teslim`):** her yayın `yayin.json`'a sayfaların kaynak
dökümünü yazar (görünüm penceresinin bastığı, tablosunun okuduğu nesneler kalıcı kimlikleriyle; her nesnenin yuva
kimliği olmadan içerik özeti; pafta kaydının ve katman/stil/blok/ayar/kitap parçalarının özetleri).
`file.publish.status` her sayfanın teslim tarihini ve kaynak değişimini verir (değişen, giren, çıkan nesneler; pafta
düzeni; değişen parçalar). `file.publish.sheets {previous}` önceki teslimin güncellemesini yeni klasöre kurar: sayfası
aynı çizen ve PDF'i sağlam pafta baytı baytına ve kendi tarihiyle kopyalanır, değişenler bugünün tarihiyle yeniden
üretilir, revizyonu ilerletilmemiş değişen paftaya `revision_unchanged` uyarısı; önceki teslim değişmez. Masaüstü
yayın penceresinde Durum satırları ve Güncelle. Kanıt: 25 bağımsız ortak durum (`sheet_update_cases.py`); aynı 60
parsel 1:500/1:1000/1:5000'de, 20 m kenar 40/20/4 mm, çerçeve köşeleri GDAL'ın GeoPDF okumasında 1 mm içinde, bir
parselin değişimi yalnız onu gösteren sayfaları yeniden üretiyor. **Kalan:** atlas sayfalarının kaynak dökümü, tek
PDF ve devam ettirilebilir güncelleme; anotasyon/tabloların kaynak kimliği ve revizyonuna bağlanması, CAD gerçek boylu
yazı ile GIS dinamik etiketin ayrılması, datum/epok/kalite notları ve kurum eksen adları, resmî profil kapısı, eksik
kaynak/okunmayan anotasyon bulguları. Madde açık kalır.

**7 Kasım 2026 — Paftada koordinat bilgisi ([ADR 1680](../docs/adr/1680-sheet-coordinate-facts.md)).** Kapsam: **CAD + CBS**
(pafta). Kanıtlanan: pafta yazıları `@datum`, `@elipsoit`, `@projeksiyon`, `@kot_sistemi`, `@epok`, `@ikinci_sistem` ve
`@epsg_kodu`yu projenin kendi bilgisinden okur (EPSG kaydı ve projenin kot/epok ayarı; ayrılmış ad değil, projenin
değişkeni önce gelir); baskı öncesi denetim projenin sisteminden başka EPSG kodu ya da datum yazan yazıyı
`crs_text_mismatch` ile bulur, dönüşüm notunu bulmaz. Açık: kurum eksen adları, kuzey türü notu, ölçme kalite notu,
resmî profil kapısı.

**7 Kasım 2026, ikinci tur — Paftada kuzey bilgisi ([ADR 1900](../docs/adr/1900-sheet-north-facts.md)).** Kapsam: **CAD +
CBS** (pafta). Kanıtlanan: pafta yazıları `@yakinsama` (GK–CK), `@manyetik_sapma` (CK–MK, WMM2025, paftanın tarihinde)
ve `@grid_manyetik` (GK–MK) okur; bağlı haritanın ya da ilk haritanın merkezinde, kuzey okunun hesabıyla; değerler
PROJ (pyproj) ve pygeomag'ın WMM2025'iyle bağımsız sınandı. Açık: kurum eksen adları, ölçme kalite notu, resmî profil
kapısı.

**8 Kasım 2026, üçüncü tur — ölçme kalite notu ([ADR 2400](../docs/adr/2400-sheet-survey-quality-note.md)).** Kapsam: **CAD +
CBS** (pafta; arşiv Harita projesinde). Kanıtlanan: pafta yazıları `@konum_dogrulugu` (kabul noktalarının en büyük
√(σK² + σD²)'si), `@yukseklik_dogrulugu`, `@ag_dengelemesi` (da-N, sınıf, kural paketi, m0, serbestlik) ve
`@olcme_kalitesi`'ni projenin GNSS arşivinden okur; σ paftanın yazı tipinde olmadığı için not “ortalama hata” der;
baskı denetimi arşivsiz projede bu değerleri okuyan yazıyı `survey_quality_missing` ile söyler; PDF'i pdftotext okur;
MCP. Açık: notun haritanın kapsamıyla sınırlanması, total station ve nivelman kalitesi, atlas sayfalarının kaynak
dökümü, kurum eksen adları, resmî profil kapısı.

**8 Kasım 2026, dördüncü tur — haritanın gösterdiği noktaların kalitesi ([ADR 2800](../docs/adr/2800-map-scoped-survey-quality.md)).**
Kapsam: **CAD + CBS** (pafta). Araştırma: ISO 19157/19115'in kalite kapsamı (uzamsal yayılımla belirlenen alt küme).
Kanıtlanan: kalite notu ve değerleri haritanın çerçevesinin yerdeki dört köşesi içinde kalan kabul noktalarından
(noktanın yeri çizimdeki nesnesi, kenar içeride, kesin yönelim yüklemi; dönük haritada çevre kutusunun köşesi dışarıda);
ağ dengelemesi yalnız o noktalarınki; nokta göstermeyen harita bunu söyler; bağlı yazı haritasınınkini, bağsız yazı ilk
haritanınkini okur; atlas sayfası kendi yerininkini; ön denetim boş değeri ve basılacak `‹ad?›`'yı söyler; bağımsız
başvuru (üç harita, biri 45° dönük), PDF, MCP, masaüstü önizlemesi. Açık: kırpma şekliyle sınırlama, total station ve
nivelman kalitesi, atlas sayfalarının kaynak dökümü, kurum eksen adları, resmî profil kapısı.

**9 Kasım 2026, beşinci tur — notun kırpma şekliyle sınırlanması ([ADR 3200](../docs/adr/3200-sheet-survey-quality-by-clip-shape.md)).**
Kapsam: **CAD + CBS** (pafta). Dayanak: ISO 19157'nin kalite kapsamı (ADR 2800), pafta çekirdeğinin kırpma şekli ve atlas
nesnesine kırpma (çizilen şekil). Kanıtlanan: haritanın gösterdiği yer şeklidir: dikdörtgen ve çokgen köşeleri çerçevenin
milyonda birlerinden kâğıda, oradan yere taşınır; atlas sayfasında nesnenin çizilen dış çizgisi; içerilme halkada kesin
yönelim yüklemiyle (kenar içeride, iç bükey doğru). Başvuruya L kırpmalı D (kn-4 dışarıda) ve dikdörtgen kırpmalı E
eklendi; beş harita, on yazı Rust'ta, MCP'de ve masaüstünde başvurununki. Açık: atlas nesnesinin inceltilmemiş dış çizgisi,
total station ve nivelman kalitesi, atlas sayfalarının kaynak dökümü.

**9 Kasım 2026, altıncı tur — atlas sayfalarının kaynak dökümü ([ADR 3600](../docs/adr/3600-atlas-page-sources.md)).**
Kapsam: **CAD + CBS** (pafta). Dayanak: ADR 1320'nin kuralı ve kalan işi; QGIS atlası ve ArcGIS harita serisi değişen
sayfayı söylemez. Kanıtlanan: her atlas sayfasının haritaları ve zeminleri PDF çizilmeden görüntü listesinden; sayfanın
kaynakları kendi nesnesi önce, haritaların zeminine değen ve basılan nesneler, tablolar, işaretler; `file.export.atlas`'ın
cevabında `pages[].sources` ve `objects` (nesne özetleri); başvuruya iki durum (genel bakışla 109, yalnız atlas
haritasıyla komşular), `$uidOf:N` koşucuda; Python, MCP; Atlası PDF yap önizlemesinde Kaynak sütunu. Açık: atlasın
güncelleme yayını, total station ve nivelman kalitesi.

**9 Kasım 2026, yedinci tur — atlasın kaynak kaydı ve değişen sayfalar ([ADR 4000](../docs/adr/4000-atlas-update-from-its-record.md)).**
Kapsam: **CAD + CBS** (pafta). Dayanak: ADR 1320'nin kuralı (changed, added, removed, parts); QGIS ve ArcGIS değişen
sayfayı söylemez. Kanıtlanan: `file.export.atlas` PDF'in yanına `<ad>.kaynaklar.json` (`kentos.atlas-sources/1`) yazar;
`previous` ile her sayfa önceki atlasa göre same, changed (nedenleriyle) ya da new, nesnesi sayfa olmayanlar gone;
projenin parçaları değişince her sayfa changed; yanlış kayıt `no_previous`; başvuruya üç durum (40; eskiler bayt bayt
aynı), Python (kendi okumasıyla), MCP; Atlası PDF yap'ta Önceki kayıt… ve Değişim sütunu. Açık: yalnız değişen sayfaların
ayrı PDF'i, total station ve nivelman kalitesi (projede karasal dengelemelerin doğrulukları saklanmalı).

**10 Kasım 2026, sekizinci tur — atlasın güncelleme PDF'i ([ADR 4400](../docs/adr/4400-atlas-update-pdf-of-changed-pages.md)).**
Kapsam: **CAD + CBS**. Dayanak: PDF sayfa etiketleri (`/PageLabels`, `PageLabel` /S /St; pdf-writer 0.15'in kaynağı,
10 Kasım 2026'da okundu), ADR 4000'in değişiklik kuralı. Kanıtlanan: `file.export.atlas`'a `changedOnly` (önceki kayıtla):
PDF yalnız değişen ve yeni sayfaları atlas sırasıyla tutar, her sayfa kendi numarası ve atlasın sayfa sayısıyla, PDF
sayfa etiketleri aynı; cevapta ve kayıtta `written`, kayıt bütün atlasın; `atlas_unchanged` ve önceki kayıtsız
`no_previous` retleri; 4 bağımsız durum (eski 40 bayt bayt aynı), Python (pypdf etiketleri, pdftotext), MCP; masaüstünde
Yalnız değişen ve yeni sayfalar. Açık: total station ve nivelman kalitesi, görünüşü değişen sayfa ayrımı.

**10 Kasım 2026, dokuzuncu tur — atlas sayfasının görünüşü ([ADR 4820](../docs/adr/4820-atlas-page-look.md)).**
Kapsam: **CAD + CBS**; maddenin sıradaki işinin ikinci parçası (total station ve nivelman kalitesi projenin kaydına yeni
bir `.kcad` bölümü istediği için açık). Dayanak: QGIS QgsRenderChecker ve diff-pdf (çizerek karşılaştırma), BÖHHBÜY m. 76
(imza çizilen sayfaya ait); 10 Kasım 2026'da okundu. Kanıtlanan: sayfalar yapılırken her sayfanın görünüş özeti (`look`,
SHA-256): görüntü listesi yayının damgaları dışarıda (gün, kullanıcı, KentOS'un boş `kaynak`'a yazdığı çizim durumu),
haritaların yolları ve yazıları, tablolar, koordinat listeleri, lejantlar, kalite notları, duran haritalar; PDF baytları
ve yazı tipi alt kümesi değil; kayıtta da, güncellemenin yapmadığı sayfa öncekini taşır; değişen sayfanın
`changes[].look`'u same ya da changed; 3 bağımsız durum (47; eskiler bayt bayt aynı), Python, MCP; masaüstünde yazıldı
iletisi. Açık: total station ve nivelman kalitesi, önizlemede görünüş.

**11 Kasım 2026, onuncu tur — dengelemenin sonucu projede saklanır ([ADR 5200](../docs/adr/5200-kept-survey-adjustments.md)).**
Kapsam: dengeleme pencereleri olan her çalışma alanı. Dayanak: BÖHHBÜY m. 98(1) (dengeleme sonuçları teslim edilir;
kalitenin paftaya yazılması istenmez). Kanıtlanan: `cad.survey.adjust`'ın `keep`'i (noktalar, σ, f, m0, test aynı adımda
`settings.surveyAdjustments`'a), `.kcad` şema 252 ve bağımsız okuyucu, 30 ortak durum, Python, masaüstünde Projede sakla
ve resim. Açık: paftada kalite tablosu, önizlemede görünüş.

### MAP-19 — Modern saha uygulaması ve gerçekleşen durum kontrolünü tamamla [ ]

**Öncelik:** P1 çevrimdışı karşılaştırma; canlı cihaz işi donanım kapısında.
**Kod:** [K09]–[K12], [K30]–[K32], [K40]. **Araştırma:** TBC ve 12d
gerçekleşen veriyi tasarımla karşılaştıran akışları vurguluyor.
[TBC scanning][S14], [12d Survey][S16]

- Tasarımdan sahaya çıkacak paketi açık tanımla: seçilen revizyon,
  nokta/hat/yüzey/varlık kimlikleri, CRS/epok, kot referansı, kabul
  eşiği ve gerekli kalite notları. Sadece isimsiz koordinat listesi olmasın.
- Alıcı/robotik cihaz/makine kontrolü adaptörleri opsiyonel olsun;
  güncel cihaz SDK/protokolü, lisans ve gerçek donanım testine göre seçilsin.
  Kontrolsüz otomatik dış cihaz komutu uygulama akışının varsayılanı olmasın.
- Gerçekleşen ölçüm geldiğinde tasarım kimliğiyle veya önerilen
  mekânsal eşlemeyle karşılaştır. Yatay/düşey/normal fark, kapsam,
  ölçüm belirsizliği ve seçilmiş kabul profilini raporla; en yakın nokta
  her zaman doğru varlık değildir.
- As-built, aplikasyon kontrolü ve dönemsel deformasyon ölçümlerini
  ayrı iş türleri yap. Tasarım değişikliği ile fiziksel hareketi
  ayırt et; zaman serisinde datum/epok ve ortak kontrolü koru.
- Sahadan gelen düzeltme ana tasarıma doğrudan yazılmasın. Yetkili
  inceleme, uyuşmazlık ve kabul edilen gerçekleşen revizyon kaydı olsun.
  Gelecekte mobil istemci aynı sözleşmeyi tüketebilsin; mevcut web/mobil ertelemesi korunsun.

**CBS ortaklığı:** varlık eşleme, gerçekleşen katmanı, fark/kalite,
yetkili inceleme ve zaman serisi GIS'te de kullanılmalı. Ölçüm cihazı
bağlantısı için ikinci bir GIS uygulaması/motoru yazılmaz.

**Kabul:** tasarım yüzeyi ve altyapıya iki tarihte ölçüm getir; eksik
varlık, yanlış eşleme, kot farkı ve düşük kaliteli çözümü ayır. Eski
tasarım revizyonuyla ölçülen kayıt daha sonra yeni tasarıma sessiz
bağlanmasın. Canlı kabul gerçek cihazla, çevrimdışı kabul kayıtlı veriyle ayrı işaretlensin.

**7 Kasım 2026 — Uygulama kontrolü ([ADR 1700](../docs/adr/1700-asbuilt-check.md)).** Kapsam: **Harita + Yol + CBS**.
Araştırma: Trimble Business Center'ın Point/String Conformance raporları; Türk mevzuatında aplikasyon kontrolü için
sayısal sınır bulunamadı, sınırlar kullanıcının. Kanıtlanan: `cad.asbuilt.check` ölçülen noktaları tasarım noktalarına
(adla; yarıçapla öneri, iki aday belirsiz), tasarım yüzeyine ve tasarım çizgilerine (işaretli dik uzaklık, yalnız çizgi
noktaları) karşı denetler; ölçülmeyen tasarım noktaları, σ'sı yüksek noktalar ayrı; tasarım özeti eski tasarımla
ölçülen kaydın yeni tasarıma sessiz bağlanmasını önler; 26 bağımsız durum; Uygulama kontrolü penceresi (Ölçme › Saha).
Açık: saha paketi, iş türleri (as-built/aplikasyon/deformasyon) ve zaman serisi, yetkili inceleme kaydı, kapsam
boşlukları, canlı cihaz.

**7 Kasım 2026, ikinci tur — Saha paketi ([ADR 1920](../docs/adr/1920-field-package.md)).** Kapsam: **Harita + Yol +
CBS**. Araştırma: Trimble Access'in işi (sistem, birimler, bağlı dosyalar, notlar) ve aplikasyon farkları, LandXML 1.2
MVD başlığı (EPSG, düşey sistem; epok alanı yok), 12d Field'in denetim izi, Leica Captivate'in tasarım alımı; hiçbiri
dönen kaydın denetleyeceği bir tasarım özeti taşımıyor; TKGM 2023/5'in aplikasyon maddesine erişilemedi. Kanıtlanan:
`cad.field.package` tasarımı (noktalar, çizgiler, yüzey) tek `.zip`'e yazar: `saha-paketi.json` (revizyon, Uygulama
kontrolünün tasarım özeti, EPSG ve ad, epok, kot sistemi, yalnız verilen kabul sınırları, kalite notları, yüzeyin
kaynak özeti), `noktalar.csv` (Ad;Y;X;Z;Kimlik, yuvarlanmadan) ve `cizgiler.csv`; sahadan dönen kayıt bu özetle
`expectedDesign` olarak denetlenir; 29 bağımsız durum, Python'un `zipfile`/`csv` okuyucusuyla geri okuma; Uygulama
kontrolü penceresinde Saha paketi bölümü (kalite notları, Saha paketi yaz…). Açık: iş türleri ve zaman serisi, dönen
kaydın paketle otomatik eşlenmesi, yetkili inceleme kaydı, altyapı ve yol varlıklarının kimlikleri, cihaz biçimleri,
canlı cihaz.

**8 Kasım 2026, üçüncü tur — dönen kaydın kendi paketiyle denetlenmesi ([ADR 2420](../docs/adr/2420-field-record-checked-with-its-package.md)).**
Kapsam: **Harita + Yol + CBS**. Araştırma: TBC'nin dosya ile proje koordinat sistemi uyuşmazlığında kullanıcıya
çözüm seçtirmesi, Trimble Access işlerinin kendi sistemini taşıması. Kanıtlanan: `cad.asbuilt.check`'e `package`:
`saha-paketi.json`'ın özeti beklenen özet olur, sınırları girdi vermediyse uygulanır (kalite sınırı σ özniteliğiyle),
sistemi, epoku ve kot sistemi projeninkiyle karşılaştırılır (dönüştürülmez, söylenir); 36 ortak durum, paketler
Python'un zipfile'ıyla bayt bayt; MCP; Uygulama kontrolü'nde Kaydın saha paketi satırı. Açık: iş türleri ve zaman
serisi, paketin eski tasarımıyla karşılaştırma, yetkili inceleme kaydı, varlık kimlikleri, cihaz biçimleri, canlı
cihaz.

**8 Kasım 2026, dördüncü tur — kaydın kendi paketinin tasarımıyla denetlenmesi ([ADR 2820](../docs/adr/2820-record-checked-with-its-package-design.md)).**
Kapsam: **Harita + Yol + CBS**. Araştırma: Trimble Access'in aplikasyon farkları işteki tasarım noktasına göre saklanır.
Kanıtlanan: `cad.asbuilt.check`'e `packageDesign`: kayıt paketin `noktalar.csv` ve `cizgiler.csv`'siyle, ekibin elindeki
tasarımla denetlenir; dosyalar paketin özetine geri okunur (tutmazsa ret); verilen katmanlar yalnız çizimdeki tasarımın
değişimini söyler, bu kipte uyarı olur; 42 ortak durum (eski tasarımın ve bozuk paketin zip'leri Python'la), MCP;
Uygulama kontrolü'nde paketin tasarımıyla kutusu. Bulunan: önceki durumların paketlerinin CSV'leri sadık değildi
(“None”, boş çizgiler), düzeltildi. Açık: iş türleri ve zaman serisi, yetkili inceleme kaydı, paketin yüzeyi, cihaz
biçimleri, canlı cihaz.

**9 Kasım 2026, beşinci tur — paketin yüzeyi ([ADR 3220](../docs/adr/3220-field-package-surface.md)).** Kapsam:
**Harita + Yol + CBS**. Dayanak: Trimble Access yüzeyi projenin klasöründeki dosyadan okur (LandXML üçgenli DTM, TTM,
DXF); Leica Captivate yüzeyi ayrı DTM işi olarak alır. Kanıtlanan: Saha paketi yüzeyin kendisini `yuzey.xml` (LandXML 1.2
TIN, sayılar yuvarlanmadan) olarak taşır; bildirge dosyayı, köşe ve üçgen sayısını ve SHA-256'yı yazar. Paketin
tasarımıyla kontrolde yüzey farkı paketin yüzeyiyledir (SHA-256'ya geri okunur, tutmazsa ret); `surfaceChanged` çizimin
yüzeyinin paketinkinden başka olduğunu söyler. Başvuruda 6 yeni durum (5 cm alçak, yarım yüzeyli paket; zincirli
yaz-denetle), Python'da `yuzey.xml`'i değiştiren bağımsız test, MCP, masaüstü uyarısı. Açık: yüzeye en yakın uzaklık,
cihaz biçimleri (TTM), iş türleri ve zaman serisi, yetkili inceleme kaydı, canlı cihaz.

**9 Kasım 2026, altıncı tur — iş türleri ve izleme ([ADR 3620](../docs/adr/3620-asbuilt-job-kinds-and-monitoring.md)).**
Kapsam: **Harita + Yol + CBS**. Dayanak: TBC'nin Monitor Point Movement'ı (ilk dönem başvuru, noktalar adla, uyarı ve
alarm eşikleri), Trimble Access'in dönem karşılaştırması ve TBC'nin as-staked farkları (proje toleransıyla işaret).
Kanıtlanan: `cad.asbuilt.check`'e `kind` (`asBuilt`, `stakeout`, `monitoring`) ve `control`; izlemede bu dönem önceki
dönemle yalnız adla karşılaştırılır (fark = hareket), yüzey, çizgi, yerle eşleme ve paket reddedilir; kontrol noktaları
`checked`/`moved`/`missing`; başvuruya iki dönem katmanı ve 14 durum (62), Python'un aritmetiğiyle hareketler ve ters
koşu, MCP; Uygulama kontrolü'nde İş türü, izleme formu ve hareket sözleriyle tablo. Açık: zaman serisi (ikiden çok
dönem), uyarı ve alarm eşikleri, dönemlerin CRS ve epoğu, anlamlılık sınaması, yetkili inceleme kaydı.

**9 Kasım 2026, yedinci tur — yüzeye en yakın uzaklık ([ADR 4020](../docs/adr/4020-asbuilt-nearest-distance-to-surface.md)).**
Kapsam: **Harita + Yol + CBS**. Dayanak: Trimble Access'in Measure to surface'i (ölçülen noktadan yüzey modeline en yakın
uzaklık ve en yakın noktanın koordinatları saklanır; işaret alete göre), 9 Kasım 2026'da okundu. Kanıtlanan: yüzeyle
karşılaştırılan her noktaya `nearest` (işareti düşey farkınki) ve `nearestAt`; çekirdekte üçgene en yakın yer (köşe,
kenar, yüz bölgeleri) ve zeminin ızgarasıyla aday üçgenler; `surfaceBy: nearest` yüzey sınırını ona uygular; başvuruda
düzlemin dikdörtgenine kapalı biçim (65 durum), Python (normal boyunca ayak), MCP; Uygulama kontrolü'nde Yüzey farkı
seçimi ve En yakın sütunu. Açık: zaman serisi, yetkili inceleme kaydı, alete göre işaret.

**10 Kasım 2026, sekizinci tur — izlemenin dönem dizisi ([ADR 4420](../docs/adr/4420-monitoring-series-of-epochs.md)).**
Kapsam: **Harita + Yol + CBS**. Dayanak: Trimble Business Center “Monitor Point Movement” (başvuru dönemi, adla eşleme,
en az iki dönem; ADR 3620'nin okuması). Kanıtlanan: `cad.asbuilt.check`'in izleme işine `epochs` (önceki dönemler,
günleriyle) ve `date`: bu dönemde ölçülen her nokta ilk ölçüldüğü döneme göre her dönemde izlenir (`tracks`: başvuru,
adımlar, sınırı aşan adım), günler varsa ortalama yatay ve düşey hız; gün denetimi ve retler; 22 bağımsız durum (eski 65
değişmedi), Python (testin kendi okuması), MCP; masaüstünde Önceki dönemler satırı (günler katmanların Veri kümesi
bilgisinden) ve Dönem dizisi tablosu. Açık: yetkili inceleme kaydı, doğru uydurma, uyarı ve alarm eşikleri.

**10 Kasım 2026, dokuzuncu tur — dönemlerden doğru ve iki eşik ([ADR 4840](../docs/adr/4840-monitoring-trend-and-thresholds.md)).**
Kapsam: **Harita + Yol + CBS**. Dayanak: Trimble 4D Control (hız = kayan penceredeki regresyonun eğimi; Attention,
Warning, Alarm), TBC Monitor Point Movement (Warning, Alarm), Leica GeoMoS (düzeyli sınır, regresyon denetimi); resmî
metinlerde izleme eşiği ve doğru uydurma hükmü yok (DSİ, TBDY 2018, AFAD, KGM; BÖHHBÜY m. 21 yalnız C derece hızı).
Kanıtlanan: izleme dizisine `trend` (güven): üç ya da daha çok günlü dönemde nokta başına doğu, kuzey ve kot doğrusu (en
küçük kareler), hızlar, σ'ları ve Student t'yle anlamlı hareket (`fit`); `thresholds` (uyarı ve alarm; son yatay ve kot
hareketi, yatay ve kot hızı) her noktaya `state` ve aşılan sınırlar; beş ret; dördüncü dönemli çizimle 12 bağımsız durum
(34; eski 22 bayt bayt aynı), Python (numpy.polyfit), MCP; masaüstünde Dönem dizisi bölümü (Doğru uydurma, Uyarı ve
Alarm eşiği), özette durum sayıları, Hareketler | Doğru ve eşikler tablosu. Açık: yetkili inceleme kaydı (`.kcad`
bölümü), eşiklerin kaynağıyla saklanması, hareketin zaman grafiği, ağırlıklı doğru.

**11 Kasım 2026, onuncu tur — izleme incelemesinin kaydı, eşiklerin kaynağı, zaman grafiği ([ADR 5220](../docs/adr/5220-monitoring-review-record-and-time-chart.md)).**
Kapsam: **Harita + Yol + CBS**. Dayanak: Genelge 2025/4 m. 12(20) (unvan, ad soyad, tarih; “Kontrol edilmiştir”,
“Görülmüştür”), BÖHHBÜY m. 76, 82, 98, 5070 m. 5; TBC Monitoring Point Chart (zaman ekseni, bileşen seçimi, sarı ve
kırmızı bantlar). Kanıtlanan: yeni `cad.asbuilt.review` izleme işini eşikleri ve kaynağıyla, noktaların durumu, okunan
noktaların SHA-256 özeti ve inceleyenin beyanıyla `settings.monitoringReviews`'a yazar (tek adım; aynı ad değişir,
`remove`); her inceleme özetle güncel ya da eski sonuca ait; `.kcad` şema 253 ve bağımsız okuyucunun kuralları; 30
bağımsız durum, Python, MCP; masaüstünde Eşiklerin kaynağı, İnceleme bölümü, incelemeler tablosu ve Grafik (nokta,
Yatay | Doğu | Kuzey | Kot, doğru, eşik bantları). KentOS yetkiyi ve imzayı doğrulamaz. Açık: kayıttaki eşiklerin
forma alınması, raporu, Δ3D. Madde `[ ]` kalır.

### MAP-20 — Bütün iş akışlarını yeniden üretilebilir, durdurulabilir ve otomasyona açık teslim et [ ]

**Öncelik:** P0, diğer 19 maddeye yayılır. **Kod:** [K40]–[K45], [K42].
**Araştırma:** QGIS/GRASS kaynaklarında ortak hesap çağrısı ve açık işlem
tarifi; STAC/GeoParquet'te anlamlı veri sözleşmesi görülebiliyor. Bunların
üstüne aşağıdaki teslim ilkesi KentOS için önerilir. [S21], [S23], [S33], [S34]

- Kaynak→dönüşüm→kabul edilmiş ölçüm→yüzey→tasarım→analiz→pafta için
  yeniden üretilebilir işlem grafiği tasarla. Girdi kimlik/özetleri,
  işlem sürümü, birim/CRS/epok, parametreler ve çıktı revizyonu kaydedilsin.
  Mevcut Processing modelini ve job önbelleğini bunun temeli olarak kullan.
- Her ağır işlem UI iş parçacığından ayrı yürüsün; ilerleme, bellek/
  CPU/VRAM bütçesi ve iptal kanalı olsun. Durumlar “bekliyor / çalışıyor /
  iptal ediliyor / iptal / başarısız / tamamlandı” diye ayrışsın. Eski
  kaynakla veya kaybedilen yetkiyle sonuç yazımı revizyon/yetki kapısından geçmesin.
- Her yeni iş GUI, komut, Python, MCP ve uygun olduğunda Processing
  üzerinden aynı hesap/işleyiciye erişsin. `validate`/`plan` yazmasın;
  `execute` atomik uygulansın. Analiz aracı için yalnız sahne tıklama
  otomasyonu üretmek API desteği sayılmasın.
- Python API örneği, birim/CRS açıklaması, girdi/çıktı şeması, ret
  kodları ve gerçek senaryo belgesi aynı teslimde üretilecek. KentOS
  UI bileşenleri, `.kek`, isteğe bağlı uv ortamı/bağımlılık ve eklenti
  onayı için [plugins.md](plugins.md) ve [python.md](python.md) izlenecek.
- AI mevcut kayıtlı araçları kullanabilsin: veriyi keşfet, kapsamı
  belirle, planı/farkı üret, sonucu açıkla ve yetki dahilinde uygula.
  Sağlayıcı seçimi opsiyonel olsun; erişilemeyen/gizli veri sorgu,
  model girdisi veya çıktı dosyası üzerinden sızmasın. API anahtarı projeye yazılmasın.
- Bulutta aynı parsel/sınır/yüzey üzerinde eşzamanlı değişiklikler
  fark ve revizyonla uzlaştırılsın. Mevcut PostgreSQL/PostGIS ve taşınabilir
  dosya altyapısı kullanılsın; rakip destekliyor diye yeni kurumsal DB motoru eklenmesin.
- Büyük veri testleri gerçek ölçümle ayrı raporlansın: ilk görünüm,
  etkileşim p95/p99, tam kaynak sorgusu, yeniden hesap, RAM/VRAM ve
  iptal gecikmesi. GPU'nun hızlı önizlemesi toplam iş süresi diye sunulmasın.

**CBS ortaklığı:** iş grafiği, erişim/işlem günlüğü, Processing, Python,
MCP, eklenti ve AI sözleşmesi bütün ürünlerin ortak altyapısıdır. Harita
için ayrı, GIS'ten kopuk otomasyon ekosistemi kurulmaz.

**Kabul:** aynı küçük üretim işini GUI, Python ve MCP ile yap; geometri,
kimlik ilişkisi, retler ve kalıcı sonuçlar eşdeğer olsun. Ağır işi iptal et,
veri/izin değişirken sonucu yazmayı dene, yeniden açıp aynı tariften üret.
Bir yüzey noktası değiştiğinde hangi profil/hacim/paftanın yeniden
hesaplanması gerektiği görülsün; güncel olmayan çıktı başarıyla teslim edilmesin.

**7 Kasım 2026 — Harita projesinde proje ağacı ve yeniden üretim ([ADR 1720](../docs/adr/1720-map-project-tree-and-rebuild.md)).**
Kapsam: **Harita + Yol**. Kanıtlanan: `.kcad` şema 198 (Harita'nın çizim kayıtları ve kendiliğinden yeniden üretme;
sıfır hattı çizimi her projede) Harita'da planda platform çizildikten sonra kaydedilemeyen projeyi düzeltir; sıfır hattı
iki yüzeyinin damgasıyla tutulur; `road.project.query/rebuild/edit` Harita'yı kabul eder: bir yüzey kotu değişince
sıfır hattı “güncel değil” görünür, yeniden üretilir ya da açıksa aynı adımda kendiliğinden üretilir; masaüstünde
“Proje ağacı” paneli; eskimiş çizimi gösteren paftanın haritası baskı öncesi denetimde `outdated_drawing` hatası alır,
yayın ve kitabın PDF'i yeniden üretilene dek durur. Açık: atlas sayfaları, profil/hacim/pafta zincirinin tek görünüşü,
iş grafiği, iptal ve GUI/Python/MCP eşdeğerliği.

**7 Kasım 2026, ikinci tur — İş grafiği ([ADR 1940](../docs/adr/1940-project-graph.md)).** Kapsam: **Harita + Yol**.
Araştırma: ArcGIS Pro'nun geoprocessing geçmişi (parametreler, ortam, zaman, durum; projede ve metaveride; yeniden
açılır), Civil 3D'nin Prospector'daki “out of date” bayrağı ve otomatik yeniden kurma, QGIS Processing geçmişi, STAC
processing alanları; hiçbiri katmandan paftaya bütün zinciri göstermiyor. Kanıtlanan: `road.project.graph` yüzeylerin
katmanlarını, proje ağacının satırlarını ve bir çizimi gösteren paftaları kenarlarıyla (kurar, dayanak, kaynak: damga
o zaman/şimdi, gösterir: harita) okur; her çizimin tarifi (komut, sürüm, saklanan girdi, nesneler, damga) ve projenin
sistemi, epoku, kot sistemi; güncel olmayan çizimi gösteren pafta “teslim edilemez”; paftanın zemini ve sınaması baskı
denetimiyle ortak; 21 bağımsız durum (Rust, Python), aynı işin MCP üzerinden aynı grafikleri verdiği test; Proje ağacı
panelinde İş grafiği… penceresi, Tarifi kaydet. Açık: çizim kaydında işlem sürümü ve çıktı revizyonu (şema), ölçüm
arşivinin zincire bağlanması, tariften başka projede üretim, atlas sayfaları, iptal.

**8 Kasım 2026, üçüncü tur — yeniden üretim bir iş ([ADR 2440](../docs/adr/2440-rebuild-as-a-job-progress-and-stop.md)).**
Kapsam: **Harita + Yol**. Kanıtlanan: `road.project.rebuild` iş olarak koşunca ilerlemesini çizim çizim söyler,
durdurmayı çizimler arasında dinler; durdurulan yeniden üretim hiçbir şey yazmaz. Proje ağacı paneli Hepsini yeniden
üret'i ve ↻'yi iş olarak koşar: ilerleme çubuğu ve Durdur, pencere donmaz. Masaüstünün işi, Python'un işi ve düz çağrı
(Python, MCP) aynı sonucu verir (aynı çizimler ve sildikleri). Açık: bellek/CPU bütçesi, çizimin kendi hesabının
içinde durdurma, işlem sürümü ve çıktı revizyonu (şema 207), tariften başka projede üretim.

**8 Kasım 2026, dördüncü tur — çizim kaydında işlem sürümü ve çıktı revizyonu ([ADR 2840](../docs/adr/2840-drawing-record-version-and-revision.md)).**
Kapsam: **Harita + Yol**. Araştırma: STAC Processing'in `processing:version`/`processing:datetime`'ı, ArcGIS Pro'nun
geoprocessing geçmişi (ADR 1940'ın okuması). Kanıtlanan: çizim kaydı çizen komutun sürümünü ve yazımın yaptığı revizyonu
tutar (adımın kendi revizyonu, ikinci yazım yok); eski kayıt için tahmin yok; `.kcad` şema 209 (Rust okuyucu ve yazıcı,
bağımsız okuyucu ve başvuru yazıcısı; örnek, üç bozuk dosya, 1701 dosya aynı); İş grafiği'nin tarifinde `made` ve
`revision`, masaüstünde Revizyon sütunu; grafik durumları yakalanan revizyonlarla, MCP. Açık: tariften başka projede
üretim, bellek/CPU bütçesi, çizimin kendi hesabının içinde durdurma.

**9 Kasım 2026, beşinci tur — tariften başka projede üretim ([ADR 3240](../docs/adr/3240-produce-a-recipe-in-another-project.md)).**
Kapsam: **Harita + Yol**. Dayanak: QGIS modelleyicisinde model dosyası ve çalıştırırken verilen girdiler; ArcGIS Pro'nun
geçmişi projesiyle saklanır, başka yerde betik ya da model olur. Kanıtlanan: `road.project.produce` (Tariften üret)
İş grafiği'nin kaydettiği tarifin çizimlerini bu projede tek adımda çizer: tarifin kaynak kimlikleri adlarına çevrilir,
katman kimliğiyle kalır; var olan çizim (aynı komut, kaynak, katman) bırakılır; adıyla istenenler hepsi ya da hiçbiri,
hepsi istenince çizilmeyen nedeniyle bırakılır; sürüm denetimi, başka sistem uyarısı, ilerleme ve durdurma. 31 bağımsız
durum (tarifler elle, sıfır hatları başvurusundan), Python'da iki projenin aynı çizgileri, MCP, İş grafiği'nde
Tariften üret…. Açık: bütçe, çizimin kendi hesabının içinde durdurma, katmanların adla eşlenmesi.

**9 Kasım 2026, altıncı tur — tarifin katmanları adıyla, çizimin kendi hesabının içinde durdurma ([ADR 3640](../docs/adr/3640-recipe-layers-and-stop-within-a-drawing.md)).**
Kapsam: **Harita + Yol**. Dayanak: AutoCAD'in Layer Translator'ı (Map Same, Map, New), QGIS'in QgsFeedback'i (iş
parçacığı durdurmayı düzenli yoklar; alt adımın ilerlemesi bütünün aralığında). Kanıtlanan: İş grafiği'nin tarifi
çizimin katmanının tanımını (ad, renk, çizgi türü, kalınlık) taşır; Tariften üret katmanı `layers` ile verilen, yoksa
katlanmış adıyla bulunan, yoksa tanımıyla eklenen katmana çizer (kullanılmayan eklenen katman geri alınır, iki aynı adlı
katman sorulur); cevapta `layers`; 15 yeni bağımsız durum (46), Python ve MCP; koridorun şevli planı kesit kesit ilerler
ve durdurmayı kesitler arasında duyar, yeniden üretimde ve üretimde her çizim işin ilerlemesinden kendi payını alır;
İş grafiği'nde tarif önce gösterilir (katman seçimi, plan, Üret/Vazgeç). Bulunan: İş grafiği'nin MCP testi ADR 2840'tan
beri kırıktı (yakalanan revizyon), düzeltildi. Açık: bütçe (ölçüm ister), öbür çizimlerin kendi hesabının içinde durması,
tarif katmanının grubu ve tam stili.

**9 Kasım 2026, yedinci tur — tarifin katmanının grubu ve tam stili; öbür çizimlerin kendi hesabının içinde durması ([ADR 4040](../docs/adr/4040-recipe-layer-groups-style-and-stop-within-drawings.md)).**
Kapsam: **Harita + Yol**. Dayanak: AutoCAD'in Layer Translator'ındaki yeni katmanın alanları (ad, çizgi türü, renk,
kalınlık, saydamlık, çizim stili), QGIS'in QLR'ı (katman ağacı grup bilgisiyle; verilen gruba eklenir), GDAL'ın eş
yükselti üreticisinin ilerleme ve kesme geri çağrısı. Kanıtlanan: enkesit (km km), istinat duvarı (koridorun kesitleri,
sonra duvarın km'leri), eş yükselti (düzey düzey), kazı-dolgu (örtüşme, sonra bant bant) ve sıfır hattı çizimleri
ilerlemesini söyler ve durdurmayı kendi hesabının içinde duyar; sonuçlar değişmez. Tarif katmanın gruplarını, bütün
stilini ve adladığı proje çizgi türünün tanımını taşır; Tariften üret eklediği katmanı katlanmış adıyla bulunan ya da
eklenen gruplarına, tarifin stiliyle koyar, çizgi türünü projede yoksa ekler; kullanılmayınca hepsi geri alınır. 9 yeni
bağımsız durum (55), İş grafiği'nde yeni durum (22), Python, MCP, masaüstü. Bulunan: proje üreticileri ADR 3920'den beri
yüzey damgalarını boş çizimden hesaplıyordu (yazılmış durumlar doğru), düzeltildi. Açık: bütçe, öbür yedi çizimin kendi
hesabının içinde durması, katmanın saydamlığı ve türü.

**10 Kasım 2026, sekizinci tur — tarifin katmanının saydamlığı, türü ve Yazdır'ı ([ADR 4440](../docs/adr/4440-recipe-layer-transparency-type-and-print.md)).**
Kapsam: **Harita + Yol**. Dayanak: AutoCAD'in katman durumu (yazdırma açık ya da kapalı ve saydamlık katmanın saklanan
özellikleri arasında), QGIS'in stil kategorileri (Rendering'de saydamlık, Fields ayrı) ve Layer rendering'i (saydamlık,
karışım kipi). Kanıtlanan: İş grafiği'nin tarifi katmanın saydamlığını ve karışım kipini (maskesiz: maske projesinin
katmanlarını kimlikle keser), türünü ve Yazdır'ını taşır; Tariften üret eklediği katmana verir, adıyla bulunan katman
kendi görünüşünü korur; çizimin nesnesini katmanının türü tutmuyorsa üretim planda da `layer_geometry_mismatch` ile
reddedilir; maskeli, boş ve 0–1 dışı katman çizimi tutarsız tarif. Grafikte 1 (23), üretimde 9 yeni bağımsız durum (64),
Python, MCP, masaüstü. Bulunan: plan türlü katmanın tutmadığı nesneyi görmüyordu (yazım adımın sonunda reddediliyordu),
düzeltildi. Açık: bütçe, öbür yedi çizimin kendi hesabının içinde durması, katmanın alanları.

**10 Kasım 2026, dokuzuncu tur — yedi çizimin kendi hesabının içinde durması; tarifin katmanının alanları ([ADR 4860](../docs/adr/4860-stop-within-seven-drawings-and-recipe-layer-fields.md)).**
Kapsam: **Harita + Yol**. Dayanak: Netcad'in Tablo Düzenle ve Lookup Tanımı pencereleri (öznitelik kolonu, veri türü,
Gerekli; değer listesi ayrı veri tablosu), ArcGIS Pro'nun Copy'si (alan listeleri ve alt türler sınıfla birlikte; adı
olan bağımlı veri “_1”) ve durum şeridindeki iptal; ekran resimleri araştırma notunda. Kanıtlanan: etiketler (etiket
etiket), boykesit (arazinin yürüyüşü bir kez, sonra bantların sütunları), otokorkuluk ve menfez (koridorun kesitleri,
sonra kesitler), kavşak (kolların kesişiminin aranması), platform (köşe köşe şev çizgileri, tasarım yüzeyi, hacimler) ve
boru hattı profili (boru boru) kendi hesabının içinde durur; sonuçlar değişmez. Tarif katmanın alanlarını (bağlı
tablonun sütunu hariç), bağladıkları değer listelerini ve alt türlerini taşır; Tariften üret eklediği katmana verir:
aynı adlı ve aynı değerli listeye bağlar, başka değerli listeyi değiştirmeden tarifinkini “<ad>_1” adıyla, yoksa kendi
adıyla ekler; adıyla bulunan katmanın eksik ve başka türlü alanlarını söyler; beş ret. Grafikte 1 (24), üretimde 11 yeni
bağımsız durum (75), Python, MCP, masaüstü. Açık: formlar, değer bileşimleri, kayıt kuralları ve dizinler; bütçe
(gerçek veriyle ölçüm; bekliyor).

**11 Kasım 2026, onuncu tur — tarifin katmanının değer bileşimleri, kayıt kuralları, dizinleri ve formları; bulunan katmana eksik alanlar ([ADR 5240](../docs/adr/5240-recipe-layer-rules-forms-and-missing-fields.md)).**
Kapsam: **Harita + Yol**. Dayanak: ArcGIS Pro Copy (alan listeleri, alt türler, dizinler sınıfla birlikte) ve Export
Attribute Rules (kurallar ayrı araçla, alanlara adla bağlı); Netcad wiki giriş istiyor, okunmadı. Kanıtlanan: tarif
katmanın değer bileşimlerini, kayıt kurallarını, dizinlerini ve onu düzenleyen formların taslağını taşır (yayım
taşınmaz); Tariften üret eklediği katmana verir, form kimliği doluysa `-2`, geri alınan katmanla formu da gider
(`formsAdded`); yeni `addFields` bulunan katmana tarifin eksik alanlarını sonuna ekler, listeleri eklenen katmanınki gibi,
öbür tanımları değişmez (`fieldsAdded`, `recipe_layer_fields_added`); beş yeni ret; grafik 1, üretim 14 yeni bağımsız
durum, Python, MCP; masaüstünde Bulunan katman kutusu ve planın sözleri. Açık: bulunan katmana öbür tanımları ekleme,
formun yayımı, bütçe. Madde `[ ]` kalır.

## Uygulama sırası ve sahiplik

Ana madde sayısı 20'dir; aşağıdaki sıra yeni madde veya yeni tamamlanma
işareti oluşturmaz.

| Aşama | İşler | Geçiş koşulu |
| --- | --- | --- |
| Temeli koru | MAP-01, MAP-02, MAP-06, MAP-07; MAP-17/18 mevcut aktarım ve okunurluk; MAP-20 ortak sözleşmeleri | Mevcut ölçek, render, seçim, sağ tuş, tipli katman ve dosya açma regresyonları temiz; güncel masaüstü GUI kabulü var. |
| Kaynağı ve yüzeyi tamamla | MAP-03, MAP-04 temel katalog, MAP-05, MAP-12, MAP-13, MAP-14 | Ham veri/çözüm/türev ayrı; bağımsız doğruluk ve kaynak izleme; gerçek veriyle iptal/bellek kanıtı. Donanımsız kısım ayrı. |
| Tasarıma ve üretime bağla | MAP-15, MAP-16, MAP-18, MAP-19 çevrimdışı; MAP-17 seçilmiş mühendislik profilleri | Bir kaynağın değişimi yüzey, tasarım, analiz ve teslimde kontrollü izleniyor; GIS tüketimi ve otomasyon tamam. |
| Planlama ve kurumsal veri | MAP-08 teknik model, MAP-09, MAP-10; MAP-04 ileri çıkarım | Tipli semantik veri, yetki, senaryo, profil doğrulaması ve kaynaklı raporlar var. Resmî işlem kapıları açık değil. |
| Cihaz / kurumsal son kabul | MAP-03/19 canlı donanım; MAP-08 resmî kapsam, MAP-11 ve MAP-09/18 resmî profil çıktıları | Gerçek cihaz sağlanmış ve saha testi yapılmış; mevzuat kapsamı sahibiyle ayrı çalışılmış, güncel profil ve yetkili uzman/kurum kabulü alınmış. |

MAP-08'in teknik veri modeli MAP-09/10'la erken tasarlanabilir; resmî parsel
işlemleri bundan ayrı son kapıda kalır. MAP-20 sona bırakılan toplu bir
“API ekleme” işi değildir: her teslimin parçasıdır. [road.md](road.md),
[3d.md](3d.md), [gis.md](gis.md) veya diğer planlarda zaten biten ortak iş
yeniden yazılmaz; bu plandaki yeni kabul kapsamı için tekrar kullanılır.

## Her madde için ortak kalite ve kabul koşulları

- **Mevcut davranışı koruma:** önce güncel commit'ten masaüstü derlemesi
  ve mevcut ilgili örneklerle başlangıç kaydı alınır. İşlev, sadece yeni
  test sahnesinde değil kullanıcının gerçek koordinatlı ve karışık kaynaklı
  projesinde de sınanır. Test penceresi/derlemesi ve commit belirtilir.
- **Gerçek etkileşim:** fare, klavye, sayısal alan, Enter, sağ tuş Onayla,
  Esc, Undo/Redo, dar/geniş pencere ve art arda zoom/pan denenir. Hesap
  testinin geçmesi GUI kabulünü kapatmaz. Ekran görüntüsü tek başına
  etkileşim kanıtı da değildir; işlem adımı ve önce/sonra veri durumu gerekir.
- **Görüntü kanıtı:** ekran görüntüleri yerelde, repo dışında tutulur.
  Kabul kaydı gerekirse görüntünün konumunu, senaryosunu ve sonucunu
  belirtir; büyük ekran görüntüleri Git'e eklenmez.
- **Bağımsız sayısal kanıt:** test bekleneni aynı uygulama fonksiyonunu
  çağırarak üretmez. Analitik örnek, yüksek hassasiyetli hesap veya uygun
  bağımsız motor/veri kullanılır. Datum, birim, epok ve tolerans belirtilir.
- **Kalıcılık ve işlem bütünlüğü:** validate/plan/ret/iptal belgeyi,
  dirty durumunu ve undo zincirini değiştirmez. Başarılı uygulama tek
  mantıksal değişikliktir; kaynak/ilişki/sonuç save–reopen ile korunur.
- **Erişim ve birlikte çalışma:** kilitli katman, salt okunur kullanıcı,
  alan/kayıt yetkisi, eşzamanlı kaynak değişimi ve tekrar gönderilen
  istek sınanır. Bir analiz/AI/eklenti yolu GUI'nin veri kuralını aşamaz.
- **Performans:** veri boyu, nokta/üçgen/nesne sayısı, cihaz/işletim
  sistemi, CPU/GPU yolu, ilk/ısınmış ölçüm ve bellek tepe değeri raporlanır.
  Önizleme ile tam çözünürlüklü analiz ayrı ölçülür; bütçe uygulama öncesi
  belirlenir. Başarılmayan hedef sayısı başarı iddiasına dönüşmez.
- **Eksiksiz yüzey:** uygun UI, komut kataloğu, Python örneği, MCP,
  Processing ve paylaşılmış CBS yeteneği birlikte gözden geçirilir.
  Kapsam dışı donanım/profil açık yazılır; bu kısım tamamlanmış işaretlenmez.

## İncelenen web kaynakları

Erişim/inceleme: **31 Ekim 2026**. Aşağıdaki **35** satır, gerçekten içeriği
okunan ayrı kaynaktır. Sürüm varsa korunmuştur. Ürün sayfası yeteneğin üretici
beyanını gösterir; kod, doğruluk testi veya KentOS performans kanıtı değildir.
Her kaynak için KentOS'a aktarılan bilgi kısaca belirtilmiştir.

| No | Kaynak | İncelemede kullanılan bilgi / sınır |
| --- | --- | --- |
| S01 | [Netcad GIS][S01] | CAD/CBS birlikte üretim, kaynaklar ve veri alışverişi; kapalı motorun matematiği hakkında çıkarım yok. |
| S02 | [NetSurf][S02] | Arazi kaynakları, yüzey güncelleme, eğri, profil ve hacim ilişkisi. |
| S03 | [Netmap][S03] | Parsel, malik/dağıtım ve grafik/tablo denetimi; güncel hukuk doğrulaması sayılmadı. |
| S04 | [Planet][S04] | Plan seviyeleri, plan verisi ve kontroller, PlanGML ve alan istatistiği; incelenen ürünün adı Planet. |
| S05 | [Netpro][S05] | Yol geometrisi, kesit, metraj ve belgeleme akışının ilişkisi. |
| S06 | [Netkamu][S06] | Kamulaştırma verisi, sahiplik/tablo ve teslim denetiminin birlikte ele alınması. |
| S07 | [Nettop][S07] | Arazi toplulaştırmasında öneri, değerlendirme, sahiplik ve kontrol akışı. |
| S08 | [Civil 3D 2027 — Survey Databases][S08] | Gözlem/kontrol/ekipman verisinin çizimden ayrı tutulması. KentOS için aynı depolama motoru zorunlu değil. |
| S09 | [Civil 3D 2027 — Surface Boundaries][S09] | Dış/göster/gizle/veri kırpma sınırları ve işlem sırası; görsel gizleme ile veri çıkarma farklı. |
| S10 | [Bentley OpenCities Map][S10] | Şema/kurallı CAD+GIS verisi ve bağlam kaynakları. Ticari veritabanı listesi KentOS'a bağımlılık kararı olarak alınmadı. |
| S11 | [Bentley OpenSite][S11] | İlişkili saha/tesviye ve arazi işi tasarımı. Üretici hız beyanı KentOS hedefinin kanıtı değil. |
| S12 | [TBC — Understanding Baseline Processing][S12] | GNSS oturumu, anten/yörünge seçimi ve çözüm üretiminin nokta içe aktarmadan farklı oluşu. |
| S13 | [TBC — Adjust Network][S13] | Ağ, kontrol, kalite, hata bilgisi ve yeniden hesap akışı. |
| S14 | [TBC — Scanning and point clouds][S14] | Kayıt, sınıflama, çıkarım, as-built karşılaştırma. Bazı yeteneklerin veri/lisans kapsamı ürüne özgü. |
| S15 | [TBC — point feature extraction][S15] | Buluttan nokta varlığı üretimi ve kod/öznitelik atama tanımı. |
| S16 | [12d — Surveying][S16] | Modern LiDAR, gerçekleşen veri ve tasarım uygunluk akışları. Sayfadaki eski yöntemler yeni hedefe alınmadı. |
| S17 | [ArcGIS Pro 3.5 — Parcel least squares][S17] | Kayıtlı ölçü, ağ ve ağırlıklı analiz; parsel polygonunun ötesindeki veri ilişkisi. |
| S18 | [ArcGIS Pro — Run least squares adjustment][S18] | Analiz çıktısını inceleme ile kaynağa uygulamanın ayrılması. Ürünün varsayılan eşikleri kopyalanmadı. |
| S19 | [ArcGIS Urban 11.5 — Create a plan][S19] | Çalışma alanı, mevcut durum ve alternatiflerin ayrılması; KentOS senaryo tasarımına referans. |
| S20 | [XLeitstelle — XPlanung FAQ][S20] | Makinece okunur plan ve şema/profil doğrulaması; teknik doğrulamanın uzmanlık/karar onayı olmayışı. |
| S21 | [QGIS release-4_2 — gelişmiş çizim kaynak kodu][S21] | `QgsAdvancedDigitizingDockWidget`: sert/yumuşak kilitler, X/Y/Z/M ve `QgsCadUtils::alignMapPoint` çağrısı. Gerçek kod okundu; testing belgesi kararlı sürüm diye sunulmadı. |
| S22 | [GRASS stable 8.5 — v.clean][S22] | İşlem türü, sıra, eşik, hata çıktısı ve veri birimi ayrımı. |
| S23 | [GRASS — vector/v.clean/main.c][S23] | Temizleme adımlarının sıralı yürütülmesi ve topoloji kurma çağrıları gerçek koddan kontrol edildi; dal değişebilir. |
| S24 | [Geoscience Australia — DynAdjust][S24] | Resmî depodaki 3B ağ/kovaryans ve büyük ağ yaklaşımı açıklaması. Çözücünün iç kodu satır satır denetlenmiş sayılmadı. |
| S25 | [PROJ stable — Vertical grid shift][S25] | Düşey ızgara, kapsam ve zaman boyutunun koordinat işlemine etkisi. |
| S26 | [PROJ stable — Kinematic datum shifting][S26] | ENU hız, referans zaman ve zamana bağlı dönüşüm modeli. |
| S27 | [PDAL — filters.smrf][S27] | Zemin sınıflama parametreleri ve çıktı sınıfı. PDAL kurma veya bağımlılık ekleme kararı alınmadı. |
| S28 | [OGC — InfraGML][S28] | Parçalar halinde mühendislik/ölçüm/arazi bölümü modeli. Sayfanın ilk kapsamı ıslak altyapıyı bütünüyle içermiyor; hidrolik model standardı diye sunulmadı. |
| S29 | [US EPA — EPANET][S29] | Basınçlı su ağı hidrolik/su kalitesi hesaplarının analiz grafiğinden farkı. |
| S30 | [US EPA — SWMM][S30] | Yağmursuyu/hidroloji/hidrolik çözüm kapsamı; eğim haritasının simülasyon yerine geçmemesi. |
| S31 | [COPC 1.0 specification][S31] | LAZ 1.4 tabanlı seçmeli okuma, octree/hiyerarşi ve parça düzeni. Belgenin yaşı tekniği eski iş akışı yapmıyor; mevcut desteğin üzerine ihtiyaç tanımlandı. |
| S32 | [OGC — 3D Tiles standard sayfası][S32] | 1.1 standart bağlantısı ve büyük 3B içerik akışının amacı incelendi. Büyük tam normatif belge bu oturumda açılamadı; tam standarda uygunluk denetimi yapılmış sayılmaz. |
| S33 | [STAC — The STAC Specification][S33] | Item/Collection/Asset/zaman ve keşif sözleşmesi. Sayfadaki örnek sürüm en yeni sürüm iddiası yapılmadı. |
| S34 | [GeoParquet 1.1.0][S34] | Geometri kolonları, CRS/PROJJSON, epoch ve kapsama metadata'sı. İç CAD ilişkilerini bütünüyle saklama garantisi değil. |
| S35 | [TKGM — 2025/4 genelgesi][S35] | Belgenin kapsamı ve harita/plan tesliminde kayıtlı teknik bağlam incelendi. 12 Mayıs 2025 tarihli bu belge 31 Ekim 2026'da bütün kuralların yürürlük doğrulaması olarak kullanılmadı; oran/sınır türetilmedi. |

### Erişim sınırları ve uygulamadan önce tamamlanacak kaynak doğrulaması

- Netcad teknik wiki sayfalarında zaman aşımı alındı; ürün sayfalarının
  içeriği okundu, açılamayan teknik wiki bu 35 kaynağa sayılmadı. Özellikle
  belirli komutun bütün parametreleri doğrulanmış gibi yazılmadı.
- Türkiye PlanGML resmî şema uç noktasının güncel içeriği bu oturumda
  edinilemedi. MAP-09'un uygulama kapısı: resmî şema/profil, sürüm, kod
  listeleri ve örnek geçerli/geçersiz teslim paketlerinin edinilmesidir.
- HGM'nin güncel jeoit dağıtım sayfası arama dizininde görüldü fakat
  içerik açılışı zaman aşımına uğradı; kaynak sayısına alınmadı. Üretim
  ızgarası için resmî temin, kapsam ve kullanım koşulları doğrulanacak.
  Kamuya açık gösterim/örnek ızgarası otomatik üretim modeli kabul edilmez.
- 3D Tiles tam normatif 1.1 HTML belgesi araç boyut sınırını aştı;
  standart sayfasının amaç/sürüm bilgisi okundu. İçerik türü/uzantı ve
  uygunluk testi, [3d.md](3d.md) uygulaması sırasında normatif kaynakla yapılır.
- Canlı kaynaklar değişebilir. Uygulama başlarken gerçekten seçilen
  standart/şema/model sürümü ve açık kaynak commit'i sabitlenir; bu
  rapordaki araştırma tarihi sonsuz geçerlilik iddiası değildir.

[S01]: https://www.netcad.com/tr/urunler/netcad-gis
[S02]: https://www.netcad.com/tr/urunler/netsurf
[S03]: https://www.netcad.com/tr/urunler/netmap
[S04]: https://www.netcad.com/tr/urunler/planet
[S05]: https://www.netcad.com/tr/urunler/netpro
[S06]: https://www.netcad.com/tr/urunler/netkamu
[S07]: https://www.netcad.com/tr/urunler/nettop
[S08]: https://help.autodesk.com/cloudhelp/2027/ENU/Civil3D-UserGuide/files/GUID-E0B6AAE2-A5EC-438F-8687-B5E023F85643.htm
[S09]: https://help.autodesk.com/cloudhelp/2027/ENU/Civil3D-UserGuide/files/GUID-3EF4691D-2645-4357-819C-E3FA3E14BF21.htm
[S10]: https://www.bentley.com/products/opencities-map/
[S11]: https://www.bentley.com/products/opensite/
[S12]: https://help.fieldsystems.trimble.com/tbc/1922.htm
[S13]: https://help.fieldsystems.trimble.com/tbc/396.htm
[S14]: https://help.fieldsystems.trimble.com/tbc/discover-scanning-point-clouds.htm
[S15]: https://help.fieldsystems.trimble.com/tbc/26260.htm
[S16]: https://www.12d.com/product/surveying.html
[S17]: https://pro.arcgis.com/en/pro-app/3.5/help/data/parcel-editing/least-squares-parcel-fabric.htm
[S18]: https://doc.esri.com/en/arcgis-pro/latest/help/data/parcel-editing/runleastsquaresadjustment.html
[S19]: https://doc.arcgis.com/en/urban/11.5/help/help-create-plan.htm
[S20]: https://xleitstelle.de/XPlanung/faq
[S21]: https://raw.githubusercontent.com/qgis/QGIS/refs/heads/release-4_2/src/gui/qgsadvanceddigitizingdockwidget.cpp
[S22]: https://grass.osgeo.org/grass-stable/manuals/v.clean.html
[S23]: https://raw.githubusercontent.com/OSGeo/grass/main/vector/v.clean/main.c
[S24]: https://github.com/GeoscienceAustralia/DynAdjust
[S25]: https://proj.org/en/stable/operations/transformations/vgridshift.html
[S26]: https://proj.org/en/stable/operations/transformations/deformation.html
[S27]: https://pdal.org/en/latest/stages/filters.smrf.html
[S28]: https://www.ogc.org/standards/infragml/
[S29]: https://www.epa.gov/water-research/epanet
[S30]: https://www.epa.gov/water-research/storm-water-management-model-swmm
[S31]: https://copc.io/
[S32]: https://www.ogc.org/standards/3dtiles/
[S33]: https://stacspec.org/en/about/stac-spec/
[S34]: https://geoparquet.org/releases/v1.1.0/
[S35]: https://www.tkgm.gov.tr/sites/default/files/2025-05/2025_4%20Sayili%20Tescile%20Konu%20Harita%20ve%20Planlarin%20Yapimi%20ve%20Kontrolu%20Genelgesi.pdf

[K01]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/apps/desktop/src/module_surfaces.rs#L214
[K02]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/contracts/src/document.rs#L91
[K03]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/contracts/src/document.rs#L1040
[K04]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/crs/operation.rs#L203
[K05]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/crs/geoid.rs#L50
[K06]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/crs/ground.rs#L90
[K07]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/render/wgpu/src/lib.rs#L27
[K08]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/render/wgpu/src/styled/gpu.rs#L1339
[K09]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/contracts/src/formats.rs#L704
[K10]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/formats/src/gnss/nmea.rs#L26
[K11]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/apps/desktop/src/calc/fieldbook/mod.rs#L1
[K12]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/application/src/survey_points.rs#L67
[K13]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/survey/adjust/horizontal.rs#L23
[K14]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/survey/adjust/mod.rs#L61
[K15]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/survey/adjust/linalg.rs#L1
[K16]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/ops/edge_shift.rs#L22
[K17]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/ops/topology_rules/mod.rs#L28
[K18]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/ops/topology_rules/incremental.rs#L145
[K19]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/application/src/parcels.rs#L19
[K20]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/style/src/system.rs#L1
[K21]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/application/src/scenarios_edit.rs#L1
[K22]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/application/src/rasters_georef.rs#L485
[K23]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/services/src/stac/mod.rs#L1
[K24]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/formats/src/raster/cog.rs#L1
[K25]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/pointcloud/src/ops/mod.rs#L1
[K26]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/pointcloud/src/ops/ground.rs#L17
[K27]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/pointcloud/src/ops/query.rs#L11
[K28]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/geom/delaunay.rs#L1
[K29]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/raster/src/contours.rs#L1
[K30]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/commands/src/cad_meshes.rs#L1
[K31]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/contracts/src/network.rs#L1
[K32]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/geometry-core/src/ops/lrs/mod.rs#L1
[K33]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/application/src/gis_derive.rs#L240
[K34]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/application/src/gis_takeback.rs#L1
[K35]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/contracts/src/xref.rs#L45
[K36]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/sheet/src/atlas.rs#L137
[K37]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/sheet/src/display/map.rs#L1
[K38]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/sheet/src/pdf/geo.rs#L1
[K39]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/shared/sheet/src/preflight.rs#L1
[K40]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/processing/src/lib.rs#L1
[K41]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/server/application/src/jobs.rs#L1
[K42]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/server/application/src/job_cache.rs#L1
[K43]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/headless/src/dispatch.rs#L1
[K44]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/python/src/lib.rs#L1
[K45]: https://github.com/mcihad/kentos-cad/blob/5cabec02be37cd9b175f0764e3aafcfc8d89f90e/crates/native/mcp/src/tools.rs#L1
