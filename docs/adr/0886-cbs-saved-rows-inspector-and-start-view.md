# ADR 0886: Kaydedilen satır ekranda kalır, Bilgi'nin kaydı Öznitelikler'dedir, proje kaldığı yerde açılır

Durum: Kabul edildi (30 Kasım 2026)
İlgili: ADR 9101 §6 (veri katmanının canlı çizimi), 9103 §5 (düzenleme oturumu), 0225 §5 ve 9341 (Bilgi kartı), 0199 §5
(Öznitelikler'in alanları), 0404 ve 0439 (başka katmandan liste), 0165 §3 (yeni projenin başlangıç görünümü), 0023
(tipli ayarlar)

## Bağlam

Sahibin bildirdikleri (30 Kasım 2026):
1. CBS'de kaydedince nesne sahneden bir an kayboluyor; Düzenlemeyi bitir'e basınca ya da yakınlaştırıp kaydırınca geri
   geliyor.
2. Bilgi'yle sahnede bir nesneye tıklayınca bilgi geliyor; aynı anda sağdaki Öznitelikler panelinde de görünmeli.
   Öznitelikler her zaman en üstte olmalı.
3. Düzenleme kipinde Öznitelikler'den de değer yazılabilmeli. Alanın listesi varsa, formdaki gibi listeden seçilmeli.
4. Uygulama ayarlarında, yeni CBS projesinin hangi noktada ve hangi yakınlıkta açılacağı belirlenebilmeli.
5. Proje kapatılıp açılınca her seferinde koordinat sisteminin başlangıç noktasına gidiyor.

Kodda bulunanlar:
1. Sahne veri katmanının satırlarını kaynaktan okur. Okumanın anahtarı görünüm, stil ve oturumda gizlenen satırlardır
   (`data_view.rs` `Key`). Kaydet yazılan nesneyi çizimden çıkarır (`Document::data_saved`). Yeni satırın anahtarı
   gizlenenler arasında hiç olmadığı için okumanın anahtarı değişmez. Kaynak, görünüm başka bir okuma isteyene kadar
   yeniden okunmaz. Değişen satırda gizlenenler değişir, ama yeni okuma bitene kadar satır ne çizimde ne okunanlarda
   vardır.
2. Bilgi seçimi değiştirmez (ADR 9341). Öznitelikler paneli yalnız seçimi gösterir. CBS'de de bölümlerin sırası Genel,
   Geometri, …, Alanlar'dır.
3. Panel, katmanın kendi değer listesini açılır listeyle yazar (`fields.rs`). Formun başka katmandan listesi olan alanı
   (ADR 0404) ise yalnız gösterir. Kaynaktan okunup çizime alınmamış satırın paneli hiç yoktur.
4. Yeni proje sihirbazda seçilen ilin ya da koordinat sisteminin çalışma alanının ortasında, çizim ölçeğinde bir
   paftayla açılır (`new_project::start_view`). Uygulama ayarı yoktur.
5. Açılış görünümü sırası: belgenin başlangıç görünümü, kapsamı, yoksa başlangıç noktası (`viewport::fit`). Yalnız
   veri katmanı olan CBS projesinin çizimde nesnesi yoktur. Yerel sistemle açılmış projenin başlangıç görünümü (0, 0)
   çevresindedir ve sistem sonradan değişince de orada kalır.

## Karar

### 1. Kaydedilen satır ekranda kalır

- Belge katman başına yazım sayısı tutar (`Document::data_written_on`).
- Bu sayı okumanın anahtarındadır (`Key::written`). Bir kayıt o katmanı hemen yeniden okutur; görünümün durmasını
  beklemez.
- Kaydın çizimden çıkardığı nesneler, yazıldıkları hâliyle katmanın görünüşünde çizilir (`DataView::hold`). Bu ancak
  kayıttan sonra başlayan bir okuma bütünlenene kadar sürer; sonra satır tablodan çizilir.

### 2. Bilgi'nin kaydı Öznitelikler'dedir; CBS'de öznitelikler en üstte

- Bilgi kartı açıkken Öznitelikler kartın kaydını gösterir:
  - çizimin nesnesini, seçilmiş gibi;
  - veri katmanının satırını, alanları ve satırın değerleriyle (`rows::data_row_panel`).
- Kart kapanınca panel seçime döner. Bilgi seçimi yine değiştirmez.
- CBS projesinde bir kaydın bölümlerinde Alanlar ve Öznitelik bilgileri en üsttedir (`attributes_first`). CAD
  projeleri çizimin sırasını korur.

### 3. Öznitelikler'den yazma ve formdaki liste

- **Veri satırı:**
  - Katman düzenlenmiyorsa değerler yalnız gösterilir, nasıl başlanacağı yazar.
  - Düzenleniyorsa her alanın düzenleyicisi vardır (`Field::DataRow`). Yazılan değer satırı, tablonun hücresinin
    yaptığı gibi oturuma alır: satır arka planda okunur, alınır, değer `cad.entities.set` ile yazılır.
  - Alınan satırdan sonra panel satırın nesnesini gösterir.
- **Başka katmandan liste:** formun bu kayda sunduğu listeyle seçilir (`kentos_forms` `Prepared::options`; zincirli
  listeler kaydın değerleriyle süzülür, sayfalı listenin tamamı). Kod yazılır, ad gösterilir. Kilitli katmanda ve formu
  olmayan katmanda alan eskisi gibi yalnız gösterilir.

### 4. Yeni CBS projesinin başlangıcı uygulama ayarıdır

- Ayarlar, Yeni projeler sayfasının "Yeni CBS projesinin başlangıcı" bölümünde:
  - `newProjects.startScale`: ölçek 1:N; 0 ayarı kapatır;
  - `newProjects.startEast`, `newProjects.startNorth`: Y (sağa) ve X (yukarı), metre. Nokta, sayfanın kendi
    koordinat sisteminde (`newProjects.srid`) yazılır (sahibin kararı, 30 Kasım 2026: Y, X; ilk sürüm enlem ve
    boylamdı).
- Proje o sistemde açılırsa nokta olduğu gibi kullanılır. Başka bir sistemde açılırsa nokta geometri çekirdeğinin
  dönüşümüyle o sisteme çevrilir (`kentos_geometry_core::crs::transform`). O ölçekte bir pafta görünür
  (`new_project::start_view_at`).
- Sihirbazda il seçilirse il önce gelir (projeye özel açık seçim).
- Sayfa yüzeyi `AppSetting::NewProjectStart`: CBS programı ve hepsi bir arada program gösterir; Mimari, Harita ve Yol
  göstermez (matris sınaması).

### 5. Proje kaldığı yerde açılır

- Bir projenin son görünümü bu bilgisayarda yeri başına saklanır (`last_views.rs`, `son-gorunumler.json`, son
  dosyaların yanında). Yer, dosyanın yolu ya da bulut projesinin kimliğidir. Görünüm şunu tutar: orta nokta, genişlik,
  yükseklik, dönüş.
- Görünüm, çizim bırakılırken (`proceed`: aç, kapat, sekmeyi kapat, yeni proje, bulut) ve kaydedilince saklanır.
- Açılışta saklı görünüm başlangıç görünümünden önce gelir. Hiç kaydedilmemiş çizimin yeri yoktur, başlangıç
  görünümüyle açılır.
- Proje dosyası değişmez (`.kcad` şeması 257'de donmuş, ADR 9404). Görünüm cihazın geçmişidir, ayar değildir.

### Modüller ve kanallar

| | CBS | Mimari | Harita | Yol | Gerekçe |
|---|---|---|---|---|---|
| §1 Kaydedilen satır | var | yok | yok | yok | veri katmanı ve düzenleme oturumu CBS'nindir |
| §2 Bilgi'nin kaydı panelde | var | var | var | var | kabuğun Bilgi aracı her modülde aynı |
| §2 Öznitelikler en üstte | var | yok | yok | yok | CAD'de çizim önce gelir (geometri, görünüş) |
| §3 Veri satırına yazma | var | yok | yok | yok | veri katmanı CBS'nindir |
| §3 Formun listesi panelde | var | var | var | var | katmanın formu olan her modülde aynı yol |
| §4 Başlangıç ayarı | var | yok | yok | yok | sahibin istediği CBS; CAD çizimi ilin ya da çalışma alanının paftasında açılır |
| §5 Son görünüm | var | var | var | var | her projede aynı beklenti |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, ajan, eklenti | yok (yeni iş yok) | §1, §2 ve §5 arayüzün görünümüdür. §3 aynı komutlarla yazar (`cad.layers.session`'ın satır alması, `cad.entities.set`); kanallar bunları zaten çağırır. §4 masaüstünün tercihidir; Python ve MCP yeni projeyi kendi girdileriyle kurar (il, sistem) |

## Doğrulama

- `data_edits_tests::a_saved_object_stays_on_the_screen_while_the_table_is_read_again`:
  - kayıttan hemen sonra kaydedilen nesne ayrı bir parça olarak çizilir;
  - görünüm hareket hâlindeyken bile tablo yeniden okunur ve yeni satır gelir (41 satır);
  - köprü parçası düşer.
  - Okuma anahtarındaki yazım sayısı kaldırılınca sınama kırmızıdır: okuma gelmez.
- `data_edits_tests::bilgis_row_is_shown_and_written_in_the_inspector`:
  - Bilgi'nin satırı panelde, alanlar en üstte;
  - düzenlenmeyen katmanda düzenleyici yok, nasıl başlanacağı yazılı;
  - düzenlenen katmanda değer satırı alır ve yazar;
  - alınan satırın ikinci değeri hemen yazılır.
- `form_scenes::…::a_list_from_another_layer_is_chosen_in_the_inspector_as_in_the_form`:
  - binanın Mahalle alanı 40 mahallenin adlarıyla seçilir, formun 12'lik sayfasının ötesi de;
  - kod yazılır.
- `wizard::tests::a_cbs_project_opens_where_the_settings_say_unless_a_province_is_chosen`:
  - Kızılay TUREF/TM33'te (487 200; 4 419 500) 1:2 000; TM33 projesinde nokta olduğu gibi, genişlik 1 000 m;
  - TM36 projesinde çevrilmiş: doğu 225 000–238 000 (meridyenin 3,15° batısı, yaklaşık 269 km), kuzey
    4 420–4 430 km (bağımsız yaklaşık hesap);
  - il seçilince il.
- `module_surface_tests`: başlangıç ayarının sayfası CBS'de ve hepsi bir arada programda, öbür modüllerde yok.
- Resim: `ayarlar-yeni-projeler` (iki tema).
- `viewport::tests::a_drawing_opened_again_comes_back_on_the_view_it_was_left_on`; `last_views` birim sınaması (en
  çok 50, en yeni önde, görünüm olmayan saklanmaz).
- Masaüstü takımları: Öznitelikler, Bilgi kartı, formlar, ayarlar, katalog, modül, şerit, geçmiş metni, sihirbaz,
  görünüm alanı, veri katmanları (377 sınama).
- Resim: `arac-ekler-kart` (iki genişlik, iki tema). Bilgi kartı açıkken panel kartın parselini gösterir, Öznitelik
  bilgileri en üstte.

## Kalan

- Gerçek pencerede deneme (sahibin makinesinde).
- §5 bulut projesinde sunucudan açılışta da sınanmalı (bugün dosya yolu sınandı).
