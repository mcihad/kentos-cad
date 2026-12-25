# Tablo, veri çıkarımı ve metraj

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Tablo

- Tablo dosyası CSV, TXT, XLSX ve ODS'den okunur; XLSX, ODS ve CSV olarak yazılır. (0223 §1–§2)
- Tablo kendi kaynağını taşır; sütun genişliği sağ kenarındaki tutamaçla değişir. (0184)
- Hücre biçimi, formülü ve bağlı değeri tabloda tutulur; dosyadan gelen tablo kaynağını yenileyebilir, dosya değişmediyse
  hiçbir şey yazılmaz. (0327)
- Adlı tablo stili projenindir; çizim, düzenleme ve DXF aynı stilden okur. (1126, 1127)
- Hücre birden çok satır taşır; sığmayan ve parçalara bölünen tablo ayrı parçalarla çizilir. (1030, 1131)
- Yazı stili SHX ise hücreler fontun çizgileriyle yazılır; çizilemeyen hücre adıyla söylenir. (1026)

## Çıkarım ve metraj

- Veri çıkarımı bir tariftir: nesneler, sütunlar ve birimler seçilir, tekil sayım istenirse yapılır. (1030)
- Büyük çizimde önizleme ilerler ve durdurulabilir. Dinamik bloğun gizlediği parça sayılmaz ve uyarıda söylenir. (1131)
- Metraj'ın CSV'si tek tablodur: seçili tabloyu yazar. (0681)
