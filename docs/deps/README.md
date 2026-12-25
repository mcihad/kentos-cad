# Bağımlılık kaydı

Politika CLAUDE.md §3'tedir. Sürümlerin ve özelliklerin tek kaynağı kök `Cargo.toml` (`[workspace.dependencies]`) ve
`Cargo.lock`'tur; burada tekrarlanmaz. “Karar” sütunu [karar dizinindeki](../adr/README.md) eski numaradır; “—” onayı bu
kayda yazılmamış bağımlılıktır.

## Kurallar

- Yeni bir bağımlılık, sürüm yükseltmesi ya da bağımlılığın yeni bir hedefe taşınması sahibin onayını ister.
- Onaylanan her bağımlılık bu tabloya bir satırla girer: lisans, kullanan crate, karar.
- Sürümler `=` ile kilitlidir; `acadrust` dışındadır (sahibin deposunun güncel `main`'i, ADR 8053). `Cargo.lock` depoya
  girer.
- Saf hesap crate'leri (`crates/shared/*`) Iced'e, ağa ya da host runtime'a bağlanamaz (CLAUDE.md §14, ADR 0010).

## Türetilmiş kod ve dağıtım koşulu

| Crate | Kaynak | Lisans | Koşul |
|---|---|---|---|
| `kentos-ncz` (`crates/shared/ncz`) | Erdinç Örsan ÜNAL, NCZ Reader 1.4.3 (`ncz_pure.py`), <https://github.com/erdincunal/Jeomatik-NCZ-Reader> | GPL-2.0-or-later (kaynağınki) | Yazarın izni gelene dek NCZ okuyucusunu içeren hiçbir derleme dağıtılmaz (sahibin kararı, 28 Eylül; TODOS.md `NCZ-01`, ADR 0138 §2). Masaüstü ikilisi bu crate'i içerir |

## Rust bağımlılıkları

25 Aralık 2026'da kalan crate'lerin `Cargo.toml`'larından ve indirilen paketlerin lisans alanından okundu.

| Bağımlılık | Lisans | Kullanan (`kentos-…`) | Karar |
|---|---|---|---|
| acadrust | MPL-2.0 | dwg | 8053 |
| bytemuck | Zlib OR Apache-2.0 OR MIT | native-style, render-scene3d, render-wgpu, ui | 0016 |
| ctor | Apache-2.0 OR MIT | yalnız sınama: cad, desktop-arch | — |
| geographiclib-rs (kopya: `crates/shared/geographiclib-rs`) | MIT | geometry-core | 0171 |
| glam | MIT OR Apache-2.0 | ui | 0016 |
| iced | MIT | desktop, desktop-arch, model-view-ui, sheet-ui, ui, ui-showcase | 0016 |
| iced_runtime | MIT | desktop, ui | 0016 |
| ifc-lite-core | MPL-2.0 | ifc | 8061 |
| ifc-lite-geometry | MPL-2.0 | ifc | 8061 |
| libm | MIT | contracts, formats, geometry-core, ifc, native-style, sheet | 0008 |
| miniz_oxide | MIT OR Zlib OR Apache-2.0 | desktop, formats, sheet, zip | 0046, 0053 |
| naga | MIT OR Apache-2.0 | yalnız sınama: render-wgpu | 0019 |
| objc2 (yalnız macOS) | bu makinede okunmadı | desktop | — |
| objc2-app-kit (yalnız macOS) | bu makinede okunmadı | desktop | — |
| objc2-foundation (yalnız macOS) | bu makinede okunmadı | desktop | — |
| parking_lot | MIT OR Apache-2.0 | desktop | — |
| pdf-writer | MIT OR Apache-2.0 | sheet | 0164 |
| png | MIT OR Apache-2.0 | desktop, image-edit, native-style, plot, sheet-ui, ui | 0016 |
| pollster | MIT OR Apache-2.0 | yalnız sınama: render-wgpu | 0019 |
| pxfm | BSD-3-Clause OR Apache-2.0 | num | 9403 |
| pyo3 | MIT OR Apache-2.0 | python | 0131 |
| raw-window-handle | MIT OR Apache-2.0 OR Zlib | desktop | — |
| reqwest | MIT OR Apache-2.0 | agent | — |
| resvg | Apache-2.0 OR MIT | desktop, native-style, plot, sheet-ui | 0164 |
| rfd | MIT | desktop, desktop-arch | 0017 |
| roxmltree | MIT OR Apache-2.0 | desktop, extensions, formats, ifc, native-style, plot, style-library | 0090 |
| rustc-hash | Apache-2.0/MIT | ifc | 8061 |
| rustybuzz | MIT | geometry-core, plot | — |
| schemars | MIT | commands, contracts, extensions, sheet | 0013 |
| serde | MIT OR Apache-2.0 | 24 crate | 0001 |
| serde_json | MIT OR Apache-2.0 | 30 crate | 0001, 0008 |
| sha1 | MIT OR Apache-2.0 | contracts | 0014 |
| sha2 | MIT OR Apache-2.0 | contracts, extensions, kcad, native-application, python-env, sheet | 0014, 0025 |
| subsetter | MIT OR Apache-2.0 | sheet | 0164 |
| tiny-skia | BSD-3-Clause | desktop, native-style, render-wgpu, style-library | 0090 |
| tokio | MIT | agent | — |
| ts-rs | MIT | contracts | 0002 |
| ttf-parser | MIT OR Apache-2.0 | plot, render-wgpu, sheet | 0164 |
| unicode-bidi | MIT OR Apache-2.0 | geometry-core | — |
| unicode-script | MIT OR Apache-2.0 | geometry-core | — |
| unicode-segmentation | MIT OR Apache-2.0 | desktop, geometry-core | — |
| uuid | Apache-2.0 OR MIT | agent, domain, sheet-ui | 0020 |
| wgpu | MIT OR Apache-2.0 | render-scene3d, render-wgpu | 0019 |
| zune-jpeg | MIT OR Apache-2.0 OR Zlib | desktop, image-edit, native-application, native-style, sheet-ui | 0092 |

- Tek seçimli lisans `self_cell`'dir (“Apache-2.0 OR GPL-2.0-only”); Apache-2.0 ile kullanılır.
- `acadrust` ve `ifc-lite-*` MPL-2.0'dır: değiştirilen dosyalarının kaynağı açık kalır.

## Gömülü veri

Kod değil, derlemeye giren dış veri. Satırı bağımlılık gibi yazılır: kaynak, sürüm, lisans, kullanan.

| Veri | Sürüm ve geçerlilik | Lisans | Kaynak | Kullanan | Karar |
|---|---|---|---|---|---|
| Dünya Manyetik Modeli (WMM2025), NOAA/NCEI ve BGS | 17 Aralık 2024'te yayımlandı (dosyanın başlığı 13 Kasım 2024); geçerlilik 2025,0–2030,0; 12. dereceye kadar 90 katsayı satırı ve yıllık değişimleri | Kamu malı: ABD hükümetinin eseri, ABD'de telif yok (17 U.S.C. § 105); lisans gerekmez | <https://www.ncei.noaa.gov/sites/default/files/2024-12/WMM2025COF.zip> (`WMM.COF`, SHA-256 `dfa85978…582f`); modelin sayfası <https://www.ncei.noaa.gov/products/world-magnetic-model> | sheet (`crates/shared/sheet/data/wmm2025.json`, `scripts/geodesy/wmm_coefficients.py` resmî dosyadan üretir; resmî dosya ve NOAA'nın sınama değerleri `fixtures/sheet/v1/wmm/`'de) | ADR 0164 (sahibin onayı, 3 Ekim). Hesap çekirdektedir (`wmm.rs`, `libm`); yeni paket yok. 2030'dan sonra WMM2030 aynı betikle girer |

## Araçlar

| Araç | Sürüm | Kaynak |
|---|---|---|
| Rust | `rust-toolchain.toml` | ADR 8055 |
| Python 3 | 3.12.13 (`scripts/fixtures/uv.lock`) | bağımsız başvurular, `scripts/fixtures/py` ile |
| CPython | 3.10 ve sonrası (kararlı ABI) | `python/` paketi `kentos` (ADR 0131) |
| maturin | `>=1.9.4,<2` (MIT OR Apache-2.0) | `python/pyproject.toml` (ADR 0131) |
