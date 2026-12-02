# KentOS CAD kılavuzu — §0 Güncel karar özeti: Yol

> §0'ın bir alanı ([dizin](00-guncel-karar-ozeti.md)). Yol modülünün kararları; ayrıntılı plan plan/road.md'dedir. Yeni karar bu dosyanın başına yazılır; en yenisi üsttedir.

- **Geometri motorunda XYZ: arazi noktaları, kırık çizgiler ve koridor çıktısı XYZ taşır. Yatay eksen ve boykesit
  (istasyon, kot) alanın modeli olarak kalır. Uygulama bekliyor (2 Aralık 2026;
  [ADR 9407](../adr/9407-xyz-geometry.md), plan/geometri.md).**

- **KentOS Yol: arazi, aks, boykesit, enkesit, koridor, kübaj ve yol projesi (3 Kasım 2026; [plan/road.md](../../plan/road.md), [ADR 0900](../../docs/adr/0900-road-terrain-surface.md)–[0911](../../docs/adr/0911-road-project-tree-views-and-rebuild.md)).**
  Ayrı ürün modülü (`CadWork::Road`, `Module::Road`, `kentos-yol`; dal `road-01-yuzey`'den birleşti). Hesap
  `crates/shared/road` (`kentos-road`: kısıtlı Delaunay `kentos.cdt/1`, aks ve km denklemleri, düşey kurplar, tip kesit
  ve kesit hattı, dever, koridor, uç alan/prizmoidal ve yüzey hacmi, Brükner, menfez, duvar, otokorkuluk, kavşak, ön
  güzergâh); imar planı da kullanabilsin diye paylaşılır. Projenin yol ayarları `settings.road` (`.kcad` şema 162,
  yalnız yol projesinde; yüzeyler, akslar, boykesitler, tip kesitler, kesit takımları, deverler, koridorlar, kübajlar,
  Brüknerler, pafta takımları, korkuluk, menfez, duvar, poz defteri, kavşaklar, yol çizimlerinin kaydı); sonuçlar
  yazılmaz, açılışta kaynaklardan kurulur. Komutlar `road.*` (terrains, alignments, profiles, templates, sections,
  superelevations, corridors, volumes, hauls, stakeout, sheets, guardrails, culverts, walls, pay, junctions, routes,
  project) ve `file.import/export.landxml`, `file.export.ifc` (IFC 4.3 IfcAlignment); her biri ≥20 bağımsız Python
  başvurulu ortak durumla, Python `kentos.road`, MCP. Masaüstünde Arazi, Güzergâh ve Koridor sekmeleri ve pencereleri,
  3B sahne, Yol projesi paneli (KentOS UI'ın durum hapı ve durum ağacıyla, eskiyen çizimleri yeniden üretme,
  kendiliğinden yeniden üret) ve Görünüşler (plan, boykesit ve enkesit tek km'de). Standart profili (KGM) sahibin
  kaynağını bekler, değer uydurulmaz. Resimler snapshot'la; gerçek pencerede elle kabul açık.

- **KentOS Yol: üstyapı, formasyon, kübaj kuralları ve Yol pencerelerinin düzeni (4 Kasım 2026; [ADR 0975](../../docs/adr/0975-road-pavement-formation-and-volume-rules.md), plan/road.md Y26, dal `road-03-ustyapi`).**
  - **Üstyapı:** tip kesitin `pavement`'ıdır: tabakalar yukarıdan aşağı, bitmiş yüze paralel; kenar dik ya da şevli
    (Civil 3D'nin şeridi ve ShoulderExtendAll'u). Bitmiş çizginin üstüne ve kesitin izinin dışına taşmaz.
    `kentos_road::section::pavement` tabaka alanlarını ve formasyonu kesin integralle hesaplar.
  - **Kübaj kuralları:** `rule` NETPRO'nun adlarını taşır (Yol–Zemin, Formasyon–Zemin, Yol–Bitkisel Toprak,
    Formasyon–Bitkisel Toprak). Kural yoksa davranış öncekidir. Formasyondan kazı yolun kazısı + zeminin altındaki
    üstyapıdır, dolgu yolun dolgusu − üstündekidir. Cetvel tabaka hacimlerini taşır; uyarı kodu `pavement_unbuilt`'tir.
  - **Pencere düzeni:** sahibin “dialog formları çok karmaşık” sözü üzerine Yol pencereleri tek iskelettedir
    (`road_dialog::RoadDialog`, DESIGN.md §7.19). Solda gruplu form, sağda çizim, en çok dört özet ve parçalı seçimle tek
    tablo, alt çubukta tek birincil eylem vardır. Yalnız okuyan pencerede Önizle yoktur. Denetim sınırları formun son
    bölümüdür ve kaydedilmemiş tanımı okur (Dever, Y27.3; oran sınırı 1:n'nin n'i). Yardımcı pencere üst pencerenin
    yerine açılır, “Geri” ile döner, sonucu üstün formuna yazar (Genişletme önerisi, Y28.3). Çizim alanı
    görüntüleyicidir (`widget::picture::Picture`, ADR 0937): yakınlaştır, kaydır, PNG kaydet; büyüyen pencerede
    `widget::grow::Grows` ile kalan yeri alır; `layout` görüntüleyicinin durumunu değiştirmez (diyalog iki kez yerleştirir). Tablolar kitin veri tablosudur (`road_dialog::table`/`sheet`/`sheet_fill`/`edit_table`, ADR 0938); sütun genişliği yazı alanıdır, kit payları ekler. Taşınanlar: Kırmızı kot
    önerisi, Kübaj, tip kesit düzenleyicisi. `Form::wide` eklendi.
  - **KCAD şema 166:** üstyapı ve kural `SCHEMA_WITH_ROAD_PAVEMENT` ile yazılır. Yayımlanmış şemaya (162) alan
    eklemek, eski programın örnek projeye “bozuk” demesine yol açtı. Yeni okuyucu daha yeni şemaya “daha yeni bir
    sürümle yazılmış” der. Sonrakiler aynı kuralla: 167 deverin dönme ekseni (Y27), 168 kesit takımının `clip`'i,
    `breaks` yöntemi ve kurp aralığı (Y29, ADR 0933). Yeni bir yol alanı = yeni şema, kapısı `decode.rs`'te.
  - **Kesit hatlarının yeri (Y29):** arazi kırıklarından seyreltilen kesitler eksen arazisini sabit aralıktan iyi
    taşır (0,10 m toleransla 67 kesit en çok 0,044 m; her 5 m 174 kesit 0,078 m). İç kurpta buluşan kollar
    yakından uzağa kırpılır; dairede her çift merkezde buluştuğu için sıra yuvarlamaya bırakılmaz.
  - **Kurpta kübaj (Y30):** ortalama alan kurpta sistematik sapar, sıklaştırma gidermez (R 60 m deneyde −%3,8 her
    aralıkta). Etkin alan A + κQ (Pappus) 10 m'de bile +%0,3. Düzeltme yalnız ortalama alanda, isteğe bağlı.
  - **Örnek proje:** `samples/yol_ornegi.py` Yol komutlarıyla `samples/yol-ornegi.kcad`'i yazar.
  - **KGM bantları (6 Kasım 2026, [ADR 0980](../../docs/adr/0980-road-profile-bands-as-kgm-asks.md)):** `road.profiles.draw` `bands: kgm` ile KGM 2019 şartnamesinin sırasını çizer (Kırmızı Kot, Siyah Kot, Kilometre, Yatay Geometri, Düşey Geometri, Dever); Türk paftasında "A=" sapma açısıdır (grad), klotoid "Kl. A=" yazılır.
  - **PI'lardan ove (6 Kasım 2026, [ADR 0979](../../docs/adr/0979-road-ove-clothoid-on-the-pis.md)):** aks noktasının `ove` bayrağı kurbu sonrakine ove klotoidiyle bağlar, A PI'lardan çözülür (ortadaki aliyman klotoidin başlangıç teğeti); KCAD şema 188; Türkiye'de ove için resmî kural bulunamadı (KGM 2019 yalnız klotoidi şart koşar).
  - **Eğimler oran (6 Kasım 2026, [ADR 0977](../../docs/adr/0977-road-grades-as-ratios.md)):** enine eğim, dever, menfez, platform ve diş kazısı eğimleri kaynakta ve komutlarda orandır (−0,025 = %−2,5, birim `grade`); KCAD şema 187 eski dosyanın yüzdesini 100'e bölerek okur; pencereler yüzde gösterir (`road_dialog::percent_text`/`grade_of`).
  - **Ölçüm:** 19 çekirdek ve 26 komut durumu bağımsız kesirli referanstan; 17091 ortak durum geçer. Ana dalda kalan iki
    Python hatası düzeltildi ya da ayrıldı: propose'un katalog örneği düzeltildi; pafta font ön denetimi bu makinenin
    font ortamından düşer ve bu işle ilgisizdir.
