# KentOS Mimari — yapılacaklar

Güncelleme: 26 Aralık 2026. Yalnız açık işler yazılıdır; biten işin kaydı git geçmişinde ve alanın
[karar dosyasındadır](docs/adr/README.md).

- `[ ]` başlanmadı, `[~]` bir kısmı yapıldı ve satırda kalanı yazılı.
- Sıra bölümlerin sırasıdır. Bir işin bitmesi §22'nin koşullarına bağlıdır.

## 1. DWG ve DXF ile çalışmak (öncelik)

Hedef: DWG ya da DXF açılır, düzenlenir ve aynı dosyaya kaydedilir; anlaşılmayan veri kaybolmaz. Kaydet yalnız
DWG ve DXF yazar; KentOS'un kaydettiği dosya birebir geri açılır ([9501, 9502](docs/adr/dosya-bicimleri.md)).

- [ ] `DWG-04` Açılan dosyanın nesne kimlikleri ve özgün verisi taşınır; değişmeyen nesne olduğu gibi geri yazılır.
- [ ] `DWG-07` Kabul: gerçek ofis çizimleri başka CAD programlarında açılıp gözle ve ölçüyle denetlenir. Yalnız kendi
  okuyucumuzla gidiş dönüş kanıt sayılmaz.

### 1.1 Alışılmış CAD kullanımı (öncelik, 26 Aralık 2026)

Hedef: DWG ile çalışan standart CAD programından gelen kullanıcı yabancılık çekmeden çizer; davranış, sıra, ad, tuş ve
görünüm bildiği gibidir ([9504](docs/adr/arayuz.md)). Kabul: ezbere bilinen komut dizileri (çiz, ötele, buda, yuvarla,
taşı, ölçülendir, yazdır) gerçek pencerede yardım açmadan, tek düzeltme yapmadan biter.

- [ ] `UX-01` Seçim: tık ekler, Shift+tık çıkarır; boş yere tık iki tıklı kutu, sürükleme serbest seçim; seçim sorusunda
  W, C, F, WP, CP, L, P, ALL, R, A, U yazılır; Sil önce toplar, Enter siler.
- [ ] `UX-02` Tutamaç: Enter ve Boşluk esnet, taşı, döndür, ölçekle, aynala arasında gezer; C kopyalar.
- [ ] `UX-03` Koordinat: ikinci nokta imleç girişi açıkken görelidir, `#` mutlak; `.5` ve tek başına `@` okunur.
- [ ] `UX-04` Komut sürerken yazılan kenet (END, MID, CEN…), FROM, TK, M2P; başında `'` olan komut araya girer, başka
  komut kendiliğinden başlamaz.
- [ ] `UX-05` Komutların soru sırası, seçenek harfleri ve `<varsayılan>` gösterimi (ötele, yuvarla, pah, taşı, aynala,
  çokgen, metin, esnet, yakınlaştır).
- [ ] `UX-06` Katmanlar ([ADR 9507](docs/adr/katman-standart.md)): kalan: gruplar dosyada katman süzgeci olur; çizim sırası
  nesnenin olur (ölçümüyle); yalıtımda kilitle ve soluklaştır; nesnenin renk numarasına göre baskı kalemi; saydamlığın ve
  açıklamanın yeri başka programın yazdığı dosyayla sınanır.
- [ ] `UX-07` Şeritteki katman, renk, çizgi tipi ve kalınlık listeleri seçiliye uygulanır, seçim yokken günceli kurar.
- [ ] `UX-08` Ekran: çizim sekmeleri hep görünür ve sağ tık menülüdür; sekmedeki × paftayı silmez; durum çubuğu alışılmış
  sıradadır (▾ ve ☰ ile); Özellikler paletinin adı ve yeri; görünüm denetimi ve gezinme çubuğu; sağ tık menüleri.
- [ ] `UX-09` Eksik komutlar: yazdır, grup, hızlı seç, metin düzenle (çift tık), OOPS, nesne gizle, benzerini ekle, yazılan
  ayar adları (LTSCALE, OSMODE, FILLETRAD…).
- [ ] `UX-10` Özellikler paleti: bölümler ve satırların sırası ve adı (Genel, Geometri, Metin, Çeşitli), tür listesi, nesne
  seç ve hızlı seç düğmeleri, seçim yokken güncel değerler, karışık seçimde `*DEĞİŞİK*`.
- [ ] `UX-11` Blok öznitelikleri: ATTDEF, ATTEDIT, EATTEDIT, BATTMAN, ATTSYNC, ATTDISP, ATTREQ adları ve soruları; görünmez,
  sabit, doğrulanan, önceden dolu kipleri; çift tıkla düzenleme.
- [ ] `UX-12` Kısayollar ve takma adlar: standart tuş ve takma ad listesinin tamamı tek tek denetlenir; karşılığı olmayan
  yazılır, başka işe giden kalmaz.
- [ ] `UX-13` Şerit sekmeleri: her sekmenin grupları, düğmelerin sırası ve açılır listeleri standart yerleşimle tek tek
  karşılaştırılır; bağlamsal sekmeler (Tarama, Metin, Dizi, Blok) tamamlanır.

Görünüm (renk, simge, yazı) sahibince beğenildi: bu işlerde değiştirilmez.

## 2. Dağıtım

- [ ] `NCZ-01` **Dağıtım kapısı.** `kentos-ncz` GPL-2.0-or-later bir kaynaktan türetildi. Yazarı KentOS'a izin veren bir
  lisans ya da yazılı izin vermeden NCZ okuyucusunu içeren hiçbir derleme dağıtılmaz.

## 3. Sayısal doğruluk

- [ ] `NUM-01` Yeni her hesap bağımsız başvuruyla ve sınır durumlarıyla sınanır; kural
  [sayısal temel](docs/specs/numeric-policy.md) ve CLAUDE.md §23'tedir.
- [ ] `NUM-02` Üreteç başvurularının makineye göre değişen son basamakları (37 üreteç; en çok 1,7e-12) kaynağında
  düzeltilir, tolerans büyütülmez.

## 4. Mimari ve BIM

Araştırma: [BIM, IFC ve yönetmelik](docs/research/2026-11-15-bim-ifc-yonetmelik.md). “Yönetmeliğe uygun” denmez; hangi
kabulün sağlandığı söylenir.

- [~] `BIM-06` Binanın 3B görünümü. Kalan: tadilat rengi, katlar arası örtüşme, büyük modelde yalnız değişeni okumak.
- [~] `BIM-12` Tipler ve katmanlı yapı. Kalan: giydirme cephe ve rampa tipi, profil takımı, eski sürüm denetimi, ofis
  kitaplığı.
- [~] `BIM-13` Mevzuat denetimleri. Kalan: öbür asgari alanlar, BYKHY 50/2, 50/6 ve 51, konut dışı kullanımlar.
- [~] `BIM-14` Ruhsat paketi. Kalan: kontrol formunun kalıcı kaynak türü.
- [~] `BIM-15` Teslim kaydı. Kalan: karşılaştırmanın salt okuyan komutu, künyesi kesilmiş revizyon kopyası.
- [ ] `BIM-16` Büro ve belediye pilotu (sahibin işi): bir konut, bir ticaret ve konut projesi, idarenin yazılı cevabı.
- [~] `BIM-17` Statik ve tesisat modeli altlığı, çakışma. Kalan: çakışmanın BCF'si, sorunların notlarda saklanması.
- [~] `BIM-18` İdare incelemesi. Kalan: imar denetimi, e-PYS aktarımı, kat kat görüntüleme ve süzgeçler.
- [ ] `BIM-20` Hız: 2+1 daire en çok 80 etkileşim ve 100 saniye (ölçülen: 82 ve 121,3).
- [ ] `BIM-21` Mimari kullanım kalanları: 1:20 kasa profili ve perde taraması, çokgen oda, mimari kenet süzgeci, çift
  tıkla oda, dört kanatta eşit olmayan kanat, modül seçenekleri arasında eşleme, kitaplık kaynağının izlenmesi.
- [ ] `BIM-22` Erişilebilirlik denetimi (TS 9111); standardın metni bekleniyor.
- [ ] `BIM-23` Sunum çıktısı: perspektif, gölge ve malzemeli görüntü.
- [~] `IFC-03` Mobilya ve vitrifiyenin gerçek biçimi.
- [~] `IFC-04` Kolon, kiriş, dikme, çatı ve eğik döşemede profil ve katman takımı kullanımları.
- [~] `IFC-08` Disiplin modelinin formunun yazımı, çizimdeki formun teslim edilen modelden okunması.
- [~] `IFC-09` Altlık model: gösterilemeyen nesnenin işareti, büyük modelde planın arka planda hesaplanması.
- [ ] `IFC-11` Eski IFC sürümlerini okuma, sürüm takibi ve sertifika kararı.
- [~] `IFC-12` IFC görüntüleyici: çokgenle alan, dik uzaklık, ölçülerin saklanması, kesiti döndürmek.

## 5. Çizim

- [ ] `CAD-20` Adlı nesne grubu: birleştir, çöz, gruba ekle.
- [ ] `CAD-21` Dış başvuruyu yerinde düzenleme.
- [ ] `CAD-22` Çoklu çizgi stili: aralıklar, uç kapakları, dolgu.
- [ ] `CAD-23` Eylem kaydedici: yapılan komutları betiğe çevirir.
- [ ] `CAD-24` Seçilenleri kaydet ve Başka çizimden al için ürün komutu (Python, MCP ve eklenti de yapabilsin).
- [ ] `REN-18` Çizgi tipi deseninin her köşede yeniden başlaması seçeneği.
- [ ] `UI-13` Erişilebilirlik ağacı: bileşenlerin adı, rolü ve değeri ekran okuyucuya ulaşır.

## 6. Pafta ve çıktı

- [ ] `OUT-06` Yazıcı ve plotter seçimi, kopya sayısı, kâğıt kaynağı; model alanından pencereyle hızlı çıktı.
- [ ] `OUT-07` Kalem tablosu: renge ya da katmana göre çıktı kalınlığı ve rengi; tek renk ve gri çıktı.
- [ ] `OUT-05` Görünümü ya da seçilen alanı verilen çözünürlükte resim olarak kaydetme ve panoya kopyalama.
- [~] `OUT-08` Pafta tasarımcısı değişikliklerini `cad.sheets.edit` ile yazar (geçmişte komut görünür, tekrar oynatılır).
- [ ] `OUT-09` Paftanın SVG ve PNG çıktısı, `.kpafta` alışverişi ve Şablon olarak kaydet için ürün komutu.

## 7. Dosya ve bakım

- [ ] `FILE-26` Kurtarma kopyası bütün çizim yerine değişiklik günlüğüyle yazılır; kayıt sürerken de kopya yazılır.
- [ ] `FILE-27` Akarak yazma ve doğrulama: kaydın bellek artışı bugün dosyanın yaklaşık 6,6 katı.
- [ ] `BAK-01` DWG ve DXF içindeki KentOS belgesinin kodlaması sadeleşir; bağımsız okuyucu (`tools/kcad/kcad.py`) onu izler.
- [ ] `BAK-02` Kod yorumlarında ve dosya adlarında kalan başka uygulama adları (dokunuldukça).
- [ ] `BAK-03` “the web” anan yorumlar (dokunuldukça; `make guard` sayar, sayı yalnız azalır).

## 20. Performans

Hedefler [performans kararındadır](docs/adr/performans.md); ölçüm donanım, sürücü, kalite ve commit bilgisiyle yazılır.

- [ ] `PERF-05` İlk pencere, dosya açma ve kaydetme, boşta güç ve Python açılışı için hedefler ölçümden önce yazılır.
- [~] `PERF-13` 10⁶ nesnede ilk kare (1,48 s) ve Hepsini seç (1,15 s) kısalır; duruştaki yeniden yerleşim (~50 ms).
- [ ] `TEST-07` Dosya okuyucularına bozuk girdi derlemi: panik, zaman aşımı ve bellek taşması hatadır.
- [ ] `TEST-11` macOS, Windows ve Linux'ta derleme ve temel sınama.

## 22. Bir işin bitmesi

1. Hesap tek Rust kaynağındadır; arayüz, Python, MCP ve eklenti aynı komutu çağırır (CLAUDE.md §9.2).
2. Komutun girdisi, sonucu, hatası, iptali ve geri alması sınanır; DWG ve DXF etkisi ve kaybı bilinir.
3. Görünen iş gerçek pencerede, fare ve klavyeyle denenir; resmine bakılır.
4. İlgili sınamalar ve `make guard` yeşildir; koşulmayan sınama nedeniyle söylenir.
5. Karar alanın karar dosyasına, komut kataloğa yazılır.
