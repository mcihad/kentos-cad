# ADR 9395: Şeritte açılır listenin işareti: dolu ▾ ve yazılı “Diğer ▾”

- **Durum:** kabul edildi (2026-12-01). Kaynak: sahibin görüşü, 1 Aralık 2026, kullanım incelemesinin sekizinci turu
  (G30-44…G30-49) bittikten sonra.
- **İlgili:**
  - [ADR 9390](9390-ribbon-grid-corner-and-tab-balance.md): grubun köşesi. Bu ADR köşenin görünüşünü değiştirir.
  - [ADR 9392](9392-ribbon-button-kinds-and-chosen-way.md): düğme türleri. Bu ADR büyük bölünmüş düğmenin yatay
    çizgisini kaldırır.
  - [ADR 9394](9394-ribbon-visual-language.md): şeridin görsel dili, DESIGN.md tablosu.

## Bağlam

Sahip sekizinci turun sonunda şeridi daha karmaşık buldu. Sekmelerin ayrılmasını beğendi, açılır menüler içinse şunu
sordu: kullanıcı orada bir açılır menü olduğunu nasıl anlayacak?

Ölçünce haklı çıktı:

- **İşaret görünmüyordu:** liste 9 px'lik ince bir ⌄ ile duyuruluyordu. Soluk tondaydı, çizgisi 0,7 px'ti; 1×'te birkaç
  piksellik bir lekeydi.
- **Sayısı arttı:** Giriş'in düğmelerinde turdan önce 8 ok vardı, sonra 11 oldu: Çizgi, Nokta ve Eğri aile oldu.
  Dört grubun köşesinde de birer ⌄ vardı. Aileler seyrek araçları türlerinin düğmesine topladı (ADR 9390); her ailenin
  oku o araçların tek kapısıydı.
- **Köşe yazısızdı:** grubun köşesi, başlığın yanında yalnız bir ⌄'den ibaretti. Katalogda 61 grubun seyrek araçları,
  10 grubun ayarı ya da sekme bağlantısı oradaydı.
- **Büyük bölünmüş düğmede gürültü:** iki yarı arasındaki yatay çizgi bir alt çizgi gibi okunuyordu, menü demiyordu.

## Araştırma

- **Düğmeler** (Windows uygulamaları, <https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons>):
  açılır düğme listesini bir okla duyurur: “The default chevron provides a visual indication that the button includes
  a flyout.” Bölünmüş düğmenin bir parçası hemen çalıştırır, öbürü seçenekleri açar. Sayfa iki parçanın nasıl
  çizileceğini söylemez.
- **Şerit kılavuzu** (<https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-ribbons>; sayfa kendini Windows 7
  dönemi olarak işaretler): grubun altındaki küçük düğme ilgili bir pencere açar. Bizim köşemiz pencere değil, araç ve
  ayar paneli açıyor. Bu yüzden ne açtığını söylemesi gerekir.
- **Sonuç:** işaretin biçimi değil, görünürlüğü kusurluydu. Kılavuzun oku normal boyda ve yazı renginde bir işarettir;
  bizimki soluk ve çok küçüktü.

## Seçenekler

Üç seçenek Mimari'nin Giriş ve Mimari sekmelerinde, 1372 px'te çizildi
(`.run/gui-evidence/kullanim-9395/secenekler-*.png`):

- **A:** dolu ▾, adın renginde; köşe “Diğer ▾”; büyük bölünmüş düğmenin çizgisi yok.
- **B:** A ve küçük bölünmüş düğmenin ▾ parçasının arkasında hafif bir zemin. Sayısız gri kutu kapalı alan gibi
  okundu, şerit kalabalıklaştı.
- **C:** A ve her bölünmüş düğmenin çevresinde ince bir çerçeve. Şerit kartlara bölündü; çerçeveli ve çerçevesiz
  düğmeler yan yana tutarsız durdu.

A seçildi: işaret tek başına yeterince belirgin, ek süs gerekmiyor.

## Karar

1. **Açılır işaret:** dolu, aşağı bakan üçgen (`Icon::Caret`), 10 px kutuda çizilince 8 × 4 px, adın renginde (soluk
   değil). Listeyi açan her şerit düğmesi onu taşır:
   - bölünmüş düğme, yalnız menü açan düğme ve katlanmış grubun yüzü;
   - hızlı erişimin listesi, sekme taşması (“+4 ▾”) ve marka menüsü.
   
   Seçim kutusu gibi alanların ⌄'i alanın kendi işaretidir, değişmedi. Şeridi göster ve daralt okları menü değildir.
2. **İşaret hep bir kelimenin yanındadır:** yalnız menü açan düğmede adın sağında, büyük bölünmüş düğmede adın altında
   (seçilen yol varsa onun yanında: “3 nokta ▾”), küçük bölünmüş düğmede ince dikey çizgiden sonra.
3. **Grubun köşesi “Diğer ▾” yazar:** adların renginde; grubun adı soluk ve ortada kalır. İpucu içindekini sayar
   (“Proje: 14 araç daha ve grubun ayarı”). Seyrek aracı olmayıp yalnız ayarı olan grupta da aynı yazı durur. Grubun en
   dar genişliği yazının iki katını ayırır, ad ortada kalsın diye.
4. **Büyük bölünmüş düğmenin yatay çizgisi kalktı:** iki yarı üzerine gelince ayrı aydınlanır, düğmenin çevresinde
   ince bir kenar belirir. Küçükte gövdeyle ▾ arasındaki dikey çizgi kalır. ADR 9392'nin 1. maddesinin büyük düğmeyle
   ilgili yarısının yerini alır.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | İşaret ve köşe kitin ortak düğmeleridir; bütün sekmeler, bağlamsal sekmeler ve katlanmış gruplar böyle çizilir |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu iş düğmenin çizimidir; komut değişmedi |

## Sınırlar

- **Büyük düğmeler:** büyük bölünmüş düğme ile büyük menü düğmesi dururken yalnız ▾'nin yeriyle ayrılır (adın altında
  ya da yanında). Bölünme imleç üstüne gelince görünür.
- **Aileler:** seyrek araçlar türlerinin düğmesinde kaldı (ADR 9390), yalnız kapıları artık görünüyor. Sahip belirli bir
  yeri hâlâ karmaşık bulursa o yer ayrıca sadeleşir.
- **Kişiselleştirme:** “Gruba sabitle”, şerit yoğunluğu ve kişisel düzen önerileri yapılmadı. Sahip bunların deneyimi
  karmaşıklaştıracağını söyledi.

## Doğrulama

- Kit (`kentos-ui --features snapshot --lib`, 382 sınama) yeşil.
- Masaüstü:
  - `button_kind_tests::a_groups_corner_says_diger`: Giriş'te 1372 px'te Çizim, Değiştir, Açıklama ve Katmanlar'ın
    başlık satırında “Diğer” yazar;
  - bütün masaüstü (2694), Mimari, CBS, Harita, Yol ve programlar arası sınamalar yeşil.
- Resimler:
  - `.run/gui-evidence/kullanim-9395/secenekler-home.png` ve `secenekler-arch.png`: şimdiki, A, B, C;
  - `.run/gui-evidence/kullanim-9390/sonra/`: dört modülün her sekmesi 1024, 1372 ve 1920 px'te.
- Ölçü: çizilen işaret 8 × 4 piksel, özü koyu mürekkep (resimde 34/255; eski ⌄'nin en koyu noktası 87/255'ti).
