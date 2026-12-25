# Ürün komutları ve ortak protokol

Çizimi değiştiren her iş tipli, sürümlü bir ürün komutudur. Arayüz, Python, MCP, ajan ve eklenti aynı komutu çağırır.
Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Komut ve katalog

- İki düzey vardır: arayüz komutu (düğme, tuş) ve ürün komutu (`alan.nesne.eylem`, başsız çalışabilir). Otomasyon yalnız
  ürün komutlarını görür. (0013)
- Girdi ve çıktı Rust tipidir, şeması ondan üretilir; katalog elle düzenlenmez. (0013)
- Türler ve katalog `kentos-commands`'tadır, verinin modeli `kentos-contracts`'ta; yeni komut `kentos-commands`'a
  yazılır. (0540)
- Katalog dosyası şemaların ortak `$defs`'ini bir kez yazar (sürüm 2); bellekteki katalog her şemayı tek başına verir.
  (0731)
- Sonuç etiketlidir (`completed`, `needs_input`, `conflict`, `failed` …); `CommandError` sabit kod, ileti ve yol taşır.
  Üç kip vardır: `validate`, `plan`, `execute`; ilk ikisi yazmaz. (0022)
- Her komutun girdisi kendi tipidir; bir sürüm kendi girdi ve çıktı şemasını kapsar. Çizgi zincirinin her parçası bir
  `cad.line.create` çağrısıdır. (0027)
- Düzenleme isteği taşır, sonucu değil: komut kopyayı çekirdekte hesaplar, aracın önizlemesi komutun planıdır. (0246)
- Katman, stil ve ayar yazan işler de komuttur; ortak durum dosyaları her birini sınar. (0248)
- Her arayüz komutu, araç ve yöntem `catalog/v1/operations.json`'da bir düzey alır ve `scripts/cad/manifest.py` onu
  denetler; yeni komut eşlemesiyle aynı commit'te gelir. (0244)

## Protokol

- Her yürütme bir adımdır (`run_step`): ret, çakışma ya da iptalde nesneler, katmanlar, bloklar, ayarlar, stiller ve
  paftalar dahil her şey geri döner. İzleyenler (bağlı yazı, tarama, ölçü) adımın içindedir. (0253 §1)
- Durum damgası (`etag`) içeriğin kanonik JSON'unun SHA-256 özetidir; kayıt, açılış ve geri alma onu bozmaz. Beklenen damga
  tutmazsa sonuç `conflict`, kodu `stale_state`'tir. (0253 §2)
- Çağıran kim olursa olsun komut tek sarmalayıcıdan geçer ve belgenin kaydına bir satır yazar: komut, normalleştirilmiş
  girdi, sürümler, üretilen kimlikler, uyarılar. Kayıt yeniden oynatılabilir. (0253 §3)
- Zarf `requestId` ve `expected` taşır; girdideki `expectedRevision` aynı anlamdadır. (0253 §4)
- Plan, belgenin okuma kopyasında yürütmenin kendisidir ve bir `planId` verir; `expected.plan` tutmazsa hiçbir şey yazılmaz
  (`plan_changed`). (0253 §5)
- Aynı `requestId` ve parmak izi ilk cevabı döndürür, başka parmak izi `request_reused` ile reddedilir. Defter `.kcad`'e
  yazılır (son 256 istek). (0253 §6)
- Kodların anlamı tek yerdedir; istemci koda göre dallanır, iletiyi karşılaştırmaz. Katalog her komutun hedef türlerini,
  retlerini ve uyarılarını yazar. (0253 §7)
- `cad.changeset.apply` birden çok komutu tek atomik iş yapar; sonraki adım öncekinin kimliğini `"$ad"` ile anar. İç içe
  küme ve dosyaya yazan komut giremez. (0253 §8)
- Her komut iş olarak başlatılabilir: hesap okuma kopyasında, kesinleşme kısa ve bölünmezdir; belge değiştiyse yalnız
  dokunulanlar aynıysa yazılır. (0253 §9)
- Dosyaya yazan komut geçici adla yazar, geri okur, sonra atomik yer değiştirir; geri alma dosyayı geri almaz. (0253 §10)
- Yeniden oynatma ilişkili dizilerin kimliklerini de eşler (`arrays`). (1003)

## Araçla komut arasında

- Kilitli nesnenin hayaleti taşınmaz: önizleme komutun gerçekten yazacağını gösterir. Belge değişince bekleyen araç isteği
  ve taslak bırakılır; geç gelen cevap oturumunu denetler. (0815, 0816)
- Özellikler panelinde tür seçimi yalnız paneli daraltır, sahne seçimi kalır; toplu yükseklik `cad.texts.edit` ile yazılır.
  (0820)

## Bütünlük

- Pencereler de projeye komutla yazar; komut dışından yazan yer kilitli katman kuralına uyar. Renk planı lejandı, kaçış
  yolları, gölge, parsel ve ruhsat takımı kendi komutlarındadır. (9401 §10)
- Bir takım işi (ruhsat paftaları) bütün yazılır ya da hiç. (9401 §1)
- Kolu unutulan komut sessiz geçmez; sayı alanı sonsuzu ve NaN'ı kabul etmez; arka plan yanıtı soran pencerenindir.
  (9401 §5, §13, §17)

## Başsız sunucu

- `kentos-headless` masaüstünün komutlarını penceresiz çalıştırır: girdi kendi tipine okunur, ret komutun cevabıdır,
  sunucunun kendi hatası ayrıdır. Nesneler kalıcı kimlikleriyle anılır, okuma yazmaz. (0130)
- `begin_group` ile `end_group` arasındaki komutlar tek geri alma adımıdır. (0130)

## Kabul senaryosu, notlar ve denetim

- Ortak kabul senaryosu veridir (`kentos.acceptance`): aynı çizim arayüzden, yazılı komutla, Python'dan ve MCP'den
  aynı sonuçla kurulur. (0252 §1)
- DXF ve PDF başsız sunucuda da üretilir; kâğıt üstündeki çizim saf `kentos-plot` crate'indedir. (0252 §3, 0252 §4,
  0252 §5)
- İnceleme notu nesneyi değiştirmez, kilitli katmandaki nesneye de bağlanır; bağın eskidiği damgasından anlaşılır.
  (1000)
- Revizyon farkları seçilerek alınır. (1000)
- Çizim denetimi (`cad.drawing.inspect`) geometriyi değiştirmez ve iptal edilebilir. (0912)
- Kabul örnekleri (2+1 konut, iki katlı, eğrisel, tadilat, genel detay) baştan sona sınanır ve ölçülür. (0776, 0798,
  1004, 1011)
