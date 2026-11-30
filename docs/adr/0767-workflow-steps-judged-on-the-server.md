# ADR 0767: İş akışının adımı sunucuda yargılanır

Durum: Kabul edildi (30 Kasım 2026)
Plan: plan/form.md FORM-WORK-02, FORM-WORK-03
İlgili: ADR 0428 (kaydın iş akışı), 0429 (geçmiş), 0432 (taslak durumlar), 0411 (yazma bekçisi), 0766 (Veri girişi
kayıt açar)

## Bağlam

Kod incelemesinde (30 Kasım 2026) bulunanlar:
- Sunucuda iş akışı adımı yoktu. `cad.forms.transition` yalnız belgede çalışır: durumu, geçmişin satırını ve notları
  yazar, eşitleme kaydı `project.changes` ile gönderir.
- Sunucu bu güncellemeyi sıradan bir yazma gibi yargılıyordu. Durum alanı formda salt okunur olduğu için Veri girişinin
  “Gönder” adımı bulutta “salt okunur alan” diye reddediliyordu. Kuralı uygulayan formda düzenleyicinin adımı da aynı
  sebeple reddediliyordu.
- Kuralı uygulamayan formda ise düzenleyici durumu doğrudan istediği gibi yazabiliyordu (bu bilinçli: §3).
- Kimin hangi adımı atabileceği hiçbir yerde denetlenmiyordu.

Sahibin kararı (30 Kasım 2026): önerilen sıra onaylandı (“Tamam başla”). Adımın kişiye göre ayrıntılı rolleri ve “dört
göz” ilkesi (FORM-DEC-12) sahibin ayrı kararıdır. Bu ADR, ek sözleşme alanı gerektirmeyen güvenli öntanımlıyı kurar.

### Üreticilerin çözümleri

- Kurumsal CBS sunucusunda alan düzenlemesi ve onay ayrı izinlerdir. Onay akışı sunucuda ya da iş akışı aracında
  yürür; istemcinin düğmesi güvenlik sayılmaz (ADR 0766'nın kaynakları).
- Veri toplama uygulamasında (ADR 0766) toplayan rol kaydı gönderir; düzenleyen ve yöneten rol kararı verir.

**KentOS kararı:** sunucu, durum alanını değiştiren her yazmayı bir adım olarak yargılar. Adımı yazan masaüstünün
komutudur; sunucu adımı yeniden hesaplamaz, yalnız yargılar. Adım hesabı tek yerde kalır.

## Karar

### 1. Adımı tanımak

Ortak çekirdekte `Prepared::step_seen` vardır. Bir yazmada kaydın durumu (boşsa ilk durum) değiştiyse, iş akışının o
durumdan yeni duruma giden ilk adımı bulunur. Böyle bir adım yoksa yazma reddedilir: “bu iki durum arasında adım yok”.

### 2. Adımın kuralları

Kural `Prepared::step_refusal`'dadır:
- **Kim:** Veri girişi yalnız ilk durumdan ya da bir taslak durumundan (`drafts`) adım atar. Sahadaki kişi gönderir;
  gönderilmiş kayıtla ilgili kararı (onay, geri gönderme) merkez verir. Bu öntanımlıdır; adım başına rol FORM-DEC-12'yle
  gelecek.
- **Kilitli kayıt:** kilitli durumdaki kayıtta adımla yalnız adımın yazdıkları (durum, geçmiş, notlar) ve gerekçe
  değişir.
- **Geçerlilik:** `valid` adım, formun hatası olan kaydı reddeder. Hesaplar tamamlanır, gönderme anının denetimleri de
  sorulur.
- **Gerekçe:** `reason` adım, gerekçesi boş kaydı reddeder.

Kaydın geri kalanı, adımın yazdıkları geri alınarak (`without_step`: durum, geçmiş, notlar, gerekçe) her yazma gibi
yargılanır. Böylece Veri girişinin yazma kuralı, kapsam ve uygulanan formun kuralları adımda da geçer. Saklanan kayıt,
istemcinin gönderdiğidir: durumu, geçmişin satırı ve notları komutun yazdığı gibi.

### 3. Hangi yazıcıya

Formların bekçisinin seçimi her yerde aynıdır (ADR 0411 §4):
- Veri girişinin her yazması adımla yargılanır.
- Öbür yazıcıların yazması, yalnız kuralları uygulayan (`enforce`) iş akışlı formda yargılanır.
- Kuralı uygulamayan formda düzenleyicinin öbür yolları serbesttir (ADR 0428 §2). Durumu yalnız adımlarla değişsin
  isteyen kurum formun kurallarını uygular.

### 4. İş akışının alanları formundur

Çözücü (`kentos_forms::reach`), canlı formun iş akışının alanlarını da formun gösterdikleri sayar: durum, geçmiş, notlar
ve her adımın gerekçesi. Bu alanlar formda öğe olarak bulunmasa da Veri girişi onları okur ve adımla yazar. Okuma kuralı
da (ADR 0550) böyledir: Veri girişi geri gönderilen kaydın gerekçesini ve geçmişini görür.

### Modüller ve kanallar

| | Var mı | Gerekçe |
|---|---|---|
| CBS | var | iş akışlı form veritabanı projesinde, sunucuda |
| Mimari, Harita, Yol | yok | dosya projesi; dosyanın kaydı yazanındır, Veri girişi yoktur (ADR 0411 §5) |
| Masaüstü | var | adımı `cad.forms.transition` yazar, eşitleme gönderir, sunucu yargılar |
| Python, MCP, ajan | var | aynı komut (ADR 0428 §2); buluta giden yazma aynı bekçiden geçer |
| Eklenti | var | `run`/`call` ile aynı komut |

## Sonuçlar

- Veri girişi bulutta kaydını gönderir. Gönderilmiş kaydı onaylayamaz, geri gönderemez.
- Kuralı uygulayan formda merkezin adımları da kurallarıyla yargılanır. Kilitli kayıt adımla değişmez, gerekçesiz geri
  gönderme olmaz.
- Geçmişin satırını istemci yazar (an, kişi). Sunucu satırın doğruluğunu denetlemez; yazanı denetim kaydı ve olaylar
  tutar (ADR 0026). Satırın sunucuda yazılması ve “dört göz” ilkesi Kalan'dadır.

## Doğrulama

- Sunucu, geçici PostGIS'te (`project_workflow`):
  - Veri girişi “Gönder”i atar. “Onayla”sı, adımı olmayan durum değişikliği ve geçersiz kayıtla “Gönder”i reddedilir.
  - Kuralı uygulayan formda kilitli kaydın açıklaması değişmez. Gerekçesiz “Geri gönder” reddedilir, gerekçeyle geçer.
    Taslağa dönen kaydı Veri girişi yeniden gönderir.
  - Kuralı uygulamayan formda düzenleyici serbesttir.
  - Adımın yargısı kapatılınca iki sınama kırmızı.
- `python3 scripts/fixtures/reach_cases.py --check`: 27 durum, yenisi iş akışının alanları. Eski durumların beklentisi
  değişmedi.
- Sunucu takımı (178), `kentos-forms`, `kentos-domain`, masaüstünün form sınamaları yeşil.

## Kalan

- Adım başına rol ve gözden geçirenin ayrılığı (FORM-DEC-12, “dört göz”).
- Geçmişin satırını sunucunun kendi anı ve doğrulanmış kişisiyle yazması.
- Adımın anlık görüntüsünün sunucuda doğrulanması (FORM-WORK-06).
