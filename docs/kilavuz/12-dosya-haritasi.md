# KentOS CAD kılavuzu — §12 Dosya haritası ve başvuru

> [CLAUDE.md](../../CLAUDE.md)'nin 12. bölümüdür. Koddaki “CLAUDE.md §12…” atıfları bu dosyayı gösterir.

## 12. Dosya haritası ve başvuru

```text
apps/desktop/          masaüstünün çekirdeği (kentos_desktop): kabuk (src/shell), CAD (src/cad) ve sınama kiti (`testing`); Iced + KentOS UI. Yeni dosya katmanının `mod.rs`'ine bildirilir (`src/shell/mod.rs`, `src/cad/mod.rs`), `lib.rs`'e yazılmaz
apps/cli/              `kentos` komut satırı: eklenti paketleri (kek) ve başsız işler
apps/desktop-arch/     KentOS Mimari'nin paketi (kentos_desktop_arch): stil, tip, malzeme, modül ve seçenek pencereleri, Bina programı, Metraj, çizelgeler, Mimari denetimi, teslim, altlık, IFC (ADR 9199)
apps/kentos-cad/       program (kentos-cad) ve program sınamaları (tests/programs)
apps/ui-showcase/      KentOS UI bileşen vitrini
paket/                 Kurulum paketinin kaynak dosyaları (<kaynak>): fonts/, eklentiler/, betikler/; yerlerini kentos_launch::install söyler (CLAUDE.md §26, ADR 9312)
python/                Python SDK'sı: paket `kentos`, tipli katman `kentos.cad` (katalogdan üretilir), testleri
crates/ui/             KentOS UI bileşen kütüphanesi (kentos-ui)
crates/model-view-ui/  model görüntüleyicisinin Iced bileşeni (kentos-model-view-ui): 3B sahne, görünüş, ağaç, özellikler; tek pencere örneği (ADR 8073)
crates/native/         native belge (domain), ürün komutları (application), araç oturumu (interaction), proje modeli (project), başsız komut konağı (headless), Python kitaplığı (python, python-env), MCP sunucusu (mcp), ajan (agent), DWG (dwg), PDF ve plot (plot), kenet ve seçme deposu (scene-query), eklenti konağı (extension-host, extension-tools), mevzuat kural paketleri (standards), dizinler ve komut satırı (launch)
crates/sheet-ui/       pafta tasarımcısının Iced bileşeni (kentos-sheet-ui)
crates/render/wgpu/    native wgpu çizim hattı (Iced bilmez)
crates/render/scene3d/ 3B sahnenin çizicisi (kentos-render-scene3d; kesit düzlemleriyle, ADR 8073 §3)
shaders/wgsl/          paylaşılabilir WGSL ve sürümlü düzen sözleşmesi
crates/shared/         contracts, commands (komut türleri ve katalog), geometry-core, terrain (vaziyetin zemini), formula, formats, ncz, kcad, sheet, extensions, num, linalg;
                       digital-project (Dijital Proje Yönetmeliği'nin kural kataloğu, kararları ve profil katmanları; ADR 8062), ifc,
                       scene3d (3B sahne çekirdeği), model-view (model görüntüleyicisinin saf çekirdeği; ADR 8073)
fixtures/              sürümlü ortak test verisi
scripts/               ortak build/fixture araçları
tools/                 bağımsız araçlar (KentOS belgesinin Python okuyucusu, OpenCASCADE başvurusu)
samples/               örnek eklenti ve betikler
catalog/               komut, arayüz ve ayar katalogları; mevzuat kural paketleri (catalog/README.md)
docs/adr/              alan başına karar dosyaları ve eski numaraların dizini (README.md)
docs/perf/             tarihli ölçümler
docs/inventory/        eklenti API kapsamı (arayüz kataloğu catalog/v1/desktop.json'dadır)
docs/baseline/         sınamaların okuduğu dondurulmuş çizimler ve cevaplar
docs/research/         araştırma notları (kaynaklar ve karşılaştırmalar)
docs/deps/             bağımlılık kaydı
```
