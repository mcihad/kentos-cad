# ADR 9390: Şeridin ızgarası, grup köşesi, sekme dengesi ve kuralları

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, sekizinci
  tur: G30-44, G30-48; G30-45, G30-46 ve G30-47'nin katalog kısmı). Kısmen değişti: köşenin ⌄'i yazılı “Diğer ▾”
  oldu ([ADR 9395](9395-ribbon-menu-sign.md)).
- **İlgili:**
  - [ADR 0622](0622-interface-arrangement.md): masaüstünün şeridi, `catalog/v1/ribbon.json`.
  - [ADR 0802](0802-strict-module-separation.md): modül programının komutları şeridinden gelir.
  - [ADR 8005](8005-narrow-tabs-and-building-first.md): dar sekme satırı.
  - [ADR 9300](9300-ribbon-main-tools-large.md), [ADR 9301](9301-edit-session-on-the-ribbon.md): ana araçlar büyük,
    CBS'nin Düzenle'si.
  - [ADR 8057](8057-phase-3-extension-packages.md) §3: eklentilerin sekmeleri.
  - [ADR 9368](9368-ribbon-more-button-view-settings-and-same-choices.md): grubun Diğer düğmesi; bu ADR onu köşeye taşır.

## Bağlam

İnceleme Mimari projesini 1372 px'te açtı ve şeridi katalogdan saydı:

- **Yarım sütunlar:** küçük düğmeler üçlü sütunlara diziliyor, sütunun dolup dolmadığına bakılmıyordu (Mahal'de
  Kaplama tek başına, Yerleştir'in son sütununda iki düğme). Tek düğmelik gruplar vardı: Donatı, Görünüm › Sorgu, Yol'da
  Pafta, Görünüş, Metraj.
- **Başlık ve Diğer:** grubun adı ile Diğer ⌄ yan yanaydı. Diğer'i olan grubun adı ortadan kayıyordu; grubun ayar
  işareti ayrı, küçük ve kuralsızdı.
- **Yük:** Mimari sekmesi 78 komut taşıyordu (30 görünür, 48 Diğer'lerde); Giriş 70, CBS'nin Düzenle'si 84, Veri'si 68.
  Eklentiler sekmesinde iki, Çıktı'da sekiz düğme vardı. Mimari › Proje › Diğer 27 öğelik düz bir listeydi.
- **Sekme satırı:** dar pencerede önce sekmeler ⋯ altına gidiyor, proje adı harf ortasından kesiliyordu. Mimari sekmesi
  Değiştir'den sonra, Giriş'ten uzaktaydı.

## Araştırma

- **Şerit kılavuzu** (Microsoft, “Ribbons”, Windows 7 tasarım kılavuzu,
  <https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-ribbons>):
  - Ölçekleme tasarımın başında düşünülür. Her grubun birkaç düzeni yazılır; şerit pencereye sığan en büyük birleşimi
    gösterir.
  - Tek düğmelik grup tek düğme kalır, katlanmaz. Bu, tek düğmelik grubun bir yere ait olmadığını da söyler.
  - Grubun iletişim kutusu açıcısı grubun altındadır ve grubun işlerini toplu açar.
  - Bölünmüş düğme bir işin çeşitlerini toplar; en sık olanı doğrudan çalışır.
- **Ölçekleme şablonları** (<https://learn.microsoft.com/en-us/windows/win32/windowsribbon/windowsribbon-templates>):
  grubun büyük ve küçük düzenleri sabit şablonlardır; çoğu grup sonunda tek düğmeye katlanabilmelidir.
- **Bölünmüş düğme** (Windows uygulamaları, <https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons>):
  bir parçası hemen çalıştırır, öbür parçası seçenekleri açar.
- **Sekme taşması** (ADR 8005'te Fluent'in kuralı): sekmeler satır atlamaz; sığmayanlar taşma menüsüne gider.

## Karar

### 1. Izgara (G30-44)

- **Dolu sütun:** bir grup büyük düğmelerden ve üçlü dolu küçük sütunlardan oluşur. Kit küçük düğme dizisinin artanını
  (bir ya da iki) dizinin başındakileri büyük çizerek doldurur (`layout::pieces`). Bu, eklentinin düğmeleri ve
  kullanıcının modelleri gibi katalog dışı düğmeler için güvencedir. Katalog her modülde kendisi dolu yazılır (bekçi,
  §6).
- **Sütun genişliği:** sütunun küçük düğmeleri sütunun en geniş düğmesinin genişliğini alır (`Button::render_in`).
  Sağ kenarlar ve ikonlar hizalı durur.
- **Başlık ortada, köşe düğmesi sağ altta:** grubun adı her grupta ortadadır. Diğer ⌄ başlık satırından kalktı. Grubun
  seyrek araçları ve ayarı varsa, başlık hizasında sağ alt köşede tek bir ⌄ durur. Açtığı panel:
  - başında grubun görünür araçları, grubun adı altında;
  - sonra seyrek araçlar, “Diğer araçlar” başlığıyla ya da katalogdaki bölümleriyle;
  - en sonda grubun ayarı (eski ↘ açıcı).
  
  İpucu sayıyı söyler (“Proje: 12 araç daha ve grubun ayarı”). F6 harf ipucu köşededir; açıcının ayrı ipucu kalktı.
- **Katlanmış grup:** paneli aynıdır; alt menü yoktur, seyrek araçlar aynı panelde bölümdür.
- **Tek düğmelik grup yok:** Donatı, Mahal ile birleşti (Mahal ve donatı). Mutfak ile Kitaplık ailesi dağıldı:
  Mutfak küçük düğmedir, Blok kitaplığı Ekle'dedir. Görünüm › Sorgu, Mimari'de Gezinme ile birleşti (Gezinme ve sorgu).
  Yol'da Ön güzergâh Güzergâh'a; Pafta ile Görünüş, Kübaj ile Metraj birleşti. Harita'da Tesviye Analiz'e katıldı.
  Ekler (Mimari'de iki düğme) Dış başvuru ile birleşti. CBS'nin Lejant'ı Pafta'ya katıldı.

### 2. Aileler (G30-44, G30-45)

Seyrek araçlar köşe listesinde değil, türlerinin düğmesinin listesindedir. Çizgi ▾ yardımcı çizgileri, paralel çizgiyi,
dik in ve çıkı, teğeti tutar. Nokta ▾ bölmeyi, ara ve kesişim noktalarını, dördüncü köşeyi tutar. Daire ▾ halkayı, daire
dilimini, menzil halkalarını tutar. Benzer aileler: Eğri ▾, Yapıştır ▾, Tümünü seç ▾, Öne getir ▾, Arkaya gönder ▾,
Blok ekle ▾, Blok oluştur ▾, Harita servisi ▾, Grafik ▾, Kol ekle ▾, Duvar birleşimi ▾, Numarala ▾.

- **Bölümler:** bir aracın yöntemleri ailede aracın adı altında durur (`Entry::group`). Ölçülendirme'nin türleri ve art
  arda ölçüleri iki bölümdür. Kısıt'ın on yedi türü Geometrik ve Ölçülü bölümlerindedir.
- **Modüle göre giriş:** ailenin girişi bir CAD işine (`works`) ya da proje türüne (`modes`) ait olabilir. Bir programda
  tek aracı kalan aile o aracın düz düğmesidir (`reading::item`). Örneğin CBS'nin Nokta listesi düz düğmedir; Harita'da
  aynı düğme Koordinat yaz ve Cihaza gönder ile ailedir.
- **Anahtar:** ailenin anahtarı son seçimi saklar. Daire ve Ölçülendirme eski anahtarlarını (`circle`, `dimension`) korur;
  Semt yalnız Harita'nın ölçüsüdür (ADR 0802).

### 3. Sekmelerin dengesi (G30-48)

- **En çok 40 komut:** bir sekmenin görünür düğmeleri (bölünmüş düğme ve açılır menü birer) ile köşe listelerinin
  komutları toplamı 40'ı geçmez. En kalabalık sekmeler: Giriş 40, Değiştir 40, Mimari 34, CBS Harita 40.
- **Mimari ikiye bölündü:**
  - **Mimari** (modelleme): Duvar, Yerleştir, Mahal ve donatı, Düzenle, Proje.
  - **Belge ve teslim:** Belgele, Ruhsat ve teslim, BIM ve IFC, Vaziyet, Denetim ve güvenlik.
  
  Proje'nin 27 öğelik Diğer'i işine göre dağıldı: ruhsat ve teslim, BIM ve IFC, vaziyet, güvenlik Belge ve teslim'e
  gitti. Program, tipler, modüller ve seçenekler Mimari › Proje'nin köşesinde bölümlerindedir.
- **Modülün sekmesi Giriş'ten hemen sonra:** Mimari, Belge ve teslim; Harita ve Yol'un sekmeleri zaten öyleydi.
- **Eklentiler sekmesi kalktı:** Eklentiler ve Paket yükle Yönet › Otomasyon ve eklentiler'dedir (CBS'de de). Eklentilerin
  kendi sekmeleri çalışırken eklenir (ADR 8057 §3), bundan etkilenmez.
- **Çıktı yayının yeridir:** Dosya açar, getirir ve kaydeder. Projeden çıkan her şey Çıktı › Yayınla'dadır: Yazdır,
  Paftaları toplu yayınla, Dışa aktar ▾, atlas, Paketle, Baskı öncesi denetim, PDF pafta. Yazdır ve PDF pafta önce şeritte
  değildi.
- **CBS:** Düzenle ikiye bölündü: oturum, çizim, şablonlar ve katmanlar Düzenle'de; değiştirme araçları, pano ve alan
  işlemleri yeni Değiştir sekmesinde. Veri'nin kaynak, topoloji, denetim ve stil grupları yeni Yönet sekmesine gitti.
- **Giriş'in kopyaları kalktı:** Giriş › Değiştir'in Diğer'i, Değiştir sekmesinin düğmelerini ikinci kez listeliyordu.
  Köşesi şimdi yalnız Değiştir sekmesine götürür. Çizim'in Revizyon bulutu ve Maske'si Açıklama'dadır.
- **Tablo Ekle'de:** Açıklama'nın yükü için. Tablo eklenen bir nesnedir.

### 4. Adlar (G30-46, G30-47)

- **Kitaplıklar:** Ekle'de iki “Kitaplık” vardı; şimdi Blok kitaplığı ve Sembol kitaplığıdır, yanında Sembol yerleştir
  durur.
- **Denetimler ▾:** Yönet › Denetim ve temizlik'tedir; Mimari'de Belge ve teslim'de de vardır. Her satır neyi denetlediğini
  adında söyler:
  - **Çizim:** Çizimi denetle (bağlar ve onarım, eski adı Denetle), Geometri denetimi (açıklık, kesişim; eski adı CAD
    denetimi), Dışa aktarma kaybı denetimi.
  - **Ölçüler** (Harita, Yol): Kayıtlı ölçüleri denetle.
  - **Standart** (Mimari): Standardı denetle, Standardı uygula.
  - **Mimari:** Mimari denetim, Etiketleri denetle, Birleşimleri denetle.
  
  Alt panelin sekmeleri de aynı adları aldı: Geometri denetimi, Mimari denetim.
- **İki seçenekli açılır menü yok:** Görünüm'ün Tema'sı (masaüstü onu hiç göstermiyordu; tema Uygulama ayarları'nda ve
  pencerenin köşesindedir) katalogdan kalktı. Sembol boyutu, Yazıların boyu ile tek menü oldu: Yazı ve sembol boyu, iki
  bölüm. Bölünmüş düğmenin listesi bir işin öbür yollarıdır; iki yollu bölünmüş düğme kalır (Buda: tıklayarak ya da çitle).

### 5. Sekme satırı (G30-48)

- **Sekmeler en son taşar:** satırın sonundaki denetimler sekmelerin bıraktığı yeri alır (`tab_row_end_width`). Sekmeler
  sığmazsa önce proje adı “…” ile kısalır (harf ortasından kesilmez), Menülerde ara büyütece döner. Ancak ondan sonra
  sığmayan sekmeler taşma düğmesine gider.
- **Sayılı taşma:** taşma düğmesi ⋯ değil, sayısını söyleyen “+4 ⌄”dür. İpucu hangi sekmeler olduğunu söyler. Açık,
  bağlamsal ve programın kendi sekmesi her zaman görünür (ADR 8005).

### 6. Kurallar katalogdan denetlenir

`scripts/dev/ribbon_rules.py` (`make guard`) her modülün programında, onun işleri ve proje türüyle, şeridin her sekmesini
okur. Bir aracın yöntemlerini çalışırken eklendiği gibi sayar. Denetlenenler:

- 40 komut;
- tek düğmelik grup;
- yarım sütun (her modülde ayrı);
- aynı sekmede aynı ad iki kez;
- bölümsüz uzun liste: 12'den uzun açılır menü, aile ya da köşe listesi en az iki bölüm taşır;
- iki ya da daha az seçenekli açılır menü.

Bağlamsal sekmeler de aynı kurallardadır (40 hariç). Ayrıca `python3 scripts/ui/ribbon.py --check` da `make guard`'dadır.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari | var | Mimari ve Belge ve teslim sekmeleri; ızgara, köşe, sekme satırı ortaktır |
| Harita | var | Ölçme beş gruba indi (Sorgu'da Adres ▾); Plan'ın denetimleri köşede; Ekle'de Harita ve raster |
| Yol | var | Güzergâh, Koridor ve Arazi'nin tek düğmelik grupları birleşti |
| CBS | var | Düzenle, Değiştir; Veri, Yönet; Çıktı'da yayın |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu iş şeridin düzenidir; komut eklenmedi, değişmedi. Kanallar komutları adıyla çağırır, şeridin yerine bakmaz. Yazdır ve PDF pafta şeride girdi; ikisi de önce de kabuğun komutuydu. Modüllerin komut kümesinden yalnız iki tema komutu kabuğa geçti (`catalog/v1/modules.json`); bu ikisi her programda adıyla çalışır. |

## Sınırlar

- **1372 px:** Harita'nın Ekle'si 1372 px'te iki grubu (Tablo, Şablonlar) adlarıyla katlar; 1440 px'te biri katlanır
  (sahibin kuralı). Öbür sekmeler 1372'de en çok bir grubu katlar.
- **Sonraki dilimlerde:**
  - uzun menünün çok sütunlu, aramalı paneli ve son kullanılanlar (G30-45);
  - bölünmüş ve menü düğmesinin ayrımı, ✓ ve yöntem satırı (G30-46);
  - pasif grupların daralması ve ipuçları (G30-47);
  - anahtar görünümü ve ikon ailesi (G30-49).

## Doğrulama

- `make guard`: `ribbon_rules.py` dört modülde yeşil, `ribbon.py --check` yeşil.
- Kit (`kentos-ui --features snapshot --lib ribbon`):
  - dolu sütun kuralı: bir ya da iki artan büyük çizilir;
  - sütun genişliği en geniş düğmenindir;
  - büyük öncü, etiketler göründükçe büyük kalır;
  - küçük bölünmüş düğme kendi yüzü kadardır.
- Masaüstü (`kentos-desktop --lib`, 2 687 sınama yeşil):
  - `ribbon_grid_tests`: dört modülün her sekmesi 1024, 1372 ve 1920 px'te kaydırmasız sığar, geniş pencere dar olandan
    çok katlamaz;
  - `ribbon_tests`: CBS ve CAD sekmeleri 1100 px'te sığar, 1440 px'te en çok bir grup katlanır;
  - `module_tests`: Mimari'nin Gezinme ve sorgu'su; Dış başvuru ve ekler; Harita ve raster; Ölçme'nin beş grubu; Semt
    yalnız Harita'da;
  - `catalog::tests`: Daire'nin yöntemleri ailesinin başında; Adres ara Ölçme › Sorgu'da;
  - `selection_commands`: Seçim süzgeci'nin üç bölümü durum çubuğunda da aynıdır;
  - `ribbon_keys`: Çizgi ailesinin harf ipucu.
- Mimari paketi (`architecture_ribbon_tests`): Mimari sekmesinde en çok 30 düğme; büyük düğmeler Duvar, Oda, Kapı,
  Pencere, Mahal. `kentos-cad` sınamaları yeşil.
- Modül kataloğu yeniden yazıldı (`KENTOS_WRITE_MODULES=1`); CAD manifesti ve `fixtures/shell/v1/ribbon.json` güncel.
- Resimler: `.run/gui-evidence/kullanim-9390/` (her modülün her sekmesi üç genişlikte, `ribbon_grid_tests::screens`);
  genişlik ve katlanma tablosu `ribbon_grid_tests::widths`.
