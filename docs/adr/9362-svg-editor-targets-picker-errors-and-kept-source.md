# ADR 9362: SVG düzenleyicisi: kaydetme hedefi görünür, görsel kitaplık seçicisi, Türkçe XML hatası, saklanan kaynak taslağı, Aç ile Ekle ayrı

- **Durum:** kabul edildi (2026-11-30). Kaynak: CBS kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`,
  G30-08 P3, G30-09 P3, G30-10 P3, G30-13 P2, G30-14 P3). Aynı düzenleyicinin maddeleri tek dilimde.
- **İlgili:** [ADR 0095](0095-desktop-svg-editor.md) (SVG düzenleyicisi), DESIGN.md §7.9.1.

## Bağlam

- **G30-08:** alt çubuktaki Farklı kaydet kişisel ya da proje kitaplığına yeni varlık yapıyordu; yerel dosyaya yazma
  yalnız Dosya › Dışa aktar'daydı. Bağlı varlığın nereye kaydedileceği görünmüyordu.
- **G30-09:** sembol tasarımcısında Katman ekle › SVG çizimi › Çizim seçin, küçük resimsiz düz bir listeydi; düzenleyicinin
  görsel kitaplık seçicisi orada yoktu, yer (proje, kişisel, sistem) süzülemiyordu.
- **G30-10:** `<svg><rect></svg>` Uygula'da İngilizce ayrıştırıcı hatası veriyordu.
- **G30-13:** kaynak paneli × ile kapanınca uygulanmamış metin sessizce kayboluyordu.
- **G30-14:** Dosya › SVG dosyası aç, çizimde şekil varken onayda Bu çizime ekle'yi seçili getiriyordu.

## Araştırma

- **Inkscape, dosya işlemleri:** Kaydet açık belgenin dosyasına, Farklı kaydet yeni dosyaya, Kopya kaydet açık belgeyi
  değiştirmeden ayrı dosyaya yazar; Dışa aktar (PNG/SVG) belgeyi değiştirmez; İçe aktar açık belgeye ekler, Aç yeni
  pencere açar ([Files: Save](https://wiki.inkscape.org/wiki/Files%3A_Save)).
- **Inkscape, XML düzenleyicisi:** düğümün metni düzenlenir; geçersiz değer uygulanmaz, belge değişmez.
- **KentOS kararı:** kitaplığa yazma ile dosyaya yazma ilk tıklamadan ayrılır, hedef hep görünür. Aç yeni çizimdir,
  eklemek ayrı eylemdir. Hata kullanıcının dilinde ve yerine götürülerek söylenir; uygulanmamış metin açıkça atılmadıkça
  kaybolmaz.

## Karar

### 1. Kaydetme hedefi (G30-08)

- **Alt çubuk:** Ad, Kategori ve yanında hedef rozeti: “Hedef: Kitaplığım › Çizimlerim (yeni)”, bağlı varlıkta
  “Hedef: Bu proje › …” ya da “Kitaplığım …”, sistem çiziminde “… (sistem çiziminin kopyası)”.
- **Düğmeler:** Vazgeç · **SVG dosyasına aktar…** (bağımsız SVG ya da PNG; kitaplık değişmez) · **Kitaplığa kopya…**
  (yeni ad ve kategoriyle ayrı kayıt) · **Kitaplığa kaydet**. Dosya menüsünde “SVG dosyasına aktar…”, “Kitaplığa kopya
  kaydet…”; pencerenin başlığı “Kitaplığa kopya kaydet”.
- 1500 pikselden dar pencerede düğmeler kendi satırındadır; söylenen söz ve hedef kesilmez.

### 2. Görsel seçici (G30-09)

- Ortak `style::asset_picker`: kitaplığın çizimleri ve resimleri küçük resimli kartlar, ad ya da kategoriyle arama,
  yer çipleri **Hepsi · Bu proje · Kitaplığım · Sistem**, sıra önce proje, sonra Kitaplığım, sonra sistem.
- Düzenleyicinin Kitaplıktan aç'ı ve tasarımcının Çizim satırındaki yeni **Kitaplıktan seç…** aynı kartları kullanır;
  karta basınca katman o çizimi alır, kartlar kapanır. Liste (adla arama) yerinde kalır.

### 3. Türkçe XML hatası (G30-10)

- `XmlError` ayrıştırıcının hatasını arayüzün diliyle söyler (“Dikdörtgenin kapanış etiketi eksik: </svg> gelmeden
  önce </rect> yazın ya da öğeyi /> ile kapatın.”); ham söz ipucunda “Ayrıştırıcının sözü”dür.
- Not başlığın altında kendi satırındadır; **Hataya git** imleci hatanın yerine götürür.
- Metin düzenlendikçe yeniden okunur: hata metni izler, metin okununca uyarı kalkar. Çizim hata boyunca değişmez.

### 4. Kaynak taslağı (G30-13)

- Uygulanmamış metinle × ya da Ctrl+Shift+X: metin (geçersiz olsa da) saklanır, “Kaynakta uygulanmamış metin var:
  saklandı, kaynak yeniden açılınca geri gelir.” denir; yeniden açılınca aynen gelir. Atmak yalnız Geri al ile.
- Düzenleyici kapanırken görünen ya da saklanan uygulanmamış metin varsa kapanış sorusu çıkar.

### 5. Aç ve Ekle (G30-14)

- **SVG dosyası aç…** onayı Yeni çizim olarak aç ile gelir; **Çizime SVG ekle…** (yeni menü öğesi) Bu çizime ekle ile;
  pencereye bırakılan dosya ve pano eklemedir.

### 6. Modüller ve kanallar

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Bu kararın hepsi | var: SVG düzenleyicisi ve sembol tasarımcısı her modülde | var | var | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | SVG düzenleyicisi ve tasarımcı pencerelerdir; kitaplığa yazma kitaplığın kendi yoludur (`library.add/update`), çizimi değiştiren komut yoktur. |

## Doğrulama

- `svgedit::tests::a_refused_source_is_said_in_turkish_and_the_warning_goes_once_mended`,
  `a_source_closed_unapplied_is_kept_and_given_back`, `open_is_a_new_drawing_and_the_save_target_is_said`;
  `designer::tests::a_drawing_is_chosen_from_the_cards_by_place`.
- Resimler: `svgedit::screens` `kaynak-hata`, `dosya-ac-ekle`; `designer::screens` `kitapliktan-sec`
  (`.run/shots/svge-*`, `sdes-*`).

## Açık

- Gerçek pencerede fare ve klavyeyle denenmedi.
