# Performans ve bellek

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Çizimin hızı [render](render.md) dosyasındadır.

- Hedef ölçülebilir olmalıdır; ölçüm donanım, sürücü ve commit bilgisi olmadan karşılaştırılmaz. (0005)
- Kayıt nesneleri olduğu yerden okur ve nesne nesne doğrular; büyük çizimde bellek sınırlı kalır. (0654)
- Tasarım değişikliği yalnız ulaştığı duvar parçasını okur; aynı çizelge bir kez çıkarılır. (0782)
- Mimari önizleme komşu duvarları dizinden arar; dizin geçicidir, dosyaya yazılmaz. (0660)
- Deneme adımı ve önizleme çizelge yazmaz. (8051 §3)
- Ayarlar ve stil kitaplığı belge kopyalarında paylaşılır. (8054 §1)
- Katman sayıları GPU'ya yüklenince CPU'da bırakılır; açılışın bıraktığı bellek geri verilir. (9235)
- Nesne kendi boyu kadar yer tutar: seyrek ya da iri alan kutudadır. (9236, 9237)
- Windows'ta ana iş parçacığı 8 MB yığınla bağlanır. (9252)
- Geliştirme derlemesi yalnız satır tablosu taşır; bütünleşik sınamalar crate başına tek ikilidir. (0170)
- Rust sürümü ve bağımlılıklar birlikte yükseltilir. Çizici, arayüz kütüphanesinin wgpu ve SVG sürümünde kalır. (1136,
  8055)
