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
- Aynı `requestId` ve parmak izi ilk cevabı döndürür, başka parmak izi `request_reused` ile reddedilir. Defter çizimle
  saklanır (son 256 istek). (0253 §6)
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

## Başsız konak

- `kentos-headless` masaüstünün komutlarını penceresiz çalıştırır: girdi kendi tipine okunur, ret komutun cevabıdır,
  konağın kendi hatası ayrıdır. Nesneler kalıcı kimlikleriyle anılır, okuma yazmaz. (0130)
- `begin_group` ile `end_group` arasındaki komutlar tek geri alma adımıdır. (0130)

## Kabul senaryosu, notlar ve denetim

- Ortak kabul senaryosu veridir (`kentos.acceptance`): aynı çizim arayüzden, yazılı komutla, Python'dan ve MCP'den
  aynı sonuçla kurulur. (0252 §1)
- DXF ve PDF başsız konakta da üretilir; kâğıt üstündeki çizim saf `kentos-plot` crate'indedir. (0252 §3, 0252 §4,
  0252 §5)
- İnceleme notu nesneyi değiştirmez, kilitli katmandaki nesneye de bağlanır; bağın eskidiği damgasından anlaşılır.
  (1000)
- Revizyon farkları seçilerek alınır. (1000)
- Çizim denetimi (`cad.drawing.inspect`) geometriyi değiştirmez ve iptal edilebilir. (0912)
- Kabul örnekleri (2+1 konut, iki katlı, eğrisel, tadilat, genel detay) baştan sona sınanır ve ölçülür. (0776, 0798,
  1004, 1011)

## Standart adlar, tuşlar ve arkalarındaki komutlar (9508)

- Standart takma adların ve komut adlarının tamamı `catalog/v1/aliases-classic.json`'dadır: ya bir komutu başlatır ya da
  `answers` bölümünde neden olmadığını ve yerine ne kullanılacağını söyler. Tanınmayan ad ile bilinen ama burada olmayan
  ad böylece ayrılır. Üç ad KentOS'un kalır: `SEC` (Seç), `AC` ve `SPLIT`. (9508 §1)
- Yalnız üç boyutlu olan, bulut ya da başka ürüne ait olan adlar komut olmaz, yalnız cevap verir. Kısa adın standartta
  anlamı neyse odur; başka işe giden ad yoktur. (9508 §1)
- F12 imleç yanındaki girişi, Ctrl+Q programdan çıkışı, Ctrl+Shift+A ve Ctrl+H grup seçimini verir. Çık ve Tümünü kapat
  kaydedilmemiş her çizimi tek tek sorar; vazgeçilince kalanlar açık kalır. `REGEN` ve `REDRAW` çizimi yeniden çizer,
  belgeye dokunmaz. (9508 §2)
- Yazdır (`PLOT`, Ctrl+P) modelden de çalışır: pencere, bütün nesneler ya da ekrandaki görünüm; kâğıt, yön, ölçek ya da
  sığdırma, ortalama. İş `file.export.pdf`'in `model` alanıdır; hesap `kentos-plot`'tadır, bağımsız başvurusu
  `fixtures/sheet/v1/model-plot.json`'dır. Yazıcıya gönderme PDF'i sistemin görüntüleyicisinde açmaktır. (9508 §3)
- Hızlı seç (`QSELECT`) `cad.entities.select`'in `properties.test` alanıyla sorar: özellik, işleç, değer. Pencere hesap
  yapmaz; Uymayanlar kapsamın kalanıdır. (9508 §4)
- Grup (`cad.groups.edit`) belgenin `kentos.groups` uzantısında durur; DWG ve DXF'te biçimin kendi `GROUP` nesnesidir
  (`ACAD_GROUP` sözlüğü), başka program da adıyla, açıklamasıyla ve üyeleriyle görür. Adsız grup `*A1`, `*A2`… adını alır.
  Bir nesne birden çok grupta olabilir; üyesi kalmayan grup silinir. Grup seçimi kapalıysa ya da grup seçilemez
  işaretliyse tıklanan tek nesne seçilir (`PICKSTYLE`, `drafting.groupSelection`). Bütün grubu kopyalamak yeni grup
  kurmaz. Düğmeleri Giriş › Değiştir'in Diğer listesindedir: ayrı bir Gruplar paneli 1440 pikselde Katmanlar panelini
  tek düğmeye katlar. (9508 §5)
- Yazılan ayar adları (`LTSCALE`, `OSMODE`, `FILLETRAD`…) bugünkü değeri `<…>` içinde gösterir, yeni değer alır;
  `LTSCALE 2` tek satırda yazar, `SETVAR` hepsini listeler. Her ad var olan bir ayarı, aracın hatırladığı değeri ya da
  çizimin çizgi tipi ölçeğini gösterir, ayrı bir değer saklanmaz. Arkasında ayar olmayan adlar (`DIMSCALE`, `CELTSCALE`,
  `ATTREQ`, `ATTDIA`) nedenini söyler. `PICKFIRST`, `PICKADD` ve `PICKDRAG` seçim ayarlarıdır; varsayılanları üreticininkinden ayrıdır (9506). `OSMODE`'un 16 biti Çeyrek kenetidir
  (9505). (9508 §6)
- `SCALETEXT` ve `JUSTIFYTEXT` `cad.texts.edit`'in `scale` ve `justify` türleridir: yazı yerinde büyür, hiza değişince
  yazı yerinden oynamaz. `TEXTEDIT` yazıyı yerinde açar. (9508 §7)
- `OOPS` son Sil'in nesnelerini aynı yere geri koyar, sonraki işler durur; nesneler yeni kimlik alır, grup üyeliği dönmez,
  yalnız aynı çizimde ve bir kez. `HIDEOBJECTS` `cad.entities.isolate`'in `hide` eylemidir. `ADDSELECTED` seçilenin türünün
  aracını onun katmanı, rengi ve kalınlığıyla başlatır; nesnenin kendi çizgi tipi taşınmaz. `BURST` Patlat'tır: öznitelik
  değerleri yazı olur. (9508 §8)
- `NCOPY` (İç nesneyi kopyala) bloğun içindeki nesneyi çizime ayrı nesne olarak kopyalar. Araç kendi hesabını yapmaz:
  parça, çizimin okuma kopyasında `cad.entities.explode` ile bulunur, `cad.entities.copy` ile alınır,
  `cad.entities.paste` ile yazılır; blok değişmez. (9508 §9)

| İş | Komut | MCP | Python | Eklenti | Ajan |
|---|---|---|---|---|---|
| Grupla, Grubu çöz | `cad.groups.edit` | var | var | var | var |
| Hızlı seç | `cad.entities.select` | var | var | var | var |
| Nesneleri gizle | `cad.entities.isolate` | var | var | var | var |
| Yazıyı ölçekle, hizala | `cad.texts.edit` | var | var | var | var |
| İç nesneyi kopyala | `cad.entities.explode`, `.copy`, `.paste` | var | var | var | var |
| Yazdır (PDF) | `file.export.pdf` | var | var | yok: dosya işi | var |
| Çizgi tipi ölçeği (`LTSCALE`) | `cad.lineTypes.edit` | var | var | var | var |
| OOPS | yok: oturumun panosu; kanal nesneyi kendi yeniden kurar | yok | yok | yok | yok |
| Benzerini ekle, yazılan öbür ayarlar, Tümünü kapat, Çık | yok: yalnız arayüzün durumu | yok | yok | yok | yok |
