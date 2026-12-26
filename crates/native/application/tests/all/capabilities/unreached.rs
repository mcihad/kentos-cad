//! The codes no case reaches yet, each with its reason (capabilities.rs re-exports it).

/// The listed codes no shared case reaches, and why.
pub(super) const UNREACHED: &[(&str, &str, &str)] = &[
    (
        "cad.standards.install",
        "no_standard",
        "Bağlı standart olmayan çizim review_take::installing_needs_a_readable_bound_standard testinde sınanır.",
    ),
    (
        "cad.standards.install",
        "invalid_standard",
        "Okunamayan bağlı standart review_take::installing_needs_a_readable_bound_standard testinde sınanır.",
    ),
    (
        "cad.standards.palettes",
        "invalid_standard",
        "cad.settings.set okunmayan paketi bağlamaz; dosyada kalmış okunmayan paketin reddi review_take::palettes_need_a_readable_bound_standard testinde sınanır.",
    ),
    (
        "cad.standards.install",
        "block_refused",
        "KentOS kitaplıklarının blokları kurallara uyar; kurallara uymayan bir proje kitaplığı office_profiles::a_library_block_that_breaks_the_block_rules_is_refused testinde sınanır.",
    ),
    (
        "cad.linetypes.edit",
        "pattern_too_long_for_lin",
        "12 öğeyi aşan desenin LIN dışa aktarımı review_take::a_long_pattern_is_kept_and_left_out_of_a_lin_file testinde sınanır.",
    ),
    (
        "cad.drawing.take",
        "unknown_block",
        "Tanımı kaybolmuş blok yerleştirmesi review_take::an_insert_whose_definition_the_drawing_lost_is_not_taken testinde sınanır.",
    ),
    (
        "cad.drawing.take",
        "block_definition_differs",
        "Tanımı değişmiş bloğun yerleştirmesini alma review_take::a_changed_definition_makes_the_insert_note_stale_and_the_take_warns testinde sınanır.",
    ),
    (
        "cad.review.notes.edit",
        "too_many_review_replies",
        "200 yanıt sınırı review_take::replies_and_notes_stop_at_their_limits testinde sınanır.",
    ),
    (
        "cad.review.notes.edit",
        "too_many_review_notes",
        "10 000 not sınırı review_take::replies_and_notes_stop_at_their_limits testinde sınanır.",
    ),
    (
        "cad.delivery.edit",
        "too_many_deliveries",
        "1000 kayıt sınırı delivery_limit::the_thousand_and_first_delivery_is_refused_and_nothing_is_written testinde sınanır.",
    ),
    // Baskı stili tablosu (docs/adr/1130).
    (
        "cad.plotstyles.import",
        "plot_style_file_too_large",
        "4 MiB'tan büyük bir tablo ortak durum olarak repoya konmaz; sınır plot_style_files_beyond_the_limit_and_unreadable_files_are_refused testinde sınanır.",
    ),
    (
        "cad.plotstyles.import",
        "book_unreadable",
        "Ortak kurulum geçersiz kitap vermez; kitap cad.sheets.details'in aynı read_project_sheets yolundan okunur ve orada korunur (ADR 1090).",
    ),
    (
        "cad.plotstyles.import",
        "file_unreadable",
        "Okuma izni olmayan dosya ortak durumda kurulamaz (repo izinleri taşımaz); plot_style_files_beyond_the_limit_and_unreadable_files_are_refused testinde sınanır.",
    ),
    // Veri çıkarımı (docs/adr/1030).
    (
        "cad.extract.run",
        "extraction_too_large",
        "Bir milyon oluşum sınırı ortak durumda yazılamayacak kadar büyük bir çizim ister; sınır kentos_formats::extract::Walk::counted'te tek yerdedir ve çıkarımı kesmeden reddeder.",
    ),
    (
        "cad.extract.table",
        "extraction_too_large",
        "cad.extract.run ile aynı sınır ve aynı kod; tablo komutu aynı çıkarımı çağırır.",
    ),
    (
        "cad.extract.run",
        "extraction_too_deep",
        "Belgeler blok iç içeliğini 16 düzeyde keser (kentos_contracts::blocks); bu uyarı yalnız bu kurala uymayan bir dosyaya karşı savunmadır.",
    ),
    (
        "cad.extract.table",
        "extraction_too_deep",
        "cad.extract.run ile aynı savunma uyarısı.",
    ),
    (
        "cad.tables.edit",
        "extraction_too_deep",
        "cad.extract.run ile aynı savunma uyarısı; yenileme aynı çıkarımı çağırır.",
    ),
    (
        "cad.extract.table",
        "xref_unloaded",
        "Yüklü olmayan dış referans uyarısı cad.extract.run.json'da verilir; tablo komutu aynı çıkarımın uyarılarını aynen aktarır.",
    ),
    (
        "cad.tables.edit",
        "xref_unloaded",
        "Yüklü olmayan dış referans uyarısı cad.extract.run.json'da verilir; yenileme aynı çıkarımın uyarılarını aynen aktarır.",
    ),
    (
        "cad.tables.edit",
        "dimension_overrides",
        "Elle yazılmış ölçü uyarısı cad.extract.run.json'un metraj durumlarında ve cad.extract.table.json'da verilir; yenileme aynı çıkarımın uyarılarını aktarır.",
    ),
    (
        "cad.standards.resolve",
        "invalid_standard",
        "Standart paketinin geçersizliği standards_cmd::project_standards_resolve_by_order testinde sınanır.",
    ),
    (
        "cad.standards.resolve",
        "no_standard",
        "Boş belge listesi standards_cmd::project_standards_resolve_by_order testinde sınanır.",
    ),
    (
        "cad.standards.conflicts",
        "invalid_standard",
        "Okunamayan bağlı belge standards_cmd::project_standard_conflicts_report_sources_and_fields_without_mutating testinde sınanır.",
    ),
    (
        "cad.entities.delete",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.transform",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.edit",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.hatches.edit",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.trim",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.extend",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.fillet",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.chamfer",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.stretch",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.break",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.join",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.entities.lengthen",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.changeset.apply",
        "scope_mismatch",
        "Model kapsamı bir paftanın görünümünü ister: ortak durumların çizimlerinde pafta kitabı yok. Yok olan görünüm ve adımın başka kapsamı viewport_identity::invalid_or_conflicting_explicit_viewport_scopes_fail_before_touching_the_model testinde sınanır.",
    ),
    (
        "cad.changeset.apply",
        "model_scope_command",
        "Model kapsamı bir paftanın görünümünü ister: ortak durumların çizimlerinde pafta kitabı yok. Kapsam altında pafta komutunun reddi viewport_identity::invalid_or_conflicting_explicit_viewport_scopes_fail_before_touching_the_model testinde sınanır.",
    ),
    (
        "cad.changeset.apply",
        "hatch_association_lost",
        "Ortak işlem raporu tarama bağını kaybettiğinde uyarır; kaynak silme ve geri alma drawing_inspect::deleted_source_warns_and_undo_restores_association testinde ve arayüzde sınanır.",
    ),
    (
        "cad.drawing.inspect",
        "inspection_scope_limit",
        "drawing_inspect::caps_and_stale_revision_are_explicit_and_read_only testinde sınır ve revizyon reddi veya kısmi sonuç doğrulanır; ortak durum dosyası küçük girdiler kullanır.",
    ),
    (
        "cad.drawing.inspect",
        "inspection_truncated",
        "drawing_inspect::caps_and_stale_revision_are_explicit_and_read_only testinde sınır ve revizyon reddi veya kısmi sonuç doğrulanır; ortak durum dosyası küçük girdiler kullanır.",
    ),
    (
        "cad.drawing.inspect",
        "invalid_revision",
        "drawing_inspect::caps_and_stale_revision_are_explicit_and_read_only testinde sınır ve revizyon reddi veya kısmi sonuç doğrulanır; ortak durum dosyası küçük girdiler kullanır.",
    ),
    (
        "cad.drawing.inspect",
        "revision_conflict",
        "drawing_inspect::caps_and_stale_revision_are_explicit_and_read_only testinde sınır ve revizyon reddi veya kısmi sonuç doğrulanır; ortak durum dosyası küçük girdiler kullanır.",
    ),
    (
        "cad.blocks.convert",
        "recognition_scope_limit",
        "Toplam 204000 köşe blocks_convert::aggregate_vertex_limit_is_inherited_from_the_same_recognition_gate_without_a_partial_write testinde oluşturulup ortak aramanın ret kodu, değişmez snapshot ve Undo yokluğu sınanır (ADR0871).",
    ),
    (
        "cad.blocks.convert",
        "block_refused",
        "Yazmadan önce aynı tanım block_rules ile doğrulanır; add_block reddi yalnız savunmadır. Yeni tanım saf analitik üyelerden ve yeni UUID ile oluşur; yinelenen ad ortak durumda duplicate_block olur (ADR0871).",
    ),
    (
        "cad.blocks.convert",
        "layer_not_found",
        "Kaynak ve aday nesneler geçerli belgeden okunur; kayıp katman bir dosya bütünlüğü hatasıdır. Dönüşüm katmanı istemciden ayrı almaz; ortak katman denetiminin savunma kodudur (ADR0871).",
    ),
    (
        "cad.blocks.convert",
        "not_a_layer",
        "Geçerli belge nesnesi bir gruba çizilmez; dönüşüm katmanını kaynağından alır. Grup katman savunması ortak checks::layer yolundadır; kilitli katmanın gerçek reddi dönüşüm ortak durumunda sınanır (ADR0871).",
    ),
    (
        "cad.blocks.find",
        "recognition_scope_limit",
        "50 001 nesnelik liste ortak JSON'a şişirilmez; blocks_find::limits_and_cancellation_keep_the_source_exact testinde üretilip ret ve değişmezlik sınanır (ADR 0866)",
    ),
    (
        "cad.parameters.edit",
        "parameter_kind",
        "Birim boyutu ön denetimi parameter_dimensions.rs içinde validate/plan/execute eşitliği, bağımlı üs, eski pi, atomiklik ve Undo ile sınanır; ortak ADR0336 durumları eski sayısal grameri korur (ADR0840).",
    ),
    (
        "cad.constraints.query",
        "parameter_units_legacy",
        "Eski pi ifadesi Number türünde olan V2 dosyası parameter_dimensions.rs içinde salt okunur uyarı, yeniden adlandırma, açık onarım ve Undo ile sınanır; yeni komutlar bu uyumsuz ifadeyi oluşturamaz (ADR0840).",
    ),
    (
        "cad.entities.isolate",
        "invalid_input",
        "MAX_SELECT_ITEMS sınırından bir fazla UID, entities_select/isolation.rs içindeki isolation_limit_is_atomic testinde; büyük tekrarlı liste ortak JSON durumuna yazılmaz (ADR 0820).",
    ),
    (
        "cad.walls.edit",
        "constraint_conflict",
        "Bağların çelişkisi cad.constraints.edit.arch.json'un cad.walls.edit adımlarında (sabit duvarı kaydırmak, kilitli katmandaki bağlı duvar) verilir; o dosyanın komutu cad.constraints.edit olduğundan sayım onu orada bulur (ADR 0770 §4).",
    ),
    (
        "cad.walls.edit",
        "constraints_relaxed",
        "Gevşeterek düzenleme cad.constraints.edit.arch.json'un cad.walls.edit adımında (relaxConstraints) verilir, uyarıları \"$any\" ile karşılaştırılır (ADR 0770 §4).",
    ),
    (
        "cad.walls.edit",
        "constraints_removed",
        "Kenar sayısı değişen duvarın bağları ADR 0337'deki gibi gider; uyarı kentos-domain'in constraints testlerinde sınanır (ADR 0770 §4).",
    ),
    (
        "cad.walls.edit",
        "invalid_constraint",
        "Mesafe'nin keep'inin bağı kuralına uymazsa invalid_constraint verilir; komutun kurduğu bağ hep uyduğu için yalnız savunmadır, aynı ret cad.constraints.edit.arch.json'un altı ret durumunda verilir (ADR 0770 §5).",
    ),
    (
        "cad.openings.edit",
        "opening_type_not_found",
        "Tipe döndür, Tipi yeniden uygula ve Tipe uygula açıklığın izlediği tipi projenin tablosunda arar; tip silinirken izleyenler ondan ayrıldığı (opening_type_in_use, detach) için komutlarla tipsiz izleyen kalmaz. Ret yalnız elle yazılmış bir dosyanın açıklığına karşı savunmadır; aynı arama cad.openingtypes.edit'in update ve cad.openings.query'nin type durumlarında verilir (ADR 0772).",
    ),
    (
        "cad.program.check",
        "cancelled",
        "Durdurma işin kendisine sorulur; ortak durum iş başlatmaz. program_scenes.rs'in kabul testi check_watched'ı durdurup Cancelled cevabını sınar (ADR 0773 §5).",
    ),
    (
        "file.export.block",
        "dimension_set_owned",
        "Dosya yazımı ve mevcut dosyanın korunumu headless dimension_set_exports.rs içinde gerçek validate/plan/execute + açık detach sonrası byte doğrulamasıyla sınanır (ADR0695).",
    ),
    (
        "cad.entities.copy",
        "dimension_set_owned",
        "Bu komutun ortak durum dosyası otomatik ölçü tarifi kurmaz; V2 tarifli dimension_set_copy.rs her validate/plan/execute yolunun yazmadan ret ve açık detach sonrasını sınar (ADR0695).",
    ),
    (
        "cad.entities.array",
        "dimension_set_owned",
        "Bu komutun ortak durum dosyası otomatik ölçü tarifi kurmaz; V2 tarifli dimension_set_copy.rs her validate/plan/execute yolunun yazmadan ret ve açık detach sonrasını sınar (ADR0695).",
    ),
    (
        "cad.entities.transform",
        "dimension_set_owned",
        "Bu komutun ortak durum dosyası otomatik ölçü tarifi kurmaz; V2 tarifli dimension_set_copy.rs her validate/plan/execute yolunun yazmadan ret ve açık detach sonrasını sınar (ADR0695).",
    ),
    (
        "cad.blocks.define",
        "dimension_set_owned",
        "Bu komutun ortak durum dosyası otomatik ölçü tarifi kurmaz; V2 tarifli dimension_set_copy.rs her validate/plan/execute yolunun yazmadan ret ve açık detach sonrasını sınar (ADR0695).",
    ),
    (
        "cad.slabs.create",
        "invalid_attribute",
        "Katmanın alanlarına göre öznitelik her oluşturan komutun ortak denetimidir (checks::object_attrs); uyumsuz alan cad.polygon.create ve cad.entities.create ortak durumlarında sınanır (ADR 0199 §2, ADR 0722).",
    ),
    (
        "cad.slabs.create",
        "attribute_required",
        "Katmanın zorunlu alanı her oluşturan komutun ortak denetimidir (checks::object_attrs); cad.polygon.create ortak durumlarında sınanır (ADR 0199 §2, ADR 0722).",
    ),
    (
        "cad.spaces.separators",
        "invalid_attribute",
        "Oluşturma mevcut polyline::plan_in/checks::object_attrs yolunu kullanır; alan doğrulaması cad.polyline.create ve cad.polygon.create bağımsız durumlarında sınanır (ADR 0679).",
    ),
    (
        "cad.spaces.separators",
        "attribute_required",
        "Zorunlu alan denetimi değiştirilmeden mevcut polyline::plan_in/checks::object_attrs yoluna gider (ADR 0679).",
    ),
    (
        "cad.spaces.separators",
        "slots_exhausted",
        "Document::add_many bütün toplu yazmayı reddeder; son slot ve atomiklik domain the_last_slot_is_given_and_then_adding_is_refused_whole testinde sınanır (ADR 0679).",
    ),
    (
        "cad.spaces.discover",
        "space_not_enclosed",
        "Bulunan seed aynı değişmez duvar ağı üzerinde mevcut spaces_create yazıcısıyla yeniden denetlenir. Eşzamanlı geometri değişimi mümkün değildir; bu savunma korunur, asıl kapanmama yolu cad.spaces.create ortak durumlarında sınanır (ADR 0671).",
    ),
    (
        "cad.arch.recognize",
        "invalid_wall",
        "Planı tanı her duvarı çizilen bir duvar gibi denetler (walls::build): okuyucu duvarı iki yüzünün bandından, kalınlığı en ince ile en kalın duvar arasında ve uçları ayrı olarak kurar; ortak durumların bantları 0,05–0,6 m kalındır, ret ancak bandın bir duvarın sınırlarının (en çok 100 m) dışına düştüğü bir okumada gelir (ADR 8048).",
    ),
    (
        "cad.arch.recognize",
        "opening_off_wall",
        "Okuyucu açıklığı duvarın yüzlerindeki boşluktan, duvarın uçları arasında çıkarır ve duvar kendi yüzlerinin ortasına, birleştiği duvarlara doğru uzar; yerleşimin denetimi (openings::placed) çizilen açıklığın savunması olarak kalır (ADR 8048).",
    ),
    (
        "cad.walls.partition",
        "attribute_required",
        "Bölmenin öznitelikleri değişmeden walls_create::plan_in/execute ve checks::object_attrs yoluna gider; zorunlu/uyumsuz alanlar cad.walls.create ve cad.polygon.create ortak başvurularında sınanır (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.partition",
        "invalid_attribute",
        "Bölmenin öznitelikleri değişmeden walls_create::plan_in/execute ve checks::object_attrs yoluna gider; zorunlu/uyumsuz alanlar cad.walls.create ve cad.polygon.create ortak başvurularında sınanır (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.partition",
        "coincident_points",
        "Yalnız iki noktalı düz yol ve eksen hizası üretilir; yolun kaynakta çakışması çekirdekte invalid_wall olur. Kalan çok küçük/büyük sayı ve yüz ötelemesi savunması mevcut walls::build/drawable yolundadır; onun ortak duvar başvuruları korunur (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.partition",
        "wall_collapses",
        "Yalnız iki noktalı düz yol ve eksen hizası üretilir; yolun kaynakta çakışması çekirdekte invalid_wall olur. Kalan çok küçük/büyük sayı ve yüz ötelemesi savunması mevcut walls::build/drawable yolundadır; onun ortak duvar başvuruları korunur (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.partition",
        "wall_join_acute",
        "Yeni duvar mevcut walls_create planı ve yazmasıyla eklenir; mevcut walls::join_warnings davranışı cad.walls.create ortak birleşim başvurularında sınanır. Bölmenin seçilmiş iki sınırdaki T ve mahal/kapı korunumu ayrı native kabulündedir (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.partition",
        "wall_join_crowded",
        "Yeni duvar mevcut walls_create planı ve yazmasıyla eklenir; mevcut walls::join_warnings davranışı cad.walls.create ortak birleşim başvurularında sınanır. Bölmenin seçilmiş iki sınırdaki T ve mahal/kapı korunumu ayrı native kabulündedir (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.partition",
        "wall_join_overlap",
        "Yeni duvar mevcut walls_create planı ve yazmasıyla eklenir; mevcut walls::join_warnings davranışı cad.walls.create ortak birleşim başvurularında sınanır. Bölmenin seçilmiş iki sınırdaki T ve mahal/kapı korunumu ayrı native kabulündedir (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.partition",
        "wall_join_unresolved",
        "Yeni duvar mevcut walls_create planı ve yazmasıyla eklenir; mevcut walls::join_warnings davranışı cad.walls.create ortak birleşim başvurularında sınanır. Bölmenin seçilmiş iki sınırdaki T ve mahal/kapı korunumu ayrı native kabulündedir (ARCH-DRAW-02).",
    ),
    (
        "cad.walls.rectangle",
        "coincident_points",
        "Türetilmiş dört köşe mevcut walls::path_numbers ile denetlenir; çok büyük sonlu koordinatta yuvarlanıp aynı yere gelen köşeler bu miras ret yolundadır. Olağan dört çeyrek/uzak koordinat başvuruları farklı köşeler üretir (ARCH-DRAW-01).",
    ),
    (
        "cad.walls.rectangle",
        "wall_collapses",
        "Mevcut walls::drawable yüz ötelemesi güvenlik denetimi korunur. Dikdörtgende iç boşluğun kapanması yeni komutta invalid_wall/frame olur; kalan sayısal öteleme hataları ortak wall_collapses yolunu korur (ARCH-DRAW-01).",
    ),
    (
        "cad.walls.rectangle",
        "invalid_attribute",
        "walls_create::plan_in ve execute aynı checks::object_attrs yolunu çalıştırır; alan doğrulaması cad.walls.create ve cad.polygon.create ortak başvurularında sınanır (ARCH-DRAW-01).",
    ),
    (
        "cad.walls.rectangle",
        "attribute_required",
        "walls_create::plan_in ve execute aynı checks::object_attrs yolunu çalıştırır; zorunlu alanlar cad.walls.create ve cad.polygon.create ortak başvurularında sınanır (ARCH-DRAW-01).",
    ),
    (
        "cad.walls.rectangle",
        "wall_join_overlap",
        "Yeni kapalı duvar mevcut walls_create::plan_in ve execute ile üretilir; başka duvarlarla birleşim uyarısı ortak walls::join_warnings yoludur ve cad.walls.create başvurularında sınanır (ADR 0340, ARCH-DRAW-01).",
    ),
    (
        "cad.walls.rectangle",
        "wall_join_crowded",
        "Yeni kapalı duvar mevcut walls_create::plan_in ve execute ile üretilir; başka duvarlarla birleşim uyarısı ortak walls::join_warnings yoludur ve cad.walls.create başvurularında sınanır (ADR 0340, ARCH-DRAW-01).",
    ),
    (
        "cad.walls.rectangle",
        "wall_join_acute",
        "Yeni kapalı duvar mevcut walls_create::plan_in ve execute ile üretilir; başka duvarlarla birleşim uyarısı ortak walls::join_warnings yoludur ve cad.walls.create başvurularında sınanır (ADR 0340, ARCH-DRAW-01).",
    ),
    (
        "cad.walls.rectangle",
        "wall_join_unresolved",
        "Yeni kapalı duvar mevcut walls_create::plan_in ve execute ile üretilir; başka duvarlarla birleşim uyarısı ortak walls::join_warnings yoludur ve cad.walls.create başvurularında sınanır (ADR 0340, ARCH-DRAW-01).",
    ),
    (
        "file.import.dwg",
        "polyline_geometry_loss",
        "DWG codec bridge ve plan/execute değişmezliği headless::dwg::polyline_integrity testinde gerçek binary ile sınanır; ortak bağımsız ASCII korpusu file.import.polyline-policy.json içindedir.",
    ),
    (
        "file.import.dxf",
        "cad_file_too_large",
        "256 MiB sınırı; bu boyutta veri ortak korpusa alınmaz, preflight sınırlar (CAD-IO-09/19)",
    ),
    (
        "file.import.dxf",
        "unsupported_cad_format",
        "yanlış DWG seçimi preflight'ın biçim testinde sınanır",
    ),
    (
        "file.import.dxf",
        "unsupported_cad_version",
        "bütün ilan edilmiş ASCII sürümleri ve gelecekteki bilinmeyen sürüm preflight testinde sınanır",
    ),
    (
        "file.import.dxf",
        "unsupported_cad_encoding",
        "binary, UTF-16 ve desteklenmeyen kod sayfası preflight testinde sınanır",
    ),
    (
        "file.import.dwg",
        "crs_mismatch",
        "sisteme çevirme DXF'inkiyle aynı yoldur (file_import.rs move_into_project); file.import.dxf'in ortak durumları sınar",
    ),
    (
        "file.import.dwg",
        "cad_file_too_large",
        "256 MiB sınırı adaptörde; bu boyutta dosya ortak korpusa alınmaz (ADR 0586)",
    ),
    (
        "file.import.dwg",
        "block_units_differ",
        "blok birimleri ortak DXF yolu; DXF ortak durumları ve adaptör korpusu sınar (ADR 0586)",
    ),
    (
        "file.import.dwg",
        "unit_assumed",
        "birimsiz R14 adaptör testi ve ortak DXF varsayılan birim testleri sınar (ADR 0586)",
    ),
    (
        "file.import.dwg",
        "import_losses",
        "atlanan kayıtlar codec raporundan gelir; ileri kaynaklar üretim korpusuyla ayrıca kabul edilecek (ADR 0586)",
    ),
    (
        "file.import.ncz",
        "cad_file_too_large",
        "256 MiB sınırı DXF'inkiyle aynı okumadadır (file_import.rs read_cad_bytes); bu boyutta dosya ortak korpusa alınmaz",
    ),
    (
        "file.import.ncz",
        "import_losses",
        "uyarı okuyucunun report.skipped'inden DXF'inkiyle aynı yoldan gelir (file.import.dxf'in losses durumu); NCZ okuyucusunun atladıkları kentos-ncz'nin fixtures sınamasında (pafta çerçevesinin gerçek biçimi) sınanır",
    ),
    (
        "cad.sheets.set",
        "book_unreadable",
        "çekirdeğin okuyamadığı pafta kitabını hiçbir komut yazmaz (cad.sheets.edit kitabı çekirdekle denetler); kurulum kitap vermez (ADR 0347 §1)",
    ),
    (
        "cad.crs.transform",
        "no_system",
        "sistemsiz yerel projede tarafın projeninki olması; durum dosyasının tek kurulumu TUREF / TM30 projesidir, ret crs_transform.rs'in side'ındadır; Python SDK'nın test_crs.py'si yerel projede sınar (ADR 0519 §3)",
    ),
    (
        "cad.revisions.mark",
        "invalid_attribute",
        "bulutun öznitelikleri (Revizyon, Tarih, Açıklama) katmanın alanlarıyla cad.revcloud.create'in yolundan (polygon::ruled, checks::object_attrs) denetlenir; cad.polygon.create'in durumlarında (ADR 0199 §2, 0721 §4)",
    ),
    (
        "cad.revisions.mark",
        "attribute_required",
        "katmanın zorunlu alanı bulutun yazıldığı cad.polygon.create yolunun ortak denetimidir (checks::object_attrs), onun durumlarında (ADR 0199 §2, 0721 §4)",
    ),
    (
        "cad.constructions.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.entities.create'in durumlarında; yapımlar onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.constructions.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.entities.create'in durumlarında; yapımlar onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.entities.edit",
        "invalid_raster",
        "raster nesnesinin kuralları: oluşturan komutla ortak denetim (edit::geometry_checks), cad.entities.create'in durumlarında (ADR 0204 §9)",
    ),
    (
        "cad.annotations.write",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.entities.create'in durumlarında; açıklamalar onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.annotations.write",
        "invalid_attribute",
        "katmanın alanına uymayan değer: ortak denetim cad.entities.create'in durumlarında; açıklamanın yazdığı tek öznitelik Km'dir ve adı sabittir (ADR 0189, 0622 §9)",
    ),
    (
        "cad.shapes.edit",
        "degenerate_shape",
        "çekirdeğin sonucu sözleşmenin geometrisine çevrilemezse verilir; çekirdek yalnız çizgi, çoklu çizgi ve alan döndürür, girdiyle ulaşılmaz (ADR 0622 §9)",
    ),
    (
        "cad.crs.transform",
        "no_datum_link",
        "projenin WGS 84'e yolu olmayan kendi datumu; kayıttaki sistemlerle kurulamaz, geometri-core'un datum testi (Gap::NoLink) sınar (ADR 0168 §2, 0519 §3)",
    ),
    (
        "cad.sector.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında; dilim ve bulut cad.polygon.create'in yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.sector.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında; dilim ve bulut onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.revcloud.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında; dilim ve bulut cad.polygon.create'in yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.revcloud.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında; dilim ve bulut onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.grids.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.grids.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.columns.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.columns.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.stairs.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.stairs.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.ramps.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.ramps.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.beams.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2, ADR 8041 §1)",
    ),
    (
        "cad.beams.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2, ADR 8041 §1)",
    ),
    (
        "cad.roofs.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2, ADR 8044 §1)",
    ),
    (
        "cad.roofs.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2, ADR 8044 §1)",
    ),
    (
        "cad.railings.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2, ADR 8045 §3)",
    ),
    (
        "cad.railings.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2, ADR 8045 §3)",
    ),
    (
        "cad.masses.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2, ADR 8178)",
    ),
    (
        "cad.masses.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2, ADR 8178)",
    ),
    (
        "cad.spaces.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.spaces.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.openings.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.openings.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.walls.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in ve cad.entities.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.walls.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.walls.edit",
        "wall_join_overlap",
        "birleşmeyen duvarların uyarısı her duvar komutunun ortak kuralıdır (walls::join_warnings); cad.walls.create'in durumlarında dördü de, cad.walls.edit'te dar köşe (ADR 0340 §2)",
    ),
    (
        "cad.walls.edit",
        "wall_join_crowded",
        "birleşmeyen duvarların uyarısı her duvar komutunun ortak kuralıdır (walls::join_warnings); cad.walls.create'in durumlarında (ADR 0340 §2)",
    ),
    (
        "cad.walls.edit",
        "wall_join_unresolved",
        "birleşmeyen duvarların uyarısı her duvar komutunun ortak kuralıdır (walls::join_warnings); cad.walls.create'in durumlarında (ADR 0340 §2)",
    ),
    (
        "cad.entities.hatch",
        "hatch_text_cycle",
        "taramanın kendi bağlı etiketi: durum dosyasının kurulumu kalıcı kimlik taşımaz, yazı taramaya bağlanamaz; kentos-domain'in hatch_texts testinde (ADR 0332)",
    ),
    (
        "cad.entities.hatch",
        "invalid_region",
        "1000'den çok ek nokta: durum dosyasında bin noktalık bir girdi yazmaya değmez; ret sınırın kendisidir.",
    ),
    (
        "cad.entities.offset",
        "approximate_offset",
        "yaklaşık kopyanın köşe sayısı algoritmaya bağlıdır; offset_bounded testleri analitik paralelin uzaklığı ve hata bütçesini bağımsız denetler; offset::tests, typed Python ve MCP açık onayı/raporu/Undo'yu sınar (ADR 0822)",
    ),
    (
        "cad.entities.select",
        "too_many_points",
        "100 001 noktalı ya da kimlikli durum dosyayı megabaytlarca büyütür; bu dosyanın selections_beyond_the_limit testinde",
    ),
    (
        "*",
        "slots_exhausted",
        "4 milyarı aşkın yuvanın tükenmesi ortak durumla kurulamaz; masaüstünün kendi testinde (fixtures/commands/README.md)",
    ),
    (
        "*",
        "block_too_large",
        "milyon parçalı tanım ortak durum dosyasını megabaytlarca büyütür; kural kentos-contracts'ın blocks testinde ve KCAD'in broken/block-too-large.kcad'inde (ADR 0316 §4)",
    ),
    (
        "*",
        "block_refused",
        "beklenmez: komutlar belgenin blok kurallarını önce kendileri denetler",
    ),
    (
        "*",
        "layer_refused",
        "beklenmez: komutun denetimleri belgenin reddedeceği katmanı önce yakalar",
    ),
    (
        "cad.units.change",
        "sheets_kept",
        "ortak durumun kurulumu v1 JSON'dur, pafta kitabı taşımaz; units.rs'in kendi testinde (kitaplı çizim)",
    ),
    (
        "cad.entities.edit",
        "invalid_hatch",
        "kural cad.entities.create'in durumlarında; düzenleme aynı denetimden geçer",
    ),
    (
        "cad.entities.edit",
        "invalid_paragraph",
        "kural cad.entities.create'in durumlarında; düzenleme aynı denetimden geçer",
    ),
    (
        "cad.entities.edit",
        "invalid_refs",
        "kural cad.entities.create'in ve cad.dimensions.reassociate'in durumlarında",
    ),
    (
        "cad.entities.edit",
        "invalid_style",
        "kural cad.entities.create'in ve cad.styles.edit'in durumlarında",
    ),
    (
        "cad.entities.edit",
        "unknown_style",
        "kural cad.entities.create'in durumlarında; düzenleme aynı denetimden geçer",
    ),
    (
        "cad.parameters.edit",
        "*",
        "çözümün ve kümenin retleri (çelişki, kilitli katman, tekillik, ters dönme, yakınsamama, kümenin kuralı) cad.constraints.edit'in durumlarında; parametre komutu aynı constraints_edit::settle'dan geçer (ADR 0336 §1)",
    ),
    (
        "cad.constraints.edit",
        "not_converged",
        "beklenmez: en az değişikliğin Gauss–Newton'u kısıtların tuttuğu bir çözüme ya ulaşır ya çelişki ya da tekillik bulur; 64 adımı aşan bir durum kararlı yazılamaz (ADR 0334 §4)",
    ),
    (
        "cad.entities.join",
        "join_failed",
        "beklenmez: çekirdek yalnız boş zinciri reddeder, komut onu nothing_to_join ile önce yakalar (ADR 0254 §4)",
    ),
    (
        "cad.entities.array",
        "constraints_not_copied",
        "ilişkili dizinin ve kopyalanmayan nesneyi anan kısıtın uyarısı; Kopyala'nın durumları (cad.constraints.edit.follow.json) aynı constraint_copy'den geçer (ADR 0337 §3)",
    ),
    (
        "cad.dimensions.create",
        "underlay_measure",
        "PDF altlığının çizgisine bağlanan ölçü; altlık PDF dosyasından yüklenir, ortak durumların çizimleri dosyasızdır: xrefs.rs'in a_dimension_on_a_pdf_underlay_is_said_to_be_read_off_paper'ı (ADR 0351 §6)",
    ),
    (
        "cad.templates.apply",
        "*",
        "Paket yalnız sabit doğrulanmış A3 ekleme işlemleri üretir; alttaki sheets_edit çekirdeğinin savunma retleri mirastır (çekirdek testleri ve sheets.edit başvuruları). Okunamayan mevcut kitap ve stale revision, templates_safe::unreadable_book_and_stale_revision_are_atomic_refusals testinde validate/plan/execute ile yazmasız doğrulanır (ADR 0659).",
    ),
    (
        "cad.sheets.create",
        "*",
        "Şablon okuyucusunun ve aynı cad.sheets.edit çekirdeğinin retleri; template.rs/validate.rs testleri ve 22 bağımsız oluşturma durumu (ADR 0592).",
    ),
    (
        "cad.sheets.levels",
        "*",
        "Şablon okuyucusunun ve cad.sheets.edit çekirdeğinin retleri (cad.sheets.create'inkiler gibi; çekirdeğin testleri); kat retleri ve levels_have_sheets, not_fixed_viewport, bad_drawing_info ortak durumlarda (ADR 0718).",
    ),
    (
        "cad.sheets.details",
        "*",
        "Şablon okuyucusunun ve cad.sheets.edit çekirdeğinin retleri (cad.sheets.levels'inkiler gibi; çekirdeğin testleri); detay, tablo parçası ve yerleşim retleri ortak durumlarda (ADR 1090).",
    ),
    (
        "cad.navigator.read",
        "book_unreadable",
        "Ortak kurulum geçersiz kitap vermez; kitap cad.sheets.set'in aynı set_of yolundan okunur ve orada korunur (ADR 0778).",
    ),
    (
        "cad.sheets.fit",
        "book_unreadable",
        "Ortak kurulum geçersiz kitap vermez; kitap okuma aynı sheets_edit/sheets_set yolunda korunur (ADR 0592).",
    ),
    (
        "cad.sheets.edit",
        "*",
        "pafta çekirdeğinin kendi retleri; çekirdeğin testleri (crates/shared/sheet) ve cad.sheets.edit'in ilk ikisi",
    ),
    (
        "cad.shapes.edit",
        "invalid_constraint",
        "Bu uzaklığı koru bağı yazmadan önce kenarı ve referansı denetler (düz, 0,001° içinde paralel, kendisi değil; ADR 2580); bağın kendi reddi ancak çizimin 10 000 kısıt sınırında gelir, ortak durumda kurulmaz",
    ),
    (
        "cad.shapes.edit",
        "constraint_governed",
        "ilişkili dizinin öğesi olan alana Bu uzaklığı koru bağ koymaz (ADR 2580, 0338 §2); ilişkili dizi kuran durum Paralel kaydır dosyasında yok, aynı ret cad.constraints.edit'in durumlarında sınanır",
    ),
];

/// The codes of one rule several commands share, each reached by some of them: (commands, codes, why).
const UNREACHED_SHARED: &[(&[&str], &[&str], &str)] = &[(
    &["file.import.dxf", "file.import.dwg", "file.import.ncz"],
    &[
        "invalid_heights",
        "vertical_datum",
        "heights_unknown",
        "geoid_required",
        "geoid_missing",
        "vertical_unsupported",
        "z_dropped",
    ],
    "İçe almanın Z'leri tek yoldan geçer (import_zs::ImportZs → crs_heights::rule, cad.crs.transform'unkiyle aynı kural): soru ve bırakma file.import.dxf'in, öbür ret kodları cad.crs.transform'un durumlarında sınanır; DWG ve NCZ, DXF'in yolundan geçer (ADR 9407 karar 32).",
)];

pub(super) fn why_unreached(command: &str, code: &str) -> Option<&'static str> {
    UNREACHED
        .iter()
        .find(|(c, k, _)| (*c == "*" || *c == command) && (*k == "*" || *k == code))
        .map(|(_, _, why)| *why)
        .or_else(|| {
            UNREACHED_SHARED
                .iter()
                .find(|(cs, ks, _)| cs.contains(&command) && ks.contains(&code))
                .map(|(_, _, why)| *why)
        })
}
