# ADR 9377: Sembol yerleştir: kitaplığın nokta sembolü kendi boyu ve dönüşüyle, sembol, çizim ya da blok olarak

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-38
  P2).
- **İlgili:** [ADR 0176](0176-object-templates.md) (nesnenin sembolü), [ADR 9219](9219-ncz-overlays-with-legend-symbols.md)
  (nesnenin saydamlığı kendi sembolünde), [ADR 9317](9317-project-keeps-library-symbols-it-uses.md) (Kitaplığım
  sembolü projeye kopyalanır), [ADR 9404](9404-kcad-schema-frozen.md) (adlı zorunlu uzantı), [ADR 0721](0721-architectural-symbols.md)
  (kitaplığın bloğu aynı adımda eklenir), [ADR 9375](9375-block-insert-paper-size-and-clearance-in-architecture.md)
  (Blok ekle'nin kâğıtta boyu).

## Bağlam

Kitaplıktaki 776 MPYY, 341 genel ve 277 BÖHHBÜY sembolünden birini sahneye koyan bir araç yoktu. Sembol ancak önce bir
nokta çizip **Seçili nesnelere sembol ver** ile ya da sembollü bir nesne şablonuyla verilebiliyordu. Nesnenin sembolü
yalnız kitaplık öğesinin kimliğiydi (`symbol`): nesne başına boy ya da dönüş tutulmuyordu, aynı sembolün iki örneği
farklı boyda konamıyordu. Tek boy ayarı bütün sembolleri birlikte etkileyen **Sembol boyutu**'ydu. Sembolü çizim
nesnelerine ya da bloğa çevirip düzenlenebilir olarak koymanın yolu da yoktu.

## Araştırma

- **İnceleme dosyasının verdiği üretici belgeleri:** plan yazılımlarında sembol kitaplıktan seçilip tıklanan yere,
  kâğıtta milimetre olarak verilen boyla (çizim ölçeğiyle çarpılır) ya da gerçek boyda konur; dönüş yazılır ya da iki
  noktayla gösterilir; sembol bağlı kalır ya da çizgilere açılır.
- **Kural kaynağı (KentOS'un kendi):** sembolün çizimi stil çekirdeğindedir; işaret katmanının boyu, ötelemesi, dönüşü ve
  tutma noktası (`markerVertex`: kutu yere ortalanır, tutma noktası çıkarılır, öteleme eklenir, sonra döndürülür,
  saat yönünün tersine) `crates/native/style/src/svg_marks.rs`'te yazılıdır. SVG çizimini atlas da `svg::picture` ile
  okur; şekillerin çizgisini çizici (`shapes::shape_outline`) PDF'e yazar. Çizim olarak yerleştirme bu okumaları
  kullanır, ikinci bir sembol okuyucu yazılmaz.
- **Yazının boyu:** Etiketleri yazıya çevir etiketin boyunu yazının yüksekliği olarak yazar
  (`geometry-core ops/label_text.rs`); sembolün yazısı da öyle.

## Karar

1. **Veri modeli:** nesnenin görünüşüne (`ObjectLook`) `symbolPlace { size, unit, angle }` eklendi
   (`kentos_contracts::SymbolPlace`). `unit` `paper` (kâğıtta mm, en çok 1000; çizim ölçeği yere çevirir, 1:1000'de
   3 mm 3 m) ya da `world` (metre, en çok 100 000); `angle` derece, saat yönünün tersine, sembolün kendi dönüşüne eklenir
   (0 ise yazılmaz). Yalnız kendi sembolü olan noktada olur (`symbol_place_problem`); başka nesnede ve sembolsüz noktada
   reddedilir. Bulut veritabanı projesinde sunucu onu nesnenin `look` sütununda saklar ve aynı kuralla denetler
   (7 Aralık 2026, plan/bakim.md BK-91; o güne dek kaydedilen noktada yitiyordu, yitmiş olan geri gelmez).
2. **`.kcad`:** ikinci adlı zorunlu uzantı **`kentos.symbol-places`** (spec §3.6.1): nesnenin `symbolPlace`'i
   `{size, unit, angle?}` olarak yazılır, yazıcı adı yalnız bir nesne onu taşırken listeye yazar; başka her çizim bayt
   bayt eskisi gibi. Görünüşün öbür parçalarından farklı olarak şema 48'i istemez (`ObjectLook::is_empty_in_schema`).
   Sütunlu aktarımda görünüşün 256 biti. Bağımsız Python okuyucusu ve örnek yazıcısı aynı adı öğrendi; örnek
   `symbol-places.kcad`, altı bozuk dosya (`broken/symbol-places-*`).
3. **Çizim:** katman programı nesnenin sembolünü kendi boyu ve dönüşüyle türetir (`style-core placed.rs`): sembolün boyu
   en büyük katmanının boyudur (`natural_size`), her katmanın boyu, yüksekliği, ötelemesi, çizgi ve hale genişliği
   `boy / doğal boy` ile çarpılır; gerçek boyda katmanlar metre olur (`"unit": "m"`), dönüş her katmanın kendi dönüşüne
   (ifadesine de) eklenir. Saydamlık gibi her boy ve dönüş kendi kimliğiyle türetilir (`#yer…`).
4. **Komut `cad.symbols.place` v1:** `{layerId, symbol, at[], size, unit, angle, as, color?, attrs?}`, tek geri alma
   adımı “Sembol yerleştir”. Sembol önce projenin kitaplığında, sonra KentOS'unkinde aranır (barındırıcı kendi
   kitaplığını verirse önce onda: `ExecutionContext::with_library`).
   - **`as: symbol`** (öntanımlı): her yere sembolün kimliğini ve `symbolPlace`'i taşıyan bir nokta; `attrs` noktanın
     öznitelikleri olur, sembolün değişken yazıları onları canlı okur. Kitaplıkta bulunamayan kimlik yine yazılır,
     `symbol_not_found` uyarısıyla (nesne şablonunun kimliği gibi).
   - **`as: drawing`:** sembol `kentos_style_library::drawing::symbol_drawing` ile çizgi, dolu alan (dolu tarama, delikleri
     çift-tek kuralıyla) ve yazıya çevrilir, ölçeklenip döndürülür ve `cad.entities.create`'in kurallarıyla yazılır;
     değişken yazılar `attrs`'tan bir kez okunur. Resim katmanının çizim nesnesi yoktur: `symbol_part_left_out` ve
     `leftOut`. Çizgi genişliği boyun kâğıttaki payıdır.
   - **`as: block`:** aynı nesneler dönüşsüz tek bir blok olur, adı “Sembol <kimlik> <boy> mm” (ya da “m”); çizimde o
     adda blok varsa o kullanılır, yoksa aynı adımda eklenir (`added`, ADR 0721'in yolu); her yere döndürülerek
     yerleştirilir.
   - Ret sırası: `invalid_input` (yer yok ya da 10 000'den çok), `not_finite`, `invalid_symbol_size`, sürüm, katman,
     `unknown_symbol` (çizim ya da blok olarak), `not_a_point_symbol` (çizgi ya da alan sembolü, ya da boyu ifadeyle
     verilen).
5. **Sistem kitaplığı ve okuyucuları komutların altına indi:** sistem kitaplığı (`system.rs`), SVG okuyucu (`svg.rs`),
   vektör resim türleri (`picture.rs`) ve işaret şekilleri (`shapes.rs`) stil sayfasından `kentos-style-library`'ye
   taşındı; stil sayfası onları eski yollarıyla yeniden verir. Komutun çizimi böylece atlasın ve çizicinin okuduğundan
   gelir. Kitaplık dosyaları yerinde kaldı (`crates/native/style/assets/`).
6. **Araç Sembol yerleştir (`tool.symbolPlace`):** Ekle sekmesinde yeni **Sembol** paneli (Yerleştir, Kitaplık). Sembol
   seçilmemişken düğme **Stil yöneticisi**'ni seçme kipinde açar (`symbols.library`; İşaret süzgeci, kategoriler: Temel,
   MPYY, Genel, Kent, BÖHHBÜY, Kitaplığım, Proje; arama; küçük resimler). Seçince araç başlar; Kitaplığım sembolü
   projenin kopyası olarak verilir (ADR 9317), böylece dosya onu her yerde çizer ve komut onu bulur. Araç açık kalır,
   her tıklama bir yerleştirme ve bir geri alma adımıdır. Seçenekler:
   - **Sembol (S):** kimlik ya da adın bir sözcüğü (“trafo”), menüsünde **Sembol kitaplığı…**;
   - **Boyut (B):** yazılır ya da iki noktayla gösterilir (aralarındaki uzaklık; kâğıtta birimde çizim ölçeğine bölünür);
   - **Birim (R):** kâğıtta / gerçek boy;
   - **Dönüş (Ç):** derece yazılır ya da iki noktayla gösterilir (bir çizgiye hizalamak: iki ucu yakalanarak);
   - **Biçim (F):** kitaplık sembolü / çizim olarak / blok olarak.
   İmleçteki hayalet komutun çizim planıdır (sembol, boy, dönüş ve ölçek değişince bir kez yapılır, imlece taşınır).
   Nesneler etkin katmana gider.
7. **DXF:** sembol olarak konan noktanın boyu ve dönüşü KentOS'un genişletilmiş verisinde (`symbolplace`) gider ve geri
   okunur; çizim olarak konan sembol sıradan çizgi, tarama ve yazı olarak aynı görünüşle gider.
8. **Tarayıcı yan panel değil, Stil yöneticisi:** incelemenin istediği küçük resimli, kategorili, aranır tarayıcı Stil
   yöneticisinde zaten vardır; ikinci bir tarayıcı yazılmadı, seçme kipine yeni bir hedef (`PickTarget::Place`) eklendi.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Sembol yerleştir, Sembol kitaplığı | var | var | var | yok: CBS'de nokta verisi katmanın stiliyle sembolleşir; çizim nesneleri CBS proje dosyasına yazılmaz (CLAUDE.md §25 kural 5) |
| Nesnenin kendi sembol boyu ve dönüşü (çizim, dosya, DXF) | var | var | var | var: ortak çekirdek, CBS'nin açtığı CAD dosyasında da çizilir |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python | var | `cad.symbols.place` (`kentos.cad.symbols.place`), `python/tests/test_symbol_place.py` |
| MCP, yapay zekâ ajanı | var | katalogdan; nesne ekler, var olanı değiştirmez (yıkıcı listesinde değil) |
| Eklenti | var | `run`/`call` ile aynı komut |

## Sınırlar

- Yerleştirilmiş noktanın boyunu ve dönüşünü Özellikler panelinden değiştirmek bu dilimde yok; yeniden yerleştirilir.
- Ölçek değişince küçülen (ölçekli açıklama gibi) sembol yok: kâğıtta boy her ölçekte kâğıtta aynı boydur, çünkü sembol
  çizim ölçeğiyle çizilir; çizim olarak ya da blok olarak konan sembol konduğu ölçekte kalır.
- Çizim olarak yerleştirmede resim katmanı ve SVG'nin maskesi, degradesi ve yazısı çizilmez (söylenir).

## Doğrulama

- Ortak durumlar: `fixtures/commands/v1/cad.symbols.place.json` (34 durum, `scripts/fixtures/symbol_place_cases.py`).
- `kentos-kcad` (örnek ve bozuk dosyalar, yeniden yazınca aynı baytlar), `scripts/fixtures/kcad_v2_reference.py --check`.
- `style-core placed`, `style-library drawing` (bütün sistem işaretleri çizime çevrilir), `contracts look`.
- `kentos-formats` `dxf_write::looks::a_placed_symbol_s_size_and_turn_come_back`.
- `kentos-interaction` `symbol_place` (3 mm 30° ağaç, 6 mm ikincisi ilkini değiştirmez; çizim olarak nesneler; iki
  noktayla boy ve dönüş; sözcükle sembol).
- Masaüstü `symbol_place_tests` (düğme Stil yöneticisini açar, seçim aracı başlatır); resimler
  `.run/gui-evidence/kullanim-9377/`: 01 sembol kitaplığı, 02 farklı boy ve dönüşte semboller, çizim olarak ağaç.
