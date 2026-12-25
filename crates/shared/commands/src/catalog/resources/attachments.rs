//! The catalog's descriptors of forms and the records behind them: domains, attachments, the schema, records,
//! relations, joins and datasets.

use super::*;
use serde_json::json;

// What each attachment is (docs/adr/0442 §7), held together by fixtures/commands/v1/cad.attachments.inspect.json.
pub(super) fn cad_attachments_inspect() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ekleri incele".into(),
        summary: "Nesnelerin eklerini baytlarından okur, hiçbir şey yazmaz: her ekin ortam türü (PNG, JPEG, GIF, TIFF, PDF ve ZIP baytlarından, \
                  ötekiler adının uzantısından), boyu ve SHA-256'sı; fotoğrafın EXIF'inin söylediği çekim anı ve WGS 84 konumu. Gömülü fotoğraf \
                  projenin kitaplığından, bağlı dosya diskten (göreli yol folder'dan), adres yalnız adıyla (indirilmez); bulunamayan missing. \
                  En çok 1 000 nesne; 256 MB'tan büyük dosyanın yalnız boyu."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir parselin eklerini incele".into(),
            input: json!({ "uids": ["0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001"], "folder": "/home/kullanici/proje" }),
            output: None,
        }],
        ..types::of(crate::CAD_ATTACHMENTS_INSPECT)
    }
}

// An object's photo edited and kept (docs/adr/0887 §4), held together by fixtures/commands/v1/cad.photos.edit.json.
pub(super) fn cad_photos_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Fotoğrafı düzenle".into(),
        summary: "Bir nesnenin fotoğraf ekini düzenler ve saklar; tek geri alma adımı “Fotoğrafı düzenle”. edits sırayla yapılır (1–64): turn (saat yönünde çeyrek, -3..3), \
                  mirror (horizontal: sol-sağ, vertical: üst-alt), crop (x, y, width, height: o adımdaki fotoğrafın pikselleri), adjust (parlaklık ve kontrast, \
                  -100..100). Fotoğraf EXIF yönü uygulanarak dik okunur; düzenlenen hâli kendi biçiminde yazılır (PNG bütün, JPEG quality ile, verilmezse 92; \
                  EXIF'in çekim anı, konumu, kamerası kalır, yönü dik olur) ve projenin kitaplığına (Ekler) içeriğinden kimlikli resim olarak girer; ek onu \
                  gösterir, adı ve notu aynı kalır. Gömülü fotoğraf kitaplıktan, bağlı dosya diskten okunur (göreli yol drawing'in klasöründen); asıl fotoğraf \
                  değişmez. Kilitli katmanda, adreste, belgede ve bulutta saklanan fotoğrafta reddedilir. Plan yazmadan ne olacağını söyler."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Fotoğrafı sağa döndür ve kırp".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001", "index": 0, "edits": [
                    { "op": "turn", "quarters": 1 },
                    { "op": "crop", "x": 0, "y": 200, "width": 1200, "height": 900 }
                ], "drawing": "/home/kullanici/proje/kent.kcad" }),
                output: None,
            },
            CommandExample {
                title: "Fotoğrafı aydınlat".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d4001", "index": 1, "edits": [
                    { "op": "adjust", "brightness": 20, "contrast": 10 }
                ] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_PHOTOS_EDIT)
    }
}
