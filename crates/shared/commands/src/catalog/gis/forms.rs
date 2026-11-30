//! The catalog's descriptors of forms and the records behind them: domains, attachments, the schema, records,
//! relations, joins and datasets.

use super::*;
use serde_json::json;

// The project's forms (docs/adr/0401), held together by fixtures/commands/v1/cad.forms.*.json.
// The web is paused (docs/adr/0228).
pub(super) fn cad_forms_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Formlar".into(),
        summary: "Projenin formlarını düzenler. Form bir katmanın veri giriş ekranıdır: sekmeler, gruplar ve katmanın alanlarına kararlı anahtarlarıyla (alanın id'si, yoksa adı) bağlı alan öğeleri; bir alanı gösteren (visibleWhen), zorunlu kılan (requiredWhen) ve kilitleyen (readOnlyWhen) kurallar ve kaydın geçmesi gereken denetimler (checks); kurallar İfadeyle seç'in dilindedir. \
                  edit.kind: create (katmanın formu; body verilmezse katmanın alanlarından, id verilmezse adından üretilir), update (taslağı değiştirir; body.revision taslağın şimdiki sürümü olmalı, değilse form_draft_changed; saklanan taslak bir sonraki sürümdür), rename, remove, publish (taslağı sıradaki yayın olarak dondurur; ön denetimde hata varsa form_preflight, senaryolarından biri tutmazsa form_tests_failed; önceki yayına uyup yenisine uymayan kayıtlar sayılır: breaking ve form_breaking uyarısı; en çok 50 yayın, fazlası en eskiyi düşürür: form_release_dropped), enforce (on: son yayının kuralları katmanın her öznitelik yazmasında uygulanır, cad.entities.set'te form_rules; yayın yoksa form_unpublished, yayından kaldırılmışsa form_withdrawn), withdraw (on: form yayından kaldırılır, kayıt onunla yazılmaz: formla yazan komutlar form_withdrawn; yayın yoksa form_unpublished, kuralları uygulanıyorsa form_enforced; off: yeniden yayına alır), comment (gözden geçirenin forma ya da taslağın bir öğesine yorumu; olmayan öğe form_item_unknown), resolve (yorumu çözer ya da yeniden açar; olmayan numara form_comment_unknown). \
                  Çıktının issues'u taslağın ön denetimidir (form_field_unknown, form_widget_unfit, form_rule_invalid, form_required_hidden …; uyarılar da). Proje ayarıdır, geri alma adımı değildir; nesneler değişmez. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Bina katmanının alanlarından “Bina denetimi” formunu oluştur".into(),
                input: json!({ "edit": { "kind": "create", "name": "Bina denetimi", "layer": "bina" } }),
                output: None,
            },
            CommandExample {
                title: "Taslağı yayınla".into(),
                input: json!({ "edit": { "kind": "publish", "id": "bina-denetimi", "note": "İlk yayın" } }),
                output: None,
            },
            CommandExample {
                title: "Son yayının kurallarını katmanda uygula".into(),
                input: json!({ "edit": { "kind": "enforce", "id": "bina-denetimi", "on": true } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_FORMS_EDIT)
    }
}

pub(super) fn cad_forms_validate() -> CommandDescriptor {
    CommandDescriptor {
        title: "Formu denetle".into(),
        summary: "Bir formun ve bir kaydın durumunu söyler, hiçbir şey yazmaz. Formun ön denetimi (olmayan alan, uymayan öğe, okunamayan kural, gizlenebilen zorunlu alan; uyarılar da); uid verilirse o nesnenin öğeleri (gösterilen, zorunlu, salt okunur) ve values (alan anahtarlarıyla) yazılmış gibi kaydın sorunları: zorunlu alan boş (form_required), değer alanın kuralına uymuyor (form_value_invalid), denetim tutmuyor (form_check_failed; uyarı denetimi form_check_warning), gizli ya da salt okunur alan değişti (form_hidden, form_read_only), süzgecin sunmadığı seçenek (form_choice_filtered), hesap alana uymuyor (form_calc_invalid), tekil alanın değeri başka nesnede (form_unique). Kayıt formun tamamladığı gibidir: varsayılanlar ve hesaplar yazılmış; öğelerde süzgeçli alanın sunduğu seçenekler (choices) ve notun yazılmış metni (text). \
                  draft: son yayın yerine taslak (tasarımcının önizlemesi); defaults: verilen değerlerden sonra formun varsayılanları kaydın boş alanlarına yazılır (yeni kayıt); moment ve user kuralların @tarih, @simdi ve @kullanici'sidir. Ön denetimde hata olan form reddedilmez, kaydı sorulmaz."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir binanın kaydını “ek inceleme gerekli” yazılmış gibi denetle".into(),
            input: json!({ "form": "bina-denetimi", "uid": "0192f5a1-25a0-7000-8000-000000000201", "values": { "Durum": "inceleme" } }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_VALIDATE)
    }
}

pub(super) fn cad_forms_submit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Formla kaydet".into(),
        summary: "Bir nesnenin kaydını formla yazar: values alan anahtarlarıyla (boş değer özniteliği kaldırır); formun kuralları ve alanların kuralları geçerse bütün kayıt, geçmezse hiçbir şey (form_invalid: ilk sorun, path onu veren değer). Gizli alanın değeri silinmez (formun clearHidden'ı açıksa silinir); gösterilmeyen, gizli, salt okunur ya da hesaplanan alana başka değer yazılmaz. \
                  Kayıt yazılmadan tamamlanır: defaults (yeni kayıt) verilen değerlerden sonra boş kalan alanlara formun değer ve ifade varsayılanlarını yazar; hesaplanan alanlar formun ifadeleriyle yazılır. moment (2026-10-16T14:30:00) ve user verilirse kuralların @tarih, @simdi ve @kullanici'si onlardır; verilmezse onları okuyan varsayılan ve hesap yapılmaz. Tekil alanın değeri katmanın başka nesnesinde olamaz. Uyarı denetimi bozulursa kayıt yine yazılır, uyarı form_check_warning'dir. \
                  Varsayılan olarak son yayın kullanılır; draft: taslak (yayınlanmamış form). Tek geri alma adımı: “Form: <ad>”. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur. \
                  commit: kaydın ve alt kayıtlarının katmanları tek GeoPackage dosyasına bağlıysa (cad.sources.edit) aynı adımın ardından dosyaya tek SQLite işleminde yazılır (cad.sources.sync'in with'i); dosyanın reddi gönderimin reddidir: plan söyler, ne çizimde ne dosyada bir şey yazılır. Cevabın committed'ı dosyaya yazılanı verir; bağlı olmayan katman yazılmaz."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir binanın durumunu ve notunu formla yaz".into(),
            input: json!({ "form": "bina-denetimi", "uid": "0192f5a1-25a0-7000-8000-000000000201", "values": { "Durum": "inceleme", "Not": "Çatı arası ayrıca bakılmalı." } }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_SUBMIT)
    }
}

// Every record of a form's layer by its rules (docs/adr/0406 §1), held together by
// fixtures/commands/v1/cad.forms.audit.json. The web is paused (docs/adr/0228).
pub(super) fn cad_forms_audit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kayıtları formla denetle".into(),
        summary: "Formun katmanındaki bütün kayıtları formun kurallarıyla denetler, hiçbir şey yazmaz: her kayıt hesaplarıyla tamamlanır ve formla yazılsa nasıl değerlendirilecekse öyle değerlendirilir (zorunlu alan, değerin kuralı, süzülen seçenek, başka katmandan liste, denetimler, tekil alan). \
                  checked bütün kayıtlar, failing hatası olanlar, warned yalnız uyarısı olanlar; records hatası olanlar (warnings ile uyarısı olanlar da), katmanın sırasıyla, en çok limit (varsayılan 500, en çok 10000), fazlası more. draft taslakla, moment ve user cad.forms.submit'teki gibi."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bina formuna uymayan kayıtları listele".into(),
            input: json!({ "form": "bina-denetimi", "warnings": true }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_AUDIT)
    }
}

// A form's calculations again over its layer (docs/adr/0421), held together by
// fixtures/commands/v1/cad.forms.recompute.json.
pub(super) fn cad_forms_recompute() -> CommandDescriptor {
    CommandDescriptor {
        title: "Hesapları yenile".into(),
        summary: "Formun katmanındaki her kaydı formun bugünkü kurallarıyla tamamlar: hesaplar yeniden yapılır, form gizlenenleri siliyorsa \
                  gizlenen alanlar boşalır; varsayılanlar dolmaz. Değişen kayıtlar tek geri alma adımında yazılır. Hesabı alanına sığmayan \
                  kayıt olduğu gibi kalır (failed, form_calc_failed). draft taslakla, yoksa son yayınla."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bina formunun hesaplarını bütün kayıtlarda yenile".into(),
            input: json!({ "form": "bina-denetimi" }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_RECOMPUTE)
    }
}

// The project's value lists (docs/adr/0430), held together by fixtures/commands/v1/cad.domains.edit.json.
pub(super) fn cad_domains_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Değer listeleri".into(),
        summary: "Projenin değer listelerini düzenler: bir kod listesi (values) ya da aralık (min, max) projede bir kez tutulur,                       birçok katmanın alanı ona bağlanır; bağlı alanın değerleri listenin kopyasıdır ve liste değişince aynı adımda yeniden yazılır.                       create yeni liste (domainKind: uyduğu alan türü), fromField bir alanın kendi listesinden liste yapıp alanı bağlar, update listeyi                       değiştirir (türü değişmez; kayıtların tuttuğu kod listeden çıkamaz: recode ile başka koda taşınır ya da kullanımdan kaldırılır),                       remove bağlı alanı olmayan listeyi siler (detach: alanlar kopyalarını tutar), link alanı bir listeye bağlar ya da bağı çözer.                       Tek geri alma adımı “Değer listeleri”."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Yapı malzemesi listesi".into(),
                input: json!({ "edit": { "kind": "create", "name": "Yapı malzemesi", "domainKind": "text", "values": [
                    { "code": "ah", "label": "Ahşap" }, { "code": "bt", "label": "Betonarme" }, { "code": "ym", "label": "Yığma" }
                ] } }),
                output: None,
            },
            CommandExample {
                title: "Binanın Malzeme alanını listeye bağla".into(),
                input: json!({ "edit": { "kind": "link", "layer": "bina", "field": "Malzeme", "domain": "yapi-malzemesi" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_DOMAINS_EDIT)
    }
}

// The value lists as a package (docs/adr/0439 §7), held together by fixtures/commands/v1/cad.domains.export.json.
pub(super) fn cad_domains_export() -> CommandDescriptor {
    CommandDescriptor {
        title: "Değer listelerini dışa aktar".into(),
        summary: "Projenin değer listelerini paket olarak verir (kentos.domains, .kliste), hiçbir şey yazmaz: verilen kimliklerin \
                  listeleri verildiği sırayla, kimlik verilmezse bütün listeler projenin sırasıyla. Kayıt, bağ ya da yetki taşımaz; \
                  cad.domains.edit'in import işlemi başka bir projeye alır."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Yapı malzemesi listesini paket olarak al".into(),
            input: json!({ "ids": ["yapi-malzemesi"] }),
            output: None,
        }],
        ..types::of(crate::CAD_DOMAINS_EXPORT)
    }
}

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
        permissions: vec![],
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
        permissions: vec![],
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

// The data schema a page at a time (docs/adr/0443 §1), held together by fixtures/commands/v1/cad.schema.describe.json.
pub(super) fn cad_schema_describe() -> CommandDescriptor {
    CommandDescriptor {
        title: "Şemayı keşfet".into(),
        summary: "Projenin veri şemasını sayfa sayfa listeler, hiçbir şey yazmaz: katmanlar (alanlarıyla), formlar, değer listeleri ve ilişkiler, \
                  bu sırayla; her biri kısa özetiyle (kimlik, ad, katman, sayı, son yayın), bütün tanımı yalnız expand ile. kinds türleri, layer bir \
                  katmanın sahip olduklarını (kendisi, formları, alanlarının bağladığı listeler, taraf olduğu ilişkiler), query kimliğinde ya da \
                  adında geçen sözcükleri (Türkçe katlanarak) süzer. Sayfa en çok 100 (varsayılan 20); next bir sonraki sayfanın imleci, total \
                  bütün bulunanlar. Bir ajanın bağlamına bütün şemayı değil, gerekeni koyması için."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bina katmanının formlarını bul".into(),
            input: json!({ "kinds": ["forms"], "layer": "bina", "limit": 10 }),
            output: None,
        }],
        ..types::of(crate::CAD_SCHEMA_DESCRIBE)
    }
}

// A form package out and in (docs/adr/0435), held together by fixtures/commands/v1/cad.forms.export.json and
// cad.forms.import.json.
pub(super) fn cad_forms_export() -> CommandDescriptor {
    CommandDescriptor {
        title: "Formu dışa aktar".into(),
        summary: "Formu paket olarak verir, hiçbir şey yazmaz: son yayının (draft ile taslağın) gövdesi, formun bağladığı ya da \
                  kurallarında okuduğu alanlar katmandaki tanımlarıyla ve bu alanların bağlı olduğu değer listeleri. Kayıt, bağlantı \
                  ya da yetki taşımaz; cad.forms.import başka bir katmana ya da projeye alır."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bina denetimi formunu paket olarak al".into(),
            input: json!({ "form": "bina-denetimi" }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_EXPORT)
    }
}

pub(super) fn cad_forms_import() -> CommandDescriptor {
    CommandDescriptor {
        title: "Formu içe aktar".into(),
        summary: "Bir form paketini katmanın yeni formu (taslağı) yapar: paketin alanları katmanın alanlarına bağlanır (map, yoksa \
                  aynı anahtar, yoksa aynı ad; tür aynı olmalı), formun kuralları ve iş akışı yeni adlarla yazılır; katmanda olmayan \
                  alanlar addFields ile değer listeleriyle eklenir, yoksa reddedilir. Alanlar ve listeler tek geri alma adımı “Formu \
                  içe aktar”; form projenin ayarıdır."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![],
        ..types::of(crate::CAD_FORMS_IMPORT)
    }
}

// A record's workflow step (docs/adr/0428), held together by fixtures/commands/v1/cad.forms.transition.json.
pub(super) fn cad_forms_transition() -> CommandDescriptor {
    CommandDescriptor {
        title: "İş akışı adımı".into(),
        summary: "Kaydı formun iş akışında bir adım ilerletir: adım kaydın durumundan atılabilmeli; verilen değerler formun kurallarıyla yazılır \
                  (kilitli durumdaki kayıtta yalnız adımın gerekçesi), durum alanı adımın durumunu alır, kayıt yeniden tamamlanır; adım geçerli kayıt \
                  istiyorsa formun hatası olan kayıt, gerekçe istiyorsa boş gerekçe reddedilir. notes: alanların anahtarlarıyla inceleyenin notları, iş akışının not alanına yazılır \
                  (notsuz adım onu boşaltır; not alanı olmayan iş akışında ya da formda olmayan alanda form_invalid). Tek geri alma adımı “Form: <adım>”."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Denetimi tamamlanan binayı onaya gönder".into(),
            input: json!({ "form": "bina-denetimi", "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f", "step": "Gönder" }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_TRANSITION)
    }
}

// A form's versions compared (docs/adr/0427), held together by fixtures/commands/v1/cad.forms.compare.json.
pub(super) fn cad_forms_compare() -> CommandDescriptor {
    CommandDescriptor {
        title: "Sürümleri karşılaştır".into(),
        summary: "Formun iki sürümü arasındaki değişiklikleri verir, hiçbir şey yazmaz: from (yoksa son yayın) ile to (yoksa taslak) arasında \
                  her öğe eklendi, kaldırıldı, taşındı (başka sekme ya da gruba, ya da kardeşleri arasında) ya da değişti (değişen özellikleriyle); \
                  ardından formun Gizlenenleri sil'i ve senaryoları. Değişiklikler yeni sürümün sırasıyla, kaldırılanlar sonda."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Taslak son yayından ne kadar farklı".into(),
            input: json!({ "form": "bina-denetimi" }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_COMPARE)
    }
}

// The sources of a form's lists (docs/adr/0763), held together by fixtures/commands/v1/cad.forms.sources.json.
pub(super) fn cad_forms_sources() -> CommandDescriptor {
    CommandDescriptor {
        title: "Formun kaynakları".into(),
        summary: "Formun başka katmandan listelerinin ve ilişkili kayıtlarının katmanlarının kaynağının durumunu verir, hiçbir şey yazmaz: \
                  çizimin kendi katmanı local; GeoPackage'a bağlı katman dosyasıyla (yok ya da tablo yok missing, okunamıyor failed, okunduğu \
                  baytlar değil changed, yoksa ready); veritabanına bağlı katman en çok waitMs (yoksa 5 000 ms) bekleyen bir bağlantıyla \
                  (ulaşılamıyor offline, yanıt yok timeout, giriş ya da tabloyu okuma yetkisi yok denied, veritabanı ya da tablo yok missing). \
                  Her durumun ayrı kodu ve çıkış yolu: retry (Yeniden dene), credentials (Bağlantıyı düzenle), relink (Yeniden bağla), \
                  read (Kaynaktan oku). Listeler her durumda çizimdeki çalışma kopyasından sunulur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bina formunun listelerinin kaynakları".into(),
            input: json!({ "form": "bina-denetimi" }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_SOURCES)
    }
}

// A form's scenarios (docs/adr/0420), held together by fixtures/commands/v1/cad.forms.test.json.
pub(super) fn cad_forms_test() -> CommandDescriptor {
    CommandDescriptor {
        title: "Form senaryolarını çalıştır".into(),
        summary: "Formun senaryolarını yeniden çalıştırır, hiçbir şey yazmaz: her senaryonun değerleri boş bir kayda yazılır (new ile varsayılanlarıyla), \
                  formun yaptığı (kaydın değerleri, gösterilen, zorunlu ve salt okunur öğeler, sorunlar) senaryonun beklediğiyle karşılaştırılır. \
                  draft taslağın senaryolarını taslakla, yoksa son yayının senaryolarını o yayınla; names yalnız verilenleri sırasıyla. Senaryolar anı ve kişiyi okumaz."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bina formunun taslağındaki senaryoları çalıştır".into(),
            input: json!({ "form": "bina-denetimi", "draft": true }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_TEST)
    }
}

// Records without a geometry, a table's rows (docs/adr/0410 §3), held together by
// fixtures/commands/v1/cad.records.create.json. The web is paused (docs/adr/0228).
pub(super) fn cad_records_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kayıt ekle".into(),
        summary: "Verilen katmana geometrisiz kayıtlar (tablo satırları) ekler; tek geri alma adımıdır. Kayıt çizilmez, seçilmez, kenetlenmez; öznitelikleri, etiketi ve ekleri vardır, Öznitelik tablosunda, formlarda, ilişkilerde ve sorgularda yer alır. \
                  Her satırın öznitelikleri katmanın alanlarıyla yazılır: değer tek biçimine çevrilir, kuralı bozan reddedilir, verilmeyen alana varsayılanı yazılır; katmana form uygulanmışsa form da aynı adımda tamamlar. \
                  En çok 10000 satır. Kilitli katmana yazılmaz, gizli katmana uyarıyla yazılır. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Binanın iki maliki".into(),
            input: json!({
                "layerId": "malik",
                "rows": [
                    { "attrs": { "Ad": "Ayşe Demir", "Pay": "1/2" }, "label": "Ayşe Demir" },
                    { "attrs": { "Ad": "Mehmet Kaya", "Pay": "1/2" } }
                ]
            }),
            output: None,
        }],
        ..types::of(crate::CAD_RECORDS_CREATE)
    }
}

// Kaydı çoğalt (docs/adr/0415), held together by fixtures/commands/v1/cad.records.duplicate.json.
pub(super) fn cad_records_duplicate() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kaydı çoğalt".into(),
        summary: "Nesneleri yerlerinde, bütün özellikleri ve ekleriyle yeni kalıcı kimliklerle kopyalar; tek geri alma adımıdır. \
                  children açıkken (varsayılan) nesnenin bileşik (cascade) ilişkilerindeki alt kayıtlar da kopyalanır, alanları kopyanın kimliğini alır; alt kaydın kendi bileşik ilişkileri de izlenir, her nesne bir kez kopyalanır. \
                  Girdideki bir nesne başka bir girdinin alt kaydıysa yalnız onunla kopyalanır. Katmanın bir formunun tekil tuttuğu alan kopyada boş kalır (unique_cleared). \
                  Kilitli katmandaki nesne ve alt kayıt atlanır, uyarıda sayılır; hepsi kilitliyse reddedilir. En çok 1000 nesne. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bir binayı katları ve odalarıyla çoğalt".into(),
            input: json!({ "uids": ["0192f5a1-25a0-7000-8000-000000000201"] }),
            output: None,
        }],
        ..types::of(crate::CAD_RECORDS_DUPLICATE)
    }
}

// The project's relations (docs/adr/0405 §3), held together by
// fixtures/commands/v1/cad.relations.edit.json. The web is paused (docs/adr/0228).
pub(super) fn cad_relations_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "İlişkiler".into(),
        summary: "Projenin ilişkilerini oluşturur (create), değiştirir (update) ve siler (remove). İlişki: alt katmanın field alanı üst katmanın nesnesinin kalıcı kimliğini tutar; onDelete üst nesne silinince alt kayıtlara ne olacağıdır: unlink (varsayılan, alan boşalır), cascade (alt kayıtlar da silinir), restrict (alt kaydı olan üst nesne silinmez), keep (bağ kalır). \
                  Proje ayarıdır, geri alma adımı değildir; silinen ilişkinin bağları kayıtlarda kalır. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Sayaçları binalarına bağla; bina silinince sayaçlar da silinsin".into(),
            input: json!({ "edit": { "kind": "create", "relation": { "id": "bina-sayac", "name": "Binanın sayaçları", "parent": "bina", "child": "sayac", "field": "bina", "onDelete": "cascade" } } }),
            output: None,
        }],
        ..types::of(crate::CAD_RELATIONS_EDIT)
    }
}

// The project's join views kept and read (docs/adr/0527), held together by
// fixtures/commands/v1/cad.joins.edit.json and cad.joins.query.json. The web is paused (docs/adr/0228).
pub(super) fn cad_joins_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Birleşik görünümler".into(),
        summary: "Projenin birleşik görünümlerini oluşturur (create), bir ilişkiden kurar (fromRelation: üst katman $uid ile, alt katman ilişkinin alanıyla), değiştirir (update) ve siler (remove). Görünüm bir katmanın kayıtlarını key alanıyla, with katmanının kayıtlarını withKey alanıyla eşler; anahtar bir alanın anahtarı ya da nesnenin kalıcı kimliği için $uid'dir. keep: all (varsayılan, eşleşmeyenler de) ya da matched; fields birleşen katmanın gösterilecek alanları. \
                  Satırlar kaydedilmez, cad.joins.query her okuyuşta çizimden kurar. Proje ayarıdır, geri alma adımı değildir. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parselleri maliklerine parsel numarasıyla bağla".into(),
            input: json!({ "edit": { "kind": "create", "view": { "id": "parsel-malik", "name": "Parseller ve malikleri", "layer": "parsel", "key": "no", "with": "malik", "withKey": "parsel" } } }),
            output: None,
        }],
        ..types::of(crate::CAD_JOINS_EDIT)
    }
}

pub(super) fn cad_joins_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Birleşik görünümü oku".into(),
        summary: "Birleşik görünümün satırlarını çizimin şimdiki hâlinden sayfa sayfa verir, hiçbir şey yazmaz: kayıtlı görünüm (view) ya da tanım (definition, önizleme). \
                  Ana katmanın kaydı birden çok kayıtla eşleşirse birden çok satırdır; satırın kimliği iki kaydın kalıcı kimliğidir (left/right, eşleşmeyende left/), her okuyuşta aynı. \
                  Sütunlar kaydın tarafını (left, right) ve alanını söyler; bir hücre cad.entities.set ile o kayda yazılır, yazılamayanın (anahtar, kilitli katman) nedeni sütundadır. \
                  report kayıtların nasıl eşleştiğini (eşleşen, eşleşmeyen, anahtarsız, kardinalite 1:1, 1:N, N:1, N:N), totals sayı sütunlarının toplamını (her kayıt bir kez) verir. \
                  Katmanı ya da anahtarı kalkan görünüm broken ile söylenir, satır verilmez. Sayfa en çok 1000 (varsayılan 100); next sonraki sayfanın imleci."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsellerin maliklerini oku".into(),
            input: json!({ "view": "parsel-malik", "limit": 50 }),
            output: None,
        }],
        ..types::of(crate::CAD_JOINS_QUERY)
    }
}

// A layer as a dataset (docs/adr/0633), held together by fixtures/commands/v1/cad.datasets.edit.json and
// cad.datasets.describe.json. The web is paused (docs/adr/0228).
pub(super) fn cad_datasets_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri kümesi bilgisi".into(),
        summary: "Bir katmanın veri kümesi bilgisini yazar: başlık, açıklama, sorumlu (ad, kurum, e-posta), lisans, kullanım kısıtı, anahtar sözcükler, güncelleme günü (YYYY-AA-GG), ölçek (paydası), çözünürlük ve konum doğruluğu (metre), tamlık ve üretim açıklaması. \
                  Her parça isteğe bağlıdır; dataset verilmezse bilgi kaldırılır. Kapsam, koordinat sistemi, nesne sayıları ve veri sözlüğü yazılmaz, cad.datasets.describe her okuyuşta çizimden hesaplar. \
                  Tek geri alma adımı “Veri kümesi bilgisi”; aynısı yazılmaz. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Parsellerin sorumlusunu, lisansını ve ölçeğini yaz".into(),
            input: json!({ "layer": "parsel", "dataset": { "title": "Kadastro parselleri", "responsible": { "organisation": "Harita Müdürlüğü", "email": "harita@ornek.bel.tr" }, "license": "CC-BY-4.0", "updated": "2026-10-20", "scale": 1000 } }),
            output: None,
        }],
        ..types::of(crate::CAD_DATASETS_EDIT)
    }
}

pub(super) fn cad_datasets_describe() -> CommandDescriptor {
    CommandDescriptor {
        title: "Veri kümesini tanımla".into(),
        summary: "Katmanları veri kümesi olarak tanımlar, hiçbir şey yazmaz: veri kümesi bilgisi, nesne sayıları ve türleri, kapsam (projenin sisteminde ve WGS 84'te), koordinat sistemi, bağlı kaynağı, veri sözlüğü (alanlar, türleri, zorunluluk, birim, değer sayısı, dolu kayıtlar). \
                  Bir işlem aracının açtığı katmanın türetim kaydı (araç, değerler, girdiler ve içerik özetleri, motor, zaman) ve girdilerinin bugünkü durumu (current, changed, gone); stale: bir girdisi değişti ya da geldiği bir katman eskidi. \
                  upstream katmanın geldiği katmanlar, downstream ondan üretilenler (türetim kayıtları üzerinden). records: true her katmanı OGC API Records kaydı (GeoJSON) olarak da verir. layers verilmezse nesne tutan bütün katmanlar ağacın sırasıyla."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Tampon katmanının neyden üretildiğini ve eskiyip eskimediğini sor".into(),
            input: json!({ "layers": ["tampon"] }),
            output: None,
        }],
        ..types::of(crate::CAD_DATASETS_DESCRIBE)
    }
}

// Many records through a form at once (docs/adr/0403 §5), held together by
// fixtures/commands/v1/cad.forms.fill.json. The web is paused (docs/adr/0228).
pub(super) fn cad_forms_fill() -> CommandDescriptor {
    CommandDescriptor {
        title: "Formla toplu yaz".into(),
        summary: "Aynı değerleri birden çok kayda formla yazar (formun toplu kipi): uids aynı katmandaki nesneler (yinelenen bir kez yazılır), values alan anahtarlarıyla. Her kayıt kendi değerleri ve şekliyle formun kurallarından ve hesaplarından geçer; biri geçmezse hiçbiri yazılmaz (form_invalid: ilk sorunlu kaydın ilk sorunu, path onu veren değer, uids o kayıt). Tekil alana birden çok kayıtta aynı değer yazılamaz. \
                  moment ve user cad.forms.submit'teki gibidir. Uyarı denetimi yazmayı durdurmaz (form_check_warning). Tek geri alma adımı: “Form: <ad> (n nesne)”; changed değişen kayıtlar. \
                  expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "İki binayı aynı denetim durumuyla işaretle".into(),
            input: json!({ "form": "bina-denetimi", "uids": ["0192f5a1-25a0-7000-8000-000000000201", "0192f5a1-25a0-7000-8000-000000000202"], "values": { "Durum": "iyi" } }),
            output: None,
        }],
        ..types::of(crate::CAD_FORMS_FILL)
    }
}

// A layer's records, or a relation's, a page at a time (docs/adr/0532), held together by
// fixtures/commands/v1/cad.records.page.json.
pub(super) fn cad_records_page() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kayıtları sayfa sayfa oku".into(),
        summary: "Bir katmanın kayıtlarını (layer) ya da bir ilişkinin bir kayda bağladığı kayıtları (relation ve of; side children: of üsttür, alt katmanın alanı onu tutan kayıtlar; parents: of alttır, üst katmanın alanın tuttuğu kayıtları alanın sırasıyla) sayfa sayfa okur: kalıcı kimlik sırasıyla (cursor önceki sayfanın next'i), sayfada 1–500 kayıt (varsayılan 50). \
                  total sayfalardan bağımsız eşleşen kayıtların sayısıdır ve katman süzgeçlerinden (cad.layers.filter) sonra sayılır: süzgecin dışarıda bıraktığı nesne ne kayıt ne toplam olarak görünür. query kaydın öznitelik değerlerinde bütün sözcükleri arar (büyük küçük harf Türkçe kuralıyla denk sayılır: I ı, İ i; harfler sadeleştirilmez, “ayse” Ayşe'yi bulmaz); fields yalnız adı verilen öznitelikleri döndürür. \
                  Katman bir kaynağa bağlıysa source kaynağın sürümünü söyler: id, tablo, revision (katman kaynakla son eşleştiğinde dosyanın SHA-256'sı) ve edited (katmanda kaynağın bilmediği değişiklik var: sayfa çalışma kopyasının, kaynağın değil). expectedRevision ve expectedSource ilk sayfanın söylediklerini geri verir: çizim ya da kaynak değiştiyse sonraki sayfa okunmaz (revision_conflict, source_changed; conflict), böylece sayfalar aynı verinin sayfalarıdır. Çizimi değiştirmez."
            .into(),
        aliases: vec!["kayitlar".into(), "kayitsayfa".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Maliklerin ilk sayfası".into(),
                input: json!({ "layer": "malik", "limit": 50 }),
                output: None,
            },
            CommandExample {
                title: "Bir parselin malikleri".into(),
                input: json!({ "relation": "parsel-malik", "of": "0192f5a1-25a0-7000-8000-000000000301", "side": "parents" }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_RECORDS_PAGE)
    }
}
