# ADR 0768: İlişkinin silme kuralı sunucuda da uygulanır

Durum: Kabul edildi (30 Kasım 2026)
Plan: plan/form.md FORM-REL-05
İlgili: ADR 0405 (projenin ilişkileri ve silme kuralları), 0409 (çoktan çoğa), 9135 (üst anahtarla bağ), 0440 (alt
kayıt formla)

## Bağlam

Projenin ilişkisinin silme kuralı (`on_delete`) dört türlüdür:
- `keep`: bağ kalır;
- `unlink`: alt kaydın bağı boşaltılır;
- `cascade`: alt kayıtlar üst kayıtla birlikte silinir;
- `restrict`: alt kaydı olan üst kayıt silinmez.

Bu kural yalnız masaüstü belgesinde uygulanıyordu (`relation_follow.rs`). Belge, üst kaydı silen adıma alt kayıtların
silinmesini ya da bağlarının boşaltılmasını ekler; `restrict`'i komut reddeder. Eşitleme bunları üst kaydın silinmesiyle
aynı komutta gönderir.

Kod incelemesinde (30 Kasım 2026) bulunan: sunucunun kayıt yolunda (`project.changes`) bu kural hiç yoktu. Başka bir
istemci ya da doğrudan API üst kaydı tek başına silerse, alt kayıtlar silinmiş bir kaydı tutar hâlde kalıyordu.
`restrict` sunucuda hiç yoktu.

Sahibin kararı (30 Kasım 2026): önerilen sıra onaylandı (“Tamam başla”).

### Üreticilerin çözümleri

- **GeoPackage:** ilişkili tablolar eklentisi (OGC 18-000) bağı bir eşleme tablosunda (`base_id`, `related_id`) tutar.
  Silmenin ne yapacağını tanımlamaz; bunu veritabanının yabancı anahtarlarına bırakır.
- **PostgreSQL:** yabancı anahtarlar `ON DELETE RESTRICT | CASCADE | SET NULL` ile bu dört kuralın üçünü veritabanında
  uygular (ADR 0590'daki bağlantı tablosu `ON DELETE CASCADE` kullanır).

**KentOS kararı:** projenin nesneleri tek bir `kentos.feature` tablosunda, öznitelikleri JSON'dadır. Bu yüzden kural
yabancı anahtarla değil, komutun bekçisiyle uygulanır. Sunucu takibi kendisi yapmaz; komutun bıraktığını yargılar.

## Karar

1. **Ne denetlenir:** bir komut üst kaydı silerse, komut uygulandıktan sonra o üst kaydı tutan alt kayıt kalmamalıdır
   (`changes/relations_kept.rs`). Kural `keep` değilse:
   - `restrict`: tutan alt kayıt varken silme reddedilir.
   - `cascade`: alt kayıtlar aynı komutla silinmeli.
   - `unlink`: alt kayıtların bağı aynı komutla boşaltılmalı.
   Aynı komutta silinen ya da bağı başka yere çevrilen alt kayıt, artık tutmaz. Bu komutta yeni yazılan ve silinen
   üst kaydı tutan alt kayıt da sayılır.
2. **Belgeyle aynı kural:** sunucu belgenin takibiyle aynı şeyi kabul eder.
   - Kilitli alt katmanın kaydı bağını korur (belge onu değiştirmez).
   - Üst anahtarla bağda, aynı kodu başka bir üst kayıt hâlâ tutuyorsa, o kodu tutan alt kayıtlar kalır (ADR 9135).
   - Çoktan çoğa alanda bağ `;` ile ayrılmış listedir. Alt kayıt silinen üst kaydı listesinden çıkarınca tutmaz
     (ADR 0409).
3. **Tek kural:** alt kaydın neyi tuttuğu ortak çekirdektedir (`kentos_forms::relation_links`: `holds_code`,
   `parent_code`). Masaüstü belgesinin takibi de artık bu işlevi kullanır; kendi kopyası (`holds_id`) silindi.
4. **Ret:** `invalid_at("features[i]")` ile, ilişkinin adı, alt katman ve kalan alt kayıt sayısıyla verilir. Ne
   yapılacağını da söyler: “Önce alt kayıtları silin ya da bağlarını koparın”, “Alt kayıtları da aynı komutla silin”.

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS | var | ilişkiler veritabanı projesinde, sunucuda |
| Mimari, Harita, Yol | yok | dosya projesi; revizyon bütün yazılır, ilişkileri belge izler |
| Masaüstü, Python, MCP, ajan, eklenti | var | hepsi belgenin silme komutunu çalıştırır; takip adımda, sunucu yargılar |

## Sonuçlar

- Sunucudaki veride silinmiş bir üst kaydı tutan alt kayıt kalmaz. Bunun iki istisnası, belgenin de bilerek bıraktığı
  durumlardır: kilitli alt katman ve hâlâ tutulan kod.
- Doğrudan API kullanan bir istemci, takibi komutuna kendisi eklemelidir. Ret ona neyi eklemesi gerektiğini söyler.
- Üst kaydın anahtar değeri değişince alt kayıtların sahipsiz kalması bu ADR'nin kapsamında değildir (Kalan).

## Doğrulama

- Sunucu, geçici PostGIS'te (`project_relations_kept`):
  - `restrict`: üst kaydı tek başına silmek reddedilir; bağı aynı komutta boşaltılınca ve ikisi birlikte silinince
    geçer.
  - `cascade` ve `unlink`: takipsiz silme reddedilir, takiple geçer.
  - `keep`, hâlâ tutulan kod ve kilitli alt katman geçer; kodun son tutanının silinmesi reddedilir.
  - Denetim kapatılınca üç sınama da kırmızı.
- Sunucu takımı (181) yeşil.
- `kentos-domain`, `kentos-forms`, uygulamanın `cad.entities.delete`, `cad.forms.*` ve `cad.relations.*` ortak durumları,
  masaüstünün ilişki ve form sahnesi sınamaları yeşil.

## Kalan

- Üst kaydın anahtar değerinin değişmesiyle sahipsiz kalan alt kayıtlar (ADR 9135'in kodu).
- Çokluk (`min`/`max`) ve benzersizlik kuralları sunucuda (FORM-REL-05'in kalanı).
