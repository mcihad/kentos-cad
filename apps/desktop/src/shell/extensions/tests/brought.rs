//! What KentOS brings (docs/adr/8057 §129): there at the first start, said in the message log, put back from the manager
//! once removed, without a catalog.

use super::*;

/// An installation's folder with the golden fixture as its one extension.
fn installation(root: &Path) -> PathBuf {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/extensions/v1/ornek-kent");
    let folder = root.join("eklentiler");
    for (path, bytes) in kentos_extension_host::store::read_files(&fixture).unwrap() {
        let file = folder.join("kent-rehberi").join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }
    folder
}

fn start(root: &Path, brings: &Path) -> (App, Vec<String>) {
    let (mut app, _) = App::boot(None);
    let (extensions, notes) =
        Extensions::open_with(&root.join("kayit"), false, Some(brings.to_path_buf()));
    app.extensions = extensions;
    app.extensions_changed();
    (app, notes.into_iter().map(|(_, words)| words).collect())
}

#[test]
fn what_kentos_brings_is_there_at_the_first_start_and_put_back_from_the_manager() {
    let root = temp("gelen");
    let brings = installation(&root);
    let (app, notes) = start(&root, &brings);
    assert_eq!(
        app.extension_tabs().count(),
        1,
        "its tab, without an install"
    );
    assert!(
        notes
            .iter()
            .any(|n| n.contains("KentOS ile geldi") && n.contains("“Kent Rehberi”")),
        "{notes:?}"
    );
    drop(app);
    // A later start says nothing of it.
    let (mut app, notes) = start(&root, &brings);
    assert!(!notes.iter().any(|n| n.contains("KentOS ile")), "{notes:?}");
    app.open_extensions();
    assert_eq!(app.extensions.count(Part::Available), 0);
    let _ = app.extensions_view();

    // Removed, it is listed as one that can be installed, with no catalog opened.
    let _ = app.extensions_event(Event::Remove(KENT.into()));
    assert_eq!(app.extension_tabs().count(), 0);
    assert!(app.extensions.catalog.is_none());
    let _ = app.extensions_event(Event::Part(Part::Available));
    let listed: Vec<String> = app
        .extensions
        .entries_of(Part::Available)
        .iter()
        .map(|e| e.file.clone())
        .collect();
    assert_eq!(listed, ["kent-rehberi"]);
    let _ = app.extensions_view();
    drop(app);
    // The next start does not bring it back by itself.
    let (mut app, _) = start(&root, &brings);
    assert_eq!(app.extension_tabs().count(), 0);

    // Chosen there, it is reviewed as any package and installed.
    app.open_extensions();
    let _ = app.extensions_event(Event::Get("kent-rehberi".into()));
    let pending = app.extensions.review.as_ref().expect("reviewed");
    assert_eq!(pending.source.kind, SourceKind::Bundled);
    let _ = app.extension_review_window();
    let _ = app.extensions_event(Event::Install);
    assert_eq!(app.extension_tabs().count(), 1, "{:?}", app.extensions.note);
    assert_eq!(app.extensions.count(Part::Available), 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_installation_without_extensions_leaves_the_manager_as_it_was() {
    let root = temp("gelensiz");
    let (mut app, notes) = start(&root, &root.join("yok"));
    assert!(notes.is_empty(), "{notes:?}");
    app.open_extensions();
    let _ = app.extensions_event(Event::Part(Part::Available));
    assert_eq!(app.extensions.count(Part::Available), 0);
    let _ = app.extensions_view();
    let _ = std::fs::remove_dir_all(&root);
}
