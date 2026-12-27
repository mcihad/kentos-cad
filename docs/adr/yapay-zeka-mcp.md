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
- **§6 Kapalı sunucu beklenmez, yoğun olan beklenir.** Bu çalışmada hiç yanıt vermemiş ajana bir kez daha sorulur,
  yanıt yine gelmezse nedeni söylenir (`network`). Yanıt vermiş olanın kopması, yoğunluğu ve hız sınırı 2, 6, 15 ve 40
  sn aralıkla beklenir; çalışmanın satırı o sırada neyi beklediğini yazar. (İlk biçimi kapalı bir sunucuyu bir dakikadan
  uzun, sessizce bekliyordu.) (9521)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Ajana sorma (`ctx.ai`) | yok: MCP istemcisi zaten ajandır | yok: kendisi ajandır | yok: betiğin çalıştıranı kullanıcıdır, istek denetlenmez | var, `ai.agent` izniyle |
| Çizimin kopyası | yok: ajan `plan` ile dener | yok: aynı | var, `Document.copy` | var, okuma izniyle |
| Ölçülmüş olgular | var, `cad.arch.audit` | var | var, `Document.audit_facts` | var, okuma izniyle |

## Kurumun kendi sunucusundaki küçük model (9523, 27 Aralık 2026)

- **§1 Araçlar istenince açılır.** Sohbet yirmi sekiz aracın on sekiziyle başlar; eklenti yazmanın on aracı
  (`AUTHORING`) yerine tek araç, `extension.write` sunulur. Çağrılınca nasıl yazılacağını söyler ve on araç aynı turun
  sonraki isteğinden başlayarak gelir; yeni sohbete kadar kalır. Az sohbetin istediği tanım ve talimat ilk isteğe
  yazılmaz: sınama ilk isteğin boyunu sınırlar (`the_first_request_stays_small`). (9523)
- **§2 Bağlam istenir, kesilen istek söylenir.** Kurulduğu gibi çalışan sunucu modeli isteğimizden kısa bağlamla
  açabilir (Ollama: 24 GB'tan az ekran belleğinde 4.096 belirteç) ve sığmayanı sessizce atar; model o zaman
  talimatını ve araçlarını görmeden yanıtlar.
  - **Ollama** kendi arabirimiyle konuşulur (`/api/chat`; uyumlu adresinde bağlam verilemez). Her istek bağlamını
    söyler (`num_ctx`) ve sığmazsa kesilmeyip geri çevrilmesini ister (`truncate`, `shift` kapalı). İstenen 16.384'tür;
    sohbet ona sığmayınca ya da modelin düşünmesi yanıta yer bırakmayınca 32.768. Sunucu başka uzunluk için modeli
    yeniden açtığından, açık modelinkinden (`/api/ps`) ve sunucunun kendiliğinden açtığından kısası istenmez. Kullanıcı
    adresi yazar ve modeli seçer, başka ayar yapmaz.
  - **Öbür sunucularda** modelin açıldığı bağlam yanıttan sonra sorulur (LM Studio `/api/v1/models`, vLLM
    `max_model_len`, llama.cpp `meta.n_ctx`); söylemiyorsa saydığı belirteç isteğin boyuyla karşılaştırılır. Kesilen
    isteğin yanıtı kullanılmaz: ne yapılacağı sunucunun kendi ayarıyla yazılır (en az 16.384). Uzun isteği hatayla geri
    çeviren sunucunun sözü de aynı iletiye çevrilir.
  - Eklentinin sorusu aynı yoldan gider (`contextCut`). (9523)
  - Düşünme uzunluğu (9520 §5) Ollama'da da seçilir: Hızlı düşünmeyi kapatır (`think: false`; kapatılamayan modelde en
    kısasıdır), Dengeli ve Derin düzeyin adıyla gider. Yavaş sunucuda sürenin çoğu düşünmedir. (9523)
- **§3 Yazıyla gelen çağrı ve düşünce.** Modelinin işaretini tanımayan sunucu düşünceyi (`<think>`) ve araç çağrısını
  (`<tool_call>`, JSON ya da `<function=…>` biçiminde) yanıtın yazısında bırakır. Kendi sunucusundaki ajanda bunlar
  ayrılır: düşünce düşünce yerinde görünür, sunulan bir aracın çağrısı çağrı sayılır, başka her şey yazı kalır. JSON
  olmayan girdi masaüstüne gitmez, modele ne yazdığı gösterilerek geri verilir; üst üste üç kez olursa tur biter.
  Ollama çağrıyı kendisi okur ve okuyamadığını göstermez: bozuk çağrıda yanıtı hatayla, kapanmamış çağrıda boş bitirir.
  İkisinde de aynı istek yeniden sorulur, o da en çok üç kez. Eklentinin sorusunda bundan sonra araçlar yazıyla sorulur
  (9521 §4). (9523)
- **§4 Bağlantıyı dene.** Kendi sunucusundaki ajanda deneme, sohbetin gerçek ilk isteğini gönderir ve bir araç
  çağırmasını ister: kapalı sunucu, kısa bağlam ve araç çağıramayan model kurulumda görülür, işin ortasında değil.
  Orada istek ücretsizdir; sağlayıcının ajanında eskisi gibi yalnız anahtar denenir. (9523)
- **§5 Geçen süre.** Yavaş sunucu isteği okurken ve modelin çağrısını tutarken dakikalarca bir şey göndermez. Panelde
  süre bu sırada da sayar (“Düşünüyor · 2 dk 5 sn”): çalışan modelle donmuş program karışmaz. (9523)

| İş | MCP | Asistan | Python | Eklenti |
|---|---|---|---|---|
| Araçların istenince açılması | yok: listeyi istemci taşır, kompakt yüzeyi 8056 §2'dedir | var, `extension.write` | yok: betik araç listesi taşımaz | yok: eklenti kendi araçlarını sunar |
| Bağlamın istenmesi, kısalığının söylenmesi | yok: modeli istemci çalıştırır | var | yok: ajana sormaz | var, `contextCut` |
| Yazıyla gelen çağrı | yok: aynı | var | yok: aynı | var; ayrıca `Agent.ask`'in kendi okuması (9521 §4) |

Ölçüm (Ollama 0.40.26, `qwen3:0.6b`, işlemcide, 27 Aralık 2026): 9.143 belirteçlik istek uyumlu davranışta 4.096'lık
bağlamda 2.050 belirteç olarak okundu ve hatasız yanıtlandı; `truncate` kapalıyken 400 ile geri çevrildi; `num_ctx`
16.384 ile bütünü okundu ve istenen araç çağrıldı. Sohbetin ilk isteği 36 KB'tan 24,5 KB'a (19 araç) indi. Düşünmesi
kapalı yanıt 0,4 sn, açık yanıt 2,9 sn sürdü. Programın ilk isteği beş kez gönderilince ikisi boş döndü, üçü aracı
çağırdı: boş yanıtın yeniden sorulması bu yüzdendir. Pencerede “Bağlantıyı dene” 18 sn sürdü. Kurumun ekran kartlı
sunucusu, daha büyük Qwen, vLLM ve LM Studio denenmedi (TODOS `MEV-02`).

Kaynaklar: [Ollama, bağlam uzunluğu](https://docs.ollama.com/context-length),
[sohbet](https://docs.ollama.com/api/chat) ve [çalışan modeller](https://docs.ollama.com/api/ps);
[LM Studio, model listesi](https://lmstudio.ai/docs/developer/rest/list) ve
[0.3.18 notları](https://lmstudio.ai/blog/lmstudio-v0.3.18) (`include_usage`);
[vLLM, araç çağırma](https://docs.vllm.ai/en/latest/features/tool_calling.html) ve kaynağındaki `ModelCard`;
llama.cpp sunucusunun kaynağı (`exceed_context_size_error`, `n_ctx`).
