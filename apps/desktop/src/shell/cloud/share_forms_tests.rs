//! Paylaş › Formlar (docs/adr/0771): the tab is there on the open project for whoever publishes forms and has
//! published forms; its deployment is read when it opens, dört göz and a form's people are ticked, Kaydet sends
//! `project.forms.deploy` and the server's answer is shown. Pictures by hand:
//! `cargo test -p kentos-desktop --lib share_forms_tests::screens -- --ignored --nocapture`.

use kentos_commands::{FormAudience, FormDeployment, ProjectPermission};

use crate::app::{App, Message};
use crate::cloud::share::{Event, Listed, Tab};
use crate::cloud::share_forms::FormsEvent;
use crate::cloud::share_tests::people_of;
use crate::cloud::tests::{database, signed_in};

const SELIN: &str = "0199aaaa-0000-7000-8000-0000000000c1";

fn share(app: &mut App, e: Event) {
    let _ = app.update(crate::cloud::share::msg(e));
}

/// The open database project with a published form “Hasar formu” and the rights to share and publish; its
/// window open on its people.
fn opened() -> App {
    let mut app = signed_in();
    database(&mut app);
    let doc = app.document.as_mut().expect("open");
    let mut settings = doc.model.settings().clone();
    let layer = doc.model.layers().active().to_owned();
    let body = serde_json::json!({ "revision": 1, "items": [] });
    let typed: kentos_commands::FormBody = serde_json::from_value(body.clone()).unwrap();
    settings.forms = serde_json::from_value(serde_json::json!([{
        "id": "hasar", "name": "Hasar formu", "layer": layer, "draft": body,
        "releases": [{ "version": 1, "digest": kentos_commands::body_digest(&typed), "body": body }]
    }]))
    .unwrap();
    doc.model.set_settings(settings);
    let source = doc.cloud_source_mut().expect("a cloud project");
    source
        .info
        .access
        .permissions
        .extend([ProjectPermission::Share, ProjectPermission::FormsPublish]);
    let _ = app.update(Message::Run("cloud.share"));
    let s = app.cloud.share.as_ref().expect("the window");
    let (id, list) = (s.id, people_of(&app));
    share(
        &mut app,
        Event::Access {
            id,
            result: Ok(list),
        },
    );
    app
}

#[test]
fn the_formlar_tab_reads_ticks_and_sends_the_deployment() {
    let mut app = opened();
    assert!(
        app.cloud.share.as_ref().unwrap().deploying.is_some(),
        "the tab is there"
    );
    share(&mut app, Event::Tab(Tab::Forms));
    let id = app.cloud.share.as_ref().unwrap().id;
    share(
        &mut app,
        Event::Forms(FormsEvent::Loaded {
            id,
            result: Ok(FormDeployment::default()),
        }),
    );
    // Dört göz on, the form only Selin's.
    share(&mut app, Event::Forms(FormsEvent::FourEyes));
    share(&mut app, Event::Forms(FormsEvent::Everyone("hasar".into())));
    share(
        &mut app,
        Event::Forms(FormsEvent::Person("hasar".into(), SELIN.into())),
    );
    let wanted = FormDeployment {
        four_eyes: true,
        audiences: vec![FormAudience {
            form: "hasar".into(),
            users: vec![SELIN.into()],
        }],
    };
    let d = app
        .cloud
        .share
        .as_ref()
        .unwrap()
        .deploying
        .as_ref()
        .unwrap();
    assert_eq!(d.edit, wanted);
    let _ = app.view();
    share(&mut app, Event::Forms(FormsEvent::Save));
    assert!(
        app.cloud
            .share
            .as_ref()
            .unwrap()
            .deploying
            .as_ref()
            .unwrap()
            .busy
    );
    share(
        &mut app,
        Event::Forms(FormsEvent::Saved {
            id,
            result: Ok(wanted.clone()),
        }),
    );
    let s = app.cloud.share.as_ref().unwrap();
    let d = s.deploying.as_ref().unwrap();
    assert_eq!((d.listed.clone(), d.busy), (Listed::Ready(wanted), false));
    assert_eq!(
        s.status.as_ref().map(|x| x.text.as_str()),
        Some("Formların dağıtımı kaydedildi.")
    );
}

#[test]
fn without_publishing_or_published_forms_there_is_no_formlar_tab() {
    let mut app = signed_in();
    database(&mut app);
    let source = app.document.as_mut().unwrap().cloud_source_mut().unwrap();
    source
        .info
        .access
        .permissions
        .push(ProjectPermission::Share);
    let _ = app.update(Message::Run("cloud.share"));
    assert!(
        app.cloud
            .share
            .as_ref()
            .expect("the window")
            .deploying
            .is_none()
    );
}

/// The Formlar tab with dört göz on and the form given to Selin, dark and light, at 1440×900 and 1100×650:
/// `.run/shots/bulut-paylas-formlar-{1440x900,1100x650}[-acik].png`.
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            let mut app = opened();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            share(&mut app, Event::Tab(Tab::Forms));
            let id = app.cloud.share.as_ref().unwrap().id;
            share(
                &mut app,
                Event::Forms(FormsEvent::Loaded {
                    id,
                    result: Ok(FormDeployment::default()),
                }),
            );
            share(&mut app, Event::Forms(FormsEvent::FourEyes));
            share(&mut app, Event::Forms(FormsEvent::Everyone("hasar".into())));
            share(
                &mut app,
                Event::Forms(FormsEvent::Person("hasar".into(), SELIN.into())),
            );
            let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("bulut-paylas-formlar-{width}x{height}{suffix}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}
