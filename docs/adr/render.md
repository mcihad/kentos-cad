# Render

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Yapı

- Çizici (`kentos-render-wgpu`) arayüz kütüphanesini ve pencereyi bilmez; aygıt, kuyruk ve kare arayüzle ortaktır.
  (0019)
- Hedef mimari: çizim alanı arayüzden bağımsız tuvaldir; kamera ve seçim olayı bütün arayüzü yeniden kurmaz. (9200)
- Canlı kamera ve jestler tuvaldedir; görünüm 150 ms durunca uygulamaya bir kez söylenir. (9205 §3)
- Aracın önizlemesi canlı kamerayla her karede çizilir; gezinme kartları görünüm durana kadar gizlidir. (9251 §3)
- Görünüm kımıldayınca gezinme vurgusu ve kartı gider. (9204 §3)
- Seçim yalnız nesnenin katmanında sayılır; vurgu GPU'dadır, büyük seçimde çekirdeklere bölünür. (9206 §3, 0123)
- Çizim alanının katmanları ve ekran işaretleri de çizicidedir. (9214 §2)

## Kalite

- Kalite hıza feda edilmez: ekran her uzaklıkta her kenarı çizer, hareket ederken örnek sayısı düşmez. (9222 §2)
- Her önbellek, baştan çizilenin aynı resmini verir; denetçi ve altın görüntüler bunu sınar. (9202, 9222 §2, 9224,
  9225)
- Ekranın eğrisi bir dünya toleransına yuvarlanır ve 72 kirişten azıyla çizilmez. (9223 §2)
- Derin görünümde yollar görünüm kutusunda bölünür; NURBS ve spline orada toleransla çizilir. (9220, 9233)
- Blok tanımının eğrisi en büyük yerleştirmesine göre yuvarlaktır. (9232)
- Çizginin parçası ve köşesi bir kez boyanır; yarı saydam çizgide düğüm olmaz. (9226, 9242)
- Çizgi ekranda en az bir pikseldir; ucu ve kesiği yanı gibi yumuşar. (9226, 9249)
- Yere ölçülü SVG simgesi, desen işareti, yazı işareti ve glif büyüyünce dış hattından çizilir. (9208, 9239, 9240,
  9245)
- Çizim yazıları GPU'da tek kanallı SDF atlasından çizilir; yerleşim CPU'dadır. (9212 §3)
- Model ekranında kâğıt kaleminin kalınlığı tutulur; yere ölçülen genişlik dünyayla büyür. (0793)
- Bir çizgi boyunca işaret sınırı 1 000 000'dur; sınırı aşanlar sayılır ve söylenir. (9238 §2)
- Aynı koordinat bütün çizim yollarında aynı piksele düşer; konumun düşük parçası korunur. (0673, 0878)
- "Tümünü göster" çizimin geri kalanından çok uzaktaki nesneleri saymaz ve söyler. (9203)

## Hız

- Çizimin resmi tutulur; kaydırırken taşınır, tekerlekte ölçeklenir, durunca bütün çizilir. (0120, 1067, 1068)
- Büyük katman parçalara bölünür; düzenleme yalnız nesnenin parçasını yeniden kurar. (0121, 0742)
- Uzak koordinat karoların kendi orijinine göre yazılır. (0157)
- Blok tanımından bir kez çizilir, yerleştirmeler örneklenir. (1063)
- Yalnız ekranda, uzun çizgi uzakta ekran toleransında sadeleşir; birkaç pikseli geçmeyen blok, çizgilerini saran
  kutuyla çizilir. (1064, 1065)
- Toplu çizim görünümün değdiği gözlerden çizilir; işaretlerin ve yerleştirmelerin sırası korunur. (9241, 9243, 9244)
- Uzun çizgi ve işaret koşusu tek örnekli çizilip bindirilir; resim aynı kalır. (9246 §2)
- Çizginin dörtgeni 0,75 px payla, tek örnekli görünümde daha dar çizilir. (9247, 9250)
- Yazı katmanı nesne nesne kurulur; bir nesnenin yazısı başkasınınkini itmez. (0786)
- Deponun kendiliğinden yeniden çizdiği nesne de değişmiş sayılır; düzenleme hemen görünür. (9221 §2)
- İsabet en yakından aranır. (9234 §2)
- Büyük çizimin akıcılığı sabit tohumlu veri setiyle ve gerçek dosyalarla ölçülür. (1062, 1066, 9201 §2)
