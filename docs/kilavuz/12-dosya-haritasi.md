# KentOS CAD kılavuzu — §12 Dosya haritası ve başvuru

> [CLAUDE.md](../../CLAUDE.md)'nin 12. bölümüdür; 4 Kasım 2026'da kılavuz küçültülürken buraya taşındı. Koddaki ve ADR'lerdeki “CLAUDE.md §12…” atıfları bu dosyayı gösterir; bölüm numaraları korunur.

## 12. Dosya haritası ve başvuru

```text
apps/desktop/          masaüstünün çekirdeği (kentos_desktop): kabuk (src/shell), CAD (src/cad) ve sınama kiti (`testing`); Iced + KentOS UI. Yeni dosya katmanının `mod.rs`'ine bildirilir (`src/shell/mod.rs`, `src/cad/mod.rs`), `lib.rs`'e yazılmaz
apps/desktop-arch/     KentOS Mimari'nin paketi (kentos_desktop_arch): stil, tip, malzeme, modül ve seçenek pencereleri, Bina programı, Metraj, çizelgeler, Mimari denetimi, teslim, altlık, IFC (ADR 9199)
apps/kentos-cad/       program (kentos-cad) ve program sınamaları (tests/programs)
apps/ui-showcase/      KentOS UI bileşen vitrini
paket/                 Kurulum paketinin kaynak dosyaları (<kaynak>): fonts/, eklentiler/ (örnek Python işlem aracı ornek-isleme/), betikler/; yerlerini kentos_launch::install söyler (CLAUDE.md §26, ADR 9312)
python/                Python SDK'sı: paket `kentos`, tipli katman `kentos.cad` (katalogdan üretilir), testleri
crates/ui/             KentOS UI bileşen kütüphanesi (kentos-ui)
crates/model-view-ui/  model görüntüleyicisinin Iced bileşeni (kentos-model-view-ui): 3B sahne, görünüş, ağaç, özellikler; tek pencere örneği (ADR 8073)
crates/native/         native belge (domain), ürün komutları (application), araç oturumu (interaction), proje modeli (project), başsız komut konağı (headless), Python eklentisi (python), MCP sunucusu (mcp), ajan (agent), DWG (dwg) ve eklenti konağı (extension-host)
crates/render/wgpu/    native wgpu çizim hattı (Iced bilmez)
crates/render/scene3d/ 3B sahnenin çizicisi (kentos-render-scene3d; kesit düzlemleriyle, ADR 8073 §3)
shaders/wgsl/          paylaşılabilir WGSL ve sürümlü düzen sözleşmesi
crates/shared/         contracts, commands (komut türleri ve katalog), geometry-core, expression, svg-core, formats, ncz, kcad, sheet, num, linalg;
                       digital-project (Dijital Proje Yönetmeliği'nin kural kataloğu, kararları ve profil katmanları; ADR 8062), ifc,
                       scene3d (3B sahne çekirdeği), model-view (model görüntüleyicisinin saf çekirdeği; ADR 8073)
fixtures/              sürümlü ortak test verisi
scripts/               ortak build/fixture araçları
tools/                 bağımsız araçlar (KCAD v2 Python okuyucusu)
docs/adr/              karar ve geçiş kanıtları
docs/perf/             tarihli ölçümler ve ortam sınırlamaları
docs/inventory/        eklenti API kapsamı (arayüz kataloğu catalog/v1/desktop.json'dadır)
docs/baseline/         tarihli başlangıç kayıtları: test, e2e, fixture, vitrin
docs/deps/             bağımlılık kaydı
```

`crates/ui`, `apps/ui-showcase`, `apps/desktop` (ilk kabuk), `crates/native/domain`
(belge, ADR 0020), `crates/native/interaction` (araç oturumu, ADR 0021), `crates/native/application`
(ürün komutları, ADR 0022),
`crates/render/wgpu` ve `shaders/wgsl` (ADR 0019) kuruldu.
Kaldırılan parçaların dosyaları (sunucu, portal, CBS, Harita, Yol, KentOS Launcher) Git geçmişindedir.
