# ADR 9398: Bloğun parçaları kutularıyla aranır: imleç büyük blokların üstünde takılmaz

- **Durum:** kabul edildi (2026-12-01). Kaynak: sahibin bildirimi, 1 Aralık 2026: bloklu bir CAD projesinde imleç blokların
  üstünde gezerken sistem adeta kilitleniyordu. Denendiği dosya: `C BLOK STATİK DÜZELTME.dwg` (74 045 nesne, 3 508 blok
  örneği; depoya girmez).
- **İlgili:** [ADR 0144](0144-blocks.md) (bir blok örneği parçalarıyla seçilir ve kenetlenir), ADR 9234 (yakından uzağa
  arama).

## Bağlam

İmleç her hareket ettiğinde iki sorgu çalışır:

- **Nesne bulma** (`Store::hit`): üstteki nesneyi vurgulamak için.
- **Kenet** (`Store::snap`): araç çalışırken kenet noktası için.

İkisi de kutusu imlece yakın nesneleri aday alır. Bir blok örneği parçalarıyla aranır: aday olan örneğin her parçasına
uzaklık hesaplanır. Yazıda bu yazı tipi ölçüleriyle, taramada halka içi denemesiyle yapılır.

Büyük bir blokta (bir kat planı, bir pafta antedi) imleç örneğin kutusunun içinde kaldıkça bütün parçaları her
harekette yeniden hesaplanıyordu. Parçaları uzakta olsa da aynıydı. `hit` arama kutusunu dört kez büyüttüğü için aynı
parçalar bir harekette dört kez puanlanıyordu.

## Karar

1. **Her parçanın sorgu kutusu saklanır:** blok örneği açılırken (`Expanded.bounds`, `store::query_box`) bir kez.
   Kutu parçanın çizilen kutusudur. Kenetin döndürdüğü merkezler de eklenir: yayın, elipsin ve yaylı kenarların
   merkezi kendi kutularının dışında kalabilir (kapı açılımının menteşesi).
2. **Sorgu yalnız kutusu erişime giren parçaları dener** (`Item::shapes_in`, `Item::snap_shapes_in`):
   - **Nesne bulma** (`score`): imlecin ±1,5 aralık çevresi. Bir kenar ancak kutusu erişimdeyse erişimdedir; imleç bir
     alanın içindeyse o alanın kutusunun da içindedir.
   - **Kenet:** aday noktalar, kesişimler, ağırlık merkezleri ve Paralel'in yönü için imlecin ±aralık çevresi. Kenet
     yalnız iki eksende de aralık içindeki noktayı kabul eder, nokta da parçanın sorgu kutusundadır.
3. **Sonuç değişmez:** aynı nesne bulunur, aynı kenet seçilir. Yalnız uzaktaki parçalar hiç denenmez.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | Geometri deposu ortaktır; bloklu her çizimde imleç böyle arar |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | değişmedi | Sorguların cevabı aynıdır; yalnız hızı değişti |

## Ölçüm

`perf::hover` (yeni tanı sınaması): dosya uygulamanın kendi açma yoluyla açılır, imleç 30 adımlık sabit bir yolda
gezdirilir. Her karenin UI iş parçacığı payı ölçülür. Hata ayıklama derlemesinde, aynı makinede:

| Aşama | Önce: medyan / p95 / en kötü | Sonra |
|---|---|---|
| Bütün görünüm | 2,2 / 63,3 / 63,9 ms | 2,1 / 14,0 / 14,4 ms |
| Yakın görünüm (6×) | 16,9 / 48,3 / 48,7 ms | 3,5 / 10,0 / 12,2 ms |
| Çizgi aracı, kenet açık | 5,2 / 9,8 / 9,8 ms | 2,3 / 2,9 / 3,6 ms |

- **Boş kareler:** imlecin altında hiçbir şey yokken her harekette 41–62 ms süren kareler 2,6–3,5 ms'ye indi.
- **Kalan 10–14 ms'lik kareler:** imlecin yeni bir bloğa girdiği karelerdir. Örneğin vurgusu o anda bütün parçalarıyla
  kurulur, ama yalnız vurgulanan nesne değiştiğinde.
- **Yayın derlemesi:** bu sayılar orada daha küçüktür; ölçülmedi.

## Sınırlar

- **Doğrusal tarama:** büyük bir örneğin parçaları hâlâ tek tek gezilir, ama yalnız kutu denemesiyle (birkaç
  karşılaştırma). Yüz binlerce parçalık bir blokta bir parça dizini (R ağacı) gerekebilir.
- **Kapsam dışı:** pencere ile seçim ve çit seçimi her parçayı dener. İmleç hareketinde değil, sürükleme bitince
  çalışırlar.

## Doğrulama

- Geometri çekirdeği:
  - `store::inserts::a_large_blocks_pieces_are_found_by_their_boxes`: 400 parçalık blokta yakındaki tek parça
    denenir; parçaya tık örneği bulur, kutunun boş yerine tık bir şey bulmaz; kenet parçanın ucuna oturur;
  - bütünleşik kenet durumları (iç içe kapının menteşesi, yaylı kenarın merkezi) dahil 1 192 sınamanın hepsi geçer.
- Etkileşim (1 130), masaüstü (2 698), dört modül paketi yeşil.
