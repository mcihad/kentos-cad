// Dependency direction check (TODOS.md ARCH-01, docs/adr/0010): every Rust
// crate depends only in the allowed direction, and no runtime of another
// platform reaches it, not even through a dependency of a dependency.
//
// Each crate is checked on the target it is built for (the host) with
// `cargo tree`: the graph as Cargo builds it, features and
// target filters applied, normal and build dependencies (dev-dependencies do
// not ship). `cargo metadata`'s resolve is not used: it also lists optional
// dependencies no enabled feature asks for.
//
// A crate under a path no group claims stops the check: the first desktop,
// UI, renderer or native crate must be placed here deliberately.
//
//   node scripts/arch/deps.mjs      (runs at the end of pnpm rust:test)
import { execFileSync } from 'node:child_process';
import { relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const cargo = (args) => execFileSync('cargo', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 64 << 20, stdio: ['ignore', 'pipe', 'pipe'] });
const HOST = execFileSync('rustc', ['-vV'], { encoding: 'utf8' }).match(/^host: (.+)$/m)[1];

/**
 * Groups by path: the targets they are built for, the workspace groups they
 * may use, and the external crates (a name, or a prefix ending in `*`) that
 * must not appear anywhere below them. Paths not in use yet follow TODOS.md §2.1.
 * `formats`, when given, lists the kentos-formats features the group's graph may
 * enable: the viewer core's groups take none of its codecs (docs/adr/8054 §11), and
 * Cargo unites a crate's features over the whole graph, so one dependency that keeps
 * the defaults would bring every codec back.
 * `only`, when given, names the workspace crates the group's graph may reach at all: the numeric base reaches none
 * (docs/adr/9403 §4), the linear algebra base the numeric base alone (docs/adr/9406 §1).
 */
const RUNTIMES = ['tokio', 'sqlx*', 'axum*', 'hyper*', 'tower*', 'reqwest'];
const BROWSER = ['wasm-bindgen*', 'js-sys', 'web-sys'];
const DESKTOP = ['iced*', 'wgpu*', 'winit', 'naga'];
const GROUPS = [
  // The pinned DWG codec.
  // It may use only shared contracts/formats; no UI, runtime or browser reaches its native build (ADR 0580).
  { name: 'cad-codec', path: 'crates/native/dwg/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The numeric base under every other crate, and the linear algebra base over it alone. Listed before `shared`, whose
  // path contains them; the same group name, so every user of `shared` reaches them.
  { name: 'shared', path: 'crates/shared/num/', targets: [HOST], uses: ['shared'], only: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  { name: 'shared', path: 'crates/shared/linalg/', targets: [HOST], uses: ['shared'], only: ['kentos-num'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  { name: 'shared', path: 'crates/shared/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The native drawing document (docs/adr/0020): innermost native layer, pure like the shared
  // libraries but never built for the browser. Listed
  // before `native`, whose path contains it. Only the contracts and other shared libraries below it.
  { name: 'domain', path: 'crates/native/domain/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'], formats: [] },
  // The native product commands (docs/adr/0022): typed, versioned operations over the document.
  // Pure like the document: no interface, GPU, runtime or browser; the web runs its own
  // TypeScript handlers. Listed before `native`, whose path contains it.
  // Patlat's command writes a dimension's value as the project shows it (project's Format, docs/adr/0302): project is
  // a pure model over shared and domain, so the direction stays one way.
  // The style library and its .kstil file (docs/adr/0314 §3): pure over the shared libraries, under the product
  // commands (cad.library.edit) and the style page, which re-exports it. Listed before `style` and `native`.
  // GeoPackage (docs/adr/0502, plan/gis.md CBS-03): its own crate over SQLite (rusqlite, bundled; the owner's choice,
  // 17 Oct 2026). It knows the GeoPackage alone, no KentOS type; the product commands turn its rows into objects.
  // The data drivers' common ground (docs/adr/9100): pure, no database, runtime, network or interface. Each driver is
  // a group of its own over it; another database is one more group, nothing here changes. Listed before `native`.
  { name: 'data', path: 'crates/native/data/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  { name: 'geopackage', path: 'crates/native/geopackage/', targets: [HOST], uses: ['data'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The project database, .kcdb (docs/adr/9408): the drawing of a .kcad in the tables of an SQLite file, over the
  // project file codec (shared) and rusqlite, bundled as the GeoPackage crate has it. No runtime, network or interface.
  // Listed before `native`, whose path contains it.
  { name: 'kcdb', path: 'crates/native/kcdb/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The GeoPackage driver: kentos-data's traits over the GeoPackage crate's file (docs/adr/9100 §5).
  { name: 'data-gpkg', path: 'crates/native/data-gpkg/', targets: [HOST], uses: ['data', 'geopackage'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The PostGIS driver over sqlx with TLS on a runtime of its own (docs/adr/9100 §6): its tokio and sqlx come in only
  // through it.
  { name: 'data-postgis', path: 'crates/native/data-postgis/', targets: [HOST], uses: ['data'], forbid: ['axum*', 'hyper*', 'tower*', 'reqwest', ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // PostGIS as a bound layer's source (docs/adr/0505, plan/gis.md CBS-04): the product commands' TableProvider over
  // sqlx with TLS (the owner's choice, 17 Oct 2026), on a runtime of its own. The hosts register it (desktop, Python,
  // MCP); the product commands stay pure. Listed before `native`.
  // The bound-layer driver stands behind the data driver (plan/bakim.md BK-52): it takes the data driver's SQL spelling.
  { name: 'postgis', path: 'crates/native/postgis/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'project', 'stylelib', 'geopackage', 'data', 'data-postgis', 'launch'], forbid: ['axum*', 'hyper*', 'tower*', 'reqwest', ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // What KentOS Launcher and the programs it starts share (docs/adr/0800, 0801): module ids, the command line, the
  // recent files. serde alone: no drawing, window, runtime or browser. Listed before `native`.
  { name: 'launch', path: 'crates/native/launch/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  { name: 'stylelib', path: 'crates/native/style-library/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The read-only viewer core (plan/argon-tavsiye.md ADIM 08, docs/adr/8054 §8): objects' shapes, blocks, labels,
  // the spatial index, storeys' views, queries and measures, over the document, the project model (its coordinate
  // systems) and the shared libraries. No
  // command writes here; a viewer, a phone and the renderer take it without the authoring crates, the DWG or IFC
  // codecs or the schema generators. Listed before `native`.
  { name: 'scene-query', path: 'crates/native/scene-query/', targets: [HOST], uses: ['shared', 'domain', 'project'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys', 'schemars*'], formats: [] },
  { name: 'application', path: 'crates/native/application/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'geopackage', 'data', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The native tool session (docs/adr/0021): tools, prompts and typed input over the document;
  // a finished object goes through the product commands. Pure like the document: no Iced,
  // window system or GPU (the desktop feeds it input and draws its preview), no runtime, no
  // browser. Listed before `native`, whose path contains it.
  // The tool session opens a standard layer a tool writes to (parsel, kot) as a new project has it
  // (project's `standard_layer`, docs/adr/0067); project is a pure model over shared and domain.
  { name: 'interaction', path: 'crates/native/interaction/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'project', 'stylelib', 'geopackage', 'data', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The native processing tools (İşlemler, docs/PROCESSING.md): declared tools and models over
  // the document, run by the desktop, the headless host and the server. Listed before `native`.
  { name: 'processing', path: 'crates/native/processing/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'project', 'stylelib', 'geopackage', 'data', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The desktop's style engine page (docs/adr/0090): the style library, a layer's program for the
  // style core and the core's batches with their colours and images. Pure like the tool session:
  // no Iced, window system or GPU (the renderer draws what it gives). Listed before `native`.
  // The objects' shapes and labels through the read-only viewer core (docs/adr/8054 §8), never the authoring crates,
  // the DWG codec or GeoPackage: the renderer and a phone take it.
  { name: 'style', path: 'crates/native/style/', targets: [HOST], uses: ['shared', 'domain', 'project', 'scene-query', 'stylelib'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys', 'schemars*'], formats: [] },
  // A drawing on paper (docs/adr/0252): the sheet book's maps as vectors through the style
  // engine, the sheets' tables and legends, the PDF's faces; what the desktop's sheet PDF and the
  // headless host's share. Pure like the style engine it draws with. Listed before `native`.
  { name: 'plot', path: 'crates/native/plot/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'project', 'style', 'stylelib', 'geopackage', 'data', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // A drawing's project model (the coordinate system registry, a new project's content): pure
  // like the document, which it builds on. Listed before `native`.
  { name: 'project', path: 'crates/native/project/', targets: [HOST], uses: ['shared', 'domain'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'], formats: [] },
  // The headless command host (docs/adr/0130): a drawing without a window, its product commands
  // by name, the catalog, queries and files; what the Python SDK and the MCP server stand on.
  // Pure like the commands it runs. Listed before `native`.
  { name: 'headless', path: 'crates/native/headless/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'processing', 'project', 'style', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'standards', 'python-env', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The Python SDK's extension module (docs/adr/0131): the headless host under CPython. The one
  // native crate that uses pyo3. Listed before `native`.
  // `processing` for kentos.network (docs/adr/0209 §11): a network built from the drawing as the İşlemler tools build it.
  // `postgis` registers the PostGIS provider (docs/adr/0505): its tokio and sqlx come in only through it.
  // `extension-tools`: the user's extensions' headless tools offered at the first drawing (docs/adr/8057 §70).
  { name: 'python', path: 'crates/native/python/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'project', 'style', 'plot', 'headless', 'processing', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'extension-tools', 'extension-host', 'python-env', 'standards', 'launch'], forbid: ['axum*', 'hyper*', 'tower*', 'reqwest', ...BROWSER, ...DESKTOP, 'gdal*', 'proj', 'proj-sys'] },
  // The MCP server (docs/adr/0133, 0134): the headless host's tools over stdio, JSON-RPC by hand;
  // the server's commands through the desktop's cloud client (`native`). No UI, database or
  // server framework. Listed before `native`.
  // `extension-tools`: the user's extensions' headless tools offered at the program's start (docs/adr/8057 §70).
  { name: 'mcp', path: 'crates/native/mcp/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'processing', 'project', 'style', 'plot', 'headless', 'native', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'extension-host', 'extension-tools', 'python-env', 'standards', 'imza', 'launch'], forbid: ['axum*', ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The in-app AI agent's provider layer (docs/adr/8056 §4): agents, the providers' wire formats and a chat turn's tool
  // loop over HTTP, on a tokio runtime of its own. A pure network crate: no other KentOS crate (the desktop hands it the
  // tools' schemas and runs the tools), no UI, GPU, database, server framework or browser. Listed before `native`.
  // The extension registry (docs/adr/8057 §2): the shared package inspector over the user's file system; no window,
  // runtime, database or Python. Listed before `native`, whose path contains it; its users name it in `uses`.
  { name: 'extension-host', path: 'crates/native/extension-host/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys', 'sqlx*', 'rusqlite'] },
  { name: 'python-env', path: 'crates/native/python-env/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys', 'sqlx*', 'rusqlite'] },
  // The standards packages' Python rules asked from Rust (docs/adr/8075 §2.6): a process with JSON in and out. It asks
  // the installation where the packages are kept (`kentos_launch::install`, CLAUDE.md §26, docs/adr/9312).
  { name: 'standards', path: 'crates/native/standards/', targets: [HOST], uses: ['python-env', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys', 'sqlx*', 'rusqlite'] },
  // An extension's İşlemler tools in its own Python process (docs/adr/8057 §70): the registry, the processes and
  // İşlemler over the headless host, shared by the desktop and the headless hosts (MCP, Python). No window, runtime,
  // database or network; a host's entry point offers the tools, so the headless host itself stays pure. Listed before
  // `native`.
  { name: 'extension-tools', path: 'crates/native/extension-tools/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'processing', 'project', 'style', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'headless', 'extension-host', 'standards', 'python-env', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  { name: 'agent', path: 'crates/native/agent/', targets: [HOST], uses: [], forbid: ['sqlx*', 'rusqlite', 'libsqlite3-sys', 'tokio-postgres', 'postgres*', 'axum*', ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  { name: 'native', path: 'crates/native/', targets: [HOST], uses: ['shared', 'domain', 'native', 'imza'], forbid: ['sqlx*', 'axum*', ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The forms' guard (docs/adr/0411 §4) reads a project's `@` values as the desktop's document does: the pure
  // project model (`project`, over shared and domain) is the server's to use too.
  // `data`: the drivers' geometry and its WKB, the one codec a drawing object's PostGIS geometry travels in (docs/adr/9407
  // decision 31).
  { name: 'server', path: 'crates/server/', targets: [HOST], uses: ['shared', 'domain', 'project', 'native', 'server', 'imza', 'launch', 'data'], forbid: [...BROWSER, ...DESKTOP] },
  // The tool of a processing job runs in `jobrun`, a program of its own, so the server carries none of it (docs/adr/0559 §3).
  // An audit release's Python environment is made with the desktop's machinery (`python-env`, docs/adr/8057 §66).
  // `data` through the server's application (the one WKB codec, docs/adr/9407 decision 31).
  { name: 'api', path: 'apps/api/', targets: [HOST], uses: ['shared', 'domain', 'project', 'native', 'server', 'python-env', 'imza', 'launch', 'data'], forbid: [...BROWSER, ...DESKTOP] },
  // The process that runs one İşlemler tool for a server job (docs/adr/0559 §3): the headless host and the tools over
  // one project file; no database, no server framework. Listed before `native`'s catch-all like the headless host.
  // kentos, the command line (plan/eklenti.md ADIM 16): the extension packages' inspector and packer over the file
  // system and the user's registry; `kentos kek test` runs an extension's examples as the desktop runs them
  // (docs/adr/8057 §74), with the extension tools' crate and the headless host below it. No server, no window.
  { name: 'cli', path: 'apps/cli/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'processing', 'project', 'style', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'headless', 'extension-host', 'extension-tools', 'standards', 'python-env', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // An extension's audit rule runs in the Python the server prepared, through `kentos.ext_host` (`python-env`, docs/adr/8057 §42).
  { name: 'jobrun', path: 'apps/jobrun/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'processing', 'project', 'headless', 'style', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'python-env', 'standards', 'launch'], forbid: ['sqlx*', 'axum*', 'tokio*', ...BROWSER, ...DESKTOP, 'pyo3*', 'gdal*', 'proj', 'proj-sys'] },
  // The UI component library (docs/adr/0016): widgets, theme, icons; no domain, no runtime of its own.
  { name: 'ui', path: 'crates/ui/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, 'pyo3*'] },
  // KentOS İmza (docs/adr/9002): the signing core is pure (no runtime, browser or interface); the card's PKCS#11 bridge
  // links its native module; the local service is the only HTTP server; the window and the agent are Iced.
  { name: 'imza', path: 'crates/imza/core/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza', path: 'crates/imza/domain/', targets: [HOST], uses: ['imza'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza', path: 'crates/imza/audit/', targets: [HOST], uses: ['imza'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza', path: 'crates/imza/security/', targets: [HOST], uses: ['imza'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza', path: 'crates/imza/signature/', targets: [HOST], uses: ['imza'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza-pkcs11', path: 'crates/imza/pkcs11/', targets: [HOST], uses: ['imza'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza-api', path: 'crates/imza/api/', targets: [HOST], uses: ['imza'], forbid: [...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza-ui', path: 'crates/imza/ui/', targets: [HOST], uses: ['imza', 'ui'], forbid: [...RUNTIMES, ...BROWSER, 'pyo3*'] },
  { name: 'imza-service', path: 'apps/imza-service/', targets: [HOST], uses: ['imza', 'imza-api', 'imza-pkcs11'], forbid: [...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'imza-agent', path: 'apps/imza-agent/', targets: [HOST], uses: ['imza', 'imza-ui', 'ui'], forbid: ['axum*', ...BROWSER, 'pyo3*'] },
  // Sheet layouts on the desktop (docs/sheet/design.md §11): the UI components over the shared
  // sheet core. No drawing document, renderer or runtime of its own: the host paints the maps.
  { name: 'sheet-ui', path: 'crates/sheet-ui/', targets: [HOST], uses: ['shared', 'ui'], forbid: [...RUNTIMES, ...BROWSER, 'pyo3*'] },
  // The model viewer's component (docs/adr/8061 §3, docs/adr/8073 §2): the 3D scene, the tree, the details over the
  // viewer core, with the UI library and the 3D renderer. It talks to its host only through its messages: no drawing
  // document, product command, tool session or application (the single-window example's build keeps it so).
  { name: 'model-view-ui', path: 'crates/model-view-ui/', targets: [HOST], uses: ['shared', 'ui', 'render3d'], forbid: [...RUNTIMES, ...BROWSER, 'pyo3*'] },
  // The 3D scene's renderer (docs/adr/0910 §5, docs/adr/8073 §2): wgpu over the shared 3D core alone, so the 3D views
  // take it without the 2D drawing pipeline and its style engine. Listed before `render`, whose path contains it.
  { name: 'render3d', path: 'crates/render/scene3d/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, 'iced*', 'winit', 'pyo3*', 'schemars*'] },
  // The native renderer (docs/adr/0019): wgpu on the host's device, fed by the shared core.
  // No Iced or window system (the desktop app plugs it into Iced), no runtime, no browser.
  // It draws the style crate's batches (docs/adr/0090).
  // Through the style crate and the read-only viewer core (docs/adr/8054 §8): no authoring crate, DWG codec, GeoPackage
  // or schema generator.
  { name: 'render', path: 'crates/render/', targets: [HOST], uses: ['shared', 'domain', 'project', 'scene-query', 'style', 'stylelib', 'render3d'], forbid: [...RUNTIMES, ...BROWSER, 'iced*', 'winit', 'pyo3*', 'schemars*'], formats: [] },
  // Desktop programs: Iced's executor may be tokio; no server framework, no browser bindings.
  // The desktop's Python console (docs/adr/0132) answers its script's requests through the
  // headless host's `rpc`; the Python itself runs in a process of its own, never in the app.
  { name: 'desktop', path: 'apps/desktop/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'interaction', 'processing', 'project', 'headless', 'native', 'ui', 'render', 'style', 'sheet-ui', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'imza', 'imza-pkcs11', 'imza-ui', 'launch', 'agent', 'extension-host', 'python-env', 'extension-tools', 'render3d', 'model-view-ui', 'standards'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  // A module's desktop package (docs/adr/9199 §3.1): the core alone, never another module's package.
  { name: 'desktop-module', path: 'apps/desktop-map/', targets: [HOST], uses: ['desktop', 'cad-codec', 'shared', 'domain', 'application', 'scene-query', 'interaction', 'processing', 'project', 'headless', 'native', 'ui', 'render', 'style', 'sheet-ui', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'imza', 'imza-pkcs11', 'imza-ui', 'launch', 'agent', 'extension-host', 'python-env', 'extension-tools', 'render3d', 'model-view-ui', 'standards'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  { name: 'desktop-module-arch', path: 'apps/desktop-arch/', targets: [HOST], uses: ['desktop', 'cad-codec', 'shared', 'domain', 'application', 'scene-query', 'interaction', 'processing', 'project', 'headless', 'native', 'ui', 'render', 'style', 'sheet-ui', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'imza', 'imza-pkcs11', 'imza-ui', 'launch', 'agent', 'extension-host', 'python-env', 'extension-tools', 'render3d', 'model-view-ui', 'standards'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  { name: 'desktop-module-cbs', path: 'apps/desktop-cbs/', targets: [HOST], uses: ['desktop', 'cad-codec', 'shared', 'domain', 'application', 'scene-query', 'interaction', 'processing', 'project', 'headless', 'native', 'ui', 'render', 'style', 'sheet-ui', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'imza', 'imza-pkcs11', 'imza-ui', 'launch', 'agent', 'extension-host', 'python-env', 'extension-tools', 'render3d', 'model-view-ui', 'standards'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  { name: 'desktop-module-road', path: 'apps/desktop-road/', targets: [HOST], uses: ['desktop', 'cad-codec', 'shared', 'domain', 'application', 'scene-query', 'interaction', 'processing', 'project', 'headless', 'native', 'ui', 'render', 'style', 'sheet-ui', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'imza', 'imza-pkcs11', 'imza-ui', 'launch', 'agent', 'extension-host', 'python-env', 'extension-tools', 'render3d', 'model-view-ui', 'standards'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  // The programs (docs/adr/9199 §3.1): the core and the modules' packages.
  { name: 'programs', path: 'apps/kentos-cad/', targets: [HOST], uses: ['desktop', 'desktop-module', 'desktop-module-arch', 'desktop-module-cbs', 'desktop-module-road', 'cad-codec', 'shared', 'domain', 'application', 'scene-query', 'interaction', 'processing', 'project', 'headless', 'native', 'ui', 'render', 'style', 'sheet-ui', 'plot', 'stylelib', 'geopackage', 'kcdb', 'data', 'data-gpkg', 'data-postgis', 'postgis', 'imza', 'imza-pkcs11', 'imza-ui', 'launch', 'agent', 'extension-host', 'python-env', 'extension-tools', 'render3d', 'model-view-ui', 'standards'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  // KentOS Launcher (docs/adr/0800): starts KentOS's programs and others from their manifests. The UI library and the
  // shared launch contract only: no drawing, KentOS renderer, server runtime or browser; a program it starts is a process of its own.
  { name: 'launcher', path: 'apps/launcher/', targets: [HOST], uses: ['ui', 'launch'], forbid: ['axum*', 'sqlx*', 'pyo3*', ...BROWSER] },
  { name: 'desktop', path: 'apps/ui-showcase/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'application', 'scene-query', 'interaction', 'native', 'ui', 'render', 'render3d', 'model-view-ui', 'style', 'stylelib'], forbid: ['axum*', ...BROWSER] },
];

const meta = JSON.parse(cargo(['metadata', '--format-version', '1', '--locked', '--no-deps']));
const members = meta.packages.map((p) => ({ name: p.name, path: relative(ROOT, p.manifest_path) }));
const groupOfPath = (path) => GROUPS.find((g) => path.startsWith(g.path));
// crates/vendor/ holds crates.io releases patched in place ([patch.crates-io], scripts/vendor/*.py): third-party code
// like the registry's, judged by name with the group's forbid list, never a workspace group of its own.
const VENDOR = 'crates/vendor/';
const matches = (name, pattern) => (pattern.endsWith('*') ? name.startsWith(pattern.slice(0, -1)) : name === pattern);

const problems = [];
let checked = 0;
for (const member of members) {
  const group = groupOfPath(member.path);
  if (!group) {
    problems.push(`${member.name}: ${member.path} hiçbir gruba ait değil; scripts/arch/deps.mjs'e grubunu ve kurallarını ekleyin (ADR 0010).`);
    continue;
  }
  for (const target of group.targets) {
    checked++;
    const tree = cargo(['tree', '--locked', '-p', member.name, '-e', 'normal,build', '--target', target, '--prefix', 'depth', '--format', '{p} {f}']);
    const stack = [];
    for (const line of tree.split('\n')) {
      // "3serde v1.0.229 default,derive,std", "1kentos-contracts v0.1.0 (/abs/path)  (*)",
      // "2serde_derive v1.0.229 (proc-macro) default": the package, then its enabled features.
      const m = line.match(/^(\d+)(\S+) v\S+(?: \(([^)]*)\))?/);
      if (!m) continue;
      const depth = Number(m[1]);
      stack.length = depth;
      stack.push(m[2]);
      if (depth === 0) continue;
      const where = `${stack.join(' → ')} [${target === HOST ? 'makine' : target}]`;
      const path = m[3]?.startsWith('/') ? relative(ROOT, m[3]) : null;
      const local = path && !`${path}/`.startsWith(VENDOR) ? path : null;
      if (local) {
        const used = groupOfPath(`${local}/`);
        if (!used) problems.push(`${where}: ${local} hiçbir gruba ait değil.`);
        else if (!group.uses.includes(used.name)) problems.push(`${where}: ${group.name} grubu ${used.name} grubuna bağlanamaz.`);
        else if (group.only && !group.only.includes(m[2])) problems.push(group.only.length ? `${where}: ${member.name} çalışma alanından yalnız şunlara bağlanabilir: ${group.only.join(', ')}.` : `${where}: ${member.name} çalışma alanının hiçbir crate'ine bağlanamaz.`);
      } else if (group.forbid.some((p) => matches(m[2], p))) {
        problems.push(`${where}: ${group.name} grubunda ${m[2]} bulunamaz.`);
      }
      if (group.formats && m[2] === 'kentos-formats') {
        const enabled = line.slice(m[0].length).replace(/\(\*\)\s*$/, '').trim().split(',').filter(Boolean);
        const extra = enabled.filter((f) => !group.formats.includes(f));
        if (extra.length) problems.push(`${where}: ${group.name} grubunda kentos-formats codec'leriyle derleniyor (${extra.join(', ')}); görüntüleyici çekirdeği onları almaz, bağımlılığa default-features = false yazın (ADR 8054 §11).`);
      }
    }
  }
}

if (problems.length) {
  console.error(`Bağımlılık yönü bozuldu (ADR 0010, TODOS.md ARCH-01):\n${[...new Set(problems)].map((p) => `  ${p}`).join('\n')}`);
  process.exit(1);
}
console.log(`Bağımlılık yönü temiz: ${members.length} crate, ${checked} crate × hedef denetlendi.`);
