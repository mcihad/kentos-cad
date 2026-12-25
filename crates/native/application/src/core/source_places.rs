//! A linked file's path beside the project's (docs/adr/0506): written from the project file's folder, so a project moved
//! with its files finds them again (external references and their search folders).

use std::path::{Component, Path, PathBuf};

/// `file`'s path from `folder`, `/` between its parts; none when the two are not on the same root (another drive)
/// or either is not absolute. Lexical: `.` and `..` are resolved by their names, links are not followed.
pub fn relative_path(folder: &Path, file: &Path) -> Option<String> {
    if !folder.is_absolute() || !file.is_absolute() {
        return None;
    }
    let a = lexical(folder);
    let b = lexical(file);
    if a.first() != b.first() {
        return None;
    }
    let common = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if common == b.len() {
        return None;
    }
    let mut parts: Vec<String> = vec!["..".into(); a.len() - common];
    for c in &b[common..] {
        match c {
            Component::Normal(n) => parts.push(n.to_string_lossy().into_owned()),
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

/// A path's components with `.` dropped and `..` taking back the one before it.
fn lexical(p: &Path) -> Vec<Component<'_>> {
    let mut out: Vec<Component<'_>> = Vec::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.last(), Some(Component::Normal(_))) {
                    out.pop();
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// `relative` (`/` between its parts) from `folder`, resolved lexically.
pub fn resolve(folder: &Path, relative: &str) -> PathBuf {
    let mut p = folder.to_path_buf();
    for part in relative.split('/') {
        match part {
            ".." => {
                p.pop();
            }
            "" | "." => {}
            name => p.push(name),
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_written_from_the_projects_folder() {
        let r = |a: &str, b: &str| relative_path(Path::new(a), Path::new(b));
        assert_eq!(
            r("/is/proje", "/is/proje/veri/k.kcad").as_deref(),
            Some("veri/k.kcad")
        );
        assert_eq!(
            r("/is/proje", "/is/ortak/k.kcad").as_deref(),
            Some("../ortak/k.kcad")
        );
        assert_eq!(r("/is/proje", "/k.kcad").as_deref(), Some("../../k.kcad"));
        assert_eq!(
            r("/is/./proje", "/is/x/../proje/k.kcad").as_deref(),
            Some("k.kcad")
        );
        assert_eq!(r("/is/proje", "/is/proje"), None);
        assert_eq!(r("is/proje", "/is/proje/k.kcad"), None);
        assert_eq!(
            resolve(Path::new("/is/proje"), "../ortak/k.kcad"),
            PathBuf::from("/is/ortak/k.kcad")
        );
        for case in ["veri/k.kcad", "../ortak/k.kcad", "../../k.kcad"] {
            assert_eq!(kentos_commands::relative_problem(case), None, "{case}");
        }
    }
}
