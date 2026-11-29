---
name: yeni-komut
description: KentOS'ta çizimi ya da projeyi değiştiren yeni bir ürün komutu ya da araç eklerken atlanmaması gerekenlerin sırası — komut tablosu, katalog, ortak durumlar, modüller, Python, MCP ve ajan, eklenti, manifest, karar tablosu. Yeni komut, yeni araç ya da var olan bir aracın komuta getirilmesi işlerinde kullanın.
---

# Yeni komut (araç = komut)

Ayrıntı ve gerekçe kılavuz §9.2'dedir ([docs/kilavuz/09-yeni-is-tarifleri.md](../../../docs/kilavuz/09-yeni-is-tarifleri.md)).
Bu liste sıradır; bir satırı eksik komut bitmiş sayılmaz.

1. **Komut:** anlamsal girdi (kullanıcının verdiği: kimlikler, noktalar, sayılar, seçenekler), `validate`, `plan`,
   `execute`, `CommandResult`. Hesap ortak Rust'tadır; araç önizlemeyi komutun planından alır, ikinci kez hesaplamaz.
2. **Tablo ve dağıtım:** `commands/src/command_table.rs`'e satır (`KİMLİK(sürüm) desktop: Girdi => Çıktı, Plan;`),
   disiplinin `dispatch.rs`'ine satır. Başka yerde içe aktarma yazılmaz.
3. **Katalog:** konusunun dosyasında komutun adını taşıyan tanım işlevi (`commands/src/catalog/…`), `descriptors`
   listesi, örnekler, `capabilities` (hedef türler, ret ve uyarı kodları). Yeni hata kodu `contracts/src/core/codes/`'un
   konusuna, anlamıyla. Sonra `KENTOS_WRITE_CATALOG=1 cargo test -p kentos-commands catalog` ve farkı oku.
4. **Ortak durumlar:** `fixtures/commands/v1/<komut>.json`, en az 20 durum, KentOS kodu olmadan yazan
   `scripts/fixtures/<konu>_cases.py` (`--check`). Yetenek sınaması (`capabilities.rs`): her kod bir durumda ya da
   gerekçesiyle `capabilities/unreached.rs`'te.
5. **Modüller:** her modülün profilinde ve komut kümesinde ayrı ayrı var ya da yok (`apps/desktop-*/src/profile.rs`);
   `KENTOS_WRITE_MODULES=1 cargo test -p kentos-desktop --lib module_catalog`; `cargo test -p kentos-cad`.
6. **Arayüz kataloğu:** `catalog/v1/desktop.json` (ad, ikon, açıklama, takma ad, tuş, çalışıyor mu),
   `catalog/v1/ribbon.json` (şeritteki yeri; başlıksız düğme yok), `catalog/v1/operations.json` (`semantic`, `via`).
   İşleyici `command_list.rs`'teki bir satırdır (§9.7b). Yeni hareket ya da tuş `shortcuts.rs`'e de.
7. **Python:** `python3 scripts/python/sdk.py`, `pnpm py:test`.
8. **MCP ve ajan:** katalogdan gelir; var olanı değiştiren komut `agent_tools.rs`'in `DESTRUCTIVE` listesine.
9. **Eklenti:** `run`/`call`, `document.read`/`document.write`; `kentos.ext` değiştiyse
   `KENTOS_WRITE_SDK=1 cargo test -p kentos-extensions --lib -- sdk_pack`.
10. **Manifest:** `python3 scripts/cad/manifest.py` ve `--check`.
11. **`.kcad`:** belge şeması 257'de dondu; yeni kalıcı alan modül sürümüyle ya da adlı uzantıyla gelir (ADR 9404).
12. **Karar tablosu:** işin ADR'sinde modüller (Mimari, Harita, Yol, CBS) ve kanallar (Python, MCP, ajan, eklenti),
    her satır var ya da gerekçeli yok.
13. **Kanıt:** komutla çalışan aracın resmi (`resim-cek` skill'i); arayüz metninde başka uygulamanın adı ve ADR atfı
    yok. Kapanış `dilim-kapat` skill'iyle.
