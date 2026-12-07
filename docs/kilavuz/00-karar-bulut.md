# KentOS CAD kılavuzu — §0 Güncel karar özeti: Bulut

> §0'ın bir alanı ([dizin](00-guncel-karar-ozeti.md)). Bulutun ve sunucunun kararları: roller, paylaşım, portal, imza. Yeni karar bu dosyanın başına yazılır; en yenisi üsttedir.

- **Sunucu nesne satırının geometrisini yalnız kaynak olduğu satırda okur; CAD nesnesinin izdüşümü okunmaz (7 Aralık
  2026; [ADR 9407](../adr/9407-xyz-geometry.md) karar 43, plan/geometri.md GM-55).** 200 000 satırda okuma %24
  kısaldı.

- **Noktanın sembol boyu ve bağlı nesnesi sunucuda kalır (7 Aralık 2026; [ADR 9400](../../docs/adr/9400-maintenance-plan.md) BK-91).**
  Bulut veritabanı projesinde geometrisi kaynak olan nokta kaydedilince `symbolPlace`'ini (ADR 9377) ve `symbolOf`'unu
  (ADR 9378) yitiriyordu. İkisi görünüşün öbür parçaları gibi `look` sütunundadır; şema değişmedi. Sunucu ikisini ve
  taramanın arka planını (ADR 9382) dosyanın kurallarıyla denetler. Önceden kaydedilen noktada yitmiş bilgi geri gelmez.
- **Nesne deposu S3 uyumlu bir kovada (30 Kasım 2026; [ADR 0885](../../docs/adr/0885-object-store-in-an-s3-bucket.md)).**
  `KENTOS_S3_BUCKET` verilince saklanan her nesne (revizyon, denetim noktası, ek ve saha fotoğrafı, iş dosyası, portal
  dosyası, paket, önizleme) kovadadır; yüklemeler klasörde gelir. `Blobs`'un çağrıları aynı, kullanan kod değişmedi.
  Yedek nesneleri kovadan kendi klasörüne indirir; açılışta kova yazılıp okunarak yoklanır. Kütüphane `object_store`
  (yalnız `aws`, onaylı yeni bağımlılık). Veritabanında bayt saklama sahibin kararını bekler.
- **Rollerin sunucuda yapabildikleri matrisle (31 Ekim 2026; [ADR 0765](../../docs/adr/0765-role-matrix-on-the-server.md), dal `formlar-surer`).**
  Beş rol × on işlem (ekle, gösterilen ve gizli alanı yaz, şekil, sil, form taslağı, yayın, katman ağacı, indir, paylaş)
  sunucunun kendi komutlarıyla (`tests/project_roles.rs`), beklentiler bağımsız başvurudan (`role_routes_cases.py`, 50 durum);
  reddedilen her işlem 403 ve meta sürümü ile veri revizyonu değişmez. Kod değişmedi.
