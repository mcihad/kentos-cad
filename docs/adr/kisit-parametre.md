# Kısıtlar ve parametreler

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

- Kısıt kalıcı kimlikli bir kuraldır; nesnenin parçasını (uç, köşe, kenar, merkez) kalıcı kimlikle anar. On beş kural
  vardır. En çok 10 000 kısıt ve 10 000 parametre. (0334)
- `cad.constraints.edit` tek adımda yazar; `cad.constraints.query` durumu, serbestliği ve çelişkiyi verir. Ayrı bir teşhis
  motoru yoktur. (0335, 0828)
- Parametreler uzunluk, açı ya da sayıdır ve ifadeyle hesaplanır; başkasının okuduğu parametre silinmez. (0336)
- Düzenleme çözümü tutarsa öbür nesneler aynı adımda yazılır; tutmazsa hiçbir şey yazılmaz. Buda, Patlat, Böl gibi kesen
  komutlar çözmez. (0337)
- Sabit kısıtı yerini yazmadan önceki hâlinden alır; kilitli katmandaki nesne yerinde tutulur. (0337)
- Kısıt işaretleri gizlenebilir; başarıdan sonra işaret aynı noktada kalır ve kart kısıtın birimini yazar. (0338, 0830,
  0836)
- İşaretler çakışmaz: en yakın boş sıraya yerleşir, yer yoksa üst üste çizilmez. (0843)
- Araç bir noktayı geçici tutar; kalıcı teşhis o tutuş olmadan okunur. Kalıcı olarak gereksiz bağ reddedilir. (0834)
- Elipsin merkezi ve uçları gerçek elips üzerinde kısıtlanır, elips segmente dönmez; tam elipste sürüklenen eksen açık
  hedeftir. (0829, 0842)
- Elipsin kendi merkez–uç ışınında Yatay ve Düşey ekseni çökertmez. (0831)
- Tam elipsin bağlı noktası eksen düzenlenince korunur. (0841)
- Elips ucu sürüklenirken yalnız istenen nokta tutulur; engelleyen kalıcı bağ adıyla söylenir. (0835)
- Açık, uçlarından bağlı NURBS'ün iki ucu kısıtlanır; uç değişince eski geçiş noktaları geçersizdir. (0832)
- Bloğun yerleştirme noktası kısıtlanır; dönüşü, ölçeği ve değerleri değişmez. (0833)
- Çoklu çizginin yaylı kenarı yarıçap ve çapla kısıtlanır; iki köşesi de sabitse sınırın altındaki değer anlaşılır iletiyle
  reddedilir. (0837, 0839)
- Saklanan büyük koordinatın yuvarlanması yalnız bütün bilinmeyenler tutulduğunda ayrıca denetlenir; çözüm toleransı
  büyütülmez. (0838)
- Parametrede uzunluk ve açı boyutları denetlenir; çıplak sayı hedefin birimini alır. Eski ifadeler korunur. (0840)
