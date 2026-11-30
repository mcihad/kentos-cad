# ADR 9374: Bloklar'ın kitaplık listesinde klasörü olmayan kitaplık söylenir ve listeden çıkarılır

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-40
  P3).
- **İlgili:** [ADR 0726](0726-block-library-real-size.md) §1 (kitaplıklar, `blok-kitapliklari.json`).

## Bağlam

Ekle › Kitaplık › ‹ Kitaplıklar'da “Bileşen yayınları” ve “Birleşik bileşen yayınları” görünüyordu; yolları
`/private/tmp/kentos-cad-adv04-2026-11-01/…`: 1 Kasım'daki bir kullanım denemesinin geçici klasörleri, kullanıcının
`~/.local/state/kentos-cad/blok-kitapliklari.json` dosyasına yazılmış. Klasörler silinmiş, girdiler ölüydü.

## İnceleme

- Masaüstünün sınamaları kitaplık listesini kullanıcının dosyasına yazmaz: `Library::default()` dosyasızdır, listeyi
  dosyaya yalnız `Library::open(folder)` ile açılan liste yazar; onu yalnız programın açılışı (`launch.rs`) açar, sınama
  değil. Girdileri gerçek pencerede, kullanıcının HOME'uyla yapılmış bir deneme bırakmıştır; gerçek pencere denemeleri
  ayrı bir HOME ile koşar (`scripts/usage/real/`, ADR 8000).
- Klasörü olmayan kitaplık listede sıradan bir satır gibi duruyor, tıklanınca boş açılıyordu.

## Karar

- Kitaplık listesinde klasörü olmayan kitaplık uyarı simgesiyle ve “Klasör bulunamadı: <yol>” sözüyle görünür, yanında
  **Listeden çıkar** durur (sağ tık menüsündeki de kalır); çıkarılan kitaplık dosyadan da kalkar.
- Kullanıcının dosyasındaki iki eski girdi bu düğmeyle çıkarılır; KentOS kullanıcının dosyasını kendiliğinden
  değiştirmez.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Klasörü olmayan kitaplığın sözü ve Listeden çıkar | var | var | var | yok (Bloklar paneli CAD'indir) |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Kitaplık listesi bu cihazın ayarıdır; çizim değişmez. |

## Doğrulama

- Masaüstü `block_library_scenes::tests::a_missing_library_folder_is_said_and_taken_away` (söz, düğme, dosyadan da
  kalkması; dosyasız listenin bir şey yazmaması). Resim `.run/gui-evidence/kullanim-9374/01-kitaplik-bulunamadi.png`.
