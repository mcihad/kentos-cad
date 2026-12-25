# Sembol çizimi

Katmanın ve nesnenin görünüşü (çizgi tipi, tarama, dolgu, nokta sembolü) aynı sembol çekirdeğinden geçer. Kategorili,
aralıklı, kurallı ve tematik stiller ile sembol tasarımcısı kaldırıldı ([ADR 9500](adr/9500-only-mimari.md)). Kod ile bu
belge çelişirse önce kodu doğrulayın, sonra belgeyi güncelleyin. Bölüm numaraları koddaki atıflar için korunur.

## 2. Kavramlar

- **Öncelik:** nesnenin kendi sembolü (`entity.symbol`) → katmanın sembol takımı (`style.renderer`, tek takım) → katmanın
  basit görünüşü (renk, çizgi tipi, kalınlık, dolgu). Basit görünüş de sembole çevrilir; her şey aynı yoldan çizilir.
- **Geometri sınıfları:** alan (kapalı alan, tarama), çizgi (çizgi, çoklu çizgi, yay, daire, elips, eğri), nokta. Yazı ve
  ölçü kendi yollarındadır.
- **Alan kenarı:** alan sembolündeki çizgi katmanları halkalara uygulanır; `offset > 0` kenarı alanın içine, `< 0` dışına
  kaydırır. `rings` yalnız dış halkayı ya da delikleri seçer.

## 3. Sembol katmanları

Her katmanın ortak alanları: `enabled`, `opacity`, `unit`.

### 3.1 İşaret (marker) katmanları

| Tür | Özellikler |
|---|---|
| `shape` | `shape`: circle, square, rectangle, diamond, triangle (eşkenar, ağırlık merkezinde), pentagon, hexagon, octagon, star, cross (+), x, line (—), arrow, arrowhead, chevron (açık V), semicircle, quartercircle, ring; dışbükey şekillerin kalın çerçevesi sivri köşelidir; `size`, `width`/`height` (dikdörtgen), `fill`, `stroke`, `strokeWidth`, `rotation`, `offset`, `anchor` |
| `svg` | `asset` (kitaplıktaki SVG), `size`, `rotation`, `offset`, `anchor`; SVG içindeki `param(fill)`/`param(stroke)` renkleri sembolden verilir (tek SVG farklı renklerle kullanılır) |
| `text` | `text` (sabit), `font` (ui, serif, mono), `weight`, `italic`, `size`, `color`, `halo`, `rotation`, `offset`, `anchor` |
| `raster` | `asset` (PNG/JPEG), `size`, `rotation`, `offset`, `opacity` |

### 3.2 Çizgi katmanları

| Tür | Özellikler |
|---|---|
| `simpleLine` | `color`, `width`, `dash` (açık ve kapalı uzunluklar), `dashOffset`, `cap`, `join`, `offset` (çizgide sol artı, alan kenarında içe artı) |
| `markerLine` | `marker` (işaret sembolü), `placement` (interval, vertex, innerVertex, first, last, center, segmentCenter), `interval`, `offsetAlong`, `offset`, `rotate` (dönen yazı ters okunacağı yerde yarım tur çevrilir) |

### 3.3 Alan (fill) katmanları

| Tür | Özellikler |
|---|---|
| `simpleFill` | `color` |
| `hatchFill` | `angle`, `spacing`, `width`, `color`, `offset` (desen kaydırma), `dash` (kesikli tarama). Çapraz tarama iki katmandır |
| `patternFill` | `marker` (işaret sembolü) ızgarada: `spacingX`, `spacingY`, `stagger` (kaydırmalı satırlar), `angle`, `offset` |
| `imageFill` | `asset` (SVG ya da raster), `tileSize`, `angle`, `opacity` |
| `centroidMarker` | `marker` alanın iç noktasına (`pointOnSurface`, varsayılan: ağırlık merkezi alanın içindeyse o, değilse yatay tarama çizgilerindeki en geniş iç aralığın ortası) ya da ağırlık merkezine konur |
| `simpleLine`, `markerLine` | Alanın kenarlarına uygulanır (§2). `rings: 'all' \| 'exterior' \| 'interior'` |

### 3.4 Birimler

| Birim | Anlamı | Zoomla |
|---|---|---|
| `mm` (varsayılan) | Kâğıt milimetresi, projenin çizim ölçeğinde: 1 mm = ölçek/1000 m | Kâğıttaki gibi |
| `px` | Ekran pikseli | Sabit kalır |
| `m` | Çizim birimi (metre) | Kâğıttaki gibi |

Geometriyi değiştiren uzunluklar (kaydırma, işaret aralığı, desen aralığı) `mm` ya da `m` olur; genişlik, işaret boyu ve
kesik uzunlukları `px` de olabilir. Hiçbir çizgi 1 aygıt pikselinden ince çizilmez. Aralığı 3 pikselin altına inen tarama
ve hücresi 4 pikselin altına inen desen ortalama bir tona döner.

### 3.5 Renkler

`#RRGGBB`, `#RRGGBBAA` ya da tema jetonu (`ink` = CAD renk 7, `fg`, `fg-dim`).

## 4. Katman stili

Katmanın sembol takımı geometri sınıfı başına bir semboldür: kitaplıktan (`{"ref": id}`) ya da stile yazılmış
(`crates/native/style/src/renderer.rs`). Uyan sembol yoksa ya da başvurulan sembol kitaplıkta yoksa basit görünüş
çizilir; nesne sessizce kaybolmaz.

## 5. Kitaplık

| Kaynak | Nerede | Kim değiştirir |
|---|---|---|
| **Sistem** | Programla gelir (`crates/native/style/assets/`) | Kimse; kopyalanabilir |
| **Kullanıcı** | Kullanıcının veri klasöründe `kitaplik.kstil` | Kullanıcı |
| **Proje** | Proje dosyasında (`.kcad`) | Projeyi düzenleyen |

- Her öğenin bir kategori yolu ve kalıcı kimliği vardır; semboller varlıklara kimlikle bağlanır.
- `.kstil` sürümlü JSON'dur, kullandığı resimler gömülüdür. İçe alırken şema denetlenir; kusurlu dosyadan hiçbir şey
  alınmaz. Kimlik çakışmasında kopya olarak al, üzerine yaz ya da atla seçilir (`fixtures/style/v1/kstil.json`).

## 6. Çizim hattı

- **Hesap** `crates/shared/style-core/src/style/`'dadır: `compile.rs` (sembol ve geometriden çizim ilkelleri), `place.rs`
  (yerleşim), `batch.rs` (GPU toplulukları), `build.rs` (katmanın çağrısı). Programı ve renkleri `crates/native/style`
  verir; GPU tarafı `crates/render/wgpu/src/styled`'dır.
- **Topluluk:** ilkeller stile göre toplanır, sembol düzeyine, sonra türe (dolgu < vuruş < işaret) göre sıralanır.
  Geometri karosuna göre float32 yüksek ve düşük parçaya paketlenir (ADR 0878).
- **Vuruş:** kapsül SDF'si; kesik deseni gölgelendiricide yol boyu mesafeden hesaplanır, dönemi 4 px'in altına inince düz
  ve soluk çizgiye döner.
- **Tarama:** çizgiler gölgelendiricide yerel orijine göre üretilir; ek geometri yoktur.
- **Atlas:** girdiler içerikle anahtarlanır; aynı resim ve renk bir kez çizilir.
- **Performans:** yalnız kirlenen katman yeniden kurulur; çizim ölçeği ya da kitaplık değişince bütün katmanlar kurulur.
- **Sözleşme:** WGSL `shaders/wgsl/styled`, düzeni `styled.layout.json`'dadır. `fixtures/style/v1/batches.json` bir katmanın
  GPU'ya yolunu sabitler.

## 8. Sistem kitaplığı

Sistem kitaplığı `crates/native/style/assets/` altındaki `.kstil` dosyalarıdır; olduğu gibi tutulur, elle düzenlenmez.

## SHX çizgi tipi kaynakları

Çizgi tipleri penceresindeki **SHX ekle…**, seçilen şekil dosyasını projenin
kitaplığına gömer. Ortak `cad.library.edit` komutu kullanılır; Python ve MCP
aynı öğeyi oluşturabilir. Kaynak proje dosyasıyla taşınır ve `FENCE.SHX`
ile `fence.shx` aynı kaynak kimliğidir. Kullanılan kaynak silinemez.
Güncelleme aynı kimlikte yapılır; aynı dosya adı ikinci kez çoğaltılmaz.

SHX içeren `.kstil` dosyası sürüm **3** olur; kaynak yoksa şablonlu dosya
2, diğer dosya 1 olarak yazılmaya devam eder. SHX kaynağı bir kitaplık
varlığıdır: `kind: "asset", format: "shx"`; resim boyutları taşımaz.
Tam veri sözleşmesi [KCAD belirtiminde](specs/kcad-v2.md#şema-164--gömülü-shx-şekil-kaynakları).
İlk sürüm klasik shapes 1.0/1.1 şekillerini destekler; Unicode/Big Font
ve genel SHX metin fontu desteği bu teslimin kapsamı değildir.

Python örneği; dosya okuması kullanıcı tarafından seçilmiş yoldandır:

```python
import base64
import hashlib
from pathlib import Path
from kentos import cad

path = Path("/kurum/kaynaklar/fence.shx")
with path.open("rb") as source:
    data = source.read(4 * 1024 * 1024 + 1)
if len(data) > 4 * 1024 * 1024:
    raise ValueError("SHX kaynağı 4 MiB sınırını aşıyor")
item = {
    "id": "shx:" + path.name.lower(), "kind": "asset",
    "name": path.name, "path": ["CAD", "SHX"], "format": "shx",
    "file": path.name,
    "data": "data:application/x-autocad-shx;base64," + base64.b64encode(data).decode(),
    "sha256": hashlib.sha256(data).hexdigest(),
}
command = cad.command("cad.library.edit")
request = command.input_type.from_json({"operation": "create", "item": item})
command.run(doc, request, op="plan").unwrap()  # salt okunur kontrol
command.run(doc, request).unwrap()
```

MCP'de `cad.library.edit` aynı `operation` ve `item` alanlarını, ayrıca açık
çizimin `drawing` kimliğini alır. Şekil dosyasının varlığı, başlığı, özeti ve
şekil programı hataları ortak komut/renderer tarafından denetlenir.


### Çizgi tipinin kullandığı yazı stilleri ve CAD teslimi

`cad.styles.impact` içindeki `follow`, doğrudan bağlı nesnelerin sayısıdır.
Yalnız bir çizgi tipi tanımının kullandığı stil de canlı kaynaktır; `notes`
bu desenlerin sayısını ve adlarını açıklar. GUI'deki kullanım ve silme
koruması aynı domain hesabını kullanır. Ad değiştirmek stil id'sini korur
ve çizgi tipi metin bağlarını birlikte günceller; Undo/Redo da bağı korur.
Bağ varken `cad.styles.edit` silme işlemi `style_in_use` ile yazmadan reddedilir.
Purge bu kaynağı kullanılmıyor saymaz.

```python
query = cad.command("cad.styles.impact")
request = query.input_type.from_json({"target": "textStyle", "id": style_id})
impact = query.run(doc, request, op="plan").unwrap()
for note in impact.notes:
    print(note)
```

Gömülü SHX kullanan `file.export.dxf` ve `file.export.dwg`, doğrulanmış
şekil dosyasını CAD dosyasının yanına yazar. `plan` yalnız
`output.report.shapeResources` içinde dosya/yol/boy/SHA-256 ve `reused`
bilgilerini verir. Aynı baytlı dosya tekrar kullanılır; farklı içerik veya
symlink, çizimin overwrite izni olsa da değiştirilmez. Böyle bir çakışmada
çıktıyı başka klasöre aktarın. SHX kaynağı projeye eklenmemişse kaynak kaybı
raporlanır; dosya sisteminde kendiliğinden aranmaz. Bu teslim otomatik SHX
kaynak ithali veya genel SHX yazı fontu desteği anlamına gelmez.
