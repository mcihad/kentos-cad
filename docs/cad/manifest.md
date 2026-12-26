# CAD işlem manifesti

Üretilir: `python3 scripts/cad/manifest.py` (ADR 0244). Elle düzenlenmez; düzeyler `catalog/v1/operations.json`'dadır.
Satırlar arayüzün komutları, araçları ve araçların yöntemleridir; tamamı `manifest.json`'da.

## Düzeyler

- **semantic:** Ürün komutu kullanıcının verdiğini alır, sonucu kendisi hesaplar: Python ve MCP aynı işi yeniden hesaplamadan yapar.
- **geometry:** Ürün komutu var ama sonucun geometrisini çağıran hesaplar: arayüz hesaplayıp yazdırır.
- **none:** Belgeyi ya da projeyi değiştirir ama ürün komutu yok: arayüz doğrudan yazar.
- **query:** Yalnız okur ya da ölçer.
- **session:** Görünüm, seçim, çizim yardımcısı ya da aracın adımı: oturumun durumu.
- **host:** Pencere, panel ya da yardım: uygulamanın sunumu.

## Sayılar

| Düzey | ribbon | none | Toplam |
|---|---|---|---|
| semantic | 406 | 51 | 457 |
| geometry | 1 | 0 | 1 |
| none | 4 | 0 | 4 |
| query | 18 | 1 | 19 |
| session | 103 | 58 | 161 |
| host | 11 | 16 | 27 |
| **toplam** | 543 | 126 | 669 |

Kapsam: `ribbon` şeritte, `none` şeritte değil (kısayol, menü, komut satırı).

## Python ve AI'ın arayüz gibi yapamadıkları

669 satırdan 9'i: geometry 1, none 4, query 4.

### Sonucu çağıran hesaplar (geometry) — 1

| Öğe | Ad | Kapsam | Komut | Not |
|---|---|---|---|---|
| `tool.placeTextFile` | Metin dosyası yerleştir | ribbon | cad.entities.create `textFile` |  |

### Ürün komutu yok (none) — 4

| Öğe | Ad | Kapsam | Komut | Not |
|---|---|---|---|---|
| `file.export.pdf` | PDF pafta… | ribbon | — |  |
| `file.print` | Yazdır ve pafta çıktısı… | ribbon | — |  |
| `file.saveSelection` | Seçilenleri dosyaya kaydet… | ribbon | — |  |
| `file.takeFrom` | Başka çizimden al… | ribbon | — |  |

### Okuma, Python'da yok (query) — 4

| Öğe | Ad | Kapsam | Komut | Not |
|---|---|---|---|---|
| `crs.query` | Koordinat oku | ribbon | — |  |
| `data.search` | Veride ara | ribbon | — |  |
| `tool.measure` | Mesafe ölç | ribbon | — | İki nokta arası uzunluk: noktalardan hesap; ölçme API'si nesne ister. |
| `tool.measureAngle` | Açı ölç | ribbon | — |  |

## Henüz çalışmayan öğeler — 3

Kataloğun (`catalog/v1/desktop.json`) bekleyen dediği komutlar ve araçlar.

- `file.export.pdf` PDF pafta… (pending)
- `file.print` Yazdır ve pafta çıktısı… (pending)
- `sheet.grid` Karelaj (pending)
