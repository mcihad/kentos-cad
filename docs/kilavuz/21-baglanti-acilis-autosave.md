# KentOS CAD kılavuzu — §21 Proje açılışı ve otomatik kayıt

> [CLAUDE.md](../../CLAUDE.md)'nin 21. bölümüdür. Koddaki “CLAUDE.md §21…” atıfları bu dosyayı gösterir.

## 21. Proje açılışı ve otomatik kayıt

### 21.2 Asenkron açılış

Açılış iptal edilebilir ve generation/revision kontrollüdür.
Geç dönen yükleme kullanıcının yeni belgesini ezmez; doğrulanmamış aday belge
mevcut çalışmanın yerine geçirilmez. Büyük veride bounded bellek kullanın.

### 21.3 Otomatik kayıt

Masaüstü internetsiz çalışır. Kaydedilmemiş işin kurtarma kopyası cihazdadır (ADR 0030); proje dosyasının yerine
geçmez ve kayıt sayılmaz. Yavaş kaydetme sırasında değişen belge eski revision adına temizlenmez.

### 21.4 Doğrulama

Açılışın iptalini, geç dönen yüklemeyi, kaydederken düzenlemeyi, yarıda kalan yazmayı ve kurtarmayı sınayın.
