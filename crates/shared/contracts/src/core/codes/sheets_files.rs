//! The sheet book and the sheet core's refusals, the change set, files and the atlas.
//!
//! A part of the codes' table (`codes.rs`), in the table's order.

codes! {
    SHEETS_FILES_CODES;
    // ── The sheet book (docs/adr/0252 §2) and the sheet core's refusals ─
    /// No operation given.
    NO_OPERATIONS = "no_operations", Failed, false, "Hiç işlem verilmedi.";
    /// An operation the sheet core does not read.
    INVALID_OPERATION = "invalid_operation", Failed, false, "Pafta çekirdeği bu işlemi okumuyor.";
    /// The project's sheet book is one the sheet core cannot read.
    BOOK_UNREADABLE = "book_unreadable", Failed, false, "Projenin pafta kitabı çekirdeğin okuyamadığı bir kitap; olduğu gibi kalır.";
    /// A sheet the book does not have.
    BAD_DRAWING_INFO = "bad_drawing_info", Failed, false, "Pafta seti alanı geçersiz; uzunluk, boşluk ve alt küme düzeylerini denetleyin.";
    DUPLICATE_SHEET_NUMBER = "duplicate_sheet_number", Failed, false, "Pafta numarası set içinde tekil olmalı; başka bir numara girin.";
    BAD_DRAWING_INDEX = "bad_drawing_index", Failed, false, "Pafta/görünüm dizini altı standart sütun taşımalı.";
    UNKNOWN_SHEET = "unknown_sheet", Failed, false, "Kitapta bu kimlikte pafta yok.";
    /// An item the book does not have.
    UNKNOWN_ITEM = "unknown_item", Failed, false, "Kitapta bu kimlikte öğe yok.";
    /// A master page the book does not have.
    UNKNOWN_MASTER = "unknown_master", Failed, false, "Kitapta bu kimlikte ana sayfa yok.";
    /// An id the book or the operation already has.
    DUPLICATE_ID = "duplicate_id", Failed, false, "Bu kimlik kitapta ya da işlemde zaten var.";
    /// An operation on items given none.
    NO_ITEMS = "no_items", Failed, false, "İşlem için en az bir öğe gerekir.";
    /// An operation's items on different sheets.
    MIXED_OWNERS = "mixed_owners", Failed, false, "Bir işlemin öğeleri aynı paftada (ya da aynı ana sayfada) olmalı.";
    /// A locked item or guide.
    ITEM_LOCKED = "item_locked", Failed, false, "Öğe ya da kılavuz kilitli; önce kilidini açın.";
    /// Ids not one for each item.
    IDS_MISSING = "ids_missing", Failed, false, "Kimlikler her öğeye bir tane değil.";
    /// A master page a sheet uses.
    MASTER_IN_USE = "master_in_use", Failed, false, "Ana sayfa bir paftada kullanılıyor.";
    /// A sheet without a master page.
    NO_MASTER = "no_master", Failed, false, "Bu paftanın ana sayfası yok.";
    /// A new order that does not count every item once.
    BAD_ORDER = "bad_order", Failed, false, "Yeni sıra paftanın öğelerinin hepsini birer kez saymalı.";
    /// A sheet item's colour that is none (the sheet core's, a map's layer override: docs/adr/0314 §1).
    BAD_COLOR = "bad_color", Failed, false, "Pafta öğesinin rengi bir renk değil.";
    /// A sheet item's value its rules refuse (a map's layer override, a layer state's name).
    BAD_VALUE = "bad_value", Failed, false, "Pafta öğesinin değeri kurallarına uymuyor.";
    /// A sheet item's number out of its range (a line weight above 20 mm).
    OUT_OF_RANGE = "out_of_range", Failed, false, "Pafta öğesinin sayısı aralığının dışında.";
    /// A guide the sheet does not have.
    UNKNOWN_GUIDE = "unknown_guide", Failed, false, "Bu kimlikte kılavuz yok.";
    /// A picture an item uses.
    ASSET_IN_USE = "asset_in_use", Failed, false, "Resim bir öğede kullanılıyor.";
    /// A layout variant the book does not have.
    UNKNOWN_VARIANT = "unknown_variant", Failed, false, "Bu kimlikte yerleşim düzeni yok.";
    /// A table that flows into the frame to be removed.
    ITEM_IN_USE = "item_in_use", Failed, false, "Öğe başka bir öğenin taşma çerçevesi; önce onu değiştirin.";
    /// A property patch that does not fit the item.
    BAD_PATCH = "bad_patch", Failed, false, "Özellik yaması öğeye uymuyor.";
    /// An item's kind changed by a patch.
    KIND_CHANGE = "kind_change", Failed, false, "Öğenin türü yamayla değişmez; yeni türde bir öğe ekleyin.";
    /// A grouping against its rules.
    BAD_GROUP = "bad_group", Failed, false, "Gruplama kurallarına uymuyor.";

    /// Forwarded from the shared sheet core.
    SHEET_BAD_CURVE = "bad_curve", Failed, false, "Pafta eğrisinin sayısal tanımı geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_CURVE_TOO_COMPLEX = "curve_too_complex", Failed, false, "Pafta eğrisi çizim toleransında işlem sınırını aşıyor; eğriyi bölün veya çerçeveyi küçültün.";
    /// Forwarded from the shared sheet core.
    SHEET_ASSET_TOO_LARGE = "asset_too_large", Failed, false, "Pafta kaynağı izin verilen bayt sınırını aşıyor.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_ASSET = "bad_asset", Failed, false, "Pafta resim kaynağı, özeti veya baytları geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_ATLAS = "bad_atlas", Failed, false, "Atlas tanımı geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_BINDING = "bad_binding", Failed, false, "Pafta öğesinin veri bağı geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_CONSTRAINT = "bad_constraint", Failed, false, "Pafta öğesinin yerleşim kısıtı geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_CONTINUATION = "bad_continuation", Failed, false, "Tablonun devam çerçevesi geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_FONT = "bad_font", Failed, false, "Pafta yazı tipi tanınmıyor.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_ID = "bad_id", Failed, false, "Pafta öğesinin kimliği geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_LAYOUT = "bad_layout", Failed, false, "Pafta yerleşim tanımı geçersiz.";
    /// Forwarded from the shared sheet core (docs/adr/0716).
    SHEET_BAD_LEVEL = "bad_level", Failed, false, "Haritanın katı boş ya da 128 harften uzun.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_LINK = "bad_link", Failed, false, "Pafta öğesinin başvurduğu öğe uygun değil.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_NAME = "bad_name", Failed, false, "Pafta adı geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_TEMPLATE = "bad_template", Failed, false, "Pafta şablonu geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_VARIABLE = "bad_variable", Failed, false, "Pafta değişkeninin tanımı geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_BAD_VARIABLE_VALUE = "bad_variable_value", Failed, false, "Pafta değişkeninin değeri türüne veya kurallarına uymuyor.";
    /// Forwarded from the shared sheet core.
    SHEET_DUPLICATE_VARIABLE = "duplicate_variable", Failed, false, "Aynı pafta değişkeni birden çok kez verilmiş.";
    /// Forwarded from the shared sheet core.
    SHEET_EMPTY_GROUP = "empty_group", Failed, false, "Pafta grubu boş olamaz.";
    /// Forwarded from the shared sheet core.
    SHEET_GROUP_CYCLE = "group_cycle", Failed, false, "Pafta grupları kendi altına bağlanamaz.";
    /// Forwarded from the shared sheet core.
    SHEET_INVALID_COLUMN_NAME = "invalid_column_name", Failed, false, "Tablo sütununun adı geçersiz.";
    /// Forwarded from the shared sheet core.
    SHEET_MARGINS_TOO_LARGE = "margins_too_large", Failed, false, "Kâğıdın kenar boşlukları kullanılabilir alan bırakmıyor.";
    /// Forwarded from the shared sheet core.
    SHEET_MISSING_ASSET = "missing_asset", Failed, false, "Pafta öğesinin resim kaynağı eksik.";
    /// Forwarded from the shared sheet core.
    SHEET_NEWER_SCHEMA = "newer_schema", Failed, false, "Pafta daha yeni bir şemayla yazılmış; uygulamayı güncelleyin.";
    /// Forwarded from the shared sheet core.
    SHEET_PAGE_ORIENTATION = "page_orientation", Failed, false, "Kâğıdın yönü boyutlarıyla uyuşmuyor.";
    /// Forwarded from the shared sheet core.
    SHEET_PAGE_SIZE_MISMATCH = "page_size_mismatch", Failed, false, "Kâğıdın boyutları seçilen standarda uymuyor.";
    /// Forwarded from the shared sheet core.
    SHEET_RESERVED_ID = "reserved_id", Failed, false, "Pafta kimliği sistem için ayrılmış.";
    /// Forwarded from the shared sheet core.
    SHEET_TEMPLATE_HAS_PLACE = "template_has_place", Failed, false, "Şablon çizime özgü konum taşıyamaz.";
    /// Forwarded from the shared sheet core.
    SHEET_TEMPLATE_TOO_LARGE = "template_too_large", Failed, false, "Pafta şablonu izin verilen boyutu aşıyor.";
    /// Forwarded from the shared sheet core.
    SHEET_UNKNOWN_PAPER = "unknown_paper", Failed, false, "Kâğıt standardı tanınmıyor.";
    /// Forwarded from the shared sheet core.
    SHEET_UNKNOWN_SCHEMA = "unknown_schema", Failed, false, "Pafta şeması tanınmıyor.";

    /// A template answer names no declared variable.
    UNKNOWN_VARIABLE = "unknown_variable", Failed, false, "Şablonda bu adla bir değişken yok.";
    /// The sheet creation options cannot be decoded without loss.
    INVALID_OPTIONS = "invalid_options", Failed, false, "Pafta oluşturma seçenekleri geçersiz ya da bilinmeyen alan taşıyor.";

    /// A shared sheet operation is not valid JSON for its type.
    SHEET_BAD_JSON = "bad_json", Failed, false, "Pafta işlemi türüne uygun JSON değil.";
    /// Fit was given both explicit bounds and object identifiers.
    SHEET_AMBIGUOUS_SOURCE = "ambiguous_source", Failed, false, "Sığdırmak için ya kapsam ya nesne kimlikleri verilmeli.";
    /// The target is not a fixed map frame.
    SHEET_NOT_FIXED_MAP = "not_fixed_map", Failed, false, "Bu işlem sabit görünüm penceresi gerektiriyor.";
    /// Kat planı paftaları with every level asked already on a sheet (docs/adr/0718).
    LEVELS_HAVE_SHEETS = "levels_have_sheets", Failed, false, "Seçilen katların hepsinin planı bir paftada var; yeniden yapmak için Yeniden'i (again) seçin.";
    /// Detay paftaları: a model table's part it does not have (docs/adr/1090 §3).
    TABLE_PART_MISSING = "table_part_missing", Failed, false, "Tablonun bu numarada parçası yok; parçalar 0'dan sayılır.";
    /// Detay paftaları: a paper:model ratio that is not finite, positive or within the denominator's range (docs/adr/1090 §2).
    INVALID_RATIO = "invalid_ratio", Failed, false, "Oranın iki sayısı sonlu ve pozitif, paydası 0,000001 ile 100 000 000 arasında olmalı.";
    /// Detay paftaları: a viewport under 1 mm on the paper at its ratio (docs/adr/1090 §2).
    DETAIL_TOO_SMALL = "detail_too_small", Failed, false, "Detay bu oranda kâğıtta 1 mm'den küçük kalıyor; daha büyük bir ölçek seçin.";
    /// Detay paftaları: a detail larger than the template's empty drawing area (docs/adr/1090 §2).
    DETAIL_DOES_NOT_FIT = "detail_does_not_fit", Failed, false, "Detay şablonun boş çizim alanına bile sığmıyor; daha küçük bir ölçek ya da daha büyük kâğıt seçin.";
    /// Sheet publication: resume asked for a folder without a stopped publication (docs/adr/1090 §7).
    NO_RESUME = "no_resume", Failed, false, "Bu teslim klasörünün durdurulmuş bir yayını yok; yayını baştan başlatın.";
    /// Sheet publication: the drawing, its resources or the options changed since the stopped publication (docs/adr/1090 §7).
    RESUME_STALE = "resume_stale", Failed, false, "Çizim, bağlı kaynakları ya da seçenekler durdurulan yayından sonra değişti; bitmiş sayfalar yeni kaynakla karıştırılmaz, baştan yayınlayın.";
    /// Update publication: `previous` names a folder without a readable publication (docs/adr/1320 §3).
    NO_PREVIOUS = "no_previous", Failed, false, "Önceki teslim klasöründe okunabilir bir yayın (yayin.json) yok; güncellenecek teslimin klasörünü verin.";

    // ── The change set (docs/adr/0253 §8) ───────────────────────────────
    /// No step given.
    NO_STEPS = "no_steps", Failed, false, "Hiç adım verilmedi.";
    /// A step that is a change set itself.
    NESTED_CHANGESET = "nested_changeset", Failed, false, "Değişiklik kümesi iç içe verilemez.";
    /// A step that writes a file: its effect could not be taken back.
    SIDE_EFFECT_IN_CHANGESET = "side_effect_in_changeset", Failed, false, "Dosyaya yazan komut değişiklik kümesine giremez: yan etkisi geri alınamaz.";
    /// A command this host does not run.
    UNKNOWN_COMMAND = "unknown_command", Failed, false, "Bu komut burada çalışmıyor ya da katalogda yok.";
    /// An agent's call that names a field the drawing hides from agents (docs/adr/0743 §1).
    HIDDEN_FIELD = "hidden_field", Failed, false, "Çağrı, çizimin ajandan gizlediği bir alanı anıyor; o alanla süzme, sıralama ve hesap çizimin sahibinindir.";
    /// A command's version this host does not run.
    UNKNOWN_VERSION = "unknown_version", Failed, false, "Komutun bu sürümü burada çalışmıyor.";
    /// Input that does not read as the command's type.
    INVALID_INPUT = "invalid_input", Failed, false, "Girdi komutun türü olarak okunamıyor; kataloğun girdi şemasına bakın.";
    /// A `$name` reference to no earlier step, or to an output it does not have.
    UNKNOWN_REFERENCE = "unknown_reference", Failed, false, "Başvuru önceki bir adımı ya da onun bir çıktısını adlamıyor.";
    /// A model scope (a viewport of a sheet) that the book does not have, or a step whose own scope is another.
    SCOPE_MISMATCH = "scope_mismatch", Failed, false, "Model kapsamı (paftanın bir görünümü) pafta kitabında yok ya da adımın kapsamı kümeninkinden başka; görünümü ve paftayı denetleyin.";
    /// A step under a model scope that is no model edit (a sheet, view, setting, unit, project or plot command).
    MODEL_SCOPE_COMMAND = "model_scope_command", Failed, false, "Bu komut model düzenleme kapsamında kullanılamaz; kapsamsız bir kümede çağırın.";

    // ── Files (docs/adr/0253 §10) ───────────────────────────────────────
    /// A path that is empty, relative, a directory or under no directory.
    INVALID_FILE_PATH = "invalid_file_path", Failed, false, "Dosya yolu boş, göreli ya da bir klasör; ya da klasörü yok.";
    /// A file that exists, and `overwrite` is false.
    FILE_EXISTS = "file_exists", Failed, false, "Dosya var ve üzerine yazılması istenmedi.";
    /// An export over a CAD drawing KentOS did not write, without `replaceSource` (docs/adr/1061 §5).
    SOURCE_OVERWRITE = "source_overwrite", Failed, false, "Var olan dosya KentOS'un yazmadığı bir CAD çizimi; üzerine yazmak için replaceSource da verilmeli.";
    /// A flatten whose objects hold no elevation or measure to remove (docs/adr/1061 §4).
    NOTHING_TO_FLATTEN = "nothing_to_flatten", Failed, false, "Seçilen nesnelerde kaldırılacak kot (Z) ya da ölçü (M) yok.";
    /// The file could not be written or read back.
    /// KentOS's reader of a format refused the file KentOS's writer made for a round trip (docs/adr/1660).
    EXCHANGE_UNREADABLE = "exchange_unreadable", Failed, false, "KentOS'un okuyucusu KentOS'un yazdığı dosyayı okuyamadı; ileti nedenini söyler.";
    FILE_UNWRITABLE = "file_unwritable", Failed, false, "Dosya yazılamadı ya da geri okunduğunda aynı çıkmadı; eski dosya olduğu gibi kaldı.";
    /// A drawing with nothing to write.
    NOTHING_TO_EXPORT = "nothing_to_export", Failed, false, "Çizimde yazılacak nesne yok.";
    /// A project with no sheet to print.
    NO_SHEETS = "no_sheets", Failed, false, "Projenin pafta kitabında pafta yok.";
    /// A file to read that is not there (`file.import.dxf`, docs/adr/0257 §3).
    FILE_NOT_FOUND = "file_not_found", Failed, false, "Okunacak dosya yok.";
    BLOCK_LIBRARY_UNREADABLE = "block_library_unreadable", Failed, false, "Blok kitaplığı okunamadı: kentos.blocks (.kblok) biçiminde değil ya da 16 MiB sınırını aşıyor.";
    KCAD_UNRECOVERABLE = "kcad_unrecoverable", Failed, false, "Dosyadan bir çizim okunamıyor: başlığı ya da çizimin zorunlu bir bölümü bozuk; kurtarılacak bir şey yok.";
    /// A file to import that cannot be read as its format.
    /// An irreversible polyline conversion needs explicit acceptance.
    POLYLINE_GEOMETRY_LOSS = "polyline_geometry_loss", Failed, false, "Çoklu çizginin genişliği, yayı veya kotu kayıpsız aktarılamıyor; seçenekleri düzeltin veya önce plan üzerinde allowPolylineLoss=true ile ayrıntılı kayıp raporunu inceleyin.";
    IMPORT_UNREADABLE = "import_unreadable", Failed, false, "Dosya okunamadı ya da biçimi bozuk; hiçbir şey alınmadı.";
    /// A file that is not of the format it was read as (its first bytes, its root, an archive without the format's file).
    IMPORT_WRONG_FORMAT = "import_wrong_format", Failed, false, "Dosya seçilen biçimde değil; hiçbir şey alınmadı. Dosyanın biçimine uyan içe aktarma komutunu seçin.";
    /// A file of the format in a form the reader does not take (an encoding, a depth past the reader's).
    IMPORT_UNSUPPORTED = "import_unsupported", Failed, false, "Dosya bu biçimde ama KentOS'un okumadığı bir kodlamada ya da yapıda; hiçbir şey alınmadı. Dosyayı desteklenen biçimde kaydedip yeniden deneyin.";
    /// An import option the file's format does not have (an NCZ's unit, scale reference, blocks or closed polylines;
    /// docs/adr/0138).
    IMPORT_OPTION_UNSUPPORTED = "import_option_unsupported", Failed, false, "Bu seçenek bu dosya biçiminde yok; seçeneği vermeyin.";
    UNSUPPORTED_CAD_FORMAT = "unsupported_cad_format", Failed, false, "Dosya seçilen CAD biçiminde değil; doğru içe aktarma komutunu kullanın.";
    UNSUPPORTED_CAD_ENCODING = "unsupported_cad_encoding", Failed, false, "CAD dosyasının ikili/metin kodlaması desteklenmiyor; desteklenen ASCII DXF biçiminde kaydedin.";
    UNSUPPORTED_CAD_VERSION = "unsupported_cad_version", Failed, false, "CAD dosyasının binary biçim sürümü desteklenmiyor; kaynak yazılımda desteklenen biçimde kaydedin.";
    CAD_FILE_TOO_LARGE = "cad_file_too_large", Failed, false, "CAD dosyası ya da aktarma verisi 256 MiB sınırını aşıyor; dosyayı bölün.";
    /// An import with no object to take: the file holds none, or every layer was left out.
    NOTHING_TO_IMPORT = "nothing_to_import", Failed, false, "Dosyada ya da seçilen katmanlarında alınacak nesne yok.";
    /// A CAD file whose blocks are taken names no unit and none was given (`file.import.block`, docs/adr/0726 §2):
    /// nothing comes in at a size nobody chose.
    SOURCE_UNIT_UNKNOWN = "source_unit_unknown", Failed, false, "Dosya birimini bildirmiyor; blokların boyu bilinmeden alınmaz. Dosyanın birimini (sourceUnit: mm, cm, m, in, ft) verin.";
    /// The file declares no unit (or a code no one defines): its numbers were taken in the project's unit (docs/adr/0257 §1).
    UNIT_ASSUMED = "unit_assumed", Warning, false, "Dosya birim bildirmiyor; değerler ölçeklenmeden projenin biriminde (sistemli projede metre) sayıldı.";
    /// A project with a coordinate system read a file declaring another unit as metres.
    UNIT_IGNORED = "unit_ignored", Warning, false, "Dosya başka bir birim bildiriyor; koordinat sistemi olan proje onu metre okudu, değerler ölçeklenmedi.";
    /// Blocks whose unit is another than the file's (docs/adr/0257 §2).
    BLOCK_UNITS_DIFFER = "block_units_differ", Warning, false, "Bazı blokların birimi dosyanınkinden başka; yerleştirmelerin ölçeği oranı taşır.";
    /// What the reader could not take (the report says each).
    IMPORT_LOSSES = "import_losses", Warning, false, "Okuyucu dosyanın bazı nesnelerini ya da özelliklerini alamadı; rapor nedenlerini söyler.";
    /// The file's coordinate system is not the project's, and moving was not asked (docs/adr/0502).
    CRS_MISMATCH = "crs_mismatch", Failed, false, "Dosyanın koordinat sistemi projeninkinden başka; çevirmeyi isteyin ya da projeyi o sistemde açın.";
    /// A key the source gives more than one row, with `duplicates: stop` (docs/adr/0628 §5).
    DUPLICATE_KEY = "duplicate_key", Failed, false, "Kaynakta aynı anahtar birden çok satırda; ilkini almak ya da hiçbirini almamak için duplicates verin.";
    /// A finding's lasting key no finding of the drawing as it is now has (docs/adr/0589, 0732).
    FINDING_NOT_FOUND = "finding_not_found", Failed, false, "Çizimin bugünkü denetiminde bu anahtarla bulgu ya da istisna yok; önce denetleyin (cad.topology.check, cad.arch.audit).";
    /// An exception whose finding changed since it was marked: its objects' geometry (docs/adr/0589 §3), or its words
    /// and place (docs/adr/0732 §3).
    EXCEPTION_LAPSED = "exception_lapsed", Warning, false, "İstisna verildikten sonra bulgu değişti (nesnelerinin geometrisi ya da ölçüsü); bulgu yeniden açık.";
    /// A processing input read from its source holds more records than a run takes in memory (docs/adr/0592 §1).
    INPUT_TOO_LARGE = "input_too_large", Failed, false, "Kaynaktan okunacak kayıt bir çalıştırmanın alabileceğinden çok; süzgeçle ya da kutuyla daraltın.";
    /// Eğimle kot ver (docs/adr/1290): no start elevation given and the start vertex has none; for the high or low point
    /// (docs/adr/3380), no end elevation given and the end vertex has none.
    ELEVATION_MISSING = "elevation_missing", Failed, false, "Başlangıç ya da bitiş köşesinin kotu yok; o kotu verin.";
    NOT_A_PARCEL = "not_a_parcel", Failed, false, "Nesne bir alan değil; parsel alan denetimi alanları denetler.";
    // ── İmar planı yollarından (docs/adr/9255) ──────────────────────────
    /// Kodla çiz: a code no class of the profile has; its points are left as they are.
    UNKNOWN_CODE = "unknown_code", Warning, false, "Profilin hiçbir sınıfında olmayan saha kodu; noktaları olduğu gibi bırakıldı.";
    /// A drawing compared with a state of its history that is not there: no steps back asked, or more than it holds (docs/adr/0576).
    NO_SUCH_STEP = "no_such_step", Failed, false, "Geri alma geçmişi bu kadar adım tutmuyor; 1 ile geçmişin adım sayısı arasında bir sayı verin.";
    /// A list limit out of its range (docs/adr/0576).
    INVALID_LIMIT = "invalid_limit", Failed, false, "Liste sınırı 1 ile 1 000 000 arasında bir tam sayı olmalı.";
    /// The database cannot be reached, refuses the login, or this host has no provider for it (docs/adr/0505).
    SOURCE_UNREACHABLE = "source_unreachable", Failed, false, "Veritabanına ulaşılamadı ya da bu ortamda onun sağlayıcısı yok.";
    /// An area a bound layer cannot hold (docs/adr/0510).
    INVALID_EXTENT = "invalid_extent", Failed, false, "Alan sınırı geçerli değil ya da bu bağda olmaz; ileti nedenini söyler.";
    /// A processing tool not among İşlemler's (docs/adr/0508).
    UNKNOWN_TOOL = "unknown_tool", Failed, false, "Böyle bir işlem aracı yok; araçların listesi cad.processing.tools'ta.";
    /// Links Paketle did not copy: a missing file, a database's table, an address (docs/adr/0506).
    PACKAGE_LEFT = "package_left", Warning, false, "Bazı bağlar pakete kopyalanmadı (yerinde olmayan dosya, veritabanı, adres ya da yerine başka yüzle çizilen yazı tipi); bağlar olduğu gibi kaldı.";
    /// Resources the drawing or its references draw with that nothing in the package defines, or only a reference's
    /// source does (docs/adr/1111 §2).
    PACKAGE_RESOURCES = "package_resources", Warning, false, "Çizimin ya da dış başvurularının kullandığı bazı çizgi tipi, SHX şekil dosyası, tarama deseni, yazı stili ya da baskı stili pakette tanımlı değil ya da yalnız dış başvurunun kaynak dosyasında var; yanıtın resources bölümü hangileri olduğunu ve kimin kullandığını söyler. Eksikleri projeye ekleyip yeniden paketleyin.";
    /// Objects a file format has no place for, or written approximately (docs/adr/0502).
    EXPORT_LOSSES = "export_losses", Warning, false, "Bazı nesneler dosyaya yazılamadı ya da yaklaşık yazıldı; çıktı sayılarını verir.";
    /// A body written to an IFC file that is not a closed, simple solid (docs/adr/8071 §3).
    IFC_OPEN_BODY = "ifc_open_body", Warning, false, "Bir nesnenin gövdesi kapalı bir katı değil (kendini kesen ya da kapanmayan halka, eşlenmeyen yüz); nesneyi düzeltip yeniden aktarın.";
    /// The PDF could not be made.
    PACKAGE_INCOMPLETE = "package_incomplete", Failed, false, "Teslimin kaynakları eksik veya taşınamıyor; kaynak raporunu düzeltin.";
    PUBLISH_BLOCKED = "publish_blocked", Failed, false, "Pafta seti eksik kaynak veya ön denetim hatası nedeniyle yayınlanmadı; pafta bazlı plan raporunu düzeltip yeniden deneyin.";
    PDF_UNWRITABLE = "pdf_unwritable", Failed, false, "PDF yapılamadı.";

    // ── The atlas (docs/adr/0534) ───────────────────────────────────────
    /// The drawing or a bound source is not the state a plan pinned.
    PIN_MISMATCH = "pin_mismatch", Conflict, true, "Çizim ya da bağlı kaynak, planın sabitlediği hâlden değişti; planı yeniden alıp çıktıyı yenileyin.";
}
