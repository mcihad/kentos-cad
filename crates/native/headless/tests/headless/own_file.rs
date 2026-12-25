//! The open drawing's own file given to the commands that take one (docs/adr/0548 §3): a file the caller gives stays; a
//! command that takes no file is left as it was; a drawing with no file gives none.

use super::*;

#[test]
fn a_given_file_stays_and_other_commands_are_left_as_they_were() {
    let path = std::path::Path::new("/tmp/a/cizim.kcad");
    let mut given = json!({ "drawing": "/elsewhere/b.kcad" });
    kentos_headless::with_own_file("cad.xrefs.list", &mut given, Some(path));
    assert_eq!(given["drawing"], "/elsewhere/b.kcad");
    let mut empty = json!({ "drawing": null });
    kentos_headless::with_own_file("cad.assets.check", &mut empty, Some(path));
    assert_eq!(empty["drawing"], "/tmp/a/cizim.kcad");
    for command in ["cad.xrefs.list", "cad.assets.check"] {
        let mut input = json!({});
        kentos_headless::with_own_file(command, &mut input, Some(path));
        assert_eq!(input["drawing"], "/tmp/a/cizim.kcad", "{command}");
    }
    let mut other = json!({ "uids": [] });
    kentos_headless::with_own_file("cad.entities.delete", &mut other, Some(path));
    assert_eq!(other, json!({ "uids": [] }));
    let mut none = json!({});
    kentos_headless::with_own_file("cad.xrefs.list", &mut none, None);
    assert_eq!(none, json!({}));
}
