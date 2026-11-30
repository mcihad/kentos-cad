# ADR 0769: Denetim satırı formu, sürümünü ve adımı söyler

Durum: Kabul edildi (30 Kasım 2026)
Plan: plan/form.md FORM-ACL-17
İlgili: ADR 0026 (değişiklik komutu, denetim ve olaylar), 0411 (yazma bekçisi), 0766, 0767 (Veri girişi ve iş akışı)

## Bağlam

`project.changes`'in denetim satırı (`kentos.audit_event`) yazanı, isteğin kimliğini, veri revizyonunu ve sayıları
(oluşturulan, değişen, silinen, meta) tutuyordu. Bir yazmanın hangi formun hangi yayınıyla yapıldığını ve hangi iş
akışı adımının atıldığını tutmuyordu (kod incelemesi, 30 Kasım 2026: `changes.rs`).

Plan FORM-ACL-17 şunları ister: yazan kişi, formun sürümü, verinin farkı, adım ve zaman. Bunların hiçbiri sır
içermemelidir. Yazanı, zamanı ve revizyonu satır zaten tutuyor; verinin farkı olay kaydındadır (ADR 0026). Eksik olan,
formun sürümü ve adımdır.

Sahibin kararı (30 Kasım 2026): “Devam et”, listedeki sıradaki madde.

## Karar

- Bekçi (`guard_forms`), bir kaydı yargılayan formları sayar (`changes/forms_used.rs`):
  - Veri girişinin yazdığı kayıtta, yazmanın geçtiği form (kuralı uygulayan önce) sayılır.
  - Herkesin yazdığı kayıtta, kuralını uygulayan her form sayılır.
  - Her form son yayınının sürümüyle ve yargıladığı kayıt sayısıyla yazılır.
- Atılan her adım (ADR 0767) da yazılır: kaydın kimliği, form, sürüm, adımın adı, eski ve yeni durum.
- Satırın ayrıntısına iki anahtar eklenir; ikisi de yalnız bir şey varsa yazılır:
  - `forms`: `[{ form, release, records }]`;
  - `steps`: `[{ record, form, release, step, from, to }]`.
- Kaydın hiçbir değeri satıra girmez, adımın gerekçesi de girmez: gerekçe kişisel bilgi taşıyabilir. Değerler olay
  kaydındadır ve yetkiyle okunur.

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS | var | formlar ve bekçi veritabanı projesinde |
| Mimari, Harita, Yol | yok | dosya projesinin revizyonu formla yargılanmaz |
| Masaüstü, Python, MCP, ajan, eklenti | var | hepsinin buluta yazması aynı komuttan geçer; satırı sunucu yazar |

## Sonuçlar

- Denetimci bir yazmanın hangi formun hangi yayınıyla yapıldığını ve kaydın akışta hangi adımdan geçtiğini satırdan
  okur.
- Satırı okuyan bir uç yok; kurumun yöneticisi veritabanından okur. Portalda bir denetim görünümü ayrı bir iştir.

## Doğrulama

- `project_workflow::a_veri_girisi_sends_by_a_step_and_the_centre_decides`: “Gönder”den sonraki satırda
  `forms: [{ form: "ariza", release: 1, records: 1 }]` ve adım var; kaydın açıklaması satırda yok.
- Sunucu takımı (181) yeşil.
