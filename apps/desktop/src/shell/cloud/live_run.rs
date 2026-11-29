//! The desktop's cloud interface against a real KentOS server (docs/adr/0041),
//! as a person would use it and as the web's cloud e2e plays its second
//! editor (apps/web/scripts/e2e/cloud.mjs): `kentosd` runs on the development
//! database under this test's control (it is stopped to take the connection
//! away), the app runs its own tasks on threads the way Iced would, a clock
//! ticks, and the windows are drawn into `.run/shots/` with KentOS's own
//! renderer.
//!
//! `apps/desktop/scripts/cloud-live.sh` builds `kentosd` and runs this test
//! with `KENTOS_DEV_PASSWORD` from `.env.local` (never printed). Another
//! editor, `mehmet`, speaks the web's HTTP (`apps/desktop/scripts/web-client.mjs`).
//! Copies and drafts go to `.run/cloud-live/`, never to the user's folders.
//! Projects it makes stay in the development database, named “Masaüstü canlı …”.

use crate::gis;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use iced::futures::StreamExt as _;
use iced::futures::executor::block_on;
use iced::{Size, Task};
use kentos_cloud::SaveState;
use kentos_commands::{Entity, ProjectStorage};
use kentos_domain::{Slot, Uuid};
use kentos_ui::snapshot::Snapshot;

use crate::app::{App, Dialog, Message};
use crate::cloud::{Event, TICK, msg};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run_dir() -> PathBuf {
    repo().join(".run")
}

/// `kentosd serve` on one port, started and stopped by the test.
struct Server {
    port: u16,
    child: Option<Child>,
}

impl Server {
    fn new() -> Self {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .map(|a| a.port())
            .expect("a free port");
        let mut server = Self { port, child: None };
        server.start();
        server
    }

    fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn start(&mut self) {
        let log = std::fs::File::create(run_dir().join("cloud-live-api.log")).expect("a log");
        let child = Command::new(repo().join("target/debug/kentosd"))
            .arg("serve")
            .current_dir(repo())
            .env("KENTOS_API_PORT", self.port.to_string())
            .env("KENTOS_LOG", "warn")
            .stdin(Stdio::null())
            .stdout(log.try_clone().expect("the log"))
            .stderr(log)
            .spawn()
            .expect("kentosd starts (cargo build -p kentos-api)");
        self.child = Some(child);
        let probe = kentos_cloud::Cloud::new(&self.url()).expect("a local address");
        let end = Instant::now() + Duration::from_secs(30);
        while block_on(probe.auth_config()).is_err() {
            assert!(Instant::now() < end, "kentosd did not answer");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// The connection taken away: the server is gone.
    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The app with its tasks run on threads, as Iced's executor would run them.
pub(super) struct Runner {
    pub(super) app: App,
    snapshot: Snapshot,
    tx: mpsc::Sender<Message>,
    rx: mpsc::Receiver<Message>,
    next_tick: Instant,
}

impl Runner {
    pub(super) fn new(app: App) -> Self {
        let (tx, rx) = mpsc::channel();
        let snapshot = Snapshot::new(Size::new(1440.0, 900.0)).expect("a renderer");
        let mut runner = Self {
            app,
            snapshot,
            tx,
            rx,
            next_tick: Instant::now(),
        };
        runner.settle();
        runner
    }

    fn spawn(&self, task: Task<Message>) {
        let Some(mut stream) = iced_runtime::task::into_stream(task) else {
            return;
        };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            while let Some(action) = block_on(stream.next()) {
                if let iced_runtime::Action::Output(message) = action
                    && tx.send(message).is_err()
                {
                    break;
                }
            }
        });
    }

    pub(super) fn send(&mut self, message: Message) {
        let task = self.app.update(message);
        self.spawn(task);
    }

    pub(super) fn cloud(&mut self, event: Event) {
        self.send(msg(event));
    }

    /// Runs the app until `done`, answering its tasks and ticking its clock.
    pub(super) fn until(&mut self, what: &str, limit: Duration, done: impl Fn(&App) -> bool) {
        let end = Instant::now() + limit;
        loop {
            if done(&self.app) {
                return;
            }
            assert!(
                Instant::now() < end,
                "{what}: {} s içinde olmadı. Son iletiler: {:?}; kataloğun satırı: {:?}",
                limit.as_secs(),
                said(&self.app).iter().rev().take(6).collect::<Vec<_>>(),
                self.app
                    .cloud
                    .catalog
                    .as_ref()
                    .and_then(|c| c.status.clone())
            );
            if let Ok(message) = self.rx.recv_timeout(Duration::from_millis(20)) {
                self.send(message);
            }
            if Instant::now() >= self.next_tick {
                self.next_tick = Instant::now() + TICK;
                self.cloud(Event::Tick);
            }
        }
    }

    /// Runs the app for a while (answers arriving, the clock ticking).
    pub(super) fn run_for(&mut self, time: Duration) {
        let end = Instant::now() + time;
        self.until("süre", time + Duration::from_secs(1), |_| {
            Instant::now() >= end
        });
    }

    fn settle(&mut self) {
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        self.snapshot.settle(&mut self.app, App::view, &mut update);
    }

    /// The window as it is now, into `.run/shots/bulut-<name>.png`.
    fn shot(&mut self, name: &str) {
        self.shot_to(&run_dir().join("shots").join(format!("bulut-{name}.png")));
    }

    /// The window as it is now, into `path`.
    pub(super) fn shot_to(&mut self, path: &Path) {
        self.settle();
        let _ = self.snapshot.render(self.app.view(), &self.app.theme());
        self.app.sync_device();
        let path = path.to_path_buf();
        self.snapshot
            .render(self.app.view(), &self.app.theme())
            .save(&path)
            .expect("the image is written");
        println!("görüntü: {}", path.display());
    }
}

pub(super) fn said(app: &App) -> Vec<String> {
    app.log.lines().map(|l| l.text.clone()).collect()
}

/// The other editor (the web's HTTP): one JSON line back.
fn web(server: &Server, args: &[&str]) -> serde_json::Value {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/web-client.mjs");
    let out = Command::new("node")
        .arg(script)
        .args(args)
        .env("KENTOS_LIVE_API", server.url())
        .output()
        .expect("node runs");
    assert!(
        out.status.success(),
        "web istemcisi: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).expect("one JSON line")
}

/// A new app with this run's folders for copies and drafts, and `server` as its address.
pub(super) fn app(dir: &Path, server: &str) -> App {
    let (mut app, _) = App::boot(None);
    let _ = app
        .settings
        .choose(&[("cloud.server", serde_json::Value::from(server))]);
    app.cloud.replicas = Some(kentos_cloud::ReplicaStore::new(dir.join("kopya")));
    app.cloud.drafts = Some(kentos_cloud::DraftStore::new(dir.join("taslak")));
    app
}

fn sign_in(r: &mut Runner, password: &str, shot: Option<&str>) {
    let path = shot.map(|name| run_dir().join("shots").join(format!("bulut-{name}.png")));
    sign_in_as(r, "ayse", password, path.as_deref());
}

/// Signs in as `login` through the sign-in window, as a person types it; the window filled in is pictured into `shot`.
pub(super) fn sign_in_as(r: &mut Runner, login: &str, password: &str, shot: Option<&Path>) {
    r.send(Message::Run("cloud.signIn"));
    r.cloud(Event::SignInLogin(login.into()));
    r.cloud(Event::SignInPassword(password.into()));
    if let Some(path) = shot {
        r.shot_to(path);
    }
    r.cloud(Event::SignInSubmit);
    r.until("giriş", Duration::from_secs(15), |a| a.cloud.me.is_some());
}

/// Opens `project` from the catalog (the list `list` shows it).
fn open_from_catalog(r: &mut Runner, project: &str, shot: Option<&str>) {
    r.send(Message::Run("cloud.open"));
    r.until("katalog", Duration::from_secs(10), |a| {
        a.cloud.catalog.as_ref().is_some_and(|c| !c.loading())
    });
    r.cloud(Event::CatalogPick(project.to_owned()));
    if let Some(name) = shot {
        r.shot(name);
    }
    let before = r.app.document.as_ref().map(|d| d.session);
    r.cloud(Event::CatalogOpen);
    r.until("katalogdan açılış", Duration::from_secs(30), |a| {
        a.cloud.opening.is_none() && a.document.as_ref().map(|d| d.session) != before
    });
}

/// The first point of the drawing (the sample's P1): its persistent id.
fn the_point(app: &App) -> Uuid {
    let doc = app.document.as_ref().expect("open");
    let e = doc
        .model
        .entities()
        .find(|e| matches!(e, Entity::Point(_)))
        .expect("a point");
    doc.model.uid(Slot(e.base().id)).expect("an id")
}

fn point_x(app: &App, uid: Uuid) -> f64 {
    let doc = app.document.as_ref().expect("open");
    match doc.model.slot_of(uid).and_then(|s| doc.model.get(s)) {
        Some(Entity::Point(p)) => p.p.x,
        other => panic!("{other:?}"),
    }
}

/// Moves the point by `dx`, as a tool's edit does.
fn move_point(r: &mut Runner, uid: Uuid, dx: f64) {
    let doc = r.app.document.as_mut().expect("open");
    let slot = doc.model.slot_of(uid).expect("there");
    let mut e = doc.model.get(slot).expect("there").clone();
    if let Entity::Point(p) = &mut e {
        p.p.x += dx;
    }
    assert!(doc.model.update(slot, e));
    r.send(Message::Modifiers(iced::keyboard::Modifiers::default()));
}

fn state(app: &App) -> Option<SaveState> {
    app.cloud.live.as_ref().map(|l| l.sync.state())
}

pub(super) fn saved(app: &App) -> bool {
    app.cloud.live.as_ref().is_some_and(|l| l.sync.all_sent())
        && state(app) == Some(SaveState::Saved)
}

pub(super) fn ids(app: &App) -> (String, String) {
    let s = app
        .document
        .as_ref()
        .and_then(|d| d.cloud_source())
        .expect("a cloud project");
    (s.tenant.to_string(), s.project.to_string())
}

/// Uploads the sample drawing as a new project kept `storage`-wise; it opens from the server.
fn upload(r: &mut Runner, name: &str, storage: ProjectStorage, shot: Option<&str>) {
    let mut doc = crate::files_testing::drawing(0);
    // The sample's “Çizim” layer is hidden; the point the run moves is on it.
    doc.model.set_layer_visible("cizim", true);
    upload_document(r, name, storage, doc, shot);
}

/// Uploads `doc` as a new project kept `storage`-wise; it opens from the server.
pub(super) fn upload_document(
    r: &mut Runner,
    name: &str,
    storage: ProjectStorage,
    mut doc: crate::document::Document,
    shot: Option<&str>,
) {
    let revision = doc.model.revision();
    doc.model.mark_saved(revision);
    r.send(Message::Opened(Some(Ok(Box::new(doc)))));
    r.send(Message::Run("cloud.upload"));
    r.cloud(Event::UploadName(name.into()));
    // The database keeps a CBS project alone (docs/adr/9196 §2): a CAD type's project is its file.
    if storage == ProjectStorage::Database {
        r.cloud(Event::UploadType(kentos_commands::ProjectType::Gis));
    }
    r.cloud(Event::UploadStorage(storage));
    if let Some(shot) = shot {
        r.shot(shot);
    }
    r.cloud(Event::UploadSubmit);
    r.until("yükleme ve açılış", Duration::from_secs(60), |a| {
        a.cloud.opening.is_none()
            && a.document
                .as_ref()
                .and_then(|d| d.cloud_source())
                .is_some_and(|s| s.info.name == name)
    });
}

/// A block definition made here with one line and a circle, placed once on
/// “Çizim” at `x`, as Blok oluştur and Blok ekle write them: its id.
fn define_block(r: &mut Runner, name: &str, x: f64) -> String {
    let id = Uuid::now_v7().to_string();
    let block: kentos_commands::BlockDefinition = serde_json::from_value(serde_json::json!({
        "id": id, "name": name, "base": { "x": 0, "y": 0 },
        "entities": [
            { "kind": "line", "id": 1, "layerId": "", "attrs": {}, "a": { "x": -2, "y": 0 }, "b": { "x": 2, "y": 0 } },
            { "kind": "circle", "id": 2, "layerId": "", "attrs": {}, "c": { "x": 0, "y": 0 }, "r": 1.5 }
        ]
    }))
    .expect("a definition");
    let insert: Entity = serde_json::from_value(serde_json::json!({
        "kind": "insert", "id": 0, "layerId": "cizim", "attrs": {}, "block": id,
        "p": { "x": x, "y": 4_420_225.0 }, "scale": 2, "rotation": 0
    }))
    .expect("an insert");
    let doc = r.app.document.as_mut().expect("open");
    doc.model.add_block(block).expect("defined");
    doc.model.add(insert).expect("placed");
    r.send(Message::Modifiers(iced::keyboard::Modifiers::default()));
    id
}

/// Renames the block definition `id` here, as the Bloklar panel does.
fn rename_block(r: &mut Runner, id: &str, name: &str) {
    let doc = r.app.document.as_mut().expect("open");
    let block = doc
        .model
        .blocks()
        .iter()
        .find(|b| b.id.to_string() == id)
        .map(|b| (**b).clone())
        .expect("defined");
    assert!(
        doc.model
            .update_block(kentos_commands::BlockDefinition {
                name: name.into(),
                ..block
            })
            .expect("renamed")
    );
    r.send(Message::Modifiers(iced::keyboard::Modifiers::default()));
}

fn block_name(app: &App, id: &str) -> Option<String> {
    let doc = app.document.as_ref()?;
    doc.model
        .blocks()
        .iter()
        .find(|b| b.id.to_string() == id)
        .map(|b| b.name.clone())
}

/// The open project shared with `user` as an editor (ayşe's session).
fn share(r: &Runner, user: &str) {
    let (tenant, project) = ids(&r.app);
    let client = r.app.cloud.client.clone().expect("signed in");
    let envelope = kentos_cloud::saving::envelope(
        Uuid::parse_str(&tenant).expect("id"),
        Uuid::parse_str(&project).expect("id"),
        "project.share",
        1,
        Uuid::new_v4(),
        Default::default(),
        serde_json::json!({ "userId": user, "role": "editor" }),
    );
    block_on(client.command::<serde_json::Value>(envelope)).expect("shared with the other editor");
}

#[test]
#[ignore = "a real KentOS server: apps/desktop/scripts/cloud-live.sh"]
fn cloud_live() {
    let password = std::env::var("KENTOS_DEV_PASSWORD")
        .expect("KENTOS_DEV_PASSWORD (apps/desktop/scripts/cloud-live.sh)");
    let mut server = Server::new();
    let api = server.url();
    let dir = run_dir().join("cloud-live");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(run_dir().join("shots")).expect("shots");
    let stamp = crate::settings::rfc3339(std::time::SystemTime::now());
    let stamp = &stamp[..19];
    let mehmet = web(&server, &["whoami", "mehmet"])["id"]
        .as_str()
        .expect("his id")
        .to_owned();

    // 1. Signing in.
    let mut r = Runner::new(app(&dir, &api));
    sign_in(&mut r, &password, Some("01-giris"));
    let ayse = r
        .app
        .cloud
        .me
        .as_ref()
        .map(|m| m.user.id.clone())
        .expect("signed in");
    r.shot("02-giris-yapildi");

    // 2. The sample drawing becomes a database project, opened from the server.
    let db = format!("Masaüstü canlı {stamp}");
    upload(
        &mut r,
        &db,
        ProjectStorage::Database,
        Some("03-buluta-yukle"),
    );
    share(&r, &mehmet);
    let (tenant, project) = ids(&r.app);
    let db_project = project.clone();
    let uid = the_point(&r.app);

    // 3. The catalog lists it; opened again from there.
    open_from_catalog(&mut r, &project, Some("04-katalog"));
    r.run_for(Duration::from_millis(300));
    r.shot("05-veritabani-projesi-acildi");

    // 4. An edit reaches Kaydedildi.
    move_point(&mut r, uid, 3.0);
    r.shot("06-kaydedilmedi");
    r.until("kayıt", Duration::from_secs(15), saved);
    r.shot("07-kaydedildi");

    // 5. The other editor's change (the web's HTTP) arrives by the long poll.
    let x = point_x(&r.app, uid);
    let started = Instant::now();
    web(
        &server,
        &[
            "move-point",
            "mehmet",
            &tenant,
            &project,
            &uid.to_string(),
            "25",
        ],
    );
    r.until("web düzenlemesi", Duration::from_secs(15), |a| {
        (point_x(a, uid) - (x + 25.0)).abs() < 1e-6
    });
    println!(
        "web düzenlemesi {} ms'de geldi",
        started.elapsed().as_millis()
    );
    r.shot("08-web-duzenlemesi-geldi");

    // 6. Both change the point: the conflict window.
    move_point(&mut r, uid, 1.0);
    web(
        &server,
        &[
            "move-point",
            "mehmet",
            &tenant,
            &project,
            &uid.to_string(),
            "5",
        ],
    );
    r.until("çakışma", Duration::from_secs(20), |a| {
        a.cloud
            .live
            .as_ref()
            .is_some_and(|l| !l.sync.conflicts().is_empty())
    });
    r.send(Message::Run("cloud.conflicts"));
    assert_eq!(
        r.app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::cloud::view::CONFLICTS
        )))
    );
    r.shot("09-cakisma-penceresi");
    r.cloud(Event::KeepMine);
    r.until("benimkini koru", Duration::from_secs(15), saved);

    // 6b. Block definitions (docs/adr/0144 §5): one made here and placed reaches the
    //     server; the other editor's rename arrives; renamed on both sides, the conflict
    //     window names the block, and mine is kept over the server's list read for it.
    let block = define_block(&mut r, "Rögar", 486_560.0);
    r.until("blok kaydı", Duration::from_secs(15), saved);
    let listed = web(&server, &["blocks", "mehmet", &tenant, &project]);
    assert!(
        listed["blocks"]
            .as_array()
            .is_some_and(|l| l.iter().any(|b| b["name"] == "Rögar")),
        "{listed}"
    );
    web(
        &server,
        &[
            "rename-block",
            "mehmet",
            &tenant,
            &project,
            &block,
            "Rögar (web)",
        ],
    );
    r.until("web'in blok adı", Duration::from_secs(15), |a| {
        block_name(a, &block).as_deref() == Some("Rögar (web)")
    });
    r.send(Message::Run("block.panel"));
    r.run_for(Duration::from_millis(300));
    r.shot("09b-blok-adi-geldi");
    rename_block(&mut r, &block, "Rögar (masaüstü)");
    web(
        &server,
        &[
            "rename-block",
            "mehmet",
            &tenant,
            &project,
            &block,
            "Rögar (web 2)",
        ],
    );
    r.until("blok çakışması", Duration::from_secs(20), |a| {
        a.cloud
            .live
            .as_ref()
            .is_some_and(|l| l.sync.conflicts_blocks())
    });
    r.send(Message::Run("cloud.conflicts"));
    assert_eq!(
        r.app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::cloud::view::CONFLICTS
        )))
    );
    r.shot("09c-blok-cakismasi");
    r.cloud(Event::KeepMine);
    r.until("blokta benimkini koru", Duration::from_secs(15), saved);
    let listed = web(&server, &["blocks", "mehmet", &tenant, &project]);
    assert!(
        listed["blocks"]
            .as_array()
            .is_some_and(|l| l.iter().any(|b| b["name"] == "Rögar (masaüstü)")),
        "{listed}"
    );

    // 7. The server goes away while signed in: Bağlantı yok, then it comes back.
    server.stop();
    move_point(&mut r, uid, 0.5);
    r.until("bağlantı yok", Duration::from_secs(20), |a| {
        state(a) == Some(SaveState::Offline)
    });
    r.shot("10-baglanti-yok");
    server.start();
    r.until("bağlantı dönünce kayıt", Duration::from_secs(60), saved);
    r.shot("11-baglanti-dondu");

    // 8. A forced quit while Kaydedilmedi shows: the draft was written, nothing sent.
    move_point(&mut r, uid, 7.0);
    r.run_for(Duration::from_millis(500));
    assert_eq!(state(&r.app), Some(SaveState::Pending));
    r.shot("12-kaydedilmedi-zorla-kapatmadan-once");
    let unsent = point_x(&r.app, uid);
    // As a killed process: no closing path runs; its locks go with it.
    drop(r);
    // Meanwhile the other editor moves the same point.
    web(
        &server,
        &[
            "move-point",
            "mehmet",
            &tenant,
            &project,
            &uid.to_string(),
            "11",
        ],
    );

    // 9. Opened again: the draft goes back in; its base moved: a conflict.
    let mut r = Runner::new(app(&dir, &api));
    sign_in(&mut r, &password, None);
    open_from_catalog(&mut r, &project, None);
    assert!(said(&r.app).iter().any(|t| t.contains("çizime geri kondu")));
    assert!(
        (point_x(&r.app, uid) - unsent).abs() < 1e-6,
        "this device's work is back"
    );
    r.shot("13-taslak-geri-kondu");
    r.send(Message::Run("cloud.conflicts"));
    assert_eq!(
        r.app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::cloud::view::CONFLICTS
        )))
    );
    r.shot("14-taslaktan-cakisma");
    r.cloud(Event::KeepMine);
    r.until("taslağın gönderilmesi", Duration::from_secs(15), saved);
    r.send(Message::CloseRequested(iced::window::Id::unique()));
    drop(r);

    // 10. No server at all: this device's projects open, the work waits.
    server.stop();
    let mut offline = app(&dir, &api);
    let _ = offline
        .settings
        .choose(&[("cloud.account", serde_json::Value::from(ayse.as_str()))]);
    let mut r = Runner::new(offline);
    r.send(Message::Run("cloud.open"));
    assert_eq!(
        r.app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::cloud::catalog::CATALOG
        )))
    );
    r.cloud(Event::CatalogPick(project.clone()));
    r.shot("15-bu-cihazdaki-projeler");
    r.cloud(Event::CatalogOpen);
    r.until("çevrimdışı açılış", Duration::from_secs(20), |a| {
        a.cloud.opening.is_none() && a.document.is_some()
    });
    move_point(&mut r, uid, 2.0);
    r.run_for(Duration::from_millis(600));
    let offline_x = point_x(&r.app, uid);
    r.shot("16-cevrimdisi");
    r.send(Message::CloseRequested(iced::window::Id::unique()));
    r.run_for(Duration::from_millis(300));
    drop(r);

    // 11. The server is back: signed in, opened, the offline work goes; the server has it.
    server.start();
    let mut r = Runner::new(app(&dir, &api));
    sign_in(&mut r, &password, None);
    open_from_catalog(&mut r, &project, None);
    r.until(
        "çevrimdışı işin gönderilmesi",
        Duration::from_secs(30),
        saved,
    );
    assert!((point_x(&r.app, uid) - offline_x).abs() < 1e-6);
    r.shot("17-cevrimdisi-is-gitti");
    let client = r.app.cloud.client.clone().expect("signed in");
    let fresh = block_on(kentos_cloud::open(
        &client,
        Uuid::parse_str(&tenant).expect("id"),
        Uuid::parse_str(&project).expect("id"),
        None,
    ))
    .expect("opened");
    let server_x = match fresh
        .document
        .slot_of(uid)
        .and_then(|s| fresh.document.get(s))
    {
        Some(Entity::Point(p)) => p.p.x,
        other => panic!("{other:?}"),
    };
    assert!(
        (server_x - offline_x).abs() < 1e-6,
        "the server has the offline work"
    );

    // 12. A file project: Kaydet makes revision 2; the other editor's save first makes a conflict.
    let file = format!("Masaüstü canlı dosya {stamp}");
    upload(&mut r, &file, ProjectStorage::File, None);
    share(&r, &mehmet);
    let uid = the_point(&r.app);
    move_point(&mut r, uid, 4.0);
    r.send(Message::Run("file.save"));
    let revision = |a: &App| {
        a.document
            .as_ref()
            .and_then(|d| d.cloud_source())
            .and_then(|s| s.revision.as_ref())
            .map(|rev| rev.number)
    };
    r.until("dosya kaydı", Duration::from_secs(30), |a| {
        a.saving.is_none() && revision(a) == Some(2)
    });
    r.shot("18-dosya-kaydedildi");
    let (tenant, project) = ids(&r.app);
    web(&server, &["save-file", "mehmet", &tenant, &project]);
    // The other editor's revision is heard, said once and offered, never
    // loaded by itself (docs/specs/file-revisions.md).
    r.until("başkasının revizyonu", Duration::from_secs(30), |a| {
        a.cloud.file.as_ref().is_some_and(|f| f.newer.is_some())
    });
    let cell = |a: &App| a.save_cell().map(|c| c.view.text).unwrap_or_default();
    assert_eq!(cell(&r.app), "Yeni revizyon: r3");
    assert!(
        said(&r.app)
            .iter()
            .any(|t| t.contains("başka bir yerde kaydedildi: revizyon 3 (Mehmet")),
        "{:?}",
        said(&r.app)
    );
    r.shot("19a-yeni-revizyon");
    move_point(&mut r, uid, 4.0);
    assert_eq!(cell(&r.app), "Yeni revizyon: r3 · kaydedilmedi");
    // Kaydet uploads nothing over it: the question comes at once.
    r.send(Message::Run("file.save"));
    assert!(r.app.saving.is_none(), "nothing encoded or uploaded");
    assert!(r.app.cloud.file_conflict.is_some());
    assert_eq!(
        r.app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::cloud::file_follow::REVISION
        )))
    );
    r.shot("19-dosya-cakismasi");

    // 13. The conflict's Son revizyonu aç: the other editor's revision 3, the move dropped.
    r.cloud(Event::RevisionAnswer(
        crate::cloud::revisions::Answer::Latest,
    ));
    let reopened = |a: &App| {
        a.cloud.opening.is_none()
            && a.cloud.file_conflict.is_none()
            && revision(a) == Some(3)
            && a.document.as_ref().is_some_and(|d| !d.dirty())
    };
    r.until("son revizyon", Duration::from_secs(30), reopened);
    // Son revizyonu aç over a new unsaved move: the web's question, then revision 3 again.
    move_point(&mut r, uid, 4.0);
    r.send(Message::Run("cloud.openNewest"));
    assert_eq!(
        r.app.cloud.question.as_ref().map(|q| q.id),
        Some(crate::cloud::revisions::QuestionId::Unsaved)
    );
    r.shot("20-son-revizyon");
    r.cloud(Event::RevisionAnswer(
        crate::cloud::revisions::Answer::Discard,
    ));
    r.until("son revizyon yeniden", Duration::from_secs(30), reopened);

    // 14. Yeniden adlandır: the catalog's project.rename; the drawing takes the name quietly.
    let renamed = format!("{file} (yeni ad)");
    r.send(Message::Run("cloud.rename"));
    r.cloud(Event::RenameInput(renamed.clone()));
    r.shot("21-yeniden-adlandir");
    r.cloud(Event::RenameSubmit);
    r.until("yeniden adlandırma", Duration::from_secs(30), |a| {
        a.dialog.is_none() && a.document.as_ref().is_some_and(|d| d.name() == renamed)
    });
    assert_eq!(
        said(&r.app).last().map(String::as_str),
        Some(format!("Proje “{renamed}” olarak yeniden adlandırıldı.").as_str())
    );

    // 15. Çöpe taşı: asked, then the drawing stays as a local one.
    r.send(Message::Run("cloud.delete"));
    assert_eq!(
        r.app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::cloud::actions::CLOUD_TRASH
        )))
    );
    r.shot("22-cope-tasi");
    r.cloud(Event::TrashConfirm);
    r.until("çöpe taşıma", Duration::from_secs(30), |a| {
        a.cloud.trashing.is_none()
            && a.document
                .as_ref()
                .is_some_and(|d| d.cloud_source().is_none())
    });
    assert!(
        said(&r.app).last().is_some_and(
            |t| t.starts_with(&format!("“{renamed}” bulut projesi çöp kutusuna taşındı"))
        ),
        "{:?}",
        said(&r.app).last()
    );
    catalog_live(&mut r, &dir, &project, &db_project, stamp, &mehmet);
    println!("{}", said(&r.app).join("\n"));
}

/// Projeyi paylaş on the real server (docs/adr/0111), over the catalog's
/// selected database project: mehmet's grant changed to Görüntüleyici and
/// taken away after the question, then found by the finder and shared
/// again; an invitation with its one-time link, withdrawn.
fn share_live(r: &mut Runner, mehmet: &str, stamp: &str) {
    use crate::cloud::share::{Event as Share, FIND_FIELD, Listed, Tab};
    use iced::advanced::widget::operation::{focusable, text_input};
    use kentos_commands::{GrantRole, InvitationState};

    r.cloud(Event::Share(Share::Open));
    r.until("erişimi olanlar", Duration::from_secs(15), |a| {
        a.cloud
            .share
            .as_ref()
            .is_some_and(|s| s.access.is_some() && matches!(s.invitations, Listed::Ready(_)))
    });
    assert!(
        r.app
            .share_rows()
            .iter()
            .any(|p| p.user_id == mehmet && p.can_change),
        "mehmet's grant, from the run's start"
    );
    r.shot("30-paylas");
    r.cloud(Event::Share(Share::Change {
        user: mehmet.into(),
        role: GrantRole::Viewer,
    }));
    r.until("rol değişikliği", Duration::from_secs(15), |a| {
        last(a).ends_with("artık Görüntüleyici.")
    });
    r.cloud(Event::Share(Share::Revoke(mehmet.into())));
    r.shot("31-paylas-kaldir");
    r.cloud(Event::Share(Share::Answer(true)));
    r.until("erişimi kaldırma", Duration::from_secs(15), |a| {
        last(a).ends_with("artık projeye erişemiyor.")
    });
    // Found again by the finder, and shared as Düzenleyici.
    r.cloud(Event::Share(Share::Query("meh".into())));
    let found = |a: &App| {
        a.cloud
            .share
            .as_ref()
            .and_then(|s| s.found.as_ref())
            .and_then(|(_, f)| f.iter().position(|c| c.user_id == mehmet))
    };
    r.until("kişi arama", Duration::from_secs(15), |a| {
        found(a).is_some()
    });
    let field = iced::widget::Id::new(FIND_FIELD);
    r.snapshot
        .operate(r.app.view(), Box::new(focusable::focus(field.clone())));
    r.snapshot.operate(
        r.app.view(),
        Box::new(text_input::move_cursor_to_end(field)),
    );
    r.shot("32-paylas-bul");
    let index = found(&r.app).expect("found");
    r.cloud(Event::Share(Share::Pick(index)));
    r.cloud(Event::Share(Share::Submit));
    r.until("paylaşma", Duration::from_secs(15), |a| {
        last(a).ends_with("projeye Düzenleyici olarak eklendi.")
    });
    // An invitation: its link once, never in the log; then withdrawn.
    let address = format!(
        "canli-{}@ornek.example",
        stamp
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
    );
    r.cloud(Event::Share(Share::Tab(Tab::Invites)));
    r.cloud(Event::Share(Share::Email(address.clone())));
    r.cloud(Event::Share(Share::Invite));
    r.until("davet", Duration::from_secs(15), |a| {
        a.cloud.share.as_ref().is_some_and(|s| s.invited.is_some())
    });
    let link = r
        .app
        .cloud
        .share
        .as_ref()
        .and_then(|s| s.invited.as_ref())
        .and_then(|(_, link)| link.clone())
        .expect("the one-time link");
    let token = link.split("?davet=").nth(1).expect("the token");
    assert_eq!(token.len(), 64, "{link}");
    assert!(
        said(&r.app).iter().all(|line| !line.contains(token)),
        "the link is kept nowhere else"
    );
    r.until("davetler", Duration::from_secs(15), |a| {
        a.cloud.share.as_ref().is_some_and(|s| {
            s.invitation_list()
                .iter()
                .any(|i| i.email == address && i.state == InvitationState::Pending)
        })
    });
    r.shot("33-paylas-davet");
    let invitation = r
        .app
        .cloud
        .share
        .as_ref()
        .and_then(|s| s.invitation_list().iter().find(|i| i.email == address))
        .map(|i| i.id.clone())
        .expect("the invitation");
    r.cloud(Event::Share(Share::InvitationRevoke(invitation)));
    r.cloud(Event::Share(Share::Answer(true)));
    r.until("davet geri alma", Duration::from_secs(15), |a| {
        last(a).ends_with("için davet geri alındı.")
    });
    r.cloud(Event::Share(Share::Close));
    assert!(r.app.cloud.share.is_none());
    // Closed over the catalog, its list is read again (the web's `done`).
    r.until("paylaşımdan sonra liste", Duration::from_secs(15), |a| {
        a.cloud
            .catalog
            .as_ref()
            .is_some_and(|c| !c.loading() && c.picked().is_some())
    });
}

/// The catalog's project forms on the real server (docs/adr/0112): the
/// database project's description and tags, a copy of it, and the file
/// project into PostGIS, which opens. The projects it made, for the end's
/// cleaning up.
fn forms_live(r: &mut Runner, file_project: &str, db_project: &str, stamp: &str) -> Vec<String> {
    use crate::cloud::catalog::List;
    use crate::cloud::catalog_forms::{Event as FormEvent, Form};
    use kentos_commands::CatalogView;

    let listed = |id: String| {
        move |a: &App| {
            a.cloud.catalog.as_ref().is_some_and(|c| {
                !c.loading() && c.form.is_none() && c.projects.iter().any(|p| p.id == id)
            })
        }
    };
    // Proje bilgileri: what changed goes, with the version shown.
    r.cloud(Event::CatalogPick(db_project.to_owned()));
    r.cloud(Event::Form(FormEvent::Edit));
    assert!(matches!(
        r.app.cloud.catalog.as_ref().and_then(|c| c.form.as_ref()),
        Some(Form::Metadata(_))
    ));
    r.cloud(Event::Form(FormEvent::Tags("canlı, masaüstü".into())));
    r.shot("34-form-bilgiler");
    r.cloud(Event::Form(FormEvent::Submit));
    r.until("proje bilgileri", Duration::from_secs(15), |a| {
        last(a).ends_with("projesinin bilgileri kaydedildi.")
    });
    r.until(
        "bilgilerden sonra liste",
        Duration::from_secs(15),
        listed(db_project.to_owned()),
    );
    let tags = r
        .app
        .cloud
        .catalog
        .as_ref()
        .and_then(|c| c.projects.iter().find(|p| p.id == db_project))
        .map(|p| p.tags.clone())
        .unwrap_or_default();
    assert_eq!(tags, ["canlı", "masaüstü"]);
    // Kopyasını oluştur: shown selected in Projelerim.
    r.cloud(Event::CatalogPick(db_project.to_owned()));
    r.cloud(Event::Form(FormEvent::Duplicate));
    let copy = format!("Masaüstü canlı kopya {stamp}");
    r.cloud(Event::Form(FormEvent::Name(copy.clone())));
    r.shot("35-form-kopya");
    r.cloud(Event::Form(FormEvent::Submit));
    r.until("kopya", Duration::from_secs(30), |a| {
        last(a).ends_with("nesne kopyalandı.")
    });
    r.until("kopya listede", Duration::from_secs(15), |a| {
        a.cloud
            .catalog
            .as_ref()
            .is_some_and(|c| !c.loading() && c.picked().is_some_and(|p| p.name == copy))
    });
    let copy_id = r
        .app
        .cloud
        .catalog
        .as_ref()
        .and_then(|c| c.picked().map(|p| p.id.clone()))
        .expect("the copy");
    assert!(
        r.app.cloud.opening.is_none(),
        "a copy does not open by itself"
    );
    // PostGIS'e aktar: the file project's newest revision as a database project, opened.
    r.cloud(Event::CatalogView(List::View(CatalogView::Mine)));
    r.until(
        "projelerim",
        Duration::from_secs(15),
        listed(file_project.to_owned()),
    );
    r.cloud(Event::CatalogPick(file_project.to_owned()));
    r.cloud(Event::Form(FormEvent::Convert));
    r.shot("36-form-postgise-aktar");
    r.cloud(Event::Form(FormEvent::Submit));
    r.until("PostGIS'e aktarma", Duration::from_secs(60), |a| {
        last(a).ends_with("nesne veritabanına aktarıldı.")
    });
    r.until("aktarılan proje açıldı", Duration::from_secs(60), |a| {
        a.cloud.opening.is_none()
            && a.document
                .as_ref()
                .and_then(|d| d.cloud_source())
                .is_some_and(|s| s.info.name.ends_with("(PostGIS)"))
    });
    r.shot("37-aktarilan-proje");
    let (_, converted) = ids(&r.app);
    // Back to the catalog with the database project selected, for the steps after.
    r.send(Message::Run("cloud.open"));
    r.cloud(Event::CatalogView(List::View(CatalogView::Mine)));
    r.until(
        "projelerim yeniden",
        Duration::from_secs(15),
        listed(db_project.to_owned()),
    );
    r.cloud(Event::CatalogPick(db_project.to_owned()));
    vec![copy_id, converted]
}

/// The last line said.
fn last(app: &App) -> String {
    said(app).pop().unwrap_or_default()
}

/// Bulut projeleri on the real server (docs/adr/0086, 0087): the trash and
/// Geri yükle, a project's details, the favourite, a `.kcad` download, the
/// history with a checkpoint named and restored as a new project that
/// opens; then what this run made goes: to the trash and removed for good.
fn catalog_live(
    r: &mut Runner,
    dir: &Path,
    file_project: &str,
    db_project: &str,
    stamp: &str,
    mehmet: &str,
) {
    use crate::cloud::catalog::{Details, List, Tab};
    use crate::cloud::catalog_actions::Act;
    use crate::cloud::catalog_history::{HistoryState, Point};
    use kentos_commands::CatalogView;

    let listed = |id: String| {
        move |a: &App| {
            a.cloud
                .catalog
                .as_ref()
                .is_some_and(|c| !c.loading() && c.projects.iter().any(|p| p.id == id))
        }
    };
    // 16. The trash lists the file project; its main button restores it.
    r.send(Message::Run("cloud.open"));
    r.cloud(Event::CatalogView(List::View(CatalogView::Trash)));
    r.until(
        "çöp kutusu",
        Duration::from_secs(15),
        listed(file_project.to_owned()),
    );
    r.cloud(Event::CatalogPick(file_project.to_owned()));
    r.shot("23-katalog-cop-kutusu");
    r.cloud(Event::CatalogOpen);
    r.until("geri yükleme", Duration::from_secs(15), |a| {
        last(a).ends_with("çöp kutusundan geri yüklendi.")
    });

    // 17. Projelerim: the database project's objects, layers and extent, once the selection rests.
    r.cloud(Event::CatalogView(List::View(CatalogView::Mine)));
    r.until(
        "projelerim",
        Duration::from_secs(15),
        listed(db_project.to_owned()),
    );
    r.cloud(Event::CatalogPick(db_project.to_owned()));
    // The sample's 13 objects and the block's insert of step 6b.
    r.until("bilgiler", Duration::from_secs(15), |a| {
        a.cloud
            .catalog
            .as_ref()
            .is_some_and(|c| matches!(&c.details, Details::Database(d) if d.feature_count == "14"))
    });
    r.shot("24-katalog-bilgiler");
    share_live(r, mehmet, stamp);
    let made = forms_live(r, file_project, db_project, stamp);

    // 18. The favourite, on and off.
    r.cloud(Event::CatalogAct(Act::Favorite));
    r.until("favori", Duration::from_secs(15), |a| {
        last(a).ends_with("favorilere eklendi.")
            || a.cloud.catalog.as_ref().is_some_and(|c| {
                c.status
                    .as_ref()
                    .is_some_and(|s| s.text.ends_with("favorilere eklendi."))
            })
    });
    r.cloud(Event::CatalogAct(Act::Favorite));
    r.until("favori değil", Duration::from_secs(15), |a| {
        a.cloud.catalog.as_ref().is_some_and(|c| {
            c.status
                .as_ref()
                .is_some_and(|s| s.text.ends_with("favorilerden çıkarıldı."))
        })
    });

    // 19. .kcad olarak indir: the database project's snapshot, a KCAD v2 file.
    let down = dir.join("indirilen.kcad");
    r.app.picker = crate::app::Picker::File(down.clone());
    r.cloud(Event::CatalogAct(Act::Download));
    r.until("indirme", Duration::from_secs(30), |a| {
        last(a).contains(" indirildi: ")
    });
    let bytes = std::fs::read(&down).expect("the file was written");
    assert_eq!(kentos_kcad::sniff(&bytes), kentos_kcad::Sniff::Kcad);
    r.app.picker = crate::app::Picker::Dialog;

    // 20. Geçmiş: a checkpoint named, the list asked again with it.
    r.cloud(Event::CatalogTab(Tab::History));
    r.until("geçmiş", Duration::from_secs(15), |a| {
        a.cloud
            .catalog
            .as_ref()
            .is_some_and(|c| matches!(c.history.state, HistoryState::Loaded(_)))
    });
    let name = format!("Canlı nokta {stamp}");
    r.cloud(Event::HistoryCreate);
    r.cloud(Event::HistoryName(name.clone()));
    r.shot("25-kontrol-noktasi-formu");
    r.cloud(Event::HistorySubmit);
    r.until("kontrol noktası", Duration::from_secs(30), |a| {
        last(a).starts_with(&format!("“{name}” kontrol noktası oluşturuldu"))
    });
    let with_it = |a: &App| {
        a.cloud
            .catalog
            .as_ref()
            .and_then(|c| match &c.history.state {
                HistoryState::Loaded(d) => d
                    .checkpoints
                    .as_ref()
                    .and_then(|l| l.iter().find(|x| x.name == name).cloned()),
                _ => None,
            })
    };
    r.until("geçmiş yenilendi", Duration::from_secs(15), |a| {
        with_it(a).is_some()
    });
    r.shot("26-gecmis");

    // 21. Restored as a new project: shown in Projelerim and opened.
    let cp = with_it(&r.app).expect("the checkpoint");
    r.cloud(Event::HistoryRestore(Point::Checkpoint(cp)));
    r.shot("27-geri-yukle-formu");
    r.cloud(Event::HistorySubmit);
    r.until("geri yüklenen proje", Duration::from_secs(60), |a| {
        a.cloud.opening.is_none()
            && a.document
                .as_ref()
                .is_some_and(|d| d.name().contains(&name) && d.cloud_source().is_some())
    });
    r.shot("28-geri-yuklenen-proje");
    let (_, restored) = ids(&r.app);

    // 22. What this run made goes: the restored project and the file project, to the trash and for good.
    let mut gone = vec![restored.as_str(), file_project];
    gone.extend(made.iter().map(String::as_str));
    for project in gone {
        r.send(Message::Run("cloud.open"));
        r.cloud(Event::CatalogView(List::View(CatalogView::Mine)));
        r.until(
            "projelerim",
            Duration::from_secs(15),
            listed(project.to_owned()),
        );
        r.cloud(Event::CatalogPick(project.to_owned()));
        r.cloud(Event::CatalogAct(Act::Trash));
        r.cloud(Event::CatalogAnswer(true));
        r.until("çöpe taşıma", Duration::from_secs(30), |a| {
            a.cloud.catalog.as_ref().is_some_and(|c| {
                c.status
                    .as_ref()
                    .is_some_and(|s| s.text.ends_with("çöp kutusuna taşındı."))
            })
        });
        r.cloud(Event::CatalogView(List::View(CatalogView::Trash)));
        r.until(
            "çöp kutusu",
            Duration::from_secs(15),
            listed(project.to_owned()),
        );
        r.cloud(Event::CatalogPick(project.to_owned()));
        r.cloud(Event::CatalogAct(Act::Purge));
        r.cloud(Event::CatalogAnswer(true));
        r.until("kalıcı silme", Duration::from_secs(30), |a| {
            last(a).contains("kalıcı olarak silindi")
        });
        r.cloud(Event::Close);
    }
}

/// Server jobs on a real server (docs/adr/0547): the sample becomes a database project, the Sunucu işleri tab asks
/// for its export, a worker of `kentosd serve` runs it, the file is downloaded and is the project's KCAD v2; a second
/// job is stopped; the app is closed and a new one finds both jobs where the server kept them.
/// `apps/desktop/scripts/jobs-live.sh` runs it on a database of its own.
#[test]
#[ignore = "a real KentOS server: apps/desktop/scripts/jobs-live.sh"]
fn jobs_live() {
    use crate::cloud::catalog::Tab;
    use crate::cloud::catalog_jobs::JobsState;
    use kentos_commands::ServerJobState;

    let password = std::env::var("KENTOS_DEV_PASSWORD")
        .expect("KENTOS_DEV_PASSWORD (apps/desktop/scripts/jobs-live.sh)");
    let server = Server::new();
    let api = server.url();
    let dir = run_dir().join("jobs-live");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(run_dir().join("shots")).expect("shots");
    let stamp = crate::settings::rfc3339(std::time::SystemTime::now());
    let name = format!("Masaüstü işler {}", &stamp[..19]);

    let jobs = |a: &App| -> Vec<kentos_commands::ServerJob> {
        a.cloud
            .catalog
            .as_ref()
            .map(|c| c.jobs.list().to_vec())
            .unwrap_or_default()
    };
    let over = |a: &App, n: usize| {
        let list = jobs(a);
        list.len() == n && list.iter().all(|j| j.state.is_over())
    };

    // 1. Signed in, the sample is a database project; its Sunucu işleri tab is empty.
    let mut r = Runner::new(app(&dir, &api));
    sign_in(&mut r, &password, None);
    upload(&mut r, &name, ProjectStorage::Database, None);
    let (_tenant, project) = ids(&r.app);
    r.send(Message::Run("cloud.open"));
    r.until("katalog", Duration::from_secs(10), |a| {
        a.cloud.catalog.as_ref().is_some_and(|c| !c.loading())
    });
    r.cloud(Event::CatalogPick(project.clone()));
    r.cloud(Event::CatalogTab(Tab::Jobs));
    r.until("işler", Duration::from_secs(15), |a| {
        a.cloud
            .catalog
            .as_ref()
            .is_some_and(|c| matches!(c.jobs.state, JobsState::Loaded(_)))
    });
    assert!(jobs(&r.app).is_empty());
    r.shot("isler-01-bos");

    // 2. Projeyi dışa aktar: the job is listed at once, polled, and a worker finishes it.
    r.cloud(Event::JobExport);
    r.until("iş istendi", Duration::from_secs(15), |a| {
        !jobs(a).is_empty()
    });
    r.shot("isler-02-istendi");
    r.until("iş bitti", Duration::from_secs(40), |a| over(a, 1));
    let first = jobs(&r.app).remove(0);
    assert_eq!(first.state, ServerJobState::Succeeded, "{:?}", first.error);
    assert!(
        said(&r.app)
            .iter()
            .any(|l| l.starts_with("Sunucu işi bitti")),
        "the log says it ended"
    );
    r.shot("isler-03-bitti");

    // 3. İndir: the file is the project's KCAD v2 and its SHA-256 is the job's.
    let down = dir.join("is-dosyasi.kcad");
    r.app.picker = crate::app::Picker::File(down.clone());
    r.cloud(Event::JobDownload(first.clone()));
    r.until("indirme", Duration::from_secs(30), |a| {
        last(a).contains(" indirildi: ")
    });
    let bytes = std::fs::read(&down).expect("the file was written");
    assert_eq!(kentos_kcad::sniff(&bytes), kentos_kcad::Sniff::Kcad);
    let artifact = first.artifact.clone().expect("an artifact");
    assert_eq!(kentos_cloud::api::hex_sha256(&bytes), artifact.sha256);
    assert_eq!(bytes.len().to_string(), artifact.size);
    r.app.picker = crate::app::Picker::Dialog;

    // 4. A second job stopped at once: a queued job is cancelled by the server on the spot.
    r.cloud(Event::JobExport);
    r.until("ikinci iş", Duration::from_secs(15), |a| {
        jobs(a).len() == 2
    });
    let second = jobs(&r.app)[0].clone();
    assert_ne!(second.id, first.id);
    r.cloud(Event::JobStop(second.id.clone()));
    r.until("durdurma", Duration::from_secs(40), |a| over(a, 2));
    let list = jobs(&r.app);
    assert!(
        matches!(
            list[0].state,
            ServerJobState::Cancelled | ServerJobState::Succeeded
        ),
        "{:?}",
        list[0]
    );
    r.shot("isler-04-durduruldu");

    // 4b. İşlemler on the server (docs/adr/0559): the tool's window asks for a job, a worker of `kentosd serve` runs
    // the tool in a child process, its result is committed to the project in the job's finish and comes back to this
    // drawing as another editor's change does.
    r.cloud(Event::Close);
    let areas: Vec<Slot> = r
        .app
        .document
        .as_ref()
        .expect("the open project")
        .model
        .entities()
        .filter(|e| matches!(e, Entity::Polygon(_)))
        .map(|e| Slot(e.base().id))
        .collect();
    assert!(!areas.is_empty(), "the sample has parcels");
    r.app.selection.set(areas.iter().copied());
    r.send(Message::Run("processing.run.attributes.calculate"));
    r.send(Message::Gis(gis::Event::Processing(
        crate::processing::Event::Target("server".into()),
    )));
    r.send(Message::Gis(gis::Event::Processing(
        crate::processing::Event::Run,
    )));
    r.until("iş istendi", Duration::from_secs(20), |a| {
        matches!(
            a.gis.processing.dialog.as_ref().map(|w| &w.status),
            Some(crate::processing::RunStatus::Asked(text)) if text.starts_with("Sunucu işi istendi")
        )
    });
    r.shot("isler-05-islem-istendi");
    r.send(Message::Gis(gis::Event::Processing(
        crate::processing::Event::ServerJobs,
    )));
    r.until("işlem işi", Duration::from_secs(90), |a| {
        let list = jobs(a);
        list.len() == 3 && list[0].state.is_over() && list[0].kind == "project.processing"
    });
    let ran = jobs(&r.app).remove(0);
    assert_eq!(ran.state, ServerJobState::Succeeded, "{:?}", ran.error);
    let result: kentos_commands::ProcessingJobResult =
        serde_json::from_value(ran.result.clone().expect("a result")).expect("its result");
    assert_eq!(result.tool, "attributes.calculate");
    assert!(
        result.changed >= 1 && result.revision.is_some(),
        "{result:?}"
    );
    assert!(result.usage.peak_memory_mb > 1.0, "{:?}", result.usage);
    r.until("proje değişti", Duration::from_secs(40), |a| {
        a.document.as_ref().is_some_and(|d| {
            d.model
                .entities()
                .any(|e| e.base().attrs.contains_key("Hesap alanı"))
        })
    });
    r.shot("isler-06-islem-bitti");

    // 5. The app is closed; a new one finds the jobs where the server kept them.
    drop(r);
    let mut r = Runner::new(app(&dir, &api));
    sign_in(&mut r, &password, None);
    r.send(Message::Run("cloud.open"));
    r.until("katalog", Duration::from_secs(10), |a| {
        a.cloud.catalog.as_ref().is_some_and(|c| !c.loading())
    });
    r.cloud(Event::CatalogPick(project.clone()));
    r.cloud(Event::CatalogTab(Tab::Jobs));
    r.until("işler yeniden", Duration::from_secs(15), |a| {
        jobs(a).len() == 3
    });
    assert_eq!(
        jobs(&r.app)
            .iter()
            .map(|j| j.id.clone())
            .collect::<Vec<_>>(),
        vec![ran.id.clone(), second.id.clone(), first.id.clone()]
    );
    r.shot("isler-07-yeniden-acildi");

    // 6. What this run made goes: to the trash and removed for good.
    r.cloud(Event::CatalogTab(Tab::Info));
    r.cloud(Event::CatalogAct(crate::cloud::catalog_actions::Act::Trash));
    r.cloud(Event::CatalogAnswer(true));
    r.until("çöpe taşıma", Duration::from_secs(30), |a| {
        a.cloud.catalog.as_ref().is_some_and(|c| {
            c.status
                .as_ref()
                .is_some_and(|s| s.text.ends_with("çöp kutusuna taşındı."))
        })
    });
    r.cloud(Event::CatalogView(crate::cloud::catalog::List::View(
        kentos_commands::CatalogView::Trash,
    )));
    r.until("çöp kutusu", Duration::from_secs(15), |a| {
        a.cloud
            .catalog
            .as_ref()
            .is_some_and(|c| !c.loading() && c.projects.iter().any(|p| p.id == project))
    });
    r.cloud(Event::CatalogPick(project.clone()));
    r.cloud(Event::CatalogAct(crate::cloud::catalog_actions::Act::Purge));
    r.cloud(Event::CatalogAnswer(true));
    r.until("kalıcı silme", Duration::from_secs(30), |a| {
        last(a).contains("kalıcı olarak silindi")
    });
    server_work_live(&mut r, &name);
}

/// An atlas and a file import as jobs on the server (docs/adr/0561): the atlas project (a few parcels, a sheet with an
/// atlas) is made on the server, the atlas window asks for the pages with the pin of its preview (a project the server
/// keeps is the state the preview showed, so the pages are made), the PDF is downloaded from the Sunucu işleri tab; then a
/// GeoPackage of another system is taken in with Projenin sistemine çevir, the project grows by its objects and the job's
/// result says what came in.
fn server_work_live(r: &mut Runner, name: &str) {
    use crate::cloud::catalog::Tab;
    use crate::exchange::server_work::Event as W;
    use crate::exchange::{Event as Exchange, Window};
    use kentos_commands::ServerJobState;

    let jobs = |a: &App| -> Vec<kentos_commands::ServerJob> {
        a.cloud
            .catalog
            .as_ref()
            .map(|c| c.jobs.list().to_vec())
            .unwrap_or_default()
    };
    let asked = |a: &App| {
        matches!(
            &a.exchange,
            Some(Window::ServerWork(s)) if s.job.is_some()
        )
    };
    let snapshot = kentos_kcad::decode(include_bytes!(
        "../../../../../fixtures/server-jobs/v1/atlas.kcad"
    ))
    .expect("the atlas project reads");
    let doc = crate::document::Document::from_v2(snapshot, None).expect("opens");
    upload_document(
        r,
        &format!("{name} atlas"),
        ProjectStorage::Database,
        doc,
        None,
    );

    // 7. Atlası sunucuda yap: the preview's pin goes with the job.
    r.send(Message::Run("file.export.atlas"));
    r.until("atlas penceresi", Duration::from_secs(20), |a| {
        matches!(a.exchange, Some(Window::AtlasExport(_)))
    });
    let work = match &r.app.exchange {
        Some(Window::AtlasExport(s)) => App::atlas_server_work(s),
        _ => None,
    }
    .expect("the atlas window with a preview");
    r.send(Message::Exchange(Box::new(Exchange::ServerWork(W::Open(
        Box::new(work),
    )))));
    r.shot("isler-08-atlas-pencere");
    r.send(Message::Exchange(Box::new(Exchange::ServerWork(W::Send))));
    r.until("atlas işi istendi", Duration::from_secs(30), asked);
    r.shot("isler-09-atlas-istendi");
    r.send(Message::Exchange(Box::new(Exchange::ServerWork(W::Jobs))));
    r.until("atlas işi bitti", Duration::from_secs(180), |a| {
        let list = jobs(a);
        list.len() == 1 && list[0].state.is_over()
    });
    let atlas = jobs(&r.app).remove(0);
    assert_eq!(atlas.state, ServerJobState::Succeeded, "{:?}", atlas.error);
    assert_eq!(atlas.kind, "project.atlas");
    let result: kentos_commands::ProjectAtlasResult =
        serde_json::from_value(atlas.result.clone().expect("a result")).expect("its result");
    assert_eq!(result.pages, 6, "{result:?}");
    assert!(result.withheld.iter().any(|f| f == "Malik"), "{result:?}");
    r.shot("isler-10-atlas-bitti");
    let pdf = run_dir().join("jobs-live").join("atlas.pdf");
    r.app.picker = crate::app::Picker::File(pdf.clone());
    r.cloud(Event::JobDownload(atlas.clone()));
    r.until("pdf indirme", Duration::from_secs(30), |a| {
        last(a).contains(" indirildi: ")
    });
    let bytes = std::fs::read(&pdf).expect("the PDF was written");
    assert!(bytes.starts_with(b"%PDF-"));
    assert_eq!(
        kentos_cloud::api::hex_sha256(&bytes),
        atlas.artifact.as_ref().expect("a file").sha256
    );
    r.app.picker = crate::app::Picker::Dialog;
    r.cloud(Event::Close);

    // 8. Sunucuya içe aktar: a GeoPackage in another coordinate system, moved into the project's.
    let before = r.app.document.as_ref().expect("open").model.len();
    r.app.picker =
        crate::app::Picker::File(repo().join("fixtures/geopackage/v1/kentos-synced-wgs84.gpkg"));
    r.send(Message::Run("file.import.gpkg"));
    r.until("GeoPackage penceresi", Duration::from_secs(20), |a| {
        matches!(a.exchange, Some(Window::Gpkg(_)))
    });
    r.send(Message::Exchange(Box::new(Exchange::Gpkg(
        crate::exchange::gpkg::Event::Reproject,
    ))));
    let work = match &r.app.exchange {
        Some(Window::Gpkg(s)) => Some(App::gpkg_server_work(s)),
        _ => None,
    }
    .expect("the GeoPackage window");
    r.send(Message::Exchange(Box::new(Exchange::ServerWork(W::Open(
        Box::new(work),
    )))));
    r.shot("isler-11-ice-aktar-pencere");
    r.send(Message::Exchange(Box::new(Exchange::ServerWork(W::Send))));
    r.until("içe aktarma istendi", Duration::from_secs(60), asked);
    r.shot("isler-12-ice-aktar-istendi");
    r.send(Message::Exchange(Box::new(Exchange::ServerWork(W::Jobs))));
    r.cloud(Event::CatalogTab(Tab::Jobs));
    r.until("içe aktarma bitti", Duration::from_secs(120), |a| {
        let list = jobs(a);
        list.len() == 2 && list[0].state.is_over()
    });
    let import = jobs(&r.app).remove(0);
    assert_eq!(import.kind, "project.import");
    assert_eq!(
        import.state,
        ServerJobState::Succeeded,
        "{:?}",
        import.error
    );
    let result: kentos_commands::ProjectImportResult =
        serde_json::from_value(import.result.clone().expect("a result")).expect("its result");
    assert_eq!(result.command, "file.import.gpkg");
    assert!(result.added > 0 && result.revision.is_some(), "{result:?}");
    r.until("proje büyüdü", Duration::from_secs(40), |a| {
        a.document.as_ref().is_some_and(|d| d.model.len() > before)
    });
    r.shot("isler-13-ice-aktar-bitti");
}
