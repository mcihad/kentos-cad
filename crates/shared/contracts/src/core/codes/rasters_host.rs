//! Underlays, mosaics, STAC, PDF, raster georeference and tile pyramids; jobs; the host itself.
//!
//! A part of the codes' table (`codes.rs`), in the table's order.

codes! {
    RASTERS_HOST_CODES;
    // ── Image underlays (docs/adr/0350 §1) ──────────────────────────────
    /// An object given is not an image.
    NOT_AN_IMAGE = "not_an_image", Failed, false, "Verilen nesne bir resim değil.";
    /// Göm with no linked image to embed.
    NOTHING_TO_EMBED = "nothing_to_embed", Failed, false, "Gömülecek bağlı resim yok; verilen resimler zaten gömülü.";
    /// Resmi kırp's boundary sharing no area with the picture (docs/adr/0192 §5, 0622 §9).
    CLIP_OUTSIDE = "clip_outside", Failed, false, "Kırpma sınırı resimle alan paylaşmıyor: resmin dışında ya da yalnız kenarına değiyor.";

    // ── Clipping, PDF underlays and documents (docs/adr/0351) ───────────
    /// An insert's clipping boundary that is not one.
    INVALID_CLIPPING = "invalid_clipping", Failed, false, "Kırpma sınırı geçersiz: üçten az köşe, alanı yok, sonlu olmayan köşe ya da kesişen kenarlar.";
    /// Remove, Frame or Invert on inserts none of which is clipped.
    NOT_CLIPPED = "not_clipped", Failed, false, "Verilen yerleştirmelerin hiçbiri kırpılmamış.";
    /// A boundary that leaves an insert nothing to draw.
    CLIP_EMPTY = "clip_empty", Warning, false, "Kırpma sınırı yerleştirmenin içeriğinden hiçbir şey bırakmıyor.";
    /// A PDF page that the file does not have.
    PDF_PAGE_NOT_FOUND = "pdf_page_not_found", Failed, false, "PDF dosyasında bu sayfa yok.";
    /// An underlay's look asked of a reference that is not a PDF underlay.
    NOT_AN_UNDERLAY = "not_an_underlay", Failed, false, "Dış başvuru bir PDF altlığı değil.";
    /// An underlay's look out of its range.
    INVALID_UNDERLAY = "invalid_underlay", Failed, false, "Altlık görünüşü aralığı dışında: soldurma en çok %80.";
    /// A region `file.import.pdf` cannot take (docs/adr/0352 §1).
    INVALID_PDF_REGION = "invalid_pdf_region", Failed, false, "PDF'ten alınacak bölge sayfaya değen, eni ve boyu sıfırdan büyük bir dikdörtgen olmalı.";
    /// What a PDF page holds that an underlay does not take (pictures, shadings, texts it cannot read).
    PDF_LEFT_OUT = "pdf_left_out", Warning, false, "PDF sayfasındaki bazı içerik altlığa alınmadı (resimler, gölgelemeler, okunamayan yazılar).";
    /// Ties into an external reference's pieces that a reload or a repath breaks (docs/adr/1060 §4).
    TIES_BREAK = "ties_break", Warning, false, "Yeniden yükleme dış başvurunun parçalarına bağlı bazı ölçü, kılavuz, tarama ya da alan bağlarını koparıyor; iletisi kaçını söyler.";
    /// A point snapped or measured on a PDF underlay: a picture of a drawing, not its geometry.
    UNDERLAY_MEASURE = "underlay_measure", Warning, false, "Nokta bir PDF altlığından alındı; altlık bir çizimin resmidir, ölçüsü kanıtlanmış CAD geometrisi değildir.";
    /// A pasted block or style whose name this drawing has, renamed.
    XREF_READ_ONLY = "xref_read_only", Failed, false, "Dış başvurunun içeriği kaynak dosyasındadır; burada değişmez. Kaynağı açıp düzenleyin, sonra Yeniden yükle.";
    NAMES_RENAMED = "names_renamed", Warning, false, "Bu çizimde aynı adı taşıyan bloklar ya da stiller yeni adlarla yapıştırıldı.";

    // ── Jobs (docs/adr/0253 §9) ─────────────────────────────────────────
    /// A job cancelled after it was written: the write stands.
    ALREADY_COMMITTED = "already_committed", Failed, false, "İş yazıldıktan sonra durdurulmak istendi; yazılan kalır (geri almak için Geri al).";
    /// A job id this host does not know.
    UNKNOWN_JOB = "unknown_job", Failed, false, "Bu kimlikte iş yok.";

    // ── The host itself: the library, the console, the tool server ──────
    /// A method the host does not have (the agent link, `rpc`).
    UNKNOWN_METHOD = "unknown_method", Host, false, "Bu bağlantıda böyle bir yöntem yok.";
    /// No object, layer or block with that id in this drawing (a query).
    UNKNOWN_OBJECT = "unknown_object", Host, false, "Bu çizimde o kimlikte nesne, katman ya da blok yok.";
    /// A coordinate system the registry does not know.
    UNKNOWN_SYSTEM = "unknown_system", Host, false, "Koordinat sistemi kayıtta yok; EPSG kodunu ya da tanımı denetleyin.";
    /// A measure on the ellipsoid or the ground a project cannot give (docs/adr/0256 §4).
    METHOD_UNAVAILABLE = "method_unavailable", Host, false, "Bu ölçü yöntemi bu projede yok: elipsoit için koordinat sistemi, zemin için ortalama elipsoit yüksekliği gerekir.";
    /// A point beyond what the project's system reaches (docs/adr/0256 §4).
    OUT_OF_SYSTEM = "out_of_system", Host, false, "Ölçülen yerin bir noktası projenin sisteminin ulaştığı yerin dışında.";
    /// A file that cannot be read, or is not a KentOS drawing.
    FILE_UNREADABLE = "file_unreadable", Host, false, "Dosya okunamadı ya da bir KentOS çizimi (.kcad) değil.";
    // Veri çıkarımı (docs/adr/1030).
    /// A data extraction recipe against its rules: an empty name, an unknown kind, a column, a sort or a join.
    INVALID_EXTRACTION_RECIPE = "invalid_extraction_recipe", Failed, false, "Veri çıkarımı tarifi kurallarına uymuyor: adı, türleri, sütunları, sıralaması ya da eşlemesi.";
    /// A table without a data extraction recipe.
    NOT_AN_EXTRACTION = "not_an_extraction", Failed, false, "Tablo bir veri çıkarımı tablosu değil; tarifi yok.";
    /// A drawing a recipe names that is the open drawing's own file: it would be counted twice.
    DRAWING_READ_TWICE = "drawing_read_twice", Failed, false, "Tarifin okuduğu çizim açık çizimin kendi dosyası; her çizim bir kez sayılır.";
    /// A drawing or a joined file a recipe reads not where its path says (a refresh keeps the table as it is).
    EXTRACTION_SOURCE_MISSING = "extraction_source_missing", FailedOrWarning, false, "Tarifin okuduğu çizim ya da dış tablo yolunda yok.";
    /// A drawing or a joined file that does not read as one.
    EXTRACTION_SOURCE_UNREADABLE = "extraction_source_unreadable", FailedOrWarning, false, "Tarifin okuduğu çizim ya da dış tablo okunamadı.";
    /// A joined table without its key column or a joined column, or with an empty or repeated key.
    JOIN_UNUSABLE = "join_unusable", FailedOrWarning, false, "Dış tablo anahtarla eşlenemiyor: anahtar ya da istenen sütun yok, bir anahtar boş ya da tekrarlı.";
    /// An extraction that reads more occurrences than it may.
    EXTRACTION_TOO_LARGE = "extraction_too_large", Failed, false, "Tarif bir kerede okunabilecekten çok nesne okuyor; kapsamı daraltın.";
    /// An extraction with no row to write as a table.
    EXTRACTION_EMPTY = "extraction_empty", Failed, false, "Tarif hiçbir nesne bulmadı; yazılacak satır yok.";
    /// Hidden pieces and objects on hidden layers left out of a count.
    EXTRACTION_HIDDEN = "extraction_hidden", Warning, false, "Görünmeyen parçalar ve gizli katmanlardaki nesneler sayılmadı.";
    /// An external reference whose content is not loaded: it was not looked into.
    XREF_UNLOADED = "xref_unloaded", Warning, false, "Dış referansın içeriği yüklü değil; içine bakılmadı.";
    /// An external reference to a drawing the recipe reads itself: counted once, as that drawing.
    XREF_READ_APART = "xref_read_apart", Warning, false, "Dış referansın çizimi tarifte ayrıca okunuyor; içeriği bir kez, kendi çizimi olarak sayıldı.";
    /// Rows whose key the joined table does not have.
    JOIN_UNMATCHED = "join_unmatched", Warning, false, "Bazı satırların anahtarı dış tabloda yok; eşlenen hücreleri boş kaldı.";
    /// Dimensions whose text overrides their measure: shown as words, never summed.
    DIMENSION_OVERRIDES = "dimension_overrides", Warning, false, "Bazı ölçülerin yazısı elle yazılmış; yazılan metin toplanmadı, gerçek ölçü kullanıldı.";
    /// Nested blocks deeper than the deepest level looked into.
    EXTRACTION_TOO_DEEP = "extraction_too_deep", Warning, false, "En derin düzeyden daha derin iç içe bloklara bakılmadı.";
    /// A refresh that would lose a hand edit or a user's row: the table is kept as it is.
    REFRESH_KEPT = "refresh_kept", Warning, false, "Yenileme elle girilen bir değeri ya da kullanıcı satırını kaybettirecekti; tablo olduğu gibi kaldı.";
    // Plot style tables, colour-based and named (docs/adr/1130).
    /// A plot style table file larger than its limit.
    PLOT_STYLE_FILE_TOO_LARGE = "plot_style_file_too_large", Failed, false, "Baskı stili tablosu 4 MiB sınırını aşıyor.";
    /// A file that is not a `.ctb`/`.stb` plot style table (its header).
    UNSUPPORTED_PLOT_STYLE_FILE = "unsupported_plot_style_file", Failed, false, "Dosya bir baskı stili tablosu (.ctb/.stb) değil.";
    /// A `.ctb`/`.stb` whose header, compressed text or fields do not read.
    BAD_PLOT_STYLE_FILE = "bad_plot_style_file", Failed, false, "Baskı stili tablosu okunamadı: üst bilgisi, sıkıştırılmış metni ya da bir alanı bozuk.";
    /// A table whose text is not UTF-8: its code page is unknown.
    PLOT_STYLE_ENCODING = "plot_style_encoding", Failed, false, "Tablonun metni UTF-8 değil; kod sayfası bilinmediği için adlar okunamaz.";
    /// A header that says CTB with a named table's text, or the other way round.
    PLOT_STYLE_KIND_MISMATCH = "plot_style_kind_mismatch", Failed, false, "Üst bilgi ile tablonun türü çelişiyor: CTB renge bağlı, STB adlı tablodur.";
    /// A plot style named twice in a table.
    DUPLICATE_PLOT_STYLE = "duplicate_plot_style", Failed, false, "Aynı baskı stili tabloda iki kez var.";
    /// A plot profile beyond its limits.
    PLOT_PROFILE_TOO_LARGE = "plot_profile_too_large", Failed, false, "Baskı profili 4096 stil ya da 100000 atama sınırını aşıyor.";
    /// A plot profile whose name, or whose source file, the book already has.
    DUPLICATE_PLOT_PROFILE = "duplicate_plot_profile", Failed, false, "Kitapta bu adda ya da aynı dosyadan alınmış bir baskı profili var.";
    /// An assignment twice for one target, or to a pen or style the table lacks.
    BAD_PLOT_ASSIGNMENT = "bad_plot_assignment", Failed, false, "Atamanın hedefi tek olmalı; atanan kalem ya da stil tabloda bulunmalı.";
    /// What a plot style table's reading could not carry as the table's own pens plot it.
    PLOT_STYLE_LOSSES = "plot_style_losses", Warning, false, "Tablonun bazı alanları KentOS'ta aynı basılmıyor; rapor her birini adıyla söylüyor.";
    /// An old v1 file a save would write over.
    LEGACY_FILE = "legacy_file", Host, false, "Eski (v1) çizimin üzerine yazılmaz; kaydı yeni bir yola yapın.";
    /// A save with nowhere to go.
    NO_PATH = "no_path", Host, false, "Kaydın gideceği yol yok; bir dosya yolu verin.";
    /// The drawing refuses it as it is: a group is open.
    BUSY = "busy", Host, false, "Çizim şu an bunu almıyor: açık bir grup var; önce grubu kapatın.";
    /// An answer that could not be written as JSON.
    UNWRITABLE_RESULT = "unwritable_result", Host, false, "Cevap JSON olarak yazılamadı.";
    /// The desktop has no drawing open.
    NO_DOCUMENT = "no_document", Host, false, "Masaüstünde açık çizim yok.";
    /// The desktop's drawing asked for where there is no desktop: a script
    /// outside its console, or an agent link that is not open.
    NO_DESKTOP = "no_desktop", Host, false, "Masaüstüne ulaşılamıyor: betik masaüstünün konsolunda çalışmıyor ya da ajan bağlantısı açık değil (Python sekmesinde “Ajanlara aç”).";
    /// In the desktop's console: what the desktop does itself (undo, redo, save).
    NOT_IN_CONSOLE = "not_in_console", Host, false, "Bunu konsol değil masaüstü yapar: Geri al, Yinele ve Kaydet masaüstündedir.";
}
