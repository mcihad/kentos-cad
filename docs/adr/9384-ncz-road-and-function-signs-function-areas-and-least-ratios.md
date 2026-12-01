# ADR 9384: NCZ'nin yol ve fonksiyon adı nesneleri işaret, fonksiyon alanından karar alanı, en az TAKS ve KAKS

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-43
  P2'nin ADR 9379'da kalan parçaları).
- **İlgili:** [ADR 9379](9379-ncz-smart-objects-as-zoning-signs.md) (NCZ'nin yerleşim ve yapılaşma nesneleri),
  [ADR 9383](9383-zoning-road-note-and-name-signs-and-plan-calculations.md) (yol genişliği, plan notu ve fonksiyon adı
  işaretleri), [ADR 0558](0558-institution-profile-import-migration-mapping.md) (profilin uygulanması eksik alanları
  ekler).

## Bağlam

ADR 9379'dan sonra G30-43'ün kalanı şunlardı:

- Fonksiyon alanından karar alanı kurulmuyordu.
- En az TAKS ve KAKS profilde alan olmadığından alınmıyordu.
- Yol, plan notu ve fonksiyon adı çizildiği gibi kalıyordu.

ADR 9379, NCZ'nin kapalı alanlarından hangisinin fonksiyon alanı olduğunun tahminsiz bilinemeyeceğini yazmıştı.

## Araştırma

- **NCZ'nin akıllı nesneleri** (`kentos-ncz` `SmartClass`):
  - Fonksiyon Adı nesnesi (`adi`) fonksiyonun adıdır ve planda fonksiyon alanının içine yazılır.
  - Yol nesnesi (`genislik`) yolun genişliğidir.
  - Plan Notu nesnesi notların zengin metin kutusudur, tek bir notun numarası değildir.
  - Yapılaşma nesnesi en az TAKS ve KAKS'ı (`minTaks`, `minKaks`) taşır.
- **Fonksiyon alanını tahminsiz bulmak:** planın kendi fonksiyon adı, içinde durduğu kapalı alanın fonksiyon alanı
  olduğunu söyler. Ad ile alan arasındaki bağ çizimin kendisindedir, bir tahmin değildir. Adı olmayan kapalı alan karar
  alanı olmaz.
- **Profilin uygulanması:** ADR 0558'e göre Veri profilini uygula eksik alanları ekler. Yeni alan göç istemez.

## Karar

1. **NCZ'nin yol ve fonksiyon adı nesneleri işarettir** (`kentos-ncz` `zoning_signs`):
   - Yol, ADR 9383'ün Yol genişliği işaretidir: `Genislik` yazıldığı gibi, NCZ'nin tam metreleri yazdığı boyda
     (0,55 × 10 m × nesnenin boyu), nesnenin dönüşüyle.
   - Fonksiyon adı, Fonksiyon adı işaretidir: `Kullanim` adın yazıldığı gibi, NCZ'nin yazısı boyunda (0,5 × 10 m ×
     boy).
   - Plan notu yazı kutusu olarak çizilmeye devam eder. Not numarası değil metindir; plan notu katmanına (`NotNo`,
     `Metin`) nota göre ayrılması metnin biçimine dayanır ve bu dilimde yapılmadı.
2. **En az TAKS ve KAKS:** imar planı profilinin karar alanına `EnAzTAKS` (0–1) ve `EnAzKAKS` (0–20), iki ondalık, eklendi.
   - NCZ'nin yapılaşmasındaki `minTaks` ve `minKaks` TAKS ve KAKS işaretlerinin değerleri olarak gelir.
   - Sembolleri bağla bunları alana yazar (`ZONING_SIGN_FIELDS`).
   - MPYY'nin işaretleri en az değerleri göstermez; değerler alanın tipli değerleridir.
   - İçe aktarma raporundaki “En az TAKS, en az KAKS … alınmadı” satırı kalktı.
3. **Fonksiyon alanından karar alanı:** `cad.zoning.symbols.bind`'e `build` eklendi.
   - Hiçbir karar alanının içinde olmayan bir fonksiyon adı işareti önce bir karar alanı kurar. Alan, işaretin içinde
     durduğu en küçük kapalı alandır: başka bir katmandaki bir alan ya da düz kenarlı kapalı çoklu çizgi. İmar planı
     profilinin kendi katmanları (plan sınırı, karar, not, yol) sayılmaz.
   - Kurulan alanın halkası ve delikleri karar katmanına kopyalanır, başka hiçbir şeyi alınmaz. Aynı kapalı alan bir kez
     kurulur.
   - Ardından o alandaki bütün işaretler ona bağlanır. Fonksiyonun adı profilin listesindeki bir adsa (harf büyüklüğü ve
     Türkçe I'lar ayırt edilmeden) koduyla, değilse yazıldığı gibi `Kullanim`'a yazılır. Listede olmayan kullanımı İmar
     planı denetimi söyler.
   - Kapalı alanda olmayan fonksiyon adı bağsız kalır. Çıktıdaki `built` kurulan alan sayısıdır.
   - İşlem tek adımdır: alanlar ve bağlar birlikte geri alınır.
4. **Masaüstü:** Plan › İmar planı › Bağla ve NCZ içe aktarmasının sonundaki bağlama `build` ile çalışır. İleti kurulan
   alanları söyler. Karar katmanı yokken içe aktarma, Bağla'nın fonksiyon alanlarından karar alanı kuracağını söyler.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| NCZ'nin yol ve fonksiyon adı işaretleri, en az TAKS ve KAKS | yok: NCZ içe aktarması Harita'nındır | var | yok | yok: imar işaretleri CAD projesindedir |
| Fonksiyon alanından karar alanı | yok | var | yok | yok |
| Profilin en az TAKS ve KAKS alanları | yok | var: imar planı profili | yok | var: profil CBS projesine de uygulanır |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.zoning.symbols.bind` `build` ile aynı işi yapar; NCZ içe aktarması `file.import.ncz` ile aynı okuyucudandır. |

## Sınırlar

- Plan notunun metni nota göre plan notu noktalarına ayrılmıyor.
- Fonksiyon adı olmayan kapalı alanlar karar alanı olmaz: hangisinin fonksiyon alanı olduğunu söyleyen bir şey yoktur.

## Doğrulama

- `kentos-ncz`: `zoning_signs::a_road_s_width_and_a_function_s_name_are_plan_signs`, en az KAKS'ın işarette olduğu durum.
  `fixtures::version_8_smart_objects_…`: yol ve ad işaret olarak, en az değerler işaretlerde, rapor.
- `cad.zoning.symbols.bind` 25 durum (betik KentOS kodu olmadan):
  - en küçük kapalı alan bir kez kurulur;
  - kapalı çoklu çizgi de alan sayılır;
  - kapalı alanda olmayan ad bağsız kalır;
  - `build` verilmezse alan kurulmaz;
  - plan kipi;
  - tek geri alma.
- Harita paketinin `zoning_import_tests`'i: içe aktarılan planın 12 işaretinden 9'u bağlanır, en az değerler alana
  yazılır; fonksiyon adı kapalı alanında karar alanı kurar, adı yazıldığı gibi.
- Masaüstü `exchange::tests::an_ncz_goes_in_…`: 18 nesne, 12 imar işareti.
