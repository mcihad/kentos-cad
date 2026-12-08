# KentOS — Bakım planı: kod incelemesi ve refactor

Başlangıç: **28 Kasım 2026**, `main` `59d451456`. Sahibin isteği: “Bu projenin daha çok yolu var, o yüzden
yönetilebilir ve sürdürülebilir bir yapısının olması şart; hem teknik hem kod kalitesi hem de harness için durumunu
incele ve yapmamız gerekenleri bir plan haline getir. Önce kodlarımızı review ederek refactor edelim, daha sonra da
diğer adımlara geçeceğiz.”

Planın ilk sürümü dosya boyutlarından ve belgelerden çıkarılmıştı; sahip reddetti (“kodu çok iyi incelemedin”). Bu
sürüm kodun okunmasına dayanır: her bulgunun dosyası ve satırı yazılıdır. Satır numaraları `59d451456`'nındır; biçim
tabanından (BK-01) sonra kayar.

Kararlar: [ADR 9400](../docs/adr/9400-maintenance-plan.md). Bu planın ADR'leri **9400**'den başlar.

Sahibin kararları (28 Kasım 2026):

- Masaüstü çekirdeği crate'lere bölünmez; önce katmanlar arası bağlar azaltılır (24 Kasım kararı sürer, ADR 9199 §5).
- Denetim: tek komut (`make guard`) ve Claude Code hook'u. CI ve git hook'u yok.
- Biçim: `cargo fmt --all` şimdi, tek commit.
- `.kcad`: şema zinciri dondurulur; yeni alanlar modül sürümüne ya da adlı zorunlu uzantıya yazılır.
- Katalog: donmuş web envanteri ile ekler tek masaüstü kataloğunda birleştirilir.

Sahibin ikinci kararı (28 Kasım 2026, yürütme sırasında; [ADR 9402](../docs/adr/9402-web-and-wasm-removed.md)):

- Web uygulaması ve WASM desteği sistemden tamamen kaldırılır; dosyaları silinir. İhtiyaç olursa ileride yeniden
  eklenir.
- TypeScript yalnız KentOS Bulut (portal) için üretilir.
- `jsmath` (JavaScript'in sayı davranışının kopyası) yerine CAD için doğru sonuç veren bir sayısal temele geçilir.
- Bu iş Aşama 1'in ardından, Aşama 2'den önce yürütülür (Aşama 8).

Kural: refactor davranışı değiştirmez; doğruluk düzeltmesi ayrı commit'tir ve düzeltmeden önce kırmızı olan bir
sınamayla gelir. Her dilim bir commit; önce o crate'in hedefli sınaması, sonra `make guard`. Yürütme sırayla, tek
elden; alt ajan için ayrıca sorulur.

## Nasıl incelendi

- **Okunan omurga:** `apps/desktop/src/shell/app.rs` (tamamı), `shell/app/update.rs`, `shell/app/commands.rs`,
  `shell/module_parts.rs`, `shell/catalog.rs`, `apps/desktop/src/lib.rs`; `native/application/src/lib.rs`,
  `core/registry.rs`, `core/dispatch.rs`, `core/desktop_commands.rs`; `native/headless/src/file_commands.rs`;
  `commands/src/catalog/{gis,mod}.rs`; `kcad/src/encode/schema.rs`, `decode/objects/features.rs`;
  `cad/history/text.rs`.
- **Bütün depoda ölçülen:** işlev boyları (57 862 üretim işlevi), tür boyları, 30 günün git geçmişi (2 093 commit),
  crate bağımlılık grafiği (85 crate), `cargo fmt --check` (yalnız denetim), kalıp sayımları.
- **Üç salt okunur inceleyici:** masaüstü özellik kodu ve arayüz kiti; belge, komut ve geometri çekirdekleri; dosya
  biçimleri ve veri sürücüleri. Her bulgu kodda yeniden açılıp doğrulandı; doğrulanmayan “inceleyiciye göre” diye
  işaretli.
- **Yapılmayan:** derleme, clippy ve sınama koşulmadı. Sunucu, bulut istemcisi, eklenti konağı ve imza
  (`crates/server`, `apps/api`, `native/cloud`, `crates/imza`) yalnız yüzeyden bakıldı. İnceleyicilerin okumadığı
  yerler: raster ve nokta bulutu biçimleri, stil tasarımcısı, `cloud/portal`, çoğu Harita ve Mimari penceresi (BK-72).

## Ölçek

| Konu | Ölçüm |
|---|---|
| Rust | 6 581 dosya, 2 575 064 satır (541 683'ü sınama yolunda) |
| Python | 1 510 dosya, 747 745 satır: 847 üreteç 408 645 satır; SDK 259 634 satır (153 732'si üretilen `types.py`) |
| En büyük crate'ler | masaüstü çekirdeği 585 bin, `native/application` 276 bin, `geometry-core` 180 bin, `interaction` 113 bin |
| 30 günlük hız | 2 093 commit, ortanca 12 dosya; Rust'ta 1,41 milyon satır değişti; commit'lerin %70'i `apps/desktop`'a dokundu |
| İşlevler | 2 209'u 100 satırı, 554'ü 200'ü, 115'i 400'ü, 25'i 800 satırı geçiyor |

## Bulgular

### A. Doğruluk

- **A1 — Yarım yazılan ve geri alınamayan iş.** `application/src/arch/permit_set.rs:796–798` ayarları yazar, ardından
  reddedebilen `pages()`'i çağırır (`:799–807`); `:812–814` görünümleri aynı yolla yazar. Ayarlar geri alma adımı
  değildir. Masaüstü `Err` gelse de grubu kapatır (`shell/exchange/permit_set.rs:273–277`).
- **A2 — Bir Kaydet, birkaç bağımsız yazma.** `gis/forms/relations.rs:326–346` her değişikliği ayrı komutla yazar;
  biri reddedilirse öncekiler yazılı kalır. İnceleyiciye göre `gis/joins_window.rs:404–421` ve
  `gis/event_links_window.rs:323–337` aynı kopya. Doğrusu yan dosyada: `gis/forms/domains.rs:488–515`
  (`begin_group` / `cancel_group`). `cad/leader_tools.rs:511–516` yalnız `Failed`'a bakar; `Conflict` ve
  `NeedsInput` “kaydedildi” sayılır.
- **A3 — Geç gelen sonuç başka pencereye düşüyor.** `shell/exchange/csv_exchange.rs:327–329`: arka plandaki yazma
  bitince koşulsuz `close_exchange()`; o sırada açık olan başka aktarım penceresi kapanır, hata ise pencere gitmişse
  kaybolur. İnceleyiciye göre FlatGeobuf, GML, GeoParquet ve GPKG karo aktarımlarında da aynı.
  `desktop-arch/src/ifc_compare_window.rs:322–338` koşu kimliği taşımaz. Doğru kalıp var: `App::document_reply`
  (`shell/input.rs:168–185`).
- **A4 — Arayüz iş parçacığında ağır iş.** `desktop-arch/src/bcf_window.rs:104–110` BCF'yi ve IFC modelini tıklamanın
  içinde okur. Form tasarımcısı her olayda bütün penceresini kopyalar (`gis/forms/designer/step.rs:8`) ve her kirli
  olayda taslağı diske eşzamanlı yazar (`step.rs:1611–1622`); yazma hatası yutulur (`gis/forms/library.rs:173`).
- **A5 — Komutu ve kilitli katman kuralını atlayan yazmalar.** `application/src/arch/fire_marks.rs:56–64` ve
  `arch/color_legend.rs:42–46` işaret taşıyan bütün nesneleri doğrudan `doc.remove` ile siler; katalog kimlikleri
  yok, hata türleri `String`. İnceleyiciye göre uygulama katmanında 14 böyle yazıcı var. Masaüstünde stil yöneticisi
  `doc.set_styles` ile yazar (`cad/style/mod.rs:138–147`); komutu `cad.library.edit` var ama tek dosya kullanıyor.
- **A6 — Boy sınırı yüzünden yanlış hata kodu.** `application/src/arch/masses.rs:16` ve `:35` kütle için
  `INVALID_SPACE` (mahal) kodunu verir; gerekçesi dosyanın başında (`:1–3`): “the code table is at its size”.
- **A7 — İçe alınan metinde sınırsız özyineleme.** `formats/src/sld.rs:304–353` (`parse_qgis` → `or_of` → `not_of`) ve
  `expression/src/parser.rs:392–416` derinlik saymaz; iç içe parantezli bir stil dosyası yığını taşırır. Sayaç örneği:
  `formats/src/json.rs:135`, `kcad/src/cbor.rs:385`.
- **A8 — Sessiz veri kaybı.**
  - `maplibre/src/lib.rs:2253–2275` 15 renk adı tanır; tanımadığı siyaha döner (`:2773–2775`).
  - `services/src/gml.rs:43–48` okunamayan sayıyı atlar; sonraki bütün koordinatlar kayar.
  - `formats/src/dxf/lexer.rs:15–17` UTF-8 olmayan metni boş döndürür; tarama deseni adı (`dxf/hatch.rs:321`), geçiş
    adı (`:361`) ve resim yolu (`dxf/ordering.rs:46`) kod sayfası çözücüsünden geçmez.
  - `pointcloud/src/write.rs:151–153` 64 KiB'ı aşan VLR'yi bildirmeden atlar.
- **A9 — Kullanıcının sorgusu `execute_batch`'e giriyor.** `native/data-gpkg/src/query.rs:33`.
- **A10 — Aynı hesabın sağlam ve sağlam olmayan kopyaları.** Çekirdek nokta-alan sınamasını kesin yönelimle yapar
  (`geometry-core/src/geometry.rs:110`); yuvarlanmış kesişimli eski biçim en az altı yerde durur
  (`labels/geom.rs:162`, `domain/src/room_width.rs:106`…; inceleyici farklı yazımlarla 15 yer saydı). Alan hesabı ilk
  köşeye kaydırılır (`geometry.rs:45–62`); kaydırmayan kopya `geom/column_join.rs:318`. Gösterim yarımı sıfırdan uzağa
  yuvarlar (`display.rs:45–47`), `format!("{v:.2}")` çifte: inceleyiciye göre çizime yazan dört yer bunu kullanır
  (`arch/color_legend.rs:23`, `arch/fire_marks.rs:37`, `core/block_values.rs:41`, `core/profiles.rs:566`).
- **A11 — Arayüz metninde başka uygulama adı.** `shell/exchange/csv_exchange.rs:524`, `shell/app_menu/mod.rs:154`,
  `crates/sheet-ui/src/export_pdf.rs:32`.

### B. Aynı olgu elle birçok yere yazılıyor

Kalıp: liste kopyalanır, bir sınama iki kopyayı eşit tutar. Sapma yakalanır ama her komutta bütün kopyalar elle
düzenlenir.

- **B1 — Başlıklar iki kez.** `apps/desktop/src/cad/history/text.rs:14` `TITLES: [(&str, &str); 505]`: 505 çiftin
  505'i katalogdaki başlıkla aynı. Dosya 30 günde 147 commit aldı.
- **B2 — Ürün komutu 11–15 yerde.** `cad.entities.delete` için: sabit (`contracts/src/core/cad.rs:422`), katalog
  tanımı (`commands/src/catalog/drawing.rs:205`), kimlik → girdi türü (`catalog/example_inputs.rs:86`; dosyada 517
  kol), kimlik → çıktı türü (`catalog/mod.rs:2233`), yetenekler (`capabilities/drawing.rs`), dağıtım
  (`application/src/core/dispatch.rs:11`), `DESKTOP_COMMANDS` (`core/desktop_commands.rs:28`), `core/registry.rs:1–330`
  `use` listeleri, `lib.rs`, sınama koşucusu (`tests/all/fixtures/run_core.rs`, `inputs_core.rs`). Kimlik ↔ girdi türü
  dört kez elle yazılıyor. İşleyicinin sözleşmesi trait değil; makro `validate/plan/execute` adlarını arar
  (`registry.rs:527–537`).
- **B3 — İşleyici iskeleti her komutta yeniden.** `Err(stop) => stop.into()` 402 dosyada 861 kez; `fn write_execute`
  158 kopya; yerel `fn fail(` 129 kopya. Doğru parçalar var: `call::recorded`, `checks::*`, `create_command!`
  (`arch/arch_elements.rs:1799`).
- **B4 — Masaüstü komutu yedi yerde.** `shell/catalog.rs:14–28` kataloğu donmuş `docs/inventory/web.json` (603 komut),
  `catalog/v1/additions.json` (437), `ribbon.json` ve elle tutulan `operations.json`'dan kurar; üstüne
  `DESKTOP_TITLES/SHORTS/ICONS` yamaları (`:39–58`), `shell/catalog/ported.rs` `PORTED` (913 satır) ve `App::run`'ın
  metin kolu.
- **B5 — Araçlar iki kez.** `interaction/src/core/session.rs` araç kimliklerini `TOOLS`'ta (`:76`) ve `make()`'te
  (`:528`) ayrı ayrı sayar.
- **B6 — `.kcad` şeması.** 28 Eylül'de 3, 28 Kasım'da 257: `kcad/src/schemas.rs` 254 sabit; `encode/schema.rs:42`
  `schema_of` sürüm başına elle bir koşul (1 836 satır); `decode/objects/features.rs:8` sürüm başına bir `bool` (254
  alan). Her sürüm ayrıca belirtimi, iki Python karşılığını (`tools/kcad/kcad.py` 14 314 satır,
  `scripts/fixtures/kcad_v2_reference.py` 8 352 satır) ve ~21 sınama dosyasında birer satırı değiştirir. Biçimde adlı
  zorunlu uzantı (belirtim §3.6) ve modül sürümü (§11) var; ilki hiç kullanılmıyor.

### C. Masaüstü kabuğu: her özellik aynı merkezî dosyaları düzenliyor

- **C1 — Boyutlar.** `shell/app.rs`: `App` 236 alan (`:745–1219`), `Message` 187 kol (`:368`), `Dialog` 88 kol
  (`:157`); `update.rs:516…` `handle` 191 kol; `App::close_dialog` bulut klasöründe (`shell/cloud/mod.rs:982`), 60'tan
  çok kolla ilgisiz özelliklerin durumunu temizler.
- **C2 — Bir pencere = 7 ortak dosyada 10 elle düzenleme.** 221 satırlık `cad/flatten_window.rs` için: `lib.rs:56`,
  `app.rs:275`, `:547`, `:1057`, `app/commands.rs:413`, `app/update.rs:737`, `traces/answers.rs:151` ve `:301`,
  `view.rs:331`, `history/text.rs:45`.
- **C3 — Komut dağıtımı metinle ve sıraya bağlı.** `App::run` (`app/commands.rs:14`, 708 satır): sırası anlam taşıyan
  ~20 denetim (`:43–143`), sonra 328 metin kollu `match`. 13 özelliğin `x_command(id)` eşleşmesi `_ => {}` ile biter
  (`cad/views.rs:130–145`): kolu unutulan komut sessizce hiçbir şey yapmaz.
- **C4 — Her iletiden sonra her şey yoklanıyor.** `update` (`update.rs:182–328`) fare hareketinde de ~20 `follow_*` ve
  ~38 `*_tasks()` çağırır; sıra yorumla tutulur (`:297–303`). Ertelenmiş işler altı ayrı alan (`app.rs:831–841`).
- **C5 — Klasörler Rust modülü değil.** `apps/desktop/src/lib.rs` 290 modülü 289 `#[path]` ile kökte bildirir;
  `native/application/src/lib.rs` 630 modül, 625 `#[path]`, 367 `cfg`. İki `lib.rs` en çok değişen Rust dosyaları (339
  ve 255 commit). Kabukta modül adına ~36 dal var (`shell/start.rs:164–181`, `shell/view.rs:857–861`).
- **C6 — Çözümün yarısı var.** `ModuleParts` (`shell/module_parts.rs:138–198`) çalışıyor: modül paketi kabuğa
  dokunmadan pencere ekliyor. Ortak CBS katmanı da gruplu (`App.gis`, `Message::Gis`, `Dialog::Gis`). CAD pencereleri
  (~60) `App`'e düz yazılı. Eksikleri: `ModuleParts`'ın 27 yönteminin öntanımlı gövdesi yok; modül paketlerinde 103
  uzantı trait'i, bazıları sayıyla bölünmüş (`RoadExchangeApp1/2/3`, `desktop-road/src/road_exchange.rs:16,106,156`).

### D. Biçim ve boy bekçisi gerçeği ölçmüyor

- **D1.** `rustfmt.toml` yok; `cargo fmt --check` 6 581 dosyanın 3 010'unu değiştirmek istiyor (net +162 105 satır).
- **D2.** Tabandaki 69 dosyanın 54'ü biçimsiz; sınırın altında görünen 19 dosya biçimlenince sınırı geçer. Gerçek
  sayı 88. Masaüstü çekirdeğinin kendi sınaması tabansızdır (`apps/desktop/src/tests/source_size_tests.rs`).
- **D3 — Dev işlevler.** `commands/src/catalog/gis.rs:7` 3 531 satır, `catalog/road.rs:7` 2 628, `catalog/mod.rs:141`
  1 894; `kcad/src/encode/schema.rs:42` 1 836; `ifc/src/arch.rs:814` `building` 1 794;
  `gis/forms/designer/step.rs:7` `forms_step` 1 620; `cad/properties/commit.rs:295` `commit` 1 561;
  `application/src/arch/regulation_audit.rs:532` 1 175; `server/application/src/changes.rs:1277` 980.
- **D4 — Üç bekçi kırmızı.** `module_deps.py` (kabuk → cad 77 → 79, gis → cad 54 → 55), `source_size.py`
  (`catalog/gis.rs`, `catalog/mod.rs`), `scripts/arch/deps.mjs` (`kentos-standards → kentos-launch`).

### E. Sınama altyapısı

- **E1.** `crates/native/mcp/tests/` 166 kök dosya, `autotests = false` yok: 316 sınama için 166 ikili bağlanıyor. 162
  dosya kendi `fn call(…)`'ını tanımlıyor, 133'ü aynı. `crates/server/application/tests/` 41 kök. Öbür crate'ler tek
  ikili kullanıyor (`application/tests/all/main.rs`). `target/debug` 186 GB.
- **E2.** Üretim kodunda `unwrap/expect` ~900 (sınamalar dışında); `native/application` lint ile yasaklıyor
  (`lib.rs:44–48`). Yoğunluk iki dosyada: `geometry-core/src/store/walls.rs` 67, `store/inserts.rs` 42.

### F. Tekrarlanan alt düzey kod

- **F1 — Sayı yazımı ve okuması.** `.replace('.', ",")` 91 dosyada 149 yerde; `fn grouped` 14 tanım; `fn number(text)`
  40 tanım; masaüstünde 392 `{:.N}`. Ortak biçimleyici var: `native/domain/src/format.rs`.
- **F2 — Vektör ve tolerans.** `Vec2`'nin yalnız `new`'u var (`geometry-core/src/vec2.rs`); çekirdek crate'lerde yerel
  `sub` 23, `dot` 25, `cross` 18, `dist` 17 tanım. `1e-9` 988, `1e-12` 427, `1e-6` 257 kez sabit olarak yazılı.
- **F3 — Biçim crate'lerinde.** XML kaçışı en az beş kopya, yalnız biri denetim karakterlerini ayıklar
  (`formats/src/wgs84.rs:18`; öbürleri `landxml_write.rs:147`, `sld.rs:447`, `ifc/src/bcf.rs:131`,
  `svg-core/src/export.rs:24`). İnceleyiciye göre onaltılık renk, base64, CRC-32 ve bayt okuyucu da çok kopyalı; iki
  PostGIS sürücüsü (`native/postgis`, `native/data-postgis`) kendi `quote`/`literal`'ını tutuyor; DXF okuyucu dosyayı
  6–8 kez geziyor.
- **F4 — Masaüstünde.** 76 renk sabiti (aynı yeşil altı yerde, `desktop-road/src/corridor_window.rs:1131`…); 42 sabit
  `Pixels(N)`; komut sonucu elle eşleniyor (`App::answered` var; inceleyiciye göre dokuz yerel kopyası). Yedi kit
  bileşenini yalnız vitrin kullanıyor (`RadialMenu`, `Timeline`, `Viewports`, `MiniToolbar`, `ObjectBrowser`,
  `MaterialBrowser`, `PropertiesDialog`).
- **F5 — Hata türü metin.** Üretim kodunda 3 179 `Result<_, String>` imzası; üç hata kodu tabloda yok
  (`core/changeset.rs:240`, `:245`, `core/drawing_inspect/mod.rs:196`).

### G. Üretilen dosyalar, belgeler, harness

- **G1.** Canlı üretim çıktısı donmuş web'in içinde: `apps/web/src/contracts/generated/` 3 899 dosya, 30 günde 646
  commit. `.cargo/config.toml` `TS_RS_EXPORT_DIR`, katalog sınaması (`commands/src/catalog/mod.rs:2170`), SDK üreteci
  ve portal (`apps/portal/src/api/types.ts:3…`) oraya bağlı.
- **G2.** `docs/kilavuz/00-guncel-karar-ozeti.md` 5 053 satır, 30 günde 662 commit; `TODOS.md` 592. Commit'lerin %76'sı
  `docs/adr`'ye dokunuyor.
- **G3.** Projede `.claude/settings.json`, skill, hook, ajan tanımı yok. Kökte beş dağınık inceleme dosyası.

## Maddeler

### Aşama 0 — Zemin

- [x] **BK-01 — Biçim tabanı** (D1, D2; [ADR 9400](../docs/adr/9400-maintenance-plan.md) §2–3). `cargo fmt --all`
  `27d390b97` (3 008 dosya), `.git-blame-ignore-revs`. Boy tabanı gerçek sayılarla yeniden yazıldı (69 → 87 dosya);
  masaüstü çekirdeğinde sınırı geçen `cad/surface_analysis_window.rs` üç dosyaya bölündü. `module_deps.py` çıktısı ve
  Rust kaynağını okuyan üreteçler önce ve sonra aynı; `cargo build -p kentos-cad` derler.
- [x] **BK-02 — Bekçiler yeşil** (D4). `standards → launch` bağı kurala yazıldı (CLAUDE.md §26). Üç yeni bağın kökü
  `cad/labels`'taki çizici altyapısıydı; `shell/glyph_layer.rs`'e taşındı. Kabuk → gis 42 → 41.
- [x] **BK-03 — `make guard` ve hook.** `deps.mjs`, `source_size.py`, `module_deps.py --check`,
  `scripts/cad/manifest.py --check`, `cargo fmt --all -- --check`; Claude Code `Stop` hook'u
  (`scripts/dev/guard_hook.sh`) onu koşar. Başka uygulama adı bekçisi masaüstü sınamasıdır, derleme ister, girmez.
- [x] **BK-04 — Sınama ikilileri** (E1; ADR 9400 §5). MCP 166 → 4 program (tek program 313 sınama, 126 sn; süreç
  değişkeni değiştiren üç sınama ayrı), sunucu 41 → 2 (167 geçti, 4 yok sayıldı, 62,7 sn; `disk_full` ayrı). Bir MCP
  sınama programı 0,88 GB: 166 program ≈ 146 GB, 4 program ≈ 3,5 GB. Sınama yığını artık `.cargo/config.toml`'dan
  gelir. Kalan: ortak `call` yardımcısı (BK-53).
- [x] **BK-05 — Ölçüm tabanı** ([docs/perf/build-bakim-2026-11-28.md](../docs/perf/build-bakim-2026-11-28.md)).
  Clippy'nin 41 uyarısı giderildi, iki sınama komutu temiz. Tek satır değişiklikte derleme: modül paketi 3,7 sn,
  masaüstü çekirdeği 7,9 sn, uygulama katmanı 13,6 sn, geometri çekirdeği 36,4 sn; sıfırdan 176 sn.

### Aşama 1 — Doğruluk düzeltmeleri

- [x] **BK-10** (A1; [ADR 9401](../docs/adr/9401-correctness-fixes-from-the-review.md) §1) İmar takımı önce planlanır,
  sonra yazar; paftalar reddedilirse ayarlar geri konur. Kalıcı çözüm takımın kendi komutudur (BK-19).
- [x] **BK-11** (A2; ADR 9401 §4) Dört pencerenin Kaydet'i (İlişkiler, Birleşik görünümler, Olay bağları, Kılavuz
  stilleri) bütün düzenlemeleri yazar ya da hiçbirini: tek yardımcı `App::save_together`, birden çok düzenleme
  `cad.changeset.apply` ile. `document::in_step` yetmiyordu: bu komutlar ayarları yazar, `transact` ayarları geri
  almaz. Değer listeleri penceresi zaten doğruydu.
- [x] **BK-12** (A3; ADR 9401 §5) Arka plan yanıtı soran pencerenindir. Beş aktarım değil ortak düzenek: aktarım
  pencerelerinin yanıtı pencerenin numarasıyla döner (`exchange::Runs`); geç yanıt başka pencereyi kapatmaz, söylediği
  ileti günlüğüne düşer. 17 hata kolu pencere gitmişse hatayı söyler. IFC karşılaştırması koşu numarası taşır.
- [x] **BK-13** (A4; ADR 9401 §6) BCF okuması kendi iş parçacığında, koşu numarasıyla. Form taslağı arayüz iş
  parçacığının dışında, aynı anda tek yazmayla yazılır; yazılamayınca bir kez söylenir. Kalan: `forms_step`'in her
  olayda pencereyi kopyalaması (BK-40).
- [x] **BK-14** (A7; ADR 9401 §2) İfade dili: en çok 64 düzey ve 1 000 işlem; stil süzgeci: 64 düzey. Ölçüm: 2 MB'lık
  iş parçacığında sürüm derlemesi 3 000 terimli zincirde, 1 000 parantezde taşıyordu.
- [x] **BK-15** (A8, A9; ADR 9401 §3) Beş düzeltme, her biri kırmızıdan yeşile dönen sınamasıyla:
  - DXF: tarama deseni, geçiş ve resim adları çizimin kod sayfasında okunur.
  - WFS: koordinatı okunamayan nesne şekilsiz gelir ve raporda ayrı söylenir.
  - LAS: VLR'ye sığmayan kayıt 1.4'te EVLR olur, 1.2 ve 1.3'te yazma reddedilir.
  - GeoPackage sorgusu: `execute_batch` kalktı; metin SQLite'a verilmeden önce onun kurallarıyla okunur. `prepare`
    tek başına yetmiyordu: ikinci deyimi derliyor, `PRAGMA` derlenirken etki ediyordu. Okuma SQLite'ın kendisiyle
    4 000 metinde karşılaştırılır.
  - MapLibre: CSS'in 148 renk adı okunur (tablo SVG çekirdeğinin); renk olmayan değer söylenir, katmanın kendi
    rengiyse katman alınmaz (ADR 0560'ın kuralı). Beş yeni ortak durum.
  - Açık kalan: SQLite okuma bağlantılarına yetkilendirici (ADR 9401 §3.4, seçilmeyen); üç CSS renk okuyucusunun
    birleşmesi (BK-52).
- [x] **BK-16** (A6; ADR 9401 §8) Hata kodu tablosu altı dosyaya bölündü (sırası ve üretilen katalog aynı);
  `invalid_mass` eklendi (`cad.masses.create`, `cad.arch.edit`). Aynı yeniden üretimde: sözleşme yorumlarındaki kitaplık
  adı kalktı ve bekçiye girdi; `cad.layers.migrate`'in anılmayan `invalid_option` kodu listelendi (yetenek sınaması
  kırmızıydı). Üretilen TypeScript dosyaları yenilenmedi (BK-25).
- [x] **BK-17** (A10; ADR 9401 §9) Yapılan: çizime yazan dört yer `display::fixed`'e bağlandı; nokta-alan kararı
  çekirdekte tek (`ray_crosses`, `point_in_ring`, `point_in_rings`; iki nokta türü için) ve 23 kopya ona bağlı;
  bağımsız başvuru `point_in_rings_cases.py` (239 durum). Ölçüm: çizim ölçeğinde ortak kenardaki orta noktaların
  %4,3'ü yuvarlanmış yazımda iki alana ya da hiçbirine düşüyordu.
  - Alan (§9.3): çekirdekte `ring_area`; ham koordinatla toplayan 39 yerin 36'sı ona bağlı (TM koordinatında
    10 m'lik kare 99,99976 çıkıyordu; 12 mm'lik halkanın yönü ters okunuyordu; çatının yüz eşikleri yuvarlamanın
    altında kalıyordu). Kalan üçü yerel koordinatlı, gerekçesi ADR'de.
  - Ağırlık merkezi (§9.4): ham koordinatla toplayan sekiz kopya bulundu ve çekirdeğin `ring_centroid`'ine
    bağlandı. TM koordinatında 10 m'lik karenin merkezi 3,6 m, küçük bir kolonunki 1,4 km kayıyordu. Yol'un koridor
    denetimi ve yüzey kapsamı çizimi, Mimari denetimin mahal noktası, gölge, çıkma izdüşümü, net genişlik, işlem
    araçlarının denetim olguları, etiket motoru. Üç sınama önce kırmızıydı.
  - NCZ okuyucusundaki kopya da bağlandı; crate'teki 61 ad atfı (ikisi açılış raporunun iletisinde) temizlendi.
  - Kalan: çizime dilin kendi yuvarlamasıyla yazılan sayı dört değilmiş. Tarama (bir yazının ya da özniteliğin
    yanında `{:.N}`) uygulama katmanında yirmi kadar yer daha gösteriyor: Yol'un çizim komutları (koridor, menfez,
    otokorkuluk, kavşak, istinat duvarı, kazı-dolgu, yüzey kapsamı), boru profili çizelgesi, ağ elipsleri,
    uzlaştırmanın öznitelikleri; etkileşim katmanında parsel aracının “±0.00 = …” yazısı. Tek tek okunmadı. Bu
    komutların ortak durumları var: üreteçleri aynı yuvarlamayı kullanıyorsa birlikte değişir (BK-50, BK-88).
  - [x] Kalan çizim yazıları (29 Kasım 2026): 49 yer `display::fixed`'e bağlandı (koridor, menfez, otokorkuluk, kavşak,
    istinat duvarı, boykesit ve enkesit çizimleri, boru profili, ağ elipsleri) ve uzlaştırmanın iki özniteliği ile
    parsel aracının “±0.00 = …” yazısı. Biçim dizgisini ayrıştıran bir dönüştürücüyle: `{:.N}` argümanı ve satır içi
    `{x:.N}` sıralarıyla. Ortak durumlarda değişen saklı değer olmadı (yarıya düşen değer yok); değerin ikili gösterimi
    yarımın hemen altındaysa yazı artık insanın beklediği gibi yukarı yuvarlanır. Çizime girmeyen iletiler
    (denetimlerin cümleleri) dokunulmadı.
  - Gerekçesiyle bırakılan üç kopya ADR'de yazılı.
- [x] **BK-18** (A11; ADR 9401 §7) Üç değil sekiz metin: bekçi arayüz kitlerinin crate'lerini taramıyordu. Metinler
  yeniden yazıldı; bekçi dört ad daha arar ve `crates/ui`, `crates/sheet-ui`, `crates/model-view-ui`'yi de tarar.
  - Açık: “Excel (.xlsx)” 27 yerde biçim adı olarak duruyor (sahibin kararı). Karar 7 Aralık 2026'da değişti:
    arayüzde “XLSX”, bekçi Excel'i arar (BK-96, “Bekleyen notlar”).
  - Sözleşmelerin belge yorumlarındaki kitaplık adı BK-16'da temizlendi.
  - İkinci tur (§7.1): bekçi artık bütün programların ve crate'lerin metin sabitlerini tarıyor (31 ad; ADR atfı
    uygulama, etkileşim ve işlem katmanlarında da). Çıkan yedi ad ve beş ADR atfı düzeltildi; dosya imzaları ve
    servis türleri gerekçeleriyle izinli listede. Yorumlardaki 800 kadar satır dokunulan dosyada temizlenir.
- [x] **BK-19** (A5; ADR 9401 §10) Ölçüm: uygulama katmanındaki 26 `doc.remove`'un 24'ü bir komutun denetiminden
  sonra. Yapılan (§10.1): dört aracın eski işaretleri (renk planı lejandı, kaçış yolları, gölge, vaziyet ölçüleri)
  kilitli katmandaysa silinmez ve yenisi çizilmez; tek yardımcı `marks::take_away`, silme `cad.entities.delete`'in
  işleyicisiyle. Dört sınama önce kırmızıydı.
  - Yapılan (§10.2): `cad.xrefs.edit`'in `detach`'i, yerleştirmesi kilitli katmandaysa reddedilir. Ortak durumu
    üreteçten; önce kırmızıydı.
  - Yapılan (§10.3): `road.project.rebuild`, nesnesi kilitli katmanda olan çizimi yeniden üretmez (`edited` ile de).
    Ortak durumu üreteçten; önce kırmızıydı.
  - [x] Stil pencereleri (§10.4, 29 Kasım 2026): `cad.library.edit`'e `replace` (projenin kitaplığı bütün olarak, öğe ve
    kategori kurallarıyla, kullanılan öğe çıkarılmaz); `Styles::changed` projenin bölümünü onunla yazar (36 yer). Ortak
    durumlar 45; katalog ve Python SDK yeniden üretildi.
  - [x] Renk planı lejandı'nın kendi komutu (§10.5, 29 Kasım 2026): `cad.legends.colors` v1; araç önizlemesini
    planından alır, eski lejandı kaldırma ve yenisi tek adım. Ortak durumlar 24 (bağımsız üreteç); Python, MCP, ajan
    (`DESTRUCTIVE`), eklenti aynı komutla.
  - [x] Kaçış yolları'nın kendi komutu (§10.6, 29 Kasım 2026): `cad.arch.escapes` v1; 22 bağımsız durum (yürüyüş ADR
    8035'in kurallarıyla düz çizgili çizimlerde elle), MCP, ajan (`DESTRUCTIVE`), Python, eklenti; `kacis-yollari`
    sahnesi.
  - [x] Gölge'nin kendi komutu (§10.7, 29 Kasım 2026): `cad.arch.shadows` v1; 28 bağımsız durum (NOAA güneşi ve
    dikdörtgen binanın gölge alanı KentOS kodu olmadan), MCP, ajan, Python, eklenti; `golge-arac`, `golge` sahneleri.
  - [x] Parsel'in (vaziyet ölçüleri dahil) kendi komutu (§10.8, 29 Kasım 2026): `cad.site.set` v1; 23 bağımsız durum,
    MCP, ajan, Python, eklenti. Araç vaziyet planını artık ayarlara doğrudan yazmıyor.
  - [x] Ruhsat takımı'nın kendi komutu (§10.9, 29 Kasım 2026): `cad.sheets.permit` v1; hesap tabloları ve tablo kurucu
    uygulama katmanına, EK-9 form satırları headless'a (programlar açılışta kaydeder). 25 bağımsız durum, MCP, ajan,
    Python, eklenti. Paftalar takımın geri alma adımında kalır (grup, ADR 0590).
  - Stil tablolarını yazan pencereler (`style_tables::save_*`) kilide kendi bakıyor ve `cad.styles.edit` ile aynı
    kodu kullanıyor; plan ölçüleri aracı da kilide bakıyor. Onlar bulgu değil.

- [x] **BK-89** (BK-21'de bulundu; ADR 9401 §12) Tek modüllü derlemeler derlenmiyordu: `kentos-postgis` tek başına
  (22 hata), uygulama katmanı, başsız konak ve MCP modülsüz ya da tek modülle (8–22 hata). Dört kaynağı düzeltildi
  (pafta setinin Mimari görünümleri özelliğin arkasında, veri yazıcısının iki modülü her derlemede, `ifc_system`
  IFC'nin olduğu yerde, paketin form adı okuyanın yanında). Kalıcı denetim `make check-modules`: 17 derleme, hata da
  uyarı da kırmızı.

- [x] **BK-90** (29 Kasım 2026'da BK-19'un Python koşusunda bulundu) Python takımı kırmızıydı (10 sınama).
  - [x] Üçü sınamanın kendisindeydi: Harita işinin dosyasına kaydın yazdığı göreli yol (ADR 0506) karşılaştırmaya
    giriyordu (`test_carriage`); panelin `split`'i yeniden kurulmuyordu (`test_ui_panel`); kurulumla gelen iki sistem
    profili beklenmiyordu (`test_profile_files`). Ürünün davranışı belgelenmiş ve doğru; sınamalar düzeltildi.
  - [x] `cad.arch.performance`'ın kurulumundaki düz çatı `0` eğimle yazılmıştı; sözleşme `0`'ı reddeder, düz çatı
    eğimsiz (her kenarı `null`) yazılır (`roof.rs` “Düz çatı”). Üreteç düzeltildi; fark yalnız 252 eğim değeri. Rust
    koşucusu kurulumu JSON'dan denetimsiz okuduğu için geçiyordu. Tipli katmanın düşen durumları 253 → 187.
  - [x] Kalan 187 durum (tipli katman sürüm 2 kurulumlarını bağımsız Python KCAD yazıcısıyla dosyaya çevirir):
    - Yazıcı Mimari verisinden yalnız sürüm 18'i (altlık modelleri) tanıyordu; okuyucu 1–45'in verisini taşıyan dosyayı
      haklı olarak reddediyordu. `arch_data_version` her sürümün verisini belgenin JSON alanlarından yoklar ve en
      yükseğini yazar (45 kural, sürümlerin tanımıyla). 1 896 örnek dosya bayt bayt aynı kaldı.
    - Duvarın `curtain`'ı (Mimari verisi 3) yazıcıda yoktu; yazmadığı `justify` sözleşmenin öntanımlısıyla (`center`)
      yazılır.
    - İki üretecin kurulumunda nesne numaraları dosya sırasını izlemiyordu (dosyada numara sıradır):
      `cad.arch.performance`'ta eklenen nesneler iç içe kurulur (11–13, 14–15, 16–18); `cad.zoning.parcel`'de kalıcı
      kimlik eski numaradan, sıra numarası dosyadaki yerden gelir. Rust koşucusu ve masaüstünün imar sınaması aynı
      sonucu verir.
    - `cad.arch.ifc`: Python konağı `compartments` verilmeyen çağrıya standart paketin kompartımanlarını ekler (ADR
      8088); ortak durumlar komutun cevabıdır, tipli katman onlara “hiçbiri” (`[]`) verir.
    - Sonuç: tipli katman 22 844 durumun hepsinde yeşil; Python takımı 890 sınama yeşil.
  - [x] Bağımsız okuyucu duvarın `curtain`'ını okur (30 Kasım 2026). İlk giydirme cepheli örnek bağımsız Python
    yazıcısından: `fixtures/kcad/v2/arch-curtain.kcad` (malzemeli bir ızgara, çerçevesi yazılı bir ızgara; Mimari verisi
    3) ve altı bozuk ikizi: Mimari verisi 2'de bilinmeyen alan, yarım bölmeden geniş çerçeve, 0,3 m'den küçük aralık,
    boş malzeme, yaylı kenar, bileşenli cephe. Okuyucu önce hepsini “bilinmeyen alan” diye reddediyordu; şimdi alanı
    Mimari verisi 3'ün koşuluyla ve sözleşmenin kurallarıyla denetler. Rust okuyucusu her dosyada aynı kodu verir, Rust
    yazıcısının baytları Python yazıcısınınkiyle aynıdır; örnekler klasörünü gezen öbür sınamalar (yetenekler, kimlik,
    biçimler, sunucunun taşıması) yeşil.

### Aşama 2 — Tek kaynak: kopyayı türetmeye çevir

- [x] **BK-20** (B1) `history/text.rs` `TITLES` silindi; başlık kataloğun ürettiği `catalog/v1/command-titles.json`'dan
  okunur (ADR 9400 “Yapılanlar”).
- [x] **BK-21** (B2, D3) Komut tek yerde bildirilir; `example_inputs`, çıktı eşlemesi, dağıtım, `DESKTOP_COMMANDS`,
  sınama koşucusu ve `use` listeleri ondan üretilir. Katalog tanımı komutun tipleriyle aynı dosyada, kendi işlevinde.
  - [x] Türlerin tek tablosu (`commands/src/catalog/types.rs`: 525 komut, `KİMLİK: Girdi [=> Çıktı];`): girdi ve
    çıktı okuyucuları ondan üretilir; elle yazılan iki eşleme (`example_inputs.rs` 1 568 satır, `mod.rs`'te 1 240
    satırlık `match`) silindi; `catalog/mod.rs` 3 540 → 2 303 satır. Üretilen katalog aynı.
  - [x] Tablo sürümü ve plan türünü de taşır (`KİMLİK(sürüm): Girdi => Çıktı [, Plan];`, 526 satır); tanımlar
    kimliği, sürümü ve üç şemayı tablodan alır (`..types::of(KİMLİK)`), 526 tanımdan bu beş alan kalktı (katalog
    kaynakları 2 000 satır kısaldı). Üretilen katalog bayt bayt aynı.
  - [x] Tablo komutu kimin çalıştırdığını da taşır (`desktop`, `file`, `server`; `commands/src/command_table.rs`):
    tanımların konağı ve `DESKTOP_COMMANDS` ondan üretilir. Uygulama katmanındaki 2 089 satırlık elle tutulan liste
    silindi (üretilen liste eskisiyle sırasıyla birebir aynı; sınamayla doğrulandı).
  - [x] `FILE_COMMANDS` da tablodan (`file` satırları); sözleşmelerdeki elle tutulan liste silindi (birebir aynıydı).
    `SERVER_COMMANDS` yerinde kalır: sunucu yalnız sözleşmelere bağlıdır (ADR 0540) ve listesini kendi katalog
    sınaması kataloğa tutar.
  - [x] Uygulama katmanının dağıtımı “kimlik => işleyici modülü” listelerine indi (beş parça, 480 satır): girdi
    türü tablodan gelir (`kentos_commands::inputs::KİMLİK`); 2 367 → 722 satır, kayıttaki tür içe aktarmaları kalktı.
  - Bulunan, bu işten bağımsız: uygulama katmanının tek modüllü derlemeleri derlenmiyordu; BK-89'da düzeltildi.
  - [x] Dağıtımın satırı işleyiciyi crate kökünden yoluyla söyler (`KİMLİK => modül::yolu;`) ve parçalar dışa
    açıktır (`kentos_native_application::by_command!`): ortak durumların koşucusu kaydın satırlarını okur. Koşucunun
    beş `run_*.rs` dosyası (1 345 satır; 480 komutun 480'inde aynı işleyici ve tür yazılıydı), koşucudaki ve kayıttaki
    işleyici içe aktarma listeleri (187 ve 253 satır) silindi; `registry.rs` 485 → 195 satır.
  - [x] Koşucunun `nonFinite` için tür başına elle yazılan 478 `impl Input`'u (`tests/all/fixtures/inputs_*.rs`,
    4 841 satır; 181'i boş gövde, sayı eşleyen 297'sinden yalnız 120 komutunkini bir durum kullanıyordu) silindi:
    yol girdinin kendi JSON biçiminden çözülür (`fixtures/non_finite.rs`, yolu izleyen tek okuyucu). Koşucu klasörü
    8 637 → 2 226 satır; yeni komut koşucuya hiçbir şey yazmaz.
  - [x] Dev `descriptors()` işlevleri komut başına küçük işlevlere bölündü (D3): 526 tanımın her biri komutun adını
    taşıyan kendi işlevinde (`fn cad_layers_create() -> CommandDescriptor`), parçanın `descriptors` listesi kataloğun
    sırasını söyler. `gis.rs` (3 046 satır) ve `road.rs` (2 149) konularına göre alt dosyalara, `mod.rs`'teki
    protokol işlevi `protocol.rs` ve `files.rs`'e ayrıldı; katalogda en uzun işlev 105 satır, en büyük dosya 1 750
    satır, boy tabanında katalog dosyası kalmadı. Üretilen katalog bayt bayt aynı.
  - Karar: tanım komutun türlerinin dosyasına taşınmadı (türler iki crate'te ~250 dosyada, kataloğun sırası yine
    bir listede yazılmak zorunda); katalogda konusuna göre durur (ADR 9400).
- [x] **BK-22** (B3) İşleyici iskeleti: `Result → CommandResult` dönüşümü ve `checks::fail` ortak
  (`core/checks.rs`: `fail`, `passed`, `passed_with`, `completed`, `completed_with`). Özdeş 117 yerel `fail` ve dört
  ortak biçime birebir uyan 341 dönüşüm ona bağlandı (279 dosya, 2 200 satır az); üç yerel `completed` kopyası kalktı.
  Kalan 520 dönüşüm denetimin sonucundan kendi çıktısını kurar, 21 yerel `fail` kendi kodunu ya da yolunu ekler.
  - Karar: `create_command!` genellenmedi. `execute`'ların 269'u zaten tek çağrıdır (`call::recorded`); üç giriş
    işlevini makroyla üretmek onları aramadan ve gezinmeden saklar. İşleyicinin sözleşmesini trait yapmak (B2'nin son
    cümlesi) ayrı bir karardır (ADR 9400).
- [x] **BK-23** (B4; ADR 9400) Masaüstünün arayüz kataloğu tek dosyada: `catalog/v1/desktop.json`
  (`kentos.desktop-catalog` sürüm 1). Donmuş envanterin komutları (603'ten 601'i), koddaki `python.console` ve
  eklerin komutları (437) kataloğun sırasıyla; koddaki dört yama tablosu, eksen sözlerinin ve bir yöntem adının
  düzeltmesi veriye işlendi; ikonlar (1 385), yöntemler, proje türleri, menüler, hızlı erişim, bölünmüş düğmeler ve
  CAD manifesti ile İşlemler üretecinin okuduğu araç kayıtları aynı dosyada.
  - Komutun durumu veridedir (`status`); `PORTED` (916 satır), `apps/desktop/ported.json` ve `equivalents.json`,
    `docs/inventory/web.{json,md}`, `annotations.json` ve `catalog/v1/additions.json` silindi. `Standing::OnTheWeb`
    ve “Web'de var; masaüstüne henüz taşınmadı” diyen dört arayüz metni kalktı: tarayıcının iki çizim motoru
    katalogdan çıktı, `sheet.grid` bekleyen oldu.
  - Kanıt: kataloğun bellekteki dökümü (42 526 satır: komutlar, her proje türünün ve işin sekmeleri, modüllerin
    komut kümeleri, menüler, yöntemler, ikonlar) önce ve sonra karşılaştırıldı; fark yalnız o üç komutun altı
    satırı. CAD manifestinde iki satır gitti, `python.console` geldi, `tool.stakeout` çalışıyor oldu, dört başlık
    masaüstünün adını aldı. İşlemler üretecinin beklenen değerleri aynı.
  - Yeni kural sınamaları: çalışan her komutun işleyicisi var (1 030 komut; önce yalnız `PORTED`'ın 677'si); çalışan
    her komutun bir yeri var ya da adıyla çalışanların 20'lik listesinde (eski şeridin yerleştirdiklerini koruyan
    sınamanın yerine).
  - Karar: şerit (`ribbon.json`) ve işlem düzeyleri (`operations.json`) ayrı dosya kalır: biri yerleşim, öbürü
    ürün işlemine eşleme; komutun kendi kaydı değiller. Kalan: koddaki web döneminden adlar (`icons::from_web`…) ve
    “the web's” yorumları BK-87'nin kalanıdır.
- [x] **BK-24** (B5; ADR 9400) Araç listesi tek tablo: `interaction/src/core/tool_table.rs`'te her araç bir satır
  (`kimlik => yeni araç,`); kimlik listesi (`TOOLS`) ve aracı kimliğiyle kuran işlev ondan üretilir. İki liste ayrı
  ayrı 248 kimlik sayıyordu (aynı küme, farklı sıra). `session.rs` 2 180 → 1 491 satır, boy tabanından çıktı. Yeni
  sınama: her satırın kurduğu araç satırın kimliğini söyler.
- [x] **BK-25** (G1) Aşama 8'de yapıldı: BK-82 (komut kataloğu) ve BK-83 (TypeScript yalnız Bulut için).

### Aşama 3 — Masaüstü kabuğu

- [x] **BK-30** (C2, C6) Pencere arayüzü: başlık, olay, görünüm, iz denetimi ve kapanış tek nesnede; çekirdek ve
  modül pencereleri aynı arayüzü kullanır. `ModuleParts`'a öntanımlı gövdeler.
  - [x] `ModuleParts`'ın 27 yönteminden 20'si öntanımlı gövde aldı (komut, panel, sekme yok; kanca bir şey yapmaz;
    işaret, önizleme, izleme yok). Dört modül paketindeki 108 yöntemin 53'ü yalnız bunu yineliyordu ve silindi
    (Mimari 7, CBS 16, Harita 12, Yol 18). Yeni modül yedi yöntem yazar: kimliği, profili, durumu, iletileri ve
    pencerelerinin görünümü, başlığı ve iz denetimi.
  - [x] Çekirdek pencereleri için pencere arayüzü (`shell/dialogs.rs`): `DialogWindow` (kimlik, durum, açan komut,
    başlık, görünüm, olay, izin denetimi, kapanış, Esc, onay), durumlar `App::dialogs`'ta türüyle, iletiler
    `Message::Dialog`, ekranda `Dialog::Own`. Pencere kendi dosyası ve crate kökündeki listede bir satırdır
    (`dialog_list.rs`; kabuk katmanın dosyasını anamaz). İlk pencere: 2B düzleme indir; yedi merkezî dosyadaki on
    düzenlemesi kalktı. Yeni pencerenin tarifi kılavuz §9.7a.
  - [x] İkinci öbek: dört rapor penceresi (Taşınma raporu, Açılış raporu, Dışa aktarma kaybı denetimi, Katalog geçiş
    raporu). Taşıma betikle yapılır (`Dialog` ve `Message` kolları, güncelleme, görünüm, iz ve komut kolları
    kalkar; pencerenin dosyası `WINDOW`'unu alır); pencerenin durumu `App`'te kalabilir (`state()` yok der).
  - [x] Üçüncü öbek: altı pencere (Çizim standardı, Çizgi tipleri, Tarama desenleri, Stil etkisi, Görünümler,
    Boy kesit önerisi). Betik `scripts/dev/dialog_move.py` taşıma bitince silindi (29 Kasım 2026).
  - [x] Dördüncü öbek: yedi pencere (Katmanları temizle, Katman listesi, Pafta seti, Bul ve değiştir, Blok
    öznitelikleri, Katman durumları, IFC modeli); kapanışta yaptıkları da pencereye taşındı (`closed`). Arayüzde
    18 pencere var.
  - [x] Beşinci öbek: yedi pencere (Yazı tipi raporu, Çıktı ölçeği; yazı araçlarının üç ve kılavuz araçlarının iki
    penceresi). Bir durumu ve bir olay türünü paylaşan pencereler `dialogs::Plain` satırlarıdır; izlerin
    yanıtlamadığı pencere eski adını ve ret sözünü korur. Arayüzde 25 pencere var.
  - [x] Altıncı öbek: yedi pencere (Pafta ayrıntıları, Çizim stilleri, İnceleme notları, Standart kur, Veri
    çıkarımı, Tablo ekle, Tablo düzenleyici). Arayüzde 32 pencere var.
  - [x] Yedinci öbek: sekiz pencere (Blok kartı, Parametre grupları, Tip değerleri, Blok çizelgesi, Harita
    sistemi, Çakışan katmanlar, Başka çizimden al, Tablo stilleri): iletileri özelliğin kendi iletisi olan pencerenin
    yalnız ekrandaki yeri taşınır (betiğin `--row` kipi, `dialogs::Plain` satırı). Arayüzde 40 pencere var.
  - [x] Sekizinci öbek: altı pencere (Blok bul, Dizi bul, Parametreler, 3B görünüm, Ek, Fotoğraf görüntüleyici).
    Sınamalar ekrandaki pencereyi `app.shows(&PENCERE)` ile sorar. Arayüzde 46 pencere var.
  - [x] Dokuzuncu öbek: sekiz pencere (Servis bağlantıları, Servis ekle, Veri akışı, Dış başvurular, Dış başvuru
    ekle, Blok tanımla, Blok etkisi, Blok değiştir); izlerin iki satır içi yanıtı kendi özelliklerine taşındı, Blok
    tanımla Esc listelerinden çıktı (`.escapes()`). Arayüzde 54 pencere var.
  - [x] Onuncu öbek: beş stil penceresi (Katman stili, Stil yöneticisi, Lejant, Sembol tasarımcısı, SVG
    düzenleyici), `dialogs::Plain` satırları; iletileri özelliklerinin. Kapanıştaki soruları pencerenin `closing`'inde
    (Katman stili uygulanmamış değişiklikte sorar, pencere kalır). Altındaki pencereye dönen Sembol tasarımcısı ve SVG
    düzenleyici altındakini pencerenin kendisiyle karşılaştırır (`Dialog::Own(Shown(&STYLE_MANAGER))`); statik bir
    desen olamaz. Arayüzde 59 pencere var.
  - [x] On birinci öbek: Hakkında (kendi dosyası ve komut satırı; görünümü `view.rs`'te kaldı, koordinat sisteminin
    başlığı CAD katmanınındır), Kısayollar (`.escapes()`), Katman silme ve Kaynaktan oku soruları (Tamam'ları
    pencerenin `confirming`'inde; `Plain`'e eklendi), Yazı ve Ölçü stilleri (Sil sorusu `closing`'de). Mimari paketi
    kabuğun penceresini adıyla sorar (`w.0.id() == "shortcuts"`). Dokunulan iki arayüz metnindeki web atfı kalktı.
    Arayüzde 64 pencere var.
  - [x] On ikinci öbek: sayı taşıyan iki kol (Eşleme adayları, Farkları al): pencerenin hangi görünümün revizyonu
    için açık olduğu bölünmüş görünümün durumundadır (`Split::asked`); görünüm kapanınca sırası düzelir ya da pencere
    kapanır. Arayüzde 66 pencere var.
  - [x] On üçüncü öbek: kabuğun on penceresi: bulutun Giriş, Yükle, Çakışmalar, Kopyayı kaldır, Proje sona erdi,
    Yeniden adlandır, Çöp kutusuna taşı ve Paylaş pencereleri, Kurtarma ve Başlangıç. Bloklu kapanışları (Paylaş'ın
    sorusu, Yükle'nin süren gönderimi, Kopyayı kaldır'ın altındaki katalog) pencerenin `closing`'inde. Arayüzde 76
    pencere var.
  - [x] On dördüncü öbek: Uygulama ayarları, Eklentiler, bulutun revizyon sorusu, aktarım pencereleri ve Proje
    (Yeni proje, Proje ayarları). Koşullu kapanışları (ayarların üstündeki ajan penceresi, eklenti incelemesi ve
    bölmesi) `closing`'de; Yeni proje'nin tür sorusunun başlığı ve iz yanıtı satırın `titled`/`answered`'ında. Altına
    dönülen pencere ve seçimden dönülen aktarım penceresi pencerenin kendisiyle karşılaştırılır. Hepsi bir arada
    programın sınaması pencereyi adıyla sorar. Arayüzde 81 pencere var.
  - [x] CBS katmanının 55 penceresi zaten kendi katmanında gruplu (`App.gis`, `Dialog::Gis`). Kabuğun onlar için
    tuttuğu pencere başına kollar (izlerin başlığında 32, iz yanıtında 32, `close_dialog`'da 18) CBS katmanının
    kendi işlevlerine taşındı (`gis/gis_windows.rs`: `gis_dialog_title`, `gis_dialog_control`, `gis_dialog_closed`);
    kabuk `Dialog::Gis` için birer kol tutar. Kabuk → CBS bağı 40 → 38 dosya.
  - [x] Arazi işinin on penceresinin izlerdeki 20 kolu `terrain_work.rs`'e (`terrain_dialog_title`,
    `terrain_dialog_control`; eşleşme jokersiz, yeni tür kolsuz derlenmez), şablon işinin kapanış ve Tamam kolları
    `template_work.rs`'e taşındı. Kabuk → CAD bağı 77 → 75 dosya.
  - [x] Bulut projeleri (katalog): `close_dialog`'daki üç koşullu kolu kataloğun `catalog_closed`'ında, sırasıyla
    (üstündeki paylaşım penceresi, proje formu, soru ya da süren açılış önce gider, pencere kalır). Arayüzde 82
    pencere var.
  - Durum (29 Kasım 2026): özellik pencerelerinin 82'si arayüzde; `Dialog` 88 → 7, `Message` 188 → 160 kol. Yeni
    pencere merkezî dosyalara yazılmıyor (C2'nin şikâyeti kapandı).
  - Kalan 7 kol, gerekçesiyle: `Own` (arayüzün kendisi); `Gis`, `TerrainWork`, `TemplateWork`, `Module` (iç içe
    türler; kabukta türü başına kol tutmazlar, görünüm, başlık, iz yanıtı ve kapanış kendi katmanlarındadır);
    `Unsaved(Then)` (Tamam'ı ve Kaydet'i bir görev döndürür, arayüzün `confirmed`'ı döndürmez; ne yapılacağını taşır);
    `Portal` (masaüstünün portal dosyaları penceresi; sahip portalı yeniden yazarken dokunulmadı, 29 Kasım 2026).
    Modül pencereleri de arayüze geçerse `ModuleParts`'ın `kind` ile dallanan altı yöntemi kalkar (ayrı iş).
- [x] **BK-31** (C1) CAD katmanı CBS gibi gruplanır: `App.cad`, `Message::Cad`, `Dialog::Cad`; pencereler öbek öbek.
  - **Sahibin kararı (29 Kasım 2026, gece): yapılsın.** Aşağıdaki ölçüm ve “yapılmasın” önerisi o karardan önceydi.
  - [x] `App.cad` (29 Kasım 2026): CAD katmanının türündeki 59 alan `crate::cad::CadState`'e taşındı
    (`apps/desktop/src/cad/state.rs`, CBS'nin `gis/state.rs`'i gibi); `App` 232 → 174 alan. Kullanımlar derleyicinin
    “`App`'te bu alan yok” hatalarının konumundan `cad.` eklenerek düzeltildi (2 181 yer, ~230 dosya; aynı adlı başka
    yapıların alanlarına dokunulmadı). CBS → CAD bağı 54 → 52. Masaüstü çekirdeği (2 623), dört modül paketi, birleşik
    program, tek modüllü 17 derleme yeşil; Blok kartı'nın resmine bakıldı. `drawing_standard.rs` biçimle sınırı
    geçtiği için sınamaları kendi dosyasına ayrıldı.
  - [x] `Message::Cad` (29 Kasım 2026): CAD katmanının türünü taşıyan 40 ileti kolu `crate::cad::Event`'e, kolları
    `App::cad_event`'e taşındı (CBS'nin `gis_event`'i gibi); `Message` 160 → 121 kol. Kullanımlar (927 yer)
    derleyicinin konumlarından `Message::Cad(crate::cad::Event::X(…))` diye yazıldı. Python konsolu düzenleyen
    iletileri artık CAD katmanına sorar (`Event::edits_drawing`); kabuk CAD'in kollarını anmaz. Katman menüsünün
    sınaması iletinin `Debug` metnini okuyordu, yeni biçimine göre.
  - [x] `Dialog::Cad` (29 Kasım 2026): `TerrainWork` ve `TemplateWork` `crate::cad::CadDialogKind`'ın kolları; kabuğun
    beş yeri (başlık, izin denetimi, çizim, kapanış, onay) CAD katmanının birer yöntemine sorar (`cad_dialog_*`).
    `Dialog` 7 kol (CAD'in kendi kolu yok). Arazi yüzeyleri'nin resmine bakıldı. Sonuç: `App` 232 → 174 alan,
    `Message` 160 → 121 kol; yeni CAD penceresi, iletisi ve sorusu `cad/state.rs`'e yazılır (CBS'nin `gis/state.rs`'i
    gibi).
  - **Ertelendi; karar sahibin (29 Kasım 2026, ADR 9400).** BK-30, 32 ve 33'ten sonra ölçüm: `App` 230 alan (59'u CAD
    katmanının türü, 33'ü pencere durumu), `Message` 160 kol (40'ı CAD), `Dialog` 35 kol (2'si CAD). Yeni pencere,
    komut ve kanca artık kabuğun merkezî dosyalarına yazılmıyor; gruplama bu yüzden yazılan yer sayısını azaltmaz,
    yalnız alanı `shell/app.rs`'ten CAD katmanının bir dosyasına taşır (59 alanın binlerce kullanımı yeniden adlanır).
    Öneri: yapılmasın; çekirdek katmanlara bölünecekse (sahibin beklettiği iş) onunla birlikte yapılsın.
- [x] **BK-32** (C3) Komut tablosu: `(kimlik, işleyici, açık mı, işaretli mi)`; `App::run`'ın zinciri ve 328 kolu
  tabloya döner.
  - [x] Sessiz düşen kol kalmadı (ADR 9401 §13): on bir özelliğin dağıtıcısı kolu olmayan komutu `_ => {}` ile
    geçiriyordu; şimdi “işleyicisi eksik” der (`App::no_handler`). Programların sınaması çalışan 1 030 komutu çizimsiz
    ve çizimli koşar (önce yalnız çizimsiz: çizim soran dağıtıcının kolları hiç denenmiyordu); hepsi geçti.
  - [x] Pencere açan komut penceresinde bildirilir (`DialogWindow::command`, BK-30); `App::run`'ın son kolu ona sorar.
  - [x] Düzenek (`shell/command_rows.rs`, programın listesi kökte `command_list.rs`): komutun işleyicisi bir satırdır
    (`Row`: kimlik, işleyici), kimliğe bakarak yanıtlayan kural bir ailedir (`Family`: araçlar, modüllerin komutları,
    hazır altlıklar, pencereler…). `App::run` 717 satırdan 46'ya indi: ön denetimler, satırın aranması, sırayla
    aileler. Sıraya bağlı 25 adımlı zincir açık bir listedir (10 aile). İlk satırlar: on özelliğin kendi listesi
    (98 komut) ve pafta kipinin dört komutu. Programların sınaması her satırın kimliğini her aileye sorar: ikisi
    birden yanıtlamaz, bu yüzden satırların sırası yoktur.
  - [x] Büyük eşleşmenin 246 kolu özelliklerinin satırlarına taşındı; eşleşme (`run_arm`) kalktı. Kol, çağırdığı
    yöntemin tanımlandığı dosyada `command_row!` oldu (betikle; betik iş bitince silindi). Bugün 358 komut satırla
    (260'ı yazılı satır, 126 dosyada; 98'i on özelliğin listesinden), kalanı 15 aileyle çalışır.
    `shell/app/commands.rs` 1 087 satırdan 547'ye indi.
    - [x] İlk öbek: CBS katmanının 46 kolu, 36 dosyaya.
    - [x] İkinci öbek: CAD katmanının 108 kolu, 58 dosyaya.
    - [x] Üçüncü öbek: kabuğun 69 kolu betikle, kalan 31 kol elle: korumalı iki çift tek satır oldu (Kaydet: bulut
      projesi sunucuya; Esc: iptal edilecek iş yoksa tam ekrandan çıkar), kimliği kuralla bulunanlar aile oldu
      (proje türleri, seçim filtresinin türleri, grafik türleri, yazı araçları, kılavuz araçları, tipli katmanlar).
  - [x] Komutun durumu satırın yanında: `checked`, `available` ve `why_disabled`'daki 52 + 44 + 10 kol satırların
    `.checked(…)`, `.enabled(…)`, `.why(…)` eklerine ve ailelerin aynı adlı alanlarına taşındı; üç işlev birkaç
    satırdır. Eski eşleşmelerle yenisi, silinmeden önce kataloğun 1 039 komutu için on iki program durumunda
    karşılaştırıldı: fark yok. `shell/app/commands.rs` 309 satır (BK-32'den önce 1 087).
- [x] **BK-33** (C4) İleti sonrası kancalar açık bir listede; altı `*_wanted` alanı tek kuyruk.
  - [x] Tek kuyruk (`shell/asked.rs`, `App::asked`): aracın güncellemeden sonra yapılmasını istediği altı iş (metin
    dosyası, resim dosyası, raster değerleri, nokta bulutu sorgusu, ağ sorusu, komut) `Ask`'ın altı koludur; her kanca
    kendininkini istenen sırayla alır, çizimden çıkılınca kuyruk tek satırla boşalır. `App` altı alan kısaldı.
  - [x] Kancaların sırası tek listede (`apps/desktop/src/after_list.rs`, türü ve koşucusu `shell/after.rs`): 62 satır,
    her satır bir kanca; `update` 155 satırdan 36'ya indi ve hiçbir özelliği adıyla anmıyor. Başka bir kancadan sonra
    gelmesi gereken satır bunu söyler (`.after(&[…])`), listenin sınaması tutar. Çağrı sırası eskisiyle mekanik olarak
    karşılaştırıldı (63 çağrı, aynı sıra).
  - [x] Ölçüm (C4'ün maliyeti): fare hareketinde 62 kancanın toplamı geliştirme derlemesinde 13 µs, en pahalısı 2 µs;
    çizimin büyüklüğüyle değişmiyor (ADR 9400). Kancaları iletiye göre seçmek bugün gerekmiyor; ölçüm depoda
    (`after_list::tests::cost`).
- [x] **BK-34** (C5) Gerçek modül ağacı: `shell/mod.rs`, `cad/mod.rs`, `gis/mod.rs`; `native/application`'da beş
  klasör modülü.
  - [x] Masaüstü çekirdeği: 294 modül bildirimi `lib.rs`'ten üç katmanın `mod.rs`'ine geçti (kabuk 111, CAD 112,
    CBS 71); `lib.rs` 623 satırdan 37'ye indi ve üçünü kökten yeniden dışa aktarır, çağıran hiçbir yol değişmedi.
    Bağımlılık denetimi modüllerin katmanını yeni yerinden okur; hiç modül okuyamazsa geçmez (eski okuyucu boş
    `lib.rs`'te her bağı “yok” sayıyordu).
  - [x] `native/application`: 625 modül bildirimi beş klasörün `mod.rs`'ine geçti (çekirdek 187, Mimari 103, CBS 145,
    Harita 54, Yol 136), özellik koşullarıyla birlikte; `lib.rs` 1 785 satırdan 160'a indi. Özellik sınaması
    (`module_features`) modülleri yeni yerinden okur ve hiç okuyamazsa geçmez; tek modüllü 17 derleme yeşil.
    Commit `aa7fe364c`: iletisi yalnız madde tarifinin temizliğini söyler (BK-87), bu taşıma da o commit'tedir (iki
    işin ayrı commit'lenmesi sırasında birleşti; geçmiş yeniden yazılmadı).
- [x] **BK-35** (C5) Kabuktaki modül dalları profile taşınır; `module_deps.baseline.json` azalır.
  - Ölçüm: tabandaki 36 kabuk ve 7 CAD dalının 12'si ve 7'si dosya içi sınama modülündeydi (modülün programı gibi
    davranan sınama); bekçi artık `#[cfg(test)]` bloklarını saymaz. Gerçek dal: kabukta 24, CAD'de 0.
  - Yapılan: modülün kendi programının sözleri (başlangıç ekranında Yeni ve Aç'ın altı, uygulama menüsünde Yeni'nin
    notu, yeni proje penceresinin başlığı), projeleri veri kaynağında tutup tutmadığı ve programın şerit sekmesi
    modülün profilinden okunur (`ModuleProfile::program`, `stores_projects`, `program_tab`). “Yeni hiçbir şey
    sormaz” modülün ortak tanımındadır (`kentos_launch::Module::new_at_once`): çekirdeğin 52 sınaması Mimari'nin
    paketi olmadan ona dayanıyor. Kabuk dalları 24 → 7 (taban 36 → 7), CAD 7 → 0.
  - Kalan 7 dal: katalogdan modülün komut kümesinin kurulması (2), yeni proje sihirbazının CBS ile CAD işi ayrımı (4),
    Mimari'nin ad tablosu (1).

### Aşama 4 — Dev işlevler ve dosyalar

- [x] **BK-40** (D3) 800 satırı geçen 25 işlev doğal dikişlerinden bölünür, sonra tabandaki dosyalar. Sıra: `kcad`,
  `properties/commit.rs`, `forms/designer`, `ifc/arch.rs`, `regulation_audit.rs`, arayüz kiti.
  - Ölçüm (29 Kasım 2026; metinleri, çok satırlı ve ham metinleri, karakterleri ve yorumları ayıklayan tarayıcıyla;
    sınama dosyaları ve dosya içi sınama modülleri dışında 56 439 işlev): 800 satırı geçen **16** işlev kaldı. Planın
    25'inden dokuzu Aşama 2 ve 3'te kalktı (kataloğun üç işlevi, `App::run`, `update`…).
  - [x] `cad/properties/commit.rs::commit` 1 640 → 665 satır: yapının hücreleri (açıklık, mahal, döşeme, giydirme
    cephe, duvar: `element`, 543 satır; mimari alanlar: `arch_field`, 517 satır) `commit_building.rs`'e ayrıldı.
    Kollar olduğu gibi taşındı (76 `return` `Some(…)` oldu); yapıya ait olmayan alan “yok” verir, `commit` sürer.
  - [x] `gis/forms/designer/step.rs::forms_step` 1 616 → 171 satır (110'u olayları adıyla sayan eşleşme; commit
    `45a9e055b`'nin iletisi “60 satır” der, yanlıştır): 131 olayın 124 kolu konusuna göre dokuz işleve
    ayrıldı (en uzunu 393 satır; `step_structure.rs`, `step_content.rs`, `step_rules.rs`, `step_saving.rs`). Olayın
    hangi işleve gideceği tek eşleşmede yazılıdır ve derleyici eksik olayı kabul etmez. Kollar olduğu gibi taşındı
    (39 `return` `Stepped::Left(…)` oldu).
  - [x] `cad/properties/rows/entity.rs::entity_sections` 1 236 → 545 satır: büyük yedi türün satırları (çatı,
    ölçü, yazı, tablo, çoklu çizgi/alan, blok, resim) `entity/roof.rs`, `notes.rs`, `shapes.rs`'te kendi işlevlerinde.
  - [x] `cad/properties/rows/arch.rs::rows` 847 → 228 satır: kolon, merdiven, kiriş (`arch/structure.rs`), görünüş
    işareti ve etiket (`arch/marks.rs`) kendi işlevlerinde.
  - [x] `gis/forms/designer_view/inspector.rs::forms_inspector` 888 → 245 satır: alanın (437), ilişkili listenin
    (174) ve eylemin (167) özellikleri kendi yöntemlerinde.
  - [x] `ui/icon/draw.rs::draw` 809 → 472 + 437 satır: ikonların ikinci yarısı `draw_more`'da; iki eşleşme de
    bütün ikonları adıyla anar (öbürünün ikonları boş kol), derleyici eksik ikonu kabul etmez.
  - [x] `domain/casework.rs::lay_casework` 895 → 765 satır: tarifin denetimleri (kat, uçlar, kollar, köşeler,
    derinlik, modül ayarları) `casework/checks.rs`'te (`casework_checks`); dosya 2 000 satırın altına indi, boy
    tabanından çıktı.
  - [x] `map/map_survey_edit.rs::check` 1 338 → 26 satır: 22 işlem kolu üç öbek işlevine (kampanya ve oturum 232,
    çözüm 588, ağ ve kaldırma 593), her biri kendi dosyasında (`map_survey_edit/edit_*.rs`); işlemi öbeğine gönderen
    eşleşme her işlemi adıyla anar. Dosya 2 423 satırdan 1 116'ya indi, boy tabanından çıktı.
  - [x] `arch/regulation_audit.rs::findings` 1 178 → 679 satır: rampalar, ışıklıklar ve hava bacaları, asansörler
    ve kesitler kendi işlevlerinde; ortak bulgu toplayıcı (`push`) onlara verilir.
  - [x] `kcad/encode/schema.rs::schema_of` 2 174 → 9 satır: içindeki 22 yardımcı işlev modül düzeyine çıktı; zincir
    sırasını koruyarak dört parçada (507, 349, 677, 500 satır), eski yarısı `schema/older.rs`'te. Dosya 2 304 satırdan
    1 171'e indi, boy tabanından çıktı.
  - [x] `kcad`'ın dört kod çözücüsü/yazıcısı türlerine göre parçalandı, sıraları korunarak: `columns/pack::geometry`
    1 242 → 696 + 589, `columns/unpack::geometry` 1 601 → 592 + 557 + 477, `decode/objects/object` 1 459 → 732 +
    369 + 366, `encode/objects::object` 1 345 → 642 + 491 + 308; sonraki parçalar alt dosyalarda. İki dosya boy
    tabanından çıktı.
  - [x] `ifc/arch.rs::building` 2 051 → 757 satır: on bir aşaması (yapı öğeleri, giydirme cephe ve korkuluklar, dış
    duvarlar, açıklıklar, bacalar, mahaller, kat yükseklikleri, beyanlar, emsal bölgeleri ve gruplar, katman setleri
    ve tipler, kaplamalar) `arch/stages.rs`'te birer işlev; her biri okuduğunu alır, sonrakilerin okuduğunu verir.
    `arch.rs` 3 050 satırdan 1 757'ye indi, boy tabanından çıktı.
  - [x] `server/application/changes.rs::commit_in` 980 → 788 satır: projenin yamasının denetimleri (`check_patch`) ve
    yazma adımı (`write_changes`) kendi `async` işlevlerinde (`changes/commit_steps.rs`); dosya 2 343 satırdan
    2 154'e indi. 800 satırı geçen üretim işlevi kalmadı (56 497 işlev).
  - [x] Tabandaki dosyalar (BK-40'ın ikinci yarısı): boy tabanında 71 dosya vardı (2 000'in üstünde toplam 50 744
    satır); ilk aşamada 8'i, sonra kalanların hepsi tabandan çıktı. Taban boştur (29 Kasım 2026).
    - [x] `gis/sources/mod.rs` 3 876 → 2 127: üç komutun (`describe`, `edit`, `sync`) bölümleri kendi dosyalarında
      (`describing.rs`, `editing.rs`, `syncing.rs`), eski yollarından yeniden dışa aktarılır.
    - [x] Dosya içi sınama modülü yanındaki `<ad>_tests.rs`'e alındı (`#[cfg(test)] #[path] mod tests;`), sekiz dosya
      sınırın altına indi: `ifc/building.rs`, `geographiclib-rs/geodesic.rs` (geri alındı, 29 Kasım 2026: betikle yazılan
      sürüm kopyasıdır, bölmesi `scripts/vendor/geographiclib.py --check`'i bozuyordu; kopya boy bekçisinin dışında), `geometry-core/store/pack.rs`,
      `geometry-core/block.rs`, `geometry-core/geom/wall_join.rs`, `ncz/emit.rs`, `ncz/format.rs`,
      `application/core/tables_edit.rs`.
    - [x] Bölüm başlıkları ve konuları boyunca: `maplibre/lib.rs` (4 107 → 1 450), `qml/lib.rs` (3 342 → 155),
      `extensions/ui_panel.rs` (beş sınama modülü), `interaction/arch/arch_tools.rs`, `application/core/profile_files.rs`,
      `application/arch/arch_audit.rs`, `sheet/ops.rs`, `style-core/style/build.rs`, `native/style/batches.rs`.
    - [x] Sınama dosyaları konularına göre (yardımcılar dosyada kalır, sınamalar alt dosyalara): MCP (6 420 → 142;
      beş konu), DXF yazma (4 646 → 1 022), başsız konak, işlem araçlarının durumları, DXF okuma, IFC yapısı, pafta
      tasarımcısı, 3B yapı, bulut eşitlemesi, hacim penceresi.
    - [x] Üretim dosyaları: `ui/widget/docking.rs` (model, yerleşim, bileşen; 4 333 → 1 852), `formats/dxf/emit.rs`
      (yazıcının 52 yöntemi konularına göre dört `impl` dosyasında; 4 241 → 1 776), `raster/ops.rs` (işin kurulumu ve
      koşusu; 3 593 → 1 970).
    - [x] Kalan 41 dosya aynı yollarla: dosya içi modüller (`gpkg_tiles.rs`'in `read`, `write`, `tests`'i) kendi
      dosyalarında; işlev öbekleri (`changes.rs`'in satır denetimleri, `kcad/decode.rs`'in proje ayarları, mimari
      kesitin öğeleri, çatı-merdivenleri ve görünüşleri, GeoPackage yazımı, merdiven ve rampa geometrisi, komut
      satırının konsolu, yazı yerleşimi, işlem sonuçlarının yazılması, ajanın atölye araçları, GeoPackage tablo
      işleri, sözleşmelerin imar, form gövdesi, alan değeri ve blok bölümleri, Yol pencerelerinin grafikleri); büyük
      `impl` blokları konularına göre (vitrin, işleyici GPU'su, yol aracı, uzamsal dizin, DXF nesne yazıcısı, eklenti
      bildirimi, özellik denetçisi, çizici, form oturumu, eklenti kaydı, pafta galerisi); sınama dosyaları konularına
      göre (PostGIS, portal, yetenekler).
    - Sonuç (29 Kasım 2026): **taban 71 dosyadan 0'a indi**; 2 000 satırı geçen Rust dosyası yok. Her adımda dokunulan
      crate'lerin sınamaları, çalışma alanı (`--all-targets`), `make guard` ve tek modüllü 17 derleme yeşil. Koşulamayan:
      `crates/native/postgis/tests/all.rs`'in `#[ignore]`'lu uçtan uca sınaması yalnız
      `scripts/fixtures/postgis_cases.py` ile koşar; bu Mac'in Python'unda `psycopg2` ve GDAL bağları yok. Taşınan
      sınamalar derleniyor, koşulmadı.
      (en büyükleri `ui/widget/docking.rs`, `formats/dxf/emit.rs`, `raster/ops.rs`, `ui-showcase/app.rs`,
      `contracts/arch/arch.rs`) ve veritabanı isteyen iki sınama dosyası (`postgis/tests/all.rs`, sunucunun
      `portal.rs`).
    - Önceden kırmızı, dokunulmadı: `geographiclib-rs`'in sınamaları derlenmiyor (`approx` crate'i geliştirme
      bağımlılığı olarak yazılı değil; `geomath.rs` ve `polygon_area.rs` de aynı); yeni bağımlılık sahibin onayını
      ister.

### Aşama 5 — Ortak alt düzey yardımcılar

- [x] **BK-50** (F1) Sayı yazımı ve okuması tek yerden.
  - [x] Pencerelerin sayı alanı (29 Kasım 2026, ADR 9401 §17): 25 kopya dört türdü; tek okuyucu `shell/numbers.rs`
    (`field_number`, `field_number_named`, `typed_number`; `road_dialog::decimal_of` ona bağlı). Boş alan değer yok,
    virgül ondalık ayırıcı, yalnız sonlu sayı: yedi pencere `inf`'i ve `NaN`'ı sayı diye alıyordu, iki pencere virgülü
    okumuyordu. Yol tablolarının binlik gruplaması tek (`road_dialog::grouped`, binlik nokta, kesir virgül); iki
    taşıma penceresi ince boşluk ve U+2212 eksi yazıyordu.
  - [x] Sayımın yazımı (29 Kasım 2026): `kentos_num::text::thousands` (`12.400`) ve `thousands_signed`; yedi kopya
    ona bağlı (sunucunun ücretleri, raster, PostGIS, alan sorguları, koordinat sistemi, İşlemler, DXF alma raporu).
    İkisi binlikleri boşlukla yazıyordu (`250 000`, `2 199 464`); arayüz tek yazımla, noktayla yazar. Yol paftasının
    koordinat yazımı (`4 349 283.1234`) belirtimin kuralıdır, kalır; bulutun sayı metni (`&str`, baştaki sıfırla)
    kendi biçiminde kalır.
  - [x] Ondalık virgül (29 Kasım 2026): `kentos_num::text::comma(v, N)` (`format!("{v:.N}")` ve virgül, davranışı
    aynı); 53 yer (34 dosya, 10 crate) ona bağlandı: `format!("{v:.N}")`, `format!("{:.N}", v)` ve sonu birim metni
    olan biçimler. 156 `.replace('.', ",")`'ten 104'ü kaldı: birkaç satıra yayılan, birimi nokta taşıyan ya da sayı
    olmayan metni çeviren yazımlar; her biri okunarak geçer.
  - [x] Sondaki sıfırları atan yazım (29 Kasım 2026): `kentos_num::text::comma_trimmed(v, N)` (en çok N basamak,
    sondaki sıfırlar ve çıplak nokta atılır; 0 basamakta hiçbir şey atılmaz: kopyalar orada `100`'ü `1` yapardı). On iki
    yerel `fn comma` silindi (ortak `comma` içe alındı), dokuz kopya ortak işleve bağlandı; 24 yer, davranış aynı.
  - [x] Gösterim kuralı ve virgül (29 Kasım 2026): `display::fixed_comma(v, N)`; on iki yer ona bağlandı (renk
    planı ve kaçış yolu yazıları, blok değerleri, profil, kenet bulma, dönüşüm, katman listesi, veri karşılaştırma,
    nokta bulutu ve raster ekleme). Davranış aynı.
  - [x] Kalan virgül yazımları (29 Kasım 2026): sınama dışında 64 `.replace('.', ",")` vardı, 18 kaldı. İki yeni ortak
    işlev: `kentos_num::text::comma_shortest` (en kısa yazım, virgül; 21 yer: `format!("{v}")` ya da `to_string()`
    ardından virgül) ve `comma_signed` (işaretli, sabit basamak; 7 yer). Öbürleri var olan `comma` (birimli ve
    çok sayılı biçimler, sayı başına) ve `comma_trimmed`'e (sondaki sıfırı atan sekiz yerel kopya) bağlandı. Tek
    davranış farkı: −0 artık “-0” değil “0” yazılır. Gölge aracının cümlesi bütün metni değil sayıları çevirir
    (notlarında nokta yoktu, yazım aynı).
    - Kalan 18'in 5'i ortak işlevlerin kendisi (`comma`, `comma_trimmed`, `comma_shortest`, `comma_signed`,
      `display::fixed_comma`). 13'ü gerekçesiyle kalır: kullanıcının yazdığı kayıtlı değer metni (COGO, kendi
      basamaklarıyla); Yol çekirdeğinin hazır metinleri (km, eğim: `km_text`, `grade_text`; yedi yer, virgüllü
      biçimleri yazıcının kendisinde olmalı); ağ formunun kendi yuvarlaması (11 anlamlı basamak, iki yer);
      `kentos-num`'a bağımlı olmayan üç crate (`kentos-commands`, `kentos-extension-tools`, arayüz kiti).
    - Çekirdeğin metinden sayı okuyan beş yerel okuyucusu birleştirilmedi: kuralları farklı (bloğun özniteliği
      yalnız noktayı okur, imar denetimi boşluğu kırpmaz, imar taslağı kırpar, adres karşılaştırması ve ağ formu sıkı
      dilbilgilidir). Birleşmeleri girdinin anlamını değiştirir; her biri kendi kuralıyla kalır.
- [x] **BK-51** (F2) `Vec2` işlemleri ve adlı tolerans türü çekirdekte.
  - [x] Düzlemin aritmetiği (29 Kasım 2026): `geometry-core`'un `vec2` modülünde `sub`, `add`, `dot`, `cross`, `dist`
    (`kentos_num::hypot`; yanıtı sıraya bağlı değil). Metni bunlarla birebir aynı 68 yerel kopya (35 dosya;
    `geometry-core`, etkileşim, uygulama) onları aynı adla içe aktarır, çağıranlar değişmedi. Sözleşmelerin ayrı
    `Vec2`'sini kullanan dosyalar (çizim onarımı, sağlık denetimi, başsız aktarım denetimi) kendi kopyalarını tutar:
    o tür ayrı; iki `Vec2`'nin birleşmesi ayrı bir iştir.
  - [x] Adlı tolerans türü (29 Kasım 2026, ADR 9403 §9): `kentos_num::tol`, ölçüsüyle okunan `Tolerance` ve beş adlı
    tolerans (`SAME_PLACE` 10⁻⁹ m, `TOUCH` 10⁻⁶ m, `NO_LENGTH` 10⁻¹² m, `PARALLEL` 10⁻¹², `ANGLE` 10⁻¹² rad). Değerler
    bugünküler, hiçbir yanıt değişmez. Geometri çekirdeğinin belgesi bu anlamları birebir söyleyen 36 yerel sabiti
    sözlükten alır. Ölçüm: sınama dışında 2 217 çıplak literal, 250 yerel adlı sabit. Kalanı dokunulan dosya kuralıyla
    ad alır (yeni kod çıplak yazmaz). Bekçi yok: aynı literal ölçek çarpanı da oluyor (`* 1e-6`).
  - [x] Sözleşmelerin ayrı `Vec2`'sini kullanan dosyaların yardımcıları (30 Kasım 2026, ADR 9401 §9): çekirdeğin
    `vec2::dist_xy`'si `[x, y]`'sini veren her nokta türünü ölçer; çizim onarımı, sağlık denetimi, başsız aktarım
    denetiminin iki dosyası ve biçimlerin `geom::dist`'i kopyalarını bıraktı. Karar: iki `Vec2` ayrı kalır (tel türü
    ile hesap türü; birleşmeleri bir crate'i öbürüne bağlar), ortak yüzleri `[x, y]`. Formats, başsız konak,
    geometri çekirdeği ve onarım/sağlık komutlarının ortak durumları yeşil.
- [x] **BK-52** (F3) XML kaçışı, renk, base64, CRC, bayt okuyucu birer tane; PostGIS'in eski sürücüsü yenisinin
  arkasına. Renk: CSS rengini üç kod okuyor (`svg-core/src/values/color.rs`, `services/src/style/color.rs`,
  `maplibre/src/colour.rs`); ad tablosu iki yerde (ilk ikisi). MapLibre okuyucusu adları BK-15'te SVG çekirdeğinden
  almaya başladı.
  - [x] Renk (29 Kasım 2026, ADR 9401 §15): CSS'in 148 renk adı tek tabloda (`kentos_style_core::css`); SVG çekirdeği ve
    stil okuyucusu onu kullanır. MapLibre okuyucusunun `rgb()`/`hsl()` kopyası kalktı, stil okuyucusunu kullanır.
    HSL kesin kesirle hesaplanır: iki kopya tam yarıya düşen kanalı son basamağa göre farklı yuvarlıyordu (238 500
    girdinin 2 194'ünde biri, ikisi de kimi zaman yanlış). Bağımsız başvuru `fixtures/style/v1/css-colour.json`
    (5 462 durum, Python `Fraction`; üreteci `scripts/fixtures/css_colour_cases.py`); eski hesap 33'ünde yanlıştı.
    SVG çekirdeğinin işlev okuyucusu (JavaScript'ten taşınan gevşek sayı okuması, simge çıktılarının dayanağı) ayrı
    kalır.
  - [x] XML kaçışı (29 Kasım 2026, ADR 9401 §16): yeni `kentos-codec` crate'i (bağımlılıksız) tek kuralı tutar: `& < > " '`
    varlık, XML 1.0'ın sahip olmadığı karakter atılır. On dört kopya ona bağlandı (biçimler: WGS 84, LandXML, SLD, saha
    dosyası, VRT, raster üst verisi; IFC: BCF, IDS; SVG çekirdeği: dışa aktarma, model; pafta SVG'si; grafik SVG'si;
    çıktı önizlemesi; sunucunun önizlemesi). Kendi kuralı olan beşi kalır: GML (atılanı sayar, `\r` → `&#13;`), ODS
    ve XLSX (kendi kodları), PDF/A üst verisi (boşluk koyar), çalışma kitabının bayt kaçışı. Önce kırmızı olan sınama
    IDS yazıcısında; saklı çıktılardan yalnız dört pafta SVG'si değişti (`&#39;` → `&apos;`, aynı karakter).
  - [x] base64 (29 Kasım 2026): `kentos-xml` `kentos-codec` oldu (`xml` ve `base64` modülleri, bağımlılıksız). Kurallı
    base64 (RFC 4648, dolgulu; katı okuyucu) sözleşmelerden oraya taşındı, sözleşmeler yeniden dışa aktarır; altı
    kodlayıcı kopyası (API'nin e-postası, stil yöneticisi, eklenti paneli, servis kimliği, ifade dili, stil
    değişimi) ona bağlandı; çıktıları bayt bayt aynıydı. Sınama RFC 4648 §10'un vektörleri. Yabancı dosya okuyan
    gevşek çözücüler (SVG'deki resim: URL-güvenli ve dolgusuz; NCZ: bozukta boş; stil değişimi ve ifade dili:
    dolgusuz) bilerek ayrı kalır.
  - [x] CRC-32: iki kopya vardı (ZIP ve PNG); PNG'ninki tabloyu her parçada yeniden kuruyordu. Tek CRC `kentos-zip`'te,
    parçalı biçimiyle (`crc32_parts`); PNG onu kullanır, `IEND`'in belirtimdeki CRC'si (0xAE426082) sınanır.
  - Bayt okuyucuları birleştirilmedi, gerekçesiyle: her biçimin imleci kendi hata türünü (`Option`, `String`, `Fault`,
    kendi `R`'si) ve kendi bayt sırası kuralını taşır; ortak bir imleç her birine hata eşlemesi ister, kazancı küçüktür.
  - [x] PostGIS'in eski sürücüsü (`native/postgis`) yenisinin (`native/data-postgis`) arkasına. Yapılan (29 Kasım
    2026): iki sürücünün birebir aynı SQL yazımı (`quote`, `qualified`, `literal`) tektir: yeni sürücünün `spell`
    modülü; eski sürücü onu kullanır, bağımlılık yönü kuralı (`scripts/arch/deps.mjs`) bu yönde açıldı, tersi
    kapalı. Kalan: bağlantı ve tablo okumasının da yeni sürücüye geçmesi (bağlı katman Harita'nın teslim yoludur;
    ayrı iş, ölçümüyle).
    - Okundu (29 Kasım 2026): iki bağlantı aynı işi yapmıyor, eskiyi yeninin bağlantısına bağlamak davranış değiştirir.
      (1) Parola iki ayrı cihaz deposundan gelir: eski `connections::password_for` (bağlı katmanlar, ADR 0623,
      `postgis/src/lib.rs:94`), yeni `kentos_data::secrets::password` (veri katmanları, ADR 9101,
      `data-postgis/src/connect.rs:103`). Birleşmeleri kayıtlı parolaların bir depodan öbürüne taşınmasını ister:
      kullanıcı verisi, **sahibin kararı**. (2) Yeni sürücü her bağlantıda `DateStyle 'ISO, YMD'`,
      `standard_conforming_strings`, `extra_float_digits 3` ayarlar; eski hiçbirini. Eski sürücü metin sütunlarını
      `::text`, ondalıkları `::float8` (ikili) okur (`lib.rs:182`): ISO tarih çıktısı sıradan etkilenmez, tablonun
      revizyon özeti (satırların SHA-256'sı) büyük olasılıkla değişmez; canlı veritabanında ölçülmeden geçilmez.
      (3) Ulaşılamayan bağlantının dili ayrı (`probe::Diagnosis` ile `DataError::Unreachable`): bağlantı formunun
      iletileri değişir. Sıra: depo kararı, sonra bağlantı, sonra tablo okuması; her biri PostGIS sınamalarıyla.
    - [x] Parola ve oturum (30 Kasım 2026, ADR 9401 §20): iki “depo” aynı depoya giden iki yolmuş; Python ve MCP veri
      sürücülerinin bulucusunu kaydetmediği için veri katmanı orada masaüstünün kaydettiği parolayı bulamıyordu. Tek
      bulucu `kentos_data::secrets`; cihazın deposu kendini kaydeder, üç konak ve bağlı katmanın bağlantısı onu
      çağırır. Kullanıcı verisi taşınmadı. Bağlı katmanın bağlantısı veri sürücüsünün oturum ayarlarıyla ve adıyla
      kurulur (`spell::SESSION`): tarih stili ISO olmayan sunucuda tarihler artık iki sürücüde aynı yazılır. Gerçek
      PostGIS'te veri sürücüsünün uygunluk takımı ve bağlı katmanın 28 durumundan 27'si yeşil. Düşen tek durum ağın
      `.invalid` çözmesidir, eskiden de düşüyordu.
    - [x] Tablo okuması (30 Kasım 2026, ölçüldü, ADR 9401 §20): bilerek ayrı kalır. Aynı tablo (25 sütun türü, uç
      değerler, eğri ve boş geometriler) iki sürücüyle okundu. Geometriler bayt bayt aynı, 21 tür aynı; dört tür farklı:
      `real` (bağlı katman saklı sayıyı tam, veri sürücüsü en kısa ondalığını okur), `timestamp` ve `timestamptz`
      (veri sürücüsünde `T`), `oid` (metin ile tam sayı). Revizyon özeti ve satırların tabanı değişirdi: geçişten sonra
      her yazma “başkası değiştirdi” diye reddedilirdi. Coğrafya tablosunun alanı da ayrı (düz kutu ile coğrafyanın
      `&&`'ı: 1 satıra 3). Düzenlemenin kilit altındaki okuması veri sürücüsünün havuzuna giremez. Ortak olanlar SQL
      yazımı, parola bulucusu ve oturumdur; farkları `postgis/tests/all/driver_values.rs` sabitler (kabul betiğinin
      veritabanında).
- [x] **BK-53** (F4) Grafik paleti ve yazı boyu tema jetonu; komut sonucu tek yardımcı; kullanılmayan yedi kit
  bileşeni için sahibin kararı. MCP sınamalarının ortak `call` yardımcısı (133 kopya).
  - [x] Grafik paleti (29 Kasım 2026): DESIGN.md §7.17'nin seri renkleri (`--chart-1` … `--chart-8`, Diğer) kitin
    jetonlarında (`Tokens::series`, `series_other`); CBS grafiklerinin paleti onu kullanır, Yol grafiklerinin elle
    yazılmış yeşili, turuncusu ve moru (14 yer) aynı tonun serisine geçti. Kübaj penceresinin resmine bakıldı.
  - [x] Komut sonucu: `App::answered`'ın çıktısını almayan eşi `App::said`; birebir aynı iki yerel kopya ona bağlı.
    Öbür eşlemeler pencereye özgü ileti yazar, kopya değildir.
  - [x] MCP sınamalarının `call`'ları (29 Kasım 2026): 159 kopyanın 151'i yalnız istemci adıyla ayrılıyordu (ad hiçbir
    sınamada geri okunmuyor); sınama programının kökünde tek `meta`, `call` ve tamamlanmayı da bekleyen `called`
    (14 dosya onu `call` adıyla alır). Kalan 8'i kendi isteğini kurar ya da görevi bekler, ayrı kalır. 314 sınama geçti.
  - [x] Yazı boyu (29 Kasım 2026): programlardaki 620 sabit `.size(N)`'in 577'si simge boyu, 28'i kitin vitrinindeki ya
    da anahtar/onay kutusu ölçüsü; yazının boyu 15 yerde sabitti (blok pencereleri, başlatıcı, saha gönderimi). Onlar
    kitin jetonlarına bağlandı (12 `caption`, 13 `body`, 14 `heading`, başkası `from_default`): varsayılan boyda aynı,
    yazı boyu ayarıyla büyür. Jeton zaten vardı (`typography`), eksik olan kullanımıydı.
  - [x] Sabit renkler (29 Kasım 2026, ölçüldü): 114 `Color::from_rgb*`'nin 47'si kitin vitrininde, yarıdan çoğu
    verinin rengini (onaltılık metin, piksel, katman rengi) çeviriyor. Gerçek kopya kenet rengiydi: SVG düzenleyicisi
    çizim alanının işaret renklerinden (`viewport::mark_colors`) alır. Kalanlar zemine göre seçilen çizim işaretleri
    (etiket, tablo, paftanın vurgusu); her biri kendi zemininin rengi, tema jetonu değil.
  - [x] Kullanılmayan yedi kit bileşeni: sahibin kararı (29 Kasım 2026) “kalsın”. Kitte ve vitrinde kalır.
- [x] **BK-54** (F5) Sınır hatalarına tür, önce dosya biçimleri; eksik üç kod tabloya.
  - [x] Eksik kodlar (ADR 9401 §14): değişiklik kümesinin `scope_mismatch` ve `model_scope_command` retleri kod
    tablosunda yoktu (ajan anlamlarını bulamıyordu); tabloya ve kümenin ret listesine girdi, komut onları sabitlerden
    alır. Önce kırmızı olan sınama `viewport_identity`'dedir. Planın saydığı üçüncüsü (`hatch_*`) hata değil, denetimin
    bulgu kodudur; masaüstü onları kendi ad tablosunda tutar.
  - [x] Hata sözcüğüne göre dallanan yerler (29 Kasım 2026, ölçüldü: sınama dışında altı yer). Dördü alanı ya da türü
    taşır oldu: blok kartı kimlik bölümünü “kimliği” sözcüğüne bakarak açıyordu (ret artık alanını söyler; sınaması
    yeni); duvar boyunun yolu “Boy ” ile başlayan iletiden seçiliyordu (`wall_shift::length_ok` ayrı denetim); veri
    karşılaştırmasının uyarı düzeyi sayım metninin başından okunuyordu (satır yok); GeoPackage karosunun GeoTIFF'e
    yazımı karo hatasını “karosu” sözcüğünden ayırıyordu (`Unwritten::{Tile, File}`). Sonuncusunda iki uç durum
    düzeldi: karoyu okuyamayan ama iletisinde “karosu” geçmeyen hata (“karolar okunamadı”, çözücünün kendi iletisi)
    `file_unwritable` (“GeoTIFF yazılamadı”) diye söyleniyordu, şimdi `tile_unreadable`; bunu kıran karo kurulamadı,
    sınaması yok. Ortak durumlar (`cad.walls.edit*`, `cad.rasters.gpkgread`) değişmeden geçer.
  - [x] İşlem aracının çıktısı GeoPackage'da nesne ya da öznitelik tablosu olmayan aynı adlı tabloya rastlayınca
    kendi kodunu verir: `table_not_replaceable` (iki kipte de; işlem aracı ve toplu iş). Masaüstü değiştirilebilir
    olanı artık iletideki `replaceTables` sözcüğünden değil koddan ayırır. Sınama `processing_sink.rs`
    (`a_table_of_another_kind_is_not_replaced`, önce `table_exists` döndüğü için kırmızıydı); ortak durumda kurulmaz,
    gerekçesi `capabilities/unreached.rs`'te. Katalog ve Python SDK'sı yeniden üretildi.
  - [x] Sınır hatalarına tür (önce dosya biçimleri): `kentos-formats`'ın 124 dışa açık işlevi hatayı metinle verir;
    çağıranlar onları tek koda (`import_unreadable`) çevirir. Tür, ancak yeni kodlarla (bozuk, desteklenmeyen,
    çok büyük) anlam kazanır.
    - [x] İlk adım (29 Kasım 2026, ADR 9401 §19): `kentos_formats::Fault` (yanlış biçim, desteklenmeyen, bozuk); GeoJSON,
      KML ve Shapefile okuyucuları ve üç içe aktarma komutu. Yeni kodlar `import_wrong_format`, `import_unsupported`.
      Dört durumun kodu değişti, üç durum eklendi; her türün örneği biçim crate'inde sınanır. Üretecin ortamı (QGIS
      4.2.3) bu Mac'te yok: `--check` izdüşümün son basamaklarında (10⁻⁹ m, tolerans 10⁻⁶ m) fark gösterir; saklı
      değerler korundu.
    - [x] PDF (29 Kasım 2026): okuyucu türü iletideki sözcükten çıkarıyordu (“şifreli”, “PDF değil”); şimdi
      `PdfFile::open` türü kaynağında verir. `file.import.pdf`: PDF değil `import_wrong_format`, şifreli
      `import_unsupported`, bozuk `import_unreadable`. Yeni örnek `katalogsuz.pdf`; iki durumun kodu değişti, bir
      durum eklendi.
    - [x] Eksik tablo (29 Kasım 2026): GeoPackage ve GML içe aktarması ve veri kaynakları eksik tabloyu iletinin
      metniyle karşılaştırarak buluyordu (üç tüketici); şimdi `TableFault::Missing`. İleti ve kod aynı.
    - [x] GeoParquet (29 Kasım 2026): açılış ve geometri kodlaması türü verir; `file.import.parquet` kodu türden alır.
      Bir durumun kodu değişti; `import_unsupported`'a ulaşan örnek yok (gerekçesi yazılı).
    - [x] Zip, ortak sıkıştırma açıcısı, FlatGeobuf, LandXML (29 Kasım 2026): `Fault` `kentos-codec`'e taşındı ve
      `TooLarge`'ı aldı (`import_too_large`); zip'in, açıcının, FlatGeobuf'un ve LandXML'in retleri türlü. Yeni durumlar:
      şifreli zip, zip bombası, bozuk Parquet altbilgisi, aks içe aktarmasında bozuk XML; Brotli `import_unsupported`.
      Raster komutları, çok boyutlu kaynaklar, GNSS, CSV ve CAD dosyaları gerekçesiyle kendi kodlarında kalır
      (ADR 9401 §19).

### Aşama 6 — `.kcad` şema zinciri

- [x] **BK-60** (B6) Araştırma, ADR, belirtim §3.6 ve §11 değişikliği. Yeni belge alanı adlı zorunlu uzantıyla, modül
  verisi modül sürümüyle gelir. Mevcut 2–257 dokunulmadan kalır; sabit sayısı bekçiye girer ve artamaz.
  - Yapıldı (29 Kasım 2026, [ADR 9404](../docs/adr/9404-kcad-schema-frozen.md)): araştırma (PNG'nin zorunlu parçaları,
    GeoPackage'ın `gpkg_extensions`'ı, Protobuf'un `reserved` alan numaraları); belirtimin §3.6.1'i (uzantının adı,
    yazma koşulu, okuyucu denetimi, örnekleri; tanımlı uzantılar tablosu, bugün boş), §4'ün 12. adımı ve §11'i;
    iki okuyucu tanınan uzantıların listesini tutar (Rust `kentos_kcad::header::EXTENSIONS`, Python
    `KNOWN_EXTENSIONS`, ikisi boş; ret yalnız tanınmayan adları söyler); bekçi `scripts/dev/kcad_frozen.py`
    (`make guard`) 257'den yeni şema sabitini reddeder (258 ile denendi); madde tarifinin dosya biçimi bölümü yeni
    yolu anlatır. `kentos-kcad` (292 + 7) ve bağımsız okuyucunun `--check`'i (1 896 dosya) değişmeden geçer.

### Aşama 7 — Harness, belgeler ve kalan inceleme

- [x] **BK-70** (G2) Kılavuz §0 alan başına dosyalara bölünür; `TODOS.md`'nin biten bölümleri arşive.
  - [x] TODOS.md'de tamamen biten bölüm yoktu; biten maddeler (alt maddelerinin hiçbiri açık olmayan `[x]`'ler, 280
    madde, 748 satır) bölüm başlıklarıyla `docs/arsiv/TODOS-biten.md`'ye taşındı; TODOS.md 4 899 → 4 150 satır.
    §1 (bugünkü durum) ve §2'nin (hedef mimari) `[x]`'leri iş değil kayıt olduğu için yerinde kaldı. Satır kaybı yok
    (sayımla denetlendi); yalnız arşivde kalan 138 madde kimliğine “TODOS.md <kimlik>” diye atıf yapan dosya yok.
  - [x] Kılavuz §0 (5 101 satır, 429 madde) alan başına altı dosyaya bölündü (`docs/kilavuz/00-karar-<alan>.md`:
    Genel 17, CBS 63, Harita 206, Mimari 140, Yol 2, Bulut 1 karar); `00-guncel-karar-ozeti.md` dizindir ve yeni
    kararın nereye yazılacağını söyler. Sınıflama maddenin başlığından (MAP etiketi Harita'ya, ADV/MB/BIM ve 06xx–07xx
    mimari ADR'leri Mimari'ye, 075x–076x formları CBS'ye…); maddeler yazıldıkları gibi ve sıralarıyla taşındı, satır
    kaybı yok. Dosyalar aynı klasörde: göreli bağlantılar bozulmadı. CLAUDE.md'nin harita satırı ve dilim kapatma
    skill'i yeni yeri söyler.
  - [x] Web'e ait bölümler kaldırıldı (sahibin sözü, 29 Kasım 2026): §0.2 “Web'e ertelenenler” (2 635 satır), §14.4
    (Web Python), baştaki web sınırı ve “Web'e ara” paragrafları; §5 “Masaüstü etkileşimi” oldu, maddeleri (araç
    oturumu, dinamik giriş, klavye) masaüstünün işi olarak kaldı. TODOS.md 4 150 → 1 488 satır; numaralar korunur.
    Kaldırılan bölüme işaret eden kod yorumları ve belge satırları temizlendi (karar kayıtları ve baseline'lar tarih).
    Öbür bölümlere dağılmış karma satırlar (§1'in durum tablosu, §2'nin mimarisi; 190 kadar) ayrı bir geçiştir.
- [x] **BK-71** (G3) Proje skill'leri ve ajan tanımları. Yazıldı: `.claude/skills/dilim-kapat`, `sunucu-db-sinamasi`,
  `kod-incelemesi`; `.claude/agents/inceleyici.md` (salt okunur, Fable değil). Kalan: yeni komut skill'i (BK-21 tarifi
  değiştirince), resim çekme skill'i. Kökteki iki inceleme kaydı (`claude-test.md`, `gis-finish.md`; hiçbir yerden
  anılmıyorlardı) `docs/devir/`'e taşındı (29 Kasım 2026); `todos-new.md` kodda ve ADR'lerde anıldığı için yerinde.
  - [x] Yeni komut ve resim çekme skill'leri (29 Kasım 2026): `.claude/skills/yeni-komut` (§9.2'nin sıralı listesi,
    ADR 9404'ün `.kcad` kuralıyla) ve `.claude/skills/resim-cek` (hangi sınama hangi resmi çeker, yalnız biri nasıl
    çekilir, resme nasıl bakılır).
- [x] **BK-72** Sunucu, bulut istemcisi, eklenti konağı ve imza için aynı inceleme (29 Kasım 2026).
  - **Ölçüm** (sınama kodu ayrı: `tests/`, `*_tests/`, `*_tests.rs`, `testing.rs`, dosya içi `#[cfg(test)]`): sunucu ve
    API 144 dosya, 44 988 satır (sınamalar 34 810); bulut istemcisi 24 dosya, 9 513; eklenti konağı 13 dosya, 4 670;
    imza 38 dosya, 8 133. 30 günde 51, 36, 31, 39 ve 6 commit.
  - **H1, doğruluk, düzeltildi (ADR 9401 §18):** `KENTOS_PUBLIC_URL` açılışta denetlenmiyordu; yanlış bir değerle
    sunucu açılıyor, ilk başarısız girişte `apps/api/src/http/auth.rs:301`'in `expect`'i çöküyordu.
  - **H2, yapı:** eşzamansız işlevde engelleyen dosya işi: `crates/native/cloud/src/range.rs:250` (indirilen dosya
    parça parça eşzamanlı yazılır), `crates/server/application/src/backup.rs:265–275, 554–584` (yedek işi; istek yolunda
    değil). Öneri: `tokio::fs` ya da `spawn_blocking`. Önem düşük: parça başına yazım kısa, çalışma alanının tokio'sunda
    `fs` özelliği yok (açmak bütün crate'lere dokunur); ölçülmeden değiştirilmedi.
  - **H3, ölçüm düzeltmesi:** sunucunun üretim kodunda 25 `expect` (+5 örnek programda) var, hepsi değişmez koşul (kendi
    türünü JSON'a yazmak, `uuid` sütunu, yayımlı formu seçen süzgeç `form_guard.rs:447`). Bulut, eklenti konağı ve imzada
    sıfır. İlk sayım (186) `*_tests/` klasörlerini ve `testing.rs`'i sayıyordu.
  - **H4, bulgu değil:** `format!` ile kurulan 24 SQL'in okunanları (`changes.rs:154, 273`, `blocks.rs:131`,
    `listing.rs:401`, `extension_catalog/grants.rs:218`) yalnız sabit sütun ve süzgeç metni birleştirir, değerler `$n`
    ile bağlanır. `oidc.rs:219`'daki kilit tokio'nun kilidi ve ifadenin sonunda bırakılır.
  - **H5, boy:** `changes.rs:721 commit_in` 782 satır; `openapi/catalog.rs:264 ops` 548 (bir tablo); `cli.rs:106 run`
    365; `jobs.rs:1274 external` 345; `cad.rs:193 validate` 339; bulutta `sync/draft.rs:465 restore` 213; eklenti
    konağında `registry.rs:1252 install_checked` 236; imzada `delivery.rs:85 verify_delivery` 174.
  - **H6, hata türü:** `Result<_, String>` sunucuda 94, bulutta 26, eklenti konağında 3, imzada 0 (imza tipli hatalar
    kullanır); BK-54'ün kapsamı.
  - **H7, güvenlik okuması:** imza PIN'i günlüğe düşürmez (`imza/api/src/signing.rs:12–22`: `SignRun`'ın `Debug`'ı elle;
    `imza/pkcs11/src/lib.rs:190` yalnız yuvayı ve hatayı yazar); API'nin CLI'sındaki parola satırları geliştirme
    hesabının yerini söyler, parolayı değil.
  - **Okunmayan:** işleyicilerin çoğunun gövdesi, bulut eşitlemesinin birleştirme mantığı (`sync/blocks.rs`,
    `sync/remote.rs`), eklenti kataloğunun PostgreSQL deposu, imzanın PDF yapısı; bunlar bir sonraki incelemenin.

### Aşama 8 — Web ve WASM'ın kaldırılması; sayısal temel

Karar ve ölçüm: [ADR 9402](../docs/adr/9402-web-and-wasm-removed.md). Sıra bağımlılığa göredir: önce web'den bir şey
alan her yer kendi kopyasına ya da yeni yerine bağlanır, klasör en son silinir. Her madde bir commit; her birinin
sonunda derleme, ilgili sınamalar, portalın tür denetimi ve `make guard`.

- [x] **BK-80 — Portal kendi ayakları üstünde** (`5db25349f`). Üç TypeScript dosyası, üç stil dosyası ve yazı
  tipleri (13 aile) portalın kendi dosyaları oldu (`src/lib`, `src/styles`, `src/assets/fonts`). Yazı tipi
  üreteçleri kaynağı portaldan okuyor. Kanıt: portalın paketi taşımadan önceki ve sonraki derlemede aynı (özet adlı
  dosyalar değişmedi); `ui_fonts`, `drawing_fonts` `--check` yeşil; `sheet_metrics` yalnız kaynak notunda değişti.
- [x] **BK-81 — Masaüstünün web'den aldıkları** (`726f832d9`). Sihirbazın iki resmi modülünün yanında
  (`wizard/art/`). `tokens.css`'i okuyan iki sınama ve `favicon.svg` portalınkini okuyor. Etiket öntanımlıları
  `fixtures/labels/v1/defaults.json`'da, işlem araçlarının iki alanı `fixtures/processing/v1/tool-words.json`'da
  donduruldu: üretecin bir koşuda sorduğu 20 kapsam ve 4 etiket koşunun kendisinden kaydedildi; `--check` aynı
  90 + 25 durumu veriyor.
- [x] **BK-82 — Komut kataloğu `catalog/v1/commands.json`** (`095040391`). Ayar şemasının iki dosyası da orada
  (`settings-schema.json`, `settings-file.schema.json`). İçerikleri değişmedi. Yazan sınamalar ve yedi okuyan yeni
  yere bağlandı; SDK'nın 166 dosyası yalnız başlık satırında, manifest yalnız katalog alanında değişti.
  `docs/gis/coverage.*` bu işten önce de eskiydi (yeni komutlar); dokunulmadı.
- [x] **BK-83 — TypeScript yalnız Bulut için.** `ts-rs` çıktısı `apps/portal/src/api/generated`'a yazılır: portalın
  adını andığı 110 tür ve onların içe aldıkları, 343 dosya (önce 3 903). Kullanılmayan `ts` öznitelikleri aynı
  dilimde silindi: 15 668 satır, 420 dosya. `kentos-commands` ve `kentos-sheet`'in `ts` özelliği ve `ts-rs`
  bağımlılığı kalktı; `kentos-contracts`'ta `derive(TS)` 365 türde kaldı (343'ü dosya üretir, 22'si başka türün
  içine açılır), `ts(export)` yalnız 110 kökte. Kanıt: sıyırmadan önce ve sonra üretilen 343 dosya bayt bayt aynı;
  üretilen küme tam olarak kapanış; portalın tür denetimi, sınamaları ve paketi değişmedi. Portalın kullandığı altı
  tür web'in klasöründe eskimişti (`Entity`, `BeamEntity`…); şimdi günceller.
- [x] **BK-84 — WASM.** Dokuz bağlayıcı crate (`crates/wasm`), `wasm-bindgen`, `wasm` ve `wasm-dev` profilleri,
  `scripts/wasm` silindi. Ortak crate'lerdeki 13 `cfg(target_arch = "wasm32")` satırı kalktı (5 dosya): iş parçacıklı
  yol tek yol. Bağımlılık bekçisi ortak kitaplıkları yalnız ana makine hedefinde denetler (85 crate × 108 hedef →
  76 × 76); tarayıcı bağımlılıklarının yasağı duruyor. Kanıt: çalışma alanının tamamı bütün hedefleriyle derlendi;
  dokunulan crate'lerin sınamaları yeşil.
- [x] **BK-85 — `apps/web` silindi.** Kalan 5 472 izlenen dosya ve klasördeki derleme çıktıları (151 MB). Portalın
  ekran resmi betiklerinin kullandığı tarayıcı sürücüsü (`cdp.mjs`) portala taşındı. Yalnız web'e hizmet eden dört
  betik silindi: `scripts/ui/arrow_icons.py`, `hatch_icons.py` (web'in TypeScript dosyalarına yazıyordu),
  `scripts/wgsl/browser-check.mjs` (ortak WGSL'yi tarayıcıda derliyordu), `scripts/usage/compare.py` (iki platformun
  resimlerini yan yana koyuyordu). pnpm çalışma alanında tek paket portal; kilit dosyasından yalnız web'in bölümü
  çıktı. Yeni bekçi `scripts/dev/removed_paths.py` (`make guard`): iki klasör geri gelemez; kaynakta onları anan
  satırların sayısı (`apps/web` 484, `wasm` 319) yalnız azalır. Kanıt: çalışma alanı bütün hedefleriyle derlendi;
  masaüstü çekirdeğinin ve dört modül paketinin bütün sınamaları koşuldu (çekirdekte bu daldan önce kırmızı olan iki
  sınama dışında yeşil); portalın tür denetimi, sınamaları ve paketi değişmedi; SDK ve manifest denetimleri yeşil.
- [x] **BK-86 — Konaklardan `web` çıktı.** Komut kataloğu (`f6809f193`): `CommandHost`'tan `Web` çıktı; 24 komutun
  konağı yalnız `desktop`; katalogda tam 24 satır değişti, SDK ve manifest aynı çıktı. Ayar şeması: 68 ayar artık
  yalnız `desktop`; yalnız web'in kullandığı `graphics.backend` emekli anahtar (eski dosyada sessizce düşer, ADR 0155
  kuralı); masaüstünün içe almasındaki “web'e özgü değer” iletisi kalktı. Ortak durumlarda o anahtarı örnek alan
  sekiz durum `graphics.scene3dQuality`'ye taşındı, emekli anahtarın durumu eklendi. Sunucunun tarayıcı istemcisi
  (`x-kentos-client: web`, `Client::Web`) kalır: o portaldır.
- [x] **BK-87 — Kurallar ve belgeler.** Yapılan: CLAUDE.md bugünkü durumu söylüyor (kaldırma, kataloğun yeri,
  TypeScript kuralı, bekçi; `native/WASM` koşulu çıktı); kılavuz §4 tarih olarak işaretlendi (koddaki 14 “§4.N”
  atfının gösterdiği davranış kuralları masaüstünde geçerli); envanter belgesi dondurulmuş olduğunu söylüyor;
  `Makefile` ve `Cargo.toml` yorumları düzeltildi.
  - Kalan: kaynakta `apps/web` anan 484 ve `wasm` anan 319 satır (çoğu yorum: “the web's is `apps/web/src/…`”,
    “native and WASM”). Bekçi (`scripts/dev/removed_paths.py`) sayıyı tutar, yalnız azalır; dokunulan dosyada
    temizlenir.
  - Yapılan (29 Kasım 2026): madde tarifi (`docs/MADDE-TARIFI.md`) ve ortak durumların belgesi
    (`fixtures/commands/README.md`) web adımlarından arındı: “web dururken atlanır” notları, WASM ve TS sarmalayıcı
    adımları, iki sütunlu arayüz tablosu ve `pnpm typecheck`/`inventory` satırları gitti; tarifin arayüz tablosu
    bugünkü yerleri söylüyor (komut satırı, pencere listesi, kanca listesi, katmanın `mod.rs`'i), saflık kuralı
    `kentos-num`'u.
  - Kalan: `TODOS.md`, `DESIGN.md` ve kılavuzun öbür bölümlerindeki web sözleri (BK-70 ile birlikte).
  - Yapılan (30 Kasım 2026): kaynakta `apps/web` anan satır 484 → 0, `wasm` anan 319 → 2 (eklentinin yürütülebilir
    uzantı listesindeki `"wasm"` ve `deps.mjs`'in tarayıcı listesi: ikisi de bugünkü kural). Yorumlardaki “the web's
    `X`” parantezleri, “(docs/adr/N; the web's …)” ekleri ve “the web's tool is `apps/web/…`” cümleleri gitti
    (yaklaşık 1 050 dosya); bekçi üçüncü bir sayı tutar: “the web” ve “web's” anan satır 3 376 → 1 898, yalnız azalır
    (“the web portal” sayılmaz: o portaldır). Dokunulan dosyalarda başka uygulama adı anan 101 yorum satırı da
    temizlendi (biçim ve protokol adları kalır: NCZ, NCN, XLSX, ArcGIS REST, DXF'in MIRRTEXT'i). `rust-toolchain.toml`
    wasm32 hedefini, `scripts/setup/ubuntu.sh` wasm-bindgen'i ve `pnpm wasm`'ı, `scripts/perf/rebuild-times.sh` WASM
    kipini bıraktı. Kılavuzun §1, §2, §9, §12, §21 ve §22'si ve DESIGN.md'nin dosya yolları bugünkü yerleri söylüyor
    (jetonlar ve yazı tipleri portalda ve `paket/fonts/`'ta). Çalışma alanı bütün hedefleriyle derlendi; contracts,
    formats, processing, interaction ve geometry-core sınamaları yeşil.
  - Yapılan (30 Kasım 2026, ikinci dilim): `TODOS.md`'nin “mevcut durum” tablosu, hedef mimari şeması, depo düzeni ve
    sınır tablosu bugünkü yerleri söylüyor; web'e bağlı açık maddeler kapandı (`ARCH-03`, `NUM-05`, `UX-13`,
    `REN-03`, `FILE-25`, `CITY-06`, `TEST-02`: “madde kalktı”, ADR 9402) ya da masaüstü, sunucu ve portal diye yeniden
    yazıldı (`DOM-02`, `SYNC-01`, `PG-03`, `JOB-01`, `JOB-03`, `TEST-11`, `OPS-12`…); kabul satırları web'i
    istemiyor, Python'un tarayıcı (Pyodide) satırı gitti. Tarihli notlar (“26 Eylül, kısmen: web'de …”) geçmiştir,
    kaldı. DESIGN.md'nin “iki platform” sözleri ve ayar penceresinin kapsam notu (“Bu bilgisayarda saklanır”)
    bugünkü hâliyle. Kılavuzun §0 karar özeti, §4 ve §10 geçmiştir; dokunulmadı. Kalan tek iş: kaynaktaki “the web”
    yorumları (1 898 satır), bekçinin sayısıyla dokunulan dosyada temizlenir.
- Aşamanın sonunda bir kez koşulan geniş doğrulama: çalışma alanı bütün hedefleriyle derlendi; masaüstü çekirdeği
  (2 616 sınama), dört modül paketi, birleşik program, başsız konak ve MCP (313 sınama) sınamaları yeşil; portalın
  tür denetimi, 9 sınaması ve paketi taşımadan önceki hâliyle aynı. Koşulmayan: sunucunun veritabanı sınamaları,
  Python'ın tam takımı, eklenti sınamaları.
- Kılavuzun güncel karar özetine (§0) iki giriş yazıldı: ADR 9401'in düzeltmelerinden çıkan kurallar ve ADR 9402.
- Aşama 1'in sonunda kalan iki eski kırmızı sınama kapandı (ADR 9401 §11): `module_features` (27 Kasım'da `gis/`
  altına özelliksiz eklenen `lineage` çekirdeğe taşındı) ve `ifc_revisions` (BCF'nin kamerası platformun `tan`'ını
  kullanıyordu; IFC crate'indeki beş platform çağrısı `libm`'e bağlandı, crate'e clippy.toml eklendi; saklanan dosya
  değişmeden yeşile döndü).
- [x] **BK-88 — Sayısal temel** ([ADR 9403](../docs/adr/9403-numeric-base.md)). Bitti (30 Kasım 2026): alt maddelerin hepsi
  yapıldı; bekçinin saydığı kalıntı (masaüstü çiziminin float32 ekran hesabı, `hypot_n`, `js_number` okuyucuları)
  yalnız azalır, “bu işten bağımsız” diye yazılan üç açık kendi yerinde izlenir. `jsmath` 696 dosyada kullanılıyor
  (`js_max` 882, `js_hypot` 702, `js_min` 494, `js_round` 159 çağrı; `libm`'den 15 işlev). Sıra: araştırma (doğru
  yuvarlanan temel işlevler, hatasız dönüşümler, kesin yüklemler, aralık aritmetiği; kaynakları ADR'de), karar,
  bağımsız yüksek hassasiyetli başvuru, işlev ailesi başına geçiş. Beklenen değerler başvurudan yeniden üretilir,
  koddan değil. JavaScript'in metin davranışını taşıyan yardımcılar (`js_trim`, `js_number`, `parse_number`) aynı işte
  adlandırılır ve kuralları yazılır.
  - [x] Araştırma ve ölçüm: `libm` sonuçlarının %3–18'i en yakın sayı değil (1 ulp); `pxfm` 13 işlevde 297 812 girdinin
    hepsinde doğru; `hypot`'u hiçbir kitaplık doğru yuvarlamıyor; bugünkü `js_hypot` uzunlukların %35'inde en yakın
    sayıyı vermiyor (ADR 9403 “Ölçüm”).
  - [x] `kentos-num` crate'i (`crates/shared/num`, bağımlılıksız, her crate'in altında) ve doğru yuvarlanan `hypot`;
    bağımsız başvuru `fixtures/numeric/v1/hypot.json` (5 729 durum, üreteci `scripts/fixtures/numeric_hypot.py`).
  - [x] `js_hypot` → `kentos_num::hypot`: bağımsız başvuruya karşı 22 682 ortak durumdan ikisi oynadı ve kaynağında
    düzeltildi (raster oturt'un öntanımlı pikseli, ADR 9403 §7); saklanan beş çıktı farkı okunarak yazıldı (araç
    `scripts/fixtures/ulp_diff.py`, ADR 9403 §6).
  - [x] Platformun `hypot`'una giden 586 çağrı ve `libm::hypot` sayısal temele (20 crate); bekçi
    `scripts/dev/platform_math.py` platformun matematik yöntemlerini ve `js_` yardımcılarını sayar, sayı yalnız azalır.
    Bu sırada bulunan: eşit uzunluktaki kaçış yollarının seçimi son basamağa bağlıydı (düzeltildi, ADR 9403 §7).
  - [x] Ad: `js_hypot` → `hypot` (890 kullanım, 233 dosya; mekanik, davranış aynı).
  - Açık, bu işten bağımsız (ADR 9403 §6): DWG codec'inin bir sınaması, Python kanalının tam koşusunda
    `cad.arch.performance` ve `cad.arch.ifc` durumları, `fixtures/raster/v1/georef.json` üretecinin ortam farkı.
  - [x] Davranışı değişmeyen adlar: `js_min`/`js_max` → `minimum`/`maximum` (IEEE 754-2019), `js_min_all`/`js_max_all`
    → `minimum_of`/`maximum_of`, `js_sign` → `sign` (tanımları `kentos-num`'da), `js_floor` → `f64::floor`
    (1 969 kullanım, 279 dosya).
  - [x] `jsmath` silindi: 446 dosya adları doğrudan `kentos_num`'dan alıyor (`log` → `ln`; π ve 2π de oradan).
  - [x] Taşımadan kalan beş yardımcı `kentos_num::port`'ta bekliyor (`js_cmp`, `truthy`/`or`, `stable_sort`,
    `js_hypot_n`; bekçide sayılıyor): her biri kendi kuralıyla ya da açık koşulla değişecek (tek tek karar).
  - [x] `truthy`/`or` kuralının adını aldı (29 Kasım 2026): `kentos_num::given` (“ne 0, ne −0, ne NaN”) ve `given_or`;
    24 dosyada 48 çağrı, davranış aynı. Aynı adı taşıyan başka işlevler (ifade dilinin ve SVG çekirdeğinin JSON
    doğruluğu) onların değildir, dokunulmadı. Bekçinin `js_` sayısı 1 318 → 1 265 (taban yazıldı). Kalan üçü
    (`js_cmp`, `stable_sort`, `js_hypot_n`) davranış kararı ister: `js_cmp` NaN'ı her şeye eşit sayar, bu bir tam
    sıralama değildir; Rust'ın `sort_by`'ı böyle bir karşılaştırıcıyla paniğe gidebilir, `total_cmp` ise −0 ile +0'ı
    ve NaN'ı ayırır.
  - [x] Kalan üçü de kuralının adını aldı, davranış aynı (29 Kasım 2026): `cmp_nan_equal`, `sort_stable` (Rust'ın
    sıralaması tam sıralama olmayan karşılaştırıcıda paniğe gidebildiği için kendi kararlı birleştirme sıralaması),
    `hypot_n`; 73 ad. Bekçi yeni adları da sayar, sayı yalnız azalır; CLAUDE.md §14'ün satırı yeni adlarla. NaN'ın ve
    −0'ın sıradaki yeri bir gün `total_cmp`'ye geçerse o ayrı bir davranış kararıdır.
  - [x] Sıralama `total_cmp` (sahibin kararı, 29 Kasım 2026 gece; ADR 9403 §8): 49 karşılaştırma tam sıralamaya,
    kararlı sıralamalar Rust'ın `sort_by`'ına geçti; `cmp_nan_equal` ve `sort_stable` silindi. Fark yalnız NaN ve −0
    taşıyan girdide; bütün sınamalar ve ortak durumlar değişmeden geçti. Bekçinin taşıma sayısı 364 → 248.
  - [x] Yuvarlama: `js_round` kuralının adıyla tek tanım oldu (`kentos_num::round_half_up`: yarım +∞'a, kafesin
    kuralı; 201 kullanım, davranış aynı; `style`'daki ikinci kopya kalktı). Değer kuralı `kentos_num::round_half_away`
    (30 Kasım 2026, ADR 9403 §6): 34 değer yeri dört commit'te geçti, her biri elle hesaplanmış ya da üreteçten gelen
    durumla, eski kuralla kırmızı: ifade dilinin `yuvarla`'sı (on iki basamakta itmenin oynatamadığı tam yarım; on
    durum), stilin etiket ve lejant sayıları (kayıttaki tek eksi yarım “-0.12 – 0.13” → “-0.13 – 0.13”) ve stil
    pencerelerinin alanları, çekirdeğin yazdığı kot, eğim, çap, kiriş ve ayak-inç değerleri ile tanımanın nanometre
    temizliği, SVG çekirdeğinin yazdığı sayılar. Bulut hücresinin ve yerleşimin `(x + 0,5).floor()` kopyaları kalktı.
    Kalan 97 `round_half_up` kafestir (ızgara, piksel, indeks, anahtar, adet, tohum).
  - [x] Tek boşluk kümesi (29 Kasım 2026): `kentos_num::text::{is_white, trim_white}` (ECMAScript'in WhiteSpace ve
    LineTerminator'ı: Unicode boşlukları, NEL yok, BOM var; açık yazılı, standart kitaplığın Unicode sürümüyle
    oynamaz). Dört `js_trim` ve dört boşluk yüklemi (işlem araçları, sözleşmelerin alan okuyucusu, grafik verisi,
    nokta girdisi, istatistik) kalktı; 237 dosyada ad `trim_white`/`is_white`. Sınama bütün Unicode karakterlerini
    Rust'ın `is_whitespace`'iyle karşılaştırır. Bekçinin `js_` sayısı 1 265 → 489.
  - [x] Sayının kısa yazımı (29 Kasım 2026): yedi `js_number` kopyası “JavaScript gibi” diyordu ama üç ayrı kural
    yazıyordu; hücre düzenleyicilerinin okuyucusu üs okumadığı için doğru olan üssüz yazımdı. Tek kural
    `kentos_num::text::shortest` (en kısa geri okunan basamaklar, üssüz, sıfırda işaretsiz); 40 dosya onu kullanır.
    Düzelen: yeni projenin yazımı 1e19'un üstündeki tamsayıyı `as i64` ile 9223372036854775807 yazıyordu; uzatma
    aracının şablonu `-0` yazıyordu. Gerçek `String(n)` (üslü) işlem araçlarında `kentos_expression::js` ile kalır;
    stil kitaplığının ve SVG çekirdeğinin `js_number`'ı okuyucudur, ayrı. Bekçinin `js_` sayısı 489 → 364.
  - [x] Düz ondalık okuyucu (29 Kasım 2026): `kentos_num::text::plain_decimal` (rakamlar, en çok bir nokta ya da
    virgül, rakamlar; işaret, üs, gruplama yok). Birebir aynı iki kopya (parsel denetiminin kayıtlı alanı, stil
    şablonunun alanları) ona bağlandı.
  - Sayı okuyucuları tek okuyucuya indirilmedi, gerekçesiyle: her biri belgelenmiş ayrı bir dilbilgisidir (nokta
    girdisi işaretli ve üssüz, toplam ve birim alır; pencere alanı üs okur ve sonsuzu reddeder; işlem aracının
    numaralandırması kendi biçimini okur). Birleştirmek her alanın kabul ettiğini değiştirir; her biri kendi adıyla
    ve sınamasıyla kalır.
  - [x] Aşkın işlevler (sahibin kararı 28 Kasım 2026: `pxfm`): `kentos-num` 21 işlevi doğru yuvarlanmış verir;
    `pow` ve `atan2`'nin özel değerleri ve tam orta noktaya düşen kuvvetler temelin kendi kodudur (kitaplık
    standarttan sapıyordu); başvuru `fixtures/numeric/v1/elementary.json` (8 176 durum, bit bit). `jsmath`'in dışa
    aktardıkları ve doğrudan `libm` çağrıları temele bağlandı; saklanan beş çıktı farkı okunarak yazıldı.
  - [x] Platformun yöntemleriyle yapılan 1 190 çağrı (`x.sin()`, `x.atan2(y)`, `powi`…) sayısal temele (33 crate);
    kalanlar masaüstü çiziminin float32 ekran hesabı ve sınırı aşan üç dosyadaki altı çağrı (bekçide; BK-40 ile).
    Hiçbir ortak durum ya da saklı çıktı oynamadı.
  - [x] Platform kitaplığı yasağı bütün hesap crate'lerinde bekçiyle tutuluyor (`scripts/dev/platform_math.py`);
    `jsmath` silindi.

## Doğrulama

- Her dilim: `make guard` yeşil; dokunulan crate'in hedefli sınaması (`scripts/dev/svc.sh heavy cargo test -p <crate>
  <süzgeç>`; masaüstünde `RUST_MIN_STACK=67108864`, tek süzgeç); masaüstü dilimlerinde ayrıca `module_tests`,
  `ribbon_tests`, `history::text`, katalog ve ayar süzgeçleri.
- Tek kaynak dilimleri: üretilen dosyalar (`catalog/v1/*`, `commandCatalog.json`, SDK) `git diff` ile farksız.
- Kabuk dilimleri: bir `screens` sınaması koşulur, resme bakılır.
- Sayılar her aşamanın sonunda yeniden ölçülür: biçimsiz dosya 3 010 → 0; sınırı aşan dosya 88 → 0; 800 satırı aşan
  işlev 25 → 0; MCP sınama ikilisi 166 → 1; bir komutun elle yazıldığı yer 11–15 → 3; bir pencerenin dokunduğu merkezî
  dosya 7 → 0; `App` 236 alan, `Message` 187 kol, `Dialog` 88 kol.

## Bekleyen notlar (dokunuldukça)

Geometri planının ([plan/geometri.md](geometri.md)) dilimlerinde görülen metin, sınama ve temizlik açıkları (7 Aralık
2026). Sahibin kararı: “not alalım işimiz değdikçe yapalım”. Bunlar madde değil nottur: **Tetik**'teki işe dokunulunca
o işin içinde yapılır (bir not bir commit, main'de, ardından push). Yalnız “Beklemez” başlığındaki üçü öbür işlerden
önce yapılır. Z ve M notları ile yapılmayacaklar plan/geometri.md'nin aynı adlı bölümündedir. Satır numaraları
`65dd30630`'ındır.

Sahibin ikinci kararı (7 Aralık 2026, “Beklemez”ler bitince): kalan notların hepsi sırayla yapılır; sıra
plan/geometri.md'nin aynı adlı bölümündedir (kusurlar, kural ihlalleri, öbürleri).

### Beklemez (sahibin kararı: öbür işlerden önce)

- [x] **BK-91 — Sunucuda noktanın sembol bilgisi kayboluyor** (veri kaybı; main'de kırmızı sınama).
  - Bugün: bulut veritabanı projesinde geometrisi kaynak olan nokta (`source_kind = 'geom'`) kaydedilince
    `symbolPlace`'ini (`54cdfb663`, G30-38; ADR 9377) ve `symbolOf`'unu (`1e7c6c608`, G30-41; ADR 9378) yitirir.
    `crates/server/application/src/cad.rs:54` `LOOK_KEYS`'te `symbolPlace` yok; `geometry_is_source` (`:552`)
    `symbolOf`'a bakmaz. Alanlar: `crates/shared/contracts/src/core/look.rs:105` ve `:111`. Kırmızı sınama:
    `cargo test -p kentos-application --test all carriage::every_sample_object_crosses_the_stored_feature_and_back`
    (`fixtures/kcad/v2/symbol-places.json` ve `symbol-of.json`'un dört noktası).
  - Karar: ikisi de nesnenin `look` sütununa yazılır (`LOOK_KEYS`); nokta geometriden kaynaklı kalır, şema değişmez.
  - Kabul: sınama gerçek PostGIS'te yeşil (`sunucu-db-sinamasi` becerisi). Önceden kaydedilmiş satırlarda yitmiş bilgi
    geri gelmez; bu ADR'ye yazılır.
  - Yapıldı (7 Aralık 2026): ikisi `LOOK_KEYS`'te; sunucu ikisini ve taramanın arka planını dosyanın kurallarıyla
    denetler. `kentos-application` gerçek PostGIS'te yeşil. Ayrıntı ADR 9400 “Yapılanlar”, ADR 9377, 9378 ve 9382.
- [x] **BK-92 — Köşe noktalarını numarala'nın sınamaları 12 bekler** (main'de kırmızı).
  - Bugün: araç 6 noktayla 6 bağlı ad yazısı yazar (`ba4570c88`; ADR 9314: nokta adı noktaya bağlı yazıdır).
    `apps/api/tests/job_run.rs:117` `(delta.added, delta.changed, delta.removed) == (6, 0, 0)`,
    `apps/api/tests/job_run_db.rs:292` `(6, 0, 0)` ve `objects + 6` bekler.
  - Karar: 12 doğrudur; iki sınama güncellenir.
  - Kabul: `kentos-api --test job_run` ve `--test job_run_db` yeşil (ikincisi gerçek PostGIS'te).
  - Yapıldı (7 Aralık 2026): iki sınama 12 nesne bekler (`objects + 12`); aracın davranışı değişmedi. İkisi yeşil,
    `job_run_db` gerçek PostGIS'te.
- [x] **BK-100 — Python sınama bağımlılıkları.**
  - Bugün: `scripts/python/test.sh:13` ortamı `maturin develop --extras test` ile, `python/pyproject.toml:22`'nin
    `test` ekleriyle kurar; orada yalnız `ezdxf` var. `mpmath` ve `pypdf` olmadığından `test_approx_arc` ve
    `test_atlas_update_pdf`'in iki sınaması hata verir. Betik bu hatada durduğu için `kentos-python`'ın clippy'si de
    koşmaz.
  - Karar: ikisi sürümüyle `test` eklerine girer. Yalnız sınamanın bağımlılığıdır, çalışma zamanına girmez; lisansları
    (ikisi de BSD) ve gerekçe ADR 9400'e yazılır.
  - Kabul: temiz bir `.run/py` ile `scripts/python/test.sh` bu üç hatayı vermez. GDAL'ı Parquet sürücüsüz makinede
    `test_geoparquet` ve `test_package_exchange`'in Parquet okuması yine hata verir; o ortamın işidir, bu notun değil.
  - Yapıldı (7 Aralık 2026): `mpmath==1.4.1`, `pypdf==7.1.1`. Temiz `.run/py` ile 903 sınama; üç hata gitti, kalan iki
    hata bu makinenin GDAL'ında Parquet sürücüsü olmamasından. Betiğin durduğu clippy adımı elle koştu, yeşil.

### Dokunulunca

- [x] **BK-93 — PostGIS sürücüsü, sınama panik edince süreci çökertir.**
  - Bugün: bir sınama panik edince `kentos-data-postgis`'in kaynağı Tokio bağlamı dışında düşürülür (“requires a Tokio
    context”, “panic in a destructor during cleanup”). Bütün sınama ikilisi SIGABRT ile kapanır, öbür sınamaların
    sonucu görünmez.
  - Karar: kaynağın düşürülmesi Tokio bağlamı istemez ya da bağlamı kendisi tutar; panik yalnız o sınamayı düşürür.
  - Tetik: PostGIS sürücüsü ya da sınamaları.
  - Kabul: kaynak açıkken bilerek panik eden bir sınama ikiliyi kapatmaz, öbürleri sonuç verir.
  - Yapıldı (7 Aralık 2026): açık işlem sürücünün çalışma ortamında düşürülür; bilerek panik eden sınama düzeltmeden
    önce ikiliyi SIGABRT ile kapatıyordu, şimdi yalnız kendisi düşer. Ayrıntı ADR 9400.
- [x] **BK-94 — WKB okuyucusu fazla baytı reddetmez.**
  - Bugün: `kentos_data::geom::read_wkb` (`crates/native/data/src/geom.rs:439`) geometrinin sonundaki fazla baytı
    reddetmez; çekirdeğin eski EWKB okuyucusu reddediyordu (GM-31'de kalktı). Sunucu baytları PostGIS'ten okuduğu için
    orada etkisi yok; GeoPackage okuyucusu için bakılmalı.
  - Karar: fazla bayt nedeniyle reddedilir.
  - Tetik: WKB okuyucusu ya da GeoPackage okuması.
  - Kabul: fazla baytlı blob'un sınaması; GeoPackage'ın ortak durumları değişmez.
  - Yapıldı (7 Aralık 2026): `read_wkb` ve `read_blob` geometriden sonraki baytı nedeniyle reddeder; sınaması
    düzeltmeden önce kırmızıydı, GeoPackage'ın ve bütün komutların ortak durumları değişmedi. Ayrıntı ADR 9400.
- [x] **BK-95 — PROJ'la karşılaştırmalar** (CLAUDE.md'nin başka uygulama kuralı).
  - Bugün: `cad.crs.transform`'un `vertical_unsupported` iletisi “PROJ'un yaptığı gibi kotları olduğu gibi bırakan
    “kaba” bir yol kullanılmaz” der (`crates/native/application/src/core/crs_transform.rs:270`). Aynı metin
    `fixtures/commands/v1/cad.crs.transform*.json` ve `road.terrains.cloud.json`'da, üreteçleri
    `scripts/fixtures/crs_vertical_cases.py:581`, `geoid_cases.py:487`, `road_cloud_terrain_cases.py:586`. Proje
    ayarları › Kotlar ve epok “Motorun PROJ'a göre en büyük farkı; doğruluk değil.” der
    (`apps/desktop/src/shell/project/heights.rs:342`).
  - Karar: biçim adı kalır (“PROJ dizesi”, “PROJ olarak kopyala”, “PROJ pipeline'ı”, “WKT ya da PROJ'dan al”). İki
    karşılaştırma PROJ'u anmadan yeniden yazılır; ortak durumlar üreteçlerden yeniden üretilir.
  - Tetik: bu dosyalardan birine dokunulunca (CLAUDE.md: dokunulan dosyada temizlenir).
  - Kabul: ortak durumlar üreteçle aynı; `other_names` bekçisi yeşil.
  - Yapıldı (7 Aralık 2026). İleti, bütçe satırı ve katalog özetinin üç karşılaştırması PROJ'u anmadan yazıldı;
    üreteçler yeni metni yazar. Fixture'larda yalnız metin satırları değişti; sayılar bu makinenin PROJ'uyla yeniden
    üretilmedi. Ayrıntı ADR 9400.
- [x] **BK-96 — “Excel” yerine “XLSX”** (BK-18'in açığı; sahibin 7 Aralık 2026 kararı).
  - Bugün: “Excel” 18 dosyada, 35 kadar arayüz metninde biçim adı olarak durur. Örnekler:
    `crates/shared/formats/src/table_file/mod.rs:90` (“Eski Excel biçimi (.xls) okunmuyor. Dosyayı Excel'de XLSX ya da
    CSV olarak kaydedip seçin.”), `crates/shared/formats/src/coords.rs:33` (`NOT_TEXT`), `catalog/v1/desktop.json`'un
    açıklamaları, işlem araçları (`crates/native/processing/src/builtin/` `join_by_field.rs`, `transfer.rs`,
    `convert/`, `lrs/mod.rs`, `address/geocode.rs`), `apps/desktop-arch/src/quantities/mod.rs`, `schedule_window.rs`,
    `apps/desktop/src/cad/table_write.rs`, `cad/tables/insert.rs`, `gis/features/mod.rs`,
    `crates/shared/commands/src/catalog/files.rs`, `crates/shared/extensions/src/python_names.rs`,
    `crates/native/python-env/paketler.json`, `crates/shared/formats/src/workbook/mod.rs`. Bekçinin
    (`apps/desktop/src/tests/other_names_tests.rs`) ad listesinde Excel yok.
  - Karar: arayüz metinlerinde “XLSX”, eski biçim için “XLS”. `EXCELNOKTA` takma adı kalır (`catalog/v1/desktop.json`);
    bekçi “Excel”i arar, takma adı izinli sayar. ADR 0223'ün alıntısı ve todos-new.md F4 buna göre düzelir.
  - Tetik: bekçi bütün yerler değişmeden yeşil olmaz; bu yüzden tek seferde, ilk metin işinde yapılır.
  - Kabul: `other_names` bekçisi Excel'le yeşil; katalog yeniden üretilir (`make catalog`).
  - Yapıldı (7 Aralık 2026). Arayüz metinleri “XLSX” ve “XLS” der; bekçi “Excel”i arar. Takma ad ve küçük harfli
    arama sözcükleri kaldı. Ayrıntı ADR 9400.
- [x] **BK-97 — Kararsız üç arayüz sınaması.**
  - Bugün: masaüstünün tam takımı (`cargo test -p kentos-desktop --lib`) koşudan koşuya bir ya da iki sınamayla
    kırmızı çıkar; her biri tek başına geçer (7 Aralık 2026, 10 iş parçacığında da):
    - `long_menu_tests::typing_into_a_long_panel_narrows_it` (`apps/desktop/src/tests/long_menu_tests.rs:90`);
    - `long_menu_tests::the_row_under_the_pointer_lights` (`:268`, `:276`);
    - `custom_crs::tests::a_definition_is_made_with_the_mouse_and_kaydet_assigns_it`
      (`apps/desktop/src/shell/project/custom_crs.rs:1562`, `app.project.is_none()`).
    Olası nedenler, doğrulanmadı: arayüz kitinin tıklama algısı gerçek saati okur (`iced_core` `mouse::Click`,
    300 ms; `kentos_ui::clock` dondurulmuş olsa da); yazı tipi sistemi süreç genelindedir.
  - Karar: neden bulunur ve giderilir; bekleme süresi uzatılmaz.
  - Tetik: tam takım bu üç sınamadan biriyle kırmızı çıkınca önce buna bakılır.
  - Kabul: tam takım arka arkaya üç kez yeşil; neden ADR 9391'e ya da ADR 9400'e yazılır.
  - Yapıldı (8 Aralık 2026): neden, arayüz kitinin süreç geneli yazı ayarıydı. Bir sınamanın 18 px'i başka sınamanın
    şeridini katlıyor, menünün düğmesi ağaçtan kalkıyordu. Yazı ayarı artık onu veren iş parçacığınındır; masaüstü onu
    her uygulamada koyar. Tıklama saati neden değildi. Takımın `a_method_from_the_ribbon…` kırmızısı kararsız değildi
    (GM-40'ın Z ile çiz'i); beklenen metni düzeldi. Tam takım arka arkaya üç kez yeşil. Ayrıntı ADR 9400.
- [x] **BK-98 — Masaüstünün clippy borcu.**
  - Bugün: `cargo clippy -p kentos-desktop --all-targets -- -D warnings` 43 hatayla kırmızı (Rust 1.100, 4 Aralık
    2026; ana dalın tabanında, `97e5ae393`). En çok `apps/desktop/src/cad/properties/commit_building.rs` (18 gereksiz
    `return`), `shell/exchange/drawing_import_loss.rs` (4) ve `shell/asked.rs` (3). Birer tanesi şu dosyalarda:
    after_list, block_editor, blocks_panel, blocks, photo_stage, view_commands, data_compare, data_journal, forms
    inspector, pointclouds query, processing sink, rasters, app/commands, dialogs, numbers, attachments_tests,
    form_scenes workflow, other_names_tests. Türleri büyük `Err` ve `items after a test module` gibidir.
  - Karar: türüne göre ayrı commit'lerle temizlenir; davranış değişmez. Takımda clippy adımı olmazsa borç yeniden
    birikir; adım sahibe sorulur.
  - Tetik: bu dosyalardan birine dokunulunca o dosyanınki.
  - Kabul: `-D warnings` yeşil.
  - Yapıldı (8 Aralık 2026), üç commit'te: biçim uyarıları, kutulanan ağ sorusu (büyük `Err`), adlandırma
    (`NotANumber`, üç tür adı). `make test-desktop`'un clippy'si (on bir paket) yeşil, takımlar yeşil. Clippy'nin
    commit'ten önce koşulması sahibe soruldu. Ayrıntı ADR 9400.
- [x] **BK-99 — Bayat belgeler.**
  - `docs/PROCESSING.md` kaldırılan web uygulamasının işlem altyapısını anlatır (`apps/web/src/processing/`,
    “Tarayıcıda”; satır 19, 37, 67). Koddan atıf alır: `Cargo.toml:76` (“the web's tools”), `apps/desktop/Cargo.toml:60`,
    `apps/desktop/src/gis/processing/mod.rs:1`, `crates/native/processing/Cargo.toml:3`,
    `crates/native/processing/src/lib.rs:1`. Bugünkü altyapıyı (`crates/native/processing`, masaüstü
    `apps/desktop/src/gis/processing`) anlatacak biçimde yeniden yazılır; web kısmı kalkar (ADR 9402).
  - `fixtures/processing/v1/dialog.json`'u kaldırılan kaydedici yazmıştı. İki sınama onu okur
    (`apps/desktop/src/gis/processing/plan.rs:359`, `crates/native/processing/src/field_map.rs:332`), yeniden yazan
    yoktur: araçların yardım metni değişince eskir (Rota oluştur'unki GM-30'da değişti). Ya bugünkü araçlardan yazan
    bir üreteç kurulur ya da sınamalar kullandıklarını araçlardan okur.
  - `fixtures/commands/README.md`'nin durum sayılarının 66 satırından 37'si eskidir (ör. `cad.polygon.create` 23 yazar,
    28'dir). Öneri: sütun kalkar (her seferinde eskir) ya da ortak durumları okuyan sınama onu karşılaştırır.
  - `crates/shared/formats/src/units.rs:9`'un yorumu “the web's `toMetres`” der.
  - `fixtures/formats/v1/dxf-write/README.md` web'in WASM sınamasını (satır 5, 58, 77) ve başka bir uygulamanın adını
    (satır 51, 72, 88) anar.
  - `docs/gis/coverage.json` GM-32'nin yeni seçenekleri (`fromHeights`/`z`, aracın `heights`/`z`) için yeniden
    üretilmedi; SDK derlemesi ister.
  - ADR 9103'ün “29 durum”u (bugün 46) değişmez: ADR o günün kaydıdır.
  - Tetik: o dosyaya dokunulunca; PROCESSING.md işlem araçlarının bir işinde.
  - Yapıldı (8 Aralık 2026). PROCESSING.md bugünkü Rust altyapısını anlatır, ona atıf veren yorumlar web'i anmaz.
    `dialog.json` sınamaların okuduğu tablolara indi: eskiyen formlar ve oturumlar hiçbir sınamaca okunmuyordu. Komut
    README'sinin sayı sütunu kalktı, `units.rs` ve DXF yazıcısının README'si düzeldi, kapsam matrisi yeniden üretildi.
    Ayrıntı ADR 9400.
- [x] **BK-101 — NCZ alımı anlamsal komut olur** (düşük).
  - Bugün: `file.import.ncz` anlamsal komut değildir (`catalog/v1/operations.json:536`, `"level": "none"`); yalnız
    masaüstü yapar (`apps/desktop/src/shell/exchange/mod.rs:448`, çekirdek `crates/shared/ncz`). CLAUDE.md §9.2: araç
    = komut.
  - Karar: komut olur; Python ve MCP aynı komutla alır (`yeni-komut` becerisi: katalog, en az 20 ortak durum,
    modüllerin kararı, Python, MCP, ajan, eklenti, manifest).
  - Tetik: NCZ alımına bir iş geldiğinde.
  - Yapıldı (8 Aralık 2026). `file.import.ncz` DXF alımının girdisiyle ve kurallarıyla çalışır; NCZ'de olmayan DXF
    seçenekleri `import_option_unsupported` ile, başka sistemdeki dosya `reproject`'siz `crs_mismatch` ile reddedilir,
    `srid` dosyanın sistemini söyler. Pencere komutla yazar. 35 ortak durum. Ayrıntı ADR 9400.
- [x] **BK-102 — Dışa aktarım pencereleri gerçek pencere izinden sürülür** (düşük).
  - Bugün: GeoJSON, KML/KMZ ve GPX dışa aktar pencerelerinin ve Farklı kaydet…'in iz denetimi yok.
    `exchange_trace_control` (`apps/desktop/src/shell/exchange/mod.rs:969`) yalnız DXF alım (`drawing_import.rs:1800`)
    ve DXF dışa aktar (`dxf_export.rs:895`) pencerelerini yanıtlar; `GisDialogKind::LayerExport`'un da denetimi yok.
    Gerçek pencere izleri (`scripts/usage/real/`) Z'ler seçimini izden seçemez.
  - Karar: dört pencere izden sürülür, Z'ler seçimi dahil.
  - Tetik: bu pencerelerin gerçek pencere kabulü.
  - Yapıldı (8 Aralık 2026). Dört pencere de gösterdiği sözlerle izden yanıtlar, Z'ler dahil; Z'lerin dışa aktarım
    sınamaları pencereleri izle sürer. Alanlar tablosunun satırları ve kutunun kenarları izden doldurulmaz. Ayrıntı
    ADR 9400.
- [x] **BK-103 — İşlem penceresinin bölümlü seçiminde kesilen etiket.**
  - Bugün: `apps/desktop/src/gis/processing/fields.rs:471` `choice` 3 seçenekte 22 harfe kadar etiketi bölümlü çizer.
    Ayarlar sütununda bir bölüme ~12 harf sığar, uzun etiket kesilir (“Elipsoit yük…”). GM-32'de etiketler kısaltıldı;
    kural kalmadı.
  - Karar: sığmayan seçim açılır listeye döner; ölçü yazı ölçeğiyle yapılır.
  - Tetik: işlem penceresinin alanları.
  - Kabul: resim (iki tema, yazı ölçeği); uzun etiketli seçenekte açılır liste.
  - Yapıldı (8 Aralık 2026). Seçim, etiketleri kesilmeden sütuna sığıyorsa düğme, değilse açılır listedir; ölçü
    geçerli yazı tipi ve boyutuyladır. Akış birikimi'nin Birim'i 13 px'te liste, 18 px'te düğme. Ayrıntı ADR 9400.
- [x] **BK-104 — Resimlerin yeri, GPU yazıları, ölçünün 8 / 8.000 farkı.**
  - Bugün: işlem penceresinin resim sınamaları `.run/shots`'a yazar
    (`apps/desktop/src/gis/processing/batch_tests.rs:265`, `convert_tests.rs:145`, `designer/tests.rs:566`,
    `processing::geometry_tests::screens`); CLAUDE.md `.run/gui-evidence/` der. Resimlerde GPU'nun çizdiği yazılar
    görünmez; `KENTOS_DIAG_TEXT=canvas` gerekir (`apps/desktop/src/shell/glyph_layer.rs:26`). Bir resimde ölçünün
    değeri GPU yolunda “8”, tuval yolunda “8.000” göründü: biri projenin biçimine (`kentos_domain::format::Format`)
    uymuyor.
  - Karar: resimler `.run/gui-evidence/`'a yazılır; resimlerde yazılar öntanımla görünür. 8 / 8.000'de yanlış yol
    bulunur ve düzeltilir. Gerçek pencere GPU yolunu kullanır; kusur oradaysa kullanıcıya da görünüyordur.
  - Tetik: resim sınamalarına ya da ölçü yazısına dokunulunca.
  - Yapıldı (8 Aralık 2026). Biçim kusuru yoktu: yazı atlası ilk karede süresi dolan harfleri sonraki kareye
    bırakıyor, o kare istenmiyordu; resimde de gerçek pencerede de “8” kalıyordu. Bekleyen iş bırakan kare pencereyi
    uyandırır, resim aracı istenen kareleri çizer; `KENTOS_DIAG_TEXT=canvas` gerekmez. İşlem penceresinin resimleri
    `.run/gui-evidence/isleme/`'de. Ayrıntı ADR 9400.
