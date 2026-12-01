# ADR 9387: Seçimden desen oluştur, çizilen karodan tarama deseni

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-35
  P2'nin ADR 9373'ten kalan ilk parçası).
- **İlgili:** [ADR 9373](9373-hatch-pattern-designer.md) (desen tasarlayıcısı), [ADR 0331](0331-hatch-patterns-origin-and-annotative.md)
  §1 (projenin desenleri, PAT), [ADR 9403](9403-numeric-base.md) (sayısal temel).

## Bağlam

ADR 9373 desenin ailelerini satır satır yazmayı getirdi. İnceleme ayrıca bir yol istiyordu: kullanıcı karoyu çizimde
çizsin (bir kutu ve içinde çizgiler), desen ondan çıksın. PAT ailesinin açısını, ötelemesini ve kesiklerini kullanıcı
hesaplamasın.

## Araştırma

- **PAT ailesi:** her aile bir açıdır, bir başlangıç noktasıdır, bir sonraki çizgiye `[boyuna, enine]` ötelemedir ve
  kesiklerdir (artı çizgi, eksi boşluk, 0 nokta). Desen bu ailelerin üst üste çizilmesidir (ADR 0331).
- **Ortak CAD alışkanlığı:** karo kutusu içinde çizilen çizgilerden PAT ailesi üreten araçlar karoyu bir kafes gibi
  tekrarlar. Bir çizginin kopyaları ancak çizgi kafesin bir vektörü yönündeyse aynı doğru üstünde sürer. Öbür
  yönlerdeki çizgi PAT ile tam yazılamaz.
- **Kafes hesabı:** kutu w × h olsun. Kafes (i·w, j·h)'dir.
  - Yönü D = (p·w, q·h) olan bir parça (p, q aralarında asal) |D| uzunlukta bir dönemle kendi doğrusunda sürer.
  - Euclid'in genişletilmiş biçimiyle p·s − q·r = 1 olan v = (r·w, s·h) bulunur. D ve v kafesin tabanıdır, dolayısıyla
    ailenin bir sonraki doğrusu v kadar ötededir.
  - v'nin D boyunca payı boyuna ötelemedir. Enine öteleme w·h/|D|'dir: kutunun alanı bölü dönem.
  - Parça dönemin ilk ℓ'sini çizer, kalanını boş bırakır. Böylece kutunun her kopyası bir kez çizilir: birim alana
    1/(|D| · w·h/|D|) = 1/(w·h) parça düşer.
  - Nokta 0°'lik bir ailedir: öteleme (0, h), kesikler (0, −w).

## Karar

1. **Hesap** (`kentos-geometry-core` `geom::tile_pattern::tile_families`):
   - Parça doğuya, dikse kuzeye çevrilir.
   - p ve q en çok 64 adım aranır. Yön 1e−7 radyan içinde kafes vektörüne denk gelmelidir; bu, kutunun kafes
     noktalarından geçen bir çizginin kayan nokta gürültüsüdür.
   - Uyan yön yoksa parça söylenir, döndürülmez.
   - Aynı aile bir kez yazılır.
   - Uzunluk ve açı `kentos-num`'dan gelir (`hypot`, `atan2`).
2. **Komut:** `cad.hatchpatterns.edit`'e `fromObjects` işlemi eklendi.
   - **Girdi:**
     - `name`: yeni desenin adı.
     - `uids`: karoya çizilen nesneler; doğru çizgi, yaysız çoklu çizgi ve alan, nokta.
     - `tile`: isteğe bağlı kutu, `{min, max}`.
     - `unit`: `drawing` (öntanımlı) ya da kâğıtta `mm`, `inch`. Kâğıt birimlerinde karo çizim ölçeğiyle okunur:
       1:200'de 1 m 5 mm olur.
     - `replace`.
   - **Kutu:** `tile`, yoksa seçimdeki eksenlere paralel kapalı dikdörtgen (en büyüğü desene girmez, öbürleri girer),
     yoksa nesnelerin kutusu.
   - **Kesme:** kutunun dışı kesilir ve `tile_outside` uyarısıyla söylenir.
   - **Ret kodları** (yeni): `invalid_tile`, `tile_not_linework` (yay, daire, yazı, blok), `tile_empty`,
     `tile_not_repeating`. Kimliğe bağlı olanlar ortaktır: `no_entities`, `invalid_uid`, `entity_not_found`.
   - Tablo proje ayarıdır, geri alma adımı değildir. Bu ADR 0331'in kuralıdır.
3. **Pencere:** Tarama desenleri'ne **Seçimden desen oluştur…** düğmesi eklendi. Yanında seçili nesne sayısı ve
   kutunun nereden alınacağı yazar; seçim yokken düğme kapalıdır ve karonun nasıl çizileceği yazar.
   - Komut çizimin okuma kopyasında koşar. Çıkan desen (KARO1, KARO2 …) tasarlayıcıda yeni desen olarak açılır.
   - Çizime yalnız Kaydet yazar; Vazgeç hiçbir şey bırakmaz.
   - Ret ve uyarı pencerede söylenir.
4. **Önizleme:** tasarlayıcı deseni en geniş ailesi 28 piksel aralıklı çizer, karonun birkaç tekrarı görünür. Listeler
   7 pikselde kalır.
5. **Ortak durumlar** (`scripts/fixtures/hatch_pattern_file_cases.py`): 46 durum, 16'sı yeni. Betik kuralı ADR'den,
   KentOS kodu olmadan yazar:
   - uzunluklar 60 basamaktan bir kez yuvarlanır;
   - Euclid'in yinelemesi ve işlemlerin sırası kuraldaki gibidir;
   - açılar derecesi tam olanlardır (0, 90, kare kutuda ±45).
   Dokunulan betikte ve pencerede başka uygulamanın adı geçen yerler temizlendi.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Seçimden desen oluştur | var: Tarama desenleri ortak penceredir | var | var | var: CBS projesinin açıklama çiziminde tarama ve desenler vardır |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.hatchpatterns.edit` `{operation: fromObjects, name, uids, tile?, unit?}`; üretilen SDK işlemi taşır |

## Sınırlar

- Yay ve daire desene alınmaz. PAT yalnız doğru ailesi yazar, kullanıcı onları kısa doğrulara böler.
- Kutunun yönünde tekrarlanmayan çizgi (kafes vektörü 64 adımdan uzun) reddedilir, yaklaştırılmaz.
- Kutunun sağ ve üst kenarındaki çizgi, sol ve alt kenardakinin kopyasıyla üst üste düşebilir. Bu, çizildiği gibidir.

## Doğrulama

- `kentos-geometry-core` `tile_pattern`: yatay tam çizgi, dikey kesik çizgi, köşegenin kafes vektörü, kopyaların aileye
  düşmesi (üç kopya, boyuna ve enine tam katlar), nokta, tekrarlanmayan yön, boş ve düz kutu, aynı ailenin tek
  yazılması.
- `cad.hatchpatterns.edit` ortak durumları, 46, Rust ve Python:
  - tuğla: dikdörtgen kutu, yatay ve dikey çizgiler, nokta;
  - verilen kutuda iki köşegen ve kesilip söylenen taşan çizgi;
  - nesnelerin kutusu; kâğıtta mm; replace; doğrula;
  - dokuz ret.
- `kentos-desktop` `hatch_pattern_tile_tests`:
  - seçilen tuğla karosu düzenleyicide KARO1 olarak üç aileyle açılır, Kaydet'ten önce yazılmaz;
  - adı verilip kaydedilince Desen menüsünde görünür;
  - PAT metni geri okununca aileler aynıdır;
  - seçim yokken ve tekrarlanmayan çizgide ileti çıkar.
  - Resimler `.run/gui-evidence/kullanim-9387/`.
