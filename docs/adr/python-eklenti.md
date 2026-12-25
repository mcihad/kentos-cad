# Python ve eklenti

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Python

- SDK'nın tipleri komut kataloğundan üretilir (`scripts/python/sdk.py`); her komut kendi adıyla çağrılır. (0131)
- Gönderilmeyen alan `UNSET`, telde null olan `None`'dır; tanınmayan enum adı düz metin kalır. (0131)
- Konsol ayrı süreçtir ve JSON satırlarıyla konuşur; istekler açık çizimde yanıtlanır. (0132)
- Her çalıştırma tek geri alma adımıdır. Geri alma, yineleme ve kaydetme konsoldan yapılmaz (`not_in_console`). (0132)
- Kod çalışırken çizim başka düzenleme almaz. (0132)
- Tamamlama ve imza konsolun kendi Python'undan gelir; yazılan hiçbir şey bunun için çalıştırılmaz. (0135, 0150)
- Python sekmesinin iki yüzü vardır: Konsol ve Betik. Betik aynı adlarla çalışır; taslağı saklanır. (0136)
- Konsol yorumlayıcının kaynağını ve durumunu gerçekte olduğu gibi söyler; KentOS paketi yoksa ortamı yapılandırmayı
  sunar. (1083, 9336)
- Komut kısayolu Python metin alanına harf yazmaz; AltGr ve Option metni normal yazıdır. (0862)
- Python çıktısı açık çizimin çalıştırdığı her ürün komutunu ve elle yapılan seçimi betik satırı olarak yazar. (0622
  §7)
- Üreteçler sabit Python 3.12.13 ortamında koşar (`scripts/fixtures/py`, `uv sync --locked`). (9303)

## Eklenti

- Eklenti paketinin, panelinin ve bileşenlerinin sözleşmesi ayrı dosyadadır: [Eklenti
  paketleri](8057-phase-3-extension-packages.md). (8057)
- Güvencedeki yüzey, bir eklentinin dokunduğu her şeydir. Eskiyen ad bir süre çalışır ve yerine geçeni söyler. (8061
  §1)
- `kentos kek upgrade <klasör>` eskiyen adları yenisiyle değiştirir ve değiştirdiği her satırı söyler. (8061 §7)
- Üst sürüm sınırı yazılmamışsa üst sınır yoktur; uyumsuz eklenti listede nedeniyle pasif kalır. (8061 §1, 8061 §7)
