# KentOS CAD kılavuzu — §0 Güncel karar özeti: Bulut

> §0'ın bir alanı ([dizin](00-guncel-karar-ozeti.md)). Bulutun ve sunucunun kararları: roller, paylaşım, portal, imza. Yeni karar bu dosyanın başına yazılır; en yenisi üsttedir.

- **Nesne deposu S3 uyumlu bir kovada (30 Kasım 2026; [ADR 0885](../../docs/adr/0885-object-store-in-an-s3-bucket.md)).**
  `KENTOS_S3_BUCKET` verilince saklanan her nesne (revizyon, denetim noktası, ek ve saha fotoğrafı, iş dosyası, portal
  dosyası, paket, önizleme) kovadadır; yüklemeler klasörde gelir. `Blobs`'un çağrıları aynı, kullanan kod değişmedi.
  Yedek nesneleri kovadan kendi klasörüne indirir; açılışta kova yazılıp okunarak yoklanır. Kütüphane `object_store`
  (yalnız `aws`, onaylı yeni bağımlılık). Veritabanında bayt saklama sahibin kararını bekler.
- **Rollerin sunucuda yapabildikleri matrisle (31 Ekim 2026; [ADR 0765](../../docs/adr/0765-role-matrix-on-the-server.md), dal `formlar-surer`).**
  Beş rol × on işlem (ekle, gösterilen ve gizli alanı yaz, şekil, sil, form taslağı, yayın, katman ağacı, indir, paylaş)
  sunucunun kendi komutlarıyla (`tests/project_roles.rs`), beklentiler bağımsız başvurudan (`role_routes_cases.py`, 50 durum);
  reddedilen her işlem 403 ve meta sürümü ile veri revizyonu değişmez. Kod değişmedi.
