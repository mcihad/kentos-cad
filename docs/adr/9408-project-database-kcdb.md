# ADR 9408: Proje veritabanı `.kcdb`: aynı proje bir SQLite dosyası olarak; `.kcad` olduğu gibi kalır

- **Durum:** kabul (2026-12-09). Sahibin isteği (9 Aralık 2026): projenin `.kcad`'in yanında “SQLite formatında” da
  kaydedilebilmesi; “ileride belki içine tablo oluşturmamız gerekebilir, veri eklememiz gerekebilir”, özellikle imar
  planı projelerinde mülkiyet ve benzeri veri için. Uzantı farklı olacak; standardı, veri yapısını ve şemayı KentOS
  belirler. Dal `sqlite-proje-dosyasi`.
- **Kural:** CLAUDE.md §7 ve §23 (veri doğruluğu, sessiz kayıp yok), §13 (özel veritabanı motoru tasarlanmaz), §25
  kural 5 (saklama modeli proje türündendir); TODOS.md'nin kesin dosya sınırı (`.kcad`'e veritabanı görevi verilmez).
- **İlgili:** [ADR 0011](0011-kcad-binary-snapshot.md) (`.kcad` anlık görüntüdür), [ADR 0025](0025-kcad-v2-encoding.md)
  (KCAD v2), [ADR 9404](9404-kcad-schema-frozen.md) (şema donuk, adlı zorunlu uzantılar),
  [ADR 0502](0502-geopackage.md) ve [ADR 9116](9116-geopackage-opened-as-a-project.md) (GeoPackage),
  [ADR 9107](9107-project-in-a-source.md) (proje bir veri kaynağında), [ADR 0031](0031-cloud-file-projects.md)
  (bulutta dosya revizyonları).
- **Şartname:** [docs/specs/kcdb-v1.md](../specs/kcdb-v1.md). **Kodek:** `crates/native/kcdb` (`kentos-kcdb`).
  **Bağımsız araç:** `tools/kcdb/kcdb.py`. **Örnekler:** `fixtures/kcdb/v1`.
- **`.kcad`:** bayt düzeni, şeması ve okuyucusu değişmez. **Sözleşme:** değişmez. **Bağımlılık:** yeni dış kitaplık
  yok; `rusqlite` (SQLite'ı içinde derler) çalışma alanında GeoPackage için zaten vardır.

## Bağlam

- `.kcad` projenin anlık görüntüsüdür (ADR 0011): tek bir kodlanmış yük. İçine tablo eklenemez, satırı sorgulanamaz.
  TODOS.md bu sınırı kesin koyar ve bu karar onu değiştirmez.
- İmar planı projelerinde parselin malikleri, hisseleri, plan kararları gibi veri proje dosyasıyla birlikte
  taşınacaktır. Bu veri çizimin parçası değildir. Çizimin sözleşmesi donuktur (ADR 9404): her yeni tablo onun içine
  bir uzantı olarak girmemelidir.
- CBS projesinin verisi zaten veritabanındadır (CLAUDE.md §25 kural 5). Proje bir GeoPackage'ın `kentos_projects`
  tablosunda tek bir `.kcad` blob'u olarak da saklanabilir (ADR 9107). İkisi de “projenin kendisi satırlarda olsun,
  yanına kendi tablolarımızı koyalım” isteğini karşılamaz.

## Araştırma

- **SQLite uygulama dosya biçimi olarak**
  ([SQLite As An Application File Format](https://www.sqlite.org/appfileformat.html)): SQLite'ın kendi belgesi,
  uygulamanın belgesini bir SQLite veritabanı olarak yazmayı önerir:
  - tek dosyadır, platformdan bağımsızdır;
  - yazımı işlemseldir (atomik);
  - içeriği SQL'le ve başka araçlarla okunur;
  - yeni tablolarla genişletilebilir.
- **Kimlik** ([dosya başlığı](https://www.sqlite.org/fileformat2.html#the_database_header),
  [pragma application_id](https://www.sqlite.org/pragma.html#pragma_application_id),
  [pragma user_version](https://www.sqlite.org/pragma.html#pragma_user_version)):
  - Başlığın 68. baytındaki `application_id` uygulamaya ayrılmıştır. SQLite'ı dosya biçimi olarak kullanan uygulamanın
    ona kendine özgü bir sayı yazması önerilir: `file(1)` gibi araçlar dosyayı “SQLite veritabanı” değil, o uygulamanın
    dosyası diye tanır.
  - 60. bayttaki `user_version` da uygulamanındır.
- **Güvenilmez dosya** ([security](https://www.sqlite.org/security.html),
  [sqlite3_deserialize](https://www.sqlite.org/c3ref/deserialize.html)):
  - Başkasından gelen veritabanı için `PRAGMA trusted_schema=OFF` önerilen seçeneklerdendir;
    `PRAGMA cell_size_check=ON` ek bir savunmadır; dosya okunmadan önce denetlenebilir (`quick_check`).
  - Bellekteki baytlar `sqlite3_deserialize` ile açılır. WAL kipindeki dosya böyle açılmaz: başlığın 18. ve 19.
    baytları 1 yapılınca geri alma günlüğü kipinde açılır.
- **Sorgulanabilir JSON:**
  - Üretilmiş sütunlar 3.31.0'dan beri vardır ([gencol](https://www.sqlite.org/gencol.html)).
  - `json_valid` ve `json_extract` JSON işlevleridir ([json1](https://www.sqlite.org/json1.html)).
  - Nesnenin tanımı JSON olarak kalırken türü ve katmanı sütun diye sorgulanır.
- **Satır numarası kalıcı değildir:** `VACUUM` satır numaralarını değiştirebilir
  ([vacuum](https://www.sqlite.org/lang_vacuum.html)). Kendi tabloları nesneye kalıcı kimliğiyle (`uid`) bağlanır.
- **MIME türü:** `application/vnd.sqlite3` IANA'da 12 Şubat 2018'de SQLite veritabanı dosyası için kaydedildi
  ([IANA](https://www.iana.org/assignments/media-types/application/vnd.sqlite3)).
- **GeoPackage** ([OGC GeoPackage 1.4](https://www.geopackage.org/spec140/index.html)):
  - `application_id`'ye `GPKG`, `user_version`'a sürümünü yazar.
  - Uzantıları `gpkg_extensions` tablosunda listeler ([uzantı düzeni](https://www.geopackage.org/spec140/index.html#extension_mechanism)).
    Kapsam `read-write` ya da `write-only`'dir: uzantıyı tanımayan okuyucu ilkinde durur, ikincisinde okur.
  - KCDB'nin `application_id`'si ve `kcdb_extensions`'ı bu düzendir.

## Seçenekler

1. **`.kcad`'i SQLite'a taşımak.** Reddedildi: TODOS.md'nin kesin sınırı ve ADR 0011. Var olan dosyalar, iki bağımsız
   okuyucu ve bulut revizyonları KCAD v2'dir.
2. **Projeyi bir GeoPackage'ın içinde taşımak** (ADR 9107'nin `kentos_projects` tablosu ya da GeoPackage'ın kendisi
   proje dosyası). Reddedildi:
   - Dosyanın kimliği `GPKG` olur. CBS programları onu veri diye açar; KentOS da GeoPackage'ı veri ya da CBS projesi
     olarak açar (ADR 0502, 9116). Bir dosya türünün iki anlamı olurdu.
   - GeoPackage'ın zorunlu tabloları (koordinat sistemleri, içerik listesi) bir CAD çizimine anlamsız yük olurdu.
3. **`.kcad` baytlarını bir SQLite tablosunda tek blob olarak saklamak.** En kısa yol; kendi tabloları da olurdu.
   Reddedildi:
   - Çizim sorgulanamaz: katman ve nesne satır değildir.
   - Kendi tablosu nesneye satırla bağlanamaz.
   - SQL araçları yalnız bir blob görür. Sahibin isteği projenin “SQLite içerisinde yazılabilmesi”dir.
4. **KCDB: çizim satırlarda, bütünlüğü `.kcad`'e bağlı (seçilen).** Katman, nesne ve blok birer satırdır; tanımları
   sözleşmenin JSON'udur ve üretilmiş sütunlarla sorgulanır. Dosya çizimin `.kcad` baytlarının özetini taşır. Okuyucu
   satırlardan kurduğu çizimi o baytlara çevirip karşılaştırır ve onları `.kcad` okuyucusuyla açar.

## Karar

1. **`.kcdb` aynı projenin ikinci kodlamasıdır.**
   - Biçim: KCDB v1, `kentos.kcdb`, `application_id` `0x4B434442` (“KCDB”), `user_version` 10000.
   - MIME `application/vnd.sqlite3`; Linux'ta `application/x-kentos-kcdb`.
   - Dosya içeriğinden tanınır (§3.1): `.kcad` adlı bir `.kcdb` de proje veritabanı olarak açılır.
   - `.kcad` olduğu gibi kalır: iki biçim de projenin dosyasıdır; saklama modeli değişmez (§25 kural 5).
2. **Çizim satırlardadır.**
   - Tablolar: `kcdb_meta`, `kcdb_document`, `kcdb_layers` (derinlik öncelikli ağaç), `kcdb_entities` (belge sırası,
     kalıcı `uid`), `kcdb_blocks`, `kcdb_extensions`.
   - `kcdb_` ön eki biçime ayrılmıştır.
   - Tanımlar sözleşmenin bugün yazdığı JSON'dur. Tür, katman ve ad sorgu için üretilmiş sütunlardır; ikinci bir kopya
     değildir.
3. **Çizim bir KCAD v2 çizimidir; ikinci bir çizim okuyucusu yoktur.**
   - Okuyucu satırlardan çizimi kurar ve KCAD v2 olarak kodlar.
   - Boyu, SHA-256'sı, zorunlu uzantıları ve en eski okuyucusu `kcdb_meta`'yla karşılaştırılır; tutmazsa
     `hash_mismatch`.
   - Sonuç o `.kcad` baytlarıdır. Program onları `.kcad` gibi açar: aynı denetimler, aynı belge.
   - Çizimin yeni alanı KCAD'in yolundan gelir (ADR 9404, `kcad_extensions`); KCDB'ye ayrıca bir şey eklenmez.
4. **Dosyanın kendi tabloları korunur.**
   - Adı `kcdb_` ile başlamayan her tablo, görünüm, indeks ve tetikleyici dosyanındır; KentOS onu okumaz.
   - Kaydet çizimin kendi dosyasının üzerine yalnız çizimin tablolarını siler ve yeniden yazar:
     - `DROP` ve `VACUUM` yoktur;
     - `foreign_keys = OFF`: hiçbir şey zincirleme silinmez;
     - `secure_delete = ON`: silinen çizim dosyada kalmaz.
   - Yazmak bir şeyi bozacaksa dosyaya dokunulmaz (`unwritable`), ileti projeyi başka adla kaydetmeyi söyler:
     - biçimin tablolarında tetikleyici ya da bir uzantı varsa;
     - yapı bozuksa ya da dosya hasarlıysa;
     - dosyadaki bir kısıt çizimi kabul etmezse.
5. **Kaydetme kuralı.**
   - Kaydet, belgenin kendi dosyası proje veritabanıysa (adı ne olursa olsun) proje veritabanı yazar ve kendi
     tablolarını korur.
   - Başka durumda `.kcdb` adı yeni bir proje veritabanı, öbür adlar `.kcad` yazar.
   - Farklı kaydet başka bir dosyanın üzerine yazarken o dosyayı bütünüyle değiştirir.
   - Farklı kaydet penceresi biçimi seçtirir. Proje veritabanından açılan çizimde `.kcdb` önce gelir.
6. **Dosya güvenilmez girdidir.**
   - Okuyucu baytları bellekte açar: yanında günlük ya da WAL dosyası oluşmaz, kilit alınmaz.
   - `trusted_schema = OFF`, `cell_size_check = ON`, `quick_check`.
   - Sınır 1 GiB (`.kcad` yükününkiyle aynı). WAL başlığı son denetim noktası olarak okunur.
   - Her ret bir koddur (şartname §10) ve Türkçe iletisi nedenini ve ne yapılacağını söyler.
7. **Kurtar yalnız `.kcad` içindir.** Proje veritabanı verilince Kurtar ne yapılacağını söyler: açılıyorsa Farklı
   kaydet ile `.kcad`, açılmıyorsa son yedek.
8. **Bağımsız uygulama.**
   - `tools/kcdb/kcdb.py` yalnız Python'un standart kitaplığıyla şartnameden yazıldı. Çizimin bütünlüğünü bağımsız
     KCAD yazıcısıyla (`scripts/fixtures/kcad_v2_reference.py`) denetler.
   - `scripts/fixtures/kcdb_v1_reference.py` örnekleri yazar; `--check` onları satır satır karşılaştırır ve okur.
   - Rust ve Python her örnekte aynı sonucu verir. Rust yazıcısı aynı çizimlerden aynı tabloları ve satırları yazar.
   - `kentos/` KentOS'un kendi yazıcısının dosyasını tutar; bağımsız okuyucu onu da okur.

## Sonuçlar

- Kaydet ve Farklı kaydet `.kcdb` yazar, Aç onu okur:
  - dört modülde, başsız konakta, Python'da ve MCP'de;
  - masaüstünün açılış ve kayıt ilerlemesi aşamalarıyla (tablolar, eşleştirme).
- İmar planının mülkiyet tablosu gibi veri bugün dosyanın kendi tablosu olarak eklenebilir (şartname §7.1); KentOS
  onu korur ama göstermez, düzenlemez. Bu tablolar için arayüz ve komut, verinin işi geldiğinde ayrı bir kararla
  yapılır.
- **Bulut (v1'de yok):** Buluta kaydet çizimi `.kcad` revizyonu olarak yükler (ADR 0031). Dosyanın kendi tabloları
  yüklenmez; yerel `.kcdb`'de kalır. Bulutta kendi tabloları taşımak ayrı bir karardır.
- `application_id` SQLite'ın atanmış kimlikler listesine bildirilmedi. Çakışma olasılığı düşüktür; okuyucu yine de
  çizimi özetle doğrular.
- Biçimde bir değişiklik şu dosyalarla birlikte yapılır (tarif §9.7):
  - şartname;
  - örnekler ve üreteci;
  - Rust kodeği;
  - bağımsız araç.

## Sınama

- `cargo test -p kentos-kcdb`: 27 sınama.
  - Gidiş-dönüş: `fixtures/kcad/v2`'nin her geçerli çizimi.
  - Yeniden yazma: kendi tabloları, uzantılar, tetikleyiciler.
  - Retler: her kod.
  - Örnekler: `expected.json`'daki 39 dosya; Rust yazıcısının satırları bağımsız yazıcınınkiyle aynı.
- `kentos-headless`: `.kcdb` adı proje veritabanı yazar ve aynı çizime açılır; kendi dosyasına Kaydet kendi
  tablolarını korur, adı ne olursa olsun; başka dosyanın üzerine `.kcdb` yazmak onu bütünüyle değiştirir.
- `kentos-desktop`: kayıt ve açılış aşamaları, durdurulan kayıt önceki dosyayı bırakır, başka programın veritabanı
  ne olduğuyla reddedilir.
- `python3 scripts/fixtures/kcdb_v1_reference.py --check`: Python 3.11, 3.12 ve 3.15 ile, SQLite 3.53 ve 3.54 ile.
  Bir sürümün yazdığı örnek öbürünün ürettiğiyle satır satır aynıdır.
- Rust'ın 53 ret ve kabul durumu bağımsız okuyucuda da aynı sonucu verir (Python ve Rust yazıcısının dosyalarında).
- `make guard` yeşil.

## Modül ve kanal tablosu

| İş | Mimari | Harita | Yol | CBS | MCP | Python | Eklenti | Yapay zekâ ajanı |
|---|---|---|---|---|---|---|---|---|
| `.kcdb` aç, kaydet | var: Aç, Kaydet, Farklı kaydet (biçim seçimi) | var | var | var | var: başsız konağın açma ve kaydetmesi | var: `Document` açma ve kaydetme, başsız konakla | yok: eklenti dosya açıp kaydetmez, kabuk yapar | yok: ajan açık belgede komutla çalışır, dosyayı kullanıcı kaydeder |
| Dosyanın kendi tabloları | var: korunur | var | var | var | var: aynı yazıcı | var: aynı yazıcı | yok | yok |
| Bulut | yok (v1): `.kcad` revizyonu yüklenir | yok | yok | yok | yok | yok | yok | yok |
