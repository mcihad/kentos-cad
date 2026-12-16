//! Where a KentOS program keeps the files it writes for the user (CLAUDE.md §26, docs/adr/9253): the one place a
//! program asks, so that what the user sets is there when the program opens again, on every system.
//!
//! | Folder | Windows | macOS and Linux |
//! |---|---|---|
//! | [`Settings`](Folder::Settings) | `%APPDATA%\kentos-cad` | `~/.config/kentos-cad` |
//! | [`Library`](Folder::Library) | `%APPDATA%\kentos-cad` | `~/.local/share/kentos-cad` |
//! | [`Device`](Folder::Device) | `%LOCALAPPDATA%\kentos-cad` | `~/.local/share/kentos-cad` |
//! | [`State`](Folder::State) | `%LOCALAPPDATA%\kentos-cad` | `~/.local/state/kentos-cad` |
//! | [`Cache`](Folder::Cache) | `%LOCALAPPDATA%\kentos-cad\onbellek` | `~/.cache/kentos-cad` |
//!
//! - Windows names no `HOME` to a program opened from its desktop. A program that worked its folder out from `HOME`
//!   alone found none there, kept the settings in memory and lost them when it closed.
//! - `%APPDATA%` goes with the user to the organisation's other computers, so it takes small files alone;
//!   `%LOCALAPPDATA%` stays with this one.
//! - An `XDG_…_HOME` variable that is set wins on every system: a session apart from the user's own files
//!   (`scripts/usage/real/`) is set up by those four.
//!
//! What the user installs (extensions, fonts, scripts, hatch patterns) has a folder of its own:
//! [`install::user_root`](crate::install::user_root).

use std::path::PathBuf;

/// The folder the modules' programs, `kentos` and `kentos-mcp` share.
const KENTOS_CAD: &str = "kentos-cad";
/// The cache's folder where the system has no place of its own for one (Windows).
const CACHE: &str = "onbellek";

/// What a file is to the user, which says the folder it is kept in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    /// The user's choices: the settings, the window's layout, connections, agents.
    Settings,
    /// What the user collects and takes along: their own symbols, form sections, the launcher's apps.
    Library,
    /// This computer's own files, large or of no use on another: recovery copies, the copies and drafts of cloud
    /// projects, sheet books, grids, downloads.
    Device,
    /// What a program remembers from one run to the next: the recent files, each drawing's last view, logs.
    State,
    /// What can be fetched or made again: map tiles, raster pyramids, point cloud indexes.
    Cache,
}

impl Folder {
    /// The KentOS programs' folder on this computer; none where the system names no place for it.
    pub fn path(self) -> Option<PathBuf> {
        self.of(KENTOS_CAD)
    }

    /// The folder of a program with files of its own (`kentos-launcher`).
    pub fn of(self, program: &str) -> Option<PathBuf> {
        self.on(std::env::consts::OS, program, |name| {
            std::env::var_os(name)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        })
    }

    /// `program`'s folder on a system (`windows`, `macos`, `linux`) whose variables `var` reads.
    pub fn on(
        self,
        os: &str,
        program: &str,
        var: impl Fn(&str) -> Option<PathBuf>,
    ) -> Option<PathBuf> {
        let (xdg, under_home) = match self {
            Folder::Settings => ("XDG_CONFIG_HOME", ".config"),
            Folder::Library | Folder::Device => ("XDG_DATA_HOME", ".local/share"),
            Folder::State => ("XDG_STATE_HOME", ".local/state"),
            Folder::Cache => ("XDG_CACHE_HOME", ".cache"),
        };
        // The specification of these variables asks for an absolute path and has a relative one ignored.
        if let Some(base) = var(xdg).filter(|p| p.is_absolute()) {
            return Some(base.join(program));
        }
        if os != "windows" {
            return Some(var("HOME")?.join(under_home).join(program));
        }
        let roaming = || var("APPDATA").map(|a| a.join(program));
        let local = || {
            var("LOCALAPPDATA")
                .map(|a| a.join(program))
                .or_else(roaming)
        };
        match self {
            Folder::Settings | Folder::Library => roaming(),
            Folder::Device | Folder::State => local(),
            Folder::Cache => local().map(|f| f.join(CACHE)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const ALL: [Folder; 5] = [
        Folder::Settings,
        Folder::Library,
        Folder::Device,
        Folder::State,
        Folder::Cache,
    ];

    /// The folders on `os` where the system gives `vars` alone.
    fn on(os: &str, vars: &[(&str, &str)]) -> [Option<PathBuf>; 5] {
        ALL.map(|f| {
            f.on(os, KENTOS_CAD, |name| {
                vars.iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| PathBuf::from(v))
            })
        })
    }

    fn paths(of: [&str; 5]) -> [Option<PathBuf>; 5] {
        of.map(|p| Some(PathBuf::from(p)))
    }

    const WINDOWS: [(&str, &str); 2] = [
        ("APPDATA", "C:/Users/a/AppData/Roaming"),
        ("LOCALAPPDATA", "C:/Users/a/AppData/Local"),
    ];

    /// A program opened from the Windows desktop has no `HOME`; one opened from a terminal that gives one keeps its
    /// files in the same place.
    #[test]
    fn windows_keeps_the_users_files_without_a_home_and_in_the_same_place_with_one() {
        let expected = paths([
            "C:/Users/a/AppData/Roaming/kentos-cad",
            "C:/Users/a/AppData/Roaming/kentos-cad",
            "C:/Users/a/AppData/Local/kentos-cad",
            "C:/Users/a/AppData/Local/kentos-cad",
            "C:/Users/a/AppData/Local/kentos-cad/onbellek",
        ]);
        assert_eq!(on("windows", &WINDOWS), expected);
        let mut with_home = WINDOWS.to_vec();
        with_home.push(("HOME", "C:/Users/a"));
        assert_eq!(on("windows", &with_home), expected);
        // An account with a roaming folder alone keeps everything there.
        assert_eq!(
            on("windows", &WINDOWS[..1])[2..],
            paths([
                "",
                "",
                "C:/Users/a/AppData/Roaming/kentos-cad",
                "C:/Users/a/AppData/Roaming/kentos-cad",
                "C:/Users/a/AppData/Roaming/kentos-cad/onbellek",
            ])[2..]
        );
    }

    /// Where the files of today's users are: the folders of macOS and Linux do not move.
    #[test]
    fn macos_and_linux_keep_them_under_the_home() {
        let expected = paths([
            "/ev/a/.config/kentos-cad",
            "/ev/a/.local/share/kentos-cad",
            "/ev/a/.local/share/kentos-cad",
            "/ev/a/.local/state/kentos-cad",
            "/ev/a/.cache/kentos-cad",
        ]);
        for os in ["macos", "linux"] {
            assert_eq!(on(os, &[("HOME", "/ev/a")]), expected, "{os}");
            assert_eq!(on(os, &WINDOWS), [const { None }; 5], "{os}");
        }
        assert_eq!(on("windows", &[("HOME", "/ev/a")]), [const { None }; 5]);
    }

    /// A session apart from the user's own files gives the four variables, whatever the system; a relative path is none.
    #[test]
    fn a_sessions_own_folders_win_on_every_system() {
        let apart = std::env::temp_dir();
        let of = |name: &str| apart.join(name);
        let (config, data, state, cache) = (of("c"), of("d"), of("s"), of("o"));
        let text = |p: &'static Path| p.to_str().expect("a plain path");
        let vars: Vec<(&str, &str)> = [
            ("XDG_CONFIG_HOME", &config),
            ("XDG_DATA_HOME", &data),
            ("XDG_STATE_HOME", &state),
            ("XDG_CACHE_HOME", &cache),
        ]
        .into_iter()
        .map(|(n, p)| (n, text(Box::leak(p.clone().into_boxed_path()))))
        .chain(WINDOWS)
        .chain([("HOME", "/ev/a")])
        .collect();
        let expected = [&config, &data, &data, &state, &cache].map(|p| Some(p.join("kentos-cad")));
        for os in ["windows", "macos", "linux"] {
            assert_eq!(on(os, &vars), expected, "{os}");
        }
        let relative = [("XDG_CONFIG_HOME", "ayar"), ("HOME", "/ev/a")];
        assert_eq!(
            on("linux", &relative)[0],
            Some(PathBuf::from("/ev/a/.config/kentos-cad"))
        );
    }

    /// No other code works a folder of the user's out from the system's variables: each place that did knew macOS and
    /// Linux alone. Those named here were right on Windows before this module, or look for another program's files.
    #[test]
    fn no_other_code_reads_the_systems_folder_variables() {
        const OWN: [&str; 9] = [
            "crates/native/launch/src/folders.rs",
            // What the user installs: the extensions' and the Python environment's folders, and the install folders.
            "crates/native/launch/src/install.rs",
            "crates/native/extension-host/src/places.rs",
            "crates/native/python-env/src/places.rs",
            // The system's font folders; uv where its own installer puts it.
            "crates/native/application/src/core/font_folders.rs",
            "crates/native/python-env/src/uv.rs",
            // The waiting data edits: on macOS beside the user's extensions, not in the state folder.
            "apps/desktop/src/gis/data_journal.rs",
            // KentOS İmza is a program apart, with no crate of KentOS CAD's (docs/adr/9002).
            "apps/imza-agent/src/autostart.rs",
            "apps/imza-service/src/config_file.rs",
        ];
        // A call that names one of them: `env("HOME")`, `var_os("XDG_DATA_HOME")`.
        const READ: [&str; 7] = [
            "(\"HOME\"",
            "(\"APPDATA\"",
            "(\"LOCALAPPDATA\"",
            "(\"XDG_CONFIG_HOME\"",
            "(\"XDG_DATA_HOME\"",
            "(\"XDG_STATE_HOME\"",
            "(\"XDG_CACHE_HOME\"",
        ];
        fn walk(dir: &Path, root: &Path, found: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).expect("a folder").flatten() {
                let path = entry.path();
                let name = entry.file_name();
                if entry.file_type().expect("its kind").is_dir() {
                    if !["target", "vendor", "node_modules", "tests"]
                        .iter()
                        .any(|n| name == *n)
                    {
                        walk(&path, root, found);
                    }
                } else if name
                    .to_str()
                    .is_some_and(|n| n.ends_with(".rs") && !n.ends_with("tests.rs"))
                {
                    let text = std::fs::read_to_string(&path).expect("a source file");
                    let named = text.contains("HOME\"") || text.contains("APPDATA\"");
                    if named && READ.iter().any(|v| text.contains(v)) {
                        let inside = path.strip_prefix(root).expect("in the checkout");
                        found.push(inside.to_string_lossy().replace('\\', "/"));
                    }
                }
            }
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut found = Vec::new();
        for top in ["apps", "crates"] {
            walk(&root.join(top), &root, &mut found);
        }
        found.retain(|f| !OWN.contains(&f.as_str()));
        assert!(
            found.is_empty(),
            "ask kentos_launch::folders for the folder: {found:#?}"
        );
    }
}
