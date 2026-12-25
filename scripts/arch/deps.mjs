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
//   node scripts/arch/deps.mjs      (part of make guard)
import { execFileSync } from 'node:child_process';
import { isAbsolute, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
// A path in the repository with `/` on every system: the groups' paths below are written so, Windows gives `\`.
const inRepository = (path) => relative(ROOT, path).replaceAll('\\', '/');
const cargo = (args) => execFileSync('cargo', args, { cwd: ROOT, encoding: 'utf8', maxBuffer: 64 << 20, stdio: ['ignore', 'pipe', 'pipe'] });
const HOST = execFileSync('rustc', ['-vV'], { encoding: 'utf8' }).match(/^host: (.+)$/m)[1];

/**
 * Groups by path: the targets they are built for, the workspace groups they
 * may use, and the external crates (a name, or a prefix ending in `*`) that
 * must not appear anywhere below them.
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
  // The DWG codec (ADR 0580): only the shared contracts and formats; no interface or runtime reaches it.
  { name: 'cad-codec', path: 'crates/native/dwg/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The numeric base under every other crate, and the linear algebra base over it alone. Listed before `shared`, whose
  // path contains them; the same group name, so every user of `shared` reaches them.
  { name: 'shared', path: 'crates/shared/num/', targets: [HOST], uses: ['shared'], only: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'shared', path: 'crates/shared/linalg/', targets: [HOST], uses: ['shared'], only: ['kentos-num'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  { name: 'shared', path: 'crates/shared/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The native drawing document (docs/adr/0020): the innermost native layer. Every crate under
  // crates/native has a group of its own.
  { name: 'domain', path: 'crates/native/domain/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'], formats: [] },
  // A drawing's project model (the coordinate system registry, a new project's content): pure like the document.
  { name: 'project', path: 'crates/native/project/', targets: [HOST], uses: ['shared', 'domain'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'], formats: [] },
  // The installation's folders, the user's folders, the command line and the recent files (CLAUDE.md §26): serde alone.
  { name: 'launch', path: 'crates/native/launch/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The style library and its .kstil file (docs/adr/0314 §3), under the product commands and the style page.
  { name: 'stylelib', path: 'crates/native/style-library/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The read-only viewer core (docs/adr/8054 §8): objects' shapes, blocks, labels, the spatial index, storeys' views,
  // queries and measures. No command writes here; the renderer takes it without the authoring crates, the DWG or IFC
  // codecs or the schema generators.
  { name: 'scene-query', path: 'crates/native/scene-query/', targets: [HOST], uses: ['shared', 'domain', 'project'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'schemars*'], formats: [] },
  // The native product commands (docs/adr/0022): typed, versioned operations over the document. Pure like the document.
  { name: 'application', path: 'crates/native/application/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The native tool session (docs/adr/0021): tools, prompts and typed input over the document; a finished object goes
  // through the product commands. No Iced, window system or GPU: the desktop feeds it input and draws its preview.
  { name: 'interaction', path: 'crates/native/interaction/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // A layer's program for the style core and the core's batches with their colours and images (docs/adr/0090). The
  // objects' shapes come through the read-only viewer core, never the authoring crates or the DWG codec.
  { name: 'style', path: 'crates/native/style/', targets: [HOST], uses: ['shared', 'domain', 'project', 'scene-query', 'stylelib'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*', 'schemars*'], formats: [] },
  // A drawing on paper (docs/adr/0252): the sheet book's views as vectors, the tables and legends, the PDF's faces; what
  // the desktop's sheet PDF and the headless host's share.
  { name: 'plot', path: 'crates/native/plot/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // Which Python the user has, and the extensions' environments.
  { name: 'python-env', path: 'crates/native/python-env/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The extension registry (docs/adr/8057 §2): the shared package inspector over the user's file system.
  { name: 'extension-host', path: 'crates/native/extension-host/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The standards packages' Python rules asked from Rust, a process with JSON in and out (docs/adr/8075 §2.6), and the
  // facts of a drawing they and the extensions' audit rules read.
  { name: 'standards', path: 'crates/native/standards/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'python-env'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The headless command host (docs/adr/0130): a drawing without a window, its product commands by name, the catalog,
  // queries and files; what the Python SDK and the MCP server stand on.
  { name: 'headless', path: 'crates/native/headless/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // An extension's rules run in its own Python process (docs/adr/8057 §70), shared by the desktop and the command line.
  { name: 'extension-tools', path: 'crates/native/extension-tools/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env', 'headless', 'extension-host'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The Python SDK's extension module (docs/adr/0131): the headless host under CPython. The one crate that uses pyo3.
  { name: 'python', path: 'crates/native/python/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env', 'headless', 'extension-host', 'extension-tools'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP] },
  // The MCP server (docs/adr/0133, 0134): the headless host's tools over stdio, JSON-RPC by hand.
  { name: 'mcp', path: 'crates/native/mcp/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env', 'headless', 'extension-host', 'extension-tools'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The in-app AI agent's provider layer (docs/adr/8056 §4): agents, the providers' wire formats and a chat turn's tool
  // loop over HTTP, on a tokio runtime of its own. The one network crate: no other KentOS crate (the desktop hands it the
  // tools' schemas and runs the tools).
  { name: 'agent', path: 'crates/native/agent/', targets: [HOST], uses: [], forbid: ['axum*', 'sqlx*', ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // kentos, the command line: the extension packages' inspector and packer over the file system and the user's registry;
  // `kentos kek test` runs an extension's examples as the desktop runs them (docs/adr/8057 §74).
  { name: 'cli', path: 'apps/cli/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env', 'headless', 'extension-host', 'extension-tools'], forbid: [...RUNTIMES, ...BROWSER, ...DESKTOP, 'pyo3*'] },
  // The UI component library (docs/adr/0016): widgets, theme, icons; no domain, no runtime of its own.
  { name: 'ui', path: 'crates/ui/', targets: [HOST], uses: [], forbid: [...RUNTIMES, ...BROWSER, 'pyo3*'] },
  // Sheet layouts on the desktop: the UI components over the shared sheet core. No drawing document, renderer or runtime
  // of its own: the host paints the views.
  { name: 'sheet-ui', path: 'crates/sheet-ui/', targets: [HOST], uses: ['shared', 'ui'], forbid: [...RUNTIMES, ...BROWSER, 'pyo3*'] },
  // The model viewer's component (docs/adr/8061 §3, 8073 §2): the 3D scene, the tree, the details over the viewer core. It
  // talks to its host only through its messages: no drawing document, product command, tool session or application.
  { name: 'model-view-ui', path: 'crates/model-view-ui/', targets: [HOST], uses: ['shared', 'ui', 'render3d'], forbid: [...RUNTIMES, ...BROWSER, 'pyo3*'] },
  // The 3D scene's renderer (docs/adr/0910 §5, 8073 §2): wgpu over the shared 3D core alone. Listed before `render`, whose
  // path contains it.
  { name: 'render3d', path: 'crates/render/scene3d/', targets: [HOST], uses: ['shared'], forbid: [...RUNTIMES, ...BROWSER, 'iced*', 'winit', 'pyo3*', 'schemars*'] },
  // The native renderer (docs/adr/0019): wgpu on the host's device; it draws the style crate's batches (docs/adr/0090). No
  // Iced or window system (the desktop plugs it into Iced), no runtime.
  { name: 'render', path: 'crates/render/', targets: [HOST], uses: ['shared', 'domain', 'project', 'scene-query', 'style', 'stylelib', 'render3d'], forbid: [...RUNTIMES, ...BROWSER, 'iced*', 'winit', 'pyo3*', 'schemars*'], formats: [] },
  // The desktop. Iced's executor may be tokio; no server framework, no browser bindings. The Python console (docs/adr/0132)
  // answers its script's requests through the headless host's `rpc`; the Python itself runs in a process of its own.
  { name: 'desktop', path: 'apps/desktop/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env', 'headless', 'extension-host', 'extension-tools', 'interaction', 'agent', 'ui', 'render', 'render3d', 'sheet-ui', 'model-view-ui'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  // Mimari's desktop package (docs/adr/9199 §3.1), over the core.
  { name: 'desktop-module-arch', path: 'apps/desktop-arch/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env', 'headless', 'extension-host', 'extension-tools', 'interaction', 'agent', 'ui', 'render', 'render3d', 'sheet-ui', 'model-view-ui', 'desktop'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  // The program (docs/adr/9199 §3.1): the core and the Mimari package.
  { name: 'programs', path: 'apps/kentos-cad/', targets: [HOST], uses: ['cad-codec', 'shared', 'domain', 'scene-query', 'project', 'stylelib', 'launch', 'application', 'style', 'plot', 'standards', 'python-env', 'headless', 'extension-host', 'extension-tools', 'interaction', 'agent', 'ui', 'render', 'render3d', 'sheet-ui', 'model-view-ui', 'desktop', 'desktop-module-arch'], forbid: ['axum*', 'pyo3*', ...BROWSER] },
  // The UI library's showcase.
  { name: 'desktop', path: 'apps/ui-showcase/', targets: [HOST], uses: ['shared', 'ui', 'render3d', 'model-view-ui', 'launch'], forbid: ['axum*', ...BROWSER] },
];

const meta = JSON.parse(cargo(['metadata', '--format-version', '1', '--locked', '--no-deps']));
const members = meta.packages.map((p) => ({ name: p.name, path: inRepository(p.manifest_path) }));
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
      const path = m[3] && isAbsolute(m[3]) ? inRepository(m[3]) : null;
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
