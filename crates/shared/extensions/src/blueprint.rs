//! `extension.blueprint` (docs/adr/8057 §19): a new extension's working folder, valid by
//! construction (`verify` passes it without a problem or a warning), with one small example of each contribution
//! asked for: a command that reads the layers, an audit rule with a fix and its examples (`kentos kek test` runs them,
//! §75), a drawing tool and a panel. An agent or a person grows it from there.
//!
//! KentOS gives the files; the caller writes them (an agent's read-only tool writes nothing). The Python project has
//! no dependency and its lock is uv's own for that (uv 0.11): adding a library is `uv add` in the folder, which writes
//! both files again.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::manifest::{Module, is_extension_id};

/// What the new extension is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    /// Its reverse-domain id (`tr.belediye.mezarlik`).
    pub id: String,
    /// Its name for people.
    pub name: String,
    /// One sentence: what it does.
    pub summary: String,
    /// A vertical extension opens its own ribbon tab; a utility adds tools to KentOS's.
    pub vertical: bool,
    /// The program it is for.
    pub module: Module,
    pub contributions: Vec<Contribution>,
}

/// A contribution the blueprint gives an example of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Contribution {
    Command,
    Audit,
    DrawingTool,
    /// A panel (`ui/nesne-ara.panel.json`, docs/adr/8057 §24) whose button runs a search command.
    Panel,
}

impl Contribution {
    /// Its name in an agent's call (`command`, `audit`, `drawingTool`, `panel`).
    pub fn parse(name: &str) -> Option<Contribution> {
        match name {
            "command" => Some(Contribution::Command),
            "audit" => Some(Contribution::Audit),
            "drawingTool" => Some(Contribution::DrawingTool),
            "panel" => Some(Contribution::Panel),
            _ => None,
        }
    }

    pub const ALL: [Contribution; 4] = [
        Contribution::Command,
        Contribution::Audit,
        Contribution::DrawingTool,
        Contribution::Panel,
    ];
}

/// The folder's files (path → text), or why the ask cannot be made one.
pub fn blueprint(ask: &Ask) -> Result<BTreeMap<String, String>, String> {
    if !is_extension_id(&ask.id) {
        return Err(format!(
            "“{}” bir eklenti kimliği değil: ters alan adı, küçük harf, en az iki parça (tr.belediye.mezarlik).",
            ask.id
        ));
    }
    let name = ask.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err("Eklentinin adı boş olamaz ve en çok 80 karakterdir.".to_owned());
    }
    let summary = ask.summary.trim();
    if summary.is_empty() || summary.chars().count() > 200 {
        return Err("Özet boş olamaz ve en çok 200 karakterdir (tek cümle).".to_owned());
    }
    let mut asked = ask.contributions.clone();
    asked.sort();
    asked.dedup();
    if asked.is_empty() {
        return Err("En az bir katkı seçin: command, audit, drawingTool, panel.".to_owned());
    }
    let last = ask.id.rsplit('.').next().unwrap_or("eklenti");
    let package = last.replace('-', "_");
    let has = |c: Contribution| asked.contains(&c);
    let module = ask.module.id();

    let mut entrypoints = serde_json::Map::new();
    let mut capabilities = Vec::new();
    let mut items = Vec::new();
    let mut commands = Vec::new();
    let mut python = vec![HEADER.replace("{NAME}", name)];
    let mut files = BTreeMap::new();
    if has(Contribution::Command) {
        commands.push(
            json!({ "id": "katman-listesi", "title": "Katman listesi", "handler": format!("{package}.logic:katman_listesi") }),
        );
        capabilities.push(json!({ "id": "document.read", "scope": "current-project",
                                  "reason": "Açık çizimin katmanlarını ve nesne sayılarını okur." }));
        items.push(
            json!({ "command": "katman-listesi", "size": "large", "icon": "assets/eklenti.svg" }),
        );
        python.push(COMMAND.to_owned());
    }
    if has(Contribution::Audit) {
        entrypoints.insert(
            "audits".into(),
            json!([{ "id": "adsiz", "title": "Adsız nesneler", "domain": module, "handler": format!("{package}.logic:adsiz"),
                     "examples": "audits/adsiz.examples.json" }]),
        );
        // Its examples (docs/adr/8057 §75): what it is given and the findings it must give; kentos kek test runs them.
        files.insert(
            "audits/adsiz.examples.json".to_owned(),
            pretty(&json!({
                "format": "kentos.auditExamples", "schemaVersion": 1,
                "examples": [{
                    "title": "Adsız nesne bulunur, düzeltmesi ad yazar",
                    "features": [
                        { "layer": "nesne", "geometry": { "type": "Point", "coordinates": [0.0, 0.0] },
                          "attrs": { "ad": "Çeşme" } },
                        { "layer": "nesne", "geometry": { "type": "Point", "coordinates": [10.0, 0.0] } }
                    ],
                    "expect": { "count": 1, "has": [{ "severity": "info", "feature": 1, "fix": "cad.entities.set" }] }
                }]
            })),
        );
        capabilities.push(json!({ "id": "audit.provider", "scope": "plugin-owned",
                                  "reason": "Adı olmayan nesneleri bulur ve ad yazan bir düzeltme önerir." }));
        items.push(json!({ "audit": "adsiz", "size": "large", "icon": "assets/eklenti.svg" }));
        python.push(AUDIT.to_owned());
    }
    let panel = has(Contribution::Panel);
    if panel {
        // A declared panel whose button runs a command with the panel's values (docs/adr/8057 §24).
        commands.push(
            json!({ "id": "nesne-ara", "title": "Nesne ara", "handler": format!("{package}.logic:nesne_ara") }),
        );
        entrypoints.insert(
            "panels".into(),
            json!([{ "id": "nesne-paneli", "title": "Nesne ara", "side": "right", "definition": "ui/nesne-ara.panel.json" }]),
        );
        capabilities.push(json!({ "id": "ui.panel", "scope": "plugin-owned",
                                  "reason": "Nesne arama panelini sağdaki Eklenti sekmesine ekler." }));
        if !capabilities.iter().any(|c| c["id"] == "document.read") {
            capabilities.push(json!({ "id": "document.read", "scope": "current-project",
                                      "reason": "Açık çizimin nesnelerini okur (panelin araması)." }));
        }
        let definition = json!({
            "format": crate::ui_panel::FORMAT,
            "schemaVersion": crate::ui_panel::VERSION,
            "title": "Nesne ara",
            "body": [
                { "type": "text", "text": "Bir özniteliğinde aranan geçen nesneleri listeler; satıra tıklamak nesneyi gösterir." },
                { "type": "textField", "id": "sorgu", "label": "Aranan", "placeholder": "ad, no …" },
                { "type": "layerPicker", "id": "katman", "label": "Katman" },
                { "type": "fieldPicker", "id": "alan", "label": "Alan", "layer": "katman" },
                { "type": "button", "id": "ara", "label": "Ara", "command": "nesne-ara", "table": "sonuc", "primary": true },
                { "type": "table", "id": "sonuc", "label": "Bulunanlar" }
            ]
        });
        files.insert("ui/nesne-ara.panel.json".to_owned(), pretty(&definition));
        python.push(PANEL.to_owned());
    }
    if !commands.is_empty() {
        entrypoints.insert("commands".into(), Value::Array(commands));
    }
    let drawing_tool = has(Contribution::DrawingTool);
    if drawing_tool {
        entrypoints.insert(
            "drawingTools".into(),
            json!([{ "id": "isaret-koy", "title": "İşaret koy", "capture": "point", "handler": format!("{package}.logic:isaret_koy") }]),
        );
        capabilities.push(json!({ "id": "drawingTool", "scope": "plugin-owned",
                                  "reason": "Çizime “İşaret koy” aracını ekler." }));
        items.push(
            json!({ "drawingTool": "isaret-koy", "size": "large", "icon": "assets/eklenti.svg" }),
        );
        python.push(MAP_TOOL.to_owned());
    }
    if panel {
        items.push(json!({ "panel": "nesne-paneli", "size": "large", "icon": "search" }));
    }
    // Reading and writing the drawing: one capability, the stronger when anything writes.
    if drawing_tool {
        capabilities.retain(|c| c["id"] != "document.read");
        capabilities.insert(
            0,
            json!({ "id": "document.write", "scope": "current-project",
                    "reason": "Açık çizimi okur; araçla gösterilen yere işaret yazar." }),
        );
    }
    let mut contributions = serde_json::Map::new();
    if ask.vertical && !items.is_empty() {
        capabilities.push(json!({ "id": "ui.ribbonTab", "scope": "plugin-owned",
                                  "reason": format!("{name} sekmesini açar.") }));
        contributions.insert(
            "ribbonTabs".into(),
            json!([{ "id": last, "label": name, "module": module, "panels": [{ "label": name, "items": items }] }]),
        );
    }
    let mut manifest = json!({
        "format": "kentos.extension",
        "schemaVersion": 1,
        "id": ask.id,
        "version": "0.1.0",
        "name": name,
        "icon": "assets/eklenti.svg",
        "summary": summary,
        "authors": [name],
        "license": "MIT",
        "licenseFile": "LICENSE",
        "changelogFile": "CHANGELOG.md",
        "kind": if ask.vertical { "vertical" } else { "utility" },
        "modules": [module],
        "runtimes": ["desktop"],
        "compatibility": {
            "sdkProtocol": { "min": 1, "max": 1 },
            "kentos": { "min": "0.1.0" },
            "operatingSystems": ["windows", "macos", "linux"]
        },
        "python": { "projectFile": "pyproject.toml", "lockFile": "uv.lock" },
        "entrypoints": Value::Object(entrypoints),
        "requestedCapabilities": capabilities,
    });
    if !contributions.is_empty() {
        manifest["contributions"] = Value::Object(contributions);
    }
    files.insert("manifest.json".to_owned(), pretty(&manifest));
    files.insert(format!("src/{package}/__init__.py"), String::new());
    files.insert(format!("src/{package}/logic.py"), python.concat());
    // Its own tests (docs/adr/8057 §87): `kentos kek test`, Örnekleri çalıştır and an agent's trial run them with
    // Python's unittest in its environment.
    files.insert("tests/test_logic.py".to_owned(), tests(&package));
    files.insert("pyproject.toml".to_owned(), pyproject(last, name));
    files.insert("uv.lock".to_owned(), lock(last));
    files.insert("assets/eklenti.svg".to_owned(), ICON.to_owned());
    files.insert(
        "CHANGELOG.md".to_owned(),
        format!("# Değişiklikler\n\n## 0.1.0\n\n- İlk sürüm: {summary}\n"),
    );
    files.insert("LICENSE".to_owned(), mit(name));
    Ok(files)
}

fn pretty(v: &Value) -> String {
    let mut text = serde_json::to_string_pretty(v).unwrap_or_default();
    text.push('\n');
    text
}

/// The three systems the manifest names, as uv resolves for them (`compatibility.operatingSystems`).
const ENVIRONMENTS: &str = "    \"sys_platform == 'win32' and platform_machine == 'AMD64'\",\n    \"sys_platform == 'darwin' \
                            and platform_machine == 'arm64'\",\n    \"sys_platform == 'linux' and platform_machine == \
                            'x86_64'\",\n";

fn pyproject(project: &str, name: &str) -> String {
    format!(
        "# {name} eklentisinin Python tarafı. Kütüphaneleri eklentinin kilidi seçer, KentOS değil: `uv add <paket>` \
         bu dosyayı ve uv.lock'u yazar.\n[project]\nname = \"{project}\"\nversion = \"0.1.0\"\ndescription = \"{name} \
         eklentisinin işlevleri\"\nrequires-python = \">=3.12,<3.14\"\ndependencies = []\n\n[tool.uv]\n# Yeni yayımlanan \
         sürüm kilide bir hafta sonra girer: yeni kaydedilmiş bir taklit paket o arada fark edilir.\nexclude-newer = \
         \"7 days\"\nenvironments = [\n{ENVIRONMENTS}]\nrequired-environments = [\n{ENVIRONMENTS}]\n"
    )
}

/// uv's lock for a project without dependencies (uv 0.11, the three systems, a week's cooling: docs/adr/8057 §83).
fn lock(project: &str) -> String {
    let markers = "    \"platform_machine == 'AMD64' and sys_platform == 'win32'\",\n    \"platform_machine == 'arm64' and \
                   sys_platform == 'darwin'\",\n    \"platform_machine == 'x86_64' and sys_platform == 'linux'\",\n";
    format!(
        "version = 1\nrevision = 3\nrequires-python = \">=3.12, <3.14\"\nresolution-markers = [\n{markers}]\n\
         supported-markers = [\n{markers}]\nrequired-markers = [\n{markers}]\n\n[options]\nexclude-newer = \
         \"0001-01-01T00:00:00Z\" # This has no effect and is included for backwards compatibility when using \
         relative exclude-newer values.\nexclude-newer-span = \"P7D\"\n\n[[package]]\nname = \"{project}\"\n\
         version = \"0.1.0\"\nsource = {{ virtual = \".\" }}\n"
    )
}

pub(crate) const ICON: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" fill=\"none\" \
                    stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n  \
                    <rect x=\"3\" y=\"3\" width=\"14\" height=\"14\" rx=\"2\"/>\n  <path d=\"M7 10h6M10 7v6\"/>\n</svg>\n";

fn mit(holder: &str) -> String {
    format!(
        "MIT License\n\nCopyright (c) {holder}\n\nPermission is hereby granted, free of charge, to any person obtaining \
         a copy of this software and associated documentation files (the \"Software\"), to deal in the Software \
         without restriction, including without limitation the rights to use, copy, modify, merge, publish, \
         distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is \
         furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission \
         notice shall be included in all copies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED \
         \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF \
         MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR \
         COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT \
         OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE \
         SOFTWARE.\n"
    )
}

const HEADER: &str = r#""""{NAME} eklentisinin işlevleri (KentOS eklenti iskeleti).

Her işlev manifestteki yerel kimliğiyle işaretlidir: KentOS onu yalnız çağrıldığında, eklentinin kendi sürecinde ve
kendi Python ortamında çalıştırır. Örnekleri isteğinize göre değiştirin; her adımda `kentos kek verify` ile doğrulayın.
"""

from kentos import ext
"#;

const COMMAND: &str = r#"

@ext.command("katman-listesi")
def katman_listesi(ctx: ext.CommandContext) -> ext.CommandResult:
    """Nesnesi olan her katman ve nesne sayısı: çizimi okuyan bir komutun örneği."""
    if ctx.doc is None:
        return ctx.message("Açık çizim yok.")
    satirlar = []
    yigin = list(ctx.doc.layers())
    while yigin:
        dugum = yigin.pop(0)
        yigin.extend(dugum.children)
        if dugum.type != "layer":
            continue
        sayi = len(list(ctx.doc.entities(layer=dugum.id)))
        if sayi:
            satirlar.append({"katman": dugum.name, "nesne": sayi})
    return ctx.report(satirlar, title="Katman listesi", message=f"{len(satirlar)} katmanda nesne var.")
"#;

const AUDIT: &str = r#"

@ext.audit("adsiz")
def adsiz(facts: ext.GisAuditFacts) -> list[ext.AuditFinding]:
    """"ad" özniteliği boş her nesne bir bilgi bulgusu; düzeltmesi bir ad yazar: bir denetim kuralının örneği
    (katmanlar veri olarak gelir, kural yazamaz)."""
    bulgular = []
    for nesne in facts.all_features():
        if nesne.attrs.get("ad"):
            continue
        bulgular.append(
            ext.AuditFinding(
                message=f"{nesne.layer} katmanında adsız bir nesne.",
                severity="info",
                feature_id=nesne.id,
                fix=ext.SemanticFix(
                    title="Ad yaz",
                    command="cad.entities.set",
                    args={"uids": [nesne.id], "operation": "attributes", "attrs": {"ad": "adsız"}},
                ),
            )
        )
    return bulgular
"#;

/// The package's own tests (docs/adr/8057 §87): its code imports.
fn tests(package: &str) -> String {
    format!(
        "\"\"\"Eklentinin kendi sınamaları: `kentos kek test`, Örnekleri çalıştır ve ajanın denemesi onları eklentinin \
         ortamında Python'un\nunittest'iyle çalıştırır (kod src'den). Sınamalar unittest.TestCase sınıfında yazılır.\"\"\"\n\n\
         import unittest\n\nfrom {package} import logic\n\n\nclass Mantik(unittest.TestCase):\n    def test_kod_yuklenir(self):\n        \
         self.assertTrue(hasattr(logic, \"ext\"))\n\n\nif __name__ == \"__main__\":\n    unittest.main()\n"
    )
}

const PANEL: &str = r#"

@ext.command("nesne-ara")
def nesne_ara(ctx: ext.CommandContext) -> ext.CommandResult:
    """"Nesne ara" panelinin düğmesi: bir özniteliğinde aranan geçen nesneleri listeler (en çok 500). Panelin değerleri
    ctx.params'tadır: sorgu, katman (seçilen katmanın kimliği; None: bütün katmanlar) ve alan (o katmanın seçilen
    alanının adı; None: bütün öznitelikler). Satırın uid'i, satıra tıklanınca nesneyi gösterir (sütun olarak
    görünmez)."""
    if ctx.doc is None:
        return ctx.message("Açık çizim yok.")
    sorgu = str(ctx.params.get("sorgu") or "").strip().casefold()
    katman, alan = ctx.params.get("katman"), ctx.params.get("alan")
    satirlar = []
    for kayit in ctx.doc.entities(layer=katman) if katman else ctx.doc.entities():
        ctx.check()
        oznitelikler = dict(getattr(kayit.entity, "attrs", None) or {})
        bakilan = [oznitelikler.get(alan, "")] if alan else list(oznitelikler.values())
        if sorgu and not any(sorgu in str(deger).casefold() for deger in bakilan):
            continue
        yazi = ", ".join(f"{ad}={deger}" for ad, deger in oznitelikler.items())
        satirlar.append({"uid": kayit.uid, "tür": kayit.entity.kind, "öznitelikler": yazi or "—"})
        if len(satirlar) == 500:
            break
    return ctx.report(satirlar, title="Nesne ara", message=f"{len(satirlar)} nesne bulundu.")
"#;

const MAP_TOOL: &str = r#"

@ext.drawing_tool("isaret-koy")
def isaret_koy(ctx: ext.DrawingToolContext, sekil: ext.Shape) -> ext.CommandResult:
    """Kullanıcının gösterdiği noktaya bir işaret yazar: bir çizim aracının örneği (şekli KentOS çizer, kod
    yerleştirir)."""
    return ctx.add_feature("taslak", sekil, {"ad": "işaret"})
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::Limits;

    fn ask(vertical: bool, contributions: &[Contribution]) -> Ask {
        Ask {
            id: "tr.belediye.mezarlik-bilgi".into(),
            name: "Mezarlık bilgi".into(),
            summary: "Mezarlık yapılarını listeler ve denetler.".into(),
            vertical,
            module: Module::Mimari,
            contributions: contributions.to_vec(),
        }
    }

    fn bytes(files: &BTreeMap<String, String>) -> BTreeMap<String, Vec<u8>> {
        files
            .iter()
            .map(|(k, v)| (k.clone(), v.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn every_blueprint_passes_verify_without_a_problem_or_a_warning() {
        let mut asks: Vec<Ask> = Contribution::ALL
            .iter()
            .flat_map(|c| [ask(true, &[*c]), ask(false, &[*c])])
            .collect();
        asks.push(ask(true, &Contribution::ALL));
        asks.push(ask(false, &Contribution::ALL));
        for a in asks {
            let files = blueprint(&a).expect("a blueprint");
            let v = crate::verify(&bytes(&files), &Limits::default());
            assert!(
                v.problems.is_empty(),
                "{:?}: {:#?}",
                a.contributions,
                v.problems
            );
            assert!(
                v.warnings.is_empty(),
                "{:?}: {:#?}",
                a.contributions,
                v.warnings
            );
            let m = v.manifest.expect("its manifest");
            assert_eq!(m.id, "tr.belediye.mezarlik-bilgi");
            assert!(files.contains_key("src/mezarlik_bilgi/logic.py"));
        }
    }

    #[test]
    fn its_python_parses() {
        // The Python is checked by Python's own parser where a python3 is at hand (the SDK's tests run it).
        let files = blueprint(&ask(true, &Contribution::ALL)).unwrap();
        let logic = &files["src/mezarlik_bilgi/logic.py"];
        let Ok(out) = std::process::Command::new("python3")
            .args(["-I", "-c", "import ast, sys; ast.parse(sys.stdin.read())"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                use std::io::Write;
                child.stdin.take().unwrap().write_all(logic.as_bytes())?;
                child.wait_with_output()
            })
        else {
            return;
        };
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(logic.contains("@ext.drawing_tool(\"isaret-koy\")"));
    }

    #[test]
    fn a_wrong_ask_is_said() {
        let mut a = ask(true, &[Contribution::Command]);
        a.id = "Mezarlik".into();
        assert!(blueprint(&a).unwrap_err().contains("eklenti kimliği değil"));
        let mut a = ask(true, &[]);
        a.contributions.clear();
        assert!(blueprint(&a).unwrap_err().contains("En az bir katkı"));
        assert_eq!(
            Contribution::parse("drawingTool"),
            Some(Contribution::DrawingTool)
        );
        assert_eq!(Contribution::parse("panel"), Some(Contribution::Panel));
        assert_eq!(Contribution::parse("dialog"), None);
        assert_eq!(
            Contribution::parse("processing"),
            None,
            "what KentOS does not run has no example"
        );
    }
}
