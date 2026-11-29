---
name: resim-cek
description: KentOS'un pencerelerinin ve araçlarının resmini çekip bakmak — hangi sınama hangi resmi çeker, nereye yazılır, nasıl yalnız birini çekersiniz, resme nasıl bakılır. Arayüze dokunan bir dilimin kanıtı, sahibe gönderilecek resim ya da bir görünüm kusurunu ararken kullanın.
---

# Resim çekme

Resimler Git'e eklenmez; `.run/shots/` ya da `.run/gui-evidence/` altına yazılır. Resim yokluğu doğrulama sayılmaz:
çekilen resim açılıp bakılır, kusur düzeltilir, yeniden çekilir.

## Hangi sınama

- **Bir pencerenin kendi resimleri:** o pencerenin `#[ignore]`'lu `screens` sınaması. Bul:
  `git grep -n 'fn screens' -- apps/<paket>/src | grep <pencere>`. Koş:
  `scripts/dev/svc.sh heavy cargo test -p <paket> --lib -j 10 -- <modül>::screens --ignored --nocapture`
  (`kentos-desktop`, modül pencereleri `kentos-desktop-arch|map|road|cbs`). Çıktıdaki `.png` satırları resimlerdir.
- **Araçlar ve sahneler:** `tools_screens` tek sınamadır; yalnız istenen sahneler `KENTOS_SHOTS_ONLY=ad1,ad2`
  (adlar `apps/desktop/src/tests/*_scenes.rs`'tedir). Çıktı `.run/shots/arac-<ad>-<genişlik>.png`.
- **Başlangıç ve Hakkında:** `brand_tests` (`.run/gui-evidence/logo-boyutlari/`).
- **Programlar arası (yüzey matrisi, katman menüsü):** `cargo test -p kentos-cad`'in resim sınamaları.

## Bakma

- Resmi Read ile aç. Tarama, zikzak, ikon ve ince çizgileri büyüterek denetle; sahip kırık çizgiyi görür.
- Açık ve koyu tema, iki genişlik: sınamalar çoğu zaman ikisini de çeker; kusur birinde olabilir.
- Arayüz metni: Türkçe, uygulama adı ve ADR atfı yok, sayılar Türkçe yazımla (`1.234,5`).

## Gerçek pencere

Kullanıcıya dönük kabul gerçek pencerede, gerçek fare ve klavyeyle yapılır: `scripts/usage/real/` (README), ADR 8000.
Sahip Mac'in başındayken girdi verilmez; ekransız `Snapshot` resimleri kullanılır.

## Hız

Bu Mac'te her sınama ikilisinin ilk açılışı Gatekeeper yüzünden uzun sürebilir: süzgeçler tek koşuda verilir
(`-- a b c`), arka arkaya ayrı koşular yapılmaz.
