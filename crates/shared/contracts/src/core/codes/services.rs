//! Layers, exports, settings and tables.
//!
//! A part of the codes' table (`codes.rs`), in the table's order.

codes! {
    SERVICES_CODES;
    // ── Layers and exports ──────────────────────────────────────────────
    /// A layer's fields against their rules (`fields_problem`).
    INVALID_FIELDS = "invalid_fields", Failed, false, "Katmanın alanları kurallarına uymuyor.";
    /// The document refused the change (a layer that may not be removed).
    LAYER_REFUSED = "layer_refused", Failed, false, "Belge değişikliği reddetti (silinemeyecek bir katman).";
    /// Add's id against its rules, or one the tree has (docs/adr/8057 §23).
    INVALID_LAYER_ID = "invalid_layer_id", Failed, false, "Katmanın kimliği kurallarına uymuyor ya da ağaçta var.";

    // ── Settings and tables ─────────────────────────────────────────────
    /// `remove` without an id.
    NO_ID = "no_id", Failed, false, "Silmek için kimlik verilmedi.";
    /// A refraction coefficient outside [−1, 1] (docs/adr/4900).
    INVALID_REFRACTION = "invalid_refraction", Failed, false, "Kırılma katsayısı k −1 ile 1 arasında olmalı (öntanımlı 0,13).";
    /// A project's tool layers that do not hold (usage review UR-003): a tool twice, a layer the drawing has not, a group.
    INVALID_TOOL_LAYERS = "invalid_tool_layers", Failed, false, "Araç katmanları geçersiz: bir araç iki kez ya da çizimde olmayan bir katman.";
    /// A project's pens that do not hold (docs/adr/9369): a name empty or twice, a weight not from 0 to 100 mm or twice.
    INVALID_PENS = "invalid_pens", Failed, false, "Kalem kalınlıkları geçersiz: adı boş ya da iki kez geçen, ya da kalınlığı 0–100 mm dışında ya da başka kalemle aynı bir kalem.";
    /// An IFC file that cannot be written: a stamp that does not read, nothing to write (docs/adr/0908 §8).
    INVALID_IFC = "invalid_ifc", Failed, false, "IFC dosyası yazılamıyor.";
    /// An IFC file that cannot be read: not a STEP file, a schema the reader does not know, no DATA section, past a
    /// limit (docs/adr/8073 §6).
    IFC_UNREADABLE = "ifc_unreadable", Failed, false, "IFC dosyası okunamadı: STEP dosyası değil, şeması tanınmıyor, bozuk ya da bir sınırı aşıyor; ileti nedenini ve yerini söyler.";
    /// No object of the IFC file has the GlobalId given.
    IFC_OBJECT_NOT_FOUND = "ifc_object_not_found", Failed, false, "GlobalId'si verilen nesne dosyada yok.";
    IFC_REPEATED_GLOBAL_ID = "ifc_repeated_global_id", Warning, false, "Bir GlobalId dosyada birden çok nesnede: bu nesneler karşılaştırılmadı, listelendi.";
    IFC_NO_BODY = "ifc_no_body", Failed, false, "Konunun nesnelerinin hiçbirinin gövdesi yok: bakışın kamerası kurulamıyor.";
    INVALID_BCF_TOPIC = "invalid_bcf_topic", Failed, false, "BCF konusu yazılamıyor: alanlardan biri eksik ya da geçersiz; ileti alanı ve nedenini söyler.";
    REVIEW_RULE_UNAVAILABLE = "review_rule_unavailable", Failed, false, "Paketin inceleme kuralı (dijital-proje) çalışmadı: Python yok ya da paket bozuk; ileti nasıl verileceğini söyler.";
    BCF_UNREADABLE = "bcf_unreadable", Failed, false, "BCF dosyası okunamadı: zip değil, sürümü bilinmiyor ya da bir XML'i okunmuyor; ileti nedenini söyler.";
    /// Damage in an IFC file that did not stop its reading: a record that does not decode, a reference to nothing, a
    /// cycle, a GlobalId missing or said twice.
    IFC_READ_FINDINGS = "ifc_read_findings", Warning, false, "Dosyada okumayı durdurmayan bozukluklar var; bulgular listesi onları kayıt ve satırıyla verir.";
    /// A road drawing that cannot be kept: the project keeps at most 1000 drawings, a drawing at most 1 000 000
    /// objects (docs/adr/0911 §1).
    /// A road drawing the project does not keep (docs/adr/0911 §3).
    UNKNOWN_DRAWING = "unknown_drawing", Failed, false, "Yol çizimi projede yok.";
}
