# KentOS CAD — Tasarım sistemi

KentOS'un görsel dilini ve etkileşim kurallarını tanımlar. Mimari ve kod
kuralları için [CLAUDE.md](CLAUDE.md) dosyasına bakın. Değerlerin tek kaynağı
`apps/portal/src/styles/tokens.css` dosyasıdır (masaüstü kitinin jetonları aynı değerleri taşır); bu belge o değerlerin **neden** öyle
olduğunu ve nasıl kullanılacağını anlatır.

---

## 1. İlkeler

1. **Çizim alanı önce gelir.** Arayüz sakin, yoğun ve geri planda kalır. Göz, pafta üzerindeki veride durmalıdır.
2. **Tek vurgu, tek anlam.** Vurgu rengi yalnızca şunları işaretler: etkin araç, seçim, odak, birincil eylem ve "değişecek" durumu. Başka hiçbir şey vurgu renginde değildir. Vurgu rengini kullanıcı seçer (§3.5; varsayılan **lacivert**); bu belgede geçen “amber” sözü vurgu rengi demektir.
3. **Sahanın dili.** Terimler, birimler ve işaretler harita mühendisinin kullandığı gibidir: Y sağa ve X yukarı, semt (grad), ada ve parsel, pafta, kot, poligon noktası, "K" kuzey oku.
4. **Klavye birinci sınıftır.** Her araç ve komutun kısayolu vardır ve görünür durumdadır (şeridin ve komut aramanın ipucu, menü, F1 listesi).
5. **Dürüst arayüz.** Yapılmamış özellik "geliştirme aşamasında" yazar. Koordinat dönüştürülmüyorsa bunu açıkça söyler. Sessiz başarısızlık yoktur.
6. **Masaüstü iş istasyonu.** Uzun oturumlar için tasarlanır: yüksek bilgi yoğunluğu, düşük göz yorgunluğu, sabit yerleşim. Mobil hedeflenmez.

---

## 2. Marka

| Öğe | Kural |
|---|---|
| Ürün adı | **KentOS CAD** (sayfa başlığı, Hakkında penceresi) |
| Sekme satırındaki yazı | **KentOS** (arayüz yazı tipi, 700, `--fs-md`, marka laciverti `--c-brand-text`; “OS” 500) ve ▾ |
| Logo | **Lacivert karo üstünde K.** 22×22 yuvarlak köşeli karo (r 6), açık maviden (`--c-brand-hi`) laciverte (`--c-brand`) çapraz geçişli, içte ince açık çizgi; üstünde beyaz (`--c-brand-ink`) K: dikey gövde ve kollar, birleştikleri yerde bir ölçme noktası (dolu daire) bulunur. 20×20 ızgara, 2,1 px çizgi, yuvarlak uçlar. |
| Favicon | `public/favicon.svg`: `#1E252E` zemin üstünde aynı K |

Logo ve yazısı **her zaman laciverttir** (`--c-brand*` jetonları; karo iki temada da lacivert, yazı koyu temada açık lacivert, açık temada lacivert); kullanıcının seçtiği vurgu rengini izlemez, çünkü markanın kendi rengidir. Logo döndürülmez, başka renge boyanmaz; altında hafif bir gölge vardır. Logo ile yazı bir düğmedir: tıklayınca uygulama menüsü açılır (§7.1.1).

**Masaüstünde logo resmi** (`crates/ui/src/widget/brand.rs`): verilen büyük PNG'ler ekranda küçültülerek çizilmez (GPU
mipmap'siz örnekler, kenarlar kırılır). Logo ve işaret, kullanıldıkları boyutlara 1× ve 2× aygıt pikseliyle bir kez
küçültülüp `assets/images/brand/` altında durur (`python3 scripts/assets/brand_sizes.py`: kırpma, doğrusal ışıkta,
önceden çarpılmış alfayla Lanczos-3); uygulama pencerenin ölçeğine göre seçip piksel piksel çizer. Logo yeni bir boyutta
kullanılırsa boyut betiğe ve `brand.rs`'in listesine eklenir.

---

## 3. Renk

Renkler **rol** adıyla kullanılır, değerle kullanılmaz. TypeScript içinde arayüz
rengi yazılmaz; çizim alanı renkleri `readCanvasPalette()` ile CSS
jetonlarından okunur.

Masaüstü (KentOS UI `Tokens`) koyu ve açık temada aynı değerleri kullanır; masaüstünün
bir testi onları `tokens.css`'ten okuyup karşılaştırır ([ADR 0129](docs/adr/0129-desktop-palette-is-the-webs.md)).
Gece ve yüksek karşıtlık temaları masaüstünündür (ADR 0126).

### 3.1 Koyu tema: "Grafit" (varsayılan)

Mavi-grafit bir kabuk çizim alanını çevreler. Alan kabuktan bir ton daha
derindir. Yakın siyah değildir, belirgin biçimde mavi-gridir.

| Jeton | Değer | Rol |
|---|---|---|
| `--c-menubar` | `#181e26` | Şeridin sekme satırı, durum çubuğu (en koyu kabuk) |
| `--c-toolbar` | `#1e252e` | Şeridin panelleri |
| `--c-panel` | `#212932` | Paneller, pencereler |
| `--c-panel-head` | `#252e38` | Panel başlıkları, alt çubuklar, ayar menüsü |
| `--c-popover` | `#27303b` | Açılır menüler, öneri listesi |
| `--c-field` | `#171c23` | Giriş alanları, komut satırı, liste zeminleri |
| `--c-tooltip` | `#2f3945` | İpucu |
| `--c-line` / `--c-line-strong` | `#2d3641` / `#3d4856` | Ayırıcılar / kenarlıklar |
| `--c-text` / `-2` / `-3` | `#d6dde5` / `#9ba7b5` / `#6d7988` | Birincil, ikincil ve üçüncül metin |
| `--c-accent` | `#f2b632` | **Prizma sarısı** |
| `--c-accent-ink` | `#1b1405` | Amber dolgu üstündeki metin ve simge |
| `--c-ok` / `--c-warn` / `--c-danger` / `--c-info` | `#6fd08c` / `#e9a23b` / `#ef6b61` / `#6db3f2` | Durum renkleri |
| `--canvas-bg` | `#141a21` | Çizim alanı |
| `--canvas-fg` / `--canvas-fg-dim` | `#e4eaf0` / `#a3afbc` | "Ana mürekkep" (`fg`) / "ikincil mürekkep" (`fg-dim`) |
| `--canvas-ink` | `#ffffff` | "Siyah" (`ink`, CAD renk 7): koyu zeminde beyaz çizilir |
| `--canvas-grid-minor` / `major` | `#ffffff0a` / `#ffffff17` | Izgara |
| `--canvas-axes` | `#ffffff52` | Hayalet eksenler: sıfır noktasından geçen koordinat eksenleri, artı yönleri düz, eksi yönleri kesikli (6 px aralık), adları artı uçlarında, görünümün kenarının 16 px içinde (Mimari ve Yol'da X ve Y, CBS ve Harita'da Y ve X); sıfır noktasında 3,5 px halka ve soluk “0,0” ([ADR 9396](docs/adr/9396-ghost-axes-and-origin-mark.md)). Açık zeminde `#00000052` |
| `--canvas-accent` / `--canvas-snap` | `#f2b632` / `#6fd08c` | Seçim / kenet işareti |

### 3.2 Açık tema: "Pafta"

Serin, kâğıt paftayı andıran griler. Krem ya da sıcak kâğıt tonu kullanılmaz.

| Jeton | Değer | Not |
|---|---|---|
| `--c-menubar` / `--c-toolbar` / `--c-panel` | `#e3e7eb` / `#eceff2` / `#f4f6f8` | |
| `--c-field` | `#ffffff` | |
| `--c-text` / `-2` / `-3` | `#1b232c` / `#4d5966` / `#7a8591` | |
| `--c-accent` | `#f0b02a` | Dolgu olarak kullanılır |
| `--c-accent-text` | `#8f5f00` | Açık zeminde amber **metin** (kontrast için koyulaştırılmış) |
| `--canvas-bg` / `--canvas-fg` | `#f8f9fa` / `#1e2833` | |
| `--canvas-ink` | `#000000` | "Siyah" (`ink`): açık zeminde tam siyah |
| `--canvas-accent` / `--canvas-snap` | `#d08600` / `#1a9a48` | Açık zeminde okunur tonlar |

### 3.3 Vurgu kuralları

- **Dolu amber** (`--c-accent`) yalnızca üç yerde: etkin araç düğmesi, birincil düğme (Kaydet) ve açık switch.
- **Kırmızı** (`--c-danger`) arayüzde hata metni ve simgesi, çizim alanında yalnızca budama önizlemesinde "silinecek parça" içindir.
- **Yumuşak amber** (`--c-accent-soft`) seçili liste satırı, şeritte açık anahtar düğme ve menü vurgusudur.
- **Amber çizgi** (`--c-accent-line`) odak ve "değişecek" kenarlığıdır.
- **Amber metin** için her zaman `--c-accent-text` kullanılır, `--c-accent` değil; açık temada fark vardır.
- Uyarı rengi (`--c-warn`) amber'e yakındır. Bu yüzden uyarılar her zaman ⚠ simgesiyle birlikte gelir; renk tek başına anlam taşımaz.

### 3.4 Katman renkleri (çizim verisi)

- Katman rengi veridir (`LayerStyle.color`). Tema değişince yalnızca `fg`, `fg-dim` ve `ink` jetonları çözülür; diğer renkler sabittir.
- **"Siyah" (`ink`) CAD'deki renk 7'dir:** kâğıtta ve açık temada siyah, koyu temada beyaz çizilir. Saf siyah koyu zeminde görünmez olurdu. Taslak katmanı bu renkle başlar ve renk listelerinde ilk sıradadır.
- Varsayılan katman renkleri **orta doygunlukta** seçilir ki iki temada da okunsun. Sarı ve beyaz gibi tek temada kaybolan renklerden kaçının.
- Gelenek korunur:

  | Katman | Renk |
  |---|---|
  | Taslak | siyah (`ink`) |
  | Ada sınırı | ana mürekkep, kalın |
  | Parsel sınırı | ikincil mürekkep |
  | Yapı | açık mavi, hafif dolgulu |
  | Yol ekseni | kırmızı, noktalı kesik |
  | Eşyükselti | kahverengi (ana eşyükseltiler bir ton açık ve kalın) |
  | Kot noktası | yeşil artı |
  | Poligon noktası | turkuaz üçgen |

- Kullanıcı renk paleti (`DRAW_COLORS`): Kırmızı, Sarı, Yeşil, Camgöbeği, Mavi, Eflatun, Gri. İsimlerle sunulur.

### 3.5 Vurgu rengi seçenekleri

**Uygulama ayarları → Görünüm → Vurgu rengi** (`appearance.accent`; [ADR 0126](docs/adr/0126-shared-appearance-settings.md)): renk çemberinin sırasıyla **Lacivert** (varsayılan), Mavi, Petrol yeşili, Yeşil, Amber (§3.1–3.2'deki değerler), Turuncu, Bordo, Pembe, Mor, Gri ya da kullanıcının kendi rengi (`#RRGGBB`; temanın zemininde okunur kalacak kadar açılır ya da koyulaşır). Web'de lacivert, amber, petrol ve bordonun jetonları elle ayarlanmıştır; bu dört seçenek aynı jetonları yeniden tanımlar (`styles/accents.css`: `--c-accent`, `--c-accent-ink`, `--c-accent-text`, `--c-accent-soft`, `--c-accent-line`, `--c-tooltip-accent`, `--canvas-accent`) ve temaya göre ayarlanır: koyu temada okunabilsin diye açık bir ton (lacivertte `#4c7fe0` dolgu, `#8fb3f5` metin), açık temada koyu ton (lacivertte `#1f4a96`). Lacivert, petrol ve bordoda dolgu üstündeki mürekkep beyazdır. Çizimdeki seçim rengi (`--canvas-accent`) vurguyu izler. Uyarı turuncusu (`--c-warn`), kenet yeşili ve hata kırmızısı hiçbir seçenekte değişmez. Seçimde her renk, yarısı koyu temanın yarısı açık temanın tonu olan yuvarlak bir örnekle gösterilir.

### 3.6 Çizim kalitesi

**Uygulama ayarları → Çizim motoru** (tipli ayarlar `graphics.msaa`, `graphics.hiDpi`; bu cihaza özgü, [ADR 0023](docs/adr/0023-typed-settings.md)):

- **Hazır ayar:** **Hızlı** (kenar yumuşatma yok, mantıksal piksel başına bir piksel; Retina ve 4K ekranda dörtte bir piksel), **Dengeli** (tam çözünürlük, kenar yumuşatma yok), **Kaliteli** (varsayılan; 4× kenar yumuşatma ve tam çözünürlük). Hazır ayar yalnız iki değeri doldurur; değerler hiçbirine uymuyorsa seçili dilim **Özel**'dir (seçilemez). Kalite ayarları yalnız çizim alanını etkiler: arayüz, düğmeler, kaplamalar, araç önizlemeleri ve etiketler her zaman tam kalitede çizilir (sahibin kararı, ADR 0023 eki).
- **Kenar yumuşatma (MSAA):** Kapalı, 2×, 4×, 8×, 16×. Aygıtın desteklemediği sayı istenebilir; desteklenen en yakın alt sayı kullanılır ve altındaki not “İstenen 8×, kullanılan 4×.” diye nedeniyle söyler (uyarı notu). Eşitse bilgi notu kullanılanı ve aygıtın sayılarını söyler.
- **Tam çözünürlük (HiDPI)** anahtarı ve çizim hedeflerinin yaklaşık ekran belleği.
- Değişiklik Kaydet ile hemen uygulanır: aynı tuval ve bağlamda yalnız çizim hedefleri yeniden kurulur. Kalın ve kesikli çizgilerin kenarı gölgelendiricide yumuşatıldığı için her kademede düzgündür; fark ince çizgilerde ve dolgu kenarlarında görünür.
- Masaüstünde aynı iki değer, Uygulama ayarları penceresinin Grafik grubundadır.

---

## 4. Tipografi

| Aile | Kullanım |
|---|---|
| **Plus Jakarta Sans** (varsayılan; değişken ağırlık) | Bütün arayüz metni. **Uygulama ayarları → Görünüm → Yazı tipi** (`appearance.uiFont`, ADR 0126) ile Inter, IBM Plex Sans, Source Sans 3, Noto Sans, Roboto ya da sistemin yazı tipi seçilir. |
| **Barlow** (varsayılan çizim yazı tipi) | Çizimin kendi yazıları: yazı nesneleri, ölçü değerleri, etiketler (üst katman). **Proje ayarları → Genel → Çizim yazı tipi** (`doc.settings.drawingFont`, projeyle kaydedilir; yeni projelerin varsayılanı Uygulama ayarları → Yeni projeler) ile klasik teknik çizim yazıları seçilir: Arimo (Arial ölçülerinde), Overpass (DIN/ISO), Quicksand (ince, yuvarlak uçlu; plotter yazısına benzer), Architects Daughter (mimari el yazısı), Courier Prime (daktilo), IBM Plex Mono. Veridir; arayüz yazı tipi seçimini izlemez. |
| **IBM Plex Mono** (400, 500; `appearance.monoFont` ile JetBrains Mono) | Komut satırı girdisi, komut geçmişi, takma ad gösterimi (`PL`, `PARSEL`), kod ve işlem pencerelerindeki ifade alanı (komut gibi yazılır). Masaüstünde bir de **sütunda hizalanacak sayılar** (koordinat, ölçü, tablo değeri): Plus Jakarta Sans'ın rakamları orantılıdır, iced 0.14 `tnum` özelliğini açamaz ([ADR 0804](docs/adr/0804-one-control-height-cells-and-frames.md)). Adlar, sözcükler, kısayollar, sayaçlar ve tek başına duran sayı mono yazılmaz. |

**Yazı tipleri uygulamayla gelir, CDN'den ya da internetten yüklenmez** (`paket/fonts/` ve portalın `apps/portal/src/assets/fonts/<ad>/`'i, her birinin yanında lisansı). Yalnız Latin ve Latin Extended alt kümeleri vardır (ğ, ş, İ ikincisindedir); tarayıcı yalnız kullanılan yazı tipini indirir. Seçim kartında her yazı tipi kendisiyle yazılır (“Ağ Şı İ 123”). Arayüz yazı tipi çizim alanındaki işaretlere (kenet adı, ölçek çubuğu, kuzey oku) de uygulanır; çizimdeki yazı nesneleri, ölçü değerleri ve etiketler veridir, yazı tipi değişmez. Masaüstü aynı yüzleri portalın dosyalarından üretilmiş TrueType olarak taşır (`paket/fonts/cizim`, [ADR 0055](docs/adr/0055-desktop-drawing-text.md)).

Rakamlar her yerde **tabular** (`.num` sınıfı ya da `font-variant-numeric: tabular-nums`) yazılır, böylece koordinatlar imleç hareket ederken titremez.

### 4.1 Ölçek

Bütün boyutlar `--ui-scale` ile çarpılır. **Uygulama ayarları → Görünüm → Yazı boyutu** piksel olarak saklanır (`appearance.textSize`, 11–18, varsayılan 13; ADR 0126); portalda `--ui-scale` = boyut / 13. Hazır adımlar: Küçük 12, Standart 13, Büyük 14, Çok büyük 15, En büyük 16. En büyükte de şerit 1100 px'te her sekmeye sığar.

| Jeton | Standart | Kullanım |
|---|---|---|
| `--fs-2xs` | 11 px | Grup başlıkları, rozetler, küçük etiketler |
| `--fs-xs` | 12 px | Durum çubuğu, ikincil bilgiler, açıklama altı |
| `--fs-sm` | 13 px | **Gövde:** menüler, ağaç, özellik ızgarası, düğmeler |
| `--fs-md` | 14 px | Ürün adı, panelde öne çıkan başlıklar, ayar satırı etiketi |
| `--fs-lg` | 16 px | Pencere başlığı, seçili CRS adı |
| `--fs-xl` | 19 px | Ayar bölümü başlığı |

### 4.2 Kurallar

- **Cümle düzeni:** "Katman ve öznitelik paneli", "Yeni projeler için varsayılan". Yalnızca ilk kelime ve özel adlar büyük harfle başlar.
- **BÜYÜK HARF etiket yok,** harf aralığı açılmış üst başlık yok.
- Bir başlıkta tek kelimeyi renk ya da italikle vurgulamak yoktur.
- Kalınlıklar: 400 gövde, 500 etiket ve adlar, 600 başlıklar ve etkin öğeler. 700 kullanılmaz.
- Çizim alanı yazıları (etiketler) `--ui-scale`'den etkilenmez; boyutu `LabelStyle` belirler.

---

## 5. Ölçüler ve yerleşim

### 5.1 Kabuk

Tek kabuk şerittir ([ADR 0155](docs/adr/0155-web-ribbon-only.md); masaüstünde 27 Eylül'den beri, sahibin kararı). Menü çubuğu, araç çubuğu ve kayan araç kutusu yoktur.

```
┌ Sekme satırı (32) ─ K KentOS [💾 ↶ ↷ ▾] │ Dosya  Giriş  Çizim  Değiştir  Harita  Görünüm  İşlemler  Araçlar  [Seçim 3] ─ proje adı ─ [⌕ Komut ara… Alt+Q] TUREF / TM36 ? ⌃ ┐
├ Paneller (96) ─ [Yapıştır│kes kopyala …] │ [seç, tümünü seç …] │ [Çizgi Çoklu çizgi│kapalı alan daire …] │ … │ [■ Katman ▾]│[Renk ▾ Tip ▾ Kalınlık ▾] ┤
│                                       Pano          Seçim                     Çizim ↘                         Katmanlar ↘   Özellikler ↘                  │
├──────────────────────────────────────────────────────────────────────────────────┬──────────────────────────────────────┤
│                                                                               K │ Katmanlar (ağaç)                   │
│                                                                               ↑  │ [Katmanlar | İşlemler] sekmeleri    │
│                         Çizim alanı (WebGL2 + 2B üst katman)                     ├──────────── ayırıcı ────────────────┤
│                                                                   0 ─── 50 m   │ Öznitelikler                       │
├ [alt panel: Komut geçmişi | Koordinat listesi | Noktalar | Uyarılar] (F2)       │                                     │
├ Komut satırı (36) ─ İstem: [girdi……]                                          ⌃ │                                     │
├ Durum çubuğu (28) ─ Y … X … │ mesaj │ n seçili │ ▪Kenet ▪Izgara ▫Orto ▫Kutupsal │ Ekran 1:2.470 │ TUREF / TM36 │ ● Buluta kaydedildi │ ○ Sunucu: yok │ WebGL2  ┤
```

- En küçük kabuk boyutu 1100×600 px. Daha küçük pencerede sayfa kayar, yerleşim bozulmaz.
- Sağ dok 240–560 px arasında sürüklenir (varsayılan 312). Katmanlar ile öznitelikler arası oran sürüklenir (varsayılan %50).
- Alt panel 96 px ile ekran yüksekliğinin %60'ı arasında sürüklenir (varsayılan 190). Ayırıcıya çift tıklamak varsayılana döndürür.

### 5.2 Yükseklikler (standart ölçekte)

| Jeton | Değer | Öğe |
|---|---|---|
| `--menubar-h` | 32 | Şeridin sekme satırı |
| `--ribbon-h` | 96 | Şeridin panelleri (sekme satırı `--menubar-h`) |
| `--status-h` | 28 | Durum çubuğu |
| `--cmd-h` | 36 | Komut satırı |
| `--row-h` | 28 | Tablo, ağaç, özellik ızgarası, liste ve menü satırı |
| `--ctl-h` | 28 | **Bütün girdiler ve eylem düğmeleri:** metin, açılır liste, sayı, tarih, renk, arama, parçalı seçim |

Masaüstünde satır ile kontrol aynı modüldür ([ADR 0804](docs/adr/0804-one-control-height-cells-and-frames.md)): bir panelde her şey 28'lik kareli kâğıda oturur. Yoğunluk bileşen başına seçilmez, girdilerin ikinci bir boyu yoktur. 22 px yalnız bir satırın içinde duran küçük düğmelerindir (`metrics::action_small`, `metrics::icon_small`). Uygulamalar iced'in `text_input`'unu kendi iç boşluğuyla kurmaz: `text_field`, kendi çerçevesi olan satırda `bare_field`; düğmeler `metrics::action`, yalnız ikonlular `metrics::icon`. `crates/ui/tests/control_heights.rs` bunu 11–18 px'te ölçer.

### 5.3 Köşe yarıçapları (hiyerarşi)

| Jeton | Değer | Kullanım |
|---|---|---|
| `--r-xs` | 2 | Renk örneği |
| `--r-sm` | 4 | Düğme, alan, açılır liste |
| `--r-md` | 6 | Menü, not kutusu, kart |
| `--r-lg` | 10 | Pencereler, tema kartı |

Dok içine yerleşik paneller köşesizdir (0).

**Uygulama ayarları → Görünüm → Biçim → Köşeler** (`appearance.corners`; [ADR 0127](docs/adr/0127-interface-finish.md)) kademeleri birlikte değiştirir: Keskin (dörtte bir, en çok 2 px; klasik CAD programları gibi), Yumuşak (varsayılan, tablodaki değerler), Yuvarlak (1,6 katı). Haplar ve daireler değişmez. Masaüstü aynı kademeleri KentOS UI'ın `theme::shape`'iyle uygular.

### 5.4 Gölge

Yalnızca **yüzen** öğeler gölge alır: komut şeridi, imleç yanındaki değer girişi ve şeridin harf ipuçları (`--shadow-float`); menü, ipucu ve pencere (`--shadow-pop`). Paneller ve kartlar gölgesizdir; ayrım kenarlıkla yapılır. **Görünüm → Biçim → Gölgeler** (`appearance.shadows`): Kapalı, Hafif (varsayılan), Belirgin; yerleşik paneller her seçenekte düzdür.

Tek istisna şeridin gölgesidir (§7.3.1): şeridin altında yalnız çizim alanına düşen hafif bir gölge (`--shadow-bar`) şeridi çizimin üstünde duran bir yüzey gibi ayırır. Yandaki paneller şeritle aynı düzlemdedir, gölge almaz. Koyu temada gölge daha yoğundur, çünkü koyu zeminde az görünür.

---

## 6. İkonografi

- 20×20 viewBox, `stroke="currentColor"`, 1,5 birim çizgi (kullanım incelemesi G30-49'dan önce 1,4), yuvarlak uç ve birleşim. Dolgu yoktur; istisna tutamaçlar ve kasıtlı %14–35 saydam alan dolguları.
- **Tutamaçlar:** çizim aracı simgelerinde tıklamaların düştüğü noktalar 3×3 px dolu karelerle gösterilir (çizgi: iki uç; dikdörtgen: iki karşı köşe). Bu, aracın nasıl kullanıldığını anlatır.
- Harita araçlarının kendi simgeleri vardır: parsel (köşe taşlı çokgen), ifraz (kesikli bölme), aplikasyon (jalon ve sehpa), kot (üçgen ve taban), mesafe (cetvel), alan (kesikli çerçeve ve dolgu).
- Her ölçü türünün kendi simgesi vardır: ölçülen şey kalın çizgi, ölçü ve uzatma çizgileri ince (1,1) ve açık uçlu oklu, değer kısa bir çubuk. Hizalı (eğik kenara paralel ölçü), Doğrusal (eğik kenar, yatay ölçü), Açı (iki kol, aralarında yay), Yarıçap (merkezden çembere tek ok), Çap (merkezden geçen, iki oklu), Koordinat (noktadan yukarı Y, sola X), Yay uzunluğu (yay, çevresinde ölçü yayı ve ⌒ işareti), Kırıklı yarıçap (kırıklı çizgi, büyük yay), Semt (kuzey oku, kenar, saat yönünde yay), Eğim (eğik zemin, iniş oku, %), Zincir, Baz ve Hızlı ölçü.
- Bir aracın her yöntemi kendi simgesini taşır (Daire: merkez, 2 nokta, 3 nokta, teğetler; Yay; Buda ve Uzat'ın Çit'i; Ara nokta, Kesişim noktası, Parçala ve Kot ver'in yolları; paftanın hazır görünüşleri); bir açılır listede aynı simge iki kez yoktur. Köşe araçlarında aracın yaptığı kenar kalın (2,4), korunan kenarlar ince ya da tutamaçlıdır. Dosya biçimlerinin al ve ver simgeleri sayfa, solunda içe ya da dışa ok ve biçimin işaretidir (DXF tutamaçlı çizgi, NCZ N, Shapefile çokgen, GeoJSON süslü ayraç, koordinat listesi satırlar, PDF P, SVG eğri, PNG resim, .kpafta antetli pafta). Panelin simgesi ilk komutunundur; katlanmış panel onunla görünür.
- Boyutlar: menü ve panel 16, ağaç satırı 15, küçük düğmeler 14. Şeritte büyük düğme 32 (çizgi kalınlığı büyümez: 1,5 px), küçük düğme 16.
- Yeni simge arayüz kataloğuna (`catalog/v1/desktop.json`, `icons`) eklenir ve ailenin ölçüsüne uyar (§7.3.1, Şeridin görsel dili). Dış simge kütüphanesi kullanılmaz.

---

## 7. Bileşenler

### 7.1 Menü çubuğu

Kaldırıldı (2 Ekim, [ADR 0155](docs/adr/0155-web-ribbon-only.md)): menüler şeridin sekmeleridir; proje adı, kaydedilmemiş noktası, koordinat sistemi düğmesi ve **Tam ekran** düğmesi şeridin sekme satırındadır (§7.3.1).

### 7.1.1 Uygulama menüsü

Şeridin sekme satırındaki KentOS logosuna tıklayınca açılır (`ui/appmenu/AppMenu.ts`, ilk kullanımda yüklenir).

- **Panel:** logonun altında, ~780 px genişliğinde, `--c-popover` zeminli, `--r-lg` köşeli ve `--shadow-pop` gölgeli. **Başlık:** 28 px logo, lacivert “KentOS” ve ikincil “CAD”, altında çizimin adı (kaydedilmemişse sonunda •); başlığın zemini laciverten saydama hafif bir geçiştir.
- **Sol sütun:** Yeni, Aç, Kaydet, Farklı kaydet, İçe aktar ▸, Dışa aktar ▸, Bulut ▸, Yazdır ve pafta, Proje ayarları. Satırda 34 px zeminli simge, ad (600) ve altında durumu söyleyen üçüncül satır (Kaydet'te dosyanın adı ya da “İlk kayıtta yer sorulur”, Bulut'ta hesap ya da açık proje); sağda kısayol ya da ›.
- **Sağ bölme:** ▸ taşıyan satırın üzerine gelince ya da odaklanınca onun içeriği, başta “Bu çizim”: adı ve nerede durduğu, yongalar (koordinat sistemi, proje türü, ölçek, çizim yazı tipi), nesne ve katman sayısı, kayıt durumu (kaydedilmemişse vurgu noktası ve Kaydet düğmesi) ve dört hızlı karo (Yeni proje, Dosya aç, Bulut projesi, DXF içe aktar).
  - **İçe/Dışa aktar:** biçimler iki satırlı satırlardır; solda eş aralıklı yazılı biçim rozeti (DXF, NCN, NCZ …), ad ve ne aldığı; hazır olmayanın sağında “Yakında” hapı.
  - **Bulut:** sunucu yoksa gri resim, açıklama ve “Yeniden dene”; oturum yoksa vurgu parıltılı resim, “Projeleriniz her yerde” ve “Giriş yap”; oturum varsa baş harfli vurgu dairesiyle hesap kartı ve Çıkış, açık bulut projesi kayıt lambasıyla (yeşil kayıtlı, turuncu bekliyor, kırmızı çakışma ya da hata), hap düğmeler (Proje aç, Buluta yükle, açık projede Yeniden adlandır ve Sil) ve kurumun son beş projesi (tıklayınca Bulut projesi aç penceresi o proje seçili açılır; yüklenirken iskelet satırlar).
- **Alt şerit:** Uygulama ayarları, Kısayollar, Hakkında; sağda “KentOS CAD”.
- **Klavye:** logoda Enter, Boşluk ya da ↓ açar; ↑/↓ satırlar arasında, → sağ bölmeye, ← geri; Esc kapatır ve odağı logoya verir. Bir satır komutunu çalıştırınca, dışarı basınca ya da pencere boyutu değişince kapanır.
- **Masaüstü** (`apps/desktop/src/app_menu/`, ADR 0050): aynı satırlar ve bölmeler, KentOS UI'nin `AppMenu` bileşeniyle; şeridin marka düğmesi açar. Masaüstünde henüz olmayan komut şeritteki gibi soluk durur ve nedenini söyler (“Web'de var; masaüstüne henüz taşınmadı”). Kısayol başlığın satırındadır. Menü açıkken bütün tuşlar ona gider; odak kavramı olmadığından logodan klavyeyle açılmaz. Bulut bölmesindeki son proje tek tıkla açılır.

### 7.2 Açılır menü (PopupMenu)

- **Satır düzeni:** onay sütunu (✓), simge ya da renk örneği, etiket, ipucu (sayı, birim), kısayol ve alt menü oku. Her
  liste seçileni aynı işaretle gösterir: işaretlenebilir satır da bir gruptan tek seçilen satır da ✓ alır ([ADR
  9392](docs/adr/9392-ribbon-button-kinds-and-chosen-way.md)).
- **İki satırlı öğe** (`MenuItem.detail`): adın altında ne yaptığını ve nasıl kullanıldığını söyleyen üçüncül renkte bir satır; simge 22 px'e büyür. Adından anlaşılmayan yöntemler için kullanılır (ör. Nokta hesabı).
- Açma ve kapama durumu olan komutlarda simge yerine onay sütunu gösterilir. Araç komutları eylem olarak simgeyle gösterilir.
- **İşaret listesi** (art arda işaretlenen türler: Seçim süzgeci, Kenet türleri, Çakışma'nın katmanları; [ADR 0187](docs/adr/0187-selection-extras.md) 8 Ekim eki): yukarıdaki kuralın istisnasıdır. Her satır komutun kısa adını (“Nokta”, “Uç nokta”) ve simgesini onay sütununun yanında gösterir, başlıklı blok başlığıyla başlar, satır seçilince menü açık kalır ve işaretler yerinde yenilenir; toplu satırlar (“Bütün türler”, “Hiçbir tür”) da açık bırakır. Esc, dışarı tıklamak ya da sıradan bir satır kapatır. Şerit menüsünde `SubmenuSpec.checklist`, satırda `MenuItem.stay` (masaüstünde KentOS UI `Menu::stay`).
- Devre dışı öğeler soluk görünür ama listede kalır; kullanıcı özelliğin varlığını görür.
- Ekran kenarına sığmazsa yukarıya ya da sola açılır.
- **Her menü tek sütundur** (sahibin kararı, 1 Aralık 2026; [ADR 9391](docs/adr/9391-long-menus-columns-search-recent.md)):
  iki sütun bir menünün kendi komutlarıyla çizim yardımcılarını ayırıyor, alt menüye giden imleç öbür sütunun
  satırlarından geçiyordu. Alt menü satırının yanında, satırla aynı hizada açılır; pencereden uzun menü kayar.
- **Uzun liste** (düğmeden açılan, 12'den çok komut): başında listenin kendi arama satırı durur
  (büyüteç ve “Bu listede aramak için yazın”): menü açıkken yazılanlar listeyi o harfleri söyleyen satırlara indirir
  (Türkçe harfler katlanır, takma adlar da sayılır), kalanların bölüm başlıkları üstlerinde kalır, ilk kalan vurgulanır;
  Esc önce yazılanı temizler. Uzun listede o listenin son çalıştırılan beş komutu en üstte “Son kullanılanlar”
  başlığıyla durur. Sağ tık menüsünde arama satırı yoktur: imlecin yanında okunur.

### 7.3 Araç çubuğu

Kaldırıldı (2 Ekim, [ADR 0155](docs/adr/0155-web-ribbon-only.md)): geçerli özellikler (katman, renk, tip, kalınlık) ve çizim ölçeği şeridin Giriş sekmesindeki Katmanlar ve Özellikler panellerindedir (§7.3.1).

### 7.3.1 Şerit

Tek kabuktur ([ADR 0155](docs/adr/0155-web-ribbon-only.md)). Sekmeleri katalogdan gelir (`catalog/v1/ribbon.json`,
`scripts/ui/ribbon.py`); her modülün programı kendi işlerinin sekmelerini gösterir ([ADR 0802](docs/adr/0802-strict-module-separation.md)).
Düzenin kuralları [ADR 9390](docs/adr/9390-ribbon-grid-corner-and-tab-balance.md)'dadır ve `make guard` onları katalogdan
denetler (`scripts/dev/ribbon_rules.py`).

- **Sekme satırı** (`--menubar-h`, `--c-menubar` zemini): logo ve KentOS; **hızlı erişim** (Kaydet, Geri al, Yinele her
  zaman; şeritteki bir düğmeye sağ tıklayarak eklenen komutlar ve ▾ özelleştir menüsü); sekmeler; proje adı ve
  kaydedilmemiş noktası; **Menülerde ara** kutusu (`Alt+Q`), koordinat sistemi (tıklayınca Proje ayarları → Koordinat
  sistemi), **Tam ekran**, Yardım (?) ve daraltma düğmesi.
- **Sekmeler** projenin türünündür (§7.3.2). Modülün kendi sekmeleri Giriş'ten hemen sonra gelir (Mimari, Belge ve
  teslim; Arazi, Plan, Ölçme; Arazi, Güzergâh, Koridor, Ölçme). Açık sekme ana metin rengi, 600 ağırlık ve 2 px amber
  alt çizgidir (dok sekmeleriyle aynı, §7.5).
- **Sekmenin yükü:** bir sekmede görünür düğmeler (bölünmüş düğme ve açılır menü birer) ile grupların köşe listelerindeki
  komutlar toplam 40'ı geçmez. Bir sekmede aynı ad iki kez geçmez.
- **Bağlamsal sekmeler:** yalnız seçili nesne varken sekmelerin sonunda görünür; seçimin rengindedir (amber metin, üstte
  amber çizgi, sayı yumuşak amber hapta). Seçim bitince kaybolur ve önceki sekmeye dönülür.
- **Çalışan araç noktası:** çalışan araç açık olmayan bir sekmede de bulunuyorsa o sekmenin sağ üstünde 5 px amber nokta
  vardır; ipucu aracın adını söyler.
- **Alt kenar:** 1 px çizgi; altında yalnız çizim alanına düşen hafif gölge (`--shadow-bar`, §5.4), yan paneller
  gölgesizdir.
- **Gruplar:** sekme başına başlıklı gruplar; aralarında 1 px çizgi. Grubun adı altta, ortada, küçük (`--fs-2xs`) ve
  üçüncül renktedir; her grupta ortadadır. Grubun seyrek araçları ya da ayarı varsa, başlık hizasında sağ alt köşede
  yazılı bir “Diğer ▾” düğmesi durur; grubun adı soluk, “Diğer ▾” adların rengindedir (yazısız bir ok görülmüyordu,
  [ADR 9395](docs/adr/9395-ribbon-menu-sign.md)). Açtığı panelde sırayla grubun görünür araçları (grubun adı altında), seyrek araçlar (katalogdaki
  bölümleriyle) ve en sonda grubun ayarı vardır. İpucu kaç araç olduğunu söyler (“12 araç daha ve grubun ayarı”).
  Tek düğmelik grup yoktur.
- **Izgara:** bir grup büyük düğmelerden ve üçlü dolu küçük sütunlardan oluşur. Küçük düğme dizisinin bir ya da iki
  artanı dizinin başında büyük çizilir; katalog her modülde kendisi dolu yazılır. Bir sütunun küçük düğmeleri sütunun en
  geniş düğmesi kadardır, ikonları ve sağ kenarları hizalıdır.
- **Düğmeler:** büyük (32 px simge, altında en çok iki satır etiket), küçük (16 px simge ve tek satır etiket, sütunda üç
  tane); yalnız simge yalnız hızlı erişimdedir. **Şeridin gruplarında etiket her zaman görünür** (sahibin kuralı, 7 Kasım
  2026: “Sadece ikon olmasın ribon üzerinde, muhakkak başlık da gözüksün”). Etiket komutun kısa adıdır, sondaki “…”
  yazılmaz; tam ad ve kısayol ipucundadır.
- **Boyut anlamdan gelir, sıradan değil:** grubun ana araçları büyüktür, geri kalanı küçüktür. Bir ana araç her grupta
  aynı boydadır. Grupta en çok dört büyük düğme olur. Tek istisna CAD Giriş'inin Çizim grubudur: Çizgi, Çoklu çizgi,
  Nokta, Daire, Yay ve Kapalı alan büyüktür (sahibin isteği, 24 Kasım 2026: “alan ve yay çizme de büyük ikon olsun”).
  Grubun **öncüsü** (Açıklama'nın Ölçülendirme'si) grup küçük etiketli düğmelere indiğinde de büyük kalır. Giriş'in
  Değiştir grubu sıkışıktır: hepsi küçük. CBS'nin Düzenle sekmesinde Oluştur'un dört büyük aracı katmanın nesne
  türleridir: Nokta, Çizgi, Çoklu çizgi, Kapalı alan. Sekmenin ilk grubu Düzenleme'dir ([ADR
  9301](docs/adr/9301-edit-session-on-the-ribbon.md)); Katmanlar en sağdadır, dar pencerede ilk o katlanır.
- **Bölünmüş düğme (aile ve yöntemler):** bir türün araçları (Çizgi ▾: paralel, dik in ve çık, teğet, ışın, yardımcı
  çizgi; Nokta ▾: böl, ara ve kesişim noktası, dördüncü köşe; Daire ▾: yöntemleri, halka, dilim) ve yöntemleri olan bir
  araç (Yay ▾: 3 nokta, merkez, devam) tek düğmedir. Seyrek araçlar köşe listesinde değil, türlerinin düğmesinin
  listesindedir. Bir aracın yöntemleri listede aracın adı altında bir bölümdür. Üst parça (büyükte simge) son seçileni
  çalıştırır; alt parça (büyükte ad ve ▾, küçükte ▾) listeyi açar. Küçükte gövdeyle ▾ arasında ince dikey bir çizgi
  vardır ([ADR 9392](docs/adr/9392-ribbon-button-kinds-and-chosen-way.md)); büyükte iki yarı üzerine gelince ayrı
  aydınlanır, aralarına çizgi çekilmez ([ADR 9395](docs/adr/9395-ribbon-menu-sign.md)). Yüzde ne seçilirse seçilsin ailenin adı durur, düğmenin
  genişliği değişmez; ilk giriş seçili değilse büyük düğmede seçilen yol adın altında soluk ve küçük yazılır (“3 nokta
  ▾”), küçükte ipucunda ve ikondadır. Kendi simgesi olan yöntem (ölçü türleri) listede o simgeyle görünür. Yöntem aracı o
  seçenekle başlatır (istemde tuşa basılmış gibi). Son seçim oturum boyunca hatırlanır, listede ✓ alır. Bir programda tek
  aracı kalan aile o aracın düz düğmesidir. Kısayol yalnız komutu olduğu gibi başlatan satırda yazılır; yöntem satırı
  (komut + seçenek) kısayol göstermez (UR2-003).
- **Yalnız menü açan düğme** çizgisizdir; ▾ adın sağındadır (büyükte de: Denetimler ▾), bütün düğme listeyi açar.
- **Etiketin çizgisi:** her büyük düğmenin ikonu bölünmüş düğmenin üst yarısı kadar bir bölgededir; bütün büyük
  düğmelerin adı aynı çizgiden başlar.
- **Durumlar:** çalışan araç **dolu amber** (hızlı erişimde yumuşak amber, çünkü dolu amber tek olmalı); açık anahtar
  komut yumuşak amber; devre dışı %38; yapılmamış özelliğin simgesi %62 ve ipucunda “Geliştirme aşamasında”. Aramada
  bulunan düğme bir an 2 px amber çerçeve alır.
- **Pasif düğme** ipucunda nedenini ve nasıl açılacağını söyler (“Pano boş: önce Kes ya da Panoya kopyala ile nesne
  alın.”). Bütün düğmeleri kapalı olan grup adıyla tek düğmeye katlanır; sık kullanılan grup (Pano) yerini korur,
  düğmeleri soluk durur. Boş bir projede bir sekmenin düğmelerinin yarısından çoğu pasif olmaz
  ([ADR 9393](docs/adr/9393-passive-buttons-and-groups.md)).
- **Pencere daralınca** gruplar sağdan sola, her biri bir adım inerek küçülür: büyük → küçük etiketli → grubun adını ve
  simgesini taşıyan tek düğme. Katlanmış grubun paneli köşenin panelidir: araçları, seyrek araçları bölüm olarak ve ayarı;
  alt menü yoktur. Yalnız simge basamağı yoktur. Genişlik kazandırmayan adım atlanır. Son adımdan artan yer geri verilir:
  önce korunan gruplar, sonra soldan sağa her grup hâlâ sığan en büyük hâline döner. Sekmenin ana araçları (korunan
  gruplar: Giriş'te Çizim ve Değiştir, CBS'nin Düzenle'sinde Düzenleme ve Oluştur) büyük düğmelerini öbür gruplar tek
  düğmeye katlanana kadar korur (sahibin kuralı, 24 Kasım 2026). 1440 px'te bir sekmede en çok bir grup katlanır; 1024
  px'te her sekme kaydırmasız sığar.
- **Sekme satırı daralınca** sekmeler yerini en son verir: önce proje adı “…” ile kısalır, `Alt+Q` etiketi ve koordinat
  sisteminin adı gider, Menülerde ara büyütece döner. Ancak ondan sonra sığmayan sekmeler sayılı taşma düğmesine (“+4 ▾”)
  gider; ipucu hangileri olduğunu söyler. Açık, bağlamsal ve programın kendi sekmesi görünür kalır.
- **Daraltma:** `Ctrl+F1`, sekmeye çift tık ya da sağdaki ⌃ düğmesi şeridi sekme satırına indirir; çizim büyür.
  Daraltılmışken bir sekmeye tıklamak şeridi çizimin **üstünde** açar (gölgeli, `--shadow-pop`); bir komut çalışınca,
  dışarı tıklayınca ya da Esc ile kapanır.
- **Menülerde ara:** komutun adını ya da komut satırı takma adını (ör. `L`, `CIZGI`) arar; satırda simge, ad, şeritteki
  yeri (“Giriş › Çizim”) ya da “Geliştirme aşamasında”, kısayol ve “Şeritte göster” düğmesi vardır. Enter ilkini
  çalıştırır, Alt+Enter yerini gösterir, Esc temizler.
- **Harf ipuçları:** F6 ya da tek başına Alt sekmelere ve hızlı erişime harf verir; sekmenin harfi açar ve onun
  düğmelerine, bölünmüş düğmenin iki parçasına ve grupların köşelerine harf verir.
- Hareket yoktur: açılma, daralma ve grup küçülmesi anlıktır (§12).
- **Masaüstü** (KentOS UI, ADR 0051): genişlikler yazı ölçümünden hesaplanır. Düğmeler kataloğun ölçülerindedir ve
  kataloğun ikonlarını taşır ([ADR 0054](docs/adr/0054-desktop-draws-the-web-icons.md)): satır 24 px, büyük ikon 28 px ve
  sabit 1,55 px çizgi; ikon dinlenirken ikincil, üzerine gelince ana renk. Görünüm sekmesinde çizimin gruplarından sonra
  arayüzün kendi grupları durur: Tema (Koyu, Aydınlık, Gece, Yüksek karşıtlık; on vurgu ve özel renk), Çizim zemini,
  Yazı tipi, Eş aralıklı ve Yazı boyutu.

#### Şeridin görsel dili

Şeridin ölçüleri ve durumları tek tablodadır ([ADR 9394](docs/adr/9394-ribbon-visual-language.md)). Sayılar 12 piksellik
gövde metnindedir; yazı ölçeğiyle büyürler (`typography::scaled`).

| Öğe | Ölçü |
|---|---|
| İkon ızgarası | 20 × 20; çizgi 1,5 birim, yuvarlak uç ve birleşim; vurgu çizgisi (köşe aracının yaptığı kenar) en çok 2,4 |
| İkon ailesi | büyük düğmenin ikonu ızgaranın %8–36'sına mürekkep koyar, 11–18 birim yer tutar, ızgaranın dışına çıkmaz (`icon_family_tests`) |
| İkonun yeri | tam piksel (`icon::snapped`): kesirli yerde GPU resmi pikseller arasından örnekler, çizgisi ikilenir ya da düşer |
| İkonun saydamlığı | `fill-opacity`, `stroke-opacity` ya da öğenin `opacity`'si; `opacity` dolguyu ve çizgiyi birlikte soldurur |
| Büyük düğme | ikon 32 px, çizgi 1,5 px (büyüyünce ağırlaşmaz); ad en çok iki satır, 50–100 px genişlik; ikon bölgesi bölünmüş düğmenin üst yarısı kadar, bütün adlar aynı çizgiden başlar |
| Küçük düğme | ikon 16 px, tek satır ad; satır 24 px, satırlar arası 1 px; sütunda üç düğme, sütunun düğmeleri en genişi kadar |
| Grup | iki yanında 5 px; düğmeler arası 2 px; ad satırı 17 px, adın iki yanında 14 px; aralarında 1 px çizgi; sağ altta “Diğer ▾”, adların renginde |
| Açılır işaret | dolu üçgen ▾ (10 px kutuda 7 × 4 px), adın renginde; listeyi açan her düğmede ve hep bir kelimenin yanında (katlanmış grup, hızlı erişim, sekme taşması, marka menüsü de). Seçim kutusunun ⌄'i alanın kendisinindir |
| Bölünmüş düğme | küçükte gövdeyle ▾ arasında 1 px dikey çizgi, ▾'nin iki yanında 3 px; büyükte çizgi yok, ▾ adın altında, iki yarı ayrı aydınlanır |
| Yalnız menü açan düğme | ▾ adın sağında, çizgisiz |
| Menü | her menü tek sütun; alt menü satırının yanında; düğmeden açılan 12'den uzun listenin başında arama satırı, sağ tık menüsünde yok |
| Çalışan araç | dolu vurgu zemini |
| Anahtar | basılı görünmez: ikonun sağ alt köşesinde 6 px nokta, açıkken dolu vurgu, kapalıyken soluk halka |
| Pasif | %38 soluk, ipucu nedenini ve çaresini söyler |
| Üzerine gelme | düğmenin kendi zemini; bölünmüş düğmede iki parça ayrı aydınlanır, çevresinde ince çizgi |
| Aramada gösterilen | bir an 2 px vurgu çerçevesi |

Resim sınamaları: `ribbon_grid_tests::screens` (her modülün her sekmesi 1024, 1372 ve 1920 px), `long_menu_tests::screens`,
`button_kind_tests::screens`, `passive_tests::screens` (`.run/gui-evidence/kullanim-9390` … `9393`).

### 7.3.2 Proje türleri

Bir proje ya **CAD** (teknik çizim) ya **CBS** (coğrafi bilgi sistemi) türündedir ([ADR 0165](docs/adr/0165-project-types-cad-gis.md), `app/workspaces.ts`, CLAUDE.md §4.12); Hibrit yoktur. Tür proje ayarıdır (`settings.workspace`); sahne, eksen ve açı düzeni ve şerit türe göredir, veri değişmez. Şeridinde olmayan komutlar komut satırından ve kısayoluyla iki türde de çalışır. Her türün kendi şeridi vardır (`app/ribbon.ts`: `CAD_RIBBON_TABS`, `GIS_RIBBON_TABS`):

- **CAD** (teknik çizim): Dosya, Giriş, modülün sekmeleri (Mimari ve Belge ve teslim; Arazi, Plan ve Ölçme; Arazi,
  Güzergâh, Koridor ve Ölçme), Ekle, Açıklama, Değiştir, Görünüm, Yönet, Çıktı. Giriş gündelik çizim, değiştirme ve
  açıklama araçlarını, katmanları ve geçerli özellikleri bir arada tutar; Değiştir bütün değiştirme araçlarını; Yönet
  stilleri, denetimleri, veriyi, otomasyonu ve eklentileri; Çıktı paftaları ve projeden çıkan her şeyi (yazdırma, yayın,
  dışa aktarma, paket).
- **CBS** (coğrafi bilgi sistemi): Dosya, Harita (gezinme, katman ekleme, seçim, sorgu, etiket, koordinat sistemi),
  Düzenle (düzenleme oturumu, çizim, şablonlar, katmanlar), Değiştir (değiştirme araçları, pano, alan işlemleri), Veri
  (katman, tablo, form, veri yapısı, ekler), Analiz, Ölçme, Görünüm, Yönet (kaynak, topoloji, denetim, stil, otomasyon ve
  eklentiler), Çıktı.

Duyurulan türler (3D Plan, Afet Analizi) “Yakında” yazar ve seçilemez. Türü sorulmamış proje (türlerden önce yazılan ya da eski Hibrit modunu taşıyan dosya) CBS gibi gösterilir.

- **Tür kartları** (`ui/settings/workspacePicker.ts`; Yeni proje, Proje ayarları → Genel, Uygulama ayarları → Yeni projeler, tür sorusu): seçilebilen türler yan yana kartlardır. Kartta 40 px zeminli resim (tür simgesi 28 px), ad (`--fs-md`, 600), amber alt başlık (ne olduğu), açıklama ve üç maddelik liste; sağ üstte seçim halkası. Seçilen kart amber çerçeve, yumuşak amber zemin, amber resim zemini ve dolu onay halkasıdır. Ayar pencerelerinde kartlar kısadır (açıklama ve liste yok). Klavye: ←/→ seçilebilen türler arasında gezer.
- **Yakında:** seçilebilen kartların altında, kesikli bir çizgiyle ayrılmış “Yakında” başlığı ve daha alçak, kesikli çerçeveli, saydam kartlar; sağda amber çizgili hap “Yakında”. Tıklanmaz; ipucu ne olacağını söyler. Tür sorusunda gösterilmez.
- **Tür sorusu** (`ui/settings/ProjectTypeDialog.ts`): kullanıcının açtığı proje (dosya, son dosya, kurtarma kopyası, bulut projesi) türsüzse açılıştan sonra bir kez sorulur. Başlık “Proje türü”, üstte projenin adıyla ne olduğunu söyleyen satır, altında CAD ve CBS kartları (Yakında'sız; Uygulama ayarları'nın yeni proje türü seçili), altta Sonra ve Seç. Seç türü projeye yazar (düzenlemedir, geri alma adımı değil; bulut projesinde ayarlarla gider); Sonra, Esc ve × türü sorulmamış bırakır, günlük CBS gösterildiğini söyler, sonraki açılış yine sorar. Başka çizim açılırsa soru cevapsız kapanır.
- **Durum çubuğu:** koordinat sisteminin solunda amber tür simgesi ve türün adı (600). Tıklayınca menü: başlık “Proje türü”, seçilebilen türler (radyo), ayırıcı, duyurulanlar soluk ve sağda “Yakında”. Aynı menü Görünüm → Proje türü'dedir.
- Tür değişince şerit yerinde yeniden kurulur; açık sekme kalıyorsa açık kalır. CAD'de sağ dokun İşlemler sekmesi gizlenir.
- **Masaüstü** (ADR 0052, 0165): her türün şeridi katalogdan gelir; durum çubuğunda tür işareti ve adı, tıklayınca aynı menü; tür sorusu aynı kartlarla.

### 7.4 Kayan araç kutusu

Kaldırıldı (2 Ekim, [ADR 0155](docs/adr/0155-web-ribbon-only.md)): her araç şeridin sekmelerindedir; aracın kısayolu, açıklaması ve fareyle kullanım adımları şerit düğmesinin ipucunda ve Komut ara'da görünür.

### 7.4.1 Komut şeridi

Bir komut çalışırken çizim alanının üst ortasında yüzen şerittir (`ui/shell/CommandBar.ts`). Fare kullanıcısı alttaki komut satırına bakmadan ne yapacağını buradan okur.

- **Sol sütun:** araç simgesi (amber) ve adı (600), beklenen adım (ana metin), köşeli parantezdeki notlar (üçüncül) ve **seçenek düğmeleri**. Düğmede seçenek adı, varsa şu anki değeri (amber) ve aynı işi yapan tuş (küçük tuş etiketi) yazar: `Yay Y`, `Kopya açık K`, `Son yarıçap 3.000 m Enter`.
- **Sağ sütun (sabit):** ince ayırıcıdan sonra fare hatırlatması: `Sağ tık` onayla / bitir, `Esc` çık.
- Seçim aracı boştayken şerit gizlidir; tutamaç düzenlenirken görünür.
- Alttaki komut satırı da aynı seçenekleri düğme olarak gösterir.
- Şerit bir tercihtir: Uygulama ayarları → Görünüm → Fare yardımcıları → **Komut şeridi** (`drafting.commandBar`), **varsayılan kapalı**. Sahibin gözlemi (26 Eylül): aynı adım ve seçenekler alttaki komut satırında daha derli toplu duruyor. Kapalıyken komut satırı şeridin yalnız kendisinde olanları da gösterir: **Nokta hesabı** düğmesi ve tek seferlik kenet etiketi (“Sonraki tık: Orta nokta” ×).
- Masaüstünde aynı şerit çizim alanının üst ortasında, açılır pencere zemininde yüzer (`apps/desktop/src/command_bar.rs`). Aynı tercihe bağlıdır; ayarı Uygulama ayarları → Çizim yardımcıları'ndadır. Masaüstünde basılı sağ tık menüsü henüz olmadığı için sağ sütunda yalnız `Sağ tık` onayla, `Esc` çık yazar. Şeridin üstüne yapılan tıklama alttaki çizime geçmez.

### 7.4.2 Fare yardımcıları

- **İmleç yanında değer girişi:** imlecin sağ üstünde, amber çerçeveli küçük bir kart; içinde eş aralıklı yazıyla (`--font-mono`) değer alanı ve altında kabul edilen biçimler (CBS'de `mesafe · Y,X · @dY,dX · @mesafe<semt`, CAD'de `mesafe · X,Y · @dX,dY · @mesafe<açı`; `--fs-2xs`, üçüncül renk). Kartın alt kenarı imlecin 8 px üstündedir; kilit çipleri eklendikçe yukarı uzar. Aracın kendi ölçü etiketi imlecin sağ altında kalır; ikisi çakışmaz. Çizim alanının sağ kenarında imlecin soluna geçer, üst kenarda aşağı kayar; alanın dışına çıkmaz.
- **Bilgi kartı:** imlecin sağ altında, panel zemininde; başlıkta tür ya da "Parsel 7" (600) ve sağda katman örneği ile adı; altında ince çizgiyle ayrılmış iki sütunlu değerler (etiket üçüncül, değer sağa yaslı). Fareyle etkileşmez (`pointer-events: none`). En çok 280 px × yazı ölçeği genişliğindedir, çizim alanından 16 px dar; uzun ad ve metin bu genişlikte, gerekirse kelime içinden satır atlar. Katman adı türün yanına sığmazsa altına iner ve orada satır atlar (örneği ilk satırda). Yer: imlecin 18 px sağı, 20 px altı; sağa sığmazsa aynı uzaklıkta soluna, alta sığmazsa üstüne geçer; sonra çizim alanının kenarından 8 px içeride tutulur (`ui/widgets/placeBeside.ts`).
- **Tek seferlik kenet etiketi:** komut şeridinde yumuşak amber zeminli "Sonraki tık: Orta nokta" ve × düğmesi.
- **Kilitler** (ADR 0166 §6): değer kartı bir kilidin değerini sorarken alanın solunda kilidin adı ("Uzunluk", "Açı", CBS'de "Semt", "Sapma"; vurgu renginde, 600) ve altında "Enter kilitler · Tab öbür değere geçer · Esc kapatır". Etkin kilitler alanın altında çiptir: kenet renginde (`--canvas-snap`) 1 px çerçeve, küçük kilit ikonu, eş aralıklı yazıyla "Uzunluk 12.000 m" ve × (üçüncül, üzerine gelince yüzey). Çizimde kilitli doğrultu başvurudan geçen, kilitli uzunluk başvurunun çevresinde kesikli (3/4 px, %85) kenet renginde çizgidir; Nesneye paralel ya da dik kilidin seçildiği kenar (ya da yay) kilit durdukça kenet renginde 2 px düz çizilir; kenar beklenirken imleç seçme biçimindedir; Dik açı durum çubuğunda Orto'nun yanında bir hücredir, kılavuz çizmez (önizlemenin kenarı dik açıyı gösterir); Referans noktası'nın ya da Yapım kipinin noktası kenet renginde 12 px çarpı ve sağ üstünde haleli “R” ile çizilir; kart kapalıyken imlecin sol üstünde kenet etiketi yazısında "Kilit: Uzunluk 12.000 m · Açı 45.0000°" (çerçeveli, yarı saydam zeminli). Komut satırında istemin yanında aynı sözler ve ×; satıra sığmayan seçenekler Diğer'e giderken bu çip ve tek seferlik kenetin “Sonraki tık” çipi satırda kalır. Kilit değişince (kartta Tab ya da Enter, çipin ×'i, menü) aracın önizlemesi ve ölçü etiketi imleç kıpırdamadan yeni noktayı gösterir.
- **Kenet simgeleri:** kenet türünün çizimdeki işareti (kare, üçgen, daire, eşkenar dörtgen, çarpı, dik açı, teğet, kum saati) düz çizgiyle, üzerinde durduğu geometri kesikli çizilir. Menülerde 16 px'tir.
- **Nesne izleme:** alınan izleme noktaları kenet renginde (`--canvas-snap`) 10 px'lik artıdır. Kilitlenilen hiza, noktadan başlayıp ekran kenarına kadar uzanan ince kesikli (3/4 px, %85) çizgidir. İmlecin sağ üstünde kenet etiketiyle aynı yazıda "İzleme 12.500 m < 90°" ya da "İzleme: kesişim" yazar.
- **Sağ tuş menüleri:** komut menüsünde başlık olarak aracın adı; önce Onayla/İptal, sonra aracın seçenekleri (sağda tuşları), sonra "Tek seferlik kenet" alt menüsü ve çizim yardımcıları. Tutamaç menüsü başlığı "Köşe 3" ya da "Kenar 2" biçimindedir.

### 7.4.3 İpuçları

İpucu zemini iki temada da koyudur (`--c-tooltip`). Mürekkebi tema metin jetonlarından değil, kendi jetonlarından alır: `--c-tooltip-text`, `--c-tooltip-text-2`, `--c-tooltip-line`, `--c-tooltip-accent`. İpucunun içine `--c-text*` ya da `--c-line` yazılmaz; açık temada koyu zeminde koyu yazıya dönüşür.

### 7.5 Dok panelleri

- **Yuva sekmeleri:** bir yuvanın panelleri yan yana sekmelerdir. Sekme başlığı kadar geniştir, ikonuna inmez, daralmaz; seçilince genişliği değişmez ([ADR 0806](docs/adr/0806-tabs-keep-their-width.md)). Sığmayınca şerit kayar: sağda `‹ ›` okları (her basış bir sekme), tekerlek de kaydırır, kesilen kenar zemine doğru solar; `⋯` bütün panelleri listeler; seçilen sekme görünür yapılır. Etkin sekmede 2 px vurgu alt çizgisi vardır.
- **Eylemler:** panelin eylem düğmeleri sekmelerin yanına sığarsa başlığın sağında, sığmazsa altında kendi satırındadır: sekmelerle karışmaz. Kısa bilgi ("13 katman", "#284") sığmazsa görünmez.
- **Başlık:** katlama oku, başlık (600), üçüncül meta ("13 katman", "#284") ve sağda simge düğmeleri.
- **Katman ağacı:**
  - Satır sırası: girinti, katlama oku, renk örneği ya da klasör, ad, nesne sayısı, göz ve kilit.
  - **Etkin katman** solda 2 px amber çubuk ve kalın adla gösterilir.
  - Gizli katmanın adı %45 saydamdır. Kilitli katmanın kilidi amberdir.
  - Çift tıklama etkin yapar, Boşluk gizler, F2 yeniden adlandırır, sağ tık bağlam menüsünü açar.
  - Göz, kilit ve renk düğmeleri tıklanınca klavye odağını almaz: Enter ve Boşluk ağaçta ya da çizimde kalır.
- **Öznitelikler** ([ADR 9254](docs/adr/9254-inspector-changes-first-facts-below.md)):
  - Üstte seçim satırı: türüyle ve sayısıyla seçilenin listesi, Özelliklerle seç ve geçici yalıtım düğmeleri. Seçilen şimdi değişmiyorsa altında uyarı renginde tek satır nedeni ve çözümü söyler ("Kilitli katmanda: değişmez. Kilidini Katmanlar panelinden açın.").
  - **Ana ölçüler:** onun altında bir ya da iki ölçü (önce alan, sonra uzunluk): sönük adı, eş aralıklı sayısı, sönük birimi. Kaydırmadan görünür.
  - **Değişenler üstte:** katlanabilir bölümler (Genel, Geometri, Öznitelik bilgileri). Değeri başka yerden gelen satır yerinde durur, sağında nereden geldiği sönük yazar ("Stilden", "Kattan"). Uyaran satır, onu düzelten satırların yanında ve uyarı rengindedir.
  - **Salt okunanlar altta, Bilgiler kısmında:** üstünde 10 px aralık ve koyu çizgi; başlığı bölüm başlığından bir basamak belirgindir (tablo başlığının zemini), sağında sönük "salt okunur" yazar. Bölümler gibi katlanır, açık başlar. Önce nesnenin ne olduğu ("Nesne türü"), sonra öbür salt okunanlar başlıksız; bütünüyle salt okunan bölümler kendi başlıklarıyla.
  - Açıklama satırı panelin genişliğindedir ve bütün okunur.
  - **Satır:** ad sütunu, ince sütun çizgisi, değer hücresi ve altında ince çizgi. Bütün ızgaralar (Öznitelikler, Nesne inceleyici, salt okunur ızgara) aynı satırı ve aynı bölüm başlığını kullanır; sütunlar tam pikselde durur. Üzerine gelinen satır bütünüyle hafifçe aydınlanır.
  - **Hücre (`Cell`, ADR 0804):** düzenleyici hücreyi çizgiden çizgiye doldurur, köşesizdir, küçük bir kutu olarak durmaz. Yazılabilir değer gömük zeminde, salt okunur değer panelin üstünde düz yazıdır: zemini olan değişir, olmayan değişmez. İmleçte zemin aydınlanır; düzenlenirken ya da listesi açıkken alan zeminini ve 1 px vurgu kenarını alır; geçersiz değerde kenar kırmızıdır. Yazı bu durumlarda bir piksel bile kaymaz. Enter kaydeder, Esc vazgeçer.
  - Evet/hayır gibi kısa seçimler parçalı seçimin hücre biçimiyle hücreyi paylaşır; yan yana iki sayı ince çizgiyle ayrılır.
  - Sayılar tabular yazılır, birim üçüncül renktedir.
  - Seçim yokken "Seçili nesne yok" ve yönlendirme metni, altında çizim özeti gösterilir.

### 7.6 Komut satırı ve alt panel

- **Komut satırı her zaman görünür.** Solunda istem durur: kalın araç adı ve ardından ne beklendiği, ör. "**Çizgi**: sonraki noktayı belirtin [Kapat (K) / Bitir (Enter)]".
- Girdi mono yazıyla gösterilir. Odaklanınca solda 2 px amber çubuk belirir.
- Yazarken öneri listesi çıkar: simge, başlık, takma ad (mono) ve kısayol.
- **Alt panel isteğe bağlıdır** (F2). Sekmeleri: Komut geçmişi (zaman, simge, metin), Koordinat listesi (Köşe, Y (sağa), X (yukarı), Kenar, Semt; CAD projesinde X (sağa), Y (yukarı) ve Açı; dipte alan ve çevre), Noktalar, Tablo, İstatistik ve Grafik (§7.17), Arama, Topoloji, Servis bilgisi, Uyarılar (okunmamış sayısı rozetle). Sekmeler sığmayınca etkin olmayanlar yalnız simgeleriyle görünür, adları ipucundadır.
- **Noktalar** (nokta editörü, [ADR 0153](docs/adr/0153-point-editor.md)): üstte iki gruplu araç çubuğu. Solda arama kutusu (200 px), katman seçici (170 px; "Bütün katmanlar" ve nokta taşıyan katmanlar sayılarıyla), "Yalnız seçililer" ve "Bağlı çizgiler izler" (açık). Sağda sayaç (`128 / 1204 nokta`, ikincil renk), İşlemler ▾, Satır ekle, Sil ve Göster: simgeli ikincil düğmeler, seçim yokken Sil ve Göster sönük. Dar panelde sağ grup ikinci satıra geçer ve sağa dayanır; düğme kesilmez. Altında yapışkan başlıklı tablo: Sıra (üçüncül), Ad (yarı kalın), Y (sağa), X (yukarı), Z, Kod, Katman; sayılar sağa dayalı ve tabular. Başlık tıklanınca sıralar, sıralı sütunun başlığında vurgu renginde ok. Seçili satır vurgu tonunda zemin ve solda 2 px vurgu çubuğuyla gösterilir (masaüstünde vurgu zemini).
  - Düzenlenen hücre (çift tık) hücrenin kendisidir: çizgiden çizgiye alan zemini ve vurgu kenarı, sayılarda sağa dayalı yazı; yazı yerinden oynamaz, açılınca değer seçilidir.
  - Satır ekle'nin taslak satırı tablonun en altındadır: vurgu tonunda zemin, Sıra hücresinde vurgu renginde yarı kalın "Yeni".
  - İşlemler ▾ menüsü hedefi başlıkta söyler ("3 seçili nokta", "Tablodaki 36 nokta"); her komut simgesi ve ikinci satırda ne yaptığıyla. Dört toplu işlemin altında ayraç, Dışa aktar (dışa aktarma simgesi) ve yalnız bu menüde İçe aktar (içe aktarma simgesi). Satırın sağ tık menüsü: başlık, Göster, ayraç, aynı komutlar (Dışa aktar dahil, İçe aktar hariç), ayraç, Sil; seçili olmayan satırda başlık noktanın adıdır ("Nokta 105").
  - Tablodan açılan koordinat listesi verme penceresinde ilk kapsam tablonun satırlarıdır: "Tablodaki (36)" ya da "Seçili satırlar (3)"; ardından Görünen katmanlar ve Tümü. İçe aktar'dan sonra açılan Çift noktaları ayıkla'da Ölçüt Aynı ad seçili, başlık "Aynı adlı 4 nokta", Tutulan'ın ipucu "İlki çizimdekini, Sonuncusu dosyadakini tutar; …".
  - Toplu işlemin penceresi (480 px): üstte hedefin kartı (nokta simgesi, yarı kalın sayı, altında ilk altı ad), değerler (Yeniden adlandır'da İşlem ve Önek yan yana), özet satırı (ne değişeceği, ilk değişiklik örnekle), altta Vazgeç ve Uygula. Çift noktaları ayıkla'nın penceresi 540 px: Ölçüt ve Tolerans (m, tabular) yan yana, altında Tutulan ve Bağlı çizgiler izler'in durumunu söyleyen ipucu; altta Çiftleri göster, Vazgeç, Ayıkla.
  - Çiftleri göster'de tablo grup grup durur, Sıra grubun numarasıdır; çubuğun sol grubunun sonunda vurgu tonunda, yarı kalın "Çiftler: 6 grup ×" çipi; basınca sorguya döner.
  - Toplu işlemlerin simgeleri kendilerinindir: Yeniden adlandır etiketli nokta, Sıralı numara ver üç noktanın üstünde "1 2 3", Katmana taşı katmana inen nokta, Çift noktaları ayıkla birleşen iki halka.

### 7.7 Durum çubuğu

- Hücreler: imleç koordinatı (tabular; CBS'de Y/X, CAD'de X/Y) │ son mesaj (5–9 sn görünür) │ seçim sayısı (amber) │ çizim yardımcıları │ ekran ölçeği (tıklanınca türün ölçekleri ve “Ölçek yaz…”; yazarken hücrenin yerinde “Ekran 1:” ve alan, Enter uygular, Esc bırakır) │ koordinat sistemi │ sunucu │ çizim motoru (en sağda; çip simgesi ve "WebGL2" / "WebGPU"; WebGPU'da simge amber; tıklayınca motor seçme menüsü).
- **Çizim yardımcısı düğmeleri** bir gösterge lambası taşır: kapalıyken boş kare, açıkken dolu amber kare. Metin kapalıyken üçüncül renktedir.
- Kenet, Çakışma ve Süzgeç'in sağ tık menüleri **işaret listesidir** (§7.2): türler ve katmanlar menü açıkken art arda işaretlenir. Süzgeç'in listesi Giriş › Seçim süzgeci ▾ ile aynıdır.
- **Pencere daralınca** hücreler, son mesaja kısa bir ileti sığacak yer (yazı boyunun 15 katı) kalana dek sırayla yer açar; her hücre ipucunu ve tıklamasını korur: çizim motorunun adı (çip simgesi kalır), koordinat sistemi hücresi (sekme satırında da vardır), ekran ölçeği, sunucu ve kayıt hücrelerinin yazısı (lambaları kalır), proje türünün adı (simgesi kalır), en sonda yardımcı düğmelerinin iç boşluğu. Koordinat, seçim sayısı ve yardımcıların adları her zaman görünür.
- **Sunucu hücresi** yuvarlak bir lamba taşır (yardımcıların kare lambasından ayrılsın diye): bağlıyken dolu yeşil (`--c-ok`), sunucu yokken boş halka ve üçüncül metin (Faz A'da olağan durumdur, hata rengi kullanılmaz), sözleşme sürümü uyuşmazken dolu amber (`--c-warn`). Tıklamak yeniden denetler; ipucu sürümü ya da nedeni yazar.
- **Kayıt hücresi** yalnızca bir bulut projesi açıkken görünür, sunucu hücresinin solunda durur ve aynı yuvarlak lambayı taşır. Yazısı ve lambası:
  - dolu yeşil “Buluta kaydedildi”: yalnızca sunucu yanıtladıktan sonra ve bekleyen bir şey yokken;
  - boş lamba, ikincil metin “Kaydedilecek: n” / “Kaydediliyor…”;
  - amber “Çevrimdışı: n bekliyor”;
  - kırmızı, dolu lamba “Çakışma: n” / “Kayıt hatası” / “Proje silindi” (başkası sildi) / “Erişim kaldırıldı” (paylaşım kaldırıldı); son ikisinde tıklamak ve `Ctrl+S` yerel dosyaya kaydettirir;
  - üçüncül metin “Salt okunur” (yalnız görüntüleme yetkisi; rol açıkken düşürülmüşse değişiklikler cihazda bekler, yetki dönünce gönderilir).

  Tıklamak işe yarayan sonraki adımı yapar: çakışmada çözüm penceresini açar, değilse hemen gönderir (`Ctrl+S` ile aynı). İpucu kurum › proje, son kayıt zamanı ve canlı bağlantının durumunu yazar. Sunucu hücresine tıklamak hesap menüsünü açar (giriş/çıkış, bulut projesi aç, buluta yükle, paylaş, bağlantıyı denetle).
- **Bulut pencereleri** (giriş, projeler, paylaşım, çakışma):
  - `dialog--cloud` sınıfını kullanır. Alan etiketleri üstte ve ikincil renktedir.
  - Hata satırı kırmızı ve `role="alert"`, ilerleme çubuğu amber ve 4 px'tir.
  - Proje listesinde satır seçimi ve çift tıklamayla açma vardır; seçili satır amber vurguludur.
  - Çakışma penceresinde birincil (amber) düğme güvenli seçenektir: “Sunucudakini al”. “Benimkini kaydet” ikincildir.
  - “Bulut projesi aç” penceresinin üstünde iki sekme (uygulamanın sekme biçimi): “Çalışma alanı” (seçilen kurumun ya da kişisel alanın projeleri) ve “Benimle paylaşılanlar” (başkalarının paylaştıkları; adın altında üçüncül renkte “Sahibi: … · alan”, sağda ikincil renkte rolünüz ve tarih).
  - Proje listesinin alt çubuğunda solda hayalet düğmeler: “Paylaş…”, “Yeniden adlandır…” ve “Sil…”. Seçili proje yoksa ya da yetki yoksa devre dışıdır ve nedenini ipucunda söyler (ör. “proje silme yetkiniz yok (project.delete)”). Üçü de listenin üstünde açılır ve bitince listeyi yeniler.
  - Silme penceresi ne olacağını madde madde söyler (listeden kalkar, açık tutanların kaydı durur, nesneler saklanır ve geri getirilebilir). Amber birincil düğmesi yoktur: odak “Vazgeç”tedir, silen düğme “Projeyi sil” kırmızı yazılı, çizgili düğmedir (`btn--danger`).
  - **Paylaşım penceresi** (`dialog--share`, 680 px): başlığın altında proje ve alanı; panel başlığı tonunda, mavi sunucu simgeli kutuda saklama biçimi (“Saklama: Yönetilen PostGIS veritabanı.”); “Kişi ekle” satırı (ad ya da e-posta alanı ve altında açılır menü gibi gölgeli öneri listesi, Rol, isteğe bağlı Bitiş, tek amber “Paylaş”), altında seçili rolün ne yaptığı ikincil renkte. “Erişimi olanlar” listesi: nötr yuvarlak baş harf rozeti, ad (500; kendinizse üçüncül “(siz)”), altında üçüncül renkte e-posta ve erişimin kaynağı (Proje sahibi, Paylaşım ve bitiş tarihi, Kurum politikası); sağda rol (değiştirilebilen paylaşımda açılır liste) ve “Kaldır” (onay penceresinde sorar) ya da değişmeyen erişimde kilit simgesi (ipucu nedenini söyler). Erişemeyen kişide rol yerine ⚠ ve “Erişemiyor”, kaynağın yerinde nedeni. Altta kurum politikası notu. Denetimler yalnız liste sunucudan geldikten sonra açılır.
    - İki sekme, her birinde tek amber düğme (ADR 0042): “Kişiler” yukarıdaki gibidir; “Davetler” e-posta, rol (Görüntüleyici varsayılan, en çok Düzenleyici) ve Geçerlilik (1–90 gün, 14 seçili) formu, altında “Kopyala” düğmeli tek gösterimlik bağlantı kutusu ve “yalnız şimdi gösterilir” uyarısı, en altta durum çipli davet listesi ve “Geri al” (onay penceresiyle). Kişi aramasında tam bir e-posta hiçbir üyeyle eşleşmezse öneri listesi “… adresine e-postayla davet gönder…” sunar.
  - **Projeye davet penceresi** (`?davet=` bağlantısıyla açılır, başlangıç ekranının yerine): bilgiler kutusunda proje, alan, rol ve misafir/üye; birincil düğme “Projeyi aç”; 403 sonrasında solda “Başka hesapla giriş yap”.
  - Açık projeye erişim kaldırılınca onay penceresi biçiminde “Projeye erişiminiz kaldırıldı” bildirimi çıkar: ne olduğunu, çizimin ve gönderilmemiş değişikliklerin cihazda kaldığını, yeniden erişim için kime başvurulacağını söyler; birincil yanıt “Yerel kopya kaydet…”, öbürü “Tamam”.

### 7.8 İpucu

- Başlık (600), kısayol tuşu ve açıklama (ikincil renk). Hazır değilse amber not eklenir.
- En çok 280 px × yazı ölçeği genişliğindedir; uzun başlık ve açıklama bu genişlikte, gerekirse kelime içinden satır atlar, kısayol tuşu bölünmez. İstenen yanda yer yoksa karşı yana geçer (sağ dokun satırı soluna, alttaki üstüne), sonra pencerenin kenarından 8 px içeride tutulur.
- 450 ms gecikmeyle açılır; bir ipucu kapandıktan sonraki 600 ms içinde komşu öğelerde anında açılır (şeritte gezinirken).
- Tıklamada ve basılı tutmada kapanır; öğenin açılır menüsü açıkken görünmez.
- Masaüstünde KentOS UI'nin `tip`'i aynı kurallarla çalışır ([ADR 0054](docs/adr/0054-desktop-draws-the-web-icons.md)).

### 7.9 Pencereler

- Karartılmış arka plan, 10 px köşe ve pop gölgesi. Başlık 16 px. Esc ve arka plana tıklama kapatır; pencerenin içine (yazıya, boşluğa) tıklamak kapatmaz.
- **Kapatma düğmesi isteğe bağlıdır** (`Dialog::on_close`, `Dialog::modal`; `Dialog::no_close` gizler; [ADR 0804](docs/adr/0804-one-control-height-cells-and-frames.md)). Başlığın sağında tam ekran düğmesiyle aynı karede durur. Pencereler × ile gelir; iki cevabı olan onay kutusu gelmez.
- **Boyutlanma:** ayrı bir kulakçık yoktur, çekilebildiğini çerçeve söyler. Sağ alt köşenin kavisi biraz kalın ve belirgindir; imleç bir kenara gelince o kenarın çerçevesi vurgu renginde aydınlanır, köşeye gelince kavis kısa kuyruklarıyla. Köşe yarıçapını izler; yüzen araç pencereleri de aynıdır.
- **Boy:** pencere içeriği kadardır, en çok kendi sınırı ya da uygulama penceresi kadar; sığmayınca gövde kayar, başlık ve alt çubuk hep görünür. Kaydırma çubuğu gövdenin yanında durur, içeriğin üstüne binmez. Sekmeli pencereler (ayarlar, yeni proje) sekme değişince boy değiştirmesin diye sabit boydadır. Masaüstünde `Dialog::scroll` ve `max_height` (KentOS UI).
- **Pencere açıkken uygulama kısayolları çalışmaz.** Tab pencerenin denetimleri arasında döner; arka plandakilere geçmez.
- **Ayrı pencere** (`Dialog::window`, [ADR 8060](docs/adr/8060-secondary-os-windows.md)): kullanıcının ana pencereden çıkarıp işletim sisteminin kendi penceresine aldığı pencere; ikinci ekrana taşınır. Destek uygulama genelidir: her pencere ortak sözleşmeyi (`windows::OwnWindow`, kılavuz §9.8) yazarak katılır; düğmeler, ipuçlarının biçimi, Esc ve Tab her pencerede aynıdır. İçerik aynıdır, kutu pencereyi doldurur; karartma, boyutlandırma çerçevesi ve tam ekran düğmesi yoktur, pencereyi işletim sistemi boyutlar. Ana pencere bu sırada serbesttir: kısayolları ve çizim alanı ana pencerede çalışır, ayrı pencerede yalnız pencerenin kendi tuşları (Esc, Tab, Ctrl+Enter). Pencereyi taşıyan düğmeler (`Dialog::header_button`: “Ayrı pencerede aç”, “Ana pencereye al”) başlığın sağında, tam ekran düğmesinin solunda durur; simgeleri ne yaptığını ipucuyla söyler.
- **Alt çubuk:** solda ikincil eylem (hayalet düğme), sağda "Vazgeç" ve birincil eylem. Birincil eylem, değişiklik yoksa devre dışıdır.
- **Tek birincil düğme** kuralı: bir yüzeyde yalnızca bir dolu amber düğme bulunur.
- **Liste ve ayrıntı** (`kentos_ui::widget::ListDetails`; liste ve ayrıntı kalıbının yan yana biçimi): bir koleksiyonu yöneten pencere (oda modülleri) solda listeyi, sağda seçilenin ayrıntısını gösterir. Liste sabit genişlikte, kendi içinde kayar; altında listenin kendi eylemi (yeni öğe) hep görünür. Ayrıntı: başlık, ad–değer çiftleri (`Pairs`; “A · B · C” satırı değil), öğenin eylemleri işledikleri şeyin hemen yanında, alt öğeler tabloyla (`Table`) ve seçilen alt öğenin eylemleri tablonun altında; silen eylem kırmızı çizgili düğmedir. Alt çubukta yalnız pencerenin kendi eylemleri durur (Çizimden seç, Kapat). Bileşenin yüksekliği sabittir: seçim değişince pencere zıplamaz, içerik ortada yüzmez, uzun liste ve ayrıntı kendi içinde kayar. Boş koleksiyonda ayrıntı bölmesi ne yapılacağını adım adım söyler. Pencerenin ayrı bir işi (Katları tekrarla) varsa parçalı seçimle (`Segmented`) ayrı bölümdür, aynı düzleme yığılmaz.
- **Form pencereleri** (ayarlar, katman stili, içe/dışa aktarma) × ve Esc ile sormadan vazgeçer: Vazgeç anlamındadır. **Kendi kaydı olan düzenleyiciler** (SVG çizim düzenleyicisi, sembol ve model tasarımcısı) yalnız kaydedilmemiş bir değişiklik varsa sorar; hiç değiştirilmemiş yeni bir çizim, sembol ya da model de sormadan kapanır. Kaydet'in yazamayacağı bir şey (görünür şekli olmayan çizim) için sorulmaz.

### 7.9.1 Onay penceresi

Uygulama bir şeyi yapmadan önce sorduğunda **tek yol budur** (`ui/widgets/confirm.ts`): soruyu soran pencerenin üstünde açılan küçük bir pencere. Durum satırında, menüde ya da satır içinde soru sorulmaz: orada gözden kaçar ve pencerenin kendi düğmeleriyle karışır.

- **Yerleşim:** başlık (sorunun konusu: “Kaydedilmemiş değişiklikler”, “Kitaplıktan sil”), bir iki cümle ne olacağını söyleyen metin, gerekirse madde madde sonuçlar (üçüncül renk). Genişlik en az 460 px × yazı ölçeğidir; yanıtlar sığmazsa pencere genişler, düğme hiç sıkışmaz, metin içeride kırılır.
- **Yanıtlar** alt çubukta, pencerelerin genel düzeninde: solda ayrı duran ikincil yanıt, sağda Vazgeç ve (varsa) tek amber birincil yanıt.
- **Kaydedilmemiş değişiklikler:** metin neyin değiştiğini adıyla söyler: “Yeni çizim” içinde kaydedilmemiş değişiklikler var. Pencere kapanırsa bu değişiklikler kaybolur. Solda “Kaydetmeden kapat”, sağda “Vazgeç” ve birincil “Kaydet ve kapat”. Odak birincildedir (Enter kaydeder); “Kaydetmeden …” hiçbir zaman varsayılan değildir. Başka bir çizime geçerken aynı soru “… devam et” der; satır içi sembolde “Uygula / Uygulamadan”.
- **Silme:** amber düğme yoktur; odak “Vazgeç”tedir, silen düğme kırmızı yazılı, çizgili düğmedir (`btn--danger`). Geri alınamıyorsa metin bunu söyler.
- **Esc, × ve arka plana tıklama** hiçbir şeyi değiştirmeyen yanıttır (Vazgeç) ve soran pencereye döner; oradaki çalışma olduğu gibi kalır. Soru açıkken ikinci bir tıklama arka plana düşer, yani yine Vazgeç'tir: hiçbir şey sormadan kapanmaz.
- Soru `alertdialog` olarak işaretlenir ve metni ekran okuyucuya başlıkla birlikte okunur.

### 7.10 Ayar pencereleri (Proje ayarları, Uygulama ayarları)

İki pencere aynı iskeleti (`SettingsShell`) kullanır ve kapsamlarını açıkça söyler:

| | Proje ayarları | Uygulama ayarları |
|---|---|---|
| Açılış | Dosya → Proje ayarları…, CRS düğmeleri | Araçlar → Uygulama ayarları…, `Ctrl+,` |
| Sol alttaki kapsam notu | kaydet simgesi + "Proje dosyasına kaydedilir" + dosya adı | ayar simgesi + "Bu bilgisayarda saklanır / Tüm projeler için geçerlidir" |
| Bölümler | Genel, Koordinat sistemi, Birimler ve hassasiyet | Görünüm, Kenetleme, Yeni projeler, Çizim motoru, Yapay zekâ (kullanıcının ajanları; bir ajan kendi Vazgeç ve Kaydet'iyle bu pencerenin üstünde açılan “Yapay zekâ ajanı” penceresinde düzenlenir), Ayar dosyası (dışa/içe aktar, varsayılanlara döndür, kaydın yeri) |

- **Yerleşim:** 940 px genişlik ve sabit yükseklik; bölüm değişince pencere zıplamaz. Solda bölüm menüsü (etkin bölümde 3 px amber çubuk ve amber simge), sağda başlık (19 px), bir satırlık açıklama ve gruplar.
- **Satır (`settingRow`):** solda etiket (14 px, 500) ve açıklama (üçüncül renk, en fazla 52 karakter satır), sağda kontrol.
- **Taslak mantığı:** değişiklikler Kaydet'e kadar uygulanmaz. Kaydet yalnızca fark varsa etkindir. "Bu bölümü varsayılana döndür" yalnızca o bölümün alanlarını sıfırlar.
- **Koordinat sistemi seçici:**
  - Üstte etkin sistem kartı; değişecekse kenarlık amber olur ve etiket "Kaydedince … atanacak" der.
  - Solda aranabilir liste: datuma göre gruplu; her satırda SRID kodu, ad ve kapsam; varsayılan olan etiketli.
  - Sağda parametre kartı: tür, datum, elipsoid, projeksiyon, orta meridyen, ölçek faktörü, sağa öteleme, kapsam ve eksen sırası notu.
  - Tam bir SRID yazılınca odak kaybolmadan seçilir. Tanımsız SRID için açık bir mesaj gösterilir.
  - Proje sistemini değiştirmek **"Koordinatlar dönüştürülmez"** uyarı notunu gösterir.
- **Kontroller:** bölümlü seçici (segmented; seçili dilim kabarık), switch (açıkken amber), adımlayıcı (− değer + birim), tema kartları (etkin temadan bağımsız renkli mini çalışma alanı), vurgu örnekleri (30 px daire: sol üst yarısı koyu, sağ alt yarısı açık temanın tonu; seçili olan işaretli ve halkalı, adı altında), yazı tipi kartları (kendi harfleriyle “Ağ Şı İ 123”, adı ve iki satırlık not), motor kartları (radyo, rozet: Varsayılan / Deneysel / Desteklenmiyor).
- **Birimler bölümünde "Önizleme" kartı** vardır: kesikli kenarlıkla koordinat, kenar, alan ve semt örneklerini canlı gösterir.
- **Yeni proje** (Dosya → Yeni proje…, `Ctrl+Alt+N`) bir sihirbazdır (§7.10.1).

### 7.10.1 Yeni proje sihirbazı

[ADR 0165](docs/adr/0165-project-types-cad-gis.md) §3; kuralları `fixtures/project/v1/wizard.json`'la tutulur.

- **Yerleşim:** 1040 px genişlik, sabit yükseklik (704 px × yazı ölçeği; adım değişince pencere zıplamaz). Solda adım rayı (236 px, panel başlığı zemini): her adımda 26 px'lik daire içinde numara (geçilmişse amber onay), adın altında o adımda seçilen (üçüncül renk, tek satır, sığmazsa üç nokta); etkin adımda 3 px amber çubuk ve dolu amber daire. Raydaki adıma tıklamak oraya gider. Sağda sayfa: başlık (`--fs-xl`), bir satırlık açıklama, gruplar; sığmazsa yalnız sayfa kayar.
- **Alt çubuk:** solda hayalet “Geri” (ilk adımda yok), sağda “Vazgeç” ve birincil “İleri”; son adımda birincil “Oluştur”. İlerlenemezse neden alt çubukta kırmızı yazılır.
- **1. Proje türü:** tür kartları (§7.3.2) kartın genişliğinde resimleriyle (`ui/settings/art/project-*.svg`; CAD: ölçülendirilmiş, delikli ve eksen çizgili parça; CBS: parseller, binalar, yol ve kuzey oku). Resmin vurgulu çizgileri soluk, kart seçilince amber olur. Çift tık ya da Enter sonraki adıma geçer. Yakında kartları altta.
- **2. Koordinatlar:** CBS'de il ve koordinat sistemi; CAD'de önce “Yerel” ya da “Gerçek koordinatlı” kartları, yerelde birim kartları (mm, cm, m; 42 px'lik işaret kutusunda birimin kısaltması, adı ve ne için olduğu), gerçek koordinatlıda CBS'nin il ve sistem seçimi. **İl:** arama kutusu (ad ya da plaka; Enter ilk bulunanı seçer) ve listesi (plaka kodu mono, ad). **Sistem:** ilin dilimi listenin başında amber “Önerilen” hapıyla, öbürleri datum başlıklarıyla; satırda SRID mono, ad ve kapsam. Başka il seçmek önerilen dilime döner. **Dilim şeridi:** 25.5°–46.5° boylamlar, yedi TM3 dilimi; seçilen sistemin dilimi amber, ilin adı ve işareti şeridin üstünde; dilime tıklamak onu seçer.
- **3. Ölçek ve ayrıntılar:** proje adı (açılışta seçili, yazmak yerine geçer; Enter Oluştur'dur), ölçek hapları (CAD 1:1–1:1.000, CBS 1:500–1:50.000; seçili hap dolu amber) ve “1:” başka ölçek alanı, çizim yazı tipi, kesikli çerçeveli **Özet** (tür, koordinatlar, birim, il, ölçek, katmanlar, açılış görünümü); açık çizime ne olacağını söyleyen not gerekirse altta.
- Oluştur'da kaydedilmemiş değişiklik sorusu sihirbazın üstünde açılır; oradaki Vazgeç sihirbaza döner. Seçilen tür ve yerel projenin birimi sonraki sihirbazın başlangıcıdır (Uygulama ayarları → Yeni projeler: Proje türü, Çizim birimi). Sayfa açılınca klavye il aramasına ya da proje adına geçer.

### 7.11 İşlem araçları (pencere ve araç kutusu)

- **Araç kutusu (İşlemler sekmesi):** üstte "Araçlar | Geçmiş (n)" bölümlü seçicisi, altında arama ("İşlem ara: numara, kenar, parsel…"; Türkçe harfler katlanır). Kategoriler ağaç satırıdır (simge, ad, araç sayısı); araç satırında simge ve ad vardır, **tek tıkla** pencere açılır, üzerine gelince simge amber olur. İpucu açıklamayı ve komut satırı takma adlarını gösterir.
- **Geçmiş satırı:** durum simgesi (başarılı yeşil, hata kırmızı, iptal ⚠), araç adı ve saat (tabular), özet (ikincil renk), altta süre ve "n nesneyi seç" (hayalet) ile "Yeniden aç" (küçük) düğmeleri.
- **Pencere:** 940 px, sabit yükseklik; ayar pencereleriyle aynı aile.
  - Sol form grupları: **Girdi**, **Ayarlar**, **Çıktı** ve katlanır **Gelişmiş ayarlar** (sayı rozetli). Grup başlığı ayar grubu gibidir (12 px, 600, alt çizgi).
  - Satır: solda etiket (14 px, 500), isteğe bağlıysa yanında üçüncül "isteğe bağlı", altında açıklama (üçüncül, 12 px); sağda 300 px kontrol sütunu. Nesne girdisi tam genişlikte yığılır: kapsam seçicisi (Seçili, Görünen, Tümü, Katman), canlı sayı ("✓ 68 kapalı alan; seçili nesneler"; boşsa ⚠ ve "Seçili nesneler arasında uygun nesne yok") ve uygun türler.
  - Hata alanın altında kırmızı simge ve metinle, alan kenarlığı kırmızı. Dokunulmamış alan hata göstermez; Çalıştır'dan sonra hepsi gösterilir ve ilk hatalı alana odaklanılır.
  - Sağ panel (`--c-panel-head`): kategori yolu, simge kutusu ve tek cümlelik açıklama (500), yardım paragrafları, kesikli kenarlıklı **Önizleme** kartı, dipte "Nerede çalışır" radyo listesi (Otomatik ve sağında üçüncül "şimdi: bu tarayıcıda"; Bu tarayıcıda; Arka planda (worker); olmayan yerler kesikli halkayla, seçilemez ve "yakında"; seçili radyo amber halka, motor kartlarındaki gibi) ve komut satırı takma adları (mono).
  - Alt çubuk: solda "Varsayılanlar" (hayalet), ortada durum (ilerleme çubuğu, ✓ özet + "Sonuçları seç" + "Geri al", ya da ⚠ düzeltilecek alan sayısı; en çok iki satır), sağda "Kapat" (çalışırken "Durdur") ve tek birincil düğme "▷ Çalıştır".
- **Tür süzgeci:** nesne girdisinde iki ya da daha çok tür varsa sayının altında "Türler" ve her tür için hap düğme ("✓ Kapalı alan 118"). Açık hap yumuşak amber zemin ve amber çizgiyle, kapalı hap üstü çizili ve çizgisiz gösterilir.
- **Alan seçici:** yazılabilir alan ve sağında ok düğmesi; menü nesnelerdeki alanları sayılarıyla listeler. Altında üçüncül bir satır sonucu söyler: "16 nesnede var; değeri değişir." ya da "Yeni alan: nesnelere eklenir."
- **İfade alanı:** tam genişlikte tek satır, mono yazı; sağında ε düğmesi İfade oluşturucu'yu açar (§7.16). Altında solda "Alanlar" ve en çok altı alan hapı (fazlası "+n" menüsünde; tıklamak imlecin yerine ekler, gerekirse köşeli parantezle), sağda "Değişkenler" ve "İşlevler" menüleri (her öğede açıklama satırı). En altta canlı sonuç: ✓ "16 / 340 nesne koşulu sağlıyor." ya da "İlk nesnede (10): “472.26”."; eksik alan varsa ⓘ ile söylenir. Hata varsa önizleme gizlenir, hata alanın altında konumuyla yazar.
- **Arka planda çalışma:** durum satırı "Arka planda çalışıyor; sayfayı kullanmaya devam edebilirsiniz." der; Kapat düğmesi "Durdur" olur. Geçmişte süre satırına ", arka planda" eklenir.
- **Seçim sonucu:** seçim üreten araçta alt çubuk "Seçime yakınlaştır" sunar, "Geri al" sunmaz (belge değişmedi).
- **Nokta parametresi:** değer tabular koordinat olarak yazılır, yanında "Haritadan göster" düğmesi; pencere kapanır, komut satırı "…: haritada bir nokta gösterin ya da Y,X yazın" der, nokta alınınca pencere aynı değerlerle döner.
- **Ayrı pencerede** (§7.9): başlıktaki “Ayrı pencerede aç” aracı kendi penceresine alır; araç oradan çalışır, ilerleme, Durdur ve sonuç çizimin üstündeki gibidir, sonuç ana penceredeki haritada hemen görünür. “Ana pencereye al” geri getirir; seçim hatırlanır, sonraki araçlar da aynı biçimde açılır. Ayrı pencerede “Sonuçları seç” ve “Grafik” pencereyi kapatmaz (haritayı örtmüyor). Haritadan nokta ya da nesne seçilirken pencere ana pencerede ne istendiğini söyler (Vazgeç, nesnelerde Bitti), klavye ana pencereye geçer; seçim bitince form geri gelir.

### 7.12 Model tasarımcısı

- **Pencere:** 1400 px genişlik, ekran yüksekliğinin %92'si. Üç sütun: solda parçalar (236), ortada diyagram, sağda ayarlar (340). Başlık modelin adını ve kaydedilmemişse "•" işaretini taşır.
- **Diyagram zemini** alan tonudur (`--c-field`), üzerinde yakınlaşmayla ölçeklenen nokta ızgarası. Boş alan sürüklenir (el imleci), tekerlek yakınlaştırır; sağ altta Uzaklaş, Yakınlaş, Tümünü göster.
- **Kutular:** panel zemini, güçlü çizgi, 6 px köşe. Girdi kutusu soldan 3 px mavi (`--c-info`) kenar ve mavi simgeyle "sorulan değer" olduğunu söyler; adım kutusu aracın simgesini taşır. İki satır: ad (600) ve üçüncül bilgi ("Girdi: Nesneler", "2 bağlantı"). Seçili kutu amber çerçeve alır; sorunlu adım kesik turuncu kenarla ve ⚠ ile ilk sorununu yazar. Bırakma hedefi amber halkayla gösterilir.
- **Portlar:** kutunun sağında içi boş halka (üzerine gelince amber dolar, artı imleç); adımın solunda küçük dolu nokta. Bağlantılar üçüncül renkte eğridir, ortalarında beslenen parametre yazar (zemin renginde halkalı yazı); seçili kutuya giren ya da çıkan bağlantılar amberdir, sürüklenen bağlantı kesikli amber.
- **Sol:** "Girdi ekle" iki sütunlu düğmeler (mavi simge), araçlar kategori başlıklarıyla; araç satırı sürüklenebilir (tutma imleci, sürüklerken imleci izleyen amber çerçeveli etiket). Dipte kısa bir kullanım notu.
- **Sağ:** üstte simge kutusu, tür başlığı ve açıklama; bölüm başlıkları ayar grupları gibidir. Satırlarda etiket üstte, denetim altta ve tam genişliktedir. Parametre kaynağı açılır listedir; girdi ya da çıktıya bağlıysa kenarı mavidir. Silme düğmeleri kırmızı yazılı hayalet düğmedir.
- **Alt çubuk:** solda "Düzenle" (hayalet), ortada durum, sağda Kapat, "Kaydet ve çalıştır…" ve tek birincil "Kaydet". Kaydedilmemiş değişiklikle kapatırken onay penceresi sorar (§7.9.1); model silme de onay penceresindedir.

### 7.14 Stil pencereleri (stil yöneticisi, sembol tasarımcısı, katman stili)

- **Aile:** model tasarımcısıyla aynı: yan sütunlar `--c-panel-head`, çalışma alanları `--c-field`; semboller çizim alanının "kâğıt" renginde (`--canvas-bg`) çizilir, haritada nasıl görünecekse öyle. Amber yalnızca seçili kart, seçili katman satırı ve odak içindir.
- **Stil yöneticisi:** 1240 px; üstte arama kutusu (simgeli), tür seçici ve sağda Yeni sembol, İçe aktar, Dışa aktar (küçük düğmeler). Sol ağaçta kaynaklar (Sistem kilit simgesiyle), sağda sayı (üçüncül, tabular). Kartlar 132 px'lik ızgara: resim ve en çok iki satır ad; seçili kart amber çerçeve. Aramada karta kaynak rozeti eklenir (Kitaplığım mavi, Proje yeşil). Sağ sütunda büyük önizleme ve altında geometri seçici, ad, tür ve kaynak rozeti ("Sistem · salt okunur"), alanlar (etiket üstte, üçüncül), eylem düğmeleri. Silme onay penceresinde sorulur (§7.9.1). Seçme kipinde tek birincil düğme "Seç"tir.
- **Sembol tasarımcısı:** 1320 px, üç sütun (270 / önizleme / 360). Katman satırında kutu, tür (500) ve özet (üçüncül, tek satır); alt katmanlar 18 px içeride. Önizleme alanı kesikli olmayan ince çerçeveli kâğıttır; üst çubuk iki uçludur ([ADR 9121](docs/adr/9121-style-editor-strips.md)): solda taslağın geçmişi (Geri al, Yinele) ve örnek geometri seçici, sağda yakınlaştırma ("1 mm = 4.0 px") ve 1:1; dar ortada seçici kendi satırına iner. Katman listesinin altında yalnız seçili katmanın eylemleri (yukarı, aşağı, çoğalt, sil; Ctrl+↑, Ctrl+↓, Ctrl+D, Delete). Form satırlarında etiket üstte, denetim altta; iki kısa alan yan yana (`sdf__pair`). Etiket satırı her alanda aynı boydadır; "ƒ" düğmesi etiketin hemen ardındadır (yandaki alanın etiketine yapışmaz), denetim sütunun bütün genişliğini alır; birim (mm, °, %, adet) sabit genişlikte bir yerde durur, alanlar alt alta hizalanır. "ƒ" basılıyken amber tonludur; ifade alanı mono yazılır. Kapalı efektlerin kutuları ikişer ikişer dizilir, açık efekt kendi satırında değerleriyle durur. Alt çubukta Ad ve Kategori alanları, durum, Vazgeç ve birincil Kaydet (satır içi kipte Uygula).
- **Katman stili:** 980 px; üstte işleyici seçici ve nesne sayıları, altında seçilen türün paneli. Tablolar ince satır çizgili, sayılar sağa dayalı ve tabular. Sembol yuvası 64 × 36 px resim ve altında küçük ad; eksik kitaplık sembolünde kırmızı çerçeve. Kurallar kartlar halindedir, alt kurallar 22 px içeride; ifade hatası kuralın altında kırmızı yazılır. Alt çubukta durum (uygulanmamış değişiklik amber), Vazgeç, Uygula ve birincil Tamam.
- **SVG çizim düzenleyicisi:** 1320 px, üç sütun (210 / çizim / 330). Solda araç düğmeleri (simge, ad, sağda tuş; seçili araç amber tonlu) ve altında şekil listesi (öndeki üstte; göz, kilit (kilitliyken amber, değilken soluk), ad (çift tıkla yeniden adlandırılır), grupta ▣; sürüklenen satır soluk, bırakılacak yer 2 px amber çizgi). Ortada alan tonunda çalışma yüzeyi, üzerinde gölgeli kâğıt ve ince ızgara; üstte ve solda 18 px cetvel (panel başı zemini, üçüncül çentik ve rakam, tuvalin boyu amber çizgi). Kılavuzlar ince mavi (`--c-info`) çizgi, cetvele sürüklenirken kırmızı kesikli (silinecek); çift tıkla açılan küçük kutu açılır menü gibi gölgeli. Seçim kutusu kesikli amber, tutamaçlar 8 px kare, döndürme düğmesi üstte daire; düğümler türüne göre: köşe baklava, yumuşak ve simetrik kare, otomatik daire (seçili dolu); kollar amber daire. Kenet işareti yeşil (`--canvas-snap`) ve ana çizim alanının biçimlerinde (düğüm kare, yumuşak düğüm baklava, parça ortası üçgen, merkez daire, kesişim çarpı, dik açı, teğet üstü çizgili daire), türün adı sağ üstte zemin haleli küçük yazıyla. Önizlemeler (köşe yuvarlama, dizi kopyaları) amber kesikli hayalet ya da soluk kopya; yuvarlanacak köşe amber halka ve yanında "R 3". Ölçü çizgisi amber, uçlarda nokta, değer ortada amber yazı; yolun parça boyları ikincil yazı. Seçilen merkez noktası mavi artı ve halka. Sağda sekmeler (Özellikler | Hizala | Dönüştür | Dizi; uygulamanın sekme biçimi, seçili olanın altında amber çizgi); çokgen aracının ve düğüm aracının ayarları üstte amber tonlu kutuda; basılı düğmeler (düğüm türü, köşe kipi, kilit, sabit nokta ızgarası) amber tonlu. Dokuz noktalı sabit nokta ızgarası 20 px kareler. Çizimin üstündeki çubuk iki uçludur ([ADR 9121](docs/adr/9121-style-editor-strips.md)): solda Geri al ve Yinele, ince bir ayraçtan sonra "Dosya ▾" (Altlık…, Bitmap izle… ve Dışa aktar… bu menüdedir, çubukta ayrı düğmeleri yoktur) ve yazılı Kaynak anahtarı (açıkken amber tonlu), sonra düzenleme menüleri ("Yol ▾", "Nesne ▾", "Seç ▾"; öğelerde tuş ve açıklama satırı); sağ uçta Kenet (açıkken amber tonlu; yanındaki ▾ türleri işaretli listeler) ve Cetvel anahtarları ile yakınlaştırma. Dar pencerede sol uç grup grup sarar, sağ uç ilk satırda kalır. Kutu grubunda X, Y, Genişlik ve Yükseklik tek ızgaradır; "Oranı koru" altlarında kutudur (Dönüştür'deki gibi). Yakınlaştırma etiketi tuvalin gerçek ölçeğini gösterir (sığdır, düğmeler, tekerlek). Tuvale dosya sürüklenince çerçeve amber kesikli olur; bırakılan görüntü için imleçte iki seçenekli menü (İzleme altlığı yap, Bitmap izle…) açılır.
  - **İzleme altlığı:** kâğıdın üstünde, ızgaranın ve şekillerin altında yarı saydam görüntü. Altlık varken çubuğun altında ince şerit (panel başlığı tonu): ad (üçüncül, 600), göz ve kilit simge düğmeleri (basılı durum amber), saydamlık kaydırıcısı ve yüzdesi (tabular), Konum…, Sığdır, "Dosyada sakla" kutusu, İzle…, çöp kutusu. Kilitsizken görüntünün üstünde imleç taşıma imlecidir.
  - **XML kaynağı:** tuvalin altında, yüksekliğin %38'i (üst kenarından sürüklenir). Başlıkta "SVG kaynağı", durum notu (üçüncül; hata kırmızı: "Satır 6, sütun 7: …"), Geri al, birincil küçük Uygula, kopyala ve kapat simgeleri. Solda panel başlığı tonunda satır numaraları, sağda mono yazı (`--fs-xs`, satır 1.55); seçili şekillerin öğeleri amber yumuşak zeminli ve amber çizgili vurgudur.
  - **Dosya pencereleri** (üst üste açılır, `dialog--svgfile`): içe alma 820 px ve dışa aktarma 760 px iki sütun (solda kâğıt renginde önizleme ve altında boyut/ad satırı, sağda form); içe almada renkler küçük renk kutulu "çip"lerdir (seçili amber çerçeve), özet kutusunda alınanlar yeşil onay, atlananlar amber uyarı simgesiyle; PNG saydam zemin önizlemesi dama desenlidir. Bitmap izle 1000 px: solda 480 px önizleme (görüntü %30, iz mürekkep renginde) ve altında sayılar, sağda 320 px kaydırıcılar (etiket üstte, değer sağda tabular, altında tek satır açıklama). Belge özellikleri 500 px, Farklı kaydet 440 px, altlığın konumu 360 px.
- **Üst üste pencere:** sembol seçici ve tasarımcı, açıldıkları pencerenin üstünde durur (`Dialog` `stack`); yalnızca en üstteki tuşları alır, kapanınca alttaki kaldığı yerden sürer.

### 7.15 Dosya alışverişi pencereleri (içe ve dışa aktarma)

- **Aile:** `dialog--io`, bulut pencereleriyle aynı dil: alan etiketi üstte ve ikincil renkte (`--fs-xs`), denetim altında, gerekiyorsa altında üçüncül bir ipucu satırı. Bir satırdaki alanlar üstten hizalanır. Stil dosyası (`styles/io.css`) pencerelerle birlikte yüklenir, başlangıçta değil.
- **Dosya satırı:** en üstte panel başlığı tonunda kutu; açma simgesi, dosya adı (600) ve altında üçüncül bilgi satırı ("3 veri satırı, UTF-8, ilk satır başlık").
- **Koordinat listesi içe aktar** (860 px):
  - Seçenek satırı: Ayırıcı (açılır liste; "Otomatik: boşluk" bulduğunu söyler), Ondalık ayırıcı (Nokta | Virgül), İlk satır (Başlık kutusu), Sütun sırası (Ad Y X Z | Ad X Y Z | Y X Z | X Y Z; eşleşmeyen özel sırada hiçbiri seçili değildir).
  - Önizleme tablosu: alan zemini, 260 px'e kadar, başlık yapışkan. Her sütunun başında rol seçici (Ad, Y (sağa), X (yukarı), Z, Kod, Alınmaz); başlıklı dosyada seçicinin üstünde üçüncül renkte sütunun adı. Satır numarası üçüncül ve sağa dayalı, sayılar tabular; "Alınmaz" sütunu üçüncül. Durum sütununda nokta satırında yeşil onay, nokta olmayan satırda amber ⚠ ve nedeni; o satırın hücreleri üçüncül renkte.
  - Özet kutusu (panel başlığı tonu): yeşil onayla "n nokta alınacak.", amber ⚠ ile nokta olmayan satırlar (ilk beşi numarasıyla), ⓘ ile aynı adlı noktalar ve kapsam ("Kapsam: Y (sağa) … – …, X (yukarı) … – …"), amber ⚠ ile ipuçları (Y ve X yer değiştirmiş olabilir, değerler derece gibi).
  - "Bu koordinatlar hangi sistemde?": datuma göre gruplu açılır liste, projenin sistemi seçili ve ", projenin sistemi" ekli; altında üçüncül not "Koordinatlar olduğu gibi alınır; dönüştürülmez, yuvarlanmaz." Başka bir sistem seçilince uyarı kutusu (**Koordinatlar dönüştürülemez.** …) çıkar ve birincil düğme devre dışı kalır.
  - Hedef katman (Yeni katman ya da var olan katmanlar; kilitliler seçilemez ve "(kilitli)", gizliler "(gizli)" yazar) ve yeni katmanın adı (varsayılan dosya adı).
  - Alt çubuk: solda hayalet "Başka dosya…", ortada durum ("Dosya okunuyor…", hata kırmızı), sağda "Vazgeç" ve birincil "İçe aktar".
- **DXF içe aktar** (900 px):
  - Dosya satırının bilgi satırı dosyanın sürümünü, kodlamasını ve birimini söyler ("Sürüm: DXF 2000 (AC1015), Karakter kodlaması: Windows-1254 (Türkçe), Birim ($INSUNITS): metre").
  - Katman tablosu (önizleme tablosu gibi): başta bütün katmanları seçen ve her satırda katmanı alan onay kutusu, katman rengi örneği ve adı, nesne sayısı (tabular, sağa dayalı) ve "Nereye" sütunu üçüncül renkte: "“Parsel” katmanına eklenir", "yeni katman, gizli" ya da (satır hata tonunda, kutusu devre dışı) "“Parsel” katmanı kilitli; alınmaz. Kilidini Katmanlar panelinden açın.".
  - Özet kutusu: yeşil onayla "n nesne alınacak: 12 çizgi, 3 yay …" ve kaç yeni katmanın dosya adlı grupta kurulacağı; ⓘ ile dönüştürülenler (bloklar patlatıldı, ölçüler çizgi ve yazıya patlatıldı, tarama yayları parçalandı …), amber ⚠ ile alınmayanlar (tür, sayı, neden ve ilk satır numaraları); kapsam satırı.
  - Altında aynı "Bu koordinatlar hangi sistemde?" sorusu; alt çubuk koordinat listesindekiyle aynı.
- **GeoJSON ve Shapefile içe aktar** (900 px): DXF'inki gibi; katman tablosunun başlığı "Katman", "Nereye" yeni katmanda yalnız "yeni katman" der. Koordinat sistemi sorusu özetten önce gelir: dosyanın dediği sistem seçili gelir ve listede ", dosyanın dediği" eklidir; altında dosyanın beyanı üçüncül satırda ("Dosyanın .prj'si: “TUREF_TM36” (EPSG:5256)."). Beyan okunamazsa liste "Sistemi seçin…" der, ⓘ notu seçmeyi ister. Dosyanın dediğinden başka sistem seçilince amber uyarı, koordinatlar seçilen sistemde olamayacak gibiyse (derece aralığı ile metre) ikinci amber uyarı çıkar. Shapefile'da dosya satırı bulunan parçaları söyler (".shp, .dbf, .shx, .prj"), özet kullanılmayan dosyaları; birden çok katmanlı `.zip`'te dosya satırının altında "Arşivdeki katman" açılır listesi (katmanın arşivdeki yolu) ve üçüncül ipucu.
- **GeoJSON dışa aktar** (820 px): DXF dışa aktarınınki gibi kapsam ve katman tablosu ("GeoJSON'da" sütunu: `kentos.layer: “Parsel”`); özet RFC 7946 olup olmayacağını yeşil onay ya da amber uyarıyla, örneklenecek eğrileri, taramaları, halka yönünü, yazılmayanları ve öznitelikleri ⓘ ile söyler.
- **Koordinat listesi dışa aktar** (720 px): Yazılacak noktalar (Seçili | Görünen katmanlar | Tümü, sayılarıyla; boş kapsam seçilemez), Biçim (NCN, TXT, CSV `;`, CSV `,`), Sütun sırası, İlk satır (başlık), Karakter kodlaması (UTF-8 | Windows-1254); özet kutusunda yazılacak nokta sayısı ve kotsuz ya da adsız noktalar. Birincil düğme "Dışa aktar…" kaydetme penceresini açar.

### 7.16 İfade oluşturucu

İfade alan her alanın yanındaki **ε** düğmesi (simge düğmesi, ipucu “İfade oluşturucu…”) açar. Açıldığı pencerenin üstünde durur (`Dialog` `stack`). Masaüstü `apps/desktop/src/gis/expression/`; dil hizmetleri tek çekirdektir (`kentos_expression::editor`, [ADR 0100](docs/adr/0100-expression-engine.md) §5).

- **Pencere:** 1180 px (yazı ölçeğiyle), 720 px yükseklik; başlık “İfade oluşturucu · <alanın adı>”. Üç sütun: solda düzenleyici, ortada ağaç (248), sağda yardım (300). Yan sütunlar `--c-panel-head`, düzenleyici alan tonunda; sütunlar ince çizgiyle ayrılır.
- **İşleç düğmeleri** düzenleyicinin üstünde tek sırada: `=` `!=` `<` `>` `+` `-` `*` `/` `^` `||` `(` `)` ve `ve` `veya` `değil` (sözcükler anahtar sözcük renginde). Tıklamak imlecin yerine ekler; işleç iki yanında birer boşlukla gelir, orada zaten boşluk varsa ikilenmez. Düğme odağı almaz, düzenleyicinin seçimi kalır.
- **Düzenleyici:** çok satırlı, mono (`--fs-sm`, satır 1,6). Sözdizimi renkleri `--c-syn-*` jetonlarıdır: alan mavi, `$` değeri camgöbeği, işlev eflatun, anahtar sözcük (ve, veya, değil) pembe, sayı ve doğru/yanlış/boş turuncu, metin yeşil, işleç ve parantez ikincil gri; dilin bilmediği ad (`$yok`, `yok(…)`) ve anlamsız karakter hata kırmızısı. Renkler vurgudan ve durum renklerinden ayrıdır; iki temada ayrı tonlar (`tokens.css`). Hata dalgalı kırmızı, uyarı (nesnelerde olmayan alan) dalgalı turuncu altı çizgiyle; hata metnin sonundaysa son karakterden sonra kısa bir dalga. İmlecin yanındaki parantez ve eşi hafif zeminle, eşi olmayan parantez kırmızı çerçeveyle işaretlenir. Seçim yumuşak vurgudur.
- **Öneri listesi:** bir ad yazılırken (harf, `$`, `[`) kendiliğinden, Ctrl+Boşluk ile her yerde açılır; açılır menü görünüşünde, yazılan kelimenin altında. Satırda ad (sözdizimi renginde, mono), bulunduğu öbür ad küçük çerçeveli etiketle (`round` → yuvarla), sağda üçüncül renkte ayrıntı (işlevin imzası, alanın türü, değerin ne olduğu). ↑/↓, Sayfa tuşları gezer; Enter ya da Tab alır (işlev parantezleriyle gelir, imleç aralarında); Esc yalnız listeyi kapatır. Liste açıkken sağdaki yardım seçili öneriyi anlatır.
- **İmza satırı:** imleç bir çağrının içindeyken düzenleyicinin altında imza (mono, ikincil) ve yazılmakta olan argüman 600 kalınlıkta; yanında argümanın açıklaması (üçüncül, sığmazsa üç noktayla, tamamı ipucunda).
- **Durum satırı:** hata kırmızı simge ve konumuyla (“8. karakterde: …”), uyarı turuncu ⚠ ile ve ikincil metinle (birden çoksa “(n uyarı daha)”); geçerli ifadede boştur. Hata varken Tamam devre dışıdır (boş metin hata sayılmaz).
- **Önizleme:** kesikli kenarlıklı kart (işlem penceresindeki gibi): “Önizleme”, değer (mono; metin tırnak içinde, sayı dilin yazdığı gibi, doğru/yanlış, boş) ve sağda “Nesne ‹ 3 / 340 › Kapalı alan 12” (sayılar tabular). Değer, ifadenin çalışacağı nesnelerin o sıradakinde hesaplanır (`$sıra` sırasıdır). Nesne yoksa “Önizleme için nesne yok.”, hata varken “—”.
- **Ağaç:** üstte arama (“Ara: alan, işlev, değişken…”; Türkçe harfler katlanır, İngilizce adlar da bulunur), altında gruplar alfabetik: Alanlar ve değerler, Değişkenler, Dönüşümler, Geometri, İşleçler, Koşullar, Matematik, Metin. Grup satırı açma oku, ad (600) ve sağda sayı (üçüncül, tabular); başta yalnız alanlar açıktır, arama bütün eşleşen grupları açar. Öğe satırında ad mono ve sözdizimi renginde; alanın yanında türü (üçüncül). Tek tık yardımı gösterir, çift tık ya da Enter imlecin yerine ekler: seçili metin varsa işlev onu argüman alır (`yuvarla($alan)`), alan gerekirse köşeli parantezle girer. Klavye: ↑/↓, → grubu açar, ← kapatır ya da gruba çıkar; aramada ↓ ağaca iner, Enter ilk bulunanı ekler.
- **Yardım:** grup (üçüncül), ad (600), alan tonunda kutuda sözdizimi renkli imza, açıklama; “Argümanlar” (ad mono, isteğe bağlı olanın altında üçüncül “isteğe bağlı”), “Örnekler” (renkli ifade ve altında “→ sonuç”), “Öbür adları”. Alanın yardımı türünü ve kaynağını söyler, altında “Değerler”: küçük düğmeler “Örnek değerler (10)” ve “Tüm değerler”; liste alan tonunda, mono, Türkçe sıralı (hepsi sayıysa sayı sırasıyla); çift tık ya da Enter değeri dilin yazdığı gibi ekler (metin tırnakla). Hiçbir şey seçili değilken kısa bir kullanım notu ve tuşlar.
- **Alt çubuk:** solda üçüncül tuş notu “Ctrl+Boşluk: öneriler · Ctrl+Enter: Tamam”, sağda Vazgeç ve birincil Tamam. Tamam metni alana yazar; Vazgeç, Esc, × ve arka plan alanı değiştirmez (form penceresi, sormaz).
- **1100×650'de** aynı düzen: işleç düğmeleri tek sıraya sığar, kesilen yazıların tamamı ipucundadır.
- **Metin | Akış** ([ADR 0101](docs/adr/0101-expression-flow.md)): işleç düğmelerinin üstünde iki sekme (ε Metin, akış simgesiyle Akış; etkin sekmenin altında amber çizgi). Akış aynı metnin düğümleridir, düzenleyicinin yerinde durur; pencere büyür (en çok 1400 × 880), ağaç 224, yardım 256 px'e daralır. Oluşturucu son kullanılan görünümde açılır.
  - **Tuval:** alan tonunda, noktalı ızgara (20 px); sağ altta Uzaklaş, Yakınlaş, Tümünü göster. Boşken üstte bilgi notu (“Ağaçtan bir öğeyi buraya sürükleyin …”), metin okunmuyorsa kırmızı not.
  - **Düğüm:** 140 px, köşeler 7 px, panel zemini, 1 px çizgi, üstte 3 px türün sözdizimi rengi (alan mavi, `$` camgöbeği, sayı ve sabit turuncu, metin yeşil, işlev eflatun, işleç gri, sözcük pembe, Sonuç amber). Başlık mono 600, türün renginde (işleçler düz mono, biraz büyük); altında girişler (22 px satır: solda nokta, ad, sağda tür etiketi ya da okunma notu ⓘ), en altta değer satırı (“= 600”, üçüncül mono). Sabitin değer satırı yoktur. Seçili düğüm amber çerçeve, hatalı kırmızı, uyarılı turuncu (başlıkta işaretiyle); sonuca bağlanmamış düğüm kesik kenarlı.
  - **Port ve kenar:** değerin türünün renginde (sayı turuncu, metin yeşil, koşul pembe, değer gri). Bağlı giriş dolu, boş giriş içi boş halka, isteğe bağlı boş giriş soluk halka. Çıkış sağ kenarda başlık hizasında dolu nokta. Kenar yumuşak eğri; seçili düğümün kenarları kalın. Sürüklenen bağ amber kesikli.
  - **Sonuç** sağda, başlık zemininde; değer satırında ifadenin değeri (600, birincil renk).
  - **Denetçi:** seçili düğüm yardımın üstünde, ince çizgiyle ayrılır: tür (üçüncül), başlık ve tür etiketi, düzenlenecek şey (sayı ya da metin kutusu, doğru/yanlış, alan, `$` değeri ya da işlev listesi, aynı türden işleçler, `değil` / `benzer` anahtarları), sorunlar, girişler ve “Düğümü sil”.
  - **Alt çubuk** Akış'ta: “Sürükle: bağla · Delete: düğümü sil · Ctrl+Z: geri al · Ctrl+Enter: Tamam”.
  - **İlk görünüm** okunur ölçekte (en az 0,72): sığmıyorsa Sonuç tarafı görünür.
- **Masaüstünde** (KentOS UI) aynı üç sütun ve alt çubuk; pencere 980 px (yazı ölçeğiyle). Satır kırılmaz: uzun satırda düzenleyici yatay kayar ve imleç görünür tutulur. Ağaç satırlarının başında türün işareti sözdizimi renginde (alan ▦, değişken $, işlev ƒ, işleç ≡). Önizlemenin nesne adımlayıcısının yanında hedef ikonlu **Sahneden seç** (ADR 0088): pencereler kenara çekilir, çizimde bir nesne tıklanınca önizleme ona geçer; ifadenin nesnelerinden değilse komut satırı söyler, Esc vazgeçer. Akış'ta sekmeler KentOS UI sekme şeridi, tuval Iced tuvali; ağacın satırı basılı tutulup tuvale götürülür (`TreeView::on_carry`), Akış'ta pencere 1240 × 800.

### 7.17 İstatistik ve Grafik

Alt panelin iki sekmesi ([ADR 0227](docs/adr/0227-charts-and-field-statistics.md)); açılınca panel en az 300 px'tir. Masaüstü `apps/desktop/src/gis/statistics/`, `charts/`; çekirdeğin çizim listesini çizer.

- **İstatistik:** üst çubukta Katman ▾ (220 px; liste katmanları nesne sayılarıyla, kutu katmanın yolunu gösterir), Göster ▾ (150 px), sayaç “63 nesne” (ikincil); sağda simgeli ikincil Grafik ve Panoya kopyala. Solda özet tablo: Alan (yarı kalın), Tür (ikincil), Dolu … Toplam sağa dayalı ve tabular; henüz sayılmamış satırda “…”; geometriden gelen satırın ipucu “Geometriden”; seçili satır vurgu zemininde. Sağda 320 px ayrıntı (panel zemini, solunda çizgi): alanın adı (`--fs-md`, 600) ve türü (üçüncül), istatistikler iki sütunda (ad ikincil, değer sağda), ince çizgi, “Değerler” (xs, 600, ikincil), değer satırları (24 px: değer, sayı, “%57.1” üçüncül; üzerine gelince hafif zemin; (uymayan) ve (boş) eğik ve üçüncül), “+k değer daha”, notlar ⚠ ile.
- **Grafik:** üst çubukta türün altı simgeli parçalı düğmesi (30 px parçalar; adı ve ne yaptığı ipucunda), sağda Grafik | Tablo, Panoya kopyala, Kaydet ▾ (PNG resmi (2×), SVG çizimi). Solda 260 px ayarlar sütunu (panel zemini): Kaynak, Göster, türün ayarları; her ayarın adı üstte (xs, ikincil), listesi tam genişlikte; kullanılamayan liste değeriyle sönük; açma/kapama ayarları anahtar; en altta notlar ⚠ ile (xs, ikincil). Sağda grafik panel zemininde; Tablo görünümünde başlıklı tablo, sayılar sağa dayalı, sütunlar genişliği paylaşır.
- **Grafiğin dili** (u = yazı boyu / 12; yazı arayüzün `--fs-xs`'i ve yazı tipi): 12u kenar boşluğu; yatay ızgara `--c-line` saç çizgisi, eksen `--c-line-strong`; değer ekseninin başlığı sol üstte, kategori ekseninin başlığı sağ altta (ikincil). Çubuk en çok 24u geniş, veri ucu 4u yuvarlak; çizgi 2u, 60 ya da daha az noktada 4u işaret ve 2u zemin halkası; saçılım noktası 4u ve halkalı (2 000'den çok noktada 2u, halkasız). Seri renkleri `--chart-1` … `--chart-8` sırayla, döngüsüz; Diğer `--chart-other`; yazılar hiçbir zaman seri renginde değil, mürekkep jetonlarıyla. Seçim: vurgulu öğe `--c-accent`, böyle bir öğe varken öbürleri %35. Üzerine gelinen öğe birinci mürekkeple 1,5 px çerçevelenir; ipucu popover zemininde, imlecin yanında, alanın içinde: her satırda değer önce (birinci mürekkep, ilk satır yarı kalın), ad sonra (ikincil). Pasta halkadır, ortasında toplam ve “Toplam”; lejant sağda (renk örneği, ad, değer, pay). Histogramda Ortalama ve Ortanca dikey çizgiler, adları zemin rengi kutuda. Saçılımda eğilim çizgisi ikincil, yazısı sağ üstte. Saçılımda sürüklenen kutu vurgu tonunda zemin ve vurgu çizgisi.
- **Kaydedilen resim** açık temanın renkleriyle beyaz kâğıtta, seçim vurgusuz.
- **Katmanlar'ın sağ tıkı:** Alanlar…'ın altında İstatistik ve Grafik. **İşlemler penceresi:** sonuç tablosunun başlığında Panoya kopyala'nın önünde Grafik.

### 7.18 KentOS Launcher

Bütün uygulamaların paneli ([ADR 0803](docs/adr/0803-launcher-sheet-and-plates.md)). Kurallar yalnız launcher içindir; çizim alanı olan programlar §1'in yoğun iş istasyonu kuralıyla kalır.

- **Masa ve pafta.** Kenar çubuğu ve durum satırı masadadır (koyu temada pencereden bir ton derin, açık temada `--c-menubar` grisi). Sayfa onun üstünde yatan paftadır: köşeleri `--r-lg` + 2, kenarı çok ince, gölgesiz. Koyu temada pafta pencereden bir ton açık, açık temada kâğıt beyazına yakındır.
- **Levha, kart değil.** Uygulamanın resmi kutusuz durur, adı ve notu altında yazar (atlas levhası gibi). Zemin yalnız imleç üstündeyken belirir; yarıçapı resminkine iç boşluk eklenmişidir, iki eğri yan yana akar. Levhalar arası boşluk paftanın iç boşluğuyla aynıdır.
- **Tek dolu düğme.** Başlat dinlenirken nötr katmandır; yalnız başlatılacak levhada (üzerine gelinen, yoksa seçili) vurgu rengine geçer. Pencerede aynı anda en çok bir dolu düğme olur.
- **Hiyerarşi boyla.** Çıkmış uygulama büyük levhada, gelecek olan küçük ve soluk resimle; "Yakında" sözü bölüm başlığında bir kez yazılır.
- **Tablolar çizgiyle.** Son dosyalar ve sürümler tek satırlık sütunlardır; satır aralarında ince çizgi vardır, çevrelerinde kutu yoktur.
- **Yazı.** Sayfa başlığı 28 px normal ağırlıkta, gerisi §4'ün ölçeğinde. Soluk bilgi `--c-text-3` değil, onunla `--c-text-2` arasındaki tondur (en az 4,5:1).
- **Masadaki çizim.** Boş kalan yerde bir imar planı parçası, ince çizgilerle, yazı rengi %22–26 opaklıkta; üstten ve alttan masaya karışır. Yazının altına girmez. Launcher'ın tek süsüdür, ikincisi eklenmez.

### 7.19 Yol pencereleri

Sahibin sözü: “Dialog form tasarımları çok karmaşık oluyor, daha derli toplu hale getir.” KentOS Yol'un hesap
pencereleri tek iskeleti kullanır (`apps/desktop/src/shell/road_dialog.rs`; Harita, Mimari ve CBS pencereleri de,
[ADR 0975](docs/adr/0975-road-pavement-formation-and-volume-rules.md) §4). Bu, §7.11'in işlem penceresi ailesidir.

- **Solda form.** Genişliği 300 px'tir, gruplu yazılır (Girdi, Kurallar, Çıktı) ve `Form` kullanılır. Etiket
  sütunu 130 px'tir. Yardım yalnız etiketin söylemediğini söyler ve alanın altında durur. Pencerenin üstünde açıklama
  paragrafı olmaz.
- **Sağda sonuç.**
  - Önce çizim gelir, alan kutusunun içinde. Çizginin ne olduğunu çizimin altındaki tek satır söyler; çizimin içine
    yazı yazılmaz.
  - Ardından en çok beş özet kart gelir, tek bir gösterge sırasında (`StatRow`). Sonra notlar (uyarı, hata) gelir.
  - **Gösterge sırası kuralı.** Kartlar eşit genişlikte ve eşit yüksekliktedir. Değer hiçbir zaman alt satıra kaymaz
    ve kartın dışına taşmaz: her kart değerine sığan en büyük basamağı verir (figür, 18, 16, başlık, alt başlık,
    gövde; Grafana stat panelinin “auto” yazı boyu). Birim değerden ayrılıp yanında küçük yazılır (“2 577 177 m³·m”
    → değer “2 577 177”, birim “m³·m”). Başlık tek satırdır; dar kartta sonu “…” ile kısalır (`Elided`, gerçek yazı tipiyle ölçülür), sıranın yüksekliği
    her genişlikte aynıdır. Ölçüm: 1100 px pencerede beş kartta
    “1 974 258 m³·m” dört satıra taşıyordu; şimdi tek satır.
  - En altta tek tablo durur. Hangi liste olduğunu üstündeki parçalı seçim belirler (PVI'lar | Eğimler). Listeler
    alt alta yığılmaz.
- **Sonuç formu izler.** Yalnız okuyan pencere değer değişince kendiliğinden yeniden okur, “Önizle” düğmesi yoktur.
  Sonuç yokken yerinde tek soluk cümle durur.
- **Denetim formda:** standart sınırları (hız, sürtünme, 1:n) formun son bölümüdür; sonuç yazılan tanımda kaydetmeden
  okunur (Dever, ADR 0931 §3). Oran sınırı 1:n'nin n'i olarak yazılır.
- **Alt çubuk.** Solda durum yazar, sağda Kapat ve tek birincil eylem durur (yazan iş: “Yeni boykesit olarak yaz”).
  Yazılacak bir şey yoksa birincil eylem kapalıdır. Durum `Dialog::status` ile verilir: düğmelerin bıraktığı yeri alır
  ve orada alt satıra kırılır, düğmeler kendi genişliğinde kalır (CSS Flexible Box Layout: durum `flex: 1 1 0;
  min-width: 0`, düğmeler `flex: none`). Ölçüm: Görünüşler'de km satırı uzayınca Kapat pencereden taşıyordu (1440 px'te
  “Ka”); şimdi durum iki satır, Kapat yerinde (Y62).
- **Tablo formda:** birkaç sütunlu girdi tablosu (bileşenler, tabakalar, katsayılar) `Form::wide` ile etiket sütunu
  dahil bütün genişliği alır; etiketin sağına sıkıştırılmaz.
- **Ölü denetim gösterilmez:** seçili şeye uymayan satır gizlenir. Örnek: Enkesit'te Çizime satırı ve Aksa yeniden bağla
  yalnız kesit takımında görünür.
- Taşınan pencereler: Kırmızı kot önerisi (Y26.0), Kübaj ve Enkesit'in tip kesit düzenleyicisi (Y26.3), Görüş mesafesi,
  Platform suyu, Taşıma planı ve Tasarım denetimi (Y26.4), Dever (Y27.3), Genişletme önerisi (Y28.3), Düşey kurp
  boyu (Y31.3), Yüzey analizi ([ADR 3540](docs/adr/3540-material-zones-in-a-surface-comparison.md)). Öbürleri sırayla
  taşınır.
- **Grafik ve içerik ayrı sekmede:** sahibin sözü: “Daha derli toplu zarif hale getir formu, grafik ve içerik ayrı
  sekmelerde olsun.” Grafiği ve çok tablosu olan pencere sonucun üstüne parçalı seçim koyar (`RoadDialog::over`):
  **Grafik** çizimi ve altındaki tek satırlık açıklamayı, **İçerik** en çok dört göstergeyi ve tek tabloyu gösterir;
  hangi tablo olduğunu tablonun üstündeki ikinci parçalı seçim belirler (Özet | Malzemeler). Notlar iki sekmede de
  görünür. Yazan işler formda değil alt çubuktadır; kipin son yazan işi birincil düğmedir. Ölçüm: Yüzey analizi'nin
  Fark'ında 430 px'lik yan sütuna sığmayan malzeme tablosu yana kayıyordu, solda resim alanı boş kalıyordu; şimdi
  grafik bütün genişlikte, tablo İçerik'te sığıyor.
- **Uyarı kendi denetiminin yanında:** bir onay kutusunun nedeni (Kesişen kolları kırp → kaç çift kesişiyor) onun
  satırında yazar, pencerenin altında değil (Enkesit, Y29.3).
- **Düğmeler alt çubukta:** pencerenin düğmeleri `Dialog::action`/`aside` ile verilir, gövdenin içine konmaz. Kutu
  büyütülünce ya da tam ekran yapılınca gövde (`scroll`) büyür, düğmeler alt kenarda kalır (ADR 0746 eki).
- **Çizim alanı bir görüntüleyicidir** (ADR 0937): pencerenin çizimi `kentos_ui::widget::picture::Picture` içindedir
  (masaüstünde `crate::picture::picture(çizim, ad)`; `RoadDialog::picture` kendiliğinden). Tekerlek imlecin altındaki
  noktada yakınlaştırır, sürükleme ve Shift+tekerlek kaydırır, çift tık sığdırır; imleç çizimdeyken sağ üstte
  `− %N + | ⤢ | ⤓` düğme grubu açılır, dışarıdayken yalnız yakınlık hapı kalır; ⤓ görüneni aydınlık temada iki kat
  çözünürlükte PNG olarak kaydeder. Yakınlaştırma yeniden üretmedir: grafik ölçü adımını piksel sıklığından seçer
  (`crate::picture::step`), eksen yazılarını görünen bölgeye sabitler (`crate::picture::Shown`).
- **Penceredeki tablo kitin veri tablosudur** (ADR 0938): elle başlık ve `label` satırı kurulmaz. Sonuç `road_dialog::table`,
  uzun sonuç `sheet` (başlık sabit, sanal satırlar, sığmayan sütun yana kayar), çizimin yanındaki `sheet_fill`;
  düzenlenen satırlar `edit_table`/`grid_table` ızgarasıdır (`EditCell`, açılır `pick`, satırı silen `drop_cell`), satıra
  basmak satırı seçer. Sayılar Türkçe (`grouped`), birim sütun başlığında. Tablo kendi içinde kayar, pencere yerinde kalır: tablo en çok satırları kadar yer ister ve çizimle kalan yeri paylaşır (`Grows::push_fit`); pencereden uzun form kendi içinde kayar (`Held::within_room`; ADR 0938 §3). Ölçüm: Kübaj cetveli 146 px'lik kesilen
  kutudan 220 px'lik, on bir sütununa yana kayarak ulaşılan tabloya.
- **Büyüyen pencerede çizim büyür** (ADR 0937 §2): çizim gövdenin `Grows` sütununda `push_grow` ile durur; kutu
  büyütülünce ya da tam ekran yapılınca kalan yerin hepsini alır, en az boyunun altına inmez.
- **Alt pencere:** bir pencerenin işine yardım eden pencere (Dever → Genişletme önerisi) onun yerine açılır, kapatma
  düğmesi “Geri”dir. Birincil eylem sonucu üst pencerenin formuna yazar; kaydetmek üst pencerenin işidir.
  Yazdığı sonuç üst pencereyi kurulamaz bırakmaz: öneri sığmıyorsa sığdığı kadarı yazılır, sığmayan basmadan önce
  ve bastıktan sonra adıyla söylenir (Boykesit → Düşey kurp boyu, Y31.3; ilk denemede kurp kolları 99 m taştı).
- **Açıklama çizimin altındadır:** renklerin ne demek olduğunu çizimin içine yazmak, çizimi sola ve üste sıkıştırıyordu.
- **Girilmemiş zorunlu sayı hata değildir:** formun eksiği sonuç alanında soluk cümleyle söylenir. Kırmızı not yalnız
  komutun reddidir.
- Ölçüm (Kırmızı kot önerisi, 1440 × 900):
  - Önce: dört ayar tek satırdaydı. Sonuçlar 20 anahtar–değer satırlık tek sütundu. Üç eşit düğme vardı, birincil
    yoktu.
  - Sonra: form dört satırdır, dört özet kart vardır, tablo 5 satırdır (PVI'lar) ve bir birincil düğme vardır. Resimler
    `.run/gui-evidence/yol-y26/once|sonra`'dadır.

### 7.20 3B görünüm

Binanın ya da yol projesinin 3B görünümü ([ADR 8067](docs/adr/8067-building-3d-view-and-room-overlaps.md) §9,
[ADR 8060](docs/adr/8060-secondary-os-windows.md) §9, [ADR 8119](docs/adr/8119-building-3d-in-the-model-viewer.md)).
Pencerenin işi modeli göstermektir: sahne iki ince bandın arasındaki bütün yeri alır, bantlar ana pencerenin kendi
diliyle çizilir.

- **Yer:** her zaman işletim sisteminin ayrı penceresinde, planın yanında açılır (başka bir ekrana taşınır, ana pencere
  serbesttir). Çizimin üstüne alınmaz; “Ana pencereye al” yoktur, önceden saklanmış bir “ana pencerede” seçimi izlenmez
  ([ADR 8122](docs/adr/8122-3d-windows-always-apart.md)).
- **Bina:** pencere görüntüleyicinin kendisidir (§7.21): solda ağaç ve arama, sağda özellikler, sahnede kesitin kartı,
  şeridi ve durum çubuğu onunki. Şeridin sağ ucunda “Katlar ▾” (menü açıkken art arda işaretlenen katlar, gizli kat
  varken “Bütün katları göster”; yüzü “Katlar 1/2” der; ağaçtaki katın gözüyle aynı iştir). Model çizimden kurulur:
  dışa aktarımın o an yazacağı IFC bellekte yazılıp okunur. Çizim ya da gösterilen altlıklar
  değişince yeniden kurulur; bakış, açık dallar, arama, kesit, bölme genişlikleri, gizlenen ve seçilen nesneler yerinde
  kalır. İlk kurulurken bölmelerin yerinde “Çizimin modeli kuruluyor” yazar. Altlık modeller menekşe rengindedir; ağaçta
  projeleri adlarıyla “(altlık model)” diye durur.
- **Yolun araç şeridi** (`style::strip`, §7.14'teki şeritle aynı): solda kamera (“Görünüş ▾”: dört bakış ve Kuzeye bak;
  yüzü o anki bakışın adı, döndürünce “Görünüş”; “Sığdır”), ince ayraç, “Düşey abartma” alanı ve “Araziyi kes”, “Düz
  yüzler”, “Arazi saydam” anahtarları. Sağ uçta pencerenin işi: “glTF ver”. Her düğmenin adı yazar, ayrıntı ipucundadır;
  açık anahtar vurgu tonludur.
- **Sahne** kenardan kenara; zemini çizim alanının zeminidir (Görünüm › Çizim zemini), tepeye doğru o zeminin mavisiyle
  biraz koyulaşır; yüksek karşıtlık zemininde düz siyah. Sağ üstte kuzey oku (§8): kamerayla döner, tıklanınca kamera
  kuzeye bakar; ipucu modelin hangi yandan ve kaç derece yukarıdan görüldüğünü yazar. Sol altta lejant (`Legend`, harita
  lejantının kutusu): gösterilen parçalar, sahnedeki renkleriyle yüz biçiminde, kenarı bir ton koyu; saydam parça kendi
  renginde kenarla; başlığı daraltır. Lejant ve kuzey oku imleci üstlerinde tutar: üstlerinde başlayan sürükleme modeli
  döndürmez. Seçilen nokta vurgu renginde halkadır.
- **Durum çubuğu** (`StatusBar`, §7.7): solda seçilen noktanın nesnesi ve koordinatları projenin türünün eksen adlarıyla
  (sayılar eş aralıklı yazıyla), seçim yokken tıklamanın ne yaptığı sönük; sağda gösterilen miktar (yolda “3 yüzey ve
  koridor”, binada görüntüleyicinin “72/72 gövde”'si; üçgen ve karo sayısı ipucunda), binada şema ve bulgulu nesne varken
  “2 nesnede bulgu” (ipucunda kırmızının ne olduğu), en sağda “Fare” (gezinme ipucu). “A · B · C” satırı yoktur (§13).
- **Tuşlar:** ayrı pencerede Esc kapatır, Tab alanlar arasında döner. Pencere kapanınca ya da çizim kapanınca sahne gider.
- **Çizim kalitesi** ([ADR 8120](docs/adr/8120-3d-render-quality.md)): Uygulama ayarları › Çizim motoru › 3B görünüm ›
  “3B görünüm kalitesi”: Hızlı, Dengeli, Kaliteli (varsayılan). Dengeli ve üstünde kenarlar yumuşatılır (4×), gövdelerin
  kenar çizgileri parçanın renginin koyusuyla çizilir; Kaliteli'de köşelerde ve birleşimlerde ortam gölgesi vardır (camın
  altında saydamlığı oranında kalkar). Binada ışığa gök (yukarı bakan açık) ve dolgu (gölgedeki iki yüz ayrı) katılır;
  yolun ışığı değişmez. Sahne kendi hedefine çizilip göğün üstüne bindirilir.
- **Ortak parçalar:** sahne, kuzey oku, lejant, gök ve bakışlar menüsü görüntüleyici bileşeninindir
  (`kentos_model_view_ui::{scene, look}`, [ADR 8073](docs/adr/8073-ifc-viewer-first-slice.md) §2); binanın 3B görünümü
  bileşenin bütünüdür, IFC modeli de (§7.21). Birinde değişen öbüründe de değişir.

### 7.21 IFC modeli

Bir IFC dosyasının görüntüleyicisi ([ADR 8073](docs/adr/8073-ifc-viewer-first-slice.md), [ADR 8061](docs/adr/8061-ifc-viewer-and-reading-engine.md)
§5). 3B görünümün dilindedir (§7.20): üstte tek araç şeridi, altta durum çubuğu, aralarında üç bölme.

- **Yer:** her zaman işletim sisteminin ayrı penceresinde açılır (1400 × 860); çizimin üstüne alınmaz
  ([ADR 8122](docs/adr/8122-3d-windows-always-apart.md)). Başlığı dosyanın adı ve “IFC modeli”.
- **Araç şeridi:** kamera (“Görünüş ▾”, “Sığdır”, “Seçime yaklaş”), ince ayraç, görünürlük (“Gizle”, “Yalnız bırak”,
  “Hepsini göster”; seçim yokken ilk ikisi sönük), ayraç, simgeli anahtarlar (“Mahaller”, “Açıklıklar”, “Saydam”; açıkken
  tonlu), ayraç, “Kesit ▾” (yatay, kuzey–güney düşey, doğu–batı düşey, seçilen varken “Seçimin çevresinde kutu”, “Kesiti
  kaldır”). Şerit kesitle uzamaz: düzlemin yeri sahnedeki karttadır. Ardından “Ölç” anahtarı (cetvel simgesi,
  [ADR 8121](docs/adr/8121-viewer-measuring-and-folding-panes.md)). Sağ uçta ev sahibinin işleri (3B görünümde “Katlar ▾”).
  Okunurken yalnız kamera grubu görünür.
- **Sol bölme** (300 px, 12 px yazıda): “Yapı | Sınıf | Gösterilemeyen” (kitin bölmeli düğmesi; gösterilemeyen yokken
  üçüncüsü sönük), altında arama (“Ad, sınıf ya da GlobalId ara”, × temizler), altında kitin ağacı, sanal satırlarla.
  Satırın sağında öğe sayısı ve göz; sayısı olmayan satırda da sayı sütunu durur ki gözler tek sütunda kalsın. Gizli satır
  sönük, seçili satır vurgu zemininde. Katın içermeden başvurduğu zon (emsal zonu) katın altında durur, katla gizlenir.
  Zonların hacmi kendiliğinden gizlidir; şeritteki “Zonlar” (modelde zon varken) gösterir
  ([ADR 8123](docs/adr/8123-far-zone-under-the-roof.md)).
  Açılışta proje, saha ve bina açık, katlar kapalı. Modelde tıklanan nesnenin dalları
  açılır. Arama doluyken ağacın yerinde bulunanlar durur: her sözcük adda, sınıfta ya da GlobalId'de (büyük küçük harf ve
  noktalı noktasız i ayrılmaz: “iç” “İç_duvar”ı bulur); satırda adı ve sönük katı (katı yoksa sınıfı); basılan seçilir;
  bulunamazsa ne yazılacağını söyler.
- **Bölmeler** kenarlarından sürüklenir (kitin tutamağı; sol 200–560, sağ 240–600 px); çift tık varsayılan genişliği
  geri getirir. Ağacın sekmelerinin yanındaki “‹” ve Özellikler başlığındaki “›” bölmeyi 34 px'lik bir kenar şeridine
  katlar, şeritteki düğme geri açar; sahne genişler, kamera yerinde kalır.
- **Orta:** sahne §7.20'deki gibi (gök, kuzey oku, lejant, seçilen noktanın halkası). Model, eni boyundan kısa sahnede de
  bütünüyle sığar (ilk açılışta, “Sığdır”da ve görünüşlerde sahnenin biçimine göre). Parça renkleri kategorinindir;
  seçilen turuncu, bulgulu kırmızı; mahal, mekân bölgesi ve açıklık saydam hacimdir ve tıklama içlerinden geçer. Bir şey
  keserken sol üstte kesitin kartı (330 px, lejantın çerçevesi): adı (“Yatay kesit”, “Kuzey–güney düşey kesiti”, “Doğu–batı
  düşey kesiti”, “Seçimin çevresinde kutu”) ve × (“Kesiti kaldır”); düzlemde altında ekseninin adı (Kot ya da projenin doğu
  ve kuzey adları), kaydırıcı ve değeri birimiyle eş aralıklı yazıda, altında “Öbür yanı”. Kartın üstünde sürüklemek modeli
  döndürmez.
- **Ölçme** ([ADR 8121](docs/adr/8121-viewer-measuring-and-folding-panes.md)): Ölç açıkken tıklama nokta verir, nesne
  seçmez. İmleç köşeye, kenar ortasına, kenara ya da yüze yakalanır; simgesi (kare, üçgen, eşkenar dörtgen, halka) ve adı
  yanında görünür. Ölçü çizgisi vurgu renginde, beyaz kenarlıdır. Bileşenler, dış çizgi ve imlece giden çizgi ince ve
  kesiklidir. Değerler alanın renginde plakada durur: uzunluk ortada, açı açının içinde, alan yüzün ortasında. Plakalar
  sahnede tutulur. Kart sahnenin sağ altındadır (330 px, lejantın çerçevesi). Başlıkta “Ölçü” ve sayısı, “Uzaklık | Açı |
  Alan”, katlama yer alır. Altında sıradaki tıklama ve yarım ölçüde “Vazgeç” bulunur. Ölçülerde türü, değeri eş aralıklı,
  alt satırda bileşenler (Δ doğu, Δ kuzey, ΔZ; eğikse yatay) ya da alanın gövdesi ve × vardır. En altta “Gösterilen
  gövdeden; eğri yüzde üçgenlerden.” notu ve “Temizle” durur. Katlanınca yalnız başlık kalır.
- **Sağ bölme** (300 px): “Özellikler” başlığı, altında kitin özellik tablosu (`PropertySheet`): ilk grup “Nesne” (sınıf,
  GlobalId, ad, açıklama, nesne türü, uzun ad, etiket, ön tanımlı tür, tip, kat, malzeme, kayıt), sonra setler dosyadaki
  sırasıyla, tipten gelenin başlığı “(tipten)” ile; başlık grubu daraltır. Metin değer dosyadaki gibi yazılır. Ölçü
  projenin basamaklarıyla yazılır: uzunluk ve hacim uzunluğunkiyle, alan alanınkiyle, birimi dosyanınki (çevrilmez); dosyadaki
  tam değer, gösterilenden farklıysa ipucunda (“Dosyadaki değer”); birimsiz sayı gereken basamakla (en çok altı, sondaki
  sıfırlar yok). Sayı eş aralıklı, birim sönük sağda. Seçim yokken boş durum ne yapılacağını söyler.
- **Durum çubuğu:** solda seçilen noktanın nesnesi ve koordinatları (projenin eksen adlarıyla), seçim yokken tıklamanın
  ne yaptığı sönük; sağda “70/70 gövde” (üçgen ve karo sayısı ipucunda; açıklık hacmi gövde sayılmaz), gösterilemeyen varken
  uyarı renginde “1 gösterilemeyen”, okuma bulgusu varken sayısı, şema adı (ipucunda yazan program ve birim), “Fare”.
- **Okunurken ve reddedilince:** bölmelerin yerinde ortada evre, ince ilerleme çubuğu ve “İptal”; reddedilen dosyada hata
  durumu (kırmızı simge, nedeni ve çözümü) ve “Kapat”.

### 7.13 Kontroller (genel)

| Kontrol | Kural |
|---|---|
| Girdi | Metin, açılır liste, sayı, tarih, renk, arama, öneri, etiket: alan zemini, 1 px çizgi; üzerine gelince güçlü çizgi, odakta vurgu çizgisi: hepsinde aynı. Metin kutularında odak halkası çizilmez; kenarlık yeterlidir. Boyları aynıdır (§5.2). |
| Düğme | İkincil (çizgili), birincil (dolu vurgu, 600), hayalet (çizgisiz): 28 px; satır içindeki küçüğü 22 px. Yalnız ikonlu düğme aynı iki boyda karedir. |
| Tablo | [ADR 0805](docs/adr/0805-data-tables-head-rows-cells.md): başlık satırla aynı boyda kendi bandında, yarı kalın ana metin rengi, altında güçlü çizgi; başlıklı sütunlar arasında çizgi. Satır en az 28 px, altında ince çizgi, tıklanmasa da aydınlanır. Sayılar sağda ve eş aralıklı, başlıkları üstlerinde. Sıralanabilir başlığın bütün hücresi basılır; ok sıralıyken vurgu renginde, imleçte soluk, yazıyı kaydırmaz. Sütun kenarı sürüklenir, çift tık sığdırır. Sığmayan yazı “…” ile biter. Hücre hücre okunan tablolarda sütun çizgileri satırlardan da geçer (`Table::grid`). |
| Açılır liste satırı | Tek satır, boyu sabit (Material 3'ün tek satırlık liste öğesi). Ad genişliğini önce alır, yalnız kendisi sığmazsa “…” ile biter; sağdaki ayrıntı (sönük, eş aralıklı: “#12”, “require”) kalan yere sığar, sığmazsa “…” ile biter. Bir seçeneğin uzun açıklaması ayrıntıya değil alanın altındaki yardıma yazılır. Ölçüm (13 Kasım 2026, Uygulama ayarları › Yapay zekâ): ayrıntıya cümle yazılınca adlar “Op…”a iniyor, ayrıntı alt satıra taşıp satırlar üst üste biniyordu. |
| Öneri alanı | Elle yazılabilen ama bilinen değerleri de olan alan (model adı, kişi): `Suggest`; odaklanınca öneriler açılır, yazdıkça süzülür. Seçenekleri düğme sırası olarak dizmek yapılmaz: düğmeler satırı taşırıyor, seçili olanın yazısı vurgu zemininde okunmuyordu. |
| Sekme şeridi | Satırla aynı boyda. Sekmeler daralmaz; sığmayınca `‹ ›`, tekerlek ve bütün sekmelerin listesi ([ADR 0806](docs/adr/0806-tabs-keep-their-width.md)). |
| Seçili satır | Tablo, ağaç, liste: yumuşak vurgu zemini. Birkaçı seçiliyken birincil satır ayrıca vurgu kenarında. Sol 2 px çubuk seçim değil “etkin” demektir (etkin katman). Döşemeler (malzeme, nesne) kenarlıdır: aralarında satır çizgisi yoktur. |
| Küçük yazı | `Tokens::soft`: okunur en sessiz ton (AA). `faint` yazıda kullanılmaz, çizgi ve işaretlerindir. |
| Not kutusu | Bilgi (mavi simge) ya da uyarı (amber zemin tonu, ⚠). İlk ifade kalın olabilir: "**Koordinatlar dönüştürülmez.**" |
| Yazılan harf | Hemen görünür, sonraki karede ([ADR 0976](docs/adr/0976-reactive-rendering-typed-keys.md)). Iced 0.14 yalnız bir mesaj ya da bir bileşenin istediği kare için çizer. Yazılanı kendi tutan alan (sayı girişi, düzenlenen hücre, çip girişi) kendi değişikliğinde yerleşimle birlikte kareyi de ister (`reactive::changed`). Uygulamanın kökü `presented` ile sarılır; kareyi istemeyi unutan bileşen de böylece hemen çizilir. Ölçüm: Proje ayarları › Birim ve ölçek, Nesne denetçisi ve Poz metraj ızgarasında tuş bir buçuk saniyeye kadar gecikiyordu; şimdi her tuş kendi karesinde çiziliyor. |

---

## 8. Çizim alanı görsel dili

| Öğe | Görünüm |
|---|---|
| Seçim | Amber, **kesikli** çizgi (6/3 px); çokgenlerde %13 amber dolgu; köşelerde 6 px amber tutamaç (9 px'ten yakınları seyreltilir) |
| Üzerine gelme | Amber %85, **düz çizgi, dolgusuz**. Dolgu büyük alanlarda titreşim yarattığı için kullanılmaz. |
| Kenet işareti | Yeşil (`--canvas-snap`). Uç nokta: kare. Orta nokta: üçgen. Merkez ve nokta: daire. Çeyrek: eşkenar dörtgen. Kesişim: çarpı. Dik: dik açı işareti. Teğet: üstünde yatay çizgi olan daire. En yakın: kum saati. Adı işaretin sağ üstünde yazar, ölçü etiketiyle çakışmaz. |
| Sıcak tutamaç | Düzenlenen tutamaç diğerlerinden büyük (8 px), mürekkep renkli ve amber çerçevelidir. Hayalet şekil amber kesikli çizilir; eski yerden yeni yere ince kesikli bir bağ çizgisi uzanır. |
| Kenar ortası tutamacı | Çoklu çizgi ve alan kenarlarının ortasında 8 px, içi zemin renginde, amber çerçeveli baklava. Köşe tutamacından (dolu kare) ayırt edilsin diye biçimi farklıdır; ekranda 28 px'ten kısa kenarlarda gösterilmez. |
| Köşe ekle/sil önizlemesi | Eklenecek yerde amber artı, silinecek köşede kırmızı (`danger`) çarpı ve imleç yanında "Köşe ekle" / "Köşeyi sil" etiketi. |
| Değiştirme önizlemesi | Taşı, kopyala, döndür, ölçekle, aynala, dizi, ötele ve uzatma sonuçları **amber kesikli hayalet** olarak gösterilir; dizi için tüm kopyalar (en çok 400). |
| Budama önizlemesi | Hedef nesnenin tamamı **kırmızı kesikli** (`--c-danger`), kalacak parçalar üstünde **düz amber** çizilir: kırmızı kalan kısım silinecek olandır. Kırmızı çizim alanında yalnızca bu anlamda kullanılır. |
| Kutupsal izleme | Son noktadan ekran boyunca uzanan ince kesikli amber ışın; imlecin üstünde "Kutupsal 45°" etiketi. |
| Artı imleç | Seçimde kısa kollar ve 10 px seçim kutusu; çizimde uzun kollar. Boyutu ayarlardan seçilir (küçük, orta, tam ekran). İşletim sistemi imleci çizim alanında gizlenir. |
| Ölçü etiketi | İmlecin sağ altında, amber çerçeveli küçük kutu: uzunluk, semt, gerekirse alan ya da toplam |
| Pencere seçimi | Soldan sağa: mavi, düz kenarlı. Sağdan sola: yeşil, kesik kenarlı (kesişim). |
| Etiketler | Zemin rengi haleli (3 px) Barlow. Ada numarası "1244 ada" (600, yakınlaştıkça büyür, çok yakında gizlenir). Parsel numarası (500). Nokta adı ve kot sağ üstte. Eşyükselti değeri çizgi boyunca ve dik okunur. Sokak adları italik ve dünya biriminde yükseklikte. |
| Ölçü | İnce uzatma çizgileri (ölçülen noktadan küçük bir boşlukla başlar), ölçü çizgisi ve iki ucunda 45° eğik kısa çizgi. Değer çizginin üstünde, çizgiye paralel ve her zaman soldan sağa okunur; birim yazılmaz, hassasiyet proje ayarındandır. |
| Tarama | Çizgili (45° varsayılan), çapraz ya da dolu. Çizgi aralığı kâğıt mm cinsinden verilir (3 mm × çizim ölçeği). Dolu tarama katman renginin %45'i saydamlıktadır. |
| Kenar ölçüleri | Parsel kenarının ortasında, halkanın **dışında**, kenara paralel ve okunur; 2 mm kâğıt yüksekliği. Yazı yüksekliğinin üç katından kısa kenarlara yazılmaz. |
| Yerinde düzenleme | Çift tıklanan yazının üstünde, aynı açı ve boyutta, amber çerçeveli yarı saydam bir kutu. Enter kaydeder, Esc vazgeçer; görünüm kayarsa değişiklik kaydedilip kapanır. |
| Nokta simgeleri | Poligon noktası: üçgen. Kot noktası: artı. Genel nokta: halka ve merkez noktası. Ekran boyutu sabittir. |
| Çizgi tipleri | Sürekli; kesikli 9/5; noktalı kesik 14/4/2/4; noktalı 2/4 (ekran pikseli) |
| Izgara | Uyarlamalı 1-2-5 aralık, ana çizgiler yuvarlak TM değerlerinde |
| Ölçek çubuğu | **Sağ altta**, dört bölmeli siyah-beyaz çubuk, "0" ve "50 m". |
| Kuzey oku | Sağ üstte, yarısı dolu ok ve **"K"** (Kuzey) |

---

## 9. Etkileşim kalıpları

| Girdi | Davranış |
|---|---|
| Harf / Shift+harf / Alt+harf | Araç (tuşu şerit düğmesinin ipucunda ve Komut ara'da) |
| Esc | Araçtan çık; seçim aracındaysa seçimi temizle; metin kutusunda önce metni temizle |
| Enter, sağ tık | Geçerli nesneyi bitir; seçim aracında son aracı tekrarla |
| Boşluk | Komut satırına git |
| Rakam, `@`, `.` | Komut satırına odaklanır ve koordinat yazılmaya başlanır |
| Orta tuşla sürükleme | Kaydır (her araçta). Orta tuşa çift tıklama: tümünü göster. |
| Tekerlek | İmleç etrafında yakınlaştır ya da uzaklaştır |
| Shift (çizimde) | Ortoyu geçici olarak tersine çevirir |
| Shift+tık (seçimde) | Seçime ekle ya da çıkar |
| Tutamaç sürükleme | Seçili nesnenin köşesini taşır. Tıklayıp bırakmak tutamacı sıcak yapar; sonraki tıklama yerleştirir, Esc vazgeçer. |
| Kenar ortası tutamacını sürükleme | Düz kenara yeni köşe ekler, yay kenarını sürüklenen noktadan geçecek biçimde büker. |
| Değiştirme araçlarında sayı | Aşamaya göre açı (Döndür), faktör (Ölçekle), mesafe (Ötele), yarıçap (Köşe yuvarla), "satır,sütun" ve "dY,dX" (Dizi) |
| Değiştirme araçlarında harf | `K` kopya (Döndür), `S` kaynağı sil (Aynala). Seçeneğin güncel durumu istem metninde yazar: "[Kopya (K): kapalı]" |
| F1 / F2 / F3 / F4 / F7 / F8 / F10 | Kısayollar / alt panel / kenet / sağ panel / ızgara / orto / kutupsal |
| `Ctrl+F1`, sekmeye çift tık | Şeridi daralt ya da aç |
| `Alt+Q` | Komut ara (şeridin arama kutusu) |
| `Ctrl+,` | Uygulama ayarları |

- **Odak:** Görünür odak halkası 2 px amber'dir. Programla odaklanan kapsayıcılarda (pencere kartı, çizim alanı) halka çizilmez.
- **Yeniden çizimde odak korunur.** Ayar bölümü yeniden kurulduğunda aynı etiketli kontrol tekrar odak alır.
- **Seçim önceliği:** nokta ve kenar önce gelir, sonra içindeki en küçük çokgen. İçine tıklanınca seçilmemesi gereken çerçeveler (pafta) `pickInterior: false` taşır.

---

## 10. Metin ve dil

### 10.1 Üslup

- Yalın, etken çatı, günlük Türkçe. Düğme ne yapacağını söyler: "Kaydet", "Seçileni varsayılan yap", "Proje ayarlarını aç". Sonuç mesajı aynı fiili kullanır: "Ayarlar kaydedildi."
- **Hata ve uyarılar** ne olduğunu ve nasıl düzeltileceğini söyler, özür dilemez:
  - "“XYZ” adında bir komut yok. Tüm komutlar ve kısayollar için F1’e basın."
  - "EPSG:1234 bu sürümde tanımlı değil. Listedeki sistemlerden birini seçin."
- **Boş durumlar** yönlendirir: "Seçili nesne yok. Özelliklerini görmek için çizimde bir nesneye tıklayın…"
- **Yapılmamış özellik:** "“DXF / DWG…” bu sürümde henüz kullanılamıyor." ya da "Geliştirme aşamasında".
- Tırnak olarak Türkçe tipografik tırnak “…” kullanılır.

### 10.2 Terimler

| Terim | Kullanım |
|---|---|
| Y (sağa) / X (yukarı) | Ölçmeciliğin koordinat eksenleri: CBS ve Harita projesinde; her zaman doğu (Y) önce yazılır, doğrultu semt (kuzeyden saat yönünde). Mimari ve Yol projesinde X sağa, Y yukarıdır, yine doğu (X) önce ([ADR 0165](docs/adr/0165-project-types-cad-gis.md) §4, [ADR 9397](docs/adr/9397-harita-survey-axes.md)). |
| Semt | Kuzeyden saat yönünde doğrultu açısı (grad) |
| Ada / parsel | "1244 ada 7 parsel", etiketlerde "1244 ada" ve "7" |
| Pafta | Harita paftası; çerçeve ve adı |
| Kot / eşyükselti / ana eşyükselti | Yükseklik noktası / kontur / her beşinci kontur |
| Poligon noktası | Ölçü ağının kontrol noktası |
| Aplikasyon, ifraz, tevhid | Arazide işaretleme, bölme, birleştirme |
| Kenetleme / kenet | Nesne yakalama (object snap) |
| Katmana göre | "ByLayer" karşılığı |
| Proje ayarları / Uygulama ayarları | Kapsamı ayrı iki pencere; asla yalnızca "Ayarlar" denmez |

### 10.3 Sayılar

- Ondalık ayırıcı **nokta**: `486512.340`, `12997.30 m²`. Komut satırı girdisiyle birebir aynıdır.
- Hassasiyet proje ayarındandır (varsayılan: uzunluk 3, alan 2 basamak, semt 4 basamak).
- Birim değerden bir boşlukla ayrılır ve üçüncül renktedir: `23.412 m`, `0.78 dönüm`, `132.4521 g`.
- Ölçek `1:1000` biçiminde yazılır. Ekran ölçeğinde binlik ayırıcı kullanılır: `Ekran 1:2.470`.

---

## 11. Erişilebilirlik

- Bütün kontroller klavyeyle ulaşılabilir ve rolleri doğrudur: `menubar`/`menu`/`menuitem`, `tree`/`treeitem`, `tablist`/`tab`, `radiogroup`/`radio`, `switch`, `listbox`/`option`, `dialog`.
- Yalnızca simgeden oluşan her düğmenin `aria-label`'ı ve ipucu vardır.
- Metin kontrastı her iki temada WCAG AA'yı hedefler. Üçüncül metin yalnızca yardımcı bilgi içindir.
- Durum hiçbir zaman yalnızca renkle anlatılmaz: gösterge lambası ve etiket, uyarı simgesi, onay işareti gibi ikinci bir işaret bulunur.
- `prefers-reduced-motion` açıksa bütün geçişler kapanır.

---

## 12. Hareket

- Hareket yalnızca kullanıcı eylemine cevap verir. 80–160 ms, `ease` varsayılan: ipucunda saydamlık, switch başparmağı, panel oku dönüşü, durum mesajının belirmesi.
- Giriş animasyonu, kayarak beliren bölüm ya da her kartta ayrı hover geçişi yoktur.

---

## 13. Yapılmayacaklar

- Tek bir krem, terrakota ya da neon yeşil vurgu; genel "SaaS kartı" görünümü; aynı köşe yarıçapı ve gölgenin her yerde kullanılması.
- BÜYÜK HARF etiketler, harf aralığı açılmış üst başlıklar, "A · B · C" biçimli meta satırları, bağlantı sonuna "→".
- Adlarda, sözcüklerde ve kısayollarda mono yazı (mono komut satırının, kodun ve sayı sütunlarınındır).
- Arayüzde sabit renk ya da sabit px yazı boyutu; katman adına göre görsel özel durum.
- Birden fazla dolu amber düğme; amber'i uyarı ya da süsleme için kullanmak.
- Sessizce hiçbir şey yapmayan düğme; açıklamasız devre dışı öğe.
- Mobil kırılım noktaları ve çekmece desenleri.
