# ADR 9397: Harita projesi ölçmeciliğin eksenlerini konuşur

- **Durum:** kabul edildi (2026-12-01). Kaynak: sahibin kararı, 1 Aralık 2026: “Evet, Y sağa X yukarı”.
- **İlgili:**
  - [ADR 0165](0165-project-types-cad-gis.md) §4: eksen ve açı düzeni proje türündendir. Bu ADR, CBS sütununu Harita
    projesine de verir.
  - [ADR 9396](9396-ghost-axes-and-origin-mark.md): hayalet eksenlerin adı projenin eksenlerinden gelir.

## Bağlam

Hayalet eksenler gelince sahip, Harita'da eksenlerin adının CAD'den ayrı olup olamayacağını sordu.

ADR 0165 §4 eksen düzenini proje türüne bağlamıştı:

- **CAD:** sağa X, yukarı Y; açı doğudan saat yönünün tersine; derece.
- **CBS:** sağa Y (doğu), yukarı X (kuzey); semt kuzeyden saat yönünde; grad.

Harita projeleri CAD türündedir. Bu yüzden ölçmecinin çizimi X sağa okuyordu; oysa aynı projenin Hesap pencereleri Y, X
ve semt konuşuyordu (`Format::metric`).

## Araştırma

- **Türk ölçmeciliği** (ADR 0165'in araştırma kaydı; TKGM, BÖHHBÜY): sağa Y (doğu), yukarı X (kuzey), koordinat listesi
  “Y, X”, açı grad, doğrultu kuzeyden saat yönünde semt.
- **Mimari ve yol tasarımı:** model uzayında X sağa, Y yukarı, açı doğudan saat yönünün tersine. Sahip yalnız Harita
  için karar verdi; Yol CAD düzeninde kalır.

## Karar

1. **Harita projesi ölçmeciliğin eksenlerini konuşur.** ADR 0165 §4'ün CBS sütunu Harita projesinde de geçerlidir:
   - **Okuma:** “Y 486512.340  X 4420118.900”;
   - **Yazma:** `y,x`, `@dy,dx`;
   - **Kutupsal giriş:** `@mesafe<semt`, semt kuzeyden saat yönünde;
   - **Dönme açısı:** saat yönünde (ızgara açısı, görünüm döndürme, kullanıcı koordinat sistemi).
   
   Sayılar yine önce sağa, sonra yukarı yazılır; bir koordinatı Mimari'den Harita'ya kopyalamak anlamını korur.
2. **Kaynak ortak tanımdadır, kabuk modülü tanımaz:**
   - İş türü bu niteliği taşır (`CadWork::survey_axes`, yalnız Harita'da doğru).
   - Proje onu sorar (`ProjectSettings::survey_axes`: CBS, Harita ve türü sorulmamış proje).
   - Biçim düzeni oradan alır (`Format::of`).
   - Düzenin adı artık türü söylemez: `Axes::Gis` `Axes::Survey` oldu.
3. **Sahne türün sahnesidir:** Harita projesi CAD sahnesini korur. Sol altta eksen simgesi durur (oklarının adı Y ve
   X), kuzey oku ve ölçek çubuğu çizilmez. İşaretlerin girdisi (`map_marks::Marks`) haritayı proje türünden, adları
   eksenlerden alır.
4. **Açı birimi:** yeni Harita projesi grad ile başlar (CBS gibi). Mimari ve Yol derece ile başlar. Var olan bir Harita
   projesinin açı birimi kayıtlı olduğu gibi kalır; Proje ayarları › Birimler'den değiştirilir.
5. **Hayalet eksenler** (ADR 9396): Harita'da yatayda Y, dikeyde X.

| Modül | Ölçmecilik eksenleri | Gerekçe |
|---|---|---|
| Harita | var | Sahibin kararı; ölçmeci Y, X ve semt konuşur |
| CBS | var | ADR 0165 §4, değişmedi |
| Mimari | yok | Model uzayı: X sağa, Y yukarı |
| Yol | yok | Sahip yalnız Harita için karar verdi; CAD düzeni |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | değişmedi | Komutlar dünya koordinatlarını alır (x doğu, y kuzey). Eksenlerin adı ve açının yönü arayüzün okuması ve yazmasıdır; kanallar aynı komutu aynı sayılarla çağırır |

## Sınırlar

- **Var olan Harita projeleri:** derece birimiyle kaydedilmiş bir Harita projesinde kutupsal açılar artık semttir ve
  derece okunur. Birim proje ayarıdır, kullanıcı grad'a çevirebilir.
- **Ortak durum:** pafta eş yükseltisinin ızgara sınamasında açı “45” idi. Harita'da dönmeler saat yönünde okunduğundan
  aynı ızgara “-45” yazılarak elde edilir. Pencere yönü yazar: “Açı (derece, saat yönünde)”.

## Doğrulama

- Biçim (`kentos-domain --lib format`): Harita ölçmecilik eksenlerini alır, Mimari, Yol ve işi sorulmamış CAD projesi
  CAD eksenlerini; Harita “Y 120.000  X 45.500” okur, ipucu `@mesafe<semt`, açılar kuzeyden.
- Yeni proje (`kentos-project --lib new_project`): CBS ve Harita grad, Mimari ve Yol derece ile başlar.
- Masaüstü: `section_check_window_tests::the_turned_grid_is_the_shared_case_s` Harita'da “-45” ile ortak durumun
  ızgarasını kurar, pencere “derece, saat yönünde” der.
- Takımlar: domain, etkileşim, proje, sözleşmeler, masaüstü, dört modül paketi ve programlar arası sınamalar yeşil.
- Resim: `.run/gui-evidence/kullanim-9397/harita-eksenler-koyu.png`:
  - hayalet eksenlerde Y sağda, X üstte;
  - sol altta eksen simgesi (Y ve X);
  - durum çubuğunda “Y 5.459  X -0.409”.
