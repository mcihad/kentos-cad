# ADR 9393: Pasif düğmeler nedenini söyler, bütünüyle pasif grup katlanır

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-47).
- **İlgili:**
  - [ADR 9390](9390-ribbon-grid-corner-and-tab-balance.md): Denetimler ▾ ve aynı sekmede aynı adın olmaması (G30-47'nin
    öbür yarısı).

## Bağlam

İnceleme boş bir projede Değiştir › Pano'nun üç düğmesinin, Bulut'ta Paylaş, Geçmiş ve Çakışmaları çöz'ün, Ekle'de
Nesneden şablon, Dosya ekle ve Adres ekle'nin pasif olduğunu gördü. Gri düğmeler sekmenin önemli bir bölümünü kaplıyordu.
Neden pasif olduklarını ancak bazılarının ipucu söylüyordu. Kabul ölçütleri iki tane:

- bir sekmede aynı ad iki kez geçmez (ADR 9390);
- boş bir projede bir sekmenin düğmelerinin yarısından çoğu pasif değildir.

## Araştırma

- **Şerit kılavuzu** (Microsoft, “Ribbons”, <https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-ribbons>):
  kullanılamayan komut gizlenmez, kapalı gösterilir. Böylece kullanıcı yerini öğrenir. İpucu komutun ne yaptığını ve
  neden kapalı olduğunu söyler.
- **KentOS'ta var olan:** komut satırları (`command_rows`) kapalı olmanın koşulunu (`enabled`) ve sözünü (`why`)
  taşır. İpucu sözü gösterir (`ribbon_button`: `Tip::new(title).body(why)`). Söz yoksa ipucu yalnız komutu anlatıyordu.

## Karar

1. **Ölçü:** `passive_tests` dört modülün boş projesinde (nesnesiz, seçimsiz, pano boş) her sekmenin düğmelerini sayar.
   Bir düğme, komutlarının hiçbiri kullanılamıyorsa pasiftir.
   - En pasif sekme Dosya'dır (5/20: Paylaş, Geçmiş, Çakışmaları çöz ve iki bulut işi). Hiçbir sekme yarıyı geçmez.
   - Kabul ölçütü sınamadır, çiğnenirse kırmızı olur.
2. **Her pasif düğme nedenini ve çaresini söyler:** boş projede sözü olmayan komutlara söz yazıldı:
   - **Kes, Panoya kopyala:** “Seçili nesne yok: önce çizimde nesneleri seçin.”
   - **Yapıştır, Yerine yapıştır, Blok olarak yapıştır:** “Pano boş: önce Kes ya da Panoya kopyala ile nesne alın.”
   - **Seçime sığdır:** seçim yoksa yakınlaşılacak nesneleri seçmeyi söyler.
   - **Önceki ve Sonraki görünüm:** görünümlerin nasıl saklandığını söyler.
   - **Sıradakini seç:** üst üste duran nesnelerde nasıl çalıştığını söyler.
   - **Dosya ekle, Adres ekle:** tek nesne seçmeyi söyler, çok nesne seçiliyse sayısıyla.
   
   Sınama, boş projede sözü olmayan pasif komut kalmadığını denetler.
3. **Bütünüyle pasif grup katlanır:** grubun bütün düğmeleri kapalıysa (ne çalışır ne listesi açılır) grup adıyla tek
   düğmeye katlanır (`Group::idle`). Paneli düğmeleri gösterir, her biri ipucunda nedenini söyler.
   - Tek düğmenin açılması grubu açar.
   - Sık kullanılan grup yerini ve boyunu korur, düğmeleri soluk durur (`steady`, katalogda `P(..., steady=True)`):
     Pano. Korunan grup (`keep`) da katlanmaz.
   - Kural bugün yalnız güvencedir: boş projede bütünüyle pasif tek grup Pano'dur, o da yerinde kalır.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | Sözler ortak komut satırlarındadır, katlanma kitin grubundadır; sınama dört modülün boş projesini sayar |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu iş düğmenin görünüşü ve ipucudur. Kanal kapalı bir komutu çağırırsa komut kendi reddini döndürür; söz yalnız arayüzün ipucudur. |

## Sınırlar

- Pasif düğme %38 soluk kalır (DESIGN.md §7.3.1). Pano'nun soluk ikonları bu ölçüdedir.
- Ekransız resim ortamı ipucunun gecikmesini işletmediği için ipucunun resmi yoktur. Metni sınama doğrular.

## Doğrulama

- Kit (`a_group_whose_every_button_is_off_folds_unless_it_is_steady`): her düğmesi kapalı grup her genişlikte
  katlanır; `steady` grup ve tek düğmesi açık grup katlanmaz.
- Masaüstü (`passive_tests`):
  - dört modülün boş projesinde hiçbir sekmede pasif düğme yarıyı geçmez;
  - boş projede pasif her komut nedenini söyler;
  - Yapıştır'ın ve Panoya kopyala'nın sözleri.
- Resim: `.run/gui-evidence/kullanim-9393/01-pano-pasif.png` (boş projede Değiştir: Pano yerinde ve soluk).
