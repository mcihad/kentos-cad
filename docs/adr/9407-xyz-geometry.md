# ADR 9407: Geometri motorunda XYZ: kot alanın kavramıdır, motorun değil

- **Durum:** kabul edildi (2026-12-02), uygulanıyor (3 Aralık 2026): `Coords` türü ve başarım tabanı (GM-20),
  çekirdeğin nesneleri `Coords` taşır (GM-21). İşlemler tuttukları ve yarattıkları köşelere Z verir (GM-22). Buna
  alan işlemleri (kesişimin Z'si konu nesnenin kenarından) ve iki nesne arasındaki köşe dahildir. Çekirdeğin Uzat,
  Uzat-kısalt, Ötele, tutamaç ve Esnet işlemleri de Z'yi kendi kuralıyla verir (GM-23, birinci kısım). Birleştir
  farklı Z'li uçları düşey kenarla tutar; uygulama çekirdeğin verdiği Z'yi yazar, `carry_elevations` yalnız Z'siz
  dönen işlemde kalır (GM-23, ikinci kısım). Köprü kalktı: yerlerden yol kuran dönüşüm yoktur, düzlemde kalan her
  yol bunu açıkça söyler (GM-23, üçüncü kısım). Köşe ortaklığı, Bitişik alan, Sürdür, Biçim değiştir, yaylı
  kenarda Kenarı kaydır ve NURBS'ün yönünü çevirme Z'yi kendi kuralıyla verir (GM-23, dördüncü kısım). Eşit
  olmayan ölçekli bloğun patlatılan nesneleri Z'lerini korur; Dönüştür, genelleştirme ve kenar eşleme Z'yi şeklin
  köşelerine yazar (GM-23, beşinci kısım). Orta tutamacın ve köşe ortaklığının yeni köşesi kenarın üstündeyse
  kenarın Z'sini alır, dışındaysa Z'siz kalır (karar 8, ADR 0160 §4'e göre düzeltildi). Sahne sorgusu
  çekirdeğin verdiği Z'yi nesneye yazar (GM-23, altıncı kısım). Çizginin parçası, rotalar ve Toplu alan Z'yi
  çekirdekten alır (GM-23, yedinci kısım). Parçaları birleştir'in kapalı yoldan gelen parçası Z'sini korur
  (GM-23, düzeltme). Düzenlemeden sonra Z yapıştırılmaz: Z'siz gelen geometri düzlemde yazılır, yalnız köşeleri
  taşıyan düzenleme köşenin Z'sini yerinde tutar; `carry_elevations` kalktı, ölçü (M) kendi kuralıyla taşınır (GM-23,
  karar 11). Büyük düzenleme GM-20'nin tabanından yüz kat hızlıdır, alım ve eşyükselti aynıdır (GM-23, süre).
  Z'li ve Z'siz köşe bir nesnede birleşirken komut sorar, çalışma kotu proje ayarıdır (GM-24, karar 12). Eski
  verinin eksik kotu çizim denetimiyle bulunur, Kot ver'in Yol boyunca doldur'uyla onarılır; Z'ye dayanan iş onu
  adıyla söyler (GM-28, kararlar 13–15). Yön
  sahibin kararıdır; ayrıntılar bu ADR'nin varsayılanlarıdır. Plan: [plan/geometri.md](../../plan/geometri.md) GM-20 … GM-34.
- **Değiştirdiği:** [ADR 0142](0142-vertex-elevation.md):
  - §1'in “kotsuz köşe `null`” kuralı;
  - §4'ün “çekirdeğin geometrisi kotsuz gelir, işleyici kotu sonradan verir” düzeni (`carry_elevations`);
  - “belge 2.5B kalır” sonucu.

  ADR 0142'nin §3'ü (değişim biçimleri, sıfır kuralı) ve §5'i (arayüz) sürer. Kotsuz köşe üreten okuma (sonlu
  olmayan Z, iki ve üç sayılı karışık GeoJSON dizisi) artık eksik kotlu nesne üretir (§6). Arayüzün “(bazı köşeler
  kotsuz)” satırı “eksik kot” olur.
- **Kural:** CLAUDE.md §5 (koordinat: x doğu, y kuzey; arayüzde Y, X), §7 (veri doğruluğu, sessiz kayıp yok), §14,
  §15 (tek otorite), §23, §25 (modül ve istemci ayrımı); `.kcad` şeması donuk ([ADR 9404](9404-kcad-schema-frozen.md)).
- **İlgili:** [ADR 9406](9406-linear-algebra-base.md) (ortak `Vec3`, `Affine3`, `hypot3`),
  [ADR 0625](0625-cad-block-xyz-placement.md) (DXF bloklarında XYZ yerleştirme),
  [ADR 0224](0224-linear-referencing.md) (M değerleri; bu ADR'nin dışında),
  [ADR 9100](9100-data-drivers.md) (veri sürücülerinin `Coord`'u), ADR 0519 / 0631 (dönüşümde yükseklik),
  [ADR 9397](9397-harita-survey-axes.md) (Harita'da Y, X).
- **Ürün:** çizim ve veri, köşe başına X, Y, Z taşır. **`.kcad`:** şema numarası değişmez; öbür türlerin Z'si adlı
  zorunlu uzantıyla gelir (§5). **Sözleşme:** nokta `{x, y, z?}`; `zs`, `za`, `zb` okunur, yazılmaz (§5).

## Bağlam

Sahibin isteği (2 Aralık 2026): “ayrıca haritacılıkta x y kot diye bir kavram koymuşsun her zaman x y Z veya
haritacılıkla ilgili yxz verisi tutmalı hem CBS hem de CAD uygulamaları elbette kot kavramı var ama geometri motoru
değil”.

Bugünkü model ADR 0142'den gelir: düzlem geometrisi ve kot ayrıdır.

- **Sözleşme:** nokta `{x, y}`. Kot ayrı alanlardadır: noktada `z`, çizgide `za`/`zb`, yolda ve halkada köşe başına
  `zs: [kot | null]` (`contracts/src/core/entity.rs:163`).
- **Çekirdek:** `Shape`'in köşeleri `Vec2`'dir. Kot yalnız noktada (`entity.rs:407`) ve ölçüde (`za`/`zb`) vardır.
  Çekirdeğin yorumuna göre yolun köşe kotları konakta (çekirdeği çağıran uygulama katmanında) kalır (`entity.rs:287`).
- **Düzenleme:** çekirdek 2B hesaplar. Ardından `ops/elevation.rs:122` (`carry_elevations`) her yeni köşeye kotu beş
  kuralla geri yapıştırır: 1 µm içinde kaynak köşesi, aynı sıradaki köşe, kaynak kenarı üstünde doğrusal, uç kenarın
  uzantısı, Ötele'de en yakın nokta.
  - Kuralların aradığı yer her köşe için bütün kaynak köşeleri ve kenarlarıdır: O(V·(S+E)), dizinsiz.
  - İki kaynağın 1 µm içinde farklı kotlu köşesi varsa ilk sıradaki kazanır.
  - Kural 2 köşe sayısı eşit diye sıraya güvenir.
- **CBS:** veri sürücüleri Z ve M'yi zaten taşır (`native/data/src/geom.rs:12`: `Coord { x, y, z?, m? }`; GeoPackage,
  PostGIS). Çizime çevrilirken Z ayrı `zs`'e bölünür (`gis/gis_set.rs:496` ve kardeşleri).
- **Sunucu:** CAD izdüşümü yalnız noktada Z yazar (`geometry-core/src/ewkb.rs:16`). Öbür türler PostGIS'te 2B'dir
  (ADR 0142 §2).
- **Dönüşüm:** yatay yol yüksekliği kenara koyar (`crs/operation.rs:224`, `+proj=set +v_3=0`); düşey kurallar
  komutundur.

Ölçüm (`main` `97e5ae393`, sınama kodu dışında; betik plan/geometri.md Ek A):

| Ad | Kullanım | Dosya |
|---|---|---|
| `zs` | 1 365 | 205 |
| `za` / `zb` | 723 | 119 |
| `carry_elevations` / `Elevated` | 86 | 12 |
| `Vec<Option<f64>>` | 211 | 117 |
| `Vec2` | 12 674 | 1 234 |

`geometry-core`'da imzasında `Vec2` olan 826 açık işlev var.

## Araştırma

| Kaynak | Ne yapıyor |
|---|---|
| JTS `Coordinate` ([javadoc](https://javadoc.io/static/org.locationtech.jts/jts-core/1.19.0/org/locationtech/jts/geom/Coordinate.html)) | her koordinatın x, y, z'si var; Z verilmemişse NaN (`NULL_ORDINATE`); karşılaştırmalar Z'ye bakmaz, hesap düzlemdedir |
| GEOS `Coordinate` ([doxygen](https://libgeos.org/doxygen/classgeos_1_1geom_1_1Coordinate.html)) | aynı: `DEFAULT_Z` NaN |
| OGC GeoPackage 12-128r19 ([belge](https://docs.ogc.org/is/12-128r19/12-128r19.html)) | Z geometri sütununun bayrağıdır: 0 yasak, 1 zorunlu, 2 isteğe bağlı |
| PostGIS `ST_Force3DZ` ([belge](https://postgis.net/docs/manual-3.5/ST_Force_3DZ.html)) | boyut geometrinin; 2B'yi 3B'ye çevirmek açık bir işlemdir, Z'yi 0 (ya da verilen değer) yapar |
| ArcGIS Pro SDK `ReplaceNaNZs`, `CalculateNonSimpleZs` ([3.6](https://pro.arcgis.com/en/pro-app/3.6/sdk/api-reference/topic15584.html), [ilgili](https://pro.arcgis.com/en/pro-app/3.6/sdk/api-reference/topic14613.html)) | Z'li geometride Z'si NaN olan köşe “basit değil”dir; kaydetmeden önce sabitle ya da yol boyunca ara/dış değerle doldurulur |
| LandXML `CgPoint` ([şema yansısı](https://schemas.liquid-technologies.com/NIEM/2.0/cgpoint.html), [Civil 3D notu](https://help.autodesk.com/cloudhelp/2025/ENU/Civil3D-UserGuide/files/GUID-4D10ABA5-5EA0-41A8-BB61-C3F446CE7C6B.htm)) | “kuzey doğu [kot]”, yani Y X Z sırası; kot isteğe bağlı |
| DXF LWPOLYLINE ([grup kodları](https://help.autodesk.com/cloudhelp/2020/ENU/AutoCAD-DXF/files/GUID-748FC305-F3F2-4F74-825A-61F04D757A50.htm)) | 38 bütün çizginin tek yüksekliği, öntanımı 0; her nokta 3B'dir |
| Netcad | sıfır kotun “kotsuz” sayılıp sayılmadığına dair resmî belge bulunamadı. ADR 0142 §3'ün sıfır kuralı (bütün Z'si 0 olan nesne kotsuz) olduğu gibi sürer |

Çıkarım: genel geometri motorları koordinatı XYZ tutar ve hesabı düzlemde yapar. Veri biçimleri Z'yi geometrinin (ya
da sütunun) boyutu sayar. Eksik Z, Z'li geometride ayrıca işaretlenen ve onarılan bir durumdur.

## Karar

### 1. Kavramlar

- **Koordinat:** x doğu, y kuzey, z yukarı, metre. Z, projenin düşey datumundadır (NUM-04). Arayüz sırası değişmez:
  Harita ve CBS'de Y, X, Z; Mimari ve Yol'da X, Y, Z (ADR 9397).
- **Boyut nesnenindir (sahibin kararı).** Her geometri ya **XY** ya **XYZ**'dir. XYZ nesnede her köşenin sonlu, gerçek
  bir Z'si vardır. XY nesnenin Z'si yoktur, arayüz “kot yok” der. Köşe başına `null` kot kalkar.
- **Kot alanın sözcüğüdür.** Kat kotu, kapak kotu, kırmızı kot, boykesitin kotu, Kot ver aracı yerinde kalır.
  Motor “elevation” diye ayrı bir alan ya da sonradan yapıştıran bir yardımcı tutmaz; motor Z der.
- **Hesap düzlemde, Z köşede.** Alan, çevre, kesişim, öteleme ve topoloji XY izdüşümünde hesaplanır (bugünkü gibi;
  kayıtlı alan ve resmî ölçü düzlemdedir, ADR 0142 §4). Z köşenin parçasıdır ve her işlem yarattığı köşenin Z'sini
  kendisi verir (§3).

### 2. Çekirdeğin gösterimi

- **`Coords`:** köşeler `xy: Vec<Vec2>` ile bir Z sütunudur. Z sütunu şunlardan biridir:
  - `None`: XY nesne;
  - `Level(z)`: bütün köşeler aynı Z'de. Eşyükselti ve DXF'in düzlem yüksekliği (38) böyledir; köşe başına bellek
    harcamaz;
  - `Each(Vec<f64>)`: köşe başına Z;
  - `Gaps(Vec<Option<f64>>)`: yalnız okuyucunun ürettiği **eksik kotlu** eski veri (§6).
- **Düzlem algoritmaları `xy()`'yi kopyasız okur.** 826 açık işlevin imzası değişmez; `Vec2` düzlemin hesap türü
  olarak kalır (ADR 9406). Z'li iş `Vec3` ve `Coords` üstünden yapılır.
- **Türler:**
  - Çoklu çizgi, alan, halka ve parçalar `Coords` taşır. Nokta ve çizgi aynı anlamı kendi alanlarında taşır: nokta
    `p` ve `z`, çizgi `a`, `b`, `za`, `zb` (sonradan verilen karar 4).
  - Ölçünün `za`/`zb`'si iki köşenin Z'sidir.
  - Spline ve NURBS'ün denetim noktaları ve uydurma noktaları `Coords`'tur.
  - Daire, yay, elips, yazı, blok yerleştirme, tarama, tablo, resim ve öncü tek bir düzlem Z'si taşır
    (`z: Option<f64>`). Eğik düzlemdeki nesne ADR 0625 ve 0588'in kuralıyla kalır.
- **Mimari öğeleri Z'yi türetir:** duvar, kolon, döşeme, merdiven, mahal ve benzerleri. Z'leri kat kotu ile öğenin
  ofsetinden hesaplanır ve kaydedilmez. Tek otorite öğenin parametresidir (CLAUDE.md §15).

### 3. İşlemlerin Z kuralı

`carry_elevations` kalkar. Kuralı her işlem kendisi uygular ve köşeyi yarattığı anda bildiği parametreyi kullanır:

| Köşe | Z'si |
|---|---|
| Kaynaktan olduğu gibi gelen (yönü çevir, patlat (eşit olmayan ölçekli bloğun nesneleri de: yerleştirme düzlemdedir), birleştir, sadeleştir, köşe sil, kopya; Sürdür'ün ve Biçim değiştir'in kalan köşeleri) | kendi Z'si. Birleştir uçları düzlemde eşler; eşlenen iki ucun Z'si farklıysa ikisi de kalır ve aralarında düşey bir kenar olur (GM-23'e kadar ilk kaynağınki kazanıyordu) |
| Kaynak kenarı üstünde yeni (buda, kır, parçala, köşe ekle, pah, köşe yuvarlamanın uçları, alan işlemlerinin kesişimi, köşe ortaklığının ve Bitişik alan'ın eklediği köşe, Biçim değiştir'in buluşması) | o kenarın uçlarından doğrusal: düz kenarda uzunlukla, yayda açıyla. Kesişim noktası **konu** nesnenin kenarından alınır |
| Açık yolun uzayan ucu (uzat, uzat-kısalt) | uç kenarın eğimi sürer |
| Ötele | her yeni köşe, kaynağının yolunda karşılık gelen noktanın Z'si (işlem o noktayı bilir; arama yok) |
| Tutamaç, Esnet, yazılan koordinat | kullanıcının verdiği XYZ. Z'yi yazmayan düzlem tutamacı köşenin Z'sini korur; orta tutamacın yeni köşesi kenarın üstündeyse kenarın oradaki Z'sini alır, dışındaysa Z'siz kalır (karar 8); köşe ortaklığının taşıdığı köşe ve Kenarı kaydır'ın iki köşesi de düzlemde taşınır, Z'sini korur |
| Çizilen nokta (Sürdür'ün ve Biçim değiştir'in taslağı) | yok: Z'li yolda eksik Z'li köşe olur; karışımın kararı GM-24'ün (karar 10). Yeni nesnenin Z'si karar 35'indir (Z ile çiz); bu iki taslak onu almaz |

Bugünkü ortak durumlar (kural 1–5) yeşil kalır. Sonucun değiştiği yerler tek tek yazılır; ör. aynı sıradaki köşeye
güvenen kural 2'nin yerini köşenin kendisi alır.

### 4. Karışık boyut ve eksik kot

- **XY ile XYZ birleşince sessiz sonuç olmaz.** Örnekler: birleştir, alan işlemleri, blok patlatma. Komutun girdisi
  ikisinden birini açıkça seçer:
  - `work`: XY köşelere projenin çalışma kotu verilir;
  - `drop`: sonuç XY olur ve komut `elevation_lost` uyarısını verir.

  Seçim yoksa komut `mixed_dimensions` ile reddeder ve çizim değişmez. Arayüz bu seçimi pencerede sorar. Python,
  MCP, eklenti ve ajan aynı girdiyi yazar.
- **Çalışma kotu** bir proje ayarıdır. Yeni XYZ nesne çizilirken kenetin Z'si yoksa köşe onu alır. Kenetlenen XYZ
  köşenin Z'si kenetten gelir.
- **Yeni nesnenin boyutu:**
  - CBS'de katmanın boyutundan gelir (GeoPackage z bayrağı ve PostGIS türü).
  - Harita ve Yol'da kullanıcının seçimidir (çizim aracında “Z ile çiz”) ya da ilk kenetin Z'sinden gelir. İlk
    kenetin Z'si yapılmadı ve yapılmayacak (karar 35, 37).
  - Mimari'de türetilir (§2).

### 5. Dış görünüş: sözleşme ve `.kcad`

- **Sözleşme (sahibin kararı):** nokta `{x, y, z?}`; tel türünün adı `Coord`. XYZ nesnenin her noktası `z` taşır, XY
  nesnenin hiçbiri taşımaz; karışık nokta listesi `mixed_dimensions`'tır. Uygulamada kural liste liste geçerlidir ve
  karışık liste okunurken `invalid_input`'tur (karar 16).
  - Eski alanlar okunur ve çevrilir, yazılmaz: `zs`, `za`, `zb`, ayrıca noktanın ve çoklu noktanın ayrı `z`'si.
    Python SDK, MCP şemaları, eklenti API'si, ajanın araçları ve katalog şeması aynı işte değişir.
  - Ortak durumlar bağımsız üreteçlerle yeniden üretilir (koddan değil).
- **`.kcad`:**
  - Nokta, çizgi ve yol için Z sütunları zaten vardır (`z`, `za`, `zb`, `zs`); şema numarası değişmez. Yazıcı XYZ
    nesnede bütün değerleri yazar; XY nesnede alan yoktur.
  - Öbür türlerin düzlem Z'si ve spline ile NURBS noktalarının Z'si `kentos.xyz` adlı zorunlu uzantıyla gelir
    (belirtim §3.6.1 tablosu; Rust ve Python okuyucuları, geçerli ve bozuk örnekler).
  - Eski dosyanın `null`'lu `zs`'i `Gaps` olarak açılır; kaydedince bayt bayt korunur.
- **Sunucu:** CAD izdüşümü XYZ nesnede `geometry(…Z)` yazar. İki WKB kodeği teke iner; bugün veri sürücüsününki Z, M
  ve eğriyi tam taşır. `cad_definition` kaynak kalır (CLAUDE.md §15).

### 6. Eski veri: eksik kot

- ADR 0142'nin karışık nesnesi (bazı köşeleri `null`) XYZ ve **eksik kotlu** açılır (`Gaps`). Hiçbir değer
  kaybolmaz, uydurulmaz.
- **Çizim denetimi** onları “eksik kot” bulgusuyla listeler.
- Z'ye dayanan iş `missing_z` ile reddeder: üçgen model, eşyükselti, hacim, 3B uzunluk, eğim ve dışa XYZ biçimi.
  Düzlem işleri çalışır.
- **Onarım** Kot ver'in işlemiyle yapılır (`cad.entities.edit`, `elevation`). Kot ver'in bugünkü üç biçimi sürer:
  sabit, artır, sıfırla. Sıfırla nesneyi XY yapar. Bunlara bir biçim eklenir: **yol boyunca doldur**. Eksik köşe, iki
  yanındaki Z'li köşeden yol uzunluğuyla doğrusal değer alır; uçtaki eksikse en yakın Z'li kenarın eğimiyle uzatılır.
  Doldurulamayan köşe raporlanır.

### 7. Hesap ve dönüşüm

- **3B uzunluk:** `kentos_num::hypot3` ile, köşe köşe (ADR 9406). Yayda düzlem yay uzunluğu ve yükselişle hesaplanır.
  Düzlem uzunluğu ve alan kayıt ölçüsü olarak kalır.
- **Taşı, döndür, aynala, hizala:** düzlemde çalışır, Z'yi korur. Taşı'ya isteğe bağlı `dz` eklenir.
- **Ölçekle:** Z'yi ölçeklemez (haritacılık). Mimari'nin 3B ölçeği ayrı bir karardır.
- **Koordinat dönüşümü:** Z, kaynak ve hedefin düşey datumu aynıysa olduğu gibi geçer. Değişiyorsa komut açıkça
  ister: geoit modeliyle (ADR 0631) ya da Z'yi bırakarak, raporla. Sessiz yükseklik değişikliği yoktur (CLAUDE.md
  §5'in CRS kuralının düşey karşılığı).

## Modüller ve kanallar

| | Var / yok | Gerekçe |
|---|---|---|
| CBS | var | katmanın verisi zaten Z/M taşır; çizimde ayrılmaz, düzenleme oturumu Z'yi geri yazar; katmanın boyutu GeoPackage z bayrağından ve PostGIS türünden |
| Harita | var | ölçme noktaları Y X Z, kotlu parsel köşeleri, NCZ, DXF, LandXML alımı; üçgen model ve eşyükselti XYZ'den okur |
| Yol (CAD) | var | arazi noktaları ve kırık çizgiler XYZ, koridor çıktısı XYZ. Yatay eksen ve boykesit (istasyon, kot) alanın modelidir ve kalır |
| Mimari | var (türetilmiş) | çizim nesneleri XYZ; yapı öğelerinin Z'si kat kotundan türetilir; 3B görünüm, kesit ve IFC XYZ okur |
| MCP | var | aynı komutlar ve sözleşme (`{x, y, z?}`); `mixed_dimensions`, `missing_z` aynı |
| Python | var | SDK'nın nokta türü `{x, y, z?}` (`Coord`); eski `zs`, `za`, `zb` ve `z` tipli katmanda da okunur ve noktalara çevrilir (karar 16); aynı komutlar |
| Eklenti | var | eklenti API'si aynı tel türünü görür; çizim yalnız komutla değişir |
| Yapay zekâ ajanı | var | araçları komutları sarar; aynı doğrulama ve önizleme |

Kanallar hesap yazmaz. Doğrulama, yetki, önizleme ve sonuç arayüzle aynıdır (CLAUDE.md “Çalışırken” 3).

Karar 11 (Z'siz geometri düzlemdedir) dört modülde ve dört kanalda aynıdır: hepsi aynı `cad.entities.edit`'i çağırır.
Python'un, MCP'nin, eklentinin ve ajanın Z'siz gönderdiği geometri de düzlemde yazılır ve `elevation_lost` ile
söylenir. Sözleşmedeki `zs` açıklaması bunu söyler; komut kataloğu ve Python türleri ondan üretilir.

## Sonuçlar

- Çizim ve veri her yerde XYZ taşır. “Kot” arayüzün ve alanın sözcüğü olarak kalır.
- 1 µm eşleştirmeyle sonradan kot yapıştırma kalkar. Z işlemin içinde parametreden gelir: O(V·(S+E)) arama yerine
  köşe başına O(1).
- Bellek: XYZ yolda köşe başına 32 bayt (`Vec2` + `Option<f64>`) yerine 24. `Level` nesne başına 8 bayt. XY nesne
  bugünkü gibi 16 bayt.
- Sözleşme ve SDK kırılır; geçiş penceresinde eski girdi okunur.
- M değerleri (ADR 0224) bu kararın dışındadır. Aynı yolla `Coords`'a girmesi ayrı bir karardır.

## Sonradan verilen kararlar

Sahip soruları bana bıraktı (2 Aralık 2026): “Sen karar ver ve devam et bitene kadar da durma”. 1–3 o gün, 4–18
uygulamada (3 Aralık 2026) verildi.

1. **Koordinatın üçüncü ekseni “Z”dir.** Bu kural koordinatı gösteren ve alan her yerde geçerlidir: Koordinat oku,
   tutamaç etiketi, köşe tablosu, koordinat girişi, Öznitelikler'in koordinat ve Z satırları (“Z (başlangıç)”, “Z
   (bitiş)”, “Z”). Harita ve CBS'de sıra Y, X, Z; Mimari ve Yol'da X, Y, Z'dir. “Kot” alanın sözcüğü olarak kalır:
   Kot ver, kat kotu, kapak kotu, kırmızı kot, boykesit, eşyükselti, kot işareti.
2. **M `Coords`'a girmez.** `ms` bugünkü gibi kalır (ADR 0224). M rota boyunca bir ölçüdür, uzayın ekseni değildir;
   istek XYZ'dir. Bir modül M'yi motorda isterse aynı yolla ayrı bir sütun olarak gelir.
3. **Ayrı 3B ölçek komutu yok.** Ölçekle hiçbir modülde Z'yi ölçeklemez; kural tektir. Mimari'nin yapı öğelerinin Z'si
   kat kotlarından türetilir, yükseklik değişikliği katların işidir.
4. **Nokta ve çizgi `Coords` taşımaz** (GM-21). Aynı anlamı kendi alanlarında taşırlar: nokta `p` ve `z`, çizgi `a`,
   `b`, `za`, `zb`. Nesne XY ya da XYZ'dir; okunan eski veride bir ucun Z'si eksik olabilir. `Coords` yığında yer
   ayırır; en çok sayıdaki iki nesne (CBS'nin nokta katmanları, çizimin çizgileri) bir ya da iki köşe için ayırma
   yapmaz. Alanlar sözleşmeninkilerle birebirdir.
5. **Öbür türlerin düzlem Z'si GM-27'yle gelir.** Daire, yay, elips, yazı, blok, tarama, tablo, resim ve öncünün
   sözleşmede bugün Z alanı yoktur. Çekirdeğin `z`'si sözleşme ve `.kcad` uzantısıyla birlikte eklenir (GM-26, GM-27).
6. **Sözleşmenin `zs`'i sınırda bir kez okunur** (`Coords::read_or_plane`). Z sayısı köşe sayısını tutmayan yol
   XY'dir; `zs` yazıldığı yerde denetlenir. Kural tek yerdedir; biçimler, sahne sorgusu ve çizici onu çağırır.
   Çekirdeğin JSON'u GM-26'ya kadar yalnız yerleri okuyordu; GM-26'dan beri noktaların Z'sini de okur ve yazar (karar
   16).
7. **Ötele'nin karşılık gelen noktası kaynağın köşesidir** (GM-23). Kopyanın her köşesi kaynağın bir köşesinde
   yapılır: gönye ve pahın iki ucu o köşenin Z'sini alır, açık yolun uçları uçlarınkini. Dönüşün içinde iki paralelin
   kesiştiği köşe de köşenin Z'sini alır. Kaynağın o yere en yakın noktası bir kenarın üstündedir, köşede değil; en
   yakın nokta kuralı (bugünkü `carry_elevations`) orada kenarın Z'sini verirdi. Arama yoktur, işlem köşeyi bilir.
8. **Orta tutamacın yeni köşesi bırakıldığı yerdedir** (GM-23, [ADR 0160](0160-topological-editing.md) §4). Yer
   kenarın üstündeyse (1 µm) köşe kenarın oradaki Z'sini alır, uzunlukla doğrusal. Kenarın dışındaysa Z'siz kalır:
   çizilen nokta gibi yolun üstünde değildir, verilen Z uydurma olurdu (karar 10, §6). Düz kotlu yolda da böyledir. Bir
   ucu Z'siz kenarda köşe Z'siz kalır. Köşe ortaklığı komşuya aynı köşeyi aynı kuralla ekler; iki nesne aynı köşede
   aynı Z'yi taşır. Yaylı kenarın orta tutamacı köşe eklemez, yayı o yerden geçirir.
   - İlk yazım yeni köşeye kenarın yarısındaki Z'yi veriyordu, köşe sonra düzlemde taşınıyordu.
   - Bu kural ADR 0160 §4'le ve `topology-edit` iziyle (adım 12–13) çelişiyordu. Kenarın üstüne bırakılan köşe yolu
     kotta kırıyordu. Kenarın dışındaki köşeye Z uyduruluyordu.
9. **Birleştir yalnız uzayda düz zinciri çizgiye indirir** (GM-23). Zincirin her köşesinin Z'si iki ucun Z'si
   arasında düzlemdeki yerine göre doğrusal olmalıdır (1 µm). Düzlemde düz ama kotta kırılan zincir çoklu çizgi
   kalır; çizgiye inse ortadaki kot kaybolurdu. Z'si eksik köşesi olan zincir de yol kalır: eksik Z uydurulmaz.
10. **Çizilen noktanın Z'si yoktur** (GM-23). Sürdür'ün ve Biçim değiştir'in taslağı düzlemde çizilir. Noktası Z'li
    yolda eksik Z'li köşe olur (`Gaps`). Ona komşu köşeden ya da kenardan Z verilmez: çizilen nokta yolun üstünde
    değildir, verilen Z uydurma olurdu (§6). Çizimin Z'si (yakalanan noktanın Z'si, çalışma kotu) GM-25'te gelir,
    karışımın sorusu GM-24'te. GM-25 onu yeni nesneye getirdi; bu iki taslak düzlemde kaldı (karar 35, “Kalan”).
11. **Z'siz geometri düzlemdedir; sonradan Z yapıştırılmaz** (GM-23).
    - Komut, işlemin verdiği Z'yi geometriyle yazar.
    - Z'siz gelen geometri düzlemdedir. Nesnenin kendi köşelerini taşıyan düzenleme köşenin Z'sini yerinde tutar
      (`elevation::keep`). Bu düzenlemeler tutamaç, Esnet, Öznitelikler'in koordinatı, Ötele'nin kopyası ve Kenarı
      kaydır'dır; taşıma düzlemdedir.
    - Eşleştirme yol yol, yolun nesnedeki yerine göredir: kendi yolu ya da halkası, delik, parça, parçanın deliği.
      Yolun içinde köşe köşe, sırayla gider. Köşe sayısı değişen yol Z'siz kalır. Düzenlemenin kaldırdığı parça ya da
      delik Z'sini kendisiyle götürür, kayıp sayılmaz. Yolu kalmayan nesne (çember) Z'sini kaybetmiştir.
    - Öbür düzenleme nesneyi Z'siz yazar ve `elevation_lost` ile söyler. Köşe sayısı değişen yol da öyle yazılır.
    - Yere göre arama yoktur: `carry_elevations` kalktı.
    - Ölçü (M) Z değildir, ADR 0224 §2'nin beş kuralıyla taşınmaya devam eder (`carry_measures`, karar 2).
    - Z'yi düzenlemeye bırakan üreticiler onu kendisi yazar: Refüj kapat'ın halkası kenarların köşelerinin Z'siyle,
      Parçaları birleştir'in kapalı yoldan parçası köşelerinin Z'siyle.
    - Geometrinin Z'si yazılmış sayılır: kendisinin, bir deliğinin, bir parçasının ya da parçanın deliğinin.
12. **Z'li ve Z'siz köşe bir nesnede birleşirken komut sorar** (GM-24, §4).
    - **Kural.** Komutun yazacağı nesnede Z'li ve Z'siz köşe birlikteyse komut sessizce karar vermez. Sayılanlar:
      noktanın ve parçalarının Z'si, çizginin iki ucu, yolun köşeleri, parçalarınınki ve deliklerininki. Öbür
      türlerin Z'si GM-27'yle gelir.
      - Girdinin `mixedDimensions`'ı seçer. `work` Z'siz köşelere projenin çalışma kotunu verir. `drop` nesneyi
        Z'siz yazar; `elevation_lost` uyarısı (yolu `mixedDimensions`) kaç nesne olduğunu söyler.
      - Seçim yoksa komut sorar ve hiçbir şey yazılmaz: `mixed_dimensions`, durum `needs_input`, yolu
        `mixedDimensions`. Hata, karışan nesnelerin geldiği nesnelerin kimliklerini birer kez taşır (yeni bölgenin
        kaynağı yoktur). İletisi nesne sayısını ve çalışma kotunu söyler.
      - Doğrulama ve plan da aynı soruyu sorar. Karışmayan yazım seçimi kullanmaz.
    - **Sorulmayan.**
      - Zaten karışık nesneden yapılan nesne sorulmaz: düzenlenen nesne ya da düzenlemenin götürdüğü nesne (birleştirmenin
        öbürleri) karışıksa. Bu §6'nın eski verisidir; çizim denetimi ve Kot ver onu onarır (GM-28). Seçim verilse de
        ona dokunulmaz, soru yoktu.
      - Blok patlatmanın parçaları sorulmaz: tanımın nesneleri olduğu gibidir. Yerleştirmenin Z'si GM-27'yle gelince
        Z'li yerleştirmeyle Z'siz tanım nesnesinin karışımı orada yeniden karar ister.
    - **Nerede.** Denetim tek yerdedir: `cad.entities.edit`'in yazımı (`edit/resolved.rs`, ortak kural
      `mixed_dimensions.rs`). Birleştiren her komut oradan geçer ve girdisinin `mixedDimensions`'ını ona verir:
      - `cad.entities.edit`: Kot ver, tutamaç, Kır, Parçaları birleştir;
      - `cad.entities.join` (Birleştir), `cad.areas.edit` (alan işlemleri, Parçaları birleştir);
      - `cad.shapes.edit` (Sürdür, Biçim değiştir), `cad.roads.edit` (Refüj kapat);
      - `cad.topology.clean` (Topolojik temizlik) ve `cad.topology.repair` (Topoloji onarımı).

      Toplu alan (`cad.objects.derive`) yeni bölgeyi yarattığı için aynı ortak kuralı kendi türetmesinde çağırır.
    - **Topoloji.** Topolojik temizlikte kenetlenen köşe temsilcisinin Z'sini alır (ADR 0148). Z'siz nesnenin ucu Z'li
      uca kenetlenirse nesne karışır ve uygula sorar. Plan sormaz: rapor bir şey yazmaz.
    - **`cad.entities.create` değişmez.** Girdi çağıranın açık verisidir; eski veriyi okuyan alımlar (§6) onu kullanır.
      Karışık nokta listesinin reddi GM-26'nın sözleşmesiyle gelir.
    - **Çalışma kotu** bir proje ayarıdır: `workingElevation` (`cad.settings.set`; ayar şeması
      `project.workingElevation`). Sonlu her sayı olur, öntanımı 0'dır ve yazılmaz; 0 vermek ayarı kaldırır, sonlu
      olmayan `not_finite`'tir. Hiçbir nesne değişmez.
      - `.kcad`'de `kentos.working-elevation` adlı zorunlu uzantıyla gelir (belirtim §3.6.1). Rust ve Python
        okuyucuları onu okur; geçerli ve bozuk örnekleri `fixtures/kcad/v2`'dedir.
    - **Arayüz.** Komut sorunca çizimin üstünde kart açılır (`shell/mixed_notice.rs`): “Çalışma kotunu ver (… m)”
      (kot çizimin uzunluk biçimiyle, birimiyle), “Z'siz yaz”, Kapat. Kart, soruyu kim sorduysa (araç, panel, komut satırı) çizimin reddedilen çağrılarından
      açılır. Düğme reddedilen çağrıyı aynı girdiyle ve seçimle kayıt üzerinden yeniden çalıştırır: tek geri alma
      adımı. Sorudan sonra çizime yazılırsa ya da başka çizime geçilirse kart kalkar: soru çizimin o hâlineydi.
      - Proje ayarları › Genel'in Kot grubunda “Çalışma kotu” satırı vardır (`settings/working_elevation.rs`), dört
        modülde. Kaydet onu `cad.settings.set` ile yazar; ayar projenin düzenlemesidir, geri alma adımı değildir
        (ADR 0248 §5). Öbür ayarların kaydı onu korur; Genel'in Varsayılana döndür'ü onu kaldırır.
      - Alan çizimin birimindedir (yerel mm, cm, inç, ayak projesinde o; kot metre saklanır, ADR 0165 §2) ve öbür
        birimler yazılabilir (`2 m + 5 cm`). Altı basamak tutar: yazılan kot, çizimin gösterim basamağına yuvarlanmaz
        (ilk çekimde alan 1203.75'i 1203.8 gösteriyor, yazılanı da öyle yuvarlıyordu).
    - **Kodlar.**

      | Kod | Tür | Ne zaman |
      |---|---|---|
      | `mixed_dimensions` | `needs_input` | Z'li ve Z'siz köşe bir nesnede birleşecek, seçim yok; yolu `mixedDimensions` |
      | `elevation_lost` | uyarı | `drop` ile Z'siz yazılan nesneler (yolu `mixedDimensions`); karar 11'in kaybı da bu koddur (yolu `changes`) |
      | `not_finite` | ret | sonlu olmayan çalışma kotu (yolu `workingElevation`) |

    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | çizim ve açıklama nesneleri aynı komutlarla düzenlenir; katman verisinin Z'si sürücüden gelir |
      | Harita | var | kotlu parsel köşeleri, Z'li ölçme çizgileri; Topolojik temizlik ve onarım burada |
      | Yol (CAD) | var | Z'li ve Z'siz kenarla Refüj kapat; kırık çizgilerin birleştirilmesi |
      | Mimari | var | çizim nesneleri aynı komutlarla birleşir; yapı öğelerinin Z'si türetilir, karışmaz |
      | MCP | var | aynı komutlar; `needs_input` yanıtı hatayla döner, çağıran `mixedDimensions`'la yeniden çağırır |
      | Python | var | `NeedsInput` istisnası; türlerde `mixed_dimensions` alanı (katalogdan üretilir) |
      | Eklenti | var | eklenti API'si aynı komutları aynı girdiyle çağırır |
      | Yapay zekâ ajanı | var | araçları komutları sarar; soru kullanıcıya iletilir, seçim girdiye yazılır |

      Kanallar hesap yazmaz: soruyu, seçimi ve sonucu aynı komut verir.
    - **Ortak durumlar.** Bağımsız üreteçler, KentOS kodu olmadan:
      - `scripts/fixtures/mixed_dimensions_cases.py`, 33 durum, kurulumun çalışma kotu 12,5. Düzenlemenin 24 durumu
        kendi dosyasındadır (`cad.entities.edit.mixed.json`): Kot ver, tutamaç, Kır, Delik ekle, Parçaları birleştir
        ve Patlat; soru, `work`, `drop`, eski verinin ve bloğun istisnası, karışmayan yazımda seçim; çalışma kotu
        verilmemiş (0), sıfırın altında ve dosyayla yeniden açılmış.
      - Birleştir'in, alan Parçaları birleştir'in ve Toplu alan'ın üçer durumu (soru, `work`, `drop`) o komutların
        dosyalarına, kendi kurulumlarıyla girer (`reshape_command_cases.py`, `areas_edit_cases.py`,
        `objects_derive_cases.py` onları ekler): her komut dosyası en az 20 durum taşır.
      - Kuralla değişen eski durumlar aynı amaçla yeniden kuruldu:
        - Kot ver'in tek ucu ve iki noktanın birleşmesi (`edit_command_cases.py`), ölçü izleme
          (`dimension_follow_cases.py`), soy kaydı (`lineage_cases.py`);
        - Sürdür'ün soru, `work` ve `drop`'u (`shape_edits_cases.py`), Refüj kapat'ın soru, `work` ve `drop`'u
          (`roads_edit_cases.py`);
        - Topolojik temizliğin soru, `work` ve `drop`'u (`topology_clean_cases.py`);
        - bağlı tabloya kısmi kotun seçimle yazılması (`source_dims_cases.py`; kısmi kot artık yalnız eski veriden
          gelir) ve ayarın dört durumu (`settings_set_command_cases.py`).
      - Topoloji onarımının sorusu ve uyarısı bir ortak durumla kurulmadı. Karışım, Z'li alanla Z'siz alanın
        çakışmasını onaran ya da Z'li çok halkalı alanın tek halkasını düzlemde yeniden yazan adımda çıkar; başvurunun
        bulguları Z'siz alanlarla kuruludur. Yazımı aynı denetimden geçer; neden `capabilities/unreached.rs`'tedir.
      - Masaüstü: kartın kuralları ve ayarın satırı (tıklanıp tuşlarla yazılan kot, metre ve mm çiziminde)
        `mixed_notice_tests.rs`'te, dört modülün programı
        `kentos-cad`'in `mixed_notice_tests.rs`'inde (soru, düğmelere tıklama, geri alma); resimler
        `.run/gui-evidence/gm24/`.
13. **Yol boyunca doldur, Kot ver'in dördüncü biçimidir** (GM-28, §6).
    - **Kural.** Eksik kotlu nesnenin (Z'li ve Z'siz köşe bir arada) her yolu kendi içinde doldurulur. Ayrı yollar:
      yolun kendisi, parçası, halkası, deliği ve parçanın deliği. Uzunluk düzlemde ve yol boyuncadır; yaylı kenarda
      yay boyunca.
      - İki Z'li köşenin arasındaki köşe, onların doğrusundan yol uzunluğuyla değer alır; köşe sayısı sayılmaz.
        Kapalı yolda boşluk başı aşar. Tek Z'li halkanın her köşesi o Z'yi alır: o köşe öbürlerinin iki yanındadır.
      - Açık yolun son Z'li köşesinden sonraki köşe, Z'li köşeler dizisinin içindeki en yakın kenarın eğimiyle uzar.
        O kenarın iki ucu Z'li olmalı ve boyu olmalıdır. Sıfır boylu kenarın eğimi yoktur, ondan önceki kenar alınır.
        İlk Z'li köşeden önceki köşeler de aynı kuralla, öbür yöne uzar.
      - Kuralın ulaşmadığı köşe Z'siz kalır ve söylenir:
        - Z'siz yol (delik ya da parça);
        - tek Z'li açık yol;
        - aynı yerdeki iki Z'li köşenin arası (paylaşılacak uzunluk yoktur);
        - çoklu noktanın noktaları (yol oluşturmazlar).
    - **Komut.** `cad.shapes.edit`, `work.kind` `elevation`, `elevation` `{"mode": "fill"}`.
      - Yalnız eksik kotlu nesne doldurulur. Tam Z'li nesne ve Z'siz nesne atlanır (`skipped`); `count` doldurulan
        köşe sayısıdır.
      - Yazım `cad.entities.edit`'in `elevation` işlemidir, tek geri alma adımı “Kot ver”. Kilitli katmanı o reddeder,
        kendi iletisiyle.
      - Hesap tek yerdedir: `kentos_geometry_core::ops::elevation_fill::fill_along`. Uygulama yalnız nesnenin
        yollarını dolaşır (`elevation::filled`).
      - Doldurulan nesne yine karışıksa (bir deliği Z'siz kaldıysa) karar 12 sormaz: nesne zaten karışıktı.
    - **Kodlar.**

      | Kod | Tür | Ne zaman |
      |---|---|---|
      | `nothing_to_fill` | ret | seçimde eksik kotlu nesne yok ya da hiçbir eksik köşe doldurulamıyor; hiçbir şey yazılmaz (yolu `work.ids`) |
      | `elevation_unfilled` | uyarı | bir nesnenin bazı köşeleri doldurulamadı; ileti nesnenin kimliğini ve köşe sayısını söyler (yolu `work.ids[i]`) |
      | `not_a_path` | ret | seçimde kot alan nesne yok |

      - Doldurulamayan köşenin onarımı Koordinat listesidir: köşenin Z'si orada yazılır, liste dört modülde vardır.
        Sabit yalnız nesneye tek kot uygunsa önerilir: nesnenin bütün köşelerine tek kot yazar, gerçek Z'leri de ezer.
        Eğimle kot ver yalnız Harita ve Yol'dadır, öneride anılmaz. Çoklu noktanın noktaları önce Patlat ile ayrılır.
      - Neden “yolunda değer alınacak iki Z'li köşe yok”tur: tek Z'li açık yol da doldurulamaz.
      - İlk yazımın iletileri doldurulamayan köşeye Sabit'i öneriyordu ve nedeni “Z'li köşe yok” diyordu.

    - **Arayüz.** Kot ver'in isteminde ve şeridin listesinde “Yol boyunca doldur (D)” vardır; simgesi
      `setElevationFill`. Kotu kaldır gibi hemen yazar; seçim yoksa önce nesneleri ister. İleti doldurulan köşeleri ve
      nesneleri sayar: “Eksik kotlar yol boyunca dolduruldu: 2 köşe, 1 nesne.”
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | Kot ver dört modülün komut kümesindedir; çizim ve açıklama nesnelerinin eski verisi burada da açılır |
      | Harita | var | ADR 0142'nin kısmi kotlu ölçme çizgileri ve parsel köşeleri burada doğdu |
      | Yol (CAD) | var | arazi ve kırık çizgilerin eksik kotu üçgen modelden önce onarılır |
      | Mimari | var | çizim nesneleri Kot ver'i taşır; yapı öğelerinin Z'si türetilir, eksik kalmaz |
      | MCP | var | `cad.shapes.edit` aynı girdiyle |
      | Python | var | `ShapeElevation`'ın `fill` biçimi (katalogdan üretilir) |
      | Eklenti | var | eklenti API'si aynı komutu çağırır |
      | Yapay zekâ ajanı | var | araçları komutu sarar; aynı doğrulama ve sonuç |

    - **Ortak durumlar.** `scripts/fixtures/elevation_fill_cases.py`, KentOS kodu olmadan (`fractions` ve 50 basamaklı
      `mpmath`), `cad.shapes.edit.fill.json`'a 24 durum yazar:
      - ara köşe; değerin köşe sayısıyla değil uzunlukla alınması; birkaç köşelik boşluk; iki ayrı boşluk;
      - iki uç; kapalı yolda başı aşan boşluk; tek Z'li halka;
      - delikli alan, Z'siz delik, çok parçalı yol ve alan;
      - yaylı kenar (1e-9 içinde); sıfır boylu kenar;
      - karışık seçim, kilitli katman, plan ve dosyayla yeniden açma.

      Masaüstü: şeridin “Yol boyunca doldur”'u `elevation_tests.rs`'te, aracın kendi sınamaları `elevating.rs`'te;
      resim `kot-ver-doldur`.
14. **Çizim denetimi eksik kotu listeler** (GM-28, §6).
    - **Bulgu.** `cad.drawing.inspect`'in sağlık grubu ([ADR 1005](1005-drawing-health-candidates-and-junction-repair.md) §1) eksik kotlu her
      nesneyi (Z'li ve Z'siz köşe bir arada) bir uyarıyla verir.
      - Kodu `missing_z`, önemi uyarı. Nesnenin kimliğini ve Z'siz köşelerini taşır: yolların sırasıyla, çoklu
        noktanın Z'siz noktaları.
      - İleti sayıyı söyler: “Nesnenin 4 köşesinin kotu eksik: Z'li ve Z'siz köşe bir arada.”
      - Onarım Kot ver › Yol boyunca doldur'dur. Doldurulamayan köşenin Z'si Koordinat listesinde yazılır; Sabit
        yalnız nesneye tek kot uygunsa (karar 13).
      - Çoklu nokta yol oluşturmaz. Onun onarımı noktaları Patlat ile ayırıp Z'siz olanlara Sabit vermektir. Sabit çoklu
        noktanın bütün noktalarına tek kot yazar, Z'li noktaların kotunu ezerdi.
    - **Sıra.** Bulgular sağlığın öbür bulgularından sonra, çizimin sırasıyla gelir; `limit` onları da sayar. Kilitli
      katmandaki nesne de bildirilir. Gizli katmandaki nesne yalnız `includeHidden` ile denetlenir.
    - **Ne zaman.** Sağlık adıyla istenir; öntanımlı denetimler değişmez (ADR 1005 §1). Açılışta sağlık denetimi açıksa
      ([ADR 1009](1009-health-check-on-opening.md)) eski dosyanın eksik kotu açılırken bulunur.
    - **Masaüstü.** Geometri denetimi'nde bulgunun başlığı “Eksik kot”tur.
      - Düğmesi “Yol boyunca doldur”dur. Komutu (`cad.shapes.edit`, `fill`) bulgunun nesnesiyle çalıştırır, sonucu
        söyler ve denetimi yeniler. Geri al'da adımın adı “Kot ver”dir.
      - Çoklu noktanın bulgusunda düğme kapalıdır (“Elle inceleyin”); bulgunun metni yolu söyler.
      - Çizimde Z'siz köşeler halkayla işaretlenir; iki köşe arasına, T birleşimindeki gibi, çizgi çekilmez.
      - Arayüz kataloğunda (`operations.json`) `cad.inspect`'in komutlarına `cad.shapes.edit` eklendi.
      - Sınamaları `elevation_tests.rs`'tedir: bulgu, halkalar, düğme, yeniden denetim ve geri al; çoklu noktanın
        düğmesinin yazmadığı. Resimler `kot-denetim-bulgu` ve `kot-denetim-onarildi`.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | yok | Geometri denetimi CAD programlarınındır (CBS'nin profili); katman verisinin boyutu sürücüden gelir |
      | Harita | var | Geometri denetimi ve açılıştaki sağlık denetimi; kısmi kotlu ölçme verisi burada doğdu |
      | Yol (CAD) | var | arazi ve kırık çizgilerin eksik kotu üçgen modelden önce bulunur |
      | Mimari | var | çizim nesnelerinin eski verisi; yapı öğelerinin Z'si türetilir, bulgu vermez |
      | MCP | var | `cad.drawing.inspect`, `checks: ["health"]` |
      | Python | var | aynı komut; bulgunun kodu `missing_z` |
      | Eklenti | var | eklenti API'si aynı komutu çağırır |
      | Yapay zekâ ajanı | var | araçları komutu sarar; onarım Kot ver'in komutudur |

    - **Ortak durumlar.** `elevation_fill_cases.py` aynı çizimle `cad.drawing.inspect.missing.json`'a 24 durum yazar:
      bütün çizim, gizli katman, plan, `limit`, sağlık istenmeyen denetim; nesne nesne her tür (açık ve kapalı yol,
      tek Z'li halka, delik, parça, yay, çizgi, çoklu nokta, kilitli ve gizli katman); Yol boyunca doldur'dan sonra
      bulgunun kalkması ve doldurulamayan köşelerin kalması. Çizim, sağlığın öbür bulgusu çıkmayacak biçimde kuruludur
      (eksene oturan kenarlar, tek çizgi, birbirine yakın nesneler, blok yok); üreteç bunu denetler.
15. **Z'ye dayanan iş eksik kotu adıyla söyler** (GM-28, §6). §6'daki “reddeder” her işin kendi kuralıyla uygulanır.
    Bir kaynağı bırakabilen iş onu bırakır ve söyler. Sıfır yazacak iş reddeder. Değer uydurulmaz.
    - **Arazi yüzeyi** (`road.terrains.*`, [ADR 0900](0900-road-terrain-surface.md) §10).
      - Kırık hat her köşesinin Z'siyle girer.
      - Z'li ve Z'siz köşesi bir arada olan nesne bırakılır; nedeni `missing_z`'dir. Bu köşe yolun, deliğin ya da bir
        parçanın köşesi olabilir. Hiç Z'si olmayan nesnenin nedeni `no_height` kalır.
      - Uyarı (`terrain_source_left`): “… (kırık hat) kullanılamadı: kotu eksik (Z'li ve Z'siz köşe bir arada); Kot
        ver › Yol boyunca doldur ile doldurun.”
      - `no_height`'ın sözü “kotu yok” oldu. Eskiden “kotu eksik”ti; bu söz artık karışık nesnenindir.
      - Nokta kaynağında çoklu noktanın Z'li noktaları alınır, Z'sizleri bırakılır. Nesne `missing_z` ile söylenir: “…
        (nokta) kısmen kullanıldı: Z'li noktaları alındı, Z'siz noktalarının kotu yok. Çoklu noktayı Patlat ile ayırıp
        Z'siz noktalara kotu Kot ver › Sabit ile verin.”
      - Noktalar yol oluşturmaz; Yol boyunca doldur onları dolduramaz (karar 14).
      - Karışım kuralı paylaşılan sözleşmededir (`Entity::mixes_z`, `kentos-contracts`). Kaynakları okuyan `kentos-road`
        ve çizim denetimi aynı tanımı sorar.
      - Eşyükselti, hacim ve yüzeyin öbür işleri kaynağı değil yüzeyi okur. Bırakılan kaynak onlarda da yoktur.
    - **XYZ yaz** (`file.export.xyz`, [ADR 0545](0545-gml-and-xyz.md)).
      - `withoutZ: zero` ile Z'li ve Z'siz köşesi bir arada olan çizgi, çoklu çizgi ya da alan reddedilir (`missing_z`,
        yol `withoutZ`). Gerçek kotların arasına yazılan 0 kot değildir.
      - İleti nesne sayısını ve iki çözümü söyler: Yol boyunca doldur ya da `withoutZ: skip`. `skip` ile Z'li konumlar
        yazılır, Z'sizler sayılır.
      - Çoklu noktanın noktaları birbirinden bağımsız konumlardır ve tek noktalar gibi yazılır. Z'siz olanına 0 yazılır,
        kayıplarda söylenir.
      - Hiç Z'si olmayan nesne eskisi gibi 0'la yazılır ve söylenir. Onun gerçek kotu yoktur; 0 başka kotların arasına
        karışmaz.
      - Ret sırası: `layer_not_found`'dan sonra, `nothing_to_export`'tan önce.
    - **Öbür okuyucular.**
      - 3B uzunluk ve 3B çevre her köşe Z'li değilse gösterilmez (`space_length`, `length_3d`).
      - Boru denetiminin `inverts: heights` biçimi Z'si eksik boruyu `noInvert` bulgusuyla verir ve eğimini
        hesaplamaz.
      - `road.profiles.fit` köşenin Z'sini okumaz.
    - **Kod.** `missing_z` ortak kod tablosundadır (`Failed`). Çizim denetiminin bulgusu (karar 14), arazinin
      `left[].why`'ı ve XYZ'nin reddi aynı kodu taşır. Komut kataloğunda `file.export.xyz`'nin retleri ve
      `road.terrains.create`'in özeti onu söyler.
    - **Modüller ve kanallar.**

      | | Arazi kaynakları | XYZ yaz | Gerekçe |
      |---|---|---|---|
      | CBS | yok | var | Arazi yüzeyi Harita ve Yol projelerinindir ([ADR 1520](1520-map-project-terrain-surfaces.md)); XYZ yaz CBS'nin profilindedir |
      | Harita | var | var | ikisi de profilindedir; kısmi kotlu ölçme verisi burada doğar |
      | Yol (CAD) | var | yok | XYZ yaz Yol'un profilinde yoktur (`catalog/v1/modules.json`) |
      | Mimari | yok | yok | ikisi de Mimari'nin profilinde yoktur |
      | MCP | var | var | aynı komutlar; cevap, uyarı ve ret aynıdır |
      | Python | var | var | aynı komutlar; ortak durumlar Python katmanından da koşar |
      | Eklenti | var | yok | arazi `run` ya da `call` ile; dosya işleri eklentiye kapalıdır |
      | Yapay zekâ ajanı | var | var | araçları aynı komutları sarar |

    - **Ortak durumlar.** `road_terrain_command_cases.py`'nin `eksik` katmanında altı nesne vardır:
      - Z'li ve Z'siz köşesi bir arada kırık hat;
      - hiç Z'si olmayan kırık hat;
      - tek ucu Z'li çizgi;
      - deliği Z'siz alan;
      - bir noktası Z'siz çoklu nokta;
      - hiç Z'si olmayan çoklu nokta.

      `road.terrains.create.json`'a iki durum eklendi (31 durum). Üreteç kaynakların okunuşunu, delikler ve parçalar
      dahil, çekirdekten bağımsız yazar. XYZ'nin sınamaları `xyz_missing_z.rs`'tedir: ret, `skip`, hiç Z'si olmayan
      nesne, çoklu nokta ve yalnız noktalar.

16. **Noktalar Z'lerini taşır; her nokta listesi tektir** (GM-26, §5).
    - **Liste.** Bir nokta listesi tek birimdir: yolun köşeleri (her delik ve her parça ayrı liste), çizginin ve ölçünün
      iki noktası, noktanın yeri ile çoklu noktanın öbür noktaları. Listede Z varsa her noktası `z` yazar (Z'siz nokta
      `null`), yoksa hiçbiri yazmaz. §5'in “XYZ nesnenin her noktası” sözü liste liste uygulanır: bellekteki model ve
      `.kcad` her halkanın Z'sini ayrı tutar. Nesne başına kural Z'siz deliği bir gidiş-dönüşte eksik kotlu yapardı.
    - **Karışık liste** (bazı noktası `z`'li, bazısı değil) okunurken reddedilir: `invalid_input`, “Bir nokta listesinin
      bazı noktalarında z var, bazılarında yok…”. §5 bunu `mixed_dimensions` diye adlandırmıştı; o kod komutun sorusudur
      (karar 12: Z'li ve Z'siz köşe bir nesnede birleşirken komut sorar). Karışık liste ise telin bozukluğudur, sorulacak
      bir seçim yoktur.
    - **Eski alanlar** (`zs`, `za`, `zb`, noktanın ve çoklu noktanın ayrı `z`'si) okunur, noktalara çevrilir, yazılmaz.
      Aynı listenin Z'si iki yoldan verilirse (noktada `z`, yanında eski alan) reddedilir: “Bir noktanın kotu iki kez
      verildi…”.
    - **`null`:** Z'li listede Z'siz noktadır. Düzenlemenin geometrisinde (`EntityGeometry`) noktalarda hiç `z` yoksa
      Z'ler korunur (karar 11'in “yok = koru”su); hepsi `null`'sa Z yoktur.
    - **Karar 6 yazımda:** köşe sayısını tutmayan Z'ler hiçbir yolun değildir; yol `z`'siz yazılır.
    - **Ölçünün `c`'si** listenin noktası değildir, Z taşımaz.
    - **Çekirdeğin JSON'u** (`kentos-geometry-core`, `entity/z_json.rs`) aynı kuralla okur ve yazar. Delik ve parçanın
      Z'si önceden çekirdeğin JSON'unda düşüyordu; artık korunur.
    - **Kapsam.** Çizim nesneleri (`Entity`), düzenlemenin geometrisi (`EntityGeometry`) ve çekirdeğin onlara ait JSON'u.
      Komut parametreleri kendi biçimlerini korur: `PointCreate.z`, eğim ölçüsünün `za` ve `zb`'si, Kot ver'in `z`'si,
      ölçme noktaları. Bunlar çizimin noktası değil, komutun girdisidir.
    - **Python SDK'sı.** Tipli katman (`kentos.cad`) eski alanları sözleşme gibi okur, noktalara çevirir, iki kez verilen
      kotu `DecodeError` ile reddeder (`_runtime._old_zs`; üreteç `scripts/python/sdk.py`'nin `OLD_ZS` tablosu). Önceden
      tanımadığı alanı sessizce bırakırdı: eski JSON'dan okunan nesne Z'sini yitirirdi. Köşe sayısını tutmayan eski
      `zs` çizimin nesnesinde karar 6'yla bırakılır (yol XY'dir). Düzenlemenin geometrisinde (`EntityGeometry`,
      parçaları ve delikleriyle) `DecodeError`'la reddedilir: komut onu `invalid_elevations` ile reddeder, noktalar o
      sayıyı tutamaz, bırakmak nesneyi söylemeden düzlemde yazardı. Tipli katman o adımı kuramaz; ortak durumların
      sınaması girdiyi olduğu gibi yollar ve komutun yanıtını karşılaştırır (`test_command_cases.py`, `untyped`).
    - **Şema eskisi gibidir.** Düzenleme geometrisinin noktası Z taşıyan türleri (nokta, çizgi, yol, alan, ölçü) kendi
      yazıcısıyla yazılır; serde onun yanında alanın `skip_serializing_if`'ini kabul etmez. Bayrak ve liste alanları
      (`closed`, `mask`, `breaks`) şemada `default` ile isteğe bağlı kalır, değeri şemadan çıkarılır (`no_default`).
      Değer şemada kalsaydı tipli istemci alanı her çağrıda yazardı: iki ortak durumun (`cad.arch.escapes`) girdisi
      bu yüzden değişti, düzeltildi.
    - **Saklanan metinler eski biçimde kalır** (`kentos_contracts::zs_beside`). İçerikten türetilip saklanan değerler
      Z'ler noktaya girince değişirdi. Bunlar Z'leri yerlerinin yanında, eski alanlarıyla ve eski sırayla yazar:
      - v1 çiziminin kanonik metni ve ondan türeyen kalıcı kimlikler ([ADR 0014](0014-persistent-entity-identity.md)).
        v1 dosyası, Z'si hangi biçimde verilirse verilsin, aynı kimlikleri alır.
      - Bağlı katmanın özeti (`essence`, `layer_digest`), satır ve şekil özetleri.
      - Topoloji bulgusunun geometri özeti; nesne ve blok damgaları ([ADR 0253](0253-command-protocol.md) §2).
      - Yol çizimlerinin kaynak damgaları; türetme, görünüş ve pafta bağımlılık özetleri; blok yükseltmesinin kimlikleri.
      - Nesne özeti (`kentos.object-digest/1`, [ADR 1320](1320-sheet-sources-and-update-publication.md) §2) ve paftanın
        parça özetleri: yayının ve atlasın kaydettiği özetler eski yayınla karşılaştırılır.
      - Harita işinin onayı: nesnelerin parça özetleri ([ADR 3280](3280-map-work-changed-object-parts.md)) ve onaylanan
        değerlerin metni ([ADR 3680](3680-map-work-approved-values.md)); onaydan sonra Z'si değişmeyen nesne
        değişmiş sayılmaz.

      Yazılıp yeniden okunan biçimler (dosya, sunucu, Python, MCP, eklenti) yeni biçimdedir; yalnız özeti ve kimliği
      kalıcı olan metinler kipi açar. Yayın planının bir oturumluk belge damgası (`document_pin`) kipsizdir: önizleme
      ile yayın aynı sürümde karşılaştırılır.

      Kip yalnız açıldığı iş parçacığında, verilen işin süresince açıktır; çıkışta, panikte de, eski hâline döner. Paralel
      hesaplayan özet (katman özeti) kipi her iş parçacığında kendisi açar: `essence` onu sarar.
    - **Bulut birleştirmesi** ([ADR 0553](0553-field-merge-groups-and-layers.md) §4) noktanın yerini ve Z'sini eskisi gibi ayrı alan
      sayar (`p.z`, `a.z`, `b.z`, `pts.z`). Biri noktayı taşırken öbürü Z verirse ikisi de kazanır. Z'siz nokta alansız
      sayılır, birleşen liste kuralla yeniden yazılır. Bir yanın köşeleri öbür yanın Z'leriyle sayıca tutmazsa `pts` ve
      `pts.z` çatışmadır. Ortak durumlar `entity_merge_cases.py`'dedir (50 durum, 12'si Z'li).
    - **Saklanan çıktılar.** Ortak durumların girdileri ve cevapları aynı kuralla yeni biçime çevrildi; değerler değişmedi.
      Bu bir biçim taşımasıdır, hataya göre yenileme değildir (CLAUDE.md §23.4). Üreteçler çıktılarını
      `scripts/fixtures/xyz_wire.py`'den (`wire`) geçirir. Başka bir fikstürü girdi olarak okuyan üreteç onu
      `unwire` ile okur: başvuruların hesabı Z'yi yerin yanında okur. Taşınan her dosya, üretecinin yeni çıktısıyla
      bayt bayt aynıdır (`--check`). Kalanlar eski biçimdedir:
      - kayıtlı v1 örneği (`fixtures/document/v1/sample.json`) ve v1 kimliklerinin kanonik metinleri;
      - `.kcad` v1 dosyaları;
      - `.kcad` v2'nin başvuru JSON'ları (bağımsız ikili kodlayıcının girdisi; v2'nin kendi şeması vardır). Kodlayıcı
        (`kcad_v2_reference.py`) nesneyi `xyz_wire.unwire` ile okur, iki biçimi de kodlar;
      - Karar 6'nın nesneleri (Z sayısı köşe sayısını tutmaz): sözleşme onları zaten Z'siz okur, durum eski alanı
        okumanın kendisini sınar;
      - adımın girdisi eski alanı `nonFinite` ile sonsuza çeviren durumlar: sınanan, eski alanın okunuşudur;
      - noktası `{x, y}` olmayan girdiler (örneğin `[x, y]` dizisi): sözleşmenin noktası değildir;
      - çekirdeğin donmuş çağrı durumlarının girdileri (`fixtures/geometry/v1/calls-*.json`, `args`): çekirdeğin eski
        alanları okuyuşu sınanır. Beklenen çıktılar yeni biçimdedir: üç Z'li noktanın Z'si noktasındadır.
    - **Beklenen alanlar** (`expect.fields`, [ADR 0257](0257-dxf-file-unit-and-import-command.md), çalıştırıcıların ekleri). Durum bir noktayı bütün
      adlandırınca nokta `z`'siyle karşılaştırılır. Noktasını adlandırmadan Z adlandıran eski beklenti (`z`, `za`,
      `zb`, `zs`) noktanın adıyla yazılır: `p.z`, `a.z`, `b.z` (noktanın Z'si, Z'siz noktada `null`) ve `pts.z`
      (köşe başına bir Z; hiçbir köşede Z yoksa `null`). Koşucular (`tests/all/fixtures/mod.rs` ve
      `python/tests/test_command_cases.py`, ikisinde de `field_of`) bu adları nesnenin noktalarından okur.
    - **Raster noktaları** (`kentos-raster`, `points::Source`) nesneyi sözleşmenin kuralıyla okur: noktanın `z`'si,
      eski alanlar ve karışık listenin reddi. Önceden yalnız `zs`'yi okur, noktadaki `z`'yi sessizce bırakırdı.
    - **Uyumluluk.** Eski KentOS sürümleri noktanın `z`'sini tanımaz, okurken bırakır. Masaüstü, sunucu ve SDK birlikte
      güncellenir. `.kcad` v2 etkilenmez.
17. **Kartın yanıtı soranın işini bitirir; Z'siz nesne bağlı noktanın Z'sini almaz** (GM-24'ün ardı, karar 12).
    Karar 12'nin sorusu araçların, pencerelerin ve nokta düzenleyicinin akışına bağlanınca üç boşluk görüldü:
    - **Soran, kendi yazısından sonraki gibi sürer.** Kart çağrıyı kayıt üzerinden yeniden çalıştırınca soran araç
      yazının olduğunu bilmiyordu: Biçim değiştir'in hattı ve Topolojik temizliğin açık hâli kalıyor, Enter yazıyı
      ikinci kez deniyordu. Artık soruyu kimin sorduğu tutulur (`shell/mixed_notice.rs`):
      - Aracın olayında sorulduysa (`with_tool`, aynı çalıştırma: `Session::runs`) yanıt yazınca araç
        `Tool::answered`'ı alır. Öntanımlı olarak araç biter, kendi yazısından sonra bittiği gibi (Topolojik
        temizlik). Seçimle hemen yazan araç (Parçaları birleştir, Birleşim) soruda zaten bitmiştir: taslağı yoktur,
        seçim Kapat için kalır. Yol aracı (Biçim değiştir, Sürdür, Bitişik alan) kendi yazısından sonraki gibi baştan
        başlar: biçimi değişen nesne bir sonraki hat için seçili kalır, Sürdür yeniden nesne seçtirir.
      - Açık pencerenin düğmesiyle sorulduysa (örneğin Taşınma raporu) yanıt yazınca pencere kapanır.
      - Panelden, komut satırından, Python'dan ya da MCP'den sorulduysa bitecek bir şey yoktur.
      - Kapat hiçbir şey yazmaz; aracın taslağı ve pencere düzeltilmek üzere kalır.
    - **`work` ne verdiğini söyler.** “Biçim değiştir: Z'siz köşeler çalışma kotunu (0.000 m) aldı.” Adımın adı geri
      alma adımınınkidir, kot çizimin uzunluk biçimiyledir. `drop`'un uyarısı ne yaptığını zaten söyler.
    - **Pencere açıkken kart pencerenin üstündedir.** Kart çizim alanındaydı; kalıcı pencerenin karartılmış arkasının
      altında kalıyordu. Ona basmak pencereyi kapatıyordu, kartın düğmesine ikinci basış gerekiyordu. Pencere açıkken
      kart pencerenin üstünde, pencerenin en üstünde ortalanır ve basış kartta kalır (`opaque`).
    - **Bağlı çizgiler izler, Z'siz nesneye Z getirmez.** Nokta düzenleyicinin (hücre ve toplu düzenleme) ve Ağ
      dengelemesinin Kot ağının bağlı çizgileri noktanın Z'sini alır ([ADR 0153](0153-point-editor.md) §3). Z'siz
      parselin tek köşesine Z vermek nesneyi karıştırır ve her Z düzenlemesinde kartı açardı; `work` öbür köşelere
      çalışma kotunu verirdi, o da düzlemdeki parselde anlamsızdır. Artık Z yalnız Z'si olan nesneye gelir. Z'siz nesne
      düzlemdedir (karar 11), köşesi noktanın yalnız yerini izler (`ops::point_editor::follow_point`). Z'li nesnede Z
      kaldırılırsa nesne karışır ve karar 12'nin sorusu sorulur.
      - Ortak durumlar: `point_editor_cases.py`'nin “kotsuz yol kot alır”ı “kotsuz yol düzlemde kalır” oldu.
        “Kotsuz yol yerini izler, düzlemde kalır” ve “kotlu yolun kotsuz köşesi kot alır” eklendi, her biri TM
        koordinatlarında da.
      - `point_edit_cases.py`'de kilitli katmandaki çizgi Z'siz olduğundan Z düzenlemesi artık onu değiştirmez; durum
        “bağlı çizgi kilitli katmanda ama düzlemde: kot yazılır, çizgi düzlemde kalır” oldu. Kilidin Z'de de
        reddettiğini, kilitli katmana eklenen Z'li çizgi (12) ve noktası (11) sınar.
      - `survey_adjust_command_cases.py` aynı kuralı yazar; durumları değişmedi (Kot ağının çizgisi Z'lidir).
    - **Sınamalar.** İzler: `reshape` (cep, `work`, araç parseli tutar), `topology` (iki uç Z'li noktaya, `work`, araç
      kapanır), `usage-line-parts` (Z'li çizgi ile Z'siz çoklu çizgi: araç soruda biter, seçim kalır; `work`), `continue` (`work`,
      `drop`). Masaüstü: Taşınma raporu (pencere kapanır), Kot ver'in tek ucu, orta tutamaç, `work`'ün iletisi ve
      pencerenin üstündeki kart (`mixed_notice_tests.rs`; resim `03-pencere-ustunde`). Etkileşim: Toplu alan'ın
      çerçevesi Z'li, ara çizgileri Z'siz parselleri soru ve `work`.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol (CAD), Mimari | var | kart dört modülde aynıdır; soran araç ya da pencere hangi modülde açıksa orada biter |
      | MCP, Python, eklenti, yapay zekâ ajanı | yok | kanal soruyu `mixedDimensions`'la kendisi yeniden çağırır; bitecek araç ya da pencere yoktur |
      | Bağlı çizgilerin kuralı | hepsi | çekirdeğin işlemidir (`follow_point`): nokta düzenleyici ve `cad.survey.adjust` her kanalda aynı yazar |
18. **Daire, yay, elips, yazı, tarama, blok yerleştirme, kılavuz, tablo ve resim kendi düzleminin Z'sini taşır:
    çekirdek** (GM-27'nin ilk dilimi, §2).
    - **Gösterim.** Dokuz tür `z: Option<f64>` taşır (`kentos-geometry-core`, `Shape`): nesnenin yattığı yatay düzlemin
      Z'si. Yoksa nesne XY'dir. Z nesnenindir, noktasının değil. Merkez, yerleştirme noktası, köşeler ve sınır aynı
      düzlemdedir. Z noktaya yazılsaydı kılavuzun ve taramanın her noktası aynı Z'yi ayrı ayrı taşırdı, değerler
      birbirinden ayrılabilirdi. Düzlemin Z'sini `Shape::plane_z` verir. Çekirdeğin JSON'u `z`'yi okur ve yazar. Önceden
      tanımadığı bir alandı, nesnenin öbür alanları arasında olduğu gibi taşınırdı.
    - **Dönüşümler düzlem Z'sini korur.** Taşı, döndür, aynala, ölçekle, Vektör oturtma, tutamaç ve Esnet için
      geçerlidir. Ölçek Z'yi ölçeklemez (karar 3).
    - **Kesilen parça kaynağın düzlemindedir.** Kır, Buda, Uzat, Uzat-kısalt, Ötele ve Patlat'ın parçaları ile köşe
      yuvarlamanın budadığı yay kaynağın Z'sini alır (`Shape::put_in_plane`, `Cut::in_plane`, `Geometry::in_plane`):
      - düzlem türü (yay, elips, yazı, tarama) Z'yi kendi `z`'si yapar;
      - çizgi, nokta, spline ve Z'siz yol onu her köşesinde alır;
      - Z'si olan parça kendi Z'sini korur.
    - **Birleştir yayları yalnız aynı düzlemdeyse birleştirir.** Aynı düzlemdeki yaylar tek yay ya da daire olur. Ayrı
      Z'lerdeki yaylar yol olarak kalır: eşlenen iki ucun ikisi de Z'sini korur, aralarında düşey bir kenar olur (§3).
    - **Çizimi temizle'nin tekrarı aynı düzlemi de ister** (çekirdeğin `cleanupFindings`'i, `ops::split`). Başka Z'deki
      daire, yay ya da yazı tekrar sayılmaz, silinmez.
      - Aynı işte bir kusur da düzeldi (ayrı commit, önce kırmızı sınamayla). Aynı karşılaştırma çizginin uçlarına, yolun,
        deliğin ve parçanın köşelerine, spline'a ve noktaya düzlemde bakıyordu. Bu yüzden aynı yerde başka Z'deki
        çizgi tekrar sayılıyordu. Noktada Z'siz ile Z'si 0 olan da aynı sayılıyordu.
      - Artık Z'ler de 10⁻⁹ m içinde karşılaştırılır. Z'li nesne ile Z'siz nesne iki ayrı nesnedir.
      - Uygulamanın komutu (`cad.entities.cleanup`) Z'lere zaten bakıyordu.
    - **Bu okuyucular bilerek düzlemde karşılaştırır.** Tekrar tanıma (`ops::repeats`, CAD-ADV-07) ve Veri karşılaştır
      (`ops::compare`) düzlemdeki deseni arar. Noktanın ve çizginin Z'sine de bugün bakmazlar.
    - **Bunlar Z'siz yazar.** Mimari'nin sembol geometrisi (duvar, kapı, pencere, merdiven, çatı, kiriş, mahal, etiket,
      görünüş işareti) Z'sini türetir (§2). Çekirdeğin paketi (`store::pack`) düzlem işlerinindir. Ölçünün ve
      köşe yuvarlamanın yeni yayının parçaları GM-27'nin ikinci kısmına kalır (yayınki karar 19'la, ölçününki karar
      26'yla geldi).
    - **İlk dilimde sözleşme değişmedi.** Köprüler (sahne sorgusu, biçimlerin bloğu, sunucunun CAD izdüşümü)
      sözleşmeden çekirdeğe `z: None` yazıyor, çekirdekten sözleşmeye düzlem Z'sini bırakıyordu: sözleşmede alan yoktu,
      hiçbir nesne Z'siyle gelmezdi. İkinci dilim üçünü birlikte getirdi (aşağıda “Sözleşme, `.kcad` ve köprüler”).
    - **Sınamalar** (`tests/all/plane_z.rs`). Hepsi TM koordinatında, Z 1043,25 ile koşar:
      - dokuz türün JSON'u;
      - dört dönüşüm;
      - Kır, Buda, Ötele ve Patlat'ın parçaları;
      - Birleştir'in yayları;
      - tekrar.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol (CAD), Mimari | var | çekirdeğin işlemleridir, dört modülde aynıdır. Mimari'nin yapı öğeleri Z'yi türetir; düzlem Z'si çizim nesnelerinindir |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | aynı komutlar çekirdeği çağırır, kanal kendi hesabını yazmaz. Düzlem Z'si tele sözleşmeyle girer (ikinci dilim) |
    - **Sözleşme, `.kcad` ve köprüler** (GM-27'nin ikinci dilimi, 4 Aralık 2026; §5).
      - **Sözleşme.** Dokuz türün nesnesi ve düzenlemenin geometrisi (`EntityGeometry`) `z` taşır: düzlemin Z'si, sonlu
        bir sayı. Yoksa yazılmaz, nesne XY'dir. Spline'ın noktaları, NURBS'ün denetim noktaları (`ctrl`) ve uydurma
        noktaları (`fit`) karar 16'nın listeleridir (`{x, y, z?}`; tel `entity/curve_wire.rs`).
        - Eski biçim (Z'ler noktaların yanında: `zs`, `fitZs`) okunur ve noktalara çevrilir. Değişmeden kalması gereken
          metin onu yine yazar (`zs_beside`).
        - `fit`'siz `fitZs` okunmaz (`FIT_ZS_ALONE`: “Eğrinin uydurma noktası (fit) yok ama uydurma noktalarının
          kotları (fitZs) verildi…”). Komut onu `invalid_elevations` ile, `.fitZs` yolunda reddeder.
        - Z sayısı noktaları tutmayan ya da sonlu olmayan Z nesneyi bozar (`zs_problem`).
      - **Düzenlemenin kuralı** (karar 11'in sürmesi). Düzenlemenin geometrisinde `z` ya da eğrinin Z'si yoksa nesne
        düzlemdedir.
        - Nesnenin kendi noktalarını yerinde taşıyan düzenleme (tutamaç, Esnet, Özellikler, Ötele, kenar kaydırma)
          nesnenin düzlem Z'sini ve eğrinin Z'lerini korur (`arch/elevation.rs`, `keep`). Spline'ınkiler nokta sayısı
          aynıyken kalır. NURBS'ün denetim ve uydurma noktalarınınkiler ayrı ayrı, sayıları aynıyken kalır.
        - Koruyamayan düzenleme `elevation_lost` uyarısı verir; hiçbir iş Z'yi söylemeden bırakmaz. Z'li blok
          yerleştirmenin Patlat'ı GM-27b'ye kadar bu uyarıyı veriyordu; karar 19 parçaları yerleştirmenin düzlemine
          koyar.
      - **Karışım ve eksik kot.** `Entity::mixes_z` spline'ın noktalarını, NURBS'ün denetim noktalarını ve Z'si verilmiş
        uydurma noktalarını sayar. Çizim denetiminin `missing_z` bulgusu bu yüzden eksik kotlu spline'ı ve NURBS'ü de
        listeler. Kot ver bu türlerde karar 20'yle çalışır.
      - **`.kcad`.** Zorunlu uzantı `kentos.xyz` (belirtim §3.6.1): dokuz türün `z`'si, spline'ın `zs`'i, NURBS'ün `zs`'i
        ve `fitZs`'i.
        - Yazıcı adı yalnız bir nesne bu alanlardan birini yazarken başlığa koyar. Z'siz çizim uzantısız kalır, eski
          sürümler onu açar.
        - Ad yokken bu alanlar bilinmeyen alandır; ad varken de çizginin `z`'si öyledir.
        - Kaydın doğrulaması (sütunlar, `first_difference`) düzlem Z'sini ve eğrinin Z'lerini de karşılaştırır.
        - Python okuyucusu (`tools/kcad/kcad.py`) aynı kuralla okur. Örnek `xyz.kcad` ile altı bozuk dosyayı bağımsız
          başvuru (`scripts/fixtures/kcad_v2_reference.py`) yazar; Rust yazıcısı aynı baytları verir.
      - **Köprüler.** Sahne sorgusu, biçimlerin bloğu, çizim motorunun sahnesi ve sunucunun resim köprüsü düzlem Z'sini
        ve eğrinin Z'lerini iki yönde taşır.
        - Biçimlerin blok köprüsü çekirdekten sözleşmeye çizginin uçlarının, yolun, deliğin ve parçanın Z'sini de artık
          bırakmaz. Bu yön Mimari nesnesinin parçalarınındır; parçalar Z'siz olduğu için bugünkü sonuç değişmez.
        - Nesneye geri yazımda (`with_shape`) işlemin vermediği düzlem Z'si nesnenin kendisininki kalır (çizginin
          kuralı).
      - **Bu dilimde Z'siz kalanlar.**
        - DXF ve NCZ okuyucularının bu türleri (GM-29).
        - Mimari'nin sembol geometrisi ve dolapları: Z'yi türetir.
        - Sunucunun CAD izdüşümü (GM-31).
        - Dizinin örneksiz kurulan öğesi; örnekli öğe örneğin Z'sini alır.
        - GM-27b'nin listesi plandadır.
      - **Yapılan nesne kaynağın düzlemindedir.** Taramanın sınırını yeniden oluştur sınırın nesnelerini (alan, delik,
        çoklu çizgi, elips, NURBS) taramanın Z'sinde kurar. Karolu taramanın DXF'e yazılan sınırı ve karoların
        yerleştirmeleri de taramanın düzlemindedir (`hatch_tiles_export.rs`).
      - **Çizimi temizle düzlem Z'sine bakar** (`cad.entities.cleanup`): başka Z'deki daire ve yay tekrar sayılmaz,
        Z'siz ile Z'li ayrı nesnedir; aynı düzlemdekilerin Z'si de toleransla karşılaştırılır. Çekirdeğin bulgusu ilk
        dilimde böyleydi. Komutun kendi karşılaştırması daireyi ve yayı düzlemde karşılaştırıyordu; sözleşme Z'yi
        getirince başka Z'deki daireyi silerdi. İki yeni ortak durum düzeltmeden önce kırmızıydı.
      - **Sınamalar.**
        - Sözleşme: `tests/all/plane_z_wire.rs`. Dokuz türün `z`'si; eğrinin Z'leri noktalarda; eski biçimin yanında
          yazımı; karışık liste, iki kez verilen kot, `fit`'siz `fitZs`; sayı ve sonluluk. Nesneler `xyz.json`'dandır.
        - `.kcad`: `xyz.kcad`'ın okunuşu, Rust yazıcısının Python başvurusuyla aynı baytları, altı bozuk dosya,
          sütunların düzlem Z'si ve eğri Z'leri (`columns/tests.rs`).
        - Köprüler: biçimlerin bloğu her türü Z'leriyle gidip getirir (`blocks.rs`). Sahne sorgusu düzenlemenin
          geometrisini Z'leriyle nesneye yazar; çekirdeğin düzlemde bıraktığı şekil nesnenin Z'sini korur, verdiği Z
          yazılır (`geometry.rs`).
        - Uygulama: `tests/all/xyz_planes.rs` (tutamaç, taşıma, Özellikler, eğri düzenleme, `elevation_lost`, `fit`'siz
          `fitZs`); Çizimi temizle'nin iki yeni ortak durumu; taramanın sınırı (`hatches_edit.rs`); karolu taramanın
          DXF'i (`hatch_tiles_export.rs`); kodda kurulan `fit`'siz `fitZs` (`edit/geometry_checks.rs`).
        - Python: `python/tests/test_old_zs.py`.
        - Her yeni sınamanın yakaladığı denendi: korunan kod 17 yerde (sözleşme, `.kcad`, köprüler, düzenleme kuralı,
          tarama) ve Python'un çevirisi birer kez bozuldu, her seferinde sınama kırmızıya döndü.
      - **Modüller ve kanallar.**

        | | Var / yok | Gerekçe |
        |---|---|---|
        | CBS, Harita, Yol (CAD), Mimari | var | sözleşme ve `.kcad` her modülündür. Mimari'nin yapı öğeleri Z'yi türetir; düzlem Z'si çizim nesnelerinindir |
        | MCP, Python, eklenti, yapay zekâ ajanı | var | sözleşmenin teliyle okur ve yazar; aynı komutlar aynı kuralı uygular. Python'un tipli katmanı eski `zs`'i ve `fitZs`'i okur (`_runtime._old_zs`) |
19. **İşlemin koyduğu nesne kaynağın o yerdeki Z'sindedir** (GM-27b'nin birinci kısmı, 4 Aralık 2026; §3, karar 18).
    - **Böl ve Ölç** (`cad.entities.divide`). Konan nokta ve blok yerleştirmesi nesnenin o yerdeki Z'sini alır
      (çekirdeğin `DivisionPlace::z`'si, `path::z_at_s`).
      - Çizgide ve yolda Z her kenarda, kenarın iki ucunun Z'si arasında uzunlukla doğrusaldır (§3). Köşeye düşen yer
        köşenin kendi Z'sini alır. Kapalı yolun kapanan kenarı son köşeden ilk köşeyedir.
      - Yay, daire ve elips düzlemindedir; her yer düzlemin Z'sini alır. Çekirdeğin `path::rise_of`'u bu üç türe düz
        kot (`Rise::Level`) verir. Kesim çizgisi olarak kenarlarının Z'si de budur (`areas::line_source`).
      - Z'siz nesnenin yerleri Z'sizdir. Ucunun biri Z'siz kenardaki yer de Z'siz kalır; Z uydurulmaz (§6). Nesnenin
        Z'si varken Z'siz kalan yer olursa Böl `missing_z` uyarısıyla kaç yer olduğunu söyler (yolu `uid`). Bu kod
        bundan sonra hem ret hem uyarıdır (`FailedOrWarning`).
      - Spline ve NURBS boyunca Z karar 21'le geldi. O güne kadar Z'li eğrinin yerleri Z'siz konuyor, Böl bunu
        `elevation_lost` ile söylüyordu.
      - Ortak durumlar: `cad.entities.divide.z.json`'ın 23 durumu (`scripts/fixtures/divide_z_cases.py`, kesirlerle;
        TM koordinatında, Z 1043,25 dolayında): parça ve aralık, sondan ölçme, uçlar, blok, yaylı kenar, kapalı yol,
        köşesi Z'siz yol. Yay, daire, elips ve yaylı kenar durumları 10⁻⁸ m içinde karşılaştırılır: 4,4·10⁶ m'de çift
        duyarlıklı sayının basamağı 10⁻⁹ m'dir, yer de bir kosinüsten ve birkaç işlemden geçer. Eğri durumları yalnız
        Z'yi ve uyarıyı adlandırıyordu; karar 21 onları eğrinin üstündeki yerleriyle yeniden yazdı.
    - **Alanlar.** Daire ve tam elips alan olarak düzleminin Z'sindedir (`areas::area_of_entity`). Alan işlemleri,
      Alan oluştur ve Tara'nın bölgesi bu Z'yi taşır. Z'li daire Z'siz alanla birleşirse komut sorar (karar 12).
    - **Köşe yuvarlama.** Yeni yay, iki kenarın yayın uçlarındaki Z'si aynıysa o düzlemdedir (`fillet_curves::level`).
      Bu iki çizgide, Tüm köşeleri yuvarla'da, çizgiyle yay ya da daire arasında ve iki yay arasında aynıdır; Kırp'sız
      eklenen yay da böyledir.
      - “Aynı” bir nanometre içindedir (`tol::SAME_PLACE`). İki kenar boyunca ayrı hesaplanan iki Z, yuvarlamaları
        kadar ayrılabilir; yay ilk kenarın Z'sini alır.
      - Z'ler farklıysa yay tek düzlemde olamaz. Yay Z'siz yazılır, kaynağın Z'si olduğu için `elevation_lost` bunu
        söyler (karar 11).
      - Pah'ın çizgisi uçlarının Z'sini zaten alıyordu.
    - **Blok Patlat.** Yerleştirmenin Z'si parçalara geçer (`Blocks::explode`).
      - Z'siz parça yerleştirmenin düzlemine konur (`Shape::put_in_plane`). Bu artık NURBS'ü, çok parçalı yolu ve
        çoklu noktayı da kapsar.
      - Z'li parçanın her Z'sine yerleştirmenin Z'si eklenir (`Shape::raise_z`): tanımın Z'si taban noktasına göredir.
        Ölçek Z'yi ölçeklemez (karar 3). Eksik Z eksik kalır.
      - İç yerleştirme de böyledir: kendi Z'si varsa ona eklenir, yoksa yerleştirmeninkini alır. Özniteliklerin
        yazıları da yerleştirmenin düzlemindedir.
      - Yerleştirmenin Z'si yoksa parçalar kendi Z'lerini korur. Düzlem alamayan tür (Z'siz ölçü, yardımcı çizgi,
        ışın) Z'siz kalır ve `elevation_lost` onu sayar.
      - Z'li ölçü yerleştirmenin Z'siyle yükselir ve kayıp sayılmaz. 4 Aralık 2026'ya kadar düzenlemenin yazım
        denetimi (`edit::written`) ölçünün geometrisindeki Z'leri görmüyor, yükselen ölçüyü de “kotu korunmadı” diye
        sayıyordu. Düzeltme ayrı commit'tir; sınaması (`xyz_made.rs`, Z'li ve Z'siz iki ölçülü blok) düzeltmeden önce
        kırmızıydı (“2 nesnenin kotu…”, beklenen 1).
      - Karar 12'deki “Z'li yerleştirmeyle Z'siz tanım nesnesinin karışımı” böyle kapanır: Z'siz tanım nesnesi
        yerleştirmenin düzlemindedir, sorulmaz.
    - **Tara.** Bölgenin sınırının bütün köşeleri (dış halka ve delikler) aynı Z'deyse tarama o düzlemdedir, değilse
      Z'sizdir. Tarama dolgudur, eğik düzlemi yoktur; uyarı verilmez.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | Böl, Ölç, alan işlemleri, köşe yuvarlama, Patlat ve Tara üç modülde aynı çekirdeği çağırır |
      | CBS | var, Tara yok | Böl, Ölç, alan işlemleri, köşe yuvarlama ve Patlat aynıdır. CBS'de Tara yoktur: alanı katmanın sembolü doldurur |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | aynı komutlar aynı çekirdeği çağırır; Z'yi kanal hesaplamaz |
20. **Kot ver düzlemdeki türlere ve eğrilere** (GM-27b'nin ikinci kısmı, 4 Aralık 2026; karar 13, 18, 19).
    - **Kot alan türler** (`elevation::takes`).
      - Nokta, çizgi, çoklu çizgi ve alan köşelerinde.
      - Spline noktalarında; NURBS denetim ve uydurma noktalarında.
      - Dokuz düzlem türü (daire, yay, elips, yazı, tarama, blok yerleştirme, kılavuz, tablo, resim) düzleminde.
      - Kot almayanlar: ölçü (Z'leri kendi değeridir: eğim ve kot işareti), yardımcı çizgi, ışın, raster, nokta
        bulutu, Mimari'nin yapı öğeleri (Z'leri kattan gelir) ve kayıt. Seçimde yalnız bunlar varsa komut `not_a_path`
        ile reddeder. İleti kot almayanları ve seçilecekleri sayar (`NONE_TAKES`). Araç onları ayrı satırda sayar.
    - **Biçimler.**
      - Sabit: düzlemin Z'si o değer olur. Eğrinin her noktası, NURBS'ün uydurma noktaları da, o değeri alır. 0 bir
        Z'dir, Z'sizlik değil.
      - Artır: Z'si olan düzlem ve nokta farkı alır, Z'siz olan Z'siz kalır. Hiçbirinde Z yoksa `no_elevation`: ileti
        artık “köşe” demez ve çözümü söyler (“Önce Sabit ile kot verin.”, `NOTHING_TO_RAISE`).
      - Kotu kaldır: düzlemin ve eğrinin bütün Z'leri kalkar.
      - Yol boyunca doldur: düzlem türünde eksik kot olmaz. Eğrinin eksik Z'si eğri boyunca doldurulacaktı; bu, eğri
        boyunca Z'nin tanımıyla (karar 21) karar 22'de geldi. O güne kadar eksik kotlu eğri `elevation_unfilled` ile
        söyleniyordu. NURBS'ün uydurma noktaları yalnız Z'leri varken sayılır, çizim denetimi gibi (`without_z`).
        Doldurulacak yalnız eğri varsa `nothing_to_fill` reddeder; ileti nedenini ve Sabit'i söyler.
    - **Yazım.** `cad.shapes.edit`'in `elevation` işi `cad.entities.edit`'in `elevation` işlemiyle yazar, tek adım “Kot
      ver”. Bu işlemin geometrisi nesnenin bütün Z'leridir. Düzlem türünün Z'siz geometrisi de olduğu gibi yazılır:
      Kotu kaldır'da korunmayan kot yoktur, `elevation_lost` denmez (`resolved.rs`). Karar 11'in kuralı Z'siz
      gönderilen öbür geometriler içindir.
    - **Okuma ve arayüz.**
      - Öznitelikler'in Kot satırı bu türlerde de vardır: tek nesnede düzlem türünün merkezinden ya da konumundan
        sonra, eğride nokta sayısından sonra; birden çok nesnede ortak satır. Hücreye yazılan değer Sabit'tir, boş
        hücre Kotu kaldır.
      - Tutamacın etiketi düzlem türünde düzlemin Z'sini, eğride noktanın Z'sini söyler.
      - Koordinat oku ve kot ölçüsü düzlem türünün üstündeki yerde düzlemin Z'sini, eğrinin noktasında onun Z'sini
        okur. Blok yerleştirmede yalnız taban noktasında okur: parçaların kendi Z'leri yerleştirmeninkiyle yükselir
        (karar 19).
      - Şerit: daire ve elips (Alan sekmesi) ile eğriler (Çizgi sekmesi) Kot ver'i zaten taşıyordu. Yazının, kılavuzun,
        taramanın, bloğun, tablonun ve resmin sekmesinde Kot ver Düzenle grubunun köşesindedir: bu türlerde seyrek
        kullanılır. Yalnız kot almayan nesneler seçiliyken Kot ver kapalıdır, nedeni “…çizgi, alan, nokta, eğri,
        daire, yazı ya da blok seçin.”
    - **Ortak durumlar.** `scripts/fixtures/elevation_kinds_cases.py`, KentOS kodu olmadan,
      `cad.shapes.edit.kinds.json`'a 24 durum yazar:
      - dokuz düzlem türü ve iki eğri türü üç biçimle; 0 Z;
      - kot almayanların sayılması ve reddi; kilitli katman; sonsuz kot;
      - eğrinin doldurulmayan kotu (NURBS'ün Z'siz uydurma noktaları sayılmaz); plan;
      - dosyayla gidiş-dönüş (`.kcad`).
      - `shape_edits_cases.py`'nin yazı ve daire durumları ile `elevation_fill_cases.py`'nin yazı durumu yeni kurala
        geçti. Üreticilerin ortak teli (`xyz_wire.py`) düzlem türünün beklenen `z`'sini noktaya taşımaz.
    - **Sınamalar.**
      - Araç katmanı: `elevation.rs`'in birim sınamaları (daire kot alır, yardımcı çizgi almaz; Z düzlem türünün her
        yerinde, eğrinin noktasında, bloğun yalnız taban noktasında okunur) ve `tests/all/elevating.rs` (dairenin
        düzlemi ve spline'ın noktaları Sabit, Artır ve Kotu kaldır'la; kot almayanın ayrı satırda sayılması; yalnız kot
        almayan seçiliyken ret).
      - Masaüstü: Öznitelikler'in Kot satırı ve birden çok nesnenin ortak satırı (`properties/tests/elevations.rs`);
        şeridin Kot ver'i daire ve elipste açık, yalnız ölçü seçiliyken kapalı ve nedeni (`selection_fit_tests.rs`);
        aracın kot almayanları sayması (`elevation_tests.rs`).
      - Her yeni sınamanın yakaladığı denendi. Korunan kod yedi yerde birer kez bozuldu, her seferinde sınama
        kırmızıya döndü:
        - yazımın olduğu gibi geçmesi (ortak durumlar ve araç);
        - eğrinin kalan noktalarının sayımı ile NURBS'ün uydurma noktaları (ortak durumlar);
        - bloğun yalnız taban noktasında okunması ve panelin ortak sayımı (birim sınamaları, panel);
        - kot alan türler (birim sınamaları, şerit) ve Kot satırı (panel).
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | şeritte, Öznitelikler'in Kot satırında ve komut satırında (`KOTVER`) aynı komut |
      | CBS | var | çizim nesneleri (yazı; alınmış DXF'in dairesi, bloğu…) aynı Kot ver'i alır. Veri katmanının Z'si düzenleme oturumunundur |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | `cad.shapes.edit`'in `elevation` işi; doğrulama, ret ve uyarılar aynıdır. Kanal Z hesaplamaz |
21. **Spline ve NURBS eğrisi Z'sini boyunca taşır** (GM-27b'nin üçüncü kısmının ilk dilimi, 4 Aralık 2026; §3, karar
    16, 19).
    - **Kural.** Z'li eğri, planı Z'yle değişmeyen bir uzay eğrisidir. Z'siz ve düz kotlu eğri değişmez: kirişleri bit
      bit eskisidir, düz kotlunun her köşesi o kottadır.
      - **Spline** (`spline::catmull_rom_z`). Aralık planda olduğu gibi dört noktasından kurulur: merkezcil düğümler,
        noktaların plandaki uzaklığından. Z aynı düğümlerde, aynı adımlarla (Barry–Goldman) dört noktanın Z'sinden
        kurulur. Açık eğrinin uçtaki hayalî noktasının Z'si de yeri gibi yansıtılır.
      - **NURBS** (`Nurbs::point_z`). Z, denetim noktalarının Z'lerinin, yerleri gibi ağırlıklı ortalamasıdır:
        z(u) = Σ Nᵢ(u)·wᵢ·zᵢ / Σ Nᵢ(u)·wᵢ (homojen koordinatta de Boor). Planı, aynı ağırlıklarla düzlemdeki NURBS'tür.
      - **Kirişler** (`spline_outline_z`, `nurbs::outline_z`, `edges::curve_chords`). Eğriden en çok 0,1 mm
        (`CURVE_TOL`) ayrılır: parçanın bütün Z'leri biliniyorsa uzayda, değilse planda. Kirişin her köşesi eğrinin
        oradaki Z'sini taşır.
      - **Ölçüler planda kalır.** Uzunluk, aralık, sıklık ve sapma eğrinin planındadır (hesap düzlemdedir, §1). Z
        değişince plan ve uzunluk değişmez; Kot ver eğrinin planını kıpırdatmaz.
    - **Eksik Z** (§6: Z uydurulmaz).
      - Spline: dört noktasından birinin Z'si olmayan aralığın içi Z'sizdir. Uydurma noktaları kendi Z'lerini korur.
      - NURBS: Z'si olmayan bir denetim noktasının ağırlık taşıdığı (Nᵢ(u)·wᵢ ≠ 0) her yer Z'sizdir. Kıskaçlı uç
        yalnız uçtaki denetim noktasından ağırlık alır, onun Z'sindedir.
    - **Bu Z'yi alan işler.**
      - **Böl ve Ölç** (`cad.entities.divide`). Eğrinin üstündeki nokta ve blok eğrinin oradaki Z'sini alır.
        `elevation_lost` kalktı: Z'li eğrinin Z'siz kalan yerleri karar 19'un `missing_z` uyarısıyla sayılır. Katalogun
        özeti ve SDK'nın belgesi yeniden üretildi.
      - **Patlat.** Eğrinin kirişleri ve sıklıkla (`density`) kurulan çoklu çizgi Z'leri taşır: sıklığın her köşesi
        eğrinin oradaki Z'sindedir.
      - **Kapalı eğrinin alanı** (`areas::area_of_entity`). Kapalı spline ve NURBS'ün halkası kirişleridir, Z'leriyle.
        Alan işlemleri ve Alan oluştur bu Z'leri taşır. Tara'nın kuralı karar 19'undur: Z'leri ayrı sınırın taraması
        Z'sizdir.
      - **Ötele.** Eğrinin kopyası kirişlerinin ötelenmesidir. Her köşe kirişin karşılık gelen köşesinin Z'sini alır
        (karar 7).
      - **Kesim çizgisi** (`areas::line_source`). Eğrinin kenarları kirişlerinin Z'lerini taşır. Alan işlemlerinin
        kesişimi Z'sini buradan alır.
    - **Araştırma.**
      - DXF'in SPLINE nesnesi
        ([başvuru](https://help.autodesk.com/cloudhelp/2020/ENU/AutoCAD-DXF/files/GUID-E1F884F8-AA90-4864-A215-3182D47A9C74.htm),
        [ezdxf](https://ezdxf.readthedocs.io/en/stable/dxfentities/spline.html)): denetim noktaları (10/20/30) ve
        uydurma noktaları (11/21/31) 3B'dir; düğümler 40, ağırlıklar 41. Eğri bir uzay eğrisidir; Z de x ve y gibi
        aynı ağırlıklarla hesaplanır.
      - AutoCAD'in `SPLKNOTS`'ı
        ([belge](https://help.autodesk.com/cloudhelp/2022/ENU/AutoCAD-Core/files/GUID-134FD0A1-4396-4748-9FF4-C82B7BC24E28.htm))
        uydurma noktalarından kurulan eğrinin düğümlerini noktalar arasındaki uzaklıktan (Chord), onun karekökünden
        (Square root, merkezcil) ya da eşit (Uniform) verir. KentOS'un spline'ı uydurma noktalarından geçen merkezcil
        eğridir; düğümleri planın uzaklığındandır, Z planı değiştirmez.
      - Yuksel, Schaefer, Keyser (2011), “Parameterization and Applications of Catmull–Rom Curves”, Computer-Aided
        Design 43(7): 747–755. Merkezcil düğümlerle aralığın içinde sivri uç ve kendini kesme olmaz; nokta
        Barry–Goldman piramidiyle bulunur.
      - Piegl ve Tiller, The NURBS Book (2. baskı, 1997), A4.1: NURBS'ün noktası homojen koordinatta de Boor'la
        bulunur; her koordinat aynı ağırlıklarla hesaplanır.
    - **Ortak durumlar.** `divide_z_cases.py` KentOS kodu olmadan, mpmath'le 40 basamakta yedi eğri durumu yazar:
      - spline ve NURBS dört parçaya; NURBS 3 m aralıkla (Ölç); Z'siz spline;
      - inişli çıkışlı spline yedi parçaya, iki uçla;
      - son noktası Z'siz spline dokuz parçaya (üç yer `missing_z`); kapalı spline beş parçaya.

      Yer, eğrinin kendi planındaki uzunlukla bulunur (`mpmath.quad`, `findroot`). Çekirdek yeri kirişlerin üstünde
      alır, kirişler eğriden 0,1 mm içindedir; bu yüzden eğri durumları 0,2 mm içinde karşılaştırılır. Ölçülen en büyük
      fark planda 0,09 mm, Z'de 0,02 mm'dir. Eski üç eğri durumu (Z'siz yerler ve `elevation_lost`) yeni kurala geçti;
      dosya 27 durumdur.
    - **Sınamalar.**
      - Çekirdek: `tests/all/curve_z.rs`'in 12 sınaması. Bağımsız başvuru Barry–Goldman piramidi ve Cox–de Boor
        özyinelemesidir. Sınananlar: spline aralığının Z'si; Z'siz ve düz kotlu eğrinin kirişleri; kirişlerin uzaydaki
        toleransı (spline ve NURBS); eksik Z (spline aralığı, NURBS'ün ağırlık taşıyan Z'siz noktası); NURBS'ün
        ağırlıklı Z'si; Böl'ün yerleri; kapalı eğrinin alanı; Patlat; Ötele; kesim çizgisi.
      - Uygulama: `tests/all/xyz_made.rs` (Böl eğride: uyarı yok, noktalar eğrinin Z'sinde).
      - Her yeni sınamanın yakaladığı denendi. Çekirdek on üç yerde birer kez bozuldu, her seferinde sınama kırmızıya
        döndü: uzaydaki uzaklık, ağırlıksız Z, eksik aralığın Z'si, Ötele'nin kopyası, eşit düğümler, NURBS'te eksik Z,
        Patlat'ın çoklu çizgisi, kapalı eğrinin alanı, düz kotlu eğri, kesim çizgisi, Böl'ün yolu, yarı yolun Z'si,
        kapalı NURBS'ün halkası.
    - **O günün kalanları** (üçü de 4 Aralık 2026'da geldi; GM-27b'nin son maddesi, ölçünün patlatılması, karar 26).
      - NURBS'ün kesilen parçaları (Kır, Buda) ve sınırlı Ötele Z'leriyle. O gün `elevation_lost` diyordu; karar
        23'le geldi.
      - Eğri düzenlemenin eğriyi yeniden kuran işleri (uydurma noktası ekle, taşı, sil; kapat, aç; düğüm ekle). O gün
        `elevation_lost` diyordu; karar 25'le geldi.
      - Kot ver'in Yol boyunca doldur'u eğride. O gün `elevation_unfilled` diyordu; karar 22'yle geldi.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | Böl, Ölç, Patlat, alan, Ötele ve kesim çizgisi üç modülde aynı çekirdeği çağırır |
      | CBS | var | çizim nesnelerinin eğrileri aynı işleri alır. Veri katmanının geometrisi köşelerdir, eğrisi yoktur |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | aynı komutlar aynı çekirdeği çağırır; Z'yi kanal hesaplamaz |
22. **Yol boyunca doldur eğride** (GM-27b'nin üçüncü kısmının ikinci dilimi, 4 Aralık 2026; karar 13, 20, 21).
    - **Kural.** Karar 13'ün kuralı eğrinin noktalarına uygulanır. Uzunluk düzlemdedir.
      - **Spline.** Bir noktadan sonrakine uzunluk, aralığın eğri boyunca düzlemdeki boyudur
        (`spline::span_lengths`: Bézier aralığının ∫|B′|'i, ADR 0149 §3), kirişinki değil. Köşeyi dönerken uzayan
        aralık payını alır. Kapalı spline'da boşluk başı aşar. İki noktalı spline tek aralıktır: kapalı da olsa açık
        yolun kuralını alır.
      - **NURBS.** Eğri denetim noktalarından geçmez; denetim noktaları içlerinden geçen yol (denetim çokgeni) boyunca
        doldurulur. Eğrinin Z'si onların ağırlıklı ortalamasıdır (karar 21): ağırlıklar artı olduğu için eğrinin Z'si
        o yerde ağırlık taşıyan denetim noktalarının Z'leri arasında kalır, doldurulan çokgeni aşmaz.
      - **Uydurma noktaları** Z'leri varken kendi yolları boyunca doldurulur. Z'siz uydurma noktası eksik sayılmaz
        (karar 20, `without_z`); olduğu gibi kalır.
      - Kuralın ulaşmadığı nokta Z'siz kalır ve söylenir: tek Z'li açık eğri, aynı yerdeki iki Z'li noktanın arası.
    - **İletiler.** Eğrinin noktası Koordinat listesinde yoktur; onarımı, eğriye tek kot uygunsa, Sabit'tir.
      - Uyarı: ““…” nesnesinin 2 noktası doldurulamadı: eğrisinde değer alınacak iki Z'li nokta yok; eğriye tek kot
        uygunsa Sabit ile verin.”
      - Ret, yalnız eğriler doldurulacakken: “Seçili eğrilerin eksik kotları doldurulamıyor: eğrilerinde değer
        alınacak iki Z'li nokta yok. Eğriye tek kot uygunsa Sabit ile verin.”
      - Önceki iletinin nedeni “kotu eğri boyunca henüz taşınmıyor”du; karar 21'den sonra doğru değildi.
    - **Çizim denetimi.** Eğrinin `missing_z` bulgusu eğrinin sözüyledir: “Eğrinin 5 noktasının kotu eksik: Z'li ve
      Z'siz nokta bir arada.” Onarımı: “Kot ver › Yol boyunca doldur ile eğri boyunca doldurun; doldurulamayan nokta
      kalırsa eğriye tek kot uygunsa Sabit ile verin.” Önceki onarım Koordinat listesini anıyordu. Masaüstünde bulgunun
      Yol boyunca doldur düğmesi eğride artık doldurur.
    - **Araştırma.** Yol boyunca ara ve dış değer karar 13'ün kaynaklarındandır. Spline'ın boyu ADR 0149 §3'ündür.
      NURBS'ün güçlü dışbükey örtü özelliği (Piegl ve Tiller, The NURBS Book, §4.2): eğrinin her parçası o parçada
      ağırlık taşıyan denetim noktalarının dışbükey örtüsündedir. Z'nin onların Z'leri arasında kalması bunun Z'deki
      karşılığıdır.
    - **Ortak durumlar.** `elevation_fill_cases.py` eğrinin boyunu `curve_reference.py`'den alır (mpmath).
      - Spline'ın noktaları eğri boyunca: kirişlerle bulunacak değerden 0,09 m ayrı.
      - Spline'ın ucu, son Z'li aralığının eğri boyunca eğimiyle; kapalı spline'da başı aşan boşluk.
      - NURBS'ün denetim noktaları çokgen boyunca (kesirlerle), Z'li uydurma noktaları kendi yolları boyunca.
      - Tek Z'li eğrinin reddi ve uyarısı; çizim denetiminin eğri bulguları; doldurulan spline'ın kalkan bulgusu.

      Eğri durumları 1e-9 içinde karşılaştırılır. `cad.shapes.edit.fill.json` 30, `cad.drawing.inspect.missing.json`
      27 durumdur. `elevation_kinds_cases.py`'nin üç eğri durumu yeni kurala geçti, tek Z'li eğrinin iki durumu
      eklendi (26 durum).
    - **Sınamalar.** Çekirdek: `elevation_fill.rs`'in iki birim sınaması, eğrinin kendi piramidiyle örneklenen boyuna
      karşı (köşeyi dönen aralık; kapalı spline ve iki noktalı kapalı spline). Her yeni sınamanın yakaladığı denendi:
      çekirdekte ve uygulamada kirişin boyu, iki noktalı kapalı spline, Z'siz uydurma noktalarının sayılması,
      bulgunun eğri sözü ve eğrilerin reddi birer kez bozuldu, her seferinde sınama kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | Kot ver ve çizim denetimi üç modülde aynı komutlardır |
      | CBS | var | çizim nesnelerinin eğrileri aynı Kot ver'i ve denetimi alır |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | `cad.shapes.edit`'in `elevation` işi `{"mode": "fill"}`; katalogun özeti ve SDK'nın belgesi yeniden üretildi. Kanal Z hesaplamaz |
23. **Kesilen, sınırlı ötelenen ve bükülen eğri Z'sini korur** (GM-27b'nin üçüncü kısmının üçüncü dilimi, 4 Aralık
    2026; §3, karar 18, 21).
    - **Kır ve Buda NURBS'te** (`nurbs_cuts`). Eğri düğüm eklenerek kesilir (ADR 0259 §2): her parça aynı eğridir, kendi
      denetim noktaları ve düğümleriyle.
      - Düğüm, homojen koordinatta eklenir (`Nurbs::insert`): Z, x ve y ile aynı paylarla (w·z) yeni denetim noktasına
        geçer. Parça, bütün eğrinin uzaydaki aynı parçasıdır. Ekleme tektir: düzlemdeki çağıranlar (taramanın sınırı,
        eğri düzenlemenin düğüm eklemesi) Z'siz çağırır; parçaların x'i ve y'si bit bit eskisidir.
      - Eksik Z (§6: Z uydurulmaz). Z'siz bir denetim noktasından pay alan yeni nokta Z'sizdir: ekleme, Z'siz
        noktaların ağırlığını ayrı bir kanalda taşır, yeni noktanın Z'si o kanal sıfırken vardır. Parçanın Z'siz yeri,
        karar 21'in kuralıyla bütün eğrinin Z'siz yeridir. Hiç Z'si kalmayan parça Z listesiz yazılır (ADR 0142: nesne
        Z'siz listeyi tutmaz).
      - Düz kotlu eğrinin parçaları o kotta, plandakininki planda kalır (`with_curve`).
      - Kapalı eğri bir noktadan açılır ya da iki nokta arası gider: iki yarı birleşir, birleşme noktası ilk yarının
        sonundaki Z'dedir (iki yarıda aynı yerdir).
      - Uydurma noktaları parçada düşer, önceki gibi: parça artık onlardan geçen eğri değildir.
      - Hiçbir Z kaybolmadığı için Kır ve Buda Z'li eğride `elevation_lost` demez (`resolved.rs`'in kuralı, karar 11).
    - **Sınırlı Ötele** (`offset_bounded`, `cad.entities.offset`'in yaklaşık kopyası). `approximate_offset` uyarısı
      sürer; `elevation_lost` kalktı.
      - Elips düzlemindedir; kopyası düzlemin Z'sindedir (karar 18). Düz kotlu eğrinin kopyası o kottadır.
      - Spline ve Z'li NURBS: kopyanın her köşesi eğrinin, köşenin normali olduğu yerdeki Z'sini alır. Z, aralıkla
        birlikte ikiye bölünen bir Bézier kanalında taşınır (de Casteljau; `bezier::halve` yerin ve Z'nin tek
        bölüşüdür). Spline noktasına düşen köşe noktanın kendi Z'sini alır; Z'siz noktadan kurulan aralığın köşesi
        Z'sizdir.
    - **Oturt, Kauçuk levha ve bloğun eşit olmayan ölçeği** (`warp`). Spline noktaları ve NURBS denetim noktaları
      planda taşınır, Z'lerini korur (§3: planda dönüşüm Z'yi değiştirmez). Önce planda dönüyordu: komutlarda sahne
      sorgusunun geri yazımı nesnenin kendi Z'lerini geri koyuyordu (`zs_back`), bloğun patlatılmasında eğrinin kendi
      Z'leri kayboluyordu.
    - **Araştırma.**
      - Piegl ve Tiller, The NURBS Book (2. baskı, 1997), A5.1 ve denklem 5.15 (Boehm'ün düğüm eklemesi): yeni denetim
        noktaları komşularının homojen koordinatta aynı paylı ortalamasıdır; düğüm derece kadar eklenince eğri o
        yerde iki eğriye ayrılır. Z de x ve y gibi homojen bir koordinattır.
      - Bézier aralığının de Casteljau'yla ikiye bölünmesi (aynı kitap, §1.4) her koordinatta aynı paylarla yapılır.
    - **Ortak durumlar.** `scripts/fixtures/break_z_cases.py` KentOS kodu olmadan, mpmath'le 40 basamakta
      `cad.entities.break.z.json`'a 25 durum yazar. Düğümler Boehm'ün kuralıyla birer birer eklenir; her denetim
      noktası hangi asıl noktalardan yapıldığını taşır, Z'si hepsinin Z'si varken vardır.
      - Z'li rasyonel kübik: bir noktadan (geri alınır), iç düğümden, uçlara yakın; iki nokta arası, ters sırayla.
      - Son, ilk ya da orta denetim noktası Z'siz eğri: Z'siz noktanın payı olan yerler Z'siz; hiç Z'si kalmayan
        parça Z listesiz.
      - Plandaki ve tek kotlu eğri; ağırlıksız ikinci derece eğri.
      - Kapalı eğri: bir noktadan açılır, iki nokta arası iki yönde.

      Çekirdek tıklanan yeri Newton adımlarıyla bulur ve düğümü TM koordinatında ekler: durumlar 10⁻⁶ içinde
      karşılaştırılır.
    - **Sınamalar.**
      - Çekirdek: `tests/all/curve_cuts_z.rs`'in 10 sınaması. Başvuru tanımlardır (Cox–de Boor ve Barry–Goldman, karar
        21'in sınamalarıyla ortak), çekirdeğin ekleme, bölme ve de Boor adımları değil. Sınananlar: Kır'ın ve Buda'nın
        parçası uzayda aynı eğri; kapalı eğrinin açılması; Z'siz denetim noktasının ağırlık taşıdığı yer; düz kotlu ve
        plandaki eğrinin parçaları; elipsin sınırlı kopyası; spline'ın ve NURBS'ün sınırlı kopyasının her köşesi
        eğrinin normalinin ayağındaki Z'de (ayak altın oranla aranır); Z'siz aralığın köşesi; bükülen eğri.
      - Uygulama: `tests/all/xyz_made.rs` (Kır Z'li NURBS'te Z'leri korur ve uyarmaz; elipsin sınırlı kopyası
        düzleminde, yalnız `approximate_offset`).
      - Her yeni sınamanın yakaladığı denendi. Çekirdek on bir yerde birer kez bozuldu, her seferinde sınama kırmızıya
        döndü: ağırlıksız ekleme, eksik kanalın yok sayılması (eklemede ve sınırlı kopyada), parçaların birleşmesinin
        Z'leri, düz kotlu eğri, elipsin düzlemi, bükülen eğrinin planda yazılması, Z kanalının bölünmemesi, ağırlıksız
        Z kanalı, ilk köşenin Z'si, parçaların planda yazılması (ortak durumların 25'inden 23'ü; plandaki iki durum
        doğal olarak geçer).
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | Kır, Buda, Ötele, Oturt, Kauçuk levha ve blok Patlat üç modülde aynı çekirdeği çağırır |
      | CBS | var | çizim nesnelerinin eğrileri aynı işleri alır. Veri katmanının geometrisi köşelerdir, eğrisi yoktur |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | aynı komutlar (`cad.entities.break`, `trim`, `offset`, `transform`) aynı çekirdeği çağırır; sözleşme değişmedi. Kanal Z hesaplamaz |
24. **Eğrinin Z'si son basamağında oynamaz** (GM-27b'nin düzeltmesi, 4 Aralık 2026; karar 21, 23; ADR 9403 §7).
    - **Kusur.** NURBS'ün Z'si homojen koordinatta bütün olarak taşınıyordu (w·z), ağırlıkların toplamıyla birlikte
      yuvarlanıyordu.
      - Tek kotlu eğri o Z'de kalmıyordu. Her denetim noktası aynı Z'de olsa da (dosyanın listesi `Each`'tir)
        1043,37 m'lik eğrinin yerlerinin yaklaşık %40'ı 1043,3700000000001 ya da 1043,3699999999997'ydi; Kır'ın
        parçalarının denetim noktaları ve sınırlı Ötele'nin köşeleri de öyle.
      - Düğüm eklemenin dokunmadığı denetim noktası ağırlığıyla çarpılıp bölünüyordu, son basamağını yitirebiliyordu.
        1,5 ağırlıkta Z 900,01 m 900,0099999999999, Y 486 560,1 m 486 560,0999999999 oluyordu.
    - **Kural.**
      - NURBS'ün Z'si eğrinin Z'li ilk denetim noktasının Z'sine göre taşınır (`nurbs::z_base`): kanalda (z − taban)·w,
        sonuçta taban eklenir. Tek kotlu eğride kanal sıfırdır: yerleri, parçaları ve sınırlı kopyası o Z'dedir, bit
        bit. Öbür Z'ler bütün taşınandan kötü yuvarlanmaz.
      - Kuralın yeri: `Nurbs::point_z` (yer ve kirişler; Böl, Patlat, alan, Ötele, kesim çizgisi), `Nurbs::insert`
        (Kır, Buda, sınırlı Ötele'nin aralıkları) ve sınırlı Ötele'nin Z kanalı.
      - Düğüm eklemenin dokunmadığı denetim noktaları (A5.1'in kopyaladıkları) yerlerini ve Z'lerini verildiği gibi
        korur. Bu, düzlemdeki çağıranlarda da böyledir: taramanın sınırında ve Düğüm ekle'de bu noktalar bit bit
        kaynağınkidir. Karar 23'teki “x ve y bit bit eskisi” bu noktalarda kaynağın kendisi oldu.
      - Spline'ın Z kanalı bütün kalır. Ağırlıkları 1'dir: ikiye bölmek eşit Z'leri eşit bırakır, aralığın uçları
        noktaların kendi Z'leridir.
    - **Sınamalar.** `tests/all/curve_z_exact.rs`'in dört sınaması düzeltmeden önce kırmızıydı:
      - tek kotlu eğrinin 1001 yeri ve kirişleri;
      - Kır'ın beş yerdeki parçaları;
      - sınırlı kopyanın köşeleri;
      - kesmenin dokunmadığı denetim noktalarının yeri ve Z'si.

      Beş bozma ayrı ayrı denendi, her birinde sınaması kırmızıya döndü: yerin tabanı, eklemenin tabanı, kopyaların
      geri konması, yerin geri konması, kopyanın tabanı. Bütün ortak durumlar (`fixtures/commands/v1`) ve çekirdeğin
      sınamaları değişmeden geçti.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | kural çekirdektedir; eğriyi kullanan bütün işler onu alır |
      | CBS | var | çizim nesnelerinin eğrileri aynı çekirdekten geçer |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | aynı komutlar aynı çekirdeği çağırır; sözleşme değişmedi. Kanal Z hesaplamaz |
25. **Eğriyi düzenle noktaların Z'lerini korur** (GM-27b'nin üçüncü kısmının dördüncü dilimi, 4 Aralık 2026; §3, §4,
    karar 8, 11, 12, 21, 23, 24). `cad.curves.edit`'in eğriyi yeniden kuran işleri eğriyi planda yazıp `elevation_lost`
    diyordu. Bugün her iş noktaların Z'lerini taşır.
    - **Geçiş noktalarından yeniden kurma.** Geçiş noktalı eğride Kapat ve Aç, Geçiş noktası ekle, taşı ve sil, Uç
      teğetleri; çoklu çizginin geçişle Eğriye çevir'i.
      - Eğri her noktadan o noktanın Z'sinde geçer: eşdizim sistemi x, y ve Z için aynı adımlarla çözülür
        (`nurbs_build::through_z`, `through_tangents_z`).
      - Planı düzlemdeki eğrinin bit bit aynısıdır: her sütun kendi adımlarını atar.
      - Z ilk noktanın Z'sine göre taşınır (karar 24). Tek kotlu noktalardan geçen eğri o kottadır, bit bit.
    - **Uç teğeti** planda bir doğrultudur. Eğrinin Z'si uçta uç kirişinin eğimiyle kalkar: uç noktayla komşusu
      arasındaki Z farkı bölü plandaki uzaklıkları. Türevin Z satırının sağ yanı bu eğim çarpı bütün kiriş boyudur,
      yani plandaki türevin boyu.
    - **Geçiş noktasının Z'si.**
      - Taşınan nokta Z'sini korur (karar 11: noktanın kendisidir). Silinenin Z'si onunla gider.
      - Eklenen nokta eğrinin üstündeyse (planda dokunma toleransı, 1 µm) eğrinin oradaki Z'sini alır, dışındaysa
        Z'siz kalır (`Nurbs::z_put_on`). Kural karar 8'inkidir: kenara bırakılan köşe gibi, verilen Z uydurma olurdu.
      - Geçiş noktaları Z'siz eğride yeni noktaya Z aranmaz.
      - Geçiş noktaları Z'siz, denetim noktaları Z'li eğri yeniden kurulunca planda yazılır ve `elevation_lost` der. Z
        verilen noktalardan çözülür; denetim noktalarının Z'si geçiş noktalarına yayılmaz.
    - **Karışık boyut** (§4, karar 12). Z'li ve Z'siz geçiş noktalarından Z çözülmez.
      - Komut sorar (`mixed_dimensions`, `needs_input`) ve hiçbir şey yazmaz. Yanıt `CurvesEdit`'in yeni
        `mixedDimensions` alanıdır: `work` Z'siz noktalara projenin çalışma kotunu verir, `drop` eğriyi planda yazar ve
        `elevation_lost` der.
      - Soru eğrinin kendi retlerinden sonra gelir: eğri önce planda kurulur.
      - Kaynağı zaten karışık olan eğride de sorulur. §6 karışık nesneyi yeniden sormaz, çünkü Z'leri olduğu gibi
        kalır; burada kalamaz, çözülmeleri gerekir.
      - Masaüstünün kartı (`mixed_notice.rs`) reddedilen çağrıyı yanıtla yeniden koşar; yeni bir şey gerekmedi.
    - **Denetim noktalarından kurma.** Denetim noktalı eğride Kapat ve Aç, Denetim noktası sil; çoklu çizginin
      denetimle Eğriye çevir'i.
      - Her denetim noktası Z'sini korur; kapalı eğrinin sona sarılan ilk `derece` noktası Z'leriyle sarılır
        (`nurbs_build::by_control_z`). Silinen noktanın Z'si onunla gider.
      - Z'leri karışık çoklu çizginin Z'leri olduğu gibi taşınır; sorulmaz (§6).
    - **Düğüm ekle** eğriyi uzayda aynı bırakır (`Nurbs::insert`, karar 23 ve 24).
    - **Çoklu çizgiye çevir** her noktayı eğrinin oradaki Z'sinde yazar; kirişler eğriye uzayda toleransın içindedir
      (`tessellate_z`, karar 21). Birinci derece eğrinin noktaları denetim noktalarıdır.
    - Denetim noktası taşı ve Ağırlık Z'leri önceki gibi korur (karar 11).
    - **Sözleşme.** `CurvesEdit.mixedDimensions` isteğe bağlıdır. Ret listesinin sonuna `mixed_dimensions`,
      uyarılara `elevation_lost` eklendi (`capabilities`). Katalog ve SDK yeniden üretildi; Python'da
      `curves.edit(…, mixed_dimensions=…)`.
    - **Araştırma.** Piegl ve Tiller, The NURBS Book (2. baskı, 1997), §9.2.1 (genel enterpolasyon) ve §9.2.2 (uç
      türevleriyle). Sistem noktaların her koordinatı için aynıdır; Z üçüncü bir koordinattır. Uç türevini kitap
      kullanıcının vektörü olarak alır. KentOS'ta doğrultu planda verildiği için türevin Z'si uç kirişinin eğimidir.
    - **Ortak durumlar.** `scripts/fixtures/curves_edit_z_cases.py` KentOS kodu olmadan, mpmath'le 40 basamakta
      `cad.curves.edit.z.json`'a 31 durum yazar. Sistemler mpmath'te çözülür, düğüm Boehm'ün kuralıyla homojen
      koordinatta eklenir.
      - Geçiş noktası taşı (geri alınır), sil; eğrinin üstüne ve kapalı eğrinin üstüne ekle; dışına ekle: sorulur,
        `work`, `drop`.
      - Uç teğetleri: iki uç ve yalnız başlangıç. Geçiş noktalı eğri kapanır, kapalısı açılır.
      - Geçiş noktaları Z'siz eğri (`elevation_lost`); bir geçiş noktası Z'siz eğri: sorulur, `work`, `drop`.
      - Denetim noktası sil, taşı; denetim noktalı eğri kapanır; kapalı ağırlıklı eğri açılır, noktası silinir; düğüm
        ekle.
      - Çoklu çizgi denetimle ve geçişle eğri olur, açık ve kapalı. Bir köşesi Z'siz çoklu çizgi: geçişle sorulur,
        `work`; denetimle Z'ler olduğu gibi.
      - Çoklu çizgiye çevir: birinci derece eğri ve tek kotlu kübik (noktaları `curve_edit_cases.py`'nin planından).
        Tek kotlu eğriye düğüm.

      Çekirdek TM koordinatlarında çözer: durumlar 10⁻⁶ içinde karşılaştırılır. `cad.curves.edit.json`'ın 37 durumu
      değişmeden geçti.
    - **Sınamalar.**
      - Çekirdek: `tests/all/curve_build_z.rs`'in altı sınaması. Sınananlar: geçiş noktalarından eğrinin planı bit bit
        düzlemdekidir, her noktadan Z'sinde geçer (açık ve kapalı, ikinci ve üçüncü derece); tek kotlu noktalar bit bit
        o kotta eğri verir; uç teğetinde eğim; denetim noktalarının Z'leri ve kapalı eğrinin sarması; eğrinin üstündeki
        ve 1 mm dışındaki nokta; eksik Z listesinin reddi.
      - Uygulama: `xyz_planes.rs`'in eğri sınaması yeni kurala geçti: taşınan geçiş noktası Z'leri korur, uyarı yok.
      - Python: `python/tests/test_curve_zs.py`. Taşıma Z'yi korur; eğrinin dışına ekleme sorar, `work` ile çalışma
        kotunu verir.
      - Her yeni sınamanın yakaladığı denendi. On iki bozma üç kümede denendi, her biri kendi durumlarını kırmızıya
        çevirdi:
        - komut: Çoklu çizgiye çevir'in Z'si, Düğüm ekle'nin Z'si, `work`'ün kotu, silinen denetim noktasının Z'si,
          silinen geçiş noktasının yeri, taşınan geçiş noktasının Z'si, eklenen noktanın yeri, sorunun kendisi;
        - çekirdek: teğetin eğimi, kapalı eğrinin sarması, eğrinin üstündeki nokta, Z'nin ilk Z'ye göre taşınması.

        Sonuncusu yalnız çekirdeğin bit bit sınamasında görünür: ortak durumlar 10⁻⁶ içinde karşılaştırır. Python
        sınamasının beklediği kot da bir kez bozuldu.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | Eğriyi düzenle (`tool.curveEdit`) üç modülde aynı komuttur |
      | CBS | var | çizim nesnelerinin eğrileri aynı komutu alır. Veri katmanının geometrisi köşelerdir, eğrisi yoktur |
      | MCP, yapay zekâ ajanı | var | araç katalogdan gelir: `mixedDimensions` şemadadır, sorulan çağrı yanıtla yeniden koşar |
      | Python | var | `curves.edit(…, mixed_dimensions=…)`, SDK yeniden üretildi; sınaması `test_curve_zs.py` |
      | eklenti | var | aynı komut, aynı alan. Kanal Z hesaplamaz |
26. **Ölçünün patlatılması** (GM-27b'nin son maddesi, 4 Aralık 2026; §6, karar 16, 18, 19, 20). Patlat ölçünün
    parçalarını (çizgiler, açı ölçüsünün yayı, dolu okların taramaları, değerin yazısı) Z'siz yazıyor, ölçünün Z'lerini
    söylemeden bırakıyordu (karar 18'in kalanı).
    - **Ölçünün düzlemi.** Ölçünün kendi düzlemi yoktur, karar 18'in dokuz türünden değildir. Z'leri noktalarınındır
      ve kendi değerleridir (karar 16, 20). Düzlem, noktalarının paylaştığı Z'dir
      (`ops::explode::dimension_plane`):
      - iki noktası aynı Z'deyse o Z: yolun patlatılan yayının ve köşe yuvarlamanın yayının kuralı, iki uçta aynı Z;
      - kot işaretinde noktasının Z'si: öbür noktası işaretin kendi çiziminindir (omzun ucu), Z'si yoktur;
      - 0 bir Z'dir.

      `explode_with` parçaları bu düzleme koyar (`Cut::in_plane`): çizginin iki ucu, yayın, taramanın ve yazının
      düzlemi.
    - **Ortak Z yoksa** (iki nokta ayrı Z'de ya da biri Z'siz) Z'ler ölçünün değerleridir, eğimin iki kotu gibi;
      düzlem değildir ve uydurulmaz (§6). Parçalar Z'siz yazılır, değer yazısında kalır.
      - Patlat bunu söyler: `elevation_lost`, yolu `uids`, “1 ölçünün iki noktası aynı kotta değil: parçaları kotsuz
        yazıldı, ölçünün kotları korunmadı. Kotlar gerekiyorsa ölçüyü patlatmayın.” Sayı ölçü başınadır, parça başına
        değil.
      - Z'siz ölçü bir şey yitirmez, sayılmaz.
    - **Bloğun ölçüsü** ölçü kalır, çünkü bir düzey açılır (karar 19). Z'li olan yerleştirmenin Z'siyle yükselir, Z'siz
      olan Z'siz kalır ve düzenleme onu söyler. Yükselen ölçünün de kayıp sayılması kusurdu; ayrı commit'le düzeldi
      (karar 19'un notu).
    - **Sözleşme değişmedi.** `cad.entities.explode`'un uyarılarına `elevation_lost` eklendi (`capabilities`). Karar
      19'dan beri bloğun Z'siz ölçüsü için de veriliyordu. Kodun açıklaması bu durumu da sayar; katalog yeniden
      üretildi.
    - **Araştırma.**
      - Autodesk, “About Exploding Compound Objects” ve EXPLODE: ölçü çizgilere, yazıya, noktalara ve 2B dolgulara
        (oklar) ayrılır, ilişkisi kalkar. Bricsys, “Exploding entities”: çizgiler, yazı ve dolgular.
      - DXF başvurusu, DIMENSION: tanım noktası WCS'de (10/20/30), yazının ortası OCS'de (11/21/31), çıkış doğrultusu
        210/220/230. Ölçü bir düzlemdedir, parçaları da o düzlemde kalır.
      - KentOS'ta ölçünün düzlem alanı yoktur; düzlem noktalarının paylaştığı Z'dir. Paylaşılmayan Z'ye düzlem
        uydurulmaz.
    - **Ortak durumlar.** `scripts/fixtures/explode_dimension_z_cases.py` KentOS kodu olmadan
      `cad.entities.explode.z.json`'a 23 durum yazar. Her türün parça sayısını düzeninin kuralından sayar. Adlandırılan
      alanlar parçaların türü ve Z'leridir; yerleri `fixtures/dimension/v1/layout.json`'ın bağımsız başvurusuyla zaten
      karşılaştırılır.
      - Eğim: ayrı kotta (geri alınır), düz, sıfırda. Kot işareti: kılavuzlu (geri alınır), noktasında, eksi kotta.
      - Hizalı: aynı kotta (dolu oklar), Z'siz, yalnız ilk ya da ikinci noktası Z'li, ayrı kotlu; açık oklu, eğik
        çizgili, kendi yazılı. Açı: aynı kotta (yay), ayrı kotlu. Yarıçap ve çap.
      - Birlikte patlayanlar: uyarı yalnız ortak Z'siz ölçüleri sayar. Z'li blok: ölçüleri yükselir ya da söylenir
        (geri alınır). Önizleme aynı uyarıyı verir.

      `cad.entities.explode.json`'ın ve `.curves`'ün durumları değişmeden geçti.
    - **Sınamalar.**
      - Çekirdek: `plane_z.rs`'in yeni sınaması. Beş ölçünün (hizalı, açı, düz eğim, kot işareti, sıfırda) parçaları
        düzlemdedir; ortak Z'si olmayan beş ölçününkiler Z'sizdir.
      - Uygulama: `xyz_made.rs`, bloğun iki ölçüsü.
      - Python: ortak durumlar `test_command_cases.py`'den de geçer.
      - Her yeni sınamanın yakaladığı denendi. Beş bozmanın her biri ortak durumları kırmızıya çevirdi:
        - çekirdek: parçaların düzleme konmaması, kot işaretinin kuralı, ayrı Z'lerde ilk Z'nin alınması (üçünü
          `plane_z.rs` da yakaladı);
        - komut: uyarının verilmemesi, Z'li her ölçünün sayılması.

        Bloğun ölçü sınaması düzeltmeden önce kırmızıydı.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | Patlat üç modülde aynı komuttur; kot işareti ve eğim ölçüsü bu modüllerdedir |
      | CBS | var | açıklama ölçüleri proje dosyasındadır, aynı komutla patlar |
      | MCP, yapay zekâ ajanı | var | araç katalogdan gelir; uyarı aynıdır |
      | Python | var | `entities.explode(…)`; ortak durumlar SDK'dan da koşar |
      | eklenti | var | aynı komut. Kanal Z hesaplamaz |
27. **Birim ölçeği ve değişim biçimleri düzlemin Z'sini ve eğrinin Z'lerini taşır** (GM-29, 4 Aralık 2026; §5,
    karar 16, 18, 21).
    - **Birim ölçeği her Z'yi ölçekler.** Birimin çarpanı (`kentos_contracts::units::scale_entity`) noktanın,
      çizginin ve yolun Z'sini ölçekliyor, dokuz düzlem türünün `z`'sini, spline'ın noktalarının ve NURBS'ün denetim
      ve uydurma noktalarının Z'lerini ölçeklemiyordu. Karar 18 ve 21'den beri bu Z'ler de uzunluktur. Kusur üç yerde
      görünüyordu:
      - Birimi değiştir (`cad.units.change`, sayılar korunur): 1,5 m'deki daire mm'ye geçince 1,5 mm'de kalıyordu;
      - başka birimle yazılmış DXF'in alımı;
      - başka birimle DXF yazımı.

      Ayrı commit'le düzeldi: önce bir düzlem Z'si (`plane_z_mut`), sonra eğrinin listeleri ölçeklenir. Düğümler,
      ağırlıklar ve teğetler birimsizdir, kalır.
      - **Sınama.** `crates/shared/contracts/tests/all/unit_zs.rs`, `.kcad` örneğinin (`fixtures/kcad/v2/xyz.json`)
        her nesnesinin her Z'sini çarpanla karşılaştırır. On bir türün Z'si vardır. Sınama düzeltmeden önce
        kırmızıydı (dairenin Z'si 1012,25, beklenen 1 012 250).
      - **Ortak durumlar.** `scripts/fixtures/units_change_cases.py`'nin çiziminde düzlem türlerinin Z'si,
        spline'ın noktalarının Z'leri ve bir NURBS eğrisi (denetim ve uydurma noktaları Z'li, biri Z'siz; uydurma
        toleransı uzunluk) vardır. Bloğun yayı da Z'lidir. Düzeltme geri alınınca 27 durumun 11'i kırmızıya döndü.
    - **DXF yazımı.** Dokuz düzlem türünün Z'si DXF'in kendi gruplarındadır; resim DXF'e yazılmaz (değişmedi).
      - CIRCLE, ARC ve ELLIPSE merkezin 30'unda; TEXT ve ATTRIB 10 ve 11'in 30 ve 31'inde; MTEXT 30'da.
      - Tablonun, eğri boyunca yazının ve bloğun INSERT'i 30'da; HATCH yükseklik noktasında (30); LEADER köşelerinde
        ve notunun MTEXT'inde.
      - SPLINE: NURBS'ün denetim noktaları 10/20/30'da, uydurma noktaları 11/21/31'de. KentOS'un kendi eğrisinde
        uydurma noktaları kendi Z'lerinde, denetim noktaları aynı uzay eğrisinin Z'sindedir (karar 21,
        `catmull_rom_z`).
      - Ölçünün `za` ve `zb`'si her türde KentOS verisindedir; önce yalnız eğimde ve kot işaretinde yazılıyordu.
      - Z'siz nokta 0 yazılır ve KentOS verisinde adıyla geçer (`noz`, nokta başına bir bit; önce denetim, sonra
        uydurma noktaları; KentOS'un eğrisinde yalnız uydurma noktaları). Bütün Z'leri 0 olan nesnede `z`, 0'ın veri
        olduğunu söyler: sıfır kuralı.
      - Z'siz çizim baytı baytına aynıdır: Z'siz çizimin dondurulmuş baytları ve yazıcının on bir fixture'ı
        değişmedi.
      - **Kotlu bloğun yerleştirmesinin Z ölçeği 1'dir** (ayrı commit'le düzeldi). KentOS'un ölçeği Z'yi ölçeklemez
        (karar 3), yazıcı ise 43'e ölçeği yazıyordu. Ölçeği 2 olan yerleştirmenin bloğundaki 1 m'lik kot, dosyayı
        okuyan programda 2 m'de duruyordu; KentOS'ta 1 m'dedir. Bloğun nesneleri ya da yerleştirdiği bir blok kot
        taşıyorsa 43 = 1 yazılır. Düz bloğun ölçeği Z'de de yazılır; Z'siz çizim baytı baytına aynıdır.
    - **DXF okuması.** Sıfır kuralı sürer: dosyanın 0'ı kot değildir. Nesnenin kendi yüksekliği, yüksekte bir
      yerleştirme ya da KentOS verisi söylerse kottur.
      - Düzlemdeki nesne düzleminin dünyadaki Z'sini alır. Ters normalli (0, 0, −1) düzlemin Z'si ters yöndedir.
        Eğik düzlemde ve eğik yerleştirmede Z yoktur: nesne planı olarak gelir, bu zaten söylenir.
      - Kılavuzun Z'si köşelerinin paylaştığı Z'dir. Köşeler farklı kotlardaysa Z'siz alınır ve söylenir (“köşeleri
        farklı kotlarda: kılavuz bir düzlemde olduğu için kotsuz alındı”).
      - Eğrinin denetim ve uydurma noktaları Z'lerini taşır. NURBS olarak alınamayıp örneklenen Z'li eğri çoklu
        çizgiye çevrilir; kotlarının alınmadığı söylenir (`polyline_geometry_loss`'un kuralıyla).
      - WIPEOUT, IMAGE ve OLE2FRAME çerçevesinin köşeleri Z'lerini taşır.
      - **Blok yerleştirmesi Z'sini taşır ve blok kalır.** Önce Z'li yerleştirme, bloğu kotluysa patlatılıyordu;
        düz bloğun yerleştirmesinin Z'si atılıp “yüksekliği (Z) alınmadı” deniyordu. Bloğu kot taşıyan yerleştirme
        yalnız Z'de ölçekliyse patlatılır (“kotlu bloğun Z'de ölçeklenmiş yerleştirmesi patlatılarak alındı; kotlar
        dosyadaki yerinde”). Bloğun kot taşıması artık dairenin, yayın, elipsin, yazının, taramanın, kılavuzun,
        çerçevenin ve iç yerleştirmenin yüksekliğini de sayar.
      - **Z'si ters çevrilmiş kotlu blok da açılır** (ayrı commit'le düzeldi). Okuyucu Z ölçeğinin yalnız
        büyüklüğüne bakıyordu. 43 = −1 olan yerleştirme blok kalıyordu: dosyada aşağı inen kotlar KentOS'ta
        yükseliyordu. Artık 1'den başka her Z ölçeği kotlu bloğu açar.
      - **Yerleştirmenin çizdiği parçalar da onun düzlemindedir** (7 Aralık 2026, ayrı commit'le düzeldi). Patlat
        parçaları yerleştirmenin Z'siyle yükseltiyordu (karar 19), çekirdeğin yerleştirmeyi açması (`Blocks::expand`)
        yükseltmiyordu: blok kalan KAPI'nın noktası GeoJSON'a 101,5 yerine 1,5 yazılıyordu. Aynı yoldan geçenler:
        sahnenin açılımı (çizim, seçme, yakalama), nesnelerine açılarak yazılan dışa aktarımlar (GeoJSON, KML, GPX,
        Shapefile), sunucunun izdüşümü ve blok yolunun nesnesi (`Blocks::piece`). İç içe yerleştirmenin Z'si de
        tanımında uygulanır. Sınamalar: `plane_z.rs`, sunucunun `projection_tests.rs`'i ve masaüstünün GeoJSON blok
        sınaması; üçü de düzeltmeden önce kırmızıydı.
      - KentOS'un bütün nesnesinin (kılavuz, ölçü) yerleştirmesinin Z'si nesneninkiyle tutmuyorsa nesne başka bir
        programda taşınmıştır: bloğunun çizgileri ve yazıları alınır.
      - Başka programın DIMENSION'ının noktalarının Z'si okunmaz; kalan iş.
      - Kaynak bilgisindeki “Kotlu nesne” sayısı eğrileri, düzlem türlerini ve ölçünün Z'lerini de sayar.
    - **NCZ.** Dairenin, yayın ve yazının kaydı tek bir yükseklik tutar (+24'te). Okuyucu onu okuyor ama atıyordu;
      artık düzlemin Z'sidir.
      - Sıfır kuralı NCZ'de de sürer: 0 kot değildir, iki boyutlu çizimin 0'ıdır.
      - Yazının +24'ü 0'sa başvuru okuyucusu +28'deki kalem kalınlığını okur. O değer kot değildir (`z_is_width`,
        noktadaki gibi).
      - Tam tur yay daire olur ve düzleminde kalır.
      - Akıllı nesnelerin sembolleri (çizgi, daire, yazı) KentOS'un çizdiği şekillerdir, Z'siz kalır.
      - Sınama: `fixtures/formats/v1/ncz/09-kotlar.ncz`'yi `scripts/fixtures/ncz_reference.py` yazar
        (`seed_heights`). `crates/shared/ncz/tests/fixtures.rs` dosyayı okur. Kanalların açtığı yol da sınanır
        (`crates/native/headless/tests/headless/cad_open.rs`): dosya açılır, `.kcad` olarak kaydedilip yeniden
        açılır. Kalem kuralı ya da yayın Z'si kaldırılınca sınamalar kırmızıya döndü. Öbür sekiz fixture'ın baytları
        değişmedi.
    - **Öbür biçimler.** GeoJSON, Shapefile, KML, GPX, LandXML ve koordinat dosyaları noktanın ve yolun Z'sini ADR
      0142'den beri taşır. GeoJSON'un iki sayılı konumu üç sayılıların arasında Z'siz köşedir. Düzlem türleri bu
      biçimlerde yoktur. GeoPackage GM-30'dadır.
    - **Sınamalar.**
      - `tests/dxf_write/planes.rs`: `objects()`, yazıcının sekiz fixture'ı ve blok yerleştirmeleri bir düz, bir Z'li
        yazılıp okunur. Fixture'lar yazılar, paragraflar, eğri boyunca yazılar, kılavuzlar, tablolar, ölçüler,
        taramalar ve stillerdir. Z'li okunan, düz okunanın verilen Z'lerle aynısıdır. Okuyucu fazladan bir şey
        söylemez, “Kotlu nesne” sayısı tutar. İkinci sınama DXF'in gruplarına bakar: 30, 31, `z`, `noz`.
      - `tests/all/dxf/planes.rs`, başka programın dosyası: daire, 0'daki daire, ters normalli ve eğik daire, yay,
        elips, yazı, MTEXT, iki kılavuz, Z'li SPLINE. Blok yerleştirmeleri: Z'de ölçekli kotlu blok açılır; ölçeksiz
        olan ve düz blok Z'siyle kalır.
      - Yeni kurala göre güncellenenler: `blocks.dxf`'in sınaması (KAPI artık Z'siyle blok) ve birim sınaması
        (`dxf_units_once.rs`). Birim sınaması bağımsız okuyucunun yerleştirmesiyle dairenin, yayın ve yazının Z'sini
        de karşılaştırır; SEMBOL'ün yerleştirmesi noktanın kotundadır.
      - Her yeni sınamanın yakaladığı denendi. Yazıcıda dairenin Z'sinin yazılmaması iki yazım sınamasını kırmızıya
        çevirdi. Okuyucuda bloğun kot taşımasında dairenin sayılmaması ve kılavuzda ilk Z'nin alınması da okuma
        sınamalarını kırmızıya çevirdi.
      - Yerleştirmenin iki düzeltmesinin sınamaları düzeltmeden önce kırmızıydı. Yazım:
        `a_scaled_insert_of_a_block_with_heights_leaves_its_heights_unscaled`. Ölçeği 2 olan yerleştirme blok
        kalır, açılınca kotları 10 + 1 ve 10 + 2'dedir; kotlu bloğu yerleştiren düz blokta da. İç içe kural
        kaldırılınca bu ikinci durum kırmızıya döndü. Okuma: `an_insert_turned_over_in_z_over_heights_is_opened`.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | DXF alımı ve yazımı üç modülde aynı okuyucu ve yazıcıdır |
      | CBS | var | DXF alımı aynı okuyucudur; açıklamalar (yazı, ölçü, kılavuz) proje dosyasındadır |
      | MCP, yapay zekâ ajanı | var | `file.import.dxf` ve `file.export.dxf` aynı okuyucuyu ve yazıcıyı çağırır |
      | Python | var | aynı iki komut; kanal Z hesaplamaz |
      | eklenti | yok | dosya işleri eklentiye kapalıdır |

      NCZ için:

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol (CAD) | var | NCZ'nin açılışı ve alımı aynı okuyucudur (`kentos_ncz::read`) |
      | CBS | var | NCZ alımı aynı okuyucudur |
      | MCP, yapay zekâ ajanı | var | NCZ'yi kendi çizimi olarak açar (`cad_open`, aynı okuyucu) |
      | Python | var | `Document.open` aynı yolla açar; kanal Z hesaplamaz |
      | eklenti | yok | dosya işleri eklentiye kapalıdır |

      Kanallarda NCZ'yi var olan bir çizime almak bu dilimden önce de yoktu: `file.import.ncz` anlamsal komut
      değildir (`catalog/v1/operations.json`: `none`). Bu, Z'den ayrı bir eksiktir ve sahibe bildirildi.
28. **Tabloya yazılan nesne Z'sini taşır** (GM-30, 4 Aralık 2026; §4, karar 18, 21).
    - **Nesnenin satırı** (`geopackage::row_of`): GeoPackage'a ve CSV'ye (WKT) dışa aktarım ile veri katmanının
      kaydı nesneyi bu dönüşümle tablonun geometrisine çevirir.
      - Daire, yay ve elips her konumunu düzleminin Z'sine koyar.
      - Spline ve NURBS'ün kirişleri eğrinin oradaki Z'sindedir (`curve_chords`, `areas_of_entity`).
      - Z'siz nesnenin konumları önceki gibi Z'sizdir.
    - **Kusur:** daire ve yay `Coord::xy` ile, elips, spline ve NURBS düzlem noktalarıyla yazılıyordu. Karar 18 ve
      21'den beri taşınan Z'ler tabloya giderken düşüyordu. Ayrı commit'le düzeldi. Sınama düzeltmeden önce
      kırmızıydı: `crates/native/application/tests/all/row_zs.rs`, bütün konumlar `None`. Uygulamanın bütünleşik
      sınamaları, bütün ortak durumlar dahil, yeşil kaldı: Z'siz nesnenin satırı değişmedi.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | veri katmanının kaydı ve GeoPackage'a, CSV'ye dışa aktarım aynı dönüşümdür |
      | Harita | var | GeoPackage'a ve CSV'ye dışa aktarım aynı dönüşümdür |
      | Mimari, Yol | yok | GeoPackage'a ve CSV'ye dışa aktarım bu modüllerin profilinde yoktur |
      | MCP, yapay zekâ ajanı | var | `file.export.gpkg`, `file.export.csv` ve `cad.layers.session` aynı dönüşümü çağırır |
      | Python | var | aynı komutlar; kanal Z hesaplamaz |
      | eklenti | var / yok | veri katmanının kaydı var (`cad.layers.session`, `run` ile, `document.write` izniyle); dosyaya dışa aktarım yok (dosya işleri eklentiye kapalıdır) |
    - **Veri katmanının kaydı** (ayrı commit, düzeltme). Satır nesnenin Z'leriyle yazılır; sütun onları tutamıyorsa kayıt
      reddeder. Kural ADR 0584 §2'ninkidir (bağlı katmanın yazması). Veri katmanının kaydı (ADR 9103) ona uymuyordu:
      - Z isteyen sütuna (GeoPackage z = 1, PostGIS `PolygonZ`) Z'siz nesne gidince köşelerine 0 yazılıyordu.
      - Z almayan sütuna (z = 0, Z'siz tip) Z'li nesne gidince Z'leri sessizce düşüyordu.
      - Z'si isteğe bağlı sütun (z = 2, tipsiz PostGIS `geometry`) Z almıyor sayılıyordu: düzenlenen her satırın Z'si
        düşüyordu. GeoPackage sürücüsü bayrağı `== 1` diye okuyordu. PostGIS sürücüsü tipsiz sütunu 2B okuyup
        `ST_Force2D` ile yazıyordu.
      - Eksik kotlu nesnenin eksik köşelerine 0 yazılıyor ya da bütün Z'leri düşüyordu.

      Karar:
      - **Sütunun Z'si üç durumdur** (`kentos_data::Presence`: yasak, zorunlu, isteğe bağlı). GeoPackage bayrağından ve
        PostGIS'in tipinden okunur. Tipsiz `geometry` isteğe bağlıdır; eski türden bir kısıt 3 ya da 4 boyut diyorsa
        zorunludur. Tablonun tanımı ve katalog aynı şeyi söyler.
      - **PostGIS yazıcısı** isteğe bağlı sütuna satırın kendi Z'sini yazar. KentOS isteğe bağlı PostGIS sütunu kurmaz,
        çünkü tipsiz sütun sistemi tutmaz; GeoPackage'ta bayrak 2 yazılır.
      - **Kayıt Z uydurmaz, atmaz.** Nesne sütuna uymuyorsa `data_save_failed` döner: nesnenin kimliği ve onu onaran Kot
        ver biçimiyle (Sabit, Kotu kaldır, Yol boyunca doldur). Nesne çizimde bekler. Z'si isteğe bağlı sütunda her
        satır kendi Z'siyle yazılır.
      - **Söz ortaktır** (`geopackage::z_problem`). Bağlı katmanın sözü eski biçim adını (“Sıfırla”) anıyordu; düzeldi,
        ortak durumları yeniden üretildi (`cad.sources.sync.dims.json`).
      - **M önceki gibidir:** M isteyen sütuna 0, M almayana düşer. ADR 0584 §2 M için de aynı kuralı koyar; veri
        katmanının kaydının ona uymaması ADR 0224'ün alanında ayrı bir açıktır.
      - **Dışa aktarım** (ADR 9106) Z'yi istendiği gibi yazar: `z: true` Z'siz nesneye 0 verir, sözleşmede yazılıdır.
      - **Nokta düzenleyicisi** (ADR 9320) Z almayan tabloya kotlu nokta girilince bunu söyler: nokta Z'sini tutar,
        kayıt onu reddeder; Z'yi silmek ya da Z'li bir tabloya yazmak gerekir. ADR 9320'nin “Z tabloya yazılmaz” sözü
        bu kararla değişti.

      Sınama:
      - **Ortak durumlar** (`scripts/fixtures/layer_session_command_cases.py`, 38'den 44'e). Yeni GeoPackage
        `fixtures/data/v1/oturum-kot.gpkg`'yi betik sqlite3'le yazar: Z isteyen ve Z'si isteğe bağlı iki tablo.
        - Z isteyen tablonun satırı taşınıp kaydedilir.
        - İsteğe bağlı tablonun Z'li ve Z'siz satırları taşınır, yenileri yazılır.
        - Z'siz alan Z isteyene, Z'li alan Z almayana, eksik kotlu alan hiçbirine yazılmaz; Kot ver'le onarılınca
          yazılır.

        Beşi düzeltmeden önce kırmızıydı.
      - **PostGIS**, geçici PostGIS 18 / 3.6 kabında:
        - sürücünün sınaması: üç tip, tanım ve katalog; tipsiz sütun satırın Z'sini tutar;
        - uygulamanın kabulü (`tests/all/data_save_zs.rs`): Z'li satır alınır, taşınır, kaydedilir, Z'leri değişmez;
          Z'siz alan reddedilir, Kot ver'le yazılır; Z almayan tabloya Z'li alan reddedilir.
      - **Bilerek bozmalar** sınamaları kırmızıya çevirdi: kaydın Z'yi doldurması, bayrak 2'nin yasak okunması,
        tipsiz sütunun yasak okunması, düzenleyicinin sözünün düşmesi.

      Modüller ve kanallar (kayıt):

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | düzenleme oturumu (Düzenle'nin Düzenleme paneli, `layer.edit`, `layer.editSave`) CBS'nin profilindedir |
      | Harita, Yol | yok | veri katmanı okunur, düzenleme oturumu bu modüllerin profilinde yoktur (`catalog/v1/modules.json`) |
      | Mimari | yok | veri katmanı yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.layers.session` aynı kaydı çağırır |
      | Python | var | aynı komut |
      | eklenti | var | aynı komut, `run` ile ve `document.write` izniyle |
    - **Dışa aktarım ve kaynağa taşıma** (ayrı commit, düzeltme; ADR 9106, ADR 9321). Kusurlar:
      - `z` verilmeyen dışa aktarım çizim katmanında Z'yi yasak sayıyordu, çünkü katmanın sütunu yoktur. Z'li
        nesnelerin bütün Z'leri GeoPackage'a, Shapefile'a, PostGIS'e, GeoJSON'a ve CSV'ye giderken düşüyordu.
      - Kaynağa taşıma (`cad.layers.migrate`, `z`'si yoktur) aynı yoldan geçiyordu. Taşınan katmanın Z'leri
        kayboluyordu; katman artık tablosunu okuduğu için geri dönüşü de yoktu.
      - Z'si isteğe bağlı veri katmanından (GeoPackage bayrak 2) yazılan Z'siz satıra 0 veriliyordu.
      - `z: true` eksik kotlu nesnenin eksik köşelerine 0 uyduruyordu.
      - CSV'nin X ve Y sütunlarıyla yazılan noktası Z'yi hiç yazmıyordu.

      Karar:
      - **`z` verilmezse Z katmanınkidir.** Veri katmanında sütununki. Çizim katmanında nesnelerinki: hiçbiri Z'li
        değilse Z'siz, hepsi Z'liyse Z'li, bazısı Z'liyse her satır kendi Z'siyle (GeoPackage bayrak 2; GeoJSON ve CSV
        satır satır).
      - **Tek türlü hedef sorar.** Shapefile ve PostGIS tablosu ya hep Z'li ya hep Z'siz satır tutar. Karışık katman
        bunlara `z` verilmeden yazılmaz. `mixed_elevations` (girdi ister, `path: z`) nesnelerin sayısını ve seçimi
        söyler; masaüstünde pencerenin alt çubuğunda görünür.
      - **`z: true`** Z'siz nesneye 0 verir; sözleşmede yazılıdır. Eksik kotlu nesneye Z uydurmaz: nesne yazılmaz,
        sayılır (`export_skipped`, ilkinin nedeni ve onu onaran Kot ver biçimiyle). `z: false` Z yazmaz.
      - **Taşıma sormaz, reddeder.** Taşınan katmanın nesneleri çizimden kalkar, `z` seçimi de yoktur. Tek türlü hedefe
        karışık katman ve her hedefe eksik kotlu nesne `unwritable_objects` ile reddedilir; hiçbir şey yazılmaz. Karışık
        katmanın sözü onaran Kot ver biçimini (Sabit, Kotu kaldır) ve her nesnenin kendi Z'siyle taşındığı GeoPackage'ı
        söyler. Eksik kotlu nesnede ilkinin nedeni kendi cümlesidir (Kot ver › Yol boyunca doldur). Taşımanın çıktısı
        türü önceki gibi yalnız adıyla söyler (`POINT`); Z'yi tablonun sütunu ve katmanın okuduğu geometri söyler.
      - **Çıktının geometri adı** Z'yi her satır taşıyınca anar (`POINT Z`). Satırların her biri kendi Z'sindeyse
        anmaz.
      - **CSV:** X ve Y sütunlarıyla yazılan noktada Z yazılınca `z` sütunu da yazılır; Z'siz satırda boştur.
      - **Masaüstü:** Farklı kaydet penceresinin Geometri bölümündeki “Z boyutunu yaz” anahtarı üç seçenekli
        “Z boyutu” oldu: Katmanınki, Yaz (Z'siz nesneye 0), Yazma.

      Sınama:
      - **Ortak durumlar:** `cad.layers.export` 38'den 55'e, `cad.layers.migrate` 34'ten 37'ye
        (`scripts/fixtures/layer_export_command_cases.py`, `layer_migrate_command_cases.py`). Veri katmanının durumları
        karar 28'in `oturum-kot.gpkg`'sini okur. 92 durumdan 14'ü düzeltmeden önce kırmızıydı.
      - **Masaüstü** (`layer_export_tests`): seçim komutun girdisine gider (`z` yalnız seçilince); karışık katman
        Shapefile için sorulur, söz alt çubukta görünür; Yaz `POINT Z`, Yazma `POINT` yazar. Resimler
        `.run/gui-evidence/kullanim-9407/disa-aktar-z-*.png`.
      - **PostGIS** (`tests/all/export_zs.rs`, geçici PostGIS 18 / 3.6 kabında): Z'li noktalar Z isteyen tabloya
        Z'leriyle yazılır ve taşınır, taşınan katman tablosunu Z'li okur. Karışık katman sorulur, tablo yapılmaz;
        `z: true` Z'siz noktaya 0, `z: false` Z'siz tablo yazar. Karışık katmanın taşınması reddedilir, nesneleri
        çizimde kalır.
      - **Bilerek bozmalar:** taşımanın ret dalı dışa aktarımın sorusuna çevrilince PostGIS sınaması taşımanın
        adımında kırmızıya döndü (`mixed_elevations` geldi); pencerenin seçimi komuta gitmeyince masaüstü sınaması
        kırmızıya döndü.

      Modüller ve kanallar (dışa aktarım, taşıma):

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | Dışa aktar ▸ Farklı kaydet… ve Veri kaynağına taşı… CBS'nin katman menüsündedir |
      | Harita, Yol | var / yok | Dışa aktar katman menüsündedir; kaynağa taşıma yoktur, CAD projesinin her şeyi proje dosyasındadır (§25 kural 5) |
      | Mimari | yok | katman menüsünde ikisi de yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.layers.export` ve `cad.layers.migrate` aynı planı ve yazmayı çağırır |
      | Python | var | aynı komutlar (`kentos.cad.layers`); kanal Z hesaplamaz |
      | eklenti | var | aynı komutlar, `run` ile ve `document.write` izniyle (ADR 9321) |
    - **Yazı tablosu** (ayrı commit, düzeltme; ADR 9114 §8). Kusurlar:
      - Yazı tablosunu okuyan veri katmanı satırın Z'sini okumuyordu (`data_text::point_of` yalnız X ve Y veriyordu).
        Alınan yazı Z'siz geliyordu; kaydı da yazının düzlemini satıra yazmıyordu (`as_row`). Z isteyen tabloda
        (GeoPackage z = 1) taşınan yazının kaydı bu yüzden reddediliyordu.
      - Kaynağa taşınan yazıların tablosu hep Z'siz kuruluyor, satırları `Coord::xy` ile yazılıyordu: yazıların düzlem
        Z'leri taşırken kayboluyordu.

      Karar:
      - **Satırın Z'si yazının düzlemidir.** Alınan yazı onda durur, kaydedilince geri yazılır. Z isteyen tabloya
        Z'siz yazı yazılmaz; kural ve söz veri katmanının kaydınınkidir (Kot ver › Sabit).
      - **Taşınan yazıların tablosu** hepsi Z'liyse Z'li, hiçbiri değilse Z'siz kurulur. Bazısı Z'liyse GeoPackage'ta Z
        isteğe bağlıdır, her satır kendi Z'siyle yazılır. PostGIS tablosu tek türlüdür: taşıma `unwritable_objects` ile
        reddedilir, hiçbir şey yazılmaz. Söz yazıların sayısını, onaran Kot ver biçimlerini ve GeoPackage'ı söyler.
      - Yazıların veri katmanı tablonun Z'sini okur.

      Sınama:
      - **Ortak durumlar:** `cad.layers.session` 44'ten 46'ya. Betik `oturum-kot.gpkg`'ye Z isteyen bir yazı tablosu
        ekledi: Z'li yazı alınır, taşınır, kaydedilir, Z'si değişmez; Z'siz yazı reddedilir, Kot ver'le yazılır.
        `cad.layers.migrate` 37'den 39'a: Z'li yazılar ve Z'li ile Z'siz yazılar GeoPackage'a. İki dosyanın 85
        durumundan dördü, yenilerin hepsi, düzeltmeden önce kırmızıydı. Taşımanın Z durumları ve Z'siz yazı tablosu
        tablonun tanımını da okur (`cad.sources.describe`): geometri sütunu Z alıyor mu.
      - **Uygulama:** `data_text`'in sınaması: Z'li satır yazının düzleminde, çok noktalının ilki Z'siyle.
      - **PostGIS** (`tests/all/export_zs.rs`): Z'li yazılar Z isteyen tabloya Z'leriyle taşınır, katman tablosunu Z'li
        okur. Karışık yazıların taşınması reddedilir, yazılar çizimde kalır.
      - **Bilerek bozmalar:** satırın Z'si yazıya verilmeyince `data_text`'in sınaması ve oturumun ilk durumu, yazının
        düzlemi satıra yazılmayınca oturumun ikinci durumu (kayıt adımında) kırmızıya döndü. Yazı tablosu Z'siz
        kurulunca GeoPackage durumları önce yeşil kaldı: sürücü satırı bayrağa bakmadan Z'siyle yazar, geri de öyle
        okur. Durumlara tablonun tanımı eklendi; bozma onlarla ve PostGIS sınamasıyla kırmızıya döndü. Karışık
        yazıların PostGIS reddi kaldırılınca PostGIS sınaması kırmızıya döndü.

      Modüller ve kanallar: veri katmanının kaydı ve taşıma için yukarıdaki iki tabloyla aynıdır. Yazı tablosunun
      kendi yüzeyi yoktur.
    - **Var olan tabloya ekleme** (`existing: append`, ayrı commit, düzeltme; ADR 9339, ADR 9106). Kusurlar:
      - Ekleme satırların Z'sini tablonun sütununa göre değil, katmanınkine göre yazıyordu: dışa aktarımın planı yeni
        tablonun şemasıyla kuruluyor, var olan tablonun sütunu sorulmuyordu.
      - PostGIS sürücüsü satırı sütunun boyutuna zorlar (`ST_Force2D`, `ST_Force3DZ`): Z almayan tabloya eklenen Z'li
        nesnelerin Z'leri sessizce düşüyor, Z isteyen tabloya eklenen Z'siz nesneye sessizce 0 veriliyordu.
      - GeoPackage sürücüsü satırı olduğu gibi yazar: Z almayan sütuna (bayrak 0) Z'li, Z isteyene (bayrak 1) Z'siz
        satır gidiyordu; satırlar dosyanın bayrağına uymuyordu.
      - Taşınan yazıların tablosuna ekleme de aynıydı. Eklenen tabloyu okuyan katman Z'yi tablonun sütunundan değil,
        yazılandan alıyordu.

      Karar:
      - **Eklenen tablonun Z'si sütununkidir.** Z isteyen sütun her satırı Z'li, Z almayan hiçbirini Z'li almaz; Z'si
        isteğe bağlı sütun (GeoPackage bayrak 2, tipsiz PostGIS `geometry`) her satırı kendi Z'siyle alır, `z`
        verilirse onunla.
      - **Uymayan sorulur.** `z` verilmeden katmanın Z'si sütuna uymuyorsa dışa aktarım `unfit_elevations` ile sorar
        (girdi ister, `path: z`) ve hiçbir şey yazmaz. Uymayan: Z almayan tabloya Z'li nesne, Z isteyene Z'siz nesne,
        satırları Z'siz olabilen veri katmanı. Söz katmanın sayılarını, tablonun ne istediğini ve seçimi söyler.
        Sütunun tutamadığı `z` da (Z almayana `true`, Z isteyene `false`) aynı kodla sorulur. `z: true` Z isteyen
        tabloya Z'siz nesneyi 0'la, `z: false` Z almayana Z'li nesneyi Z'siz yazar: seçim açıktır.
      - **Taşıma sormaz, reddeder** (`unwritable_objects`). Z uydurmaz, atmaz; söz onaran Kot ver biçimini (Sabit, Kotu
        kaldır) ya da başka bir tabloyu söyler. Yazıların tablosuna ekleme aynı kuralla, ana tablo yazılmadan önce
        reddedilir. Var olan tabloya eklenen karışık yazılar PostGIS'te de reddedilmez: tablonun sütununun Z'si isteğe
        bağlıysa her yazı kendi Z'siyle eklenir.
      - **Eklenen tabloyu okuyan katman** (taşınan katman, haritaya eklenen katman, yazıların katmanı) Z'yi tablonun
        sütunundan okur (`DataGeometry.z`), yazılanınkinden değil.
      - **Ortak söz:** Z'lerin sayısı, karışık katmanın taşıma reddi ve eklemenin taşıma reddi nesne ve yazı için tek
        yerde yazılır (`layer_export_z.rs`, `Zs`); yazıların ayrı cümlesi kalktı, sözleri değişmedi.
      - Yeni kod: `unfit_elevations` (girdi ister).

      Sınama:
      - **Ortak durumlar:** `cad.layers.export` 55'ten 59'a: Z almayan, Z isteyen ve Z'si isteğe bağlı GeoPackage
        tablosuna ekleme; sorular, `z` ile yazılan satırlar, eklenen tabloyu okuyan katmanın satırları ve Z'si.
        `cad.layers.migrate` 39'dan 44'e: Z'li noktaların Z'siz tabloya, Z'siz noktaların Z isteyen tabloya ve Z'li
        yazıların Z'siz yazı tablosuna eklenerek taşınması reddedilir, tabloda yalnız eskiler kalır; Z'si isteğe bağlı
        tabloya noktalar ve yazılar her biri kendi Z'siyle eklenir. İki dosyanın 103 durumundan 6'sı (yenilerin sorusu
        ve reddi) düzeltmeden önce kırmızıydı; eski kod Z'li noktaları Z almayan tabloya “POINT Z” diye yazıyordu.
        Z'si isteğe bağlı tabloya ekleme önceden de doğruydu, gerilemeye karşı durur.
      - **PostGIS** (`tests/all/export_zs.rs`): Z almayan tabloya Z'li noktaların eklenmesi sorulur, `z: false` ile
        Z'siz eklenir; Z isteyen tabloya Z'siz noktanın eklenmesi sorulur, `z: true` 0'la ekler; Z'li noktaların Z'siz
        tabloya taşınması reddedilir, nesneler çizimde kalır.
      - **Bilerek bozmalar:** katmanın Z'si sütuna hep uyar sayılınca dışa aktarımın üç sorusu, taşımanın iki reddi ve
        iki PostGIS sınaması kırmızıya döndü. Yazıların tablosu sorulmayınca taşımanın yazı reddi, haritaya eklenen
        katman Z'yi yazılandan okuyunca Z'si isteğe bağlı tablonun katman adımı kırmızıya döndü. Veri katmanının
        sütunu hep uyar sayılınca onun sorusu, Z isteyen sütun `z: false`'u alınca o sorunun adımı kırmızıya döndü.

      Modüller ve kanallar: dışa aktarım ve taşıma için yukarıdaki tabloyla aynıdır.

29. **İşlem araçlarının yeni nesneleri Z'yi taşır** (GM-30, 4 Aralık 2026; §3, §4, karar 12; ADR 0201).
    - **Kusur.** Geometri işlemlerinin çekirdeği (`ops::geoprocess`) yolu `Vec<Edge>`, noktaları `Vec<Vec2>` olarak
      tutuyordu:
      - Kırp'ın, bindirmelerin (Kesişim, Fark, Simetrik fark, Birleşim) ve Birleştir'in yol ve nokta sonuçları düzlemde
        kuruluyordu (`path_shape`). Yolun parçaları, toplanan noktalar ve kesişen noktalar Z'lerini yitiriyordu.
      - Onar alanı Z'siz kaynaktan yeniden kuruyordu. Koordinat sistemine dönüştür yalnız noktanın Z'sini koruyordu.
      - Alanların bindirmesi GM-22'den beri Z'yi taşıyordu. Araç yine de “n nesnenin kotları sonuca taşınmadı.”
        diyordu; Z'leri koruyan Sadeleştir de öyle.
      - Bindirmede karşı tarafın köşesi alanın içine düşünce sonuç Z'li ve Z'siz köşeyi birleştiriyordu. Araç onu sessizce
        karışık yazıyordu (§4).
    - **Karar.**
      - **Çekirdek.** Yolun Z'leri kenarlarının yanındadır: `Run { edges, rise }`, `Rise` yolun kenar uçlarının Z'leri
        (`edges_and_rise`). Noktalar `Coords`'tadır.
        - Kesilen parça kenarın oradaki Z'sini alır (`Run::zs_of`, `chain_rising`). Toplanan noktalar Z'leriyle
          toplanır; bir kısmının Z'si yoksa onlarınki `null`'dur.
        - Onar'ın kaynağı halkaların Z'lerini taşır (`ring_rise`): tutulan köşe kendi Z'sini, kesişme kenarın Z'sini
          alır.
        - Yeniden izdüşürmede her köşe Z'sini korur, yayın kirişinin ucu yayın oradaki Z'sini açısıyla alır. Düşey datum
          değişince Z'ye ne olacağı GM-32'dedir.
      - **Tampon düzlemdedir.** Yerleri nesneden uzaktadır; onlara verilecek Z uydurma olurdu (§3). Sıfır uzaklıkta alan
        kendisidir, Z'leriyle. “n nesnenin kotları sonuca taşınmadı.” notu yalnız Tampon'da ve genelleştirme araçlarında
        (Alanları kümele, Bina sadeleştir, Küçükleri komşuya kat) kalır.
      - **Karışık sonuç Z'siz yazılır ve söylenir.** İşlem aracının girdisinde `mixedDimensions` yoktur, araç soramaz:
        - Z'li ve Z'siz köşeyi birleştiren sonuç Z'siz yazılır: “n sonuç Z'siz yazıldı: Z'li ve Z'siz köşeleri
          birleşiyordu.” Bu, aracın eski davranışının (bütün Z'leri düşürmek) yalnız karışan sonuca sınırlanmasıdır;
          karışık nesne yazılmaz.
        - Zaten karışık girdiden gelen sonuç olduğu gibi kalır (karar 12'nin eski verisi; çizim denetimi ve Kot ver
          onu onarır).
        - Sonucun geldiği nesneler: Kırp'ta nesnesi ve bütün kesen alanlar (önce birleşirler); bindirmede parçanın iki
          tarafın nesnesi, Fark parçasında karşı tarafın bütün nesneleri; Birleştir'de grubun nesneleri.
        - `work` ve `drop` seçimi işlem araçlarında yoktur; sonraya kalan açıktır.
    - **Araştırma: tamponun ve bindirmenin Z'si.**
      - PostGIS'in `ST_Buffer`'ı Z'yi hesaba katmaz (https://postgis.net/docs/ST_Buffer.html).
      - GEOS'un OverlayNG'si bindirme sonucunun Z'sini girdilerden kurar (`ElevationModel`;
        https://libgeos.org/doxygen/classgeos_1_1operation_1_1overlayng_1_1ElevationModel.html,
        https://lists.osgeo.org/pipermail/geos-commits/2020-November/003359.html). PostGIS'in `ST_Intersection`'ı Z'yi
        girdilerden verir (https://lists.osgeo.org/pipermail/postgis-users/2023-April/045942.html,
        https://trac.osgeo.org/postgis/ticket/2825).
      - ArcGIS Pro'da sonucun Z'li olup olmadığı ortam ayarıdır, Z'siz köşeye verilecek değer de öyle; ayar yoksa 0'dır
        (https://pro.arcgis.com/en/pro-app/tool-reference/environment-settings/output-has-z-values.htm,
        https://doc.esri.com/en/arcgis-pro/latest/tool-reference/environment-settings/default-output-z-value.html).
        Düzenleme sekmesinin Tampon'u değişen Z'leri tutmaz, sonucun bütün köşelerine girdinin en büyük Z'sini verir;
        üretici bunu tasarım gereği saymıştır (BUG-000160402,
        https://support.esri.com/en-us/bug/in-the-tools-group-of-the-edit-tab-the-buffer-tool-unde-bug-000160402).
      - QGIS'te alan sadeleştirmesi Z'yi ve M'yi düşürür (https://github.com/qgis/QGIS/issues/50742); işlem araçlarının
        Z ve M açığı ayrı kayıttadır (https://issues.qgis.org/issues/15667).
      - KentOS kararı: bindirme, Kırp, Birleştir, Onar ve dönüştürme §3'ü izler: tutulan köşe kendi Z'sini, kenarda
        yaratılan köşe kenarın Z'sini alır. Ayardan ya da en büyük Z'den köşe kotu verilmez. Tampon düzlemdedir.
    - **Sınama.**
      - **Çekirdeğin ortak durumları** (`fixtures/geoprocess/v1/cases.json`, bağımsız başvuru
        `scripts/fixtures/geoprocess_cases.py`, kesirlerle): Kes 8'den 13'e, bindirme 8'den 13'e, Birleştir 6'dan 9'a,
        Onar 8'den 9'a, Sadeleştir 3'ten 4'e, dönüştür 4'ten 6'ya.
        - Sonucun köşeleri Z'leriyle beklenir: `corners` sırasız, çünkü bindirmenin halkası nereden başlarsa oradan
          başlar; sıralı köşelerin Z'si de denetlenir.
        - Eski kodda Kes'in, bindirmenin (yol), Birleştir'in (noktalar), Onar'ın ve dönüştürmenin sınaması kırmızıydı.
          Alanların bindirmesi ve Sadeleştir önceden de doğruydu; gerilemeye karşı dururlar.
      - **İşlem araçlarının ortak durumları** (`fixtures/processing/v1/geometry.json`): yeni çizim `geometry-z.kcad`.
        - Z'siz parsellerle kesilen ve bindirilen Z'li yol ve alanlar, kotlu ada, kotlu ve kotsuz nokta, kotlu kırık,
          kotlu papyon, ED50'de kotlu eski yol, zaten eksik kotlu yol.
        - Yedi durum eklendi, `clip-trees` kotlu ağacı Z'siyle bekler. Eski kodda yedisi de kırmızıydı (eklenen
          `clip-mixed` sonradan; o bilerek bozmayla sınandı).
        - Pencerenin çalıştırması ile `cad.processing.run` her durumda aynıdır (`the_window_and_the_command_run_the_same`).
      - **Bilerek bozmalar:**
        - Zaten karışık girdi sayılmayınca yalnız `clip-mixed` kırmızıya döndü.
        - Karışık sonuç Z'siz yazılmayınca `clip-z`, `intersection-z`, `dissolve-z` kırmızıya döndü.
        - Kesimin Z'si kenarın öbür ucundan alınınca çekirdeğin Kes ve bindirme sınamaları kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol | var | Geometri işlemleri bu üç modülün araç kutusundadır (`processing/src/modules.rs`); araç modüle göre dallanmaz |
      | Mimari | yok | Mimari'nin araç kutusu yoktur; geometri işlemleri onun profilinde yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.processing.run` aynı aracı çalıştırır |
      | Python | var | aynı komut; kanal Z hesaplamaz |
      | eklenti | var | `ctx.run_tool` `cad.processing.run`'ı çağırır ([ADR 8057](8057-phase-3-extension-packages.md) §46), `document.write` izniyle |
30. **Rota oluştur parçalarının Z'sini rotaya taşır** (GM-30, 4 Aralık 2026; §3, karar 29; [ADR 0224](0224-linear-referencing.md)).
    - **Kusur.** Çekirdeğin parçası (`lrs::Piece`) ve rotası düzlemde kuruluyordu (`Coords::plane`). Araç parçaların
      Z'lerini okumuyordu, rotayı Z'siz yazıyordu. GM-23'ün yedinci kısmı bunu buraya bırakmıştı.
    - **Karar.**
      - Parçanın köşeleri Z'leriyle gelir (`Piece.pts` `Coords`'tur): çizgi uçlarının, çoklu çizgi ve parçalarının, yay
        düzleminin Z'si. Ters çizilen parçanın Z'leri köşeleriyle çevrilir.
      - **Buluşan uçlar §3'ün Birleştir kuralıyla birleşir** (`join_on`; Uzunluk, Tek alan ve İki alan aynı kural):
        - Z'leri bir ya da birinin Z'si yoksa tek köşe olurlar, Z'si olanınki.
        - İki ayrı Z'de ikisi de kalır: ikinci parçanın ilk köşesi birincinin yerinde, kendi Z'siyle; aralarında düşey
          kenar olur.
      - **Ölçü düzlemdeki uzunluktandır.** Düşey kenarın düzlemde uzunluğu yoktur, ikinci köşesi birleşimin ölçüsünü
        alır. Rotanın ölçüleri Z'siz rotanınkiyle aynıdır. Böylece ölçüyle yer bulma düşey kenara düşmez: kenarın iki
        ucunun ölçüsü eşittir ve önceki kenar önce bulunur. İki alanda ikinci parçanın başlangıç ölçüsü, birincinin
        bitişinden farklı olsa da önceki gibi yazılmaz.
      - Z'siz parçanın köşeleri Z'li rotada eksik kotludur. Araç karar 29'u uygular: Z'li ve Z'siz köşeyi birleştiren
        rota Z'siz yazılır, “n sonuç Z'siz yazıldı: Z'li ve Z'siz köşeleri birleşiyordu.” denir. Parçalarından biri zaten
        eksik kotluysa rota olduğu gibi kalır.
      - Araştırma: kural yeni değildir. §3'ün Birleştir kuralı ve ADR 0224'ün ölçü kuralı birlikte uygulanır.
    - **Sınama.**
      - Çekirdeğin bağımsız başvurusu (`scripts/fixtures/lrs_cases.py`, 50 basamak) 8 yeni durum yazar. Rota oluştur'un
        durumları 8'den 16'ya çıktı:
        - aynı Z'de buluşan uçlar ve eğimli parçanın düzlem ölçüsü;
        - iki Z'de düşey kenar ve ters çizilen parça;
        - Z'siz parça; eksik kotlu uç; yaylı parça; Z'li boşluk;
        - İki alan'da düşey kenarın ölçüsü;
        - harita koordinatlarında km.
      - İşlem aracının durumu `create-z` yeni çizimdedir (`fixtures/processing/v1/lrs-z.kcad`,
        `scripts/fixtures/lrs_processing_cases.py`). Beş rota: eğimli, düşey kenarlı, Z'siz parçalı (Z'siz yazılır ve
        söylenir), eksik kotlu eski veri (olduğu gibi), yay düzleminde.
      - Eski kodda çekirdeğin sınaması ilk Z durumunda, aracınki dört rotada ve iletilerde kırmızıydı.
      - Masaüstünün pencereden oynatıcısı (`lrs_tests`) durumun çizimini açar.
    - **Bilerek bozmalar:**
      - Düşey kenarın ikinci köşesi parçanın kendi ölçüsünü alınca İki alan'ın Z durumu kırmızıya döndü.
      - İki Z'de uçlar tek köşe olunca düşey kenar durumu kırmızıya döndü.
      - Karışık rota Z'siz yazılmayınca `create-z`'nin Z'siz parçalı rotası ve iletisi kırmızıya döndü.
      - Eski veri sayılmayınca `create-z`'nin eksik kotlu rotası ve iletisi kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol | var | Rota oluştur bu üç modülün araç kutusundadır (`processing/src/modules.rs`); araç modüle göre dallanmaz |
      | Mimari | yok | Mimari'nin araç kutusu yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.processing.run` aynı aracı çalıştırır |
      | Python | var | aynı komut; kanal Z hesaplamaz |
      | eklenti | var | `ctx.run_tool` `cad.processing.run`'ı çağırır (ADR 8057 §46), `document.write` izniyle |

31. **Sunucunun CAD izdüşümü Z'yi taşır; tek WKB kodeği kalır** (GM-31, 4 Aralık 2026; §4, §6, karar 16, 18, 19, 21,
    29; CLAUDE.md §15, ADR 0006).
    - **Kusur.**
      - Sunucunun izdüşümü yalnız noktada Z yazıyordu (çekirdeğin `ewkb.rs`'i). Z'li yol, alan, daire ve eğri
        PostGIS'te düzlemdeydi.
      - İki WKB kodeği vardı. Sunucu çekirdeğin EWKB'sini kullanıyordu; GeoPackage ve PostGIS sürücüleri veri
        sürücülerinin ISO WKB'sini.
    - **Karar.**
      - **Tek kodek veri sürücülerininkidir** (`kentos_data::geom`: `write_wkb`, `read_wkb`). `geometry-core/src/ewkb.rs`
        kalktı.
        - Baytlar SRID taşımaz; satırın SRID'ini SQL verir: yazarken `ST_GeomFromWKB(geom, srid)`, okurken
          `ST_AsBinary`. PostGIS sürücüsü de böyle yazar.
        - Sunucu veri sürücülerine bağlandı (`kentos-data`; `scripts/arch/deps.mjs`'te `server` ve `api` grupları).
      - **XYZ nesnenin izdüşümü her konumda Z taşır** (`geometry(…Z)`, `cad/projection.rs`):
        - köşe kendi Z'sini alır;
        - yayın iç noktası kenarının Z'sini açıyla alır (§3; çekirdeğin `tessellate::bulge_path_z`'si);
        - spline'ın ve NURBS'ün noktası eğrinin oradaki Z'sini alır, kirişi uzayda tolerans içindedir (karar 21;
          `spline_outline_z`, `Nurbs::tessellate_z`);
        - düzlem türü düzleminin Z'sini alır: daire, yay, elips, yazı, tarama, kılavuz, tablo, resim (karar 18);
        - ölçünün ölçülen iki noktası kendi Z'sini alır, açı ölçüsünün tepesinin Z'si yoktur (karar 16).
      - **Bir konumu Z'siz kalacak izdüşüm düzlemde yazılır.** Bu durumlar:
        - eksik kotlu eski veri;
        - açı ölçüsünün tepesi;
        - Z'li ve Z'siz listeyi bir arada tutan nesne (Z'li dış halka ile Z'siz delik, parçalar);
        - parçalarından biri Z'siz olan blok yerleştirme.
        PostGIS Z'siz konum tutamaz, bir koleksiyon da boyut karıştıramaz. Z uydurulmaz (§6), tanım her Z'yi korur.
        Kural karar 29'unkidir: Z'li ve Z'siz köşeyi birleştiren sonuç Z'siz yazılır.
      - **Bunlar düzlemde kalır.** Mimari öğeleri, raster ve nokta bulutu: Z'leri türetilir ya da dosyalarınındır (§2).
      - **Değişmeyenler.**
        - Düzlemdeki (XY) nesnenin izdüşümü: noktaları bit bit aynıdır.
        - Geometrisi kaynak olan satırın kuralı (`geometry_is_source`): nokta Z'siyle, öbürleri düzlemde. Köşesinde Z
          olan nesnenin kaynağı tanımıdır (ADR 0142).
      - **Var olan izdüşümler yeniden kurulur.**
        - Kuralların sürümü 2'dir (`PROJECTION_VERSION`).
        - `kentosd migrate` migration'lardan sonra sürümü eski satırların izdüşümünü kaynağından yeniden kurar
          (`projections::rebuild`). Her proje kendi işleminde, projenin kilidiyle kurulur. Blok yerleştirmenin
          izdüşümü projenin bloklarıyla kurulur.
        - Satırın sürümü değişmez, çünkü kaynağı değişmedi. Geometrisi kaynak olan satırda yalnız kuralın sürümü
          ilerler.
        - Yarıda kalan koşu yeniden çalıştırılınca kalanı bitirir.
        - Migration 0055 sütunların açıklamasını yazar. Sunucu her migration uygulanmadan hizmet vermez, bu yüzden
          yükseltme `kentosd migrate`'ten geçer.
        - Blok tanımı değişince yerleştirmelerin yeniden kurulan izdüşümü kuralın sürümünü de yazar. Önce yazmıyordu.
      - **Araştırma.** PostGIS belgeleri (`ST_GeomFromWKB`, `ST_AsBinary`, ISO WKB'nin Z kodları 1001 …) PostGIS
        3.6.3'te denendi:
        - `ST_AsBinary` 3B çizgiyi ISO kodu 1002 ile yazar;
        - `ST_GeomFromWKB` aynı kodu okur;
        - Z'li ve Z'siz üyeli koleksiyon reddedilir (“Dimensions mismatch in lwcollection”).
    - **Sınama.**
      - Sunucunun birim sınamaları (`cad/projection_tests.rs`, TM koordinatında):
        - yayın iç noktalarının Z'si `along`'la bit bit; düzlemi Z'siz yolunkiyle bit bit aynı;
        - eksik kotlu köşede yol düzlemde;
        - daire ve yazı düzleminin Z'sinde;
        - spline ve NURBS'ün her noktası Z'li, uçları kendi Z'leriyle;
        - Z'siz delikli alan ve tek ucu Z'li çizgi düzlemde; çok parçalı yol Z'li;
        - blok: hepsi Z'liyse koleksiyon Z'li, biri Z'sizse düzlemde.
      - Çekirdeğin sınaması: `tessellate::bulge_path_z`.
      - Gerçek PostGIS'te (`tests/all/projection_z.rs`):
        - boyut ve Z aralığı; yayın iç noktasının Z'si iki ucun arasında;
        - nesnelerin gidiş-dönüşü;
        - sürümü 1'e indirilmiş, düzleme çevrilmiş satırların yeniden kurulması (sürümleri aynı);
        - ikinci koşunun hiçbir şey bulmaması.
      - Sunucunun bütün sınamaları (`kentos-application`, `kentos-postgres`, `kentos-api`) gerçek PostGIS 3.6'da
        koştu. Kırmızı kalan üçü bu karardan önce de kırmızıydı:
        - `carriage`: geometrisi kaynak olan nokta `symbolPlace`'ini ve `symbolOf`'unu yitiriyor;
        - `job_run` ve `job_run_db`: Köşe noktalarını numarala 6 noktayla 6 ad yazısı yazıyor (ADR 9314), sınamalar 6
          nesne bekliyor.
    - **Bilerek bozmalar:**
      - Karışık Z'li izdüşüm düzleme indirilmeyince üç birim sınaması kırmızıya döndü.
      - Yayın iç noktasının Z oranı yarıya inince çekirdeğin sınaması kırmızıya döndü.
      - Yeniden kurma tanımı kaynak olan satırları seçmeyince PostGIS sınaması kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | bulutta veritabanı projesidir (§25 kural 5); nesneleri sunucunun satırlarındadır, izdüşüm onlarındır |
      | Harita, Yol, Mimari | yok | bulutta dosya revizyonudur (ADR 9196); nesne satırı yoktur, Z'ler `.kcad`'dedir (karar 16) |
      | MCP, Python, eklenti, yapay zekâ ajanı | var | nesneyi aynı sunucu komutu yazar (`project.changes`); izdüşüm sunucunundur, kanal hesaplamaz |
      | `kentosd migrate` | var | var olan izdüşümleri yeniden kurar |

32. **Koordinat dönüşümünde Z: düşey datum aynıysa geçer, değişiyorsa sorulur** (GM-32, 4 Aralık 2026; §7;
    [ADR 0519](0519-vertical-crs-and-epoch.md) §1, [ADR 0631](0631-geoid-velocity-and-vertical-statements.md) §1,
    [ADR 2500](2500-reproject-preview-shifts-and-reasons.md)).
    - **Kusur.** Katmanın koordinatlarını dönüştür (`cad.layers.reproject`) nesneleri düzlemde taşıyordu, Z'ler
      olduğu gibi kalıyordu. ED50'den TUREF'e taşımada datum ve elipsoit değişir; elipsoit yüksekliği de olduğu gibi
      kalıyordu. Ortak durumlardan ikisi bunu “kot kalır” diye bekliyordu. Bu, 2B sistemler arasında yüksekliği yolun
      dışında tutan yoldur (`push +v_3` … `pop +v_3`).
    - **Karar.**
      - **Kural tektir** (`crs_heights::object_zs`). Nesneleri bir sistemden projeninkine taşıyan her komut onu sorar.
        - Nesnelerin kotları girdiyle söylenir (`fromHeights`): projenin kotları gibi tür, düşey sistem ve geoit
          modeli. Yoksa ya da `unknown`sa bilinmiyor sayılır.
        - Projenin kotları ayarlarındandır.
      - **Z olduğu gibi geçer:**
        - iki yan aynı düşey sistemdeyse;
        - datum kaymıyorsa, kotlar söylenmese de: yalnız izdüşüm değişiyor (TUREF / TM33 → TM36) ya da yol boş
          dönüşümdür (WGS 84 → TUREF). Elipsoit yüksekliği elipsoidini korur.
      - Aynı düşey datum iki birimdeyse (MSL ft → m) Z birimle tam çevrilir.
      - **Öbür her durumda komut sorar** (`vertical_datum`, `needs_input`, yanıt `z`); hiçbir şey yazılmaz.
        - `geoid`: Z kotların yoluyla çevrilir (ADR 0631 §1). Ortometrik yan geoit modeliyle, elipsoit yüksekliği
          datum kaymasıyla çevrilir; konum da 3B yoldan geçer. İki yanın kotu söylenmiş, ızgaralar bu cihazda olmalı.
          Yoksa ret: `heights_unknown`, `geoid_required`, `vertical_unsupported`, `geoid_missing`. Yaklaşık yola
          geçilmez.
        - `drop`: nesneler Z'siz yazılır ve sayılarak söylenir (`z_dropped`).
        - Bir yanın kotu bilinmiyor ve datum kayıyorsa Z'nin ne olduğu bilinemez. Z varsayımla taşınmaz: kotlar
          söylenir ya da Z bırakılır.
      - **Yanıt sonucuyla söylenir:** `z: {how: kept | unit | geoid | dropped, objects}`. Z'li nesne yoksa alan
        yoktur, soru da sorulmaz.
      - **Sıra.**
        - Kurala uymayan girdi (`invalid_heights`) Z'li nesne olmasa da reddedilir.
        - Taşınamayan nesnenin reddi (`crs_unreached`) sorudan önce gelir: soru taşınabilen katmanda sorulur.
      - **Datum kayması çekirdeğin yolundan okunur** (`operation::shifts_datum`): Helmert ya da ızgara adımı kaydırır;
        boş dönüşüm ve izdüşüm kaydırmaz.
      - **Konum Z'siyle tek yoldan taşınır:**
        - `crs_heights::move_point`: `cad.crs.transform`'un da yoludur;
        - biçimlerin `reproject::move_entity_with`'i: nokta ve parçaları, çizginin uçları, yolların, deliklerin ve
          parçaların Z sütunları.
        - Düzlem yolu (`move_entity`) aynı yürüyüşü Z'siz çağırır.
      - **Masaüstü penceresi** Z'li katmanda iki seçim gösterir:
        - Nesnelerin kotları: Belirtilmemiş, Elipsoit yüksekliği; proje ortometrikse Projeninkiyle aynı.
        - Z'ler: Çevrilsin, Bırakılsın.
        - Her seçim planı yeniden alır. Komutun sözleri pencerenin seçimleriyle söylenir (“Z'ler › Bırakılsın”).
      - **İşlem aracı** (İşlemler › Koordinat sistemine dönüştür, `geometry.reproject`; 7 Aralık 2026) aynı kuralı
        sorar, araç kendi hesabını yazmaz:
        - İki seçenek: `heights` (Nesnelerin kotları: Belirtilmemiş, Elipsoit, Projeninki) ve `z` (Z'ler: Sorulsun,
          Çevrilsin, Bırakılsın). Üç kısa ad yan yanadır, her birinin tam cümlesi ipucundadır.
        - Araç soru soramaz: Sorulsun'da kuralın sorusu aracın ret iletisidir (`tool_failed`), sözler aracın
          seçimleriyle söylenir. Hiçbir şey yazılmaz.
        - Konum ve Z kuralın yolundan geçer (`crs_heights::move_point`); çekirdeğin `reproject_with`'i köşeyi Z'siyle
          taşır ya da Z'leri bırakır, düzlem yolu (`reproject`) Z'yi korur. Düz bir kotta duran yol aynı yolla
          giderse düz kalır.
        - Yazılan Z'li nesnelerin yolu bilgi satırıyla, bırakılan Z'ler uyarıyla sayılarak söylenir.
        - Önce araç Z'yi her durumda olduğu gibi bırakıyordu; yardım metni de çizginin köşe kotlarının taşınmadığını
          söylüyordu.
      - **Dosya alımı** (açık dönüşüm, `reproject`; 7 Aralık 2026) aynı kuralı aynı adlarla sorar (`fromHeights`,
        `z`; `import_zs::ImportZs` → `crs_heights::rule`). Alım kendi hesabını yazmaz:
        - Üç taşıma yeri: DXF ve DWG (`file_import::move_into_project`); Shapefile, GeoJSON ve KML
          (`file_import_gis`); GeoPackage ve onun yolundan geçen CSV, FlatGeobuf, Parquet ve GML
          (`file_import_gpkg::moved`). Biçimlerin `reproject_with`'i köşeyi Z'siyle taşır ya da Z'leri bırakır.
        - Z sayısı taşınan bütün nesnelerindir: taşıma katman seçiminden önce yapılır, dışarıda bırakılan katmanınki
          de sayılır. Yanıt sonuçtadır: GIS alımında `moved.z`, DXF'te `z`, GeoPackage'da tablonun `z`'si.
        - Dosyanın söylediği düşey sistem (`vertical_crs`) Z'ler değiştiyse (birim, çevirme, bırakma) yeniden
          söylenmez: söylediği artık Z'lerin ne olduğu değildir.
        - Masaüstü GIS alımının pencere dışı taşıması (`file_import_gis::premove`) aynı kurala aynı yanıtlarla gider.
          Yanıt sonradan değişirse okunan dosya yeniden okunur (`import_unreadable`, `z`).
        - Önce alım Z'yi her durumda olduğu gibi bırakıyordu: biçimlerin `reproject`'i yalnız düzlemi taşıyordu.
      - **Masaüstünün alım pencereleri** (7 Aralık 2026) aynı komutların yüzüdür. Soru ve iki seçim katman
        penceresininkiyle aynı bileşendendir (`exchange::zs`):
        - GeoJSON, Shapefile ve KML: taşıma pencere dışında yapılır (`premove`), seçimlerin yanıtlarıyla. Taşıma Z'li
          nesne bulunca ya da kural sorunca iki seçim çevirme kutusunun altında görünür. Her seçim taşımayı yeniden
          yapar; geç gelen eski yanıt bırakılır (okuma, sistem ve yanıtlar birlikte eşleşir). Soru özetin uyarı
          satırıdır, İçe aktar bekler. Z'lerin ne olacağı bilgi satırıdır, bırakma da.
        - CSV, FlatGeobuf, GeoParquet ve GML: komutun planı kopyada alınır (`zs::table_plan`). Tablonun `z`'si ya da
          kuralın sorusu iki seçimi gösterir; planın uyarıları pencerenin sözleriyle söylenir.
        - DXF ve NCZ: taşıma İçe aktar'dadır. Kuralın sorusu çevirme satırının altında, iki seçimle görünür; seçim
          izin kontrolüyle de yapılır. Büyük DXF'in ve NCZ'nin taşıması (`moved_into_project`) komutun hatasını
          koduyla verir. Bırakma uyarısı `warnings_of_move` ile büyük DXF'te komutun günlük satırına, NCZ'de ileti
          satırına yazılır.
        - Önce pencereler yanıtsız taşıyordu. Soru GIS'te alt satırda hata olarak, DXF'te `NeedsInput` dökümüyle
          görünüyordu; tablo pencereleri “okunamadı” diyordu. Koordinat notu ve komut kataloğunun üç alım açıklaması
          kotların olduğu gibi kaldığını söylüyordu; artık Z'lerin düşey datum aynıysa kaldığını, değilse sorulduğunu
          söyler.
        - **DXF ve DWG penceresi “Projenin sistemine çevir”i gösterir** (ayrı commit'le düzeldi; ADR 1109 karar 1).
          Pencere dosyanın kapsamını yalnız NCZ'de, bildirimiyle alıyordu. Dönüşümün yeri bilinmeyince kutu çıkmıyor,
          DXF'in sorusuna da pencereden varılamıyordu. Artık okuma DXF'te ve DWG'de de kapsamı verir
          (`CrsQuestion::extent`); dosya sistemini söylemediği için seçim değişmez. İzin denetimi de kutuyu pencere
          gösterdiğinde tanır. İki DXF sınaması kutuyu bu denetimle işaretler; düzeltmeden önce kırmızıydılar.
    - **Araştırma.**
      - PROJ 2B sistemler arası Helmert'te yüksekliği `push +v_3` ve `pop +v_3` ile yolun dışında tutar; çıktının
        üçüncü bileşeni girdininkidir (https://proj.org/en/stable/operations/conversions/push.html). Gerekçe:
        EPSG'nin Helmert'i 2B tanımlıdır; 3B sistemde elipsoit yüksekliği yine dönüştürülmelidir
        (https://lists.osgeo.org/pipermail/proj/2025-May/011845.html).
      - ArcGIS Pro'nun Project aracı Z'yi yalnız Vertical seçilirse ve girdinin düşey sistemi tanımlıysa dönüştürür
        (https://support.esri.com/en-us/knowledge-base/how-to-project-vertical-datum-for-elevation-data-using--000026499,
        BUG-000153076). Dönüşüm bulunamazsa araç uyarıyla çalışır, Z'ler değişmez
        (https://community.esri.com/t5/arcgis-pro-questions/trouble-with-vertical-transformations/m-p/1514948).
      - QGIS 3.38 projeye düşey sistemi yalnız üstveri olarak ekledi
        (https://github.com/qgis/QGIS-Documentation/issues/8999). 3.40'ta tanıma ve 3B görünüm Z'yi projenin datumuna
        çevirir; işlem araçları Z'yi düşey dönüşümsüz kullanır
        (https://lists.osgeo.org/pipermail/qgis-psc/2024-October/010344.html).
      - KentOS kararı: varsayılan yol yoktur. Z yalnız düşey datumu aynı kaldığında olduğu gibi geçer. Öbür durumda
        sessiz koruma da sessiz dönüşüm de olmaz, sorulur.
    - **Sınama.**
      - `cad.layers.reproject.json` (`scripts/fixtures/layer_crs_cases.py`), 24'ten 29'a:
        - iki yanın kotu söylenmemişken eski pafta ve kotlu çizgi sorar, plan da sorar;
        - `z: drop` noktayı ve çizgiyi Z'siz yazar, geri alma Z'leri getirir;
        - `geoid` iki retle (`heights_unknown`); kurala uymayan girdi Z'siz katmanda da reddedilir.
      - `cad.layers.reproject.z.json` (yeni, `scripts/fixtures/layer_reproject_z_cases.py`, 22 durum). Proje Antalya
        kotunda, sentetik TG geoidiyle:
        - projeninkiyle aynı düşey sistem;
        - elipsoit yüksekliği geoide: PROJ'un ızgaralı boru hattı, ikinci yol olarak PROJ'un 3B işlemi ve betiğin
          kendi N'i (1e-6 m). 875 m'de 3B yolun konumu düzlem yolununkinden 15 mm ayrılır;
        - iki ortometrik sistem iki geoitle; elipsoit yüksekliğindeki projeye 3B Helmert; birim;
        - datum kaymayan iki yol; Z'li çizgi ve delikli alan; Z'siz katman;
        - dört ret ve kurala uymayan girdi.
      - Eski kod bu durumların hiçbirini veremezdi: Z'yi her durumda olduğu gibi bırakıyordu, `fromHeights` ve `z`
        yoktu.
      - Masaüstü (`reproject_window_tests`): pencerenin sorusu ve Bırakılsın'ın planı ortak durumunkidir.
        Projeninkiyle aynı izin kontrolüyle seçilir, Uygula durumun nesnelerini yazar. Resimler açık ve koyu temada
        (`.run/gui-evidence/yeniden-izdusur-2500/2-…`, `4-…`).
      - İşlem aracı: `fixtures/processing/v1/geometry.json` (`scripts/fixtures/geoprocess_cases.py`), 31'den 37'ye.
        - `geometry-z.kcad`'de (kotlar söylenmemiş) eski yol: araç sorar, Bırakılsın Z'siz yazar, Çevrilsin
          reddedilir.
        - Yeni `geometry-z-kot.kcad` aynı çizimdir, projenin kotları Antalya kotu ve sentetik TG geoidi. Durumları:
          - nesnelerinki söylenmemişken araç projenin kotlarını anarak sorar;
          - Projeninki'nde Z'ler olduğu gibi kalır;
          - Elipsoit'te araç sorar;
          - Elipsoit ve Çevrilsin'de köşeler PROJ'un ızgaralı boru hattıyla gider, ikinci yol PROJ'un 3B işlemi ve
            betiğin kendi N'idir (1e-6 m). Sonuç 1e-6 m içinde tutar.
        - İşlem sınamaları `fixtures/geoid/v1`'in ızgaralarını cihazın kitaplığı gibi kaydeder. Pencere ve komut
          eşdeğerliği her durumu iki yoldan oynar.
        - Pencerenin resmi açık ve koyu temada: `.run/gui-evidence/isleme-donustur-z/`.
      - Dosya alımı (`scripts/fixtures/gis_import_cases.py`, `csv_exchange_cases.py`, `dxf_import_command_cases.py`):
        - `file.import.geojson.json` 35'ten 44'e. Elle yazılmış `kotlu-ed50.geojson` ED50 / TM36'dadır: Z'li nokta, yol
          ve alan, Z'siz nokta. Durumlar:
          - üç soru: iki yanın kotu söylenmemiş, yalnız projeninki söylenmiş, elipsoit yüksekliği yanıtsız;
          - plan da sorar;
          - `drop` uyarıyla Z'siz yazar; kotlar söylenmeden `geoid` reddedilir (`heights_unknown`);
          - projeninkiyle aynı düşey sistemde Z'ler olduğu gibi kalır;
          - elipsoit yüksekliği `geoid` ile TG-20 geoidinden Antalya kotuna gider (katmanın durumlarının
            `through_geoids`'i: PROJ'un ızgaralı boru hattı, ikinci yol, 1e-6 m). Z'siz nokta yalnız konumuyla;
          - kurala uymayan girdi (`invalid_heights`).
        - `file.import.shp.json` 52'den 53'e: ED50 projesine TUREF dosyasının Z'li noktaları sorulur; `z: drop`
          datum dönüşümüyle Z'siz yazar.
        - `file.import.csv.json` 21'den 23'e: elle yazılmış `kotlu-ed50.csv` (`srid: 2322`) sorulur; `drop`'ta konumlar
          PROJ'un EPSG yoluyla, nesneler Z'siz.
        - `file.import.dxf.json` 64'ten 67'ye: `z.dxf` (metre, ED50 / TM36'nın sayıları) sorulur; `drop`; TUREF /
          TM33'ten datum kaymadığından Z'ler olduğu gibi.
        - On bir eski durum, WGS 84'ten (boş dönüşüm) ve WGS 84 / UTM 36N'den Z'lerin olduğu gibi kaldığını
          `moved.z`'de söyler (Shapefile 2, GeoJSON 3, KML 6).
        - Yetenekler: on alım komutu altı Z kodunu (`capabilities::ZS`) ve `z_dropped`'u anar. Bir alımın durumunun
          vermediği kodun gerekçesi ortaktır (`UNREACHED_SHARED`): kural tek yoldur, kodları yukarıdaki dört komutun
          ve `cad.layers.reproject.z`'nin durumları verir.
      - Alım pencereleri (`exchange::zs_tests`, altı sınama) durumların çizimlerinde, kullanıcı gibi sürülür; sonuç
        durumun nesneleridir (alanlar bütün, 1e-6 m):
        - GeoJSON: soru durumun kodu ve sözüdür, İçe aktar bekler; Bırakılsın Z'siz alır. Projeninkiyle aynı Z'leri
          tutar. Elipsoit yüksekliği ve Çevrilsin geoitten geçer.
        - CSV: yanına ED50 / TM36'yı söyleyen .prj konur. Soru pencerenin sözleriyle söylenir; Bırakılsın'ın planı
          uyarısıyla gelir, İçe aktar durumun satırlarını alır.
        - DXF: İçe aktar sorar ve yazmaz; Bırakılsın izin kontrolüyle seçilir. TM33'ten Z'ler sorulmadan kalır.
        - Resimler açık ve koyu temada: `.run/gui-evidence/gm-32-alim/`.
    - **Bilerek bozmalar:**
      - Bilinmeyen yanda datum kayarken Z geçirilince altı soru durumu kırmızıya döndü.
      - Deliğin Z'leri kopyada taşınınca kotlu delikli alanın durumu kırmızıya döndü.
      - Araç Bırakılsın'da Z'leri bırakmayınca Bırakılsın durumu iki koşuda da (pencere ve kopya) kırmızıya döndü.
        Çekirdekte Z sütununu bırakmamak bir şey değiştirmedi: Z'leri hep eksik sütun Z'siz yazılır.
      - Alımın geoit durumunda beklenen Z 1 mm değiştirilince durum kırmızıya döndü. Bulunan 885,1622414567 m,
        başvurunun 885,1622414632 m'sinden 6,5·10⁻⁹ m ayrıdır.
      - Alım pencereleri:
        - GIS penceresi Z'lerin yanıtını taşımaya vermeyince GeoJSON'un Bırakılsın ve geoit sınamaları kırmızıya döndü.
        - Nesnelerin kotları verilmeyince Projeninkiyle aynı ve geoit sınamaları kırmızıya döndü. DXF penceresi
          yanıtı vermeyince DXF sınaması kırmızıya döndü.
        - Pencerenin sözleri komutunkine çevrilmeyince CSV ve DXF sınamaları kırmızıya döndü. İlk yazımda beklenen söz
          de aynı işlevle kuruluyordu ve bozmayı yakalamadı; sınama sözü artık kendisi yazar.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol | var | katman menüsünün Koordinat sistemi ▸ Dönüştür'ü bu üç modülün profilindedir |
      | Mimari | yok | Mimari'nin profilinde katmanın koordinat sistemi yoktur; bina yerel sistemde çizilir |
      | MCP, yapay zekâ ajanı | var | `cad.layers.reproject` aynı girdiyle (`fromHeights`, `z`); kanal soruyu yanıtla yeniden çağırır |
      | Python | var | `layers.reproject(from_heights=…, z=…)`; SDK yeniden üretildi, kanal Z hesaplamaz |
      | eklenti | var | eklenti API'si aynı komutu çağırır |

      İşlem aracı (`geometry.reproject`):

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol | var | aracın modül kümesi `SHARED`'dır |
      | Mimari | yok | bina yerel sistemde çizilir; araç Mimari'nin araç kutusunda yoktur |
      | MCP, Python, yapay zekâ ajanı | var | `cad.processing.run` aynı aracı aynı seçeneklerle (`heights`, `z`) koşar; eşdeğerlik sınaması pencereninkiyle aynı çizimi ister |
      | eklenti | var | eklenti `cad.processing.run`'ı çağırır |
      | sunucu işi | var | araç `Target::Worker`'dır; ızgara sunucunun kitaplığında değilse Çevrilsin `geoid_missing` ile durur |

      Dosya alımı (`file.import.dxf`, `.dwg`, `.shp`, `.geojson`, `.kml`, `.gpkg`, `.csv`, `.fgb`, `.parquet`,
      `.gml`):

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol | var | projenin koordinat sistemi vardır; alımın açık dönüşümü üç modülde de aynı komuttur |
      | Mimari | yok | bina yerel sistemde çizilir; çevrilecek sistem olmadığından `reproject` `crs_mismatch` ile reddedilir, koordinatlar olduğu gibi alınır |
      | MCP, yapay zekâ ajanı | var | `file.import.*` aynı girdiyle (`fromHeights`, `z`); `jobs.start`'ın tanımı onları anar, kanal soruyu yanıtla yeniden çağırır |
      | Python | var | SDK'nın alım işlevleri `from_heights` ve `z` alır; kanal Z hesaplamaz |
      | eklenti | yok | dosya işleri eklentiye kapalıdır |
    - **Kalan** (aynı kural, sonraki dilimler):
      - FlatGeobuf, GeoParquet ve GML pencereleri CSV'ninkiyle aynı yoldan geçer (`zs::table_plan`, `zs::choices`).
        Başka datumda Z'li sınama dosyaları yoktur; yolları CSV'nin sınamasıyla sınanır.
      - DXF'in `plan`'ı ve `validate`'i taşımayı koşmaz (önceden de); soru `execute`'ta gelir.
      - Bağlı katman (`fresh`) satırlarını sonra satır satır taşıdığından Z'leri düzlemde kalır.
      - WGS 84'e dışa aktarımın Z'si: karar 33.
33. **WGS 84'e dışa aktarımda Z: biçimin kotu kuralın hedefidir** (GM-32, 7 Aralık 2026; karar 32;
    [ADR 0222](0222-kml-gpx-and-explicit-transformation.md) §5, §7, [ADR 0560](0560-maplibre-style-exchange.md)).
    - **Kusur.** Katmanı dışa aktar (`cad.layers.export`) GeoJSON'u ve KML'i WGS 84'e yazarken konumu taşıyor, Z'yi
      olduğu gibi yazıyordu. GeoJSON'un yüksekliği WGS 84 elipsoit yüksekliği, KML'inki EGM96 kotudur. Antalya
      kotundaki bir proje Z'sini elipsoit yüksekliği diye yazıyordu: örnek noktada 1043,25 m'lik kot elipsoit
      yüksekliği olarak 1073,19 m'dir (N = 29,94 m). MapLibre stilinin yanına yazılan GeoJSON da kotu olduğu gibi
      yazıyordu.
    - **Karar.**
      - **Biçimin kotu kuralın hedefidir** (`export_zs::ExportZs`, karar 32'nin çekirdeği `crs_heights::between`).
        Kaynak projenin kotlarıdır; komut kendi hesabını yazmaz.
        - GeoJSON: WGS 84 elipsoit yüksekliği.
        - KML: EGM96 kotu (EPSG:5773). KentOS'ta EGM96'ya çeviren geoit modeli yoktur: `geoid` yanıtı
          `vertical_unsupported` ile reddedilir, ileti GeoJSON'u önerir. EGM96 kotundaki proje aynı düşey sistemdedir,
          Z'leri olduğu gibi yazılır.
        - GPX 1.1 `ele`: metredir, düşey datum söylemez. Projenin kotları olduğu gibi yazılır; başka birimdeyse
          metreye çevrilir. Soru yoktur.
      - **Z olduğu gibi geçer** karar 32'nin koşullarında: aynı düşey sistem; datum kaymıyorsa kotlar söylenmese de.
        TUREF'ten WGS 84'e yol boş dönüşümdür: elipsoit yüksekliğindeki TUREF projesi GeoJSON'a olduğu gibi yazılır.
      - **Öbür durumda komut sorar** (`vertical_datum`, `needs_input`, yanıt `zMove`); hiçbir şey yazılmaz.
        - `geoid`: konum ve kot kotların yoluyla (geoit modeli; ED50'de 3B Helmert). WGS 84 projesinde konum aynı
          kalır, yalnız kot çevrilir.
        - `drop`: nesneler Z'siz yazılır ve sayılarak söylenir (`z_dropped`).
        - Retler karar 32'ninkilerdir: `heights_unknown`, `geoid_required`, `geoid_missing`,
          `vertical_unsupported`. Yolu `zMove`'dur.
        - Yanıtın adı `zMove`'dur: dışa aktarımda `z` Z'nin yazılıp yazılmayacağıdır (`z: false` sormaz).
        - `zMove` yalnız WGS 84'e yazan hedefte vardır. Projenin koordinatlarıyla GeoJSON, Shapefile, GeoPackage,
          PostGIS ve CSV kotları projenin kotlarıyla yazar ve `zMove`'u reddeder (`invalid_option`).
      - **Sayım.** Çizim katmanında Z'li nesneler okunarak sayılır. Veri katmanının satırları sorudan önce
        okunmaz: Z'si isteğe bağlı sütun sorunun konusudur (“tablosunun satırları Z'li de Z'siz de olabilir”).
        Sonucun `z`'si (`how`: `kept`, `unit`, `geoid`, `dropped`; `objects`) yazılan Z'li satırları sayar.
      - **Yazıcılar Z'yi tek adımda taşır** (`kentos_formats::wgs84::Zs`: `Kept`, `Moved`, `Dropped`). Yazıcı
        köşeyi Z'siyle çağıranın yolundan (`crs_heights::move_point`) geçirir; bırakılan Z'ler raporun “Bırakılan Z”
        notuyla sayılır.
      - **MapLibre** (`file.export.maplibre`): Z'ler yazılmaz ve katman başına sayılarak `export_losses` ile söylenir.
        MapLibre GeoJSON kaynağını iki boyutlu karolara çevirir, kotu çizmez. Soru yoktur: bu GeoJSON stilin
        kaynağıdır, veri değişimi değildir.
      - **Masaüstü** (7 Aralık 2026, ikinci dilim). Pencereler kuralı komutun çekirdeğinden sorar; kendi hesaplarını
        yazmaz.
        - **Farklı kaydet…** (KML; projenin koordinatları istenmemiş GeoJSON) komutu koşar. Komutun sorusu pencerenin
          altında söylenir. Z boyutu'nun altında **Z'ler** (Çevrilsin, Bırakılsın) açılır, seçim `zMove` olarak
          gider. Başka biçimde yanıt gönderilmez. `layer_export::written` hatayı komutun hatası olarak verir; pencere
          kodundan soruyu tanır.
        - **GeoJSON, KML/KMZ ve GPX dışa aktar** pencereleri çizimin kapsamını biçimlerin yazıcılarıyla yazar.
          Dışa aktar önce kuralı iş parçacığında sorar (`zs::export_rule` → `ExportZs::of`). Z'li nesneleri
          yazıcıların kendi geometri kuralı sayar (`kentos_formats::wgs84::with_z`). Soruda hiçbir şey yazılmaz:
          ileti pencerede kalır, Z'ler açılır. Yanıtla yazılan dosyanın raporu ne olduğunu söyler; bırakılan Z'ler
          komutun uyarısıyla da söylenir.
        - GeoJSON penceresinde kural yalnız WGS 84'e yazarken geçer: WGS 84'e çevrilen ya da WGS 84 projesinin
          dosyası. Projenin koordinatlarıyla yazılan dosya kotları projeninkiyle yazar. GPX hiç sormaz.
        - Komutun `zMove: …` sözleri pencerede seçimin adıyla söylenir: “(Z'ler › Bırakılsın)”, “(Z'ler › Çevrilsin”
          (`zs::words`). Özet satırı biçimin kotunu söyler: “Kotlar olduğu gibi yazılır” yerine GeoJSON'da WGS 84
          elipsoit yüksekliği, KML'de EGM96 kotu, GPX'te projenin kotu (metre).
    - **Araştırma.**
      - RFC 7946 §4: üçüncü konum öğesi WGS 84 başvuru elipsoidinin üstündeki ya da altındaki metre cinsinden
        yüksekliktir (https://www.rfc-editor.org/rfc/rfc7946#section-4). 7261 numaralı düzeltme önerisi (2022)
        EGM2008 geoidini önerir; durumu “Reported”dır, kabul edilmedi (https://rfc-editor.org/errata/eid7261).
        KentOS yayımlanmış metni izler.
      - OGC KML 2.2 (07-147r2): koordinatların sistemi `LonLat84_5773`'tür; yükseklik WGS 84 EGM96 geoidinden ölçülür
        (https://portal.ogc.org/files/27811). `absolute` deniz seviyesinden yüksekliktir.
      - GPX 1.1: `ele` noktanın metre cinsinden yüksekliğidir; şema düşey datum söylemez
        (https://www.topografix.com/GPX/1/1/#type_wptType).
      - MapLibre: GeoJSON kaynağı yüksekliği olmayan vektör karoya çevrilir
        (https://github.com/maplibre/maplibre-style-spec/issues/62). Yeni karo biçimi 3B koordinatı araştırır, henüz
        stilin kaynağı değildir (https://github.com/maplibre/maplibre-tile-spec).
    - **Sınama.**
      - `cad.layers.export.wgs84.json` (yeni, `scripts/fixtures/layer_export_wgs84_z_cases.py`, 21 durum). Proje
        TUREF / TM36, Antalya kotu, sentetik TG geoidi:
        - GeoJSON sorar, plan da sorar; `geoid` PROJ'un ızgaralı boru hattıyla ve betiğin kendi N'iyle (1e-9 m);
          `drop` Z'siz ve uyarıyla; Z'li ve Z'siz noktalarda yalnız Z'li olan sayılır;
        - veri katmanının Z'si isteğe bağlı sütunu adıyla sorulur;
        - elipsoit yüksekliğindeki ve kotları söylenmemiş TUREF projesi sorulmadan olduğu gibi;
        - ED50 projesinin elipsoit yüksekliği 3B Helmert'le (PROJ'un 3B işlemi); kotları söylenmemiş ED50 sorar,
          `geoid` reddedilir;
        - WGS 84 projesinde konum aynı, kot geoitle;
        - `geoid_required`, `geoid_missing`; KML'de Antalya kotu ve elipsoit yüksekliği sorar, `geoid` reddedilir,
          `drop` yazar; EGM96 kotundaki proje olduğu gibi;
        - `z: false`, Z'siz katman, projenin koordinatlarıyla GeoJSON ve Shapefile (`invalid_option`).
        - GeoJSON geri okunur, sayılar 1e-8 içinde (derecede yaklaşık bir milimetre). Python koşucusu aynı dosyayı
          oynar.
      - Biçimler: `wgs84_write::a_writer_drops_or_turns_the_zs_it_is_told` (GeoJSON, iki GPX) ve
        `kml::the_writer_drops_or_turns_the_zs_it_is_told` (üç KML). Her girdi üç yoldan yazılır ve geri okunur;
        bırakılan Z'lerin sayısı Z'li nesnelerinkidir.
      - MapLibre: `maplibre::zs_are_left_out_of_the_geojson_and_said`.
      - Biçimlerin iki sınaması `with_z`'nin saydığını yazıcının bıraktığı Z'li nesne sayısıyla karşılaştırır.
      - Masaüstü (`exchange::zs_export_tests`, ortak durumların çizimi, veri katmanı çıkarılarak):
        - GeoJSON penceresi sorar, dosya yazılmaz. Bırakılsın Z'siz yazar ve uyarır; Çevrilsin Z'yi geoitle çevirir.
          İki dosya da durumun geri okunan dosyasıdır (1e-8).
        - KML penceresi sorar; Çevrilsin komutun `vertical_unsupported` iletisiyle reddedilir; Bırakılsın
          `altitudeMode`'suz yazar.
        - GPX projenin kotlarını sormadan yazar.
        - Farklı kaydet'te komutun sorusu aynen gelir, Z'ler açılır. Bırakılsın `zMove: drop` gönderir; dosya
          durumunkidir. Shapefile'a geçince Z'ler kapanır, yanıt gönderilmez.
        - Resimler: `zs_export_tests::screens`, `.run/gui-evidence/gm-32-disa/`.
    - **Bilerek bozmalar:**
      - Yazıcı `geoid` yanıtında Z'yi çevirmeyince dört durum kırmızıya döndü.
      - `Dropped` Z'yi tutunca iki biçim sınaması kırmızıya döndü.
      - MapLibre Z'yi tutunca sınaması kırmızıya döndü.
      - Python koşucusu geri okunan Z'ye eklenen 1e-6'yı ve değiştirilen bir iletiyi yakaladı.
      - `with_z` Z'siz geometrileri de sayınca biçimlerin iki sınaması kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, Yol, CBS | var | katman menüsünün Dışa aktar ▸ Farklı kaydet…'i bu üç modülün profilindedir |
      | Mimari | yok | katman menüsünde Dışa aktar yoktur; bina yerel sistemde çizilir, WGS 84'e yol yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.layers.export` aynı girdiyle (`zMove`); kanal soruyu yanıtla yeniden çağırır |
      | Python | var | `layers.export(z_move=…)`; SDK yeniden üretildi, kanal Z hesaplamaz |
      | eklenti | yok | dosya işleri eklentiye kapalıdır |

      MapLibre (`file.export.maplibre`): yalnız CBS'de (başka programların stil dosyaları CBS'nindir, ADR 9316);
      MCP, yapay zekâ ajanı ve Python aynı komutla, eklenti yok (dosya işi).

      GeoJSON, KML/KMZ ve GPX dışa aktar pencereleri (`file.export.geojson`, `.kml`, `.gpx`):

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, CBS | var | üç pencere iki modülün komut kümesindedir (`catalog/v1/modules.json`) |
      | Yol | yok | Yol'un komut kümesinde bu pencereler yoktur; katman menüsünün Farklı kaydet…'i aynı kuralı sorar |
      | Mimari | yok | bina yerel sistemde çizilir, WGS 84'e yol yoktur |
      | MCP, Python, yapay zekâ ajanı | var | aynı iş `cad.layers.export`'la (`zMove`, `z_move`); pencere ile komut kuralı aynı çekirdekten sorar (`ExportZs`) |
      | eklenti | yok | dosya işleri eklentiye kapalıdır |
34. **3B uzunluk köşe köşe ve tek yuvarlamayla; Taşı'nın isteğe bağlı `dz`'si** (GM-33, 7 Aralık 2026; §7, karar 3,
    19; [ADR 0142](0142-vertex-elevation.md), [ADR 0149](0149-measurement-accuracy-and-display-rounding.md)).
    - **Kusur.** `elevation::length_3d` düz kenarın 3B uzunluğunu iki kez yuvarlıyordu: önce düzlem uzunluğu
      (`hypot(Δx, Δy)`), sonra onunla yükseliş. (0,0,0)–(1,1,1) kenarı √3'e en yakın çift duyarlıklı sayı olan
      1,7320508075688772 yerine 1,7320508075688774 çıkıyordu; harita koordinatındaki kotlu kenarda da aynısı oluyordu.
      Ölçü durumlarının uzunluk sınırı (1e-9 m + göreli 1e-12) farkı örtüyordu.
    - **Karar.**
      - **3B uzunluk köşe köşe hesaplanır.** Düz kenar `kentos_num::hypot3(Δx, Δy, Δz)` ile bir kez yuvarlanır. Yayda
        düzlemdeki yay uzunluğu ve iki ucun yükselişi kullanılır (`hypot(r·|θ|, Δz)`). Farklar önce, kullanıcının
        koordinatlarından alınır. Düzlem uzunluğu ve alan kayıt ölçüsü olarak kalır (ADR 0142 §4).
      - **Taşı'nın `dz`'si.** `cad.entities.transform` komutunda `Transform::Move { dx, dy, dz? }` biçimindedir; birimi
        uzunluktur (`x-unit length`). Nesnenin tuttuğu her Z `dz` kadar yükselir (`Shape::raise_z`):
        - noktanın ve parçalarının Z'si;
        - çizginin ve ölçünün iki ucu;
        - yolun köşeleri, delikleri ve parçaları dahil;
        - spline ve NURBS noktaları;
        - düzlemdeki türün düzlemi.

        Bu, blok parçasını yerleştirmesinin düzlemiyle kaldıran kuralın aynısıdır (karar 19). Eksik Z eksik kalır
        (§6).
      - **Z'siz nesne** düzlemde taşınır ve Z'siz kalır. Komut bunları sayar ve söyler (`z_not_moved` uyarısı, yolu
        `transform.dz`). Mimari'nin yapı öğeleri de bunlardandır: Z'leri kat kotundan türetilir (§2), `dz` onları
        kaldırmaz.
      - **Sınırlar:**
        - `dz` 0 ya da verilmemişse Z'ler kalır, uyarı yoktur.
        - Sonlu olmayan `dz` `not_finite`'tir, yolu `transform.dz`'dir; önce `dx` ve `dy` denetlenir.
        - `dz` bir Z'yi en büyük çift duyarlıklı sayının ötesine taşırsa hiçbir şey yazılmaz (taşma denetimi).
      - **Kopyala** aynı girdiyi alır: kopyaların Z'si yükselir, asıllar yerinde kalır.
      - **Ölçekle, Döndür ve Aynala Z'ye dokunmaz** (§7, karar 3). Bugünkü davranış bir ortak durumla sabitlendi.
      - **Masaüstünün Taşı ve Kopyala araçları** yer değiştirmenin yazılışında üçüncü uzunluğu alır: `dY,dX,dZ`
        (`point_text::split_rise`). Ayırıcılar koordinat girişininkilerdir.
        - İstem: “yer değiştirmeyi yazın: dY,dX ya da dY,dX,dZ”.
        - Enter'ın önerisi son yazılanı üç bileşeniyle verir.
        - Başarı satırı yükselişi `ΔZ` diye söyler.
        - Kutupsal yazılış (`<`) düzlemdedir.
    - **Sınama.**
      - Çekirdek:
        - `elevation::a_straight_edge_in_space_is_rounded_once`: √200, √3, 13 ve harita koordinatında √3;
        - `point_text::a_displacement_s_rise_is_its_third_length`.
      - Ölçü durumları (`scripts/fixtures/measure_cases.py`, mpmath, 50 basamak, iki başlangıçta). Sayı 224'ten 236'ya
        çıktı.
        - El hesabıyla dört kenar sınırsızdır: sonuç en yakın çift duyarlıklı sayı olmalıdır.
        - İnip çıkan kapalı karenin çevresi ve 5π yükselen yarım daire uzunluk sınırıyla sınanır.
      - Ortak durumlar (`cad.entities.transform.json`, `scripts/fixtures/transform_command_cases.py`). Sayı 64'ten
        72'ye çıktı:
        - `dz`'li Taşı: nokta, çizgi, yol, eksik kotlu alan ve deliği, daire, yazı, eğimli ölçü. Z'siz çizgi söylenir,
          kilitli katmandaki nesne kalır, iş tek adımda geri alınır.
        - `dz`'li Kopyala.
        - `dz` 0 ya da verilmemiş.
        - Yalnız Z'siz nesneler.
        - Sonlu olmayan `dz`.
        - Z taşması.
        - Plan.
        - Ölçekle, Döndür ve Aynala Z'ye dokunmaz.

        Python koşucusu aynı dosyayı oynar.
      - Araç: `transform_rules::a_typed_rise_raises_the_zs_and_says_the_objects_without`.
    - **Bilerek bozmalar:**
      - `length_3d` iki kez yuvarlayınca birim sınaması ve dört ölçü durumu (√3 ve kotlu kısa kenar, iki başlangıçta)
        kırmızıya döndü.
      - `raise_z` kaldırılınca dört ortak durum kırmızıya döndü.
      - Araç yükselişi yok sayınca aracın sınaması kırmızıya döndü.
      - `split_rise`'ın sonucu bozulunca birim sınaması kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol, CBS | var | Taşı ve Kopyala (`tool.move`, `tool.copy`) dört modülün komut kümesindedir (`catalog/v1/modules.json`). Mimari'nin yapı öğeleri `dz` almaz ve sayılarak söylenir (Z'leri kat kotundan gelir) |
      | MCP, yapay zekâ ajanı | var | `cad.entities.transform` aynı girdiyle (`dz`) |
      | Python | var | `MoveTransform(dx=…, dy=…, dz=…)`; SDK yeniden üretildi, kanal Z hesaplamaz |
      | eklenti | var | aynı komut, `run` ile ve `document.write` izniyle |
35. **Yeni nesnenin boyutu: “Z ile çiz”, veri katmanının sütunu, Mimari'de türetme** (GM-25, 7 Aralık 2026; §4,
    karar 16).
    - **Önce.** Çizgi, Çoklu çizgi ve Kapalı alan yeni nesneyi her zaman Z'siz yazıyordu. Kotlu noktaya kenetlenen uç
      Z almıyordu, Z'li veri katmanına çizilen nesne de Z'siz kalıyordu. `cad.line.create`, `cad.polyline.create` ve
      `cad.polygon.create` noktanın `z`'sini almıyordu.
    - **Karar.**
      - **Kim karar verir** (`ZMode`, `crates/native/interaction/src/core/draw_z.rs`):
        - **Veri katmanı.** Etkin katman veri katmanıysa onun geometri sütunu karar verir; program ne olursa olsun
          böyledir (GeoPackage z bayrağı, PostGIS türü). Z'li sütunda her yeni nesne Z'lidir ve istem “Z'li katman:
          köşeler Z alır” der. Z'siz sütunda nesne Z'sizdir.
        - **Kullanıcının seçimi.** Öbür katmanlarda kullanıcı “Z ile çiz (Z)”i seçer. Seçenek yalnız onu sunan
          programda vardır: Harita, Yol ve modülü henüz belli olmayan proje (`ToolOption::DrawZ`, profilin
          `left_out`'u). Açılışta kapalıdır ve araçlar arasında hatırlanır (`Memory.draw_z`). Z tuşu seçimi çevirir
          ve ne olacağını söyler: “Z ile çiz açık: her köşe kenetlendiği noktanın Z'sini, kenet Z vermezse çalışma
          kotunu (810.000) alır.”
        - **Sunmayan program Z'siz çizer.** Mimari'de yapı öğelerinin Z'si kat kotundan türetilir (§2). CBS'de veri
          katmanı dışındaki katmanlar Z'siz kalır.
      - **Köşenin Z'si.** Köşe kenetin yerindeyse kenetlenen nesnenin oradaki Z'sini alır: köşeninkini, noktanınkini
        ya da düzlemdeki türünkini (`elevation::elevation_at`). Öbür köşeler çalışma kotunu alır: serbest tık,
        yazılan nokta ve aracın kurduğu nokta (İzle, Akış). Köşenin yerinde arama yapılarak Z okunmaz.
      - **Seçenek yalnız nokta adımlarında görünür.** Yay, uzunluk, genişlik ve akış adımı sorularında yoktur. Z
        açıkken imleç etiketi sıradaki köşenin alacağı Z'yi gösterir: “Z 813.150”.
      - **§4'ün “ilk kenetin Z'sinden gelir”i yapılmadı.** Boyut ilk kenete göre kendiliğinden değişseydi kullanıcı
        Z'li mi çizdiğini istemden okuyamazdı. Bu, §4'ün ilk ilkesine (sessiz sonuç olmaz) aykırıdır. plan/geometri.md
        GM-25 de seçimi yazar: seçim istemde görünür, Z tuşuyla değişir.
      - **Komutlar.** `cad.line.create` (`a`, `b`), `cad.polyline.create` ve `cad.polygon.create` (`pts`,
        `holes[].pts`) noktanın `z`'sini alır (karar 16'nın `Coord`'u). Ya her nokta Z taşır ya hiçbiri:
        - Z'si `null` olan nokta ya da karışık liste `invalid_input`'tur; yolu eksik Z'ninkidir (`pts[1].z`).
        - Sonlu olmayan Z `not_finite`'tir; köşenin önce x'i ve y'si, sonra z'si denetlenir.
        - Alanın delikleri dış halkanın boyutundadır.
        - Z'li alanda katmandan kaçınan ya da komşuya bağlanan `rules` reddedilir (`invalid_input`), çünkü bu
          kuralların Z kuralı yoktur. Hiçbir şeyi değiştirmeyen boş kurallar yazılır.
        - Eski biçimde deliğin `zs`'i köşe sayısını tutmazsa reddedilir.

        Masaüstünün araçları, Python, MCP ve ajan aynı komutu yazar; kanal Z hesaplamaz.
    - **Kalan.** Sürdür'ün ve Biçim değiştir'in çizdiği noktalar Z ile çiz'i almaz; karar 10 geçerlidir, Z'li yolda
      eksik Z'li köşe olurlar. Plan maddesi yeni nesnenin boyutunu yazar; düzenlenen nesneye çizilen noktanın Z'si
      ayrı karardır.
    - **Sınama.**
      - Araç (`draw_z`, `kentos-interaction --test all`), sekiz sınama:
        - seçimin çevrilmesi ve iletisi;
        - kenetin ve çalışma kotunun Z'si, etiketlerle (“Z 12.500”, “Z 7.000”);
        - kapalıyken Z'siz çizim;
        - Çoklu çizgi ve alanın köşelerin Z'sini alması;
        - yazılan noktanın çalışma kotunu alması;
        - sunmayan programın Z'siz çizmesi;
        - veri katmanının sütununun kararı;
        - seçeneğin yalnız nokta adımlarında görünmesi.

        İstemleri sabitleyen araç sınamaları ve dört iz dosyası (13 istem) seçimle güncellendi. Zemini CBS projesi olan
        üç iz (`point-calc-extras`, `template-draw`, `template-group`) değişmedi: `kentos-cad`'de CBS'nin profili
        seçeneği sunmaz. Dört izin seçenek listesi (`line-chain`, `polygon-accept`, `polyline-arc`, `right-angle`; 15
        adım) bu dilimde gözden kaçtı: bütün izleri oynatan `every_trace_passes_in_every_variant` (`kentos-cad`) son
        takımda üç varyantta da kırmızıydı. Adımların beklediği seçeneklerin sonuna “Z” eklendi.
      - Ortak durumlar (`scripts/fixtures/create_z_cases.py`, `--check`): `cad.line.create.z.json` 22,
        `cad.polyline.create.z.json` 21, `cad.polygon.create.z.json` 25 durum. Kapsananlar: sıra, geri al ve yinele,
        kilitli ve gizli katman, karışık liste, `null` Z, sonlu olmayan Z, delikler ve kurallar. Python koşucusu aynı
        dosyaları oynar.
      - MCP: `new_zs::an_agent_draws_a_line_a_polyline_and_an_area_with_zs`.
      - Modül matrisi (`kentos-cad`, `module_surface_tests`): Harita, Yol ve modülsüz proje seçeneği sunar; Mimari ve
        CBS sunmaz. Çizgi'nin istemi bunu her programda gösterir.
      - Resimler (`draw_z_scenes`, `tools_screens`): `cizgi-z`, `cizgi-z-kapali`, `cizgi-z-yazi` (yazı 16 px),
        `cizgi-z-katman`; `.run/gui-evidence/gm-25/`.
      - Gerçek pencere (`fixtures/interaction/real/cizgi-z.txt`, KentOS Harita, 1440 × 900, sahibin ayarlarıyla):
        - Z tuşu seçimi hemen açar; Enter gerekmez.
        - 101'e kenetlenen uçtan 102'ye giderken etikette Z 813.150 görünür; boş yerde Z 810.000 (çalışma kotu).
        - Yazılan çizginin Öznitelikler'inde kotlar 812.400 ve 813.150, 3B uzunluk 24.876 m'dir.
        - Seçim kapalıyken 103'ten çizilen çizgide iki uç da “kot yok”tur.
    - **Bilerek bozmalar:**
      - Kenetin Z'si yok sayıldı, seçim her programda sunuldu, nesne hep Z'li yazıldı ya da seçenek her adımda
        gösterildi. Her biri `draw_z` sınamalarını kırmızıya döndürdü; sekizinin her biri en az bir kez kırmızı oldu.
      - Karışık liste denetimi kapatılıp Z'ler bırakılınca 33 ortak durum kırmızıya döndü. Sonlu olmayan Z denetimi
        ve kuralların reddi kapatılınca 13 ortak durum kırmızıya döndü.
      - Komut Z'leri bırakınca MCP sınaması kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, Yol | var | “Z ile çiz (Z)” Çizgi, Çoklu çizgi ve Kapalı alan'ın nokta adımlarında; kenetin Z'si ya da çalışma kotu |
      | CBS | var | veri katmanının geometri sütunu karar verir, seçim sunulmaz; öbür katmanlar Z'siz |
      | Mimari | yok | yapı öğelerinin Z'si kat kotundan türetilir (§2); seçenek profilin `left_out`'undadır |
      | MCP, yapay zekâ ajanı | var | `cad.line.create`, `cad.polyline.create`, `cad.polygon.create` noktanın `z`'siyle |
      | Python | var | `CoordLike` (`{"x", "y", "z"}`); ortak durumlar Python koşucusunda oynanır, kanal Z hesaplamaz |
      | eklenti | var | aynı komutlar, `run` ile ve `document.write` izniyle |
36. **Arayüzde koordinatın üçüncü ekseni Z** (GM-34, 7 Aralık 2026; karar 1).
    - **Önce.**
      - Öznitelikler'de çizginin uçlarının satırları “Kot (başlangıç)” ve “Kot (bitiş)”, çoklu çizginin, alanın, çok
        noktalı nesnenin, düzlemdeki türlerin ve birden çok nesnenin satırı “Kot”tu. Noktanınki “Z (kot)”tu.
      - Tutamaç etiketi “Kot 104.000 m”, üzerine gelme kartı “Kot” diyordu.
      - Koordinat oku'nun kutusu, köşe tablosu, Noktalar, alt panelin nokta listesi, koordinat listesi alımının sütun
        rolleri ve CSV alımının sütunu “Z (kot)” diyordu.
      - Bazı köşesi kotsuz nesnenin değerinin altında “(bazı köşeler kotsuz)” yazıyordu.
      - Geçmiş `z`'yi “Kot” diye, Taşı'nın `dz`'sini ham adıyla (`dz`) yazıyordu.
      - Koordinat oku'nun açıklaması “Y ve X'ini” diyordu. Açıklamalar projenin eksenlerine çevrilmez; Mimari ve
        Yol'da sıra X, Y'dir.
    - **Karar.**
      - **Z, iki eksenden sonra.** Koordinatı gösteren ve alan her yerde üçüncü eksen “Z”dir ve modülün iki ekseninden
        sonra gelir: Harita ve CBS'de Y, X, Z; Mimari ve Yol'da X, Y, Z (`Format::axes`, ADR 9397). Yerleri:
        - Öznitelikler: “Z (başlangıç)”, “Z (bitiş)”, “Z”; birden çok nesnenin “Ortak özellikler”inde de “Z”.
        - Tutamaç etiketi “Z 104.000 m”; üzerine gelme kartı “Z”.
        - Koordinat oku'nun kutusu: Harita ve CBS'de “Y (doğu)”, “X (kuzey)”, “Z”; Mimari ve Yol'da “X (doğu)”,
          “Y (kuzey)”, “Z”. İletisi zaten “Z=” yazıyordu. Açıklaması: “noktanın koordinatlarını projenin eksen
          sırasıyla, Z'si varsa onu da …”.
        - Tablolar ve alım pencereleri: köşe tablosu, Noktalar, alt panelin nokta listesi, koordinat listesi
          alımının sütun rolü, CSV alımının sütunu.
        - Geçmiş: `z` “Z”, `dz` “Z farkı” (`dx` “Doğu farkı”, `dy` “Kuzey farkı” gibi). Bir nesnenin alanları
          parantez içinde küçük harfle yazılır (“doğu farkı 0”); eksenin harfi büyük kalır (“Z farkı 1.5”).
        - CBS'nin yeni katman penceresi: “Z ile”.
      - **Z'nin açıklaması yok.** Y ve X'in yanındaki “(sağa)”, “(yukarı)”, “(doğu)”, “(kuzey)” iki geleneğin
        eksenleri değiştirmesinden doğar. Z hiçbir modülde yer değiştirmez, açıklama istemez.
      - **Eksik kot.** Bazı köşesi Z'siz nesnenin Z satırının altında “(eksik kot)” yazar. Sağlık denetiminin “Eksik
        kot”u (karar 14) aynı adı kullanır.
      - **Koordinat girişi.** Taşı'nın istemi Harita ve CBS'de “dY,dX ya da dY,dX,dZ”, Mimari ve Yol'da “dX,dY ya
        da dX,dY,dZ”dir: istem her gösterildiği yerde projenin eksenlerine çevrilir (`step_words`, `axes_text`). GM-33
        sırasında yazılan “Mimari ve Yol'da da dY,dX der” notu yanlıştı; çevirme vardı, sınaması eklendi.
      - **Kot alanın sözcüğüdür** ve kalır:
        - araçlar ve değerler: Kot ver, Kot oku, kot ölçüsü ve kot işareti, kat kotu, Mimari'nin “Kot farkı”,
          değerin “kot yok”u, iletiler;
        - ölçü noktasının kimliği: Öznitelikler'in “Nokta bilgileri › Kot (Z)” satırı ve Nokta aracının “Kot (Z)”
          seçeneği; parantezdeki Z eksenin ve tuşun adıdır;
        - dışa aktarımın kayıp raporları (“Kot (Z)”) ve XYZ'nin “Kot 0 yaz” seçeneği.
    - **Kalan.**
      - Yazılan nokta “Y,X,Z” olarak okunmaz (karar 35): koordinat girişinin üçüncü sayısı yalnız Taşı'nın ve
        Kopyala'nın yer değiştirmesindedir.
      - Dosyaya yazılan başlıklar ve öznitelik adları değişmedi (CSV dışa aktarımının sütunları, `Z (m)` özniteliği):
        veridir, okuyan programlar onlara göre okur.
      - Nokta bulutunun “Kot aralığı”, yüzey çözümlemenin ve yol pencerelerinin “Kot (m)”si alanın sözcüğüdür.
    - **Sınama.**
      - Yeni:
        - `measured::tests::a_point_s_rows_end_with_its_z_in_the_module_s_order`: Y, X, Z ve X, Y, Z; Z'siz nokta
          iki satır;
        - `format::tests::a_projects_type_names_its_axes`: Taşı'nın istemi Mimari ve Yol'da “dX,dY ya da dX,dY,dZ”;
        - `history::text::tests::the_input_is_said_in_words`: “Z farkı: 1.5”, “Z: 812.4” ve Taşı'nın dönüşümünde
          “taşı (doğu farkı 0, kuzey farkı 0, Z farkı 1.5)”.
      - Güncellenen:
        - tutamaç etiketi (`elevation_grips`, `topology_edit`) ve “(eksik kot)” (`elevation::tests`);
        - Öznitelikler (`properties::tests`: elevations, annotations, arch, objects) ve üzerine gelme kartı;
        - Noktalar ve Harita'nın nokta tablosu (`map_points_tests`): tablonun Z başlığı “Y (sağa)” ile aynı satırda
          aranır, çünkü Öznitelikler de bir “Z” satırı gösterir;
        - koordinat listesi okuyucusu (`kentos-formats`, `coords`).
      - Resimler (`axis_z_scenes`, `tools_screens`; açık ve koyu tema, 1440 × 900 ve 1100 × 650, yazı 16 px dahil):
        `.run/gui-evidence/gm-34/`. Köşe tablosu modülün alt sekmesidir; çekirdeğin sınama ikilisinde modül kayıtlı
        olmadığından CAD projesinde çıkmaz, onu gerçek pencere çeker.
      - Gerçek pencere (1440 × 900, sahibin ayarlarıyla):
        - KentOS Harita (`fixtures/interaction/real/z-eksen.txt`): yol ekseninin satırları Başlangıç Y, Başlangıç X,
          Z (başlangıç) 100.000 m, Bitiş Y, Bitiş X, Z (bitiş) 109.000 m; kaldırımın Z'si 100.000–104.000 m, altında
          “(eksik kot)”; bordürün üçüncü tutamacında “Z 104.000 m”; noktanın kartında “Z 101.300 m”; Koordinat oku
          Y (doğu), X (kuzey), Z 104.000, iletisi “Y=487026.000, X=4420022.000, Z=104.000”.
        - KentOS Yol (`z-eksen-yol.txt`): Başlangıç X, Başlangıç Y, Z (başlangıç); Koordinat oku X (doğu), Y (kuzey),
          Z; Taşı'nın istemi “dX,dY ya da dX,dY,dZ”, 0,0,1.5 bordürü yükseltir (“ΔX 0.000 ΔY 0.000 ΔZ 1.500”); köşe
          tablosu X (sağa), Y (yukarı), Z (100.000, 102.750, 105.500); Komut geçmişi “taşı (doğu farkı 0, kuzey
          farkı 0, Z farkı 1.5)”. İlk koşu parantezdeki “z farkı”nı gösterdi; düzeltildi (yukarıda).
    - **Bilerek bozmalar:** Koordinat oku'nun satırı “Z (kot)”a, `axes_text` ilk eşleşmeyle yetinmeye (`replacen`),
      Geçmiş'in `dz`'si “Kot farkı”na, parantezdeki eksen harfi küçüğe döndürüldü. Dört sınama da kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, CBS | var | Y, X, Z |
      | Mimari, Yol | var | X, Y, Z |
      | MCP, yapay zekâ ajanı | yok | arayüz metnidir; komutların alanları `x`, `y`, `z`'dir (karar 16), değişmedi |
      | Python | yok | aynı; SDK'nın `CoordLike`'ı `x`, `y`, `z` |
      | eklenti | yok | aynı; eklenti komutları aynı alanlarla çağırır |
37. **Plan dışı açıklar dokunuldukça yapılır; dört iş yapılmaz** (7 Aralık 2026, sahibin kararı; §4, karar 29, 33,
    34, 35).
    - **Bağlam.** Aşama B'nin dilimlerinde plana yazılmayan açıklar görüldü. Sahip önce hepsini madde olarak seçti,
      sonra değerlendirmeyle kararını değiştirdi: “Bence bunlar şimdilik kalsın yapmayalım not alalım işimiz
      değdikçe yapalım”. Kalanlar [plan/geometri.md](../../plan/geometri.md)'nin ve
      [plan/bakim.md](../../plan/bakim.md)'nin “Bekleyen notlar (dokunuldukça)” bölümlerindedir. İlgili işe
      dokunulunca yapılır; kararı o gün buraya, modül ve kanal tablosuyla yazılır.
    - **Yapılmayacaklar.**
      - **Başka sisteme dışa aktarımda Z sorusu.** Shapefile, GeoPackage, PostGIS ve CSV'nin projeninkinden başka
        `srid`'e yazışında Z olduğu gibi yazılır. Olağan projede (TUREF TM, ortometrik kot) düşey sistem değişmez,
        soru hiç çıkmaz; bu biçimler düşey sistem de taşımaz.
      - **KML için EGM96 ızgarası.** KML'de Çevrilsin reddedilir, ileti GeoJSON'u önerir (karar 33). KML çoğunlukla
        yere yapışık gösterilir; araştırmanın, ızgara tanımanın ve sınamanın maliyeti kullanımına değmez.
      - **İlk kenetin Z'si.** Z ile çiz kapalıyken nesne ilk kenetin Z'siyle Z'li olmaz; boyut yalnız açık seçimle
        değişir (karar 35). Yoksa boyut fark edilmeyen bir kenetle değişirdi. §4'ün “ya da ilk kenetin Z'sinden
        gelir”i bu kararla düşer.
      - **Taşı ve Kopyala'da dZ'nin öbür yolları.** İki tıklamada kenetlerin Z farkı, kutupsal yazılış, Dizi ve
        tutamaçla taşıma dZ almaz; yükseliş `dY,dX,dZ` yazılışıyla ve komutun `dz`'siyle verilir (karar 34). İki
        tık, düzlemde çalışırken Z'li bir noktaya kenetlenince istemeden kot değiştirirdi; öbürleri nadirdir.
      - **İşlem araçlarında karışık Z için `work`/`drop`.** Kırp, bindirmeler ve Birleştir karışan sonucu Z'siz yazıp
        söylemeye devam eder (karar 29). Gerekçe nadirliktir. `work` §4'ün kabul edilmiş, açık seçimle verilen
        yoludur ve CAD komutlarında vardır; ihtiyaç doğarsa onların yoluyla eklenir.
    - **Değişmeyen.** Bu karar davranış değiştirmez; modül ve kanal tablosu gerekmez.
    - **Sonra (aynı gün).** Üç “Beklemez” not bitince sahip kalanların hepsinin sırayla yapılmasını istedi; yapılmayacaklar
      yerinde kalır. İki alt soru yanıtlandı: koordinat girişinin üçüncü sayısı Mimari'de reddedilir, CBS'de veri
      katmanının sütunu Z'liyse alınır (GM-42); sadeleştirmenin toleransı düzlemde ölçülür, kalan köşe Z'sini tutar
      (GM-49).
38. **M de Z gibi: kayıt uydurmaz ve düşürmez, ölçülü katmanın dışa aktarımı M'yi yazar** (GM-37, 7 Aralık 2026;
    karar 28, [ADR 0584](0584-commit-together-and-z-m-on-write.md) §2, [ADR 0224](0224-linear-referencing.md)).
    - **Kusurlar.**
      - Veri katmanının kaydı M'yi tablonun sütununa uyduruyordu (`data_write::with_dims`): M isteyen tabloya eksik M
        0 olarak, M almayan tabloya ölçülü nesne ölçüleri düşürülerek yazılıyordu. ADR 0584 §2 “Z'nin üç kuralı M
        için de geçer” der; karar 28 Z için bunu kaldırmıştı, M kalmıştı.
      - Yay kirişi (`arc_chords`) bir ucu Z'li ya da M'li, öbürü değilse ara noktalara o ucun değerini veriyordu.
      - `m` verilmeyen dışa aktarımın M'si kaynağın sütunundan geliyordu; çizim katmanının sütunu olmadığından kalibre
        rotanın ölçüleri GeoPackage'a ve PostGIS'e giderken düşüyordu.
    - **Karar.**
      - **Kayıt M'yi uydurmaz ve düşürmez.** Sütuna uymayan nesne `data_save_failed` ile, nesnesi ve nedeniyle
        reddedilir: M isteyen tabloya ölçüsüz ya da eksik ölçülü nesne, M almayan tabloya ölçülü nesne. İleti
        onaran yolu söyler (Kalibre et; M'li ya da M'siz bir tabloya yazın). Z'nin iletileriyle aynı kaynaktandır
        (`geopackage::m_problem`).
      - **Dışa aktarım eksik ölçü uydurmaz.** M yazan dışa aktarımda bazı köşeleri ölçüsüz nesne yazılmaz, sayılır
        (`export_skipped`, kayıtla aynı nedenle; Z'deki gibi). `m: true` ölçüsüz nesneye önceki gibi 0 verir
        (`z: true` gibi). Sözleşmenin “`m` verilmezse katmanınki” sözü değişmedi; çizim katmanında katmanınki artık
        nesnelerinkidir.
      - **Kiriş karışık uçta değer vermez.** İki ucu da değerliyse ara noktalar doğrusal ara değer alır; biri
        eksikse ara noktalar da eksik kalır. Kayıt sonra onları kendi kuralıyla reddeder.
      - **`m` verilmeyen GeoPackage ve PostGIS dışa aktarımı** çizim katmanının her nesnesi ölçülüyse M'yi yazar
        (`LINESTRING M`); biri bile ölçüsüzse M'siz yazar. Veri katmanının M'si önceki gibi sütunundandır.
        Shapefile M'yi kendi yazar; GeoJSON, CSV ve KML M taşımaz (değişmedi).
    - **Sınama.**
      - **Ortak durumlar:** `cad.layers.session` 46'dan 50'ye (`scripts/fixtures/layer_session_command_cases.py`;
        `oturum-kot.gpkg`'ye M isteyen `olculu` ve M almayan `cizgiler` tabloları): M'li satır alınır, taşınır,
        kaydedilir, M'leri değişmez; ölçüsüz çizgi reddedilir, kalibre edilince yazılır; eksik ölçülü çizgi
        reddedilir; M almayan tabloya ölçülü çizgi reddedilir, ölçüleri kaldırılınca yazılır. `cad.layers.export`
        59'dan 61'e (`layer_export_command_cases.py`): kalibre rotalar `LINESTRING M` ve ölçüleriyle, ölçülü ve
        ölçüsüz çizgili katman `LINESTRING` yazılır.
      - **Birim:** `data_write::tests::an_arcs_chords_give_no_value_an_end_lacks`.
      - **Düzeltmeden önce kırmızı:** Rust değişikliği geri alınınca üç dosyanın 157 durumundan 4'ü kırmızıya
        döndü: kalibre rotaların dışa aktarımı ve kaydın üç reddi. Kirişin kuralını birim sınaması tutar.
    - **Modüller ve kanallar** (karar 28'in tablolarıyla aynı yerler):

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | düzenleme oturumunun kaydı ve Dışa aktar ▸ Farklı kaydet… CBS'nin profilindedir |
      | Harita, Yol | var / yok | dışa aktarım katman menüsündedir (kalibre rota Harita'da çizilir); düzenleme oturumu bu modüllerde yoktur |
      | Mimari | yok | veri katmanı ve katman menüsünde dışa aktarım yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.layers.session` ve `cad.layers.export` aynı kaydı ve yazmayı çağırır |
      | Python | var | aynı komutlar; kanal M hesaplamaz |
      | eklenti | var | aynı komutlar, `run` ile ve `document.write` izniyle |
39. **Düşey kenar yinelenen köşe değildir; Onar iki Z'sini de tutar** (GM-46, 7 Aralık 2026; §3, GM-23'ün
    Birleştir'i; [ADR 0201](0201-geometry-operations.md) §6).
    - **Kusur.** Geçerliliği denetle aynı yerde iki kotta iki köşeyi (düşey kenar; Birleştir farklı Z'li uçları böyle
      tutar) “Yinelenen köşe” sayıyordu; Onar birini atıp bir Z'yi yitiriyordu. Başka sorunu olan alanın yeniden
      kurulması da (bindirme düzlemde çalışır, bir yerde bir köşe tutar) düşey kenarı tek köşeye indiriyordu.
    - **Karar.**
      - Ardışık iki köşe aynı yerde ve aynı Z'deyse yinelenendir. İkisinin de Z'si varsa ve tolerans üstünde ayrıysa
        düşey kenardır, sorun değildir. Z'si eksik olan ayırt edilmez, yinelenen sayılır (eski veri).
      - Onar yolun düşey kenarını tutar, yalnız aynı Z'deki yineleneni atar.
      - Alanın yeniden kurulmasında yazılı halkaların düşey kenarları yeniden kurulan halkaya geri konur: bindirmenin
        tuttuğu köşenin yanına öbür Z, halkanın yeni yönüne göre sırayla. Yazılı halka köşeye bir yönden gelip öbür
        yöne gidiyordu; yeni halka hangisinden geliyorsa onun Z'si önce gelir. Onarımın düşürdüğü yerde düşey kenar
        kalmaz.
    - **Sınama.**
      - **Çekirdeğin ortak durumları** (`scripts/fixtures/geoprocess_cases.py`, `fixtures/geoprocess/v1/cases.json`):
        geçerlilikte düşey kenarlı alan ve yol sorunsuz, aynı Z'de yinelenen köşe yinelenen; Onar'da yolun düşey kenarı
        iki Z'siyle kalır ve aynı Z'deki yinelenen düşer, düşey kenarlı kotlu papyonun üçgeni iki Z'yi de tutar.
        `geoprocess::a_vertical_edge_stands_in_the_rings_order` sırayı denetler.
      - **İşlem araçları** (`fixtures/processing/v1/geometry.json`, Z'li çizime düşey kenarlı alan): `validity-z`
        yalnız papyonun sorununu bulur; `repair-z` düşey kenarlı alanı iki Z'siyle olduğu gibi yazar.
      - **Düzeltmeden önce kırmızı:** çekirdeğin değişikliği geri alınınca üç çekirdek sınaması (geçerlilik, Onar,
        sıra) ve iki araç durumu (`validity-z`, `repair-z`) kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol | var | Geçerliliği denetle ve Onar bu üç modülün araç kutusundadır (`processing/src/modules.rs`, `SHARED`); araç modüle göre dallanmaz |
      | Mimari | yok | Mimari'nin araç kutusu yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.processing.run` aynı aracı çalıştırır |
      | Python | var | aynı komut; kanal Z hesaplamaz |
      | eklenti | var | `ctx.run_tool` `cad.processing.run`'ı çağırır, `document.write` izniyle |
40. **Olay rotanın Z'siyle; düşey kenarın yönü; düzlemde uzunluğu olmayan parça alınmaz** (GM-50, 7 Aralık 2026; §3,
    karar 30; [ADR 0224](0224-linear-referencing.md)).
    - **Kusurlar.**
      - Olayları rotada göster'in nokta olayı Z'siz yazılıyordu (`events.rs`, `z: None`); çizgi olayının köşeleri de
        (`lrs_events::polyline_of`, `zs: None`), oysa çekirdeğin parçası Z'leri taşıyordu. Olayları rotalarında tut ve
        Olay kaymasını denetle'nin Yerine taşı'sı çizginin Z'sini siliyordu (`za: None`, `zb: None`).
      - Düzlemde uzunluğu olmayan kenarın (düşey kenar; Birleştir ve Rota oluştur iki Z'yi böyle tutar) teğeti NaN'dı
        (`Step::tangent`, `0 / 0`). Düşey kenarla başlayan rotada konumlamanın yanı ve ölçüdeki noktanın ötelemesi
        yanlıştı ya da NaN'dı.
      - Rota oluştur'un Tek alan ve İki alan yöntemlerinde düzlemde uzunluğu olmayan parça ölçüyü sıfıra bölüyordu
        (`value / total`, `w / total`).
    - **Karar.**
      - **Olay rotanın Z'sini alır.** Nokta olayı ölçünün yerindeki Z'yi alır (kenarın iki ucunun Z'si varsa doğrusal;
        düşey kenarda ölçü yerinin ilki, kenarın başı). Öteleme yeri düzlemde kaydırır, Z aynı kalır. Çizgi olayının
        her köşesi rotanın oradaki Z'sini alır; düşey kenar iki Z'siyle kalır. Z'siz rotada olay Z'sizdir.
      - **Taşınan olay:** Z'li rotada rotanınkini alır. Z'siz rotada nokta ve çizgi düzlemde taşınır, kendi Z'sini
        tutar (§3: düzlemde taşıma Z'yi korur); çoklu çizgi rotanın parçalarıyla yeniden yazıldığından Z'sizdir.
      - **Düşey kenarın yönü:** parçasının uzunluğu olan sonraki kenarının başındaki yöndür; yoksa öncekinin sonundaki.
        Parçanın hiç uzunluğu yoksa yön yoktur, yer yansız sayılır.
      - **Düzlemde uzunluğu olmayan parça** her yöntemde alınmaz, nedeni söylenir (`noLength`, “Düzlemde uzunluğu yok
        (köşeleri üst üste)”): yayacağı ölçü yoktur. Yanındaki parçalar onun yerinde yine buluşur; Z'leri farklıysa
        düşey kenarla (karar 30).
      - `EventOut` `z` alanını taşır (`lrsEvents`); `PieceFault`'a `noLength` eklendi.
    - **Sınama.**
      - **Çekirdeğin ortak durumları** (`scripts/fixtures/lrs_cases.py`, `fixtures/lrs/v1/cases.json`; mpmath ile
        bağımsız): konumlamada düşey kenarla başlayan rotanın iki yanı; ölçüde Z'li rotada olayın Z'si, sağa ötelemede
        Z aynı, düşey kenarla başlayan rotada başın ötelemesi ve kenarın ortası; parçada Z'li rotanın köşeleri, ters ve
        ötelemeli parça, düşey kenar iki Z'siyle; Rota oluştur'da Tek alan, İki alan ve Uzunluk'ta uzunluğu olmayan
        parça.
      - **İşlem araçları** (`scripts/fixtures/lrs_processing_cases.py`, `lrs-z.kcad`'e kotlu rotalar ve düşey çizgi,
        `lrs-z-noktalar.csv`, `lrs-z-cizgiler.csv`): `events-z-point`, `events-z-line`; `create-z` düşey çizgiyi
        nedeniyle atlar. Masaüstü aynı durumları pencereden koşar (`lrs_tests`).
      - **Taşıma:** `lrs_events::tests` (Z'li rotada nokta ve çizgi rotanın Z'sini alır, Z'siz rotada nokta kendininkini
        tutar, çoklu çizgi olayı Z'leriyle yazılır).
      - **Düzeltmeden önce kırmızı:** çekirdeğin, aracın ve uygulamanın değişikliği geri alınınca üç çekirdek sınaması
        (konum, ölçü ve parça, Rota oluştur) ve üç araç durumu (`create-z`, `events-z-point`, `events-z-line`) kırmızıya
        döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol | var | Rota oluştur ve Olayları rotada göster bu üç modülün araç kutusundadır (`processing/src/modules.rs`, `SHARED`); olayları rotalarında tutan bağ (`cad.linearref.define`) aynı taşıma kuralını kullanır (`lrs_events::moved`) |
      | Mimari | yok | Mimari'nin araç kutusu ve doğrusal referansı yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.processing.run` aynı aracı çalıştırır |
      | Python | var | aynı komut; kanal Z hesaplamaz |
      | eklenti | var | `ctx.run_tool` `cad.processing.run`'ı çağırır, `document.write` izniyle |
41. **Var olan tabloya ekleme tablonun geometri sütununa uyar** (GM-38, 7 Aralık 2026; karar 28 ve 38,
    [ADR 9106](9106-layer-export.md) §4).
    - **Kusur.** `cad.layers.export`'un `append`'i satırları katmanın türü, M'si ve sistemiyle yapıyordu; tablodan
      yalnız alanlarını ve (GM-32'den beri) Z'sini alıyordu.
      - Nokta tablosuna çizgi yazılıyordu (GeoPackage türü denetlemez).
      - M'siz tabloya ölçülü rota M'siyle yazılıyor, M'li tabloya ölçüsüz çizgi M'siz yazılıyordu (karar 38'in çizim
        katmanı kuralı tablonunkine bakmıyordu); PostGIS M'yi sütuna zorlayarak uyduruyor ya da düşürüyordu.
      - Başka sistemdeki tabloya (EPSG:4326) proje koordinatları çevrilmeden, tablonun SRID'iyle yazılıyordu.
      - Eklenen katman sütunun adını `geom` sanıyordu. İki sürücü de satırı tablonun sütununa yazıyordu, bu yüzden
        ad yalnız katmanda yanlıştı.
    - **Karar.** Ekleme tablonun geometri sütununu okur, satırları ona göre yapar (`layer_export_append.rs`). Z karar
      28'deki gibi sütunundur.
      - **Tür.** Satırın türü sütununkidir. Başka türdeki nesne dışa aktarımın çevirdiği gibi çevrilir (alanın çevresi
        çizgi olur); çevrilemeyen nedeniyle yazılmaz ve sayılır (`export_skipped`). Sütunun tutmadığı `geometry`
        reddedilir (`geometry_mismatch`).
      - **Çok parçalı.** Birden çok parçalı geometri tek parçalı sütuna yazılmaz. Bu, yeni tabloya dışa aktarımda ve
        oturumun kaydında da geçerlidir (`data_write::Rows::shape`); önceden GeoPackage onu sessizce yazıyordu.
      - **M.** M sütununkidir, karar 38'in kuralıyla. `m` verilmezse ölçülü nesne M'siz tabloya, ölçüsüz nesne M'li
        tabloya yazılmaz; nedeni kaydınkiyle aynıdır. Sütunun tutmadığı `m` reddedilir.
      - **Sistem.** Satırlar projenin sisteminden tablonunkine çevrilir; Z'ler olduğu gibi kalır (karar 37). Başka bir
        `srid` reddedilir. Projenin yazamadığı sistem `unknown_srid` ile reddedilir.
      - **Sütun.** Eklenen katman sütunun adını, türünü, sistemini ve M'sini tablodan okur.
    - **Sınama.**
      - **Ortak durumlar:** `cad.layers.export` 61'den 66'ya (`layer_export_command_cases.py`). Bir durumda nokta
        tablosuna çizgi yazılmaz; çizgi olarak ekleme reddedilir; iki parçalı nokta yazılmaz, tek parçalısı eklenir.
        İki durum M'yi sınar: uydurulmaz, düşürülmez, ters `m` reddedilir. Bir durumda EPSG:4326 tablosuna eklemenin
        çıktısı 4326'dır ve başka `srid` reddedilir. Son durumda eklenen katman `sekil` sütununu okur.
      - **Rust:** `tests/all/export_append.rs`. Aynı noktalar 4326'ya yazılır, sonra sistem verilmeden eklenir; iki
        yarı bayt bayt aynıdır, dereceyle yazılmıştır ve Z'leri durur. Bu sınama GeoPackage'ta her zaman koşar, PostGIS'te
        `KENTOS_DATA_PG` ile. PostGIS sınaması türü, M'nin iki yönünü ve sütun adını da sınar. Geçici PostGIS 18 / 3.6
        kabında yeşildir.
      - **Düzeltmeden önce kırmızı:** uygulamanın değişikliği geri alınınca beş yeni ortak durum ve iki Rust sınaması
        kırmızıya döndü. Çok parçalının denetimi kapatılınca da tür durumu kırmızıya döndü.
    - **Modüller ve kanallar** (karar 38'in tablosuyla aynı yerler):

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | Dışa aktar ▸ Farklı kaydet…'in var olan tabloya eklemesi ve düzenleme oturumunun kaydı CBS'nin profilindedir |
      | Harita, Yol | var | katman menüsünün Farklı kaydet…'i GeoPackage ve PostGIS tablosuna ekler; düzenleme oturumu bu modüllerde yoktur |
      | Mimari | yok | katman menüsünde dışa aktarım ve veri katmanı yoktur |
      | MCP, yapay zekâ ajanı | var | `cad.layers.export` aynı girdiyle; `geometry_mismatch` yeteneklerde ve komut kataloğundadır |
      | Python | var | `layers.export`; SDK yeniden üretildi, kanal satır yapmaz |
      | eklenti | var | aynı komut, `run` ile ve `document.write` izniyle |
42. **GeoPackage sürücüsü satırın Z'sini ve M'sini sütunun bayrağına göre denetler** (GM-39, 7 Aralık 2026; karar 28 ve
    38, [ADR 9100](9100-data-drivers.md) §5).
    - **Açık.** `kentos-data-gpkg`'nin `insert` ve `update`'i geometriyi sütunun Z ve M bayrağına bakmadan yazıyordu.
      Bayraklar `gpkg_geometry_columns.z` ve `.m`'dedir: 0 yasak, 1 zorunlu, 2 isteğe bağlı. Uygulama yazmadan önce
      denetliyordu (`z_problem`, `m_problem`), sürücü denetlemiyordu. Sürücüyü doğrudan çağıran (Python, eklenti, yeni
      bir yol) Z almayan sütuna Z'li, Z isteyen sütuna Z'siz geometri yazabiliyordu. PostGIS sürücüsü sütuna zorlar
      (`ST_Force…`); bu karar onu değiştirmez.
    - **Karar.** Sürücü uymayan satırı nedeniyle reddeder (`DataError::Invalid`), işlem hiçbir şey yazmaz:
      - bayrak 0: Z'li (ya da M'li) geometri reddedilir;
      - bayrak 1: Z'siz (M'siz) geometri reddedilir;
      - üç bayrakta da yalnız bazı köşelerinde Z (M) olan geometri reddedilir.

      Boş geometri ve NULL geometri sorulmaz. İleti tabloyu, sütunu ve nedeni söyler. Denetim Z ve M için aynıdır; M de
      karar 38'den beri Z gibidir.
    - **Sınama.** `data-gpkg/tests/conformance.rs` `the_driver_refuses_a_z_or_an_m_its_column_does_not_hold`. Üç Z
      bayrağında ve üç M bayrağında her köşesi değerli, değersiz ve tek köşesi değerli çizgi eklenir; tablonun satır
      sayısı yalnız kabul edilenleri tutar. Değiştirmede tek köşesi değerli geometri reddedilir. Sürücünün bütün
      sınamaları yeşil. Uygulama crate'i (293 + 743) ve `kentos-data` de yeşil: uygulama zaten sütuna uyanı yazıyordu.
      `kentos-processing`'in tek kırmızısı (`by_tool::the_defaults_the_tools_take_from_the_drawing`) bu değişiklikten
      önce de kırmızıydı (GM-32'nin öntanım beklentisi); ayrı commit'le düzeldi.
    - **Düzeltmeden önce kırmızı:** sürücünün değişikliği geri alınınca yeni sınama ilk durumda (Z almayan sütuna Z'li
      satır yazıldı) kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | GeoPackage veri katmanları, düzenleme oturumunun kaydı ve dışa aktarım bu sürücüyle yazar |
      | Harita, Yol | var | katman menüsünün Farklı kaydet…'i GeoPackage tablosuna bu sürücüyle yazar |
      | Mimari | yok | GeoPackage'a yazan bir yüzeyi yoktur |
      | MCP, yapay zekâ ajanı, Python, eklenti | var | aynı komutlar aynı sürücüyü çağırır; kanal geometriyi kendisi yazmaz |
43. **Sunucu CAD nesnesinin izdüşümünü okumaz; PostGIS kataloğu eski boyut kısıtını okur** (GM-55, 7 Aralık 2026; karar
    28, [ADR 0006](0006-cad-postgis-source.md), [ADR 9100](9100-data-drivers.md)).
    - **Sunucunun okuması.** Nesne satırının sütunları (`projects.rs` `FEATURE_COLUMNS`) her satırın geometrisini WKB
      olarak okuyordu. Tanımı kaynak olan satırda (`source_kind = 'cad'`) bu baytlar kullanılmaz: nesne tanımından
      yeniden kurulur (`cad.rs` `from_stored`). Bütün okumalar (`record`) bundan geçer.
      - **Ölçüm** (bu makine, PostGIS 18 / 3.6 geçici kabı, `kentos.feature` biçiminde 200 000 satır): yarısı 4 köşeli
        çizgi, yarısı 73 köşeli CAD dairesi; CAD satırlarının WKB'si 112 MB. İkili `COPY` ile altı koşunun en iyi
        dördünde bugünkü okuma 0,262–0,268 sn, `case when source_kind = 'geom' then st_asbinary(geom) end` ile
        0,199–0,201 sn. Yaklaşık %24 daha az süre, 112 MB daha az veri.
      - **Karar.** Kazanç olduğu için yapıldı: geometri yalnız kaynak olduğu satırda okunur.
    - **PostGIS kataloğu.** Tipsiz `geometry` sütununda eski tür CHECK kısıtı (`st_ndims(geom) = 2`) “2 boyut”
      diyordu, ama `geometry_columns` kısıtsız tipsiz sütuna da 2 der. Bu yüzden sürücü yalnız 3 ve 4'ü kısıt sayıyordu,
      kısıtlı 2B sütunu Z'si isteğe bağlı okuyordu. Z'li satırı PostGIS kısıtla reddediyordu: sessiz değildi, ama
      iletisi geneldi.
      - **Karar.** Sürücü sütunun boyut kısıtını `pg_constraint`'ten okur: tanımı `ndims(<sütun>)` geçen bir CHECK varsa
        `geometry_columns`'un sayısı söylenmiş sayılır, 2 Z yasaktır. Yalnız sistemi tutan kısıt boyutu söylemez. Hem
        tablo listesi hem tablonun şekli böyle okur. Uygulama Z'li satırı artık kendi iletisiyle reddeder.
    - **Sınama.**
      - `data-postgis/tests/conformance.rs`
        `a_columns_z_is_read_from_its_type_or_its_constraint_and_an_untyped_one_keeps_each_rows`: beş sütun okunur.
        Kısıtlı tipsiz sütun Z'yi yasak, yalnız sistemi kısıtlı olan isteğe bağlı okunur; tablo listesi de aynı şeyi
        söyler. Kısıtı okuma geri alınınca kısıtlı sütun `Optional` okundu (kırmızı).
      - Sürücünün bütün sınamaları ve sunucunun `kentos-application` sınamaları (100 + 190, `KENTOS_TEST_DB=required`)
        geçici kapta yeşil.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | PostGIS veri katmanları bu kataloğu okur; bulut projesinin nesneleri sunucudan okunur |
      | Harita, Yol, Mimari | yok | bulutta projeleri dosya revizyonudur (CLAUDE.md §25 kural 5), nesne satırı okunmaz; PostGIS veri katmanı yoktur |
      | MCP, yapay zekâ ajanı, Python, eklenti | var | aynı sürücü ve aynı sunucu okuması; kanal okumayı kendisi yapmaz |

44. **Dışa aktarımda “hedef var” Z sorusundan önce gelir; katman dönüşümünün önizlemesi geoit ızgarasını anar** (GM-52,
    7 Aralık 2026; karar 28, 32 ve 33, [ADR 2500](2500-reproject-preview-shifts-and-reasons.md)).
    - **Soru sırası.** `cad.layers.export` Z sorusunu (`mixed_elevations`, `unfit_elevations`, WGS 84 yazıcılarının
      soruları) hedefin var olduğunu söylemeden önce soruyordu. Kullanıcı önce Z'leri yanıtlıyor, sonra “dosya var”ı
      alıyordu.
      - **Karar.** Hedef varsa ve `existing` verilmemişse (`refuse`) ret Z'den önce gelir
        (`layer_export_sinks.rs` `refused_if_there`, `run`'ın ilk adımı). Bu, biçimin dosyası, GeoPackage tablosu ya da
        PostGIS tablosu için geçerlidir.
      - Kaynağa ulaşılamıyorsa burada bir şey söylenmez; yazma neden ulaşılamadığını söyler. Bu yüzden ulaşılamayan
        PostGIS adresinde Z sorusu bugünkü gibi önce gelir.
      - Yeteneklerdeki sıra da böyledir: `target_exists`, `unknown_srid`'den sonra, `geometry_mismatch`'ten ve Z
        gruplarından önce.
    - **Önizlemenin zinciri.** `cad.layers.reproject`'in önizlemesi zincirin kararını `cad.crs.transform`'dan yalnız
      yatay yol için alıyordu. Z'ler geoitle çevrildiğinde de durum ve nedenler yatay yolunkiydi; geoit ızgarası
      anılmıyordu.
      - **Karar.** Z'ler elipsoitten geçerek çevriliyorsa (`z: geoid`) karar nesnelerin kotlarıyla
        (`fromHeights`) ve nesnelerden birinin Z'siyle istenir. Durum ve nedenler (`height_accuracy_unknown`) o yolun
        olur. Zincirin okuduğu ızgaralar çıktının yeni `grids` alanındadır (yoksa yazılmaz); her ızgaranın türü, adı,
        SHA-256'sı ve kapsamı `cad.crs.transform`'daki gibidir.
      - Masaüstündeki pencere ızgarayı söyler: “Kotlar geoit ızgarasıyla çevrilir: TG-20 (sentetik).”
      - Z'ler olduğu gibi kalıyorsa ya da bırakılıyorsa karar bugünkü gibi yatay yolunkidir.
    - **Sınama.**
      - Ortak durum `cad.layers.export.json` “Z: var olan Shapefile önce söylenir, Z sorulmaz (target_exists)”: Z'li ve
        Z'siz noktaları olan katman, önce `z: true` ile yazılmış Shapefile'a `z`'siz yeniden yazılır; ilk ileti
        `target_exists` olur. Değişiklik geri alınınca durum `mixed_elevations` ile kırmızıya döndü.
      - `cad.layers.reproject.z.json`'un geoitle çeviren dört durumu (planı ve yazımı) `grids`'i ve
        `height_accuracy_unknown`'ı bekler.
      - Masaüstü: `reproject_window_tests::zs_turned_through_the_geoid_name_its_grid` pencerenin planını durumunkiyle
        karşılaştırır. Resim `.run/gui-evidence/yeniden-izdusur-2500/5-z-geoitle-*.png`'dir (açık ve geniş, koyu ve
        dar).
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | katman menüsünün Dışa aktar'ı ve Koordinat sistemi ▸ Dönüştür'ü bu iki komutu çağırır |
      | Harita, Yol | var | aynı iki menü öğesi bu modüllerde de vardır (katman menüsü, CLAUDE.md §25) |
      | Mimari | yok | katman menüsünde Dışa aktar ve Koordinat sistemi yoktur (katman menüsünün matris sınaması) |
      | MCP, yapay zekâ ajanı, Python, eklenti | var | aynı komutlar; ret sırası ve önizlemenin zinciri komutundur, kanal kendisi hesaplamaz |

45. **DXF ve DWG alımının planı ve doğrulaması sisteme çevirmeyi ve Z sorusunu koşar** (GM-51, 7 Aralık 2026; karar
    32, [ADR 0257](0257-dxf-file-unit-and-import-command.md), [ADR 0621](0621-cad-import-physical-scale.md)).
    - **Bugün.** `file.import.dxf`'in (ve aynı yoldan geçen `file.import.dwg`'nin) planı ve doğrulaması dosyayı okuyup
      katmanları denetliyordu. Çalıştırmanın yaptıkları ise yalnız çalıştırmada geliyordu:
      - çoklu çizgi kaybının reddi;
      - paftaların ve dış başvuruların alınması;
      - `reproject` ile projenin sistemine çevirme, Z sorusu ve `crs_mismatch`.

      Plan Z'li dosyayı sorusuz “alınır” diye gösteriyordu; çalıştırma sonra soruyordu. CBS ve GeoPackage alımlarında
      plan da sorar.
    - **Karar.** Üç işlem okunan dosyayı aynı hazırlıktan geçirir (`file_import.rs` `prepared`): kayıp reddi, pafta ve
      başvurular, çevirme ve Z'lerin kuralı. Plan da çalıştırma gibi sorar ve reddeder. Planın çıktısı Z'lerin ne
      olduğunu (`z`) ve bırakılan Z'lerin uyarısını da taşır.
      - Yeteneklere `crs_mismatch` girer: dosya kümesinden sonra, Z grubundan önce. Ret yerel projede `reproject`, sistemi
        bilinmeyen dosyada `srid`'siz `reproject` ya da KentOS'un çeviremediği sistem için gelir.
      - DWG'nin yeteneklerinde de aynı yerdedir. Ortak durumu DXF'tedir: DWG ortak korpusu ikili dosya ister, çevirme
        aynı işlevdir.
    - **`unit_ignored` yeteneklere girmez.** Not iki kodu anmayı istiyordu; kod okununca bu yanlış çıktı.
      - [ADR 0621](0621-cad-import-physical-scale.md)'den beri komut okuyucuya projenin birimini hep verir. Koordinat
        sistemli projenin birimi metredir. Dosyanın bildirdiği birim uygulanır: mm bildiren dosya metreye çevrilir.
      - `unit_ignored`, okuyucunun proje birimsiz “ham metre” kipinde gelir. Bu kipi komut kullanmaz. Bu yüzden iki
        alım komutu bu kodu veremez, yetenekte anılmaması doğrudur.
      - ADR 0257 §1'in kuralı buna göre notlandı.
    - **Sınama.** `file.import.dxf.json`'a dört ortak durum eklendi:
      - planda ve doğrulamada Z sorusu (`vertical_datum`, `needs_input`);
      - yerel projede `reproject` (`crs_mismatch`, yol `reproject`);
      - planda sistemi bilinmeyen dosyanın `srid`'siz çevrilmesi (`crs_mismatch`, yol `srid`).

      Değişiklik geri alınınca planın ve doğrulamanın üç durumu kırmızıya döndü: plan tamamlanıyordu.
      Yeteneklerin sınaması (`capabilities`) yeşil. DWG'nin `crs_mismatch`'i gerekçesiyle yazıldı. Bütün alım ortak
      durumları, başsız DWG sınamaları ve MCP'nin alım sınamaları da yeşil.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS, Harita, Yol, Mimari | var | DWG ve DXF alımı uygulama menüsünün çizim biçimlerindedir, her programda (`module_surfaces.rs`); komut aynıdır |
      | MCP, yapay zekâ ajanı, Python | var | aynı komutun planı ve doğrulaması; kanal soruyu ve reddi kendisi üretmez |
      | Eklenti | yok | dosya işleri eklentiye kapalıdır (CLAUDE.md, modül ve otomasyon denetimi) |

46. **Yazılan noktanın üçüncü sayısı Z'dir** (GM-42, 7 Aralık 2026; karar 35, karar 36).
    - **Bugün.** Koordinat girişi iki sayı okuyordu; yazılan köşe çalışma kotunu alıyordu. Üç sayılı metin nokta
      sayılmıyordu. Taşı'nın `dY,dX,dZ`'si üç sayı okuyordu (GM-33).
    - **Karar.** Çizgi, Çoklu çizgi ve Kapalı alan'da yazılan noktanın üçüncü sayısı köşenin Z'sidir: Harita'da `Y,X,Z`,
      Yol'da `X,Y,Z` (karar 36'nın sırası). Duvar aynı yoldan geçer; Z'si kat kotundan gelir. Ayırıcılar iki sayılı girişinkidir; noktalı virgülle virgül ondalık
      işaretidir; Z eksi olabilir ve projenin biriminden metreye çevrilir. Ayrıştırma çekirdektedir
      (`point_text::split_rise`); araçlar `draw_z::typed`'ı sorar.
      - Z yalnız mutlak girişte yazılır. Göreli girişte (`@dY,dX,Z`) nokta verilmez: dZ mi Z mi olduğu belirsizdir.
      - Z'yi almayan yerde nokta verilmez, neden uyarı olarak söylenir; Z sessizce düşmez, iki sayılı giriş de
        kendiliğinden yeğlenmez. Dört neden vardır: göreli giriş; Z ile çiz kapalı; etkin veri katmanının sütunu Z
        almıyor; yeni nesnelerin Z'sini başka şeyin verdiği yer (Mimari'de katın kotu, CBS'nin çizim katmanı). İleti
        eksenleri modülün sırasıyla adlar (`axes_text`).
      - Sahibin yanıtı (7 Aralık 2026): Mimari'de üçüncü sayı nedeniyle reddedilir (Z kat kotundan gelir); CBS'de veri
        katmanının sütunu Z'liyse alınır, Z'sizse nedeniyle reddedilir.
      - Öbür araçlarda (Nokta, şekil araçları, düzenleme araçları) üç sayılı metin eskisi gibi nokta sayılmaz; Nokta
        aracı ve şekillerin Z'si GM-40'ındır.
    - **Sınama.** `point_text`'in sınaması (iki ve üç sayı, iki ayırıcı, eksi Z, dört sayının reddi);
      `kentos-interaction`'da yazılan Z'nin köşeye geçmesi ve dört nedenin her biri (Harita'da `Y,X`, Yol'da `X,Y`,
      veri katmanının iki sütunu, Mimari). Değişiklik geri alınınca iki sınama kırmızıya döndü. `kentos-cad`'in ortak
      izi `typed-z` üç varyantta geçer. Gerçek pencere (`fixtures/interaction/real/yazilan-z.txt`, Harita): kapalıyken
      ret ve neden; açıkken iki yazılan nokta, Öznitelikler'de Z 815,500 ve 816,250.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, Yol | var | Z ile çiz açıkken alınır, kapalıyken nedeniyle reddedilir |
      | CBS | var | veri katmanının sütunu Z'liyse alınır, değilse ya da çizim katmanında nedeniyle reddedilir |
      | Mimari | yok | Z katın kotundan gelir; üçüncü sayı nedeniyle reddedilir (sahibin yanıtı) |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | yazılan nokta etkileşimin girişidir; kanallar Z'yi zaten oluşturma komutlarının köşe Z'leriyle verir (`cad.line.create`'in `z`'si, karar 35). Yeni komut ya da girdi yoktur |

47. **Şekiller Z ile çiz'i sunar, Nokta seçime uyar** (GM-40, 8 Aralık 2026; karar 35, karar 46).
    - **Bugün.** Z ile çiz yalnız Çizgi, Çoklu çizgi ve Kapalı alan'daydı. Dikdörtgen, Düzgün çokgen, Daire ve Yay
      seçeneği sunmuyordu, Z'siz çiziyordu; komutlarının Z girdisi yoktu. Nokta kenetin Z'sini almıyordu: Z'si yalnız
      Kot'tan (Z) geliyordu.
    - **Karar: şekiller.** Dört araç seçeneği ilk noktadan önce sunar (Z tuşu, istemdeki seçenek); seçim Çizgi'ninkiyle
      aynıdır ve araçlar arasında kalır. Şekil düzlemdedir, tek Z'si vardır: verilen noktalardan Z'ye kenetlenen
      ilkinin Z'si, yoksa çalışma kotu. Yay'ın Devam'ı sürdürdüğü nesnenin ucundaki Z'yi alır. Veri katmanında sütun
      karar verir (karar 35).
      - Komutlar yeni bir `z` alır: `cad.circle.create`, `cad.arc.create` (nesnenin Z'si), `cad.rectangle.create`,
        `cad.polygon.regular` (her köşenin Z'si). Verilmezse nesne Z'sizdir, eskisi gibi. NaN ya da sonsuz Z
        `not_finite` ile reddedilir (yol `z`): şeklin sayılarından sonra, sıfırlık ve sayı denetimlerinden önce.
      - Yazılan noktanın üçüncü sayısı şekillerde nokta sayılmaz, eskisi gibi (karar 46 yalnız yol araçları içindir).
      - Kapsam dışı kalanlar: Döndürülmüş dikdörtgen, Elips, Daire dilimi, Revizyon bulutu ve Halka Z'siz çizer. Not
        dört aracı andı; öbürlerine o araçlara dokunulunca bakılır.
    - **Karar: Nokta.** Yeni noktanın Z'si olduğu yerde (Z ile çiz açık ya da Z'li veri sütunu) nokta kenetin Z'sini
      alır, kenet Z vermezse Kot'u, Kot da yoksa çalışma kotunu. Başka yerde Kot'u alır, eskisi gibi. Z tuşu Nokta'da
      Kot'undur: seçimi Nokta çevirmez, çizim araçları çevirir. İstem uyduğunu söyler (“Z ile çiz açık: nokta kenetin
      Z'sini alır”). Seçim noktanın yazıldığı katmana göre okunur (standart Nokta katmanı varsa o).
      - Yazılan `Y,X,Z`: Kot'un verilebildiği her yerde Z ile çiz açık ya da kapalı alınır; Kot da Z'yi seçimden bağımsız
        verir. Göreli giriş, Z'siz veri sütunu ve Mimari nedeniyle reddedilir (karar 46).
    - **Sınama.**
      - `kentos-interaction`'da `draw_z_shapes`: seçimin ilk noktadan önce sunulması, dört şeklin el hesabıyla Z'si
        (ilk kenet, çalışma kotu, kapalıyken Z'siz, Devam), Mimari ve veri katmanı, Nokta'nın kenet, Kot ve çalışma kotu
        sırası, yazılan Z. Şekillerin ve Nokta'nın kararı geri alınınca beş sınama kırmızıya döndü.
      - Ortak durumlar: dört komutta Z'li yazım ve `not_finite` sırası. Komutlarda Z yazılmayınca ve denetlenmeyince
        dokuz durum kırmızıya döndü. Dikdörtgen ve çokgen üreteçle (`shape_command_cases.py`) eklendi, fark yalnız ekti.
      - `kentos-cad`'in ortak izi `shapes-z` üç varyantta geçer; beklenen Z bozulunca kırmızıya döner. İz oynatıcısı
        dairenin ve yayın Z'sini de karşılaştırır. Yay, Daire ve Dikdörtgen izlerinin seçenek listelerine Z eklendi.
      - Resim: `daire-z` ve `nokta-z` sahneleri. Gerçek pencere (`fixtures/interaction/real/sekil-z.txt`, Harita):
        102'ye kenetli merkezle daire, Öznitelikler'de Z 813,150; boş yere Nokta, Kot 810,000.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, Yol | var | dört şekil seçeneği sunar; Nokta seçime uyar |
      | CBS | var | seçenek yoktur (karar 35); Z'li veri sütununda şekil ve nokta Z alır, Z'siz sütunda almaz |
      | Mimari | yok | seçenek yoktur; şekiller Z'siz, Nokta'nın Kot'u eskisi gibi; yazılan Z nedeniyle reddedilir |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | dört komutun `z` girdisi kataloğa ve SDK'ya geçti (`make catalog`, `sdk.py`); `cad.point.create`'in `z`'si zaten vardı. Kanal kendi hesabını yapmaz |
48. **İzlenen köşe çizginin Z'sini, Sürdür ve Biçim değiştir'in yeni köşesi Z ile çiz'i alır** (GM-44, 8 Aralık 2026;
    karar 12, karar 35, karar 46).
    - **Bugün.** İzle'nin grafiği çizgi işinin Z'lerini bırakıyordu. Z ile çiz açıkken izlenen köşe, çizginin üstüne
      oturtulan tık ve Akış'ın köşesi çalışma kotunu alıyordu. Sürdür'ün ve Biçim değiştir'in noktaları komuta Z'siz
      gidiyordu. Z'li nesnede komut soruyordu (karar 12: çalışma kotunu ver ya da Z'siz yaz); kenetin Z'si hiç
      alınmıyordu.
    - **Karar: İzle ve Akış.** İzleme grafiği çizgi işinin Z'lerini tutar (`TraceGraph::z_at`). Köşede köşenin kendi
      Z'si okunur; parçanın içinde uçlarının Z'leri arasında, düz parçada uzunlukla, yayda açıyla. Nesnelerin buluştuğu
      köşede Z'yi veren ilk nesnenin Z'si okunur.
      - Z ile çiz açıkken (ya da Z'li veri sütununda) şu köşeler çizginin oradaki Z'sini alır: izlenen yolun köşesi,
        çizginin üstüne oturtulan tık ve Akış'ın çizginin üstüne düşen köşesi. Kenetin Z'si önce gelir; çizginin
        dışındaki köşe çalışma kotunu alır.
      - Yer araması yapılmaz (karar 35): okunan yer, aracın zaten çizginin üstüne koyduğu köşedir. Akış çizgiyi aramaz;
        imleç çizginin üstünden geçmedikçe köşesi çalışma kotunu alır.
    - **Karar: Sürdür ve Biçim değiştir.** Düzenleme nesnenin boyutunu değiştirmez.
      - Z'li nesnede Z ile çiz (veri katmanında sütun) yeni nesnedeki gibi karar verir; seçenek nesne seçilince
        istemde görünür. Seçim açıksa yeni köşe sorulmadan kenetin Z'sini, yazılan `Y,X,Z`'nin Z'sini ya da çalışma
        kotunu alır. Kapalıysa komut eskisi gibi sorar (karar 12).
      - Z'siz nesnede seçenek sunulmaz: yeni köşe Z'sizdir, yazılan Z nedeniyle reddedilir.
      - Biçim değiştir'de hattın nesneyle buluştuğu yer nesnenin oradaki Z'sini alır, eskisi gibi; hattın kendi
        noktası kendi Z'sini. Alanda bölge işlemlerinin kuralı geçer: hattın kenarları noktalarının Z'leri arasında
        yükselir, buluşmada ilk kaynağın (alanın) Z'si kalır.
      - Komut: `cad.shapes.edit`'te `reshape.line` ve `continue.pts` `{x, y, z?}` alır. Ya her noktada z vardır ya
        hiçbirinde. Null ya da karışık z `invalid_input` ile reddedilir, yolu ilk uymayan noktanın z'sidir
        (`work.pts[1].z`). Z'siz nesneye z'li nokta da `invalid_input`'tur (`work.pts[0].z`): nesne Z'li yapılmaz, Z
        düşürülmez. Z'li nesneye z'siz noktalar eskisi gibi `mixedDimensions` sorusudur.
      - Çekirdek (`ops::continuation::continue_path`, `ops::reshape_by::reshape`) noktaları Z'leriyle (`Coords`)
        alır. Uygulamanın yeni köşelere Z'siz yazan kopyası kalktı.
    - **Sınama.**
      - `kentos-geometry-core`'da `xyz_drawn`: grafiğin Z'si (köşe, parça, kesişim, Z'siz çizgi, çizgi dışı) ve izin
        köşeleri; Z'li taslakla alan; Z'siz taslak; baştan sürdürme. Değerler el hesabıyladır.
      - `kentos-interaction`'da `trace_z`: İzle (3, 6, 8; serbest köşe çalışma kotu; kapalıyken Z'siz), Akış (2, 3, 4,
        çalışma kotu), Sürdür (çalışma kotu, kenetten 12,5, yazılan 9; kapalıyken sorar; Z'siz çizgi Z'siz kalır,
        yazılan Z reddedilir), Biçim değiştir (buluşmalar 3 ve 5, köşeler çalışma kotu).
      - Ortak durumlar: `cad.shapes.edit`'e altı durum, üreteçle (`shape_edits_cases.py`); fark yalnız ek.
      - Bozma denemeleri: izlenen Z'yi yazmayan araçta İzle ve Akış, nesnenin seçimini okumayan araçta Sürdür ve Biçim
        değiştir sınaması kırmızıya döndü; Z'leri bırakan grafikte çekirdeğin sınaması; Z'siz nesnenin denetimi
        kalkınca iki ortak durum (z'ler sessizce düşüyordu).
      - `kentos-cad`'in ortak izi `trace-z` (kendi belgesi `trace-z.kcad`, CAD çalışma alanı) üç varyantta geçer:
        serbest köşe çalışma kotu, İzle'yle köşeye oturan ve yay boyunca izlenen köşeler 101 ve 102, Z'li hattın
        Sürdür'ü sorulmadan. Sürdür ve Biçim değiştir izleri CBS belgesindedir; seçenek orada yoktur, değişmediler.
      - Resim: `izle-z` (etikette yolun Z'si 812,489) ve `surdur-z` (istemde “Z ile çiz: açık”, etikette 103'ün Z'si).
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, Yol | var | İzle ve Akış seçime uyar; Sürdür ve Biçim değiştir Z'li nesnede seçeneği sunar |
      | CBS | var | seçenek yoktur (karar 35); Z'li veri sütununda köşeler Z alır, Z'siz sütunda almaz, çizim katmanında Z'li nesnede eskisi gibi sorulur |
      | Mimari | yok | seçenek yoktur: İzle Z vermez; Z'li nesnede Sürdür ve Biçim değiştir eskisi gibi sorar |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | `cad.shapes.edit`'in noktaları `z` alır (katalog, SDK); kanal kendi hesabını yapmaz, Z'yi çekirdek yazar |
49. **Z ile çiz kişinin ayarıdır; imleç etiketi kenet adının üstüne binmez** (GM-41, 8 Aralık 2026; karar 35, karar 37).
    - **Bugün.** Seçim araç belleğindeydi (`Memory::draw_z`): araçlar arasında kalıyor, program kapanınca unutuluyordu.
      1100×650 pencerede 16 px yazıyla çizim alanı ~160 px kalınca üç satırlı imleç etiketi (uzunluk, semt, Z) alt
      kenara sığmayıp imlecin üstüne geçiyor ve kenet işaretinin sağ üstündeki adın (“Nokta · nokta”) üstüne biniyordu.
      Etiketi yerleştiren kod yalnız alanın kenarına bakıyordu.
    - **Karar: ayar.** Seçim kullanıcı katmanında bir ayardır: `drafting.drawZ` (öntanım kapalı, ayar dosyasına
      yazılır). Araçtaki Z seçeneği ayarı çevirir; program yeniden açılınca araç seçimi bırakıldığı gibi bulur.
      - Araç seçimi belleğinde tutar, çekirdek değişmez; masaüstü ayarı uygularken belleğe koyar, aracın her işinden
        sonra bellek ayardan ayrıldıysa ayarı yazar (`input.rs`).
      - Uygulama ayarları › Kenetleme › Kot'ta satırı vardır, seçeneği sunan programlarda (`AppSetting::DrawZ`).
        Satırdan verilen değer araçlara hemen geçer.
      - Oturum ayarı (Orto, Kenetleme gibi) yapılmadı: sahibin kararı seçimin program kapanınca da kalmasıdır.
    - **Karar: etiket.** Etiket imlecin sağ altındadır, eskisi gibi. Alt kenara sığmayıp üste geçtiğinde ayağı kenet
      adının üstünde kalır (`beside_clear`: kenet işaretinin ekrandaki yeri, adın yüksekliği `snap_name_reach`). Orada
      da sığmazsa imlecin soluna geçer, alanın içinde tutulur: ad imlecin sağındadır. Kenet yoksa yerleşim eskisi
      gibidir.
    - **Sınama.**
      - `kentos-desktop`'ta `draw_z_setting_tests`: Harita çiziminde Çizgi'nin Z seçeneği ayarı açar, ayar dosyası
        tutar; aynı dosyayla açılan program Çizgi'yi “Z ile çiz (Z): açık” başlatır; kapatılınca dosyada kapalıdır;
        Uygulama ayarları'ndan verilen değer Çoklu çizgi'ye hemen geçer.
      - `kentos-ui`'da `a_card_turned_above_keeps_clear_of_the_snap_name`: altta eskisi gibi, üstte ayağı adın üstünde,
        sığmayınca imlecin solunda.
      - Modül matrisi (`kentos-cad` `module_surface_tests`): satır Harita'da, Yol'da ve modülsüz programda var,
        Mimari'de ve CBS'de yok.
      - Resim: `cizgi-z-yazi` 1100×650'de (16 px yazı) etiket üstte sığmadığı için imlecin solunda, “Nokta · nokta”
        açıkta; `cizgi-z` 1440×900'de etiket eskisi gibi sağ altta.
      - Bozma denemeleri: ayarı yazmayan masaüstünde `draw_z_setting_tests`, adı gözetmeyen yerleşimde `kentos-ui`
        sınaması kırmızıya döndü.
      - Masaüstünün `clippy -D warnings`'i bu işten önce de kırmızıdır (Rust 1.100'ün yeni kuralları, dokunulmayan 21
        dosya); `kentos-ui` ve `kentos-contracts` temizdir.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita, Yol | var | çizim araçları seçeneği sunar; ayar satırı Kenetleme › Kot'ta |
      | CBS | yok | seçenek yoktur, veri katmanında geometri sütunu karar verir (karar 35) |
      | Mimari | yok | seçenek yoktur, yapı elemanı Z'sini kattan alır (karar 35) |
      | MCP, Python, yapay zekâ ajanı, eklenti | yok | seçim arayüzün çizim yardımıdır; kanallar Z'yi komutun noktalarında açıkça verir (`z`), ayarı okumaz. Ayar şeması kataloğa yazıldı (`settings-schema.json`) |
50. **Çakışma ve Topoloji Z'li alanda çalışır** (GM-45, 8 Aralık 2026; karar 35, karar 12).
    - **Bugün.** `cad.polygon.create` ve şekil komutları Z'li alanda kuralları (`rules`: kaçınılan katmanlar, Topoloji)
      `invalid_input` ile reddediyordu: kırpmanın ve bağlamanın kurduğu köşenin Z'si yoktu. Harita'da Z ile çiz
      açıkken Çakışma ya da Topoloji açık olunca alan çizilemiyordu; CBS'de Z'li veri sütunlu katmanda da.
    - **Karar: Çakışma.** Kırpmanın kurduğu köşe komşunun kenarındadır ve o kenarın oradaki Z'sini alır. Komşunun
      Z'si yoksa köşe alanın kendi kenarındadır (kesişim), onun oradaki Z'sini alır. Kırpmanın tuttuğu komşu köşesi
      (alanın içinde kalan komşu) kendi Z'sini alır. Z'siz komşunun köşesi Z'siz kalacağından alan reddedilir
      (`invalid_input`, yol `rules.avoid`, kaç köşe olduğu iletide): Z uydurulmaz.
      - Çekirdek: `Neighbours::avoid` Z'li alanda `subtract_areas_on_cutters`'ı kullanır: bindirmede önce komşular,
        sonra alan gelir (yeni kural `LastNotOthers`), ilk Z'yi veren kaynak kazanır (§3).
    - **Karar: Topoloji.** Komşu, yeni alanın kenarına düşen köşesini kendi kenarının oradaki Z'siyle alır (eskisi
      gibi). Yeni alan, kenarına düşen komşu köşesini o köşenin kendi Z'siyle alır; komşunun Z'si yoksa kendi
      kenarının oradaki Z'siyle. Alanın kendi köşeleri Z'lerini korur. Bu son kural Bitişik alan'ın Topoloji'sinde
      de geçer: çekirdeğin başvurusunda (`xyz_cases.py`) `adjoin-corners` ve `far-adjoin` bu karara göre değişti
      (komşunun köşesi alanın kenarının Z'si yerine kendi Z'sini taşır).
    - Z'siz alanın kuralları eskisi gibidir; Bitişik alan'ın bölgesi Z'siz yazılır, eskisi gibi.
    - **Sınama.**
      - Ortak durumlar (`create_z_cases.py` → `cad.polygon.create.z.json`, el hesabıyla): Z'li komşudan kaçınma (kesim
        köşeleri 22 ve 26), Z'siz komşudan kaçınma (alanın kenarının Z'si 10), içteki Z'li komşu delik olur (Z 7),
        içteki Z'siz komşu reddedilir (4 köşe), Topoloji'de komşu alanın köşelerini kendi kenarının Z'siyle alır (22,
        26), alan Z'li komşunun köşelerini onların Z'siyle (20, 30), Z'siz komşununkileri kendi kenarının Z'siyle (0,
        10) alır. Eski üç ret durumu yeni karara göre yazıldı. Durum koşucusunun `shapes`'i köşenin Z'sini de
        karşılaştırır. Python'un koşucusu (`python/tests/test_command_cases.py`, `shape_summary`) ilk yazımda bunu
        öğrenmemişti; altı durum orada kırmızıydı. 8 Aralık 2026'da Rust'ınkiyle aynı kurala geçti (BK-101'in Python
        takımında görüldü).
      - Bozma denemeleri: komşunun Z'sini gözetmeyen kaçınmada ve Z'siz köşeyi reddetmeyen komutta birer ortak durum
        kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Harita | var | Z ile çiz açıkken çizilen alanda Çakışma ve Topoloji çalışır |
      | CBS | var | Z'li geometri sütunlu veri katmanında alan Z'li yazılır, kurallar çalışır |
      | Yol, Mimari | yok | Çakışma ve Topoloji hücresi bu modüllerde yoktur (modül profili) |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | `cad.polygon.create`'in ve şekil komutlarının `rules`'u Z'li alanda da çalışır (katalogda açıklaması güncellendi); kanal kendi hesabını yapmaz |

51. **Üretme, dönüştürme ve genelleştirme Z'yi yerine göre taşır** (GM-49, 8 Aralık 2026; karar 29).
    - **Bugün.** Voronoi alanları, Sınırlayıcı geometri, İçbükey zarf, Ulaşılmazlık kutbu, Nesneden nokta (ağırlık
      merkezi, iç nokta), Bina sadeleştir, Alanları kümele ve Küçükleri komşuya kat sonucu Z'siz yazıyor, “… nesnenin
      kotları sonuca taşınmadı” diyordu.
    - **Karar.** Sonucun köşesi girdinin oradaki Z'sini alır:
      - girdinin bir köşesindeyse o köşenin Z'sini (girdiler orada buluşuyorsa ilk girdininkini);
      - girdinin düz bir kenarındaysa (bir mikrometre) kenarın oradaki Z'sini (§3);
      - ikisi de değilse ve girdilerin bütün köşeleri aynı kottaysa o kotu (düz bina, düz parsel);
      - hiçbiri değilse Z bulamaz.

      Bütün köşeleri Z bulan sonuç Z'li yazılır. Biri bile bulamazsa sonuç Z'siz yazılır ve araç kaç sonuç olduğunu
      söyler (karar 29'un kuralı: Z uydurulmaz, karışık sonuç yazılmaz). Yayın kenarı yalnız uçlarının Z'sini verir.
      Daire, yay ve elips yalnız düz girdinin kotunu alır.
    - **Araç araç.**
      - Voronoi: alan noktasının kotunda düzdür; Z'siz noktanın alanı Z'siz yazılır, söylenir.
      - Sınırlayıcı geometri ve İçbükey zarf: grubun girdileri. Zarfın köşesi girdinin köşesidir, kotunu alır. Kutu
        ve daire yalnız düz grubun kotunu alır.
      - Ulaşılmazlık kutbu ve Nesneden nokta: nesnenin (parçanın) kendisi. Çizginin ağırlık merkezi ve iç noktası
        çizginin üstündeyse kenarın Z'sini alır; alanın içindeki nokta yalnız düz alanın kotunu alır.
      - Bina sadeleştir (sahibin yanıtı, 7 Aralık 2026): kenar uzunluğu düzlemde ölçülür. Kalan köşe Z'sini tutar,
        yeni köşe yalnız düz binanın kotunu alır. Aynı girdinin Z'li ve Z'siz hâli aynı köşeleri bırakır.
      - Alanları kümele: kümenin üyeleri. Küçükleri komşuya kat: bütün girdiler.
      - Tampon değişmez: yerleri nesneden uzaktadır, uyarısı kalır.
    - **Çekirdek.** `kentos_geometry_core::ops::z_places`:
      - `ZPlaces::of`: girdilerin köşeleri, düz kenarları (R ağacıyla) ve tek kotu;
      - `lift`: `Carried`, `Missing` ya da `Plane`. `Missing` işlemin bazı köşelere verdiği Z'yi de siler.

      İşlem aracının ortak sayacı `Lifts`'tir (`builtin/geometry`). Bağımsız başvuru: `scripts/fixtures/z_places.py`.
    - **Sınama.**
      - Üreteçler (`generate_cases.py`, `convert_cases.py`, `generalize_cases.py`) bu kurala göre değişti:
        - eski uyarı kalktı; Voronoi, zarf ve çizginin noktaları Z'li;
        - yeni durumlar: `building-z` (düz bina 100 m'de, eğik bina Z'siz ve iletisi), `aggregate-z` (düz çiftin
          kümesi 50 m'de, bir üyesi Z'siz olanınki Z'siz), `eliminate-z` (eğik parsele katılan üçgenin yedi köşesi
          kotlarıyla).
      - Koşucunun yeni alanı `elevations`, köşelerin kotlarını (Z'siz nesnede boş) karşılaştırır.
      - Çekirdeğin birim sınamaları `tests/all/z_places.rs`'tedir. Kenarın Z'sini kapatan bozma denemesinde ikisi
        kırmızıya döndü.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | sekiz araç da CBS'dedir |
      | Harita, Yol | var | Sınırlayıcı geometri ve Nesneden nokta bu modüllerde de vardır (ortak araç); öbür altısı yalnız CBS'dedir |
      | Mimari | yok | işlem araçları Mimari'de yoktur |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | araçlar işlem kaydından aynı `run` ile koşar; kanal kendi hesabını yapmaz |

52. **Bloğun kırpma çerçevesi, bağlı GeoPackage katmanının Z'leri, deliğin karışık listesi** (GM-47, 8 Aralık 2026;
    karar 19, karar 32, karar 35).
    - **Blok.**
      - Bugün: kırpılan bloğun çizilen çerçevesi (`plot_frame`) Z'siz kuruluyordu, blok Z'li düzlemde olsa da.
      - Karar: çerçeve bloğun düzlemindedir (`block_clip::clipped`'in yeni `plane`'i, `insert.plane_z()`). Kesim
        düzlem sınırıdır: parçada açtığı köşe parçanın oradaki Z'sini alır, sınırınkini değil.
      - Çekirdeğin sınaması: eğik çizgi 100'den 120'ye; kesim uçları 105 ve 115, çerçeve 50'de, Z'siz blokta
        çerçeve Z'siz.
    - **Bağlı GeoPackage katmanı.**
      - Bugün: başka sistemdeki tablo bağlanırken Z'ler kural sorulmadan olduğu gibi kalıyordu.
      - Karar: bağlı katman satırlarını her okumada ve geri yazımda iki yönde taşır, Z'leri olduğu gibi taşır. Bu
        yüzden karar 32'nin kuralı Z'leri olduğu gibi geçiriyorsa (aynı datum, aynı kotlar) bağlanır. Kural Z'leri
        çevirecekse, bırakacaksa ya da kotların ne olduğunu bilmiyorsa bağlama nedeniyle reddedilir: `crs_mismatch`,
        yol `tables`. Öneri: tabloyu projenin sistemine çevirip bağlamak ya da içe almak (içe almada Z'ler sorulur).
        Bağlı katmanda Z çevirisi (geri yazımda ters geoit) yapılmaz: iki yönde aynı sonucu verecek kesinliği bu
        karar kurmaz.
      - Sınama (`tests/all/sources_z.rs`): TUREF TM30'daki Z'li tablo TM33 projesine Z'leriyle bağlanır. ED50'deki
        reddedilir. Bozma denemesinde (eski Z sayımı) kırmızıya döndü.
    - **Delik.**
      - Bugün: `cad.polygon.create`'in deliğindeki karışık nokta listesi (bazı köşede `z`, bazısında yok) okuyucuda
        genel “girdi okunamadı” iletisiyle reddediliyordu.
      - Karar: komut deliği noktaların verdiği gibi okur (`wire::holes_as_given`). Z'li delikte `z`'si olmayan ya da
        boş köşe, dış halkanınki gibi kendi iletisiyle ve yoluyla reddedilir (`holes[0].pts[1].z`). Boş `z` eksik
        sayılır. Ortak durumlar `create_z_cases.py`'de: iki yeni durum, eski boş-`z` durumunun iletisi bu karara göre
        değişti.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol, CBS | var | blok ve Alan komutu her modülde vardır |
      | Bağlı GeoPackage katmanı: Harita, Yol | var | bağlama bu modüllerdedir (“Ekle ▸ Harita”, ADR 9196) |
      | Bağlı GeoPackage katmanı: CBS | yok | CBS projesinde bağlama `bound_in_gis` ile reddedilir; tablo veri katmanıyla okunur (ADR 9196) |
      | Bağlı GeoPackage katmanı: Mimari | yok | Mimari'de veri kaynağı bağlanmaz |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | `cad.polygon.create` ve `cad.sources.edit` aynı komutla koşar; katalogda deliğin açıklaması güncellendi |

53. **Yinelenen yardımcılar ve eğrinin tek örneklemesi** (GM-53, 8 Aralık 2026; ADR 9406 §4, karar 21).
    - **Noktanın parçaya uzaklığı.**
      - Bugün: on yerde yeniden yazılıydı: çekirdekte üç (`ops/derive`, `tessellate`, `geom/spline`), uygulamada
        iki (Harita'nın imar işaretleri, Mimari'nin çatı parçaları), alan hesabında bir (`escape`), paftada bir, SVG
        çekirdeğinde iki. Onuncusu, çatı denetiminin iki parçası arasındaki uzaklığı, adını paylaşan başka bir
        işti.
      - Karar: tek işlev çekirdeğin `geometry::dist_to_segment`'idir. Başka nokta türü kullanan yer (pafta ve SVG
        çifti, sözleşmenin noktası) yalnız türü çevirip onu çağırır. Çatı denetiminin uzay işlevi `segments_apart`
        adını aldı. `make guard` artık bu kopyaları sayar (`geometry_counts.py`'nin `segments` sayacı, taban 0):
        önce 10'du.
      - Yedisi bit bit aynıydı. Üçünün yazımı farklıydı: `escape` ile SVG'nin `fit` ve `trace`'i. Onlar `p − a − t·d`
        yazıyordu, `escape` ise 10⁻¹⁸'den kısa parçayı nokta sayıyordu. Çekirdeğinki `p − (a + t·d)` yazar ve
        yalnız sıfır uzunluğu nokta sayar. Bu üçünün sınamaları ve saklı çıktıları (SVG çekirdeği, alan, pafta)
        değişmeden yeşil kaldı: `ulp_diff.py` ile okunacak bir fark çıkmadı.
    - **Nesnenin Z'si olup olmadığı.**
      - Bugün: iki kopya vardı. İşlem araçlarınınki (`has_elevation`) noktanın parçalarını sayıyor, ölçüyü ve yazı
        gibi düzlem türlerini saymıyordu. Biçimlerinki (`import::has_elevation`) bunun tersini yapıyordu.
      - Karar: tek yanıt sözleşmenin `Entity::has_z`'sidir. Köşeleri `mixes_z`'nin saydığı gibi sayar; düzlem
        türünün Z'sini ve ölçünün noktalarınınkini de sayar. İşlem araçlarının girdisi olan türlerde sonuç aynıdır.
        Biçimlerde değişen tek durum, Z'si yalnız parçalarında olan çok parçalı noktadır: artık Z'li sayılır (karışık
        bir noktadır, karar 12).
      - Kalan iki işlev başka bir soruyu sorduğu için kalır:
        - `.kcad`'in `schema4_zs`'i (eski adı `has_elevation`) şema 4'ün alanını sorar: boşlarla dolu bir `zs`
          sütunu da o şemayı ister.
        - Taşımanın `reproject::has_z`'si karar 32'nin sorusunu sorar: yalnız taşıdığı türler ve köşe sayısı kadar
          kotu olan sütun. Not, onun nesneyi kopyalayıp yürüdüğünü söylüyordu; bugün yerinde okur.
      - Düzenlemenin `elevation::holds_z`'si de kalır: düzenlemenin yol yol koruduğu Z'yi sorar. Noktayı ve ölçüyü
        saymaması ayrıca bakılacak bir sorudur; refactor davranış değiştirmediği için dokunulmadı.
    - **Eğrinin örneklemesi** (ayrı doğruluk commit'i).
      - Bugün: sunucunun izdüşümü Z'siz eğriyi eşit bölmeyle (`tessellate::catmull_rom`) örnekliyordu. Z'li eğriyi
        ise Bézier yarılamayla (`spline_outline_z`) örnekliyordu. Bu yüzden aynı eğri, tek kotta olunca başka
        yerlerle yazılıyordu. Masaüstünün CBS izdüşümü (`spline_chords`) de yarılamayı kullanır.
      - Karar: izdüşüm her eğriyi `spline_outline_z` ile örnekler. Z'siz ve tek kotlu eğri, masaüstünün
        kirişleriyle aynı yerlere düşer. Z'si değişen eğri uzayda inceltilir (karar 21); yerleri bu yüzden daha
        sıktır.
      - Sınama: `a_curve_without_zs_has_the_places_of_the_same_curve_at_a_level`. Eski kodla kırmızıydı.
      - Ekran çizimi (`render`), çizim önizlemesi ve dışa aktarımın eşit bölmesi (`export_geom`, açıklık başına 16)
        bu karara girmedi. Onlar başka işlerdir; dışa aktarımı değiştirmek yazılan dosyaları değiştirir.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | Mimari, Harita, Yol, CBS | var | ortak çekirdek ve sözleşme her modülün hesabıdır; davranış değişmedi (izdüşüm yalnız sunucuda) |
      | Sunucunun izdüşümü: CBS ile CAD bulut projeleri | var | Z'siz eğri artık masaüstünün kirişleriyle yazılır |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | aynı komutlar aynı çekirdeği çağırır; yeni yüzey yok |

54. **İletilerin sözleri: noktada köşe yok, tür her raporda Z'siyle** (GM-54, 8 Aralık 2026; karar 28, karar 30).
    - **Z ve M iletisi.**
      - Bugün: veri katmanının kaydı ve dışa aktarım, tablonun Z ya da M sütununa uymayan nesneyi `z_problem` ve
        `m_problem` ile reddeder. Bunlar nokta ve yazı için de “her köşede Z ister; köşelere kot verin” diyordu.
      - Karar: ileti geometrinin yerlerini adıyla anar. Tek nokta (yazı noktadır) için “tablonun geometri sütunu Z
        ister; noktaya kot verin” denir. Çok parçalı nokta için “her noktada … noktalara” denir; eksik kotlusu için
        “bazı noktaların kotu var … eksik kotları verin (Kot ver)” denir. Çizgide ve alanda iletiler aynı kalır.
        M'siz nokta M isteyen tabloya yazılamaz; ileti “rotayı kalibre edin” yerine “M almayan bir tabloya yazın”
        der, çünkü noktanın rotası yoktur.
      - Sınama: `a_points_dimension_problem_names_no_vertex` (eski iletilerle kırmızıydı) ve
        `cad.layers.session`'ın “Kotlu yazılar” durumu.
    - **Taşımanın raporu.**
      - Bugün: `cad.layers.migrate` yazdığı geometri türünü Z'siz adla veriyordu (`POINT`). Yalnız yazılardan oluşan
        katmanda bu ad sabitti. Dışa aktarımın raporu ise her satırda Z olunca türü Z'siyle anar (`POINT Z`).
      - Karar: iki rapor da aynı işlevle adlandırır (`layer_export::geometry_named`, `type_named`). Z, her satırda
        varsa anılır; satırları kendi Z'sini taşıyan (isteğe bağlı Z) tablo anılmaz. Yazı tablosu da yazılarının
        Z'sine göre `POINT` ya da `POINT Z` olur. `LayersMigrated.geometry`'nin açıklaması bunu söyler (katalog ve
        Python türleri yeniden üretildi).
      - Ortak durumlar: `cad.layers.migrate`'in dört durumu `POINT Z` bekler (yalnız metin değişti, üreteç
        `layer_migrate_command_cases.py` ile aynı).
      - Kaynak tablonun tanımı (`SourceTable.geometry`) ve işlem aracının tablosu türü Z'siz verir, ama Z'yi ayrı bir
        alanda söyler. Bu yüzden dokunulmadı.
    - **Modüller ve kanallar.**

      | | Var / yok | Gerekçe |
      |---|---|---|
      | CBS | var | veri katmanının kaydı ve taşıma CBS'dedir |
      | Harita, Yol | var | katmanı tabloya dışa aktarma ve taşıma bu modüllerde de vardır |
      | Mimari | yok | Mimari'de veri tablosuna yazılmaz |
      | MCP, Python, yapay zekâ ajanı, eklenti | var | `cad.layers.migrate`, `cad.layers.export` ve oturumun kaydı aynı komutla koşar; ileti ve rapor aynıdır |

## Doğrulama

- **Bağımsız başvuru:** `scripts/fixtures/xyz_cases.py` yalnız Python'un `fractions`'ını kullanır ve
  `fixtures/geometry/v1/xyz/`'e yazar. Durumlar:
  - her işlemin yarattığı köşenin Z'si;
  - karışık girdi;
  - eksik kot onarımı;
  - büyük koordinat (4,4·10⁶ m) ve küçük ayrıntı;
  - yay boyunca Z.

  3B uzunluğun başvurusu ölçülerinkidir: `scripts/fixtures/measure_cases.py` (mpmath, 50 basamak) →
  `fixtures/measure/v1/cases.json` (karar 34).
- **Değişim biçimleri:** DXF, Shapefile, GeoJSON, NCZ, LandXML, GeoPackage, PostGIS gidiş-dönüşü bağımsız okuyucularla
  (`tools/formats/gis.py`, `tools/kcad/kcad.py`).
- **Modül matrisi:** CBS, Harita, Yol ve Mimari'de; kanallarda (Python, MCP, eklenti, ajan) aynı ortak durumlar.
- **Başarım:** bellek ve süre `--release` ölçümüyle önce ve sonra ölçülür: 1 milyon köşeli CBS katmanı, 100 bin köşeli
  eşyükselti, büyük düzenleme.
  - Önce: GM-20'nin tabanı. Sonra: GM-23, `carry_elevations` kalktıktan sonra (`xyz_timing`, plan/geometri.md GM-23).
  - Büyük düzenleme (10 000 köşeli 3B yolun Ötele kopyası) 677,3 ms'den 6,8 ms'ye indi. Köşe Z'sini sıradaki köşeden
    alır (O(V)); önce kaynağın köşelerinde yere göre aranıyordu (O(V·S)).
  - Alım (174,6 ms) ve eşyükselti (457,5 ms) ölçümün oynaması içinde aynıdır. Bellek değişmedi.
