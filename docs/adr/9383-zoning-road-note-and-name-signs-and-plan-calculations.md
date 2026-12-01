# ADR 9383: Yol genişliği, plan notu ve fonksiyon adı işaretleri; boş değerli sembol; çift tıklama; taban alanı

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-41
  P1'in ADR 9378'de kalan parçaları).
- **İlgili:** [ADR 9378](9378-zoning-signs-bound-to-decision-areas.md) (İmar sembolü), [ADR 9376](9376-mpyy-symbols-read-the-zoning-profile-fields.md),
  [ADR 1420](1420-zoning-plan-typed-check.md) (İmar planı denetimi), [ADR 1440](1440-design-alternative-impact.md) (Senaryo
  ölçüleri), [ADR 8140](8140-plan-decision-values-into-zoning.md) ve [ADR 8157](8157-height-storeys-conversion-9-1-c.md)
  (Mimari'nin imar durumu ve tahvili).

## Bağlam

ADR 9378 yapı düzeni ve yoğunluk işaretlerini karar alanına bağlamıştı. G30-41'in kalanı şunlardı:

- yol genişliği, plan notu ve fonksiyon adı işaretleri;
- değer birleşimi kuralları;
- boş değerin bulgusu;
- işarete çift tıklayınca değerleri açmak;
- inşaat alanı, taban alanı ve kat adedinden yükseklik hesaplarının aynı değerleri kullanması.

## Araştırma

- **MPYY EK-1d ve EK-1e:** Yapı düzeni ve yoğunluk gösterimleri (Ayrık, Bitişik, Blok, TAKS, KAKS/Emsal, Emsal, Kat
  adedi, Bina yüksekliği, Ön ve Yan bahçe mesafesi) eklerde tanımlıdır. Yol genişliği, plan notu numarası ve fonksiyon
  adı için eklerde gösterim yoktur. Eklerin metinleri tarandı: “plan notu” ve “yol genişliği” yalnız çizgi kalınlıklarında
  ve açıklamalarda geçer.
- **EK-1d'nin açıklaması:** Yapı düzeni ve yoğunluklarına ilişkin gösterimler “yapılaşma koşulları tam olarak
  belirtilmek kaydıyla, birlikte kullanılabileceği gibi ayrı ayrı da kullanılabilir”. Ayrıca “Yükseklik =Yn gösteriminde
  yer alan (n) sembolü için metre cinsinden yükseklik değeri veya yükseklik değeri yerine kat adedi belirlenmiş olmak
  zorundadır”. İncelemenin önerdiği “Emsal ile TAKS/KAKS'ın, Hmax ile kat adedinin birlikte verilmesi geçersizdir” kuralı
  yönetmelikte yoktur; yönetmelik birlikte kullanmaya izin verir, eksiksiz değer ister.
- **NCZ'nin akıllı nesneleri** (`kentos-ncz` `SmartClass`): Yol (`genislik`), Plan Notu (zengin metin) ve Fonksiyon
  Adı (`adi`) yerleşim ve yapılaşmanın yanında ayrı nesnelerdir. Bu, plan yazılımlarının bu üç işareti ayrı nesneler
  olarak tuttuğunu gösterir.
- **KentOS kararı:** Üç işaret KentOS'un genel kitaplığına kendi tasarımıyla eklenir. Değer birleşimi reddedilmez. Boş
  değer, yer tutucuyla çizilen işaretin bulgusu olur.

## Karar

1. **Üç yeni işaret türü** (`ZoningSymbolKind`: `roadWidth`, `planNote`, `functionName`). İşaretler genel kitaplıkta
   Genel › Noktalar › İmar planı altındadır (`scripts/style/general_library.py`):
   - **Yol genişliği** `genel.nokta.imar.yol-genisligi`: “15 m”, 3,5 mm. Yol aksının `Genislik`'ini okur. Bağlandığı
     nesne profilin Yollar katmanındaki bir çizgi ya da çoklu çizgidir. Yer verilmezse işaret aksın uzunluğunun
     ortasına, aksın yönünde konur; dönüş yazı ters okunmasın diye (−90°, 90°] aralığına çevrilir.
   - **Plan notu** `genel.nokta.imar.plan-notu`: “P.N. 1, 3”, 3 mm. Karar alanının `PlanNotlari`'nı okur, `;`
     virgülle yazılır. Alanın iç noktasından 2,65 işaret aşağıda durur.
   - **Fonksiyon adı** `genel.nokta.imar.fonksiyon-adi`: kullanımın adı (“Konut alanı”), 4 mm, kalın. Karar alanının
     `Kullanim` kodunu profilin değer listesindeki adıyla gösterir; listede olmayan değer olduğu gibi yazılır. İç
     noktadan 1,45 işaret yukarıda durur.
2. **İmar sembolü aracı:** Tür'de üç yeni seçenek vardır. Yol genişliği bir yol aksının yanına tıklanınca konur. Yolun
   erişimi yarı genişliğidir, en az kâğıtta 18 mm. İşaret tıklanan parçanın yönünde durur.
3. **Sembolleri bağla:** Yol genişliği işareti erişimi içindeki en yakın yol aksına bağlanır ve aksın boş `Genislik`'ine
   yazılır. Fonksiyon adı alanın `Kullanim`'ına yazılır: adı (“KONUT ALANI”, harf büyüklüğü ve Türkçe I'lar ayırt
   edilmeden) koduna çevrilir. Plan notu `PlanNotlari`'na yazılır. Yapı düzeni işaretleri eskisi gibi bütün yapı düzeni
   alanlarını taşır.
4. **İmar planı denetimi:**
   - Yeni bulgu **Boş değerli sembol** (`symbolEmpty`): bir işaretin gösterdiği alan bağlı nesnede boşsa işaret yer
     tutucuyla çizilir ve bulgu çıkar. Yerleşim için Nizam, KatAdedi, OnCekme, YanCekme; TAKS için TAKS; KAKS ve Emsal
     için KAKS; Yençok için Hmax; yol genişliği için Genislik; plan notu için PlanNotlari; fonksiyon adı için Kullanim.
   - Yol genişliği işaretinin bağlı nesnesi yol aksıdır. Erişiminin dışındaysa **Sembol alanının dışında** bulgusu
     çıkar.
   - Değer birleşimi reddedilmez (EK-1d). Emsal ve KAKS işaretleri aynı alanı (`KAKS`) okuduğu için çelişemez.
5. **Çift tıklama:** Bağlı bir işarete çift tıklanınca bağlı nesnesi (karar alanı ya da yol aksı) seçilir ve Öznitelikler
   açılır. Orada yazılan değer nesneye gider; bağlı bütün işaretler aynı geri alma adımında değişir (ADR 9378'in
   izleyicisi). Bağlı nesne yoksa uyarı verilir.
6. **Hesaplar:**
   - Senaryo ölçüleri'ne **Taban alanı (alan × TAKS)** eklendi. İnşaat alanı (alan × KAKS) zaten vardı. Taban alanı
     aynı karar alanı değerlerini okur. TAKS'ı olmayan yapılaşan alan Veri eksiklerinde sayılır.
   - Mimari'nin imar durumu karar alanının değerlerini okur (ADR 8140).
   - Kat adedinden bina yüksekliği PAİY 9/1-c'nin tahvilidir (ADR 8157). Tahvil binanın bölgesini ve başvuru gününü
     ister, bu yüzden Mimari'nin kurallarında kalır. Plan düzeyinde bina yoktur.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Üç yeni işaret, bağlama, çift tıklama | yok: imar planı profili Harita'nındır | var | yok | yok: imar planı profili CAD projesindedir |
| Boş değerli sembol bulgusu | yok | var | yok | yok |
| Senaryo ölçüleri'nin taban alanı | yok | var | yok | var: Senaryo ölçüleri CBS projelerinde de vardır |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.zoning.symbols.place` üç yeni türü alır; `cad.zoning.symbols.bind`, `cad.zoning.check` ve `cad.scenarios.impact` aynı komutlardır. Çift tıklama arayüzündür. |

## Doğrulama

- Ortak durumlar, bağımsız betiklerle:
  - `cad.zoning.symbols.place` 39 durum: üç yeni tür; yol ortası ve yönü, kuzeye ve batıya çizilmiş yol; ret.
  - `cad.zoning.symbols.bind` 22 durum: yol genişliği en yakın aksa, uzaktaki bağsız; ad koda çevrilir; plan notları.
  - `cad.zoning.check` 63 durum: boş değerler; yol genişliği yolunun üstünde, uzakta, bağsız.
  - `cad.scenarios.impact` 62 durum ve `cad.scenarios.record` 22 durum: taban alanı ve TAKS eksiği.
- Harita paketinin `plan_signs_tests`'i: yol genişliği yazılınca işareti aynı adımda değişir; fonksiyon adları.
  `zoning_signs_tests`: boş Hmax'ın iki Yençok bulgusu.
- Masaüstü `text_field::a_double_click_on_a_bound_sign_selects_its_area`.
- Resim `.run/gui-evidence/kullanim-9383/01-plan-isaretleri-{light,dark}.png`.
