# ADR 9360: Hizmet alanının çıktısı tek seçim: Yaklaşık alan, Ulaşılan yollar ya da İkisi

- **Durum:** kabul edildi (2026-11-30). Kaynak: CBS kullanım incelemesi, 30 Kasım 2026 (`gis-eksik-30-11-2026.md`,
  G30-05 P3).
- **İlgili:** [ADR 9355](9355-network-results-units-table-follows-active-service-area-settings.md) (T35: ayar panelinde
  aralıklar, kenar payı ve çıktılar), [ADR 9333](9333-service-area-reach-and-buffer-side.md).

## Bağlam

Çıktılar iki anahtardı (Yaklaşık alan, Ulaşılan yollar) ve son açık olan kapatılamıyordu. Varsayılan Yaklaşık alan
açıkken önce onu kapatmak reddediliyor, gerekçe durum çubuğunda kesiliyordu; kullanıcı öbürünü açınca iki çıktı
birden kalıyordu. Yalnız yol çıktısı ancak doğru sırayla iki işlemle seçilebiliyordu. Yalnız yolda etkisiz Kenar payı
görünmeye devam ediyordu.

## Araştırma

- **QGIS, Service area (from point):** çıktı türü tek bir seçimdir; çizgiler ya da yalnız sınır noktaları istenir
  (“Include upper/lower bound points” ayrı bir seçenek)
  ([Network analysis](https://docs.qgis.org/latest/en/docs/user_manual/processing_algs/qgis/networkanalysis.html#service-area-from-point)).
- **KentOS kararı:** birbirini dışlayan durumlar anahtar çiftiyle değil tek seçimle verilir; geçersiz durum (hiç çıktı)
  seçilemez, böylece ret ve sıra bağımlılığı kalkar.

## Karar

- **Ayar paneli:** “Çıktı” seçimi: Yaklaşık alan, Ulaşılan yollar, İkisi (`serviceOutputs`: `areas`, `lines`,
  `both`). Eski iki anahtar (`serviceAreas`, `serviceLines`) kalktı. Altındaki not “Yazılacaklar” adını aldı.
- **Komut satırı:** “Çıktı (Ç): alan / yollar / alan ve yollar”; her basış sıradakine geçer (alan → yollar → ikisi).
  Varsayılandan yalnız yollara tek basış.
- **Kenar payı:** alanı yolların çevresi olarak çizer; yalnız yollar seçiliyken panelde ve komut satırında
  sunulmaz.
- **Bellek ve yeniden aç:** bellek yine iki bayraktır; hiç çıktısı olmayan eski kayıt Yaklaşık alan olarak açılır.

| İş | Mimari | Harita | Yol | CBS |
|---|---|---|---|---|
| Çıktı seçimi | yok: ağ çözümlemesi yalnız CBS'dedir | yok: aynı (`network.serviceAreas` CBS'nin) | yok: aynı | var |

| Kanal | Var mı | Gerekçe |
|---|---|---|
| Python, MCP, yapay zekâ ajanı | var (değişmedi) | İşlem aracının girdisi `lines`/`areas` aynıdır; bu karar aracın panel ve satır sözünü değiştirir. |
| Eklenti | yok | Araç oturumu eklentiye kapalıdır. |

## Doğrulama

- `networks::units_tests::the_pane_writes_the_breaks_the_margin_and_which_outputs_are_made`: Çıktı tek adımda
  Ulaşılan yollar; not ve satır aynı seçimi söyler; Kenar payı ne satırda ne panelde; İkisi'nde geri gelir; çalıştırma
  yalnız 3 yol parçası yazar.
- `service_area_tests`, `analysis_history_tests`: satır ve panel sırası, yeniden açılınca İkisi.
- Resim: `.run/gui-evidence/kullanim-9360/01-yalniz-yollar-*.png`.
