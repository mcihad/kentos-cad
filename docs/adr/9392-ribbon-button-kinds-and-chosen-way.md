# ADR 9392: Şeridin düğme türleri: bölünmüş düğme, yalnız menü açan düğme, seçilen yol ve ✓

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-46;
  G30-49'un etiket hizası). Kısmen değişti: ok dolu ▾ oldu, büyük bölünmüş düğmenin yatay çizgisi kalktı
  ([ADR 9395](9395-ribbon-menu-sign.md)).
- **İlgili:**
  - [ADR 9390](9390-ribbon-grid-corner-and-tab-balance.md): aileler, kitaplıkların adları, iki seçenekli menüler.
  - [ADR 9364](9364-map-point-layer-mac-backspace-and-named-methods.md): bölünmüş düğmenin yüzü yöntemini
    söylüyordu; bu ADR o kuralın yerini alır.

## Bağlam

İnceleme Mimari'nin Yerleştir grubunda sekiz düğmenin altısında ▾ saydı:

- Bölünmüş düğme (gövdesi çalıştırır, oku seçtirir) yalnız menü açan düğmeyle aynı görünüyordu. Kullanıcı tıklamanın ne
  yapacağını önceden bilemiyordu.
- Seçili öğe yöntem menülerinde `•`, Renk kipi'nde `✓` ile işaretliydi.
- Yöntem adı düğmeye ekleniyor (“Parçala · Eşit parçalara”), etiket uzuyor, grubun genişliği yöntemle değişiyordu.
- Mimari'nin aileleri seçilen girişin adını taşıyordu (Kapı ve pencere çizelgesi ↔ Mahal listesi).

## Araştırma

- **Bölünmüş düğme** (Windows uygulamaları, <https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons>):
  bir parçası hemen çalıştırır, öbür parçası seçenekleri açar; iki parça ayrı görünür ve ayrı aydınlanır.
- **Şerit kılavuzu** (<https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-ribbons>): bölünmüş düğme bir işin
  çeşitlerini toplar, en sık olanı doğrudan çalıştırır. Grubun düzeni ölçekleme için baştan sabittir.

## Karar

1. **Bölünmüş düğme** gövdesiyle oku arasında ince bir çizgi taşır: küçükte dikey, büyükte iki yarı arasında yatay
   (`style::field::hairline`). Ok bölgesi kendi aydınlanmasıyla ayrı bir menü düğmesidir. Büyük bölünmüş düğmenin alt
   yarısı (ad ve ok) listeyi açar.
2. **Yalnız menü açan düğme** çizgisizdir. Ok adın sağındadır, büyükte de (Denetimler ⌄); bütün düğme listeyi açar.
   Büyük menü düğmesi okun yerini genişliğinde ayırır.
3. **Yüz ailenin adıdır:** bölünmüş düğmenin yüzünde, ne seçilirse seçilsin, ailenin adı durur (ilk girişin başlığı:
   Daire, Dikdörtgen, Ölçü, Çizelge). Düğmenin genişliği seçimle değişmez.
   - **Seçilen yol:** ilk giriş değilse büyük düğmede adın altında, okun yanında soluk ve küçük yazılır (“3 nokta ⌄”).
     Yöntemler kısaltmasıyla (“B-M-A”), ailenin üyesi adıyla yazılır; sığmayan “…” ile biter. İki satırlık adda ikinci
     satır yazılmaz.
   - Küçük düğmede seçilen yol ipucunda (“Dikdörtgen: Düzgün çokgen”) ve ikondadır (seçilen girişin ikonu).
4. **✓:** her liste seçileni aynı işaretle gösterir. Tek seçimli satır (`Menu::radio`) da işaretlenebilir satır gibi ✓
   alır, nokta kalktı. Bölünmüş düğmenin listesi düğmenin çalıştıracağı girişi ✓ ile gösterir, ailelerde de.
5. **Etiketin çizgisi (G30-49):** her büyük düğmenin ikonu bölünmüş düğmenin üst yarısı kadar bir bölgededir
   (`icon_zone`). Bu yüzden bütün büyük düğmelerin adı aynı çizgiden başlar, iki satırlık adın ikinci satırı altına iner.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | Düğme ve liste kitin ortak bileşenleridir; bütün sekmeler ve bağlamsal sekmeler böyle çizilir |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu iş düğmenin çizimidir; komut ve yöntem değişmedi. Yöntem komutun seçeneğidir, kanallar onu adıyla verir. |

## Sınırlar

- Anahtarların görünümü (basılı komut değil, ✓ ya da durum noktası) G30-49'un ayrı işidir.
- Ok bölgesinin aydınlanması iki parçanın kendi düğme biçimiyledir. Ayrı renk tonu yoktur.

## Doğrulama

- Kit (`kentos-ui --features snapshot --lib`, 379 sınama): bölünmüş düğme ne seçilirse seçilsin büyükte ve küçükte aynı
  genişliktedir; menü düğmesi okunun yerini ayırır.
- Masaüstü (`ribbon_bar`): Dikdörtgen'in listesinden Düzgün çokgen seçilince yüz Dikdörtgen kalır, Çizim'in düğmeleri ve
  ailenin kendi yüzü yerinden kıpırdamaz.
- Resimler (`.run/gui-evidence/kullanim-9392/`, `button_kind_tests::screens`):
  - Giriş: Daire “3 nokta ⌄”, Dikdörtgen çokgen ikonuyla;
  - Daire'nin listesi: 3 nokta ✓;
  - Belge ve teslim: Ölçü ve Etiket çizgili bölünmüş, Denetimler ⌄ çizgisiz; adlar aynı çizgide;
  - Görünüm.
