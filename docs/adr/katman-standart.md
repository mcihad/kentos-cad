# Katman, görünüş şablonu ve çizim standardı

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

## Katman

- Kapatma, yalıtma, kilitleme ve etkin yapma nesneye tıklanarak yapılır; yalıtım kaldırılınca yalnız onun gizlediği
  katmanlar açılır. (0177, 0311)
- Dondurma gözden ayrıdır; katman durumları dondurmayı ve yazdırmayı da saklar, dosyadan alınabilir. (0311)
- Katmanı eşle, Katmana kopyala ve katman çevirme ayrı işlerdir. (0177, 0311)

### Dosyadaki katman tablosu ve katman yöneticisi (9507)

Dayanak: üreticinin katman, LAYER kaydı, `$CLAYER`, SORTENTS, SETBYLAYER, LAYDEL, LAYWALK, LAYVPI ve LAYLOCKFADECTL
belgeleri ile açık DXF belgesi; tek tek kaynak satırları UX-06 araştırma notundadır.

1. **Boş katman kalır.** Aç, dosyadaki her katmanı alır; dosyanın dış başvurusunun nesnesiz katmanları (70 bit 16) ve
   içe alma dışındadır. Kaydet her katmanı yazar.
2. **Güncel katman** `$CLAYER`'dır, adla okunur ve yazılır; donmuşsa `0`.
3. **`$SORTENTS` okunmaz:** çizim sırası tablosu (SORTENTSTABLE) hep geçerlidir.
4. **LAYULK, LAYCUR** araçtır; LAYDUP nesneleri görünüşleriyle kopyalar.
5. **Varsayılan kalınlık** 0,25 mm çizilir ama 0,25 mm değildir: `lineWeightDefault` işaretidir, dosyada −3. 0 ayrı bir
   kalınlıktır.
6. **Renk numarası** (`aci:1`–`aci:255`) numara kalır, gerçek renge çevrilmez; 7 `ink`'tir. Nesne `byBlock` olabilir.
   Renk seç penceresi numara, gerçek renk, Katmana göre ve Bloğa göre sorar. Renge bağlı baskı stili (CTB) nesnenin
   numarasına göre henüz seçilmez.
7. **Saydamlık, açıklama ve yeni pencerede dondurma** katmanın kendisindedir; DXF'te `AcCmTransparency` ve
   `AcAecLayerStandard` ek verisi ve 70 bit 2. Yeni görünüm penceresi işaretli katmanları donmuş açar.
8. **Pencerede dondurma ve pencere görünüşü** okunur ve yazılır: VIEWPORT 331 ve katmanın ek sözlüğündeki
   `ADSK_XREC_LAYER_…_OVR` kayıtları. Çizimde kapalı olup yalnız pencerede çizilen katmanın biçimde yeri yoktur;
   yazılırken eksik sayılır.
9. **Katman değişikliği geri alınır:** açma, kapatma, dondurma, kilit, yazdırma, ad ve etkin katman birer adımdır.
   Önceki katman durumu (`previous`) yalnız katmanları geri verir, arada çizilen kalır.
10. **Kilitli katman soluk** çizilir (`graphics.lockedLayerFade`, 0–90, varsayılan 50); paftada ve çıktıda solmaz.
11. **Katmana göre yap** (`byLayer`) rengi, çizgi tipini, kalınlığı ve saydamlığı bırakır; `blocks` blokların içini de.
    **Katmanı sil** nesneleri ve blokların içindekileri de siler; birleştirme ve çevirme onları hedefe taşır.
    **Katmanları gez** görünümün temasıyla gösterir, çizimi yazmaz. **Katmanı pencerede yalıt** paftanın öbür
    pencerelerinde dondurur.
12. **Ad kuralı:** en çok 255 harf, ``< > / \ " : ; ? * | = ` '`` yok, harf büyüklüğü ayrı ad yapmaz. `0` hep vardır;
    `0` ve Defpoints silinmez, adı değişmez; Defpoints basılmaz. Yeni katman mürekkep renginde ve varsayılan
    kalınlıktadır. Yeni proje `0` ile başlar; çizim katmanları yanında kalır ve etkin olan Çizim'dir.
13. **Katmanlar tablodur:** standart sütunlar (açık, dondur, kilit, yazdır ve kenet simge başlıklıdır: dar panelde renk
    de görünür), başlıkla sıralama (doğal sıra), sütun menüsü, çoklu seçim (değişiklik
    hepsine, tek adım), çift tıkla etkin yapma; açıklama hücresinde ya da satır menüsünden yazılır. Sütun düzeni bu bilgisayarındır, dosyanın değil. Gruplar şimdilik
    belgede kalır: Süzgeç ▾ bir grubun katmanlarını süzer, ağaç aynı menüden açılır.

| İş | Masaüstü | Python | MCP | Ajan | Eklenti |
|---|---|---|---|---|---|
| Katman özellikleri, dondurma, önceki durum (`cad.layers.set`, `cad.layers.edit`) | var | var | var | var | var |
| Katmana göre yap (`cad.entities.set` `byLayer`) | var | var | var | var | var |
| Katmanı sil (`cad.layers.edit` `remove`) | var | var | var | var | var |
| Pencerede yalıt (`cad.sheets.edit` ile görünüm penceresinin `layerOverrides`'ı) | var | var | var | var | var |
| Katmanları gez, tablo sütunları, soluklaştırma | var | yok: yalnız ekrandır | yok | yok | yok |

## Görünüş

- Görünüş kurallı tariftir: adlı görünüm katı, tadilat durumunu, katman durumunu, gizlenen türleri ve ölçeği taşır. (0774)
- Kategori başına kalem ve siyah beyaz baskı tariftedir; bir şablon birden çok görünüme verilir. (0783)
- Duvar ayrıntısı ve görünümün alanına kırpma tarifin kendisindedir; kırpılan yazı PDF'e girmez. (0781, 0789)
- Kırpma çerçevesi modelde tutamaçla düzenlenir. (0789)

## Standart

- Çizim standardı katmanları, yazı ve ölçü stillerini, çizgi tiplerini ve adları denetler; tarif ettiği değeri düzeltme
  olarak verir. (0312)
- “Bu değer nereden geliyor?” satırı değerin kaynağını, baskıdaki mürekkebi ve blok parçalarını söyler. (0312, 1015, 1018)
- Birden çok standart bağlanabilir; aynı ad ilk standardındır. Kaynaklar kullanıcının eşlemesiyle kurulur, değişen sayılır.
  (1002)
- Standart blok kitaplığı, pafta şablonu, tablo ve araç paleti taşıyabilir; şablondan kurulan pafta sonradan değişmez.
  (1100, 1014, 1126)
- Kurulum penceresi verilen blok kitaplığını okur. (1017, 1019)
- Kişisel araç paleti ayar klasöründeki `arac-paleti.json`'dur; favoriler ve kişinin araçları oradadır. (1016)
- Bulgu gerekçesiyle kabul edilebilir ve kabul geri alınabilir ya da düşer. Projeyi açmak hiçbir şeyi uygulamaz. (1129)
- Stil tablosu, izleyen nesnelerle aynı geri alma adımındadır. (0699)
- Gezgin paneli katları, görünümleri, paftaları, çizelgeleri ve bir nesnenin göründüğü yerleri gösterir. (0778)
