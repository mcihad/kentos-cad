# ADR 9500: Yalnız Mimari CAD

- **Durum:** kabul edildi (25 Aralık 2026), sahibin kararı. Silme işi `yalniz-mimari` dalında sürüyor.

## Karar

KentOS yalnız Mimari CAD'dir.

**Gidenler:**

- Harita, CBS ve Yol modülleri ile modül ayrımı.
- Bulut, web portalı, sunucu, mobil ve e-imza.
- Ayrı başlatıcı program.
- İfade motoru, stil motoru, SVG düzenleyicisi, etiket motoru, analiz ve işlem araçları.
- `plan/` klasörü ve bu kısımların ADR'leri.

**Kalanlar:**

- Mimari ve CAD çekirdeği: çizim, katman, çizgi tipi, tarama, blok, ölçü, yazı, pafta, 3B, IFC ve denetim.
- Python ve eklenti sistemi.
- `.kcad`, DXF, DWG, PDF ve NCZ.

**Formül:** dinamik bloğun formülü, antet alanı ve eklenti panelinin koşulu ifade motorunu kullanıyordu. Onun yerini
küçük `kentos-formula` crate'i alır (`crates/shared/formula`).

**Hedef:** DWG ve DXF dosyasını açmak ve aynı biçimde kaydetmek. Bugün ne kadarının yapıldığı
[dosya biçimleri](dosya-bicimleri.md) kararındadır; bu hedef tamamlanmış sayılmaz.

## Sonuçlar

- Eski `.kcad` dosyaları ve eklenti manifestleri okunmaya devam eder; giden kısımların alanları bu yüzden sözleşmede
  kalır.
- Eski dosyada bir nesnenin etiketini yazan yazı (`labelOf` ile `labelScale`) çizilmeye devam eder. Nesnesi silinince
  silinir; nesnesi ya da kendisi değişince bağı kopar ve olduğu yerde kalır. Noktanın adı (`labelScale`'siz bağ, ADR
  9314) noktasını izlemeyi sürdürür. `cad.entities.create` yalnız noktanın adını bağlar.
- ADR'ler alan başına tek karar dosyasında birleşti. Eski numaraların yeri [dizindedir](README.md).
- Silinen metinler git geçmişindedir.
