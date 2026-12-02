# ADR 9403: Sayısal temel: JavaScript'in sayı davranışından CAD'in kendi kurallarına

- **Durum:** yürüyor (2026-11-28). [plan/bakim.md](../../plan/bakim.md) BK-88. Yapılan: §6. §3'teki dış bağımlılık
  sahibin onayını bekler; onaydan bağımsız adımlar (§5, sıra 1–4) yürür.
- **Kural:** CLAUDE.md §14 (tek hesaplama kaynağı), §23 (sayısal ve kadastral doğruluk), §3 (yeni bağımlılık gerekçe
  ister).
- **İlgili:** [ADR 0008](0008-shared-core-boundary.md) (ortak çekirdek; `jsmath`'in çıkış nedeni),
  [ADR 0149](0149-measurement-accuracy-and-display-rounding.md) (gösterim yuvarlaması),
  [ADR 9303](9303-generator-environment.md) (üreteçlerin ortamı; `crmath.py`),
  [ADR 9401](9401-correctness-fixes-from-the-review.md) §9 ve §11 (halka hesapları, platformun matematik kitaplığı),
  [ADR 9402](9402-web-and-wasm-removed.md) §7 (sahibin kararı), [docs/specs/numeric-policy.md](../specs/numeric-policy.md).
- **Ürün:** hesap sonuçlarının son basamağı değişir (§5). **`.kcad`:** değişmez. **Sözleşme:** değişmez.

## Bağlam

Geometri çekirdeği web'in TypeScript çekirdeğinin birebir taşınmasıyla doğdu (ADR 0008). `jsmath` o taşımanın
aracıydı: tarayıcıyla aynı biti vermek için JavaScript'in sayı davranışını Rust'ta yeniden kurar (`Math.round`,
`Math.min`, V8'in `Math.hypot`'u, `Number()`…). Web uygulaması kaldırıldı (ADR 9402); geriye, amacı artık olmayan
bir uyum katmanı kaldı. Sahibin kararı (28 Kasım 2026): “JS Math yerine daha ciddi ve CAD için doğru sonuç veren bir
yapıya geçiyoruz.”

## Ölçüm

### Kodda ne var

| Yardımcı | Çağrı | Nerede tanımlı | JavaScript'ten taşıdığı |
|---|---|---|---|
| `js_max`, `js_min` (+ `_all`) | 882, 494 | `geometry-core/src/jsmath.rs` | NaN'ı taşır; −0 < +0 |
| `js_hypot` | 702 | aynı | V8'in ölçekli, telafili toplamı |
| `js_trim` | 575 | 4 kopya (`processing`, `contracts`, `geometry-core` × 2) | JavaScript'in boşluk kümesi |
| `js_number` | 178 | 5 kopya (sayı → metin 3, metin → sayı 2) | `Number()` ve `String(sayı)` |
| `js_round` | 159 | `jsmath.rs` (+ `style/classify.rs`) | yarımı +∞'a yuvarlar: −2,5 → −2 |
| `parse_number`, `parse_float` | 77 | `point_text.rs`, `svg-core`, `numbering.rs` | `parseFloat`: “12abc” → 12 |
| `truthy`, `or` | 58 | `jsmath.rs` | `x \|\| öntanımlı`: 0, −0 ve NaN “yok” sayılır |
| `js_sign`, `js_floor`, `js_cmp` | 39, 36, 34 | aynı | `Math.sign`; NaN'lı karşılaştırma “eşit” |
| `to_fixed` | 9 | `processing/text.rs`, `expression/js/number.rs` | `toFixed` |
| aşkın işlevler | ~400 nitelikli çağrı | `jsmath`'in `libm`'den yeniden dışa aktardıkları | yok; `libm` |

696 dosya bu yardımcılardan en az birini kullanıyor (yarısı geometri çekirdeğinde).

“Her platformda aynı bit” kuralı crate başına clippy.toml ile tutuluyor ve sekiz crate'te var (geometri, stil, SVG,
ifade, biçimler, NCZ, raster, IFC). Öbür hesap crate'lerinde (Yol, nokta bulutu, servisler, domain, uygulama,
etkileşim, işlem…) platformun kitaplığına giden çağrı serbest. IFC crate'inde bir BCF kamerası bu yüzden sistemden
sisteme 1 ulp değişiyordu (ADR 9401 §11).

### Kitaplıklar doğru yuvarlıyor mu

Bağımsız başvuru: mpmath 256 bit, en yakın çift duyarlıklı sayıya bir kez yuvarlanır (üreteçlerin `crmath.py`'si,
ADR 9303). Girdiler çizimin girdileri gibi: ondalık derece ve gradın radyanı, birkaç turluk semtler, çizim ve TM
ölçeğinde koordinat farkları; ayrıca zor açılar (π/2'nin katları ve komşuları, 2⁻³⁰⁰…2¹⁰⁰⁰). İşlev başına 20 000 girdi,
trigonometri için 12 604 zor girdi daha. Ölçüm programı depo dışındadır (kitaplıkların kendi kaynağıyla derlenir).

| İşlev | `libm` 0.2.16 yanlış | bu makinenin kitaplığı yanlış (en çok) | `pxfm` 0.1.30 yanlış |
|---|---|---|---|
| sin, cos | %3,1, %3,1 | %3,9, %4,4 (1 ulp) | 0 |
| tan | %3,8 | %42 (3 ulp) | 0 |
| asin, acos | %6,0, %7,8 | %5,2, %14,7 | 0 |
| atan, atan2 | %1,0, %17,9 | %1,4, %1,6 | 0 |
| exp, pow | %9,9, %7,8 | %0,1, %0,1 | 0 |
| log, log10, log2 | %0,3, %0,1, %0,2 | 0, %0,01, %0,005 | 0 |
| cbrt | 0 | %7,9 | 0 |
| **hypot** | **%13,7** | **%15,7** | **%16,7** |

- `libm` her platformda aynı sonucu verir ama sonuçların yüzde üçü ile on sekizi arası en yakın sayı değildir (hep
  1 ulp). Bağımsız başvurular doğru yuvarlanmış değeri yazdığı için ürün ile başvuru bugün ancak toleransla
  karşılaştırılabiliyor.
- `pxfm` on üç işlevde 297 812 girdinin hepsinde doğru yuvarladı. Kaynağında donanımın birleşik çarp-topla (FMA)
  işlemini kullanan ve kullanmayan iki yol var; ikisi de sınandı (FMA'sız kopya derlenerek) ve aynı sonucu verdi.
- **`hypot` hiçbirinde doğru yuvarlanmıyor**, `pxfm`'in belgesi “en çok 0,5 ulp” dese de. Örnek: (896,809 549 769 400 7;
  −294,254 883 547 293 4) için doğru değer 943,850 255 627 992 3; üç kitaplık da …924 veriyor (0,58 ulp). Karar
  kesirlerle (karelerin tam karşılaştırması) doğrulandı.

### Uzunluk: bugünkü `js_hypot`

Çizimde en çok hesaplanan değer uzunluktur (702 çağrı). Dört milyon çift (yarısı çizim ölçeğinde rastgele, yarısı
milimetreye yuvarlanmış TM koordinatlarının farkı), aynı makine, aynı derleme:

| | En yakın sayı değil | Süre (çağrı başına) |
|---|---|---|
| `sqrt(x·x + y·y)` | %16,9 | 0,7 ns |
| **`js_hypot` (bugünkü)** | **%35,4** | 1,4 ns |
| `libm::hypot` | %13,7 | 2,9 ns |
| `pxfm::f_hypot` | %16,8 | 2,3 ns |
| platformun `hypot`'u | %16,0 | 1,1 ns |
| **`kentos_num::hypot`** (§6) | **0** | 2,1 ns (birleşik çarpımı olmayan işlemcide bu makinenin ölçüsüyle ~4 ns) |

Bugünkü işlev (en büyüğe bölüp karelerini telafili toplayan biçim) taşmayı önler ama bölme ve geri çarpma iki
yuvarlama daha ekler: her üç uzunluktan biri en yakın sayı değildir.

### Seçenekler

| | Saf Rust | Doğru yuvarlama | Derleme | Not |
|---|---|---|---|---|
| `libm` (bugünkü) | evet | hayır (≤ 1 ulp) | bağımlılık zaten var | belirli ama doğru değil |
| `pxfm` | evet | 13 işlevde ölçüldü; `hypot` hariç | **kilit dosyasında zaten var** (`iced` → `image` → `moxcms`, masaüstü programlarında) | BSD-3 ya da Apache-2.0; 0.1 sürümü; kendi bağımlılığı yok |
| CORE-MATH (`core-math` crate'i) | hayır (C) | kanıtlı | C derleyicisi (bugün de gerekiyor: gömülü SQLite) | MIT; Rust sarmalayıcısı küçük bir proje |
| platformun kitaplığı | — | hayır | — | sistemden sisteme değişir; yasak |

Kaynaklar: CORE-MATH projesi (Inria; doğru yuvarlanan işlevler ve kanıtları,
<https://core-math.gitlabpages.inria.fr/>), IEEE 754-2019 (§9.2 önerilen işlevler ve doğru yuvarlama; §9.6
`minimum`/`maximum`),
`pxfm` (<https://github.com/awxkee/pxfm>; 0.1.30, 6 Temmuz 2026), `libm` (musl'un Rust'a taşınması,
<https://github.com/rust-lang/compiler-builtins>; 0.2.16), `core-math` (<https://github.com/jdh8/core-math>; 1.4.0,
27 Eylül 2026). Hatasız toplam ve çarpım: Knuth'un iki sayı toplamı, Dekker'in çarpımı ve Veltkamp'ın bölmesi
(Muller ve ark., *Handbook of Floating-Point Arithmetic*, 2. baskı, bölüm 4). `hypot`'un kitaplıklardaki durumu:
Borges, “An Improved Algorithm for hypot(a,b)” (2019).

## Karar (öneri)

Sayısal temel dört katmandır. Her biri ayrı ayrı, kendi başvurusuyla gelir.

### 1. Anlam: JavaScript'in tuhaflığı yerine yazılı kural

| Bugün | Olacak | Davranış değişir mi |
|---|---|---|
| `js_min`, `js_max` | `num::minimum`, `num::maximum` (IEEE 754-2019): NaN taşınır, −0 < +0 | hayır; yalnız ad |
| `js_sign` | `num::sign`: sıfır sıfır kalır, NaN taşınır | hayır; yalnız ad |
| `js_floor` | `f64::floor` | hayır |
| `js_round` | kullanım yerine göre adı konmuş yuvarlama: `round_half_away` (değer), `round_half_even` (politika isterse), `floor(x + 0,5)` kalacaksa gerekçesiyle | **evet:** eksi yarımlarda (−2,5 → −3). 159 yer tek tek sınıflanır |
| `js_cmp` | `f64::total_cmp`; NaN beklenmeyen yerde denetimli hata | yalnız NaN'da |
| `truthy`, `or` | `Option` ya da açık koşul | 58 yer tek tek |
| `stable_sort` | `slice::sort_by` (kararlı) | hayır (karşılaştırma tutarlıysa) |
| `js_trim` (4 kopya) | tek `text::trim`: Unicode boşlukları ve BOM | uç karakterlerde |
| `js_number`, `parse_float` (metin → sayı) | tek, katı ondalık okuyucu: boş metin sayı değildir, sondaki çöp reddedilir, `Option` döner | **evet:** `""` artık 0 değil, `"12abc"` artık 12 değil |
| `js_number`, `to_fixed` (sayı → metin) | `display::fixed` (gösterim) ya da en kısa geri dönüşlü yazım (`{}`) | uçlarda (1e21 üstü) |

Davranışı değişen her aile için: çağıran yerlerin sınıflandırması ADR'nin ekine yazılır, kural bağımsız başvuruya
(Python, `fractions`/`decimal`) bağlanır, ortak durumlar başvurudan yeniden üretilir.

### 2. Aşkın işlevler: doğru yuvarlanmış, her platformda aynı

- Hedef: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log`, `log10`, `log2`, `pow`, `cbrt`, `hypot`
  her girdide en yakın çift duyarlıklı sayıyı verir. O zaman sonuç tanım gereği her platformda aynıdır ve bağımsız
  başvuruyla (aynı tanım) bit bit karşılaştırılır; tolerans yalnız gerçekten yaklaşık olan yerde kalır.
- **`hypot` kendi kodumuzdur** (hiçbir aday doğru yuvarlamıyor; §6): hızlı yol hatasız toplam ve çarpımla hesaplar,
  kendi hatasını sınırlar ve yalnız kanıtladığını yanıtlar; yuvarlama sınırına yakın girdide ve subnormallerde tam
  sayı aritmetiğiyle kesin karar verilir. Başvurusu kesirlerledir.
- **Öbür on üç işlev için öneri `pxfm`'dir:** saf Rust, ek bir derleme adımı istemez, kilit dosyamızda zaten vardır,
  ölçümde hatasızdır. Güvence kitaplığın belgesi değil kendi sınamamızdır: işlev başına zor girdiler ve rastgele
  girdiler depoda durur (`fixtures/numeric/v1/elementary.json`, üreteci `crmath`), her derlemede bit bit denetlenir;
  kitaplığın sürümü sabitlenir, yükseltme o sınamadan geçer.
- CORE-MATH kanıtlıdır ama C'dir: paketleme zincirine (üç işletim sistemi) bir C kitaplığı daha ekler. `pxfm`
  sınamada bir işlevde düşerse o işlev için ona dönülür.

### 3. Sahibin onayına bağlı olan

**Sahibin kararı (28 Kasım 2026): `pxfm`.** Karar verilen: `pxfm`'in doğrudan bağımlılık olması. Gerekçe (CLAUDE.md §3): bakım (etkin; son sürüm 6 Temmuz 2026, ilk sürüm
Haziran 2025), lisans (BSD-3 ya da Apache-2.0), platform (saf Rust, kendi bağımlılığı yok), ölçüm (yukarıdaki tablo).
Bağımlılığı yalnız `kentos-num` anar; sürüm sabittir (`=0.1.30`) ve yenisi ancak §6'daki bit bit sınama geçerse
alınır.

### 4. Denetim

- Tek yer: `kentos-num` crate'i (`crates/shared/num`), bütün crate'lerin altında, bağımlılıksız. Geometri
  çekirdeğinin bir modülü olamazdı: sözleşmeler crate'i çekirdeği bilmez ve o da hesap yapar (`libm`'i doğrudan
  çağırıyor); `maplibre` ve `qml` de öyle. Kendi işi olan kendi crate'inde durur.
- Platformun kitaplığına giden yöntemlerin yasağı (clippy.toml) bütün hesap crate'lerine yayılır; liste tek yerde
  durur, crate'ler onu paylaşır.
- `jsmath` adı ve `js_` öneki bekçiyle izlenir: sayı yalnız azalır, sıfıra inince modül silinir.

### 5. Sonuçlar ve geçiş

- Sonuçların son basamağı değişir: `libm` ile doğru yuvarlanmış değer girdilerin yüzde üç ile on sekizinde 1 ulp
  ayrıdır. Altın dosyalar ikiye ayrılır: bağımsız başvurudan gelenler (başvuru zaten doğru değeri yazıyorsa ürün ona
  yaklaşır, tolerans daraltılabilir) ve ürünün kendi çıktısının saklandığı dosyalar (yeniden yazılır; fark 1 ulp
  sınırıyla denetlenir ve sayısı raporlanır).
- `.kcad` sayıları bit bit taşır; dosya biçimi değişmez. Eski dosyadaki koordinatlar aynen okunur; yalnız onlardan
  yeniden hesaplanan değerler (uzunluk, açı) son basamakta değişebilir.
- Sıra, her adım kendi commit'i ve kendi başvurusuyla:
  1. Doğru yuvarlanan `hypot` (kendi kodumuz) ve başvurusu (yapıldı, §6); `js_hypot` ona bağlanır.
  2. Davranışı değişmeyen adlar: `minimum`, `maximum`, `sign`, `floor`, sıralama (mekanik; altın dosyalar aynı).
  3. Yuvarlama: 159 yerin sınıflandırması, sonra değişiklik.
  4. Metin: tek `trim`, tek katı sayı okuyucu, sayı yazımı (BK-50 ile birlikte).
  5. Aşkın işlevler (onaydan sonra): `kentos-num` üzerinden `pxfm`; altın dosyaların ayrıştırılması.
  6. Yasağın bütün hesap crate'lerine yayılması; `jsmath`'in silinmesi.

### 6. Yapılan

**`kentos-num` ve `hypot` (28 Kasım 2026).**

- `crates/shared/num`: bağımlılığı yok; `clippy.toml`'u platformun kitaplığına giden yöntemleri ve birleşik
  çarp-toplayı yasaklar.
- `kentos_num::hypot(x, y)`: √(x² + y²)'nin en yakın çift duyarlıklı sayısı, eşit uzaklıkta çift olan (IEEE 754
  `roundTiesToEven`); sonsuz NaN'ı yener.
  - **Hızlı yol:** kareler ve toplamları hatasız dönüşümlerle çift-çift olarak tutulur, kök bir Newton adımıyla
    düzeltilir. Yolun kendi hatası 2⁻¹⁰¹·r'nin altındadır (kanıt işlevin başında); düzeltilmiş kök, 2⁻⁹⁷·r'lik sınırın
    iki ucunda aynı sayıya yuvarlanıyorsa o sayı kesin yanıttır.
  - **Kesin yol:** sınırın iki ucu ayrı sayılara düşerse (tam orta nokta ya da ona 2⁻⁴⁴ son basamak kadar yakın bir
    değer) ve subnormal girdilerde kareler 256 bitlik tam sayılarla toplanır, kök tam sayı köküyle bulunur, yuvarlama
    orta noktanın karesiyle karşılaştırılarak verilir.
  - Hızlı yol yalnız kanıtladığını yanıtladığı için sonuç hangi yoldan geldiğine bağlı değildir.
  - **Birleşik çarp-topla:** bir çarpımın yuvarlama hatası bir çift duyarlıklı sayıdır; onu birleşik işlem de,
    çarpanları bölerek yapılan hesap da aynen verir. İşlemcide birleşik işlem varsa (ARM64; `fma` ile derlenen x86)
    o kullanılır: hız değişir, bit değişmez. İki yolun eşitliği sınamadadır. Yasak kalan, yuvarlamayı değiştiren
    kullanımdır.
- **Bağımsız başvuru:** `scripts/fixtures/numeric_hypot.py` (yalnız Python'un `fractions`'ı; hiçbir kitaplığın
  `hypot`'u sorulmaz) `fixtures/numeric/v1/hypot.json`'ı yazar: 5 729 durum (çizim ve harita ölçeği, her üs, üsleri
  24–31 ayrı çiftler, subnormaller, en büyük sayıya yakınlar, tam üçgenler, 300 tam orta nokta). Dosya ikinci bir
  yoldan da denetlendi (mpmath 400 bit, bir kez yuvarlama): fark yok.
- **Sınamalar:** her durum dört sırayla ve işaretle bit bit (`crates/shared/num/tests/all/hypot.rs`); hızlı yol ile
  kesin yol sabit bir milyon çiftte aynı sayıyı verir; çarpım hatasının iki hesabı 200 000 çiftte aynıdır.
- **Bedeli:** çağrı başına 2,1 ns (bugünkü 1,4 ns; yukarıdaki tablo).

**`js_hypot` → `kentos_num::hypot` (28 Kasım 2026).** Çekirdeğin uzunluğu artık sayısal temelindir (702 çağrı; ad
bir sonraki adımda değişir). Bağlamadan önce ve sonra koşulanlar: paylaşılan crate'lerin tamamı, yerel hesap
crate'leri (uygulama katmanının 22 682 ortak durumu dahil), masaüstü çekirdeği (2 616), dört modül paketi, birleşik
program, başsız konak, MCP (313), Python kanalında raster oturt durumları.

- **Bağımsız başvuruya karşı:** 22 682 ortak durumdan ikisi oynadı; ikisi de aynı kusuru gösterdi ve kaynağında
  düzeltildi (§7). Geometri çekirdeğinin başvuruya ve kaydedilmiş çağrılara karşı sınamalarında fark yok.
- **Saklanan çıktılar** (ürünün kendi yanıtının dondurulduğu dosyalar) son basamaklarında oynadı. Her dosya,
  farkı `scripts/fixtures/ulp_diff.py` ile okunduktan sonra yazıldı: sayı dışında hiçbir şey değişmedi.

  | Dosya | Sayı | Değişen | En uzak | Not |
  |---|---|---|---|---|
  | `fixtures/geodesy/v1/ground-answers.json` | 460 | 2 | 1 ulp | zemin uzunluğu |
  | `fixtures/svg/v1/cases.json` | 8 050 (yamalanan 69 durumda) | 1 516 | 7 590 ulp; mutlak 2,7·10⁻¹¹ | eğri uydurma, dış hat ve ofset zincirleri; en uzağı `strokeToPath` |
  | `fixtures/style/v1/cases.json` | 2 496 (14 durumda) | 235 | mutlak 9,3·10⁻¹⁰ | ülke koordinatındaki eğrinin örnekleme noktası 0,5 nm kayar; işaretçi açısı 7·10⁻¹⁰ rad |
  | `fixtures/style/v1/svgedit.json` | 11 (1 durumda) | 2 | 2 ulp | çokgen aracının köşesi |
  | DXF yazımının parmak izi (`dxf_write.rs`) | — | 1 sayı, 6 yerde | 1 ulp | eğrinin son düğümü (kiriş boyu); eski ve yeni dosya satır satır karşılaştırıldı |

- **Araç:** `ulp_diff.py` iki sürümü sayı sayı karşılaştırır (ulp, bağıl ve mutlak sınır) ve sayı dışı her farkı
  reddeder. Kaydedicisi kalmamış dosyalar için (web'in kaydettikleri) dondurulmuş sınamalar
  `KENTOS_WRITE_FROZEN=<klasör>` ile şimdi hesapladıklarını yama listesi olarak yazar; `ulp_diff.py --apply` farkı okur
  ve yalnız oynayan sayıları dosyanın metninde yerinde değiştirir (başka hiçbir bayt değişmez).
- **Bu işten bağımsız, önceden var olan kırmızılar** (aynı koşularda görüldü, dokunulmadı): DWG codec'inin
  `layers_blocks_annotations_and_curves_cross_the_codec_boundary` sınaması (17 ≠ 16 nesne; bağlama olmadan da
  kırmızı); iş koşucusunun üç denetim sınaması macOS'ta (kutulama yalnız Linux'ta); Python kanalının tam koşusunda
  `cad.arch.performance` (26) ve `cad.arch.ifc` (14) durumları Python koşucusunun belge kurucusunda takılıyor (eğimsiz
  kalkan çatı, duvarın `curtain` alanı, `compartments` sayısı); `fixtures/raster/v1/georef.json` üretecinin denetimi
  (ortamın GDAL sürümü).

**Platformun `hypot`'una giden çağrılar (28 Kasım 2026).** Hesap crate'lerinde uzunluk 586 yerde platformun kendi
kitaplığıyla (`x.hypot(y)`), 7 yerde ve iki crate'in kendi sarmalayıcısında `libm` ile hesaplanıyordu. Platformun
sonucu sistemden sisteme değişir ve bu makinede uzunlukların %16'sında en yakın sayı değildir.

- Hepsi `kentos_num::hypot`'a bağlandı (20 crate, 280 dosya; mekanik dönüşüm, derleyiciyle denetlendi). Arayüzün
  kendi crate'leri (kit, pencerelerin çizimi, çizim hattı) piksel ve float32 çalışır, kapsam dışıdır; masaüstü
  crate'lerinde kalan üç çağrı float32 ekran hesabıdır.
- **Oynayan saklı çıktılar:** `ground-answers.json` (460 sayıdan 5'i, en çok 2 ulp); saklanan BCF konusu (kameranın
  “yukarı” vektörünün üç bileşeni, 1 ulp; iki zip açılıp karşılaştırıldı). Ortak durumların ve öbür saklı
  çıktıların hiçbiri oynamadı; bir seçim oynadı ve kaynağında düzeltildi (§7, kaçış yolları).
- **Bekçi:** `scripts/dev/platform_math.py` (`make guard`) hesap crate'lerinde platformun matematik yöntemlerini
  (bugün `sin` 248, `cos` 238, `atan2` 109, `powi` 101, `sin_cos` 51… `hypot` 3) ve taşınan `js_` yardımcılarının
  anılışını (4 489) sayar; sayı yalnız azalır. Öbür işlevlerin geçişi (§5, sıra 5–6) bu sayıları sıfıra indirir.
- Koşulanlar: paylaşılan ve yerel crate'lerin tamamı (22 682 ortak durum), masaüstü çekirdeği (2 616), dört modül
  paketi, birleşik program, başsız konak, MCP (313), Python kanalının tamamı (yalnız önceden var olan 40 sorun).

**Aşkın işlevler: `libm` → doğru yuvarlanmış (28 Kasım 2026).** `kentos-num` yirmi bir işlevi verir: `sin`, `cos`,
`sin_cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `exp2`, `ln`, `log2`, `log10`, `pow`, `cbrt`, `sinh`, `cosh`,
`tanh`, `asinh`, `atanh`, `erfc`, `lgamma`. Aritmetik `pxfm`'indir; aritmetik gerektirmeyen her şey temelin kendi
kodudur.

- **Ek ölçüm** (ilk on üçe ek; işlev başına 20 000 girdi, mpmath 300 bit):

  | İşlev | `libm` yanlış (en çok) | `pxfm` yanlış |
  |---|---|---|
  | sinh, cosh, tanh | %24, %15, %12 (2 ulp) | 0 |
  | asinh, atanh | %15, %18 | 0 |
  | exp2 | %0,06 | 0 |
  | erfc, lgamma | %31, %32 (2 ulp) | 0 |
  | `sin_cos` çifti | — | iki tek işlevle aynı (20 000 girdi) |
  | subnormal sonuç ve argüman (exp, exp2, pow, atan2, tek işlevler, kök ve logaritmalar; 56 000 girdi) | 261 | 0 |

  `lgamma` için yazarlarının belgesi 0,52 son basamak der (doğru yuvarlama sözü vermez); ölçülen her girdide ve
  başvurunun her durumunda en yakın sayıyı verdi.
- **Kitaplığın standarttan saptığı yerler** bulundu ve temelde düzeltildi (IEEE 754-2019 §9.2.1):
  - `pow`: eksi sıfırın ve eksi sonsuzun tek olmayan üsse kuvvetinde işaret (`pow(−0, π)` = −0, olması gereken +0);
    `pow(1, NaN)` ve `pow(NaN, 0)` (NaN, olması gereken 1); eksi tabanda subnormal eşitlik (`pow(−2, −1075)`).
    Temel, özel değerleri kendisi karara bağlar; eksi tabanı artı tabanın kuvvetine işaret koyarak hesaplar.
  - `pow`: **tam iki sayının ortasına düşen kuvvetler** ((k²)^1,5 = k³, 3³⁴: 54 bitlik tek sayı) çift olana
    yuvarlanmıyordu (30 durumun 15'i). Kuvvet, bir tam sayı çarpı ikinin kuvveti olduğunda (üs n/2ᵏ, k ≤ 5; taban
    s^(2ᵏ)·2ᵉ) temel onu o tam sayının kendisinden yuvarlar (128 bite kadar).
  - `atan2`: bölümün en küçük sayının altına indiği yerde sıfırın işareti (y eksiyken +0).
  - `sinh(−0)` (2 Aralık 2026, plan/geometri.md'nin koşusunda bulundu): kitaplığın çok küçük girdi yolu birleşik
    çarpımı öykünür; birleşik çarpımı olmayan x86-64'te −0'a +0, olanda −0 veriyordu. Yanıt işlemciye bağlıydı.
    `elementary.json`'ın özel durumu bu makinede kırmızıydı. Temel ±0'ı kendisi döndürür.
- **Bağımsız başvuru:** `scripts/fixtures/numeric_elementary.py` → `fixtures/numeric/v1/elementary.json`, 8 176 durum.
  Değer mpmath ile 320 ve 640 bitte hesaplanır ve ikisi aynı sayıya yuvarlanmalıdır; tam değerler kesirden
  yuvarlanır; özel değerler standardın kural tablosundan yazılır. Girdiler: ondalık derece ve gradın radyanı, çok
  turlu semtler, π/2'nin katlarının komşuları, 2⁻¹⁰⁷⁴…2¹⁰⁰⁰; çizim ve milimetre koordinat farkları; subnormal ve en
  büyüğe yakın sonuçlar; tam üsler, eksi taban, tam orta noktalar. Sınama bit bitdir
  (`crates/shared/num/tests/all/elementary.rs`).
- **Çağıranlar:** `jsmath`'in dışa aktardıkları ve 66 dosyadaki doğrudan `libm` çağrıları temele bağlandı (`log` adı
  temelde `ln`'dir). `libm`'de kalanlar kesin IEEE işlemleridir (`sqrt`, `floor`, `ceil`, `round`, `fabs`, `fmax`,
  `fmin`, `remquo`); yedi crate'in artık kullanmadığı bağımlılık kaldırıldı. GeographicLib'in taşınan kodu (üretilen
  kopya) kendi `libm` çağrılarıyla kaldı.
- **Oynayan saklı çıktılar** (farkı okunarak yazıldı; sayı dışında hiçbir şey değişmedi):

  | Dosya | Değişen | En uzak | Not |
  |---|---|---|---|
  | `ground-answers.json` | 460 sayıdan 37 | uzunlukta 6·10⁻⁹ m, alanda 5·10⁻⁷ m² (1000 m²'de) | enlem ve boylam derece olarak tutulur; çift duyarlıklı derecenin adımı bu enlemde yerde 0,8 nm'dir, köşe başına o kadar oynar |
  | `svg/v1/cases.json` | 73 | 32 ulp (5,7·10⁻¹⁴) | |
  | `style/v1/cases.json` | 51 | 198 ulp (7,1·10⁻¹⁴) | |
  | `dxf-write/curved.dxf` | 402 sayıdan 30 | 32 ulp | bağımsız DXF denetimi (`dxf_write_reference.py`) yeşil |
  | saklanan iki IFC dosyası | birer sayı | 5·10⁻¹² | gerçek kuzeyin sinüsü (ızgara yakınsaması, 5,6·10⁻⁸ rad); bağımsız IFC okuyucuları yeşil |

  Ortak durumların (22 682) ve bağımsız başvurulara karşı sınamaların hiçbiri oynamadı.
- Araç metin dosyalarını da okur (`ulp_diff.py --text`: IFC, DXF; sayılar arasındaki her şey aynı olmalıdır).
- Koşulanlar: önceki adımlarla aynı takımlar; hepsi yeşil (önceden var olan kırmızılar aynı).

**Platformun yöntemleriyle yapılan çağrılar (28 Kasım 2026).** Hesap crate'lerinde `x.sin()`, `x.atan2(y)`,
`x.powi(n)`… biçiminde yazılmış 1 190 çağrı sayısal temele bağlandı (33 crate, 349 dosya; mekanik dönüşüm,
derleyiciyle denetlendi: float32 ve ikili sayı türünün yöntemleri olduğu gibi bırakıldı). `powi` temelde tam üssün
doğru yuvarlanmış kuvvetidir (kare, sayının kendisi ve tersi tek kesin işlemdir; `10ⁿ` artık çarpımların birikmiş
hatasını taşımaz).

- Kalan platform çağrıları (`sin` 36, `cos` 38, `tan` 3, `sin_cos` 7, `atan2` 6, `exp` 1, `ln` 2, `log10` 1, `powf` 2, `powi` 3, `hypot` 3) masaüstü crate'lerinin float32 ekran çizimidir; bekçi sayıyı tutar.
  Bunlardan altısı sınırı aşan üç üretim dosyasındadır (`arch_audit.rs`, `arch_tools.rs`, `casework.rs`): dönüşüm o
  satırları uzatıp dosyayı büyütüyordu; dosyalar bölünürken geçer (BK-40). Aynı nedenle iki dosyanın dosya içi
  sınama modülü kendi dosyasına taşındı (`sections/tests.rs`, `geopackage_tests.rs`).
- Hiçbir ortak durum ve hiçbir saklı çıktı oynamadı. Koşulanlar: önceki adımlarla aynı takımlar; hepsi yeşil
  (önceden var olan kırmızılar aynı).

**Adlar (28 Kasım 2026).** Davranışı değişmeyen yardımcılar kendi adlarını aldı; tanımları `kentos-num`'dadır,
`jsmath` onları yeniden dışa aktarır: `js_hypot` → `hypot` (890 kullanım), `js_min`/`js_max` → `minimum`/`maximum`,
`js_min_all`/`js_max_all` → `minimum_of`/`maximum_of`, `js_sign` → `sign`, `js_floor` → `f64::floor` (1 969
kullanım). Bekçideki `js_` sayısı 4 489'dan 2 000'in altına indi. Kalanlar davranış kararı ister: `js_round`
(159 yer), `js_cmp`, `truthy`/`or`, `stable_sort`, `js_hypot_n` ve metin yardımcıları.

**Yuvarlama kuralı adını aldı (28 Kasım 2026).** `js_round` (ve `style` crate'indeki ikinci kopyası) tek tanım oldu:
`kentos_num::round_half_up`, en yakın tam sayı, yarım +∞'a (2,5 → 3; −2,5 → −2). Bu bir kafesin kuralıdır: piksel,
ızgara hücresi ve adım bir başlangıçtan sayılır; değer tam sayı kadar kayınca sonuç da o kadar kayar, sıfırın iki
yanında da. Gösterilen ya da ondalık olarak saklanan değer ise yarımı sıfırdan uzağa yuvarlar (`f64::round`, gösterim
kuralı, ADR 0149). İkisi yalnız eksi yarımlarda ayrışır. 201 kullanım yeniden adlandırıldı; davranış aynı.

Kullanımların dökümü (159 çağrı yeri):

| Ne yapıyor | Yer | Doğru kural |
|---|---|---|
| Adıma oturtma (`round(v / adım) · adım`: ızgara, 15° açı adımı) | 11 | yarım yukarı (kafes) |
| Tam sayıya çevrilen (indeks, adet, piksel, milisaniye, renk baytı) | 24 | çoğu yarım yukarı; eksi olamayanlarda fark yok |
| Ondalık basamağa yuvarlama (`round(v · 100) / 100`: yüzde, saydamlık, etiket değeri) | 46 | değer: yarım sıfırdan uzağa; tek tek geçecek |
| Öbür (tohum, arayüz değeri, logaritmik adım…) | 78 | tek tek |

Değer yuvarlayan yerlerin geçişi sonuçları eksi yarımlarda değiştirir; her biri kendi durumlarıyla gelir (açık).

**Değer kuralı: `kentos_num::round_half_away` (30 Kasım 2026).** En yakın tam sayı, yarım sıfırdan uzağa (2,5 → 3;
−2,5 → −3); kesin IEEE işlemi (`f64::round`), −0'ı korur. Geçiş yer yer, her biri kendi durumlarıyla:

- **İfade dilinin `yuvarla`'sı.** Dil, yarımı yuvarlamadan önce sayıyı bir epsilon kadar sıfırdan uzağa iter (1,005 →
  1,01); bu itme eksi yarımların çoğunu zaten sıfırdan uzağa götürüyordu, ama itmenin oynatamadığı tam yarımlar
  vardır: on iki basamakta binler mertebesindeki bir sayı, adımı ½ olan bir çift duyarlıklı sayıya ölçeklenir
  (`yuvarla(-3912.7322606237167, 12)`: eski kural −3912,732260623717, yazılı kural −3912,732260623718). Başvuru
  `scripts/fixtures/expression_language.py`'nin `yuvarla`'sıdır: aynı float adımları, yarımın kararı çarpımın kesin
  değerinde (`fractions`; Python'un `round`'u yarımı çifte götürür, kullanılmadı). On durum eklendi (`language.json`
  128 → 138 durum); yeni durum eski kuralla kırmızıydı. Dondurulmuş eski değerlendirici (`tests/reference`) aynı
  kurala geçti, değişikliği yanında yazılı; TypeScript'ten kaydedilmiş 40 000 yanıtın (`v1/cases.json`) hiçbiri
  oynamadı.
- **Stilin etiket ve lejant sayıları** (`classify::rounded`, `thematic::legend_number`). Kayıttaki tek eksi yarım
  oynadı: −0,125 ile 0,125 arasındaki sınıfın etiketi “-0.12 – 0.13” idi (eski kuralın asimetrisi), şimdi
  “-0.13 – 0.13” (`fixtures/style/v1/classify.json`, notunda yazılı). Elle hesaplanan sınama eski kuralla kırmızıydı.
  `rounded` aynı zamanda stil pencerelerinin alanlarını yazar; onlar da değer kuralıyla.
- **Stil pencerelerinin değerleri:** saydamlık, yüzde alanları, yakınlaştırma yüzdesi, kesik uzunlukları, adımla
  değişen alan (milyonda bire temizlik). Artı değerlerde iki kural aynıdır; milyonda birde tam yarım çift duyarlıklı
  sayıyla pek çıkmaz, bunlar için ayrı durum yazılmadı.
- **Bulut hücresinin ve yerleşimin yerel kopyaları:** iki dosya kuralı `(x + 0,5).floor()` diye kendisi yazıyordu
  (0,49999999999999994'ü 1'e götürür). Saniye, dakika ve piksel kafestir (`round_half_up`), yükleme yüzdesi değerdir
  (`round_half_away`); üreteçler (`cells_cases.py`, `layout_cases.py`) aynı kuralları kesin değer üstünde yazar,
  `--check` farksız.
- **Çekirdeğin yazdığı değerler:** çatının kot ve eğim yazısı (`level_words`, `slope_words`), iniş borusunun çapı,
  kirişin ölçüsü, mühendislik ayak-inç yazımı, nesne izlemenin açıları, plan tanımanın nanometre temizliği (çekirdekte
  ve Mimari'nin tanıma komutunda). Elle hesaplanan durumlar: −0,125 m'nin kotu “-0.13” (eski “-0.12”), −1,375 m'nin
  “-1.38”, %−32,25 eğimin yazısı “%-32,3”; eski kuralla kırmızıydı. Tanıma komutunun ortak durumları ve masaüstünün
  çatı satırları değişmeden geçti.
- **SVG çekirdeğinin yazdığı sayılar:** yolun koordinatları (`path::fixed`), modelin sayıları (`model::n`, üç
  basamak), iz sürmenin noktaları, içe almanın çizgi kalınlığı, kesikleri, saydamlığı ve sayfa boyu. Eksi koordinat
  SVG'de olağandır: −0,0625 eskiden “-0.062”, şimdi “-0.063” (elle hesaplanan sınama eski kuralla kırmızıydı);
  dondurulmuş yanıtların (`fixtures/svg/v1/cases.json`) hiçbiri oynamadı.

Sayım (30 Kasım 2026): 34 değer yeri `round_half_away`'e geçti (ilk dökümün 46'sı sınama kopyalarını ve aynı
satırdaki iki çağrıyı ayrı sayıyordu). Üretim kodunda kalan 97 `round_half_up` kafestir: ızgaraya ve açı adımına
oturtma, piksel ve hücre, indeks ve adet, yinelenen noktaların anahtarı (milimetre, nanometre ızgarası), tohum, renk
baytı, sembol yamasının adım anahtarı. Bulut hücresinin ve yerleşimin kendi yazdığı iki kopya kalktı.

**`jsmath` silindi (28 Kasım 2026).** 446 dosya adları doğrudan `kentos_num`'dan alıyor; `log` adı `ln` oldu, π ve
2π de temelden gelir. Taşımadan kalan beş yardımcı (`js_cmp`: NaN'ı eşit sayan karşılaştırma; `truthy` ve `or`:
sıfır ve NaN'ı “verilmemiş” sayan sınama; `stable_sort`: böyle bir karşılaştırmayı taşıyan sıralama; `js_hypot_n`:
çok parçalı uzunluk) `kentos_num::port`'ta toplandı: her biri kendi yazılı kuralını ya da açık bir koşulu
bekliyor, bekçi kullanımlarını sayıyor. Davranış aynı.

### 7. Geçişin ortaya çıkardıkları

Bir işlevin son basamağı değişince sonucu milimetre oynayan hesap, o basamağa güvenmemesi gereken bir hesaptır. Böyle
her yer kaynağında düzeltilir; tolerans büyütülmez.

**Raster oturt'un öntanımlı pikseli (28 Kasım 2026).** `js_hypot` bağlanınca 22 682 ortak durumdan ikisi oynadı:
ince plaka ile oturtulan rasterin çıktı ızgarasının köşesi 1,4 ve 2,3 mm kaydı.

- **Neden:** ızgaranın köşesi piksel boyunun katına oturtulur (ADR 0204 §6) ve köşe orijinden sekiz milyon piksel
  uzaktadır. Öntanımlı piksel boyu, dönüşümün komşu piksellerdeki değerlerinin farkından hesaplanıyordu; o değerler
  milyonlarca metrelik koordinatlardır, son basamakları bir nanometredir, yarım metrelik pikselin farkı milyarda bire
  kadar doğrudur. Milyarda bir, köşede milimetredir. İnce plakanın denklemleri de yer değiştirmeyi bütün olarak
  (`hedef − piksel`, milyonlarca metre) çözüyordu.
- **Üretecin notu** bunu biliyordu (“son basamaklar köşeyi milimetrenin kesri kadar oynatır”) ve bu durumlara 10⁻³ m
  tolerans vermişti; gerçek gürültü birkaç milimetreydi, durumlar şans eseri sınırın içindeydi.
- **Düzeltme:**
  - `Georef::forward_offset`: dönüşümün sabiti eklenmeden önceki değeri (raster boyutunda bir sayı). Öntanımlı piksel
    onun farklarından hesaplanır (`warp::default_pixel`).
  - `Sheet::solve` denklemleri iki merkezin birbirine taşınması çevresindeki yer değiştirmeler için çözer; taşımayı a₀
    taşır. Lastik levhanın çizimdeki kullanımında (yer değiştirme küçük) sonuç değişmez.
  - Üreteçler aynı tanımı izler (`fwd.local`).
- **Sonuç (ölçüldü):** başvurunun kendi köşe değerleri, gürültüsü giderilince 0,3–0,8 mm oynadı (dört durum). Ürün ile
  bağımsız başvuru arasındaki köşe farkı şimdi en çok 3·10⁻⁸ m (ince plaka), 10⁻⁸ m (projektif, polinom 3); bu
  durumların toleransı 10⁻³'ten öbürleriyle aynı 10⁻⁶'ya çekildi. Hedefleri başka sistemden taşınan tek durumda 10⁻³ kaldı:
  orada PROJ ile KentOS'un izdüşümü hedeflerde nanometre ayrışır ve köşe bunu aynı oranda büyütür (tasarımın kendi
  duyarlılığı; kayıt pikseli saklar, aynı piksel verilince ızgara aynıdır).
- Yeniden projeksiyonun öntanımlı pikseli altı anlamlı basamağa yuvarlandığı için (`six_figures`) etkilenmez.
- Açık: `fixtures/raster/v1/georef.json` üretecinin denetimi bu değişiklikten önce de farklıydı (ortamın GDAL sürümü);
  dokunulmadı.

**Eşit uzunluktaki kaçış yolları (28 Kasım 2026).** Mimari denetim olgularının saklanan dosyasında
(`fixtures/audit-facts/v1/mimari.json`) uzunluk hesabı değişince iki odanın kaçış yolu başka köşeden başladı: değişen
son basamak değil, seçimin kendisiydi.

- **Neden:** kapısı bir kenarının ortasında olan odada iki köşe kapıya aynı uzaklıktadır (8 − 4,45 ve 11,55 − 8: ikisi
  de 3,55 m, çift duyarlıklı sayı olarak bir son basamak ayrı). “En uzak başlangıç” ve “en yakın düğüm” seçimleri
  uzunlukları tam karşılaştırıyordu (`max_by`, `min_by`); hangi köşenin seçileceğine toplamların son basamağı karar
  veriyordu. Saklanan dosyada iki odada ilk köşe, birinde son köşe seçiliydi: tutarlı bir kural yoktu.
- **Düzeltme** (`kentos_domain::escape`): bir nanometreden az ayrışan yürüyüşler aynı uzunlukta sayılır
  (`SAME_WALK`). Aynı uzunluktakilerden en uzak aranırken sıradaki son, en yakın aranırken ilk alınır; bu, kodun
  kesin eşitlikte zaten yaptığıdır (`max_by` eşitlerin sonuncusunu, `min_by` ilkini verir), yalnız artık son basamağa
  bağlı değildir. Kapıların çıkışında var olan kural (önce dışarı açılan, sonra kalıcı kimlik) aynı toleransla
  uygulanır.
- **Sonuç:** saklanan dosyada üç sayı değişti (iki odada başlangıç köşesi 4,45 → 11,55; uzunluklar, 11,481 m ve
  4,881 m, aynı). Sınaması: `walks_as_long_are_chosen_by_their_order_not_by_their_last_places`. Ortak durumların hiçbiri
  değişmedi.

### 8. Sıralama tam sıralamadır: `f64::total_cmp` (sahibin kararı, 29 Kasım 2026)

- **Önce:** taşınan sıralamalar JavaScript'in `(a, b) => a − b` karşılaştırmasını taşıyordu (`cmp_nan_equal`: NaN
  her şeye eşit; −0 ile +0 eşit) ve bu tam sıralama olmadığı için kendi kararlı birleştirme sıralamasını
  (`sort_stable`) istiyordu: Rust'ın sıralaması tam olmayan karşılaştırıcıda paniğe gidebilir.
- **Karar:** sayılar `f64::total_cmp` ile sıralanır (IEEE 754'ün `totalOrder`'ı): −0 +0'dan önce, NaN sonsuzların
  dışında, yeri her girdide belli. Sıralama Rust'ın kararlı `sort_by`'ıdır. 49 karşılaştırma (geometri, SVG ve stil
  çekirdekleri) çevrildi; `a − b` biçimi `a.total_cmp(&b)`, zincirli olanlar `then` ile (earcut'ın deliklerini
  x, y ve eğimle sıralayan karşılaştırma dahil). Seçimin elle yazılmış NaN-eşit karşılaştırması da aynı kurala
  geçti. `cmp_nan_equal` ve `sort_stable` silindi.
- **Fark:** yalnız NaN ve işaretli sıfır taşıyan girdide. Sonlu sayılarda `a − b` sıfırsa `a = b`'dir (kademeli
  taşma), bu yüzden başka hiçbir sonuç değişmez: uygulama katmanının 711 sınaması ve bütün ortak durumlar,
  geometri (796), SVG (378), etkileşim (1 028) sınamaları değişmeden geçti.

### 9. Adlı toleranslar: `kentos_num::tol` (29 Kasım 2026, BK-51)

**Ölçüm.** Sınama kodu dışında 2 217 çıplak tolerans literali var: `1e-9` 1 307, `1e-6` 424, `1e-12` 419, öbürleri 67.
686'sı geometri çekirdeğinde, 565'i uygulama katmanında. Ayrıca 250 yerel adlı sabit var; aynı anlamı ve değeri taşıyan
sabitler `EPS`, `SAME`, `TIE`, `SLACK`, `ON`, `TOUCH` gibi onlarca ayrı adla yazılmış. Bir `1e-9`'un metre mi, radyan mı,
eğri parametresi mi olduğu çevresi okunmadan anlaşılmıyor.

**Kaynak.** OpenCASCADE'in `Precision` sınıfı (bu makinede 7.9.3'ün `Precision.hxx`'i okundu) toleransı ölçtüğü şeye
göre adlandırır:
- `Confusion()` 10⁻⁷: iki nokta çakışır, vektör sıfırdır. Değer kullanıcı birimindedir; belge, milimetre için
  ayarlandığını ve kilometreyle çalışan haritacılıkta aynı sayının 0,1 mm anlamına geldiğini söyler.
- `Angular()` 10⁻¹²: iki açı aynıdır; birim vektörlerin skaler ve vektörel çarpımları da bununla sınanır, çünkü küçük
  açıda sinüs ile açı birdir.
- `Intersection()` ve `Approximation()`: `Confusion`'ın yüzde biri ve on katı.
- `PConfusion(T)`: parametre uzayında `Confusion / T`. Belge, parametre toleransının tek bir değerle doğru
  verilemeyeceğini ayrıca uyarır.

**Karar.**
- `kentos_num::tol` toleransı ölçtüğü şeyle (`Measure`: uzunluk, açı, oran) tutar. Değeri ölçüsüyle okunur:
  `metres()`, `radians()`, `ratio_value()`. Başka ölçüyle okunan tolerans derlemede (sabitte) reddedilir.
- Sözlük KentOS'un bugünkü değerleridir; bir ad hiçbir yanıtı değiştirmez:
  - `SAME_PLACE` 10⁻⁹ m: iki yer bir sayılır.
  - `TOUCH` 10⁻⁶ m: köşeye, kenara ya da yüze değer; kesişim çekirdeğinin toleransı.
  - `NO_LENGTH` 10⁻¹² m: altındaki uzunluk yoktur.
  - `PARALLEL` 10⁻¹²: birim vektörlerin vektörel çarpımı; `Angular` ile aynı değer.
  - `ANGLE` 10⁻¹² rad.
- KentOS'un birimi metredir. Bu yüzden çakışma toleransı OpenCASCADE'inkinden (birim başına 10⁻⁷) küçüktür. Ölçüldü:
  dik koordinatlarda kuzey yaklaşık 4,4 · 10⁶ m'dir; orada bir çift duyarlıklı sayının adımı 2⁻³⁰ ≈ 9,3 · 10⁻¹⁰ m'dir.
  `SAME_PLACE` o büyüklükteki iki koordinatın farkında yaklaşık bir adımdır. Değer değiştirilmedi (ADR 9403 §7: tolerans
  büyütülerek hata örtülmez).
- **Bağlanan:** geometri çekirdeğinin belgesi bu anlamlardan birini birebir söyleyen 36 yerel sabiti değerini sözlükten
  alır (14'ü `SAME_PLACE`, 18'i `TOUCH`, ikisi `PARALLEL`, biri `ANGLE`, biri `NO_LENGTH`). Yerel adlar ve kullanımları
  kaldı. 1 183 sınama geçti.
- **Bağlanmayan, gerekçesiyle:**
  - göreli toleranslar (ölçeğin ucu, çembere yakınlık, duvar kesimi);
  - matrisin payı olan tekillik sınırları (`SINGULAR`, uydurmanın `COLLINEAR`'ı);
  - yinelemenin durma ölçütleri;
  - piksel gürültüsü;
  - başka değerli olanlar (kiriş 10⁻⁴ m, kare olmanın sinüsü 10⁻⁶);
  - belgesi olmayan yerel sabitler.
  Hepsi başka türden ya da anlamı okunarak verilecek kararlardır.
- **Yeni kod** çıplak tolerans yazmaz, sözlükten alır. Dokunulan dosyanın çıplak toleransları da aynı işte ad alır.
  Sözlükte olmayan bir anlam önce buraya ve sayısal politikanın §5'ine yazılır.
- **Bekçi yok.** Aynı literal ölçek çarpanı olarak da yazılıyor (`* 1e-6`: mm² → m²); sayaç toleransı ondan ayıramaz.
  Kural sınama yerine incelemeyle tutulur.

## Modül ve kanal tablosu

| İş | Mimari | Harita | Yol | CBS | MCP | Python | Eklenti | Yapay zekâ ajanı |
|---|---|---|---|---|---|---|---|---|
| Sayısal temel | var | var | var | var | var: aynı çekirdek | var: aynı çekirdek | var: aynı çekirdek | var: aynı çekirdek |

Hesap tek çekirdektedir; her modül ve kanal aynı işlevi çağırır.
