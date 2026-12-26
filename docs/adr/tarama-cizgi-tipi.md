# Tarama, çizgi tipi ve kalınlık

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Tarama

- Tarama sınırını kesen alan işleminden alır, yaylar bükümleriyle kesindir. (0328)
- İlişkili tarama sınır nesneleri değişince aynı yoldan yeniden kesilir; bağ koparılabilir. (0328, 0329)
- İç içe adalar ayrı taramalardır; ada eklenir, çıkarılır, sınır yeniden oluşturulur. Boşluk toleransı girdidir. (0329)
- Projenin desenleri PAT dosyasından yüklenir; desen değiştirilir, hizalanır, dışa yazılır. (0331)
- Desenin başlangıcı ve ölçeği taramanındır. (0331)
- Saydamlığı ve çizim sırası girdidir; taramanın boş bıraktığı yazı izlenir. Bölge başına en çok 20 000 çizgi. (0332)
- Degrade PDF'te bantlarla, DXF'te ilişkili tarama sınır tutamaçlarıyla gider gelir. (0333)
- Taramanın arka plan rengi (`look.background`) `#RRGGBB`'dir ve yalnız taramada olur. (9382)
- Tarama yalnız çizim taramasıdır: kitaplığın desenleri (ANSI, ISO, TS 5319, Degrade) ve projenin kendi desenleri. Plan
  gösterimlerinin sembolleri ve `MPYY_…` desenleri kaldırıldı (sahibin kararı, 26 Aralık 2026). (9511)
- Desenler kategorili bir menüden seçilir; Kullanıcı tanımlı aralık çizimin kendisinde verilir. (9372)
- Desen PAT yazmadan tasarlanır, kopyalanır ve düzenlenir. (9373)
- Seçimden bir karoyla desen yapılır; SVG ve görüntü karosu da desen olabilir. (9387, 9388)
- Kişisel desenler `desenler/kisisel.kdesen`'dedir. (9389)

## Çizgi tipi

- Projenin çizgi tipleri LIN desenleridir; adı büyük küçük harf ayırmadan eşsizdir, desenin birimi kâğıt ya da çizimdir.
  Okunmayan satır söylenir, gerisi okunur. (0313)
- Tire kaynak eğri üzerinde ölçülür; ekran, baskı ve PDF aynı fazı kullanır. (1122)
- Karmaşık desenin kaybı ölçülerek ve görüldüğü yerde bildirilir. (0930)
- Kayıp, görünüm penceresinin sınır kutusuyla değil gerçekten görünen zeminle denetlenir. (1007)
- Desenin noktası çizgi kalınlığında yuvarlak basılır; geniş bantta nokta yeri desenden hesaplanır. (1124, 1121)

## Kalınlık ve görünüş

- Nesnenin kendi kalınlığı katmanınınkini ezer; `0` en ince çizgidir. (0139)
- Çizgi tipi, tipin ölçeği, saydamlık, yazdırma ve sıra nesnenin görünüşüdür; `byLayer` yalnız blok parçasındadır. (0260)
- Kalınlığın boyu seçilir: kâğıt kalınlığı, gerçek boy ya da ekranda sabit. (9367)
- Kalınlık listesi 24 standart değeri ve elle değeri sunar; projenin en çok 64 kalemi vardır. (9369)
- Maske, saydamlık ve saç teli baskıda ve bütün görünüm pencerelerinde aynıdır. (1021)

## Araç

- Taranacak yer tıklanır; sınır kapalı nesne ya da görünen çizgilerdir. (0062)
- Deseni, kâğıttaki ölçeği ve açısı araçta seçilir; hazır desenler ANSI, ISO ve genel takımlardır. (0186)
- Taramanın alanı ekrandaki örnekten değil, kayıtlı analitik sınırından ölçülür. (0912)
