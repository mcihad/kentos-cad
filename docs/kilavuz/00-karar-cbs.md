# KentOS CAD kılavuzu — §0 Güncel karar özeti: CBS

> §0'ın bir alanı ([dizin](00-guncel-karar-ozeti.md)). CBS modülünün ve ortak CBS çekirdeğinin kararları: veri katmanları, tablolar, formlar, stiller ve etiketler, analiz ve işlem araçları. Yeni karar bu dosyanın başına yazılır; en yenisi üsttedir.

- **Dışa aktarımda hedef varsa “var” Z sorusundan önce söylenir; katman dönüşümünün önizlemesi Z'ler geoitle
  çevrilince o yolun durumunu verir ve geoit ızgarasını anar (7 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md)
  karar 44, plan/geometri.md GM-52).**

- **PostGIS sürücüsü tipsiz sütunun eski boyut kısıtını (`st_ndims(geom) = 2`) okur: böyle sütun Z almaz (7 Aralık
  2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 43, plan/geometri.md GM-55).**

- **GeoPackage sürücüsü satırın Z'sini ve M'sini sütunun bayrağına göre denetler; uymayanı nedeniyle reddeder (7 Aralık
  2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 42, plan/geometri.md GM-39).**

- **Var olan GeoPackage ya da PostGIS tablosuna ekleme satırları tablonun geometri sütunuyla yazar: türü, M'si,
  sistemi (satırlar çevrilir) ve adı onundur. Uymayan nesne nedeniyle sayılır, tutulmayan seçim reddedilir
  (`geometry_mismatch`). Çok parçalı geometri tek parçalı sütuna yazılmaz (7 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md) karar 41, [ADR 9106](../adr/9106-layer-export.md) §4, plan/geometri.md GM-38).**

- **PostGIS sürücüsünün açık işlemi panikte ya da erken dönüşte sürücünün çalışma ortamında geri alınır; süreç
  çökmez (7 Aralık 2026; [ADR 9400](../adr/9400-maintenance-plan.md), plan/bakim.md BK-93).**

- **WKB ve GeoPackage geometrisinin okuyucusu geometriden sonra kalan baytı nedeniyle reddeder (7 Aralık 2026;
  [ADR 9400](../adr/9400-maintenance-plan.md), plan/bakim.md BK-94).**

- **Doğrusal referansta Z: Olayları rotada göster'in nokta ve çizgi olayı rotanın oradaki Z'sini alır, taşınan olay
  da; düşey kenar komşu kenarın yönündedir (NaN yok); Rota oluştur düzlemde uzunluğu olmayan parçayı nedeniyle almaz
  (7 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 40, plan/geometri.md GM-50).**

- **Düşey kenar (aynı yerde iki kotta iki köşe) yinelenen köşe değildir: Geçerliliği denetle onu sorun saymaz, Onar
  iki Z'sini de tutar; yeniden kurulan alana halkanın yönüne göre geri konur (7 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md) karar 39, plan/geometri.md GM-46).**

- **M de Z gibi: veri katmanının kaydı M'yi uydurmaz ve düşürmez, uymayan nesneyi nedeniyle reddeder; yay kirişi bir
  ucu ölçüsüz yayın ara noktalarına değer vermez. `m` verilmeyen GeoPackage ve PostGIS dışa aktarımı, çizim
  katmanının bütün nesneleri ölçülüyse M'yi yazar (7 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 38,
  plan/geometri.md GM-37).**

- **Geometri motorunda XYZ: katmanın Z'si çizime çevrilirken ayrı `zs`'e bölünmez. Yeni nesnenin boyutu katmanın
  boyutudur (GeoPackage z bayrağı, PostGIS türü). Sunucu izdüşümü XYZ nesnede `geometry(…Z)` yazar. M ayrı kalır.
  Uygulama bekliyor (2 Aralık 2026; [ADR 9407](../adr/9407-xyz-geometry.md), plan/geometri.md GM-30, GM-31).**

- **Form önizlemesi seçili kaynak satırıyla; sütun ekleme hedefi ve zamanıyla (30 Kasım 2026, G30-11/12;
  [ADR 9363](../adr/9363-form-preview-of-a-source-row-and-the-column-asked-with-its-source.md)).**
  - Önizleme kaynağı Boş kayıt · Seçili kayıt, Kayıt seç…; seçili veri satırı kaynaktaki değerleriyle önizlenir.
    Örnek kayıtla dene yalnız gerçek kayıtla işaretlenir.
  - Veri kaynağına sütun ekle… onayı kaynağı, tabloyu, türü ve zamanı söyler; sonuç “Sütun kaynakta oluşturuldu · Form
    alanı taslakta”.

- **SVG düzenleyicisi: hedef görünür, görsel seçici, Türkçe XML hatası, saklanan kaynak taslağı (30 Kasım 2026,
  G30-08/09/10/13/14; [ADR 9362](../adr/9362-svg-editor-targets-picker-errors-and-kept-source.md)).**
  - Alt çubukta hedef rozeti, SVG dosyasına aktar…, Kitaplığa kopya…, Kitaplığa kaydet. Ortak küçük resimli seçici
    (Bu proje, Kitaplığım, Sistem) düzenleyicide ve tasarımcının Kitaplıktan seç…'inde.
  - XML hatası Türkçe ve Hataya git ile; düzelince kalkar. × ile kapanan uygulanmamış metin saklanır. Aç yeni çizim,
    Çizime SVG ekle ayrı.

- **Katman stilinde kaynak sayıları her açılışta; taslak ile harita ayrı adlarla (30 Kasım 2026, G30-06/07;
  [ADR 9361](../adr/9361-style-counts-from-the-source-and-the-draft-named-apart-from-the-map.md)).**
  - Pencere hangi yoldan açılırsa veri katmanının sayıları kaynaktan okunur; sayılmamış hücre `…`, `?`, `—` yazar,
    sıfır değil; Sayıları yenile sınıflara dokunmaz.
  - Sembol penceresinde Sembolü kullan (taslak), Katman stilinde Haritaya uygula; Haritaya bak pencereyi çubuğa
    indirir. Kapanış sorusunda Düzenlemeye dön.

- **Hizmet alanının çıktısı tek seçim (30 Kasım 2026, G30-05; [ADR 9360](../adr/9360-service-area-outputs-one-choice.md)).**
  Panelde Çıktı: Yaklaşık alan, Ulaşılan yollar, İkisi; satırda Ç sıradakine geçer. Yalnız yollarda Kenar payı sunulmaz.

- **Veri karşılaştır kaynak kaydını bulur, farksızlığı söyler (30 Kasım 2026, G30-03/04;
  [ADR 9359](../adr/9359-data-compare-finds-source-records-and-says-no-difference.md)).**
  - Satır iki tarafın kaynak kaydını (veri katmanı, anahtar) taşır: basınca kayıt tabloda seçilir ve haritada
    çerçevelenir; ayrıntı alanları eski ve yeni değeriyle yan yana verir; Haritada göster, Tabloda aç.
  - Fark yokken Farkları çizime yaz kapalı ve nedeni yazar; liste “Fark bulunmadı · N kayıt aynı” ve Tüm kayıtları
    göster; karşılaştırılmadı ve karşılaştırılamadı ayrı söylenir.

- **İşlem sonucunun GeoPackage hedefi: çakışma dosyada mı tabloda mı (30 Kasım 2026, G30-01/02;
  [ADR 9358](../adr/9358-processing-sink-clash-at-file-or-table-and-the-written-line.md)).**
  - Yoldaki dosya ve tabloları Çalıştır'dan önce okunur; not çakışmayı dosyada ya da tabloda söyler, çıkışı düğmeyle
    sunar (Bu dosyaya tablo ekle, Başka dosya seç…, “X” tablosunu değiştir). Kipler Yeni dosya, Dosyaya tablo ekle,
    Tabloyu değiştir. Ret üzerine yazmaya yönlendirmez.
  - Yazan çalıştırmadan sonra alt çubukta “Katman olarak ekle: <tablo>”, form başa döner; kart dosyanın öbür
    tablolarını söyler.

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

- **Formların dağıtımı sunucuda: kitle ve dört göz (30 Kasım 2026, FORM-ACL-04, FORM-DEC-12;
  [ADR 0884](../adr/0884-form-deployment-audience-and-four-eyes.md)).**
  - `project.forms.deploy` (`forms.publish`): formu kullanan Veri girişleri ve dört göz. Kitle dışındakine form geri
    çekilmiş sayılır; dört göz açıkken gönderilmiş kaydın kararını gönderen veremez (denetim satırındaki adımdan).
    Masaüstünde Paylaş › Formlar.

- **Saha fotoğrafı bulutta saklanır, kayıt ona başvurur (30 Kasım 2026, FORM-WORK-07;
  [ADR 0883](../adr/0883-field-photos-kept-by-the-cloud.md)).**
  - Fotoğraf projenin eki (sunucunun deposu), kayıt `asset: "cloud:<kimlik>"`; Veri girişi fotoğraf yükler ve kendi
    kapsamındakileri açar. `.kcad` ve sözleşme değişmez. Masaüstü bulut projesinde fotoğrafı yükler, sunucudan okur.

- **Denetim satırı formu, sürümünü ve adımı söyler (30 Kasım 2026, FORM-ACL-17;
  [ADR 0769](../adr/0769-audit-row-names-the-form-and-the-step.md)).**
  - `forms` ve `steps` anahtarları; kaydın değeri ve gerekçe girmez.

- **İlişkinin silme kuralı sunucuda da uygulanır (30 Kasım 2026, FORM-REL-05;
  [ADR 0768](../adr/0768-relation-delete-rules-on-the-server.md)).**
  - Üst kaydı silen komut, silinen kaydı tutan alt kayıt bırakamaz: `restrict` ret, `cascade`/`unlink` aynı komutta
    takip. Bağ kuralı tek yerde (`kentos_forms::relation_links`), belge de onu kullanır.

- **İş akışının adımı sunucuda yargılanır (30 Kasım 2026, FORM-WORK-03;
  [ADR 0767](../adr/0767-workflow-steps-judged-on-the-server.md)).**
  - Durum yalnız adımla değişir; Veri girişi ilk ya da taslak durumdan gönderir, kararı merkez verir; kilitli kayıtta
    yalnız gerekçe. İş akışının alanları formun gösterdikleri sayılır.

- **Veri girişi formuyla kayıt açar ve ek ekler (30 Kasım 2026, FORM-ACL-05;
  [ADR 0766](../adr/0766-entry-makes-records-through-its-form.md)).**
  - Formun yazdığı katmana, gösterdiği alanlarla, kapsamı içinde ve formdan geçen kayıt; ek yalnız ek öğesinin aldığı
    türden; silme ve şekil değiştirme yok. ADR 0411 §2'nin "nesne oluşturmaz" kuralını değiştirir. Sahadan yeni
    fotoğraf yükleme ayrı dilim (projenin ekine başvuran kaynak).

- **Veri girişi kaydın eklerini formunun ek öğesiyle okur (30 Kasım 2026, CBS-38;
  [ADR 0743](../adr/0743-agent-reads-and-writes-no-hidden-field.md) §8).**
  - Ek öğesi yoksa ek yok; `photo` yalnız fotoğraf, `document` belge ve adres. Okuduğu gibi yazınca okumadığı ekler
    korunur; projenin ek listesi Veri girişine kapalı. Kaynakta veritabanı rolü esas; onay akışı portal dışında yok.

- **Saklı kopya kesilerek verilir, kesik tabandan kayıt yok (30 Kasım 2026, CBS-38;
  [ADR 0743](../adr/0743-agent-reads-and-writes-no-hidden-field.md) §7).**
  - Dosya revizyonu ve kontrol noktası form tasarlamayana kesik (`x-kentos-cut`); masaüstü salt okunur açar, sunucu
    kesik tabandan kaydı reddeder. Çoğaltma, geri yükleme, dönüştürme yine yalnız form tasarlayana.

- **Sunucunun kesilmiş kopyası ve önizlemesi yazıdaki gizli değeri de saklar (30 Kasım 2026, CBS-38;
  [ADR 0743](../adr/0743-agent-reads-and-writes-no-hidden-field.md) §6).**
  - Form tasarlamayana verilen `.kcad`, dışa aktarma işi ve önizleme resmi (dosya projesinde revizyonun kendi
    formlarıyla da) aynı kesimden; kesik resim ayrı saklanır. Saklı kopyanın kesilerek verilmesi sahibin kararında.

- **Veri girişinin kapsamında sayı ve tarih koşulu da veritabanında (30 Kasım 2026, CBS-38;
  [ADR 0649](../adr/0649-form-scope-in-sql-and-pooled-connections.md) §4).**
  - Düz sayı metni `float8` olarak, ISO tarih metni bayt bayt karşılaştırılır; başka her dolu metin SQL'de tutulur ve
    uygulamada yargılanır (kapsayan kural).

- **Ajandan gizli alanın değeri yazıda ve çizelgede de saklı (30 Kasım 2026, CBS-38;
  [ADR 0743](../adr/0743-agent-reads-and-writes-no-hidden-field.md) §5).**
  - Yazının metninde ve tablonun hücrelerinde gizli değer, bütün sözcük olarak geçtiği yerde `‹gizli›` olur: ajanın
    cevabında da yazdırdığı dosyada da. Kural tek işlev (`kentos_domain::hide_words`).

- **Python ve MCP'nin veri kaydı da işlem kaydıyla (30 Kasım 2026, VY-25;
  [ADR 9126](../adr/9126-write-receipts-and-uncertain-commits.md) §5).**
  - `cad.layers.session`'ın `save`'i işlem kaydıyla yazar. Yanıtı kaybolan yazımı çizim tutar (`write_uncertain`),
    bir sonraki kayıt önce işlem kaydına sorar: yazılmışsa ikinci kez yazmaz (`write_found`).
  - İşlem kaydı tutmayan kaynakta yeniden göndermek `force: true`'dur. Sonucu bilinmeyen yazımın kaydı ortaktır
    (`UncertainWrite`); masaüstü de onu kullanır.

- **Yeni CBS projesi her istemcide boş; taşınan bağlı katmanın bağı kalkar (30 Kasım 2026, AY-05;
  [ADR 9302](../adr/9302-cbs-new-project-simple.md) §4, [ADR 9196](../adr/9196-storage-by-project-kind.md) §7).**
  - Boş başlangıç (yalnız Açıklama) ortak taslaktadır: masaüstü, Python'un `Document.new`'i ve MCP'nin `drawing.new`'i
    aynı projeyi açar. GeoPackage'ın proje olarak açılması da Açıklama'yla başlar; Taslak çizim katmanı yoktur.
  - Çizen betik ve sınama önce katman ekler (`cad.layers.edit` `add`) ya da veri katmanına yazar.
  - `cad.layers.migrate` bağlı katmanın dosya tablosuyla bağını aynı geri alma adımında kaldırır ve
    `bound_link_dropped` ile söyler; geri al katmanı, nesneleri ve bağı birlikte getirir (`Op::SourceLinks`).

- **Etiketler ve Katman stili pencereleri (27 Kasım 2026, T22–T27;
  [ADR 9357](../adr/9357-labels-and-layer-style-windows-second-round.md)).**
  - Kurallı sınıf listesi esner, araçları, Ad ve Koşul altta sabit. Etiketler'in son düğmesi “Tamam”; Uygula tek
    bildirim, Uygula'dan sonra Tamam sessiz.
  - Değerlerden sınıfla değer listeli kodu etiketiyle adlandırır; alanın boş kayıtları “Değer yok” sınıfında çizilir.
  - Etiket araçları yalnız veri katmanı etiketleri varken baştan söyler (Yerleşim ayarlarını aç). Yeni nokta etiketi
    Çevresinde, önizleme sembolle; Katman stili katmanın yolunu ve kaynağını gösterir.

- **Formun Uygula'sı, varsayılan formla düzenleme, veri katmanına yakınlaştırma, tablo süzgeci, Katman özelliklerinin
  eylemleri (27 Kasım 2026, T7 takip, T16–T21;
  [ADR 9356](../adr/9356-form-apply-default-form-editing-zoom-filter-layer-properties.md)).**
  - Veri katmanı formunun düğmesi “Uygula”; yanında “Değişiklik katmanda bekler …”. Adlar: Uygula (form), Projeyi
    kaydet, Kaynağa yaz.
  - Formu olmayan katmanın kaydı düzenlerken de varsayılan formla açılır, `cad.entities.set` ile yazılır; projeye form
    eklenmez.
  - Katmana yakınlaştır veri katmanında hep açık; kapsam okunuyorsa bekler, yoksa nedenini söyler.
  - Tablo çubuğu tek akan satır, sarılır; sorulan İfade süzgeci altta × ile.
  - Katman özellikleri: bölüm eylemi (Yolu kopyala, Stil ayarlarını aç, Alanları aç, Formları aç), tema rengi adıyla,
    ↑ ↓ / Tab / Enter / Esc.

- **Ağ sonuçlarının birimleri; Tablo etkin katmanı açar; Hizmet alanı ayarları panelde (27 Kasım 2026, T33–T35;
  [ADR 9355](../adr/9355-network-results-units-table-follows-active-service-area-settings.md)).**
  - Bir dakikanın altındaki süre saniyeyle (“Süre 2.16 sn”); sonuç sütunları birimli (“Uzunluk (m)”, “Süre (sn)”,
    “Aralık (dk)”), kural ortak sözleşmede (`NetworkDef::cost_column`), İşlemler'in ağ araçlarında da.
  - Şeritteki Tablo etkin katmanı açar; Katman ▾ ile sabitlenen tabloda “Sabit” ve Etkin katmana geç. Göster katman
    başına.
  - Hizmet alanının Aralıklar, Kenar payı, Yaklaşık alan ve Ulaşılan yollar ayarları panelde düzenlenir.

- **İşlem sonucunun dosya ve veritabanı hedefi; işlem geçmişi (27 Kasım 2026, T30, T31;
  [ADR 9354](../adr/9354-processing-sink-target-words-and-history.md)).**
  - Sonucun yeri Çıktı'dan önce; dosyada ve veritabanında çıktı “Tablo adı”dır. Çakışma pencerenin dilinde (“Bu
    GeoPackage zaten var … Varsa üzerine yaz'ı açın”); yazılınca Katman olarak ekle ve Dosya konumunu aç.
  - Dosyaya yazan ve reddedilen çalıştırmalar da hedefleriyle geçmişte; geri alınan “Geri alındı”, Yeniden aç hedefi
    geri getirir, eksilen girdiyi söyler.

- **Analiz araçları veri katmanlarının satırlarını okur (27 Kasım 2026, T28, T29, T32, T36;
  [ADR 9353](../adr/9353-analysis-tools-read-data-layer-rows.md)).**
  - İşlem araçları (Tampon …) girdiyi satırlı kopyadan okur, sonucu çizime yazar; oturumun bekleyen satırları katman ve
    anahtarla birleşir. Girdisini yerinde değiştiren araç satırları almaz, nedenini söyler.
  - Ağlar veri katmanında satırlardan kurulur. Veri karşılaştır her iki tarafın satırlarını okur, açık sekmeleri sunar,
    boş sonucu uyarıyla söyler.

- **Okumak için açılan formda Düzenle alt çubuğun solunda (27 Kasım 2026, sahibin sözü;
  [ADR 9352](../adr/9352-form-edit-button-in-the-footer.md)).** Sağda yalnız Vazgeç; yazılamayan kayıtta kapalı
  kaydetme düğmesi gösterilmez.

- **Ölçme araçları: ölçü kutusu ölçerken canlı, araç bitince kalır; ölçerken veri katmanlarına yakalama (27 Kasım 2026,
  sahibin sözü; [ADR 9351](../adr/9351-measure-box-live-snap-and-stays.md)).**
  - Mesafe ölç ve Alan hesapla'da kutu imlecin yakalanmış noktasıyla canlı (“sürüyor”); büyük toplam ve parça tablosu,
    vitrindeki Ölçüm bölmesi gibi. Son ölçü araç bitince de kalır; başka araç ya da × kaldırır.
  - Ölçme araçları çalışırken görünen bütün veri katmanlarının satırları yakalamaya girer (yalnız düzenlenen değil).

- **CBS katman menüsünün sonunda Katman özellikleri (27 Kasım 2026, sahibin sözü;
  [ADR 9350](../adr/9350-layer-properties-summary.md)).**
  - Bilgi amaçlı pencere: solda Genel, Kaynak, Koordinat sistemi, Stil, Alanlar, Formlar; sağda ad–değer özeti.
    Bağlantı, tablo, satır (kaynağın sayımı), sistemler, çizim biçimi, alanlar ve formlar okunur; hiçbir şey yazılmaz.
  - `LayerEntry::Properties` yalnız CBS'de, grup dışındaki türlerde; matris sınaması her hücreyi sınar.

- **Alanlar penceresi liste ve ayarlar oldu (27 Kasım 2026, sahibin sözü;
  [ADR 9349](../adr/9349-alanlar-list-and-settings.md)).**
  - Dokuz sütunlu düzenlenebilir ızgara yerine solda alan listesi (ad, takma ad, tür, işaretler), sağda seçili
    alanın tek formu: Genel, Değerler, Nesne işlemleri, Kaynak, Kullanıldığı yerler. Türün almadığı ayar görünmez.
  - Listenin altında Alan ekle, Yukarı, Aşağı, Sil; seyrek eylemler Diğer ▾'de. Görünüm `layer_fields_view.rs`'de.

- **Tablo yeni alanı hemen okur, etiketle aranır, ifade oluşturucu kaynağın satırlarını okur, tablo katman süzgecini
  izler; Parsel alan denetimi (27 Kasım 2026, T11–T15;
  [ADR 9348](../adr/9348-table-fields-label-search-builder-rows-scope-and-parcel-check.md)).**
  - Alan eklenince açık tablo yeniden okunur, başlıkta takma ad yazar. Ara, listeli alanın etiketini koda çevirir (her
    kanal: `cad.layers.rows`).
  - Oluşturucu veri katmanında satırları kaynaktan okur; değerler “Çınar (M1)”. Tablo öntanımlı olarak süzülmüş
    katmanı gösterir, “Kaynağın tümü” ayrı seçimdir.
  - CBS Veri'nin Standart paneli “Denetim” oldu; “Parsel alan denetimi” orada, İmar denetiminin yanında.

- **Düzenleme hedefi ve oturumlar söylenir; Aç önce dosyayı sorar; kaydedilmemiş sekmeyle kapatma soruyla (27 Kasım
  2026, T9, T10 ve sahibin sözü; [ADR 9347](../adr/9347-edit-target-sessions-file-first-open-and-close-question.md)).**
  - Düzenlemeyi başlat/bitir'in ipucu etkin katmanı, bekleyenini ve açık kalan öbür oturumları söyler. Tablonun çubuğu
    oturumu gösterir; birden çok oturumda “Düzenlenen katmanlar ▾” her katmana tek basışla götürür.
  - Aç önce dosyayı seçtirir, kaydetme sorusu ondan sonradır. Başka sekmede kaydedilmemiş çizim varken pencere
    kapatılınca soru hepsini adlarıyla sayar.

- **Kayıt akışı: Öznitelikler bekleyen değeri gösterir, formu olmayan katmanın varsayılan formu, üç eylemin adı, yeni
  kaydın formu (27 Kasım 2026, T5–T8; [ADR 9346](../adr/9346-record-flow-inspector-default-form-and-write-names.md)).**
  - Öznitelikler düzenlenen satırın bekleyen değerini söyleyerek gösterir; Kaynağa yaz'dan sonra satırı yeniden okur.
  - Formu olmayan katmanın satırı alanlarından kurulan varsayılan formla okunur, projeye form yazılmaz; Düzenle ve
    yeni çizilen kayıt katmana alanlarının formunu verir. Salt okunur pencere “Kayıt formu · … · Salt okunur”dur.
  - Adlar: Uygula (form; önce “Değişikliği hazırla”, ADR 9356), Projeyi kaydet, Kaynağa yaz (`layer.editSave`). Tablonun altı yazılmamış
    kayıtları sayar ve Kaynağa yaz'ı sunar; yeni satırda Öznitelikleri gir vardır.

- **İfadeyle seç bütün kapsamlarda veri katmanlarını okur; seçimin sonucu katman katman saklanır (27 Kasım 2026,
  ikinci turun T3 ve T4 maddeleri; [ADR 9345](../adr/9345-expression-select-over-data-layers-and-results-by-layer.md)).**
  - İfadeyle seç Tümü, Görünen ve Seçili'de veri katmanlarının satırlarını Konuma göre seç'in kopyasında dener.
    Girdinin satırı kapsamdaki katmanları ve koşulun alanı olmayan katmanları söyler.
  - Konuma göre seç ve İfadeyle seç birden çok katmanda bulduğunu katman başına saklar. Formun başındaki kartta katman
    seçilince eşleşmeleri tabloda gösterilir; işlem yeniden çalışmaz.

- **Dosya dışa aktarmaları veri katmanlarının satırlarını yazar; tablonun seçtiği satır Seçilenleri kaydet'e girer
  (27 Kasım 2026, ikinci turun T1 ve T2 maddeleri; [ADR 9344](../adr/9344-file-exports-write-data-layer-rows.md)).**
  - GeoPackage, Shapefile, CSV, FlatGeobuf, GeoParquet, GML, KML ve GPX, çizimin satırlarla birlikte kopyasında
    sayar ve yazar. Aynı adlı katmanların tablo adları (`_2`) yazmadan önce söylenir.
  - Dışa aktarma komutları Python, MCP ve ajan için de satırları kaynaktan okur. Tablonun seçili satırı Seçilenleri
    kaydet'i açar.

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

- **Konuma göre seç veri katmanlarını girdi alır; Denetçi çizim nesnelerini ve kaynak satırlarını ayrı sayar (27 Kasım
  2026, 27 Kasım CBS incelemesinin 11. ve 12. maddeleri;
  [ADR 9340](../adr/9340-data-layers-in-select-by-location-and-the-inspector.md)).**
  - Konuma göre seç'in girdileri veri katmanını kapsayınca satırlar kaynaktan okunup çizimin kopyasına konur. Araç orada
    `cad.processing.run` ile koşar, sonuç katman ve anahtarla tablonun seçimine döner.
  - Seçim yokken Denetçi “Çizimdeki nesne”yi, kaynağın saydığı “Kaynaktaki satır”ı ve katman katman satırları
    gösterir; sayılırken “sayılıyor…” der, hiçbir zaman 0 değil.

- **CBS'de Seçilenleri kaydet kopyanın türünü sorar; seçim GeoPackage'ıyla birlikte CBS projesi olur (27 Kasım 2026,
  27 Kasım CBS incelemesinin 1. maddesi; [ADR 9339](../adr/9339-cbs-selection-copy-with-its-geopackage.md)).**
  - “CBS projesi ve GeoPackage”: seçilenler proje dosyasıyla aynı adlı GeoPackage'a tablo olarak yazılır, kopya
    açılınca doğrudan kaydedilir. “Çizim kopyası” nesneleri proje dosyasında tutar.
  - Aynı adlı tablo için Yeni tablo, Üzerine yaz ve Ekle vardır; `cad.layers.migrate` aynı seçenekleri `existing`
    ile alır (`overwriteFile` reddedilir).

- **GeoJSON dışa aktar ve Paketle veri katmanlarının kaynak satırlarını kapsar (27 Kasım 2026, 27 Kasım CBS
  incelemesinin 2. ve 5. maddeleri; [ADR 9338](../adr/9338-export-and-package-data-layer-rows.md)).**
  - GeoJSON'un Seçili, Görünen katmanlar ve Tümü kapsamları veri katmanlarının satırlarını kaynaktan okuyup sayar;
    Görünen katmanlar süzgeci uygular. Okunurken Dışa aktar bekler, okunamayan kaynak adıyla söylenir.
  - Paketle veri katmanının GeoPackage'ını `veri/` altına kopyalar ya da bağlı bırakır, veritabanı tablosunu GeoPackage
    olarak kopyalar ya da bağlı bırakır. Taşınan paket kendi kopyasını okur. Devir dosyaları kaynak satırlarını taşır;
    kapsamı klasör sorulmadan söylenir. Okunamayan kaynakta paket hiçbir dosya yazmadan reddedilir.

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

- **Zaman ayarları tarih tutan alanı önerir ve UTC'yi söyler; Kot noktası ekle ile Kot oku ayrılır; Mesh sor meshini
  sorar (27 Kasım 2026, CBS incelemesinin 19. maddesi;
  [ADR 9335](../adr/9335-time-field-elevation-read-and-mesh-prerequisite.md)).**
  - Zaman ayarları alanları değerlerinden okunan tarihlerle sıralar, örneğini gösterir, en çok tutanla açılır.
    Zamansız nesnelerin hep göründüğünü ve saatlerin UTC olduğunu söyler; sürgü anın yanına “UTC” yazar.
  - Kot noktası'nın adı Kot noktası ekle'dir; yanında salt okunur Kot oku (`tool.readElevation`) kenetlenen noktanın
    kotunu söyler.
  - Mesh sor sorulan meshi seçtirir; mesh yoksa nedenini ve Mesh ekle…'yi gösterir; yeri Y (doğu), X (kuzey) sorar.

- **Ağ analizleri işlem geçmişine girer, açtıkları katman neyden üretildiğini taşır (27 Kasım 2026, CBS incelemesinin
  18. maddesi; [ADR 9334](../adr/9334-network-analyses-in-processing-history.md)).**
  - En kısa yol, Hizmet alanı ve Şebeke izleme yazınca ya da seçince İşlemler › Geçmiş'e işlem araçlarının kaydıyla
    girer: ağın kimliği, maliyet ve birimi, aralıklar, noktalar, yazılan katman ya da seçilen nesneler.
  - Yeniden aç aracı aynı ayarlarla başlatır, noktaları yeniden oturtur. Açılan katmanlar türetim kaydı taşır; proje
    yeniden açılınca Soy onu “güncel” gösterir.

- **Hizmet alanı yaklaşık alanı ulaşılan yollardan ayırır; Tampon'un Yan'ı çizgisiz girdide kapanır (27 Kasım 2026,
  CBS incelemesinin 17. maddesi; [ADR 9333](../adr/9333-service-area-reach-and-buffer-side.md)).**
  - Hizmet alanının aralıkları, kenar payı ve çizgileri komut satırında öne alındı ve aracın ayarlarında baştan durur.
    Alanlar “Yaklaşık hizmet alanı”na, ulaşılan yollar “Ulaşılan yollar”a yazılır; işlem aracının öntanımlıları da.
  - İşlem parametresi girdinin yalnız bazı nesnelerinde etkili olabilir (`ActsOn`). Çizgisiz girdide Tampon'un Sol ve
    Sağ'ı kapanır; geçmiş “Yan: kullanılmadı (girdide çizgi yok; …)” yazar, karışık girdide kaç çizgiye uygulandığını.

- **Ağ araçları ağı baştan gösterir ve hemen görür (27 Kasım 2026, CBS incelemesinin 16. maddesi;
  [ADR 9332](../adr/9332-network-tools-see-the-network.md)).**
  - En kısa yol, Hizmet alanı ve Şebeke izleme, araç açıkken kaydedilen ağı görür ve ilk adıma döner. Ağ, maliyet ve
    birimi, tolerans ve bağlanma aracın ayarlarında baştan durur.
  - Ağ yokken tek çizgi katmanı varsa “Katmandan ağ oluştur (O)” onu yol ağı yapar.

- **Uygulama kontrolünün ad alanı katmandan, satır noktaya götürür; GNSS ağında eksik istasyon satırıyla (27 Kasım 2026,
  CBS incelemesinin 14. maddesi; [ADR 9331](../adr/9331-asbuilt-names-and-gnss-missing-station.md)).**
  - Ad alanı ölçülen katmanın alanlarından seçilir ve tahmin edilir (`ad`); adı olmayan satır `#kimlik` ile gösterilir,
    CSV aynısını yazar. Satıra basınca harita noktaya gider.
  - Metinle verilen GNSS ağında K/N satırı olmayan baz ucu, satırı ve eklenecek “N;C” ya da “K;C;X;Y;Z” ile söylenir.

- **CBS'de Oturt seçimsiz açılınca etkin katmanla başlar (27 Kasım 2026, CBS incelemesinin 13. maddesi;
  [ADR 9330](../adr/9330-fit-scope-starts-on-a-layer.md)).**
  - Kapsam nesnesi olan kilitsiz etkin katmandır; Tümü yalnız seçilince. Uygula'nın yanında “Uygula: 1 katman, 3
    nesne”; kilitli katman önceden söylenir ve Uygula bekler; veri katmanının satırlarının taşınmadığı söylenir.
  - Dönüştür'ün sonucu “Hedef sistem” ile “Dönüşüm işlemi”ni ayrı satırlarda söyler.

- **Nokta ve GNSS içe almada yeni katman hep yenidir (27 Kasım 2026, CBS incelemesinin 12. maddesi;
  [ADR 9329](../adr/9329-import-new-layer-names.md)).**
  - Önerilen ad hiçbir katmanın değildir (`ad_2`…); var olan ad yolu söylenerek reddedilir, var olana ekleme Hedef
    katman'dan seçilir. GNSS'in rotaları ve izleri öntanımlı olarak kendi katmanına (`ad_iz`) gider.
  - Günlüğe dönüşüm, yükseklik ve alınmayan kayıtlar nedenleriyle yazılır; katman dosyasının kaydını (ADR 9192) tutar.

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

- **Form tasarımının adımları ve ayrı adlar (27 Kasım 2026, CBS incelemesinin 6. maddesi;
  [ADR 9325](../adr/9325-form-design-steps-and-names.md)).**
  - Adlar: Taslağı kaydet ve Formu yayınla (tasarımcı), Kaydı uygula (kayıt penceresi), Katman değişikliklerini
    kaynağa kaydet (düzenleme oturumu; şeritte Kaynağa kaydet). Taslağı kaydet pencereyi açık tutar.
  - Tasarımcının başında adımlar: Alanları yerleştir, Örnek kayıtla dene, Taslağı kaydet, Formu yayınla.
  - Önizleme hangi kaydı gösterdiğini söyler; rol (Düzenleyen, Veri girişi, Okuyan) seçilir, Okuyan'da salt okunurdur.

- **Alanın listesi ve aralığı kaynağa kural olarak (27 Kasım 2026, CBS incelemesinin 4. maddesi, ikinci dilim;
  [ADR 9324](../adr/9324-field-rules-in-the-source.md)).**
  - Sürücü sözleşmesi: `Source::rules`, `Transaction::set_rules`, `Capabilities.set_rules`. GeoPackage'ta şema uzantısı
    (denetlenmez, okunur), PostgreSQL'de `kentos_<sütun>` `CHECK … NOT VALID` ve açıklamasında kural; ortak uygunluk
    paketi ikisinde de geçer.
  - `cad.layers.columns` `rules` (Kuralları kaynağa yaz): listeler (kalkmış kodlar da) ve aralıklar yazılır; kurala
    uymayan eski değerler `outside`'ta satır sayısıyla söylenir. `refresh` ve tablonun eklenmesi kaynağın kuralını okur.
  - Alanlar, seçili alanın kuralının yalnız projede mi kaynakta da mı olduğunu sürücüye uygun sözlerle söyler.

- **Veri tablosunda kodlu alan listesiyle (27 Kasım 2026, CBS incelemesinin 4. maddesi, ilk dilim;
  [ADR 9323](../adr/9323-data-table-typed-cells.md)).**
  - Veri katmanının tablosu listesi ya da evet/hayırı olan alanı çizim tablosunun liste düzenleyicisiyle açar.
    Kullanımdan kalkan kod yalnız onu tutan satıra sunulur; alt tür ve bağımlı değerler daraltır.
  - Reddedilen değer hücrede yazılanla kalır, yanında nedeni görünür.

- **Form alanının seçenek kaynağı adlarıyla (27 Kasım 2026, CBS incelemesinin 3. maddesi;
  [ADR 9322](../adr/9322-form-field-list-source.md)).**
  - Formlar'da seçili alanın “Seçenek kaynağı”: katman alanının listesi (ne olduğu söylenir), alanın türündeki proje
    listeleri (seçilince katman alanı `cad.domains.edit` `link` ile bağlanır), başka katman. Altında listenin özeti.
  - Liste oluştur ve bağla: alanın adıyla yeni liste, Kaydet'te bağlanır. Formlar'dan açılan Değer listeleri tasarımcıya
    aynı taslak, seçim ve kaydırma konumuyla döner. Uyarı satırı yerini tutar, ilk boş hücre işaretlenir.

- **Kaydet bekleyen bütün katmanları tek pencerede taşır; taşınan katman kimliğini korur (27 Kasım 2026, CBS
  incelemesinin 15. maddesi; [ADR 9321](../adr/9321-one-save-moves-every-held-layer.md)).**
  - `cad.layers.migrate` artık yeni katman eklemez: nesneler tabloya geçer ve katmanın kendisi aynı kimlikle tabloyu
    okur. Ağ, ilişki, form ve görünüm başvuruları kopmaz.
  - CBS'de Kaydet, dosyanın tutacağı bütün katmanları tek pencerede listeler: yer bir kez seçilir, tablo adları
    düzenlenir. Var olan ya da paylaşılan ad önce boş bir adla söylenir. Taşı ve kaydet hepsini taşıyıp kaydı sürdürür;
    yeniden denemede taşınanlar yazılmaz.
  - Verinin yeri yokken ilk içe alma yeri bir kez sorar. İşlem ve araç çıktıları işi kesmez; Kaydet'in penceresi onları
    da listeler (ADR 9321'in eki, 27 Kasım 2026).

- **Nokta satırının katmanı baştan bulunur (27 Kasım 2026, CBS incelemesinin 11. maddesi;
  [ADR 9320](../adr/9320-point-row-target-layer.md)).**
  - Noktalar › Satır ekle açılınca satırın katmanı bulunur ve tablonun üstünde, listede gösterilir. CAD'de nokta alan
    çizim katmanı, CBS'de yazılabilir nokta tablosu olur; salt okunur kaynak listelenmez.
  - Uygun katman yoksa Nokta katmanı oluştur, oturum kapalıysa Düzenlemeyi başlat aynı satırdadır. Enter reddedilince
    yazılanlar satırda kalır. CBS'de Nokta katmanı oluştur `ad`, `kod` ve Z'li tablo yapar ve oturumunu açar.
  - Tür uyuşmazlığının ret iletisi CBS'de Karışık önermez, veri katmanını önerir (ortak denetim; her kanal).

- **Kaydın formu okumak için açılır (26 Kasım 2026, CBS incelemesinin 2. maddesi;
  [ADR 9319](../adr/9319-a-records-form-for-reading.md)).**
  - Düzenleme oturumu kapalı yazılabilir katmanda Formla düzenle kaydı kaynağından okur ve formunda okumak için açar;
    satır alınmaz. Formdaki Düzenle oturumu başlatır, aynı satırı alıp düzenlemeye açar.
  - Öznitelik formunu aç (`data.formOpen`, salt okuma): CBS'de Veri › Form, Harita'da Veri taşması, Öznitelikler'in
    Form menüsü. Tablonun Form düğmesi seçili satırın formunu açar.
  - Açık: formu olmayan katmana alanlardan geçici form; harita sağ tık menüsü ve Bilgi sonucu.

- **Veri katmanının tablosu ve alanları birlikte (26 Kasım 2026, CBS incelemesinin 1. maddesi;
  [ADR 9318](../adr/9318-data-layer-columns.md)).**
  - `cad.layers.columns` v1: `add` tabloya boş bırakılabilir sütun ekler (GeoPackage'ta yazılabilir dosya, PostgreSQL'de
    tablonun sahibi; `columns_not_permitted`), tablo yeniden okununca katmanın alanını yazar; `refresh` alanları tablonun
    sütunlarına getirir. Katmanın alanları tek geri alma adımı, sütun tabloda kalır.
  - Formlar › Yeni alan veri katmanında önce sorar (tablo, sütun, tür, boş kalacak satırlar). Alanlar yeni alanı tabloya
    ekler, yeniden adlandırmayı reddeder, Kaynak şemasını yenile düğmesi var.
  - Tabloda olmayan alan okumayı durdurmaz (`cad.layers.rows`'un `missing`'i, tablonun alt satırında uyarı) ve formun
    yayınını engeller (`form_field_not_in_source`).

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

- **Yeni Harita projesinin Nokta katmanı, balastro (26 Kasım 2026, sahibin isteği;
  [ADR 9315](../adr/9315-harita-point-layer-balastro.md)).**
  - Yeni Harita CAD projesi ağacın üstünde “Nokta” katmanıyla başlar; noktaları balastro çizilir.
  - Balastro Genel kütüphanede (`genel.nokta.olcme.balastro`): 0,75 mm, kâğıt rengi dolgulu daire (BÖHHBÜY). Boyutu
    stil ayarlarından değişir.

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

- **İşlem araçları modüllere ayrıldı, Python araçları iyileşti (26 Kasım 2026, sahibin isteği;
  [ADR 9310](../adr/9310-processing-tools-by-module.md)).**
  - Her araç dört modülün her biri için açıkça var ya da yok (`kentos_processing::modules::PLACED`, altı küme). Örnek:
    hidroloji CBS ve Yol'da; kenar yazıları ve köşe numaraları Harita ve Yol'da; ağ analizi yalnız CBS'de.
  - Araç kutusu, komut satırı, Python, MCP, eklenti ve ajan aynı kümeyi okur. Başka modülün aracı listelenmez,
    çalıştırılırsa `tool_not_in_module` ile reddedilir.
  - Python aracının tanımı `modules` ve `category` söyler. Örnek araç `paket/eklentiler/ornek-isleme/`'dir.

- **Form tasarımcısı, harita servisi ve veritabanı bağlantısı pencereleri sadeleşti (25 Kasım 2026, sahibin isteği;
  [ADR 9309](../adr/9309-form-service-and-connection-windows-simplified.md)).**
  - Formlar: tek araç sırası ve “Ekle ▾” (her öğe adı ve açıklamasıyla); formun ayarları sağ bölmede “Form ayarları”;
    alanın özellikleri beş katlanır bölümde; formun işleri “Form ▾” menüsünde; formu olmayan projede tek davet.
  - Harita servisi sabit boylu; hazır altlıklar açıklamalı kartlar; “Saydamlık” görünmeyen pay (tam görünen %0).
  - Yeni PostgreSQL bağlantısı: sunucu ve bağlantı noktası tek satırda, SSL ve seçenekler “Gelişmiş”te,
    “Bağlantıyı dene” alt çubukta.

- **Veri sürücüleri ve canlı veri katmanı (20 Kasım 2026, sahibin isteği; [ADR 9100](../adr/9100-data-drivers.md),
  [ADR 9101](../adr/9101-data-layers.md), [ADR 9102](../adr/9102-data-table.md), [ADR 9103](../adr/9103-edit-session.md),
  [ADR 9104](../adr/9104-transactions.md), [ADR 9105](../adr/9105-layer-classes.md),
  [ADR 9106](../adr/9106-layer-export.md), [ADR 9107](../adr/9107-project-in-a-source.md),
  [ADR 9108](../adr/9108-integer-widths-and-groups.md), [ADR 9109](../adr/9109-expression-to-the-source.md),
  [ADR 9110](../adr/9110-classes-from-the-source.md), [plan/veri.md](../../plan/veri.md)).**
  - Veritabanı ve dosya katmanları ayrı crate'lerdeki sürücülerden geçer:
    - ortak sözleşme `kentos-data`;
    - `kentos-data-gpkg`;
    - `kentos-data-postgis`;
    - Oracle, MySQL ve SQL Server ileride birer sürücü crate'idir.
  - İstek (kutu, koşul, sıra, sayfa, sadeleştirme) kaynağa gider. PostGIS'te satırlar sunucu imleciyle okunur;
    veritabanı başına tek bağlantı havuzu vardır.
  - Yeni bir sürücü, kaydedilmeden önce `kentos_data::conformance`'ı geçer.
  - **Veri katmanı** ayrı bir katman türüdür (`LayerNode.data`, `cad.layers.data`, `.kcad`'da CBS verisi sürüm 2).
    Satırları çizime kopyalanmaz; proje adresi taşır, parolayı taşımaz. Kaynaklar'dan ve PostGIS'e bağlan'dan eklenen
    tablo veri katmanı olur.
  - Veri katmanı görünümü kaynaktan okur: görünüm ve yarısı kadar pay, yarım piksel sadeleştirme, parça parça çizim,
    çizim katmanlarıyla aynı stil motoru. Yaklaşmak projede saklanan kutuyla yapılır, kaynağa gitmez.
  - Öznitelik tablosu veri katmanında sayfa sayfa kaynaktan okunur; metin Türk alfabesiyle sıralanır (`cad.layers.rows`).
  - **Düzenleme oturumu** (`cad.layers.session`): veri katmanı düzenlemeye açılır. Değişiklikleri kaydedilene kadar
    çizimde katmanın nesneleri olarak bekler, Kaydet kaynağın tek işlemiyle yazar. Düzenlenmeyen veri katmanına nesne
    yazılmaz (bütünlük denetimi). Alınan satırlar dosyaya yazılmaz; yeni satırlar dosyada kalır.
  - **Düzenleme grubu** proje ayarıdır (`settings.editGrouping`: her katman ayrı, aynı kaynaktakiler, bütün katmanlar).
    Grubun katmanları birlikte açılıp kapanır; aynı kaynağınkiler tek işlemle yazılır. Kaydetmeden önce alınan satırlar
    aynı işlemde yeniden okunur: başkası değiştirdiyse hiçbir şey yazılmaz (`rows_changed`); üstüne yazmak yalnız
    değiştirilen alanları ve şekli yazar. Sunucuda açık işlem tutulmaz.
  - **Katman ağacında sınıflar:** katman stilinin sınıflandırması katmanın altında satır olur. Kutu sınıfı işleyicide
    açar kapar (`enabled`, `otherEnabled`), geri alma adımı değildir. Kapalı sınıf çizilmez, etiketlenmez, kenet almaz.
    Sınıf mantığı tek yerde: `kentos_scene_query::style_classes` (sayım ve seçim çizimin kuralıyla). Nesne sayısı
    `classCounts` (CBS verisi sürüm 4).
  - **Dışa aktarma** (`cad.layers.export`, katmanın sağ tuşunda Dışa aktar ▸ Farklı kaydet… ve Seçilenleri farklı
    kaydet…): GeoPackage ya da PostGIS tablosu, GeoJSON, Shapefile, CSV, KML. Veri katmanının satırları parça parça okunur
    ve yazılır. Arka planda yazar; ilerleme ve Durdur. Yeni dosya `.part` olarak yazılıp sonunda yerine konur: durdurulan
    ya da başarısız yazma hiçbir şey bırakmaz. GeoPackage'a sistem adı ve WKT'siyle yazılır (`NewTable.system`).
  - **Proje bir veri kaynağında** (Dosya › Veri kaynağı; ADR 9107): proje dosyaya kaydedildiği gibi bir GeoPackage'a
    (`kentos_projects` uzantısı) ya da PostgreSQL şemasına da kaydedilebilir. Depo sürücü sözleşmesindedir
    (`ProjectStore`); yeni bir sürücü projeyi de saklar. Veri katmanının göreli yolu yazılır: GeoPackage, içindeki proje
    ve katmanlarıyla taşınır. Kaynaklar GeoPackage'ın ve şemanın projelerini tablolarının yanında listeler.
  - **CBS projesinde nesne verisi proje dosyasına gömülmez:** Nokta, Çizgi, Alan katmanı… bir kaynağın yeni tablosunu
    yapar (`cad.layers.create`); nesne tutan eski katman tek adımda kaynağa taşınır (`cad.layers.migrate`; süzgecin
    gizledikleri de, tabloya yazılamayan nesne varsa hiçbiri). Plan/veri.md'nin dokuz maddesi tamam.
  - **İkinci tur (21 Kasım, “hepsini düzelt”):** tam sayının genişliği sözleşmede (`FieldKind::Int { bits }`): KentOS'un
    Tam sayısı GeoPackage'a `MEDIUMINT`, Büyük tam sayısı `INTEGER` yazılır; sütunun tutmadığı değer reddedilir.
    Kaynakta gruplanmış sayım `Source::groups` (Türk alfabesinin sırası, boş değer sonda); kendi sorgusu olmayan sürücü
    için varsayılan sayar. Tam ortak durum koşusu ve yetenek denetimi temiz tutulur (VY-10).
  - **İfadeden kaynağın koşuluna** (ADR 9109): ADR 0581 §3'ün kuralı tek yerde (`pushdown::sent`); SQL ve
    `kentos_data::Condition` onun iki yazılışı. Tablonun, dışa aktarmanın ve canlı çizimin süzgeci kaynakta sorulur; tam
    olmayan kısım burada yeniden sorulur. SQLite'ta sayı koşulu sütunun metinlerini de geçirir (`Condition::Text`).
  - **Sınıflar kaynaktan** (ADR 9110): veri katmanında stil penceresi değerleri ve Nesne sayılarını kaynaktan okur;
    katman ağacının sayımı kaynakta (`GROUP BY`, tam giden koşullar); sınıf satırına çift tık sembolü açar; çizim
    katmanında kapalı sınıfın nesnesi etiketlenmez; değeri boş alan etikette boş.
  - **GeoPackage proje olarak açılır** (22 Kasım, sahibin isteği; [ADR 9116](../adr/9116-geopackage-opened-as-a-project.md),
    VY-19): Dosya › Aç, son açılanlar, boş pencereye bırakılan dosya, Python ve MCP `.gpkg`'yi açar. Tek projesi açılır,
    birden çoksa biri seçilir. Projesi yoksa tablolarından CBS projesi kurulur, ilk Kaydet'te dosyanın içinde saklanır
    (ADR 9122; sistem tabloların çoğununki, varsayılan stiller `layer_styles`'tan); Kaydet oraya yazar. QGIS'le kalan
    fark ADR 9116 §5'te.
  - **GeoPackage'ın döşemeleri, görünüşleri, derece** (22 Kasım, sahibin seçimi ve bildirdiği hata;
    [ADR 9117](../adr/9117-geopackage-rasters-and-looks.md), VY-20): döşeme tabloları bağlı raster açılır, yolu
    GeoPackage'a göre yazılır. Kaydet değişen görünüşü tablonun varsayılan stili yapar. Kategori değeri metindir.
    Kameranın yakınlaşma sınırı birimin metresiyle çarpılır (`Camera::metres_per_unit`); derece projesi metre projesi
    kadar yakınlaşır.
  - **GeoPackage'a bakmak dosyayı değiştirmez** (22 Kasım, belediye değerlendirmesinin 1. maddesi;
    [ADR 9122](../adr/9122-geopackage-looked-at-unchanged.md), VY-21): projesi olmayan dosya bellekte açılır
    (`Source::Offered`). İlk Kaydet dosyayı ve adı gösterip projeyi dosyanın içinde saklar. Headless'ta yolsuz kayıt
    saklar. Veri kaynağındaki projede “Kaydet ve kapat” kayıttan sonra kapatır.
  - **Proje kaydı ile kaynağa yazım ayrı** (22 Kasım, değerlendirmenin 2. maddesi;
    [ADR 9123](../adr/9123-project-save-and-source-writes-told-apart.md), VY-22): kaynağa yazılmayan satırlar adın
    yanında rozet ve durum çubuğunda hücredir; Katman değişiklikleri penceresi satırları alan alan gösterir, kaynağa
    yazar ya da geri alır. Kapatma sorusunun seçenekleri Kaynağa yaz, Taslak olarak tut, Değişiklikleri geri al'dır.
  - **Topoloji veri katmanının bütün tablosunu denetler** (22 Kasım, değerlendirmenin 16. maddesi;
    [ADR 9124](../adr/9124-topology-over-a-data-layers-table.md), VY-23): satırlar kaynaktan bütün geometrisiyle
    okunur, katman ve anahtarla adlanır; okunamayan kaynak “denetlenemedi”dir, hiçbir zaman temiz değildir.
  - **Formla kayıt yazmak rolün izniyle** (22 Kasım, değerlendirmenin 25. maddesi;
    [ADR 9125](../adr/9125-records-written-by-role-not-by-design-right.md), VY-24): `records_locked` `forms.use` ya da
    `feature.write` arar; Veri girişi yazar, Görüntüleyici formu rolü söylenerek salt okunur açar. Tasarım ve yayın
    `forms_locked`'tadır.
  - **Yazımın işlem kaydı** (22 Kasım, değerlendirmenin 30. maddesi;
    [ADR 9126](../adr/9126-write-receipts-and-uncertain-commits.md), VY-25; terim ADR 9175): yanıtı kaybolan COMMIT
    `Uncertain`'dır; işlem kaydı satırlarla aynı işlemde `kentos_writes`'a yazılır (tabloyu sahibin “İşlem kaydı
    tablosunu oluştur” düğmesi oluşturur); sonraki Kaynağa yaz önce yazımı işlem kaydına sorar, işlem kaydı tutmayan
    kaynakta kendiliğinden yeniden göndermez.
  - **CBS projesi binanın komutlarını sunmaz** (22 Kasım, değerlendirmenin 12. maddesi;
    [ADR 9127](../adr/9127-cbs-project-offers-no-building-commands.md), VY-26): kentos-cad'de `building_only_here`
    yalnız Mimari'nin şeridindeki komutu CBS projesinde sunmaz; CBS şeridinde IFC, UCS ve Analiz'de nokta bulutu yok.
  - **Katmana bir basış hedefi seçer** (22 Kasım, değerlendirmenin 4. maddesi;
    [ADR 9128](../adr/9128-layer-target-and-data-layer-drawing.md), VY-27): CBS projesinde bir basış katmanı etkin yapar;
    veri katmanına yalnız oturumunda ve tablonun geometrisiyle çizilir, araç nedenini ve Düzenlemeyi başlat'ı söyler.
  - **Kaynak durumu veri katmanlarını sayar** (22 Kasım, değerlendirmenin 5. ve 28. maddeleri;
    [ADR 9129](../adr/9129-data-layers-in-source-status-and-table-picker.md), VY-28): veri katmanları kaynağın gerçek
    satır sayısıyla (“hesaplanmadı” sorulana kadar); tablo seçicisi aynı adlıları kaynakla ayırır, çizim hedefini söyler.
  - **İstatistik ve Grafik veri katmanını kaynağından sayar** (22 Kasım, değerlendirmenin 17. maddesi;
    [ADR 9130](../adr/9130-statistics-and-charts-over-data-layers.md), VY-29): satırlar `data_rows`'ta arka planda okunur,
    çizimin tuttukları o anki hâlleriyle; okunurken ve okunamazken ayrı söylenir.
  - **Katman süzgeci veri katmanında satır sayar** (22 Kasım, değerlendirmenin 19. maddesi;
    [ADR 9131](../adr/9131-layer-filter-counts-a-data-layers-rows.md), VY-30): önizleme ve bildirim `count_rows` ile
    kaynağın satırlarını sayar.
  - **Tablonun koşulları katmanındır** (22 Kasım, değerlendirmenin 20. maddesi;
    [ADR 9132](../adr/9132-table-conditions-by-layer.md), VY-31): Ara, ifade ve sıra katmanın kimliği ve kaynağıyla
    saklanır; `cad.layers.rows` katmanda olmayan alanı `field_not_found` ile söyler, reddedilen soru yinelenmez.
  - **İfadeyle seç veri katmanında kaynağa sorar** (22 Kasım, değerlendirmenin 18. maddesi;
    [ADR 9133](../adr/9133-select-by-expression-on-data-layers.md), VY-32): seçim satır anahtarlarıyla, dört seçim
    biçimiyle; tablo ve harita gösterir, Seçime yakınlaştır çerçeveler, Durdur seçimi korur.
  - **Birleşik görünüm veri katmanını kaynağından okur** (22 Kasım, değerlendirmenin 21. maddesi;
    [ADR 9134](../adr/9134-join-views-over-data-layers.md), VY-33): `read_with` veri katmanı tarafını kaynağın
    satırlarıyla kurar; okuma hatası, boş katman ve eşleşme yok ayrı söylenir.
  - **İlişkide üst anahtar** (22 Kasım, değerlendirmenin 22. maddesi;
    [ADR 9135](../adr/9135-relation-parent-keys.md), VY-34): `parentKey` (CBS verisi 6) ile alt alan üstün kalıcı
    kimliği yerine kurumun kodunu tutar; her yol `ParentKey`'i sorar; pencere Kaydet öncesi denetler.
  - **İşlemin tablosu türleriyle yazılır** (22 Kasım, değerlendirmenin 23. maddesi;
    [ADR 9136](../adr/9136-typed-table-outputs.md), VY-35): tablo çıktısının `kinds`/`values`'u GeoPackage'ta INTEGER/REAL
    sütun olur; Histogram'dan başlandı, serbest metin raporları metin kalır.
  - **Bilgi yerel rasterde hücre söyler** (22 Kasım, değerlendirmenin 24. maddesi;
    [ADR 9137](../adr/9137-identify-on-local-rasters.md), VY-36): `rasters/cell_info.rs` hücreyi arka planda okur; NoData
    ve kapsam dışı ayrı söylenir; nesneyle raster değeri arasında geçilir.
  - **Proje tek adla görünür** (22 Kasım, değerlendirmenin 3. maddesi;
    [ADR 9138](../adr/9138-one-project-name.md), VY-37): “Yeni proje” adlı proje kaydında dosyasının adını alır; denetçi
    ve açılış iletisi başlıkla aynı adı söyler.
  - **GeoPackage teslimi** (22 Kasım, değerlendirmenin 6. maddesi; [ADR 9139](../adr/9139-geopackage-delivery.md),
    VY-38): özet gideni ve gitmeyeni söyler; salt okunur dosya ezilmez; eğri türleri kendi adlarıyla kaydedilir
    (`gpkg_geom_GEOMETRY` yazılmaz).
  - **PostGIS kataloğu yerinde durur** (22 Kasım, değerlendirmenin 7. maddesi;
    [ADR 9140](../adr/9140-postgis-catalog-steady.md), VY-39): liste kendi alanında kayar; seçilen tablolar kimlikleriyle.
  - **Tasarımcıda Yeni alan** (22 Kasım, değerlendirmenin 8. maddesi;
    [ADR 9141](../adr/9141-form-designer-new-field.md), VY-40): alanı olmayan katman söylenir; alan paletten oluşturulup
    forma konur.
  - **Kapalı oturumda hücre** (22 Kasım, değerlendirmenin 9. maddesi;
    [ADR 9142](../adr/9142-data-table-closed-cell-and-loaded-rows.md), VY-41): bildirim ve Düzenlemeyi başlat; tablo
    yüklenen satırı toplamdan ayırır.
  - **Uyan işleyiciler önce** (22 Kasım, değerlendirmenin 10. maddesi;
    [ADR 9143](../adr/9143-renderers-by-geometry-and-unclassed-values.md), VY-42): katman stili geometriye uyanları
    önce sunar; kategoriye girmeyen nesneler sayısı ve iki çaresiyle söylenir.
  - **İşlemin girdisi çizimi izler** (22 Kasım, değerlendirmenin 11. maddesi;
    [ADR 9144](../adr/9144-processing-inputs-follow-the-drawing.md), VY-43): son çalıştırmanın girdisi ve sonuç adı geri
    gelmez; seçim ya da aracın varsayılanı; boş girdide Çalıştır kapalı.
  - **Etiket adayları ve örtüşen nesneler** (22 Kasım, değerlendirmenin 13. maddesi;
    [ADR 9145](../adr/9145-label-candidates-and-overlapping-hits.md), VY-44): Denetle adayları, örnek metni ve her
    nedeni ayrı söyler; şablona Alan ekle; Bilgi kartı katmanı ve kimliği yazar, tıklamanın altındaki nesneleri sayıp
    Sonraki ile gezer.
  - **Topoloji okuduğu değişince eskir** (22 Kasım, değerlendirmenin 14. maddesi;
    [ADR 9146](../adr/9146-topology-staleness-by-inputs-and-scope.md), VY-45): stil ve etiket değişimi sonucu eskitmez;
    kural penceresi toleransı karşılaştırmasıyla anlatır; sekme denetimin kapsamını ve çizim sürümünü yazar.
  - **Yeni pafta kapsamı** (23 Kasım, değerlendirmenin 15. maddesi;
    [ADR 9147](../adr/9147-new-sheet-extent-and-print-checks.md), VY-46): “Paftanın bilgileri” Kapsam'ı sorar (Görünüm,
    Katman, Çizimin tamamı, Sabit ölçek) ve vereceği ölçeği söyler; sabit ölçekte kırpma bilerek korunur.
  - **Alan alan yazma çakışması** (23 Kasım, değerlendirmenin 26. maddesi;
    [ADR 9148](../adr/9148-field-level-write-conflicts.md), VY-47): ayrı alanlardaki değişiklikler tek kayıtta birleşir;
    aynı alan “İlk / Benim / Tablodaki” değerleriyle sorulur, seçilmeden yazılmaz.
  - **Tablodan Formla düzenle** (23 Kasım, değerlendirmenin 27. maddesi;
    [ADR 9149](../adr/9149-form-edit-from-a-table-row.md), VY-48): tabloda seçilen veri satırı formun kaydıdır; alınmış
    satır ikinci kez alınmaz; işlem aracında seçimi yalnız ilk nesne girdisi alır.
  - **Rolün okumadığı alan** (23 Kasım, değerlendirmenin 29. maddesi;
    [ADR 9150](../adr/9150-fields-the-role-does-not-read.md), VY-49): Veri girişinin tablosunda ve kartında formun
    göstermediği alan sütun ya da satır değildir; adıyla söylenir.
  - **Okunamayan kaynakta bekleyenler** (23 Kasım, değerlendirmenin 31. maddesi;
    [ADR 9151](../adr/9151-pending-rows-when-the-source-is-unread.md), VY-50): tablo yeni, değişen (“Okul (önce:
    Park)”) ve silinen satırları listeler, doğrulanmadığını söyler.
  - **Kaynakta silinen satır** (23 Kasım, değerlendirmenin 32. maddesi;
    [ADR 9152](../adr/9152-a-row-gone-in-the-source.md), VY-51): pencere yazılacak ve bırakılacak satır sayısını söyler;
    tablo silinen satırı listeler; değişmeyen alan kaynağın değerini gösterir; geri alma bıraktığını sayar.
  - **Birleşik görünüm sayıları, ilişki kaldırma** (23 Kasım, ek kabul “ilişkiler”;
    [ADR 9153](../adr/9153-join-counts-and-relation-removal-preview.md), VY-52): rapor çoklu ve yetim eşleşmeyi sayar;
    ilişki kaldırılmadan etkisi söylenir.
  - **Adres eşitliği** (23 Kasım, ek kabul “adres”; [ADR 9154](../adr/9154-address-ties-named-by-neighbourhood.md),
    VY-53): eşit puanlı adaylar mahalleleriyle söylenir, aday yokluğundan ayrıdır.
  - **Veri katmanını yeniden bağla** (23 Kasım, ek kabul “kurtarma”;
    [ADR 9155](../adr/9155-relink-data-layers-of-a-moved-file.md), VY-54): taşınan dosyanın bütün veri katmanları bir
    kerede bağlanır; şeması tutmayan aynı adlı tablo bağlanmaz.
  - **Veri katmanında Seçililer ve Görünümdekiler** (23 Kasım, rapor 17'nin kalanı;
    [ADR 9156](../adr/9156-statistics-of-chosen-and-seen-data-rows.md), VY-55): İstatistik ve Grafik tablonun seçimini
    ve görünümdeki satırları sayar.
  - **Girdide seçimin katmanı** (23 Kasım, rapor 11'in kalanı;
    [ADR 9157](../adr/9157-processing-selection-names-its-layer.md), VY-56): seçim girdisi katmanını ve katmanın sayısını
    söyler.
  - **Özet istatistik dosyada sayı** (23 Kasım, rapor 23'ün kalanı;
    [ADR 9158](../adr/9158-typed-summary-statistics-table.md), VY-57): sayılar INTEGER, ölçüler REAL, boş hücre NULL.
  - **Salt okunur satır formda** (23 Kasım, rapor 27 ve 28'in kalanı;
    [ADR 9159](../adr/9159-read-only-row-in-its-form.md), VY-58): satır kaynağından okunup yalnız görüntülenir;
    başlık “salt okunur” der.
  - **Kartın başlığında görüntüleme alanı** (23 Kasım, rapor 13'ün kalanı;
    [ADR 9160](../adr/9160-display-field-in-the-card-title.md), VY-59): şablonsuz kart “Çoklu çizgi · Gül Sokak” der.
  - **Yayın denetimi türleriyle** (23 Kasım, rapor 8'in kalanı;
    [ADR 9161](../adr/9161-publish-check-kind-by-kind.md), VY-60): boş form, zorunlu alan, varsayılan değer ve değer
    listesi ayrı başlıklarla söylenir; boş form yayınlanmaz.
  - **Ekleme yetkisiyle yeni satır** (23 Kasım, rapor 32'nin kalanı;
    [ADR 9162](../adr/9162-new-row-only-with-the-insert-right.md), VY-61): PostGIS yetkileri ayrı okunur; ekleme
    yetkisi olmayan bağlantıda silinmiş satır yeni satır olarak yazılmaz.
  - **Son doğrulama zamanı** (23 Kasım, rapor 31'in kalanı;
    [ADR 9163](../adr/9163-last-verification-of-pending-rows.md), VY-62): kaynağı okunamayan tablo bekleyen satırların
    yanında “son doğrulama: 22.11.2026 14:32” der; zaman günlükle gider.
  - **Etiket örnekleri** (23 Kasım, rapor 10'un kalanı;
    [ADR 9164](../adr/9164-label-examples-on-the-same-data.md), VY-63): pencere ilk ve en uzun metni, boşları,
    görünür ölçekleri ve kâğıttaki yazı yüksekliğini söyler.
  - **İlişkili liste kaynaktan** (23 Kasım, rapor 22'nin kalanı;
    [ADR 9165](../adr/9165-related-rows-from-the-source.md), VY-64): M1'in formu bakımlarını kaynaktan okur, alınmış
    olanı bir kez, düzenlendiği haliyle sayar; kaynak satırları gösterilir, yazılmaz.
  - **Veri tablosunun çubuğu** (23 Kasım, rapor 9'un kalanı;
    [ADR 9166](../adr/9166-data-table-bar-like-the-drawings.md), VY-65): çizim tablosunun araçları aynı sırada;
    çalışmayan araç kapalı, ipucu nedeni ve yerine yapılacağı söyler.
  - **Nesne ve veri satırı birlikte** (23 Kasım, rapor 13'ün kalanı;
    [ADR 9167](../adr/9167-objects-and-data-rows-counted-together.md), VY-66): Bilgi kartı “Bu noktada 1 nesne, 1 veri
    satırı · 1/2” der; Sonraki satırın kartına geçer.
  - **Var olan GeoPackage'a yazarken onay** (23 Kasım, rapor 6'nın kalanı;
    [ADR 9168](../adr/9168-writing-over-a-geopackage-asks.md), VY-67): dosyadan silinen, yeniden yazılan ve yeni
    tablolar söylenir; Geri hiçbir şey yazmaz.
  - **Düzenle sekmesinde oturum** (23 Kasım, rapor 4'ün kalanı;
    [ADR 9169](../adr/9169-session-in-the-edit-tab.md), VY-68): Katmanlar paneli çizilen veri katmanının
    Düzenlemeyi başlat/bitir düğmesini gösterir; salt okunurda kapalıdır.
  - **Seçimi kaldır ve tablo zinciri** (23 Kasım, rapor 9'un kalanı;
    [ADR 9170](../adr/9170-deselect-data-rows-and-the-table-chain.md), VY-69): Seçimi kaldır veri tablosunun seçimini de
    temizler; seç→kart→form→süz→temizle zinciri ve örnek değerler sınanır.
  - **Topoloji kaynak dışarıda değişince eskir** (23 Kasım, rapor 14'ün kalanı;
    [ADR 9171](../adr/9171-topology-old-after-an-outside-write.md), VY-70): veri katmanının dosyası dışarıda yazılınca
    ya da katman başka tabloya bağlanınca sonuç eskir; not tam Denetle'yi önerir.
  - **PostGIS kataloğunda şema ağacı ve yıldız** (23 Kasım, rapor 7'nin kalanı;
    [ADR 9172](../adr/9172-catalog-schema-tree-and-favourites.md), VY-71): şemalar açılıp kapanır; yıldızlı tablolar
    “Sık kullanılanlar” altında başta durur.
  - **Stil dosyası kayıpları satır satır** (23 Kasım, rapor 10'un kalanı;
    [ADR 9173](../adr/9173-style-file-losses-one-by-one.md), VY-72): QML/SLD alışverişinde her kayıp numaralı ayrı
    satırda söylenir.
  - **Yayımlama izni ayrı** (23 Kasım, rapor 8'in kalanı;
    [ADR 9174](../adr/9174-the-publish-right-on-the-desktop.md), VY-73): `forms.publish` olmayan rolde Yayınla kapalı,
    taslak kaydedilir.
  - **İşlem kaydı, makbuz değil** (23 Kasım, sahibin sözü; [ADR 9175](../adr/9175-transaction-record-wording.md), VY-74): yazımın kaynaktaki
    izi “işlem kaydı”, düğme “İşlem kaydı tablosunu oluştur”; “makbuz” ödeme ve teslim belgesinde kalır.
  - **Kaynaktaki alt kayıt kendi formuyla** (23 Kasım, rapor 22'nin kalanı; [ADR 9176](../adr/9176-open-a-source-row-from-the-related-list.md), VY-75):
    ilişkili listede kaynaktaki satırın Aç'ı alt katmanın formunu üst kaydınkinin üstünde açar; alt katman
    düzenleniyorsa satır oturuma alınır, değilse gösterilir ve form nedenini söyler.
  - **Değer değişiminde tek kural** (23 Kasım, rapor 10'un kalanı; [ADR 9177](../adr/9177-one-rule-when-a-value-changes.md), VY-76): veri katmanının
    geometri sınıfı tablosundan okunur; lejant veri katmanını gösterir, Katman stili yalnız uyan sembolü sunar.
    Kategorisiz değer sayaçta, ekranda, kâğıtta, tabloda ve lejantta aynı kuralla görünür.
  - **Kesilen GeoPackage teslimi** (23 Kasım, rapor 6'nın kalanı; [ADR 9178](../adr/9178-a-killed-geopackage-delivery-stays-whole.md), VY-77): süreç
    öldürülse de adın altında bütün dosya kalır (sınandı); Üstüne yaz onayı öbür tabloları katmanın kendi dışa
    aktarmasıyla korumanın yolunu söyler.
  - **Tampon'un durumları ve iş kaydı** (23 Kasım, rapor 11'in kalanı; [ADR 9179](../adr/9179-buffer-cases-and-the-run-in-words.md), VY-78): iş kaydı
    girdiyi, sayıyı birimiyle ve yazılan katmanı (yeni ya da var olan) tutar; Tampon geçersiz girdiyi söyler, onarmaz.
  - **Yol formu baştan sona** (23 Kasım, rapor 8'in kalanı; [ADR 9180](../adr/9180-the-road-form-end-to-end.md), VY-79): değer listesi, koşullu
    alan, alt kayıtlar, rol ve sürüm yükseltmesi tek yolda sınanır; formdan eklenen alt kayıt ilişkinin üst anahtarının
    değerini (kodu) alır, kimliği değil.
  - **Kaynağın kendi sayımı** (23 Kasım, rapor 17'nin kalanı; [ADR 9181](../adr/9181-statistics-counted-by-the-source.md), VY-80): İstatistik
    Tümü'de ve tek alan okuyan grafik veri katmanının alanlarını kaynağın `GROUP BY`'ıyla sayar, satırları okumaz;
    kaynak değerleri sayar, toplamı KentOS kesin ondalıkla yapar. Değere ya da çubuğa basmak o satırları tabloda seçer.
    Bir milyon parselde 32 s ve 5,5 GB yerine 5,7 s ve 736 MB (hata ayıklama derlemesi), aynı özetlerle; PostGIS'te
    sınandı, 37 s yerine 6,6 s.
  - **PostgreSQL kalanları gerçek sunucuda** (23 Kasım; [ADR 9182](../adr/9182-postgresql-remainders-on-a-real-server.md), VY-81): sınamalar
    geçici PostGIS'te; aktarıcı COMMIT'i keserek gerçek kesinti yapar. Onayı kaybolan kayıt, çevrimdışı açılış, iki
    oturumlu çakışma, ekleme yetkisiz hesap, formla düzenleme, on geçiş ve çizim hedefi gerçek sunucuda geçti.
  - **Katalogda sütun, kapsam ve ilişkili tablolar** (23 Kasım, rapor 7'nin kalanı; [ADR 9183](../adr/9183-catalog-column-extent-and-related-tables.md), VY-82): seçilen
    tablonun kimliği geometri sütununu ve kapsamını söyler; yabancı anahtarla bağlı tablolar altında düğmeyle seçilir.
    Topoloji sonucu PostGIS tablosu dışarıda yazılınca da eskir (`Source::change_mark`, ADR 9182).
  - **CBS'nin yeni projesi sade** (24 Kasım, sahibin sözü; [ADR 9302](../adr/9302-cbs-new-project-simple.md)): sayfa ad, il
    ve koordinat sistemidir; proje boş açılır (yalnız Açıklama); katmanlar Veri ekle ve Yeni katman ile eklenir; yeri
    ilk Kaydet'te sorulur. Aşağıdaki 23 Kasım kaydının amaç ve saklama kartları kalktı.
  - **CBS projesi tek sayfada** (23 Kasım, rapor 3'ün kalanı; [ADR 9184](../adr/9184-cbs-project-on-one-page.md), VY-83): sihirbazın
    CBS adımları ikidir; ad, amaç (Boş kent haritası, Kadastro paftası, Kurum şablonu), il ve koordinat sistemi, saklama
    (Dosya, GeoPackage içinde, PostgreSQL veritabanında) aynı sayfada, her biri sonucunu bir cümleyle söyler. Kurum
    şablonundan katmanlar, stiller ve kurum ayarları gelir, nesneler gelmez. GeoPackage ya da veritabanı seçilen
    projenin ilk Kaydet'i Veri kaynağı'nı o yerle açar (`Source::Wanted`).
  - **Katmanın bağlamsal sekmesi** (23 Kasım, rapor 12'nin kalanı; [ADR 9185](../adr/9185-cbs-visibility-by-layer-and-selection.md), VY-84):
    seçim yokken etkin katman sekmeyi açar: raster katmanı Raster'ı, nokta bulutu katmanı Nokta bulutu'nu, ağın
    katmanı yeni Ağ sekmesini (CBS). Seçim önce gelir. CBS'nin alt şeridinde Kalınlık lambası yok, çizimin sekmesi
    “Harita”. Görünürlük matrisi sınandı.
  - **Etiket örneği ve veri katmanı** (23 Kasım, rapor 13'ün kalanı; [ADR 9186](../adr/9186-label-example-and-data-layer-labelling.md), VY-85):
    Etiketler ilk metni haritanın biçimiyle çizer (`placed_look` harita ile ortak). Veri katmanında örnekler kaynağın
    ilk 64 satırından okunur; Denetle görünümün okuduğu satırlarda sayar, okuma yokken nedenini söyler.
  - **Resimli kapsam ve yeniden basım** (23 Kasım, rapor 15'in kalanı; [ADR 9187](../adr/9187-sheet-extent-picture-reprint-and-atlas-acceptance.md), VY-86):
    Yeni paftanın Kapsam'ı kâğıdı, ana haritanın çerçevesini ve çizimin kutusunu resimle gösterir. Sorusuz ama ana
    haritalı şablon yalnız Kapsam'ı sorar. Ön denetim ulaşılamayan katmanı (dosyası olmayan GeoPackage, okunamayan
    kaynak, yanıt vermeyen servis) uyarı olarak söyler (`RenderInputs.unreachable`). Yüz sayfalık atlas bağımsız
    okuyucularla sınandı.
  - **NULL, boş metin ve kod ayrı** (23 Kasım, rapor 9 ve 29'un kalanı; [ADR 9188](../adr/9188-null-empty-text-and-codes-told-apart.md), VY-87):
    hiç yazılmamış değer tabloda soluk “NULL”, kartta “NULL”; boş metin boş (kartta “—”). Veri katmanının kodlu alanı
    etiketiyle görünür. Rolün okumadığı alanlar veri katmanının tablosundan ve kartından da çıkar, adıyla söylenir.
  - **Girdiden türetilmiş ad** (23 Kasım, rapor 11'in kalanı; [ADR 9189](../adr/9189-result-named-after-its-input.md), VY-88): işlem
    penceresi yeni katmanı kişi ad yazmadıkça “Yol ekseni — tampon 10 m” diye adlandırır (girdinin katmanı, araç,
    birimli ilk ölçü). Bilerek verilen değerler ve betik aracın adını korur.
  - **Hücrelerden türlenen tablolar** (23 Kasım, rapor 23'ün kalanı; [ADR 9190](../adr/9190-table-kinds-read-from-the-cells.md), VY-89):
    türünü söylemeyen aracın tablosu (bölgesel istatistik, matrisler…) dosyaya ve PostGIS'e gösterdiği hücrelerden
    türlenerek yazılır: tam sayı INTEGER, sabit basamaklı ondalık REAL, öbürü metin (`kentos_processing::table_kinds`).
  - **Var olan GeoPackage'a teslim** (23 Kasım, rapor 6'nın kalanı; [ADR 9191](../adr/9191-geopackage-delivery-into-a-file-that-is-there.md), VY-90):
    `file.export.gpkg`'nin `write`'ı `file`, `tables` ya da `append`. Yazım SQLite'ın çevrimiçi yedeğiyle alınan kopyada
    yapılır, sonda yerine konur. Masaüstü teslimi ayrı iş parçacığında, ilerleme ve Durdur'la koşar; var olan dosyada
    “Yalnız bu tabloları yeniden yaz” önce gelir.
  - **Tek kaynak kataloğu** (23 Kasım, rapor 5'in kalanı; [ADR 9192](../adr/9192-one-source-catalog.md), VY-91):
    katman düğümünün `origin`'i (`.kcad` CBS verisi 7) içe alınan kopyanın kaynağını taşır. Kaynak durumu'nun
    Kaynaklar'ı her dosya ya da veritabanının altında veri katmanını, bağlı katmanı ve kopyayı gösterir; kopya dosyanın
    alındıktan sonra değişip değişmediğini söyler.
  - **Çakışma seçimi Python ve MCP'de** (23 Kasım, rapor 26'nın kalanı; [ADR 9193](../adr/9193-clash-choices-in-python-and-mcp.md), VY-92):
    `cad.layers.session`'ın `conflicts`'i çakışmaları alan alan üç değeriyle söyler; `save`'in `choices`'ı alan, şekil
    ve silinmiş satır için `mine` ya da `theirs` seçer. Seçimi uygulayan adım masaüstüyle ortaktır (`data_clash::settle`).
  - **Formların rolleri bulutta** (23 Kasım, rapor 25 ve 29'un kalanı; [ADR 9194](../adr/9194-form-roles-accepted-in-the-cloud.md), VY-93):
    üç deneme hesabıyla gerçek sunucuda kabul edildi (`apps/desktop/scripts/forms-roles-live.sh`). Kayıtların ilk
    sayfası (`FeaturePage.layers`) katmanları çağıranın okuduğu gibi verir: okunan alanlar, okunmayanların adı, kapsamın
    daraltması. Bulut portalının proje sayfası rolü (Erişiminiz) ve kayıtları gösterir; NULL ile boş metin ayrıdır.

- **Genel sembol kitaplığı (22 Kasım 2026, sahibin isteği; [ADR 9118](../adr/9118-general-symbol-library.md)).**
  Sistem kitaplığında Temel ve MPYY'nin yanında Genel dalı vardır: 197 sembol (nokta 87, çizgi 59, alan 51), 25 tematik
  kategori ve 56 elle çizilmiş piktogram. Yer sembolleri temasının renkli dairesinde beyaz piktogramdır. Kaynak
  `scripts/style/general_library.py`'dir ve `--check` ile denetlenir. Masaüstü iki sistem dosyasını birlikte okur.
  Dayanak noktalı işaretin önizlemesi bütün sığar.
  - **Kent dalı** (aynı gün, sahibin isteği; [ADR 9119](../adr/9119-city-symbol-library.md)): 143 sembol, dokuz alan:
    ağaçlar, çalı ve bitkiler, park ve bahçe, oyun ve spor, kent mobilyaları, trafik işaretleri, yol çizgileri,
    kaplamalar, altyapı ayrıntıları. MPYY'den ayrıdır. Bitkiler, yol çizgileri ve oklar gerçek boyundadır
    (`unit: "m"`); Taç, Açı ve Hız alanları boyu, yönü ve yazıyı verir.
  - **BÖHHBÜY dalı** (aynı gün, sahibin isteği; [ADR 9120](../adr/9120-bohhbuy-sign-library.md)): Ek-3'ün 277 işareti,
    13 sınıfında, `bohhbuy.<sıra no>` kimliğiyle. Ölçüler gazetenin taramasındaki 1/500–1/2000 çiziminden; yazılı olmayan
    ölçü çizimden ölçülür ve açıklamada söylenir. Renk yok, hepsi mürekkep.
  - **Stil düzenleyicilerinin çubuğu** (aynı gün, sahibin isteği; [ADR 9121](../adr/9121-style-editor-strips.md)):
    Sembol tasarımcısı ve SVG düzenleyicide iki uçlu çubuk (geçmiş ve iş solda, görünüm sağda), tek yeri olan eylemler,
    etiketin ardında ƒ ve sabit birim yeriyle hizalı form; seçili katmanın tuşları.

- **Üst kaydın formu alt kayda izin vermez (31 Ekim 2026; [ADR 0764](../../docs/adr/0764-child-records-are-judged-apart.md), dal `formlar-surer`).**
  Veri girişinin yazma kuralı tek yerde: `kentos_forms::entry_write_refusal` (canlı formun gösterdiği alan okunur, yokluğu
  silinmesidir; göstermediği gizli, yokluğu onu korur, farklı değeri yazmadır; canlı formsuz katman `NoForm`), `Reach::through_live_form`.
  Sunucu `project.changes`'te gizli alana yazmayı birleştirmeden önce 403 ile reddeder (önceden `merged` onu sessizce eskisine
  döndürüyordu); masaüstü belgesi `ObjectPolicy::AttributesOnly`'de aynı kuralla adımı geri alır (`entry_write_faults`).
  İlişkili kayıtlar öğesinin `ChildPermits.child` (`ChildEntry`): Değiştir alt katmanın canlı formunu, Bağla ve Bağı kopar o formun
  bağ alanını ister. Satır kapsamı sunucuda. 20 + 20 ortak durum (`child_writes_cases.py`), resim `form-alt-kayit-izni`.

- **Formun listelerinin kaynağı: ayrı durum, kod ve çıkış yolu (31 Ekim 2026; [ADR 0763](../../docs/adr/0763-form-list-sources-states.md), dal `formlar-surer`).**
  Salt okunur `cad.forms.sources` (`form`, `draft`, `waitMs` 100–30 000, yoksa 5 000): formun başka katmandan listelerinin ve
  ilişkili kayıtlarının katmanları öğe sırasıyla, her birinin durumu `local`, `ready`, `offline`, `timeout`, `denied`, `missing`,
  `changed`, `failed`; kodları `form_source_*` (`kentos_forms::codes`), çıkış yolu `retry`, `credentials`, `relink`, `read`; liste her
  durumda çalışma kopyasından. GeoPackage dosyayla (yok, tablo yok, okunamıyor, SHA-256 farklı), veritabanı satır okumadan
  `TableProvider::reach` ile (PostGIS'te `connect_within` ve `probe::Diagnosis`'in türü, `to_regclass`, `has_table_privilege`,
  `42501`). Birden çok eşleşme ve değişen kopya zaten `form_lookup_duplicate`, `form_lookup_stale`. Masaüstünde Formla düzenle
  kaynakları `kentos-form-kaynak` iş parçacığında sorar, hazır olmayanı başlıkta kendi satırında Kaynaktan oku, Yeniden bağla…,
  Bağlantıyı düzenle… ve Yeniden dene ile söyler. 22 ortak durum (`form_sources_cases.py`), veritabanı durumları kentos-postgis'te
  ve geçici docker PostGIS'te. Elle gerçek pencerede denenmedi.

- **İlişkili kayıtlar öğesinin eylemleri ve izinleri (31 Ekim 2026; [ADR 0762](../../docs/adr/0762-related-item-actions.md), dal `formlar-surer`).**
  `FormItem::Related.actions` (`RelatedAction`: create, update, delete, link, unlink, view, show; yazılmazsa silme dışındakiler,
  boş liste salt okunur liste; şema değişmez). Formun sunduğu ile kullanıcının izni ayrı: `kentos_forms::related_offer`
  (`ChildPermits`: kayıt yazılmamış, kaydın katmanı kilitli ya da salt okunur, alt katman kilitli, rol nesne yazamaz, Veri girişi
  oluşturamaz ve silemez); sunulmayan görünmez, izni olmayan soluk ve gerekçesi ipucunda ve bölümün altında. `cad.forms.submit`'in
  `children`'ı formun sunduğuyla sınanır (`child_actions`, `relation_offer`; `form_related_action`, yolu `children[i]`). Sil satırda
  sorulur, `cad.entities.delete`; yalnız okuyan öğeden açılan alt kayıt salt okunur (`Entry.read_only`). Tasarımcıda Eylemler.
  26 ortak durum (`related_actions_cases.py`).

- **Formda ilişkili kayıtların toplamı (31 Ekim 2026; [ADR 0761](../../docs/adr/0761-related-records-aggregate.md), dal `formlar-surer`).**
  `ilişkili_toplam(ilişki, işlem, ifade, koşul)` (İngilizce `relation_aggregate`): projedeki ilişkinin alt kayıtları üstünde
  `katman_toplamı`'nın toplamaları, iç ifade alt kaydın alanlarıyla; yalnız formun kurallarında derlenir (`Schema.relations`,
  `form_schema_in`, başka yerde `RELATIONS_REFUSED`). Form alt kayıtları bir kez üst kimliğe göre dizinler (`relatives::Relatives`,
  `Object.related`, `OtherLayer.relations`), geometri yalnız okunursa (`related_needs`); bilinmeyen ilişki `form_relation_unknown`.
  Belge alt kayıt değişince üst kayıtları aynı adımda turlarla tamamlar (`follow_forms`, en çok 8 tur, yalnız gereken formlar);
  sunucunun bekçisi değişiklik kümesini dünyaya bindirir (`overlay_children`); Formla düzenle yenilenince taban kaydın yeni
  hâli. Şema değişmez. 29 ortak durum (`relatives`); 10 000 malikte bir malik eklemek 13 ms.

- **Alandan çıkınca denetim (30 Ekim 2026; [ADR 0760](../../docs/adr/0760-check-on-leaving-the-field.md)).**
  Denetimin `on`'u `leave` da olur (“Alandan çıkınca”): değer değişirken yalnız çıkılan öğede, kaydederken ve iş akışında
  hep sorulur (`Prepared::asked`, `validate_left`, `assess_left`, `kentos_forms::Left`); komutun doğrulaması azalmaz.
  KentOS UI'ın `focus_watch`'ı parçanın odak giriş ve çıkışını haber verir (basış, tuş, dokunma sonrası yalnız kendi
  ağacında; Tab bırakılışta görülür); Formla düzenle'de her alan sarılı (`Event::Focus`), seçilen değer hemen çıkılmış
  sayılır (`chosen_item`). Şema değişmez (formlar şema 72'de bütün). 24 ortak durum (`moments`), resimler `form-cikinca-*`.

- **Formda haritadan seçilen değer ve sunucuda mekânsal liste (30 Ekim 2026; [ADR 0759](../../docs/adr/0759-map-pick-and-spatial-guard.md)).**
  Formla düzenle'de başka katmandan listesi olan, tek değerli, yazılabilir alanın yanında Haritadan seç: pencere çekilir (bağlı
  form yerinde kalır), `PickObjects::on_layer` yalnız listenin katmanından tek nesne alır (seçim süzgeci ve Otomatik seçim sayılmaz),
  Esc vazgeçer, gizli ya da dondurulmuş katman seçimi başlatmaz (`forms/map_pick.rs`). Değer çekirdekte listenin kuralıyla bulunur
  (`Prepared::picked`, `List::picked`): liste o kodu bu kayda sunuyorsa yazılır, sunmuyorsa neden (`PickMiss`: boş anahtar, süzgeç,
  zincirin boş alanı, zincir, listede olmayan, geometrisiz kayıt, konuma uymayan ve en yakının etiketi, ilk nesnesi uymayan yinelenen
  kod). Sunucunun bekçisi mekânsal listenin katmanının şekillerini yazılan kayıtların kutusuyla, toleransla genişletilmiş `&&`
  sorgusuyla okur (toleranssız en yakın bütün katmanı; `form_guard::spatial_reach`, `changes::spatial_shapes`); masaüstünün reddettiği
  parsel buluta da yazılamaz. 27 ortak durum (`forms_cases.py`'nin `picked`'i), PostGIS'te `project_form_spatial`. FORM-SRC-08 [x].

- **Katmanın dizinleri ve anahtarları (30 Ekim 2026; [ADR 0758](../../docs/adr/0758-layer-keys-and-indexes.md)).**
  Katman düğümünün `indexes`'i (`.kcad` şema 136 opt-in; ad, 1–32 alanın kararlı anahtarı, `unique`, `nullsEqual`;
  `layer_indexes_problem`), `cad.layers.indexes` (tek adım “Dizinler”, `invalid_indexes`, kayıtların zaten bozduğu yeni ya da
  sıkılaşan tekil dizin `index_not_unique` ve `uids`, bağlı katmanda `index_not_in_source`). Tekil dizin katmanın anahtarı:
  her yazmada `checks::unique_clash` (boş değer değer değil, `nullsEqual` değilse; ret yazmanın değiştirdiği ilk alanda),
  `cad.fields.write` yalnız çakışan kümeyi tutanları çıkarır, formda `Prepared::with_indexes` (`index/unique`), Kaydı çoğalt
  katmanın tekil alanlarını ve anahtarlarını boş bırakır. Kaldırılan
  alanı anan dizin bütünüyle gider. GeoPackage'a `CREATE [UNIQUE] INDEX "{tablo}_{ad}"`, okurken `kentos_geopackage::indexes`
  (kısmi, ifade, bayt, fid dizinleri alınmaz). Dizinler penceresi `data.layerIndexes`. 130 ortak durum
  (`layer_indexes_cases.py`), dosyalar SQLite ve GDAL ile.

- **Tablo bağlamak arayüzü kilitlemez (30 Ekim 2026; [ADR 0757](../../docs/adr/0757-binding-without-freezing.md)).**
  Sahibin sözü: “50.000 satırı olan bir tablom var … 3 4 belki de 10 saniye kadar sistemi kilitliyor … qgis içinde bu
  problemlerin hiçbiri yok”. `cad.sources.edit`'in bağlaması masaüstünde iş olarak okuma kopyasında (`sources::edit_job`:
  zarfsız, protokolün özeti yok; adımları `BIND_STEPS`, `Steps::at` durmayı sorar, durdurulan `cancelled`), yaması tek geri
  alma adımı. Pencere hemen kapanır; köşede tablo, adım, yaklaşık satır, yumuşak çubuk ve Durdur (`exchange/binding.rs`,
  panel 0,15 s'den sonra); sürerken çizim düzenleme almaz, Esc durdurur. Veritabanı tabloları hep iş parçacığında (kataloğun
  tahmini eski olabilir), GeoPackage'ın 2 000 satırdan az tabloları hemen. Taban (`base::kept_of`) ve satırların nesneye
  çevrilmesi (`table_of_rows`) iş parçacıklarında, nesneler taşınır (`take_in_project`). 50 000 satırda 3,05 s arayüzde → 1,41 s
  arka planda, arayüzün payı 22 ms (`a_whole_table_binds_in_time`, `perf::bind`). Resimlerde bulunan: işin yaması çizime
  nesne ekleyince sıradaki yuva ilerlemiyordu (`Document::apply_patch`; görünüm yeni nesnelere gitmiyor, sonra çizilen nesne
  işinkinin yuvasını alırdı); Katmanlar'ın Öğe sütunu rozetleri ve en uzun sayıyı sayar (“50000” kesiliyordu).

- **Topoloji denetimi büyük çizimde donmaz (30 Ekim 2026; [ADR 0756](../../docs/adr/0756-topology-check-without-freezing.md)).**
  Sahibin sözü: “kilitlenme yerine yumuşak bir ilerleme çubuğu … iptal edilebilir şekilde”. Kuralların adayları paketli
  R-ağacından (`topology_rules::Boxes`: kutu sorgusu, sonra eski kesin test; bulgular bit bit aynı), Sarkan uç ve …
  ucunda olmalı en yakın aramayla, … içinde kalmalı örtünün birleşimini kurmadan: 10 000 parselde Sarkan uç 185 s → 0,15 s,
  içinde kalmalı 4,0 s → 0,09 s; 100 000 parselde her kural 2 s'nin altında (`topology_rules::timing`, `KENTOS_PERF_GRID`).
  `Watch` (ilerleme, ölçülemeyen adımın `stretch`'i, durma): `check_watched`, `recheck_watched`, `run_watched`, komutun işi
  (`JobWatch`). Masaüstünde kuralların katmanlarında 2 000 nesneden çoğu okuma kopyasında `kentos-topoloji` iş
  parçacığında (`topology/running.rs`): dönen gösterge, yüzde, her karede yumuşayan çubuk, Durdur (hemen; son bulgular
  kalır); Düzelt, İstisna yap ve Değişenleri denetle aynı yoldan, cevap yalnız başladığı çizime.

- **Bağlı tablonun CHECK ve tekil kısıtları (30 Ekim 2026; [ADR0755](../../docs/adr/0755-bound-table-check-and-unique-constraints.md)).**
  Bağın `checks`'i (ad, SQL metni, sütunlar, `tableOnly`) ve `uniques`'i (sütunlar, `nullsEqual`), alanın `column.check`'i
  (KCAD 134 opt-in); bağlamada ve her okumada tablodan (GeoPackage `CREATE TABLE` metni ve `PRAGMA index_list`,
  `kentos_geopackage::constraints`; PostgreSQL `pg_constraint` ve kısıtsız tekil `pg_index`, `kentos_postgis::constraints`).
  CHECK kendi SQL'iyle ve SQL'in üç değerli anlamıyla sorulur (`kentos_forms::table_checks`: iki lehçe, SQLite'ın
  eğilimleri, kesin ondalıkla kayan sayının uyuşması); KentOS yalnız tablonun reddedeceğini reddeder, bilinmez geçer;
  `Judged` bütünüyle, kısmen, yalnız tablo. Bozulan CHECK `rule_broken` (Türkçe cümlesiyle; formda `form_layer_rule`),
  tekil kısıt `not_unique` (`checks::table_unique_fit`, `Prepared::with_table`). Tek sütunlu IN listesi alanın değer
  listesi, `numeric(p, s)` ondalık alanın ölçeği. Tablonun reddi `source_check`, `source_unique`, `source_reference`,
  `source_not_null` (SQLSTATE ve SQLite iletisinden), okunamayan kısıt `constraints_unread`. Alanlar'da “Tablonun
  kısıtları”. 59 durum ve 183 kayıt SQLite ile PostgreSQL'in kendi cevabıyla (`table_checks_cases.py`), 25 komut durumu
  (`source_constraints_cases.py`), PostGIS'te `muhasebe.fis`.

- **Bağlı tablonun hesaplanan ve kimlik sütunları (30 Ekim 2026; [ADR0754](../../docs/adr/0754-bound-table-generated-and-identity-columns.md)).**
  Tablonun kendisinin yaptığı değer sütunun varsayılanının yerinde, DDL'in yan tümcesiyle (`kentos_geopackage::made`,
  `Making`): `GENERATED ALWAYS AS (…) STORED|VIRTUAL`, `GENERATED ALWAYS AS IDENTITY`, `GENERATED BY DEFAULT AS IDENTITY`;
  alanın `column.made`'ine geçer (şema değişmez; `FieldColumn::making`, `ColumnMade`, `LayerField::made_always`). GeoPackage
  `PRAGMA table_xinfo` ve CREATE metninden (`generation_of`), PostgreSQL `attidentity`, `attgenerated` (`attributes_sql`,
  sürüme göre). Hesaplanan ve ALWAYS kimlik hiç yazılmaz: UPDATE kurmaz, INSERT adlandırmaz, ikisinde de tablodan geri
  okunur ve aynı adımda nesneye geçer (`Written.refreshed`, `Edited.refreshed`, `take_filled`: NULL kaldırır). Çizimde var
  olan kaydın değeri değişmez: `attribute_generated` (`checks::made_fit`; `cad.entities.set`, `cad.fields.write`,
  `cad.forms.submit`). Formda salt okunur ve “Veritabanı hesaplar: …”, Öznitelikler ve tablonun hücresi düzenlenmez, Alanlar
  söyler. PostGIS testleri sırayla koşar. 26 ortak durum (`source_generated_cases.py`), PostGIS'te sahibinkine benzeyen
  `muhasebe.hesap_plani`.

- **Bağlı tablonun yabancı anahtarları ve veritabanının verdiği değerler (30 Ekim 2026; [ADR0753](../../docs/adr/0753-bound-table-foreign-keys-and-made-defaults.md)).**
  Alanın `column`'u (KCAD 133 opt-in): `made` (tablonun yeni satıra verdiği değerin SQL'i, `now()`, `uuidv7()`) ve `refers`
  (yabancı anahtarın tablosu, sütunu, etiket sütunu). Bağlama ve okuma (`sources::references`) tek sütunlu anahtarı
  (`PRAGMA foreign_key_list`, `pg_constraint`) alanın değer listesi yapar: başvurulan satırlar, en çok 10 000, etiket adı
  tanınan (`ad`, `adi`, `name` …) ya da ilk metin sütunu (`provider::label_column`), aynı etiket “(kod)” ile ayrılır, doğal
  sırada; her okuma yeniler, anahtar kalkınca liste kalkar, alanın kendi listesi kalır; eksik liste `reference_values_missing`.
  Formun yeni kaydında “Veritabanı verir: …”, Alanlar'da sütunun sözü, gövdesi alçak pencerede kayar. `field_problem`'in tekrar
  denetimi doğrusal. 24 ortak durum (`source_references_cases.py`), PostGIS'te sahibinkine benzeyen tablolar.

- **Yeni kaydın varsayılanları her yolda aynı sırayla (30 Ekim 2026; [ADR0752](../../docs/adr/0752-new-record-defaults-everywhere.md)).**
  Verilen değer, formun düz varsayılanı, alt türün ve alanın varsayılanı (formda olmayan alanlar da; formun seçtiği alt
  türle), formun ifadesi (önce dolanları okur), ifade boş ya da bekliyorsa alanınki. Kural tek yerde
  (`kentos_commands::new_record_defaults`); formun oturumu (`Prepared::complete`) ve çizim komutları
  (`checks::new_defaults`, kuralları uygulanan formun düz varsayılanı `Document::form_defaults` ile önce) onu kullanır.
  Önizleme yeni kayıtta katmanın varsayılanlarını gösterir; `cad.forms.validate`'in `defaults`'u komutun yazacağını verir.
  47 ortak durum (`form_defaults_cases.py`), alt tür ve bileşim durumları ikizlerle yeniden yazıldı.

- **Formda bileşenin ikonu, iki sütun, saat dilimli tarihin seçicisi (30 Ekim 2026; [ADR0751](../../docs/adr/0751-forms-widget-icons-columns-and-instants.md)).**
  Tasarımcının ağacında ve Öğe türü listesinde her alan kaydın göstereceği bileşenin ikonuyla (`widget_glyph`; tür
  tarihi saatten, büyük sayıyı metinden, JSON'u ve baytları ayırır; yeni ikonlar `designer_view::glyphs`). Formla
  düzenle'de ardışık alanlar sayfa yazı boyuyla büyüyen 880 pikseli geçince iki sütuna akar (`TWO_COLUMNS`, KentOS UI
  `Responsive`; sıra ve Tab aynı, önizleme ve alt panel tek sütun). Saat dilimli tarih (`instant`) tarih ve saat
  seçicisiyle, değerin dilimi korunur, boşsa cihazınki (`instant_parts`, `instant_text`); seçicilerin “Şimdi”si
  değerin diliminde ya da cihazın saatinde (`now_at`, `device_now`; önceden UTC). Resimler `district_form_screens`.

- **Bağlı tablonun zorunlu ve varsayılanlı sütunları (30 Ekim 2026; [ADR0750](../../docs/adr/0750-bound-table-not-null-and-defaults.md)).**
  Sütun alan olurken (`geopackage::field_of`) NOT NULL ve varsayılansız sütun zorunlu, sabit varsayılan
  (`literal_default`: tırnaklı metin, sayı, true/false, SQLite'ın 0/1'i) alanın varsayılanı; hesaplanan (`now()`,
  `uuidv7()`) alana konmaz. Tablodan okuma kuralları var olan alanlara katar, kaldırmaz. Yeni satırın boş değeri
  varsayılanlı sütunda tablonun (`gpkg::left_to_default`; PostgreSQL'de `DEFAULT`, GeoPackage'ta sütun listesinden çıkar),
  döndürdüğü değer aynı adımda nesnede (`Edited.filled`, `Inserted.filled`, `sources::take_filled`). NOT NULL'u boş
  bırakan yazma `source_not_null` (planda da). `gpkg_extensions` yoksa açılır (`ensure_extensions`). 21 ortak durum
  (`source_defaults_cases.py`), PostGIS'te sahibinkine benzeyen tablo (`postgis_cases.py --only a_new_row_takes`).

- **Web katmanına ara (sahibin kesin kararı, 12 Ekim 2026; [ADR 0228](../../docs/adr/0228-web-pause-desktop-and-cloud-first.md)).**
  - Web'in son hâli **`1aad00d0`**'dır. Bundan sonra maddeler yalnız masaüstünde ve gerektiğinde bulutta (`kentosd`), Python'da ve
    MCP'de yapılır.
  - `apps/web/`'e yeni özellik yazılmaz. Web'in denetimleri (typecheck, Vitest, build, e2e, `e2e:interaction`, resimler, `pnpm inventory`)
    madde takımında koşmaz; `docs/inventory/web.*` `1aad00d0`'daki hâliyle donar.
  - Web'e masaüstü ve bulut tamamen bitince, sahibin sözüyle dönülür. Geri dönüşün planı TODOS.md §0.2 “Web'e ertelenenler”dir: yalnız
    masaüstünde biten her madde oraya satırını yazar.
  - Aynen sürenler:
    - ortak çekirdek (`crates/shared/*`) ve sözleşmeler (TS türleri ve katalog üretilmeye devam eder);
    - bağımsız Python başvuruları;
    - ortak fixture'lar ve etkileşim izleri (masaüstünde oynatılır);
    - WASM bağlayıcıları yalnız derlenir, yeni işleve bağlayıcı yazılmaz.
  - Yeni komutların arayüz kaydı (ad, ikon, açıklama, kısayol) web'in envanteri yerine `catalog/v1/additions.json`'dadır
    (ilk tüketicisi `GIS-40`); şeritteki yeri masaüstünün şerididir: `catalog/v1/ribbon.json` (`scripts/ui/ribbon.py`, ADR 0622).
  - Kod, ileride mobil (önce görüntüleme) ve web eklenecekmiş gibi modüler kalır:
    - hesap `crates/shared`'te;
    - arayüzden bağımsız uygulama katmanı `crates/native`'te (Iced, wgpu ve pencere bilmez; `pnpm arch:deps` zorlar);
    - çizim hattı `crates/render/wgpu`'da;
    - Iced yalnız `crates/ui`'da ve kabuklarda. Masaüstü kabuğu incedir: sunum olmayan iş `crates/native`'e ya da `crates/shared`'e yazılır.
