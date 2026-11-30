# ADR 9369: Kalınlık listeleri DXF'in 24 değerini ve elle değeri sunar; projenin kalem kalınlıkları; ekrandaki kalınlık çarpanı

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-27
  P2).
- **İlgili:** [ADR 0139](0139-object-line-weight.md) (nesnenin kalınlığı), [ADR 9367](9367-line-weight-size-paper-true-or-screen.md)
  (Çizgi kalınlığının boyu), [ADR 9404](9404-kcad-schema-frozen.md) (şema dondu, yeni alan adlı uzantıyla),
  `docs/specs/kcad-v2.md` §3.6.1.

## Bağlam

Kalınlık listeleri (Öznitelikler, şeridin Kalınlık'ı, katman menüsü, ölçü ve açıklama stilleri) aynı altı değerli
diziyi (`0.13 … 0.70 mm`) kullanıyordu. Komut 0–100 mm arasındaki her değeri kabul ediyordu (`invalid_line_weight`),
sınır yalnız arayüzdeydi: harita ve imar paftalarında sık kullanılan 1.00, 1.40 ve 2.00 mm verilemiyordu; içe alınan
1.00 mm yalnız o nesnenin listesine giriyordu. Elle değer, adlı kalem ve ekranda kalınlık çarpanı yoktu.

## Araştırma

İnceleme dosyasının verdiği üretici belgeleri:

- **DXF'in kalınlıkları:** geçerli değerler 0, 0.05, 0.09, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30, 0.35, 0.40, 0.50, 0.53,
  0.60, 0.70, 0.80, 0.90, 1.00, 1.06, 1.20, 1.40, 1.58, 2.00 ve 2.11 mm (grup kodu 370, mm'nin yüzde biri); listede
  olmayan değer en yakın geçerli değere yuvarlanır
  ([LineWeight](https://help.autodesk.com/cloudhelp/2018/ENU/OARX-ManagedRefGuide/files/OREFNET-Autodesk_AutoCAD_DatabaseServices_LineWeight.html),
  [-LWEIGHT](https://help.autodesk.com/cloudhelp/2018/ENU/AutoCAD-LT/files/GUID-B67E6B06-D2FE-49FB-8289-96DBD74F8A0C.htm)).
  Kalınlık ayarları penceresi model sekmesinde ekran ölçeği (piksel çarpanı) verir
  ([Lineweight Settings](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-LT/files/GUID-1BB43E62-DF93-494E-ACF2-55824ACD5130.htm)).
- **Türkiye'de yaygın harita yazılımı:** katmanın kalınlığı serbestçe yazılır; kalem kalınlıkları ayrı bir pencerede
  tanımlanır ([Katman Özellikleri](https://wiki.netcad.com.tr/pages/viewpage.action?pageId=217387692),
  [CAD Katmanlar](https://wiki.netcad.com.tr/pages/viewpage.action?pageId=218153658)).
- **ISO 128 çizgi genişlikleri:** 0.13, 0.18, 0.25, 0.35, 0.5, 0.7, 1, 1.4, 2 mm; her biri öncekinin yaklaşık √2 katı.
  Hepsi DXF'in 24 değerinin içindedir.

## Karar

- **Ortak çekirdek:** `kentos_contracts::line_weights` DXF'in 24 değerini (`DXF_HUNDREDTHS`), ISO 128 dizisini
  (`ISO_SERIES`), en yakın DXF değerini (`dxf_nearest`, DXF yazıcısı da bunu kullanır) ve kalemleri (`Pen`,
  `pens_problem`) taşır.
- **Listeler (masaüstü, `ribbon_panels::weights`):** Katmana göre; projenin kalemleri adlarıyla (“Kalın · 0.70 mm”);
  ISO 128 dizisi; kullanılan değer listede yoksa o; DXF'in öbür değerleri (menülerde “Diğer kalınlıklar” alt menüsü,
  Öznitelikler'in listesinde ayrı bir grup); “Diğer…”. Öznitelikler, şeridin Kalınlık'ı, katman menüsü, ölçü satırları ve
  açıklama stilleri aynı listeyi kullanır. Değer adı her yerde kalemin adını taşır.
- **Diğer… (`weight_ask`):** milimetre yazılır (virgül de olur), 0–100 mm; seçili nesneler, yeni nesneler (şerit) ya da
  katman için. DXF'in tutamadığı değerde pencere “DXF dosyası yalnız 24 kalınlık tanır: dışa aktarılınca 1.20 mm
  yazılır. Çizim ve pafta 1.25 mm ile kalır.” der. Uygulama listenin seçimiyle aynı olaydan ve komuttan geçer
  (`cad.entities.set`, katmanın kalınlığı). Ölçü ve açıklama stillerinin listesinde Diğer… yoktur: oradaki değerler
  DXF'in 24'üdür.
- **Kalem kalınlıkları (proje ayarı):** `settings.pens`, en çok 64 kalem: ad (harf büyüklüğü dışında, Türkçe I ile tek,
  1–64 karakter, başında ve sonunda boşluk yok) ve kalınlık (0–100 mm, başka kalemle aynı değil). `cad.settings.set`'in
  `pens` anahtarı listeyi bütün olarak yazar. Kalem bir değere ad verir; nesne ve katman kalınlığı değeri tutar (kalemi
  anmaz). Adıyla kalan bir kalemin kalınlığı değişince o eski kalınlığı kendi kalınlığı olarak tutan nesneler ve o
  kalınlıkta çizilen katmanlar yenisini alır; kalemlerle birlikte tek geri alma adımı “Kalem kalınlıkları” (`Op::Pens`,
  geri al hepsini verir). Değişiklikten önceki kalınlıklar karar verir (iki kalem yer değiştirebilir). Kilitli katmandaki
  nesne kalır ve sayılır (`penLocked`); çıktı `penObjects`, `penLayers` sayar. Ad değişirse çizim değişmez. Proje
  ayarları › Birim ve ölçek'te “Kalem kalınlıkları” tablosu (ad, mm, Kaldır, Kalem ekle) Kaydet'te bu komutu çalıştırır.
  Ölçü stillerinin parça kalınlıkları kalemleri izlemez (stil kendi değerini tutar).
- **.kcad:** kalemler belgenin ilk adlı zorunlu uzantısıyla gelir: `kentos.pens` (spec §3.6.1). Yazıcı adı yalnız proje
  bir kalem tanımlarken başlığa yazar; öbür her çizim baytı baytına eskisidir. Okuyucu `pens`'i yalnız ad listedeyken
  okur, yoksa `unknown_field`. İki okuyucu (Rust `header::EXTENSIONS`, Python `KNOWN_EXTENSIONS`) adı birlikte
  öğrendi; örnekler `pens.kcad` ve dört bozuk dosya.
- **Ekrandaki kalınlık çarpanı:** `graphics.lineWeightScale` (×0.5, ×1, ×1.5, ×2, ×3; öntanımlı ×1), Çizim motoru →
  Semboller ve çizgiler'de ve şeridin Çizgi kalınlığı ▾ menüsünün “Çarpan” bölümünde (`view.lineWeightScale.*`, tek
  seçim). Model ekranında tutulan genişliği (Kâğıt kalınlığı, Ekranda sabit) çarpar (`DecodeOptions::weight_scale`);
  Gerçek boyu, paftayı, PDF'i ve kayıtlı kalınlığı değiştirmez.
- **Pafta ve DXF:** pafta ve PDF kalınlığı mm değeriyle basar (değişmedi); DXF yazıcısı en yakın 24 değerden birini
  yazar ve farkı raporlar (değişmedi, kural artık ortak çekirdekte).

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Kalınlık listeleri, Diğer… | var | var | var | var (çizim ve açıklama katmanları) |
| Kalem kalınlıkları (proje ayarı ve `pens`) | var | var | var | var (çizim katmanları kalınlıkla çizilir) |
| Ekrandaki kalınlık çarpanı | var | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python | var | `cad.settings.set(pens=[cad.Pen(...)])`, sınaması `python/tests/test_pens.py`. |
| MCP, yapay zekâ ajanı | var | `cad.settings.set` aracının `pens` anahtarı (katalogdan). |
| Eklenti | var | `cad.settings.set` eklentiye açık olduğu kadar; yeni yetki yok. |
| Diğer… ve ekran çarpanı | yok | Pencere ve bu cihazın görünüm ayarı; değer `cad.entities.set` ve katman komutuyla yazılır. |

## Doğrulama

- `kentos-contracts` `line_weights::tests`; `kentos-kcad` fixtures (296 geçerli, uzantılı örnek ve bozuklar),
  `scripts/fixtures/kcad_v2_reference.py --check`; `cad.settings.set` ortak durumları (161, kalemler 15 durum);
  `kentos-native-style` `weight_caps::the_screen_factor_widens_a_held_width`; masaüstü
  `line_weight_list_tests` (Diğer…'nin üç hedefi, kalemlerin ayarı ve geri alma, şeritten çarpan),
  `ribbon_panels::weights::tests`, `weight_ask::tests`, `project::settings::pens::tests`; `kentos-mcp`; Python
  `test_pens`.
- Resimler `.run/gui-evidence/kullanim-9369/`: 01 Öznitelikler'in kalınlık listesi, 02 Diğer… ve DXF notu, 03 Kalem
  kalınlıkları, 04 Çizgi kalınlığı ▾ (Boyu ve Çarpan).
