# ADR 9385: Ölçekli blok yerleştirme

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-39
  P2'nin ADR 9375 ve 9380'den kalan parçası).
- **İlgili:** [ADR 9375](9375-block-insert-paper-size-and-clearance-in-architecture.md) (Boyut: gerçek boy / kâğıtta),
  [ADR 9380](9380-block-insert-scale-by-two-points.md) (iki noktayla ölçek), [ADR 9404](9404-kcad-schema-frozen.md)
  (yeni kalıcı alan adlı uzantıyla gelir).

## Bağlam

G30-39 kâğıtta ölçülü bir bloğun çizim ölçeği değişince kâğıttaki boyunu korumasını istiyordu. Kabul ölçütü şudur: 1:1000
Harita projesinde kâğıtta 4 mm'lik direk 4 m konar, ölçek 1:500'e çevrilince ölçekli seçenekte 2 m'ye iner.

ADR 9375 bloğu kâğıttaki boyuyla koyar, ama koyduğu an çizim ölçeğiyle çarpar ve sonra ölçeğe bağlı kalmaz. Yazı, ölçü,
kılavuz ve taramanın açıklama ölçekleri (`Annotative`) vardı; bloğun yerleştirmesinde yoktu.

## Araştırma

- **Ortak CAD alışkanlığı:** açıklama ölçeğine bağlı (annotative) blok, kâğıttaki boyuyla tanımlanır. Çizimin ölçeği
  değişince model uzayındaki boyu ölçeğin oranında değişir, kâğıttaki boyu aynı kalır. Bir yerleştirme birden çok
  ölçekte görünebilir; her ölçekte yeri ve dönüşü ayrı olabilir.
- **KentOS'taki model:** yazı, ölçü, kılavuz ve taramanın `Annotative`'i şunları taşır:
  - nesnenin yazıldığı ölçek (`at`);
  - başka ölçeklerdeki temsilleri (`scales`).
  Çizim ölçeği `cad.settings.set` ile değişince `follow_annotation_scale` nesneyi yeni ölçeğe taşır (`rebase_annotative`).
  Blok yerleştirmesine aynı alanı vermek ikinci bir mekanizma kurmadan aynı davranışı getirir.

## Karar

1. **Veri:** `InsertEntity`'ye `annotative: Option<Box<Annotative>>` eklendi.
   - Ölçekli yerleştirmenin bir ölçekteki temsili, çarpanlarının ölçeklerin oranıyla çarpımıdır (x ve y birlikte).
     Noktası ve dönüşü, yazıdaki gibi, o ölçekte ayrı verilebilir.
   - `why_not_annotative` blok yerleştirmesini kabul eder. Böylece Açıklama ölçekleri komutları (`cad.annotations.scales`)
     ve `cad.entities.edit`'in `Insert` geometrisi alanı taşır.
2. **Komut:** `cad.blocks.insert`'e `annotative` (true) eklendi. Yerleştirme planın çizim ölçeğinde (`at`) yazılır.
   Yazılan çarpanlar o ölçektedir. Ölçek değişince çarpanlar oranla değişir; eski ölçek `scales`'te kalır.
3. **Blok ekle:** Boyut kâğıtta açıkken istemde **Ölçekli (L)** seçeneği görünür, açık ya da kapalı. Açıkken blok
   ölçekli konur. Gerçek boyda seçenek görünmez: gerçek boyutlu bir bloğun çizim ölçeğine bağlanması anlamsızdır.
4. **`.kcad`:** alan adlı zorunlu uzantıyla yazılır: `kentos.annotative-inserts`, şema 257 değişmeden.
   - Uzantı yalnız ölçekli bir yerleştirme varsa yazılır.
   - Bu uzantıyı tanımayan okuyucu dosyayı reddeder; ölçeği sessizce düşürmez.
   - Sütunlu blok yerleştirme kümesinde alan OPT[6]'dır.
   - Bağımsız Python okuyucusu (`tools/kcad/kcad.py`) ve başvuru yazarı (`scripts/fixtures/kcad_v2_reference.py`)
     alanı okur ve yazar. Örnek dosya `fixtures/kcad/v2/annotative-inserts.kcad`, bozuk örneği
     `broken/annotative-inserts-without-extension.kcad`'dir.
5. **DXF:** öbür ölçekli nesneler gibi yerleştirme o anki ölçekteki temsiliyle yazılır. Ölçeklerin listesi DXF'e
   geçmez.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Ölçekli blok yerleştirme | var: Blok ekle ortak araçtır, paftadaki işaretler ve sembol bloklar | var: kabulün direk işareti | var | var: CBS projesinin açıklama çiziminde Blok ekle vardır |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python | var | `cad.blocks.insert(annotative=True)`; üretilen SDK alanı taşır |
| MCP, yapay zekâ ajanı | var | katalogdaki `cad.blocks.insert` aynı girdiyi alır |
| Eklenti | var | `run`/`call` ile aynı komut; açıklama ölçekleri `cad.annotations.scales` ile |

## Sınırlar

- Blok tanımının kendisi ölçekli işaretlenmez. Ölçekli olan yerleştirmedir; aynı blok bir yerde gerçek boyda, bir yerde
  ölçekli konabilir.
- Bloğun içindeki yazılar bloğun çarpanıyla ölçeklenir. Ayrıca ölçeklenmezler.

## Doğrulama

- `kentos-interaction` `block_library::olcekli_block_keeps_its_paper_size_when_the_drawing_scale_changes`: 1:50'de
  Ölçekli konan blok çarpanı 50, `at` 50. Ölçek 1:25'e çevrilince çarpan 25, `at` 25, `scales` [50].
- Ortak durumlar:
  - `cad.blocks.insert`: Ölçekli iki durum (açıkken `at` projenin çizim ölçeği, kapalıyken ölçeksiz).
  - `cad.annotations.scales`: blok yerleştirmesi artık ölçekli yapılabilir; çizginin reddi yeni iletiyle.
  - `fixtures/annotative/v1/cases.json`: 1:100'de çarpanı 4 olan bir yerleştirme 1:200'de 8, 1:50'de 2 ve o ölçeğin kendi
    noktasıyla çizilir; 1:50'ye ve 1:200'e taşınması.
  Hepsi betikle, KentOS kodu olmadan yazıldı.
- `kentos-kcad`: uzantının örneği bayt bayt başvuru yazarıyla aynı; uzantısız dosya reddedilir; örnek dosya sayısı 300.
