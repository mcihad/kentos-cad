# ADR 9252: Windows'ta ana iş parçacığının yığını ve ekran yenilenmesini beklemeyen kareler

Tarih: 16 Aralık 2026. Durum: kabul edildi; sahibin gerçek kullanımdaki denemesi açık.

## Sorun

Sahibin Windows makinesindeki ilk release derlemesinde iki kusur görüldü; macOS ve Linux'ta ikisi de yok:

1. `kentos-cad` ve modül programları açılırken yığın taşmasıyla kapanıyordu (`0xC00000FD`), `kentos-launcher` açılıyordu.
2. Fare çizimin üstünde gezerken nişangâh gözle görülür biçimde geriden geliyordu.

## Neden

1. Windows'un bağlayıcısı ana iş parçacığına 1 MB yığın ayırır; macOS ve Linux'ta 8 MB'tır. Programın 2, 4 ve 8 MB yığınlı
   kopyaları açıldı, 1 MB'lık açılmadı.
2. Çizim alanında sistemin imleci gizlidir, nişangâhı program çizer (`marks.rs`). Pencere kareleri `AutoVsync` ile, ekranın
   yenilenmesini bekleyen bir kuyruğa veriyordu. Fare çizimin üstündeyken istenen kare ekranın gösterebildiğinden çoktur:
   kuyruk dolar, her yeni kare sırasını bekler.

## Karar

1. `apps/kentos-cad/build.rs` programı Windows'ta (MSVC) 8 MB yığınla bağlar (`/STACK`).
2. Masaüstü Windows'ta `vsync: false` ile açılır (`launch.rs` `WAITS_FOR_THE_SCREEN`). Sürücü beklemeden göstermeyi
   bilmiyorsa kuyruklu biçime kendiliğinden dönülür. `ICED_PRESENT_MODE=vsync` eski davranışı geri getirir.

macOS ve Linux'un davranışı değişmez. Başlatıcı nişangâh çizmez, değişmedi.

## Ölçüm

Makine: Intel UHD 770 (sürücü 32.0.101.6299), i5-13500, 1920 × 1080, 60 Hz, Windows 10 19045, release derlemesi,
`samples/konut-3-1.kcad`. Fare 600 px/sn hızla 125 Hz'te gezdirildi; ekrandan okunan nişangâhın gerçek imlecin kaç ms
gerisinde olduğu bulundu. Okuma, sistemin birleştiricisinin karesini de içerir. Tablo, düzeltmeden önceki derlemenin iki
koşusudur: “beklemesiz” sütunu `ICED_PRESENT_MODE=no_vsync` iledir.

| Pencere | Fare nerede | Beklemeli, ortanca | Beklemesiz, ortanca |
|---|---|---|---|
| 1440 × 900 | boş alan | 16,4 / 16,5 ms | 16,4 / 16,3 ms |
| 1440 × 900 | çizimin üstü | 56,2 / 63,1 ms | 16,5 / 16,3 ms |
| tam ekran | boş alan | 32,1 / 16,5 ms | 16,3 / 16,2 ms |
| tam ekran | çizimin üstü | 57,2 / 56,0 ms | 16,4 / 16,4 ms |

- **Düzeltilmiş derleme:** ayarsız açılınca çizimin üstünde 16,4 ve 16,3 ms, boş alanda 16,4 ms, tam ekranda çizimin
  üstünde 16,2 ms. Aynı derleme `ICED_PRESENT_MODE=vsync` ile 56,2 ms: farkı yaratan beklemedir.
- **Bedel:** fare çizimin üstünde gezerken ekran kartının 3B kullanımı %38–39'dan %46–48'e çıktı (birer, ikişer okuma);
  işlemci kullanımı değişmedi (yaklaşık 0,2 çekirdek).
- **DirectX 12 ile beklemeli:** 32,7 ms (tek koşu); beklemesizin gerisinde kaldığı için seçilmedi.

## Windows'ta geliştirme

Masaüstünün sınamaları Windows'ta derlenmiyordu, iki bekçi de yolları `\` ile okuduğu için kırmızıydı. Aynı işte düzeltildi:

- Salt okunur dosya standart kitaplığın kendi anahtarıyla yapılır; Python, sistemin başlatıcısıyla (`py -3`) çağrılır
  (`files_testing`). Açık dosyayı silen denetim, sistemin silmeye izin vermediği yerde atlanır.
- `scripts/arch/deps.mjs` ve `scripts/cad/manifest.py` depodaki yolu her sistemde `/` ile yazar. Bağımlılık bekçisi `/`
  ile başlamayan yolu atlıyordu; Windows'ta çalışma alanının crate'leri arasındaki hiçbir bağı görmüyordu.

## Modül ve kanal tablosu

| Modül ya da kanal | Var/yok | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | Dördü aynı program dosyası ve aynı penceredir |
| MCP, Python, eklenti, ajan | yok | Pencerenin ekrana basılmasıdır; komut, veri ya da sonuç değişmez |

## Açık

- NVIDIA ve AMD kartlarda, 60 Hz'ten hızlı ekranda ve büyük çizimde ölçülmedi.
- `window::frames()` ile ilerleyen işler (büyük alım, bağlama, topoloji denetiminin çubuğu) Windows'ta artık ekranın hızıyla
  sınırlı değildir; süreleri ve yükleri ölçülmedi.
