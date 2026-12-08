# KentOS — Geometri planı: lineer cebir temeli ve XYZ geometri

Başlangıç: **2 Aralık 2026**, `main` `97e5ae393`. Sahibin isteği: “Lineer cebir matris ve geometri matematiği ve
kütüphanelerini ve kodlarını incele, tekrar olmasın ve performans yüksek olmalı, ayrıca haritacılıkta x y kot diye bir
kavram koymuşsun her zaman x y Z veya haritacılıkla ilgili yxz verisi tutmalı hem CBS hem de CAD uygulamaları elbette
kot kavramı var ama geometri motoru değil”.

Kararlar: [ADR 9406](../docs/adr/9406-linear-algebra-base.md) (tek lineer cebir temeli),
[ADR 9407](../docs/adr/9407-xyz-geometry.md) (geometri motorunda XYZ). Satır numaraları `97e5ae393`'ündür.

Sahibin kararları (2 Aralık 2026):

- **Nesne XY ya da XYZ.** Boyut nesnenindir. XYZ nesnenin her köşesinin gerçek bir Z'si vardır. Karışım sessiz olmaz:
  çalışma kotu verilir ya da sorulur. Eski verinin eksik Z'si “eksik kot” denetimiyle ve onarım komutuyla kapanır.
- **Kendi tek crate'imiz.** `kentos-linalg` yalnız `kentos-num`'a bağlıdır; hazır kitaplık alınmaz.
- **Noktalar `{x, y, z}`.** Sözleşmenin yeni nokta biçimi budur. Eski `zs`/`za`/`zb` okunur ve çevrilir. `.kcad`'in Z
  sütunu kalır; öbür türlerin Z'si adlı uzantıyla gelir.

Sahibin kararı (7 Aralık 2026): planın dilimlerinde görülen açıklar madde değil nottur, ilgili işe dokunuldukça yapılır;
dört iş yapılmaz. Bkz. “Bekleyen notlar (dokunuldukça)” ve ADR 9407 karar 37.

Kural: refactor davranışı değiştirmez. Doğruluk düzeltmesi ayrı commit'tir ve düzeltmeden önce kırmızı olan bir
sınamayla gelir. Her madde bir commit (büyük madde dilim dilim, her dilim bir commit); önce dokunulan crate'in hedefli
sınaması, sonra `make guard`. Yürütme sırayla ve tek elden yapılır; alt ajan için ayrıca sorulur. Yeni komut ya da
komut girdisi §9.2'nin bütünlüğüyle gelir (katalog, ortak durumlar, Python, MCP, ajan, eklenti, manifest; `yeni-komut`
becerisi).

## Nasıl incelendi

- **Okunan dosyalar:**
  - **Düzlem türü ve kot:** `geometry-core/src/vec2.rs`, `geometry-core/src/entity.rs`, `contracts/src/core/entity.rs`,
    `contracts/src/core/cad_edit.rs` (düzenlemenin kot alanları), `geometry-core/src/ops/elevation.rs`.
  - **Veri yolları:** `native/data/src/geom.rs`, `geometry-core/src/ewkb.rs`, `native/application/src/gis/gis_set.rs`,
    `kcad/src/columns.rs`, `kcad/src/decode/objects.rs`, `scripts/dev/kcad_frozen.py`, belirtim §3.6.1.
  - **CRS:** `geometry-core/src/crs.rs`, `crs/operation.rs`.
  - **Çözücüler, özdeğer ve dönüşümler:** ADR 9406'nın kopya tablosundaki her dosya. Bunlara `ops/arch_bonds.rs:378–437`
    eklenir.
  - **Komşu araması:** `store/rtree.rs`, `spatial_stats/kdtree.rs`; ızgara dolaşan beş yer (aşağıda B3).
  - **Belgeler:** ADR 0142, 0224, 0588, 0625, 9397, 9401 §9, 9403, 9404; `plan/bakim.md` BK-51.
- **Bütün depoda ölçülen:** Ek A'nın betiği; `Cargo.lock` (hangi kitaplık nereden geliyor). Sınama kodu sayıma
  girmedi: `tests/`, `*_tests.rs`, `*_scenes.rs` ve dosya içi `#[cfg(test)] mod`.
- **Araştırma:** JTS, GEOS, GeoPackage, PostGIS, ArcGIS Pro SDK, LandXML, DXF. Kaynakları ADR 9407'nin tablosundadır.
- **Yapılmayan:** derleme, clippy, sınama ve zamanlama koşulmadı. Başarım sayıları her maddenin kendi ölçümüdür.

## Bulgular

### A. Lineer cebir: aynı iş, ayrı kod, ayrı kural

Tablolar ADR 9406'nın “Ölçüm” bölümündedir; burada yalnız iş için önemli olanlar var.

- **A1 — Çözücü kopyaları.** Beş yoğun Cholesky, altı kısmi pivotlu Gauss/LU, bir Gauss–Jordan, bir Cramer 3×3, yedi
  kapalı biçim simetrik 2×2 özdeğer, bir Jacobi. Aynı Rz·Ry·Rx döndürme iki yerde birebir aynı
  (`pointcloud/src/ops/network.rs:297`, `map/pointcloud_register.rs:280`).
- **A2 — Tekillik on ayrı kuralla seçiliyor.** Kurallar kendi köşegenine göre, en büyük sayıya göre, mutlak (10⁻⁹,
  10⁻¹⁴) ya da tam sıfırdır. `arch_bonds.rs:403` büyüklüğe bakmadan ilk uygun satırı seçer. Matrisi simetrik pozitif
  tanımlı olduğundan bugün doğru çalışır; yine de adlı bir kural değildir.
- **A3 — Bellek ve iş.** Beş çözücünün matrisi `Vec<Vec<f64>>`. `georef.rs:241` aynı matrisi iki sağ taraf için iki
  kez eler.
- **A4 — Dönüşüm dokuz türde, dört sırada yazılı.** Raster GDAL sırasını kullanıyor (`[x₀,a,b,y₀,c,d]`), çizim
  `[a,b,c,d,e,f]`. Aradaki çeviri her kullanımda elle yazılıyor.
- **A5 — Vektör yardımcıları.** 86 dosyada 129 yerel tanım var (107 düzlem, 22 uzay). 3B nokta sekiz ayrı biçimde
  yazılmış ve ortak bir türü yok. BK-51 yalnız metni birebir aynı olan 68 kopyayı toplamıştı.

### B. Doğruluk ve başarım

- **B1 — İptal.** Dört 2×2 özdeğer kopyası küçük değeri `(p+s)/2 − kök` farkıyla buluyor; yassı hata elipsinde son
  basamaklar siliniyor. İptalsiz yol yalnız `spatial_stats/centers.rs:355`'te var (ADR 9406 §5.1).
- **B2 — Sıfırda NaN.** `ops/fillet.rs:64`, `ops/edgematch.rs:217`, `native/domain/src/room_walls.rs:237` ve
  `road/src/swept.rs:86`'daki birim vektörler sıfır uzunlukta NaN veriyor. Birim vektörde altı ayrı sıfır davranışı
  var. Sıfırın oraya ulaşıp ulaşmadığı GM-09'da okundu: yalnız süpürülen alana ulaşıyordu.
- **B3 — Komşu araması.**
  - **Izgaralar:** 17 dosyada 18 yerel `HashMap<(i64, i64), …>` hücre ızgarası var (Ek B). Başka biçimde yazılmış
    ızgaralar sayılmadı.
  - **Karıştırıcılar:** on altısı standart karıştırıcıyı (SipHash) kullanıyor. Bu hesap başına korumadır, burada yalnız
    zaman harcar. Aynı işi gören beş ayrı hızlı karıştırıcı var: `style-core/src/style/groups.rs:53`,
    `ops/network/build.rs:217`, `store/mod.rs:226`, `scene3d/src/chunk.rs:318`, `native/domain/src/hash.rs:21`.
  - **Sıra:** ızgarayı dolaşan beş yerin sonucu dolaşma sırasına bağlı değil. Ya sonuç sıralanıyor
    (`arch/box_grid.rs:90`, `cloud_ground.rs:234`), ya en küçük alınıyor (`alignment/offset.rs:131`), ya yalnız
    bayrak kuruluyor (`store/label_audit.rs:116`), ya da sonuç küme (`cloud_ground.rs:257`). Karıştırıcı değişince
    yanıt değişmez.
- **B4 — Uzunluk.** 103 elle yazılmış kök adayı var (83'ü iki, 20'si üç terimli), beş yerde de `dot(v, v).sqrt()`.
  Doğru yuvarlanan 3B uzunluk yok (`hypot3`). `length_3d` `hypot(hypot(dx, dy), dz)` yazıyor (`ops/elevation.rs:190`).

### C. Kot: motorun değil, alanın kavramı olmalı

- **C1 — Z motorun dışında.** Çekirdeğin `Shape`'i yolu ve alanı `Vec<Vec2>` ile tutar. Z yalnız noktada
  (`entity.rs:407`) ve ölçüde vardır. Yolun Z'si sözleşmede ayrı bir `zs: [kot | null]` alanıdır
  (`contracts/src/core/entity.rs:163`, `:187`, `:228`).
- **C2 — Sonradan yapıştırma.** `carry_elevations` (`ops/elevation.rs:122`) düzenlemenin her köşesine Z'yi 1 µm
  eşleştirmeyle arar: köşe başına bütün kaynak köşeleri ve kenarları, O(V·(S+E)).
  - İki kaynağın aynı yerde farklı Z'si varsa ilk sıradaki kazanır; Birleştir'de öbür ucun Z'si sessizce düşer.
  - Kural 2 (aynı sıradaki köşe) yalnız köşe sayısı eşit olduğu için doğru sayılır.
- **C3 — CBS'de bölünüyor.** Veri sürücüsünün `Coord`'u Z ve M'yi zaten taşır (`native/data/src/geom.rs:12`). Çizime
  çevrilirken Z ayrı `zs`'e bölünür (`gis/gis_set.rs:496`).
- **C4 — İki WKB kodeği.** Sunucunun CAD izdüşümü (`geometry-core/src/ewkb.rs:16`) yalnız noktada Z yazar. Öbür türler
  PostGIS'te 2B'dir. Veri sürücüsünün kodeği Z, M ve eğriyi tam taşır.
- **C5 — Dönüşüm yüksekliği bırakıyor.** Yatay dönüşüm `+proj=set +v_3=0` ile yüksekliği kenara koyar
  (`crs/operation.rs:224`). Z'li nesnede bunun açık bir kuralı yok.
- **C6 — Ölçek** (Ek A): `zs` 205 dosyada 1 365 kez, `za`/`zb` 723, `carry_elevations`/`Elevated` 86,
  `Vec<Option<f64>>` 211 kez geçiyor. `Vec2` 1 234 dosyada 12 674 kez geçiyor; `geometry-core`'un 826 açık işlevinin
  imzasında var. Bu yüzden düzlem algoritmaları `Vec2` okumayı sürdürür (ADR 9407 §2).

## Maddeler

### Aşama A — Tek lineer cebir temeli (ADR 9406)

- [x] **GM-01 — `kentos_num::hypot3`** (2 Aralık 2026). Doğru yuvarlanan 3B uzunluk, `hypot`'un yolunda iki
  parçayla: hızlı yol hatasız toplamlarla çalışır ve 2⁻⁹⁵·r sınırıyla yalnız kanıtladığını söyler; kesin yol tam
  sayılarla (256 bit) hesaplar.
  - **Bağımsız başvuru:** `fixtures/numeric/v1/hypot3.json`, 6 370 durum; üreteci `scripts/fixtures/numeric_hypot3.py`
    yalnız `fractions`'ı kullanır. Dosya ikinci bir yoldan da denetlendi: mpmath 400 bit, subnormalde ızgaraya bir kez
    yuvarlama; fark yok. mpmath'in kendi `float()`'u subnormal sonuçta iki kez yuvarlıyor; 77 durumda yanlış sayı
    veriyordu, başvuru olarak kullanılmaz.
  - **Sınama:** her durum altı sıra ve işaretle bit bit karşılaştırılır. Bir kenar sıfırken `hypot`'un 5 729 durumu da
    sınanır. İki yol sabit bir milyon üçlüde aynı sayıyı verir.
  - **Süre** (`--release`, 4 milyon üçlü, işlev göstergesiyle çağrı, birleşik çarpımsız derleme): `hypot3` 8,9 ns;
    aynı ölçümde `hypot` 9,2 ns, `hypot(hypot(x, y), z)` 20,5 ns, `sqrt(x² + y² + z²)` 2,0 ns. Hızlı yol kenarları
    sıralamaz; sıralamanın dalları rastgele veride süreyi 14,8 ns'ye çıkarıyordu.
  - **Yolda bulunan:** `sinh(−0)` işlemciye göre değişiyordu (ADR 9403; ayrı commit `216f158fc`).
- [x] **GM-02 — `kentos-linalg` iskeleti ve `vec`** (2 Aralık 2026).
  - Crate `crates/shared/linalg`'tadır, yalnız `kentos-num`'a bağlıdır, `#![forbid(unsafe_code)]`'dur. Kendi
    `clippy.toml`'u platform matematiğini yasaklar.
  - `Vec2` taşındı. `geometry-core::vec2` onu ve düzlemin serbest işlevlerini (`add`, `sub`, `dot`, `cross`, `dist`,
    `dist_xy`) aynı adlarla yeniden dışa aktarır; JSON bağı orada kaldı. Çağıranların hiçbiri değişmedi.
  - `Vec2` ve `Vec3`'ün yöntemleri: `scale`, `dot`, `cross`, `perp` (yalnız düzlem), `lerp`, `len`, `len2`, `dist`,
    `dist2`, `try_unit(tol)`, `with_z` ve `xy`. İşleçler: `+`, `−`, tekli `−`, `· k`.
  - Formüller bugünkü kopyaların sırasıdır: `a + (b − a)·t`, bileşen bölü uzunluk. GM-07'de birebir aynı kopyalar
    böylece içe aktarılabilir.
  - `try_unit`, uzunluk toleransı aşmıyorsa ya da sonlu değilse `None` döner. Uzunluğun, oranın ve açının toleransı kendi
    ölçüsüyle okunur.
  - **Bağımsız başvuru:** `scripts/fixtures/linalg_cases.py` → `fixtures/linalg/v1/vec.json`, 5 570 durum.
    - Girdiler: çizim, harita, büyük ve küçük, her üs, subnormal, sıfır, özel değerler ve toleransın kıyısı.
    - Her adım kesirle hesaplanır ve orta noktalarla en yakın sayıya yuvarlanır.
    - Dosya ikinci bir yoldan denetlendi: aynı adımlar Python'un IEEE 754 kayan noktasıyla; fark yok.
  - **Bekçi:** `deps.mjs`'e `only` kuralı eklendi. `kentos-num` çalışma alanının hiçbir crate'ine, `kentos-linalg`
    yalnız `kentos-num`'a bağlanır. Kural sınandı: eklenen bir `kentos-codec` bağı reddedildi. Modül bağları tabanı
    masaüstünün klasörlerini sayar; değişmedi.
  - **Kabul:**
    - `cargo check --workspace --all-targets` temiz.
    - `kentos-linalg` (4 birim sınaması ve 5 570 durum) ve `geometry-core`'un bütün sınamaları yeşil.
    - clippy `-D warnings` temiz; `make guard` yeşil.
  - **Yolda bulunan:** `geometry-core`'un clippy'si `tile_pattern.rs`'in sınamasında `f64::round`'da duruyordu (ayrı
    commit `77f5c9722`).
- [x] **GM-03 — `mat` ve `affine`** (2 Aralık 2026).
  - **`mat`:** `det2`; `det3` (ilk satır açılımı, `tangent_circle.rs` ve nokta bulutuyla aynı sıra); `Mat2` ve `Mat3`
    satır satır (`m[r][c]` ile okunur); `Mat4` sütun sütun.
  - **`affine`:** `Affine2` `[a, b, c, d, e, f]` dizisinin adıdır (ADR 9406 §2). `from_raster` / `to_raster` iki sıranın
    tek buluştuğu yerdir. `Affine3` 12 sayıdır, satır satır: `apply`, `then`, `determinant`, `inverse` (`Option`).
    `rotation_zyx` de buradadır.
  - **Göç:**
    - `geom/affine.rs` hesabı yeniden dışa aktarır; Hizala, `similarity` ve JSON işlemleri orada kaldı.
    - `geom/raster.rs`'in `transformed`'ı `to_raster(compose(t, from_raster(g)))`'dir, bit bit aynı.
    - svg-core'un `Matrix`'i `Affine2`'dir; `multiply` ve `apply` tek satırla temele gider.
    - scene3d'nin `M4`'ü kalktı, yerine `Mat4` geldi.
    - İki aynı `Rz·Ry·Rx` (`network.rs`, `pointcloud_register.rs`) `rotation_zyx`'e indi.
  - **Kalan (gerekçesiyle, GM-07'de tek tek okunur):**
    - Rasterin 25 yerdeki `let [x0, a, b, y0, c, d]` açılımı rasterin kendi sırasını okur; çeviri değildir.
    - Piksel çözen kopyalar (`pixel_of`, `place_in`).
    - Nokta bulutunun `Affine`'i: Euler döndürmesinin çarpım sırası farklıdır. `then`'i alt satırın `· 0` terimini de
      toplar, bu da sıfırın işaretini değiştirebilir.
  - **Bağımsız başvuru:** `mat.json` 1 280, `affine.json` 2 080 durum.
    - Sinüs ve kosinüs mpmath'ten 320 bitle alınır ve bir kez yuvarlanır; 640 bitle aynıdır.
    - İkinci yol aynı adımları Python'un kayan noktasıyla atar; fark yok.
    - Sınama, tek bir birleşme sırası değişikliğini yakaladı (7 durum).
  - **Kabul:**
    - Saklanan çıktılar aynı: uygulamanın bütün ortak komut durumları (`fixtures::`) yeşil.
    - geometry-core, svg-core, scene3d, pointcloud ve style-library sınamaları yeşil.
    - `Mat4`'ün çarpımı eski `sum()`'la 2 000 rastgele durumda, işaretli sıfırlarla, bit bit aynı.
    - clippy temiz; `make guard` yeşil.
  - **Yolda bulunan:** başvurunun ilk yazımı eksi sinüslerin işaretini düşürüyordu (mpmath'in `man`'ı işaretsizdir).
    Rust sınaması yakaladı; iki Python yolu aynı `trig`'i paylaştığı için göremedi.
  - **Sonradan düzeltilen:** rasterin sırasının iki çevirisi ilk yazımda başka bir programın adını taşıyordu. Adı ve
    yorumu kodda yasaktır (CLAUDE.md). `from_raster` / `to_raster` oldu; dokunulan `raster.rs`'in yorumları da
    temizlendi (ayrı commit).
- [x] **GM-04 — `small`** (2 Aralık 2026).
  - **Türler:**
    - `solve<N>`: kısmi pivotlu Gauss yok etmesi, dizilerle yığında.
    - `Pivot`: `Exact`, `Absolute(v)`, `RelativeToDiagonal(k)`, `RelativeToLargest(k)`. Eşik yok etmeden önce okunur.
      Pivot yalnız boyu eşiğin üstündeyse kullanılır, bu yüzden NaN pivot reddedilir.
    - `sym2_eigen`: `larger`, `smaller` ve büyüğün özvektörünün açısı `angle`, bugünkü formülle. Küçüğün iptalsiz yolu
      GM-09'dadır.
    - `sym_eigen<N>`: döngülü Jacobi, kopyanın sırasıyla.
  - **Göç:**
    - `ops/fit.rs` → `Pivot::RelativeToDiagonal(SINGULAR)`. Eski eşik köşegeni mutlak değersiz okuyordu. Normal
      matrisin köşegeni +0'dan başlayan kareler toplamıdır, yani +0 ya da daha büyük ya da NaN; eşik aynıdır.
    - `ncz/src/sheet.rs` → `Pivot::Exact`.
    - `geom/tangent_circle.rs`'in `det3`'ü → `mat::det3`.
    - `map/pointcloud_register.rs`'in `eigen`'i → `sym_eigen`; sınaması `small.rs`'e taşındı.
    - Simetrik 2×2'nin üç aynı kopyası → `sym2_eigen`: `ops/warp.rs`, `geom/hatch_boundary.rs`,
      `map/map_survey_network.rs`. Kalan dört kopyadan yolunki (yalnız açı) GM-07'de bağlandı. Hata elipsi ile
      standart sapma elipsi GM-09'da bağlandı, çünkü değerleri değişir. Biçim okuyucusununki de yalnız açıyı alır;
      GM-09'da bit bit aynı sonuçla bağlandı. Yedi kopyanın hepsi `sym2_eigen`'dedir.
  - **Karar: çarpanı sıfır olan satır olduğu gibi kalır.**
    - Altı yok etmeden beşi (fit, georef, rubber, propose, raster) böyleydi; NCZ paftasınınki satırdan sıfır kere
      üst satırı çıkarıyordu.
    - Ortak çözücü satırı bırakır, çünkü tam aritmetik de değiştirmez; sıfır kere sonsuz ise NaN yapardı.
    - İki yol yalnız bir sıfırın işaretinde ayrılır, o da girdide −0 varken. Sınama bunu 40 000 rastgele sistemde
      (işaretli sıfırlar, sonsuzlar, NaN) gösterir: ya ikisi de çözemez ya da çözümler sayı olarak eşittir, −0'sız
      girdide bit bit eşittir.
    - NCZ'nin Jacobian'ı ve kaçığı kestirim farklarıdır. Doğu 500 000 m eklemelidir, kuzey ancak ekvatorda sıfırdır;
      yani −0 ekvatorun dışında çıkmaz.
  - **Bağımsız başvuru:** `small.json` 1 487 durum.
    - Durum türleri: sistemlerde dört kural ve 1, 2, 3, 4, 6, 8 bilinmeyen; tekile yakın satırlar, fit'in normal
      denklemleri ve sıfır çarpanı.
    - Karekök tam sayı kökünden, atan2 mpmath'ten 320 bitle (640 bitle aynı).
    - İkinci yol, Python'un kayan noktası, bütün durumlarda aynı.
    - Bir ara üretimde tek fark çıktı: Python'un `math.hypot`'u alt normal bir sonuçta bir ulp yanlıştı, başvurunun
      değeri tam kökün en yakınıdır.
  - **Kabul:**
    - Uygulamanın bütün ortak komut durumları (`fixtures::`) ile nokta bulutu ve ağ sınamaları yeşil.
    - geometry-core (804 + 380) ve ncz sınamaları yeşil.
    - clippy temiz; `make guard` yeşil.
  - **Bozma denemesi:**
    - Jacobi'de satır ve sütun döndürmesinin sırası değişince 108 durum düştü.
    - Açıyı yarıya bölünmüş girdilerle yazınca 24 durum düştü (taşma ve alt normal).
    - Sıfır atlaması kaldırılınca ilk başvuru fark etmedi, yalnız özellik sınaması düştü. Bu yüzden “sıfır çarpanı”
      türü eklendi; şimdi başvuru da düşüyor (3 durum).
  - **Yolda bulunan:**
    - ncz'nin bütünleşik sınaması clippy'nin `type_complexity`'sine takılıyordu; ayrı commit'te düzeltildi.
    - Dosya başı, kaldırılmış tarayıcı sınamasını anıyordu; o da temizlendi.
- [x] **GM-05 — `dense`** (2 Aralık 2026). Dört commit: bit bit aynı göçler; hız; işlem sırası değişen üç kopya;
  mimari bağlar, bir doğruluk düzeltmesiyle.
  - **Türler:**
    - `Dense`: satır düzenli tek `Vec<f64>`. `(i, j)` ile okunur ve yazılır; `row`, `row_mut`.
    - `Definite`, Cholesky'nin kuralı: `Positive`, `RelativeToOwn(k)`, `RelativeToLargest(k)`. Pivot eşiğin
      üstündeyse kullanılır, bu yüzden NaN reddedilir. Ret, denklemlerin belirlemediği ilk sütundur.
    - `Cholesky`: sütun sütun. Her çarpım girdisinden sırayla çıkarılır; yerine koymalar da böyle. `solve`,
      `solve_in_place`, `forward`, `lower_inverse`, `inverse`.
    - `Lu`: kısmi pivotlu. Bir kez ayrılır, her sağ taraf için tamponla çözülür. GM-04'ün kuralları geçerlidir: eşit
      pivotların sonuncusu seçilir, NaN reddedilir, çarpanı sıfır olan satır olduğu gibi kalır.
    - Yığında aynı adımlar: `small::cholesky`, `small::forward`, `small::lower_inverse`. 3×3 durumlarında yoğun
      çarpanla bit bit aynıdır.
    - **`Qr` yazılmadı:** çağıranı yok. En küçük kareler bugün normal denklemlerle çözülüyor; QR'ı isteyen ilk iş onu
      getirir.
  - **Göç, bit bit aynı:**
    - Dengelemenin normal denklemleri: `Normal` artık `Dense`'in sarmalayıcısıdır ve dengelemenin kuralını taşır
      (`Definite::RelativeToOwn(1e-10)`). Çarpanı `Cholesky`'dir; `Factor` kalktı.
    - GNSS oturumunun `cholesky`'si ve `lower_inverse`'i → `Cholesky` (`Positive`) ve onun `lower_inverse`'i.
    - GNSS bazının 3×3 kapalı biçimi (`cholesky3`) → `small::cholesky`; adımlar aynıdır. `whiten` → `small::forward`.
      Bazın tasarım satırları dokuz yerine koyma yerine tek `small::lower_inverse`'ten okunur. Birim vektörde yerine
      koyma aynı adımları attığından bitler aynıdır.
    - Nokta bulutu ağı (`Vec<Vec<f64>>`, satır sırası) → `Cholesky` (`RelativeToLargest(1e-12)`). Satır ve sütun
      sırası her sayıyı aynı girdilerden aynı sırayla hesaplar; reddedilen ilk pivot da aynıdır.
    - Georeferans polinomu → `Lu` (`RelativeToDiagonal(1e-12)`): bir kez ayrılır, iki kez çözülür (A3).
    - Boykesit önerisinin KKT sistemi → `Lu` (`RelativeToLargest(1e-12)`). Eski eşiğin 10⁻³⁰⁰ tabanı ancak en büyük
      sayısı 10⁻³⁰⁰'ün altında kalan bir matriste fark ederdi; KKT'nin kısıt satırlarında 1 vardır.
  - **Hız (ikinci dilim).** Ortak LU, yerine geçeceği raster kopyasından yavaş çıktı. Nedenleri:
    - eşik `maximum`'la katlanıyordu, öğe başına dallarla;
    - pivot araması `total_cmp`'le yapılıyordu;
    - dizinler sınır denetimliydi;
    - ileri yerine koymada dal vardı.

    Değişen:
    - Döngüler dilimler üstünde yazıldı.
    - Eşik tek geçişte, NaN bayrağıyla okunur.
    - Pivot araması `v >= best || v.is_nan()`'dir. Eşitlerin sonuncusu seçilir; NaN bir kez bulununca kalır ve
      reddedilir. Sonuç `total_cmp`'li `max_by`'ınkiyle aynıdır. Birden çok NaN arasında seçilen başka olabilir, ama
      ret aynıdır.
    - Atlanan çarpım +0 olarak çıkarılır; bu her değeri, −0'ı da, olduğu gibi bırakır.

    Sonuçlar aynı sayılardır: `dense.json`'un 910 ve `small.json`'un durumları bit bit yeşil. Süreler, Kriging'e
    benzer sistemlerde (bir kerelik program, `-C opt-level=3`, 2 000 sistem, üç tur):

    | | Ayırma 13 × 13 | Çözme 13 × 13 | Ayırma 16 × 16 | Çözme 16 × 16 |
    |---|---|---|---|---|
    | Eski raster kopyası | 553 ns | 126 ns | 836 ns | 174 ns |
    | Ortak LU, önce | 788 ns | 141 ns | 1 209 ns | 198 ns |
    | Ortak LU, sonra | 527 ns | 129 ns | 830 ns | 179 ns |

    - Dilimle yazılan döngü sıfır boy almaz. Bilinmeyeni olmayan sistemin yerine koyması boş döner; bütün kaymalar
      tutulunca mimari bağlar böyle bir sistem kurar. Sınaması eklendi.
    - Bozma denemesi: `n = 0` koruması kaldırılınca boş sistem sınaması düştü. Eşitlerin ilki seçilince `small` ve
      `dense` başvuruları düştü.
  - **Göç, son basamağı oynayan (üçüncü dilim).** Üç kopya başka sırayla hesaplıyordu. Fark, aynı sistemlerde iki
    sıranın her adımı kesirlerle tam hesaplanıp en yakın sayıya yuvarlanarak ölçüldü (`linalg_cases.py`'nin
    aritmetiği; bir kerelik betik). Ret hiçbir sistemde değişmedi:
    - Sınıflandırıcının Cholesky'si çarpımları önce topluyor, sonra bir kez çıkarıyordu; kuralı
      `RelativeToOwn(1e-12)` kaldı. İyi koşullu 360 kovaryansta en çok 6,4·10⁻¹³ bağıl oynar. Ölçekleri karışık 360'ta
      1,1·10⁻⁶, tekile yakın 360'ta 1,7·10⁻⁴ oynar; orada iki sıra da yuvarlama gürültüsüdür. Saklanan sınıf
      etiketleri aynı kaldı. Hücre başına ileri yerine koyma da `Cholesky::forward`'dır (aynı adımlar).
    - Raster enterpolasyonunun LU'su eşit pivotların ilkini seçiyor, ileri yerine koymada sıfır çarpanı atlamıyordu;
      kuralı `RelativeToLargest(1e-13)` kaldı. Raster'ın `solve.rs`'i kalktı; Spline ve Kriging tek yardımcıyla
      (`interp::factor`) ayırır. Ölçüm:
      - Kriging'de eşit pivot, küresel variogramın menzil ötesindeki düzlüğünden gelir.
      - Noktalar menzil içindeyse (40 m'lik menzile 30 m'lik kare) 4 000 sistemin hiçbirinde bir sayı oynamaz; düzenli
        ızgarada da (400) oynamaz.
      - Noktalar menzili aşınca (50 m ve 120 m'lik kareler) sistemlerin yarısından çoğunda ağırlıklar 10⁻⁹'a kadar
        oynar. Kestirim en çok 1,2·10⁻¹³ oynar (`max(1, |z|)`'ye göre).
      - Kesirlerle tam çözüme karşı iki sıranın hatası aynı boydadır: en çok 1·10⁻¹⁴, ortalama 5·10⁻¹⁶. Ayrıldıkları
        673 kestirimin 336'sında eski, 337'sinde yeni sıra tam değere daha yakındır.
      - Öbür 1 800 sistemin 24'ünde en çok 128 ulp oynar (1,7·10⁻¹⁴ bağıl).
      - Enterpolasyonun başvuru durumları hücre başına 10⁻¹³ içinde yeşil.
    - Kauçuk levhanın geri yerine koyması çarpımları +0'dan topluyor, sağ taraftan bir kez çıkarıyordu; kuralı
      `RelativeToLargest(1e-12)` kaldı. Sistem bir kez ayrılır, doğu ve kuzey için iki kez çözülür. 2 000 sistemin
      588'inde en çok 7,2·10⁻¹³ bağıl oynar. Komut durumları koordinatları bit bit karşılaştırır ve yeşildir:
      santimetrelik yer değiştirmedeki 10⁻¹³, 4,4·10⁶ m'lik koordinatın son basamağına ulaşmaz.
  - **Mimari bağlar (dördüncü dilim; doğruluk düzeltmesi, önce kırmızı sınama).**
    - En küçük değişim Gauss–Jordan'dı. Pivot için büyüklüğe bakmadan ilk uygun satırı seçiyordu (mutlak 10⁻⁹).
      Pivotsuz kalan sütunun bilinmeyenini bölmeden bırakıyordu.
    - Artık R·Rᵀ'nin yalnız alt üçgeni hesaplanır ve Cholesky'yle çözülür (`RelativeToOwn(COEF)`). Gram matrisinin
      işi yarıya, çözümün işi altıda bire iner.
    - Düzeltilen: önceki satırlara dik ama kısa bir pivot satırı (Gram köşegeni 10⁻⁹'un altında, ör. 10⁻⁵ boyunda)
      bölünmeden kalıyordu; kayması 1 yerine 10⁻¹⁰ çıkıyordu. Kesirlerle tam çözen başvuru (`arch_bond_cases.py`)
      böyle bir durumda kodla ayrılırdı. Böyle satırı, duvarını biraz farklı açılarla kesen iki çizgiye bağlı bir
      pervaz kurar. `a_short_independent_row_is_met` eski kodda kırmızıdır (çıkan `[1, 1e-10]`), yenisinde yeşil.
    - Yok edilmiş satırlar arasında önceki satırların COEF içinde kapsadığı satır (0,002°'den yakın) kendi denklemini
      getirmez ve dışarıda kalır. Buna ancak yok etmenin küçük bir pivotu ulaşır; kökü GM-09 4'tür.
    - Kesirlerle tam çözen başvuruya karşı bütün bağ durumları yeşil.
  - **NaN:** ortak kural NaN pivotu ve NaN eşiği reddeder. Kopyaların farklı davranışına açık bir yoldan
    ulaşılamıyor, bu yüzden ayrı bir düzeltme commit'i yok:
    - raster enterpolasyonu: noktaları toplayan `gather` sonlu olmayan yeri atar;
    - georeferans: ölçek denetimi sonlu olmayan noktayı reddeder;
    - kauçuk levha: kendi NaN denetimi zaten vardı;
    - öneri: matris doğrulanmış boykesitin istasyonlarından kurulur, NaN yalnız sağ tarafa düşer.
  - **Bağımsız başvuru:** `dense.json`, 910 durum.
    - Cholesky: pozitif tanımlı, harita ölçeği, tekile yakın, belirsiz, iki işaretli sıfır, üst üçgeni dolu (okunmaz),
      NaN ya da sonsuz; 1–10 bilinmeyen; üç kural. Her birinde L, çözüm, L⁻¹ ve ters.
    - LU: GM-04'ün sistemleri ve eşit pivotlu Kriging ızgarası; 1–10 bilinmeyen; dört kural; iki sağ taraf.
    - Karekök tam sayı kökünden. İkinci yol, Python'un kayan noktası, bütün durumlarda aynı.
  - **Kabul:**
    - kentos-linalg (18 + 8): `dense.json` ve `small.json` bit bit aynı.
    - geometry-core'un dengeleme, GNSS, georeferans, kauçuk levha, çarpıtma ve mimari bağ sınamaları (41) ve ağ
      dengelemesinin başvurusu; nokta bulutu (39 + 13); raster (74; enterpolasyon ve uzaktan algılama başvuruları);
      yol (117); işlem araçlarının ortak durumları (38); formats'ın raster georeferansı.
    - Uygulamanın bütün ortak komut durumları (`fixtures::`, 5 sınama); yay, kolon ve aks bağlarının, georeferansın ve
      harita ağının sınamaları.
    - Hepsi yeşil.
    - clippy temiz (dokunulan crate'ler, bütün hedefler); `make guard` yeşil.
  - **Başarım** (Intel Core i5-13500, 20 iş parçacığı, Linux; `--release`, p50; önce `d656c20fd`, sonra bu dilim; aynı
    makinede arka arkaya):

    | Ölçüm | Önce | Sonra |
    |---|---|---|
    | Spline (düzenlemeli, 12 nokta), 2048² | 1,889 s | 1,920 s |
    | Kriging (küresel, 12 nokta), 2048² | 1,046 s | 1,052 s |
    | Denetimli sınıflandırma, en büyük olabilirlik, 6 sınıf, 4096² | 0,644 s | 0,637 s |
    | Mimari bağ, 400 duvar 100 bağ: kaydırmanın önizlemesi | 10,66 ms | 10,80 ms |
    | Mimari bağ, 400 duvar 100 bağ: yazma | 21,10 ms | 21,11 ms |
    | Mimari bağ, 400 duvar: geç çelişkide en kötü ret | 29,34 ms | 23,39 ms |

    Hızlandırmadan önce aynı göçle Spline 1,970 s, Kriging 1,112 s sürüyordu (%4 ve %6 yavaş). Aynı koşudaki ilgisiz
    ölçümler (IDW, Delaunay) %1 içinde kaldı.

    Hızlandırmadan sonra eski ve yeni ağaç arka arkaya bir kez daha ölçüldü. Spline 1,892 ve 1,912 s, Kriging 1,045
    ve 1,050 s sürdü. LU kullanmayan IDW ve Delaunay aynı turda %0,4–0,7 yavaşladı; fark gürültü içindedir. İkinci
    turda makine yüklendi (bütün ölçümler %2–15 arttı), sayılmadı.
  - **Bozma denemesi:**
    - Mimari bağların kuralı `RelativeToLargest(COEF)` yapılınca kısa satır sınaması düştü (kısa satır dışarıda kalır).
    - Dengelemenin kuralı `Positive` yapılınca tekile yakın sistem sınaması düştü (pivot 10⁻¹²: sıfırdan büyük ama
      köşegenin 10⁻¹⁰'undan küçük).
    - Yığındaki `lower_inverse` devrik döndürünce başvuru düştü (3×3 durumları yoğun çarpanla karşılaştırılır).
  - **Yolda bulunan:**
    - Yol crate'inin `drainage.rs` sınaması clippy'nin `redundant_closure`'una takılıyordu; ayrı commit'te düzeltildi.
    - `georef.rs`'in dosya başı başka bir programın adını iki kez anıyordu, `spline.rs`'inki bir kez; açıklamalar adsız
      yazıldı. Raster'ın `Cargo.toml`'u kaldırılan web uygulamasını anıyordu; temizlendi, anma tabanı 1 851'den 1 850'ye
      indi.
    - Önceki ölçüm (`gm05_orders.py`) Kriging'i yalnız düzenli ızgarada ölçmüştü ve “hiçbir sayı oynamaz” demişti.
      Rastgele noktalar menzili aşınca bu doğru değil. Ölçüm genişletildi (yukarıda).
    - Mimari bağların yok etmesinin kendisi de zayıf (GM-09 4).
    - `ops/constraints/sparse.rs`'in seyrek LDLᵀ'si aynı soruyu çözer: satırın önceki satırların açıklığına uzaklığı
      ve en küçük normlu çözüm. Mimari bağların ikinci aşaması GM-06'nın ikinci diliminde ona bağlandı.
- [x] **GM-06 — `sparse`** (2 Aralık 2026). İki seyrek çözücü `kentos-linalg::sparse`'a taşındı. Kodları olduğu gibi
  taşındı, sayılar aynıdır.
  - **Türler:**
    - `Envelope`: zarfta tutulan simetrik matris (her satır ilk sıfır olmayan sütunundan köşegene).
      - `cholesky(rule)` aynı zarfta çarpan verir (`EnvelopeFactor`: `solve`, `inverse`).
      - Tersin zarftaki girdileri Takahashi denklemleriyle bulunur (`EnvelopeInverse`); zarfın dışı NaN'dır.
    - `reverse_cuthill_mckee`: zarfı dar tutan sıra.
    - `GramFactor`: seyrek satırların (`SparseRow`) Gram matrisinin, satır sırasıyla LDLᵀ'si.
      - Pivotu kuralın reddettiği satır öncekilerin açıklığındadır ve düşer.
      - Uzunluğu olmayan satır ayrıca sayılır.
      - `least_norm` ve `null_part` vardır.
  - **Kural adlıdır.** İkisi de `Definite` alır:
    - dengeleme `RelativeToOwn(1e-10)` verir (`PIVOT`);
    - kısıt çözücüsü `RelativeToOwn(1e-14)` verir (`DEPENDENT`, artık adlı bir `Definite`).

    `RelativeToLargest`, zarfta köşegenlerin en büyüğünü okur. Gram çarpanında uzunluğu olan satırların kare boylarının
    en büyüğünü okur.
  - **Çağıranlar:** GNSS ağının dengelemesi (`gnss.rs`: sıra, zarf, çarpan, ters) ve kısıt çözücüsü (`solve.rs`: adım,
    rank, serbestlik).
    - `survey/adjust/sparse.rs` ve `ops/constraints/sparse.rs` kalktı.
    - Birim sınamaları `kentos-linalg`'ın bütünleşik sınamasına taşındı. Zarfın dışını okuyan ters için bir sınama
      eklendi.
  - **Başvuru:** `fixtures/linalg/v1/sparse.json`, 656 durum. Her adım kesirlerle tam hesaplanır (`linalg_cases.py`):
    - sıra: halka, ızgara, rastgele, parçalı ve yıldız çizgeleri (80);
    - zarf, üç kuralla (288): ağ, harita (1/σ² ağırlıklı, tek noktadan bağlı), tekile yakın, belirsiz, sıfırlı ve
      NaN ya da sonsuz girdili matrisler;
    - Gram, üç kuralla (288): bağımsız, bağımlı, yakın bağımlı ve uzunluksuz satırlar; kısıt çözücüsünün çizimde ve
      haritada satırları.
  - **Kabul:**
    - kentos-linalg (18 + 15): `sparse.json` bit bit aynı.
    - geometry-core'un dengeleme ve kısıt çözücüsü sınamaları (100 + 7, kısıtların bağımsız başvurusu dahil); ağ
      dengelemesinin başvurusu (3).
    - Uygulamanın bütün ortak komut durumları (`fixtures::`, 5 sınama) ve kısıt sınamaları (42: yay kenarı, ekleme,
      elips, ölçü takımları, kaynak ilişkileri).
    - clippy temiz (iki crate, bütün hedefler); `make guard` yeşil.
  - **Bozma denemesi.** Beşi de başvuruyu kırmızıya çevirdi:
    - zarfın çarpımları ters sırayla: 31 durum;
    - Takahashi toplamı ters sırayla: 45;
    - Gram'ın geri yerine koyması ters sırayla: 89;
    - Gram'ın kuralı kendi boyu yerine pivotla: 19;
    - sırada eşitlik büyük numaraya: 39.
  - **Yolda bulunan:** kopyaların yorumları başka iki kitaplığın adını anıyordu, kısıt çözücüsünün dosya başı başka bir
    programın adını; açıklamalar adsız yazıldı.
  - **GNSS ağının süresi** (`--release`, aynı makinede önce ve sonra dönüşümlü, iki tur; m₀ ikisinde de aynı):

    | Izgara | Önce | Sonra |
    |---|---|---|
    | 50 × 50 | 0,149 / 0,150 s | 0,151 / 0,149 s |
    | 100 × 100 | 2,157 / 2,142 s | 2,126 / 2,131 s |
    | 140 × 140 | 8,296 / 8,308 s | 8,255 / 8,302 s |

    180 × 180'lik ağ bilerek reddedilir: zarfı 35,3 milyon, sınır (`MAX_ENVELOPE`) 30 milyon.
  - **İkinci dilim: mimari bağların en küçük değişimi `GramFactor`'dadır.** GM-05'in yoğun yolu pivot satırlarının Gram
    matrisini kuruyor, Cholesky'nin reddettiği satırı çıkarıp baştan ayırıyordu. Gram çarpanı aynı sınamayı satır
    sırasıyla bir geçişte yapar (`RelativeToOwn(COEF)`): reddedilen satır önceki satırların açıklığındadır ve düşer.
    Sonuç aynıdır; her satır yalnız kaydırdığı bilinmeyenler üstünden yazılır.
    - Bağ sınamaları (5), bağ komutlarının ortak durumları (`cad.constraints`, `cad.walls.edit.bond`,
      `cad.shapes.edit.bond`, `cad.sources.constraints`), yay, kolon ve aks bağları (7) yeşil; clippy temiz.
    - Bozma denemesi: kural `RelativeToLargest(COEF)` yapılınca kısa satır sınaması düştü.
    - Süre (`--release`, önce `62113d859`'un yoğun Cholesky'si; iki program dönüşümlü, üç tur):

      | Ölçüm | Önce | Sonra |
      |---|---|---|
      | 400 duvar 100 bağ: kaydırmanın önizlemesi | 10,53 / 10,54 / 10,51 ms | 10,44 / 10,83 / 10,47 ms |
      | 400 duvar 100 bağ: yazma | 20,73 / 20,62 / 20,55 ms | 20,41 / 20,87 / 20,51 ms |
      | Reddedilen önizleme | 3,19 / 3,16 / 3,21 ms | 3,08 / 3,13 / 3,02 ms |
      | 200 duvar: geç çelişkide en kötü ret | 4,85 / 4,96 / 4,86 ms | 3,73 / 3,70 / 3,71 ms |
      | 400 duvar: geç çelişkide en kötü ret | 23,67 / 23,67 / 24,44 ms | 12,32 / 13,20 / 12,25 ms |

      Ret, çelişen bağı bulmak için kümeleri dener; her deneme bir en küçük değişimdir. Yoğun yol her reddedilen
      satırda baştan ayırdığı için en kötü ret yarıya indi.
- [x] **GM-07 — Yardımcılar ve bekçi** (2 Aralık 2026).
  - 129 yerel vektör yardımcısı `kentos-linalg`'a bağlanır. Birebir aynı olan içe aktarılır. Davranışı farklı olan tek
    tek okunur: ya adlı kuralıyla bağlanır ya da gerekçesiyle kalır.
  - 3B nokta biçimleri hesapta `Vec3`'e geçer. Okuyucuların kendi kayıt türleri (`dxf/entity.rs:13` `P3` gibi) kalabilir.
  - [x] **Bekçi** (2 Aralık 2026). `scripts/dev/geometry_counts.py` `make guard`'dadır; Ek A'nın sayımlarıdır.
    - Üç sayaç: `helpers` (yerel vektör yardımcısı), `nested` (`Vec<Vec<f64>>`), `roots` (uzunluk biçimli `.sqrt()`).
      Tabanları `scripts/dev/geometry_counts.baseline.json`'dadır ve yalnız azalır. Sayı artınca bekçi kırmızıdır;
      `--write` artmış sayıyı yazmaz. `--list <sayaç>` yerleri basar.
    - Kapsam `platform_math.py`'ninkidir: arayüz kiti, pafta ve 3B görünümün arayüzü, GPU tarafı ve satıcı kodu
      dışarıdadır. `kentos-linalg` ve çekirdeğin `vec2.rs`'i de dışarıdadır. Ek A'nın 129 yardımcısından beşi
      arayüzdedir (f32 ekran hesabı, ADR 9406 §3).
    - İlk taban: `helpers` 124, `nested` 29, `roots` 119. Ek A'nın kökleri yalnız `shared`, `native`, `server` ve
      `render` altını sayıyordu; bekçi bütün hesap crate'lerini sayar.
    - Sınandı: uydurma bir kaynakta her sayaç kendi kalıbını sayar; bir eksik taban bekçiyi kırmızıya çevirir ve
      `--write` onu yazmaz.
  - [x] **Birinci dilim: birebir aynı kopyalar** (2 Aralık 2026). 71 yardımcı kalktı (`helpers` 124 → 53); sayılmayan
    dört kopya da (`opening.rs` ve SVG uydurmasının `mul`'ü, gölgenin `cross`'u ve `dot`'u). Her biri ortak işlemle aynı
    adımları atar, yani aynı sayıyı verir.
    - **Temele eklenen:**
      - `Vec2::mid`: `(a + b) / 2`, toplam önce yuvarlanır. Altı kopyanın hepsi böyle yazıyordu.
      - `vec::cross_at(o, a, b)`: `(a − o) × (b − o)`. Üçgenlemenin, kapı denetiminin ve yolun iki dosyasının kopyası.
      - `pt2` ve `pt3`: noktası dizi olan crate'ler için `Vec2` ve `Vec3`'ün işlemleri (`[f64; 2]`, `[f64; 3]`). SVG
        çekirdeği, dikiş çizgileri, yolun örnekleri, PDF kırpması, stil, 3B sahne, IFC, model görünümü ve nokta bulutu
        kaydı kendi kopyaları yerine bunları kullanır. Veri türleri değişmedi.
    - **Bağlananlar:** ölçünün `add(p, v, k)`'si `p + v·k`, `neg`'i `−v` oldu; `left` `perp()` (beş dosya); `dist`,
      `dist2`, `len`, `length`, `lerp`, `scale` yöntemlere; üç çoklu çizgi uzunluğu `geometry::path_length`'e.
      `kdtree`'nin ve rasterin dizininin açık `dist2`'si de kalktı.
    - **Başvuru:** `vec.json`'a 420 durum eklendi (`mid` 210, `cross_at` 210), kendi tohumlarıyla; eski 5 570 durum
      aynı kaldı. Sınama her `pt2`/`pt3` işlevini yöntemin sayısıyla karşılaştırır.
    - **Yolda bulunan:** CRS ölçüsünün `length`'i iki noktalı kapalı halkada kapanış kenarını da sayar, `path_length`
      saymaz; kural farklı, kaldı. Tek noktalı yolda `path_length` +0, eski `sum()` −0 verirdi; yalnız sıfırın işareti.
    - **Kabul:** dokunulan 14 crate'in sınamaları yeşil: linalg, geometry-core (1 188), SVG, yol (169), PDF, IFC,
      model görünümü, 3B sahne, stil, raster, alan modeli, etkileşim (kitaplık ve 1 039 bütünleşik), uygulama
      kitaplığı ve bütün ortak komut durumları (`fixtures::`). clippy temiz; `make guard` yeşil.
    - **Bozma denemesi:** orta nokta önce yarılanıp toplanınca 17 durum, `cross_at`'in iki kolu yer değiştirince 144
      durum düştü.
    - **Yolda bulunan:** `kentos-formats`'ın clippy'si GeoJSON okuyucusunun sınamasında `type_complexity`'de
      duruyordu (ayrı commit `d7147c9f8`).
  - [x] **İkinci dilim: kendi kuralı olan kopyalar** (2 Aralık 2026). 16 yardımcı daha kalktı (`helpers` 53 → 37).
    - **Temele eklenen:** `Vec2::rotate(açı)`: `(x·c − y·s, x·s + y·c)`, `c` ve `s` açının kosinüsü ve sinüsü. Üç
      kopya (yeniden biçim, kenar eşleme, açıklık) böyle yazıyordu. `pt2::try_unit`, dizi noktalar için.
    - **Birim vektörler adlı kurala bağlandı.** On üç kopya `try_unit(NO_LENGTH)`'e: ölçü bağları, kaçış yolu, önder
      çizgi, ölçme noktaları, görünüş işareti, duvar birleşimi, kolon ve aks ölçüleri, yeniden biçim, duvar kaydırma
      ve yayları, yolun uydurması ve hacim kesitleri. Kilitlerin birimi `try_unit(SAME_PLACE)`'e. Davranış yalnız
      şuralarda ayrılır:
      - boyu 10⁻¹² m'yi aşmayan vektör artık yön vermez; sekiz kopyanın eşiği 0'dı, ölçmeninki `≥ 10⁻¹²`'ydi;
      - kilitlerin eşiği `≥ 10⁻⁹`'dan `> 10⁻⁹`'a geçti;
      - sonlu olmayan vektör yön vermez (önce sıfır ya da NaN yön verirdi).
      Her çağıran `None`'u zaten karşılıyordu: kenarı atlar, `None` döner ya da hata iletisi verir.
    - **Bağlananlar:** üç `along` `p + d·t`'ye, duvar birleşiminin `mul`'ü `scale`'e, `left_of` ve kilitlerin
      `perpendicular`'ı `perp()`'e (bit bit aynı); yolun en küçük kareler doğrultusu `sym2_eigen`'in açısına (aynı
      formül).
    - **Başvuru:** `vec.json`'a 210 `rotate` durumu (kendi tohumuyla, sinüs ve kosinüs mpmath'ten 320 bitle; 640
      bitle aynı). Sınama `pt2::try_unit`'i her `unit` durumunda yöntemin sonucuyla karşılaştırır.
    - **Kalan 37, gerekçesiyle:**
      - *Aynı ad, başka iş (13):* yapı çizgilerinin `dot`'u (nokta nesnesi kurar), parsel sınırlarının `length`'i (yay
        uzunluğu), yol arazi kesitinin ve iç ölçülerin `cross`'u (kesişim noktası), ifadenin `neg`'i (sayı), DXF
        uzayının `scale`'i (kurucu), örnekleme kesiminin `sub`'ı (alt parça), dikiş çizgilerinin `turn`'ü (sağlam
        yön sınaması), tesviyenin `cross`'u (iki parçanın kesişmesi), SVG izinin `turn`'ü (açı), genişliklerin,
        spline'ın ve üçgenlemenin `lerp`'i (sayı ya da düğüm).
      - *Başka kural (3):* çizgi tipinin `lerp`'i ucu tam verir; CRS ölçüsünün `length`'i kapalı halkada kapanış
        kenarını sayar; paftanın `rotate`'i binde bir dereceyle döndürür.
      - *Sarmalayıcı ve bekçi (2):* iş kalıbının `unit`'i (çerçeve), devamın `unit`'i (sıfırda önceki yön).
      - *Sıfır, sıfır kalır (5):* mimari çiziminin `unit`'i (sıfırda sıfır vektör), SVG uydurmasının ve çizgisinin
        `unit`'i (boyu 10⁻¹⁵'i aşmayınca sıfır vektör), 3B sahnenin `normalize`'ı (tersle çarpar), düzenlemenin
        `unit`'i (`given_or`: boysuzda 1'e böler). Çağıranlar sıfır vektörü bekler; adlı kurala geçmeleri yanıtı
        değiştirir, her biri kendi çağıranlarıyla okunmalıdır.
      - *GM-09'da (14):* sıfırda NaN veren ya da uzunluğu kökle (altlıkta iki `hypot`'la) alan kopyalar: odanın
        duvarlarının `sub`, `len`, `unit`'i; mimari bağların ve kenar kaydırmanın `unit`'i; pah ve köşe yuvarlamanın,
        yolun süpürülen alanının, kirişin, çakışmanın ve altlığın `unit`'i; boyun ve içbükey zarfın `length`'i, biçim
        kaydırmanın `dist`'i, 3B sahnenin `length`'i. Kökten `hypot`'a geçince son basamak oynar; düzeltilirken
        sıfırın oraya ulaşıp ulaşmadığı da okunur (B2, B4).
        - GM-09 2'de okundu: süpürülen alanın `unit`'ine sıfır ulaşıyordu, kalktı (`try_unit`, 36 yardımcı kaldı).
          Pahın, mimari bağların ve kenar kaydırmanın `unit`'ine sıfır ulaşmaz: çağıran boyu kendi eşiğiyle önceden
          denetler. Bunlar kalır, `hypot`'la ölçerler. Odanın duvarlarınınki köküyle GM-09 3'tedir.
    - **Kabul:** dokunulan crate'lerin sınamaları yeşil: linalg (33), geometry-core (1 188), yol (169), alan modeli
      (184), etkileşim (1 130: kitaplık 91, bütünleşik 1 039) ve uygulamanın bütün ortak komut durumları
      (`fixtures::`). clippy temiz; `make guard` yeşil, `helpers` tabanı 37.
    - **Bozma denemesi:** kosinüs `sin(açı + π/2)` diye yazılınca 43 `rotate` durumu, `pt2::try_unit` eşiği yok
      sayınca `unit` karşılaştırması düştü.
  - **3B noktalar:** hesap `Vec3`'ün işlemleriyle yapılır. Noktası dizi olan crate'ler (3B sahne, IFC, model görünümü,
    nokta bulutu kaydı) `pt3`'ü kullanır; veri türleri değişmedi, çünkü dizi sahnenin GPU'ya ve kayıtların dosyaya
    giden biçimidir. Okuyucuların kendi kayıt türleri (`dxf/entity.rs:13` `P3` gibi) kaldı.
- [x] **GM-08 — Tek hücre ızgarası ve tek karıştırıcı** (B3).
  - Yeri `geometry-core::store`'dur. 18 ızgara oraya bağlanır, hücre boyları aynı kalır.
  - Dört karıştırıcı teke iner. `scene3d`'ninki kalır (ADR 9406 §2).
  - Kabul: ilgili crate'lerin sınamaları farksız; dolaşan beş yerin sıradan bağımsızlığı (B3) sınamayla korunur;
    zamanlama önce ve sonra ölçülür (büyük CBS katmanında köşe noktaları, ağ kurma, etiket çakışması).
  - [x] **Tek karıştırıcı** (2 Aralık 2026). `store::quick`: `QuickHasher`, tabloları `QuickMap` ve `QuickSet`.
    - **Yöntem:** her sözcük duruma XOR'lanır, tek bir tek sayıyla (2⁶⁴/π) 128 bite çarpılır, çarpımın iki yarısı
      XOR'lanır. Üst yarı sözcüğün üst bitlerini kovaların okunduğu alt bitlere taşır. Durum π'nin kesir bitlerinden
      başlar. Yalnız tam sayı işlemidir: aynı anahtar her platformda aynı sayıyı, tablo aynı dolaşma sırasını verir.
    - **Yerine geçtiği altı kopya:** deponun kimlik karıştırıcısı (grafiklerin, kapsamanın ve düzlem bölüntüsünün
      tabloları da onunlaydı), belgenin yuva karıştırıcısı (sahne sorgusu ve masaüstü sahnesi de), stil gruplarının,
      ağın, rasterin komşu kümesi önbelleğinin ve masaüstü etiketlerinin parmak izinin. Planın sayımı dört diyordu;
      raster ve masaüstü etiketleri sayılmamıştı. `scene3d`'ninki kalır.
    - **Seçim ölçümle** (yayın derlemesi, 2²⁰ anahtar, 2²¹ kova; arama başına ns, ölçüm programı karalamadır):

      | Anahtar | standart | çarpım | deponun | seçilen |
      |---|---|---|---|---|
      | sırayla verilen yuva | 15,6 | 6,5 | 8,4 | 7,5 |
      | tam sayı kimlik (`f64` bitleri) | 32,5 | tek kova | 12,2 | 10,8 |
      | 1 µm hücre (harita) | 40,2 | 13,0 | 15,9 | 15,1 |
      | 64 m hücre bloğu | 39,8 | 13,0 | kovaların %2'si | 15,0 |
      | 1 m hücre (çizim) | 40,3 | 13,0 | 26,0 | 15,0 |

      - Çarpım tek başına alt bitleri yukarı taşır, aşağı taşımaz: alt bitleri sıfır olan tam sayı kimlikler tek
        kovaya düşer.
      - Deponunki iki sözcüğü önce `rotl(a, 5) ^ b` ile birleştirir: bitişik hücre bloğunda 2²¹ kovanın 38 581'i.
      - Sıfırdan başlayan katlanmış çarpımda `(0, b)` ile `(−1, −b − 1)` aynı sayıyı verir: merkez çevresindeki
        2 048 × 2 048 hücrede 2 048 tam çakışma. Tohumla hiç yok.
    - **Dolaşma sırası:** karıştırıcı değişince tabloların dolaşma sırası değişir. Bütün dolaşmalar okundu; deponun
      iki yeri dışında hiçbiri sonuca girmiyordu:
      - duvarın delikleri başlangıca göre sıralanıyordu, eşit başlangıçta açıklık tablosunun sırası kalıyordu. Artık
        açıklığın kimliğiyle gelir (ayrı commit `aaaae6e8e`, önce kırmızı sınamayla: eski sıra 5, 7, 9, 3'tü);
      - renk planının yeniden çizdirdiği alanlar kimlik sırasıyla listelenir (çizim aynı).
    - **Sınama:** bilinen sayılar elle, 128 bitlik tam sayı çarpımıyla hesaplandı. Yuvalar, kimlikler, hücre bloğu ve
      merkez çevresi 2¹⁶ kovanın 40 000'inden fazlasına yayılır. Belgenin eski sınaması ardışık yuvaların ayrı
      kovalara düşmesini istiyordu: bu yalnız çarpımın sağladığı bir özellik. 65 536 yuva artık rastgele bir
      karıştırıcıdaki gibi ~41 bin kovaya düşer; eşik deponunkidir. Çarpanın son basamağı bozulunca bilinen sayıların
      sınaması kırmızıya döner.
    - **Kanıt:** `geometry-core`, `style-core`, `raster`, `domain`, sahne sorgusu, etkileşim, masaüstünün sahne ve
      etiket sınamaları ve paylaşılan komut durumları yeşil. Clippy bu crate'lerde temiz; masaüstünün dokunulmayan
      dosyalarında Rust 1.100'ün eski uyarıları duruyor (bu dilimin işi değil).
    - **Yolda bulunan:** dokunulan iki dosyada başka programların adı geçiyordu (stil grupları, alan istatistikleri);
      temizlendi.
  - [x] **Tek ızgara** (3 Aralık 2026). `store::grid`: `CellGrid`, hücresi `Cell`, hücre tablosu `CellMap`, `cell_of`.
    - **Yöntem:** yerin hücresi her yönde `⌊(p − köşe) / kenar⌋`'dır. Köşesi verilmeyen ızgara 0 çıkarır, hiçbir bit
      değişmez. Arama hücreleri sütun sütun, sütunun içinde satır satır, hücrenin içindekileri konuldukları sırayla
      dolaşır: ilk bulduğunu alan arama her yerde aynısını bulur. Komşular en büyük ve en küçük tam sayıda biter, taşma
      yoktur. Hücrelerin kendisi karıştırıcının sırasıyla dolaşılır; hiçbir sonuç o sıraya dayanamaz (B3).
    - **Bağlanan 22 ızgara:** Ek B'nin 18'i ve düzlem bölüntüsünün dördü (köşe, çember, kutu ve parça ızgaraları).
      Hücre boyları ve sonuçlar aynı kaldı. Ağ kurma ortak `cell_of`'u kullanır; komşu araması `around` (dokuz hücre)
      ya da `over` (bir hücre aralığı) iledir.
    - **Sıradan bağımsızlık:** `walking_backwards` bir sınamanın içinde bütün hücre tablolarını ters dolaştırır.
      Hücreleri dolaşarak sonuç kuran dört yerin sınaması sonucu bir düz bir ters dolaşmayla hesaplayıp karşılaştırır:
      etiket çakışma denetimi (600 etiket), yolun ötelemesinin ilk kesişimi, nokta bulutu seyreltmesinin tutulan
      noktaları ve mimari kutu çiftleri. Dördü bozularak denendi (çakışan çift bir kez atlanınca, son kesişim
      tutulunca, tutulan noktalar ve kutu çiftleri sıralanmayınca): dördü de ters dolaşmada kırmızıya döndü. B3'ün
      beşinci yeri, nokta bulutunun dolu hücre kümesi, yalnız üyelik, uç ve sayı okur. Öbür dolaşmalar da okundu:
      sonuçları ya sıralanıyor ya da yalnız sayılıyor.
    - **Zamanlama** (yayın derlemesi, `grid_timing`, üç koşunun ortancası, ms):

      | İş | önce | yalnız karıştırıcı | karıştırıcı ve ızgara |
      |---|---|---|---|
      | köşe noktaları (90 000 parsel) | 55,1 | 55,0 | 31,8 |
      | ağ kurma (80 400 kenar) | 40,4 | 40,3 | 40,6 |
      | etiket yerleştirme (941 etiket) | 19,6 | 19,5 | 19,6 |
      | etiket çakışma denetimi | 0,15 | 0,15 | 0,13 |

      Köşe noktalarının ızgarası standart karıştırıcıyla çalışıyordu; ortak ızgara hızlısını kullanır. Ağın ve etiket
      yerleştirmenin ızgarası zaten hızlıydı.
    - **Kanıt:** geometry-core (1 197), yol (171), stil (103), model görünümü (25), ncz (40) ve uygulama (16)
      sınamaları yeşil; clippy bu crate'lerde temiz.
    - **Yolda bulunan:** parsel raporunun kendi `TOUCH`'u `kentos_num::tol::TOUCH`'a bağlandı. Kaba silme, nokta bulutu
      zemini ve yüzey kalitesi dosyalarında başka programların adı temizlendi.
- [x] **GM-09 — Doğruluk düzeltmeleri** (ADR 9406 §5; 3 Aralık 2026). Her biri ayrı commit'tir ve önce kırmızı sınamayla gelir:
  1. Simetrik 2×2'nin küçük özdeğeri iptalsiz hesaplanır (B1). Başvuru `fractions` ile kesin değerdir; yassı elips
     ve büyük koordinat durumları vardır.
     - [x] **Ortak temel: `kentos_num::diff_of_products`** (3 Aralık 2026). a·b − c·d'nin doğru yuvarlanmış değeri;
       küçük özdeğerin determinantı ps − q² onunla iptalsiz bulunur.
       - **Yöntem:** çarpanlar 2⁻⁴⁷⁹ ile 2⁵⁰⁰ arasındaysa hızlı yol çiftlerle çalışır. Her çarpım yuvarlanmış değeri
         ve yuvarlama hatasıdır (ikisi de tam), farkları hatasız toplamla katlanır. Hata sınırı çarpımların
         16u²'sidir; sınırın iki ucu aynı sayıya yuvarlanıyorsa yanıt odur. Kalanı tam sayılar yanıtlar: eşit
         uzaklığa yakın farklar, çarpımların 2⁻⁵⁰'sinden küçük farklar ve aralığın dışı. Her çarpım 106 bitlik bir
         tam sayıdır; ikisi hizalanıp toplanır, bir kez yuvarlanır. 110 ikiliden uzak küçük çarpım yalnız işaretiyle
         sayılır. Geniş tam sayı (`Wide`) `hypot`'tan kendi dosyasına taşındı; `hypot3`'ün kaydırması onun oldu.
       - **Başvuru:** `fixtures/numeric/v1/products.json`, 10 039 durum (`numeric_products.py`, yalnız
         `fractions`). Aralarında: 4,4·10⁶ m'lik iki satırın vektörel çarpımı, ikinci çarpımın birincinin birkaç
         biriminde olduğu farklar, yassı elipslerin ps − q²'si, iki yolda da 300'er tam eşit uzaklık, yanları,
         110 ikiliden uzak çarpımlar ve en büyük ile en küçük sayıların ötesi. Düz `a·b − c·d` bunların 5 432'sinde
         yanılır. Sınama her durumu üç sırayla bit bit karşılaştırır.
       - **Bozma denemesi:** hızlı yolun sınırı 2⁻¹³⁰'a indirilince 109, uzak çarpım işaretsiz bırakılınca 202, tam
         sayı yolunda eşit uzaklık hep yukarı yuvarlanınca 375 durum kırmızı. İki yol bir milyon durumda
         karşılaştırıldı; hızlı yol %83'ünü yanıtladı, hepsinde tam sayılarla aynı.
       - **Süre:** 6,3 ns (yayın derlemesi, dört milyon çizim ve harita durumu); düz `a·b − c·d` 2,2 ns. İlk denenen
         kesin toplam (kısmi toplamlar listesi) 32,5 ns'ydi ve bırakıldı.
     - [x] **Küçük özdeğer** (3 Aralık 2026). `sym2_eigen` büyüklüğü büyük olanı kapalı biçimden alır (m ≥ 0'da
       m + r, değilse m − r: aynı işaretli iki sayının toplamı). Öbürü determinantın (ps − q², doğru yuvarlanmış)
       ona bölümüdür. Determinant sayılarını yitirdiyse (2⁵¹¹'i aşan girdiler; ½'den küçük özdeğerin yanında normal
       sayıların altı) eski fark kalır.
       - **Başvuru:** `fixtures/linalg/v1/sym2.json`, 1 200 durum. Her biri kesin özdeğerin en yakın sayısıdır; kök
         tam sayı kökleriyle iki yandan sıkıştırılır. Türler: iki işaretli yassı elips (oran 2⁻³ ile 2⁻⁶¹), işaretleri
         ayrı, dengelemenin hata elipsi (korelasyon ±1'e 2⁻⁵⁰ yakın), harita koordinatında bir doğru boyunca 30
         noktanın kareler toplamı, çizim, köşegen, katlı.
       - **Sınama** (önce kırmızı): eski kodla 1 200 durumun 732'si sınırın dışındaydı. Yassı elipste küçük özdeğer
         kesin değerden 7,7·10¹⁶ sayı uzaktı (işareti bile yanlış), hata elipsinde 2·10¹⁴, harita koordinatında
         2,5·10¹¹. Şimdi en uzak büyük de küçük de 2 sayı; sınır 3 ve 5 (hata çözümlemesi: 3u ve 5u).
         Determinant düz `p·s − q·q` yazılınca 687 durum kırmızı.
       - **Adım adım başvuru:** `small.json`'un `sym2` adımları yeni sırayla yazıldı; 135 durumun son basamağı değişti.
         Çoğu işaretleri ayrı matristir. Değişenlerin 21'i `her üs`'tedir: köşegen `[[MAX, 0], [0, 1]]`'in küçüğü
         eskiden 0'dı, şimdi tam 1.
       - **Çağıranlar:** çarpıtmanın ve tarama sınırının afin görüntüsü (yassı yaylar), GNSS ağının hata elipsi.
         geometry-core (1 197), yol (171) ve bütün ortak komut durumları yeşil; hata elipsi durumları 10⁻⁶ içinde.
     - [x] **Son iki kopya** (3 Aralık 2026). Dengelemenin hata elipsi (`survey/adjust/horizontal.rs`) ve standart
       sapma elipsi (`spatial_stats/centers.rs`) eksenlerini ve açılarını `sym2_eigen`'den alır.
       - **Hata elipsi:** küçük yarı eksen `(p+s)/2 − kök` farkıydı. Yeni sınama (önce kırmızı) bir noktayı 1 m'lik
         doğu ve 10 km'lik kuzey kenarıyla belirler. Kofaktör bloğu köşegendir, yarı eksenler iki standart sapmadır
         (477 kat ayrı). Eski kodla küçük yarı eksen 36 098 sayı uzaktaydı; şimdi ikisi de 2 sayı içinde, büyük eksen
         kuzeyde. Aynısı çeyrek döndürülmüş ikinci noktada doğudadır. Başvuru durumlarının 20 noktasından 9'unda a en
         çok 1, b en çok 2 son basamak oynadı; açılar aynı.
       - **Standart sapma elipsi:** iptalsiz yolu zaten kullanıyordu (`det / büyük`), ama determinant iki kez
         yuvarlanan `p·s − q·q` idi. 13 elipsin 4'ünde oran oynadı, büyük eksenler aynı. En büyük fark gruplu durumun
         en yassı elipsindedir (oran 0,087), 6 son basamak. Yeni değer, kodun kendi toplamlarından çıkan elipsin
         doğru yuvarlanmış oranıdır. Başvurudan uzaklığı toplamlardan gelir: ortalama üçte birli olduğu için
         sapmalar yuvarlanır. Eskisinin başvuruyla tutması, iki hatanın birbirini götürmesiydi. Öbür üçünde fark
         1–2 son basamaktır; o kadarı son yuvarlamaların (`k·√2·√λ`, `b / a`) payıdır.
       - **Kanıt:** geometry-core'un dengeleme ve mekânsal istatistik sınamaları, uygulamanın bütün ortak komut
         durumları yeşil; clippy temiz.
     - [x] **Biçim okuyucusunun elipsi** (3 Aralık 2026). Herhangi iki eşlenik yarı çaptan (`u`, `v`) asal eksenleri
       bulan `ellipse_from` açıyı Gram matrisinin `sym2_eigen`'inden alır. Formül aynıdır, sonuç bit bit aynı.
       Eksenleri zaten `u` ve `v` boyunca olan elipsin denetimi kalır: eksi sıfır `uv`'de açı −0 değil +0'dır.
       kentos-formats (441) yeşil; açı bilerek bozulunca gerilmiş dairenin elipsi kırmızı.
  2. Sıfırda NaN veren birim vektörlerin çağıranları okunur (B2). Sıfır oraya ulaşabiliyorsa düzeltilir ve sınanır.
     - [x] **Okundu ve düzeltildi** (3 Aralık 2026). Sıfıra bakmadan bölen altı `unit`'in çağıranları okundu:
       - **Ulaşmaz (5):** pah ve köşe yuvarlama (`fillet.rs`): sıfır uzun doğruyu `line_line` koşut sayar,
         açıortay da 0 ile π'den uzak açıda kurulur. Kenar eşleme (`edgematch.rs`): yön yalnız `SAME`'den uzak
         noktaya alınır. Odanın duvarları (`room_walls.rs`): kenarlar `ON`'dan uzun olanlara süzülür. Mimari bağlar
         (`arch_bonds.rs`): duvarın kenarı boyu sıfırdan büyükse verilir, öbür üç çağıran boyu kendisi denetler.
         Kolonun kenarı eni ve boyu sıfırdan büyük kolondandır. Kenar kaydırma (`edge_shift_reference.rs`): referans
         `a ≠ b` diye süzülür, kaydırılan kenarı `motion` sıfır boyda reddeder.
       - **Ulaşır (1): yolun süpürülen alanı** (`swept.rs`). Doğrulama dingil aralığının yalnız sıfırdan büyük
         olmasını ister. Harita koordinatında (4,4·10⁶ m, bir sayının adımı 9,3·10⁻¹⁰ m) 10⁻¹³ m'lik bir aralık iki
         dingili aynı yere düşürür. Aradaki yön NaN olur ve sürüş NaN köşelerle döner. Römorkun aralığında da aynı.
         Şimdi her yön `pt2::try_unit(NO_LENGTH)`'tendir; yoksa sürüş yeni `SweptError::Unresolved` ile reddedilir.
         Komutların ön sınaması bu reddi kendi nedeniyle söyler: "iki dingil aynı yere düşüyor". Başlangıçta
         10⁻¹² m'den kısa bir aralık da artık reddedilir (adlı kural: boy değil). Her kanal aynı komutla aynı reddi
         alır. Gerçek bir aracın sonucu bit bit aynıdır (`try_unit` aynı `hypot`'la böler).
       - **Sınama** (önce kırmızı): 10⁻¹³ m'lik çekici ve römork aralığı harita koordinatında, çekicininki başlangıçta
         da reddedilir; aynı yerde 6 m'lik araç sonlu köşelerle sürülür. Eski kodla sürüş `Ok` döndü.
  3. Uzunluk olan elle yazılmış kökler `hypot`/`hypot3`'e geçer (B4). Saklanan farklar okunarak yazılır.
     - [x] **Üç noktadan yayın şişkinliği** (3 Aralık 2026). `bulge_via` iki uzunluğun çarpımını (|u||v|) tek kökle
       alıyordu. İki `hypot`'un çarpımına geçince ADR 0288'in tam değerleri (1; 0,5; 2) bir sayı kaçtı. |u||v| şimdi
       (u·v, u × v)'nin `hypot`'udur (Lagrange özdeşliği): şişkinlik o iki sayının tuttuğu açının yarım açı
       kotanjantıdır, ikisinin ortak hatası birbirini götürür; kök de ikiden bire iner.
       - **Ölçüm:** 32 000 basit noktada (10 m'lik kiriş, 0,1 m adımlı nokta) kesin değere tam isabet %53,5'ten
         %58,5'e çıktı, en uzak sonuç 4 sayıdan 3'e indi. Dik açıya yakın 3 000 durumda en uzak 4'ten 2'ye indi.
         Kirişe ya da uçlara yakın noktada hatayı üç yol için de vektörel çarpımın iptali belirler. Başvuru 80
         basamaklı ondalıktır.
       - **Sınama** (önce kırmızı): dik açıya yakın üç noktada şişkinlik kesin değerin en yakın sayısıdır. Eski
         kökle biri 3 sayı uzaktı.
     - [x] **Hesap çekirdeği** (3 Aralık 2026). `kentos-geometry-core`'da 30 kök `hypot`/`hypot3`'e geçti: eğriler
       (NURBS, kiriş, yarıçaptan şişkinlik), işlemler (DE-9IM, genelleştirme, adres kaydı, üst üste binen çizgiler,
       eşleme, biçim kaydırma, mekânsal istatistik, dönüşüm, grafik yerleşimi), depo (yakınlık, etiket yerleşimi),
       dengeleme ve nivelman, etiket motoru.
       - **Kalkan yardımcılar (36 → 33):** boyunun ve içbükey zarfın `length`'i, biçim kaydırmanın `dist`'i ortak
         `len`/`dist`'e bağlandı; etiketlerin `norm`'u da kalktı.
       - **Kısıt çözücüsünün ikili sayıları:** `D::hypot` uzunluğu doğru yuvarlar, türevi (x·dx + y·dy) / r'dir;
         çizginin boyu onunladır.
       - **Etiket başvurusu** (`label_engine_cases.py`) uzunluğu kesirlerle doğru yuvarlanmış `hypot`'tan alır;
         saklanan durumlar aynı kaldı.
       - **Başka program adları:** dokunulan dosyaların yorumlarında başka bir programı anan satırlar yeniden yazıldı
         (etiket motorunun nokta sırası, DE-9IM'in başvurusu, dik açılandırma, aynalanan yazı).
       - **Bekçi:** sayaç, karesi `powi(x, 2)` diye yazılmış kökleri de sayar. Böyle 24 kök bulundu (alan modeli,
         sözleşmeler, etkileşim, yol, stil, uygulama, programlar, sunucu); sonraki iki dilimde geçtiler.
       - **Saklanan fark (1):** döndürülen NURBS teğetinin birim vektörü iki bileşende 1 sayı oynadı. Teğetin boyu
         kesin olarak 1 − 1,7·10⁻¹⁷'dir; en yakın sayı 1'dir, eski kök 0,9999999999999999 veriyordu. Yeni birim
         vektör kesin olanın en yakın sayısıdır. Üreteç (`transform_kinds_cases.py`) boyu doğru yuvarlanmış
         başvurudan alır; durum dosyasında yalnız bu iki sayı değişti.
       - **Kanıt:** geometry-core'un bütün sınamaları ve uygulamanın bütün ortak komut durumları yeşil; clippy temiz.
     - [x] **Paylaşılan crate'ler** (3 Aralık 2026). 71 kök `hypot`/`hypot3`'e geçti, 15'inin karesi `powi`'yle
       yazılmıştı: alan modeli, sözleşmeler, etkileşim, raster, yol, nokta bulutu, NCZ, biçimler, pafta, model
       görünümü, IFC, 3B sahne, stil.
       - **Temele eklenen:** noktası dizi olan crate'ler için `pt3::len` ve `pt3::dist` (doğru yuvarlanmış). 3B sahnenin
         `length`'i onlara bağlandı (33 → 32 yardımcı); model görünümünün ve IFC çakışmasının kökleri de.
       - **Kalan kök (1):** gölgeli kabartmanın normali (`formats/src/raster/style.rs`). Sonuç bayta yuvarlanan bir
         gölgedir; `hypot3` karonun süresini %39 artırıyordu (1,72 → 2,39 ms) ve hiçbir baytı değiştirmiyordu.
         Gerekçesiyle kalır.
       - **Saklanan farklar (3):**
         - Kontrol noktası dosyasının artığı: √(0,004² + 0,002²)'nin kesin değeri 0,0044721359549995794859…'dur. Yeni
           sonuç (0,00447213595499958) ondan 0,32 sayı, eskisi 0,68 sayı uzaktaydı. Üreteç (`gcp_file_cases.py`)
           uzunluğu doğru yuvarlanmış başvurudan alır; iki yazımda bu tek sayı değişti.
         - Variogramın kutuları: dört uydurmanın 49 kutusundan 6'sının ortalama uzaklığı son basamakta oynadı. Her
           çiftin uzaklığı artık doğru yuvarlanır (780 çiftin 131'inde, 7 140 çiftin 1 148'inde 1 sayı); kutunun
           ortalaması onların sıradaki toplamıdır. Üreteç (`interpolation_cases.py`) kutuları aynı sırayla doğru
           yuvarlanmış uzaklıklardan toplar. Eski üreteç saklanan dosyayı bu makinede bayt bayt üretti; yenisinin
           farkı yalnız bu 6 uzaklık ve onlardan gelen üç uydurmanın hata toplamı ile birinin menzili (son basamak;
           sınama bunları 10⁻⁶ ve 10⁻⁹ payla karşılaştırır).
         - Nokta bulutuna Dönüşüm uygula'nın “ortanın kayması” (`shift`; Tarama kaydı'nın tarifi ve konumu nesnede
           tutulan bulut, iki durum). Kesin değer 0,147516100852754998…'dir: `hypot3`'ün sonucu (0,147516100852755)
           ondan 0,36 sayı, eski kök (0,14751610085275502) 0,64 sayı uzaktaydı. Bu dilimde işlem araçlarının durum
           sınaması koşulmamıştı; GM-21'in sınamasında kırmızı çıktı ve ayrı commit'le düzeltildi. Üreteç
           (`pointcloud_processing_cases.py`) uzunluğu doğru yuvarlanmış başvurudan (`numeric_hypot3`) alır; eski
           üreteç saklanan dosyayı bu makinede bayt bayt üretti, yenisinin farkı yalnız bu iki sayı.
       - **Başka program adları:** dokunulan dosyaların yorumları yeniden yazıldı; kontrol noktası örneği
         `qgis.points` → `plain.points` oldu (dosyanın sekiz sütunu).
       - **Kanıt:** dokunulan crate'lerin bütün sınamaları yeşil; clippy temiz.
     - [x] **Uygulama, programlar ve sunucu** (3 Aralık 2026). Son 39 kök geçti, 9'u `powi`'li: masaüstü (10), Harita
       programı (6), Mimari programı (1), uygulama katmanı (19), sunucunun önizlemesi (3).
       - Nokta bulutu kaydının dönme açısı `atan2(hypot3(ax, ay, az), iz − 1)`'dir: ekseni ve açıyı aynı üç sayıdan
         alır. Çatı denetimi ve nokta bulutu kaydı uzunluğu `pt3::len`'den alır.
       - Ekran hesabı f32 kalır: etiketlerin bandı ve iç boşluğu, işaretler, grafikler ve bazın oku uzunluğu f64'te
         `hypot`'la alıp f32'ye çevirir.
       - **Saklanan fark (5 baz):** GNSS bazlarının uzunluğu `hypot3`'le alınınca beş baz son basamakta oynadı; her
         biri kesin değerin en yakın sayısıdır. Üreteç (`map_survey_cases.py`) uzunluğu ve sıralamayı doğru
         yuvarlanmış `hypot3`'ten alır. Bu makinenin PROJ'u bazları 10⁻¹⁰ m oynattığı için durum dosyaları yeniden
         üretilmedi; yalnız üretecin değişen alanı uygulandı.
       - **Başka program adları:** ölçme ağının etiket notu yeniden yazıldı (`map_survey_network_cases.py` ve durum
         dosyasındaki karşılığı). `map_survey_cases.py` macOS'ta PROJ'u bir başka programın Python'undan alıyor;
         o yol işlevseldir ve yirmi kadar üreteçte ortaktır, sahibin kararına bırakıldı.
       - **Kanıt:** uygulamanın bütün ortak komut durumları, Harita ve Mimari programlarının sınamaları, sunucunun
         önizlemesi yeşil; clippy temiz. Masaüstünün 2 699 sınamasından biri (uzun panelde yazınca daralma, Esc)
         tam koşuda bir kez kırmızı oldu, tek başına yeşil; değişen dosyalara dokunmaz, yükte oynayan bir arayüz
         sınamasıdır.
     - Sonuç: `roots` 141 → 1 (bekçi `powi`'li kökleri de sayar), `helpers` 36 → 32.
  4. Mimari bağların yok etmesi (`arch_bonds.rs`, ADR 0770 §4) pivot için büyüklüğe bakmadan ilk uygun satırı seçer
     (mutlak 10⁻⁹). GM-05'te bulundu.
     - Küçük katsayılı bir pivot öbür satırları büyütür. Böyle katsayıyı, duvarına neredeyse dik bir çizgiye bağlı
       pervazın konak katsayısı verir.
     - Birbirine 0,001°'den (paralelliğin sınırı) yakın iki satır bağımsız sayılır. Örnek: pervaz, tutulmuş iki
       çizgiye bağlı; biri duvarına dik, öbürü ondan 0,0006° eğik. Birinin değeri 1 m artınca en küçük değişim konağı
       yaklaşık 100 km kaydırır.
     - Kuralı ADR 0770'le okunarak seçilir; başvuru üreteci (`arch_bond_cases.py`) de onunla değişir.
     - [x] **Denklemler paralellik kuralıyla sayılır** (3 Aralık 2026).
       - **Kural (ADR 0770 §4 okunarak):** denklemler bağların sırasıyla sayılır. Öncekilerin gerdiği yöne 0,001°
         içinde olan denklem (o yöne uzaklığı boyunun `sin 0,001°` katını aşmayan; iki çizginin paralelliğinin
         kuralı) yeni denklem getirmez. Öbürlerinin en az değişikliğinde 10⁻⁹ m içinde tutmalıdır; tutmazsa o bağ ve
         izdüşümünün dayandığı bağlar çelişkidir. Sayım Gram çarpanının sıradaki sınamasıdır
         (`Definite::RelativeToOwn(sin² 0,001°)`); en az değişiklik aynı çarpandan çözülür. Yok etme, `COEF` ve
         ikinci çarpan kalktı.
       - **Sınama** (önce kırmızı): yukarıdaki örnekte eski kod duvarı 95 492,97 m kaydırıp “çözüldü” diyordu; şimdi
         iki bağ çelişki olarak adlandırılır. Değerler ölçüldüğü gibiyken hiçbir şey oynamaz, bir serbestlik kalır.
         Kuralın iki yanı: 0,0009°'de çelişki, 0,0011°'de iki denklem (duvar 1/sin e kayar), 0,01°'de de öyle.
       - **Bozma denemesi:** pay 10⁻⁹'a çıkınca (≈0,0018°) 0,0011° durumu, tutma denetimi kapatılınca iki sınama
         kırmızı.
       - **Başvuru:** `arch_bond_cases.py` aynı kuralı kesirlerle yazar; saklanan 59 durum aynı. Uygulamanın 714
         bütünleşik sınaması yeşil.
       - **Süre** (yayın, i5-13500, üçer koşu; önce → sonra): 400 duvar ve 100 bağda kaydırmanın önizlemesi
         10,4 → 10,4 ms, yazma 20,6 → 20,5 ms, geç çelişkide en kötü ret 12,3–12,9 → 11,6–11,7 ms. Reddedilen
         önizleme 3,1 → 3,8 ms, tutamaçla reddedilen 2,8 → 3,5 ms: çelişki artık yok etmenin ortasında değil, en az
         değişiklikten sonra bulunur. Bütçe (ADR 0770 §8, 20 ms) içinde.

### Aşama B — Geometri motorunda XYZ (ADR 9407)

Aşama A'nın GM-01 ve GM-02'sinden sonra başlar (`Vec3`, `hypot3`).

- [x] **GM-20 — `Coords` türü** (3 Aralık 2026).
  - Gösterim: `xy: Vec<Vec2>` ve Z sütunu (`None`, `Level`, `Each`, `Gaps`); `xy()` kopyasız okunur.
  - Değişmezler: `Each`'in boyu köşe sayısıdır; her Z sonludur; `Gaps`'i yalnız okuyucu kurar.
  - Kabul: birim sınamaları; bellek ölçümü (1 milyon köşe: bugünkü `Vec<Vec2>` + `Vec<Option<f64>>` ile).
  - Başarım tabanı bu maddede ölçülür: 1 milyon köşeli CBS katmanını açma, 100 bin köşeli eşyükselti, büyük düzenleme.
  - **Yapılan:** `geometry-core::coords`. Kurucular değişmezleri denetler: `plane`, `level`, `each` (sayısı ya da
    sonluluğu tutmayan Z `CoordsError::Count` / `NotFinite`). `read` okuyucunundur: Z'siz XY, hepsi Z'li `Each`;
    eksik ya da sonlu olmayan Z'li köşe `Gaps`'te eksik kalır, uydurulmaz. `zs()` sözleşmenin biçimidir (iki yönde
    aynı bitler), `map_xy` düzlemde taşır ve Z'yi korur, `reverse` her Z'yi köşesiyle çevirir. `with_z` köşeyi
    Z'siyle okur (dilimin `iter`'i yalnız yeri okur).
  - **Sınama:** yedi birim sınaması (`geometry-core` `--test all coords::`): iki boyut, değişmezler, okuyucunun eksik
    kotu, sözleşmenin `zs`'i, kopyasız okuma, taşıma ve çevirme, bellek. Bozma denemesi: `reverse` eksik kotları
    çevirmeyince kırmızı.
  - **Bellek** (1 milyon köşe): bugün yer ve kot 32 MB; `Each` 24 MB, `Level` 16 MB ve bir sayı, XY 16 MB. Yolun
    kendisi 56 bayttır (bugünkü `Vec<Vec2>` 24); `Shape`'e girince türün boyu GM-21'de ölçülür.
  - **Başarım tabanı** (yayın, i5-13500, `f0a9b5798` + GM-09 4; `xyz_timing`, uygulamanın `--test all`'ında, elle
    koşar: `cargo test --release -p kentos-native-application --test all xyz_timing -- --ignored --nocapture`):

    | İş | Köşe | En iyi | Ortanca | RSS / tepe |
    |---|---|---|---|---|
    | CBS katmanı: 10 000 alan × 100 Z'li köşe, GeoJSON alımı (`file.import.geojson`) | 1 000 000 | 178,4 ms | 188,1 ms | 145 / 194 MB |
    | Eşyükselti: 150 × 150 noktalı tepe, 0,25 m (`road.terrains.contours`) | 221 842 | 460,8 ms | 466,6 ms | 430 / 430 MB |
    | Büyük düzenleme: 10 000 köşeli 3B çoklu çizginin Ötele kopyası (`cad.entities.edit`, kot taşıma O(V·S)) | 10 000 | 677,3 ms | 681,6 ms | 434 / 434 MB |

    Bellek sütunu sürecindir ve önceki işlerin ayırdığını da tutar; karşılaştırma aynı sırayla koşulan aynı ölçümle
    yapılır (GM-23).
- [x] **GM-21 — Çekirdeğin nesneleri `Coords` taşır** (3 Aralık 2026).
  - Çoklu çizgi, alan, halka ve parçalar `Coords` taşır. Spline ve NURBS noktaları `Coords`'tur. Ölçünün iki ucu
    `za`/`zb`'dir.
  - Öbür türlerin düzlem Z'si (`z: Option<f64>`) GM-27'ye kalır: sözleşmede bugün alanı yoktur, sözleşme ve `.kcad`
    uzantısıyla birlikte gelir.
  - Sözleşme bu maddede değişmez: sınırda `zs`/`za`/`zb` ↔ `Coords` çevrilir.
  - Kabul: bütün ortak durumlar ve `.kcad` örnekleri bayt bayt aynı.
  - **Kapsam kararı** (ADR 9407, sonradan verilen karar 4): nokta ve çizgi `Coords` taşımaz, aynı anlamı kendi
    alanlarında taşır. Nokta `p` ve `z`'dir (bugünkü gibi), çizgi `a`, `b`, `za`, `zb`'dir (yeni). `Coords` yığında yer
    ayırır; en çok sayıdaki iki nesne bir ya da iki köşe için ayırma yapmaz. Alanlar sözleşmeninkilerle birebirdir.
  - **Yapılan:**
    - `Coords` olanlar: çoklu çizginin ve alanın `pts`'i, parçanın (`Part`) ve halkanın (`arrangement::Ring`, delikler)
      `pts`'i, spline'ın `pts`'i, NURBS'ün `ctrl`'ü ve `fit`'i. `Shape::Line` `za` ve `zb` alır; çekirdeğin JSON'u
      onları okumaz ve yazmaz, nesnenin öbür alanları arasında kalırlar.
    - Düzlem algoritmaları değişmedi: `Coords` yerlerini `&[Vec2]` olarak kopyasız verir (`Deref`).
    - Düzlemde köşe taşıyan işlemler Z'yi korur: `set` ve `xy_mut` (köşe sayısı değişmez). `truncate` ve `rotate_left`
      her Z'yi köşesiyle götürür.
    - **Sınır:** sözleşmenin yolu, deliği ve parçası `zs`'iyle okunur (`Coords::read_or_plane`). Z sayısı köşe sayısını
      tutmazsa yol XY'dir. Kural çekirdekte tek yerdedir; üç okuyucu onu çağırır: biçimlerin blokları, sahne sorgusu ve
      çizici. Çizginin `za`/`zb`'si `Line`'a gider. Spline'ın ve NURBS'ün sözleşmede Z'si yoktur, XY okunur.
    - Geri yazım bugünkü gibidir: sözleşmenin `zs`'i işlemden önceki nesneden taşınır (`carry_elevations`, GM-23'e
      kadar).
    - **Köprü (GM-23'te kalktı):** yerlerden `Coords` kuran `From<Vec<Vec2>>` ve `FromIterator`; yerleri veren
      `into_xy` ve `IntoIterator`. İşlemin yalnız yerlerden kurduğu yol bu maddede XY'dir. Aynı biçimde 123 yerde XY
      çizgi kurulur (`za: None, zb: None`). GM-22 ve GM-23 bunları tek tek Z kuralına bağlar; köprü kalkınca derleyici
      kalanları gösterir.
    - Çekirdeğin JSON'u GM-26'ya kadar yalnız yerleri okurdu (`Entity::from_json`, `from_document_json`, işlem
      durumları); GM-26'da Z'yi noktalarda okur ve yazar (`entity/z_json.rs`).
  - **Sınama:** dokunulan 15 crate'in, masaüstünün, dört modül paketinin ve programların (`-p kentos-cad`) bütün
    sınamaları yeşil: ortak durumlar, `.kcad` gidiş-dönüşleri ve modül matrisi. Masaüstünün takımında bir sınama
    (`long_menu_tests::typing_into_a_long_panel_narrows_it`) kırmızı çıktı, tek başına yeşil: bilinen kararsız sınamadır,
    geometriye dokunmaz. İki yeni birim sınaması (`coords::`):
    - sözleşmenin yolu `zs`'iyle ya da XY okunur;
    - düzlemdeki düzenleme her köşenin Z'sini korur.

    Bozma denemesi: `rotate_left` Z'yi döndürmeyince ve `read_or_plane` sayıyı denetlemeyince ikisi de kırmızı.
  - **Bellek** (`size_of`, x86-64): `Shape` 248 bayt ve `Entity` 272 bayt kaldı; türün boyunu en büyük kolu belirler,
    `Coords`'lu kollar onun altındadır. Halka 48 → 80, parça 72 → 104 bayt (`Coords` 56, `Vec<Vec2>` 24). XY yolun
    yığındaki köşe başına 16 baytı değişmedi (GM-20).
  - **Bulunan:** GM-09'un paylaşılan crate'ler dilimi nokta bulutu dönüşümünün kaymasını `hypot3`'e taşımıştı. İşlem
    araçlarının durumları o dilimde koşulmamıştı; ayrı commit'le düzeltildi (GM-09, saklanan farklar).
- [x] **GM-22 — İşlemlerin Z kuralı, birinci dilim** (ADR 9407 §3). Yapıldı (3 Aralık 2026): çekirdeğin işlemleri
  (birinci kısım), alan işlemleri ve iki nesne arasındaki köşe (ikinci kısım).
  - İşlemler: yönü çevir, patlat, sadeleştir, köşe sil, kopya, buda, kır, parçala, köşe ekle, pah, köşe yuvarlama,
    alan işlemleri.
  - Z, köşeyi yaratan işlemde parametreden gelir: kenar boyunca doğrusal, yayda açıyla. Kesişimde konu nesnenin
    kenarı kullanılır.
  - Kabul: ADR 0142'nin kural 1 ve kural 3 ortak durumları yeşil kalır; `fixtures/geometry/v1/xyz/`'in bağımsız
    başvurusu (`scripts/fixtures/xyz_cases.py`).
  - **Yapılan:**
    - `Coords`'un işlem araçları: `insert`, `push`, `remove`, `pick`, `begin`, `ends`. Kenar üstündeki Z `z_on`'dur
      (`between`, `along`): uçta ucun kendi Z'si, tam o sayı; aradaki yer doğrusal; uçtan öte eğim sürer. Bir ucunun
      Z'si eksik kenarın arası Z'siz kalır, iki uç kendi Z'sini korur. Eksiği kalmayan yol `Each` olur. XY yol XY,
      düz kotlu yol aynı kotta kalır.
    - Yol (`ops::path::Path`) kenarlarının uç Z'lerini `rise`'ta taşır. `sub_path` parçanın köşelerine Z verir:
      kesim yeri kenar boyunca doğrusal; kaynağın köşesinden geçen parça o köşenin kendi Z'sini alır. Koşan uzunluktan
      kenarın başı çıkınca kenarın boyu tam çıkmayabilir (√2 + √5'ten sonra √10'da 1 − 2⁻⁵³); kural bu yüzden
      kesirle değil “geçti mi” sorusuyla verilir. Buda, kır ve parçala bu yoldan gider.
    - Kaynaktan gelen köşe Z'sini korur:
      - yönü çevir (çizginin uçları Z'leriyle yer değiştirir), sadeleştir, köşe sil;
      - patlat: düz kenar uçlarının Z'siyle çizgi olur; yayın düzlem Z'si GM-27'ye kalır;
      - taşı, döndür, aynala ve ölçekle (`transform_shape`): kopya ve dizi de bu dönüşümdür. Ölçekle Z'yi ölçeklemez
        (ADR 9407 §7, sonradan verilen karar 3).
      - `clean_bulge_coords` tuttuğu köşenin Z'sini korur (dizinin ilki kalır).
    - Yeni köşe Z'sini kenarından alır: köşe ekle (düz kenarda uzunlukla, yayda açıyla), yolun köşesinde pah ve köşe
      yuvarlamanın iki ucu, iki çizgi arasında köşe yuvarlamanın kısalan uçları (`fillet_curves`).
    - Uygulamanın köşe komutu (`cad.entities.vertex`) kenarı yay ya da düz yaparken köşelerin Z'sini korur.
    - Uygulama geri yazımda GM-23'e kadar `carry_elevations` kullanır (`edit_geometry` `zs` yazmaz): komutların
      yanıtı değişmedi.
  - **Sınama:**
    - Bağımsız başvuru: 31 durum (`--test all xyz::`). Kaynak köşenin Z'si bit bit aynıdır. Yeni köşenin Z'si
      başvurununkinden en çok `SAME_PLACE` artı kenarın eğimi çarpı düzlemdeki sapma kadar ayrılır.
    - Durumlar: yönü çevir (çizgi, yol, eksik kot, alan), taşı, aynala, ölçekle, köşe ekle (çizgi, yol, yay), köşe
      sil, sadeleştir, patlat, kır (noktada, iki nokta arası, halka, yay, eksik kot, XY, düz kot, boyu tam olmayan
      kenarlar), buda, parçala (eşit, uzunluk), pah ve köşe yuvarlama, iki çizgi arasında köşe yuvarlama. Büyük
      koordinatta (TM, 4,4·10⁶ m) kır, köşe ekle, pah ve çeyrek dönüş.
    - Beş yeni birim sınaması (`coords::`): kenarın Z'si ve uçlarının tamlığı, köşe ekleme, çıkarma ve seçme, yolu
      kaynağın boyutunda kurma, temizlenen yolun Z'leri.
    - Bozma denemesi:
      - pahta iki kenar yer değiştirince altı köşe kırmızı;
      - `sub_path`'in “geçti mi” kuralı kalkınca boyu tam olmayan kenardaki köşe kırmızı. İlk 26 durum bunu
        yakalamıyordu, durum eklendi.
  - **Bulunan:** çağrı tablosunun (`tests/calls.rs`) köşe silme durumu yolun dışındaki bir sırayı sorar. Eski süzgeç
    hiçbir köşeyi silmiyordu; ilk yazımda `Coords::remove` çöktü. Davranış korundu.
  - **Yapılan (ikinci kısım):**
    - **Alan işlemleri** (birleşim, fark, kesişim, alanı çizgiyle bölme; `geom::region`, `geom::overlay`):
      - Kaynak kenarlarının uç Z'lerini düzenlemeye götürür (`Source::rise`; JSON'a yazılmaz).
      - Düzenlemenin köşesi Z'sini en alt sıradaki kaynaktan alır (`Vertices::give_z`). Konu nesne ilk kaynaktır, iki
        alanın kesişiminde onun kenarı kazanır.
      - Kaynağın köşesi kendi Z'sini tutar. Kenarın kesildiği yer kenar boyunca doğrusal Z alır, yayda açıyla.
      - Halka `Coords` olarak çıkar. Köşelerinden biri Z'liyse XYZ olur, Z'siz kalanlar eksik sayılır (`Gaps`; XY ile
        XYZ'nin karışımı GM-24'te komutun kararıdır). Hiçbiri Z'li değilse halka XY'dir.
    - Alan ile yol arasındaki çeviri (`area_of_entity`, `polylines_of_polygon`) Z'yi korur. Dairenin, elipsin,
      spline'ın ve NURBS'ün dış çizgisi XY'dir (düzlem Z'si GM-27).
    - Kesim çizgisi (`line_source`) çizginin ve yolun uç Z'lerini taşır (`ops::path::edge_ends`).
    - Düzenlemeyi kuran öbür 26 kaynak Z taşımaz (`rise: None`). Çoğu düzlem işidir: sembol, çizgi tipi, denetim.
      Z'si gereken işler GM-23'te kendi kuralına bağlanır: İzle, Biçim değiştir, Bitişik alan, alan araçlarının
      çizilen çizgisi. Uygulama oraya kadar `carry_elevations`'la yazar.
    - `Coords::put` yeri ve Z'yi birlikte yazar. `z_on_segment` bir noktanın kenar üstündeki Z'sini izdüşümle verir;
      uçtan öte eğim sürer. İki çizgi arasında köşe yuvarlama (`fillet_curves`) aynı işlevi çağırır.
    - **Uygulamanın köşesi** (`corner.rs`):
      - İki çizgide ve açık yolun uç kenarında kısalan ya da uzayan uç, kenarının Z'sini alır (`side_z`). Tutulan uç
        kendi Z'sini korur.
      - Aynı yolun iki ucu kapanırken her serbest uç kendi kenarının Z'sini alır.
      - Tüm köşeler'de çizgilerin uçları ve kesimler aynı kuralla Z alır.
      - Kesimin uçları iki kenarından Z alır, Kırp'sız da (`corner_side_z`). Yolun köşesinde bu kenarlar önceki ve
        sonraki kenardır.
      - Yay parçası Z'sizdir (GM-27).
  - **Sınama (ikinci kısım):**
    - Bağımsız başvuru 38 durum. Yeni durumlar: birleşim, fark, kesişim, yayın üstünden fark (yayda açıyla), alanı
      çizgiyle bölme, XY alanların birleşimi, büyük koordinatta fark.
    - Alan işleminin halkası izlemenin başladığı köşeden başlar. Sınama halkayı başvurunun ilk köşesinden okur
      (`cyclic`).
    - Uygulamaya yedi birim sınaması (`corner::z_tests`):
      - iki çizginin pahı ve yuvarlaması;
      - köşeye varmayan kenarın eğimiyle uzaması;
      - XY kenar;
      - aynı yolun iki ucu;
      - Tüm köşeler;
      - Kırp'sız kesim (alanın ilk köşesi ve iki çizgi).
    - Bozma denemesi:
      - düzenlemenin köşesi Z'sini sonraki kaynaktan alınca birleşim, fark, kesişim, yayın üstünden fark ve büyük
        koordinatta fark kırmızı;
      - `side_z` çizginin `za`'sını ve `zb`'sini değiştirince yedi birim sınamasının beşi kırmızı. Yeşil kalan ikisi o
        kola girmez.
    - Geometri çekirdeğini gören 23 crate'in sınamaları (5680), masaüstü (2698), modül paketleri ve programlar (648)
      yeşil. Masaüstünün takımında bilinen kararsız sınama (`long_menu_tests::typing_into_a_long_panel_narrows_it`)
      kırmızı çıktı, tek başına yeşil.
- [x] **GM-23 — İşlemlerin Z kuralı, ikinci dilim; `carry_elevations` kalkar.** Birinci kısım (3 Aralık 2026):
  çekirdeğin Uzat, Uzat-kısalt, Ötele, tutamaç ve Esnet işlemleri. İkinci kısım (3 Aralık 2026): Birleştir ve
  uygulamanın geri yazımı (`edit_geometry` çekirdeğin Z'sini yazar). Üçüncü kısım (3 Aralık 2026): köprü kalktı.
  Dördüncü kısım (3 Aralık 2026): köprünün gösterdiği, çekirdeğin işlemlerindeki Z kayıpları. Beşinci kısım (3
  Aralık 2026): blok patlatma, Dönüştür, genelleştirme ve kenar eşleme. Altıncı kısım (3 Aralık 2026): sahne
  sorgusu çekirdeğin Z'sini yazar. Yedinci kısım (3 Aralık 2026): Çizginin parçası, rotalar ve Toplu alan Z'yi
  çekirdekten alır. Sekizinci kısım (3 Aralık 2026): `carry_elevations` kalktı. Süre karşılaştırması (3 Aralık
  2026): büyük düzenleme yüz kat hızlı, öbür ikisi aynı.
  - İşlemler: Uzat, Uzat-kısalt, Ötele, Birleştir, tutamaç, Esnet, yazılan koordinat.
  - Değişen yanıtlar ayrı commit'tir ve önce kırmızı sınamayla gelir:
    - Birleştir'de iki ucun farklı Z'si korunur, aralarında düşey kenar olur;
    - kural 2'nin yerini köşenin kendisi alır;
    - Ötele'de en yakın nokta yerine karşılık gelen nokta kullanılır.
  - Kabul: `carry_elevations` sayısı 0; GM-20'nin tabanıyla süre karşılaştırması.
  - **Yapılan (birinci kısım, çekirdek):**
    - **Uzat** (`extend_entity`) ve **Uzat-kısalt** (`lengthen`): uzayan uç, uç kenarın eğimini sürdürür; düz kenarda
      uzunlukla, yayda açıyla (`z_on`, `between`). Kısalan yol kesildiği yerde kenar boyunca doğrusal Z alır. İki
      köşeye inen yol kendi boyutunda (XY, düz kot, köşe başına) yol kalır. Öbür köşeler kendi Z'sini korur.
    - **Ötele:** kopyanın her köşesi kaynağın bir köşesinde yapılır (`offset_path_from`, `offset_bulge_from`). O köşe
      karşılığıdır, kopyanın köşesi onun Z'sini alır: gönyenin ve pahın iki ucunun köşesi, açık yolun uçları. Yaylı
      yol ve alan aynı kuralla ötelenir; çizginin kopyası uçlarının Z'sini korur. Kirişleriyle ötelenen spline ve
      NURBS XY'dir (GM-27).
    - **Tutamaç:** köşe tutamacı yeri yazar, Z'yi korur (`moved_vertex`); çizginin ucu `za`'sını ve `zb`'sini korur.
      Düz kenarın orta tutamacının yeni köşesi bırakıldığı yerdedir: kenarın üstündeyse kenarın oradaki Z'sini
      alır, dışındaysa Z'siz kalır; bir ucu Z'siz kenarda da Z'siz kalır (aşağıda düzeltme, karar 8).
    - **Esnet:** taşınan köşe yerini değiştirir, Z'sini korur (`moved`): yol, parça, delik, spline'ın kontrol ve
      uydurma noktaları. Çizgi `za`'sını ve `zb`'sini korur.
    - Uygulama bu işlemleri ikinci kısma kadar `carry_elevations`'la yazar: komutların yanıtı değişmedi.
  - **Sınama (birinci kısım):**
    - Bağımsız başvuru 71 durum, 33'ü yeni:
      - uzat: çizginin iki ucu, yol, yay ucu, XY çizgi, düz kotlu yol;
      - uzat-kısalt: çizginin iki ucu, yol, yay ucu, iki köşeye kısalan yol;
      - ötele: çizgi, yol, pah ve gönye, düz kotlu yol, yaylı yol, alan;
      - tutamaç: çizginin ucu, yolun köşesi, kenar ortası, kapanan kenarın ortası, Z'si eksik köşe, Z'si eksik köşenin
        yanı, XY yol, düz kotlu yol;
      - esnet: çizginin ucu, yol, alan, düz kotlu yol;
      - büyük koordinatta (TM, 4,4·10⁶ m) uzat, ötele, tutamaç ve esnet.
    - Yeni sınama eski kodda kırmızıydı: uzat, ötele, tutamaç ve esnet Z'yi düşürüyordu (XY yol, Z'siz çizgi).
      Uzat-kısalt yolun uzayan ucunda eski Z'yi tutuyordu (eğimin sürdüğü 20,6 yerine 20,5).
    - Bozma denemesi: her kural ayrı ayrı bozulunca kendi durumları kırmızı.
    - Geometri çekirdeğini gören 23 crate'in sınamaları (5680), masaüstü (2698), modül paketleri ve programlar (648)
      yeşil. Masaüstünün bilinen kararsız sınaması (`long_menu_tests::typing_into_a_long_panel_narrows_it`) takımda
      kırmızı, tek başına yeşil.
  - **Yapılan (ikinci kısım):**
    - **Birleştir** (`join`): her köşe kendi Z'sini korur.
      - Buluşan iki uç, Z'leri aynıysa ya da biri Z'sizse tek köşedir. İkisinin de Z'si var ve farklıysa ikisi de
        kalır: ikincisi birincinin yerindedir, aralarında düşey bir kenar olur. Başka kotta kapanan halka son köşesini
        ilk köşenin yerinde tutar.
      - Zincir uzayda tek bir doğruysa (1 µm, `straight_in_space`) çizgi olur. Düzlemde düz ama kotta kırılan zincir
        çoklu çizgi kalır.
      - Yay XY'dir (GM-27). XY parçanın köşeleri Z'li zincirde eksik Z'lidir (`Gaps`); karışımın kararı GM-24'tedir.
      - Tekrar eden köşeyi temizleyen adım (`clean_bulge_coords_apart`) düzlemde aynı yerdeki iki köşeyi, Z'leri
        farklıysa, ikisini de tutar.
    - **Geri yazım:** `edit_geometry` çekirdeğin verdiği Z'yi yazar: çizginin iki ucu, yolun, alanın, deliğin ve
      parçanın köşeleri. Yazılan Z'yi `carry_elevations` ezmez. Z'siz dönen işlemde (yay, daire…) taşıma, kaldırılana
      kadar sürer.
    - **Bulunan:** çok parçalı çoklu çizginin kesilen iki köşeli parçası çizgi olarak döner. Yola çevrilirken köprüden
      geçip Z'sini düşürüyordu: çekirdekte `polyline_of_pieces`, uygulamada Kır'ın parçaları (`break_join.rs`).
      Taşıma bunu örtüyordu. `edit_geometry` Z yazınca Kır ve Buda'nın 27 ortak durumu kırmızıya döndü, iki
      düzeltmeyle yeşil. Köprü kalkınca derleyici bu türden kalanları gösterir.
    - Değişen yanıtlar, önce kırmızı:
      - Birleştir'in üç durumu: iki kotta buluşan uçlar düşey kenarla kalır, kotta kırılan zincir yol kalır, başka
        kotta kapanan halka son köşesini tutar. Eski kodda ilk kaynağın Z'si kazanıyordu, zincir çizgiye iniyordu.
      - Ötele'nin firketesi: pahın iki ucu ve dönüşün içindeki kesişim köşenin Z'sini alır. Eski kodda kesişim en yakın
        noktanın Z'sini alıyordu: köşeden 0,9 m ötede, sonraki kenarın üstünde 20,905 m (köşe 20 m).
  - **Sınama (ikinci kısım):**
    - Bağımsız başvuru 79 durum, 8'i Birleştir'in: tek kotta ve iki kotta buluşan uçlar, uzayda düz zincir, kotta
      kırılan zincir, başka kotta kapanan halka, tolerans içinde buluşan uçlar, XY çizgiler, büyük koordinat.
    - Ortak durumlar (`scripts/fixtures/reshape_command_cases.py`): Birleştir'e 5, Esnet'e 2, Kır'a 3 Z durumu.
      Birleştir'in üçü eski kodda kırmızıydı, öbürleri kapsamadır.
    - Uygulamanın birim sınaması (`offset::tests::a_copys_vertices_take_their_counterparts_zs_at_a_bevel_and_a_crossing`)
      eski kodda kırmızıydı.
    - Geometri çekirdeğini gören 23 crate'in sınamaları (5681), masaüstü (2699), modül paketleri ve programlar (648)
      yeşil. İki sınama yük altında bir kez kırmızı çıktı, tek başına ve yeniden koşulan takımda yeşil: `kentos-headless`
      `save_crash` ve masaüstünün `custom_crs` fare sınaması.
  - **Yapılan (üçüncü kısım, köprü):**
    - `Coords`'u yerlerden kuran `From<Vec<Vec2>>` ve `FromIterator<Vec2>` kalktı. Yerleri veren `into_xy` ve sahiplenen
      `IntoIterator` da kalktı.
    - Yerlerden yol kuran 312 yer (sınamalarda 93 daha) bunu açıkça söyler: `Coords::plane(…)`. Yerleri okuyan yer
      `into_parts().0` ya da `to_vec()` ile okur. Hiçbir yanıt değişmedi: köprü de aynı şeyi yapıyordu.
    - Düzlemde kalanlar ve gerekçeleri:
      - Mimari'nin öğeleri (duvar, döşeme, çatı, kiriş, kolon, korkuluk, açıklık, mahal): Z kattan ve kot farkından
        türetilir, saklanmaz (ADR 9407 §2).
      - Sembol, tarama sınırı, çerçeve, pafta, kâğıt, yazı ve ölçü: düzlem çizimidir.
      - Spline, NURBS, elips ve yayın çizgiye çevrilmesi: düzlem Z'si GM-27'dedir.
      - CBS kaynakları ve işlem araçlarının yeni nesneleri: katmanın boyutu GM-30'dadır.
      - Vektör oturtma (`warp`) Z'yi kendi `zs` listesiyle taşır, rotanın ölçüsüyle aynı yoldan. Yolu düzlemde verir;
        uygulama Z'yi o listeden yazar.
    - `Coords::into_written` yerleri ve sözleşmenin yazdığı `zs`'i verir. Sahne sorgusu işlemin alanlarını ve
      parçalarını onunla geri yazar.
    - **Köprünün gösterdiği Z kayıpları** sonraki commit'lerdedir, önce kırmızı sınamayla:
      - köşe ortaklığı (`topology_edit`), Bitişik alan'ın köşeleri (`adjoin::junctions`), Sürdür, yaylı kenarda
        Kenarı kaydır, NURBS'ün yönünü çevirme;
      - eşit olmayan ölçekli bloğun patlatılması: yerleştirme Z'siz Vektör oturtma'dan geçiyordu;
      - Dönüştür, genelleştirme ve kenar eşleme şekilleri Z'yi yalnız ayrı listede veriyordu;
      - sahne sorgusu, köşe sayısını değiştiren işlemde nesnenin Z'sini siliyordu (orta tutamaç).
  - **Sınama (üçüncü kısım):**
    - Geometri çekirdeğini gören 23 crate'in sınamaları (5681), masaüstü (2698) ve modül paketleri ile programlar
      (648) yeşil. Masaüstünün bilinen kararsız sınaması (`long_menu_tests::typing_into_a_long_panel_narrows_it`)
      takımda kırmızı, tek başına yeşil.
    - `make guard` yeşil. “the web” anan satırların tabanı 1844'ten 1835'e indi.
  - **Yapılan (dördüncü kısım, çekirdeğin işlemleri):**
    - **Köşe ortaklığı** (`topology_edit`): komşunun taşınan köşesi kendi Z'sini korur, taşıma düzlemdedir. Düz
      kenarın üstüne eklenen köşe kenarın orada doğrusal Z'sini alır, dışına konan Z'siz kalır. Silinen köşe öbürlerine
      dokunmaz. Çizgi iki köşeli yol
      olarak düzenlenir, `za`'sı ve `zb`'si korunur.
    - **Bitişik alan'ın köşeleri** (`adjoin::junctions`): komşunun ya da yeni alanın kenarına eklenen köşe kenarın
      orada Z'sini alır: düz kenarda uzunlukla, yayda açıyla.
    - **Sürdür** (`continue_path`): nesnenin köşeleri Z'lerini korur. Çizilen noktalar düzlemdedir, Z'leri yoktur;
      Z'li yolda eksik Z'li köşe olurlar (`Gaps`). Çizimin Z'si GM-25'in, karışımın kararı GM-24'ündür.
    - **Biçim değiştir** (`reshape_by`, yol): kalan köşe kendi Z'sini, buluşma noktası kenarın orada Z'sini alır
      (düz kenarda uzunlukla, yayda açıyla). Taslağın noktaları Sürdür'dekiler gibi Z'sizdir. Alanın Z'si bölge
      işlemlerinindir (GM-22).
    - **Kenarı kaydır, yaylı kenar** (`edge_shift`): iki köşe düzlemde kayar, Z'lerini korur; düz kenardaki gibi.
    - **NURBS'ün yönünü çevirme** (`nurbs_cuts::reversed`): kontrol ve uydurma noktaları Z'leriyle ters sıraya girer.
    - Uygulama bu işlemlerin sonucunu `edit_geometry`'yle yazar: Biçim değiştir, Sürdür ve Kenarı kaydır
      `shape_edits`'te, köşe ortaklığı `topology_follow`'da, Bitişik alan'ın komşuları `area_rules`'ta. Bu yazım
      ikinci kısımdan beri çekirdeğin Z'sini taşır, `carry_elevations` onu ezmez. Ortak durumların hepsi yeşil kaldı.
      Yanıt yalnız eski taşımanın kuralı işleminkinden ayrıldığı iki yerde değişir; ikisini kapsayan durum yoktu:
      - kaynağın köşesine, kenarına ya da ucunun uzantısına düşen çizilmiş nokta eskiden oradaki Z'yi alıyordu,
        şimdi Z'sizdir (ADR 9407 karar 10);
      - başka bir nesnenin köşesine taşınan ortak köşe eskiden o köşenin Z'sini alıyordu, şimdi kendi Z'sini korur.
  - **Sınama (dördüncü kısım):**
    - Bağımsız başvuru 98 durum, 19'u yeni:
      - köşe ortaklığı 7: taşıma, alanda ve çizgide ekleme, silme, Z'si eksik köşenin yanına ekleme, düz kotlu yol,
        XY yol;
      - Bitişik alan 2 (düz kenar, yay), Sürdür 3, Biçim değiştir 3, Kenarı kaydır 2 (düz kenar, yay);
      - büyük koordinatta köşe ortaklığı ve Bitişik alan.
    - Yeni durumların 15'i eski kodda kırmızıydı, Z düşüyordu. Öbür dördü kapsamadır: XY yol XY kalır, düz kenarı
      kaydırmak Z'yi zaten koruyordu.
    - NURBS sınaması (`a_reverse_turns_the_control_and_fit_points_with_their_zs`) eski kodda kırmızıydı.
    - Geometri çekirdeği, etkileşim ve uygulama crate'lerinin sınamaları (3341) yeşil.
  - **Yapılan (beşinci kısım, blok ve Dönüştür):**
    - **Eşit olmayan ölçekli blok** (`Blocks::explode`, `place`): yerleştirme düzlemdedir, her köşe Z'sini korur.
      Vektör oturtma Z'yi kendi listesiyle taşır; `warp_in_space` o listeyi şeklin köşelerine yazar. Köşe kendi
      Z'sini, yayın yerine geçen köşe yayın Z'sini açıyla alır. Yol kendi boyutunda kalır (XY, düz kot, köşe başına).
      Genişlikli düz kotlu yol tam yerleşir ve düz kotunu korur. Spline ve NURBS'ün Z'si GM-27'dedir.
    - **Dönüştür** (`convert`): yoğunlaştırma, halkaların çizgiye ve kapalı çizginin alana çevrilmesi, köşe ekleme.
      Z'yi ayrı listede verdiği gibi şeklin köşelerine de yazar (`coords_with`). Hiçbir köşesinde Z yoksa yol XY'dir.
    - **Genelleştirme** (`with_tracks`, alanın izleri): aynı.
    - **Kenar eşleme** (`edgematch`): yerine konan çizgi ve yol yazıldığı Z'leri taşır. Parça ekle'nin uca eklediği
      köşe o ucun Z'sini alır. XY yol XY kalır.
    - Uygulamanın Patlat komutu parçaları `edit_geometry`'yle yazar. Eşit olmayan ölçekli bloğun nesneleri artık
      Z'lerini korur, önce düzlemde kalıyordu. Dönüştür, genelleştirme ve kenar eşleme Z'yi ayrı listeden yazıyordu;
      yanıtları değişmedi.
  - **Sınama (beşinci kısım):**
    - Dört yeni sınama eski kodda kırmızıydı:
      - eşit olmayan ölçekli bloğun üç nesnesi: köşe başına Z'li yol, düz kotlu genişlikli yol, çizgi;
      - Dönüştür ve genelleştirmenin şekilleri;
      - kenar eşlemenin çizgisi ve yolu.
    - Kenar eşleme sınaması XY yolun XY kaldığına da bakar. Hazırlanan ilk kod XY yolu bütün köşeleri eksik Z'li
      döndürüyordu (`read_or_plane`); bozma denemesi sınamanın bunu yakaladığını gösterdi.
    - Geometri çekirdeğini gören 23 crate'in sınamaları (5686) yeşil.
  - **Düzeltme (karar 8, orta tutamaç):**
    - Birinci kısım orta tutamacın yeni köşesine kenarın yarısındaki Z'yi verdi. Dördüncü kısımda köşe ortaklığı
      komşunun köşesine kenarın izdüşümdeki Z'sini verdi, köşe kenarın dışında olsa da.
    - Kabul edilmiş kural başkaydı (ADR 0160 §4): kenarın üstündeki köşe kenarın oradaki Z'sini alır, dışındaki
      Z'siz kalır; düzenlenen nesne ile komşusu aynı köşede aynı Z'yi taşır. İlk yazım kenarın üstüne bırakılan
      köşeyle yolu kotta kırıyor, kenarın dışındaki köşeye Z uyduruyordu (ADR 9407 §6, karar 10).
    - Altıncı kısmın doğrulamasında `topology-edit` izi üç varyantta yakaladı. Adım 12'de düzenlenen parsel 101,5,
      komşusu 101,2 taşıyordu. Adım 13'te kenarın dışına sürüklenen köşeye ikisinde de Z verildi.
    - Kural tek yerdedir: `coords::z_put_on_segment` (1 µm, `TOUCH`). Tutamaç ve köşe ortaklığı onu çağırır. Yaylı
      kenarın orta tutamacı köşe eklemez, yayı o yerden geçirir.
  - **Sınama (düzeltme):**
    - Bağımsız başvuru 102 durum. Dört durum değişti: orta tutamaç kenarın dışında, alanın kapanış kenarında, düz
      kotlu yolda ve büyük koordinatta. Dört durum yeni: orta tutamaç kenarın üstünde, düz kotlu yolda kenarın
      üstünde, büyük koordinatta kenarın dışında; köşe ortaklığında kenarın dışına konan köşe.
    - Değişenlerin dördü ve yenilerin üçü eski kodda kırmızıydı. Düz kotlu yolun kenarın üstündeki durumu kapsamadır,
      eski kod da düz kotu veriyordu.
    - Yeşil: çekirdek, sahne sorgusu, uygulama ve etkileşim (3364); masaüstü (2702; iki menü sınaması yük altında
      kararsız, tek başına yeşil); modül paketleri ve programlar (648, `topology-edit` izi dahil).
  - **Yapılan (altıncı kısım, sahne sorgusu):**
    - `with_shape` çekirdeğin şeklini nesneye yazarken işlemin verdiği Z'yi yazar: yolun, alanın, deliklerin ve
      parçaların köşeleri (`zs_back`), çizginin uçları. İşlem Z vermediyse (düzlemde yol), nesnenin kendi Z'si köşe
      sayısı aynıyken kalır. Bu, Z'yi henüz taşımayan işlemlerin yoludur (GM-27).
    - Önce köşe sayısı değişince nesnenin Z'si siliniyordu, uygulama eski taşımayla Z veriyordu. Masaüstünün tutamacı
      ve çoklu tutamaçla Esnet'i bu yoldan yazar (`stretched`, sonra `edit_geometry`).
    - Masaüstünde görünen yanıt değişmedi. Orta tutamacın köşesi kenarın üstüne bırakılınca kenarın oradaki Z'sini
      alır, dışına bırakılınca Z'siz kalır (karar 8). Bu Z artık eski taşımadan değil çekirdekten gelir. Taşıma
      kalkınca yanıt aynı kalmalıdır.
  - **Sınama (altıncı kısım):**
    - Sahne sorgusunun iki birim sınaması (`shapes_in::z_tests`). Orta tutamacınki eski kodda kırmızıydı: köşe sayısı
      değişen nesnenin Z'si siliniyordu. Öbürü düzlemdeki yolun kuralını sabitler (kapsama).
    - Masaüstü, fare olaylarıyla ve yazılan noktayla (`grip_z_tests`): orta tutamaç kenarın dışında ve üstünde, köşe
      tutamacı, geri al. Eski kodda da yeşildi: eski taşımanın da verdiği yanıtı sabitler (kapsama); taşıma kalkınca
      bekçidir.
    - Bu kısmın doğrulamasında `topology-edit` izi karar 8'in ilk yazımını yakaladı (düzeltme yukarıda).
    - Geometri çekirdeğini gören 23 crate'in sınamaları (5688) yeşil. Düzeltmenin doğrulaması (çekirdek, sahne
      sorgusu, uygulama ve etkileşim 3364; masaüstü 2702; modül paketleri ve programlar 648) bu kısmın dosyalarıyla
      koştu.
  - **Yapılan (yedinci kısım, dönüşümler):**
    - **Çizginin parçası** (`substring`): parçanın köşeleri Z'yi kesimden alır (`sub_path`). Kaynağın köşesi kendi
      Z'sini, kesim kenarın oradaki Z'sini alır. Ayrı verilen Z listesi önce şeklin köşelerine yazılır (`with_zs`);
      sonradan taşıma yoktur.
    - **Rota** (`lrs`): rotanın parçası `Coords` taşır (`RoutePart.pts`). Rotayı kalibre et'in koyduğu köşe kenarın
      oradaki Z'sini alır (`split_at`, `Step::z`), rotanın köşeleri kendi Z'lerini korur. Ölçüyle uzatılan parçanın
      uçları da Z'yi kenardan alır (`stretch`). Rota oluştur'un parçaları ve rotaları düzlemdedir (GM-30).
    - **Toplu alan** (`polygonize`): bölgenin köşesi çizgilerin ucundaysa onların Z'sini alır. İki çizginin
      kesiştiği yerde çizim sırasındaki ilk çizginin kenarının Z'sini alır (çekirdeğin yüzleri). Uygulamadaki sonradan
      taşıma (`with_elevations`) kalktı.
    - Sahne sorgusu rotayı nesnenin Z'leriyle kurar (`route`). İşlem aracı kalibre edilen rotanın Z'sini çekirdekten
      yazar (`zs_of`).
    - Yanıtlar değişmedi: çekirdeğin verdiği Z, eski taşımanın bu işlemlerde verdiğiyle aynıdır. Uygulamanın ve
      işlem araçlarının ortak durumları değişmeden geçer.
  - **Sınama (yedinci kısım):**
    - Bağımsız başvuru 108 durum; altısı yeni: Toplu alan (kesişen çizgiler, XY çizgiler), Çizginin parçası
      (köşeden geçen ve tek kenarda), Rotayı kalibre et, Sürdür'de uç kenarın uzantısına çizilen nokta.
    - Yeşil: çekirdek, sahne sorgusu, uygulama, işlem araçları ve etkileşim (3504); masaüstü (2702); modül paketleri
      ve programlar (648).
  - **Düzeltme (Parçaları birleştir):**
    - Alan olmayan nesneden (kapalı yol) gelen parçanın Z'si siliniyordu (`contract_parts`, `zs: None`). İlk alanın
      Z'si varsa geometri yazılmış sayıldığından taşıma da yapılmıyordu, parça düzlemde kalıyordu.
    - Parça artık köşelerinin Z'sini taşır: çekirdeğin halkasındaki Z (`polygon_of_area`).
    - Sınama: `xyz_writes` (uygulama, `cad.areas.edit`) eski kodda kırmızıydı; uygulamanın sınamaları (996) yeşil.
  - **Yapılan (sekizinci kısım, taşıma kalkar):**
    - `cad.entities.edit` Z'siz gelen geometriyi düzlemde yazar (ADR 9407 karar 11). Köşeleri taşıyan düzenleme
      köşenin Z'sini yerinde tutar (`elevation::keep`): yol yol nesnedeki yerine göre, köşe köşe sırayla. Köşe sayısı
      değişen yol Z'siz kalır; kaldırılan parça ya da delik Z'sini götürür. Öbür düzenleme nesneyi Z'siz yazar,
      `elevation_lost` ile söyler.
    - Çekirdeğin `carry_elevations`'ı ölçünün işidir: adı `carry_measures` oldu, `carryElevations` işlemi kalktı.
      Uygulamanın `elevation::carry`'si kalktı. `carry_elevations` sayısı 0.
    - Refüj kapat'ın halkası kenarların köşelerinin Z'sini taşır (`median_ring`, `Coords`). Z'li kenarla XY kenar
      birlikteyse XY kenarın köşeleri eksik Z'lidir (GM-24 sorar).
    - Yazılmış Z'ye deliklerin ve parçaların delikleri de sayılır (`written`).
    - Sözleşmede `zs`'in açıklaması yeni kuralı söyler; komut kataloğu ve Python türleri yeniden üretildi.
    - Z'yi taşımaya bırakan üreticiler denetlendi. Refüj kapat ve Parçaları birleştir (ayrı düzeltme) Z'yi kendisi
      yazar. Öznitelikler'in kapatma ve genişlik düzenlemesi köşe sayısını değiştirmez, Z'yi `keep` tutar. Çizimi
      temizle'nin çizgi birleştirmesi yalnız Z'siz ve ölçüsüz çizgileri birleştirir. Elle Z'siz kurulan öbür
      geometriler yeni nesnedir.
  - **Sınama (sekizinci kısım):**
    - Ortak durumların üç yenisi eski kodda kırmızıydı, eski kodla koşulan 245 durumdan yalnız onlar. Z'si
      yazılmayan Kır parçaları düzlemde yazılır ve uyarılır; köşe sayısı değişen, Z'si yazılmayan tutamaç da öyle.
    - Üçüncüsü yalnız parçanın deliğine Z yazılan alandır: taşıma deliğin yazılan Z'sini eziyordu. Geometri bütün
      nesnedir, yazıldığı gibi yazılır.
    - Kır, Uzat, Köşe ekle, Yönü çevir ve Patlat'ın ortak durumları işlemin verdiği Z'yi yazar. Tutamaç ve Ötele'nin
      durumları Z'siz gönderir, köşeler Z'lerini yerinde tutar.
    - Çok parçalı alanın parçasız tutamacı (ortak durum) kalan halkanın Z'sini uyarısız korur. İlk yazımda `keep` yol
      sayısı değişince hiçbir yola Z vermiyordu; ortak durum bunu yakaladı, eşleştirme yapıya göre oldu.
    - Soy kaydı durumları yeniden üretildi. İkinci kısmın Kır ve Birleştir'e eklediği Z durumları o gün soy kaydına
      üretilmemişti; şimdi girdi.
    - Refüj kapat'ın kotlu kenarlı ortak durumu eski kodda da yeşildi (kapsama): eski taşıma da kenarların Z'sini
      veriyordu. Çekirdekteki `median_ring` sınaması halkanın Z'sini sabitler. İkisi, taşıma kalkınca üreticinin Z
      yazdığını korur.
    - Yeşil: çekirdek, sahne sorgusu, uygulama, işlem araçları, etkileşim, kcad ve komutlar (3844); sözleşmeler
      (403); masaüstü (2702); modül paketleri ve programlar (648).
  - **Süre, GM-20'nin tabanıyla** (yayın, i5-13500, `c86a408fa`; aynı ölçüm, aynı sıra, tek iş parçacığı):

    | İş | Köşe | GM-20 en iyi / ortanca | GM-23 en iyi / ortanca | RSS / tepe (GM-20 → GM-23) |
    |---|---|---|---|---|
    | CBS katmanı, GeoJSON alımı | 1 000 000 | 178,4 / 188,1 ms | 174,6 / 188,1 ms | 145 / 194 → 147 / 195 MB |
    | Eşyükselti, 0,25 m | 221 842 | 460,8 / 466,6 ms | 457,5 / 464,8 ms | 430 / 430 → 430 / 430 MB |
    | Büyük düzenleme, Ötele kopyası | 10 000 | 677,3 / 681,6 ms | 6,8 / 6,8 ms | 434 / 434 → 434 / 434 MB |

    - Büyük düzenleme yüz kat hızlandı. Kopyanın her köşesi Z'sini sıradaki köşeden alır (`elevation::keep`, O(V)).
      Önce kaynağın her köşesinde yere göre aranıyordu (taşıma, O(V·S)).
    - Alım ve eşyükseltinin farkı ölçümün oynaması içindedir: Z'yi `Coords` taşır, yol başına ek bir iş yoktur.
    - Bellek değişmedi. Sütun sürecindir, önceki işlerin ayırdığını da tutar (GM-20).
- [x] **GM-24 — Karışık boyut** (3 Aralık 2026).
  - Hata: `mixed_dimensions`. Komut girdisi `work` / `drop`; `drop`'un uyarısı `elevation_lost`'tur. Çalışma kotu
    proje ayarıdır (ayar şeması).
  - Birleştiren komutlar seçimi pencerede sorar. Python, MCP, eklenti ve ajan aynı girdiyi yazar.
  - Kabul: §9.2 bütünlüğü; kod tablosu; dört modülün matris sınaması.
  - Yapıldı (ADR 9407 karar 12):
    - Denetim tek yerdedir: `cad.entities.edit`'in yazımı (`edit/resolved.rs`, `mixed_dimensions.rs`). Sekiz komut
      `mixedDimensions`'ı ona verir; Toplu alan aynı kuralı kendi türetmesinde çağırır. Eski verinin karışık nesnesi ve
      blok patlatmanın parçaları sorulmaz.
    - Çalışma kotu `workingElevation`'dır (`cad.settings.set`, ayar şeması `project.workingElevation`); `.kcad`'de
      `kentos.working-elevation` uzantısıyla gelir (belirtim §3.6.1, Rust ve Python okuyucuları, geçerli ve bozuk
      örnek).
    - Masaüstünde soru çizimin üstünde karttır (`shell/mixed_notice.rs`); Proje ayarları › Genel'in Kot grubunda
      Çalışma kotu satırı vardır. Alan çizimin birimindedir ve yazılanı yuvarlamaz.
    - Ortak durumlar `mixed_dimensions_cases.py`'nin 33 durumu ve kuralla değişen eski durumlardır. Dört modülün
      programı `kentos-cad`'in `mixed_notice_tests.rs`'inde sınanır.
  - Kalan:
    - `cad.entities.create` karışık girdiyi sormaz: GM-26'dan beri karışık nokta listesi `invalid_input` ile
      reddedilir; listeleri ayrı boyutta olan nesne (Z'li dış halka, Z'siz delik) geçerlidir (ADR 9407 karar 16).
    - Topoloji onarımının sorusu bir ortak durumla kurulmadı: başvurunun bulguları Z'siz alanlarla kuruludur
      (`unreached.rs`).
    - Toplu alan'ın `work` durumu her köşenin kendi Z'sini sınamaz: kurulumun Z'li yolu çalışma kotundadır.
  - [x] **Ardı: soran, kendi yazısından sonraki gibi sürer** (3 Aralık 2026; ADR 9407 karar 17).
    - Kart, soruyu kimin sorduğunu tutar. Aracın olayında sorulduysa yanıt yazınca araç `Tool::answered`'ı alır:
      öntanımlı olarak biter, yol aracı (Biçim değiştir, Sürdür, Bitişik alan) baştan başlar. Seçimle hemen yazan
      araç (Parçaları birleştir) soruda zaten biter, seçim kalır. Pencerenin düğmesiyle sorulduysa pencere kapanır.
      Kapat hiçbir şeye dokunmaz.
    - `work` ne verdiğini söyler; pencere açıkken kart pencerenin üstündedir (önceden karartmanın altında kalıyordu).
    - Bağlı çizgiler izler, Z'siz nesneye Z getirmez (nokta düzenleyici, toplu düzenleme, Kot ağı): Z'siz parselin tek
      köşesine Z vermek her Z düzenlemesinde kartı açardı.
    - İzleme oynatıcısında kartın adımı var (`mixedNotice`); `continue`, `reshape`, `topology` ve `usage-line-parts`
      izleri soruyu ve yanıtı oynatır.
- [x] **GM-25 — Yeni nesnenin boyutu** (7 Aralık 2026; ADR 9407 karar 35).
  - CBS'de katmanın boyutundan gelir (GeoPackage z bayrağı, PostGIS türü).
  - Harita ve Yol'da çizim aracında “Z ile çiz” seçilir; kenetin Z'si köşeye geçer.
  - Mimari'de türetilir.
  - Kabul: resimler (`screens`), gerçek pencerede fare ve klavyeyle sınama, modül matrisi.
  - Yapıldı:
    - Çizgi, Çoklu çizgi ve Kapalı alan'ın nokta adımlarında “Z ile çiz (Z)” vardır (`ToolOption::DrawZ`). Harita, Yol
      ve modülsüz proje sunar; Mimari ve CBS'nin profili dışarıda bırakır. Seçim açılışta kapalıdır, araçlar arasında
      hatırlanır; Z tuşu çevirir ve ne yapacağını söyler.
    - Köşe kenetin yerindeyse kenetin Z'sini, değilse çalışma kotunu alır; imleç etiketi Z'yi gösterir. Veri
      katmanında geometri sütunu karar verir: Z'li sütunda istem “Z'li katman: köşeler Z alır” der.
    - `cad.line.create`, `cad.polyline.create` ve `cad.polygon.create` noktanın `z`'sini alır. Karışık liste ve `null`
      Z `invalid_input`'tur, sonlu olmayan Z `not_finite`'tir; Z'li alanda katman ve komşu kuralları reddedilir.
    - ADR §4'ün “ilk kenetin Z'sinden gelir”i yapılmadı: boyut sessizce değişmez, seçim istemde görünür. Sürdür ve
      Biçim değiştir'in taslağı düzlemde kaldı (karar 35, “Kalan”).
    - Sınama: `draw_z`'nin sekiz araç sınaması; üç yeni ortak durum dosyası (68 durum, `create_z_cases.py`), Python
      koşucusu onları oynar; MCP `new_zs`; modül matrisi (`module_surface_tests`); istemleri değişen dört iz (CBS
      zeminli üç izde seçenek yoktur).
    - Resimler `draw_z_scenes` (açık ve koyu tema, iki genişlik, 16 px yazı, CBS'nin Z'li veri katmanı). Gerçek
      pencere: `fixtures/interaction/real/cizgi-z.txt`, KentOS Harita'da. Z'li çizginin kotları 812.400 ve 813.150,
      3B uzunluğu 24.876 m; seçim kapalıyken çizilen çizgide “kot yok”.
- [x] **GM-26 — Sözleşme `Coord {x, y, z?}`** (3 Aralık 2026).
  - Eski `zs`, `za`, `zb` ve noktanın ayrı `z`'si okunur ve çevrilir, yazılmaz. Karışık nokta listesi reddedilir
    (`invalid_input`: telin bozukluğudur, sorulacak seçim yoktur; ADR 9407 karar 16).
  - Aynı işte değişenler: Python SDK türleri, MCP şemaları, eklenti API'si, ajanın araçları, katalog şeması.
  - Ortak durumlar bağımsız üreteçlerle yeniden üretilir.
  - Kabul: eski girdi örnekleri yeni çıktıya çevrilir; `pnpm py:test` ve MCP sınamaları yeşil.
  - Yapıldı (ADR 9407 karar 16):
    - Sözleşmenin noktası `Coord {x, y, z?}`'dir (`entity/coord.rs`). Her nokta listesi tek birimdir: yolun köşeleri,
      her delik ve parça, çizginin ve ölçünün iki noktası, noktanın yeri ve parçaları. Okuyucu (`entity/wire.rs`)
      eski alanları da okur; iki kez verilen kotu ve karışık listeyi reddeder.
    - Çekirdeğin JSON'u (`entity/z_json.rs`) aynı kuralla okur ve yazar; deliğin ve parçanın Z'si artık korunur.
    - Kalıcı özetler ve kimlikler eski biçimde hesaplanır (`zs_beside`): v1 kanonik metni, katman, nesne ve pafta
      özetleri, harita işinin onayı. Yayın planının bir oturumluk damgası kipsizdir.
    - Python SDK'sı eski alanları okur (`_runtime._old_zs`, üreteç `OLD_ZS`); düzenlemenin geometrisinde köşe sayısını
      tutmayan eski `zs`'i komutun sözüyle reddeder (komut `invalid_elevations` verir). Portalın türlerine `Coord`
      girdi; katalog ve MCP şemaları sözleşmeden üretildi. Şemanın bayrak ve liste alanları (`closed`, `mask`,
      `breaks`) eskisi gibi isteğe bağlıdır ve varsayılan değer yazmaz: tipli istemci onları her çağrıda yazmaz.
    - Raster noktaları nesneyi sözleşmenin kuralıyla okur; önceden noktadaki `z`'yi bırakırdı.
    - Ortak durumlar değerleri değişmeden taşındı: 220 dosya eski değerlerin yeni biçimidir. Öbür dördü: birleştirmenin
      yeni durumları, çağrı durumlarının beklentisi (girdileri eski biçimde kalır), belgenin işlem durumları ve geri
      dönüşün beklentisi (artık köşelerin Z'sini de karşılaştırır). Üreteçler çıktılarını `xyz_wire.wire`'dan geçirir,
      başka fikstürü `unwire` ile okur. Beklenen alanlarda noktası adlandırılmayan Z `p.z`, `a.z`, `b.z`, `pts.z`'dir.
  - Kalan:
    - Komut parametreleri kendi biçimlerini korur (`PointCreate.z`, eğim ölçüsünün `za`/`zb`'si, Kot ver'in `z`'si).
    - Eski KentOS sürümleri noktanın `z`'sini okumaz: masaüstü, sunucu ve SDK birlikte güncellenir.
    - Üreteçlerin kilitli ortamı (`.run/fixtures-py`) bu makinede kurulamadı: kilit GDAL 3.13.3 ister, sistemde
      3.12.2 var. Denetim aynı sürümlerle, yalnız GDAL'ı 3.12.2 olan bir ortamda koştu. Son basamakta ayrılan çıktılar
      (başka sayısal kitaplık) yazılmadı; kilitli ortamda bir kez daha `make fixtures-check` gerekir.
- [x] **GM-27 — `.kcad`: `kentos.xyz` uzantısı** (4 Aralık 2026).
  - Uzantı öbür türlerin düzlem Z'sini ve spline/NURBS Z'sini taşır.
  - Belirtimin §3.6.1 tablosuna girer. Rust ve Python okuyucuları onu okur; geçerli ve bozuk örnekleri vardır.
  - Şema numarası değişmez (`kcad_frozen.py`). Eski `null`'lu `zs` `Gaps` olarak açılır, kaydedince bayt bayt korunur.
  - [x] **Çekirdek** (3 Aralık 2026; ADR 9407 karar 18).
    - Daire, yay, elips, yazı, tarama, blok yerleştirme, kılavuz, tablo ve resim `z: Option<f64>` taşır.
    - Çekirdeğin JSON'u `z`'yi okur ve yazar. Dönüşümler onu korur.
    - Kesilen parçalar düzlemde kalır. Birleştir yalnız bir düzlemin yaylarını birleştirir. Çizimi temizle başka
      Z'deki nesneyi tekrar saymaz.
    - Sınama `tests/all/plane_z.rs`.
  - [x] **Sözleşme, `.kcad` ve köprüler** (4 Aralık 2026; ADR 9407 karar 18'in ikinci dilimi).
    - Sözleşmenin dokuz türü `z` taşır. Spline'ın noktaları ve NURBS'ün denetim ve uydurma noktaları `{x, y, z?}`
      listeleridir (`entity/curve_wire.rs`). Eski `zs` ve `fitZs` okunur; `fit`'siz `fitZs` reddedilir
      (`FIT_ZS_ALONE`).
    - `.kcad`'ın `kentos.xyz` uzantısı: belirtim §3.6.1, Rust ve Python okuyucuları, `xyz.kcad` ve altı bozuk örnek.
      Kaydın doğrulaması (sütunlar) Z'leri de karşılaştırır.
    - Köprüler Z'yi iki yönde taşır: sahne sorgusu, biçimlerin bloğu, çizim motorunun sahnesi, sunucunun resim
      köprüsü.
    - Düzenlemenin Z kuralı (`arch/elevation.rs`, `resolved.rs`): yerinde düzenleme düzlem Z'sini ve eğrinin
      Z'lerini korur, öbürü `elevation_lost` der. Eğri düzenlemenin denetim noktası taşıması ve ağırlığı Z'leri
      korur; eğriyi yeniden kuranlar uyarır.
    - Taramanın sınırını yeniden oluştur sınırı taramanın düzleminde kurar; karolu taramanın DXF'i de öyle yazılır.
      Çizimi temizle başka Z'deki daire ve yayı tekrar saymaz (`cleanup_command_cases.py`, iki yeni durum).
    - Üretilenler: SDK (eski `zs`/`fitZs`, `_runtime._old_zs`), katalog, OpenAPI, portal türleri, MCP şemaları.
  - [x] **İkinci kısım (GM-27b)** (4 Aralık 2026).
    - [x] **İşlemin koyduğu nesne** (4 Aralık 2026; ADR 9407 karar 19).
      - Böl ve Ölç'ün noktaları ve blokları nesnenin o yerdeki Z'sindedir: yolda kenar boyunca, yay, daire ve elipste
        düzleminde. Z'li nesnenin Z'siz kalan yeri `missing_z` uyarısıdır. Ortak durumlar
        `cad.entities.divide.z.json`.
      - Daire ve tam elips alan olarak düzlemindedir (`ops/areas.rs`).
      - Köşe yuvarlamanın yeni yayı, iki kenarın Z'si yayın uçlarında aynıysa o düzlemdedir.
      - Blok Patlat'ın parçaları yerleştirmenin Z'sindedir, eşit olmayan ölçekte de. Z'li parçanın Z'sine
        yerleştirmeninki eklenir.
      - Tara'nın taraması, bölgenin sınırı tek düzlemdeyse o düzlemdedir.
    - [x] **Bu türlerde Kot ver** (4 Aralık 2026; ADR 9407 karar 20).
      - Dokuz düzlem türü düzleminde, spline noktalarında, NURBS denetim ve uydurma noktalarında Sabit, Artır ve Kotu
        kaldır'ı alır. Kotu kaldır `elevation_lost` demez. Ölçü, yardımcı çizgi, ışın, raster, nokta bulutu, yapı öğesi
        ve kayıt kot almaz; ret ve araç onları sayar.
      - Öznitelikler'in Kot satırı bu türlerde de var; tutamaç, Koordinat oku ve kot ölçüsü Z'lerini okur. Yazının,
        kılavuzun, taramanın, bloğun, tablonun ve resmin sekmesinde Kot ver Düzenle'nin köşesindedir.
      - Ortak durumlar `elevation_kinds_cases.py`'nin 24 durumu (`cad.shapes.edit.kinds.json`).
    - [x] **Spline ve NURBS boyunca Z** (ADR 9407 karar 21).
      - [x] **Çekirdek ve onu kullanan işler** (4 Aralık 2026). Z'li eğri planı Z'yle değişmeyen bir uzay eğrisidir:
        spline'ın Z'si planın düğümlerinde dört noktasının Z'sinden, NURBS'ünki denetim noktalarının Z'lerinin
        ağırlıklı ortalamasıdır. Kirişler eğriden 0,1 mm içindedir, Z'leriyle. Böl ve Ölç'ün eğri üstündeki yerleri
        (`elevation_lost` kalktı, Z'siz aralık `missing_z`), Patlat'ın çoklu çizgisi, kapalı eğrinin alanı, Ötele'nin
        kopyası ve kesim çizgisi bu Z'yi alır. `curve_z.rs`'in 12 sınaması; `divide_z_cases.py`'nin yedi eğri durumu
        (mpmath).
      - [x] **NURBS'ün kesilen parçaları ve sınırlı Ötele Z'leriyle** (4 Aralık 2026; ADR 9407 karar 23). Kır ve
        Buda düğümü homojen koordinatta Z'yle ekler: parçalar uzayda aynı eğridir, Z'siz denetim noktasının payı olan
        nokta Z'sizdir; uyarı yok. Sınırlı Ötele'nin kopyası elipste düzleminde, spline ve NURBS'te eğrinin oradaki
        Z'sinde. Oturt, Kauçuk levha ve bloğun eşit olmayan ölçeği eğrinin noktalarının Z'sini korur.
        `curve_cuts_z.rs`'in 10 sınaması; `break_z_cases.py`'nin 25 durumu (mpmath).
      - [x] **Z'nin son basamağı** (4 Aralık 2026; ADR 9407 karar 24). NURBS'ün Z'si ilk Z'sine göre taşınır: tek kotlu
        eğri, parçaları ve sınırlı kopyası o Z'de, bit bit. Düğüm eklemenin dokunmadığı denetim noktaları yerini ve
        Z'sini korur. `curve_z_exact.rs`'in dört sınaması düzeltmeden önce kırmızıydı.
      - [x] **Eğriyi düzenle noktaların Z'lerini korur** (4 Aralık 2026; ADR 9407 karar 25). Geçiş noktalarından
        yeniden kurulan eğri her noktadan Z'sinde geçer (planı bit bit düzlemdeki); uç teğetinde Z uç kirişinin
        eğimiyle kalkar. Taşınan geçiş noktası Z'sini korur; eğrinin üstüne eklenen eğrinin Z'sini alır, dışına
        eklenen Z'sizdir ve komut sorar (`CurvesEdit.mixedDimensions`: `work`, `drop`). Denetim noktalarından kurma,
        Düğüm ekle ve Çoklu çizgiye çevir Z'leri taşır. `curve_build_z.rs`'in altı sınaması;
        `curves_edit_z_cases.py`'nin 31 durumu (mpmath); `test_curve_zs.py`.
      - [x] **Kot ver'in Yol boyunca doldur'u eğride** (4 Aralık 2026; ADR 9407 karar 22). Spline'ın noktaları eğri
        boyunca (aralığın düzlemdeki boyu), NURBS'ün denetim noktaları çokgen boyunca, Z'li uydurma noktaları kendi
        yolları boyunca dolar. Kuralın ulaşmadığı eğri eğrinin sözüyle söylenir; çizim denetiminin eğri bulgusu ve
        onarımı da öyle. Ortak durumlar `elevation_fill_cases.py` (mpmath) ve `elevation_kinds_cases.py`.
    - [x] **Ölçünün patlatılması** (4 Aralık 2026; ADR 9407 karar 26). Parçalar ölçünün noktalarının paylaştığı Z'dedir:
      iki noktası bir Z'deyse o Z, kot işaretinde noktasının Z'si. Paylaşılan Z yoksa parçalar Z'siz yazılır,
      `elevation_lost` ölçü başına söyler. Bloğun Z'li ölçüsünün kayıp sayılması ayrı commit'le düzeldi.
      `plane_z.rs`'in yeni sınaması; `explode_dimension_z_cases.py`'nin 23 durumu.
- [x] **GM-28 — Eksik kot.**
  - Çizim denetimi “eksik kot” bulgusu verir. Z'ye dayanan iş `missing_z` ile reddeder: üçgen model, eşyükselti, hacim,
    3B uzunluk, eğim, XYZ dışa aktarım.
  - Kot ver'e “yol boyunca doldur” biçimi eklenir (`cad.entities.edit`, `elevation`); doldurulamayan köşe raporlanır.
  - Kabul: §9.2 bütünlüğü (katalog, şerit, işlem düzeyi, ≥20 ortak durum, kanallar).
  - [x] **Yol boyunca doldur** (3 Aralık 2026; ADR 9407 karar 13).
    - `cad.shapes.edit`'in `elevation` işi `{"mode": "fill"}` alır; yazımı `cad.entities.edit`'in `elevation`'ıdır,
      tek geri alma adımı “Kot ver”. Hesap `kentos_geometry_core::ops::elevation_fill::fill_along`'dadır.
    - Kodlar: `nothing_to_fill` (ret), `elevation_unfilled` (uyarı). Kot ver'in istemi ve şeridin listesi “Yol boyunca
      doldur (D)”; simgesi `setElevationFill`.
    - Ortak durumlar `elevation_fill_cases.py`'nin 24 durumu (`cad.shapes.edit.fill.json`, mpmath ile).
  - [x] **Çizim denetiminin “eksik kot” bulgusu** (3 Aralık 2026; ADR 9407 karar 14).
    - `cad.drawing.inspect`'in sağlığı eksik kotlu her nesneyi `missing_z` uyarısıyla, Z'siz köşeleriyle verir;
      öbür sağlık bulgularından sonra, çizimin sırasıyla.
    - Geometri denetimi'nde başlığı “Eksik kot”, düğmesi “Yol boyunca doldur” (Kot ver'in komutu, tek adım). Çoklu
      noktanın düğmesi kapalıdır: onarımı Patlat, sonra Sabit.
    - Ortak durumlar `elevation_fill_cases.py`'nin 24 durumu (`cad.drawing.inspect.missing.json`).
  - [x] **`missing_z`** (3 Aralık 2026; ADR 9407 karar 15).
    - Arazi yüzeyi karışık kırık hattı `missing_z` ile bırakır; hiç Z'si olmayanınki `no_height` kalır.
    - Çoklu noktanın Z'li noktaları alınır, nesne “kısmen kullanıldı” diye söylenir.
    - XYZ yaz `withoutZ: zero` ile karışık yolu reddeder; çoklu noktanın noktaları tek noktalar gibi yazılır.
    - 3B uzunluk eksik kotta gösterilmez. Boru denetimi Z'si eksik boruyu `noInvert` ile verir.
    - Kural paylaşılan sözleşmededir (`Entity::mixes_z`).
- [x] **GM-29 — Değişim biçimleri.**
  - DXF: LWPOLYLINE'ın 38'i `Level`'dır, 3B POLYLINE `Each`'tir; sıfır kuralı sürer.
  - Öbürleri: Shapefile Z, GeoJSON (iki ve üç sayılı karışık dizi `Gaps`'tir), NCZ, LandXML (Y X Z sırası), GeoPackage,
    CSV nokta alımı.
  - Kabul: bağımsız okuyucularla gidiş-dönüş (`tools/formats/gis.py`, `tools/kcad/kcad.py`).
  - [x] **Birim ölçeği** (4 Aralık 2026, d7eb41ae9; ADR 9407 karar 27). Düzlemin Z'si ve eğrinin Z'leri de
    ölçeklenir: Birimi değiştir ve başka birimli DXF onları ölçeklemiyordu.
  - [x] **DXF** (4 Aralık 2026, 16e2c4ccd; ADR 9407 karar 27). Dokuz düzlem türü Z'siyle, spline ve NURBS noktalarının
    Z'leriyle, ölçü `za`/`zb`'siyle yazılır ve okunur. Blok yerleştirmesi Z'siyle blok kalır; Z'de ölçekli kotlu blok
    açılır. Kılavuzun köşeleri farklı kotlardaysa Z'siz alınır ve söylenir. Z'siz çizimin baytları değişmedi.
  - [x] **Kotlu bloğun yerleştirmesi** (4 Aralık 2026; ADR 9407 karar 27, düzeltme). Yazıcı Z ölçeğini 1 yazar, çünkü
    KentOS'un ölçeği Z'yi ölçeklemez; önce ölçeği yazıyordu. Okuyucu Z'si ters çevrilmiş (−1) kotlu bloğu da açar.
  - [x] **Yerleştirmenin çizdiği parçalar** (7 Aralık 2026; ADR 9407 karar 27, düzeltme). Çekirdeğin açılımı
    (`Blocks::expand`, `Blocks::piece`, iç içe yerleştirme) parçaları Patlat gibi yerleştirmenin Z'siyle yükseltir:
    sahne, nesnelerine açılarak yazılan dışa aktarımlar ve sunucunun izdüşümü. Önce yalnız Patlat yükseltiyordu.
  - [x] **NCZ** (4 Aralık 2026; ADR 9407 karar 27). Dairenin, yayın ve yazının kaydındaki yükseklik düzlemin
    Z'sidir; 0 ve yazının kalem kalınlığı kot değildir. Yeni fixture `09-kotlar.ncz`; öbür sekizinin baytları
    değişmedi. Kanallar NCZ'yi aynı okuyucuyla açar; var olan çizime NCZ alımı kanallarda komut değildir (Z'den
    ayrı bir eksik, ADR'de).
  - Shapefile, GeoJSON, KML, GPX, LandXML ve koordinat dosyaları noktanın ve yolun Z'sini ADR 0142'den beri taşır;
    düzlem türleri bu biçimlerde yoktur. GeoPackage GM-30'dadır.
- [x] **GM-30 — CBS** (4 Aralık 2026, alt maddelerin hepsi).
  - Çizime çevirme Z'yi `Coords`'ta tutar, `zs`'e bölmez (`gis/gis_set.rs:496` ve kardeşleri). Düzenleme oturumu Z'yi
    geri yazar.
  - Katmanın boyutu yeni nesnenin boyutudur. M ayrı kalır (ADR 0224).
  - Kabul: GeoPackage ve PostGIS'te Z'li katman açılır, düzenlenir, kaydedilir; Z değişmez. Karşılandı: Veri
    katmanının kaydı ve Çizime çevirme maddelerinin sınamaları bunu GeoPackage'ta ve gerçek PostGIS'te yapar.
  - [x] **Nesnenin satırı** (4 Aralık 2026; ADR 9407 karar 28, düzeltme). Daire, yay ve elips düzleminin Z'siyle,
    spline ve NURBS eğrinin Z'siyle tabloya yazılır (GeoPackage, CSV'nin WKT'si, veri katmanının kaydı); önce Z'leri
    düşüyordu.
  - [x] **Veri katmanının kaydı** (4 Aralık 2026; ADR 9407 karar 28, düzeltme). Sütunun Z'si üç durumdur
    (`kentos_data::Presence`: GeoPackage bayrağı 0, 1, 2; PostGIS'in tipi, tipsiz `geometry` isteğe bağlı). Kayıt Z
    uydurmaz, atmaz: sütuna uymayan nesneyi onaran Kot ver biçimiyle reddeder, nesne bekler. Önce Z isteyen sütuna 0
    yazılıyor, Z almayana ve isteğe bağlı sütuna giden Z'ler düşüyordu. Ortak durumlar 38'den 44'e; PostGIS'te
    sürücünün ve uygulamanın sınaması gerçek veritabanında. M önceki gibi (ADR 0224'ün alanında ayrı açık).
  - [x] **Dışa aktarım ve kaynağa taşıma** (4 Aralık 2026; ADR 9407 karar 28, düzeltme). `z` verilmezse Z
    katmanınkidir: çizim katmanında nesnelerinki (bazısı Z'liyse her satır kendi Z'siyle). Shapefile ve PostGIS
    tablosu karışık katman için sorar (`mixed_elevations`); taşıma onu ve eksik kotlu nesneyi reddeder
    (`unwritable_objects`, Kot ver'le onarılır). `z: true` eksik kotlu nesneye Z uydurmaz; CSV'nin X ve Y sütunlarına
    `z` eklenir. Önce bütün Z'ler düşüyordu. Ortak durumlar 72'den 92'ye, 14'ü düzeltmeden önce kırmızı. Masaüstünde
    Z boyutu üç seçenekli.
  - [x] **Yazı tablosu** (4 Aralık 2026; ADR 9407 karar 28, düzeltme; ADR 9114 §8). Satırın Z'si yazının
    düzlemidir: alınan yazı onda durur, kaydedilince geri yazılır. Taşınan yazıların tablosu onların Z'sini alır
    (bazısı Z'liyse GeoPackage'ta her satır kendi Z'siyle; PostGIS'e taşıma reddedilir). Önce yazı tablosu hep Z'siz
    kuruluyor, satırın Z'si okunmuyordu. Ortak durumlar: oturum 44'ten 46'ya, taşıma 37'den 39'a.
  - [x] **Var olan tabloya ekleme** (4 Aralık 2026; ADR 9407 karar 28, düzeltme; ADR 9339). Eklenen tablonun Z'si
    sütununkidir. `z` verilmeden Z almayan sütuna Z'li, Z isteyene Z'siz nesne yazılmaz: dışa aktarım sorar
    (`unfit_elevations`), taşıma reddeder (yazıların tablosu da). Eklenen tabloyu okuyan katman Z'yi sütundan okur.
    Önce satırlar katmanın Z'siyle yazılıyordu: PostGIS sürücüsü onları sütuna zorlayıp Z'leri sessizce düşürüyor ya
    da 0 veriyor, GeoPackage bayrağa uymayan satır yazıyordu. Ortak durumlar: dışa aktarım 55'ten 59'a, taşıma 39'dan
    44'e; 103 durumdan 6'sı düzeltmeden önce kırmızıydı.
  - [x] **İşlem araçlarının yeni nesneleri** (4 Aralık 2026; ADR 9407 karar 29, düzeltme; ADR 0201). Çekirdekte yolun
    Z'leri kenarlarının yanındadır (`Run`), noktalarınki `Coords`'ta. Kırp, bindirmeler, Birleştir, Onar ve Koordinat
    sistemine dönüştür'de tutulan köşe kendi Z'sini, kenarda yaratılan köşe kenarın Z'sini alır. Tampon araştırıldı ve
    düzlemde kaldı: yerleri nesneden uzaktadır, Z uydurulmaz. Z'li ve Z'siz köşeyi birleştiren sonuç Z'siz yazılır ve
    söylenir; zaten eksik kotlu girdininki olduğu gibi kalır. Önce yol ve nokta sonuçları düzlemde kuruluyor, karışık
    alan sessizce yazılıyordu. Ortak durumlar: çekirdek 17, işlem araçları 7 yeni durum (`geometry-z.kcad`); düzeltilen
    gruplar eski kodda kırmızıydı. İşlem araçlarında `work`/`drop` seçimi yoktur (açık, ADR'de).
  - [x] **Rota oluştur** (4 Aralık 2026; ADR 9407 karar 30, düzeltme; ADR 0224). Parçanın köşeleri Z'leriyle gelir.
    Buluşan uçlar §3'ün Birleştir kuralıyla birleşir: aynı Z'de tek köşe, iki Z'de düşey kenar. Ölçü düzlemdeki
    uzunluktandır; düşey kenarın ikinci köşesi birleşimin ölçüsünü alır, ölçüler Z'siz rotanınkidir. Z'li ve Z'siz
    parçayı birleştiren rota Z'siz yazılır ve söylenir. Önce parçalar ve rotalar düzlemde kuruluyordu. Ortak durumlar:
    çekirdek 8 yeni (`lrs_cases.py`), işlem aracı 1 yeni (`lrs-z.kcad`); ikisi de eski kodda kırmızıydı.
  - [x] **Çizime çevirme** Z'yi taşır: alınan satırın Z'leri nesnenin noktalarındadır, kaydedince geri yazılır
    (ortak durumlar, PostGIS kabulü). Sözleşmenin Rust türü yolun Z'sini `zs` sütununda tutar; GM-26 tel biçimini
    `Coord` yaptı, türü değil. Çekirdeğe `Coords` olarak geçer, kayıp yoktur.
- [x] **GM-31 — Sunucu** (4 Aralık 2026; ADR 9407 karar 31).
  - CAD izdüşümü XYZ nesnede `geometry(…Z)` yazar. Tek WKB kodeği kalır: veri sürücüsününki; `geometry-core/src/ewkb.rs`
    kalkar.
  - Var olan izdüşümler yeniden kurulur. `cad_definition` kaynak kalır (CLAUDE.md §15).
  - Kabul: gerçek PostGIS'te sınanır (`sunucu-db-sinamasi` becerisi). Karşılandı: `tests/all/projection_z.rs` PostGIS
    3.6'da boyutu, Z aralığını, yayın iç noktasının Z'sini, gidiş-dönüşü ve yeniden kurmayı sınar.
  - Yapılan: izdüşüm `cad/projection.rs`'tedir (sürüm 2). Konumlarından biri Z'siz kalacak nesne düzlemde yazılır.
    Var olan izdüşümleri `kentosd migrate` kurar (`projections::rebuild`, migration 0055).
- [x] **GM-32 — Koordinat dönüşümünde Z.**
  - Düşey datum aynıysa Z olduğu gibi geçer. Değişiyorsa komut açıkça sorar: geoit modeliyle (ADR 0631) ya da Z'yi
    bırakarak, raporla.
  - Kabul: `+v_3=0` yolu Z'li nesneye sessizce uygulanmaz; ortak durumlar bağımsız başvuruyla.
  - [x] **Katmanın koordinatlarını dönüştür** (4 Aralık 2026; ADR 9407 karar 32, düzeltme). Kural tektir
    (`crs_heights::object_zs`): aynı düşey sistemde ya da datum kaymıyorsa Z geçer, aynı datum iki birimdeyse birimle
    çevrilir, öbür durumda komut sorar (`vertical_datum`): `z: geoid` kotların yoluyla (geoit, datum kayması, konum 3B
    yoldan), `z: drop` Z'siz ve söylenerek. Nesnelerin kotları `fromHeights`'tir. Önce Z her durumda olduğu gibi
    kalıyordu. Ortak durumlar 24'ten 29'a ve yeni dosya 22 durum (PROJ'un ızgaralı boru hattı ve ikinci yol);
    pencerede Nesnelerin kotları ve Z'ler seçimi.
  - [x] **İşlem araçlarının Koordinat sistemine dönüştür'ü** aynı kuralla (7 Aralık 2026; ADR 9407 karar 32, düzeltme).
    Araç iki seçenek alır: Nesnelerin kotları (Belirtilmemiş, Elipsoit, Projeninki) ve Z'ler (Sorulsun, Çevrilsin,
    Bırakılsın). Sorulsun'da kuralın sorusu ret iletisidir. Konum ve Z `crs_heights::move_point`'tan, çekirdeğin
    `reproject_with`'iyle geçer. Önce Z her durumda olduğu gibi kalıyordu. İşlem durumları 31'den 37'ye, yeni çizim
    `geometry-z-kot.kcad`; geoitle çevirme PROJ'un ızgaralı boru hattıyla ve ikinci yoldan.
  - [x] **Alımın açık dönüşümü** aynı kuralla. WGS 84'e dışa aktarımın Z'si değerlendirilir.
    - [x] Komutlar (7 Aralık 2026; ADR 9407 karar 32, düzeltme): DXF ve DWG, Shapefile, GeoJSON, KML, GeoPackage ve
      onun yolundan geçen CSV, FlatGeobuf, Parquet, GML aynı girdileri alır (`fromHeights`, `z`; `import_zs`). Önce
      alım Z'yi her durumda olduğu gibi bırakıyordu. Ortak durumlar: GeoJSON 35'ten 44'e (elle yazılmış ED50 dosyası,
      geoitle çevirme PROJ'un ızgaralı boru hattıyla), Shapefile 52'den 53'e, CSV 21'den 23'e, DXF 64'ten 67'ye; on
      bir eski durum Z'lerin kaldığını söyler.
    - [x] Masaüstünün alım pencerelerinde soru ve iki seçim (7 Aralık 2026): GeoJSON, Shapefile, KML, CSV,
      FlatGeobuf, GeoParquet, GML, DXF ve NCZ pencereleri katman penceresinin bileşeniyle (`exchange::zs`) sorar.
      Altı pencere sınaması durumların sonucunu verir; resimler `.run/gui-evidence/gm-32-alim/`. DXF ve DWG penceresi
      “Projenin sistemine çevir”i artık gösterir (okuma kapsamı verir; ADR 1109'un düzeltmesi).
    - [x] WGS 84'e dışa aktarımın Z'si (ADR 9407 karar 33).
      - [x] Komut (7 Aralık 2026, düzeltme): `cad.layers.export`'un GeoJSON'u ve KML'i biçimin kotunu kuralın hedefi
        sayar (`export_zs`): GeoJSON'unki WGS 84 elipsoit yüksekliği, KML'inki EGM96 kotu. Düşey datum değişiyorsa
        sorar (`vertical_datum`, yanıt `zMove`). GPX projenin kotunu metre yazar; MapLibre'nin GeoJSON'u Z'siz ve
        söyleyerek. Önce Z'ler biçimin kotu sayılarak olduğu gibi yazılıyordu. Yeni ortak dosya 21 durum (PROJ'un
        ızgaralı boru hattı ve ikinci yol); biçimlerin ve MapLibre'nin sınamaları.
      - [x] Masaüstü (7 Aralık 2026, düzeltme): Farklı kaydet… komutun sorusunu altında söyler, Z boyutu'nun altında
        Z'ler'i (Çevrilsin, Bırakılsın) açar ve yanıtı `zMove` olarak gönderir. GeoJSON, KML/KMZ ve GPX pencereleri
        kuralı yazmadan önce komutun çekirdeğinden sorar (`zs::export_rule`; Z'li nesneyi yazıcıların kuralı sayar,
        `wgs84::with_z`). Soruda hiçbir şey yazılmaz. Önce pencereler Z'leri olduğu gibi yazıyor, Farklı kaydet soruyu
        yanıtlayamıyordu. Dört pencere sınaması ortak durumların çizimiyle (`exchange::zs_export_tests`); resimler
        `.run/gui-evidence/gm-32-disa/`.
- [x] **GM-33 — 3B uzunluk ve dönüşümler** (7 Aralık 2026; ADR 9407 karar 34).
  - `length_3d` köşe köşe `hypot3` ile hesaplanır; yayda düzlem yay uzunluğu ve yükselişle.
  - Taşı'ya isteğe bağlı `dz` eklenir. Ölçekle Z'yi ölçeklemez.
  - Kabul: el hesabı durumları, ör. (0,0,10)–(10,0,20) kenarı √200.
  - [x] **3B uzunluk** (düzeltme). Düz kenar `hypot3` ile tek yuvarlanır. Önce düzlem uzunluğu ve yükseliş ayrı
    yuvarlanıyordu: (0,0,0)–(1,1,1) kenarı 1,7320508075688774 çıkıyordu, √3'e en yakın sayı 1,7320508075688772'dir.
    Ölçü durumları 224'ten 236'ya çıktı: el hesabıyla dört kenar (√200, √3, 13, kotlu kısa kenar) iki başlangıçta
    sınırsız, kapalı kare ve yükselen yarım daire uzunluk sınırıyla. Düzeltmeden önce dördü kırmızıydı.
  - [x] **Taşı'nın `dz`'si.** `cad.entities.transform`'un `move`'u `dz` alır. Nesnenin tuttuğu her Z yükselir
    (`Shape::raise_z`), eksik Z eksik kalır. Z'siz nesne düzlemde taşınır ve sayılarak söylenir (`z_not_moved`);
    Mimari'nin yapı öğeleri de öyledir. Kopyala aynı girdiyi alır. Ölçekle, Döndür ve Aynala'nın Z'ye dokunmadığı
    ortak durumla sabitlendi. Masaüstünün Taşı ve Kopyala araçları `dY,dX,dZ` yazılışını alır. Ortak durumlar
    64'ten 72'ye çıktı; Python koşucusu da aynı dosyayı oynar. Katalog ve SDK yeniden üretildi.
- [x] **GM-34 — Arayüz** (7 Aralık 2026; ADR 9407 karar 36).
  - Koordinat satırları Y, X, Z (Harita, CBS) ve X, Y, Z (Mimari, Yol) olur. Alan araçlarında “kot” sözcüğü kalır.
  - “(bazı köşeler kotsuz)” yerine “eksik kot” yazılır.
  - Öznitelikler, tutamaç etiketi ve Koordinat oku güncellenir.
  - Sorular karara bağlandı (ADR 9407 “Sonradan verilen kararlar”): koordinatın üçüncü ekseni “Z”dir; M `Coords`'a
    girmez; ayrı bir 3B ölçek komutu yoktur.
  - Kabul: resimler açık ve koyu temada, yazı ölçeğiyle; gerçek pencerede sınama (`scripts/usage/real/`).
  - Yapıldı:
    - Öznitelikler'in satırları “Z (başlangıç)”, “Z (bitiş)”, “Z” (çizgi, çoklu çizgi, alan, çok noktalı nesne,
      düzlemdeki türler, birden çok nesne); tutamaç etiketi “Z 104.000 m”, üzerine gelme kartı “Z”. Koordinat oku'nun
      kutusu, köşe tablosu, Noktalar, alt panelin nokta listesi ve alım pencerelerinin sütunu “Z”. Z açıklamasızdır:
      Y ve X'in “(sağa)”, “(yukarı)”su iki geleneğin eksen değişiminden doğar, Z yer değiştirmez.
    - Bazı köşesi Z'siz nesnenin Z'sinin altında “(eksik kot)”. Geçmiş `z`'yi “Z”, Taşı'nın `dz`'sini “Z farkı” diye
      yazar; parantez içinde eksen harfi büyük kalır.
    - Taşı'nın istemi Mimari ve Yol'da zaten “dX,dY ya da dX,dY,dZ” idi (`axes_text`); sınaması eklendi. Koordinat
      oku'nun açıklaması eksen sırasını adlandırmaz.
    - Kot alanın sözcüğü olarak kaldı: Kot ver, Kot oku, kot ölçüsü, kat kotu, “Kot farkı”, ölçü noktasının “Kot (Z)”'si.
    - Resimler `axis_z_scenes` (11 sahne, iki tema, iki genişlik, 16 px yazı); gerçek pencere KentOS Harita
      (`z-eksen.txt`) ve KentOS Yol (`z-eksen-yol.txt`).

## Sıra önerisi

1. GM-01 → GM-02. Ardından Aşama B başlayabilir.
2. GM-03 … GM-08 sırasızdır; GM-05 başarım için öndedir. GM-09 en sondadır, çünkü düzeltmeler ortak türün üstünde
   yapılır.
3. GM-20 → GM-21 → GM-22 → GM-23. Motor bu noktada Z'yi taşır; sözleşme değişmez.
4. GM-24 → GM-28 (karışım ve eksik kot), sonra GM-26 → GM-27 (sözleşme ve dosya birlikte).
5. GM-29 → GM-30 → GM-31 → GM-32 → GM-33.
6. GM-25 ve GM-34 en sondadır (arayüz).

Yürütme (2 Aralık 2026, sahibin sözü: “Sen karar ver ve devam et bitene kadar da durma”): `geometri` dalında, sırayla.
Her madde ya da ilişkili madde kümesi bir commit'tir ve biten madde burada tarih ve commit'le işaretlenir.

## Okunmayan

- Ekran ve GPU tarafı (`render/*`, arayüz kitinin `mesh.rs` ve `view_cube.rs`'i): f32 ekran hesabıdır, ADR 9406'nın
  dışındadır. Yalnız sayıldı.
- `interaction` crate'inin kenetleme matematiği.
- Yol modülünün eksen geometrisi: yalnız `alignment/trace.rs` ve `alignment/offset.rs` okundu.
- IFC'nin geometri hattı (`ifc-lite-geometry`, `nalgebra`): dış kitaplıktır, yalnız bağımlılık olarak bakıldı.
- Sunucunun PostGIS SQL'i: yalnız `cad.rs` ve `ewkb.rs`.
- Okuyucular: `formats`'ın yalnız `geom.rs`'i ve `dxf/entity.rs`'i okundu.
- Python SDK, MCP şemaları ve eklenti API'sinin kot alanları sayılmadı. GM-26'da okundu: SDK'nın tipli katmanı
  ve MCP'nin şemaları sözleşmeden üretilir, eklenti SDK'yı kullanır.
- Çözücü dışındaki `Vec<Vec<f64>>`'ler (raster bantları, yay listeleri) yargılanmadı.

## Düzeltmeler

- Kilit dosyasındaki `glam` 0.30–0.33 derlenmiyor: `nalgebra`'nın zayıf (`?/std`) özellikleridir. “Dört `glam`
  sürümü derleniyor” sayılmamalı.
- İlk sayımda vektör kalıbının önündeki `\b` `[f64; 2]`'yi kaçırıyordu (104); düzeltilmiş betikle 129. ADR 9407'nin
  taslağındaki kot sayıları (1 468, 773, 106, 223) yeniden üretilemedi; Ek A'nın betiğiyle 1 365, 723, 86, 211.
- İlk taslakta dört `Vec<Vec<f64>>` çözücüsü ve dokuz tekillik kuralı vardı. `arch_bonds.rs` ile beş ve on oldu.

## Doğrulama

- **Her dilimde:** `make guard` yeşil, dokunulan crate'in hedefli sınaması (`scripts/dev/svc.sh heavy cargo test -p
  <crate> <süzgeç>`). Masaüstünde `RUST_MIN_STACK=67108864` ve tek süzgeç kullanılır.
- **Taşıma dilimleri:** saklanan çıktılar bit bit aynı; değilse fark `ulp_diff.py` ile okunur ve ADR'ye yazılır.
- **Başarım:** `--release` `#[ignore]` zamanlama sınamaları önce ve sonra koşulur; donanım, derleme ve commit yazılır.
- **Sayılar her aşamanın sonunda yeniden ölçülür:**
  - yerel yardımcı 129 → 0 ya da gerekçeli kalan;
  - çözücü kopyası 21 → 0;
  - `Vec<Vec<f64>>` çözücü matrisi 5 → 0;
  - elle kök 103 + 5 → okunan;
  - `carry_elevations` 86 → 0;
  - `zs` yalnız eski girdiyi okuyan yerde.

## Bekleyen notlar (dokunuldukça)

Aşama B'nin dilimlerinde görülüp plana yazılmayan açıklar (7 Aralık 2026). Sahip önce hepsini madde olarak seçti,
sonra değerlendirmeyle kararını değiştirdi: “Bence bunlar şimdilik kalsın yapmayalım not alalım işimiz değdikçe
yapalım”. Bunlar madde değil nottur: sırası ve aşaması yoktur; **Tetik**'teki işe dokunulunca o işin içinde yapılır
(bir not bir commit, main'de, ardından push). Yapılmayacaklar bölümün sonunda gerekçesiyle durur
([ADR 9407](../docs/adr/9407-xyz-geometry.md) karar 37). Metin, sınama ve temizlik notları plan/bakim.md'nin aynı adlı
bölümündedir (BK-91 … BK-104). Satır numaraları `65dd30630`'ındır.

Sahibin ikinci kararı (7 Aralık 2026, “Beklemez”ler bitince): kalan notların hepsi sırayla yapılır. Sıra: önce
kusurlar (GM-37, GM-46, GM-50, BK-94, BK-93, GM-38), sonra kural ihlalleri (BK-95, BK-96), sonra öbürleri. Bir not
bir commit, main'de, ardından push. “Sahibe sorulur” denen iki soru aynı gün yanıtlandı (GM-42, GM-49).

Bir not yapılırken kararı ADR 9407'ye yazılır: modül (Harita, Yol, Mimari, CBS) × var/yok ve kanal (MCP, Python,
eklenti, yapay zekâ ajanı) × var/yok tablosuyla (CLAUDE.md “Modül ve otomasyon denetimi”). Komut ya da girdisi
değişirse §9.2'nin bütünlüğü gelir (`yeni-komut` becerisi). Araç seçeneği değişirse `kentos-cad`'in iz sınaması
(`every_trace_passes_in_every_variant`) da koşulur; GM-25'te kaçmıştı. “Sahibe sorulur” denen alt soru yanıtlanmadan o
kısım yapılmaz.

Öncelik: **dokunulunca** (kusur ya da açık yarar) ya da **düşük** (yalnız ihtiyaç doğarsa).

### Veri ve dışa aktarım

- [x] **GM-37 — M de Z gibi** (dokunulunca; sessiz bozulma).
  - Bugün: veri katmanının kaydı M'yi sütuna uydurur: eksik M 0 olur, fazlası düşer
    (`crates/native/application/src/gis/data_write.rs:952` `with_dims`). ADR 0584 §2 ise “Z'nin üç kuralı M için de
    geçer” der. Yayın kirişleri (`data_write.rs:1012` `arc_chords`) bir ucu Z'li ya da M'li, öbürü değilse ara
    noktalara o ucun değerini verir (`p.or(q)`, satır 1037). Dışa aktarımın M'si öntanımla kaynağın sütunundan gelir
    (`gis/layer_export.rs:474`): çizim katmanının sütunu olmadığından ölçülü nesnelerin (kalibre rota) M'si düşer.
  - Karar: kayıt M'yi uydurmaz ve düşürmez; sütuna uymayan nesne nedeniyle reddedilir (`geometry_mismatch`; karar
    28'in Z kuralı; `gis/geopackage/writing.rs:1387` `z_problem`'in M iletileri). Kiriş karışık uçta ara noktaya
    değer vermez, köşe eksik kalır. Ölçülü çizim katmanının dışa aktarımı M tutan biçimde ölçüleri öntanımla yazar.
  - Tetik: veri katmanının yazımı (`data_write.rs`), doğrusal referanslama (ADR 0224) ya da Katmanı dışa aktar.
  - Kabul: düzeltmeden önce kırmızı ortak durumlar: eksik ve fazla M'nin reddi, kirişte karışık uç, kalibre rotanın
    dışa aktarımında M.
  - Yapıldı (7 Aralık 2026): kayıt uymayan M'yi `data_save_failed` ile reddeder; kiriş karışık uçta değer vermez;
    `m` verilmeyen GeoPackage ve PostGIS dışa aktarımı, çizim katmanının her nesnesi ölçülüyse M'yi yazar. Ortak
    durumlar `cad.layers.session` 50, `cad.layers.export` 61; birim sınaması kirişin. Ayrıntı ADR 9407 karar 38.
- [x] **GM-38 — Var olan tabloya ekleme tablonun sütununa uyar** (dokunulunca; önce doğrulanır).
  - Bugün (doğrulanmadı): dışa aktarımın var olan tabloya eklemesi satırları katmanınkine göre kurar; `Table::open`
    (`gis/layer_export_sinks.rs:162`) yalnız alanları tablonun sütunlarına göre süzer. Z GM-32'de düzeldi. M, geometri
    türü (çizgi nokta tablosuna), sistem (tablonun SRID'i projeninkinden başka) ve sütun adı (`geom` varsayılır)
    tablonunkine bakılmadan yazılır.
  - Karar: ekleme M'yi (GM-37'nin kuralıyla), türü, SRID'i ve sütun adını tablodan alır; uymayan nesne nedeniyle
    reddedilir. Tablonun sistemi başkaysa satırlar o sisteme taşınır; Z, başka sisteme dışa aktarımdaki gibi olduğu
    gibi yazılır (karar 37).
  - Tetik: `layer_export_sinks.rs`, GeoPackage ya da PostGIS yazıcısı. Karar ADR 9106'ya da yazılır.
  - Kabul: önce her açığın kırmızı durumu (doğrulama), sonra GeoPackage ve PostGIS'te ortak durumlar.
  - Yapıldı (7 Aralık 2026). Doğrulamada tür, M ve sistem açığı gerçek çıktı. Sütun adını iki sürücü zaten tablodan
    alıyordu; yalnız eklenen katman `geom` okuyordu. Ekleme artık sütunun türünü, M'sini, sistemini ve adını alır. Çok
    parçalı geometri tek parçalı sütuna yazılmaz. Ayrıntı ADR 9407 karar 41.
- [x] **GM-39 — GeoPackage sürücüsü Z bayrağını denetler** (düşük; savunma).
  - Bugün: `kentos-data-gpkg`'nin yazımı (`crates/native/data-gpkg/src/write.rs`) satırı sütunun Z bayrağına
    (`gpkg_geometry_columns.z`: 0 yasak, 1 zorunlu, 2 isteğe bağlı) bakmadan yazar. Uygulama yazmadan önce denetler
    (`z_problem`); sürücünün kendisi denetlemez. PostGIS sürücüsü sütuna zorlar
    (`crates/native/data-postgis/src/write.rs:49`, `ST_Force3DZ`, `ST_Force2D`); bu not onu değiştirmez.
  - Karar: sürücü uymayan satırı nedeniyle reddeder.
  - Tetik: GeoPackage sürücüsü.
  - Kabul: sürücünün sınaması üç bayrakta Z'li ve Z'siz satırla.
  - Yapıldı (7 Aralık 2026). Sürücü uymayan Z'yi ve M'yi nedeniyle reddeder, eklemede ve değiştirmede; yalnız bazı
    köşeleri değerli geometri her bayrakta reddedilir. Ayrıntı ADR 9407 karar 42.
- [x] **GM-55 — Sunucunun ve PostGIS kataloğunun okuması** (düşük).
  - Bugün: sunucunun nesne satırı okuması (`crates/server/application/src/projects.rs:907` `FEATURE_COLUMNS`) her
    satırın geometrisini okur; tanımı kaynak olan satırda (`source_kind = 'cad'`) okunan baytlar kullanılmaz. Tipsiz
    `geometry` sütununda eski tür CHECK kısıtının “2 boyut”u isteğe bağlı Z sayılır
    (`crates/native/data-postgis/src/catalog.rs:220`: yalnız 3 ve 4 zorunludur; `geometry_columns` kısıtsız sütuna da
    2 der). Z'li satırı PostGIS kısıtla reddeder: sessiz değildir, ama ileti genel kalır.
  - Karar: `case when source_kind = 'geom' then st_asbinary(geom) end` önce ölçülür, kazanç varsa yapılır (CLAUDE.md
    §6). 2B kısıt `pg_constraint`'ten okunur, Z yasak sayılır.
  - Tetik: sunucunun proje okuması; PostGIS kataloğu.
  - Kabul: büyük projede önce ve sonra ölçüm; kısıtlı tipsiz sütunda gerçek PostGIS sınaması (`sunucu-db-sinamasi`).
  - Yapıldı (7 Aralık 2026). 200 000 satırda okuma %24 kısaldı; geometri yalnız kaynak olduğu satırda okunur.
    Sürücü `st_ndims` kısıtını `pg_constraint`'ten okur. Ayrıntı ADR 9407 karar 43.
- [x] **GM-52 — Soru sırası ve önizlemenin zinciri** (düşük).
  - Bugün: dışa aktarım Z sorusunu hedefin var olduğu iletisinden önce sorar: kullanıcı önce Z'leri yanıtlar, sonra
    “dosya var”ı alır (`gis/layer_export_z.rs:158` `written_z`, `gis/layer_export_sinks.rs:86` `sink_for`'dan önce
    koşar; varlık `:100` ve `:174`). Katmanın koordinat dönüşümünde Z geoitle çevrilince önizlemenin zincir kararı
    (durum ve nedenler) yatay yolunkidir; geoit ızgarası anılmaz (`cad.crs.transform`'unki anar).
  - Karar: “dosya var” önce, Z sorusu sonra gelir; önizlemenin zinciri geoit ızgarasını anar.
  - Tetik: dışa aktarımın sırası; katman dönüşümünün önizlemesi.
  - Kabul: var olan hedefte ilk iletinin ortak durumu; önizlemenin durumu.
  - Yapıldı (7 Aralık 2026). Hedef varsa ret Z sorusundan önce gelir; Z'ler geoitle çevrilince önizlemenin durumu ve
    nedenleri o yolun olur, ızgaraları `grids`'te anılır ve pencere ızgarayı söyler. Ayrıntı ADR 9407 karar 44.
- [x] **GM-51 — DXF alımının planı, doğrulaması ve yetenekleri** (düşük).
  - Bugün: `file.import.dxf`'in planı ve doğrulaması açık dönüşümü koşmaz; Z sorusu ve çevrilemeyen nesnenin raporu
    yalnız çalıştırmada gelir (`crates/native/application/src/core/file_import.rs`). CBS ve GeoPackage alımlarında plan
    da sorar (`file_import_gis.rs`). Yeteneklerinde (`crates/shared/commands/src/capabilities/files.rs:59`)
    `crs_mismatch` ve `unit_ignored` anılmaz; onları veren ortak durum olmadığından sınama yakalamaz.
  - Karar: plan ve doğrulama dönüşümü ve Z sorusunu koşar; yetenekler iki kodu anar, onları veren ortak durum eklenir.
  - Tetik: DXF alımı.
  - Kabul: ortak durumlar: planda soru, `crs_mismatch`, `unit_ignored`.
  - Yapıldı (7 Aralık 2026). Plan ve doğrulama çalıştırmanın hazırlığını (kayıp reddi, paftalar, çevirme, Z sorusu)
    koşar; `crs_mismatch` DXF ve DWG yeteneklerinde ve ortak durumlarda. `unit_ignored` ADR 0621'den beri bu
    komutlarda doğmaz: yeteneğe girmez, ADR 0257 notlandı. Ayrıntı ADR 9407 karar 45.

### Çizim ve düzenleme araçları (Harita, Yol)

- [x] **GM-42 — Yazılan nokta Y,X,Z** (dokunulunca; Harita'da gerçek yarar).
  - Bugün: koordinat girişi (`crates/shared/geometry-core/src/tools/point_text.rs`) iki sayı okur; yazılan köşe
    çalışma kotunu alır. Taşı'nın `dY,dX,dZ`'si üç sayı okur (GM-33).
  - Karar: üçüncü sayı Z'dir: Harita'da `Y,X,Z`, Yol'da `X,Y,Z` (karar 36'nın sırası, `axes_text`). Noktalı ondalık
    ve `Y,X` girişi korunur (CLAUDE.md §5).
  - Sahibin yanıtı (7 Aralık 2026): Mimari'de üçüncü sayı nedeniyle reddedilir (Z kat kotundan gelir). CBS'de veri
    katmanının sütunu Z'liyse alınır, Z'sizse nedeniyle reddedilir.
  - Tetik: koordinat girişi ya da çizim araçları.
  - Kabul: `point_text`'in sınamaları (iki ve üç sayı, iki sıra, boşluk, işaret), ortak izler (`kentos-cad`), gerçek
    pencere.
  - Yapıldı (7 Aralık 2026). Çizgi, Çoklu çizgi ve Kapalı alan'da mutlak girişin üçüncü sayısı Z'dir; Z'yi
    almayan yerde (göreli giriş, Z ile çiz kapalı, Z'siz sütun, Mimari) nokta verilmez, neden söylenir. Ayrıntı ADR
    9407 karar 46.
- [x] **GM-40 — Nokta aracında kenetin Z'si; şekil araçlarında Z ile çiz.**
  - Bugün: “Z ile çiz” (`ToolOption::DrawZ`, `crates/native/interaction/src/core/draw_z.rs`) yalnız Çizgi, Çoklu çizgi
    ve Kapalı alan'dadır (karar 35). Nokta aracı kenetin Z'sini almaz. Dikdörtgen, Düzgün çokgen, Daire ve Yay
    seçeneği sunmaz, Z'siz çizer.
  - Karar: Nokta aracı Z ile çiz açıkken kenetin Z'sini, boş yerde çalışma kotunu alır (dokunulunca: Z'li çizginin
    üstüne konan nokta). Dikdörtgen, Düzgün çokgen, Daire ve Yay Z ile çiz'i sunar; düzlemdeki türler düzlemin Z'sini
    alır (düşük). Mimari ve CBS'de seçenek yoktur (`Offers`, `left_out`; `tool_offers_in`,
    `apps/desktop/src/shell/module_surfaces.rs`).
  - Tetik: Nokta aracı; şekil araçları.
  - Kabul: ortak izler üç varyantta (`kentos-cad`), modül matrisi, resim (`draw_z_scenes`, `KENTOS_DIAG_TEXT=canvas`),
    gerçek pencere.
  - Yapıldı (8 Aralık 2026). Dört şekil seçeneği ilk noktadan önce sunar; şekil ilk kenetin ya da çalışma kotunun
    düzlemindedir, dört komut `z` alır. Nokta seçime uyar: kenetin Z'si, yoksa Kot, yoksa çalışma kotu; yazılan
    `Y,X,Z`'yi alır. Ayrıntı ADR 9407 karar 47.
- [x] **GM-44 — İzle, Akış, Sürdür ve Biçim değiştir'de Z.**
  - Bugün: İzle ve Akış'ın kurduğu köşeler izlenen nesnenin Z'sini değil çalışma kotunu alır; kenet yalnız tıkın
    yerindedir. Sürdür ve Biçim değiştir'in taslağındaki yeni noktalar Z ile çiz'i almaz (karar 10 “çizimin Z'si
    GM-25'te gelir” der; GM-25 yalnız yeni nesnenin boyutunu yazdı).
  - Karar: İzle ve Akış'ın köşeleri izlenen kenarın oradaki Z'sini alır (izleme çekirdeğinin işi). Sürdür ve Biçim
    değiştir'in yeni köşeleri Z ile çiz'e uyar: kenetin Z'si ya da çalışma kotu.
  - Tetik: izleme ya da bu iki araç (`crates/native/interaction`).
  - Kabul: el hesabıyla Z'li kenar boyunca izlenen köşeler; Z'li yolu Sürdür'le uzatma; ortak izler.
  - Yapıldı (8 Aralık 2026). İzleme grafiği Z'leri tutar; Z ile çiz açıkken izlenen köşe, çizgiye oturtulan tık ve
    Akış'ın çizgi üstündeki köşesi çizginin oradaki Z'sini alır. Sürdür ve Biçim değiştir'de Z'li nesnede seçim karar
    verir: açıkken yeni köşe kenetin, yazılan Z'nin ya da çalışma kotunun Z'sini alır, kapalıyken eskisi gibi sorulur;
    Z'siz nesne Z'siz kalır. `cad.shapes.edit`'in noktaları `z` alır. Ayrıntı ADR 9407 karar 48.
- [x] **GM-41 — Z ile çiz'in seçimi ayar olur; imleç etiketi** (düşük).
  - Bugün: seçim araçlar arasında hatırlanır, program kapanınca unutulur
    (`crates/native/interaction/src/core/tool_memory.rs`). 1100×650 pencerede 16 px yazıyla çizim alanı ~160 px
    kalınca üç satırlı imleç etiketi (uzunluk, semt, Z) imlecin üstüne geçer ve kenetin adının (“Nokta · nokta”)
    üstüne biner. Etiketi yerleştiren kod (`apps/desktop/src/shell/preview.rs:68` `layer`, `:174` `measurement`)
    yalnız alanın kenarına bakar, kenet adını (`apps/desktop/src/cad/marks.rs:58` `snap_name`) bilmez.
  - Karar: seçim bir `drafting.*` ayarı olur (ayar şeması; Harita ve Yol var, Mimari ve CBS yok). Etiket kenet adının
    üstüne binmez.
  - Tetik: çizim yardımlarının ayarları; imleç etiketi.
  - Kabul: ayarın sınaması (yeniden açılışta kalır); küçük pencerede resim.
  - “İlk kenetin Z'si” yapılmayacaklardadır.
  - Yapıldı (8 Aralık 2026). Seçim `drafting.drawZ` kullanıcı ayarıdır: araçtaki Z seçeneği onu çevirir, program
    yeniden açılınca kalır; satırı Uygulama ayarları › Kenetleme › Kot'tadır (Harita, Yol). Üste geçen imleç etiketi
    kenet adının üstünde durur, sığmazsa imlecin soluna geçer. Ayrıntı ADR 9407 karar 49.
- [x] **GM-45 — Z'li alanda katman kaçınma ve komşu bağlama** (düşük).
  - Bugün: Z'li alanda bu kurallar (`crates/shared/geometry-core/src/ops/adjoin.rs:115` `avoid`) reddedilir; Z
    kuralları yok.
  - Karar: kurallar çalışır. Komşunun kenarına düşen köşe (bağlamanın ve kaçınmanın kurduğu) o kenarın oradaki Z'sini
    alır.
  - Tetik: alan kuralları.
  - Kabul: el hesabıyla Z'li komşu kenarına bağlanan köşe; ortak durumlar.
  - Yapıldı (8 Aralık 2026). Kesimin köşesi komşunun kenarının Z'sini, komşu Z'sizse alanın kenarınınkini alır; içte
    kalan Z'siz komşu köşesi reddedilir (Z uydurulmaz). Topoloji'de komşu alanın köşesini kendi kenarının Z'siyle,
    alan komşunun köşesini o köşenin Z'siyle alır. Ortak durumlar el hesabıyla. Ayrıntı ADR 9407 karar 50.

### Çekirdek ve işlem araçları

- [x] **GM-46 — Geçerliliği denetle ve Onar düşey kenarda** (dokunulunca; Z yitiriyor).
  - Bugün: Geçerliliği denetle düşey kenarı (aynı yerde iki kotta iki köşe; Birleştir'in kararıyla meşru) “Yinelenen
    köşe” sayar; Onar birini atar, bir Z'yi yitirir (`crates/native/processing/src/builtin/geometry/validity.rs`).
  - Karar: aynı yerde Z'leri farklı iki köşe yinelenen değildir; Z'leri aynıysa yinelenendir. Onar Z yitirmez.
  - Tetik: geçerlilik ya da Onar.
  - Kabul: düzeltmeden önce kırmızı işlem durumu (`fixtures/processing/v1`).
  - Yapıldı (7 Aralık 2026): yinelenen köşe Z'ye de bakar; Onar yolun düşey kenarını tutar, yeniden kurulan alana
    düşey kenarı halkanın yönüne göre geri koyar. Çekirdeğin durumları ve `validity-z`, `repair-z` işlem durumları;
    düzeltmeden önce kırmızıydılar. Ayrıntı ADR 9407 karar 39.
- [x] **GM-49 — Z taşımayan işlem araçları** (dokunulunca; kayıp söyleniyor ama kayıptır).
  - Bugün: üçgenleme, dönüştürme, üretme ve genelleştirme Z'yi sonuca taşımaz; uyarıları bunu söyler (“… nesnenin
    kotları sonuca taşınmadı”: `crates/native/processing/src/builtin/generate/triangulation.rs:140`,
    `generate/mod.rs:183`, `convert/points.rs:117`, `geometry/mod.rs:142`).
  - Karar: Z'yi taşırlar.
  - Sahibin yanıtı (7 Aralık 2026): sadeleştirmenin toleransı düzlemde ölçülür; kalan köşe Z'sini tutar. Aynı girdinin
    Z'li ve Z'siz hâli aynı köşeleri bırakır.
  - Tetik: o araçlardan birine dokunulunca, yalnız onunki.
  - Kabul: Z'li girdiyle işlem durumları; uyarı kalkar.
  - Yapıldı (8 Aralık 2026): sonucun köşesi girdinin oradaki Z'sini alır (köşesi, düz kenarı, yoksa girdilerin tek
    kotu); bir köşesi bulamayan sonuç Z'siz yazılır, söylenir. Voronoi, zarflar, kutup, nesneden nokta, Bina
    sadeleştir, Alanları kümele ve Küçükleri komşuya kat; çekirdeğin `ops::z_places`'i, başvurusu
    `scripts/fixtures/z_places.py`. Ayrıntı ADR 9407 karar 51.
- [x] **GM-50 — Olayları rotada göster Z'li; sıfır uzunluklu parça** (dokunulunca; NaN).
  - Bugün: olayın noktası ve çizgisi Z'siz yazılır (`crates/native/processing/src/builtin/lrs/events.rs:223`
    `z: None`; çizgi `polyline_of`; masaüstünün bağlı olayları `crates/native/application/src/gis/lrs_events.rs:116`,
    `:124`, `:238`). Tek alan ve İki alan'da düzlemde uzunluğu sıfır parça (düşey kenar) NaN ölçü verir (`value / 0`,
    `w / total`). Rotanın adımında düzlemde uzunluğu sıfır kenar NaN teğet verir
    (`crates/shared/geometry-core/src/ops/lrs/mod.rs:123` `Step::tangent`): rota düşey kenarla başlarsa `locate` NaN
    uzaklıkla döner.
  - Karar: Z'li rotada olay rotanın oradaki Z'siyle yazılır; sıfır uzunluklu parça NaN vermez (kuralı ADR'de).
  - Tetik: doğrusal referanslama (ADR 0224).
  - Kabul: düzeltmeden önce kırmızı durumlar (düşey kenarla başlayan rota, sıfır uzunluklu parça); Z'li rota
    durumları.
  - Yapıldı (7 Aralık 2026): nokta ve çizgi olayı rotanın Z'sini alır, taşınan olay da; düşey kenar sonraki (ya da
    önceki) kenarın yönündedir; düzlemde uzunluğu olmayan parça her yöntemde nedeniyle alınmaz (`noLength`). Çekirdeğin
    ve aracın durumları düzeltmeden önce kırmızıydı. Ayrıntı ADR 9407 karar 40.
- [x] **GM-47 — Bloğun kırpılması, bağlı GeoPackage katmanının taşınması, deliğin iletisi** (düşük).
  - Bugün: bloğun kırpma sınırı düzlemde kurulur (`crates/shared/geometry-core/src/block_clip.rs:19` `placed_ring`,
    `:73` `clipped`). Bağlı GeoPackage katmanının (`fresh`) satırları projenin sistemine taşınırken Z'leri olduğu gibi
    kalır (`crates/native/application/src/core/file_import_gpkg.rs:190` `moved`, `plane`; çağrı `:610`). Deliğin
    karışık nokta listesi (bazı köşede `z` var, bazısında yok) okuyucuda
    (`crates/shared/contracts/src/core/entity/coord.rs:113` `Points`) genel “girdi okunamadı” iletisiyle reddedilir;
    dış halkanınki komutun kendi iletisiyle ve yoluyla (`pts[1].z`).
  - Karar: kırpma sınırı Z'li kurulur; bağlı katmanın taşıması Z'yi karar 32'nin kuralıyla taşır; delik kendi
    iletisiyle ve yoluyla reddedilir.
  - Tetik: blok kırpma; bağlı GeoPackage katmanı; komutların nokta okuyucusu.
  - Kabul: her biri için ortak durum.
  - Yapıldı (8 Aralık 2026): çizilen kırpma çerçevesi bloğun düzleminde (kesimin köşesi parçanın Z'sini alır);
    bağlı katman karar 32'nin kuralı Z'leri olduğu gibi geçirdiğinde bağlanır, çevirecekse ya da kotlar bilinmiyorsa
    nedeniyle reddedilir (iki yönlü canlı taşıma Z çevirmez); `cad.polygon.create` deliği noktaların verdiği gibi okur,
    Z'siz köşe `holes[h].pts[i].z`'de kendi iletisiyle reddedilir. Ayrıntı ADR 9407 karar 52.

### Temizlik

- [x] **GM-53 — Yinelenen yardımcılar** (dokunulunca; dokunulan yardımcı tek yere).
  - Noktanın parçaya uzaklığı on iki yerde yazılı: `crates/shared/geometry-core/src/geometry.rs:187`,
    `ops/derive.rs:177`, `tessellate.rs:181`, `geom/spline.rs:37`;
    `crates/native/application/src/map/zoning_signs.rs:132`, `arch/arch_elements.rs:592`, `arch/roof_audit.rs:345`
    (3B); `crates/native/domain/src/escape.rs:276`;
    `crates/shared/sheet/src/hit.rs:133`; `crates/shared/svg-core/src/fit.rs:22`, `trace.rs:297`;
    `crates/ui/src/spatial/query.rs:235` (f32, ekran hesabı; ayrı kalabilir).
  - `has_elevation`'ın üç kopyası: `crates/native/processing/src/builtin/geometry/mod.rs:93`,
    `crates/shared/formats/src/import.rs:132`, `crates/shared/kcad/src/encode/schema.rs:932`.
    `kentos_formats::reproject::has_z` (`crates/shared/formats/src/reproject.rs:119`) nesneyi kopyalayıp yürür.
  - Eğrinin iki örneklemesi: `tessellate::catmull_rom` (eşit bölme) ve `geom/curve_outline.rs` `spline_outline_tol`
    (Bézier yarılama). Sunucunun izdüşümü Z'siz eğride birincisini, Z'li eğride ikincisinin Z'lisini kullanır: aynı
    eğri Z'si olunca başka noktalarla yazılır.
  - Karar: tek yere (ADR 9406 §4: yerel yardımcı eklenmez); eğri tek örneklemeyle.
  - Kabul: refactor davranışı değiştirmez; saklı çıktılar bit bit aynıdır, değilse fark `ulp_diff.py` ile okunur ve
    ADR'ye yazılır. Örneklemenin birleşmesi çıktıyı değiştirirse ayrı doğruluk commit'idir. `make guard`'ın sayımı
    düşer.
  - Yapıldı (8 Aralık 2026): parçaya uzaklık çekirdeğin `geometry::dist_to_segment`'i (on kopyadan sıfıra;
    `geometry_counts.py`'nin `segments` sayacı, taban 0; çatı denetiminin uzay işlevi `segments_apart`). Saklı
    çıktılar değişmedi. Z'si olup olmadığı `Entity::has_z`; `.kcad`'in `schema4_zs`'i ve taşımanın
    `reproject::has_z`'si başka soru sorduğu için kaldı. Sunucunun izdüşümü her eğriyi `spline_outline_z` ile örnekler
    (ayrı doğruluk commit'i). Ekran, önizleme ve dışa aktarımın eşit bölmesi başka iştir. Ayrıntı ADR 9407 karar 53.
- [x] **GM-54 — İletilerin sözleri** (dokunulunca; ucuz).
  - `z_problem` (`gis/geopackage/writing.rs:1393`, `:1396`, `:1413`) nokta ve yazı için de “her köşede” der.
  - Bir rapor geometri türünü Z'siz adla (POINT), dışa aktarımın raporu Z'yle (POINT Z; `gis/layer_export.rs:912`)
    söyler. Z'siz adı yazan yer GM-30'un taşıma raporudur; satırı not yapılırken bulunur.
  - Karar: noktada ve yazıda “köşe” denmez; tür her raporda Z'yle anılır.
  - Ölçünün 8 / 8.000 farkı resimlerin yazı yoluyla ilgilidir: plan/bakim.md BK-104.
  - Yapıldı (8 Aralık 2026): `z_problem` ve `m_problem` noktada “noktaya”, çok parçalıda “her noktada” der; M'siz nokta
    için “M almayan bir tabloya yazın”. Z'siz adı yazan rapor `cad.layers.migrate`'inkiydi: dışa aktarımla aynı
    `geometry_named`'ı kullanır (`POINT Z`), yalnız yazılardan oluşan katmanda da. Ayrıntı ADR 9407 karar 54.

### Yapılmayacaklar (sahibin kararı, 7 Aralık 2026; ADR 9407 karar 37)

- **GM-35 — Başka sisteme dışa aktarımda Z sorusu.** Shapefile, GeoPackage, PostGIS ve CSV'nin projeninkinden başka
  `srid`'e yazışında Z olduğu gibi yazılır. Gerekçe: olağan projede (TUREF TM, ortometrik kot) düşey sistem değişmez,
  soru hiç çıkmaz; bu biçimler düşey sistem de taşımaz.
- **GM-36 — KML için EGM96 ızgarası.** KML'de Çevrilsin reddedilir, ileti GeoJSON'u önerir (karar 33). Gerekçe: KML
  çoğunlukla yere yapışık gösterilir; araştırmanın, ızgara tanımanın ve sınamanın maliyeti kullanımına değmez.
- **GM-41'in ilk kenet kısmı.** Z ile çiz kapalıyken nesne ilk kenetin Z'siyle Z'li olmaz; boyut yalnız açık seçimle
  değişir (karar 35). Gerekçe: boyut fark edilmeyen bir kenetle değişirdi.
- **GM-43 — Taşı ve Kopyala'da dZ'nin öbür yolları.** İki tıklamada kenetlerin Z farkı, kutupsal yazılış, Dizi ve
  tutamaçla taşıma dZ almaz; yükseliş `dY,dX,dZ` yazılışıyla ve komutun `dz`'siyle verilir (karar 34). Gerekçe: iki tık,
  düzlemde çalışırken Z'li noktaya kenetlenince istemeden kot değiştirirdi; öbürleri nadirdir.
- **GM-48 — İşlem araçlarında karışık Z için `work`/`drop`.** Kırp, bindirmeler ve Birleştir karışan sonucu Z'siz yazıp
  söylemeye devam eder (karar 29). Gerekçe: nadirdir. `work` ADR 9407 §4'ün kabul edilmiş, açık seçimle verilen
  yoludur ve CAD komutlarında vardır. Sahibe soruda gerekçe “Z uydurmaktır” diye yazılmıştı; bu eksik bir gerekçeydi.
  İhtiyaç doğarsa CAD komutlarındaki yolla eklenir.

## Ek A — Ölçüm betiği

Depo kökünde `python3 <betik>` ile koşar. GM-07'de `scripts/dev/geometry_counts.py`'ye taşınır.

```python
#!/usr/bin/env python3
"""plan/geometri.md'nin sayımları. Sınama kodu dışında: tests/, *_tests.rs, *_scenes.rs, dosya içi #[cfg(test)] modülü."""
import collections
import re
import subprocess

FILES = subprocess.run(["git", "ls-files", "*.rs"], capture_output=True, text=True, check=True).stdout.split()
TEST_MOD = re.compile(r"#\[cfg\(test\)\]\s*\n\s*mod\s+\w+\s*\{")


def production(f):
    if "/tests/" in f or f.endswith(("_tests.rs", "_scenes.rs", "tests.rs")):
        return None
    t = open(f, encoding="utf-8", errors="ignore").read()
    m = TEST_MOD.search(t)
    return t[: m.start()] if m else t


def crate(f):
    p = f.split("/")
    return "/".join(p[:3]) if p[0] == "crates" else "/".join(p[:2])


TEXT = {f: t for f in FILES if (t := production(f)) is not None}

# 1. Yerel vektör yardımcıları (BK-51'in vec2.rs'i dışında).
FN = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn\s+([a-z_0-9]+)\s*(?:<[^>]*>)?\s*\(([^)]*)\)", re.M)
NAMES = set("sub add dot cross len length norm unit normalize normalized lerp scale dist dist2 dist_sq perp mid midpoint "
            "neg left turn rotate length_sq sq sq_len hypot3 dist3 cross3 dot3 sub3 add3 unit3".split())
# `\b` yalnız adların önünde: `[` ve `(` sözcük harfi değildir, önlerinde sınır aranmaz.
VEC = re.compile(r"\b(?:Vec2|CoreVec2|Pt|P|V|V3|P3|Point)\b|\[f(?:64|32);\s*[23]\]|\(f64,\s*f64(?:,\s*f64)?\)")
SPACE = re.compile(r"\[f(64|32);\s*3\]|\bV3\b|\bP3\b|\(f64,\s*f64,\s*f64\)")
helpers, files, space = collections.Counter(), set(), 0
for f, t in TEXT.items():
    if f == "crates/shared/geometry-core/src/vec2.rs":
        continue
    for m in FN.finditer(t):
        name, args = m.group(1), m.group(2)
        if name in NAMES and VEC.search(args) and "self" not in args:
            helpers[crate(f)] += 1
            files.add(f)
            space += bool(SPACE.search(args) or name.endswith("3"))
print(f"yerel vektör yardımcısı: {sum(helpers.values())} ({len(files)} dosya; {space} uzay)")
for k, n in helpers.most_common(5):
    print(f"  {n:4d} {k}")

# 2. hypot yerine elle yazılmış kök (crates/shared, native, server, render; geographiclib dışında).
TERM = r"[\w\.\[\]\(\)]+?\s*\*\s*[\w\.\[\]\(\)]+?"
ROOTS = {
    "iki terim": re.compile(r"\(\s*" + TERM + r"\s*\+\s*" + TERM + r"\s*\)\s*\.sqrt\(\)"),
    "üç terim": re.compile(r"\(\s*" + TERM + r"\s*\+\s*" + TERM + r"\s*\+\s*" + TERM + r"\s*\)\s*\.sqrt\(\)"),
    "dot(v, v)": re.compile(r"dot\(\s*(\w+)\s*,\s*\1\s*\)\s*\.sqrt\(\)"),
}
scope = [f for f in TEXT if f.split("/")[:2] in (["crates", d] for d in ("shared", "native", "server", "render"))
         and "geographiclib" not in f]
print("elle yazılmış kök:", {k: sum(len(p.findall(TEXT[f])) for f in scope) for k, p in ROOTS.items()})

# 3. Satır satır ayrılan yoğun matris (çözücü olmayanlar da sayılır; GM-05 çözücüleri okur).
NESTED = re.compile(r"Vec<Vec<f64>>")
print("Vec<Vec<f64>>:", sum(len(NESTED.findall(TEXT[f])) for f in scope))

# 4. Düzlem türü ve kot alanları.
uses = {k: re.compile(p) for k, p in {
    "Vec2": r"\bVec2\b", "zs": r"\bzs\b", "za/zb": r"\bz[ab]\b",
    "carry_elevations/Elevated": r"\bcarry_elevations\b|\bElevated\b", "Vec<Option<f64>>": r"Vec<Option<f64>>"}.items()}
PUB = re.compile(r"^\s*pub(?:\([^)]*\))?\s+fn\s+\w+[^{;]*\bVec2\b", re.M)
for k, p in uses.items():
    n = {f: len(p.findall(t)) for f, t in TEXT.items()}
    print(f"{k}: {sum(n.values())} kullanım, {sum(1 for v in n.values() if v)} dosya")
core = [f for f in TEXT if f.startswith("crates/shared/geometry-core/")]
print("geometry-core'da imzasında Vec2 olan açık işlev:", sum(len(PUB.findall(TEXT[f])) for f in core))
```

`97e5ae393`'deki çıktısı:

```text
yerel vektör yardımcısı: 129 (86 dosya; 22 uzay)
    57 crates/shared/geometry-core
    11 crates/native/domain
    10 crates/native/application
    10 crates/shared/road
    10 crates/shared/svg-core
elle yazılmış kök: {'iki terim': 83, 'üç terim': 20, 'dot(v, v)': 5}
Vec<Vec<f64>>: 34
Vec2: 12674 kullanım, 1234 dosya
zs: 1365 kullanım, 205 dosya
za/zb: 723 kullanım, 119 dosya
carry_elevations/Elevated: 86 kullanım, 12 dosya
Vec<Option<f64>>: 211 kullanım, 117 dosya
geometry-core'da imzasında Vec2 olan açık işlev: 826
```

## Ek B — Hücre ızgaraları (GM-08)

| Crate | Yer |
|---|---|
| `geometry-core` | `ops/vertex_points.rs:49`, `ops/edgematch.rs:304`, `ops/point_editor.rs:263`, `ops/network/build.rs:239` (kendi karıştırıcısı), `store/placing.rs:361`, `ops/sampling/scatter.rs:50`, `ops/overkill.rs:233`, `store/label_audit.rs:103`, `ops/topology/join.rs:23` |
| `road` | `alignment/offset.rs:102`, `cloud_ground.rs:72` ve `:130`, `surface/quality.rs:39` |
| `style-core` | `style/groups.rs:77` (kendi karıştırıcısı) |
| `model-view` | `caps.rs:294` |
| `ncz` | `emit.rs:1548` |
| `native/application` | `map/parcels_report.rs:60`, `arch/box_grid.rs:21` |

Sayılmayanlar: `road/src/drainage.rs:658` (hücrelerin akış çizgesi, komşu araması değil) ve
`processing/src/builtin/pointcloud/tile.rs:145` (çıktı karoları).
