# KentOS CAD — Tasarım sistemi

KentOS'un görsel dilini ve etkileşim kurallarını tanımlar. Mimari ve kod
kuralları için [CLAUDE.md](CLAUDE.md) dosyasına bakın. Değerlerin tek kaynağı KentOS UI'ın jetonlarıdır
(`crates/ui/src/theme/tokens.rs`); bu belge o değerlerin **neden** öyle olduğunu ve nasıl kullanılacağını anlatır.
`--c-…`, `--fs-…` gibi adlar jetonların rol adlarıdır. Ürün KentOS Mimari'dir; kaldırılan kısımların bölümleri tek satır
notla durur, numaralar koddaki atıflar için korunur.

---

## 1. İlkeler

1. **Çizim alanı önce gelir.** Arayüz sakin, yoğun ve geri planda kalır. Göz, pafta üzerindeki veride durmalıdır.
2. **Tek vurgu, tek anlam.** Vurgu rengi yalnızca şunları işaretler: etkin araç, seçim, odak, birincil eylem ve "değişecek" durumu. Başka hiçbir şey vurgu renginde değildir. Vurgu rengini kullanıcı seçer (§3.5; varsayılan **lacivert**); bu belgede geçen “amber” sözü vurgu rengi demektir.
3. **Sahanın dili.** Terimler, birimler ve işaretler mimarın ve ölçmecinin kullandığı gibidir: duvar, açıklık, mahal, kat, kot, aks, pafta, ada ve parsel, "K" kuzey oku.
4. **Klavye birinci sınıftır.** Her araç ve komutun kısayolu vardır ve görünür durumdadır (şeridin ve komut aramanın ipucu, menü, F1 listesi).
5. **Dürüst arayüz.** Yapılmamış özellik "geliştirme aşamasında" yazar. Koordinat dönüştürülmüyorsa bunu açıkça söyler. Sessiz başarısızlık yoktur.
6. **Masaüstü iş istasyonu.** Uzun oturumlar için tasarlanır: yüksek bilgi yoğunluğu, düşük göz yorgunluğu, sabit yerleşim. Mobil hedeflenmez.

---

## 2. Marka

| Öğe | Kural |
|---|---|
| Ürün adı | **KentOS CAD** (pencere başlığı, Hakkında penceresi) |
| Sekme satırındaki yazı | **KentOS** (arayüz yazı tipi, 700, `--fs-md`, marka laciverti `--c-brand-text`; “OS” 500) ve ▾ |
| Logo | **Lacivert karo üstünde K.** 22×22 yuvarlak köşeli karo (r 6), açık maviden (`--c-brand-hi`) laciverte (`--c-brand`) çapraz geçişli, içte ince açık çizgi; üstünde beyaz (`--c-brand-ink`) K: dikey gövde ve kollar, birleştikleri yerde bir ölçme noktası (dolu daire) bulunur. 20×20 ızgara, 2,1 px çizgi, yuvarlak uçlar. |

Logo ve yazısı **her zaman laciverttir** (`--c-brand*` jetonları; karo iki temada da lacivert, yazı koyu temada açık lacivert, açık temada lacivert); kullanıcının seçtiği vurgu rengini izlemez, çünkü markanın kendi rengidir. Logo döndürülmez, başka renge boyanmaz; altında hafif bir gölge vardır. Logo ile yazı bir düğmedir: tıklayınca uygulama menüsü açılır (§7.1.1).

**Masaüstünde logo resmi** (`crates/ui/src/widget/brand.rs`): verilen büyük PNG'ler ekranda küçültülerek çizilmez (GPU
mipmap'siz örnekler, kenarlar kırılır). Logo ve işaret, kullanıldıkları boyutlara 1× ve 2× aygıt pikseliyle bir kez
küçültülüp `assets/images/brand/` altında durur (`python3 scripts/assets/brand_sizes.py`: kırpma, doğrusal ışıkta,
önceden çarpılmış alfayla Lanczos-3); uygulama pencerenin ölçeğine göre seçip piksel piksel çizer. Logo yeni bir boyutta
kullanılırsa boyut betiğe ve `brand.rs`'in listesine eklenir.

---

## 3. Renk

Renkler **rol** adıyla kullanılır, değerle kullanılmaz. Arayüz kodunda renk
yazılmaz; çizim alanı renkleri de jetonlardan okunur. Koyu ve açık temanın yanında gece ve yüksek karşıtlık temaları
vardır (ADR 0126).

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
| `--canvas-axes` | `#ffffff52` | Hayalet eksenler: sıfır noktasından geçen koordinat eksenleri, artı yönleri düz, eksi yönleri kesikli (6 px aralık), adları artı uçlarında, görünümün kenarının 16 px içinde (X ve Y); sıfır noktasında 3,5 px halka ve soluk “0,0” ([ADR 9396](docs/adr/kenet-secim-gorunum.md)). Açık zeminde `#00000052` |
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

  Taslak siyah (`ink`), yapı açık mavi ve hafif dolgulu, eşyükselti kahverengi, kot noktası yeşil artıdır.

- Kullanıcı renk paleti (`DRAW_COLORS`): Kırmızı, Sarı, Yeşil, Camgöbeği, Mavi, Eflatun, Gri. İsimlerle sunulur.

### 3.5 Vurgu rengi seçenekleri

**Uygulama ayarları → Görünüm → Vurgu rengi** (`appearance.accent`; [ADR 0126](docs/adr/arayuz.md)): renk çemberinin sırasıyla **Lacivert** (varsayılan), Mavi, Petrol yeşili, Yeşil, Amber (§3.1–3.2'deki değerler), Turuncu, Bordo, Pembe, Mor, Gri ya da kullanıcının kendi rengi (`#RRGGBB`; temanın zemininde okunur kalacak kadar açılır ya da koyulaşır). Her vurgu temaya göre ayarlanır: koyu temada okunabilsin diye açık bir ton (lacivertte `#4c7fe0` dolgu, `#8fb3f5` metin), açık temada koyu ton (lacivertte `#1f4a96`). Lacivert, petrol ve bordoda dolgu üstündeki mürekkep beyazdır. Çizimdeki seçim rengi (`--canvas-accent`) vurguyu izler. Uyarı turuncusu (`--c-warn`), kenet yeşili ve hata kırmızısı hiçbir seçenekte değişmez. Seçimde her renk, yarısı koyu temanın yarısı açık temanın tonu olan yuvarlak bir örnekle gösterilir.

### 3.6 Çizim kalitesi

**Uygulama ayarları → Çizim motoru** (tipli ayarlar `graphics.msaa`, `graphics.hiDpi`; bu cihaza özgü, [ADR 0023](docs/adr/arayuz.md)):

- **Hazır ayar:** **Hızlı** (kenar yumuşatma yok, mantıksal piksel başına bir piksel; Retina ve 4K ekranda dörtte bir piksel), **Dengeli** (tam çözünürlük, kenar yumuşatma yok), **Kaliteli** (varsayılan; 4× kenar yumuşatma ve tam çözünürlük). Hazır ayar yalnız iki değeri doldurur; değerler hiçbirine uymuyorsa seçili dilim **Özel**'dir (seçilemez). Kalite ayarları yalnız çizim alanını etkiler: arayüz, düğmeler, kaplamalar, araç önizlemeleri ve yazılar her zaman tam kalitede çizilir (sahibin kararı, ADR 0023 eki).
- **Kenar yumuşatma (MSAA):** Kapalı, 2×, 4×, 8×, 16×. Aygıtın desteklemediği sayı istenebilir; desteklenen en yakın alt sayı kullanılır ve altındaki not “İstenen 8×, kullanılan 4×.” diye nedeniyle söyler (uyarı notu). Eşitse bilgi notu kullanılanı ve aygıtın sayılarını söyler.
- **Tam çözünürlük (HiDPI)** anahtarı ve çizim hedeflerinin yaklaşık ekran belleği.
- Değişiklik Kaydet ile hemen uygulanır. Kalın ve kesikli çizgilerin kenarı gölgelendiricide yumuşatıldığı için her kademede düzgündür; fark ince çizgilerde ve dolgu kenarlarında görünür.

---

## 4. Tipografi

| Aile | Kullanım |
|---|---|
| **Plus Jakarta Sans** (varsayılan; değişken ağırlık) | Bütün arayüz metni. **Uygulama ayarları → Görünüm → Yazı tipi** (`appearance.uiFont`, ADR 0126) ile Inter, IBM Plex Sans, Source Sans 3, Noto Sans, Roboto ya da sistemin yazı tipi seçilir. |
| **Barlow** (varsayılan çizim yazı tipi) | Çizimin kendi yazıları: yazı nesneleri ve ölçü değerleri. **Proje ayarları → Genel → Çizim yazı tipi** (`doc.settings.drawingFont`, projeyle kaydedilir; yeni projelerin varsayılanı Uygulama ayarları → Yeni projeler) ile klasik teknik çizim yazıları seçilir: Arimo (Arial ölçülerinde), Overpass (DIN/ISO), Quicksand (ince, yuvarlak uçlu; plotter yazısına benzer), Architects Daughter (mimari el yazısı), Courier Prime (daktilo), IBM Plex Mono. Veridir; arayüz yazı tipi seçimini izlemez. |
| **IBM Plex Mono** (400, 500; `appearance.monoFont` ile JetBrains Mono) | Komut satırı girdisi, komut geçmişi, takma ad gösterimi (`PL`) ve kod. Bir de **sütunda hizalanacak sayılar** (koordinat, ölçü, tablo değeri): Plus Jakarta Sans'ın rakamları orantılıdır, iced 0.14 `tnum` özelliğini açamaz ([ADR 0804](docs/adr/arayuz.md)). Adlar, sözcükler, kısayollar, sayaçlar ve tek başına duran sayı mono yazılmaz. |

**Yazı tipleri uygulamayla gelir, internetten yüklenmez** (`paket/fonts/`, her birinin yanında lisansı). Seçim kartında her yazı tipi kendisiyle yazılır (“Ağ Şı İ 123”). Arayüz yazı tipi çizim alanındaki işaretlere (kenet adı, ölçek çubuğu, kuzey oku) de uygulanır; çizimdeki yazı nesneleri ve ölçü değerleri veridir, yazı tipi değişmez.

Rakamlar her yerde **sütunda hizalanacak biçimde** (tabular) yazılır, böylece koordinatlar imleç hareket ederken titremez.

### 4.1 Ölçek

Bütün boyutlar `--ui-scale` ile çarpılır. **Uygulama ayarları → Görünüm → Yazı boyutu** piksel olarak saklanır (`appearance.textSize`, 11–18, varsayılan 13; ADR 0126). Hazır adımlar: Küçük 12, Standart 13, Büyük 14, Çok büyük 15, En büyük 16. En büyükte de şerit 1100 px'te her sekmeye sığar.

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
- Çizim alanının yazıları arayüzün yazı ölçeğinden etkilenmez; boyları veridir.

---

## 5. Ölçüler ve yerleşim

### 5.1 Kabuk

Tek kabuk şerittir (sahibin kararı, ADR 0155). Menü çubuğu, araç çubuğu ve kayan araç kutusu yoktur.

```
┌ Sekme satırı (32) ─ K KentOS [💾 ↶ ↷ ▾] │ Dosya  Giriş  Mimari  Belge ve teslim  Ekle  Açıklama  …  [Seçim 3] ─ proje adı ─ [⌕ Menülerde ara Alt+Q] ? ⌃ ┐
├ Paneller (96) ─ [Yapıştır│kes kopyala …] │ [seç, tümünü seç …] │ [Çizgi Çoklu çizgi│kapalı alan daire …] │ … │ [■ Katman ▾]│[Renk ▾ Tip ▾ Kalınlık ▾] ┤
│                                       Pano          Seçim                     Çizim ↘                         Katmanlar ↘   Özellikler ↘                  │
├──────────────────────────────────────────────────────────────────────────────────┬──────────────────────────────────────┤
│                                                                               K │ Katmanlar (ağaç)                   │
│                                                                               ↑  │                                     │
│                         Çizim alanı                                              ├──────────── ayırıcı ────────────────┤
│                                                                   0 ─── 50 m   │ Öznitelikler                       │
├ [alt panel: Komut geçmişi | Koordinat listesi | Arama | Uyarılar] (F2)          │                                     │
├ Komut satırı (36) ─ İstem: [girdi……]                                          ⌃ │                                     │
├ Durum çubuğu (28) ─ X … Y … │ mesaj │ n seçili │ ▪Kenet ▪Izgara ▫Orto ▫Kutupsal │ Ekran 1:2.470 │ koordinat sistemi  ┤
```

- En küçük kabuk boyutu 1100×600 px. Daha küçük pencerede yerleşim bozulmaz.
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

Masaüstünde satır ile kontrol aynı modüldür ([ADR 0804](docs/adr/arayuz.md)): bir panelde her şey 28'lik kareli kâğıda oturur. Yoğunluk bileşen başına seçilmez, girdilerin ikinci bir boyu yoktur. 22 px yalnız bir satırın içinde duran küçük düğmelerindir (`metrics::action_small`, `metrics::icon_small`). Uygulamalar iced'in `text_input`'unu kendi iç boşluğuyla kurmaz: `text_field`, kendi çerçevesi olan satırda `bare_field`; düğmeler `metrics::action`, yalnız ikonlular `metrics::icon`. `crates/ui/tests/control_heights.rs` bunu 11–18 px'te ölçer.

### 5.3 Köşe yarıçapları (hiyerarşi)

| Jeton | Değer | Kullanım |
|---|---|---|
| `--r-xs` | 2 | Renk örneği |
| `--r-sm` | 4 | Düğme, alan, açılır liste |
| `--r-md` | 6 | Menü, not kutusu, kart |
| `--r-lg` | 10 | Pencereler, tema kartı |

Dok içine yerleşik paneller köşesizdir (0).

**Uygulama ayarları → Görünüm → Biçim → Köşeler** (`appearance.corners`; [ADR 0127](docs/adr/arayuz.md)) kademeleri birlikte değiştirir: Keskin (dörtte bir, en çok 2 px; klasik CAD programları gibi), Yumuşak (varsayılan, tablodaki değerler), Yuvarlak (1,6 katı). Haplar ve daireler değişmez. Masaüstü aynı kademeleri KentOS UI'ın `theme::shape`'iyle uygular.

### 5.4 Gölge

Yalnızca **yüzen** öğeler gölge alır: komut şeridi, imleç yanındaki değer girişi ve şeridin harf ipuçları (`--shadow-float`); menü, ipucu ve pencere (`--shadow-pop`). Paneller ve kartlar gölgesizdir; ayrım kenarlıkla yapılır. **Görünüm → Biçim → Gölgeler** (`appearance.shadows`): Kapalı, Hafif (varsayılan), Belirgin; yerleşik paneller her seçenekte düzdür.

Tek istisna şeridin gölgesidir (§7.3.1): şeridin altında yalnız çizim alanına düşen hafif bir gölge (`--shadow-bar`) şeridi çizimin üstünde duran bir yüzey gibi ayırır. Yandaki paneller şeritle aynı düzlemdedir, gölge almaz. Koyu temada gölge daha yoğundur, çünkü koyu zeminde az görünür.

---

## 6. İkonografi

- 20×20 viewBox, `stroke="currentColor"`, 1,5 birim çizgi (kullanım incelemesi G30-49'dan önce 1,4), yuvarlak uç ve birleşim. Dolgu yoktur; istisna tutamaçlar ve kasıtlı %14–35 saydam alan dolguları.
- **Tutamaçlar:** çizim aracı simgelerinde tıklamaların düştüğü noktalar 3×3 px dolu karelerle gösterilir (çizgi: iki uç; dikdörtgen: iki karşı köşe). Bu, aracın nasıl kullanıldığını anlatır.
- Her ölçü türünün kendi simgesi vardır: ölçülen şey kalın çizgi, ölçü ve uzatma çizgileri ince (1,1) ve açık uçlu oklu, değer kısa bir çubuk. Hizalı (eğik kenara paralel ölçü), Doğrusal (eğik kenar, yatay ölçü), Açı (iki kol, aralarında yay), Yarıçap (merkezden çembere tek ok), Çap (merkezden geçen, iki oklu), Koordinat (noktadan yukarı Y, sola X), Yay uzunluğu (yay, çevresinde ölçü yayı ve ⌒ işareti), Kırıklı yarıçap (kırıklı çizgi, büyük yay), Semt (kuzey oku, kenar, saat yönünde yay), Eğim (eğik zemin, iniş oku, %), Zincir, Baz ve Hızlı ölçü.
- Bir aracın her yöntemi kendi simgesini taşır (Daire: merkez, 2 nokta, 3 nokta, teğetler; Yay; Buda ve Uzat'ın Çit'i; Ara nokta, Kesişim noktası, Parçala ve Kot ver'in yolları; paftanın hazır görünüşleri); bir açılır listede aynı simge iki kez yoktur. Köşe araçlarında aracın yaptığı kenar kalın (2,4), korunan kenarlar ince ya da tutamaçlıdır. Dosya biçimlerinin al ve ver simgeleri sayfa, solunda içe ya da dışa ok ve biçimin işaretidir (DXF tutamaçlı çizgi, NCZ N, PDF P, PNG resim). Panelin simgesi ilk komutunundur; katlanmış panel onunla görünür.
- Boyutlar: menü ve panel 16, ağaç satırı 15, küçük düğmeler 14. Şeritte büyük düğme 32 (çizgi kalınlığı büyümez: 1,5 px), küçük düğme 16.
- Yeni simge arayüz kataloğuna (`catalog/v1/desktop.json`, `icons`) eklenir ve ailenin ölçüsüne uyar (§7.3.1, Şeridin görsel dili). Dış simge kütüphanesi kullanılmaz.

---

## 7. Bileşenler

### 7.1 Menü çubuğu

Kaldırıldı (ADR 0155): menüler şeridin sekmeleridir; proje adı, kaydedilmemiş noktası, koordinat sistemi düğmesi ve **Tam ekran** düğmesi şeridin sekme satırındadır (§7.3.1).

### 7.1.1 Uygulama menüsü

Şeridin sekme satırındaki KentOS logosuna tıklayınca açılır (`apps/desktop/src/shell/app_menu/`, ADR 0050).

- **Panel:** logonun altında, ~780 px genişliğinde, `--c-popover` zeminli, `--r-lg` köşeli ve `--shadow-pop` gölgeli. **Başlık:** 28 px logo, lacivert “KentOS” ve ikincil “CAD”, altında çizimin adı (kaydedilmemişse sonunda •); başlığın zemini laciverten saydama hafif bir geçiştir.
- **Sol sütun:** Yeni, Aç, Kaydet, Farklı kaydet, İçe aktar ▸, Dışa aktar ▸, Yazdır ve pafta, Proje ayarları. Satırda 34 px zeminli simge, ad (600) ve altında durumu söyleyen üçüncül satır (Kaydet'te dosyanın adı ya da “İlk kayıtta yer sorulur”); sağda kısayol ya da ›.
- **Sağ bölme:** ▸ taşıyan satırın üzerine gelince ya da odaklanınca onun içeriği, başta “Bu çizim”: adı ve nerede durduğu, yongalar (koordinat sistemi, ölçek, çizim yazı tipi), nesne ve katman sayısı, kayıt durumu (kaydedilmemişse vurgu noktası ve Kaydet düğmesi) ve hızlı karolar (Yeni proje, Dosya aç, DXF içe aktar).
  - **İçe/Dışa aktar:** biçimler iki satırlı satırlardır; solda eş aralıklı yazılı biçim rozeti (DXF, DWG, NCZ …), ad ve ne aldığı; hazır olmayanın sağında “Yakında” hapı.
- **Alt şerit:** Uygulama ayarları, Kısayollar, Hakkında; sağda “KentOS CAD”.
- **Klavye:** logoda Enter, Boşluk ya da ↓ açar; ↑/↓ satırlar arasında, → sağ bölmeye, ← geri; Esc kapatır ve odağı logoya verir. Bir satır komutunu çalıştırınca, dışarı basınca ya da pencere boyutu değişince kapanır.
- Olmayan komut şeritteki gibi soluk durur ve nedenini söyler. Kısayol başlığın satırındadır. Menü açıkken bütün tuşlar ona gider.

### 7.2 Açılır menü (PopupMenu)

- **Satır düzeni:** onay sütunu (✓), simge ya da renk örneği, etiket, ipucu (sayı, birim), kısayol ve alt menü oku. Her
  liste seçileni aynı işaretle gösterir: işaretlenebilir satır da bir gruptan tek seçilen satır da ✓ alır ([ADR
  9392](docs/adr/arayuz.md)).
- **İki satırlı öğe** (`MenuItem.detail`): adın altında ne yaptığını ve nasıl kullanıldığını söyleyen üçüncül renkte bir satır; simge 22 px'e büyür. Adından anlaşılmayan yöntemler için kullanılır (ör. Nokta hesabı).
- Açma ve kapama durumu olan komutlarda simge yerine onay sütunu gösterilir. Araç komutları eylem olarak simgeyle gösterilir.
- **İşaret listesi** (art arda işaretlenen türler: Seçim süzgeci, Kenet türleri, Çakışma'nın katmanları; [ADR 0187](docs/adr/kenet-secim-gorunum.md) 8 Ekim eki): yukarıdaki kuralın istisnasıdır. Her satır komutun kısa adını (“Nokta”, “Uç nokta”) ve simgesini onay sütununun yanında gösterir, başlıklı blok başlığıyla başlar, satır seçilince menü açık kalır ve işaretler yerinde yenilenir; toplu satırlar (“Bütün türler”, “Hiçbir tür”) da açık bırakır. Esc, dışarı tıklamak ya da sıradan bir satır kapatır. KentOS UI'da `Menu::stay`.
- Devre dışı öğeler soluk görünür ama listede kalır; kullanıcı özelliğin varlığını görür.
- Ekran kenarına sığmazsa yukarıya ya da sola açılır.
- **Her menü tek sütundur** (sahibin kararı, 1 Aralık 2026; [ADR 9391](docs/adr/arayuz.md)):
  iki sütun bir menünün kendi komutlarıyla çizim yardımcılarını ayırıyor, alt menüye giden imleç öbür sütunun
  satırlarından geçiyordu. Alt menü satırının yanında, satırla aynı hizada açılır; pencereden uzun menü kayar.
- **Uzun liste** (düğmeden açılan, 12'den çok komut): başında listenin kendi arama satırı durur
  (büyüteç ve “Bu listede aramak için yazın”): menü açıkken yazılanlar listeyi o harfleri söyleyen satırlara indirir
  (Türkçe harfler katlanır, takma adlar da sayılır), kalanların bölüm başlıkları üstlerinde kalır, ilk kalan vurgulanır;
  Esc önce yazılanı temizler. Uzun listede o listenin son çalıştırılan beş komutu en üstte “Son kullanılanlar”
  başlığıyla durur. Sağ tık menüsünde arama satırı yoktur: imlecin yanında okunur.

### 7.3 Araç çubuğu

Kaldırıldı (ADR 0155): geçerli özellikler (katman, renk, tip, kalınlık) ve çizim ölçeği şeridin Giriş sekmesindedir (§7.3.1).

### 7.3.1 Şerit

Tek kabuktur (ADR 0155). Sekmeleri katalogdan gelir (`catalog/v1/ribbon.json`, `scripts/ui/ribbon.py`).
Düzenin kuralları [ADR 9390](docs/adr/arayuz.md)'dadır ve `make guard` onları katalogdan
denetler (`scripts/dev/ribbon_rules.py`).

- **Sekme satırı** (`--menubar-h`, `--c-menubar` zemini): logo ve KentOS; **hızlı erişim** (Yeni, Aç, Kaydet, Farklı kaydet, Yazdır, Geri al, Yinele her
  zaman; şeritteki bir düğmeye sağ tıklayarak eklenen komutlar ve ▾ özelleştir menüsü); sekmeler; proje adı ve
  kaydedilmemiş noktası; **Menülerde ara** kutusu (`Alt+Q`), koordinat sistemi (tıklayınca Proje ayarları → Koordinat
  sistemi), **Tam ekran**, Yardım (?) ve daraltma düğmesi.
- **Sekmeler** §7.3.2'dedir. Sıra: Giriş, Ekle, Açıklama, Parametrik, Görünüm, Yönet, Çıktı, Ek araçlar; Mimari'nin kendi sekmeleri (Mimari, Belge ve teslim) onlardan sonra gelir (ADR 9504). Açık sekme ana metin rengi, 600 ağırlık ve 2 px amber
  alt çizgidir (dok sekmeleriyle aynı, §7.5).
- **Sekmenin yükü:** bir sekmede görünür düğmeler (bölünmüş düğme ve açılır menü birer) 40'ı geçmez; grupların köşe
  listeleri sayılmaz (ADR 9504). Bir sekmede aynı ad iki kez geçmez.
- **Bağlamsal sekmeler:** yalnız seçili nesne varken sekmelerin sonunda görünür; seçimin rengindedir (amber metin, üstte
  amber çizgi, sayı yumuşak amber hapta). Seçim bitince kaybolur ve önceki sekmeye dönülür.
- **Çalışan araç noktası:** çalışan araç açık olmayan bir sekmede de bulunuyorsa o sekmenin sağ üstünde 5 px amber nokta
  vardır; ipucu aracın adını söyler.
- **Alt kenar:** 1 px çizgi; altında yalnız çizim alanına düşen hafif gölge (`--shadow-bar`, §5.4), yan paneller
  gölgesizdir.
- **Gruplar:** sekme başına başlıklı gruplar; aralarında 1 px çizgi. Grubun adı altta, ortada, küçük (`--fs-2xs`) ve
  üçüncül renktedir; her grupta ortadadır. Grubun seyrek araçları ya da ayarı varsa, başlık hizasında sağ alt köşede
  yazılı bir “Diğer ▾” düğmesi durur; grubun adı soluk, “Diğer ▾” adların rengindedir (yazısız bir ok görülmüyordu,
  [ADR 9395](docs/adr/arayuz.md)). Açtığı panelde sırayla grubun görünür araçları (grubun adı altında), seyrek araçlar (katalogdaki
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
  Değiştir grubu sıkışıktır: hepsi küçük.
- **Bölünmüş düğme (aile ve yöntemler):** bir türün araçları (Çizgi ▾: paralel, dik in ve çık, teğet, ışın, yardımcı
  çizgi; Nokta ▾: böl, ara ve kesişim noktası, dördüncü köşe; Daire ▾: yöntemleri, halka, dilim) ve yöntemleri olan bir
  araç (Yay ▾: 3 nokta, merkez, devam) tek düğmedir. Seyrek araçlar köşe listesinde değil, türlerinin düğmesinin
  listesindedir. Bir aracın yöntemleri listede aracın adı altında bir bölümdür. Üst parça (büyükte simge) son seçileni
  çalıştırır; alt parça (büyükte ad ve ▾, küçükte ▾) listeyi açar. Küçükte gövdeyle ▾ arasında ince dikey bir çizgi
  vardır ([ADR 9392](docs/adr/arayuz.md)); büyükte iki yarı üzerine gelince ayrı
  aydınlanır, aralarına çizgi çekilmez ([ADR 9395](docs/adr/arayuz.md)). Yüzde ne seçilirse seçilsin ailenin adı durur, düğmenin
  genişliği değişmez; ilk giriş seçili değilse büyük düğmede seçilen yol adın altında soluk ve küçük yazılır (“3 nokta
  ▾”), küçükte ipucunda ve ikondadır. Kendi simgesi olan yöntem (ölçü türleri) listede o simgeyle görünür. Yöntem aracı o
  seçenekle başlatır (istemde tuşa basılmış gibi). Son seçim oturum boyunca hatırlanır, listede ✓ alır. Tek aracı kalan aile o aracın düz düğmesidir. Kısayol yalnız komutu olduğu gibi başlatan satırda yazılır; yöntem satırı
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
  ([ADR 9393](docs/adr/arayuz.md)).
- **Pencere daralınca** gruplar sağdan sola, her biri bir adım inerek küçülür: büyük → küçük etiketli → grubun adını ve
  simgesini taşıyan tek düğme. Katlanmış grubun paneli köşenin panelidir: araçları, seyrek araçları bölüm olarak ve ayarı;
  alt menü yoktur. Yalnız simge basamağı yoktur. Genişlik kazandırmayan adım atlanır. Son adımdan artan yer geri verilir:
  önce korunan gruplar, sonra soldan sağa her grup hâlâ sığan en büyük hâline döner. Sekmenin ana araçları (korunan
  gruplar: Giriş'te Çizim ve Değiştir) büyük düğmelerini öbür gruplar tek
  düğmeye katlanana kadar korur (sahibin kuralı, 24 Kasım 2026). 1440 px'te bir sekmede en çok bir grup katlanır; sekiz gruplu Giriş'te Çizim, Değiştir ve
  Katmanlar açık kalır, öbürleri adlı düğmelerindedir; Görünüm'de Paletler ve Arayüz katlanır (ADR 9504); 1024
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
- **Yapım** (KentOS UI, ADR 0051): genişlikler yazı ölçümünden hesaplanır. Düğmeler kataloğun ölçülerindedir ve
  kataloğun ikonlarını taşır ([ADR 0054](docs/adr/arayuz.md)): satır 24 px, büyük ikon 28 px ve
  sabit 1,55 px çizgi; ikon dinlenirken ikincil, üzerine gelince ana renk. Görünüm sekmesinde çizimin gruplarından sonra
  arayüzün kendi grupları durur: Tema (Koyu, Aydınlık, Gece, Yüksek karşıtlık; on vurgu ve özel renk), Çizim zemini,
  Yazı tipi, Eş aralıklı ve Yazı boyutu.

#### Şeridin görsel dili

Şeridin ölçüleri ve durumları tek tablodadır ([ADR 9394](docs/adr/arayuz.md)). Sayılar 12 piksellik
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

Resim sınamaları: `ribbon_grid_tests::screens` (her sekme 1024, 1372 ve 1920 px), `long_menu_tests::screens`,
`button_kind_tests::screens`, `passive_tests::screens` (`.run/gui-evidence/kullanim-9390` … `9393`).

### 7.3.2 Proje türleri

Bir tür vardır: Mimari projesi (teknik çizim). Harita, CBS ve Yol türleri ile tür seçimi kaldırıldı
([ADR 9500](docs/adr/9500-only-mimari.md)).

- **Sekmeler:** Dosya, Giriş, Mimari, Belge ve teslim, Ekle, Açıklama, Değiştir, Görünüm, Yönet, Çıktı. Giriş gündelik
  çizim, değiştirme ve açıklama araçlarını, katmanları ve geçerli özellikleri bir arada tutar; Yönet stilleri,
  denetimleri, otomasyonu ve eklentileri; Çıktı paftaları ve projeden çıkan her şeyi (yazdırma, yayın, dışa aktarma,
  paket).

### 7.4 Kayan araç kutusu

Kaldırıldı (ADR 0155): her araç şeridin sekmelerindedir; aracın kısayolu, açıklaması ve kullanım adımları şerit düğmesinin ipucunda ve aramada görünür.

### 7.4.1 Komut şeridi

Bir komut çalışırken çizim alanının üst ortasında yüzen şerittir (`apps/desktop/src/shell/command_bar.rs`). Fare kullanıcısı alttaki komut satırına bakmadan ne yapacağını buradan okur.

- **Sol sütun:** araç simgesi (amber) ve adı (600), beklenen adım (ana metin), köşeli parantezdeki notlar (üçüncül) ve **seçenek düğmeleri**. Düğmede seçenek adı, varsa şu anki değeri (amber) ve aynı işi yapan tuş (küçük tuş etiketi) yazar: `Yay Y`, `Kopya açık K`, `Son yarıçap 3.000 m Enter`.
- **Sağ sütun (sabit):** ince ayırıcıdan sonra fare hatırlatması: `Sağ tık` onayla / bitir, `Esc` çık.
- Seçim aracı boştayken şerit gizlidir; tutamaç düzenlenirken görünür.
- Alttaki komut satırı da aynı seçenekleri düğme olarak gösterir.
- Şerit bir tercihtir: Uygulama ayarları → Görünüm → Fare yardımcıları → **Komut şeridi** (`drafting.commandBar`), **varsayılan kapalı**. Sahibin gözlemi (26 Eylül): aynı adım ve seçenekler alttaki komut satırında daha derli toplu duruyor. Kapalıyken komut satırı şeridin yalnız kendisinde olanları da gösterir: **Nokta hesabı** düğmesi ve tek seferlik kenet etiketi (“Sonraki tık: Orta nokta” ×).
- Şeridin üstüne yapılan tıklama alttaki çizime geçmez.

### 7.4.2 Fare yardımcıları

- **İmleç yanında değer girişi:** imlecin sağ üstünde, amber çerçeveli küçük bir kart; içinde eş aralıklı yazıyla (`--font-mono`) değer alanı ve altında kabul edilen biçimler (`mesafe · X,Y · @dX,dY · @mesafe<açı`; `--fs-2xs`, üçüncül renk). Kartın alt kenarı imlecin 8 px üstündedir; kilit çipleri eklendikçe yukarı uzar. Aracın kendi ölçü etiketi imlecin sağ altında kalır; ikisi çakışmaz. Çizim alanının sağ kenarında imlecin soluna geçer, üst kenarda aşağı kayar; alanın dışına çıkmaz.
- **Bilgi kartı:** imlecin sağ altında, panel zemininde; başlıkta tür ya da ad (600) ve sağda katman örneği ile adı; altında ince çizgiyle ayrılmış iki sütunlu değerler (etiket üçüncül, değer sağa yaslı). Fareyle etkileşmez. En çok 280 px × yazı ölçeği genişliğindedir, çizim alanından 16 px dar; uzun ad ve metin bu genişlikte, gerekirse kelime içinden satır atlar. Katman adı türün yanına sığmazsa altına iner ve orada satır atlar (örneği ilk satırda). Yer: imlecin 18 px sağı, 20 px altı; sağa sığmazsa aynı uzaklıkta soluna, alta sığmazsa üstüne geçer; sonra çizim alanının kenarından 8 px içeride tutulur.
- **Tek seferlik kenet etiketi:** komut şeridinde yumuşak amber zeminli "Sonraki tık: Orta nokta" ve × düğmesi.
- **Kilitler** (ADR 0166 §6): değer kartı bir kilidin değerini sorarken alanın solunda kilidin adı ("Uzunluk", "Açı", "Sapma"; vurgu renginde, 600) ve altında "Enter kilitler · Tab öbür değere geçer · Esc kapatır". Etkin kilitler alanın altında çiptir: kenet renginde (`--canvas-snap`) 1 px çerçeve, küçük kilit ikonu, eş aralıklı yazıyla "Uzunluk 12.000 m" ve × (üçüncül, üzerine gelince yüzey). Çizimde kilitli doğrultu başvurudan geçen, kilitli uzunluk başvurunun çevresinde kesikli (3/4 px, %85) kenet renginde çizgidir; Nesneye paralel ya da dik kilidin seçildiği kenar (ya da yay) kilit durdukça kenet renginde 2 px düz çizilir; kenar beklenirken imleç seçme biçimindedir; Dik açı durum çubuğunda Orto'nun yanında bir hücredir, kılavuz çizmez (önizlemenin kenarı dik açıyı gösterir); Referans noktası'nın ya da Yapım kipinin noktası kenet renginde 12 px çarpı ve sağ üstünde haleli “R” ile çizilir; kart kapalıyken imlecin sol üstünde kenet etiketi yazısında "Kilit: Uzunluk 12.000 m · Açı 45.0000°" (çerçeveli, yarı saydam zeminli). Komut satırında istemin yanında aynı sözler ve ×; satıra sığmayan seçenekler Diğer'e giderken bu çip ve tek seferlik kenetin “Sonraki tık” çipi satırda kalır. Kilit değişince (kartta Tab ya da Enter, çipin ×'i, menü) aracın önizlemesi ve ölçü etiketi imleç kıpırdamadan yeni noktayı gösterir.
- **Kenet simgeleri:** kenet türünün çizimdeki işareti (kare, üçgen, daire, eşkenar dörtgen, çarpı, dik açı, teğet, kum saati) düz çizgiyle, üzerinde durduğu geometri kesikli çizilir. Menülerde 16 px'tir.
- **Nesne izleme:** alınan izleme noktaları kenet renginde (`--canvas-snap`) 10 px'lik artıdır. Kilitlenilen hiza, noktadan başlayıp ekran kenarına kadar uzanan ince kesikli (3/4 px, %85) çizgidir. İmlecin sağ üstünde kenet etiketiyle aynı yazıda "İzleme 12.500 m < 90°" ya da "İzleme: kesişim" yazar.
- **Sağ tuş menüleri:** komut menüsünde başlık olarak aracın adı; önce Onayla/İptal, sonra aracın seçenekleri (sağda tuşları), sonra "Tek seferlik kenet" alt menüsü ve çizim yardımcıları. Tutamaç menüsü başlığı "Köşe 3" ya da "Kenar 2" biçimindedir.

### 7.4.3 İpuçları

İpucu zemini iki temada da koyudur (`--c-tooltip`). Mürekkebi tema metin jetonlarından değil, kendi jetonlarından alır: `--c-tooltip-text`, `--c-tooltip-text-2`, `--c-tooltip-line`, `--c-tooltip-accent`. İpucunun içine `--c-text*` ya da `--c-line` yazılmaz; açık temada koyu zeminde koyu yazıya dönüşür.

### 7.5 Dok panelleri

- **Yuva sekmeleri:** bir yuvanın panelleri yan yana sekmelerdir. Sekme başlığı kadar geniştir, ikonuna inmez, daralmaz; seçilince genişliği değişmez ([ADR 0806](docs/adr/arayuz.md)). Sığmayınca şerit kayar: sağda `‹ ›` okları (her basış bir sekme), tekerlek de kaydırır, kesilen kenar zemine doğru solar; `⋯` bütün panelleri listeler; seçilen sekme görünür yapılır. Etkin sekmede 2 px vurgu alt çizgisi vardır.
- **Eylemler:** panelin eylem düğmeleri sekmelerin yanına sığarsa başlığın sağında, sığmazsa altında kendi satırındadır: sekmelerle karışmaz. Kısa bilgi ("13 katman", "#284") sığmazsa görünmez.
- **Başlık:** katlama oku, başlık (600), üçüncül meta ("13 katman", "#284") ve sağda simge düğmeleri.
- **Katman ağacı:**
  - Satır sırası: girinti, katlama oku, renk örneği ya da klasör, ad, nesne sayısı, göz ve kilit.
  - **Etkin katman** solda 2 px amber çubuk ve kalın adla gösterilir.
  - Gizli katmanın adı %45 saydamdır. Kilitli katmanın kilidi amberdir.
  - Çift tıklama etkin yapar, Boşluk gizler, F2 yeniden adlandırır, sağ tık bağlam menüsünü açar.
  - Göz, kilit ve renk düğmeleri tıklanınca klavye odağını almaz: Enter ve Boşluk ağaçta ya da çizimde kalır.
- **Öznitelikler** ([ADR 9254](docs/adr/arayuz.md)):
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
- **Alt panel isteğe bağlıdır** (F2). Sekmeleri: Komut geçmişi (zaman, simge, metin), Koordinat listesi (Köşe, X (sağa), Y (yukarı), Kenar, Açı; dipte alan ve çevre), Arama, Mimari denetim, Eklenti denetimi, Çizim denetimi, Çalışan işler, Python ve Uyarılar (okunmamış sayısı rozetle). Sekmeler sığmayınca etkin olmayanlar yalnız simgeleriyle görünür, adları ipucundadır.

### 7.7 Durum çubuğu

- Hücreler: imleç koordinatı (tabular, X/Y) │ son mesaj (5–9 sn görünür) │ seçim sayısı (amber) │ çizim yardımcıları │ ekran ölçeği (tıklanınca ölçekler ve “Ölçek yaz…”; yazarken hücrenin yerinde “Ekran 1:” ve alan, Enter uygular, Esc bırakır) │ koordinat sistemi │ çizim motoru (en sağda; küp simgesi ve “wgpu”, ipucunda son karenin sayıları).
- **Çizim yardımcısı düğmeleri** bir gösterge lambası taşır: kapalıyken boş kare, açıkken dolu amber kare. Metin kapalıyken üçüncül renktedir.
- Kenet, Çakışma ve Süzgeç'in sağ tık menüleri **işaret listesidir** (§7.2): türler ve katmanlar menü açıkken art arda işaretlenir. Süzgeç'in listesi Giriş › Seçim süzgeci ▾ ile aynıdır.
- **Pencere daralınca** hücreler, son mesaja kısa bir ileti sığacak yer (yazı boyunun 15 katı) kalana dek sırayla yer açar; her hücre ipucunu ve tıklamasını korur: çizim motorunun adı (küp simgesi kalır), koordinat sistemi hücresi (sekme satırında da vardır), ekran ölçeği, en sonda yardımcı düğmelerinin iç boşluğu. Koordinat, seçim sayısı ve yardımcıların adları her zaman görünür.

### 7.8 İpucu

- Başlık (600), kısayol tuşu ve açıklama (ikincil renk). Hazır değilse amber not eklenir.
- En çok 280 px × yazı ölçeği genişliğindedir; uzun başlık ve açıklama bu genişlikte, gerekirse kelime içinden satır atlar, kısayol tuşu bölünmez. İstenen yanda yer yoksa karşı yana geçer (sağ dokun satırı soluna, alttaki üstüne), sonra pencerenin kenarından 8 px içeride tutulur.
- 450 ms gecikmeyle açılır; bir ipucu kapandıktan sonraki 600 ms içinde komşu öğelerde anında açılır (şeritte gezinirken).
- Tıklamada ve basılı tutmada kapanır; öğenin açılır menüsü açıkken görünmez.

### 7.9 Pencereler

- Karartılmış arka plan, 10 px köşe ve pop gölgesi. Başlık 16 px. Esc ve arka plana tıklama kapatır; pencerenin içine (yazıya, boşluğa) tıklamak kapatmaz.
- **Kapatma düğmesi isteğe bağlıdır** (`Dialog::on_close`, `Dialog::modal`; `Dialog::no_close` gizler; [ADR 0804](docs/adr/arayuz.md)). Başlığın sağında tam ekran düğmesiyle aynı karede durur. Pencereler × ile gelir; iki cevabı olan onay kutusu gelmez.
- **Boyutlanma:** ayrı bir kulakçık yoktur, çekilebildiğini çerçeve söyler. Sağ alt köşenin kavisi biraz kalın ve belirgindir; imleç bir kenara gelince o kenarın çerçevesi vurgu renginde aydınlanır, köşeye gelince kavis kısa kuyruklarıyla. Köşe yarıçapını izler; yüzen araç pencereleri de aynıdır.
- **Boy:** pencere içeriği kadardır, en çok kendi sınırı ya da uygulama penceresi kadar; sığmayınca gövde kayar, başlık ve alt çubuk hep görünür. Kaydırma çubuğu gövdenin yanında durur, içeriğin üstüne binmez. Sekmeli pencereler (ayarlar, yeni proje) sekme değişince boy değiştirmesin diye sabit boydadır. KentOS UI'da `Dialog::scroll` ve `max_height`.
- **Pencere açıkken uygulama kısayolları çalışmaz.** Tab pencerenin denetimleri arasında döner; arka plandakilere geçmez.
- **Ayrı pencere** (`Dialog::window`, [ADR 8060](docs/adr/mimari-3b-ifc.md)): kullanıcının ana pencereden çıkarıp işletim sisteminin kendi penceresine aldığı pencere; ikinci ekrana taşınır. Destek uygulama genelidir: her pencere ortak sözleşmeyi (`windows::OwnWindow`, kılavuz §9.8) yazarak katılır; düğmeler, ipuçlarının biçimi, Esc ve Tab her pencerede aynıdır. İçerik aynıdır, kutu pencereyi doldurur; karartma, boyutlandırma çerçevesi ve tam ekran düğmesi yoktur, pencereyi işletim sistemi boyutlar. Ana pencere bu sırada serbesttir: kısayolları ve çizim alanı ana pencerede çalışır, ayrı pencerede yalnız pencerenin kendi tuşları (Esc, Tab, Ctrl+Enter). Pencereyi taşıyan düğmeler (`Dialog::header_button`: “Ayrı pencerede aç”, “Ana pencereye al”) başlığın sağında, tam ekran düğmesinin solunda durur; simgeleri ne yaptığını ipucuyla söyler.
- **Alt çubuk:** solda ikincil eylem (hayalet düğme), sağda "Vazgeç" ve birincil eylem. Birincil eylem, değişiklik yoksa devre dışıdır.
- **Tek birincil düğme** kuralı: bir yüzeyde yalnızca bir dolu amber düğme bulunur.
- **Liste ve ayrıntı** (`kentos_ui::widget::ListDetails`; liste ve ayrıntı kalıbının yan yana biçimi): bir koleksiyonu yöneten pencere (oda modülleri) solda listeyi, sağda seçilenin ayrıntısını gösterir. Liste sabit genişlikte, kendi içinde kayar; altında listenin kendi eylemi (yeni öğe) hep görünür. Ayrıntı: başlık, ad–değer çiftleri (`Pairs`; “A · B · C” satırı değil), öğenin eylemleri işledikleri şeyin hemen yanında, alt öğeler tabloyla (`Table`) ve seçilen alt öğenin eylemleri tablonun altında; silen eylem kırmızı çizgili düğmedir. Alt çubukta yalnız pencerenin kendi eylemleri durur (Çizimden seç, Kapat). Bileşenin yüksekliği sabittir: seçim değişince pencere zıplamaz, içerik ortada yüzmez, uzun liste ve ayrıntı kendi içinde kayar. Boş koleksiyonda ayrıntı bölmesi ne yapılacağını adım adım söyler. Pencerenin ayrı bir işi (Katları tekrarla) varsa parçalı seçimle (`Segmented`) ayrı bölümdür, aynı düzleme yığılmaz.
- **Form pencereleri** (ayarlar, içe/dışa aktarma) × ve Esc ile sormadan vazgeçer: Vazgeç anlamındadır. **Kendi kaydı olan düzenleyiciler** (blok, desen ve pafta düzenleyicisi) yalnız kaydedilmemiş bir değişiklik varsa sorar; hiç değiştirilmemiş yeni bir öğe de sormadan kapanır.

### 7.9.1 Onay penceresi

Uygulama bir şeyi yapmadan önce sorduğunda **tek yol budur**: soruyu soran pencerenin üstünde açılan küçük bir pencere. Durum satırında, menüde ya da satır içinde soru sorulmaz: orada gözden kaçar ve pencerenin kendi düğmeleriyle karışır.

- **Yerleşim:** başlık (sorunun konusu: “Kaydedilmemiş değişiklikler”, “Kitaplıktan sil”), bir iki cümle ne olacağını söyleyen metin, gerekirse madde madde sonuçlar (üçüncül renk). Genişlik en az 460 px × yazı ölçeğidir; yanıtlar sığmazsa pencere genişler, düğme hiç sıkışmaz, metin içeride kırılır.
- **Yanıtlar** alt çubukta, pencerelerin genel düzeninde: solda ayrı duran ikincil yanıt, sağda Vazgeç ve (varsa) tek amber birincil yanıt.
- **Kaydedilmemiş değişiklikler:** metin neyin değiştiğini adıyla söyler: “Yeni çizim” içinde kaydedilmemiş değişiklikler var. Pencere kapanırsa bu değişiklikler kaybolur. Solda “Kaydetmeden kapat”, sağda “Vazgeç” ve birincil “Kaydet ve kapat”. Odak birincildedir (Enter kaydeder); “Kaydetmeden …” hiçbir zaman varsayılan değildir. Başka bir çizime geçerken aynı soru “… devam et” der.
- **Silme:** amber düğme yoktur; odak “Vazgeç”tedir, silen düğme kırmızı yazılı, çizgili düğmedir. Geri alınamıyorsa metin bunu söyler.
- **Esc, × ve arka plana tıklama** hiçbir şeyi değiştirmeyen yanıttır (Vazgeç) ve soran pencereye döner; oradaki çalışma olduğu gibi kalır. Soru açıkken ikinci bir tıklama arka plana düşer, yani yine Vazgeç'tir: hiçbir şey sormadan kapanmaz.
- Sorunun metni ekran okuyucuya başlıkla birlikte okunur.

### 7.10 Ayar pencereleri (Proje ayarları, Uygulama ayarları)

İki pencere aynı iskeleti (`SettingsShell`) kullanır ve kapsamlarını açıkça söyler:

| | Proje ayarları | Uygulama ayarları |
|---|---|---|
| Açılış | Dosya → Proje ayarları…, CRS düğmeleri | Araçlar → Uygulama ayarları…, `Ctrl+,` |
| Sol alttaki kapsam notu | kaydet simgesi + "Proje dosyasına kaydedilir" + dosya adı | ayar simgesi + "Bu bilgisayarda saklanır / Tüm projeler için geçerlidir" |
| Bölümler | Genel, Koordinat sistemi, Birimler ve hassasiyet | Görünüm, Çizim yardımcıları, Yeni projeler, Çizim motoru, Yapay zekâ (kullanıcının ajanları; bir ajan kendi Vazgeç ve Kaydet'iyle bu pencerenin üstünde açılan “Yapay zekâ ajanı” penceresinde düzenlenir), Ayar dosyası (dışa/içe aktar, varsayılanlara döndür, kaydın yeri) |

- **Yerleşim:** 940 px genişlik ve sabit yükseklik; bölüm değişince pencere zıplamaz. Solda bölüm menüsü (etkin bölümde 3 px amber çubuk ve amber simge), sağda başlık (19 px), bir satırlık açıklama ve gruplar.
- **Satır (`settingRow`):** solda etiket (14 px, 500) ve açıklama (üçüncül renk, en fazla 52 karakter satır), sağda kontrol.
- **Taslak mantığı:** değişiklikler Kaydet'e kadar uygulanmaz. Kaydet yalnızca fark varsa etkindir. "Bu bölümü varsayılana döndür" yalnızca o bölümün alanlarını sıfırlar.
- **Koordinat sistemi seçici:**
  - Üstte etkin sistem kartı; değişecekse kenarlık amber olur ve etiket "Kaydedince … atanacak" der.
  - Solda aranabilir liste: datuma göre gruplu; her satırda SRID kodu, ad ve kapsam; varsayılan olan etiketli.
  - Sağda parametre kartı: tür, datum, elipsoid, projeksiyon, orta meridyen, ölçek faktörü, sağa öteleme, kapsam ve eksen sırası notu.
  - Tam bir SRID yazılınca odak kaybolmadan seçilir. Tanımsız SRID için açık bir mesaj gösterilir.
  - Proje sistemini değiştirmek **"Koordinatlar dönüştürülmez"** uyarı notunu gösterir.
- **Kontroller:** bölümlü seçici (segmented; seçili dilim kabarık), switch (açıkken amber), adımlayıcı (− değer + birim), tema kartları (etkin temadan bağımsız renkli mini çalışma alanı), vurgu örnekleri (30 px daire: sol üst yarısı koyu, sağ alt yarısı açık temanın tonu; seçili olan işaretli ve halkalı, adı altında), yazı tipi kartları (kendi harfleriyle “Ağ Şı İ 123”, adı ve iki satırlık not).
- **Birimler bölümünde "Önizleme" kartı** vardır: kesikli kenarlıkla koordinat, kenar, alan ve semt örneklerini canlı gösterir.
- **Yeni proje** (Dosya → Yeni proje…, `Ctrl+Alt+N`) bir sihirbazdır (§7.10.1).

### 7.10.1 Yeni proje sihirbazı

ADR 0165 §3; kuralları `fixtures/project/v1/wizard.json`'la tutulur.

- **Yerleşim:** 1040 px genişlik, sabit yükseklik (704 px × yazı ölçeği; adım değişince pencere zıplamaz). Solda adım rayı (236 px, panel başlığı zemini): her adımda 26 px'lik daire içinde numara (geçilmişse amber onay), adın altında o adımda seçilen (üçüncül renk, tek satır, sığmazsa üç nokta); etkin adımda 3 px amber çubuk ve dolu amber daire. Raydaki adıma tıklamak oraya gider. Sağda sayfa: başlık (`--fs-xl`), bir satırlık açıklama, gruplar; sığmazsa yalnız sayfa kayar.
- **Alt çubuk:** solda hayalet “Geri” (ilk adımda yok), sağda “Vazgeç” ve birincil “İleri”; son adımda birincil “Oluştur”. İlerlenemezse neden alt çubukta kırmızı yazılır.
- **Koordinatlar:** önce “Yerel” ya da “Gerçek koordinatlı” kartları; yerelde birim kartları (mm, cm, m; 42 px'lik işaret kutusunda birimin kısaltması, adı ve ne için olduğu), gerçek koordinatlıda il ve koordinat sistemi seçimi. **İl:** arama kutusu (ad ya da plaka; Enter ilk bulunanı seçer) ve listesi (plaka kodu mono, ad). **Sistem:** ilin dilimi listenin başında amber “Önerilen” hapıyla, öbürleri datum başlıklarıyla; satırda SRID mono, ad ve kapsam. Başka il seçmek önerilen dilime döner. **Dilim şeridi:** 25.5°–46.5° boylamlar, yedi TM3 dilimi; seçilen sistemin dilimi amber, ilin adı ve işareti şeridin üstünde; dilime tıklamak onu seçer.
- **Ölçek ve ayrıntılar:** proje adı (açılışta seçili, yazmak yerine geçer; Enter Oluştur'dur), ölçek hapları (1:1–1:1.000; seçili hap dolu amber) ve “1:” başka ölçek alanı, çizim yazı tipi, kesikli çerçeveli **Özet** (koordinatlar, birim, il, ölçek, katmanlar, açılış görünümü); açık çizime ne olacağını söyleyen not gerekirse altta.
- Oluştur'da kaydedilmemiş değişiklik sorusu sihirbazın üstünde açılır; oradaki Vazgeç sihirbaza döner. Yerel projenin birimi sonraki sihirbazın başlangıcıdır (Uygulama ayarları → Yeni projeler: Çizim birimi). Sayfa açılınca klavye il aramasına ya da proje adına geçer.

### 7.11 İşlem araçları (pencere ve araç kutusu)

Kaldırıldı ([ADR 9500](docs/adr/9500-only-mimari.md)). İşlem penceresinin iskeleti hesap pencerelerinde yaşar (§7.19).

### 7.12 Model tasarımcısı

Kaldırıldı ([ADR 9500](docs/adr/9500-only-mimari.md)).

### 7.14 Stil pencereleri (stil yöneticisi, sembol tasarımcısı, katman stili)

Kaldırıldı ([ADR 9500](docs/adr/9500-only-mimari.md)). Düzenleyicinin üst çubuğu iki uçludur: solda işin geçmişi ve komutları, sağda görünüm ve yakınlaştırma; dar pencerede sol uç sarar, sağ uç ilk satırda kalır (ADR 9121).

### 7.15 Dosya alışverişi pencereleri (içe ve dışa aktarma)

- **Aile:** alan etiketi üstte ve ikincil renkte (`--fs-xs`), denetim altında, gerekiyorsa altında üçüncül bir ipucu satırı. Bir satırdaki alanlar üstten hizalanır.
- **Dosya satırı:** en üstte panel başlığı tonunda kutu; açma simgesi, dosya adı (600) ve altında üçüncül bilgi satırı ("3 veri satırı, UTF-8, ilk satır başlık").
- **DXF içe aktar** (900 px):
  - Dosya satırının bilgi satırı dosyanın sürümünü, kodlamasını ve birimini söyler ("Sürüm: DXF 2000 (AC1015), Karakter kodlaması: Windows-1254 (Türkçe), Birim ($INSUNITS): metre").
  - Katman tablosu (önizleme tablosu gibi): başta bütün katmanları seçen ve her satırda katmanı alan onay kutusu, katman rengi örneği ve adı, nesne sayısı (tabular, sağa dayalı) ve "Nereye" sütunu üçüncül renkte: "“Parsel” katmanına eklenir", "yeni katman, gizli" ya da (satır hata tonunda, kutusu devre dışı) "“Parsel” katmanı kilitli; alınmaz. Kilidini Katmanlar panelinden açın.".
  - Özet kutusu: yeşil onayla "n nesne alınacak: 12 çizgi, 3 yay …" ve kaç yeni katmanın dosya adlı grupta kurulacağı; ⓘ ile dönüştürülenler (bloklar patlatıldı, ölçüler çizgi ve yazıya patlatıldı, tarama yayları parçalandı …), amber ⚠ ile alınmayanlar (tür, sayı, neden ve ilk satır numaraları); kapsam satırı.
  - "Bu koordinatlar hangi sistemde?": datuma göre gruplu açılır liste, projenin sistemi seçili; altında üçüncül not "Koordinatlar olduğu gibi alınır; dönüştürülmez, yuvarlanmaz." Başka bir sistem seçilince uyarı çıkar ve birincil düğme kapalı kalır.
  - Alt çubuk: solda hayalet "Başka dosya…", ortada durum, sağda "Vazgeç" ve birincil "İçe aktar".

### 7.16 İfade oluşturucu

Kaldırıldı ([ADR 9500](docs/adr/9500-only-mimari.md)). Formül alanı ve hata satırı §7.13'ün genel kurallarına uyar.

### 7.17 İstatistik ve Grafik

İstatistik ve Grafik sekmeleri kaldırıldı ([ADR 9500](docs/adr/9500-only-mimari.md)). Eklenti panelinin grafiği (`apps/desktop/src/shell/chart/`) aynı dili kullanır:

- **Grafiğin dili** (u = yazı boyu / 12; yazı arayüzün `--fs-xs`'i ve yazı tipi): 12u kenar boşluğu; yatay ızgara `--c-line` saç çizgisi, eksen `--c-line-strong`; değer ekseninin başlığı sol üstte, kategori ekseninin başlığı sağ altta (ikincil). Çubuk en çok 24u geniş, veri ucu 4u yuvarlak; çizgi 2u, 60 ya da daha az noktada 4u işaret ve 2u zemin halkası; saçılım noktası 4u ve halkalı (2 000'den çok noktada 2u, halkasız). Seri renkleri `--chart-1` … `--chart-8` sırayla, döngüsüz; Diğer `--chart-other`; yazılar hiçbir zaman seri renginde değil, mürekkep jetonlarıyla. Seçim: vurgulu öğe `--c-accent`, böyle bir öğe varken öbürleri %35. Üzerine gelinen öğe birinci mürekkeple 1,5 px çerçevelenir; ipucu popover zemininde, imlecin yanında, alanın içinde: her satırda değer önce (birinci mürekkep, ilk satır yarı kalın), ad sonra (ikincil). Pasta halkadır, ortasında toplam ve “Toplam”; lejant sağda (renk örneği, ad, değer, pay). Histogramda Ortalama ve Ortanca dikey çizgiler, adları zemin rengi kutuda. Saçılımda eğilim çizgisi ikincil, yazısı sağ üstte. Saçılımda sürüklenen kutu vurgu tonunda zemin ve vurgu çizgisi.

### 7.18 KentOS Launcher

Kaldırıldı ([ADR 9500](docs/adr/9500-only-mimari.md)).

### 7.19 Hesap pencereleri

Sahibin sözü: “Dialog form tasarımları çok karmaşık oluyor, daha derli toplu hale getir.” Hesap pencereleri
tek iskeleti kullanır (`apps/desktop/src/shell/form_dialog.rs`, ADR 0975 §4).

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
  - En altta tek tablo durur. Hangi liste olduğunu üstündeki parçalı seçim belirler. Listeler alt alta yığılmaz.
- **Sonuç formu izler.** Yalnız okuyan pencere değer değişince kendiliğinden yeniden okur, “Önizle” düğmesi yoktur.
  Sonuç yokken yerinde tek soluk cümle durur.
- **Denetim formda:** standart sınırları formun son bölümüdür; oran sınırı 1:n'nin n'i olarak yazılır.
- **Alt çubuk.** Solda durum yazar, sağda Kapat ve tek birincil eylem durur.
  Yazılacak bir şey yoksa birincil eylem kapalıdır. Durum `Dialog::status` ile verilir: düğmelerin bıraktığı yeri alır
  ve orada alt satıra kırılır, düğmeler kendi genişliğinde kalır (CSS Flexible Box Layout: durum `flex: 1 1 0;
  min-width: 0`, düğmeler `flex: none`).
- **Tablo formda:** birkaç sütunlu girdi tablosu `Form::wide` ile etiket sütunu
  dahil bütün genişliği alır; etiketin sağına sıkıştırılmaz.
- **Ölü denetim gösterilmez:** seçili şeye uymayan satır gizlenir.
- **Grafik ve içerik ayrı sekmede:** sahibin sözü: “Daha derli toplu zarif hale getir formu, grafik ve içerik ayrı
  sekmelerde olsun.” Grafiği ve çok tablosu olan pencere sonucun üstüne parçalı seçim koyar (`FormDialog::over`):
  **Grafik** çizimi ve altındaki tek satırlık açıklamayı, **İçerik** en çok dört göstergeyi ve tek tabloyu gösterir. Notlar iki
  sekmede de görünür. Yazan işler formda değil alt çubuktadır.
- **Uyarı kendi denetiminin yanında:** bir onay kutusunun nedeni onun satırında yazar, pencerenin
  altında değil.
- **Düğmeler alt çubukta:** pencerenin düğmeleri `Dialog::action`/`aside` ile verilir, gövdenin içine konmaz. Kutu
  büyütülünce ya da tam ekran yapılınca gövde (`scroll`) büyür, düğmeler alt kenarda kalır (ADR 0746 eki).
- **Çizim alanı bir görüntüleyicidir** (ADR 0937): pencerenin çizimi `kentos_ui::widget::picture::Picture` içindedir
  (masaüstünde `crate::picture::picture(çizim, ad)`; `FormDialog::picture` kendiliğinden). Tekerlek imlecin altındaki
  noktada yakınlaştırır, sürükleme ve Shift+tekerlek kaydırır, çift tık sığdırır; imleç çizimdeyken sağ üstte
  `− %N + | ⤢ | ⤓` düğme grubu açılır, dışarıdayken yalnız yakınlık hapı kalır; ⤓ görüneni aydınlık temada iki kat
  çözünürlükte PNG olarak kaydeder. Yakınlaştırma yeniden üretmedir: grafik ölçü adımını piksel sıklığından seçer
  (`crate::picture::step`), eksen yazılarını görünen bölgeye sabitler (`crate::picture::Shown`).
- **Penceredeki tablo kitin veri tablosudur** (ADR 0938): elle başlık ve `label` satırı kurulmaz. Sonuç `form_dialog::table`,
  uzun sonuç `sheet` (başlık sabit, sanal satırlar, sığmayan sütun yana kayar), çizimin yanındaki `sheet_fill`;
  düzenlenen satırlar `edit_table`/`grid_table` ızgarasıdır (`EditCell`, açılır `pick`, satırı silen `drop_cell`), satıra
  basmak satırı seçer. Sayılar Türkçe (`grouped`), birim sütun başlığında. Tablo kendi içinde kayar, pencere yerinde kalır: tablo en çok satırları kadar yer ister ve çizimle kalan yeri paylaşır (`Grows::push_fit`); pencereden uzun form kendi içinde kayar (`Held::within_room`; ADR 0938 §3).
- **Büyüyen pencerede çizim büyür** (ADR 0937 §2): çizim gövdenin `Grows` sütununda `push_grow` ile durur; kutu
  büyütülünce ya da tam ekran yapılınca kalan yerin hepsini alır, en az boyunun altına inmez.
- **Alt pencere:** bir pencerenin işine yardım eden pencere onun yerine açılır, kapatma düğmesi “Geri”dir. Birincil eylem
  sonucu üst pencerenin formuna yazar; kaydetmek üst pencerenin işidir. Sığmayan sonuç basmadan önce adıyla söylenir.
- **Açıklama çizimin altındadır:** renklerin ne demek olduğunu çizimin içine yazmak, çizimi sola ve üste sıkıştırıyordu.
- **Girilmemiş zorunlu sayı hata değildir:** formun eksiği sonuç alanında soluk cümleyle söylenir. Kırmızı not yalnız
  komutun reddidir.

### 7.20 3B görünüm

Binanın 3B görünümü ([ADR 8067](docs/adr/mimari-3b-ifc.md) §9,
[ADR 8060](docs/adr/mimari-3b-ifc.md) §9, [ADR 8119](docs/adr/mimari-3b-ifc.md)).
Pencerenin işi modeli göstermektir: sahne iki ince bandın arasındaki bütün yeri alır, bantlar ana pencerenin kendi
diliyle çizilir.

- **Yer:** her zaman işletim sisteminin ayrı penceresinde, planın yanında açılır (başka bir ekrana taşınır, ana pencere
  serbesttir). Çizimin üstüne alınmaz; “Ana pencereye al” yoktur, önceden saklanmış bir “ana pencerede” seçimi izlenmez
  ([ADR 8122](docs/adr/mimari-3b-ifc.md)).
- **Bina:** pencere görüntüleyicinin kendisidir (§7.21): solda ağaç ve arama, sağda özellikler, sahnede kesitin kartı,
  şeridi ve durum çubuğu onunki. Şeridin sağ ucunda “Katlar ▾” (menü açıkken art arda işaretlenen katlar, gizli kat
  varken “Bütün katları göster”; yüzü “Katlar 1/2” der; ağaçtaki katın gözüyle aynı iştir). Model çizimden kurulur:
  dışa aktarımın o an yazacağı IFC bellekte yazılıp okunur. Çizim ya da gösterilen altlıklar
  değişince yeniden kurulur; bakış, açık dallar, arama, kesit, bölme genişlikleri, gizlenen ve seçilen nesneler yerinde
  kalır. İlk kurulurken bölmelerin yerinde “Çizimin modeli kuruluyor” yazar. Altlık modeller menekşe rengindedir; ağaçta
  projeleri adlarıyla “(altlık model)” diye durur.
- **Sahne** kenardan kenara; zemini çizim alanının zeminidir (Görünüm › Çizim zemini), tepeye doğru o zeminin mavisiyle
  biraz koyulaşır; yüksek karşıtlık zemininde düz siyah. Sağ üstte kuzey oku (§8): kamerayla döner, tıklanınca kamera
  kuzeye bakar; ipucu modelin hangi yandan ve kaç derece yukarıdan görüldüğünü yazar. Sol altta lejant (`Legend`, harita
  lejantının kutusu): gösterilen parçalar, sahnedeki renkleriyle yüz biçiminde, kenarı bir ton koyu; saydam parça kendi
  renginde kenarla; başlığı daraltır. Lejant ve kuzey oku imleci üstlerinde tutar: üstlerinde başlayan sürükleme modeli
  döndürmez. Seçilen nokta vurgu renginde halkadır.
- **Durum çubuğu** (`StatusBar`, §7.7): solda seçilen noktanın nesnesi ve koordinatları projenin türünün eksen adlarıyla
  (sayılar eş aralıklı yazıyla), seçim yokken tıklamanın ne yaptığı sönük; sağda “72/72 gövde” (üçgen ve karo sayısı
  ipucunda), şema ve bulgulu nesne varken
  “2 nesnede bulgu” (ipucunda kırmızının ne olduğu), en sağda “Fare” (gezinme ipucu). “A · B · C” satırı yoktur (§13).
- **Tuşlar:** ayrı pencerede Esc kapatır, Tab alanlar arasında döner. Pencere kapanınca ya da çizim kapanınca sahne gider.
- **Çizim kalitesi** ([ADR 8120](docs/adr/mimari-3b-ifc.md)): Uygulama ayarları › Çizim motoru › 3B görünüm ›
  “3B görünüm kalitesi”: Hızlı, Dengeli, Kaliteli (varsayılan). Dengeli ve üstünde kenarlar yumuşatılır (4×), gövdelerin
  kenar çizgileri parçanın renginin koyusuyla çizilir; Kaliteli'de köşelerde ve birleşimlerde ortam gölgesi vardır (camın
  altında saydamlığı oranında kalkar). Işığa gök (yukarı bakan açık) ve dolgu (gölgedeki iki yüz ayrı) katılır. Sahne kendi hedefine çizilip göğün üstüne bindirilir.
- **Ortak parçalar:** sahne, kuzey oku, lejant, gök ve bakışlar menüsü görüntüleyici bileşeninindir
  (`kentos_model_view_ui::{scene, look}`, [ADR 8073](docs/adr/mimari-3b-ifc.md) §2); binanın 3B görünümü
  bileşenin bütünüdür, IFC modeli de (§7.21). Birinde değişen öbüründe de değişir.

### 7.21 IFC modeli

Bir IFC dosyasının görüntüleyicisi ([ADR 8073](docs/adr/mimari-3b-ifc.md), [ADR 8061](docs/adr/mimari-3b-ifc.md)
§5). 3B görünümün dilindedir (§7.20): üstte tek araç şeridi, altta durum çubuğu, aralarında üç bölme.

- **Yer:** her zaman işletim sisteminin ayrı penceresinde açılır (1400 × 860); çizimin üstüne alınmaz
  ([ADR 8122](docs/adr/mimari-3b-ifc.md)). Başlığı dosyanın adı ve “IFC modeli”.
- **Araç şeridi:** kamera (“Görünüş ▾”, “Sığdır”, “Seçime yaklaş”), ince ayraç, görünürlük (“Gizle”, “Yalnız bırak”,
  “Hepsini göster”; seçim yokken ilk ikisi sönük), ayraç, simgeli anahtarlar (“Mahaller”, “Açıklıklar”, “Saydam”; açıkken
  tonlu), ayraç, “Kesit ▾” (yatay, kuzey–güney düşey, doğu–batı düşey, seçilen varken “Seçimin çevresinde kutu”, “Kesiti
  kaldır”). Şerit kesitle uzamaz: düzlemin yeri sahnedeki karttadır. Ardından “Ölç” anahtarı (cetvel simgesi,
  [ADR 8121](docs/adr/mimari-3b-ifc.md)). Sağ uçta ev sahibinin işleri (3B görünümde “Katlar ▾”).
  Okunurken yalnız kamera grubu görünür.
- **Sol bölme** (300 px, 12 px yazıda): “Yapı | Sınıf | Gösterilemeyen” (kitin bölmeli düğmesi; gösterilemeyen yokken
  üçüncüsü sönük), altında arama (“Ad, sınıf ya da GlobalId ara”, × temizler), altında kitin ağacı, sanal satırlarla.
  Satırın sağında öğe sayısı ve göz; sayısı olmayan satırda da sayı sütunu durur ki gözler tek sütunda kalsın. Gizli satır
  sönük, seçili satır vurgu zemininde. Katın içermeden başvurduğu zon (emsal zonu) katın altında durur, katla gizlenir.
  Zonların hacmi kendiliğinden gizlidir; şeritteki “Zonlar” (modelde zon varken) gösterir
  ([ADR 8123](docs/adr/mimari-3b-ifc.md)).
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
- **Ölçme** ([ADR 8121](docs/adr/mimari-3b-ifc.md)): Ölç açıkken tıklama nokta verir, nesne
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
| Girdi | Metin, açılır liste, sayı, tarih, renk, arama, öneri: alan zemini, 1 px çizgi; üzerine gelince güçlü çizgi, odakta vurgu çizgisi: hepsinde aynı. Metin kutularında odak halkası çizilmez; kenarlık yeterlidir. Boyları aynıdır (§5.2). |
| Düğme | İkincil (çizgili), birincil (dolu vurgu, 600), hayalet (çizgisiz): 28 px; satır içindeki küçüğü 22 px. Yalnız ikonlu düğme aynı iki boyda karedir. |
| Tablo | [ADR 0805](docs/adr/arayuz.md): başlık satırla aynı boyda kendi bandında, yarı kalın ana metin rengi, altında güçlü çizgi; başlıklı sütunlar arasında çizgi. Satır en az 28 px, altında ince çizgi, tıklanmasa da aydınlanır. Sayılar sağda ve eş aralıklı, başlıkları üstlerinde. Sıralanabilir başlığın bütün hücresi basılır; ok sıralıyken vurgu renginde, imleçte soluk, yazıyı kaydırmaz. Sütun kenarı sürüklenir, çift tık sığdırır. Sığmayan yazı “…” ile biter. Hücre hücre okunan tablolarda sütun çizgileri satırlardan da geçer (`Table::grid`). |
| Açılır liste satırı | Tek satır, boyu sabit (Material 3'ün tek satırlık liste öğesi). Ad genişliğini önce alır, yalnız kendisi sığmazsa “…” ile biter; sağdaki ayrıntı (sönük, eş aralıklı: “#12”, “require”) kalan yere sığar, sığmazsa “…” ile biter. Bir seçeneğin uzun açıklaması ayrıntıya değil alanın altındaki yardıma yazılır. Ölçüm (13 Kasım 2026, Uygulama ayarları › Yapay zekâ): ayrıntıya cümle yazılınca adlar “Op…”a iniyor, ayrıntı alt satıra taşıp satırlar üst üste biniyordu. |
| Öneri alanı | Elle yazılabilen ama bilinen değerleri de olan alan (model adı, kişi): `Suggest`; odaklanınca öneriler açılır, yazdıkça süzülür. Seçenekleri düğme sırası olarak dizmek yapılmaz: düğmeler satırı taşırıyor, seçili olanın yazısı vurgu zemininde okunmuyordu. |
| Sekme şeridi | Satırla aynı boyda. Sekmeler daralmaz; sığmayınca `‹ ›`, tekerlek ve bütün sekmelerin listesi ([ADR 0806](docs/adr/arayuz.md)). |
| Seçili satır | Tablo, ağaç, liste: yumuşak vurgu zemini. Birkaçı seçiliyken birincil satır ayrıca vurgu kenarında. Sol 2 px çubuk seçim değil “etkin” demektir (etkin katman). Döşemeler (malzeme, nesne) kenarlıdır: aralarında satır çizgisi yoktur. |
| Küçük yazı | `Tokens::soft`: okunur en sessiz ton (AA). `faint` yazıda kullanılmaz, çizgi ve işaretlerindir. |
| Not kutusu | Bilgi (mavi simge) ya da uyarı (amber zemin tonu, ⚠). İlk ifade kalın olabilir: "**Koordinatlar dönüştürülmez.**" |
| Yazılan harf | Hemen görünür, sonraki karede ([ADR 0976](docs/adr/arayuz.md)). Iced 0.14 yalnız bir mesaj ya da bir bileşenin istediği kare için çizer. Yazılanı kendi tutan alan (sayı girişi, düzenlenen hücre, çip girişi) kendi değişikliğinde yerleşimle birlikte kareyi de ister (`reactive::changed`). Uygulamanın kökü `presented` ile sarılır; kareyi istemeyi unutan bileşen de böylece hemen çizilir. Ölçüm: Proje ayarları › Birim ve ölçek, Nesne denetçisi ve Poz metraj ızgarasında tuş bir buçuk saniyeye kadar gecikiyordu; şimdi her tuş kendi karesinde çiziliyor. |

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
| Ölçü etiketi | İmlecin sağ altında, amber çerçeveli küçük kutu: uzunluk, açı, gerekirse alan ya da toplam |
| Pencere seçimi | Soldan sağa: mavi, düz kenarlı. Sağdan sola: yeşil, kesik kenarlı (kesişim). |
| Ölçü | İnce uzatma çizgileri (ölçülen noktadan küçük bir boşlukla başlar), ölçü çizgisi ve iki ucunda 45° eğik kısa çizgi. Değer çizginin üstünde, çizgiye paralel ve her zaman soldan sağa okunur; birim yazılmaz, hassasiyet proje ayarındandır. |
| Tarama | Çizgili (45° varsayılan), çapraz ya da dolu. Çizgi aralığı kâğıt mm cinsinden verilir (3 mm × çizim ölçeği). Dolu tarama katman renginin %45'i saydamlıktadır. |
| Yerinde düzenleme | Çift tıklanan yazının üstünde, aynı açı ve boyutta, amber çerçeveli yarı saydam bir kutu. Enter kaydeder, Esc vazgeçer; görünüm kayarsa değişiklik kaydedilip kapanır. |
| Nokta simgeleri | Kot noktası: artı. Genel nokta: halka ve merkez noktası. Ekran boyutu sabittir. |
| Çizgi tipleri | Sürekli; kesikli 9/5; noktalı kesik 14/4/2/4; noktalı 2/4 (ekran pikseli) |
| Izgara | Uyarlamalı 1-2-5 aralık, ana çizgiler yuvarlak değerlerde |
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
- **Seçim önceliği:** nokta ve kenar önce gelir, sonra içindeki en küçük çokgen. Pafta çerçevesi içine tıklanınca seçilmez.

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
| X (sağa) / Y (yukarı) | Projenin eksenleri; doğu (X) önce yazılır. |
| Semt | Kuzeyden saat yönünde doğrultu açısı (grad) |
| Ada / parsel | "1244 ada 7 parsel" |
| Pafta | Baskı sayfası; çerçevesi, anteti ve adı |
| Kot / eşyükselti / ana eşyükselti | Yükseklik noktası / kontur / her beşinci kontur |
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

- Bütün kontroller klavyeyle ulaşılabilir ve ekran okuyucuya rolleriyle bildirilir.
- Yalnızca simgeden oluşan her düğmenin okunur adı ve ipucu vardır.
- Metin kontrastı her iki temada WCAG AA'yı hedefler. Üçüncül metin yalnızca yardımcı bilgi içindir.
- Durum hiçbir zaman yalnızca renkle anlatılmaz: gösterge lambası ve etiket, uyarı simgesi, onay işareti gibi ikinci bir işaret bulunur.
- Sistemin hareketi azalt ayarı açıksa bütün geçişler kapanır.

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
- Mobil düzen ve çekmece desenleri.
