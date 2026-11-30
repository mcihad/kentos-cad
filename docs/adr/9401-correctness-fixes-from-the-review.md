# ADR 9401: İncelemenin doğruluk düzeltmeleri

- **Durum:** kabul edildi (2026-11-28). [plan/bakim.md](../../plan/bakim.md) Aşama 1, BK-10…BK-19.
- **Kural:** CLAUDE.md §7 (belge değişikliği geri alınabilir; düzenleme bütün yazılır ya da hiç), §8 (hata iletisi),
  §20.2 (geç kalan sonuç başka belgenin üstüne uygulanmaz), §23 (sayısal doğruluk), §25 kural 6 (veri yalnız komutla
  değişir).
- **İlgili:** [ADR 9400](9400-maintenance-plan.md) (bakım planı), [ADR 0253](0253-command-protocol.md)
  (komut adımı ve kayıt), [ADR 0560](0560-maplibre-style-exchange.md) (MapLibre stilinin okuma kuralı),
  [ADR 9113](9113-query-layers.md) (sorgu katmanı).
- **Ürün:** hata düzeltmeleri; her biri aşağıda. **`.kcad`:** değişmedi. **Sözleşme:** madde madde yazılı.
- **Bağımlılık:** yeni dış bağımlılık yok. `kentos-maplibre` artık `kentos-svg-core`'a bağlı (§3.5).

## Bağlam

28 Kasım 2026 incelemesi ([plan/bakim.md](../../plan/bakim.md) “A. Doğruluk”) on bir doğruluk bulgusu çıkardı. Her
düzeltme ayrı commit'tir ve düzeltmeden önce kırmızı olan bir sınamayla gelir. Bu ADR her birinin kararını tutar.

## Kararlar

### 1. İmar takımı bütün yazılır ya da hiç (BK-10)

**Bulgu.** `kentos_native_application::permit_set::execute` önce künyeyi ayarlara yazıyor, sonra sayfaları
planlıyordu. Plan reddedilince (kat yok, bina bulunamadı, şablon okunamadı) künye yazılı kalıyordu. Ayarlar geri alma
adımı değildir; masaüstünün açtığı grup da onları geri almaz.

**Karar.**

- Takım önce planlanır: sayfalar, tadilat görünümlerinin denetimi ve pafta işlemleri yalnız okur. Hiçbiri künyeye
  bakmaz. Plan reddedilirse hiçbir şey yazılmamıştır.
- Sonra künye ve görünümler tek `set_settings` ile, ardından paftalar `cad.sheets.edit` ile yazılır. Paftalar
  reddedilirse ayarlar eski hâline konur.
- Bütünü bir `Document::run_step` çerçevesine almak seçilmedi: çerçevenin içindeki komut kendi kayıt satırını yazmaz
  (ADR 0253), Komut geçmişi takımın `cad.sheets.edit` satırını kaybederdi. Kalıcı çözüm takımın kendi komutu
  olmasıdır (BK-19).

**Sınama.** `permit_set::tests::a_refused_set_writes_no_particulars`: katsız çizimde takım reddedilir; ayarlar ve
revizyon değişmez. Düzeltmeden önce kırmızıydı (künyenin değişkenleri yazılıyordu).

### 2. İfade ve süzgeç ayrıştırıcılarında derinlik ve işlem sınırı (BK-14)

**Bulgu.** İfade dilinin ayrıştırıcısı (`crates/shared/expression/src/parser.rs`) ve stil süzgeci dilbilgisi
(`crates/shared/formats/src/sld.rs` `parse_qgis`, `parse_filter`) iç içe yapıları kendini çağırarak okur; ağacı gezen
öbür işlevler de (çözümleme, derleme, kaynağa itme) öyle. Derinliği sayan yoktu. İçe alınan bir stil dosyasının süzgeci
ya da bir proje dosyasındaki ifade programı çökertebilirdi; yığın taşması yakalanamaz.

Ölçüm (28 Kasım 2026, bu Mac; 2 MB yığınlı iş parçacığı, bir işçi iş parçacığının boyu):

| Girdi | Hata ayıklama derlemesi | Sürüm derlemesi |
|---|---|---|
| iç içe parantez `(((…1…)))` | 150 geçer, 200 taşar | 700 geçer, 1 000 taşar |
| işaret zinciri `----1` | 300 geçer, 400 taşar | 2 500 geçer, 3 000 taşar |
| işlem zinciri `1 + 1 + …` | 300 geçer, 400 taşar | 2 500 geçer, 3 000 taşar |

Üçüncü satır düşmanca girdi değildir: `a = 1 VEYA a = 2 …` biçiminde 3 000 terimli bir süzgeç sürüm programını
çökertiyordu. Zincir soldan derinleşen bir ağaçtır (`a + b + c`, `(a + b) + c`'dir): uzunluğu kadar derindir.

**Karar.**

- İfade dili: en çok **64** düzey iç içelik (`MAX_DEPTH`; parantez, işaret, argüman, dal) ve bir ifadede en çok
  **1 000** birleştirilen işlem (`MAX_OPERATIONS`). 64, JSON ve CBOR okuyucularının sınırıdır. Aşan ifade derlenmez;
  ileti yerini, nedenini ve çözümünü söyler (uzun değer listesi `içinde (…)` ile yazılır).
- Derinlik `unary`'de sayılır: dilin her iç içeliği oradan geçer. İşlemler `binary`'nin döngüsünde sayılır: ağacın
  özyinelemesiz derinleştiği tek yer orasıdır. Ağaç hiç kurulmadığı için reddin kendisi de yığını taşırmaz.
- Stil süzgeci: en çok 64 düzey; aşan süzgeç okunmaz (`None`, dilbilgisinin söyleyemediği süzgeç gibi). `VE` ve `VEYA`
  orada zaten düz listedir, zincir derinleşmez.
- Sınır derleme profiline göre değişmez: ortak durumlar her yerde aynı sonucu verir. 1 000 işlem sürümde 2 MB'ta 2,5 kat
  payla güvenlidir. Hata ayıklama derlemesi 2 MB'ta 300 işlemde taşar; cargo'nun koşturduğu her program 64 MB yığın alır
  (`.cargo/config.toml`, ADR 9400 §5), elle koşturulan hata ayıklama ikilisi almaz.
- Davranış değişikliği: 1 001–2 500 işlemli ifade sürümde derleniyordu, artık reddedilir.

**Sınama.** `crates/shared/expression/tests/language.rs` `an_expression_nested_past_the_limit_is_refused` ve
`an_expression_of_too_many_operations_is_refused` (100 000 parantez, işaret ve terim 2 MB'lık iş parçacığında
reddedilir; sınırın iki yanı); `sld::tests::a_filter_nested_past_the_limit_is_not_read`. Düzeltmeden önce aynı girdiler
süreci düşürüyordu (yukarıdaki ölçüm).

### 3. Sessiz kayıplar ve tek deyimli sorgu (BK-15)

Beş ayrı yerde okuyucu ya da yazıcı bir şeyi söylemeden bırakıyordu. Ortak karar: **okunamayan değer ya reddedilir ya
da rapora yazılır; yerine başka bir şey sessizce konmaz.**

#### 3.1 DXF: tarama deseni, geçiş ve resim adları çizimin kod sayfasında

**Bulgu.** DXF okuyucusunun düz metin okuması UTF-8 olmayan baytta boş döner (`formats/src/dxf/lexer.rs`). Tarama
deseninin adı, geçişin adı ve resmin dosyası bu yoldan okunuyordu, kod sayfası çözücüsünden geçmiyordu. Windows-1254
bir çizimde Türkçe harfli desen adı “_USER” oluyordu, resmin dosya adı kayboluyordu; rapor bir şey söylemiyordu.

**Karar.** Üç metin de katman ve blok adları gibi çizimin çözücüsünden (`Decoder`) geçer.

**Sınama.** `formats/tests/all/dxf_bridge.rs`: `a_hatch_pattern_s_name_is_read_in_the_drawing_s_code_page`,
`an_image_s_file_is_read_in_the_drawing_s_code_page`.

#### 3.2 WFS: koordinatı okunamayan nesne şekilsiz gelir ve söylenir

**Bulgu.** Servisin GML okuyucusu (`services/src/gml.rs`) sayı olmayan belirteci atlayıp okumayı sürdürüyordu:
`0 0 x 1 1 2 2` listesi (0,0), (1,1), (2,2) çizgisi oluyordu. Konumun ortasında biten listenin sonu da aynı yolla
düşüyordu. Sonraki bütün koordinatlar bir yer kayıyordu ve hiçbir şey söylenmiyordu.

**Karar.**

- Bir koordinatı okunamayan geometri verilmez: sayı olmayan ya da sonlu olmayan değer, konumun ortasında biten liste,
  eksik `X`/`Y`. Nesne şekilsiz gelir ve sayılır.
- Alımın raporu bunu servisin kendi boş gönderdiği nesnelerden ayrı söyler: “Koordinatı okunamayan nesne”. İkisinin
  nedeni ve çözümü başkadır (boş gelen nesne için başka koordinat sistemi önerilir).
- Dosyadan GML okuyucusu (`application/src/gis/gml_read.rs`) aynı durumda dosyayı reddeder. Servis sayfa sayfa gelir ve
  öbür nesneleri sağlamdır: alım sürer, kayıp söylenir.

**Sınama.** `gml::tests::a_coordinate_that_does_not_read_leaves_no_shape`,
`feed::tests::features_whose_coordinates_did_not_read_are_told_apart_from_empty_ones`.

#### 3.3 LAS: VLR'ye sığmayan kayıt taşınır ya da yazma reddedilir

**Bulgu.** LAS yazıcısı (`pointcloud/src/write.rs`) 65 535 baytı aşan değişken uzunluklu kaydı (VLR) söylemeden
atlıyordu.

**Karar.** LAS 1.4'te kayıt genişletilmiş kayıt (EVLR) olarak taşınır. 1.2 ve 1.3'te onun yeri yoktur: yazma
reddedilir; ileti kaydı, boyunu ve çözümü (LAS 1.4 olarak yazmak) söyler.

**Sınama.** `write::tests::a_record_too_large_for_a_vlr_is_carried_or_refused`.

#### 3.4 GeoPackage: sorgu katmanının metni SQLite'a tek deyim olarak gider

**Bulgu.** Üç katmanlıydı; her biri kodda gösterildi.

1. Sürücü sorgunun sütunlarını bulmak için geçici görünümü `execute_batch` ile kuruyordu
   (`native/data-gpkg/src/query.rs`). Bu çağrı metindeki bütün deyimleri çalıştırır.
2. Ortak denetim (`kentos_data::query::check`) yalnız `'…'` ve `"…"` tırnaklarını bilir. SQLite ayrıca `` `…` `` ve
   `[…]` biçimindeki adları, `$ad(…)` biçimindeki değişkeni de okur. ``SELECT 1 AS `a"`; …; --"`` metni denetimden
   tek deyim olarak geçiyordu, SQLite için iki deyimdi ve ikincisi çalışıyordu. Okuma bağlantısı salt okunurdur ama
   geçici tablo ve görünüm alır: bir tablonun adıyla kurulan geçici görünüm, saklanan bağlantıda o tabloyu 600 satır
   yerine 0 satır okutuyordu.
3. Çağrıyı tek deyimli olanla değiştirmek yetmiyordu. `rusqlite` ikinci deyimi reddetmek için onu derler; SQLite bazı
   ayarlarını (`PRAGMA`) deyim derlenirken uygular. Sınamada `PRAGMA case_sensitive_like` bağlantının karşılaştırmasını
   yalnız derlenerek değiştirdi.

**Karar.**

- Görünüm tek deyim alan çağrıyla kurulur. Birden çok deyim reddedilir, hiçbiri çalışmaz.
- Metin SQLite'a verilmeden önce onun kendi kurallarıyla okunur (`native/data-gpkg/src/statement.rs`,
  `one_statement`). Kurallar paketlenen SQLite'ın (3.54.1) ayrıştırıcısından (`sqlite3GetToken`) alındı: üç tırnak,
  köşeli parantezli ad, iki yorum biçimi; `;`'den sonra yalnız boşluk, yorum ve `;` gelebilir.
- Değişken (`?`, `:ad`, `@ad`, `$ad`, `#ad`) reddedilir. Katmanın sorgusuna değer verilmez; `$ad(…)` de bu okumanın
  izleyemeyeceği tek belirteçtir. Çalışan hiçbir sorgu bundan etkilenmez: SQLite görünümde değişkeni zaten reddeder.
- Ortak denetim lehçeden bağımsız kalır. PostGIS sürücüsü görünümü hazırlanmış deyimle kurar (`sqlx::query`,
  sqlx-postgres 0.9.1'in kaynağından doğrulandı): PostgreSQL hazırlanmış deyimde birden çok komutu çalıştırmadan
  reddeder.
- İleti aynıdır: “Tek bir sorgu yazın: noktalı virgülle ayrılmış birden çok deyim olmaz.”
  (`kentos_data::query::MANY_STATEMENTS`).

**Seçilmeyen.** SQLite'ın yetkilendiricisi (`sqlite3_set_authorizer`) metne değil yapılan işe bakar ve daha güçlü bir
korumadır. `rusqlite`'ın `hooks` özelliğini ve kullanıcı sorgusunun her derlemesinin çevresinde bir kapsam ister.
Bugünkü açık, metnin tek deyim olmasıyla kapanıyor; yetkilendirici ayrı bir iş olarak açık kaldı.

**Sınama.**

- `data-gpkg/tests/conformance.rs` `a_query_s_text_cannot_change_what_the_connection_reads`: düzeltmeden önce
  `parseller` 600 yerine 0 satır okuyordu.
- `query::tests::what_follows_the_statement_is_not_compiled`: tek deyimli çağrıdan sonra da kırmızıydı, okumadan
  sonra yeşil.
- `statement::tests::one_statement_is_told_as_sqlite_reads_it`: her biçim için örnekler.
- `statement::tests::the_reading_agrees_with_sqlite_s_own`: her tırnak biçiminden, içinde öbür biçimlerin işaretleri
  olan 4 000 metin üretilir; SQLite'a deyimleri tek tek sorulur ve okumayla karşılaştırılır. Okuyucu üç ayrı yerinden
  bilerek bozuldu; sınama üçünde de kırmızıya döndü.

#### 3.5 MapLibre: her CSS renk adı okunur, renk olmayan değer söylenir

**Bulgu.** [ADR 0560](0560-maplibre-style-exchange.md) §7 stilin renklerini CSS renkleri olarak tanımlar (“adlı
renkler” dahil) ve “renk okunamazsa katman alınmaz” der. Kod ikisini de tutmuyordu:

- Okuyucu 15 renk adı biliyordu. MapLibre'nin belirtimi CSS'in bütün adlarına izin verir.
- Okunamayan metin sabit değer olarak kalıyor ve söylenmeden siyah çiziliyordu. `"fill-color": "steelblue"` siyah
  geliyordu. Durakları adla yazılmış bir ısı haritasının rampası tamamen saydam geliyordu. `match`'in bir kolundaki
  sabit ifade (`["rgb", 1, 2, 3]`) de siyahtı.
- Etiketin okunamayan hale rengi söylenmeden siyah alınıyordu.

**Karar.**

- **Adlar.** CSS'in 148 renk adının hepsi okunur. Tablo SVG çekirdeğinindir (`kentos_svg_core::values::read_color`);
  MapLibre crate'i kendi tablosunu tutmaz. Değerler üç kaynakta aynıdır: depodaki tablo, Python'un görüntü kitaplığının
  (Pillow) tablosu ve MapLibre'nin resmî paketi (`@maplibre/maplibre-gl-style-spec` 26.4.4, `Color.parse`).
  `maplibre_cases.py --check` üretecin tablosunu her koşuda resmî paketle karşılaştırır.
- **Renk olmayan değer.** Bir renk anahtarının alabileceği her değer, katman okunurken bir kez denetlenir
  (`maplibre/src/colour.rs`, `settle`): sabit, `match`'in kolları ve yedeği, `step`'in tabanı ve durakları, alanın
  yedeği. Renk olmayan değer söylenir (“… rengi okunamadı; değer alınmadı”). Renk katmanın kendi rengiyse katman
  alınmaz (ADR 0560'ın kuralı); çerçevenin, halenin ya da kenarın rengiyse varsayılanı kalır.
- **Kolun sabit ifadesi.** `["rgb", …]`, `["rgba", …]`, `["to-color", "ad"]` ve `["literal", …]` bir kolda ya da
  durakta kendi rengidir.
- **Etiket ve ısı haritası.** Etiketin okunamayan hale rengi söylenir, siyah alınır (etiket okuyucusunun yazı rengindeki
  kuralı). Isı haritasının okunamayan durağı söylenir ve atlanır.
- **Bırakılan ilk yazım.** Düzeltme önce “siyah al ve söyle” diye yazıldı. ADR 0560'ın kuralıyla çeliştiği için
  bırakıldı: yanlış renk çizmek, katmanı almamaktan kötüdür.
- **Davranış değişikliği.** Renk adıyla yazılmış stil kendi renkleriyle gelir. Geçersiz renk metni taşıyan katman
  eskiden siyah geliyordu; artık alınmaz ve söylenir.
- **Kalan.** CSS rengini okuyan üç ayrı kod var (SVG çekirdeği, servislerin stil okuyucusu, MapLibre okuyucusunun
  `#…`, `rgb()` ve `hsl()` kolu). Birleştirilmeleri BK-52'dedir.

**Sınama.**

- `maplibre/src/colour.rs`: `every_colour_name_reads` (önceki 15 ad eskisi gibi okunur), `a_named_colour_is_drawn_as_itself`,
  `a_colour_that_does_not_read_is_told`, `a_halo_and_a_stop_that_do_not_read_are_told`. Düzeltmeden önceki kodda
  kırmızıydılar.
- Ortak durumlar: `file.import.maplibre.json` 36 → 39, `file.import.maplibre.labels.json` 25 → 27 durum; beş yeni stil
  dosyası. Var olan durumlar bayt bayt aynı kaldı. Bağımsız üreteç (`scripts/fixtures/maplibre_cases.py`) aynı kuralı
  kendi koduyla uygular; Rust ve Python koşucuları 66 durumda onunla aynı sonucu verdi. Bir beklenen renk bilerek
  bozulunca Rust koşucusu yakaladı.

### 4. Bir Kaydet: bütün düzenlemeler ya da hiçbiri (BK-11)

**Bulgu.** Dört pencerenin Kaydet'i değişiklikleri sırayla, her birini kendi komutuyla yazıyordu: İlişkiler
(`cad.relations.edit`), Birleşik görünümler (`cad.joins.edit`), Olay bağları (`cad.linearref.define`) ve Kılavuz
stilleri (`cad.styles.edit`). Bir düzenleme reddedilince öncekiler yazılı kalıyordu; ilk üçünde kod bunu yorumuyla
söylüyordu. Kılavuz stilleri yalnız `Failed` cevabına bakıyordu: çakışma ve eksik girdi “kaydedildi” sayılıyordu.

- Bu dört komut proje ayarlarını yazar. Ayarlar geri alma adımı değildir: `Document::transact` ve
  `begin_group`/`cancel_group` yalnız geri alma işlemlerini geri alır (`domain/src/history/mod.rs`). Planın önerdiği
  `document::in_step` (o da `transact`'tir) bu pencerelere yetmez.
- Değer listeleri penceresi (`gis/forms/domains.rs`) doğrudur ve dokunulmadı: `cad.domains.edit` listeyi geri alınabilen
  bir işlemle yazar, pencerenin açtığı grup ret gelince hepsini geri alır. Sınaması vardı.

**Karar.**

- Tek yardımcı: `App::save_together(label, command, inputs)` (`apps/desktop/src/cad/layer_commands.rs`).
  - Tek düzenleme kendi komutuyla yazılır; kayıttaki satırı eskisi gibi komutun kendisidir.
  - Birden çok düzenleme tek değişiklik olarak `cad.changeset.apply` ile yazılır: bir adım reddedilirse bütün adımlar,
    ayarlar da, geri alınır (ADR 0253 §8). Python, MCP ve ajan aynı işi aynı komutla yapar.
  - Ret, düzenlemenin kendi sözleriyle söylenir (`changeset::step_refusal`): kullanıcı düzenleme gönderdi, kümenin
    “2. adım:” öneki ona bir şey söylemez.
  - Ret gelince pencere olduğu gibi kalır; hiçbir şey yazılmamıştır.
- Bütünü bir `Document::run_step`'e sarmak seçilmedi: içteki komut kendi kayıt satırını yazmaz (§1'deki gerekçe). Küme
  kendi satırını adımlarıyla yazar.
- Davranış değişikliği:
  - reddedilen Kaydet hiçbir şey yazmaz;
  - birden çok düzenleme Komut geçmişi'nde tek satırdır (`cad.changeset.apply`, pencerenin adıyla);
  - Kılavuz stilleri çakışmada “kaydedildi” demez.

**Sınama.** Dördü de düzeltmeden önce kırmızıydı (reddedilen Kaydet'ten sonra ilk düzenleme yazılı kalıyordu):

- `joins_tests::a_refused_view_leaves_the_others_unwritten`; sözün düzenlemenin kendi sözü olduğunu da denetler;
- `relation_keys_tests::a_refused_relation_leaves_the_others_unwritten`;
- `event_links_window::tests::a_refused_link_leaves_the_others_unwritten`: Yeni'ye iki kez basıp aynı olay katmanını
  seçen kullanıcının durumu;
- `leader_tools::styles_tests::a_refused_style_leaves_the_others_unwritten`;
- uygulama katmanında `changeset::tests::a_refused_step_s_error_is_given_back_as_its_own`.

### 5. Arka plan yanıtı soran pencerenindir (BK-12)

**Bulgu.** Plan beş aktarımı sayıyordu; kod bunun ortak düzenek olduğunu gösterdi. Aktarım pencerelerinin işi arayüz
iş parçacığının dışında tek yardımcıyla koşar (`exchange::off_thread`, 30'dan çok çağrı). Yanıtın işleyicisi o anda
hangi pencere açıksa ona dokunuyordu:

- **Başarı:** `close_exchange()` koşulsuz çağrılıyordu. CSV yazılırken penceresi kapatılıp DXF dışa aktar açılınca,
  CSV'nin yanıtı DXF penceresini kapatıyordu (sınamayla gösterildi).
- **Hata:** 17 kol hatayı yalnız pencereye yazıyordu. Pencere kapatılmışsa hiçbir şey söylenmiyordu: yazılamayan dosya
  sessiz kalıyordu.
- **IFC revizyonlarını karşılaştır:** yanıt koşu kimliği taşımıyordu. Karşılaştır'a yeniden basılınca yavaş biten eski
  koşunun yanıtı yenisinin üstüne yazıyordu.

**Karar.**

- **Pencerenin numarası.** `exchange::Runs` (`App.exchange_runs`): pencere açılınca ve kapanınca yeni bir numara.
- **Yanıt numarayla döner.** Bir aktarım olayının başlattığı işin verdiği her ileti `Message::ExchangeReply { run, … }`
  olarak gelir (`exchange_scoped`; `update`'teki tek dağıtım noktasında).
- **Geç yanıt hiçbir pencereye dokunmaz.** Numara açık pencereninkiyse yanıt olduğu gibi işlenir. Değilse (pencere
  kapandı ya da başkası açıldı) şimdiki pencere, diyalog ve numara kenara alınır, yanıt işlenir, sonra yerlerine konur
  (`exchange_reply`). Yanıtın söylediği ileti günlüğüne düşer: geç biten yazma yine “… yazıldı” der.
- **Hata sessiz kalmaz.** 17 kol hatayı soran pencere açıksa onda gösterir, değilse ileti günlüğüne yazar.
- **IFC karşılaştırması.** Her koşu süreç genelinde tek bir numara alır; başka koşunun yanıtı yok sayılır.
- **Seçilmeyenler.**
  - Geç yanıtı atmak (`ScopedReply` başka çizimin yanıtını atar): aktarımın sonucu hâlâ kullanıcının haberidir.
  - Yazma sürerken pencereyi kapattırmamak: uzun içe aktarma pencere kapatılarak durdurulur.
- Pafta yayını kendi kimliğini zaten taşıyordu; dokunulmadı.

**Sınama.**

- `exchange::tests::a_late_answer_does_not_close_another_window`: kenara alma kapatılınca kırmızı (denendi).
- `exchange::tests::a_late_failure_is_said`: düzeltmeden önce kırmızı.
- `ifc_revisions_tests::an_earlier_comparison_s_answer_does_not_write_over_a_newer_one`: düzeltmeden önce kırmızı.
- İleti akışı bütün aktarım pencerelerinde değiştiği için masaüstünün aktarım, iz, kaynak ve nokta sınamaları (488) ve
  programlar arası iz sınaması koşuldu.

### 6. Ağır iş arayüz iş parçacığında koşmaz: BCF okuması ve form taslağı (BK-13)

**Bulgu.**

- **BCF sorunları** (`desktop-arch/src/bcf_window.rs`): Oku, BCF dosyasını ve andığı IFC modelini tıklamanın içinde
  okuyordu. IFC modeli onlarca megabayt olabilir; pencere okuma bitene kadar donuyordu.
- **Formlar** (`gis/forms/designer/step.rs`): pencere değişmişken her olayda taslak JSON'a çevrilip olayın içinde
  diske yazılıyordu. Yazma hatası yutuluyordu (`library.rs`): klasör yazılamazken kullanıcı taslağın korunduğunu
  sanıyordu.

**Karar.**

- **BCF:** okuma kendi iş parçacığında koşar (IFC karşılaştırmasının kalıbı: çizimin kopyası, 64 MB yığın, koşu
  numarası). Pencere “Okunuyor…” der; eski koşunun yanıtı yok sayılır.
- **Form taslağı** (`forms/library.rs` `DraftKeeper`, `designer/draft.rs`):
  - yazma arayüz iş parçacığının dışındadır ve aynı anda bir tanedir;
  - yeni taslak süren yazmayı bekler ve bekleyenin yerini alır: dosya pencerenin son hâliyle biter;
  - aynı taslak yeniden yazılmaz;
  - hata bir kez söylenir, yazma yeniden başarılı olana dek yinelenmez;
  - Vazgeç ya da Kaydet taslağı bırakınca bekleyen unutulur, süren yazma dosyayı geri getirmez.
- **Kalan:** `forms_step` her olayda pencerenin tamamını kopyalar (1 620 satırlık işlev). İşlev bölünürken ele alınır
  (BK-40).

**Sınama.**

- `ifc_revisions_tests::the_issues_are_read_off_the_interface_thread`: tıklama dosyayı beklemeden döner.
- `workflow::a_draft_that_cannot_be_kept_is_said_once`: düzeltmeden önce hiçbir şey söylenmiyordu.
- `workflow::a_draft_is_written_off_the_interface_thread_and_ends_as_the_window_is`: düzeltmeden önce taslak olayın
  içinde yazılıyordu; ayrıca art arda iki düzenlemeyi ve yazma sürerken Vazgeç'i denetler.
- Sınama yardımcısı (`form_scenes::designer`) artık taslağın yanıtını bekler; 390 form sınaması geçti.

### 7. Arayüz metninde başka programın adı (BK-18)

**Bulgu.** İnceleme üç metin saymıştı. Bekçi (`other_names_tests`) bunları görmüyordu, iki nedenle: listesinde yalnız
on iki ad vardı ve arayüz kitlerinin crate'lerini (`crates/ui`, `crates/sheet-ui`, `crates/model-view-ui`) taramıyordu.
Bekçi genişletilince sekiz metin çıktı:

| Yer | Ad |
|---|---|
| CSV dışa aktar'ın ayırıcı ipucu | bir tablo programı |
| Uygulama menüsünün KML satırları (iki) ve KML dışa aktar'ın ipucu | bir yer küresi görüntüleyicisi |
| GeoPDF'in ipucu (`sheet-ui`) | bir kitaplık, bir CBS programı ve bir PDF okuyucu |
| SVG dışa aktar'ın seçeneği | bir çizim programı |
| Tablo yaz'ın ODS seçeneği | bir ofis takımı |
| Katalogdaki iki açıklama (`file.export.kml`, `file.import.kml`; ipuçları ve Komut ara gösterir) | bir yer küresi görüntüleyicisi |

**Karar.**

- Sekiz metin, programın adı yerine ne yaptığını söyleyerek yeniden yazıldı.
- Bekçi dört ad daha arar ve arayüz kitlerinin üç crate'ini de tarar.
- **Açık bırakılanlar (sahibin kararı ya da sonraki iş):**
  - “Excel (.xlsx)” 27 yerde biçimin adı olarak yazılı. Kural dosya biçimi adlarını uygulama adı saymıyor; “.xlsx”in
    herkesin bildiği adı da budur. Dokunulmadı; karar sahibindir.
  - Sözleşmelerin belge yorumlarında bir kitaplığın adı 17 yerde geçiyordu (8 dosya) ve Python'un `help()` metnine
    14 satır olarak çıkıyordu. BK-16'nın yeniden üretiminde temizlendi (§8).
  - Bir ortak durumun örnek grup adı (`gis_import_cases.py`) arayüz metni değildir; üretecine dokunan işte değişir.

**Sınama.** `other_names_tests` (genişletilmiş hâliyle; düzeltmeden önce iki katalog açıklamasını ve GeoPDF ipucunu
gösterdi), `kentos-sheet-ui` sınamaları, dokunulan pencerelerin sınamaları.

#### 7.1 Bekçi her crate'in metnine bakar (28 Kasım 2026, ikinci tur)

**Bulgu.** Bekçi yalnız masaüstü programlarının, arayüz kitlerinin, kataloğun ve sözleşmelerin metinlerini
tarıyordu. Kişiye ulaşan metinlerin çoğu onların altında yazılır: komutun reddi ve notu (uygulama katmanı), okuyucunun
açılış raporu (biçim crate'leri), servisin hatası, işlem aracının açıklaması. NCZ okuyucusunun raporundaki iki ileti
böyle kaçmıştı (§9.2).

**Karar.** Bekçi bütün programların ve bütün crate'lerin metin sabitlerini tarar (vendored crate dışında). Ad listesi
17'den 31'e çıktı. Bir sözcüğün içindeki eşleşme ad sayılmaz (`SheetMapInfo`). ADR atfı, kişinin okuduğu metni yazan
yerlerde aranır: masaüstü, kitler, katalog, sözleşmeler ve artık uygulama, etkileşim ve işlem katmanları.

Çıkanlar düzeltildi:

- Başka program adı: stok hacminin notu ve sözleşmesinin açıklaması, arayüz vitrininin bir açıklaması, iki Python
  paketinin tanıtımı, iki sınamadaki ad.
- ADR atfı: Yol'un iki reddi (kübaj, Brükner), malzeme lejandı bloğunun açıklaması, iki işlem aracının açıklaması.
- İzin verilenler gerekçeleriyle listeye yazıldı: dosya imzaları (SHX, ikili DXF), GeoTIFF etiketinin ve bulut
  GeoTIFF başlığının kendi adları, servis türü ve coğrafi kodlama servisi olarak ArcGIS.

Dört komutun ortak durumlarındaki iletiler bağımsız üreteçlerinde değiştirildi. Üreteçlerden ikisi (kübaj, Brükner)
sabit ortamda dosyalarının son basamaklarını da yeniden yazıyor; bu, bu işten önceki bir ortam farkıdır. O dosyalarda
yalnız ileti satırları değiştirildi.

**Kalan.** Yorumlardaki adlar (kaynakta 800 kadar satır) dokunulan dosyada temizlenir; bekçi yorumları taramaz.

### 8. Hata kodu tablosu parçalara bölündü; kütlenin kendi kodu (BK-16)

**Bulgu.** `contracts/src/core/codes.rs` 3 387 satırdı ve boy sınırını aştığı için büyüyemiyordu. `cad.masses.create`
ile `cad.arch.edit` hatalı kütleyi bu yüzden mahalin koduyla (`invalid_space`) reddediyordu; gerekçe dosyanın başında
yazılıydı. Ajanlar ve betikler koda göre dallanır: kütlenin hatası mahalin hatası gibi görünüyordu.

**Karar.**

- **Tablo altı dosya** (`core/codes/`): çizim, servisler, düzenleme, pafta ve dosyalar, mimari, raster ve konak.
  Parçalar tablonun sırasını korur (katalog kodları bu sırayla listeler) ve derlenirken birleştirilir; sabitlerin
  yolları değişmedi. Bölmeden sonra yeniden üretilen katalog bayt bayt aynıydı.
- **`invalid_mass`:** halkası, yüksekliği, tabanı ya da adı hatalı kütle bu kodla reddedilir (`cad.masses.create` ve
  `cad.arch.edit`). Komut sürümü artırılmadı: kütle komutu yenidir (ADR 8178) ve ödünç kod belgesinde geçici olarak
  yazılıydı.
- **Aynı yeniden üretimde iki düzeltme:**
  - Sözleşmelerin belge yorumlarındaki kitaplık adı kaldırıldı (19 yer); bekçi artık bu adı da arar. BK-18'in açığı
    kapandı.
  - `cad.layers.migrate`'in bir ortak durumu `invalid_option` veriyordu, katalog bu kodu anmıyordu: yetenek sınaması
    bu dalda kırmızıydı (27 Kasım'daki işten beri). Kod komutun listesine eklendi.
- **Üretilen TypeScript dosyaları yenilenmedi.** Donmuş web'in içindeki dizin zaten eskiydi (başka işlerin tipleri
  eksik); `kentos-commands` ve `kentos-contracts` sınamaları her koşuda yeniden yazıyor, çalışma ağacı kirleniyor.
  Taşınması BK-25'tedir. `commandCatalog.json` ve Python SDK'sı yenilendi.

**Sınama.** `codes::tests`; katalog sınaması; ortak durumlar bağımsız üreteçten (`arch_command_cases.py`):
`cad.masses.create`'te 8, `cad.arch.edit`'te 2 beklenen kod değişti, öbür durumlar aynı kaldı. Yetenek sınaması
(düzeltmeden önce kırmızı) yeşil. Rust ve Python koşucuları üç komutta geçti; SDK `--check` temiz.

### 9. Tek yuvarlama kuralı ve kesin nokta-alan kararı (BK-17)

#### 9.1 Çizime yazılan sayılar gösterim kuralıyla yuvarlanır

**Bulgu.** Dört yer sayıyı Rust'ın kendi biçimlemesiyle yazıyordu (`format!("{v:.2}")`): tam yarım çift basamağa
yuvarlanır, 12,125 m² “12,12” olur. Gösterim kuralı (ADR 0149) aynı değeri “12,13” yazar; mahalin kendi etiketi de
öyle. Yerler: renk lejandının alanları, yangın yürüyüşlerinin uzunlukları, blok düğmelerinin uzunlukları, profil
denetiminin iletileri.

**Karar.** Dördü de `kentos_geometry_core::display::fixed` ile yazar. Beklenen değer kuralın kendi bağımsız
dosyasındandır (`fixtures/numeric/v1/display.json`: 12.125, iki basamak, 12.13). Masaüstündeki öbür `{:.N}`
biçimlemeleri BK-50'dedir.

#### 9.2 Bir nokta halkaların içinde mi: tek, kesin karar

**Bulgu.**

- Çekirdekte kesin bir sınama vardı (`point_in_polygon`: kesişimin noktanın sağında olup olmadığına yönelimle karar
  verir). Depoda aynı ışın sınamasını, kesişimi kayan noktayla hesaplayıp karşılaştırarak yapan yaklaşık otuz yerel
  kopya duruyordu (ölçüm: 52 ışın sınaması yerinden biri kesindi).
- Yuvarlanmış yazım, iki alanın ortak kenarının tam üstündeki noktayı iki alana birden ya da hiçbirine koyabiliyor.
  Çizim ölçeğindeki koordinatlarda (metre, santimetre basamaklı, başlangıca yakın) kenarın tam üstünde duran
  77 157 orta noktanın 3 353'ünde (%4,3) böyle oldu. Mimari'de bu, ortak duvar çizgisinin ortasındaki bir noktanın
  (kapı, kolon) iki mahalde birden ya da hiçbirinde sayılmasıdır.
- Transverse Mercator ölçeğinde iki yazım aynı sonucu verir: büyük sayıya yapılan toplamanın yuvarlaması kesişimi
  noktanın kendisine çeker. Sorun yerel koordinatlı çizimlerdedir.
- Kopyaların bir nedeni ikinci nokta türüdür: sözleşmelerin `Vec2`'si ile geometri çekirdeğinin `Vec2`'si ayrı
  türlerdir ve iki crate birbirini bilmez.

**Karar.**

- **Tek karar çekirdekte:** `ray_crosses(p, a, b)` (bir kenar için), `point_in_ring` (bir halka; `[x, y]`'sini
  veren her nokta türü için), `point_in_rings` (çok halka, çift-tek: delikli ve çok parçalı alan).
  Sözleşmelerin `Vec2`'si `[x, y]`'sini verir (`contracts/src/core/point_xy.rs`).
  Aynı yolla uzaklık (30 Kasım 2026, BK-51): `vec2::dist_xy` `[x, y]`'sini veren her nokta türünün uzaklığıdır;
  sözleşmelerin `Vec2`'sini taşıyan beş kopya (çizim onarımı, sağlık denetimi, başsız aktarım denetiminin iki dosyası,
  biçimlerin `geom::dist`'i) ona bağlandı. İki `Vec2` ayrı kalır: sözleşmelerinki tel türüdür (serde, portalın
  TypeScript'i, JSON şeması), çekirdeğinki hesap türüdür (serde'siz, kendi JSON'u). Tek türde birleşmeleri ya
  çekirdeği sözleşmelere bağlar ya sözleşmelerin türetmelerini çekirdeğe taşır; `[x, y]` ikisinin de bildiği
  yeterli ortak yüzdür.
- **23 kopya ona bağlandı:** domain 4, application 4, interaction 4; geometri çekirdeğinin kendi içinde 4 (kesit,
  etiket motorunun `inside_rings` ve tek yürüyüşlü `signed_distance`'ı, iç ölçüler); stil çekirdeği 2, stil 1, baskı
  3, proje 1 (koordinat sisteminin alan sınırı; halkanın kendi kenarları korunarak), yol 1, model görünümü 1.
- **Bırakılanlar, gerekçesiyle:**
  - Shapefile'ın halka eşlemesi (`formats/src/shp/shape.rs`): ADR 0046'nın yazdığı kuraldır, bağımsız başvurusu
    aynı yazımı kullanır.
  - Nokta bulutunun sınırı (`pointcloud/src/ops/boundary.rs`): sınanan nokta yarım hücrededir, kenara hiç düşmez.
  - Arayüzün ekran pikselleri (`ui/src/spatial/query.rs`): ölçme değil, seçim.
  - NCZ okuyucusu (`ncz/src/emit.rs`) sonradan bağlandı: dosya başka bir programın adını 26 yerde anıyordu, ikisi
    açılış raporunda kişiye gösterilen iletideydi. Crate'in tamamındaki 61 atıf aynı işte temizlendi (iletiler
    “dosyayı yazan program” ve “dosyadaki stil” diyor).
  - Kesişimin kendi değerini kullanan tarama ve kesme hesapları: içerme sınaması değildir.
- Alan hesabının kopyaları §9.3'tedir.

**Bağımsız başvuru.** `scripts/fixtures/point_in_rings_cases.py` kuralı kesirlerle (`fractions`) uygular ve
`fixtures/geometry/v1/point_in_rings.json`'u yazar: 222 ortak kenar durumu (120'sinde yuvarlanmış yazım yanılıyor;
çizim ve TM ölçeği, yatay ve düşey kenar) ve 17 çok halkalı durum.

**Sınama.** Çekirdek başvuruyla 239 durumda aynı sonucu veriyor (`tests/all/point_in_rings.rs`). Üç kopyanın sınaması
düzeltmeden önce kırmızıydı (domain, application, interaction). Dokunulan on crate'in bütün sınamaları koşuldu;
geometri çekirdeğinin (800 + 377), etiket motorunun ve stilin altın dosyaları değişmedi.

#### 9.3 Bir halkanın alanı: koordinatlar ilk köşeye göre alınır

**Bulgu.** Çekirdeğin alan toplamı koordinatları ilk köşeye göre alır ve nedenini söyler: ham Transverse Mercator
koordinatlarının çarpımı parsel alanının dördüncü ondalığını yitirir. Depoda aynı toplamı ham koordinatlarla yapan
39 yer vardı (sınama dışı). Ölçüm (486 512,34; 4 420 187,52 çevresinde, kesirlerle hesaplanan kesin değere göre):

| Halka | Kesin | Ham koordinatla | Kaydırılmış |
|---|---|---|---|
| 10 × 10 m kare | 100,000 000 000 | 99,999 755 859 (−2,4·10⁻⁴) | 100,000 000 000 |
| ADR 0004'ün parseli | 748,515 093 505 | 748,515 136 719 (+4,3·10⁻⁵) | 748,515 093 505 |

**Karar.** Çekirdekte `ring_area` (her nokta türü için; `signed_area` onu çağırır). Çizimin alanını bildiren on kopya
ona bağlandı: Ölç kutusu, parselin alanı (imar hesabının girdisi), kaçış yolu, kapı denetimi, kesit, kolon birleşimi,
atlas, Yol'un korunan alan, tesviye ve yüzey analizi hesapları.

**Öbür 29 yer** tek tek okundu:

- **Alan bildiren ya da eşikle karşılaştıran yerler:** merdiven ve rampanın plan alanı (`stair_measure`,
  `ramp_measure`), yüzey onarımının “farkın sıfır olduğu alan”ı, çatının yüz eşikleri (`area2 / 2 > EPS`: ham
  toplamın yuvarlaması eşikten büyük olduğundan alansız yüz kalıyor ya da küçük yüz düşüyordu), kesitin kapak eşiği,
  blok kırpma sınırının “alanı yok” denetimi.
- **Yalnız yönü kullanan yerler:** halkanın hangi yöne döndüğünü toplamın işaretinden okurlar (duvar, döşeme, çatı,
  korkuluk, kolon tanıma, parsel, kütle, GeoParquet ve IFC halkaları, çizim motorunun alan kenarı…). Ham toplamın
  yuvarlaması küçük halkanın alanından büyük olabilir. Ölçüm: TM koordinatında 2–5 cm'lik 20 000 halkanın 10'unda
  işaret ters çıktı; 20–50 cm'liklerde hiç. Örnek: (486 280,859; 4 420 207,667)'deki 12 mm'lik, saat yönünün tersine
  çizilmiş karenin ham toplamı −0,000488, kesin değeri +0,000288.
- **Dokunulmayan üç yer** yerel koordinatlıdır: SVG çekirdeğinin iki toplamı (belge pikseli) ve hacim hesabında
  önceden kaydırılmış koordinatlarla çalışan moment toplamı.

Yirmi altısı çekirdeğin `ring_area`'sına bağlandı. Sözleşmeler crate'i çekirdeği bilmediği için kırpma sınırının
denetimi aynı kaydırmayla yerinde yazıldı.

**Sınama.** Üç kopyanın sınaması düzeltmeden önce kırmızıydı (10 m'lik kare 99,999 756 çıkıyordu). Yön için bir
sınama eklendi (`tests/all/ring_direction.rs`): 12 mm'lik karenin yönü; düzeltmeden önce kırmızıydı. Çekirdeğin altın
dosyaları ve dokunulan crate'lerin bütün sınamaları değişmeden geçti.

#### 9.4 Bir halkanın ağırlık merkezi: aynı kayıp, metrelerle

**Bulgu.** Çekirdeğin ağırlık merkezi koordinatları ilk köşeye göre alır; nedeni kendi yorumunda yazılıdır (ham TM
koordinatlarında 25 × 18 m'lik parselin merkezi 5 m kaymıştı, ADR 0122). Aynı toplamı ham koordinatla yapan sekiz
yerel kopya duruyordu. Ölçüm (486 512,34; 4 420 187,52 çevresinde, kesirlerle hesaplanan kesin değere göre):

| Halka | Ham koordinatla merkezin kayması | İlk köşeye göre |
|---|---|---|
| 10 × 10 m kare | 3,62 m | 0 |
| ADR 0004'ün parseli | 8,6 cm | 0 |
| 4 × 3 m oda | 0,3 mm | 0 |
| 0,5 × 0,3 m kolon | 1 446 m | 0 |

Kopyalar ve ne yaptıkları:

- Yol'un koridor denetimi: örtüşen parçanın merkezinde iki yüzeyin yüksekliğini okur. Kayık merkez parçanın dışına
  düşer, okunan fark başka bir yerin farkıdır.
- Yol'un yüzey kapsamı çizimi: alanın yazısını merkeze koyar.
- Mimari denetimin mahal noktası, gölgenin ve çıkma izdüşümünün iç noktası, mahalin net genişliğinin merkezi.
- İşlem araçlarının denetim olguları: birkaç alanın ortak merkezi.
- Etiket motorunun merkezi (erişilmezlik kutbu aramasının ilk tahmini).

Üç yer zaten kaydırıyordu ve bulgu değildir: stok hacmi (bütün koordinatlar sınırın ilk köşesinden alınır), dikiş
çizgileri penceresi, formun konum alanı.

**Karar.** Çekirdekte `ring_centroid` (her nokta türü için; ilk köşeye göre). Sekiz kopya ona bağlandı ya da aynı
kaydırmayla yazıldı (birkaç alanın ortak merkezi ilk alanın ilk köşesinden; etiket motorununki kendi sırasını
koruyarak). Kopyaların alan eşikleri ve alansız halkadaki davranışları olduğu gibi kaldı.

**Sınama.** Üç kopyanın sınaması düzeltmeden önce kırmızıydı (10 m'lik karenin merkezi 3,6 m kayık). Çekirdeğin altın
dosyaları (800 + 377 sınama, etiket motoru dahil) ve dokunulan crate'lerin bütün sınamaları değişmeden geçti.

**Bu sırada bulunan, bu işten bağımsız kırmızı sınamalar.**

- `file_digest` (uygulama) ve `bands` (baskı) sınamaları bağlı katmanı CBS projesinde kuruyordu; CBS projesi bağlı
  katmanı 23 Kasım'dan beri reddediyor (ADR 9196 §2). İki sınama CAD projesine çevrildi.
- `module_features` (`gis/lineage` özelliğinin arkasında değil) ve `ifc_revisions` (saklanan BCF'de kameranın bir
  değeri 16. hanede farklı) uygulama katmanında kırmızı. İkisi de bu dalın değiştirmediği koddan, 27 Kasım'daki
  başka işlerden; dokunulmadı, sahibine bildirildi.
- `scene3d_building_tests` tam koşuda ara sıra düşüyor: iki sınama aynı geçici klasörü kullanıyor.

### 10. Komutun dışından yazan yerler kilitli katman kuralına uyar (BK-19)

Kural (CLAUDE.md §7): belge değişikliği kilitli katman kurallarına uyar. Belgenin kendi yazıcıları (`Document::remove`,
`add`, `update`) kilide bakmaz; kilide komutlar bakar. Komutun dışından, belgenin yazıcısını doğrudan çağıran yer
kuralı atlar.

**Ölçüm.** Uygulama katmanında 26 `doc.remove` çağrısı var; 24'ü bir komutun yazma adımında ve komutun denetiminden
sonra. Komutun dışından silen dört yer bulundu (§10.1). Uygulama katmanının dışında belgeye doğrudan yazan tek başka
yer plan ölçüleri aracıdır (`interaction/src/arch/plan_dimensions.rs`); o kilide kendi bakıyor.

#### 10.1 Aracın kendi işaretleri: eskisi kilitli katmandaysa yenisi çizilmez

**Bulgu.** Dört araç her çalıştığında kendi işaretlerini yeniden çizer ve önce eskilerini siler: renk planı lejandı,
kaçış yolları, gölge, vaziyet planının ölçüleri. Eskiler taşıdıkları öznitelikle bulunup doğrudan `doc.remove` ile
siliniyordu. İşaretler kilitli bir katmandaysa (kullanıcı katmanı kilitleyip başka katmanı etkin yaptıysa) kilide
rağmen siliniyor, yenileri etkin katmana çiziliyordu.

**Karar.**

- Tek yardımcı: `kentos_native_application::marks::take_away`. Dört yazıcı onu çağırır.
- Eski işaretlerden biri kilitli katmandaysa hiçbiri silinmez ve yenisi çizilmez; araç katmanın adını ve çözümü söyler
  (“Eski lejant kilitli “Lejant” katmanında; yerine yenisi çizilemez. Kilidi Katmanlar panelinden açın.”). Örnek alınan
  karar mahal kaplamasınınkidir (`cad.spaces.finish`: eski kaplama kilitli katmandaysa yenisi yazılmaz).
- Kilitli olanları bırakıp yenisini çizmek seçilmedi: planda iki takım işaret kalırdı.
- Silme, silme komutunun kendisiyle yapılır (`cad.entities.delete`'in işleyicisi): her nesne için baktığı ilişki
  kurallarına işaret için de bakılır.
- Dört araç da yazdıklarını zaten tek geri alma adımında topluyordu (`begin_group`); ret adımı geri alır.

**Kalan (BK-19).** Dört aracın kendi komutu yok: MCP, Python, eklenti ve yapay zekâ ajanı lejant, kaçış yolu, gölge ya
da vaziyet ölçüsü çizemez. Komuta çevrilmeleri (§9.2 zinciri) Aşama 2'den sonradır; komut eklemek o zaman ucuzlar.

**Sınama.** Dört sınama düzeltmeden önce kırmızıydı (işaretler kilitli katmandan silinip öbür katmana çiziliyordu):
uygulama katmanında lejant ve gölge, masaüstünde kaçış yolları aracı ve parsel aracı.

#### 10.2 Dış başvuruyu kaldırmak kilitli katmandaki yerleştirmeyi silmez

**Bulgu.** `cad.xrefs.edit`'in `detach` işlemi dış başvurunun tanımını ve çizimdeki bütün yerleştirmelerini siler
(ADR 0348). Komut yerleştirmelerin katmanına bakmıyordu: kilitli katmandaki yerleştirme de siliniyordu. Dosyada hiç
kilit denetimi yoktu.

**Karar.** Yerleştirmelerden biri kilitli katmandaysa (kendisi ya da üstündeki bir grup kilitli) kaldırma bütünüyle
reddedilir: `layer_locked`, katmanın ve başvurunun adıyla, çözümüyle. Kilitli olanı bırakıp öbürlerini silmek
olmaz: tanımı giden yerleştirme çizimde kalamaz. Denetim sürüm denetiminden sonradır (silme komutunun sırası).
Boşaltma, yeniden yükleme ve bağlama yerleştirmeyi değil tanımı değiştirir; onlara dokunulmadı.

**Sınama.** Ortak duruma bağımsız üreteçten bir durum eklendi (`xref_command_cases.py`: yerleştirme kilitli
katmanda; ret, hiçbir şey yazılmaz). Düzeltmeden önce kırmızıydı (“removed: 1”). Rust çalıştırıcısı ve Python
kanalı aynı durumdan geçiyor; yetenek sınaması yeşil (kod komutun listesinde zaten vardı: ekleme katmanı için).

#### 10.3 Yol çizimi, nesnesi kilitli katmandaysa yeniden üretilmez

**Bulgu.** `road.project.rebuild` bir çizimi yeniden üretirken onun nesnelerini siler, sonra çizim komutunu yeniden
çalıştırır. Çizim komutunun denetimi yalnız çizimin kendi katmanına bakar. Çizimin bir nesnesi elle başka bir
katmana alınmış ve o katman kilitlenmişse, `edited` ile istenen yeniden üretim onu kilide rağmen siliyordu
(`run_drawing`, doğrudan `doc.remove`).

**Karar.** Çizimin silinecek nesnelerinden biri kilitli katmandaysa çizim yeniden üretilmez: `layer_locked`, çizimin
ve katmanın adıyla. Denetim çizim komutunun kendi denetiminden sonradır; kilitli hedef katman eskisi gibi komutun
kendi sözüyle söylenir. Yalnız değişeni yazan yol (`regional`) aynı denetimden geçer: iki yol aynı cevabı verir.
Kendiliğinden yeniden üretimde ret, öbür retler gibi uyarı olur ve çizim olduğu gibi kalır.

**Sınama.** Ortak duruma bağımsız üreteçten bir durum eklendi (`road_project_cases.py`: nesne başka katmana alınır,
katman kilitlenir, `edited` ile istenir; ret, hiçbir şey yazılmaz). Düzeltmeden önce kırmızıydı (“removed: 2”). Rust
çalıştırıcısı ve Python kanalı geçiyor. Üretecin yazdığı `road.project.query.json` son basamaklarda eskimiş çıktı
(bu işten önce de; üreteç ortamının farkı): dokunulmadı.


#### 10.4 Stil pencereleri projenin kitaplığını komutla yazar

**Bulgu.** Stil yöneticisi, sembol tasarımcısı, SVG düzenleyicisi, şablonlar ve katman temizliği projenin kitaplığını
`Styles::changed` üzerinden `doc.set_styles` ile, komutun denetimlerinden geçmeden bütün olarak yazıyordu (36 yer).
Python ve ajanın yazdığı `cad.library.edit` öğe öğe çalışır ve kategori işlemi yoktur; pencereler kategori oluşturur ve
yeniden adlandırır.

**Düzeltme.** `cad.library.edit`'e `replace` işlemi: projenin kitaplığı bütün olarak (`items`, `categories`). Her öğe
dosyanın kurallarıyla (`invalid_library_item`), kategoriler dosyanın kategori kurallarıyla denetlenir; aynı kimlik iki kez
olamaz (`library_item_exists`); nesnelerin, katmanların ya da yeni öğelerin kullandığı bir öğe çıkarılamaz
(`library_item_in_use`, `remove` gibi). Çıktı eklenen, değişen ve çıkan kimlikleri söyler. `Styles::changed` projenin
bölümünü bu işlemle yazar: yazma kayıtta komutun adıyla görünür; ret söylenir, bellekteki kitaplık çizimdekine döner.
Kitaplık eskisi gibi geri alma adımı dışındadır (ADR 0092). Kitaplığım (kullanıcının dosyası) konağındır, komutun değil.

**Sınama.** Ortak durumlar 33'ten 45'e: beş yazma (yeni öğe ve sıra, değişen öğe, çıkan öğe, yeni kategori, aynısı
yazmaz) ve yedi ret (öğeler yok, kimlik iki kez, adsız öğe, kategori yolu, nesnenin, katmanın ve kalan sembolün
çizimi çıkarılmaz); üreteç `library_command_cases.py` sözleşmenin kurallarından, KentOS kodu olmadan.

**Modül ve kanal:** kitaplık bütün modüllerde ortaktır; Python (`kentos.cad.library.edit(operation="replace", …)`), MCP
ve ajan aynı işlemi katalogdan alır; eklenti `run` ve `document.write` izniyle.

#### 10.5 Renk planı lejandı kendi komutuyla: `cad.legends.colors`

- **Önce:** araç lejandı belgeye kendisi çiziyordu (`color_legend::draw`: eski lejandı silme ve yenisini yazma ayrı
  ayrı, `cad.entities.create` ile). Python, MCP ve ajan lejandı yalnız satırları kendileri hesaplayıp düz nesne
  yazarak çizebilirdi; bu, kanalın kendi hesabını yazmasıdır (CLAUDE.md, tam uyum).
- **Şimdi:** `cad.legends.colors` v1 (Malzeme lejandı'nın ailesinden). Girdi: `at`, `layerId`, `level` (yok: bütün
  mahaller), `height` (kâğıt mm; yok: 2,5; en çok 50), `expectedRevision`. Plan satırları, çizilecek nesneleri ve
  kaldırılacak eski lejandı verir; araç önizlemesini plandan alır (“Lejant: 2 satır”), tıklayınca komutu çalıştırır.
  Eski lejandın kaldırılması ve yenisi tek adımdır (“Renk planı lejandı”); eski lejandın bir nesnesi kilitli katmandaysa
  `layer_locked` ile hiçbir şey yazılmaz (§10.1'in kuralı, artık kodla).
- **Yeni kodlar:** `no_color_plan`, `no_spaces` (Mimari tablosu); kat için var olan `level_not_found`.
- **Ortak durumlar:** `fixtures/commands/v1/cad.legends.colors.json`, 24 durum; üreteci `color_legend_cases.py`
  satırları ADR 8176 §2'nin kuralıyla (adların okunuşu elle), yerleşimi §3.3'ün ölçüleriyle KentOS kodu olmadan yazar.
  Rust koşucusu ve Python'un tipli katmanı (KCAD v2 kurulumuyla) geçer. Bir beklenti bilerek bozulunca koşucu düşer.
- **Sınama:** MCP'de ajan lejandı çizer, ikincisinde eskisi `removed`'dadır, olmayan kat `level_not_found`; etkileşim
  sınamaları (araç tek adımda, MM-XXXX-LEJANT'a); masaüstü sahneleri `renk-lejant-arac`, `renk-lejant`.
- **Kalan (BK-19):** imar takımının kendi komutu (Kaçış yolları §10.6, Gölge §10.7, Parsel §10.8).

#### 10.6 Kaçış yolları kendi komutuyla: `cad.arch.escapes`

- **Önce:** araç yolları belgeye kendisi çiziyordu (`fire_marks::draw`); kanallar yolları ancak denetimin bulgularından
  kendi çizgileriyle çizebilirdi.
- **Şimdi:** `cad.arch.escapes` v1: girdi `layerId`, `level` (yok: bütün katlar), `expectedRevision`. Yollar Mevzuat
  grubunun ölçtüğü yollardır (`fire_audit::walks`); çıktı her yolun türünü, yazısını, uzunluğunu, ölçüsünü, sınırını
  ve aşıp aşmadığını verir. Eski işaretler (bütün katlarınki) ve yenileri tek adım; eski işaret kilitli katmandaysa
  `layer_locked`, hiçbir şey yazılmaz. Yolu olmayan kat bir şey çizmez, eski işaretleri yine kaldırır.
- **Ortak durumlar:** `fixtures/commands/v1/cad.arch.escapes.json`, 22 durum; üreteci `escape_marks_cases.py`
  yürüyüşü ADR 8035'in kurallarıyla (en uzak köşe 40 cm içeride, dışarı açılan kapının mahal tarafı, Ek-5/B'nin büro
  satırı, yağmurlamalı 30 m) düz çizgili çizimlerde KentOS kodu olmadan hesaplar; ok başının uçları 10⁻⁹ m içinde
  karşılaştırılır. Rust koşucusu ve Python'un tipli katmanı geçer; bozulan beklentiyi koşucu yakalar.
- **Sınama:** MCP'de ajan duvarı ve kapıyı komutla kurar, yolu çizer (“tek yön 18,44 m > 15,00 m”), ikincisinde eski
  işaretler `removed`'dadır; masaüstünün yangın sınamaları ve `kacis-yollari` sahnesinin resmi.

#### 10.7 Gölge kendi komutuyla: `cad.arch.shadows`

- **Önce:** araç gölgeyi kendi hesaplayıp belgeye yazıyordu (`shadows::draw`); kanallar ancak düz nesne çizebilirdi.
- **Şimdi:** `cad.arch.shadows` v1: girdi `day`, `month`, `hours` (0–24, bir ile yirmi dört), `zone` (yok: +3),
  `latitude`/`longitude` (koordinat sistemi binayı yerleştirmiyorsa), `layerId`, `expectedRevision`. Çıktı her saatin
  güneş azimutu ve yüksekliği, gölge alanı ve çizilip çizilmediği; yerin notları. Eski gölgeler ve yenileri tek adım;
  eski gölge kilitli katmandaysa `layer_locked`. Yeni kodlar: `no_building`, `location_missing` (`needs_input`),
  `no_shadow`.
- **Ortak durumlar:** `fixtures/commands/v1/cad.arch.shadows.json`, 28 durum; üreteci `shadow_cases.py` güneşi NOAA'nın
  genel formülleriyle (ADR 8177 §3.1), kapalı duvarlı dikdörtgen binanın gölgesinin alanını kapalı biçimde
  (`|tx|·8,20 + |ty|·10,20`) KentOS kodu olmadan hesaplar; 10⁻⁶ içinde karşılaştırılır. İlk koşu iki ayrıntıyı
  ortaya çıkardı, ikisi de kodun bilerek seçtiği kuraldır ve ADR 8177'ye yazıldı: günün sayımı (Mart'tan sonra bir
  eksik) ve binanın zemini (tavansız odanın içi de bina).
- **Sınama:** MCP'de ajan duvarı komutla kurar, yeri verilmeyince `location_missing`, verilince iki saatin güneşi
  ve alanı gelir, ikincisinde eski gölge `removed`'dadır; etkileşim sınamaları; `golge-arac`, `golge` sahneleri.

#### 10.8 Parsel kendi komutuyla: `cad.site.set`

- **Önce:** araç yaklaşma sınırını, vaziyet işaretlerini (ölçü, kot işareti, yazı) ve çıkma izdüşümlerini ayrı ayrı
  komutlarla, vaziyet planını ise ayarlara doğrudan (`set_settings`) yazıyordu; kanallar bu bileşik işi yapamıyordu.
- **Şimdi:** `cad.site.set` v1: girdi `parcel`, `edges`, `marks` (yok: true), `layerId`, `expectedRevision`. Çıktı
  parselin alanı, kat adedi, oturum alanı, ağaç sayısı, kenarların gereken ve binadaki mesafesi (dar olanı `short`),
  sınırın kimliği, çizilenler ve kaldırılan eski işaretler. Eski işaret kilitli katmandaysa `layer_locked`; mesafeler
  parselde yer bırakmıyorsa yeni `no_envelope`; kapalı olmayan çizgi var olan `not_a_parcel`.
- **Ortak durumlar:** `fixtures/commands/v1/cad.site.set.json`, 23 durum; üreteci `site_set_cases.py` dikdörtgen
  parsel ve dikdörtgen oturumda bahçe mesafelerini (PAİY 23), kat adedini (23/1-d), ağaç sayısını (23/6) ve sınırın
  alanını ADR 8032'nin kurallarıyla KentOS kodu olmadan hesaplar. Rust koşucusu ve Python'un tipli katmanı geçer;
  bozulan ağaç sayısını koşucu on bir durumda yakalar.
- **Sınama:** MCP'de ajan alanı parsel yapar (600 m², bir kat, 5 m'lik ön bahçe tutar), açık çizgi `not_a_parcel`;
  masaüstünün vaziyet sınaması (aracın Enter'ı komutla) değişmeden geçer. Yeni resim çekilmedi: araç görünüşte aynı.
- **Kalan (BK-19):** imar takımının kendi komutu (§10.9'da yapıldı).

#### 10.9 Ruhsat takımı kendi komutuyla: `cad.sheets.permit`

- **Önce:** pencere künyeyi ayarlara doğrudan yazıyor, hesap tablolarını etkileşim katmanının
  `calc_tables::ensure`'üyle (masaüstünün EK-9 form satırları geri çağrısıyla) kuruyor, paftaları
  `permit_set::execute` ile yazıyordu; hepsi masaüstünün açtığı bir grupta. Python, MCP ve ajan takımı kuramıyordu.
- **Taşınan:** hesap tabloları (`calc_tables`), tablo kurucu (`table_make`: `Look`, `new_table`, `fit`) ve mahal
  listesinin sütunları (`table_schedule::ROOM_LIST`) uygulama katmanına; etkileşim katmanı onları yeniden dışa aktarır,
  davranış değişmedi. EK-9 formunun satırları headless'a (`quality_form`): standart paketini (Python) uygulama katmanı
  çalıştırmaz; masaüstü, MCP sunucusu ve Python modülü açılışta satırları kaydeder (`form_host`, `remote_host`'un
  kalıbı). Kayıtsız programda formu taşıyan çizimin takımı `permit_tables_failed` ile reddedilir.
- **Şimdi:** `cad.sheets.permit` v1: girdi `phase`, `values` (künye), `renovation`, `building`, `expectedRevision`.
  Çıktı kâğıt, iki ölçek, paftalar (kimlik, numara, başlık), tablolar (bu kez kurulanlar `made`), kurulan nesneler,
  notlar ve eksik künye bilgileri. Plan takımı çizimin bir kopyasında kurar. Reddedecek her şey yazmadan önce sorulur:
  takımın sayfaları tablolarsız planlanır. Yeni kodlar `permit_set_empty`, `permit_set_too_large` (eskiden tabloda
  olmayan metinlerdi), `permit_tables_failed`; künyede ve çizimde olmayan değişken adı ve tadilatı olmayan çizimde tadilat
  takımı `invalid_input`. Katsız ve çizimsiz projenin retleri girdide olmayan `levels` yolunu artık göstermiyor.
- **Geri alma:** yazma komutun adımının içinde bir gruptur (`begin_group`). Pafta kitabının değişikliği grupta modelin
  adımına girer (ADR 0590); ilk denemede `run_step` tek başına bunu sağlamadı, paftalar geri alınmıyordu. Ortak durumlar
  bunu yakaladı. Pencerenin eski yolu da grupla yazıyordu; davranış korunur. Künye ayar olduğundan geri alınmaz (proje
  ayarı hiç alınmaz).
- **Ortak durumlar:** `fixtures/commands/v1/cad.sheets.permit.json`, 25 durum. Üreteci `sheets_permit_cases.py`
  sayfaları, numaraları, kimlikleri, kâğıdı ve vaziyet ölçeğini duvarların yüzlerinden, eksik künyeyi künyenin
  listesinden ADR 8037, 8038 ve 8039 §6'nın kurallarıyla KentOS kodu olmadan çıkarır. Tablo boyları yazı tipinindir,
  okunmaz: liste paftasının kâğıdı `$any`, küçük tabloların takımın kâğıdına sığdığı varsayılır. Rust koşucusu ve
  Python'un tipli katmanı geçer; bozulan pafta başlığını koşucu 15 durumda yakalar.
- **Sınama:** MCP'de ajan künyeyle takımı kurar (UP-01 … UP-04, A3; verilen Ada ve Parsel eksiklerden düşer),
  olmayan bina `building_not_found`; masaüstünün takım, kapsam, tadilat, kalite formu, doğrama listesi ve BIM ruhsatı
  sınamaları geçer. Resim çekilmedi: pencere ve paftalar görünüşte aynı.
- **BK-19 bitti:** dört aracın ve imar takımının kendi komutu var (§10.5–10.9).

### 11. Yazılan dosya platformun matematik kitaplığına bağlı olmaz (IFC ve BCF)

**Bulgu.** `ifc_revisions` sınaması (taşınan duvarın BCF'si saklanan dosyayla bayt bayt aynı mı) bu makinede
kırmızıydı: kameranın üç koordinatı on altıncı basamakta farklıydı. Neden: `kentos_ifc::bcf::camera_for` uzaklığı
`30f64.to_radians().tan()` ile hesaplıyordu, yani platformun C kitaplığının `tan`'ıyla. Bu makinede o değer
0,577 350 269 189 625 6'dır: doğru yuvarlanmış değerden (…625 7) 1 ulp aşağıda. Saklanan dosya başka bir sistemde
yazılmıştı.

Crate kendi kuralını yazıyor (`math.rs`: aşkın işlevler `libm`'den, “std yöntemleri clippy.toml ile yasak”), ama
crate'te clippy.toml yoktu. Üretim kodunda platforma bağlı beş çağrı bulundu:

| Yer | Çağrı | Nereye gidiyor |
|---|---|---|
| `bcf.rs` `camera_for` | `tan` | BCF dosyasının kamerası |
| `arch.rs` (iki yer) | `atan` | IFC dosyasına yazılan eğim açısı (döşeme, kiriş) |
| `read/facts_bodies.rs` | `hypot` | okunan modelin olguları (halka uzunluğu) |
| `read/units.rs` | `powi` | birim önekinin çarpanı |

**Karar.** Beşi de belirli olanlara bağlandı: `crate::math` (`libm`) ve, `powi` için, çarpımın kendisi. Crate'e
clippy.toml eklendi: platformun aşkın işlevleri, `powi` ve `mul_add` üretim kodunda derlenmez. Sınamaların kendi
aritmetiği serbesttir (toleransla karşılaştırır, dosyaya yazmaz).

**Sınama.** `ifc_revisions` düzeltmeden önce kırmızıydı; saklanan dosya yeniden yazılmadan yeşile döndü (`libm`'in
değeri saklanan dosyanınkiyle aynı). IFC crate'inin sınamaları (112, görüntüleyici özelliğiyle) ve uygulama
katmanının IFC, BCF ve BIM sınamaları (46) geçti; hiçbir IFC örnek dosyası değişmedi.

**Genel sonuç (BK-88'e girdi).** “Her platformda aynı bit” kuralı bugün crate başına clippy.toml ile tutuluyor ve
yedi crate'te var. Olmayan crate'lerde platformun kitaplığına giden çağrı serbest. Sayısal temel işinde bu denetim
bütün hesap crate'lerine yayılır.

### 12. Tek modüllü derlemeler derlenmiyordu (BK-89)

**Bulgu.** Uygulama katmanı her disiplini bir Cargo özelliğinin arkasında derler (`mod-arch`, `mod-map`, `mod-gis`,
`mod-road`; ADR 8054 §11): bir modülün programı çekirdeği ve o disiplini derler, öbür disiplinin komutu “bu derlemede
yok” yanıtını verir. BK-21'de dağıtım yeniden yazılırken bu derlemeler denendi ve hiçbiri derlenmedi:

| Derleme | Hata |
|---|---|
| `cargo check -p kentos-postgis` (crate tek başına) | 22 |
| `cargo check -p kentos-native-application --no-default-features` | 22 |
| aynısı, `--features mod-arch` | 14 |
| aynısı, `--features mod-map` ya da `mod-road` | 20 |
| aynısı, `--features mod-gis` | 8 |
| `cargo check -p kentos-plot --no-default-features`, `-p kentos-headless --no-default-features` | 22 |
| `kentos-headless` (`--features mod-road`) ve `kentos-mcp` (`--features mod-map`), `--no-default-features` | 20 |

Bütün çalışma alanı derlenince Cargo özellikleri birleştirir ve her modül açılır; kusur orada görünmez.
`make test-module MOD=…` da görmez: sınamaların bağımlılıkları (İşlemler) CBS'yi ve Mimari'yi açar, o derleme gerçekte
üç modüllüdür. Kaynağı dört yerdi:

- `core/sheets_set.rs` (her derlemenin dosyası) Mimari'nin kesit ve görünüş modüllerini koşulsuz anıyordu
  (`sections_edit`, `sections_query`, `elevations_query`; 19 Kasım 2026'da girdi).
- `gis/data_write.rs` (her derlemenin dosyası) yalnız CBS ile derlenen iki modülü anıyordu (`data_clash`,
  `data_text`).
- `ifc_system.rs` koşulsuz derleniyordu; kullandığı `kentos-ifc` yalnız Mimari ya da Yol ile gelir.
- Başsız konakta `package_review.rs` (Mimari) dosya adını `publish_bim`'den (Mimari ve CBS birlikte) alıyordu; iki
  yerde de CBS'siz derlemede gereksiz `mut` uyarısı vardı.

**Karar.**

- **Pafta setinin bağımlılık listesi:** yapının kesitleri ve görünüşleri Mimari'nin özelliğinin arkasındaki kendi
  işlevindedir (`architecture_views`). Mimari'siz derleme onları listelemez: o derlemede kesit çıkaran ya da yenileyen
  komut da yoktur. Doğrama listesi her derlemede kalır (belgenin kendi bilgisi). “Kimliği bir yana, nesnenin kendisi”
  tek tanımdadır (`elevations::bare`; kesitlerin listesi ona bağlandı).
- **Veri yazıcısının iki modülü** (`data_clash`, `data_text`) her derlemededir: yazıcıyı her derleme taşır ve ikisi de
  CBS'ye özgü başka bir modüle bağlı değildir. Her derlemenin taşıdığı disiplin modüllerinin listesi
  (`tests/all/module_features.rs`, `ALWAYS`) 75'ten 77'ye çıktı; liste bildirimi denetler, gerçek derlemeyi
  `make check-modules` yapar.
  - **Açık (sahibin kararı):** denemede yazıcının kendisi CBS'nin arkasına alınınca uygulama katmanı CBS'siz de
    derlendi; onu her derlemede tutan tek yer başsız konağın paketlemesidir (`headless/src/package_data.rs`: veri
    katmanlarının satırlarını pakete okur). CBS'siz bir programın veri katmanıyla ne yapacağı kararlaştırılırsa
    yazıcı ve iki modülü özelliğin arkasına geçer, liste 74'e iner.
- **`ifc_system`** IFC'nin derlendiği yerde derlenir (`mod-arch` ya da `mod-road`).
- **Paketin form dosyasının adı** paketi okuyan yerde tanımlıdır (`package_review::FORM`); yazan onu oradan alır.
  Uyarı düzeltmesinin iki satırı boy tabanındaki `agent_tools.rs`'i büyüttüğü için `with_tool_problems` kendi
  dosyasına taşındı (`agent_tools/tool_problems.rs`).
- **Kalıcı denetim:** `make check-modules` (`scripts/dev/module_builds.sh`) 17 derlemeyi tek tek yapar: `kentos-postgis`
  ve modülsüz `kentos-plot`; uygulama katmanı, başsız konak ve MCP modülsüz ve dört modülün her biriyle. Hata da uyarı
  da kırmızıdır. Derleme istediği için `make guard`'ın içinde değildir; çekirdek ile bir disiplinin arasındaki bağa
  dokunan iş onu koşar.

**Sınama.** Düzeltmeden önce ölçülen on derlemenin onu kırmızıydı (yukarıdaki tablo); denetimin öbür yedisi uygulama
katmanını aynı beş özellik kümesinden biriyle derler. Şimdi 17'si de hatasız ve uyarısız. Tam derlemede davranış
değişmedi: uygulama katmanının sınamaları (ortak durumların tamamı), başsız konak ve MCP yeşil.

**Modül ve kanal:** kullanıcıya dönük bir iş değişmedi; tablo satırı yok.

### 13. Kolu unutulan komut sessiz geçmez (BK-32)

**Bulgu (C3).** Kabuğun komut çalıştırıcısı (`App::run`) bir komutu on altı özelliğin kendi dağıtıcısına verir
(`views_command`, `calc_command`, `exchange_command`…). On birinin eşleşmesi `_ => {}` ya da `_ => Task::none()` ile
bitiyordu: özelliğin komut listesine yazılıp kolu unutulan komut hiçbir şey yapmadan, hata da vermeden geçiyordu.
“Çalışan her komutun işleyicisi var” sınaması bunu göremezdi: yalnız ana eşleşmenin son kolu “işleyicisi eksik”
diyordu. Ayrıca sınama komutları çizimsiz bir programda koşuyordu; önce çizim soran dağıtıcılar (`calc_command`:
“Hesap için önce bir çizim açın”) kollarına hiç ulaşmıyordu.

**Karar.** “İşleyicisi eksik” tek yerden söylenir (`App::no_handler`) ve on bir dağıtıcı onunla biter. Programların
sınaması her çalışan komutu iki kez koşar: çizimsiz ve örnek çizimle.

**Sınama.** `a_dispatcher_says_a_command_it_has_no_arm_for`: on bir dağıtıcının her biri, kolu olmayan bir kimlikle
çağrılınca hatayı söyler (düzeltmeden önce hiçbiri söylemiyordu), kolu olan komutta söylemez. Çalışan 1 030 komutun
hepsi iki durumda da işleyicisine ulaşıyor: bugün unutulmuş kol yok.

**Modül ve kanal:** kullanıcıya dönük bir iş değişmedi (hata yalnız programın kusurunda görünür); tablo satırı yok.

### 14. Değişiklik kümesinin iki reddi kod tablosunda yoktu (BK-54)

**Bulgu.** `cad.changeset.apply` model kapsamıyla (`modelScope`, bir paftanın görünümü) çağrılınca iki kodla reddeder:
`scope_mismatch` (görünüm kitapta yok ya da adımın kapsamı başka) ve `model_scope_command` (kapsam altında pafta,
görünüm, ayar, birim, proje ya da çıktı komutu). İkisi de kod tablosunda (`kentos_contracts::codes`) yoktu: katalog
anlamlarını ve yeniden denenip denenmeyeceğini vermiyordu, komut onları metin olarak yazıyordu, kümenin ret listesinde
de yoktular. Bir ajan bu iki koda anlamsız bir metin olarak bakıyordu.

**Düzeltme.** İki kod tablonun değişiklik kümesi bölümünde (`codes/sheets_files.rs`, `Failed`, yeniden denenmez); komut
sabitleri kullanır; kümenin ret listesi onları anar (`capabilities/gis.rs`); katalog yeniden yazıldı, fark yalnız iki
kod ve iki ret satırıdır. Ortak durumların çizimlerinde pafta kitabı olmadığı için iki kodun gerekçesi yeteneklerin
ulaşılmayan tablosundadır ve sınandıkları yeri söyler.

**Sınama.** `viewport_identity::invalid_or_conflicting_explicit_viewport_scopes_fail_before_touching_the_model` kapsam
altındaki pafta komutunun `model_scope_command` ile reddedildiğini ve iki kodun tabloda olduğunu da sınar; düzeltmeden
önce “scope_mismatch is not in the code table” diye düştü.

**Planın üçüncüsü.** Planın saydığı `drawing_inspect`'in `hatch_missing_source` ve `hatch_unassociated` kodları hata
değil, çizim denetiminin bulgu kodlarıdır; masaüstü onları kendi ad tablosunda tutar (`cad_inspection.rs`). Hata
tablosuna girmezler.

**Modül ve kanal:** komutun davranışı değişmedi, yalnız kodlarının kaydı; MCP, Python, eklenti ve ajan kodu katalogdan
okur ve artık anlamını bulur. Tablo satırı yok.

### 15. CSS renginin hsl()'i son basamağa göre yuvarlanıyordu (BK-52)

**Bulgu.** Stil okuyucusu (`kentos-services`) ve MapLibre okuyucusu `hsl()`'i ayrı formüllerle, kayan noktayla
hesaplıyordu. Tam yarıya düşen bir kanal (örneğin `hsl(0, 50%, 20%)`'nin yeşili 25,5) kayan noktanın son basamağına
göre 25 ya da 26 oluyordu. Bir ızgarada 238 500 girdinin 2 194'ünde iki okuyucu farklıydı ve kimi zaman biri, kimi zaman
öbürü yanlıştı. CSS'in 148 renk adı da iki tabloda ayrı ayrı yazılıydı (SVG çekirdeği, stil okuyucusu).

**Düzeltme.** `hsl()` metindeki ondalıklardan kesin kesirle hesaplanır (`hsl_exact`, CSS Color 4 §7.1); her kanal
255 ile çarpılıp yarım yukarı yuvarlanır. Altı ondalıktan uzun ya da üslü yazım eski kayan nokta yolundan gider.
MapLibre okuyucusu `rgb()` ve `hsl()` için stil okuyucusunu kullanır (iki okuyucunun `rgb()`'si ızgaranın hepsinde
zaten aynıydı). Ad tablosu tektir: `kentos_style_core::css::named`. SVG çekirdeğinin işlev okuyucusu, JavaScript'ten
taşınan gevşek sayı okumasıyla simgelerin saklı çıktılarına dayanak olduğu için ayrı kalır.

**Başvuru.** `fixtures/style/v1/css-colour.json`: 5 462 durum, Python'un `Fraction`'ıyla, KentOS kodu olmadan
(`scripts/fixtures/css_colour_cases.py`, `--check`). Eski hesap 33 durumda yanlıştı (örneğin `hsl(-360, 80%, 50%)`
`#e61919` veriyordu, doğrusu `#e61a1a`). İki okuyucunun sınaması da başvuruyu koşar.

**Modül ve kanal:** renk okuyucuları CBS'nin stil ve harita servisi yollarındadır; MCP, Python ve ajan stili aynı
okuyucuyla okur. Davranış değişikliği yalnız yarıya düşen HSL kanallarında, bir birim.

### 16. XML yazıcıları denetim karakterini olduğu gibi yazıyordu (BK-52)

**Bulgu.** XML yazan on dokuz yer metni kendi kopyasıyla kaçırıyordu ve davranışları farklıydı. Kimi `'`'yu kaçırmıyordu
(tek tırnaklı öznitelikte bozulur), kimi denetim karakterlerini olduğu gibi yazıyordu. XML 1.0'da U+0001 gibi bir
karakter yoktur: okuyucu bütün dosyayı reddeder. Bir katman ya da nesne adındaki görünmez bir karakter IDS, BCF,
LandXML, SLD, VRT ya da SVG dosyasını okunmaz yapıyordu.

**Düzeltme.** `kentos-codec` (bağımlılıksız yeni crate, yazıcıların altında): `escape`/`escape_into`; `& < > " '` varlık
olur, XML 1.0'ın `Char`'ında olmayan karakter (sekme, satır sonu ve satır başı dışındaki denetim karakterleri, U+FFFE,
U+FFFF) atılır. On dört kopya ona bağlandı. Kendi kuralı olan beş yazıcı kalır: GML atılanı sayar ve satır başını
`&#13;` yazar; ODS ve XLSX denetim karakterine kendi kodlarını yazar; PDF/A üst verisi yerine boşluk koyar; çalışma
kitabının bayt kaçışı kendi akışındadır.

**Sınama.** `kentos-codec`'in kendi sınamaları; IDS yazıcısında `a_control_character_is_left_out_of_the_xml` eski
gövdeyle düştü (`"Kat\u{1}1 …"`). Saklı çıktılardan yalnız dört pafta şablonunun SVG'si değişti: `&#39;` yerine
`&apos;` (aynı karakter); fark satır satır okundu.

**Modül ve kanal:** dosya yazıcıları bütün modüllerin ve kanalların ortak yoludur; davranış değişikliği yalnız
denetim karakterinde ve `'`'nun yazımında.

### 17. Sayı alanları sonsuzu ve NaN'ı sayı diye alıyordu (BK-50)

**Bulgu.** Pencerelerin sayı alanını okuyan 25 kopya dört türdü. Yedisi `str::parse::<f64>`'ün kabul ettiği `inf`,
`-inf` ve `NaN`'ı sayı diye alıyordu; bu değer hesaba girer ve sonucu bozar. Alan adıyla hata veren iki kopya virgülü
okumuyordu (`0,5` reddediliyordu; UR2-011'in Yol için düzelttiği kusur CAD'in iki penceresinde sürüyordu). Yol
tablolarında binlik gruplamanın iki yazımı vardı.

**Düzeltme.** Tek okuyucu `shell/numbers.rs`: `field_number` (boş değer yok, virgül ya da nokta ondalık, yalnız
sonlu sayı), `field_number_named` (reddi alanın adıyla söyler), `typed_number` (boş ya da yanlışta hiçbir şey).
Kopyalar onu adıyla içe aktarır; çağıran yerler değişmedi. Yol tabloları `road_dialog::grouped`'ı kullanır.

**Sınama.** `numbers::field_tests`: eski yedi kopyanın gövdesiyle `Ok(Some(inf))` verip düştü. Masaüstünün bütün
kütüphane sınamaları, Yol ve Mimari paketleri ve programlar yeşil; Kamyon filosu penceresinin resmine bakıldı.

**Modül ve kanal:** pencerelerin alanlarıdır; komutlar sayıyı kendi şemasıyla okur, değişmedi.

### 18. Sunucunun herkese açık adresi açılışta denetlenmiyordu (BK-72)

**Bulgu.** `KENTOS_PUBLIC_URL` olduğu gibi okunuyordu (`apps/api/src/config.rs`). Şemasız (`kentos.example`) ya da
bozuk bir değerle sunucu sorunsuz açılıyordu. Kurum girişinin (OpenID) hata dönüşü adresi bu değerden kurarken
`expect("public URL is a URL")` ile çöküyordu (`apps/api/src/http/auth.rs:301`); hata ilk başarısız girişte, canlıda
ortaya çıkardı.

**Düzeltme.** `config::public_url` değeri açılışta okur. Boşsa öntanımlı değer, sondaki `/` atılır, `http` ya da
`https` ve bir sunucu adı zorunludur; değilse sunucu açılmaz ve ileti ayarın adını ve bir örneği söyler. `auth.rs`'in
`expect`'i artık değişmez bir koşula dayanır.

**Sınama.** `config::tests::the_public_address_is_checked_when_the_server_starts`: öntanımlı değer, sondaki `/`, beş
yanlış değer (şemasız, boşluklu, `ftp`, sunucusuz, boş) ayarın adıyla reddedilir. Eski kod bu değerlerin hepsini kabul
ediyordu. API'nin 148 sınaması yeşil.

**Modül ve kanal:** sunucu yapılandırmasıdır; istemciler değişmez.

### 19. Dosya okuyucusunun reddi türüyle: `kentos_formats::Fault` (BK-54)

**Bulgu.** `kentos-formats`'ın dışa açık işlevlerinin 124'ü hatayı metinle verir. Çağıranlar okuyucunun her reddini tek
koda çevirir (`import_unreadable`, “dosya okunamadı ya da biçimi bozuk”). Dosyanın başka bir biçimde olması ve okuyucunun
almadığı bir kodlama bozuk dosyayla aynı kodu alıyordu. Ajan ve betik, iletiyi okumadan neyi düzelteceğini bilemiyordu.

**Karar.**
- `kentos_formats::Fault` reddi türüyle tutar:
  - `NotThisFormat`: dosya okunduğu biçimde değil (ilk baytları, kökü, içinde biçimin dosyası olmayan arşiv);
  - `Unsupported`: bu biçimde ama okuyucunun almadığı biçimde (bir kodlama, okuyucunun derinliğini aşan iç içelik);
  - `Broken`: bozuk, yarım ya da boş.
- Okuyucunun yardımcılarının metin hatası bozuk dosyanındır (`From<String>`). Metne ihtiyacı olan çağıran
  `String::from` ile iletiyi olduğu gibi alır.
- Komut kodu türden alır, iletiden değil (`file_import_gis::fault_code`). Yeni kodlar: `import_wrong_format`,
  `import_unsupported`; bozuk dosya `import_unreadable`'da kalır. İletiler değişmedi.

**İlk adım.** GeoJSON, KML ve Shapefile okuyucuları (`geojson::read`, `kml::read`, `shp::read`, `read_zip`,
`zip_layers`, `.shp`'nin başlığı) ve onları okuyan üç komut (`file.import.geojson`, `.kml`, `.shp`):
- GeoJSON: “GeoJSON değil” (nesneyle başlamayan, türü tanınmayan, türü olmayan) yanlış biçim; UTF-16 ya da UTF-8
  olmayan dosya desteklenmeyen; çözülemeyen JSON bozuk.
- KML: kökü `kml` olmayan ve içinde `.kml` olmayan KMZ yanlış biçim; 256 düzeyden derin XML desteklenmeyen.
  Çözülemeyen XML bozuk kalır: XML okuyucusu hiç XML olmayanı bozuk XML'den ayırmıyor. İlk denemede “dosya XML
  değil” yanlış biçim diye sınıflanmıştı; örnek dosya etiketi kapanmamış bir KML'di, düzeltildi.
- Shapefile: 9994 dosya kodu olmayan `.shp` ve içinde `.shp` olmayan zip yanlış biçim; başlıktan kısa dosya bozuk.
- Zip okuyucusunun kendi retleri (Zip64, şifreli, bölünmüş arşiv, açılınca çok büyük, zip bombası) metindir ve bozuk
  sayılır, bugünkü gibi. Zip kendi türünü verince desteklenmeyen ve çok büyük ayrılır. Sözcükten tür okunmaz.
- Masaüstü penceresi ve servislerin (WFS) GeoJSON okuması iletiyi olduğu gibi gösterir.

**Sınama.**
- Biçim crate'inde her ret türünün örneği türüyle sınanır: GeoJSON'un dokuz reddi, KML'in dört örnek dosyası.
- Ortak durumlar: dört durumun kodu değişti (Shapefile'sız zip, kml olmayan kök, KML'siz KMZ yanlış biçim; XML olmayan
  dosya `import_unreadable`'da kaldı). Üç yeni durum: GeoJSON olmayan dosya, UTF-16 GeoJSON, 256 düzeyden derin KML.
  UTF-16 girdisi üretecin dosya listesine yazıldı (`gis_import_ogr.py`). Rust koşucusu, yetenek sınaması ve Python'un
  tipli katmanı geçer; bütün ortak durumlar yeniden koşuldu.
- **Ortam notu:** saklı durumları QGIS 4.2.3'ün GDAL ve PROJ'u yazmıştı; o kurulum bu Mac'te yok. `uv`'nin çözdüğü
  pyproj yeniden izdüşürülen koordinatların son basamaklarını (10⁻⁹ m) başka verir; bu fark, durumların ±10⁻⁶ m
  toleransı içindedir. Saklı değerler korundu, yalnız değişen ve eklenen durumlar dosyalara yazıldı. Üretecin
  `--check`'i bu ortamda o farkı gösterir; QGIS'in Python'uyla yeniden denenmeli.

**PDF** (ikinci adım). PDF okuyucusunun türü vardı (`PdfError`), ama türü iletideki sözcükten çıkarıyordu
(`e.contains("şifreli")`, `"PDF değil"`). Artık `PdfFile::open` türü kaynağında verir: başlıksız dosya “PDF değil”,
`Encrypt`'li dosya “şifreli”, nesneleri tek tek aranınca da kataloğu bulunamayan dosya “bozuk”. İletiler aynı kaldı.
`file.import.pdf` kodlarını türden alır:
- PDF olmayan dosya `import_wrong_format`;
- şifreli PDF `import_unsupported`;
- bozuk PDF `import_unreadable`.

Örneklere kataloğu olmayan bir PDF eklendi (`katalogsuz.pdf`: başlık var, nesne yok; `pdf_cases.py`). Öbür 13 dosya
bayt bayt aynı. İki durumun kodu değişti, bir durum eklendi. Okuyucunun sınaması bozuk türü de sınar.

**Eksik tablo** (üçüncü adım). GeoPackage ve GML içe aktarması ve veri kaynakları (`load`, `load_meta`), girdinin
andığı ama dosyada olmayan tabloyu reddin iletisini `format!("“{t}” tablosu dosyada yok")` ile karşılaştırarak
buluyordu (üç tüketici, dört üretici). Artık `TableFault` (`Missing(tablo)`, `Unreadable(neden)`) türü taşır; ileti
aynı. `table_not_found` türden ve adın yerinden verilir. Üç yolun her biri bir ortak durumla sınanıyordu, hepsi geçer.

**GeoParquet** (dördüncü adım). Parquet'in açılışı türü verir: kısa ya da `PAR1` imzası olmayan dosya yanlış biçim,
şifreli (`PARE`) dosya desteklenmeyen, sığmayan altbilgi ve sütun sayısı tutmayan satır grubu bozuk. GeoParquet
okuyucusunda WKB ya da GeoArrow olmayan geometri kodlaması desteklenmeyen. `file.import.parquet` kodu türden alır. Bir
durumun kodu değişti (Parquet olmayan dosya `import_wrong_format`). `import_unsupported`'a ulaşan örnek dosya yok
(geopandas ve pyarrow şifreli ya da başka kodlamalı dosya yazmaz); gerekçesi `capabilities/unreached.rs`'te.
Sıkıştırmanın reddi (Brotli) bugünkü gibi `import_unreadable`'dır: birden çok biçimin ortak açıcısından (`compress`)
metinle gelir; o açıcı türünü verince desteklenmeyen olur.

Önceki adımda (PDF) yetenek listesi değişmiş, katalog yeniden üretilmemişti; bu adımda yazıldı (iki satır).

**Zip, sıkıştırma, FlatGeobuf, LandXML** (beşinci adım).
- `Fault` her okuyucunun altındaki bağımlılıksız `kentos-codec`'e taşındı (`kentos-formats` aynı adla yeniden dışa
  aktarır) ve dördüncü türünü aldı: `TooLarge`, kodu `import_too_large`.
- Zip okuyucusu türünü verir:
  - Zip64, bölünmüş arşiv, şifreli girdi ve okunmayan sıkıştırma yöntemi desteklenmeyen;
  - dosya sayısı, açılınca boyut ve sıkıştırma oranı sınırı (zip bombası) çok büyük;
  - öbürleri bozuk.
  KMZ'nin ve Shapefile arşivinin yolu türü korur. Saha paketi her zip retini kendi koduyla söylemeye devam eder.
- Ortak sıkıştırma açıcısında okunmayan yöntem (LZO, Brotli) desteklenmeyen. Tür Parquet'in sayfa, sütun ve satır
  kurma halkalarından GeoParquet okuyucusuna kadar taşınır. GeoArrow'un tanınmayan kodlaması desteklenmeyen.
- FlatGeobuf (`kentos-geopackage`): başı `fgb\x03fgb` olmayan dosya yanlış biçim, gerisi bozuk.
  Okuyucunun kendi küçük türü vardır (`fgb::ReadError`): crate yalnız veri sözleşmesine bağlıdır (bağımlılık kuralı);
  uygulama katmanı onu `Fault`'a çevirir.
- LandXML'in türü vardı (`LxError`); `fault()` onu `Fault`'a çevirir. `file.import.landxml` ve
  `road.alignments.import` kodu ondan alır: kökü LandXML olmayan yanlış biçim; çözülemeyen XML ve sayı bozuk; çok derin
  XML desteklenmeyen.
- Durumlar:
  - Shapefile'a şifreli zip (`import_unsupported`) ve zip bombası (`import_too_large`; 20 MiB sıfır, oran 1028)
    eklendi. Dosyaları üretecin listesinde; iletideki baytları üreteç Python'un `zipfile`'ıyla okur.
  - GeoParquet'e altbilgisi sığmayan dosya eklendi (`import_unreadable`); Brotli `import_unsupported` oldu.
  - FlatGeobuf'un ve iki LandXML komutunun “bu biçim değil” durumu `import_wrong_format` oldu; aks içe aktarmasına bozuk
    XML durumu eklendi.
  - Saklı dosyalar korunup yalnız değişen ve yeni durumlar yazıldı. Ortak açıcının sınaması her yöntemin türünü sınar.

**Bilerek tek kodda kalan.**
- **Raster komutları:** çizimde zaten duran bir rasterin dosyasını açar. Okunmayan dosya eklendikten sonra değişmiş
  ya da bozulmuştur; `import_unreadable` doğru tek koddur.
- **Çok boyutlu ağ kaynakları ve GNSS dosyaları:** kendi kodlarıyla söylenir (`mesh_source_unreadable`, ölçü
  arşivinin kodları).
- **CSV:** “başka biçim” durumu yok; ayrılmış metin her zaman okunur ya da bozuktur.
- **DXF, DWG ve blok kitaplığı:** CAD'in kendi kodlarını zaten verir (`unsupported_cad_format`, `_version`,
  `cad_file_too_large`).

### 20. İki PostgreSQL sürücüsü tek parola bulucusundan ve tek oturumla bağlanır (BK-52)

**Bulgu.** Bağlı katmanın sürücüsü (`kentos-postgis`) parolayı cihazın bağlantı deposundan kendisi arıyordu
(`connections::password_for`); veri katmanının sürücüsü (`kentos-data-postgis`) konağın kaydettiği bulucuya soruyordu
(`kentos_data::secrets`). Masaüstü bulucuyu aynı depoya bağlamıştı; Python ve MCP sürücüleri kaydediyor ama bulucuyu
kaydetmiyordu. Bu yüzden orada veri katmanı masaüstünün kaydettiği parolayı bulamıyor, yalnız `PGPASSWORD`'e
bakıyordu. 29 Kasım'daki okumada “iki ayrı cihaz deposu” diye yazılan şey, aynı depoya giden iki yoldu. Ayrıca veri
sürücüsü her bağlantıyı `DateStyle 'ISO, YMD'`, `standard_conforming_strings`, `extra_float_digits 3` ile kuruyordu;
bağlı katmanınki hiçbirini kurmuyordu. Tarih stili ISO olmayan bir sunucuda bağlı katmanın metin olarak okuduğu tarih
o sunucunun yazımıyla geliyordu. Ölçüm, 30 Kasım 2026, PostGIS 18: `SQL, DMY`'de `timestamptz::text` “01/06/2024
10:00:00 UTC”, `ISO, YMD`'de “2024-06-01 10:00:00+00”.

**Karar.**

- **Tek bulucu:** cihazın deposu kendini sürücülerin bulucusu olarak kaydeder
  (`kentos_postgis::connections::register_secrets`). Arama sırası oturumun parolası, cihazın kayıtlı bağlantısı,
  `PGPASSWORD`, `~/.pgpass`. Masaüstü, Python ve MCP onu açılışta çağırır; bağlı katmanın bağlantısı sormadan önce de
  çağırır. İlk kayıt kalır: konağın kendi bulucusu ya da bir sınamanınki varsa her sürücü onu sorar. Kullanıcı verisi
  taşınmadı: depo tektir ve yerinde kalır.
- **Tek oturum:** bağlı katmanın bağlantısı veri sürücüsünün ayarlarıyla ve adıyla kurulur (`spell::SESSION`,
  `spell::APPLICATION`). Ulaşılamayan bağlantının dili bağlantı formunun dilidir, değişmedi.
- **Tablo okuması bilerek ayrı kalır (ölçüldü, 30 Kasım 2026).** Aynı tablo iki sürücüyle okundu: 25 sütun türü ve
  sekiz satır; uç değerler, NULL'lar, eğri ve boş geometriler, Z ve M. Veri sürücüsünün değerleri bağlı katmanın değer
  modeline anlamıyla çevrildi (evet ya da hayır 1 ya da 0, metin benzeri her değer metni). Sonuç:
  - geometriler bayt bayt aynı;
  - 25 sütunun 21'i her satırda aynı (ondalık, tarih, aralık, JSON, dizi, ağ adresi, alan türü, NaN ve −0 dahil);
  - dört tür farklı. `real`: bağlı katman saklı tek duyarlıklı sayıyı tam okur (0,1 → 0.10000000149011612), veri
    sürücüsü en kısa ondalığını (0.1). `timestamp` ve `timestamptz`: veri sürücüsü tarih ile saatin arasına `T` koyar.
    `oid`: bağlı katmanda metin, veri sürücüsünde tam sayı;
  - bu yüzden revizyon özeti değişir. Her satırın tabanı (yazmanın denetlendiği özet) de bu değerlerden çıkar: geçişten
    sonra her yazma “başkası değiştirdi” diye reddedilirdi;
  - coğrafya tablosu alanla okununca satırlar ayrışır. Bağlı katmanın alanı boylam ve enlem üzerindeki düz kutudur
    (katmana giren satırlar); veri sürücüsününki coğrafyanın kendi `&&`'ıdır (görünüme getirilecek kutu, daha geniş).
    20–40 D, 30–40 K kutusunda biri 1 satır, öbürü 3 satır verdi.

  Düzenleme de satırları tablonun kilidi altında, kendi işleminde yeniden okur. Veri sürücüsü havuzdan aldığı
  bağlantıda kendi salt okunur işlemini açar; o işleme giremez. Özeti aynı tutacak çeviri (`real` türüne göre, `T`'nin
  geri alınması, `oid`) ve ayrı kutu kuralı kod kazandırmaz, iki sürücü arasında yeni bir bağ kurar. İki okuma ayrı
  kalır; ortak olanlar SQL yazımı, parola bulucusu ve oturumdur. Sınama farkları sabitler: biri değişirse söyler.

**Sınama.** Tek bulucunun birim sınaması: oturumun parolası veri sürücülerinin bulucusundan bulunur, unutulunca
bulunmaz. Gerçek PostGIS'te (geçici kap, 30 Kasım 2026) veri sürücüsünün uygunluk takımı ve uygulamanın PostGIS
durumları yeşil. Bağlı katmanın 28 durumundan 27'si geçti. Düşen durum önceden de düşüyordu ve ağdan gelir: bu
makinenin yönlendiricisi `.invalid` adlarını çözer, RFC 6761'e aykırıdır; bu yüzden “Host” yerine “Refused” gelir.
Değerler ve revizyonlar oturum ayarıyla değişmedi. İki sürücünün okuması aynı tabloda yan yana
(`crates/native/postgis/tests/all/driver_values.rs`, kabul betiğinin geçici veritabanında): dört farklı tür, aynı
geometriler, coğrafya kutusunun satırları.

## Modül ve kanal tablosu

| İş | Mimari | Harita | Yol | CBS | MCP | Python | Eklenti | Yapay zekâ ajanı |
|---|---|---|---|---|---|---|---|---|
| İmar takımı (BK-10, BK-19 §10.9) | var: Mimari › Proje ▾ › Ruhsat takımı (`arch.permitSet`) | yok: Mimari'nin işi | yok: aynı | yok: aynı | var: `cad.sheets.permit` | var: `kentos.cad.sheets.permit` | var: `run`, `document.write` izniyle | var: aynı komut (künyenin değerlerini değiştirir: `destructiveHint`) |
| İfade ve süzgeç sınırları (BK-14) | var | var | var | var | var: aynı ayrıştırıcı | var: aynı ayrıştırıcı | var: aynı ayrıştırıcı | var: aynı ayrıştırıcı |
| DXF içe aktar (BK-15, §3.1) | var | var | var | var | var: `file.import.dxf` | var: `kentos.cad.file.import_.dxf` | yok: dosya işleri eklentiye kapalı | var: aynı komut |
| Servisten veri al, WFS (BK-15, §3.2) | yok: servis katmanı türü yok | var | var | var | var: `cad.layers.service` | var: `kentos.cad.layers.service` | var: `run`, `document.write` izniyle | var: aynı komut |
| Nokta bulutu işlem araçlarının yazdığı LAS (BK-15, §3.3) | yok: araçlar profilinde yok | var | var | var | var: `cad.processing.run` | var: `kentos.cad.processing.run` | var: `run`, `document.write` izniyle | var: aynı komut |
| GeoPackage sorgu katmanı (BK-15, §3.4) | yok: veri katmanı türü yok | var | var | var | var: `cad.layers.data`, `cad.layers.rows` | var: `kentos.cad.layers.data` | var: `run`, okuma ve yazma izinleriyle | var: aynı komut |
| MapLibre stilinden görünüş al (BK-15, §3.5) | yok: stil içe alma yalnız CBS'de (ADR 9316) | yok | yok | var | var: `file.import.maplibre` | var: `kentos.cad.file.import_.maplibre` | yok: dosya işleri eklentiye kapalı | var: aynı komut |
| İlişkiler'in Kaydet'i (BK-11) | yok: veri katmanı türü yok | var | yok: profilinde yok | var | var: `cad.relations.edit`; birden çoğu `cad.changeset.apply` | var: `kentos.cad.relations.edit` | var: `run`, `document.write` izniyle | var: aynı komut |
| Birleşik görünümler'in Kaydet'i (BK-11) | yok: veri katmanı türü yok | var | yok: profilinde yok | var | var: `cad.joins.edit`; birden çoğu `cad.changeset.apply` | var: `kentos.cad.joins.edit` | var: `run`, `document.write` izniyle | var: aynı komut |
| Olay bağları'nın Kaydet'i (BK-11) | yok: profilinde yok | var | var | var | var: `cad.linearref.define`; birden çoğu `cad.changeset.apply` | var: `kentos.cad.linearref.define` | var: `run`, `document.write` izniyle | var: aynı komut |
| Kılavuz stilleri'nin Kaydet'i (BK-11) | var | var | var | yok: profilinde yok (CAD açıklaması) | var: `cad.styles.edit`; birden çoğu `cad.changeset.apply` | var: `kentos.cad.styles.edit` | var: `run`, `document.write` izniyle | var: aynı komut |
| Aktarım pencerelerinin arka plan yanıtı (BK-12) | var | var | var | var | yok: pencere yok, komut cevabıyla döner | yok: aynı | yok: aynı | yok: aynı |
| IFC revizyonlarını karşılaştır'ın yanıtı (BK-12) | var | yok: Mimari'nin işi | yok | yok | yok: pencere yok, `cad.ifc.compare` cevabıyla döner | yok: aynı | yok: aynı | yok: aynı |
| BCF sorunları'nın okuması (BK-13) | var | yok: Mimari'nin işi | yok | yok | yok: pencere yok, `cad.bcf.read` cevabıyla döner | yok: aynı | yok: aynı | yok: aynı |
| Formlar'ın bu aygıtta tutulan taslağı (BK-13) | yok: profilinde yok | var | yok: profilinde yok | var | yok: taslak pencerenindir; kanal formu `cad.forms.edit` ile yazar | yok: aynı | yok: aynı | yok: aynı |
| Kütle (`tool.mass`) ve kütlenin düzenlenmesi (BK-16) | var | yok: Mimari'nin işi | yok | yok | var: `cad.masses.create`, `cad.arch.edit` | var: `kentos.cad.masses.create` | var: `run`, `document.write` izniyle | var: aynı komut |
| Çizime yazılan sayılar ve nokta-alan kararı (BK-17) | var | var | var | var | var: aynı çekirdek işlevi | var: aynı | var: aynı | var: aynı |
| Renk planı lejandı (BK-19, §10.5) | var | yok: mahal ve program Mimari'nin | yok: aynı | yok: aynı | var: `cad.legends.colors` | var: `kentos.cad.legends.colors` | var: `run`, `document.write` izniyle | var: aynı komut (var olanı kaldırır: `destructiveHint`) |
| Kaçış yolları (BK-19, §10.6) | var | yok: yangın kuralları Mimari'nin | yok: aynı | yok: aynı | var: `cad.arch.escapes` | var: `kentos.cad.arch.escapes` | var: `run`, `document.write` izniyle | var: aynı komut (eski işaretleri kaldırır: `destructiveHint`) |
| Gölge (BK-19, §10.7) | var | yok: bina modeli Mimari'nin | yok: aynı | yok: aynı | var: `cad.arch.shadows` | var: `kentos.cad.arch.shadows` | var: `run`, `document.write` izniyle | var: aynı komut (eski gölgeleri kaldırır: `destructiveHint`) |
| Parsel ve vaziyet işaretleri (BK-19, §10.8) | var | yok: vaziyet planı Mimari'nin | yok: aynı | yok: aynı | var: `cad.site.set` | var: `kentos.cad.site.set` | var: `run`, `document.write` izniyle | var: aynı komut (eski işaretleri kaldırır: `destructiveHint`) |
| Dış başvuruyu kaldır (BK-19, §10.2) | var | var | var | yok: profilinde yok (CAD dış başvurusu) | var: `cad.xrefs.edit` | var: `kentos.cad.xrefs.edit` | var: `run`, `document.write` izniyle | var: aynı komut |
| Yol çizimlerini yeniden üret (BK-19, §10.3) | yok: Yol'un işi | yok | var | yok | var: `road.project.rebuild` | var: `kentos.cad.road.project.rebuild` | var: `run`, `document.write` izniyle | var: aynı komut |
| IFC yazımı ve BCF sorunları (§11) | var | yok: Mimari'nin işi | yok | yok | var: `file.export.ifc`, `cad.bcf.write` | var: aynı komutlar | yok: dosya işleri eklentiye kapalı | var: aynı komut |

Düzeltmeler hiçbir hücreyi değiştirmedi. İfade dili her modülde ve her kanalda aynı crate'ten (`kentos-expression`)
derlenir; sınır hepsinde aynıdır. BK-15'in düzeltmeleri komutların altındaki okuyucu, yazıcı ve sürücüdedir: her kanal
aynı komutu çağırdığı için aynı sonucu alır.

Kaynak: modüller `catalog/v1/modules.json`, Python ve MCP adları `docs/cad/manifest.json`, eklentinin kuralı kılavuz
§9.2. BK-15 için koşulan kanal sınaması: ortak durumlar Rust koşucusunda (`file.import.maplibre`) ve Python
koşucusunda (`file.import.maplibre`, `cad.layers.data`, `cad.layers.rows`, `file.import.dxf`) geçti. MCP'nin ve
eklentinin kendi sınamaları bu dilimde koşulmadı: aynı işleyiciyi çağırırlar, sözleşmeleri değişmedi.

BK-11 kanalların yapabildiğini değiştirmedi: çok düzenlemeyi tek değişiklik olarak yazmak onlarda `cad.changeset.apply`
ile zaten vardı; masaüstünün pencereleri artık aynı komutu kullanıyor. Koşulan sınamalar pencerelerinkidir (masaüstü,
209 sınama: dört pencere, form akışı ve çapraz süzgeçler).
