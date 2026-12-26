# Performans ölçümleri

Ölçümler betikle alınır ve buraya yazılır; elle sayı girilmez. Hedefler [performans kararındadır](../adr/performans.md).
Ölçüm sırasında makinede başka ağır süreç çalışmaz. Yerini yeni bir ölçüm alınca eskisi silinir; geçmişi git'tedir.

```bash
KENTOS_PERF_LABEL=sonra KENTOS_PERF_OUT=docs/perf KENTOS_PERF_SIZES=10000,100000,1000000 \
  cargo test --release -p kentos-desktop --lib perf::large::large -- --ignored --nocapture --test-threads=1   # büyük karma çizim
KENTOS_PERF_FILES=/yol/plan.dwg KENTOS_PERF_LABEL=sonra KENTOS_PERF_OUT=docs/perf \
  cargo test --release -p kentos-desktop --lib perf::files -- --ignored --nocapture --test-threads=1   # kendi dosyanız
```

| Ölçüm | Dosya | Karar |
|---|---|---|
| Büyük karma 2B çizim, 10⁴–10⁶ nesne (6 Kasım 2026) | [rapor](large-desktop-adr1068-2026-11-06.md), [ham veri](large-desktop-adr1068-sonra-2026-11-06.json), [kararlılık](stability-desktop-adr1068-2026-11-06.json) | [1062, 1068](../adr/render.md) |
| Gerçek bir AVM çiziminin DWG'si, 601 619 nesne (25 Kasım 2026) | [ham veri](files-desktop-rm19-dwg-2026-11-25.json) | [9201](../adr/render.md) |
| IFC model eşlemesi: 1, 20 ve 100 daire (18 Kasım 2026) | [rapor](ifc-model-2026-11-18.md) | [8115](../adr/mimari-3b-ifc.md) |
| IFC okuma motoru (16 Kasım 2026) | [rapor](ifc-okuma-denemesi-2026-11-16.md) | [8061](../adr/mimari-3b-ifc.md) |
| Derleme, bekçiler ve sınama süresi (28 Kasım 2026) | [rapor](build-bakim-2026-11-28.md) | [9400](../adr/kurulum.md) |
