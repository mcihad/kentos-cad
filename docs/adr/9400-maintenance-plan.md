# ADR 9400: Bakım planı, biçim tabanı ve tek denetim komutu

- **Durum:** kabul edildi (2026-11-28). [plan/bakim.md](../../plan/bakim.md) BK-01…BK-05.
- **Kural:** CLAUDE.md §8 (kod kuralları, 2 000 satır sınırı), §8.1 (tamamlanma), §25 kural 3 (bağımlılık denetimi).
- **İlgili:** [ADR 8054](8054-phase-1-memory-and-build-bottlenecks.md) §7 (kaynak boyu), [ADR 9195](9195-module-separation.md) §6
  (bağımlılık tabanı), [ADR 9199](9199-desktop-packages.md) §5 (çekirdeğin katmanları bekliyor),
  [ADR 9303](9303-generator-environment.md) (üreteçlerin ortamı).
- **Ürün:** değişmedi. **`.kcad`:** değişmedi. **Sözleşme:** değişmedi.

## Bağlam

Sahip 28 Kasım 2026'da projenin yönetilebilir ve sürdürülebilir kalması için kodun incelenmesini ve bir refactor
planı istedi. İnceleme kodun okunmasıyla yapıldı; bulgular dosya ve satırlarıyla
[plan/bakim.md](../../plan/bakim.md)'dedir. Bu ADR planın zeminini (Aşama 0) ve yöntemini karara bağlar.

Zemini ilgilendiren ölçümler (`main` `59d451456`):

| Konu | Ölçüm |
|---|---|
| Rust | 6 581 dosya, 2 575 064 satır |
| `cargo fmt --all -- --check` | 3 010 dosyayı değiştirmek istiyor: +224 110 / −62 005 satır |
| 2 000 satırı aşan dosya | tabanda 69; 54'ü biçimsiz; biçimlenince 19 dosya daha sınırı geçiyor (88) |
| Bekçiler | üçü kırmızı: `module_deps.py`, `source_size.py`, `scripts/arch/deps.mjs` |
| Sınama ikilileri | `crates/native/mcp/tests` 166, `crates/server/application/tests` 41 kök dosya |

Boy sınırının yan etkisi kodda görülüyor: `crates/native/application/src/arch/masses.rs` kütle için mahalin hata
kodunu veriyor ve nedenini yazıyor (“the code table is at its size”); sınıra yakın dosyalarda satırlar
sıkıştırılmış (`crates/native/headless/src/file_commands.rs` `run_typed_with_progress`).

## Karar

### 1. İnceleme yöntemi

Bir inceleme ya da refactor planı kodun okunmasından çıkar. Bulgu dosyası ve satırıyla yazılır; ölçüm bütün depoda
betikle yapılır; okunmayan yer açıkça söylenir. Alt ajanın bulgusu ipucudur: plana girmeden önce anılan satır açılıp
doğrulanır, doğrulanmayan öyle işaretlenir.

### 2. Biçim tabanı

- Biçim rustfmt'ın varsayılanıdır; `rustfmt.toml` eklenmez. Genişlik 120 denendi: 5 750 dosyayı değiştirirdi,
  varsayılan 3 010'u.
- `cargo fmt --all` tek mekanik commit'tir: yalnız boşluk ve satır kırılımı değişir. Commit `.git-blame-ignore-revs`'e
  yazılır. Çalışma alanının üyesi olmayan dış kod (`crates/shared/geographiclib-rs`, `crates/vendor/block`)
  biçimlenmez.
- Zamanı: bütün dallar `main`'e girmişken ve itilmemiş commit yokken (28 Kasım 2026'da durum buydu).
- Sonrasında `cargo fmt --all -- --check` denetim komutunun parçasıdır (§4).

### 3. Boy tabanının bir kerelik yeniden yazımı

`scripts/dev/source_size.py`'nin tabanı “yalnız küçülür”. Biçim commit'i satır sayısını değiştirdiği için taban bu bir
kez yeniden yazılır: biçimlenmiş kodun gerçek sayıları. Bu, kuralın istisnasıdır ve yalnız biçim commit'inin hemen
ardından yapılır; sonrasında kural eskisi gibidir.

Masaüstü çekirdeğinin kendi sınaması (`apps/desktop/src/tests/source_size_tests.rs`) tabansız kalır: biçimlenince
sınırı geçen çekirdek dosyası aynı dilimde konularına göre bölünür.

Sınır sıkıştırılmış metni değil biçimlenmiş kodu ölçer. Bir dosyayı sınırın altında tutmak için satır birleştirmek,
kod tablosuna yanlış kod yazmak ya da başka bir dolanma kabul edilmez: dosya bölünür.

### 4. Tek denetim komutu ve hook

`make guard` derleme istemeyen bütün bekçileri koşar: `scripts/arch/deps.mjs`, `scripts/dev/source_size.py`,
`scripts/dev/module_deps.py --check`, `scripts/cad/manifest.py --check`, `cargo fmt --all -- --check`. Biri kırmızı
olsa da hepsi koşar. `make arch` aynı komuttur (eski ad); `make check` biçim denetimi yerine onu çağırır.

Başka uygulama adı bekçisi masaüstünün sınamasıdır (`apps/desktop/src/tests/other_names_tests.rs`) ve derleme ister;
`make guard`'a girmez, masaüstü dilimlerinin ortak sınamalarıyla koşar.

Claude Code'un `Stop` hook'u (`.claude/settings.json`, depoda; `scripts/dev/guard_hook.sh`) oturum dururken
`make guard`'ı koşar; kırmızıysa duruşu bir kez engeller ve bekçilerin çıktısını oturuma geri verir. HEAD ve çalışma
ağacı son yeşil koşudan beri değişmediyse koşmaz (`.run/guard.ok`). Ölçüm (28 Kasım 2026, bu Mac): yeşil koşu 25 sn,
değişiklik yokken 0,1 sn. Bu, 24 Kasım'ın “şimdilik otomatik denetim yok” kararını (todos-new.md F5) yalnız bu kadar
değiştirir: CI ve git hook'u yine yoktur.

### 5. Sınama ikilileri

Bir crate'in bütünleşik sınamaları tek ikilide toplanır (`tests/all/main.rs` ve onun modülleri), bugün
`crates/native/application` ve `crates/shared/kcad`'in yaptığı gibi. `tests/` altına doğrudan konan her dosya ayrı bir
program olarak bağlanır; bu Mac'te her ikilinin açılışı ayrıca bekler.

### 6. Sıra ve numaralar

Planın sırası: zemin → doğruluk düzeltmeleri → tek kaynak → masaüstü kabuğu → dev işlevler → ortak alt düzey
yardımcılar → `.kcad` şema zinciri → harness ve belgeler. Refactor davranışı değiştirmez; doğruluk düzeltmesi ayrı
commit'tir ve düzeltmeden önce kırmızı olan bir sınamayla gelir.

Bu planın ADR'leri 9400–9449 aralığındadır.

## Modül ve kanal tablosu

Zemin (Aşama 0) hiçbir komutu, aracı ya da arayüz yüzeyini değiştirmez.

| | Mimari | Harita | Yol | CBS | MCP | Python | Eklenti | Yapay zekâ ajanı |
|---|---|---|---|---|---|---|---|---|
| Biçim tabanı, bekçiler, sınama ikilileri | değişmedi | değişmedi | değişmedi | değişmedi | değişmedi | değişmedi | değişmedi | değişmedi |

## Yapılanlar

- **BK-01 (28 Kasım 2026).** `cargo fmt --all` `27d390b97`: 3 008 dosya, +224 128 / −62 060 satır; üç dosya ikinci
  geçişte oturdu. `module_deps.py`'nin sayıları ve Rust kaynağını okuyan yedi üreteç ile `scripts/cad/manifest.py`,
  `scripts/crs/coverage.py` önce ve sonra aynı. Biçimlenince 2 488 satıra çıkan
  `apps/desktop/src/cad/surface_analysis_window.rs` üç dosyaya bölündü (pencere 1 412, `content.rs` 579, `chart.rs`
  516). Boy tabanı yeniden yazıldı: 69 → 87 dosya.
- **BK-02 (28 Kasım 2026).**
  - `kentos-standards → kentos-launch`: bağ doğrudur (paketlerin yeri `kentos_launch::install`'dan sorulur, CLAUDE.md
    §26); `scripts/arch/deps.mjs`'in `standards` grubu `launch`'ı kullanabilir.
  - Kabuk → cad ve gis → cad: yeni üç bağın hepsi `crate::labels`'ın `GlyphSlot`, `gpu_text` ve `text_run`'ınaydı. Bunlar
    etikete değil çizim alanının çizicisine aittir; `apps/desktop/src/shell/glyph_layer.rs`'e taşındı (yuva, metnin
    şekillendirilmesi, ölçüm boyu). `cad/labels` oradan alır ve eski adlarıyla yeniden dışa aktarır. `gpu_frame.rs`'in
    sınamaları kendi dosyasında (`gpu_frame_tests.rs`). Taban: kabuk → cad 77, gis → cad 54 (aşım yok), kabuk → gis
    42 → 41.
  - `shell/scene3d_sun.rs`'in kullanılmayan iki içe aktarımı kalktı (derleme uyarısızdır).
- **BK-03 (28 Kasım 2026).** `make guard`, `scripts/dev/guard_hook.sh`, `.claude/settings.json`. Hook dört yolda
  sınandı: yeşil, değişiklik yok, kırmızı (engeller, çıktıyı verir), zaten engellemiş (geçer).
- **BK-04 (28 Kasım 2026).**
  - MCP: 163 dosya `crates/native/mcp/tests/all/`'a taşındı, tek program (`main.rs`). Üç sınama kendi programında
    kaldı (`package_grids.rs`, `package_grids_found.rs`, `gnss_sessions.rs`): her biri `KENTOS_GRID_DIR`'i bütün süreci
    için değiştirir. Dosyaya göreli `include_str!` yolları bir düzey derinleşti; `CARGO_MANIFEST_DIR`'e göreli yollar
    değişmedi. Sonuç: 313 + 3 sınama, hepsi geçti; tek programın koşusu 126 sn, derlemesi 2 dk 2 sn.
    Ölçüm: bir MCP sınama programı 0,88 GB'tır (her biri bütün konağı bağlar); 166 program ≈ 146 GB, 4 program ≈ 3,5 GB.
  - Sunucu: 40 dosya ve `common` `crates/server/application/tests/all/`'a taşındı; `common` bir kez derlenir.
    `disk_full.rs` kendi programında kaldı (`scripts/ops/disk_full_drill.sh` onu tek başına derleyip koşar). Her
    veritabanı sınamasının kendi veritabanı olduğu için (`TestDb`) modüller durum paylaşmaz. Geçici bir PostGIS
    kabında (`KENTOS_TEST_DB=required`): 167 geçti, 4 yok sayıldı (süre ölçümleri), 62,7 sn.
  - Yığın: MCP'nin kabul sınaması 2 MB'lık sınama yığınını tek başına koşunca da taşırıyordu (birleştirmeden bağımsız;
    `pnpm rust:test` değişkeni vermediği için orada çökerdi). `.cargo/config.toml` `[env]` artık
    `RUST_MIN_STACK=67108864` verir; masaüstü sınamaları için de elle vermek gerekmez. Kök neden hata ayıklama
    derlemesinde dev işlevlerin yığın çerçeveleridir (BK-21, BK-40).
  - Kılavuzdaki 155 komut yeni hedefe çevrildi (`--test all <modül>::`). ADR'lerdeki ve `docs/baseline`'daki eski
    komutlar tarihsel kayıttır, değişmedi.
  - Kalan: 133 MCP sınama dosyasındaki aynı `fn call(…)` yardımcısı ortak bir modüle alınacak (BK-53).
- **BK-05 (28 Kasım 2026).** Ölçümler [docs/perf/build-bakim-2026-11-28.md](../perf/build-bakim-2026-11-28.md)'dedir.
  - Clippy `-D warnings` ile iki sınama komutunda da kırmızıydı: ortak ve yerel crate'lerde 15, masaüstü paketlerinde 26
    uyarı. Hepsi clippy'nin kendi önerisiyle giderildi; iki komut temiz.
  - Tek satır değişiklikte `cargo build -p kentos-cad`: modül paketi 3,7 sn, masaüstü çekirdeği 7,9 sn, uygulama
    katmanı 13,6 sn, geometri çekirdeği 36,4 sn; sıfırdan 176 sn.
  - Bulunan öbür kırmızılar (BK-02 ve BK-04'te giderildi): `other_names_tests` (iki metinde ADR atfı),
    `labels::gpu`'nun genel sayaca dayanan sınaması, MCP kabul sınamasının yığını.
  - `cargo test -p kentos-ui --lib` tek başına derlenmiyor: sınamaları `snapshot` özelliğini ister
    (`--features snapshot`; `pnpm rust:test:desktop` vitrinle birlikte koştuğu için derlenir). Olduğu gibi bırakıldı.
- **BK-20 (28 Kasım 2026).** Masaüstünün `history/text.rs`'indeki elle tutulan başlık tablosu (505 çift) silindi.
  Başlık komutun tanımında bir kez yazılır; katalog üretilirken başlıkların küçük dosyası da yazılır
  (`catalog/v1/command-titles.json`, 526 komut, 25 KB; `cargo test -p kentos-commands catalog` onu tanımlara tutar) ve
  masaüstü onu derleme zamanında gömüp ilk sorulduğunda okur. Kataloğun kendisi çalışma anında kurulmaz: şemalarıyla
  birlikte kurulması saniyeler sürer. Eski tablonun 505 çiftinin hepsi dosyadakiyle aynıydı. `text.rs` 1 226 → 704
  satır. BK-21'de komut tek tabloda bildirilince dosya o tablodan üretilir.
- **BK-21, ilk adım (28 Kasım 2026).** Bir komutun kimliği ile girdi ve çıktı türü, kataloğun sınamaları için iki
  ayrı yerde elle eşleniyordu (`catalog/example_inputs.rs`, 520 kol; `catalog/mod.rs`'teki sınamada 315 kol). İkisi
  tek tabloya indi: `catalog/types.rs`, komut başına bir satır (`KİMLİK: Girdi [=> Çıktı];`); iki okuyucu bir makroyla
  ondan üretilir. Tablo eski iki eşlemeden betikle çıkarıldı (525 kimlik, artık parça yok); bütün örnekler aynı
  türlerle okunuyor ve üretilen katalog değişmedi. Sonraki adımlar tabloya sürümü, plan türünü ve konağı ekler ve
  öbür kopyaları (masaüstü listesi, dağıtım, sınama koşucusu) ondan türetir.
- **BK-21, ikinci adım (28 Kasım 2026).** Tablo sürümü ve plan türünü de taşıyor (526 satır). Her tanım kimliğini,
  sürümünü ve girdi, çıktı, plan şemalarını tablodan alır (`..types::of(crate::KİMLİK)`); bu beş alan 526 tanımdan
  betikle kaldırıldı (tanımların alanları dize ve parantez derinliğini gözeten bir ayrıştırıcıyla okundu, tabloyla
  tutarlılığı denetlendi). `catalog/v1/commands.json` ve `command-titles.json` bayt bayt aynı; katalog kaynakları
  20 200 satırdan 16 400'e indi (`gis.rs` 3 537 → 3 143, `road.rs` 2 634 → 2 246, `mod.rs` 3 540 → 2 067).
- **BK-21, üçüncü adım (28 Kasım 2026).** Tablo her zaman derlenen kendi modülüne taşındı
  (`commands/src/command_table.rs`) ve komutu kimin çalıştırdığını da söyler: `desktop` (uygulama katmanının kaydı,
  açık çizimde), `file` (başsız konağın dosya yazan komutları), `server`. Tanımların konağı ondan gelir (`hosts`
  alanı 526 tanımdan kalktı) ve `DESKTOP_COMMANDS` derleme zamanında satırlardan kurulur. Uygulama katmanının
  2 089 satırlık elle tutulan listesi (`core/desktop_commands.rs`) silindi: üretilen liste eskisiyle 480 girdide,
  sırasıyla ve sürümüyle birebir aynıydı (silmeden önce sınamayla karşılaştırıldı). Katalog dosyaları bayt bayt aynı.
  Dosya yazan komutların listesi (`FILE_COMMANDS`, 25 girdi) de `file` satırlarından üretilir; sözleşmeler
  crate'indeki elle tutulan liste aynı yolla karşılaştırılıp silindi. Sunucunun listesi (`SERVER_COMMANDS`) yerinde
  kalır: sunucu komutlar crate'ine değil yalnız sözleşmelere bağlıdır (ADR 0540) ve listesini kendi katalog sınaması
  kataloğa tutar.
- **BK-21, dördüncü adım (28 Kasım 2026).** Uygulama katmanının dağıtımı (`core`, `arch`, `gis`, `map`, `road`
  altındaki beş `dispatch.rs`) her komutun girdi türünü yeniden yazıyordu. Tablo artık her komutun girdi türünü
  komutun kendi adıyla verir (`kentos_commands::inputs::CAD_LINE_CREATE`), parçalar yalnız kendilerine ait bilgiyi
  söyler: `KİMLİK => işleyici modülü;`. 480 kolun her birinde elle yazılmış tür tablodakiyle karşılaştırıldıktan
  sonra dönüştürüldü; beş dosya 2 367 satırdan 722'ye indi ve kayıttaki (`registry.rs`) tür içe aktarmaları kalktı.
  Uygulama katmanı (22 682 ortak durum), başsız konak ve MCP (313) yeşil.
- **BK-21, beşinci adım (28 Kasım 2026).** Ortak durumların koşucusu (`application/tests/all/fixtures`) dağıtımın
  ikinci bir kopyasını tutuyordu: beş `run_*.rs` dosyasında 480 kol, her biri kaydınkiyle aynı işleyici ve aynı tür
  (betikle karşılaştırıldı: 480'de 480; tek fark bir takma addı). İşleyicilerin adları da iki yerde içe aktarma
  listesiyle kuruluyordu (kayıtta 253, koşucuda 190 satır; 38'i iç modüle takma ad). Şimdi satır işleyiciyi crate
  kökünden yoluyla söyler (`CAD_PARCELS_RECORDS => parcel_register::list_cmd;`), parçalar dışa açıktır
  (`#[macro_export]`, `kentos_native_application::by_command!(komut, makro, değilse)`) ve kolu kendisi kurar
  (`use $crate::yol as handler`); bu derlemede olmayan disiplinin komutu için makro `@left_out "modül"` ile çağrılır,
  işleyicinin modülü anılmaz. Kayıt ve koşucu aynı satırları okur: beş `run_*.rs` (1 345 satır) ve iki içe aktarma
  listesi silindi, `registry.rs` 485 → 195, koşucunun `mod.rs`'i 2 451 → 2 172 satır. Yeni komut dağıtıma tek satır
  yazar. Tek modüllü derlemelerin hata kümesi (önceden var olan 7 ve 5 hata) değişmedi; uygulama katmanı (ortak
  durumların tamamı), başsız konak ve MCP yeşil.
- **BK-21, altıncı adım (28 Kasım 2026).** JSON NaN ve ±∞ taşımadığı için koşucu, durumun `nonFinite` tablosundaki
  yerlere sayıyı girdi türüne okunduktan sonra koyuyordu; yerin hangi alan olduğunu her girdi türü için elle yazılmış
  bir `impl Input` söylüyordu (478 tür, 4 841 satır; 181'i boş gövdeydi, sayı eşleyen 297'sinden yalnız 120 komutunkini
  bir durum kullanıyordu). Ölçüm: durumlardaki 452 yerin 451'i adımın girdisinde düz bir JSON yoludur
  (`pts[1].y`, `layout.center.x`), kalan biri öntanımlı bir alandır (JSON'da yok). Yeni okuyucu
  (`fixtures/non_finite.rs`) girdiyi komutun türüne serde ile okur ve yolu izler; tür, adı verilen yerdeki değeri
  istediğinde ona sonlu olmayan sayı verilir, JSON'un bıraktığı alan varmış gibi okunur, türün hiç istemediği yer
  hatadır. Doğrulama: (1) okuyucunun kendi sınamaları (etiketli, etiketsiz ve dışarıdan etiketli seçenekler, düz
  yayılan alan, sayı anahtarlı eşleme, öntanımlı alan); (2) bir kerelik koşuda 22 682 durumun 33 306 adımının girdisi
  iki okuyucuyla (serde_json ve yeni okuyucu, yersiz) okunup karşılaştırıldı, fark yok; (3) 430 sonlu-olmayan adımın
  hepsi beklenen sonucu verdi. Yer adlandıran adımda iki okuyucunun karşılaştırması kalıcıdır. Koşucu klasörü bugün
  8 637 satırdan 2 226'ya indi (`mod.rs` 2 451 → 1 687, boy tabanından çıktı); yeni komut koşucuya hiçbir şey yazmaz.
- **BK-21, yedinci adım (28 Kasım 2026): dev katalog işlevleri (D3).** Kataloğun 526 tanımı 12 işlevin içindeki
  `vec![…]` listelerinde duruyordu (`gis.rs`'in `descriptors`'ı 3 040, `road.rs`'inki 2 140, `mod.rs`'teki protokol
  işlevi 1 600 satır). Her tanım şimdi komutun adını taşıyan kendi işlevindedir
  (`fn cad_layers_create() -> CommandDescriptor`); parçanın `descriptors` işlevi yalnız kataloğun sırasını söyler
  (`vec![layers::cad_layers_create(), …]`). Sıra tanımdan ayrıldığı için işlevler konularına göre dosyalanabildi:
  `gis/` (`layers`, `forms`, `sources`, `styles`, `sheets`), `road/` (`terrains`, `design`, `earthwork`,
  `structures`, `junctions`, `project`), `protocol.rs` (değişiklik kümesi ve araç komutları) ve `files.rs` (dosya
  komutları); `catalog()`'un kendi eklediği üç duvar ölçüsü tanımı ölçülerin parçasına gitti. Katalogda 540 işlev
  var, en uzunu 105 satır (bir sıra listesi), en uzun tanım 81 satır; 25 dosyanın en büyüğü 1 750 satır ve boy
  tabanında katalog dosyası kalmadı (79 → 77). Kanıt: üretilen `catalog/v1/commands.json` ve SDK bayt bayt aynı.
  **Karar:** planın “tanım komutun türleriyle aynı dosyada” cümlesi uygulanmadı. Türler iki crate'te (sözleşmeler ve
  komutlar) yaklaşık 250 dosyadadır, sözleşmeler crate'i kataloğun yardımcılarını bilmez ve kataloğun sırası her
  durumda bir listede yazılır; tanımı oraya taşımak yazılan yer sayısını azaltmaz, 526 tanımı 250 dosyaya dağıtır.
  Tanım katalogda, konusunun dosyasında kalır.
- **BK-22 (29 Kasım 2026): işleyicinin iskeleti.** Ölçüm (uygulama katmanı): bir denetimin `Result<_, Stop>`
  sonucunu komut yanıtına çeviren `match … Err(stop) => stop.into()` 402 dosyada 861 kez yazılıydı; 138 dosya kendi
  `fn fail(code, message, path) -> Stop` yardımcısını tanımlıyordu ve bunların 117'si harfi harfine aynıydı. Ortak
  parçalar `core/checks.rs`'e yazıldı: `fail` (ret: kod, ileti, girdinin alanı), `passed` (denetim geçti, söylenecek
  şey yok: `validate`), `passed_with` (uyarılarıyla geçti), `completed` (denetimin çıktısı, uyarısız: `plan`),
  `completed_with` (çıktı ve uyarılar). Betik yalnız bu dört biçime birebir uyan dönüşümleri değiştirdi (203 + 5 + 50
  + 83 = 341; kısa yazılmış alanın desendeki adla aynı olması ayrıca denetlendi) ve 117 özdeş `fail`'i sildi; üç yerel
  `completed` kopyası da ortak olana bağlandı. 279 dosya değişti, 2 200 satır azaldı. Kalan 520 dönüşüm denetimin
  sonucundan kendi çıktısını kurar (çoğu `Ok(x) => Completed { output: …(x) }`); 21 yerel `fail` kendi kodunu ya da
  yolunu ekler. Davranış değişmedi: uygulama katmanı (ortak durumların tamamı), başsız konak, MCP ve 17 tek modüllü
  derleme yeşil.
  **Karar:** `create_command!` (mimari elemanlarının oluşturma komutları) genellenmedi. `execute`'ların 269'u zaten
  tek çağrıdır (`call::recorded(cx, KİMLİK, SÜRÜM, girdi, yazıcı)`); `validate`, `plan` ve `execute`'u makroyla üretmek
  bu üç işlevi aramadan ve gezinmeden saklar, kazancı işlev başına birkaç satırdır. İşleyicinin sözleşmesini trait
  yapmak (kayıt bugün `validate`, `plan`, `execute` adlarını makroyla arar) 480 işleyiciye dokunan ayrı bir karardır;
  bu planda yapılmadı.
- **BK-23 (29 Kasım 2026): tek arayüz kataloğu.** Masaüstü kataloğunu dört veriden ve koddan kuruyordu: web'in
  donmuş envanteri (`docs/inventory/web.json`, 1,9 MB; 603 komut, 875 ikon, web'in şeridi ve kimsenin okumadığı
  özet, ayar, depo, `.kcad` alanı ve ekran bölümleri), ekler (`catalog/v1/additions.json`; 437 komut, 510 ikon, 49
  yöntem ve masaüstünün artık okumadığı şerit yerleri), koddaki dört yama tablosu (başlık 5, kısa ad 5, ikon 1,
  açıklama 14), koddaki tek komut (`python.console`), iki metin düzeltmesi (`axis_free`, `renamed_method`) ve hangi
  komutun çalıştığını söyleyen `PORTED` listesi (677 kimlik, 916 satır; sınaması `apps/desktop/ported.json`'u
  yazıyordu, `equivalents.json` web'in envanter betiğine masaüstünün karşılıklarını söylüyordu).
  - **Tek dosya:** `catalog/v1/desktop.json` (`kentos.desktop-catalog` sürüm 1, 1,35 MB). `commands` kataloğun
    sırasıyla 1 039 komut (yamalar veriye işlendi; `status`: `implemented` 1 030, `pending` 9), `methods`,
    `workspaces`, `layout` (`menus`, `quickAccess`, anahtarıyla 14 bölünmüş düğme: `splits`), `tools` (131; yalnız
    okunan alanlar), `processing` (137), `models`, `icons` (1 385). Sözleşmesi `kentos_contracts::ui_catalog`
    (`UiCatalog`, `UiCommand`, `UiMethod`; kuralları `problem()`); eklerin türleri ve şerit yeri kuralları kalktı.
  - **Durum veride.** Komutun çalışıp çalışmadığını `status` söyler; `PORTED` ve iki yan dosya silindi.
    `Standing` iki değerlidir (`Runs`, `Pending`). Web'in çalıştırıp masaüstünün çalıştırmadığı üç komut vardı ve
    arayüz onlara “Web'de var; masaüstüne henüz taşınmadı” diyordu (dört yerde): tarayıcının iki çizim motoru
    (`view.renderer.webgl2`, `.webgpu`) katalogdan çıkarıldı, `sheet.grid` bekleyen oldu (“Geliştirme aşamasında”).
    Çalışan komutların web'den kalan bekleme notları (“pafta açık değil”, “Yalnız masaüstünde; web için
    hazırlanıyor”) hiç gösterilmiyordu; veriye alınmadı.
  - **Kanıt.** Birleştirmeden önce ve sonra kataloğun bellekteki tamamı metne döküldü (42 526 satır: 1 041 komut
    bütün alanlarıyla, her proje türünün ve her CAD işinin sekmeleri, modüllerin komut kümeleri, şeritteki komutlar,
    hızlı erişim, proje türleri, menüler, yöntemler, 1 385 ikon). Normalleştirme: komutların sıra numaraları
    (iki komut eksildiği için kayar), `Ported → Runs` adı ve çalışan komutların hiç söylenmeyen bekleme notu. Kalan
    fark altı satırdır: iki çizim motoru (komut ve menü satırları) ve `sheet.grid`'in notu.
  - **Yan çıktılar.** CAD manifesti (`docs/cad/manifest.json`, 1 110 → 1 109 satır): iki çizim motoru gitti,
    `python.console` geldi (düzeyi `host`; önce manifestte yoktu), `tool.stakeout` “çalışıyor” oldu (aracın durumu
    artık komutununkidir), dört başlık masaüstünün adını aldı; web'in donmuş `tests` sütunu kalktı. İşlemler
    üretecinin (`processing_command_cases.py`) beklenen değerleri aynı, yalnız dosyanın notu değişti.
  - **Kural sınamaları.** (1) Çalışan her komutun işleyicisi var: sınama önce `PORTED`'ın 677 kimliğini koşuyordu,
    şimdi kataloğun 1 030 çalışan komutunu (hepsi geçti). (2) Çalışan her komutun bir yeri var: şerit, bağlam
    sekmesi, bölünmüş düğme, menü, ▾ listesi, durum çubuğu, Yardım, hızlı erişim; pafta tasarımcısının, çizim
    yardımcılarının ve İşlemler'in komutları kendi yerlerinde; geri kalan 20 komut adıyla çalışanların listesinde
    (`BY_NAME`). Bu, web'in eski şeridinin ve eklerin yerleştirdiği 696 kimliği koruyan sınamanın yerini aldı: o
    sınamanın okuduğu eski yerleşim verisi kalktı, yenisi kataloğun kendisinden hesaplar ve yeni komutları da kapsar.
  - **Karar: şerit ve işlem düzeyleri ayrı dosya kalır** (`ribbon.json`, `operations.json`). Planın “dört kaynak tek
    dosyada” cümlesi komutun kendi kaydı için uygulandı; yerleşim ve ürün işlemine eşleme ayrı konulardır, ayrı
    betikleri ve denetimleri vardır (`scripts/ui/ribbon.py`, `scripts/cad/manifest.py`) ve tek dosyada 1,6 MB'lık
    elle düzenlenen bir JSON her işte çakışırdı.
  - **Modül ve kanal.** Çıkarılan iki komut hiçbir modülde çalışmıyordu; `sheet.grid` her modülde bekleyendir.
    Arayüz komutları ürün komutu değildir: MCP, Python, eklenti ve yapay zekâ ajanı kanallarında değişen bir şey yok.
  - **Kalan.** Koddaki web döneminden adlar (`icons::from_web`, `keep_web_set`) ve “the web's …” yorumları
    (BK-87'nin kalanı). `docs/MADDE-TARIFI.md`'nin web adımları (BK-70).
- **BK-24 (29 Kasım 2026): araçların tek tablosu.** Oturumun araçları iki yerde sayılıyordu
  (`interaction/src/core/session.rs`): kimliklerin listesi (`TOOLS`, 248 kimlik, 314 satır) ve aracı kimliğiyle kuran
  `make()` (248 kol, 330 satır). Betikle karşılaştırıldı: aynı küme, farklı sıra; her kol `kimlik => Box::new(…)`.
  Şimdi tek tablo var (`core/tool_table.rs`): `kimlik => yeni araç,` satırlarından bir makro hem listeyi hem
  `make`'i üretir; liste eski sırasını korur (karşılaştırıldı), iki kez yazılan kimlik derleyicinin uyardığı
  ulaşılamaz bir satırdır. `session.rs` 2 180 satırdan 1 491'e indi ve boy tabanından çıktı (77 → 76). Yeni sınama
  her satırın kurduğu aracın satırın kimliğini söylediğini denetler (248'i de tutuyor). Etkileşim crate'inin
  sınamaları (1 028 iz ve birim sınaması) ve masaüstünün araç sözleşmesi sınamaları yeşil.
- **BK-30, ilk adım (29 Kasım 2026): modül parçalarının öntanımlı gövdeleri.** Ölçüm (masaüstü kabuğu, bugün):
  `App` 238 alan, `Message` 188 kol, `Dialog` 88 kol, `App::run` 333 metin kolu, her iletiden sonra 27 `follow_*` ve
  29 `*_tasks`, 6 `*_wanted` alanı, `lib.rs`'te 290 `#[path]`. `ModuleParts` (kabuğun modüle sorduğu 27 şey)
  hiçbirine öntanımlı gövde vermiyordu; dört modül paketi 108 yöntem yazıyordu ve 53'ü “yok”, “hiçbir şey yapma”
  diyen aynı gövdeydi (betikle sayıldı: Mimari 7, CBS 16, Harita 12, Yol 18). Trait'in 20 yöntemi öntanımlı gövde
  aldı (`command`, `enabled`, `checked`, `panel_view`, `bottom_tab_view`, `preview`, `building3d`: yok; `marks`,
  `area_layers`: boş; `follow`: iş yok; `escape_closes`, `picked`, `properties_ask`: hayır; yedi kanca: hiçbir şey);
  yalnız onu yineleyen 53 yöntem silindi. Yeni modül yedi yöntem yazar. Davranış aynı: dört modül paketi, hepsi bir
  arada program (izlerin her biçimi) ve masaüstünün modül sınamaları yeşil.
- **BK-30, ikinci adım (29 Kasım 2026): pencere arayüzü.** Çekirdeğin bir penceresi kabuğun merkezî dosyalarına elle
  yazılıyordu. Ölçülen örnek, 221 satırlık `cad/flatten_window.rs`: `Dialog`'da bir kol, `Message`'da bir kol, `App`'te
  bir alan ve başlangıç değeri, güncellemede, görünümde ve komut çalıştırıcısında birer kol, izlerde iki kol (başlık
  ve denetim), yani yedi merkezî dosyada on düzenleme. Modül paketleri bunu yapmıyordu: modülün penceresi kabuğa
  `Dialog::Module`, `Message::Module` ve `ModuleStates` ile, türü silinmiş olarak ulaşıyordu.
  - **Karar:** çekirdek pencereleri de aynı yoldan gider. `shell/dialogs.rs`: `DialogWindow` trait'i kabuğun bir
    pencereye sorduklarıdır (kimliği, başlangıç durumu, açan arayüz komutu ve açılışı, başlığı, görünümü, olayı, iz
    denetimi; öntanımlı gövdeli kapanış, Esc ve onay). Durum `App::dialogs`'ta türüyle tutulur (`DialogStates`),
    ileti `Message::Dialog(DialogEvent)`, ekrandaki pencere `Dialog::Own(Shown)`'dur. Kabuğun altı genel yeri
    (Esc, onay, kapanış, başlık, iz denetimi, görünüm) ve komut çalıştırıcısının son kolu pencereye sorar.
  - **Liste crate kökünde** (`dialog_list.rs`): kabuk pencereyi adıyla anamaz, çünkü kabuktan CAD katmanına yeni bağ
    yasaktır (`module_deps.py`; ilk denemede listeyi kabuğa yazınca bekçi 77 → 78 diye düştü). Kök, katmanların
    üstündeki birleşim yeridir.
  - **İlk pencere:** 2B düzleme indir. On merkezî düzenlemesi kalktı; pencere kendi dosyası ve listede bir satırdır.
    Sınama: komutla açılır (seçim yokken açılmaz), izin başlığını ve düğmelerini yanıtlar, Uygula yazar ve kapatır,
    Vazgeç yazmaz (`tests/flatten_scenes.rs`); listenin sınaması adların, durum türlerinin ve komutların tekliğini
    denetler. Pencerenin resmi çekildi ve bakıldı (açık tema, 1100×650: önizleme satırı, iki anahtar, düğmeler
    yerinde). Masaüstünün tamamı (2 616), dört modül paketi ve hepsi bir arada program yeşil.
  - **Ad:** `windows` adı ayrı işletim sistemi pencerelerinindir (`shell/windows/`, `App::windows`); bu arayüz kodun
    kendi sözüyle `dialogs`'tur.
  - **İkinci öbek (aynı gün):** dört rapor penceresi (Taşınma raporu, Açılış raporu, Dışa aktarma kaybı denetimi,
    Katalog geçiş raporu) aynı arayüze taşındı. Düz biçimdeki pencere (bir `Dialog` kolu, bir `Message` kolu, `x_event`,
    `x_view`, `x_control`, başlık sabiti) betikle taşınır; pencerenin durumu `App`'te kalabilir (`state()` öntanımlı
    olarak “yok” der), böylece durumu başka dosyaların okuduğu pencereler de arayüze geçebilir. Dört pencerenin
    sınamaları, izler ve masaüstünün tamamı yeşil; Dışa aktarma kaybı denetimi'nin resmi çekildi ve bakıldı.
  - **Üçüncü öbek (aynı gün):** altı pencere daha (Çizim standardı, Çizgi tipleri, Tarama desenleri, Stil etkisi,
    Görünümler, Boy kesit önerisi); `Dialog` 88 koldan 78'e indi. Modül paketlerinin sınamaları bu pencerelere
    ileti gönderdiği için pencerenin `msg`'si ve `App::show`, `shows` dışa açıktır; ekrandaki pencere desenle değil
    `app.shows(&WINDOW)` ile sorulur (statik, desende yazılamaz). Taşıma betiği taşıma süresince depodadır
    (`scripts/dev/dialog_move.py`). Çizgi tipleri penceresinin resmi çekildi ve bakıldı.
  - **Dördüncü öbek (aynı gün):** yedi pencere daha (Katmanları temizle, Katman listesi, Pafta seti, Bul ve
    değiştir, Blok öznitelikleri, Katman durumları, IFC modeli). Kabuğun kapanış işlevindeki tek kolları
    (`self.layer_purge = None` gibi) pencerenin `closed`'ına geçti; ayrı işletim sistemi penceresine de çıkabilen IFC
    modeli `Dialog::Own`'u kendi `WINDOW`'uyla verir. Arayüzde 18 pencere var; `Dialog` 88 koldan 71'e,
    `Message` 188 koldan 171'e indi. Blok öznitelikleri penceresinin resmi çekildi ve bakıldı.
  - **Beşinci öbek (aynı gün):** yedi pencere daha. İzlerin yanıtlamadığı pencereler (başlık ve denetim kolu
    olmayanlar) eski davranışlarını korur: iz onlara `Dialog` kolunun adıyla seslenir (“FontReport”) ve “… penceresi
    izden yanıtlanamıyor” yanıtını alır. Bir durumu ve bir olay türünü paylaşan pencereler (yazı araçları: Alan ekle,
    Numarala, Yazı denetimi; kılavuz araçları: Hizala, Kılavuz stilleri) için `dialogs::Plain` eklendi: pencere, adı,
    görünümü ve olayının gittiği yerle bir satırdır; özelliğin iletileri ilk penceresinden geçer. Arayüzde 25
    pencere var; `Dialog` 64, `Message` 167 kol. Numarala penceresinin resmi çekildi ve bakıldı.
  - **Altıncı öbek (aynı gün):** yedi pencere daha (Pafta ayrıntıları, Çizim stilleri, İnceleme notları, Standart
    kur, Veri çıkarımı, Tablo ekle, Tablo düzenleyici); betik iç içe modüldeki pencereyi de bulur
    (`tables::insert`). Arayüzde 32 pencere var; `Dialog` 57, `Message` 160 kol. Tablo ekle penceresinin
    resmi çekildi ve bakıldı.
  - **Yedinci öbek (aynı gün):** sekiz pencere daha. İletileri özelliğin kendi iletisi olan pencerelerde
    (`Message::Blocks` gibi; aynı ileti panelden de gelir) yalnız ekrandaki yer taşınır: `Dialog` kolu ile görünüm,
    başlık, iz denetimi ve kapanış kolları gider, pencere bir `dialogs::Plain` satırı olur
    (`Plain::shown(kimlik, ad, görünüm).titled(…).answered(…).closing(…)`); betiğin `--row` kipi bunu yapar.
    Arayüzde 40 pencere var; `Dialog` 49 kol. Blok kartı penceresinin resmi çekildi ve bakıldı.
  - **Sekizinci öbek (aynı gün):** altı pencere daha (Blok bul, Dizi bul, Parametreler, 3B görünüm, Ek, Fotoğraf
    görüntüleyici). Sınamalardaki 22 `assert_eq!(app.dialog, Some(Dialog::…))` satırı `assert!(app.shows(&…))` oldu.
    Arayüzde 46 pencere var; `Dialog` 43 kol. Parametreler penceresinin resmi çekildi ve bakıldı.
  - **Dokuzuncu öbek (aynı gün):** sekiz pencere daha (Servis bağlantıları, Servis ekle, Veri akışı, Dış başvurular,
    Dış başvuru ekle, Blok tanımla, Blok etkisi, Blok değiştir). İzlerin dosyasındaki iki satır içi yanıt
    (`match control { … }`) kendi özelliklerinin dosyasına taşındı; Blok tanımla, kabuğun iki “Esc kapatır” listesinden
    çıktı ve bunu kendi satırında söylüyor (`.escapes()`). Arayüzde 54 pencere var; `Dialog` 88 koldan 35'e indi.
  - **Durum ve kalan (29 Kasım 2026).** Özellik pencerelerinin 54'ü arayüzdedir; `Dialog` 88 koldan 35'e, `Message`
    188 koldan 160'a indi. Kalan 35 kolun çoğu kabuğun kendi pencereleridir (bulut, ayarlar, eklentiler, başlangıç,
    proje, kurtarma, sorular): kapanışları koşulludur (üstteki soru önce kapanır, süren iş durdurulur) ve kabuğun
    birçok yeri onlara adıyla bakar; kabuğun kendi penceresini adıyla anması katman kuralını çiğnemez. Stil
    pencereleri, Ölçü stilleri, sayı taşıyan iki kol, iç içe türler (`Gis` 21 tür, `TerrainWork`, `TemplateWork`) ve
    modül pencereleri sıradadır.
  - **Sonra:** `Dialog`'un kalan kolları ve modül pencereleri öbek öbek taşınır; tür silinmiş durum yerine `App.cad`
    gruplaması (BK-31) bu arayüzle birlikte yeniden değerlendirilir: pencere kabuğa hiç yazılmıyorsa gruplamaya
    gerek kalmayabilir.
- **BK-30'un sonu (29 Kasım 2026).** Kabuğun kendi pencereleri ve kalan özellik pencereleri de arayüze geçti:
  stil pencereleri, Yazı ve Ölçü stilleri, Hakkında, Kısayollar, katman silme ve Kaynaktan oku soruları, iki
  revizyon penceresi, bulutun on bir penceresi (katalog dahil), Kurtarma, Başlangıç, Uygulama ayarları, Eklentiler,
  aktarım ve Proje. `Dialog` 88 → 7 kol, arayüzde 82 pencere.
  - **Kapanışlar.** `close_dialog`'daki koşullu kollar pencerenin `closing`'ine (ya da kataloğun `catalog_closed`'ına)
    aynı sırayla taşındı: üstündeki pencere ya da soru önce gider, pencere kalır (`app.show(&PENCERE)`). Onaylı
    sorular için `Plain::confirming` eklendi.
  - **Sayı taşıyan kollar.** Eşleme adayları ve Farkları al hangi görünümün revizyonu için açık olduğunu
    `Dialog`'un kolunda taşıyordu; bu bölünmüş görünümün durumuna geçti (`Split::asked`).
  - **Statik desen olamaz.** Altındaki pencereye dönen pencereler ve seçimden dönülen aktarım penceresi pencereyi
    eşitlikle sorar (`d == Dialog::Own(Shown(&X))`); `match` deseni yazılamaz.
  - **İç içe türler.** CBS'nin 55, arazi işinin 10, şablon işinin 2 penceresi kendi katmanlarında gruplu kalır; kabuğun
    onlar için tuttuğu türü başına kollar (izlerin başlığı ve yanıtı, kapanış, Tamam) katmanların kendi işlevlerine
    taşındı (`gis/gis_windows.rs`, `terrain_work.rs`, `template_work.rs`). Kabuk → CBS bağı 40 → 38, kabuk → CAD
    77 → 75 dosya.
  - **Kalan.** `Unsaved(Then)`: Tamam'ı ve Kaydet'i bir görev döndürür, arayüzün `confirmed`'ı döndürmez. `Portal`:
    masaüstünün portal dosyaları penceresi; sahip portalı yeniden yazarken dokunulmadı.
  - **Ders.** Taşıma betiği `Dialog as Asking` gibi takma adları görmez; kabuğun bir penceresini anan modül paketi
    (Mimari) ya da hepsi bir arada programın sınaması onu adıyla sorar (`w.0.id() == "shortcuts"`), çünkü kabuk modülü
    paketlere açık değildir. Yeni bir kabuk dosyası CAD'in bir işlevini anarsa bağ tabanı aşılır: Hakkında'nın
    görünümü bu yüzden `view.rs`'te kaldı. Dokunulan iki arayüz metnindeki web atfı kaldırıldı.
- **BK-32, ikinci adım (29 Kasım 2026): komut satırları ve aileler.** Kabuğun komut çalıştırıcısı (`App::run`, 717
  satır) ön denetimlerden sonra sırası anlam taşıyan 25 adımlık bir zinciri, ardından 246 metin kollu bir eşleşmeyi
  yürütüyordu. Zincirin on adımı “kimlik bu özelliğin listesinde mi” sorusuydu, altısı kimliğe bakarak yanıtlayan
  kurallardı (araçlar, modüller, pafta tasarımcısı, bulut, hazır altlıklar, işlem araçları, kenetleme ayarları).
  - **Karar.** İki biçim (`shell/command_rows.rs`): **satır** (`Row`: kimlik ve işleyici) tek bir komuttur ve
    özelliğin kendi dosyasında durur; **aile** (`Family`) kimliğe bakarak yanıtlayan kuraldır. Programın listesi
    kökte `command_list.rs`'tedir (pencere ve kanca listeleri gibi; kabuk hiçbir komutu adıyla anmaz).
    `App::run` 46 satırdır: ön denetimler, satırın aranması (bir kez kurulan dizin), sonra aileler listedeki sırayla.
    Hiçbiri yanıtlamazsa “işleyicisi eksik”.
  - **Sıra neden gerekmez.** Bir komutun ya satırı ya ailesi vardır. Programların sınaması
    (`no_family_answers_a_command_that_has_a_row`; dört modülün parçaları kayıtlıyken) her satırın kimliğini çizimsiz
    ve çizimli programda her aileye sorar: hiçbiri yanıtlamaz. Satırlar bu yüzden önce aranır ve aralarında sıra yoktur;
    sıra yalnız ailelerin listesindedir ve zincirdeki sırayla aynıdır.
  - **İlk satırlar (102).** On özelliğin kendi listesi (sekmeler, alışveriş, proje, hesap, pano, görünüm komutları,
    gezinme, görünümler, formlar, çizimler arası alışveriş: 98 komut) tek satırla bağlandı
    (`command_rows::all(COMMANDS, |app, id| app.x_command(id))`); pafta kipinin zincire satır içi yazılmış dört komutu
    kendi dosyasında yöntem ve satır oldu (`rows!`). Büyük eşleşme `run_arm`'dadır ve son ailelerden biridir; kolları
    özelliklerine taşındıkça küçülür.
  - **Sınama.** Satırların tekliği ve katalogda oluşu; ailelerin adlarının tekliği; “çalışan her komutun işleyicisi
    var” (1 030 komut, çizimsiz ve çizimli); masaüstünün tamamı (2 621), dört modül paketi ve hepsi bir arada program
    yeşil.
  - **Kolların taşınması (aynı gün).** Büyük eşleşmenin kolu, çağırdığı `App` yönteminin tanımlandığı dosyaya satır
    olarak taşınır: `command_row!("kimlik", |app, id| …)`; metni olduğu gibi gider (`self` → `app`). Türün ve
    makronun adı `CommandRow` ve `command_row!`'dur: arayüz kodunun çoğu dosyası kitin `Row` ve `row!`'unu kullanır.
    Satırlar düz bir dizidir, biçimi `cargo fmt` verir. Taşımayı `scripts/dev/command_move.py` yapar (taşıma
    süresince depodadır): korumalı kolları, kimliksiz kuralları ve adı birkaç dosyada tanımlı yöntem çağıran kolları
    elle taşınmak üzere bırakır. Kolun andığı başka katman da gözetilir: “İşareti kaldır” ilk çağırdığı yöntemin
    (adres) değil döndürdüğü işin (arama) dosyasına yazıldı; yoksa CBS katmanı CAD'e yeni bir bağ kurardı
    (`module_deps.py` yakaladı).
    - İlk öbek: CBS katmanının 46 kolu, 36 dosyaya.
    - İkinci öbek: CAD katmanının 108 kolu, 58 dosyaya.
    - Üçüncü öbek: kabuğun 69 kolu betikle, kalan 31 kol elle. Korumalı iki çift tek satır oldu (Kaydet bulut
      projesinde sunucuya kaydeder; Esc, iptal edilecek iş yoksa tam ekrandan çıkar). Kimliği kuralla bulunan kollar
      aile oldu: proje türleri (`workspace.*`, türler katalogdan), seçim filtresinin türleri, grafik türleri, yazı
      araçları, kılavuz araçları, tipli katmanlar. Kat görünümünün üç komutu yazılı satırdır; sınama, eşleşmede kalan
      önek kuralının Üst kat ve Alt kat satırlarını da yanıtladığını yakaladı.
  - **Sonuç.** Büyük eşleşme (`run_arm`) kalktı; `shell/app/commands.rs` 1 087 satırdan 547'ye indi. 358 komut
    satırla çalışır (260'ı yazılı `command_row!`, 126 dosyada; 98'i on özelliğin kendi listesinden), kalanı 15
    aileyle: düzenleme oturumu, araçlar, modüller, pafta tasarımcısı, bulut, hazır altlıklar, işlem araçları,
    kenetleme ayarları, proje türleri, seçim türleri, grafikler, yazı araçları, kılavuz araçları, tipli katmanlar,
    pencereler. Yeni bir komut kendi dosyasına bir satır yazar (dosyanın satırları yoksa listeye bir satır daha);
    kabuğun çalıştırıcısına dokunmaz. Taşıma betiği silindi. Masaüstünün tamamı (2 621), dört modül paketi ve
    programların sınamaları yeşil; bölünmüş görünüm sahnesinin resmi çekildi ve bakıldı (üç görünüm, kendi
    ölçekleriyle).
  - **Komutun durumu satırın yanında (aynı gün).** Bir komutun çalışıp çalışamayacağı (`available`), açık görünüp
    görünmediği (`checked`) ve neden kapalı olduğu (`why_disabled`) kabuğun aynı dosyasında üç ayrı eşleşmedeydi
    (52, 44 ve 10 kol): bir aç-kapa komutu üç yere yazılırdı. Şimdi satır kendi durumunu söyler:
    `command_row!("draft.ortho", |app, _id| …).checked(|app, _id| app.draft.ortho)`; aile de aynı adlı alanlarla
    (`Family::new(ad, işleyici).checked(…).enabled(…).why(…)`). Bir özelliğin listesinden gelen satırlar durumu
    liste için tek işleyiciyle söyler (`all_saying`, `Says::Asks`: söyleyecek bir şeyi olmayan kimlik için “yok”).
    Üç işlev birkaç satırdır: satır varsa o söyler, yoksa aileler sırayla; hiçbiri söylemezse her komutun genel
    kuralı kalır (tipli etkin katmana yazamayan çizim aracı, seçilenlerin türünü almayan seçim aracı).
  - **Davranışın kanıtı.** Eski üç eşleşme silinmeden önce yenisiyle yan yana duruyordu; programların sınaması
    kataloğun 1 039 komutunu on iki program durumunda (çizimsiz, çizimli, CAD ve CBS projesi, hepsi ve tek nesne
    seçili, çizgi çizilirken, kilitlerle, aç-kapaların hepsi çevrilmiş, bölünmüş görünüm, geride bırakılmış görünüm,
    geri alınmış adım) iki yoldan sorup karşılaştırdı: fark yok. Karşılaştırmanın gördüğü, iki satır bilerek
    bozularak denendi (13 fark bildirdi). Eski işlevler ve geçici sınama aynı işte silindi. Kalıcı sınama
    (`no_family_answers_a_command_that_has_a_row`) artık durumu da sorar: satırı olan komut için hiçbir aile ne
    çalıştırır ne durum söyler.
  - **BK-32'nin sonucu.** `shell/app/commands.rs` 1 087 satırdan 309'a indi; içinde komut adı taşıyan tek yer kabuğun
    kendi dokuz satırıdır. Yeni bir komut (işleyicisi, açık mı, işaretli mi, neden kapalı) özelliğin kendi dosyasında
    tek satırda yazılır. Masaüstünün tamamı (2 621), dört modül paketi ve programların sınamaları yeşil; kenet
    menüsünün resmi çekildi ve bakıldı (işaretler, kapalı gezinme düğmeleri ve durum çubuğundaki aç-kapalar yerinde).
    Kabuktan CBS katmanına bağ sayısı 41'den 40'a indi.
- **BK-34, ilk adım (29 Kasım 2026): masaüstü çekirdeğinin katmanları gerçek modül.** `apps/desktop/src/lib.rs` 298
  modülü kökte bildiriyordu; 294'ü `#[path = "shell/…"]`, `"cad/…"` ya da `"gis/…"` ile. Klasör Rust modülü değildi:
  katmanı derleyici değil betik görüyordu, ve dosya son 30 günde 381 commit aldı (her yeni dosya ona bir satır yazar).
  - **Karar.** Her katmanın klasörü kendi modüllerini bildirir: `shell/mod.rs` (111), `cad/mod.rs` (112),
    `gis/mod.rs` (71), ada göre sıralı. `lib.rs` üçünü yükler (`shell_layer`, `cad_layer`, `gis_layer`; `gis` adı
    CBS katmanının durum modülünündür) ve bildirdiklerini kökten yeniden dışa aktarır (`pub use cad_layer::*`):
    `crate::blocks` yolu `crate::cad_layer::blocks`'tur, çağıran hiçbir satır değişmedi. Kökte özel olan modüller
    katmanında `pub(crate)` oldu (kökte özel, bütün crate'e açık demekti). `lib.rs` 623 satırdan 37'ye indi: üç
    katman, kökteki üç liste (pencereler, kancalar, komutlar), başlatıcı ve sınama takımlarının bildirimi.
  - **Bir sınırlama.** `pub(in crate::blocks_panel)` gibi sınırlı görünürlükler yeniden dışa aktarılan yoldan
    çözülemez (E0578); yedi yerde gerçek yol yazıldı (`pub(in crate::cad_layer::blocks_panel)`).
  - **Bekçi.** `module_deps.py` modülün katmanını `lib.rs`'teki `#[path]`'ten okuyordu. Taşımadan sonra, betik
    güncellenmeden koşulunca dört yönün hepsini sıfıra yakın saydı (77 → 1, 41 → 1, 30 → 0, 54 → 0): hiçbir şey
    okumayan denetim her şeyi geçirir. Betik katmanı üç `mod.rs`'ten okur ve bir katmanda hiç modül bulamazsa
    hatayla durur. Güncel sayılar taşımadan öncekiyle aynıdır (kabuk → CAD 77, CAD → CBS 30, CBS → CAD 54; kabuk → CBS
    BK-32 ile 41'den 40'a inmişti, taban o kadar küçültüldü). Kabuğun sınır sınaması da CBS modüllerini `gis/mod.rs`'ten
    okur.
  - **Sınama.** Davranış değişmez (yalnız bildirimlerin yeri değişti); bütün çalışma alanı derlenir, masaüstünün
    tamamı (2 621), dört modül paketi ve programların sınamaları yeşil. Resim çekilmedi: çalışan kodda değişiklik yok.
  - **İkinci adım (aynı gün): uygulama katmanı.** `crates/native/application/src/lib.rs` (1 785 satır; son 30 günde
    en çok değişen ikinci Rust dosyası) 625 modülü `#[path]` ile kökte bildiriyordu, 353'ü bir disiplinin özelliğinin
    arkasında. Beş klasör kendi modüllerini bildirir: `core/mod.rs` 187, `arch/mod.rs` 103, `gis/mod.rs` 145,
    `map/mod.rs` 54, `road/mod.rs` 136; her bildirim özellik koşuluyla birlikte taşındı. Klasörün modülü her zaman
    derlenir (`core_layer`, `arch_layer`…; `core` adı standart kitaplığın crate'idir), koşul modülün kendi satırındadır:
    bir disiplinin, her programın ulaştığı birkaç dosyası koşulsuz kalır. `lib.rs` 160 satırdır ve bildirilenleri
    kökten yeniden dışa aktarır; dağıtım satırlarındaki ve öbür crate'lerdeki yollar (`crate::registry`,
    `kentos_native_application::…`) değişmedi. Kökün belge yorumundaki kaldırılmış web atfı düzeltildi.
  - **Sınama.** Özellik sınaması (`tests/all/module_features.rs`) modülleri ve koşullarını beş `mod.rs`'ten okur ve
    600'den az modül bulursa durur. Bütün çalışma alanı derlenir; tek modüllü 17 derleme (`make check-modules`:
    modülsüz ve her modülle tek tek; hata da uyarı da kırmızı) yeşildir: koşullar yerinde. Uygulama katmanının (983),
    başsız konağın (194) ve MCP'nin (313) sınamaları yeşil.
  - **Commit'in iletisi eksik.** Bu adım `aa7fe364c` commit'indedir; iletisi yalnız madde tarifinin web adımlarından
    arındırılmasını (BK-87) söyler. İki iş ayrı commit'lenecekken, hazırlanan ilk commit geri çevrilince (hazırlanmamış
    değişiklik kalmıştı) ikincisi ikisini birden aldı ve itildi. İçerik doğrulandığı gibidir; geçmiş, sahibe sorulmadan
    yeniden yazılmaz, o yüzden düzeltme bu kayıttır.
- **BK-40, ilk adım (29 Kasım 2026): dev işlevler.** Ölçüm yeniden yapıldı. İşlev boyu, metinleri (çok satırlı ve ham
  olanlar dahil), karakterleri ve yorumları ayıklayan bir tarayıcıyla sayılır; ilk hızlı sayım çok satırlı metinlerde
  ayraçları yanlış eşliyordu (yeni ayrılan iki işlevi hiç görmedi), o yüzden atıldı. Sınama dosyaları ve dosya içi
  sınama modülleri dışında 56 439 işlevden 800 satırı geçen 16'ydı; planın 25'inden dokuzu Aşama 2 ve 3'te kalkmıştı.
  - **Öznitelikler'in hücre yazımı.** `cad/properties/commit.rs::commit` 1 640 satırdı: bir hücrenin metnini çizime
    yazan tek işlev, alan türüne göre 35 kollu bir eşleşme. Yapının hücreleri ardışık 975 satırdı ve ayrı dosyaya
    (`commit_building.rs`) iki işlev olarak taşındı: `element` (açıklık, mahal, döşeme, giydirme cephe, duvar; 543
    satır) ve `arch_field` (mimari alanlar, işaret ve etiketler; 517 satır). Kollar metniyle taşındı; 76 `return`
    `Some(…)` oldu, yapıya ait olmayan alan “yok” verir ve `commit` sürer (665 satır). Uzunluk okuyan kapanış ortak
    işlev oldu (`length_in`). Kollar ayrı alan türleri olduğu için sıra değişmedi.
  - **Sınama.** Çalışma alanı derlenir; masaüstünün tamamı (2 621), dört modül paketi (Mimari 211) ve programların
    sınamaları yeşil.
  - **Form tasarımcısının adımı (aynı gün).** `gis/forms/designer/step.rs::forms_step` 1 616 satırdı: Formlar
    penceresinin 131 olayını tek eşleşmede işliyordu. Kollar konularına göre ardışık dokuz öbekti (formların listesi,
    eklenen öğeler, bölüm kitaplığı ve yorumlar, eylemler ve içerik, arama ve ilişkili listeler, sıra, iş akışı, öğenin
    değerleri, kaydetme); her öbek kendi işlevi oldu (en uzunu 393 satır), dört dosyada. `forms_step` 171 satırdır
    (110'u olayları adıyla sayan eşleşme; commit `45a9e055b`'nin iletisindeki “60 satır” yanlıştır, biçimlenmeden önce
    tahmin edilmişti): pencerenin kopyasını alır, olayın işlevini seçer, biten adımın taslağını tutar. Olayın hangi işleve gittiği tek bir
    eşleşmede yazılıdır; her olay orada bir kez anılır ve derleyici eksik olayı kabul etmez. İşlev pencereyi değerle alır
    ve geri verir (`Stepped::Kept`), kendi başına yanıtlarsa görevini (`Left`); kolların metni bu yüzden değişmedi
    (39 `return` sarıldı). Öbeğin kolu eksikse (`Other`) program bunu söyler.
  - Sınama: çalışma alanı derlenir; masaüstünün tamamı (2 621), dört modül paketi ve programların sınamaları yeşil;
    tasarımcının bir sahnesinin resmi çekildi ve bakıldı (liste, öğeler, ilişkili listenin eylem düğmeleri yerinde).
  - **Öznitelikler'in nesne satırları (aynı gün).** `cad/properties/rows/entity.rs::entity_sections` 1 236 satırdı;
    912'si nesnenin türüne göre geometri satırlarını kuran bir eşleşmeydi (25 kol). Büyük yedi kol (çatı 145, ölçü 161,
    yazı 43, tablo 55, çoklu çizgi ya da alan 104, blok 133, resim 57) `entity.rs`'in alt dosyalarına
    (`entity/roof.rs`, `notes.rs`, `shapes.rs`) birer işlev olarak taşındı; işlev nesnenin kitini (`Kit`: belge,
    nesne, kilit, biçim, ölçüler) alır ve satırlarını döndürür. Kolun kullandığı yerel adlar (`edit`, `len`,
    `metres`, `number`…) işlevin başında aynı tanımla kurulur; kolun metni değişmedi, kollar ayrı türler olduğu için
    sıra da değişmedi. `entity_sections` 545 satırdır.
  - Sınama: masaüstünün tamamı (2 621), dört modül paketi ve programların sınamaları yeşil; bir bloğun Öznitelikler'inin
    resmi çekildi ve bakıldı (Geometri satırları yerinde).
  - **Mimari öğelerin satırları (aynı gün).** `cad/properties/rows/arch.rs::rows` 847 satırdı (dokuz kollu eşleşme).
    Kolon (175), merdiven (156) ve kiriş (131) `arch/structure.rs`'e, görünüş işareti (86) ve etiket (76)
    `arch/marks.rs`'e kendi işlevleri olarak taşındı; `rows` 228 satırdır. Merdiven kolunun içindeki `return out;`
    o ana dek kurulan satırları döndürür; eşleşmeden sonra yalnız `out` geldiği için kendi işlevinde de aynı sonucu
    verir. Masaüstünün tamamı, dört modül paketi ve programların sınamaları yeşil; bir kolonun Öznitelikler'inin
    resmi çekildi ve bakıldı.
  - **Form denetçisi (aynı gün).** `gis/forms/designer_view/inspector.rs::forms_inspector` 888 satırdı (öğenin
    türüne göre dokuz kol). Alanın kolu (391) bütün bölmeyi kendisi döndürüyordu; aynı imzalı kendi yöntemi oldu
    (`forms_inspector_field`). İlişkili listenin (130) ve eylemin (125) kolları sütunu alıp geri veren yöntemler oldu.
    Kolların kullandığı kapanışlar (`input`, `rule_in`, `rule_row`, `error_of`) yöntemin başında aynı tanımla kurulur.
    `forms_inspector` 245 satırdır. Masaüstünün tamamı, dört modül paketi ve programların sınamaları yeşil;
    tasarımcının resmi çekildi ve bakıldı.
  - **Arayüz kitinin ikonları (aynı gün).** `crates/ui/src/icon/draw.rs::draw` 809 satırdı: 89 kollu, joker kolsuz bir
    eşleşme. İkinci yarısı (45 kol) `draw_more`'a taşındı. `draw` onları adıyla `draw_more`'a gönderir, `draw_more`
    `draw`'ınkileri adıyla boş kola bağlar: iki eşleşme de joker kolsuz kalır, yeni bir ikon ikisine de yazılmadan
    derlenmez. 89 kolun gövdesi eski dosyayla satır satır karşılaştırıldı: aynı. Kitin sınamaları (372) yeşil.
  - **Mutfak dizisinin yerleşimi (aynı gün).** `crates/native/domain/src/casework.rs::lay_casework` 895 satırdı. İlk
    139 satırı tarifin denetimleriydi (13 ret: kat, dolgu uçları, uç ve köşe noktaları, kolların sonluluğu, köşe sayısı,
    kolların uzunluğu, derinlik, köşelerin dikliği ve yönü, modül ayarlarının tekliği); bunlar `casework/checks.rs`'te
    `casework_checks` oldu ve yerleşime ne verdiklerini bir yapıyla söyler (`Checked`: yol, kollar, modül ayarları, yan,
    modül eni, derinlik). Retler aynı sırayla, aynı yoldan döner (`?`). `lay_casework` 765 satırdır; dosya 2 029
    satırdan sınırın altına indi ve boy tabanından çıktı. Belge crate'inin (48) ve uygulama katmanının (983; tezgâh
    komutlarının ortak durumları dahil) sınamaları yeşil.
  - **Harita ölçü işinin düzenlemesi (aynı gün).** `map/map_survey_edit.rs::check` 1 338 satırdı: 22 kollu, joker
    kolsuz bir eşleşme; üç işlemin (Çıkar, Al, Düzelt) önce korumalı, sonra korumasız kolu vardır, sıraları anlamlıdır.
    Kollar konularına göre üç öbek işlevine ayrıldı: kampanya ve oturum (232 satır), çözüm (588; aynı işlemin korumalı
    ve korumasız kolları aynı öbekte, sırasıyla), ağ, temel ve bilinen noktalar ile kaldırma (593). Her öbek kendi
    dosyasındadır (`map_survey_edit/edit_campaigns.rs`, `edit_solutions.rs`, `edit_network.rs`). `check` 26 satırdır:
    işlemi öbeğine gönderen eşleşme her işlemi adıyla anar; her öbeğin eşleşmesi de öbürlerinin işlemlerini adıyla bir
    kola bağlar (programın kusurunu söyleyen ret), böylece hiçbir eşleşmede joker kol yoktur ve yeni bir işlem üç
    yere de yazılmadan derlenmez. Dosya 2 423 satırdan 1 116'ya indi ve boy tabanından çıktı. Uygulama katmanının
    sınamaları (983; ölçü işinin ortak durumları dahil) ve Harita paketi yeşil; tek modüllü derlemeler koşuldu.
  - **Yönetmelik denetiminin bulguları (aynı gün).** `arch/regulation_audit.rs::findings` 1 178 satırdı: maddeleri
    sırayla denetleyen tek işlev. Dört bölümü (rampalar 71, ışıklık ve hava bacaları 108, asansörler 201, kesitler 123)
    kendi işlevleri oldu; her biri yalnız okuduğu değerleri (belge, mahaller, katlar, kabinler, ortak merdivenler,
    yerel kural) ve bulguyu ekleyen kapanışı (`push`) alır. Bölümlerin önceki bölümlere bıraktığı bir değer yoktu (bir
    tarayıcıyla denetlendi); bulguların sırası aynıdır. `findings` 679 satırdır. Uygulama katmanının (983) ve Mimari
    paketinin (211) sınamaları yeşil. Dosya bütünüyle Mimari'nin özelliğinin arkasındadır ve özellik koşulu
    değişmedi; tek modüllü derlemeler bu adımda yeniden koşulmadı.
  - **`.kcad`'ın şema seçimi (aynı gün).** `kcad/src/encode/schema.rs::schema_of` 2 174 satırdı: en yeni alandan
    eskisine giden bir koşullar zinciri (her şema bir `if … { return … }`). İçinde tanımlı 22 yardımcı işlev (katman
    ağacını gezen `snaps`, `services`, `temporal`…) hiçbir şey yakalamadığı için modül düzeyine çıkarıldı. Zincir, yerel
    kapanışların hiçbirinin kesimden sonra kullanılmadığı noktalardan (bir tarayıcıyla bulundu) dört parçaya bölündü:
    257'den, 193'ten, 150'den ve 66'dan aşağı (507, 349, 677, 500 satır); ilk üçü `Option` döndürür, `schema_of`
    onları sırayla dener (`or_else`), sonuncusu 2'ye dek iner. Sıra aynı olduğu için her çizim aynı şemayı alır. Eski
    yarı `schema/older.rs`'tedir; dosya 2 304 satırdan 1 171'e indi ve boy tabanından çıktı. `kentos-kcad`'ın
    sınamaları (299; şema sınırlarının ve bayt bayt aynı kalan çizimlerin sınamaları dahil) ve masaüstünün dosya
    sınamaları (297) yeşil. Bu iş BK-60'ın (şema zincirini dondurmak) yerine geçmez.
  - **`.kcad`'ın kod çözücüleri ve yazıcıları (aynı gün).** Dört işlev nesnenin türüne ya da alanın anahtarına göre
    tek bir eşleşmeydi. Hepsi satır sayısına göre dengelenmiş ardışık parçalara bölündü, sırası korunarak:
    - `columns/pack.rs::geometry` (1 242) ve `encode/objects.rs::object` (1 345) joker kolsuz `match entity`'dir: ilk
      parça sonraki parçaların türlerini adıyla sonrakine gönderir, sonrakiler öncekilerin türlerini adıyla boş kola
      bağlar; hiçbir eşleşmede joker kol yoktur, yeni bir tür bütün parçalara yazılmadan derlenmez. Yazıcının kolları
      erken `Ok` ile dönmüyordu (denetlendi), bu yüzden sonraki parçanın sonucu `?` ile alınır ve eşleşmeden sonraki
      ortak alanlar eskisi gibi yazılır.
    - `columns/unpack.rs::geometry` (1 601) sayısal tür kodlarıyla, `decode/objects/object.rs::object` (1 459) alan
      anahtarlarıyla eşleşir; ikisinin de son kolu bilinmeyeni reddeder. Her parçanın son kolu bir sonrakine gönderir,
      özgün ret son parçadadır; denenme sırası aynıdır.
    Sonuç: 696 + 589, 642 + 491 + 308, 592 + 557 + 477, 732 + 369 + 366 satır; sonraki parçalar alt dosyalarda
    (`columns/unpack/parts.rs`, `decode/objects/object/keys.rs`, `encode/objects/kinds.rs`); `unpack.rs` ve
    `objects.rs` boy tabanından çıktı. Taşınan göreli yollar (`super::…`) bir düzey derinleştirildi.
  - **Sınama.** `kentos-kcad` (299), başsız konak (194) ve masaüstünün dosya sınamaları (431) yeşil; bağımsız Python
    okuyucusunun denetimi (`kcad_v2_reference.py --check`: 1 896 dosya, beklenenle aynı) temiz.
  - **IFC yazıcısının yapısı (aynı gün).** `crates/shared/ifc/src/arch.rs::building` 2 051 satırdı: yapıyı yazan uzun
    bir boru hattı, aşamaları ortak yerel değişkenlerle birbirine bağlı. Her aşamanın neyi okuduğu, neyi değiştirdiği
    ve sonrakilere ne bıraktığı bir tarayıcıyla çıkarıldı; on bir aşama `arch/stages.rs`'te kendi işlevi oldu:
    yapı öğeleri (207 satır), giydirme cephe ve korkuluklar, dış duvarlar (`IsExternal`), açıklıklar, bacalar,
    mahaller (255), kat yükseklikleri, yazarın beyanları, emsal bölgeleri ve birim grupları, katman setleri ve tipler
    (282), mahallerin kaplamaları. İşlev okuduğunu paylaşılan referansla, değiştirdiğini `&mut` ile alır ve
    sonrakilerin okuduğunu döndürür; aşamaların sırası aynıdır. Plan bir “kurucu” yapı önermişti; aşamalar arasındaki
    bağlar ölçülünce (aşama başına 3–11 değer) açık parametreler daha az değişiklikle aynı ayrımı verdi.
    `building` 757 satırdır; `arch.rs` 3 050 satırdan 1 757'ye indi ve boy tabanından çıktı.
  - **Sınama.** `kentos-ifc` (`--features view`, 112), uygulama katmanı (983; Mimari'nin IFC komutlarının ortak
    durumları dahil), Mimari paketi (211) ve masaüstünün IFC sınamaları yeşil.
  - **Sunucunun değişiklik işlemi (aynı gün).** `crates/server/application/src/changes.rs::commit_in` 980 satırdı.
    Projenin yamasının denetimleri (servisler, ayarlar, ağlar, pafta kitabı, diziler, ölçü setleri, mutfak dizileri,
    kısıtlar, koordinat sistemi; 88 satır) `check_patch`'e, yazma adımı (nesneler ve blok tanımları, sürümler, silinenler,
    olaylar; 115 satır) `write_changes`'e taşındı; ikisi de işlemi (`tx`) alan `async` işlevlerdir ve aynı sırada,
    aynı işlemin içinde koşar; `changes/commit_steps.rs`'tedir. `commit_in` 788 satırdır, dosya 2 343 satırdan 2 154'e indi. Sınamalar
    işlevler alt dosyaya alınmadan önce koşuldu; alt dosyaya taşıma yalnız yerlerini değiştirdi ve derlendi. Sunucunun sınamaları geçici bir PostGIS üstünde
    (`KENTOS_TEST_DB=required`, atlanmadan) yeşil: 93 + 167.
  - **BK-40'ın sonucu.** 800 satırı geçen üretim işlevi kalmadı (56 497 işlevden; plan 25 saymıştı, Aşama 2 ve 3
    dokuzunu kaldırmıştı). Bölmeler kolları ve aşamaları metinleriyle taşıdı; joker kolsuz eşleşmeler joker kolsuz kaldı.
    Boy tabanından 8 dosya çıktı. Maddenin ikinci yarısı (tabandaki dosyaların bölünmesi) da aynı gün bitti: taban boştur.
  - **Tabandaki dosyalar (aynı gün).** Yöntem: dosyanın kendi bölüm başlıkları (`// ── …`) ya da konuları alt dosya
    olur; alt dosya `use super::*;` ile başlar, üst dosya onu `pub use …::*` ile yeniden dışa aktarır, böylece hiçbir
    yol değişmez; alt dosyaya geçen özel öğeler ve yapı alanları `pub(super)` olur. İlki
    `native/application/src/gis/sources/mod.rs` (3 876 → 2 127): veri kaynaklarının üç komutu kendi dosyalarında.
    Sonra sekiz dosyanın dosya içi sınama modülü yanındaki `<ad>_tests.rs` dosyasına alındı
    (`#[cfg(test)] #[path = "<ad>_tests.rs"] mod tests;`; modülün yolu ve sınamaların adları değişmez); sekizi de
    sınırın altına indi ve tabandan çıktı. Sınamalar koşuldu: IFC yapısı (12), `geometry-core` (796), `kentos-ncz`
    (26), tablo düzenleme (5); taşınan her modülün sınamaları koşanlar arasında. `geographiclib-rs`'in sınamaları bu
    işten önce de derlenmiyordu (`approx` geliştirme bağımlılığı yazılı değil); yeni bağımlılık sahibin onayını ister.
    Ardından bölüm başlığı taşıyan dosyalar aynı yolla bölündü (`maplibre`, `qml`, eklenti paneli, mimari araçlar,
    profil dosyaları, mimari denetim, pafta işlemleri, stil kurucusu, stil yığınları). Alt dosyaya geçen kalıtsal
    yöntemler de `pub(super)` olur; `#[path]` ile yüklenen bir dosyanın çocukları kendi yollarını yazar; alt dosyada
    üst dosyaya göreli `super::` yolları bir düzey derinleşir; adı zaten kullanılan bir alt modül adı seçilmez
    (`thematic` → `renderers`). Taban 71 dosyadan 54'e indi; her adımda ilgili crate'in sınamaları ve çalışma alanı
    yeşil.
    Sınama dosyalarında yardımcılar dosyada kalır, `#[test]` işlevleri konularına göre alt dosyalara gider; sınamanın
    adı yeni modül yolunu alır, `include_str!`/`include_bytes!` yolları bir düzey derinleşir; bütünleşik sınama dosyası
    bir crate köküdür, çocukları `#[path]` ile kendi klasöründen adlandırılır (cargo onları ayrı sınama hedefi sanmasın).
    Her bölmeden sonra taşınan sınamaların sayısı eskisiyle karşılaştırıldı. Taban 44 dosyaya indi.
    Tek bir büyük `impl` bloğu taşıyan dosyalarda yöntemler konularına göre alt dosyalarda aynı türün ayrı `impl`
    bloklarına gider (`pub(super)`); üst dosyaya göreli yollar bir düzey derinleşir. Böyle bölünenler: arayüz kitinin
    yuva alanı (model, yerleşim, `Widget` uygulaması), DXF yazıcısı, raster işi. Taban 41 dosyadır.
    Kalan 41 dosya da aynı üç yolla bölündü (bölüm ya da işlev öbeği, `impl` konusu, sınama konusu); dosya içi
    `mod x { … }` blokları kendi dosyalarına alındı, modül ağacı değişmedi. İki ders: bir alt modüle verilen ad üst
    dosyanın kullandığı bir dış modülün adıysa çakışır (`context_menu`'nün `overlay`'i iced'in modülüdür,
    `menu_overlay` oldu); `use super::*` ile gelen ad hem işlev hem makroysa (`iced::widget::column`) alt dosya onu
    açıkça adlandırır. Boy bekçisi ve platform matematiği bekçisi yalnız Git'in bildiği dosyaları sayar: yeni alt
    dosyalar eklenmeden koşulursa sayılar yanlış düşer. **Taban boştur** (71 → 0, 29 Kasım 2026); 2 000 satırı geçen
    Rust dosyası yok. Sunucunun veritabanı sınamaları geçici PostGIS'te yeşil (167); PostGIS sürücüsünün uçtan uca
    sınaması bu makinede koşulamadı (betiğin `psycopg2`'si ve GDAL'ı yok), taşınan sınamaları derleniyor.
- **BK-35 (29 Kasım 2026): kabuğun modül adına göre dalları.** Bekçi kabukta 36, CAD katmanında 7 dal sayıyordu
  (`Module::Architecture | Map | Gis | Road`). Okununca: kabuktakilerin 12'si ve CAD'dekilerin 7'si dosya içi sınama
  modülündeydi (bir modülün programı gibi davranan sınamalar); gerçek dal kabukta 24, CAD'de sıfırdı. Bekçi artık
  `#[cfg(test)] mod … { }` bloklarını saymaz.
  - **Karar.** Gerçek dalların 17'si modülün kendi programının sözleri ve iki bayrağıydı; modülün profiline taşındı
    (`shell/module_profile.rs`; dört modül paketinin `profile.rs`'i ve hepsi bir arada programın `NoProject`'i):
    `program()` (başlangıç ekranında Yeni'nin ve Aç'ın altındaki satır, uygulama menüsünde Yeni'nin notu, yeni proje
    penceresinin başlığı), `stores_projects()` (projeleri veri kaynağında tutar mı), `program_tab()` (programın şeritte
    görünür tuttuğu sekme). Kabuk `program_profile(self.program)`'a sorar, modülün adını anmaz.
  - **Profile gitmeyen.** “Yeni hiçbir şey sormaz, projeyi hemen açar” (KentOS Mimari) önce profile yazıldı; çekirdeğin
    52 sınaması kırıldı: bina sınamaları çekirdekte, Mimari'nin paketi olmadan koşar ve profili bulamaz. Bu bir
    arayüz yerleşimi değil, modülün programının davranışıdır; modülün ortak tanımına yazıldı
    (`kentos_launch::Module::new_at_once`, `note` ve `title`'ın yanına). Kabuk yine ad anmaz.
  - **Sonuç.** Kabukta 7 dal kaldı (taban 36 → 7), CAD'de 0 (7 → 0): katalogdan modülün komut kümesinin kurulması
    (2; açılışta, profiller kaydolmadan önce çalışabilir), yeni proje sihirbazında CBS ile CAD işinin ayrımı (4) ve
    Mimari'nin ad tablosu (1).
  - **Sınama.** Programların sınaması (`a_module_s_start_page_says_its_own_words`; dört modülün parçaları kayıtlıyken)
    her modülün başlangıç ekranında kendi iki satırını arar ve dördünün birbirinden farklı olduğunu denetler.
    Masaüstünün tamamı (2 621), dört modül paketi, programların sınamaları ve `kentos-launch` yeşil. Harita'nın ve
    Mimari'nin başlangıç ekranlarının resmi çekildi ve bakıldı (sözler modülün kendi sözleri, Mimari'de Mimari sekmesi
    görünür).
  - **Yan düzeltme (ayrı commit).** Tam takımda bir kez kırmızı olan form taslağı sınaması bir yarıştı: yazan iş
    parçacığı görev yapılırken başlar, sınama ise düzenlemeden hemen sonra dosyanın henüz yazılmadığını savlıyordu.
    Sınama artık kesin olanı sorar (yazma dışarıda mı).
- **BK-31 ertelendi; karar sahibindir (29 Kasım 2026).** Plan CAD katmanının durumunu CBS'ninki gibi gruplamayı
  öngörüyordu (`App.cad`, `Message::Cad`, `Dialog::Cad`). BK-30, 32 ve 33'ten sonra kodda ölçüldü: `App` 230 alan (59'u
  CAD katmanının türünü tutar, bunların 33'ü pencere durumu), `Message` 160 kol (40'ı CAD), `Dialog` 35 kol (2'si CAD).
  Bulgu C2'nin şikâyeti (her özellik aynı merkezî dosyaları düzenliyor) pencere, komut ve kanca için kapandı: üçü de
  kendi dosyasına ve kökteki bir listeye yazılıyor. Gruplama yazılan yer sayısını azaltmaz; alanı `shell/app.rs`'ten
  CAD katmanının bir dosyasına taşır, karşılığında 59 alanın binlerce kullanımı yeniden adlanır. **Öneri:** yapılmasın;
  çekirdeğin kabuk, CAD ve CBS katmanlarına bölünmesi gündeme gelirse (sahibin beklettiği iş) onun adımı olsun. Yeni
  pencereler durumunu `DialogStates`'te tutar; `App`'e alan eklemez.
- **BK-33, ilk adım (29 Kasım 2026): ertelenen işlerin tek kuyruğu.** Bir araç, güncelleme bitince yapılacak işi
  kabuktan ister (dosya penceresi açmak, iş parçacığında değer okumak, ağa soru sormak, komut çalıştırmak). Bunlar
  `App`'in altı ayrı alanındaydı (`text_file_wanted`, `image_file_wanted`, `raster_values_wanted`,
  `cloud_query_wanted`, `network_wanted`, `command_wanted`): her biri ayrı kurulur, çizimden çıkılırken altı satırla
  ayrı ayrı temizlenirdi; yedinci bir iş yedi yere dokunurdu.
  - **Karar.** Tek kuyruk: `shell/asked.rs`'te `Ask` (altı kol) ve `Asked` (`push`, `take`, `took`, `clear`);
    `App::asked`. Her kanca kendi kolunu istenen sırayla alır (`take`), ötekiler kuyrukta kendi kancasını bekler;
    çizimden çıkılınca kuyruk tek satırla boşalır. Kancaların sırası değişmedi, bu yüzden davranış da değişmedi:
    aynı türden işler eskiden de kendi alanında istenen sırayla dururdu.
  - **Sınama.** Kuyruğun kendi sınaması (her kanca kendininkini sırayla alır, alınmayan kalır); masaüstünün tamamı
    (2 618), dört modül paketi ve hepsi bir arada program yeşil. Ağ araçlarının sorusunu CBS paketi kendi kancasında
    alır (`kentos_desktop::asked::Ask::Network`).
- **BK-33, ikinci adım (29 Kasım 2026): ileti sonrası kancaların listesi.** Kabuğun `update`'i her iletiden sonra 63
  çağrı yapıyordu (`follow_*`, `*_tasks`): 155 satırlık bir işlevin içinde, üç ayrı `Task::batch`'e dağılmış; hangi
  çağrının hangisinden sonra gelmesi gerektiği yanındaki yorumda yazılıydı. Yeni bir özellik kancasını bu işlevin
  ortasına elle eklerdi.
  - **Karar.** Kancalar tek sıralı listedir: `apps/desktop/src/after_list.rs` (kökte, pencere listesi gibi: kabuk
    hiçbir özelliği adıyla anmaz), 62 satır (macOS dışında 61). Tür ve koşucu `shell/after.rs`'tedir: `Hook` (ad,
    sonra geldikleri, işlev), `Pass` (iletiden önceki görünüm, kilitler, “yalnız fare hareketi”), `App::after`.
    Satır `hook!(ad)` (`App::ad`'ı çağırır) ya da `hook!(ad, |app, pass| …)` biçimindedir; sonuç görev de olabilir,
    hiçbir şey de (`Followed`). `update` 36 satırdır: iletiden önceki durumu alır, iletiyi işler, listeyi koşar.
  - **Sıra listede tutulur.** Başka bir kancadan sonra gelmesi gereken satır bunu söyler (`.after(&["…"])`);
    listenin sınaması her kancanın bir kez yazıldığını ve adını verdiklerinden sonra geldiğini denetler. Yorumların
    söylediği üç sıra yazıldı: tuş ipuçları seçimin sekmesinden sonra, ileti günlüğü komut geçmişinden sonra, veri
    katmanlarının kapsamı genel bakıştan sonra. 3B görünüm, IFC modeli ve ayrı pencerelerin sırası tek satırın
    gövdesindedir.
  - **Davranış değişmedi.** Eski işlevdeki çağrı sırası ile listenin sırası mekanik olarak karşılaştırıldı: 63 çağrı,
    aynı sıra. Görevlerin birleştirilme biçimi de aynıdır: eskiden ayrı birleştirilen iki kanca (veri kapsamları ve
    macOS erişilebilirliği) satırında `apart` taşır, koşucu onları eskisi gibi ayrı `Task::batch`'e koyar; böylece aynı
    anda hazır olan iletilerin geliş sırası da korunur. `apart`'ı kaldırmak o sırayı değiştirebilir; istenirse ayrı iştir.
  - **Ölçüm (C4'ün maliyeti).** `after_list::tests::cost` fare hareketinde her kancanın süresini okur (2 000 geçiş;
    Apple M5, macOS 27.2.1, rustc 1.100.0, geliştirme derlemesi: iyileştirmesiz, yani üst sınır; kancaların görevleri
    çalıştırılmaz). Dört durumda (13 ve 20 013 nesne; araçsız ve çizgi çizilirken) güncellemenin tamamı 20–26 µs,
    iletinin kendisi 3,6–9,3 µs, 62 kancanın toplamı 13,0–13,4 µs. En pahalı beşi: `follow_layout` 2,0,
    `data_extents_tasks` 1,4, `data_rows_tasks` 1,3, `own_windows` 0,8, `data_table_tasks` 0,5 µs; hiçbiri çizimin
    büyüklüğüyle artmıyor. 120 Hz'te bir karenin (8,3 ms) yüzde 0,3'ü. Sonuç: kancaları iletiye göre seçmek (fare
    hareketinde atlamak) bugün gerekmiyor; bulgunun “her iletide her şey yoklanıyor” yarısı ölçümle kapandı, ölçüm
    yeniden bakılabilsin diye depodadır.
  - **Sınama.** Listenin sınaması; masaüstünün tamamı (2 619), dört modül paketi ve hepsi bir arada program yeşil.
    Çoklu çizgi çizilirken bir sahnenin resmi çekildi ve bakıldı (yakalama işareti, yay önizlemesi, değer kutusu,
    komut satırı yerinde).
- **BK-21'in sonucu.** Bir komutun elle yazıldığı yerler 11–15'ten altıya indi: (1) kimlik sabiti ve türleri
  (sözleşme dosyası), (2) komut tablosunda bir satır (kimlik, sürüm, kim çalıştırır, girdi, çıktı, plan),
  (3) kataloğun konusundaki dosyada tanım işlevi ve parçanın sıra listesinde adı, (4) yetenekler, (5) işleyicinin
  dosyası, (6) disiplinin dağıtımında bir satır. Kimlik ile girdi türünün eşlemesi dört yerine bir kez yazılır.
  Kalkanlar: `example_inputs.rs` (1 568 satır), çıktı eşlemesi (1 240), `DESKTOP_COMMANDS` (2 089), `FILE_COMMANDS`
  listesi, dağıtımdaki türler (1 645), kaydın ve koşucunun içe aktarma listeleri (443), koşucunun dağıtımı (1 345)
  ve `impl Input`'ları (4 841), tanımlardaki beş alan ve konak (yaklaşık 2 500 satır).
- **BK-91 (7 Aralık 2026): noktanın sembol boyu ve bağlı nesnesi sunucuda kalır.** Bulut veritabanı projesinde
  geometrisi kaynak olan nokta (`source_kind = 'geom'`) kaydedilince `symbolPlace`'ini (ADR 9377) ve `symbolOf`'unu
  (ADR 9378) yitiriyordu: satırın sütunları ikisini tutmuyordu, geometrisi kaynak olan nesnenin tanımı da yazılmaz.
  `carriage` sınaması bu yüzden main'de kırmızıydı (örneklerin dört noktası).
  - **Karar.** İkisi görünüşün öbür parçaları gibi `look` sütunundadır (`cad.rs` `LOOK_KEYS`); nokta geometriden
    kaynaklı kalır, şema değişmedi (sütun yalnız biçimini denetler). İkisini tanımında tutan eski satır (Z'li parçalı
    nokta) okunmaya devam eder. Önceden kaydedilen noktada yitmiş bilgi geri gelmez.
  - **Denetim.** Sunucu ikisini ve taramanın arka planını (ADR 9382) dosyanın kurallarıyla denetler
    (`symbol_place_problem`, `symbol_of_problem`, `background_problem`): projenin görüntüsü dosya olarak yazılır
    (`encode_verified`), yazıcı kuralı bozan değeri reddeder; böyle bir değer görüntüyü yazdırmazdı.
  - **Modüller ve kanallar** değişmedi (ADR 9377 ve 9378'in tabloları): sunucu her kanalın yazdığını aynı yoldan saklar.
  - **Sınama.** `carriage` ve `cad::tests::a_points_placed_and_bound_symbol_are_in_its_look` (denetim kapatılınca
    kırmızı); `kentos-application`'ın tamamı gerçek PostGIS'te yeşil (kitaplık 100, bütünleşik 190 sınama).
- **BK-92 (7 Aralık 2026): Köşe noktalarını numarala'nın sunucu sınamaları.** Araç 26 Kasım'dan beri her köşeye bir
  nokta ve noktaya bağlı ad yazısı yazar (`ba4570c88`, ADR 9314); `kentos-api`'nin iki iş sınaması hâlâ 6 nesne
  bekliyordu. 12 beklerler; aracın davranışı değişmedi. `job_run` ve gerçek PostGIS'te `job_run_db` yeşil.
- **BK-100 (7 Aralık 2026): Python sınamalarının iki bağımlılığı.** `scripts/python/test.sh` ortamı
  `python/pyproject.toml`'un `test` ekleriyle kurar; orada yalnız `ezdxf` vardı. `mpmath` (bağımsız başvuruların yüksek
  duyarlığı, `scripts/fixtures`; `test_approx_arc`) ve `pypdf` (atlasın yazdığı sayfaları okur; `test_atlas_update_pdf`'in
  iki sınaması) yoktu; betik bu hatada durduğundan `kentos-python`'ın clippy'si de koşmuyordu.
  - **Karar.** İkisi sürümüyle `test` eklerindedir: `mpmath==1.4.1` (15 Mart 2026), `pypdf==7.1.1` (18 Kasım 2026;
    pypdf'in 10 Kasım – 6 Aralık arasında beş sürümü çıktı, en az iki haftalık en yenisi seçildi). Yalnız sınamanın
    bağımlılığıdır: SDK'nın çalışma zamanına ve kurulum paketine girmez.
  - **Gerekçe.** Lisans: ikisi de BSD-3-Clause (tekerleklerin `License-Expression`'ı). Platform: ikisi de saf Python
    (`py3-none-any`), derleme istemez; pypdf Python ≥ 3.10 ister, SDK'nın alt sınırı da odur; zorunlu bağımlılıkları
    yok (pypdf'in `typing_extensions`'ı yalnız 3.10'da). Bakım: ikisinin de 2026'da sürümü var.
  - **Sınama.** Temiz bir `.run/py` ile `scripts/python/test.sh`: 903 sınama, üç hata gitti. Kalan iki hata bu makinenin
    GDAL'ında Parquet sürücüsü olmamasındandır (`test_geoparquet`, `test_package_exchange`); bir sınama
    `KENTOS_DATA_PG` olmadan atlanır. Betik bu hatada durduğu için clippy adımı elle koştu, yeşil.
- **BK-94 (7 Aralık 2026): WKB okuyucusu geometriden sonraki baytı reddeder.** `kentos_data::geom::read_wkb` ve
  GeoPackage blob'unun okuyucusu `read_blob` geometrinin sonunda kalan baytı sessizce bırakıyordu; çekirdeğin eski EWKB
  okuyucusu reddediyordu (GM-31'de kalktı). Bozuk ya da başka biçimde yazılmış bir geometri böylece eksik okunabilirdi.
  - **Karar.** İkisi de geometri bittiğinde baytların da bitmesini ister; kalan bayt sayısı ve geometrinin bittiği yer
    iletide söylenir (“geometrinin sonunda 3 fazla bayt var (21. bayttan sonra); geometri bozuk ya da başka bir biçimde
    yazılmış”). GeoPackage blob'u başlık ve WKB'dir, ardından bir şey gelmez; PostGIS'in verdiği WKB de tam biter.
  - **Sınama.** `geom::tests::bytes_after_the_geometry_are_refused` (WKB'ye üç, blob'a bir bayt); denetim kaldırılınca
    kırmızıya döndü. GeoPackage ve veri sürücülerinin sınamaları, bütün ortak komut durumları
    (`fixtures::every_command_case`), Parquet ve GeoPackage birim sınamaları ve sunucunun `cad` birim sınamaları
    değişmeden yeşil.
  - **Modüller ve kanallar.** Okuyucu ortak çekirdektir; geometriyi okuyan her yol onu kullanır, ayrı karar yoktur.

    | | Var / yok | Gerekçe |
    |---|---|---|
    | CBS | var | veri katmanları (GeoPackage, PostGIS, GeoParquet) bu okuyucuyla okunur |
    | Harita | var | GeoPackage'ı içe alma (`file.import.gpkg`) aynı okuyucudandır |
    | Yol, Mimari | yok | GeoPackage'ı içe alma ve veri katmanı bu modüllerin komut kümesinde yoktur (`catalog/v1/modules.json`) |
    | MCP, yapay zekâ ajanı, Python, eklenti | var | aynı komutlar (`cad.layers.*`, içe alma) aynı okuyucuyu çağırır; kanal okumaz |
- **BK-93 (7 Aralık 2026): PostGIS sürücüsünün açık işlemi panikte süreci çökertmez.** Açık bir işlem (`PgTransaction`)
  bir paniğin çözülmesinde ya da erken dönüşte düşürülünce sqlx bağlantıyı havuza bir görevle geri verir
  (`PoolConnection::drop`); sürücünün kendi çalışma ortamının dışında bu ikinci kez panik ediyordu (“this functionality
  requires a Tokio context”), çözülme sırasındaki panik de süreci kapatıyordu (“panic in a destructor during cleanup”,
  SIGABRT). Bir sınamanın paniği bütün sınama ikilisini düşürüyor, öbürlerinin sonucu görünmüyordu (GM-28'in
  `data_save_zs` sınamasında görüldü).
  - **Karar.** `PgTransaction`'ın `Drop`'u açık işlemi sürücünün çalışma ortamına girerek (`Runtime::enter`) düşürür;
    bağlantı geri alınarak havuza döner. Kaynağın (`PgSource`) havuzu düşerken görev açmaz, ona dokunulmadı.
  - **Sınama.** `conformance::a_panic_with_a_transaction_open_ends_only_its_own_work`: işlem açıkken bilerek panik eder;
    panik yakalanır, süreç sürer, işlemin yazdığı makbuz geri alınmıştır. Düzeltme kaldırılınca ikili üç koşuda da
    SIGABRT ile kapandı; düzeltmeyle sürücünün bütün sınamaları geçici PostGIS 18 / 3.6 kabında yeşil.
  - **Modüller ve kanallar.** Sürücü ortak çekirdektir; arayüz ve kanal değişmez.

    | | Var / yok | Gerekçe |
    |---|---|---|
    | CBS | var | veri katmanları PostGIS'ten bu sürücüyle okunur ve yazılır |
    | Harita, Yol, Mimari | yok | projeleri dosyadır (`catalog/v1/modules.json` `storage: file`); PostGIS veri katmanı yoktur |
    | MCP, yapay zekâ ajanı, Python, eklenti | var | aynı komutlar aynı sürücüyü çağırır; kanal sürücüye dokunmaz |
- **BK-95 (7 Aralık 2026): PROJ'la karşılaştırmalar kalktı** (CLAUDE.md'nin başka uygulama kuralı).
  - **Kusur.** `cad.crs.transform`'un `vertical_unsupported` iletisi “PROJ'un yaptığı gibi” diye başka bir yazılımla
    karşılaştırıyordu (`core/crs_transform.rs`). Proje ayarları › Kotlar ve epok'un “Sayısal bütçe” satırı da “Motorun
    PROJ'a göre en büyük farkı” diyordu. Komut kataloğunun özetinde üç karşılaştırma daha vardı: “vgridshift'i gibi”,
    “deformation'ı gibi”, “ballpark'ı gibi”.
  - **Karar.** Biçim adı kalır (“PROJ dizesi”, “PROJ olarak kopyala”, “PROJ pipeline'ı”). Karşılaştırmalar PROJ'u
    anmadan yazıldı:
    - ileti: “kotları olduğu gibi bırakan “kaba” bir yol kullanılmaz”;
    - bütçe: “Motorun bağımsız başvuruya göre en büyük farkı; doğruluk değil”;
    - özet: geoit çevirisi “ızgaradan çift doğrusal ara değerle” yapılır, yaklaşık yola geçilmez.

    Ortak durumların bağımsız başvuru notları (pyproj ile hesaplandığı) araştırma kaydıdır, kaldı.
  - **Ortak durumlar.** Üç üreteç (`crs_vertical_cases.py`, `geoid_cases.py`, `road_cloud_terrain_cases.py`) yeni
    metni yazar. Bir durumun adı da değişti: “kaba yol yerine ret”. JSON'larda yalnız metin satırları değişti
    (dört satır). Bu makinede üreteçler sayıların son basamaklarını başka PROJ derlemesiyle farklı hesaplıyor;
    beklenen sayıları yenilemek yasak olduğundan JSON üreteçle yeniden yazılmadı, metin yerinde değiştirildi.
    `road_cloud_terrain_cases.py` bu makinede `laspy` olmadığından koşmadı. `cad.crs.transform` ve
    `road.terrains.cloud` durumları ile masaüstünün `other_names` ve `heights` sınamaları yeşil.
  - **Modüller ve kanallar.** Yalnız metin değişti; davranış aynı.

    | | Var / yok | Gerekçe |
    |---|---|---|
    | Harita, Yol, CBS | var | Kotlar ve epok bu üç modülün proje ayarlarındadır; ileti ortak çekirdektedir |
    | Mimari | yok | Mimari'nin proje ayarlarında Kotlar ve epok yoktur (`desktop-arch/src/profile.rs`) |
    | MCP, yapay zekâ ajanı, Python, eklenti | var | `cad.crs.transform`'un iletisi ve kataloğu aynıdır; SDK yeniden üretildi |
- **BK-96 (7 Aralık 2026): arayüz metinlerinde “Excel” yerine “XLSX”** (sahibin 7 Aralık 2026 kararı; BK-18'in açığı).
  - **Kusur.** “Excel” 18 dosyada arayüz metni olarak duruyordu: tablo okuyucusunun iletileri, Tablo ekle, Çizelge ve
    Metraj'ın biçim adı, Öznitelik tablosunun dışa aktarımı, işlem araçlarının açıklama ve ipuçları, Python paket
    listesi, komut kataloğunun bir örneği ve sözleşmenin belge yorumu (SDK). Portalın İstatistikler sayfasının indirme
    düğmesi de “Excel” diyordu. Bekçinin ad listesinde Excel yoktu.
  - **Karar.** Arayüz metinleri biçimi anar: “XLSX”, eski biçim için “XLS”. Okuyucunun iletisi artık “Eski XLS biçimi
    (.xls) okunmuyor. Dosyayı XLSX ya da CSV olarak kaydedip seçin.” der.
    - Bekçi (`other_names_tests.rs`) “Excel”i büyük-küçük harfe duyarlı arar. `EXCELNOKTA` takma adı ve işlem
      araçlarının küçük harfli arama sözcükleri (“excel”, “excel dosyası yükle”) bulunabilirlik için kaldı; bekçi onları
      saymaz. Python paket listesinin arama sözcükleri de böyle kaldı.
    - Dokunulan iki biçim dosyasının yorumları ve adları da temizlendi: `table_file/mod.rs`, `workbook/mod.rs`
      (`excel` değişkeni `xlsx`, sınama adı `sheet_names_keep_the_xlsx_rule`). Portalın satıcı kodu
      (`components/reui`) satıcınındır, dokunulmadı.
    - ADR 0223'e sonradan notu, todos-new.md F4'e karar eklendi.
  - **Ortak durumlar.** Beklenen iletiler üreteçlerde (`address_compare_cases.py`, `table_file_cases.py`) ve JSON'da
    yerinde değişti: `cad.addresses.compare`, `cad.tables.edit`, `fixtures/table/v1/files.json`. İşlem penceresinin
    kayıtlı metinleri (`fixtures/processing/v1/dialog.json`) aynı eşlemeyle değişti. Katalog ve SDK yeniden üretildi.
  - **Sınama.** Masaüstünün `other_names`, `catalog`, `features`, `table_write`, `tables` ve `processing` sınamaları
    yeşil (300). `kentos-formats`, `kentos-processing` ve `kentos-python-env` yeşil. Mimari'nin `schedule` ve
    `quantities` sınamaları ile adres karşılaştırma, tablo ve nesne durumları da yeşil. Bekçinin yakaladığı denendi:
    SDK'ya “Excel” yazılınca kırmızıya döndü.
  - **Modüller ve kanallar.** Yalnız metin değişti; davranış aynı.

    | | Var / yok | Gerekçe |
    |---|---|---|
    | CBS, Harita, Yol, Mimari | var | metinler ortak tablo okuyucusunda, işlem araçlarında ve pencerelerdedir (Çizelge ve Metraj Mimari'nin); bir pencere hangi modülde yer alıyorsa orada değişti, yerleşimi değişmedi |
    | MCP, yapay zekâ ajanı, Python, eklenti | var | iletiler ve araç açıklamaları aynı çekirdekten gelir; katalog ve SDK yeniden üretildi |
- **BK-97 (8 Aralık 2026): masaüstü takımının kararsız sınamaları, yazı ayarının süreç geneli olmasından.**
  - **Kusur.** `cargo test -p kentos-desktop --lib` koşudan koşuya bir ya da üç sınamayla kırmızıydı. Bu makinede
    (20 çekirdek) üç koşunun üçü de kırmızı çıktı. Kırmızılar şunlardı: `long_menu_tests`'in ikisi (menü kapanmış ya
    da satırı bulunamıyor), `custom_crs`'in fare sınaması (Kaydet tıklanmamış) ve bir kez `mixed_notice_tests`'in
    çalışma kotu sınaması. Tek başına koşunca hepsi geçiyordu. Önceki tahmin (iced'in tıklama saati) doğru çıkmadı.
  - **Neden.** Arayüz kitinin yazı ayarı (aile ve boyut, `kentos_ui::theme::typography`) süreç geneli bir değerdi.
    Bazı sınamalar onu değiştiriyor: şeridin 13 ve 18 px'te sığdığını ölçen sınama
    (`each_programs_ribbon_fits_1100_pixels_at_small_and_large_text`) ve uygulama menüsünün büyük yazı sınamaları. O
    anda başka iş parçacığında çizilen bir uygulama yerleşimini 18 px ile kurabiliyordu. Şerit o boyda Mimari'nin Proje
    grubunu katlıyor, menünün düğmesi ağaçtan kalkıyor ve menü kapanıyordu. Pencerenin alanları da başka yere
    düşüyordu. Kanıt şuydu: ölçen sınama atlanınca takım üç koşunun üçünde de yeşildi. Kırmızı anda çekilen resimde de
    Proje menüsü kapalıydı.
  - **Karar.**
    - Yazı ayarı, onu veren iş parçacığınındır (`typography::set` iş parçacığının değerini de koyar). `current` önce
      onu okur. Süreç geneli değer yalnız ayar vermemiş iş parçacıklarınındır. Programda arayüz tek iş parçacığında
      çizildiği için davranış aynıdır.
    - Masaüstü (`apply_appearance`) yazı ayarını her uygulamada koyar, yalnız değişince değil. Önce yalnız değişince
      koyuyordu; bu yüzden ilk düzeltme bir sınamayı hâlâ açık bırakıyordu: ayar vermemiş iş parçacığı, başka
      sınamanın sonradan değiştirdiği süreç değerini okuyordu.
    - `typography::load` yazı tiplerini yalnız ilk çağrıda yükler. Belgesi zaten “tekrar çağırmak bir şey yapmaz”
      diyordu, oysa her çağrı yazı tipi sisteminin sürümünü artırıyordu. Bu değişiklik kararsızlığın nedeni çıkmadı
      (tek başına bir şeyi düzeltmedi); belgesine uyduğu için kaldı.
    - Bekleme süresi uzatılmadı. Masaüstünün sınamalardaki `TYPOGRAPHY` kilidi yerinde kaldı: işçi iş parçacığı süreç
      değerini okur.
  - **Ayrıca.** Takımın bir kırmızısı kararsız değildi:
    `a_method_from_the_ribbon_starts_its_tool_with_its_option` tek başına da kırmızıydı. GM-40 (ADR 9407 karar 47)
    Daire'ye ve Yay'a Z ile çiz'i ekledi. Modülü henüz belli olmayan projede kentos-cad her seçeneği sunduğu için istem
    artık “[Z ile çiz (Z)]”yi de söyler. Beklenen metin buna göre düzeldi.
  - **Sınama.** Tam takım arka arkaya üç kez yeşil (2727 sınama, her biri 45–53 sn). Düzeltmeden önce aynı ikili üç
    koşunun üçünde kırmızıydı. `kentos-ui`, dört modül paketi ve `kentos-cad` sınamaları da yeşil; `kentos-ui`'nin
    clippy'si yeşil.
  - **Modüller ve kanallar.** Davranış değişmedi; yalnız arayüz kitinin yazı ayarının kapsamı daraldı.

    | | Var / yok | Gerekçe |
    |---|---|---|
    | CBS, Harita, Yol, Mimari | var | yazı ayarı her modülün kabuğunda aynı kitten gelir |
    | MCP, yapay zekâ ajanı, Python, eklenti | yok | arayüz çizimine dokunmazlar |
- **BK-98 (8 Aralık 2026): masaüstünün clippy borcu.**
  - **Bugün.** `cargo clippy -p kentos-desktop --all-targets -- -D warnings` 42 hatayla kırmızıydı (Rust 1.100'ün
    yeni uyarıları, 21 dosya; BK-92 4 Aralık'ta temizlemişti).
  - **Karar.** Davranış değişmeden, türüne göre üç commit'te temizlendi:
    - Biçim uyarıları (`clippy --fix` ve elle aynı türden): gereksiz `return` (18'i `commit_building.rs`'te), iç içe
      `if`'in `&&`'li tek `if` olması, sınama modülünden sonra gelen `impl`'in öne alınması, `then_some`,
      `sort_by_key` ile `Reverse`, gereksiz `&`, `contains_key`, sınamada `Default`'lu kurucu.
    - Büyük `Err`: `Ask::Network` kutulanır (`Box<NetworkAsk>`). Ağ sorusu `Ask` türünü, onunla da
      `ViewChange`'i taşıyan her `Result`'ın hatasını büyütüyordu (beş yer).
    - Adlandırma: `field_number`'ın hatası `()` değil `NotANumber`'dır; üç karmaşık tür adını aldı (`Keyed`,
      `NoteWords`, `ControlFn`). `field_number`'ı çağıran Yol ve Mimari pencereleri de `|_|` ile hatayı okur.
  - **Sınama.** `make test-desktop`'un clippy adımı (`pnpm rust:test:desktop`, on bir paket, `-D warnings`) yeşil.
    Masaüstünün tam takımı yeşil (2727 sınama). CBS, Yol ve Mimari paketlerinin sınamaları da yeşil.
  - **Açık.** Clippy adımı `make test-desktop`'ta vardır, ama commit'ten önce koşulmadığı için borç birikti
    (`make guard` derlemez). Commit'ten önce koşulup koşulmayacağı sahibe sorulur.
  - **Modüller ve kanallar.** Davranış değişmedi.

    | | Var / yok | Gerekçe |
    |---|---|---|
    | CBS, Harita, Yol, Mimari | var | değişen dosyalar masaüstü kabuğunda ve modül paketlerindedir; davranış aynı |
    | MCP, yapay zekâ ajanı, Python, eklenti | yok | yalnız masaüstü kodunun biçimi değişti; komut ve sözleşme aynı |
- **BK-99 (8 Aralık 2026): bayat belgeler.**
  - **`docs/PROCESSING.md`** kaldırılan web uygulamasının işlem altyapısını anlatıyordu (ADR 9402). Bugünkü Rust
    altyapısını anlatacak biçimde yeniden yazıldı: `kentos-processing`'in dosyaları, aracın tanımı (`Tool`), parametre
    türleri (`ParamKind`), çalıştırıcının `prepare`, `compute` ve `finish`'i, çalışma yerleri (arayüz, arka plan iş
    parçacığı, KentOS sunucusu), komutlar (`cad.processing.*`), masaüstünün penceresi, durum kapsamları, yeni araç tarifi.
    İfade dili, modeller ve yerleşik araçların tablosu kaldı. Bölüm numaraları korundu (ADR'ler §4, §5, §7, §11'i anar).
    Belgede başka uygulamanın adı da kalmadı. Ona atıf veren beş yorum (`Cargo.toml`, `apps/desktop/Cargo.toml`,
    `crates/native/processing/Cargo.toml` ve `lib.rs`, masaüstünün `gis/processing/mod.rs`'i) ve `scripts/arch/deps.mjs`
    web'i anmaz.
  - **`fixtures/processing/v1/dialog.json`**'u kaldırılan kaydedici yazmıştı; araçların yardım metni değişince eskiyordu.
    İki seçenek vardı: bugünkü araçlardan yazan üreteç ya da sınamaların kullandığını araçlardan okuması. Okununca
    üçüncüsü çıktı: iki sınama yalnız araçtan bağımsız tabloları okur (`status`, `targets`, yer adları ve üç metin
    öbeği). Araçların formları ve oturumları (dosyanın %97'si) hiçbir sınamaca okunmuyordu, eskiyen de onlardı. Dosya
    okunan tablolara indirildi (667 KB'tan 18 KB'a). Kalan tabloların içeriği değişmedi. README'si buna göre yazıldı.
    Sınama adları web'i anmaz (`…_are_the_recorded_ones`).
  - **`fixtures/commands/README.md`**'nin durum sayısı sütunu kalktı (iki tablo, 66 satır). Her yeni durumda eskiyordu;
    sayı dosyanın kendisindedir.
  - **`crates/shared/formats/src/units.rs`**'in yorumu ve **`fixtures/formats/v1/dxf-write/README.md`** web'i, WASM
    sınamasını ve başka uygulamayı anmaz. DXF'in kodları “DXF'in” diye anılır.
  - **`docs/gis/coverage.json`** ve `coverage.md` yeniden üretildi (`scripts/gis/coverage.py`; 537 komut). Üreteçlerin
    sabit ortamı (`scripts/fixtures/py`) bu makinede GDAL'ın Python bağını kuramadığı için sistemin Python'uyla koşuldu.
    Betik yalnız katalogları, SDK'yı ve ortak durumları okur; GDAL'a dokunmaz.
  - ADR 9103'ün “29 durum”u değişmedi: ADR o günün kaydıdır.
  - **Sınama.** `kentos-processing`'in `field_map` sınamaları ve masaüstünün `processing::plan` ve `other_names`
    sınamaları yeşil. `make guard` yeşil.
  - **Modüller ve kanallar.** Yalnız belge, yorum ve sınama verisi değişti; davranış aynı.

    | | Var / yok | Gerekçe |
    |---|---|---|
    | CBS, Harita, Yol, Mimari | var | İşlemler her modülde `modules.rs`'in yerleşimiyle sunulur; belge onu anlatır, yerleşim değişmedi |
    | MCP, yapay zekâ ajanı, Python, eklenti | var | `cad.processing.*` komutları belgede anlatılır; komut ve sözleşme değişmedi |
- **BK-101 (8 Aralık 2026): NCZ alımı anlamsal komuttur (`file.import.ncz`).**
  - **Önce.** NCZ'yi yalnız masaüstünün penceresi alıyordu (`operations.json`'da `"level": "none"`); Python, MCP ve
    ajan alamıyordu (CLAUDE.md §9.2: araç = komut).
  - **Komut.** `file.import.ncz` (sürüm 1) DXF alımının girdisini ve çıktısını kullanır (`ImportDxf` → `DxfImported`),
    DWG gibi. Kuralları ortaktır (`file_import.rs`, `CadFormat::Ncz`): yol, sürüm, katmanların yönlendirilmesi, grup,
    kilit, tek geri alma adımı (“NCZ: ad.ncz”), sisteme çevirme ve Z'lerin kuralı (ADR 9407 karar 32). NCZ'ye özgü
    olanlar:
    - NCZ'de olmayan DXF seçenekleri (`fileUnit`, `scaleReference`, `explodeBlocks`, `closedPolylines`) dosya
      okunmadan yeni `import_option_unsupported` koduyla reddedilir. NCZ'nin birimi metredir, blokları yerleştirmedir,
      kapalı çizgileri alandır (ADR 0138); çıktı `closedPolylines: area` der.
    - Dosyanın sistemi projeninkinden başkaysa `reproject` olmadan alınmaz (`crs_mismatch`, yol `reproject`). Pencere
      de bunu yapar (ADR 9405 `Hold::System`). Dosyanın sistemi `srid` verildiyse odur (kullanıcının sözü), yoksa
      dosyanın bildirdiği. Böylece pencerenin “dosyanın sistemi şu” seçimi komutta da vardır. DXF'te `srid` yalnız
      çevirmede okunur; bu değişmedi.
    - Okuyucunun yazı tipi projenin ayarındandır (`drawingFont`), pencereninki gibi.
  - **Masaüstü.** Pencere NCZ'yi artık kendi yazmaz, komutla yazar (`run_dxf_import`, DXF ve DWG ile aynı yol; büyük
    dosya kare kare, komutun planıyla). DXF'e özgü seçenekler NCZ girdisine konmaz. Küçük alımda komutun `z_dropped`
    uyarısı günlüğe yazılır; önce yalnız NCZ yolu yazıyordu, şimdi DXF ve DWG de yazar. Komut kataloğundaki NCZ
    açıklamasının “koordinatlar dönüştürülmez” sözü bayattı (pencere GIS-052'den beri çevirir), düzeldi.
  - **Ortak durumlar.** `fixtures/commands/v1/file.import.ncz.json` 35 durumdur. Durumları
    `scripts/fixtures/ncz_import_command_cases.py` KentOS kodu olmadan yazar; DXF durumlarının kurallarını ve
    yardımcılarını kullanır. Üç yeni dosya (`fixtures/formats/v1/ncz/10-komut.ncz`, `11-komut-tm36.ncz`,
    `12-komut-tm33.ncz`) NCZ üretecinden gelir (`ncz_reference.py`); betik dosyaların üreteçle aynı olduğunu da
    denetler. Sayısal değerlerin hepsi dosyanın kendi sayılarıdır; çevirme değeri (PROJ) yazılmadı, sistem durumları
    ret ve olduğu gibi alımdır. Yetenek tablosunda ulaşılmayan kodların gerekçesi `unreached.rs`'tedir: 256 MiB
    sınırı, okuyucunun atladıkları ve Z'lerin ortak kuralı.
  - **Sınama.** Ortak durumlar, yetenekler ve `file_import` (`kentos-native-application`) yeşil. Bir durumun beklenen
    değeri bozulunca kırmızıya döndüğü denendi. Masaüstünün `exchange`, `ncz`, `drawing_import` ve kapanış süzgeçleri
    yeşil (391 sınama). Harita paketinin NCZ alım sınaması da yeşil. Katalog, SDK, kapsam matrisi ve CAD manifesti
    yeniden üretildi.
  - **Modüller ve kanallar.**

    | | Var / yok | Gerekçe |
    |---|---|---|
    | Harita | var | NCZ imar ve harita çizimidir; pencere ve komut aynı yoldan |
    | Mimari, Yol | var | NCZ alımı modüllerin komut kümesindeydi (`modules.json`); komut olunca değişmedi |
    | CBS | var | çizim katmanına alır; dosyanın sistemi projeninkiyle denetlenir |
    | Python | var | `kentos.cad.file.import_.ncz` üretilen SDK'dan |
    | MCP, yapay zekâ ajanı | var | katalogdan gelir; var olanı değiştirmez, yalnız ekler (`DESTRUCTIVE` değil) |
    | Eklenti | yok | dosya işleri eklentiye kapalıdır (ADR 9338, 9344) |
- **BK-102 (8 Aralık 2026): dışa aktarım pencereleri izden sürülür.**
  - **Önce.** Kullanım izi (`dialog` adımı, `traces/answers.rs`) yalnız DXF alım ve DXF/DWG dışa aktar pencerelerini
    yanıtlıyordu. GeoJSON, KML/KMZ ve GPX dışa aktar pencereleri ile Farklı kaydet (`GisDialogKind::LayerExport`)
    “izden yanıtlanamıyor” diye duruyordu; gerçek pencere izleri Z'ler sorusunu yanıtlayamıyordu.
  - **Şimdi.** Dördü de pencerenin gösterdiği sözlerle yanıtlar:
    - GeoJSON, KML/KMZ, GPX: Yazılacak nesneler (sayısıyla ya da sayısız: “Seçili”, “Seçili (3)”), katman tablosunun
      kutuları (katmanın yoluyla; “Bütün katmanlar”), Koordinatlar (GeoJSON), Dosya (KML/KMZ) ve Çizgiler (GPX),
      Z'ler (soru sorulduktan sonra), Vazgeç ve Dışa aktar…. Ortak parçalar `exchange/export_trace.rs`'tedir.
    - Farklı kaydet: Biçim, Bağlantı, Şema, Dosya, Gözat…, Tablo adı ya da Belge adı, Koordinat sistemi, Kodlama,
      Yalnız seçilenleri yaz, Kapsam, Süzgeç, Tümünü seç ve Hiçbirini seçme, Geometri türü, Çok parçalıya zorla,
      Z boyutu, Z'ler, M boyutunu yaz, tablo ve CSV seçenekleri, GeoJSON'un proje koordinatları, KML'in sembolleri,
      üst veri, haritaya ekle, Ne yapılsın, Vazgeç, Dışa aktar; yazarken yalnız Durdur
      (`gis/layer_export/trace.rs`). Başlığı izde pencerenin gösterdiğidir (“Farklı kaydet — Katman”).
    - Kural tıklamanınkidir: zaten öyle olan kutu ya da seçim ve kapalı düğme bir şey göndermez. Biçimin göstermediği
      denetim nedeniyle reddedilir (CSV'de “Katmana ekle” yok). Başlık kutusu bazı katmanlar dışarıdayken önce hepsini
      alır; “hepsini kapat” bu durumda pencerede tek tıklama olmadığı için reddedilir.
    - Alanlar tablosunun satırları ve kutunun kenarları izden doldurulmaz (pencere satırlarına adla ulaşılmıyor);
      gerekirse sonraki iş.
  - **Sınama.** Z'lerin dışa aktarım sınamaları (`zs_export_tests`) pencereleri artık izle sürer: kapsam, katman
    kutuları, koordinatlar, Dışa aktar… ve Z'ler sorusunun yanıtı. Sorulmadan Z'ler'in olmadığı da sınanır. Üç yeni
    sınama (`export_trace_tests`) kutuların tıklama kuralını ve Farklı kaydet'in alanlarının komutun girdisine
    geçişini sınar. Başlık kutusunun kuralı bozulunca biri kırmızıya döndü. Masaüstünün `exchange`, `layer_export`,
    `traces` ve kapanış süzgeçleri yeşil (404 sınama).
  - **Modüller ve kanallar.**

    | | Var / yok | Gerekçe |
    |---|---|---|
    | Harita, CBS | var | GeoJSON, KML/KMZ, GPX dışa aktar ve Farklı kaydet bu modüllerdedir |
    | Yol | var (Farklı kaydet) / yok (öbür üçü) | katman menüsünün Dışa aktar'ı Yol'da var; GeoJSON, KML, GPX dışa aktar Yol'un komut kümesinde yok |
    | Mimari | yok | katman menüsünde Dışa aktar da öbür üç dışa aktarım da yok (modül profili) |
    | MCP, Python, yapay zekâ ajanı, eklenti | yok | iz masaüstü penceresinin sınamasıdır; kanallar aynı işi `cad.layers.export` ve dosya komutlarıyla yapar, değişmedi |
- **BK-103 (8 Aralık 2026): işlem penceresinin seçimi sığmazsa açılır listedir.**
  - **Önce.** `choice` (`gis/processing/fields.rs`) en çok üç seçeneği, her etiket 22 harfi geçmiyorsa bölümlü
    düğmelerle çiziyordu. Harf sayısı genişlik değildir: ayarlar sütununa (300 px, yazı ölçeğiyle) sığmayan etiket
    “…” ile kesiliyor, tamamı yalnız ipucunda kalıyordu. GM-32'de etiketler bu yüzden kısaltılmıştı.
  - **Şimdi.** `fits_as_buttons`: en çok üç seçenek ve bölümlü seçimin etiketleri kesmeden istediği genişlik
    (`segmented::natural_width`, geçerli yazı tipi ve boyutuyla ölçülür) sütunun o boyuttaki genişliğinden büyük
    değil. Değilse açılır listedir; listenin satırları etiketin tamamını ve ipucunu gösterir. Sütun yazı boyutuyla
    büyür, düğmelerin iç boşluğu büyümez. Bu yüzden karar boyuta bağlıdır: Akış birikimi'nin Birim'i (“Hücre
    sayısı”, “Alan (m²)”, “Özgül havza alanı (m)”) 11 ve 13 px'te liste, 18 px'te kesilmeden düğmedir.
  - **Sınama.** `processing::choice_tests` uygulamanın yazı tipleri yüklüyken üç boyutta ölçer. Kısa etiketler hep
    düğme, uzunlar hep liste, dörtten çok seçenek liste, Birim boyuta göre. Eski harf kuralına dönülünce kırmızıya
    döndü. Uygulama yazı tiplerini yüklemeden koşunca yedek yüz ölçülüyor ve sonuç değişiyordu; sınama bu yüzden
    uygulamayı açar. `processing` ve kapanış süzgeçleri yeşil (320 sınama).
  - **Resim.** `processing::choice_tests::screens`: Seyrelt, Akış birikimi ve Yeniden sınıflandır; 11, 13 ve 18 px,
    açık ve koyu (`.run/gui-evidence/bk-103-secim/`). Bakıldı: Birim 11 ve 13 px'te liste, 18 px'te üç düğme, etiketler
    tam. Seyrelt'in Çıktı biçimi uygulamanın yazı tipiyle her boyutta sığar, düğme kalır.
  - **Modüller ve kanallar.**

    | | Var / yok | Gerekçe |
    |---|---|---|
    | CBS, Harita, Yol, Mimari | var | işlem penceresi her modülde `modules.rs`'in yerleşimiyle açılır; alan çizimi ortaktır |
    | MCP, Python, yapay zekâ ajanı, eklenti | yok | yalnız pencerenin çizimi değişti; aracın girdisi ve değerleri aynı |
- **BK-104 (8 Aralık 2026): bir karenin sonrakine bıraktığı harfler çizilir; resimler yazılarıyla, işlem
  penceresinin resimleri `.run/gui-evidence/isleme/`'de.**
  - **Neden “8” / “8.000”.** Ölçünün değeri iki yolda da aynı metindir (`labels/paint.rs`,
    `Format::dimension_value`); biçim kusuru yoktu. Çizim alanının yazı atlası harflerin alanlarını karede 8 ms içinde
    yapar, kalanları sonraki kareye bırakır (ADR 9212 §5). Yeni atlasın ilk karesinde “8”den sonrası, kuzey okunun
    harfi, ölçek çubuğunun yazıları süreye kaldı. Resim o ilk kareydi. Alan sonraki kareyi bir kare *başlarken*
    ister (`Viewport::update`, `RedrawRequested`); çizici neyi bıraktığını kareyi çizerken öğrenir. Son kare yeni
    kare başlatmaz: gerçek pencerede de harfler fare kıpırdayana dek eksik kalabiliyordu. Resimdeki boşluğun nedeni
    tuval yolunun eksikliği değil buydu; `KENTOS_DIAG_TEXT=canvas` gereği kalktı.
  - **Gerçek pencere.** Harf ya da resim bırakan kare pencereyi uyandırır (`viewport/waiting.rs`): çizici bekleyen
    iş bildirince bir ileti (`Message::FrameWaits`) gönderilir, ileti pencereyi yeniden çizdirir. Duyulmadan önceki
    kareler ikinci ileti göndermez.
  - **Resim.** `Snapshot::render` bir kareden sonra bir bileşen yeni kare isterse pencere gibi onu da çizer, en çok
    sekiz kare daha. Bir resmi iki kez çizen geçici çözüm (`usage_shots_in`) kalktı.
  - **Yer.** İşlem penceresinin 17 resim sınaması `.run/shots` yerine `.run/gui-evidence/isleme/`'ye yazar. Öbür
    alanların `.run/shots` resimleri (araçlar, stil, pafta…) dokunuldukça taşınır; resim-çekme tarifi ikisini de
    tanır.
  - **Sınama.** `snapshot::tests` (arayüz kiti): üç kare isteyen bileşen üç kez, hep isteyen dokuz kez çizilir.
    `viewport::waiting` (masaüstü): ölçülü çizimin resminde bekleyen harf kalmaz; uyandırma tek iletidir.
    Ek kare kapatılınca ikisi de kırmızıya döndü (1 ≠ 3; “letters left for another frame”). Uyandırmanın gerçek
    pencerede çalışması sınamayla değil kodun sırasıyla kanıtlanır (iced'in karesi: `update` → `draw` →
    `present`); gerçek pencere kabulü yapılmadı. Arayüz kitinin
    sınamaları (385 ve bütünleşik ikisi) ve masaüstünün `viewport`, `gpu_frame`, `glyph` ve kapanış süzgeçleri yeşil
    (211 sınama).
  - **Kanıt resmi.** `kot-ver-daire-egri` GPU yoluyla (`KENTOS_DIAG_TEXT` olmadan): ölçü “8.000”, kuzey oku “K”,
    ölçek çubuğu “0 · 10 m”, “Kot 104.50” görünür, açık ve koyu; düzeltmeden önce yalnız “8” vardı (`.run/gui-evidence/bk-104-yazilar/`).
  - **Modüller ve kanallar.**

    | | Var / yok | Gerekçe |
    |---|---|---|
    | Mimari, Harita, Yol, CBS | var | çizim alanı ve yazı katmanı ortaktır; uyandırma her modülün penceresinde |
    | MCP, Python, yapay zekâ ajanı, eklenti | yok | ekranın çizimi değişti; komut, girdi ve sonuç aynı |

## Doğrulama

- Biçim commit'i: `cargo fmt --all -- --check` temiz; `module_deps.py --check` çıktısı önce ve sonra aynı;
  `cargo build -p kentos-cad`.
- `make guard` yeşil.
- Sınama ikilileri: MCP ve sunucu sınamalarının sayısı önce ve sonra aynı; bağlama süresi ve `target/` boyu ölçülür.
