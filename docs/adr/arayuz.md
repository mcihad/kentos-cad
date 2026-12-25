# Arayüz

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Ölçü ve görünüş kuralları
[DESIGN.md](../../DESIGN.md) belgesindedir.

## Kabuk ve ayarlar

- Tek kabuk şerittir: menü çubuğu, araç çubuğu ve kayan araç kutusu yoktur. (0155 §1)
- Bileşenler KentOS UI'dadır (`crates/ui`); uygulama onları kullanır, kendi kopyasını yazmaz. (0016)
- Komutun adı, ikonu ve yeri katalogdan gelir; kabuk komutları oradan okur. (0017, 0054)
- Ayar tiplidir. Sıra varsayılan, kullanıcı, cihaz, oturumdur; en özel katmanın geçerli değeri istenen değerdir.
  (0023)
- Yerleşim `yerlesim.json`'da saklanır; okunmayan alan varsayılanını alır, yazma son değişiklikten 250 ms sonradır.
  (0115)
- Proje son görünümünde açılır; görünüm bu bilgisayarda yeri başına saklanır. (0886 §5)
- Yeni proje ve proje ayarları taslak üzerinde çalışır. (0049)
- Uygulama menüsü, Başlangıç ve son dosyalar tek menüdedir; büyük yazıda menü kayar ve pencereye sığar. (0050, 0697)
- Tema, vurgu, yazı tipi, yazı boyu, köşe ve gölge ayardır; seçiciler örneğini gösterir. (0126, 0127, 0128, 0129)
- F4 ve F2 panelleri, tam ekran görünümü değiştirir; ikinci basış önceki düzeni geri koyar. (0058)
- Aç önce dosyayı sorar, sonra ekrandaki kaydedilmemiş değişikliği. (9347 §2)
- Önkoşulu eksik dosya eylemi kapalıdır ve nedenini söyler. (9342 §1)
- Seçime sığdır ve Katmana sığdır görünüm komutudur; görünüm ölçeği çizim ölçeğinden ayrı söylenir. (9343 §2)
- Bölünmüş görünümde her görünüm kendi ölçeğini yazar; bağ yok, merkez ya da ikisi birden seçilir. Görünüm ayarı
  çizimi değiştirmez. (0576)
- Kaydırmalı karşılaştırma iki görünümledir; üç ya da dört görünümde kapalıdır. (9337 §1)

## Şerit

- Bir komut ana sekmelerde bir kez geçer; Giriş en sık işleri taşır, uzman sekme tam takımı taşır. (0622 §3)
- Düğme yazılıdır: ikon ve ad birlikte görünür. (0622 §3)
- Seçim, türüne göre bağlamsal sekme açar; seçimin sayısını ve komutlarını da orası taşır. (0622 §4, 0089)
- Mimari'nin iki sekmesi vardır: Mimari (Duvar, Yerleştir, Mahal ve donatı, Düzenle, Proje) ve Belge ve teslim. (0658,
  9390)
- Ana araçlar en son küçülür; düğme kendi adı kadar yer tutar. (9300 §3)
- Grup büyük düğmelerden ve üçlü dolu küçük sütunlardan oluşur; tek düğmelik grup yoktur. (9390 §1)
- Seyrek araçlar grubun köşesindeki "Diğer ▾" panelindedir; bir komuta en çok iki tıkla ulaşılır. (9368, 9391, 9395)
- Bölünmüş düğmenin yüzü ailenin adını taşır, seçilen yol altında yazılır; yalnız menü açan düğmenin çizgisi yoktur.
  (9392, 9364 §3)
- Pasif düğme nedenini ve çaresini söyler; bütünüyle pasif grup katlanır. (9393)
- İkonlar tek ailedir: ızgarası, çizgi ağırlığı ve tam piksele oturması ölçülür. (9394, 8016)
- 12'den çok komutu olan menü uzundur; başında kendi araması durur. (9391)
- Dar pencerede sığmayan sekmeler "⋯" menüsündedir; açık sekme ve bağlam sekmeleri kalır. (8005)
- Hızlı erişim çubuğuna komut eklenir ve çıkarılır; şeridin sağ tık menüsü bunu yapar. (0117)
- F6 ya da tek başına Alt harf ipuçlarını açar; daraltılmış şerit çizimin üstünde açılır, çizim oynamaz. (0118)
- "Komut ara" önce takma ada, sonra ada göre sıralar ve komutun yerini gösterir. (0077)
- Şeridin ve ayar penceresinin aynı seçeneği aynı adı taşır. (9368)
- Görünüm sekmesi tema, zemin ve yazı seçimlerini taşır. (0051, 0064)

## Çizim alanı ve komut satırı

- Kısa sağ tık Enter'dır; 300 ms basılı tutmak komut menüsünü, Shift ile sağ tık tek seferlik keneti açar. (0059)
- Tek seferlik kenet seçildiği komut sürdükçe geçerlidir ve sonraki tıkta düşer. (0059)
- İstemin Enter seçeneği o aşamada ne yapacağını söyler. (0812)
- Aşama metni ve varsayılan değer okunur kalır; sığmayan seçenek Diğer menüsüne girer, kısalan açıklama ipucunda
  okunur. (0813)
- Değer beklenirken sahneye tıklama belgeye yazmaz ve aşamayı bırakmaz. (0814)
- İmleç işaretleri: komutta artı ya da seçme kutusu. Kuzey oku ve ölçek çubuğu çizimin üstündedir. (0110)
- Izgara (F7) yuvarlak dünya değerlerine oturur. (0080)
- Bilgi kartı ve ipucu çizimden taşmaz; uzun metin kendi genişliğinde kayar. (0082)
- Basış, bırakış ve tekerin yeri aynı olay teslimindeki son hareketin konumundan gelir. (0664)
- Kısayol tuşu metin kutusuna harf yazmaz; komut satırı ve hücre odaktayken de komut çalışır. (0683, 1086)
- macOS'ta ⌫, seçim varken ve komut sürmüyorken Sil'dir. (9364 §2)
- Günlük alt paneldedir: satırda saat, düzey ve ileti vardır; son ileti durum çubuğundadır. (0114)
- Ayrıntısı bilinmeyen bir değişiklik geçmişte "Çizim güncellendi" diye görünür. (0854)

## Öznitelikler ve katman paneli

- Öznitelikler ürün komutlarıyla yazar (`cad.entities.set`); kilitli nesne düzenlenmez. (0063, 0066)
- Değişmeyen nesne yazılmaz; değer alınmazsa gösterilene döner. (0063, 0066)
- Panel iki kısımdır: değişenler üstte, salt okunanlar altta Bilgiler'dedir. (9254)
- Yapı elemanının kendi alanları önce gelir. (8005)
- Alt panelin Arama sekmesi nesnenin adında, yazısında, blok adında ve özniteliklerinde arar; Türkçe büyük küçük harf
  katlanır, `*` kalıptır. Satıra tıklamak nesneyi seçer ve ona yakınlaşır; yazılan koordinata gider. (0178 §1–§6)
- Uzunluk alanı birim ekini okur (`40 cm`); ölçü kesilmeden okunur. (0675, 0677)
- Satır bir birimdir: hücre değer sütununu doldurur, kısalan metin "…" ile biter ve ipucunda tamamı okunur. (0747,
  0748)
- Araç başlayınca panel kendi ayarlarının başına gelir. (0686)
- Yeni nesnenin rengi, çizgi tipi ve kalınlığı şeritten seçilir ve girdiye açıkça yazılır. (0089)
- Katman ağacı aranır (Türkçe harf kuralıyla) ve klavyeyle gezilir. (0075)

## Pencere ve bileşen

- Pencere boyutlandırılır, tam ekran olur ve boyunu hatırlar; hiçbir boyda ve yazı boyunda taşmaz. (0746, 0749)
- Uzun gövde kayar, başlık ve eylemler yerinde kalır. (0698)
- Girdi ve eylem düğmesi tek yüksekliktedir (`metrics::CONTROL`, 28); 22'lik boy yalnız satır içi düğmenindir. (0804
  §1)
- Tablo kitin veri tablosudur: başlık bandı, satır çizgisi, bitişik hücre, sürüklenen sütun. (0805, 0938)
- Sekme daralmaz; sığmayan şerit kayar ve liste sunar. (0806)
- Tab ve Shift+Tab açık pencerenin içinde gezer; form öğeleri klavyeyle çalışır. (0400)
- Çizim alanlı pencere `Picture` görüntüleyicisini kullanır: yakınlaştırma yeniden üretmedir, resim kaydedilir. (0937)
- Yazılan her harf kendi karesinde çizilir. (0976)
- Kaydedilmemiş değişikliği olan düzenleyici sorarak kapanır: kaydetmeden kapat, vazgeç, kaydet ve kapat. (8006)
- Hakkında penceresi modülün adını, logosunu ve sürümünü gösterir; ikon ve logo tek kaynaktandır. (0819)
- Yaklaşık alınacak nesneler birincil düğmenin basışıyla kabul edilir; pasif düğme nedenini yanında söyler. (9405)
- Kullanıcının okuduğu metinde başka uygulama adı ve ADR atfı yoktur; bekçi sınaması denetler. (9304)
