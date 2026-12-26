# Kurulum ve bakım

Maddelerin sonundaki numara eski ADR'nindir (bkz. [dizin](README.md)).

- Çalışırken okunan dosya üç yerdedir: program, kaynak ve kullanıcı klasörü; yerini `kentos_launch::install` söyler.
  (9312)
- Depodan çalışan program kaynağı `paket/`'ten bulur; `KENTOS_RESOURCES_DIR` ve `KENTOS_USER_DIR` başka yeri gösterir.
  (9312 §3)
- Programın yazdığı dosyanın klasörünü `Folder` söyler; başka kod ortam değişkeni okumaz. (9253)
- Windows'ta kullanıcıyla taşınan dosya `%APPDATA%`'da, bu bilgisayarda kalan `%LOCALAPPDATA%`'dadır. (9253)
- Yazı tipleri `paket/fonts` altındadır; listeler oradan ve kullanıcının `fonts` klasöründen kurulur. (9313)
- Arial ve Times New Roman dosyası dağıtılmaz; kullanıcının ya da sistemin dosyası okunur, yoksa ölçüsü aynı olan
  ikizi çizer. (9311)
- Kod rustfmt'ın varsayılanıyla biçimlenir. (9400 §2)
- Kaynak boyunun tabanı yalnız küçülür. (9400 §3)
- `make guard` derleme istemeyen bütün bekçileri koşar; biri kırmızı olsa da hepsi koşar. (9400 §4)
- Ağır iş (`scripts/dev/svc.sh heavy`) geliştiricinin öbür işlerini boğmaz: Linux'ta kendi systemd kapsamında en çok 8
  çekirdek, 10 GB bellek ve 1 GB takasla, düşük öncelikle koşar. Bellek sınırını aşan iş durdurulur, masaüstü değil.
  `KENTOS_HEAVY_UNLIMITED=1` sınırları kaldırır (başarım ölçümü). (9515)
- Bir crate'in bütünleşik sınamaları tek ikilidedir. (9400 §5)
- Refactor davranışı değiştirmez; doğruluk düzeltmesi ayrı commit'tir ve önce kırmızı olan sınamayla gelir. (9400 §6)
- İnceleme kod okunarak yapılır; bulgu dosya ve satırıyla yazılır. (9400 §1)
