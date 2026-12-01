# ADR 9394: Şeridin görsel dili: tek ikon ailesi, anahtarlar, etiket çizgisi, grubun ayarı

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-49).
- **İlgili:**
  - [ADR 9390](9390-ribbon-grid-corner-and-tab-balance.md): grubun ayarı köşe panelinin sonunda.
  - [ADR 9392](9392-ribbon-button-kinds-and-chosen-way.md): büyük düğmelerin adı aynı çizgiden başlar.
  - [ADR 0054](0054-desktop-draws-the-web-icons.md): masaüstü kataloğun SVG ikonlarını çizer.

## Bağlam

İnceleme Mimari, Görünüm, Çıktı ve Dosya'nın büyük düğmelerini yan yana koydu. Gördükleri:

- **İkonlar:** aynı aileden değil. Mutfak dolu ve kalın çizgili, Duvar ve Oda ince; Paneller ve Bilgi daha büyük. Çizgi
  kalınlığı ve optik boyut düğmeden düğmeye değişiyor.
- **Etiketler:** bazı büyük düğmeler iki satır etiket taşıyor, bazıları tek. Düğme yükseklikleri ve ikonla etiketin
  hizası kayıyor.
- **Anahtarlar:** Dolgular, Alan sınırları ve Saydamlık açıkken dolu zeminle, basılı kalmış bir komut gibi görünüyor.
- **Grubun ayar işareti:** çok küçük, amacı belirsiz, hangi grupta olduğu kurala bağlı değil.

## Araştırma

- **Şerit kılavuzu** (Microsoft, “Ribbons”, <https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-ribbons>):
  - büyük ve küçük düğme iki sabit boydur, ikonlar aynı ızgarada ve aynı ağırlıktadır;
  - açma kapama komutu (toggle) basılı bir komuttan ayrı görünür;
  - grubun ayarı grubun altında, hep aynı yerdedir.
- **KentOS'ta var olan:**
  - ikonlar arayüz kataloğunda 20'lik ızgaradadır (`catalog/v1/desktop.json`, `icons`, 1 391 ikon);
  - kit onları kendi ayrıştırıcısıyla çizer (`kentos_ui::icon::svg`);
  - DESIGN.md §6 köşe araçlarında yapılan kenarı kalın (2,4), tutamaçları dolu çizer.

## Karar

1. **Izgara ve ağırlık:** ızgaranın çizgisi 1,5 birimdir (1,4'tü). Büyük düğmenin ikonu 32 px'dir (28'di), çizgisi 1,5
   px'de kalır, büyüyünce ağırlaşmaz. Küçük ikon 16 px.
2. **Ailenin ölçüsü:** kit bir ikonun ızgaraya ne koyduğunu ölçer (`kentos_ui::icon::facts`):
   - mürekkep: çizgiler uzunlukları ve kalınlıklarıyla, dolgular alanları ve saydamlıklarıyla;
   - kapladığı yer;
   - en kalın opak çizgisi.
   
   Dört modülün şeridindeki her büyük düğmenin ikonu `icon_family_tests` ile denetlenir:
   - mürekkep ızgaranın %8–36'sı;
   - en geniş yanı 11–18 birim, ızgaranın içinde (0,5–19,5);
   - çizgi en çok 2,4 (köşe aracının vurgusu).
   
   Ölçüye uymayan altı ikon yeniden çizildi:
   - **Öznitelik tablosu:** en ağırdı; dolgusu kalktı, çizgisi azaldı.
   - **Kılavuz:** en hafif ve en küçüktü (13 × 8); büyüdü.
   - **Plan yolu:** ızgaranın dışına taşıyordu; %85'e indi.
   - **Kat planı paftaları:** arkadaki pafta yalnız görünen kenarlarıyla çizildi.
   - **Raster ekle:** hücre dolguları ve ızgara çizgisi inceldi.
   - **glTF ver:** oku ızgaraya çekildi.

   İncelemenin adıyla andığı Mutfak da inceldi: dolgulu kulpları yerine kısa kulp çizgileri aldı. Şeritte ADR 9390'dan
   beri küçük düğmedir, ölçüye girmez.
3. **Etiketin çizgisi:** her büyük düğmenin ikonu aynı yükseklikte bir bölgededir, adı aynı çizgiden başlar; ad en çok iki
   satırdır (ADR 9392).
4. **Anahtar:** `checked` durumu olan komut (Izgara; Görünüş'ün Çizgi kalınlığı, Dolgular, Alan sınırları ve Saydamlık'ı)
   basılı zeminle değil, ikonunun sağ alt köşesindeki 6 px noktayla gösterilir (`Button::switch`): açıkken dolu vurgu,
   kapalıyken soluk halka. Komutla anahtar yan yana durduğunda biri basılı komut gibi görünmez.
5. **Grubun ayarı:** ayrı işaret kalktı. Grubun ayarı köşe panelinin sonundaki satırdır, adı açtığı şeydir (“Katman
   stili…”, “Görünüş ayarları…”, “Proje ayarları…”); ADR 9390. Her grupta aynı yerdedir.
6. **DESIGN.md:** §7.3.1'e “Şeridin görsel dili” tablosu eklendi: ikon ızgarası, düğme boyları, aralıklar, durumlar.
   §6'nın ölçüleri güncellendi.
7. **İkonun yeri tam pikseldir:** kit ikonu SVG resmi olarak çizer. Düzen onu kesirli bir yere koyunca GPU resmi
   pikseller arasından örnekliyordu. Kesirli yerler: kesirli genişlikte grubun sütunu, 26 px satırda ortalanan 9 px ok.
   Mimari'nin Yerleştir grubunda orta satırın bölünmüş düğme okları yassı (8 px), üst ve alt satırdakiler uzun (10 px)
   çıkıyordu.
   - Glif artık yerini ve boyunu tam piksele yuvarlar (`icon::snapped`); her satırın oku aynı 9 px'tir. Kural bütün
     ikonlar içindir.
   - Kitin sınamalarındaki yazılım çizicisi resmi zaten tam piksele koyar. Kusur yalnız GPU'da görünüyordu: masaüstü
     resimlerinde ve gerçek pencerede.
8. **Öğenin saydamlığı okunur:** ayrıştırıcı öğenin `opacity` özniteliğini okumuyordu; dokuz ikonun soluk parçası tam
   mürekkeple çiziliyordu. Örnekler: Saydamlığı göster'in ön karesi, Gri renk kipinin üç tonu, Gezgin, Pafta seti,
   Kat görünümü'nün alt katı. `opacity` artık dolguyu ve çizgiyi birlikte soldurur; ölçü de onu sayar.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | İkonlar, düğmeler ve anahtarlar kitin ve kataloğun ortak parçasıdır; sınama dört modülün büyük düğmelerini ölçer |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu iş arayüzün görünüşüdür; komut değişmedi |

## Sınırlar

- **Ölçülen:** yalnız büyük düğmelerin ikonu (incelemenin karşılaştırdığı). Küçük ikonlarda bilinçli dolgular (renk
  kipinin örnekleri, sınıflandırmanın hücreleri) ve vurgu çizgileri durur.
- **Dolgusuz:** büyük ikonlarda da DESIGN.md §6'nın istisnası kalır: tutamaçlar ve %14–35 saydam alan dolguları (Plan
  yolu'nun yol yüzeyi gibi). Ölçü onları mürekkebe saydamlıklarıyla sayar, aileyi ağırlaştıramazlar.
- **Ölçünün kaba yanı:** kapladığı yer kübik eğrinin denetim noktalarıyla değil, sekiz adımlı çizgisiyle ölçülür. Yay
  (`A`) ayrıştırıcının ürettiği kübiklerle sayılır.
- **Vitrin:** arayüz vitrininin kayıtlı görüntüleri (`make ui-snapshots`, `apps/ui-showcase/snapshots.json`) ikon
  boyuyla değişir. Elle koşulan bir karşılaştırmadır, bu dilimde yeniden yazılmadı.

## Doğrulama

- Kit (`kentos-ui --features snapshot --lib`, 382 sınama):
  - `a_glyph_lands_on_whole_pixels`: glif tam piksele oturur;
  - `an_elements_opacity_fades_its_fill_and_its_stroke`: `opacity` dolguyu ve çizgiyi soldurur, soluk geniş çizgi
    vurgu sayılmaz.
- Masaüstü:
  - `icon_family_tests::every_large_icon_is_of_one_family`: dört modülün her büyük ikonu ölçüye uyar;
  - `icon_family_tests::report`: büyük ikonların mürekkebi, yeri ve kalınlığı tablosu.
- GPU'da çizilen resimde Yerleştir'in üç satırındaki okların piksel değerleri aynıdır. Önce orta satırınki 4, öbürleri 6
  piksel satırıydı.
- Resimler:
  - `.run/gui-evidence/kullanim-9392/04-gorunum.png`: Görünüş'ün anahtarları noktalarıyla, menüler okları yanlarında;
  - `.run/gui-evidence/kullanim-9392/05-saydamlik-kapali.png`: kapalı Saydamlık soluk halkasıyla, ön karesi yarı saydam;
  - `.run/gui-evidence/kullanim-9390/sonra/`: her modülün her sekmesi üç genişlikte, büyük ikonlar 32 px.
