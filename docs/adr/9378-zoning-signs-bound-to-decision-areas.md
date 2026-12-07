# ADR 9378: İmar sembolü: yerleşim ve yapılaşma işaretleri karar alanına bağlı, değerlerini ondan okur

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-41
  P1).
- **Değişiklik (2026-12-01):** TAKS ve KAKS tek işarettir (TAKS/KAKS) ([ADR 9399](9399-taks-kaks-one-sign.md)).
- **İlgili:** [ADR 9377](9377-place-a-library-symbol.md) (nesnenin kendi sembol boyu ve dönüşü),
  [ADR 9376](9376-mpyy-symbols-read-the-zoning-profile-fields.md) (MPYY işaretleri profilin alan adlarını okur),
  [ADR 4240](4240-zoning-symbol-from-decision.md) (Sembolü karardan ver), [ADR 1420](1420-zoning-plan-typed-check.md)
  (İmar planı denetimi), [ADR 0175](0175-labels-to-text.md) §4 (bağlı yazı nesnesini izler),
  [ADR 9404](9404-kcad-schema-frozen.md) (adlı zorunlu uzantı).

## Bağlam

Karar alanının değerleri (Nizam, TAKS, KAKS, KatAdedi, Hmax, OnCekme, YanCekme) tipli tutuluyor, İmar planı denetimi
onları okuyordu; ama yerleşim ve yapılaşma işaretlerini karar alanına bağlı koyan araç yoktu. MPYY'nin değişken yazılı
işaretleri ancak elle bir nokta çizilip o noktaya öznitelik girilerek kullanılabiliyordu: değerler ikinci bir yerde
tutuluyor, karar değişince işaret değişmiyordu. Pafta, gösterim ve karar birbirinden kopabiliyordu.

## Araştırma

- **Yönetmelik (inceleme dosyasının verdiği kaynak):** Mekânsal Planlar Yapım Yönetmeliği uygulama imar planında yapı
  nizamını, TAKS, KAKS, emsali, bina yüksekliğini ve yaklaşma mesafelerini belirlenecek yapılaşma koşulları sayar; plan
  paftası, gösterimi (EK-1d) ve plan notlarıyla bir bütündür. İşaretlerin çizimi sistem kitaplığının MPYY
  gösterimlerindendir (ADR 9376).
- **İnceleme dosyasının verdiği plan yazılımı davranışı:** işaret bir akıllı nesnedir, değerleri tutar ya da okur,
  işareti bu değerlerden çizer, fonksiyon alanının içine kendiliğinden konur, eski düz işaretler akıllı nesneye
  çevrilebilir.
- **KentOS kararı:** işaret değer tutmaz. Nokta kararın kimliğini (`symbolOf`) taşır, değerler karar alanınındır.
  Bağlı yazı gibi (ADR 0175 §4) alanı izler: alan değişince aynı adımda işaret de değişir, alan silinince işaret de
  gider. Böylece paftadaki işaretle karar ayrılamaz.

## Karar

1. **Veri modeli:** nesnenin görünüşüne `symbolOf` eklendi: sembolünün okuduğu nesnenin kalıcı kimliği. Yalnız kendi
   sembolü olan, çizimin (blok tanımının değil) noktasında olur (`symbol_of_problem`). `.kcad`'de üçüncü adlı zorunlu
   uzantı **`kentos.symbol-of`** (16 baytlık kimlik); yazıcı adı yalnız bir nokta onu taşırken yazar, şema 48'i istemez.
   Bağımsız Python okuyucusu ve örnek yazıcısı aynı adı öğrendi (`symbol-of.kcad`, `broken/symbol-of-*`).
   Bulut veritabanı projesinde sunucu onu nesnenin `look` sütununda saklar ve aynı kuralla denetler (7 Aralık 2026,
   plan/bakim.md BK-91; o güne dek kaydedilen noktada yitiyordu, yitmiş olan geri gelmez).
2. **İzleme:** belgenin adım sonu izleyicilerine `follow_symbols` eklendi (`domain symbol_follow.rs`, bağlı yazıların
   hemen ardından): adımın eklediği ya da değiştirdiği nesneye bağlı noktalar onun özniteliklerini alır; adımın sildiği
   nesneye bağlı noktalar silinir; adımın kendisinin değiştirdiği bağlı nokta (taşınan, döndürülen, elle değer verilen)
   bağını korur ve değerlerini yeniden alanından alır. Değişiklikler adıma katılır: tek geri alma kararın yeni KAKS'ını
   ve işaretlerinkini birlikte geri alır. Depo bağları bağlı yazıların dizini gibi tutar (`bound_to`). Noktanın
   özniteliği alanınkinin kopyasıdır: dosya, Python ve çizim aynı değeri görür, değeri değiştirmenin tek yolu alandır.
3. **Komut `cad.zoning.symbols.place` v1:** `{layerId, kind, areas?, at?, size?, angle?}`, tek geri alma adımı
   “İmar sembolü”. Türler ve sistem kitaplığının işaretleri: Yerleşim (`kat-adedi`: Nizam-KatAdedi, OnCekme,
   YanCekme), TAKS, KAKS, Emsal (`E = KAKS`), Yençok (Hmax). Alan verilmezse **toplu**: bu türden işareti bağlı olmayan
   her karar alanına (olanlar `skipped`). Yer verilmezse alanın **iç noktası** (en büyük parçasının kenarlarından en
   uzak noktası, `ops::generate::pole`) ve türün kaydırması, işaret boyu biriminde (verilen boy, yoksa işaretlerin
   18 mm'lik dairesi): Yerleşim üstte, TAKS ve KAKS altta yan yana, Emsal ve Yençok onların altında; beş tür birbirini
   örtmez. Boy kâğıtta mm, çizim ölçeğiyle yere (yoksa kitaplığın kendi boyu). Verilen yer alanın dışındaysa yine konur,
   `symbol_outside_area` uyarısıyla.
4. **Komut `cad.zoning.symbols.bind` v1 (Sembolleri bağla):** değerlerini kendisi tutan imar işaretlerini (içe
   aktarılan planınkiler, ya da önce konanlar) durdukları karar alanına bağlar, tek geri alma adımı. İşaretin değerleri
   alanın boş alanlarına yazılır (`replace` ile üstüne); farklı değer korunur, `sign_value_kept` uyarısıyla. Hiçbir
   karar alanında olmayan işaret bağlanmaz, `sign_unbound` ve `unbound` söyler. G30-43'ün içe aktarması bu komutu
   kullanır.
5. **Araç İmar sembolü (`tool.zoningSign`):** karar alanının içine tıklanınca seçilen türün işareti oraya, o alana
   bağlı konur; Tür (T), Boyut (B), Dönüş (Ç), Toplu (O); işaretler etkin katmana gider. Harita'nın Plan sekmesinde
   İmar planı panelinde, **Bağla** (`zoning.bindSymbols`) ile yan yana.
6. **Değerleri değiştirmek:** Öznitelikler panelinde bağlı işaretin bir değeri yazılınca değer işaretin değil alanının
   özniteliğine yazılır (`properties/commit.rs` `read_from`); alanın bütün işaretleri izleyiciyle aynı adımda değişir.
7. **İmar planı denetimine dört bulgu** (listenin sonunda, eski türlerin sırası korunur):
   - `symbolUnbound` (Bağsız sembol): bağlı olduğu nesne çizimde yok ya da karar alanı değil;
   - `symbolOutside` (Sembol alanının dışında): işaretin yeri bağlı olduğu karar alanının dışında;
   - `symbolMissing` (Sembolü eksik alan): çizim bağlı işaret kullanıyorken üzerinde yapılaşılan (kullanımı park,
     yeşil, meydan, yol olmayan) bir karar alanına hiç işaret bağlı değil;
   - `symbolConflict` (Çelişen semboller): bir karar alanının içinde, değerleri farklı ayrı karar alanlarına bağlı
     işaretler var.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| İmar sembolü aracı, Sembolleri bağla | yok: imar planı Harita'nın işidir | var | yok: imar planı çizilmez | yok: CBS'de karar alanı verisi katman stiliyle sembolleşir; çizim nesneleri CBS proje dosyasına yazılmaz |
| Bağlı sembolün izlenmesi ve `.kcad`'de saklanması | var: ortak çekirdek | var | var | var |
| Denetimin dört bulgusu | yok | var | yok | var (İmar planı denetimi CBS'de de var) |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | var | `cad.zoning.symbols.place`, `cad.zoning.symbols.bind` katalogdan; değer değişikliği `cad.entities.set` ile alanına yazılır, izleyici aynıdır |

## Sınırlar

- Karar alanından türetilen inşaat alanı (alan × KAKS), taban alanı (alan × TAKS) ve kat adedinden bina yüksekliği bu
  dilimde hesaplanmıyor.
- Emsal ile TAKS/KAKS'ın, Hmax ile kat adedinin birlikte verilmesini reddeden kural yazılmadı: incelemede dayanağı
  plan yazılımının davranışı olarak anılıyor, yönetmelikte bulunamadı; kaynak beklenir.
- Yol genişliği, plan notu numarası ve fonksiyon adı işaretleri bu dilimde yok.
- Sembole çift tıklayınca alanın değer penceresinin açılması yok; değerler Öznitelikler panelinden alana yazılır.
- DXF bağı taşımaz: içe alınan nesnelerin kimlikleri yenidir; DXF'e işaret, sembolü ve değerleriyle gider.
- PlanGML aktarımı (TODOS GIS-41) ayrı iştir.

## Doğrulama

- Ortak durumlar: `cad.zoning.symbols.place` (29, `scripts/fixtures/zoning_signs_cases.py`), `cad.zoning.symbols.bind`
  (21, `scripts/fixtures/zoning_bind_cases.py`), `cad.zoning.check`'in dört yeni durumu
  (`scripts/fixtures/zoning_check_cases.py`).
- `kentos-domain` `bound_symbols`: KAKS 1.20 yapılınca işaret aynı adımda 1.20, geri alınınca 0.90; elle değer verilen
  işaret alanınkini yeniden alır; alan silinince işaret de gider, geri alınınca döner.
- `kentos-kcad` örnek ve bozuk dosyalar; `contracts look` `symbol_of_problem`.
- `kentos-interaction` `zoning_sign` (tıklanan alana bağlı işaret, Tür, Toplu, alan dışı).
- Harita `zoning_signs_tests` (KAKS işaretine yazılan 1.20 alanına gider, geri alınır; denetimde işaret bulgusu yok);
  resimler `.run/gui-evidence/kullanim-9378/`: 01 imar sembolleri, 02 KAKS 1.20.
