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
  düzenleme tabanı olup yeniden yüklenirse gizli değerler sessizce düşer. Sahibin kararını bekler (aşağıda Kalan).

**Doğrulama.**
- `cargo test -p kentos-application --test all project_reach::a_text_or_a_table_holding_a_marked_value_is_cut_in_the_copy_and_the_picture`:
  görüntüleyenin `.kcad`'inde ve resminde değer yok, öbür sözcükler duruyor; form tasarlayanınki bütün; iki resmin
  etiketi ayrı.
- `project_files::a_revisions_picture_is_cut_by_the_files_own_forms_for_who_does_not_design_them`: formu yalnız
  dosyanın içinde işaretli revizyonun resmi görüntüleyene kesik, ikinci istekte saklanan resim de kesik.
- İki sınama, yeni kesim kapatılınca kırmızı. Geçici PostGIS'te sunucu takımı (171), `kentos-forms`, `kentos-domain`,
  `kentos-headless`, `kentos-mcp` yeşil.

## Kalan

- ~~Gizli alanın değerini zaten yazı olarak taşıyan nesneler (alanlı yazı, çizelge hücresi, Etiketleri yazıya çevir'in
  yazısı) kopyada da yazılarıyla kalır.~~ §5'te yapıldı (30 Kasım 2026).
- Saklı kopyanın (kontrol noktası, dosya revizyonu) kesilmiş verilmesi: kesilmiş kopya düzenleme tabanı olursa
  gizli değerler yeniden yüklemede düşer. Seçenekler: kopyaya kesik işareti ve masaüstünde salt okunur açılış, ya da
  sunucunun kesik tabana dayanan kaydı reddetmesi. Sahibin kararı bekleniyor; bugün ret sürer (ADR 0550).
- Sözcük olarak alan adını içeren serbest bir metin içerik anahtarları dışında yazılırsa (bir katmanın adı) yanlış
  ret verir; söz yeri ve alanı söyler.
