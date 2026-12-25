# KentOS CAD kılavuzu — §21 Bağlantı, proje açılışı ve autosave

> [CLAUDE.md](../../CLAUDE.md)'nin 21. bölümüdür; 4 Kasım 2026'da kılavuz küçültülürken buraya taşındı. Koddaki ve ADR'lerdeki “CLAUDE.md §21…” atıfları bu dosyayı gösterir; bölüm numaraları korunur.

## 21. Bağlantı, proje açılışı ve autosave

### 21.1 Sürekli bağlantı

Kaldırıldı (25 Aralık 2026): bulut ve sunucu yoktur. Numara eski atıflar için korunur.

### 21.2 Asenkron açılış

Açılış iptal edilebilir ve generation/revision kontrollüdür.
Geç dönen yükleme kullanıcının yeni belgesini ezmez; doğrulanmamış aday belge
mevcut çalışmanın yerine geçirilmez. Büyük veride bounded bellek kullanın.

### 21.3 Otomatik kayıt

Masaüstü internetsiz çalışır. Kaydedilmemiş işin kurtarma kopyası cihazdadır (ADR 0030); proje dosyasının yerine
geçmez ve kayıt sayılmaz. Yavaş kaydetme sırasında değişen belge eski revision adına temizlenmez.

### 21.4 Doğrulama

Açılışın iptalini, geç dönen yüklemeyi, kaydederken düzenlemeyi, yarıda kalan yazmayı ve kurtarmayı sınayın.
