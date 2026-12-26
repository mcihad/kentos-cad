# KentOS CAD — Geliştirme kılavuzu

Güncelleme: 25 Aralık 2026. Bu dosya her oturumda okunan çekirdektir: çalışma biçimi, değişmez kurallar ve kılavuzun
geri kalanının haritası. Ayrıntılı bölümler [docs/kilavuz/](docs/kilavuz/) altındadır. Gelecek işler ve kabul kapıları
[TODOS.md](TODOS.md), görsel kurallar [DESIGN.md](DESIGN.md), kararlar [docs/adr/README.md](docs/adr/README.md)
içindedir.

Ürün yalnız **KentOS Mimari**'dir: mimarlık için masaüstü CAD programı ve CAD çekirdeği, Python ve eklentiler, DWG,
DXF, PDF ve NCZ ([ADR 9500](docs/adr/9500-only-mimari.md)). Kaldırılan kısımlar geri eklenmez; onlara ait adım,
not ve atıf yazılmaz.

Mevcut özellik ile hedefi ayırın. Kodun bulunması testlerin bu oturumda çalıştırıldığı ya da üretim kabulünün
tamamlandığı anlamına gelmez. Çelişkide kodu doğrulayın; ürün yönünde son kullanıcı kararlarını ve güncel TODOS.md
sınırlarını izleyin.

## Kılavuzun haritası

Bölüm numaraları korunur: koddaki “CLAUDE.md §N” atıfları aşağıdaki dosyayı ya da bu dosyadaki bölümü gösterir.

| § | Dosya | Ne zaman okunur |
|---|---|---|
| 0 | [Kararlar](docs/kilavuz/00-guncel-karar-ozeti.md) | Bir özelliğe dokunmadan önce: [dizinden](docs/adr/README.md) o alanın karar dosyası |
| 1 | [Ürün ve mevcut durum](docs/kilavuz/01-urun-ve-durum.md) | Neyin var olduğu, hangi dizinde olduğu |
| 2 | [Çalıştırma](docs/kilavuz/02-calistirma.md) | Bir komutun, testin, ortak durum betiğinin, resim testinin tam satırı |
| 4 | [Program davranışı](docs/kilavuz/04-web-mimarisi.md) | Durum kapsamı, komut, klavye, araç, belge ve kayıt |
| 9 | [Yeni iş ekleme tarifleri](docs/kilavuz/09-yeni-is-tarifleri.md) | Komut, araç (§9.2), ayar, test, render, dosya biçimi, pencere, ayrı işletim sistemi penceresi (§9.8) eklerken |
| 12 | [Dosya haritası](docs/kilavuz/12-dosya-haritasi.md) | Hangi iş hangi dizinde |
| 21 | [Bağlantı, açılış ve autosave](docs/kilavuz/21-baglanti-acilis-autosave.md) | Asenkron açılış, otomatik kayıt |

Kaldırılan bölümler (konusu gitti, ADR 9500): 10 yol haritası, 13 backend, 16 yetki ve paylaşım, 17 harita yayını,
22 gelecekte 3D şehir, 24 kapsam izleme.

Öbür başvurular: bir maddeyi baştan sona yapma sırası [docs/MADDE-TARIFI.md](docs/MADDE-TARIFI.md); GUI resimlerinin
kuralı [docs/baseline/README.md](docs/baseline/README.md); sayısal temel
[docs/specs/numeric-policy.md](docs/specs/numeric-policy.md); DWG ve DXF içindeki KentOS belgesinin belirtimi
[docs/specs/kcad-v2.md](docs/specs/kcad-v2.md); bağımlılıklar [docs/deps/README.md](docs/deps/README.md).

**Bu dosyaya ne yazılır:** yalnız her oturumda gereken kural ve haritanın satırı. Bir özelliğin kararı ve ölçümü
`docs/adr/` altında o alanın dosyasına kısa bir madde olarak yazılır; buraya en çok bir satırlık bağlantı.

## Çalışırken

- **Kataloglar:** komut kataloğu `catalog/v1/commands.json`'dadır; ayar şeması `catalog/v1/settings-schema.json`'da.
- **Otomasyon denetimi (kesin kural, 24 Kasım 2026):** yeni yapılan ya da güncellenen her işte iki şey açıkça
  saptanır. Eksik bulunan aynı işte tamamlanır, sonraya bırakılmaz:
  1. **Kanallar:** MCP, Python, eklenti ve yapay zekâ ajanı aynı işi yapabiliyor mu? Her biri için var ya da yok.
  2. **Tam uyum:** her kanal işi arayüzle aynı komutla yapar; doğrulama, yetki, önizleme ve sonuç aynıdır. Kanal kendi
     hesabını yazmaz.

  Karar tablosu (kanal × var/yok) işin alanının karar dosyasına yazılır. “Yok” yalnız gerekçeyle yazılır; örneğin geri
  al, yinele ve dosya işleri eklentiye kapalıdır. Var olan bir işe dokunulunca aynı denetim onun için de yapılır.
  Kanalların nerede bağlandığı ve hangi sınamanın koşacağı §9.2'dedir; biri kırmızıyken iş bitmiş sayılmaz.
- **Bekçiler ve biçim (28 Kasım 2026, ADR 9400):** kod `cargo fmt --all` ile biçimlenir; commit'ten önce `make guard`
  yeşildir (bağımlılık yönü, kaynak boyu, modül bağları, CAD manifesti, kaldırılanlar, platform matematiği, biçim;
  derleme istemez). Boy sınırı biçimlenmiş kodu ölçer: satır sıkıştırmak ya da başka bir dolanma yok, dosya bölünür.
  Bir crate'in bütünleşik sınamaları tek ikilidir (`tests/all/main.rs`).
- **Ağır iş tek tek:** derleme, test ve ölçüm `scripts/dev/svc.sh heavy <komut>` ile ortak kilidin altında koşar
  (`scripts/dev/svc.sh heavy cargo test -p kentos-desktop --lib …`); ikincisi bekler, masaüstü aç kalmaz.
- **Masaüstü testleri:** sınama iş parçacığının 64 MB yığınını cargo verir (`.cargo/config.toml` `RUST_MIN_STACK`, ADR
  9400); ikiliyi cargo'suz koşan `RUST_MIN_STACK=67108864` verir. Pencere resimleri `#[ignore]` `screens` testleridir:
  `cargo test -p kentos-desktop --lib <modül>_tests::screens -- --ignored --nocapture`. Mimari'nin testleri kendi
  paketindedir (`-p kentos-desktop-arch`), programın bütününü sınayanlar `cargo test -p kentos-cad`'dedir; program
  `cargo build -p kentos-cad` (ADR 9199).
- **GUI kanıtı:** resimler `.run/gui-evidence/` altına yazılır, Git'e eklenmez; görüntü yokluğu doğrulama başarısı
  sayılmaz. Resim bakılarak gözden geçirilir, kusur düzeltilir, yeniden çekilir.
  Kullanıcıya dönük kabul gerçek pencerede, gerçek fare ve klavyeyle yapılır: `scripts/usage/real/` (ADR 8000).
- **Araştırma önce:** her yeni mimari adımda üreticilerin resmî belgeleri araştırılır; kaynak ve KentOS kararı alanın
  karar dosyasına yazılır. Değer uydurulmaz, kaynak beklenir.
- **Başka uygulamaya atıf yok (kesin kural, 10 Kasım 2026):** arayüzde (pencere, ipucu, durum çubuğu, ileti),
  kod yorumlarında ve kodda (ad, sabit, test adı, metin) hiçbir başka uygulama (Netcad, AutoCAD, Civil 3D, ArcGIS,
  QGIS, OpenRoads, MicroStation…) açıkça anılmaz; karşılaştırma ve kaynak yalnız ADR'de ve araştırma notunda
  durur. Şeritteki (ribbon) ipuçları ve arayüz metinleri ADR'ye de atıf yapmaz (“ADR …”, “docs/adr/…” yok). Dokunulan
  her dosyada eski atıflar da aynı işte temizlenir; yeni kodda hiç yazılmaz. Dosya biçimi adları (DXF, DWG, NCZ, IFC…)
  uygulama adı sayılmaz.
- **CAD'de etiket yoktur (kesin kural, 26 Kasım 2026):** sahip açıkça istemedikçe etiket sunulmaz: katman menüsünde
  Etiketler, şeritte etiket komutu, ayarlarda etiket satırı olmaz. Nokta adı noktaya bağlı yazıdır (ADR 9314). CAD'de
  stil seçilir (Katman stili); stil içe alma ve başka programların stil dosyaları yoktur (ADR 9316).
- **Araç = komut** (§9.2): çizimi değiştiren her iş anlamsal komutla yapılır; katalog, ≥20 bağımsız başvurulu ortak
  durum, Python, MCP, yapay zekâ ajanı, eklenti ve manifest olmadan bitmiş sayılmaz.
- **Pencere düzeni** (DESIGN.md §7.19): hesap pencereleri `form_dialog::FormDialog` iskeletindedir; çizim alanı
  `widget::picture::Picture` görüntüleyicisidir (ADR 0937), tablolar kitin veri tablosudur (ADR 0938).
- **Kabul:** görünür ayar, anlaşılır önizleme, az işlem, tek onay/Esc/undo; işler yalnız kanıtlanan alt maddelerle
  ilerletilir, bütün görevler bitmiş gibi sunulmaz.

## 3. Teknik kısıtlar

Yeni runtime bağımlılığı veya sürüm değişikliği bakım, lisans, platform ve ölçüm gerekçesi ister; mevcut küçük/pure
çekirdek sınırını koruyun. Rust sürümleri workspace/lockfile politikasına uysun.

## 5. Koordinat, birim ve gösterim

- Kodda `x = doğu`, `y = kuzey`; çizimde ve arayüzde sıra `X,Y`'dir. Ondalık ayırıcı noktadır.
- Her proje CRS/SRID taşır; metadata kaynağı `crates/native/project/src/crs.rs`'tir (kayıt `fixtures/crs/v1/registry.json`).
  SRID atamak koordinat dönüşümü değildir. Kaynak CRS bilinmiyorsa sorun;
  sessiz reprojection/fallback veya tahmin yapmayın.
- Geometri açısı ile kuzeyden saat yönünde ölçmecilik semtini karıştırmayın.
  Birim dönüşümü açık; metre, m², dönüm (1000 m²), hektar (10000 m²).
- UI sayıları projenin ayarlarından `kentos_domain::format::Format` üzerinden gösterilir (`crates/native/domain/src/format.rs`); yuvarlama
  iş kuralı değildir.
  Gösterim basamakları kaynak koordinatı değiştirmez; ayrıntılı doğruluk §23'tedir.

## 6. Performans

### 6.1 Bütçeler

Hedef/ölçüm kaynağı [performans](docs/adr/performans.md) ve `docs/perf/`'dir. Donanım/driver/kalite/commit bilgisi
olmadan karşılaştırma yapmayın. TODOS.md §20 güncel kabul kapsamıdır.

### 6.2 Sıcak yol kuralları

Pointermove/frame içinde allocation, JSON/FFI, bütün belge gezisi ve tam GPU
upload'ı azaltın; toplu tipli veri kullanın. Uzamsal sorgu indeksten, uzun iş
worker'dan, uzun liste sanallaştırmadan geçer.
Optimizasyonu aynı veri ve kalite düzeyinde ölçün; geometriyi gizlice eksiltmeyin.

### 6.3 Durum ve darboğazlar

Rust pick/snap deposu, katman dizinleri, kirli güncelleme ve ağaç sanallaştırması
mevcuttur; bunları yeni yapılacak işler gibi yeniden kurmayın. Güncel darboğazı
profil çıkararak belirleyin; eski tek-makine ölçümlerini bugünün sonucu diye aktarmayın.

## 7. CAD veri doğruluğu

Belge değişiklikleri geri alınabilir ve kilitli katman kurallarına uygun olmalı.
Kilitli katmandaki nesnenin kopyası da yapılmaz; dizilerde de (ADR 0037, 0047). Düzenleme (`cad.entities.edit`) bütün
yazılır ya da hiç: bir nesnesi kilitliyse hepsi reddedilir (ADR 0047).
Gizli katmana çizimde uyarı, atlanan/kayıplı nesnelerde açıklanabilir rapor gerekir.
Geometrik alan, kayıtlı/hukuki alan ve gösterim değeri ayrıdır; birbirini
otomatik ezmez. Analitik CAD kaynağı §15'e uyar.
Topoloji ve resmî çıktılar bağımsız referans/kurum kabulü olmadan
tamamlanmış veya mevzuata uygun diye sunulmaz.

## 8. Kod kuralları

Çevredeki adlandırmayı/üslubu koruyun; yorum nedenini anlatsın. Tek dosya tek
sorumluluk taşısın; başında kısa amaç yorumu olsun, 400 satır üstünde ayrıştırmayı değerlendirin. Hiçbir Rust dosyası
2 000 satırı geçmez: `scripts/dev/source_size.py` (`make guard`) denetler; bugün aşanlar tabanda, büyüyemez, eklemeden önce bölünür.
Durumu sahibi değiştirir; UI command/belge API'sini kullanır.
Sabit UI rengi, vurgu, font boyu veya internetten font eklemeyin; tema jetonlarını ve
yerel fontları kullanın. Katman rengi veridir;
renderer/UI davranışını sabit katman ID'sine göre dallandırmayın.
Hata mesajı nedeni ve çözümü söylesin. Global listener/GPU/worker kaynaklarının
dispose/cancel yolu olsun. Kullanıcının mevcut değişikliklerini koruyun.

### 8.1 Tamamlanma

İlgili testler, sözleşme/undo/yetki, UI gerekiyorsa gerçek klavye/fare ve
tema/yazı ölçeği kontrolü yapılır. Çalıştırılmayan kontrol ve nedenini bildirin.
Üretim iddiası veya tamamlandı işareti için TODOS.md kabul kapılarını kullanın.
Arayüz kataloğu tek dosyadır (`catalog/v1/desktop.json`, ADR 9400): komutun adı, ikonu, açıklaması, takma adları,
tuşları ve çalışıp çalışmadığı oradadır; şeritteki yeri `catalog/v1/ribbon.json`'da, işlem düzeyi
`catalog/v1/operations.json`'dadır. Komut eklendiyse ya da değiştiyse üçü de aynı işte güncellenir.
Çizimi ya da projeyi değiştiren yeni araç ve komut, §9.2'deki komut, Python ve MCP bütünlüğü olmadan tamamlandı sayılmaz.

## 11. Teknik borç

Borçları TODOS.md'de ilgili görev/kabul koşuluyla izleyin. Mevcut kodda olmayan kusuru eski nottan hareketle yeniden
düzeltmeye çalışmayın: transaction rollback, gerçek kaydet/aç ve sanallaştırma temelleri zaten vardır. Eksikleri özellik
varlığına bakarak kapatmayın.

## 14. Workspace ve tek hesaplama kaynağı

Saf Rust hesap crate'leri Iced, ağ veya host runtime bilmez. Arayüz, Python, MCP ve başsız konak aynı crate'leri
çağırır; veri/komut sözleşmesi Rust'tan üretilir ve ortaktır.
Sıcak yollarda toplu tipli buffer kullanın; nesne başına JSON/FFI üretmeyin.
Hesap sayısal temelden (`kentos-num`: en yakın çift duyarlıklı sayı, her platformda aynı; ADR 9403) ya da, işlevi
oraya geçene kadar, `libm`'den yapılır: uzunluk `kentos_num::hypot`'tur. Platformun matematik yöntemleri (`x.sin()`,
`x.hypot(y)`, `powi`…) hesap crate'lerinde yazılmaz; sayılar `f64::total_cmp` ile sıralanır (NaN ve −0'ın yeri bellidir);
taşımanın kalan kuralı `kentos_num::hypot_n` (ölçekli toplamla uzunluk) yeni kullanım almaz. `make guard` platform yöntemlerini ve onu sayar, sayı yalnız azalır.
Vektör, matris ve çözücü `kentos-linalg`'dandır: yerel vektör yardımcısı, `Vec<Vec<f64>>` matris ve kökle
yazılan uzunluk eklenmez; `make guard` onları da sayar (ADR 9406 §4). Geometri motoru XYZ taşır; kot alanın kavramıdır,
motorun değil (ADR 9407). Bir sonucun, girdisinin son basamağına
dayanması kusurdur: kaynağında düzeltilir, tolerans büyütülmez (ADR 9403 §7).
`unwrap/expect` ile kullanıcı girdisinde panic üretmeyin.
Yeni hesap çağrısına sınır/rastgele fixture ve bağımsız referans ekleyin.

**IFC (kesin kural):** IFC ile ilgili her şey `crates/shared/ifc` (`kentos-ifc`) içindedir: yazma, okuma, sınıf,
ad, özellik seti, denetim. Başka crate IFC kodu yazmaz; IFC'ye dokunan kod değiştiğinde oraya taşınır ve diğer
crate'ler onun işlevlerini, metotlarını ve türlerini doğrudan kullanır (uygulamada yalnız komut/belge bağlayıcısı
kalır). Karar: ADR 8047.

## 15. Analitik CAD kaynağı

Analitik CAD tanımı (yay, spline, blok, ölçü, ilişki) kaynaktır; ondan üretilen çizgi ve çokgen türevdir, kaynağın
yerine geçmez. Kaynak türü, türetmenin sürümü/toleransı ve revision birlikte korunur. Blok, ölçü, ilişki ve proje
metadata'sı DWG ve DXF gidiş dönüş sözleşmesine dahildir. Aynı veriye iki bağımsız yazılabilir otorite kurmayın.

## 18. Command, Python/AI ve ağır işler

Ürün komutları tipli/sürümlü, yetkili, iptal/önizleme/sonuç sözleşmeli olmalı.
Python ve AI bunları sarar; belgeye doğrudan yazarak iş kurallarını atlamaz.
Uzun hesap UI thread'inde çalışmaz; iptal edilebilir ve sonucu açık belgenin revizyonuna göre uygulanır.

## 19. Teslim ve kabul

Kütüphane eklemek veya ekran göstermek tek başına teslim değildir.

### 19.0 Kabul kapıları

İlgili correctness, platform uyumu, yetki, veri kaybı/restore ve performans
testlerinin kanıtını verin. Test atlamayı başarı, golden üretmeyi bağımsız
doğrulama, çalışan bir örneği bütün ürünün tamamlanması saymayın.

## 20. Lazy load ve yaşam döngüsü

- **Sınırlar:** ağır parçaları (biçim pencereleri, Python, 3B) başlangıçta yüklemeyin; ilk kullanımda yükleyin.
- **Yükleme** async, hatası görünür ve yeniden denenebilir olsun. İptal/geç kalan sonuç açık belgenin veya yeni
  oturumun üstüne uygulanmasın.
- **Yaşam döngüsü:** aç/kapat ve tema değişiminde listener, worker, GPU kaynağı ve task temizlenir; tekrarları sızıntı
  yaratmasın.
- **Ölçüm:** başlangıç ve parça açılışını üretim (release) derlemesinde ölçün. Python ve 3B sıradan 2D açılışa zorunlu
  yük olmamalı.

## 23. Sayısal ve kadastral doğruluk

Kaynak sınır, koordinat, alan ve hak doğruluğu performanstan önce gelir.
f64/decimal veya ortak Rust tek başına sıfır hata/kadastral uygunluk kanıtı değildir.

### 23.1 Kayıpsız sayı yolu

Kaynağın hassasiyet, birim, CRS/datum ve gerekiyorsa özgün ondalık değerlerini
koruyun. Kesin decimal/rasyonel değerler `f64` ya da JSON sayısı üzerinden geçmez;
decimal string ve pay/payda sözleşmesi kullanılır. `NUMERIC` ölçeğinin örtük
yuvarlamasına güvenmeyin; taşma/NaN/Infinity kontrollü hatadır.
Geometrik alan, kayıtlı alan ve gösterim ayrı anlamlardır.

### 23.2 Yuvarlama

`numeric_policy_id/version`, birim, ölçek, eşitlik yönü, ara adımlar ve
dağıtım artığı kuralı açık/sürümlü olmalı. Gösterim metni hesap girdisi değildir.
Kütüphanenin yuvarlama varsayılanını iş kuralı yapmayın.
Hisse/alan toplamı korunur; artığı rastgele son parsele vermeyin.
Onaysız veya belirsiz kuralda nihai kayıt tamamlanmaz.

### 23.3 Geometrik kararlar

Robust/adaptive gerektiğinde exact predicates kullanın; kesin predicate
üretilen koordinatın kesinliğini garanti etmez. Seçim piksel toleransı,
snap/topoloji toleransı, hesap hata sınırı ve kaynak belirsizliği ayrıdır.
Gizli snap/grid/repair/simplify veya büyük epsilon ile hata örtmeyin.
Alan/uzunluk kaynaktan ve açık düzlemsel/elipsoidal/3D yöntemle hesaplanır;
render tessellation'ı nihai ölçü değildir. CRS grid/epoch/sürümü kaydedilir;
eksik grid'de sessiz düşük doğruluk fallback'i yapılmaz.
Eşiği kesen hata aralığında hassasiyeti artırın; hâlâ belirsizse `needs_review`
veya atomik ret, dayanağı kayıtlı çözüm gerekir.

### 23.4 Bağımsız doğrulama

Bağımsız yüksek hassasiyetli referans gerekir; sonuç her platformda (macOS, Windows, Linux) aynıdır.
Sınır, yarım değer, negatif, yakın paralel/teğet, büyük koordinat, delik/eğri,
ortak sınır ve alan/hisse korunumu fixture'larını koruyun.
Nihai decimal, yuvarlama yönü ve topolojik karar platformlar arasında aynı
olmalıdır; farkta birinin sonucunu sessiz seçmeyin. Algoritma/build, kaynak
revision, numeric policy ve dönüşüm provenance'ı sonucu yeniden üretilebilir kılsın.
Mevcut toleransı büyütmek veya beklenen fixture'ı hataya göre yenilemek yasaktır.
Ayrıntı: [sayısal geometri](docs/adr/sayisal-geometri.md), TODOS.md §3/§20 ve [docs/specs/numeric-policy.md](docs/specs/numeric-policy.md) (dört tür sayı, toleranslar,
büyük koordinatta küçük ayrıntının testleri).

## 25. Yüzey ve kabuk

Harita, CBS ve Yol modülleri ile modül ve istemci ayrımının kuralları kaldırıldı (ADR 9500). Kalan kurallar:

1. **Her yüzey açıkça yerleşir.** Yeni panel, sekme, menü öğesi, ayar ya da komut profil tablosuna açıkça eklenir;
   tablolar joker kolsuz eşleşmedir (`apps/desktop/src/shell/module_profile.rs`).
2. **Kabuk Mimari'yi tanımaz.** Kabuk (`apps/desktop`) Mimari'nin yüzeyini onun kaydettiği profile sorar; Mimari
   (`apps/desktop-arch`) ortak çekirdeğe ve sözleşmeye bağlanır. Bağımlılık denetimi
   (`scripts/dev/module_deps.py --check`) yeşil kalmadan iş bitmez; tabanı yalnız azalır.
3. **Veri yalnız komutla değişir.** Masaüstü, Python, MCP ya da eklenti fark etmez: çizim komutla yazılır, hiçbiri kuralı
   atlayarak dosyaya yazmaz.
4. **Projenin tamamı proje dosyasındadır:** Kaydet'in yazdığı DWG ya da DXF (ADR 9501, 9502). `.kcad` dosyası yoktur;
   açılmaz, yazılmaz, anılmaz.

## 26. Kurulum paketi ve dizinler (kesin kural, 26 Kasım 2026)

Programın çalışırken okuduğu her dosya aşağıdaki yerlerden birindedir ve yerini `kentos_launch::install`'dan sorar
(ADR 9312). Yeni bir dizin önce bu tabloya ve `install.rs`'e eklenir; kurulum paketi yalnız bu tablodan kurulur.

- **`<program>`:** programların klasörü (Windows ve Linux'ta kurulum klasörü, macOS'ta `KentOS.app/Contents/MacOS`).
- **`<kaynak>`:** programın yalnız okuduğu dosyalar (Windows ve Linux'ta kurulum klasörü, macOS'ta
  `KentOS.app/Contents/Resources`). Depoda `paket/`'tir; paketçi içini olduğu gibi kopyalar.
- **`<kullanıcı>`:** kullanıcının kurduğu ve yazdığı dosyalar (macOS `~/Library/Application Support/kentos-cad`,
  Windows `%APPDATA%\kentos-cad`, Linux `$XDG_DATA_HOME/kentos-cad`).

| Depoda | Kurulumda | İçerik |
|---|---|---|
| derlenen programlar | `<program>/` | `kentos-cad`, `kentos`, `kentos-mcp` |
| `paket/fonts/` | `<kaynak>/fonts/` | bütün yazı tipleri, lisansları yanlarında: `cizim/` çizimin, `arayuz/` arayüzün, `yedek/` eksik harflerin yüzleri. Programlar yazı tipi listesini buradan ve `<kullanıcı>/fonts/`'tan kurar (ADR 9313). Arial'ın ve Times New Roman'ın dosyası depoya konmaz (lisansı dağıtmayı yasaklar, ADR 9311) |
| `paket/eklentiler/` | `<kaynak>/eklentiler/` | KentOS ile gelen eklentiler, her biri bir klasör |
| `paket/betikler/` | `<kaynak>/betikler/` | örnek Python betikleri |
| `catalog/standards/` | `<kaynak>/catalog/standards/` | standart kural paketleri (Python) |
| SDK tekerleği, uv | `<program>/tools/` (macOS: tekerlek `<kaynak>/python/`, uv `<program>/`) | Python ortamı |
| — | `<kullanıcı>/eklentiler/`, `fonts/`, `betikler/`, `python/`, `desenler/` | kullanıcının kurdukları ve yazdıkları; `desenler/kisisel.kdesen` kişisel tarama desenleri (ADR 9389) |

Programın kullanıcı için yazdığı dosyanın klasörünü `kentos_launch::folders::Folder` söyler (ADR 9253). Başka kod
`HOME`, `APPDATA` ya da `XDG_…_HOME` okumaz (sınaması `kentos-launch`'tadır); verilmiş bir `XDG_…_HOME` her sistemde
önce gelir.

| `Folder` | Ne | Windows | macOS ve Linux |
|---|---|---|---|
| `Settings` | ayarlar, pencere düzeni, ajanlar | `%APPDATA%\kentos-cad` | `~/.config/kentos-cad` |
| `Library` | kullanıcının topladıkları: Kitaplığım | `%APPDATA%\kentos-cad` | `~/.local/share/kentos-cad` |
| `Device` | bu bilgisayarın dosyaları: kurtarma, pafta, ızgaralar, indirilenler | `%LOCALAPPDATA%\kentos-cad` | `~/.local/share/kentos-cad` |
| `State` | programın hatırladıkları: son dosyalar, son görünümler | `%LOCALAPPDATA%\kentos-cad` | `~/.local/state/kentos-cad` |
| `Cache` | yeniden indirilebilen ya da üretilebilen | `%LOCALAPPDATA%\kentos-cad\onbellek` | `~/.cache/kentos-cad` |

- **Depodan çalışan program** kaynakları `paket/`'ten bulur (`target/` üstü). `KENTOS_RESOURCES_DIR` ve
  `KENTOS_USER_DIR` başka yeri gösterir.
- **Yazı tipi** yalnız `paket/fonts/` altına konur; kod yüzü oradan alır (`include_bytes!` da oradan). Yeni bir
  program açılışta `kentos_headless::load_fonts()`'u (masaüstü `drawing_fonts::load_font_folders()`'ı) çağırır.
  Yazı tipi listesi her yerde `font_folders::choices`'tan gelir; sabit liste yazılmaz (ADR 9313).
