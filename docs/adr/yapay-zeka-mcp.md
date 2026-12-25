# Yapay zekâ ajanı ve MCP

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

- `kentos-mcp` stdio üzerinden konuşur; hem yeni protokolü hem `initialize` ile açılan eski istemciyi tanır. (0133)
- Çizimler tutamaçla anılır; araçlar sabit sıradadır, komutlar kendi kimlikleriyle çağrılır. (0133)
- Salt okunur işareti komutun kataloğundaki `effect`'ten gelir; silen, düzenleyen ve kaydeden araç yıkıcı işaretlidir.
  (0133, 0622 §8)
- Kompakt yüzey ve kademeli keşif: ajan bütün komutların şemasını baştan taşımaz, gerektikçe bulur. (8056 §2)
- Yazan komut önce `mode: "plan"` ile çağrılır; cevap ne ekleneceğini, değişeceğini ve silineceğini söyler, hiçbir şey
  yazmaz. (8056 §2)
- Uygulama içi ajan ile MCP aynı araç katmanını (`kentos_headless::agent_tools`) kullanır. (8056 §2)
- Ajan bağlantısını kullanıcı açar ve kapatır; yerel soket yalnız bu kullanıcınındır. (0137)
- Ajan açık çizimde çalışır ve masaüstü meşgulken bekler. Geri alma, yineleme ve kaydetme kullanıcınındır. (0137)
- Yapay zekâ bileşenleri sağlayıcıdan bağımsızdır: bileşen kütüphanesi modeli çağırmaz, aracı çalıştırmaz. (0154)
- İptal edilen ya da biten isteğin geç gelen parçaları reddedilir. (0154)
