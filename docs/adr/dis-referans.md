# Dış başvuru, altlık ve bağlı dosyalar

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)). Paketleme
[dosya-bicimleri.md](dosya-bicimleri.md)'dedir.

- Dış başvuru kaynağını ve yüklenen içeriğin özetini taşıyan bir blok tanımıdır; parçaları blok parçaları gibi seçilir ve
  kenetlenir. (0348)
- Yol sırası: mutlak yol, çizimin klasöründen göreli yol, projenin arama yolları. (0349 §1)
- `cad.assets.check` bütün bağlı dosyaları durumlarıyla tek listede verir ve değişeni yerleştirmeleriyle söyler. (0349)
- Kaynak dosyası içinden değil kaynağından düzenlenir; `cad.blocks.edit` başvurunun içeriğini değiştirmez. (0351 §5)
- Kırpma sınırı yerleştirmenindir; kaynak değişse de kalır. (0351 §1)
- PDF dosyası altlık olabilir; seçilen sayfa KentOS'un kendi okuyucusuyla okunur. (0351 §2)
- Resmin kaynağı komutla değişir: Göm ve Yeniden bağla; kilitli katmandaki resimler atlanır ve sayılır. (0350 §1)
- Birden çok çizim sekmelerde açılır; işler ve paneller öndeki çizimindir. (0351 §3)
- Kaynağın iç içe başvuruları ağ olarak incelenir, derinliği korunur. (1060)
- Tutamağı olmayan DXF ya da DWG nesnesinin kalıcı kimliği içeriğinin özetidir; yenilemede aynı yere başka nesne
  bağlanmaz. (1060 §3)
- Yenileme önizlenir; kullanıcı katman ezmelerini “Katmanları sıfırla” ile kaynağa döndürebilir. (1060)
