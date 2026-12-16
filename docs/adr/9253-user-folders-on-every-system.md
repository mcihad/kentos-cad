# ADR 9253: Programın yazdığı dosyaların klasörleri tek yerden sorulur (`kentos_launch::folders`)

Tarih: 16 Aralık 2026. Durum: kabul edildi.

İlgili: [ADR 9312](9312-install-layout.md) (kurulumun klasörleri), [ADR 0023](0023-typed-settings.md) (ayarlar),
[ADR 0800](0800-kentos-launcher.md) (başlatıcı). Kural: CLAUDE.md §26.

## Sorun

Sahibin bildirdiği (16 Aralık 2026): Windows'ta tema açık yapılıyor, program kapatılıp açılınca yine koyu geliyor. macOS ve
Linux'ta sorun yok.

## Neden

Program ayar klasörünü `XDG_CONFIG_HOME`'dan, o yoksa `HOME`'dan kuruyordu (`~/.config/kentos-cad`). Windows, masaüstünden ya
da PowerShell'den açılan programa ikisini de vermez. Klasör bulunamayınca ayarlar bellekte tutuluyor, program kapanınca
gidiyordu; pencere bunu yalnız Uygulama ayarları'nın bir satırında söylüyordu. Git Bash `HOME` verdiği için oradan açılan
program kaydediyordu.

Aynı hesap on altı dosyada ayrı ayrı yazılıydı. Windows'ta bu yüzden şunlar da saklanmıyordu:

- pencere düzeni ve boyutları, araç paleti, çizim şablonları;
- veritabanı bağlantıları, harita servislerinin gizli değerleri, yapay zekâ ajanları ve kullanım sayıları;
- kurtarma kopyaları, bulut projelerinin yerel kopyaları ve taslakları, pafta şablonları;
- Kitaplığım, form bölümleri ve taslakları, kişisel tarama desenleri, NTv2 ve jeoit ızgaraları;
- son dosyalar, her çizimin son görünümü, Kaynaklar'ın klasörleri, blok kitaplıkları, Python betiğinin taslağı, işlem
  araçlarının son değerleri;
- harita karolarının, adres yanıtlarının, raster piramitlerinin ve nokta bulutu dizinlerinin önbelleği.

## Karar

1. Klasörü `kentos_launch::folders::Folder` söyler. Dosyanın ne olduğu klasörünü belirler:

   | `Folder` | Ne | Windows | macOS ve Linux |
   |---|---|---|---|
   | `Settings` | kullanıcının seçimleri: ayarlar, düzen, bağlantılar, ajanlar | `%APPDATA%\kentos-cad` | `~/.config/kentos-cad` |
   | `Library` | kullanıcının topladıkları: Kitaplığım, form bölümleri | `%APPDATA%\kentos-cad` | `~/.local/share/kentos-cad` |
   | `Device` | bu bilgisayarın dosyaları: kurtarma, bulut kopyaları ve taslakları, pafta, ızgaralar, indirilenler | `%LOCALAPPDATA%\kentos-cad` | `~/.local/share/kentos-cad` |
   | `State` | programın hatırladıkları: son dosyalar, son görünümler | `%LOCALAPPDATA%\kentos-cad` | `~/.local/state/kentos-cad` |
   | `Cache` | yeniden indirilebilen ya da üretilebilen | `%LOCALAPPDATA%\kentos-cad\onbellek` | `~/.cache/kentos-cad` |

2. macOS ve Linux'un klasörleri değişmez. Verilmiş bir `XDG_…_HOME` her sistemde önce gelir; gerçek pencere oturumları
   (`scripts/usage/real/`) kullanıcının dosyalarından bununla ayrılır. Göreli bir değer, belirtiminin dediği gibi, artık her
   dosyada yok sayılır.
3. Windows'ta `HOME`'a bakılmaz: program nereden açılırsa açılsın aynı dosyaları bulur.
4. On altı dosya bu modüle geçti. Başlatıcı da öyle: Windows'ta `C:\Users\<ad>\.config\kentos-launcher` yerine
   `%APPDATA%\kentos-launcher`'a, günlüklerini `%LOCALAPPDATA%\kentos-launcher\gunluk`'a yazar.
5. Ajan crate'i (`kentos-agent`) başka KentOS crate'ine bağlanmaz; klasörü ona masaüstü verir (`ProfileStore::kept_in`).
6. Kullanıcının ev klasörü gereken iki yer (`~/.aws/credentials`, çıktının öntanımlı klasörü) standart kitaplığın
   `home_dir`'ini kullanır; Windows'ta `%USERPROFILE%`'dır.
7. Klasör bulunamadı iletileri iki sistemin değişkenini de söyler: “HOME, Windows'ta APPDATA tanımlı değil”.
8. Bu değişkenleri başka bir ürün kodunun okuduğunu `kentos-launch`'ın bir sınaması yakalar. İzinli dosyalar gerekçesiyle
   sınamadadır: kurulumun ve eklentilerin klasörleri, Python ortamı, sistemin yazı tipleri, bekleyen veri düzenlemeleri
   (macOS'ta yeri farklıdır) ve ayrı bir program olan KentOS İmza.

**Windows'ta iki klasör.** Microsoft'un tanımında `%APPDATA%` (`FOLDERID_RoamingAppData`) kullanıcıyla kurumun öbür
bilgisayarlarına gidebilen, `%LOCALAPPDATA%` (`FOLDERID_LocalAppData`) bu bilgisayarda kalan klasördür
([KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid),
[CSIDL](https://learn.microsoft.com/en-us/windows/win32/shell/csidl); 16 Aralık 2026'da bakıldı). Küçük ve kullanıcıya ait
olan birincisine, büyük ya da yalnız bu bilgisayarda anlamlı olan ikincisine yazılır. Python ortamı ve bekleyen veri
düzenlemeleri zaten böyleydi.

**Eski dosyalar taşınmaz.** Windows'ta yayımlanmış bir sürüm yoktur; yalnız Git Bash'ten açılan bir geliştirici derlemesi
`%USERPROFILE%` altında `.config` ve `.local` yazmış olabilir.

## Bulut taslakları ve yerel kopyalar: ikinci neden

Klasör bulununca bulut projelerinin taslakları ve yerel kopyaları Windows'ta yine yazılmadı sayıldı: “Erişim engellendi
(os error 5)”. Dosya yazılıp diske indirildikten ve yerine konduktan sonra klasörün kendisi de dosya gibi açılıp diske
indiriliyordu. Yeniden adlandırmanın kesintiden sonra kalması için POSIX bunu ister; Windows klasörü dosya olarak açtırmaz.
Bu adım yalnız POSIX sistemlerinde yapılır (`kentos-cloud` `drafts::flush_folder`); Windows'ta dosyanın kendisi diske
indirildikten sonra yerine konur. Proje dosyasının kaydı zaten böyleydi (`apps/desktop/src/shell/saving.rs`).

## Modül ve kanal tablosu

| Modül ya da kanal | Var/yok | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | Dördü aynı programın klasörlerini kullanır |
| MCP, Python, ajan | var | Veritabanı bağlantılarını ve ızgaraları aynı klasörden okurlar; hesap aynı modüldedir |
| Eklenti | yok | Eklentilerin klasörü ADR 9312'dedir ve Windows'ta doğruydu; komut ya da sonuç değişmez |

## Kanıt

- `kentos-launch` `folders::tests`: üç sistemin klasörleri, `HOME`'suz ve `HOME`'lu Windows, `XDG_…_HOME`'un önceliği, göreli
  değer. Başka kodun değişkenleri okuduğunu arayan sınama düzeltmeden önce kırmızıydı ve on altı dosyayı saydı.
- `kentos-desktop` `a_theme_chosen_is_there_again_where_the_system_names_no_home`: seçilen tema yeniden açılınca durur.
- Gerçek pencere (Windows 10, debug derlemesi, `HOME` ve `XDG_…` verilmeden, kendi boş `%APPDATA%` ve `%LOCALAPPDATA%`'sıyla):
  Uygulama ayarları'nda Açık pafta seçilip kaydedildi, program kapatıldı; `Roaming\kentos-cad\ayarlar.json` temayı taşıdı,
  yeniden açılan program açık temayla geldi ve Son dosyalar çizimi gösterdi.
- Bulut taslakları ve kopyaları: `kentos-cloud`'un sınamaları Windows'ta geçer (124); masaüstünün sekiz bulut sınaması
  düzeltmeden önce “Erişim engellendi” ile kırmızıydı.
