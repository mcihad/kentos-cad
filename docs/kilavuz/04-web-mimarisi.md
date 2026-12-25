# KentOS CAD kılavuzu — §4 Program davranışı

> [CLAUDE.md](../../CLAUDE.md)'nin 4. bölümüdür. Koddaki “CLAUDE.md §4.N” atıfları bu dosyayı gösterir. Kaldırılan web uygulamasının mimarisi
anlatılmaz; aşağıda yalnız masaüstünün de uyduğu davranış vardır.

### 4.4 Durum kapsamları

| Kapsam | Sahip ve kalıcılık |
|---|---|
| Proje verisi ve ayarı | belge; proje dosyası |
| Kullanıcı tercihi | tipli ayarlar, `ayarlar.json` |
| Cihaz | grafik (`graphics.*`: MSAA, HiDPI); başka cihaza taşınmaz. Kalite ayarları yalnız çizim alanını düşürür; arayüz, kaplamalar ve önizlemeler her zaman tam kalitededir |
| Yerleşim | panel ve şerit düzeni, `yerlesim.json` |
| Oturum | seçim, etkin araç, pano; proje verisi değildir |

Çözüm sırası varsayılan → kullanıcı → cihaz → oturumdur; proje ayarı yalnız projeden gelir; kurum politikası üst sınırdır
(ADR 0023). Proje varsayılanını değiştirmek açık projenin değerini değiştirmez. Ayar pencereleri taslakla çalışır,
Kaydet'te uygular. Aynı ayar hem proje hem uygulama penceresinde çoğaltılmaz.

### 4.5 Komutlar

Menü, şerit, kısayol ve komut satırı aynı komut kimliğini çağırır. Henüz olmayan özellik açıkça belirtilir; sessiz, iş
yapmayan düğme konmaz. Komutun adı ve ikonu `catalog/v1/desktop.json`'dadır. Ürün komutları ayrı düzeydir (ADR 0013,
0022): girdi örtük arayüz durumunu okumaz (CMD-07), sonuç `CommandResult`'tır.

### 4.6 Klavye ve odak

Türkçe Q ve F klavye korunur. Metin alanlarında yalnız izinli kısayollar çalışır; pencerenin tuşları uygulamaya sızmaz.
Etkin aracın seçenekleri ilgili harflerde önceliklidir; Enter ve Boşluk odaktaki kontrolün kendi anlamını korur.
Koordinat yazmaya başlamak komut girişini açar.

### 4.7 Araçlar

Akış, istem ve önizleme araç oturumunda (`kentos_interaction`, ADR 0021), hesap ortak Rust'tadır. Enter onaylar, Esc
iptal eder; iptal taslağı kalıcı geometriye dönüştürmez. Kenet tıklamada yeniden hesaplanır; eski fare hareketinin
sonucuna güvenilmez. Araçlar `fixtures/interaction/v1` izlerini ve `fixtures/point-input/v1` dilbilgisini geçer. Araç
kamerayı kendisi değiştirmez, `ViewChange` ister. Pano oturumundur; kesme `cad.entities.delete`, yapıştırma
`cad.entities.create` ile yazar (ADR 0056, 0074).

### 4.8 Belge ve kayıt

`kentos_domain::Document`'in işlemi tek değiştirme yoludur. Hata geri alır; iç içe işlem ara kayıttır; çoklu düzenleme
tek geri alma adımıdır. Katman ve grup eklemek ve silmek de geri alınır (ADR 0072, 0076).

- Kaydedildi işareti yalnız gerçekten kaydedilen sürümü temizler; kaydetme sürerken yapılan değişiklik kirli kalır.
- Yazılan baytlar geri okunup doğrulanmadan dosyaya yazılmaz. v1 JSON okunur, üzerine yazılmaz.
- Aday belge doğrulanmadan açık çizimin yerine geçmez; açılış aşamalı ve durdurulabilirdir (ADR 0030).
- Kurtarma kopyası hiçbir `.kcad` dosyasının içinde ya da yanında değildir.
- Her nesnenin kalıcı `uid`'i vardır (ADR 0014): düzenleme ve geri alma korur, dosya yazar.

### 4.9 Çizim hattı

- CPU koordinatı f64'tür; GPU'ya yerel orijine göre float32 fark gider (ADR 0157). Mutlak büyük koordinat GPU'ya
  yüklenmez.
- Yalnız kirli katman güncellenir; seçim ve üzerine gelme ayrı sahne parçalarıdır (ADR 0029).
- Çizim alanı resmini tutar ve yalnız gösterdiği değişince yeniden çizilir (ADR 0120).
- Çizici kaynak geometriyi yuvarlamaz ve belgeyi değiştirmez.
