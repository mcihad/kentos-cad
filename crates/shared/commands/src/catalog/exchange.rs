//! The catalog's commands of heights given to objects and of the building's exchange files (IFC, BCF) (docs/adr/0013): `descriptors` lists them in the catalog's order, each
//! command's descriptor is a function of its own named after the command.

use super::*;
use serde_json::json;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        cad_entities_grade(),
        cad_entities_raise(),
        cad_arch_ifc(),
        cad_ifc_inspect(),
        cad_ifc_compare(),
        cad_bcf_write(),
        cad_bcf_read(),
    ]
}

fn cad_entities_grade() -> CommandDescriptor {
    CommandDescriptor {
        title: "Eğimle kot ver".into(),
        summary: "Bir çizginin, çoklu çizginin ya da alanın dış halkasının from'dan to'ya köşelerine sabit eğimle kot verir: başlangıç kotu start (yoksa köşenin kendi kotu), sonra ya bitiş kotu end (eğim ondan çıkar) ya eğim grade (düşey bölü yatay: 0,02 %2'dir; bitiş ondan çıkar); aradaki her köşe başlangıçtan yol boyunca yatay uzaklığıyla (yaylı kenar yayı boyunca). Aralık dışındaki köşeler kotlarını korur. Yüksek/alçak nokta: grade yerine ahead (başlangıçtan aralığın içine eğim) ve back (bitişten başlangıca doğru eğim), artı yukarı; bitiş kotu end ya da bitiş köşesinin kendi kotu. İki eğimin kesiştiği yere köşe eklenir (yaylı kenarda iki yarı yayın çemberinde kalır; çizgi Köşe ekle'deki gibi çoklu çizgi olur), orada bir köşe varsa ona kot verilir; ona kadar köşeler ileri, sonrakiler geri eğimle. Cevap: aralığın yatay uzunluğu, başlangıç ve bitiş kotu, eğim (yüksek/alçak noktada ileri eğim, back geri eğim), köşelerin yeni kotları (eklenen dahil) ve point: noktanın köşe sırası, eklenip eklenmediği, başlangıçtan uzaklığı, yeri, kotu ve türü (high, low, break). Tek geri alma adımı “Eğimle kot ver”. \
                  Retler: invalid_revision, revision_conflict, invalid_uid, entity_not_found, not_a_path, wrong_place, invalid_input, elevation_missing, no_intersection (eğimler paralel ya da aralığın içinde kesişmiyor), layer_locked."
            .into(),
        aliases: vec!["egimlekot".into(), "setgrade".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "İlk köşeden dördüncüye %2 eğimle".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e11", "from": 0, "to": 3, "start": 850.0, "grade": 0.02 }),
                output: None,
            },
            CommandExample {
                title: "Yüksek nokta: başlangıçtan %3, bitişten %2 yukarı".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e11", "from": 0, "to": 3, "ahead": 0.03, "back": 0.02 }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ENTITIES_GRADE)
    }
}

// Referanstan kot ver (docs/adr/3780).
fn cad_entities_raise() -> CommandDescriptor {
    CommandDescriptor {
        title: "Referanstan kot ver".into(),
        summary: "Bir çizgiyi, çoklu çizgiyi ya da alanı bir referans noktasına göre bütünüyle yükseltir ya da alçaltır: at köşesi (0'dan; çizginin uçları, çoklu çizginin ilk parçası, alanın dış halkası) referansın kotu artı eğim × referanstan yatay uzaklığı (grade, düşey bölü yatay, referanstan köşeye doğru artı yukarı: 0,02 %2'dir) ya da artı kot farkı (difference, m) olur; nesnenin öbür bütün kotları (alanın delikleri, her parçası) aynı farkla kayar, kendi eğimleri değişmez. Kotsuz köşeler kotsuz kalır (Kot ver'in Artır'ı gibi). Referans x, y, z ile verilir (bir noktanın, bir köşenin ya da yazılan). Cevap: yatay uzaklık, köşenin önceki ve yeni kotu, fark (by), referanstan köşeye eğim (köşe referansın üstündeyse yok), kayan kot ve kotsuz köşe sayısı. Tek geri alma adımı “Referanstan kot ver”. \
                  Retler: invalid_revision, revision_conflict, invalid_uid, entity_not_found, not_a_path, wrong_place, invalid_input (grade ile difference birlikte ya da hiçbiri; sonlu olmayan sonuç), elevation_missing (köşenin kotu yok), layer_locked."
            .into(),
        aliases: vec!["referanskot".into(), "raiselowerbyref".into()],
        effect: CommandEffect::Document,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::Step,
        cost: CommandCost::Instant,
        capabilities: None,
        examples: vec![
            CommandExample {
                title: "Üçüncü köşe eşikten %2 aşağıda".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e11", "at": 2, "reference": { "x": 500120.0, "y": 4420050.0, "z": 851.25 }, "grade": -0.02 }),
                output: None,
            },
            CommandExample {
                title: "İlk köşe referanstan 15 cm yukarıda".into(),
                input: json!({ "uid": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e11", "at": 0, "reference": { "x": 500120.0, "y": 4420050.0, "z": 851.25 }, "difference": 0.15 }),
                output: None,
            },
        ],
        ..types::of(crate::CAD_ENTITIES_RAISE)
    }
}

fn cad_arch_ifc() -> CommandDescriptor {
    CommandDescriptor {
        title: "Binayı IFC'ye aktar".into(),
        summary: "Çizimin binasını IFC 4.3 (IFC4X3_ADD2) dosyasına yazar (Dijital Proje Yönetmeliği EK-5 §5.4): proje, saha, bina ve her kat bir IfcBuildingStorey; building ile bina programının bir binası: yalnız katları (ortak kat sayıldığı binada) ve onlardaki nesneler, bina ±0.00'ında, katların kotu ona göre; adı, kodu (BuildingID'de) ve kullanım türü binanın; proje ve saha her binanın dosyasında aynı kimlikle, öbür kimlikler binanın; binası belli olmayan nesne export_losses ile söylenir, programda olmayan bina invalid_ifc (building). duvarlar, döşemeler, kolonlar, kirişler (lento), çatılar, korkuluklar ve merdivenler kesit modelinin gövdeleriyle (duvar katman katman, kolonun yüzünde ve kirişin altında biter); her açıklık duvarını oyan bir IfcOpeningElement ve onu dolduran IfcDoor ya da IfcWindow (etiketi çizimdeki numarası); mahaller IfcSpace. Adlar EK-5 §5.5'in Disiplin-KategoriKodu-Açıklama kalıbında (MM-DVR-Dış_duvar_25, MM-KAP-K01); EK-6'dan çizimin bildikleri: IsExternal, LoadBearing, malzeme, mahal kaplamaları, net alanlar, emsal ve TAKS; duvar, döşeme, kolon, kiriş ve kaplamanın miktar setleri (Qto_…BaseQuantities) kaynaktan, IFC 4.3'ün tanımlarıyla (duvarın brüt hacmi birleşimsiz kendi gövdesi, neti açıklık ve girintiler çıkmış yazılan gövde). Eğri duvarın, döşemenin, mahalin ve eğri duvardaki açıklığın yayları yay olarak yazılır (IfcIndexedPolyCurve, IfcArcIndex). view: designTransfer (varsayılan; gövdeler bütün, açıklığın gövdesini okuyucu duvardan çıkarır; başlıkta DesignTransferView) ya da reference (gövdeler açıklıkları çıkarılmış, açıklık Reference gösterimiyle; başlıkta ReferenceView). GlobalId nesnenin KentOS kimliğidir. Uzunluk metre. stamp tarih ve saat. Konum (EK-7 Tablo 7.6–7.7): projenin sistemi IfcProjectedCRS, modelin yeri harita dönüşümüyle; çizim sistemin kendisindeyse dönüşüm düzlemde sıfır, yerel sistemdeyse taban sistem ve yerel düzlem döndürülüp ölçeklenerek (IfcMapConversionScaled, yükseklik ölçeklenmez); yükseklik ±0.00'ın kotu. ±0.00'ın kotu bilinmiyorsa ya da sistem yazılamıyorsa (coğrafi, kaydıran ya da aynalayan afin) konum yazılmaz ve sistemi olan projede export_losses ile söylenir; 0 sayılmaz. Gövdesi olmayan nesne yazılmaz ve söylenir (export_losses); gövdesi kapalı bir katı olmayan nesne adı ve nedeniyle söylenir (ifc_open_body). compartments: yangın kompartımanları, her biri mahallerinin kalıcı kimlikleriyle; her biri dosyadaki mahallerinin IfcZone'u (MM-ZON-Yangın_kompartımanı_N, nesne türü Yangın kompartımanı); verilmezse Python çalıştıran ev sahibi (masaüstü, MCP, komut satırı) standart paketten (tr.kentos.mimari-mevzuat, BYKHY 24) ister, boş liste hiçbirini yazmaz; çizimin mahali olmayan kimlik invalid_ifc (compartments[i].rooms[j]). Bütün yazılır ya da hiç; çizimi değiştirmez. \
                  Retler: invalid_file_path, file_exists, invalid_ifc."
            .into(),
        aliases: vec!["ifcbina".into(), "ifcbuilding".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Binanın modeli".into(),
            input: json!({ "path": "/veri/bina.ifc", "overwrite": true }),
            output: None,
        }, CommandExample {
            title: "Açıklıkları kesilmiş gövdelerle (Reference View)".into(),
            input: json!({ "path": "/veri/bina-referans.ifc", "view": "reference" }),
            output: None,
        }],
        ..types::of(crate::CAD_ARCH_IFC)
    }
}

fn cad_ifc_inspect() -> CommandDescriptor {
    CommandDescriptor {
        title: "IFC dosyasını incele".into(),
        summary: "Bir IFC dosyasını (IFC 4.3, IFC4, IFC2x3) okur ve anlatır; hiçbir şey yazmaz, çizimi değiştirmez. \
                  Çıktı: başlığın bildirdiği şema, DATA bölümünün kayıt sayısı, nesneler (her IfcObjectDefinition: proje, \
                  mekân yapısı, elemanlar, tipler, gruplar) ve sınıflara göre sayıları, projenin uzunluk, alan, hacim ve \
                  açı birimleri (önek ve ad yazıldığı gibi), katlar dosyadaki sırasıyla ve her katın doğrudan içerdiği \
                  nesne sayısı, okumayı durdurmayan bozukluklar (kod, düzey, kayıt, satır, ileti). object ile GlobalId'si \
                  verilen nesnenin öznitelikleri (sınıf, ad, açıklama, nesne türü, uzun ad, etiket, ön tanımlı tür), \
                  tipinin ve katının adı ve setleri: önce kendi özellik ve miktar setleri dosyadaki sırasıyla, sonra \
                  tipininkiler; her değer dosyada yazdığı gibi, sayının ölçü türüyle (IFCLENGTHMEASURE), kendi birimi \
                  varsa onunla; dönüştürülmez, üçgen ağdan ölçü alınmaz. \
                  Retler: invalid_file_path (boş, göreli, .ifc değil, dosya yok), ifc_unreadable (STEP değil, şema \
                  tanınmıyor, DATA yok, sınır aşıldı; ileti nedenini ve satırını söyler), ifc_object_not_found. \
                  Uyarı: ifc_read_findings."
            .into(),
        aliases: vec!["ifcincele".into(), "ifcinspect".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Dosyanın özeti".into(),
            input: json!({ "path": "/veri/bina.ifc" }),
            output: None,
        }, CommandExample {
            title: "Bir duvarın özellik ve miktar setleri".into(),
            input: json!({ "path": "/veri/bina.ifc", "object": "01alMXGa9m080000000001" }),
            output: None,
        }],
        ..types::of(crate::CAD_IFC_INSPECT)
    }
}

fn cad_ifc_compare() -> CommandDescriptor {
    CommandDescriptor {
        title: "IFC revizyonlarını karşılaştır".into(),
        summary: "Bir IFC modelinin iki revizyonunu (older eski, newer yeni; mutlak .ifc yolları) karşılaştırır; hiçbir \
                  şey yazmaz. Nesneler yalnız GlobalId'leriyle eşlenir: yalnız yenide olan eklenen (added, yeninin \
                  sırasıyla), yalnız eskide olan silinen (removed, eskinin sırasıyla), ikisinde olup bir şeyi değişen \
                  changed'dir (yeninin sırasıyla; sınıfı ve adı yenininki). Değişiklikler (kind): class; attribute \
                  (Name, Description, ObjectType, LongName, Tag, PredefinedType; yazılmamışsa yok); container (onu \
                  içeren mekân yapısı) ve type (tip nesnesi), GlobalId'leriyle; body (gövde yalnız bir tarafta); moved \
                  (gövde kutusunun ortası toleranstan çok kaydı: by yeni eksi eski, metre; distance); resized (kutunun \
                  x, y, z boyu bir eksende toleranstan çok değişti: old, new); property (setin adı, setin tipten gelip \
                  gelmediği, değerin adı, eski ve yeni değer dosyada yazıldığı gibi; yalnız bir tarafta olanın öbürü \
                  yok; dokuz basamağa eşit gerçel sayı aynıdır). Bir nesnenin değişiklikleri bu sırayla, setlerinki \
                  yeninin sırasıyla sonra yalnız eskide olanlar. Kutu içinde kalan biçim değişikliği burada görülmez. \
                  unchanged aynı kalan nesne sayısı; bir dosyada birden çok kez geçen GlobalId'nin nesneleri \
                  karşılaştırılmaz, repeated'da listelenir (ifc_repeated_global_id uyarısı). tolerance metre, 0,0001 \
                  ile 0,5 arası, verilmezse 0,001. Retler: invalid_file_path (older ya da newer), invalid_tolerance, \
                  ifc_unreadable."
            .into(),
        aliases: vec!["ifckarsilastir".into(), "ifcdiff".into(), "ifccompare".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "İki revizyon".into(),
            input: json!({ "older": "/veri/bina-r1.ifc", "newer": "/veri/bina-r2.ifc" }),
            output: None,
        }],
        ..types::of(crate::CAD_IFC_COMPARE)
    }
}

fn cad_bcf_write() -> CommandDescriptor {
    CommandDescriptor {
        title: "Sorunları BCF olarak yaz".into(),
        summary: "Konuları (sorunları) BCF 3.0 dosyası olarak yazar (path mutlak, .bcf; overwrite üzerine yazar); \
                  çizimi değiştirmez. Her konu: guid (küçük harfli, tireli UUID; yoksa dosyanın yolu ve konunun \
                  sırasından kurulur), title (en çok 300 karakter), description ve yorumlar en çok 4000 karakter, \
                  topicType (yoksa Issue), status (yoksa Open), priority, labels, author, date (YYYY-AA-GGTss:dd:ss, \
                  bölgeli ya da UTC; yoksa şimdi, UTC), assignedTo, objects (model dosyasındaki IFC GlobalId'leri, en \
                  çok 1000), comments (author, date yoksa konunun, text). Nesneli konunun bir bakışı olur: nesneleri \
                  seçer, öbürleri görünür kalır; kamera nesnelerin gövdelerinin kutusuna güneybatıdan ve yukarıdan \
                  60° görüş açısıyla bakar (dosyanın dünya koordinatında, metre). Nesneli konu için model (mutlak \
                  .ifc) gerekir; konunun başlığı dosyayı ve projesinin GlobalId'sini anar. Çıktı: yol, konu ve bakış \
                  sayısı, konuların GUID'leri. Retler: invalid_file_path (path ya da model), file_exists, \
                  invalid_bcf_topic (alanın yoluyla), ifc_unreadable, ifc_object_not_found, ifc_no_body."
            .into(),
        aliases: vec!["bcfyaz".into(), "bcfexport".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Taşınan duvar".into(),
            input: json!({ "path": "/veri/sorunlar.bcf", "model": "/veri/bina-r2.ifc", "topics": [
                { "title": "Duvar 50 cm taşınmış", "author": "mimar@buro", "objects": ["01alMXGa9m080000000007"] }
            ] }),
            output: None,
        }],
        ..types::of(crate::CAD_BCF_WRITE)
    }
}

fn cad_bcf_read() -> CommandDescriptor {
    CommandDescriptor {
        title: "BCF sorunlarını oku".into(),
        summary: "BCF 3.0 ya da 2.1 dosyasının (path mutlak, .bcf ya da .bcfzip) konularını okur; hiçbir şey yazmaz. \
                  Her konu dosyada yazıldığı gibi: guid, tür, durum, başlık, öncelik, etiketler, tarih ve yazar, \
                  değiştirilme günü, kime atandığı, açıklama, başlığın andığı dosyalar, yorumlar (guid, gün, yazar, \
                  metin, bakış) ve bakışlar (seçilen nesnelerin GlobalId'leri, öbürlerinin görünürlüğü ve istisnaları, \
                  kamera: perspective görüş açısıyla ya da orthogonal gösterdiği yükseklikle, göz, yön, yukarı, en \
                  boy oranı; 2.1'de kamerasız olabilir; görüntünün adı). Konular klasörlerinin adına göre sıralı. \
                  objects: bakışların seçtiği nesneler GlobalId'lerine göre birer kez; model (mutlak .ifc) verilmişse \
                  dosyadaki nesnesi (sınıf, ad); GlobalId KentOS'un çizimin bir nesnesi için yazdığıysa ve çizimde \
                  varsa o nesnenin kalıcı kimliği (uid). Retler: invalid_file_path, bcf_unreadable, ifc_unreadable."
            .into(),
        aliases: vec!["bcfoku".into(), "bcfimport".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Gelen sorunlar".into(),
            input: json!({ "path": "/veri/sorunlar.bcf", "model": "/veri/bina-r2.ifc" }),
            output: None,
        }],
        ..types::of(crate::CAD_BCF_READ)
    }
}
