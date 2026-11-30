# ADR 9370: Bölünmüş görünümün başlıkları aynı ve adlı; Genel bakış ve Büyüteç taşınır, yerinde kalır ve yoldan çekilir

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-31
  P3, G30-32 P3).
- **İlgili:** [ADR 0523](0523-linked-views-themes-and-swipe.md) (görünüm teması), [ADR 0576](0576-per-view-time-scale-link-and-revisions.md)
  (görünüm başına zaman, ölçek, bağ), [ADR 0181](0181-overview-and-magnifier.md) (Genel bakış ve Büyüteç).

## Bağlam

- **G30-31:** Böl'den sonra etkin görünümün başlığında yalnız “Çizimdeki gibi” listesi ve ölçek, öbür görünümde
  “Açık çizim”, “Çizimdeki gibi” ve “Bağ: yok” vardı. Projede katman durumu yokken tema listesi tek öğeliydi; neyi
  seçtiği yazmıyor, ipucu yoktu.
- **G30-32:** Genel bakış sol üstte, Büyüteç sağ üstte sabit açılıyor, altındaki çizgiyi örtüyordu. Büyüteç imleç
  yaklaşınca öbür yana geçiyordu ama imleç kartın üstüne hızla gelince çizim alanı imleci görmüyor, kart yerinde
  kalıyordu.

## Araştırma

- **Apple, Human Interface Guidelines (Panels, Pop-up buttons):** bir yüzer panel kullanıcının sürükleyebileceği
  yerdedir ve konumunu korur; tek seçenekli bir açılır düğme seçim sunmaz, değer düz yazılır
  ([Panels](https://developer.apple.com/design/human-interface-guidelines/panels),
  [Pop-up buttons](https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons)).
- **KentOS kararı:** aynı işi gören denetim her görünümde aynı yerde ve neyi seçtiğini söyleyerek durur; çizimin
  üstündeki kart, kullanıcının çalıştığı noktayı örtmez.

## Karar

- **G30-31 (`split_view.rs`):** her görünümün başlığı aynı satırlardır: gösterilen ve ölçek (etkin olmayanda ×), tema,
  zaman (sürgü açıkken), bağ; revizyonda ayrıca farklar. Etkin görünüm hep açık çizimi gösterir: “Açık çizim” düz
  yazıdır. Tema “Tema: Çizimdeki gibi” ya da “Tema: <durum>”; projede katman durumu yokken liste değil, düz yazıdır.
  Gösterilen, tema ve bağ ipucuyla ne seçtiklerini söyler. Bağ bütün görünümlerde gösterilir (tek ayardır).
- **G30-32 (`navigation_cards.rs`, çekirdek `tools::navigation`):** iki kart adlarının satırından sürüklenir; yerleri
  yerleşimde kalır (`overviewX/Y`, `magnifierX/Y`: kuralın koyduğu yerden uzaklık, −8000…8000 px; kart alanın içinde
  bütün kalır, `moved`). Taşınan Büyüteç'in öbür yanı aynası (`mirrored`, `cards_moved`). Büyüteç imleç resmine
  yaklaşınca ya da resmine gelince öbür yana geçer (`next_side_by_picture`, kartın resmine `on_enter`); adının satırına
  gelen imleçten kaçmaz, orada sürüklenir. Genel bakış, imleç çizimin üstünde ona yaklaşınca (16 px) %30'a solar,
  altındaki çizim görünür; imleç kartın üstüne gelince yeniden tam görünür.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Bölünmüş görünümün başlıkları | var | var | var | var |
| Kartların taşınması, kalması, yoldan çekilmesi | var | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Pencerenin düzeni ve bu cihazın yerleşimi; çizim ve proje değişmez. |

## Doğrulama

- `kentos-geometry-core` `navigation::moved_cards_stay_inside_and_mirror`,
  `the_magnifier_stays_under_a_pointer_on_its_title_row`; masaüstü `view_cards_tests` (iki başlığın aynı adları,
  kartın sürüklenmesi ve alanda kalması, Büyüteç'in imleçten kaçması), `layout` (yerleşim fikstürü).
- Resimler `.run/gui-evidence/kullanim-9370/`: 01 bölünmüş görünümün başlıkları, 02 taşınan kartlar, 03 imleç
  yanındayken solan Genel bakış.
