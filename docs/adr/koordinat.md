# Koordinat sistemi

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

- Koordinat sistemi aranabilir listeden seçilir; tam SRID yazmak onu seçer, bilinmeyeni söylenir. (0049)
- Koordinat sistemi projenin etiketidir: IFC'nin harita dönüşümü ve projeksiyonlu sistemi, Dijital Proje kuralları ve
  yerin enlemi, boylamı ve gerçek kuzeyi (güneş, gölge) ondan okunur. Çizim çevrilmez; uzunluk ve alan her zaman
  çizimin düzlemindedir. Başka sistemdeki dosya içe alınmaz (`crs_mismatch`).
- Tanımlanan sistem TM izdüşümü ya da bir sisteme bağlı yerel düzlemdir; datumu kayıttan ya da özeldir. (0168)
- Kotların türü (`heights`: ortometrik ya da elipsoit) ve düşey sistemi IFC'ye yazılır; kotu değiştirmez. (0519)
