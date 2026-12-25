# Mimari: kesit, görünüş, 3B ve IFC

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Kesit ve görünüş

- Kesit, planda çizilen kesit işaretinden üretilir; plan değişince eskidiği söylenir. (8042)
- Görünüş aynı modelden üretilir. (8043)
- Kesit, düzlem ile nesnelerin prizmatik modellerinin kesişimidir; işaretin derinliği arkada görüneni belirler. (0347)
- Eğri elemanın gövdesi gerçek yaydır ve kapalı katıdır. (8071)

## IFC yazma

- IFC ile ilgili her şey `kentos-ifc`'tedir: yazma, okuma, sınıf, ad, özellik seti, denetim. Dışa aktarım IFC 4.3'tür.
  (8047)
- Sınıf ve ad EK-5'ten, özellikler EK-6'dan gelir. (8047)
- Zorunlu alanlar yazılır: saha ("Parsel", alanı parselin alanı), kat kotu ve yükseklikleri (inşaat döşemesinden),
  gerçek kuzey. (8076 §2)
- GlobalId kalıcıdır; türetilen parçanınki rolünden ve sahibinden hesaplanır. (8117)
- Duvar stili `IfcWallType`, eleman tipi kendi sınıfının IFC tipidir. (8105, 8106)
- Eleman tipleri `cad.elementtypes.edit` ile yazılır; tipi izleyen eleman kendi değerini tuttuğu alanı istisna olarak
  söyler. (8106 §2)
- Çok kata uzanan eleman katlara başvuruyla bağlanır. (8168)
- Kompartıman üyeleriyle bir `IfcZone`'dur; emsal alanları da zondur. (8088, 8123)

## IFC okuma ve denetim

- Okuma ve üçgenleme motoru IFClite'ın Rust çekirdeğidir: yalnız `kentos-ifc`'nin içinde, isteğe bağlı özellik
  arkasında ve sabit sürümle. (8061 §1)
- Üçgen ağ gösterimdir; ölçünün, alanın ve hacmin kaynağı değildir. (8061 §1)
- EK-9 formunun cevapları yazılmış dosyadan okunur: ölçen Rust, karar veren Python'dur; IDS katalogdan üretilir. (8074
  §2, 8116, 8133)
- Müellifin cevapları çizimdedir (`settings.arch.formAnswers`, `cad.form.answer`). (8077, 8114)
- BIM paketi PDF/A yayınının isteğe bağlı bölümüdür; yazılan dosya diskten geri okunup denetlenir, sonra yayınlanır.
  (8075 §2)
- Altlık model salt okunurdur. İki koordinat sistemi farklıysa ya da dosyada harita dönüşümü yoksa reddedilir; sessiz
  dönüşüm yapılmaz. (8101 §2)
- Altlık planda etkin katın kesme yüksekliğinde kesilir, 3B'de gövdesiyle görünür. (8101 §2)
- Altlık denetimi katları, aksları, aynı yerde duran ve çakışan elemanları karşılaştırır. (8102 §2)
- İki revizyon karşılaştırılır; BCF 3.0 yazılır, 2.0, 2.1 ve 3.0 okunur. (8103)

## 3B görünüm

- 3B sahne çekirdeği (`kentos-scene3d`) GPU, pencere ve dosya bilmez; çizicisi de arayüz kütüphanesini bilmez. (0910)
- 3B görünüm IFC dışa aktarımının modelidir; ikinci bir model motoru yoktur ve renk sınıfa göredir. (8067)
- Model, dışa aktarımın o an yazacağı dosyadan, ayrı iş parçacığında ve canlı kurulur; yeniden kurulunca kamera, ağaç
  ve kesit yerinde kalır. (8115, 8119 §3)
- Planda seçilen nesne görüntüleyicide, görüntüleyicide seçilen planda seçilir. (8119 §3)
- Görüntüleyici KentOS'un kendi kodudur, uygulamaya dar bir yüzle bağlıdır. (8061 §1)
- Görüntüleyici yerleşimi, araması ve özellikleriyle bir penceredir; model `cad.ifc.inspect` ile de incelenir. (8073,
  8118)
- 3B pencereler her zaman ayrı işletim sistemi penceresindedir; bütün pencereler tek durumu ve tek `App::update`'i
  paylaşır. (8060, 8122)
- Çizim kalitesi üç düzeydir (`graphics.scene3dQuality`). (8120)
- Kesit düzlemi kapalı ve saydam olmayan gövdenin kesit yüzünü doldurur; tutamağıyla sürüklenir, bir yüzden de
  kurulur. (8073, 8131, 8132)
- Ölçme kaynağın f64 koordinatlarıyla yapılır; köşeye yakalanan nokta dosyadaki köşedir. (8121 §3)
- Kesit ve ölçme görünümdür: komut değildir, çizimi değiştirmez. (8121, 8132)
