# ADR 0766: Veri girişi formuyla kayıt açar ve ek ekler

Durum: Kabul edildi (30 Kasım 2026)
Plan: plan/form.md FORM-ACL-05, FORM-WORK-07, FORM-MOBILE-08
İlgili: ADR 0411 §2, §5 (Veri girişi rolü; bu ADR onun "nesne oluşturmaz" kuralını değiştirir), 0743 §8 (Veri
girişinin okuduğu ekler), 0764 (yazma kuralı tek yerde), 0765 (rol matrisi)

## Bağlam

Kod incelemesinde (30 Kasım 2026) bulunanlar:
- Sunucu Veri girişinin yalnız var olan kaydı güncellemesine izin veriyordu (`changes.rs`: "Veri girişi nesne oluşturmaz
  ve silmez"). Eklerin değişmesini de reddediyordu (`form_guard.rs` `entry_write`: "ekleri değişmez").
- Formun ek öğesi en az sayı isteyebiliyordu (`form_attachments_few`, hata). Böyle bir formda Veri girişi kaydı hiç
  kaydedemiyordu: ek ekleyemediği için en az sayıya hiç ulaşamıyordu.
- Sahada veri toplamanın temeli, yeni bir kayıt (hasar noktası, arıza) açmak ve ona fotoğraf ya da belge eklemektir.
  Bu, bulutta yapılamıyordu.

Sahibin kararı (30 Kasım 2026): önerilen sıra onaylandı ("Tamam başla"). Kural, ADR 0411 §2'nin eski kuralını değiştirir.

### Üreticilerin çözümleri

- **Veri toplama uygulaması** (QFieldCloud, [izinler ve roller](https://docs.qfield.org/reference/qfieldcloud/permissions/)):
  - *Reporter* rolü sahada yeni kayıt toplar, var olanı düzenleyemez ve silemez.
  - *Editor* rolü oluşturur, günceller ve siler.
  Kayıt toplamak, düzenlemekten ayrı bir haktır.
- **Kurumsal CBS sunucusu** (ArcGIS Enterprise, [editor permissions for feature services](https://enterprise.arcgis.com/en/server/11.1/publish-services/linux/editor-permissions-for-feature-services.htm)):
  - Ekleme, güncelleme ve silme ayrı işlemlerdir.
  - Geometrinin güncellenmesi ayrıca kapatılabilir ("yalnız öznitelik").
  - Ek, ekleme ya da güncelleme hakkıyla eklenir.
  - İzin verilmeyen işlem sunucuda hata döndürür; istemci düğmeyi kapatsa da kapatmasa da.

**KentOS kararı:** Veri girişi, katmanın canlı formuyla kayıt toplar ve var olan kaydı yine formla düzenler. Silmez,
şekil değiştirmez. Ek ekler ya da kaldırır, ama yalnız formunun ek öğesinin aldığı türden. Kural, her yazma yolunda
sunucudadır.

## Karar

### 1. Yeni kayıt

Veri girişi yeni bir kayıt açabilir. Kural ortak çekirdektedir (`kentos_forms::entry_create_refusal`) ve sırayla şunlara
bakar:
1. Katmanı canlı bir form yazmalı (yayımlanmış ve geri çekilmemiş). Yoksa `NoForm`.
2. Nesne bir kayıt olmalı: nokta, çizgi, çoklu çizgi, çokgen ya da şekilsiz kayıt. Yazı, ölçü, blok, daire gibi nesneler
   kayıt değildir (`NotARecord`).
3. Verdiği alanlar formlarının gösterdikleri olmalı. Değilse, ad sırasıyla ilk gizli alan (`Hidden`).
4. Ekleri formlarının ek öğesinin aldığı türden olmalı (`Attachment`, §2).

Sunucu bunlara ek olarak iki şeye bakar:
- Kayıt formun kapsamı içinde kalmalı (örneğin `Sorumlu = @kullanici_eposta`). Kapsam dışına kayıt açılmaz.
- Kayıt, formdan yeni bir kayıt olarak geçmeli: formun öntanımlıları boş alanlara konur, zorunlu alanlar ve kurallar
  denetlenir (`Judge::entry_create`).

Kuralları zorunlu olan formlar her yazıcıya olduğu gibi Veri girişine de uygulanır.

İlişkili kayıtlar öğesinde Veri girişi alt kaydı yalnız şu durumda ekler: alt katmanın canlı formu var ve bu form
ilişkinin alanını gösteriyor. Yeni alt kayıt bağını taşır; bağlamak ve bağı koparmakla aynı kural. Silmek kapalıdır
(`noDelete`).

### 2. Ekler

Veri girişi bir kaydın eklerini değiştirebilir (`kentos_forms::entry_attachments_refusal`):
- Eklediği ya da kaldırdığı her ek, formlarının ek öğesinin aldığı türden olmalı: her ek, yalnız fotoğraf ya da
  fotoğraf olmayan (belge ve adres). Okuma kuralıyla aynıdır (ADR 0743 §8).
- Sıranın değişmesi ekleme ya da kaldırma sayılmaz. Notu değişen ek ise yeni bir ektir.
- Okumadığı ekler yazınca korunur (`form_guard::merged`): gönderdiği listenin arkasına saklanan sırayla eklenir.

### 3. Yollar

- **Sunucu (`project.changes`):** Veri girişi `Create` ve `Update` gönderir. `Delete` ve `Edit` reddedilir. Yeni kaydın
  sırası §1'in, değişikliğin sırası şudur:
  1. eklerin kuralı;
  2. kapsam;
  3. öznitelik ve ek dışında bir şey (şekil, katman, görünüş, etiket) değişmemeli;
  4. formun yazma kuralı.
- **Masaüstü belgesi (`integrity.rs`, `AttributesOnly`):** aynı ortak kuralı sorar. Yeni kayıt ve ek değişikliği geçer;
  silme ve şekil değişikliği reddedilir. Kapsam ve formun kendi yargısı sunucunundur.
- **Eşitleme:** eşitleme durum tabanlıdır (ADR 0026, 0040). Formu henüz doldurulmamış yeni bir nokta sunucuda
  reddedilirse ("Yeni kayıt formdan geçmedi … Formu doldurup kaydedince yeniden gönderilir"), değişiklik bekler. Form
  kaydedilince kayıt bütün değerleriyle yeniden gönderilir.

### 4. Gömülü fotoğraf

Bir kayda gömülü fotoğraf (`Attachment::asset`) projenin kitaplığındaki bir varlıktır ve projenin ayarında durur. Ayarı
yazmak `project.edit` ister; Veri girişinde bu yetki yoktur. Bu yüzden Veri girişi bulutta bugün şunları ekleyebilir:
- adres ve dosya bağlantısı;
- kitaplıkta zaten olan bir fotoğraf.

Sahadan yeni fotoğraf yüklemek için fotoğraf projenin eki olarak (`kentos.project_attachment`, taranmış, sürdürülebilir
yükleme) saklanmalı ve kayıt ona başvurmalıdır. Bunun için kaydın ek sözleşmesine yeni bir kaynak türü gerekir. Bu
sözleşme portalın türlerine de üretilir; sahibin kararıyla ayrı bir dilimde yapılacak (Kalan).

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS | var | Veri girişi rolü veritabanı projesindedir |
| Mimari, Harita, Yol | yok | dosya projesidir; Veri girişi yoktur (ADR 0411 §5) |
| Masaüstü | var | belgenin kuralı aynı çekirdekten |
| Python, MCP, ajan | yok | Veri girişi bulut rolüdür; bu kanallar yerel ya da başsız belgede tüm hakla çalışır. Buluta yazan her istemci sunucunun aynı bekçisinden geçer |
| Eklenti | yok | eklenti belgeye yazar; bulut rolü belgenin kuralıyla gelir |

## Sonuçlar

- Veri girişi sahada kayıt toplar. Ek öğesi en az sayı istiyorsa, bunu bağlantı ya da kitaplık fotoğrafıyla karşılar.
  Yeni fotoğraf yüklemek §4'ün işini bekler.
- ADR 0411 §2'nin "nesne oluşturmaz" kuralı ve §5'in "yeni nesneyi reddeder" sözü bu ADR'yle değişti. Silme ve şekil
  değiştirme kuralı aynı kaldı.
- ADR 0764'ün ve 0765'in bağımsız başvuruları yeni kurala göre üretildi. Bu bir kural değişikliğidir, sınamaya
  uydurma değildir:
  - `child_writes_cases.py`: yeni kayıt ve ek bölümleri; silmenin reddi `noDelete` adını aldı.
  - `role_routes_cases.py`: Veri girişi formun gösterdiği alanlarla bina ekler; gösterilmeyen alanla ekleyemez.

## Doğrulama

- `.run/py/bin/python scripts/fixtures/child_writes_cases.py --check`:
  - 20 sunma, 20 yazma, 22 yeni kayıt, 12 ek durumu;
  - eski 40 durumdan yalnız sunmanın oluşturma beklentisi değişti.
- `python3 scripts/fixtures/role_routes_cases.py --check`: 55 durum.
- `cargo test -p kentos-forms`: ortak durumlar ve birim sınamaları.
- Sunucu, geçici PostGIS'te:
  - `project_reach::a_veri_girisi_makes_a_record_through_its_form_within_its_scope`: kendi kaydı açılır ve okunur.
    Reddedilenler: kapsam dışındaki kayıt, gösterilmeyen alan, yazı, formsuz katman, silme. Belge alan formda adres
    eklenir, fotoğraf reddedilir.
  - `project_roles` matrisi.
- Masaüstü: Veri girişi yol formundan bakım kaydı açar (`road_form_tests`). Form sahneleri ve ilişkili kayıtlar
  sınamaları yeşil.

## Kalan

- ~~**Sahadan yeni fotoğraf yükleme (§4).**~~ Sunucu dilimi ADR 0883'te (bulutta saklanan ek, `cloud:<kimlik>`);
  masaüstü dilimi orada Kalan.
- Formun ek öğesi en az sayı istiyor ve kayıt yalnız fotoğraf alıyorsa, Veri girişi bunu bugün yalnız kitaplıktaki
  fotoğrafla karşılar. Ön denetim bunu henüz söylemiyor.

## Sonraki not (1 Aralık 2026): kaçan sınama

Bu ADR'nin commit'i (de1e789d5) `kentos-native-application`'ın sınamalarını koşmamıştı. Oradaki
`object_policy::a_data_entry_changes_attributes_alone` eski kuralı tutuyordu: `AttributesOnly` belgede formun yazdığı
katmana `cad.point.create`'in reddedilmesini bekliyordu. `integrity.rs` §3'ün kuralıyla yeni kaydı geçirdiğinden sınama
de1e789d5'ten beri `main`'de kırmızıydı. Kod bu ADR'ye uyuyor; sınama kurala göre yeniden yazıldı
(`a_data_entry_makes_records_but_never_moves_or_deletes`):
- Reddedilenler: formun yazdığı katmana daire (`NotARecord`), formu olmayan katmana nokta (`NoForm`), formun göstermediği
  alanla nokta (`Hidden`), taşıma ve silme. Her biri nedeniyle reddedilir, belge yazılmaz.
- Formun yazdığı katmana formun gösterdiği alanla nokta açılır. Var olan kaydın özniteliği yazılır.

`ObjectPolicy::AttributesOnly`'nin ve masaüstünün `apply_role_policy`'sinin belge yorumları da yeni kurala çevrildi.
