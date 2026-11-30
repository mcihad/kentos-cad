# ADR 0743: Ajan gizli alanla süzmez, hesaplamaz ve onu dosyaya yazmaz

- Durum: Kabul edildi (29 Ekim 2026)
- Madde: plan/gis.md CBS-38'in beşinci dilimi
- İlgili: [ADR 0738](0738-agent-veil-entry-pages-and-unreached-events.md) (ajanın okuduğu), [ADR 0638](0638-atlas-systems-clip-sources-and-withheld-fields.md) §5
  (`withheld`), [ADR 0443](0443-forms-reach-and-acceptance.md) §2 (`redact`), [ADR 0550](0550-one-reach-resolver.md) (erişim
  çözücüsü), [ADR 0414](0414-field-usage-and-renames.md) (ifadede alan adı)

## Bağlam

ADR 0738 ajanın cevaplarından gizli alanın değerlerini keser: MCP ve masaüstünün ajan bağlantısı `redact` ve
`withheld` alanların değerlerini `‹gizli›` yazar. Kalan iki yol açıktı:

- **Kâhin:** cevaptaki değer kesilse de çağrının kendisi değeri sorabilir. `Malik = 'Ali Yılmaz'` süzgeciyle sayıyı,
  `upper(Malik)` ile açık bir alana kopyayı, tekil `TC` alanına deneme yazısının reddiyle değerin varlığını öğrenir.
- **Dosya:** ajanın çağırdığı `file.export.*` dosyayı çizimden yazar; dosyada gizli alanların sütunu ve değerleri
  vardır.

Üreticilerin yolu (29 Ekim 2026'da okundu):

- Esri'nin hata kaydı BUG-000173430: bir harita servisinde gizlenen alan sorgunun WHERE koşulunda yine
  kullanılabiliyor; gizleme yalnız gösterimdir. Esri'nin önerdiği güvenli yol alanı hiç içermeyen bir görünüm
  (geodatabase view). <https://support.esri.com/en-us/bug/hidden-fields-in-a-map-service-can-still-be-used-in-the-bug-000173430>
- con terra security.manager NEXT, “Field restriction”: alan kısıtı (`reduced_fields`) alanı cevaptan da sorgudan da
  çıkarır; kısıtlı alanı anan sorgu reddedilir.
  <https://docs.conterra.de/en/securitymanager-next/latest/tutorials/basic/field-restriction.html>

KentOS ikisini birleştirir: alanı anan çağrı reddedilir, dosya alanı hiç tutmayan bir kopyadan yazılır.

## Karar

### 1. Gizli alanı anan çağrı reddedilir

Çizim bir alanı ajandan gizliyorsa (`kentos_headless::Veil`), ajanın her çağrısının girdisi çalışmadan önce
yürünür (`Veil::named_in`). Girdi kendi sırasıyla gezilir (nesnenin anahtarları bayt sırasıyla, dizinin öğeleri
sırayla) ve ilk bulunan yer söylenir:

- gizli alanın adı olan anahtar alanı anar, nerede olursa olsun (öznitelik haritasının anahtarı da: ajan gizli alana
  yazmaz; tekil alanın reddi değerin varlığını söylerdi);
- çağrının yazdığı metinler (`attrs`, `values`, `value`, `text`, `content`, `note`, `notes`, `comment`, `path`
  altındakiler) içeriktir, okunmaz; altlarında yalnız anahtarlara bakılır;
- başka her metin alanı anar: alanın adının kendisiyse, `{…}` içeren bir şablonun ifadeleri alanı okuyorsa ya da bir
  ifade olarak alanı okuyorsa (ADR 0414'ün `fields_of`'u: köşeli ad ya da çağrılmayan ve anahtar sözcük olmayan
  sözcük; tırnaktaki metin, sayı, `$` ve `@` adları ve açıklamalar okumaz).

Ret `hidden_field`, yolu `input.<yer>` ve sözü alanın adıyla ve yerle. Kural ajan komutun ne yaptığını bilmeden
uygulanır: okuyan, hesaplayan ve yazan komut aynıdır.

### 2. Ajanın dosyası gizli alansız bir kopyadan

Ajanın çağırdığı dosya komutu (`FILE_COMMANDS`: DXF, PDF, GeoPackage, Shapefile, CSV, … ve iş olarak da) çağrının
denetimini (beklentiler, istek kimliği) çizimin kendisinde yapar; dosyayı ise
`Document::reading_copy_without(names)`'ten yazar: gizli alanların değerleri her nesneden, tanımları her katmandan
çıkarılmış okuma kopyası. Etiket şablonları ve ifadeler kopyada boş okur. Çağrının satırı çizimin kendi kaydına düşer.

### 3. İşlem sonucu dosyaya yazılmaz

`cad.processing.run` ve `.batch`'in `sink`'i girdilerin özniteliklerini dosyaya taşır; çizim alan gizliyorsa ajanın
`sink`'li çağrısı `hidden_field_sink` ile reddedilir. Sonuç çizime yazılabilir (aynı ad orada da gizlidir), dosya
Dışa aktar komutlarıyla verilir (§2).

### 4. Yerler

Tek giriş `dispatch::call_envelope_for_agent` ve `Jobs::start_for_agent`; masaüstünün ajan bağlantısı
(`rpc::call_for_agent`: `call`, `run`, `start`) ve MCP (`Session::call_for_agent`, `drawing.job.start`) onları
çağırır. Konsolun Python'u çizimin sahibidir: kural ona uygulanmaz (ADR 0550 §3).

## Doğrulama

- `python3 scripts/fixtures/agent_oracle_cases.py --check`: 30 ortak durum, KentOS kodu olmadan (kendi ifade
  sözcükleyicisi); `cargo test -p kentos-headless --lib veil` aynı dosyayı okur.
- `cargo test -p kentos-mcp --test agent_veil`: ilk yazılan, sonra gizlenen alanla iki test; gizli alana yazma,
  ifadeyle okuma ve köşeli ad reddedilir, tırnaktaki ad çalışır, `sink`'li işlem reddedilir, CSV doğrudan ve iş olarak
  gizli sütunsuz yazılır, çağrısı kayıtta.
- `cargo test -p kentos-desktop --bin kentos-cad python::tests::an_agent`: masaüstünün ajan bağlantısında aynı ret.

## Sonuçlar

- Yeni ret kodları `hidden_field`, `hidden_field_sink` (`codes.rs`); yeni dosya alanı, komut ya da arayüz yok.
- Ajan gizli alanın tanımını da değiştiremez (`cad.layers.edit`'in alan listesi, formun öğesi onu anar): alanın
  tanımı ve değerleri çizimin sahibinindir.
- Çizimi gizli alan tutmayan ajan için hiçbir şey değişmez.

### 5. Yazı ve tablonun sözcükleri (30 Kasım 2026, CBS-38'in altıncı dilimi)

**Bulgu.** §1–§4 ve ADR 0738 değeri öznitelik haritasında ve tırnak içinde kesiyordu. Değeri yazı olarak taşıyan
nesnelerde kesmiyordu: alanlı yazı (bağlı aralığın değeri yazının metnindedir), çizelge hücresi ve Etiketleri yazıya
çevir'in yazısı. Ajan nesne sayfasında `“Malik: Ali Yılmaz”`'ı okuyor, yazdırdığı DXF'te de buluyordu.

**Karar.**

- Çizimin yazısı ve tablosu (`kind` `text` ya da `table`) yazdığını sözcükle tutar. `text`'inde ve her `cells`
  hücresinde gizli alanın bir değeri bütün sözcük olarak geçiyorsa `‹gizli›` yazılır, tırnak içinde olsun olmasın.
  Kural “her alan gizli” kipinin kuralıdır (ADR 8057 §103): en az üç harf, en çok dört sözcük, önce en uzunu. Sözcük,
  harf ve rakamlardan oluşan bir dizidir: `Ali Yılmazlar` ne `Ali Yılmaz`'ı ne `Yılmaz`'ı tutar.
- Aynı kural ajanın dosyasının kopyasında da uygulanır (`Document::reading_copy_without`). Metni değişen yazı kopyada
  harf biçimlerini ve bağlı aralıklarını bırakır, çünkü onların yerlerini artık tutmaz. Dosyaya düz metin gider.
- Kural tek işlevdir (`kentos_domain::hide_words`); cevabı kesen ajan perdesi de, dosyanın kopyası da onu çağırır.
  `‹gizli›` de belge çekirdeğindedir; Python'un kesimi de aynı işareti kullanır. (§6'dan beri işlev ortak form
  çekirdeğindedir, `kentos_forms::hidden_words`; belge çekirdeği onu aynı adla verir.)
- Başka nesnelerin metni (bir çokgenin `text` diye bir alanı olsa bile) bu kurala girmez. Rastlantıyla aynı sözcükleri
  taşıyan bir yazı da kesilir (`Park` değeri `Park alanı`'nda). Gizlilik tamlıktan önce gelir.

**Doğrulama.**
- `python3 scripts/fixtures/agent_veil_cases.py --check`: 29 durum. Altısı yeni: yazıda değer, alanlı yazı ve tırnak,
  yazıya çevrilmiş etiket, sözcüğün parçası, çizelge hücreleri, yazı olmayan nesne. Yenilerin dördü eski kodda
  kırmızıydı.
- `cargo test -p kentos-mcp --test all agent_veil`: ajanın nesne sayfasında ve DXF'inde gizli değer yok, öbür
  sözcükler duruyor.
- `kentos-domain`'in `hide_words` sınaması.

### 6. Sunucunun kesilmiş kopyası ve önizlemesi (30 Kasım 2026, CBS-38'in sekizinci dilimi)

**Bulgu.** Sunucu, form tasarlamayan birine verdiği kopyada (ADR 0550 §3) işaretli alanı öznitelikten kesiyordu,
yazının ve tablonun sözcüklerinden kesmiyordu: görüntüleyenin indirdiği `.kcad`'de, dışa aktarma işinde ve önizlemede
`Sahibi: malik-0` duruyordu. Dosya projesinin önizlemesi ise revizyonu hiç kesmeden çiziyordu ve resmi revizyonla
genişlik adıyla saklıyordu: işaretli alan kopyası görüntüleyene verilmezken (`require_whole_copy`) değeri yazan yazı
resminde okunuyordu.

**Karar.**

- Kopyayı kesen tek işlev `form_guard::cut_all`'dur: her nesneyi `cut` ile keser, kesilen değerleri toplar, sonra
  çizimin yazılarında ve tablolarında §5'in kuralıyla saklar. Kural ve yazıya uygulanışı ortak form çekirdeğindedir
  (`kentos_forms::hidden_words::{hide_words, hide_in_entity}`); masaüstünün ajan kopyası da sunucu da onu çağırır.
- `snapshot::take`'in `Cut`'ı onu kullanır: projenin `.kcad`'i, dışa aktarma işi, veritabanı projesinin önizlemesi.
- Dosya projesinin önizlemesi, form tasarlamayana revizyonun kesilmiş kopyasından çizilir. Revizyon iki kez kesilir:
  projenin bugünkü formlarıyla ve dosyanın kendi formlarıyla. Dosyanın kaydı formlarını projenin satırına getirmez;
  hangisinde işaretli olursa olsun alan saklanır.
- Kesilmiş resim bütün resimden ayrı saklanır ve etiketlenir: adına ve ETag'ine kesimin damgasının SHA-256'sının ilk
  16 hanesi eklenir (`-k…`). Form tasarlayanın resmi eskisi gibi adlanır.
- Önbellekler: sunucu işlerinin önbellek anahtarı kesimin damgasını ve isteyeni zaten taşır (`jobs.rs` `cache_of`,
  `jobs/audit.rs`); önizleme resmi bu dilimle aynı ayrımı aldı. Kesilmeden saklanan başka sunucu önbelleği yok.
- Saklı kopyanın (kontrol noktası, dosya revizyonu) kesilerek verilmesi bu dilimde yok: kesilmiş bir revizyon
  düzenleme tabanı olup yeniden yüklenirse gizli değerler sessizce düşer. §7'de yapıldı.

**Doğrulama.**
- `cargo test -p kentos-application --test all project_reach::a_text_or_a_table_holding_a_marked_value_is_cut_in_the_copy_and_the_picture`:
  görüntüleyenin `.kcad`'inde ve resminde değer yok, öbür sözcükler duruyor; form tasarlayanınki bütün; iki resmin
  etiketi ayrı.
- `project_files::a_revisions_picture_is_cut_by_the_files_own_forms_for_who_does_not_design_them`: formu yalnız
  dosyanın içinde işaretli revizyonun resmi görüntüleyene kesik, ikinci istekte saklanan resim de kesik.
- İki sınama, yeni kesim kapatılınca kırmızı. Geçici PostGIS'te sunucu takımı (171), `kentos-forms`, `kentos-domain`,
  `kentos-headless`, `kentos-mcp` yeşil.

### 7. Saklı kopya kesilerek verilir, kesik tabandan kayıt yok (30 Kasım 2026, CBS-38'in dokuzuncu dilimi)

**Bulgu.** Bir alan işaretliyken form tasarlamayan biri dosya revizyonunu ve kontrol noktasını hiç indiremiyordu
(ADR 0550 §3'ün “sert ret”i): dosya projesinde görüntüleyen projeyi açamıyordu. Ret yalnız projenin satırındaki bugünkü
formlara bakıyordu; formu yalnız dosyanın içinde işaretli bir revizyon görüntüleyene bütün veriliyordu. Künyenin kişisel
bilgilerini taşıyan saklı kopya da İzleyici'ye reddediliyordu. Kesilmiş bir kopyayı vermenin tehlikesi şuydu: düzenleyici
onu açıp kaydederse, hiç görmediği değerler projeden silinir.

**Sahibin kararı (30 Kasım 2026: “Sen yap uygun olanları”):** önerilen yol. Kopya kesilerek ve işaretlenerek verilir,
masaüstü onu salt okunur açar, sunucu da kesik tabana dayanan kaydı reddeder.

**Karar.**

- Kural tek modüldedir (`kentos_application::stored_copy`). Form tasarlayan ve nesneleri yazabilen kişi saklı kopyayı
  yazıldığı gibi alır. Başkasına kopya kesilir:
  - bugünkü formların ya da kopyanın kendi formlarının işaretlediği alanlar çıkar (öznitelikten ve yazının, tablonun
    sözcüklerinden; `form_guard::cut_all`, §6);
  - nesneleri yazamayana künyenin kişisel bilgileri de çıkar (ADR 8100).
  Kesilecek bir şey yoksa kopya yine yazıldığı gibi verilir.
- Kesilmiş kopya `.kcad` olarak yeniden yazılır. ETag'i kendi baytlarının SHA-256'sıdır, `x-kentos-cut: 1` başlığını
  taşır. Aynı kişiye aynı biçimler altında aynı baytlar verilir; yarıda kalan indirme `Range` ile sürer.
- Bulut istemcisi (`kentos_cloud::Download::cut`, `is_listed`) kesik kopyayı listedeki SHA-256 ile değil, sunucunun
  ona verdiği etiketle denetler. Açılan proje (`Opened::cut`, masaüstünde `CloudSource::cut`) rol ne olursa olsun salt
  okunurdur. Bu, cihazdaki kopyadan çevrimdışı açılışta da böyledir (`Head::cut`). Açılışta neden söylenir. Kaydet
  buluta yazmaz ve nedenini söyler; Ayrı kopya olarak kaydet ve Farklı kaydet açıktır.
- Sunucu, `project.file.commit`'i, en yeni revizyonu kesik alacak kişiden reddeder (`stored_copy::refuse_cut_base`,
  403). Böyle bir kayıt gizli değerleri silerdi. Kural istemciye güvenmez: Python ya da başka bir istemci de kesik
  kopyayı geri yükleyemez. Bu projede revizyonu formları tasarlayanlar kaydeder. İlk revizyon tabansız olduğu için
  serbesttir.
- Çoğaltma, geri yükleme ve dönüştürme kesilmez, eskisi gibi reddedilir (`require_whole_copy`): bunlar yeni bir
  projenin tabanıdır ve değerler orada sonsuza dek eksik kalırdı.
- Önizleme aynı kesiciyi kullanır (§6). Resmin işaretine künyeyi görüp görmediği de girer.

**Modüller ve kanallar.** Saklı kopya dosya projesinindir: CAD modülleri (Mimari, Harita, Yol) ve CBS'nin dosyaya
saklanan projesi aynı yolu kullanır. Veritabanı projesinin kontrol noktası da aynı kurala tabidir. Masaüstü salt okunur
açar. Python ve MCP saklı kopya indirmez; yalnız veritabanı projesinin kesilmiş görüntüsünü okurlar (`snapshot`). Kayıt
reddi sunucudadır, her kanal için aynıdır.

**Doğrulama.**
- Sunucu, geçici PostGIS'te (`project_stored_copies`):
  - Görüntüleyen, formu yalnız dosyanın içinde işaretli revizyonu kesik alır: `Malik` yok, yazıda `‹gizli›`, SHA-256
    farklı, ikinci indirme aynı baytlar. Form tasarlayan yazıldığı gibi alır.
  - Düzenleyicinin kesik tabandan kaydı reddedilir, revizyon kıpırdamaz. Form tasarlayan kaydeder; işaret kalkınca
    düzenleyici de kaydeder. Bekçi kapatılınca bu sınama kırmızı.
- `project_reach`: kontrol noktası görüntüleyene kesik gelir. Bugün işaret kalksa da kontrol noktasının kendi formları
  hâlâ keser.
- `project_particulars`: künyeli kontrol noktası ve revizyon İzleyici'ye kişisel bilgisiz kesik gelir.
- `kentos-api`: kesik kopyanın yanıtı (kendi baytları, etiketi, `x-kentos-cut`, `Range`, 416). Dosya ve kontrol noktası
  sınamaları.
- `kentos-cloud`: kesik indirme işaretli gelir ve listelenen sayılır. Kesik açılış ve cihaz kopyası salt okunur.
- Masaüstü `cloud::` (170): kesik revizyon salt okunur açılır, Kaydet nedenini söyler.

### 8. Medya, kaynak, veri kümesi ve onay yetkileri (30 Kasım 2026, CBS-38'in onuncu dilimi)

**Sahibin kararı (30 Kasım 2026: “Sen yap uygun olanları”):** yetkiler ikinci bir izin sistemiyle kurulmaz. Ortak
çözücüye (`kentos_forms::reach`) yalnız bugün var olan ve açık bırakan iş eklenir; olmayan bir iş için yetki
uydurulmaz.

**Bulgu.** Kodda dört alanın durumu:
- **Medya:** Veri girişi, kapsamındaki kaydın bütün eklerini (fotoğraf, belge, adres; adları ve notlarıyla) okuyordu.
  Formunda ek öğesi olmasa da okuyordu; sayfa, kimlikle okuma, olay ve çakışma yolları eki kesmiyordu. Projenin kendi
  eklerinin listesini de (rapor, pafta, kaynak dosya adları) `project.read` ile görüyordu.
- **Kaynak:** doğrudan PostgreSQL ya da GeoPackage kaynağına kullanıcının kendi hesabıyla bağlanılır. Veritabanı
  rolünün yetkisi esastır: ret (SQLSTATE 42501) açıklamasıyla `Denied` olur (`data-postgis/src/connect.rs:56`,
  `postgis/src/lib.rs:702`). KentOS rolü veritabanının vermediği bir yazmayı açmaz. Eksik yok.
- **Veri kümesi ve katman:** bulut projesinde veri kümesi projenin katmanıdır. Veri girişinin katman düzeyi zaten
  çözücüdedir: canlı formu olan katman, bütün formları geri çekilmiş katman (hiçbir şey) ve hiç form bağlamayan
  katman (serbest). Eksik yok.
- **Onay:** portalın dosya adımları dışında kaydı onaylayan bir iş akışı yok. Portalınki kendi rollerindedir (ADR
  9000). Korunacak bir iş olmadığı için yetki de yazılmadı. Kayıt onayı geldiğinde çözücüye bir izin olarak girer.

**Karar (medya).**
- Veri girişi, canlı katmandaki kaydın eklerinden yalnız formlarının ek öğesinin kabul ettiğini okur. Bu, canlı bir
  formun son sürümündeki `attachments` öğesidir:
  - `any` her eki verir;
  - `photo` yalnız fotoğrafı verir;
  - `document` fotoğraf olmayanı (belge ve adres) verir.
- Kapalı katmanda hiçbir eki okumaz, form bağlamayan katmanda hepsini okur. Okuyucu ve form tasarlayan hepsini okur.
- Kural çözücüdedir (`Reach::reads_attachment`, `attachments`). Damgaya da girer, böylece önbellek ve işin
  `reach_changed`'i medya değişince de ayrılır. Sunucu kaydı okurken keser (`form_guard::projected`). Bu yol sayfayı,
  kimlikle okumayı, olayları ve çakışmanın kaydını kapsar.
- Veri girişi okuduğunu yazar (ADR 0411 §6). Okuduğu ekleri değiştirmeden geri gönderirse kaydın saklanan listesi
  sırasıyla korunur (`form_guard::merged`); okumadığı ekler düşmez. Listeyi değiştirirse, eskisi gibi “ekleri
  değişmez” reddi gelir.
- Projenin kendi eklerinin listesi Veri girişine kapalıdır (403, nedeniyle). İndirmeyi (`project.download`) zaten
  alamıyordu.

**Modüller ve kanallar.** Veri girişi rolü CBS'nin veritabanı projesindedir; CAD modüllerinin (Mimari, Harita, Yol)
dosya projesinde Veri girişi yoktur (ADR 0411 §5). Masaüstü, mobil, Python ve MCP kayıtları aynı sunucu yollarından
okur ve yazar; kesim ve koruma sunucudadır, kanal kendi hesabını yapmaz.

**Doğrulama.**
- `python3 scripts/fixtures/reach_cases.py --check`: 26 ortak durum, 7'si yeni. Ek öğesi yok, fotoğraf, belge, iki
  form, geri çekilmiş form, kapalı ve serbest katman, ek öğesini düşüren sonraki sürüm. Eski 19 durumun beklentisi
  değişmedi. Kural kapatılınca `kentos-forms`'un sınaması kırmızı.
- Sunucu, geçici PostGIS'te (`project_reach::a_veri_girisi_reads_attachments_through_an_attachments_item_and_its_write_keeps_the_rest`):
  - ek öğesi yokken Veri girişi eki okumaz, görüntüleyen ikisini de okur;
  - fotoğraf öğesiyle yalnız fotoğrafı okur;
  - okuduğu gibi yazdığında belge yerinde kalır, öznitelik yazılır;
  - projenin ek listesi ona 403'tür.
  Birleştirme kapatılınca bu sınama kırmızı. Sunucu takımı (174) yeşil.

## Kalan

- ~~Gizli alanın değerini zaten yazı olarak taşıyan nesneler (alanlı yazı, çizelge hücresi, Etiketleri yazıya çevir'in
  yazısı) kopyada da yazılarıyla kalır.~~ §5'te yapıldı (30 Kasım 2026).
- ~~Saklı kopyanın (kontrol noktası, dosya revizyonu) kesilmiş verilmesi.~~ §7'de yapıldı (30 Kasım 2026).
- Kayıt onayı: portalın dışında bir onay akışı yok (§8); gelince çözücüye izin olarak girer.
- İstemciye katmanın okunan alanlarıyla birlikte hangi ek türlerini okuduğunu söylemek (`FeatureLayer`); bugün
  kesilen ekin adı söylenmez.
- Form tasarlamayan düzenleyici, işaretli alanı olan dosya projesinde revizyon kaydedemez. Kaydedebilmesi için
  sunucunun kesik kopyadan gelen kaydı tabanla birleştirmesi gerekir (kalıcı kimlikle nesne, sözcükle yazı); bu
  yapılmadı.
- Sözcük olarak alan adını içeren serbest bir metin içerik anahtarları dışında yazılırsa (bir katmanın adı) yanlış
  ret verir; söz yeri ve alanı söyler.
