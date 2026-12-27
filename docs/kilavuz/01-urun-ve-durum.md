# KentOS CAD kılavuzu — §1 Ürün ve mevcut durum

> [CLAUDE.md](../../CLAUDE.md)'nin 1. bölümüdür. Koddaki “CLAUDE.md §1…” atıfları bu dosyayı gösterir.

## 1. Ürün ve mevcut durum

KentOS CAD bugün tek üründür: **KentOS Mimari**, mimarlık için masaüstü CAD programı ve dayandığı CAD çekirdeği. Kapsam
[ADR 9500](../adr/9500-only-mimari.md)'dedir. Arayüz Türkçe; kod, tanımlayıcılar ve kod yorumları İngilizcedir. Marka
KentOS, başlık KentOS CAD'dir.

| Kodda bulunan temel | Kaynak | Karar |
|---|---|---|
| Geometri, doğru yuvarlanan işlevler, lineer cebir, XYZ | `crates/shared/geometry-core/`, `num/`, `linalg/` | [sayısal temel](../adr/sayisal-geometri.md) |
| Sözleşme türleri, komut kataloğu, tipli ayarlar | `crates/shared/contracts/`, `commands/` | [komutlar](../adr/komutlar.md) |
| Belge: işlem, geri alma ve yineleme | `crates/native/domain/`, `fixtures/document-ops/` | [çekirdek](../adr/cekirdek-belge.md) |
| KentOS belgesinin kodeki (DWG ve DXF'in içinde), bağımsız Python okuyucusu | `crates/shared/kcad/`, `tools/kcad/`, [belirtim](../specs/kcad-v2.md) | [dosya biçimleri](../adr/dosya-bicimleri.md) |
| Ürün komutları: `validate`, `plan`, `execute` | `crates/native/application/`, `fixtures/commands/` | [komutlar](../adr/komutlar.md) |
| Araç oturumu: araçlar, kenet, tutamaçlar | `crates/native/interaction/`, `fixtures/interaction/` | [çizim araçları](../adr/cizim-araclari.md) |
| Mimari: duvar, açıklık, mahal, merdiven, kat, aks, çizelge, ruhsat, denetim | `apps/desktop-arch/` | [dizin](../adr/README.md) |
| Mevzuat denetimi eklentisi: aşamalar, kurumun belgeleri ve kuralları, PDF raporu | `paket/eklentiler/mevzuat-denetimi/`, `scripts/mevzuat/` | [denetim](../adr/mimari-denetim.md) |
| IFC, dijital proje kuralları, model görüntüleyicisi | `crates/shared/ifc/`, `digital-project/`, `model-view/` | [3B ve IFC](../adr/mimari-3b-ifc.md) |
| DXF, DWG ve NCZ | `crates/shared/formats/`, `crates/native/dwg/`, `crates/shared/ncz/` | [dosya biçimleri](../adr/dosya-bicimleri.md) |
| Pafta ve baskı | `crates/shared/sheet/`, `crates/sheet-ui/`, `crates/native/plot/` | [pafta](../adr/pafta-yazdirma.md) |
| Masaüstü kabuğu, KentOS UI ve vitrini | `apps/desktop/`, `apps/kentos-cad/`, `crates/ui/`, `apps/ui-showcase/` | [arayüz](../adr/arayuz.md) |
| wgpu çizim hattı ve WGSL sözleşmesi | `crates/render/`, `shaders/wgsl/` | [render](../adr/render.md) |
| Başsız konak, Python, MCP, yapay zekâ ajanı | `crates/native/headless/`, `python/`, `crates/native/mcp/`, `agent/` | [yapay zekâ](../adr/yapay-zeka-mcp.md) |
| Eklentiler: `.kek`, kendi Python süreci | `crates/shared/extensions/`, `crates/native/extension-host/` | [python ve eklenti](../adr/python-eklenti.md) |

Kodun bulunması üretim kabulü değildir; açık işler ve kabul kapıları TODOS.md'dedir.
