# Mevzuat Denetimi

Açık mimari projeyi (DWG ya da DXF) imar planına ve yapı mevzuatına göre **aşama aşama** denetler, aykırı yerleri planın
resmi üzerinde kırmızıyla gösterir ve maddesiyle birlikte **PDF rapor** yazar. Çizime dokunmaz: denetim yalnız okur.

## Kullanım

Şeritteki **Mevzuat** sekmesi:

- **Tam denetim** bütün aşamaları sırayla denetler. **İmar denetimi**, **Yangın merdiveni** ve öbür düğmeler yalnız
  kendi konularını denetler; her denetim ayrı saklanır, ayrı rapor edilir.
- **Denetim paneli** sonucu gösterir: aşamalarına göre bulgular, işaretli resim, maddenin metni, ölçülen ve istenen değer.
  Bulguya ya da yerine basınca çizim oraya gider. **Karar ver** ile bir bulguya kendi kararınızı ve gerekçenizi yazarsınız;
  rapora ikisi birlikte girer, aynı bulgu sürdükçe karar da kalır.
  Panel öndeki çizimi gösterir; başka çizime geçince yazdıklarınız kendi çiziminde kalır, “Farklı kaydet”te yeni dosyaya
  da geçer.
- **Rapor al** denetimin PDF'ini yazar.
- **Asistan** aynı denetimleri sözle yapar: “Bu projeyi imar mevzuatına göre denetle”, “Yangın merdivenini denetle ve
  raporunu yaz”. Düğmenin kendisini çalıştırır; sonuç yine paneldedir. İmar durumunu söylerseniz (ön bahçe 5 m, Yençok
  12,50 m …) panele yazıp ona göre denetler.

| Sıra | Aşama | Bakılan |
|---|---|---|
| 1 | İmar ve yaklaşma mesafeleri | Parselin genişliği, derinliği ve alanı; yapının parseldeki yeri, bahçe mesafeleri, TAKS, KAKS, kat adedi |
| 2 | Yükseklik, çatı ve çıkmalar | Su basman, kat ve bina yükseklikleri, çıkma, saçak, mahya, çatı eğimi |
| 3 | Giriş, merdiven ve asansör | Bina girişi, ortak merdiven, asansör, ışıklık ve hava bacaları |
| 4 | Bağımsız bölümler | Mahal ölçüleri, koridorlar, kapı ve pencereler; kapıcı dairesi, bekçi odası, kontrol kulübesi, dükkân ve pasaj |
| 5 | Yangın ve kaçış | Kaçış merdiveni, kaçış uzaklığı, çıkışlar, yangın bölmeleri |
| 6 | Erişilebilirlik | Erişilebilirlik Kontrol Formu'nun soruları: giriş, giriş rampası, hol ve kapılar, merdiven, asansörün kapısı, önü ve yolu, engelli tuvaleti ve otopark yeri |
| 7 | Otopark ve sığınak | Otopark yerlerinin sayısı, ölçüsü ve önündeki yol; otopark kapısı ve rampası; sığınağın gerekip gerekmediği, alanı, yüksekliği |
| 8 | Dijital proje (BIM) | Katman, blok ve dosya adları, mahal numaraları, yazı, çizgi tipi, taramalar |

Çizimde yazmayan ya da yanlış okunan bilgiyi (kullanım, nizam, TAKS, bahçe mesafeleri …) panele yazarsınız; sizin
yazdığınız önce gelir ve o çizim için saklanır.

### Çizim nasıl okunur

Projenin KentOS'ta çizilmiş olması gerekmez: denetim, çizgilerin katman adına ve içlerindeki yazıya bakar. Büyük küçük
harf ve Türkçe işaretler fark etmez.

| Aranan | Nasıl tanınır |
|---|---|
| Hangi çizim olduğu | başlığından: VAZİYET PLANI, ZEMİN KAT PLANI, 1.–3. KAT PLANI, A-A KESİTİ |
| Parsel, yapı, yol | katmanının adından: PARSEL ya da ARSA; YAPI, BİNA ya da OTURUM; YOL. Parsel ve yapı kapalı çizgi olmalıdır |
| Çıkma, otopark yeri, kesit, kot | katmanının adından: ÇIKMA ya da BALKON; OTOPARK; KESİT; KOT |
| Mahal | içindeki addan: SALON, YATAK ODASI, MUTFAK, WC, KAT HOLÜ, IŞIKLIK, DÜKKÂN, PASAJ, SIĞINAK … |
| Kapıcı dairesi, bekçi odası, kontrol kulübesi | içine yazılan addan |
| Engelli tuvaleti, engelli otopark yeri | içindeki yazıdan: ENGELLİ WC, ERİŞİLEBİLİR TUVALET; otopark yerinde ENGELLİ |
| Giriş rampası | RAMPA yazısından ya da katmanından; eğimi yazısından okunur (%8), yüksekliği boyundan bulunur |
| Asansörün kapısı | kuyu duvarındaki boşluktan: panelleri çizilmişse sürgülü, kanadı çizilmişse dışa açılan kapıdır; ikisi de yoksa sürgülü sayılır |
| İmar durumu | çizimdeki tablodan (YAPI NİZAMI, KULLANIM, KAT ADEDİ, TAKS, KAKS …); yoksa panele yazarsınız |

## Belgeler: kendi yönetmeliğiniz ve plan notunuz

Eklenti şu belgelerle gelir: Planlı Alanlar İmar Yönetmeliği, Binaların Yangından Korunması Hakkında Yönetmelik, Otopark
Yönetmeliği ile Ek-1 tablosu, Sığınak Yönetmeliği, Erişilebilirlik Kontrol Formu (Yapı Denetimi Uygulama Yönetmeliği
Ek-3 Form-1), Dijital Proje (BIM) Yönetmeliği ile EK-2, EK-3 ve EK-4, Sivas Belediyesi İmar Yönetmeliği. Belediyenin yönetmeliği kendi yerinde geçerlidir: **Kurum ayarları**nda kurumun adı
“Sivas …” olunca denetime girer, başka kurumda kapalıdır. Her kurum kendi belgesini **Belgeler** panelinden ekler:

- **Belge ekle:** PDF, Word (docx) ya da düz metin. Yönetmelik maddelerine ve fıkralarına, plan notu numaralarına ayrılır.
  Taranmış PDF'te yazı yoktur; metnini ekleyin. Belge değişince yenisini “yeni metni” diye ekleyin: sözü değişmeyen
  hükümlerin konusu, kuralı ve onayı kalır.
- **Yapay zekâ okusun:** hükümler bir kez konularına ayrılır, ölçülü olanlardan kural önerilir. Denetim ondan sonra yalnız
  ilgili hükümleri sorar; sonradan da okutabilirsiniz (Öneriler sayfasında **Kuralları çıkar**).
- **Öneriler:** önerilen her kuralı hükmüyle yan yana görür, onaylar, düzeltir ya da kendiniz yazarsınız. Onaylanan hüküm
  yapay zekâya sorulmadan, hep aynı kuralla denetlenir. “Dikkat” diyeni iyi okuyun: yapay zekâ ikinci okumada başka
  anlamıştır ya da kural başka bir maddeyle çelişir. Hükmü elle bakılacaklara ayırabilir, denetimden çıkarabilirsiniz.
- **Kullan / kapat:** hangi belgelerin denetime gireceğini seçersiniz; eklentiyle gelenler de kapatılabilir.
- **Kendi kuralım:** ölçüyü, sınırı ve nerede geçerli olduğunu yazarsınız (ör. ayrık nizamda yan bahçe en az 4,00 m, ya da
  `3,00 + 0,50 × (kat adedi − 4)`); yapay zekâ gerekmez.

Aynı ölçüye birden çok belge sınır koyarsa önce plan ve plan notu, sonra kurumun kendi kuralı, belediyenin yönetmeliği ve
Planlı Alanlar İmar Yönetmeliği uygulanır (o yönetmeliğin 69. maddesi). Hüküm bir kez, bağlayan maddesiyle yazılır.
Yangın, otopark, sığınak ve dijital proje yönetmelikleri yerel hükümle yumuşamaz; belediyenin ya da planın daha çok
istediği (ör. daireye 1 otopark yeri) onlarla birlikte denetlenir. Erişilebilirlik Kontrol Formu bu yönetmeliklerin ve
TS 9111'in ölçülerini yeniden sorar: aynı ölçüyü isteyen madde varsa bulgu o maddeyle yazılır, form daha çoğunu istiyorsa
formun sorusuyla. Yalnız yapay zekânın okuduğu bir hüküm, hazır kuralın
bulduğu aykırılığı silmez: bulgu incelemeye kalır.

**Kurum ayarları**nda kurumun adı, birimi, amblemi ve denetleyen kişi yazılır; raporun başında görünür. **Kurum paketi**
belgeleri, kuralları, öğrenilenleri ve kurum bilgisini tek dosyada başka bilgisayara taşır.

## Yapay zekâ

Eklentinin kendi anahtarı ya da sunucusu yoktur: KentOS'ta **Uygulama ayarları › Yapay zekâ**'da seçili ajanı kullanır.
Kurumun kendi sunucusundaki küçük bir dil modeli de yeter, çünkü iş bölünmüştür: **model hükmü yorumlar, ölçen ve
karşılaştıran koddur.** Modele her seferinde tek hüküm ve çizimden ölçülen değerler verilir; hükümde yazmayan bir sınırı,
ölçüyle çelişen bir sonucu ya da hükümde geçmeyen bir alıntıyı kod geri çevirir. Sonuca varamadığı hüküm “uygun” sayılmaz,
uzman incelemesine kalır.

- Eklentiyle gelen belgelerin ölçülebilen hükümlerinin **hazır kuralı** vardır: ajansız ve ücretsiz denetlenir.
- Yorumlanan hüküm **saklanır**: benzer projede yeniden sorulmaz.
- Ajan yoksa, sunucusu kapalıysa ya da yarıda kalırsa denetim beklemeden hazır kurallarla sürer; sorulamayan hükümler
  raporda yazar.
- **Ajana giden:** hükmün metni, çizimden ölçülen değerler, mahal ya da katman adları ve hükmün aradığı sözcüğü taşıyan
  çizim yazıları (en çok 20'si). Çizimin kendisi, resmi ve rapora yazdığınız adlar gönderilmez.

## Neyin nerede durduğu

Denetimler, belgeler ve ayarlar eklentinin bu bilgisayardaki veri klasöründedir (`ctx.data`): `belgeler/` eklediğiniz
belgeler, `denetimler/` son 40 denetim ve resimleri, `projeler/` çizim başına yazdığınız bilgiler, `ogrenilen.json`,
`kurum.json`, `amblem.png`, `ayarlar.json`. Çizime ve proje dosyasına hiçbir şey yazılmaz.

## Sınırlar

- Rapor ön denetimdir; ilgili idarenin incelemesinin ve onayının yerine geçmez.
- Çizimde gösterilmeyen şey denetlenmez, “çizimde bilgisi eksik” diye yazılır: bir şeye “yok” denmesi için onu gösterecek
  çizim dosyada olmalıdır. Rapor, hesap, malzeme ve tesisat isteyen hükümler “belgesinden bakılacak” listesindedir.
- Çatı planı okunmaz: saçağın parsel sınırına, çatıyı aşan bacalara ve çatı teraslarına elle bakılır.
- Gereken otopark ve sığınak konut ve dükkân için hesaplanır; başka kullanımda (okul, otel, hastane …) gereken sayı
  yönetmeliğin o kullanıma ayırdığı satırdan elle bulunur.
- TS 9111 gibi standartların metni eklentiyle gelmez (dağıtımı serbest değildir). Erişilebilirlik, kontrol formunun
  yazdığı ölçülerle denetlenir; formun çizimden ölçülemeyen soruları (korkuluk, kaplama, işaret, kabinin içi …) nereye
  bakılacağıyla birlikte listelenir.
- Dijital Proje Yönetmeliği 1.9.2027'de yürürlüğe girer; o güne kadar bulguları hazırlık içindir.

## Geliştirme

- `src/mevzuat_denetimi/belgeler/<belge>/`: `belge.json` (adı, türü, kaynağı), `metin.txt` (hükümler), `denetimler.json`
  (hangi hüküm hangi konuda, hazır kuralı). Yeni bir belge bu üç dosyadır; kod değişmez. `belge.json`'daki `place`
  belediye yönetmeliğinin yeridir; `when` belgenin hangi projede arandığını, `unless` aranmadığında yazılacak sözü,
  `repeats` başka yönetmelikleri yineleyen bir kontrol formu olduğunu söyler.
- `manifest.json`, `ui/`, `buttons.py`, EK-2, EK-3, EK-4 metinleri ve `veri/ek-kodlari.json` üretilir, elle değiştirilmez:
  `python3 scripts/mevzuat/denetim_eklentisi.py` (`--check` denetler).
- `kentos kek test paket/eklentiler/mevzuat-denetimi` eklentinin kendi sınamalarını, `python/tests/test_mevzuat_denetimi.py`
  örnek proje üzerinde bütün komutlarını sınar (`samples/mevzuat_ornek.py` bilinen aykırılıkları yazar).
