# KCDB v1: KentOS proje veritabanı (`.kcdb`) şartnamesi

- **Sürüm:** 1.0 (`user_version` 10000).
- **Durum:** kabul edildi (2026-12-09, [ADR 9408](../adr/9408-project-database-kcdb.md)).
- **Dayandığı biçimler:** SQLite 3 veritabanı dosyası ([sqlite.org/fileformat2.html](https://www.sqlite.org/fileformat2.html));
  çizim [KCAD v2](kcad-v2.md) ile aynıdır.
- **Başvuru uygulamaları:** Rust `crates/native/kcdb` (`kentos-kcdb`); bağımsız Python aracı `tools/kcdb/kcdb.py`
  (yalnız standart kitaplık); örnekler `fixtures/kcdb/v1` ve `expected.json`.

Bu belgede **-meli/-malı** zorunluluk, **-abilir** serbestlik bildirir.

## 1. Kapsam

- `.kcdb`, `.kcad` ile **aynı projenin** SQLite 3 veritabanı olarak yazılmış biçimidir. Çizim biçimin tablolarındadır:
  her katman, nesne ve blok bir satırdır. Dosya, KentOS'un okumadığı ve koruduğu **kendi tablolarını** da taşıyabilir
  (§7): mülkiyet, imar kararı, envanter gibi.
- `.kcdb`'deki çizim bir KCAD v2 çizimidir. Dosya o çizimin `.kcad` baytlarının özetini ve boyunu söyler (§5). Okuyucu
  çizimi satırlardan kurar, `.kcad` olarak kodlar, özetle karşılaştırır ve çıkan baytları bir `.kcad`'i açtığı gibi
  açar (§8). Aynı çizimin `.kcad`'i ile `.kcdb`'si aynı belgeye açılır.
- `.kcad` olduğu gibi kalır: anlık görüntüdür, içinde veritabanı yoktur ([ADR 0011](../adr/0011-kcad-binary-snapshot.md)).
  `.kcdb` ayrı bir dosya biçimidir; ikisi de projenin dosyasıdır (CLAUDE.md §25 kural 5'in saklama modeli değişmez).
- **Uzantı** `.kcdb`. **MIME türü** `application/vnd.sqlite3` (IANA'da SQLite veritabanı dosyası için kayıtlı tür).
  Linux'ta paylaşılan MIME veritabanına `application/x-kentos-kcdb` olarak, `application/vnd.sqlite3`'ün alt sınıfı
  diye girer (`apps/desktop/packaging/linux/kentos-mime.xml`).
- `.kcdb` bir GeoPackage değildir: `application_id`'si başkadır (§3). KentOS bir GeoPackage'ı veri ya da CBS projesi
  olarak açar ([ADR 0502](../adr/0502-geopackage.md), [ADR 9116](../adr/9116-geopackage-opened-as-a-project.md)).
- Biçim uzantıdan değil **içerikten** tanınır (§3.1). `.kcad` adlı bir `.kcdb` de proje veritabanı olarak açılır ve
  öyle kaydedilir (§9.2).

## 2. Genel düzen

```
SQLite 3 veritabanı (başlık: §3)
├── kcdb_meta         biçim, sürümler, çizimin .kcad özeti            (§5)
├── kcdb_document     çizimin tablosu olmayan üyeleri, bir satırda bir üye (§6.1)
├── kcdb_layers       katman ağacı, bir satırda bir düğüm              (§6.2)
├── kcdb_entities     nesneler, bir satırda bir nesne                  (§6.3)
├── kcdb_blocks       blok tanımları, bir satırda bir blok             (§6.4)
├── kcdb_extensions   dosyanın uzantıları                              (§7.2)
└── …                 dosyanın kendi tabloları, görünümleri, indeksleri (§7.1)
```

`kcdb_` ön eki biçime ayrılmıştır. Biçimin bütün nesneleri (tablo, indeks, kısıt) bu ön ekle adlanır; başka adlı her
nesne dosyanındır.

## 3. Kimlik: SQLite başlığı

Başlık SQLite'ın veritabanı başlığıdır ([fileformat2 §1.3](https://www.sqlite.org/fileformat2.html#the_database_header));
tam sayıları büyük sonludur.

| Konum | Boy | Alan | Değer |
|---|---|---|---|
| 0 | 16 | imza | `"SQLite format 3\0"` |
| 18 | 1 | yazma sürümü | `1` (geri alma günlüğü). Okuyucu `2`'yi (WAL) de okur (§8 adım 4) |
| 19 | 1 | okuma sürümü | `1`; okuyucu `2`'yi de okur |
| 56 | 4 | metin kodlaması | `1` (UTF-8) |
| 60 | 4 | `user_version` | `MAJOR × 10000 + MINOR × 100`: 1.0 için `10000` |
| 68 | 4 | `application_id` | `0x4B434442` (ASCII `KCDB`) |

- `application_id` ve `user_version` SQLite'ın uygulamalara ayırdığı alanlardır
  ([pragma application_id](https://www.sqlite.org/pragma.html#pragma_application_id),
  [pragma user_version](https://www.sqlite.org/pragma.html#pragma_user_version)). Düzen GeoPackage'ınkidir: o da
  `application_id`'ye `GPKG`, `user_version`'a sürümünü yazar
  ([OGC GeoPackage 1.4](https://www.geopackage.org/spec140/index.html), dosya biçiminin gereksinimleri).
- Sayfa boyu yazıcının seçimidir. Yazıcı geri alma günlüğü kipinde ve UTF-8 yazar.
- Dosya en çok **1 GiB** (2³⁰ bayt) olabilir; okuyucu ve yazıcı daha büyüğünü reddeder (`too_large`). Bu sınır
  `.kcad` yükününkiyle aynıdır (kcad-v2 §3.4).

### 3.1 Tür koklama

| Koşul | Tür |
|---|---|
| dosya boş | `empty` |
| 100 bayttan kısa ya da imza yok | `foreign` |
| `application_id` `0x4B434442` | `kcdb` |
| `application_id` `0x47504B47` (`GPKG`), `0x47503130` (`GP10`) ya da `0x47503131` (`GP11`) | `geopackage` |
| başka bir `application_id` | `sqlite` |

Okuyucu yalnız `kcdb`'yi okur. Öbürleri `empty` ya da `not_kcdb`'dir; ileti dosyanın ne olduğunu söyler (GeoPackage'ın
Katman ekle ile açıldığını, başka bir programın veritabanı olduğunu).

## 4. Tablolar

Yeni dosyanın yazıcısı biçimin nesnelerini **tam olarak** şu deyimlerle, bu sırayla yapar. SQLite her deyimin metnini
`sqlite_schema`'da saklar; bağımsız yazıcı da aynı metni yazar.

```sql
CREATE TABLE kcdb_meta (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE kcdb_document (
  part TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL CHECK (json_valid(value))
) WITHOUT ROWID;
CREATE TABLE kcdb_layers (
  ord INTEGER PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  parent TEXT REFERENCES kcdb_layers (id),
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  name TEXT GENERATED ALWAYS AS (json_extract(definition, '$.name')) VIRTUAL,
  type TEXT GENERATED ALWAYS AS (json_extract(definition, '$.type')) VIRTUAL
);
CREATE TABLE kcdb_entities (
  ord INTEGER PRIMARY KEY,
  uid TEXT NOT NULL UNIQUE CHECK (length(uid) = 36),
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  kind TEXT GENERATED ALWAYS AS (json_extract(definition, '$.kind')) VIRTUAL,
  layer_id TEXT GENERATED ALWAYS AS (json_extract(definition, '$.layerId')) VIRTUAL
);
CREATE INDEX kcdb_entities_layer ON kcdb_entities (layer_id);
CREATE TABLE kcdb_blocks (
  ord INTEGER PRIMARY KEY,
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  name TEXT GENERATED ALWAYS AS (json_extract(definition, '$.name')) VIRTUAL
);
CREATE TABLE kcdb_extensions (
  table_name TEXT,
  column_name TEXT,
  extension_name TEXT NOT NULL,
  definition TEXT NOT NULL,
  scope TEXT NOT NULL CHECK (scope IN ('read-write', 'write-only')),
  CONSTRAINT kcdb_extensions_tce UNIQUE (table_name, column_name, extension_name)
);
```

- Üretilen sütunlar (`name`, `type`, `kind`, `layer_id`) yalnız sorgu içindir: tanımın JSON'undan okunurlar, ikinci bir
  kopya tutulmaz ([gencol](https://www.sqlite.org/gencol.html), [json1](https://www.sqlite.org/json1.html)). Yazıcı
  onlara yazmaz, okuyucu onları okumaz. `kcdb_entities_layer` bir katmanın nesnelerini tarama yapmadan bulur.
- `kcdb_meta` ile `kcdb_document` anahtarla aranır (`WITHOUT ROWID`).
- **Okuyucunun istediği yapı:** aşağıdaki her ad `sqlite_schema`'da `table` türünde, sanal olmayan
  (`CREATE VIRTUAL TABLE` değil) bir tablodur ve şu sütunları vardır (`pragma_table_xinfo`). Fazla sütun olabilir.
  Değilse `bad_schema`.

| Tablo | Okunan sütunlar |
|---|---|
| `kcdb_meta` | `key`, `value` |
| `kcdb_document` | `part`, `value` |
| `kcdb_layers` | `ord`, `id`, `parent`, `definition` |
| `kcdb_entities` | `ord`, `uid`, `definition` |
| `kcdb_blocks` | `ord`, `definition` |
| `kcdb_extensions` | `table_name`, `column_name`, `extension_name`, `definition`, `scope` |

## 5. `kcdb_meta`

Bir satırda bir anahtar. Değerler metindir. **Ondalık sayı** yalnız `0`–`9` hanelerinden oluşur: işaret, boşluk ya da
boş metin olmaz.

| Anahtar | Değer | Kural |
|---|---|---|
| `format` | `kentos.kcdb` | başkası `bad_value` |
| `version` | `BÜYÜK.KÜÇÜK`, iki ondalık sayı | yazıcının biçim sürümü: `1.0` |
| `min_reader` | `BÜYÜK.KÜÇÜK` | dosyayı doğru okuyan en eski okuyucu: `1.0` |
| `kcad_sha256` | 64 küçük onaltılık hane | çizimin `.kcad` baytlarının SHA-256'sı |
| `kcad_length` | ondalık sayı | o baytların sayısı |
| `kcad_extensions` | JSON ad dizisi | o baytların başlığındaki zorunlu uzantılar, başlıktaki sırasıyla (kcad-v2 §3.6.1); yoksa `[]` |
| `kcad_min_reader_minor` | ondalık sayı | o başlığın `minReaderMinor`'ı (kcad-v2 §3.2) |
| `written_by` | metin | yalnız bilgi: dosyayı yazan program. Okunmaz, olmayabilir |

- Zorunlu anahtarlardan biri yoksa `missing_meta`.
- `version`'ın ve `min_reader`'ın büyük sürümü `1` olmalı ve `min_reader`'ın küçük sürümü `version`'ınkinden büyük
  olmamalıdır; değilse `bad_value`. `min_reader`'ın küçük sürümü okuyucununkinden büyükse `newer_version`.
- `kcad_min_reader_minor` okuyucunun KCAD küçük sürümünden büyükse `newer_version`; `kcad_extensions`'ta okuyucunun
  tanımadığı bir ad varsa `unknown_extension` (KCAD okuyucusunun kendi kuralı: kcad-v2 §3.6).
- Okuyucu bilmediği anahtarı okumaz. Zaman damgası yazılmaz: aynı çizim aynı baytları verir.

## 6. Satırlar

Çizim, sözleşmenin bugün yazdığı JSON biçimindedir: `DocumentSnapshotV2`'nin camelCase JSON'u. Üyeleri ve değerleri
kcad-v2 §6'nın tanımıdır. Noktanın Z'si noktanın içindedir, `{x, y, z}` ([ADR 9407](../adr/9407-xyz-geometry.md) karar
16). Sözleşmenin okuduğu eski biçim (Z'ler yerlerin yanında: `z`, `zs`, `za`, `zb`; `fixtures/kcad/v2/*.json` böyledir)
okunur, yazılmaz.

### 6.1 `kcdb_document`

- Çizimin JSON'unun `layers`, `entities`, `uids` ve `blocks` dışındaki her üyesi bir satırdır: `part` üyenin adı,
  `value` değerinin JSON metni.
- Bilinen üyeler: `format`, `version`, `name`, `settings`, `origin`, `homeView`, `activeLayer`, `styles`, `projectId`,
  `migratedFrom`, `sheets`, `arrays`, `dimensionSets`, `casework`, `constraints`, `requests`.
- Sözleşmenin JSON'unda olmayan üye (boş dizi, boş küme, verilmemiş değer: kcad-v2 §6.2) satır olmaz. Değeri
  böyle olan (`[]`, `null`, boş küme) bir satır `bad_value`'dur.
- Okuyucu bilmediği bir `part`'ta durur: `unknown_part`. Bilinmeyen üye çizimin bir parçasıdır; atlanırsa çizim eksik
  açılırdı.

### 6.2 `kcdb_layers`

- Katman ağacının her düğümü (katman ve grup) bir satırdır, **derinlik öncelikli ön sırayla**: düğüm, sonra altındakiler
  sırasıyla, onların altındakiler onlardan hemen sonra.
- `ord` bu sıradır, yazıcıda 1'den başlar. `id` düğümün kimliği, `parent` üstündeki düğümün kimliği ya da üst düzeyde
  `NULL`. `definition` düğümün JSON nesnesidir, `id` ve `children` üyeleri **olmadan** (varsa `bad_value`).
- Okuyucu satırları `ord` sırasıyla okur. Her `parent` daha önce gelmiş bir satırın `id`'sidir; iki satır aynı `id`'yi
  taşımaz. Değilse `bad_value`. Düğümün `children`'ı, `parent`'ı o düğüm olan satırlardır, `ord` sırasıyla.

### 6.3 `kcdb_entities`

- Her nesne bir satırdır, **belge sırasıyla** (çizim sırası). `ord` 1'den başlar ve aralıksız artar: okuyucu `ord`
  sırasıyla k'ıncı satırda `ord = k` ister, değilse `bad_value`.
- `uid` nesnenin kalıcı kimliğidir (`uids` üyesinin k'ıncı öğesi; kcad-v2 §6.8): küçük harfli, tireli UUID metni,
  36 karakter. Başka yazım `bad_value`.
- `definition` nesnenin JSON nesnesidir, `id` üyesi **olmadan** (varsa `bad_value`). Okuyucu nesnenin `id`'sini
  `ord`'dan verir: bir `.kcad` okuyucusunun nesneleri numaraladığı gibi.
- Bir tanımın üyeleri sözleşmenindir (kcad-v2 §6). Sözleşmede olmayan bir üye çizimin parçası değildir: okuyucu onu
  ya yok sayar ya da `bad_value` ile reddeder; hiçbir okuyucu onu çizime katmaz. Açılan çizim her durumda dosyanın
  adını verdiği çizimdir (§8 adım 13).
- `ord` her kayıtta yeniden verilir; kalıcı olan `uid`'dir. Dosyanın kendi tabloları nesneye `uid` ile bağlanır (§7.1).

### 6.4 `kcdb_blocks`

Her blok tanımı bir satırdır, sırasıyla. `ord` 1'den başlar ve aralıksız artar (değilse `bad_value`); `definition`
bloğun JSON nesnesidir.

### 6.5 JSON metni

- Her değer UTF-8 JSON metnidir ([RFC 8259](https://www.rfc-editor.org/rfc/rfc8259)). Yazıcı biçimlendirmeyi ve üye
  sırasını seçebilir; okuyucu metni ayrıştırır, metinleri karşılaştırmaz. Bütünlük metnin değil çizimindir (§8 adım
  13).
- Sayılar sözleşmenin sayılarıdır: kesirli sayı geri okununca aynı binary64'ü veren metinle yazılır, tam sayı tam
  sayıyla.
- Biçimin sütunları metin (`TEXT`, UTF-8) tutar; `ord` tam sayıdır. `NULL` yalnız §4'ün izin verdiği yerdedir: üst
  düzey düğümün `parent`'ı, `kcdb_extensions`'ın `table_name`'i ve `column_name`'i. Başka türde değer (`BLOB`, sayı,
  `NULL`) ya da UTF-8 olmayan metin `bad_value`'dur.

## 7. Dosyanın kendi tabloları ve uzantılar

### 7.1 Kendi tabloları

- Adı `kcdb_` ile başlamayan her tablo, görünüm, indeks ve tetikleyici dosyanındır. KentOS onu okumaz; dosyayı yeniden
  yazarken olduğu gibi korur (§9.2).
- Kendi tablosu nesneye `kcdb_entities (uid)` ile bağlanır. Örnek, bir parselin malikleri:

```sql
CREATE TABLE parsel_malik (
  uid TEXT NOT NULL REFERENCES kcdb_entities (uid),
  malik TEXT NOT NULL,
  hisse TEXT
);
SELECT e.uid, e.kind, m.malik
  FROM kcdb_entities e JOIN parsel_malik m ON m.uid = e.uid
 WHERE e.layer_id = 'parsel';
```

- Yazıcı biçimin tablolarını yazarken başvuruları uygulatmaz (`PRAGMA foreign_keys = OFF`): silinen nesnenin
  satırları kendi tablosunda kalır, hiçbir şey zincirleme silinmez. Başvurunun tutarlılığı tablonun sahibinindir.

### 7.2 `kcdb_extensions`

- GeoPackage'ın `gpkg_extensions`'ının düzenidir ([OGC GeoPackage 1.4, 2.3](https://www.geopackage.org/spec140/index.html#extension_mechanism)):
  bir uzantı bir tabloya, bir sütuna ya da (ikisi de `NULL`) bütün dosyaya anlam verir. `definition` uzantının tanımını
  (belge adresi ya da metni) verir.
- `scope`:
  - `read-write`: uzantıyı tanımayan okuyucu dosyayı okumaz (`unknown_extension`).
  - `write-only`: tanımayan okuyucu okur; tanımayan yazıcı dosyanın üzerine yazmaz.
- KCDB 1.0 hiçbir uzantı tanımlamaz. 1.0 okuyucusu `write-only` dışındaki her satırda durur; 1.0 yazıcısı herhangi bir
  satır varken dosyanın üzerine yazmaz (`unwritable`): yazsaydı uzantının verisi yazılan çizime uymazdı.
- Uzantı adları `kentos.<konu>` biçimindedir; verilen ad başka anlama verilmez
  ([ADR 9404](../adr/9404-kcad-schema-frozen.md) karar 3).

## 8. Okuma

Okuyucu dosyanın baytlarını bellekte açar ([sqlite3_deserialize](https://www.sqlite.org/c3ref/deserialize.html)).
Diskteki dosyayı SQLite'a açtırmaz: yanında günlük ya da WAL dosyası oluşmaz, kilit alınmaz.

1. **Koklama** (§3.1): `kcdb` değilse `empty` ya da `not_kcdb`.
2. **Boy:** 1 GiB'tan büyükse `too_large`.
3. **Büyük sürüm:** `user_version / 10000` (tam sayı bölmesi) `1` değilse `unsupported_version`.
4. **Açma:** başlığın 18. ve 19. baytları `2` ise (WAL) `1` okunur: dosyanın baytları son denetim noktasıdır,
   yanında WAL dosyası yoktur. Dosya güvenilmez girdidir ([security](https://www.sqlite.org/security.html)):
   `PRAGMA trusted_schema = OFF` (şemadan yan etkili işlev çalışmaz), `PRAGMA cell_size_check = ON`.
5. **Sayfalar:** `PRAGMA quick_check` `ok` vermezse `damaged`. SQLite herhangi bir adımda dosyayı bozuk ya da
   veritabanı değil bulursa da `damaged`.
6. **Yapı** (§4): değilse `bad_schema`.
7. **Meta** (§5), şu sırayla: `format`, `version` ve `min_reader`, `kcad_min_reader_minor`, `kcad_extensions`,
   `kcad_sha256`, `kcad_length`. Kodlar §5'tedir.
8. **Uzantılar** (§7.2): `write-only` olmayan satır varsa `unknown_extension`.
9. **Üyeler** (§6.1).
10. **Katman ağacı** (§6.2).
11. **Nesneler** (§6.3).
12. **Bloklar** (§6.4).
13. **Bütünlük:** üyeler, ağaç, nesneler (`id`'leri `ord`), `uids` ve bloklar sözleşmenin geçerli bir çizimidir
    (değilse `bad_value`). Çizim KCAD v2 olarak kodlanır (2.0 yazıcısı gibi: kodeksiz, bayraksız, çizimin kullandığı
    zorunlu uzantılarla; kcad-v2 §3). Kodun boyu ve SHA-256'sı `kcad_length` ve `kcad_sha256`, başlığının zorunlu
    uzantıları ve `minReaderMinor`'ı `kcad_extensions` ve `kcad_min_reader_minor` olmalıdır. Tutmazsa
    `hash_mismatch`: dosya KentOS dışında değiştirilmiş, bozulmuş ya da bu okuyucunun bilmediği verilerle yazılmıştır.
    Uzantıları çizimden kuramayan bir okuyucu `kcad_extensions` ile kodlayabilir: uzantı listesi çizime uymazsa özet
    tutmaz, sonuç aynıdır.
14. **Sonuç** o `.kcad` baytlarıdır. Program onları bir `.kcad`'i açtığı gibi açar: aynı denetimler, aynı belge.
    KCAD okuyucusunun reddi kendi koduyla bildirilir (`kcad:<kod>`, kcad-v2 §9).

## 9. Yazma

### 9.1 Yeni dosya

1. Çizimin `.kcad` baytları yazılır ve geri okunarak doğrulanır (kcad-v2'nin yazıcısı). KCAD yazıcısının reddettiği
   çizimi KCDB yazıcısı da reddeder (`kcad:<kod>`).
2. Bellekte boş bir veritabanı: `PRAGMA application_id = 1262699586` (`0x4B434442`), `PRAGMA user_version = 10000`,
   §4'ün deyimleri.
3. Tek işlemde: `kcdb_meta` (§5), `kcdb_document` (§6.1), `kcdb_layers` (§6.2), `kcdb_entities` (§6.3),
   `kcdb_blocks` (§6.4). Çizimde iki katman aynı kimliği taşıyorsa `bad_value`.
4. Veritabanının baytları alınır ([sqlite3_serialize](https://www.sqlite.org/c3ref/serialize.html)), 1 GiB'ı aşarsa
   `too_large`. Baytlar §8'deki gibi okunur; çıkan `.kcad` 1. adımdakiyle aynı değilse `verify_failed` ve diske hiçbir
   şey yazılmaz.
5. Baytlar diske `.kcad`'inkiyle aynı yolla yazılır: hedefin yanında yeni geçici dosya, diske boşaltma, geri okuma,
   tek adımda yer değiştirme. Başarısız kayıt önceki dosyayı olduğu gibi bırakır.

### 9.2 Çizimin kendi dosyasının üzerine

**Kaydet**, çizimin açıldığı ya da son kaydedildiği dosyaya yazar. O dosya bir `.kcdb` ise (içeriğe bakılır, ada değil)
yazıcı onun üzerine yazar ve dosyanın kendi tablolarını korur:

1. Dosya okunup denetlenir: §8'in 1–6. adımları, uzantılar (§7.2) ve `kcdb_` tablolarına bağlı tetikleyici yokluğu.
   Biri tutmazsa `unwritable` ve dosyaya dokunulmaz. Büyük sürüm aynı, küçük sürüm daha yeni dosyanın üzerine 1.0
   yazıcısı yazar; `user_version`'ı ve `version`'ı kendi sürümüne çevirir.
2. `PRAGMA foreign_keys = OFF; PRAGMA secure_delete = ON;`. Silinen satırların içeriği boş sayfalarda kalmaz
   ([secure_delete](https://www.sqlite.org/pragma.html#pragma_secure_delete)).
3. Tek işlemde biçimin çizim tablolarının (`kcdb_meta`, `kcdb_document`, `kcdb_layers`, `kcdb_entities`,
   `kcdb_blocks`) bütün satırları silinir ve §9.1'in 3. adımı yazılır. `DROP` ve `VACUUM` yapılmaz: `VACUUM`
   dosyanın kendi tablolarının satır numaralarını değiştirebilir ([vacuum](https://www.sqlite.org/lang_vacuum.html)).
   Dosyanın kendi kısıtı (ör. bir ifade üzerindeki benzersiz indeks) çizimi kabul etmezse `unwritable`.
4. §9.1'in 4. ve 5. adımları.

**Farklı kaydet** başka bir var olan dosyanın üzerine yazmayı işletim sisteminin penceresinde sorar ve dosyayı bütünüyle
değiştirir. Adı `.kcdb` ile biten yol yeni bir `.kcdb`, başka her yol `.kcad` alır. `.kcdb` olmayan bir dosyanın
(başka bir SQLite, `.kcad`, bozuk dosya) üzerine `.kcdb` yazılırken o dosya da bütünüyle değişir.

## 10. Hata kodları

| Kod | Anlamı |
|---|---|
| `empty` | dosya boş |
| `not_kcdb` | KentOS proje veritabanı değil (GeoPackage, başka bir SQLite, SQLite değil) |
| `too_large` | 1 GiB'tan büyük |
| `damaged` | SQLite sayfaları bozuk buldu |
| `unsupported_version` | bu okuyucunun okumadığı büyük sürüm |
| `newer_version` | daha yeni bir okuyucu isteyen dosya ya da çizim |
| `unknown_extension` | tanınmayan uzantı (§7.2) ya da çizimin tanınmayan KCAD uzantısı (§5) |
| `bad_schema` | biçimin tablolarından biri eksik ya da istenen yapıda değil (§4) |
| `missing_meta` | `kcdb_meta`'da zorunlu anahtar yok (§5) |
| `unknown_part` | `kcdb_document`'ta bilinmeyen üye (§6.1) |
| `bad_value` | bir değer kurala uymuyor (§5, §6) |
| `hash_mismatch` | satırlardaki çizim dosyanın adını verdiği çizim değil (§8 adım 13) |
| `verify_failed` | yazılan veritabanı geri okunamadı ya da aynı çizimi vermedi (§9.1 adım 4) |
| `unwritable` | çizimin kendi dosyasının üzerine yazılmaz (§9.2) |
| `cancelled` | kullanıcı işlemi durdurdu |
| `sqlite` | SQLite'ın başka bir hatası (bellek, disk) |
| `kcad:<kod>` | çizimin KCAD okuyucusu ya da yazıcısı reddetti (kcad-v2 §9) |

İletiler Türkçedir; nedeni ve çözümü söyler.

## 11. Sürüm kuralları

- **Küçük sürüm** okuyucunun atlayabileceği eklemedir: yeni `kcdb_meta` anahtarı, tabloda yeni sütun, yeni `kcdb_`
  tablosu. Eski okuyucunun okuyamayacağı bir ekleme `min_reader`'ı yükseltir.
- **Büyük sürüm** tabloların düzenini değiştirir; `user_version` yeni büyük sürümü söyler.
- Çizimin yeni alanı KCAD'in adlı zorunlu uzantısıyla gelir ([ADR 9404](../adr/9404-kcad-schema-frozen.md)) ve
  `kcad_extensions`'ta görünür; sözleşmenin yeni üyesi `kcdb_document`'ta yeni bir `part` olur.

## 12. Örnekler

`fixtures/kcdb/v1`: bağımsız yazıcının (`tools/kcdb/kcdb.py`) `fixtures/kcad/v2`'nin çizimlerinden yazdığı geçerli
dosyalar ve her biri tek bir kuralı bozan dosyalar (`broken/`). `expected.json` her dosyanın türünü, geçerliyse
çiziminin `.kcad`'ini, değilse hata kodunu söyler. Örnekler `scripts/fixtures/kcdb_v1_reference.py` ile yazılır ve
`--check` ile denetlenir; Rust (`crates/native/kcdb/tests/all/fixtures.rs`) ve Python aynı sonucu vermelidir. Rust
yazıcısı aynı çizimlerden aynı tabloları ve aynı satırları (JSON'lar değer olarak) yazmalıdır. `kentos/` KentOS'un
kendi yazıcısının dosyasını tutar (`KENTOS_WRITE_KCDB=1 cargo test -p kentos-kcdb fixtures` yeniden yazar); bağımsız
okuyucu onu da okur.
SQLite sürümleri aynı veritabanından farklı baytlar yazabildiği için örnekler bayt bayt değil satır satır
karşılaştırılır.
