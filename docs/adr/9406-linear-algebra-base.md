# ADR 9406: Tek lineer cebir temeli (`kentos-linalg`)

- **Durum:** kabul edildi (2026-12-02), uygulandı (GM-01 … GM-09, 3 Aralık 2026). Yön sahibin kararıdır;
  ayrıntılar bu ADR'nin varsayılanlarıdır. Plan: [plan/geometri.md](../../plan/geometri.md) GM-01 … GM-09.
- **Kural:** CLAUDE.md §14 (tek hesaplama kaynağı, uzunluk `kentos_num::hypot`, platform matematiği yok), §23 (sayısal
  doğruluk), §3 (yeni bağımlılık gerekçe ister), §6.2 (sıcak yol).
- **İlgili:** [ADR 9403](9403-numeric-base.md) (sayısal temel; `hypot`, adlı toleranslar),
  [ADR 9401](9401-correctness-fixes-from-the-review.md) §9 (iki `Vec2`), [plan/bakim.md](../../plan/bakim.md) BK-51
  (düzlemin aritmetiği bir kez), [ADR 9407](9407-xyz-geometry.md) (XYZ geometri; bu temelin `Vec3`'ünü kullanır).
- **Ürün:** göç davranışı değiştirmez. Bu ADR'nin §5'inde adı geçen doğruluk düzeltmeleri ayrıdır: her biri kendi
  commit'inde, önce kırmızı olan bir sınamayla gelir. **`.kcad`:** değişmez. **Sözleşme:** değişmez.

## Bağlam

Sahibin isteği (2 Aralık 2026): “Lineer cebir matris ve geometri matematiği ve kütüphanelerini ve kodlarını incele,
tekrar olmasın ve performans yüksek olmalı”.

BK-51 (29 Kasım) düzlemin beş işlemini (`sub`, `add`, `dot`, `cross`, `dist`) `geometry-core`'un `vec2`'sine topladı ve
metni birebir aynı 68 kopyayı ona bağladı. Bu işin dışında kalanlar şunlar: metni farklı ama işi aynı olan kopyalar,
3B vektörler, matrisler, çözücüler ve özdeğer hesabı. Kod incelemesinin ölçümü aşağıda; yöntemi ve okunan dosyalar
plandadır.

## Ölçüm (2 Aralık 2026, `main` `97e5ae393`, sınama kodu dışında; betik plan/geometri.md Ek A)

### Hazır kitaplıklar

| Kitaplık | Nereden geliyor | Kim kullanıyor |
|---|---|---|
| `nalgebra` 0.35, `i_overlay` 8.1, `earcutr` 0.5, `geometry-predicates` | `ifc-lite-geometry` 28.3 | yalnız IFC okuyucusunun geometrisi (`kentos-ifc`, `geometry` özelliği) |
| `glam` 0.34.3 | çalışma alanı | yalnız arayüz kitinin `spatial/view_cube.rs`'i (f32) |
| `glam` 0.25 | `iced` | GPU tarafı (f32) |
| `libm`, `pxfm` | çalışma alanı | `kentos-num`'un altında; aşkın işlevler |

KentOS'un kendi hesabı hiçbir lineer cebir kitaplığı kullanmıyor; her modül kendi kodunu yazmış. **Düzeltme:** kilit
dosyasındaki `glam` 0.30–0.33 derlenmiyor. Bunlar `nalgebra`'nın zayıf (`?/std`) isteğe bağlı özellikleri; yalnız
kilitte listeleniyorlar.

### Kopyalar

| Ne | Kaç | Nerede |
|---|---|---|
| Yoğun Cholesky | 5 | `survey/adjust/linalg.rs:57`, `survey/adjust/session.rs:38`, `survey/adjust/gnss.rs:212` (3×3), `raster/src/remote/classify.rs:101`, `pointcloud/src/ops/network.rs:256` (`Vec<Vec<f64>>`) |
| Kısmi pivotlu Gauss / LU | 6 | `ops/georef.rs:258`, `ops/rubber.rs:279`, `road/src/profile/propose.rs:157`, `ops/fit.rs:411` (8×8), `ncz/src/sheet.rs:390` (4×4), `raster/src/solve.rs:19` (LU) |
| Gauss–Jordan, büyüklüğe bakmadan ilk uygun satırla | 1 | `ops/arch_bonds.rs:402`. Matris R·Rᵀ simetrik ve pozitif tanımlıdır, yani Cholesky'nin işidir |
| Cramer 3×3 | 1 | `geom/tangent_circle.rs:201` |
| Kapalı biçim simetrik 2×2 özdeğer | 7 | `map/map_survey_network.rs:280`, `road/src/alignment/trace.rs:164`, `survey/adjust/horizontal.rs:589`, `ops/warp.rs:319`, `ops/spatial_stats/centers.rs:355`, `geom/hatch_boundary.rs:648`, `formats/src/geom.rs:245` |
| Jacobi özdeğer | 1 | `map/pointcloud_register.rs:54` |
| Rz·Ry·Rx döndürme | 2 (metni aynı) | `pointcloud/src/ops/network.rs:297`, `map/pointcloud_register.rs:280` |
| Yerel vektör yardımcısı (`unit`, `cross`, `sub`, `length`, `dot`, `lerp` …) | 129 tanım, 86 dosya (107 düzlem, 22 uzay) | en çok `geometry-core` (57), `native/domain` (11), `native/application`, `road`, `svg-core` (10'ar) |
| 3B vektör türü | 8 ayrı biçim, ortak tür yok | `scene3d/src/math.rs:4` `V3`, `formats/src/dxf/entity.rs:13` `P3`, `pointcloud_register.rs:35` `P`, IFC'nin iki dosyası, `model-view/src/caps.rs`, `render/scene3d/src/shadow.rs`, `dwg/src/regions.rs` (demet) |
| Dönüşüm gösterimi | 9 tür, 4 sıra | `geom/affine.rs:10` ve `svg-core/src/path.rs:14` `[a,b,c,d,e,f]`; `style-library/src/picture.rs:50` aynısı f32; `formats/src/geom.rs` `Tf` yapısı ve `Similarity`; raster'ın GDAL sırası `[x₀,a,b,y₀,c,d]` (`contracts/src/gis/raster.rs:588`); `pointcloud/src/ops/transform.rs:21` satır düzenli 4×4; `scene3d/src/math.rs:42` sütun düzenli 4×4; `ifc/src/underlay.rs:56` 2×2 + öteleme + ayrı Z çarpanı; `sheet/src/projection.rs` kamera |

### Aynı işin farklı kuralları

- **Tekillik:** on kural var. Kendi köşegeninin 10⁻¹⁰'u (`linalg.rs`), `> 0` (`session.rs`), kendi köşegeninin
  10⁻¹²'si (`classify.rs`), en büyük köşegenin 10⁻¹²'si (`georef.rs`), en büyük sayının 10⁻¹²'si (`rubber.rs`,
  `propose.rs`), en büyük sayının 10⁻¹³'ü (`raster/solve.rs`), dışarıdan verilen sınır (`fit.rs`), tam sıfır
  (`ncz/sheet.rs`), mutlak 10⁻¹⁴ (`tangent_circle.rs`), mutlak 10⁻⁹ (`arch_bonds.rs`, `COEF`).
- **Birim vektörün sıfır uzunluğu:** altı ayrı davranış var.
  - `l > 0` ise sonuç, değilse yok;
  - `l > 10⁻¹²` ise sonuç (bir metre birimiyle karşılaştırılıyor);
  - `l ≥ SAME` ya da `l > SAME`;
  - vektörün kendisi ya da sıfır vektörü;
  - `given_or(l, 1)` ile bölme;
  - denetimsiz: sıfırda NaN. Örnekler: `ops/fillet.rs:64`, `ops/edgematch.rs:217`, `native/domain/src/room_walls.rs:237`,
    `road/src/swept.rs:86`.
- **2×2 özdeğerin küçüğü:** dört kopya onu `(p+s)/2 − kök` farkıyla buluyor. Çok yassı bir elipste (uzun ve dar bir
  hata elipsinde) bu fark sayının son basamaklarını siliyor. Yalnız `centers.rs` iptalsiz yolu kullanıyor:
  `det / büyük`. `horizontal.rs:589` ve `centers.rs:355` uzunluğu `hypot` yerine kareler toplamının kökü olarak
  alıyor.
- **Uzunluk:** hesap crate'lerinde `hypot` yerine elle yazılmış 103 kök adayı var (83'ü iki, 20'si üç terimli). Beş
  yerde de `dot(v, v).sqrt()` var. Bekçi bu kalıbı saymıyor. Hepsi uzunluk değil; her biri okunacak.
- **Bellek ve iş:** `georef.rs:241` aynı normal matrisi her sağ taraf için baştan eliyor (iki kez). Beş çözücünün
  matrisi `Vec<Vec<f64>>`'tir (`georef.rs`, `rubber.rs`, `propose.rs`, `network.rs`, `arch_bonds.rs`). Her satırı ayrı
  ayrılır, önbellek dostu değildir.
- **3B uzunluk:** `kentos-num`'da doğru yuvarlanan 3B uzunluk yok. `hypot_n` taşıma kalıntısı, yeni kullanım
  almıyor. Bu yüzden `scene3d` ve öbürleri `dot(v,v).sqrt()` yazıyor, `length_3d` de `hypot(hypot(dx,dy), dz)`
  (`ops/elevation.rs:190`).

## Karar

### 1. Yeni crate: `kentos-linalg` (`crates/shared/linalg`)

- **Bağımlılık:** yalnız `kentos-num`. `#![forbid(unsafe_code)]`; sınama dışında `unwrap`, `expect` ve `panic` yok.
  Platform matematiği yok (`clippy.toml`, `make guard`). Bütün hesap crate'leri (`geometry-core`, `road`, `raster`,
  `pointcloud`, `scene3d`, `model-view`, `ifc`, `svg-core`, `formats`, `ncz`, `sheet`) onu kullanır.
  Bağımlılık yönü bekçisine (`scripts/arch/deps.mjs`) ve modül bağları tabanına eklenir. Yapıldı (2 Aralık 2026,
  GM-02): bekçinin `only` kuralıyla `kentos-linalg` çalışma alanından yalnız `kentos-num`'a, `kentos-num` hiçbir crate'e
  bağlanır. Modül bağları tabanı masaüstünün klasörlerini sayar, bu crate'i değil; değişmedi.
- **Neden kitaplık değil:** sahibin kararı (2 Aralık 2026). Gerekçesi:
  - `nalgebra`'nın gerçek sayı katmanı platformun aşkın işlevlerini çağırır; bu §14'ün yasağıdır.
  - `glam` küçük f64 türlerini verir ama çözücüsü yoktur; uzunluğu da `kentos_num::hypot` değildir.
  - Her ikisi de her platformda aynı biti ancak tek tek sınanarak verebilir.
  - Gereken iş küçük ve bellidir: bugünkü kopyaların hepsi zaten bu boydadır.

### 2. İçerik

| Bölüm | Ne | Kaynağı (taşınan kod) |
|---|---|---|
| `vec` | `Vec2`, `Vec3`: `add`, `sub`, `scale`, `dot`, `cross`, `perp` (düzlem), `rotate` ve `mid` (düzlem, GM-07), `lerp`, `len` (`kentos_num::hypot` / `hypot3`), `len2`, `dist`, `dist2`, `try_unit(tol)`; düzlemin serbest işlevleri ve `cross_at(o, a, b)` (GM-07) | `geometry-core/src/vec2.rs` (`Vec2` taşınır; `geometry-core` onu aynı adla yeniden dışa aktarır, JSON bağı orada kalır) |
| `pt2`, `pt3` | Noktası dizi olan crate'ler için (`[f64; 2]`, `[f64; 3]`) `Vec2` ve `Vec3`'ün işlemleri, `try_unit` de: aynı sayı, `From` ile iki yönde (GM-07) | SVG çekirdeği, dikiş çizgileri, yolun örnekleri, uydurması ve hacim kesitleri, PDF kırpması, stil, 3B sahne, IFC, model görünümü ve nokta bulutu kaydındaki kopyalar |
| `mat` | `Mat2`, `Mat3`, `Mat4` (sütun düzenli, WGSL'in okuduğu gibi), `det2`, `det3` | `scene3d/src/math.rs` `M4` |
| `affine` | `Affine2` (`[a,b,c,d,e,f]`: x′ = a·x + c·y + e), `Affine3` (3×4), `rotation_zyx` (Rz·Ry·Rx), rasterin (GDAL) sırasına açık çeviriler `from_raster` / `to_raster` | `geom/affine.rs`, `pointcloud/src/ops/network.rs:297` |
| `small` | `solve<const N>` (kısmi pivotlu Gauss) ve `Pivot`, `sym2_eigen` (kapalı biçim; küçüğü §5'le iptalsiz), `sym_eigen<const N>` (Jacobi) | `ops/fit.rs`, `ncz/sheet.rs`, `tangent_circle.rs` (`det3` → `mat`), `pointcloud_register.rs:54`, `ops/warp.rs`, `geom/hatch_boundary.rs`, `map_survey_network.rs`, yolun en küçük kareler doğrultusu (`trace.rs`), biçim okuyucusunun elipsi (`formats/src/geom.rs`); hata elipsi (`horizontal.rs`) ve standart sapma elipsi (`centers.rs`) §5'le |
| `dense` | `Dense` (satır düzenli tek `Vec<f64>`), `Definite`, `Cholesky` (+ `L⁻¹` ve ters), `Lu` (bir kez ayrılır, tamponla çözülür); `Qr` çağıranı olmadığı için yazılmadı (GM-05) | `survey/adjust/linalg.rs`, `session.rs`, `gnss.rs`, `pointcloud/src/ops/network.rs`, `georef.rs`, `propose.rs`, `classify.rs`, `raster/src/solve.rs` (kalktı), `rubber.rs` |
| `sparse` | `Envelope` ve Cholesky'si (`EnvelopeFactor`), tersin zarftaki girdileri (`EnvelopeInverse`, Takahashi), `reverse_cuthill_mckee`, seyrek satırların Gram çarpanı (`GramFactor`: satır sırasıyla LDLᵀ, bağımlı satır düşer, en küçük normlu çözüm) (GM-06) | `survey/adjust/sparse.rs`, `ops/constraints/sparse.rs` (ikisi de kalktı; davranış aynı); mimari bağların en küçük değişimi (`arch_bonds.rs`, önce yoğun Cholesky'yle) |

- **`kentos_num::hypot3`:** doğru yuvarlanan 3B uzunluktur ve `kentos-num`'a eklenir (ADR 9403'ün kuralıyla).
  Bağımsız başvurusu `fixtures/numeric/v1/hypot3.json`'dur; üreteci yalnız Python'un `fractions`'ını kullanır.
  `Vec3::len` ve 3B uzunluk onu kullanır. Yapıldı (2 Aralık 2026, GM-01): 6 370 durum. Aynı ölçümde süre
  `hypot`'unkine eşit (8,9 ns'ye 9,2 ns), iki `hypot`'un yarısından az.
- **`kentos_num::diff_of_products`:** a·b − c·d'nin doğru yuvarlanmış değeridir ve `kentos-num`'a eklenir (ADR
  9403'ün kuralıyla, GM-09, 3 Aralık 2026). Simetrik 2×2'nin determinantı onunla hesaplanır (§5.1). Hızlı yolu
  çiftlerde hatasız çarpım ve hatasız toplamla çalışır, hata sınırı yuvarlamayı değiştiremiyorsa yanıt verir; kalanı
  tam sayılar yanıtlar. Bağımsız başvurusu `fixtures/numeric/v1/products.json`'dur (10 039 durum, iki yolda 600 tam
  eşit uzaklık). Süresi 6,3 ns, düz `a·b − c·d` 2,2 ns.
- **Düzlemin afin haritası dizidir** (GM-03, 2 Aralık 2026). `Affine2` `[f64; 6]`'nın adıdır, yeni bir tür değildir:
  sözleşme, JSON ve SVG onu dizi olarak taşır ve 76 dosya öyle kullanır. Sıra karışıklığını (bulgu A4) tür değil, tek
  çeviri önler: rasterin GDAL sırası çizimin sırasıyla yalnız `from_raster` / `to_raster`'da buluşur. Uzayın haritası
  `Affine3` ise adlı türdür (12 sayı, satır satır); sınırdan geçmez.
- **Tekillik kuralı adlıdır.** Her çözücü kuralı parametre olarak alır: `Pivot::Exact`, `Pivot::Absolute(v)`,
  `Pivot::RelativeToDiagonal(k)`, `Pivot::RelativeToLargest(k)`. Eşik yok etmeden önce okunur. Pivot yalnız boyu
  eşiğin üstündeyse kullanılır, bu yüzden NaN pivot reddedilir. Göçte her çağıran bugünkü kuralını korur. Kuralların
  birleştirilmesi ayrı bir karardır ve kendi ortak durumlarıyla gelir.
- **Çarpanı sıfır olan satır olduğu gibi kalır** (GM-04, 2 Aralık 2026). Tam aritmetik onu değiştirmez; sıfır kere
  sonsuz ise NaN yapardı. Altı yok etmeden beşi böyleydi, NCZ paftasınınki değildi. İki yol yalnız bir sıfırın
  işaretinde ayrılır, o da girdide −0 varken; ortak sınama bunu 40 000 sistemde gösterir. NCZ'nin girdisinde −0 ancak
  ekvatorda çıkar.
- **Cholesky'nin kuralı da adlıdır** (GM-05, 2 Aralık 2026): `Definite::Positive`, `RelativeToOwn(k)`,
  `RelativeToLargest(k)`. Pivot eşiğin üstündeyse kullanılır, NaN reddedilir; ret, denklemlerin belirlemediği ilk
  sütundur. Her çarpım girdisinden sırayla çıkarılır: dengelemenin, GNSS oturumlarının ve nokta bulutu ağının sırası.
  Yığındaki `small::cholesky`, `forward` ve `lower_inverse` aynı adımları atar.
- **Seyrek çözücülerin kuralı da `Definite`'tir** (GM-06, 2 Aralık 2026). Zarfın Cholesky'si ve Gram çarpanı kuralı
  parametre alır. Dengeleme `RelativeToOwn(1e-10)`, kısıt çözücüsü `RelativeToOwn(1e-14)` verir: bugünkü sabitleri.
  Gram çarpanında reddedilen pivot hata değildir; satır öncekilerin açıklığındadır ve düşer. Kod olduğu gibi taşındı,
  sayılar aynıdır.
- **`Qr` yok** (GM-05). Çağıranı yok: en küçük kareler bugün normal denklemlerle çözülüyor. QR, onu isteyen ilk işle
  gelir.
- **Döngüler dilimler üstündedir** (GM-05). Ayırma ve yerine koyma sınır denetimsiz döner, eşik tek geçişte okunur,
  pivot araması satır başına tek karşılaştırmadır. Sayılar aynıdır. Ortak LU, yerine geçtiği raster kopyası kadar
  hızlıdır (sayılar planda).
- **Sıfır uzunluğu adlıdır.** `try_unit(tol)` `Option` döner, tolerans `kentos_num::tol`'dan gelir. Sessiz sıfır
  vektörü ve NaN üreten yol bu crate'te yoktur. Kendi eşiğiyle yazılmış birim vektörler (0, `≥ 10⁻¹²`, `≥ 10⁻⁹`)
  adlı kurala bağlandı: on üçü `NO_LENGTH`'e, kalemin kilitleri `SAME_PLACE`'e (GM-07). Eşik değişince ayrılan tek
  yanıt, boyu eşiği aşmayan ya da sonlu olmayan vektörün yönüdür; her çağıran `None`'u zaten karşılar.
- **Komşu araması bu crate'in işi değildir.** 17 dosyadaki 18 hücre ızgarası ve dört hızlı tamsayı karıştırıcısı
  `geometry-core`'un deposunda (`store`) tek ızgaraya ve tek karıştırıcıya iner (plan GM-08; davranış değişmez).
  `scene3d`'nin köşe karıştırıcısı (`chunk.rs:318`) yerinde kalır, çünkü o crate `geometry-core`'a bağlı değildir.
- **Karıştırıcı tektir: tohumlu katlanmış çarpım** (`store::quick`, GM-08, 2 Aralık 2026). Her sözcük duruma XOR'lanır,
  2⁶⁴/π ile 128 bite çarpılır, iki yarı XOR'lanır; durum π'nin kesir bitlerinden başlar. Ölçümle seçildi: çarpım tek
  başına tam sayı kimlikleri (`f64` bitleri) tek kovaya, deponun eski karıştırıcısı bitişik hücreleri kovaların %2'sine
  topluyordu; bu ikisinde de çökmez, en hızlının 1–2 ns gerisindedir (sayılar planda). Altı kopyanın yerine geçti
  (sayımın dördü ile raster ve masaüstü etiketleri). Bir tablonun dolaşma sırası karıştırıcınındır: hiçbir sonuç ona
  dayanmaz (B3). Dayanan iki yer kimlik sırasına bağlandı.
- **Izgara tektir** (`store::grid`, GM-08, 3 Aralık 2026). Yerin hücresi her yönde `⌊(p − köşe) / kenar⌋`'dır; arama
  hücreleri sütun sütun, sütunun içinde satır satır, hücrenin içindekileri konuldukları sırayla dolaşır. Komşular tam
  sayıların ucunda biter. 22 ızgaranın yerine geçti (sayımın 18'i ve düzlem bölüntüsünün dördü); hücre boyları ve
  sonuçlar aynıdır. Hücreleri dolaşarak sonuç kuran dört yer, bütün hücre tabloları ters dolaştırılarak
  (`walking_backwards`) sınanır. Köşe noktaları 55'ten 32 ms'ye indi; standart karıştırıcıyla çalışan tek ızgara oydu.

### 3. Göç kuralı

- **Taşıma davranışı ölçülmeden değiştirmez.** Kopyanın işlem sırası ortak çözücününkiyle aynıysa göç bit bit
  aynıdır. Aynı değilse kopya ortak sıraya geçer ve fark ölçülür. İki sıra aynı sistemlerde karşılaştırılır: her adım
  kesirlerle tam hesaplanıp en yakın sayıya yuvarlanır. Ret değişmez; oynayan son basamaklar plana yazılır ve iki
  sıranın tam çözüme uzaklığı karşılaştırılır. GM-05'te üç kopya böyleydi:
  - sınıflandırıcının Cholesky'si önce topluyordu;
  - raster LU'su eşit pivotların ilkini seçiyordu;
  - kauçuk levhanın geri yerine koyması toplayıp bir kez çıkarıyordu.

  Mimari bağların Gauss–Jordan'ı bir yanlış da taşıyordu: kısa ama bağımsız bir satırı bölmeden bırakıyordu. O göç
  ayrı commit'tir ve önce kırmızı sınamayla gelir (§5'in kuralı).

  Saklanan çıktı oynarsa farkı `scripts/fixtures/ulp_diff.py` ile okunur ve ADR 9403 §6'nın kuralıyla yazılır.
  Beklenen değer başvurudan yeniden üretilir, koddan değil.
- **Birebir aynı kopya içe aktarılır.** Davranışı farklı olan kopya tek tek okunur ve ya adlı kuralıyla bağlanır ya da
  gerekçesiyle kalır.
- **Arayüz kiti ve GPU tarafı f32 kalır.** `ui/src/widget/mesh.rs`, `view_cube.rs`, `render/*` ve paftanın
  arayüzünün tutamakları (`sheet-ui/src/constraint.rs`) ekran hesabıdır, sonuç üretmez. Bekçinin sayımına girmezler.

### 4. Bekçi

`make guard`'a `scripts/dev/geometry_counts.py` eklenir. Hesap crate'lerinde, sınama kodu dışında üç şey sayar;
tabanları (`geometry_counts.baseline.json`) yalnız azalır:

- `helpers`: vektör türü imzalı yerel `unit`, `cross`, `dot`, `sub`, `add`, `len`, `length`, `lerp`, `dist`, `mid` …
  tanımları.
- `nested`: `Vec<Vec<f64>>` matris.
- `roots`: uzunluk biçimli `.sqrt()` (iki ya da üç karenin toplamı, `dot(v, v)`).

Dışarıda kalanlar `platform_math.py`'ninkilerdir: arayüz kiti, pafta ve 3B görünümün arayüzü, GPU tarafı, satıcı kodu.
Bunlara `kentos-linalg`'ın kendisi ve çekirdeğin adları yeniden dışa aktaran `vec2.rs`'i eklenir. Kalan her kopyanın
gerekçesi plandadır. Yerler `--list <sayaç>` ile okunur.

### 5. Doğruluk düzeltmeleri (ayrı commit, önce kırmızı sınama)

1. Simetrik 2×2 özdeğerin küçüğü iptalsiz hesaplanır: önce büyüğü (`mid + hypot(half, b)`), küçüğü
   `det / büyük`. Etkilenen yerler: hata elipsi (`horizontal.rs`, `map_survey_network.rs`), afin görüntüdeki elips
   (`warp.rs`, `hatch_boundary.rs`), standart sapma elipsi. Başvuru: Python `fractions` ile kesin özdeğer.
   - **Yapıldı** (3 Aralık 2026). Büyüklüğü büyük olan özdeğer kapalı biçimdendir (orta değer eksi değilse
     `mid + kök`, eksiyse `mid − kök`); öbürü determinantın ona bölümüdür. Determinant `kentos_num::diff_of_products`
     ile doğru yuvarlanır: iki kez yuvarlanmış `p·s − q·q` iptali geri getirir. Kesin özdeğerlerin başvurusu
     `fixtures/linalg/v1/sym2.json`'dur (1 200 durum); en uzak sonuç 2 sayıdır, eski formül yassı elipste 7,7·10¹⁶
     sayı uzaktaydı. Determinant sayılarını yitirdiyse (taşma ya da normal sayıların altı) eski fark kalır.
     Son iki kopya da bağlandı. Dengelemenin hata elipsinde küçük yarı eksen eski farktı: eksenlere hizalı yassı bir
     elipste 36 098 sayı uzaktaydı. Standart sapma elipsinin determinantı iki kez yuvarlanıyordu.
2. Sıfırda NaN veren birim vektörlerin çağıranları okunur. Sıfır uzunluk oraya ulaşabiliyorsa düzeltilir ve sınaması
   yazılır.
   - **Yapıldı** (3 Aralık 2026). Altı yerden beşinde çağıran boyu önceden denetliyor; sıfır ulaşmıyor. Yolun
     süpürülen alanında ulaşıyordu: doğrulama dingil aralığının yalnız sıfırdan büyük olmasını istiyor, harita
     koordinatında 10⁻¹³ m'lik aralık iki dingili aynı yere düşürüp NaN köşeler veriyordu. Yönler
     `pt2::try_unit(NO_LENGTH)`'ten alınır; yoksa sürüş `SweptError::Unresolved` ile reddedilir. Ret komutun
     kendisindedir, her kanal aynısını alır.
3. Uzunluk olan elle yazılmış kökler `hypot` / `hypot3`'e geçer. Saklanan farklar okunarak yazılır.
   - **Üç noktadan yay** (3 Aralık 2026). Şişkinliğin |u||v|'si (u·v, u × v)'nin `hypot`'udur (Lagrange
     özdeşliği): şişkinlik iki sayının tuttuğu açıdan çıkar, ortak hataları birbirini götürür. Dik açıya yakın en
     kötü hata 4 sayıdan 2'ye indi; ADR 0288'in tam değerleri tam kaldı.
   - **Yapıldı** (3 Aralık 2026). 140 kök `hypot`/`hypot3`'e geçti: hesap çekirdeği, paylaşılan crate'ler,
     uygulama, programlar ve sunucu. Bekçi karesi `powi`'yle yazılan kökleri de sayar (141 → 1). Kalan tek kök
     gölgeli kabartmanın normalidir: bayta yuvarlanan gölgede sonucu değiştirmez, karonun süresini %39 artırırdı.
     Noktası dizi olan crate'ler için `pt3::len` ve `pt3::dist` eklendi. Saklanan farklar okundu: NURBS teğetinin
     birim vektörü, kontrol noktası artığı, beş GNSS bazı ve nokta bulutu dönüşümünün kayması kesin değerin en yakın
     sayısına geçti; variogramın altı kutusunun ortalaması doğru yuvarlanmış uzaklıkların toplamıdır. Üreteçleri doğru
     yuvarlanmış başvuruya bağlandı.
4. Mimari bağların yok etmesi (`arch_bonds.rs`, ADR 0770 §4) pivot için büyüklüğe bakmadan ilk uygun satırı seçer
   (mutlak 10⁻⁹). Küçük katsayılı bir pivot öbür satırları büyütür. Birbirine 0,001°'den yakın iki satır bağımsız
   sayılır; tutarsızlarsa en küçük değişim kilometrelere çıkar. GM-05'te bulundu. Kuralı ADR 0770'le okunarak seçilir;
   başvuru üreteci (`arch_bond_cases.py`) de onunla değişir.
   - **Yapıldı** (3 Aralık 2026). Denklemler bağların sırasıyla Gram çarpanında sayılır (`Definite::RelativeToOwn`,
     pay `sin² 0,001°`): öncekilerin gerdiği yöne 0,001° içinde olan denklem, ADR 0770 §4'ün paralellik kuralıyla,
     yeni yön getirmez ve en az değişiklikte 1e-9 m içinde tutmalıdır; tutmazsa o bağ ve izdüşümünün dayandığı bağlar
     çelişkidir. Yok etme ve mutlak 10⁻⁹ kalktı; en az değişiklik aynı çarpandan çözülür. Pervazı duvarına dik ve
     0,0006° eğik iki çizgiye bağlı örnekte eski kod duvarı 95 km kaydırıp çözüldü diyordu; şimdi iki bağ çelişki
     olarak adlandırılır. Başvurunun (`arch_bond_cases.py`, kesirlerle) saklanan 59 durumu aynı.

## Modüller ve kanallar

| | Var / yok | Gerekçe |
|---|---|---|
| Mimari | var | duvar birleşimi, kesit, 3B görünüm, IFC aynı temelden hesaplar |
| Harita | var | ağ dengelemesi, GNSS, hata elipsi, georeferans, nokta bulutu kaydı |
| Yol (CAD) | var | boykesit önerisi, eksen uydurma, yüzey, kazı-dolgu |
| CBS | var | raster sınıflandırma ve enterpolasyon, mekânsal istatistik, dönüşümler |
| MCP, Python, eklenti, yapay zekâ ajanı | yok (dolaylı) | iç kitaplık; kullanıcıya açık komut değildir. Kanallar bu hesabı komutlar üzerinden, arayüzle aynı yoldan kullanır |

## Sonuçlar

- Bir hesabın matematiği tek yerdedir: tekillik, sıfır uzunluk ve uzunluk kuralları adlıdır, okunur.
- Yeni 3B iş (XYZ geometri, ADR 9407) ortak `Vec3`, `Affine3` ve `hypot3` üstüne kurulur.
- Bağımlılık eklenmez.
- `Vec<Vec<f64>>` kalkar; aynı matris iki kez çarpanlarına ayrılmaz.

## Doğrulama

- `kentos-linalg`'ın her işlevinin bağımsız bir başvurusu vardır: Python `fractions` / `decimal` ile kesin çözüm,
  `scripts/fixtures/linalg_cases.py`, `fixtures/linalg/v1/`. Sınır durumları:
  - tekile yakın matris;
  - büyük koordinat (4,4·10⁶ m) ve küçük ayrıntı;
  - yassı elips;
  - sıfır ve eksi sıfır;
  - NaN ve sonsuz girdi (sonuç değer olarak ret, panik yok).

  Seyrek sistemlerin başvurusu `sparse.json`'dur (GM-06, 656 durum): sıra, zarfın çarpanı, çözümü ve tersi, Gram
  çarpanı ve en küçük normlu çözüm.
- Göçte her kopyanın kendi crate'inin ortak durumları ve hedefli sınaması yeşildir.
- Başarım `--release` `#[ignore]` zamanlama sınamalarıyla, aynı veriyle, önce ve sonra ölçülür. Donanım, derleme ve
  commit ADR'ye yazılır (§6.1).
  - GM-05 (2 Aralık 2026; Intel Core i5-13500, Linux, `--release`, p50; önce `d656c20fd`, aynı makinede arka arkaya).
    Ölçümler:
    - Spline 1,889 → 1,920 s;
    - Kriging 1,046 → 1,052 s;
    - en büyük olabilirlikle sınıflandırma 0,644 → 0,637 s;
    - mimari bağların önizlemesi (400 duvar, 100 bağ) 10,66 → 10,80 ms;
    - mimari bağlarda yazma 21,10 → 21,11 ms.

    Ortak LU'nun döngüleri hızlandırılmadan önce Spline ve Kriging %4 ve %6 yavaştı.

## Kaynaklar

- LU, Cholesky ve Householder QR: G. H. Golub, C. F. Van Loan, *Matrix Computations*, 4. baskı (2013), bölüm 3, 4 ve 5.
  Uygulamaya geçerken başvurulan alt bölümler bu listeye eklenir.
- Simetrik 2×2'nin iptalsiz özdeğerleri ve Jacobi yöntemi: aynı eser, bölüm 8.
- Zarf Cholesky, sıra ve Takahashi: Cuthill–McKee 1969, George–Liu 1979, Takahashi–Fagan–Chin 1973. Atıfları
  `crates/shared/linalg/src/sparse/`'in dosya başlarındadır.
