# ADR 9254: Öznitelikler iki kısımdır: değişenler üstte, salt okunanlar altta Bilgiler'de

Tarih: 16 Aralık 2026. Durum: kabul edildi.

İlgili: [ADR 0063](0063-desktop-properties-panel.md) (panel), [ADR 0286](0286-many-selected-properties.md) (büyük seçim,
kilitli nesneler), [ADR 0804](0804-one-control-height-cells-and-frames.md) (hücre),
[ADR 8106](8106-element-types-and-their-exceptions.md) (tipten gelen değer),
[ADR 1100](1100-office-standard-blocks-templates-and-value-origin.md) §5 (değerin kökeni). Görsel kural: DESIGN.md §7.5.

## Sorun

Sahibin bildirdiği (16 Aralık 2026): nesne denetçisinde değiştirilebilen ve değiştirilemeyen özellikler iç içe duruyor;
burayı düzenleyecek bir yapı istiyor.

Kodda bulunanlar:

- Bölümlerin satırları yazıldıkları sıradaydı. Hesaplanan değerler (alan, çevre, köşe sayısı, hacim) yazılan değerlerin
  arasında duruyordu. Ortak örneklerin açık katmandaki 1.114 nesnesinde göz, değişen satırla salt okunan satır arasında
  nesne başına ortalama 4,68 kez gidip geliyordu; ölçüde 10,9, mahalde ve çatıda 9,0, açıklıkta 7,6 kez.
- Değişebilen bir değeri o anda başka bir şey belirliyorsa (duvarın stili, ölçünün bağlı olduğu kat) satır sessizce salt
  okunur oluyor, nedenini söylemiyordu.
- Kilitli katman iki yerde ve iki ayrı sözle söyleniyordu: seçimin altında “2 düzenlenebilir · 1 kilitli”, Ortak
  özellikler'in ilk satırında “1 nesne kilitli katmanda: atlanır.” İkisi de çözümü söylemiyordu.
- “Tür” aynı panelde iki ayrı şeyin adıydı: ölçüde, çatıda, duvarda, kolonda, kirişte, döşemede, görünüm işaretinde ve
  mutfak modülünde hem nesnenin hem elemanın türü. Duvarda biri değişiyor (Duvar, Giydirme cephe), öbürü değişmiyordu.
- Açıklama satırları değer sütununa sıkışıyordu.

## Öbür programlar

16 Aralık 2026'da okunan resmî belgeler:

| Belge | Ne diyor |
|---|---|
| [Revit 2024, Properties](https://help.autodesk.com/cloudhelp/2024/ENU/Revit-GetStarted/files/GUID-A764EA7A-FE26-469B-857C-F3A70812FC34.htm) | Değişen ve salt okunan özellikler aynı listededir; salt okunan gölgelidir. Değeri program hesaplar ya da atar, ya da o değer başka bir özelliğe bağlıdır |
| [AutoCAD 2024, Properties](https://help.autodesk.com/cloudhelp/2024/ENU/AutoCAD-DidYouKnow/files/GUID-94C065AB-FF9E-4752-B778-23D2FBB87E18.htm) | Aynı listededir, salt okunan sönüktür; nedenleri aynıdır |
| [Archicad 26, Element Information](https://help.graphisoft.com/AC/26/INT/_AC26_Help/070_Documentation/070_Documentation-127.htm) | Seçilen öğenin ölçüleri (uzunluk, alan, yükseklik, hacim) ayrı bir bilgi paletindedir |
| [Carbon, read-only states](https://carbondesignsystem.com/patterns/read-only-states-pattern/) | Salt okunur durum, başka zaman değiştirilebilen alan içindir ve alan yerini korur. Hiç değişmeyen bilgi alan gibi gösterilmez |

KentOS'un kararı bu ikisini birleştirir: hiç değişmeyen bilgi ayrı bir kısımdadır; şimdi değişmeyen değer yerinde durur
ve nedenini söyler.

## Karar

1. **Önce değişenler.** Panel değişen satırlarla başlar. Bölümleri ve sıraları eskisi gibidir (Genel, Geometri, …).
2. **Altında Bilgiler.** Salt okunan satırlar tek kısımdadır. Başlığının sağında “salt okunur” yazar; üstünde bir aralık ve
   koyu çizgi vardır. Başlığına basınca katlanır. Açık başlar; program açık kaldıkça bırakıldığı gibi durur.
   - Önce nesnenin ne olduğu (Nesne türü), sonra öbür salt okunanlar kendi sıralarıyla ve başlıksız gelir.
   - Bütünüyle salt okunan bölümler (Temel model görünüşü, Bu değer nereden geliyor?) kendi başlıklarıyla altındadır.
   - Birden çok nesnede yalnız bir türü anlatan satırlar o türün başlığında kalır (“Ölçüler (3)”).
   - Geri alınacak bir şey olunca iş sunan durum satırları (ölçünün Kırmalar'ı, taramanın ilişkisi) o işi sunmadıkları
     sürece Bilgiler'dedir.
3. **Hiçbir satır kaybolmaz.** Açıklama satırı anlattığı satırla birlikte gider.
4. **Değişenlerin arasında kalan salt okunan satır** yalnız şunlardır:
   - Değeri başka yerden gelen satır yerinde durur ve sağında nereden geldiğini yazar: “Stilden”, “Bileşenlerden”,
     “Kattan”, “Ayırıcıdan”, “Düzenleyicide”. Tipin verdiği değerde eskisi gibi “Tipten” ve “Örnekten” yazar.
   - Uyaran satır (Denetim'in bulgusu, duvarını yitiren açıklığın Durum'u) uyarı renginde, onu düzelten satırların
     yanında kalır.
   - Sırası katmanın, formun ya da bloğun olan bölümler (alanlar, öznitelikler, blok parametreleri) ve durumu yapılacak
     işle birlikte söyleyen bölümler (Topoloji, kesit, iç görünüş, modül, mutfak dizisi, duvar ölçüleri) bütün kalır.
5. **Neden değişmediği bir kez, bölümlerin üstünde söylenir**, uyarı renginde:
   - tek nesne: “Kilitli katmanda: değişmez. Kilidini Katmanlar panelinden açın.”
   - hepsi kilitli: “3 nesnenin hepsi kilitli katmanda: değişmez. Kilidini Katmanlar panelinden açın.”
   - bir kısmı kilitli: “1 nesne kilitli katmanda: atlanır.”
   - düzenlenmeyen veri katmanının satırı: “Değiştirmek için katmanda Düzenlemeyi başlat'ı seçin.”

   Kilitli nesnenin satırları yerinden oynamaz, hücreleri düz yazı olur. ADR 0286'nın Ortak özellikler'deki ilk satırı ve
   “2 düzenlenebilir · 1 kilitli” kalktı; atlama kuralı değişmedi.
6. **Ana ölçüler hep görünür.** Seçim satırının altında bir ya da iki ölçü yazar: önce alan, sonra uzunluk ya da çevre.
   Bunlar Bilgiler'de de durur; alana bakmak için kaydırmak gerekmez.
7. **Açıklama satırı** panelin genişliğindedir ve bütün okunur.
8. **Bir ad bir şeyi söyler.** Nesnenin ne olduğu “Nesne türü”dür; “Tür” elemanın değişen türü olarak kalır (Duvar ya da
   Giydirme cephe, Kolon ya da Dikme). Ölçüde “Ölçü türü”, çatıda “Çatı türü”. Bilgiler'in başlıksız satırlarından hiçbiri
   değişen bir satırın adını taşımaz; özniteliklerin, alanların ve blok parametrelerinin adı sahibinindir.
9. **Yeri tek yer bulur.** Satırları kuran kod değişmedi: bölümlerini eskisi gibi verir ve bir satırın değişip değişmediğini
   söyler (`editor`, değeri başka yerden geliyorsa `held_by`). İki kısma `properties/arrange.rs` ayırır. Yeni bir satır
   eklemek için yerini düşünmek gerekmez. Başlık ve uyarı değeri arayüz kitindedir (`PropertySheet::part`,
   `property_grid::warning`), örneği vitrindedir.

## Modüller ve kanallar

| Modül | Var mı | Neden |
|---|---|---|
| Mimari | Var | En çok satır onun nesnelerindedir (açıklık, mahal, merdiven, çatı, duvar) |
| Harita | Var | Aynı panel; GNSS ölçümü ve harita işi salt okunur bölümlerdir, Bilgiler'de kendi başlıklarıyla durur |
| Yol | Var | Aynı panel |
| CBS | Var | Aynı panel; veri katmanının satırında da (Bilgi ile gösterilen satır) |

| Kanal | Var mı | Neden |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | Yok | Yalnız gösterimin düzeni değişti. Veri, komut, yetki ve sonuç aynıdır; kanallar değerleri komutlarla okur ve yazar |

## Seçilmeyenler

- **İki sekme (değişen, bilgi):** alana bakmak her seferinde sekme değiştirmek olurdu.
- **Altta sabit bir bilgi bölmesi:** dar yuvada iki ayrı kaydırma çıkarır, değişenlere yer bırakmaz.
- **Her bölümü kendi içinde ikiye ayırmak:** bir nesnede altı yedi küçük salt okunur küme kalır, göz yine gidip gelir.
- **Yalnız zemin farkı:** ADR 0804'ten beri vardı (yazılan değer gömük zeminde, salt okunan düz yazı); karışıklığı
  gidermedi.

## Sonuç

Gözün nesne başına gidip gelmesi (ortak örneklerin açık katmandaki 1.114 nesnesi, CAD projesi):

| Tür | Önce | Sonra |
|---|---|---|
| Ölçü | 10,9 | 1,2 |
| Mahal | 9,0 | 2,8 |
| Çatı | 9,0 | 1,0 |
| Açıklık | 7,6 | 1,5 |
| Merdiven | 6,8 | 3,0 |
| Döşeme | 6,7 | 1,0 |
| Çoklu çizgi | 6,4 | 1,2 |
| Yazı | 4,7 | 1,6 |
| Kapalı alan | 4,5 | 1,0 |
| Duvar | 3,3 | 1,4 |
| Çizgi | 2,1 | 1,0 |
| **Bütün türler** | **4,68** | **1,34** |

1,0 en azıdır: değişenlerden Bilgiler'e bir geçiş. Fazlası uyaran satırlardan, değeri başka yerden gelen satırlardan ve
bütün kalan bölümlerdendir.

**Kapsam dışı:** paftanın ve 3B görünümün denetçileri. Noktanın Z'sinin Harita dışında salt okunması değişmedi.

## Doğrulama

- `cargo test -p kentos-desktop --lib properties::tests::parts`: ortak örneklerin her nesnesi (her türden, CAD ve CBS
  projesi olarak), her türün nesneleri birlikte ve her örneğin bütün nesneleri birlikte. Hiçbir satır kaybolmaz, sıra
  korunur, Bilgiler'de değişen satır yoktur, değişenlerin arasında kalan her salt okunan satır nedenini söyler, kilitli
  nesnenin satırları yerindedir, hiçbir ad iki ayrı şeyi söylemez. Her sınamanın yakaladığı, koda bilerek konan bir hatayla
  görüldü.
- `cargo test -p kentos-ui --features snapshot --lib property_grid`: kapalı kısmın satırları da bölümleri de gösterilmez.
- Sayım: `cargo test -p kentos-desktop --lib properties::tests::parts::turns -- --ignored --nocapture`.
- Resimler: `cargo test -p kentos-desktop --lib properties::tests::parts::screens -- --ignored --nocapture`
  (`.run/gui-evidence/denetci/`; önceki hâl `denetci-once/`): on tür, kilitli nesne, stilli duvar, birden çok nesne, dar
  yuva; koyu ve açık tema.
- Gerçek pencere (Windows 10, debug program, `fixtures/arch/v1/section-building.kcad`): çizimde tıklanan mahalın paneli,
  bölümün ve Bilgiler'in başlıklarından katlanması (`.run/gui-evidence/denetci/pencere/`).
