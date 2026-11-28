# Arayüz kataloğu

Masaüstünün arayüz kataloğu ve yanındaki dosyalar. Komutun kendi kaydı tek dosyadadır (`v1/desktop.json`, ADR 9400): web'in donmuş
envanteri, onun yanına yazılan ekler ve masaüstünün koddaki düzeltmeleri 29 Kasım 2026'da onda birleşti. Türleri ve kuralları
`kentos_contracts::ui_catalog`'dadır.

| Dosya | İçerik |
|---|---|
| `v1/desktop.json` | `kentos.desktop-catalog` sürüm 1; elle düzenlenir. `commands`: her arayüz komutu kataloğun sırasıyla (kimlik, ad, kısa ad, ikon, açıklama, takma adlar, tuşlar, metin alanında da geçen tuşlar, kategori, `status`: `implemented` ya da notuyla `pending`). `methods`: araçların yöntemleri (aracın komutu, adı, seçeneği, ikonu). `workspaces`: proje türleri. `layout`: menüler, hızlı erişim ve anahtarıyla bölünmüş düğmeler (`splits`; şerit onları anahtarıyla anar). `tools`, `processing`, `models`: CAD manifestinin ve İşlemler üretecinin okuduğu araç kayıtları. `icons`: ikon adı → 20 × 20'lik ızgaradaki SVG öğeleri (`<svg>` öğesi olmadan). |
| `v1/ribbon.json` | `kentos.ribbon` sürüm 1: masaüstünün şeridi (ADR 0622 §3–§4). `tabs` her proje türünün (`cad`, `gis`) sekmeleri, panelleri ve öğeleri (komut, katalogdaki anahtarıyla bölünmüş düğme `{"split": "circle"}`, menü, `builtin`, `overflow`, `launcher`); `contextual` seçimin nesne türlerine göre açılan sekmeler (`kinds`, `*` karışık seçim; `modes` yoksa iki türde). `scripts/ui/ribbon.py` yazar, `--check` denetler; masaüstü gömer (`catalog.rs`). Yeni komutun şeritteki yeri buradadır |
| `v1/operations.json` | `kentos.catalog-operations` sürüm 1: her arayüz komutunun, aracının ve yönteminin ürün işlemi düzeyi (semantic, geometry, processing, none, query, session, host), ürün komutu ve işlemi, katalog dışı Python ve MCP yolları; kurallar ve tek tek öğeler (ADR 0244). Yeni komut, araç ya da yöntem eşlemesiyle aynı commit'te gelir; `python3 scripts/cad/manifest.py` `docs/cad/manifest.{json,md}`'yi yazar, `--check` denetler |
| `v1/aliases-classic.json` | `kentos.aliasProfile/1`: AutoCAD takma adları profili (ADR 0282); her ad için AutoCAD'deki komutu ve başlattığı KentOS komutu (`command`, bir aracın yöntemiyse `option`). KentOS'un kendi adı ya da tek tuş kısayolu olan ad yüklenirken dışarıda kalır; masaüstünün `alias_profile.rs` testi her adın çalışan bir komutu ve yöntemi verdiğini, tekliği ve dışarıda kalanların listesini denetler |

- Masaüstü kataloğu ve şeridi gömer (`apps/desktop/src/shell/catalog.rs`); kurallarını `kentos_contracts::ui_catalog` ve oradaki
  testler denetler: kimliklerin tekliği, ikonların varlığı ve her öğesinin çizilmesi, çalışan her komutun bir işleyicisi ve bir
  yeri (şerit, menü, durum çubuğu ya da adıyla çalışanların listesi).
- Komutun çalışıp çalışmadığını `status` söyler; ayrı bir “taşınanlar” listesi yoktur.
