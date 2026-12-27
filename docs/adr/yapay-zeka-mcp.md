# Yapay zekâ ajanı ve MCP

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

- `kentos-mcp` stdio üzerinden konuşur; hem yeni protokolü hem `initialize` ile açılan eski istemciyi tanır. (0133)
- Çizimler tutamaçla anılır; araçlar sabit sıradadır, komutlar kendi kimlikleriyle çağrılır. (0133)
- Salt okunur işareti komutun kataloğundaki `effect`'ten gelir; silen, düzenleyen ve kaydeden araç yıkıcı işaretlidir.
  (0133, 0622 §8)
- Kompakt yüzey ve kademeli keşif: ajan bütün komutların şemasını baştan taşımaz, gerektikçe bulur. (8056 §2)
- Yazan komutun planı her zaman yapılır; `mode: "plan"` yalnız onu gösterir: ne ekleneceğini, değişeceğini ve
  silineceğini söyler, hiçbir şey yazmaz. (8056 §2; yalnız ekleyen yazmanın tek çağrısı 9520 §1)
- Uygulama içi ajan ile MCP aynı araç katmanını (`kentos_headless::agent_tools`) kullanır. (8056 §2)
- Ajan bağlantısını kullanıcı açar ve kapatır; yerel soket yalnız bu kullanıcınındır. (0137)
- Ajan açık çizimde çalışır ve masaüstü meşgulken bekler. Geri alma, yineleme ve kaydetme kullanıcınındır. (0137)
- Yapay zekâ bileşenleri sağlayıcıdan bağımsızdır: bileşen kütüphanesi modeli çağırmaz, aracı çalıştırmaz. (0154)
- İptal edilen ya da biten isteğin geç gelen parçaları reddedilir. (0154)

## Hızlı çizim ve Asistan paneli (9520, 27 Aralık 2026)

- **§1 Tek çağrıda yazma.** `mode: "auto"`: konak komutu planlar, kendi planını okur ve plan yalnız ekliyorsa tam o
  planı hemen yazar (`expected.plan`, `expected.revision`). Var olanı değiştiren ya da silen plan yazılmaz, gösterilir
  ve `planId` ile `execute` istenir. Ne yazılacağına komutun adı değil planın kendisi karar verir. `cad.run`,
  `arch.run` ve `command.batch`'in varsayılanı `plan` kalır; `scene.draw`'ınki `auto`'dur. (9520)
- **§2 `scene.draw`.** Bütün bir plan tek çağrıda ve tek geri alma adımında: çizgi, alan, duvar, kapı, pencere, mahal,
  kolon, döşeme, ölçü, yazı, blok ve herhangi bir komut. Katman adıyla yazılır, yoksa açılır; öğeler birbirine adıyla
  (`as`) başvurur. Araç kendi hesabını yazmaz: öğeleri var olan komutlara çevirir, `cad.changeset.apply` yazar. (9520)
- **§3 `scene.picture`.** Ajan çizdiğine bakar: çizimin yazdırılacağı görünüşü, PNG. Asistan resmi yalnız araç
  sonucunda resim almayı belgeleyen sağlayıcıya sunar (Anthropic, OpenAI, Gemini 3 ve sonrası, Qwen). Değerler ajandan
  saklanıyorsa resim verilmez (`values_withheld`): resimde bütün yazılar görünür. (9520)
- **§4 Asistan paneli.** Kullanıcının iletisinin sonuna çizimin durumu eklenir (katmanlar, ölçek, çizilenlerin kutusu,
  seçim, görünen yer); sohbette görünmez. Ajan çizimi yazarken öğe sayısı görünür. Değiştiren ya da silen plan modele
  dönmeden doğrudan kullanıcıya sorulur; birden çoğu birlikte onaylanır, araya giren yazma yüzünden eskiyen plan
  yeniden yapılır ve kullanıcının onayladığını söylüyorsa yazılır, söylemiyorsa yeniden sorulur. Turun yazdığı
  “N nesne eklendi · Göster · Geri al” şeridindedir; Geri al yalnız çizim o andan beri değişmediyse sunulur. Görünmeyen
  yere çizilen ekrana getirilir. Asistan açılınca sütununu alır, öteki paneller başlıklarına daralır; önden çekilince
  geri açılır. (9520)
- **§5 Hız ve maliyet.** Değişmeyen önek (araçlar, talimat, önceki iletiler) sağlayıcının istem önbelleğinden okunur;
  okunan token sayılır ve gösterilir. Düşünme uzunluğu ajanın ayarıdır (Kendi ayarı, Hızlı, Dengeli, Derin) ve yalnız
  sağlayıcısı kabul eden modele gönderilir. Bir turda en çok 60 araç turu olur. Kaynaklar:
  [sağlayıcı notu](../research/2026-11-13-yapay-zeka-saglayicilari.md). (9520)
- **§6 MCP.** Kompakt yüzeyde `drawing` istenmez: tek açık çizim, hiçbiri açık değilse kullanıcının “Ajanlara aç”
  dediği masaüstü çizimi kullanılır; birden çok açıksa hangisi olduğu sorulur, tahmin edilmez. Resim MCP'nin resim
  içeriğiyle döner. Hazır istemler: `plan-ciz`, `cizimi-denetle`, `olculendir`. Bağlantı ayarı Uygulama ayarları › Yapay
  zekâ'dan kopyalanır. (9520)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Toplu çizim | var, `scene.draw` | var, `scene.draw` | var, aynı komutlar ve `cad.changeset.apply` | var, aynı komutlar izniyle |
| Tek çağrıda yazma (`auto`) | var | var | gerekmez: betik komutu doğrudan çalıştırır | gerekmez: aynı |
| Çizimin resmi | var, `scene.picture` | var, resim alan sağlayıcıda | var, `Document.picture` | var, okuma izniyle (9521 §3) |
| Çizimin durumu iletiyle | yok: MCP'de ileti istemcinindir, `drawing.summary` okunur | var | yok: `Document.info` | yok: `document.read` okur |

**Ölçüm** (`the_cost_of_drawing_a_plan`, 8 katmanlı bir kat planı; betik modelin turunu sayar, modelin süresini
ölçmez): release derlemesinde eski yol en az 6 model turu ve
250 KB okuma; `scene.draw` ile 1 tur, 1,2 KB yazma, 0,3 KB okuma, 2,4 ms. Resim 778 × 1100 piksel, 30 KB, 208 ms. Araç
listesi 26 KB'dir, 5,5 KB'si `scene.draw`'ındır.

## Eklentinin yapay zekâsı (9521, 27 Aralık 2026)

- **§1 Ajan eklentiye açılır.** Eklenti `ai.agent` yeteneğiyle kullanıcının seçtiği ajana sorar (`ctx.ai`): sağlayıcı,
  model, adres ve anahtar kullanıcının ayarıdır, eklenti anahtarı görmez ve kendi anahtarını istemez. Harcanan token
  Asistan'ın günlük defterine yazılır, sınırına uyar. Değerler ajandan saklanıyorsa eklentinin sorusu da gitmez
  (`values_withheld`). Bir çalışmada en çok 8 konuşma aynı anda sürer. Denemede (`trial`) ajan yoktur (`no_agent`). (9521)
- **§2 Şirketin içindeki model.** Düz `http://` adresi yalnız bu bilgisayara ve şirketin kendi ağına (özel adresler,
  tek parçalı ve `.local` adlar) açıktır; internetteki adres `https` ister. İç ağdaki ajan “dışarı çıkmaz” sayılır. (9521)
- **§3 Çizimin kopyası ve resmi.** `Document.copy()` çizimin bellekteki kopyasını verir: eklenti onu değiştirerek ölçer,
  açık çizim değişmez, geri alma adımı oluşmaz. `Document.picture(bbox=…)` yazdırılacak görünüşün PNG'sini ve bir
  noktanın resimdeki yerini verir; `Document.audit_facts()` KentOS'un ölçtüğü mahal, kapı ve kaçış yollarını. İkisi
  arka planda hazırlanır, pencere beklemez. Yazıları saklanan çizimde kopya ve resim verilmez. (9521)
- **§4 Küçük modelle çalışan araç çağrısı.** Araç, alanları düz ve az olan bir işlevdir; `Agent.ask` modelin yazdığını
  alan alan okur, eksiği ve yanlışı nasıl düzeltileceğini söyleyerek geri verir (`TryAgain`), aracı kendisi çağırmayan
  modelin yazıyla yazdığı çağrıyı da tanır. İş bir bitiş aracıyla biter; model ona varmadıysa sonuç yoktur, eklenti
  tahmin etmez. `Agent.check` ajanın bu işi yapıp yapamadığını bir soruyla dener. Seçenekli alan, modelin aynı şeye
  verdiği öteki adları da tanır (`Field.also`): eş anlamlı söz geri çevrilmez, seçenek sayılır. (9521)
- **§5 Eklentinin klasörü.** `ctx.data` eklentinin bu bilgisayardaki kendi klasörüdür (verilen belgeler, sonuçlar);
  güncellemede kalır, Sıfırla boşaltır, kaldırırken kalıp kalmayacağını kullanıcı seçer. `ctx.package` paketin yalnız
  okunan klasörüdür. (9521)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Ajana sorma (`ctx.ai`) | yok: MCP istemcisi zaten ajandır | yok: kendisi ajandır | yok: betiğin çalıştıranı kullanıcıdır, istek denetlenmez | var, `ai.agent` izniyle |
| Çizimin kopyası | yok: ajan `plan` ile dener | yok: aynı | var, `Document.copy` | var, okuma izniyle |
| Ölçülmüş olgular | var, `cad.arch.audit` | var | var, `Document.audit_facts` | var, okuma izniyle |
