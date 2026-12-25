# KentOS CAD kılavuzu — §1 Ürün ve mevcut durum

> [CLAUDE.md](../../CLAUDE.md)'nin 1. bölümüdür; 4 Kasım 2026'da kılavuz küçültülürken buraya taşındı. Koddaki ve ADR'lerdeki “CLAUDE.md §1…” atıfları bu dosyayı gösterir; bölüm numaraları korunur.

## 1. Ürün ve mevcut durum

KentOS CAD bugün tek üründür: **KentOS Mimari**, mimarlık için masaüstü CAD programı ve dayandığı ortak CAD çekirdeği.
Harita, CBS ve Yol programları, bulut, web uygulaması ve KentOS Launcher sistemden kaldırıldı (ADR 9402; sahibin
kararı, 25 Aralık 2026). Arayüz Türkçe; kod, tanımlayıcılar ve kod yorumları İngilizcedir. Marka KentOS, başlık KentOS
CAD'dir.

| Kodda bulunan temel | Kaynak |
|---|---|
| Rust geometri, sayısal politika, pick/snap deposu (ADR 0004, 0008); doğru yuvarlanan işlevler (ADR 9403), lineer cebir (ADR 9406), XYZ (ADR 9407) | `crates/shared/geometry-core/`, `crates/shared/num/`, `crates/shared/linalg/` |
| İfade dili (ADR 0100, 0101) | `crates/shared/expression/`, `fixtures/expression/` |
| Sözleşme türleri, ürün komutlarının türleri ve kataloğu (ADR 0540) | `crates/shared/contracts/`, `crates/shared/commands/` |
| Belge: işlem, geri alma ve yineleme (ADR 0020, 0072) | `crates/native/domain/`, `fixtures/document-ops/` |
| `.kcad` KCAD v2 kodeki, `kcad` aracı, bağımsız Python okuyucusu (ADR 0025); aşamalı açılış ve kurtarma kopyası (ADR 0030) | `crates/shared/kcad/`, `tools/kcad/`, `fixtures/kcad/v2/`, `docs/specs/kcad-v2.md` |
| Ürün komutları: `validate`, `plan`, `execute`, `CommandResult` (ADR 0022, 0250) | `crates/native/application/`, `fixtures/commands/` |
| Araç oturumu: araçlar, kenet, tutamaçlar, nesne izleme (ADR 0021, 0029) | `crates/native/interaction/`, `fixtures/interaction/` |
| Mimari: duvar, açıklık, mahal, merdiven, kat, aks, etiket ve çizelge, 3B görünüm ve kesit, ruhsat takımı, denetim | `apps/desktop-arch/`; kararları [00-karar-mimari.md](00-karar-mimari.md) |
| IFC ve BIM (ADR 8047), Dijital Proje Yönetmeliği'nin kuralları (ADR 8062), model görüntüleyicisi (ADR 8073) | `crates/shared/ifc/`, `crates/shared/digital-project/`, `crates/shared/model-view/`, `crates/model-view-ui/` |
| DXF, DWG ve NCZ (ADR 0048, 0138) | `crates/shared/formats/`, `crates/native/dwg/`, `crates/shared/ncz/` |
| Pafta ve baskı (ADR 0164, 0251) | `crates/shared/sheet/`, `crates/sheet-ui/`, `crates/native/plot/` |
| Masaüstü kabuğu ve CAD arayüzü; KentOS UI bileşenleri (Iced) ve vitrini | `apps/desktop/`, `apps/kentos-cad/`, `crates/ui/`, `apps/ui-showcase/` |
| Native wgpu çizim hattı ve WGSL sözleşmesi (ADR 0019, 0157, 9200) | `crates/render/`, `shaders/wgsl/` |
| Başsız komut konağı (ADR 0130), Python SDK'sı ve konsolu (ADR 0131, 0132), MCP sunucusu (ADR 0133), yapay zekâ ajanı | `crates/native/headless/`, `python/`, `crates/native/python/`, `crates/native/mcp/`, `crates/native/agent/` |
| Eklentiler: `.kek` paketleri, kendi Python ortamı ve süreci (ADR 8057) | `crates/shared/extensions/`, `crates/native/extension-host/`, `paket/eklentiler/` |
| Tipli ayarlar (ADR 0023) | `crates/shared/contracts/src/settings/`, `fixtures/settings/` |
| E-imza (ADR 9002) | `crates/imza/`, `apps/imza-agent/`, `apps/imza-service/` |

Kodun bulunması üretim kabulü değildir; açık işler ve kabul kapıları TODOS.md'dedir.
