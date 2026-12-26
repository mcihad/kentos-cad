# Blok, sembol ve resim

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Tanım ve yerleştirme

- Blok tanımı belgenin `blocks` listesindedir; içinde her tür nesne ve başka bloğun yerleştirmesi olabilir. Yerleştirme
  ayrı nesne türüdür (`insert`). (0144)
- Parçaların kalıcı kimliği tanım değişince korunur; bağlı ölçü ve başvuru parçasını bu kimlikle izler. (0315 §1)
- Kendi katmanı olan parça o katman görünürken görünür; 0 katmanındaki parça yerleştirmenin katmanını alır. (0315)
- X ve Y ölçeği ayrıdır ve bloğun kendi birimi vardır. (0315)
- Blok düzenleyici tanımı ayrı bir çizimde açar; Vazgeç çizimi olduğu gibi geri getirir. (0316)
- Blok düzenleyicisi kaydetmeden önce etkiyi (parça sayısı, etkilenen yerleştirmeler, bağlı ölçüler) gösterir; Test et
  geçici bir çizimdedir, Düzenleyiciye dön denemeleri bırakır. (0846, 0847)
- Blok ekle'de ölçek iki noktayla verilebilir, boyut gerçek boy ya da kâğıtta seçilir. (9380, 9375)
- Bloğun parçaları kendi kutularıyla aranır; büyük blokta imleç takılmaz. (9398)

## Öznitelik

- Yerleştirme yalnız kendisine verilen değerleri tutar; tanım değişince değerler aynı adımda eşitlenir. (0317)
- Öznitelik yeniden adlandırılınca örnek değerleri eski→yeni eşlemeyle taşınır; iç içe tanımlarda yalnız açıkça seçilirse.
  (0844, 0864)
- Yerleştirmenin özniteliği tanımından başka yazılabilir: hizası, yüksekliği, genişlik çarpanı, açısı, rengi ve kalınlığı
  (`attributeLooks`, uzantı `kentos.attribute-looks`). Tanımın aynısı olan görünüm tutulmaz; sabit özniteliğin görünümü
  olmaz. DXF ve DWG'de ATTRIB'in kendi gruplarıdır, oradan geri okunur. (9510)
- Değerler ve görünümler `cad.blocks.edit`'in `values` işlemidir; bir geri alma adımıdır, kilitli katmandaki yerleştirmeyi
  atlar ve sayısını söyler. “Öznitelik düzenle” penceresinin üç sekmesi onu kullanır; öznitelikli bloğa çift tıklamak pencereyi açar. (9510)
- Blok ekle'nin öznitelik sorusu kişinin ayarıdır (`drafting.attributePrompt`, `draft.attributePrompt`): kapalıyken blok
  tanımın değerleriyle yerleşir. Sorular tanımdaki sıradadır; sabit ve önceden dolu öznitelik sorulmaz, doğrulanan iki kez
  sorulur. Değerler her zaman pencerede sorulur, komut satırında değil. (9510)
- Hangi özniteliklerin göründüğü çizimin ayarıdır (`attributeDisplay`: normal, hepsi, hiçbiri; uzantı
  `kentos.attribute-display`), DXF ve DWG'de `$ATTMODE`'dur. Patlatma ona bakmaz: gizli değer patlatınca kaybolmaz, gizli
  olan görünür yazıya dönmez. (9510)

| Kanal | Öznitelik değeri ve görünümü | Öznitelik gösterimi | Öznitelik sorusu |
|---|---|---|---|
| Arayüz | var (`cad.blocks.edit` `values`) | var (`cad.settings.set` `attributeDisplay`) | var (kişinin ayarı) |
| Python | var | var | yok: yalnız arayüzün sorusudur, `cad.blocks.insert` değerleri girdiyle alır |
| MCP ve ajan | var | var | yok: aynı neden |
| Eklenti | var | var | yok: aynı neden |

Kaynak: Autodesk yardımı, [ATTDISP](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-Core/files/GUID-BCFF32DB-6860-4812-BEF1-3BB658126B26.htm)
(Normal, ON, OFF), [ATTMODE](https://help.autodesk.com/cloudhelp/2022/ENU/AutoCAD-MAC-Core/files/GUID-D6DE0459-AE5C-4FFF-9E1C-2468D532C49D.htm) (0 hiçbiri,
1 normal, 2 hepsi), [ATTREQ](https://help.autodesk.com/cloudhelp/2023/ENU/AutoCAD-Core/files/GUID-7A7229F8-C99D-42C5-8784-4231767611F8.htm),
[EATTEDIT penceresi](https://help.autodesk.com/cloudhelp/2018/ENU/AutoCAD-Core/files/GUID-414DC467-291B-4A52-A70D-1165CDEA8B39.htm) (üç sekme). Orada önceden dolu
öznitelik yalnız komut satırında sorulmaz, pencerede görünür; KentOS'un penceresi onu da sormaz, sonradan düzenlenir.

## Dinamik blok

- Yerleştirme yalnız varsayılandan farklı parametre değerlerini tutar; sayının kuralı alt, üst, adım ve listedir. (0318)
- Tutamaç en yakın geçerli değere uyar; sıfırlanan parametre tanımın değerine döner. (0319, 0848)
- Formüller bağımlılık sırasıyla hesaplanır, döngü ve kendine başvuru reddedilir; formülün okuduğu girdi değişince bütün
  yerleştirmeler yenilenir. (0861, 0860)
- Birim düzeltmesi boyları ya da sayıları korur; uzunluk formülleri dönüştürülür. (0859)
- Parametre gösterimi projenin birimindedir; kullanıcı parametre grubu tanımlayabilir. (0845, 0858)
- Tip parametreleri bütün örneklerde ortaktır, örnek parametreleri yerleştirmenindir. (0863)
- Blok değiştirilirken aynı adlı ve aynı türdeki girdi değerleri korunur; korunamayan varsa hiçbir yerleştirme yazılmaz.
  (0849, 0850)
- DXF'e her yerleştirme durumu statik bloğa sabitlenerek gider; dinamik davranış taşınmaz ve bu söylenir. (0851)

## Kitaplık

- Kitaplıklar klasördür: DWG ve DXF'ten blok alınır; birimi bildirmeyen dosyanın birimi sorulur. (0726)
- KentOS'un bloklarının taban noktası duvara dayanan kenarındadır, ön boşluk zarfı kesiklidir; `scripts/blocks/library.py`
  üretir. (0702)
- Ofis, okul, sağlık, erişilebilir ıslak hacim ve peyzaj aileleri metre cinsinden, gerçek boydadır. (9307)
- Kitaplıktan yeniden tanımlama birleşik son hâli yazmadan önce doğrular; bağlı tanımlar tek işlemde uygulanır ve hesaplanan
  değerler yenilenir. (0852, 0853, 0855)
- Bloğun ailesi, tipi ve yayını isteğe bağlı kart bilgisidir; açılışta kendiliğinden güncelleme yoktur. (0856)
- Yeni yayına yalnız seçilen yerleştirmeler geçer, eski tanım korunur. (0857)
- Klasörü bulunmayan kitaplık söylenir ve listeden çıkarılabilir. (9374)
- Kitaplık öğesi projede kopyalanır, böylece dosya başka bilgisayarda aynı çizilir. (9317)
- Sembol yerleştir nokta sembolünü kendi boyu ve dönüşüyle, sembol, çizim ya da blok olarak koyar. (9377)

## Tekrarları tanıma

- `cad.blocks.find` ve `cad.arrays.find` yalnız okur: adayları incelemeye sunar, çizimi değiştirmez. Döndürme açık, ayna ve
  ölçek kapalı başlar. (0866, 0875)
- Eşleme geometriyledir, tolerans büyütülmez; büyük koordinatta aralık toplam açıklıkla doğrulanır. (0877)
- Doğrusal, ızgara, eğik ızgara, tam çember ve kılavuz boyunca düzenler tanınır. (0874, 0876, 0879, 0880, 0882)
- Mevcut bloklar kimlikleri değişmeden ilişkili diziye bağlanır (`cad.arrays.adopt`); elle taşınmış öğe yerinde tutulabilir.
  (0873)
- Seçilmiş tekrarlar ölçü bağları dünya geometrisinde korunarak bloğa çevrilir (`cad.blocks.convert`). (0871)
- Yazı değeri farkı özniteliğe dönüştürülebilir; ayrı seçimdir ve kapalı başlar. (0881)
- Yapısı (köşe, yay, genişlik) aynı olan çoklu çizgi eşittir; kapalı çizgide başlangıç köşesi kayabilir, yön ters
  olabilir. (0867)
- Geniş ve kapalı çoklu çizgi blok içinde kökteki gibi dolu çizilir, son kenarı ölçüde ve dizide kaybolmaz. (0869, 0870,
  0872)

## Resim

- Resim nesnesi gömülü ya da bağlıdır; bağlı resmin yolu dosyada durur, göreliyse çizimin klasörüne göredir. (0192)
- Resim kenarından seçilir ve dikdörtgenle kırpılır. (0192)

## Ölçekli yerleştirme

- Ölçekli olan bloğun tanımı değil yerleştirmesidir; çarpanları ölçeklerin oranıyla değişir. (9385)
- Ölçekli yerleştirme belgede `kentos.annotative-inserts` zorunlu uzantısıyla, DXF'te o anki temsiliyle yazılır.
  (9385)
- Kopyalanan mahalin etiketi ve bağları kopyayı izler. (0793)
