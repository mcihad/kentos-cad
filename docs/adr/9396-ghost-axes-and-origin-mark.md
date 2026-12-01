# ADR 9396: Hayalet eksenler ve sıfır noktasının işareti

- **Durum:** kabul edildi (2026-12-01). Kaynak: sahibin isteği, 1 Aralık 2026.
- **İlgili:**
  - [ADR 0165](0165-project-types-cad-gis.md) §4: eksenlerin adı proje türündendir (sahibin kararı).
  - [ADR 0261](0261-user-coordinate-system.md): kullanıcı koordinat sistemi; ızgara onun eksenlerini izler.
  - UR-005: sıfır noktasının kendi işareti (köşedeki eksen simgesi sıfır noktası sanılıyordu).

## Bağlam

Sahibin isteği üç parçalı:

- sıfır noktasından geçen dikey ve yatay hayalet eksen çizgileri olsun;
- eksenlerin adı haritada ve CAD'de farklı olabilir, konu araştırılsın;
- bugünkü sıfır noktası işareti çok kötü.

Bugünkü durum:

- **Eksen çizgisi yoktu:** yalnız sol altta sabit bir eksen simgesi vardı.
- **Sıfır noktası işareti:** CAD projesinde halkalı bir artı ve kalın “0,0” yazısıydı. Kenet işaretlerine benziyordu,
  okları olmadığı için de yön söylemiyordu.

## Araştırma

- **Adlar:** sahibin kararı ADR 0165 §4'tedir.
  - **CAD:** sağa X, yukarı Y; açı doğudan saat yönünün tersine.
  - **CBS:** sağa Y (doğu), yukarı X (kuzey); Türk ölçmeciliğinin düzeni, semt kuzeyden saat yönünde.
  - Durum çubuğu, koordinat girişi, Öznitelikler ve eksen simgesi bu adları kullanır. Eksen çizgilerinin adı da
    buradan gelir (`Format::east_label`, `north_label`): bir pencerede iki ayrı dil konuşulmaz.
  - Harita modülünün projeleri CAD türündedir. Bu yüzden sağa X, yukarı Y'dir (ADR 0165 §4: “CAD'in düzeni gerçek
    koordinatlarda da geçerlidir”).
- **Eksenin çizimi** (SketchUp, “Adjusting the Drawing Axes”,
  <https://help.sketchup.com/en/sketchup/adjusting-drawing-axes>): her eksen sıfır noktasında ikiye ayrılır, bir yanı
  düz, öbür yanı noktalıdır (kırmızı eksenin düz yanı doğu, noktalı yanı batı). Çizginin kendisi yönü söyler.
- **Teknik resim:** eksen ve simetri çizgisi ince bir çizgidir (ISO 128-2, ince kesik-noktalı çizgi). Kalın ya da
  renkli bir eksen çizimin kendi çizgisiyle karışır.

## Karar

1. **Hayalet eksenler:** koordinat eksenleri sıfır noktasından geçen soluk çizgilerdir.
   - **Yer:** ızgaranın üstünde, çizimin altında; ızgara kapalıyken de çizilir.
   - **Biçim:** artı yönü düz, eksi yönü kesiklidir. Kesikler ekranda 6 px aralıkla durur, sıfır noktasından
     sayıldıkları için görünüm kayarken kıpırdamaz.
   - **Renk:** çizimin mürekkebi, %32 saydamlıkla (`--canvas-axes`).
   - **Kurulum:** GPU parçasıdır (`kentos_render_wgpu::axes`). Izgara gibi görünümün üç katı bir kutu için kurulur;
     görünüm kutudan çıkınca ya da yakınlaşma 1,25 katlık dilimini değiştirince yeniden kurulur. Aradaki karelerde
     yükleme yoktur.
2. **Kullanıcı koordinat sistemi:** varsa eksenler, adları ve sıfır noktasının işareti onun başlangıcında ve onun
   yönündedir. Durum çubuğunun “0,0” okuduğu yer orasıdır. Izgara da onu izler.
3. **Adlar:** her eksenin adı artı yanının görünümden çıktığı yerde, kenarın 16 px içinde durur. Yatay eksenin adı
   çizginin üstünde, dikeyinki sağındadır. Artı yanı görünmüyorsa ad yazılmaz.
   - CAD (Mimari, Harita, Yol): yatayda X, dikeyde Y.
   - CBS: yatayda Y, dikeyde X.
4. **Sıfır noktasının işareti:** 3,5 px'lik ince bir halkadır, halesiyle; yanında soluk, ince yazıyla “0,0” durur.
   Eksenler artıyı zaten çizer. Eksenler kapalıysa halkanın dört yanına kısa kollar eklenir, kesişim yine okunur.
5. **CBS:** eksenler ve işaret CBS projesinde de çizilir. Derece birimli (coğrafi) haritada çizilmez: orada 0,0
   ekvatorla başlangıç meridyenidir ve çizgileri veri gibi okunur.
6. **Ayar:** Görünüş ayarlarında “Eksenler” (`graphics.originAxes`, öntanımlı açık, kullanıcının ayarı). Kapalıyken ne
   çizgiler ne adlar çizilir; CAD'de sıfır noktasının işareti kollarıyla kalır.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari | var | Yerel çizimlerde sıfır noktası çizimin içindedir; X sağa, Y yukarı |
| Harita | var | CAD türüdür: X sağa, Y yukarı (ADR 0165 §4). Ülke koordinatlı çizimde sıfır noktası uzaktadır, çizgiler görünmez |
| Yol | var | Harita gibi |
| CBS | var | Y doğu, X kuzey; derece birimli haritada yok |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu iş çizim alanının görünüşüdür, çizimi değiştirmez. Ayar kullanıcının görünüş tercihidir, ayar penceresindedir |

## Sınırlar

- **Harita'da adlar:** Harita modülünde sağa Y, yukarı X istenirse bu yalnız eksen çizgisinin değil, modülün bütün
  eksen düzeninin değişmesidir. Durum çubuğu, giriş sırası, kutupsal giriş ve açılar değişir; ADR 0165 §4'ün yeni
  kararı gerekir.
- **İzdüşümlü görünüm:** başka bir sistemin haritası üstünde eksenler haritanın koordinatlarında düz çizilir. İzdüşümün
  eğrilttiği eksen bükülmez.
- **Kesiklerin boyu:** yakınlaşma diliminin içinde 6–7,5 px arasında değişir.

## Doğrulama

- Çizim motoru (`kentos-render-wgpu --lib axes`, 6 sınama):
  - artı yan bütün, eksi yan sıfırdan sayılan kesikler;
  - kesikler kutu kaydıkça yerinde kalır, kutuyu ıskalayan eksen çizilmez;
  - dönmüş sistem eksenlerini döndürür, sayı olmayan girdi bir şey çizmez;
  - kesiklerin ekrandaki aralığı dilimin içinde kalır.
- Masaüstü:
  - `viewport::tests::the_ghost_axes_are_built_once_for_a_box_and_a_zoom_band`: kutunun içinde kaydırınca aynı
    parça, yeni dilimde yeniden kurulur, sıfırdan uzak görünümde boştur;
  - `map_marks::tests::an_axis_s_name_stands_where_its_positive_side_leaves_the_view`: ad kenarın içinde ve çizginin
    yanında, artı yanı görünmeyen eksenin adı yok;
  - `the_origins_mark_stands_on_zero_zero_and_only_there` işareti verilen başlangıçta arar;
  - bütün masaüstü (2697), Mimari, CBS, Harita, Yol ve programlar arası sınamalar yeşil.
- Resimler: `.run/gui-evidence/kullanim-9396/once/` ve `sonra/`. Yerel bir CAD çiziminde 0,0'dan 10,0'a bir çizgi,
  eksi çeyrekte bir dikdörtgen.
