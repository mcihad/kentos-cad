---
name: dilim-kapat
description: KentOS'ta bir dilimi (bir maddeyi, düzeltmeyi, refactor adımını) kapatırken izlenecek sıra — biçim, hedefli sınama, bekçiler, belgeler, commit. Bir iş bitti denmeden ve commit atılmadan önce kullanın.
---

# Dilimi kapatma

Bir dilim, sırasıyla aşağıdakiler yapılmadan bitmiş sayılmaz. Koşulmayan adım ve nedeni kullanıcıya söylenir.

Bir düzeltmenin davranışı seçilmeden önce işin kendi ADR'sindeki kural okunur: kabul edilmiş karar çoğu zaman ne
olması gerektiğini söyler (ADR 9401 §3.5'te ilk yazım ADR 0560'la çeliştiği için yeniden yazıldı).

1. **Biçim.** `cargo fmt --all`. Dosyayı sınırın altında tutmak için satır sıkıştırılmaz; dosya bölünür (ADR 9400 §3).
2. **Hedefli sınama.** Yalnız dokunulan crate, tek koşu, ağır iş kilidiyle:
   `scripts/dev/svc.sh heavy cargo test -p <crate> -- <süzgeç> [<süzgeç> …]`. Birden çok süzgeç tek koşuda verilir,
   `--`'dan sonra: cargo `--`'dan önce yalnız bir süzgeç alır, ikincisinde “unexpected argument” deyip hiçbir sınamayı
   koşmaz. Tam takım ve arka arkaya uzun koşular yok.
   - Bütünleşik sınamalar tek programdadır: `--test all <modül>::`.
   - Masaüstüne dokunan dilim ayrıca şu süzgeçleri koşar: `ribbon_tests history::text catalog settings
     other_names source_size shell_boundary` (`-p kentos-desktop --lib`); Mimari'ye dokunan `-p kentos-desktop-arch`'ın sınamalarını.
3. **Komut, araç ya da ayar değiştiyse.** Tarif `docs/kilavuz/09-yeni-is-tarifleri.md` §9.2'dedir; üretilenler:
   `make catalog`, `python3 scripts/python/sdk.py`, `python3 scripts/cad/manifest.py`.
   Kanal × var/yok karar tablosu alanın karar dosyasına yazılır.
4. **Bekçiler.** `make guard` yeşil (bağımlılık yönü, kaynak boyu, modül bağları, CAD manifesti, biçim).
   - Sonuç borudan okunmaz: `make guard | tail` ve `cargo clippy … | grep` hep başarılı döner, kırmızı bekçiyle commit
     geçer (bu dalda üç kez oldu). `make guard && git commit …` yazılır; çıktı kısaltılacaksa önce dosyaya alınır
     (`make guard > "$log" 2>&1 || { tail "$log"; exit 1; }`).
   - Tabandaki bir dosya küçüldüyse taban düşürülür: `python3 scripts/dev/source_size.py --write`.
   - Yeni sınamanın gerçekten yakaladığı bir kez denenir: koda ya da beklenen değere bilerek bir hata konur, sınamanın
     kırmızıya döndüğü görülür, hata geri alınır.
5. **Arayüz değiştiyse resim.** İlgili `screens` sınaması, resim `.run/gui-evidence/` altında; resme yakından bakılır,
   kusur düzeltilir, yeniden çekilir.
6. **Belgeler.** Alanının karar dosyasına (`docs/adr/<alan>.md`, dizini `docs/adr/README.md`) bir madde; gerekiyorsa
   `TODOS.md`'de `[x]` ya da `[~]` (kalanıyla).
7. **Commit.** `git status` ile `??` satırlarına bakılır; yalnız bu dilimin dosyaları eklenir (`git add -A` yok).
   Commit iletisi commit'le aynı komutta yazılır; önceki komuttan kalan bir ileti dosyası kullanılmaz (bir düzeltme
   bu yüzden başka commit'in başlığıyla itildi ve geri alınıp yeniden işlendi). Clippy ile commit `&&` ile bağlanır.
   Başlık İngilizce, ne yapıldığını söyleyen tek cümle, sonunda ADR numarası: `… (ADR 9401)`. Refactor ile
   doğruluk düzeltmesi ayrı commit'tir; doğruluk düzeltmesi, düzeltmeden önce kırmızı olan bir sınamayla gelir.
