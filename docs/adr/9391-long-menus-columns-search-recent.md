# ADR 9391: Uzun menüler: sütunlar, menünün kendi araması ve son kullanılanlar

- **Durum:** kabul edildi (2026-12-01). Kaynak: kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`, G30-45).
- **İlgili:**
  - [ADR 9390](9390-ribbon-grid-corner-and-tab-balance.md): grubun köşe paneli, katalogdaki bölümler, aileler.
  - [ADR 9342](9342-file-menu-prerequisites-and-add-data-groups.md): açılır menünün başlıklı blokları.

## Bağlam

İncelemede Mimari › Proje › Diğer 27 öğeyi tek sütunda listeliyordu ve menü pencerenin altına iniyordu. Seçim süzgeci 33,
CBS'nin Değiştir › Diğer'i 22, Altlık 17 öğeydi. Başlık, ayraç ve arama yoktu. Kullanıcı aradığını menüde bulamayıp
Menülerde ara'ya dönüyordu.

ADR 9390 listelerin yükünü azalttı ve onlara bölümler verdi: köşe listelerinin katalogdaki başlıkları, ailelerin
bölümleri, Seçim süzgeci'nin üç bölümü. Bu ADR uzun listenin nasıl çizildiğini ve arandığını belirler.

## Araştırma

- **Şerit kılavuzu** (Microsoft, “Ribbons”, <https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-ribbons>): uzun
  açılır listeler başlıklı bölümlere ayrılır. Galeri ve menü, bir bakışta taranabilecek kadar kısa tutulur.
- **Bölünmüş düğme** (<https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons>): listesi bir işin
  çeşitleridir. Seçenek çoğaldıkça liste bölümlere ayrılır.
- **KentOS'ta var olan:**
  - Menülerde ara (`ribbon_search.rs`) Türkçe harfleri katlar ve takma adları arar (`CIZGI`, `L`).
  - Menünün kendi araması aynı alışkanlığı listenin içine taşır.

## Karar

1. **Uzun menü:** 12'den çok komutu (komut ve alt menü) olan menü uzundur (`context_menu::LONG`). Uzun menü iki, 24'ten
   çok komutta üç sütunda açılır (`Menu::column_starts`).
   - Sütunlar aşağı yukarı eşit boydadır. Bir bölüm (başlık ya da ayraç ve ardındaki satırlar) sütunlara bölünmez.
     Üst üste duran başlıklar birlikte kalır.
   - Bölümsüz bir liste satırlarından bölünür.
   - Sütunun başına ayraç çizilmez.
2. **Menünün kendi araması:** uzun menünün başında arama satırı durur: büyüteç ve “Bu listede aramak için yazın”.
   - Menü açıkken yazılan harfler satırı doldurur, menü yazılanı söyleyen satırlara iner (`Menu::filtered`):
     - komut adıyla ya da takma adıyla (`Menu::keywords`; komutun ve yöntemin takma adları) bulunur;
     - Türkçe harfler katlanır (`fold`: ı ile i, ş ile s …);
     - alt menü adıyla ya da satırlarıyla kalır;
     - kalan satırların bölüm başlıkları üstlerinde kalır, bölümler arasında tek çizgi durur.
   - Hiçbir şey kalmazsa ““x” bu listede yok” der.
   - İlk kalan satır vurgulanır, Enter onu çalıştırır.
   - Geri silme bir harf siler. Esc önce yazılanı temizler (“Esc temizler”), sonra menüyü kapatır. Bir şey yazıldıktan
     sonra boşluk sözcükleri ayırır.
   - Ctrl ve ⌘ ile basılan tuşlar menünün değildir.
3. **Son kullanılanlar:** uygulama şeritten, menüden ya da tuştan çalıştırılan komutları en yenisi önde tutar (`App::
   recent_runs`, 12). Uzun bir listede o listenin son çalıştırılan beş komutu en üstte, “Son kullanılanlar”
   başlığıyla durur; kendi bölümlerinde de kalırlar.
   - Grubun köşe ve katlanmış paneli uzunsa grubun bütün komutlarından (`Group::recent`), açılır menü kendi
     komutlarından seçer.
   - Kısa listede bu bölüm yoktur: bir bakışta okunur.
4. **Köşe paneli:** grubun seyrek araçlarının katalogda kendi bölümleri varsa “Diğer araçlar” başlığı yazılmaz,
   bölümler kendilerini söyler.
5. **İki tık:** katlanmış grubun paneli seyrek araçlarını bölüm olarak taşır (ADR 9390). Aileler üzerine gelince açılır.
   Dar pencerede her komut en çok iki tıklamadadır: paneli açan ve satırı seçen.

| Modül | Var mı | Gerekçe |
|---|---|---|
| Mimari, Harita, Yol, CBS | var | Menü kitin ortak bileşenidir; her modülün uzun listesi böyle açılır (Mimari › Proje'nin köşesi, CBS'nin Veri ekle'si, Seçim süzgeci, Ölçülendirme, Kısıt) |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı, eklenti | yok | Bu iş menünün çizimi ve aramasıdır; komut değişmedi. Kanallar komutu adıyla çağırır. |

## Sınırlar

- Satırların bir satırlık açıklaması ve “Gruba sabitle” incelemenin önerileri arasındaydı (§3), kabul ölçütü değildi.
  Yapılmadı: açıklama komutun ipucundadır.
- Sütunlar arasında ←/→ ile gezilmez. ↑/↓ satırları sırasıyla dolaşır, → alt menüyü açar.

## Doğrulama

- Kit (`kentos-ui --features snapshot --lib context_menu`, 15 sınama):
  - Türkçe harfler katlanır;
  - arama harf alır ve geri verir, denetim tuşunu almaz;
  - uzun menü bölümleriyle iki, 24'ü geçince üç sütun alır;
  - arama satırları başlıklarıyla tutar, takma adla bulur, hiçbir şey kalmazsa söyler.
- Masaüstü (`long_menu_tests`):
  - son çalıştırılan komutlar en yenisi önde, birer kez tutulur;
  - uzun liste Son kullanılanlar ile başlar, kısa liste başlamaz, satır takma adlarını taşır;
  - gerçek pencerede Mimari › Proje'nin köşesinde “MALZ” yazınca Malzemeler kalır, Oda modülleri gider, Esc temizler.
- Resimler: `.run/gui-evidence/kullanim-9391/`:
  - Proje'nin köşesi bütün ve “tip” ile süzülmüş;
  - CBS'nin Veri ekle ▾'i;
  - 1372 × 760'ta Seçim süzgeci (üç sütun) ve Ölçülendirme (iki sütun), ikisi de ekranın içinde.
