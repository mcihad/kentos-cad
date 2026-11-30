# ADR 9368: Şeritte grubun adı yalnız başlık, seyrek araçlar Diğer ⌄'de; Görünüş ayarları Çizim motoru'na açılır; şerit ve ayarlar aynı seçenekleri aynı adla sunar

- **Durum:** kabul edildi (2026-11-30). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-28
  P2, G30-29 P3, G30-30 P3).
- **İlgili:** [ADR 9367](9367-line-weight-size-paper-true-or-screen.md) (Çizgi kalınlığının boyu), DESIGN.md §7.3
  (şerit panelleri; panelin seyrek araçları).

## Bağlam

- **G30-28:** panelin seyrek araçları grubun adına bağlı bir menüdeydi (“Gezinme ⌄”, “Görünüş ⌄”, “Paneller ⌄”). Ad
  başlık gibi okunuyor, tıklanabilir olduğu yalnız küçük ⌄'ten anlaşılıyordu; menüsü olmayan grubun adı (Görünümler)
  tıklanınca bir şey yapmıyordu. Çizgi kalınlığını göster yalnız bu gizli menüde ve durum çubuğundaydı, Tam ekran da
  öyle.
- **G30-29:** Görünüş grubunun ayar düğmesi Uygulama ayarları → Görünüm'ü (tema, vurgu, yazı tipi) açıyordu; grubun
  seçenekleri Çizim motoru bölümündeydi.
- **G30-30:** ayarlarda Yazıların boyu dört değerli (Türe göre, Kaybolmasın, Gerçek boy, Ekranda sabit), şeritte üç
  değerliydi ve adları başkaydı (“Yazılar gerçek boyda”); seçili değer Renk kipi ve Yazıların boyu'nda ✓, Sembol
  boyutu'nda ● ile işaretleniyordu.

## Araştırma

- **Apple, Human Interface Guidelines (Pull-down buttons, Menus):** bir menüyü açan düğme ne açtığını adıyla söyler;
  birbirini dışlayan seçenekler tek bir işaretle gösterilir
  ([Pull-down buttons](https://developer.apple.com/design/human-interface-guidelines/pull-down-buttons),
  [Menus](https://developer.apple.com/design/human-interface-guidelines/menus)).
- **KentOS kararı:** başlık başlıktır; menü açan şey adını taşıyan bir düğmedir. Aynı ayar iki yerde aynı değerleri
  aynı adla sunar.

## Karar

- **G30-28:** kitin `Group`'u grubun adını düz başlık olarak çizer; seyrek araçlar varsa yanında **Diğer ⌄** düğmesi
  (`ribbon::layout::MORE`) durur. Harf ipucu, menü kimliği ve aramanın parlattığı yer düğmeye geçer. Görünüş'te
  **Çizgi kalınlığı ▾** (Çizgi kalınlığını göster ve Boyu, ADR 9367), Paneller'de **Tam ekran** görünür düğmedir;
  Paneller'in Diğer'inde Şerit harf ipuçları kalır.
- **G30-29:** Görünüş'ün ayar düğmesi `view.engineSettings`'i (Çizim motoru ayarları…) çalıştırır: Uygulama ayarları
  Çizim motoru'nda açılır. Bölümün ilk satırları Görünüm kipleri, ardından Semboller ve çizgiler (Çizgi kalınlığı ve
  boyu dahil) gelir; cihazın grafik ayarları ve 3B görünüm onlardan sonradır. Komut ayarlar penceresinde de bir
  satırdır.
- **G30-30:** Yazıların boyu menüsü ayarın dört değerini taşır (`view.annotationSize.type` Türe göre eklendi), adlar
  ayarlarla aynıdır (“Yazıların boyu: Kaybolmasın / Gerçek boy / Ekranda sabit / Türe göre”). Renk kipi, Yazıların
  boyu ve Çizgi kalınlığının boyu tek seçimli menü sayılır (`is_choice`): hepsinde seçili değer ● ile işaretlenir,
  Sembol boyutu ve Tema'daki gibi.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Diğer ⌄ düğmesi (kit) | var | var | var | var |
| Görünüş: Çizgi kalınlığı, Yazıların boyu'nun dört değeri, ayar düğmesi | var | var | var | var |
| Paneller: Tam ekran görünür | var | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Şeridin ve ayar penceresinin düzenidir; görünüm komutları çizimi değiştirmez. |

## Doğrulama

- `view_tab_tests::the_line_weight_size_is_chosen_from_the_ribbon_and_kept`, `ribbon_tests`, `module_tests`,
  ayar ve katalog sınamaları; şerit fikstürü (`scripts/fixtures/ribbon_cases.py`) ve `scripts/ui/ribbon.py`.
- Resimler `.run/gui-evidence/kullanim-9367/`: 03 Görünüm sekmesi (Diğer ⌄, Çizgi kalınlığı, Tam ekran), 04 Görünüş
  ayarları (Çizim motoru'nun ilk satırları).
