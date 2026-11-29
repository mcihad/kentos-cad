# ADR 9005: Portalın arayüzü React, TanStack, shadcn/ui ve ReUI ile

- **Durum:** kabul edildi (portal-arayuz dalı)
- **Tarih:** 2026-11-29
- **Bağlam belgesi:** ADR 9000 (bulut portalı); ADR 9402 (portalın kendi DOM yardımcıları; bu kararla arayüz katmanı
  değişti); CLAUDE.md §3 (portal arayüz çatısı ve yeni kütüphane kuralı); plan/bulut.md `BUL-28`

## §1 Bağlam

Sahibin isteği (29 Kasım 2026):

> Portalı saf TypeScript ile yazdık ama tamamen React TanStack sistemine geçeceğiz. Kullanacağım teknolojiler Vite,
> TanStack, React, lucide, Radix, ReUI, shadcn ve gerekli diğer bileşenler. Arayüz çok daha profesyonel olacak ve
> shadcn ReUI standart arayüzüne geçeceğiz. Şimdiki arayüzü tamamen unut, baştan tasarla.

CLAUDE.md §3 o güne kadar portalın arayüzünü DOM `h()` ve `Signal` ile kuruyor ve React'e geçişi yasaklıyordu. Yeni
kütüphane için de kullanıcı onayı istiyordu. Bu istek o onaydır; kural bu kararla değişti.

## §2 Karar

### Yığın

| Katman | Paket (sürüm) | Lisans |
|---|---|---|
| Görünüm | React 19.3, React DOM 19.3 | MIT |
| Adres ve sayfalar | TanStack Router 1.170 (dosya rotaları, `#` geçmişi), router-plugin 1.169 | MIT |
| Veri | TanStack Query 5.108 | MIT |
| Tablolar | TanStack Table 9.3, ReUI DataGrid | MIT |
| Formlar | TanStack Form 1.33, zod 4.6 (aynı şema adreste de kullanılır) | MIT |
| Bileşenler | shadcn/ui (radix-nova), radix-ui 1.8, @base-ui/react 1.9 (tablonun kaydırma alanı), ReUI (badge, data-grid, stepper, timeline) | MIT |
| Biçim | Tailwind 4.3, tw-animate-css, `cn` 0.5 (shadcn-ui/cn; clsx + tailwind-merge yerine, bağımlılıksız) | MIT |
| Simge | lucide-react 1.83 | ISC |
| Yardımcılar | sonner (bildirim), cmdk (komut paleti), recharts 3.8 (grafik), react-day-picker 10 ve date-fns 4 (Türkçe takvim) | MIT |
| Yazı tipi | Geist Variable (fontsource; latin ve latin-ext, Türkçe harfler dahil) | OFL 1.1 |

- Hepsi bakım altında ve tree-shaking'e uygundur.
- Sunucuyla sözleşme değişmedi: `api/client.ts`, `api/portal.ts`, `api/files.ts` ve ts-rs'nin ürettiği türler
  (`api/generated`) olduğu gibi kaldı.
- ReUI'nin getirdiği ama portalın kullanmadığı parçalar silindi: tablo için sürükle-bırak satırlar ve sanal kaydırma.
  Bunlarla birlikte `@dnd-kit/*` (4 paket) ve `@tanstack/react-virtual` da kaldırıldı. Kullanılmayan yedi shadcn
  bileşeni de silindi.

### Yerleşim

| Klasör | İçerik |
|---|---|
| `src/routes/` | Dosya rotaları. Adresler Türkçe kaldı: sunucunun gönderdiği bağlantılar (`#/kurum/{kısa ad}/dosya/{id}`, `#/mesleki/dosya/{id}`, `#/bildirimler`) aynen açılır. `routeTree.gen.ts` üretilir ve depoya girer. |
| `src/features/` | Sayfaların parçaları (dosya, listeler, harç, hesap, yönetim, projeler) |
| `src/components/ui`, `src/components/reui` | shadcn ve ReUI'nin satıcı kodu. Kusur tek yerde, orada düzeltilir. |
| `src/components/` | Portalın kendi çerçevesi: kenar çubuğu, üst çubuk, sayfa, tablo, form, tarih seçici, yüklemeler |
| `src/lib/` | Bağlam, katalog, biçim, kayıt, imza yardımcıları |

### Davranış

- **Adres durumu taşır:** Listenin sekmesi, arama, "bana atananlar", sayfa, dosyanın sekmesi ve hesabın bölümü
  adrestedir. zod ile okunur; eski bağlantıdaki `bana=1` de kabul edilir. Her liste bir bağlantıdır.
- **Veri:**
  - Her ucun bir sorgu anahtarı vardır (`api/queries.ts`). Rotanın yükleyicisi veriyi `ensureQueryData` ile hazırlar.
  - Değişiklik yalnız onu gösteren sorguları tazeler.
  - 401 alınırsa kullanıcı `/giris?sonra=…` sayfasına gider; girişten sonra kaldığı yere döner.
- **Formlar:** Hata, alan bırakılınca ya da form gönderilince görünür. Sunucunun tek bir alanı geri çevirmesi
  (`ApiError.path`) o alanın altında gösterilir.
- **Tarih:** Bütün tarih alanları Türkçe takvimle seçilir: pazartesi başlangıçlı, "29 Kasım 2026" biçiminde.
  Tarayıcının kendi tarih kutusu tarayıcının dilindeki sırayı gösteriyordu; aynı form bir bilgisayarda `11/29/2026`,
  ötekinde `29.11.2026` okunuyordu.
- **Tema:**
  - KentOS laciverti (`#1f4a96`) seçili ve etkin olanı gösterir. Grafik renkleri `tokens.css`'in sırasıdır.
  - `src/theme.test.ts`, `index.css`'i `tokens.css`'e bağlar: biri değişip öbürü değişmezse sınama düşer.
  - Açık ve koyu tema vardır; kullanıcının seçimi saklanır.
  - Kaydırma çubukları ince, yuvarlak ve temanın grisindedir. Bu, sahibin isteğidir (29 Kasım: "temaya uygun ve şık").
- **Telefon:**
  - Dosya listeleri dar ekranda kart olarak gösterilir.
  - Dosyanın adımları tek satırlık bir ilerleme çubuğuna dönüşür.
  - Sekmeler yana kayar.
  - Sayfanın çocukları içeriğinden dar olabilir (`min-w-0`): geniş bir tablo sayfayı genişletmez, kendi kartında kayar.
- **Kod bölme:**
  - Her sayfanın bileşeni ayrı pakettir ve açılınca iner.
  - Rotanın adres şeması ve saf yardımcıları bileşenlerden ayrı, hafif modüllerdedir (`features/dossiers/list-search.ts`,
    `features/dossier/search.ts`). Şema bileşen dosyasındayken tablo, harç ve imza kodu da ilk pakete giriyordu.
- **Kısayollar:** Komut paleti `Ctrl+K` ve `/` ile açılır. Tarayıcının ayırdığı kısayollara (CLAUDE.md §3) dokunulmaz.

### Satıcı kodunda düzeltilenler

- **Komut paleti çöküyordu:** radix-nova'nın `CommandDialog`'u içeriği bir `Command` ile sarmıyor. Palet açılınca
  sayfa "Cannot read properties of undefined (reading 'subscribe')" hatasıyla düşüyordu. Palet artık kendi
  `Command`'ı ile sarılı.
- **Çizgili sekmeler** sayfanın genişliğine yayılıyordu; artık kendi genişliklerinde ve sola dayalılar (`tabs.tsx`).
- **ReUI tablosunda** kullanılmayan adlar `noUnusedLocals` ile düşüyordu; temizlendi.

### Kalanlar ve gidenler

- **Kalan:**
  - `src/styles/tokens.css`: masaüstünün iki sınaması `include_str!` ile okur.
  - `src/styles/fonts.css` ve `assets/fonts`: masaüstünün yazı tipi betikleri okur (`scripts/fonts/*.py`). Portalın
    arayüzü onları artık içe aktarmıyor.
  - `scripts/cdp.mjs` ve `scripts/seed.mjs`.
- **Giden:** `lib/dom.ts`, `lib/signal.ts`, `lib/disposable.ts`, `styles/portal.css`, `styles/accents.css`, `ui/*`,
  `pages/*`, `shell/*` ve `app/*` (`app/imza.ts` `lib/imza.ts`'e taşındı).
- **Betikler:**
  - `scripts/shots.mjs` yeniden yazıldı. Hiçbir şeyi değiştirmeyen bir turdur ve yeniden koşulabilir: 60 görüntü,
    pencereler, koyu tema ve telefon genişliği dahil. KentOS İmza adresini önce kapalı bir porta yöneltir; koştuğu
    bilgisayarın imza servisine hiç istek göndermez.
  - `scripts/forms-shots.mjs` (ADR 9194'ün kabulü) yeni sayfaların `data-slot` kancalarına uyarlandı: `auth-card`,
    `page`, `project-records`, `project-drawing`, `project-access`.

## §3 Ölçümler (29 Kasım 2026)

Yerel derleme. Demo sunucusu `kentos_portal_ui` veritabanı (`kentos-portal-db`), Vite geliştirme sunucusu.

- **Üretim derlemesi:** `pnpm build` (tsc ve Vite) 1,33 saniyede biter.

  | Ölçü | Eski (ADR 9000 §10) | Yeni |
  |---|---|---|
  | JavaScript, ilk açılış | 108 KB (gzip 32 KB), tek paket | 565 KB (gzip 180,5 KB) |
  | CSS, ilk açılış | 45 KB | 179 KB (gzip 26,8 KB) |
  | İlk açılış toplamı | — | 14 dosya, gzip 207,3 KB |
  | Bütün JavaScript (sayfalar açıldıkça iner) | — | 137 dosya, 1767 KB (gzip 562 KB) |
  | En büyük tembel paket | — | istatistik sayfası (recharts), gzip 106 KB |

- **Kod bölmenin etkisi:** Adres şemaları hafif modüllere taşınınca ilk açılış 372,5 KB'tan 208,7 KB gzip'e indi;
  kullanılmayan bileşenler silinince 207,3 KB oldu.
- **Sınamalar:** `pnpm portal:test` 19 sınama geçti (6 dosya):
  - tema renkleri;
  - çalışma bağlamları;
  - sunucunun gönderdiği bağlantıların sayfaları;
  - bildirimin açtığı yer;
  - liste adresi ve sorgusu;
  - dosyanın listesi;
  - biçimlendirme ve kayıtlar.

  `tsc --noEmit` temiz.
- **Görüntü turu:** `scripts/shots.mjs` 60 görüntü aldı. Roller: sistem yöneticisi, belediye sahibi, mimar (büro
  sahibi), doğrulama bekleyen meslek mensubu.
- **Telefon genişliği (390 px):** 36 sayfanın hiçbirinde belge pencereden geniş değil (`scrollWidth` ≤ 390).
- **Koşulmayan:** `scripts/forms-shots.mjs` bu dalda çalıştırılmadı. Masaüstünün canlı form kurulumunu gerektiriyor
  (`apps/desktop/scripts/forms-roles-live.sh`). Seçicileri yeni kancalara uyarlandı.

## §4 Sonuçlar

- **Paket büyüdü:** Portalın ilk paketi eskisinden büyük (gzip 32 KB → 180,5 KB JavaScript). Standart yığının
  bedelidir: React, yönlendirici, sorgu ve zod. Ağır sayfalar tembel iner.
- **Vite uyarısı:** ReUI tablo dosyalarındaki `"use no memo"` yönergesi için uyarı verir. Bu, React Compiler
  yönergesidir; portal React Compiler kullanmadığından etkisizdir.
- **Bileşen ekleme:** Yeni bileşen shadcn ya da ReUI kaydından eklenir (`pnpm dlx shadcn add …`). Eklenen dosya satıcı
  kodudur; portalın kendi kuralı kendi bileşenlerinde durur.
