//! Cloud tests: a database project's photos kept by the cloud (docs/adr/0883). The photos chosen for an object go to
//! the server, the documents are linked as before; the photos the cloud kept are added to the object as `cloud:<id>`
//! in one step; a cloud photo is read back from the server.

use super::*;

#[test]
fn a_database_project_s_photos_go_to_the_cloud_and_the_object_names_them() {
    let mut app = signed_in();
    database(&mut app);
    let slot = {
        let doc = app.document.as_ref().expect("open");
        Slot(doc.model.entities().next().expect("an object").base().id)
    };
    let uid = app
        .document
        .as_ref()
        .unwrap()
        .model
        .uid(slot)
        .expect("an id");
    // The photo goes to the cloud; the document is given back to be linked.
    let (rest, _sent) = app.send_photos_to_cloud(
        slot,
        vec![
            PathBuf::from("/saha/cephe.JPG"),
            PathBuf::from("/saha/tutanak.pdf"),
        ],
    );
    assert_eq!(rest, vec![PathBuf::from("/saha/tutanak.pdf")]);
    assert!(
        last_said(&app).contains("buluta gönderiliyor"),
        "{}",
        last_said(&app)
    );
    // The cloud kept it: the object names it, one step.
    let id = "0199bbbb-0000-7000-8000-000000000001";
    let _ = app.update(crate::attachments::msg(
        crate::attachments::Event::CloudAttached((
            uid,
            vec![
                ("cephe.JPG".to_owned(), Ok(id.to_owned())),
                ("arka.jpg".to_owned(), Err("bağlantı koptu".to_owned())),
            ],
        )),
    ));
    let views = app.attachment_views(slot);
    let cloud = views.last().expect("the photo");
    assert_eq!(
        cloud.attachment.asset.as_deref(),
        Some(format!("cloud:{id}").as_str())
    );
    assert_eq!(cloud.kind, kentos_commands::AttachmentKind::Photo);
    assert_eq!(cloud.source, "Bulutta saklanan fotoğraf");
    assert!(
        said(&app)
            .iter()
            .any(|t| t.contains("“arka.jpg” buluta gönderilemedi"))
    );
    // Shown, it is read from the server.
    assert!(app.cloud_photo_fetch(format!("asset:cloud:{id}")).is_some());
    assert!(
        app.cloud_photo_fetch("asset:kitaplik-1".to_owned())
            .is_none()
    );
}

#[test]
fn a_file_project_links_its_photos_as_before() {
    let mut app = signed_in();
    open(
        &mut app,
        info(ProjectStorage::File, true, ProjectState::Active),
    );
    let slot = {
        let doc = app.document.as_ref().expect("open");
        Slot(doc.model.entities().next().expect("an object").base().id)
    };
    let (rest, _) = app.send_photos_to_cloud(slot, vec![PathBuf::from("/saha/cephe.jpg")]);
    assert_eq!(rest, vec![PathBuf::from("/saha/cephe.jpg")]);
}
