# ADR 9366: Çoklu çizginin sık seçenekleri önde, kapalı şeklin alanı söylenir ve satırda kalır, sıfır uzunlukta etiket yok, macOS kısayolları ⌘/⌥ ile, tema rengi adıyla

- **Durum:** kabul edildi (2026-11-30). Kaynak: kullanım incelemesi, 30 Kasım 2026, dördüncü ve beşinci tur
  (`gis-eksik-30-11-2026.md`, G30-21 P3, G30-22 P3, G30-23 P3, G30-24 P3, G30-25 P3, G30-33 P3).
- **İlgili:** [ADR 0258](0258-closed-and-wide-polylines.md) (Çoklu çizginin Kapat ve Genişlik), [ADR 1100](1100-office-standard-blocks-templates-and-value-origin.md) §5
  (Bu değer nereden geliyor?), UR-002 (kısayolların platform yazımı, `keys::shown`).

## Bağlam

- **G30-21:** varsayılan genişlikte Çoklu çizginin satırında Yay, Uzunluk, İzle, Akış, Genişlik görünüyor; Kapat, Geri,
  Bitir eklenme sırasıyla sona düştüğü için Diğer'e taşıyordu.
- **G30-22:** kapalı alanın sonucu durum çubuğunda “Kapalı alan…” diye kesiliyor, birkaç saniyede gidiyordu; kapalı
  çoklu çizginin iletisi çevreyi veriyor, alanı vermiyordu.
- **G30-23:** imleç tuvalden çıkınca son noktadaki etiket “0.000 m · Açı 90.0000°” gösteriyordu (eş noktalar arasında
  yön tanımsız).
- **G30-24, G30-33:** macOS'ta Başlangıç (“Ctrl+Alt+N”, “Ctrl+O”), Menülerde ara (“Alt+Q”), şeridi daraltma ipucu
  (“Ctrl+F1”) ve Uygulama ayarları (“Ctrl+,”) Ctrl ile yazıyordu; hızlı erişimdeki Uygulama ayarları'nın ipucunda
  kısayolu yoktu.
- **G30-25:** Öznitelikler'in “Bu değer nereden geliyor?” bölümü rengi temanın iç anahtarıyla (`ink · Katman`)
  yazıyordu.

## Araştırma

- **Apple, Human Interface Guidelines (Keyboard):** kısayollar menüde ve ipuçlarında simgelerle, değiştiriciler
  Control ⌃, Option ⌥, Shift ⇧, Command ⌘ sırasıyla yazılır
  ([Keyboards](https://developer.apple.com/design/human-interface-guidelines/keyboards)).
- **KentOS kararı:** kullanıcının en sık gereken seçenekleri satırın başındadır; sonuç değeri, imleç tuvalden
  ayrılmadan okunabilecek yerde (komut satırında) kalır. Arayüz iç anahtar adı söylemez.

## Karar

- **G30-21:** Çoklu çizgide (açık) satır Kapat (iki noktadan sonra), Geri ve Bitir ile başlar; Yay, Uzunluk, İzle,
  Akış, Genişlik ardından gelir; dar satırda önce bunlar Diğer'e taşar.
- **G30-22:** kapalı çoklu çizginin iletisi “Kapalı çoklu çizgi eklendi: çevre 280.000 m, alan 4000.00 m²” (proje alan
  birimiyle; alan `bulge_ring_area`). Kapalı alan ve kapalı çoklu çizgiden sonra aracın ilk adımında satır
  “son alan: …” notunu taşır. Durum çubuğundaki ileti eskisi gibi tıklanınca Komut geçmişi'ni açar, ipucu tam metindir.
- **G30-23:** son noktanın kendisinde (uzunluk sıfır) zincir önizlemesinin etiketi gösterilmez.
- **G30-24, G30-33:** Başlangıç penceresinin kısayolları, Menülerde ara'nın ipucu ve gövdesi, şeridi daraltmanın
  ipucu (kitin `Ribbon::fold_keys`'i), Uygulama ayarları penceresinin başlığı ve hızlı erişim düğmelerinin ipuçları
  (`Ribbon::quick_with_keys`, kullanıcının kısayolu) `keys::shown` ile yazılır: macOS'ta ⌥⌘N, ⌘O, ⌥Q, ⌘F1, ⌘,.
  `mac_keys` tek başına Alt'ı da ⌥ yapar.
- **G30-25:** tema renkleri adlarıyla (`theme_color_words`, paylaşılan): `ink` “Çizim rengi (tema)”, `fg` “Tema ön
  planı”, `paper` “Kâğıt (arka plan)”; Katman özellikleri de aynı sözü kullanır.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Çoklu çizgi sırası, alan sözü, sıfırda etiket yok | var | var | var | var (çizim araçlarında) |
| Kısayol yazımı, tema rengi adı | var | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Satır, ipucu ve ileti pencerenindir; çizim komutları değişmedi. |

## Doğrulama

- `map_drawing_tools_tests`: `the_polylines_kapat_geri_bitir_lead_the_line`,
  `a_closed_polyline_says_its_area_and_the_line_keeps_it`, `mac_keys_and_theme_colours_are_said_in_words`;
  `kentos-interaction` `chain_tests::no_tag_on_the_last_point_itself`.
- Resimler `.run/gui-evidence/kullanim-9366/` (Çoklu çizgi satırı, son alan, Başlangıç'ın kısayolları).
