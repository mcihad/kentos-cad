# KentOS CAD kılavuzu — §0 Güncel karar özeti

> [CLAUDE.md](../../CLAUDE.md)'nin 0. bölümüdür; 4 Kasım 2026'da kılavuz küçültülürken buraya taşındı. Koddaki ve ADR'lerdeki “CLAUDE.md §0…” atıfları bu dosyayı gösterir; bölüm numaraları korunur.

## 0. Güncel karar özeti

§0 alan başına dosyalara bölündü (29 Kasım 2026, plan/bakim.md BK-70; önce 5 101 satırlık tek dosyaydı). Bir modüle ya da
özelliğe dokunmadan önce o alanın dosyası okunur; yeni karar alanının dosyasının başına yazılır. Birden çok alanı
ilgilendiren karar Genel'e yazılır, öbür alanlar ona bir satırla bağlanır.

| Alan | Dosya | Ne vardır |
|---|---|---|
| Genel | [00-karar-genel.md](00-karar-genel.md) | Program genelinin kararları: modül ve istemci ayrımı, kabuk ve arayüz kiti, kurulum, eklentiler, kataloglar, bakım ve kaldırılanlar. (34 karar) |
| CBS | [00-karar-cbs.md](00-karar-cbs.md) | CBS modülünün ve ortak CBS çekirdeğinin kararları: veri katmanları, tablolar, formlar, stiller ve etiketler, analiz ve işlem araçları. (72 karar) |
| Harita | [00-karar-harita.md](00-karar-harita.md) | Harita modülünün kararları (çoğu MAP planının maddeleri): ölçme, GNSS, kadastro, imar, arazi, nokta bulutu, paftada kalite. (206 karar) |
| Mimari | [00-karar-mimari.md](00-karar-mimari.md) | Mimari modülünün kararları: yapı öğeleri, mahaller, ileri mimari (ADV), BIM ve IFC, 3B görünüm ve kesit (MB). (140 karar) |
| Yol | [00-karar-yol.md](00-karar-yol.md) | Yol modülünün kararları; ayrıntılı plan plan/road.md'dedir. (2 karar) |
| Bulut | [00-karar-bulut.md](00-karar-bulut.md) | Bulutun ve sunucunun kararları: roller, paylaşım, portal, imza. (4 karar) |
