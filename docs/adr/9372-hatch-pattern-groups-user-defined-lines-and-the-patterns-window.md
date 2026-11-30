# ADR 9372: Desen menüsü gruplu, Kullanıcı tanımlı aralık çizimde, Renk; Tarama desenleri penceresi kitaplığı sayar ve kopyalar

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-36
  P2, G30-37 P3).
- **İlgili:** [ADR 0186](0186-hatch-extras.md) §4 (Desen), [ADR 0331](0331-hatch-patterns-origin-and-annotative.md)
  (projenin desenleri, ölçek tabanı).

## Bağlam

- **G30-36:** Desen menüsü 45 seçeneği kategorisiz sıralıyordu; aralığı çizim biriminde verilen düz ya da çift çizgi
  yoktu (aralık yalnız Ölçek'le, kâğıttaki 3 mm üzerinden), taramanın kendi rengi seçilemiyordu.
- **G30-37:** Tarama desenleri penceresine Tarama aracından ulaşılamıyordu; boş pencere “kitaplığın 28 deseni” diyordu
  (Desen 45 seçenek gösteriyor); kitaplığın desenleri pencerede listelenmiyor, kopyalanamıyordu.

## Araştırma

- **İnceleme dosyasının verdiği üretici belgeleri:** tarama penceresinde “Kullanıcı tanımlı” tür, çizim biriminde aralık
  ve açıyla düz çizgi, “Çift” ile dik ikinci aile verir (DXF'te desen adı `_USER`); desenler ANSI, ISO, diğer gibi
  sekmelerde/gruplarda durur.
- **KentOS kararı:** Kullanıcı tanımlı ayrı bir desen türü değildir: Çizgili ya da Çapraz, **Ölçek tabanı: çizimde**
  ile (ADR 0331 §2) yazılır; Ölçek aracın kendi hesabıdır (aralık × 1000 / 3 mm), kullanıcı ölçek hesaplamaz. Böylece
  komut, dosya ve DXF yolu değişmez.

## Karar

- **Desen menüsü (`hatch_options::pattern_menu`):** gruplar Genel (Çizgili, Çapraz, Dolu, kitaplığın genel desenleri,
  Kullanıcı tanımlı ve Kullanıcı tanımlı çift), ANSI, ISO, TS 5319, Degrade başlıklarıyla; projenin desenleri Proje
  başlığı altında; en sonda **Desenleri yönet…** (`hatchPatterns.manage`). Çekirdeğin seçeneği grubunu taşır
  (`Choice::group`, `group_title`). Menü adla seçer, sırası çekirdeğin sırasından bağımsızdır.
- **Kullanıcı tanımlı (`Spaced`):** “kullanıcı” ya da “kullanıcıçift” yazılınca (ya da menüden) Desen'de Kullanıcı
  tanımlı (çift) görünür; Ölçek yerine **Aralık (R)** metre (0–30 m), **Açı (Ç)** çizgilerin kendi açısı; Ölçek tabanı
  ve Ölçekli sorulmaz, Başlangıç kalır. Komuta Çizgili/Çapraz, `basis: world`, Ölçek = Aralık × 1000 / 3, Açı = Açı − 45°
  gider. 2 m aralıklı 45° çift tarama: `kullanıcıçift`, `R 2`, `Ç 45`.
- **Renk (N):** taramanın kendi rengi (renk adı ya da #RRGGBB; boş: çizimdeki gibi, şeridin rengi ya da katmanın);
  Tarama ve Çoklu tara.
- **Yazılan ad:** tam ad yoksa adında ya da açıklamasında yazılan sözcük (en az 3 harf) geçen ilk desen
  (`choice_holding`: “çelik” ANSI32'yi bulur).
- **Tarama desenleri penceresi:** projenin desenlerinin altında **Kitaplığın desenleri** (39 PAT deseni: ad, açıklama,
  grup, aile sayısı, örnek) ve **Projeye kopyala** (aynı adla projeye eklenir, Desen'de kitaplığınkinin yerine geçer;
  `cad.hatchpatterns.edit add`). Boş durum sayıyı çekirdekten alır: “Desen menüsünde kitaplığın 45 seçeneği”.
- **Bu dilimde yapılmayan (G30-36'nın kalanı):** mekânsal planlar gösterimlerinin taramaları (sistem kitaplığının MPYY
  gösterimlerinde 434 `hatchFill` katmanı var; desen kitaplığına kaynağıyla ve ölçek kurallarıyla aktarılması ayrı bir
  iştir) ve taramanın **Arka plan** rengi (taramanın veri modelinde arka plan yok; .kcad'e yeni alan adlı uzantı ister).

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Gruplu Desen menüsü, Kullanıcı tanımlı, Renk, Desenleri yönet… | var | var | var | var (Tarama aracı olan projelerde) |
| Tarama desenleri penceresinin kitaplığı | var | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | Kullanıcı tanımlı `cad.entities.hatch`'e Çizgili/Çapraz, `basis: world` olarak gider; renk `look.color`; kopyalama `cad.hatchpatterns.edit add`. Menü ve pencere arayüzündür. |

## Doğrulama

- `kentos-interaction` `hatch::user_defined_lines_go_by_their_spacing_in_the_drawing` (2 m, 45°, çift, kırmızı,
  “çelik”); `hatch` sınamalarının istemleri Renk ile.
- Masaüstü `hatch_patterns_list_tests` (menünün grupları, Kullanıcı tanımlı ve Desenleri yönet…; pencerenin kopyalaması
  ve Proje başlığı); program izleri (`hatches`, `hatch-patterns` Renk ile).
- Resimler `.run/gui-evidence/kullanim-9372/`: 01 Desen menüsü, 02 Tarama desenleri penceresi.
