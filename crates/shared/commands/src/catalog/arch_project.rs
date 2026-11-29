//! The catalog's commands of an architectural project's types, options, levels and casework (docs/adr/0013): `descriptors` lists them in the catalog's order, each
//! command's descriptor is a function of its own named after the command.

use super::*;
use serde_json::json;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        cad_arch_walk(),
        cad_openings_create(),
        cad_openings_edit(),
        cad_opening_types_edit(),
        cad_element_types_edit(),
        cad_materials_edit(),
        cad_modules_edit(),
        cad_options_edit(),
        cad_options_query(),
        cad_sections_edit(),
        cad_sections_query(),
        cad_elevations_edit(),
        cad_elevations_query(),
        cad_modules_query(),
        cad_openings_query(),
        cad_openings_distances(),
        cad_arch_audit(),
        cad_arch_exceptions(),
        cad_program_edit(),
        cad_program_check(),
        cad_zoning_parcel(),
        cad_form_answer(),
        cad_delivery_edit(),
        cad_underlay_edit(),
        cad_underlay_check(),
        cad_arch_performance(),
        cad_levels_assign(),
        cad_north_create(),
        cad_revisions_mark(),
        cad_legends_materials(),
        cad_legends_colors(),
        cad_arch_escapes(),
        cad_arch_shadows(),
        cad_site_set(),
        cad_sheets_permit(),
        cad_casework_run(),
        cad_casework_edit(),
        cad_casework_query(),
    ]
}

fn cad_arch_walk() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dolaşım güzergâhı".into(),
        summary: "Tek katta başlangıç ve bitiş arasında seçilen geçiş genişliğini koruyan güzergâhı arar. Net mahal sınırlarını, kapı netlerini, kolonları ve donatıları okur. shellOnly yalnız sabit plan sınırlarını ve kolonları alır. Sonuç geçici tasarım ölçümüdür. Çizimi değiştirmez.".into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Zemin katta 90 cm genişliğinde dolaşım".into(),
            input: json!({"start":{"x":2.0,"y":2.0},"end":{"x":8.0,"y":3.0},"width":0.9,"level":"zemin"}),
            output: None,
        }],
        ..types::of(crate::CAD_ARCH_WALK)
    }
}

fn cad_openings_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Açıklık ekle".into(),
        summary: "Duvarlara kapı, pencere ya da boşluk koyar; tek geri alma adımı, ilkinin biçimiyle “Kapı”, “Pencere” ya da “Boşluk”. \
                  Her açıklık duvarıyla (host: kalıcı kimliği) ve yeriyle verilir: at (duvarın taban çizgisi boyunca başından açıklığın ortasına, m), ya da point (duvarın yanında bir nokta: ortası taban çizgisinin ona en yakın yerinde), ya da point ile distance ve from (açıklığın yakın pervazı duvarın o ucundan, köşeden distance m; from start, end ya da near: noktaya yakın uç), ya da point ile middle (noktanın yanındaki kenarın ortası). \
                  type KentOS'un açıklık türüdür (kimliği ya da adı: Kapı 90, Kapı 80, İki kanatlı kapı 140, Sürme kapı 160, Pencere 120, Sabit pencere 100, Boşluk 100); verilmezse biçiminin ilki. form, width, leaves (1 ya da 2), operation (swing kanatlı, slide sürme, fixed sabit), hand (menteşe yolun başında ya da sonunda), side (kanadın açıldığı yan; verilmezse noktanın yanı, o da yoksa sol), swing (açılma açısı, derece) ve number türün değerlerinin üstüne yazılır. \
                  distanceReference uzaklığın yakın pervaza (jamb, varsayılan), merkeze (center) veya hand ile seçilen menteşeye (hinge) olduğunu söyler; distance gerekir. span iki pervaz noktasıdır: host yoluna izdüşümlerinin yay uzunluğu genişlik, yol üzerindeki ortası konum olur; at/distance/middle/width ile birlikte verilmez. point ayrıca açılma yanını seçebilir. \
                  Açıklık duvarın tek bir kenarında (düz ya da yay), uçlarının arasında olmalıdır (opening_off_wall) ve aynı duvardaki başka açıklığa binmez (openings_overlap). Pervazları duvardan çizilir, duvarın çizgileri onların arasında açılır; duvar taşınınca, uzayınca ya da kalınlaşınca açıklık onunla gider. \
                  phase açıklığın kendi tadilat durumudur (existing Mevcut, demolish İptal, new İlave, temporary Geçici; verilmezse duvarınki): Yeni durumda mevcut duvara açılan kapı new. \
                  Katman girdide açıkça verilir: kilitli katmana yazılmaz, gizli katmana uyarıyla yazılır. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz. Plan yazmadan açıklıkları pervazlarıyla gösterir."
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
                title: "Duvarın başından 1,5 m'de 90'lık bir kapı, odaya doğru açılan".into(),
                input: json!({
                    "layerId": "kapi",
                    "openings": [{
                        "host": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f",
                        "at": 1.5,
                        "type": "Kapı 90",
                        "side": "left",
                        "number": "K1"
                    }]
                }),
                output: Some(json!({
                    "uids": ["01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e60"],
                    "ids": [14],
                    "revision": "39"
                })),
            },
            CommandExample {
                title: "Tıklanan yerin yakın köşesinden 40 cm'de bir pencere".into(),
                input: json!({
                    "layerId": "pencere",
                    "openings": [{
                        "host": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f",
                        "point": { "x": 5.2, "y": 0.4 },
                        "distance": 0.4,
                        "type": "kentos-pencere-120"
                    }]
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_OPENINGS_CREATE)
    }
}

fn cad_openings_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Açıklığı düzenle".into(),
        summary: "Kalıcı kimlikleri verilen kapı, pencere ve boşlukları değiştirir; tek geri alma adımı “Açıklığı düzenle”, hepsi ya da hiçbiri. \
                  operation: set (alanlar: genişlik, biçim, kanat, açılış, menteşe, yan, açı, açılım yayı, kasa, denizlik, lento, numara; null alanı kaldırır), move (by: duvar boyunca kaydırma, sona doğru artı; at: yeni konum), flip (what: side açılış yanı, hand menteşe, both ikisi), rehost (to: başka duvarın kimliği; point verilirse ortası oraya en yakın yerde, verilmezse pervazlarının ortasına en yakın yerde; aynalanmış gibi düşerse menteşe ve yan çevrilir), replaceType (to: KentOS'un türü; uids boşsa from türündeki bütün açıklıklar), renumber (prefix ve start: K1, K2 …; duvarların sırasıyla ve her duvar boyunca; uids boşsa form biçimindeki ya da bütün açıklıklar), copy (offsets: her uzaklıkta duvar boyunca bir kopya, numarasız), distance (side start/end, face left/right, distance metre: pervazın o yöndeki en yakın referansa — yüzün köşesi ya da ucu, aynı kenardaki başka açıklığın pervazı, yüzü kesen başka duvar — net mesafesi bu olur; referans sabit, açıklık kenarında kalır; mesafeyi önce cad.openings.distances okur), array (tek kaynak, korunur; layout.count yalnız yeni kopyaların adedi 1–10000; spacing: distance net pervaz arası veya centers merkez aralığı, direction start/end; fit: startMargin/endMargin net uç payları arasında eşit dağıtım, 1 adet ortalanır; uzunluklar metre, analitik duvar yolu boyunca; numbering isteğe bağlı prefix/start/step, yalnız yeni kopyalar, aynı biçimdeki mevcut açıklıkla yinelenen numara tüm işlemi reddeder). \
                  Duvarın dışına ya da köşesine taşan (opening_off_wall), başka açıklığa binen (openings_overlap) açıklık yazılmaz; duvarı olmayan açıklık duvar boyunca taşınmaz ve kopyalanmaz (opening_host_gone), önce rehost'la bir duvara konur. Kilitli katmandaki açıklık bütün değişikliği reddeder. Plan yazmadan açıklıkları olacakları gibi gösterir."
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
                title: "Kapının açılışını öbür yana çevir".into(),
                input: json!({
                    "uids": ["01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e60"],
                    "operation": { "kind": "flip", "what": "side" }
                }),
                output: None,
            },
            CommandExample {
                title: "Kaynağı koruyup 1 metre net aralıkla üç kapı çoğalt".into(),
                input: json!({
                    "uids": ["01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e60"],
                    "operation": {"kind": "array", "layout": {"kind": "spacing", "count": 3,
                        "distance": 1.0, "reference": "clear", "direction": "end"},
                        "numbering": {"prefix": "K", "start": 2, "step": 1}}
                }),
                output: None,
            },
            CommandExample {
                title: "Bütün kapıları K1'den numarala".into(),
                input: json!({
                    "operation": { "kind": "renumber", "prefix": "K", "start": 1, "form": "door" }
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_OPENINGS_EDIT)
    }
}

// Yeniden bağla (docs/adr/0249 §3), held together by
// fixtures/commands/v1/cad.dimensions.reassociate.json. The web is paused
// (docs/adr/0228): the desktop's host alone runs it for now.
// Kapı ve pencere tipleri (docs/adr/0772), held together by fixtures/commands/v1/cad.openingtypes.edit.json and
// cad.openings.query.json (scripts/fixtures/opening_types_cases.py).
fn cad_opening_types_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kapı ve pencere tipleri".into(),
        summary: "Projenin kapı ve pencere tiplerini (ofisin K01'i) yönetir; tek geri alma adımı “Açıklık tipi”, tipi izleyen açıklıklar aynı adımda. operation: define (name, id isteğe bağlı, copyOf: projenin ya da KentOS'un tipi, form, change; sürüm 1), update (type: kimlik ya da ad, change; sürüm bir artar, tipi izleyen açıklıklar yeni değerleri alır), rename (type, name; kimlik değişmez), remove (type; izleyen açıklık varsa opening_type_in_use, detach: true açıklıkları değerleriyle tipten ayırır), import (library: kentos.opening-types 1 dosyasının içeriği, tiplerin kaynağı kitaplığın adı; onConflict: refuse, skip, replace — yalnız aynı kimlik ve kaynak, yeni sürüm —, rename), export (library adı, types; dosyanın içeriği library çıktısında, çizim değişmez). change: width (kaba boşluk) ya da nominal (by: rough kaba boşluk, unit kasa dış eni, leaf kanat eni; value: kaba boşluk bundan, montaj boşluğu ve kasadan hesaplanır), leaves, operation, swing, showSwing, frame, sill, head, depth, build (sizeBy, fit montaj boşluğu, leafThickness, split eşit olmayan kanatlarda birinci kanadın payı, frameDepth, frameOffset, threshold eşik, casing pervaz, sillBoard denizlik çıkıntısı, mullions, transoms, useZone kullanım alanı), unset (yapının alanlarını kaldırır). Tipi izleyen açıklığın istisnası (overrides) olan alan korunur (report.kept, opening_type_kept); kilitli katmandaki açıklık eski sürümde kalır (report.skipped, opening_type_skipped); yeni değerle duvarına sığmayan açıklık bütün değişikliği reddeder (opening_type_refused) ya da onRefused: skip ile eski sürümde kalır (report.refused). Plan yazmadan tabloyu ve her açıklığın sonucunu gösterir (etkilenenlerin önizlemesi)."
            .into(),
        aliases: vec!["KAPITIPI".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "90 cm kanatlı K01 kapı tipi".into(),
                input: json!({
                    "operation": {"kind": "define", "name": "K01", "copyOf": "kentos-kapi-90",
                        "change": {"nominal": {"by": "leaf", "value": 0.9}, "frame": 0.05,
                            "build": {"fit": 0.01, "leafThickness": 0.04}}}
                }),
                output: None,
            },
            CommandExample {
                title: "K01'in kasasını 6 cm yap; izleyen kapılar alır".into(),
                input: json!({"operation": {"kind": "update", "type": "K01", "change": {"frame": 0.06}}}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_OPENING_TYPES_EDIT)
    }
}

// Eleman tipleri (docs/adr/8106), held together by fixtures/commands/v1/cad.elementtypes.edit.json
// (scripts/fixtures/element_types_cases.py).
fn cad_element_types_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Eleman tipleri".into(),
        summary: "Projenin kolon, kiriş, döşeme, çatı, korkuluk ve merdiven tiplerini (settings.arch.elementTypes) yönetir; tek geri alma adımı “Eleman tipi”, tipi izleyen elemanlar aynı adımda. Tipin değerleri türünün tip alanlarıdır, elemanın kendi alan adlarıyla: kolon member, shape, width (zorunlu), depth, legs, height, fill, material (kolonun type'ı tipin adıdır); kiriş role, member, width ve height (zorunlu), material; döşeme role, covering, thickness (zorunlu), materialId, material, edge, layers; çatı thickness, material, layers, gutter, snowGuard; korkuluk height ve width (zorunlu), infill, gap; merdiven width ve tread (zorunlu), landing, winders, post, railings, numbering. Verilmeyen alan o alanın yokluğudur (varsayılanı). Yeri, katı, dönüşü, etiketi elemanın kendisinindir. operation: define (name, id isteğe bağlı: adından; element column/beam/slab/roof/railing/stair; values; copyOf projenin tipi; from çizilmiş bir elemanın uid'si — Tipe çevir: değerleri tipin olur, eleman aynı adımda tipi izler; sürüm 1), update (type: kimlik ya da ad, values: verilen alanlar, null alanı kaldırır; sürüm bir artar, izleyenler alır), rename (type, name; kimlik kalır, izleyen kolonun türü yeni ad), remove (type; izleyen varsa element_type_in_use, detach: true izleyenleri değerleriyle tipten ayırır), assign (type, uids: elemanlar tipin bütün değerlerini alır, istisnasız), detach (uids: değerler kalır, tip izlenmez), reset (uids, fields: istisnalar bırakılır, yoksa hepsi; son sürüm alınır), push (uid, fields: elemanın kendi değerleri, yoksa bütün istisnaları, tipin olur; sürüm artar, öbürleri izler), refresh (uids, yoksa eski sürümdeki hepsi: son sürümü istisnaları korunarak alır). Tipi izleyen elemanın bir tip alanını başka bir düzenleme tipinkinden farklı yaparsa o alan istisnadır (elementType.overrides), tipinkine dönerse yine izler. Tipin değişikliğinde istisna alanı korunur (report.kept, element_type_kept); kilitli katmandaki eleman eski sürümde kalır (report.skipped, element_type_skipped); yeni değerle geçersiz olan eleman bütün değişikliği reddeder (element_type_refused) ya da onRefused: skip ile eski sürümde kalır (report.refused). Plan yazmadan tabloyu ve her elemanın sonucunu gösterir."
            .into(),
        aliases: vec!["ELEMANTIPI".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "30/50 kolon tipi S1".into(),
                input: json!({
                    "operation": {"kind": "define", "name": "S1", "element": "column",
                        "values": {"width": 0.3, "depth": 0.5, "fill": true}}
                }),
                output: None,
            },
            CommandExample {
                title: "S1'i 35/50 yap; izleyen kolonlar alır, kendi eni olan korur".into(),
                input: json!({"operation": {"kind": "update", "type": "S1", "values": {"width": 0.35}}}),
                output: None,
            },
            CommandExample {
                title: "Çizilmiş kolondan tip".into(),
                input: json!({"operation": {"kind": "define", "name": "S2",
                    "from": "00000000-0000-4000-8000-000000000001"}}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ELEMENT_TYPES_EDIT)
    }
}

// Malzemeler (docs/adr/0785), held together by fixtures/commands/v1/cad.materials.edit.json
// (scripts/fixtures/materials_cases.py).
fn cad_materials_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Malzemeler".into(),
        summary: "Projenin yapı malzemelerini (kalıcı kimlik, ad, kategori, metrajda alan ya da hacim, kesitin taraması ve kalemi) yönetir ve duvar stili bileşenlerini, duvar bileşenlerini ve döşemeleri onlara bağlar; tek geri alma adımı “Malzeme”, bağlı stiller, duvarlar ve döşemeler aynı adımda. operation: define (name, id isteğe bağlı: adından; change: category structure/insulation/finish/membrane/other, quantity area/volume, hatch {pattern, scale, angle, color}, cut {color, lineWeight, lineType}), update (material: kimlik ya da ad, change; name yeniden adlandırır, kimlik değişmez; bağlı bileşenlerin material metni, taraması ve kalemi, döşemelerin material metni yeni değerleri alır), remove (material; bağlı bir şey varsa material_in_use ve bağlı duvar ve döşemelerin kimlikleri), assign (material: kimlik ya da ad, yoksa bağdan ayırır; targets: wallStyle {style, component}, wall {uid, component}, slab {uid}; bileşen sırası soldan 0'dan), adopt (bağsız her metin malzemeden bir proje malzemesi açar ve bağlar; aynı metnin taraması ya da kalemi farklı bileşenler bağlanmaz, görünüş değişmez: material_adopt_left). Kilitli katmandaki duvar ve döşeme eski değerleriyle kalır (report.locked, material_locked); bağlanacak nesne kilitliyse layer_locked. Plan yazmadan tabloyu ve etkilenenleri (report: styles, walls, slabs) gösterir. Malzeme lejandı ve Metraj bağlı bileşenleri malzemenin kimliğiyle gruplar. Ofis malzeme kitaplığı: import (library: kentos.materials 1 dosyası ya da name: KentOS kitaplığı kentos-temel; materials: kimlik ya da ad, yoksa hepsi; onConflict: refuse varsayılan material_exists, keep projeninkini korur material_kept, replace aynı kimlikliyi kitaplığınkiyle değiştirir ve bağlıları izler; başka kimlikli aynı ad keep dışında reddedilir; report.taken, replaced, kept), export (library: adı, materials: yoksa hepsi; çizim değişmez, cevabın library'si dosyanın içeriği). Bozuk ya da bilinmeyen kitaplık invalid_library."
            .into(),
        aliases: vec!["MALZEME".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Tuğla malzemesi, taşıyıcı ve hacimle".into(),
                input: json!({"operation": {"kind": "define", "name": "Tuğla", "change": {"category": "structure",
                    "hatch": {"pattern": "ANSI31", "scale": 1.0, "angle": 0.0}}}}),
                output: None,
            },
            CommandExample {
                title: "Dış duvar stilinin çekirdeğini tuğlaya bağla".into(),
                input: json!({"operation": {"kind": "assign", "material": "tugla",
                    "targets": [{"kind": "wallStyle", "style": "Dış duvar 25", "component": 1}]}}),
                output: None,
            },
            CommandExample {
                title: "KentOS temel malzeme kitaplığından taşyünü ve EPS'i al, aynısı varsa projeninkini koru".into(),
                input: json!({"operation": {"kind": "import", "name": "kentos-temel",
                    "materials": ["tasyunu", "eps"], "onConflict": "keep"}}),
                output: None,
            },
            CommandExample {
                title: "Projenin malzemelerini ofis kitaplığı olarak ver".into(),
                input: json!({"operation": {"kind": "export", "library": "Ofis malzemeleri"}}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_MATERIALS_EDIT)
    }
}

// Oda modülleri (docs/adr/0775), held together by fixtures/commands/v1/cad.modules.edit.json and
// cad.modules.query.json (scripts/fixtures/module_cases.py); several storeys and a repeat's loose objects
// (docs/adr/0796) by cad.modules.edit.storeys.json and cad.modules.query.storeys.json
// (scripts/fixtures/module_storeys_cases.py).
fn cad_modules_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Oda modülü".into(),
        summary: "Bir banyoyu ya da odayı bir kez çizip bağlı örnekler olarak yeniden kullanır; her yazma tek geri alma adımı “Oda modülü”. operation: define (name, id isteğe bağlı, uids: bir ya da birkaç kattaki duvarlar (eğri olanlar da), açıklıklar, mahaller, mahal ayırıcılar, donatılar, kolonlar, merdivenler, rampalar, döşemeler, ölçüler, etiketler ve yazılar; akslara bağlı kolon module_kind; seçimdeki mutfak dizisi bütünüyle alınır ve modülün runs'ında tarif olarak durur, her örnek onu kendi duvarlarına yeniden kurar (aynada yanı ve tek kapakların menteşesi ters), dizinin bir kısmı ya da seçim dışındaki duvara dayanan dizi module_outside; base taban noktası; nesneler yerinde kalır ve ilk örnek olur; açıklığın duvarı, mahalin kaynakları, ölçünün noktaları ya da etiketin nesnesi seçimin dışındaysa module_outside), place (module, at, rotation radyan, mirror kendi y ekseninde aynalı, level hedef kat, phase tadilat durumu, numbering: prefix ve suffix mahal, açıklık numaralarına; örnek içi duvar, mahal kaynağı, ölçü ve etiket bağları örneğin kendi nesnelerine bağlanır), update (module, from: kaynağı veren örnek, instances: güncellenecekler, boş: hepsi; tanımın sürümü bir artar, bağlı örnekler yeni tanımı alır, yerel istisna ve açıklamaların görünüşteki yeri korunur, kilitli katmandaki örnek eski sürümde kalır: module_instance_skipped), except ve restore (uids: örneğin nesneleri; yerel istisna yap, kaynağa döndür), detach (module, instance: örnek modülden ayrılır, nesneler kalır), rename, remove (tanım silinir; örneklerin nesneleri son hâliyle kalır, bağları kopuk: sourceGone). addMembers (module, instance, uids: örnekte çizilen yeni nesneler tanıma katılır; öbür bağlı örneklere kendi matrisleriyle yerleşir), removeMembers (uids: örneğin nesneleri anahtarlarıyla tanımdan çıkar; kendisi sıradan nesne olarak kalır, öbür örneklerdeki karşılıkları silinir, istisna ya da kilitli olanlar serbest kalır: module_member_released; kalan bir üye ona bağlıysa module_member_needed), repeat (from: kaynak kat, modules: süzgeç, to: hedef katlar, her birinde numbering, unit ve örneğe özel satırlar instances: module, instance, numbering, unit; kattaki bağlı örnekler aynı yer, dönüş ve aynayla her hedef kata yerleşir; boş kat module_repeat_empty, zaten yerleşmiş module_repeat_taken; loose: kattaki modülsüz duvar, açıklık, mahal, donatı, ölçü ve etiketler de düz kopya olarak her hedefe gider, birbirlerine ve tekrarlanan örneklerin nesnelerine bağları kopyalara çevrilir, numaraları hedefin numbering'iyle (yoksa katın mahal öneki değişir); kilitli, başka türden, tekrarlanmayan örneğin ya da dışarıya bağlı olan kalır: report.left, module_repeat_left; cevabın copied'ı). Birden çok kattaki nesneler çok katlı modül olur (taban en alçak kat; duvar, mahal ve donatının storey'i taban katının kaç kat üstünde olduğu; katlar kotlarına göre sıralanır); place ve repeat üst katları hedefin üstündeki katlara koyar, yetmeyen kat module_storey_missing; katlı ile katsız nesne birlikte module_levels. place ve repeat'in unit'i bina programının bölümü: örneğin mahalleri o bölümde olur (daire modülü). Elle değişmiş (istisna yapılmamış) örnek nesnesi güncellemede kaynağın değeriyle yazılır ve söylenir: module_drift_overwritten. Plan yazmadan yapılacakları (created, changed, placed, report.updated, skipped, conflicts, changedKeys, addedKeys, removedKeys, released, deleted) gösterir. Tasarım alternatifi kapsam dışıdır."
            .into(),
        aliases: vec!["MODUL".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Banyoyu 1. katta aynalı yerleştir".into(),
                input: json!({"operation": {"kind": "place", "module": "Banyo", "at": {"x": 12, "y": 0},
                    "mirror": true, "level": "kat1", "numbering": {"prefix": "D2-"}}}),
                output: None,
            },
            CommandExample {
                title: "Zemin kattaki daireleri 1. ve 2. kata tekrarla".into(),
                input: json!({"operation": {"kind": "repeat", "from": "zemin", "to": [
                    {"level": "kat1", "numbering": {"prefix": "1-"}},
                    {"level": "kat2", "numbering": {"prefix": "2-"}}]}}),
                output: None,
            },
            CommandExample {
                title: "Zemin katı modülsüz nesneleriyle 1. kata tekrarla".into(),
                input: json!({"operation": {"kind": "repeat", "from": "zemin", "loose": true, "to": [
                    {"level": "kat1", "numbering": {"prefix": "1-"}}]}}),
                output: None,
            },
            CommandExample {
                title: "Birinci örnekten kaynağı güncelle".into(),
                input: json!({"operation": {"kind": "update", "module": "banyo", "from": "banyo-1"}}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_MODULES_EDIT)
    }
}

// Tasarım seçenekleri (docs/adr/0788), held together by fixtures/commands/v1/cad.options.edit.json and
// cad.options.query.json (scripts/fixtures/option_cases.py).
fn cad_options_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tasarım seçeneği".into(),
        summary: "Planın bir parçası için sınırlı alternatifler (mutfak A/B) kurar ve yönetir; her yazma tek geri alma adımı “Tasarım seçeneği”. Çizim, paftalar, metraj ve çizelgeler ana modeli ve her kümenin birincil seçeneğini gösterir; görünüş tarifi (cad.views.edit recipe.options) başka bir seçeneği seçebilir. Aynı kümenin seçenekleri birbirini görmez: duvarları birleşmez, açıklıkları çakışmaz, mahal sınırını ana model ve kendi seçeneğinin duvarlarında bulur. operation: define (name, id ve option isteğe bağlı, uids: hiçbir seçenekte olmayan nesneler; ilk seçenek birincil), copy (set, option, name, primary: seçeneğin nesnelerinin bağımsız kopyası aynı yerde, aralarındaki bağlar kopyalara çevrilir), addMembers (set, option, uids: ana modelden seçeneğe), removeMembers (set, uids: seçenekten ana modele), primary (set, option), accept (set, option yoksa birincil: seçenek ana model olur, öbür seçeneklerin nesneleri silinir, küme kalkar), delete (set, option: birincil olmayan seçenek nesneleriyle silinir), rename (set, option isteğe bağlı, name). Ana modelin bir nesnesi seçeneğin nesnesine ya da bir seçeneğin nesnesi başka bir seçeneğinkine bağlıysa option_leaning. Otomatik birleştirme yoktur. Tadilat durumu seçenek kimliği değildir."
            .into(),
        aliases: vec!["SECENEK".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Mutfağın nesnelerinden seçenek kümesi".into(),
                input: json!({"operation": {"kind": "define", "name": "Mutfak",
                    "uids": ["0192f5a1-7880-7000-8000-000000000005"]}}),
                output: None,
            },
            CommandExample {
                title: "A'nın kopyasından B seçeneği".into(),
                input: json!({"operation": {"kind": "copy", "set": "mutfak", "option": "a", "name": "B"}}),
                output: None,
            },
            CommandExample {
                title: "B'yi kabul et".into(),
                input: json!({"operation": {"kind": "accept", "set": "mutfak", "option": "b"}}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_OPTIONS_EDIT)
    }
}

fn cad_options_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tasarım seçeneklerini oku".into(),
        summary: "Projenin tasarım seçeneği kümelerini okur; çizimi değiştirmez. set ile tek küme; her seçeneğin nesne sayısı, türlere göre sayıları, mahallerinin alanı (çizim biriminin karesi), duvarlarının boyu, silinmiş nesneleri. uid ile nesnenin kümesi ve seçeneği. compare (set, a, b, search, tolerance) iki seçeneği Veri karşılaştır'ın kuralıyla konumdan eşler: aynı sayısı, yalnız b'de (added), yalnız a'da (removed), değişen çiftler, alan ve duvar boyu farkı (b − a), sayısı farklı türler."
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
            title: "Mutfağın A ve B seçeneklerini karşılaştır".into(),
            input: json!({"compare": {"set": "mutfak", "a": "a", "b": "b"}}),
            output: None,
        }],
        ..types::of(crate::CAD_OPTIONS_QUERY)
    }
}

// Kesit çıkar (docs/adr/8042).
fn cad_sections_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kesit çıkar".into(),
        summary: "Bir kesit işaretinin kesitini modelin bildiklerinden 1/50 çizer: işaretin ilk iki noktasından geçen düşey düzlem, bakış işaretin oklarının yönünde. Kesilen (düzlemin iki yanında olan) duvarlar katmanlarıyla, döşemeler katmanlarıyla, kolonlar, kirişler, lentolar ve merdivenler malzeme malzeme tek kesit olarak kalın çizilir ve taranır; ötede görünenler ince çizilir (gizli çizgiler ayıklanır); korkuluklar ince ve taramasız (dikey çubuklu ve camlı korkulukta yalnız küpeşte katıdır, çubuklar ve camın kenarları arkasını gizlemeyen çizgilerdir; dolu korkuluk tam yüksekliğiyle); katların kotları (EK-4 Şekil 4.3), kat yükseklikleri, kesilen akslar, geçilen mahallerin numarası ve adı, ±0,00'da tesviye zemini, başlık (A-A KESİTİ) ve ölçek. Çizim işaretin bloğundadır (MM-XXXX-KESITA; nesneleri EK-4'ün malzeme katmanlarında, taramaları -T'de, görünenler derinliğe göre -1…-4) ve bir kez yerleştirilir. Modelin bilmediği çizilmez ya da yaklaşık çizilir, leftOut'ta listelenir: çatı, tabii zemin, eğri duvar ve merdiven (düz parçalarla), yüksekliği olmayan duvar, lentosuz açıklık ve plaksız merdiven. operation: derive (mark: kesit işaretinin kimliği; at: çizginin sol ucunun ±0,00'ı nereye, yoksa çizimin 5 m sağı), refresh (mark: bloğu modelin şimdiki hâliyle yeniden yazar; her yerleşim güncellenir). Tek geri alma adımı “Kesit çıkar” ya da “Kesiti yeniden çiz”."
            .into(),
        aliases: vec!["KESITCIKAR".into(), "BIMSECTION".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "A-A kesitini çizimin sağına çıkar".into(),
                input: json!({"operation": {"kind": "derive", "mark": "0192f5a1-7880-7000-8000-000000000009"}}),
                output: None,
            },
            CommandExample {
                title: "Kapı değişti: kesiti yeniden çiz".into(),
                input: json!({"operation": {"kind": "refresh", "mark": "0192f5a1-7880-7000-8000-000000000009"}}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_SECTIONS_EDIT)
    }
}

fn cad_sections_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kesitler".into(),
        summary: "Çizimin kesit işaretlerini ve kesitlerinin durumunu okur: güncel (yeniden çizilse aynı), eski (model değişti), çıkarılmadı (işaretin kesiti yok), kaynağı yok (bloğun işareti silinmiş); her birinin adı (A-A kesiti), bloğu ve yerleşim sayısı. mark ile bir işaretin, uid ile bir yerleşimin kesiti.".into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![],
        ..types::of(crate::CAD_SECTIONS_QUERY)
    }
}

// Türetilmiş çizim: oda iç görünüşü (docs/adr/0799), held together by fixtures/commands/v1/cad.elevations.edit.json
// and cad.elevations.query.json (scripts/fixtures/room_elevation_cases.py).
fn cad_elevations_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Oda iç görünüşü".into(),
        summary: "Bir mahalin iç görünüşlerini modelin bildiklerinden türetir: mahalin dış halkalarının her düz yanı (0'dan, parça parça numaralı) odanın içinden bakılarak çizilir; yüzü o yanda olan aynı kattaki duvarlar, yüksekliği (mahalinki, yoksa duvarların en alçağı: duvarın kendisi ya da katın), duvarlardaki açıklıklar denizlik ve lento kotlarıyla, açıklık numaraları, başlık ve iki ölçü. Nesneler İç görünüşler grubunda yeni bir katmanda, katmanın türetim kaydıyla (mahal, yanlar, başlangıç, her nesnenin rolü ve kimliği, çizilenin özeti); tek geri alma adımı “Oda iç görünüşü”. Modelin bilmediği çizilmez, leftOut'ta listelenir: yaylı yan (curvedSide), mahalin boşluğu (hole), odadaki kolon, merdiven, rampa ve blok (column, stair, ramp, fixture), baca (flue), kopuk açıklık (brokenOpening); üst kotu olmayan açıklığın pervazları kesikli (headUnknown). operation: derive (space, sides isteğe bağlı, at: başlangıç, yoksa mahalin kutusunun 3 m sağı; gap: yanların arası, yoksa 1 m; name: katmanın adı), refresh (layer: modelin şimdiki hâliyle yeniden çizer, nesneler rollerine göre aynı kimlikle kalır), release (layer: türetim kaydını kaldırır, çizim kalır). Kesit/görünüş işareti (cad.viewmarks.create) yalnız başvurudur; işaret koymak çizim üretmez."
            .into(),
        aliases: vec!["ICGORUNUS".into(), "INTERIORELEVATION".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Salonun bütün iç görünüşleri".into(),
                input: json!({"operation": {"kind": "derive", "space": "0192f5a1-7880-7000-8000-000000000005"}}),
                output: None,
            },
            CommandExample {
                title: "Yalnız A ve C yanları, çizimin sağında".into(),
                input: json!({"operation": {"kind": "derive", "space": "0192f5a1-7880-7000-8000-000000000005",
                    "sides": [0, 2], "at": {"x": 20.0, "y": 0.0}}}),
                output: None,
            },
            CommandExample {
                title: "Kapı taşındıktan sonra yeniden üret".into(),
                input: json!({"operation": {"kind": "refresh", "layer": "ic-gorunus-1"}}),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ELEVATIONS_EDIT)
    }
}

fn cad_elevations_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "İç görünüşleri oku".into(),
        summary: "Çizimin türetilmiş oda iç görünüşlerini katman ağacının sırasıyla okur; çizimi değiştirmez. Her biri için katmanı, mahali ve adı, istenen yanlar, durum: current (yeniden çizilse aynı ve nesnelerinin hepsi yerinde), stale (model değişti ya da nesnelerinden bazıları silindi), gone (mahali yok); silinmiş nesneler (missing), model değişmemişken elle değiştirilmiş nesneler (edited) ve türetildiği çizim sürümü. layer ile tek katman, uid ile nesnenin üyesi olduğu iç görünüş."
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
            title: "Bütün iç görünüşler ve güncellikleri".into(),
            input: json!({}),
            output: None,
        }],
        ..types::of(crate::CAD_ELEVATIONS_QUERY)
    }
}

fn cad_modules_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Oda modüllerini oku".into(),
        summary: "Projenin oda modüllerini örnekleriyle okur; çizimi değiştirmez. module ile tek modül, uid ile nesnenin hangi modülün hangi örneğinde ve hangi anahtarla olduğu. Her örnek: sürümü, stale (tanımdan eski), nesne sayısı, yerel istisnaları, missing (nesnesi silinmiş anahtarlar), drifted (elle değişmiş, istisna olmayan nesneler), broken (sourceGone), unit (bina programının bölümü), katı, aynalı olup olmadığı; çok katlı modülde storeys (kat sayısı) ve örneğin levels'ı (durduğu katlar, taban önce); uid ile drifted o nesnenin elle değişip değişmediği."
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
            title: "Banyo modülünün örnekleri".into(),
            input: json!({"module": "Banyo"}),
            output: None,
        }],
        ..types::of(crate::CAD_MODULES_QUERY)
    }
}

fn cad_openings_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Açıklıkları oku".into(),
        summary: "Çizimin kapı, pencere ve öbür açıklıklarını tipleri ve genişlikleriyle okur; çizimi değiştirmez. Süzgeçler: uids (seçim kapsamı), type (projenin ya da KentOS'un tipi, kimlik ya da ad: Aynı tiptekileri seç), level (duvarın katı; null katsız), form. Her satır: uid, form, number, type ve typeName, typeVersion (izlediği tipin aldığı sürümü), stale (tipinden eski), overrides (örnek istisnaları), level, host ve sizes: rough kaba boşluk (açıklığın width'i), unit kasa dış eni (kaba boşluk eksi iki yanda montaj boşluğu), leaf kanat eni (kasanın içi), leaves (kanatlar), clear net geçiş (kapı açıkken açık kanadın yüzünden karşı kasaya; açıda kanadın izdüşümü ve kalınlığı düşülür, kalınlık verilmezse 0.04 m), clearFirst (iki kanatlıda yalnız birinci kanat açıkken), sizeBy ve nominal (tipin ölçüsünün adladığı genişlik). types: projenin tipleri, bütün çizimde izleyen, eski sürümde kalan ve istisnalı açıklık sayılarıyla."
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
            title: "Zemin kattaki K01 kapıları".into(),
            input: json!({"type": "K01", "level": "zemin"}),
            output: None,
        }],
        ..types::of(crate::CAD_OPENINGS_QUERY)
    }
}

fn cad_openings_distances() -> CommandDescriptor {
    CommandDescriptor {
        title: "Açıklığın mesafeleri".into(),
        summary: "Kalıcı kimlikleri verilen kapı, pencere ve boşlukların geçici ölçülerini okur: duvar kenarının seçilen yüzünde (face: left, varsayılan, ya da right; yolun yönüne göre) pervazlardan önceki (start) ve sonraki (end) en yakın referansa net mesafe. Referans yüzün köşesi ya da ucu (end), aynı kenardaki başka açıklığın pervazı (opening) ya da yüzü kesen başka duvarın yüzü (wall); from pervazın, to referansın yüzdeki noktası, metre. Yay kenardaki açıklık reddedilir (invalid_opening). Belgeye yazmaz; mesafeyi değiştirmek için cad.openings.edit'in distance işlemi."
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
            title: "Kapının iç yüzdeki mesafeleri".into(),
            input: json!({ "uids": ["0192f5a1-6000-7000-8000-000000000203"], "face": "left" }),
            output: Some(json!({
                "openings": [{
                    "uid": "0192f5a1-6000-7000-8000-000000000203", "edge": 0, "face": "left",
                    "start": { "distance": 1.425, "from": { "x": 1.55, "y": 0.125 }, "to": { "x": 0.125, "y": 0.125 },
                               "reference": { "kind": "end" } },
                    "end": { "distance": 1.5, "from": { "x": 2.45, "y": 0.125 }, "to": { "x": 3.95, "y": 0.125 },
                             "reference": { "kind": "wall", "uid": "0192f5a1-6000-7000-8000-000000000202" } }
                }],
                "revision": "12"
            })),
        }],
        ..types::of(crate::CAD_OPENINGS_DISTANCES)
    }
}

fn cad_arch_audit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Mimari denetim".into(),
        summary: "Çizimin mimari sorunlarını tek listede verir; çizimi değiştirmez. Gruplar (checks; yok: hepsi): walls (birleşmeyen duvarlar wall_join_*, öbür duvara maxGap kala biten uç arch_wall_end_gap, birbirine yakın ama buluşmayan uçlar arch_wall_ends_apart; her kat ayrı), openings (arch_opening_broken, tag_missing_type), spaces (arch_space_broken; alanı minArea'dan küçük arch_space_small; ortalama eni 2·alan/çevre minWidth'ten küçük arch_space_narrow), numbers (tag_duplicate_number), tags (tag_target_gone), dimensions (arch_dimension_set_broken, arch_dimension_broken), grids (aynı katta aynı etiketli ikinci ve sonraki akslar arch_grid_label_duplicate; düzeltmesi üst üste binen ve kolon bağlı olmayan aksı siler cad.entities.delete, öbürünü sıradaki boş etikete adlandırır cad.arch.edit), columns (arch_column_grid_gone), viewmarks (arch_viewmark_target_gone), levels (arch_level_missing: duvar, mahal, kolon, kiriş, merdiven, rampa ya da mahal ayırıcı katsız ya da projede olmayan bir katta; düzeltmesi cad.levels.assign ile level girdisinin katı, yok: zemin kat — kotu 0 olan, yoksa ilk kat; projede olmayan level level_not_found), accessibility (yalnız profile verilince; erisilebilirlik-rampa/1 — TS 9111 özeti — ile rampanın eğimi kot farkının bandını aşarsa ramp_slope_over_profile, 10 m'den uzun eğimli kolu %6'dan dikse ramp_long_run_slope, sahanlığı 1.50 m'den kısaysa ramp_landing_short, dönen rampa 1.50 m'den darsa ramp_turn_narrow; son ikisinin düzeltmesi cad.arch.edit; katalogda olmayan profile invalid_arch_audit). walls'ta minLength'ten (0.05 m) kısa açık duvar arch_wall_short (açıklığı yoksa düzeltmesi siler), aynı kattaki iki düz duvar boyları boyunca üst üste arch_wall_overlap (biri öbürünün aynısıysa sonrakini siler), aynı kattaki iki mahal ayırıcı aynı doğruda üst üste arch_separator_overlap; tags'te yazısı boş etiket tag_empty; stairs'te profil olmadan da merdivenin kendi uyarıları stair_short, stair_long, stair_rise_level (düzeltmesi heightFromLevel); ramps grubu ramp_no_run, ramp_slope_mismatch (düzeltmesi eğimi hesaplanana eşitler); casework grubu arch_casework_broken (düzeltmesi diziyi bırakır cad.casework.edit release). Eşikler metre ve m²: maxGap 0.10, minArea 0.10, minWidth 0.15, minLength 0.05. Her bulgu kalıcı anahtarı (key: kod:kimlikler, uç boşluğunda :start/:end, ikinci benzer #2), iletisi, onarımı (repair), nesneleri (uids), yeri (at) ve açık bir düzeltmesi varsa fix'iyle gelir: label ve step (cad.changeset.apply'ın adımı: command, input); step olduğu gibi çalıştırılır, tek geri alma adımıdır. within: levels (kat kimlikleri, null katsız) ve uids (nesneler) bulguyu nesnelerinden biri o katta ve o nesnelerdense tutar (level_not_found, entity_not_found); kapsam dışı sayısı outside. Projenin istisnaları (cad.arch.exceptions): özeti tutan bulgu exception (exceptions: hide varsayılan saklar ve excepted'te sayar, show listeler, only yalnız istisnalıları listeler), bulgusu değişen istisna lapsed ve exception_lapsed uyarısı, bulgusu artık olmayanların anahtarları stale. regulation (Mevzuat): Planlı Alanlar İmar Yönetmeliği; konut piyesleri 29/1 (oturma odası 3,00 m/12 m², yatak odası 2,50/9, mutfak 1,50/3,30, banyo 1,50/3, tuvalet 1,00/1,20; dar kenar en büyük iç dairenin çapı, alan iç yüzler) paiy_room_area_below, paiy_room_width_below, bölümde eksik piyes paiy_room_missing (29/2: üç ve daha az odada banyo tuvaleti karşılar), hol ve koridorun en dar yeri (iki yanında kendi genişliğinde daire kalan en kısa kesit; L, T ya da hole bağlanan koridorda en büyük daire değil) 1,20 m paiy_corridor_narrow (29/3), adı ya da kullanımı olan mahalin iç yüksekliği bitmiş döşemesinden tavanına (asma tavan, yazılan iç yükseklik, üst döşemenin sıvalı altı; yoksa kattan kata) iskân edilen mahalde 2,60 (28/4), banyo, tuvalet, lavabo, kiler, depo, merdiven altı ve geçitte 2,20 (28/5), garaj, otopark, kazan dairesi ve teknik mahalde 2,20 m (28/6) paiy_inside_height_below (balkon, teras, sığınak, şaft, çatı arası ve asma kattaki mahal okunmaz); bulgu rule alanında maddeyi ve Resmî Gazete'yi taşır. Niteliği daire, mesken ya da konut olmayan bölümün piyesleri okunmaz. Merdiven 31 — ortak merdiven kolu ve ara sahanlığı konut binasında 1,20, konut dışında 1,50, bağımsız bölüm içinde 1,00 m paiy_stair_width_narrow, paiy_stair_landing_short (merdivenin durduğu mahalin bölümünden; hiçbir mahalde değilse dış merdiven, kol ölçülmez), rıht asansörsüz binada 0,16, asansörlüde 0,18 m paiy_stair_riser_high, 2a+b 0,60–0,64, basamak 0,27, döner merdivende dar uçta 0,10 m paiy_stair_step; korkuluk ortak merdivende iki yanda (31/1-ç), öbür merdivende birden çok basamakta ve rampada en az bir (38/1) paiy_railing_missing; rampa eğimi kot farkına göre %8/7/6/5 paiy_ramp_steep (30/12; 2,75 m ve daha geniş rampa taşıt rampasıdır, okunmaz); zemin kattan yukarıda denizliği 0,90 m'den alçak pencere paiy_window_railing (38/1); Işıklık adlı boşluk 1–6 katta 1,50 m ve 4,50 m², 7 ve daha fazlada 2,00 m ve 9 m² paiy_lightwell_small (32/2), Hava bacası 0,60 × 0,60 m paiy_air_shaft_small (32/3); asansör zorunluluğu (34/1) ve asansörün hizmet verdiği katlar (34/8) başvuru gününde (künyenin basvuru_tarihi) yürürlükteki hâlleriyle standart kural paketinin (mimari-mevzuat) Python kurallarıdır, kaçış yolu kapıları (BYKHY 47/2 bykhy_exit_door_swing, 47/3 bykhy_stair_door_rating) ve emsalin 22. madde sınırlarının koşulları da (44/1'e göre zorunlu olmayan kapıcı dairesi emsal harici paiy_caretaker_not_required, 22/1-f'nin koşulu tutmayan kütüphane paiy_library_not_exempt, geleneksel kesme taş yığma binada — settings.arch.structure — zemin dahil 3 kattan çok katlı binanın ya da zemin katta olmayan taşlık, dış sofa ve eyvan paiy_traditional_not_exempt, tutuyorsa bahçeyle bağlantısı okunmadığı için uzman incelemesi, 22/1-m; böyle binada 12,50 cm'den kalın, taşıyıcılığı beyan edilmemiş duvar paiy_masonry_wall_undeclared, taş duvarların kalın kısmının 5/8 ve 20/8-j'ye göre dışarıda sayılamadığı bina ya da başvuru günü paiy_masonry_walls_not_exempt, yerel yönetmelik Sivas ise duvarlar %30'un içinde sayılınca sınırı aşan emsal harici local_masonry_walls_over (Sivas 22/k); sınırları ve taş duvarların 25/12,50 cm'yi aşan kısmını Emsal ve TAKS tablosu sayar) ve merdiven altı da (1,80 m'den alçak boşluğu bir mahale açık merdiven paiy_under_stair_open, 31/6; o yer bağımsız bölüm net alanından düşülür, 4/1-ğ-3) ve yangın kompartımanları da (BYKHY 24: iki mahal arasında açık yer ya da en az EI 60 beyan edilmemiş duvar veya açıklık varsa aynı kompartıman; kazan dairesi, otopark, elektrik, trafo, jeneratör odasının ayrımı kompartıman duvarı değilse bykhy_hazard_room_separation, kompartıman Ek-4'ün kullanım sınıfı alanını aşarsa bykhy_compartment_area_over, EI 60 duvarda yangına dayanıksız açıklık bykhy_compartment_opening; döşeme boşluğu, şaft olmayan boşluk mahal ve merdiven katları aynı kompartımana koyar; 21,50 m'yi aşan konut harici, 30,50 m'yi aşan konut binasında bu yüksekliğin üstündeki katlarda üç kattan çok katı birleştiren kompartıman bykhy_compartment_storeys_over, 24/4; merdiven yuvası ve şaft olmayan katlar arası boşluk atriumdur, duman kontrolü ve 90 m²'den küçükse duman perdesi çizimde okunmaz, uzman incelemesi bykhy_atrium, 24/5) ve kat yüksekliği ile kapılar da (planın plan notundaki bina yüksekliği — ±0,00'dan son katın tavan döşemesinin üstüne — ve kat adedi aşılırsa paiy_building_height_over, paiy_storey_count_over, PAİY 5/11; konut projesinde zemin ve normal katlar 3,60 m, 12.8.2023'ten bodrum hariç üç kata kadar 4,00, paiy_storey_height_over, 28/1-c; konut bölgesinde zemin dahil üç kata kadar geleneksel kesme taş yığma binada 9.10.2021'den 4,50, 28/1-d; kapı yüksekliği 2,10 m paiy_door_height_below, net temiz genişlik bina girişinde 1,50, bağımsız bölüm girişinde 1,00, öbür kapılarda 0,90 m, 13.8.2025'e kadar balkon ve tuvalet kapısında 0,80 paiy_door_width_below, 39/1) ve yapı elemanlarının dayanımı da (BYKHY Ek-3/B, Ek-3/C: korunumlu beyanlı şaftın duvarları REI 120, yangın kesici beyanlı duvar ve döşeme EI 30, taşıyıcı sistemin kolon ve kirişi R, döşemeler REI, dış duvarlar ve kompartıman duvarları EI, korunumlu yangın merdiveni yuvası REI 120, teras döşemesi REI, çatı EI, kullanım sınıfına, yağmurlamaya, bina yüksekliğine ve bodrum derinliğine göre; beyan edilen sınıf yetmezse ya da yoksa kat ve eleman türü başına bykhy_element_resistance, yağmurlamasız konut dışı bina 30,50 m'yi aşarsa bykhy_height_not_permitted) ve şaftlarla asansörler de (yüksek binada tesisat şaftı ve bacanın duvarı en az EI 120, kapağı en az E 90 ve duman sızdırmaz bykhy_shaft_resistance, 25/3; tesisat şaftının kapağı kaçış merdivenine ya da yangın güvenlik holüne açılırsa bykhy_shaft_cover_stair, 41/9; asansör kuyusu en az EI 60 bykhy_elevator_shaft, 62/2; asansör kuyusunda en az 0,1 m² olmak üzere kuyu alanının 0,025 katı kadar havalandırma ve dumandan arındırma bacası ya da basınçlandırma — katlarca tek kuyu, beyanı kuyu mahalinin Baca alanı ve Basınçlandırılır'ından — bykhy_elevator_shaft_vent, asansör kapısı koridor, hol ve benzeri dışında kullanım alanına açılırsa bykhy_elevator_door_room, 62/4, yangın merdiveni yuvasına açılırsa bykhy_elevator_door_stair, 62/6; kat kapısı yapı yüksekliği 51,50 m'den yüksekse E 60, alçaksa E 30 bykhy_elevator_door_resistance, 62/7 ve Ek-3/B 12) ve çatılar da (çatı kaplaması malzemesinin dış yangın sınıfı BROOF değilse bykhy_roof_covering_class, kaplama tahtası ve yalıtımı en az zor alevlenici değilse bykhy_roof_underlay_reaction, 28/2; yüksek binada mertek ve kaplama yanmaz değilse bykhy_roof_noncombustible, 28/3-b; yüksek binada çatının oturduğu döşeme yoksa ya da en az EI 30 değilse bykhy_roof_seat_fire_stop, 28/3-a) ve kaplamalar da (döşeme kaplaması ve mahallerin döşeme kaplaması en az normal, yüksek binada zor alevlenici değilse bykhy_floor_covering_reaction, 26/2; tavan kaplaması, asma tavan ve mahallerin tavan kaplaması en az zor alevlenici değilse bykhy_ceiling_reaction, 26/4; mahallerin duvar kaplaması en az normal, yüksek binada ve 100 kişiyi aşan sinema, tiyatro, konferans ve düğün salonunda zor alevlenici değilse bykhy_wall_lining_reaction, 20/3; mahal kaplamasının malzemesi aynı adlı proje malzemesidir) ve bitişik duvarlar da (vaziyet planının bitişik — komşu binaya — kenarı boyunca, ayrık nizamda değil: duvarda pencere ve kapı paiy_party_wall_opening, PAİY 39/4; duvar en az EI 90, taşıyıcı beyanlıysa REI 90 değilse bykhy_party_fire_wall, BYKHY 25/1; yangın duvarında boşluk, en az E 45 olmayan kapı ve pencere, kendiliğinden kapanma ve duman sızdırmazlığı yazılmamış kapı bykhy_party_wall_opening, 25/2) ve kullanım sınıfına özel kaçış hükümleri de (binanın kullanımı bina programından, yoksa mahal adlarından: sağlık yapısında 15 kişiyi aşan hasta yatak odasının 2 kapısı bykhy_patient_room_doors, 49/1-a; otelde yatak odası ile iç koridor arasındaki duvar en az 60 dakika bykhy_hotel_room_wall ve ikiden çok katlı otelde her katta 2 çıkış bykhy_hotel_storey_exits, yatak sayısı çizimde olmadığından yapı yüksekliği 15,50 m'nin altındaysa eksik veri, 50/1-a; iç koridora açılan kapı en az 30 dakika ve kendiliğinden kapanır bykhy_hotel_room_door, 50/1-b; otel, motel ve pansiyonda odanın en uzak noktasından kapısına yürüyüş 15 m'yi aşan tek kapılı oda, tamamı yağmurlamalı otelde 20 m'yi aşan oda bykhy_hotel_room_distance, 50/3; fabrika, imalathane, mağaza, dükkân, depo, büro ve ayakta tedavi merkezinde zemin üstü her katta 2 bağımsız kaçış merdiveni, tek merdivende yapı yüksekliği 21,50 m ya da katın kişisi 50 tutmazsa kaldı, tutarsa kaçış uzaklıkları, yanmaz ürünler ve kullanılan maddeler uzman incelemesi bykhy_single_stair, 52) ve yağmurlama zorunluluğu da (proje yağmurlamayı beyan etmemişse settings.arch.sprinklers: 30,50 m'yi aşan konut harici ve karma bina, 51,50 m'yi geçen konut, alanlarının toplamı 600 m²'yi aşan kapalı otopark, 100 odayı aşan katlı konaklama yapısı — odası 100'ü geçmeyende yatak sayısı çizimde olmadığından eksik veri —, 21,50 m'yi aşan yataklı tesis, 2000 m²'yi aşan katlı mağaza, alışveriş, ticaret ve eğlence yeri, 1000 m²'yi aşan parlayıcı madde yapısı — uzman incelemesi —; alanlar mahallerin dış konturuyla bykhy_sprinklers_required, BYKHY 96/2) ve sağlık yapıları da (hastanenin ve bakımevinin 300 m²'yi aşan yatılan katı tek yangın kompartımanıysa kaldı, iki ya da daha çok kompartımanda büyüklükleri uzman incelemesi bykhy_patient_floor_compartments, 49/1-b; hastanede adı Koridor olan mahalin en dar yeri — iki yanında kendi genişliğinde daire kalan en kısa kesit — 2,00 m'den azsa bykhy_hospital_corridor, 49/2) ve kazan dairesi de (komşu mahallerle ayrımın duvarı ve penceresi en az EI 120, duvarsız yer ve eşiksiz boşluk yok bykhy_boiler_room_separation, 54/2; kapısı merdivene ya da hol ve koridor olmayan mahale açılırsa kaldı, dışarı açılırsa uzman incelemesi bykhy_boiler_room_door, 54/4; net alanı 100 m²'yi aşanda iki çıkış kapısı, aşmayan tek kapılıda ısıl kapasite çizimde olmadığından uzman incelemesi bykhy_boiler_room_exits, kapıları en az 90 dakika, duman sızdırmaz ve kendiliğinden kapanır bykhy_boiler_room_door_rating, 54/5; yakıt deposu ile kazan dairesi arasında en az EI 120 bykhy_fuel_store_separation, 56/1): MCP ve Python'da regulation grubu bütün çizim için istenince bulguları listededir (paiy_elevator_missing, paiy_elevator_not_serving, yerel yönetmelikle çelişkide regulation_conflict; başvuru tarihi yok ya da okunamıyor ve sonuç ona göre değişiyorsa state: missingData ile regulation_date_needed; metni kural setinde olmayan gün ya da yalnız teknik hacimli bodrum state: expertReview) ve her maddenin hâli ve sonucu ruleSet'tedir (passed, failed, missingData, expertReview, outOfScope); kural çalışmazsa regulation_rule_unavailable uyarısı. Asansör adlı mahalin net ölçüsü kabinden (1,20 m, 1,80 m²) küçük ya da kitaplığın Asansör bloğunun kabini bundan, kapısı 0,90 m'den küçük paiy_elevator_small (kuyu net ölçüsüyle, içindeki blok kabin ve kapısıyla ölçülür; bloğun düzeltmesi parametreleri, cad.blocks.parameters), asansör kapısının açıldığı sahanlık sürme kapıda 1,20, kanatlıda 1,50 m'den dar paiy_elevator_landing_narrow (34/2); duvarı olan çizimde Kesit çıkar'ın çıkardığı kesit ikiden azsa paiy_sections_missing, çıkarılmış kesitlerin hiçbirinin çizgisi ortak merdivenin kollarını ya da sahanlığını kesmiyorsa paiy_section_stair_missing (57/2-a-6); binanın dış çizgisinin (katıların birleşimi) kuzey okuna göre sekiz yönden en uzunun beşte birinden ve 2 m'den uzun her cephesine bakan, Görünüş çıkar'ın çıkardığı bir görünüş yoksa paiy_elevations_missing (57/2-a-6: yeteri sayıda görünüş; Mimarlar Odası: bütün görünüşler çizilir). Çatılar: mahya saçak seviyesinden (son kat tavan döşemesinin üstü, çatının kot farkı dahil) 5,00 m'yi aşarsa paiy_ridge_high (40/4; Sivas 40/5-g 4,00 m), binadan çizilen çatının saçağı 1,00 m'den genişse paiy_eaves_wide (42/1), hava bacası çatı örtüsünü 0,60 m'den çok aşarsa paiy_roof_vent_high (40/5; düzeltmesi 0,60 m), duman bacası mahyanın 0,80 m üstüne çıkmazsa bykhy_chimney_low (BYKHY 58/2; düzeltmesi 0,80 m); yerel yönetmelik Sivas ise eğim %40'ı aşarsa local_roof_slope_steep (40/5-g; düzeltmesi dik kenarları %40'a indirir), eğimli çatıda kar siperliği yoksa local_snow_guard_missing (42/5; düzeltmesi saçaktan 30 cm), çatı penceresi 1,20 × 1,50 m'den büyükse local_roof_window_large, bina cephe hattına 1 m'den ya da başka bir pencereye çatının üstünde 2 m'den yakınsa local_roof_window_close (40/5-e). Korkuluklar: döşemesinden 1,10 m'den alçak korkuluk paiy_railing_low (38/1; düzeltmesi 1,10 m), dikey çubuklarının arası 0,10 m'den geniş korkuluk paiy_railing_gap (38/4; düzeltmesi 0,10 m), döşeme boşluğunun (galeri boşluğu) duvarsız ve alt kattan gelen merdivenin çıkışı dışındaki kenarlarının ya da kenarı olmayan balkonun, terasın serbest kenarlarının 0,10 m ve daha uzunu katının korkuluklarınca tutulmuyorsa paiy_railing_missing (38/1; balkonda ve terasta düzeltmesi döşemeye korkuluk kenarı, cad.slabs.edit; boşlukta Korkuluk aracının Boşluktan'ı). Asansör: kitaplığın Asansör bloğu asansördür (34/1, rıht 0,18 m); ±0,00'dan sayılan 10 ve daha fazla katlı binada en az bir asansörün kabini 1,20 m dar kenarlı ve 2,52 m², kapısı 1,10 m değilse paiy_elevator_stretcher (34/5; düzeltmesi en büyük kabini sedye ölçüsüne getirir). Otopark yerleri: kitaplığın Otopark yeri blokları çizimin park yerleridir (Otopark hesabı onları sayar; yoksa mahal alanı ÷ 20 m²); kısa kenarı 2,40 m'den (engellide 3,50, kamyonette 3,00) ya da uzun kenarı 4,90 m'den (kamyonette 6,00) küçükse parking_space_small (5/1-h-8, 9; düzeltmesi bloğun En ve Boy'u), Otopark ya da Garaj adlı mahaldeki yer sayısı net alanı ÷ 20 m²'yi aşarsa parking_area_short (4/1-ç), umumi binada (konutsuz, büro ya da dükkân bölümlü) her 20 yerde 1 ve en az 1 engelli yeri yoksa parking_disabled_short (4/1-ı), zorunlu otopark 20 ve üstündeyse %5'i ve en az 1 şarjlı yer yoksa parking_charging_short (5/1-j; düzeltmesi bir binek yerini Şarjlı yapar). Dijital Proje Yönetmeliği'nin (RG 5.8.2026/33331) bulguları, EK-9 model kalite kontrol formununkiler de, bu komutun değildir: standart kural paketinin (dijital-proje) Python kuralları onları çizimin ve cad.arch.ifc'nin yazacağı dosyanın olgularından verir. Projenin yerel imar yönetmeliği (settings.arch.localRules: sivas) varsa değerleri PAİY'nin üstüne okunur (PAİY 69/3): sıkı olan bağlar ve iletide öbürü de yazılır (Sivas ortak merdiven ve ara sahanlık 1,30 m, 3 katta asansör, konutta kat yüksekliği 3,60 m); ölçü yerel yönetmeliğe uyup PAİY'ye uymuyorsa regulation_conflict (Sivas hava bacası 0,30 m ve 0,36 m², 13.8.2025'ten sonraki başvuruda tuvalet ve balkon kapısı 0,80 m; rule iki maddeyi taşır). Merdiven ve rampa bulgularının düzeltmesi cad.arch.edit (genişlik, sahanlık, iki yana korkuluk). Yangın (Binaların Yangından Korunması Hakkında Yönetmelik): kaçış yolu mahallerin net içinden, kapı ve boşluklardan, mahal ayırıcılardan yürünür; en uzak nokta duvardan 0,40 m içeride (32/6), köşeler de 0,40 m'den dönülür; kat çıkışı Merdiven adlı mahal, açık merdivenin ayağı (üst katta başı) ya da ±0,00 ve altında dışarı açılan kapı; bir bölümün yolu başka bölümün mahallerinden geçmez (33/6-b). Konut olmayan mahalde tek çıkışta bütün yol, iki çıkışta tek yönlü kısım ve bütün yol Ek-5/B'yi aşarsa bykhy_escape_distance_over (büro 15/45 m, yağmurlamada 30/75 …), koridorun çıkmaz kısmı 15 m (yağmurlamada 20, 4/i); konutta daire içi 20 m (yağmurlamada 30, 48/2) ve daire kapısından kat çıkışına Ek-5/B apartman (48/4) — bodrum dahil 4 kata kadar konutta ve tek evde aranmaz (48/1); çıkışa ulaşmayan mahal bykhy_escape_no_route; kişi yükü Ek-5/A (salon sıraları net, öbürleri eksen alanıyla) ile katın toplam çıkış eni kişi ÷ birim genişlik kişisi × 0,50 m ve 50/501/2001 kişide her kaçış yolu 1,00/1,50/2,00 m bykhy_exit_width_below (33/1; yüksek binada merdiven 1,20 m, 33/2), 50 kişiyi aşan mahalde 2, katta 500'ü aşanda 3, 1000'i aşanda 4 çıkış bykhy_exit_count_below (39/2), kaçış yolu olan koridorun en dar yeri 1,10 m (yüksek binada 1,20) bykhy_corridor_narrow, konutta yapı yüksekliği 21,50/30,50/51,50 m'yi aşınca en az 2 kaçış merdiveni bykhy_stair_count_below (48/5). settings.arch.sprinklers yağmurlamalı sınırları okutur. Korunumluluk, yangın dayanımı ve güvenlik holü çizimden okunmaz; bulguda yazılır. Otopark ve Sığınak Yönetmelikleri — bölümlerin Ek-1 ihtiyacından (konutta BB brüt alanına göre 3/2/1 daireye 1, 180 m² üstü daireye 2; dükkân, mağaza, banka 50 m²'ye 1, bölüm başına en az 1; büro 50 m²'ye 1; toplam bir üste) Otopark ya da Garaj adlı mahallerin net alanı ÷ 20 m² (otopark yeri blokları çizildiyse onların sayısı) az ise parking_short; konutta oda sayısından (1 oda 2, 2 oda 3, 3 ve daha fazla 4 kişi), öbür bölümlerde brüt alan ÷ 20'den kişi başına 1 m² net, Sığınak adlı mahallerin alanı az ise shelter_short (7/a–c muafiyetlerinde aranmaz), 100 m²'yi aşan sığınakta 2 çıkış shelter_exit_count (8/c), iç yükseklik 2,40 m shelter_height_low (8/a). regulation, doors ve fixtures gibi yalnız adıyla istenince çalışır. Bulgu yokluğu ruhsat ya da standart uygunluğu değildir."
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
            title: "Duvarlar: öbür duvara 4 cm kala biten uç".into(),
            input: json!({ "checks": ["walls"] }),
            output: Some(json!({
                "findings": [{
                    "key": "arch_wall_end_gap:0192f5a1-7030-7000-8000-000000000003,0192f5a1-7030-7000-8000-000000000002:end",
                    "check": "walls", "code": "arch_wall_end_gap",
                    "message": "Duvarın bitiş ucuyla öbür duvar arasında 0.040 m boşluk var; birleşmiyor.",
                    "repair": "Ucu öbür duvara uzatın; mahal ancak duvarlar birleşince kapanır.",
                    "uids": ["0192f5a1-7030-7000-8000-000000000003", "0192f5a1-7030-7000-8000-000000000002"],
                    "at": { "x": 5.0, "y": 4.14 },
                    "fix": {
                        "label": "Bitiş ucunu öbür duvara uzat",
                        "step": {
                            "command": "cad.walls.edit",
                            "input": {
                                "uids": ["0192f5a1-7030-7000-8000-000000000003"],
                                "operation": { "kind": "extend", "to": "0192f5a1-7030-7000-8000-000000000002", "end": "end" }
                            }
                        }
                    }
                }],
                "outside": 0,
                "excepted": 0,
                "revision": "7"
            })),
        }],
        ..types::of(crate::CAD_ARCH_AUDIT)
    }
}

// İstisna (docs/adr/0732 §3), held together by fixtures/commands/v1/cad.arch.exceptions.json.
fn cad_arch_exceptions() -> CommandDescriptor {
    CommandDescriptor {
        title: "Denetim istisnası".into(),
        summary: "Mimari denetimin bulgularını bilerek bırakılmış sayar ya da işareti kaldırır; tek geri alma adımı. operation: mark (İstisna yap: keys cad.arch.audit'in verdiği anahtarlar, note isteğe bağlı not; istisna bulgunun o anki kodu, nesneleri, iletisi ve yerinin özetine bağlanır, bulgu değişince düşer), unmark (İstisnayı kaldır: keys istisnaların anahtarları), prune (İstisnaları temizle: bulgusu artık olmayanlar). audit bulguları bulan denetimin girdisidir (yok: bütün gruplar, varsayılan eşikler, profilsiz); within ve exceptions okunmaz. İstisnalar projenin ayarıdır (arch.auditExceptions, KCAD 130). Retler: invalid_input (anahtar yok ya da yineleniyor, not 1000 karakterden uzun), denetimin retleri audit. yoluyla, finding_not_found (keys[i]: bulgu ya da istisna yok). Zaten öyle olanlar değişmez, değişen yoksa adım yazılmaz. Çıktı değişen anahtarlar (changed), istisna sayısı ve revizyon. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Bilerek kısa bırakılan duvar parçası istisna".into(),
                input: json!({
                    "operation": "mark",
                    "keys": ["arch_wall_short:0192f5a1-7030-7000-8000-000000000009"],
                    "note": "Pencere ayağı; bilerek kısa."
                }),
                output: Some(json!({
                    "changed": ["arch_wall_short:0192f5a1-7030-7000-8000-000000000009"],
                    "exceptions": 1,
                    "revision": "8"
                })),
            },
            CommandExample {
                title: "Bulgusu kalmayan istisnaları temizle".into(),
                input: json!({ "operation": "prune" }),
                output: Some(json!({ "changed": [], "exceptions": 1, "revision": "8" })),
            },
        ],
        ..types::of(crate::CAD_ARCH_EXCEPTIONS)
    }
}

// Bina programı (docs/adr/0773), held together by fixtures/commands/v1/cad.program.edit.json.
fn cad_program_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bina programı".into(),
        summary: "Bina programını ve bölümlerine verilen mahalleri yazar; tek geri alma adımı “Bina programı”, hepsi ya da hiçbiri. program (verilmezse olduğu gibi): buildings (bina ve kanatları: kimlik, ad, levels: kapladıkları katların kimlikleri, kanadınki binasınınkilerden; binanın code: EK-2 §2.3 bina kodu, iki büyük harf ya da rakam, her binada ayrı, “00” yalnız tek binalı projede; usage: kullanım türü; zero: ±0.00'ı, projenin ±0.00'ına göre metre; zone ve structure: kendi bölgesi ve taşıyıcı sistemi, projeninkinin yerine; planNotes: durduğu alanın plan notları — kademe hattı —, cad.settings.set'in arch.planNotes'uyla aynı konular ve sınırlar, yazdığı konu projenin aynı konudaki notunun yerine geçer, yazmadıkları projeninkidir; Denetim'in mevzuat kuralları binanın katlarını, çatılarını ve çıkmalarını onlarla okur), shared (birden çok binanın kapladığı kat — ortak bodrum — ve alanının bir kez sayıldığı bina: level, building), units (bağımsız bölüm, ortak alan ya da dış alan: kimlik, numara, ad, kind unit/common/outdoor, bina, kanat, recordedArea kayıtlı alan m²: ölçümle hiç yazılmaz, shareWeight: ağırlığa göre paylaştırmada bölümün pay ağırlığı, ondalık metin), shareRule (ortak alanların bağımsız bölümlere paylaştırılması: equal eşit, net net alana göre, weight ağırlığa göre; kural kentos.share/1), briefs (kullanıma göre tasarım hedefi: areaMin, areaMax m², minWidth net en, minPassage kapılar arası net geçiş, adjacent komşu kullanımlar, reach kapı ya da açık geçişle ulaşılacak kullanımlar, outdoor balkon gibi dış mahal; yasal sınır değildir), clearances (blok adına donatının önündeki kullanım alanı: width, depth m), version (hedeflerin adı ve sürümü, bulgularda yazılır). Kat ile bölüm arasında zorunlu bire bir bağ yoktur: bölümün katları mahallerinden okunur (dubleks iki kat). assign: uids mahalleri unit bölümüne verir (null bölümden çıkarır). Kaldırılan bölümde hâlâ mahal kalırsa unit_in_use (uids); kaldırılan bina ya da kanat hâlâ bölümlerde yazılıysa building_in_use (bölümlerin numaraları iletide). Retler: nothing_to_set, building_in_use, invalid_program (programın yolu), level_not_found (binanın ya da kanadın katı projede yok), no_entities, invalid_uid, entity_not_found, not_a_space, unit_not_found, unit_in_use, layer_locked. Çıktı yazılan program, bölümü değişen mahaller (assigned) ve revizyon. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
            title: "İki daire, ortak koridor ve yatak odasının hedefi".into(),
            input: json!({
                "program": {
                    "units": [
                        { "id": "d1", "number": "1", "name": "Daire 1" },
                        { "id": "d2", "number": "2", "name": "Daire 2" },
                        { "id": "ortak", "number": "O", "name": "Ortak alan", "kind": "common" }
                    ],
                    "briefs": [
                        { "usage": "Yatak odası", "areaMin": 12.0, "areaMax": 16.0, "minWidth": 2.8, "reach": ["Koridor"] },
                        { "usage": "Koridor", "minPassage": 1.2 }
                    ],
                    "version": "Ofis konut hedefleri 2026-1"
                },
                "assign": [{ "uids": ["01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e61"], "unit": "d1" }]
            }),
            output: None,
        }],
        ..types::of(crate::CAD_PROGRAM_EDIT)
    }
}

// Programı denetle (docs/adr/0773), held together by fixtures/commands/v1/cad.program.check.json.
fn cad_program_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bina programını denetle".into(),
        summary: "Bina programını çizimle karşılaştırır (salt okunur). units: bölümlerin toplamları, her mahal bir kez: rooms (odalar), outdoor (hedefi outdoor olan balkon, teras), voids (şaft), methods (alanın alındığı yöntemler: net iç yüzler, duvar ekseni, brüt dış yüzler; birden çok ise karışık), levels (mahallerinin katları), recordedArea ve recordedDifference (kayıtlı alan yalnız okunur). totals: units, unitOutdoor, common, outdoor, voids, unassigned, all (boşluklar dışı hepsi; ortak alan bölüme girmez). spaces: mahal başına area (kendi yöntemiyle), width (içindeki en büyük dairenin çapı, net en), doors (kapılar ve başka mahale açık geçişler: ayırıcı), passage ve passageAt (hedefi minPassage olan mahalde kapılar arası en geniş geçiş ve en dar yeri), targetMin, targetMax, targetDifference (aralığın altı eksi, üstü artı, içi 0), passageDifference, adjacent ve reach (istenen kullanımlar ve onları karşılayan mahaller). findings: Mimari denetim'in program grubu: program_unit_missing (Düzelt: bölümden çıkar), program_area_below, program_area_above, program_width_narrow, program_passage_narrow, program_adjacent_missing, program_reach_missing, program_no_door, program_fixture_clearance; ileti ölçülen değeri, farkı ve kuralın sürümünü (kentos.program/1 · hedeflerin sürümü) yazar; hedefler yasal sınır değildir. findings false ise yalnız sayılar (geçiş taraması yapılmaz). units ve levels süzer. shares (programın shareRule'u varsa): kentos.share/1 kuralı: her ortak alan kendi havuzudur, kapsamı kanadı, yoksa binası, yoksa bütün program; odaları (şaft ve dış mahal dışı) 0,01 m² adıma, tam ikili değeri yarıda çifte yuvarlanır; kapsamdaki bağımsız bölümlere ağırlıklarıyla (eşit 1, net alan adımda, pay ağırlığı tam ondalık) T·w/W tam payı, tabanı ve kalan adımlar en büyük artıklara (eşitlikte programdaki sıra); paylar havuzun alanına tam eşittir. pools: havuzun alanı, bölüm payları (weight, share, exact: m² kesri), unshared (neden); net, shared, unshared, gross toplamları ondalık metin. Bölüm satırının share'i: net, share, gross (süzgeç ne olursa olsun bütün mahalleriyle). Paylaştırılamayan havuz share_unshared uyarısı. program_level_outside: mahal bölümünün binasının ya da kanadının katlarında değil. Uzun iş olarak çalışabilir: ilerlemesini söyler, durdurulunca cancelled. Retler: unit_not_found, level_not_found."
            .into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bütün program, bulgularıyla".into(),
            input: json!({}),
            output: None,
        }],
        ..types::of(crate::CAD_PROGRAM_CHECK)
    }
}

// Parselin plan kararları (docs/adr/8072 §5), held together by fixtures/commands/v1/cad.zoning.parcel.json.
fn cad_zoning_parcel() -> CommandDescriptor {
    CommandDescriptor {
        title: "Parselin plan kararları".into(),
        summary: "Binanın parseline düşen imar planı kararlarını çizimdeki imar-plani profilinin katmanlarından (belediyenin CBS'i) okur; çizimi değiştirmez, imar durumunu yazmaz: bir kesişim tek başına hukuki karar değildir. parcel parselin kalıcı kimliği (kapalı çizgi ya da alan; yoksa vaziyet planınınki, o da yoksa parcel_missing; çizimde yoksa entity_not_found; kapalı değilse not_a_parcel); tolerance sınır boyunca sayılmayan şeridin genişliği (m, yok: 0,01; sonlu ve en az 1e-6, değilse invalid_input). Her karar alanının parselle ortak parçaları ortalama genişliği 2A/P toleransı geçince sayılır: share (m²), değerleri yazıldığı gibi (Kullanim, Nizam, TAKS, KAKS, KatAdedi, Hmax, OnCekme, YanCekme, ArkaCekme, Belirtilmeyen), planı (Plan alanının PlanKimlik'i: kimlik, ad, seviye, durum, sürüm, OnayTarihi, Dayanak) ve plan notları (PlanNotlari'nın numaraları, sonra planın genel notları). uncovered hiçbir kararın altında kalmayan alan; conflicts aynı parça üstünde farklı yazan iki karar (alan, iki kararın kimliği ve değeri; sayılar sayı olarak karşılaştırılır), ikisi de söylenir, biri seçilmez; against imar durumunun emsali ya da TAKS'ı plan kararından farklıysa ikisi. notes: karar katmanı yok, birden çok karar (kademe hattı, PAİY 4/1-mm), yürürlükte olmayan ya da onay tarihi olmayan plan, çizilmemiş plan notu, cümle cümle.".into(),
        aliases: vec![],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        permissions: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Vaziyet planının parseli".into(),
            input: json!({}),
            output: None,
        }],
        ..types::of(crate::CAD_ZONING_PARCEL)
    }
}

// Kontrol formunun cevapları (docs/adr/8077), held together by fixtures/commands/v1/cad.form.answer.json.
fn cad_form_answer() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kontrol formunun cevapları".into(),
        summary: "Model kalite kontrol formunun (Dijital Proje Yön. EK-9 Tablo 9.1) KentOS'un dosyadan cevaplamadığı sorularına müellifin cevabını çizimde tutar (settings.arch.formAnswers): basılan form ve BIM ruhsat paketinin yayını onu okur. answers her biri bir soru: no (1–21), yes (true Evet, false Hayır; null cevabı, notu ve dayanağı kaldırır), note (verilmezse var olan kalır, boş metin kaldırır; en çok 300 karakter, satır sonu yok) ve basis (cevabın dayandığı kanıt: sorunun o anki KentOS notu, yayının rows[].basis'i; verilmezse var olan kalır; en çok 600 karakter, tek satır). Dayanağı söylenen cevabın kanıtı sonra değişirse cevap eskir: soru yeniden müellife kalır, yayın digital_form_answer_stale ile durur. Değişiklik yoksa nothing_to_set; 1–21 dışında numara, iki kez verilen soru, null ile not ya da dayanak, uzun ya da denetim karakterli not ya da dayanak invalid_input. Komut cevabı tutar; hangi sorunun onu aldığı formun kuralıdır (standart paketin): KentOS'un dosyadan cevapladığı soruya verilen cevap tutulur, okunmaz. Tek geri alma adımı “Kontrol formunun cevapları”; çizimin geometrisi değişmez. Çıktı çizimin bütün cevapları soru sırasıyla ve sürüm. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Dosya boyutu Evet, notuyla; emsal hesabı Evet".into(),
                input: json!({
                    "answers": [
                        { "no": 1, "yes": true, "note": "Bakanlığın sınırı yayımlanmadı" },
                        { "no": 10, "yes": true }
                    ]
                }),
                output: None,
            },
            CommandExample {
                title: "Emsal hesabının cevabını kaldır".into(),
                input: json!({ "answers": [{ "no": 10, "yes": null }] }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_FORM_ANSWER)
    }
}

// Teslim kaydı (docs/adr/8099), held together by fixtures/commands/v1/cad.delivery.edit.json.
fn cad_delivery_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Teslim kaydı".into(),
        summary: "Projenin hangi paketinin hangi kuruma, ne zaman, hangi yoldan teslim edildiğini ve ne cevap geldiğini çizimde tutar (settings.arch.deliveries; e-PYS Yönetmeliği 4–5). change tek değişikliktir: add (revision EK-2'nin üç rakamlı revizyon numarası, 000 revizyonsuz; package { manifest yayının yayin.json'unun SHA-256'sı, 64 küçük onaltılık rakam; files dosya sayısı; path yayın klasörü; source çizimin yayımlandığı sürüm }; to kurum; channel epys, authority idarenin yazılımı, paper basılı, other; at gün YYYY-AA-GG; by yayımlayan; receipt makbuz numarası; id verilmezse üretilir, numara en büyüğün bir fazlası), respond (id; outcome accepted kabul ya da returned iade; at cevabın günü, teslimden önce olamaz; reason gerekçe, iadede zorunlu, en çok 4000 karakter; notes gerekçeleri nesnelere bağlayan inceleme notlarının kimlikleri, cad.review.notes.edit ile eklenir; receipt; var olan cevabın yerini alır) ya da remove (id; inceleme notları kalır). Kimlik UUID değilse invalid_uid, yoksa delivery_not_found, eklenen kimlik varsa duplicate_delivery, cevabın notu çizimde yoksa review_note_not_found, kaydın denetimi tutmazsa invalid_delivery (alanın yoluyla), 1000 kayıt aşılırsa too_many_deliveries. Tek geri alma adımı “Teslim kaydı”; çizimin geometrisi değişmez. Çıktı değişen kaydın kimliği ve numarası, çizimin bütün kayıtları ve sürüm. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "İlk paket e-PYS'ye".into(),
                input: json!({
                    "change": {
                        "kind": "add",
                        "revision": "000",
                        "package": { "manifest": "3f0a5c1e9b7d2846a1c0e5f3b8d9274c6e1f0a3b5c7d9e2f4a6b8c0d1e3f5a7b", "files": 14 },
                        "to": "Sivas Belediyesi İmar ve Şehircilik Müdürlüğü",
                        "channel": "epys",
                        "at": "2026-11-17"
                    }
                }),
                output: None,
            },
            CommandExample {
                title: "İade, gerekçesi iki nesneye bağlı notla".into(),
                input: json!({
                    "change": {
                        "kind": "respond",
                        "id": "00000000-0000-4000-8000-000000000001",
                        "outcome": "returned",
                        "at": "2026-11-24",
                        "reason": "Kat yüksekliği planın notunu aşıyor.",
                        "notes": ["00000000-0000-4000-8000-0000000000aa"]
                    }
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_DELIVERY_EDIT)
    }
}

// Altlık model (docs/adr/8101), held together by fixtures/commands/v1/cad.underlay.edit.json.
fn cad_underlay_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Altlık model".into(),
        summary: "Başka bir disiplinin IFC modelini (IFC 4.3, IFC4, IFC2x3) çizimin altında salt okunur gösterilecek altlık olarak tutar (settings.arch.underlays); model çizime kopyalanmaz, gövdeleri her gösterilişte dosyadan okunur. change tek değişikliktir: add (file dosyanın mutlak yolu; dosya okunur, SHA-256'sı, boyu ve şeması yazılır; name listedeki ad, yoksa dosyanın adı; discipline ve revision kullanıcının verdiği disiplin ve revizyon; placement map dosyanın harita dönüşümüyle projenin sistemine, varsayılan, ya da origin başlangıç noktasına, dosyanın metreleri çizimin metreleri; id verilmezse üretilir), set (id; name, discipline, revision, boş metin kaldırır; placement, verilince dosya yeniden okunup yerleştirilir; shown gösterilir mi; en az biri, yoksa nothing_to_set), reload (id; dosya değiştiyse yeniden okunur, file verilirse yeni yeri; yerleşim yeniden denetlenir) ya da remove (id; dosya yerinde kalır). Yerleştirme sessiz dönüşüm yapmaz: dosyanın sistemi projeninkinden başkaysa, dosyada harita dönüşümü yoksa, projenin sistemi ya da ±0,00 kotu yoksa, yükseklik datumları farklıysa ya da dönüşümün ölçeği dosyanın birimiyle uyuşmuyorsa model_underlay_not_placed nedeniyle döner; başlangıç noktasına yerleştirme yalnız açıkça istenince. Kimlik UUID değilse invalid_uid, yoksa model_underlay_not_found, eklenen kimlik varsa duplicate_model_underlay, yol mutlak değilse invalid_file_path, dosya yoksa file_not_found, IFC olarak okunmazsa model_underlay_unreadable, kaydın denetimi tutmazsa invalid_model_underlay (alanın yoluyla), 50 altlık aşılırsa too_many_model_underlays. Tek geri alma adımı “Altlık model”; çizimin nesneleri değişmez. Çıktı değişen altlığın kimliği, çizimin bütün altlıkları ve sürüm. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Statik modeli altlık olarak ekle".into(),
                input: json!({
                    "change": {
                        "kind": "add",
                        "file": "/projeler/konut/statik.ifc",
                        "discipline": "Statik",
                        "revision": "R2"
                    }
                }),
                output: None,
            },
            CommandExample {
                title: "Harita dönüşümü olmayan modeli başlangıç noktasına yerleştir".into(),
                input: json!({
                    "change": { "kind": "add", "file": "/projeler/konut/mekanik.ifc", "placement": "origin" }
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_UNDERLAY_EDIT)
    }
}

// Altlık modeli denetle (docs/adr/8102), held together by fixtures/commands/v1/cad.underlay.check.json.
fn cad_underlay_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Altlık modeli denetle".into(),
        summary: "Bir altlık modeli (statik, tesisat) çizimin kendi modeliyle karşılaştırır; okur, yazmaz. Önce dosyanın çizimin andığı revizyon olduğu (SHA-256'sı) ve yerleştirildiği denetlenir: başka koordinat sistemi ya da yükseklik datumu geometriye bakılmadan model_underlay_not_placed ile durdurur. levels: projenin katları ve dosyanın katları (Elevation, çizimin kotlarında) kota göre en yakını önce eşlenir; fark dosyanınki eksi projeninki, eşsizler ayrı. axes: akslar etiketleriyle; dosyanınkinin projeninkine uzaklığı (m) ve aralarındaki dönme (°), yalnız birinde olan. matched: aynı sınıftan, kutuları tolerans içinde aynı yerde duran eleman sayısı. clashes: dosyanın eşleşmeyen elemanları çizimin bütün elemanlarıyla: kutuları her eksende toleranstan çok örtüşen, yüzeyleri kesişen ya da bir noktası ikisinin de içinde olan çiftler (değen yüzler çakışma değildir); çizimin nesnesi (uid, IFC sınıfı, ad), dosyanınki (GlobalId, sınıf, ad), kutuların örtüşmesi ve biri ötekini bütünüyle içine alıyor mu. unmatched: dosyanın sınıflarından yalnız bir modelde olanlar. Sıralar: kat çiftleri projenin kat sırasıyla, sonra projenin eşsiz katları, sonra dosyanın eşsiz katları (kotu yazılmamış kat kotsuz listelenir); akslar etikete göre; çakışmalar dosyanın sırasıyla, her dosya nesnesininkiler çizimin uid'sine göre; eşleşmeyenler önce çizimin (uid'ye göre), sonra dosyanın (sırasıyla). Harita dönüşümüyle yerleştirilmiş dosyada proje ya da dosya yükseklik datumunu söylemiyorsa kotlar aynı datumda sayılır ve underlay_datum_unsaid uyarısı bunu söyler. tolerance metre, 0,0001 ile 0,5 arası, verilmezse 0,001. Kimlik UUID değilse invalid_uid, altlık yoksa model_underlay_not_found, tolerans aralık dışındaysa invalid_tolerance, dosya yoksa file_not_found, dosya değişmişse model_underlay_changed (önce cad.underlay.edit reload), IFC olarak okunmazsa model_underlay_unreadable."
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
            title: "Statik modeli denetle".into(),
            input: json!({ "id": "00000000-0000-4000-8000-000000000001" }),
            output: None,
        }],
        ..types::of(crate::CAD_UNDERLAY_CHECK)
    }
}

// Yangın ve performans (docs/adr/8068), held together by fixtures/commands/v1/cad.arch.performance.json.
fn cad_arch_performance() -> CommandDescriptor {
    CommandDescriptor {
        title: "Yangın ve performans".into(),
        summary: "Yangın yönetmeliği ve dijital proje modeli için müellifin beyanını yazar (Dijital Proje Yön. EK-6): operation.kind objects nesnelerin kendi yangın dayanım sınıfını (fireRating: duvar, döşeme, kolon, kiriş, çatı, korkuluk, merdiven, rampa, kapı, pencere; mahal, aks, blok ve çizgide field_not_for_kind) ve acil çıkış rolünü (exit: kapı, merdiven ve kaçış yolu olan çatı) ve taşıyıcılığını (loadBearing: bearing ve basis; duvar, giydirme cephe değil, ve kolon, dikme değil: kolon beyan yoksa çerçevenin kolonu olarak taşıyıcıdır) ve dışarıda olduğunu (external: external ve basis; duvar ve kaplama olmayan döşeme: çizimin okumasını, katın dış çizgisindeki duvarın, balkon ve teras döşemesinin dışarıda olduğunu değiştirir; kapı ve pencere duvarı gibidir) ve asansör kuyusunun havalandırmasını (shaftVent: area m², pressurized ve basis; adı Asansör olan mahal, holü değil; bütün kuyu için bir katında; ne alan ne basınçlandırma, 0'dan büyük olmayan ya da 100 m²'yi aşan alan invalid_declared operation.shaftVent.area) ve şaftın korunumlu olduğunu (protected: protected ve basis; şaft olan boşluk mahal — asansör kuyusu, tesisat şaftı, baca —, ışıklık değil; bütün şaft için bir katında) ve yangın kesici olduğunu (fireStop: fireStop ve basis; duvar ve balkon ya da kaplama olmayan döşeme) verir; verilmeyen alan kalır, null nesnenin kendi değerini kaldırır (duvar stilinin, kapı tipinin değerini, çizimin okumasını taşır), hiçbiri yoksa nothing_to_set. exits kaçış yollarının önerisi onaylanınca yes'teki kapıları ve merdivenleri acil çıkış, no'dakileri değil diye müellif beyanıyla tek adımda yazar; ikisi de boşsa no_entities, bir nesne ikisinde birden uid_in_both_lists, kapı ve merdivenden başkası field_not_for_kind. wallStyle duvar stilinin (style: kimlik ya da ad, yoksa style_not_found), openingType kapı ve pencere tipinin (type, yoksa opening_type_not_found) yangın dayanım sınıfını verir; kendi değeri olmayan duvarlar ve açıklıklar onu taşır. wallStyle duvar stilinin taşıyıcılığını da verir (loadBearing: bearing ve basis; kendi rolü olmayan duvarlar taşır; null kaldırır): loadBearing verilince verilmeyen fireRating kalır, null kaldırır; loadBearing verilmezse fireRating eskisi gibidir, yoksa ya da null ise sınıf kaldırılır; önce sınıf, sonra rolün dayanağı okunur (invalid_declared operation.loadBearing.basis). material malzemenin dayanım sınıfını (strength: C25, S355; harf, rakam ve / . , - ile en çok 16, değilse invalid_strength; modelde Ad_Dayanım yazılır) ve TS EN 13501-1 yanıcılık sınıfını (reaction: A1, A2-s1,d0, B-s2,d0, E-d2, Bfl-s1; okunmazsa invalid_declared operation.reaction.value) ve çatı kaplaması olarak TS EN 13501-5 dış yangın sınıfını (roofClass: BROOF, BROOF(t1) … FROOF(t4); okunmazsa invalid_declared operation.roofClass.value) verir, verilmeyen kalır, null kaldırır, ikisi de yoksa nothing_to_set; building binanın yangın koruma sınıfını (fireProtectionClass). Beyan value ve basis'tir: basis kind author (müellif beyanı) ya da document (name, isteğe bağlı date YYYY-AA-GG); boş, 64 karakterden uzun, satır sonlu değer ya da adsız belge, gün olmayan tarih invalid_declared. Varsayılan yoktur: null değeri kaldırır, eksik sayılır; boş metin yazılmaz. Kilitli katmandaki nesne layer_locked ile bütün çağrıyı reddeder. Tek geri alma adımı “Yangın ve performans”; çizimin geometrisi değişmez. Çıktı değeri şimdi taşıyan nesneler (kendi değeri, ya da tipin değeri kendi değeri olmayan duvar ve açıklıklarda; malzemede ve binada boş) çizimin sırasıyla ve sürüm. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Kaçış yollarının önerisi: giriş kapısı ve merdiven acil çıkış, oda kapısı değil".into(),
                input: json!({
                    "operation": {
                        "kind": "exits",
                        "yes": ["0192f5a1-8068-7000-8000-000000000002", "0192f5a1-8068-7000-8000-000000000005"],
                        "no": ["0192f5a1-8068-7000-8000-00000000000d"]
                    }
                }),
                output: None,
            },
            CommandExample {
                title: "Duvar stiline REI 120, müellif beyanıyla".into(),
                input: json!({
                    "operation": {
                        "kind": "wallStyle",
                        "style": "kentos-dis-duvar-25",
                        "fireRating": { "value": "REI 120", "basis": { "kind": "author" } }
                    }
                }),
                output: None,
            },
            CommandExample {
                title: "Giriş kapısı acil çıkış, test raporuna dayanarak EI 60".into(),
                input: json!({
                    "operation": {
                        "kind": "objects",
                        "uids": ["0192f5a1-7040-7000-8000-000000000005"],
                        "fireRating": {
                            "value": "EI 60",
                            "basis": { "kind": "document", "name": "Test raporu 2026/41", "date": "2026-11-16" }
                        },
                        "exit": { "exit": true, "basis": { "kind": "author" } }
                    }
                }),
                output: Some(json!({
                    "uids": ["0192f5a1-7040-7000-8000-000000000005"],
                    "revision": "12"
                })),
            },
            CommandExample {
                title: "Betonarmenin dayanımı C30".into(),
                input: json!({ "operation": { "kind": "material", "material": "betonarme", "strength": "C30" } }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ARCH_PERFORMANCE)
    }
}

// Kat ver (docs/adr/0717), held together by fixtures/commands/v1/cad.levels.assign.json.
fn cad_levels_assign() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kat ver".into(),
        summary: "Mimari nesnelere projenin bir katını verir; yerleri değişmez, tek geri alma adımı “Kat ver”. uids verilirse onlar (duvar, mahal, döşeme, aks, kolon, kiriş, merdiven, rampa, mahal ayırıcı, blok; kapı, pencere, etiket, kaplama ve çizginin kendi katı yok: not_levelled), verilmezse katsız ya da projede olmayan bir kattaki bütün duvar, mahal, döşeme, kolon, kiriş, merdiven, rampa ve mahal ayırıcılar (Denetim'in arch_level_missing bulguları; akslar ve bloklar katsız kalabilir). Zaten o kattaki nesne değişmez; kilitli katmandakiler atlanır ve sayılır (layer_locked uyarısı), hepsi kilitliyse ret. Hiçbiri değişmeyecekse nothing_to_assign. Mahalın sınırı aynı adımda yeni katının duvarları arasında yeniden bulunur; kapanmayan ya da duvarları katından ayrılan mahal son sınırıyla kalır (arch_space_broken uyarısı). Plan kat verilecekleri (uid, id, kind, from) çizimin sırasıyla verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Katsız duvar ve mahal zemin kata".into(),
                input: json!({ "level": "zemin" }),
                output: Some(json!({
                    "level": "zemin",
                    "assigned": [
                        { "uid": "0192f5a1-7040-7000-8000-000000000001", "id": 1, "kind": "wall" },
                        { "uid": "0192f5a1-7040-7000-8000-000000000002", "id": 2, "kind": "space" }
                    ],
                    "revision": "8"
                })),
            },
            CommandExample {
                title: "Seçili kolonu 1. kata taşı".into(),
                input: json!({ "level": "kat-1", "uids": ["0192f5a1-7040-7000-8000-000000000003"] }),
                output: Some(json!({
                    "level": "kat-1",
                    "assigned": [
                        { "uid": "0192f5a1-7040-7000-8000-000000000003", "id": 3, "kind": "column", "from": "zemin" }
                    ],
                    "revision": "9"
                })),
            },
        ],
        ..types::of(crate::CAD_LEVELS_ASSIGN)
    }
}

// Kuzey oku, Revizyon işaretle and Malzeme lejandı (docs/adr/0721), held together by
// fixtures/commands/v1/cad.north.create.json, cad.revisions.mark.json and cad.legends.materials.json.
fn cad_north_create() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kuzey oku".into(),
        summary: "Kuzey okunu yerleştirir; tek geri alma adımı “Kuzey oku”. Çizimin kendi “Kuzey oku” bloğu varsa o, yoksa KentOS blok kitaplığınınki aynı adımda eklenip yerleştirilir (added). at okun dairesinin merkezidir; size kâğıttaki eni (mm, yok: 15; 0'dan büyük, en çok 200), çizim ölçeğiyle büyür: ölçek = size/1000 · ölçek paydası / bloğun doğu-batı eni (yazıları sayılmaz). north okun gösterdiği kuzeydir: plan (yok: çizimin yukarısı, projenin plan kuzeyi), true (bu noktadan geçen meridyen: projenin koordinat sisteminin meridyen yakınsaması, convergence; yerel projede no_true_north) ya da angle (planın kuzeyinden saat yönünün tersine radyan). Dönüş (rotation) bu açıdır. Ret sırası: not_finite (at, açı, boy), invalid_scale, invalid_revision, revision_conflict, no_true_north, katman (layer_not_found, not_a_layer, layer_locked); gizli katmana layer_hidden uyarısı. Plan yerleştirmeyi (id 0), eklenecek bloğu, dönüşü ve yakınsamayı verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Plan kuzeyine, 15 mm".into(),
                input: json!({ "at": { "x": 12.0, "y": 8.0 }, "layerId": "isaret" }),
                output: Some(json!({
                    "uid": "0192f5a1-7210-7000-8000-000000000001", "id": 1,
                    "block": "0192f5b0-0000-7000-8000-00000000000e", "added": true, "rotation": 0.0, "revision": "2"
                })),
            },
            CommandExample {
                title: "Coğrafi kuzeye, 20 mm".into(),
                input: json!({ "at": { "x": 487000.0, "y": 4420000.0 }, "layerId": "isaret", "north": { "kind": "true" }, "size": 20.0 }),
                output: Some(json!({
                    "uid": "0192f5a1-7210-7000-8000-000000000002", "id": 2,
                    "block": "0192f5b0-0000-7000-8000-00000000000e", "rotation": -0.0017027, "convergence": -0.0017027,
                    "revision": "3"
                })),
            },
        ],
        ..types::of(crate::CAD_NORTH_CREATE)
    }
}

fn cad_revisions_mark() -> CommandDescriptor {
    CommandDescriptor {
        title: "Revizyon işaretle".into(),
        summary: "Revizyon bulutunu ve üçgenini birlikte yazar; tek geri alma adımı “Revizyon”. Bulut cad.revcloud.create'in çizdiğidir (frame: dikdörtgen, çokgen ya da nesne; arc yay boyu), özniteliği Revizyon numaradır (date, description verilirse Tarih, Açıklama). Üçgen KentOS blok kitaplığının “Revizyon” bloğudur (çizimin kendisininki varsa o; yoksa aynı adımda eklenir, added), REV özniteliği numara; size kâğıttaki eni (mm, yok: 6; en çok 100), çizim ölçeğiyle büyür. at üçgenin merkezidir; yoksa bulutun sağ üst köşesinin dışında: köşelerin en doğusu ve en kuzeyi artı yarım yay ve yarım üçgen. Revizyonları “Revizyon” bloğunun REV'e göre Blok çizelgesi listeler. Ret sırası: invalid_mark (numara boş, kenarı boşluklu, denetim karakterli ya da 16 karakterden uzun; tarih 32, açıklama 240 karakterden uzun), not_finite (at, boy), invalid_scale, sonra cad.revcloud.create'inkiler (çerçeve, yay, beklenen sürüm, katman). Plan bulutu ve üçgeni (id 0) ve eklenecek bloğu verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
            title: "Mutfak değişikliği: B revizyonu".into(),
            input: json!({
                "layerId": "revizyon", "frame": { "kind": "rectangle", "a": { "x": 0.0, "y": 0.0 }, "b": { "x": 4.0, "y": 3.0 } },
                "arc": 0.5, "number": "B", "date": "27.10.2026", "description": "Mutfak tezgâhı uzatıldı"
            }),
            output: Some(json!({
                "cloud": "0192f5a1-7210-7000-8000-000000000003", "cloudId": 3,
                "tag": "0192f5a1-7210-7000-8000-000000000004", "tagId": 4,
                "block": "0192f5b0-0000-7000-8000-000000000026", "added": true, "revision": "4"
            })),
        }],
        ..types::of(crate::CAD_REVISIONS_MARK)
    }
}

fn cad_legends_materials() -> CommandDescriptor {
    CommandDescriptor {
        title: "Malzeme lejandı".into(),
        summary: "Duvarların malzemelerinin lejandını yazar; tek geri alma adımı “Malzeme lejandı”. Her satır bir duvar bileşenidir (duvarlar çizimin sırasıyla, bileşenleri sol yüzden): adı malzemesi (yoksa bileşenin adı), örneği duvarın taradığı gibi taranmış kutu; adı ya da taraması öncekilerden farklı olan yeni satırdır, walls onu taşıyan duvar sayısı. Lejant “Malzeme lejandı” bloğudur: çizimde varsa yerinde yeniden yapılır (remade, bütün yerleştirmeleri izler), at verilirse bir yerleştirmesi de konur (at sol üst köşe). height yazının kâğıttaki yüksekliğidir (mm, yok: 2,5; en çok 50), H = height · ölçek paydası / 1000: başlık sol üstte, i. satırın kutusu 6H eninde 3H yüksekliğinde, üstü 2H + 4H·i aşağıda, adı 7H sağda kutunun ortası hizasında. Ret sırası: not_finite (at, yükseklik), invalid_height, invalid_revision, revision_conflict, no_materials (bileşenli duvar yok), no_legend (at yok, lejant da yok), at ile katman (layer_not_found, not_a_layer, layer_locked); gizli katmana layer_hidden uyarısı. Plan satırları, bloğu ve yeni yerleştirmeyi verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Lejant paftanın köşesine".into(),
                input: json!({ "at": { "x": 30.0, "y": 20.0 }, "layerId": "lejant" }),
                output: Some(json!({
                    "materials": [
                        { "name": "Sıva", "walls": 4 },
                        { "name": "Tuğla", "pattern": "ANSI31", "walls": 4 }
                    ],
                    "block": "0192f5a1-7210-7000-8000-000000000010", "uid": "0192f5a1-7210-7000-8000-000000000011",
                    "id": 11, "revision": "12"
                })),
            },
            CommandExample {
                title: "Duvarlar değişti: lejant yerinde yeniden".into(),
                input: json!({ "layerId": "lejant" }),
                output: Some(json!({
                    "materials": [
                        { "name": "Sıva", "walls": 5 },
                        { "name": "Tuğla", "pattern": "ANSI31", "walls": 4 },
                        { "name": "Gazbeton", "pattern": "AR-CONC", "walls": 1 }
                    ],
                    "block": "0192f5a1-7210-7000-8000-000000000010", "remade": true, "revision": "14"
                })),
            },
        ],
        ..types::of(crate::CAD_LEGENDS_MATERIALS)
    }
}

fn cad_legends_colors() -> CommandDescriptor {
    CommandDescriptor {
        title: "Renk planı lejandı".into(),
        summary: "Renk planının lejandını yazar; tek geri alma adımı “Renk planı lejandı”. level katın kimliğidir (yok: bütün mahaller); satırlar o kattaki mahallerin renk planındaki yerleridir (Kullanım: grup, yazılı kullanım, Diğer; Bağımsız bölüm: bölüm, Ortak alanlar, Dış alanlar, Bölüme atanmamış), her biri rengi, mahal sayısı ve alanıyla (m², çizildiği gibi). Lejant düz nesnelerdir, her biri “Renk planı” özniteliğini taşır: başlık (şema, katın adı), her satırın renkle dolu kutusu (rengi olmayanın yalnız çerçevesi) ve yazısı (“Oturma — 2 mahal, 36,40 m²”), en altta toplam. at sol üst köşedir; height yazının kâğıttaki yüksekliğidir (mm, yok: 2,5; en çok 50), H = height · ölçek paydası / 1000: başlık 1,2H, i. satırın kutusu 4H eninde 2H yüksekliğinde, üstü 2,4H + 3H·i aşağıda, yazısı 5H sağda kutunun ortası hizasında. Çizimdeki eski lejant önce kaldırılır (removed): çizimde tek lejant olur. Ret sırası: not_finite (at, yükseklik), invalid_height, invalid_revision, revision_conflict, no_color_plan (renk planı kapalı), level_not_found, no_spaces (katta mahal yok), katman (layer_not_found, not_a_layer, layer_locked), eski lejandın kilitli katmandaki nesnesi (layer_locked: hiçbir şey kaldırılmaz, çizilmez); gizli katmana layer_hidden uyarısı. Plan satırları, çizilecek nesneleri ve kaldırılacak eski lejandı verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
            title: "Zemin katın lejandı planın sağına".into(),
            input: json!({ "at": { "x": 24.0, "y": 12.0 }, "layerId": "lejant", "level": "zemin" }),
            output: Some(json!({
                "rows": [
                    { "label": "Oturma", "color": "#FDB462", "rooms": 1, "area": 24.0 },
                    { "label": "Islak hacim", "color": "#80B1D3", "rooms": 2, "area": 9.5 }
                ],
                "created": [
                    "0192f5a1-7040-7000-8000-000000000011", "0192f5a1-7040-7000-8000-000000000012",
                    "0192f5a1-7040-7000-8000-000000000013", "0192f5a1-7040-7000-8000-000000000014",
                    "0192f5a1-7040-7000-8000-000000000015", "0192f5a1-7040-7000-8000-000000000016",
                    "0192f5a1-7040-7000-8000-000000000017", "0192f5a1-7040-7000-8000-000000000018"
                ],
                "revision": "9"
            })),
        }],
        ..types::of(crate::CAD_LEGENDS_COLORS)
    }
}

fn cad_arch_escapes() -> CommandDescriptor {
    CommandDescriptor {
        title: "Kaçış yolları".into(),
        summary: "Mimari denetimin yangın kurallarının ölçtüğü kaçış yollarını plana çizer; tek geri alma adımı “Kaçış yolları”. level katın kimliğidir (yok: bütün katlar). Her yol mahalin en uzak noktasından (duvarlardan 40 cm içeride, BYKHY 32/6) kat çıkışına uzanan çizgi, çıkışta ok başı (iki çizgi, son kola 25° açıyla, 1,4H boyunda) ve başında, 0,5H yukarıda ölçtüğü ile sınırı (“tek yön 28,07 m > 15,00 m”; yönetmeliğin aramadığı yol yalnız uzunluğunu yazar); yazı yol batıya gidiyorsa sağ altından, değilse sol altından yerleşir. H yazının yüksekliğidir: kâğıtta 2,5 mm × ölçek paydası / 1000. Sınırı aşan kırmızı (#d32f2f), uyan yeşil (#2e7d32), aranmayan gri (#757575). İşaretler düz nesnelerdir ve “Kaçış” özniteliğini taşır (değeri yolun türü: tek yön, tek yönlü kısım, iki yön, çıkmaz koridor, daire içi). Çizimdeki eski işaretler, bütün katlarınki, önce kaldırılır (removed); yolu olmayan katta hiçbir şey çizilmez. walks her yolun türünü, yazısını, uzunluğunu, sınırla karşılaştırılan ölçüsünü, sınırını ve aşıp aşmadığını verir. Ret sırası: invalid_revision, revision_conflict, level_not_found, katman (layer_not_found, not_a_layer, layer_locked), eski işaretin kilitli katmandaki nesnesi (layer_locked: hiçbir şey kaldırılmaz, çizilmez); gizli katmana layer_hidden uyarısı. Plan yolları, çizilecek nesneleri ve kaldırılacak eski işaretleri verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
            title: "Zemin katın kaçış yolları".into(),
            input: json!({ "layerId": "kacis", "level": "zemin" }),
            output: Some(json!({
                "walks": [
                    { "level": "zemin", "kind": "tek yön", "text": "tek yön 18,07 m > 15,00 m", "length": 18.07,
                      "measure": 18.07, "limit": 15.0, "over": true }
                ],
                "created": [
                    "0192f5a1-7040-7000-8000-000000000021", "0192f5a1-7040-7000-8000-000000000022",
                    "0192f5a1-7040-7000-8000-000000000023"
                ],
                "revision": "7"
            })),
        }],
        ..types::of(crate::CAD_ARCH_ESCAPES)
    }
}

fn cad_arch_shadows() -> CommandDescriptor {
    CommandDescriptor {
        title: "Gölge".into(),
        summary: "Binanın ±0,00'daki zemine düşen gölgesini bir günün saatlerinde çizer; tek geri alma adımı “Gölge”. day ve month günü verir (yıl Şubat'ı 29 gün sayar), hours saatleri (9,5 = 09:30; 0–24, bir ile yirmi dört tane), zone saat dilimini (UTC+saat; yok: 3). Güneş NOAA'nın genel güneş konumu formülleriyle hesaplanır (kırılma yok): yer projenin koordinat sisteminin duvarların ortasındaki enlem ve boylamı, yoksa latitude ve longitude; coğrafi kuzey modelinki (sistemin, yoksa çizimin kuzey oklarının), yoksa planın kuzeyi (notes söyler). Kesit modelinin zeminin üstündeki her gövdesi güneş ışını boyunca zemine süpürülür; birleşimlerinden binanın oturduğu zemin çıkarılınca o saatin gölgesi kalır. Güneşi 0,5°'den alçak saatin gölgesi yoktur (drawn yok). Tek saat: her alan 45° çizgili açık taramayla (kâğıtta 3 mm aralık) ve çerçevesiyle; birden çok saat: her alanın çerçevesi; her saatin yazısı gölgenin ucunda (güneş ışınının en uzağa gittiği nokta). Nesneler düz nesnelerdir ve “Gölge” özniteliğini taşır (değeri saat: 12:00); eski gölgeler önce kaldırılır (removed). hours her saatin güneş azimutunu, yüksekliğini, gölge alanını (m²) ve çizilip çizilmediğini verir. Ret sırası: not_finite (hours[i], zone, latitude, longitude), invalid_input (ayda olmayan gün, 1–12 dışı ay, saat sayısı, 0–24 dışı saat, −12…+14 dışı dilim, ±90° dışı enlem, ±180° dışı boylam, biri verilip öbürü verilmemiş), invalid_revision, revision_conflict, no_building (duvar yok), location_missing (needs_input: koordinat sistemi binayı yerleştirmiyor, enlem ve boylam verilmemiş), katman (layer_not_found, not_a_layer, layer_locked), eski gölgenin kilitli katmandaki nesnesi (layer_locked), no_shadow (hiçbir saatte güneş yok ya da gölge yok); gizli katmana layer_hidden uyarısı. Plan saatleri, çizilecek nesneleri, kaldırılacak eski gölgeleri ve notları verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
            title: "21 Aralık öğlen, Sivas'ta".into(),
            input: json!({ "layerId": "golge", "day": 21, "month": 12, "hours": [12.0], "latitude": 39.75,
                           "longitude": 37.02 }),
            output: Some(json!({
                "hours": [
                    { "time": "12:00", "azimuth": 172.6, "elevation": 26.4, "area": 155.2, "drawn": true }
                ],
                "created": [
                    "0192f5a1-7040-7000-8000-000000000031", "0192f5a1-7040-7000-8000-000000000032",
                    "0192f5a1-7040-7000-8000-000000000033"
                ],
                "notes": ["kuzey oku yok, plan kuzeyi coğrafi kuzey sayıldı"],
                "revision": "5"
            })),
        }],
        ..types::of(crate::CAD_ARCH_SHADOWS)
    }
}

fn cad_site_set() -> CommandDescriptor {
    CommandDescriptor {
        title: "Parsel".into(),
        summary: "Çizimdeki bir kapalı çizgiyi ya da alanı (parcel, kalıcı kimlik) vaziyet planının parseli yapar, kenarlarına türlerini verir ve onunla çizileni tek geri alma adımında yazar (“Parsel”); vaziyet planının öbür bilgileri (±0,00 kotu, zeminler) korunur. edges sınırın sırasıyla her kenarın türü (side, front, back, public, party) ve kendi mesafesidir (setback, m); listenin ötesi yan bahçedir. Bahçe mesafesi (PAİY 23): kenarın kendi mesafesi, yoksa türününki: yolda ve kamusal alanda 5 m, yanda ve arkada 3 m + kat adedinin dördü aşan her katı için 0,50 m (kamusal alana komşu kenarda artmaz), bitişikte 0. Kat adedi (23/1-d): ±0,00 ve üstündeki katların yükseklikleri toplamı / 3, 2,50 m'yi aşan artık bir kat. Oturum zemin katın TAKS'a sayılan mahallerinin birleşimidir; kenarın mesafesi oturumun ona en yakın noktasıdır. Yapı yaklaşma sınırı parselden her kenara kendi mesafesinden yakın noktalar çıkarılınca kalan, kesikli kırmızı (#d32f2f) kapalı çoklu çizgi (etiketi “Yapı yaklaşma sınırı”), layerId'ye; vaziyet planının tuttuğu çizgi duruyorsa korunur. Ağaç (23/6): parselin oturum dışındaki her tam 30 m²'si için bir. marks (yok: true) ile eski vaziyet işaretleri (Vaziyet özniteliği) kaldırılır; oturumun her kenara en yakın noktasından hizalı ölçü, oturumun üst ortasında ±0,00 kot işareti ve ±0,00 kotu varsa altında “±0.00 = +1285.40”, her çıkma izdüşümünün kesikli çerçevesi çizilir. İmar durumu olmayan projede parselin çizili alanı parsel alanı olur. Ayarlar adımda yazılır ama geri alma adımı değildir (proje ayarı hiç değildir). Ret sırası: invalid_uid, entity_not_found, not_a_parcel (kapalı çizgi ya da alan değil), not_finite (mesafe), invalid_input (sıfırdan küçük mesafe, 1000'den çok kenar), invalid_revision, revision_conflict, katman (layer_not_found, not_a_layer, layer_locked), eski işaretin kilitli katmandaki nesnesi (layer_locked), no_envelope (mesafeler yer bırakmıyor); gizli katmana layer_hidden uyarısı. Plan parselin alanını, kat adedini, oturum alanını, ağaç sayısını, kenarların gereken ve binadaki mesafesini (short: dar), sınırın alanını ve kaldırılacak eski işaretleri verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
            title: "Güney kenarı yol, öbürleri yan bahçe".into(),
            input: json!({ "parcel": "0192f5a1-8032-7000-8000-000000000001", "edges": [{ "kind": "front" }],
                           "layerId": "vaziyet" }),
            output: Some(json!({
                "area": 600.0, "floors": 1, "footprint": 80.0, "trees": 17,
                "edges": [
                    { "kind": "front", "required": 5.0, "distance": 5.0 },
                    { "kind": "side", "required": 3.0, "distance": 15.0 },
                    { "kind": "side", "required": 3.0, "distance": 7.0 },
                    { "kind": "side", "required": 3.0, "distance": 5.0 }
                ],
                "envelope": "0192f5a1-7040-7000-8000-000000000041",
                "created": ["0192f5a1-7040-7000-8000-000000000041"],
                "revision": "6"
            })),
        }],
        ..types::of(crate::CAD_SITE_SET)
    }
}

fn cad_sheets_permit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Ruhsat takımı".into(),
        summary: "Projenin bir evresinin (phase: preliminary Ön proje, permit Ruhsat, application Uygulama; yok: permit) mimari pafta takımını tek geri alma adımında kurar (“Ruhsat takımı”). Önce values künyeyi çizimin değişkenlerine yazar (name: proje_adi, ada, parsel … ya da çizimin bir değişkeni; boş text siler); eksik künye bilgileri öntanımlılarıyla eklenir, işin adı çizimin adıdır. Sonra takımın hesap tabloları bulunur ya da çizimin yanına, öbürlerinin altına çizim ölçeğinin yazı boyunda kurulur: mahal varsa Mahal listesi ve Metrekare cetveli, kapı ya da pencere varsa Doğrama listesi, imar durumu varsa Emsal ve TAKS, bağımsız bölüm varsa Kat irtifakı, Otopark ve Sığınak hesabı; model kalite kontrol formu (EK-9) çizimde varsa modelden yeniden yazılır, kurulmaz. Paftalar Mimarlar Odası'nın sırasıyla: Proje bilgileri, Vaziyet planı, en alttan her katın planı (renovation: her katın üçü, mevcut durum, tadilat projesi, yeni durum), hiçbir katın planından görülmeyen çatı varsa Çatı planı, kesit ve görünüşler, kendi paftası olan listeler, Mimari hesap raporu. Numaralar evrenin kodundan hiçbir paftanın taşımadığı ilk numaradan sayılır (UP-01 …, Ön projede ÖP-01 …), kimlik ruhsat-<numara>; hepsi planların evrenin ölçeğinde (1/100, Uygulamada 1/50) ve vaziyet planının 1/500'de (sığmazsa 1/1000) onda bir payla ve hesap tablolarıyla sığdığı en küçük yatay A kâğıdında (A3–A0), liste kendi sığdığı en küçükte. building bina programının bir binasının takımıdır: saydığı katlar, kendi ±0,00'ından EK-2 kodları, her paftada bina kodu ve blok. Ayarlar (künye, tadilat görünümleri) adımda yazılır ama geri alma adımı değildir. Ret sırası: invalid_revision, revision_conflict, invalid_input (künyede ve çizimde olmayan değişken adı, tadilatı olmayan çizimde tadilat takımı), building_not_found, level_not_found (projede kat yok), permit_set_empty (katlarda çizim yok), permit_set_too_large (planlar A0'a sığmıyor), permit_tables_failed (hesap tablosu yazılamadı; model kalite kontrol formunun yanıtları standart paketlerini çalıştıran programda yazılır). Plan takımı çizimin bir kopyasında kurar: kâğıdı, ölçekleri, paftaları, tabloları, notları ve eksik künye bilgilerini verir; hiçbir şey yazılmaz. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
            title: "İki katlı yapının ruhsat takımı".into(),
            input: json!({ "values": [{ "name": "ada", "text": "112" }, { "name": "parsel", "text": "7" }] }),
            output: Some(json!({
                "paper": "a3", "scale": 100, "siteScale": 500,
                "sheets": [
                    { "id": "ruhsat-up-01", "number": "UP-01", "title": "Proje bilgileri" },
                    { "id": "ruhsat-up-02", "number": "UP-02", "title": "Vaziyet planı" },
                    { "id": "ruhsat-up-03", "number": "UP-03", "title": "Zemin kat planı" },
                    { "id": "ruhsat-up-04", "number": "UP-04", "title": "1. kat planı" }
                ],
                "missing": ["Yapı sahibi", "İl", "İlçe", "Mahalle", "Taşıyıcı sistem", "Mimar (müellif) adı soyadı",
                            "Mimarlar Odası sicil no", "Büro tescil belgesi (BTB) no", "Büronun adresi"],
                "revision": "4"
            })),
        }],
        ..types::of(crate::CAD_SHEETS_PERMIT)
    }
}

fn cad_casework_run() -> CommandDescriptor {
    CommandDescriptor {
        title: "Mutfak dizisi".into(),
        summary: "Düz, L ya da U mutfak dizisi yazar; tek geri alma adımı “Mutfak dizisi”. from, through (en çok iki dik köşe) ve to dolapların sırtının dayandığı yoldur (duvarın yüzü), side yolun hangi yanında durdukları (left, right; yok: left); köşeler dolapların yanına döner. \
                  Köşe kör (corner blind, öntanımlı: sonraki kol köşeden tezgâh derinliği + 5 cm sonra başlar, köşe dolgusuyla) ya da açıktır (open: iki kol da köşeden tezgâh derinliği kadar uzakta durur). İlk kol köşesine dayanır, dolgusu başında; öbür kollar baştan dizilir, dolguları sonunda (casework_filler). Kör köşeye bir dolap derinliği kadar giren modül kördür (modüllerde blind: önünü sonraki kolun dolapları kapatır); orada evye, ocak ya da bulaşık makinesi uyarılır (casework_blind_corner). \
                  Alt dolaplar module eninde (kitaplığın 0.30–1.20 m, 0.15 adımlı enlerinden; yok: 0.60) dizilir; sink, cooktop ve dishwasher 1'den başlayan modül sırasıdır: evye 0.90 m modül, bulaşık makinesi ve fırın 0.60 m; oven true ocağın modülüne fırın koyar; fridge (start, end) yolun başına ya da sonuna 0.60 m buzdolabı yeri ayırır. perModule bir modülün kendi enini ve kapısının açıldığı yanı (left, right) verir; 0.60'tan geniş dolap çift kapılıdır. \
                  Tezgâh (alan) bütün kolları depth derinliğinde (0.30–1.20 m; yok: 0.60) tek parça örter, evye ve ocak için kesimleriyle; upper true üst dolapları ekler. Dolaplar Modül, Tür ve Açılma öznitelikleriyle yazılır. Çizimde adı olan blok olduğu gibi kullanılır, yoksa KentOS kitaplığından aynı adımda getirilir (blocks); dolabın eni Genişlik parametresidir. \
                  Kolun ucu bir duvarın düz yüzündeyse dizi o yüze bağlanır ve duvarı izler; önüne gelen kapı ve alçak pencere uyarılır (casework_clash). Dizi kaydıyla tutulur: nesneleri cad.casework.edit ile düzenlenir. \
                  Plan yazacaklarını, modülleri, kolları ve dolguyu verir. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "3,20 m duvar boyunca: evye ikinci, ocak dördüncü modülde".into(),
                input: json!({
                    "layerId": "mutfak",
                    "from": { "x": 0.0, "y": 0.0 },
                    "to": { "x": 3.2, "y": 0.0 },
                    "sink": 2,
                    "cooktop": 4
                }),
                output: Some(json!({
                    "run": "0192f5a1-7270-7000-8000-000000000001",
                    "uids": [
                        "0192f5a1-7040-7000-8000-000000000001", "0192f5a1-7040-7000-8000-000000000002",
                        "0192f5a1-7040-7000-8000-000000000003", "0192f5a1-7040-7000-8000-000000000004",
                        "0192f5a1-7040-7000-8000-000000000005", "0192f5a1-7040-7000-8000-000000000006",
                        "0192f5a1-7040-7000-8000-000000000007", "0192f5a1-7040-7000-8000-000000000008"
                    ],
                    "ids": [2, 3, 4, 5, 6, 7, 8, 9],
                    "blocks": ["Alt dolap", "Evye", "Ocak"],
                    "modules": [
                        { "number": 1, "kind": "base", "start": 0.0, "width": 0.6, "hand": "left" },
                        { "number": 2, "kind": "sink", "start": 0.6, "width": 0.9, "hand": "double" },
                        { "number": 3, "kind": "base", "start": 1.5, "width": 0.6, "hand": "left" },
                        { "number": 4, "kind": "cooktop", "start": 2.1, "width": 0.6, "hand": "left" }
                    ],
                    "legs": [{ "length": 3.2, "start": 0.0, "end": 3.2, "filler": 0.5 }],
                    "filler": 0.5,
                    "revision": "3"
                })),
            },
            CommandExample {
                title: "Odanın köşesinde L dizi: kuzey duvarı boyunca köşeye, sonra batı duvarı boyunca".into(),
                input: json!({
                    "layerId": "mutfak",
                    "from": { "x": 2.4, "y": 3.0 },
                    "through": [{ "x": 0.0, "y": 3.0 }],
                    "to": { "x": 0.0, "y": 0.6 },
                    "sink": 2,
                    "cooktop": 5,
                    "dishwasher": 3
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_CASEWORK_RUN)
    }
}

fn cad_casework_edit() -> CommandDescriptor {
    CommandDescriptor {
        title: "Mutfak dizisini düzenle".into(),
        summary: "Mutfak dizisini yeniden dizer ya da bırakır. run dizinin kimliği ya da bir nesnesinin kalıcı kimliğidir. \
                  edit kind module: bir modülün kendi eni (width), kapısının açıldığı yan (hand) ve ne taşıdığı (holds: base, sink, cooktop, dishwasher); width ve hand verilmezse modülün kendi değerleri kalkar. kind recipe: dizinin bütün tarifi (cad.casework.run'ın girdisi). Dizi yeniden dizilir: nesneler dizideki yerleriyle (modül, evye, ocak, dolgu, köşe, üst dolap, tezgâh) yerinde güncellenir, artık olmayanlar silinir, yenileri eklenir; tek geri alma adımı “Mutfak dizisini düzenle”. \
                  kind release: dizinin kaydı kalkar, nesneleri olduğu gibi kalır (“Mutfak dizisini bırak”). \
                  Modül düzenlemesinin retleri edit, tarifinkiler edit.recipe yolundadır. expectedRevision verilmişse ve çizim o sürümde değilse hiçbir şey yazılmaz, sonuç conflict olur."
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
                title: "Birinci modül 75 cm olur, sağdan açılır".into(),
                input: json!({
                    "run": "0192f5a1-7270-7000-8000-000000000001",
                    "edit": { "kind": "module", "module": 1, "width": 0.75, "hand": "right" }
                }),
                output: None,
            },
            CommandExample {
                title: "Üçüncü modül bulaşık makinesi olur".into(),
                input: json!({
                    "run": "0192f5a1-7040-7000-8000-000000000003",
                    "edit": { "kind": "module", "module": 3, "holds": "dishwasher" }
                }),
                output: None,
            },
            CommandExample {
                title: "Diziyi bırak: nesneler kalır".into(),
                input: json!({
                    "run": "0192f5a1-7270-7000-8000-000000000001",
                    "edit": { "kind": "release" }
                }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_CASEWORK_EDIT)
    }
}

fn cad_casework_query() -> CommandDescriptor {
    CommandDescriptor {
        title: "Mutfak dizilerini sorgula".into(),
        summary: "Çizimin mutfak dizilerini okur; hiçbir şey yazmaz. run verilirse yalnız o dizi (dizinin kimliği ya da bir nesnesinin kalıcı kimliği). \
                  Her dizi için tarifi, kolları (boy, dolapların başı ve sonu, dolgu, bağlı duvar), modülleri (sıra, tür, baş, en, kol, kapının açılması), buzdolabının yeri, toplam dolgu, nesneleri dizideki yerleriyle, çizimde artık olmayan nesneleri (missing) ve dizinin neden koptuğu (broken: wallGone duvarı silindi, notBuilt yeni yolunda dizilemedi)."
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
            title: "Çizimin bütün dizileri".into(),
            input: json!({}),
            output: Some(json!({ "runs": [], "revision": "3" })),
        }],
        ..types::of(crate::CAD_CASEWORK_QUERY)
    }
}
