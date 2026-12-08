# İşlem araçları (İşlemler)

KentOS'un toplu işlem çatısıdır: çok nesneye bir kez ayarlanıp uygulanan işler, veri olarak tanımlanır. Pencere, araç
kutusu, komut satırı, geçmiş, modeller, toplu çalıştırma ve otomasyon kanalları aynı aracı çalıştırır. Bu belge
mimariyi, dizin yapısını ve yeni araç yazma tarifini anlatır. Kod ile bu belge çelişirse önce kodu doğrulayın, sonra
belgeyi güncelleyin.

Güncelleme: 8 Aralık 2026 (plan/bakim.md BK-99).

---

## 1. Çizim aracı ile işlem aracı arasındaki fark

| | Çizim aracı | İşlem aracı |
|---|---|---|
| Kullanım | Etkileşimli: tıkla, sürükle, yaz | Toplu: bir kez ayarla, çok nesneye uygula |
| Girdi | İmleç, kenet, komut satırı | Tanımlı parametreler (pencere, model, komut girdisi) |
| Belgeye dokunur mu | Komutla yazar | **Hayır.** Değişiklik kümesi (`ChangeSet`) döndürür; çalıştırıcı yazar |
| Nerede çalışır | Arayüz iş parçacığında | Arayüz iş parçacığı, arka plan iş parçacığı, KentOS sunucusu |
| Arayüz | Katalogdan üretilen düğme, istem, seçenekler | Tanımdan üretilen pencere, araç kutusu, komut |

Örnekler: köşe noktalarını numaralandırmak, kenar uzunluklarını yazmak, bir katmandaki bütün parsellerin alanını
özniteliğe yazmak, çizgileri sadeleştirmek, rasterle analiz, ağda en kısa yol.

## 2. İlkeler

1. **Bildirimsel tanım.** Bir araç ne yaptığını, hangi parametreleri aldığını, hangilerinin zorunlu olduğunu,
   varsayılanlarını, sınırlarını, çıktılarını ve nerede çalışabileceğini bir değer olarak söyler (`Tool`). Pencere, araç
   kutusu, komut satırı takma adları, geçmiş ve modeller bu tanımdan üretilir.
2. **Saf çalışma.** Aracın `run`'ı belgeyi değiştirmez; `RunResult` (içinde `ChangeSet`) döndürür. Böylece araç
   sınanabilir, zincirlenebilir, tek adımda geri alınabilir ve başka bir iş parçacığına ya da sunucuya taşınabilir.
3. **Kullanıcı dili.** Etiket, açıklama, yardım, hata ve özet metinleri Türkçedir ve kullanıcıya yöneliktir. Kimlikler ve
   kod İngilizcedir.
4. **Katman bağımlılığı.** `kentos-processing` saf Rust'tır: arayüz, GPU, eşzamansız çalışma zamanı ve ağ bilmez
   (`scripts/arch/deps.mjs`). Masaüstü, başsız konak (`kentos`, MCP) ve sunucu aynı crate'i çağırır.
5. **Geometri çekirdektedir.** Hesap `crates/shared/geometry-core`'dadır (ADR 0008); araç dosyasında metin, sayaç,
   süzgeç ve akış kalır. Sayılar sayısal temelden gelir (ADR 9403).

## 3. Dizin yapısı

```
crates/native/processing/src/         kentos-processing
  types.rs           Sözleşme: Tool, ParamDef, ParamKind, Values, Resolved, RunContext, RunResult, ChangeSet, Feedback, Target
  parameters.rs      Varsayılanlar, görünürlük, doğrulama (kullanıcı iletili), kayıtlı değerleri güvenle geri yükleme
  values.rs          Biçimli parametre değerlerinin JSON'u (kapsam, katman, nokta)
  features.rs        Nesne kapsamını çözme (seçili, görünen, tümü, katman, kimlikler) ve “12 kapalı alan” özetleri
  source_inputs.rs   Bağlı katmanın bütün tablosunu kaynağından okuyan girdiler (ADR 0592)
  categories.rs      Araç kutusunun kategori ağacı
  registry.rs        Bütün araçlar ve modeller: kimlikle, kategoriyle, Türkçe katlamalı arama, takma adlar
  modules.rs         Her aracın hangi modülde sunulduğu (ADR 9310, CLAUDE.md §25 kural 2)
  runner.rs          Runner: doğrula → çöz (prepare) → hesapla (compute) → tek geri alma adımıyla yaz (finish) → geçmiş
  writes.rs          Öznitelik yazmalarının katman alanlarına uyması (ADR 0199 §1, 0200 §3)
  geometry.rs        Çalıştırmanın geometri deposu ve araçların sorduğu geometri (RunGeometry)
  expression.rs      Nesneler üstünde ifade değerlendirme ve pencerenin tek satırlık önizlemesi
  model.rs           Modellerin veri yapısı, tür uyumu, sıralama ve denetim
  model_runner.rs    Modeli çalıştırma, modeli araç biçimine koyma (model_as_tool)
  model_edit.rs      Model taslağını düzenleme (tasarımcının işlemleri, saf)
  designer.rs        Model tasarımcısının sözleri ve kuralları, pencereden ayrı
  command.rs         cad.processing.tools, .run ve .batch komutlarının araçlara bağlandığı yer (ADR 0508)
  batch_table.rs     Toplu çalıştırmanın tablosu (ADR 0529)
  record.rs          Çalıştırmanın kaydı ve yeniden çalıştırınca karşılaşacakları (ADR 0529 §2, 0593 §3)
  external.rs        Eklentinin eklediği araçlar (`tools/<id>.tool.json`, ADR 8057 §7)
  files.rs, local_files.rs, staged.rs   Konağın dosyaları; sonucun yanına yazılıp bütünken yerine konması
  builtin/           Yerleşik araçlar ve modeller; her aile bir klasör (§11)
crates/native/processing/tests/       Bütünleşik sınamalar; cases.rs fixtures/processing/v1'i oynatır

apps/desktop/src/gis/processing/      Masaüstünün İşlemler'i
  mod.rs             Komutlar (processing.run.<id>, processing.model.<id>), pencerenin açılışı
  dialog.rs, plan.rs, fields.rs, window.rs   Tanımdan üretilen pencere ve kuralları
  panel.rs           Sağ dokun İşlemler sekmesi: Araçlar (kategori ağacı, Modeller dalı, arama) ve Geçmiş
  background.rs      Arka plan iş parçacığında çalıştırma (ADR 0124, 0125)
  server.rs          KentOS sunucusunda çalıştırma (ADR 0559 §5)
  batch.rs           Toplu çalıştır (ADR 0529)
  apart.rs           Ayrı pencerede aç (ADR 8060)
  sink.rs            Sonucun GeoPackage'a ya da veritabanına yazılması (ADR 0593)
  memory.rs          islemler.json: son değerler, çalışma yeri seçimleri, kullanıcının modelleri
  designer/          Model tasarımcısı (ADR 0116)
```

## 4. Sözleşme

### 4.1 Araç

Her yerleşik araç kendi dosyasında bir `tool()` işlevidir; `builtin::tools()` hepsini sırasıyla verir.

```rust
Tool {
    id: "points.numberVertices".into(),          // alan.eylem, İngilizce, değişmez
    label: "Köşe noktalarını numarala".into(),   // pencere başlığı, araç kutusu, geri alma adımının adı
    category: "points".into(),                   // categories.rs kimliği
    modules: …,                                  // modules.rs'in PLACED tablosundan
    description: "Tek cümle: ne yapar.".into(),
    help: Some("Paragraflar boş satırla ayrılır.".into()),
    keywords: vec!["numara".into(), …],          // arama
    aliases: vec!["KOSENUMARA".into(), …],       // komut satırı
    icon: Some("numberVertices".into()),         // apps/desktop/src/shell/icons.rs
    parameters: vec![ParamDef::new(…), …],
    outputs: vec![OutputDef { … }],
    targets: vec![Target::Client, Target::Worker],   // tercih sırasıyla
    validate: Some(…),                           // parametreler arası denetim
    preview: Some(…),                            // pencerede canlı önizleme
    run: Some(run),                              // fn(&Resolved, &RunContext, &mut dyn Feedback) -> RunResult
}
```

- `summary` geçmişte, günlükte ve pencerenin alt çubuğunda görünen tek satırdır: “68 nesnede 126 köşe numaralandı:
  P00001 – P00126.”
- Modelde `run` yoktur; adımları tek tek çalışır.

### 4.2 Parametre türleri

| Tür (`ParamKind`) | Değer (JSON) | `run`'da değer (`Resolved`) | Seçenekler |
|---|---|---|---|
| `Features` | `{ scope: 'selection' \| 'visible' \| 'all' }`, `{ scope: 'layer', layerId }`, `{ scope: 'ids', ids }` | `FeatureSet { entities, description, layer_id }` (`layer_id`: katman kapsamında seçilen katman) | `kinds` (uygun nesne türleri), `scopes` (sunulan kapsamlar), `writes` (araç bu nesneleri değiştirir), `allow_empty` (boş girdi reddedilmez; yazılan böyle bir girdi grup ya da kilitli katman olamaz, eklenenler ona yazılır; ADR 0216 §3) |
| `Number` | sayı | aynı | `min`, `max`, `integer`, `unit` |
| `Text` | metin | aynı | `placeholder`, `max_length`, `allow_empty` |
| `Boolean` | evet/hayır | aynı | — |
| `Choice` | seçeneğin değeri | aynı | `options` (`EnumOption`: değer, etiket, ipucu) |
| `Layer` | `{ layerId }` ya da `{ newName }` | `TargetLayer { id, name, is_new }` | `new_layer_style`, `above`, `below` |
| `Point` | nokta ya da `null` | aynı | — |
| `Expression` | ifade metni | derlenmiş ifade (isteğe bağlı ve boşsa yok) | `returns` (koşul ya da değer), `of` (okuduğu `features` parametresi), `placeholder` |
| `Field` | alan adı (`multiple`: virgülle ayrılmış adlar) | aynı (kırpılmış) | `of` (alanları sunulan `features` ya da `file` parametresi; bir liste ise görünen ilki), `allow_new` (yeni alan adı yazılabilir), `multiple` (liste adları işaretler) |
| `File` | `{ name, path, rows }` ya da `null` | aynı | `accept` (sunulan uzantılar). Dosya seçilince Tablo ekle'nin okuyucusuyla okunur (ilk sayfa, ilk satır sütun adları; ADR 0200 §7); son değerlerde yalnız yolu kalır, pencere yeniden açılınca dosya yolundan okunur. Model girdisi olamaz, model adımında seçilmez |
| `RasterValues` | `{ "<raster adı>": sayı ya da metin }` | aynı | `of` (rasterleri satır olan `features` parametresi; adlar Raster hesaplayıcı'nınki), `cell` (sayı ya da metin), `min`, `max`, `placeholder`. Pencere girdinin rasterlerini sırasıyla satır satır gösterir; girdide olmayan adlar soluk, × ile silinir; model adımında ad eklenir. Yazılmayan satırın anlamı aracındır (ADR 0237 §9). Model girdisi olamaz |
| `RasterPairs` | `[[a, b, v]]` (v 9 … 2 a b'den v kat önemli, 1 eşit, −2 … −9 b a'dan) | aynı | `of`. Pencere her raster çiftine 17 seçenekli bir liste gösterir (ADR 0237 §9). Model girdisi olamaz |
| `FieldMap` | `[{ target, source, default }]` (Alan eşleme; boş liste: anahtardan başka bütün sütunlar kendi adlarıyla) | aynı | `target` (yazılan `features` parametresi: hedef alanların listesi), `source` (sütunları sunan parametreler; görünen ilki), `key` (kaynağın anahtarını adlandıran `field` parametreleri; adı olan ilki, Aynı adlarla doldur onu atlar). Pencere satır satır: Hedef alan (yazılır ya da seçilir), Kaynak alan ya da “(yok)”, Varsayılan, ×; Satır ekle, Aynı adlarla doldur; sorunlu satır uyarı rengiyle (boş ya da yinelenen hedef, kaynakta olmayan sütun). Çalıştırma boş ya da yinelenen hedefle, 64 karakterden uzun ya da köşeli parantezli adla başlamaz (ADR 0216 §2). Model girdisi olamaz |
| `Layers` | katman kimliklerinin listesi | `LayerSet { id, name, entities }` listesi (`Resolved::layer_sets`) | `min` (en az işaretli katman). Pencerede Girdi'de katmanlar (grupları değil) ağacın sırasıyla, yollarıyla ve nesne sayılarıyla onay kutulu bir liste; kilitli olan soluk ve kilitli. Çalıştırıcı listeyi ağacın sırasıyla katman katman çözer: süzgecin dışarıda bıraktıkları ve kilitli katmanın nesneleri alınmaz (söylenir), olmayan katman “seçilen katman artık yok”, nesnesiz liste “seçilen katmanlarda uygun nesne yok”tur (ADR 0217 §7). Model girdisi olamaz |

Bunlardan başka: `SaveFile` (sonucun yazılacağı yol ya da girdinin yanı, ADR 0207 §7), `Network` (projenin ağı ve maliyeti,
ADR 0209 §10), `AddressSource` (adreslerin arandığı yer, ADR 0229 §11). Türlerin tanımı `kentos_processing::types::ParamKind`'dadır.

Ortak alanlar (`ParamDef`): `name` (değer anahtarı), `label`, `description`, `optional`, `advanced` ("Gelişmiş ayarlar"
altında), `visible_when` (yalnızca koşul sağlanınca gösterilir ve denetlenir), `default` (sabit ya da `DefaultValue` ile
proje ayarından; ör. ondalık basamak).

- **Zorunluluk:** parametreler varsayılan olarak zorunludur. `optional` olan boş (`null`) bırakılabilir ve pencerede "isteğe bağlı" yazar. Metinde boş değer ayrıca `allow_empty` ister (boş önek gibi).
- **Nesne türü süzgeci:** `features` değeri isteğe bağlı `kinds` taşır. Kapsamda aracın alabildiği iki ya da daha çok tür varsa pencere her tür için sayılı bir düğme gösterir ("Kapalı alan 118"); kullanıcı bu çalıştırmada yalnızca bazı türleri alabilir (örneğin yalnızca kapalı alanların kenarlarını yazmak). Hiç tür kalmazsa araç çalışmaz.
- **Kapsamlar:** "Seçili" seçimdeki nesneler; "Görünen" kutusu ekrandaki görünür alanla kesişen, görünür katmanlardaki nesneler (yardımcı çizgiler hariç; kutu testini görünümün geometri deposu yapar); "Tümü" görünür katmanlardaki bütün nesneler; "Katman" bir katman ya da grubun altındaki bütün katmanlar (gizli olsa bile); "ids" modellerde önceki adımın çıktısıdır ve pencerede sunulmaz. "source" bağlı katmanın bütün tablosunu kaynağından okur, çizimin tuttuğu kısmını değil (ADR 0592 §1). `kinds` dışındaki nesneler sessizce elenir; pencere ne kadar nesne okunacağını canlı gösterir.
- **Boş girdi:** zorunlu bir `features` parametresi hiç nesneye çözülmezse çalıştırıcı aracı çalıştırmaz ve alanın altına yönlendiren bir mesaj yazar ("Önce nesneleri seçin ya da kapsamı değiştirin"). Model içinde (`ids`) boş çıktı hata değildir.
- **Değiştirilen girdi (`writes`):** araç girdisinin nesnelerini değiştiriyorsa (Öznitelik hesapla) kilitli katmandaki nesneler girdiye alınmaz ve çalıştırma başında söylenir: "“Nesneler”: 1 nesne kilitli katmanda olduğu için işleme alınmadı." Özet, çıktılar ve modelin sonraki adımı yalnız yazılanı sayar. Nesnelerin hepsi kilitliyse araç çalışmaz: "“Nesneler”: seçili nesnelerin hepsi kilitli katmanda. Kilidi Katmanlar panelinden açın." (kapsamın sözüyle: görünen alandaki, görünen katmanlardaki, bu katmandaki). Uygulamadaki kilitli katman atlaması güvenlik ağı olarak kalır.
- **Hedef katman:** `{ newName }` aynı adlı bir katman varsa onu kullanır (araç ikinci kez çalışınca aynı "Köşe noktaları" katmanına yazar); adlar kırpılmış ve Türkçe harfler katlanarak karşılaştırılır ("kose noktalari" = "Köşe noktaları"), pencere de "(mevcut)" demeyi bu kuralla, var olan katmanın adıyla söyler. Yoksa katman yalnızca araç gerçekten ona yazarsa oluşturulur. Kilitli katman seçilemez; kilitli katmana düşen değişiklikler atlanır ve sayısı bildirilir.

### 4.3 Çalışma bağlamı ve değişiklik kümesi

`run`, çözülmüş değerleri (`Resolved`: girilen değerler, `FeatureSet`'ler, hedef katmanlar, derlenmiş ifadeler), çalışma
bağlamını ve geri bildirimi alır:

- `RunContext`: aracın kimliği, salt okunur belge (`doc`), birimler ve proje varsayılanları (`units`), çalıştırma
  başındaki seçim, çalıştırmanın geometrisi (`geometry`), başka katmanlara bakan ifadelerin dünyası (`world`), raster
  analiz ortamı (`environment`) ve eklentinin ifade çağrıları.
- `Feedback`: `progress`, `info`, `warn`, `canceled`; konağın dosyaları (`files`) ve adres kaynakları (`addresses`).
- `RunResult`: `changes` (`ChangeSet`: eklenen, değişen, silinen), `select` (çalıştırmadan sonraki seçim), `outputs`,
  `summary`, `refused` (araç reddeder: çizim değişmez, ileti olduğu gibi), `layers` (aracın açtığı katmanlar ve gruplar),
  `above`, `like` (yeni katmanın görünüşünü ve alanlarını aldığı katman), `fields`, `grids` (rasterin okunan ve yazılan
  ızgaraları), `warning`.

Kurallar:

- Uzun döngülerde `feedback.canceled()` denetlenir. Durdurulan çalıştırmanın değişiklikleri uygulanmaz.
- `ctx.units` kâğıt ölçüsünü dünyaya çevirir: 2 mm yazı, 1:1000'de 2 m'dir.
- Araç yeni nesneyi hedef katmanın kimliğiyle üretir; yeni katman o anda henüz yoktur, çalıştırıcı uygularken kurar.
- **Seçim üreten araçlar** (İfadeyle seç) belgeyi değiştirmez, `select` döndürür; çalıştırıcı seçimi uygular. Geri
  alınacak bir şey yoktur. Mevcut seçimle birleştirme (ekle, çıkar, içinde ara) aracın işidir, `ctx.selection` ile yapılır.
- **Geometri çekirdekten gelir** (`ctx.geometry`): çalıştırma, girdilerin nesnelerini kendi geometri deposuna koyar (ilk
  soruda; bitince bırakılır). Araç kimlikle sorar: ifadelerin geometri değerleri, köşe numaralama, köşe yazısının yeri,
  kenar ölçüsü yazıları ve ortak kenar sınaması.
- **Öznitelik değiştiren araçlar** değişikliğin içinde özniteliklerin tamamını verir.
- **`features` çıktıları:** `outputs[ad]` bir kimlik listesiyse o kullanılır (seçilenler, değişenler); yoksa çalıştırmanın
  eklediği nesneler çıktıdır. Modeller bu kimlikleri sonraki adıma `ids` kapsamıyla verir.
- **`table` çıktısı** (sütunlar ve satırlar, metinler; Özet istatistik, Geçerliliği denetle, Onar, Sadeleştir): pencere
  çalıştırmadan sonra formun altında gösterir (Panoya kopyala, CSV olarak kaydet); modelde sonraki adıma geçmez.
  Sütunların türü aracın göstermesinden okunur (`table_kinds`, ADR 9190).
- **Geometri işlemleri** (ADR 0201): hesap çekirdeğin `ops::geoprocess`'idir; araç sonucu kendi Çıktı katmanına yeni nesne
  olarak yazar, girdi değişmez. Ortak notlar `builtin/geometry/mod.rs`'tedir; Z ve M'nin kuralı ADR 9407'dedir.
- **Aracın katmanları** (`RunResult::layers`, ADR 0217 §7): Özniteliğe göre böl gibi katman açan araç her katmana bir
  anahtar verir; nesnelerin katmanı ve yamaların katmanı (`Patch::layer`) bu anahtardır. Çalıştırıcı katmanları ve grupları
  değişikliklerle tek adımda açar: kimlik adından (`islem-<ad>`, alınmışsa “-2” eklenerek), ad yerinde alınmışsa “ (2)”;
  grup `above`'un hemen üstüne, katmanları içine sırayla; `like` görünüşü ve alanları verir. CBS projesinde yeni katmanın
  türü ve alanları `output_layer`'dandır (ADR 1070).
- **Katmanın alanları:** çalıştırıcı değişiklik kümesini uygulamadan önce öznitelik yazmalarını katmanın alanlarının
  kuralıyla denetler (`writes`; ADR 0199 §1, 0200 §3): alana yazılan değer alanın tek biçimine çevrilir, uymayan ilk değer
  bütün çalıştırmayı reddeder (“Öznitelik yazılamadı (#id): …”).

### 4.4 Çalıştırma akışı (`Runner`)

```
değerler ─► validate (parametre + araç düzeyi) ── sorun varsa ─► Status::Invalid, sorunlar
        ─► prepare: features → FeatureSet, layer → TargetLayer, ifadeler derlenir   (boş girdi → Invalid)
        ─► compute: aracın hesabı; çizimi yalnız okur, her iş parçacığında çalışır
        ─► durdurulduysa değişiklik yok
        ─► finish: tek geri alma adımı, yeni katmanlar, kilitli katman atlama, alan denetimi
        ─► RunRecord geçmişe (en çok 100), Outcome
```

`prepare` ile `finish` çizimin olduğu iş parçacığında, `compute` arka planda da çalışabilir (§6).

## 5. İfade dili

Koşul ve değer parametreleri (`expression`) küçük, güvenli bir ifade dili kullanır; stil motoru da aynı dili kullanır. Dil Rust'tadır, `crates/shared/expression` (`kentos-expression`, ADR 0100); masaüstü, sunucu ve başsız konak onu doğrudan çağırır. `eval` yoktur: metin sözcüklere ayrılır, öncelik tırmanmasıyla ayrıştırılır ve değerlendirilir. Hata mesajı yerini söyler: "15. karakterde: İfade yarım kalmış: sonunda bir değer eksik."

```
Nitelik = 'Arsa' ve $alan > 500
'P' || doldur($sıra, 5)
yuvarla([Tapu alanı (m²)] - $alan, 2)
eğer(boş(Parsel), 'numarasız', Ada || '/' || Parsel)
```

- **Alanlar:** düz ad (`Parsel`) ya da boşluk ve işaret içerenler için köşeli parantez (`[Tapu alanı (m²)]`). Olmayan alan boş (`null`) verir; pencere ifadenin okuduğu ama nesnelerde olmayan alanları önizlemede söyler.
- **Değerler:** sayı (ondalık ayırıcı nokta), metin (`'…'` ya da `"…"`, içte çift tırnak bir tırnaktır), `doğru`/`true`, `yanlış`/`false`, `boş`/`null`.
- **İşleçler:** `ve`/`and`, `veya`/`or`, `değil`/`not`; `= != <> < <= > >=`; `+ - * / %`; `^` üs alır (işaretten önce, sağdan sola: `-2 ^ 2` = −4, `2 ^ 3 ^ 2` = 512); `||` metin birleştirir. `+` iki taraf da sayıysa toplar, değilse birleştirir.
- **Koşul sözleri** (ADR 0100 §4; İngilizce karşılığı takma addır):
  - `durum eğer koşul ise değer … [yoksa değer] son` (`CASE WHEN … THEN … ELSE … END`): ilk doğru koşulun değeri; seçilmeyen dallar hesaplanmaz.
  - `x [değil] içinde ('Arsa', 'Tarla')` (`IN`), `x [değil] arasında 3 ve 5` (`BETWEEN`).
  - `x [değil] gibi 'P___12'` (`LIKE`: `%` herhangi bir metin, `_` tek karakter, `\` ardındakini olduğu gibi alır), `x benzer 'çın%'` (`ILIKE`: büyük/küçük ve Türkçe harf farkı gözetilmez).
  - `x boş`, `x boş değil` (`IS NULL`, `IS NOT NULL`).
  - Bu sözler yalnız durabilecekleri yerde sözdür: Durum, Son, Gibi adlı alanlar alandır. Dil iki değerlidir: boş bir değerle `arasında`, `gibi`, `içinde` yanlış, `değil`'li biçimleri doğrudur.
- **Tür kuralları:** öznitelikler metindir; aritmetik ve karşılaştırma metindeki sayıyı okur ("472.27" → 472.27). Boş bir değerle aritmetik boş verir, karşılaştırma yanlış verir; `= boş` yalnızca boş için doğrudur. Sıfıra bölme boştur. Metin karşılaştırması Türkçe sıralamayla ve büyük/küçük harfe duyarlıdır; `içerir`, `başlar`, `biter` harf farkı gözetmez.
- **Değişkenler:** `$alan`, `$uzunluk` (`$çevre`), `$köşe`, `$tür`, `$katman`, `$etiket`, `$y` (sağa), `$x` (yukarı), `$sıra` (bu çalıştırmadaki sıra, 1'den), `$id`; yalnızca sembol çizilirken `$ölçek` (çizim ölçeğinin paydası; işlem araçlarında boştur).
  - Geometriden doğrudan okunanlar (ADR 0100 §3): `$merkez_y` ve `$merkez_x` (ağırlık merkezi: kapalı alanda, taramada, dairede ve tam elipste alanın merkezi, delikler düşülür; öbür nesnelerde yer noktası); `$min_y`, `$max_y`, `$min_x`, `$max_x` (sınır kutusu; Y sağa, X yukarı); `$genişlik`, `$yükseklik`.
- **Tipli alanlar:** çağıran bir şema verirse (`compile_with`), şemadaki kullanıcı alanları türleriyle okunur: sayı alanı sayıdır (metinden okunmaz), doğru/yanlış alanı doğru/yanlıştır, tarih ISO metnidir (YYYY-AA-GG; metin olarak karşılaştırılır). Şemada olmayan ad bugünkü gibi metin özniteliğidir.
- **İşlevler** (Türkçe adı ve İngilizce takma adıyla): `yuvarla/round`, `metin/to_string` (sabit ondalık), `sayı/to_real`, `tamsayı/int`, `mutlak/abs`, `min`, `max`, `büyük/upper`, `küçük/lower`, `kırp/trim`, `uzunluk/length`, `parça/substr`, `doldur/lpad`, `değiştir/replace`, `içerir/contains`, `başlar/starts_with`, `biter/ends_with`, `eğer/if`, `boş/is_empty`, `varsayılan/coalesce`; `kök/sqrt`, `tavan/ceil`, `taban/floor`, `pi`, `sol/left`, `sağ/right`, `bul/strpos` (1'den; yoksa 0), `birleştir/concat` (boş değer bir şey eklemez), `sağdoldur/rpad`; harita cebirinin (ADR 0233 §3) `ln`, `log10`, `log(taban, sayı)`, `üstel/exp`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2(y, x)` (açılar radyan), `derece/degrees`, `radyan/radians` (libm'den; sonlu olmayan sonuç boş).
- **Adlar Türkçe harf farkı gözetmez:** `YUVARLA` = `yuvarla`, `$cevre` = `$çevre`, `DEGIL` = `değil`.
- Yazılan değer metne çevrilirken: tam sayılar ondalıksız, ondalıklar kayan nokta gürültüsü atılarak (0.1 + 0.2 → "0.3"), doğru/yanlış olarak.
- **Ekler** (ADR 0214; ayrıntı ve bütün işlevler ADR'de):
  - Tarih ve saat: `tarih(2026, 2, 28)`, `yıl(Tarih)`, `tarih_ekle(Tarih, 1, 'ay')`, `tarih_farkı(Başlangıç, Bitiş, 'gün')`, `tarih_biçimle(Tarih, 'GG AAAA YYYY')`, `şimdi()`, `bugün()`. Tarih ISO metindir.
  - `@` değerleri: projenin değişkenleri (Proje ayarları › Değişkenler) ve yerleşikler `@proje_adi`, `@koordinat_sistemi`, `@epsg`, `@olcek`, `@tarih`, `@simdi`, `@kullanici`, `@katman_adi`. İşlemler'de, İfade oluşturucu'da, Öznitelik tablosunun süzgecinde ve paftada okunur; stil, etiket, katman süzgeci ve ağ maliyetleri yalnız `@katman_adi`'yi okur.
  - Düzenli ifade (`regex-lite`): `eşleşir`, `düzenli_bul`, `düzenli_parça(Ad, '(\d+)')`, `düzenli_gruplar`, `düzenli_değiştir`.
  - Dizi ve eşleme (JSON olarak görünür): `dizi(...)`, `metin_dizi(Etiketler)`, `dizi_uzunluğu`, `dizi_sırala`, `eşleme(...)`, `json_oku` …
  - Başka nesnelere bakanlar, **yalnız İşlemler'de**: aynı katmanda toplama `topla($alan, Mahalle)`, `say(1, Ada)`; başka katmanda `katman_toplamı('Yapı', 'topla', $alan)`, `katmandan('Mahalle', Ad, 'Kod', MahalleKodu)`; ilişkiler `kesişir('Sit alanı')`, `kesişen_sayısı('Ağaç')`, `en_yakın('Durak', Ad)`, `uzaklık('Yol')`, `kesişim_alanı('İmar')`. Katman adı sabit metindir; katmanın süzgecinin dışarıda bıraktıkları okunmaz. Başka yerde bu işlevler derlenmez ("Bu işlev başka katmanlara bakar; burada kullanılamaz.").

Pencerede ifade alanı tek satırdır (komut satırı gibi eşaralıklı yazıyla). Altında girdi nesnelerinin alanları düğme olarak (tıklayınca imlecin yerine eklenir), "Değişkenler" ve "İşlevler" menüleri (her biri ne yaptığını söyler) ve canlı bir satır bulunur: koşulda "16 / 340 nesne koşulu sağlıyor.", değerde "İlk nesnede (10): “472.26”."

Yeni işlev eklemek için `crates/shared/expression/src/library.rs`'teki `FUNCTIONS` tablosuna ad, İngilizce karşılık, değer sayısı, grup, argümanlar, örnekler ve açıklama, `functions.rs`'teki `call`'a hesabını ekleyin (sütun motoru `kernels.rs`'te aynı kuralı çağırır); `src/tests.rs`'e ve `fixtures/expression/v2/language.json`'un bağımsız başvurusuna (`scripts/fixtures/expression_language.py`) durum yazın. Menüler, İfade oluşturucunun ağacı ve yardımı bu tablodan beslenir.

## 6. Çalışma yerleri

Her araç `targets` ile nerelerde çalışabileceğini tercih sırasıyla bildirir (`Target`: `Client`, `Worker`, `Server`,
`Postgis`).

| Yer | Durum | Nasıl |
|---|---|---|
| `Client` | Var | Araç arayüzün iş parçacığında, çizimin kendisi üzerinde çalışır. |
| `Worker` | Var (`apps/desktop/src/gis/processing/background.rs`, ADR 0124, 0125) | Hesap başka bir iş parçacığında, çizimin okuma kopyasında (`Document::reading_copy`, nesneler paylaşılır) yapılır; pencere ilerlemeyi gösterir, Durdur işi hemen bitirir. Bir model arka planda bütünüyle kopyada çalışır, adımları kaydedilir ve çizimde tek geri alma adımında yeniden oynatılır; çizim arada değiştiyse model çizimin şimdiki hâlinde yeniden çalışır. |
| `Server` | Var (`apps/desktop/src/gis/processing/server.rs`, ADR 0559 §5) | Bulut veritabanı projesinde araç KentOS sunucusunda kalıcı bir iş olarak çalışır; ilerleme, sonuç ve dosya Sunucu işleri sekmesindedir. Proje sunucuda değişirse değişiklik otomatik kaydın olaylarıyla gelir. |
| `Postgis` | Planlı | Aracın işi veritabanında sorgu olarak yapılır. |

- **Seçim:** kullanıcı pencerenin sağındaki “Nerede çalışır” listesinden seçer; seçim araç başına hatırlanır
  (`islemler.json`). **Otomatik** (öntanım), girdiler `WORKER_THRESHOLD` (2 000) nesne ve üstündeyse arka planı, değilse
  aracın ilk tercihini kullanır. Aracın bildirdiği ama bu programda olmayan yer seçilemez olarak listelenir.
- **Kural:** `run` arayüze, `ctx` dışındaki servislere ve süreç geneli değişen duruma dokunmaz.
- Geçmiş her çalıştırmanın nerede çalıştığını saklar ve gösterir.
- **Komutla:** `cad.processing.tools` araçları listeler, `cad.processing.run` bir aracı ya da modeli, `cad.processing.batch`
  bir tabloyu çalıştırır (ADR 0508, 0529). Python, MCP ve yapay zekâ ajanı bu komutları kullanır; çalıştırma pencerenin
  çalıştırmasıdır, ekransız.

## 7. Modeller (akış diyagramları)

Araçlar birbirine bağlanarak modeller kurulur. Bir model, adımları ve girdileri olan bir veridir; tek başına bir araç gibi çalıştırılır, araç kutusunda ve menüde görünür.

Veri biçimi `kentos_processing::model`'dedir: `Model` (kimlik, ad, kategori, açıklama, girdiler, adımlar, çıktılar,
kutuların yerleri), `ModelStep` (kimlik, araç, parametre başına `ValueSource`, yer, başlık) ve `ValueSource` (sabit değer,
modelin girdisi ya da önceki adımın çıktısı). Kayıtlı biçim JSON'dur; girdilerin tanımı `web_param`'ın biçimindedir.

- **Bağlantılar:** bir adımın parametresi sabit bir değer, modelin kendi girdisi, önceki bir adımın çıktısı ya da (değer verilmemişse) aracın varsayılanıdır. `features` çıktısı sonraki adıma `{ scope: 'ids', ids }` olarak geçer; adımlar birbirinin ürettiği, seçtiği ya da değiştirdiği nesneler üzerinden zincirlenir.
- **Tür uyumu** (`model::can_feed`): aynı tür; sayı metne; metin ifadeye ve alan adına. `check_model` bilinmeyen aracı, uyumsuz bağlantıyı, olmayan girdi ya da çıktıyı, değeri gereken ama bağlanmamış parametreyi (görünürlük koşuluyla) ve döngüyü kullanıcı diliyle bildirir. `order_steps` bağımlılık sırasını verir.
- **Çalıştırma** (`model_runner::run_model`): girdiler doğrulanır, model denetlenir, adımlar bağımlılık sırasıyla
  çalıştırıcının sıradan çalıştırmasıyla koşar. Bütün model **tek geri alma adımıdır**; bir adım çalışmazsa ya da Durdur'a
  basılırsa önceki adımların yaptıkları geri alınır ve ileti hangi adımın neden çalışmadığını söyler. Geçmişe model bir
  kayıt olarak girer (`model:<id>`).
- **Pencere:** `model_as_tool` modeli bir aracın biçimine koyar (girdileri parametre olur); aynı araç penceresi açılır,
  sağ panelde adımlar sırasıyla ve "Modeli düzenle" düğmesi durur.
- **Kitaplık:** yerleşik modeller (`builtin/models.rs`) değiştirilemez; düzenlenirse kopyası açılır. Kullanıcının modelleri
  `islemler.json`'dadır (§8.1). Her model bir komuttur (`processing.model.<id>`); kitaplık değişince komutlar yenilenir.
- **Düzenleme işlemleri** (`model_edit`, saf ve sınamalı): girdi ekle/sil, adım ekle (seçili kutuya bağlanarak)/sil,
  kaynak ata, uygun kaynakları listele (döngü oluşturacak adımları dışarıda bırakır), bağlantıları kenar olarak çıkar,
  sütunlara diz, kopyala.

### 7.1 Model tasarımcısı

`apps/desktop/src/gis/processing/designer/` (ADR 0116): pencere, tuval (`canvas.rs`), sol palet (`palette.rs`), sağ
denetçi (`inspector.rs`). Sözler, kurallar ve diyagramın geometrisi `kentos_processing::designer`'da, modelin
düzenlemeleri `model_edit`'tedir; `fixtures/processing/v1/designer.json` ikisini sabitler. Davranışın ayrıntısı:
[specs/model-designer.md](specs/model-designer.md).

## 8. Arayüz

- **Araç kutusu:** sağ dokun İşlemler sekmesi (`panel.rs`): arama (Türkçe harfler katlanır: “kose” = “köşe”), en üstte
  Modeller dalı, kategori ağacı ve Araçlar | Geçmiş seçicisi. Araç satırına **tek tık** pencereyi açar. Araç kutusu
  açık projenin modülünün araçlarını gösterir (`modules.rs`).
- **Komutlar:** her araç `processing.run.<id>`, her model `processing.model.<id>` komutudur; takma adları komut satırından
  yazılabilir (`KOSENUMARA`). `processing.toolbox`, `processing.history` ve `processing.newModel` de komuttur.
- **Pencere** (`dialog.rs`, `plan.rs`, `fields.rs`): solda Girdi, Ayarlar, Çıktı ve katlanır “Gelişmiş ayarlar”; sağda
  kategori, açıklama, yardım, canlı önizleme, çalışma yerleri ve komut satırı takma adları; altta Varsayılanlar, durum,
  Kapat ve Çalıştır. Hatalar dokunulan alanda anında, Çalıştır'dan sonra hepsi görünür. Başarılı çalıştırmada pencere açık
  kalır, değer değiştirip yeniden çalıştırılabilir. Toplu çalıştır ve Ayrı pencerede aç buradan açılır.
- **Sahneden seç** ([ADR 0088](adr/0088-pick-from-the-scene.md)): nokta parametresi, noktası çizimden alınan seçenek ve
  girdi nesneleri için; pencere kenara çekilir, seçim bitince olduğu gibi geri gelir.
- **Geçmiş:** her çalıştırmanın durumu, saati, süresi ve özeti; yeniden açma aynı değerlerle pencereyi açar, çalıştırmanın
  eklediği ve hâlâ var olan nesneler seçilebilir.

### 8.1 Durum kapsamları

| Durum | Kapsam | Yer |
|---|---|---|
| Her aracın ve modelin son değerleri, araç başına çalışma yeri seçimi, kullanıcının modelleri | Uygulama durumu (bu kullanıcı) | `$XDG_STATE_HOME/kentos-cad/islemler.json` (`memory.rs`) |
| Çalıştırma geçmişi | Oturum | `Runner::history` (bellekte, en çok 100) |
| Araçların ürettiği nesneler ve katmanlar | Belge verisi | belge (tek geri alma adımı) |

Kayıtlı değerler `parameters::restore_values` ile geri yüklenir: artık uymayan (araç değişmiş, katman silinmiş) değerler
varsayılana döner.

## 9. Yeni işlem aracı tarifi

1. Geometriyi Rust çekirdeğine yazın ve sınayın (`crates/shared/geometry-core`; ADR 0008).
2. `crates/native/processing/src/builtin/<aile>/<ad>.rs` içinde `tool()` ile tanımı yazın: kimlik, etiket, kategori,
   açıklama, yardım, anahtar sözcükler, takma adlar, `targets`, `parameters`, `outputs`, gerekirse `validate` ve
   `preview`, `run`.
3. `builtin::tools()`'a ekleyin; kategori yoksa `categories.rs`'e. Aracı her modül için `modules.rs`'in `PLACED`
   tablosuna yerleştirin (CLAUDE.md §25 kural 2).
4. Simge yoksa `apps/desktop/src/shell/icons.rs`'e bağlayın (DESIGN.md §6).
5. Sınama: aracın kendi sınamaları ve `fixtures/processing/v1/cases.json`'a en az bir başarılı ve bir ret durumu
   ([fixtures/processing/README.md](../fixtures/processing/README.md)); `cargo test -p kentos-processing` onları oynatır.
6. Katalog: `make catalog` (komut `processing.run.<id>`, `catalog/v1/desktop.json`), `python3 scripts/python/sdk.py`.
   Modül ve kanal kararı işin ADR'sine yazılır (CLAUDE.md “Modül ve otomasyon denetimi”).

Pencere, araç kutusu satırı, komut ve takma adlar kendiliğinden oluşur. Arayüz kodu yazmak gerekiyorsa bu, yeni bir
parametre türünün işaretidir (§10).

Python'la yazılan işlem aracı eklentidir: tanımı `tools/<id>.tool.json`, işi `@ext.processing`; örneği
`paket/eklentiler/ornek-isleme/` (ADR 9310, CLAUDE.md §26).

## 10. Genişletme noktaları

- **Yeni parametre türü:** `types.rs` (`ParamKind`), `parameters.rs` (varsayılan, uyma, denetim), `runner.rs` (çözme),
  `web_param.rs` (modelin kayıtlı biçimi) ve masaüstünde `apps/desktop/src/gis/processing/fields.rs` ile `plan.rs`.
- **Yeni çalışma yeri:** `Target`'a eklenir; pencerenin “Nerede çalışır”ı (`dialog.rs`) onu listeler, çalıştırma
  `prepare`, `compute` ve `finish`'i o yerde birleştirir.
- **Eklenti araçları:** `external.rs`; eklenti kaldırılınca araç ve komutları kaybolur.

## 11. Yerleşik araçlar

Bütün liste kayıttadır (`builtin::tools()`, `cad.processing.tools`; bugün 157 araç komutu). Aileler `builtin/` altında
birer klasördür: adres, dönüştürme, uzaklık, genelleştirme, üretme, geometri, hidroloji, enterpolasyon, katmanlar,
doğrusal başvuru (`lrs`), çok boyutlu, ağ, nokta bulutu, yakınlık, sorgular, raster işlemleri, raster ve vektör, uzaktan
algılama, örnekleme, istatistik, uygunluk, yüzey. Her aracın kararı dosyasının başındaki ADR'dedir. Temel araçlar:

| Kimlik | Ad | Ne yapar |
|---|---|---|
| `builtin.parcelSheet` (model) | Parsel ölçü yazıları | Üç adım: köşeleri numaralar (önek bir model girdisi), kenar uzunluklarını yazar, hesaplanan alanı "Hesap alanı" alanına yazar. Tek geri alma adımı. |
| `points.numberVertices` | Köşe noktalarını numarala | Alanların (ve çoklu çizgilerin) köşelerine biçimli numaralı nokta ve/veya yazı koyar. Biçim: önek + doldurma karakteri + sayı, toplam uzunluk sabit (`P` + `00001` = 6). Yön saat yönünde ya da tersine; başlangıç kuzeybatı, en kuzey, ilk çizilen ya da gösterilen noktaya en yakın köşe. Delikli alanlarda önce dış halka. Komşu alanların ortak köşesi tek numara alır (tolerans ayarlı); hedef katmandaki aynı biçimli numaralar korunur ve numara kaldığı yerden devam eder. |
| `attributes.calculate` | Öznitelik hesapla | Seçilen alana (var olan ya da yeni) her nesne için bir ifadenin değerini yazar; varsayılan `metin($alan, <proje alan hassasiyeti>)`. İsteğe bağlı koşulla yalnızca bazı nesnelere yazar; sonuç boşsa alana dokunmaz ya da boşaltır. Etiket alanın eski değerini gösteriyorsa yeni değeri gösterir. Tek geri alma adımı. |
| `selection.byExpression` | İfadeyle seç | Koşulu sağlayan nesneleri seçer: yeni seçim, seçime ekle, seçimden çıkar ya da seçim içinde ara. Belgeyi değiştirmez. |
| `annotation.edgeLengths` | Kenar uzunluklarını yaz | Alan, çoklu çizgi ve çizgilerin her kenarına uzunluğunu, kenar ortasına ve okunur açıyla, dışa ya da içe yazar. Yay kenarında yay boyu yazılır. Ortak kenarlar bir kez yazılır; ondalık basamak varsayılanı proje ayarından gelir; önek, sonek ve en kısa kenar süzgeci gelişmiş ayarlardadır. |
| `selection.byLocation` | Konuma göre seç | Başvuru nesnelerinden biriyle (Ayrık: hiçbiriyle) ilişkisi olan nesneleri seçer: Kesişen, İçeren, İçinde kalan, Ayrık, Uzaklıkta, Merkezi içinde (ADR 0200 §1–§2; ilişkiler çekirdeğin `ops::spatial_query`'si). Seçim biçimleri İfadeyle seç'inki. |
| `attributes.fromInside` | İçindekinden bilgi al | Her alana içindeki (ya da ona değen, merkezi içindeki) kaynak nesnelerin sayısını ya da bir alanlarının toplamını, ortalamasını, en azını, en çoğunu ya da ilk değerini yazar (sayıların kuralı `kentos.statistics/1`, ADR 0200 §4). |
| `attributes.fromEnclosing` | Çevreleyenden bilgi al | Her nesneye merkezinin içinde kaldığı alanın bir alanını yazar; birden çok alan: çizim sırasıyla ilki, hiçbiri: değişmez; ikisi de söylenir. |
| `statistics.summary` | Özet istatistik | Bir alanın sayı, toplam, ortalama, en az, en çok ve standart sapmasını, isteğe bağlı bir alana göre gruplayarak tablo olarak verir; çizimi değiştirmez. |
| `attributes.joinByField` | Anahtarla birleştir | Ortak anahtarla başka katmandan ya da CSV, TXT, XLSX dosyasından alan aktarır (sayı anahtarlar sayı olarak; kaynakta tekrarlanan anahtarın ilk satırı); önek, Üzerine yaz ya da Yalnız boşlara. |
| `attributes.transfer` | Veri aktar | Ortak anahtarla başka katmandan ya da CSV, TXT, XLSX dosyasından alan eşlemesiyle aktarır (hedef alan, kaynak sütun, varsayılan); tipli alanlar kurallarıyla, Üzerine yaz ya da Yalnız boşlara, Geometriyi güncelle, Eşleşmeyenleri ekle (katmandan geometrisiyle, dosyadan Doğu ve Kuzey'den nokta), Yalnız raporla; rapor tablosu (ADR 0216). |
| `proximity.nearest` | En yakını bul | Her nesneye en yakın hedefin uzaklığını, seçilen alanlarını ve isterse semtini önekle yazar; kenardan kenara ya da merkezden merkeze, en çok uzaklıkla; hedefi olmayanın alanları boşaltılır (ADR 0215 §3.1). |
| `proximity.matrix` | Uzaklık matrisi | Her nesneden en yakın `k` (0: bütün) hedefe uzaklıklar: Liste (sırasıyla), Matris (en çok 200 hedef) ya da Özet (sayı, en az, ortalama, en çok); tablo, en çok 1 000 000 satır; çizimi değiştirmez (§3.2). |
| `proximity.hub` | En yakın merkeze bağla | Her nesnenin merkezinden en yakın merkezinkine yeni katmanda çizgi; çizgi nesnenin özniteliklerini, Merkez'i ve Uzaklık'ı taşır (§3.3). |
| `proximity.neighbors` | Komşu alanlar | Alanların komşuları iki yönlü: ortak kenar (aynı doğrudaki düz, aynı dairedeki yaylı kenarlar, toleransla), köşe ve örtüşme (örtüşen alanıyla); tablo, isterse komşu sayısı ve adları öznitelik (§3.4). |
| `proximity.shortestLine` | En kısa çizgi | Her nesneden en yakın `k` hedefe en yakın noktalar arası doğru parçası yeni katmanda; Kaynak, Hedef, Sıra, Uzaklık; değen çiftler çizgi vermez (§3.5). |
| `geometry.buffer` | Tampon | Nesnelerin çevresinde uzaklıktaki alan: noktada daire, çizgide kapsüller, alanda dışa ya da eksi uzaklıkla içe; Sol, Sağ (tek yanlı, uçları düz), Halka sayısı (k. halka (k − 1)·d ile k·d arası; “Uzaklık”, “Halka”), Birleştir, Uzaklık alanı. Yaylar kesin (ADR 0201 §2). |
| `geometry.clip` | Kırp | Nesnelerin kesen alanların (birleşmiş) içinde ya da sınırında kalan kısmı, öznitelikleriyle (§3). |
| `geometry.dissolve` | Gruplayarak birleştir | Bir alana göre grup grup birleştirme: alanların ortak sınırları kalkar, çizgi ve noktalar grubun çok parçalı nesnesi; “Nesne sayısı” ve Toplanacak alanların kesin toplamları; Çok parçalı ya da parça parça (§4). |
| `geometry.intersection` | Kesişim | Her nesnenin kestiği her alanla parçası, iki tarafın öznitelikleri (Önek, aynı ad “ad (2)”); Alan oranıyla paylaştır (§5). |
| `geometry.difference` | Fark | Nesnelerden çıkarılacak alanların kapladığı kısım atılır (§5). |
| `geometry.symDifference` | Simetrik fark | İki alan kümesinin yalnız birinin kapladığı parçalar, kendi taraflarının öznitelikleriyle (§5). |
| `geometry.union` | Birleşim | Ortak parçalar iki tarafın, kalanlar kendi tarafının öznitelikleriyle; Alan oranıyla paylaştır (§5). |
| `geometry.validity` | Geçerliliği denetle | Yinelenen köşe, alanı sıfır halka, kendini kesen ya da kendine değen halka ve yol, taşan ve örtüşen delik; tablo (Nesne, Katman, Sorun, Doğu, Kuzey) ve sorunlular seçilir; çizim değişmez (§6). |
| `geometry.repair` | Onar | Alan kendi halkalarından yeniden kurulur, yinelenen köşeler düşer; sorunsuz nesne olduğu gibi; rapor tablosu (§6). |
| `geometry.simplify` | Sadeleştir | Çizimin Sadeleştir kuralı yeni katmana; köşe, alan değişimi ve en büyük sapma tablosu (§7). |
| `geometry.reproject` | Koordinat sistemine dönüştür | Kayıttaki bir sistemden projenin sistemine, projenin datum seçimleriyle; yay ve daireler 1 mm içinde doğru parçaları (§8). |
| `layers.splitByAttribute` | Özniteliğe göre böl | Nesneleri bir ya da birkaç alanın kırpılmış değerlerine göre (“(boş)”, “ – ”) alanların adını taşıyan yeni bir gruptaki katmanlara böler: değer başına katman, değerlerin ilk görüldüğü sırayla, ilk nesnesinin katmanının görünüşü ve alanlarıyla; Kopyala ya da Taşı; en çok 1000 katman; tablo Değer, Nesne (ADR 0217 §2). |
| `layers.merge` | Vektör katmanlarını birleştir | Katmanlar parametresindeki katmanların nesnelerinin kopyaları ağacın sırasıyla tek katmana; alan eşlemesi ya da bütün öznitelikler, Kaynak katman alanı; tipli hedefte uymayan değer yazılmaz, varsayılanlar gelir, zorunlu alanı boş kalan eklenmez (§3). |
| `layers.extract` | Seçilenleri çıkar | Seçili (ya da kapsamdaki) nesneler bir katmana kopyalanır ya da taşınır; yeni katman ilk nesnenin katmanının görünüşü ve alanlarıyla (§4). |
| `layers.deleteDuplicates` | Yinelenenleri sil | Alanların (ya da değerli bütün özniteliklerin) değerleri ve isteğe bağlı kesin geometrisi aynı olanlardan ilki kalır, öbürleri silinir; tablo Değer, Silinen (§5). |
| `layers.orderBy` | İfadeye göre sırala | Nesnelerin kopyaları bir ifadenin değerine göre sıralı yeni katmana: türler evet/hayır, sayı, metin; metinler doğal sırayla; Artan ya da Azalan; boşlar başta ya da sonda; eşitler girdinin sırasıyla; isteğe bağlı Sıra alanı (çekirdeğin `ops::order`'ı, §6). |
| `convert.toPoints` | Nesneden nokta | Her nesnenin ağırlık merkezi (alanın; yolun uzunlukla ağırlıklı, yaylar kapalı biçimde) ya da iç noktası (tarama doğrusu kuralı, yaylarıyla; yolun yarısı) nokta olarak, öznitelikleriyle; Her parça için (Parça); kotlu girdiler söylenir (ADR 0218 §2). |
| `convert.vertices` | Köşeleri noktaya çevir | Bütün köşeler, Başlangıç, Bitiş, İki uç ya da Orta; noktalar Köşe, Parça, Halka, Uzaklık ve köşenin kotuyla (§3). |
| `convert.pointsToPath` | Noktalardan çizgi | Noktalar bir ifadenin sırasıyla (`ops::order`), grup alanının her değeri bir çizgi, Kapat'ta alan; aynı yerdeki nokta atlanır; Nokta sayısı, Başlangıç, Bitiş (§4). |
| `convert.bearingLine` | Semt ve uzunluktan çizgi | Dosyanın ya da nesnelerin her satırından (doğu, kuzey, semt, uzunluk; grad ya da derece) çizgi; satırlar çekirdekte okunur, atlananlar Satır ve Neden tablosunda (§5). |
| `convert.xyLine` | XY'den çizgi | Her satırın başlangıç ve bitiş koordinatlarından çizgi (§6). |
| `convert.tableEllipse` | Tablodan elips | Her satırın merkezi, iki yarı ekseni ve büyük eksenin semtinden tam elips (hata elipsleri) (§7). |
| `convert.substring` | Çizginin parçası | Her çizginin başından iki uzaklık (ifade) arasındaki kesin parçası, kotlar boyunca (§8). |
| `convert.polygonsToLines` | Alanları çizgiye çevir | Alanların halkaları kapalı çoklu çizgi olarak, Parça ve Halka ile (§9). |
| `convert.linesToPolygons` | Çizgileri alana çevir | Kapalı çoklu çizgiler alan olur; açıklar atlanır ya da düz kenarla kapanır (§10). |
| `convert.densify` | Köşe ekle | Her kenar aralıkla ya da sayıyla eşit parçalara bölünür, yaylar yay kalır; en çok 10000000 köşe (§11). |
| `generate.voronoi` | Voronoi alanları | Her noktanın hücresi: kesin Delaunay üçgenlerinin çevrel merkezleri, sınırdakinde ışınlar, Genişletme yüzdesiyle büyüyen çerçeveye kesilmiş; komşular köşelerini bit bit paylaşır; çok noktalı nesnenin noktaları Parça, aynı yerdeki nokta söylenir (ADR 0219 §2). |
| `generate.delaunay` | Delaunay üçgenleri | Kesin Delaunay üçgenleri alan olarak, Nokta 1–3 köşelerin adları (Ad alanı, etiket ya da sıra), köşe kotları noktaların kotu (§3). |
| `generate.bounding` | Sınırlayıcı geometri | Dışbükey zarf, sınır kutusu, en küçük alanlı döndürülmüş kutu ya da en küçük daire; Her nesne, Hepsi ya da Alana göre; Zarf alanı, Kutu genişliği ve yüksekliği, Kutu uzunluğu ve semti, Daire yarıçapı (§4). |
| `generate.concaveHull` | İçbükey zarf | Delaunay üçgenleri kenar oranıyla dıştan aşındırılır, isteğe bağlı delikler; gruplama Sınırlayıcı geometri'ninki; Zarf alanı (§5). |
| `generate.pole` | Ulaşılmazlık kutbu | Alanın kenarlarından en uzak iç noktası (polylabel) Hassasiyet içinde, Uzaklık ile; çok parçalıda en uzak parçanınki, dairede merkezi (§6). |
| `sample.grid` | Ağ oluştur | Nesnelerin kutusunu dikdörtgen, düz üstlü altıgen ya da eşkenar üçgen hücrelerle ya da ağın çizgileriyle kaplar; Koordinatlara otur ile aralığın katlarındaki genel kafes; Kutunun hepsi ya da Nesnelere değenler (Konuma göre seç'in Kesişen'i); Satır, Sütun, çizgilerde Kuzey ve Doğu; en çok 1 000 000 parça (ADR 0220 §2). |
| `sample.regular` | Düzenli noktalar | Alanların içine doğu ve kuzey aralıklarıyla, katlarda ya da hücre ortalarında; sınırdaki nokta alınır; tohumlu Rastgele kaydırma (§3). |
| `sample.random` | Rastgele noktalar | Alanların içine ya da çizgilerin üstüne nesne başına ifadeli sayıda; bütün noktalar arası en az uzaklık ve Deneme; tohum her platformda aynı noktaları verir; çok ince alan söylenir; çizgide Uzaklık, Parça, kot (§4). |
| `sample.alongLines` | Hat boyunca nokta | Çizgilerin ve alan sınırlarının üstüne aralıkla (başlangıç ve bitiş payı) ya da eşit parçalara, uçlar isteğe bağlı; Uzaklık, Semt, Parça, kot (§5). |
| `sample.subdivide` | Alt bölümlere ayır | Alanları ve çoklu çizgileri en çok köşe sayısına göre parçalara ayırır (alan doğru boyunca kesilir, yaylar kesin); Parça, kotlar (§6). |
| `generalize.smooth` | Yumuşat | Alanların ve çoklu çizgilerin köşelerini Chaikin'in kesmesiyle yumuşatır (Yineleme, Kesim oranı, En büyük açı); yaylar ve uçlar sabit, kotlar oranla; Ortak kenarları koru'da komşuların ortak kenarları bir kez (ADR 0221 §2). |
| `generalize.orthogonalize` | Dik açılandır | Dik açıya ve düzlüğe Açı eşiği kadar yakın köşeleri tam dik ve düz yapar; en kareye yakın sonuç, en büyük kayma raporda (§3). |
| `generalize.building` | Bina sadeleştir | En kısa kenar'dan kısa kenarları komşularının doğrultusuna göre (dik, paralel, ters paralel) atar; iki kat büyüyen ya da geçersiz sonuçta bina olduğu gibi kalır; tablo (§4). |
| `generalize.aggregate` | Alanları kümele | Kümeleme uzaklığından yakın alanları kümenin kapanışının köprüleriyle birleştirir; Girintileri doldur, En küçük alan, En küçük boşluk, Grupla; Nesne sayısı (§5). |
| `generalize.dropParts` | Küçük parçaları ayıkla | Çok parçalı alanların küçük parçalarını ve küçük delikleri (alanla ya da yüzdeyle) atar; bütün parçaları küçükse en büyüğü kalır; kotlar kalır (§6). |
| `generalize.eliminate` | Küçükleri komşuya kat | Küçük alanları en uzun ortak sınırlı ya da en büyük komşusuna katar, geçiş geçiş; komşusu olmayanlar söylenir; katılma tablosu (§7). |
| `generalize.coverageSimplify` | Ortak kenarları koruyarak sadeleştir | Komşu alanların kenarlarını kapsama grafında bir kez Visvalingam–Whyatt'la sadeleştirir; düğümler ve yay uçları sabit; Sınırı koru (§8). |
