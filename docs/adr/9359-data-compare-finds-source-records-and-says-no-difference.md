# ADR 9359: Veri karşılaştır kaynak kaydını bulur, eski ve yeni değeri yan yana gösterir, farksızlığı söyler

- **Durum:** kabul edildi (2026-11-30). Kaynak: CBS kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`,
  G30-03 P2, G30-04 P3).
- **İlgili:** [ADR 0179](0179-data-compare.md) (Veri karşılaştır), [ADR 9353](9353-analysis-tools-read-data-layer-rows.md)
  (veri katmanlarının satırları), [ADR 9341](9341-info-card-actions-last-expression-and-data-labels.md) (Bilgi kartının
  Tabloda aç'ı), [ADR 9102](9102-data-table.md) §5 (veri katmanında seçili satırlar).

## Bağlam

- **G30-03:** iki GeoPackage nokta katmanı konumla karşılaştırılınca sayılar ve alan adları doğruydu; ama satıra
  tıklamak “seçilenin çizimde yeri yok” diyordu. Veri katmanının satırları karşılaştırmada çizimin geçici kopyasından
  okunuyor, kopyanın nesne kimliği ile yakınlaştırılmak isteniyordu. Harita ve Öznitelikler kayda gitmiyordu; eski ve
  yeni değerin ayrıntısı yoktu. Konumla eşlemede Anahtar sütunu boştu, uzun katman yolu iki satıra bölünüp kesiliyordu.
- **G30-04:** fark yokken Farkları çizime yaz etkin kalıyor, basınca yalnız durum çubuğunda söylüyordu; Yalnız farklar
  açıkken liste bomboştu. Karşılaştırılmadı, karşılaştırılamadı ve fark yok ayırt edilmiyordu.

## Araştırma

- **QGIS, değişiklik algılama (Detect dataset changes):** eşleşen, eklenen, silinen ve değişen kayıtları ayrı çıktılar
  olarak verir; özniteliklerin karşılaştırılması isteğe bağlıdır ve kayıt kaynağın kimliğiyle bulunur
  ([Vector general › Detect dataset changes](https://docs.qgis.org/latest/en/docs/user_manual/processing_algs/qgis/vectorgeneral.html#detect-dataset-changes)).
- **KentOS kararı:** karşılaştırma satırı, iki tarafın kaynak kaydını (veri katmanı ve satır anahtarı) taşır; satırın
  eylemi kaydın kendisine gider: haritada çerçeveler, katmanın tablosunda seçer. Ayrıntı alanları adıyla, eski ve yeni
  değeri yan yana verir. Boş liste nedenini söyler; yapılacak işi olmayan eylem kapalıdır ve nedeni yazar.

## Karar

### 1. Kaynak kaydı (G30-03)

- **Sonuç:** her tarafın nesneleri için kaynak kaydı (`(katman, anahtar)`) saklanır. Açık çizimde kopyanın
  `SourceCopy::rows`'undan, dosyadan ya da başka sekmeden okunan çizimde `other_of`'un okuduğu satırlardan gelir;
  çizimin nesnesinin kaydı yoktur.
- **Satıra basmak:** satır seçilir (listede vurgulanır) ve kaydı gösterilir:
  - veri katmanının satırı katmanın tablosunda seçilir (harita onu dış çizgisiyle gösterir, Öznitelikler değerlerini
    okur), görünüm kaydın çevresine çerçevelenir (en az 20 m; geometrisi değişmese de bulunur); durum çubuğu
    ““bakim” katmanının 2 numaralı kaydı haritada ve tabloda seçildi.” der;
  - çizimin nesnesi seçilir ve ona yakınlaşılır (önceki gibi);
  - başka çizimdeki silinen kayıt yalnız çerçevelenir, seçilemeyeceği söylenir.
- **Ayrıntı:** listenin altında seçili satırın kartı: durum, Eski ve Yeni (katmanın bütün yolu ve kayıt), konum farkı;
  her alanın satırı “Alan · Eski · Yeni” (takma adı varsa “Takma ad (alan)”), değişen alanlar uyarı renginde
  (`M1 → Mahalle A`). Düğmeler Haritada göster ve Tabloda aç (tablo seçili satırları gösterir).
- **Anahtar sütunu:** anahtar alanla eşlemede alanın değeri; konumla eşlemede kayıtlar (“kayıt 2”, farklıysa “2 → 3”).
- **Kesilen hücre:** tek satır, sığmazsa “…”; yol ve alan listesi hücrelerinin ipucu bütün metindir. Bütün yol
  ayrıntıda da yazar. Yol sütunları genişledi (160).

### 2. Fark yok (G30-04)

- **Farkları çizime yaz:** yazılacak fark (eklenen, silinen, değişen) yoksa kapalıdır; altında “Farkları çizime yaz
  kapalı: yazılacak fark yok.” yazar. İzin (trace) yolu da basmaz.
- **Listenin yerinde:**
  - karşılaştırılmadı: “Henüz karşılaştırılmadı: Eski ve Yeni veriyi seçip Karşılaştır'a basın.”;
  - karşılaştırılamadı: “Karşılaştırılamadı: <neden>” (kaynak okunamadı, aynı katman, koordinat sistemi…);
  - nesne yok: “Karşılaştırılacak nesne yok: …”;
  - fark yok: “Fark bulunmadı · 6 kayıt aynı.” ve **Tüm kayıtları göster** (Yalnız farklar'ı kapatır).

### 3. Modüller

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Kaynak kaydını bulma, ayrıntı, boş durumlar | yok: Veri karşılaştır Mimari'de yoktur | var: Veri karşılaştır Harita'da da vardır; veri katmanı yoksa çizim nesneleriyle aynı yol | var: aynı | var |

### 4. Kanallar

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | yok (değişmedi) | Veri karşılaştır bir penceredir; çekirdeğin karşılaştırması (`kentos_geometry_core::ops::compare`) ortaktır, çizime yazma pencerenin `cad.entities.create` adımıdır. Bu karar yalnız pencerenin gösterimini değiştirir. |
| Eklenti | yok | Aynı gerekçe. |

## Doğrulama

- `data_compare::tests::a_changed_row_finds_its_record_and_shows_old_and_new_values`: iki GeoPackage kopyası, birinde
  B02'nin mahallesi değişti; “1 değişen, 5 aynı”; satır iki tarafın kayıtlarını taşır, Anahtar “kayıt 2”; ayrıntıda
  `mahalle` M1 → Mahalle A, değişmeyen `kod` B02; basınca yeni katmanın tablosunda seçili, görünüm çerçevelendi;
  Tabloda aç tabloyu seçililere getirir.
- `no_difference_turns_the_write_off_and_says_so_in_the_list`: karşılaştırılmadı ve karşılaştırılamadı sözleri; fark
  yokken yazma kapalı (izin yolu dahil), “Fark bulunmadı · 6 kayıt aynı.”, Tüm kayıtları göster listeyi doldurur.
- Resimler `screens_9359` (`.run/gui-evidence/kullanim-9359/`).

## Açık

- Gerçek pencerede fare ve klavyeyle denenmedi; resimler ekransız çizimdir.
- Sütunlar sürüklenerek genişletilemez (tablo sütunu yeniden boyutlandırma bu pencerede bağlı değil).
