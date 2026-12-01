# ADR 9379: İçe aktarılan planın yerleşim ve yapılaşma akıllı nesneleri imar işareti olur, karar alanına bağlanır

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-43
  P2).
- **Değişiklik (2026-12-01):** NCZ'nin TAKS ve KAKS dairesi tek TAKS/KAKS işareti olur ([ADR 9399](9399-taks-kaks-one-sign.md)).
- **İlgili:** [ADR 9378](9378-zoning-signs-bound-to-decision-areas.md) (İmar sembolü, Sembolleri bağla),
  [ADR 9377](9377-place-a-library-symbol.md) (nesnenin kendi sembol boyu ve dönüşü), [ADR 0138](0138-ncz-import.md)
  (NCZ okuyucusu), [ADR 9376](9376-mpyy-symbols-read-the-zoning-profile-fields.md) (MPYY işaretleri profilin alan
  adlarını okur).

## Bağlam

NCZ okuyucusu sürüm 8 planın akıllı nesnelerini (yerleşim, yapılaşma, yol, plan notu, fonksiyon adı) daire, çizgi ve
yazılara çeviriyordu; değerleri (`nizam`, `kat`, `taks` …) yalnız işaretin ilk nesnesine öznitelik olarak yazılıyordu.
İşaret değerinden yeniden çizilmiyor, imar planı profilinin karar alanına aktarılmıyordu: bir yapılaşma koşulunu
değiştirmek için yazıyı elle düzeltmek gerekiyordu ve değişen değer denetimde ve hesaplarda görünmüyordu.

## Araştırma

- **Okuyucunun kendi kaynağı:** akıllı nesnenin değer adları ve çizimi okuyucunun belgesindedir (`symbols.rs`, ADR 0138):
  yerleşim nizam, kat, ön, yan ve arka bahçe; yapılaşma TAKS, KAKS (en azlarıyla), ya da Emsal, Hmax, Yençok satırları;
  dairenin yarıçapı nesne boyu 1'de 10 m.
- **KentOS kararı:** akıllı nesne, sistem kitaplığının aynı şeyi söyleyen MPYY işaretiyle bir nokta olur (ADR 9378'in
  işaretleri); değerleri imar planı profilinin alan adlarıyla yazılır, böylece Sembolleri bağla onları karar alanına
  taşıyabilir. Nizam profilin değer listesiyle kodlanır (Ayrık A, İkiz I, Bitişik B, Blok BL).

## Karar

1. **Okuyucu (`ncz zoning_signs.rs`):** yerleşim akıllı nesnesi bir Yerleşim işareti (`kat-adedi`: Nizam, KatAdedi,
   OnCekme, YanCekme, ArkaCekme); yapılaşmanın TAKS'ı ve KAKS'ı iki işaret, ikisi birlikteyse yan yana (göstergenin iki
   dairesi gibi); Emsal (`E = KAKS`, değeri KAKS'a) ve Yençok (Hmax; birimi metre ya da yoksa; kat birimli yükseklik
   Hmax değildir, alınmaz) alt alta. Boy gerçek boyda (`symbolPlace` dünya birimi): daireli işaret 20 × nesne boyu m
   (NCZ dairesinin çapı), yazılı işaret 5 × nesne boyu m (NCZ yazısının yüksekliği); dönüşü nesneninki. Yol, plan notu
   ve fonksiyon adı çizildiği gibi kalır. Rapor alınan işaret sayısını ve onları Sembolleri bağla'nın karar alanına bağlayabileceğini söyler; profilde
   alanı olmayan en az TAKS ve en az KAKS'ı ayrı satırda sayar.
2. **Bağlama:** içe aktarma bittiğinde açık modül Sembolleri bağla'yı sunuyorsa (kabuk modül adına bakmaz, modülün komut
   kümesine sorar) ve çizimde imar planı profilinin karar katmanı varsa yeni işaretler `zoning.bindSymbols` komutuyla
   (`cad.zoning.symbols.bind`, içe aktarmanınkinden ayrı bir geri alma adımı) durdukları karar alanına bağlanır:
   değerleri alanın boş alanlarına yazılır, işaret bundan sonra alanınkini okur. Bağlamanın iletisi bağlanan ve bağsız
   kalan işaret sayılarını söyler. Karar katmanı yoksa işaretler kendi değerlerini okur ve ileti onları bağlamanın yolunu
   söyler: profil uygulanıp alanlar karar katmanına alınınca Sembolleri bağla (Plan › İmar planı › Bağla) onları bağlar.
3. **Değer değişikliği:** bağsız işaretin değeri Öznitelikler'den değiştirilince işaret yeniden çizilir (kendi
   değerlerini okur); bağlı işaretinki alanına yazılır ve İmar planı denetimi yeni değeri görür (ADR 9378 §6).

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| NCZ'nin akıllı nesnesi imar işareti olarak | var: NCZ okuyucusu ortaktır | var | var | var |
| İçe aktarmanın ardından bağlama | yok: karar katmanı yok | var | yok: karar katmanı yok | yok: karar alanı verisi katman stiliyle sembolleşir |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var | NCZ açma aynı okuyucudan; bağlama `cad.zoning.symbols.bind` ile |
| Eklenti | var | aynı komut |

## Sınırlar

- Yapılaşmanın en az TAKS ve en az KAKS değerleri profilde alan olmadığından işarete alınmaz (rapor söyler).
- Fonksiyon alanından karar alanı kurulmaz: alanların karar katmanına alınması ve kullanımlarının yazılması kullanıcının
  işidir (NCZ katman adlarından kullanım kodu tahmin edilmez).

## Doğrulama

- `kentos-ncz` birim sınamaları (`zoning_signs.rs`): İkiz nizam I kodu, bilinmeyen nizam sözcüğü olduğu gibi; TAKS ve
  KAKS yan yana, nesnenin ondalık basamağıyla (`0.3` → `0.30`), en az KAKS'ın düşmesi; Emsal ve metre birimli Yençok
  yazılı işaret, kat birimli yükseklik işaret değil.
- `kentos-ncz` `fixtures` (`07-akilli-nesneler.ncz`): üç yerleşim ve üç yapılaşma nesnesi dokuz MPYY işaretli nokta;
  yerleri, boyları (10 m daire, 2,5 m yazı), değerleri; rapor notları (`Akıllı nesne (Yerleşim)` 3, `(Yapılaşma)` 3,
  `En az TAKS, en az KAKS` 1). Noktanın sınırı noktasıdır (sembolünün boyu sınıra katılmaz); görünüm sınırla aynı.
- Masaüstü `exchange::tests::an_ncz_goes_in_with_its_smart_objects_drawn_as_symbols_and_zoning_signs`: 24 nesne,
  yerleşim işareti profilin alanlarıyla; karar katmanı yokken bağlamanın yolunu söyleyen ileti; tek geri alma.
- Harita `zoning_import_tests`: imar planı profili ve bir karar alanı olan çizime NCZ alınınca dokuz işaret alana
  bağlanır, alanın boş alanlarına sekiz değer yazılır; bir KAKS işaretine 1.20 yazılınca alan ve bütün işaretler 1.20,
  denetimde bağsız işaret yok; geri alma sırasıyla KAKS'ı, bağlamayı, içe aktarmayı geri alır. Resim
  `.run/gui-evidence/kullanim-9379/01-ncz-imar-isaretleri-{light,dark}.png`.
