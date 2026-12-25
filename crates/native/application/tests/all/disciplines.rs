//! Which part of the product each command belongs to (docs/adr/8054 §9, 8056 §1): `registry::discipline_of` reads
//! the registry's two parts, the core's and architecture's. Every command the desktop runs belongs to one.

use kentos_native_application::DESKTOP_COMMANDS;
use kentos_native_application::registry::{Discipline, discipline_of};

#[test]
fn each_command_belongs_to_the_core_or_architecture() {
    assert_eq!(
        discipline_of(kentos_commands::CAD_POLYGON_CREATE),
        Some(Discipline::Core)
    );
    // The edge commands are the core's.
    assert_eq!(
        discipline_of(kentos_commands::CAD_ENTITIES_FILLET),
        Some(Discipline::Core)
    );
    assert_eq!(
        discipline_of(kentos_commands::CAD_WALLS_CREATE),
        Some(Discipline::Arch)
    );
    // The building elements moved from the core's part to architecture's (docs/adr/8056 §1).
    assert_eq!(
        discipline_of(kentos_commands::CAD_GRIDS_CREATE),
        Some(Discipline::Arch)
    );
    assert_eq!(
        discipline_of(kentos_commands::CAD_RAILINGS_CREATE),
        Some(Discipline::Arch)
    );
    assert_eq!(discipline_of("cad.yok.boyle"), None);
    let lost: Vec<&str> = DESKTOP_COMMANDS
        .iter()
        .map(|(id, _)| *id)
        .filter(|id| discipline_of(id).is_none())
        .collect();
    assert!(
        lost.is_empty(),
        "commands the registry's parts do not answer: {lost:?}"
    );
}
