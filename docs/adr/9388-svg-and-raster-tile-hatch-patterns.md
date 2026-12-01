# ADR 9388: SVG ve görüntü karolu tarama desenleri

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-35
  P2'nin ikinci parçası).
- **İlgili:**
  - [ADR 9373](9373-hatch-pattern-designer.md): desen tasarlayıcısı.
  - [ADR 9387](9387-hatch-pattern-from-a-drawn-tile.md): seçimden desen.
  - [ADR 0331](0331-hatch-patterns-origin-and-annotative.md): projenin desenleri.
  - [ADR 9404](9404-kcad-schema-frozen.md): yeni kalıcı alan adlı uzantıyla gelir.

## Bağlam

Desen tanımı (`HatchPatternDef`) yalnız PAT çizgi ailelerinden oluşuyordu. İnceleme sembol, SVG ya da raster karo
tabanlı desen istiyordu: çim, bataklık, kayalık, bağ, mezarlık gibi kurumun ya da mevzuatın istediği desenler. Aileler
bunları ancak kaba çizgilerle çizebilir.

İnceleme ayrıca bu desenlerin DXF'e yazılırken çizgiye ya da bloğa çevrilmesini ve bunun söylenmesini istiyordu.

## Araştırma

- **KentOS'un stil motoru** iki dolgu katmanını zaten çiziyor:
  - `patternFill`: bir işareti `spacingX`, `spacingY` aralıkla, isteğe bağlı kaydırmayla ve açıyla diziyor. İşaretin
    SVG katmanı atlasta karo olarak çiziliyor.
  - `imageFill`: bir görüntüyü kenar kenara, en-boy oranını koruyarak döşüyor.
  Tarama da çizilirken bu motorun bir dolgu sembolüne çevriliyor (`hatch_symbol_of`). Karolu desen bu iki katmana
  çevrildi; ayrı bir çizim yolu kurulmadı.
- **Stil kitaplığının öğeleri:** SVG çizimleri ve PNG ya da JPEG görüntüler kimlikleriyle tutuluyor
  (`format`, `data`). Sistem kitaplığında 120'den çok SVG piktogram var. Kullanıcının kendi çizimleri ve
  görüntüleri projenin kitaplığında duruyor.
- **DXF:** HATCH yalnız çizgi ailesi taşır, görüntü ya da sembol tutmaz. Ortak CAD alışkanlığı, sembollü dolguyu
  dışa aktarırken bloğa ya da çizgiye çevirmektir.

## Karar

1. **Veri:** desen ya çizgi ailelerinden ya da bir karodan oluşur (`PatternTile`).
   - `kind`: `svg` (kitaplığın SVG çizimi, taramanın renginde) ya da `raster` (PNG ya da JPEG görüntü, kendi
     renginde).
   - `asset`: kitaplıktaki öğenin kimliği.
   - `size`: desenin biriminde çizimin eni.
   - Yalnız SVG için: `spacing` [x, y], yoksa boyu kadar; `stagger`, her ikinci sıra yarım aralık kaydırılmış.
   - Karonun kuralı: kimlik boş değil, boy ve aralık 0'dan büyük ve sonlu; görüntü karosunun aralığı ve kaydırması
     olmaz; karolu desenin ailesi olmaz.
   - Projenin deseni (`HatchPatternDef.tile`) karoyu taşır. Tarama yapılınca karo taramanın desenine
     (`HatchPattern.tile`) metre ölçeğiyle birlikte geçer.
   - Çekirdeğin deseni karoyu dokunmadan taşır: taşıma, döndürme ve ölçekleme desenin açısını ve ölçeğini değiştirir,
     karonun kendi sayılarını değiştirmez. Şekil paketinde yeni tür 39'dur.
2. **Komut:** `cad.hatchpatterns.edit add` karolu deseni alır.
   - Karonun çizimi önce projenin kitaplığında, sonra KentOS'unkinde aranır.
   - Türü uymazsa reddedilir: `tile_asset_kind`, SVG karoya görüntü verilmesi gibi.
   - Hiçbirinde yoksa desen kimliğiyle yazılır ve `tile_asset_not_found` uyarısı verilir; kullanıcının kendi
     kitaplığında olabilir.
   - Karolu desen PAT'a yazılmaz; PAT yalnız aile taşır.
3. **Çizim:**
   - SVG karo: `patternFill`, işareti kitaplığın SVG katmanı, taramanın renginde, metreyle. Desenin açısı ve
     başlangıç noktası uygulanır.
   - Görüntü karo: `imageFill`.
4. **DXF:** `kentos_native_application::hatch_tiles_export::for_export` (`kentos-headless`'in `dxf_input`'u) çizimin
   karolu taramalarını dönüştürür:
   - SVG karo: çizimi bir blok olur (`KARO-<çizim>-<mm>`, çizgileri ve dolu alanları
     `kentos_style_library::drawing`'den, ortası tabanında). Ortası bölgede kalan her karo için bir yerleştirme
     yazılır, desenle döndürülmüş. Taramanın sınırı kapalı çoklu çizgi olur. Karolar sınırda kesilmez.
   - Görüntü karo: yalnız sınırı yazılır.
   - 100 000 karodan çoğu: yalnız sınırı yazılır.
   - Rapor her birini söyler.
   - Blok içindeki karolu tarama çizgisiz yazılır, rapor söyler. KentOS deseni kendi verisinden (XDATA) geri okur.
5. **`.kcad`:** alan adlı zorunlu uzantıyla yazılır, `kentos.hatch-tiles`; şema 257 değişmez.
   - Taramanın deseninde ve projenin desenlerinde `tile`.
   - Uzantı yalnız karolu bir şey varsa yazılır. Uzantısız dosyada `tile` bilinmeyen alandır.
   - Bağımsız Python okuyucusu ve başvuru yazarı alanı okur ve yazar.
   - Örnek `fixtures/kcad/v2/hatch-tiles.kcad`. Bozuk örnekler: uzantısız, aileli karo, aralıklı görüntü karosu.
6. **Tasarlayıcı:** Yeni desen… ve Düzenle…'ye **Tür: Çizgi aileleri | SVG karo | Görüntü karo** eklendi.
   - Karo türlerinde **Çizim** listesi kitaplığın o türden çizimlerini gösterir (önce projeninkiler), ayrıca **Boyu**
     vardır.
   - Yalnız SVG'de **Aralık x, y** ve **Her ikinci sırayı yarım aralık kaydır** vardır.
   - Önizleme çizimi birkaç sıra çizer: SVG metnin renginde, görüntü kendi renginde.
   - Tarama aracının Desen listesi karolu deseni Proje'nin altında öbürleri gibi gösterir.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| SVG ve görüntü karolu desen | var: Tarama desenleri ortak penceredir | var: arazi örtüsü ve kurum desenleri | var | var: CBS projesinin açıklama çiziminde tarama vardır |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.hatchpatterns.edit add` `pattern.tile` ile; tarama `cad.entities.hatch` ile desenin adını verir |

## Sınırlar

- DXF'te karolar sınırda kesilmez; görüntü karo DXF'e girmez.
- Karonun çizimi kitaplıkta yoksa tarama boş çizilir: çizim kimliğiyle bağlıdır, kopyası desene yazılmaz.
- Kitaplığın birden çok katmanlı nokta sembolü karo olmaz. Karo tek bir SVG çizimi ya da görüntüdür.

## Doğrulama

- `cad.hatchpatterns.edit` ortak durumları, 56; betik kuralı ADR'den, KentOS kodu olmadan yazar, sistem kitaplığının
  çizimlerini kendi dosyalarından okur:
  - SVG karolu desen (ağaç, kaydırmalı) ve projenin kitaplığındaki PNG ile görüntü karolu desen;
  - kitaplıklarda olmayan çizimin uyarısı;
  - PAT'a yazılmaması;
  - türe uymayan çizim, boy 0, aralıklı ve kaydırmalı görüntü karosu, SVG'nin 0 aralığı ve aileli karo reddi.
- `cad.entities.hatch` ortak durumları, 90: projenin karolu deseniyle tarama, karoyu ve kâğıdın metresini taşır, ailesi
  yoktur.
- `.kcad`: `hatch-tiles.kcad` Rust ve Python okuyucusunda aynı içeriği verir; başvuru yazarıyla bayt bayt aynıdır.
  Uzantısız dosya `unknown_field`, aileli karo ve aralıklı görüntü karosu `bad_value` ile reddedilir. Geçerli örnek
  sayısı 301.
- `kentos-desktop` `hatch_tile_pattern_tests`:
  - tasarlayıcıda SVG karo seçilir, kaydedilir ve Desen menüsünde görünür;
  - parsel onunla taranır, tarama karoyu taşır;
  - DXF girdisinde ağacın bloğu, her karoya bir yerleştirme ve raporun notu bulunur, karolu tarama kalmaz; DXF yazılır;
  - görüntü karosunda çizim temizlenir, aralık ve kaydırma yazılmaz;
  - SVG çizimi görüntü olarak kaydedilmek istenince pencere reddi söyler.
  - Resimler `.run/gui-evidence/kullanim-9388/`: tasarlayıcının önizlemesi ve ağaçlarla taranmış parsel.
- Geniş sınamalar:
  - `kentos-native-application` (bilinen `object_policy` kusuru dışında), `kentos-formats`, `kentos-geometry-core`,
    `kentos-native-style`, `kentos-headless`, `kentos-interaction`, `kentos-kcad`, `kentos-cad`;
  - masaüstünün tarama, modül, şerit, katalog ve DXF süzgeçleri;
  - Python ortak durumları.
