# Katman, görünüş şablonu ve çizim standardı

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Katman

- Kapatma, yalıtma, kilitleme ve etkin yapma nesneye tıklanarak yapılır; yalıtım kaldırılınca yalnız onun gizlediği
  katmanlar açılır. (0177, 0311)
- Dondurma gözden ayrıdır; katman durumları dondurmayı ve yazdırmayı da saklar, dosyadan alınabilir. (0311)
- Katmanı eşle, Katmana kopyala ve katman çevirme ayrı işlerdir. (0177, 0311)

## Görünüş

- Görünüş kurallı tariftir: adlı görünüm katı, tadilat durumunu, katman durumunu, gizlenen türleri ve ölçeği taşır. (0774)
- Kategori başına kalem ve siyah beyaz baskı tariftedir; bir şablon birden çok görünüme verilir. (0783)
- Duvar ayrıntısı ve görünümün alanına kırpma tarifin kendisindedir; kırpılan yazı PDF'e girmez. (0781, 0789)
- Kırpma çerçevesi modelde tutamaçla düzenlenir. (0789)

## Standart

- Çizim standardı katmanları, yazı ve ölçü stillerini, çizgi tiplerini ve adları denetler; tarif ettiği değeri düzeltme
  olarak verir. (0312)
- “Bu değer nereden geliyor?” satırı değerin kaynağını, baskıdaki mürekkebi ve blok parçalarını söyler. (0312, 1015, 1018)
- Birden çok standart bağlanabilir; aynı ad ilk standardındır. Kaynaklar kullanıcının eşlemesiyle kurulur, değişen sayılır.
  (1002)
- Standart blok kitaplığı, pafta şablonu, tablo ve araç paleti taşıyabilir; şablondan kurulan pafta sonradan değişmez.
  (1100, 1014, 1126)
- Kurulum penceresi verilen blok kitaplığını okur. (1017, 1019)
- Kişisel araç paleti ayar klasöründeki `arac-paleti.json`'dur; favoriler ve kişinin araçları oradadır. (1016)
- Bulgu gerekçesiyle kabul edilebilir ve kabul geri alınabilir ya da düşer. Projeyi açmak hiçbir şeyi uygulamaz. (1129)
- Stil tablosu, izleyen nesnelerle aynı geri alma adımındadır. (0699)
- Gezgin paneli katları, görünümleri, paftaları, çizelgeleri ve bir nesnenin göründüğü yerleri gösterir. (0778)
