# ADR 9404: `.kcad` belge şeması 257'de donar; yeni alan adlı zorunlu uzantıyla, modül verisi modül sürümüyle gelir

- **Durum:** kabul (2026-11-29). [plan/bakim.md](../../plan/bakim.md) BK-60; sahibin onayladığı bakım planının kararı
  (“`.kcad`: şema zinciri dondurulur; yeni alanlar modül sürümüne ya da adlı zorunlu uzantıya yazılır”, 28 Kasım 2026).
- **Kural:** CLAUDE.md §13 (depolama sınırı), §23 (veri doğruluğu); [docs/specs/kcad-v2.md](../specs/kcad-v2.md) §3.6,
  §6.1, §11.
- **İlgili:** [ADR 0025](0025-kcad-v2-encoding.md) (zorunlu uzantılar), [ADR 8054](8054-phase-1-memory-and-build-bottlenecks.md)
  §10 (modül sürümleri, şema 254), [ADR 9400](9400-maintenance-plan.md) (bulgu B6).
- **Ürün:** değişmez. **`.kcad`:** bayt düzeni değişmez; eski dosyalar aynen okunur. **Sözleşme:** değişmez.

## Bağlam

Belge şeması 28 Eylül'de 3, 28 Kasım'da 257'ydi. Her yeni alan yeni bir şema numarası aldı ve her numara aynı yerleri
elle değiştirdi:

- `kcad/src/schemas.rs`'te bir sabit (254 sabit) ve `SCHEMAS` listesi;
- `encode/schema.rs`'te `schema_of`'a bir koşul (BK-40'tan önce 1 836 satırlık tek işlev);
- `decode/objects/features.rs`'te bir `bool` (254 alan);
- belirtim, iki Python karşılığı (`tools/kcad/kcad.py` 14 314 satır, `scripts/fixtures/kcad_v2_reference.py` 8 352
  satır) ve ~21 sınama dosyasında birer satır (örnek commit `ba4570c88`: 22 dosya).

Numara birleşme sırasıyla verildiği için iki dal aynı numarayı alınca biri yeniden numaralanıyordu (MADDE-TARIFI
“Numaralar”). Çözüm biçimde zaten vardı ve kullanılmıyordu: adlı zorunlu uzantılar (§3.6, ADR 0025) ve şema 254'ten
beri modül sürümleri (§6.1).

## Araştırma

- **PNG** (W3C, [PNG yapısı](https://www.w3.org/TR/PNG-Structure.html), [RFC 2083](https://www.rfc-editor.org/rfc/rfc2083)):
  her parça dört harfli bir addır ve adın harf büyüklüğü anlam taşır: ilk harf büyükse parça zorunludur (critical).
  Zorunlu bir parçayı tanımayan çözücü görüntüyü güvenle yorumlayamayacağını söyler; düzenleyici dosyayı hiç işlemez.
  İsteğe bağlı (ancillary) parça atlanabilir. KCAD'in imzası ve §3.6'nın zorunlu uzantısı bu düzendir.
- **GeoPackage** ([OGC GeoPackage](https://www.geopackage.org/guidance/extensions/schema.html),
  [OGC e-learning: uzantılar](https://opengeospatial.github.io/e-learning/geopackage/text/attributes_extensions.html)):
  kullanılan her uzantı `gpkg_extensions` tablosunda adıyla listelenir (`scope`: `read-write` ya da `write-only`).
  Okuyucu bütün tabloları gezmeden yalnız bu tabloya bakıp yetenekleri yetiyor mu baştan bilir.
- **Protocol Buffers** ([proto3 dil rehberi](https://protobuf.dev/programming-guides/proto3/),
  [en iyi uygulamalar](https://protobuf.dev/best-practices/dos-donts/)): bir alan numarası hiçbir zaman yeniden
  kullanılmaz; kaldırılan alanın numarası ve adı `reserved` ile kapatılır, derleyici onları kullanana hata verir.

## Karar

1. **Belge şeması 257'de donar.** Şema 2–257'nin kuralları ve örnek dosyaları olduğu gibi kalır; okuyucular onları
   okumayı sürdürür. 257'den yeni bir şema sabiti yazılmaz: `scripts/dev/kcad_frozen.py` (`make guard`) Rust
   kodlayıcısında ve bağımsız okuyucuda böyle bir sabiti reddeder.
2. **Bir modülün ya da eklentinin yeni verisi** kendi modül sürümünü yükseltir (§6.1, `modules`): öbür modüllerin
   okuyucusu ona takılmaz.
3. **Paylaşılan belgenin yeni alanı ya da yeni nesne türü** adlı bir zorunlu uzantıyla gelir (§3.6.1). Uzantının
   tanımı dört şeydir:
   - **Ad:** `kentos.<konu>`. Verilen ad başka anlama verilmez, kaldırılan uzantının adı da yeniden kullanılmaz
     (Protobuf'un `reserved` kuralı).
   - **Koşul:** yazıcı adı yalnız belge o içeriği gerçekten taşıdığında yazar; başka her çizim bayt bayt eskisi gibi
     kalır (`minReaderMinor` ve şema sürümü için süregelen kural).
   - **Okuyucu denetimi:** ad listede değilken uzantının alanları bilinmeyen alandır (`unknown_field`).
   - **Örnekler:** geçerli bir dosya ve adı olmadan alanını taşıyan bozuk bir dosya.
4. **İki okuyucu tanınan adları listeler:** Rust `kentos_kcad::header::EXTENSIONS`, bağımsız Python okuyucu
   `KNOWN_EXTENSIONS`. Bugün ikisi de boştur. Ret ileti yalnız tanınmayan adları söyler; davranış 2.0 okuyucusunun
   davranışıdır (tanınmayan zorunlu uzantıyla dosya açılmaz, salt okunur açılış yok; ADR 0025).

## Sonuçlar

- Yeni bir alanın maliyeti bir adla sınırlanır: `schema_of`'a koşul, `Features`'a `bool` ve ~21 sınamada satır yok.
  Birleşme sırasıyla numara verme ve yeniden numaralama kalkar; ad çakışması ADR'deki ad listesinden görünür.
- İlk uzantı gelince yazıcının uzantı listesini belgeden kurması, okuyucunun alanları adla açması ve iki örnek dosya
  o uzantının işiyle yapılır; bu ADR mekanizmayı ve kuralı koyar, boş listeyle.
- Belirtimin §3.6.1'i, §4'ün 12. adımı ve §11'i, madde tarifinin dosya biçimi bölümü bu kararla yazıldı.

## Sınama

- `make guard`: `kcad_frozen.py` 257'de şema yok der; bir sabiti 258'e çevirince düşer (elle denendi).
- `kentos-kcad`'ın sınamaları ve bağımsız okuyucunun `--check`'i değişmeden geçer: bilinmeyen uzantılı örnek dosya
  (`broken/`) yine `unknown_extension` ile reddedilir.

## Modül ve kanal tablosu

| İş | Mimari | Harita | Yol | CBS | MCP | Python | Eklenti | Yapay zekâ ajanı |
|---|---|---|---|---|---|---|---|---|
| Şemanın donması | var: dosya biçimi ortaktır | var | var | var | var: aynı okuyucu | var: aynı okuyucu | var: modül sürümü (`ext`) | var: aynı okuyucu |
