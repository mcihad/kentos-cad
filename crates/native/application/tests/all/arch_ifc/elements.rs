//! The building's elements, grids, rooms, the künye and the standard properties in IFC (arch_ifc.rs holds their helpers; plan/bakim.md BK-40.)

use super::*;

/// A layered slab (docs/adr/8166; IFC-04): its build-up as a layer set from the top, laid down from its top over its
/// storey, in place of its one material. The section building's ground floor (on the ground: kaplama 2, şap 5, ısı
/// yalıtımı 5, su yalıtımı 1 over 15 cm of Betonarme): Kaplama an inner finish, Isı yalıtımı insulating, the structure
/// load bearing; every layered slab's layers add up to its whole thickness.
#[test]
fn a_layered_slab_is_its_build_up_laid_from_its_top() {
    let doc = building();
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let mut layered = 0;
    for (uid, e) in doc.entities_with_uids() {
        let Entity::Slab(sl) = e else { continue };
        let id = uid.as_u128();
        let at = b
            .elements
            .iter()
            .position(|el| el.id == Some(id))
            .expect("its element");
        let set = b.layer_sets.iter().find(|(k, ..)| *k == at);
        if sl.slab.layers.is_empty() {
            assert!(set.is_none(), "a plain slab keeps its one material");
            continue;
        }
        layered += 1;
        let (_, name, layers) = set.expect("a layered slab's set");
        assert_eq!(name, "Döşeme katmanları");
        let total: f64 = layers.iter().map(|l| l.thickness).sum();
        assert!(
            (total - sl.slab.whole_thickness()).abs() < 1e-9,
            "{total} {}",
            sl.slab.whole_thickness()
        );
        let structure = &layers[sl.slab.layers.over.len()];
        assert_eq!(
            (
                structure.name.as_str(),
                structure.material.as_deref(),
                structure.thickness,
                structure.category
            ),
            (
                "Taşıyıcı",
                sl.slab.material.as_deref(),
                sl.slab.thickness,
                Some("LoadBearing")
            )
        );
        assert_eq!(
            b.layer_usages
                .iter()
                .find(|(k, _)| *k == at)
                .map(|(_, t)| *t),
            Some(sl.slab.offset)
        );
        if sl.slab.arch.level.as_deref() == Some("zemin") && sl.slab.layers.under.is_empty() {
            let rows: Vec<(&str, f64, Option<&str>)> = layers
                .iter()
                .map(|l| (l.name.as_str(), l.thickness, l.category))
                .collect();
            assert_eq!(
                rows,
                [
                    ("Kaplama", 0.02, Some("Inner finish")),
                    ("Şap", 0.05, None),
                    ("Isı yalıtımı", 0.05, Some("Insulation")),
                    ("Su yalıtımı", 0.01, None),
                    ("Taşıyıcı", 0.15, Some("LoadBearing")),
                ]
            );
        }
    }
    assert!(layered > 0, "the section building's slabs are layered");
    let text = kentos_ifc::building::write(&b);
    assert_eq!(
        text.matches("IFCMATERIALLAYERSETUSAGE(").count(),
        usages(&b)
    );
    let laid = |l: &&str| l.contains(",.AXIS3.,.NEGATIVE.,");
    assert!(
        text.lines()
            .filter(|l| l.contains("IFCMATERIALLAYERSETUSAGE("))
            .all(|l| laid(&l))
    );
}

/// An element rising over its storey (docs/adr/8168): the section building's east wall drawn once over both storeys
/// and on over the roof, as a party wall stands (the ground storey's raised to 6.6 m by Değiştir, the first storey's
/// and the two east beams taken away, the 1. kat's floor and the terrace cut back to the wall's inner face by Kes), is
/// contained in the ground storey and referenced in the first; none of the building's other walls and columns (built
/// up to what is over them, or standing on the structure under the finished floor) spans a storey.
/// `KENTOS_WRITE_IFC_BUILDING=1` keeps fixtures/arch/v1/ifc/kesit-binasi-kalkan-duvari.ifc, which
/// `scripts/fixtures/storey_spans_check.py` reads with IfcOpenShell.
#[test]
fn a_wall_two_storeys_tall_spans_the_storey_over_its_own() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let east = |pts: &[kentos_commands::Vec2]| {
        pts.first().is_some_and(|p| p.x == 12.0 && p.y == 0.0)
            && pts.last().is_some_and(|q| q.x == 12.0 && q.y == 9.0)
    };
    let (mut tall, mut gone, mut slabs) = (None, Vec::new(), Vec::new());
    for (u, e) in doc.entities_with_uids() {
        match e {
            Entity::Wall(w)
                if east(&w.wall.pts) && w.wall.arch.level.as_deref() == Some("zemin") =>
            {
                tall = Some(u)
            }
            Entity::Wall(w) if east(&w.wall.pts) => gone.push(u.to_string()),
            Entity::Beam(b) if east(&b.beam.pts) => gone.push(u.to_string()),
            Entity::Slab(s) if s.slab.arch.level.as_deref() == Some("k1") => {
                slabs.push(u.to_string())
            }
            _ => {}
        }
    }
    let uid = tall.expect("the ground storey's east wall").to_string();
    assert_eq!(
        (gone.len(), slabs.len()),
        (3, 2),
        "the first storey's east wall and both east beams; the two slabs"
    );
    let p = |x: f64, y: f64| serde_json::json!({"x": x, "y": y});
    let strip = serde_json::json!({"outer": {"pts": [p(11.875, -0.5), p(12.5, -0.5), p(12.5, 9.5), p(11.875, 9.5)]}});
    for (command, input) in [
        (
            "cad.walls.edit",
            serde_json::json!({"uids": [uid], "operation": {"kind": "set", "height": 6.6}}),
        ),
        ("cad.entities.delete", serde_json::json!({"uids": gone})),
        (
            "cad.slabs.edit",
            serde_json::json!({"uids": slabs, "operation": {"kind": "subtract", "parts": [strip]}}),
        ),
    ] {
        let answer = registry::run(
            &mut ExecutionContext::new(&mut doc),
            command,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{command}: {answer}");
    }
    let (b, written) = arch_ifc::building(&doc, "2026-11-19T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new());
    let text = kentos_ifc::building::write(&b);
    let id = |l: &str| l.split('=').next().unwrap().to_owned();
    let wall = id(text
        .lines()
        .find(|l| l.contains("IFCWALL(") && l.contains(&uid))
        .expect("the tall wall"));
    let storey = |name: &str| {
        text.lines()
            .find(|l| l.contains("IFCBUILDINGSTOREY(") && l.contains(name))
            .map(id)
    };
    let (upper, lower) = (
        storey("1._kat").expect("the 1. kat"),
        storey("Zemin").expect("the ground"),
    );
    // A relation's related objects: `(..,$,$,$,(#a,#b),#storey);`.
    let list = |l: &str| {
        l.split("$,$,$,(")
            .nth(1)
            .and_then(|x| x.split(')').next())
            .unwrap_or("")
            .to_owned()
    };
    let refs: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("IFCRELREFERENCEDINSPATIALSTRUCTURE("))
        .collect();
    assert!(
        refs.iter()
            .any(|l| l.ends_with(&format!("({wall}),{upper});"))),
        "{refs:?}"
    );
    let contained = text
        .lines()
        .filter(|l| l.contains("IFCRELCONTAINEDINSPATIALSTRUCTURE("))
        .find(|l| list(l).split(',').any(|x| x == wall))
        .expect("the tall wall's storey");
    assert!(contained.ends_with(&format!(",{lower});")), "{contained}");
    // The building's other walls and columns span none: every reference besides the tall wall's is a zone's.
    let walls_and_columns: Vec<String> = text
        .lines()
        .filter(|l| (l.contains("IFCWALL(") || l.contains("IFCCOLUMN(")) && !l.contains(&uid))
        .map(id)
        .collect();
    assert!(!walls_and_columns.is_empty());
    for r in &refs {
        assert!(
            list(r)
                .split(',')
                .all(|x| !walls_and_columns.iter().any(|w| w == x)),
            "{r}"
        );
    }
    if std::env::var_os("KENTOS_WRITE_IFC_BUILDING").is_some() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/arch/v1/ifc/kesit-binasi-kalkan-duvari.ifc");
        std::fs::write(out, &text).expect("the file kept");
    }
}

/// A curved grid system beside the building (docs/adr/8169), drawn by Eğrisel aks ağı from the east façade's middle:
/// four radial axes (4 to 7, from −45° by 30° turns) and two arcs (E at 6 m, F at 10 m), each 1 m past the others. It
/// is one RADIAL grid of the building, U its radial axes counter-clockwise and V its arcs from the centre out, each arc
/// a circle about the centre trimmed at its ends. The building's own axes (2 and D pass through the centre) stay their
/// rectangular grid. `KENTOS_WRITE_IFC_RADIAL=<path>` keeps the file for `scripts/fixtures/radial_grid_check.py`.
#[test]
fn a_curved_grid_system_is_a_radial_grid() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let turn = 30f64.to_radians();
    let input = serde_json::json!({"layerId": "aks", "radial": {
        "center": {"x": 12.0, "y": 4.5}, "angle": -45f64.to_radians(), "turns": [turn, turn, turn],
        "radius": 6.0, "rings": [4.0], "radialStart": "4", "arcStart": "E", "extension": 1.0}});
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.grids.create",
        CallOp::Execute,
        input,
    )
    .unwrap();
    assert_eq!(answer["status"], "completed", "{answer}");
    let (b, written) = arch_ifc::building(&doc, "2026-11-19T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new());
    assert_eq!(written.grid_axes, 13);
    let tags = |list: &[kentos_ifc::building::Axis]| {
        list.iter().map(|a| a.tag.clone()).collect::<Vec<_>>()
    };
    let said: Vec<(&str, Vec<String>, Vec<String>)> = b
        .grids
        .iter()
        .map(|g| (g.predefined, tags(&g.u), tags(&g.v)))
        .collect();
    let words = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        said,
        [
            (
                "RECTANGULAR",
                words(&["A", "B", "C", "D"]),
                words(&["1", "2", "3"])
            ),
            ("RADIAL", words(&["4", "5", "6", "7"]), words(&["E", "F"])),
        ]
    );
    assert_eq!((b.grids[0].storey, b.grids[1].storey), (None, None));
    let text = kentos_ifc::building::write(&b);
    assert_eq!(text.matches("IFCGRID(").count(), 2);
    assert_eq!(text.matches("IFCTRIMMEDCURVE(").count(), 2);
    // Each axis's curve as the grid's footprint applies them: the straight ones polylines, the arcs trimmed circles.
    let line_of = |id: &str| {
        text.lines()
            .find(|l| l.starts_with(&format!("{id}=")))
            .unwrap_or_default()
    };
    for axis in text.lines().filter(|l| l.contains("IFCGRIDAXIS(")) {
        let curve = axis
            .split(",#")
            .nth(1)
            .and_then(|x| x.split(',').next())
            .expect("its curve");
        let kind = line_of(&format!("#{curve}"));
        assert!(
            kind.contains("=IFCPOLYLINE(") || kind.contains("=IFCTRIMMEDCURVE("),
            "{axis} {kind}"
        );
    }
    if let Some(path) = std::env::var_os("KENTOS_WRITE_IFC_RADIAL") {
        std::fs::write(path, &text).expect("the file kept");
    }
}

#[test]
fn the_drawing_s_walls_doors_windows_and_rooms_are_the_files() {
    let doc = building();
    let count = |f: &dyn Fn(&Entity) -> bool| doc.entities().filter(|e| f(e)).count();
    let walls = count(&|e| matches!(e, Entity::Wall(_)));
    let doors = count(&|e| matches!(e, Entity::Opening(o) if o.opening.form == OpeningForm::Door));
    let windows =
        count(&|e| matches!(e, Entity::Opening(o) if o.opening.form == OpeningForm::Window));
    let rooms = count(&|e| matches!(e, Entity::Space(_)));
    let (b, written) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    assert_eq!(
        (
            written.walls,
            written.doors,
            written.windows,
            written.spaces,
            written.storeys
        ),
        (walls, doors, windows, rooms, 2),
        "{written:?}"
    );
    assert!(walls > 0 && doors > 0 && windows > 0 && rooms > 0);
    assert_eq!(
        written.left,
        Vec::new(),
        "every object of the building written"
    );
    // EK-5's names: MM, the class's code, the description without white space or "-".
    for e in &b.elements {
        let mut parts = e.name.splitn(3, '-');
        assert_eq!(parts.next(), Some("MM"), "{}", e.name);
        assert_eq!(parts.next(), Some(e.class.code()), "{}", e.name);
        assert!(
            parts
                .next()
                .is_none_or(|d| !d.contains(char::is_whitespace) && !d.contains('-')),
            "{}",
            e.name
        );
    }
    // Pset_WallCommon.IsExternal: the outer walls (Dış duvar 25), not the inner ones, though the columns cut the outer
    // ones apart and leave each piece an outline of its own.
    for e in b.elements.iter().filter(|e| e.class == Class::Wall) {
        let external = e
            .psets
            .iter()
            .flat_map(|p| &p.props)
            .find(|(k, _)| k == "IsExternal");
        assert_eq!(
            external.map(|(_, v)| v),
            Some(&Value::Bool(e.name.contains("Dış_duvar"))),
            "{}",
            e.name
        );
    }
    let text = kentos_ifc::building::write(&b);
    assert!(text.starts_with("ISO-10303-21;") && text.contains("FILE_SCHEMA(('IFC4X3_ADD2'));"));
    if std::env::var_os("KENTOS_WRITE_IFC_BUILDING").is_some() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/arch/v1/ifc/kesit-binasi.ifc");
        std::fs::write(out, &text).expect("the file kept");
    }
}

/// The fire compartments a caller gives (docs/adr/8088), here the section building's two storeys' rooms each: two
/// zones, `MM-ZON-Yangın_kompartımanı_1` and `_2`, their object type “Yangın kompartımanı”, each grouping its storey's
/// five rooms. `KENTOS_WRITE_IFC_BUILDING=1` keeps fixtures/arch/v1/ifc/kesit-binasi-kompartiman.ifc, which
/// `scripts/fixtures/arch_ifc_check.py` reads with IfcOpenShell.
#[test]
fn the_fire_compartments_are_zones_of_their_rooms() {
    use kentos_commands::{CallOp, IfcCompartment};
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let levels: Vec<String> = doc
        .settings()
        .arch
        .as_ref()
        .expect("Mimari")
        .levels
        .iter()
        .map(|l| l.id.clone())
        .collect();
    let compartments: Vec<IfcCompartment> = levels
        .iter()
        .map(|level| IfcCompartment {
            rooms: doc
                .entities_with_uids()
                .filter(|(_, e)| matches!(e, Entity::Space(s) if s.space.arch.level.as_deref() == Some(level.as_str())))
                .map(|(u, _)| u.to_string())
                .collect(),
        })
        .collect();
    assert_eq!(
        compartments
            .iter()
            .map(|c| c.rooms.len())
            .collect::<Vec<_>>(),
        [5, 5]
    );
    let keep = std::env::var_os("KENTOS_WRITE_IFC_BUILDING").is_some();
    let path = if keep {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/arch/v1/ifc/kesit-binasi-kompartiman.ifc")
    } else {
        std::env::temp_dir().join(format!("kentos-kompartiman-{}.ifc", std::process::id()))
    };
    let input = serde_json::json!({
        "path": path.display().to_string(), "stamp": "2026-11-11T12:00:00", "overwrite": true,
        "compartments": compartments,
    });
    let answer = registry::run(
        &mut ExecutionContext::new(&mut doc),
        "cad.arch.ifc",
        CallOp::Execute,
        input,
    )
    .unwrap();
    assert_eq!(answer["status"], "completed", "{answer}");
    assert_eq!(answer["output"]["compartments"], 2, "{answer}");
    let text = std::fs::read_to_string(&path).expect("the file");
    if !keep {
        let _ = std::fs::remove_file(&path);
    }
    // STEP writes “ı” as \X2\0131\X0\: the names end in their numbers.
    let zones: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("IFCZONE(") && l.contains("'MM-ZON-Yang"))
        .collect();
    assert_eq!(zones.len(), 2, "{zones:#?}");
    assert!(
        zones[0].contains("_1'") && zones[1].contains("_2'"),
        "{zones:#?}"
    );
    // Each zone groups five spaces.
    for z in &zones {
        let id = z.split('=').next().expect("its instance").trim();
        let rel = text
            .lines()
            .find(|l| {
                l.contains("IFCRELASSIGNSTOGROUP(") && l.trim_end().ends_with(&format!(",{id});"))
            })
            .unwrap_or_else(|| panic!("{id}'s members"));
        let members = rel
            .split("),$,")
            .next()
            .and_then(|x| x.rsplit('(').next())
            .expect("the list");
        assert_eq!(members.split(',').count(), 5, "{rel}");
    }
}

/// A wall declared load-bearing (docs/adr/8090) writes `Pset_WallCommon.LoadBearing` true, one declared not false; a
/// wall with no declaration writes none (EK-6 Tablo 6.133: optional, never guessed).
#[test]
fn a_wall_s_declared_load_bearing_role_is_its_common_set_s() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let walls: Vec<(u128, String)> = doc
        .entities_with_uids()
        .filter(|(_, e)| matches!(e, Entity::Wall(_)))
        .map(|(u, _)| (u.as_u128(), u.to_string()))
        .take(2)
        .collect();
    for ((_, uid), bearing) in walls.iter().zip([true, false]) {
        let input = serde_json::json!({"operation": {"kind": "objects", "uids": [uid],
            "loadBearing": {"bearing": bearing, "basis": {"kind": "author"}}}});
        let answer = registry::run(
            &mut ExecutionContext::new(&mut doc),
            "cad.arch.performance",
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{answer}");
    }
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let bearing = |id: u128| {
        let e = b
            .elements
            .iter()
            .find(|e| e.id == Some(id))
            .expect("the wall");
        e.psets
            .iter()
            .filter(|p| p.name == "Pset_WallCommon")
            .flat_map(|p| p.props.iter())
            .find(|(n, _)| n == "LoadBearing")
            .map(|(_, v)| v.clone())
    };
    assert_eq!(bearing(walls[0].0), Some(Value::Bool(true)));
    assert_eq!(bearing(walls[1].0), Some(Value::Bool(false)));
    let undeclared = doc
        .entities_with_uids()
        .filter(|(_, e)| matches!(e, Entity::Wall(_)))
        .map(|(u, _)| u.as_u128())
        .nth(2)
        .expect("a third wall");
    assert_eq!(bearing(undeclared), None);
}

/// A wall style declared load-bearing (docs/adr/8137) writes `Pset_WallCommon.LoadBearing` true on its walls that
/// declare nothing of their own; a wall of the style declared not load-bearing keeps its false.
#[test]
fn a_wall_style_s_load_bearing_role_is_its_walls_common_set_s() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let styled: Vec<(u128, String, String)> = doc
        .entities_with_uids()
        .filter_map(|(u, e)| match e {
            Entity::Wall(w) => w
                .wall
                .style
                .clone()
                .map(|s| (u.as_u128(), u.to_string(), s)),
            _ => None,
        })
        .collect();
    let style = styled
        .first()
        .map(|x| x.2.clone())
        .expect("a wall with a style");
    let mine: Vec<&(u128, String, String)> = styled.iter().filter(|x| x.2 == style).collect();
    assert!(mine.len() >= 2, "two walls of one style: {mine:?}");
    let mut run = |input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(&mut doc),
            "cad.arch.performance",
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{answer}");
    };
    run(
        serde_json::json!({"operation": {"kind": "wallStyle", "style": style,
        "loadBearing": {"bearing": true, "basis": {"kind": "author"}}}}),
    );
    run(
        serde_json::json!({"operation": {"kind": "objects", "uids": [mine[1].1],
        "loadBearing": {"bearing": false, "basis": {"kind": "author"}}}}),
    );
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let bearing = |id: u128| {
        let e = b
            .elements
            .iter()
            .find(|e| e.id == Some(id))
            .expect("the wall");
        e.psets
            .iter()
            .filter(|p| p.name == "Pset_WallCommon")
            .flat_map(|p| p.props.iter())
            .find(|(n, _)| n == "LoadBearing")
            .map(|(_, v)| v.clone())
    };
    assert_eq!(bearing(mine[0].0), Some(Value::Bool(true)), "the style's");
    assert_eq!(
        bearing(mine[1].0),
        Some(Value::Bool(false)),
        "the wall's own"
    );
}

#[test]
fn the_kunye_is_the_project_s_people_and_place() {
    let doc = with_kunye();
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    // EK-1, EK-2: the project's name its code, the file EK-2's model name.
    assert_eq!(b.project.name, "260123");
    assert_eq!(b.file, "260123_00_MM_XXXX_MD_XXX_NNN_01_000");
    assert_eq!(
        arch_ifc::file_name(&doc),
        "260123_00_MM_XXXX_MD_XXX_NNN_01_000.ifc"
    );
    // EK-7 Tablo 7.1: the künye's description, the building kind a new build (IFC 4.3's PEnum_ProjectType).
    assert_eq!(
        b.project.description.as_deref(),
        Some("İki katlı konut, kesit örneği")
    );
    assert_eq!(
        b.project
            .psets
            .iter()
            .find(|p| p.name == "Pset_ProjectCommon")
            .map(|p| p.props.clone()),
        Some(vec![(
            "ProjectType".to_owned(),
            Value::Label("NEWBUILD".into())
        )])
    );
    // EK-7: the architect, their registration, their office and its tax number.
    let a = &b.actors[0];
    assert_eq!(
        (
            a.identification.as_deref(),
            a.given.as_deref(),
            a.family.as_deref()
        ),
        (Some("41234"), Some("Ayşe Nur"), Some("Yılmaz"))
    );
    assert_eq!(
        (a.role, a.role_description.as_deref()),
        ("ARCHITECT", Some("Y. Mimar"))
    );
    let o = a.organization.as_ref().expect("the office");
    assert_eq!(
        (o.name.as_str(), o.identification.as_deref()),
        ("Örnek Mimarlık", Some("1234567890"))
    );
    // EK-6 Tablo 6.55: the address, the parcel and its title deed.
    let prop = |psets: &[kentos_ifc::building::Pset], set: &str, key: &str| {
        psets
            .iter()
            .find(|p| p.name == set)
            .and_then(|p| p.props.iter().find(|(k, _)| k == key))
            .map(|(_, v)| v.clone())
    };
    assert_eq!(
        prop(&b.site.psets, "Pset_Address", "Town"),
        Some(Value::Label("Sivas".into()))
    );
    assert_eq!(
        prop(&b.site.psets, "Pset_Address", "Region"),
        Some(Value::Label("Merkez".into()))
    );
    assert_eq!(
        prop(&b.site.psets, "Pset_Address", "AddressLines"),
        Some(Value::Labels(vec!["Esentepe".into()]))
    );
    assert_eq!(
        prop(&b.site.psets, "Pset_LandRegistration", "LandID"),
        Some(Value::Id("1234/5".into()))
    );
    assert_eq!(
        prop(&b.site.psets, "Pset_LandRegistration", "LandTitleID"),
        Some(Value::Id("12/345".into()))
    );
    // EK-6 Tablo 6.7: the building's temporary id.
    assert_eq!(
        prop(&b.building.psets, "Pset_BuildingCommon", "BuildingID"),
        Some(Value::Id("260123_00".into()))
    );
    assert_eq!(
        prop(&b.building.psets, "Pset_BuildingCommon", "IsPermanentID"),
        Some(Value::Bool(false))
    );
    // EK-7 Tablo 7.6–7.7: TUREF's zone in full, Antalya heights, the model raised to ±0.00's elevation.
    let crs = b.crs.as_ref().expect("the project's system");
    assert_eq!(
        (
            crs.name.as_str(),
            crs.geodetic_datum.as_deref(),
            crs.map_projection.as_deref(),
            crs.map_zone.as_deref()
        ),
        (
            "EPSG:5255",
            Some("TUREF"),
            Some("Transverse Mercator"),
            Some("33")
        )
    );
    assert_eq!(
        crs.vertical_datum.as_deref(),
        Some("Antalya height (EPSG:5775)")
    );
    assert_eq!(crs.origin, [0.0, 0.0, 1285.4]);
    let text = kentos_ifc::building::write(&b);
    assert!(text.contains("FILE_NAME('260123_00_MM_XXXX_MD_XXX_NNN_01_000.ifc'"));
    if std::env::var_os("KENTOS_WRITE_IFC_BUILDING").is_some() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/arch/v1/ifc/kesit-binasi-kunye.ifc");
        std::fs::write(out, &text).expect("the file kept");
    }
}

/// Every standard property and quantity the section building's model writes, with its künye and its İmar durumu, is
/// one IFC 4.3's template has, of the type it asks (docs/adr/8074 §5, 8075: the profile's IDS checks the type; an
/// independent checker found the land registration's identifiers written as labels, the form the footprint misspelt).
#[test]
fn every_standard_property_has_its_template_s_type() {
    // With the parcel's İmar durumu too: the building's footprint and gross area are written then.
    let mut zoned = with_kunye();
    let mut settings = zoned.settings().clone();
    settings.arch.get_or_insert_with(Default::default).zoning = Some(kentos_commands::Zoning {
        parcel_area: 400.0,
        far: Some(1.5),
        coverage: Some(0.4),
        ..Default::default()
    });
    zoned.set_settings(settings);
    for doc in [with_kunye(), building(), zoned] {
        let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
        assert_eq!(kentos_ifc::catalog_schema::mistyped(&b), Vec::new());
    }
}

#[test]
fn without_a_kunye_the_drawing_names_the_project_and_the_file() {
    let doc = building();
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    assert_eq!(
        (b.project.name.as_str(), b.file.as_str()),
        ("Kesit binası", "Kesit binası")
    );
    assert!(b.actors.is_empty());
    assert!(
        b.crs.is_none(),
        "a drawing in local coordinates has no system"
    );
    assert_eq!(arch_ifc::file_name(&doc), "Kesit binası.ifc");
}

/// Aks ızgarası (docs/adr/8070 §4; EK-6 Tablo 6.36): the section building's grids A–D (north–south) and 1–3 (east–west),
/// on no storey, are one rectangular IfcGrid of the building: A–D its U axes, 1–3 its V, each axis its tag and its line.
/// Its footprint is drawn in a plan context made only for it. Left with A–D alone (one direction), the grid is no
/// IfcGrid and its axes are on the loss list.
#[test]
fn the_grids_are_one_rectangular_ifc_grid_and_one_direction_alone_is_left_out() {
    let doc = building();
    let (b, written) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    assert_eq!(b.grids.len(), 1, "{:?}", b.grids);
    let g = &b.grids[0];
    let tags = |axes: &[kentos_ifc::building::Axis]| {
        axes.iter().map(|a| a.tag.clone()).collect::<Vec<_>>()
    };
    assert_eq!(tags(&g.u), ["A", "B", "C", "D"]);
    assert_eq!(tags(&g.v), ["1", "2", "3"]);
    assert_eq!((g.predefined, g.storey), ("RECTANGULAR", None));
    assert_eq!(written.grid_axes, 7);
    assert!(g.u.iter().chain(&g.v).all(|a| a.through.is_none()));
    assert_eq!((g.u[1].from, g.u[1].to), ([4.5, -2.0], [4.5, 11.0]));
    let text = kentos_ifc::building::write(&b);
    assert_eq!(text.matches("IFCGRIDAXIS(").count(), 7);
    assert_eq!(text.matches("IFCGRID(").count(), 1);
    assert!(text.contains("IFCGRIDAXIS('B',"), "the axes' tags");
    assert!(text.contains(".RECTANGULAR.)"));
    assert!(text.contains("'FootPrint','GeometricCurveSet'"));
    // The grid's axes carry their tags: no axis is missing one.
    let gaps = kentos_ifc::required::gaps(&b);
    assert!(!gaps.iter().any(|g| g.class == "IfcGridAxis"), "{gaps:?}");
    // One direction alone.
    let mut snap = kentos_kcad::decode(include_bytes!(
        "../../../../../../fixtures/arch/v1/section-building.kcad"
    ))
    .unwrap();
    let keep: Vec<bool> = snap
        .entities
        .iter()
        .map(|e| !matches!(e, Entity::Grid(g) if g.grid.label.chars().all(|c| c.is_ascii_digit())))
        .collect();
    let mut k = 0;
    snap.entities.retain(|_| {
        k += 1;
        keep[k - 1]
    });
    let mut k = 0;
    snap.uids.retain(|_| {
        k += 1;
        keep[k - 1]
    });
    for (i, e) in snap.entities.iter_mut().enumerate() {
        e.base_mut().id = i as u32 + 1;
    }
    let one = kentos_domain::Document::from_snapshot_v2(snap).unwrap();
    let (b, written) = arch_ifc::building(&one, "2026-11-11T12:00:00", "KentOS Mimari");
    assert!(b.grids.is_empty());
    let left: Vec<&kentos_ifc::arch::Left> =
        written.left.iter().filter(|l| l.what == "aks").collect();
    assert_eq!(left.len(), 4, "{:?}", written.left);
    assert!(left.iter().all(|l| l.why == kentos_ifc::arch::Why::OneWay));
}

/// Kitaplık blokları yapı elemanı olarak (docs/adr/8070 §5): KentOS's library's Asansör, Lavabo, Masa and Dolap placed
/// on the section building are an IfcTransportElement ELEVATOR (its rated capacity from its KISI and YUK attributes), an
/// IfcSanitaryTerminal WASHHANDBASIN, an IfcFurniture TABLE and an IfcFurniture USERDEFINED named for its block; each a
/// box over its drawn outline from its floor up its card's height (the lift's 1.20 × 1.50 m cabin drawn with its walls,
/// doors and counterweight: x 0.17 to 1.43, y 0.015 (the landing door's face) to 1.96 (the counterweight's back)); the Kot işareti, no building element, is none. The section model has their
/// boxes on Tefriş's and Asansör's layers. The file writes the kilogram and the lift's capacity.
#[test]
fn the_library_s_fixtures_are_their_ifc_classes_with_their_bodies() {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let mut doc = building();
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| -> serde_json::Value {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{name}: {answer}");
        answer
    };
    let library = include_str!("../../../../../../catalog/v1/blocks/kentos-temel.kblok");
    run(
        &mut doc,
        "cad.blocks.edit",
        serde_json::json!({"operation": "import", "library": library}),
    );
    let place =
        |doc: &mut Document, name: &str, x: f64, y: f64, extra: serde_json::Value| -> String {
            let mut input = serde_json::json!({"name": name, "at": {"x": x, "y": y}, "layerId": "0",
                                           "arch": {"level": "zemin"}});
            for (k, v) in extra.as_object().into_iter().flatten() {
                input[k] = v.clone();
            }
            let made = run(doc, "cad.blocks.insert", input);
            made["output"]["uid"]
                .as_str()
                .or_else(|| made["output"]["uids"][0].as_str())
                .unwrap()
                .to_owned()
        };
    let lift = place(
        &mut doc,
        "Asansör",
        5.0,
        6.0,
        serde_json::json!({"attributes": {"KISI": "8", "YUK": "630"}}),
    );
    let basin = place(&mut doc, "Lavabo", 8.5, 0.2, serde_json::Value::Null);
    let table = place(&mut doc, "Masa", 2.0, 6.5, serde_json::Value::Null);
    let wardrobe = place(&mut doc, "Dolap", 0.2, 2.0, serde_json::Value::Null);
    let dishwasher = place(
        &mut doc,
        "Bulaşık makinesi",
        4.0,
        2.0,
        serde_json::Value::Null,
    );
    let fridge = place(&mut doc, "Buzdolabı", 6.0, 2.0, serde_json::Value::Null);
    let mark = place(&mut doc, "Kot işareti", 1.0, 1.0, serde_json::Value::Null);
    let (b, written) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let of = |uid: &str| {
        let id = kentos_domain::Uuid::parse_str(uid).unwrap().as_u128();
        b.elements.iter().find(|e| e.id == Some(id))
    };
    assert!(of(&mark).is_none(), "a level mark is no building element");
    assert_eq!(written.fixtures, 6);
    let (ring, _) = &b.fixture_plans[&of(&fridge).unwrap().id.unwrap()];
    assert!(
        (ring[2][1] - ring[0][1] - 0.65).abs() < 1e-8,
        "door swing excluded: {ring:?}"
    );
    let machine = of(&dishwasher).expect("the dishwasher");
    assert_eq!(
        (machine.class, machine.predefined),
        (Class::ElectricAppliance, "DISHWASHER")
    );
    assert_eq!(machine.tag.as_deref(), Some(dishwasher.as_str()));
    assert!(machine.name.starts_with("MM-ECZ-"));
    assert!(machine.shapes.is_empty(), "no height was entered");
    assert!(b.fixture_plans.contains_key(&machine.id.unwrap()));
    let step = kentos_ifc::building::write(&b);
    assert!(step.contains("IFCELECTRICAPPLIANCE(") && step.contains("'FootPrint','Curve2D'"));
    let lift_el = of(&lift).expect("the lift");
    assert_eq!(
        (lift_el.class, lift_el.predefined),
        (Class::TransportElement, "ELEVATOR")
    );
    assert_eq!(lift_el.name, "MM-TSM-Asansör");
    let capacity = lift_el
        .psets
        .iter()
        .find(|p| p.name == "Pset_TransportElementCommon")
        .expect("its capacity");
    assert!(
        capacity
            .props
            .contains(&("CapacityPeople".into(), Value::Count(8)))
    );
    assert!(
        capacity
            .props
            .contains(&("CapacityWeight".into(), Value::Mass(630.0)))
    );
    let span = |e: &kentos_ifc::building::Element| match &e.shapes[..] {
        [
            kentos_ifc::building::Shape::Prism {
                rings, bottom, top, ..
            },
        ] => {
            let xs: Vec<f64> = rings[0].iter().map(|p| p[0]).collect();
            let ys: Vec<f64> = rings[0].iter().map(|p| p[1]).collect();
            let w = xs.iter().cloned().fold(f64::MIN, f64::max)
                - xs.iter().cloned().fold(f64::MAX, f64::min);
            let d = ys.iter().cloned().fold(f64::MIN, f64::max)
                - ys.iter().cloned().fold(f64::MAX, f64::min);
            (w, d, *bottom, *top)
        }
        other => panic!("{other:?}"),
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let (w, d, bottom, top) = span(lift_el);
    assert!(
        near(w, 1.26) && near(d, 1.945) && near(bottom, 0.0) && near(top, 2.2),
        "{w} {d} {bottom} {top}"
    );
    let basin_el = of(&basin).expect("the basin");
    assert_eq!(
        (basin_el.class, basin_el.predefined),
        (Class::SanitaryTerminal, "WASHHANDBASIN")
    );
    assert!(near(span(basin_el).3, 0.85));
    let table_el = of(&table).expect("the table");
    assert_eq!(
        (
            table_el.class,
            table_el.predefined,
            table_el.object_type.as_deref()
        ),
        (Class::Furniture, "TABLE", None)
    );
    assert!(near(span(table_el).3, 0.75));
    let wardrobe_el = of(&wardrobe).expect("the wardrobe");
    assert_eq!(
        (wardrobe_el.predefined, wardrobe_el.object_type.as_deref()),
        ("USERDEFINED", Some("Dolap"))
    );
    // The section model holds their boxes.
    let m = kentos_native_application::sections::model(&doc);
    let layer_of = |uid: &str| {
        m.owners
            .iter()
            .position(|o| o.as_deref() == Some(uid))
            .map(|i| m.looks[i].layer.clone())
    };
    assert_eq!(layer_of(&lift).as_deref(), Some("MM-ASAN-GENEL"));
    assert_eq!(layer_of(&basin).as_deref(), Some("MM-TEFR-VITRIFIYE"));
    assert_eq!(layer_of(&table).as_deref(), Some("MM-TEFR-MOBILYA"));
    assert_eq!(layer_of(&mark), None);
    let text = kentos_ifc::building::write(&b);
    assert!(text.contains("IFCSIUNIT(*,.MASSUNIT.,.KILO.,.GRAM.)"));
    assert!(text.contains("IFCMASSMEASURE(630.)") && text.contains("IFCCOUNTMEASURE(8)"));
    assert!(
        text.contains("IFCTRANSPORTELEMENT(")
            && text.contains("IFCSANITARYTERMINAL(")
            && text.contains("IFCFURNITURE(")
    );
}

/// Kaplama kalınlıkları (docs/adr/8070 §6; EK-6 Tablo 6.20's first way, the room's own set): the section building's
/// rooms carry their floor's finish (the floor slab's top layer, 2 cm on both storeys) and their ceiling's plaster (the
/// slab over's, 2 cm) as Pset_SpaceCoveringRequirements' thicknesses; a room with an asma tavan has no ceiling
/// thickness (its build-up is not drawn).
#[test]
fn a_room_carries_its_floor_finish_and_ceiling_plaster_thicknesses() {
    let doc = building();
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let get = |s: &kentos_ifc::building::Space, key: &str| {
        s.psets
            .iter()
            .filter(|p| p.name == "Pset_SpaceCoveringRequirements")
            .flat_map(|p| p.props.iter())
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    };
    let thick = b
        .spaces
        .iter()
        .filter(|s| get(s, "FloorCoveringThickness") == Some(Value::PositiveLength(0.02)))
        .count();
    assert!(thick >= 9, "{thick} of {} rooms", b.spaces.len());
    assert!(b.spaces.iter().all(|s| {
        get(s, "CeilingCoveringThickness").is_none_or(|v| v == Value::PositiveLength(0.02))
    }));
    assert!(
        b.spaces
            .iter()
            .any(|s| get(s, "CeilingCoveringThickness").is_some())
    );
    // An asma tavan at 2.60 m: no ceiling thickness.
    let mut snap: DocumentSnapshotV2 = kentos_kcad::decode(include_bytes!(
        "../../../../../../fixtures/arch/v1/section-building.kcad"
    ))
    .unwrap();
    let first = snap
        .entities
        .iter_mut()
        .find_map(|e| match e {
            Entity::Space(s) => Some(s),
            _ => None,
        })
        .unwrap();
    first.space.suspended_ceiling = Some(2.6);
    let name = first.space.number.clone();
    let doc = Document::from_snapshot_v2(snap).unwrap();
    let (b, _) = arch_ifc::building(&doc, "2026-11-11T12:00:00", "KentOS Mimari");
    let room = b
        .spaces
        .iter()
        .find(|s| s.name.contains(name.as_deref().unwrap_or("?")))
        .expect("the room");
    assert_eq!(get(room, "CeilingCoveringThickness"), None);
    assert_eq!(
        get(room, "FloorCoveringThickness"),
        Some(Value::PositiveLength(0.02))
    );
    let text = kentos_ifc::building::write(&b);
    assert!(text.contains("IFCPOSITIVELENGTHMEASURE(0.02)"));
}

/// Dikme ve kayıt (docs/adr/8070 §8; EK-6 Tablo 6.40): east of the section building a 10/10 Çelik post 2.40 m tall
/// (its own height, not the storey's 3.00) and a 5/10 Çelik rail along y = 0 from x 20 to 26, its underside 1.00 m over
/// the floor. Worked out here: the post a prism from 0 to 2.40, the rail from 1.00 to 1.10, both on EK-2's Diğer
/// (MM-DIGR-CELIK). In the IFC model each an IfcMember, the post POST, the rail USERDEFINED "Kayıt", Çelik, outside
/// (`Pset_MemberCommon.IsExternal`), with no `Pset_ColumnCommon.LoadBearing`; neither left out, the frame's columns as
/// many as before.
#[test]
fn a_post_and_a_rail_are_ifc_members_of_their_types() {
    use kentos_commands::CallOp;
    use kentos_geometry_core::geom::section::Height;
    use kentos_native_application::{ExecutionContext, registry, sections};
    let mut doc = building();
    let (_, before) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    let run = |doc: &mut Document, name: &str, input: serde_json::Value| {
        let answer = registry::run(
            &mut ExecutionContext::new(doc),
            name,
            CallOp::Execute,
            input,
        )
        .unwrap();
        assert_eq!(answer["status"], "completed", "{answer}");
        answer["output"]["uids"][0].as_str().unwrap().to_owned()
    };
    let post = run(
        &mut doc,
        "cad.columns.create",
        serde_json::json!({"layerId": "0", "columns": [{
            "at": {"x": 20.0, "y": 2.0}, "width": 0.1, "depth": 0.1, "height": 2.4, "material": "Çelik",
            "member": {"predefined": "POST"}, "arch": {"level": "zemin"}
        }]}),
    );
    let rail = run(
        &mut doc,
        "cad.beams.create",
        serde_json::json!({"layerId": "0", "beams": [{
            "pts": [{"x": 20.0, "y": 0.0}, {"x": 26.0, "y": 0.0}], "width": 0.05, "height": 0.1, "baseOffset": 1.0,
            "material": "Çelik", "member": {"predefined": "USERDEFINED", "name": "Kayıt"}, "arch": {"level": "zemin"}
        }]}),
    );
    let m = sections::model(&doc);
    let body = |uid: &str| {
        let i = (0..m.solids.len())
            .find(|&i| m.owners[i].as_deref() == Some(uid))
            .expect("its solid");
        let Height::Prism { bottom, top } = m.solids[i].height else {
            panic!("a prism")
        };
        (bottom, top, m.looks[i].layer.clone())
    };
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let (b0, t0, layer) = body(&post);
    assert!(near(b0, 0.0) && near(t0, 2.4), "{b0} {t0}");
    assert_eq!(layer, "MM-DIGR-CELIK");
    let (b1, t1, layer) = body(&rail);
    assert!(near(b1, 1.0) && near(t1, 1.1), "{b1} {t1}");
    assert_eq!(layer, "MM-DIGR-CELIK");
    let (b, written) = arch_ifc::building(&doc, "2026-11-16T12:00:00", "KentOS Mimari");
    assert_eq!(written.left, Vec::new(), "every object written");
    assert_eq!(
        (written.members, written.columns, written.beams),
        (2, before.columns, before.beams)
    );
    let element = |uid: &str| {
        let id = kentos_domain::Uuid::parse_str(uid).unwrap().as_u128();
        b.elements
            .iter()
            .find(|e| e.id == Some(id))
            .expect("its element")
    };
    let p = element(&post);
    assert_eq!(
        (p.class, p.predefined, p.object_type.as_deref()),
        (Class::Member, "POST", None)
    );
    assert_eq!(
        (p.name.as_str(), p.material.as_deref()),
        ("MM-ELM-Dikme", Some("Çelik"))
    );
    let r = element(&rail);
    assert_eq!(
        (r.class, r.predefined, r.object_type.as_deref()),
        (Class::Member, "USERDEFINED", Some("Kayıt"))
    );
    assert_eq!(r.name, "MM-ELM-Kayıt");
    for e in [p, r] {
        let outside = e
            .psets
            .iter()
            .find(|s| s.name == "Pset_MemberCommon")
            .and_then(|s| s.props.iter().find(|(k, _)| k == "IsExternal"))
            .map(|(_, v)| v.clone());
        assert_eq!(outside, Some(Value::Bool(true)), "{}", e.name);
        assert!(
            !e.psets.iter().any(|s| s.name == "Pset_ColumnCommon"),
            "{}",
            e.name
        );
    }
    let text = kentos_ifc::building::write(&b);
    assert_eq!(text.matches("IFCMEMBER(").count(), 2);
    // `KENTOS_WRITE_IFC_MEMBERS=<path>` keeps the file for an outside reader (IfcOpenShell's validator).
    if let Some(path) = std::env::var_os("KENTOS_WRITE_IFC_MEMBERS") {
        std::fs::write(path, &text).expect("the file kept");
    }
}
