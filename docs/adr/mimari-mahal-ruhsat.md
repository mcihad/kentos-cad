# Mimari: mahal, metraj, etiket, çizelge ve ruhsat paftaları

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Mevzuat denetimi [mimari-denetim.md](mimari-denetim.md)'de.

## Mahal

- Mahal (`space`) sınırını duvarlardan bulur; duvar değişince izler. Alan yöntemi mahalin kendisinde ya da projede
  durur. (0342)
- Yöntem net iç yüz, eksen ya da brüttür; yöntem değişince alan aynı kaynaktan yeniden bulunur. (0342 §2)
- Kat, mahalin hangi duvarları aradığını belirler; kaynağı olmayan kat açıkça “atanmamış” diye seçilir. (0670, 0674)
- Toplu mahal bul önizler ve kapalı boşlukları bulur. (0671)
- Mahalin kaynak nesneleri seçilip saklanabilir; hesap yalnız onları okur. (0678)
- Kolon mahalin alanından yalnız istenen yöntemde düşülür. (0672)
- Mahal ayırıcı açık planda duvarsız bölümleri ayırır; sınır ağına kendi kenarlarıyla girer. (0679)
- Bağlantılı oda ortak duvarı benimser; aynı kenar iki kez duvar olmaz. (0770)
- Şaft ve döşeme boşluğu mahalin özelliğidir ve planda çaprazla çizilir. (0708)
- Mahalin kaplamaları (döşeme, duvar, tavan, süpürgelik) malzemesiyle durur. (0345, 0733, 8138)

## Metraj

- Duvar, mahal, kapı, döşeme ve merdiven miktarları kaynaktan okunur; aynı sorguda bir ortak arama ağı kullanılır. (0342,
  0680)
- Duvar, kolon ve kiriş miktarları modelin gövdesinden bulunur. (8071)
- Malzeme metrajı malzeme kimliğiyle toplanır. (0785)

## Numara, etiket ve çizelge

- Mahal numarası açık numaralandırmayla verilir; kat öneki ve ad listeleri projededir. (0682, 0690)
- EK-3 numarası kat kodu, bölüm ve sıradan oluşur; elips içinde yazılır. (8027)
- Etiket nesneye bağlıdır, kaynağının değerini gösterir. (0344) Kot, net alan ve ölçü yazısı kaynaktan gelir. (0687,
  0688)
- Etiketin yeri tek tutamakla değişir; toplu etiket yalnız istenince yeniler, kat süzgeci alır. (0684, 0691, 0692)
- Numarasız mahal ayrı bulgudur. (0689)
- Çizelge canlı tablodur: mahal, açıklık, donatı, kaplama ve bağımsız bölüm; hücresi kaynağı değiştirebilir. (0344, 0733,
  0795)
- Mahal listesi ve grafik doğrama listesi ayrı çizelgelerdir. (8038)
- Mahal renk planı kullanım ya da bağımsız bölüme göre boyar; lejandı aynı renkleri söyler. (8176)

## Bağımsız bölüm, emsal ve kat irtifakı

- Bina programı bağımsız bölümleri, hedefleri ve bina kanatlarını taşır; mahalin kimliği böl ve birleştir'de korunur. (0773)
- Ortak alan bağımsız bölümlere tam payla dağıtılır; ağırlığı olmayan havuz dağıtılmaz ve söylenir. (0784)
- PAİY 4'ün net, brüt ve genel brüt alanları bölüm çizelgesindedir; bölümün toplam brüt alanı eklentilerinin brütünü de
  sayar. (8029, 8031)
- Arsa payında bölümün değeri toplam brüt alanı × değer katsayısıdır; paylar en büyük kalanla dağılır ve toplamı
  paydaya tam eşittir. (8031)
- Emsal ve TAKS canlı hesaplanır; mahalin emsal durumu kullanımından gelir, kendi beyanı onu ezer. (8030, 8125)
- Balkonun emsal dışı payı bölümün net alanının %20'sidir; fazlası emsale girer. (8069)
- Emsal zonları kat kat ve durum durum tablo taşır; cephe köşesi ortak duvarın ekseninden bölünür. (8097, 8126)
- Otopark ve sığınak gereksinimi kullanım, alan ve bağımsız bölüm sayısından hesaplanır. (8036, 8149)
- Otopark satırları Otopark Yönetmeliği Ek-1'in sözüyledir: konut satırı alt sınırında başlar (80,00 m² “80–120”dedir),
  market 40 m²'ye 1, dükkân ve büro 50 m²'ye 1 ve bölüm başına en az 1'dir. (8036, 27 Aralık 2026)

## Görünüm işareti ve paftalar

- Kesit, görünüş ve detay işaretleri kalıcı görünüme bağlıdır; paftadaki çerçevesinin çizim numarasını gösterir. (0345,
  0721)
- Kot ölçüsü kata bağlanabilir; kuzey oku, revizyon listesi ve malzeme lejandı canlıdır. (0721)
- Paftadaki görünüm bir katı gösterebilir; kat planı paftaları seçilen katlardan üretilir. (0716, 0718)
- Oda iç görünüşü mahalin yanından türetilir; yalnız modelin bildiği duvarlar çizilir. (0799)
- Türk anteti, pafta takımı ve PDF/A teslimi EK-2 adlarıyla kurulur. (8037)
- Ruhsat yayını paftanın türevinin güncel olup olmadığını denetler; eskiyen türev bulgudur. (8065)
- 3B görünüm paftaya aksonometri, perspektif ya da kesit perspektifi olarak konur. (8175)
