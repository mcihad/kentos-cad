# ADR 9399: İmar sembolünde TAKS/KAKS tek işarettir

- **Durum:** kabul edildi (2026-12-01). Kaynak: sahibin bildirimi, 1 Aralık 2026. Sahibin sözleriyle: "haritalarda imar
  sembolü taks ve kaks aynı sembol aslında ama sen ikisini ayrı ayrı sembol yapmışsın, taks/kaks şeklindedir; ncz
  import yaparken de iki sembol birden üretiyorsun".
- **İlgili:**
  - [ADR 9378](9378-zoning-signs-bound-to-decision-areas.md): İmar sembolü, karar alanına bağlı işaretler.
  - [ADR 9379](9379-ncz-smart-objects-as-zoning-signs.md): NCZ'nin akıllı nesneleri imar işareti olarak alınır.
  - [ADR 9384](9384-ncz-road-and-function-signs-function-areas-and-least-ratios.md): en az TAKS ve KAKS.

## Bağlam

İmar sembolü yapılaşma oranlarını iki ayrı işaretle koyuyordu:

- **TAKS işareti:** bölünmüş daire, üstte "TAKS" yazısı, altta değeri.
- **KAKS işareti:** bölünmüş daire, üstte değeri, altta "KAKS" yazısı.

Yönetmeliğin uygulama imar planı lejantı (EK-1d) ikisini ayrı gösterir; ADR 9378 onu izlemişti. NCZ alımı da (ADR 9379)
NCZ'deki tek daireyi lejant gibi yan yana iki işarete bölüyordu.

Planlarda ise ikisi tek işarettir: bölünmüş dairede üstte TAKS'ın, altta KAKS'ın değeri ("TAKS/KAKS"). NCZ de aynı
nesneyi böyle yazar: "a circle split by a line, TAKS over KAKS" (`ncz::symbols`, Yapılaşma).

## Karar

1. **Tek işaret:** sistem kitaplığına "TAKS/KAKS" girdi (`mpyy.uip.yapi-duzeni.taks-kaks`).
   - Bölünmüş daire: üst yarıda TAKS'ın değeri, alt yarıda KAKS'ınki; boyu ve çizgisi lejantın öbür daireleriyle aynı.
   - En az değer verilmişse (`EnAzTAKS`, `EnAzKAKS`; ADR 9384) "0.30-0.40" gibi aralık yazar.
   - Boş alan boş kalır.
2. **İmar sembolü'nün türü:** `Taks` ve `Kaks` yerine tek `TaksKaks` ("TAKS/KAKS").
   - Yeri yerleşim işaretinin altında, ortada (0, −0,6 işaret boyu).
   - Gösterdiği alanlar TAKS ve KAKS.
   - Araçta Tür listesi ve sağ tık menüsü "TAKS/KAKS" der. Yazarak seçmede "TAKS" ya da "KAKS" de onu seçer.
3. **Sözleşme kırılmaz:** komutun eski girdisindeki `taks` ya da `kaks` TAKS/KAKS işaretini koyar (serde takma adı).
   Komutun sürümü 1'de kalır; ortak durumlarda iki eski tür de bir durumla yazılıdır.
4. **Eski çizimler:** daha önce konmuş TAKS ve KAKS işaretleri kitaplıkta kalır, görünüşleri değişmez. İmar işareti
   sayılmaya, bağlanmaya, değer izlemeye ve denetlenmeye devam ederler: `ZoningSymbolKind::of_symbol` onları
   `LEGACY_SIGNS` ile TAKS/KAKS'a okur.
5. **NCZ alımı:** NCZ'nin yapılaşma nesnesindeki TAKS ve KAKS tek TAKS/KAKS işareti olur.
   - Nesnenin noktasında, dairenin boyunda; en az değerler yanında.
   - Yalnız TAKS ya da yalnız KAKS verilmişse işaret yine tektir, öbür yarı boş kalır.
   - Örnek dosyada (07-akilli-nesneler.ncz) yapılaşma katmanının işaretleri 6'dan 4'e indi.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Harita | var | İmar sembolü ve NCZ'nin imar işaretleri Harita'nındır |
| CBS | yok | İmar sembolü komutu Harita'nın CAD planı içindir; CBS NCZ'nin akıllı nesnelerini işaret olarak almaz |
| Mimari | yok | İmar planı işaretleri Mimari'nin değildir |
| Yol | yok | İmar planı işaretleri Yol'un değildir |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python | var | `kentos.cad` türleri katalogdan yeniden üretildi (`taksKaks`) |
| MCP, yapay zekâ ajanı | var | Katalogdan gelir; örnek `taksKaks` |
| Eklenti | var | Aynı komutu `run` ile çağırır |

## Sınırlar

- **Çift işaret:** daha önce aynı alana konmuş bir TAKS ile bir KAKS işareti iki ayrı işaret olarak kalır.
  Birleştirilmezler; kullanıcı silip TAKS/KAKS koyabilir.
- **Ayrık okuma:** yönetmeliğin ayrı TAKS ve KAKS işaretleri kitaplıkta durur. Bir plan onları ayrı istiyorsa İmar
  sembolü onları artık koymaz; Sembol yerleştir ile konabilirler.

## Doğrulama

- NCZ:
  - `zoning_signs::taks_and_kaks_are_one_split_circle_sign_at_the_object_s_places`: tek işaret, en az değerleriyle;
    yalnız TAKS da tek işaret;
  - örnek dosyanın işaretleri (`version_8_smart_objects_become_their_symbols...`): iki TAKS/KAKS, aralıklı olanı dört
    değeriyle.
- Ortak durumlar: `cad.zoning.symbols.place` 40 durum (`scripts/fixtures/zoning_signs_cases.py --check`); eski `taks`
  ve `kaks` girdisi TAKS/KAKS'ı koyar.
- Araç (`zoning_sign`): T ile TAKS/KAKS, Toplu ikinci alana koyar.
- Masaüstü: NCZ alımı 16 nesne, 10 imar işareti. Harita paketi: alınan planın 7 işareti karar alanına bağlanır; TAKS/KAKS
  işaretine yazılan KAKS alanın olur.
- Resim: `.run/gui-evidence/kullanim-9378/` (planın işaretleri, KAKS 1.20 yazılmadan ve yazıldıktan sonra).
