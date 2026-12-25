//! An extension's audit rule run in its version's process (docs/adr/8057 §7, §75) against the SDK's own blueprint
//! installed in a registry of the tests' own, its environment's Python a stand-in for `kentos.ext_host` (the system's
//! Python 3 running a small script that speaks its lines): the rule's examples run as the desktop and `kentos kek test`
//! run them, the package's files checked before its code runs. Without a Python 3 the tests say so and pass.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use kentos_extension_host::{Choice, Grant, Options, Registry};
use kentos_extensions::audit_examples::AuditExample;
use kentos_extensions::blueprint::{Ask, Contribution, blueprint};
use kentos_extensions::manifest::Module;
use kentos_extensions::version::Version;
use kentos_python_env::extension::{self, Ready};
use kentos_python_env::process::Pool;
use kentos_python_env::python::Interpreter;
use serde_json::{Value, json};

use crate::examples::{self, Examples, Rule};
use crate::plan::{Library, Plan, Python, start_of};
use crate::run::run_in_pool;

const EXT: &str = "tr.ornek.denetim";

/// Speaks `kentos.ext_host`'s lines for an audit rule: a finding for the first object of each layer.
const STAND_IN: &str = include_str!("tests/stand_in.py");

/// A folder removed when dropped.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "kentos-eklenti-denetim-{name}-{}-{nanos}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("a folder");
        Temp(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        // The installed files are read-only: the registry's own removal.
        let _ = kentos_extension_host::store::remove_tree(&self.0);
    }
}

/// The system's Python 3; none without one.
fn python3() -> Option<PathBuf> {
    ["python3", "python"].into_iter().find_map(|name| {
        let ok = std::process::Command::new(name)
            .arg("-c")
            .arg("import sys; sys.exit(0 if sys.version_info >= (3, 8) else 1)")
            .status()
            .is_ok_and(|s| s.success());
        ok.then(|| PathBuf::from(name))
    })
}

/// The blueprint of an extension with one audit rule, installed: its registry and the rule's plan.
fn install(root: &Path, python_root: &Path, python: &Path) -> (Registry, Plan) {
    let files = blueprint(&Ask {
        id: EXT.into(),
        name: "Denetim".into(),
        summary: "Bir denetim kuralı.".into(),
        vertical: false,
        module: Module::Mimari,
        contributions: vec![Contribution::Audit],
    })
    .expect("a blueprint");
    let registry = install_files(root, python_root, python, &files);
    let audit = registry
        .manifest(EXT)
        .expect("installed")
        .entrypoints
        .audits[0]
        .clone();
    let plan = Plan::of(&registry, EXT, &audit.id, &audit.handler).expect("a plan");
    (registry, plan)
}

/// `files` (a working folder's, path → text) installed (everything granted, Python chosen) in `root`'s registry, its
/// environment in `python_root` with the stand-in as its Python. The registry.
fn install_files(
    root: &Path,
    python_root: &Path,
    python: &Path,
    files: &std::collections::BTreeMap<String, String>,
) -> Registry {
    let folder = root.with_extension("kaynak");
    for (path, text) in files {
        let at = folder.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let host = kentos_extensions::Host::this(Version::parse(env!("CARGO_PKG_VERSION")).unwrap());
    let mut registry = Registry::open(root, host, Options::default()).expect("a registry");
    let granted = kentos_extensions::Manifest::read(&files["manifest.json"])
        .unwrap()
        .capabilities()
        .into_iter()
        .collect();
    let choice = Choice {
        grant: Grant {
            capabilities: granted,
            python: true,
        },
        enable: true,
        replace_source: false,
    };
    registry
        .install_folder(&folder, &choice)
        .unwrap_or_else(|p| panic!("{p:#?}"));
    let package = registry.package_dir(EXT).expect("installed");
    // Its environment, as the desktop leaves a ready one: the stand-in is its Python. Installed from a working folder,
    // it is a development environment (docs/adr/8057 §97).
    let interpreter = Interpreter {
        version: "3.12.13".into(),
        path: python_root.join("yorumlayici/cpython-3.12/bin/python3.12"),
    };
    let key = extension::key_for(&package, "uv.lock", EXT, "0.1.0", &interpreter, &[])
        .unwrap()
        .for_development(true);
    let dir = extension::place(python_root, &key);
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join("host.py");
    std::fs::write(&script, STAND_IN).unwrap();
    let launcher = dir.join("python");
    std::fs::write(
        &launcher,
        format!(
            "#!/bin/sh\nexec \"{}\" -u \"{}\"\n",
            python.display(),
            script.display()
        ),
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755)).unwrap();
    let ready = Ready {
        format: "kentos.extension-env".into(),
        key,
        python: launcher,
        packages: Vec::new(),
        sdk: String::new(),
        made_at: 1,
    };
    std::fs::write(
        dir.join(extension::RECORD),
        serde_json::to_string(&ready).unwrap(),
    )
    .unwrap();
    registry
}

/// KentOS's Python as the tests give it: no uv runs.
fn given(python_root: &Path) -> Python {
    Python {
        interpreter: Interpreter {
            version: "3.12.13".into(),
            path: python_root.join("yorumlayici/cpython-3.12/bin/python3.12"),
        },
        root: python_root.to_path_buf(),
        uv: PathBuf::from("/yok/uv"),
    }
}

/// The rule run as its host runs it: the package's files checked, its process started when the pool has none.
fn run_rule(
    pool: &Arc<Pool>,
    plan: &Plan,
    python: &Python,
    invoke: Value,
) -> Result<Value, String> {
    let start = || {
        kentos_extension_host::verify_installed(&plan.source, &plan.digest)?;
        start_of(plan, python, Library::IfFound)
    };
    run_in_pool(
        pool,
        &plan.key(),
        plan,
        &start,
        invoke,
        Duration::from_secs(60),
        &|| false,
    )
}

/// A rule's examples run in its version's process, kept between them: each is given its drawing's measured facts, the
/// one whose finding is expected passes and the other says what came.
#[test]
fn a_rules_examples_run_in_its_versions_process() {
    let Some(python) = python3() else {
        eprintln!("Python 3 yok: sınama atlandı.");
        return;
    };
    let temp = Temp::new("calisir");
    let (root, python_root) = (temp.0.join("eklentiler"), temp.0.join("python"));
    let (_registry, plan) = install(&root, &python_root, &python);
    let pool = Arc::new(Pool::default());
    let example = |title: &str, count: u64| -> AuditExample {
        serde_json::from_value(json!({
            "title": title,
            "features": [{ "layer": "duvar-izi", "geometry": { "type": "Polygon",
                "coordinates": [[[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0], [0.0, 0.0]]] } }],
            "expect": { "count": count, "has": [{ "severity": "warning", "message": "12", "feature": 0 }] }
        }))
        .expect("an example")
    };
    let (own_pool, own_plan) = (Arc::clone(&pool), plan.clone());
    let given_python = given(&python_root);
    let rule = Rule {
        id: format!("ext.{EXT}.{}", plan.local),
        title: "Kural".into(),
        examples: vec![example("Bir alan", 1), example("İki bulgu", 2)],
        run: Box::new(move |invoke| run_rule(&own_pool, &own_plan, &given_python, invoke)),
    };
    let report = examples::run(
        &Examples {
            rules: vec![rule],
            ..Examples::default()
        },
        json!({ "kind": "examples" }),
        &AtomicBool::new(false),
    );
    assert_eq!(
        report["summary"], "2 örnekten 1 tanesi geçti, 1 tanesi kaldı.",
        "{report}"
    );
    assert_eq!(report["examples"][0]["status"], "passed", "{report}");
    assert_eq!(
        report["examples"][1]["problems"][0], "2 bulgu beklendi, 1 geldi",
        "{report}"
    );
    assert_eq!(pool.running().len(), 1, "one process for both, kept");
    pool.close_all();
}

/// The package's files are checked against their digest before its code starts, as the desktop's activation checks
/// them: a file changed after installing refuses the run, naming it.
#[test]
fn a_package_changed_after_installing_does_not_run() {
    let Some(python) = python3() else {
        eprintln!("Python 3 yok: sınama atlandı.");
        return;
    };
    let temp = Temp::new("degisti");
    let (root, python_root) = (temp.0.join("eklentiler"), temp.0.join("python"));
    let (_registry, plan) = install(&root, &python_root, &python);
    let changed = plan.source.join("src/denetim/logic.py");
    let mut permissions = std::fs::metadata(&changed).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    permissions.set_readonly(false);
    std::fs::set_permissions(&changed, permissions).unwrap();
    std::fs::write(&changed, "print('başka kod')\n").unwrap();
    let pool = Arc::new(Pool::default());
    let why = run_rule(
        &pool,
        &plan,
        &given(&python_root),
        json!({ "kind": "audit", "facts": {} }),
    )
    .expect_err("refused");
    assert!(
        why.contains("kurulduğu hâlinden farklı") && why.contains("src/denetim/logic.py"),
        "{why}"
    );
    assert_eq!(pool.running().len(), 0, "no process started");
}
