# Eklenti Vitrini

KentOS eklenti sisteminin yaşayan örneği: küçük bir `.kek` paketi ve onunla çalışan yapay bir vaziyet planı. Eklenti
sistemine eklenen her yetenek buraya da eklenir; gösterimler bununla yapılır (docs/adr/8057). Depodaki sınamalar paketi
olduğu gibi okur.

| Dosya | Ne |
|---|---|
| `eklenti/` | Paketin kaynağı (`tr.ornek.vitrin`): manifest, Python işlevleri, paneller, denetim örnekleri, kilit, ikonlar |
| `vitrin_cizim.py` → `vitrin.dwg` | Örnek çizim: dört parsel (biri yay kenarlı) ve beş yapı; yapay veri |
| `ornek-noktalar.csv` | CSV'den nokta ekle'nin dört noktası |
| `hazirla.sh` | Paketi bir katalog klasörüne koyar ve kataloğun dizinini yazar |

## Ne gösterir

| Durum | Katkı | Nasıl denenir |
|---|---|---|
| Katalogdan kurma, yetenek onayı | manifest, `requestedCapabilities` | Eklentiler › Bulunabilir › Gözden geçir ve kur |
| Eklentinin kendi Python ortamı | `pyproject.toml`, `uv.lock` | Eklentiler › Python ortamı › Ortamı hazırla: önce paketler gösterilir |
| Çizimde şekil isteyen araç | `drawingTools` (yönlü dikdörtgen, 10 × 12 m) | Vitrin › Yapı yerleştir: ortası, sonra uzun kenarın yönü; Esc'e kadar sürer |
| Çizimi okuyan komut, rapor | Katman özeti | Vitrin › Katman özeti; katmanın sağ tık menüsünde de |
| Çizime yazan komut, ilerleme, soru | Yapıları numarala (`ctx.progress`, `ctx.dialog`, `calculate`, `row`, `required`, `ctx.open_panel`) | Öneki ve ilk numarayı sorar; Durdur yazdıklarını geri alır; bitince tek geri alma adımı ve Yapı ara paneli |
| Hata veren komut | Hata örneği | Bildirim, Ayrıntı (Python iz kaydı) ve eklentinin günlüğü; çizim değişmez |
| Katman menüsünden komut | `contextMenus` › Değerlerini say (`ctx.params["layer"]`) | Bir katmanın sağ tık menüsü: Değer say o katman seçili açılır |
| Dosya seçici, panel içi sekme | CSV'den nokta ekle (`filePicker`, `tab`; `files.userSelected`) | Katmanın sağ tık menüsü: `ornek-noktalar.csv`'nin noktaları öznitelikleriyle eklenir |
| Kaydetme yeri, sihirbaz | Katmanı CSV'ye yaz (`filePicker` `save`, `steps=True`; `files.userSelectedWrite`) | Katmanın sağ tık menüsü: iki adım, sütunlar ve dosya |
| Katman şeması | `schema.json` | Vitrin › Katmanları kur: Vitrin grubu ve Örnek ağaç katmanı; ikinci basış bir şey değiştirmez |
| Denetim kuralı ve düzeltme | Yapı numarası (`@ext.audit`) | Numarasız yapılar alt panelde; Göster nesneye götürür, Düzelt sıradaki numarayı yazar |
| Ölçülmüş olgularla denetim | Parsel çakışması (`facts.project`) | Çakışmayı ve boşluğu KentOS ölçer, kural parselin adıyla söyler |
| Panel | `ui/yapi-ara.panel.json`: arama, katman seçici, tablo, gösterge kartları (`stats`), grafik (`image`), katlanır bölüm (`section`) | Vitrin › Yapı ara |
| Panel seçicileri ve oturumu | `ui/deger-say.panel.json`: `fieldPicker`, `featurePicker`, `tree`, `chart`, `onChange`; `ctx.panel` | Vitrin › Değer say: Katman › parsel, Alan › ada |
| Kart | `ui/parsel-karti.panel.json`: `card`, `dateField`, `timeField`, `dateTimeField`, `multiSelect`, `visibleWhen`, `defaultExpr` | Vitrin › Parsel kartı: parselin alanı, yapıları ve TAKS'ı |
| Panelden nokta seçimi | `ui/yakin-yapilar.panel.json`: `pointPicker`, `numberField` (`step`, `units`), `divider` | Vitrin › Yakın yapılar |
| Panelden alan çizimi | `ui/alandaki-yapilar.panel.json`: `shapePicker` | Vitrin › Alandaki yapılar |

## Hazırlama

```bash
samples/eklenti-vitrini/hazirla.sh /tmp/vitrin       # paket ve katalog
.run/py/bin/python samples/eklenti-vitrini/vitrin_cizim.py   # örnek çizimi yeniden yazmak gerekirse
```

`hazirla.sh` KentOS Mimari'yi bu kataloğu ve ayrı bir eklenti klasörünü görecek biçimde açan komutu da yazar. Paket
değişince sürümü (`manifest.json`) ve `CHANGELOG.md`'yi yükseltin; bağımlılık değişince `eklenti/` içinde `uv lock`
çalıştırın. Python kitaplığı değiştiyse önce `python3 scripts/desktop/bundle_sdk.py target/debug --debug`: eklentinin
ortamı bir sonraki çalıştırmada onu alır.

## Yapay zekâ ve otomasyon için

- `kentos kek verify samples/eklenti-vitrini/eklenti` (ajanlarda `extension.verify`): paketi, Python işlevlerinin `@ext`
  işaretlerini ve tehlikeli çağrıları denetler; her bulgu dosyası, satırı ve ne yazılacağıyla.
- `kentos kek test samples/eklenti-vitrini/eklenti`: paketi geçici bir kayıt defterine kurar, Python ortamını kilidinden
  hazırlar, iki kuralın örneklerini ve `eklenti/tests/`'i çalıştırır.
- Yeni bir eklentiye Vitrin'i kopyalayarak değil iskeletle başlayın: `kentos kek new KLASÖR --id … --name … --with
  command,audit,drawingTool` (ajanlarda `extension.blueprint`).
- SDK'nın rehberi ve `kentos.ext` imzaları: `kentos kek sdk` (ajanlarda `extension.sdk`, MCP'de
  `kentos://sdk/ai-kek-pack`). Yerleşik ikonların adları: `kentos kek sdk --part icons`.
- Bir eklentinin hatası eklentinin günlüğüne (`<eklenti klasörü>/logs/tr.ornek.vitrin.jsonl`) iz kaydıyla yazılır.
