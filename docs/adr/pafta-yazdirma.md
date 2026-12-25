# Pafta, baskı ve yayın

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Ruhsat paftaları
[mimari-mahal-ruhsat.md](mimari-mahal-ruhsat.md)'dedir.

## Kitap ve sayfa

- Pafta kitabı projenin dosyasındadır; paftada yapılan her değişiklik o anda çizime yazılır. Okunamayan kitap bir kez
  söylenir ve çizim yine açılır. (0251)
- Kâğıt konumu “Sol / Üst / Genişlik / Yükseklik” diye adlanır, “X / Y” değil; modelin eksenleriyle karışmaz. (0164)
- Tasarımcı ve otomasyon aynı kitabı ve aynı işlemleri kullanır; `cad.sheets.set` okur, `cad.sheets.edit` yazar. (0592)
- Yeni pafta şablondan aynı işlevle kurulur (`from_template`); eksik bilgi yalnız şablonun yerleştireceği haritası varsa
  sorulur. (0592, 9147)
- Yeni paftada kapsam önce seçilir (görünüm, katman, çizimin tamamı ya da sabit ölçek), küçük resimle gösterilir. (9147,
  9187)
- Kâğıt geometrisi `f64` mikrometredir; daire, yay, elips, Bézier ve NURBS çizimde kendi türüyle kalır. (0593)
- Kâğıt çizgisinin seçme çerçevesi büyütülebilir, basılan nokta özgün kalır; PDF ve CAD aynı noktaları kullanır. (0589 §1)
- Pafta tasarımcısının her düğmesi katalog komutudur; kapalıyken ne yapılacağı söylenir. (9305, 0247)

## Görünüm penceresi

- Modelden kâğıda tek fiziksel hesap vardır: payda `model/kâğıt`'tır, büyük koordinatta küçük ayrıntı korunur. (0595)
- Standart ölçekler tek tablodadır; özel oran yazıldığı gibi tutulur, tamsayıya yuvarlanmaz. (0596)
- Pencerenin sınırı çokgen olabilir; model, yazı ve resim gerçekten bu sınırla kırpılır. (0597)
- Oran ve kilit pencerenin kendisindedir; DXF ve DWG'ye kesirli payda ve kilit bayrağıyla gider. (0594)
- Pencerenin kaynağı üç anlamdan biridir: bağımsız kamera, alınmış görüntü ya da canlı adlı görünüm. Canlı görünüm
  bulunamazsa eski kamera sessizce çizilmez, hata olur. (0599)
- Paftanın içinden model düzenlenebilir: aynı model oturumu ve aynı nesne kimlikleri kullanılır, yeni model üretilmez.
  (0598, 0606)
- Pencere katman başına kendi ezmesini taşır; ezme modeli değiştirmez. (0314, 0605)
- Dış başvurunun katmanına da pencere başına ezme verilir; başvuru yeniden yüklenince katmanlar yollarından eşlenir. (1110)
- Açıklama ölçeği yoksa penceredeki açıklamalar pencerenin paydasını izler; ekrandaki yazı görünürlüğü sınırı baskının
  kuralı değildir. (0605)

## Baskı

- Sayfa düzeni adlı bir ayardır (kâğıt, yön, kenar boşluğu, ölçek); uygulanan ayar paftaya kopyalanır, kaynağı silinince
  pafta değişmez. (0608)
- Baskı profilleri renge ya da ada bağlıdır ve belgenindir; profil kaynağın görünüşünü yeniden yazmaz. (0609, 0610)
- CTB ve STB dosyaları okunur; alan eşlemesi açık, kaybı satır satır söylenir. (1130)
- Rengin gri çevirisi sabit katsayılarladır. (0610)
- PDF yazısı gömülü alt küme yazı tipiyle, metni doğru çıkarılacak şekilde yazılır; stilin vektör karşılığı yoksa resim
  yolu kullanılır. (0612)
- Vektörle yazılamayan stil, sayfanın seçilen çözünürlüğüyle resim olur. (0591)
- Baskı önizlemesi yazdırma ve kaydetmeyle aynı native hattan çıkar; PDF üretimi yazıcıdan bağımsızdır. (0613, 0620)
- Kalibrasyon şablonunun 100 mm'lik cetveli vardır; PDF'teki ölçüm sınırı ±0,002 mm'dir. (0614)

## Ön denetim ve yayın

- `file.preflight.sheets` dosya yazmadan paftayı gerçek baskı hattında denetler: yazı tipi, eksik varlık, taşma, sığmayan
  yazı. (0618)
- `file.publish.sheets` adları, boyları ve özetleri önce planlar, sonra dosyaları atomik yazar. (0615)
- Yayın kaynağın değişmeyen bir kopyasından yapılır; bağlı resim ve kaynak değişmişse söylenir, PDF kaynağının özetini
  taşır. (0619)
- İstenirse kaynak çizim, resimler, yazı tipleri ve lisansları da teslim edilir; bulunamayan kaynak bu teslimi
  durdurur. (0617)
- Pafta seti numara, başlık, revizyon, durum ve alt küme taşır; antet bu alanlardan doldurulur, pafta dizini canlı tablodur.
  (0616)
- Teslim her sayfanın kaynak nesnelerini özetleriyle yazar; durum sorgusu eskiyen sayfanın nedenini bu dökümden söyler.
  (1320)
- Bir görünüm kümesinden detay paftaları kurulur; durum sorgusu hangi sayfanın eskidiğini söyler. (1090, 1112)
- Pafta takımı projenin tek kitabıdır; ana sayfanın haritası her kâğıtta kendi çerçevesini alır. (0607)
- PDF altlığındaki dolu yollar dolgusuyla çizilir. (0611)
- Ön denetim, görünümün alanını kesen haritayı `map_view_cut` ile uyarır. (0794)
