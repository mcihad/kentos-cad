# ADR 9364: Harita'da Nokta, Nokta katmanına; Mac'te ⌫ seçimi siler; Yay ve Elips'in yöntemi görünür

- **Durum:** kabul edildi (2026-11-30). Kaynak: kullanım incelemesi, 30 Kasım 2026, dördüncü tur (Harita CAD çizim
  araçları; `gis-eksik-30-11-2026.md`, G30-15 P2, G30-16 P2, G30-17 P2).
- **İlgili:** [ADR 9315](9315-harita-point-layer-balastro.md) (Harita'nın Nokta katmanı), [ADR 0117](0117-desktop-ribbon-bar-and-menus.md)
  (bölünmüş düğmede son seçilen üstte), [ADR 0152](0152-survey-points.md) (Nokta aracı), ADR 0017 (tek tuşlar).

## Bağlam

- **G30-15:** yeni Harita projesinde Nokta aracı etkin Çizim katmanına yazıyordu; balastro sembollü Nokta katmanı boş
  kalıyordu.
- **G30-16:** Sil'in tek kısayolu `Delete`; Mac dizüstü klavyelerinde bu tuş yok, ⌫ hiçbir şey yapmıyordu.
- **G30-17:** Yay ▾ ile seçilen yöntem bölünmüş düğmenin üstünde kalıyor (ADR 0117), büyük düğme onu çalıştırıyordu;
  düğmenin adı “Yay” kalıyor, istem yöntemi söylemiyor, listede etkin öğe işaretli değildi. Elips'te de aynı.

## Araştırma

- **macOS klavyesi:** Mac dizüstü klavyelerinde ileri silme tuşu yoktur; ⌫ (Delete adlı geri silme) seçili öğeyi
  silmek için kullanılır (Finder, Keynote gibi sistem uygulamalarında Command+⌫ ya da ⌫). Kaynak: macOS klavye
  kısayolları sayfası ([Mac keyboard shortcuts](https://support.apple.com/en-us/102650)).
- **Bölünmüş düğmeler:** son kullanılan yöntemi üstte tutan şerit düğmelerinde düğmenin simgesi ve adı o yöntemi
  gösterir; aksi hâlde kullanıcı basmadan hangi yöntemin çalışacağını bilemez (incelemenin gözlemi).
- **KentOS kararı:** son seçilen üstte kalır (ADR 0117), ama düğmenin yüzü, ilk istem ve liste yöntemi açıkça söyler.
  Araç hedef katmanını standart katmandan alır (Yazı'nın `yazi`, Kot noktası'nın `kot` katmanı gibi), satırda söyler.

## Karar

### 1. Nokta katmanı (G30-15)

- Çizimde standart Nokta katmanı (`nokta`, Harita'nın; ADR 9315) varsa Nokta aracı noktayı ve adının yazısını oraya
  yazar; satırda **Katman (T): Nokta**. **T** etkin katmana geçer, seçim oturum boyunca kalır (`Memory::point_active`).
  O katman yoksa (Mimari, Yol, CBS) nokta önceki gibi etkin katmana gider, seçenek görünmez.

### 2. ⌫ (G30-16)

- macOS'ta ⌫, çizim alanı klavyedeyken, seçim varsa ve komut sürmüyorsa Sil'i çalıştırır (tek geri alma adımı). Metin
  alanı klavyedeyken ⌫ karakter siler; kullanıcı ⌫'ya başka bir komut verdiyse o önce gelir. Kısayollar penceresinin
  Çizerken listesinde: “Seçimi sil (Mac klavyesi …) · ⌫”.

### 3. Yöntem görünür (G30-17)

- Bir aracın yöntemleri olan bölünmüş düğmede üstteki bir yöntemse yüz “Yay · B-M-A” (üç ve daha çok adımlı yöntem
  baş harfleriyle), “Elips · Eliptik yay” der; listede üstteki öğe işaretlidir (tek seçimli).
- Yay'ın ilk istemi yöntemi adıyla söyler: “Başlangıç, merkez, açı: başlangıç noktasını belirtin”. Düz Yay (yöntemsiz)
  bugünkü gibi üç noktadır.

### 4. Modüller ve kanallar

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Nokta'nın standart katmanı | yok: Mimari'de Nokta katmanı yok (etkin katman) | var | yok: katmanı yok (etkin katman) | yok: aynı |
| ⌫ ile silme | var | var | var | var |
| Yöntemin yüzde ve istemde görünmesi | var | var | var | var (çizim araçları olan yerde) |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var (değişmedi) | `cad.point.create` `layerId` alır; kanal hedefi kendisi verir. Kısayol ve şerit pencerenindir. |
| Eklenti | var (değişmedi) | Aynı komut. |

## Doğrulama

- `map_drawing_tools_tests`: Nokta katmanına yazma ve T; katmansız çizimde etkin katman; ⌫ yalnız seçimle ve komut
  yokken, tek adımda geri gelir; yöntem adı istemde, `method_short`.
- Resimler `.run/gui-evidence/kullanim-9364/` (`01-nokta-katmani`, `02-yay-yontemi`).

## Açık

- Gerçek klavyede ⌫ denenmedi (sınama eşlemeyi ve silmeyi doğrular).
