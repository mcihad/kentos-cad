//! The object store with its kept objects in an S3-compatible bucket (docs/adr/0885): every call the server makes of
//! the store, on a real bucket. `KENTOS_TEST_S3_BUCKET` names it (with `KENTOS_TEST_S3_ENDPOINT` and the key pair);
//! without it the tests say so and stop, `KENTOS_TEST_S3=required` makes that a failure. Each test has its own part
//! of the bucket.

use std::io::ErrorKind;
use std::time::Duration;

use kentos_application::blobs::{Blobs, S3Config};
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use uuid::Uuid;

use crate::common::{stored, test_bucket};

fn store() -> Option<(Blobs, S3Config)> {
    let Some(s3) = test_bucket() else {
        assert!(
            std::env::var("KENTOS_TEST_S3").as_deref() != Ok("required"),
            "KENTOS_TEST_S3=required ama KENTOS_TEST_S3_BUCKET yok"
        );
        eprintln!("kova yok (KENTOS_TEST_S3_BUCKET): kova sınaması atlandı");
        return None;
    };
    let root = std::env::temp_dir().join(format!("kentos-kova-{}", Uuid::now_v7()));
    Some((Blobs::with_s3(root, &s3).unwrap(), s3))
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

async fn put(store: &Blobs, key: &str, bytes: &[u8]) {
    let mut w = store.create(key, bytes.len() as u64).await.unwrap();
    w.write(bytes).await.unwrap();
    let (n, hex) = w.finish().await.unwrap();
    assert_eq!((n, hex), (bytes.len() as u64, sha(bytes)));
}

/// A kept object goes to the bucket when written and nothing of it stays in the folder; it is read whole, in a
/// stream, opened as a file and brought down for a process; a missing one is `NotFound` as a missing file is.
#[tokio::test]
async fn a_kept_object_lives_in_the_bucket() {
    let Some((store, _)) = store() else { return };
    let (t, p) = (Uuid::now_v7(), Uuid::now_v7());
    // Bigger than a part (8 MiB): it goes up in parts.
    let bytes: Vec<u8> = (0..9u32 << 20).map(|i| (i % 251) as u8).collect();
    let key = Blobs::job_input_key(t, p, Uuid::now_v7(), &sha(&bytes));
    put(&store, &key, &bytes).await;
    assert_eq!(stored(&store).await, vec![key.clone()]);
    assert!(!store.root().join(&key).exists());
    assert_eq!(store.len(&key).await.unwrap(), bytes.len() as u64);
    assert_eq!(
        store.measure(&key).await.unwrap(),
        (bytes.len() as u64, sha(&bytes))
    );
    assert_eq!(store.read(&key).await.unwrap(), bytes);
    let mut opened = Vec::new();
    store
        .open(&key)
        .await
        .unwrap()
        .read_to_end(&mut opened)
        .await
        .unwrap();
    assert_eq!(opened, bytes);
    // The opened copy went at once; a brought-down one stays for the next process.
    let local = store.fetch_local(&key).await.unwrap();
    assert_eq!(std::fs::read(&local).unwrap(), bytes);
    // A backup's copy, outside the store's folder.
    let copy = std::env::temp_dir().join(format!("kentos-kova-kopya-{}", Uuid::now_v7()));
    store.fetch_to(&key, &copy).await.unwrap();
    assert_eq!(std::fs::read(&copy).unwrap(), bytes);
    let _ = std::fs::remove_file(&copy);
    // Removed: from the bucket and from what was brought down.
    store.remove(&key).await.unwrap();
    store.remove(&key).await.unwrap();
    assert!(!local.exists());
    assert_eq!(store.len(&key).await.unwrap(), 0);
    for e in [
        store.read(&key).await.unwrap_err(),
        store.open(&key).await.unwrap_err(),
        store.measure(&key).await.unwrap_err(),
    ] {
        assert_eq!(e.kind(), ErrorKind::NotFound, "{e}");
    }
    assert!(stored(&store).await.is_empty());
    let _ = std::fs::remove_dir_all(store.root());
}

/// An upload arrives in the folder and goes to the bucket when it is committed; a commit that does not finish takes
/// it back; one promoted already is promoted; one at neither key is `NotFound`. A second key is a copy in the bucket.
#[tokio::test]
async fn an_upload_is_promoted_into_the_bucket_and_back() {
    let Some((store, _)) = store() else { return };
    let (t, p) = (Uuid::now_v7(), Uuid::now_v7());
    let upload = Blobs::upload_key(t, p, Uuid::now_v7());
    assert_eq!(store.append(&upload, b"KCAD").await.unwrap(), 4);
    assert_eq!(store.append(&upload, b" v2").await.unwrap(), 7);
    assert_eq!(store.len(&upload).await.unwrap(), 7);
    assert!(store.root().join(&upload).exists());
    let revision = Blobs::revision_key(t, p, 1, &sha(b"KCAD v2"));
    store.promote(&upload, &revision).await.unwrap();
    assert_eq!(stored(&store).await, vec![revision.clone()]);
    // Promoted already: the same call again is done.
    store.promote(&upload, &revision).await.unwrap();
    // Taken back (the commit failed after the move).
    store.promote(&revision, &upload).await.unwrap();
    assert_eq!(stored(&store).await, vec![upload.clone()]);
    store.promote(&upload, &revision).await.unwrap();
    let nowhere = Blobs::upload_key(t, p, Uuid::now_v7());
    let other = Blobs::revision_key(t, p, 2, &"0".repeat(64));
    assert_eq!(
        store.promote(&nowhere, &other).await.unwrap_err().kind(),
        ErrorKind::NotFound
    );
    // A copied project's revision: the same bytes under a second key, an existing one kept.
    let (t2, p2) = (Uuid::now_v7(), Uuid::now_v7());
    let copied = Blobs::revision_key(t2, p2, 1, &sha(b"KCAD v2"));
    store.share(&revision, &copied).await.unwrap();
    store.share(&revision, &copied).await.unwrap();
    assert_eq!(store.read(&copied).await.unwrap(), b"KCAD v2");
    // A package written in its staging place (the folder) shared to its key (the bucket).
    let staging = Blobs::extension_package_staging_key(Uuid::now_v7());
    store.append(&staging, b"paket").await.unwrap();
    let package = Blobs::extension_package_key(&sha(b"paket"));
    store.share(&staging, &package).await.unwrap();
    assert_eq!(store.read(&package).await.unwrap(), b"paket");
    let _ = std::fs::remove_dir_all(store.root());
    for k in [revision, copied, package] {
        store.remove(&k).await.unwrap();
    }
}

/// An object bigger than one copy request copies (5 GB) takes its second key by being brought down and sent up again.
#[tokio::test]
async fn an_object_past_one_copy_is_copied_through_the_folder() {
    let Some((store, _)) = store() else { return };
    let store = store.copying_at_most(16);
    let (t, p) = (Uuid::now_v7(), Uuid::now_v7());
    let bytes = b"otuz iki baytlik bir is ciktisi.";
    let first = Blobs::job_key(t, p, Uuid::now_v7(), &sha(bytes));
    put(&store, &first, bytes).await;
    let second = Blobs::job_key(t, p, Uuid::now_v7(), &sha(bytes));
    store.share(&first, &second).await.unwrap();
    assert_eq!(store.read(&second).await.unwrap(), bytes);
    // Nothing of it stays in the folder.
    assert_eq!(stored(&store).await.len(), 2);
    assert!(
        std::fs::read_dir(store.root().join(".cache/open"))
            .map(|d| d.count())
            .unwrap_or(0)
            == 0
    );
    store.remove_project(t, p).await.unwrap();
    let _ = std::fs::remove_dir_all(store.root());
}

/// The cleanup's listings and removals read the bucket: revisions a commit did not finish, a purged project's objects,
/// the projects and checkpoints there, each by its age.
#[tokio::test]
async fn the_cleanup_lists_and_removes_in_the_bucket() {
    let Some((store, _)) = store() else { return };
    let (t, p) = (Uuid::now_v7(), Uuid::now_v7());
    let revision = |n: i64| Blobs::revision_key(t, p, n, &sha(&n.to_be_bytes()));
    for n in 1..=3 {
        put(&store, &revision(n), &n.to_be_bytes()).await;
    }
    // Newest committed 1; 3 is the commit under way: 2 alone goes.
    assert_eq!(
        store
            .remove_revisions_after(t, p, 1, &revision(3))
            .await
            .unwrap(),
        1
    );
    assert_eq!(stored(&store).await, vec![revision(1), revision(3)]);
    let checkpoint = Uuid::now_v7();
    let snapshot = Blobs::checkpoint_key(t, p, checkpoint, &sha(b"anlik"));
    put(&store, &snapshot, b"anlik").await;
    // Fresh objects are not settled yet; with no wait they are.
    assert!(
        store
            .projects(Duration::from_secs(3600))
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(store.projects(Duration::ZERO).await.unwrap(), vec![(t, p)]);
    assert_eq!(
        store.checkpoint_objects(Duration::ZERO).await.unwrap(),
        vec![(checkpoint, snapshot.clone())]
    );
    assert!(store.job_objects(Duration::ZERO).await.unwrap().is_empty());
    // An upload under way and every kept object go with the project.
    store
        .append(&Blobs::upload_key(t, p, Uuid::now_v7()), b"yarim")
        .await
        .unwrap();
    store.fetch_local(&snapshot).await.unwrap();
    store.remove_project(t, p).await.unwrap();
    assert!(
        stored(&store).await.is_empty(),
        "{:?}",
        stored(&store).await
    );
    assert!(
        !store
            .root()
            .join(".cache/checkpoints")
            .join(t.to_string())
            .join(p.to_string())
            .exists()
    );
    let _ = std::fs::remove_dir_all(store.root());
}

/// The server asks the bucket when it starts: a service that does not answer, a bucket that is not there and a wrong
/// key are said then.
#[tokio::test]
async fn a_bucket_that_does_not_answer_is_said_at_the_start() {
    let Some((store, s3)) = store() else { return };
    store.reachable().await.unwrap();
    let root = std::env::temp_dir().join(format!("kentos-kova-{}", Uuid::now_v7()));
    let wrong = [
        S3Config {
            endpoint: Some("http://127.0.0.1:9".into()),
            ..s3.clone()
        },
        S3Config {
            bucket: format!("olmayan-{}", Uuid::now_v7()),
            ..s3.clone()
        },
        S3Config {
            secret_access_key: Some("yanlis".into()),
            ..s3.clone()
        },
    ];
    for config in wrong {
        let store = Blobs::with_s3(&root, &config).unwrap();
        assert!(store.reachable().await.is_err(), "{config:?}");
    }
    // A prefix that is not parts of letters, digits and `-` is refused.
    let bad = S3Config {
        prefix: Some("../disari".into()),
        ..s3
    };
    assert!(Blobs::with_s3(&root, &bad).is_err());
}
