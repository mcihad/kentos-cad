//! The catalog's descriptors of the files a drawing is written to and read from (docs/adr/0253 §10): exports,
//! imports, packages, publishing. In the catalog's order.

use super::*;
use serde_json::json;

pub(super) fn descriptors() -> Vec<CommandDescriptor> {
    vec![
        file_package(),
        file_export_table(),
        file_export_dxf(),
        file_export_dwg(),
        file_exchange_check(),
        file_exchange_matrix(),
        file_recover(),
        file_export_block(),
        file_export_pdf(),
        file_preflight_sheets(),
        file_publish_sheets(),
        file_publish_status(),
        file_review_package(),
    ]
}

// The project with the files it uses, in one folder (docs/adr/0506).
fn file_package() -> CommandDescriptor {
    CommandDescriptor {
        title: "Paketle".into(),
        summary: "Projeyi kullandığı dosyalarla path klasörüne toplar, başka bilgisayarda açılsın diye: klasörde proje dosyası (name, yoksa çizimin adı) ve veri/ altında bağlı resimlerin (dünya dosyalarıyla), bağlı tabloların, dış başvuru kaynaklarının ve eklerin kopyaları; her dosya bir kez, aynı adlılar numaralanarak. \
                  Projedeki bağlar kopyalara yazılır: bağlı dosyalar klasöre göre göreli (veri/…). Göreli bağlar from klasöründen okunur. \
                  Adres ve yerinde olmayan dosya kopyalanmaz; bağları olduğu gibi kalır, package_left her birini söyler. Parola ve belirteç projede olmadığından pakete girmez. \
                  Önceki projelerin bağlı katmanlarının kaynağı kopyalanmaz, bağı olduğu gibi kalır (package_left: kept ya da database). \
                  leaveOut pakete girmeyecekleri söyler: bir nesnenin kalıcı kimliği (dosyaları kopyalanmaz) ya da xref:<ad> (dış başvurunun kaynağı kopyalanmaz); package_left excluded der, var olmayanı gösteren öğe invalid_input. \
                  Klasör bütün yapılır ya da hiç: geçici adla yazılır, her kopya geri okunup SHA-256'sı karşılaştırılır, proje dosyası doğrulanır, sonra tek adımla yerine konur; path var olan ve boş olmayan bir klasörse reddedilir (file_exists). Cevabın resources'ı çizimin ve dış başvurularının kullandığı her yazı stili yüzünü, SHX şekil dosyasını, çizgi tipini, tarama desenini ve baskı profilini nasıl taşıdığıyla söyler: builtIn (KentOS'la gelir), embedded (proje dosyasında), carried (yalnız pakete kopyalanan dış başvuru kaynağında; bu çizimde yok), substituted (yerine başka yüzle çizilir) ya da missing; kimin kullandığı (users) ve nesne sayısıyla; eksik ve yalnız kaynakta olanlar package_resources uyarısıdır, paket.json'a da yazılır. exchange istenince paketin nesneleri açık biçimlerde de devir/ altına yazılır (biçimler boşsa hepsi: DXF): her dosya teslim edildiği hâliyle KentOS'un okuyucusuyla geri okunur, destek matrisi ve her biçimin denetimi cevabın ve paket.json'un exchange'ine, matrisin Türkçesi devir/devir-raporu.csv'ye yazılır; korunmayan özellikler export_losses uyarısıdır. Proje dosyası kaynaktır. plan yazmadan yazılacak olanı söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["paketle".into(), "package".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Teslim klasörü".into(),
            input: json!({ "path": "/teslim/konut-proje", "name": "konut", "from": "/is/konut" }),
            output: None,
        }, CommandExample {
            title: "Bir dış başvurunun kaynağı dışarıda kalır".into(),
            input: json!({ "path": "/teslim/konut-paket", "from": "/is/konut", "leaveOut": ["xref:vaziyet"] }),
            output: None,
        }],
        ..types::of(crate::FILE_PACKAGE)
    }
}

// A table's cells as a workbook (docs/adr/0733 §7).
fn file_export_table() -> CommandDescriptor {
    CommandDescriptor {
        title: "Tabloyu dosyaya yaz".into(),
        summary: "Bir tablonun (uid: mimari çizelge, blok çizelgesi, dosyadan ya da elle yazılmış tablo) hücrelerini yolun uzantısına göre CSV, XLSX ya da ODS olarak yazar; ilk satır sütunların adları. \
                  Çizelge belgenin şimdi yazdığı gibidir: groups (varsayılan true) grup başlıklarını, ara toplamları ve genel toplamı da yazar, false yalnız veri satırlarını. \
                  numbers shown (varsayılan) sayıları çizelgede görüldüğü gibi projenin basamağıyla, exact hesaplanan sayıları çizimden yeniden okuyup 15 anlamlı basamağa yuvarlayarak yazar; nesnelere yazılan sütunlar (numara, ad, tür, kaplama, öznitelik) iki kipte de yazıldığı gibidir, yuvarlanmaz. \
                  Cevabın notes'u kipi ve yazıcının dediklerini (15 basamağı aşan değer metin yazıldı gibi) söyler. Bütün yazılır ya da hiç; plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir."
            .into(),
        aliases: vec!["tabloyaz".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kapı çizelgesini XLSX'e, ara toplamlarıyla".into(),
            input: json!({ "path": "/veri/kapilar.xlsx", "uid": "01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e70", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_TABLE)
    }
}

fn file_export_dxf() -> CommandDescriptor {
    CommandDescriptor {
        title: "DXF dışa aktar".into(),
        summary: "Çizimi DXF R2007 dosyası olarak yazar: bütün nesneler ya da layers'ın katmanlarındakiler, katmanlarıyla; DXF'in tutamadıkları KentOS verisiyle. \
                  Dosya yarım kalmaz: geçici adla yazılır, diske indirilir, geri okunup denetlenir, sonra tek adımda yerine konur; eski dosya ancak yenisi tamsa gider. overwrite verilmezse var olan dosya reddedilir (file_exists). \
                  plan dosyayı yazmadan yazılacak olanı söyler (nesneler, katmanlar, baytlar, yazıcının raporu). Çizimi değiştirmez ve geri alma adımı değildir: çizimin geri alması dosyayı geri almaz. Çoklu çizginin genişlik/yay/kot kaybı varsayılan olarak polyline_geometry_loss ile reddedilir; yalnız allowPolylineLoss=true kayıp raporuyla yaklaşık dönüşümü kabul eder."
            .into(),
        aliases: vec!["dxf".into(), "dxfout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bütün çizim".into(),
            input: json!({ "path": "/tmp/kat-plani.dxf", "overwrite": true }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_DXF)
    }
}

fn file_export_dwg() -> CommandDescriptor {
    CommandDescriptor {
        title: "DWG dışa aktar".into(),
        summary: "Çizimi seçilen binary DWG biçiminde yazar (version: AC1014, AC1015, AC1018, AC1021, AC1024, AC1027 veya varsayılan AC1032). Ürün yılı binary biçim yılı değildir. acadrust kodeğiyle (MPL-2.0) bellekte dönüştürür, kullanılan sürüm raporun codec bilgisindedir; dosya dışarı gönderilmez: bütün nesneler, uids ile seçilenler ya da layers'ın katmanlarındakiler, katmanlarıyla; DWG'in tutamadıkları KentOS verisiyle. \
                  Dosya yarım kalmaz: geçici adla yazılır, diske indirilir, geri okunup denetlenir, sonra tek adımda yerine konur; eski dosya ancak yenisi tamsa gider. overwrite verilmezse var olan dosya reddedilir (file_exists). \
                  plan dosyayı yazmadan yazılacak olanı söyler (nesneler, katmanlar, baytlar, yazıcının raporu). Çizimi değiştirmez ve geri alma adımı değildir: çizimin geri alması dosyayı geri almaz. Çoklu çizginin genişlik/yay/kot kaybı varsayılan olarak polyline_geometry_loss ile reddedilir; yalnız allowPolylineLoss=true kayıp raporuyla yaklaşık dönüşümü kabul eder."
            .into(),
        aliases: vec!["dwg".into(), "dwgout".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bütün çizim".into(),
            input: json!({ "path": "/tmp/kat-plani.dwg", "overwrite": true, "version": "AC1032" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_DWG)
    }
}

// Dışa aktarma kaybı denetimi (docs/adr/1660).
fn file_exchange_check() -> CommandDescriptor {
    CommandDescriptor {
        title: "Dışa aktarma kaybı denetimi".into(),
        summary: "Çizimi (layers boşsa biçimin yazıcısının varsayılan katmanlarını) seçilen değişim biçimine (dxf) KentOS'un yazıcısıyla geçici bir dosyaya yazar, KentOS'un aynı biçim okuyucusuyla çizimin boş bir kopyasına (ayarlar ve katmanlar; nesne, blok tanımı ve ilişki olmadan: geri okunanlar okuyucunundur) geri okur ve nesne nesne karşılaştırır; dosya silinir, açık çizim değişmez. \
                  Eşleme: kalıcı kimliği aynı olan, yoksa sınıfı (nokta, çizgi, alan) aynı ve kutu merkezi en yakın nesne. \
                  Sayısal (numeric): geri okunan her köşenin özgün geometriye uzaklığı (çizgi, yay, daire kesin; elips, eğri, NURBS 1024 parçalık çevreyle), köşe sayısı aynıysa kot ve ölçü farkı, uzunluk ve alan farkı; en büyükleri, en büyük kaymanın nesnesi ve toleransı (metre, varsayılan 0,001) aşanların sayısı. \
                  Anlamsal (losses): notWritten (türüne göre), kindChanged (circle → polygon gibi), chorded (eğri kirişe döndü), zLost, zAdded, mLost, attrLost, attrChanged, attrAdded (öznitelik adıyla), styleLost (color, lineWeight, symbol), identityLost (kalıcı kimlik korunmadı), extra (eşleşmeyen geri okunan), blockChanged (blok başka tanımla geri okundu: ad, taban, nesnelerin türü ve yeri, ekin ölçeği, dönüklüğü, aynası; blok adıyla), tableChanged (tablonun cells, sizes ya da merges'i değişti), relationLost (yazılan katmanlar arasındaki proje ilişkisi geri okunmadı ya da anahtarı ana nesneye ulaşmıyor; ilişkinin adıyla); her biri sayısı ve özgün nesnelerin kimlikleriyle (en çok 100). Yazıcının ve okuyucunun uyarıları writer ve reader'da. \
                  Sonuç KentOS'un yazıcısıyla okuyucusunun birlikte yaptığıdır; başka bir programın okuduğu kendisinindir. \
                  Retler: invalid_tolerance, layer_not_found (layers[i]), yazıcının kendi reddi (export.<alan>), exchange_unreadable, file_unwritable."
            .into(),
        aliases: vec!["aktarmakaybi".into(), "kayipraporu".into(), "roundtrip".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Çizimin DXF gidiş-dönüşü".into(),
            input: json!({ "format": "dxf" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXCHANGE_CHECK)
    }
}

// Destek matrisi (docs/adr/1880).
fn file_exchange_matrix() -> CommandDescriptor {
    CommandDescriptor {
        title: "Destek matrisi".into(),
        summary: "Çizimi istenen biçimlerin (formats; boşsa hepsi: dxf) her biriyle file.exchange.check'in gidiş-dönüşünden geçirir (layers ve tolerance onunki gibi) ve her biçimin neyi koruduğunu, yaklaşıklaştırdığını, dönüştürdüğünü, eklediğini ya da kaybettiğini satır satır verir: objects (yazılmayan nesneler, türleriyle), kinds (circle → polygon), curves (kirişe dönen eğriler), z (kaybolan, yoksa eklenen kot), m, attributes (kaybolan, yoksa değişen, yoksa eklenen; adlarıyla), style, identity (kalıcı kimlik), position (toleransı aşan köşeler; en büyük kayma), extra (eşleşmeyen geri okunan), blocks ve tables (yazılmayan ekler ya da tablolar kaybolur, başka türe dönen ya da değişen dönüşür), relations (geri okunmayan proje ilişkileri, adlarıyla). Hücre: format, state (kept, approximated, converted, added, lost), count, detail. Her biçimin denetim cevabı da checks'te. Açık çizim değişmez. \
                  Retler: file.exchange.check'inkiler (invalid_tolerance, layer_not_found, yazıcının kendi reddi, exchange_unreadable, file_unwritable), biçimin yolu formats[i] altında."
            .into(),
        aliases: vec!["destekmatrisi".into(), "bicimmatrisi".into(), "exchangematrix".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Çizimin destek matrisi".into(),
            input: json!({}),
            output: None,
        }],
        ..types::of(crate::FILE_EXCHANGE_MATRIX)
    }
}

// Kurtar (docs/adr/1013), held by fixtures/commands/v1/file.recover.json.
fn file_recover() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bozuk çizimi kurtar".into(),
        summary: "Normal okuyucunun açmadığı bir .kcad dosyasından (path) okunabilen her şeyi ayrı bir kopyaya yazar (target; verilmezse kaynağın yanında <ad>-kurtarilan.kcad). Kaynak yalnız okunur, üzerine hiçbir zaman yazılmaz; kopya var olan bir dosyanın üzerine yazılmaz (file_exists). \
                  Özeti tutmayan, kesik ya da sonunda fazla baytı olan dosya da okunur; yük kesildiği yere kadar okunur. Kurtarılan her parça normal okuyucunun bütün kurallarından geçer: okunmasını engelleyen çizim bölümü (document.<anahtar>) ve tek başına okunmayan nesne (entities[i], kalıcı kimliğiyle) çıkarılır, okuyucunun kendi koduyla ve sözüyle lost'ta listelenir. Kesik dosyada kaybolan zorunlu bölümler (ayarlar, etkin katman) boş çizimin değeriyle konur ve söylenir: koordinat sistemi bilinmez, yeniden atanmalıdır. \
                  Sağlam okunan dosya whole: true ile söylenir, kopya yazılmaz. plan yazmadan söyler. Açık çizimi değiştirmez, geri alma adımı değildir. \
                  Retler: invalid_file_path, file_not_found, file_exists, kcad_unrecoverable, file_unwritable."
            .into(),
        aliases: vec!["kurtar".into(), "recover".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Bozuk çizimin kurtarılan kopyası".into(),
            input: json!({ "path": "/tmp/pafta.kcad" }),
            output: None,
        }],
        ..types::of(crate::FILE_RECOVER)
    }
}

// WBLOCK (docs/adr/0316 §3).
fn file_export_block() -> CommandDescriptor {
    CommandDescriptor {
        title: "Bloğu dosyaya yaz".into(),
        summary: "Bir bloğu (block) ya da kalıcı kimlikleriyle verilen nesneleri (uids) yeni bir .kcad çizimi olarak yazar: kullandıkları katmanlar, iç içe bloklar, stiller, kitaplık öğeleri ve proje ayarlarıyla. \
                  base çizimin başlangıcına (0, 0) gelir; blokta verilmezse bloğun taban noktasıdır, nesnelerde verilmezse nesneler yerinde kalır. Bloğun kendi katmanındaki nesneler 0 katmanına yazılır. \
                  Dosya yarım kalmaz: geçici adla yazılır, geri okunup denetlenir, tek adımda yerine konur; overwrite verilmezse var olan dosya reddedilir (file_exists). \
                  plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir. Dosyadan blok almak file.import.block'tur."
            .into(),
        aliases: vec!["wblock".into(), "blokyaz".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Interactive,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kapı bloğu kendi dosyasına".into(),
            input: json!({ "path": "/tmp/kapi-90.kcad", "block": "01925f3e-7c1c-7b22-8d33-4c5e6f708192" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_BLOCK)
    }
}

fn file_export_pdf() -> CommandDescriptor {
    CommandDescriptor {
        title: "PDF olarak yazdır".into(),
        summary: "Projenin pafta kitabını PDF olarak yazar: sheets'teki paftalar (yoksa hepsi, kitabın sırasıyla), her biri bir sayfa; projenin sistemi transverse Mercator ise GeoPDF. \
                  Vektör haritaların yazıları aranabilir kalır; zengin stiller seçili dpi ile resme çevrilir, notes nedeni ve çözünürlük sınırını söyler. Pafta çekirdeğinin bulguları findings içindedir. Dosya DXF'teki gibi yarım kalmadan yazılır; overwrite verilmezse var olan dosya reddedilir. \
                  plan yazmadan söyler. Çizimi değiştirmez ve geri alma adımı değildir: çizimin geri alması dosyayı geri almaz."
            .into(),
        aliases: vec!["pdf".into(), "yazdir".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![CommandRequirement::Document],
        undo: CommandUndo::None,
        cost: CommandCost::Job,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Kitabın bütün paftaları".into(),
            input: json!({ "path": "/tmp/paftalar.pdf" }),
            output: None,
        }],
        ..types::of(crate::FILE_EXPORT_PDF)
    }
}

fn file_preflight_sheets() -> CommandDescriptor {
    CommandDescriptor {
        title:"Baskı öncesi tam denetim".into(),summary:"Dosya yazmadan pafta yerleşimini, fontları, kaynakları, açıklama ilişkilerini, görünüm kilidini ve nihai fiziksel resim çözünürlüğünü denetler. Yerel kaynaklar gerçek PDF hattında okunur; desteklenmeyen görünür içerik açık hata olarak bildirilir. Plan/execute aynı salt okuma raporudur; iptal edilebilir.".into(),aliases:vec!["PAFTADENETLE".into()],effect:CommandEffect::Query,headless:true,requires:vec![CommandRequirement::Document],undo:CommandUndo::None,cost:CommandCost::Job,capabilities:None,examples:vec![CommandExample{title:"Kitabın tamamını denetle".into(),input:json!({}),output:None}],
        ..types::of(crate::FILE_PREFLIGHT_SHEETS)
    }
}

fn file_publish_sheets() -> CommandDescriptor {
    CommandDescriptor {
        title:"Paftaları toplu yayınla".into(),
        summary:"Seçilen paftaları açık sırasıyla tek veya ayrı PDF olarak yeni/boş bir teslim klasörüne yayınlar. Ayrı dosyalarda {index}, {sheet}, {id} ad şablonu; çakışan adlara sabit sayısal ek. Her pafta kendi dpi ayarını korur; açık dpi bütün yayın için geçerlidir. plan dosya yazmadan çıktı adlarını, kaynak pinini ve pafta bazlı kaynak/ön denetim raporunu verir; hatalı set yayınlanmaz. Bütün klasör tek seferde görünür olur; iptalde kısmi teslim bırakılmaz. İş ilerlemesi sayfa sınırlarında güncellenir. yayin.json çıktı özetlerini, kaynak sürümünü ve her sayfanın kaynak nesnelerini içerik özetleriyle taşır; çizimin geri alması teslim dosyalarını kaldırmaz. previous ile önceki bir teslimin güncellemesi yeni klasöre yayınlanır: sayfası aynı çizen ve PDF'i teslim edilen baytları taşıyan pafta baytı baytına ve kendi tarihiyle kopyalanır (carried), öbürleri bugünün tarihiyle yeniden üretilir; önceki teslim olduğu gibi kalır. Değişip revizyonu ilerletilmeyen paftaya revision_unchanged uyarısı. Yalnız ayrı PDF'lerle, devam ettirilebilir yayın olmadan; geo, layers, dpi ya da bağlı resimler önceki teslimdekinden başkaysa hiçbir sayfa kopyalanmaz. bim ile BIM ruhsat paketi (Dijital Proje Yön. Md. 9/1, 15): aynı sabitlenmiş çizimden binanın IFC modeli (EK-2 adıyla) ve model kalite kontrol formunun kaydı (kalite-kontrol-formu.json) paftaların yanına yazılır; model klasörden geri okunur, standart kural paketi (dijital-proje) paftaları, paketi, formun 21 sorusunu ve müellifin answers ile verdiği cevapları denetler; kalan her bulgu (cevapsız ya da Hayır cevaplı soru dahil) hatadır ve hiçbir şey yayımlanmaz. Rapor beş sonucu (okunuyor, şema, Türkiye profili, model ile pafta uyumu, idare kabulü) ve formun satırlarını ayrı verir; teslim listesi modeli ve formu da sayar. PDF/A ve ayrı PDF'ler ister; Python yoksa bim_rule_unavailable.".into(),
        aliases:vec!["PAFTAYAYINLA".into()],effect:CommandEffect::Query,
        headless:true,requires:vec![CommandRequirement::Document],undo:CommandUndo::None,cost:CommandCost::Job,
        capabilities:None,
        examples:vec![CommandExample{title:"Paftaların tamamı, ayrı PDF dosyaları".into(),input:json!({"path":"/tmp/pafta-teslimi","mode":"separate","naming":"{index}-{sheet}"}),output:None},CommandExample{title:"Önceki teslimin güncellemesi: yalnız değişen paftalar yeniden üretilir".into(),input:json!({"path":"/tmp/pafta-teslimi-2","mode":"separate","previous":"/tmp/pafta-teslimi"}),output:None}],
        ..types::of(crate::FILE_PUBLISH_SHEETS)
    }
}

// Yayın durumu (docs/adr/1090 §6): a delivery against the drawing now, page by page.
fn file_publish_status() -> CommandDescriptor {
    CommandDescriptor {
        title:"Yayın durumu".into(),
        summary:"Bir teslim klasörünün son yayınını çizimin şimdiki hâliyle sayfa sayfa karşılaştırır; dosya yazmaz. Her paftanın sayfası başlık bağlamı (kullanıcı, tarih) olmadan yeniden çizilir ve içerik özeti yayındakiyle karşılaştırılır: current (aynı), stale (değişti; yeniden yayınlayın), failed (şimdi üretilemiyor), fileChanged (teslim edilen PDF eksik ya da değişmiş), removed (kitapta yok), unpublished (yayında yok), unknown (özetsiz eski yayın). Çizimin şimdiki kaynak pini (current) ile yayının kaynağı (published) ayrı verilir; stale yeniden üretilecek paftaları yayın sırasıyla listeler ve file.publish.sheets'in sheets girdisine olduğu gibi verilir. Durdurulan ya da başarısız devam edilebilir bir yayın (resumable) için stopped: neden, bitmiş ve kalan sayfalar, bulgular ve resume ile devam edilip edilemeyeceği. Her sayfanın teslim tarihi (date) ve kaynaklarının teslimden beri değişimi (changes): içeriği değişen, sayfaya giren ve sayfadan çıkan nesneler kalıcı kimlikleriyle, paftanın kendi kaydının değişip değişmediği ve değişen proje parçaları (settings, layers, styles, blocks, book, resources).".into(),
        aliases:vec!["YAYINDURUMU".into()],effect:CommandEffect::Query,
        headless:true,requires:vec![CommandRequirement::Document],undo:CommandUndo::None,cost:CommandCost::Job,
        capabilities:None,
        examples:vec![CommandExample{title:"Teslim klasörünün güncelliği".into(),input:json!({"path":"/tmp/pafta-teslimi"}),output:None}],
        ..types::of(crate::FILE_PUBLISH_STATUS)
    }
}

// Gelen paketi incele (docs/adr/8104): the administration's review of a package as it came.
fn file_review_package() -> CommandDescriptor {
    CommandDescriptor {
        title: "Gelen paketi incele".into(),
        summary: "İdarenin inceleyeni için: gelen paketi (yayın klasörü: yayin.json, PDF/A paftalar, IFC modeli, model \
                  kalite kontrol formu; ya da başka bir programın yazdığı tek bir .ifc) müellifin çizimi olmadan okur \
                  ve katman katman denetler; hiçbir şey yazmaz. Olgular dosyaların kendisinden ölçülür, kararı \
                  dijital-proje paketinin kuralı (dijital_proje.inceleme) verir. Katmanlar: paket (listedeki her dosya \
                  var mı, baytı ve SHA-256'sı listedeki mi, listede olmayan dosya, model, pafta ve form var mı), pafta \
                  (PDF/A-2 kimliği ve ISO 19005-2 kuralları, yalnız görüntüden oluşan taranmış sayfa, paftanın içindeki \
                  kaynağın çizim revizyonu paketinkiyle aynı mı), model (okunuyor mu, şema, EK-9 formunun dosyadan \
                  cevapladığı sorular ve zorunlu alanlar; bulgu nesneleri GlobalId'leriyle), konum (modelin koordinat \
                  sistemi system ile verilen idarenin sistemi ve dilimi mi; system verilmezse değerlendirilmez), form \
                  (müellifin cevabı dosyadan ölçülenle aynı mı, form teslim edilen modelin mi). Çıktı: dosyalar (ad, \
                  tür, listede mi), modelin adı, katmanlar (tutuyor mu, söz), bulgular (katman, kod, hata mı, ileti, \
                  onarım, dayanak, dosya, nesneler) ve formun 21 satırı (müellifin cevabı, KentOS'un, uyuşuyor mu). \
                  Retler: invalid_file_path, review_rule_unavailable (Python yok)."
            .into(),
        aliases: vec!["PAKETINCELE".into(), "GELENPAKET".into()],
        effect: CommandEffect::Query,
        headless: true,
        requires: vec![],
        undo: CommandUndo::None,
        cost: CommandCost::Job,
        capabilities: None,
        examples: vec![CommandExample {
            title: "Gelen ruhsat paketi, idarenin sistemi TUREF / TM33".into(),
            input: json!({"path": "/gelen/260123", "system": 5255}),
            output: None,
        }],
        ..types::of(crate::FILE_REVIEW_PACKAGE)
    }
}
