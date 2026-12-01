# ADR 9389: Tarama desenlerinin kategorileri ve kişisel desen kitaplığı

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-35
  P2'nin son parçası).
- **İlgili:**
  - [ADR 9373](9373-hatch-pattern-designer.md): desen tasarlayıcısı.
  - [ADR 9387](9387-hatch-pattern-from-a-drawn-tile.md): seçimden desen.
  - [ADR 9388](9388-svg-and-raster-tile-hatch-patterns.md): karolu desenler.
  - [ADR 9312](9312-install-layout.md): kurulum ve kullanıcı dizinleri (CLAUDE.md §26).
  - [ADR 9404](9404-kcad-schema-frozen.md): yeni kalıcı alan adlı uzantıyla gelir.

## Bağlam

İnceleme desenlerin projeye ya da kişisel kitaplığa kaydedilmesini ve kullanıcı tanımlı kategorilere ayrılmasını
istiyordu. Projenin desenleri projede kalıyordu, başka bir projede ancak PAT olarak dışa aktarıp yükleyerek
kullanılabiliyordu. Desen menüsünde projenin bütün desenleri tek bir “Proje” başlığı altındaydı.

## Araştırma

- **Ortak CAD ve CBS alışkanlığı:** kullanıcının kendi desenleri ve sembolleri, projeden ayrı, kullanıcının
  kitaplığında durur. Her projede oradan alınır. Kitaplık kullanıcının seçtiği kategorilerle düzenlenir.
- **KentOS'ta var olanlar:**
  - Blok kartının kategorisi `/` ile ayrılan bir yoldur (`Mimari/Kapılar`, ADR 0317 §4). Desenin kategorisi de aynı
    biçimde oldu.
  - Kullanıcının dosyaları `<kullanıcı>` klasöründe durur (CLAUDE.md §26). Yeni dizin önce tabloya ve
    `kentos_launch::install`'a eklenir.

## Karar

1. **Kategori:** projenin deseninin (`HatchPatternDef`) `category`'si, `/` ile ayrılan bir yoldur
   (`Arazi/Sulak alan`).
   - Parçaları boş olmaz, başında ve sonunda boşluk olmaz; tümü en çok 100 harftir (`pattern_category_problem`).
   - Tasarlayıcıdaki **Kategori** alanı parçaları kırparak yazar.
   - Desen menüsünde kategorisiz desenler **Proje** altında, öbürleri **Proje › Arazi › Sulak alan** gibi kendi
     başlıklarında görünür; kategoriler ilk görüldükleri sırayla dizilir.
   - Pencerenin listeleri kategoriyi desenin bilgisinde gösterir.
2. **Kişisel kitaplık:** `<kullanıcı>/desenler/kisisel.kdesen` (`kentos_launch::install::user_patterns`).
   - Dosya bir `kentos.hatch-patterns` dosyasıdır: `{ format, version: 1, patterns }`; desenler projede nasıl
     yazılıyorsa öyle yazılır (karo ve kategori dahil).
   - Program yolu açılışta verir. Sınamalar geçici bir yol verir; yol yoksa kitaplık “kullanıcı klasörü bulunamadı”
     der.
   - Tarama desenleri'nin alt bölümü **KentOS kitaplığı | Kişisel kitaplık** olarak ikiye ayrıldı. Kişisel kitaplık
     şunları sunar:
     - **Kişisel kitaplığa kaydet:** projenin seçili deseni dosyaya yazılır; aynı adlı olanın yerine geçer.
     - **Projeye kopyala:** `cad.hatchpatterns.edit add` ile.
     - **Kişisel kitaplıktan sil.**
   - Okunamayan dosya söylenir ve üzerine yazılmaz.
3. **`.kcad`:** kategori adlı zorunlu uzantıyla yazılır, `kentos.hatch-pattern-categories`, yalnız ayarlarda;
   şema 257 değişmez. Uzantısız dosyada `category` bilinmeyen alandır; boş parçalı kategori `bad_value` ile reddedilir.
   Bağımsız Python okuyucusu ve başvuru yazarı alanı okur ve yazar.
4. **CLAUDE.md §26:** kullanıcı dizinlerine `desenler/` eklendi.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Desenin kategorisi, Desen menüsünde gruplar | var: Tarama ortak araçtır | var | var | var: CBS projesinin açıklama çiziminde tarama vardır |
| Kişisel desen kitaplığı | var: Tarama desenleri ortak penceredir | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti: kategori | var | `cad.hatchpatterns.edit add` `pattern.category` ile |
| Python, MCP, yapay zekâ ajanı, eklenti: kişisel kitaplık | yok | Kişisel kitaplık kullanıcının dosyasıdır, projenin verisi değildir. Kanallar deseni projeye `cad.hatchpatterns.edit` ile yazar. Dosyayı okumak ya da yazmak istedikleri yerde kendileri okur; biçimi bu ADR'dedir. |

## Sınırlar

- Desen menüsü kişisel kitaplığı doğrudan sunmaz. Desen önce projeye kopyalanır, sonra Proje altında görünür; çünkü
  tarama yalnız projenin ve KentOS'un desenini adıyla bulur.
- Kategori projenin desenlerinindir. KentOS kitaplığının desenleri kendi gruplarındadır (ANSI, ISO, TS 5319,
  Mekânsal plan).

## Doğrulama

- `cad.hatchpatterns.edit` ortak durumları, 59: kategorili desen eklenir; boş parça ve boşluklu parça reddedilir (betik
  kuralı ADR'den yazar).
- `.kcad`: `hatch-pattern-categories.kcad` Rust ve Python okuyucusunda aynı içeriği verir; başvuru yazarıyla bayt bayt
  aynıdır. Uzantısız dosya `unknown_field`, boş parçalı kategori `bad_value` ile reddedilir. Geçerli örnek sayısı 302.
- `kentos-desktop`:
  - `hatch_patterns_personal::tests`: dosya geri okunur; biçimi, sürümü ve kategorisi bozuk dosya reddedilir; dosya
    yokken liste boştur.
  - `hatch_pattern_personal_tests`:
    - “Arazi / Sulak alan” kategorisi kırpılıp yazılır;
    - Desen menüsünde Proje, kategorisizden sonra Proje › Arazi › Sulak alan gelir;
    - Kişisel kitaplığa kaydet dosyaya yazar, başka bir proje aynı deseni kategorisiyle kopyalar;
    - Sil dosyadan çıkarır;
    - bozuk dosya söylenir ve üzerine yazılmaz;
    - kullanıcı klasörü yoksa söylenir.
  - Resim `.run/gui-evidence/kullanim-9389/`.
