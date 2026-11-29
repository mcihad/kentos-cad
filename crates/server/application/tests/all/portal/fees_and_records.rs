//! Fees by tariff, signed files, kept records, personal data, figures and transfers in the live project.

use super::*;

/// A tariff of 2464's structure with example rates.
pub(super) fn priced_tariff() -> kentos_contracts::FeeDefinition {
    let mut d = kentos_application::portal::fees::template();
    for (row, rate) in d.tables[0]
        .rows
        .iter_mut()
        .zip([12.0, 24.0, 36.0, 48.0, 60.0, 48.0, 72.0, 96.0, 120.0])
    {
        row.rate = rate;
    }
    for t in &mut d.tables[1..] {
        t.rows[0].rate = 1.25;
        t.rows[1].rate = 3.75;
    }
    d.payment_note = Some("Vezneye ya da belediyenin hesabına dosya numarasıyla ödenir.".into());
    d
}

#[tokio::test]
pub(super) async fn fees_are_issued_by_the_tariff_and_paid_before_the_permit() {
    use kentos_application::portal::fees;
    use kentos_contracts::{
        FeeAssess, FeeAssessmentState, FeeCancel, FeePaid, FeeScheduleCopy, FeeScheduleEdit,
    };

    let Some(db) = TestDb::create().await else {
        return;
    };
    let store = blobs();
    let root = sistem(&db).await;
    let tenant = municipality(&db, &root, "harcli", "mehmet").await;
    let mehmet = signed_in(&db, "mehmet").await;
    let owner = tenancy::access(&db.app, &mehmet, tenant).await.unwrap();
    let (zeynep, zeynep_access) = staff(&db, &mehmet, tenant, "zeynep", TenantRole::Editor).await;
    let (ali, _) = staff(&db, &mehmet, tenant, "ali", TenantRole::ProjectManager).await;
    let ayse = professional(&db, &root, "ayse", Profession::Architect).await;
    let id = dossiers::create_application(
        &db.app,
        &ayse,
        &ApplicationCreate {
            tenant_id: tenant.to_string(),
            kind: "building_permit".into(),
            title: "412 ada 7 parsel konut yapı ruhsatı".into(),
            description: "Bodrum, zemin ve 3 kat.".into(),
            site: site(),
            owner_name: Some("Hasan Er".into()),
            office_id: None,
        },
    )
    .await
    .unwrap();
    add_file(
        &db,
        &store,
        &ayse,
        id,
        ("mimari.pdf", b"%PDF-1.4 mimari", "architectural"),
        Purpose::Package,
    )
    .await
    .unwrap();
    act(&db, &ayse, id, DossierAction::Send, None)
        .await
        .unwrap();

    // The tariff is the admins'; an editor reads it but does not write it.
    let edit = FeeScheduleEdit {
        name: "2026 Ücret Tarifesi".into(),
        year: 2026,
        valid_from: "2026-01-01".into(),
        valid_to: None,
        decision: Some("Meclisin 2025/214 sayılı kararı".into()),
        definition: priced_tariff(),
    };
    let refused = fees::create_schedule(&db.app, &zeynep_access, &edit)
        .await
        .unwrap_err();
    assert!(matches!(refused, AppError::Forbidden(_)), "{refused:?}");
    let draft = fees::create_schedule(&db.app, &owner, &edit).await.unwrap();
    // No tariff in force yet: nothing to issue, nothing holds the decision back.
    let none = fees::preview(
        &db.app,
        &zeynep,
        id,
        &FeeAssess {
            inputs: Default::default(),
            due_on: None,
        },
    )
    .await
    .unwrap_err();
    assert!(
        none.to_string()
            .contains("yürürlükte bir ücret tarifesi yok"),
        "{none}"
    );
    let draft_id = Uuid::parse_str(&draft.id).unwrap();
    let active = fees::activate(&db.app, &owner, draft_id).await.unwrap();
    assert_eq!(active.state, kentos_contracts::FeeScheduleState::Active);
    assert_eq!(
        fees::schedules(&db.app, &zeynep_access)
            .await
            .unwrap()
            .len(),
        1
    );

    // The permit waits for its fee: first to be issued, then to be paid (2464 Ek Madde 5).
    let early = act(&db, &ali, id, DossierAction::Approve, None)
        .await
        .unwrap_err();
    assert!(
        early.to_string().contains("tahakkuk ettirilmeli"),
        "{early}"
    );
    // The professional reads fees but does not issue them.
    let theirs = fees::preview(
        &db.app,
        &ayse,
        id,
        &FeeAssess {
            inputs: Default::default(),
            due_on: None,
        },
    )
    .await
    .unwrap_err();
    assert!(matches!(theirs, AppError::Forbidden(_)), "{theirs:?}");
    // An empty preview asks what the kind needs.
    let asked = fees::preview(
        &db.app,
        &zeynep,
        id,
        &FeeAssess {
            inputs: Default::default(),
            due_on: None,
        },
    )
    .await
    .unwrap();
    let keys: Vec<&str> = asked.parameters.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(
        keys,
        ["yapi_turu", "insaat_alani", "bolge", "kamu_istisnasi"]
    );
    assert!(asked.missing.contains_key("insaat_alani") && asked.lines.is_empty());
    let inputs: kentos_contracts::FeeInputs = [
        ("yapi_turu".to_owned(), serde_json::json!("konut")),
        ("insaat_alani".to_owned(), serde_json::json!(152.5)),
        ("bolge".to_owned(), serde_json::json!("konut")),
    ]
    .into_iter()
    .collect();
    let fee = fees::issue(
        &db.app,
        &zeynep,
        id,
        &FeeAssess {
            inputs: inputs.clone(),
            due_on: None,
        },
    )
    .await
    .unwrap();
    // 152,5 m² × 48 TL (151–200 m²) + 152,5 m² × 1,25 TL (konut bölgesi) = 7.320 + 190,63.
    assert_eq!(fee.total, 732_000 + 19_063);
    assert_eq!(fee.lines[0].basis, "152,5 m² × 48 TL (Konut, 151–200 m²)");
    assert_eq!(fee.schedule_name, "2026 Ücret Tarifesi");
    assert!(
        notified(&db, &ayse)
            .await
            .contains(&"dossier.fee_issued".to_owned())
    );
    let seen = fees::dossier_fees(&db.app, &ayse, id).await.unwrap();
    assert_eq!((seen.len(), seen[0].state), (1, FeeAssessmentState::Issued));
    assert!(
        seen[0]
            .payment_note
            .as_deref()
            .is_some_and(|n| n.contains("Vezneye"))
    );
    let unpaid = act(&db, &ali, id, DossierAction::Approve, None)
        .await
        .unwrap_err();
    assert!(unpaid.to_string().contains("ödenmedi"), "{unpaid}");

    let fee_id = Uuid::parse_str(&fee.id).unwrap();
    let paid = fees::paid(
        &db.app,
        &zeynep,
        id,
        fee_id,
        &FeePaid {
            receipt_no: "MKB-2026-118".into(),
            paid_on: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(paid.state, FeeAssessmentState::Paid);
    assert!(
        notified(&db, &ayse)
            .await
            .contains(&"dossier.fee_paid".to_owned())
    );
    let twice = fees::paid(
        &db.app,
        &zeynep,
        id,
        fee_id,
        &FeePaid {
            receipt_no: "X".into(),
            paid_on: None,
        },
    )
    .await
    .unwrap_err();
    assert!(
        twice.to_string().contains("ödenecek durumda değil"),
        "{twice}"
    );
    let approved = act(&db, &ali, id, DossierAction::Approve, None)
        .await
        .unwrap();
    assert_eq!(approved.summary.status, DossierStatus::Approved);
    let texts: Vec<String> = approved.events.iter().map(|e| e.text.clone()).collect();
    assert!(
        texts
            .iter()
            .any(|t| t.contains("harç ve ücret tahakkuk ettirdi: 7.510,63 TL")),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|t| t.contains("makbuz MKB-2026-118")),
        "{texts:?}"
    );

    // Cancelling is a manager's, with a reason; a paid one too.
    let by_editor = fees::cancel(
        &db.app,
        &zeynep,
        id,
        fee_id,
        &FeeCancel {
            reason: "Yanlış alan".into(),
        },
    )
    .await
    .unwrap_err();
    assert!(matches!(by_editor, AppError::Forbidden(_)), "{by_editor:?}");
    let cancelled = fees::cancel(
        &db.app,
        &ali,
        id,
        fee_id,
        &FeeCancel {
            reason: "Alan yanlış girildi".into(),
        },
    )
    .await
    .unwrap();
    assert_eq!(
        (cancelled.state, cancelled.receipt_no),
        (FeeAssessmentState::Cancelled, None)
    );

    // Next year's draft: every amount revalued; the issued assessment keeps its own lines.
    let next = fees::copy_schedule(
        &db.app,
        &owner,
        draft_id,
        &FeeScheduleCopy {
            year: 2027,
            valid_from: "2027-01-01".into(),
            factor: 1.5,
        },
    )
    .await
    .unwrap();
    assert_eq!(next.definition.tables[0].rows[3].rate, 72.0);
    assert_eq!(next.state, kentos_contracts::FeeScheduleState::Draft);
    let frozen = fees::update_schedule(&db.app, &owner, draft_id, &edit)
        .await
        .unwrap_err();
    assert!(frozen.to_string().contains("değişmez"), "{frozen}");
    fees::delete_schedule(&db.app, &owner, Uuid::parse_str(&next.id).unwrap())
        .await
        .unwrap();
    assert_eq!(
        fees::dossier_fees(&db.app, &ayse, id).await.unwrap()[0].lines[0].amount,
        732_000
    );
}

/// What the signing service does with a request: checks the server's envelope, opens it, signs with the (software)
/// card and gives its result.
pub(super) fn signed_on_the_card(
    created: &kentos_contracts::SigningRequestCreated,
    trust: &kentos_contracts::SigningTrust,
) -> kentos_imza_domain::BatchResult {
    use kentos_imza_signature::mock_token::{MOCK_PIN, MockToken};
    use kentos_imza_signature::{Choice, RecordSink, sign_batch};
    let guard = kentos_imza_security::TrustConfig::from_base64(
        &trust.public_key,
        trust.issuer.clone(),
        trust.audience.clone(),
    )
    .unwrap();
    let now = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap();
    let payload = kentos_imza_security::verify(&created.signed_request, &guard, &now).unwrap();
    let mut record = kentos_imza_domain::BatchRecord::new(payload.to_batch().unwrap());
    record.open().unwrap();
    let batch = record.batch.clone();
    let mut ignore = |_: &str, _: &serde_json::Value| {};
    let mut sink = RecordSink {
        record: &mut record,
        on_event: &mut ignore,
    };
    sign_batch(
        &batch,
        &MockToken::new(),
        &Choice {
            slot_id: 1,
            certificate_id: "01".into(),
        },
        MOCK_PIN,
        &mut sink,
    )
    .unwrap();
    record.result()
}

#[tokio::test]
pub(super) async fn a_dossier_s_files_are_signed_on_the_card_and_checked_against_the_server_s_own_record()
 {
    use kentos_application::portal::signing::{self, Signer};
    use kentos_contracts::{SigningClientType, SigningOutcome, SigningRequestCreate};

    let Some(db) = TestDb::create().await else {
        return;
    };
    let store = blobs();
    let root = sistem(&db).await;
    let tenant = municipality(&db, &root, "imzali", "mehmet").await;
    let mehmet = signed_in(&db, "mehmet").await;
    let (zeynep, _) = staff(&db, &mehmet, tenant, "zeynep", TenantRole::Editor).await;
    let (selin, _) = staff(&db, &mehmet, tenant, "selin", TenantRole::Viewer).await;
    let ayse = professional(&db, &root, "ayse", Profession::Architect).await;
    let id = dossiers::create_application(
        &db.app,
        &ayse,
        &ApplicationCreate {
            tenant_id: tenant.to_string(),
            kind: "building_permit".into(),
            title: "412 ada 7 parsel konut yapı ruhsatı".into(),
            description: String::new(),
            site: site(),
            owner_name: None,
            office_id: None,
        },
    )
    .await
    .unwrap();
    let a = add_file(
        &db,
        &store,
        &ayse,
        id,
        ("mimari.pdf", b"%PDF-1.4 mimari proje", "architectural"),
        Purpose::Package,
    )
    .await
    .unwrap();
    let b = add_file(
        &db,
        &store,
        &ayse,
        id,
        ("statik.pdf", b"%PDF-1.4 statik proje", "structural"),
        Purpose::Package,
    )
    .await
    .unwrap();
    act(&db, &ayse, id, DossierAction::Send, None)
        .await
        .unwrap();
    let ask = SigningRequestCreate {
        client_type: SigningClientType::Desktop,
        file_ids: vec![a.id.clone(), b.id.clone()],
    };

    // Without the server's key there is nothing to sign with.
    let off = signing::request(&db.app, &store, None, &ayse, id, &ask)
        .await
        .unwrap_err();
    assert!(off.to_string().contains("yapılandırılmamış"), "{off}");
    let signer = Signer::generated().unwrap();
    let trust = signer.trust();
    // A viewer reads; signing is an editor's.
    let viewer = signing::request(&db.app, &store, Some(&signer), &selin, id, &ask)
        .await
        .unwrap_err();
    assert!(matches!(viewer, AppError::Forbidden(_)), "{viewer:?}");

    let created = signing::request(&db.app, &store, Some(&signer), &ayse, id, &ask)
        .await
        .unwrap();
    assert_eq!(created.files.len(), 2);
    assert_eq!(
        created.files[0].digest,
        kentos_imza_security::digest::compute(
            kentos_imza_domain::DigestAlgorithm::Sha384,
            b"%PDF-1.4 mimari proje"
        ),
        "the digest is of the bytes the server keeps, as the signing service computes it"
    );
    let result = signed_on_the_card(&created, &trust);
    let tx = Uuid::parse_str(&created.transaction_id).unwrap();
    // Only the one who asked delivers.
    let other = signing::deliver(&db.app, &store, &zeynep, tx, &result)
        .await
        .unwrap_err();
    assert!(matches!(other, AppError::NotFound(_)), "{other:?}");
    let verdict = signing::deliver(&db.app, &store, &ayse, tx, &result)
        .await
        .unwrap();
    assert!(verdict.accepted, "{:?}", verdict.reason);
    assert_eq!(
        (verdict.status, verdict.signed, verdict.required),
        (SigningOutcome::Completed, 2, 2)
    );
    assert!(
        verdict
            .signer
            .as_ref()
            .is_some_and(|s| s.fingerprint_sha256.len() == 64)
    );
    // The first verdict stays.
    let again = signing::deliver(&db.app, &store, &ayse, tx, &result)
        .await
        .unwrap_err();
    assert!(again.to_string().contains("ilk teslim geçerli"), "{again}");

    // Both sides read the signatures; the timeline says who signed.
    let seen = signing::signatures(&db.app, &zeynep, id).await.unwrap();
    assert_eq!(seen.len(), 2);
    assert!(seen.iter().all(|s| s.still_matches
        && s.signer_name == "ayse kişi"
        && s.digest_algorithm == "SHA-384"));
    assert_eq!(signing::signatures(&db.app, &ayse, id).await.unwrap(), seen);
    let page = detail::detail(&db.app, &zeynep, id).await.unwrap();
    assert!(
        page.events
            .iter()
            .any(|e| e.action == "signed" && e.text.contains("2 dosyayı e-imzaladı")),
        "{:?}",
        page.events
    );

    // A signature that does not match is refused, and nothing is kept for it.
    let created = signing::request(&db.app, &store, Some(&signer), &zeynep, id, &ask)
        .await
        .unwrap();
    let mut broken = signed_on_the_card(&created, &trust);
    let value = &mut broken.results[0].signature.signature_value;
    let flipped = if value.starts_with('A') { 'B' } else { 'A' };
    value.replace_range(0..1, &flipped.to_string());
    let tx = Uuid::parse_str(&created.transaction_id).unwrap();
    let verdict = signing::deliver(&db.app, &store, &zeynep, tx, &broken)
        .await
        .unwrap();
    assert_eq!(
        (verdict.status, verdict.signed),
        (SigningOutcome::Partially, 1)
    );
    assert!(
        verdict
            .files
            .iter()
            .any(|f| !f.verified && f.error.is_some())
    );
    assert_eq!(
        signing::signatures(&db.app, &ayse, id).await.unwrap().len(),
        3
    );

    // A request given up is not delivered; another dossier's request is not this one's.
    let created = signing::request(&db.app, &store, Some(&signer), &ayse, id, &ask)
        .await
        .unwrap();
    let tx = Uuid::parse_str(&created.transaction_id).unwrap();
    let result = signed_on_the_card(&created, &trust);
    signing::cancel(&db.app, &ayse, tx).await.unwrap();
    let late = signing::deliver(&db.app, &store, &ayse, tx, &result)
        .await
        .unwrap_err();
    assert!(late.to_string().contains("iptal edildi"), "{late}");
    let wrong = signing::deliver(&db.app, &store, &ayse, Uuid::now_v7(), &result)
        .await
        .unwrap_err();
    assert!(wrong.to_string().contains("ait değil"), "{wrong}");
}

#[tokio::test]
pub(super) async fn the_platform_keeps_the_religious_holidays_the_deadlines_count_over() {
    use kentos_application::portal::holidays;
    use kentos_contracts::HolidayCreate;

    let Some(db) = TestDb::create().await else {
        return;
    };
    let root = sistem(&db).await;
    let someone = account(&db, "biri").await;
    // The table comes with 2026's and 2027's bayrams; a year lists them with the law's fixed days.
    let year = holidays::list(&db.app, &someone, 2026).await.unwrap();
    assert!(
        year.iter().any(|h| h.day == "2026-05-27"
            && h.name.starts_with("Kurban")
            && !h.fixed
            && !h.half_day)
    );
    assert!(
        year.iter().any(|h| h.day == "2026-05-26" && h.half_day),
        "the arife is half a day"
    );
    assert!(year.iter().any(|h| h.day == "2026-10-29" && h.fixed));
    // Only the platform's administrators write it; a far year keeps the other tests' deadlines as they are.
    let add = HolidayCreate {
        day: "2031-01-24".into(),
        name: "Ramazan Bayramı 1. gün".into(),
        half_day: false,
    };
    let refused = holidays::add(&db.app, &someone, &add).await.unwrap_err();
    assert!(matches!(refused, AppError::Forbidden(_)), "{refused:?}");
    holidays::add(&db.app, &root, &add).await.unwrap();
    let day = time::Date::from_calendar_date(2031, time::Month::January, 24).unwrap();
    assert_eq!(
        holidays::current().closed(day).as_deref(),
        Some("Ramazan Bayramı 1. gün")
    );
    assert_eq!(
        holidays::current().extended(day).0,
        day + time::Duration::days(3),
        "Friday to Monday"
    );
    let fixed = HolidayCreate {
        day: "2031-10-29".into(),
        name: "Cumhuriyet".into(),
        half_day: false,
    };
    let law = holidays::add(&db.app, &root, &fixed).await.unwrap_err();
    assert!(law.to_string().contains("zaten tatil"), "{law}");
    holidays::remove(&db.app, &root, "2031-01-24")
        .await
        .unwrap();
    assert_eq!(holidays::current().closed(day), None);
    assert!(matches!(
        holidays::remove(&db.app, &root, "2031-01-24")
            .await
            .unwrap_err(),
        AppError::NotFound(_)
    ));
    // The platform's record says who changed the calendar.
    let events = platform::events(&db.app, &root, 20).await.unwrap();
    assert!(
        events.iter().any(|e| e.action == "holiday_set")
            && events.iter().any(|e| e.action == "holiday_removed")
    );
}

#[tokio::test]
pub(super) async fn personal_data_past_its_period_is_archived_or_destroyed_and_each_run_is_recorded()
 {
    use kentos_application::portal::retention;
    use kentos_contracts::RetentionSettings;

    let Some(db) = TestDb::create().await else {
        return;
    };
    let store = blobs();
    let root = sistem(&db).await;
    let tenant = municipality(&db, &root, "saklayan", "mehmet").await;
    let mehmet = signed_in(&db, "mehmet").await;
    let mehmet_in = tenancy::access(&db.app, &mehmet, tenant).await.unwrap();
    let ayse = professional(&db, &root, "ayse", Profession::Architect).await;
    let open = |title: &'static str| ApplicationCreate {
        tenant_id: tenant.to_string(),
        kind: "architectural_project".into(),
        title: title.into(),
        description: String::new(),
        site: site(),
        owner_name: Some("Hasan Er".into()),
        office_id: None,
    };
    // A decided application, a draft left for months with a file, a draft of this week.
    let decided = dossiers::create_application(&db.app, &ayse, &open("Karara bağlanmış başvuru"))
        .await
        .unwrap();
    add_file(
        &db,
        &store,
        &ayse,
        decided,
        ("proje.pdf", b"%PDF-1.4 proje", "architectural"),
        Purpose::Package,
    )
    .await
    .unwrap();
    act(&db, &ayse, decided, DossierAction::Send, None)
        .await
        .unwrap();
    act(&db, &mehmet, decided, DossierAction::Approve, None)
        .await
        .unwrap();
    let left = dossiers::create_application(&db.app, &ayse, &open("Unutulmuş taslak"))
        .await
        .unwrap();
    let file = add_file(
        &db,
        &store,
        &ayse,
        left,
        ("eski.pdf", b"%PDF-1.4 eski", "architectural"),
        Purpose::Package,
    )
    .await
    .unwrap();
    let key: String =
        sqlx::query_scalar("select blob_key from kentos.dossier_file where id = $1::uuid")
            .bind(&file.id)
            .fetch_one(&db.owner)
            .await
            .unwrap();
    let fresh = dossiers::create_application(&db.app, &ayse, &open("Bu haftanın taslağı"))
        .await
        .unwrap();
    let back = |table: &'static str, column: &'static str, days: i32| {
        let owner = db.owner.clone();
        async move {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "update kentos.{table} set {column} = now() - make_interval(days => $1)"
            )))
            .bind(days)
            .execute(&owner)
            .await
            .unwrap();
        }
    };
    back("notification", "at", 200).await;
    for (id, days) in [(decided, 400), (left, 200)] {
        sqlx::query("update kentos.dossier set updated_at = now() - make_interval(days => $2) where id = $1")
            .bind(id)
            .bind(days)
            .execute(&db.owner)
            .await
            .unwrap();
    }

    // Only the platform's administrators run it by hand and set its periods.
    let refused = retention::run_now(&db.app, &store, &ayse)
        .await
        .unwrap_err();
    assert!(matches!(refused, AppError::Forbidden(_)), "{refused:?}");
    let short = RetentionSettings {
        archive_after_days: 365,
        draft_keep_days: 5,
        notification_keep_days: 180,
        technical_keep_days: 90,
    };
    let bad = retention::set(&db.app, &root, &short).await.unwrap_err();
    assert_eq!(bad.path(), Some("draftKeepDays"));
    let run = retention::run_now(&db.app, &store, &root).await.unwrap();
    assert_eq!(
        (
            run.trigger.as_str(),
            run.archived,
            run.drafts_deleted,
            run.files_deleted
        ),
        ("manual", 1, 1, 1)
    );
    assert!(run.notifications_deleted >= 1, "{run:?}");
    assert_eq!(
        run.actor_name.as_deref(),
        Some("sistem"),
        "who ran it by hand"
    );
    assert_eq!(run.settings.draft_keep_days, 180);

    // The draft and its bytes are gone; the decided one is in the archive, out of the working list; this week's stays.
    assert!(matches!(
        detail::detail(&db.app, &ayse, left).await.unwrap_err(),
        AppError::NotFound(_)
    ));
    assert!(store.open(&key).await.is_err(), "the file left the store");
    detail::detail(&db.app, &ayse, fresh).await.unwrap();
    let working = dossiers::list_for_tenant(
        &db.app,
        &mehmet_in,
        &ListFilter {
            limit: 50,
            ..ListFilter::default()
        },
    )
    .await
    .unwrap();
    assert!(working.items.iter().all(|d| d.id != decided.to_string()));
    let archive = dossiers::list_for_tenant(
        &db.app,
        &mehmet_in,
        &ListFilter {
            limit: 50,
            archived: true,
            ..ListFilter::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(archive.items.len(), 1);
    assert!(archive.items[0].archived && archive.items[0].id == decided.to_string());

    // The server's daily run finds nothing more; both runs are on record, newest first.
    assert_eq!(retention::sweep(&db.app, &store).await.unwrap(), 0);
    let page = retention::page(&db.app, &root).await.unwrap();
    assert_eq!(
        page.runs
            .iter()
            .map(|r| r.trigger.as_str())
            .collect::<Vec<_>>(),
        ["schedule", "manual"]
    );
    let longer = RetentionSettings {
        archive_after_days: 730,
        ..page.settings
    };
    assert_eq!(
        retention::set(&db.app, &root, &longer)
            .await
            .unwrap()
            .settings
            .archive_after_days,
        730
    );
}

#[tokio::test]
pub(super) async fn a_municipality_s_figures_for_a_period_and_its_workbook() {
    use kentos_application::portal::statistics;
    use kentos_contracts::WorkbookFormat;

    let Some(db) = TestDb::create().await else {
        return;
    };
    let store = blobs();
    let root = sistem(&db).await;
    let tenant = municipality(&db, &root, "sayan", "mehmet").await;
    let mehmet = signed_in(&db, "mehmet").await;
    let (zeynep, zeynep_in) = staff(&db, &mehmet, tenant, "zeynep", TenantRole::Viewer).await;
    let _ = zeynep;
    let ayse = professional(&db, &root, "ayse", Profession::Architect).await;
    let mut ids = Vec::new();
    for (title, kind) in [
        ("Onaylanacak", "architectural_project"),
        ("Reddedilecek", "architectural_project"),
        ("Bekleyen", "building_permit"),
    ] {
        let id = dossiers::create_application(
            &db.app,
            &ayse,
            &ApplicationCreate {
                tenant_id: tenant.to_string(),
                kind: kind.into(),
                title: title.into(),
                description: String::new(),
                site: site(),
                owner_name: None,
                office_id: None,
            },
        )
        .await
        .unwrap();
        add_file(
            &db,
            &store,
            &ayse,
            id,
            ("p.pdf", b"%PDF-1.4 p", "architectural"),
            Purpose::Package,
        )
        .await
        .unwrap();
        act(&db, &ayse, id, DossierAction::Send, None)
            .await
            .unwrap();
        ids.push(id);
    }
    act(&db, &mehmet, ids[0], DossierAction::Approve, None)
        .await
        .unwrap();
    act(
        &db,
        &mehmet,
        ids[1],
        DossierAction::Reject,
        Some("Plana aykırı."),
    )
    .await
    .unwrap();

    // Any member reads them, a viewer too.
    let (from, to) = statistics::period(None, None).unwrap();
    let s = statistics::statistics(&db.app, &zeynep_in, from, to)
        .await
        .unwrap();
    assert_eq!(
        (s.received, s.decided, s.approved, s.rejected, s.open_now),
        (3, 2, 1, 1, 1)
    );
    assert_eq!(s.overdue_now, 0);
    assert!(
        s.average_decision_days.is_some_and(|d| d < 1.0) && s.average_rounds == Some(1.0),
        "{s:?}"
    );
    let architectural = s
        .by_kind
        .iter()
        .find(|k| k.kind == "architectural_project")
        .unwrap();
    assert_eq!(
        (
            architectural.received,
            architectural.approved,
            architectural.rejected
        ),
        (2, 1, 1)
    );
    let this_month = s.by_month.last().unwrap();
    assert_eq!((this_month.received, this_month.decided), (3, 2));
    assert_eq!(
        s.by_month.first().unwrap().month,
        format!("{}-01", from.year())
    );
    assert!(
        s.by_assignee
            .iter()
            .any(|p| p.name == "Atanmamış" && p.open == 1)
    );

    // The workbook: five sheets in an XLSX; the period's dossiers alone in the CSV.
    let (xlsx, name, media) =
        statistics::export(&db.app, &zeynep_in, from, to, WorkbookFormat::Xlsx)
            .await
            .unwrap();
    assert!(xlsx.starts_with(b"PK") && name.ends_with(".xlsx") && media.contains("spreadsheetml"));
    let (csv, _, _) = statistics::export(&db.app, &zeynep_in, from, to, WorkbookFormat::Csv)
        .await
        .unwrap();
    let csv = String::from_utf8(csv).unwrap();
    assert!(
        csv.trim_start_matches('\u{feff}')
            .starts_with("Dosya no;Yön;Tür;Başlık"),
        "{csv}"
    );
    assert_eq!(csv.lines().count(), 4, "a header and three dossiers: {csv}");
    assert!(
        csv.contains("Reddedildi") && csv.contains("ayse kişi"),
        "{csv}"
    );
}

/// The professional's role on a project of the municipality, as the project's rules count it.
pub(super) async fn role_on(
    db: &TestDb,
    who: &Actor,
    tenant: Uuid,
    project: Uuid,
) -> Option<String> {
    let owner: Option<Uuid> = sqlx::query_scalar(
        "select owner_user_id from kentos.project where tenant_id = $1 and id = $2",
    )
    .bind(tenant)
    .bind(project)
    .fetch_one(&db.owner)
    .await
    .unwrap();
    let mut tx = db
        .app
        .scoped(kentos_postgres::Scope {
            tenant: None,
            user: Some(who.user_id),
            project: None,
        })
        .await
        .unwrap();
    let role: Option<String> = sqlx::query_scalar("select kentos.project_role($1, $2, $3)")
        .bind(tenant)
        .bind(project)
        .bind(owner)
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    role
}

#[tokio::test]
pub(super) async fn a_transfer_in_the_live_project_makes_its_professional_a_guest_editor_until_it_closes()
 {
    use kentos_contracts::DossierLiveProjectSet;

    let Some(db) = TestDb::create().await else {
        return;
    };
    let root = sistem(&db).await;
    let tenant = municipality(&db, &root, "canli", "mehmet").await;
    let mehmet = signed_in(&db, "mehmet").await;
    let mehmet_in = tenancy::access(&db.app, &mehmet, tenant).await.unwrap();
    let (zeynep, _) = staff(&db, &mehmet, tenant, "zeynep", TenantRole::Editor).await;
    let can = professional(&db, &root, "can", Profession::Surveyor).await;
    let project = new_project(&db, &mehmet_in, "İmar uygulaması").await;
    let ask = TransferCreate {
        professional_id: can.user_id.to_string(),
        kind: "survey".into(),
        title: "501 ada aplikasyonu".into(),
        description: String::new(),
        site: site(),
        due_on: None,
    };
    let id = dossiers::create_transfer(&db.app, &mehmet_in, &ask)
        .await
        .unwrap();
    let link = |p: Option<Uuid>| DossierLiveProjectSet {
        project_id: p.map(|p| p.to_string()),
    };
    // Linking is a project manager's; a project of another organisation is not found.
    let refused = dossiers::set_live_project(&db.app, &zeynep, id, &link(Some(project)))
        .await
        .unwrap_err();
    assert!(matches!(refused, AppError::Forbidden(_)), "{refused:?}");
    let missing = dossiers::set_live_project(&db.app, &mehmet, id, &link(Some(Uuid::now_v7())))
        .await
        .unwrap_err();
    assert!(matches!(missing, AppError::NotFound(_)), "{missing:?}");
    dossiers::set_live_project(&db.app, &mehmet, id, &link(Some(project)))
        .await
        .unwrap();
    let page = detail::detail(&db.app, &mehmet, id).await.unwrap();
    let live = page.live_project.clone().unwrap();
    assert!(page.can_link_live_project && live.name == "İmar uygulaması" && !live.granted);

    // Sent with no copy: nothing on the project yet; taken on: a guest editor (not a member of the municipality).
    act(&db, &mehmet, id, DossierAction::Send, None)
        .await
        .unwrap();
    assert_eq!(role_on(&db, &can, tenant, project).await, None);
    let theirs = detail::detail(&db.app, &can, id).await.unwrap();
    assert_eq!(
        theirs.live_project.as_ref().map(|l| l.name.as_str()),
        Some("İmar uygulaması"),
        "the professional reads its name"
    );
    assert!(!theirs.can_link_live_project);
    act(&db, &can, id, DossierAction::Accept, None)
        .await
        .unwrap();
    assert_eq!(
        role_on(&db, &can, tenant, project).await.as_deref(),
        Some("editor")
    );
    let (guest, audits): (bool, i64) = sqlx::query_as(
        "select g.guest, (select count(*) from kentos.audit_event a where a.project_id = g.project_id
                            and a.action = 'dossier.live_project.grant')
           from kentos.project_grant g where g.project_id = $1 and g.user_id = $2",
    )
    .bind(project)
    .bind(can.user_id)
    .fetch_one(&db.owner)
    .await
    .unwrap();
    assert!(
        guest && audits == 1,
        "a guest's grant, in the project's record"
    );
    assert!(
        detail::detail(&db.app, &can, id)
            .await
            .unwrap()
            .live_project
            .unwrap()
            .granted
    );

    // Delivered and completed: the dossier's grant goes back.
    act(&db, &can, id, DossierAction::Deliver, None)
        .await
        .unwrap();
    act(&db, &mehmet, id, DossierAction::Complete, None)
        .await
        .unwrap();
    assert_eq!(role_on(&db, &can, tenant, project).await, None);
    let closed = dossiers::set_live_project(&db.app, &mehmet, id, &link(None))
        .await
        .unwrap_err();
    assert!(closed.to_string().contains("Kapanmış"), "{closed}");
}
