# ADR 0885: Nesne deposu S3 uyumlu bir kovada

Durum: Kabul edildi (30 Kasım 2026)
Plan: TODOS.md SYNC-03; plan/form.md FORM-WORK-07 (saha fotoğrafının deposu)
İlgili: ADR 0031 (dosya projelerinin nesne deposu), 0034 (denetim noktası), 0542 ve 0561 (sunucu işleri ve hazırlanan
dosyalar), 0650 (yedek), 0739 (temizlik ve dolu disk), 0883 (saha fotoğrafı), 9000 §7 ve §15 (portal dosyaları ve
projenin ekleri)

## Bağlam

Sunucunun nesne deposu (`Blobs`, `crates/server/application/src/blobs.rs`) bugüne kadar sunucunun bir klasörüydü
(`KENTOS_BLOB_DIR`). Depoda şunlar durur:
- dosya projesinin revizyonları;
- veritabanı projesinin denetim noktaları;
- sunucu işlerinin çıktıları ve hazırlanan girdileri;
- projenin ekleri, saha fotoğrafları da içlerinde (ADR 0883);
- portal dosyaları;
- eklenti paketleri;
- önizleme resimleri.

ADR 0031 S3 uyumlu depoyu “aynı çağrıların arkasına sonra” diye bırakmıştı. Sahibin kararı (30 Kasım 2026, ADR 0883):
dosya veritabanına ya da dosya veya S3 sunucusuna yüklenebilmeli. Yeni bağımlılık onaylandı (“Onay veriyorum devam”).

Bir klasör tek sunucuya bağlıdır. Birden çok sunucu ya da ayrı bir iş makinesi aynı depoyu ancak paylaşılan bir disk
üstünden görür. Kurumlar dosyayı çoğu zaman bir nesne deposunda tutar: bir bulut sağlayıcısının ya da kendi kurdukları
S3 uyumlu bir sunucunun.

### Kaynaklar

- **S3 API'si** (Amazon S3 Kullanıcı Kılavuzu):
  - Tutarlılık: [strong read-after-write consistency](https://aws.amazon.com/s3/consistency/), Aralık 2020'den beri.
    Yazılan nesne hemen okunur ve listelenir; silinen hemen gider. Klasördeki `rename` ve `fsync` sırasının yerini
    bu tutar.
  - [Parçalı yükleme sınırları](https://docs.aws.amazon.com/AmazonS3/latest/userguide/qfacts.html):
    - parça 5 MiB ile 5 GiB arasıdır, sonuncusu daha küçük olabilir;
    - en çok 10 000 parça;
    - nesne en çok 48,8 TiB.
  - [Kopya](https://docs.aws.amazon.com/AmazonS3/latest/userguide/CopyingObjectsMPUapi.html): tek `CopyObject` en çok
    5 GB'ı kopyalar; daha büyüğü parçalı kopya ister.
  - Olmayan bir kovaya `HEAD` isteği, olmayan nesneye olduğu gibi 404 döndürür. Bunu bu dilimin sınaması gösterdi
    (aşağıda §5). Kovanın varlığı “nesne yok” cevabından anlaşılmaz.
- **İstemci kütüphanesi:** `object_store` 0.14.2 ([docs.rs](https://docs.rs/object_store/latest), Apache Arrow
  projesi, MIT/Apache-2.0).
  - Yalnız `aws` özelliği açılır; öntanımlı `fs` kapalıdır.
  - Kullanılan çağrılar:
    - `put_multipart` ile `WriteMultipart` (parçalı yükleme, aynı anda yoldaki parça sınırlı);
    - akışla `get`;
    - `head`, `delete`, `copy`, `list`;
    - `PrefixStore` (bir önekin altında çalışan depo).
  - Ağaca getirdikleri (`cargo tree -p kentos-api`):
    - `object_store`, `chrono`, `humantime`, `iana-time-zone`, `itertools`, `crc-fast`, `h2`, `fnv`, `spin`,
      `tokio-util`, `async-trait`, `quick-xml`;
    - hepsi MIT ya da Apache-2.0;
    - `reqwest`, `rustls` ve `aws-lc-rs` zaten ağaçtaydı; çalışma alanının sürümleriyle aynıdır.
- **Sınama sunucusu:** MinIO (`minio/minio`, S3 uyumlu). Yalnız sınamada kullanılır, ürüne girmez.

## Karar

### 1. Ne nerede

Depo ya yalnız klasördür, ya da klasörle bir kova. Kova varsa:
- **Klasörde kalanlar:**
  - gelmekte olan yüklemeler (`uploads/…`, parçalı ve sürdürülebilir; satır kilidi altında sona eklenir, ADR 0739 §3);
  - yazılmakta olan eklenti paketleri (`extension-packages/staging/…`);
  - kısa süre için indirilenler (`.cache/`).
- **Kovaya gidenler:** saklanan her nesne:
  - revizyon, denetim noktası;
  - işin çıktısı, hazırlanan girdi;
  - ek ve saha fotoğrafı;
  - portal dosyası, eklenti paketi;
  - önizleme resmi.

Anahtarlar aynıdır (`revisions/{kurum}/{proje}/…`), yalnız yerleri değişir. Hangi anahtarın kovada olduğuna anahtarın
türü karar verir (`is_kept`). Depoyu kullanan kod değişmez; `Blobs`'un çağrıları aynıdır.

### 2. Çağrılar

| Çağrı | Klasör | Kova |
|---|---|---|
| `create` → `finish` | dosya yazılır, diske boşaltılır | klasörde yazılır, `finish` parçalı yükler, klasördeki gider |
| `append` | yüklemeye eklenir | (yükleme hep klasörde) |
| `len`, `measure`, `sha256`, `read` | dosyadan | `head`, akışla `get` |
| `open` | dosya açılır | nesne kendi dosyasına indirilir, açılır, dosya hemen silinir (açık dosya okunur) |
| `promote` | ad değiştirme, klasör boşaltılır | yükleme kovaya yüklenir, klasördeki gider. Kovada kova içi kopya, eskisi silinir. Başarısız kayıtta kovadan indirilir. Zaten yerindeyse yapılmış sayılır, hiçbir yerde değilse `NotFound` |
| `share` | sabit bağ ya da kopya | kova içi kopya. 5 GB'ı geçen nesne indirilir ve yeniden yüklenir. Klasördeki kaynak yüklenir. Hedef varsa dokunulmaz |
| `remove`, `remove_revisions_after`, `remove_project` | klasörden | kovadan ve indirilmişlerden |
| `projects`, `checkpoint_objects`, `job_objects`, `job_input_objects` | klasörün değişme zamanı | kovanın listesi, nesnenin son değişme zamanı (projenin en yenisi) |
| `fetch_local` (yeni) | dosyanın kendisi | `.cache/`'e bir kez indirilir; nesne değişmez, `remove` onu da siler |
| `fetch_to` (yeni) | kopyalanır | indirilir (yedeğin kopyası) |

- **Hata türü:** kovanın her hatası `io::Error`'dır. Olmayan nesne, olmayan dosya gibi `NotFound`'dur. Çağıranların
  hata yolları (`gone`, `missing`) iki yerde aynı çalışır.
- **Parça boyu:** en az 8 MiB; nesne 9 000 parçayı geçmesin diye büyük dosyada büyür. Aynı anda en çok dört parça
  yoldadır, büyük dosya belleğe bütün alınmaz.

### 3. Yapılandırma

| Değişken | Anlamı |
|---|---|
| `KENTOS_S3_BUCKET` | kova; yoksa depo yalnız klasördür |
| `KENTOS_S3_ENDPOINT` | servisin adresi (`https://s3.example.com`); yoksa sağlayıcınınki, bölgesiyle |
| `KENTOS_S3_REGION` | öntanımlı `us-east-1` |
| `KENTOS_S3_PREFIX` | kovada bu sunucunun bölümü (`kentos/uretim`); kovayı paylaşan sunucular ayrı kalır |
| `KENTOS_S3_ACCESS_KEY_ID`, `KENTOS_S3_SECRET_ACCESS_KEY` | anahtar çifti, ikisi birlikte; yoksa sürecin `AWS_*` değişkenleri ya da makinenin rolü |
| `KENTOS_S3_ALLOW_HTTP` | şifresiz `http://`; yalnız aynı bilgisayardaki servis için |

- **Reddedilenler:** sunucu bunlarla açılmaz ve ne yapılacağını söyler:
  - kovasız `KENTOS_S3_*`;
  - yarım anahtar çifti;
  - izinsiz `http://`;
  - anahtar parçası olmayan önek.
- **Gizli anahtar:** `S3Config`'in `Debug` çıktısında görünmez.
- **Açılışta yoklama:** sunucu ve iş makinesi açılırken depoyu yoklar (`Blobs::reachable`). Kovaya küçük bir nesne
  yazılır, okunur ve silinir. Yanlış adres, olmayan kova, yanlış anahtar ve yazma yetkisi olmayan anahtar ilk kayıtta
  değil, açılışta söylenir.

### 4. Yedek ve denetim (ADR 0650)

- **`kentosd backup`:** satırların adladığı her nesneyi kovadan doğrudan yedeğin klasörüne indirir, boyunu ve
  SHA-256'sını satırla karşılaştırır. Önceki yedekte aynı anahtar, boy ve özetle olan nesne oradan bağlanır.
  - Yedek kovadan bağımsızdır: kova sonra ne yaparsa yapsın, geri yükleme yedeğin klasöründen olur.
  - Nesneler önce önbelleğe, sonra yedeğe yazılmaz; disk iki kez dolmaz.
- **`kentosd backup check`:** kovadaki her adlanan nesneyi akışla okur (boyu ve SHA-256'sı) ve diske hiçbir şey yazmaz.
  Kovanın adlanmamış anahtarlarını adlanan türler içinde söyler.

### 5. Sınırlar

- **Klasör hep vardır:** kovalı sunucuda da `KENTOS_BLOB_DIR` gerekir; yüklemeler orada gelir. Dolu disk kuralı (ADR
  0739 §3) yüklemelerde aynıdır. Kovanın dolması S3 hatasıdır, `is_full` onu tanımaz.
- **İndirme gecikmesi:** `open` nesnenin hepsini indirip açar. İndirme ve önizleme büyük revizyonda ilk baytı bu kadar
  geç gönderir. Kovadan aralıklı okuma (`Range`) sonraki iştir.
- **Ortak işlem yok:** depo ile veritabanı arasında ortak işlem varsayılmaz (ADR 0031). Yükleme satırı bekleyen, son
  anahtardaki nesne tamamlanmış durumdur. Yetim nesneyi saatlik temizlik kovanın listesinden bulur.
- **Veritabanında bayt saklama** sahibin andığı ikinci seçenektir; bu dilimde yapılmadı (Kalan).

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS | var | bulut projesinin ekleri, saha fotoğrafları, denetim noktaları, işlerin dosyaları kovada |
| Mimari, Harita, Yol | var | dosya projesinin revizyonları ve ekleri kovada |
| Masaüstü, portal | değişmez | sunucunun deposudur; istemci aynı uç noktaları kullanır |
| Python, MCP, ajan, eklenti | yok | depo bir sunucu ayarıdır, komut değildir; kanallar nesneye sunucunun aynı uç noktalarıyla ulaşır |

## Sonuçlar

- Sunucu `KENTOS_S3_BUCKET` ile saklanan nesnelerini S3 uyumlu bir kovada tutar. Klasör yalnız gelen yüklemeler ve
  kısa süre indirilenler içindir. Klasörle çalışan sunucunun davranışı değişmedi.
- Bulunan kusur ve düzeltmesi: olmayan kovaya `HEAD` isteği “nesne yok” diye okunduğu için ilk yoklama yanlış kovayla
  açılmaya izin veriyordu. Sınama bunu kırmızı gösterdi; yoklama yazma, okuma ve silmeye çevrildi.
- `jobs.rs`: hazırlanan dosyanın varlığı (`gone`) indirmeden önce sorulur. Kovada eksik dosya “depolama hatası” değil,
  “dosya yok” der.

## Doğrulama

Geçici sunucular bu Mac'te: PostGIS (`kentos-test-bakim`, 55440) ve MinIO (`kentos-test-s3`, 55441).
- `cargo test -p kentos-application --test all bucket_store` (`KENTOS_TEST_S3=required` ve `KENTOS_TEST_S3_*`): beş
  sınama.
  - Saklanan nesne kovada, klasörde iz yok. Okuma, akışla özet, açma ve indirme çalışır. Silinen her yerden gider;
    olmayan `NotFound`'dur.
  - Yükleme kovaya taşınır ve geri gelir; ikinci anahtar kova içi kopyadır.
  - 5 GB'ı geçen nesne (eşik sınamada 16 bayta indirilir) klasör üstünden kopyalanır, iz bırakmaz.
  - Temizliğin listeleri ve silmeleri kovada çalışır.
  - Yanlış adres, olmayan kova, yanlış gizli anahtar ve geçersiz önek açılışta reddedilir.
- Bütün sunucu takımı iki kez, gerçek PostGIS'te:
  - kovayla (her sınamanın deposu kovanın kendi önekinde, `common::blobs`): 188 geçti, 66,7 sn;
  - klasörle: 188 geçti, 65,7 sn.
  - Kovalı koşuya yedeğin geri yükleme tatbikatı da girer (`backup::a_backup_is_restored_into_a_new_server`): yedek
    kovadan alınır, klasöre geri yüklenir, denetim sağlam der.
- `cargo test -p kentos-api config`: `KENTOS_S3_*`'ın okunması ve reddi; gizli anahtar `Debug`'da yok.
- `cargo test -p kentos-api`: 149 sınama.

## Kalan

- **Veritabanında bayt saklama** (sahibin andığı ikinci seçenek). Önerim, istenmedikçe yapılmaması: nesnenin baytları
  veritabanının işlem günlüğünü ve yedeğini büyütür. Kova ve klasör ikisi de satırla aynı anahtarı kullanır.
- Kovadan aralıklı okuma (`Range`): indirme ve önizlemenin ilk baytı.
- `scripts/ops/disk_full_drill.sh`'nin kova karşılığı (kovanın kotası dolunca).
