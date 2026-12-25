# KentOS CAD kılavuzu — §0 Güncel karar özeti: CAD çekirdeği

> §0'ın bir alanı ([dizin](00-guncel-karar-ozeti.md)). Ortak CAD çekirdeğinin kararları: çizim ve düzenleme araçları, tarama, blok, ölçek ve kalınlık, görünümler, DXF ve teslim paketi. Kararlar 25 Aralık 2026'da kaldırılan CBS ve Harita alanlarının dosyalarından alındı; metinleri yazıldıkları gündeki gibidir, andıkları CBS, Harita ve Yol yüzeyleri artık yoktur. Yeni karar bu dosyanın başına yazılır.

- **Fotoğraf düzenleyici ve formda galeri (30 Kasım 2026; [ADR 0887](../adr/0887-photo-editor-and-form-gallery.md)).**
  - Ayrı crate `kentos-image-edit`: dik okuma (EXIF yönü), döndürme, aynalama, kırpma, parlaklık ve kontrast. Kendi
    JPEG kodlayıcısı, EXIF korunur. Komut `cad.photos.edit`: düzenlenen hâl kitaplığa girer, ek onu gösterir; asıl
    fotoğraf değişmez.
  - Görüntüleyicinin "Düzenle"si düzenleyiciyi açar; formun ek öğesinde fotoğraflar yatay kayan küçük resim
    galerisidir.

- **Kaydedilen satır ekranda kalır; Bilgi'nin kaydı Öznitelikler'de; proje kaldığı yerde açılır (30 Kasım 2026;
  [ADR 0886](../adr/0886-cbs-saved-rows-inspector-and-start-view.md)).**
  - Kayıt katmanı hemen yeniden okutur, okuma bitene kadar yazılan nesne çizilir (`DataView::hold`).
  - Bilgi kartı açıkken Öznitelikler kartın kaydını gösterir; CBS'de alanlar en üstte. Düzenlenen veri katmanının
    satırı panelden yazılır (satır oturuma alınır); formun başka katmandan listesi panelde de seçilir.
  - Yeni CBS projesinin başlangıç noktası (Y, X; Yeni projeler'in sisteminde) ve ölçeği uygulama ayarıdır
    (`newProjects.startEast/startNorth/startScale`); başka sistemdeki projede nokta çevrilir.
  - Projenin son görünümü bu bilgisayarda saklanır (`son-gorunumler.json`), açılışta başlangıç görünümünden önce gelir.

- **Düzenleme hedefi ve oturumlar söylenir; Aç önce dosyayı sorar; kaydedilmemiş sekmeyle kapatma soruyla (27 Kasım
  2026, T9, T10 ve sahibin sözü; [ADR 9347](../adr/9347-edit-target-sessions-file-first-open-and-close-question.md)).**
  - Düzenlemeyi başlat/bitir'in ipucu etkin katmanı, bekleyenini ve açık kalan öbür oturumları söyler. Tablonun çubuğu
    oturumu gösterir; birden çok oturumda “Düzenlenen katmanlar ▾” her katmana tek basışla götürür.
  - Aç önce dosyayı seçtirir, kaydetme sorusu ondan sonradır. Başka sekmede kaydedilmemiş çizim varken pencere
    kapatılınca soru hepsini adlarıyla sayar.

- **Yeni proje sayfası adını taşır, iki yer ayrılır; görünüm ölçeği çizim ölçeğinden ayrılır; Seçime sığdır ve
  Katmana sığdır (27 Kasım 2026, 27 Kasım CBS incelemesinin 4. ve 8. maddeleri ve simgeler;
  [ADR 9343](../adr/9343-project-page-name-scales-and-fit-commands.md)).**
  - CBS'nin yeni proje sayfası “Proje adı ve koordinat sistemi”dir; notu proje dosyasının ve veri tablolarının yerini
    ayırır. GeoPackage alımı bağlama ve kopyalamanın sonucunu dosya adlarıyla söyler.
  - Durum çubuğu “Görünüm ölçeği”ni, Denetçi Çizim ölçeği ile Görünüm ölçeğini ayrı satırlarda gösterir. Seçime
    yakınlaştır “Seçime sığdır” oldu; yeni Katmana sığdır (`view.zoomLayer`) Gezinme ▾'dedir.

- **Dosya eylemleri önkoşullarını söyler; Veri ekle kaynak türlerine göre başlıklanır (27 Kasım 2026, 27 Kasım CBS
  incelemesinin 3. ve 9. maddeleri; [ADR 9342](../adr/9342-file-menu-prerequisites-and-add-data-groups.md)).**
  - Seçilenleri kaydet seçim yokken kapalıdır ve nedenini söyler. Aç ile Yeni sekmede aç sekmeyi, Açılış raporu
    dosyayı ve açıldığı anı söyler. Bulut eylemlerinin kapalılık nedenleri ayrıdır. Paketle pakete gireni klasörden
    önce listeler.
  - Şerit menüleri bloklarının başlıklarıyla okunur. Veri ekle: Vektör, Raster ve karo, Nokta bulutu ve mesh, Harita
    ve CAD, Saha verileri. GeoPackage penceresi karo tablolarını da gösterir; servis pencereleri görüntü katmanını ve
    özellik tablosunu ayırır.

- **Karşılaştır üç görünümde kapanır, panel düğmeleri grubu söyler, simgeler satırda (27 Kasım 2026, CBS incelemesinin
  9. maddesi ve simge tabloları; [ADR 9337](../adr/9337-unavailable-actions-panel-names-and-icons.md)).**
  - Kaydırmalı karşılaştır üç ya da dört görünümde kapalıdır, ipucu nedenini söyler. Görünüm › Paneller'in düğmeleri
    “Sağ panel” ve “Alt panel”dir.
  - Asistan'ın kutusu dar panelde sarılan satırları kadar uzar. Taşma listelerinde aç/kapa satırı simgesini gösterir;
    komut açan başlatıcı komutunun simgesini taşır. Boru hattı denetimi altyapı ağı yokken Ağlar…'ı sunar.

- **Python konsolu seçili yorumlayıcıyı ve KentOS paketini baştan denetler (27 Kasım 2026, CBS incelemesinin 20.
  maddesi; [ADR 9336](../adr/9336-python-console-checks-its-environment.md)).**
  - Python sekmesi açılınca seçili Python'a bir kez bakılır; konsolun başı kaynağını (KentOS'un ortamı, kendi
    Python'unuz, KENTOS_PYTHON, geliştirme ortamı) ve durumunu söyler, kentos yoksa “Python ortamını yapılandır”
    düğmesini gösterir.
  - Yeniden başlat başarısızlıktan sonra da açıktır ve o an seçili Python'u alır. Depo ortamı derin sınama
    programlarından da bulunur.

- **Ölçme › Hızlı ölçüm ve ölçü kutusu (27 Kasım 2026, CBS incelemesinin 10. maddesi;
  [ADR 9328](../adr/9328-quick-measure-box.md)).**
  - CBS'nin Ölçme sekmesi Mesafe ölç, Alan hesapla, Açı ölç ve Koordinat oku ile başlar; komutlar Harita › Sorgu'nunkiyle
    aynıdır.
  - Son ölçü, aracı çalıştıkça çizim alanının sol altındaki kutuda durur: parçalar ve toplam, alan ve çevre, açı, Y
    (doğu) ve X (kuzey); birim adıyla, hesap yolu, sistem, Kopyala.

- **Tek ölçek yazımı; Tümünü göster ve Genel bakış veri katmanının kapsamını kaynaktan alır (27 Kasım 2026, CBS
  incelemesinin 7. ve 8. maddeleri; [ADR 9327](../adr/9327-one-scale-and-data-extents.md)).**
  - Durum çubuğu, rozetler ve Ölçek yaz… ölçeği tek biçimde yazar: 1'in altı `N:1`, `1:0` çıkmaz. Ölçek çubuğu mm ve µm
    yazar. Boyu olmayan kutu (tek nokta) ölçeği korur.
  - Veri katmanının kutusu kaynaktan, iş parçacığı dışında okunur; kayıt yeniden okutur. Genel bakış satırların özetini
    çizer, boşken nedenini söyler.

- **Proje kullandığı Kitaplığım sembollerini yanına alır (26 Kasım 2026, sahibin isteği;
  [ADR 9317](../adr/9317-project-keeps-library-symbols-it-uses.md)).**
  - Kusur: Kitaplığım sembolüyle çizilen katman ekranda ve paftada dolu, baskı önizlemesinde, PDF'te ve başka
    bilgisayarda boştu; baskı yolu yalnız sistemin ve projenin kitaplığını tanır.
  - Katman stilinde Kitaplığım'dan seçilen, "Kitaplığıma kaydet" ile kaydedilen ve nesnelere verilen sembol projenin
    kopyasıdır (yeni kimlik, aynı ad; aynı sembole tek kopya).
  - Kayıt, Baskı önizlemesi, Yazdır, Dışa aktar ve pafta yayını, çizimin hâlâ başvurduğu Kitaplığım öğelerini aynı
    kimlikle projeye alır ve bunu söyler. Ön denetim bulunamayan sembolü `symbol_missing` ile söyler.

- **Etiket CBS'nindir; CAD'de sonradan verilen ad da yazı olur (26 Kasım 2026, sahibin isteği;
  [ADR 9316](../adr/9316-labels-are-gis-only.md)).**
  - Kesin kural (CLAUDE.md): etiket yalnız CBS'dedir. CAD'de (Mimari, Harita, Yol) katman menüsünde Etiketler, etiket
    komutları, Nokta etiketleri ve stil dosyaları (Stil yükle/kaydet, SLD, QML, MapLibre) yoktur; stil Katman
    stili'nden seçilir.
  - Adsız noktaya Noktalar'dan ya da Öznitelikler'den sonradan ad verilince Harita'da ve Yol'da adı noktaya bağlı yazı
    olarak da yazılır (`cad.entities.set`'in `nameText`'i, adım “Ad değiştir”).
  - Nokta adları düğmesi CBS'de Nokta etiketleri oldu (`view.pointLabels`, öntanımlı kapalı): her noktayı adıyla
    etiketler, yazıya dokunmaz.
  - Sahibin kararıyla şimdilik kalanlar: ortak işlem araçlarının “etiket” sözcükleri (nesnenin adı anlamında) ve Stil
    yöneticisinin İçe aktar'ı (sembol kitaplığı) her modülde durur.

- **Noktanın adı yazıdır ve noktasını izler (26 Kasım 2026, sahibin isteği;
  [ADR 9314](../adr/9314-point-names-follow-their-points.md)).**
  - Nokta aracı ve Noktalar'ın Satır ekle'si adlı noktanın adını sağ üstüne Metin nesnesi olarak da yazar
    (`cad.point.create`'in `nameText`'i); köşe numaralandırmanın yazıları da noktalarına bağlıdır.
  - Ölçeksiz `labelOf` noktanın adının bağıdır: nokta taşınınca yazı kayar; ad Noktalar'dan, Öznitelikler'den,
    Python'dan ya da MCP'den değişince metni değişir. `.kcad` şema 257.

- **Bütün yazı tipleri `fonts` klasöründe, listeler oradan; yazılar dik (26 Kasım 2026, sahibin isteği;
  [ADR 9313](../adr/9313-fonts-folder-listing-upright-texts.md)).**
  - Yazı tipi dosyaları lisanslarıyla `paket/fonts/{cizim,arayuz,yedek}`'tedir; kullanıcınınkiler `<kullanıcı>/fonts`'ta.
  - Her program açılırken iki klasörü okur (`font_folders::load`). Listeler önce KentOS'un dokuz yüzünü, sonra
    klasördeki aileleri gösterir; proje aileyi adıyla saklar. Aileyi tutmayan bilgisayar Arial'la çizer ve söyler.
  - Kendi yüzü olmayan tek satırlık yazı artık eğik değildir; nokta adları diktir.

- **Desenin kategorisi (Desen menüsünde Proje › kategori) ve kişisel desen kitaplığı (`<kullanıcı>/desenler/
  kisisel.kdesen`; Tarama desenleri › Kişisel kitaplık: kaydet, projeye kopyala, sil); `.kcad`'in adlı uzantısı
  `kentos.hatch-pattern-categories` (1 Aralık 2026, G30-35;
  [ADR 9389](../adr/9389-hatch-pattern-categories-and-personal-library.md)).**

- **SVG ve görüntü karolu desen: kitaplığın SVG çizimi sıra sıra (aralık, kaydırma) ya da görüntüsü kenar kenara;
  stil motorunun desen ve görüntü dolgusuyla çizilir; DXF'e SVG karolar blok yerleştirmesi, görüntü karo sınır olarak
  gider; `.kcad`'in adlı uzantısı `kentos.hatch-tiles` (1 Aralık 2026, G30-35;
  [ADR 9388](../adr/9388-svg-and-raster-tile-hatch-patterns.md)).**

- **Seçimden desen oluştur: çizimde bir kutuya çizilen doğrular ve noktalar kafes hesabıyla PAT ailesi olur
  (`cad.hatchpatterns.edit` `fromObjects`, `geom::tile_pattern`); desen düzenleyicide açılır, Kaydet yazar (1 Aralık
  2026, G30-35; [ADR 9387](../adr/9387-hatch-pattern-from-a-drawn-tile.md)).**

- **Ölçekli blok yerleştirme: Boyut kâğıtta açıkken Ölçekli (L) bloğu çizim ölçeğine bağlar, ölçek değişince
  kâğıttaki boyu korunur; `.kcad`'in adlı uzantısı `kentos.annotative-inserts` (1 Aralık 2026, G30-39;
  [ADR 9385](../adr/9385-annotative-block-inserts.md)).**

- **Taramanın arka planı (`look.background`, `.kcad` `kentos.hatch-backgrounds`, DXF HATCHBACKGROUNDCOLOR) ve Desen'de
  mekânsal plan gösterimlerinin 181 çizgi taraması, rengi ve arka planıyla (1 Aralık 2026, G30-36;
  [ADR 9382](../adr/9382-mpyy-hatches-and-hatch-background.md)).**

- **Blok ekle'de iki noktayla ölçek: Ölçek sorulurken gösterilen iki noktanın uzaklığı ölçek olur (1 Aralık 2026,
  G30-39; [ADR 9380](../adr/9380-block-insert-scale-by-two-points.md)).**

- **Sembol yerleştir: kitaplığın nokta sembolü kendi boyu ve dönüşüyle, sembol, çizim ya da blok olarak; `.kcad`'in
  ikinci adlı uzantısı `kentos.symbol-places` (1 Aralık 2026, G30-38;
  [ADR 9377](../adr/9377-place-a-library-symbol.md)).**

- **Blok ekle'de Boyut: gerçek boy / kâğıtta; ön boşluk yalnız Mimari'de (1 Aralık 2026, G30-39 kısmen;
  [ADR 9375](../adr/9375-block-insert-paper-size-and-clearance-in-architecture.md)).**

- **Klasörü olmayan blok kitaplığı söylenir ve listeden çıkarılır (1 Aralık 2026, G30-40;
  [ADR 9374](../adr/9374-missing-block-library-folders.md)).**

- **Tarama deseni tasarlayıcısı (1 Aralık 2026, G30-35 kısmen; [ADR 9373](../adr/9373-hatch-pattern-designer.md)).**
  - Yeni desen…, Düzenle…, Kopyala ve düzenle…: aileler satır satır, canlı önizleme; `cad.hatchpatterns.edit add/remove`.
  - Kalan: seçimden desen, SVG ve raster karo türleri, kişisel kitaplık.

- **Desen menüsü gruplu; Kullanıcı tanımlı aralık çizimde; Renk; desen penceresi kitaplığı sayar ve kopyalar (1 Aralık
  2026, G30-36 kısmen, G30-37; [ADR 9372](../adr/9372-hatch-pattern-groups-user-defined-lines-and-the-patterns-window.md)).**
  - Kullanıcı tanımlı: Çizgili/Çapraz `basis: world`, Ölçek = Aralık × 1000 / 3; Renk (N) taramanın kendi rengi.
  - Kalan: MPYY gösterimlerinin taramaları ve Arka plan rengi.

- **Kapalı çoklu çizginin içine tarama (1 Aralık 2026, G30-34; [ADR 9371](../adr/9371-hatch-inside-a-closed-polyline.md)).**
  - `Store::enclosing` çoklu çizgiyi alanın kuralıyla (`areas_of_entity`) tanır: kapalı ve ucu başına dönen; içinden
    geçen çizgi sayılmaz. İletiler “kapalı alan, kapalı çoklu çizgi, daire ya da kapalı eğri”.

- **Bölünmüş görünümün başlıkları aynı ve adlı; Genel bakış ve Büyüteç taşınır, kalır, yoldan çekilir (1 Aralık 2026,
  G30-31/32; [ADR 9370](../adr/9370-split-view-headers-and-movable-overview-and-magnifier.md)).**
  - Her görünümde gösterilen ve ölçek, “Tema: …”, bağ; tek seçenek düz yazı, her liste ipuçlu.
  - Kartlar adlarının satırından sürüklenir (`overviewX/Y`, `magnifierX/Y`); Büyüteç resmine gelen imleçten kaçar, Genel
    bakış yanında çalışılırken solar.

- **Kalınlık listeleri DXF'in 24 değeri ve Diğer…; projenin kalem kalınlıkları; ekrandaki kalınlık çarpanı (1 Aralık
  2026, G30-27; [ADR 9369](../adr/9369-line-weight-lists-own-weights-pens-and-screen-factor.md)).**
  - Ortak `kentos_contracts::line_weights`: DXF'in 24 değeri, ISO 128 dizisi, en yakın DXF değeri, kalemler. Listeler
    (Öznitelikler, şerit, katman, ölçü, stil) `ribbon_panels::weights`'ten; Diğer… (`weight_ask`) DXF notuyla.
  - `settings.pens` ve `cad.settings.set`'in `pens`'i: kalınlığı değişen kalem nesneleri ve katmanları götürür (tek
    adım “Kalem kalınlıkları”); .kcad'in ilk adlı uzantısı `kentos.pens`. `graphics.lineWeightScale` ekranda çarpar.

- **Çizgi kalınlığının boyu; şeritte grubun adı yalnız başlık, seyrek araçlar Diğer ⌄'de (30 Kasım 2026, G30-26,
  G30-28/29/30; [ADR 9367](../adr/9367-line-weight-size-paper-true-or-screen.md),
  [ADR 9368](../adr/9368-ribbon-more-button-view-settings-and-same-choices.md)).**
  - `graphics.lineWeightSize`: Kâğıt kalınlığı (uzakta 1/1,5/2,5 px kademeleri), Gerçek boy, Ekranda sabit; pafta
    hep kâğıt genişliği. Görünüş'te Çizgi kalınlığı ▾, Yazıların boyu'nun dört değeri ayarlarla aynı adla.
  - Görünüş'ün ayar düğmesi Çizim motoru'na açılır (`view.engineSettings`); Tam ekran Paneller'de görünür.

- **Çoklu çizginin Kapat/Geri/Bitir'i önde; kapalı şeklin alanı söylenir; macOS kısayolları ⌘/⌥ (30 Kasım 2026,
  G30-21…25, G30-33; [ADR 9366](../adr/9366-polyline-options-areas-said-tags-mac-keys-and-colour-words.md)).**
  - Kapalı çoklu çizgi çevre ve alanı söyler, sonraki ilk adımda “son alan”; sıfır uzunlukta etiket yok.
  - Başlangıç, Menülerde ara, şerit daraltma, ayarlar ve hızlı erişim ipuçları `keys::shown`; tema rengi adıyla.

- **CAD ekseni ayarlarda; Yay ve Elips açısı proje biriminde; ölçekte nokta yok (30 Kasım 2026, G30-18/19/20;
  [ADR 9365](../adr/9365-cad-axes-in-settings-arc-angles-in-the-project-unit-and-scales-without-points.md)).**
  - Birim ve ölçek'in açı açıklaması, önizlemesi ve bandı projenin `Format`'ından: CAD'de X,Y (X doğu), açı doğudan
    saat yönünün tersine.
  - Yay ve Elips yazılan açıyı proje biriminden okur, birimi söyler. Ölçekler `1:1000`, `1:25 000`
    (`kentos_num::text::scale_number`).

- **Nokta, Nokta katmanına; Mac'te ⌫ siler; Yay ve Elips'in yöntemi görünür (30 Kasım 2026, G30-15/16/17;
  [ADR 9364](../adr/9364-map-point-layer-mac-backspace-and-named-methods.md)).**
  - Standart Nokta katmanı varsa Nokta oraya yazar, satırda Katman (T); T etkin katmana geçer, oturum boyunca kalır.
  - macOS'ta ⌫ seçimi siler (seçim varken, komut sürmezken). Yöntemli bölünmüş düğmenin yüzü “Yay · B-M-A” der,
    listede işaretli; Yay'ın ilk istemi yöntemin adıyla başlar.

- **Ölçeklerin özeti ve `cad.crs.factors` (6 Kasım 2026; MAP-02, [ADR 1231](../../docs/adr/1231-scale-summary-and-crs-factors.md)).**
  Durum çubuğunun ölçek menüsünde (CAD ve CBS) alt menü: çizim ölçeği, ekran, projeksiyon/yükseklik/birleşik çarpan;
  yerel projede yok. Python/MCP için salt okunur `cad.crs.factors`.

- **Paralel kaydırmada ortak sınır (7 Kasım 2026; MAP-06, [ADR 1960](../../docs/adr/1960-parallel-shift-shared-boundary.md)).**
  `cad.shapes.edit` › `edgeShift` + `topology`: komşu parsel ve çizgi uçları aynı adımda kayar, toplam alan korunur,
  `neighbours` boyları söyler; kilitli komşu `neighbour_locked` / `shared_boundary_locked`; çekirdek kuralı: kabarıklığı
  değişen kenar düzenleme sonrası uçlarıyla adlandırılır (yaylı ortak kenar).

- **Dışa aktarma kaybı denetimi (7 Kasım 2026; MAP-17, [ADR 1660](../../docs/adr/1660-exchange-round-trip-check.md)).**
  `file.exchange.check` (headless): KentOS yazıcısı + okuyucusuyla gidiş-dönüş; `numeric` ve `losses` ayrı; ret
  `exchange_unreadable`; GeoParquet'in yay merkezi ilk noktaya göreli.

- **Destek matrisi (7 Kasım 2026; MAP-17, [ADR 1880](../../docs/adr/1880-exchange-support-matrix.md)).**
  `file.exchange.matrix`: açık çizimin altı biçimle gidiş-dönüşü, on özellik satırı (korunur, yaklaşık, dönüşür,
  eklenir, kaybolur); her sütun file.exchange.check'in cevabı; pencerede Tüm biçimler.

- **Noktanın görünüşü ve düzenlenişi (6 Kasım 2026, sahibinin isteği; [ADR 1540](../../docs/adr/1540-point-display-and-editing.md)).**
  Simgesiz katmanın noktası dolu nokta; Giriş'te büyük Nokta; Görünüm'de Nokta adları/kodları (`graphics.pointNames`,
  `graphics.pointCodes`); listede seçili satırın Ad/Kod'u tek tıkla; Çift noktaları ayıkla › Ayıklananlar: Katmana taşı;
  üstteki kutu “Menülerde ara”.

- **İçe aktarmada birim bir kez (8 Kasım 2026; MAP-02, [ADR 2100](../../docs/adr/2100-import-unit-once-heights-and-raised-blocks.md)).**
  DXF/DWG okuyucusu birimi bir kez uygular (ezdxf'le beş birimde sınandı). Kotlu bloğun yükseltilmiş ya da Z'de
  ölçeklenmiş yerleştirmesi patlatılır, kotları dosyadaki yerinde; düz sembolün Z'si notla söylenir. CAD + CBS.

- **Dışa aktarma denetiminde bloklar, tablolar ve ilişkiler (8 Kasım 2026; MAP-17, [ADR 2380](../../docs/adr/2380-exchange-blocks-tables-relations.md)).**
  `file.exchange.check` blok tanımı ve ilişki olmadan kurulan kopyaya okur; blockChanged, tableChanged, relationLost;
  matriste Bloklar, Tablolar, İlişkiler. DXF tabloyu KentOS XDATA'sıyla taşır, başka program çizgi ve yazı görür.

- **Teslim paketinde devir dosyaları (8 Kasım 2026; MAP-17, [ADR 2780](../../docs/adr/2780-delivery-package-open-files.md)).**
  `file.package`'ın `exchange`'i: paketin nesneleri açık biçimlerde `devir/`'e, her dosya teslim edildiği hâliyle geri
  okunur; matris ve denetimler cevapta ve `paket.json`'da, Türkçesi `devir/devir-raporu.csv`'de (sözler
  `kentos_commands::exchange_words`'te ortak); Paketle'de Devir dosyaları. CAD + CBS.

- **Paralel kaydır önizlemesinde birlikte kayan komşu köşeler (9 Kasım 2026; MAP-07, [ADR 3000](../../docs/adr/3000-shift-preview-marks-carried-vertices.md)).**
  Topolojik düzenleme açıkken yer değiştirecek her komşu köşe gideceği yerde halkalı, etiket sayısını söyler. Komut
  değişmedi. CAD + CBS'nin tipli katman düzenlemesi.

- **Paketin ızgaraları (9 Kasım 2026; MAP-17, [ADR 3180](../../docs/adr/3180-delivery-package-grids.md)).**
  Paketle projenin adladığı NTv2, geoit ve hız ızgaralarını cihazın kütüphanesinden `izgaralar/<SHA-256>` olarak taşır
  (dosya türü `grid`); bulunmayanı ayarın yeriyle söyler. CAD + CBS.

- **Tanımlı özniteliğin boşluklu etiketinin geri adı (10 Kasım 2026; MAP-17, [ADR 4800](../../docs/adr/4800-dxf-defined-attribute-name-back.md)).**
  Etiketi adından başka yazılan ATTDEF'in KentOS verisinde `tagname`; geri okumada tanım ve eklemelerin değerleri adı alır,
  dosya kazanır (büyük harfli etiket uyar, değişen etiket ad olur ve söylenir). İstem ad kaynağı değil. CAD + CBS.

- **Köşe sil'de aynı dairenin iki yayı tek yay (11 Kasım 2026; MAP-07, [ADR 5000](../../docs/adr/5000-vertex-delete-joins-arcs-of-one-circle.md)).**
  `cad.entities.vertex`'in `joinArcs`'ı (uzunluk toleransı, yalnız Köşeyi sil): aynı yöne dönen, merkez ve yarıçapı
  tolerans içinde iki yay süpürmeleri toplanarak tek yay olur; olmazsa kenar düz, `arcs_not_joined` uyarısı. Aynı yayları
  paylaşan komşu Topolojik düzenlemeyle tek yayı alır (`Change::Join`). Masaüstünde tutamaç menüsü, Köşe ekle/sil aracı
  ve Köşe tablosunun Sil'i (silinen dizinin yayları) Topolojik temizlik'in toleransını verir. Köşe tablosu açıkken nesnenin her kenarında köşelerin gidiş yönüne ok (yalnız
  görünüm, §7). CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi.

- **Boşluklu öznitelik adının ATTRIB etiketi (10 Kasım 2026; MAP-17, [ADR 4380](../../docs/adr/4380-dxf-attribute-tag-for-a-name-with-a-space.md)).**
  Tanımı olmayan öznitelik “_” etiketli görünmez ATTRIB, adı KentOS verisinde (`tagname`); geri okumada dosya kazanır.
  CAD + CBS.

- **DXF'te tanımı olmayan öznitelikler (9 Kasım 2026; MAP-17, [ADR 3980](../../docs/adr/3980-dxf-attributes-without-definition.md)).**
  Blok ekinin tanımı olmayan öznitelikleri görünmez ATTRIB (`70 = 1`) olarak yazılır; adı etiket olamayan ya da çok
  satırlı olan KentOS verisinde kalır, söylenir. CAD + CBS.

- **Paketten açılan projede ızgaralar bulunur (9 Kasım 2026; MAP-17, [ADR 3580](../../docs/adr/3580-package-grids-found-on-opening.md)).**
  Açılışta adlanan ızgara çekirdekte, kitaplıkta, yoksa yanındaki `izgaralar/`'da (SHA-256 denetimiyle) aranır ve
  çekirdeğe okunur; kitaplık yazılmaz. CAD + CBS.

- **Paralel kaydır'da referans ve Bu uzaklığı koru (8 Kasım 2026; MAP-06, [ADR 2580](../../docs/adr/2580-parallel-shift-reference-and-kept-distance.md)).**
  `edgeShift`'in `reference`'ı kenarı başka bir düz kenara uzaklıkla getirir; `keep` uzaklığı harita bağı yazar (sınır
  kenarı `boundary`, mimari bağların çözümüyle izler; dönen referans, kilitli komşu, çelişki hiçbir şey yazmaz). `.kcad`
  şema 208. Araçta Referans (R), Koru (K). CAD (Harita + Yol) ve CBS'nin tipli katman düzenlemesi.

- **Ortak kenarın ortasındaki köşeler (8 Kasım 2026; MAP-07, [ADR 2600](../../docs/adr/2600-shared-edge-junctions-and-inner-vertices.md)).**
  Paralel kaydır'ın Topolojik düzenlemesi kenarın içindeki komşu köşeleri (üçlü birleşim, ara köşe, delik, çizgi ucu)
  kenarla taşır (`carried`); kısalan kenarın dışına düşen ve yayın ortasındaki köşe açıklamayla reddedilir.
