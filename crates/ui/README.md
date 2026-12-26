# kentos-ui

**KentOS UI**: [iced](https://github.com/iced-rs/iced) 0.14 üzerine
kurulu, CAD uygulamaları için bileşen kütüphanesi.

```sh
make showcase                   # vitrin uygulaması: bileşen galerisi (apps/ui-showcase)
make test-desktop               # kütüphane ve vitrin testleri
cargo doc -p kentos-ui --open   # API belgeleri
cargo run -p kentos-ui-showcase -- snapshot ekran.png   # pencere açmadan ekran görüntüsü
```

## Yapı

```
src/                     kentos-ui kütüphanesi
├── attribute/           öznitelik veri modeli (arayüzden bağımsız)
│   ├── value.rs         Value (metin, sayı, evet/hayır, tarih, saat, başvuru), ObjectId
│   ├── field.rs         Field ve FieldKind: tür, birim, zorunluluk, kodlu değer, aralık
│   ├── time.rs          Date, Time, DateTime (harici bağımlılık olmadan)
│   └── text.rs, number.rs  Türkçe arama, sıralama ve sayı yazımı
├── theme/               renk belirteçleri (Tokens), vurgu rengi (Accent), yazı ayarı, hareket, iced teması;
│                        metrics: kontrol yükseklikleri (alan 28, satır içi 22, iletişim düğmesi 32)
├── style/               iced stil fonksiyonları: button, container, text, field
├── icon/                16×16 ızgarada çizilmiş vektör ikon seti
├── label.rs             tip ölçeğine bağlı hazır metin biçimleri
├── snapshot.rs          ekransız görüntü (`snapshot` özelliği)
└── widget/              uygulama çerçevesi
    ├── ribbon/          şerit: sekmeler, gruplar, düğmeler, alanlar
    ├── rulers.rs        cetveller ve kılavuzlar: birimli çizgiler, sürüklenen kılavuzlar
    ├── compass.rs       pusula ve pafta kuzey oku
    ├── compare.rs       karşılaştırma perdesi: iki içerik, sürüklenen ayraç
    ├── app_menu.rs      uygulama menüsü
    ├── dock.rs          yan panel yuvası: açılıp kapanan paneller, sürüklenen kenar
    ├── floating.rs      kayan araç pencereleri: sürükle, yakala, daralt, boyutlandır
    ├── tabs.rs          belge sekmeleri: kapatma, sürükleyerek sıralama, taşma listesi
    ├── docking.rs       sekmeli yuva: alanlar, yığınlar, sürükle-bırak, yüzen paneller
    ├── viewports.rs     görünüm alanları: 1–4 görünüm, etkin görünüm, büyütme, bölme
    ├── number.rs        sayı girişi: birim, ifade, sürükleme (verniyerli); vektör, açı ve kadran
    ├── input_field.rs   çerçeveli metin alanı: ikon ya da etiket, birim, temizle, eylem; hücre türü
    ├── scrub.rs         sürükleyerek değer değiştirme tutamağı ve verniyer ölçeği
    ├── hover_edge.rs    üzerine gelince ince kenar (şeridin bölünmüş düğmesi)
    ├── color.rs         renk seçici (HSV, onaltılık, saydamlık)
    ├── switch.rs, radio.rs  anahtar ve radyo grubu
    ├── range.rs         çift uçlu aralık kaydırıcısı, isteğe bağlı histogramla
    ├── chips.rs         etiket girişi: Enter/virgülle ekleme, öneri tamamlama
    ├── form.rs          form düzeni: etiket sütunu, bölümler, yardım ve hata
    ├── toast.rs         bildirimler: önem düzeyi, eylem, üst üste dizilme, süre
    ├── progress.rs      ilerleme çubuğu, dönen gösterge, iptal edilebilen görev listesi
    ├── notice.rs        uyarı şeridi, boş ve hata durumları
    ├── wizard.rs        adımlı sihirbaz: adım göstergesi, seçenek satırları
    ├── properties.rs    solunda bölüm listesi olan özellikler penceresi
    ├── severity.rs      geri bildirimin önem düzeyleri (bilgi, başarı, uyarı, hata)
    ├── sash.rs          boyutlandırma tutamağı (sürükle, çift tıkla sıfırla)
    ├── table.rs         veri tablosu: sıralama, çoklu seçim, yatay kaydırma, sanal satırlar
    ├── tree_view.rs     ağaç tablo: üç durumlu onay kutusu, sürükleyerek taşıma, adlandırma
    ├── virtual_list.rs  sanal liste: yalnızca görünen satırları kurar
    ├── context_menu.rs  sağ tık menüsü ve menü düğmesi: alt menü, kısayol, klavye, açık kalan
    │                    işaret satırları (art arda işaretlenen liste)
    ├── inspector.rs     nesne inceleyici: nesne başlığı, arama, kategoriler, yalnız değişenler,
    │                    çoklu seçimde “Çeşitli”, özel satırlar, sürüklenen ad sütunu, sağ tık, yardım
    ├── legend.rs        lejant: nokta, çizgi, alan simgeleri, bölümler
    ├── material.rs      malzeme: görünüş (renk, pürüzlülük, metaliklik, desen), küre ve karo önizlemesi
    ├── material_browser.rs  malzeme tarayıcısı: arama, kategoriler, küre/karo, ayrıntı (görüntüleyici)
    ├── mesh.rs          hafif 3B ağ ve yapı taşları; döndürülebilir, ölçülü tuval önizlemesi
    ├── object_browser.rs    3B nesne tarayıcısı: LOD süzgeci, ölçüler, döner önizleme (görüntüleyici)
    ├── floor_picker.rs  kat seçici: kesit gibi katlar, zemin çizgisi, kotlar, kat rengi
    ├── stat_card.rs     gösterge kartı: değer, anlamına göre renkli değişim, eğilim çizgisi
    ├── assets.rs        varlık tarayıcısı: aranabilir, kategorili ızgara ya da liste
    ├── mini_toolbar.rs  seçimin üstünde beliren, uzaklaştıkça soluklaşan araç çubuğu
    ├── radial.rs        dairesel menü: yöne göre seçim, basılı tutup bırakma
    ├── date_picker.rs   tarih, tarih-saat ve saat seçicileri (açılır takvim)
    ├── select.rs        aranabilir, açılır seçim kutusu
    ├── toolbar.rs       araç çubuğu: arama, eylemler, anahtarlar
    ├── segmented.rs     parçalı seçim: ikonlu, yalnız ikon, sıkışık, vurgulu, seçimsiz
    ├── property_grid.rs salt okunur özellik ızgarası
    ├── command_line.rs  komut kutusu: geçmiş, istem, otomatik tamamlama
    ├── python/          JetBrains Mono editör, renklendirilmiş REPL, girinti ve geçmiş
    ├── ai/              konuşma, prompt, karakter akışı, düşünme özeti, soru ve araç kartları
    ├── status_bar.rs    durum çubuğu: menülü göstergeler ve anahtarlar
    ├── dialog.rs        iletişim kutusu, onay kutusu, kısayol listesi
    └── navigation_bar.rs, overlay.rs, tip.rs

assets/fonts/            gömülü yazı tipleri ve lisansları (SIL Open Font License)

../../apps/ui-showcase/  kütüphanenin vitrin uygulaması: bileşen galerisi (paket kentos-ui-showcase)
├── app.rs               durum ve güncelleme mantığı
├── message.rs           mesajlar, sekmeler, menü komutları
├── command.rs           komut kataloğu ve yazılanın çözümlenmesi
├── gallery.rs           galeri sayfaları ve örneklerin durumu
├── settings.rs          kalıcı ayarlar: tema, vurgu ve yazı (~/.config/kentos-cad/ayarlar)
├── snapshot.rs          `snapshot` alt komutu
└── view/                bileşenlerin yerleşimi
    └── gallery/         bileşen kataloğu
```

Vitrindeki **Galeri** sekmesi kütüphanenin kataloğudur: renkler, yazı, ikonlar,
düğmeler, veri bileşenleri, çerçeve, yerleşim, girdiler, geri bildirim,
Python, AI Surface, öznitelikler, kitaplıklar ve yapı; her biri canlı örneği, modül yolu ve
kullanım koduyla.

## Python editörü ve REPL

**Galeri → Python** gerçek, kalıcı bir `python3` oturumunu gösterir. Editör ve
REPL aynı değişkenleri kullanır; Geometri, Veri, Hata ve Uzun işlem örnekleri
çalıştırılabilir. Durdur, süreci kapatır; sonraki çalıştırmada yeni oturum açılır.

```rust,ignore
use kentos_ui::widget::python::{EditorState, PythonEditor, PythonRepl, ReplState};

PythonEditor::new(&editor.content, Message::Edit)
    .title("analysis.py")
    .modified(editor.modified())
    .revision(editor.revision())
    .on_run(Message::Run)
    .on_undo(Message::Undo)
    .on_redo(Message::Redo);

PythonRepl::new(&repl, Message::Repl).height(320);
```

- `EditorState::perform` akıllı dört boşluklu girinti, seçili satırların Tab /
  Shift+Tab ile girintilenmesi, UTF-8 imleçleri ve geri alma/yinelemeyi yönetir.
- Sözdizimi renklendirme çok satırlı dizeleri, f-string ifadelerini, dekoratörleri,
  tanımları, sayıları ve yorumları kapsar. Uzun satırlar yatay kaydırılır;
  satır numaraları dikey kaydırma ve klavyeyle imleci takip eder.
- Kod ve REPL her zaman gömülü **JetBrains Mono** kullanır. Uygulama başlangıcında
  `typography::load()` çağrılır; `fonts` özelliği kapalıysa aileyi uygulama yükler.
- `ReplState::update` bir `Request` döndürür. Çalıştırıcı uygulamaya aittir;
  `append(request.id, …)` akış çıktısını, `finish(request.id, result)` sonucu işler.
  Durdurulmuş çalıştırmaların geç çıktıları yok sayılır. Editörden betik çalıştırma
  REPL'deki taslağı korur. Geçmiş 200 komut, çıktı 400 girdiyle sınırlıdır.
- F5 / Ctrl+Enter betiği çalıştırır. REPL'de Enter çalıştırır, Shift+Enter satır
  açar, ↑↓ geçmişi getirir. Ctrl+Z / Ctrl+Shift+Z geri alma/yinelemedir.

**IntelliSense:** `PythonEditor::completions(&editor.completion, Message::Complete)`
imleç altında öneri listesini açar. `EditorState::complete(event)` seçimi/yerine
eklemeyi yönetir; tek geri alma adımıyla eski kod ve imleç geri gelir. Ctrl+Space
açıkça ister, ↑↓ seçer, Tab / Enter tamamlar, Esc kapatır. Listede fonksiyon,
metot, parametre, sınıf, modül, paket, değişken, özellik, anahtar ve sabit için
ayrı vektör ikonları; imza, kısa doküman ve soluk satır içi önizleme bulunur.

Kütüphane anahtar/builtin ve kaynak tanımları için yerel öneri verir.
`completion.request` bir `CompletionRequest` taşır; uygulama sonuçları
`completion.receive(request.generation, items)` ile besler. Showcase bunu Python
AST analizi ve canlı namespace ile yapar: `import`, `from … import`, takma ad,
kurulu paket/modüller, literal türler, sınıf üyeleri ve çağrının isimli parametreleri
tamamlanır. Örneğin `points.ap` → `points.append`, `from pathlib import Po` →
`PosixPath`. Üye sorgusu property getter'larını çalıştırmaz. Kaynak/cursor değiştiğinde
eski öneriler uygulanmaz. Bu standart kütüphane sağlayıcısı karmaşık dinamik
dönüş türlerini ve proje içindeki göreli importları çıkarmaz; uygulama aynı API'ye
bir dil sunucusu bağlayabilir.

Showcase standart Python kütüphanesini kullanır; `input()` için hata gösterir.
Bu sayfanın çalıştırıcısı çizim belgesine veya `kentos.cad` SDK'sına bağlanmaz.

## AI Surface

**Galeri → AI Surface** metin akışı, kullanıcı sorusu, araç onayı ve hata
senaryolarını çalıştırır. Gönder, Durdur, Yeniden dene, geri bildirim, ekler ve
soru yanıtları etkileşimlidir. Bu sayfa yerel örnek veriler kullanır; uzak bir
AI sağlayıcısına istek göndermez.

| Bileşen | Kullanım |
| --- | --- |
| `AiConversation` | Başlık, konuşma geçmişi, boş durum önerileri ve prompt alanı |
| `AiMessage` | Kullanıcı / asistan / sistem mesajı, kaynaklar, kullanım bilgisi ve geri bildirim |
| `AiPrompt` | Çok satırlı prompt, ekler, model etiketi, Gönder / Durdur |
| `AiContent` | Başlıklar, vurgu, liste, alıntı, tablo, bağlantı ve kod blokları |
| `AiStream` | Büyüyen UTF-8 metnin yumuşak karakter akışı ve ışıklı yazım imleci |
| `AiActivity` | Etkinlik sırasında dönen ışık parçacıkları, dururken yıldız simgesi |
| `AiThinking` | Açılır düşünme özeti / işlem ilerlemesi ve süre |
| `AiToolCall` | Araç durumu, açılır girdi/çıktı, açık onay / red eylemleri |
| `AiQuestion` | Tekli / çoklu seçim, açıklamalar, öneri, serbest yanıt ve isteğe bağlı atlama |

```rust,ignore
use kentos_ui::widget::ai::{AiAction, AiConversation, Conversation};

AiConversation::new(&conversation, Message::Ai)
    .title("KentOS Asistan")
    .model("Çizim asistanı")
    .output_id("ai-output")
    .height(560);

// update: sağlayıcı ve işletim sistemi işleri uygulamaya aittir.
if let Some(AiAction::Send(request)) = conversation.update(event) {
    // Modelin yanıt parçaları geldikçe:
    conversation.append(request.id, "Yanıtın ilk parçası");
    // Tamamlanınca conversation.finish(request.id, usage).
}
```

`Conversation::thought`, `tool`, `ask`, `append`, `finish` ve `fail` aynı istek
kimliğini kullanır. İptal edilmiş istekler yeni yanıtı değiştiremez. Bekleyen
soru veya araç onayı açık kullanıcı eylemi gerektirir; önerilen seçenek otomatik
gönderilmez. `AiAction::Answer` ve `ToolApproval` uygulamanın akışı sürdürmesini
sağlar. Hata/durdurma kısmi yanıtı ve sonraki prompt taslağını korur.

Düşünme kartına sağlayıcının gösterilebilir özeti veya gözlemlenen işlem
ilerlemesi verilir. `AiContent` belirtilen Markdown alt kümesini çizer; desteklenmeyen
işaretler metin olarak görünür. Python kod blokları aynı JetBrains Mono
renklendiriciyi kullanır. Kopyalama, bağlantı açma, ek seçme ve araç çalıştırma
`AiAction` ile uygulamaya devredilir.

Enter prompt'u gönderir; Shift+Enter yeni satır açar. Çalışırken sonraki mesaj
yazılabilir. Görünüm, karakterler ekrana geldikçe akışın sonunu izler.
Kullanıcı geçmişe kaydırınca `following()` false olur ve okuduğu konum korunur;
alta dönünce izleme sürer. Yerleşim değişiklikleri kullanıcı kaydırması sayılmaz. Konuşma 100 mesaj,
yanıt 512 KiB, bir yanıttaki araçlar 32 ve sorular 16 ile sınırlıdır.

Animasyonlar Iced'in yerel çizimi ve wgpu üzerinde yuvarlatılmış şekiller,
gradyanlar ve gölgeler kullanır: odak halesi, hareketli ışık izi, sonuç geçişi,
parçacık yörüngesi, karakter akışı ve yumuşak açılır kartlar. Dekorasyon için
uygulama zamanlayıcısı gerekmez. Yalnız görünür, etkin bileşenler kare ister;
`motion::set_reduced(true)` geçişleri tamamlar ve sürekli hareketi durdurur.
Renkler dört temaya, boyutlar uygulamanın yazı ölçeğine uyar.
Akış bitince aynı rich-text bileşeni ve genişliği korunur; son paragraf
başka bir bileşene dönüşmez. Köşe dolguları, ışık izleri ve tablo satırları
`shape` ayarındaki yarıçaplara uyar.
`widget::Responsive` aynı ölçülerdeki animasyon yerleşimlerinde kurulu çocuğu
korur; AI sahnesi ve prompt düğmeleri yeniden yerleşirken soluklaşmaz.

```sh
cargo run -p kentos-ui-showcase -- snapshot python.png --sayfa python --boyut 1440x1050
cargo run -p kentos-ui-showcase -- snapshot ai.png --sayfa ai --boyut 1440x1050
cargo test -p kentos-ui -p kentos-ui-showcase --offline
cargo clippy -p kentos-ui -p kentos-ui-showcase --all-targets --offline -- -D warnings
```

## Veri

### Sanal tablo, ağaç ve liste

On binlerce satırlı tablolar ve ağaçlar yalnızca görünen satırlarını kurar,
çizer ve olaylara bağlar; satırlar eşit yükseklikte olduğundan kaydırma hep
akıcıdır.

- **Sanal tablo.** `Table::virtualized(sayı, |i| satır)` satırı sıra
  numarasından ister; başlık, sütun hizası ve satır stilleri sıradan
  tabloyla aynıdır. `reveal(Some(i))` satırı bir kez görünür yapar (ör.
  çizimde seçilen öğenin satırı), kullanıcının kaydırmasını geri almaz.
  Galerinin 100.000 kayıtlık örneği böyle kurulur.
- **Sanal ağaç.** `TreeView::virtualized(sayı, |i| (derinlik, düğüm))` açık
  düğümlerin düzleştirilmiş sırasından yalnızca görünenleri kurar.
- **Sanal liste.** `VirtualList` aynı işi herhangi bir satırla yapar:
  tekerlek, sürüklenen ince kaydırma çubuğu ve `reveal`.

```rust
Table::new(columns)
    .virtualized(self.records.len(), |index| {
        table::Row::new(self.cells(index))
            .selected(self.selection.contains(&index))
            .on_press(Message::RowPressed(index))
    })
    .reveal(self.primary)
```

### Ağaçta taşıma, adlandırma ve satır düğmeleri

- **Sürükleyerek taşıma.** Kimliği (`Node::id`) olan düğümler sürüklenir:
  satırın üst yarısı önüne, alt yarısı ardına, klasörün (`Node::folder`)
  ortası içine bırakır; yer çizgiyle ya da çerçeveyle gösterilir. Düğüm
  altındakilerle birlikte taşınır, kendi altına bırakılamaz; Esc vazgeçer.
  `on_move(kaynak, hedef, yer)` bildirir, uygulama taşımayı reddedebilir.
- **Yerinde adlandırma.** `Node::editor` adın yerine `tree_view::rename`
  kutusunu koyar; uygulama kutuyu `tree_view::RENAME` kimliğiyle odaklar.
  Enter ve kutunun dışına tıklamak kaydeder, Esc vazgeçer; düzenlenen satır
  sürüklenmez, kutuda fareyle metin seçilir.
- **Satır düğmeleri.** `Node::toggle` adın sağına göz, kilit ya da
  seçilebilirlik düğmesi ekler (`Toggle::visible`, `locked`, `selectable`);
  kapalı düğmenin ikonu sönüktür.

```rust
TreeView::new([tree_view::Column::new("Katman").width(Fill)])
    .on_move(Message::TreeMoved)
    .push(
        Node::new("Mimari")
            .id(group_key)
            .folder()
            .expanded(open, Message::GroupToggled(0))
            .push(
                Node::new("Duvarlar")
                    .id(layer_key)
                    .toggle(Toggle::locked(locked, Message::LayerLocked(0)))
                    .toggle(Toggle::selectable(selectable, Message::LayerSelectable(0))),
            ),
    )

// F2: ad yerinde düzenlenir.
node.editor(tree_view::rename(
    &name,
    Message::RenameInput,
    Message::RenameSubmitted,
    Message::RenameCancelled,
))
```

### Lejant ve varlık tarayıcısı

- **Lejant.** `Legend` katmanların simgelerini (nokta, çizgi, alan, renk
  kutusu, ikon), adlarını ve sayılarını sıralar; bölüm başlıkları ve
  girintili alt satırlar vardır.
  Satıra tıklanabilir (ör. katmanı gizle), gizli satırlar sönüktür; başlığa
  tıklamak lejantı daraltır. `legend::frame` çizim üstü için yarı saydam
  kutudur.
- **Varlık tarayıcısı.** `AssetBrowser` sembol, blok ve malzeme kitaplıkları
  içindir: arama Türkçe harf ayırmaz, kategoriler öğelerden çıkarılır,
  ızgara ile liste arasında geçilir. Tıklamak seçer, çift tıklamak kullanır.
  Önizlemeler uygulamanındır (ikon, tuval, resim).

```rust
Legend::new()
    .title("Lejant")
    .section("Mimari")
    .item(Symbol::line(wall_color, 2.0), "Duvarlar")
    .detail("128")
    .on_press(Message::LayerToggled(3))

AssetBrowser::new(assets, self.selected, Message::AssetSelected)
    .on_activate(Message::AssetInserted)
    .search(&self.query, Message::AssetSearch)
    .category(self.category.as_deref(), Message::AssetCategory)
    .view(self.view, Message::AssetView)
```

## Kayan araç pencereleri

Ölçüm, koordinata git ve katman stili çizim üstünde kayan küçük
pencerelerdir; arkadaki işi kilitlemezler. Ölçüm sürerken çizime tıklanır,
stil değişiklikleri çizime anında yansır.

- **Sürükle ve yakala.** Pencere başlığından sürüklenir. Alanın kenarlarına
  ve öbür pencerelere yaklaşınca yakalanır: kenarlardan 8 piksel içeride durur,
  komşusuyla hizalanır ya da 8 piksel arayla yanına oturur. Yakalanan kenarı,
  model alanındaki nesne yakalamasının sarısıyla noktalı bir kılavuz gösterir.
  Ctrl basılıyken yakalama olmaz.
- **Öne gelme.** Tıklanan pencere öne gelir; öndeki pencerenin başlığının
  üstünde, şeritteki seçili sekmede olduğu gibi vurgu çizgisi bulunur.
- **Daraltma.** Başlığa çift tıklamak ya da ˄ düğmesi pencereyi başlığına
  daraltır; başlık yerinde kalır. Başlıktaki bilgi (ölçümde toplam uzunluk)
  daraltılmışken de okunur.
- **Boyutlandırma.** İzin verilen pencereler kenarlarından ve köşelerinden
  boyutlandırılır; sağ alt köşedeki noktalar bunu belli eder. Yalnızca yatay
  kenar sürüklenirse yükseklik içeriğe göre kalır.
- **Kenara tutunma.** Konum pencerenin yakın olduğu kenarlara göre saklanır:
  sağ alta bırakılan pencere, yuvanın alanları genişleyince ya da tablo
  açılınca sağ alt köşeyle birlikte kayar.

```rust
use kentos_ui::widget::floating::{self, Floating, Placement, ToolWindow, Windows};

// Durum: açık pencereler, konumları ve sıraları.
self.windows.open(Pane::Measure, Placement::top_left(8.0, 8.0));

Floating::new(drawing, &self.windows, Message::Window, |pane| match pane {
    Pane::Measure => ToolWindow::new("Ölçüm", self.measure_body())
        .icon(Icon::Measure)
        .meta(total)          // daraltılmışken de görünür
        .resizable(),
    Pane::GoTo => ToolWindow::new("Koordinata git", self.go_to_body()),
})

// update: sürükleme, boyutlandırma, öne gelme, daraltma ve kapatma
Message::Window(event) => self.windows.update(event),
```

## Seçim çubuğu ve dairesel menü

- **Mini araç çubuğu.** `MiniToolbar` içeriği (ör. model alanı) sarar ve
  seçimin ekrandaki kutusunun üst ortasında küçük bir çubuk gösterir; üstte
  yer yoksa altına geçer, alanın kenarlarından taşmaz, seçim görünür alanın
  dışındaysa gizlenir. İmleç uzaklaştıkça soluklaşır ve
  çizimi kapatmaz, yaklaşınca belirginleşir. Düğmenin adı ve kısayolu
  çubuğun seçimden uzak yanında yazar; açık ayarlar (`active`) vurgulu,
  yıkıcı işler (`danger`) kırmızıdır. Çubuğun altına tıklanmaz.
- **Dairesel menü.** `RadialMenu` içeriği sarar ve imlecin yerinde en çok
  sekiz komutu çevrede, tepeden saat yönünde dizer: yönler hep aynıdır, kas hafızası
  oluşur. İmleci bir yöne kaydırmak o komutu seçer, tıklamak çalıştırır.
  Menüyü açan tuş (`hold`) ya da fare basılı tutulup bir yöne çekilerek
  bırakılırsa komut hemen çalışır; kısa basış menüyü açık bırakır. Ortaya
  tıklamak, sağ tık ya da Esc kapatır; kenara yakın açılan menü içeri
  kaydırılır.
- **Hareket.** Çubuğun belirmesi ve menünün açılması kısa geçişlerdir;
  `theme::motion::set_reduced(true)` geçişleri kapatır (hareketi azaltmak
  isteyen kullanıcılar ve ekransız görüntü için).

```rust
let drawing = MiniToolbar::new(drawing, self.selection_bounds())
    .button(Icon::Target, "Seçime yakınlaştır", Message::FocusSelection)
    .button(Icon::Lock, "Katmanı kilitle", Message::LayerLocked(layer))
    .active(locked)
    .separator()
    .button(Icon::Eraser, "Sil", can_delete.then_some(Message::Delete))
    .shortcut("Delete")
    .danger();

RadialMenu::new(drawing, self.radial_open, Message::RadialClosed)
    .hold(keyboard::Key::Named(key::Named::Space))
    .item(Icon::Select, "Seç", Message::ToolSelected(Tool::Select))
    .item(Icon::Line, "Çizgi", Message::ToolSelected(Tool::Line))
```

## Yerleşim

### Karşılaştırma perdesi

`Compare` iki içeriği üst üste koyar; aradaki perde birinin solunu (üstünü),
öbürünün sağını (altını) gösterir. İki seçenek, iki tarih ya da iki
çizim stili aynı yerde karşılaştırılır.

- Perde tutamağından ya da çizgisinden sürüklenir, çift tıklamak ortaya
  alır; `vertical()` yatay perde (üst ve alt) kurar. Köşelerde iki yanın adı
  yazar.
- Fare olayları imlecin olduğu yana gider; bir yanda başlayan sürükleme
  (ör. çizimi kaydırmak) perdeyi geçse de o yanda sürer. İki içerik aynı
  görünümü paylaşırsa biri kaydırılınca öbürü de kayar.

```rust
Compare::new(self.plan(Before), self.plan(After), self.split, Message::Split)
    .labels("Önce", "Sonra")
```

### Cetveller, kılavuzlar ve pusula

- **Cetveller.** `Rulers` içeriğin üstünde ve solunda birimli cetveller
  çizer; yakınlaştıkça aralıklar 1, 2, 5 × 10ⁿ adımlarla sıklaşır, etiketler
  hiç çakışmaz. İmlecin yeri iki cetvelde de işaretlenir. Birimle içerik
  arasındaki dönüşüm uygulamanındır (`Transform`: sıfır noktası, birim başına
  piksel, isteğe bağlı yukarı doğru y).
- **Kılavuzlar.** Üst cetvelden aşağı sürüklemek yatay, sol cetvelden sağa
  sürüklemek dikey kılavuz çıkarır. Kılavuz sürüklenerek taşınır, cetvele
  geri bırakılınca silinir; Shift küçük çizgilere oturtur, Esc vazgeçer.
  Sürüklerken değer imlecin yanında yazar. Kılavuzlar birim cinsinden
  saklanır (`Guides`); görünüm değişince yerlerinde kalır.
- **Pusula.** `Compass` görünüm döndükçe kuzeyi gösterir, harf hep dik kalır;
  tıklanınca `on_press` (ör. kuzeye döndür) gönderir. `plain()` zeminsiz,
  klasik pafta kuzey okudur.

```rust
Rulers::new(desk, Transform::new(paper_origin, pixels_per_mm))
    .unit("mm")
    .guides(&sheet.guides, Message::SheetGuide)

// update
Message::SheetGuide(event) => sheet.guides.update(event),
```

### Belge sekmeleri

`Tabs`, aynı alanı paylaşan içerikler içindir: açık çizimler, model ve düzen
görünümleri.

- **Etkin sekme içeriğe bağlanır.** İçerikle aynı zemindedir, kenarında vurgu
  çizgisi taşır; şeridin kenar çizgisi etkin sekmenin altında kesilir.
  `.content(..)` bağlanılan içeriğin rengini verir (ör. çizim zemini).
- **Kapatma.** × düğmesi etkin sekmede ve üzerine gelinen sekmede görünür;
  orta tık da kapatır. Kaydedilmemiş sekmede (`.dirty(true)`) yerinde bir nokta
  durur. Kapatılamayan sekmeler `.closable(false)` ile verilir.
- **Sıralama.** Sekmeler sürüklenerek sıralanır; bırakılacağı yer vurgu
  renginde bir çizgiyle gösterilir. `on_reorder(from, to)` şu sırayı verir:
  `tabs.insert(to, tabs.remove(from))`.
- **Taşma.** Sekmeler sığmayınca önce eşit ölçüde daralır, etkin sekme okunur
  kalır. Okunur genişliğin altına inmeleri gerekirse sığmayanlar sağdaki
  listeye taşar; etkin sekme her zaman görünür, şerit yalnızca etkin sekme
  dışarıda kalınca kayar. Uzun başlıkların sonu solar.
- **Altta şerit.** `.bottom()` şeridi içeriğin altına asar (Model ve Düzen
  sekmeleri gibi).

```rust
use kentos_ui::widget::{Tab, Tabs};

Tabs::new(
    self.drawings.iter().map(|d| Tab::new(&d.name).icon(Icon::Document).dirty(d.dirty)),
    self.current,
    Message::DrawingSelected,
)
.on_close(Message::DrawingClosed)
.on_reorder(Message::DrawingMoved)
.on_new(Message::DrawingAdded)
```

### Sekmeli yuva

`DockSpace`, panelleri ortadaki içeriğin (çizim, belgeler) kenarlarına
yerleştirir. Yan alanlar tam yüksekliktedir, alt alan ortanın altındadır.
Her alan yığınlardan oluşur; yığın aynı yeri sekmelerle paylaşan
panellerdir.

- **Sürükle ve bırak.** Sekme sürüklenince bırakılacağı yer vurgu rengiyle
  gösterilir, imlecin yanında sekmenin başlığı taşınır. Başka yığının sekme
  şeridine bırakılan panel o yığına, işaretlenen sıraya katılır; gövdenin
  ortasına bırakılan sona katılır. Gövdenin kenarına bırakılan yığını böler.
  Ortanın kenarlarına bırakılan o kenarın alanına yeni yığın olur (alan boşsa
  açılır); ortanın içine bırakılan yüzen pencere olur. Esc sürüklemeyi bırakır.
- **Boyutlandırma.** Alanların ortaya bakan kenarı ve yığınlar arasındaki
  çizgi sürüklenir; orta en az kendi payı kadar kalır.
- **Daraltma ve menü.** Yan alanlardaki ve yüzen yığınlar ⌃ düğmesiyle ya da
  başlığa çift tıkla başlıklarına daralır. ⋯ menüsü yığındaki panelleri
  listeler, paneli yüzdürür ya da yuvaya geri koyar, kapatır. Yer daralınca
  arkadaki sekmelerin yalnızca ikonu kalır.
- **Yüzen pencereler.** Başlığından taşınır, sağ ve alt kenarından
  boyutlandırılır; tıklanan öne gelir.
- **Tembel gövdeler.** `Pane::new(başlık, || gövde)`: gövde yalnızca panel
  görünürken kurulur. Arkaya geçen panelin durumu (kaydırma, açık düğümler)
  saklanır, sekmesi öne gelince geri gelir.
- **Durum uygulamanındır.** `Docks` yerleşimi tutar; bileşen değişiklikleri
  `docking::Event` olarak bildirir, `Docks::update` uygular. Kapanan panel
  yeniden açılınca aynı kenara döner. Yerleşim tek satırlık metne yazılıp
  okunur (`Docks::save`, `Docks::load`).

```rust
use kentos_ui::widget::docking::{DockSpace, Docks, Pane, Side};

let mut docks = Docks::new();
docks.dock(Panel::Layers, Side::Right);
docks.split(Panel::Properties, Side::Right);
docks.dock(Panel::Table, Side::Bottom);

DockSpace::new(drawing, &self.docks, Message::Dock, |panel| match panel {
    Panel::Layers => Pane::new("Katmanlar", || self.layers())
        .icon(Icon::Layers)
        .actions(self.layer_actions()),
    Panel::Properties => Pane::new("Özellikler", || self.inspector()).scrollable(),
    Panel::Table => Pane::new("Öznitelik tablosu", || self.table()),
})

// update
Message::Dock(event) => self.docks.update(event),

// saklama: "sol 260: ; sag 300: katmanlar* @1.00 / ozellikler* @1.00; alt 220: tablo* @1.00"
let text = self.docks.save(|panel| panel.key().to_owned());
let docks = Docks::load(&text, Panel::parse);
```

### Görünüm alanları

`Viewports` aynı modeli birden çok görünümde gösterir.

- **Düzen.** Tek, iki (yan yana ya da alt alta), üç (solda büyük) ya da dört
  görünüm; `viewports::arrangements` düzen seçicisidir.
- **Etkin görünüm.** Görünüme tıklamak onu etkin yapar; etkin görünüm vurgu
  renginde çerçevelenir ve uygulama komutları ona uygular.
- **Başlık.** Sol üstteki menüler uygulamanındır (`View::menu`: bakış yönü,
  görsel stil); içeriğin üstünde okunur kalan küçük etiketlerdir. ⤢ ya da
  başlığa çift tık görünümü büyütür, yeniden basınca düzene dönülür.
- **Bölme.** Görünümler arasındaki çizgiler sürüklenir; oranlar `Views`'ta
  saklanır.

```rust
use kentos_ui::widget::viewports::{self, View, Viewports, Views};

Viewports::new(&self.views, Message::Views, |index| {
    View::new(self.scene(index))
        .menu(camera.label(), move || camera_menu(index))
        .menu(style.label(), move || style_menu(index))
})

// update
Message::Views(event) => self.views.update(event),
```

## Girdiler

### Sayı girişi

`NumberInput` birimli bir değer alır; değer uygulamada temel birimde durur,
düzenlenen metni bileşen kendi tutar.

- **Düzenleme.** Alana tıklayınca değer seçili düzenlenir. Enter ya da alandan
  çıkmak onaylar, Esc vazgeçer; ↑ ↓ adım kadar (Shift ×10) değiştirir.
- **İfadeler.** Dört işlem ve parantez (`(3+4)/2`), Türkçe sayılar (1.234,5),
  başka birimde yazılan sayılar (`1 m + 20 cm`, `250mm`) ve bitişik birimler
  (`30°15'20"`, `1 m 20 cm`) kabul edilir. Birimsiz sayı alanın birimindedir.
  Hatalı ifadede kenar kırmızıdır; hatalıyken alandan çıkılırsa değer
  değişmez. `number::evaluate` aynı çözümleyiciyi dışarıya açar.
- **Sürükleme.** Öndeki etiket (X, Y, G…) basılıp yana sürüklenince değer
  piksel başına bir adım değişir; Shift ince, Ctrl kaba ayardır. Alana basıp
  sürüklemek de aynıdır; sürüklemeden bırakmak alanı düzenler.
- **Birimler.** `units::LENGTH` (m; cm, mm, km), `units::MILLIMETRE`,
  `units::ANGLE` (°; ', ", rad, grad), `units::PERCENT`; uygulama kendi
  birimlerini `Unit::new("ft", 0.3048)` ile verir.
- **Vektör ve açı.** `number::vector` iki ya da üç bileşeni eksen renkli
  etiketlerle yan yana dizer. `number::angle` kadran ve derece alanıdır;
  `Dial` CAD'deki gibi doğudan saat yönünün tersine ya da (`.bearing()`)
  pusuladaki gibi kuzeyden saat yönüne ölçer, Shift 15°'lik adımlara oturtur.

```rust
use kentos_ui::widget::NumberInput;
use kentos_ui::widget::number::{self, units};

NumberInput::new(self.width, Message::WidthChanged)
    .label("G")
    .units(units::LENGTH)
    .range(0.0..=10_000.0)
    .step(0.1)

number::vector(self.position, Message::Moved, units::LENGTH, 0.01, &theme)
number::angle(self.rotation, Message::Rotated)
```

### Renk seçici

`ColorPicker` alanın altında açılan panelde rengi seçtirir: doygunluk ve
parlaklık düzlemi, ton şeridi, isteğe bağlı saydamlık şeridi, onaltılık giriş
(#RGB, #RRGGBB, #RRGGBBAA), hazır renkler ve uygulamanın verdiği son
kullanılanlar. Panel açıldığındaki renk yanda durur; tıklamak geri döndürür.

```rust
use kentos_ui::widget::ColorPicker;

ColorPicker::new(layer.color, Message::ColorChanged).alpha()
```

### Temel kontroller ve form

- **Anahtar.** `Switch` hemen uygulanan açık/kapalı ayarlar içindir; düğme
  yeni konumuna kayar, etiket de tıklanır.
- **Radyo grubu.** `RadioGroup` birbirini dışlayan seçenekleri açıklamalarıyla
  dizer; seçilemeyen seçenek sönüktür, kısa seçenekler yan yana durur.
- **Aralık kaydırıcısı.** `RangeSlider` iki tutamakla alt ve üst sınırı
  seçer; aradaki parça sürüklenince aralık bütün olarak kayar. İsteğe bağlı
  histogram verinin dağılımını gösterir (`range::histogram` sayar), seçili
  aralıktaki çubuklar vurgu rengindedir.
- **Etiket girişi.** `ChipInput` yazılanı Enter ya da virgülle etikete
  çevirir, aynısını ikinci kez eklemez (Türkçe harf ayırmadan); boş alanda
  Backspace son etiketi siler, Tab öneriyi tamamlar.
- **Form.** `Form` etiketleri aynı genişlikte bir sütunda alanın ilk
  satırına hizalar; bölüm başlıkları, zorunlu alan yıldızı, yardım ve hata
  satırları vardır.

```rust
Form::new()
    .section("Pafta")
    .field("Ad", name_input).required()
    .help("Antet kutusunda ve sekmede görünür.")
    .error(self.name_error())
    .field("Kâğıt", RadioGroup::new(self.paper, Message::Paper)
        .option(Paper::A4, "A4", "").option(Paper::A3, "A3", "").horizontal())
    .row(Switch::new(self.title_block, Message::TitleBlock).label("Antet kutusunu göster"))

RangeSlider::new(0.0..=48.0, self.areas, Message::AreaRange)
    .histogram(&range::histogram(values, 0.0..=48.0, 24))
```

## Geri bildirim

- **Bildirimler.** Pencerenin sağ alt köşesinde, durum çubuğunun hemen
  üstünde üst üste dizilir; en yenisi köşeye en yakındır. Bütün pencereye
  bağlı olduğu için sekme değişince yer değiştirmez ve çizim alanına girmez. İkonun ve
  alttaki kalan süre çizgisinin rengi önem düzeyidir: bilgi, başarı, uyarı,
  hata. Bilgi ve başarı 5, uyarı 8 saniyede kapanır; eylemli bildirim ("Geri
  al") en az 8 saniye durur, hata kendiliğinden kapanmaz. İmleç üzerindeyken
  süre durur. En fazla üç bildirim görünür; eskiler "2 bildirim daha" olarak
  sayılır ve hepsi birden kapatılır. Aynı bildirim yinelenirse yenisi
  eklenmez, sayısı (×2) artar.
- **İlerleme.** İnce ilerleme çubuğu oranı bilinen işte dolar, bilinmeyende
  üzerinde bir parça kayar; rengi işin durumunu söyler. Dönen gösterge
  çember üzerinde sekiz noktadır. Görev listesi arka plandaki işleri
  durumlarıyla sıralar (sürüyor, sırada, bitti, başarısız, iptal edildi):
  süren ve sıradaki iş durdurulur, başarısız iş yeniden denenir, biten iş
  listeden kaldırılır.
- **Onay kutusu.** Başlık soru olarak yazılır, onay düğmesi işin adını taşır
  ("Tümünü sil"); yıkıcı işte kırmızıdır. Enter onaylar, Esc vazgeçer.
- **Uyarı şeridi.** Bir alanın üstünde süren bir durumu anlatır; bildirimden
  farkı kapatılana ya da durum değişene kadar yerinde kalmasıdır.
- **Boş ve hata durumları.** İçeriği olmayan alanın ortasında ne olduğu ve ne
  yapılabileceği; hata durumunda neyin yapılamadığı ve nasıl düzeltileceği.
- **Adımlı sihirbaz.** Biten adımlar onay işaretiyle, süren adım vurgu
  renginde; içerik sabit yüksekliktedir, kutu adımlar arasında zıplamaz. İleri
  adım tamamlanmadıysa devre dışıdır ve alttaki not nedenini söyler; son düğme
  işin adını taşır ("İçe aktar"). Arkasına tıklamak ilerlemeyi kaybettirmez
  (`overlay::blocking`).
- **Özellikler penceresi.** Solunda bölüm listesi, sağında bölümün içeriği. Değişiklikler taslakta tutulur: Uygula
  yazar ve açık kalır, Tamam yazar ve kapatır, İptal atar; taslak farklıyken
  altta not görünür.

```rust
use kentos_ui::widget::{Toast, Toaster, Toasts};

self.toasts.push(Toast::success("2 çizim silindi").action("Geri al", Message::UndoDelete));
self.toasts.push(Toast::error("Ayarlar kaydedilemedi").body(reason)); // kendiliğinden kapanmaz

// Bütün pencereyi sarar: bildirim her sekmede aynı köşede durur.
Toaster::new(window, &self.toasts, Message::ToastClosed)
    .padding(Padding { bottom: status_bar::height() + 8.0, ..Padding::new(8.0) })

// update
Message::ToastClosed(id) => self.toasts.dismiss(id),

// Görevler ve durum çubuğundaki gösterge
TaskList::new().push(
    Task::new("DXF olarak dışa aktar")
        .detail("Zemin kat planı.dxf: 27 / 60 nesne")
        .running(Some(0.45))
        .on_cancel(Message::Cancel(id)),
)
Readout::new(row![progress::spinner().size(12.0), label::caption("Dışa aktarılıyor")])
    .on_press(Message::ShowTasks)

// Sihirbaz ve özellikler penceresi; arkasına tıklamak kapatmaz
overlay::blocking(
    Wizard::new("Veri içe aktar", ["Kaynak", "Alanlar", "Birim", "Özet"])
        .current(step)
        .body(self.step_body())
        .hint(problem.unwrap_or(note))
        .back(Message::Back)
        .next(ready.then_some(Message::Next))
        .finish("İçe aktar", ready.then_some(Message::Finish))
        .on_cancel(Message::Cancel),
)
// Raylı sihirbaz: adımlar solda, her birinin altında o adımda seçilen
// (masaüstünün Yeni projesi); yalnız sayfa kayar, neden alt çubukta kırmızı
overlay::blocking(
    Wizard::new("Yeni proje", ["Proje türü", "Koordinatlar", "Ölçek ve ayrıntılar"])
        .rail(notes)
        .current(step)
        .body(page)
        .on_step(Message::Go)
        .back(Message::Back)
        .next(Some(Message::Next))
        .finish("Oluştur", Some(Message::Next))
        .problem(why)
        .on_cancel(Message::Cancel)
        .size(960.0, 650.0),
)
overlay::blocking(
    PropertiesDialog::new("Katman özellikleri")
        .section(Icon::Info, "Genel", selected, Message::Section(Section::General))
        .body("Genel", self.general())
        .dirty(draft != original)
        .on_apply(Message::Apply)
        .on_accept(Message::Accept)
        .on_cancel(Message::Cancel),
)
```

## Şerit

`Ribbon` sekme şeridi ve seçili sekmenin araç gruplarıdır; grup içeriği üç
satırlık ızgaraya oturur.

- **Menülü ve bölünmüş düğme.** `Button::menu(..)` düğmeye menü ekler.
  Eylemi de olan düğme bölünür: büyük düğmede üst kısım, küçükte sol kısım
  eylemi yapar; ok menüyü açar. Eylemsiz düğmenin tamamı menüdür.
- **Galeri.** `ribbon::Gallery` seçeneklerin önizlemelerini (renk, ikon,
  çizgi) dizer; satır seçili karoyu içerecek kadar kayar, ⌄ bütün
  karoları ızgarada açar.
- **Hızlı erişim.** `Ribbon::quick(..)` uygulama düğmesinin yanına küçük
  ikon düğmeleri koyar; `quick_menu` sonlarına ⌄ menüsü ekler (ör. hangi
  düğmelerin görüneceği).
- **Daraltma.** `Ribbon::collapsible(..)` sekme şeridinin sağ ucuna şeridi
  daraltan düğmeyi koyar; daraltılmış şeritte yalnızca sekmeler görünür.

```rust
Ribbon::new()
    .quick(Icon::Undo, "Geri al", self.can_undo().then_some(Message::Undo))
    .collapsible(self.ribbon_collapsed, Message::RibbonToggled)
    .group(Group::new("Dışa aktar").push(
        Button::large(Icon::Export, "Dışa aktar")
            .on_press(Message::Export(Format::Dxf))
            .menu(|| formats_menu()),
    ))
    .group(Group::new("Renk").push(Gallery::new(tiles, selected, Message::ColorPicked)))
```

## Komut kutusu ve durum çubuğu

Pencerenin altı klavyeyle çalışır. Yazı tipinin bir anlamı
vardır: yazılabilen her şey (komutlar, koordinatlar, ölçek) eş aralıklı Plex
Mono ile, uygulamanın yanıtları ve talimatları Plex Sans ile yazılır.

- **Her yerden yazılır.** Bir metin kutusu odakta değilken yazılanlar komut
  kutusuna gider: `l` yazıp Enter'a basmak çizgi aracını seçer.
- **Öneriler.** Yazarken komutlar adlarına, yaygın kısaltmalarına (L, PL, ZE)
  ve Türkçe başlıklarına göre önerilir; eşleşen kısım vurgulanır, altta
  komutun ne yaptığı yazar. ↑ ↓ gezinir, Tab tamamlar, Enter çalıştırır. Giriş
  boşken ↑ önceki komutları getirir, ↓ bütün komutları listeler.
- **İstem.** Çizim ve ölçüm sürerken kutu beklenen adımı ve seçenekleri
  gösterir: `CCIZGI  Sonraki noktayı belirtin  [Geri al] [Bitir]`. Seçenekler
  tıklanarak ya da yazılarak ("g", "geri") seçilir. "x, y" yazmak nokta
  ekler. Boşken Enter çizimi bitirir, etkin
  komut yokken son komutu yineler; Esc etkin komuttan çıkar.
- **Geçmiş.** Yazılan komutlar `›` işaretiyle, hatalar kırmızıyla gösterilir;
  eski satırlar soluklaşır. F2 bütün geçmişi açar.
- **Durum çubuğu.** Göstergeler tıklanınca yukarı doğru menü açar: koordinat
  biçimi (mutlak ya da son noktaya göre) ve kopyalama, seçimle
  yapılacak işler, standart ölçekler (1:20, 1:50, 1:100…).
  Anahtarlar açıkken ikonlarıyla vurgulanır. İmleç model alanından çıkınca son
  koordinat soluk kalır; değerler sabit genişliktedir, çubuk kıpırdamaz.

```rust
use kentos_ui::widget::command_line::{self, CommandLine, Prompt};
use kentos_ui::widget::status_bar::{Readout, Toggle};

const CATALOG: &[command_line::Command] = &[
    command_line::Command::new("CIZGI", "Çizgi")
        .aliases(&["LINE", "L"])
        .icon(Icon::Line)
        .description("Art arda doğru parçaları çizer."),
];

CommandLine::new(&self.history, &self.input)
    .id(COMMAND_INPUT)
    .commands(CATALOG.iter().copied())
    .prompt(
        Prompt::new("Sonraki noktayı belirtin")
            .command("CCIZGI")
            .option("Geri al", Message::Undo)
            .option("Bitir", Message::Finish)
            .key("Enter"),
    )
    .on_input(Message::CommandInput)
    .on_submit(Message::CommandSubmitted)
    .on_run(Message::CommandRun)
    .expanded(self.history_open, |_| Message::HistoryToggled)

// Şeritteki "Komut listesi" düğmesi: kutuya odaklanıp bütün komutları açar.
Message::CommandList => command_line::show_commands(COMMAND_INPUT),

StatusBar::new()
    .push(Readout::new(coordinates).icon(Icon::Target).width(214.0).menu(formats))
    .separator()
    .push(Toggle::new("Izgara", grid).icon(Icon::Grid).shortcut("F7").on_press(Message::Grid))
    .spacer()
    .push(Readout::new(label::mono(scale)).menu(standard_scales))
```

## Renkler

- **Temalar.** Dört tema vardır:
  - Koyu: CAD programlarının grafit arayüzü (varsayılan).
  - Aydınlık: kâğıt zeminli.
  - Gece: çok koyu, mavimsi, az parlak yazılı; karanlık odada ekran parlamaz.
    Vurgu biraz kısılır.
  - Yüksek karşıtlık: siyah zemin, beyaz yazı, parlak kenarlar. Bölgeler zemin
    tonlarıyla değil kenarlarla ayrılır; yazı ve vurgu en az 7:1
    karşıtlıktadır, vurgu zeminindeki yazı daha okunaklı olan renktir.
  Bileşenler temayı iced paletinden
  tanır; bir alt ağaca `iced::widget::themer` ile başka tema verilebilir.
- **Vurgu rengi.** Etkin araç, seçim, odak, birincil düğmeler, öndeki
  pencerenin çizgisi vurgu rengindedir.
  Sekiz hazır renk vardır: mavi, turkuaz, yeşil, kehribar, turuncu, pembe,
  mor, gri. Her birinin koyu ve aydınlık tema için ayrı tonu seçilmiştir.
  Kendi renginiz `VURGU` komutuyla `#RRGGBB` olarak yazılır; renk temanın
  zemininde okunur kalacak kadar (en az 4:1 karşıtlık) açılır ya da
  koyulaştırılır. Vurgu zeminindeki yazı, rengin açıklığına göre beyaz ya da
  koyudur. iced'in kendi bileşenleri (onay kutusu, kaydırıcı) de aynı rengi
  alır: vurgu, temanın `primary` rengidir.

```rust
use kentos_ui::theme::{self, Accent, Mode};

iced::application(App::new, App::update, App::view)
    .theme(|app: &App| theme::theme(app.mode, app.accent)) // Mode::Night, Mode::HighContrast…

Accent::parse("#e8618c"); // Some(Accent::Custom(0xe8618c))

// Bir alt ağaca başka tema: belirteçler onu izler.
themer(Some(theme::theme(Mode::HighContrast, accent)), preview)
```

## Yazı tipleri ve boyut

Yazı ailesi ve boyutu çalışırken değişir; bütün bileşenler
yeni ayarla kurulur. Aileler kütüphaneye gömülüdür (`fonts` özelliği,
varsayılan açık), makinede kurulu olmaları gerekmez:

| Arayüz metni       | Eş aralıklı (koordinat, ölçü, komut) |
|--------------------|--------------------------------------|
| IBM Plex Sans      | IBM Plex Mono                        |
| Inter              | JetBrains Mono                       |
| Plus Jakarta Sans  |                                      |

Hepsi SIL Open Font License ile dağıtılır; kaynakları, lisansları ve
statik kesimlerin nasıl üretildiği `assets/fonts/README.md` dosyasındadır.

Gövde metni 11–18 piksel arasında seçilir, varsayılanı 13'tür. Tip ölçeği
ona göre kurulur (açıklama bir küçük, başlıklar bir ve iki büyük). Metni
taşıyan ölçüler de birlikte büyür: satır yükseklikleri, şerit, menüler,
takvim hücreleri, sütun genişlikleri. Ölçüler tam piksele yuvarlanır;
çizgiler her boyutta keskin kalır. Menü ve liste genişlikleri seçili ailenin
ölçülmüş harf genişliğiyle tahmin edilir.

Vitrinde **Görünüm** sekmesi aileleri kendi yazılarıyla gösterir ve boyutu
değiştirir. `YAZITIPI` ve `PUNTO` komutları da aynı seçenekleri komut
kutusunda sunar; Ctrl +, Ctrl − ve Ctrl 0 boyutu değiştirir. Seçim
`~/.config/kentos-cad/ayarlar` dosyasında saklanır.

```rust
use kentos_ui::theme::typography::{self, Family, Typography};

typography::load(); // gömülü yazı tipleri
typography::set(Typography { family: Family::Inter, size: 14.0, ..Typography::DEFAULT });

iced::application(App::new, App::update, App::view)
    .default_font(typography::ui())
    .run()

// Bileşenler ölçüleri gövde metnine göre büyütür:
container(content).height(typography::scaled(26.0))
```

## Tepkisel çizim: görünen her değişiklik çizilir

Iced 0.14 pencereyi yalnız iki durumda çizer: uygulamaya bir mesaj gittiğinde ya da bir bileşen kare istediğinde
(`Shell::request_redraw`). Yazılanı kendi tutan alanlar (`NumberInput`, `EditCell`, `ChipInput`) her tuşta mesaj
göndermez. Tuşta yalnız `invalidate_layout` çağıran alanın yerleşimi kurulur ama kare çizilmez. Harf, başka bir şeyin
istediği ilk karede görünür: imlecin sonraki yanıp sönmesi, fare, bir zamanlayıcı. KentOS'ta bu gecikme bir buçuk
saniyeye çıkıyordu (docs/adr/0976).

- **Kökü sarın.** Uygulamanın `view`'ı `presented` ile sarılır. Bir olayda geçersiz kılınan her yerleşim bir sonraki
  karede çizilir; çizim olayının kendisi başka kare istemez.
- **Bileşen yazarken:** Kendi durumu (tampon, düzenleme, kaydırma) görüneni değiştiren bileşen yerleşimle birlikte
  kareyi de ister (`shell.invalidate_layout(); shell.request_redraw();`; kit içinde `reactive::changed`). Yerleşimi
  yalnız gerçekten değişince geçersiz kılar; her olayda kılmak her karede bütün pencereyi yeniden yerleştirir.
- **Sınamak:** `Snapshot::drawn` girdiyi olay olay verir ve her olayda kare çizilip çizilmediğini döndürür.
  `tests/typing_is_drawn.rs` kitin bütün yazı alanlarını böyle sınar.

```rust
use kentos_ui::widget::presented;

impl App {
    pub fn view(&self) -> Element<'_, Message> {
        presented(self.window()).into()
    }
}
```

## Ekransız görüntü

`snapshot` özelliği arayüzü pencere açmadan çizip PNG'ye yazar. Ekran kapalı
ya da kilitliyken, hatta hiç ekran yokken (CI) de çalışır: iced'in ekran dışı
çizicisi kullanılır, önce GPU (wgpu), olmazsa yazılım (tiny-skia). Arayüz
gerçek olaylarla sürülür; bağlam menüsü gibi durumunu kendi tutan bileşenler
de sağ tıkla açılır.

Vitrin bunu bir alt komutla sunar. `--sayfa` galeri sayfasını seçer;
girdiler ardından verildikleri sırayla uygulanır. Konumlar pencere
koordinatıdır, görüntüdeki piksellerle aynıdır:

```sh
cargo run -p kentos-ui-showcase -- snapshot renkler.png
cargo run -p kentos-ui-showcase -- snapshot veri.png --sayfa veri --boyut 1440x1500
cargo run -p kentos-ui-showcase -- snapshot sekmeler.png --sayfa yerlesim --tema acik --olcek 2
cargo run -p kentos-ui-showcase -- snapshot girdiler.png --sayfa girdiler --boyut 1440x1700 --tikla 222,1190
cargo run -p kentos-ui-showcase -- snapshot yazi.png --sayfa yazi --yazi inter --esaralikli jetbrains-mono --punto 15
cargo run -p kentos-ui-showcase -- snapshot mor.png --tema acik --vurgu "#7c5cff"
cargo run -p kentos-ui-showcase -- snapshot gece.png --sayfa cerceve --tema gece
cargo run -p kentos-ui-showcase -- snapshot --yardim   # girdiler ve galeri sayfaları
```

`KENTOS_SNAPSHOT_BACKEND=tiny-skia` yazılım çiziciyi zorlar. Alt komut
geçişleri kapatır (`theme::motion::set_reduced`); bileşenler son hâlleriyle
çizilir.

## İlkeler

- **Renkler temadan gelir.** Bileşenler renkleri `Tokens::of(&theme)` ile okur;
  uygulama yalnızca `theme::theme(Mode::Dark, Accent::Blue)` verir, renk
  taşımaz.
- **Bileşenler `Message` türünden bağımsızdır** ve yapıcı (builder) desenini
  izler; hepsi `Element`'e dönüşür.
- **Stil fonksiyonları iced imzalarını kullanır**; kentos-ui bileşenleri
  dışında da verilebilir: `button("Kaydet").style(style::button::primary)`.
- **İkonlar düğmenin rengini miras alır**; etkin, üzerine gelinmiş ve devre
  dışı durumlar ikona kendiliğinden yansır.
- **Düzenleyiciler değeri değiştirmez.** Nesne inceleyici
  değişikliği mesaj olarak bildirir (`inspector::Action`); değeri
  uygulama kendi verisine yazar.
- **Türkçe öncelikli.** Sayılar 15.840.900 ve 1.234,5; tarihler 24.09.2026;
  arama Türkçe harf ve büyük/küçük harf duyarsız; sıralama Türk alfabesine göre.

## Örnekler

```rust
use kentos_ui::icon::Icon;
use kentos_ui::widget::ribbon::{self, Ribbon};

Ribbon::new()
    .application(ribbon::AppButton::new("KentOS CAD").on_press(Message::AppMenu))
    .tabs(Tab::ALL, self.tab, Message::TabSelected)
    .group(
        ribbon::Group::new("Görünüm")
            .push(ribbon::Button::large(Icon::ZoomExtents, "Tümünü\ngör").on_press(Message::FitAll))
            .push(
                ribbon::Stack::new()
                    .push(ribbon::Button::small(Icon::ZoomIn, "Yakınlaştır").on_press(Message::ZoomIn))
                    .push(ribbon::Button::small(Icon::ZoomOut, "Uzaklaştır").on_press(Message::ZoomOut)),
            ),
    )
```

```rust
use kentos_ui::widget::{Inspector, inspector};

// Görünüm: alanlar türlerine göre düzenlenir.
Inspector::new(&self.inspector, Message::Inspector)
    .category("Öznitelikler")
    .field(0, &layer.schema[0], feature.value(0))
    .object(4, &layer.schema[4], feature.value(4), candidates, true)

// Güncelleme: değişiklik uygulamanın verisine yazılır.
Message::Inspector(event) => match self.inspector.update(event) {
    Some(inspector::Action::Change { id, value }) => self.set_attribute(id, value),
    Some(inspector::Action::Pick(id)) => self.start_picking(id),
    Some(inspector::Action::CancelPick) | None => {}
}
```

```rust
use kentos_ui::widget::tree_view::{self, Node, TreeView};
use kentos_ui::widget::{ContextMenu, Menu};

// Ağaç tablo: düğümler iç içe, durumları uygulamanın.
TreeView::new([
    tree_view::Column::new("Ad").width(Fill),
    tree_view::Column::new("Öğe").width(28).align_right(),
])
.push(
    Node::new("Mimari")
        .check(group.visible, Message::GroupChecked(id))
        .expanded(group.expanded, Message::GroupToggled(id))
        .push(Node::new("Duvarlar").cells([count]))
        .menu(move |_| Menu::new().item("Gruba yakınlaştır", Message::ZoomToGroup(id))),
)

// Herhangi bir öğeye sağ tık menüsü.
ContextMenu::new(drawing, |position| {
    Menu::new()
        .item("Koordinatı kopyala", Message::Copy(position))
        .icon(Icon::Copy)
        .separator()
        .item("Sil", Message::Delete)
        .shortcut("Del")
        .danger()
})
```
