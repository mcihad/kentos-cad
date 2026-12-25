# Belge işlemi fixture'ları (`kentos.document-ops` v1)

TODOS.md `DOM-02`, [ADR 0020](../../docs/adr/cekirdek-belge.md). Belgenin (`kentos_domain::Document`) ekleme, değiştirme, silme, işlem, kayıt noktası, grup, geri alma, kirli bayrağı, sürüm ve katman davranışını adım adım anlatır. Başvuru web'dir: dosyalar web'in bugünkü davranışını yazar.

Koşan: `crates/native/domain/tests/all/fixtures.rs` (`cargo test -p kentos-domain`).

## Dosya

```json
{
  "format": "kentos.document-ops",
  "version": 1,
  "title": "…",
  "note": "…",
  "setup": { "format": "kentos.document", "version": 1, "…": "DocumentSnapshotV1" },
  "scenarios": [{ "name": "…", "note": "…", "setup": { }, "steps": [ ] }]
}
```

- `setup` bir `.kcad` v1 çizimidir (`DocumentSnapshotV1`). Her senaryo onu uygulamanın çizim açtığı yoldan açar: `DocumentSnapshotV1::from_json` + `Document::from_snapshot`. Senaryo kendi `setup`'ını verebilir.
- Açılan belge temizdir, geçmişi boştur. Yeni nesne dosyadaki en büyük kimliğin ardından numaralanır.
- `note` alanları yalnız okuyana yöneliktir.

## Adım

Her adımda `op` ve işleme göre alanlar bulunur. Bütün adımlarda şu alanlar da olabilir:

- `expect`: adımdan sonraki durum (aşağıda);
- `returns`: işlemin döndürdüğü değer;
- `catch`: adım bu iletiyle hata vermeli (bir `transact`'ın `throw`'u ya da belgenin reddettiği düzenleme, `removeLayer`, `addLayer`, `addBlock`, `updateBlock`, `removeBlock`). Hata orada yakalanır, sonra `expect` denetlenir;
- `note`.

| `op` | Alanlar | Masaüstü (`kentos_domain::Document`) | Döndürdüğü |
|---|---|---|---|
| `check` | | | |
| `add` | `entity`: kimliksiz nesne | `add` | yeni kimlik |
| `addMany` | `entities`, `label`? | `add_many` | kimlik listesi |
| `update` | `id`, `patch` | `update` (yamalı tam nesne) | |
| `updateMany` | `patches`: `{id, …yama}` listesi, `label`? | `update_many` | uygulanan yama sayısı |
| `remove` | `ids` | `remove` | |
| `transact` | `label`, `steps`, `throw`? | `transact` | |
| `beginGroup` | `label` | `begin_group` | |
| `endGroup`, `cancelGroup` | | `end_group`, `cancel_group` | |
| `endGroupAgain` | | yok: tutamaç bitince tükenir, adım atlanır | |
| `undo`, `redo` | | `undo`, `redo` | adımın adı ya da `null` |
| `captureRevision` | `as`: ad | `revision` | |
| `markSaved` | `revision`: saklanan ad | `mark_saved` | |
| `markUnsaved` | | `mark_unsaved` | |
| `captureUid` | `id`, `as`: ad | `uid` | |
| `repeat` | `times`, `steps` | | |
| `setVisible` | `id`, `visible` | `set_layer_visible` | |
| `toggleVisible` | `id` | `toggle_layer_visible` | |
| `toggleLocked` | `id` | `toggle_layer_locked` | |
| `isolate` | `id` | `isolate_layer` | |
| `showAll` | | `show_all_layers` | |
| `setExpanded` | `id`, `expanded` | `set_layer_expanded` | |
| `setActive` | `id` | `set_active_layer` | |
| `rename` | `id`, `name` | `rename_layer` | |
| `setLayerStyle` | `id`, `patch`, `label`? | `set_layer_style` (yamalı tam stil) | |
| `addLayer` | `layer`: `{ id, name, type?, visible?, locked?, style? }`, `parent`: kimlik ya da `null`, `activate?` | `add_layer` (`NewLayer`, `activate`; verilmeyen stil alanı varsayılandır; reddi `Refusal`) | yeni düğümün kimliği |
| `removeLayer` | `id` | `remove_layer` | silinen nesne sayısı |
| `uniqueLayerName` | `base` | `LayerTree::unique_name` | ad |
| `setName` | `name` | `set_name` | |
| `setSettings` | `patch`: ayar alanları | `set_settings` (yamalı tam ayarlar) | |
| `addBlock` | `block`: blok tanımı (`BlockDefinition`, ADR 0144) | `add_block` (reddi `Refusal`) | `null` |
| `updateBlock` | `block`: aynı kimlikli tanımın yeni hâli | `update_block` | değişti mi |
| `removeBlock` | `id`: tanımın kimliği | `remove_block` | silindi mi |
| `blockRemovalRefused` | `id` | `block_removal_refused` | ret iletisi ya da `null` |

- **Yama** sığdır: yamanın her alanı nesnenin (ya da stilin) aynı adlı alanının yerine geçer; `null` alanı siler. Nesnenin kimliği yamayla değişmez. Masaüstü tam nesne alır: koşucu yamayı JSON üstünde nesneye uygular ve sonucu verir.
- **`transact`:** `steps` işlemin gövdesidir, içinde başka `transact` olabilir. `throw` verilmişse gövde adımlarından sonra bu iletiyle hata verir. Yakalanmayan hata dıştaki işleme geçer, en dışta senaryoyu düşürür.
- **Grup:** `endGroup` ve `cancelGroup` en son açılan grubu kapatır. Açık grubun içinde açılan grup dıştakine katılır; onun kapanışı bir şey yapmaz.

## Beklenti (`expect`)

Yalnız yazılan alanlar denetlenir.

| Alan | Anlamı |
|---|---|
| `ids` | nesnelerin kimlikleri, belge sırasıyla (çizim sırası, dosyanın yazdığı sıra) |
| `count` | nesne sayısı |
| `entities` | `{ "kimlik": nesne }`: nesnenin tamamı, alan alan eşit (sayılar sayı olarak) |
| `byLayer` | `{ "katman": [kimlik…] }`: katmanın nesneleri, belge sırasıyla |
| `canUndo`, `canRedo`, `dirty` | doğru/yanlış |
| `revision` | `"same"`: adımdan önceki sürümle aynı; `"changed"`: farklı |
| `layers` | `{ "katman": { visible, locked, expanded, name, style, isVisible, isLocked } }`. İlk beşi düğümün kendi değeridir; `isVisible` ve `isLocked` üst grupları da hesaba katan yanıttır |
| `activeLayer` | etkin katmanın kimliği |
| `tree` | `{ "grup": [kimlik…] }`: grubun düğümleri sırasıyla; `""` ağacın en üstü |
| `name` | çizimin adı |
| `settings` | `{ "alan": değer }`: proje ayarlarının yazılan alanları |
| `uids` | `{ "kimlik": ad }`: nesnenin kalıcı kimliği `captureUid`'in bu adla sakladığıdır; `"new"`: saklananların hiçbiri değildir |
| `blocks` | blok tanımlarının adları, sırasıyla |
| `blockFields` | `{ "blok kimliği": { name, base, description, entities, attributes } }`: tanımın adı, taban noktası, açıklaması (`null`: yok), nesne ve öznitelik tanımı sayısı |

**Kalıcı kimlik neden yalnız karşılaştırılır?** Yeni nesnenin kimliği rastgeledir (UUIDv7), açılan v1 dosyasınınki dosyanın içeriğinden türetilir (UUIDv5, ADR 0014). Fixture elle yazıldığından değeri yazamaz; kimlik aynı senaryoda alınan kimliklerle karşılaştırılır. `entities` karşılaştırmasına kalıcı kimlik girmez.

**Sürüm neden yalnız karşılaştırılır?** Sürüm bir sayaçtır. Sözleşmesi şudur: yazılan içerik değişince değişir, ve `markSaved(r)` belgeyi yalnız `r` hâlâ güncel sürümse temizler. Artış miktarı sözleşme değildir. Kayıt kuralı `captureRevision` → değişiklik → `markSaved` adımlarıyla denetlenir.

## Kurallar

- Beklenen değerler kuraldan elle yazılır. Programın çıktısından kopyalanmaz. Değiştirmek incelenmiş bir davranış değişikliğidir (CLAUDE.md §23.4).
- Yazılı bir kararla çelişen davranış fixture'a konmaz; ADR 0020'de bildirilir, belge karara uyar ve kendi testinde (`crates/native/domain/tests/document.rs`) sınanır. Örnek: başarısız işlemdeki katman stili değişikliği web'de belgeyi kirletir (ADR 0003'e aykırı).
- Katman eklemede senaryolar kimliği verir. Kimliksiz katman `layer-N` alır; ağaç başına sayılır, bu yüzden değeri fixture'a girmez. Var olan bir kimlik verilirse masaüstü yeni bir `layer-N` verir; web ikinci bir düğüm kurar (hiçbir çağıran bunu yapmaz), bu durum fixture'a konmaz.
- Kapsam dışında: dışarıdan gelen değişiklik (`applyExternal`, `forgetHistoryOf`), `load`, açılıştan sonra `replaceWith`, stil kitaplığı değişikliği ve belge olayları (`changed`, `attrs`, `touched`). Bir v1 dosyasından türetilen kimliklerin değerleri burada değil, `fixtures/document/v1/identity`'dedir (bağımsız Python referansı, ADR 0014).
