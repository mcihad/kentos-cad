# Çekirdek ve belge

Belgenin modeli, geri alma, kimlik, katman ağacı, birim, denetim ve kayıt kararları. Maddelerin sonundaki numara eski
ADR'nindir (bkz. [dizin](README.md)). Dosya biçimi [dosya-bicimleri.md](dosya-bicimleri.md)'de, komut protokolü
[komutlar.md](komutlar.md)'dadır.

## Yapı

- Depoda tek Cargo çalışma alanı vardır; bağımlılıklar tam sürüme kilitlenir (`=`) ve sahibin onayıyla eklenir. (0001)
- Sözleşmelerin tek tanımı Rust'tadır (`crates/shared/contracts`); saklanan her belge `format` ve `version` taşır. (0002)
- Belgeye yazılan ya da bir CAD kararı veren her hesap ortak saf crate'lerdedir; kamera ve ekran pikseli hesabı istemcide
  kalır. (0008)
- Masaüstü native bir Rust uygulamasıdır: Iced, `kentos-ui` ve KentOS'un kendi wgpu hattı; webview kabuğu değildir. (0010)
- Masaüstü çekirdeği (`apps/desktop`), Mimari paketi (`apps/desktop-arch`) ve program (`apps/kentos-cad`) ayrı
  paketlerdir; kabuğun modüle dokunduğu her yer `ModuleParts` arayüzünün bir yöntemidir. (9199)
- Web uygulaması ve WASM kaldırılmıştır; `apps/web` ve `crates/wasm` geri gelemez. (9402)

## İşlem ve geri alma

- `transact` ya hep ya hiç çalışır: hata olursa uygulananlar ters sırayla geri alınır, sürüm ve kirli işareti
  değişmez. İç içe çağrı bir kayıt noktasıdır; geri alınan işlemin kimlikleri yeniden kullanılmaz. (0003)
- Native belge (`kentos-domain`) `.kcad`'in tuttuğu her şeyi tutar. Geri alma geçmişi 200 adımdır; yeni adım yinelemeyi
  siler; grup içindeki adımlar tek adım olur. (0020)
- Belgenin değişiklik günlüğü sınırlıdır; okuyucu bir `ChangeMark` tutar ve yalnız değişen yuvaları yeniden okur, geride
  kalırsa her şeyi okur. (0029)
- Pafta tasarımcısının düzenlemesi kendi geçmişindedir; açık bir belge grubunda ya da değişiklik kümesinde pafta da
  modelle aynı geri alma adımına girer. Geri alma geçmişi dosyaya yazılmaz. (0590)

## Kimlik

- Nesnenin kalıcı kimliği UUID v7'dir: nesneyi oluşturan istemci verir, hiç değişmez. Yuva (`id`) yalnız çalışma sırasında
  geçerlidir; dosya, API ve komut sınırında kalıcı kimlik kullanılır. (0014)
- Eski v4 kimlikler geçerli kalır; hiçbir kural UUID sürümüne dayanmaz. (0014)

## Katman ağacı

- Katman ya da grup eklemek tek geri alma adımıdır; ağaçta olan kimlik reddedilir, geri almayla giden etkin katmanın yerine
  ağacın ilk katmanı etkin olur. (0076)
- Katman silme tek adımdır: altındaki her şey ve üzerindeki nesneler birlikte gider, geri alma hepsini yerine koyar.
  Etkin katman silinmez; dolu katman için sorulur. (0072)

## Nesne modeli

- Köşe kotu: çizgide `za`/`zb`, çoklu çizgi ve alanda `zs`. “Kot yok” ayrı bir durumdur (`null`), 0 değildir; değer
  metredir. (0142)
- Çok parçalı alan: ilk parça alanın kendi alanlarıdır, ötekiler `parts`'tadır; alan, parçaların delikleri düşülmüş
  alanlarının toplamıdır. Parça sırası korunur. (0143)
- Çoklu çizgi ve nokta da `parts` alır; çok parçalı çizgi çoklu çizgi olarak tutulur. (0174)
- Kapalı çoklu çizgi alan değildir: `$alan`'ı yoktur, tek parçalıdır, son büküm kapanan kenarındır. Kenar genişlikleri
  çiftler hâlindedir; hepsi sıfırsa genişlik yoktur. (0258)
- NURBS `degree` (1–11), denetim noktaları ve düğümleriyle tutulur; doğruluğu tek kural (`nurbs_problem`) denetler ve
  okuyucu, komut ve yazıcı onu kullanır. (0259)
- Dolu alan (SOLID, TRACE) kapalı alan ve dolgusudur; bölge (REGION) delikli/parçalı alandır; maske (WIPEOUT) alanın
  `mask`'ıdır ve sınırından seçilir. Bunlar için ayrı tür açılmaz. (0264)
- Nesne ekleri (`attachments`) en çok 64'tür; gömülü fotoğraf içeriğinin özetiyle adlanan kitaplık varlığıdır; blok
  tanımının nesnesinde ek yoktur. (0225 §1)
- Yeni alan ya da tür önce bağımsız yazılmış bir `.kcad` örneğiyle gelir ve modelin bütün katmanlarından geçer; eski
  okuyucu özelliği açıkça reddeder, yeni okuyucu eski dosyayı açar. (0265)

## Birim

- Geometri metre tutulur; çizim birimi yalnız okuma ve yazma birimidir. Yeni yerel çizimin varsayılanı mm'dir, yazı ve
  ölçü ölçeği 1:1'dir. (0624)
- Çizim birimi mm, cm, m, inç ya da ayaktır ve yalnız koordinat sistemi olmayan yerel projede seçilir; sistem atanan proje
  metrededir. (0165, 0262)
- Uzunluk biçimi projenin `lengthStyle` ayarıdır; ayak ya da inç işaretli uzunluk her projede okunur. (0262)
- Birim değiştirme (`cad.units.change`) iki yoldur: `keep` boyları, `scale` sayıları korur. Birim ve geometri tek adımdır;
  açılar ve oranlar ölçeklenmez. (0256)
- `scale` kullanıcı koordinat sistemlerinin başlangıçlarını da ölçekler; plan ve uygulama aynı hesabı kullanır. (0817)
- Birim düzeltmesi canlı ilişkileri (bağlı ölçü, tarama, dizi) çizilen sonuçla değil kaynaklarıyla taşır; paftanın kâğıt
  boyları ve oranları kalır. (0818 §2)
- Çizimde tek ölçek vardır, adı “çizim ölçeği”dir; yazı ve ölçü boylarını belirler. CAD'de yazılar gerçek boyunda durur:
  çizgilerle birlikte büyür ve küçülür. (0626)
- Yeni çizimin birimi ve ölçeği arayüzde, Python'da ve MCP'de aynı sihirbaz kuralından (`NewRequest`) geçer; pencerenin
  soramadığı birleşim reddedilir, düşürülmez. (0245)

## Koordinat sistemi

- Yatay sistem, düşey sistem ve epok ayrı tutulur; dönüşüm (`cad.crs.transform`) yazmayan bir sorgudur ve raporunda
  kaynağın belirsizliği ile dönüşümün doğruluğunu ayrı verir. (0519)

## Kayıt, sağlık ve kurtarma

- Kayıt önce geçici dosyaya yazılır, diske indirilir, geri okunur, ancak sonra adı verilir; süreç ölümü ya da dolu disk
  eski dosyayı ve açık çizimi bozmaz. (1006)
- Büyük çizim sınırlı bellekle kaydedilir ve açılır: kodlayıcı nesneleri olduğu yerden okur, doğrulama nesne nesnedir.
  (0654)
- Yeni proje ilk kaydında adını dosyasından alır; kişinin verdiği ad değişmez. Proje her yerde tek adla görünür. (9138)
- Denetle (`cad.drawing.audit`) bozuk ilişkileri, kayıp stilleri ve kullanılmayan kaynakları bulur; bozuk nesne önce
  önizlenir. (0306)
- Çizimi temizle boş, yinelenen (ilki kalır) ve eş doğrultulu nesneleri toleransla birleştirir ve kaybı raporlar. Bütün
  çizimde kilitli ve gizli katmandakilerin sayısı söylenir. (0305)
- Sağlık grubu yalnız adıyla istenir: T birleşimi eksiği, eksenden sapma, uzak nesne ve yinelenen blok tanımı adaydır,
  onarım değildir. (1005 §1)
- Onar (`cad.drawing.repair`) yalnız incelenmiş bulguyu düzeltir; sırası T birleşimi, açı, bloktur ve cevabı uygulanan
  tarifi yazar. Çoklu çizgi kenarı döndürülmez, uzak nesne kendiliğinden silinmez. (1005 §2, 1012)
- Açılışta sağlık denetimi isteğe bağlıdır (`appearance.openHealthCheck`, kapalı başlar): salt okunurdur, arayüz iş
  parçacığının dışında en çok 2 saniye koşar. (1009)
- Bozuk `.kcad` katı okuyucudan ayrı yolla (`kentos_kcad::salvage`), ayrı bir kopyaya kurtarılır; çizim yalnız katı
  okuyucudan geçen parçalardan kurulur. (1013)
