# KCAD v2: KentOS proje dosyası (`.kcad`) bayt spesifikasyonu

- **Sürüm:** kap 2.0, belge şeması 2 (yazıcı gerektiğinde 3–18 yazar, §6.1), KentOS CBOR profili 1.
- **Durum:** kabul edildi (2026-09-26, [ADR 0025](../adr/0025-kcad-v2-encoding.md)). Yön [ADR 0011](../adr/0011-kcad-binary-snapshot.md)'den, kimlikler [ADR 0014](../adr/0014-persistent-entity-identity.md)'ten gelir.
- **Kapsam:** TODOS.md `FILE-01..08`, `FILE-12`, `FILE-22`, `FILE-23`.
- **Başvuru uygulamaları:** Rust kodlayıcı ve çözücü `crates/shared/kcad` (`kentos-kcad`); tarayıcıda aynı kod `crates/wasm/formats-wasm` ile; bağımsız Python okuyucusu `tools/kcad/kcad.py`; bayt düzeyinde örnekler `fixtures/kcad/v2`.

Bu belgede **-meli/-malı** zorunluluk, **-abilir** serbestlik bildirir. Bayt değerleri onaltılıktır (`0x89` ya da yalnız `89`).

## 1. Kapsam

- `.kcad` bir projenin **tek bir anlık görüntüsüdür**: kaydetme ve yükleme içindir. İçinde veritabanı, SQL, kalıcı arama ya da seçim indeksi, işlem günlüğü ya da tile düzeni yoktur (ADR 0011).
- Açık çizim bellekte düzenlenir. Kaydetme o anki sürümün baytlarını üretir; açma baytları yeniden çizime çevirir.
- **Uzantı** `.kcad`. **MIME türü** `application/octet-stream`: kayıtlı özel bir tür yoktur, kayıtlıymış gibi sunulmaz (`FILE-13`).
- Eski biçim (v1) JSON metindir (`kentos.document` sürüm 1) ve okunmaya devam eder. İki biçim uzantıdan değil **içerikten** ayrılır (§8).

## 2. Genel düzen

```
bayt 0                      başlık (sabit 36 bayt + zorunlu uzantı listesi)
bayt headerLength           yük: tek bir CBOR öğesi, payloadLength bayt
bayt headerLength + payloadLength
                            SHA-256 özeti, 32 bayt
dosya sonu
```

- Dosyanın boyu **tam olarak** `headerLength + payloadLength + 32` bayttır. Eksiği (`truncated`) de fazlası (`trailing_data`) da hatadır.
- Başlıktaki tam sayılar **küçük sonludur** (little-endian). CBOR kendi tanımı gereği **büyük sonludur** (RFC 8949). Bayt sırası sabittir, dosyada bayt sırası işareti yoktur.

## 3. Başlık

| Konum | Boy | Alan | Tür | 2.0 yazıcısının değeri |
|---|---|---|---|---|
| 0 | 9 | `magic` | bayt | `89 4B 43 41 44 0D 0A 1A 0A` |
| 9 | 1 | `major` | u8 | `2` |
| 10 | 1 | `minor` | u8 | `0` |
| 11 | 1 | `minReaderMinor` | u8 | `0` |
| 12 | 2 | `headerLength` | u16 | `36` + uzantı listesinin boyu |
| 14 | 1 | `encoding` | u8 | `1` |
| 15 | 1 | `codec` | u8 | `0` |
| 16 | 8 | `payloadLength` | u64 | yükün diskteki bayt sayısı |
| 24 | 8 | `decodedLength` | u64 | kodek çözülünce yükün bayt sayısı; kodek `0`'da `payloadLength` |
| 32 | 2 | `flags` | u16 | `0` |
| 34 | 2 | `extensionCount` | u16 | `0` |
| 36 | … | `extensions` | liste | `extensionCount` kayıt (§3.6) |

### 3.1 İmza

`89 4B 43 41 44 0D 0A 1A 0A`, yani `\x89KCAD\r\n\x1a\n` (PNG'nin düzeni):

- `89`: 7 bitlik aktarımı ve metin dosyası sanılmayı yakalar; JSON hiçbir zaman bu baytla başlamaz.
- `KCAD`: dosyayı gözle tanıtır.
- `0D 0A` ve sondaki `0A`: dosya metin olarak aktarılıp satır sonları çevrilirse imza bozulur.
- `1A`: eski DOS `type` komutunda dökümü durdurur.

İlk beş bayt (`89 4B 43 41 44`) tutup imzanın kalanı tutmuyorsa dosya bir KCAD'dir ama aktarımda bozulmuştur: `damaged_signature`.

### 3.2 Sürümler

- **`major`**: kap düzeninin ana sürümü. Okuyucu yalnız bildiği ana sürümü okur; 2.0 okuyucusu yalnız `2`'yi. Başka bir değer `unsupported_version`'dır.
- **`minor`**: dosyayı yazan yazıcının küçük sürümü. Bilgi içindir; okuyucu buna bakarak dosyayı reddetmez.
- **`minReaderMinor`**: dosyayı doğru okumak için gereken en küçük okuyucu sürümü `major.minReaderMinor`'dır. Yazıcı bunu dosyada **gerçekten kullandığı** en yeni özelliğe göre yazar: 2.3 yazıcısı yalnız 2.0 özelliklerini kullandıysa `0` yazar ve 2.0 okuyucusu dosyayı açar (`fixtures/kcad/v2/readable-minor.kcad`).
  - Okuyucunun küçük sürümü `minReaderMinor`'dan küçükse dosya **açılmaz**: `newer_version`, “KentOS'u güncelleyin”.
  - `minor ≥ minReaderMinor` olmalıdır; değilse `bad_header`.
- **Belge şeması sürümü** ayrıdır ve yükün içindedir (§6.1). Kap ile şema birbirinden bağımsız değişebilir (`FILE-02`).
- **En az yazıcı sürümü ayrı bir alan değildir.** 2.0 okuyucusu anlamadığı hiçbir içeriği açmaz (§3.6, §6); bu yüzden açabildiği dosyayı kayıpsız yeniden yazar. Eski bir istemci yeni bir anlık görüntüyü veri kaybederek yazamaz (`SYNC-14`). Atlanabilir (isteğe bağlı) içerik tanımlanırsa en az yazıcı sürümü o küçük sürümde başlığa eklenir.

### 3.3 Kodlama ve sıkıştırma kimlikleri

| `encoding` | Anlamı |
|---|---|
| `1` | KentOS CBOR profili 1 (§5) ile yazılmış belge şeması (§6) |
| başka | tanımsız: `unknown_encoding` |

| `codec` | Anlamı |
|---|---|
| `0` | yok: yük diskte olduğu gibi durur, `decodedLength = payloadLength` olmalı |
| başka | tanımsız: `unknown_codec` |

- 2.0'da sıkıştırma yoktur (`FILE-10`, `FILE-11`). Alan ayrılmıştır: yeni bir kodek yeni bir küçük sürümle ve `minReaderMinor` yükseltilerek gelir. Kodek çözülmeden önce `decodedLength` sınıra (§3.4) göre denetlenir; SHA-256 diskteki (sıkıştırılmış) baytları kapsar, bozuk veri çözücüye hiç verilmez.

### 3.4 Uzunluklar ve sınırlar

- `headerLength ≥ 36` olmalı. Uzantı listesi başlığı tam doldurur (§3.6).
- `payloadLength ≤ 2³⁰` (1 073 741 824 bayt) ve `decodedLength ≤ 2³⁰` olmalı; değilse `too_large`. Bir okuyucu platformunun belleğine göre daha küçük bir sınır uygulayabilir; o zaman sınırı ve nedenini söyler.

### 3.5 Bayraklar

`flags` 2.0'da `0` olmalıdır; başka bir değer `bad_header`'dır. Bir bayrak ancak yeni bir küçük sürümle, `minReaderMinor` yükseltilerek tanımlanabilir.

### 3.6 Zorunlu uzantılar

- `extensions`, `extensionCount` tane kayıttan oluşur: 1 bayt ad uzunluğu `n` (1…64), ardından `n` bayt ASCII ad; ad yalnız `a–z 0–9 . _ -` içerir (`kentos.blocks` gibi).
- En çok 64 kayıt olabilir. Kayıtlar tam olarak `headerLength`'e kadar sürer. Sözdizimi bozuksa `bad_header`.
- Listedeki her ad **zorunludur**: okuyucu o uzantıyı bilmiyorsa dosyayı **açmaz** ve adını söyler (`unknown_extension`). Salt okunur açılış yapılmaz: zorunlu uzantı içeriğin anlamını değiştirir (yeni nesne türü, şifreleme); bilmeden açmak çizimi eksik ya da yanlış gösterir (TODOS.md `DOM-06`: sessiz düşürme yok). Kararın gerekçesi ADR 0025'tedir.
- 2.0'da tanımlı uzantı yoktur; 2.0 yazıcısı liste yazmaz.

#### 3.6.1 Tanımlı uzantılar ve şemanın donması

Belge şeması 257'de dondu ([ADR 9404](../adr/9404-kcad-schema-frozen.md)). Paylaşılan belgenin yeni bir alanı ya da yeni
bir nesne türü yeni şema numarası almaz, **adlı bir zorunlu uzantıyla** gelir; bir modülün (Mimari, CBS, Harita, Yol)
ya da bir eklentinin yeni verisi kendi **modül sürümünü** yükseltir (§6.1). Bir uzantı şunlarla tanımlanır:

- **Ad:** `kentos.<konu>` (`a–z 0–9 . _ -`); bir kez verilen ad başka bir anlama verilmez, kaldırılan uzantının adı da
  yeniden kullanılmaz.
- **Koşul:** yazıcı adı yalnız belge o uzantının içeriğini gerçekten taşıdığında listeye yazar; başka her çizim
  uzantısız ve eskisiyle bayt bayt aynıdır (`minReaderMinor` gibi, §3.2).
- **Okuyucu denetimi:** uzantının alanları yalnız ad listedeyken geçerlidir; ad listede değilken o alanlar bilinmeyen
  alandır (`unknown_field`), ad listedeyken alanların kuralları bu bölümün altına yazılır.
- **Örnekler:** `fixtures/kcad/v2`'de uzantılı geçerli bir dosya ve uzantının adı olmadan alanını taşıyan bozuk bir
  dosya; iki okuyucu (Rust `kentos_kcad::header::EXTENSIONS`, Python `KNOWN_EXTENSIONS`) adı birlikte öğrenir.

| Ad | Ne getirir | Hangi sürümle |
|---|---|---|
| `kentos.pens` | projenin adlı kalemleri, `settings.pens` ([ADR 9369](../adr/9369-line-weight-lists-own-weights-pens-and-screen-factor.md)) | KentOS, 30 Kasım 2026 |
| `kentos.symbol-places` | noktanın kendi sembol boyu ve dönüşü, nesnenin `symbolPlace`'i ([ADR 9377](../adr/9377-place-a-library-symbol.md)) | KentOS, 1 Aralık 2026 |
| `kentos.symbol-of` | noktanın sembolünün okuduğu nesne, nesnenin `symbolOf`'u ([ADR 9378](../adr/9378-zoning-signs-bound-to-decision-areas.md)) | KentOS, 1 Aralık 2026 |
| `kentos.hatch-backgrounds` | taramanın arka plan rengi, nesnenin `background`'u ([ADR 9382](../adr/9382-mpyy-hatches-and-hatch-background.md)) | KentOS, 1 Aralık 2026 |
| `kentos.annotative-inserts` | blok yerleştirmesinin ölçekleri, nesnenin `annotative`'i ([ADR 9385](../adr/9385-annotative-block-inserts.md)) | KentOS, 1 Aralık 2026 |
| `kentos.hatch-tiles` | karolu desenin çizimi, taramanın deseninin ve projenin deseninin `tile`'ı ([ADR 9388](../adr/9388-svg-and-raster-tile-hatch-patterns.md)) | KentOS, 1 Aralık 2026 |
| `kentos.hatch-pattern-categories` | projenin deseninin kategorisi, `category` ([ADR 9389](../adr/9389-hatch-pattern-categories-and-personal-library.md)) | KentOS, 1 Aralık 2026 |
| `kentos.working-elevation` | projenin çalışma kotu, `settings.workingElevation` ([ADR 9407](../adr/9407-xyz-geometry.md) §4) | KentOS, 3 Aralık 2026 |
| `kentos.xyz` | dokuz türün düzlem kotu `z`; spline'ın noktalarının, NURBS eğrisinin denetim ve uydurma noktalarının kotları `zs`, `fitZs` ([ADR 9407](../adr/9407-xyz-geometry.md) karar 18) | KentOS, 4 Aralık 2026 |
| `kentos.plan-parts` | nesnenin imar planındaki yeri, nesnenin `planPart`'ı ([ADR 9255](../adr/9255-zoning-plan-drawn-from-its-roads.md)) | KentOS, 16 Aralık 2026 |

**`kentos.pens`:** ayarların `pens`'i projenin kalem kalınlıklarıdır: 1 ile 64 arası kalem, her biri `name` (1–64
karakter, başında ve sonunda boşluk yok; harf büyüklüğü dışında, Türkçe I ile, tek) ve `weight` (kâğıtta mm,
float64, 0–100; başka kalemle aynı değil). Ayarlarda `arch`'tan sonra, `road`'dan önce (baytça) yazılır. Yazıcı adı
listeye yalnız proje bir kalem tanımlarken yazar. Ad listede değilken `pens` bilinmeyen alandır
(`broken/pens-without-extension.kcad`); boş liste, iki kez geçen ad ve aynı kalınlık `bad_value`
(`broken/pens-empty.kcad`, `pens-name-twice.kcad`, `pens-weight-twice.kcad`). Örnek `pens.kcad`. Nesne ve katman
kalınlığı kalemi anmaz, değeri tutar; kalem değerine ad verir.

**`kentos.symbol-places`:** nesnenin `symbolPlace`'i kendi sembolü (`symbol`) olan bir noktanın sembolünü kendi
boyunda ve dönüşüyle çizer: `{ size, unit, angle? }`. `size` float64, 0'dan büyük; `unit` `paper` (kâğıtta mm,
en çok 1000; çizim ölçeği yere çevirir) ya da `world` (metre, en çok 100 000); `angle` derece, doğudan saat
yönünün tersine, sembolün kendi dönüşüne eklenir, 0 ise yazılmaz. Anahtarlar profilin sırasıyla (uzunluk, sonra
bayt): `size`, `unit`, `angle`. Çizimin ve blok tanımlarının noktalarında olur. Yazıcı adı listeye yalnız bir
nesne onu taşırken yazar. Ad listede değilken `symbolPlace` bilinmeyen alandır
(`broken/symbol-places-without-extension.kcad`); çizgide, sembolü olmayan noktada, 0 boyda, bilinmeyen birimde ve
yazılmış 0 dönüşte `bad_value` (`symbol-places-on-a-line`, `-without-symbol`, `-size-zero`, `-unknown-unit`,
`-angle-zero`). Örnek `symbol-places.kcad`. Sütunlu aktarımda (§ nesnelerin sütunları) görünüşün `256` biti:
birim (0 kâğıt, 1 yer) bir tam sayı, boy ve dönüş iki float.

**`kentos.symbol-of`:** nesnenin `symbolOf`'u, kendi sembolü olan bir çizim noktasının sembolünün özniteliklerini
okuduğu nesnenin 16 baytlık kalıcı kimliğidir (İmar sembolü: karar alanı). Blok tanımının nesnesinde olmaz (orada
bilinmeyen alan). Yazıcı adı listeye yalnız bir nokta onu taşırken yazar. Ad listede değilken `symbolOf` bilinmeyen
alandır (`broken/symbol-of-without-extension.kcad`); alanda, sembolü olmayan noktada ve boş (sıfır) kimlikte
`bad_value` (`symbol-of-on-an-area`, `-without-symbol`, `-nil`). Örnek `symbol-of.kcad`. Sütunlu aktarımda görünüşün
512 biti: kimlik UUID metni. Okuyucu bağlı nesnenin varlığını denetlemez: bağı kopan nokta İmar planı denetiminde
“Bağsız sembol” olur.

**`kentos.hatch-backgrounds`:** nesnenin `background`'u, taramanın bölgesini deseninin altında dolduran renktir:
`#RRGGBB`, büyük harfle. Yalnız taramada olur; çizimin ve blok tanımlarının taramalarında. Yazıcı adı listeye yalnız bir
tarama onu taşırken yazar. Ad listede değilken `background` bilinmeyen alandır
(`broken/hatch-backgrounds-without-extension.kcad`); taramadan başka nesnede ve küçük harfli ya da biçimsiz renkte
`bad_value` (`hatch-backgrounds-on-a-polygon`, `-small-letters`). Örnek `hatch-backgrounds.kcad`. Sütunlu aktarımda
görünüşün 1024 biti: renk metni.

**`kentos.annotative-inserts`:** blok yerleştirmesinin `annotative`'i, yazının, ölçünün, kılavuzun ve taramanınki gibi
`{ at, scales }`'tir: yerleştirmenin yazıldığı çizim ölçeği ve öbür ölçeklerdeki noktası ve dönüşü. Kuralları öbür
ölçekli nesnelerinkidir (`kentos_contracts::annotative_problem`). Yalnız blok yerleştirmesinde olur; çizimin ve blok
tanımlarının yerleştirmelerinde. Yazıcı adı listeye yalnız ölçekli bir yerleştirme varken yazar. Ad listede değilken
`annotative` bilinmeyen alandır (`broken/annotative-inserts-without-extension.kcad`). Örnek `annotative-inserts.kcad`.
Sütunlu aktarımda yerleştirme kümesinin isteğe bağlı 6. alanı: JSON metni.

**`kentos.hatch-tiles`:** taramanın deseninin (`pattern`) ve projenin desenlerinin (`settings.hatchPatterns`)
`tile`'ı karolu desenin çizimidir: `{ kind, size, asset, spacing?, stagger? }`, anahtarlar bu sırayla. `kind` `svg` ya da
`raster`; `asset` stil kitaplığındaki öğenin kimliği (boş değil, başında ve sonunda boşluk yok, en çok 200 harf); `size`
desenin biriminde çizimin eni (0'dan büyük, en çok 10⁶); `spacing` yalnız SVG'de, x ve y aralığı (her biri 0'dan büyük);
`stagger` yalnız SVG'de ve doğruyken yazılır. Karolu desenin çizgi ailesi (`lines`) olmaz; projenin deseninde `lines`
yazılmaz. Yazıcı adı listeye yalnız bir tarama ya da projenin bir deseni karoluyken yazar. Ad listede değilken `tile`
bilinmeyen alandır (`broken/hatch-tiles-without-extension.kcad`, önce ayarlarınki); aileli karo ve aralıklı görüntü karosu
`bad_value` (`hatch-tiles-with-lines`, `-raster-spacing`). Örnek `hatch-tiles.kcad`. Sütunlu aktarımda taramanın ek JSON
nesnesinin (OPT[6]) `tile` anahtarı; çekirdeğin şekil paketinde tür 39.

**`kentos.hatch-pattern-categories`:** projenin desenlerinin (`settings.hatchPatterns`) `category`'si `/` ile ayrılan
bir yoldur (`Arazi/Sulak alan`): parçaları boş değil, başında ve sonunda boşluk yok, tümü en çok 100 harf. Yazıcı adı
listeye yalnız bir desenin kategorisi varken yazar. Ad listede değilken `category` bilinmeyen alandır
(`broken/hatch-pattern-categories-without-extension.kcad`); boş parça `bad_value` (`-empty-part`). Örnek
`hatch-pattern-categories.kcad`.

**`kentos.working-elevation`:** ayarların `workingElevation`'ı projenin çalışma kotudur: bir komut Z'li ve Z'siz
köşeleri bir nesnede birleştirirken `work` seçilirse Z'siz köşelerin aldığı kot, çizimin biriminde. Değer sonlu bir
float64'tür; yokken 0'dır (`cad.settings.set` 0'ı ayarı kaldırarak yazar). Ayarlarda 16 harfli tek anahtardır:
`secondCustomCrs`'ten sonra, `monitoringReviews`'tan önce. Yazıcı adı listeye yalnız proje çalışma kotunu adlandırırken yazar. Ad listede
değilken `workingElevation` bilinmeyen alandır (`broken/working-elevation-without-extension.kcad`). Örnek
`working-elevation.kcad`.

**`kentos.xyz`:** daire, yay, elips, yazı, tarama, blok yerleştirme, kılavuz, tablo ve resim kendi düzleminin Z'sini
taşır: nesnenin `z`'si, sonlu bir float64, çizimin biriminde. Merkez, yerleştirme noktası, köşeler ve sınır o
düzlemdedir; `z` yokken nesne XY'dir. Spline'ın noktalarının kotları `zs`, NURBS eğrisinin denetim noktalarınınki `zs`,
uydurma noktalarınınki `fitZs`'tir: her biri noktaları kadar öğeli bir listedir, kotu olmayan nokta `null`'dur (§6.6'nın
yol kotları gibi). `fitZs` yalnız `fit` ile yazılır. Kurallar çizimin ve blok tanımlarının nesnelerinde aynıdır.
Yazıcı adı listeye yalnız bir nesne düzlem kotu ya da eğri kotu taşırken yazar. Ad listede değilken `z` (noktanınki
dışında), `zs` (yolunki dışında) ve `fitZs` bilinmeyen alandır (`broken/xyz-without-extension.kcad`). Ad listedeyken de
çizginin `z`'si bilinmeyen alandır, çünkü çizginin kotları uçlarınındır (`-z-on-a-line`). Noktalarından az ya da çok
kot `bad_value`'dur (`-spline-zs-short`, `-nurbs-zs-long`, `-fit-zs-short`); `fit`'siz `fitZs` de öyledir
(`-fit-zs-without-fit`). Örnek `xyz.kcad`; bloktaki dairenin `z`'si −1,5, elipsin `z`'si −0'dır.

**`kentos.plan-parts`:** nesnenin `planPart`'ı çizimin imar planında ne olduğudur: `boundary` (plan sınırı; alan,
çoklu çizgi ya da daire), `road` (yol aksı; çizgi, çoklu çizgi, yay ya da daire), `divider` (bölme çizgisi; çizgi,
çoklu çizgi ya da yay), `block` (yollardan doğan ada; alan), `area` (elle çizilmiş alan; alan), `edge` (sınırsız planda
yolların dış kenarı; alan). Yalnız çizimin nesnelerinde olur; blok tanımının nesnesinde bilinmeyen alandır
(`broken/plan-parts-in-a-block.kcad`). Yazıcı adı listeye yalnız bir nesne onu taşırken yazar. Ad listede değilken
`planPart` bilinmeyen alandır (`-without-extension`); alan olan yolda, çizgi olan adada ve bilinmeyen sözcükte
`bad_value` (`-road-on-an-area`, `-block-on-a-line`, `-unknown-part`). Örnek `plan-parts.kcad`. Okuyucu adaların
yollardan yeniden çıkıp çıkmadığını denetlemez: kaydedilmiş adalar olduğu gibi okunur. Sütunlu aktarımda görünüşün 2048
biti: listedeki sırası bir tam sayı.

`scripts/dev/kcad_frozen.py` (`make guard`) Rust kodlayıcısında ya da bağımsız okuyucuda 257'den yeni bir şema
sabitini reddeder.

### 3.7 Bütünlük

- Dosyanın son 32 baytı, kendisinden önceki **bütün baytların** (başlık ve yük) SHA-256 özetidir (FIPS 180-4).
- Özet **bozulmayı** yakalar: disk hatası, yarım kopya, aktarımda değişen bayt. **İmza değildir**; dosyayı kimin yazdığını kanıtlamaz, kasıtlı değişikliğe karşı koruma vermez (`FILE-12`). İmza ya da şifreleme ileride ayrı bir zorunlu uzantı olur.

## 4. Okuma sırası

Okuyucu şu sırayla denetler ve ilk tutmayan denetimin hata kodunu (§9) verir:

1. Dosya boşsa `empty`.
2. İlk 9 bayt imza değilse: ilk 5 bayt `89 4B 43 41 44` ise (dosya imzanın başından kısaysa `truncated`, değilse `damaged_signature`); başka her durumda `not_kcad`.
3. Dosya 36 bayttan kısaysa `truncated`.
4. `major ≠ 2` ise `unsupported_version`.
5. `minReaderMinor` okuyucunun küçük sürümünden büyükse `newer_version`.
6. `headerLength < 36` ise `bad_header`.
7. `payloadLength` ya da `decodedLength` 2³⁰'dan büyükse `too_large`.
8. Dosya boyu `headerLength + payloadLength + 32`'den küçükse `truncated`, büyükse `trailing_data`.
9. SHA-256 tutmuyorsa `hash_mismatch`.
10. `minor < minReaderMinor`, `flags ≠ 0`, `extensionCount > 64` ya da uzantı listesi bozuksa `bad_header`.
11. `encoding ≠ 1` ise `unknown_encoding`; `codec ≠ 0` ise `unknown_codec`; `decodedLength ≠ payloadLength` ise `bad_header`.
12. Listede okuyucunun bilmediği bir ad varsa `unknown_extension`; ileti bilinmeyen adları söyler (§3.6.1).
13. Yük §5'e göre çözülür ve §6'ya göre denetlenir.

- Özet (9) başlığın alanları yorumlanmadan önce denetlenir; bozuk bir başlık yanıltıcı bir hataya yol açmaz.
- Aynı dosyada birden çok kural bozuksa 13. adımda **hangisinin** bildirileceği tanımlı değildir; okuyucular yalnız dosyayı reddetmekte anlaşır. Örnek dosyaların her biri tek bir kuralı bozar.
- Okuyucu dosyayı **ya bütünüyle açar ya hiç açmaz**: yarım okunmuş bir çizim açık çizimin yerine geçmez (`FILE-20`).

## 5. KentOS CBOR profili 1

Yük, RFC 8949 CBOR'unun bu bölümle daraltılmış bir alt kümesidir. Profil **belirlenimlidir**: aynı belge (aynı alan değerleri, aynı nesne sırası) her yazıcıda **aynı baytlara** kodlanır (RFC 8949 §4.2.1 “core deterministic encoding” ve aşağıdaki ek kurallar). Okuyucu profilin her kuralını denetler; profile uymayan bir yük geçerli CBOR olsa da reddedilir.

### 5.1 İzin verilen türler

| Ana tür | Anlamı | Profilde |
|---|---|---|
| 0 | işaretsiz tam sayı | var; en kısa biçim |
| 1 | negatif tam sayı | var; en kısa biçim |
| 2 | bayt dizgisi | yalnız şemanın bayt istediği yerde (kimlikler, özet); belirli uzunluk |
| 3 | metin dizgisi | var; UTF-8; belirli uzunluk |
| 4 | dizi | var; belirli uzunluk |
| 5 | harita | var; belirli uzunluk; yalnız metin anahtar; sıralı; yinelenmez |
| 6 | etiket | **yok** (`tag`) |
| 7 | basit ve kayan noktalı | yalnız `F4` false, `F5` true, `F6` null ve `FB` binary64 |

- Ek bilgi 28–30 ayrılmıştır, yerinde olmayan `FF` (kırma) ve 0, 1, 6, 7 ana türlerinde 31 iyi biçimli değildir: `malformed`.
- 2–5 ana türlerinde belirsiz uzunluk (ek bilgi 31) yasaktır: `indefinite_length`.
- `F7` (undefined), `E0`–`F3` ve `F8` basit değerleri yasaktır: `simple_value`.
- `F9` (float16) ve `FA` (float32) yasaktır: `narrow_float`.

### 5.2 Belirlenimli kodlama

- **En kısa tam sayı ve uzunluk:** bir öğenin argümanı (tam sayının değeri ya da dizgi, dizi, harita uzunluğu) 0–23 ise ilk bayta gömülür; 24–255 bir, 256–65 535 iki, 65 536–2³²−1 dört, daha büyüğü sekiz ek baytla yazılır. Daha uzun biçim `non_shortest`'tir.
- **Belirli uzunluk:** her dizgi, dizi ve harita uzunluğunu önden yazar.
- **Harita anahtarları** metindir (`non_text_key`) ve **kodlanmış anahtar baytlarına göre sözlük sırasındadır** (RFC 8949 §4.2.1). Metin anahtarlarda bu şuna eşittir: önce UTF-8 uzunluğu kısa olan, uzunluk eşitse baytça küçük olan. Örnek: `p` < `zs` < `uid` < `attrs` < `layerId` < `lineWeight`.
  - Sırasız anahtar `unsorted_keys`, aynı anahtarın ikinci kez gelmesi `duplicate_key`'dir. Sıra kodlanmış baytlarla denetlendiği için iki denetim tek karşılaştırmadır.
- **Yok olan değer yazılmaz:** isteğe bağlı bir alanın değeri yoksa anahtar da yoktur. Şemalı alanlarda `null` yazılmaz (§6); tek istisna köşe kotlarının listesidir: `zs` köşe başına bir öğe taşır, kotsuz köşe `null`'dır (§6.6).
- Dosyada zaman damgası, rastgele sayı ya da yazıcıya özgü bilgi yoktur; aynı belge her kayıtta aynı baytları verir.

### 5.3 Sayılar

- **Kayan noktalı sayılar her zaman binary64'tür** (`FB` + 8 bayt, IEEE 754, büyük sonlu). Değer daha dar bir biçime kayıpsız sığsa da (`1.0`, `0.5`) daraltılmaz. Koordinatlar ve bütün şemalı float alanları bit bit korunur (`FILE-06`).
- **NaN, +∞ ve −∞ hiçbir yerde yazılamaz** (`non_finite`). Çizim geometrisi sonlu sayıdır; JSON ile çalışan istemciler de bu değerleri taşıyamaz.
- **−0 yazılabilir ve olduğu gibi korunur** (`80 00 … 00` işaret biti). Okuyucu −0'ı +0'a çevirmez; −0 ile +0 farklı dosya baytları verir.
- **Tam sayılar** şemanın verdiği aralıktadır (§6); şemalı bir float alanına tam sayı yazılamaz (`wrong_type`), şemalı bir tam sayı alanına float yazılamaz.
- **Kesin ondalık ve hisse değerleri** float olarak yazılmaz. Belge şemalarında (2, 3, 4) böyle bir alan yoktur (öznitelikler metindir). Eklendiğinde sözleşmedeki kesin biçimleriyle yazılır: ondalık, üssüz ondalık metin (`"748.5151"`, `DecimalString`); hisse, pay ve paydası ondalık metin olan harita (`ShareValue`) (CLAUDE.md §23.1).

### 5.4 Metin

Metin dizgileri geçerli UTF-8 olmalıdır: aşırı uzun biçim, vekil (surrogate) kod noktası ve yarım karakter yasaktır (`invalid_utf8`). Metin normalleştirilmez; bayt bayt korunur.

### 5.5 Sınırlar

| Sınır | Değer | Aşılırsa |
|---|---|---|
| Yük ve çözülmüş yük | 2³⁰ bayt | `too_large` |
| İç içe dizi ve harita derinliği (en dıştaki harita 1) | 64 | `too_deep` |
| Bir dizinin öğe ya da bir haritanın çift sayısı | 2²⁴ (16 777 216) | `too_long` |
| Bir metin ya da bayt dizgisinin boyu | 2²⁴ bayt | `too_long` |

- Önce sınır, sonra yükte kalan bayt denetlenir: `n` öğeli bir dizi için en az `n`, `n` çiftli bir harita için en az `2n`, `n` baytlık bir dizgi için `n` bayt kalmalıdır; kalmıyorsa `cbor_truncated`. Okuyucu bu yüzden dosyanın beyan ettiği uzunluğa göre hiçbir zaman dosyanın kendisinden büyük bellek ayırmaz.
- Yük tek bir öğedir; öğeden sonra bayt kalırsa `cbor_trailing`, öğe yükün sonunu aşarsa `cbor_truncated`.

### 5.6 Etiket yok

Profil hiçbir CBOR etiketi kullanmaz. ADR 0014 kimlikler için UUID etiketini (37) önermişti; kullanılmadı:

- Şema her alanın ne olduğunu zaten söyler: `uid` her zaman 16 baytlık UUID'dir, etiket yeni bilgi taşımaz.
- Etiket her nesneye 2 bayt ekler ve profile “bu etiket nerede geçerli” kuralını getirir.
- Genel CBOR araçları etiketsiz dosyayı da çözer; kimlik 16 baytlık bayt dizgisi olarak görünür.

## 6. Belge şeması 2–8

### 6.1 Kök

Yük, üç (şema 254'ten beri en çok dört) anahtarlı bir haritadır (anahtarlar kodlanmış sırasıyla):

| Anahtar | Tür | Değer |
|---|---|---|
| `format` | metin | `"kentos.document"`; değilse `schema_format` |
| `modules` | harita, isteğe bağlı | modül sürümleri (şema 254, aşağıda); şema 2–253 yükünde bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/modules-in-schema-253.kcad`) |
| `version` | tam sayı | desteklenen belge şemaları (`SCHEMAS`, en yenisi `257`); değilse `schema_version` (`fixtures/kcad/v2/broken/schema-version-258.kcad`). Okuyucunun bildiğinden yeni bir şema “bozuk” değil “daha yeni bir sürümle yazılmış” iletisini alır |
| `document` | harita | belge (§6.2) |

`format`, `modules` ve `version` sıralamada `document`'ten önce gelir: okuyucu belgenin kendisini okumadan şema sürümünü ve modül sürümlerini bilir.

**Şema 254, modül sürümleri** ([ADR 8054 §10](../adr/8054-phase-1-memory-and-build-bottlenecks.md)): `modules`, her modülün (`arch` mimari, `gis` CBS, `map` harita, `road` yol) ve `ext` altında her `.kek` eklentisinin kendi verisinin sürümüdür. Bir modülün yeni verisi artık belge şemasını değil kendi sürümünü yükseltir: öbür modüllerin okuyucusu buna takılmaz.

- Değerler 1–65535 arası tam sayılardır; sürümünü yükseltmemiş modül yazılmaz (`0`: `bad_value`, `broken/modules-zero.kcad`); `modules` ve `ext` boş olamaz (`bad_value`, `broken/modules-empty.kcad`).
- Okuyucu bildiğinden yeni bir modül sürümünü, tanımadığı bir modülü ve bir eklentinin verisini **reddeder** ve bunu bozukluk değil daha yeni bir sürümle yazılmış dosya olarak söyler (`schema_version`; `broken/modules-road-newer.kcad`, `modules-unknown-module.kcad`, `modules-extension.kcad`): ileti modülün ya da eklentinin adını verir.
- **CBS verisi sürüm 1** ([ADR 8057 §15](../adr/8057-phase-3-extension-packages.md)), yükseltilen ilk modül sürümü: katmanın türetim kaydının (şema 106) `extension`'ı (`{extension, version, digest}`: katmanı yapan eklenti aracının eklentisi, sürümü ve paketinin içerik özeti; araç o eklentinin aracı olmalı) ve `environment`'ı (kodun çalıştığı ortam, en çok 200 karakterlik tek satır). Yazıcı bu alanlardan birini taşıyan türetim varken `modules`'e `gis: 1` yazar (şema en az 254); `modules`'süz yükte iki alan bilinmeyen alandır (`unknown_field`, `broken/derivation-extension-without-gis.kcad`), başka bir eklentinin sabitlemesi bozuktur (`bad_value`, `broken/derivation-extension-other-tool.kcad`). Şema 254'ün ilk geçerli örneği `extension-derivation.kcad`. Öbür modüllerin sürümleri `0`'dır: onları yazan `modules` reddedilir.
- **CBS verisi sürüm 2** ([ADR 9101 §3](../adr/9101-data-layers.md)): katman düğümünün `data`'sı, veri katmanının tablosudur.
  JSON'uyla, yalnız katmanda yazılır; satırları dosyada değil kaynağındadır. Alanları:
  - `driver`: `gpkg` ya da `postgis`;
  - `address`: GeoPackage'ın mutlak yolu ya da `postgresql://kullanıcı@sunucu:port/veritabanı`; parola taşımaz;
  - `relative`: yalnız dosyada, `/` ile;
  - `table`, `key`;
  - `geometry`: `{column, typeName (büyük harfle OGC adı), srid?, z?, m?}`;
  - `extent`: tablonun kataloğunun son söylediği kutu, tablonun sisteminde;
  - `readOnly`.

  Bayraklar yalnız `true` yazılır. Yazıcı veri katmanı varken `modules`'e `gis: 2` yazar. Örnek dosya `data-layers.kcad`
  (bir PostGIS, iki GeoPackage tablosu, biri grupta). Reddedilenler:
  - `modules`'süz yükte `data` bilinmeyen alandır (`unknown_field`, `broken/data-layer-without-gis.kcad`);
  - grubun tablosu (`broken/data-layer-on-group.kcad`);
  - adreste parola (`broken/data-layer-password.kcad`);
  - yazılmış `false` (`broken/data-layer-false-written.kcad`);
  - servisi de olan katman (`broken/data-layer-and-service.kcad`);
  - tanınmayan geometri türü (`broken/data-layer-type.kcad`);
  - ters çevrilmiş kutu (`broken/data-layer-extent.kcad`).
- **CBS verisi sürüm 3** ([ADR 9104 §2](../adr/9104-transactions.md)): ayarların `editGrouping`'i, veri katmanlarının
  düzenleme oturumlarının nasıl birlikte gittiğidir: `layer` (her katman ayrı), `source` (aynı kaynaktakiler birlikte) ya
  da `all` (bütün katmanlar birlikte). Yalnız proje seçtiyse yazılır; yazıcı o zaman `modules`'e `gis: 3` yazar. CBS
  verisi sürüm 2'nin yükünde anahtar bilinmeyen alandır (`unknown_field`, `broken/edit-grouping-in-gis-2.kcad`),
  bilinmeyen değer `bad_value`'dur (`broken/edit-grouping-unknown.kcad`). Örnek dosya `edit-grouping.kcad`.
- **CBS verisi sürüm 4** ([ADR 9105 §4](../adr/9105-layer-classes.md)): katman düğümünün `classCounts`'u (Nesne sayısını
  göster): katman ağacı katmanın ve stilindeki her sınıfın kaç nesne tuttuğunu söyler. Yalnız `true` yazılır, yalnız
  katmanın olur; bir katmanda varsa yazıcı `modules`'e `gis: 4` yazar. CBS verisi sürüm 3'ün yükünde anahtar bilinmeyen
  alandır (`unknown_field`, `broken/class-counts-in-gis-3.kcad`); yazılmış `false` (`broken/class-counts-false.kcad`) ve
  grupta olması (`broken/class-counts-on-group.kcad`) `bad_value`'dur. Örnek dosya `class-counts.kcad`. Sınıfların açık
  ya da kapalı olması stilin opak işleyicisindedir (`enabled`, `otherEnabled`); dosya biçimi onu yorumlamaz.
- **CBS verisi sürüm 5** ([ADR 9114 §1](../adr/9114-text-tables.md)): veri katmanının `text`'i, satırları yazı olan
  tablonun hangi sütunlarının yazının metnini, yüksekliğini, açısını, hizasını ve genişlik çarpanını tuttuğu. Yazıcı
  `gis: 5` yazar; CBS verisi sürüm 4'ün yükünde bilinmeyen alandır (`broken/text-table-in-gis-4.kcad`). Örnek dosya
  `text-tables.kcad`.
- **CBS verisi sürüm 6** ([ADR 9135](../adr/9135-relation-parent-keys.md)): ilişkinin `parentKey`'i, alt alanın tuttuğu
  değerin üst katmanın hangi alanı olduğu (kurumun kendi kodu, örneğin mahalle kodu); yoksa alt alan üst nesnenin kalıcı
  kimliğini tutar ve anahtar yazılmaz. Okuyucu yalnız biçimini denetler: boş olamaz, en çok 64 karakterdir. Bir
  ilişkide varsa yazıcı `modules`'e `gis: 6` yazar. CBS verisi sürüm 5'in yükünde bilinmeyen alandır (`unknown_field`,
  `broken/relation-key-in-gis-5.kcad`); boş anahtar `bad_value`'dur (`broken/relation-key-blank.kcad`). Örnek dosya
  `relation-keys.kcad`.
- **CBS verisi sürüm 7** ([ADR 9192](../adr/9192-one-source-catalog.md)): katman düğümünün `origin`'i, katmanın
  nesnelerinin kopyalandığı kaynak: biçim (`driver`: `gpkg`, `shp`, `postgis`…), dosyanın tam yolu ya da veritabanının
  parolasız adresi (`address`), okunan tablo (`table`, tek tablolu dosyada yazılmaz), dosyanın okunduğundaki SHA-256'sı
  (`sha256`, veritabanında yazılmaz) ve okunduğu zaman (`at`, UTC, saniyesiyle). Kaynak bağlı değildir, ona bir şey
  yazılmaz. Yalnız katmanın olur; bir katmanda varsa yazıcı `modules`'e `gis: 7` yazar. CBS verisi sürüm 6'nın yükünde
  bilinmeyen alandır (`unknown_field`, `broken/layer-origin-in-gis-6.kcad`); grupta olması
  (`broken/layer-origin-on-group.kcad`), parolalı adres (`broken/layer-origin-password.kcad`) ve başka biçimde özet
  (`broken/layer-origin-digest.kcad`) `bad_value`'dur. Örnek dosya `layer-origins.kcad`.
- Yazıcı `modules`'ü yalnız bir modül sürümünü yükselttiğinde, şema en az `254` olarak yazar; başka her çizim eskisiyle bayt bayt aynıdır.

**Şema 255, araç katmanları** (kullanım incelemesi UR-003): ayarların `toolLayers`'ı, ölçü (`dimension`), yazı (`text`) ve taramanın (`hatch`) çizildiği katmanın kimliğidir; boş liste yazılmaz, bir araç bir kez, katman kimliği boş olmaz (`bad_value`; `broken/tool-layers-tool-twice.kcad`, `tool-layers-blank-layer.kcad`); şema 254'te bilinmeyen alandır (`broken/tool-layers-in-schema-254.kcad`). Örnek `tool-layers.kcad`. Verilmezse araçlar etkin katmana çizer.

**Şema 256, katmanın mobildeki yeri** (ADR 9198, AY-08): katmanın ya da grubun `mobile`'ı (§6.5) yalnız `edit` (mobil uygulama veri tablosunun satırlarını düzenler) ya da `hide`'dır (mobilde yoktur); gösterilen düğümde alan yazılmaz (`show` `bad_value`: `broken/layer-mobile-show.kcad`; bilinmeyen değer `broken/layer-mobile-unknown.kcad`). Gizlenen grup altındakilerle gizlenir. `edit`'i hangi katman türünün alacağı biçimin değil komutun kuralıdır (`cad.layers.set`, `mobile_not_offered`). Yazıcı `256`'yı **yalnız bir düğümde bu alan varken** yazar; başka her çizim eskisiyle bayt bayt aynıdır. Şema 255 yükünde bilinmeyen alandır (`unknown_field`, `broken/layer-mobile-in-schema-255.kcad`). Örnek dosya `layer-mobile.kcad`.

**Şema 257, noktanın adı** (ADR 9314): yazının `labelOf`'u `labelScale`'siz yazılabilir; böyle bağlı yazı bir noktanın adıdır, noktası taşınınca kayar, metni noktanın adıdır (kural belgenindir, biçimin değil). Ölçek nesnesiz yazılmaz (`bad_value`), eskisi gibi. Yazıcı `257`'yi **yalnız ölçeksiz bağlı bir yazı varken** yazar; başka her çizim eskisiyle bayt bayt aynıdır. Şema 256 yükünde ölçeksiz bağ `bad_value`'dur (`broken/name-links-in-schema-256.kcad`). Tipli sütunlar ölçeğin yerine NaN yazar. Örnek dosya `name-links.kcad`.

**Şema 3**, şema 2'nin kendisi ve nesnenin kendi çizgi kalınlığıdır (`lineWeight`, §6.6; ADR 0139). Yazıcı `3`'ü **yalnız bir nesnenin kendi kalınlığı varken** yazar; başka her çizim şema 2'dir ve eskisiyle bayt bayt aynıdır, bu yüzden şema 2 okuyucusu onu açmaya devam eder. Şema 2 yükünde `lineWeight` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/line-weight-in-schema-2.kcad`).

**Şema 4**, şema 3'ün kendisi ve köşe kotlarıdır (çizgide `za`, `zb`; çoklu çizgide, alanda ve alanın deliğinde `zs`; §6.6; ADR 0142). Yazıcı `4`'ü **yalnız bir nesnede köşe kotu alanı varken** yazar: bir çizginin bir ucunun kotu, bir çoklu çizginin, alanın ya da alanın bir deliğinin `zs`'i (hepsi `null` olan bir `zs` de alandır). Başka her çizim şema 2 ya da 3'tür ve eskisiyle bayt bayt aynıdır, bu yüzden eski okuyucular kotsuz çizimi açmaya devam eder. Şema 2 ve 3 yükünde kot alanları bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/elevation-in-schema-2.kcad`, `elevation-in-schema-3.kcad`). Şema 4 şema 3'ü kapsar: nesnenin kendi kalınlığı orada da yazılır.

**Şema 5**, şema 4'ün kendisi ve çok parçalı alandır (`polygon`'un `parts`'ı, §6.6; ADR 0143). Yazıcı `5`'i **yalnız bir alanın `parts` alanı varken** yazar (boş bir `parts` da alandır). Başka her çizim şema 2, 3 ya da 4'tür ve eskisiyle bayt bayt aynıdır. Şema 2, 3 ve 4 yükünde `parts` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/parts-in-schema-4.kcad`): eski okuyucu çok parçalı alanı sessizce tek parçaya indirmez, dosyayı açmaz. Şema 5 şema 4'ü kapsar: köşe kotu ve nesne kalınlığı orada da yazılır.

**Şema 6**, şema 5'in kendisi ve bloklardır: belgenin `blocks` alanı (§6.2, §6.9) ve `insert` nesne türü (§6.6; ADR 0144). Yazıcı `6`'yı **yalnız çizimde bir blok tanımı varken** yazar; tanımsız bir yerleştirme zaten yazılamaz (`unknown_block`). Başka her çizim şema 2–5'tir ve eskisiyle bayt bayt aynıdır. Şema 2–5 yükünde `blocks` bilinmeyen alan (`unknown_field`, `fixtures/kcad/v2/broken/blocks-in-schema-5.kcad`), `insert` bilinmeyen türdür (`unknown_kind`, `insert-in-schema-5.kcad`): eski okuyucu blokları sessizce düşürmez, dosyayı açmaz. Şema 6 şema 5'i kapsar: parçalı alan, köşe kotu ve nesne kalınlığı orada da, tanımların nesnelerinde de yazılır.

**Şema 7**, şema 6'nın kendisi ve yazı ekleridir: yazının `align`, `widthFactor` ve `mask`'ı (§6.6), öznitelik tanımının `align` ve `widthFactor`'ı (§6.9; ADR 0145). Yazıcı `7`'yi **yalnız bir yazıda ya da öznitelik tanımında bu alanlardan biri varken** yazar, belgenin ya da bir blok tanımının yazısında. Başka her çizim şema 2–6'dır ve eskisiyle bayt bayt aynıdır. Şema 2–6 yükünde bu alanlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/text-align-in-schema-6.kcad`, `attribute-align-in-schema-6.kcad`): eski okuyucu hizalı yazıyı sessizce sol alt noktasına taşımaz, dosyayı açmaz. Şema 7 şema 6'yı kapsar.

**Şema 8**, şema 7'nin kendisi ve kılavuzdur: `leader` nesne türü (§6.6; ADR 0146). Yazıcı `8`'i **yalnız çizimde ya da bir blok tanımında kılavuz varken** yazar. Başka her çizim şema 2–7'dir ve eskisiyle bayt bayt aynıdır. Şema 2–7 yükünde `leader` bilinmeyen türdür (`unknown_kind`, `fixtures/kcad/v2/broken/leader-in-schema-7.kcad`): eski okuyucu kılavuzu sessizce düşürmez, dosyayı açmaz. Şema 8 şema 7'yi kapsar.

**Şema 9**, şema 8'in kendisi ve yeni ölçülerdir: ölçünün (`dimension`) beş yeni türü (`ordinate`, `arcLength`, `jogged`, `azimuth`, `slope`), zemini (`mask`) ve eğim ölçüsünün iki kotu (`za`, `zb`; §6.6; ADR 0147). Yazıcı `9`'u **yalnız belgenin ya da bir blok tanımının bir ölçüsünde bunlardan biri varken** yazar. Başka her çizim şema 2–8'dir ve eskisiyle bayt bayt aynıdır. Şema 2–8 yükünde yeni türler bilinmeyen değerdir (`bad_value`, `fixtures/kcad/v2/broken/dimension-ordinate-in-schema-8.kcad`), yeni alanlar bilinmeyen alandır (`unknown_field`, `dimension-mask-in-schema-8.kcad`): eski okuyucu yeni ölçüyü sessizce başka bir ölçü olarak çizmez, dosyayı açmaz. Şema 9 şema 8'i kapsar.

**Şema 10**, şema 9'un kendisi ve katmanın kendi kenetidir: katman düğümünün `snap` alanı (§6.5; ADR 0163 §4). Yazıcı `10`'u **yalnız bir katmanın `snap`'ı varken** yazar. Başka her çizim şema 2–9'dur ve eskisiyle bayt bayt aynıdır. Şema 2–9 yükünde `snap` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/layer-snap-in-schema-9.kcad`): eski okuyucu, yazarının kenedini kapattığı katmana sessizce kenetlenmez, dosyayı açmaz. Şema 10 şema 9'u kapsar.

**Şema 11**, şema 10'un kendisi ve yerel projenin çizim birimidir: proje ayarlarının `drawingUnit` alanı (§6.4; ADR 0165 §2). Yazıcı `11`'i **yalnız ayarlar bir birim adlandırırken** yazar (uygulamalar metreyi yazmaz). Başka her çizim şema 2–10'dur ve eskisiyle bayt bayt aynıdır. Şema 2–10 yükünde `drawingUnit` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/drawing-unit-in-schema-10.kcad`): eski okuyucu milimetreyle yazılıp okunan bir çizimin sayılarını sessizce metre diye göstermez, dosyayı açmaz. Geometri her şemada metrededir; birim yalnız yazılan ve gösterilen sayıların birimidir. Şema 11 şema 10'u kapsar.

**Şema 12**, şema 11'in kendisi ve projenin ikinci koordinat sistemidir: proje ayarlarının `secondSrid` alanı (§6.4; ADR 0167 §1). Yazıcı `12`'yi **yalnız projenin ikinci sistemi varken** yazar. Başka her çizim şema 2–11'dir ve eskisiyle bayt bayt aynıdır. Şema 2–11 yükünde `secondSrid` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/second-srid-in-schema-11.kcad`): eski okuyucu dosyayı açıp bir sonraki kayıtta ikinci sistemi sessizce düşürmez, dosyayı açmaz. Şema 12 şema 11'i kapsar.

**Şema 13**, şema 12'nin kendisi ve projenin kendi koordinat sistemleriyle datum seçimleridir: proje ayarlarının `customCrs`, `secondCustomCrs` ve `datumTransforms` alanları (§6.4, §6.4.1; ADR 0168). Yazıcı `13`'ü **yalnız bu alanlardan biri varken** yazar. Başka her çizim şema 2–12'dir ve eskisiyle bayt bayt aynıdır. Şema 2–12 yükünde bu alanlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/custom-crs-in-schema-12.kcad`): eski okuyucu kendi sistemi olan bir projeyi koordinat sistemi yokmuş gibi açmaz. Şema 13 şema 12'yi kapsar.

**Şema 14**, şema 13'ün kendisi ve projenin ölçme ayarlarıdır: proje ayarlarının `survey` alanı (§6.4, §6.4.2; ADR 0169 §3). Yazıcı `14`'ü **yalnız projenin ölçme ayarı varken** yazar. Başka her çizim şema 2–13'tür ve eskisiyle bayt bayt aynıdır. Şema 2–13 yükünde `survey` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/survey-in-schema-13.kcad`): eski okuyucu karneyi başka bir refraksiyon katsayısıyla ve toleranssız indirgemez, dosyayı açmaz. Şema 14 şema 13'ü kapsar.

**Şema 15**, şema 14'ün kendisi ve ölçme ayarlarının poligon toleranslarıdır: `survey`'in `twoWay`, `traverseAngle` ve `traverseCoord`'u (§6.4.2; ADR 0169 §3). Yazıcı `15`'i **yalnız bunlardan biri varken** yazar. Başka her çizim şema 2–14'tür ve eskisiyle bayt bayt aynıdır. Şema 14 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/survey-traverse-in-schema-14.kcad`): eski okuyucu poligonu toleranssız denetlemez, dosyayı açmaz. Şema 15 şema 14'ü kapsar.

**Şema 16**, şema 15'in kendisi ve ölçme ayarlarının zeminidir: `survey`'in `groundHeight` ve `reduceToGrid`'i (§6.4.2; ADR 0171 §2, §4). Yazıcı `16`'yı **yalnız bunlardan biri varken** yazar. Başka her çizim şema 2–15'tir ve eskisiyle bayt bayt aynıdır. Şema 15 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/survey-ground-in-schema-15.kcad`): eski okuyucu zemin değerlerini başka bir yükseklikte vermez, ölçülen uzunlukları düzleme indirmeden bırakmaz, dosyayı açmaz. Şema 16 şema 15'i kapsar. Örnek dosya `survey-ground.kcad`.

**Şema 17**, şema 16'nın kendisi ve çok parçalı çoklu çizgiyle çok noktalı nesnedir: `polyline`'ın ve `point`'in `parts`'ı (§6.6; ADR 0174). Yazıcı `17`'yi **yalnız belgenin ya da bir blok tanımının bir çoklu çizgisinin ya da noktasının `parts` alanı varken** yazar. Başka her çizim şema 2–16'dır ve eskisiyle bayt bayt aynıdır. Şema 2–16 yükünde çoklu çizginin ve noktanın `parts`'ı bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/polyline-parts-in-schema-16.kcad`, `point-parts-in-schema-16.kcad`): eski okuyucu çok parçalı çizgiyi sessizce ilk parçasına indirmez, dosyayı açmaz. Şema 17 şema 16'yı kapsar. Örnek dosya `multi-part-lines.kcad`.

**Şema 18**, şema 17'nin kendisi ve bir nesnenin etiketini yazan yazıdır: `text`'in `labelOf`'u ve `labelScale`'i (§6.6; ADR 0175 §4). Yazıcı `18`'i **yalnız belgenin bir yazısında bu alanlar varken** yazar. Başka her çizim şema 2–17'dir ve eskisiyle bayt bayt aynıdır. Şema 2–17 yükünde yazının `labelOf`'u ve `labelScale`'i bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/text-label-of-in-schema-17.kcad`): eski okuyucu bağlı yazıyı sessizce bağsız açmaz, dosyayı açmaz. Bir blok tanımının yazısında iki alan her şemada bilinmeyen alandır (`block-text-label-of.kcad`): tanımın nesnelerinin kalıcı kimliği yoktur. Şema 18 şema 17'yi kapsar. Örnek dosya `linked-texts.kcad`.

**Şema 19**, şema 18'in kendisi ve projenin adlı katman durumlarıdır: proje ayarlarının `layerStates`'i (§6.4, §6.4.3; ADR 0177 §4). Yazıcı `19`'u **yalnız projenin katman durumu varken** yazar. Başka her çizim şema 2–18'dir ve eskisiyle bayt bayt aynıdır. Şema 2–18 yükünde `layerStates` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/layer-states-in-schema-18.kcad`): eski okuyucu durumları açıp bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 19 şema 18'i kapsar. Örnek dosya `layer-states.kcad`.

**Şema 20**, şema 19'un kendisi ve çok satırlı yazıdır: `text`'in `boxWidth`'i, `lineSpacing`'i ve `runs`'ı (§6.6; ADR 0182 §1). Yazıcı `20`'yi **yalnız belgenin ya da bir blok tanımının bir yazısında bu alanlardan biri varken** yazar. Başka her çizim şema 2–19'dur ve eskisiyle bayt bayt aynıdır; satır sonu (`\n`) taşıyan metin her şemada metindir. Şema 2–19 yükünde üç alan bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/paragraph-in-schema-19.kcad`): eski okuyucu yazıyı biçimsiz açıp bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 20 şema 19'u kapsar. Örnek dosya `paragraphs.kcad`.

**Şema 21**, şema 20'nin kendisi ve yazı ve ölçü stilleridir: proje ayarlarının `textStyles`'ı ve `dimensionStyles`'ı (§6.4, §6.4.4), `text`'in `textStyle`, `font`, `bold`, `italic`, `oblique`'i ve `dimension`'ın `dimStyle`, `arrow`, `arrowSize`, `extOffset`, `extBeyond`, `textGap`, `textPlace`, `decimals`, `unit`, `prefix`, `suffix`, `font`'u (§6.6; ADR 0183). Yazıcı `21`'i **yalnız projenin bir stili ya da belgenin veya bir blok tanımının bir yazısında ya da ölçüsünde bu alanlardan biri varken** yazar. Başka her çizim şema 2–20'dir ve eskisiyle bayt bayt aynıdır. Şema 2–20 yükünde bu alanlar bilinmeyen alandır (`unknown_field`; `fixtures/kcad/v2/broken/style-table-in-schema-20.kcad`, `style-face-in-schema-20.kcad`, `style-look-in-schema-20.kcad`): eski okuyucu stilleri ve görünüşleri düşürüp bir sonraki kayıtta sessizce silmez, dosyayı açmaz. Şema 21 şema 20'yi kapsar. Örnek dosya `styles.kcad`.

**Şema 22**, şema 21'in kendisi ve tablodur: `table` nesne türü (§6.6; ADR 0184). Tablo yalnız belgenin nesnesidir: şema 22'de bir blok tanımında `bad_value`'dur (`fixtures/kcad/v2/broken/table-in-block.kcad`). Yazıcı `22`'yi **yalnız çizimde tablo varken** yazar. Başka her çizim şema 2–21'dir ve eskisiyle bayt bayt aynıdır. Şema 2–21 yükünde `table` bilinmeyen türdür (`unknown_kind`, `fixtures/kcad/v2/broken/table-in-schema-21.kcad`): eski okuyucu tabloyu sessizce düşürmez, dosyayı açmaz. Şema 22 şema 21'i kapsar. Örnek dosya `tables.kcad`.

**Şema 23**, şema 22'nin kendisi ve tarama ekleridir (ADR 0186): taramanın `pattern`'inde `type` `pattern` ve `gradient`, `name`, `scale`, `lines` ve `gradient` alanları; taramanın `assoc`'u (§6.6). Desen ve degrade belgede ve blok tanımında olabilir; `assoc` yalnız belgenin taramasındadır (blok tanımının nesnelerinin kalıcı kimliği yoktur): şema 23'te blok tanımında bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/hatch-assoc-in-block.kcad`). Yazıcı `23`'ü **yalnız deseni çizgi aileli ya da degrade olan (ya da onların bir alanı olan) ya da nesnelere bağlı bir tarama varken** yazar, belgede ya da bir blok tanımında. Başka her çizim şema 2–22'dir ve eskisiyle bayt bayt aynıdır. Şema 2–22 yükünde `pattern` ve `gradient` türleri bilinmeyen değer (`bad_value`, `broken/hatch-pattern-in-schema-22.kcad`), yeni alanlar bilinmeyen alandır (`unknown_field`, `broken/hatch-name-in-schema-22.kcad`, `broken/hatch-assoc-in-schema-22.kcad`): eski okuyucu başka bir desen çizmez, dosyayı açmaz. Şema 23 şema 22'yi kapsar. Örnek dosya `hatches.kcad`.

**Şema 24**, şema 23'ün kendisi ve resimdir: `image` nesne türü (§6.6; ADR 0192). Resim yalnız belgenin nesnesidir: şema 24'te bir blok tanımında `bad_value`'dur (`fixtures/kcad/v2/broken/image-in-block.kcad`). Yazıcı `24`'ü **yalnız çizimde resim varken** yazar. Başka her çizim şema 2–23'tür ve eskisiyle bayt bayt aynıdır. Şema 2–23 yükünde `image` bilinmeyen türdür (`unknown_kind`, `fixtures/kcad/v2/broken/image-in-schema-23.kcad`): eski okuyucu resmi sessizce düşürmez, dosyayı açmaz. Şema 24 şema 23'ü kapsar. Gömülü resmin baytları projenin stillerinde (§6.7) opak bir öğedir; dosya biçimi onları yorumlamaz. Örnek dosya `images.kcad`.

**Şema 25**, şema 24'ün kendisi ve eğri boyunca yazıdır: yazının `path` alanı (§6.6; ADR 0196), belgede ve blok tanımında. Yazıcı `25`'i **yalnız bir yazının eğrisi varken** yazar. Başka her çizim şema 2–24'tür ve eskisiyle bayt bayt aynıdır. Şema 2–24 yükünde `path` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/text-path-in-schema-24.kcad`): eski okuyucu yazıyı sessizce düzleştirmez, dosyayı açmaz. Şema 25 şema 24'ü kapsar. Örnek dosya `text-paths.kcad`.

**Şema 26**, şema 25'in kendisi ve katmanın alanlarıdır: katman düğümünün `fields` alanı (§6.5; ADR 0199 §1). Yazıcı `26`'yı **yalnız bir katmanın alanı varken** yazar. Başka her çizim şema 2–25'tir ve eskisiyle bayt bayt aynıdır. Şema 2–25 yükünde `fields` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/layer-fields-in-schema-25.kcad`): eski okuyucu katmanın şemasını bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 26 şema 25'i kapsar. Örnek dosya `layer-fields.kcad`.

**Şema 27**, şema 26'nın kendisi ve projenin topoloji kurallarıdır: proje ayarlarının `topology` alanı (§6.4, §6.4.5; ADR 0202 §7). Yazıcı `27`'yi **yalnız projenin topoloji ayarı varken** yazar. Başka her çizim şema 2–26'dır ve eskisiyle bayt bayt aynıdır. Şema 2–26 yükünde `topology` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/topology-in-schema-26.kcad`): eski okuyucu kuralları ve istisnaları bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 27 şema 26'yı kapsar. Örnek dosya `topology.kcad`.

**Şema 28**, şema 27'nin kendisi ve ölçme ayarlarının önsel doğruluklarıdır: `survey`'in `sigmaDirection`, `sigmaDistance`, `sigmaPpm`, `sigmaCentering`, `sigmaZenith` ve `sigmaLevelling`'i (§6.4.2; ADR 0203 §1). Yazıcı `28`'i **yalnız bunlardan biri varken** yazar. Başka her çizim şema 2–27'dir ve eskisiyle bayt bayt aynıdır. Şema 27 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/survey-sigma-in-schema-27.kcad`): eski okuyucu ağ dengelemesini başka ağırlıklarla yapmaz, dosyayı açmaz. Şema 28 şema 27'yi kapsar. Örnek dosya `survey-sigmas.kcad`.

**Şema 29**, şema 28'in kendisi ve rasterdir: `raster` nesne türü (§6.6; ADR 0204 §2). Raster yalnız belgenin nesnesidir: şema 29'da bir blok tanımında `bad_value`'dur (`fixtures/kcad/v2/broken/raster-in-block.kcad`). Yazıcı `29`'u **yalnız çizimde raster varken** yazar. Başka her çizim şema 2–28'dir ve eskisiyle bayt bayt aynıdır. Şema 2–28 yükünde `raster` bilinmeyen türdür (`unknown_kind`, `fixtures/kcad/v2/broken/raster-in-schema-28.kcad`): eski okuyucu rasteri sessizce düşürmez, dosyayı açmaz. Şema 29 şema 28'i kapsar. Rasterin pikselleri dosyaya yazılmaz; gömülü rasterin baytları projenin stillerinde (§6.7) opak bir öğedir. Örnek dosya `rasters.kcad`.

**Şema 30**, şema 29'un kendisi ve yazı yükseklikleri, ölçü çizgileri ve kılavuz oklarıdır (ADR 0205): proje ayarlarının `annotation` alanı (§6.4, §6.4.6), ölçü stillerinin ve `dimension`'ın `dimLineColor`, `dimLineWeight`, `dimLineType`, `extColor`, `extWeight`, `extLineType`, `textColor`'ı (§6.4.4, §6.6), `leader`'ın `arrowSize`'ı ve `arrow`'un DXF'in ok bloklarından gelen on değeri (§6.6). Yazıcı `30`'u **yalnız projenin yazı yüksekliği ya da bir ölçü stilinin çizgisi varken ya da belgenin veya bir blok tanımının bir ölçüsünde çizgi alanı, bir kılavuzunda ok boyu ya da bu on oktan biri varken** yazar. Başka her çizim şema 2–29'dur ve eskisiyle bayt bayt aynıdır. Şema 2–29 yükünde bu alanlar bilinmeyen alandır (`unknown_field`; `fixtures/kcad/v2/broken/annotation-in-schema-29.kcad`, `dimension-lines-in-schema-29.kcad`, `dimension-style-lines-in-schema-29.kcad`, `leader-arrow-size-in-schema-29.kcad`), on ok bilinmeyen değerdir (`bad_value`, `leader-arrow-closed-in-schema-29.kcad`): eski okuyucu yükseklikleri, çizgileri ve okları bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 30 şema 29'u kapsar. Örnek dosya `annotation.kcad`.

**Şema 31**, şema 30'un kendisi ve nokta bulutlarıdır (ADR 0207): `pointcloud` nesne türü (§6.6) ve rasterin adresi, `url` (§6.6). Nokta bulutu yalnız belgenin nesnesidir: şema 31'de bir blok tanımında `bad_value`'dur (`fixtures/kcad/v2/broken/pointcloud-in-block.kcad`). Yazıcı `31`'i **yalnız çizimde nokta bulutu ya da adresten okunan raster varken** yazar. Başka her çizim şema 2–30'dur ve eskisiyle bayt bayt aynıdır. Şema 2–30 yükünde `pointcloud` bilinmeyen türdür (`unknown_kind`, `fixtures/kcad/v2/broken/pointcloud-in-schema-30.kcad`), rasterin `url`'si bilinmeyen alandır (`unknown_field`, `raster-url-in-schema-30.kcad`): eski okuyucu bulutu ya da adresi sessizce düşürmez, dosyayı açmaz. Şema 31 şema 30'u kapsar. Bulutun noktaları dosyaya yazılmaz; gömülü bulutun baytları projenin stillerinde (§6.7) opak bir öğedir. Örnek dosya `pointclouds.kcad`.

**Şema 32**, şema 31'in kendisi ve harita servisleridir (ADR 0208): katmanın `service`'i (katman bir harita servisinden çizilir: XYZ, WMS, WMTS, OGC API Tiles, ArcGIS, Google, vektör karolar) ve `feed`'i (katmanın nesneleri bir servisten ya da adresten alındı: WFS, OGC API Features, ArcGIS, GeoJSON) (§6.5), proje ayarlarının `connections`'ı (servislerin kimlik doğrulaması, sırrı olmadan; §6.4.7). Yazıcı `32`'yi **yalnız servisten çizilen ya da nesneleri bir kaynaktan alınan katman ya da projenin bağlantısı varken** yazar. Başka her çizim şema 2–31'dir ve eskisiyle bayt bayt aynıdır. Şema 2–31 yükünde üçü de bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/service-in-schema-31.kcad`, `feed-in-schema-31.kcad`, `connections-in-schema-31.kcad`): eski okuyucu servis katmanını boş bir katman sanıp bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 32 şema 31'i kapsar. Karolar, servisin cevapları ve sırlar dosyaya yazılmaz (§6.10). Örnek dosya `services.kcad`.

**Şema 33**, şema 32'nin kendisi ve projenin ağlarıdır (ADR 0209): proje ayarlarının `networks`'ü (§6.4, §6.4.8): hangi çizgi katmanlarının kenar, hangi nokta katmanlarının düğüm olduğu, bağlanma kuralı ve toleransı, yön, maliyetler ve kısıtlar. Yazıcı `33`'ü **yalnız projenin ağı varken** yazar. Başka her çizim şema 2–32'dir ve eskisiyle bayt bayt aynıdır. Şema 2–32 yükünde `networks` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/networks-in-schema-32.kcad`): eski okuyucu ağ tanımlarını bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 33 şema 32'yi kapsar. Ağın grafı dosyaya yazılmaz: her analiz çizimin nesnelerinden kurar. Örnek dosya `networks.kcad`.

**Şema 34**, şema 33'ün kendisi, zamansal katmanlar ve senaryolardır (ADR 0210): katman düğümünün `time`'ı (katmanın nesnelerinin başlangıç ve bitiş öznitelikleri, kimlik alanı, Birikimli), grubun `scenario`'su (grup bir senaryodur) ve senaryo katmanının `replaces`'i (yerine geçtiği ana katman) (§6.5). Yazıcı `34`'ü **yalnız bir düğümde bunlardan biri varken** yazar. Başka her çizim şema 2–33'tür ve eskisiyle bayt bayt aynıdır. Şema 2–33 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/time-in-schema-33.kcad`). Şema 34 şema 33'ü kapsar. Nesnelerin zamanı özniteliklerinde kalır; dosya biçimi değerleri okumaz ve denetlemez. Örnek dosya `scenarios.kcad`.

**Şema 35**, şema 34'ün kendisi ve katman süzgecidir (ADR 0211): katman düğümünün `filter`'ı (katmanın yalnız bir ifadeye ya da nesne listesine uyan nesneleri gösterilir, seçilir ve işlemlere girer) (§6.5). Yazıcı `35`'i **yalnız bir katmanın süzgeci varken** yazar. Başka her çizim şema 2–34'tür ve eskisiyle bayt bayt aynıdır. Şema 2–34 yükünde bu anahtar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/filter-in-schema-34.kcad`). Şema 35 şema 34'ü kapsar. Süzgeç görünümdür: dosya bütün nesneleri yazar; ifadenin derlenmesi dosya biçiminin kuralı değildir. Örnek dosya `filters.kcad`.

**Şema 36**, şema 35'in kendisi ve etiket motorudur (ADR 0212): etiket stilinin motor anahtarları (metnin ifadesi, rengi, yerleşim kipleri, hale, zemin, gölge, çağrı çizgisi, yığma, kısaltma, küçültme, öncelik, çakışma, yinelenenler), katman stilinin `labels`'ı (katmanın etiketlemesi: tek etiket, kurallı sınıflar ya da etiketsiz; engel) (§6.5) ve nesnenin `labelPins`'i (elle taşınmış, döndürülmüş ya da gizlenmiş etiketleri; §6.6). Yazıcı `36`'yı **yalnız bunlardan biri varken** yazar; motor anahtarı olmayan etiket stili eskisiyle bayt bayt aynıdır. Başka her çizim şema 2–35'tir. Şema 2–35 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/label-engine-in-schema-35.kcad`, `labels-in-schema-35.kcad`, `label-pins-in-schema-35.kcad`): eski okuyucu etiketlemeyi sessizce bugünkü etikete indirmez, dosyayı açmaz. Şema 36 şema 35'i kapsar. Etiketlerin yerleşimi dosyaya yazılmaz (çizimin işidir); yalnız iğneler yazılır. İfadelerin derlenmesi dosya biçiminin kuralı değildir: komutlar derler. Örnek dosya `labels.kcad`.

**Şema 37**, şema 36'nın kendisi ve projenin değişkenleridir (ADR 0214 §2.3): proje ayarlarının `variables`'ı (§6.4, §6.4.9): ifade dilinin `@ad` değerleri (iş numarası, müşteri, katsayı …), adları, etiketleri, türleri ve değerleriyle. Yazıcı `37`'yi **yalnız projenin değişkeni varken** yazar. Başka her çizim şema 2–36'dır ve eskisiyle bayt bayt aynıdır. Şema 2–36 yükünde `variables` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/variables-in-schema-36.kcad`): eski okuyucu değişkenleri bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 37 şema 36'yı kapsar. Yerleşik değişkenler (projenin adı, koordinat sistemi, ölçeği, tarih, kullanıcı) dosyaya yazılmaz: çağıran verir. Örnek dosya `variables.kcad`.

**Şema 38**, şema 37'nin kendisi ve çok boyutlu rasterlerdir (ADR 0243): rasterin `dataset`'i (gösterdiği NetCDF değişkeni ve dilimi; §6.6) ve görünüşünün `edges`'i (mesh'in çizgilerinin rengi; §6.6). Yazıcı `38`'i **yalnız veri setli ya da ağ çizgili bir raster varken** yazar. Başka her çizim şema 2–37'dir ve eskisiyle bayt bayt aynıdır. Şema 2–37 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/dataset-in-schema-37.kcad`, `edges-in-schema-37.kcad`): eski okuyucu veri setini sessizce düşürüp dosyanın ilk bandını göstermez, dosyayı açmaz. Şema 38 şema 37'yi kapsar. Değişkenin değerleri dosyaya yazılmaz; yalnız adı, dilimi ve boyutların değerleri yazılır. Örnek dosya `multidim.kcad`.

**Şema 39**, şema 38'in kendisi ve köşe ölçüleridir (M; ADR 0224 §1): çizginin `ma` ve `mb`'si, çoklu çizginin ve parçalarının `ms`'i (§6.6). Yazıcı `39`'u **yalnız çizimin ya da bir blok tanımının bir nesnesinde ölçü alanı varken** yazar (hepsi `null` olan bir `ms` de alandır). Başka her çizim şema 2–38'dir ve eskisiyle bayt bayt aynıdır. Şema 2–38 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/measures-in-schema-38.kcad`): eski okuyucu rotanın ölçülerini sessizce düşürmez, dosyayı açmaz. Alanın ölçüsü yoktur: alanda `ms` her şemada bilinmeyen alandır (`broken/measures-in-polygon.kcad`). Şema 39 şema 38'i kapsar. Örnek dosya `measures.kcad`.

**Şema 40**, şema 39'un kendisi ve nesne ekleridir (ADR 0225): nesnenin `attachments`'ı (fotoğrafları ve belgeleri; §6.6), katmanın `actions`'ı (nesnelerinin açtığı adresler ve dosyalar) ve `card`'ı (Bilgi aracının gösterdiği kart; §6.5). Yazıcı `40`'ı **yalnız çizimin bir nesnesinin eki ya da bir katmanın eylemi veya kartı varken** yazar (içi boş kart da alandır). Başka her çizim şema 2–39'dur ve eskisiyle bayt bayt aynıdır. Şema 2–39 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/attachments-in-schema-39.kcad`, `actions-in-schema-39.kcad`, `card-in-schema-39.kcad`): eski okuyucu ekleri sessizce düşürmez, dosyayı açmaz. Şema 40 şema 39'u kapsar. Gömülü fotoğrafın baytları proje stillerinin (§6.7) resim öğesindedir, ek yalnız kimliğini yazar; bağlı dosyanın içeriği dosyaya girmez. Şablonların (`{…}` arası ifadeler) derlenmesi dosya biçiminin kuralı değildir: komutlar derler. Örnek dosya `attachments.kcad`.

**Şema 41**, şema 40'ın kendisi ve katman çizimidir (ADR 0226): katmanın `compose`'u (saydamlığı, karışım kipi ve maskesi; §6.5). Yazıcı `41`'i **yalnız bir katmanın katman çizimi varken** yazar. Başka her çizim şema 2–40'tır ve eskisiyle bayt bayt aynıdır. Şema 2–40 yükünde `compose` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/compose-in-schema-40.kcad`): eski okuyucu katman çizimini sessizce düşürmez, dosyayı açmaz. Şema 41 şema 40'ı kapsar. Sembol katmanlarının geometri üreticisi ve çizim efektleri sembolün JSON'undadır (proje stillerinde ve işleyicide opak), şemayı değiştirmez. Örnek dosya `compose.kcad`.

**Şema 42**, şema 41'in kendisi ve projenin adres verisidir (ADR 0229 §2): proje ayarlarının `addressLocators`'ı (§6.4, §6.4.10): kapı noktalarının, yolların ve mahalle, ilçe ve il alanlarının katmanları ve alanları, en düşük eşleşme puanı ve Konumdan adres'in uzaklığı. Yazıcı `42`'yi **yalnız projenin adres verisi varken** yazar. Başka her çizim şema 2–41'dir ve eskisiyle bayt bayt aynıdır. Şema 2–41 yükünde `addressLocators` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/addresses-in-schema-41.kcad`): eski okuyucu adres verisini bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 42 şema 41'i kapsar. Adres arama dizini dosyaya yazılmaz: her arama çizimin nesnelerinden kurar; çevrimiçi sağlayıcıların ayarları ve anahtarları cihazdadır, dosyaya girmez. Örnek dosya `addresses.kcad`.

**Şema 43**, şema 42'nin kendisi ve ilişkili ölçüdür (ADR 0249 §4): ölçünün `refs`'i (§6.6), `a`, `b` ve `c` noktalarının izlediği nesne yerleri. `refs` yalnız belgenin ölçüsündedir (blok tanımının nesnelerinin kalıcı kimliği yoktur): şema 43'te blok tanımında bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/dimension-refs-in-block.kcad`). Yazıcı `43`'ü **yalnız bir ölçünün başvurusu varken** yazar. Başka her çizim şema 2–42'dir ve eskisiyle bayt bayt aynıdır. Şema 2–42 yükünde `refs` bilinmeyen alandır (`unknown_field`, `broken/dimension-refs-in-schema-42.kcad`): eski okuyucu ölçünün bağlarını bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 43 şema 42'yi kapsar. Örnek dosya `dimension-refs.kcad`.

**Şema 44**, şema 43'ün kendisi ve projenin pafta kitabıdır (ADR 0251): belgenin `sheets`'i (§6.12), pafta çekirdeğinin kitabı (paftalar, ana sayfalar, değişkenler, resimlerin bilgileri) ve resimlerin baytları. Yazıcı `44`'ü **yalnız projenin pafta kitabı varken** yazar. Başka her çizim şema 2–43'tür ve eskisiyle bayt bayt aynıdır. Şema 2–43 yükünde `sheets` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/sheets-in-schema-43.kcad`): eski okuyucu paftaları bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 44 şema 43'ü kapsar. Örnek dosya `sheets.kcad`.

**Şema 45**, şema 44'ün kendisi ve istek defteridir (ADR 0253 §6): belgenin `requests`'i (§6.13), çizimin yürüttüğü isteklerin son 256'sı: kimliği, çağrının parmak izi, komut ve sürümü, sonraki sürüm, durumu ve o zamanki cevabı. Aynı istek yeniden gelince iki kez uygulanmaz; “uygulandı, kaydedildi, cevap gitmeden süreç çöktü” durumunda açılan dosya isteği bilir. Yazıcı `45`'i **yalnız çizim bir istek yürüttüyse** yazar. Başka her çizim şema 2–44'tür ve eskisiyle bayt bayt aynıdır. Şema 2–44 yükünde `requests` bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/requests-in-schema-44.kcad`): eski okuyucu defteri bir sonraki kayıtta sessizce düşürmez, dosyayı açmaz. Şema 45 şema 44'ü kapsar. Örnek dosya `requests.kcad`.

**Şema 46**, şema 45'in kendisi ve kapalı ve genişlikli çoklu çizgidir (ADR 0258): çoklu çizginin `closed`'ı (son köşesi ilkine bir kenarla bağlanan kapalı çizgi; alan değildir) ve `widths`'i (her köşeden çıkan kenarın çizim uzunluğundaki başlangıç ve bitiş genişliği; kâğıdın çizgi kalınlığı değildir; §6.6). Yazıcı `46`'yı **yalnız çizimin ya da bir blok tanımının bir çoklu çizgisi kapalı ya da genişlikliyken** yazar. Başka her çizim şema 2–45'tir ve eskisiyle bayt bayt aynıdır. Şema 2–45 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/polyline-closed-in-schema-45.kcad`, `polyline-widths-in-schema-45.kcad`): eski okuyucu kapalı çizgiyi açık, genişlikli çizgiyi ince açmaz, dosyayı açmaz. Alanın ikisi de yoktur: alanda her şemada bilinmeyen alandır (`broken/polygon-closed.kcad`, `polygon-widths.kcad`). Şema 46 şema 45'i kapsar. Örnek dosya `polyline-extras.kcad`.

**Şema 47**, şema 46'nın kendisi ve NURBS eğrisidir (ADR 0259): `nurbs` nesne türü (§6.6). Yazıcı `47`'yi **yalnız çizimde ya da bir blok tanımında NURBS eğrisi varken** yazar. Başka her çizim şema 2–46'dır ve eskisiyle bayt bayt aynıdır. Şema 2–46 yükünde `nurbs` bilinmeyen türdür (`unknown_kind`, `fixtures/kcad/v2/broken/nurbs-in-schema-46.kcad`): eski okuyucu eğriyi sessizce düşürmez, dosyayı açmaz. Şema 47 şema 46'yı kapsar. Örnek dosya `nurbs.kcad`.

**Şema 48**, şema 47'nin kendisi ve nesnenin görünüşüdür (ADR 0260): nesnenin `lineType`, `lineTypeScale`, `transparency`'si, çizimin nesnesinin `order`'ı, bir blok tanımının nesnesinin `byLayer`'ı (§6.6) ve katmanın `plot`'u (§6.5). Yazıcı `48`'i **yalnız bunlardan biri varken** yazar. Başka her çizim şema 2–47'dir ve eskisiyle bayt bayt aynıdır. Şema 2–47 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/look-in-schema-47.kcad`): eski okuyucu kesik çizgiyi sürekli, saydam nesneyi donuk, yazdırılmayan katmanı yazdırılır açmaz, dosyayı açmaz. Şema 48 şema 47'yi kapsar. Örnek dosya `look.kcad`.

**Şema 49**, şema 48'in kendisi ve kullanıcı koordinat sistemidir (ADR 0261): ayarların `ucs`'i ve `namedUcs`'i (§6.4.11). Yazıcı `49`'u **yalnız geçerli UCS dünya değilken ya da adlı UCS varken** yazar. Başka her çizim şema 2–48'dir ve eskisiyle bayt bayt aynıdır. Şema 2–48 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `fixtures/kcad/v2/broken/ucs-in-schema-48.kcad`): eski okuyucu döndürülmüş bir eksenle kaydedilmiş çizimi sessizce dünyada açmaz, dosyayı açmaz. Şema 49 şema 48'i kapsar. Örnek dosya `ucs.kcad`.

**Şema 50**, şema 49'un kendisi ve ayak ile inçtir (ADR 0262): ayarların `drawingUnit`'inin `in` ve `ft` değerleri ve `lengthStyle` (`architectural`, `engineering`, `fractional`; ondalık yazılmaz, yalnız `in` ya da `ft` birimli projede; değilse `bad_value`: `broken/length-style-decimal.kcad`, `length-style-metric.kcad`). Yazıcı `50`'yi **yalnız birim inç ya da ayakken ya da biçim varken** yazar. Başka her çizim şema 2–49'dur ve eskisiyle bayt bayt aynıdır. Şema 2–49 yükünde `in` bilinmeyen birimdir (`bad_value`, `broken/drawing-unit-in-in-schema-49.kcad`), `lengthStyle` bilinmeyen alandır (`unknown_field`, `broken/length-style-in-schema-49.kcad`): eski okuyucu inç çizimini metrede açmaz. Şema 50 şema 49'u kapsar. Örnek dosya `imperial.kcad`.

**Şema 51**, şema 50'nin kendisi ve eğri üzerindeki yer ile blok içi alt nesnedir (ADR 0263): ölçünün başvurusunun `along` yeri (kenar ya da eğri boyunca, `t` ondalığıyla) ve `path`'i (yerleştirmenin içindeki parçanın yolu; §6.6). Yazıcı `51`'i **yalnız bir başvurunun `along` yeri ya da yolu varken** yazar. Başka her çizim şema 2–50'dir ve eskisiyle bayt bayt aynıdır. Şema 2–50 yükünde `t` ve `path` bilinmeyen alandır (`unknown_field`, `broken/dimension-refs-along-in-schema-50.kcad`, `dimension-refs-path-in-schema-50.kcad`): eski okuyucu noktanın izlediği yeri sessizce düşürmez. Şema 51 şema 50'yi kapsar. Örnek dosya `subref-extras.kcad`.

**Şema 52**, şema 51'in kendisi ve adlı görünümlerdir (ADR 0285): ayarların `namedViews`'i (§6.4.12). Yazıcı `52`'yi **yalnız projede adlı görünüm varken** yazar. Başka her çizim şema 2–51'dir ve eskisiyle bayt bayt aynıdır. Şema 2–51 yükünde `namedViews` bilinmeyen alandır (`unknown_field`, `broken/views-in-schema-51.kcad`): eski okuyucu görünümleri sessizce düşürmez. Şema 52 şema 51'i kapsar. Örnek dosya `views.kcad`.

**Şema 53**, şema 52'nin kendisi ve ilişkili dizilerdir (ADR 0300): belgenin `arrays`'i (§6.14). Yazıcı `53`'ü **yalnız çizimde ilişkili dizi varken** yazar. Başka her çizim şema 2–52'dir ve eskisiyle bayt bayt aynıdır. Şema 2–52 yükünde `arrays` bilinmeyen alandır (`unknown_field`, `broken/arrays-in-schema-52.kcad`): eski okuyucu diziyi sessizce bağımsız yerleştirmelere çevirmez, dosyayı açmaz. Şema 53 şema 52'yi kapsar. Örnek dosya `arrays.kcad`.

**Şema 55**, şema 54'ün kendisi ve dondurmadır (ADR 0311 §1, §3): katmanın ya da grubun `frozen`'ı (§6.5; yalnız `true`) ve katman durumu düğümünün `frozen` ve `plot`'u (§6.4.3). Yazıcı `55`'i **yalnız bir düğüm dondurulmuşken ya da bir durum dondurmayı ve yazdırmayı saklarken** yazar. Başka her çizim şema 2–54'tür ve eskisiyle bayt bayt aynıdır. Şema 2–54 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `broken/frozen-in-schema-54.kcad`, `broken/layer-states-frozen-in-schema-54.kcad`): eski okuyucu dondurulmuş katmanı çizip seçmez, dosyayı açmaz. Şema 55 şema 54'ü kapsar. Örnek dosya `frozen.kcad`.

**Şema 56**, şema 55'in kendisi ve desenli çizgi tipleridir (ADR 0313 §1): ayarlarda `lineTypes` ve `lineTypeScale` (§6.4), katman stilinde ve katman durumunun stilinde `linePattern` (§6.5, §6.4.3), nesnede ve blok nesnesinde `linePattern` (§6.6), sütunlarda görünüşün desen biti. Yazıcı `56`'yı **yalnız projede çizgi tipi ya da çizgi tipi ölçeği varken ya da bir katman, durum ya da nesne bir deseni anarken** yazar. Başka her çizim şema 2–55'tir ve eskisiyle bayt bayt aynıdır. Şema 2–55 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `broken/patterns-in-schema-55.kcad`, `broken/line-type-scale-in-schema-55.kcad`). Şema 56 şema 55'i kapsar. Örnek dosya `patterns.kcad`.

**Şema 54**, şema 53'ün kendisi ve alanın maskesidir (ADR 0310): alanın (`polygon`) `wipeout`'u (§6.6), DXF'in WIPEOUT nesnesi. Yazıcı `54`'ü **yalnız çizimin ya da bir blok tanımının bir alanı maskeyken** yazar. Başka her çizim şema 2–53'tür ve eskisiyle bayt bayt aynıdır. Şema 2–53 yükünde `wipeout` bilinmeyen alandır (`unknown_field`, `broken/wipeouts-in-schema-53.kcad`): eski okuyucu maskeyi sıradan alan gibi açmaz, dosyayı açmaz. Şema 54 şema 53'ü kapsar. Örnek dosya `wipeouts.kcad`.

**Şema 60**, şema 59'un kendisi ve ölçünün başvurularının kuralıdır (ADR 0320 §1): ölçünün `refs`'inde `rule` (`curve`: yarıçap, çap, kırıklı yarıçap, yay uzunluğu ve yaydan açının merkezi eğrisinden; `edges`: kenarlardan açının köşesi iki kenarın kesişiminden), sütunlarda başvuru maskesinin 3. ve 4. bitleri. Yazıcı `60`'ı **yalnız bir ölçünün kuralı varken** yazar. Başka her çizim şema 2–59'dur ve eskisiyle bayt bayt aynıdır. Şema 2–59 yükünde `rule` bilinmeyen alandır (`unknown_field`, `broken/dimension-rule-in-schema-59.kcad`): eski okuyucu yarıçapın merkezini ya da açının köşesini geride bırakmaz, dosyayı açmaz. Şema 60 şema 59'u kapsar. Örnek dosya `dimension-rules.kcad`.

**Şema 61**, şema 60'ın kendisi ve ölçünün seçenekleridir (ADR 0321): ölçünün ve ölçü stilinin `options`'ı (`fit`, `round`, `zeros`, `lengthStyle`, `alt`, `tolerance`, `breakSize`), ölçünün `textShift`'i (`along`, `across`) ve `breaks`'i (`line`: `dimension`, `first`, `second`; `t` 0–1, en çok 64); sözleşmenin JSON'u gibi, varsayılanlar yazılmadan, kanonik anahtar sırasıyla; sütunlarda ölçünün 29. biti ve bir JSON metni. Yazıcı `61`'i **yalnız bunlardan biri varken** yazar. Başka her çizim şema 2–60'tır ve eskisiyle bayt bayt aynıdır. Şema 2–60 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `broken/dimension-options-in-schema-60.kcad`, `broken/dimension-text-shift-in-schema-60.kcad`); boş seçenekler, sıfır artış, alt değerli simetrik tolerans ve 1'i aşan `t` `bad_value`'dur. Şema 61 şema 60'ı kapsar. Örnek dosya `dimension-options.kcad`.

**Şema 62**, şema 61'in kendisi ve ölçünün işaret türleridir (ADR 0322 §1): `style`'ın `centerMark`, `centerLine` ve `elevation`'ı (kotun `za`'sı zorunlu, `zb`'si yok) ve başvuruların `rule`'ünün `pair`'i; sütunlarda türler 10–12, kural maskesinin 3. ve 4. bitleri birlikte. Yazıcı `62`'yi **yalnız bunlardan biri varken** yazar. Şema 2–61 yükünde bu türler ve kural bilinmeyen değerdir (`bad_value`, `broken/dimension-center-mark-in-schema-61.kcad`, `broken/dimension-rule-pair-in-schema-61.kcad`); kotsuz kot `missing_field`, `zb`'li kot `bad_value`'dur. Örnek dosya `dimension-marks.kcad`.

**Şema 63**, şema 62'nin kendisi ve stilden ayrılan alanlardır (ADR 0322 §3): yazının ve ölçünün `overrides`'ı (alan adlarının listesi, JSON'u gibi; yazının `font`, `bold`, `italic`, `oblique`, `widthFactor`, `height`; ölçünün görünüş alanları ve `height`); boş liste yazılmaz; sütunlarda yazının 14. seçeneği ve ölçünün “more” JSON'u. Yazıcı `63`'ü **yalnız böyle bir liste varken** yazar. Şema 2–62 yükünde `overrides` bilinmeyen alandır (`unknown_field`, `broken/dimension-overrides-in-schema-62.kcad`); boş liste, türün alanı olmayan ad ve iki kez geçen ad `bad_value`'dur. Örnek dosya `overrides.kcad`.

**Şema 64**, şema 63'ün kendisi ve ölçekli açıklamalardır (ADR 0323): yazının, ölçünün ve kılavuzun `annotative`'i, JSON'u gibi bir harita: `at` (nesnenin kendi geometrisinin ölçeği, 1:N'nin N'si, sıfırdan büyük, en çok 1 000 000) ve isteğe bağlı `scales` (diğer ölçekler küçükten büyüğe, birer kez, `at` olmadan, en çok 32; boş liste yazılmaz); her öğe `scale` ve o ölçeğin ayrı değerleri: yazı ve kılavuzda `point` (`{x, y}`) ve `rotation`, ölçüde `offset` ve `textShift` (`{along, across}`). Eğri boyunca ve nesneye bağlı yazı ölçekli olmaz. Sütunlarda yazının 15. seçeneği, kılavuzun 4. seçeneği (JSON metni) ve ölçünün “more” JSON'u. Yazıcı `64`'ü **yalnız ölçekli bir nesne varken** yazar. Şema 2–63 yükünde `annotative` bilinmeyen alandır (`unknown_field`, `broken/annotative-in-schema-63.kcad`); sıfır ölçek, yinelenen kendi ölçeği, sırasız ölçekler ve türün almadığı değer `bad_value`'dur (`annotative-scale-zero`, `-own-repeated`, `-not-ascending`, `-dimension-point`). Örnek dosya `annotative.kcad`.

**Şema 65**, şema 64'ün kendisi, çok satırlı yazının düzeni ve kesridir (ADR 0324): yazının `layout`'u, JSON'u gibi bir harita: `indent` (ilk satırın diğerlerinden girintisi, yazının yüksekliği cinsinden; eksi asılı girinti), `leftIndent` (paragrafların ilk satırları dışındaki satırların kutunun solundan girintisi, sıfır ya da pozitif), `tabs` (sekme durakları, yükseklik cinsinden, sıfırdan büyük, küçükten büyüğe, birer kez, en çok 32) ve `columns` (`count` 2–16, `gap` yükseklik cinsinden sıfır ya da pozitif, `height` metre, sıfırdan büyük; yalnız kutulu yazıda). Sıfır girinti yazılmaz, boş düzen yazılmaz; ilk satır kutunun solundan geri gidemez (`leftIndent + indent ≥ 0`), sayılar en çok 1000 yükseklik. Biçim diliminin `script`'i `stack` de olur (yığılmış kesir): dilimin harfleri `/`, `#` ya da `^` içerir. Sütunlarda yazının 16. seçeneği (düzenin JSON metni), dilimin 8 ve 16 bayrakları birlikte. Yazıcı `65`'i **yalnız düzenli ya da kesirli bir yazı varken** yazar. Şema 2–64 yükünde `layout` bilinmeyen alan (`broken/text-layout-in-schema-64.kcad`), `stack` bilinmeyen değerdir (`text-stack-in-schema-64`, `bad_value`); boş düzen, eksi sol girinti, kutudan taşan ilk satır, sırasız sekmeler, kutusuz ya da tek sütun ve ayıraçsız kesir `bad_value`'dur (`text-layout-empty`, `-left-negative`, `-hangs-out`, `-tabs-descending`, `-columns-boxless`, `-columns-one`, `text-stack-without-mark`). Örnek dosya `paragraph-layout.kcad`.

**Şema 66**, şema 65'in kendisi, yazının alanlarıdır (ADR 0325): yazının `fields`'ı, JSON'u gibi bir liste; her öğe `start`, `end` (yazının Unicode skaler değerleri cinsinden, `start < end ≤ harf sayısı`, sırayla, ayrık), `source` (`{"kind": "object", "uid", "value"}` `value` `area`, `perimeter`, `length`, `layer`, `label`, `attribute`, `text`, `x`, `y`; ya da `{"kind": "project", "value"}` `value` `name`, `scale`, `unit`, `crs`, `variable`; `name` yalnız ve zorunlu olarak `attribute` ve `variable`'da), isteğe bağlı `format` (`decimals` 0–10, `unit` `mm`, `cm`, `m`, `km`, `m2`, `donum`, `ha`, `comma` yalnız true, `prefix`, `suffix`; boş biçim yazılmaz, alan değeri alan birimiyle, diğer sayılar uzunluk birimiyle, projenin değerleri birimsiz) ve isteğe bağlı `broken` (`removed`, `noValue`, `notNamed`, `cycle`; harfleri `####`). Boş liste yazılmaz, en çok 256 alan. Sütunlarda yazının 17. seçeneği (listenin JSON metni). Yazıcı `66`'yı **yalnız alanlı bir yazı varken** yazar. Şema 2–65 yükünde `fields` bilinmeyen alandır (`broken/text-fields-in-schema-65.kcad`); boş liste, yazının dışındaki ya da üst üste gelen aralık, adsız öznitelik, harfleri `####` olmayan kopuk alan ve bilinmeyen kaynak `bad_value`'dur (`text-fields-empty`, `text-field-out-of-text`, `text-fields-overlapping`, `text-field-attribute-nameless`, `text-field-broken-letters`, `text-field-source-unknown`). Örnek dosya `text-fields.kcad`.

**Şema 67**, şema 66'nın kendisi, çok kollu kılavuzdur (ADR 0326): kılavuzun `arms`'ı (JSON'u gibi boş olmayan bir liste; her öğe `pts`, en az bir `{x, y}`, ucu önce, ve isteğe bağlı `tip`), `tip`'i (ilişkili ölçünün başvurusu JSON'uyla: `uid` metin, `place`, isteğe bağlı `path` ve `broken`), `blocks`'u (boş olmayan, yinelenmeyen yerleştirme kimlikleri listesi; notlu kılavuzda yok) ve `leaderStyle`'ı (stilin kimliği); ayarların `leaderStyles`'ı (JSON'u gibi: `id`, `name`, `height` kâğıt mm 0'dan büyük en çok 1000, isteğe bağlı `arrow`, `arrowSize`, `mask`). Kolların sayısı ilk kolla en çok 64. Sütunlarda kılavuzun 6. seçeneği (dört alanın JSON nesnesi). Yazıcı `67`'yi **yalnız bunlardan biri varken** yazar. Şema 2–66 yükünde bu alanlar bilinmeyendir (`broken/leader-arms-in-schema-66.kcad`); boş kol listesi, ucu olmayan kol, notlu kılavuzda blok ve sıfır yükseklikli stil `bad_value`'dur (`leader-arms-empty`, `leader-arm-tipless`, `leader-blocks-with-note`, `leader-style-height-zero`). Örnek dosya `multileader.kcad`.

**Şema 68**, şema 67'nin kendisi, tablonun hücrelerinin biçimi, formülleri ve alanları, dosyaya bağlı tablo ve blok çizelgesidir (ADR 0327). Tablonun `styles`'ı (JSON'u gibi boş olmayan liste; her öğe `row`, `col`, `rows`, `cols` aralığı ve en az biri: `align` `left`/`center`/`right`, `bold`, `color` ve `fill` `#rrggbb`, `decimals` en çok 10; sonraki öncekinin üstüne), `formulas`'ı (boş olmayan; `row`, `col`, `formula` `=` ile başlayan tek satır, en çok 1000 harf; birleşik alanın içinde değil, hücre başına bir), `fields`'ı (boş olmayan; `row`, `col`, ADR 0325'in `source`'u, `format`'ı ve `broken`'ı; formüllü hücrede değil; projenin değerine `blockCount` eklenir ve bloğun adını ister), `link`'i (dosya kaynağının yanında: `path`, `digest` 64 onaltılık rakam, `copy` hücre satırları, `overrides` `replace`; `keep` yazılmaz, boş bağ yazılmaz) ve `schedule`'ı (blok çizelgesinin kaynağı: `kind` `blocks`, isteğe bağlı boş olmayan `names` ve `by`; `source`'la birlikte yazılmaz). Okuyucu bağı dosya kaynağına, çizelgeyi `source`'a koyar. Sütunlarda tablonun 12. seçeneği (beş alanın JSON nesnesi; çizelgede 10. seçenek yok). Yazıcı `68`'i **yalnız bunlardan biri varken** yazar. Şema 2–67 yükünde bu alanlar bilinmeyendir (`broken/table-cells-in-schema-67.kcad`); boş liste, renk olmayan renk, tablonun dışındaki aralık, hiçbir şey vermeyen biçim, `=`'siz formül, birleşik alanda formül, formüllü hücrede alan, adsız blok sayısı, bozuk özet, dosyasız bağ, kaynakla çizelge ve boş blok adı `bad_value`'dur (`table-styles-empty`, `table-style-colour`, `table-style-outside`, `table-style-nothing`, `table-formula-not-formula`, `table-formula-in-merge`, `table-field-on-formula`, `table-field-unnamed`, `table-link-digest`, `table-link-not-file`, `table-schedule-and-source`, `table-schedule-name-empty`). Örnek dosya `table-cells.kcad`.

**Şema 69**, şema 68'in kendisi, taramanın kaynağındaki sınırı ve yüzün ilişkisidir (ADR 0328). Taramanın `boundary`'si (boş olmayan dizi, en çok 100 000 halka; ilki dış halka, ötekiler delikler): her halka `pts` (en az 1, en çok 1 000 000 nokta), isteğe bağlı `bulges` (noktalar kadar float, alanın bükümü gibi) ve `curves` (noktalar kadar; her öğe `null` ya da eğri). Kenar `i` `pts[i]`'den sonrakine (sondan ilkine) gider: düz, `bulges[i]`'lik yay ya da `curves[i]`. Eğri ya elips yayıdır (`kind` `ellipse`, `c`, `major`, `ratio` 0'dan büyük 1'den küçük ya da eşit, `t0`'dan `t1`'e radyan: `t1` büyükse saat yönünün tersine, küçükse saat yönünde; açıklık 0 değil, bir turdan çok değil) ya NURBS'tür (`kind` `nurbs`, `degree` 1–10, `ctrl` dereceden çok en çok 100 000 nokta, `knots` denetim noktası + derece + 1 artan sayı, isteğe bağlı `weights` sıfırdan büyük); eğri kenarın bükümü 0'dır. Tek noktalı halka kapalı bir eğridir, iki noktalının en az bir kenarı eğridir. Eğrinin uçlarının halkanın noktalarına oturması dosyanın değil, geometrinin kuralıdır (belge oturmayanı düşürür). `ring` ve `holes` yanında yazılır: sınırdan çizilen halkadır. İlişkinin `bounds`'u (boş olmayan kimlik listesi): yüzü kapatan çizgi işinin nesneleri; o zaman `outer` yazılmaz (ikisinden tam biri). Sütunlarda taramanın 6. seçeneği (sınır ve `bounds` tek JSON nesnesi), yüzün ilişkisinde boş `outer` kimliği. Yazıcı `69`'u **yalnız bunlardan biri varken** yazar. Şema 2–68 yükünde bu alanlar bilinmeyendir (`broken/hatch-boundary-in-schema-68.kcad`); boş sınır, eğrisiz tek nokta, noktalarından çok eğri, bozuk düğümler, 1'den büyük oran ve `outer` ile `bounds` birlikte `bad_value`'dur (`hatch-boundary-empty`, `hatch-boundary-point`, `hatch-boundary-curves`, `hatch-boundary-knots`, `hatch-boundary-ratio`, `hatch-assoc-outer-and-bounds`). Örnek dosya `hatch-boundaries.kcad`.

**Şema 70**, şema 69'un kendisi ve yüzün ilişkisinin boşluğudur (ADR 0329 §3): `assoc`'un `gap`'i (float, 0'dan büyük, en çok 1000; yalnız `bounds`'lu ilişkide): yüzü bulmak için kapatılan boşlukların toleransı, metre. Sütunlarda taramanın 6. seçeneğinin JSON nesnesinde `gap`. Yazıcı `70`'i **yalnız bir ilişkide `gap` varken** yazar. Şema 2–69 yükünde `gap` bilinmeyen alandır (`broken/hatch-gap-in-schema-69.kcad`); 0 ya da kapalı nesnenin yanında `bad_value`'dur (`hatch-gap-zero`, `hatch-gap-with-outer`). Örnek dosya `hatch-gaps.kcad`.

**Şema 71**, şema 70'in kendisi ve taramanın ekleridir (ADR 0331): ayarların `hatchPatterns`'i (projenin kendi desenleri, JSON'u: ad, açıklama, birim `mm`, `inch` ya da `drawing`, aileler, kaynak; adı virgülsüz, en çok 64 harf, bir kez; 1–64 aile, ailede en çok 16 kesik), desenin `origin`'i (nokta; yalnız çizgili, çapraz ve desenli taramada) ve taramanın `annotative`'i (yazınınki gibi ölçekler, ölçeklerde ayrı değer yok; dolu ve degradede yok). Sütunlarda taramanın 6. seçeneğinin JSON nesnesinde `origin` ve `annotative`. Yazıcı `71`'i **yalnız bunlardan biri varken** yazar. Şema 2–70 yükünde bunlar bilinmeyen alandır (`broken/hatch-extras-in-schema-70.kcad`); dolu taramanın başlangıcı ya da ölçekleri, boş desen listesi, iki kez yazılan desen `bad_value`'dur (`hatch-origin-solid`, `hatch-annotative-solid`, `hatch-patterns-empty`, `hatch-patterns-twice`). Örnek dosya `hatch-extras.kcad`.

**Şema 72**, şema 71'in kendisi ve formların ailesidir (ADR 0401 ve ardıllarından 0430'a): ayarların `forms`'u (§6.4.13), `domains`'i (projenin değer listeleri, ADR 0430) ve `relations`'ı (ADR 0405), katman alanının kararlı `id`'si (§6.5) ve alanın `domain`'i, katman düğümünün `tableStyles`, `subtypes`, `contingents` ve `rules`'u ve geometrisiz kayıt (`record`). Yazıcı `72`'yi **yalnız bunlardan biri varken** yazar (ek, 21 Ekim 2026, ADR 0265'in ve 0558'in notu: yazıcı `domains`, `relations` ve alanın `domain`'ini bu listeye almamıştı; bunlardan yalnız birini taşıyan proje şema 26'da yazılıyor ve geri okunamıyordu. Okuyucu ve bağımsız yazıcı hep böyleydi; `domains-alone`, `field-domain-alone`, `relations-alone` ve `field-max-exclusive` örnekleri her birinin tek başına 72 yazdığını tutar). Başka her çizim şema 2–71'dir ve eskisiyle bayt bayt aynıdır. Şema 2–71 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `broken/forms-in-schema-71.kcad`, `broken/field-id-in-schema-71.kcad`): eski okuyucu formu ya da formun alana bağını sessizce düşürmez, dosyayı açmaz. Şema 72 şema 71'i kapsar. Örnek dosya `forms.kcad`.

**Şema 73**, şema 72'nin kendisi ve çizimin geometrik ve ölçüsel kısıtlarıdır (ADR 0334): belgenin `constraints`'i (§6.15). Yazıcı `73`'ü **yalnız çizimde kısıt ya da parametre varken** yazar. Başka her çizim şema 2–72'dir ve eskisiyle bayt bayt aynıdır. Şema 2–72 yükünde `constraints` bilinmeyen alandır (`unknown_field`, `broken/constraints-in-schema-72.kcad`). Örnek dosya `constraints.kcad`.

**Şema 74**, şema 73'ün kendisi ve bağlı kaynaklardır (ADR 0503): ayarların `sources`'ı (§6.4), her öğesi sözleşmenin `SourceLink`'inin JSON'u: `id`, `kind` (`geopackage`), `path` (mutlak), `table`, `layer` (çizimin katmanı; bir katman tek kaynağa), `revision` (dosyanın SHA-256'sı, 64 küçük onaltılı hane), `digest` (katmanın son eşleşmedeki özeti, 64 küçük onaltılı hane), `writable`, isteğe bağlı `srid` ve isteğe bağlı `relative` (ADR 0506: dosyanın proje dosyasının klasörüne göre yolu,
parçalar `/` ile; boş, mutlak, `.` ya da boş parçalı, ortasında `..` taşıyan ve dosya göstermeyen yol `bad_value`'dur:
`broken/sources-relative-absolute.kcad`, `sources-relative-climbs.kcad`; veritabanı bağında `relative` olmaz:
`sources-database-relative.kcad`). İsteğe bağlı `extent` (ADR 0510) parçanın çalışma kopyasının alanıdır: projenin sisteminde `[minX, minY, maxX, maxY]`, sonlu, en küçüğü en büyüğünden küçük (`broken/sources-extent-reversed.kcad`); veritabanı bağında henüz yoktur (`broken/sources-database-extent.kcad`). İsteğe bağlı `key` (ADR 0533) satırı yeniden yazımlar boyunca tanıtan sütunun adıdır. İsteğe bağlı `parked` (ADR 0578, şema değişmez) parçanın alanının dışına çıkan satırların etiket iğneleridir: her biri `uid` (nesnenin kalıcı kimliği, boş değil, iki kez geçmez), isteğe bağlı `key` (anahtarın değeri, boş değil) ve nesne iğneleri gibi `pins` (boş değil; `class`, `at` `{x, y}`, `rotation`, `hidden`); en çok 100 000 nesne (`broken/sources-parked-twice.kcad`, `sources-parked-no-pins.kcad`, `sources-parked-empty-key.kcad`). `kind` `postgis` (ADR 0505) ise `path` parolasız veritabanı adresidir
(`broken/sources-password.kcad`). Yazıcı `74`'ü **yalnız bağlı katman varken** yazar; boş liste yazılmaz (`broken/sources-empty.kcad`). Şema 2–73 yükünde `sources` bilinmeyen alandır (`unknown_field`, `broken/sources-in-schema-73.kcad`): eski okuyucu bağı sessizce düşürmez. Kimlik iki kez, kısa sürüm ve göreli yol `bad_value`'dur (`broken/sources-id-twice.kcad`, `sources-revision-short.kcad`, `sources-relative-path.kcad`). Şema 74 şema 73'ü kapsar. Örnek dosya `sources.kcad`.

**Şema 83**, şema 82'nin kendisi ve dış başvurulardır (ADR 0348 §1): blok tanımının `xref`'i (§6.9). Yazıcı `83`'ü **yalnız bir blok tanımı dış başvuruyken** yazar. Başka her çizim şema 2–82'dir ve eskisiyle bayt bayt aynıdır. Şema 2–82 yükünde `xref` bilinmeyen alandır (`unknown_field`, `broken/xref-in-schema-82.kcad`). Örnek dosya `xrefs.kcad`.

**Şema 84**, şema 83'ün kendisi ve dış başvuruların arama yollarıdır (ADR 0349 §1): proje ayarlarının `xrefPaths`'i (§6.4), metinler dizisi, sırasıyla; her biri kırpılmış, boş değil, en çok 1024 harf, listede bir kez; en çok 64 (değilse `bad_value`: `broken/xref-paths-twice.kcad`, `xref-paths-untrimmed.kcad`, `xref-paths-blank.kcad`). Boş liste yazılmaz. Yazıcı `84`'ü **yalnız projenin arama yolu varken** yazar. Başka her çizim şema 2–83'tür ve eskisiyle bayt bayt aynıdır. Şema 2–83 yükünde `xrefPaths` bilinmeyen alandır (`unknown_field`, `broken/xref-paths-in-schema-83.kcad`; boş liste de şema 83'te yazılmış olur: `broken/xref-paths-empty.kcad`). Örnek dosya `xref-paths.kcad`.

**Şema 85**, şema 84'ün kendisi, yerleştirmenin kırpma sınırı ve PDF altlığıdır (ADR 0351 §1, §2): yerleştirmenin (`insert`) `clipping`'i bir sözlüktür: `boundary` tanımın koordinatlarında en az 3, en çok 10 000 köşe (`{x, y}`, ondalık), alanı sıfır olmayan, kendiliğinden kapanan halka; `inverted` yalnız true; `frame` yalnız `show` ya da `plot` (varsayılan `hide` yazılmaz) (değilse `bad_value`: `broken/clipping-two-corners.kcad`, `clipping-no-area.kcad`, `clipping-frame-hide-written.kcad`, `clipping-inverted-false-written.kcad`). Blok tanımının `xref`'inde (§6.9) `page` PDF'in sayfasıdır, 1'den (`broken/underlay-page-zero.kcad`); `underlay` altlığın görünüşüdür: `fade` 1–80, `monochrome` yalnız true, `plot` yalnız false; hiçbir şeyi değiştirmeyen görünüş yazılmaz (`broken/underlay-default-written.kcad`), sayfası olmayan dış başvurunun görünüşü olmaz (`broken/underlay-without-page.kcad`), soldurma 80'i aşmaz (`broken/underlay-fade-past.kcad`). Yazıcı `85`'i **yalnız kırpılmış bir yerleştirme ya da PDF altlığı varken** yazar. Başka her çizim şema 2–84'tür ve eskisiyle bayt bayt aynıdır. Şema 2–84 yükünde bu alanlar bilinmeyen alandır (`unknown_field`, `broken/clipping-in-schema-84.kcad`). Örnek dosya `clipping.kcad`.

**Şema 86**, şema 85'in kendisi ve kotların ne olduğu ile koordinat epokudur (ADR 0519 §1): proje ayarlarının `heights`'i (§6.4) harita: `kind` (`ellipsoidal` ya da `orthometric`; `unknown` yazılmaz), yalnız ortometrikte `verticalSrid` (KentOS'un bildiği düşey sistemlerden biri: 5775, 3855, 5773, 5714, 8050, 5735) ve `geoid` (`name` kırpılmış, boş değil, en çok 128 harf; `sha256` küçük harfli 64 onaltılık rakam); ve `coordinateEpoch` float, 1900 ile 2100 arasında ondalık yıl. Elipsoit yüksekliği ve epok koordinat sistemi ister (srid 0 ve kendi tanımı olmayan projede `bad_value`). Yazıcı `86`'yı **yalnız proje ikisinden birini anarken** yazar. Başka her çizim şema 2–85'tür ve eskisiyle bayt bayt aynıdır. Şema 2–85 yükünde ikisi de bilinmeyen alandır (`unknown_field`, `broken/heights-in-schema-85.kcad`); kuralına uymayanlar `bad_value`'dur (`broken/heights-unknown-kind.kcad`, `heights-vertical-unknown.kcad`, `heights-ellipsoidal-geoid.kcad`, `heights-geoid-sha.kcad`, `heights-epoch-years.kcad`, `heights-local-ellipsoidal.kcad`). Örnek dosya `heights.kcad`.

**Şema 87**, şema 86'nın kendisi ve ağların dönüşleri, seviyeleri ve zaman profilleridir (ADR 0521): ağın `turns` ve `levels`'ı, hızla maliyetin `periods`'ı (§6.4.8). Yazıcı `87`'yi **yalnız bir ağın birini taşıdığında** yazar. Başka her çizim şema 2–86'dır ve eskisiyle bayt bayt aynıdır. Şema 2–86 yükünde üçü de bilinmeyen alandır (`unknown_field`, `broken/network-turns-in-schema-86.kcad`, `broken/network-periods-in-schema-86.kcad`). Örnek dosya `network-turns.kcad`.

**Şema 88**, şema 87'nin kendisi ve rasterin oturtma kaydıdır (ADR 0518 §1): rasterin `georef`'i (§6.6), sözleşmenin JSON'u: yöntem, kontrol ve denetim noktaları, hedeflerin sistemi, kaynak ve SHA-256 özeti, m0, denetimin hataları, yeniden örneklenmişte çıktı ızgarası. Yazıcı `88`'i **yalnız oturtma kaydı olan bir raster varken** yazar. Başka her çizim şema 2–87'dir ve eskisiyle bayt bayt aynıdır. Şema 2–87 yükünde `georef` bilinmeyen alandır (`unknown_field`, `broken/georef-in-schema-87.kcad`). Örnek dosya `georef.kcad`.

**Şema 89**, şema 88'in kendisi ve projenin birleşik görünümleridir (ADR 0527): ayarların `joinViews`'u (§5), sözleşmenin `JoinView` listesinin JSON'u: kimlik, ad, katman ve anahtarı, birleşen katman ve anahtarı, isteğe bağlı `keep` (yalnız `matched`) ve `fields` (birleşen katmanın gösterilen alanları, boş liste yazılmaz). Görünümün satırları dosyada yoktur; okunduğu anın çizimindendir. Yazıcı `89`'u **yalnız birleşik görünümü olan projede** yazar. Başka her çizim şema 2–88'dir ve eskisiyle bayt bayt aynıdır. Şema 2–88 yükünde `joinViews` bilinmeyen alandır (`unknown_field`, `broken/join-views-in-schema-88.kcad`). Örnek dosya `join-views.kcad`.

**Şema 90**, şema 89'un kendisi ve sürümlerin kayıt zamanıdır (ADR 0537): katmanın zaman ayarının (`time`, §6.5) isteğe bağlı `recordedStart` ve `recordedEnd`'i, nesnelerin hangi özniteliklerinin sürümün kaydedildiği ve yerine başkasının geçtiği anı tuttuğu. Kayıt bitişi kayıt başlangıcı ister; ikisi de geçerlilik zamanının ve kimliğin alanlarından ayrıdır, birbirinden de. Yazıcı `90`'ı **yalnız kayıt zamanı tutan katmanı olan çizimde** yazar. Başka her çizim şema 2–89'dur ve eskisiyle bayt bayt aynıdır. Şema 2–89 yükünde iki anahtar bilinmeyen alandır (`unknown_field`, `broken/recorded-time-in-schema-89.kcad`). Örnek dosya `recorded-time.kcad`.

**Şema 91**, şema 90'ın kendisi ve bağlı katmanların tabanlarıdır (ADR 0538): ayarların `sourceBases`'i (§5), sözleşmenin `SourceBase` listesinin JSON'u: bağın kimliği (`source`), tabanın alındığı dosya sürümü ve katman özeti (`revision`, `digest`; 64 küçük onaltılı hane) ve satırlar (`rows`): her nesne için 16 baytlık kalıcı kimlik, katmanın ve tablonun 8 baytlık özeti (büyük uçlu), kimliklerin artan bayt sırasıyla, en çok 200 000, base64 (dolgulu). Taban projenin bir bağına aittir, bağ başına en çok bir tane. Yazıcı `91`'i **yalnız tabanı olan projede** yazar. Başka her çizim şema 2–90'dır ve eskisiyle bayt bayt aynıdır. Şema 2–90 yükünde `sourceBases` bilinmeyen alandır (`unknown_field`, `broken/source-bases-in-schema-90.kcad`). Örnek dosya `source-bases.kcad`.

**Şema 92**, şema 91'in kendisi ve tabanın alan kayıtlarıdır (ADR 0553 §1): her `SourceBase`'in isteğe bağlı `fields`'ı, `rows`'taki her nesne için aynı sırada bir kayıt, base64 (dolgulu), en çok 8 MiB çözülmüş. Kayıt: katmandaki ve tablodaki türün ve geometrinin 8'er baytlık özetleri (büyük uçlu), bir bayrak (1: öznitelik özetleri, 2: köşe özetleri), 2 baytlık öznitelik sayısı ve her biri için 4 baytlık ad özeti ile 8 baytlık değer özeti (ad özetinin kesin artan sırasıyla), 2 baytlık köşe sayısı (en çok 128) ve her biri için 4 baytlık köşe özeti (kesin artan sırayla); bayrağın söylemediği boştur. Yazıcı `92`'yi **yalnız alan kaydı olan tabanı olan projede** yazar. Başka her çizim şema 2–91'dir ve eskisiyle bayt bayt aynıdır. Şema 2–91 yükünde `fields` bilinmeyen alandır (`unknown_field`, `broken/source-field-bases-in-schema-91.kcad`); kayıt kesik ya da fazlaysa `bad_value` (`broken/source-field-bases-part-record.kcad`, `-extra-record.kcad`). Örnek dosya `source-field-bases.kcad`.

**Şema 93**, şema 92'nin kendisi ve ağların terminalleri ile alt ağlarıdır (ADR 0557): ağın `terminals`'ı ve `subnetworks`'ü (§6.4.8). Yazıcı `93`'ü **yalnız bir ağın birini taşıdığında** yazar. Başka her çizim şema 2–92'dir ve eskisiyle bayt bayt aynıdır. Şema 2–92 yükünde ikisi de bilinmeyen alandır (`unknown_field`, `broken/network-terminals-in-schema-92.kcad`, `broken/network-subnetworks-in-schema-92.kcad`); kuralına uymayanlar `bad_value`'dur (`broken/network-terminals-*.kcad`, `broken/network-subnetworks-*.kcad`). Örnek dosya `network-terminals.kcad`.

**Şema 94**, şema 93'ün kendisi ve ağdaki cihazın yapılandırmaları ile alt ağların güncel tutulmasıdır (ADR 0562): bir cihazın `by`'ı (yapılandırmayı seçen nokta özniteliği) ve `configs`'i (her biri `value`, `terminals`, `paths`; §6.4.8) ile alt ağların `keepCurrent`'ı (yalnız `true`). Yazıcı `94`'ü **yalnız bir ağın birini taşıdığında** yazar. Başka her çizim şema 2–93'tür ve eskisiyle bayt bayt aynıdır. Şema 2–93 yükünde üçü de bilinmeyen alandır (`unknown_field`, `broken/network-configs-in-schema-93.kcad`, `broken/network-keep-current-in-schema-93.kcad`); kuralına uymayanlar `bad_value`'dur (`broken/network-configs-*.kcad`, `broken/network-keep-current-false.kcad`). Örnek dosya `network-configs.kcad`.

**Şema 95**, şema 94'ün kendisi ve ağın araç profilleri ile tarihli kapanmalarıdır (ADR 0567): ağın `profiles`'ı ve `closures`'ı (§6.4.8). Yazıcı `95`'i **yalnız bir ağın birini taşıdığında** yazar. Başka her çizim şema 2–94'tür ve eskisiyle bayt bayt aynıdır. Şema 2–94 yükünde ikisi de bilinmeyen alandır (`unknown_field`, `broken/network-profiles-in-schema-94.kcad`, `broken/network-closures-in-schema-94.kcad`); kuralına uymayanlar `bad_value`'dur (`broken/network-profiles-*.kcad`, `broken/network-closures-*.kcad`). Örnek dosya `network-profiles.kcad`.

**Şema 96**, şema 95'in kendisi ve kapanmanın haftanın günleri ile saatleridir (ADR 0568): kapanmanın `days`'i ve `hours`'u (§6.4.8). Yazıcı `96`'yı **yalnız bir kapanma birini taşıdığında** yazar. Başka her çizim şema 2–95'tir ve eskisiyle bayt bayt aynıdır. Şema 2–95 yükünde ikisi de bilinmeyen alandır (`unknown_field`, `broken/network-closure-days-in-schema-95.kcad`, `broken/network-closure-hours-in-schema-95.kcad`); boş, kırpılmamış ya da öbür kapanma alanıyla aynı alan `bad_value`'dur (`broken/network-closure-*.kcad`). Örnek dosya `network-timed-closures.kcad`.

**Şema 97**, şema 96'nın kendisi ve projenin olay bağlarıdır (ADR 0569): ayarların `linearEvents`'i (§5), sözleşmenin `EventLink` listesinin JSON'u: kimlik, ad, olay katmanı, tür (`point` ya da `line`), rota katmanları ve rota kimliği alanı, olayın rota alanı, ölçü alanları, isteğe bağlı öteleme alanı, yön ve tolerans. Yazıcı `97`'yi **yalnız olay bağı olan projede** yazar. Başka her çizim şema 2–96'dır ve eskisiyle bayt bayt aynıdır. Şema 2–96 yükünde `linearEvents` bilinmeyen alandır (`unknown_field`, `broken/linear-events-in-schema-96.kcad`); bağın bilinmeyen alanı `unknown_field`, varsayılan değerinde yazılmış alan (`side` right), boş liste ve kurallara uymayan bağ `bad_value`'dur (`broken/linear-events-*.kcad`). Örnek dosya `linear-events.kcad`.

**Şema 98**, şema 97'nin kendisi, katmanın kaynak sistemi ve projenin harita sistemidir (ADR 0583): katman düğümünün `sourceCrs`'i (sözleşmenin `LayerSourceCrs`'inin JSON'u: isteğe bağlı `srid`, `name`, `wkt` (WKT2, en çok 16 384 harf), `axisOrder` (`en`, `ne` ya da `latlon`), `unit` (`metre` ya da `degree`), isteğe bağlı `area`) ve ayarların `mapSrid`'i (görünümün EPSG kodu; sıfır, projenin kendi kodu ve sistemsiz projede olmaz). Yazıcı `98`'i **yalnız kaynak sistemi kaydı olan katmanı ya da harita sistemi olan projede** yazar. Başka her çizim şema 2–97'dir ve eskisiyle bayt bayt aynıdır. Şema 2–97 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`); grubun `sourceCrs`'i, kurala uymayan kayıt ve geçersiz `mapSrid` `bad_value`'dur (`broken/source-crs-*.kcad`, `broken/map-srid-*.kcad`). Örnek dosya `source-crs.kcad`.

**Şema 99**, şema 98'in kendisi ve topoloji istisnasının geometri özetidir (ADR 0589 §3): istisnanın `digest`'i (§6.4.5). Yazıcı `99`'u **yalnız özeti olan istisnası olan projede** yazar. Başka her çizim şema 2–98'dir ve eskisiyle bayt bayt aynıdır. Şema 2–98 yükünde `digest` bilinmeyen alandır (`unknown_field`, `broken/topology-digest-in-schema-98.kcad`); 16 küçük onaltılık rakam olmayan özet `bad_value`'dur (`broken/topology-digest-upper.kcad`, `broken/topology-digest-short.kcad`). Örnek dosya `topology-digests.kcad`.

**Şema 100**, şema 99'un kendisi ve oturtma kaydında hedeflerin sisteminin tanımıdır (ADR 0594 §1): `georef`'in `crs`'i (§6.6). Yazıcı `100`'ü **yalnız hedeflerinin sistemi tanımla verilmiş oturtma kaydı varken** yazar. Başka her çizim şema 2–99'dur ve eskisiyle bayt bayt aynıdır. Şema 2–99 yükünde `crs` bilinmeyen alandır (`unknown_field`, `broken/georef-crs-in-schema-99.kcad`); `srid` ile birlikte (`broken/georef-crs-and-srid.kcad`) ya da boş (`broken/georef-crs-empty.kcad`) `bad_value`'dur. Örnek dosya `georef-crs.kcad`.

**Şema 101**, şema 100'ün kendisi ve bölünen ve birleştirilen nesnelerin soy kayıtlarıdır (ADR 0598 §1): ayarların `lineage`'i (§5). Yazıcı `101`'i **yalnız projede soy kaydı varken** yazar. Başka her çizim şema 2–100'dür ve eskisiyle bayt bayt aynıdır. Şema 2–100 yükünde `lineage` bilinmeyen alandır (`unknown_field`, `broken/lineage-in-schema-100.kcad`). Örnek dosya `lineage.kcad`.

**Şema 102**, şema 101'in kendisi, katmanın türü ve projenin otomatik seçimidir (ADR 0622 §5): katman düğümünün `geometry`'si (`point`, `line`, `area` ya da `annotation`: katmanın taşıdığı nesnelerin türü; yoksa her tür) ve ayarların `autoSelect`'i (Otomatik seçim; yoksa CBS projesinde kapalı, öbürlerinde açık). Yazıcı `102`'yi **yalnız türü olan katman ya da otomatik seçimi seçilmiş proje varken** yazar. Başka her çizim şema 2–101'dir ve eskisiyle bayt bayt aynıdır. Şema 2–101 yükünde bu anahtarlar bilinmeyen alandır (`unknown_field`, `broken/layer-geometry-in-schema-101.kcad`); grubun türü ve bilinmeyen tür `bad_value`'dur (`broken/layer-geometry-on-group.kcad`, `broken/layer-geometry-unknown.kcad`), mantıksal olmayan `autoSelect` `wrong_type`'tır (`broken/auto-select-not-boolean.kcad`). Dosya biçimi katmandaki nesnelerin türe uyduğunu denetlemez; uymayan yazmayı belge reddeder (`layer_geometry_mismatch`). Örnek dosya `layer-geometry.kcad`.

**Şema 103**, şema 102'nin kendisi ve GeoPackage karo tablosuna bağlı rasterdir (ADR 0627 §3): rasterin `tiles`'ı `{table, zoom, x, y}` (karo tablosunun adı, rasterin okunduğu zoom ve pencerenin ilk pikseli, karo matrisi kümesinin sol üst köşesinden sayılır); rasterin `file`'ı GeoPackage'ın yoludur, karolar ondan okunur, raster GeoTIFF taşımaz. Yazıcı `103`'ü **yalnız tabloya bağlı raster varken** yazar; başka her çizim şema 2–102'dir ve eskisiyle bayt bayt aynıdır. Şema 2–102 yükünde `tiles` bilinmeyen alandır (`unknown_field`, `broken/raster-tiles-in-schema-102.kcad`); `tiles` gömülü rasterde (`broken/raster-tiles-embedded.kcad`), dört 8 bitlik bant, tek 16 bitlik (işaretli ya da işaretsiz) ya da tek 32 bitlik kayan noktalı bant dışında (`broken/raster-tiles-bands.kcad`), eksi `x` ya da `y`'de (`broken/raster-tiles-negative.kcad`), boş tablo adında (`broken/raster-tiles-empty-table.kcad`) ve bilinmeyen alanında (`broken/raster-tiles-unknown-field.kcad`) reddedilir. Tipli sütunlarda rasterin 7. seçimli alanıdır (JSON metni). Örnek dosya `raster-tiles.kcad`.

**Şema 104**, şema 103'ün kendisi ve katman alanının beş yeni türüdür (ADR 0629 §2): alanın `kind`'i `bigint` (64 bitlik tam sayı), `instant` (saat dilimli zaman damgası, tek biçimi `YYYY-AA-GGTSS:DD:SS[.k…](Z|±SS:DD)`, kesrin sondaki sıfırları atılmış, sıfır dilim `Z`), `uuid` (küçük harfli, tireli), `json` (anlamsız boşlukları atılmış RFC 8259 metni) ya da `binary` (dolgulu base64) olabilir. Değerler öznitelik metnidir; başka hiçbir şey değişmez. Yazıcı `104`'ü **yalnız bu türlerden bir alanı olan katman varken** yazar; başka her çizim şema 2–103'tür ve eskisiyle bayt bayt aynıdır. Şema 2–103 yükünde bu türler bilinmeyen değerdir (`bad_value`, `broken/field-kinds-in-schema-103.kcad`); bilinmeyen tür de öyledir (`broken/field-kind-unknown.kcad`). `bigint`'in aralığı ve değer listesi ondalığın kuralıyla, `instant`'ın aralığı UTC'deki anıyla karşılaştırılır; `uuid`, `json` ve `binary` aralık ve değer listesi almaz. Örnek dosya `field-kinds.kcad`.

**Şema 105**, şema 104'ün kendisi ve birleşik görünümün kaynak tablosu ile toplama sütunlarıdır (ADR 0632 §4): görünümün `source`'u `{path, table}` (birleşen kayıtların okunduğu GeoPackage dosyasının yolu ya da PostgreSQL veritabanının parolasız adresi ve tablonun, view'un ya da sorgu katmanının adı; görünüm her okunduğunda sağlayıcıdan bütünüyle okunur, kopya saklanmaz), `with`'i o zaman boş metindir; `aggregates`'i en çok 20 `{name, how, field?}` (`how`: `count`, `sum`, `min`, `max`, `mean`; `field` yalnız alansız sayımda yazılmaz). Yazıcı `105`'i **yalnız kaynaklı ya da toplama sütunlu görünüm varken** yazar; başka her çizim şema 2–104'tür ve eskisiyle bayt bayt aynıdır. Şema 2–104 yükünde iki alan bilinmeyen alandır (`unknown_field`, `broken/join-sources-in-schema-104.kcad`); hem katman hem kaynak (`broken/join-sources-both.kcad`), adsız tablo (`broken/join-sources-no-table.kcad`), parolalı adres (`broken/join-sources-password.kcad`), alansız toplam (`broken/join-sources-sum-no-field.kcad`), aynı adlı iki sütun (`broken/join-sources-same-name.kcad`), bilinmeyen `how` (`broken/join-sources-unknown-how.kcad`) ve boş sütun listesi (`broken/join-sources-empty-aggregates.kcad`) reddedilir. Örnek dosya `join-sources.kcad`.

**Şema 106**, şema 105'in kendisi ve katmanın veri kümesi bilgisi ile türetim kaydıdır (ADR 0633 §3): katmanın `dataset`'i (başlık, açıklama, sorumlu `{name?, organisation?, email?}`, lisans, kullanım kısıtı, anahtar sözcükler, güncelleme günü `YYYY-AA-GG`, ölçek paydası, çözünürlük ve konum doğruluğu metre, tamlık, üretim açıklaması; her parça isteğe bağlı, boş parça ve boş bilgi yazılmaz) ve `derivation`'ı (bir işlem aracının katmanı neyden ürettiği: araç, adı, sürümü, özellik girdileri dışındaki değerler, okunan katmanlar adları ve içerik özetleriyle (64 haneli SHA-256), çizimin sürümü, motor, zaman). İkisi de JSON'larıyla, yalnız katmanda. Yazıcı `106`'yı **yalnız bunlardan biri olan katman varken** yazar; başka her çizim şema 2–105'tir ve eskisiyle bayt bayt aynıdır. Şema 2–105 yükünde iki alan bilinmeyen alandır (`unknown_field`, `broken/datasets-in-schema-105.kcad`); grupta (`broken/dataset-on-group.kcad`), boş bilgi (`broken/dataset-empty.kcad`), boşluk başlık (`broken/dataset-empty-title.kcad`), olmayan gün (`broken/dataset-not-a-day.kcad`), sıfır ölçek (`broken/dataset-zero-scale.kcad`), e-posta olmayan adres (`broken/dataset-email.kcad`), bilinmeyen alan (`broken/dataset-unknown-field.kcad`), kısa özet (`broken/derivation-short-digest.kcad`) ve iki kez anılan girdi (`broken/derivation-twice.kcad`) reddedilir. Örnek dosya `datasets.kcad`. Bir eklenti aracının türetimi ayrıca eklentiyi ve ortamı taşır: CBS verisi sürüm 1 (§6.1).

**Şema 107**, şema 106'nın kendisi ve katman alanının `withheld`'idir (ADR 0638 §5): alanın değerleri çizimde kalır, formun `redact`'ı gibi dışarı verilmez; yalnız `true` yazılır. Yazıcı `107`'yi **yalnız böyle bir alan varken** yazar; başka her çizim şema 2–106'dır ve eskisiyle bayt bayt aynıdır. Şema 2–106 yükünde `withheld` bilinmeyen alandır (`unknown_field`, `broken/withheld-fields-in-schema-106.kcad`); `false` yazılmışsa reddedilir (`bad_value`, `broken/withheld-false.kcad`). Örnek dosya `withheld-fields.kcad`.

**Şema 108**, şema 107'nin kendisi ve ilişkili mahalın kolon düşümüdür (ADR 0672): `space.columns` yalnız `net` ya da `all` iken yazılır; `ignore` varsayılandır ve yazılmaz. `seed` gerekir. `space.broken` yeni `noFreeArea` ve `invalidBoundarySource` nedenlerini de alır. Yazıcı 108'i yalnız bu alan veya yeni neden varsa seçer; başka her çizim önceki en eski şemada, aynı baytlarda kalır. Şema 107 ve öncesinde `columns` bilinmeyen alandır (`unknown_field`); yeni kopukluk nedeni `bad_value`'dur. Bilinmeyen kolon tercihi, açıkça yazılmış `ignore`, metin olmayan tercih ve `seed`'siz etkin tercih `bad_value`'dur. Bağımsız örnek `space-columns.kcad`, önceki şemada ret `broken/space-columns-in-schema-107.kcad`'dir.

**Şema 109**, şema 108 ve mahalın kalıcı kaynak kapsamıdır (ADR 0674): `space.scope`
yalnız `unassigned` ise yazılır; `project` varsayılandır ve yazılmaz. `seed`
gerekir, `arch.level` bulunmamalıdır. Duvar ve fiziksel kolon kaynaklarının
yalnız atanmamış olanları kullanılır. Şema 108 ve öncesinde `scope` alanı
`unknown_field`; bilinmeyen/metin olmayan/açık varsayılan kapsam, seed'siz
veya katla çelişen kapsam `bad_value` olur. Örnek `space-scope.kcad`;
eski dosyalar önceki en eski şema/baytlarda kalır.

**Şema 110**, mahalın kalıcı seçilmiş duvar/kolon UUID listesini ekler (ADR 0678).
`space.sources` varsa boş olmayan, sıralı, tekrarsız, en çok 10000 standart UUID
metnidir; ilişkili `seed` gerekir. Eksik alan eski kapsam/kat aramasını korur.
`sourceUnavailable` yeni kopukluk nedeni, silinen/türü veya katı değişen kaynağın
son geçerli sınırını koruduğunu söyler. Bunlar önceki şemalarda reddedilir;
özelliği kullanmayan çizim aynı eski şemada/baytlarda kalır. Bağımsız örnek
`space-sources.kcad`, önceki şema reddi `space-sources-in-schema-109.kcad`.

**Şema 111**, yalnız çoklu çizgide isteğe bağlı `spaceSeparator: ArchInfo`
rolünü ekler (ADR 0679). Alanın yokluğu sıradan çoklu çizgiyi korur; boş nesne
`{}` açıkça atanmamış kat/evreli ayırıcıdır. Kat, evre, yapım durumu ve disiplin
mevcut `ArchInfo` sözleşmesidir; bilinmeyen alan `unknown_field`, tip ve kanonik
biçim hatası `bad_value` olur. Rol yalnız tek parçalı, düzlemsel, genişliksiz,
2–10000 sonlu ve ardışık çakışmasız köşeli analitik açık/kapalı çoklu çizgide
geçerlidir; delik, ek parça, Z/M listesi ve genişlik alanı kabul edilmez. Yay
listesi varsa köşe sayısı kadardır. Polygon üzerinde veya şema 110 ve öncesinde
anahtar `unknown_field` olur. Yazıcı 111'i yalnız kök nesnede veya blok
listesinde rol bulununca seçer; eski çizimlerin kanonik baytları değişmez.
Tipli sütunlarda Polyline seçmeli bit 7 rolün JSON metnini taşır; alan yoksa bit
sıfırdır. Bağımsız örnek `space-separators.kcad`; önceki şema, yanlış tür, polygon,
uygunsuz geometri ve bilinmeyen rol örnekleri `broken/space-separator-*.kcad`.
Mahalın seçilmiş kaynak listesi açık ayırıcı UUID'sini de adlandırabilir; eksik
veya rolü kaldırılmış kaynak son geçerli sınırı `sourceUnavailable` ile korur.

**Şema 112** (ADR 0690), `settings.arch` JSON bölümüne isteğe bağlı
`spaceNames`, `spaceUsages` ve `spaceNumberPrefixes` ekler. İlk ikisi proje
sırasındaki 1–256 metindir; her metin 1–256 karakter, baş/son boşluksuz ve
Unicode kontrol karakteri (`Cc`) içermez. Aynı tam metin iki kez yazılmaz;
harf büyüklüğü kendiliğinden dönüştürülmez. Sonuncu, mevcut kalıcı kat
kimliğinden 1–253 karakterlik aynı metin kurallı öneke haritadır; listede
olmayan kat `bad_value` olur. Boş liste/harita kanonik kayıtta yoktur.
Bu tercihler mevcut mahal alanlarını ve nesne kimliğini değiştirmez.
Yazıcı 112'yi yalnız tercihlerden biri doluyken seçer; diğer dosyaların
şema ve kanonik baytları aynıdır. Şema 111 ve öncesinde yeni anlamlı alan
`unknown_field` olur. Örnekler `space-choices.kcad`, `space-names-only.kcad`,
`space-choice-limits.kcad`; eski şema ve geçersiz değerler
`broken/space-choice-*.kcad` / `broken/space-choices-in-schema-111.kcad`.

**Şema 113**, kök belgeye `dimensionSets` ekler. Yalnız dolu liste varsa
113 seçilir; boş liste JSON ve KCAD kaydında yoktur. Önceki bütün örneklerin
baytları aynıdır. 112 ve öncesinde alan `unknown_field`; 113'ü bilmeyen okuyucu
yeni dosyayı `schema_version` ile reddeder, tarifleri düşürüp açmaz.

Dizideki her kayıt JSON biçimli haritadır: `id`, kaynak `wall` UUID'si,
`face` (`left`/`right`), sıralı tekil `rows` (`openings`/`overall`),
`openings` (`ends`/`centers`), `layerId`, `at: {x,y}`, pozitif `gapMm`,
pozitif model `height` ve `look` (DimensionLook). UUID'ler bu bölümde
küçük harfli tireli **metindir**; noktalar JSON haritalarıdır. `gapMm` kâğıt
milimetresidir; model aralığı `gapMm * plotScale / 1000` metredir.
Seçmeli `rowPlaces: [{row,at}]`, `members: [{uid,row,a,b}]`,
`suppressed: [{row,a,b}]` boşken yazılmaz. `a` ve `b`, mevcut SubRef JSON'u:
`{uid,place:{kind:"vertex",part,ring,index}}` veya `{uid,place:{kind:"center"}}`.
Boş olmayan yol ve kopuk kaynak bayrağı kabul edilmez. Aktif üyelerin sırası
seçili sıralardan biridir; bastırılan eski sıranın kararı korunabilir.
`broken` yalnız `hostGone`, `unsupportedWall`, `openingUnplaced` olabilir;
yoksa yazılmaz. Kayıp kaynak tarifi silmez; üyeler ve son geometri onarım için korunur.
Kimlikler dolu ve tekildir; bir üye UUID'si birden fazla kayıtta olamaz;
aynı anlamsal segment iki kez olamaz. En çok 10000 tarif ve tarif başına
10000 aktif+bastırılmış segment; sonlu yerler ve geçerli DimensionLook gerekir.
Bu JSON biçimli bölümün kanonik/tip/değer hataları `bad_value` olur;
varsayılan boş alanlar ve bilinmeyen alanlar da reddedilir. Belge yükleyici
aktif üyelerin normal ölçü nesnesi olduğunu ayrıca kontrol eder.

Bağımsız örnek `dimension-sets.kcad`, önceki şema örneği
`broken/dimension-sets-in-schema-112.kcad`; şekil hataları
`broken/dimension-sets-*.kcad`. Bulut veritabanı aynı tarif ve üye UUID'lerini
aynı `project.changes` v2 işlemi/veri revizyonunda taşır; boş `dimensionSets`
alanı bütün tarifleri kaldırdığı için v2 gerektirir. V1 bu alanı açıkça reddeder.
Gruba bağlı kaynak/üye değişikliği de tarif aynı kalsa bile tam `dimensionSets`
alanını gerektirir; eski istemcinin v1 değişikliği bayat bir ölçü zinciri bırakamaz.
Sunucu işlem sonunda hedef katmanı, aktif üyelerin gerçekten ölçü oluşunu ve
üyelerin kaynak başvurularının tarifle eşleşmesini doğrular; hata bütün işlemi
geri alır. Processing çıktıları da bu durumda v2 ve tam tarif taşır.
Yeni veri gönderen istemci yazmadan önce `/v1/health` yanıtındaki
`projectChangesVersions` içinde 2 desteğini arar; eski sunucuya eksiltilmiş
bir proje yazılmaz. Dosya içeriği aktarımında proje kabuğu önce tarife sahip
olmaz; KCAD içe aktarma işlemi tariflerle üyelerini birlikte kurar.

**Şema 114** (docs/adr/0700), ölçü tarifine isteğe bağlı `edge` ekler: tarifin
ölçtüğü duvar yolunun düz kenarı, `0`'dan başlayan tam sayı (köşe `edge` ile
`edge + 1` arası; kapalı duvarın son kenarı ilk köşeye döner), 100000'den küçük.
Yoksa iki uçlu duvarın tek kenarıdır ve tarif şema 113'teki gibidir. Yazıcı
114'ü yalnız bir tarifte `edge` varken seçer; öteki bütün örneklerin baytları
aynıdır. 113'te `edge` taşıyan tarif `bad_value` olur (alan JSON biçimli
bölümün içindedir). Örnek `dimension-set-edges.kcad` (dört kenarlı kapalı duvarın
sağ kenarı, dış yüz), önceki şema örneği
`broken/dimension-set-edges-in-schema-113.kcad`.

**Şema 115** (docs/adr/0705), merdivenin (`stair`) ve rampanın (`ramp`) JSON biçimli
alanlarına isteğe bağlı `railings` ekler: `left`, `right` ya da `both`; yürüme
yönüne göre korkuluğun yanları. Yoksa korkuluk yoktur. Yazıcı 115'i yalnız bir
merdiven ya da rampada `railings` varken seçer; öteki bütün örneklerin baytları
aynıdır. 114'te `railings` taşıyan merdiven ya da rampa `bad_value` olur. Örnek
`railings.kcad` (iki yanı korkuluklu U merdiven ve sol korkuluklu rampa), önceki
şema örneği `broken/railings-in-schema-114.kcad`.

**Şema 116** (docs/adr/0708), mahalin (`space`) alanlarına isteğe bağlı `void`
ekler: yalnız `true` yazılır; mahal bir boşluktur (şaft, asansör boşluğu, döşeme
boşluğu): planda çaprazla çizilir, alanı mahal toplamına katılmaz. Yazıcı 116'yı
yalnız bir mahal boşlukken seçer; öteki bütün örneklerin baytları aynıdır. 115'te
`void` taşıyan mahal `unknown_field` olur. Örnek `space-voids.kcad` (bir salon ve
duvarın dışında çizilmiş bir şaft), önceki şema örneği
`broken/space-voids-in-schema-115.kcad`.

**Şema 117** (docs/adr/0709), merdivenin (`stair`) JSON biçimli alanlarına isteğe
bağlı `bulges` ekler: döner merdivenin iki noktalı yürüme çizgisinin yayı, iki büküm
(ilki yayınki, dönüşünün dörtte birinin tanjantı, saat yönünün tersine artı, sıfır
değil; ikincisi 0); yürüme çizgisinin yarıçapı genişliğin yarısından büyüktür. Yoksa
merdiven düzdür. Yazıcı 117'yi yalnız bir merdiven döner iken seçer; öteki bütün
örneklerin baytları aynıdır. 116'da `bulges` taşıyan merdiven `bad_value` olur.
Örnek `stair-arcs.kcad` (yarım dönüşlü, saat yönünde korkuluklu ve düz merdiven),
önceki şema örneği `broken/stair-arcs-in-schema-116.kcad`.

**Şema 118** (docs/adr/0711), ölçünün başvurularının `rule`'una `cross` değerini ekler:
kesen çizgiye bağlı doğrusal ölçü. Kesen çizgi `c` noktasından ölçünün doğrultusunda geçer;
düz kenar anan nokta kenarın doğrusunun kesen çizgiyi kestiği yerdir, başka yer anan nokta
(kolonun merkezi) yerini izler, ölçü çizgisi dünyada yerinde kalır. Kural yalnız `linear`
ölçüde, `a` ve `b` bağlıyken olur. Tipli sütunlarda kural maskenin 5. bitidir (32). Yazıcı
118'i yalnız bir ölçü (çizimin ya da bir bloğun) bu kuralı taşırken seçer; öteki bütün
örneklerin baytları aynıdır. 117'de `cross` taşıyan ölçü `bad_value` olur. Örnek
`dimension-cross.kcad` (iki duvar ve bir kolonu kesen iki ölçü; biri kolonun kenarına,
öbürü merkezine bağlı), önceki şema örneği `broken/dimension-cross-in-schema-117.kcad`.

**Şema 119** (docs/adr/0719), açıklığın (`opening`) haritasına niş ve bacayı ekler: `form`'un
`niche` (duvarın bir yüzünden `depth` içeri oyulan niş) ve `flue` (duvarın içinde, yüzünden
`inset` uzakta, `inset` yoksa ortada, `depth` boyunda baca) değerleri; isteğe bağlı `depth` ve
`inset` (metre, sıfırdan büyük, en çok 10; `inset` yalnız bacada); yüz `side`'dır. Duvarını geçen
biçimler (kapı, pencere, boşluk) `depth` ve `inset` taşımaz. `broken`'a `tooDeep` (duvarının
kalınlığına sığmayan niş ya da baca) eklenir; çizelge süzgecinin `forms`'u da `niche` ve `flue`
anabilir. Yazıcı 119'u yalnız bir açıklık (çizimin ya da bir bloğun) bunlardan birini taşırken
ya da bir çizelge onları anarken seçer; öteki bütün örneklerin baytları aynıdır. 118'de bunları
taşıyan nesne `bad_value` olur. Örnek `recesses.kcad` (sağ yüzden niş, sol yüzden 5 cm içeride
baca ve kesme düzleminin üstünde tesisat boşluğu), önceki şema örneği
`broken/recesses-in-schema-118.kcad`.

**Şema 120** (docs/adr/0720), mimari ayarların (`arch`) haritasına çizimin açıldığı katı ve kat görünümünü
ekler: `activeLevel` (kaydedildiğinde etkin olan kat: projenin bir katının kimliği; `null` Katsız; yoksa
zemin kat) ve `levelView` (`active` yalnız etkin kat, `below` etkin kat ve alt kat; yoksa bütün katlar).
İkisi de yalnız katı olan projede yazılır, `activeLevel` projenin bir katını anar; değilse `bad_value`.
Yazıcı 120'yi yalnız biri varken seçer; öteki bütün örneklerin baytları aynıdır. 119'da bunları taşıyan
ayar `unknown_field` olur. Örnekler `level-state.kcad` (1. kat, alt kat soluk) ve
`level-state-unassigned.kcad` (Katsız, yalnız etkin kat), önceki şema örneği
`broken/level-state-in-schema-119.kcad`.

**Şema 121** (docs/adr/0721 §2), kot ölçüsüne (`style: elevation`) `level` alanını ekler: kotun bağlı olduğu kat,
sözleşmenin JSON'u (`{id, offset?}`) CBOR olarak: `id` projenin bir katının kimliği (boş, kenarı boşluklu ya da
denetim karakterli değil), `offset` katın kotuna eklenen metre (sonlu, en çok ±1000). Kotun değeri (`za`) katın kotu
artı farktır; okuyucu katın projede olmasını aramaz (projede olmayan kata bağlı kot son değerini korur). Yalnız kot
ölçüsü alır; başka ölçüde, kuralına uymayan ya da harita olmayan `level` `bad_value`, bilinmeyen alanı
`unknown_field`. Yazıcı 121'i yalnız kata bağlı kot varken seçer; öteki bütün örneklerin baytları aynıdır. 120'de bu
alan `unknown_field` olur. Örnek `dimension-levels.kcad` (1. kata, 2 cm farkla ıslak hacme ve zemin kata bağlı üç kot,
bağsız bir kot), önceki şema örneği `broken/dimension-levels-in-schema-120.kcad`.

**Şema 122** (docs/adr/0721 §4), tablonun blok çizelgesi kaynağına (`schedule`, `kind: blocks`) `columns` alanını
ekler: her satırın sayıdan önceki sütunları, birer öznitelik ya da veri adı (Revizyon listesinin `Tarih` ve
`Açıklama`'sı); en çok 10, hiçbiri boş değil, boş liste yazılmaz. Satırın hücresi o satırın yerleştirmelerinin boş
olmayan farklı değerleri, çizimin sırasıyla “; ” ile; tek blok adlı çizelgede sütunlarla Blok sütunu yazılmaz. Boş,
onu aşan ya da liste olmayan `columns` `bad_value`. Yazıcı 122'yi yalnız sütunlu blok çizelgesi varken seçer; öteki
bütün örneklerin baytları aynıdır. 121'de bu alan `unknown_field` olur. Örnek `table-schedule-columns.kcad`
(revizyonların numarası, tarihi, açıklaması ve sayısı; yanında sütunsuz bir blok çizelgesi), önceki şema örneği
`broken/table-schedule-columns-in-schema-121.kcad`.

**Şema 123** (docs/adr/0722 §1), `slab` türünü ekler: döşeme, balkon ya da teras; alanları `slab` altında tek harita
(sözleşmenin JSON'u gibi): `parts` (mahalin halkaları gibi dış halka ve delikleri; en az bir parça, en çok 10 000 köşe),
`role` (`balcony`, `terrace`; varsayılan `floor` yazılmaz), `thickness` (metre, sıfırdan büyük, en çok 5), `offset` (üst
yüzün katın kotuna göre farkı; sıfır yazılmaz, en çok ±100), `arch` (kat, evre; boş yazılmaz), `material` (boş, kenarı
boşluklu, denetim karakterli ya da 120 harften uzun değil), `edge` (`kind`: `railing` ya da `parapet`, `width`: sıfırdan
büyük, en çok 2 m; `runs`: serbest kenarların açık çoklu çizgileri, her biri en az iki sonlu nokta, bükümleri kenar
başına; boş liste yazılmaz; belge duvarlardan yeniden yazar) ve `excluded` (yalnız true). Blok tanımında döşeme olmaz
(`bad_value`); kurala uymayan alan `bad_value`, bilinmeyen alan `unknown_field`. Yazıcı 123'ü yalnız döşemesi olan
çizimde seçer; öteki bütün örneklerin baytları aynıdır. 122'de tür `unknown_kind` olur. Örnek `slabs.kcad` (delikli kat
döşemesi, korkuluklu balkon, metraj dışı parapetli teras, yaylı iki parçalı döşeme), önceki şema örneği
`broken/slabs-in-schema-122.kcad`.

**Şema 124** (docs/adr/0723 §2), rampanın alanlarına `baseOffset`'i ekler: başlangıç kotunun katının kotuna göre farkı
(metre, sonlu, en çok ±1000). Rampa o zaman katına bağlıdır: `base` katın kotu artı bu farktır ve belge kat kotu ya da
fark değişince onu yeniden yazar; okuyucu `base`'i olduğu gibi okur. `baseOffset` olan rampanın katı (`arch.level`)
olmalı; kurala uymayan değer `bad_value`. Yazıcı 124'ü yalnız kata bağlı rampası olan çizimde seçer; öteki bütün
örneklerin baytları aynıdır. 123'te alan `bad_value` olur. Örnek `ramp-levels.kcad` (zemin katta çıkan, 1. katın 15 cm
altından inen ve kendi kotlu üç rampa), önceki şema örneği `broken/ramp-levels-in-schema-123.kcad`.

**Şema 125** (docs/adr/0724), merdivenin alanlarına `heightFromLevel` ve `post`'u ekler. `heightFromLevel` (yalnız true
yazılır): merdivenin toplam yüksekliği katının yüksekliğidir; rıht yüksekliği kat yüksekliği ÷ rıht sayısıdır ve belge
kat yüksekliği değişince onu yeniden yazar; okuyucu `riserHeight`'ı olduğu gibi okur. Merdivenin katı (`arch.level`)
olmalı. `post`: döner merdivenin merkez direğinin çapı (metre); yalnız bükümlü merdivende, sıfırdan büyük ve yarıçapı
merdivenin iç yarıçapından küçük. Kurala uymayan değer `bad_value`. Yazıcı 125'i yalnız bunlardan biri olan çizimde
seçer; öteki bütün örneklerin baytları aynıdır. 124'te alanlar `bad_value` olur. Örnek `stair-levels.kcad` (zemin katın
yüksekliğine bağlı düz merdiven, 1. katın yüksekliğine bağlı merkez direkli döner merdiven, kendi yüksekliğinde bir
merdiven), önceki şema örneği `broken/stair-levels-in-schema-124.kcad`.

**Şema 126** (docs/adr/0725), aksın alanlarına `ends`'i, kolonun alanlarına `anchor`'ı, `legs`'i ve `shape`'in `lShape`
değerini ekler. `ends` (kâğıtta milimetre, sıfırdan büyük, en çok 1000): kesik aks yalnız iki ucunda bu boyda parça
çizer. `anchor` (`center` yazılmaz; `left`, `right`, `bottom`, `top`, `bottomLeft`, `bottomRight`, `topLeft`,
`topRight`): kolonun `at`'ı kutusunun bu noktasıdır; kutu dönmeden önce sol ve sağ eni, alt ve üst boyu boyuncadır.
`lShape` kolonun iki `legs`'i (metre) olur: enine kolun boy boyunca kalınlığı ve boyuna kolun en boyunca kalınlığı,
ikisi de sıfırdan büyük ve kolonun o yanından ince; başka biçimin kolu olmaz. Kurala uymayan değer `bad_value`. Yazıcı
126'yı yalnız bunlardan biri olan çizimde seçer; öteki bütün örneklerin baytları aynıdır. 125'te alanlar `bad_value`
olur. Örnek `grid-column-forms.kcad` (kesik düz aks, kesik yay aks, sol alt köşesiyle akslara bağlı kolon, üstüyle
konmuş dolgulu L kolon, düz aks ve kolon), önceki şema örneği `broken/grid-column-forms-in-schema-125.kcad`.

**Şema 127** (docs/adr/0727 §5), kök belgeye `casework`'ü ekler: mutfak dizilerinin kayıtları, sözleşmenin JSON'u
(`CaseworkRecord`) olarak. Her kayıt: `id` (boş olmayan, tekil kimlik), `recipe` (`cad.casework.run`'ın girdisi, beklenen
sürüm olmadan: katmanı boş olmaz, en çok iki köşesi olur, sayıları sonludur), `ties` (her kola bir: duvarın kalıcı
kimliği, yolunun kenarı ve yüzü `left`/`right`, ya da `null`), `members` (dizinin nesneleri: kalıcı kimlik, `part`
`module`, `sink`, `cooktop`, `fridge`, `upper`, `filler`, `corner`, `counter`, ve modülün, üst dolabın, dolgunun ya da
köşenin sırası `index`; bir nesne tek dizide), isteğe bağlı `broken` (`wallGone`, `notBuilt`). JSON'un CBOR'u
kanoniktir: kayıt okunup yeniden yazılınca aynı baytlar çıkmazsa (bilinmeyen alan, tam sayı yerine ondalık) ya da kural
tutmazsa `bad_value`. Boş liste yazılmaz. Yazıcı 127'yi yalnız dizisi olan çizimde seçer; öteki bütün örneklerin
baytları aynıdır. 126'da `casework` anahtarı `unknown_field` olur. Örnek `casework.kcad` (kuzey ve batı duvarlarına
bağlı, üst dolaplı ve bulaşık makineli L dizi, nesneleri ve getirdiği kitaplık blokları), önceki şema örneği
`broken/casework-in-schema-126.kcad`.

**Şema 128** (docs/adr/0729 §1), ölçü dizisine (`dimensionSets`'in öğesi) isteğe bağlı `span`'ı ekler: cephe ya da mahal
ölçüsü. `span`: `walls` (dizinin `wall`'ından sonraki kaynak duvarlar, tekil kimlikler; boş liste yazılmaz), `space`
(yalnız doğruyken: `wall` bir mahaldir, `walls` olmaz), `direction` (birim vektör, `|d| − 1` en çok 1e−9), `reference`
(yalnız `core`; dış yüzler yazılmaz), `level` (boş olmayan kat kimliği). `span`'lı dizinin `edge`'i olmaz, en çok dört
sırası olur ve sıraları `walls` ve `grids` de olabilir (`span`'sız dizide bu iki sıra `bad_value`); üyelerin kaynak yerleri
aksın ucu (`start`, `end`) da olabilir; kopma nedeni `mixedSources` de olabilir. Yazıcı 128'i yalnız `span`'lı dizisi
olan çizimde seçer; öteki bütün örneklerin baytları aynıdır. 127'de `span` `bad_value` olur. Örnek
`dimension-set-spans.kcad` (güney cephesi: penceresi, köşe duvarları ve üç aks; komutun yazdığı gibi), önceki şema örneği
`broken/dimension-set-spans-in-schema-127.kcad`.

**Şema 129** (docs/adr/0730 §6), ölçü dizisine isteğe bağlı üç alan ekler: `scales` (pafta ölçekleri, 1:n'nin n'leri; boş
olmayan, artan, birbirinden `same_scale` farklı, 1 ile 1 000 000 arası, en çok 32), `tight` (yalnız `shift`; yerinde bırakmak
yazılmaz) ve üyenin `shift`'i (`along`, `across`: tarifin üyenin değerini son koyduğu yer). Yazıcı 129'u yalnız bunlardan
biri olan çizimde seçer; öteki bütün örneklerin baytları aynıdır. 128'de bu alanlar `bad_value` olur. Örnek
`dimension-set-scales.kcad` (1:50 güney cephesi 1:100 ve 1:200 paftalara da, değerleri kaydırılmış, biri elle
taşınmış; kuzey duvarının kendi tarifi 1:100'e de), önceki şema örneği `broken/dimension-set-scales-in-schema-128.kcad`.

**Şema 130** (docs/adr/0732 §3), projenin mimari ayarlarına (`arch`) isteğe bağlı `auditExceptions`'ı ekler: Mimari
denetimin bilerek bırakılan bulguları, işaretlendikleri sırayla; her biri `key` (bulgunun kalıcı anahtarı, boş değil, en çok
4096 karakter, bir kez), `code` (küçük harf ve alt çizgi), `uids` (en az bir kalıcı kimlik), `digest` (bulgunun kodu,
nesneleri, iletisi ve yerinin kanonik JSON'unun SHA-256'sının ilk sekiz baytı, on altı küçük onaltılık rakam) ve isteğe
bağlı `note` (en çok 1000 karakter, satır sonu dışında denetim karakteri yok). En çok 10 000; boş liste yazılmaz. Yazıcı
130'u yalnız istisnası olan projede seçer; önceki şemalarda `unknown_field`. Örnek `audit-exceptions.kcad`, önceki şema
örneği `broken/audit-exceptions-in-schema-129.kcad`, bozuk örnekler `broken/audit-exceptions-*`.

**Şema 131** (docs/adr/0733), donatının ve kaplamanın çizelgesini taşır: blok yerleştirmesine isteğe bağlı `arch` (kat ve
evre, duvarınki gibi; boşu yazılmaz; tipli sütunlarda yerleştirmenin 5. isteğe bağlı alanı), mahalin `finishes`'ına
isteğe bağlı `base` (süpürgelik kaplaması), çizelge kaynağına `of: fixtures` (Donatı çizelgesi), yeni sütunlar
(`floorFinish`, `wallFinish`, `ceilingFinish`, `baseFinish`, `baseboard`, `category`, `space`), süzgecin `types`'ı (boş
olmayan, tek satır, en çok 200 karakter adlar) ve sıralamanın `header` ile `footer`'ı (grup başlığı ve ara toplam satırı;
yalnız `true` yazılır). Yazıcı 131'i yalnız bunlardan biri varken seçer; önceki şemalarda `unknown_field` ya da
`bad_value`. Örnek `schedules-fixtures.kcad`, önceki şema örneği `broken/schedules-fixtures-in-schema-130.kcad`, bozuk
örnekler `broken/schedules-fixtures-*`.

**Şema 132** (docs/adr/0735), ayarlara projenin kendi dosyasında taşıdığı veri profillerini ve eşlemelerini ekler
(`profileFiles`, §5): her biri `kind` (`profile` ya da `mapping`), `name` (küçük harf, rakam ve tire, 1–64 karakter; klasördeki
dosyanın adı da budur) ve `text` (belgenin kendisi, klasördeki dosyanın tuttuğu JSON metni olduğu gibi; boş ya da yalnız
boşluk olmaz, UTF-8'de en çok 4 MiB). Liste adların sırasıyla yazılır (aynı adda önce profil); aynı ad ve tür bir kez olur, en
çok 256, boş liste yazılmaz. Metnin içi (`kentos.data-profile`, `kentos.profile-mapping`) profil komutlarınındır; dosya biçimi
onu okumaz, profilin kendi sürümü dosyanın şemasını değiştirmez. Yazıcı 132'yi yalnız profil ya da eşleme taşıyan projede
seçer; önceki şemalarda `unknown_field`. Örnek `profile-files.kcad` (bir profil, aynı adda bir eşleme ve bir başka eşleme),
önceki şema örneği `broken/profile-files-in-schema-131.kcad`, bozuk örnekler `broken/profile-files-*` (boş liste, bilinmeyen
alan, tür, ad, uzun ad, boş metin, iki kez, sırasız).

**Şema 133** (docs/adr/0753), katman alanına bağlı tablonun sütununu ekler (`column`): `made`, tablonun yeni satıra kendisi
verdiği varsayılanın SQL metni (`now()`, `uuidv7()`, `nextval('…')`; en çok 1000 karakter), ve `refers`, sütunun yabancı
anahtarının başvurduğu tablo: `table` (kaynağın adlandırdığı gibi, `kbs.iller`), `column` (alanın değerinin karşılığı, `id`)
ve isteğe bağlı `label` (listede satırı adlandıran sütun, `ad`); adlar en çok 256 karakter. Metinler boş, boşlukla başlayıp
biten ya da denetim karakterli olamaz (`bad_value`); `column` boş yazılmaz, `refers`'te `table` ve `column` zorunludur
(`missing_field`). Başvurulan tablonun satırları alanın `values`'ıdır; dosya biçimi onları alanın listesi olarak okur, tabloyu
okumaz. Yazıcı 133'ü yalnız böyle bir alan varken seçer; önceki şemalarda `unknown_field`. Örnek `field-columns.kcad`
(veritabanının verdiği UUID ve zaman, etiketli il listesi, etiketsiz kendi tablosu), önceki şema örneği
`broken/field-columns-in-schema-132.kcad`, bozuk örnekler `broken/field-columns-*` (boş metin, tablosuz başvuru, boş etiket).

**Şema 134** (docs/adr/0755), bağlı tablonun CHECK ve tekil kısıtlarını bağa (ayarların `sources`'ı) ve kısıtın verdiği değer
listesini alana ekler. Bağın `checks`'i: her CHECK'in isteğe bağlı `name`'i (SQLite'ın adsız kısıtında yok), `sql`'i (tablonun
verdiği metin, kenarlarındaki boşluklar atılmış; en çok 8000 karakter) ve okuduğu `columns`'u (tablonun sırasıyla), yalnız
tablonun denetlediği kısıtta `tableOnly: true`. `uniques`'i: her tekil kısıtın ya da düz tekil dizinin isteğe bağlı `name`'i,
sütunları (`columns`, sırasıyla, en az bir, her biri bir kez) ve NULL'ları eşit sayanda `nullsEqual: true`. Bağ başına en çok
256 CHECK ve 256 tekil kısıt; adlar boş, boşlukla başlayıp biten, 256 karakteri aşan ya da denetim karakterli olamaz
(`bad_value`). Alanın sütununda `check`: listeyi veren kısıtın adı ya da adsızsa metni (`column` artık `made`, `refers` ya da
`check`'ten en az birini taşır). Yazıcı 134'ü yalnız kısıtlı bağ ya da `check`'li alan varken seçer; önceki şemalarda
`unknown_field`. Örnek `table-constraints.kcad` (veritabanı tablosunun üç CHECK'i, biri yalnız tablonun, iki tekil kısıtı, biri
NULL'ları eşit sayan, listesi bir kısıttan gelen alan; GeoPackage'ın adsız CHECK'i), önceki şema örneği
`broken/table-constraints-in-schema-133.kcad`, bozuk örnekler `broken/table-constraints-*` (boş metin, sütunsuz ve aynı sütunu
iki kez anan tekil kısıt, alanın boş `check`'i).

**Şema 135** (docs/adr/0801), ayarlara CAD projesinin hangi iş için çizildiğini ekler (`cadWork`): `architecture` (Mimari
proje), `map` (Harita / imar planı) ya da `detail` (Detay / imalat). İş, projenin hangi KentOS programına ait olduğunu
(KentOS Mimari: `architecture` ve `detail`; KentOS Harita: `map`) ve şeridin sekme ve panellerini belirler; verinin anlamını
değiştirmez. Yalnız CAD projesinin (`workspace` `cad`) işi olur: CBS projesinde ya da türü seçilmemiş projede `bad_value`.
Bilinmeyen değer `bad_value`. Yazıcı 135'i yalnız işi olan projede seçer; önceki şemalarda `unknown_field`. İşi olmayan CAD
projesi (135'ten önce yazılmış) olduğu gibi okunur; masaüstü onu bir kez sorar. Örnek `cad-work.kcad` (bina çizimi, yerel,
1:100), önceki şema örneği `broken/cad-work-in-schema-134.kcad`, bozuk örnekler `broken/cad-work-*` (bilinmeyen iş, CBS
projesinin işi, türsüz projenin işi).

**Şema 136** (docs/adr/0758), katman düğümüne dizinlerini ekler (`indexes`, sözleşmenin `LayerIndex`'lerinin JSON'u): her dizin
`name` (1–64 karakter, katmanda Türkçe katlanarak bir kez), `fields` (katmanın 1–32 alanının anahtarları, sırayla, her biri
bir kez, bayt tutan alan değil), `unique` (yalnız `true`: katmanın anahtarı) ve `nullsEqual` (yalnız `true` ve yalnız tekil
dizinde: boş değerler aynı sayılır). Liste boş değil, yalnız katmanda, en çok 64 dizin; aynı alanları aynı sırayla tutan iki
dizin olmaz. Kuralı kıran liste `bad_value`. Yazıcı 136'yı yalnız dizini olan katmanda seçer; önceki şemalarda
`unknown_field`. Örnek `layer-indexes.kcad` (ada ve parselde anahtar, aranan mahalle, boşları aynı sayan bina no), önceki şema
örneği `broken/layer-indexes-in-schema-135.kcad`, bozuk örnekler `broken/layer-indexes-*` (boş liste, grubun dizini,
katmanda olmayan alan, tekil olmayan dizinde boşlar aynı, varsayılan değeri yazılmış `unique`).

**Şema 137** (docs/adr/0770), kısıtların parçalarına duvar çizgisini ve pervazı ekler (§6.15): `{ "kind": "wall", "edge",
"line" }` (duvarın düz kenarı; çizgi `leftFace`, `rightFace`, `axis`, `leftCore`, `rightCore`) ve `{ "kind": "jamb", "end":
"start" | "end" }` (açıklığın pervazı). Bu parçalar yalnız `distance`, `parallel`, `symmetric` ve `fix` kurallarında olur ve bir
kural mimari parçayı öbür parçalarla karıştırmaz (`broken/arch-bonds-coincident.kcad`, `broken/arch-bonds-mixed.kcad`:
`bad_value`). Yazıcı 137'yi yalnız mimari parçalı kısıt varken seçer; önceki şemalarda böyle bir parça `bad_value`'dur
(`broken/arch-bonds-in-schema-136.kcad`): eski okuyucu bağı sessizce düşürmez. Örnek `arch-bonds.kcad` (koridor bağı, iki
duvarın paralelliği, pervazdan duvara uzaklık, sabit duvar).

**Şema 138** (docs/adr/0771), duvar bileşenine `wrap`'ı (yalnız `true`: uçta ve açıklığın sövesinde döner; dönenler bir
yüzden kesintisiz sıralanır, aralarında en az bir dönmeyen bileşen kalır), duvar ucunun düğüm kararını (`joins.startPass`,
`joins.endPass`: bileşen başına konağın geçilen bileşen sayısı, boş değil, her biri en çok 16) ve döşemeye `bound`'u (kaynağa
bağlı sınır: `source` `walls` ya da `space`; `walls` ile `seed`, `space` ile mahalin kimliği; `face` yalnız `room`, `offset`
yalnız sıfırdan farklı, en çok ±10 m; `uids` sınırlayan duvarlar, boş değil; `broken` `lostEnclosure` ya da `sourceGone`)
ekler; projenin duvar stillerinde de `wrap`. Kuralı kıran `bad_value`. Yazıcı 138'i yalnız bunlardan biri olan çizimde
seçer; önceki şemalarda `unknown_field`. Örnek `building-parts.kcad`, önceki şema örneği
`broken/building-parts-in-schema-137.kcad`, bozuk örnekler `broken/building-parts-*` (`false` yazılmış `wrap`, boş karar,
varsayılan yüz yazılmış, iç noktasız duvar bağı, bilinmeyen alan).

**Şema 139** (docs/adr/0772), projenin kapı ve pencere tiplerini mimari ayarlara (`arch.openingTypes`, sözleşmenin
`OpeningType`'larının JSON'u: `id` küçük harf, rakam ve `-` ile en çok 64, `kentos-` ile başlamaz; `name` büyük küçük harf
ayırmadan bir kez; `version` 1'den; `source`; biçim, kaba boşluk ve değerleri, varsayılanları yazılmadan; boş olmayan
`build`) ve açıklığa `typeVersion` (izlediği tipin aldığı sürümü, 1'den; `style` gerekir), `overrides` (örnek istisnaları,
alanların sırasıyla bir kez; yalnız tip izleyende) ve `build` (yapı: `sizeBy`, `fit`, `leafThickness`, `split`,
`frameDepth`, `frameOffset`, `threshold`, `casing`, `sillBoard`, `mullions`, `transoms`, `useZone`; boş değil) ekler;
çizelgenin sütunu `roughWidth`, `unitWidth`, `leafWidth`, `clearWidth` olabilir. Kuralı kıran `bad_value`; önceki
şemalarda `unknown_field`. Yazıcı 139'u yalnız bunlardan biri varken seçer.
Örnek `opening-types.kcad` (kaynaklı K01, P01; K01'i kendi kasasıyla izleyen kapı), önceki şema örneği
`broken/opening-types-in-schema-138.kcad`, bozuk örnekler `broken/opening-types-*` (KentOS kimliği, sıfır sürüm, tip
izlemeyen istisna, boş yapı).

**Şema 140** (docs/adr/0773), mimari ayarlara `program`'ı ekler: `buildings` (kimlik, ad, `wings`), `units` (kimlik, numara, ad, `kind` `common` ya da `outdoor`, varsayılan bağımsız bölüm yazılmaz; `building`, `wing`, `recordedArea`), `briefs` (kullanım, `areaMin`, `areaMax`, `minWidth`, `minPassage`, `adjacent`, `reach`, `outdoor` yalnız `true`), `clearances` (blok adı, `width`, `depth`) ve `version`; mahale `unit`'i (grubun kimliği) ve çizelge sütununa `unit`, `target`, `targetDiff` alanlarını. Kimlikler, numaralar, kullanımlar ve bloklar birer kez; kanat binasının; aralık doğru sırada; boş program ve boş liste yazılmaz; kuralı kıran `bad_value`, 137 ve öncesinde `unknown_field`. Yazıcı 140'ı yalnız bunlardan biri olan çizimde yazar (`fixtures/kcad/v2/building-program.json`).

**Şema 141** (docs/adr/0774), adlı görünüme `recipe`'yi ekler: `version` (en az 1), `level` (`id`, `below` yalnız `true`), `phase` (`all`, `existing`, `demolition`, `proposed`), `layerState` (1–64 karakter), `hidden` (`dimensions`, `tags`, `texts`, `hatches`, `blocks`, `spaces`, `grids`, `viewmarks`; her biri bir kez, boş liste yazılmaz) ve `scale` (1–100 000); sürümden başka en az bir alan, varsayılan değerinde alan yazılmaz. Bilinmeyen tür ya da alan `unknown_field`, kuralı kıran `bad_value`, 140 ve öncesinde `unknown_field`. Yazıcı 141'i yalnız tarifli görünümü olan projede yazar (`fixtures/kcad/v2/view-recipes.json`).

**Şema 142** (docs/adr/0775), projenin oda modüllerini mimari ayarlara ekler (`arch.modules`, sözleşmenin
`ArchModule`'larının JSON'u: `id` küçük harf, rakam ve `-` ile en çok 64 ve bir kez; `name` büyük küçük harf ayırmadan bir
kez; `version` 1'den; `members` tanımın nesneleri, her biri `key` (küçük harfli UUID metni, bir kez) ve `entity` (duvar,
açıklık, mahal, donatı, ölçü, etiket ya da yazı; modülün kendi çerçevesinde, tabanı başlangıçta, yuvası 0, katsız);
`instances` örnekler: `id` bir kez, `at`, `rotation` (sıfırsa yazılmaz), `mirror` (yalnız true), `level`, `phase`,
`numbering` (`prefix`, `suffix`), `version` 1 ile modülün sürümü arasında, `members` (`key` tanımın bir anahtarı, `uid`
projede yalnız bir örneğin nesnesi), `exceptions` örneğin anahtarları, `broken` (`sourceGone`); `removed` (yalnız true)
olan modülün `members`'ı boş, örneklerinin hepsi kopuktur, olmayanın hiçbiri). Kuralı kıran `bad_value`; önceki
şemalarda `unknown_field`. Yazıcı 142'yi yalnız projenin modülü varken seçer. Örnek `modules.kcad` (banyo modülü ve
kaynağı silinmiş bir modül), önceki şema örneği `broken/modules-in-schema-141.kcad`, bozuk örnekler `broken/modules-*`
(sıfır sürüm, iki örnekte bir nesne, üyeli kaldırılmış modül).

**Şema 143** (docs/adr/0781), görünüş tarifine `detail` (duvar ayrıntısı: `schematic`, `standard`, `detailed`) ve `crop` (yalnız `true`: bağlı harita yalnız görünümün alanını çizer) ekler. Bilinmeyen ayrıntı `unknown_field`, `false` yazılmış `crop` `bad_value`, 142 ve öncesinde ikisi de `unknown_field`. Yazıcı 143'ü yalnız ayrıntılı ya da kırpık tarifi olan projede yazar (`fixtures/kcad/v2/view-recipe-details.json`).

**Şema 144** (docs/adr/0777), kapının açılışına `revolving` (döner: 3 ya da 4 kanat), `pocket` (cebe giren: 1 ya da 2 kanat) ve `folding` (katlanır: 2–6 panel) değerlerini, yapıya (`build`) `drum` (tamburun iç çapı, ışıktan büyük olamaz), `overlap` (iki kayar kanadın bindirmesi), `track` (kayar kapının rayı; yalnız `true`), `bothSides` (katlanır panellerin iki yana toplanması; yalnız `true`, çift panel) ve `lip` (cepten kalan pay) alanlarını, örnek istisnasına bu beş alanı ve çizelge sütununa `operation`, `leaves`, `drum`, `pocket` alanlarını ekler; projenin kapı tiplerinde aynısı. Bu üç açılış yalnız kapının, yapının alanları yalnız kendi açılışının; kuralı kıran `bad_value`, 143 ve öncesinde `unknown_field`. Yazıcı 144'ü yalnız bunlardan biri olan çizimde yazar (`fixtures/kcad/v2/special-doors.json`).

**Şema 145** (docs/adr/0779), oda modülü örneğine bina programının bölümünü ekler (`arch.modules[].instances[].unit`: boş olmayan, en çok 64 karakterlik metin; bir daire modülü yeniden yerleşince kendi dairesi olur, örneğin mahalleri o bölümdedir). Kuralı kıran `bad_value`; önceki şemalarda `unknown_field`. Yazıcı 145'i yalnız bir örneğin bölümü varken seçer. Örnek `module-units.kcad` (iki odalı daire modülü, ilk örneği d1 bölümünde), önceki şema örneği `broken/module-units-in-schema-144.kcad`, bozuk örnek `broken/module-units-empty.kcad` (boş bölüm).

**Şema 146** (docs/adr/0783), projenin görünüş şablonlarını (`settings.viewTemplates`: en çok 50; her biri kimlik, ad ve kat, kırpma ya da şablon taşımayan bir tarif; ad ve kimlik tekil) ve görünüş tarifinin `pens`'ini (tür başına bir kalem: `of` 14 türden biri, `weight` kâğıtta 0–5 mm, `color` `#rrggbb`, en az biri), `mono`'sunu (yalnız true) ve `template`'ini (projenin bir şablonunun kimliği; bağlı tarifte kat ve kırpma dışında alan yok) ekler. Kuralı kıran `bad_value`; önceki şemalarda `unknown_field`. Yazıcı 146'yı yalnız şablon ya da bu alanlardan biri varken seçer. Örnek `view-templates.kcad`, önceki şema örneği `broken/view-templates-in-schema-145.kcad`, bozuk örnekler `broken/view-templates-{pen-twice,pen-empty,with-level,missing,own-scale}.kcad`.

**Şema 147** (docs/adr/0784), bina programına `shareRule` (`equal`, `net`, `weight`), bölüme `shareWeight` (ondalık metin: noktadan önce en çok 12, sonra en çok 6 basamak), binaya ve kanada `levels` (katların kimlikleri, her biri bir kez; kanadınki binasınınkilerden) ve mahal çizelgesine `share` ve `gross` sütunlarını ekler. 145 ve öncesinde `unknown_field`; virgüllü ağırlık, binasının katlarında olmayan kanat katı, iki kez yazılmış kat `bad_value`. Yazıcı 146'yı yalnız bunlardan biri varken yazar (`fixtures/kcad/v2/program-shares.json`).

**Şema 148** (docs/adr/0785), mimari ayarlara `materials`'ı (projenin yapı malzemeleri: `id` küçük harf, rakam ve “-” ile 1–64 harf; `name` boş olmayan, kenarı boşluksuz, en çok 128 harf; `category` `structure`, `insulation`, `finish`, `membrane` ya da `other` — varsayılanı `other` yazılmaz; `quantity` `area` ya da `volume` — varsayılanı `volume` yazılmaz; `hatch` bileşen taramasının biçiminde; `cut` bileşen kenarının biçiminde; kimlikler ve adlar, büyük küçük harf ayrımsız, birer kez; 1–256 malzeme, boş liste yazılmaz), duvar bileşenine ve döşemeye `materialId`'yi (bağlandığı malzemenin kimliği) ekler. Kuralı kıran `bad_value`; 147 ve öncesinde `unknown_field`. Yazıcı 148'i yalnız projenin malzemesi varken ya da bir duvar stili bileşeni, duvar bileşeni veya döşeme bağlıyken seçer. Örnek `materials.kcad` (üç malzeme, çekirdeği ve yalıtımı bağlı stil ve duvarı, bağlı döşeme), önceki şema örnekleri `broken/materials-in-schema-147.kcad` ve `broken/materials-in-schema-143.kcad`, bozuk örnekler `broken/materials-*` (boş ad, iki kez kimlik, büyük harfli kimlik, yazılmış varsayılan kategori).

**Şema 149** (docs/adr/0788), projenin tasarım seçeneği kümelerini (`arch.options`: her küme `id`, `name`, `primary` ve `options`; her seçenek `id`, `name` ve isteğe bağlı `members`, nesnelerin kalıcı kimlikleri) ve görünüş tarifinin seçtiği seçenekleri (`namedViews[].recipe.options`: `{set, option}`, her küme bir kez) ekler. Seçenek görünümündür: görünüş şablonu seçenek taşımaz, şablona bağlı tarif kendi seçeneğini tutar. Kurallar: en çok 50 küme, kümede 1–12 seçenek; küme ve seçenek kimlikleri küçük harf, rakam ve tire (1–64), adları boş olmayan ve tek; birincil kümenin seçeneklerinden biri; bir nesne yalnız bir seçenekte, seçeneklerde en çok 20 000 nesne; boş üye listesi yazılmaz. Kuralı kıran `bad_value`; önceki şemalarda `unknown_field`. Yazıcı 153'ü yalnız projede seçenek kümesi ya da seçenekli tarif varken seçer. Örnek `options.kcad` (mutfak A, B ve boş seçenek, B'yi gösteren görünüm), önceki şema örneği `broken/options-in-schema-148.kcad` (geçici numara yüzünden bugün `schema_version`), bozuk örnekler `broken/options-object-twice.kcad` ve `broken/options-primary-unknown.kcad`.

**Şema 151** (docs/adr/0795), mimari çizelgeye bina programının bölümlerini ekler: `of`'un `units` değeri (bölüm çizelgesi), sütunların `unitKind`, `building`, `wing`, `recordedArea`, `shareWeight` alanları, süzgecin `buildings`, `wings` (kimlikler) ve `kinds`'ı (`unit`, `common`, `outdoor`), belgenin yazdığı `units` (satır başına bölümlerin kimlikleri, `members`'ın yanında; başlık ve ara toplam satırı boş liste). Bölüm çizelgesinin süzgecinde `phases`, `forms`, `layers`, `types`; başka çizelgenin süzgecinde `buildings`, `wings`, `kinds`; bölüm çizelgesi olmayanda ya da `members`'tan başka uzunlukta `units` `bad_value`; 148 ve öncesinde `unknown_field`. Yazıcı 151'i yalnız bir çizelgede bunlardan biri varken seçer. Örnek `unit-schedules.kcad`, önceki şema örnekleri `broken/unit-schedules-in-schema-150.kcad` (henüz şema değil: `schema_version`) ve `broken/unit-schedules-in-schema-148.kcad`, bozuk örnekler `broken/unit-schedules-*` (mahal çizelgesinde bölümler, eksik satır, evre süzgeci).

**Yeni şema eklemenin kuralı** (ADR 0265 §2): her yeni şema `n` için (1) yazıcı `n`'yi yalnız yeni özellik varken yazar; (2) `n`'de yazılmış geçerli bir örnek, bağımsız Python yazıcısıyla; (3) özelliğin `n − 1`'de yazılmış bozuk örneği (`broken/…-in-schema-<n−1>.kcad`) ve `broken/schema-version-<n+1>.kcad`; (4) önceki örneklerin hepsi okunmaya devam eder; (5) `tools/kcad/kcad.py` aynı kuralı okur; (6) örnek kodekten, tipli sütunlardan, bulutun kaynağından ve Python'un tipli katmanından geçer. Bir şema numarası yeniden kullanılmaz. `kentos-kcad`'in `schemas` testi (1)–(3)'ü zorlar.

**Şema 150** (docs/adr/0792) sürme kapı ve pencereye 3 ya da 4 kanadı (`leaves`), yapıya `tracks`'i (ray sayısı: 2 ya da 3; yalnız üç ya da dört kanatlı sürmede, yazılmazsa 2), dört kanatlı sürmeye `bothSides`'ı (iki yana açılma; yalnız `true`, yalnız iki rayla), örnek istisnasına `tracks`'i ve çizelge sütununa `tracks` (Ray sayısı) ve `panels` (Kanat düzeni) alanlarını ekler; projenin kapı tiplerinde aynısı. Kuralı kıran (beş kanat, iki kanatta ray sayısı, dört ray, iki yana açılan üç ray ya da üç kanat) `bad_value`; 148 ve öncesinde `unknown_field`. Yazıcı 150'yi yalnız bunlardan biri olan çizimde seçer. Örnek `multi-slide.kcad` (tipini izleyen üç kanatlı, üç raylı kapı; iki yana açılan, raylı, bindirmeli dört kanatlı kapı; iki raylı üç kanatlı pencere), önceki şema örnekleri `broken/multi-slide-in-schema-149.kcad`, `broken/multi-slide-in-schema-148.kcad` ve `broken/multi-slide-in-schema-144.kcad`, bozuk örnekler `broken/multi-slide-*`.

**Şema 152** (docs/adr/0796), oda modülünün tanımındaki nesneye katını ekler (`arch.modules[].members[].storey`: 1–15 arası tam sayı, örneğin taban katının kaç kat üstünde durduğu; yalnız duvar, mahal ve donatının; 0 yazılmaz). Kuralı kıran `bad_value`; önceki şemalarda `unknown_field`. Yazıcı 152'yi yalnız bir modül nesnesinin katı varken seçer. Örnek `module-storeys.kcad` (iki katlı dubleks), önceki şema örneği `broken/module-storeys-in-schema-151.kcad`, bozuk örnek `broken/module-storeys-on-a-door.kcad` (kapıda kat).

**Şema 153** (docs/adr/0807), sürmeye XOX'u ve eşit olmayan iki kanadı ekler: üç kanatlı sürmede (açıklıkta ya da projenin tipinde) `build.bothSides` (iki yandaki kanatlar ortadaki sabit kanadın üstüne kayar; yalnız iki rayla) ve iki kanatlı sürmede `build.split` (birinci kanadın ışıktaki payı, 0 ile 1 arasında). Önceki şemalarda XOX `bad_value` (üç kanatlı sürme iki yana açılmazdı); iki kanatlı sürmedeki pay önceden okunur ve kullanılmazdı. Yazıcı 153'ü yalnız bunlardan biri varken seçer. Örnek `slide-more.kcad` (XOX tipini izleyen kapı, raylı XOX pencere, %60 paylı iki kanatlı sürme), önceki şema örneği `broken/slide-more-in-schema-152.kcad`; iki kanatlı sürmede iki yana açılma `broken/multi-slide-both-ways-two-leaves.kcad`.

**Şema 154** (docs/adr/0808), tasarım seçeneklerinin bileşimlerini (`arch.optionCombos`: her biri `id`, `name` ve isteğe bağlı `choices`, `{set, option}`) ve görünüş tarifinin bileşimini (`namedViews[].recipe.combo`, bileşimin kimliği) ekler. Kurallar: en çok 50 bileşim; kimlik küçük harf, rakam ve tire (1–64), ad boş olmayan, en çok 120 karakter, büyük küçük harften bağımsız tek; her seçim projenin kümesi ve o kümenin seçeneği, bir küme bir kez; boş seçim listesi yazılmaz. Görünüş şablonu bileşim taşımaz. Kuralı kıran `bad_value`; önceki şemalarda `unknown_field`. Yazıcı 154'ü yalnız bileşim ya da bileşimli tarif varken seçer. Örnek `option-combos.kcad` (mutfak ve banyo kümeleri, iki teklif, birini gösteren görünüm), önceki şema örneği `broken/option-combos-in-schema-153.kcad`, bozuk örnekler `broken/option-combos-option-unknown.kcad` ve `broken/option-combos-set-twice.kcad`.

**Şema 155** (docs/adr/0811), oda modülü örneğine `storey`'i ekler (`arch.modules[].instances[].storey`, 0–15): örnek modülün yalnız o katının üyelerini tutar ve onlar örneğin `level`'ında durur (Archicad'in Single Story'si); yazılmazsa örnek bütün katlarıdır, taban `level`'da. Kuralı kıran `bad_value`; önceki şemalarda `unknown_field`. Yazıcı 155'i yalnız tek katlı örnek varken seçer. Örnek `instance-storeys.kcad` (dubleksin üst katı tek başına 2. katta), önceki şema örneği `broken/instance-storeys-in-schema-154.kcad`, bozuk örnek `broken/instance-storeys-past-15.kcad`.

**Şema 245** (docs/adr/8050), oda modülünün kapsamını genişletir: tanımın nesnesi kolon, merdiven, rampa, döşeme ve mahal ayırıcı (rolü olan çoklu çizgi) da olur ve bunların `storey`'i de olur; modülün `runs`'ı mutfak dizilerini tarif olarak tutar (`arch.modules[].runs[]`: `key` kaynak dizinin kimliği, üye anahtarlarından ayrı ve bir kez; `recipe` `cad.casework.run`'ın girdisi beklenen sürümsüz, taban noktasına göre; `storey` 1–15), örneğin `runs`'ı kendi dizilerini (`arch.modules[].instances[].runs[]`: `key` modülün bir dizisi, `uid` örneğin dizisinin kimliği, bir kez); istisna dizinin anahtarı da olabilir. Kuralı kıran `bad_value`; önceki şemalarda `unknown_field`. Yazıcı 245'i yalnız modülde bu türlerden biri ya da mutfak dizisi varken seçer. Örnek `module-scope.kcad` (mutfak dizisi, kolon ve mahal ayırıcı tek modülde), önceki şema örneği `broken/module-scope-in-schema-244.kcad`, bozuk örnekler `broken/module-scope-run-twice.kcad`, `broken/module-scope-run-unknown.kcad`.

**Şema 157** (docs/adr/0837), geometrik kısıt parçasına `{ "kind": "arcEdge", "part", "ring", "index" }` ekler: çoklu çizginin veya alanın dairesel kenarının alt dairesi; uçları ayrı `point/vertex` başvurularıdır. Düz `segment` ve bağımsız `circle` anlamı değişmez. Yazıcı yalnız böyle bir başvuru varken 157'yi seçer; önceki desteklenen şemada bu parça `bad_value` ile reddedilir. Bilinmeyen/rezerve şema önce `schema_version` verir. Örnek `arc-edge-constraints.kcad`; eski şema, fazla alan, fazla indeks ve düz etikette yarıçap örnekleri `broken/arc-edge-*.kcad`.

**Şema 167** (ADR 0931 §2), dever çizelgesine `pivot` alanını ekler: dönme ekseni (`centerline`, `leftEdge`,
`rightEdge`, `insideEdge`, `outsideEdge`). Eksen etrafında dönen çizelgede alan yazılmaz. Yazıcı yalnız kenar
etrafında dönen bir çizelge varken 167'yi seçer; 166 ve öncesi alanı `unknown_field` ile reddeder. Örnek
`road-pivot.kcad`; eski şemada `broken/road-pivot-in-schema-166.kcad`.

**Şema 168** (ADR 0933 §3), kesit takımına üç alan ekler:

- `clip`: iç kurpta buluşan kollar buluşma noktasına kısaltılır.
- `breaks` km yöntemi: `from`, `to`, `tolerance`, isteğe bağlı `most` ve `geometry`; takımın yüzeyi olmalıdır.
- `range` yönteminin `curve` alanı: kurpta ve klotoidde ek aralık.

Yazıcı 168'i yalnız bunlardan biri varken seçer; 167 ve öncesi bunları `unknown_field` ile reddeder. Örnek
`road-section-breaks.kcad`; eski şemada `broken/road-section-breaks-in-schema-167.kcad`.

**Şema 169** (ADR 0934 §2), kübaj hesabına `curve` alanını ekler: kurpta kesitlerin momentleriyle düzeltme, yalnız
`endArea` yönteminde. Yazıcı 169'u yalnız kurp düzeltmeli bir kübaj varken seçer; 168 ve öncesi alanı `unknown_field`
ile reddeder. Örnek `road-volume-curve.kcad`; eski şemada `broken/road-volume-curve-in-schema-168.kcad`.

**Şema 170** (ADR 0939), koridora `verticalSag` (düşey kurpların kiriş yüksekliği, m) ve `refine` (örnekleme denetimi:
`plan` ve `height` sapma toleransları, `least` en kısa adım) alanlarını ekler. Yazıcı 170'i yalnız bu alanlardan biri
olan bir koridor varken seçer; 169 ve öncesi alanları `unknown_field` ile reddeder. Örnek `road-corridor-sampling.kcad`;
eski şemada `broken/road-corridor-sampling-in-schema-169.kcad`.

**Şema 171** (ADR 0944), Brükner'e `unsuitable` (dolguya konamayan kazının payı km aralıklarıyla: `from`, `to`, `share`
yüzde) ve `barriers` (taşıma yolunun geçtiği engeller: `name`, `station`, isteğe bağlı `detour` m; yoksa kapalı)
alanlarını ekler. Yazıcı 171'i yalnız bunlardan biri olan bir Brükner varken seçer; 170 ve öncesi `unknown_field` ile
reddeder. Örnek `road-haul-sorting.kcad`; eski şemada `broken/road-haul-sorting-in-schema-170.kcad`.

**Şema 177** (ADR 0958), tip kesitin yanına `bench` (yarma şevinin basamakları: `height` her basamağın yüksekliği,
`width` genişliği m, isteğe bağlı `fall` basamağın dışa düşen eğimi %) ve aynı biçimde `fillBench` (dolgu şevinin
basamakları) alanlarını ekler. Yazıcı 177'yi yalnız basamaklı bir yan varken seçer; 176 ve öncesi `unknown_field` ile
reddeder. Örnek `road-cut-benches.kcad`; eski şemada
`broken/road-cut-benches-in-schema-176.kcad`.

**Şema 178** (ADR 0960), koridor bölgesine `transition` (m) alanını ekler: bölgenin başından o kadar metre boyunca
tip kesitin yarma ve dolgu şevleri önceki bölgeninkinden bu bölgeninkine doğrusal geçer. Geçiş 0'dan uzun, bölgeden
kısa olur; ilk bölgede ya da önceki bölgenin bittiği yerde başlamayan bölgede `bad_value`'dur. Yazıcı 178'i yalnız
geçişli bir bölge varken seçer; 177 ve öncesi `unknown_field` ile reddeder. Örnek `road-slope-transitions.kcad`; eski
şemada `broken/road-slope-transitions-in-schema-177.kcad`.

**Şema 179** (ADR 0974), kübaja `grid` yöntemini ve `cell` (m) alanını ekler: tasarım ve arazi yüzeyleri düzenli bir
ızgaranın hücre merkezlerinde okunur, hacim hücre alanı çarpı kot farkıdır. Izgara yönteminde hücre 0,01 ile 1000 m
arasıdır; başka yöntemde `cell` ve ızgarada sıyırma ya da diş kazısı `bad_value`'dur. Yazıcı 179'u yalnız ızgara
yöntemli ya da hücre boylu bir kübaj varken seçer; 178 ve öncesi `unknown_field` ile reddeder. Örnek
`road-volume-grid.kcad`; eski şemada `broken/road-volume-grid-in-schema-178.kcad`.

**Şema 182** (ADR 1030; CAD-ADV-13, dalda geçici numara), tabloya üç şey ekler. (1) Tablonun `breaks`'i: sözleşmenin
`TableBreaks`'inin JSON'u, `height` (bir parçanın en büyük derinliği, m; sıfırdan büyük, en çok 10⁶), `gap` (parçalar
arası aralık, m; 0 ya da daha büyük) ve yalnız `true` yazılan `once` (başlık yalnız ilk parçada); tablo parçalara bölünür,
başlık her parçada yinelenir. (2) Hücrenin satır sonu: hücrenin yazısında `\n` (en çok 20 satır; başka denetim
karakteri yine `bad_value`). (3) Veri çıkarımı tablosunun kaynağı: `schedule`'ın `kind: extraction` biçimi, sözleşmenin
`ExtractionSource`'unun JSON'u (`recipe` tarif, `read` okunan çizimlerin ve dış tablonun yolu ile SHA-256 özeti, `keys`
veri satırlarının tekil anahtarları, `copy` son çıkarılan hücreler, tek satır; yalnız `replace` yazılan `overrides`).
Yazıcı 182'yi yalnız bunlardan biri olan bir tablo varken seçer. 181 ve öncesi `breaks`'i ve çıkarım kaynağını
`unknown_field`, satır sonlu hücreyi `bad_value` ile reddeder. Örnek `table-extraction.kcad`; eski şemada
`broken/table-breaks-in-schema-181.kcad`, `broken/table-lines-in-schema-181.kcad`,
`broken/table-extraction-in-schema-181.kcad`.

**Şema 193** (ADR 1201 §1; MAP-01): harita işi öğesinin dosyasının `relative`'i (metin): proje dosyasının klasöründen
yol, `/` ayırıcı, `..` yalnız başta, boş ya da mutlak değil (bağlı GeoPackage'ın `relative`'iyle aynı kural). Yazıcı 193'ü
bir öğenin dosyası `relative` taşıyınca seçer; 192 ve öncesi alanı `unknown_field` sayar
(`broken/map-work-relative-in-schema-192.kcad`); mutlak, ortasında `..` taşıyan ve boş yol `bad_value`
(`broken/map-work-relative-absolute.kcad`, `-climbs`, `-empty`). Örnek `map-work-relative.json/.kcad`.

**Şema 192** (ADR 0979; ROAD-ALIGN-15): aks noktasının `ove`'si (mantıksal; yalnız `true` yazılır): o noktanın kurbu bir
sonraki noktanın kurbuna bir ove klotoidiyle bağlanır, A PI'lardan çözülür. Yazıcı 192'yi bir aks noktası `ove` taşıyınca
seçer; 191 ve öncesi alanı `unknown_field` sayar (`broken/road-ove-in-schema-191.kcad`). Örnek `road-ove.json/.kcad`.

Bu beş şema dalda 193–197 olarak yazıldı; main'le birleşirken 193–199 Harita işlerine verilmişti, 200–204 oldu.

**Şema 200** (ADR 0985; ROAD-SEC-11): aksın `designSpeed`'i ve aks noktasının `speed`'i (km/sa, 0'dan büyük, en çok 200;
paralel aksın kendisininki olmaz, kaynağınınkini kullanır). Noktanın hızı yalnız kendi kurbu içindir, yoksa aksınki
geçerlidir; plandaki some bilgisinin `V`'si budur. Yazıcı 200'ü bir aks ya da nokta hız taşıyınca seçer; 199 ve öncesi
alanları `unknown_field` sayar (`broken/road-speed-in-schema-199.kcad`). Örnek `road-speed.json/.kcad`.

**Şema 201** (ADR 1028; ROAD-SEC-11): aksın `startPlace` ve `endPlace`'i, yolun başının ve sonunun ötesinde gittiği
yerler (metin; kenarında boşluk olmayan, boş olmayan, en çok 80 harf, denetim karakteri yok; paralel aksın kendisininki
olmaz). Plan paftasının uçlarındaki yön oklarının adıdır (KGM 2024: "← KAMAN"). Yazıcı 201'i bir aks yer taşıyınca
seçer; 200 ve öncesi alanları `unknown_field` sayar (`broken/road-places-in-schema-200.kcad`). Örnek
`road-places.json/.kcad`.

**Şema 202** (ADR 1029; ROAD-NUM-04): yüzeyin bulut kaydının `vertical`'ı, bulut dosyalarının söylediği düşey sistem
(WKT'nin `VERT_CS`/`VERTCRS` adı ya da GeoTIFF anahtarından `EPSG:n`; boş olmayan, kenarında boşluk olmayan, en çok 200
harf, denetim karakteri yok). Yoksa sistem bilinmiyor demektir. Yazıcı 202'yi bir bulut kaydı düşey sistem taşıyınca
seçer; 201 ve öncesi alanı `unknown_field` sayar (`broken/road-cloud-heights-in-schema-201.kcad`). Örnek
`road-cloud-heights.json/.kcad`.

**Şema 203** (ADR 1032; ROAD-NUM-03): yüzeyin bulut kaydının `heights`'ı, çağrının söylediği bulut kotları (`from`)
ve noktaların yazıldığı projenin kotları (`to`); ikisi de projenin `heights`'ı gibi bir yükseklik tanımıdır (§ şema 85),
türü bilinen. İkisi ayrıysa kotlar geoit modelleriyle birinden öbürüne çevrilmiştir. Yazıcı 203'ü bir bulut kaydı
`heights` taşıyınca seçer; 202 ve öncesi alanı `unknown_field` sayar
(`broken/road-cloud-turned-in-schema-202.kcad`). Örnek `road-cloud-turned.json/.kcad`.

**Şema 204** (ADR 1041; ROAD-VOL-01): kübajın onayının (`approved` ve `history`'deki her biri) `sources`'u ve
`algorithm`'ı, onaylanan rakamların hesaplandığı kaynaklar ve yöntemin algoritması. `sources` bir haritadır: `corridor`,
`alignment`, `profile` (`id`, `revision`), `templates` (aynı biçimde liste, en çok 256: koridorun bölge sınırı), isteğe bağlı
`superelevation`, `surface` (`id`, isteğe bağlı `digest` ve `built`: 64 küçük onaltılık rakam). Kimlik boş olmayan,
en çok 64 harflik bir sözcük, sürüm 32 bitlik doğal sayıdır. `algorithm` `ad/sürüm` biçiminde (`kentos.end-area/1`;
küçük harf, rakam, nokta ve tire, en çok 64 harf). İkisi de isteğe bağlıdır; şema 204'ten önce yapılan onayda yoktur.
Yazıcı 204'ü bir onay bunlardan birini taşıyınca seçer; 203 ve öncesi alanları `unknown_field` sayar
(`broken/road-approval-sources-in-schema-203.kcad`). Örnek `road-approval-sources.json/.kcad`.

**Şema 205** (ADR 1840; MAP-15): iki yüzeyin kazı ve dolgu bölgelerinin çizimi (`road.terrains.cutfill`), yol ya da
harita projesinin `road.drawings`'inde sıfır hattınınki gibi kaynaklarının damgalarıyla (taban ana kaynak, karşılaştırma
öbür kaynak); girdisinde isteğe bağlı `interval` (bantların aralığı, m) olur. Kaydın biçimi şema 198'inkidir, yalnız
komutu yenidir. Yazıcı 205'i böyle bir çizim varken seçer; 204 ve öncesi komutu tanımaz, `bad_value` sayar
(`broken/cutfill-drawing-in-schema-204.kcad`). Örnek `map-cutfill.json/.kcad`.

**Şema 206** (ADR 2080; MAP-01): harita işinin onay damgası ve dosyası olmayan öğeden türetme. `mapWork` öğesinde
isteğe bağlı `approved`: onayın damgaladığı revizyon (64 küçük onaltılık haneli SHA-256; dosyası olanın dosya
revizyonu, olmayanın içerik revizyonu `kentos.work-content/1`), yalnız `approved` durumundaki öğede. Bir türetmenin
`source`'u dosyası olmayan öğe de olabilir; `revision` o zaman öğenin içerik revizyonudur. İçerik revizyonu dosyada
saklanmaz, okunurken nesnelerden hesaplanır. Yazıcı 206'yı bir damga ya da dosyasız kaynaktan türetme varken seçer;
205 ve öncesi `approved`'u `unknown_field` (`broken/map-work-stamps-in-schema-205.kcad`), dosyası olmayan öğeden
türetmeyi `bad_value` sayar (`broken/map-work-no-file-source.kcad`). Damga onaylı olmayan öğede ya da SHA-256 değilse
`bad_value` (`broken/map-work-stamp-not-approved.kcad`, `broken/map-work-stamp-not-sha.kcad`). Örnek
`map-work-stamps.json/.kcad`.

**Şema 207** (ADR 2520; MAP-03): GNSS arşivinin bilinen noktasının kendi hızı. `mapSurvey.known` kaydında isteğe bağlı
`velocity`: çerçevenin yer merkezli X, Y, Z hızı (m/yıl), noktayı `epoch`'undan ölçme epokuna taşır. Her bileşen sonlu
ve en çok 1 m/yıldır; hızı olan noktanın `epoch`'u vardır, yoksa `bad_value` (`broken/map-survey-velocity-no-epoch.kcad`,
`broken/map-survey-velocity-too-fast.kcad`). Yazıcı 207'yi bir bilinen noktanın hızı varken seçer; 206 ve öncesi
`velocity`'yi `unknown_field` sayar (`broken/map-survey-velocity-in-schema-206.kcad`). Örnek
`map-survey-velocity.json/.kcad`.

**Şema 208** (ADR 2580; MAP-06): harita bağı. Kısıtın parçasında yeni tür `boundary` (`part`, `ring`, `index`): bir
alanın ya da tek parçalı çoklu çizginin yalnız kendine paralel kayan düz kenarı (Paralel kaydır'ın kuralı). Yalnız
uzaklık kuralı alır: `a` bir düz kenar (`segment`) ya da başka bir sınır kenarı, `b` sınır kenarı, `axis` yazılmaz;
başka kural, ters sıra ya da duvar çizgisi ve pervazla birlikte `bad_value` (`broken/map-bond-parallel.kcad`,
`broken/map-bond-boundary-first.kcad`). Yazıcı 208'i bir kısıt sınır kenarı anınca seçer; 207 ve öncesi sınır kenarını
`bad_value` sayar (`broken/map-bond-in-schema-207.kcad`). Örnek `map-bond.json/.kcad`.

**Şema 209** (ADR 2840; MAP-20): yol çiziminin kaydında işlem sürümü ve çıktı revizyonu. `settings.road.drawings[i]`'ye
`version` (çizen komutun sürümü, 32 bitlik doğal sayı, en az 1) ve `revision` (yazımının yaptığı çizim revizyonu,
komutların yazdığı gibi ondalık rakamlar, en çok 20 hane ve 64 bite sığar). İkisi de isteğe bağlıdır; eski kayıt
yazmaz. 0 sürüm ya da rakam olmayan revizyon `bad_value` (`broken/drawing-version-zero.kcad`,
`broken/drawing-revision-not-digits.kcad`). Yazıcı 209'u bir kayıt bunlardan birini taşıyınca seçer; 208 ve öncesi
`bad_value` sayar (`broken/drawing-provenance-in-schema-208.kcad`). Örnek `map-drawing-provenance.json/.kcad`.

**Şema 210** (ADR 2880; MAP-01): onay damgasının nesneleri. `settings.mapWork.items[i]`'ye `approvedObjects`:
`[[kalıcı kimlik, nesne özeti], …]`, onaylanan öğenin damgaladığı liste (ADR 2080 §1'in içerik revizyonunun listesi).
Yalnız dosyası olmayan, onaylı ve damgalı öğede olur; kimlikler boş değildir, kimliğe göre kesin artan sıradadır
(tekrarsız), özetler 64 küçük onaltılık hanedir, en çok 100 000 çift. Listenin boşluksuz JSON'unun SHA-256'sı öğenin
`approved` damgasıdır; değilse, dosyası olan öğede, damgasız ya da sırasız listede `bad_value`
(`broken/map-work-approved-objects-not-the-stamp.kcad`, `broken/map-work-approved-objects-on-a-file.kcad`,
`broken/map-work-approved-objects-twice.kcad`). Boş liste yazılmaz. Yazıcı 210'u bir öğe listeyi taşıyınca seçer; 209
ve öncesinde alan bilinmez (`unknown_field`, `broken/map-work-approved-objects-in-schema-209.kcad`). Örnek
`map-work-approved-objects.json/.kcad`.

**Şema 211** (ADR 3280; MAP-01): onaylanan nesnelerin parçaları. `settings.mapWork.items[i]`'ye `approvedParts`:
`approvedObjects` ile bire bir (aynı sayı, aynı sıra), her nesne için dört özet: geometri, öznitelikler, katman, görünüş.
Her biri nesnenin anlık görüntü biçiminin (`id`'siz) o parçasının alanlarından oluşan nesnenin boşluksuz, anahtarları
sıralı JSON'unun SHA-256'sının ilk 16 küçük onaltılık hanesidir: öznitelikler `attrs` ve `attachments`, katman `layerId`,
görünüş `color`, `label`, `symbol`, `lineWeight`, `labelPins`, `lineType`, `linePattern`, `lineTypeScale`,
`transparency`, `order`, `byLayer`, `wipeout`; geri kalan her alan (`kind` ve türün kendi alanları) geometridir. Sayısı
listeninkinden farklı ya da 16 haneden başka özet `bad_value` (`broken/map-work-approved-parts-not-one-to-one.kcad`,
`broken/map-work-approved-parts-short-digest.kcad`). Boş liste yazılmaz. Yazıcı 211'i bir öğe parçaları taşıyınca seçer;
210 ve öncesinde alan bilinmez (`unknown_field`, `broken/map-work-approved-parts-in-schema-210.kcad`). Örnek
`map-work-approved-parts.json/.kcad`.

**Şema 212** (ADR 3560; MAP-16): bir altyapı ağının hat profili çizimi (`cad.pipes.profile`), yol ya da harita projesinin
`road.drawings`'inde kaynaklarının damgalarıyla. Kaynak türlerine `network` eklenir: ana kaynak ağdır (girdinin
`network`'ü ağın kimliğiyle), zemini okunan yüzey (`ground.surface`) ve kesişen ağ (`crossing.network`) öbür kaynaklardır.
Ağın damgası `{"network": tanım, "objects": [kenar ve düğüm katmanlarındaki nesneler, çizim sırasıyla]}`'nin kanonik
JSON'unun (sayılar kayan noktalı) SHA-256'sının ilk 16 hanesidir; katmanın süzgeci uygulanmaz. Kaydın biçimi şema 198'inki
ve 209'unkidir. Yazıcı 212'yi böyle bir çizim ya da `network` kaynağı varken seçer; 211 ve öncesi komutu ve türü
tanımaz, `bad_value` sayar (`broken/pipe-profile-drawing-in-schema-211.kcad`). Örnek `map-pipe-profile.json/.kcad`.

Aynı adımda (ADR 3560) çizimin nesnelerinin damgası (`digest`) nesnelerin belgedeki sayısı (`id`) olmadan hesaplanır:
dosya yeniden okununca sayılar sıklaşır, kimlik kalıcı kimliktir. Daha önce sayıyla yazılmış kayıt, sayılar değişmedikçe
elle değişmemiş sayılır; yeniden çizilince sayısız damgayı alır. Biçim değişmez (damga yine 16 hane).

**Şema 213** (ADR 3680; MAP-01): onaylanan nesnelerin değerleri. `settings.mapWork.items[i]`'ye `approvedValues`:
`approvedObjects` ile bire bir (aynı sayı, aynı sıra), her nesne için bir metin: nesnenin özetinin (`kentos.object-digest/1`)
alındığı metnin kendisi, yani nesnenin anlık görüntü biçiminin `id`'siz, anahtarları sıralı, boşluksuz JSON'u. Her
metnin SHA-256'sı listedeki özettir; tutmayan `bad_value` (`broken/map-work-approved-values-not-the-digest.kcad`).
Sayısı listeninkinden farklı (`broken/map-work-approved-values-not-one-to-one.kcad`) ya da metinleri birlikte 4 MiB'tan
(4 194 304 bayt, UTF-8) uzun liste `bad_value`. Boş liste yazılmaz. Yazıcı 213'ü bir öğe değerleri taşıyınca seçer; 212
ve öncesinde alan bilinmez (`unknown_field`, `broken/map-work-approved-values-in-schema-212.kcad`). Örnek
`map-work-approved-values.json/.kcad`.

**Şema 214** (ADR 3920; MAP-14): yüzey yapıştırma. `road.surfaces[].edits`'e (şema 196) yeni bir düzenleme:
`{"op": "paste", "terrain": "<kimlik>"}`, projenin başka bir yüzeyi. Boş (ya da yalnız boşluk) kimlik ve yüzeyin kendi
kimliği `bad_value` (`broken/surface-pastes-no-id.kcad`, `broken/surface-pastes-itself.kcad`). Projede olmayan ya da
döngüye giren yüzey dosyada geçerlidir; yüzey kurulurken söylenir. Yazıcı 214'ü bir yüzey yapıştırma taşıyınca seçer;
213 ve öncesi düzenlemeyi tanımaz (`unknown_field`, `broken/surface-pastes-in-schema-213.kcad`). Örnek
`surface-pastes.json/.kcad`.

**Şema 215** (ADR 4140; MAP-04): inceleme notunun kaydettiği karar. `reviewNotes[]`'e (şema 180) isteğe bağlı
`decision`: `command`, `candidate` (küçük harfli UUID), `source` (kısa etiket, en çok 120), `accept`, `class` (kısa
etiket, 64), `fields` (ad: kısa etiket; değer: not metni), `reject` (not metni), `asset` (UUID). Not, adayına ve varlığa
bağlı olmalıdır (`anchors`); karar bir şey söylemeli, kabul ile ret birlikte, varlıklı ret olmaz: değilse `bad_value`
(`broken/review-decisions-unbound.kcad`, `broken/review-decisions-reject-with-asset.kcad`). Yazıcı 215'i bir not karar
taşıyınca seçer; 214 ve öncesi alanı tanımaz (`unknown_field`, `broken/review-decisions-in-schema-214.kcad`). Örnek
`review-decisions.json/.kcad`.

**Şema 216** (ADR 4220; MAP-08): parsel kayıtları, `settings.parcelRegister` (JSON'u olduğu gibi): `documents`
(`number` 1'den, tek; `name` çizimde tek, kısa etiket en çok 120; `kind` 120, `date` 64 kısa etiket; `note` en çok 4000),
`boundaries` (`number` tek; `from` ve `to` yerleri, doğu sonra kuzey sırasıyla küçük olan başta, aynı yer değil; sonlu
`bulge`, 0 yazılmaz; `createdBy` ve sonraki bir belge olarak `closedBy`) ve `parcels` (`number` tek; `il`, `ilce`,
`mahalle` kısa etiket ya da yok, `ada` ve `parsel` kısa etiket; `createdBy`, `closedBy`; `statedArea` düz ondalık
(rakamlar, bir nokta ya da virgül, en çok 64); güncelken `uid` (küçük harfli UUID), kapanınca yok; `rings`: her biri
`part` (0, 1, 2 … sırasıyla, parça dış halkasıyla açılır), `hole` ve en az üç sınırlık `edges`; eksi numara sınırı
`to`'dan `from`'a yürür, her sınır bir sonrakinin başladığı yerde biter). Güncel parseller ayrı alanları ve kimlikleri
(İl/İlçe/Mahalle/Ada/Parsel) taşır, yalnız güncel sınırları kullanır; her sınır bir parselin, güncel olanı bir güncel
parselin. Değilse `bad_value` (`broken/parcel-register-open-ring.kcad`, `broken/parcel-register-one-area.kcad`). Yazıcı
216'yı kayıt olunca seçer; 215 ve öncesi alanı tanımaz (`unknown_field`, `broken/parcel-register-in-schema-215.kcad`).
Örnek `parcel-register.json/.kcad`.
**Şema 217** (ADR 8012; ADV-15): mimari ayarların (`arch`) haritasına projenin planlarının kesildiği yüksekliği
ekler: `cutHeight` (metre, float, 0,3 ile 3 arası; değilse `bad_value`, `broken/plan-cut-out-of-range.kcad`). Yoksa
plan 1,10 m'den kesilir (ADR 0719); yeni Mimari projesi 1,20 yazar. Yazıcı 217'yi ayar bir kesme yüksekliği taşıyınca
seçer; 216 ve öncesi alanı `unknown_field` sayar (`broken/plan-cut-in-schema-216.kcad`). Örnek `plan-cut.json/.kcad`.

**Şema 218** (ADR 8013): mimari ayarların (`arch`) haritasına planın çizgilerinin nasıl ağırlıklandırıldığını ekler:
`lineGroups` (numaralı metin: `own` her nesne kendi kaleminde, `byScale` TS 88-23 / ISO 128-23 çizgi grubu ölçeğe göre;
başkası `bad_value`, `broken/line-groups-unknown.kcad`). Yoksa her nesne kendi kalemindedir; yeni Mimari projesi
`byScale` yazar. Yazıcı 218'i ayar `lineGroups` taşıyınca seçer; 217 ve öncesi alanı `unknown_field` sayar
(`broken/line-groups-in-schema-217.kcad`). Örnek `line-groups.json/.kcad`.

**Şema 246** (ADR 4740; MAP-14): pafta eğrilerinin çizimi (`road.terrains.sheetcontours`), yol ya da harita projesinin
`road.drawings`'inde kaynaklarının damgalarıyla. Kaynak türlerine `layer` eklenir: ana kaynak yüzeydir; eğrilerin okuduğu
katmanlar (detay, şev üstü ve dibi, seçilen noktalar, yerleşik alan, yol) öbür kaynaklardır, kimlikleri katmanın
kimliğidir (boşluk taşıyabilir, en çok 256 karakter). Katmanın damgası, katmandaki nesnelerin çizim sırasıyla, her birinin
tabanının alanları çıkarılmış JSON'unun (türü ve geometrisi) listesinin kanonik JSON'unun (sayılar kayan noktalı)
SHA-256'sının ilk 16 hanesidir. `road.rebuildWhole` (mantıksal; yalnız `true` yazılır): yeniden üretim, elle de
kendiliğinden de her çizimi bütün çizer; yazılmamışsa yalnız değişeni yazar (ADR 4320). Yazıcı 246'yı böyle bir çizim,
`layer` kaynağı ya da `rebuildWhole` varken seçer; 245 ve öncesi üçünü de `bad_value` sayar
(`broken/sheet-contour-drawing-in-schema-245.kcad`). Örnek `map-sheet-contours.json/.kcad`.

**Şema 250** (ADR 5040; MAP-09): imar planının projede saklanan verisi, `settings.zoningPlan` (JSON'u olduğu gibi;
boşsa yazılmaz): `symbols` (kullanıcının sembol seçimleri: `level`, `use`, `symbol`, her biri boşluksuz başlayıp biten
1–200 karakter; aynı kademe ve kullanım bir kez; en çok 1000) ve `drafts` (plan değişikliği taslakları, en çok 100: `id`
1–64 karakter, tek; `plan` planın `PlanKimlik`'i; `revision` taslağın yapıldığı çizim sürümü, tamsayı yazısı; `reason`
gerekçe, 1–4000 karakter; `changes` 1–10000 değişiklik: `area` karar alanının küçük harfli UUID'si, `field` `Kullanim`,
`Nizam`, `TAKS`, `KAKS`, `KatAdedi`, `Hmax`, `OnCekme`, `YanCekme` ya da `ArkaCekme`, `before` (boş olabilir) ve `after`
(boş olmaz) en çok 200 karakter ve birbirinden farklı; aynı alanın aynı alanı bir kez). Taslak yürürlükteki karar
alanlarını değiştirmez. Yazıcı 250'yi veri varken seçer; 249 ve öncesi alanı `unknown_field` sayar
(`broken/zoning-plan-in-schema-249.kcad`); gerekçesiz taslak, taslağın değiştirmediği alan ve iki kez seçilen kademe ve
kullanım `bad_value`. Örnek `zoning-plan.json/.kcad`.

**Şema 249** (ADR 5020; MAP-08): parsel kayıtlarının (`settings.parcelRegister`) belgelerin yazdığı kenar ölçüleri
(`lengths`: `boundary`, `document`, `length` metre olarak sıfırdan büyük düz ondalık, yazıldığı gibi; belge sınırdan önce
gelmez; bir sınıra bir belgeden bir kez), belge taslakları (`drafts`: belgelerden ayrı `number`; adı belgeler ve
taslaklar arasında tek; `create` alanların kimliği, belgedeki alanı, halkaları `pts` ve isteğe bağlı `bulges` ile ve
kenar ölçüleri `lengths` (`ring`, `edge`, `length`); `close` kayıtlı parseller, her biri bir kez; en az biri) ve belgenin
dışarıda verilen onayı (`documents[].approval`: `reference` 1–64 karakter, isteğe bağlı `date` 64, `by` 120). Yazıcı
249'u bunlardan biri varken seçer; 248 ve öncesi `unknown_field` sayar (`broken/parcel-drafts-in-schema-248.kcad`);
sıfır ölçü ve belgeyle aynı adlı taslak `bad_value`. Örnek `parcel-drafts.json/.kcad`.

**Şema 251** (ADR 5100; MAP-13): nokta bulutu dosyasının çizimdeki konumu (`sources[].pose`): dosyayı yeniden yazmadan
dosyanın noktalarını çizime götüren katı dönüşüm, satır satır 16 sayı (sol üst 3 × 3 dönme, dördüncü sütun öteleme, son
satır 0 0 0 1; RᵀR = I 10⁻⁹ içinde, determinant artı); bulutun `bounds`'u dosyaların konumdaki kutularının birleşimidir.
Yazıcı 251'i bir dosyanın konumu varken seçer; 250 ve öncesi alanı `unknown_field` sayar
(`broken/pointcloud-pose-in-schema-250.kcad`); ölçekli konum ve 15 sayı `bad_value`. Örnek `pointcloud-poses.json/.kcad`.

**Şema 248** (ADR 4920; MAP-03): GNSS arşivinin baz oturumları (`mapSurvey.baselineSessions`: `bo-N`, arazi ölçümü,
dosyadaki adı `name`, isteğe bağlı `start`/`end`, 2–100 bazı `baselines` (bir baz en çok bir oturumda), korelasyon
blokları `blocks` (`row`, `col`: oturumun iki ayrı bazı, her çift bir kez, en çok n(n − 1)/2; `r`: satır satır dokuz
korelasyon, −1 ile 1 arasında), isteğe bağlı GVX `file`); ağ dengelemesinin oturumları (`adjustments[].sessions`);
bilinen noktaların kabul farkı sınırı (`mapSurvey.tolerance`: `horizontal` ve/veya `vertical` 0'dan büyük metre,
`source` 1–500 karakter); ağ noktasının hızı (`points[].result.velocity`: `enu` m/yıl, her biri en çok 1; `grid` adı ve
SHA-256'sı). Yazıcı 248'i bunlardan biri varken seçer; 247 ve öncesi alanları `unknown_field` sayar
(`broken/map-survey-sessions-in-schema-247.kcad`); tek bazlı oturum, 1'i aşan korelasyon ve 0 sınır `bad_value`. Örnek
`map-survey-sessions.json/.kcad`.

**Şema 247** (ADR 4880; MAP-01): harita işi öğesinin tipli katman profili (`mapWork.items[].profile`): `name` (veri
profilinin adı, başında ve sonunda boşluk olmayan 1–200 karakter) ve `classes` (sınıf kimlikleri, her biri bir kez, en
çok 64; boş liste yazılmaz: hepsi demektir). Yazıcı 247'yi bir öğenin profili varken seçer; 246 ve öncesi alanı
`unknown_field` sayar (`broken/map-work-profile-in-schema-246.kcad`); boş liste, iki kez yazılmış sınıf ve boşluklu ad
`bad_value`. Örnek `map-work-profile.json/.kcad`.

**Şema 191** (ADR 0977; ROAD-DEVER-08): yol projesinin eğimleri oran olarak yazılır (düşey bölü yatay; −0,025
%−2,5'tir): tip kesit bileşeninin `slope`'u, basamağın `fall`'ı, dever çizelgesinin `normalLeft`/`normalRight`'ı,
kurbun `rate`'i, satırın `left`/`right`'ı, menfezin `slope`'u, platformun `grade`'i, kübajın diş kazısının
`bench.slope`'u. Alan adları değişmedi, birimleri değişti: 190 ve öncesi bunları yüzde yazmıştır ve okuyucu her birini
100'e böler (IEEE bölmesi; eski dosya bugünkü çizim olarak okunur). Yazıcı 191'i yol ayarlarında bu alanlardan
birini taşıyan liste (tip kesit, dever, menfez, platform ya da diş kazılı kübaj) varken seçer: eski bir okuyucu oranı
yüzde sanacağı için dosyayı “daha yeni” diye açmaz. Sınırlar oranla: enine eğim ve normal eğim en çok 1, basamak
eğimi 0–0,5, menfez eğimi 0–1, platform eğimi en çok 1, diş kazısının eğimi (0, 10]. Örnek `road-*.kcad` (hepsi 191);
eski şemanın dosyaları `road-work-percent.kcad` (162) ve `road-volume-grid-percent.kcad` (179), içerikleri
`road-work.json` ve `road-volume-grid.json` (`rewrite: false`).

**Şema 190** (ADR 1129; CAD-ADV-12): ayarların `standardExceptions`'ı (sözleşmenin
`StandardException` listesinin JSON'u: bulgunun türü `kind`, konusu `subject`, katmanı `layer`, standardın kaynağı
`standard` ve `revision`'ı, kabul anındaki `expected`/`found`, gerekçe `reason` (boşluktan ibaret değil, en çok 500
karakter), isteğe bağlı `by` ve `at`; boş liste yazılmaz, aynı tür, konu ve katman aynı standart için bir kez,
bilinmeyen alan `unknown_field`). Yazıcı 190'ı yalnız kabul edilmiş bulgu varken seçer; 189 ve öncesi alanı
`unknown_field` sayar (`broken/standard-exceptions-in-schema-189.kcad`). Örnek `standard-exceptions.json/.kcad`; bozuklar
`broken/standard-exceptions-{unknown-field,reason,duplicate}.kcad`.

**Şema 194** (ADR 1340 §5; MAP-03): ayarların `mapSurvey`'i, harita projesinin GNSS
arşivi (sözleşmenin `MapSurvey`'inin JSON'u; 9 harfli anahtarlar arasında `lineTypes`'tan sonra). Beş liste, her kayıt
baştaki sıfırsız ve listeler arasında tek kimlikle: `campaigns` (`kp-N`; ad, harita işi öğesi `is-N`, operatör, epok
kararı 1900–2100, hız ızgarası adı ve SHA-256'sı), `sessions` (`os-N`; arazi ölçümü, işaret, `YYYY-AA-GGTss:dd:sn[.k]Z`
zamanları — bitiş başlangıçtan önce değil —, zaman sistemi, alıcı, anten: 0–100 m, `slant` ise 0 < yarıçap < yükseklik,
yarıçap ve ofset yalnız `slant`'ta, `arp` yazılmaz; dosya `rinex`/`nmea`/`gpx` SHA-256'sıyla; RINEX başlık bilgileri; ham
ölçümler yalnız NMEA/GPX dosyasından, en çok 86 400), `solutions` (`cz-N`; oturum, tür `receiver`/`processed`/`ppp`,
enlem ±90, boylam ±180, elipsoit yüksekliği, EPSG kodu, epok, uygulanmış anten 0–100 m, σ > 0, öncü küçükleri pozitif
kovaryans KK KD KY DD DY YY, yaş ≥ 0, rapor dosyası, tarif ≤ 2000, `from..to` oturumun ham ölçümleri içinde, dışlama
nedeni ≤ 500, `adjust` yalnız true), `points` (`kn-N`; bir işaretin tek noktası, tek nesne, revizyonlar 1'den sırayla
ve bugünkü sonuncu, çözümleri işaretinin), `uses` (`kb-N`; bir nesne tek kayıtta, noktaları ve geçerli revizyonları).
Boş yapı ve boş liste yazılmaz; yalnız `cadWork: map` projesinin olur; kurala uymayan `bad_value`. Yazıcı 194'ü yalnız
`mapSurvey` varken seçer; 193 ve öncesi alanı `unknown_field` sayar (`broken/map-survey-in-schema-193.kcad`). Örnek
`map-survey.json/.kcad`; bozuklar `broken/map-survey-{not-map,mark-twice,covariance,revision-gap}.kcad`.

**Şema 195** (ADR 1520; MAP-14): harita projesinin arazi yüzeyleri. Ayarların `road`'u (şema 159) `cadWork: map`
projesinde de yazılır, ama yalnız `surfaces` taşır; hizalama, profil, kesit, koridor ya da yol'un başka bir parçası
`bad_value`'dur. Yazıcı 195'i harita projesinde `road` varken seçer; 194 ve öncesi harita projesinin `road`'unu
`bad_value` sayar (`broken/map-surfaces-in-schema-194.kcad`). Örnek `map-surfaces.json/.kcad`; bozuk
`broken/map-surfaces-alignment.kcad`.

**Şema 196** (ADR 1560; MAP-14): arazi yüzeyinin düzenlemeleri, `road.surfaces[].edits`: sıralı, en çok 10 000, her biri
`op`'u ile: `addPoint` (`x`, `y`, `z`), `setHeight` (`x`, `y`, `z`), `addEdge` (`ax`, `ay`, `bx`, `by`; iki uç ayrı
yerde), `removeTriangle` (`x`, `y`); sayılar sonlu; boş liste yazılmaz; kurala uymayan `bad_value`. Yazıcı 196'yı bir
yüzeyin düzenlemesi varken seçer; 195 ve öncesi alanı `unknown_field` sayar
(`broken/surface-edits-in-schema-195.kcad`). Örnek `surface-edits.json/.kcad`; bozuk
`broken/surface-edits-edge-of-no-length.kcad`.

**Şema 197** (ADR 1580; MAP-15): harita projesinin platformları. `cadWork: map` projesinin `road`'u yüzeylerin
yanında `platforms` da taşır (şema 159'un platform kuralları); başka bir yol parçası yine `bad_value`'dur. Yazıcı
197'yi harita projesinde platform varken seçer; 196 ve öncesi bunu `bad_value` sayar
(`broken/map-platforms-in-schema-196.kcad`). Örnek `map-platforms.json/.kcad`.

**Şema 198** (ADR 1720; MAP-20): harita projesinin çizimleri. `cadWork: map` projesinin `road`'u yüzeyleri ve
platformlarının yanında komutlarının onlardan yaptığı çizimleri de (`drawings`: eş yükselti eğrileri, planda platform,
sıfır hattı; kaynaklarının damgalarıyla) ve eskiyenleri kendiliğinden yeniden üretme seçimini (`autoRebuild`) taşır;
başka bir yol parçası yine `bad_value`'dur. Yazıcı 198'i harita
projesinde çizim varken seçer; 197 ve öncesi bunu `bad_value` sayar (`broken/map-drawings-in-schema-197.kcad`). Sıfır
hattı çizimi (`road.terrains.zeroline`, ADR 1620) de her projede 198'indir; 197 komutu tanımaz
(`broken/zeroline-drawing-in-schema-197.kcad`). Örnek
`map-drawings.json/.kcad`.

**Şema 199** (ADR 1740; MAP-03, MAP-05): GNSS arşivinin ağı. `mapSurvey` baz vektörlerini (`baselines`, `bz-N`: arazi
ölçümü, iki ayrı işaret, ECEF ΔX ΔY ΔZ ve pozitif tanımlı kovaryans, gözlem zamanları, çözüm türü, yazılım, GVX ya da baz
metni dosyası ve oradaki kimliği, yeniden işleme tarifi, dışlama nedeni, `adjust`), bilinen noktaları (`known`, `bn-N`:
işaret, enlem, boylam, elipsoit yüksekliği, coğrafi çerçeve, epok, σ kuzey/doğu/yukarı ise ağırlıklı, kaynak, dışlama;
bir işaretin dışlanmamış tek bilinen noktası olur) ve ağ dengelemelerini (`adjustments`, `da-N`: bazları ve bilinen
noktaları arşivde ve birer kez, serbest dengelemede tutulan, varyans çarpanı, sınıf ve kural paketi birlikte, iki
aşamanın m0'ı ve serbestliği, çerçeve, epok) taşır; kabul edilen noktanın sonucu `method: network` ve `adjustment` ile
dengelemesini adlandırır, çözümü olmaz. Yazıcı 199'u bunlardan biri varken seçer; 198 ve öncesi `bad_value` sayar
(`broken/map-survey-network-in-schema-198.kcad`). Bozuklar: iki ucu aynı işaret olan baz, pozitif tanımlı olmayan baz
kovaryansı, bir işarette iki dışlanmamış bilinen nokta, arşivde olmayan bazı adlandıran dengeleme, çözümü olan ağ noktası
(`broken/map-survey-*.kcad`). Örnek `map-survey-network.json/.kcad`.

**Şema 189** (ADR 1260; MAP-07): topoloji ayarlarının kalite `profile`'ı ve istisnanın
`decision`, `reason`, `ruleDigest`, `scope` alanları (§6.4.5). Yazıcı 189'u yalnız profil ya da bu alanlardan biri
varken seçer; öncesi alanları `unknown_field` sayar (`broken/topology-reviews-in-schema-188.kcad`). Örnek
`topology-reviews.json/.kcad`; bozuklar: hassasiyetin iki katından küçük tolerans
(`broken/topology-profile-tolerance-below-precision.kcad`), boş gerekçe (`broken/topology-review-reason-blank.kcad`),
bilinmeyen karar (`broken/topology-review-decision-unknown.kcad`), hepsi `bad_value`.
**Şema 188** (ADR 1200 §2; MAP-01): ayarların `mapWork`'ü, harita projesinin iş yapısı
(sözleşmenin `MapWork`'ünün JSON'u; 7 harfli anahtarlar arasında `mapSrid`'den sonra). `items`: kimlik `is-N` (baştaki
sıfırsız, tek), `kind` (`campaign`, `reference`, `working`, `design`, `check`, `delivery`), 1–200 karakterlik kenarı
boşluksuz `name`, `draft` değilse `status` (`review`, `approved`), varsa `layers` (bir katman tek öğede), varsa `file`
(`path` boş olmayan, `revision` 64 küçük onaltılık haneli SHA-256); `derivations`: kimlik `tr-N`, dosyası olan bir
öğe `source` (şema 206'dan dosyası olmayan da), SHA-256 `revision`, 1–200 karakterlik `operation`, 1–1 000 000 küçük harfli UUID `uids` (bir nesne tek
kayıtta). Boş yapı, `draft` durumu ve boş liste yazılmaz; yalnız `cadWork: map` projesinin olur; kurala uymayan
`bad_value`. Yazıcı 188'i yalnız `mapWork` varken seçer; 187 ve öncesi alanı `unknown_field` sayar
(`broken/map-work-in-schema-187.kcad`). Örnek `map-work.json/.kcad`; bozuklar
`broken/map-work-{not-map,shared-layer,no-file-source,object-twice,draft-written}.kcad`.

**Şema 187** (ADR 1025; CAD-ADV-11): kılavuz stilinin `textStyle`'ı (notun yazıldığı proje yazı stili, adıyla; ad
kuralı şema 186'nınki). Yazıcı 187'yi yalnız bir kılavuz stili `textStyle` taşıyınca seçer; 186 ve öncesi alanı
`unknown_field` sayar (`broken/leader-text-style-in-schema-186.kcad`). Örnek `leader-text-style.json/.kcad`.

**Şema 186** (ADR 1023; CAD-ADV-11): ölçü stilinin `textStyle`'ı (değerin yazıldığı proje yazı stili, adıyla; boş
olmayan, kenarı boşluksuz, en çok 256 bayt metin; yoksa `bad_value`). Yazıcı 186'yı yalnız bir ölçü stili `textStyle`
taşıyınca seçer; 185 ve öncesi alanı `unknown_field` sayar (`broken/dimension-text-style-in-schema-185.kcad`). Örnek
`dimension-text-style.json/.kcad`; bozuklar `broken/dimension-text-style-{empty,spaces}.kcad`.

**Şema 185** (ADR 1126 §2; CAD-ADV-12, dalda geçici numara): ayarların `tableStyles`'ı (sözleşmenin `TableStyleDef`
listesinin JSON'u: kimlik, ad, `title`/`header`/`data` hücre stilleri; boş liste yazılmaz; ad kuralı yazı stillerininki;
yükseklik 0'dan büyük, kenar boşluğu ve kalınlık 0–100 mm, renkler `#rrggbb`, bilinmeyen alan `unknown_field`) ve
tablonun `tableStyle`'ı (boş olmayan metin, izlediği stilin kimliği). Yazıcı 185'i yalnız tablo stili ya da stil izleyen
tablo varken seçer; 184 ve öncesi ikisini de `unknown_field` sayar (`broken/table-styles-in-schema-184.kcad`). Örnek
`table-styles.json/.kcad`; bozuklar `broken/table-styles-{unknown-field,duplicate,height,colour,empty-ref}.kcad`.

**Şema 184** (ADR 1120 §4; CAD-ADV-11, dalda geçici numara): yazı stilinin `bigFontFile`'ı (aşağıda) ve
`styles.items`'ta AutoCAD-86 unifont 1.0 ya da bigfont 1.0 imzalı gömülü SHX kaynağı. Yazıcı 184'ü yalnız bunlardan
biri varken seçer; 183 ve öncesi alanı `unknown_field`, font kaynağını `bad_value` ile reddeder. Tanımı gömülmesine
izin vermeyen (tür bit 1) unifont her şemada `bad_value`'dur (`broken/shx-fonts-not-embeddable.kcad`). Örnek
`shx-fonts.json/.kcad`.

**Şema 183** (ADR 1100 §3; CAD-ADV-12, dalda geçici numara), ayarlara `approvedSheetTemplates`'i ekler: bağlı ofis
standartlarının onayladığı pafta şablonu sürümleri, sözleşmenin `ApprovedSheetTemplate` listesinin JSON'u
(`templateId` 1–128 bayt, kenar boşluksuz, denetim karakteri yok, büyük-küçük harf ayrımsız tekil; `revision` en az
1; `standard` ve `standardRevision` onaylayan standardın kimliği ve revizyonu, 1–128 bayt). En çok 256 kayıt; boş
liste yazılmaz. Ayarların en uzun anahtarı olduğundan sona yazılır. Kayıt paftaları değiştirmez. Yazıcı 183'ü yalnız
bu liste doluyken seçer; 182 ve öncesi alanı `unknown_field` ile, yinelenen kimliği ve sıfır revizyonu `bad_value` ile
reddeder. Örnek `approved-sheet-templates.kcad`; `broken/approved-sheet-templates-in-schema-182.kcad`,
`broken/approved-sheet-templates-duplicate.kcad`, `broken/approved-sheet-templates-revision.kcad`.

**Şema 176** (ADR 0957), kübajın katsayı satırına `densities` (zemin raporunun yoğunlukları t/m³: `bank` yerinde,
`loose` gevşek, `compacted` sıkışık; katsayılar onlardan çıkar, satıra ayrıca katsayı yazılmaz) ve `source` (katsayının
ya da yoğunluğun kaynağı, en çok 200 karakter) alanlarını ekler. Yazıcı 176'yı yalnız bunlardan biri olan bir satır
varken seçer; 175 ve öncesi `unknown_field` ile reddeder. Örnek `road-volume-states.kcad`; eski şemada
`broken/road-volume-states-in-schema-175.kcad`.

**Şema 175** (ADR 0955), Brükner'e `network` (taşıma ağı: `layers` yolların katmanları, `connect` bağlantı toleransı
m, isteğe bağlı `reach` aksa erişim uzaklığı m) ve alana `at` (yol dışındaki konumu: `x`, `y`) alanlarını ekler. Konumlu
alan ağ ister. Yazıcı 175'i yalnız ağı ya da konumlu alanı olan bir Brükner varken seçer; 174 ve öncesi `unknown_field`
ile reddeder. Örnek `road-haul-network.kcad`; eski şemada `broken/road-haul-network-in-schema-174.kcad`.

**Şema 174** (ADR 0954), Brükner'e `approved` (onaylı taşıma planı: `number` 1'den, `at` günü, `note`; dayandığı
`revision` Brükner ve `volumeRevision` kübaj sürümü, `volumeApproval` kübaj onayının numarası, `cost` hedefi maliyet
mi; o günkü `moment` m³·m, `moved` m³, `total` tutar ve `sites` alanların `name`, `capacity`, `used` değerleri) ve
`history` (biten onaylar, eskiden yeniye, her biri `ended` ile) alanlarını ekler. Yazıcı 174'ü yalnız onaylı planı ya
da onay geçmişi olan bir Brükner varken seçer; 173 ve öncesi `unknown_field` ile reddeder. Örnek
`road-haul-approval.kcad`; eski şemada `broken/road-haul-approval-in-schema-173.kcad`.

**Şema 173** (ADR 0950), kübajın onayına `number` (onayın sırası, 1'den) ve `ended` (bitişi: `at` günü, `revoked`
kaldırıldı mı, yoksa yeni onay mı yerine geçti, `note` neden) alanlarını, kübaja `history` (biten onaylar, eskiden yeniye,
her biri onaylandığı hâliyle ve bitişiyle) alanını ekler. Yazıcı 173'ü yalnız numaralı ya da biten onayı ya da onay
geçmişi olan bir kübaj varken seçer; 172 ve öncesi `unknown_field` ile reddeder. Örnek `road-volume-history.kcad`; eski
şemada `broken/road-volume-history-in-schema-172.kcad`.

**Şema 172** (ADR 0946), boykesite `crossings` alanını ekler: yolun kesiştiği yapılar (`name`, `station`, `side`
`above` ya da `below`, `elevation` alt ya da üst yüzü, `clearance` açıklık ya da örtü). Yazıcı 172'yi yalnız kesişmesi
olan bir boykesit varken seçer; 171 ve öncesi `unknown_field` ile reddeder. Örnek `road-profile-crossings.kcad`; eski
şemada `broken/road-profile-crossings-in-schema-171.kcad`.

**Şema 166** (ADR 0975 §2), yol ayarlarına iki alan ekler:

- tip kesitin `pavement`'ı: `layers[]` (`name`, `thickness` (0, 2] m, isteğe bağlı `material`; 1 ile 12 arası, toplam
  en çok 5 m) ve `edge` (`{kind: vertical}` ya da `{kind: slope, h}`, 0 < h ≤ 100);
- kübaj hesabının `rule`'u (`roadGround`, `formationGround`, `roadTopsoil`, `formationTopsoil`).

Yazıcı yalnız bunlardan biri varken 166'yı seçer. 162 ile 165 arasındaki şemalarda ikisi de `unknown_field` ile reddedilir. Yol ayarları tek
JSON parçasıdır ve tipleri bilmediği alanı reddeder; şema numarası olmasaydı eski program dosyaya “bozuk” derdi (örnek
proje ilk açıldığında böyle oldu). Örnek `road-pavement.kcad`; eski şemada `broken/road-pavement-in-schema-165.kcad` ve
`broken/road-volume-rule-in-schema-165.kcad`.

**Şema 163** (ADR 0914), yazının `layout.engine` alanını ekler: tek değer `unicode-v1`, sabitlenmiş font byte'ları ve ortak Unicode glyph yerleşimi. Alanın yokluğu önceki yerleşimdir; eski belgeler açılışta yükseltilmez. Motor tek başına boş olmayan bir düzen sayılır. Kök nesne veya blok tanımındaki herhangi bir yazı bu alanı taşıyorsa yazıcı 163'ü seçer. Eski şemada alan `unknown_field`, bilinmeyen motor `bad_value` ile reddedilir. Örnek `text-engine.kcad`; `broken/text-engine-in-schema-162.kcad` ve `broken/text-engine-unknown.kcad`. Bu dosya sözleşmesi hazırlığı yeni motoru sahnede kendiliğinden etkinleştirmez.

**Şema 162** (plan/road.md Y1.1), CAD projesinin işine (`cadWork`) `road` değerini ekler: KentOS Yol'un yol projesi. Yazıcı yalnız yol projesinde 162'yi seçer; 161 ve öncesi `road`u `bad_value` ile reddeder. Örnek `road-work.kcad`, eski şemada `broken/road-work-in-schema-161.kcad`. Aynı şema yol projesinin ayarlarını (`road`, plan/road.md Y2.2) da taşır: arazi yüzeylerinin tanımı, `surfaces[]` her biri `id`, `name`, `points` ve `breaklines` (`layers` katman ya da grup kimlikleri, `uids` nesne kimlikleri), `boundary`, `voids`, `tolerance` (m, (0, 1]), `maxEdge` (m), `built` (yüzeyin en son kurulup kabul edildiği kaynakların SHA-256 özeti, 64 küçük onaltılık rakam); JSON'u olarak, `arch`'tan sonra `srid`'den önce. Üçgenler yazılmaz, açılışta kaynaklardan yeniden kurulur. Kimlikler ve (harf büyüklüğü dışında) adlar tektir, noktası ya da kırık hattı olmayan yüzey, boş liste ve sınırla aynı boşluk `bad_value`; yol ayarları yalnız `cadWork: road` projesinde olur, başka projede `bad_value` (`broken/road-settings-of-a-map-project.kcad`). Aynı şemada yatay akslar (`alignments[]`, ADR 0901): `id`, `name`, `revision`, ya PI'lar (`pis[]`: `id`, `x`, `y`, `radius`, `spiralIn`, `spiralOut`) ya paralel aksın kaynağı (`offsetOf`: `alignment`, `offset`), km (`stationing`: `start`, `equations[]` `back`, `ahead`, `increasing`). Aynı şemada düşey güzergâhlar (`profiles[]`, ADR 0902): `id`, `name`, `alignment` (PI'larıyla kurulan bir aksın kimliği; paralel aks `bad_value`, `broken/road-profile-on-parallel-axis.kcad`), `alignmentRevision` (kurulduğu ya da yeniden bağlandığı aks revizyonu), `revision`, `pvis[]` (`id`, `station`: aksın kendi km'si, `elevation`, tek kurp: `length` simetrik parabol, `lengthIn` ile `lengthOut` birlikte asimetrik parabol ya da `radius` çember), `surface` (yüzeyin kimliği). Aynı şemada tip kesitler (`templates[]`, ADR 0903): `id`, `name`, `revision`, `left` ve isteğe bağlı `right` (yoksa solun aynısı); bir yan `components[]` (`kind`: `lane` ya da `shoulder`, `width` m, `slope` yüzde), `cut` ve `fill` (bir düşeye yatay), isteğe bağlı `ditch` (`fore`, `depth`, `bottom`). Kesit hattı takımları (`sections[]`): `id`, `name`, `alignment` (PI'larıyla kurulan aks; paralel aks `bad_value`, `broken/road-section-on-parallel-axis.kcad`), `alignmentRevision`, `revision`, isteğe bağlı `profile` (aynı aksta), `template` (projede; yoksa `bad_value`, `broken/road-section-unknown-template.kcad`), `surface`, `left` ve `right` (şerit genişliği, (0, 1000] m), `stations` (`method`: `range` ile `from`, `to`, `every`, `geometry`; `stations` ile `stations[]`; `lines` ile `uids[]`). Kesit takımının isteğe bağlı `superelevation`'ı aynı akstaki dever çizelgesinin kimliğidir. Dever çizelgeleri (`superelevations[]`, ADR 0904): `id`, `name`, `alignment` (PI'larıyla kurulan aks; paralel aks `bad_value`, `broken/road-superelevation-on-parallel-axis.kcad`), `alignmentRevision`, `revision`, `normalLeft` ve `normalRight` (yüzde, dışa düşen eksi, en çok 100), `method` (`curves` ile `curves[]`: `pi`, `rate`, `runoff`, `onTangent`, `widening`; `stations` ile `rows[]`: `station`, `left`, `right`). Koridorlar (`corridors[]`, ADR 0905): `id`, `name`, `alignment` (PI'larıyla kurulan aks; paralel aks `bad_value`, `broken/road-corridor-on-parallel-axis.kcad`), `alignmentRevision`, `revision`, `profile` (aynı aksta), `surface`, isteğe bağlı `superelevation` (aynı aksta), `left` ve `right` (arama genişliği, (0, 1000] m), `tangent` ve `curve` (aralık, (0, 1000] m), isteğe bağlı `sag` ((0, 10] m), `profilePoints`, `critical`, `stations[]`, `regions[]` (`from`, `to`, `template`; 1 ile 256 arası). Koridorun sonucu da yazılmaz. Kübaj hesapları (`volumes[]`, ADR 0906): `id`, `name`, `corridor` (projedeki koridor; yoksa `bad_value`, `broken/road-volume-unknown-corridor.kcad`), `revision`, `method` (`endArea`, `prismoidal`, `surfaces`), isteğe bağlı `factors[]` (`from`, `to` aksın istasyonu; isteğe bağlı `cut` kabarma ve `fill` sıkışma çarpanı, (0, 10]; artan, binmeyen, en çok 1000), isteğe bağlı `strip[]` (`from`, `to`, `depth` bitkisel toprak kalınlığı (0, 5] m; artan, binmeyen) ve `bench` (`slope` yüzde (0, 1000], `height` (0, 10] m); sıyırma ve diş kazısı yalnız `endArea` ve `prismoidal`'da; isteğe bağlı `approved` (onaylı hâli: `revision`, `at` YYYY-AA-GG, `note` en çok 500 karakter, `cut`, `fill`, `factoredCut`, `factoredFill`, isteğe bağlı `strip` ve `bench`, `rows[]` her biri [baş, son, kazı, dolgu], en çok 20 000; bozuk gün `bad_value`, `broken/road-volume-bad-approval-day.kcad`); 1 ile 256 arası. Hacimler yazılmaz, her okumada hesaplanır. Brüknerler (`hauls[]`, ADR 0907): `id`, `name`, `volume` (projedeki kübaj; yoksa `bad_value`, `broken/road-haul-unknown-volume.kcad`), `revision`, isteğe bağlı `balance` (denge çizgisi, m³), `free` (serbest taşıma, (0, 100 000] m), `sites[]` (`name`, `kind` `borrow` ya da `waste`, `station`, `volume` > 0; en çok 64), isteğe bağlı `cost` (`currency` en çok 12 karakter; isteğe bağlı `overhaul` para/(m³·km), `waste` ve `borrow` para/m³, 0 ya da büyük; `payload` (0, 1000] m³); 1 ile 256 arası. Okuması yazılmaz. Pafta takımları (`sheetSets[]`, ADR 0908 §10): `id`, `name`, `alignment` (PI'larıyla kurulan aks; paralel aks `bad_value`, `broken/road-sheet-set-on-parallel-axis.kcad`), `alignmentRevision`, isteğe bağlı `profile` (aynı aksta) ve `profileRevision`, enkesit paftalarında `sections` (aynı akstaki kesit takımı) ve `sectionsRevision` (takımın kurulduğu kaynak revizyonları), `from`, `to` (aksın istasyonu, başı sonundan sonra değil), `scale` (1:N, 1 ile 1 000 000), isteğe bağlı `overlap` (m, 0 ya da büyük), `sheets[]` (`sheet` pafta kitabındaki kimlik, `from`, `to`, isteğe bağlı `view` boykesit görünümünün çerçevesi [[x, y], [x, y]]; 1 ile 500 arası); 1 ile 256 arası. Kesitlerin kendisi yazılmaz, açılışta yeniden çıkar. Otokorkuluklar (`guardrails[]`, ADR 0909 §1): `id`, `name`, `corridor` (projedeki koridor; yoksa `bad_value`, `broken/road-guardrail-unknown-corridor.kcad`), `corridorRevision`, `revision`, `rule` (`source` standardın ve tablosunun adı, en çok 200 karakter; `warrants[]` her biri `height` [0, 1000] m ve isteğe bağlı `slope` (0, 1000], 1 ile 32 arası; `approach`, `leaving`, `gap` [0, 10 000] m), `step` (0, 1000] m, isteğe bağlı `offset` (en çok 100 m); 1 ile 256 arası. Korkuluklar yazılmaz, her okumada koridordan hesaplanır. Menfezler (`culverts[]`, ADR 0909 §2): `id`, `name`, `corridor` (projedeki koridor), `corridorRevision`, `revision`, `station`, isteğe bağlı `skew` (derece, ±90'dan küçük; değilse `bad_value`, `broken/road-culvert-right-angle.kcad`), `shape` (`kind` `pipe` ile `diameter`, `thickness`, `count`, isteğe bağlı `spacing`; `box` ile `width`, `height`, `thickness`, `slab`, `cells`; ölçüler (0, 100] m, sayılar 1 ile 20 arası), `invert`, `slope` (yüzde, [0, 100]), `flow` (`right`, `left`), isteğe bağlı `extend` ve `cover` ([0, 100] m), `material`, `roughness` ((0, 1]); 1 ile 1000 arası. Gövdenin boyu, uçları ve örtüsü yazılmaz, her okumada hesaplanır. İstinat duvarları (`walls[]`, ADR 0909 §3): `id`, `name`, `corridor` (projedeki koridor), `corridorRevision`, `revision`, `side` (`left`, `right`), `from` ve `to` (aksın istasyonları, baş sondan önce), `step` ((0, 1000] m, en çok 5000 km), `shape` (`top`, `footing`, `base` (0, 100] m; isteğe bağlı `batter` [0, 10] m/m, `toe`, `cover`, `above` [0, 100] m; `toe` ile `top` temele sığar, değilse `bad_value`, `broken/road-wall-toe-past-footing.kcad`), isteğe bağlı `highest` ((0, 100] m) ve `material`; 1 ile 1000 arası. Satırları ve metrajı yazılmaz, her okumada hesaplanır. Poz defteri (`pay`, ADR 0909 §4): `source` (en çok 200 karakter) ve `version` (en çok 64), `revision`, isteğe bağlı `currency` (en çok 12), `items[]` (`code` tek, en çok 64; `name`; `unit` en çok 16; isteğe bağlı `price` [0, 10¹²]; 1 ile 2000 arası), isteğe bağlı `rules[]` (`measure`: `guardrailLength`, `culvertLength`, `culvertPipes`, `culvertConcrete`, `wallLength`, `wallFace`, `wallConcrete`, `volumeCut`, `volumeFill`, `volumeFactoredCut`, `volumeFactoredFill`; `item` defterdeki poz, değilse `bad_value`, `broken/road-pay-rule-unknown-item.kcad`; `factor` (0, 10⁶]; isteğe bağlı `material` yalnız menfez ve duvar ölçülerinde; en çok 2000). Metraj yazılmaz. Kavşaklar (`junctions[]`, ADR 0910 §2): `id`, `name`, `revision`, `kind` (`atGrade`, `separated`), `legs[]` (tam iki: `alignment` PI'larıyla kurulan ayrı akslar, paralel aks `bad_value`, `broken/road-junction-on-parallel-axis.kcad`; `alignmentRevision`; `left`, `right` (0, 100] m), isteğe bağlı `at` (kesişimin sırası, en çok 64), hemzeminde `radius` ve isteğe bağlı `radii` (dört, (0, 1000] m), katlıda ikisi de yok; 1 ile 1000 arası. Kesişim ve yaylar yazılmaz. Yol çizimlerinin kaydı (`drawings[]`, ADR 0911 §1) ve `autoRebuild` de bu şemadadır. Platformlar (`platforms[]`, ADR 0927): `id`, `name`, `revision`, `corners` (3 ile 1000 arası [x, y]), `base` ([x, y, z]), `grade` (yüzde, en çok 100), `direction` (derece, ±360), `cut` ve `fill` (yatay/düşey, (0, 100]), `step` ((0, 1000] m), `fan` ((0, 90] derece), `reach` ((0, 10 000] m), `surface` (projedeki arazi yüzeyi; yoksa `bad_value`, `broken/road-platform-unknown-surface.kcad`); en çok 1000. Şev çizgileri ve hacim yazılmaz. Yüzeyin isteğe bağlı `clouds[]`'ı (ADR 0928 §2) nokta bulutlarından alınmış zemin noktalarının kaydıdır: `layer` (noktaların katmanı, bir kez), `clouds` (1 ile 64 arası bulut kimliği), `classes` (LAS sınıfları, en az biri), `returns` (`all`, `first`, `last`, `single`), isteğe bağlı `area`, `cell`, `zTolerance`, `near` (m, sıfırdan büyük), `read` ve `kept` (kalan okunandan çok değil, değilse `bad_value`, `broken/road-surface-cloud-kept-past-read.kcad`), `coverage` (0–1), `density` (m² başına), isteğe bağlı `errorMax`, `errorRms` (m) ve `outside`; en çok 64. Noktaların kendisi katmandaki çok noktalı nesnelerdir.

Yazıcı, çizimin taşıdığını tutan **en eski** şemayı yazar: onaylı pafta şablonu kaydı olan proje 183, parçalı, çok satırlı hücreli ya da veri çıkarımı tablosu 182, ızgara yöntemli kübajı olan yol projesi 179, şev geçişli koridor bölgesi olan yol projesi 178, basamaklı yarma ya da dolgu şevli tip kesiti olan yol projesi 177, yoğunluklu ya da kaynaklı kübaj katsayısı olan yol projesi 176, taşıma ağı ya da konumlu alanı olan Brüknerı olan yol projesi 175, onaylı taşıma planı ya da onay geçmişi olan Brüknerı olan yol projesi 174, numaralı onayı ya da onay geçmişi olan kübajı olan yol projesi 173, kesişmeli boykesiti olan yol projesi 172, uygunsuz malzemeli ya da engelli Brüknerı olan yol projesi 171, düşey kiriş yüksekliği ya da örnekleme denetimi olan koridoru olan yol projesi 170, kurp düzeltmeli kübajı olan yol projesi 169, kırpan, arazi kırıklarından ya da kurp aralıklı kesit takımı olan yol projesi 168, kenar etrafında dönen deveri olan yol projesi 167, üstyapılı tip kesiti ya da kurallı kübajı olan yol projesi 166, standart belgesi taşıyan proje 165, gömülü SHX şekil kaynağı olan çizim 164, yol projesi 162, yaylı kenar kısıtı olan çizim 157, kolonu, merdiveni, rampası, döşemesi, mahal ayırıcısı ya da mutfak dizisi olan oda modülü olan proje 245, tek katlı oda modülü örneği olan proje 155, seçenek bileşimi ya da bileşimli görünüş tarifi olan proje 154, XOX sürmesi ya da paylı iki kanatlı sürmesi olan çizim 153, katlı oda modülü nesnesi olan proje 152, bölüm çizelgesi, bölüm sütunu ya da süzgeci olan çizelgesi olan çizim 151, üç ya da dört kanatlı sürmesi, ray sayısı ya da ray ve kanat düzeni sütunlu çizelgesi olan çizim 150, tasarım seçeneği kümesi ya da seçenekli görünüş tarifi olan proje 149, malzemesi ya da malzemeye bağlı bileşeni ya da döşemesi olan proje 148, pay kuralı, pay ağırlığı, katlı binası ya da kanadı ya da pay sütunlu çizelgesi olan çizim 147, görünüş şablonu ya da kalemli, siyah beyaz ya da şablona bağlı tarifi olan proje 146, bölümlü oda modülü örneği olan proje 145, döner, cebe giren ya da katlanır kapısı, raylı ya da bindirmeli kayar kapısı ya da açılış sütunlu çizelgesi olan çizim 144, ayrıntılı ya da kırpık görünüş tarifi olan proje 143, oda modülü olan proje 142, tarifli adlı görünümü olan proje 141, bina programı, bölümlü mahali ya da program alanlı çizelgesi olan çizim 140, kapı ve pencere tipi, tip izleyen ya da yapılı açıklığı ya da genişlik sütunlu çizelgesi olan çizim 139, dönen bileşenli ya da düğüm kararlı duvarı, dönen bileşenli duvar stili ya da bağlı döşemesi olan çizim 138, duvar çizgisine ya da pervaza bağlı kısıtı olan çizim 137, dizini olan katmanı olan çizim 136, işi olan CAD projesi 135, bağlı tablonun kısıtını tutan bağı ya da listesi bir kısıttan gelen alanı olan çizim 134, bağlı tablonun sütununu tutan alanı olan çizim 133, veri profili ya da eşlemesi taşıyan proje 132, katlı donatısı, süpürgelik kaplaması ya da donatı, kaplama, tür süzgeçli ya da ara toplamlı çizelgesi olan çizim 131, mimari denetim istisnası olan proje 130, pafta ölçekli, yazısı kaydırılan ya da yazı yeri kayıtlı ölçü dizisi olan çizim 129, cephe ya da mahal ölçü dizisi olan çizim 128, mutfak dizisi olan çizim 127, kesik aksı, hizalı ya da L kolonu olan çizim 126, kata bağlı ya da merkez direkli merdiveni olan çizim 125, kata bağlı rampası olan çizim 124, döşemesi olan çizim 123, sütunlu blok çizelgesi olan çizim 122, kata bağlı kotu olan çizim 121, açılacağı katı ya da kat görünümünü söyleyen proje 120, nişi, bacası, derinlikli ya da sığmayan açıklığı ya da nişleri anan çizelgesi olan çizim 119, kesen çizgiye bağlı ölçüsü olan çizim 118, hedeflerinin sistemi tanımla verilmiş oturtma kaydı olan çizim 100, özetli topoloji istisnası olan proje 99, kaynak sistemi kaydı olan katmanı ya da harita sistemi olan proje 98, olay bağı olan proje 97, günlü ya da saatli kapanması olan proje 96, araç profilli ya da tarihli kapanmalı ağı olan proje 95, cihazının yapılandırması ya da güncel tutan alt ağı olan ağı olan proje 94, terminalli ya da alt ağlı ağı olan proje 93, bağlı katman tabanının alan kaydı olan proje 92, bağlı katman tabanı olan proje 91, kayıt zamanı tutan katmanı olan çizim 90, birleşik görünümü olan proje 89, oturtma kaydı olan rasteri olan çizim 88, dönüşlü, seviyeli ya da zaman profilli ağı olan proje 87, kotlarının ne olduğunu ya da koordinat epokunu anan proje 86, kırpılmış yerleştirmesi ya da PDF altlığı olan çizim 85, dış başvuru arama yolu olan proje 84, dış başvurusu olan çizim 83, bağlı katmanı olan çizim 74, kısıtı ya da parametresi olan çizim 73, formu ya da kimlikli alanı olan çizim 72, projenin tarama deseni, başlangıçlı ya da ölçekli taraması olan çizim 71, düzenli ya da kesirli yazısı olan çizim 65, ölçekli açıklaması olan çizim 64, stilden ayrılan alanı olan çizim 63, çizgi tipi, çizgi tipi ölçeği ya da desen anan katmanı, durumu ya da nesnesi olan çizim 56, dondurulmuş düğümü ya da dondurmayı saklayan katman durumu olan çizim 55, maskeli alanı olan çizim 54, ilişkili dizisi olan çizim 53, adlı görünümü olan proje 52, bir ölçüsünün başvurusu eğri üzerinde ya da blok içinde olan çizim 51, inç ya da ayak birimli ya da uzunluk biçimli çizim 50, geçerli UCS'i dünya olmayan ya da adlı UCS'i olan çizim 49, bir nesnesinin kendi görünüşü (çizgi tipi, ölçeği, saydamlık, çizim sırası, katmana göre parçalar) ya da yazdırılmayan katmanı olan çizim 48, NURBS eğrisi olan çizim 47, kapalı ya da genişlikli çoklu çizgisi olan çizim 46, istek yürütmüş çizim 45, pafta kitabı olan proje 44, başvurulu ölçüsü olan çizim 43, adres verisi olan proje 42, katman çizimi olan çizim 41, eki, eylemi ya da bilgi kartı olan çizim 40, köşe ölçüsü olan çizim 39, veri setli ya da ağ çizgili rasteri olan çizim 38, değişkeni olan proje 37, etiket motorunun bir alanı (etiket stilinin motor anahtarı, katmanın etiketlemesi ya da bir nesnenin etiket iğnesi) olan çizim 36, süzgeçli katmanı olan çizim 35, zaman ayarı, senaryosu ya da senaryo katmanı olan çizim 34, ağı olan proje 33, servis katmanı, servisten alınan katmanı ya da bağlantısı olan çizim 32, nokta bulutu ya da adresten okunan rasteri olan çizim 31, yazı yüksekliği, ölçü çizgisi, kılavuz ok boyu ya da yeni kılavuz oku olan çizim 30, rasteri olan çizim 29, ölçme ayarlarında önsel doğruluk olan çizim 28, topoloji ayarı olan çizim 27, alanı olan katmanı olan çizim 26, eğri boyunca yazısı olan çizim 25, resmi olan çizim 24, deseni çizgi aileli ya da degrade olan ya da nesnelere bağlı taraması olan çizim 23, tablosu olan çizim 22, projede yazı ya da ölçü stili olan ya da bir yazısının yüzü ya da bir ölçüsünün görünüşü olan çizim 21, kutusu, satır aralığı ya da biçim dilimi olan yazısı olan çizim 20, katman durumu olan çizim 19, bir nesnenin etiketini yazan yazısı olan çizim 18, çok parçalı çoklu çizgisi ya da çok noktalı nesnesi olan çizim 17, ölçme ayarlarında zemin (ortalama yükseklik ya da projeksiyona indirme) olan çizim 16, poligon toleransı olan çizim 15, ölçme ayarı olan çizim 14, projenin kendi sistemi, ikinci sistemin tanımı ya da datum seçimi olan çizim 13, ikinci koordinat sistemi olan çizim 12, olmayıp çizim birimi adlandıran 11, kendi keneti olan bir katmanı olan 10, olmayıp yeni ölçüsü olan 9, olmayıp kılavuz olan 8, olmayıp yazı eki olan 7, olmayıp blok tanımı olan 6, bloksuz olup çok parçalı alanı olan 5, parçalı alanı olmayıp kotu olan 4, kotu olmayıp nesne kalınlığı olan 3, hiçbiri olmayan 2. Okunan çizimin bellekteki biçimi (`DocumentSnapshotV2`) her şemada aynıdır; şema dosyanın neyi taşıdığını söyler.

### 6.2 Belge

Tablolar anahtarları **dosyadaki sırasıyla** verir (§5.2). “Zorunlu” sütunu boşsa alan isteğe bağlıdır ve yoksa hiç yazılmaz.

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `name` | metin | evet | projenin adı |
| `arrays` | dizi: ilişkili dizi (§6.14) | | yalnız şema 53: ilişkili diziler, yapıldıkları sırayla; boş dizi yazılmaz (`bad_value`) |
| `blocks` | dizi: blok tanımı (§6.9) | | yalnız şema 6: blok tanımları, sırasıyla; boş dizi yazılmaz (`bad_value`) |
| `layers` | dizi: katman (§6.5) | evet | katman ağacının üst düzeyi, sırasıyla |
| `origin` | nokta | evet | yerel orijin: verinin yakınında bir çapa (GPU ona göre çalışır) |
| `sheets` | harita (§6.12) | | yalnız şema 44: projenin pafta kitabı ve resimlerinin baytları |
| `styles` | harita (§6.7) | evet | projenin kendi stil kitaplığı |
| `entities` | dizi: nesne (§6.6) | evet | nesneler, **belge sırasıyla** (çizim sırası) |
| `homeView` | sınırlar | | başlangıç görünümü; yoksa bütün nesneler |
| `requests` | dizi: istek (§6.13) | | yalnız şema 45: çizimin yürüttüğü istekler, sırasıyla; boş dizi yazılmaz (`bad_value`) |
| `settings` | harita (§6.4) | evet | proje ayarları |
| `projectId` | kimlik | | projenin kalıcı kimliği (§6.8) |
| `activeLayer` | metin | evet | etkin katmanın kimliği |
| `constraints` | harita (§6.15) | | yalnız şema 73: kısıtlar ve parametreler; boş küme yazılmaz (`bad_value`) |
| `migratedFrom` | harita (§6.8) | | v1 dosyasından göçün kaynağı |
| `dimensionSets` | dizi: JSON haritası | | yalnız şema 113: mimari ölçü tarifleri, yerleştirmeleri ve kalıcı üye kimlikleri; boş liste yazılmaz; tarifin `edge`'i şema 114, `span`'ı şema 128, `scales`'ı, `tight`'ı ve üyelerin `shift`'i şema 129 |
| `casework` | dizi: JSON haritası | | yalnız şema 127: mutfak dizilerinin tarifleri, duvar bağları ve kalıcı nesne kimlikleri; boş liste yazılmaz |

Bilinmeyen bir anahtar `unknown_field`, eksik zorunlu anahtar `missing_field`'dır. Bu kural şemanın **bütün** haritaları için geçerlidir (opak kısımlar hariç, §6.7).

### 6.3 Ortak biçimler

| Ad | CBOR | Kural |
|---|---|---|
| nokta | dizi: 2 float | `[x, y]`: `x` doğu (Y, sağa), `y` kuzey (X, yukarı), dünya birimiyle (metre); 2'den farklı öğe `bad_value` |
| nokta listesi | dizi: nokta | |
| sınırlar | dizi: 4 float | `[minX, minY, maxX, maxY]` |
| kimlik | bayt dizgisi: 16 | RFC 9562 UUID'nin 16 baytı, ağ sırasıyla; boş (nil, 16 sıfır) olamaz; boy yanlışsa `bad_value` |
| özet | bayt dizgisi: 32 | SHA-256 |
| float | `FB` binary64 | sonlu (§5.3) |
| kot listesi | dizi: float ya da `null` | yalnız şema 4 ve 5 (§6.6): köşe başına bir öğe, sonlu float (metre) ya da kotsuz köşe için `null`; başka türde öğe `wrong_type` |
| tam sayı (u32, u16) | ana tür 0 | aralık dışı `bad_value` |
| numaralı metin | metin | tabloda verilen değerlerden biri; değilse `bad_value` |

Yanlış CBOR türü (float yerine tam sayı, nokta yerine harita) `wrong_type`'tır.

### 6.4 Proje ayarları

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `srid` | u32 | evet | EPSG kodu; 0 yerel sistemdir (koordinat sistemi yok, ADR 0165 §2). Koordinat sistemi tahmin edilmez; SRID yalnız etikettir, dönüşüm değildir |
| `survey` | harita (§6.4.2) | | şema 14'te: projenin ölçme ayarları (ADR 0169 §3) |
| `areaUnit` | numaralı metin | evet | `m2`, `donum`, `ha` |
| `networks` | dizi (§6.4.8) | | şema 33'te: projenin ağları, tanımlandıkları sırayla (ADR 0209 §2); boş dizi yazılmaz |
| `topology` | harita (§6.4.5) | | şema 27'de: projenin topoloji kuralları, toleransı ve istisnaları (ADR 0202 §7) |
| `annotation` | harita (§6.4.6) | | şema 30'da: projenin yazı yükseklikleri, kâğıtta mm (ADR 0205 §1) |
| `connections` | dizi (§6.4.7) | | şema 32'de: projenin harita servislerine bağlantıları, sırları olmadan (ADR 0208 §2); boş dizi yazılmaz |
| `angleUnit` | numaralı metin | evet | `grad`, `deg` |
| `customCrs` | harita (§6.4.1) | | şema 13'te: projenin kendi sistemi bir tanımsa o (ADR 0168 §1); o zaman `srid` 0'dır, değilse `bad_value` (`broken/custom-crs-with-srid.kcad`). Böyle projenin ikinci sistemi olabilir (`secondSrid`), çizim birimi metredir |
| `lineTypes` | dizi | | şema 56'da: projenin desenli çizgi tipleri, penceredeki sırasıyla (ADR 0313 §1). Her öğe `LineTypeDef`'in kanonik haritasıdır: `name` (boş olamaz, büyük küçük harf ve kenar boşlukları gözetmeden eşsiz: `broken/line-types-same-name.kcad`), isteğe bağlı `description` ve `source`, `unit` (`paper` yazılmaz, `drawing`), `elements` (1–12 öğe; her biri `length` float ve karmaşık öğede `text` {`text`, `style`, yer} ya da `shape` {`name`, `file`, yer}; yer `scale` (1 yazılmaz), `rotation`, `absolute`, `upright`, `x`, `y`, sıfır ve `false` yazılmaz). Boş dizi yazılmaz (`broken/line-types-empty.kcad`) |
| `plotScale` | float | evet | çizim ölçeği paydası (1:1000 → `1000.0`) |
| `variables` | dizi (§6.4.9) | | şema 37'de: projenin `@` değişkenleri, penceredeki sırasıyla (ADR 0214 §2.3); boş dizi yazılmaz |
| `workspace` | numaralı metin | | projenin türü: `cad`, `gis`, `plan3d`, `disaster`; eski dosyaların `hybrid`'i (kalkan Hibrit modu) okunur ve olduğu gibi yazılır, alanın yokluğu gibi türü sorulmamış proje demektir (ADR 0165 §1) |
| `cadWork` | numaralı metin | | şema 135'te: CAD projesinin işi, `architecture`, `map`, `detail`; yalnız `workspace` `cad` iken (ADR 0801) |
| `drawingFont` | numaralı metin | | `barlow`, `arimo`, `overpass`, `quicksand`, `architects-daughter`, `courier-prime`, `plex-mono` |
| `secondSrid` | u32 | | şema 12'de: projenin ikinci koordinat sisteminin EPSG kodu; koordinatları projeninkilerin yanında gösterilir, çizim dönüştürülmez (ADR 0167 §1). 0 olamaz, `srid` ile aynı olamaz, koordinat sistemi olmayan projede (`srid` 0, `customCrs` yok) bulunmaz; değilse `bad_value` (`broken/second-srid-zero.kcad`, `broken/second-srid-same.kcad`, `broken/second-srid-local.kcad`). Okuyucu sistemi tanımasa da alanı korur; değerleri gösterilmez |
| `drawingUnit` | numaralı metin | | şema 11'de: yerel projenin çizim birimi, `mm`, `cm`, `m` (yokluğu metre); şema 50'de `in` ve `ft` de (ADR 0262). Uzunluklar ve koordinatlar bu birimle yazılır ve gösterilir; geometri metrede saklanır. Koordinat sistemi olan projede birim sistemindir (ADR 0165 §2) |
| `layerStates` | dizi (§6.4.3) | | şema 19'da: projenin adlı katman durumları, menüdeki sırasıyla (ADR 0177 §4) |
| `textStyles` | dizi (§6.4.4) | | şema 21'de: projenin adlı yazı stilleri, penceredeki sırasıyla (ADR 0183 §1, §2) |
| `dimensionStyles` | dizi (§6.4.4) | | şema 21'de: projenin adlı ölçü stilleri, penceredeki sırasıyla (ADR 0183 §1, §3) |
| `areaDecimals` | u32 | evet | alan gösterim basamağı |
| `lineTypeScale` | float | | şema 56'da: projenin çizgi tipi ölçeği (LTSCALE), 0'dan büyük, en çok 1000; 1 yazılmaz (`broken/line-type-scale-one.kcad`), yoksa 1 (ADR 0313 §4) |
| `lengthDecimals` | u32 | evet | uzunluk gösterim basamağı |
| `addressLocators` | dizi (§6.4.10) | | şema 42'de: projenin adres verileri, tanımlandıkları sırayla (ADR 0229 §2); boş dizi yazılmaz |
| `lengthStyle` | numaralı metin | | şema 50'de: `architectural`, `engineering`, `fractional`; yalnız `drawingUnit` `in` ya da `ft` iken (ADR 0262 §2) |
| `xrefPaths` | metin dizisi | | şema 84'te: dış başvuruların kaynaklarının arandığı klasörler, sırasıyla; mutlak ya da projenin dosyasının klasöründen göreli (ADR 0349 §1) |
| `profileFiles` | dizi | | şema 132'de: projenin kendi dosyasında taşıdığı veri profilleri ve eşlemeleri, adların sırasıyla (aynı adda önce profil): `kind`, `name`, `text`; boş liste yazılmaz (ADR 0735) |
| `heights` | harita | | şema 85'te: kotların ne olduğu: `kind` (`ellipsoidal`, `orthometric`), ortometrikte `verticalSrid` ve `geoid` (`name`, `sha256`) (ADR 0519 §1) |
| `coordinateEpoch` | f64 | | şema 85'te: koordinat epoku, 1900–2100 arasında ondalık yıl; yalnız sistemli projede (ADR 0519 §1) |
| `ucs` | harita (§6.4.11) | | şema 49'da: geçerli kullanıcı koordinat sistemi (ADR 0261 §1); yoksa dünya, dünya yazılmaz |
| `namedUcs` | dizi (§6.4.11) | | şema 49'da: adlı UCS'ler, kaydedildikleri sırayla; boş dizi yazılmaz |
| `namedViews` | dizi (§6.4.12) | | şema 52'de: adlı görünümler, kaydedildikleri sırayla; boş dizi yazılmaz |
| `forms` | dizi (§6.4.13) | | şema 72'de: projenin formları, oluşturuldukları sırayla (ADR 0401 §3); boş dizi yazılmaz (`broken/forms-empty.kcad`) |
| `domains` | dizi | | şema 72'de: projenin değer listeleri, sözleşmenin `FieldDomain`'inin JSON'u (ADR 0430); boş dizi yazılmaz (`broken/domains-empty.kcad`); tek başına şema 72'dir (`domains-alone.kcad`) |
| `relations` | dizi (aşağıda, İlişki) | | şema 72'de: projenin ilişkileri (ADR 0405); boş dizi yazılmaz; tek başına şema 72'dir (`relations-alone.kcad`) |
| `sources` | dizi | | şema 74'te: bağlı katmanlar, her biri sözleşmenin `SourceLink`'i (ADR 0503); boş dizi yazılmaz (`broken/sources-empty.kcad`) |
| `datumTransforms` | dizi (§6.4.1) | | şema 13'te: projenin datum seçimleri, kayıttaki her datum çifti için en çok biri (ADR 0168 §3); değilse `bad_value` (`broken/datum-transform-twice.kcad`) |
| `secondCustomCrs` | harita (§6.4.1) | | şema 13'te: ikinci sistem bir tanımsa o (ADR 0168 §1); `secondSrid` ile birlikte bulunmaz, projenin bir sistemi olmalıdır (`srid` ya da `customCrs`); değilse `bad_value` (`broken/second-custom-with-second-srid.kcad`, `broken/second-custom-without-system.kcad`) |

#### 6.4.1 Koordinat sistemi tanımları ve datum seçimleri

Şema 13'te (ADR 0168). Bir **tanım** haritadır: `name` (boş olmayan metin) ve `system` (harita). Sistemin anahtarları, `kind`'ına göre:

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `kind` | numaralı metin | evet | `tm`, `geographic`, `local` |
| `datum` | numaralı metin | | `tm` ve `geographic`'te: kayıttaki datum, `TUREF`, `ED50`, `WGS84`; |
| `customDatum` | harita | | ya da projenin datumu (aşağıda); ikisinden tam biri |
| `scaleFactor` | float | `tm` | 0'dan büyük |
| `falseEasting`, `falseNorthing` | float | `tm` | m |
| `centralMeridian` | float | `tm` | derece, −180 ile 180 arası |
| `latitudeOfOrigin` | float | | `tm`'de derece, −90 ile 90 arası; yokluğu 0 |
| `base` | harita | `local` | `srid` (u32, kayıttaki projeksiyonlu bir sistem, 0 olamaz) ya da `definition` (yalnız `tm` olan bir tanım); tam biri |
| `plane` | harita | `local` | `kind` `similarity` (`east`, `north`, `rotation` derece, saat yönünün tersine, `scale` 0'dan büyük) ya da `affine` (`a` … `f`, `a·e − b·d` 0 olamaz): bu sistemden tabana, taban x = a·x + b·y + c, taban y = d·x + e·y + f |

Bir sistemde türünün olmayan anahtar `unknown_field`'dır (`broken/custom-crs-field-of-other-kind.kcad`).

**Projenin datumu** haritadır: `name` (metin), `toWgs84` (isteğe bağlı yedi parametre; yoksa datum kendi içinde kalır) ve `ellipsoid` (`name`, `semiMajor` 0'dan büyük, `inverseFlattening` 1'den büyük). **Yedi parametre** (`toWgs84`, `helmert`) haritadır: `scale` (float, ppm), isteğe bağlı `accuracy` (float, m, 0 ya da büyük), `rotation` (3 float, ″), `convention` (`positionVector`, `coordinateFrame`), `translation` (3 float, m).

Bir **datum seçimi** haritadır: `to` ve `from` (kayıttaki iki ayrı datum), `name` (metin) ve ya `helmert` (yedi parametre) ya `grid` (harita: `id` küçük harfli 64 onaltılık rakamla dosyanın SHA-256'sı, `file` metin, `size` u64 0'dan büyük, isteğe bağlı `accuracy`); tam biri. Izgaranın kendisi dosyada değildir, cihazın kitaplığındadır (ADR 0168 §4).

Bütün sayılar sonludur. Bu kurallardan biri tutmazsa `bad_value` (`broken/custom-crs-two-datums.kcad`, `custom-crs-flat-ellipsoid.kcad`, `custom-crs-folded-plane.kcad`, `custom-crs-local-base.kcad`, `custom-crs-rotation-two.kcad`, `datum-transform-same.kcad`, `datum-transform-both.kcad`, `datum-transform-grid-id.kcad`). Örnek dosyalar `custom-crs.kcad` (yerel sistem, kayıttaki taban, iki datum seçimi), `custom-second-crs.kcad` (ikinci sistemin tanımı: afin, projenin datumlu TM tabanı) ve `custom-geographic.kcad` (WGS 84'e bağı olmayan datumla coğrafi sistem).


#### 6.4.2 Ölçme ayarları

Şema 14'te (ADR 0169 §3). Harita; anahtarların hepsi isteğe bağlıdır ama en az biri bulunur (boş harita `bad_value`, `broken/survey-empty.kcad`); `reduceToGrid` bool, ötekiler float'tır; başka anahtar `unknown_field`'dır (`broken/survey-unknown-key.kcad`):

| Anahtar | Değer |
|---|---|
| `index` | indeks hatası toleransı, radyan; 0'dan büyük |
| `faceHz` | iki durum yatay açı farkı toleransı, radyan; 0'dan büyük (`broken/survey-tolerance-zero.kcad`) |
| `faceSlope` | iki durum eğik uzunluk farkı toleransı, m; 0'dan büyük |
| `refraction` | trigonometrik kot farkının refraksiyon katsayısı k, −1 ile 1 arası (`broken/survey-refraction-range.kcad`); yokluğu 0.13 |
| `twoWay` | şema 15'te: poligon kenarının iki yönden yatay uzunluk farkı toleransı, m; 0'dan büyük (`broken/survey-two-way-zero.kcad`) |
| `traverseAngle` | şema 15'te: poligonun açı kapanması toleransı, radyan; 0'dan büyük |
| `traverseCoord` | şema 15'te: poligonun koordinat kapanması (fs) toleransı, m; 0'dan büyük |
| `groundHeight` | şema 16'da: projenin ortalama elipsoit yüksekliği, m; −500 ile 9000 arası (`broken/survey-ground-range.kcad`); Mesafe ölç ve Alan hesapla'nın zemin değerleri (ADR 0171 §2) |
| `reduceToGrid` | şema 16'da: bool; Hesap pencereleri ölçülen uzunlukları düzleme indirir, Aplikasyon düzlemdekini zemine çevirir (ADR 0171 §4); `true` yalnız `groundHeight` varken (`broken/survey-reduce-without-height.kcad`), bool değilse `wrong_type` (`broken/survey-reduce-not-bool.kcad`); uygulamalar `false`'u yazmaz, okuyucu yazılmış `false`'u da okur |
| `sigmaDirection` | şema 28'de: doğrultu ölçüsünün önsel standart sapması, radyan; 0'dan büyük (ADR 0203 §1) |
| `sigmaDistance` | şema 28'de: kenarın sabit payı, m; 0'dan büyük (`broken/survey-sigma-zero.kcad`) |
| `sigmaPpm` | şema 28'de: kenarın uzunlukla artan payı, milyonda; 0'dan küçük değil (`broken/survey-sigma-ppm-negative.kcad`) |
| `sigmaCentering` | şema 28'de: alet ve hedefin her birinin merkezlemesi, m; 0'dan küçük değil |
| `sigmaZenith` | şema 28'de: başucu açısının önsel standart sapması, radyan; 0'dan büyük |
| `sigmaLevelling` | şema 28'de: geometrik nivelmanın kilometre başına standart sapması, m; 0'dan büyük |

Yokluğu denetlenmeyen toleranstır: farklar gösterilir, karşılaştırılmaz. Uygulamalar varsayılan k'yı (0.13) yazmaz; okuyucu yazılmış 0.13'ü de okur.

#### 6.4.3 Katman durumları

Şema 19'da (ADR 0177 §4). Dizi; boş dizi yazılmaz (alan yazılmaz). Her öğe bir haritadır, anahtarları (kodlanmış sırasıyla) `id` < `name` < `nodes`:

| Anahtar | Tür | Değerler |
|---|---|---|
| `id` | metin | durumun kimliği; boş olamaz, projede bir kez (`broken/layer-states-empty-id.kcad`, `broken/layer-states-same-id.kcad`) |
| `name` | metin | menüdeki adı; uçlarındaki boşluklar dışında boş olamaz, öyle karşılaştırılınca projede bir kez (`broken/layer-states-empty-name.kcad`, `broken/layer-states-same-name.kcad`) |
| `nodes` | dizi | kaydedildiği andaki ağacın sırasıyla düğümler |

Düğüm bir haritadır, anahtarları `node` < `plot` < `style` < `frozen` < `locked` < `visible`:

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `node` | metin | evet | katmanın ya da grubun kimliği (§6.5); boş olamaz, bir durumda bir kez (`broken/layer-states-same-node.kcad`). Ağaçta olmayan düğüm (sonradan silinmiş) geçerlidir: uygulanınca atlanır |
| `style` | harita (§6.5'in katman stili) | | durum stille kaydedildiyse katmanın stili; grubun yoktur |
| `locked` | bool | | durum kilitlerle kaydedildiyse düğümün kendi kilidi |
| `frozen` | bool | | şema 55'te: düğümün kendi dondurulması; şema 55'ten beri her durum saklar, yoksa uygulama dondurmaya dokunmaz (ADR 0311 §3) |
| `plot` | bool | | şema 55'te: düğümün kendi yazdırılması; yoksa uygulama yazdırmaya dokunmaz |
| `visible` | bool | evet | düğümün kendi görünürlüğü (`broken/layer-states-without-visible.kcad`, bool değilse `wrong_type`: `broken/layer-states-visible-not-bool.kcad`) |

#### 6.4.4 Yazı ve ölçü stilleri

Şema 21'de (ADR 0183). İki dizi; boş dizi yazılmaz (alan yazılmaz). Her öğe bir haritadır; `false` bayrak ve olmayan değer yazılmaz. Liste bütün olarak denetlenir (`bad_value`): kimlik boş olamaz ve listede bir kez geçer (`broken/style-table-id-empty.kcad`); ad uçlarında boşluksuz, boş değil, en çok 64 harf, satır sonu ve denetim karakteri olmadan ve büyük küçük harf ayırmadan listede bir kezdir (`broken/style-table-name-padded.kcad`, `broken/style-table-name-twice.kcad`); “Standart” (stilsiz yazı ve ölçü) ayrılmıştır (`broken/style-table-standart.kcad`). Stilin kimliği nesnelerin `textStyle`'ı ve `dimStyle`'ıdır; adı değişebilir.

**Yazı stili**, anahtarları kodlanmış sırasıyla `id` < `bold` < `font` < `name` < `height` < `italic` < `oblique` < `fontFile` < `bigFontFile` < `widthFactor`:

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `id`, `name` | metin | evet | kimlik ve ad (yukarıda) |
| `font` | numaralı metin | evet | yedi çizim yazı tipinden biri (§6.4'ün `drawingFont`'u gibi; `broken/style-table-font-missing.kcad`) |
| `bold`, `italic` | bool | | yalnız `true` yazılır |
| `oblique` | float | | harflerin yatıklığı, derece: −85 ile 85 arası, 0 değil |
| `height` | float | | kâğıtta mm: sıfırdan büyük, en çok 1000 (`broken/style-table-height-zero.kcad`); yokluğu yüksekliği aracın bırakır |
| `widthFactor` | float | | 0'dan büyük, en çok 100, 1 değil |
| `fontFile` | metin | | DXF'ten gelen yazı tipi dosyası (boş değil); DXF'e aynen yazılır |
| `bigFontFile` | metin | | şema 184 (ADR 1120 §4): STYLE grup 4'ün Big Font'u; boş değil, en çok 255 bayt, denetim karakteri yok, `.shx` ile biter (`broken/shx-fonts-big-font-not-shx.kcad`); 183 ve öncesi `unknown_field` (`broken/shx-fonts-in-schema-183.kcad`). |

**Ölçü stili**, anahtarları kodlanmış sırasıyla `id` < `font` < `name` < `unit` < `arrow` < `height` < `prefix` < `suffix` < `textGap` < `decimals` < `extColor` < `arrowSize` < `extBeyond` < `extOffset` < `extWeight` < `textColor` < `textPlace` < `dimLineType` < `extLineType` < `dimLineColor` < `dimLineWeight` (çizgilerinki şema 30'da):

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `id`, `name` | metin | evet | kimlik ve ad (yukarıda) |
| `height` | float | evet | değerin kâğıttaki yüksekliği, mm: sıfırdan büyük, en çok 1000 |
| `arrow` | numaralı metin | | `closed` (dolu ok), `open` (açık ok), `dot` (nokta), `none` (yok); yokluğu çentiktir |
| `arrowSize`, `extOffset`, `extBeyond`, `textGap` | float | | mm: ok boyu sıfırdan, öbürleri 0'dan büyük ya da eşit; en çok 1000 ve değer yüksekliğinin 100 katı (`broken/style-table-ratio-too-big.kcad`) |
| `textPlace` | numaralı metin | | `centre`: değer çizginin ortasında; yokluğu üstünde |
| `decimals` | u32 | | en çok 8; yokluğu projenin uzunluk basamakları |
| `unit` | numaralı metin | | `m`, `cm`, `mm`; yokluğu projenin birimi |
| `prefix`, `suffix` | metin | | en çok 32 harf, boş değil, satır sonu ve denetim karakteri yok |
| `font` | numaralı metin | | değerin yazı tipi; yokluğu projenin |
| `dimLineColor`, `extColor`, `textColor` | metin | | şema 30'da: ölçü çizgisinin, uzatma çizgilerinin ve değerin rengi, `#RRGGBB` (`broken/dimension-style-text-colour-short.kcad`); yokluğu nesnenin rengi |
| `dimLineWeight`, `extWeight` | float | | şema 30'da: ölçü çizgisinin ve uzatma çizgilerinin kâğıttaki kalınlığı, mm, 0 ile 100 arası (`broken/dimension-style-line-weight-too-big.kcad`); yokluğu nesnenin kalınlığı |
| `dimLineType`, `extLineType` | numaralı metin | | şema 30'da: `continuous`, `dashed`, `dashdot`, `dotted`; yokluğu sürekli |

Bilinmeyen anahtar `unknown_field`'dır (`broken/style-table-unknown-field.kcad`).

#### 6.4.5 Topoloji kuralları

Şema 27'de (ADR 0202). Harita, anahtarları kodlanmış sırasıyla `rules` < `profile` < `tolerance` < `exceptions`; hepsi isteğe bağlıdır ama harita boş olamaz (`broken/topology-empty.kcad`). Bütünü denetlenir (`bad_value`).

| Anahtar | Tür | Değerler |
|---|---|---|
| `rules` | dizi | kurallar, denetlenecekleri ve listelenecekleri sırayla; boş dizi yazılmaz |
| `profile` | harita | şema 189'da (ADR 1260 §2): kurumun ya da işin kalite profili, aşağıda |
| `tolerance` | float | metre, 0,000001 ile 1 arası (`broken/topology-tolerance-range.kcad`); yokluğu 0,001 |
| `exceptions` | dizi | bilerek bırakılan ya da hata diye onaylanan bulgular; boş dizi yazılmaz |

**Profil** haritadır, anahtarları `name` < `edition` < `precision` < `acceptance`:

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `name` | metin | evet | boş olmayan, en çok 200 karakter |
| `edition` | metin | | profilin sahibinin yazdığı sürüm, boş olmayan, en çok 50 karakter |
| `precision` | float | evet | koordinatların depolama hassasiyeti, metre, 0,000000001 ile 0,5 arası; tolerans en az iki katı (`broken/topology-profile-tolerance-below-precision.kcad`) |
| `acceptance` | float | evet | kurumun kabul eşiği, metre, sonlu ve `precision`'dan küçük değil: hiçbir onarım kaynak köşeyi bundan uzağa taşımaz |

**Kural** haritadır, anahtarları `id` < `kind` < `layer` < `other` < `value`:

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `id` | metin | evet | boş olamaz, projede bir kez (`broken/topology-rule-same-id.kcad`); istisnalar onu anar |
| `kind` | numaralı metin | evet | `mustNotOverlap`, `mustNotHaveGaps`, `mustNotHaveSlivers`, `mustNotHaveDuplicates`, `mustNotHaveDangles`, `mustNotHaveShortEdges`, `mustNotHaveSmallAngles`, `mustBeValid`, `mustNotHaveMissingVertices` (katman içi); `mustNotOverlapWith`, `mustBeCoveredBy`, `boundaryMustBeCoveredBy`, `mustBeOnEndOf` (katmanlar arası); başkası `bad_value` (`broken/topology-rule-unknown-kind.kcad`) |
| `layer` | metin | evet | katmanın kimliği (§6.5), boş olamaz. Projede olmayan katman geçerlidir: kural denetlenmez |
| `other` | metin | | katmanlar arası kuralda zorunlu, başkasında yazılamaz (`broken/topology-rule-without-other.kcad`, `broken/topology-rule-other-on-one-layer.kcad`); boş ya da `layer` ile aynı olamaz (`broken/topology-rule-other-itself.kcad`) |
| `value` | float | | yalnız değer alan türde (`mustNotHaveSlivers`, `mustNotHaveShortEdges` metre; `mustNotHaveSmallAngles` radyan, dik açıdan küçük; `broken/topology-rule-value-not-taken.kcad`, `broken/topology-rule-angle-too-large.kcad`); sıfırdan büyük; yokluğu türün varsayılanı (0,1 m, 0,05 m, 5°) |

**İstisna** haritadır, anahtarları `at` < `rule` < `scope` < `digest` < `reason` < `objects` < `decision` < `ruleDigest`:

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `at` | nokta | evet | bulgunun yeri |
| `rule` | metin | evet | kuralın kimliği; listede olmayan kural `bad_value` (`broken/topology-exception-unknown-rule.kcad`) |
| `digest` | metin | hayır | şema 99'da (ADR 0589 §3): istisna yapıldığında nesnelerin geometrisinin özeti, 16 küçük onaltılık rakam; başka biçim `bad_value` (`broken/topology-digest-*.kcad`). Geometri değişince istisna düşer |
| `objects` | dizi: kimlik | evet | bulgunun nesnelerinin kalıcı kimlikleri (§6.3), bulgunun sırasıyla; boş olamaz. Çizimde olmayan nesnenin kimliği geçerlidir: istisna bir bulguya uymaz |
| `scope` | numaralı metin | | şema 189'da: `finding` (yokluğu; yerindeki bulgu) ya da `objects` (aynı nesneler arasındaki kuralın her bulgusu) |
| `reason` | metin | | şema 189'da: gerekçe, boş olmayan, en çok 500 karakter (`broken/topology-review-reason-blank.kcad`) |
| `decision` | numaralı metin | | şema 189'da: `exception` (yokluğu) ya da `error` (hata diye onaylandı, düzeltilecek); başkası `bad_value` (`broken/topology-review-decision-unknown.kcad`) |
| `ruleDigest` | metin | | şema 189'da: işaretlendiğindeki kural sürümü (ADR 1260 §3), 16 küçük onaltılık rakam. Kural değişince işaret düşer |

Bilinmeyen anahtar `unknown_field`'dır.

#### 6.4.6 Yazı yükseklikleri

Şema 30'da (ADR 0205 §1). Harita, anahtarları kodlanmış sırasıyla `text` < `table` < `leader` < `measure` < `station` < `dimension` < `coordinate`; hepsi isteğe bağlı float'tır, kâğıtta mm: sıfırdan büyük, en çok 100 (`broken/annotation-zero.kcad`, `broken/annotation-too-tall.kcad`). Harita boş olamaz (`broken/annotation-empty.kcad`); bilinmeyen anahtar `unknown_field` (`broken/annotation-unknown-kind.kcad`), tam sayı `wrong_type`'tır (`broken/annotation-int.kcad`). Bir türün yüksekliği yoksa varsayılanıdır: `text` (Yazı), `leader` (Kılavuz), `dimension` (Ölçü) ve `table` (Tablo) 2,5, `coordinate` (Koordinat yazısı), `station` (Km yazısı) ve `measure` (Kenar ve köşe yazıları) 2. Çizimdeki yükseklik `mm / 1000 × plotScale`'dir; nesneler kendi yüksekliklerini metrede taşır, bu alan yalnız yeni nesnelerin ve izlemenin kuralıdır (ADR 0205 §2, §3).

#### 6.4.7 Bağlantılar

Şema 32'de (ADR 0208 §2). Bir bağlantı, bir sunucunun kimlik doğrulamasıdır: hangi kökene (şema, makine ve kapı) gidildiğinde nasıl doğrulanılır. **Sır dosyaya yazılmaz** (anahtar, parola, belirteç, istemci sırrı): sırlar cihazındır (masaüstünde `baglantilar.json`, web'de tarayıcının deposu); dosyayı açan kendi sırrını girer. Bilinmeyen anahtar (`password` dahil) `unknown_field`'dır (`broken/connection-secret.kcad`).

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `id` | metin | evet | projede bir kez (`broken/connection-duplicate.kcad`); 1–64 harf, rakam, tire ya da alt çizgi; katmanlar bununla anar |
| `auth` | numaralı metin | evet | `none`, `query` (adresin parametresi), `header` (istek başlığı), `basic` (kullanıcı adı ve parola), `bearer` (belirteç), `arcgis` (ArcGIS belirteci), `oauth2` (istemci kimliğiyle belirteç), `google` (Google Map Tiles API anahtarı ve oturumu) |
| `name` | metin | evet | görünen ad, 1–128 harf |
| `names` | dizi: metin | | `query` ve `header`'da zorunlu: parametrenin ya da başlığın adları (1–8; harf, rakam, tire, nokta, alt çizgi); başkalarında yazılmaz (`broken/connection-basic-names.kcad`); boş dizi yazılmaz |
| `scope` | metin | | yalnız `oauth2`'de: istenen kapsam (`broken/connection-scope-not-oauth2.kcad`) |
| `origin` | metin | evet | küçük harfle `http(s)://makine[:kapı]`, yolsuz, varsayılan kapı yazılmaz (`broken/connection-origin-path.kcad`, `broken/connection-origin-upper.kcad`); sır yalnız bu kökene gider |
| `tokenUrl` | metin | | `arcgis` ve `oauth2`'de belirtecin alındığı adres; `oauth2`'de zorunlu (`broken/connection-oauth2-no-token-url.kcad`) |

Liste en çok 256 bağlantıdır; boş liste yazılmaz (`broken/connections-empty.kcad`). Kurallar sözleşmenindir (`kentos_contracts::service::connections_problem`); kıran liste `bad_value`'dur.

#### 6.4.8 Ağlar

Şema 33'te (ADR 0209 §2). Bir ağ, çizimin katmanlarından her analizde kurulan grafın tanımıdır; grafın kendisi dosyaya yazılmaz. Harita, anahtarları kodlanmış sırasıyla:

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `id` | metin | evet | 1–40 küçük harf, rakam ya da tire; projede bir kez (`broken/network-duplicate-id.kcad`, `broken/network-bad-id.kcad`) |
| `kind` | numaralı metin | evet | `road` (Yol ağı), `utility` (Şebeke); bilinmeyen değer `bad_value` (`broken/network-unknown-kind.kcad`) |
| `name` | metin | evet | kırpılmış, 1–80 karakter, projede bir kez (Türkçe büyük küçük harf ayrımı olmadan; `broken/network-duplicate-name.kcad`, `broken/network-name-untrimmed.kcad`) |
| `costs` | dizi | | uzunluktan başka maliyetler, en çok 8; boş dizi yazılmaz (`broken/network-costs-empty.kcad`). Her biri `name` (kırpılmış, 1–40 karakter, bir kez, `Uzunluk` olamaz: `broken/network-cost-length-name.kcad`, `broken/network-cost-twice.kcad`), `kind` (`speed`: süre, dakika = uzunluk / hız; `field`: kenarın bütününün maliyeti), `field` (okunan öznitelik), `unit` (yalnız `field`'da, en çok 12 karakter; boş yazılmaz: `broken/network-cost-speed-unit.kcad`), `speed` (yalnız `speed`'de ve zorunlu: alanın okunamadığı yerde km/sa, 0 < h ≤ 1000; `broken/network-cost-speed-zero.kcad`, `broken/network-cost-field-speed.kcad`) |
| `edges` | dizi | evet | kenar katmanları, 1–16: `layer` (katmanın kimliği) ve isteğe bağlı `filter` (ifade); aynı katman aynı süzgeçle bir kez (`broken/network-no-edges.kcad`, `broken/network-edge-twice.kcad`) |
| `closed` | metin | | kapalı kenarların ifadesi (ADR 0100), boş olmayan, en çok 1000 karakter (`broken/network-closed-blank.kcad`) |
| `connect` | numaralı metin | evet | `ends` (uçlarda; bir uç başka bir kenarın içine değiyorsa orada), `vertices` (bütün köşelerde de) |
| `direction` | harita | evet | `kind`: `both`, `digitized` ya da `field`; yalnız `field`'da `field` (zorunlu) ve `forward`, `backward`, `closed` (metin dizileri; boşu yazılmaz, en az biri bulunur; her biri en çok 16 değer, değer en çok 40 karakter, bir değer listelerde bir kez: `broken/network-direction-no-values.kcad`, `broken/network-direction-value-twice.kcad`, `broken/network-direction-list-empty.kcad`). Başka türde alan ya da değer `bad_value`'dur (`broken/network-direction-field-on-both.kcad`). Sözleşmenin JSON biçimi `field` yönünde üç diziyi de, boşunu da yazar |
| `junctions` | dizi | | düğüm katmanları, en çok 16; boş dizi yazılmaz (`broken/network-junctions-empty.kcad`). Her biri `layer`, `role` (`junction`, `source`, `valve`; `broken/network-junction-role.kcad`), isteğe bağlı `filter` ve `closed` (ifadeler) |
| `tolerance` | float | evet | metre, 0,0001 ile 10 arasında (`broken/network-tolerance.kcad`) |
| `turns` | harita | | şema 87'de (ADR 0521 §2): `uTurns` (`allowed`, `deadEnds`, `never`; zorunlu, bilinmeyen değer `bad_value`: `broken/network-turns-unknown-u-turn.kcad`), saniye olarak `straight`, `right`, `left`, `back` gecikmeleri (0–3600; sıfırı yazılmaz: `broken/network-turns-zero-delay.kcad`, `broken/network-turns-delay-long.kcad`) ve `layers` (en çok 4 dönüş katmanı; boş dizi yazılmaz: `broken/network-turns-layers-empty.kcad`; her biri `layer`, isteğe bağlı `filter` ve gecikme alanı `field`). Bilinmeyen anahtar `unknown_field` (`broken/network-turns-unknown-field.kcad`) |
| `levels` | harita | | şema 87'de (ADR 0521 §3): kenarın başındaki ve sonundaki seviye alanları `start`, `end` (zorunlu) ve isteğe bağlı içinin `inside`'ı; alan adı kırpılmış, boş olmayan, en çok 64 karakter (`broken/network-levels-untrimmed.kcad`) |
| `terminals` | harita | | şema 93'te (ADR 0557 §1): kenarın başının ve sonunun hangi terminale bağlı olduğunu söyleyen alanlar `start`, `end` (zorunlu, farklı; kırpılmış, boş olmayan, en çok 64 karakter: `broken/network-terminals-same-field.kcad`) ve cihazlar `devices` (1–16, boş olamaz: `broken/network-terminals-no-devices.kcad`). Cihaz: `layer` (ağın düğüm katmanlarından biri, bir kez: `broken/network-terminals-layer-not-junction.kcad`), `terminals` (2–8; her biri `id`: 1–40 küçük harf, rakam ya da tire, `name`: kırpılmış, 1–40 karakter; kimlikler ve adlar Türkçe büyük küçük harf ayrımı olmadan cihazda bir kez, bir terminalin adı kendi kimliği olabilir: `broken/network-terminals-bad-id.kcad`, `broken/network-terminals-twice.kcad`, `broken/network-terminals-one-terminal.kcad`) ve `paths` (1–16 yol; her biri cihazın en az iki ayrı terminalinin kimliği: `broken/network-terminals-no-paths.kcad`, `broken/network-terminals-path-short.kcad`, `broken/network-terminals-path-unknown.kcad`); isteğe bağlı, şema 94'te (ADR 0562 §2): `by` (cihazın noktalarının yapılandırmasını söyleyen öznitelik; kırpılmış, en çok 64 karakter; `configs` olmadan ya da `configs` `by` olmadan olmaz: `broken/network-configs-without-by.kcad`, `broken/network-configs-by-without-configs.kcad`, `broken/network-configs-by-blank.kcad`) ve `configs` (1–16; her biri `value`: kırpılmış, 1–40 karakter, Türkçe büyük küçük harf ayrımı olmadan bir kez, `terminals` ve `paths` cihazınkiyle aynı kurallarla: `broken/network-configs-value-twice.kcad`, `broken/network-configs-value-blank.kcad`, `broken/network-configs-one-terminal.kcad`, `broken/network-configs-path-unknown.kcad`, `broken/network-configs-unknown-field.kcad`); bilinmeyen anahtar `unknown_field` (`broken/network-terminals-unknown-field.kcad`) |
| `subnetworks` | harita | | şema 93'te (ADR 0557 §2): `attribute` (zorunlu; alt ağ adlarının yazıldığı öznitelik, kırpılmış, en çok 64 karakter: `broken/network-subnetworks-attribute-blank.kcad`), `reach` (zorunlu; `downstream` ya da `connected`: `broken/network-subnetworks-unknown-reach.kcad`) ve isteğe bağlı `name` (denetleyicinin alt ağ adını tutan öznitelik). Ağın Kaynak düğüm katmanı olmalı (`broken/network-subnetworks-no-source.kcad`); `attribute` ağın okuduğu bir alanın (`name`, `terminals.start`, `terminals.end`, cihazların `by`'ı, `direction.field`) üstüne yazamaz (`broken/network-subnetworks-over-a-read-field.kcad`, `broken/network-configs-by-over-subnetworks.kcad`). Şema 94'te isteğe bağlı `keepCurrent` (yalnız `true`; `false` yazılmaz, alan yoksa ağ güncel tutmaz: `broken/network-keep-current-false.kcad`; ADR 0562 §3) |
| `profiles` | dizi | | şema 95'te (ADR 0567 §1): 1–8 araç profili (boş liste yazılmaz: `broken/network-profiles-empty.kcad`; dokuzu `broken/network-profiles-too-many.kcad`), her biri `name` (zorunlu, kırpılmış, en çok 40 karakter, ağda Türkçe büyük küçük harf ayrımı olmadan bir kez: `broken/network-profiles-name-blank.kcad`, `-twice.kcad`), isteğe bağlı `limits` (1–8 `{field, value}`; değer sıfırdan büyük: `-limit-zero.kcad`, boş liste `-limits-empty.kcad`; kenarın alanı değerin altındaysa kenar araca kapalı, boş alan sınır değil), `forbidden` (1–8 `{field, values}`; 1–16 kırpılmış değer, en çok 40 karakter: `-forbid-no-values.kcad`, `-forbid-untrimmed.kcad`; kenarın değeri listedeyse kapalı), `topSpeed` (km/sa, 0 < v ≤ 300: `-top-speed.kcad`) ve `bothWays` (yalnız `true`: `-both-ways-false.kcad`; tek yönlü kenarda iki yöne gider, kapalı kenar kapalı kalır) |
| `closures` | harita | | şema 95'te (ADR 0567 §2): `from` ve `to`, kenarın kapanmasının ilk ve son gününü (`YYYY-MM-DD`, ikisi de dahil) tutan iki ayrı alan (kırpılmış: `broken/network-closures-blank.kcad`; aynı alan `-same-field.kcad`); boş ilk gün her zamandan, boş son gün süresiz demektir; şema 96'da (ADR 0568) isteğe bağlı `days` (haftanın günlerini tutan alan: `Pzt-Cum`, `Cmt, Paz`, `1-5`; boş her gün) ve `hours` (saatleri tutan alan: `22:00-06:00`, `07:00-09:00, 17:00-19:00`; boş bütün gün), dört alan birbirinden ayrı (`broken/network-closure-hours-same-as-day.kcad`) |

`costs`'un hızla maliyeti şema 87'de `periods` alır (ADR 0521 §4): günün sırasıyla, örtüşmeyen en çok 24 dönem, her biri `from` ve `to` (günün dakikası, u32, 0 ≤ from < to ≤ 1440) ve ya `factor` (0–10, hızların çarpanı; 0 kapalı) ya `field` (o dönemin hız alanı); boş dizi yazılmaz, bütün gün kapalı olamaz, alanla maliyette olmaz (`broken/network-periods-empty.kcad`, `network-periods-overlap.kcad`, `network-periods-past-day.kcad`, `network-periods-both.kcad`, `network-periods-closed-day.kcad`, `network-periods-on-field-cost.kcad`).

Bilinmeyen anahtar `unknown_field`'dır (`broken/network-unknown-field.kcad`). Liste en çok 32 ağdır; boş liste yazılmaz (`broken/networks-empty.kcad`). Kurallar sözleşmenindir (`kentos_contracts::network::networks_problem`); kıran liste `bad_value`'dur. Ağın adlandırdığı katmanın çizimde olması kural değildir: ağ kurulurken söylenir.

#### 6.4.9 Değişkenler

Şema 37'de (ADR 0214 §2.3). Projenin kendi `@ad` değerleri; ifade dili onları derlenirken sabit olarak okur, paftanın `@` değerleri de projeninkileri bunlardan alır. Harita, anahtarları kodlanmış sırasıyla:

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `kind` | numaralı metin | evet | `text`, `number`, `bool`, `date`; bilinmeyen değer `bad_value` (`broken/variable-unknown-kind.kcad`), yokluğu `missing_field` (`broken/variable-no-kind.kcad`) |
| `name` | metin | evet | `@`'siz ad: bir harf ya da `_`, ardından harf, rakam ve `_`; en çok 64 karakter (`broken/variable-bad-name.kcad`). Adlar Türkçe harf ve büyük küçük harf ayrımı olmadan karşılaştırılır (`Proje_Adı` = `proje_adi`); projede bir kez (`broken/variable-duplicate.kcad`), yerleşik değişkenlerin adı olamaz: `proje_adi`, `koordinat_sistemi`, `epsg`, `olcek`, `tarih`, `simdi`, `katman_adi`, `katman`, `kullanici` (`broken/variable-builtin-name.kcad`) |
| `label` | metin | | pencerede adın yanında görünen; boş yazılmaz |
| `value` | null, bool, float ya da metin | | türünün değeri: `number` float, `bool` true/false, `text` en çok 4000 karakter metin, `date` takvimde bir günün `YYYY-AA-GG` metni (`broken/variable-number-text.kcad`, `broken/variable-bad-date.kcad`); yokluğu (ya da null) değeri henüz verilmemiş değişkendir, ifadede boştur |

Bilinmeyen anahtar `unknown_field`'dır (`broken/variable-unknown-field.kcad`). Liste en çok 200 değişkendir; boş liste yazılmaz (`broken/variables-empty.kcad`). Kurallar sözleşmenindir (`kentos_contracts::variables::variables_problem`); kıran liste `bad_value`'dur.

#### 6.4.10 Adres verisi

Şema 42'de (ADR 0229 §2). Bir adres verisi, adres aramasının her aramada çizimin katmanlarından kurduğu dizinin tanımıdır; dizinin kendisi dosyaya yazılmaz. Harita, anahtarları kodlanmış sırasıyla:

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `id` | metin | evet | 1–40 küçük harf, rakam ya da tire; projede bir kez (`broken/address-duplicate-id.kcad`, `broken/address-bad-id.kcad`) |
| `name` | metin | evet | kırpılmış, 1–80 karakter, projede bir kez (Türkçe büyük küçük harf ayrımı olmadan; `broken/address-duplicate-name.kcad`, `broken/address-name-untrimmed.kcad`) |
| `areas` | dizi | | bölge katmanları, her düzeyden en çok biri; boş dizi yazılmaz (`broken/address-areas-empty.kcad`). Her biri `layer`, `level` (`neighbourhood`, `district`, `province`; bilinmeyen değer `bad_value`: `broken/address-area-unknown-level.kcad`; bir düzey iki kez `bad_value`: `broken/address-area-level-twice.kcad`), `name` (alanın adını veren öznitelik) ve yalnız mahalle düzeyinde isteğe bağlı `district` (`broken/address-district-area-district.kcad`) |
| `doors` | harita | | kapı noktaları: `layer`, `street` ve `door` (zorunlu; `broken/address-door-without-street.kcad`), isteğe bağlı `neighbourhood`, `district`, `province`, `postcode`, `building`, `code` |
| `reach` | float | evet | Konumdan adres'in uzaklığı, metre: 0'dan büyük, en çok 10 000 (`broken/address-reach-zero.kcad`, `broken/address-reach-far.kcad`) |
| `streets` | harita | | yol orta hatları: `layer`, `name` (zorunlu), isteğe bağlı `neighbourhood`, `district` |
| `minScore` | u32 | evet | en düşük eşleşme puanı, 50–100 (`broken/address-min-score.kcad`); yokluğu `missing_field` (`broken/address-no-min-score.kcad`) |

Alanların değerleri özniteliklerin adlarıdır: boş olamaz (boş yazılmaz: `broken/address-door-field-empty.kcad`), kırpılmış, en çok 64 karakter ve denetim karaktersiz olmalıdır (`broken/address-door-field-untrimmed.kcad`). Kapı, yol ve bölgeden en az biri bulunur (`broken/address-no-source.kcad`). Bilinmeyen anahtar `unknown_field`'dır (`broken/address-unknown-field.kcad`). Liste en çok 16 tanımdır; boş liste yazılmaz (`broken/addresses-empty.kcad`). Kurallar sözleşmenindir (`kentos_contracts::address::address_locators_problem`); kıran liste `bad_value`'dur. Tanımın adlandırdığı katmanın çizimde olması kural değildir: dizin kurulurken söylenir.

#### 6.4.11 Kullanıcı koordinat sistemi

Şema 49'da (ADR 0261 §1). UCS dünyada bir başlangıç ve x ekseninin doğudan saat yönünün tersine açısıdır; ölçeği ve aynalaması
yoktur. `ucs` bir haritadır, anahtarları `angle` < `origin`: `origin` nokta, her iki sayısı da mutlak değerce en çok 10 000 km
(`broken/ucs-far.kcad`); `angle` float, radyan, 0 ile 2π arasında, 2π hariç (`broken/ucs-angle-tau.kcad`). Dünya UCS'i (başlangıç
(0, 0), açı 0) ayar olarak yazılmaz (`broken/ucs-world.kcad`). `namedUcs`'in her öğesi aynı haritaya `name` (metin) eklenmiş
hâlidir, anahtarları `name` < `angle` < `origin`: ad kırpılmış, 1–64 karakter, denetim karaktersiz (`broken/named-ucs-blank.kcad`),
dizide tekil (`broken/named-ucs-twice.kcad`; büyük küçük harf ayrıdır), en çok 100 öğe; boş dizi yazılmaz
(`broken/named-ucs-empty.kcad`), bilinmeyen anahtar `unknown_field`'dır (`broken/named-ucs-unknown-field.kcad`). Bunların hepsi
`bad_value`'dur. Nesnelerin koordinatları dünyadadır; UCS onları değiştirmez. Örnek dosya `ucs.kcad`.

#### 6.4.12 Adlı görünümler

Şema 52'de (ADR 0285 §1). Adlı görünüm kameranın baktığı yerdir: alanın ortasındaki dünya noktası, ekranın x ve y'si boyunca
gösterilen dünya eni ve boyu ve dönüşü (ekranın x ekseninin doğudan saat yönünün tersine açısı). `namedViews`'in her öğesi bir
haritadır, anahtarları `name` < `twist` < `width` < `center` < `height`, hepsi zorunlu (`broken/named-views-no-twist.kcad`,
`missing_field`): `name` kırpılmış, 1–64 karakter, denetim karaktersiz (`broken/named-views-blank.kcad`), dizide tekil
(`broken/named-views-twice.kcad`; büyük küçük harf ayrıdır); `center` nokta, her iki sayısı da mutlak değerce en çok 10 000 km
(`broken/named-views-far.kcad`); `width` ve `height` float, 0'dan büyük ve en çok 20 000 km (`broken/named-views-width-zero.kcad`);
`twist` float, radyan, 0 ile 2π arasında, 2π hariç (`broken/named-views-twist-tau.kcad`). En çok 100 öğe; boş dizi yazılmaz
(`broken/named-views-empty.kcad`); bilinmeyen anahtar `unknown_field`'dır (`broken/named-views-unknown-field.kcad`). Öbürleri
`bad_value`'dur. Görünüme gitmek kameranındır, çizim değişmez. Örnek dosya `views.kcad`.

#### 6.4.13 Formlar

Şema 72'de (ADR 0401 §3). `forms`'un her öğesi sözleşmenin `ProjectForm`'unun JSON'udur (opak değerler gibi, §6.7: sayılar
tam sayı, anahtarlar kanonik sırada). Yazıcı varsayılan değerindeki alanı yazmaz (boş liste, `false`); okuyucu öyle yazılmış
öğeyi `bad_value` sayar. Bilinmeyen anahtar `unknown_field`'dır (`broken/forms-unknown-field.kcad`).

- **Form:** `id` (harf, rakam, `-`, `_`, `.`; 1–64; projede tekil), `name` (kırpılmış, 1–64, denetim karaktersiz), `layer` (katman
  düğümünün kimliği; ağaçta bulunması gerekmez), `draft` (gövde), `releases` (yayınlar, en çok 50), `enforce` (yalnız `true`:
  komutlar son yayının kurallarını uygular; yayın yoksa `bad_value`, `broken/forms-enforce-unreleased.kcad`). En çok 100 form.
- **Gövde:** `revision` (u32; her kayıtla artar), `items` (öğeler) ve `clearHidden` (yalnız `true`: formla yazmada gizlenen
  alanın değeri silinir, ADR 0402 §3). Öğenin türü `type`'tadır: `tab` (yalnız üstte; üstte sekme varsa hepsi sekme;
  `broken/forms-tab-in-group.kcad`), `group` (`label`, `columns` 1 ya da 2, `visibleWhen`, `collapsed` yalnız `true`), `field`
  (`field` alanın anahtarı: kimliği ya da adı; `label`, `help`, `placeholder`, `widget`, `readOnly`, `required`, `visibleWhen`,
  `requiredWhen`, `readOnlyWhen`, `default`, `defaultExpr`, `calculate`, `choiceFilter`, `unique`, `reuseLast` ve `suggest`
  (ADR 0407 §3) yalnız `true`, `widget`'ın değerleri `text`, `textArea`, `number`, `date`, `check`, `switch`, `list`, `radio`,
  `segmented`, `slider` (ADR 0406), `color` (ADR 0407) ve `checkList` (ADR 0408), `lookup`: başka katmandan değer listesi, `layer`, `key` (alanın anahtarı ya da nesnenin kimliği için `$uid`), `label`,
  en çok 20 `matches` (`field`, `record`, yalnız `true` olarak `fold`) ve `filter`, ADR 0404 §1; ADR 0439'dan `sort` (`field`,
  yalnız `true` olarak `descending`), en çok 4 `columns`, `limit` (1–1000), en çok 20 `copy` (`from`, `to`), `stamp`,
  `duplicates` (`first` ya da `refuse`; `warn` varsayılandır, yazılmaz) ve `spatial` (`relation`: `contains`, `within`,
  `intersects`, `nearest`; `tolerance` sıfır ya da artı sayı); alanın `minSearch`'ü 1–10; `checks`: `rule`, `message` ve yalnız `true` olarak
  `warning`, en çok 20), `note` (`text`; `{…}` ifadeleriyle şablon), `related` (`label`, `layer`, `field`, `visibleWhen`, `view`: `table` ya da `cards`, `list` varsayılandır ve yazılmaz, ADR 0425 ve 0440, en çok 8 `columns`:
  başka katmanın bu kayda başvuran nesneleri, ADR 0404 §4), `attachments` (`label`, `accept`: `photo` ya da `document`, `any`
  varsayılandır, yazılmaz; `min`, `max` 0–100, en az en çoktan büyük olamaz; `visibleWhen`: kaydın ekleri, ADR 0407 §1). Her öğenin `id`'si form içinde tekildir; en çok 4 düzey, 500 öğe; kurallar İfadeyle seç'in dilindedir, en çok 2000
  karakter.
- **Yayın:** `version` (1'den ya da ilk yayının numarasından sırayla), `digest` (gövdenin kanonik JSON'unun, ADR 0253 §2,
  SHA-256'sının ilk 32 onaltılık hanesi; içeriğe uymayan özet `bad_value`, `broken/forms-digest.kcad`), `body`, `note`.

- **İlişki** (`relations`, ayarların ayrı anahtarı, ADR 0405 §1): `id` (formun kimlik kuralı; projede tekil), `name`, `parent`
  ve `child` (katman kimlikleri), `field` (alt katmanın, üst nesnenin kalıcı kimliğini tutan alanının anahtarı), `onDelete`
  (`keep`, `cascade` ya da `restrict`; `unlink` varsayılandır, yazılmaz). En çok 100 ilişki; boş liste yazılmaz. Kuralları
  sözleşmenin `relations_problem`'idir.

- **Birleşik görünüm** (`joinViews`, ayarların ayrı anahtarı, şema 89, ADR 0527): `id` (formun kimlik kuralı; projede tekil),
  `name`, `layer` ve `key` (ana katman ve anahtarı: alanın anahtarı ya da `$uid`), `with` ve `withKey` (birleşen katman ve
  anahtarı), `keep` (yalnız `matched`; `all` varsayılandır, yazılmaz), `fields` (birleşen katmanın gösterilen alanlarının
  anahtarları, en çok 200, boş liste yazılmaz). En çok 50 görünüm; boş liste yazılmaz. Kuralları sözleşmenin
  `join_views_problem`'idir; dosya biçimi katmanların ve alanların varlığını denetlemez (kopuk görünüm okunur, okuyan söyler).
- **Soy kaydı** (`lineage`, ayarların ayrı anahtarı, şema 101, ADR 0598): `child` (nesnenin kimliği), `parents` (1–10 000 ata
  kimliği, sırasıyla; nesnenin kendisi değil, her biri bir kez), `operation` (`split` ya da `merge`), `step` (geri alma adımının
  adı, boşluksuz başlayıp biten 1–200 karakter). Kimlikler küçük harfli, tireli UUID'dir; çizimde olmayan nesne de anılabilir
  (silinmiş ata). Aynı kayıt iki kez olmaz; en çok 100 000 kayıt; boş liste yazılmaz. Kuralları sözleşmenin `lineage_problem`'i.
- **Olay bağı** (`linearEvents`, ayarların ayrı anahtarı, şema 97, ADR 0569): `id` (formun kimlik kuralı; projede tekil), `name`,
  `events` (olay katmanının kimliği; bir bağın olay katmanı bir kez olur), `kind` (`point` ya da `line`), `routes` (1–16 rota
  katmanı kimliği, birbirinden ve olay katmanından ayrı), `routeField` (rotaların kimlik alanı), `eventRoute` (olayın rota
  alanı), `measure` (`point`: zorunlu; `line`: olmaz), `from` ve `to` (`line`: ikisi zorunlu; `point`: olmaz), `offset` (isteğe
  bağlı alan), `side` (yalnız `left`; `right` varsayılandır, yazılmaz), `tolerance` (isteğe bağlı, sıfır ya da daha büyük metre).
  Bir bağın olay katmanı başka bağın rota katmanı olamaz. En çok 50 bağ; boş liste yazılmaz. Kuralları sözleşmenin
  `event_links_problem`'idir; dosya biçimi katmanların ve alanların varlığını denetlemez (kopuk bağ okunur, okuyan söyler).

Kuralları sözleşmenin `forms_problem`'idir (`kentos_contracts::forms`). Dosya biçimi alanların varlığını ve ifadeleri denetlemez;
onlar formun ön denetimidir (ADR 0401 §4). Örnek dosya `forms.kcad`.

### 6.5 Katman ağacı

**Katman** (grup ya da katman):

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `id` | metin | evet | proje içinde benzersiz kimlik; ad değişince değişmez |
| `card` | bilgi kartı | | şema 40'ta: Bilgi aracının nesnelerde gösterdiği (aşağıda); yalnız katmanda, grupta ve servisten çizilen katmanda `bad_value` |
| `feed` | veri kaynağı | | şema 32'de: katmanın nesnelerinin alındığı servis ya da adres (aşağıda); yalnız katmanda |
| `name` | metin | evet | görünen ad |
| `snap` | katman keneti | | şema 10'da: katmanın kendi keneti (aşağıda); yalnız katmanda, grupta `bad_value` |
| `time` | zaman ayarı | | şema 34'te: katmanın nesnelerinin zamanı hangi özniteliklerde (aşağıda); yalnız katmanda, grupta ve servisten çizilen katmanda `bad_value` |
| `type` | numaralı metin | evet | `group`, `layer` |
| `style` | katman stili | evet | |
| `fields` | dizi: alan | | şema 26'da: katmanın nesnelerinin özniteliklerinin şeması (aşağıda); boş değil; yalnız katmanda, grupta `bad_value` |
| `filter` | süzgeç | | şema 35'te: katmanın süzgeci (aşağıda); yalnız katmanda, grupta ve servisten çizilen katmanda `bad_value` |
| `actions` | dizi: eylem | | şema 40'ta: nesnelerin açtığı adresler ve dosyalar (aşağıda); boş değil; yalnız katmanda, grupta ve servisten çizilen katmanda `bad_value` |
| `compose` | katman çizimi | | şema 41'de: katmanın çizime nasıl girdiği (aşağıda); yalnız katmanda, grupta `bad_value` |
| `frozen` | bool | | şema 55'te: yalnız `true` (`false` `bad_value`: `broken/frozen-false.kcad`); katman ya da grup altındakilerle dondurulmuştur: çizilmez, seçilmez, kenetlenmez, kapsama sayılmaz; etkin katman dondurulmaz (ADR 0311 §1) |
| `locked` | bool | evet | |
| `mobile` | numaralı metin | | şema 256'da: yalnız `edit` ya da `hide`; düğümün mobil istemcilerdeki yeri, gruptaki `hide` altındakilerle (ADR 9198); yoksa gösterilir |
| `service` | servis | | şema 32'de: katman bu harita servisinden çizilir (aşağıda); yalnız katmanda; böyle katman nesne tutmaz |
| `visible` | bool | evet | |
| `plot` | bool | | şema 48'de: yalnız `false` (`true` `bad_value`: `broken/plot-true.kcad`); katman ya da grup paftada ve yazdırmada çizilmez, altındakilerle (ADR 0260 §4) |
| `children` | dizi: katman | evet | alt düğümler (katmanda boş dizi) |
| `expanded` | bool | evet | ağaçta açık mı |
| `replaces` | metin | | şema 34'te: senaryo katmanının yerine geçtiği ana katmanın kimliği (aşağıda); yalnız bir senaryo grubunun içindeki katmanda |
| `scenario` | senaryo | | şema 34'te: grup bir senaryodur (aşağıda); yalnız grupta, katmanda `bad_value` |

**Zaman ayarı** (şema 34; ADR 0210 §2): adlar kırpılmış, 1–64 karakter; `end` `start`'tan farklı.

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `end` | metin | | bitişin özniteliği; yoksa nesneler anlıktır |
| `key` | metin | | kimlik alanı: bir nesnenin sürümlerini birbirine bağlayan öznitelik |
| `start` | metin | evet | başlangıcın (anlık katmanda anın) özniteliği |
| `cumulative` | bool | | yalnız `true`: Birikimli, nesne başlangıcından sonra hep görünür |
| `recordedStart` | metin | | şema 90: sürümün kaydedildiği anı tutan öznitelik (Bilinen gün bununla sorulur) |
| `recordedEnd` | metin | | şema 90: yerine başka sürümün geçtiği anı tutan öznitelik; `recordedStart` ister |

Kurala uymayan ayar, `cumulative: false` ve bilinmeyen anahtar reddedilir (`fixtures/kcad/v2/broken/time-*.kcad`).

**Senaryo** (şema 34; ADR 0210 §9): harita; `note` metni (isteğe bağlı; kırpılmış, 1–500 karakter). **Ağacın kuralları:** senaryo grubu başka bir senaryo grubunun içinde olmaz; `replaces` yalnız bir senaryo grubunun içindeki katmanda olur, boş olmaz ve katmanın kendisini göstermez; gösterdiği düğüm ağaçta varsa senaryo grubu dışında bir katmandır (ana katman) ve bir senaryo içinde bir ana katmanın yerine en çok bir katman geçer. Ağaçta olmayan bir düğümü gösteren `replaces` kural dışı değildir (`fixtures/kcad/v2/broken/scenario-*.kcad`, `replaces-*.kcad`).

**Süzgeç** (şema 35; ADR 0211 §2): harita; ikisinden en az biri (`broken/filter-empty.kcad`).

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `objects` | dizi: dizgi | | nesnelerin kalıcı kimlikleri (16 baytlık dizgi, §6.8): yalnız bunlar geçer; 1–100 000 kimlik, her biri bir kez, sıfır kimlik yok |
| `expression` | metin | | İfadeyle seç'in dilinde koşul (ADR 0100): doğru olan nesne geçer; kırpılmış, 1–10 000 karakter |

İkisi birden varsa nesne ikisinden de geçmelidir. Boş liste yazılmaz (`broken/filter-objects-empty.kcad`); kimliği 16 bayt olmayan (`broken/filter-object-short.kcad`), sıfır (`broken/filter-object-nil.kcad`) ya da iki kez geçen liste (`broken/filter-objects-twice.kcad`), boş ya da baştan veya sondan boşluklu (`broken/filter-expression-blank.kcad`) ve 10 000 karakterden uzun ifade (`broken/filter-expression-long.kcad`), grubun (`broken/filter-on-group.kcad`) ve servisten çizilen katmanın süzgeci (`broken/filter-on-service-layer.kcad`) ve bilinmeyen anahtar (`broken/filter-unknown-field.kcad`) reddedilir. Çizimde olmayan bir nesnenin kimliği kural dışı değildir (nesne silinmiş olabilir). İfadenin derlenmesi okuyucunun kuralı değildir: derlenmeyen ifadeyi uygulama okur ve hiçbir nesneyi geçirmez, komutlar yazmaz.

**Eylem** (şema 40; ADR 0225 §4): harita; `name` (metin, evet: menüdeki ve karttaki ad; kırpılmış, 1–100 karakter, denetim karaktersiz, katmanda büyük küçük harften bağımsız bir kez) ve `target` (metin, evet: `http`, `https` ya da `mailto` adresi ya da dosya yolu; şablon; boş değil, en çok 4 096 karakter, denetim karaktersiz). Katmanda en çok 32 eylem bulunur; sıraları anlamlıdır ve korunur. Boş dizi (`broken/actions-empty.kcad`), aynı adlı iki eylem (`broken/action-name-twice.kcad`), boş hedef (`broken/action-target-blank.kcad`), grubun (`broken/actions-on-group.kcad`) ve servisten çizilen katmanın eylemi (`broken/actions-on-service-layer.kcad`) `bad_value`, hedefsiz eylem `missing_field`'dır (`broken/action-without-target.kcad`). Anahtarların kodlanmış sırası `name` < `target`'tır.

**Bilgi kartı** (şema 40; ADR 0225 §5): harita; hepsi isteğe bağlı.

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `text` | metin | | alanların altındaki satırlar; şablon; boş değil, en çok 10 000 karakter, satır sonu dışında denetim karaktersiz |
| `title` | metin | | kartın başlığı; şablon; yoksa nesnenin türü ve etiketi; boş değil, en çok 1 000 karakter, tek satır |
| `fields` | dizi: metin | | gösterilen öznitelikler, sırasıyla; yoksa nesnenin bütün öznitelikleri; boş değil, en çok 200 ad, her biri bir kez, boş ad yok |
| `actions` | bool | | yalnız `false`: katmanın eylemleri kartta gösterilmez |
| `attachments` | bool | | yalnız `false`: nesnenin ekleri kartta gösterilmez |

Açık düğme yazılmaz (`broken/card-switch-on.kcad`); boş alan listesi (`broken/card-fields-empty.kcad`), iki kez geçen alan (`broken/card-fields-twice.kcad`), satır sonlu başlık (`broken/card-title-line-break.kcad`) ve grubun kartı (`broken/card-on-group.kcad`) `bad_value`, bilinmeyen anahtar `unknown_field`'dır (`broken/card-unknown-field.kcad`). Alanların katmanda bulunması denetlenmez. **Şablon**, metnin `{` ile `}` arasındaki her parçası nesne üstünde değerlendirilen bir ifade (İfadeyle seç'in dili), `{{` ve `}}` düz ayraç olan metindir (ADR 0225 §6); okuyucu şablonu bölmez ve derlemez.

**Katman çizimi** (şema 41; ADR 0226 §3, §4): harita; anahtarların hepsi isteğe bağlı, ama en az biri yazılır. Yalnız bir şey söyleyen değer yazılır: tam opak katmanın saydamlığı, normal kip ve kapalı maske kaynağı yazılmaz (kodlanmış baytlar biriciktir).

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `mask` | maske | | bu katmanın etiketlerinin ve işaretlerinin altında başka katmanlar boşalır (aşağıda) |
| `blend` | numaralı metin | | karışım kipi: `multiply`, `screen`, `overlay`, `darken`, `lighten`, `colorDodge`, `colorBurn`, `hardLight`, `softLight`, `difference`, `exclusion`, `addition`; `normal` yazılmaz (`broken/compose-blend-normal.kcad`), bilinmeyen kip `bad_value` (`broken/compose-blend-unknown.kcad`) |
| `opacity` | float | | saydamlığın tersi, 0 ≤ o < 1; 1 yazılmaz (`broken/compose-opacity-one.kcad`), aralık dışı `bad_value` (`broken/compose-opacity-above-one.kcad`) |

**Maske**: harita; `labels` ve `markers` (bool: katmanın yerleşen etiketleri, çizilen işaretleri; yalnız `true` yazılır, en az biri), `size` (float, evet: şekillerin büyüdüğü ve köşelerinin yuvarlandığı boy, ekranda mm, 0–10) ve `targets` (dizi: metin, evet: maskelenen katmanların kimlikleri; 1–64, her biri bir kez, boş değil). Boş harita (`broken/compose-empty.kcad`) ve grubun katman çizimi (`broken/compose-on-group.kcad`) `bad_value`, bilinmeyen anahtar `unknown_field`'dır (`broken/compose-unknown-field.kcad`). Kaynaksız maske (`broken/mask-without-source.kcad`), `false` yazılan kaynak (`broken/mask-switch-off.kcad`), 10 mm'den büyük boy (`broken/mask-size-above-ten.kcad`), boş hedef listesi (`broken/mask-targets-empty.kcad`) ve iki kez geçen hedef (`broken/mask-target-twice.kcad`) `bad_value`, hedefsiz maske `missing_field`'dır (`broken/mask-without-targets.kcad`). Maskenin hedeflerinin ağaçta bulunması denetlenmez: silinen, birleştirilen ya da başka çizimden gelen katmanın kimliği kalabilir; çizilirken ağaçta olmayan, grup olan ya da katmanın kendisi olan hedef atlanır (komutlar yazarken hedefleri denetler). Anahtarların kodlanmış sırası `mask` < `blend` < `opacity`, maskeninki `size` < `labels` < `markers` < `targets`'tır.

**Katman keneti** (şema 10; ADR 0163 §4): iki biçimden **tam biri**.

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `off` | bool | | yalnız `true`: katmanın nesnelerine kenetlenilmez |
| `kinds` | dizi: numaralı metin | | yalnız bu türlerle kenetlenilir (genel türlerle kesişimi): `endpoint` (çeyrek noktalarını da getirir), `midpoint`, `center`, `node`, `intersection`, `perpendicular`, `tangent`, `nearest`, `centroid`, `extension`, `parallel`, `grid` |

İkisi birden, ikisi de yok, `off: false`, boş, yinelenen ya da bilinmeyen tür `bad_value`'dur (`fixtures/kcad/v2/broken/layer-snap-*.kcad`). Kesişim kenedi iki nesneden birinin katmanında kesişim türü açıksa çalışır.

**Alan** (şema 26; ADR 0199 §1): katmanın nesnelerinin bir özniteliği; adı özniteliğin anahtarıdır. Değerler nesnelerin `attrs`'ında metin olarak kalır; dosya biçimi değerleri alanlarla denetlemez (kurala uymayan değer okunur ve korunur).

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `id` | metin | | şema 72'de: alanın kararlı kimliği; formlar alana onunla bağlanır, ad değişince kalır (ADR 0401 §2); yoksa anahtar addır |
| `max` | metin | | sayı alanının en büyük değeri, türünün tek biçiminde |
| `min` | metin | | sayı alanının en küçük değeri, türünün tek biçiminde |
| `kind` | numaralı metin | evet | `text`, `integer`, `decimal`, `date`, `boolean` |
| `name` | metin | evet | özniteliğin anahtarı |
| `alias` | metin | | tabloda ve formda gösterilen ad |
| `scale` | u32 | | ondalık sayının en çok kesir basamağı (0–15) |
| `length` | u32 | | metnin en çok karakteri (1–10 000) |
| `values` | dizi: harita | | değer listesi: her biri `code` ve `label` metni (ikisi de zorunlu) |
| `default` | metin | | yeni nesnenin değeri, alanın kurallarına uyan tek biçimde |
| `multiple` | bool | | şema 72'de, yalnız `true`: metin alanı birden çok değer alır; değer listesi olan alanda kodlar listenin sırasıyla, listesizde değerler kendi sıralarıyla, birer kez `; ` ile birleşir; kodlarda ve etiketlerde `;` olmaz (ADR 0408 §1, 0409 §1; `broken/field-multiple-number.kcad`) |
| `domain` | metin | | şema 72'de: alanın bağlandığı değer listesinin kimliği (1–64 karakter; ayarların `domains`'inde olması belgenin kuralıdır, dosyanın değil); tek başına şema 72'dir (`field-domain-alone.kcad`, `broken/field-domain-alone-in-schema-71.kcad`; ADR 0430) |
| `required` | bool | | yalnız `true`: nesne alanı boş bırakamaz |
| `unique` | bool | | şema 72'de, yalnız `true`: katmanda boş olmayan değer bir kez; evet/hayır ve çok değerli alanda olmaz (ADR 0438 §3) |
| `unit` | metin | | şema 72'de: sayı alanının birimi, 1–16 karakter, değerin yanında gösterilir (ADR 0438 §4; `broken/field-unit-on-text.kcad`) |
| `minExclusive`, `maxExclusive` | bool | | şema 72'de, yalnız `true` ve ucuyla: aralığın ucu hariç (ADR 0438 §4) |
| `column` | eşlem | | şema 133'te: bağlı tablonun sütunu, `made` (tablonun yeni satıra verdiği varsayılanın metni) ve `refers` (`table`, `column`, `label`: yabancı anahtarın başvurduğu tablo; satırları alanın `values`'ı); şema 134'te `check` (alanın `values`'ını veren CHECK'in adı ya da adsızsa metni); en az biri (ADR 0753, 0755; `field-columns.kcad`, `table-constraints.kcad`) |

Değer listesinin öğesinde şema 72'de ayrıca `retired` (yalnız `true`, ADR 0418), `description` (1–500 karakter), `from` ve `until`
(`YYYY-AA-GG`, ilk ve son geçerli gün; `from` `until`'den sonra değil; ADR 0438 §5; `broken/field-value-day.kcad`) olabilir.
Katman düğümünde şema 72'de `rules` (kayıt kuralları, sözleşmenin `LayerRule`'larının JSON'u; boş değil; yalnız katmanda;
kimlikler bir kez, gösterildikleri alanlar katmanın; ADR 0438 §1; `layer-rules.kcad`, `broken/layer-rules-*.kcad`) yazılır.
Şema 136'da `indexes` (dizinler, sözleşmenin `LayerIndex`'lerinin JSON'u; boş değil; yalnız katmanda; ADR 0758;
`layer-indexes.kcad`, `broken/layer-indexes-*.kcad`) yazılır.

Anahtarlar kodlanmış sırasıyladır. Tek biçimler ve alan listesinin kuralları ADR 0199 §1'dedir (`kentos_contracts::fields`): ad boş değil, başında ya da sonunda boşluk yok, en çok 64 karakter, denetim karakteri yok, Türkçe katlanarak bir kez; takma ad boş değil, en çok 64 karakter; uzunluk yalnız metinde, ondalık basamak yalnız ondalıkta, aralık yalnız sayılarda (uçları tek biçimde, en az en çoktan büyük değil), değer listesi yalnız metin ve sayılarda (boş değil, kodlar boş değil ve sayılarda tek biçimde, kodlar ve katlanmış etiketler bir kez); varsayılan alanın kurallarına uyan tek biçim; kimlik boş değil, başında ya da sonunda boşluk yok, en çok 64 karakter, denetim karakteri yok ve alanların anahtarları (kimlik, yoksa ad) bir kez (`broken/field-id-twice.kcad`). Kuralı kıran liste, boş liste, `required: false`, bilinmeyen tür ve negatif sayı `bad_value`'dur; bilinmeyen anahtar `unknown_field`, türü ya da etiketi olmayan `missing_field`'dır (`fixtures/kcad/v2/broken/layer-fields-*.kcad`).

**Servis** (şema 32; ADR 0208 §2): katmanın çizildiği harita servisi. Anahtarlar kodlanmış sırasıyladır; bayraklar yalnız `true` iken, diziler yalnız boş değilken yazılır (`broken/service-yflip-false.kcad`, `broken/service-layers-empty.kcad`, `broken/service-params-empty.kcad`).

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `url` | metin | evet | servisin adresi (XYZ'de karo şablonu: `{z}`, `{x}`, `{y}` ya da `{-y}`, ya da `{quadkey}`; `{s}` varsa `subdomains`); `http://` ya da `https://`, en çok 4096 harf; Google'da boş (adres oturumdan) |
| `bbox` | 4 ondalık | | servisin kapsamı WGS 84 derecesinde: batı, güney, doğu, kuzey (−180 ≤ batı ≤ doğu ≤ 180, −90 ≤ güney ≤ kuzey ≤ 90); yeteneklerden, “Servisin kapsamına yakınlaştır” için |
| `grid` | karo ızgarası | | WMTS, OGC API Tiles ve önbellekli ArcGIS'in ızgarası: `srid` u32 (0 değil) ve `matrices` (1–40 matris: `id` metin, `x0`, `y0`, `resolution` float, `tileWidth`, `tileHeight` 1–4096, `matrixWidth`, `matrixHeight` 1–2⁴⁰) |
| `kind` | numaralı metin | evet | `xyz`, `wms`, `wmts`, `ogcTiles`, `arcgis`, `google`, `vector` |
| `srid` | u32 | | istenen sistem (WMS'te zorunlu; 0 değil) |
| `style` | metin | | WMS ve WMTS'te stil, vektörde stilin adresi, Google'da harita türü (`roadmap`, `satellite`, `terrain`, `hybrid`) |
| `yFlip` | bool | | yalnız `true`: TMS gibi satırlar güneyden sayılır |
| `format` | metin | | istenen resim türü (`image/png`) |
| `layers` | dizi: metin | | WMS'te en az biri, WMTS'te tek biri; en çok 64, her biri 1–256 harf |
| `params` | dizi: harita | | ek parametreler: `name` (harf, rakam, tire, nokta, alt çizgi) ve `value` (en çok 1024 harf); en çok 32 |
| `preset` | metin | | hazır altlığın adı (`osm-standard`) |
| `dynamic` | bool | | yalnız `true`: ArcGIS'in ızgarasız `export`'u |
| `maxZoom` | u32 | | en büyük kat, en çok 30 |
| `minZoom` | u32 | | en küçük kat, `maxZoom`'dan büyük değil |
| `opacity` | float | | 0,1–1; yokluğu 1 |
| `version` | metin | | WMS'te `1.1.1` ya da `1.3.0` |
| `template` | metin | | OGC API Tiles'ın ve WMTS'in REST karo şablonu |
| `tileSize` | u32 | | karonun pikseli, 64–4096 |
| `matrixSet` | metin | | WMTS'in matris kümesinin adı (WMTS'te zorunlu) |
| `connection` | metin | | projenin bağlantılarından birinin `id`'si (Google'da zorunlu) |
| `subdomains` | dizi: metin | | `{s}`'in değerleri, en çok 16 |
| `attribution` | metin | | servisin kaynak notu, en çok 512 harf |
| `transparent` | bool | | yalnız `true`: saydam zemin istenir |

Kurallar sözleşmenindir (`kentos_contracts::service::ServiceLayer::problem`); kıran servis `bad_value`'dur (`fixtures/kcad/v2/broken/service-*.kcad`). Servis katmanında nesne bulunmaz (`broken/service-holds-object.kcad`).

**Veri kaynağı** (şema 32; ADR 0208 §10): katmanın nesnelerinin alındığı yer; nesneler katmanda kalır, kaynak yalnız yeniden almanın tarifidir.

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `key` | metin | | nesneleri eşleyen özniteliğin adı |
| `url` | metin | evet | servisin ya da dosyanın adresi, `http://` ya da `https://` |
| `bbox` | 4 float | | istenen alan, kaynağın sisteminde: en küçük doğu, kuzey, en büyük doğu, kuzey |
| `kind` | numaralı metin | evet | `wfs`, `ogcFeatures`, `arcgis`, `geojson` |
| `name` | metin | | WFS'in türü, OGC API'nin koleksiyonu, ArcGIS'in katmanı (üçünde zorunlu) |
| `srid` | u32 | | istenen sistem (0 değil) |
| `limit` | u64 | | en çok nesne, 1–500 000 |
| `filter` | metin | | süzgeç (CQL ya da `where`), en çok 8192 harf |
| `fetched` | metin | | son alınış, RFC 3339 |
| `version` | metin | | yalnız WFS'te: `1.0.0`, `1.1.0`, `2.0.0` |
| `connection` | metin | | projenin bağlantılarından birinin `id`'si |

Bir katmanda servis ve kaynak birlikte bulunmaz (`broken/service-and-feed.kcad`); ikisi de grupta `bad_value`'dur (`broken/service-on-group.kcad`, `broken/feed-on-group.kcad`). Andıkları bağlantı projenin olmalıdır (`broken/service-unknown-connection.kcad`, `broken/feed-unknown-connection.kcad`).

**Katman stili:**

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `fill` | metin | | dolgu rengi |
| `color` | metin | evet | onaltılık renk ya da tema adı (`fg`, `fg-dim`, `ink`, `paper`) |
| `label` | etiket stili | | |
| `labels` | etiketleme | | yalnız şema 36 ve sonrası: katmanın etiketlemesi (aşağıda); grupta `bad_value` (`broken/labels-on-group.kcad`) |
| `point` | nokta stili | | |
| `lineType` | numaralı metin | evet | `continuous`, `dashed`, `dashdot`, `dotted` |
| `renderer` | opak değer (§6.7), `null` olamaz | | stil motorunun çizicisi |
| `lineWeight` | float | evet | çıktı çizgi kalınlığı, mm |
| `linePattern` | metin | | şema 56'da: katmanın desenli çizgi tipinin adı (`lineTypes`'tan); `lineType` en yakın yerleşik tiptir (ADR 0313 §1) |
| `pickInterior` | bool | | içinden seçilebilir mi |

**Nokta stili:** `size` (float, evet; CSS px çapı), `symbol` (numaralı metin, evet: `ring`, `cross`, `triangle`).

**Etiket stili:**

| Anahtar | Tür | Zorunlu | Değerler |
|---|---|---|---|
| `ink` | numaralı metin | | `fg`, `fg-dim`, `label` |
| `grow` | float | | |
| `size` | float | evet | CSS px |
| `weight` | u16 | | 400, 500, 600 |
| `maxSize` | float | | |
| `maxScale` | float | | |
| `minScale` | float | | |
| `template` | metin | | |
| `placement` | numaralı metin | evet | `center`, `corner`, `beside`, `along` |
| `minFeaturePx` | float | | |

**Etiket stilinin motor anahtarları** (yalnız şema 36 ve sonrası; ADR 0212 §2; hepsi isteğe bağlı, yoklukları bugünkü davranış):

| Anahtar | Tür | Değerler |
|---|---|---|
| `text` | metin | metnin ifadesi (İfadeyle seç'in dili); varsa `template`'in yerine |
| `color` | metin | yazının rengi: `#rrggbb`, `#rrggbbaa` ya da `fg`, `fg-dim`, `label`, `ink`, `paper` |
| `italic` | bool | |
| `align` | numaralı metin | `left`, `center`, `right` (çok satırda) |
| `point` | numaralı metin | `around`, `center` |
| `line` | numaralı metin | `parallel`, `curved`, `horizontal`, `contour` |
| `area` | numaralı metin | `horizontal`, `free`, `perimeter`, `boundary`, `parcel`, `corner` |
| `position` | numaralı metin | `on`, `above`, `below`, `sides` |
| `distance` | float | px, 0–500 |
| `repeat` | float | px, 20–100 000 |
| `maxAngle` | float | derece, 5–90 |
| `curved`, `mergeLines`, `inside`, `outside` | bool | |
| `halo` | harita | `width` (float, evet; px, 0–10), `color` |
| `background` | harita | `shape` (evet: `rect`, `round`, `ellipse`), `fill`, `stroke`, `padding` (px, 0–50) |
| `shadow` | harita | `dx`, `dy` (float, evet; px, ±50), `color`, `opacity` (0–1) |
| `callout` | harita | `kind` (evet: `straight`, `manhattan`), `color`, `width` (px, 0,1–10), `minLength` (px, 0–1000) |
| `stack` | harita | `mode` (evet: `ifNeeded`, `always`), `chars` (u32, evet; 2–500), `at` (bölme karakterleri, 1–20 harf) |
| `abbreviate` | harita | `always` (bool), `words` (evet: 1–500 harita, her biri `word` ve `short`, 1–100 harf, boşluksuz; sözcük bir kez) |
| `shrink` | float | 0,5–1 |
| `priority` | u8 | 0–10 |
| `overlap` | numaralı metin | `never`, `ifNeeded`, `always` |
| `duplicates` | float | px, 1–10 000 |

Motor anahtarı olan stil bütün kurallarıyla denetlenir (`kentos_contracts::labels::style_problem`; boy 1–200, kalınlık 100–900, renkler ve aralıklar yukarıdaki gibi); kıran stil `bad_value`'dur (`broken/label-size-out.kcad`, `broken/label-color-bad.kcad`, `broken/label-halo-wide.kcad`, `broken/label-shrink-out.kcad`, `broken/label-priority-high.kcad`, `broken/label-stack-chars.kcad`, `broken/label-abbreviate-empty.kcad`, `broken/label-abbreviate-twice.kcad`, `broken/label-text-blank.kcad`). Haritalarda bilinmeyen anahtar `unknown_field`'dır (`broken/label-unknown-engine-field.kcad`).

**Etiketleme** (yalnız şema 36 ve sonrası; ADR 0212 §2):

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `mode` | numaralı metin | evet | `single` (tek etiket: stilin `label`'ı ya da türün varsayılanı), `rules` (kurallı), `off` (etiketsiz) (`broken/labels-mode-unknown.kcad`) |
| `classes` | dizi: sınıf | | kurallı etiketlemenin sıralı sınıfları, 1–64; yalnız `rules`'ta (`broken/labels-rules-without-classes.kcad`, `broken/labels-rules-empty.kcad`, `broken/labels-classes-in-single.kcad`) |
| `obstacle` | harita | | katmanın nesneleri öbür etiketlere engel: `weight` (u8, evet; 1–10; `broken/labels-obstacle-weight.kcad`), `kind` (`interior` ya da `boundary`; yokluğu `interior`) |

**Sınıf:** `name` (metin, evet; 1–100 harf, başında ve sonunda boşluk yok, katmanda bir kez: `broken/labels-class-name-blank.kcad`, `broken/labels-class-twice.kcad`), `when` (metin; koşulun ifadesi, 1–10 000 harf, boşluklu sınırsız: `broken/labels-class-when-blank.kcad`), `style` (etiket stili, evet). Başka anahtar `unknown_field`'dır (`broken/labels-unknown-field.kcad`).

### 6.6 Nesneler

- Her nesne **tek anahtarlı bir haritadır**: anahtar nesnenin türü, değer türün alanlarını taşıyan haritadır: `{"polygon": {…}}`. Tür önce okunur, alanlar türe göre denetlenir.
  - Haritada tek anahtardan farklı sayı `bad_value`, bilinmeyen tür `unknown_kind`'dır. Tanınmayan geometri sessizce atlanmaz; dosya açılmaz (`DOM-06`).
  - Tür sürümü ayrı yazılmaz: bütün türler belge şeması sürümüyle (§6.1) birlikte sürümlenir.
- **Nesnenin çalışma yuvası (yerel `u32` kimliği) yazılmaz** (`FILE-05`). Okuyucu nesnelere dosya sırasıyla 1, 2, 3, … yuvalarını verir; yuva bir sonraki açılışta değişebilir, kalıcı kimlik değişmez.

**Her türde ortak alanlar:**

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `uid` | kimlik | evet | kalıcı nesne kimliği (§6.8); bir blok tanımının nesnesinde yoktur, orada bilinmeyen alandır (§6.9) |
| `attrs` | harita: metin → metin | evet | öznitelikler (boş olabilir); v2'de değerler metindir |
| `color` | metin | | renk; yoksa katmana göre |
| `label` | metin | | nesnenin etiketi |
| `symbol` | metin | | katman stilinin yerine kitaplık sembolü |
| `layerId` | metin | evet | nesnenin katmanı |
| `lineWeight` | float | | yalnız şema 3 ve sonrası: nesnenin kendi çizgi kalınlığı, kağıtta mm, `0` en ince çizgi; `0`…`100` dışı `bad_value`; yoksa katmana göre |
| `labelPins` | dizi: iğne | | yalnız şema 36 ve sonrası ve yalnız belgenin nesnesinde: elle sabitlenmiş, döndürülmüş ya da gizlenmiş etiketleri (aşağıda) |
| `attachments` | dizi: ek | | yalnız şema 40 ve sonrası ve yalnız belgenin nesnesinde: fotoğrafları ve belgeleri (aşağıda) |
| `lineType` | numaralı metin | | yalnız şema 48 ve sonrası: nesnenin kendi çizgi tipi, `continuous`, `dashed`, `dashdot`, `dotted` (başkası `bad_value`: `broken/look-line-type-unknown.kcad`); yoksa kaynağına göre (ADR 0260 §1) |
| `lineTypeScale` | float | | yalnız şema 48 ve sonrası: desenin çarpanı, 0'dan büyük, en çok 1000 (`broken/look-scale-zero.kcad`); yoksa 1 |
| `linePattern` | metin | | yalnız şema 56 ve sonrası: nesnenin kendi desenli çizgi tipinin adı; `lineType` en yakın yerleşik tipi taşır. Blok nesnesinde de (ADR 0313 §1, §6) |
| `transparency` | float | | yalnız şema 48 ve sonrası: 0 ile 0,9 arası pay (`broken/look-transparency-high.kcad`); yoksa kaynağına göre |
| `order` | tam sayı | | yalnız şema 48 ve sonrası ve yalnız belgenin nesnesinde: katmanının içindeki çizim sırası, −2³¹ ile 2³¹ − 1 arası (kayan noktalı sayı `wrong_type`: `broken/look-order-float.kcad`); yoksa 0 |
| `byLayer` | dizi: numaralı metin | | yalnız şema 48 ve sonrası ve yalnız bir blok tanımının nesnesinde (belgenin nesnesinde bilinmeyen alan, `unknown_field`: `broken/look-by-layer-in-drawing.kcad`): değersiz olup yerleştirmenin yerine kendi katmanını izleyen parçalar, `color` < `lineType` < `lineWeight` < `transparency` sırasıyla, birer kez, değeri olan parça hiç |
| `wipeout` | harita: maske | | yalnız şema 54 ve sonrası ve yalnız alanda (`polygon`; başka türde `bad_value`: `broken/wipeout-on-a-line.kcad`): alan çizim zemininin rengiyle dolar ve kendinden önce çizilenleri örter. Tek anahtarı `frame` (zorunlu, true ya da false): sınırı çizilir mi. Başka anahtar bilinmeyen alandır (`unknown_field`) |

**Etiket iğnesi** (şema 36; ADR 0212 §2): harita; `class` (metin: kurallı katmanın sınıfının adı, 1–100 harf; yokluğu nesnenin ilk etiketi), `at` (nokta: etiketin ortasının nesnenin çapasından uzaklığı, metre; çapa nesnenin etiket noktasıdır), `rotation` (float: derece, saat yönünün tersine; yalnız `at` ile), `hidden` (bool: yalnız `true`). İğne ya bir yerdir ya gizlidir (`broken/label-pin-nothing.kcad`); `rotation` `at`'sız (`broken/label-pin-rotation-alone.kcad`), `hidden: false` (`broken/label-pin-hidden-false.kcad`), aynı sınıfın iki iğnesi (`broken/label-pin-class-twice.kcad`), 10 000 km'den uzak yer (`broken/label-pin-far.kcad`), boş dizi (`broken/label-pins-empty.kcad`) `bad_value`, bilinmeyen anahtar `unknown_field`'dır (`broken/label-pin-unknown-field.kcad`). Dizide en çok 64 iğne bulunur. Bir blok tanımının nesnesinde iğne olmaz (`broken/label-pins-in-block.kcad`). Sınıfın adının katmanda bulunması denetlenmez: sınıfı kalmamış iğne hiçbir şey yapmaz. Anahtarların kodlanmış sırası `at` < `class` < `hidden` < `rotation`'dır.

**Ek** (şema 40; ADR 0225 §1): harita; `name` (metin, evet: görünen ad; boş değil, en çok 256 karakter, denetim karaktersiz) ve **tam bir** kaynak: `asset` (metin: proje stillerinde gömülü resmin öğe kimliği, §6.7), `file` (metin: bağlı dosyanın yolu, mutlak ya da projenin klasörüne göre) ya da `url` (metin: `http://` ya da `https://` adresi, boşluksuz); kaynağın metni boş değil, en çok 4 096 karakter (öğe kimliği 256), denetim karaktersiz; `note` (metin, isteğe bağlı: en çok 1 000 karakter, satır sonu dışında denetim karaktersiz). Dizide en çok 64 ek bulunur; sıraları anlamlıdır ve korunur. Boş dizi (`broken/attachments-empty.kcad`), iki kaynak (`broken/attachment-two-sources.kcad`), kaynaksız ek (`broken/attachment-no-source.kcad`), boş ad (`broken/attachment-name-blank.kcad`), `http` ya da `https` olmayan adres (`broken/attachment-ftp.kcad`) ve sekmeli not (`broken/attachment-note-control.kcad`) `bad_value`, adsız ek `missing_field` (`broken/attachment-without-name.kcad`), bilinmeyen anahtar `unknown_field`'dır (`broken/attachment-unknown-field.kcad`). Bir blok tanımının nesnesinde ek olmaz (`broken/attachments-in-block.kcad`). Öğe kimliğinin proje stillerinde bulunması ve bağlı dosyanın varlığı denetlenmez (dosya başka bilgisayarda olabilir; komutlar gömülü fotoğrafın öğesini denetler). Anahtarların kodlanmış sırası `url` < `file` < `name` < `note` < `asset`'tir.

**Türlere göre alanlar** (ortak alanlarla birlikte aynı haritada, sıralı):

| Tür | Alanlar |
|---|---|
| `point` | `p` nokta; `z` float (isteğe bağlı, kot); `parts` nokta dizisi (isteğe bağlı; yalnız şema 17 ve sonrası) |
| `line` | `a`, `b` nokta; `za`, `zb` float (isteğe bağlı; yalnız şema 4 ve sonrası: uçların kotu); `ma`, `mb` float (isteğe bağlı; yalnız şema 39 ve sonrası: uçların ölçüsü) |
| `polyline` | `pts` nokta listesi; `bulges` float dizisi (isteğe bağlı); `zs` kot listesi (isteğe bağlı; yalnız şema 4 ve sonrası); `ms` ölçü listesi (isteğe bağlı; yalnız şema 39 ve sonrası); `parts` parça dizisi (isteğe bağlı; yalnız şema 17 ve sonrası); `closed` yalnız `true` ve `widths` genişlik listesi (isteğe bağlı; yalnız şema 46 ve sonrası) |
| `polygon` | `pts` nokta listesi; `bulges` float dizisi (isteğe bağlı); `holes` halka dizisi (isteğe bağlı); `zs` kot listesi (isteğe bağlı; yalnız şema 4 ve sonrası); `parts` parça dizisi (isteğe bağlı; yalnız şema 5 ve sonrası) |
| `circle` | `c` nokta; `r` float |
| `arc` | `c` nokta; `r`, `a0`, `a1` float (radyan, saat yönünün tersine `a0` → `a1`) |
| `ellipse` | `c`, `major` nokta; `ratio`, `t0`, `t1` float |
| `spline` | `pts` nokta listesi; `closed` bool |
| `nurbs` | yalnız şema 47 (ADR 0259): `degree` u32 (1–11); `ctrl` nokta listesi; `knots` float dizisi; isteğe bağlı: `weights` float dizisi, `closed` ve `periodic` yalnız `true`, `fit` nokta listesi, `tangents` iki öğeli dizi (nokta ya da null), `fitTolerance` float (aşağıda) |
| `xline`, `ray` | `p`, `dir` nokta |
| `text` | `p` nokta; `text` metin; `height` float (m); `rotation` float (derece, doğudan saat yönünün tersine); yalnız şema 7 ve sonrası: `align` numaralı metin, `widthFactor` float, `mask` bool (isteğe bağlı; aşağıda); yalnız şema 18 ve sonrası ve yalnız belgenin yazısında: `labelOf` kimlik, `labelScale` float (isteğe bağlı, birlikte; aşağıda); yalnız şema 20 ve sonrası: `boxWidth`, `lineSpacing` float, `runs` dizi (isteğe bağlı; aşağıda); yalnız şema 21 ve sonrası: `textStyle` metin, `font` numaralı metin, `bold`, `italic` bool, `oblique` float (isteğe bağlı; aşağıda); yalnız şema 25 ve sonrası: `path` harita (isteğe bağlı; aşağıda) |
| `dimension` | `a`, `b` nokta; `offset`, `height` float; isteğe bağlı: `c` nokta, `text` metin, `angle` float, `style` numaralı metin (`aligned`, `linear`, `angular`, `radius`, `diameter`; şema 9'da `ordinate`, `arcLength`, `jogged`, `azimuth`, `slope`), şema 9'da `mask` bool, `za`, `zb` float (aşağıda); şema 21'de `dimStyle` metin, `arrow`, `textPlace`, `unit`, `font` numaralı metin, `arrowSize`, `extOffset`, `extBeyond`, `textGap` float, `decimals` u32, `prefix`, `suffix` metin; şema 30'da `dimLineColor`, `extColor`, `textColor` metin, `dimLineWeight`, `extWeight` float, `dimLineType`, `extLineType` numaralı metin (aşağıda); şema 43'te ve yalnız belgede isteğe bağlı `refs` harita (aşağıda) |
| `hatch` | `ring` nokta listesi; `holes` nokta listesi dizisi (isteğe bağlı); `pattern` harita: `type` (`solid`, `lines`, `cross`; şema 23'te `pattern`, `gradient`), `angle` float, `spacing` float; şema 23'te isteğe bağlı `name` metin, `scale` float, `lines` aile dizisi, `gradient` harita (aşağıda); şema 23'te ve yalnız belgede isteğe bağlı `assoc` harita (aşağıda) |
| `insert` | yalnız şema 6 (§6.9): `block` kimlik (tanımın `id`'si); `p` nokta; `scale` float (pozitif; değilse `bad_value`); `rotation` float (radyan, doğudan saat yönünün tersine); `mirror` bool (isteğe bağlı; yalnız `true` yazılır, `false` `bad_value`) |
| `leader` | yalnız şema 8 (ADR 0146): `pts` nokta listesi (en az iki); `height` float (m, pozitif); `rotation` float (derece, doğudan saat yönünün tersine); isteğe bağlı: `text` metin, `arrow` numaralı metin, `mask` bool, şema 30'da `arrowSize` float (aşağıda) |
| `image` | yalnız şema 24 ve yalnız belgede (ADR 0192): `p` nokta (sol alt köşe); `width`, `height` float (m); `rotation` float (radyan, doğudan saat yönünün tersine, `p` çevresinde); isteğe bağlı: `mirror` bool, `asset` metin, `file` metin, `clip` nokta listesi, `opacity` float (aşağıda) |
| `raster` | yalnız şema 29 ve yalnız belgede (ADR 0204 §2): `affine` 6 float; `width`, `height`, `bands` u32; `sample` numaralı metin; `srid` u32; `style` harita; isteğe bağlı: `asset` metin, `file` metin, şema 31'de `url` metin, `opacity` float, şema 38'de `dataset` harita (aşağıda), şema 85'te `georef` harita (aşağıda) |
| `pointcloud` | yalnız şema 31 ve yalnız belgede (ADR 0207 §3): `sources` dosya dizisi; `bounds` 6 float; `count` u64; `srid` u32; `style` harita; isteğe bağlı: `opacity` float (aşağıda) |
| `table` | yalnız şema 22 ve yalnız belgede (ADR 0184): `p` nokta (sol üst köşe); `rotation` float (derece, doğudan saat yönünün tersine); `height` float (hücrelerin yazı yüksekliği, m); `rows`, `columns` float dizisi (satırların yüksekliği yukarıdan aşağı, sütunların genişliği soldan sağa, m); `cells` metin dizisi dizisi (satır satır); isteğe bağlı: `merges` birleşik alan dizisi, `aligns` numaralı metin dizisi, `header` bool, `grid` numaralı metin, `frame` float, `textStyle` metin, `font` numaralı metin, `bold`, `italic` bool, `oblique` float, `source` harita (aşağıda) |

- **Halka** (`polygon`'un ya da parçanın deliği): `pts` nokta listesi (zorunlu), `bulges` float dizisi (isteğe bağlı), `zs` kot listesi (isteğe bağlı; yalnız şema 4 ve sonrası). Halkanın anahtarları kodlanmış sırasıyla `zs` < `pts` < `bulges`'tir.
- **Parça** (şema 5; ADR 0143): çok parçalı alanın ilk parçasının ötesindeki bir parçası. Alanın kendi `pts`, `bulges`, `holes` ve `zs`'i ilk parçadır; `parts` öbürlerini sırasıyla tutar. Parça haritası: `pts` nokta listesi (zorunlu), `bulges` float dizisi, `holes` halka dizisi, `zs` kot listesi (isteğe bağlı); alanlarının kuralları alanın kendi alanlarınınkiyle aynıdır. Anahtarları kodlanmış sırasıyla `zs` < `pts` < `holes` < `bulges`'tir.
  - Parçaların sırası anlamlıdır ve korunur. Okuyucu parçaların örtüşmesini denetlemez, deliklerin dış halkanın içinde olmasını denetlemediği gibi.
  - Yazıcı `parts`'ı verildiği gibi yazar, boş olanı da. Tek parçalı alanda alanı hiç üretmemek üreticinin işidir.
  - Şema 5–16'da yalnız `polygon` parça alır; `polyline`'da `parts` bilinmeyen alandır (`unknown_field`).
- **Çoklu çizginin parçası** (şema 17; ADR 0174): çok parçalı çoklu çizginin ilk parçasının ötesindeki bir parçası, alanın parçasıyla aynı haritadır: `pts` nokta listesi (zorunlu, en az 2 nokta; azı `bad_value`), `bulges` float dizisi, `zs` kot listesi (isteğe bağlı), şema 39'da `ms` ölçü listesi (isteğe bağlı; ADR 0224; anahtarları kodlanmış sırasıyla `ms` < `zs` < `pts` < `bulges`). `holes` yasaktır (`bad_value`: çizginin deliği olmaz). Çoklu çizginin kendi `pts`, `bulges` ve `zs`'i ilk parçadır; parçalar açıktır, sırası anlamlıdır ve korunur, birbirine değmeleri denetlenmez.
- **Noktanın parçası** (şema 17; ADR 0174): çok noktalı nesnenin ilk noktasının ötesindeki bir noktası: `p` nokta (zorunlu), `z` float (isteğe bağlı, kot). Anahtarları kodlanmış sırasıyla `p` < `z`'dir. Noktanın kendi `p` ve `z`'si ilk noktadır; öznitelikleri ve etiketi bütün noktalarındır.
- **Bağlı yazı** (şema 18; ADR 0175 §4): `labelOf` yazının etiketini yazdığı nesnenin kalıcı kimliğidir (§6.8'in biçiminde 16 bayt, sıfır değil; değilse `bad_value`), `labelScale` etiketin yazıldığı ölçeğin paydasıdır (1:N; sonlu ve sıfırdan büyük; NaN ve sonsuz `non_finite`, sıfır ve eksi `bad_value`). İkisi birlikte yazılır; yalnız biri `bad_value`'dur. Kimliğin çizimde bir nesneyi adlandırması denetlenmez: nesnesi olmayan bağ hiçbir şeyi izlemez. Anahtarların kodlanmış sırası `labelOf` < `labelScale`'dir.
- **Çok satırlı yazı** (şema 20; ADR 0182 §1): metnin satır sonları (`\n`) her şemada metnindir. `boxWidth` satırların sözcük sözcük sarıldığı genişliktir (metre; sonlu ve sıfırdan büyük; NaN ve sonsuz `non_finite`, sıfır ve eksi `bad_value`). `lineSpacing` satırların taban çizgileri arasının 5/3 yükseklik başına çarpanıdır (DXF'in 44'ü; 0,25 ile 4 arası, dışı `bad_value`; 1, alanın yokluğuyla aynı anlamdadır ve KentOS'un komutları onu yazmaz). `runs` harflerin biçimleridir: boş olmayan dizi (boş dizi `bad_value`; dilimsiz yazıda alan yazılmaz), her öğe bir harita, anahtarları kodlanmış sırasıyla `end` < `bold` < `color` < `start` < `italic` < `script` < `underline`:
  - `start`, `end` tam sayı (zorunlu, 32 bit): dilimin ilk harfi ve sonuncusunun ötesi, metnin Unicode karakter sırasıyla (kod noktası; UTF-16 değil); `start < end ≤` harf sayısı, değilse `bad_value`.
  - `bold`, `italic`, `underline` bool: yalnız `true` yazılır (`false` `bad_value`); `script` numaralı metin `super` (üst simge) ya da `sub` (alt simge); `color` metin (nesnenin rengi gibi: `#RRGGBB` ya da tema adı; boş `bad_value`). En az biri yazılır: biçimsiz dilim `bad_value`'dur.
  - Dilimler sıralı ve ayrıdır (öncekiyle örtüşen ya da ondan önce başlayan `bad_value`); aynı biçimdeki bitişik iki dilim tek dilimdir (ikisi `bad_value`): biçimlerin tek yazılışı vardır.
- **Yazının yüzü** (şema 21; ADR 0183 §2): `textStyle` izlediği stilin kimliğidir (§6.4.4; boş `bad_value`: `broken/style-face-style-empty.kcad`; stil tablosunda olmayan kimlik geçerlidir ve stilsiz sayılır). `font` yazının çizildiği yazı tipidir (bilinmeyen değer `bad_value`: `broken/style-face-font-unknown.kcad`); yazı tipi olan yazı dik çizilir, olmayan bugünkü gibi projenin yazı tipiyle. `bold`, `italic` yalnız `true` yazılır (`false` `bad_value`: `broken/style-face-bold-false.kcad`), `oblique` −85 ile 85 arası ve 0 değildir (`broken/style-face-oblique-steep.kcad`, `broken/style-face-oblique-zero.kcad`); üçü yazı tipi olmadan `bad_value`'dur (`broken/style-face-bold-without-font.kcad`). Yazının yüksekliği ve genişlik çarpanı kendi alanlarıdır; stil onları uygulanınca verir.
- **Ölçünün görünüşü** (şema 21; ADR 0183 §3): `dimStyle` izlediği stilin kimliğidir (boş `bad_value`). `arrow` `closed`, `open`, `dot`, `none`'dır, yokluğu çentiktir (bilinmeyen `bad_value`: `broken/style-look-arrow-unknown.kcad`). `arrowSize`, `extOffset`, `extBeyond`, `textGap` ölçünün `height`'ının katıdır (ok boyu sıfırdan büyük: `broken/style-look-arrow-size-zero.kcad`; öbürleri 0 ya da büyük: `broken/style-look-gap-negative.kcad`; en çok 100: `broken/style-look-gap-too-wide.kcad`); yoklukları bugünkü boylardır (çentik 0,6, ok ve nokta 1, boşluk ve aşma 0,5, değer 0,35). `textPlace` yalnız `centre` (`broken/style-look-place-unknown.kcad`), `decimals` en çok 8 (`broken/style-look-decimals-nine.kcad`), `unit` `m`, `cm`, `mm` (`broken/style-look-unit-unknown.kcad`), `prefix` ve `suffix` boş değil, en çok 32 harf, satır sonu ve denetim karakteri yok (`broken/style-look-prefix-empty.kcad`, `broken/style-look-suffix-line-break.kcad`), `font` değerin yazı tipidir.
- **Ölçünün çizgileri** (şema 30; ADR 0205 §6): `dimLineColor`, `extColor`, `textColor` ölçü çizgisinin (okları ve çentikleriyle), uzatma çizgilerinin ve değerin rengidir, `#RRGGBB` (`broken/dimension-line-colour-not-hex.kcad`); yoklukları nesnenin rengidir. `dimLineWeight`, `extWeight` kâğıttaki kalınlıktır, mm, 0 ile 100 arası (`broken/dimension-ext-weight-negative.kcad`); 0 kılcaldır, yoklukları nesnenin kalınlığıdır. `dimLineType`, `extLineType` `continuous`, `dashed`, `dashdot`, `dotted`'dır (`broken/dimension-line-type-unknown.kcad`); yoklukları sürekli çizgidir. Ölçü stilinden gelirler ve stil değişince görünüşün öbür alanları gibi izlerler (ADR 0183 §4).
- **Yay değeri** (`bulges`): DXF'teki gibi `tan(θ/4)`, saat yönünün tersi artı; `bulges[i]` `pts[i] → pts[i+1]` kenarınındır, kapalı şekilde son değer kapanış kenarınındır. Yaylar, delikler, elips ve eğri parametreleri tanım olarak saklanır; ekranda çizilen üçgen ya da kısa parçalar dosyaya girmez (`FILE-08`).
- **Köşe kotları** (şema 4; ADR 0142):
  - **Anlamı:** metre, projenin düşey datumunda; sonlu bir float, eksi olabilir (deniz altı, kazı), aralık sınırı yoktur. Hangi yükseklik olduğu (ortometrik, elipsoidal) proje ayarının işidir, dosya biçiminin değil.
  - **Çizgi:** `za` başlangıcın, `zb` bitişin kotudur, her biri kendi başına isteğe bağlıdır. Kotsuz ucun anahtarı hiç yazılmaz (§5.2); `null` yazılmaz ve okunmaz (`wrong_type`).
  - **Çoklu çizgi, alan ve delik:** `zs`, `pts` ile **aynı uzunlukta**, köşe başına bir öğedir: sonlu float ya da `null`. `null` kotsuz köşedir; 0 değildir, “kot yok” ayrı bir durumdur. Opak kısımlar (§6.7) dışında şemalı bir alanda yazılan tek `null` budur. Uzunluğu `pts`'ten farklı bir `zs` `bad_value`'dur (yolu `…/zs`).
  - **Okuma sırası:** `zs` anahtarı `pts`'ten önce geldiği için okuyucu uzunluğu haritanın sonunda, iki alanı da okuyunca denetler.
  - **Yazıcı** `zs`'i verildiği gibi yazar, hepsi `null` olan da: yazılan baytlar okununca çizimle aynı çıkmalıdır. Hiçbir köşenin kotu yoksa alanı hiç üretmemek üreticinin işidir (ADR 0142).
  - **Sonlu olmayan kot** (NaN, ±∞) hiçbir float gibi yazılamaz ve okunamaz: `non_finite` (§5.3). Kotun yerinde tam sayı ya da başka tür `wrong_type`'tır.
  - **Şema:** kot alanları şema 4'te gelir (§6.1). Nokta kendi `z`'sini önceki şemalardan beri taşır; daire, yay, elips, eğri, yardımcı çizgi, ışın, yazı, ölçü ve tarama kot almaz.
- **Köşe ölçüleri** (M, şema 39; ADR 0224 §1): rotanın köşelerindeki doğrusal referans değeridir (km, metre ya da kurumun kendi birimi; birim rotanındır, dosya söylemez). Kotların kurallarıyla aynıdır: çizginin `ma` başlangıcın, `mb` bitişin ölçüsüdür, ölçüsüz ucun anahtarı yazılmaz (`null` `wrong_type`: `broken/line-measure-null.kcad`); çoklu çizginin ve parçasının `ms`'i `pts` ile aynı uzunlukta, köşe başına sonlu float ya da `null`'dır (farklı uzunluk `bad_value`: `broken/measure-wrong-length.kcad`, `broken/part-measure-wrong-length.kcad`). Değer eksi olabilir, köşeden köşeye artması ya da azalması gerekmez (kalibrasyon atlaması, ters yönlü rota). `ms` anahtarı `zs`'ten ve `pts`'ten önce gelir. Ölçü yalnız çizgide ve çoklu çizgidedir: alanda, nokta, yay ve öbür türlerde bilinmeyen alandır.
- **NURBS eğrisi** (`nurbs`, şema 47; ADR 0259 §2): kaynak `degree`, `ctrl`, `knots` ve `weights`'tir; sayılar yazıldığı gibi saklanır. Kural `nurbs_problem`'dir (sözleşme): derece 1–11 (`broken/nurbs-degree-12.kcad`), en az derece + 1 denetim noktası, `knots` denetim noktası + derece + 1 tane (`broken/nurbs-knot-count.kcad`), sonlu (`non_finite`: `broken/nurbs-knot-nan.kcad`), azalmayan (`broken/nurbs-knots-decreasing.kcad`), ilk ve son aralığı boş olmayan, bir iç düğüm en çok derece kez (`broken/nurbs-inner-knot.kcad`); `weights` denetim noktası kadar (`broken/nurbs-weight-count.kcad`), her biri sıfırdan büyük (`broken/nurbs-weight-zero.kcad`). `closed` ve `periodic` yalnız `true` yazılır (`broken/nurbs-closed-false.kcad`); `tangents` tam iki öğedir (`broken/nurbs-tangents-three.kcad`). `fit`, `tangents` ve `fitTolerance` bilgidir, çizilen eğri denetim noktalarınındır. Anahtarların kodlanmış sırası `fit` < `ctrl` < `knots` < `closed` < `degree` < `weights` < `periodic` < `tangents` < `fitTolerance`'tır.
- **Görünüş** (şema 48; ADR 0260): `lineType`, `lineTypeScale` ve `transparency` her nesnede, `order` yalnız belgenin nesnesinde, `byLayer` yalnız bir blok tanımının nesnesinde bulunur. Değer yokluğu nesnenin yerine göre okunur: belgede katmanın, blokta yerleştirmenin değeri; `byLayer`'daki parça blokta da nesnenin kendi katmanınındır. Ortak alanların kodlanmış sırası `order` < `byLayer` < `lineType` < `transparency` < `lineTypeScale`'dir. **Maske** (şema 54; ADR 0310): `wipeout` belgenin ve blok tanımının alanında bulunur.
- **Kapalı ve genişlikli çoklu çizgi** (şema 46; ADR 0258): `closed` yalnız `true` yazılır (`false` `bad_value`: `broken/polyline-closed-false.kcad`); kapalı çizginin kapanan kenarının bükümü `bulges`'ın sonuncusudur, en az 2 köşesi olur. `widths` köşe başına bir çift, `[başlangıç, bitiş]` iki float'tır, çizim uzunluğunda (metre; yerel projenin birimi okumada ve yazmada); `pts` ile aynı uzunlukta (farklı `bad_value`: `broken/polyline-widths-count.kcad`), çift iki sayıdır (`broken/polyline-widths-three.kcad`), sayılar sonlu (`non_finite`: `broken/polyline-widths-nan.kcad`) ve sıfır ya da büyüktür (`bad_value`: `broken/polyline-widths-negative.kcad`). Açık çizginin son köşesinden kenar çıkmaz: son çift `[0, 0]`'dır (`broken/polyline-widths-open-last.kcad`); hepsi sıfır olan liste yazılmaz (`broken/polyline-widths-all-zero.kcad`). Kapalı ya da genişlikli çizgi tek parçalıdır: `parts` ile birlikte `bad_value` (`broken/polyline-closed-parts.kcad`). Genişlik kâğıdın çizgi kalınlığı (`lineWeight`) değildir; ikisi ayrı alandır. Anahtarların kodlanmış sırası `ms` < `zs` < `pts` < `parts` < `bulges` < `closed` < `widths`'tir.
- **Yerleştirme** (`insert`, şema 6; ADR 0144): tanımın nesneleri, tanımın taban noktasından `p`'ye taşınmış, `mirror` ise tanımın x ekseninde aynalanmış, `scale` ile ölçeklenmiş ve `rotation` kadar döndürülmüş hâliyle çizilir. Dönüşüm benzerliktir; şekiller türlerini korur. Anahtarları kodlanmış sırasıyla `p` < `block` < `scale` < `mirror` < `rotation`'dır (ortak alanlarla birlikte sıralanır). Tanımın öznitelik tanımlarının değerleri yerleştirmenin `attrs`'ındadır.
- **Eğri boyunca yazı** (şema 25; ADR 0196 §1): `path` yazının harflerinin üstünde durduğu eğridir, yazının kendi çerçevesinde (başlangıcı `p`, x ekseni `rotation` doğrultusunda, y ekseni ona dik ve solda; metre): `pts` nokta listesi `p`'den sonraki köşelerdir (ilk köşe `p`'nin kendisidir, yazılmaz), isteğe bağlı `bulges` float listesi her kenarın kavisidir (kenar i, köşe i'den i + 1'e; DXF'in tan(θ/4)'ü, saat yönünün tersi artı; yokluğu bütün kenarlar düz). Başka alan `unknown_field` (`broken/text-path-unknown-field.kcad`), `pts`'siz harita `missing_field`'dır (`broken/text-path-without-pts.kcad`). `bad_value`: köşesi yok (`broken/text-path-empty.kcad`), kavis sayısı köşe sayısından farklı (`broken/text-path-bulges-count.kcad`), bütün köşeleri `p`'de (uzunluğu sıfır; `broken/text-path-zero-length.kcad`), yazı tek satır değil: satır sonu, `boxWidth` ya da `lineSpacing` (`broken/text-path-line-break.kcad`, `broken/text-path-box.kcad`), yazı bir nesneye bağlı (`labelOf`, `broken/text-path-linked.kcad`). Sonlu olmayan float `non_finite`'tir. Harflerin eğri üstündeki yeri çizimin işidir, dosyanınki değil.
- **Yazı ekleri** (şema 7; ADR 0145):
  - **`align`**: `p`'nin yazının hangi noktası olduğu. Değerler: `baselineCenter`, `baselineRight`, `bottomLeft`, `bottomCenter`, `bottomRight`, `middleLeft`, `middleCenter`, `middleRight`, `topLeft`, `topCenter`, `topRight`. Yatayda sol, orta, sağ; düşeyde taban çizgisi, alt (taban çizgisinin 0,2 yükseklik altı), orta (yarım yükseklik üstü), üst (bir yükseklik üstü). Alan yoksa `p` taban çizgisinin soludur; bu bir değer değildir, `baselineLeft` bilinmeyen değerdir (`bad_value`). Başka bilinmeyen değer de `bad_value`'dur.
  - **`widthFactor`**: harflerin eni bununla çarpılır, yükseklik değişmez. `0`'dan büyük, en çok `100`; değilse `bad_value`, sonlu değilse `non_finite`. Alan yoksa 1'dir; yazıcı verileni yazar, 1'i üretmemek üreticinin işidir.
  - **`mask`**: yazının kutusu yazıdan önce çizim alanının zemin rengiyle doldurulur. Yalnız `true` yazılır; `false` `bad_value`'dur.
  - Yazının anahtarları kodlanmış sırasıyla `p` < `mask` < `text` < `align` < `height` < `rotation` < `widthFactor`'dır (ortak alanlarla birlikte sıralanır).
- **Kılavuz** (`leader`, şema 8; ADR 0146): ok başı, kırık çizgi, kol ve not tek nesnedir.
  - **`pts`**: köşeler; ilki okun ucu, sonuncusu kolun başladığı yer. İkiden az köşe `bad_value`'dur.
  - **`text`**: tek satırlık not. Yoksa kılavuz yalnız oktur: kol ve not yoktur. Boş metin `bad_value`'dur; notsuzluk alanın yokluğudur.
  - **`height`**: notun yüksekliği, metre. Ok başı ve kol bundan ölçülür (ADR 0146 §2). 0 ya da eksi `bad_value`, sonlu değilse `non_finite`.
  - **`rotation`**: notun ve kolun doğrultusu, derece (yazınınki gibi).
  - **`arrow`**: ok başı. Değerler: `open` (açık ok), `dot` (dolu nokta), `none` (ok başı yok); şema 30'da DXF'in öbür ok blokları (ADR 0205 §7): `closed` (boş üçgen), `open30` (ince açık ok), `open90` (dik açık ok), `dotSmall` (küçük nokta), `dotBlank` (boş nokta), `oblique` (eğik çizgi), `archTick` (mimari çentik), `boxFilled` (dolu kare), `boxBlank` (boş kare), `datumFilled` (dayanak üçgeni). Alan yoksa dolu üçgendir; bu bir değer değildir, `filled` bilinmeyen değerdir (`bad_value`, `broken/leader-arrow-unknown.kcad`).
  - **`arrowSize`** (şema 30; ADR 0205 §7): ok başının boyu, notun `height`'ının katı, 0,1 ile 10 arası (`broken/leader-arrow-size-too-small.kcad`, `broken/leader-arrow-size-too-big.kcad`); yokluğu 1'dir.
  - **`mask`**: notun kutusu nottan önce çizim alanının zemin rengiyle doldurulur (yazınınki gibi). Yalnız `true` yazılır; `false` `bad_value`'dur.
  - Kılavuzun anahtarları kodlanmış sırasıyla `pts` < `mask` < `text` < `arrow` < `height` < `rotation` < `arrowSize`'dır (ortak alanlarla birlikte sıralanır). Kılavuz kot almaz.
- **Yeni ölçüler** (`dimension`, şema 9; ADR 0147). Alanların türe göre anlamı ADR 0147 §1'in tablosundadır:
  - **`ordinate`** (koordinat): `a` nokta, `b` çizginin ucu; `angle` 0 (Y, noktanın doğusu) ya da 90 (X, kuzeyi), yoksa 0. Başka bir `angle` `bad_value`'dur.
  - **`arcLength`** (yay uzunluğu): `c` yayın merkezi, `a`'dan `b`'ye saat yönünün tersine yay; `offset` ölçü yayının yaydan uzaklığı. `c` yoksa `missing_field`.
  - **`jogged`** (kırıklı yarıçap): `a` gerçek merkez, `b` yayın üstünde, `c` çizginin başladığı gösterilen merkez, `offset` kırığın `c`'den uzaklığı. `c` yoksa `missing_field`.
  - **`azimuth`** (semt): `a`'dan `b`'ye doğrultu; `offset` yazının kenardan işaretli uzaklığı.
  - **`slope`** (eğim): `a` ile `b` arasındaki eğim; `za` ve `zb` iki noktanın kotu, metre, ikisi de zorunlu (`missing_field`). Başka bir türde `za` ya da `zb` `bad_value`'dur.
  - **`mask`**: ölçünün değeri çizim alanının zemin rengiyle doldurulan kutusunun üstünde çizilir, her türde. Yalnız `true` yazılır; `false` `bad_value`'dur.
  - Ölçünün anahtarları kodlanmış sırasıyla `a` < `b` < `c` < `za` < `zb` < `mask` < `refs` < `text` < `angle` < `style` < `height` < `offset`'tir (ortak alanlarla birlikte sıralanır).
- **Ölçünün başvuruları** (`refs`, şema 43; ADR 0249 §1, §4): ölçünün `a`, `b` ve `c` noktalarının izlediği nesne yerleri; başvurusu olmayan nokta serbesttir. Yalnız belgenin ölçüsünde (`broken/dimension-refs-in-block.kcad`).
  - **`refs`** harita: isteğe bağlı `a`, `b`, `c`, her biri bir başvuru; şema 60'ta isteğe bağlı `rule` numaralı metin (`curve`, `edges`; ADR 0320 §1: yer anılmayan noktaların nasıl izlediği; başka ad `bad_value`, `broken/dimension-rule-unknown.kcad`; şema 59 ve öncesinde `unknown_field`, `broken/dimension-rule-in-schema-59.kcad`). Başvurusu olmayan noktanın anahtarı yazılmaz; hiç başvuru yoksa alanın kendisi yazılmaz, boş harita `bad_value`'dur (`broken/dimension-refs-empty.kcad`). Başka anahtar `unknown_field`'dır (`broken/dimension-refs-unknown-field.kcad`). Anahtarların sırası `a` < `b` < `c` < `rule`.
  - **Başvuru** harita: `uid` nesnenin kalıcı kimliği (§6.8'in biçiminde, 16 bayt; sıfır kimlik `bad_value`: `broken/dimension-refs-zero-uid.kcad`; kimliğin çizimde bir nesneyi adlandırması denetlenmez), `place` yer haritası, isteğe bağlı `broken` metin: başvurunun koptuğu neden, `object_gone`, `kind_changed`, `no_such_place`, `vertex_gone`, `ambiguous`'tan, şema 51'de `piece_gone`'dan biri (başkası `bad_value`: `broken/dimension-refs-unknown-broken.kcad`); kopmamış başvuruda yazılmaz. Şema 51'de isteğe bağlı `path` işaretsiz tam sayı dizisi: `uid` bir yerleştirmeyken yerin bulunduğu parçanın yolu, her sayı o düzeydeki tanımın `entities`'indeki sıra (ADR 0263 §3); 1 ile 16 öğe (boş `bad_value`: `broken/dimension-refs-path-empty.kcad`; 16'dan uzun `bad_value`: `dimension-refs-path-deep.kcad`), nesnenin kendisi için yazılmaz. Kopan noktanın koordinatları ölçünün `a`, `b`, `c`'sinde kalır. Anahtarların sırası `uid` < `path` < `place` < `broken`.
  - **Yer** harita: `kind` metin ve türün sayıları, işaretsiz tam sayı, en çok 10 000 000 (`SUBREF_INDEX_LIMIT`; değilse `bad_value`): `node` (nokta; `part`: 0 noktanın kendisi, `k` `k`'ıncı ek noktası), `start`, `end` (çizginin, yayın, elips yayının başı ve sonu), `center` (dairenin, yayın, elipsin merkezi) sayısız; `vertex` (çoklu çizginin, alanın köşesi) ve `mid` (kenarın ortası; çizgide üçü de 0) `part`, `ring` (0 dış halka, `h` `h`'ıncı delik), `index`; şema 51'de `along` (kenar ya da eğri boyunca yer; ADR 0263 §1) `part`, `ring`, `index` ve `t` float, 0 ile 1 arasında (değilse `bad_value`: `broken/dimension-refs-along-t-above-one.kcad`). Bilinmeyen tür `bad_value`'dur (`broken/dimension-refs-unknown-kind.kcad`); türün almadığı bir sayı `unknown_field`, aldığı sayının yokluğu `missing_field`'dır. Anahtarların sırası `t` < `kind` < `part` < `ring` < `index`.
- **Tablo** (`table`, şema 22; ADR 0184): satırlar ve sütunlar, sol üst köşesinden asılı, onunla döner; hücreler tek satırdır.
  - **Boyutlar:** `height`, her satırın yüksekliği ve her sütunun genişliği sonlu, sıfırdan büyük ve en çok 10⁶ m'dir; en az 1, en çok 10 000 satır, en az 1, en çok 100 sütun, en çok 100 000 hücre (değilse `bad_value`; sonlu olmayan float `non_finite`).
  - **`cells`:** `rows` kadar satır, her satırda `columns` kadar metin (`broken/table-cells-short.kcad`); boş metin boş hücredir. Hücrede satır sonu ya da denetim karakteri (Unicode `Cc`) yoktur, en çok 1000 harf (`broken/table-cell-line-break.kcad`). Bunlar `bad_value`'dur.
  - **`merges`:** birleşik alanlar: her öğe `row`, `col`, `rows`, `cols` tam sayılı (32 bit) bir harita; alan tablonun içindedir ve birden çok hücredir (`broken/table-merge-outside.kcad`), öncekilerle örtüşmez; sol üst hücresi dışındaki hücreleri boştur: alanın yazısı sol üst hücresindedir (`broken/table-merge-hides-words.kcad`). Boş dizi yazılmaz (`broken/table-merges-empty.kcad`). Hepsi `bad_value`.
  - **`aligns`:** sütun başına `left`, `center` ya da `right`; sütun sayısı kadar (`broken/table-aligns-short.kcad`). Yokluğu hepsinin sola dayalıdır.
  - **`header`:** ilk satır başlıktır: kalın ve ortalı çizilir. Yalnız `true` yazılır (`false` `bad_value`: `broken/table-header-false.kcad`).
  - **`grid`:** çizilen çizgiler: `outer` yalnız dış çizgi, `rows` dış çizgi ve satırlar arası, `none` hiçbiri. Yokluğu hepsidir; bu bir değer değildir, `all` bilinmeyen değerdir (`broken/table-grid-all.kcad`). Bir birleşik alanın içindeki çizgiler çizilmez.
  - **`frame`:** kalın çerçeve: dış çizgi bu genişlikte, tablonun içine doğru dolu bir bant olarak çizilir (m). Sıfırdan büyük ve tablonun eninin ve boyunun yarısından küçüktür (`broken/table-frame-too-wide.kcad`); `grid` `none` iken çizilmez.
  - **Yüz:** `textStyle`, `font`, `bold`, `italic`, `oblique` yazınınkilerdir (şema 21'in kuralları; kalın, eğik ve yatık yazı tipiyle olur: `broken/table-bold-without-font.kcad`). Hücreler dik çizilir; yazı tipi yoksa projeninkiyle.
  - **`source`:** satırların geldiği yer (Tabloyu güncelle): `kind` `coordinates`, `areas` ya da `attributes` ise `objects` en az 1, en çok 100 000 kimliklik dizi (§6.8'in biçiminde; sıfır kimlik `bad_value`: `broken/table-source-nil.kcad`; kimliklerin çizimde bir nesneyi adlandırması denetlenmez); `file` ise `name` boş olmayan metin ve isteğe bağlı `sheet` (boş değil). Bir türün öbürünün alanları `bad_value`'dur (`broken/table-source-file-objects.kcad`). Anahtarların kodlanmış sırası `kind` < `name` < `sheet` < `objects`'tir.
  - Tablonun anahtarları kodlanmış sırasıyla `p` < `bold` < `font` < `grid` < `rows` < `cells` < `frame` < `aligns` < `header` < `height` < `italic` < `merges` < `source` < `columns` < `oblique` < `rotation` < `textStyle`'dır (ortak alanlarla birlikte sıralanır); birleşik alanınki `col` < `row` < `cols` < `rows`'tur. Tablo kot almaz.
- **Tarama ekleri** (`hatch`, şema 23; ADR 0186). `pattern`'in alanları türüne göredir; ilk üç tür (`solid`, `lines`, `cross`) yalnız `type`, `angle` ve `spacing` alır ve eskisi gibi okunur:
  - **`pattern`** (çizgi aileli desen): `name` boş olmayan (yalnız boşluk değil), en çok 64 harflik metin (kitaplığın ya da dosyanın adı: `ANSI31`); `scale` desen biriminin metresi, sıfırdan büyük, en çok 10⁶; `lines` en az 1, en çok 64 aile. Aile: `angle` float (derece, desenin dönüşünden önce), `origin` ve `offset` nokta biçiminde iki float (`[x, y]`; `offset` bir sonraki çizginin çizgi boyunca kayması ve çizgiye dik uzaklığı, çizginin kendi doğrultusunda; dik uzaklık 0 olamaz: `broken/hatch-pattern-lines-apart-zero.kcad`), isteğe bağlı `dashes` float dizisi (artı çizilir, eksi boşluk, 0 nokta; en çok 16, hepsi 0 olamaz; boş dizi yazılmaz: `broken/hatch-pattern-dashes-empty.kcad`; yokluğu bütün çizgidir). Sayıların mutlak değeri en çok 10⁶'dır. `angle` desenin dönüşüdür; `spacing` 1 yazılır ve okunmaz. Ailenin anahtarları kodlanmış sırasıyla `angle` < `dashes` < `offset` < `origin`'dir.
  - **`gradient`** (degrade): `gradient` harita zorunludur: `shape` (`linear`, `cylinder`, `spherical`), `color2` `#RRGGBB` metin (`broken/hatch-gradient-colour-name.kcad`), `inverted` bool, yalnız `true` yazılır (`false` `bad_value`: `broken/hatch-gradient-inverted-false.kcad`). İlk renk taramanın rengidir; `angle` degradenin doğrultusudur; `spacing` 1 yazılır ve okunmaz. Anahtarların kodlanmış sırası `shape` < `color2` < `inverted`'dır.
  - Bir türün öbürünün alanları `bad_value`'dur (`broken/hatch-lines-with-name.kcad`); bu denetimler ürün komutlarınınkidir (`HatchPattern::problem`). Desenin anahtarları kodlanmış sırasıyla `name` < `type` < `angle` < `lines` < `scale` < `spacing` < `gradient`'tir.
  - **`assoc`** (taramanın izlediği nesneler, yalnız belgede): `outer` kapalı nesnenin kalıcı kimliği (§6.8'in biçiminde), isteğe bağlı `islands` ve `cutouts` kimlik dizileri (adalar; boş bırakılan yazılar ve yerleştirmeler; boş dizi yazılmaz: `broken/hatch-assoc-islands-empty.kcad`), `seed` nokta (tohum, sonlu). Bir kimlik iki kez geçmez (`broken/hatch-assoc-twice.kcad`), en çok 100 000 nesne; sıfır kimlik `bad_value`'dur; kimliklerin çizimde bir nesneyi adlandırması denetlenmez. Anahtarların kodlanmış sırası `seed` < `outer` < `cutouts` < `islands`'dır.
  - Taramanın anahtarları kodlanmış sırasıyla `ring` < `assoc` < `holes` < `pattern`'dir (ortak alanlarla birlikte sıralanır).
- **Resim** (`image`, şema 24; ADR 0192): bir PNG ya da JPEG, sol alt köşesinden, genişliği ve yüksekliğiyle yerleşir, köşesi çevresinde döner.
  - **Boyut:** `width` ve `height` sıfırdan büyük, en çok 10⁷ m'dir (`broken/image-width-zero.kcad`); sonlu olmayan float `non_finite`'tir.
  - **Kaynak:** ya `asset` (projenin stillerindeki PNG ya da JPEG öğenin kimliği: **gömülü**) ya `file` (dosyanın yolu, mutlak ya da çizim dosyasının klasörüne göre: **bağlı**), ikisinden yalnız biri; ikisi birden (`broken/image-two-sources.kcad`) ya da hiçbiri (`broken/image-no-source.kcad`) `bad_value`'dur, boş ya da yalnız boşluk olan metin yok sayılır. `file` en çok 4096 harftir, denetim karakteri (Unicode `Cc`) içermez (`broken/image-file-line-break.kcad`). `asset`'in stillerde bir öğeyi adlandırması denetlenmez (stiller opaktır, §6.7): bulunamayan resim yerine açık gri çizilir.
  - **`mirror`:** resim kendi x ekseninde ters (Aynala'nın sonucu, blok yerleştirmesinin aynası gibi); yalnız `true` yazılır (`false` `bad_value`: `broken/image-mirror-false.kcad`).
  - **`clip`:** kırpma sınırı, resmin kendi kesirleriyle (sol alt 0,0, sağ üst 1,1; aynalı resimde de resmin kendisininkiyle): en az 3, en çok 10 000 köşe, her köşe 0 ile 1 arasında (`broken/image-clip-outside.kcad`, `broken/image-clip-two-corners.kcad`). Yokluğu bütün resimdir. Okuyucu halkanın yönünü ve kendini kesmesini denetlemez; KentOS'un araçları onu saat yönünün tersine, en alttaki (eşitse en soldaki) köşesinden yazar.
  - **`opacity`:** donukluk 0,1 ile 1 arası (`broken/image-opacity-low.kcad`); yokluğu 1'dir.
  - Bunlar ürün komutlarının denetimleridir (`ImageFields::problem`). Resmin anahtarları kodlanmış sırasıyla `p` < `clip` < `file` < `asset` < `width` < `height` < `mirror` < `opacity` < `rotation`'dır (ortak alanlarla birlikte sıralanır). Resim kot almaz.
- **Raster** (`raster`, şema 29; ADR 0204): bir ortofoto, taranmış pafta ya da yükseklik modeli; pikselleri dosyasında, yalnız yeri ve görünüşü belgede.
  - **`affine`:** altı float `[x₀, a, b, y₀, c, d]`: sütun i ve satır j (piksel köşeleri; sol üst 0, 0) x = x₀ + a·i + b·j, y = y₀ + c·i + d·j'dedir. Altıdan başka sayı (`broken/raster-affine-five.kcad`) ve tersinmeyen dönüşüm (a·d − b·c sıfır, `broken/raster-affine-flat.kcad`) `bad_value`'dur.
  - **Boyut:** `width`, `height` 1 ile 4 000 000 piksel (`broken/raster-width-zero.kcad`), `bands` 1 ile 255 arası; `sample` `u8`, `i8`, `u16`, `i16`, `u32`, `i32`, `f32` ya da `f64` (`broken/raster-sample-unknown.kcad`). `srid` dosyanın sistemidir (0: dosya söylemiyordu, kullanıcı projeninkini onayladı).
  - **Kaynak:** resminki gibi ya `asset` (projenin stillerindeki öğe: **gömülü**) ya `file` (dosyanın yolu: **bağlı**), şema 31'de ya da `url` (HTTP ya da HTTPS adresi, parça parça okunur: **adres**; ADR 0207 §1), yalnız biri (`broken/raster-two-sources.kcad`, `broken/raster-no-source.kcad`, `broken/raster-url-and-file.kcad`); `file` ve `url` en çok 4096 harf, denetim karakteri içermez; `url` `http://` ya da `https://` ile başlar (`broken/raster-url-ftp.kcad`). `asset`'in bir öğeyi adlandırması denetlenmez.
  - **`style`** (görünüş, ADR 0204 §4): `render` numaralı metin (`rgb`, `gray`, `palette`, `ramp`, `hillshade`, `rampShade`) ve `bands` u32 dizisi (1'den; `rgb` üç ya da dört, öbürleri bir: `broken/raster-rgb-two-bands.kcad`; rasterin bantlarından biri: `broken/raster-band-missing.kcad`) zorunlu; isteğe bağlı `stretch` (`minMax`, `percent`, `manual`; gerdirmesizlik alanın yokluğudur, `none` yazılmaz: `broken/raster-stretch-none.kcad`), `min`, `max` float (`manual`'da ikisi birden, en küçük en büyükten küçük: `broken/raster-manual-upside-down.kcad`), `ramp` metin (`Gri`, `Arazi`, `Spektral`, `Viridis`, `Mavi-kırmızı`, `Sıcaklık`: `broken/raster-ramp-unknown.kcad`), `invert` bool (yalnız `true`: `broken/raster-invert-false.kcad`), `azimuth` (0–360), `altitude` (0–90), `zFactor` (0'dan büyük) float (`broken/raster-light-below.kcad`), `nodata` float, `resampling` (`nearest`; çift doğrusal alanın yokluğudur, `bilinear` yazılmaz: `broken/raster-bilinear-written.kcad`), şema 38'de `edges` metin (mesh'in çizgilerinin rengi `#RRGGBB`: `broken/edges-not-a-colour.kcad`; yalnız mesh'i gösteren rasterde: `broken/edges-without-mesh.kcad`). Görünüşün anahtarları kodlanmış sırasıyla `max` < `min` < `ramp` < `bands` < `edges` < `invert` < `nodata` < `render` < `azimuth` < `stretch` < `zFactor` < `altitude` < `resampling`'dir.
  - **`opacity`:** donukluk 0,1 ile 1 arası (`broken/raster-opacity-low.kcad`); yokluğu 1'dir.
  - **`dataset`** (şema 37; ADR 0243 §6): rasterin gösterdiği NetCDF değişkeni ve dilimi; harita: `variable` metin zorunlu (değişkenin adı; vektörde x bileşeni), isteğe bağlı `vector` metin (y bileşeni: büyüklük gösterilir), `mesh` metin (UGRID ağının topoloji değişkeni; yokluğu CF ızgarası), `dims` dizi (dilim boyutları dosyadaki sırasıyla; boş liste yazılmaz: `broken/dataset-dims-empty.kcad`), `followTime` bool (yalnız `true`: `broken/dataset-follow-false.kcad`; zaman boyutu ister: `broken/dataset-follow-without-time.kcad`). Boyut haritadır: `name` metin, `index` u32 (gösterilen değer; değerlerin içinde: `broken/dataset-index-out.kcad`), `values` float dizisi (1–100 000 sonlu değer; zamanda ana zamanlar, 1970'ten milisaniye), isteğe bağlı `time` bool (yalnız `true`; en çok bir boyutta: `broken/dataset-two-times.kcad`; değerleri azalmaz: `broken/dataset-time-falling.kcad`) ve `units` metin. Adlar 1–256 harf, denetim karakteri içermez (`broken/dataset-variable-empty.kcad`); en çok 8 boyut. Veri setli rasterin bandı 1'dir (`broken/dataset-three-bands.kcad`). Anahtarların kodlanmış sırası `dims` < `mesh` < `vector` < `variable` < `followTime`, boyutunkiler `name` < `time` < `index` < `units` < `values`'dir.
  - **`georef`** (şema 88; ADR 0518 §1): rasterin nasıl oturtulduğu, sözleşmenin `RasterGeoref`'inin JSON'u, yazıcının biçiminde (varsayılan yazılmaz, tam sayı yerine kesirli sayı yazılmaz: değilse `bad_value`, `broken/georef-default-written.kcad`; bilinmeyen anahtar `unknown_field`, `broken/georef-unknown-field.kcad`). `method` numaralı metin (`helmert`, `affine`, `projective`, `poly2`, `poly3`, `thinPlate`); `points` dizi (1–1000 nokta: `pixel` ve `target` iki float, isteğe bağlı `name` metin, `check` ve `off` yalnız `true`, ikisi birden olmaz: `broken/georef-check-off.kcad`); kontrol noktaları (denetim ve kullanılmayan dışında) yöntemin en azı kadar (`broken/georef-too-few.kcad`); isteğe bağlı `srid` u32 (hedeflerin sistemi, projeninki değilse; 0 olmaz); şema 100'de isteğe bağlı `crs` metin (hedeflerin sistemi EPSG kodu değilse tanımı: verildiği gibi WKT ya da PROJ dizesi, en çok 16 KB, boş olmaz, `srid` ile birlikte olmaz); `source` harita (`width`, `height` u32; `asset`, `file`, `url` metinlerinden yalnız biri; isteğe bağlı `digest` 64 küçük onaltılık hane); isteğe bağlı `m0`, `checkRmse`, `checkMax` float (eksi değil; denetim noktası varken ikisi birlikte, yokken hiçbiri: `broken/georef-check-without-checks.kcad`); `output` harita yalnız yeniden örnekleyen yöntemlerde ve onlarda zorunlu (`broken/georef-output-on-affine.kcad`): `affine` 6 float (`[x₀, s, 0, y₀, 0, −s]`), `width`, `height` u32, `pixel` float (s), isteğe bağlı `resampling` (yalnız `nearest`) ve `digest`. Çıktı ızgarası rasterin `affine`, `width` ve `height`'ı, çıktısız kaydın kaynağının boyu rasterin boyudur (`broken/georef-grid-misfit.kcad`). Veri setli raster kayıt taşımaz.
  - Bunlar ürün komutlarının denetimleridir (`RasterFields::problem`, `RasterStyle::problem`). Rasterin anahtarları kodlanmış sırasıyla `url` < `file` < `srid` < `asset` < `bands` < `style` < `width` < `affine` < `height` < `sample` < `opacity`'dir (ortak alanlarla birlikte sıralanır). Raster kot almaz.
- **Nokta bulutu** (`pointcloud`, şema 31; ADR 0207): bir ya da birden çok LAS, LAZ, COPC ya da XYZ dosyası (birden çoksa **sanal bulut**); noktaları dosyalarında, belgede yalnız nerede oldukları, ne tuttukları ve nasıl gösterildikleri.
  - **`sources`:** 1 ile 4096 dosya (`broken/pointcloud-no-files.kcad`). Her dosya bir haritadır: kaynağı ya `asset` (projenin stillerindeki öğe: **gömülü**) ya `file` (yolu, mutlak ya da çizimin klasörüne göre: **bağlı**) ya `url` (HTTP ya da HTTPS adresi: **adres**), yalnız biri (`broken/pointcloud-two-sources.kcad`, `broken/pointcloud-no-source.kcad`); `file` ve `url` en çok 4096 harf, denetim karakteri içermez, `url` `http://` ya da `https://` ile başlar (`broken/pointcloud-url-ftp.kcad`). `format` numaralı metin (`las`, `laz`, `copc`, `xyz`; `broken/pointcloud-format-unknown.kcad`), `count` u64 (başlığın dediği nokta sayısı), `bounds` 6 float `[x₁, y₁, z₁, x₂, y₂, z₂]` (başlığın dediği kapsam; her eksende en küçük en büyükten büyük değil: `broken/pointcloud-bounds-upside-down.kcad`; altıdan başka sayı: `broken/pointcloud-bounds-five.kcad`). Dosyanın anahtarları kodlanmış sırasıyla `url` < `file` < `asset` < `count` < `bounds` < `format`'tır.
  - **`bounds`, `count`:** dosyaların birlikte kapsamı ve nokta sayısı; sayı dosyalarınkinin toplamıdır (`broken/pointcloud-count-not-sum.kcad`). `srid` dosyaların sistemidir (0: dosyalar söylemiyordu, kullanıcı projeninkini onayladı).
  - **`style`** (görünüş, ADR 0207 §5): `render` numaralı metin (`rgb`, `classification`, `elevation`, `intensity`, `returns`, `single`) ve `size` float (0,5 ile 32: `broken/pointcloud-size-zero.kcad`) zorunlu; isteğe bağlı `ramp` metin (rasterin rampalarından biri; yokluğu `Arazi`), `invert` bool (yalnız `true`: `broken/pointcloud-invert-false.kcad`), `min`, `max` float (ikisi birden, en küçük en büyükten küçük; `elevation` ve `intensity`'de zorunlu: `broken/pointcloud-ramp-without-range.kcad`), `hidden` u8 dizisi (çizilmeyen sınıflar, küçükten büyüğe ve birer kez: `broken/pointcloud-hidden-unsorted.kcad`; boş liste yazılmaz: `broken/pointcloud-hidden-empty.kcad`), `rgb8` bool (renkler 16 bitlik alanlarda 0–255 ise; yalnız `true`), `sizeUnit` (`m`: boy zeminde metre; piksel alanın yokluğudur, `px` yazılmaz: `broken/pointcloud-px-written.kcad`), `shape` (`square`; yuvarlak alanın yokluğudur, `round` yazılmaz: `broken/pointcloud-round-written.kcad`). Görünüşün anahtarları kodlanmış sırasıyla `max` < `min` < `ramp` < `rgb8` < `size` < `shape` < `hidden` < `invert` < `render` < `sizeUnit`'tir.
  - **`opacity`:** donukluk 0,1 ile 1 arası (`broken/pointcloud-opacity-low.kcad`); yokluğu 1'dir.
  - Bunlar ürün komutlarının denetimleridir (`PointCloudFields::problem`, `PointCloudStyle::problem`). Bulutun anahtarları kodlanmış sırasıyla `srid` < `count` < `style` < `bounds` < `opacity` < `sources`'tır (ortak alanlarla birlikte sıralanır). Bulut kot almaz; taşınmaz, döndürülmez, ölçeklenmez (noktaları dosyasındadır).
- Dış başvuru, yüzey ve katı gibi yeni türler ileride şemaya ya da zorunlu bir uzantıya eklenir; eski okuyucu onları tanımadığını söyler.

### 6.7 Proje stilleri ve opak değerler

`styles` harita: `items` (dizi, evet) ve `categories` (dizi, evet). Öğeleri ve katman stilinin `renderer`'ı **opak değerlerdir**: stil motorunun kendi yapısıdır, dosya biçimi onları yorumlamaz, olduğu gibi taşır (sözleşme ADR 0002). Opak değer JSON'la gösterilebilen bir CBOR değeridir:

| JSON | CBOR |
|---|---|
| `null` | `F6` |
| `true`, `false` | `F5`, `F4` |
| tam sayı (−2⁶³ … 2⁶⁴−1) | ana tür 0 ya da 1; aralık dışı `bad_value` |
| diğer sayılar | `FB` binary64 |
| metin | ana tür 3 |
| dizi | ana tür 4 |
| nesne | ana tür 5; anahtarlar metin ve kodlanmış sırasıyla |

- Opak kısımda **tam sayı ile float ayrıdır**: `2` ve `2.0` farklı değerlerdir ve farklı baytlara kodlanır. Bayt dizgisi opak kısımda bulunamaz (`wrong_type`).
- Opak kısımlar da profilin bütün kurallarına (sıra, derinlik, sınırlar) uyar.

### 6.8 Kimlikler ve göç kaynağı

- **`uid`**: her nesnenin kalıcı kimliği (ADR 0014). Yeni nesnede UUIDv7, v1'den göçte UUIDv5; okuyucu sürüme bakmaz. Bir dosyada **benzersizdir** (`duplicate_uid`) ve boş olamaz. Kaydetme ve açma kimliği değiştirmez; düzenleme korur, yeni nesne yeni kimlik alır.
- **`projectId`**: projenin kalıcı kimliği, varsa. v1 dosyasından göçte `UUIDv5(ad_alanı, "project")` (ADR 0014), v2 dosyasından okunanda dosyadaki değer. 2.0'da yeni bir proje kimlik almaz.
- **`migratedFrom`**: çizim bir v1 dosyasından açılıp v2 olarak kaydedildiyse göçün kaynağı. Sonraki kayıtlarda da korunur; kimliklerin nereden geldiğini söyler.

| Anahtar | Tür | Değer |
|---|---|---|
| `format` | metin | `"kentos.document"` |
| `version` | tam sayı | `1` |
| `sourceSha256` | özet | v1 dosyasının kanonik metninin SHA-256'sı (ADR 0014, dilim 2): v1 kimliklerinin ad alanı bundan türer |

2.0'da tanımlı tek göç v1'den olduğu için başka `format` ve `version` değerleri `bad_value`'dur. Nesnelerin eski yerel kimlikleri ayrıca yazılmaz: aynı v1 dosyasından türetilen kimlikler zaten dosyadaki `uid`'lerdir.

### 6.9 Bloklar

**Şema 160 (ADR 0863):** ortak kapsam varsa `dynamic.typeParameters`
ve `dynamic.typeValues` yazılır. İlki tekrarsız tam skaler parametre
adları, ikincisi tam aynı adlarla mevcut tipli `ParamValue` değerleridir.
Lookup adı saklanmaz; bütün satır hedefleri aynı kapsamda olmalıdır.
Ortak değerler mevcut değer/rule denetiminden geçer ve yerleştirme
`parameters` haritasında tekrar saklanamaz. Alanlar dinamik bölümün mevcut
kanonik opaque JSON/CBOR temsiliyle yazılır; nokta `{x,y}` biçimindedir.
159 veya daha eski şemada iki alan `unknown_field`; hatalı kapsam/değer
`bad_value` olur. İki alan yoksa eski şema ve baytlar aynen korunur.
Fixture: `block-type-values.kcad`, iç içe kullanım dahil.

**Şema 159 (ADR 0858):** `dynamic.parameterGroups` doluysa yazıcı 159
seçer. Dinamik bölümün mevcut kanonik JSON metnine sıralı
`[{"name": "Kanat", "parameters": ["Yön", "Genişlik"]}]` eklenir.
Boş metadata yazılmaz; grup adı 1–64 Unicode karakter, kırpılmış ve denetim
karaktersizdir. Grup adları mevcut Türkçe ad karşılaştırmasıyla benzersizdir.
Her dolu grubun üyeleri tanımdaki tam parametre adlarıdır; bir parametre en
fazla bir gruptadır. Grup/üye sayıları `MAX_DYNAMIC_ITEMS` ile sınırlıdır.
Grup ve üye sırası yalnız özellik panelini düzenler; hesaplama dizilerinin
sırasını ve yerleştirme değerlerini değiştirmez. 158 veya daha eski şemada
alan `unknown_field`, geçersiz/boş metadata `bad_value` olur. Metadata yoksa
eski en küçük şema ve baytlar korunur. Fixture: `block-parameter-groups.kcad`.

**Şema 158 (ADR 0856):** `card.publication` varsa yazıcı 158 seçer. Bu
isteğe bağlı harita `release` (uint32, en az 1), `familyId` ve `typeId` (16 bayt UUID,
sıfır olamaz), `typeName` (1–128 Unicode skaler, başında/sonunda boşluk ve
kontrol karakteri yok) taşır. Harita anahtarları kanonik CBOR sırasındadır:
`typeId`, `release`, `familyId`, `typeName`. Bilinmeyen/eksik alan reddedilir; önceki
şemada `publication` bilinmeyen alandır. Kartın var olan `version` yerel
çizim değişikliği sayacıdır; `release` ile birbirine dönüştürülmez. Metaveri
yoksa önceki en küçük şema ve baytlar korunur. Bu kimlik bir imza, çevrimiçi
yayın veya kendiliğinden güncelleme izni değildir.


Şema 6'da belgenin `blocks` alanı blok tanımlarının dizisidir (ADR 0144). Her tanım bir haritadır (anahtarlar kodlanmış sırasıyla):

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `id` | kimlik | evet | tanımın kalıcı kimliği; yerleştirmeler onu gösterir |
| `base` | nokta | evet | taban noktası, tanımın kendi koordinatlarında |
| `name` | metin | evet | tanımın adı |
| `entities` | dizi: nesne (§6.6) | evet | tanımın nesneleri, sırasıyla; `uid`'leri yoktur |
| `attributes` | dizi: öznitelik tanımı | | yerleştirmenin yazı olarak gösterdiği öznitelikler; boş dizi yazılmaz (`bad_value`) |
| `description` | metin | | açıklama |
| `units` | metin | | yalnız şema 57 ve sonrası: çizildiği birim, `mm`, `cm`, `m`, `in`, `ft` ya da `unitless` (başka söz `bad_value`, `broken/block-units-unknown.kcad`); birimli blok gerçek boyutludur, birimsiz bloğun sayıları çizim birimidir (ADR 0315 §4) |

**Yerleştirmenin y ölçeği:** şema 57'de `insert` nesnesi `yScale` float taşıyabilir: pozitif (`broken/insert-y-scale-zero.kcad`) ve `scale`'den farklı; eşitse yazılmaz (`broken/insert-y-scale-equal.kcad`). Yoksa `scale` iki eksende geçerlidir; varsa parçalar afinle yerleşir (ADR 0315 §3). Şema 56 ve öncesinde `yScale` ve `units` `unknown_field`'dır.

**Öznitelik seçenekleri, yerleştirmenin yerleri ve bloğun kartı** (şema 58, ADR 0317; şema 57 ve öncesinde `unknown_field`: `broken/attribute-options-in-schema-57.kcad`, `broken/block-cards-in-schema-57.kcad`):

- Öznitelik tanımının bayrakları `invisible`, `constant`, `verify`, `preset`, `movable`, `multiline` yalnız `true` olarak yazılır; `false` `bad_value`'dur (`broken/attribute-option-false.kcad`). Sabit öznitelik `verify` ve `preset` taşımaz (`broken/attribute-constant-verify.kcad`). `boxWidth` float (m, pozitif) yalnız çok satırlıdadır (`broken/attribute-box-not-multiline.kcad`). `field` metin: boş olmayan alan şablonu (`{NO}/{TUR}`). Anahtarlar haritanın kanonik sırasındadır.
- `insert` nesnesi `attributePlaces` taşıyabilir: etiketten noktaya harita, tanımın koordinatlarında. Boş harita yazılmaz (`broken/insert-places-empty.kcad`); her etiket yerleştirdiği tanımın taşınabilir bir özniteliğidir (`broken/insert-place-not-movable.kcad`).
- Tanım `card` haritası taşıyabilir: `category` metin (`/` ile yol, boş bölümsüz), `tags` metin dizisi (boş değil; her biri Türkçe katlanarak bir kez, `broken/block-card-tag-twice.kcad`), `version` tamsayı (1 ve üstü, `broken/block-card-version-zero.kcad`). Örnek `block-cards.kcad`.

**Dinamik blok** (şema 59, ADR 0318; şema 58 ve öncesinde `unknown_field`: `broken/dynamic-blocks-in-schema-58.kcad`):

- Tanım `dynamic` haritası taşıyabilir: sözleşmenin `DynamicBlock`'unun JSON'u (noktalar `{x, y}` haritası, sayılar float, yerel kimlikler tam sayı; anahtarlar kanonik sırada). Bilinmeyen alan `unknown_field`'dır (`broken/dynamic-unknown-field.kcad`); varsayılan değerinde bir alan (boş liste, serbest kural) ya da float yerine tam sayı yazılmaz (`bad_value`). Kuralları sözleşmenin `dynamic_problem`'idir: eylemin parametresine uymayan türü (`broken/dynamic-action-unfit.kcad`), blokta olmayan nesne (`broken/dynamic-piece-unknown.kcad`), kurala uymayan varsayılan (`broken/dynamic-default-off-rule.kcad`), iki kez geçen ad (`broken/dynamic-name-twice.kcad`), tablonun kurala uymayan değeri (`broken/dynamic-lookup-off-rule.kcad`) `bad_value`'dur. Örnek `dynamic-blocks.kcad`.
- `insert` nesnesi `parameters` taşıyabilir: parametrenin adından değere harita (`true`/`false`, float, metin ya da `[x, y]`), yalnız varsayılandan farklılar. Boş harita yazılmaz (`broken/parameters-empty.kcad`); her ad yerleştirdiği dinamik tanımın tablo olmayan bir parametresidir ve değeri onun kuralına uyar (`broken/parameters-unknown.kcad`, `broken/parameters-off-rule.kcad`, `broken/parameters-not-dynamic.kcad`).

**Dış başvuru** (şema 83, ADR 0348; şema 82 ve öncesinde `unknown_field`: `broken/xref-in-schema-82.kcad`):

- Tanım `xref` haritası taşıyabilir: sözleşmenin `XrefSource`'unun JSON'u; anahtarları `path` (mutlak yol, boş değil), `relative` (çizimin klasöründen göreli yol, `/` ile; boş değil), `kind` (yalnız `overlay`; `attach` varsayılandır ve yazılmaz), `digest` (yüklenen dosyanın SHA-256'sı, 64 küçük onaltılı hane), `unloaded` (yalnız `true`), `group` (katman grubunun kimliği, boş değil), `parent` (onu getiren dış başvurunun blok kimliği, UUID metni) ve `objects` (kaynağın nesnelerinin kalıcı kimlikleri, tanımın nesneleri kadar ve sırasıyla; boş liste yazılmaz). Bilinmeyen alan `unknown_field`'dır (`broken/xref-unknown-field.kcad`); kısa özet, boş göreli yol, yazılmış varsayılan ve nesne sayısıyla uyuşmayan kimlik listesi `bad_value`'dur (`xref-digest-short`, `xref-relative-empty`, `xref-kind-attach-written`, `xref-objects-count`). Tanımın nesneleri kaynağın son yüklenen hâlidir. Örnek `xrefs.kcad`.

**Öznitelik tanımı** haritası: `p` nokta (evet), `tag` metin (evet), `align` numaralı metin (yalnız şema 7 ve sonrası), `value` metin (varsayılan değer), `height` float (evet, m), `prompt` metin (Blok ekle'nin sorusu), `rotation` float (evet, derece, bir yazınınki gibi), `widthFactor` float (yalnız şema 7 ve sonrası). Anahtarları bu sıradadır. `align` ve `widthFactor`'ın anlamı ve kuralları yazınınkidir (§6.6, yazı ekleri).

- **Tanımın nesneleri** belgenin nesneleriyle aynı biçimdedir (§6.6), yalnız `uid` taşımazlar: kimlikleri tanımın içinde yereldir. Okuyucu onlara tanımın içinde 1, 2, 3, … yuvalarını verir. Katmanları saklanır ama ağaçta bulunmaları gerekmez. Boş katman (`""`) bloğun katmanıdır: yerleştirmenin katmanında çizilir; ağaçta olan bir katmandaki nesne o katman görünürken görünür (ADR 0315 §2).
- **Kurallar** (okuyucu ve yazıcı aynı sırayla denetler; web ve masaüstü belgeleri de aynı kurallarla, `kentos_contracts::blocks`):
  1. Tanımlar sırasıyla: adı boş ya da yalnız boşluk olamaz (`bad_value`); kimliği (`duplicate_block`) ve adı (`duplicate_block`, Türkçe büyük/küçük harf ayrımı yapılmadan: I → ı, İ → i, öbür harfler Unicode'un küçük harfiyle) bir kezdir; öznitelik etiketi boş olamaz ve tanımda bir kezdir (`bad_value`).
  2. Tanımların nesnelerindeki yerleştirmeler bilinen bir tanımı gösterir (`unknown_block`); bir yerleştirme listede kendisinden sonra gelen bir tanımı da gösterebilir.
  3. Hiçbir tanım kendini doğrudan ya da başka tanımlar yoluyla içeremez (`block_cycle`); iç içelik en çok 16 düzeydir, içinde yerleştirme olmayan tanım bir düzeydir (`block_too_deep`). Derinlik önce aranır ve yığın 16'yı geçmez: 16'dan uzun bir döngü `block_too_deep` olarak söylenir. Bir tanım iç içe yerleştirmeleriyle (öznitelik tanımları dahil) bir milyondan çok parçaya açılamaz (`block_too_large`, ADR 0316 §4); sayı sığdan derine, doymalı toplamla hesaplanır.
  4. Belgenin kendi nesnelerindeki her yerleştirme bir tanımı gösterir (`unknown_block`).
- Hatanın yolu yerleştirmenin `…/insert/block` alanını ya da tanımın kendisini (`document/blocks/<sıra>`) gösterir.

### 6.10 Dosyaya girmeyenler

Çalışma yuvaları, seçim, geri alma ve yineleme geçmişi, kirli bayrağı, kamera, GPU tamponları, seçme ve kenet indeksleri, tarayıcı ve cihaz durumu (localStorage, IndexedDB taslakları), kullanıcı ve cihaz tercihleri dosyaya yazılmaz (`FILE-05`). Parola, belirteç ve imzalı adres yazılmaz (`SYNC-13`); servislerin bağlantılarının sırları da (§6.4.7). Servislerin karoları ve cevapları dosyaya yazılmaz; önbellekleri cihazındır (ADR 0208 §7).

### 6.11 Belge kuralları

Dosya biçimi geçerli olsa da uygulamalar açılışta çizimin kendi kurallarını ayrıca denetler (v1'deki gibi; web `model/snapshot.ts`, masaüstü `kentos_domain::Document`):

- en az bir katman (`type: layer`) olmalı; her nesnenin `layerId`'si bir katmanın (grubun değil) kimliği olmalı;
- `srid` uygulamanın tanıdığı bir koordinat sistemi ya da yerel sistem (0) olmalı (tahmin yapılmaz);
- `polyline`, `polygon` ve parça en az 2, delik ve `hatch` halkası en az 3, `spline` en az 2 nokta; `bulges` nokta sayısından uzun olamaz; çemberin yarıçapı pozitif;
- proje stilleri paylaşılan bir `.kstil` dosyası gibi denetlenir;
- pafta kitabı bir `.kpafta`'nın kitabı gibi pafta çekirdeğiyle okunur ve denetlenir (`kentos_sheet::validate::read_book`); okunamayan kitap açılışta söylenir, çizim açılır, kitap bir sonraki kayıtta olduğu gibi yazılır (§6.12).

Bu kurallar dosya biçiminin değil çizimin kurallarıdır; `tools/kcad/kcad.py` onları denetlemez.

### 6.12 Pafta kitabı

Şema 44 (ADR 0251). `sheets` harita:

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `book` | opak harita (§6.7) | evet | pafta çekirdeğinin kitabı (`kentos.sheet/1`): paftalar, ana sayfalar, öğeler, değişkenler ve resimlerin bilgileri (`assets`: SHA-256, tür, ad, boy), kimlikleriyle; harita değilse `wrong_type` (`broken/sheets-book-not-a-map.kcad`) |
| `pictures` | dizi: resim | | kitabın resimlerinin baytları; resim yoksa yazılmaz, boş dizi `bad_value` (`broken/sheets-pictures-empty.kcad`) |

Resim harita:

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `bytes` | bayt dizgisi | evet | dosyanın baytları (PNG, JPEG, SVG); en çok 2²⁴ bayt (§5.5) |
| `sha256` | özet | evet | `bytes`'ın SHA-256'sı; uymazsa `bad_value` (`broken/sheets-picture-digest.kcad`), 32 bayt değilse `bad_value` (`broken/sheets-picture-sha256-length.kcad`) |

- Aynı SHA-256 iki kez verilemez (`bad_value`, `broken/sheets-picture-twice.kcad`).
- Kitap dosya biçimine opaktır: dosya biçimi onu yorumlamaz, olduğu gibi taşır; tam sayı ile float ayrıdır (§6.7). Kitabın kendi kuralları (kimliklerin benzersizliği, öğelerin türleri, resimlerin bilgileri) pafta çekirdeğinindir (§6.11). Kitabın andığı ama `pictures`'ta olmayan resim paftanın ön denetiminde söylenir; `pictures`'ta olup kitabın anmadığı resim yazıcının işi değildir, yazan uygulama onu yazmaz.
- Sözleşmenin JSON'unda (`DocumentSnapshotV2.sheets`, `ProjectSheets`) `bytes` base64 metindir (RFC 4648, dolgulu), `sha256` 64 küçük onaltılık hanedir.
- Pafta kitabının geri alma geçmişi dosyaya girmez (§6.10). Pafta şablonları (cihazın ve bulutun kitaplığı) projenin değildir, dosyaya girmez; paftaya kullanılmış şablonun sayfası ve resimleri kitapta zaten vardır.

### 6.13 İstek defteri

Şema 45 (ADR 0253 §6). `requests` dizi: istek, en eskisi önce, en çok 256 (fazlası `bad_value`); boş dizi yazılmaz (`bad_value`, `broken/requests-empty.kcad`). İstek harita:

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `answer` | metin | | o zamanki cevabın JSON'u (`CallAnswer`), en çok 65 536 bayt; daha büyüğü yazılmaz (`bad_value`) |
| `status` | metin | evet | `done` ya da `undone`: yazdığı çizimde mi, geri mi alındı; başkası `bad_value` (`broken/requests-status.kcad`) |
| `command` | metin | evet | komutun kimliği (`cad.entities.offset`); boş olamaz |
| `version` | tam sayı | evet | komutun sürümü, 1'den (`broken/requests-version-zero.kcad`) |
| `revision` | metin | evet | yazdıktan sonra çizimin sürümü, ondalık rakamlar (`broken/requests-revision.kcad`); oturumundur, açılan çizimin sürümüyle karşılaştırılmaz |
| `requestId` | metin | evet | isteğin kimliği: 1–128 karakter, yalnız ASCII harf, rakam ve `. _ : -` (`broken/requests-id.kcad`); aynı kimlik iki kez yazılamaz (`broken/requests-twice.kcad`) |
| `fingerprint` | bayt dizgisi | evet | çağrının parmak izi (komut, sürüm, biçim, girdi ve beklentilerin kanonik JSON'unun SHA-256'sının ilk 16 baytı); 16 bayt değilse `bad_value` (`broken/requests-fingerprint-length.kcad`) |

- Sözleşmenin JSON'unda (`DocumentSnapshotV2.requests`, `RequestRecord`) `fingerprint` 32 küçük onaltılık hanedir.
- Defter dosyanın bir parçasıdır, geri alma geçmişi değildir: oturumun kaydı (`kentos.calls/1`) ve geri alma adımları dosyaya girmez (§6.10). Veritabanı projesi defter tutmaz; sunucunun kendi idempotency'si vardır (ADR 0026).

### 6.14 İlişkili diziler

Şema 53 (ADR 0300). `arrays` dizi: ilişkili dizi, yapıldıkları sırayla. İlişkili dizi harita:

| Anahtar | Tür | Zorunlu | Anlamı |
|---|---|---|---|
| `p` | nokta | evet | ilk yer: bloğun taban noktasının gittiği yer |
| `id` | kimlik | evet | dizinin kalıcı kimliği; iki dizide aynı kimlik `bad_value` |
| `block` | kimlik | evet | kaynak: bütün öğelerin yerleştirdiği blok tanımı; çizimde tanımlı değilse `bad_value` (`broken/arrays-block-unknown.kcad`) |
| `items` | dizi: öğe | evet | yer başına bir öğe, yerleşimin sırasıyla (ızgarada satır satır); sayısı yerlerinkinden başkaysa `bad_value` (`broken/arrays-items-short.kcad`) |
| `scale` | float | evet | ilk yerin ölçeği, sıfırdan büyük (`broken/arrays-scale-zero.kcad`) |
| `layout` | harita | evet | yerleşim (aşağıda) |
| `mirror` | bool | | ilk yer aynalıysa `true`; değilse yazılmaz |
| `layerId` | metin | evet | öğelerin katmanı; boş olamaz |
| `rotation` | float | evet | ilk yerin dönüşü, radyan |

Öğe harita: `uid` (kimlik; o yerdeki yerleştirmenin kalıcı kimliği, yoksa öğe elle silinmiştir) ve `kept` (bool, yalnız `true` yazılır: öğe elle değiştirilmiştir, yerleşim değişince yerinde kalır). Bir yerleştirme iki öğede olamaz (`broken/arrays-item-twice.kcad`); öğenin yerleştirmesi çizimin nesnelerinden biri olmalıdır (`broken/arrays-item-missing.kcad`).

Yerleşim harita, `kind`'ı ve yalnız kendi alanlarıyla (başkasının alanı `bad_value`):

| `kind` | Alanlar |
|---|---|
| `grid` | `dx`, `dy` (float), `cols`, `rows` (tam sayı): `rows` × `cols` yer |
| `polar` | `fill` (float, radyan), `count` (tam sayı), `center` (nokta), `rotate` (bool) |
| `line` | `dx`, `dy` (float), `fit` (bool, yalnız `true`), `count` (tam sayı) |
| `path` | `path` (kimlik: yolun kalıcı kimliği), `align` (bool), `count` (tam sayı), `spacing` (float, sıfırdan büyük; yoksa yerler yola eşit dağılır) |

- Yer sayısı 2 ile 10 000 arasındadır; sayılar sonludur.
- Sözleşmenin JSON'unda (`DocumentSnapshotV2.arrays`, `AssocArray`) kimlikler küçük harfli, tireli UUID metnidir; yolun kimliği de.
- Öğeler sıradan yerleştirmelerdir (§6.6); dizi onların üstünde bir kayıttır. Yerlerin hesabı Dizi komutununkidir (`array_transforms`, ADR 0047).

### 6.15 Kısıtlar

Şema 73 (ADR 0334). `constraints` sözleşmenin `ConstraintSet`'inin JSON'udur ve opak değer olarak yazılır (§6.7): okuyucu
onu bütün okur, sözleşmenin türüyle çözer ve yeniden JSON'a çevirdiğinde aynı değeri bulmalıdır; varsayılan değerinde bir
alan yazılmışsa (`reference: false`, boş açıklama, `aligned` eksen) `bad_value`'dur (`broken/constraints-round.kcad`).
Bilinmeyen alan ya da kural `unknown_field`'dır (`broken/constraints-unknown-field.kcad`). Boş küme yazılmaz
(`broken/constraints-empty.kcad`).

| Anahtar | Tür | Anlamı |
|---|---|---|
| `parameters` | dizi: parametre | adlı sayılar; yoksa yazılmaz |
| `constraints` | dizi: kısıt | kısıtlar, eklendikleri sırayla; yoksa yazılmaz. Sıra anlamlıdır: çözücü fazla ve çelişen kısıtı sonra gelende bulur |

Kısıt: `id` (UUID metni, boş değil, bir kez), `rule` (aşağıda) ve yalnız ölçen ölçüsel kısıtta `reference: true`. Kural
`kind`'ıyla: `coincident`, `horizontal`, `vertical`, `parallel`, `perpendicular`, `tangent` (`inside`, `left`),
`concentric`, `collinear`, `equal`, `symmetric` (`axis`), `fix`, `distance` (`axis`: `horizontal` ya da `vertical`,
`left`, `parameter`), `angle` (`reverseA`, `reverseB`, `parameter`), `radius`, `diameter` (`parameter`). Kuralın
parçaları `a`, `b` ve `axis`: `{ "uid": nesnenin kalıcı kimliği, "element": … }`; parça `{ "kind": "point", "place":
yer }` (yer ilişkili ölçününki gibi, §6.6: `start`, `end`, `center`, `node`, `vertex`), `{ "kind": "segment", "part",
"ring", "index" }` (çizgi ya da yolun düz kenarı), şema 157'de `{ "kind": "arcEdge", "part", "ring", "index" }` (yolun dairesel kenarının alt dairesi), `{ "kind": "circle" }` ya da şema 137'de duvar çizgisi `{ "kind": "wall",
"edge", "line" }` ve pervaz `{ "kind": "jamb", "end" }` (ADR 0770; yalnız uzaklık, paralel, eşit aralık ve sabit kuralında, öbür
parça türleriyle karışmaz). Kuralın parçaları ona uymalıdır
(`broken/constraints-unfit.kcad`: paralelin bir parçası nokta); nesne çizimde olmalıdır (`broken/constraints-object-missing.kcad`).

Parametre: `name` (harfle başlar; harf, rakam ve `_`; en çok 64 harf; bir kez; işlev ve sabit adı olamaz), `kind`
(`length`, `angle`, `number`), `expression` (metin), isteğe bağlı `min`, `max` (sonlu, `min ≤ max`) ve `description` (en çok
1000 harf). Ölçüsel kısıt bir parametreyi adıyla anar; bir parametreyi tek kısıt anar ve türü kurala uyar (açı `angle`,
öbürleri `length`). Sürücü kısıtın parametresinin ifadesi yazılır; başvuru kısıtınınki boştur, değeri ölçülür
(`broken/constraints-reference-written.kcad`). Kısıtsız parametrenin ifadesi yazılır. İfade sayılar (birimli: `m`, `cm`,
`mm`, `km`, `ft`, `in`, `deg`, `grad`, `rad`), adlar, `+ - * / ^`, parantez, `sin cos tan asin acos atan sqrt abs round
floor ceil min max` ve `pi`'dir (`kentos_contracts::constraint_expr`); okuduğu her ad bir parametredir ve parametreler
birbirini döngüyle okumaz.



- v1 dosyası (JSON, `kentos.document` sürüm 1) açılınca nesnelerin kalıcı kimlikleri içerikten türetilir (ADR 0014): aynı dosya her platformda aynı kimlikleri verir.
- Çizim v2 olarak kaydedilince kimlikler `uid` olarak, projenin türetilen kimliği `projectId` olarak, kaynak `migratedFrom` olarak yazılır. Web ve masaüstü aynı v1 dosyasını **aynı v2 baytlarına** çevirir (`fixtures/kcad/v2/migrated.kcad`).
- Özgün v1 dosyası göç doğrulanmadan ezilmez. Uygulamaların Kaydet ve Farklı kaydet davranışı ADR 0025'tedir.

## 8. Tür koklama

Dosyanın türü uzantısından değil içeriğinden anlaşılır (`FILE-03`):

| Sonuç | Kural | Ne olur |
|---|---|---|
| `kcad` | ilk 9 bayt imza | v2 okuyucusu (§4) |
| `kcad-damaged` | ilk 5 bayt `89 4B 43 41 44`, imzanın kalanı değil | v2 okuyucusu `damaged_signature` ya da `truncated` der |
| `json` | isteğe bağlı UTF-8 BOM (`EF BB BF`) ve JSON boşluklarından (`20 09 0A 0D`) sonra ilk bayt `{` | v1 okuyucusu; `format` ve `version` orada denetlenir |
| `empty` | BOM ve boşluktan başka bir şey yok | “dosya boş” |
| `foreign` | başka her şey | “KentOS çizim dosyası değil”; DXF, NCN gibi dosyalar İçe aktar'dan açılır |

## 9. Hata kodları

Okuyucular kodu sabit tutar (programlar ve örnek dosyalar için); ileti Türkçedir, nedeni ve çözümü söyler (CLAUDE.md §8).

| Kod | Aşama | Anlamı |
|---|---|---|
| `empty` | kap | dosya boş |
| `not_kcad` | kap | KCAD imzası yok |
| `damaged_signature` | kap | imza bozuk (metin aktarımı) |
| `truncated` | kap | dosya ya da başlık eksik |
| `trailing_data` | kap | dosyanın sonunda fazla bayt |
| `unsupported_version` | kap | ana sürüm 2 değil |
| `newer_version` | kap | daha yeni bir okuyucu gerekiyor |
| `bad_header` | kap | başlık alanı geçersiz |
| `unknown_encoding` | kap | yük kodlaması tanımsız |
| `unknown_codec` | kap | sıkıştırma kodeki tanımsız |
| `unknown_extension` | kap | zorunlu uzantı bilinmiyor |
| `too_large` | kap | yük sınırı aşılıyor |
| `hash_mismatch` | kap | SHA-256 tutmuyor |
| `malformed` | CBOR | iyi biçimli değil (ayrılmış ek bilgi, yersiz kırma) |
| `indefinite_length` | CBOR | belirsiz uzunluk |
| `non_shortest` | CBOR | tam sayı ya da uzunluk en kısa biçimde değil |
| `narrow_float` | CBOR | float16 ya da float32 |
| `non_finite` | CBOR | NaN ya da sonsuz |
| `simple_value` | CBOR | izin verilmeyen basit değer |
| `tag` | CBOR | etiket |
| `invalid_utf8` | CBOR | metin UTF-8 değil |
| `non_text_key` | CBOR | harita anahtarı metin değil |
| `unsorted_keys` | CBOR | anahtarlar sırasında değil |
| `duplicate_key` | CBOR | anahtar yinelenmiş |
| `too_deep` | CBOR | derinlik sınırı |
| `too_long` | CBOR | uzunluk sınırı |
| `cbor_truncated` | CBOR | öğe yükün sonunu aşıyor |
| `cbor_trailing` | CBOR | yükte öğeden sonra bayt var |
| `schema_format` | şema | yük bir KentOS çizimi değil |
| `schema_version` | şema | belge şeması sürümü okunamıyor |
| `unknown_field` | şema | bilinmeyen alan (eski şemada yeni alan dahil) |
| `missing_field` | şema | zorunlu alan yok |
| `wrong_type` | şema | alanın CBOR türü yanlış |
| `bad_value` | şema | değer geçersiz (numaralı metin, aralık, boy, nil kimlik, kot sayısı) |
| `unknown_kind` | şema | bilinmeyen nesne türü |
| `duplicate_uid` | şema | aynı kalıcı kimlik iki nesnede |
| `duplicate_block` | şema | aynı kimlik ya da ad iki blok tanımında (§6.9) |
| `unknown_block` | şema | yerleştirme tanımlı olmayan bir bloğu gösteriyor |
| `block_cycle` | şema | blok kendini doğrudan ya da dolaylı içeriyor |
| `block_too_deep` | şema | bloklar 16 düzeyden derin iç içe |
| `block_too_large` | şema | bir blok iç içe yerleştirmeleriyle bir milyondan çok parçaya açılır |

## 10. Örnek: en küçük çizim

`fixtures/kcad/v2/minimal.kcad` (490 bayt): tek katman, tek nokta. Kaynağı `minimal.json`.

**Başlık** (36 bayt):

```
00  89 4B 43 41 44 0D 0A 1A 0A      imza
09  02                              major 2
0A  00                              minor 0
0B  00                              minReaderMinor 0
0C  24 00                           headerLength 36
0E  01                              encoding 1
0F  00                              codec 0 (yok)
10  A6 01 00 00 00 00 00 00         payloadLength 422
18  A6 01 00 00 00 00 00 00         decodedLength 422
20  00 00                           flags 0
22  00 00                           extensionCount 0
```

**Yük** (422 bayt, 0x24'ten):

```
A3                                          harita, 3 çift
  66 "format"   6F "kentos.document"
  67 "version"  02
  68 "document" A7                          harita, 7 çift (isteğe bağlı alan yok)
    64 "name"     64 42 6F C5 9F            "Boş" (UTF-8, 4 bayt)
    66 "layers"   81                        dizi, 1
      A8                                    katman: 8 çift
        62 "id"   61 "0"
        64 "name" 61 "0"
        64 "type" 65 "layer"
        65 "style" A3
          65 "color"      62 "fg"
          68 "lineType"   6A "continuous"
          6A "lineWeight" FB 3F D0 00 00 00 00 00 00      0.25
        66 "locked"   F4
        67 "visible"  F5
        68 "children" 80
        68 "expanded" F5
    66 "origin"   82 FB 41 1E 84 80 00 00 00 00           500000.0
                     FB 41 50 C8 E0 00 00 00 00           4400000.0
    66 "styles"   A2  65 "items" 80  6A "categories" 80
    68 "entities" 81
      A1 65 "point" A4                      tek anahtarlı harita: tür "point"
        61 "p"       82 FB 41 1E 84 85 00 00 00 00        500001.25
                        FB 41 50 C8 E0 A0 00 00 00        4400002.5
        63 "uid"     50 01 92 F5 A0 7C 3E 7D 4A 9B 1E 4C 2F 8A 6D 3E 10
        65 "attrs"   A1 62 "Ad" 62 "P1"
        67 "layerId" 61 "0"
    68 "settings" A6
      64 "srid"           19 14 88          5256
      68 "areaUnit"       62 "m2"
      69 "angleUnit"      64 "grad"
      69 "plotScale"      FB 40 8F 40 00 00 00 00 00    1000.0
      6C "areaDecimals"   02
      6E "lengthDecimals" 03
    6B "activeLayer" 61 "0"
```

**Özet** (son 32 bayt): `72 27 D1 06 01 EF 2A A1 F8 6F 39 3A 9E DA 89 8F 92 F5 4D 6A E8 0E 9D 50 F0 C0 94 17 2A 70 8E CC`, baştaki 458 baytın SHA-256'sı.

Anahtar sırasına dikkat: `name` (4) < `layers` (6) < `origin` < `styles` < `entities` (8) < `settings` < `activeLayer` (11); nesnede `p` (1) < `uid` (3) < `attrs` (5) < `layerId` (7).

## 11. Sürüm kuralları

- **Ana sürüm** yalnız kap düzeni uyumsuz değişince artar (başlık alanlarının yeri, bütünlük yöntemi).
- **Küçük sürüm** yeni bir kodek, bayrak, uzantı ya da isteğe bağlı başlık alanı getirir. Yazıcı `minReaderMinor`'ı yalnız o yeni şeyi gerçekten kullandığında yükseltir.
- **Belge şeması sürümü 257'de dondu** (§3.6.1, ADR 9404). Yeni bir nesne türü ya da paylaşılan belgenin yeni alanı adlı bir zorunlu uzantıyla gelir: 2.0 okuyucusu bilmediği alanı, türü ve uzantıyı reddeder. Şema 2–257'nin kuralları olduğu gibi kalır; eski dosyalar okunmaya devam eder.
- **Modül sürümü** (şema 254'ten beri, §6.1) yalnız bir modülün ya da bir eklentinin kendi verisine yeni bir alan geldiğinde artar; belge şeması o zaman değişmez. Okuyucu bildiğinden yeni bir modül sürümünü belge şemasındaki gibi reddeder.
  - Yazıcı şema sürümünü, `minReaderMinor` gibi, dosyada **gerçekten kullandığı** en yeni alana göre yazar: köşe kotu, nesne kalınlığı ve parçalı alanı olmayan çizim şema 2'dir, yalnız nesne kalınlığı olan 3, köşe kotu olan 4, çok parçalı alanı olan 5 (§6.1).
- **Profil** değişirse (etiket kullanımı gibi) yeni bir `encoding` kimliği alır.
- Her değişiklik bu belgeyi, `fixtures/kcad/v2`'yi, Rust kodlayıcısını ve `tools/kcad/kcad.py`'yi birlikte günceller; eski örnek dosyalar okunmaya devam eder.

## 12. Doğrulama

- `python3 tools/kcad/kcad.py validate DOSYA` ve `inspect DOSYA`: bağımsız okuyucu (yalnız Python standart kütüphanesi).
- `cargo run -q -p kentos-kcad --bin kcad -- inspect|validate DOSYA` ve `migrate ESKİ.kcad YENİ.kcad`: Rust aracı.
- `python3 scripts/fixtures/kcad_v2_reference.py --check`: örnek dosyaları bağımsız yazıcıyla yeniden üretir, diskle karşılaştırır ve her birini okuyucuyla `expected.json`'a göre okur.
- Rust (`crates/shared/kcad/tests`) ve tarayıcı (`apps/web/src/io/kcad.wasm.test.ts`) aynı dosyaları okur; geçerli çizimleri **bayt bayt aynı** yazar.


### Şema 161 — bağımsız yönlü 2B ilişkili ızgara

`arrays[].layout.kind = "lattice"`: `rows`, `cols`, `dx`, `dy`,
`columnAngle`, `rowAngle`. Aralıklar metre, açılar dünya doğusundan saat
tersine derecedir; öğe yönüyle bağımsızdır. `Grid` alanları ve eski baytları
aynı kalır. Yalnız lattice içeren belge 161 ister. İki aktif eksen paralel
olamaz (`abs(sin(Δ)) >= 1e-6`); aktif aralık sıfır olamaz; en çok 10 000 yer.
Sıra satır önceliklidir; eksik ve `kept` hücreler mevcut `ArrayItem`
sözleşmesidir. Kanonik CBOR alan sırası: `dx`, `dy`, `cols`, `kind`, `rows`,
`rowAngle`, `columnAngle`. 160 ve altında lattice, diğer kind üzerinde açı
alanları ve geçersiz eksenler `bad_value` ile reddedilir. Bağımsız altın dosya
`arrays-lattice.kcad`; dört bozuk dosya her iki okuyucuyla denetlenir.

### Şema 164 — gömülü SHX şekil kaynakları

Yalnız `styles.items` içinde `kind: "asset", format: "shx"` varsa yazılır.
Kaynak öğesinde `file` yol içermeyen, UTF-8'de en çok 255 baytlık `.shx`
dosya adı; `id` ise `shx:` ve dosya adının küçük harfli biçimidir.
`data`, `data:application/x-autocad-shx;base64,` önekinden sonra RFC 4648
kanonik dolgulu base64; `sha256`, çözülen özgün baytların 64 küçük hex
karakterli özetidir. Bir kaynak en çok 4 MiB'dir; aynı kimlik yinelenemez.
`name` ve `path` mevcut kitaplık alanlarıdır. Görüntü boyutu eklenmez:
bu bir görüntü değil, yürütülecek çizim kaynağıdır.

İlk destek AutoCAD-86 shapes 1.0/1.1 içindir; başka başlık reddedilir.
Dosya adı otomatik disk/ağ erişimi vermez. İçe alınan çizgi tipindeki kaynak
yolunun yalnız dosya adı eşleştirilir. Kullanıcı kaynağı açıkça seçer veya
`cad.library.edit` ile gömer. Renderer istenen şekil programını ayrıca
sınırlı yürütür; çizilemeyen kaynak/şekil çıktı ön denetiminde hata olur.
SHX olmadan eski şema ve baytlar korunur. 163 veya daha eski şemada bu
öğe `unknown_field`; bozuk veri/özet ve yinelenen kaynak `bad_value` olur.
Bağımsız örnekler `shape-resources.json/.kcad` ve
`broken/shape-resources-in-schema-163.kcad` dosyalarıdır.

### Şema 165 — projeye bağlı standart belgeleri

Yalnız `settings.standardDocs` boş değilse yazılır. Liste sırası öncelik
sırasıdır; her öğe özgün sürümlü standart belgesini `text` alanında taşır.
En çok 16 belge; her belge en çok 1 MiB, toplam en çok 4 MiB olabilir.
Biçim, sürüm, kimlik ve revizyon denetlenir; aynı kimlik yinelenemez.
Standart kurallarının anlam denetimi komut katmanına aittir. Alanı olmayan
çizimler önceki şemalarını ve baytlarını korur. 164 ve altında yeni alan
`unknown_field`; bozuk belge veya yinelenen kimlik `bad_value` olur.
Bağımsız örnekler `standard-docs.json/.kcad` ve ilgili `broken/standard-docs-*`
dosyalarıdır. Dosya biçimi desteği tek başına arayüzden bağlama veya
standartların otomatik uygulanması anlamına gelmez.

### Şema 180 — inceleme notları

Yalnız `settings.reviewNotes` boş değilse yazılır (ADR 1000 §2). Her not
küçük harfli UUID `id`, 1'den büyük tekil `number`, `text` (boş olmayan,
kenarı boşluksuz, satır sonu ve sekme dışında denetim karakteri yok, en
çok 4000 karakter), `status` (`open`, `answered`, `resolved`) ve isteğe
bağlı `origin` (`user`, `pdf`, `ai`), `author`, `createdAt`, `revision`,
`at`, `sheet`, `view`, `anchors` (en çok 1000 tekil `uid` + `stamp`,
blok yerleştirmesinde `blockStamp`) ve `replies` (en çok 200) taşır;
bir çizimde en çok 10 000 not olur. Not çizim nesnesi değildir: çizilmez,
basılmaz, ölçülmez. Alanı olmayan çizimler önceki şemalarını ve
baytlarını korur. 179 ve altında yeni alan `unknown_field`; yinelenen
kimlik/numara veya geçersiz metin `bad_value` olur. Bağımsız örnekler
`review-notes.json/.kcad` ve `broken/review-notes-*` dosyalarıdır.

### Şema 181 — uzun çizgi tipi desenleri

Yalnız `settings.lineTypes` içinde 12'den çok öğeli bir desen varsa yazılır (ADR 1001 §1). Bir desen en çok
256 öğe olur; LIN dosyasının 12 sınırı LIN'in kendi kuralıdır. 180 ve altında 12'yi aşan desen, her şemada
256'yı aşan desen `bad_value` olur. Bağımsız örnekler `long-patterns.json/.kcad`,
`broken/long-patterns-in-schema-180.kcad` ve `broken/long-patterns-257.kcad` dosyalarıdır.
