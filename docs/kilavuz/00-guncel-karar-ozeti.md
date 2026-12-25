# KentOS CAD kılavuzu — §0 Güncel karar özeti

> [CLAUDE.md](../../CLAUDE.md)'nin 0. bölümüdür; 4 Kasım 2026'da kılavuz küçültülürken buraya taşındı. Koddaki ve ADR'lerdeki “CLAUDE.md §0…” atıfları bu dosyayı gösterir; bölüm numaraları korunur.

## 0. Güncel karar özeti

§0 alan başına dosyalara bölündü (29 Kasım 2026, önce 5 101 satırlık tek dosyaydı). Bir modüle ya da
özelliğe dokunmadan önce o alanın dosyası okunur; yeni karar alanının dosyasının başına yazılır. Birden çok alanı
ilgilendiren karar Genel'e yazılır, öbür alanlar ona bir satırla bağlanır.

| Alan | Dosya | Ne vardır |
|---|---|---|
| Genel | [00-karar-genel.md](00-karar-genel.md) | Program genelinin kararları: modül ayrımı, kabuk ve arayüz kiti, kurulum, eklentiler, kataloglar, bakım ve kaldırılanlar. (42 karar) |
| CAD çekirdeği | [00-karar-cad.md](00-karar-cad.md) | Ortak CAD çekirdeğinin kararları: çizim ve düzenleme, tarama, blok, ölçek ve kalınlık, görünümler, DXF ve teslim paketi. (48 karar) |
| Mimari | [00-karar-mimari.md](00-karar-mimari.md) | Mimari modülünün kararları: yapı öğeleri, mahaller, ileri mimari (ADV), BIM ve IFC, 3B görünüm ve kesit (MB). (154 karar) |

25 Aralık 2026'da Harita, CBS, Yol, bulut, web ve KentOS Launcher'a ait kararlar kaldırıldı: bu alanların §0 dosyaları ve
yalnız onlara ait ADR'ler silindi. Silinen bir ADR `git show d52e280d4:docs/adr/<dosya>` ile okunur (adını
`git ls-tree --name-only d52e280d4 docs/adr/` verir). `plan/` klasörü de kaldırıldı; ADR'lerdeki “plan/…” sözleri düz
metindir, son hâli `git show 80b5ddd4e:plan/<dosya>` ile okunur.
