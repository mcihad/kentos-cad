# ADR 9500: Yalnız Mimari CAD

- **Durum:** kabul edildi (25 Aralık 2026; kapsamı 26 Aralık 2026'da kesinleşti), sahibin kararı.

## Karar

KentOS yalnız Mimari CAD'dir: mimarlık için DWG ve DXF üstünde çalışan masaüstü programı.

**Ürünün kapsamı:**

- Mimari ve CAD çekirdeği: çizim, katman, çizgi tipi, tarama, blok, ölçü, yazı, pafta, 3B, IFC ve denetim.
- Dijital Proje Yönetmeliği ile yapı mevzuatının kuralları.
- Mimarinin vaziyet işi: parsel ve çekme mesafeleri, doğal ve tesviye zemini, ±0,00, kuzey oku, güneş gölgesi, emsal ve
  alan tablosu, arsa payı.
- Projenin koordinat sistemi bir addır (SRID ya da tanım); yönetmelik ve IFC'nin yerleşimi onu ister.
- Python, eklenti sistemi, MCP ve yapay zekâ ajanı.
- DWG, DXF, PDF ve NCZ okuma.

**Kapsam dışı:** harita, coğrafi bilgi sistemi, yol, kadastro ve ölçmecilik işleri; web, bulut ve mobil; veri tablosu,
form, tematik stil ve etiket motoru. Bunlar sahibin yeni bir kararı olmadan eklenmez.

**Formül:** dinamik bloğun formülü, antet alanı ve eklenti panelinin koşulu küçük `kentos-formula` crate'indedir
(`crates/shared/formula`).

**Hedef:** DWG ve DXF dosyasını açmak ve aynı biçimde kaydetmek. Bugün ne kadarının yapıldığı
[dosya biçimleri](dosya-bicimleri.md) kararındadır; bu hedef tamamlanmış sayılmaz.

## Sonuçlar

- Program hiç dağıtılmadı: eski dosya, eski ad ve uyum katmanı tutulmaz.
- Noktanın adı noktasına bağlı yazıdır ve onu izler (ADR 9314).
- ADR'ler alan başına tek karar dosyasındadır; numaraların yeri [dizindedir](README.md).
