# KentOS CAD kılavuzu — §12 Dosya haritası ve başvuru

> [CLAUDE.md](../../CLAUDE.md)'nin 12. bölümüdür; 4 Kasım 2026'da kılavuz küçültülürken buraya taşındı. Koddaki ve ADR'lerdeki “CLAUDE.md §12…” atıfları bu dosyayı gösterir; bölüm numaraları korunur.

## 12. Dosya haritası ve başvuru

```text
apps/portal/           bulut portalı (ADR 9000): React + TanStack + shadcn/ui + ReUI (ADR 9005); sözleşme türleri src/api/generated (ts-rs)
apps/api/              kentosd: HTTP/WS, auth ve yönetim CLI
apps/desktop/          masaüstünün çekirdeği (kentos_desktop): kabuk (src/shell), CAD (src/cad; Harita ile Yol'un ortak arazi işi dahil), her modülün ortak CBS ve veri altyapısı (src/gis: veri katmanları, kaynaklar, işlem kutusu, raster, nokta bulutu, formlar …) ve sınama kiti (`testing`); Iced + KentOS UI. Yeni dosya katmanının `mod.rs`'ine bildirilir (`src/shell/mod.rs`, `src/cad/mod.rs`, `src/gis/mod.rs`), `lib.rs`'e yazılmaz; her modül kökten eskisi gibi anılır (`crate::blocks`)
apps/desktop-arch/     KentOS Mimari'nin paketi (kentos_desktop_arch): stil, tip, malzeme, modül ve seçenek pencereleri, Bina programı, Metraj, çizelgeler, Mimari denetimi, teslim, altlık, IFC (ADR 9199)
apps/desktop-cbs/      KentOS GIS'in (CBS) paketi (kentos_desktop_cbs): profili, Ağlar, Alt ağlar, ağ araçlarının soruları; ortak CBS altyapısı çekirdekte (ADR 9199)
apps/desktop-map/      KentOS Harita'nın paketi (kentos_desktop_map): pencereleri, Harita işi, GNSS arşivi; çekirdeğe modül arayüzüyle (ADR 9199)
apps/desktop-road/     KentOS Yol'un paketi (kentos_desktop_road): eksen, boykesit, enkesit, koridor, hacim, yapılar, LandXML/IFC/glTF (ADR 9199)
apps/kentos-cad/       programlar (kentos-cad; modül adlarıyla KentOS Mimari, Harita, GIS) ve programlar arası sınamalar (tests/programs)
apps/launcher/         KentOS Launcher (kentos-launcher): manifestlerden uygulamalar, son dosyalar
apps/ui-showcase/      KentOS UI bileşen vitrini
paket/                 Kurulum paketinin kaynak dosyaları (<kaynak>): fonts/, eklentiler/ (örnek Python işlem aracı ornek-isleme/), betikler/; yerlerini kentos_launch::install söyler (CLAUDE.md §26, ADR 9312)
python/                Python SDK'sı: paket `kentos`, tipli katman `kentos.cad` (katalogdan üretilir), testleri
crates/ui/             KentOS UI bileşen kütüphanesi (kentos-ui)
crates/model-view-ui/  model görüntüleyicisinin Iced bileşeni (kentos-model-view-ui): 3B sahne, görünüş, ağaç, özellikler; tek pencere örneği (ADR 8073)
crates/native/         native belge (domain), ürün komutları (application), araç oturumu (interaction), işlem araçları (processing), proje modeli (project), başsız komut sunucusu (headless), Python eklentisi (python), MCP sunucusu (mcp), bulut istemcisi (cloud) ve proje veritabanı `.kcdb` kodeği (kcdb, ADR 9408)
crates/render/wgpu/    native wgpu çizim hattı (Iced bilmez)
crates/render/scene3d/ 3B sahnenin çizicisi (kentos-render-scene3d; kesit düzlemleriyle, ADR 8073 §3)
shaders/wgsl/          paylaşılabilir WGSL ve sürümlü düzen sözleşmesi
crates/shared/         contracts, commands (komut türleri ve katalog), geometry-core, expression, style-core, svg-core, formats, kcad, raster;
                       digital-project (Dijital Proje Yönetmeliği'nin kural kataloğu, kararları ve profil katmanları; ADR 8062), ifc,
                       scene3d (3B sahne çekirdeği), model-view (model görüntüleyicisinin saf çekirdeği; ADR 8073)
crates/server/         application ve postgres
fixtures/              sürümlü ortak test verisi
scripts/               ortak build/fixture araçları
tools/                 bağımsız araçlar (KCAD v2 Python okuyucusu, KCDB v1 Python okuyucusu ve yazıcısı)
docs/adr/              karar ve geçiş kanıtları
docs/perf/             tarihli ölçümler ve ortam sınırlamaları
docs/inventory/        eklenti API kapsamı ve eski eşitlik denetimi (arayüz kataloğu catalog/v1/desktop.json'dadır)
docs/baseline/         tarihli başlangıç kayıtları: test, e2e, fixture, vitrin
docs/deps/             bağımlılık kaydı
```

`crates/ui`, `apps/ui-showcase`, `apps/desktop` (ilk kabuk), `crates/native/domain`
(belge, ADR 0020), `crates/native/interaction` (araç oturumu, ADR 0021), `crates/native/application`
(ürün komutları, ADR 0022),
`crates/render/wgpu` ve `shaders/wgsl` (ADR 0019) kuruldu.
Stil sistemi: [docs/STYLE.md](../../docs/STYLE.md). Processing:
[docs/PROCESSING.md](../../docs/PROCESSING.md). Tarihli devir notları:
[docs/DEVIR.md](../../docs/DEVIR.md); eski durum/faz notlarını güncel kod ve
TODOS.md ile karşılaştırın.
