//! The codes no case reaches yet, each with its reason (capabilities.rs re-exports it).

/// The listed codes no shared case reaches, and why.
pub(super) const UNREACHED: &[(&str, &str, &str)] = &[
    (
        "cad.layers.session",
        "write_uncertain",
        "Bir COMMIT'in yanıtının kaybolması ortak durumda kurulamaz; kayıp yanıtlı sınama kaynağı (kentos_data::lossy) onu yapar: uygulamanın write_receipts.rs'i ve masaüstünün data_receipts_tests.rs'i (ADR 9126).",
    ),
    (
        "cad.layers.session",
        "write_found",
        "Önceki yazımın işlem kaydında bulunması yanıtı kaybolmuş bir COMMIT ister; kayıp yanıtlı sınama kaynağıyla write_receipts.rs'te sınanır (ADR 9126).",
    ),
    (
        "cad.survey.baselines",
        "network_too_large",
        "Zarfı 30 milyon girdiyi aşan ağ (180 × 180 istasyonluk ızgara 35 milyon) bir ortak durumda taşınmaz; sınır geometry-core'un gnss::adjust'ında MAX_ENVELOPE ile denetlenir, gnss::tests::large_grids ölçer (ADR 4560).",
    ),
    (
        "map.survey.network",
        "network_too_large",
        "Zarfı 30 milyon girdiyi aşan ağ bir ortak durumda taşınmaz; arşivin ağı aynı çekirdekten (gnss::adjust, MAX_ENVELOPE) geçer (ADR 1740, ADR 4560).",
    ),
    (
        "map.survey.edit",
        "network_too_large",
        "1500 bilinmeyenin (500 işaret) üstü bir ortak durumda taşınmaz; ağın kabulü map.survey.network'ün çözümlemesinden geçer (ADR 1740).",
    ),
    (
        "map.survey.network",
        "invalid_covariance",
        "Arşivin kuralı (map_survey_problem) pozitif tanımlı olmayan baz kovaryansını yazdırmaz; varyans çarpanı 0'dan büyük olduğundan ölçeklenmiş kovaryans, σ'ları 0'dan büyük olduğundan bilinen noktanınki de pozitif tanımlı kalır (ADR 1740).",
    ),
    (
        "map.survey.edit",
        "invalid_covariance",
        "Ağın çekirdeğe giden kovaryansları arşivin kuralıyla hep pozitif tanımlıdır (map.survey.network'ün gerekçesi); bazın kendi kovaryans reddi invalid_survey_value'dur (ADR 1740).",
    ),
    (
        "map.features.reconcile",
        "invalid_profile",
        "Okunamayan proje profili ortak profil okuyucusundan (profiles::profile_only) gelir; cad.profiles.check'in ve .apply'ın ortak durumlarında sınanır (ADR 1760).",
    ),
    (
        "map.features.code",
        "invalid_profile",
        "Okunamayan proje profili ortak profil okuyucusundan (profiles::profile_only) gelir; cad.profiles.check'in ve .apply'ın ortak durumlarında sınanır.",
    ),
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
        "road.volumes.query",
        "volume_curve_past_centre",
        "Kesitin kurbun merkezini geçmesi için iç yanının yarıçaptan (ortak çizimde 150 m) uzun olması gerekir; ortak çizimin arazisi buna yetmez. Kural kentos_road::volume::effective'tedir ve tests/all/curve_volumes.rs'de (merkezi geçen kesit durumu) sınanır; kübaj aynı fonksiyonu kullanır.",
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
        "road.junctions.overlap",
        "invalid_junction",
        "Kavşak road_junctions::read ile okunur; okunamayan kavşak (kollar kesişmiyor, paralel) road.junctions.query'nin durumlarında aynı kodla sınanır (ADR 0910 §2).",
    ),
    (
        "road.junctions.clearance",
        "profile_curves_overlap",
        "Kolların boykesitleri road.junctions.tie ile aynı yoldan (road_junctions::leg_profiles) kurulur; kurpları çakışan boykesit orada sınanır (ADR 0918 §3).",
    ),
    (
        "road.terrains.coverage",
        "terrain_unbuildable",
        "Yüzey road_terrains::make ile kurulur; kurulamayan yüzey (aynı yerde farklı kotlar, kesişen kırık hatlar) road.terrains.query ve .create'in durumlarında aynı kodla sınanır (ADR 0900 §11).",
    ),
    (
        "road.terrains.lowconfidence",
        "terrain_unbuildable",
        "Yüzey road_terrains::make ile kurulur; kurulamayan yüzey road.terrains.query ve .create'in durumlarında aynı kodla sınanır (ADR 0900 §11).",
    ),
    (
        "road.corridors.water",
        "corridor_folded",
        "Komut koridorun kendi uyarılarını road_corridors::make ile aynen geçirir; katlanan şerit road.corridors.query'nin dar kurp durumunda sınanır (ADR 0905).",
    ),
    (
        "road.terrains.density",
        "terrain_unbuildable",
        "Yüzey road_terrains::make ile kurulur; kurulamayan yüzey road.terrains.query ve .create'in durumlarında aynı kodla sınanır (ADR 0900 §11).",
    ),
    (
        "road.terrains.sparse",
        "terrain_unbuildable",
        "Yüzey road_terrains::make ile kurulur; kurulamayan yüzey road.terrains.query ve .create'in durumlarında aynı kodla sınanır (ADR 0900 §11).",
    ),
    (
        "road.terrains.repair",
        "terrain_unbuildable",
        "Bırakılacak yer yüzeyin bir nokta kaydı olmalı; kaydı olan ama kurulamayan yüzey (aynı yerde farklı kotlar, kesişen kırık hatlar) road.terrains.query ve .create'in durumlarında sınanır (ADR 0900 §11); onarım onu aynı kodla reddeder (ADR 0916 §6).",
    ),
    (
        "road.drainage.query",
        "invalid_culvert",
        "Menfezin girişi koridorundan okunur; koridoru okunamayan menfezin reddi road.culverts.query'nin durumlarında sınanır (ADR 0909 §2).",
    ),
    (
        "cad.pointclouds.register",
        "too_many_cloud_points",
        "Bir bulut en çok 400 000 voksel noktası verir (REGISTER_MOST_POINTS) ve bir çağrı en çok 200 milyon nokta okur; ortak durumun taramaları 2 400 voksel noktası verir, okuma sınırı cad.pointclouds.region'ın durumlarında sınanır (ADR 0552, 1800).",
    ),
    (
        "cad.pointclouds.overlap",
        "too_many_cloud_points",
        "Bir çağrı en çok 200 milyon nokta okur (POINTCLOUD_MOST_COUNTED); ortak durumun dört taraması bu sınırın çok altında, sınır cad.pointclouds.region'ın durumlarında sınanır (ADR 0552, 1500).",
    ),
    (
        "cad.pointclouds.register",
        "cloud_source_unreadable",
        "Taramalar betiğin yazdığı metin dosyalarıdır, her durumda okunur; okunamayan kaynağın uyarısı pointcloud_areas::Scan'ındır ve cad.pointclouds.region'ın durumlarında sınanır (ADR 0552, 1800).",
    ),
    (
        "cad.pointclouds.overlap",
        "cloud_source_unreadable",
        "Taramalar betiğin yazdığı metin dosyalarıdır, her durumda okunur; okunamayan kaynağın uyarısı pointcloud_areas::Scan'ındır ve cad.pointclouds.region'ın durumlarında sınanır (ADR 0552, 1500).",
    ),
    (
        "road.terrains.cloud",
        "too_many_cloud_points",
        "Bir çağrı en çok 200 milyon nokta okur (POINTCLOUD_MOST_COUNTED); ortak durumun bulutu bu sınırın çok altında, sınır cad.pointclouds.region'ın durumlarında sınanır (ADR 0552).",
    ),
    (
        "map.survey.edit",
        "survey_full",
        "GNSS arşivi en çok 1000 kampanya, 10 000 oturum, 100 000 çözüm, 10 000 nokta ve 10 000 dayanan tutar; sınır sözleşmenin map_survey_problem kuralındadır, o kadar kayıtlı çizim ortak durumda taşınmaz (ADR 1340 §2).",
    ),
    (
        "map.survey.edit",
        "geoid_missing",
        "Projenin kotları ortometrikse kabul noktası projenin geoit modeliyle taşınır; model bu cihazda yoksa zincirin reddi aynen döner ve cad.crs.transform'un durumlarında sınanır (ADR 0631 §1).",
    ),
    (
        "map.survey.edit",
        "no_system",
        "Koordinat sistemi olmayan (yerel) harita projesine nokta zincirle taşınamaz; zincirin reddi aynen döner ve cad.crs.transform'un durumlarında sınanır (ADR 1230 §1).",
    ),
    (
        "map.survey.edit",
        "velocity_missing",
        "Kampanyanın hız ızgarası bu cihazın kitaplığında yoksa zincirin reddi aynen döner; ret cad.crs.transform'un durumlarında sınanır (ADR 0631 §3).",
    ),
    (
        "map.work.edit",
        "work_full",
        "Harita işi en çok 1000 öğe ve 10 000 türetme kaydı tutar; sınır sözleşmenin map_work_problem kuralındadır; 1000 öğelik çizim ortak durumda taşınmaz (ADR 1200 §1).",
    ),
    (
        "road.project.rebuild",
        "road_drawings_full",
        "Yeniden üretme kaydı yerinde yazar, sayıyı artırmaz; sınır sözleşmenin a_drawing_record_is_judged testinde (ADR 0911 §3).",
    ),
    (
        "road.alignments.label",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.profiles.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.sections.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.profiles.draw",
        "invalid_road_corridor",
        "Şev ve platform satırları koridoru road_corridors::make ile kurar; bu ret koridor kurulamayınca gelir ve road.corridors.draw/query durumlarında sınanır (ADR 0989).",
    ),
    (
        "road.profiles.draw",
        "no_terrain",
        "Şev ve platform satırları koridoru road_corridors::make ile kurar; bu ret koridor kurulamayınca gelir ve road.corridors.draw/query durumlarında sınanır (ADR 0989).",
    ),
    (
        "road.sheets.plan",
        "unknown_corridor",
        "Pafta, şev ve platform satırlarını road.profiles.draw'ın denetiminden geçirir; bu ret onun corridor durumlarında sınanır (ADR 0989).",
    ),
    (
        "road.sheets.plan",
        "invalid_label",
        "Pafta, şev ve platform satırlarını road.profiles.draw'ın denetiminden geçirir; bu ret onun corridor durumlarında sınanır (ADR 0989).",
    ),
    (
        "road.sheets.plan",
        "invalid_road_corridor",
        "Pafta, şev ve platform satırlarını road.profiles.draw'ın denetiminden geçirir; bu ret onun corridor durumlarında sınanır (ADR 0989).",
    ),
    (
        "road.sheets.plan",
        "no_terrain",
        "Pafta, şev ve platform satırlarını road.profiles.draw'ın denetiminden geçirir; bu ret onun corridor durumlarında sınanır (ADR 0989).",
    ),
    (
        "road.profiles.draw",
        "invalid_haul",
        "Hafriyat satırları Brükneri road_hauls::read ve kübajı road_volumes::compute_on ile okur; bu ret onlar okunamayınca gelir ve road.hauls.query durumlarında sınanır (ADR 0995).",
    ),
    (
        "road.profiles.draw",
        "unknown_volume",
        "Hafriyat satırları Brükneri road_hauls::read ve kübajı road_volumes::compute_on ile okur; bu ret onlar okunamayınca gelir ve road.hauls.query durumlarında sınanır (ADR 0995).",
    ),
    (
        "road.sheets.plan",
        "unknown_haul",
        "Pafta, hafriyat satırlarını road.profiles.draw'ın denetiminden geçirir; bu ret onun haul durumlarında ya da road.hauls.query'de sınanır (ADR 0995).",
    ),
    (
        "road.sheets.plan",
        "invalid_haul",
        "Pafta, hafriyat satırlarını road.profiles.draw'ın denetiminden geçirir; bu ret onun haul durumlarında ya da road.hauls.query'de sınanır (ADR 0995).",
    ),
    (
        "road.sheets.plan",
        "unknown_volume",
        "Pafta, hafriyat satırlarını road.profiles.draw'ın denetiminden geçirir; bu ret onun haul durumlarında ya da road.hauls.query'de sınanır (ADR 0995).",
    ),
    (
        "road.corridors.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.guardrails.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.culverts.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.walls.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.platforms.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.platforms.draw",
        "invalid_platform",
        "Çizimin denetimi platformu okuyarak yapar; okunamayan platform (kurulamayan yüzey, tesviye edilemeyen sınır) road.platforms.query'nin durumlarında, sınır retleri road.platforms.edit'te sınanır; tanımı geçerli bir platform yazıldıktan sonra yüzeyin bozulması ayrı bir sahne ister.",
    ),
    (
        "road.junctions.draw",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.terrains.contours",
        "road_drawings_full",
        "Proje en çok 1000 yol çizimi tutar; sınır sözleşmenin a_drawing_record_is_judged testinde, kaydı geri alan adım road_drawings birim testinde sınanır (ADR 0911 §1).",
    ),
    (
        "road.stakeout.send",
        "stakeout_unsolved",
        "Ortak çizimde kesitsiz km yalnız yüzeysiz koridorda olur, o da hiç nokta vermez ve gönderme reddedilir; uyarının metni road.stakeout.query'nin durumlarında sınanır, gönderme cetvelin uyarılarını olduğu gibi taşır (ADR 0908 §9).",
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
        "cad.addresses.compare",
        "register_cut",
        "Uyarı 250 000 satırdan uzun kayıtta verilir; o boyda bir dosya ortak durumlara konmaz, addresses_compare.rs'in a_register_longer_than_is_read_says_so testi sınırdan uzun bir kayıtla sınar (ADR 0736).",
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
        "cad.zoning.roads.create",
        "slots_exhausted",
        "Document::add_many yolların toplu yazımını bütün reddeder; son yuva ve atomiklik domain the_last_slot_is_given_and_then_adding_is_refused_whole testinde sınanır (ADR 9255).",
    ),
    (
        "cad.zoning.setbacks.draw",
        "slots_exhausted",
        "Document::add_many sınırları bütün yazar ya da hiç; son yuva ve atomiklik domain the_last_slot_is_given_and_then_adding_is_refused_whole testinde sınanır (ADR 9255).",
    ),
    (
        "cad.zoning.parcels.layout",
        "slots_exhausted",
        "Document::add_many parselleri bütün yazar ya da hiç; son yuva ve atomiklik domain the_last_slot_is_given_and_then_adding_is_refused_whole testinde sınanır (ADR 9255).",
    ),
    (
        "cad.zoning.roads.grid",
        "slots_exhausted",
        "Yol ızgarası yollarını cad.zoning.roads.create'in yazımıyla yazar; Document::add_many'nin toplu reddi orada ve domain the_last_slot_is_given_and_then_adding_is_refused_whole testinde sınanır (ADR 9255).",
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
        "cad.addresses.normalize",
        "layer_hidden",
        "uyarı kapı katmanının ortak denetiminindir (checks::layer_at), cad.circle.create'in ve cad.arc.create'in durumlarında; adres durumlarının katmanları görünür (ADR 0647 §2)",
    ),
    (
        "cad.sensors.ingest",
        "source_unreachable",
        "adres ağ ister, ortak durumların koşucusu ağa çıkmaz; python/tests/test_sensors.py yerel bir SensorThings sunucusuyla sınar (ADR 0646 §4)",
    ),
    (
        "cad.sensors.ingest",
        "layer_hidden",
        "uyarı yazılan katmanın ortak denetiminindir (checks::layer_at), cad.circle.create'in ve cad.arc.create'in durumlarında; sensör durumlarının katmanları görünür (ADR 0646 §4)",
    ),
    (
        "cad.stac.prepare",
        "crs_unofficial",
        "ED50'de varlık veren bir STAC kataloğu yok; ED50'nin resmî olmayan yolu cad.rasters.reproject'in ED50 UTM 36N durumunda (ADR 0644 §3)",
    ),
    (
        "cad.field.package",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); paket yanına geçici yazılır, adı değiştirilir, yazılamayınca geçici dosya silinir ve reddedilir (ADR 1920 §2)",
    ),
    (
        "cad.gis.detach",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); bağın koptuğu dosya yerinde güncellenir, yazılamayınca reddedilir (ADR 0634 §2)",
    ),
    (
        "file.import.gpkg",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.fgb",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.csv",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.gml",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.parquet",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.shp",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.geojson",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.kml",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (klasörü olmayan yol invalid_file_path ile önceden reddedilir); reddedilenler dosyasının geçici adla yazılıp yerine konması ve yazılamayınca hiçbir şey bırakmaması import_merge.rs'in a_rejects_file_that_cannot_be_written_refuses_and_leaves_nothing testinde (ADR 0628 §6)",
    ),
    (
        "file.import.fgb",
        "duplicate_key",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.fgb",
        "merge_key_not_found",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.gml",
        "duplicate_key",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.gml",
        "merge_key_not_found",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.shp",
        "duplicate_key",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.shp",
        "merge_key_not_found",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.kml",
        "duplicate_key",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.kml",
        "merge_key_not_found",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.shp",
        "merge_key_required",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.kml",
        "merge_key_required",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "file.import.kml",
        "rows_rejected",
        "birleştirme bütün dosya içe aktarmalarının tek yoludur (import_merge::merge; GeoPackage, FlatGeobuf, CSV, GML ve GeoParquet file_import_gpkg::run_read'den, Shapefile, GeoJSON ve KML file_import_gis::write_checked'ten); kodları file.import.merge.json'da GeoPackage, GeoParquet, CSV ve GeoJSON'la verilir (ADR 0628 §5)",
    ),
    (
        "cad.polygon.regular",
        "area_clipped",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.polygon.regular",
        "area_covered",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.polygon.regular",
        "corners_joined",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.polygon.regular",
        "neighbours_locked",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.sector.create",
        "area_clipped",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.sector.create",
        "area_covered",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.sector.create",
        "corners_joined",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.sector.create",
        "neighbours_locked",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.revcloud.create",
        "area_clipped",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.revcloud.create",
        "area_covered",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.revcloud.create",
        "corners_joined",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.revcloud.create",
        "neighbours_locked",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); cad.polygon.create.area-rules.json'da Kapalı alan ve Dikdörtgen'le, dik köşeli alanların hücre başvurusuyla sınanır; eğri kenarlı şekil o başvuruya girmez (ADR 0622 §9)",
    ),
    (
        "cad.entities.adjoin",
        "area_covered",
        "bölge kaçınılan katmanın alanına bütünüyle düşmez: bölgeyi komşular kapatır; reddin kendisi cad.polygon.create.area-rules.json'da (ADR 0622 §9)",
    ),
    (
        "cad.entities.adjoin",
        "neighbours_locked",
        "kilitli komşu Topoloji'nin ortak yolundadır; cad.polygon.create.area-rules.json'da sınanır (ADR 0622 §9)",
    ),
    (
        "cad.entities.adjoin",
        "too_few_corners",
        "çekirdeğin bulduğu bölgenin en az üç köşesi vardır; ret cad.polygon.create'in denetimidir (ADR 0622 §9)",
    ),
    (
        "cad.entities.adjoin",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.entities.adjoin",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında (ADR 0199 §2)",
    ),
    (
        "cad.processing.run",
        "table_not_replaceable",
        "aynı adlı karo ya da eklenti tablosu taşıyan GeoPackage ortak durumda kurulmaz: processing_sink.rs'teki a_table_of_another_kind_is_not_replaced sınar (ADR 0549 §1)",
    ),
    (
        "cad.processing.batch",
        "table_not_replaceable",
        "toplu işin sonucu cad.processing.run'ın yazıcısıyla yazılır (batch_sink.rs → write_sink): processing_sink.rs'te sınanır (ADR 0549 §1, 0593 §1)",
    ),
    (
        "cad.processing.batch",
        "crs_mismatch",
        "toplu işin sonucu cad.processing.run'ın yazıcısıyla yazılır (batch_sink.rs → write_sink): sistemi başka dosya orada sınanır (ADR 0549 §1, 0593 §1)",
    ),
    (
        "cad.processing.batch",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz; yazıcı cad.processing.run'ınkiyle aynı (ADR 0593 §1)",
    ),
    (
        "cad.processing.batch",
        "input_too_large",
        "kaynaktan okumanın sınırı cad.processing.run'ınkiyle aynı stage'te, a_source_input_stops_at_its_cap testinde (ADR 0592 §1, 0593 §2)",
    ),
    (
        "cad.processing.batch",
        "export_losses",
        "kayıplar cad.processing.run'ın yazıcısının sözü (sink_answer); toplu iş aynı yazıcıdan geçer (ADR 0593 §1)",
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
        "sisteme çevirme DXF'inkiyle aynı yoldur (file_import.rs move_into_project); file.import.dxf'in ortak durumları sınar (plan/geometri.md GM-51)",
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
        "cad.sources.edit",
        "import_losses",
        "ADR 0629 §4'ten beri ortak dosyaların geniş tam sayısı, dilimli zamanı ve ikili değeri kayıpsız gelir; kalan kayıplar (1 MiB'ı aşan ikili, sonlu olmayan sayı) geopackage::tests::what_a_cell_cannot_keep_is_said ile sınanır",
    ),
    (
        "file.import.csv",
        "import_losses",
        "ADR 0629 §4'ten beri ortak dosyaların geniş tam sayısı, dilimli zamanı ve ikili değeri kayıpsız gelir; kalan kayıplar (1 MiB'ı aşan ikili, sonlu olmayan sayı) geopackage::tests::what_a_cell_cannot_keep_is_said ile sınanır",
    ),
    (
        "file.import.fgb",
        "import_losses",
        "ADR 0629 §4'ten beri ortak dosyaların geniş tam sayısı, dilimli zamanı ve ikili değeri kayıpsız gelir; kalan kayıplar (1 MiB'ı aşan ikili, sonlu olmayan sayı) geopackage::tests::what_a_cell_cannot_keep_is_said ile sınanır",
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
        "cad.objects.derive",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.entities.create'in durumlarında; türetilen nesneler onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.survey.points",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.entities.create'in durumlarında; noktalar onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.survey.points",
        "invalid_attribute",
        "katmanın alanına uymayan değer: ortak denetim cad.entities.create'in durumlarında; noktanın yazdığı Ad, Tür ve Z (m) metindir (ADR 0070, 0622 §9)",
    ),
    (
        "cad.roads.edit",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.entities.create'in durumlarında; yollar onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.roads.edit",
        "invalid_attribute",
        "katmanın alanına uymayan değer: ortak denetim cad.entities.create'in durumlarında; yolun yazdığı Tür ve Genişlik metindir (ADR 0198, 0622 §9)",
    ),
    (
        "cad.roads.edit",
        "degenerate_shape",
        "çekirdek iki noktalı temiz eksenden ve iki kenardan her zaman halka kurar; girdiyle ulaşılmaz, savunma (ADR 0198, 0622 §9)",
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
        "cad.objects.derive",
        "invalid_attribute",
        "katmanın alanına uymayan değer: ortak denetim cad.entities.create'in durumlarında; boş öznitelik adı da bu koddur ve durumda (ADR 0622 §9)",
    ),
    (
        "cad.shapes.edit",
        "degenerate_shape",
        "çekirdeğin sonucu sözleşmenin geometrisine çevrilemezse verilir; çekirdek yalnız çizgi, çoklu çizgi ve alan döndürür, girdiyle ulaşılmaz (ADR 0622 §9)",
    ),
    (
        "cad.parcels.create",
        "not_a_layer",
        "parselin katmanı sabittir (parsel): yeni projede ve aynı adımda açılan hep katmandır; parsel adında bir grup ancak elle kurulur, denetimi cad.polygon.create'in ortak yolundadır (checks::layer, ADR 0622 §9)",
    ),
    (
        "cad.parcels.create",
        "invalid_attribute",
        "katmanın alanlarına göre öznitelik: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında; parsel onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.parcels.create",
        "attribute_required",
        "katmanın zorunlu alanı: her oluşturan komutun ortak denetimi (checks::object_attrs), cad.polygon.create'in durumlarında; parsel onun yolundan yazar (ADR 0199 §2, 0622 §9)",
    ),
    (
        "cad.parcels.create",
        "neighbours_locked",
        "Çakışma ve Topoloji her alan yazan komutun ortak yoludur (polygon::ruled_areas, area_rules.rs); kilitli komşu cad.polygon.create.area-rules.json'da sınanır (ADR 0622 §9)",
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
        "cad.entities.delete",
        "relation_too_large",
        "on bin alt kayıt gerektirir; ortak durum dosyası için çok büyük, sınır delete.rs'in MOST_FOLLOWED'ıdır ve relation_effects onu sayar (ADR 0440 §1)",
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
        "cad.entities.relate",
        "too_many_pairs",
        "bir milyondan çok çift için binlerce kimlik gerekir; durum dosyasını büyütmeye değmez, sınır entities_relate.rs'in MAX_RELATE_PAIRS denetimidir (ADR 0501 §3)",
    ),
    (
        "cad.entities.select",
        "too_many_points",
        "100 001 noktalı ya da kimlikli durum dosyayı megabaytlarca büyütür; bu dosyanın selections_beyond_the_limit testinde",
    ),
    (
        "cad.meshes.region",
        "too_many_mesh_values",
        "2 milyon değer ya da 100 000'i aşan yüz listesi yüz binlerce yüzlü bir mesh dosyası ister (megabaytlarca); değer sınırının aynı denetimi cad.meshes.profile'ın üç meshli durumunda (ADR 0645 §7)",
    ),
    (
        "cad.meshes.query",
        "too_many_mesh_values",
        "2 milyon değer için yüz binlerce adımlı bir zaman ekseni gerekir (megabaytlarca dosya); sınır meshes.rs'in MESH_MOST_VALUES denetimidir, kendi birim testinde (ADR 0552 §2)",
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
        "map.work.edit",
        "invalid_profile",
        "KentOS'un profilleri tutar; projenin bozuk profil dosyası cad.profiles.apply'ın aynı okuyucusunun durumunda (ADR 4880)",
    ),
    (
        "map.work.edit",
        "profile_field_differs",
        "profil cad.profiles.apply'ın yazıcısıyla yazılır; uyarısı onun durumlarında (ADR 4880)",
    ),
    (
        "map.work.edit",
        "profile_domain_differs",
        "profil cad.profiles.apply'ın yazıcısıyla yazılır; uyarısı onun durumlarında (ADR 4880)",
    ),
    (
        "map.work.edit",
        "profile_layer_skipped",
        "profil cad.profiles.apply'ın yazıcısıyla yazılır; uyarısı onun durumlarında (ADR 4880)",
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
        "cad.layers.service",
        "layer_has_objects",
        "ortak durumu yok; masaüstünün Harita servisi penceresi nesneli katmanı önermez",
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
        "cad.shapes.edit",
        "neighbour_invalid",
        "beklenmez: Paralel kaydır köşeleri yalnız taşır, komşunun köşe sayısı değişmez; uyarı çekirdeğin kuralı değişirse diye yazılır (ADR 1960)",
    ),
    (
        "cad.entities.stretch",
        "neighbour_invalid",
        "beklenmez: Esnet köşeleri yalnız taşır, komşunun köşe sayısı değişmez; uyarı çekirdeğin kuralı değişirse diye yazılır (ADR 0254 §2)",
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
        "cad.forms.submit",
        "source_readonly",
        "commit'in dosyası cad.sources.sync'in with'iyle aynı yoldan yazılır (sources::commit); salt okunur tablonun reddi cad.sources.sync.together.json'da, dosyanın izni fixture'ın yazılabilirliğine bağlı (ADR 0532 §1)",
    ),
    (
        "cad.forms.submit",
        "source_changed",
        "commit'in dosyası cad.sources.sync'in with'iyle aynı yoldan yazılır; dosyanın katman onunla eşleştikten sonra değişmesi cad.sources.sync.together.json'da, bağın sürümü kurulumda dosyanın kendi özetidir (ADR 0532 §1)",
    ),
    (
        "cad.forms.submit",
        "geometry_mismatch",
        "commit'in dosyası cad.sources.sync'in with'iyle aynı yoldan yazılır; tablonun tutamadığı geometri cad.sources.sync.together.json'da (ADR 0532 §1)",
    ),
    (
        "cad.forms.submit",
        "file_unwritable",
        "dosyaya yazan execute ortak durumlarda yok (fixture dosyası değişirdi); geçici kopyada source_relations.rs sınar (ADR 0532 §1)",
    ),
    (
        "cad.processing.run",
        "crs_mismatch",
        "dosyada çizimin sistem kimliğiyle başka bir sistem olması: ortak durumların dosyaları (qgis.gpkg 5256) çizimin 5254'ünü taşımaz; sistemi başka bir dosyayı geçici klasörde processing_sink.rs kurar ve sınar (ADR 0549 §1)",
    ),
    (
        "cad.sources.relate",
        "file_unwritable",
        "dosyaya yazan execute ortak durumlarda yok (fixture dosyası değişirdi); geçici kopyada source_relations.rs sınar (ADR 0532 §2)",
    ),
    (
        "cad.sources.sync",
        "file_unwritable",
        "dosyaya yazan execute ortak durumlarda yok (fixture dosyası değişirdi); geçici kopyada sources.rs sınar",
    ),
    (
        "cad.sources.edit",
        "key_not_unique",
        "anahtarı yinelenen tablonun uyarısı: ortak durumların tabloları sabit; yinelenen anahtarlı yeniden yazılmış tabloyu geçici kopyada sources.rs sınar (ADR 0533 §1)",
    ),
    (
        "cad.sources.edit",
        "label_pins_lost",
        "alanın değişmesinde iğne yalnız park yeri dolunca (100 000 nesne) ya da satırın kimliği başka bir kayıt olunca kaybolur; ortak durumların dosyası sabit ve katman değişmişken alan değişmez; aynı kod cad.sources.sync'in durumlarında ve sources.rs'in geçici kopya testlerinde verilir (ADR 0578 §3)",
    ),
    (
        "cad.sources.sync",
        "label_pins_parked",
        "okumada iğnenin park edilmesi, nesnenin satırının alanın dışına çıkmasını (dosyanın yazılması) ister; ortak durumlar dosyaya yazmaz: kural cad.sources.edit'in alan durumlarında, dosyanın yazılmasıyla olanı sources.rs'in geçici kopya testinde sınanır (ADR 0578 §3)",
    ),
    (
        "cad.sources.sync",
        "label_pins_restored",
        "okumada park edilmiş iğnenin geri verilmesi, satırın alana girmesini (dosyanın yazılmasını) ister; ortak durumlar dosyaya yazmaz: kural cad.sources.edit'in alan durumlarında, geçici kopyada sources.rs'te sınanır (ADR 0578 §3)",
    ),
    (
        "cad.sources.edit",
        "label_pins_moved",
        "pinin başka satıra anahtarıyla taşınması kaynağın yeniden yazılmasını ister (satır kimlikleri değişir); ortak durumlar dosyaya yazmaz, geçici kopyada sources.rs sınar (ADR 0533 §1)",
    ),
    (
        "cad.sources.edit",
        "too_many_sources",
        "1000 bağlı katmanlık kurulum durum dosyasını büyütür; sınır sources.rs'te ve sözleşmenin sources_problem'inde",
    ),
    (
        "cad.sources.edit",
        "no_row_key",
        "view ve sorgu katmanı yalnız veritabanında; ev sahibinin sağlayıcısı uygulamanın testlerinde kayıtlı değil, durum kentos-postgis'in postgis_cases.py ile koşan testlerinde (ADR 0582)",
    ),
    (
        "cad.sources.edit",
        "row_key_not_unique",
        "view ve sorgu katmanı yalnız veritabanında; ev sahibinin sağlayıcısı uygulamanın testlerinde kayıtlı değil, durum kentos-postgis'in postgis_cases.py ile koşan testlerinde (ADR 0582)",
    ),
    (
        "cad.processing.run",
        "input_too_large",
        "bir milyon kaydı aşan kaynak durum dosyasını büyütür; sınır sources_query.rs'in stage'inde, a_source_input_stops_at_its_cap testinde (ADR 0592 §1)",
    ),
    (
        "cad.sources.query",
        "order_too_large",
        "200 000 kaydı aşan tablo durum dosyasını büyütür; sınır geçici dosyada sources_query.rs'in an_order_here_keeps_at_most_two_hundred_thousand_records'ında (ADR 0591 §2)",
    ),
    (
        "cad.sources.query",
        "no_row_key",
        "view ve sorgu katmanı yalnız veritabanında; ev sahibinin sağlayıcısı uygulamanın testlerinde kayıtlı değil, durum kentos-postgis'in postgis_cases.py ile koşan testlerinde (ADR 0582)",
    ),
    (
        "cad.sources.query",
        "row_key_not_unique",
        "view ve sorgu katmanı yalnız veritabanında; ev sahibinin sağlayıcısı uygulamanın testlerinde kayıtlı değil, durum kentos-postgis'in postgis_cases.py ile koşan testlerinde (ADR 0582)",
    ),
    (
        "cad.sources.sync",
        "source_others",
        "satır düzeyinde yazma yalnız veritabanında; aynı tabloyu ikinci düzenleyici (başka bir CBS istemcisi) değiştirir, kentos-postgis'in postgis_cases.py ile koşan testlerinde (ADR 0582)",
    ),
    (
        "cad.sources.sync",
        "source_reference",
        "yabancı anahtarı yalnız veritabanı zorlar: KentOS GeoPackage'a SQLite'ın foreign_keys anahtarı kapalı yazar; ret kentos-postgis'in postgis_cases.py ile koşan testinde (ADR 0755 §5)",
    ),
    (
        "cad.sources.sync",
        "constraints_unread",
        "kısıtlar tablonun okunduğu dosyadan ve bağlantıdan okunur: tablo okunup kısıtları okunamayan bir ortak durum kurulamaz; uyarının metni sources/constraints.rs'in unread'inde (ADR 0755 §1)",
    ),
    (
        "cad.sources.edit",
        "constraints_unread",
        "kısıtlar tablonun okunduğu dosyadan ve bağlantıdan okunur: tablo okunup kısıtları okunamayan bir ortak durum kurulamaz; uyarının metni sources/constraints.rs'in unread'inde (ADR 0755 §1)",
    ),
    (
        "cad.sources.sync",
        "rows_denied",
        "yetki ve satır güvenliği yalnız veritabanında: GeoPackage'ın satır hakkı yoktur; kentos-postgis'in postgis_cases.py ile koşan testi satır güvenliği politikalı bir hesapla sınar (ADR 0585)",
    ),
    (
        "cad.layers.columns",
        "source_unreachable",
        "kaynağın okunamaması sürücünün iletisini ve makinenin yolunu taşır, ortak durumda sabitlenmez; dosyası gitmiş tablonun add ve refresh retlerini tests/all/layers_columns.rs'in a_table_whose_file_is_gone_is_said'i sınar (ADR 9318)",
    ),
    (
        "cad.sources.describe",
        "source_unreachable",
        "veritabanına ulaşılıp ulaşılmadığı ev sahibinin sağlayıcısına bağlı (Python kaydeder, uygulamanın testleri kaydetmez); sağlayıcısız ret sources.rs'te, ulaşılamayan veritabanı kentos-postgis'in testlerinde (ADR 0505)",
    ),
    (
        "cad.sources.edit",
        "source_unreachable",
        "veritabanına ulaşılıp ulaşılmadığı ev sahibinin sağlayıcısına bağlı (Python kaydeder, uygulamanın testleri kaydetmez); sağlayıcısız ret sources.rs'te, ulaşılamayan veritabanı kentos-postgis'in testlerinde (ADR 0505)",
    ),
    (
        "cad.sources.sync",
        "source_unreachable",
        "veritabanına ulaşılıp ulaşılmadığı ev sahibinin sağlayıcısına bağlı (Python kaydeder, uygulamanın testleri kaydetmez); sağlayıcısız ret sources.rs'te, ulaşılamayan veritabanı kentos-postgis'in testlerinde (ADR 0505)",
    ),
    (
        "cad.sources.reconcile",
        "file_unwritable",
        "yazılamayan dosya ortak durumda kurulamaz; salt okunur kopyada katmanın yanının da geri alındığını reconcile.rs'in a_file_that_cannot_be_written_takes_nothing_into_the_layer'ı sınar (ADR 0538)",
    ),
    (
        "cad.sources.reconcile",
        "field_base_missing",
        "tabanın alan kaydı olmayan nesne (eski sürümde bağlanmış ya da kayıtları 8 MiB'a sığmayan katman) ortak durum setup'ında üretilemez: özetleri yeniden hesaplamak KentOS'un özet kuralını kopyalamak olurdu; reconcile.rs'in a_base_without_field_records_conflicts_as_a_whole_and_says_so'su kaydı kaldırıp sınar (ADR 0553 §1)",
    ),
    (
        "cad.sources.reconcile",
        "invalid_extent",
        "bağdaki alan sınırı tablonun sistemine çevrilemediğinde; ortak durumların sistemleri birbirine çevrilir (ADR 0510, 0538)",
    ),
    (
        "cad.sources.reconcile",
        "source_changed",
        "dosya uzlaştırmanın okuması ile yazması arasında değişirse; iki adım arası tek çağrının içinde ortak durumda kurulamaz, yazmanın denetimi cad.sources.sync'inkidir (ADR 0538 §2)",
    ),
    (
        "cad.sources.reconcile",
        "source_unreachable",
        "veritabanına ulaşılıp ulaşılmadığı ev sahibinin sağlayıcısına bağlı (Python kaydeder, uygulamanın testleri kaydetmez); sağlayıcısız ret sources.rs'te (ADR 0505, 0538)",
    ),
    (
        "cad.processing.tools",
        "tools_unavailable",
        "her ev sahibi işlem araçlarını kaydeder, ortak durumların koşucusu da; kaydedilmeyen ortamın reddi uygulamanın kendi testinde (processing_run.rs)",
    ),
    (
        "cad.processing.run",
        "tools_unavailable",
        "her ev sahibi işlem araçlarını kaydeder, ortak durumların koşucusu da; kaydedilmeyen ortamın reddi uygulamanın kendi testinde (processing_run.rs)",
    ),
    (
        "cad.processing.batch",
        "tools_unavailable",
        "her ev sahibi işlem araçlarını kaydeder, ortak durumların koşucusu da; kaydedilmeyen ortamın reddi uygulamanın kendi testinde (processing_run.rs)",
    ),
    (
        "cad.pipes.check",
        "tools_unavailable",
        "her ev sahibi işlem araçlarını kaydeder, ortak durumların koşucusu da; ağı kuran araçların reddi cad.processing.run'ınkiyle aynıdır (ADR 1640)",
    ),
    (
        "cad.scenarios.impact",
        "tools_unavailable",
        "her ev sahibi işlem araçlarını kaydeder, ortak durumların koşucusu da; ağ üzerinden erişimin ağı cad.pipes.check'inki gibi araçların ağ kurucusuyla kurulur (ADR 5060)",
    ),
    (
        "cad.scenarios.impact",
        "invalid_network",
        "ağ önce adıyla ya da kimliğiyle bulunur (unknown_network); tanım Ağlar'da kaydedilirken denetlenir, kurulamayan ağın reddi yalnız aradaki bir değişime karşıdır (ADR 5060)",
    ),
    (
        "cad.scenarios.record",
        "tools_unavailable",
        "karşılaştırmayı cad.scenarios.impact'in yoluyla yapar; ret onunkiyle aynıdır (ADR 5060)",
    ),
    (
        "cad.scenarios.record",
        "invalid_network",
        "karşılaştırmayı cad.scenarios.impact'in yoluyla yapar; ret onunkiyle aynıdır (ADR 5060)",
    ),
    (
        "cad.scenarios.record",
        "terrain_unbuildable",
        "karşılaştırmayı cad.scenarios.impact'in yoluyla yapar; tek noktalı yüzeyin reddi onun durumlarında (ADR 5060)",
    ),
    (
        "cad.pipes.check",
        "invalid_network",
        "ağ kurulurken yalnız projede olmayan kimlik reddedilir; komut ağı önce adıyla ya da kimliğiyle bulur (unknown_network), bu ret yalnız aradaki bir değişime karşıdır (ADR 1640)",
    ),
    (
        "cad.pipes.profile",
        "tools_unavailable",
        "ağı cad.pipes.check'in yoluyla kurar (pipes_check::load); kaydedilmeyen araçların reddi onunkiyle aynıdır (ADR 1640, 1860)",
    ),
    (
        "cad.pipes.profile",
        "invalid_network",
        "ağı cad.pipes.check'in yoluyla kurar (pipes_check::load); ağ önce adıyla ya da kimliğiyle bulunur (unknown_network), bu ret yalnız aradaki bir değişime karşıdır (ADR 1640, 1860)",
    ),
    (
        "cad.sources.sync",
        "invalid_extent",
        "bağdaki alan sınırı tablonun sistemine çevrilemediğinde; ortak durumların sistemleri birbirine çevrilir (ADR 0510)",
    ),
    (
        "cad.processing.run",
        "file_unwritable",
        "yazılamayan disk ortak durumda kurulamaz (plan dosya yazmaz); geçici adla yazılıp yerine konan dosya kentos-processing'in sink testinde",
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
        "Şablon okuyucusunun ve cad.sheets.edit çekirdeğinin retleri (cad.sheets.create'inkiler gibi; çekirdeğin testleri); kat retleri ve levels_have_sheets, not_fixed_map, bad_drawing_info ortak durumlarda (ADR 0718).",
    ),
    (
        "cad.readjustment.sheets",
        "*",
        "Şablon okuyucusunun ve cad.sheets.edit çekirdeğinin retleri (cad.sheets.levels'inkiler gibi; çekirdeğin testleri) ve cad.readjustment.scope'un kendi retleri (onun ortak durumlarında); kısmen giren parsel, kimlik, şablon, seçenek ve var olan pafta retleri ortak durumlarda (ADR 2680).",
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
        "cad.stac.search",
        "stac_unavailable",
        "ortak durumların koşucusu kayıtlı cevaplı bir ağ kaydeder; ağsız ev sahibi stac_search.rs'in birim testinde (ADR 0528 §2)",
    ),
    (
        "cad.sources.edit",
        "network_share",
        "ağ dosya sistemi (NFS, SMB, sshfs) ortak durumda kurulamaz; bağlama noktasının okunuşu file_place.rs'in testlerinde Linux'un ve macOS'un tablolarıyla sınanır (ADR 0627 §8)",
    ),
    (
        "cad.rasters.gpkgread",
        "file_unwritable",
        "yazılamayan disk ya da geri okununca aynı çıkmayan GeoTIFF ortak durumda kurulamaz (plan dosya yazmaz); geçici adla yazılıp geri okunarak yerine konması gpkg_tiles_files.rs'te sınanır (ADR 0556 §3)",
    ),
    (
        "cad.profiles.import",
        "file_unwritable",
        "yazılamayan klasör ortak durumda kurulamaz (plan dosya yazmaz); klasörün yerinde dosya olması ve eski dosyanın olduğu gibi kalması, yazılan dosyanın geri okunması ve yarım dosyanın kalmaması profile_files.rs'te sınanır (ADR 0558 §3)",
    ),
    (
        "cad.rasters.gpkgwrite",
        "file_unwritable",
        "yazılamayan disk ya da geri okununca aynı çıkmayan GeoPackage ortak durumda kurulamaz (plan dosya yazmaz); geçici adla yazılıp geri okunarak yerine konması ve yarım dosyanın kalmaması gpkg_tiles_files.rs'te sınanır (ADR 0556 §4)",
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
    (
        "cad.topology.repair",
        "mixed_dimensions",
        "Karışım, Z'li alanla Z'siz alanın çakışmasını onaran ya da Z'li çok halkalı alanın tek halkasını düzlemde yeniden yazan adımda çıkar (geometri çekirdeğinin topology_rules::fixes'i); topology_rules_cases.py başvurusunun bulguları Z'siz alanlarla kuruludur, Z'li bir kurulumu ve anahtarı yok. Yazım cad.entities.edit'in aynı denetiminden geçer ve girdinin mixedDimensions'ını ona verir; soru, work ve drop o komutun ve cad.topology.clean'in durumlarında sınanır (ADR 9407 karar 12).",
    ),
    (
        "cad.topology.repair",
        "elevation_lost",
        "Z'li nesneye uygulanan düzeltme ortak durumlarda yok (kurulumun alanları Z'sizdir); düzeltmenin düzlemde yazdığı halkanın kaybı da drop'un uyarısı da cad.entities.edit'in aynı yazımından gelir ve onun durumlarında sınanır (ADR 9407 karar 11 ve 12).",
    ),
];

/// The codes of one rule several commands share, each reached by some of them: (commands, codes, why).
const UNREACHED_SHARED: &[(&[&str], &[&str], &str)] = &[(
    &[
        "file.import.dxf",
        "file.import.dwg",
        "file.import.ncz",
        "file.import.shp",
        "file.import.geojson",
        "file.import.kml",
        "file.import.gpkg",
        "file.import.csv",
        "file.import.parquet",
        "file.import.fgb",
        "file.import.gml",
    ],
    &[
        "invalid_heights",
        "vertical_datum",
        "heights_unknown",
        "geoid_required",
        "geoid_missing",
        "vertical_unsupported",
        "z_dropped",
    ],
    "İçe almanın Z'leri tek yoldan geçer (import_zs::ImportZs → crs_heights::rule, cad.layers.reproject'inkiyle aynı kural): soru, bırakma ve çevirme file.import.geojson'un, .shp'nin, .csv'nin ve .dxf'in durumlarında, her ret kodu cad.layers.reproject.z'nin durumlarında sınanır; DWG ve NCZ DXF'in, CSV, FlatGeobuf, Parquet ve GML GeoPackage'ın yolundan geçer (ADR 9407 karar 32).",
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
