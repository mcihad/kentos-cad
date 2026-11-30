# ADR 9367: Çizgi kalınlığının boyu — Kâğıt kalınlığı, Gerçek boy, Ekranda sabit

- **Durum:** kabul edildi (2026-11-30). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-26
  P1).
- **İlgili:** [ADR 0793](0793-model-pen-widths-and-copied-links.md) §1 (model ekranı kâğıt genişliğini tutar),
  [ADR 0205](0205-annotation-heights-and-scale.md) §5 (Yazıların boyu), [ADR 9368](9368-ribbon-more-button-view-settings-and-same-choices.md)
  (Görünüş grubunun menüsü ve ayarları).

## Bağlam

ADR 0793'ten beri model ekranı bir kalemin kâğıt genişliğini çizim ölçeğindeki piksel karşılığına sabitler
(`weight_cap`, gölgelendiricide `weightK()`): çizim ölçeğinden daha yakında kalem büyümez, daha uzakta orantılı incelir.
Masaüstü bunu `hold_weights: true` ile her zaman açıyordu. İnceleme iki sonucu gördü:

- Tümünü göster ölçeğinde (1:1.595) 0,35 ve 0,70 mm çizgiler 1 piksele çöküyor, ayırt edilemiyordu.
- 1:356'dan 1:38'e yaklaşırken 0,70 mm çizgi hiç kalınlaşmıyordu; kullanıcı “kalınlığı ayarlasam da hep aynı” diye
  okuyordu.

Yazıların boyu ve Sembol boyutu için seçenek vardı, çizgi kalınlığı için yalnız aç/kapa vardı.

## Araştırma

- **Kalınlık ayarları penceresi (inceleme dosyasında verilen üretici belgesi):** model sekmesinde kalınlık, kâğıttaki
  genişliğinden bağımsız olarak ekranda piksel karşılığıyla gösterilir; bir ekran ölçeği çarpanı ince ve kalın
  kalemleri ayırt etmek için kullanılır
  ([Lineweight Settings](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-LT/files/GUID-1BB43E62-DF93-494E-ACF2-55824ACD5130.htm)).
- **KentOS kararı:** üç anlam ayrı seçenektir. Hiçbiri saklanan kalınlığı değiştirmez; pafta ve çıktı her zaman kâğıt
  genişliğini kullanır (`hold_weights` kapalı). Uzaktan bakışta kademeler korunur: ince, orta ve kalın kalem 1, 1,5 ve
  2,5 pikselden aşağı inmez (incelemenin önerdiği değerler).

## Karar

- **Ayar:** `graphics.lineWeightSize` (Çizgi kalınlığının boyu): `paper` Kâğıt kalınlığı (öntanımlı, bugünkü),
  `true` Gerçek boy, `screen` Ekranda sabit. Çizgi kalınlığı aç/kapa ayrı kalır; açıklaması yeni ayara gönderir.
  Yeni ayarın açıklaması iki sınırı yazar (yakında büyümez, uzakta kademelerin altına inmez).
- **Kâğıt kalınlığı:** `weight_cap` eskisi gibi pozitif; gölgelendiricide `weightFloor()` tutulan genişliğin çizim
  ölçeğindeki piksel karşılığından kademeyi seçer (< 1,2 px → 1; < 2,2 px → 1,5; üstü 2,5; hiçbiri kendi
  genişliğinden kalın değil) ve kalemi ondan ince çizmez.
- **Gerçek boy:** `hold_weights` kapalı; kalem `w × ölçek / 1000` dünya birimidir, yakınlaştıkça büyür (1:1000'den
  1:100'e on kat), en az 1 piksel.
- **Ekranda sabit:** `DecodeOptions::fixed_weights`; tutulan genişlik işaretini çevirerek (`weight_cap < 0`) gider,
  gölgelendirici `-weight_cap × dpr` ile her yakınlıkta kâğıttaki genişliği çizer. CPU çizicisi (`cpu.rs`) aynı
  kuralları yansıtır.
- **Şerit:** Görünüş grubunda **Çizgi kalınlığı ▾** menüsü: Çizgi kalınlığını göster ve “Boyu” başlığı altında üç
  seçenek (`view.lineWeightSize.paper/true/screen`, tek seçim). Ayarlar penceresinde Çizim motoru → Semboller ve
  çizgiler satırı.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Çizgi kalınlığının boyu (ayar, şerit menüsü) | var | var | var | var (çizim ve açıklama katmanları kalınlıkla çizilir) |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu cihazın görünüm ayarıdır; çizimi ve projeyi değiştirmez (`view.*` komutları işlem düzeyinin kuralıyla). |

## Doğrulama

- `kentos-native-style`: `weight_caps::ekranda_sabit_turns_the_held_width_s_sign`, `cpu::a_held_width_by_its_mode`.
- `view_tab_tests::the_line_weight_size_is_chosen_from_the_ribbon_and_kept` (şeritten seçilir, ayarda kalır).
- Resimler `.run/gui-evidence/kullanim-9367/`: 01 uzakta Kâğıt kalınlığı (0,35 ve 0,70 mm ayrı), 02 yakında Gerçek boy,
  05 uzakta Gerçek boy (ikisi de 1 piksel), 03 Görünüm sekmesi, 04 Görünüş ayarları.
