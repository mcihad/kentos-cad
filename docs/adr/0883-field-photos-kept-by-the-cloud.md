# ADR 0883: Saha fotoğrafı bulutta saklanır, kayıt ona başvurur

> Numara notu: bu ADR önce 0770 numarasıyla yazıldı. O numara mimarinin ADR'sindeydi (bağlı mahaller), 0883'e taşındı.

Durum: Kabul edildi (30 Kasım 2026); sunucu dilimi, masaüstü dilimi (§6).
Plan: plan/form.md FORM-WORK-07, FORM-WORK-08, FORM-ACL-05
İlgili: ADR 0766 §4 (gömülü fotoğraf projenin ayarındaydı), 0743 §8 (Veri girişinin okuduğu ekler), 9000 §15 (projenin
ekleri), 0031 (nesne deposu), 9404 (dondurulmuş `.kcad`)

## Bağlam

ADR 0766'dan beri Veri girişi formuyla kayıt açıyor ve formunun aldığı türden ek ekliyor. Ama yeni bir fotoğraf
ekleyemiyordu. Kayda gömülü fotoğraf (`Attachment::asset`) projenin kitaplığında, yani projenin ayarında durur. Ayarı
yazmak `project.edit` ister ve Veri girişinde bu yetki yoktur.

Sahibin kararı (30 Kasım 2026):
> Dosya depolama sonucu tarafında iki türlü olabilir: birincisi veritabanına, diğeri ise dosya veya S3 sunucusuna
> yüklenebilir. Bu tarz formlar zaten bulutta tutulması gerektiği için form değiştirilemez olmalı; sadece kullanıcı veri
> kaydedebilmeli veya verileri görebilmeli. Bunların sonucu host edip gösterebilmeli.

Buradan çıkanlar:
- Saha fotoğrafı `.kcad`'e gömülmez. Sunucunun deposunda durur; sunucu onu barındırır ve gösterir.
- Veri girişi formu değiştirmez (zaten öyle, ADR 0411 §3). Veri kaydeder ve görür.

## Karar

1. **Saklama.** Saha fotoğrafı projenin ekidir (`kentos.project_attachment`, ADR 9000 §15). Yüklemeyle gelir
   (parçalı, sürdürülebilir), taranır ve baytlarından türü okunur. Baytları sunucunun nesne deposundadır (`Blobs`).
   Bu depo sunucunun klasörüdür (`KENTOS_BLOB_DIR`) ya da, `KENTOS_S3_BUCKET` verilince, S3 uyumlu bir kovadır (ADR
   0885). Veritabanında saklama da aynı çağrıların arkasına girer (TODOS.md SYNC-03); fotoğrafın yolu bundan etkilenmez.
2. **Başvuru.** Kaydın eki fotoğrafa `asset: "cloud:<ekin kimliği>"` ile başvurur (`kentos_contracts::CLOUD_ASSET`,
   `Attachment::cloud_id`).
   - Ek gömülü bir fotoğraftır (`AttachmentKind::Photo`); okuma ve yazma kuralları (ADR 0743 §8, 0766 §2) aynen geçer.
   - `asset` zaten bir kimlik metnidir; önekli bir değer olarak eklenir. Bu yüzden ne `.kcad` şeması ne de sözleşme
     ve portalın türleri değişir.
   - Kitaplıkta bulunmayan bu kimliğin baytları sunucudandır: `GET …/attachments/{id}`.
3. **Veri girişinin yüklemesi (`attachments::add`).** Veri girişi projeye ek ekleyebilir. Koşulları:
   - Ek fotoğraf olmalı (baytlarından PNG ya da JPEG: `attachments::PHOTOS`).
   - Canlı formlarından birinin ek öğesi fotoğraf almalı (`Reach::takes_photos`).
   Belgeyi ve öbür dosyaları yine nesne yazan ekler.
4. **Açma (`attachments::open`).** İndiren herkes açar. Veri girişi iki fotoğraf türünü açar:
   - kendi eklediklerini;
   - kapsamındaki bir kaydın tuttuğu ve o katmanda fotoğraf okuduğu fotoğrafları.
   Kayıtları kendi okuduğu gibi okur: kapsam dışı kayıt yok, okumadığı ek kesik. Başka her ek ona yoktur (404).
   Projenin ek listesi ona kapalıdır (ADR 0743 §8).
5. **Kaydın yazılması (`changes/cloud_photos.rs`).** Kaydın andığı her `cloud:` ek şunları sağlamalı:
   - projenin eki olmalı ve fotoğraf olmalı; değilse yerinde reddedilir.
   - Veri girişi kayda yalnız kendi yüklediği fotoğrafı yeni bağlar. Kaydın zaten tuttukları kalır. Böylece kayıt,
     başkasının fotoğrafını açmanın yolu olamaz.

6. **Masaüstü (`shell/attachments_cloud.rs`).** Bulutun veritabanı projesinde bir nesneye seçilen dosyalar
   (Öznitelikler'in Ekler'i, formun fotoğraf öğesi) şöyle işlenir:
   - Fotoğraflar (PNG, JPEG) buluta gönderilir: önce yükleme, sonra projenin eki (`kentos_cloud::Cloud::attach_file`).
     Gelince nesneye `cloud:<kimlik>` olarak, tek adımda (“Ekler”) eklenir. Gönderilemeyen nedeniyle söylenir.
   - Belgeler eskisi gibi bağlanır.
   - Gösterilen bulut fotoğrafı sunucudan okunur (`attachment_file`, SHA-256'sıyla denetlenir) ve UI iş parçacığının
     dışında çözülür. Listede “Bulutta saklanan fotoğraf” yazar.
   - Dosya projesi ve yerel çizim eskisi gibi bağlar.
   - Komutun kitaplık denetimi (`cad.entities.set`, `unknown_asset`) `cloud:` fotoğrafı kitaplıkta aramaz; onu sunucu
     yargılar (§5). Bağımsız başvuruda yeni durum: 66 durum.

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS | var | Veri girişi ve formlar veritabanı projesinde |
| Mimari, Harita, Yol | yok | dosya projesi; fotoğraf kitaplığa gömülür ya da bağlanır |
| Masaüstü | var | formun ek öğesinden ve Ekler'den yükleme, başvuruyu yazma, sunucudan okuyup gösterme (§6) |
| Python, MCP, ajan | yok | bu kanallar yerel ya da başsız belgede çalışır; buluta yazan aynı sunucu yollarından geçer |
| Portal | sahibin işi | sunucu yolları hazır (`…/attachments`), portalın arayüzü sahibin kararıyla |

## Sonuçlar

- Veri girişi sahadan fotoğrafı buluta yükler, kaydına bağlar ve yeniden görür. Formun ek öğesindeki en az sayı
  (ADR 0766 Kalan) fotoğrafla karşılanabilir.
- Projenin `.kcad` görüntüsü (`snapshot`) kaydın `cloud:` ekini taşır. Fotoğrafın baytları dosyada değil sunucudadır.
  Masaüstü onu açık bulut projesinde sunucudan okur. Buluttan bağımsız açılan dosyada fotoğraf görünmez.
- Fotoğrafı silen nesne yazar (`attachments::remove`). Silinen fotoğrafı anan kayıt yeniden yazılırken reddedilir
  (“bu projenin eki değil”).

## Doğrulama

- Sunucu, geçici PostGIS'te
  (`project_reach::a_veri_girisi_keeps_its_field_photo_in_the_cloud_and_its_record_names_it`):
  - Veri girişi JPEG yükler, ek olur, kaydı ona başvurur, fotoğrafı açar (aynı baytlar). Düzenleyici de açar.
  - Öbür Veri girişi açamaz (404).
  - Reddedilenler: başkasının fotoğrafını bağlamak, fotoğraf olmayan dosya, projede olmayan ek.
- Sunucu takımı (182), `kentos-forms`, `kentos-contracts`, API'nin bulut dosyası sınamaları yeşil.
- Masaüstü (`cloud::tests::photos`):
  - veritabanı projesinde fotoğraf buluta gider, belge bağlanmaya kalır;
  - gelen yanıt nesneye `cloud:` ekini tek adımda yazar, gönderilemeyen söylenir;
  - gösterme sunucudan okur;
  - dosya projesi eskisi gibi bağlar.
- `cad.entities.set`'in ortak durumları uygulamada ve Python kanalında yeşil.

## Kalan

- ~~S3 deposu~~ (ADR 0885); veritabanı deposu (SYNC-03, sahibin kararı); fotoğrafın küçük resmi.
