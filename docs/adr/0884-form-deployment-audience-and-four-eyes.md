# ADR 0884: Formların dağıtımı sunucuda: kitle ve dört göz

> Numara notu: bu ADR önce 0771 numarasıyla yazıldı. O numara mimarinin ADR'sindeydi (yapı parçaları), 0884'e taşındı.
> Göç 0054'ün yorumu eski numarayı anar; uygulanmış göçün sağlama toplamı değişmesin diye dokunulmadı.

Durum: Kabul edildi (30 Kasım 2026); sunucu dilimi ve masaüstünün Paylaş › Formlar sekmesi (§4).
Plan: plan/form.md FORM-ACL-04, FORM-DEC-04 (A), FORM-DEC-12, FORM-WORK-03
İlgili: ADR 0411 (form izinleri), 0550 (çözücü), 0767 (adımın yargısı), 0769 (denetim satırındaki adımlar)

## Bağlam

Canlı her form, projedeki her Veri girişine açıktı. Daraltmanın tek yolu formun kapsam ifadesiydi
(`Sorumlu = @kullanici_eposta`). Formun kime yayınlandığını söyleyen bir yer yoktu (FORM-ACL-04).

ADR 0767'den beri Veri girişi yalnız gönderir; kararı (onay, geri gönderme) merkez verir. Ama merkezde kaydı gönderen
düzenleyici, kendi gönderdiği kaydı kendisi onaylayabiliyordu (FORM-DEC-12'nin “dört göz” sorusu).

Sahibin kararları (30 Kasım 2026):
- **Form kitlesi:** “Sunucuda dağıtım kaydı”. Formun kime açık olduğu bulutun kendi kaydında tutulur, `.kcad`'e girmez
  (FORM-DEC-04'ün A önerisi).
- **Dört göz:** “Proje ayarıyla isteğe bağlı”. Açıksa sunucu, kaydı gönderen kişinin onun kararını vermesini reddeder;
  kimin gönderdiğini denetim satırındaki adımdan okur.

## Karar

### 1. Dağıtım kaydı ve komutu

- Projenin satırında yeni bir sütun: `kentos.project.form_deployment` (göç 0054). Sözleşmesi
  `kentos_contracts::FormDeployment`:
  - `fourEyes`;
  - `audiences: [{ form, users }]`: formun kimliği ve onu kullanan kişilerin kullanıcı kimlikleri.
  Adı geçmeyen form her Veri girişinindir. Çoğaltma ve dönüştürme bu kaydı taşımaz; kişilere verilen haklar
  kopyalanmaz.
- `project.forms.deploy` v1 dağıtımı bütün olarak yazar. Yayımlama yetkisi (`forms.publish`) ister. Adı geçen formlar
  projenin olmalı. Biçimi denetlenir: en çok 100 form, form başına en çok 1000 kişi, aynı form iki kez geçemez,
  kimlikler UUID olmalı. Denetim satırı dört gözü ve form başına kişi sayısını tutar; kişilerin kimlikleri satıra
  girmez.
- `GET …/projects/{project}/forms/deployment` dağıtımı okur. Formu tasarlayan ya da yayımlayan okur. Veri girişi
  okuyamaz: öbür formların kitlesi onun bilgisi değildir.

### 2. Kitle

- Kitlesinde olmadığı form, Veri girişi için geri çekilmiş sayılır (`form_deployment::for_caller`). Bu her yerde
  geçerlidir: okuma (`reading_of`) ve yazmanın bekçisi aynı ayarı alır.
- Form silinmez, geri çekilmiş sayılır. Böylece bütün canlı formları onun olmayan katman ona kapalıdır (hiçbir şey
  okumaz, yazamaz). Formu hiç olmayan katman ise serbesttir; ikisi karışmaz.

### 3. Dört göz

- Bir adım “karar” sayılır: ilk durumdan ya da bir taslak durumundan atılmayan adım, yani gönderilmiş kayıtla ilgili
  adım (`StepTaken::decision`).
- Dört göz açıkken, kararı kaydı en son adımla şimdiki durumuna götüren kişi atamaz. O kişi, denetim satırının
  `steps`'inden okunur (ADR 0769, `form_deployment::last_stepper`). Reddedilen kişiye nedeni söylenir.
- Kaydı sunucuda hiçbir adım bu duruma getirmediyse (örneğin yeni kayıt) kısıt yoktur.

### 4. Masaüstü: Paylaş › Formlar

- Bulut projesinin Paylaş penceresinde üçüncü sekme **Formlar** (`shell/cloud/share_forms.rs`). Şu durumda görünür:
  pencere açık projede açılmış, hesap formları yayımlayabiliyor ve çizimde yayımlanmış form var.
- Sekme açılınca dağıtım okunur (`kentos_cloud::Cloud::form_deployment`). Gösterilenler:
  - dört göz anahtarı;
  - her yayımlanmış form için “Her Veri girişi kullanır”;
  - kaldırılırsa projenin Veri girişi rolündeki kişileri, tek tek işaretlenir.
- **Kaydet** dağıtımı bütün olarak `project.forms.deploy` ile gönderir. Sunucunun cevabı sekmede gösterilir,
  pencerenin satırı “Formların dağıtımı kaydedildi.” der. Ret pencerenin satırında söylenir.

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS | var | formlar ve Veri girişi veritabanı projesinde |
| Mimari, Harita, Yol | yok | dosya projesi; Veri girişi ve dağıtım yok |
| Python | var | SDK'nın sunucu komutu (`kentos.cad.project.forms`) |
| MCP, ajan | yok | sunucu komutlarını göndermezler; yerel ya da başsız belgede çalışırlar |
| Eklenti | yok | eklenti belgeye yazar; dağıtım belgenin değil sunucunun kaydı |
| Masaüstü | var | Paylaş › Formlar (§4) |

## Sonuçlar

- Kurum bir formu yalnız seçtiği Veri girişlerine açar. Öbürleri o formun katmanını görmez.
- Dört göz açıkken kayıt, gönderenden başka biri karar vermeden onaylanmaz.
- Masaüstü yerel çözücüsünü dağıtımsız kurar; sunucu otoritedir. Kitlesi dışındaki kişinin yazması sunucuda reddedilir.

## Doğrulama

- Sunucu, geçici PostGIS'te:
  - `project_reach::a_form_s_audience_leaves_it_out_for_a_veri_girisi_outside`:
    - düzenleyicinin dağıtımı ve bilinmeyen form reddedilir; yönetici yazar ve okur, Veri girişi okuyamaz;
    - kitledeki Ali iki kaydını görür, dışarıdaki Ayşe hiç görmez ve yazamaz.
  - `project_workflow::dort_goz_keeps_the_decision_from_the_one_who_sent`: gönderen düzenleyicinin onayı reddedilir,
    ikinci düzenleyici onaylar; dört göz kapalıyken gönderen onaylar.
- Sunucu takımı (184), `kentos-commands` (katalog yeniden üretildi), `kentos-contracts`, API (yol açıklaması yeniden
  yazıldı), Python'un katalog sınamaları yeşil.
- Masaüstü (`share_forms_tests`):
  - sekme okur, dört gözü ve formun kişisini işaretler, gönderir, cevabı gösterir;
  - yayımlama yetkisi ya da yayımlanmış form yokken sekme yok.
  Paylaş ve bulut sınamaları ile kesişen sınamalar (289) yeşil. Resimler, iki tema ve iki genişlik:
  `.run/shots/bulut-paylas-formlar-{1440x900,1100x650}[-acik].png`; bakıldı.

## Kalan

- Adım başına rol (FORM-DEC-12'nin ince hâli).
- Görev ataması (bölge, süre) ve görev listesi (FORM-WORK-14).
