# ADR 9405: Yaklaşık alınacak nesneler İçe aktar düğmesiyle kabul edilir, pasif düğme nedenini söyler

- **Durum:** kabul edildi (2026-12-01). Kaynak: sahibin bildirimi, 1 Aralık 2026: “DWG import yaparken tamam butonu hep
  pasif”. Denendiği dosya: `C BLOK STATİK DÜZELTME.dwg` (74 045 nesne; depoya girmez).
- **İlgili:** [ADR 0588](0588-polyline-integrity.md) (kayıpsız taşınamayan geometri varsayılan olarak alınmaz, açık
  kabulle yaklaşık alınır), [ADR 8053](8053-real-dwg-projects-open.md) (DWG açmak yaklaşık açar ve söyler).

## Bağlam

DXF, DWG ve NCZ içe aktarma penceresi dosyayı okur ve raporlar. Bazı nesneler 2B modele kayıpsız taşınamaz: eğik
düzlemdeki blok, onun içindeki yazı, alan olarak alınan genişlikli kapalı çoklu çizgi. ADR 0588'e göre bunlar varsayılan
olarak alınmaz. Pencerede İçe aktar ancak “Raporlanan çoklu çizgi kaybını kabul et” kutusu işaretlenince açılıyordu.

Sahibin dosyasında pencere şöyle görünüyordu:

- **Ne tutuyordu:** CAD projesinde 15 nesne (eğik düzlemde 3 blok, içlerindeki 12 yazı), CBS projesinde 23 nesne
  (ayrıca alan olarak alınan 8 genişlikli kapalı çoklu çizgi). 74 045 nesnenin hepsinin içe aktarılmasını bunlar
  tutuyordu.
- **Görünen:** özet yeşil işaretle “74.045 nesne alınacak” diyordu, İçe aktar ise pasifti. Nedeni ilk ekranda yoktu;
  raporun alt satırlarında kalıyordu.
- **Kutu:** pencerenin ortasında, seçeneklerin arasındaydı ve düğmeyle bağı görünmüyordu. Adı çoklu çizgi diyordu, oysa
  tutan nesneler blok ve yazıydı.

## Karar

1. **Kabul, birincil düğmenin basışıdır.** Rapor yaklaşık alınacak nesne sayıyorsa birincil düğme “Kabul et ve içe
   aktar” der. Düğmelerin yanındaki satır (`Dialog::status`) bu nesneleri dosyanın verdiği adlarla sayar. Örnek: “15
   nesne kayıpsız alınamıyor (TEXT: 12, Blok (INSERT): 3). Kabul ederseniz yaklaşık alınır; nedenleri raporda.”
2. **Kabul kutusu kalktı.** Dosya ya da bir seçenek değişince sıfırlanacak bir durum da kalmadı: basış, o an görünen
   raporu kabul eder.
3. **ADR 0588'in açık kabulü korunur.** “İçe aktar” tek başına (betiğin `Run`'ı) yaklaşık nesne almaz. Komutun girdisi
   `allowPolylineLoss: true`'yu yalnız kabul eden basıştan alır; Python ve MCP'nin verdiği girdinin aynısıdır.
4. **Pasif düğme nedenini yanında söyler** (`loss::Hold`). Nedenler: uygulanmamış ölçü, sonlu olmayan sayı, seçilmemiş
   katman, projenin sisteminde olmayan koordinatlar. Okuma sürerken ve okuma başarısızken neden pencerenin gövdesinde
   yazılıdır.
5. **Sunucuya içe aktar:** yaklaşık alınacak nesneler sunucu penceresinin bir satırıdır. Kabul orada Gönder'e basmaktır.
6. **Kayıp ölçütü tektir:** `polyline_policy::is_loss`. Reddi de, pencerenin sayımı da onu okur.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | İçe aktarma penceresi ortaktır; çizim biçimleri her programın uygulama menüsündedir |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | değişmedi | `allowPolylineLoss` aynı alan ve aynı ret kodudur; pencere de aynı girdiyi verir |
| Eklenti | yok | Dosya işleri eklentiye kapalıdır |

## Doğrulama

- `drawing_import::loss::tests`:
  - Yaklaşık nesneler türlerine göre, çoğu önce sayılır; kayıp olmayan rapor maddesi sayılmaz.
  - Kayıplı DXF'te (`cad-io/ocs-0-width.dxf`):
    - satır “1 nesne kayıpsız alınamıyor (” diye başlar;
    - “İçe aktar” denetimi yoktur, “Kabul et ve içe aktar” vardır;
    - `Run` bir şey almaz, kabul eden basış alır;
    - günlükteki girdi `allowPolylineLoss: true`'dur ve geri al çizimi geri getirir.
  - Bütün katmanlar dışarıda kalınca satır “Alınacak nesne yok; en az bir katman seçin.” der.
- `cad-io-polyline-integrity` etkileşim izi: kabul kutusu yerine “Kabul et ve içe aktar”a basar. Üç değişkende geçer.
- Masaüstü exchange sınamaları (209) ve biçimlerin `cad_io` sınamaları (14) yeşil.
- Sahibin dosyasıyla pencere resmi: CAD ve CBS projesinde düğme açık, yanında 15 ve 23 nesnelik satır
  (`.run/gui-evidence/dwg-import-button/`).
