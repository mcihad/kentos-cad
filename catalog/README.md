# Arayüz kataloğu

Masaüstünün arayüz kataloğu ve yanındaki dosyalar. Komutun kendi kaydı tek dosyadadır (`v1/desktop.json`, ADR 9400). Türleri
ve kuralları `kentos_contracts::ui_catalog`'dadır.

| Dosya | İçerik |
|---|---|
| `v1/desktop.json` | `kentos.desktop-catalog` sürüm 1; elle düzenlenir. `commands`: her arayüz komutu kataloğun sırasıyla (kimlik, ad, kısa ad, ikon, açıklama, takma adlar, tuşlar, metin alanında da geçen tuşlar, kategori, `status`: `implemented` ya da notuyla `pending`). `methods`: araçların yöntemleri (aracın komutu, adı, seçeneği, ikonu). `layout`: menüler, hızlı erişim ve anahtarıyla bölünmüş düğmeler (`splits`; şerit onları anahtarıyla anar). `tools`: CAD manifestinin okuduğu araç kayıtları. `icons`: ikon adı → 20 × 20'lik ızgaradaki SVG öğeleri (`<svg>` öğesi olmadan). İkonların adları eklentilere de açıktır: liste `crates/shared/extensions/sdk/icons.txt`'ye üretilir (`KENTOS_WRITE_SDK=1 cargo test -p kentos-extensions --lib -- icon_names`) |
| `v1/ribbon.json` | `kentos.ribbon` sürüm 1: şerit; elle düzenlenir. `tabs` sekmeler, panelleri ve öğeleri (komut, katalogdaki anahtarıyla bölünmüş düğme `{"split": "circle"}`, menü, `builtin`, `overflow`, `launcher`); `contextual` seçimin nesne türlerine göre açılan sekmeler (`kinds`, `*` karışık seçim). Kurallarını `python3 scripts/dev/ribbon_rules.py` denetler. Yeni komutun şeritteki yeri buradadır |
| `v1/operations.json` | `kentos.catalog-operations` sürüm 1: her arayüz komutunun, aracının ve yönteminin ürün işlemi düzeyi, ürün komutu ve işlemi, katalog dışı Python ve MCP yolları (ADR 0244). Yeni komut, araç ya da yöntem eşlemesiyle aynı commit'te gelir; `python3 scripts/cad/manifest.py` `docs/cad/manifest.{json,md}`'yi yazar, `--check` denetler |
| `v1/commands.json`, `v1/command-titles.json` | Ürün komutlarının kataloğu (Rust türlerinden üretilir: `make catalog`, ADR 0013) ve komutların geçmişte görünen adları |
| `v1/settings-schema.json`, `v1/settings-file.schema.json` | Ayar şeması; Rust'tan üretilir (`KENTOS_WRITE_SETTINGS=1 cargo test -p kentos-contracts settings`, ADR 0023) |
| `v1/names-mimari.json` | Komut satırında kataloğun adlarından önce gelen kısa adlar (ADR 8002) |
| `v1/aliases-classic.json` | `kentos.aliasProfile/1`: klasik takma adlar profili (ADR 0282); her ad için başlattığı KentOS komutu (`command`, bir aracın yöntemiyse `option`). KentOS'un kendi adı ya da tek tuş kısayolu olan ad yüklenirken dışarıda kalır; masaüstünün `alias_profile.rs` testi her adın çalışan bir komutu ve yöntemi verdiğini, tekliği ve dışarıda kalanların listesini denetler |
| `v1/imar-kullanimlari.json` | Arsa bilgisinde seçilen imar kullanımları |
| `v1/arch-profiles/`, `v1/blocks/`, `v1/materials/`, `v1/templates/`, `v1/standards/` | Mimari denetimin sayıları, KentOS'un blok kitaplığı, malzemeler, proje şablonları ve çizim standartları |
| `standards/` | Mevzuat kural paketleri (Python); kurulumda `<kaynak>/catalog/standards/` (CLAUDE.md §26) |

- Masaüstü kataloğu ve şeridi gömer (`apps/desktop/src/shell/catalog.rs`); kurallarını `kentos_contracts::ui_catalog` ve oradaki
  testler denetler: kimliklerin tekliği, ikonların varlığı ve her öğesinin çizilmesi, çalışan her komutun bir işleyicisi ve bir
  yeri (şerit, menü, durum çubuğu ya da adıyla çalışanların listesi).
- Komutun çalışıp çalışmadığını `status` söyler; ayrı bir “taşınanlar” listesi yoktur.
