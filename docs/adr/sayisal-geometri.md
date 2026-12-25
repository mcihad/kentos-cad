# Sayısal temel ve geometri

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Tanımlar ve toleranslar [sayısal
politika](../specs/numeric-policy.md) belgesindedir.

## Kesin değer ve politika

- Kesin değer ondalık metin (`DecimalString`) ya da kesir (`ShareValue`) olarak taşınır; f64'ten geçmez. (0004)
- Yuvarlama yalnız adlı ve sürümlü `NumericPolicy` ile yapılır; kabul edilmeyen metin yuvarlanıp alınmaz. (0004)
- Hisse tam kesirdir; dağıtım artığı bilinen bir kuralla verilir ve toplam korunur. (0004)

## Çekirdek

- Hesap tek yerdedir: saf Rust çekirdeği. Kullanıcı girdisinde panik yoktur; hata Türkçe iletiyle döner. (0008)
- Alanın ağırlık merkezi ilk köşeye göre hesaplanır; mutlak koordinatla çarpım büyük koordinatta basamak yitirir.
  (0122)
- Bindirme işlemlerinin başvurusu bağımsızdır: düz kenarlarda GEOS, yaylarda mpmath. (0500 §2)
- Dolgu alanını boşluksuz doldurur: köprülü, değen delikli ve kesişen halkalı sınırda da. (9228)
- Elipsin çizilen konturunun noktaları sabit bir toplama sırasıyla hesaplanır; saklanan yanıtlar oynamaz. (1123 §2)

## Sayısal temel: `kentos-num`

- İşlevlerin anlamı yazılı kuraldır; JavaScript'ten taşınan sayı davranışı kalkar. Yuvarlamanın adı kullanım yerinde
  yazılır. (9403 §1)
- Aşkın işlevler ve `hypot` her girdide en yakın çift duyarlıklı sayıyı verir; sonuç her platformda aynıdır. (9403 §2)
- `pxfm` yalnız `kentos-num`'un bağımlılığıdır ve sürümü sabittir; yenisi ancak bit bit sınama geçerse alınır. (9403
  §3)
- `kentos-num` bütün crate'lerin altındadır; platform matematiği hesap crate'lerinde yasaktır ve bekçi sayar. (9403
  §4)
- Bağımsız başvurudan gelen örnek ile ürünün saklanan çıktısı ayrıdır; ikincisi yalnız fark ölçülüp raporlanarak
  yenilenir. (9403 §5)
- `hypot` KentOS'un kendi kodudur: kanıtlayamadığı yuvarlamada tam sayı aritmetiğiyle karar verir. (9403 §2, 9403 §6)
- Girdisinin son basamağına dayanan sonuç kusurdur: kaynağında düzeltilir, tolerans büyütülmez. (9403 §7)
- Sayılar `f64::total_cmp` ile sıralanır; NaN'ın ve −0'ın yeri bellidir. (9403 §8)
- Tolerans adıyla yazılır (`kentos_num::tol`); yeni kod çıplak tolerans sayısı taşımaz. (9403 §9)

## Lineer cebir: `kentos-linalg`

- Vektör, matris ve çözücü tek crate'tedir ve yalnız `kentos-num`'a bağlıdır. (9406 §1)
- Tekillik ve sıfır uzunluk kuralları adlıdır; uzunluk `hypot` ve `hypot3`'tür. (9406 §2)
- Bir kopya ortak koda taşınırken davranış ölçülür: işlem sırası aynıysa göç bit bit aynıdır, değilse fark yazılır.
  (9406 §3)
- Yerel vektör yardımcısı, `Vec<Vec<f64>>` matris ve kökle yazılan uzunluk eklenmez; bekçinin tabanı yalnız azalır.
  (9406 §4)
- Doğruluk düzeltmesi ayrı commit'tir ve önce kırmızı olan bir sınamayla gelir. (9406 §5)

## XY ve XYZ

- Nesne ya XY ya XYZ'dir; bu nesnenin özelliğidir. "Kot" alanın sözcüğüdür, motorunki Z'dir. (9407 §1)
- Çekirdek köşe Z'lerini `Coords` ile tutar; mimari elemanın Z'si kat kotlarından türetilir. (9407 §2)
- Her işlemin Z kuralı vardır: köşe kendi Z'sini korur, kenarın üstündeki yeni köşe kenarın oradaki Z'sini alır. (9407
  §3)
- XY ile XYZ birleşince komut sorar: `work` çalışma kotunu verir, `drop` Z'siz yazar ve `elevation_lost` der; seçim
  yoksa `mixed_dimensions` ile reddeder. (9407 §4)
- Sözleşmede nokta `{x, y, z?}`'dir. Düzlem türlerinin ve eğrilerin Z'si `.kcad`'de `kentos.xyz` zorunlu uzantısıyla
  yazılır. (9407 §5)
- Eski dosyanın eksik kotu olduğu gibi açılır ve saklanır; değer uydurulmaz. Z'ye dayanan iş `missing_z` der. (9407
  §6)
- 3B uzunluk köşe köşe `hypot3` iledir. Taşı, Döndür, Aynala ve Ölçekle Z'yi değiştirmez; Taşı isteğe bağlı `dz` alır.
  (9407 §7)

### Sonradan verilen kararlar (kodda "karar N")

- Koordinatın üçüncü ekseni arayüzde de "Z"dir; Mimari'de sıra X, Y, Z'dir. (9407 karar 1, 9407 karar 36)
- Ölçü (M) `Coords`'a girmez. (9407 karar 2)
- Ayrı 3B ölçek komutu yoktur; Ölçekle Z'yi ölçeklemez. (9407 karar 3)
- Nokta ve çizgi Z'lerini kendi alanlarında taşır (`z`, `za`, `zb`). (9407 karar 4)
- Düzlem türlerinin Z'si sözleşme ve `.kcad` uzantısıyla birlikte geldi. (9407 karar 5)
- Sözleşmenin `zs`'i sınırda bir kez okunur; sayısı tutmayan yol XY'dir. (9407 karar 6)
- Ötele'nin kopyasında her köşe, yapıldığı kaynak köşenin Z'sini alır. (9407 karar 7)
- Orta tutamacın köşesi kenarın üstündeyse kenarın Z'sini alır, dışındaysa Z'siz kalır. (9407 karar 8)
- Birleştir yalnız uzayda düz zinciri çizgiye indirir; kotta kırılan zincir çoklu çizgi kalır. (9407 karar 9)
- Sürdür'ün ve Biçim değiştir'in çizdiği noktaya komşudan Z verilmez. (9407 karar 10)
- Z'siz gelen geometri düzlemdedir; sonradan Z yapıştırılmaz. (9407 karar 11)
- Z'li ve Z'siz köşe bir nesnede birleşirken komut sorar (`mixedDimensions`). (9407 karar 12)
- Yol boyunca doldur, Kot ver'in biçimidir: eksik köşe iki yanındaki Z'den yol uzunluğuyla değer alır; eğride de.
  (9407 karar 13, 9407 karar 22)
- Çizim denetimi eksik kotu `missing_z` uyarısıyla listeler. (9407 karar 14)
- Z'ye dayanan iş eksik kotlu kaynağı bırakır ve söyler; sıfır yazacak olan reddeder. (9407 karar 15)
- Bir nokta listesinde ya her nokta `z` yazar ya hiçbiri; karışık liste `invalid_input`'tur. (9407 karar 16)
- Kartın yanıtı soran aracın işini bitirir; Z'siz nesne bağlı noktanın Z'sini almaz. (9407 karar 17)
- Daire, yay, elips, yazı, tarama, blok, kılavuz, tablo ve resim tek bir düzlem Z'si taşır; Z noktanın değil
  nesnenindir. (9407 karar 18)
- İşlemin koyduğu nesne kaynağın o yerdeki Z'sindedir. (9407 karar 19)
- Kot ver düzlem türlerine ve eğrilere de çalışır; ölçü, yardımcı çizgi ve yapı öğesi kot almaz. (9407 karar 20)
- Spline ve NURBS Z'yi boyunca taşır; planı Z'yle değişmez. Kesilen, ötelenen, bükülen ve düzenlenen eğri Z'sini
  korur. (9407 karar 21, 9407 karar 23, 9407 karar 25)
- Tek kotlu eğrinin Z'si son basamağında oynamaz. (9407 karar 24)
- Patlatılan ölçünün parçaları, noktalarının paylaştığı Z'dedir. (9407 karar 26)
- Birim ölçeği her Z'yi ölçekler: birim değişince Z de uzunluktur. (9407 karar 27)
- Koordinat dönüşümünde Z, düşey datum aynıysa geçer, değişiyorsa sorulur; dışa aktarımda hedefin kotu esastır. (9407
  karar 32, 9407 karar 33)
- 3B uzunluk tek yuvarlamayla hesaplanır. (9407 karar 34)
- Yeni nesnenin Z'si "Z ile çiz" seçimindendir; Mimari'de türetilir. (9407 karar 35)
- Plan dışı küçük açıklar, ilgili işe dokunuldukça yapılır. (9407 karar 37)
- Düşey kenar yinelenen köşe değildir. (9407 karar 39)
- DXF ve DWG alımının planı ve doğrulaması, çalıştırmanın yapacağı dönüşümü ve soruyu da koşar. (9407 karar 45)
- Yazılan noktanın üçüncü sayısı Z'dir. (9407 karar 46)
- Şekiller Z ile çiz'i ilk noktadan önce sunar. (9407 karar 47)
- İzlenen köşe çizginin Z'sini alır. (9407 karar 48)
- Z ile çiz kişinin ayarıdır ve saklanır. (9407 karar 49)
- Çakışma ve Topoloji Z'li alanda da çalışır; kurulan köşe komşu kenarın Z'sini alır. (9407 karar 50)
- Kırpılan bloğun çerçevesi bloğun düzlemindedir. (9407 karar 52)
- Noktanın parçaya uzaklığı ve eğrinin örneklenmesi tek işlevdir. (9407 karar 53)
- İleti yerini adıyla anar: noktada "köşe" denmez. (9407 karar 54)
- Karar 28–31, 38, 40–44 ve 51 veri tabloları, sunucu ve işlem araçları içindi; konularıyla birlikte kalktı.
