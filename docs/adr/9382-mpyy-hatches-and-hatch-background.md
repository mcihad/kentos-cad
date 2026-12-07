# ADR 9382: Mekânsal plan gösterimlerinin taramaları ve taramanın arka planı

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-36
  P2, ADR 9372'de kalan iki parça).
- **İlgili:** [ADR 9372](9372-hatch-pattern-groups-user-defined-lines-and-the-patterns-window.md) (gruplu Desen menüsü,
  Renk), [ADR 0186](0186-hatch-extras.md) (desenler), [ADR 9404](9404-kcad-schema-frozen.md) (adlı uzantılar),
  [ADR 9376](9376-mpyy-symbols-read-the-zoning-profile-fields.md) (MPYY kitaplığı).

## Bağlam

ADR 9372'den sonra G30-36'nın iki parçası kalmıştı:

- Harita ve imar planlarının lejant taramaları (yeşil alan, park, bağ-bahçe, sit alanı …) Desen listesinde yoktu.
  Sistem kitaplığındaki MPYY alan sembolleri bu taramaları stil olarak çiziyordu, ama bir taramaya verilemiyordu.
- Taramanın arka plan rengi yoktu. Veri modelinde bunun için bir alan bulunmuyordu.

## Araştırma

- **MPYY EK-1d ve EK-1e (mekânsal planlar yapım yönetmeliğinin gösterimleri):** Alan kullanımlarının gösterimi bir dolgu
  rengi ile onun üstündeki tarama çizgileridir. Tarama çizgilerinin açısı, aralığı ve kalınlığı ekte milimetre olarak
  verilir. KentOS'un sistem kitaplığı bunları MPYY sembolleri olarak taşır (ADR 9376): `simpleFill` (dolgu),
  `hatchFill` (açı, mm aralık, kaydırma, kesik), `patternFill` (işaret karoları), `centroidMarker` (alanın işareti).
  Kitaplıkta 453 MPYY alan sembolü vardır. Bunların 203'ü çizgi taraması taşır, 181'inde işaret karosu yoktur.
- **DXF'te arka plan:** AutoCAD taramanın arka planını kendi uygulama verisinde tutar. Uygulama adı
  `HATCHBACKGROUNDCOLOR`'dır, rengi tek bir 1071 grubundadır. Autodesk forumundaki bir DXF örneği sarı arka planı
  −1023410174 olarak yazar ([forum](https://forums.autodesk.com/t5/net-forum/hatch-background-color-in-a-dxf-file/td-p/3009200)).
  Bu sayı 0xC3000002'dir: üst bayt rengin yöntemi, alt bayt palet sırasıdır. Renk yönteminin değerleri ODA'nın
  `OdCmEntityColor` belgesinde verilir ([ODA](https://docs.intellicad.org/files/oda/2022_12/oda_kernel_docs/OdCmEntityColor.html)):
  0xC0 katmana göre, 0xC1 bloğa göre, 0xC2 kendi rengi (RGB), 0xC3 palet sırası, 0xC8 yok. Arka plan ayarının
  kendisi `HPBACKGROUNDCOLOR` değişkenidir ([Bricsys](https://help.bricsys.com/en-us/document/system-variable-reference/h/hpbackgroundcolor-system-variable)).
- **KentOS kararı:** Lejant taramaları kitaplıktan, KentOS'un kendi okuyuşuyla desene çevrilir. Yeni bir kitaplık
  dosyası yazılmaz. Arka plan nesnenin görünüşüne bir alan olarak eklenir (adlı uzantı, ADR 9404). DXF'te AutoCAD'in
  kendi verisiyle yazılır.

## Karar

1. **Lejant taramaları (`kentos-style-library` `plan_hatches`):** Sistem kitaplığında `hatchFill` taşıyan ama
   `patternFill` taşımayan her MPYY alan sembolü bir desen olur. Bugün 181 desen çıkar (UİP, NİP, ÇDP, MSP).
   - Her `hatchFill` bir aile olur. Açısı ve aralığı (`spacing` mm) aynen alınır. Başlangıç noktası `offset` kadar
     çizgilere dik, `dashOffset` kadar geri alınır. `dash` açık ve kapalı kesiklere çevrilir. Bu, stilin bir aileyi
     çizdiği kuralın tersidir (`paints`).
   - Birimi kâğıtta mm'dir; kitaplık desenleri gibi Ölçek × çizim ölçeği / 1000 ile ölçeklenir.
   - Çizgi rengi, kendine ait bir renk ise alınır (mürekkep ise çizimdeki gibi kalır). Arka plan, sembolün
     dolgusudur.
   - Adı `MPYY_` ile başlar, ardından plan kademesi ve sembol kimliğinin son sözcüğü büyük harfle gelir
     (`MPYY_CDP_KENTSEL_MESKUN_ALAN`). Ad en çok 64 harftir, tektir, virgül içermez.
2. **Komut:** `cad.entities.hatch` deseni projenin desenlerinde, kitaplıkta ve lejantlarda adıyla arar. Sembolün
   kimliği de kabul edilir. Taramaya adıyla ve aileleriyle yazılır.
3. **Arka plan (`look.background`):** `#RRGGBB`, büyük harfle; yalnız taramada olur.
   - Belgede `.kcad`'in dördüncü adlı zorunlu uzantısı `kentos.hatch-backgrounds`'dır. Rust okuyucusu ve yazıcısı,
     bağımsız Python okuyucusu, başvuru yazıcısı, örnek dosya ve üç bozuk dosya bununla yazıldı. Sütunlu aktarımda
     görünüşün 1024 bitidir.
   - Çizimde (stil motoru: çizim alanı ve PDF; eski sahne yolu da) bölge deseninin altında bu renkle doldurulur.
   - DXF'e AutoCAD'in verisiyle yazılır: `1001 HATCHBACKGROUNDCOLOR`, `1071` 0xC2RRGGBB (işaretli). Uygulama APPID
     tablosuna yalnız arka planlı tarama olan dosyada eklenir. Okurken 0xC2 renk, 0xC3 paletin rengi olarak alınır;
     başka yöntem arka plan vermez.
   - Bulut veritabanı projesinde taramanın tanımıyla saklanır; sunucu onu aynı kuralla denetler (7 Aralık 2026,
     plan/bakim.md BK-91): kuralı bozan değer projenin görüntüsünü yazdırmazdı.
4. **Komutlar:**
   - `cad.entities.hatch` ve `cad.entities.create`'in yeni nesnesi `background` alır: `#RRGGBB` ya da renk adı.
     Taramadan başka nesnede ya da renk olmayan değerde ret `invalid_color`'dır.
   - `cad.hatches.edit` yeni bir düzenleme kazandı: `background`. Taramaların arka planını verir ya da kaldırır; tek
     adımdır, adı “Arka plan”.
5. **Tarama ve Çoklu tara:**
   - Desen menüsünde Degrade'den önce Mekânsal plan · UİP, NİP, ÇDP ve MSP başlıkları vardır. Her lejantın örneği
     ailelerinden çizilir: katalogda olmayan `hatchSwatch…` adı masaüstünde desenden kurulur, katalog büyümez.
   - Bir lejant seçilince Renk ve Arka plan onunkine döner. Adının bir parçası yazılarak da seçilir: “yeşil”, “bağlık”.
   - Yeni seçenek **Arka plan (P)**: renk adı, #RRGGBB ya da yok. Özellik al arka planı da alır. Başarı iletisi
     lejantın adını söyler (“Bağlık-bahçelik alan (ÇDP) tarama eklendi”).
6. **Özellikler:** taramada **Arka plan** satırı vardır (Yok ya da renk listesi; `cad.hatches.edit` ile). Lejantla
   taranmış taramanın Deseni adı ve kademesiyle görünür.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Arka plan (araç, Özellikler, komutlar, dosya, DXF) | var: Tarama ortak araçtır | var | var | var: Tarama aracı olan projelerde |
| Mekânsal plan gösterimlerinin taramaları | var: menüde durur, mimari pafta da imar lejantı kullanabilir | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.entities.hatch` lejantı adıyla, `background`'u renkle alır; `cad.hatches.edit` `background` ile değiştirir. Kanallar aynı komutu çağırır, menü ve örnek resimler arayüzündür. |

## Sınırlar

- İşaret karosu (`patternFill`) taşıyan 22 lejant ve yalnız işaret karolu olanlar bu dilimde yok. Onlar karolu desen
  türünü bekler (G30-35, sembol/SVG karosu).
- Lejantın çizgi kalınlığı (`width`, mm) taramaya verilmez. Tarama çizgisinin kalınlığı nesnenin ya da katmanın
  kalınlığıdır.

## Doğrulama

- `kentos-contracts` `look::a_background_is_a_hatch_s_colour_in_capitals`.
- `kentos-kcad` (örnekler: `hatch-backgrounds.kcad`; `broken/hatch-backgrounds-without-extension`, `-on-a-polygon`,
  `-small-letters`) ve `python3 scripts/fixtures/kcad_v2_reference.py --check` (1928 dosya).
- `kentos-formats` `dxf_write::looks::a_hatch_s_background_goes_out_as_autocad_keeps_it_and_comes_back` ve
  `xdata::a_hatch_background_is_autocad_s_colour_number`.
- `kentos-style-library` `plan_hatches::the_legends_line_hatches_are_patterns_with_their_colours`.
- Ortak durumlar: `cad.entities.hatch` 89 durum (lejant adıyla, küçük harfle, ölçek ve açıyla, sembol kimliğiyle; arka
  plan renk adıyla, küçük harfli, planda; ret). `cad.hatches.edit` 70 durum. `cad.entities.create` 89 durum.
  Lejantların aileleri betikte KentOS kodu olmadan kitaplık dosyasından hesaplanır.
- `kentos-interaction` `hatch::a_plan_legend_s_hatch_comes_with_its_background`.
- Masaüstü `plan_hatches_tests` ve `hatch_patterns_list_tests`.
- Resimler `.run/gui-evidence/kullanim-9382/`: 01 lejant taramaları ve Arka plan satırı, 02 Desen menüsünde Mekânsal
  plan.
