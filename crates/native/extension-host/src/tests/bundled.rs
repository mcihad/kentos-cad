//! The extensions the program brings (docs/adr/8057 §129): given at the first start, following the program's folder,
//! never over what the user decided.

use super::*;
use crate::bundled;

/// Writes a package's files as a folder of the installation's `eklentiler`.
fn folder(dir: &Path, name: &str, files: &BTreeMap<String, Vec<u8>>) {
    let at = dir.join(name);
    let _ = store::remove_tree(&at);
    fs::create_dir_all(&at).unwrap();
    for (path, data) in files {
        fs::write(at.join(path), data).unwrap();
    }
}

/// The registry's root and the installation's folder, apart.
fn places(temp: &Temp) -> (PathBuf, PathBuf) {
    (temp.0.join("kullanici"), temp.0.join("kurulum"))
}

/// A start: opened again, what the program brings put in, the extensions run.
fn start(root: &Path, brought: &Path) -> (Registry, Vec<bundled::Taken>) {
    let mut r = open(root);
    let taken = r.take_bundled(brought);
    r.startup();
    (r, taken)
}

fn plain(version: &str) -> BTreeMap<String, Vec<u8>> {
    files(ID, version, &[], |_| {})
}

#[test]
fn the_first_start_gives_it_and_a_later_one_changes_nothing() {
    let temp = Temp::new("gelen-ilk");
    let (root, brought) = places(&temp);
    folder(&brought, "altlik", &plain("1.0.0"));
    // What is not an extension's folder is passed over.
    fs::write(brought.join("README.md"), "eklentiler").unwrap();
    fs::create_dir_all(brought.join("bos")).unwrap();

    let (r, taken) = start(&root, &brought);
    assert_eq!(taken.len(), 1);
    assert_eq!(
        (taken[0].id.as_str(), taken[0].version.as_str()),
        (ID, "1.0.0")
    );
    assert_eq!((&taken[0].previous, &taken[0].problem), (&None, &None));
    let view = &r.extensions()[0];
    assert_eq!(
        (view.state.clone(), view.trust),
        (State::Active, Trust::Bundled)
    );
    assert_eq!(
        view.source.location, "altlik",
        "the folder's name, not its path"
    );
    // Everything it asks for: it came with the program.
    let grant = r.grant(ID).unwrap();
    assert_eq!(grant.capabilities, all_granted().grant.capabilities);
    assert!(grant.python);
    drop(r);

    let (r, taken) = start(&root, &brought);
    assert!(taken.is_empty(), "{taken:?}");
    assert_eq!(r.state(ID), Some(State::Active));
    let put_in: Vec<&str> = r
        .log_of(ID)
        .iter()
        .map(|l| l.code.as_str())
        .filter(|code| *code != "activated")
        .collect();
    assert_eq!(put_in, ["installed"]);
}

#[test]
fn it_follows_the_programs_folder_and_keeps_what_the_user_chose() {
    let temp = Temp::new("gelen-guncel");
    let (root, brought) = places(&temp);
    folder(&brought, "altlik", &plain("1.0.0"));
    drop(start(&root, &brought));

    // The same version with other content: a checkout's folder, or a program that forgot to count up.
    let mut changed = plain("1.0.0");
    changed.insert("CHANGELOG.md".to_owned(), b"# 1.0.0\n\nMended.\n".to_vec());
    folder(&brought, "altlik", &changed);
    let (r, taken) = start(&root, &brought);
    assert_eq!(taken.len(), 1);
    assert_eq!(taken[0].previous.as_deref(), Some("1.0.0"));
    assert_eq!(taken[0].problem, None);
    assert_eq!(
        r.package_file(ID, "CHANGELOG.md").as_deref(),
        Some(&b"# 1.0.0\n\nMended.\n"[..])
    );
    drop(r);

    // The user leaves the network out and turns it off; the next version asks for one thing more.
    let mut r = open(&root);
    let source = r.extensions()[0].source.clone();
    let bytes = kentos_extensions::pack(&changed, &Limits::default())
        .unwrap()
        .bytes;
    let mut choice = all_granted();
    choice.grant.capabilities = vec![Capability::UiContextMenu];
    r.install(&bytes, &source, &choice).unwrap();
    r.disable(ID).unwrap();
    drop(r);
    let more = files(ID, "1.1.0", &[], |m| {
        m["requestedCapabilities"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "id": "document.read", "scope": "current-project", "reason": "Çizimi okur."
            }));
    });
    folder(&brought, "altlik", &more);
    let (r, taken) = start(&root, &brought);
    assert_eq!(taken[0].previous.as_deref(), Some("1.0.0"));
    assert_eq!(r.state(ID), Some(State::Disabled), "off stays off");
    assert_eq!(
        r.grant(ID).unwrap().capabilities,
        vec![Capability::DocumentRead, Capability::UiContextMenu],
        "what is new comes, what was left out stays out"
    );
    drop(r);

    // Pinned, it stays; a program older than what is installed does not take it back.
    let mut r = open(&root);
    r.pin(ID, Some("1.1.0".to_owned())).unwrap();
    drop(r);
    folder(&brought, "altlik", &plain("1.2.0"));
    assert!(start(&root, &brought).1.is_empty());
    let mut r = open(&root);
    r.pin(ID, None).unwrap();
    drop(r);
    folder(&brought, "altlik", &plain("1.0.5"));
    let (r, taken) = start(&root, &brought);
    assert!(taken.is_empty(), "{taken:?}");
    assert_eq!(r.extensions()[0].version, "1.1.0");
}

#[test]
fn what_the_user_removed_or_took_from_elsewhere_is_theirs() {
    let temp = Temp::new("gelen-kullanici");
    let (root, brought) = places(&temp);
    folder(&brought, "altlik", &plain("1.0.0"));
    let (mut r, _) = start(&root, &brought);
    r.remove(ID, true).unwrap();
    drop(r);
    // Removed: not given again, not even when the program brings a newer one; the manager still lists it.
    folder(&brought, "altlik", &plain("1.1.0"));
    let (mut r, taken) = start(&root, &brought);
    assert!(taken.is_empty() && r.extensions().is_empty());
    let listed = bundled::entries(&brought, |id| r.state(id).is_some());
    assert_eq!(listed.len(), 1);
    assert_eq!(
        (listed[0].file.as_str(), listed[0].version.as_str()),
        ("altlik", "1.1.0")
    );
    // Put back by hand, from a file: the program leaves it alone.
    install(&mut r, &package(ID, "0.9.0", &[]));
    assert!(bundled::entries(&brought, |id| r.state(id).is_some()).is_empty());
    drop(r);
    let (r, taken) = start(&root, &brought);
    assert!(taken.is_empty(), "{taken:?}");
    assert_eq!(r.extensions()[0].source.kind, SourceKind::File);
    assert_eq!(r.extensions()[0].version, "0.9.0");
}

#[test]
fn nothing_is_put_in_without_extensions_or_against_the_policy() {
    let temp = Temp::new("gelen-ilke");
    let (root, brought) = places(&temp);
    folder(&brought, "altlik", &plain("1.0.0"));
    let safe = Options {
        safe_mode: true,
        ..Options::default()
    };
    assert!(open_with(&root, safe).take_bundled(&brought).is_empty());
    let refusing = Options {
        policy: Some(Policy {
            blocked_extensions: vec![ID.to_owned()],
            ..Policy::default()
        }),
        ..Options::default()
    };
    assert!(open_with(&root, refusing).take_bundled(&brought).is_empty());
    // Only the organisation's own sources.
    let own = Options {
        policy: Some(Policy {
            allowed_sources: Some(vec![SourceKind::Organization]),
            ..Policy::default()
        }),
        ..Options::default()
    };
    assert!(open_with(&root, own).take_bundled(&brought).is_empty());
    // Allowed later, it comes: a refusal was not a gift.
    assert_eq!(start(&root, &brought).1.len(), 1);
}

#[test]
fn a_folder_that_cannot_be_put_in_says_why_and_is_tried_again() {
    let temp = Temp::new("gelen-bozuk");
    let (root, brought) = places(&temp);
    let mut broken = plain("1.0.0");
    broken.remove("LICENSE");
    folder(&brought, "altlik", &broken);
    let (r, taken) = start(&root, &brought);
    assert!(r.extensions().is_empty());
    let problem = taken[0].problem.as_ref().expect("why");
    assert!(problem.message.contains("LICENSE"), "{problem}");
    folder(&brought, "altlik", &plain("1.0.0"));
    let (r, taken) = start(&root, &brought);
    assert_eq!(taken[0].problem, None);
    assert_eq!(r.state(ID), Some(State::Active));
}

/// What KentOS brings today: each folder of `paket/eklentiler` installs and runs as a first start would have it.
#[test]
fn what_the_checkout_brings_installs() {
    let temp = Temp::new("gelen-depo");
    let brought = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../paket/eklentiler");
    let (r, taken) = start(&temp.0, &brought);
    assert!(!taken.is_empty());
    for t in &taken {
        assert_eq!(t.problem, None, "{}", t.id);
        assert_eq!(r.state(&t.id), Some(State::Active), "{}", t.id);
    }
    assert!(start(&temp.0, &brought).1.is_empty());
}

/// What a start pays for it: the first, which reads, checks and installs the packages, and a later one, which looks at
/// the folders (docs/adr/8057 §129).
#[test]
#[ignore = "a timing, run on purpose"]
fn what_a_start_pays() {
    let temp = Temp::new("gelen-sure");
    let brought = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../paket/eklentiler");
    let mut r = open(&temp.0);
    let first = std::time::Instant::now();
    assert!(!r.take_bundled(&brought).is_empty());
    let first = first.elapsed();
    let mut later: Vec<_> = (0..9)
        .map(|_| {
            let mut r = open(&temp.0);
            let began = std::time::Instant::now();
            assert!(r.take_bundled(&brought).is_empty());
            began.elapsed()
        })
        .collect();
    later.sort();
    println!("first {first:?}, later {:?} (median of 9)", later[4]);
}
