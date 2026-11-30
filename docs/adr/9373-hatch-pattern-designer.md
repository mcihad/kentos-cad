# ADR 9373: Tarama deseni PAT metni yazmadan tasarlanır: Yeni desen…, Düzenle…, Kopyala ve düzenle…

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-35
  P2).
- **İlgili:** [ADR 0331](0331-hatch-patterns-origin-and-annotative.md) §1 (projenin desenleri, `cad.hatchpatterns.edit`),
  [ADR 9372](9372-hatch-pattern-groups-user-defined-lines-and-the-patterns-window.md) (pencerenin kitaplığı).

## Bağlam

Tarama desenleri penceresinde yalnız PAT'tan yükle…, Dışa aktar… ve Sil vardı; komutun tek desen ekleyen `add` işleminin
arayüzde karşılığı yoktu. Kurumun ya da mevzuatın istediği bir deseni elde etmek için PAT sözdizimi metin
düzenleyicide yazılıyordu.

## Araştırma

- **PAT dosyasının yapısı (inceleme dosyasının verdiği üretici belgeleri):** bir desen çizgi ailelerinden oluşur; her
  aile açı, başlangıç (x, y), öteleme (x, y: aile içinde çizgiden çizgiye kayma ve çizgiler arası) ve kesiklerden
  (çizgi pozitif, boşluk negatif, nokta 0) oluşur. KentOS'un desen tanımı (`HatchPatternDef`) bunu birebir taşır;
  tasarlayıcı aynı sayıları satır satır sorar, dışa aktarılan PAT başka programlarda açılır.

## Karar

- **Tarama desenleri penceresi:** projenin desenlerinin altında **Yeni desen…** ve **Düzenle…** (seçili proje deseni);
  kitaplığın desenlerinin altında **Kopyala ve düzenle…** (kitaplık deseni yeni bir proje deseninin başlangıcı olur).
- **Tasarlayıcı (`hatch_pattern_editor`):** ad, açıklama, birim (mm kâğıtta, inç kâğıtta, çizim birimi) ve ailelerin
  tablosu (Açı, Başlangıç x/y, Öteleme x, Çizgiler arası y, Kesikler; Aile ekle, Kaldır); her yazışta önizleme (çekirdeğin
  `pattern_pieces`'i, 420 × 96 px) ya da neyin düzeltileceği (`hatch_patterns_problem` ve sayı okuma). Kaydet yalnız desen
  geçerliyken açıktır.
- **Kaydet:** `cad.hatchpatterns.edit add`: yeni desen eklenir, düzenlenen değiştirilir (`replace`); adı değişen desen
  yeni adıyla eklenir, eskisi `remove` ile kalkar (taramalar desenin tanımını taşır, hiçbiri değişmez). Desen Tarama'nın
  Desen menüsünde Proje'nin altında görünür, proje kaydedilince dosyada kalır, Dışa aktar… ile PAT olur.
- **Bu dilimde yapılmayan (G30-35'in kalanı):** Seçimden desen oluştur (çizimdeki karo kutusundaki çizgilerden aile
  çıkarma), sembol/SVG karo ve raster karo türleri (desen tanımının yeni türleri; DXF'e çizgiye çevrilmesi ya da blok
  olarak gitmesi), kişisel kitaplık ve kategoriler.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Deseni tasarlama, düzenleme, kopyalayıp düzenleme | var | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var | `cad.hatchpatterns.edit` (`add`, `remove`) aynı tanımı yazar. |
| Eklenti | var | Aynı komut, eklentinin yetkisiyle. |

## Doğrulama

- Masaüstü `hatch_pattern_editor::tests` (satırların okunması, hataların sözü), `hatch_patterns_list_tests::
  a_pattern_is_designed_saved_and_changed_without_pat_text` (yeni desen, düzenleme ve yeniden adlandırma, kitaplıktan
  kopyalayıp düzenleme, Desen'de Proje).
- Resim `.run/gui-evidence/kullanim-9372/03-desen-tasarlayici-*.png`.
