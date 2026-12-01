# ADR 9381: MPYY yapı düzeni işaretleri dengeli dizilir

- **Durum:** kabul edildi (2026-12-01). Kaynak: sahibin resim üstüne notu (1 Aralık 2026: “A-3 arasında yeterli boşluk
  yok, daha iyi dağılım, simetri”), G30-41 ve G30-43'ün resimleri.
- **İlgili:** [ADR 9376](9376-mpyy-symbols-read-the-zoning-profile-fields.md) (işaretlerin okuduğu alanlar),
  [ADR 9378](9378-zoning-signs-bound-to-decision-areas.md) (İmar sembolü), [ADR 9379](9379-ncz-smart-objects-as-zoning-signs.md)
  (NCZ'nin işaretleri).

## Bağlam

Sistem kitaplığının yapı düzeni işaretleri (`crates/native/style/assets/system-library.kstil`, MPYY › Uygulama imar
planı › Yapı düzeni ve yoğunlukları) gösterge resminden ölçülerek kurulmuştu:

- Düzen ve kat adedi tek yazıydı (`A-3`): harfle sayı arasında tireden başka boşluk yoktu.
- Dairenin üst satırı ortadan 5,45 mm, alt satırı 4,75 mm uzaktaydı.
- Bina yüksekliğinin değeri ikinci satıra yazılıyor, satır sola dayalı başladığı için işaret noktaya göre sağa kayıyordu.
- NCZ'den gelen yapılaşmada TAKS ve KAKS daireleri arasında dairenin onda biri kadar boşluk vardı. Emsal ve Yençok
  satırları noktanın altına doğru diziliyordu.

## Araştırma

- **EK-1d (Uygulama imar planı gösterimleri) ve EK-1e (detay kataloğu), mekânsal planlar yapım yönetmeliği:** Ayrık
  düzenin resmi “A-” ile kat adedinin yer tutucusunu (“…”) arada boşlukla, düzeni dairenin sol yarısında, kat adedini sağ
  yarısında gösterir. Kat adedinin resmi ve metni “...     -n” yazar: düzen solda, “-n” sağda. Üst ve alt satırın
  resimdeki yeri ortaya göre biraz farklıdır. Yazının boyu 5 mm, daire 18 mm'dir.
- **Bina yüksekliği:** iki ek de gösterimi tek satırda yazar (“Y ençok = ….. m”; EK-1e: “‘Y’=7 mm ‘ençok’=4 mm”).
  Kitaplığın iki satırlı biçimi eklerin metnine uymuyordu.
- **KentOS kararı:** ek, satırların ve iki parçanın yerine ölçü vermez; resim boşluğu ve iki yarıyı gösterir. Dengeli
  dizilişi KentOS seçer. Ölçüler ve yazı boyları ekteki gibi kalır.

## Karar

1. **Düzen ve kat adedi üç yazıdır:** düzen sağa dayalı olarak ortanın 1,6 mm solunda biter, tire tam ortadadır, kat
   adedi sola dayalı olarak ortanın 1,6 mm sağında başlar. Boşluk harflerin genişliğinden bağımsız olarak iki yanda
   eşittir. Değer boşken lejantın yer tutucusu görünür (“… - n”). Ön ve yan bahçe işaretinde ikisi de boşsa tire
   görünmez, lejanttaki gibi.
2. **Üst ve alt satır** ortadan eşit uzaklıktadır: 5,1 mm, eski iki ölçünün ortası. Ayrık, Bitişik, Blok düzen, Kat adedi,
   Ön ve Yan bahçe mesafesi işaretleri bu biçimdedir.
3. **İkiye bölünmüş daire (TAKS, KAKS):** sözcük ve değer çizgiden eşit uzaklıktadır (3,3 mm).
4. **Bina yüksekliği tek satırdır:** “Y” (7 mm, kalın), alt simge “ençok” (4 mm, tabanı Y'ninkinden 1 mm aşağıda), “=” ve
   değer (7 mm). “=” ortadadır, sözcük ondan önce ve değer ondan sonra eşit uzaklıkta (3,4 mm) başlar. Satır, olağan bir
   değerle (“12.50m”) noktada ortalanacak kadar sola kaydırılmıştır.
5. **NCZ'den gelen yapılaşma (`kentos-ncz` `zoning_signs`):** TAKS ve KAKS daireleri arasında dairenin beşte biri kadar
   boşluk kalır. Emsal ve Yençok birlikteyse satır buçuk aralıkla, ikisi birlikte noktada ortalanır.
6. Kitaplık öğelerinin açıklamaları okunan alanlarla eşleşir (Nizam, KatAdedi, OnCekme, YanCekme, KAKS, Hmax). Eski
   açıklamalarda kalan “Düzen”, “Kat”, “Emsal” adları düzeltildi.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Dengeli yapı düzeni işaretleri | yok (imar planı profili yok) | var | yok | var: imar planı profili ve kitaplık |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | İşaret stil kitaplığındadır, her kanal aynı kitaplıkla çizer; komut değişmedi. |

## Doğrulama

- `kentos-native-style` `mpyy_profile::mpyy_building_order_signs_stand_even`: altı yerleşim işaretinde satırlar eşit,
  tire ortada, düzen ve kat adedi tireden eşit uzaklıkta; TAKS ve KAKS'ta sözcük ve değer çizgiden eşit uzaklıkta;
  Yençok tek satırda ve “=” ortada.
- `kentos-ncz` sınamaları (işaretlerin yeni yerleri); Harita paketinin `zoning_import_tests`'i.
- Resim: `.run/gui-evidence/kullanim-9379/01-ncz-imar-isaretleri-{light,dark}.png`.
