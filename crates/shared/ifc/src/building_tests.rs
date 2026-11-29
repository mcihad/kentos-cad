//! building.rs's tests (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use super::*;

fn square(x: f64, y: f64, s: f64) -> Vec<[f64; 2]> {
    vec![[x, y], [x + s, y], [x + s, y + s], [x, y + s]]
}

#[test]
fn rings_nest_outer_and_holes() {
    let rings = vec![
        square(0.0, 0.0, 10.0),
        square(2.0, 2.0, 2.0),
        square(20.0, 0.0, 5.0),
    ];
    let mut n = nest(&rings);
    n.sort();
    assert_eq!(n, vec![(0, vec![1]), (2, vec![])]);
}

/// An emsal zone is a spatial zone referenced in its storey with its state; a unit groups its spaces (docs/adr/8069).
#[test]
fn an_emsal_zone_and_a_unit_s_group_are_written_with_their_relations() {
    let room = Space {
        id: Some(21),
        name: "MM-MHL-001_Salon".into(),
        long_name: Some("Salon".into()),
        storey: 0,
        rings: vec![square(0.0, 0.0, 4.0)],
        bulges: vec![],
        bottom: 0.0,
        top: 2.8,
        predefined: "INTERNAL",
        psets: vec![],
        qtos: vec![],
        body: Vec::new(),
    };
    let b = Building {
        file: "Ev".into(),
        stamp: "2026-11-16T12:00:00".into(),
        application: "KentOS".into(),
        project: Place {
            name: "Ev".into(),
            ..Place::default()
        },
        site: Place {
            name: "MM-SAH-Parsel".into(),
            ..Place::default()
        },
        building: Place {
            name: "MM-BNA-Ev".into(),
            ..Place::default()
        },
        storeys: vec![Storey {
            id: None,
            name: "MM-BNK-Zemin_kat".into(),
            long_name: Some("Zemin kat".into()),
            elevation: 0.0,
            psets: vec![],
            qtos: vec![],
            unentered: vec![],
        }],
        spaces: vec![room],
        zones: vec![Zone {
            id: None,
            name: "MM-MZN-Emsal_DAHIL_Zemin_kat".into(),
            long_name: Some("Zemin kat emsale dahil alan".into()),
            description: Some("Planlı Alanlar İmar Yönetmeliği 4/1-şş, 21".into()),
            object_type: Some("EMSAL".into()),
            predefined: "USERDEFINED",
            storey: 0,
            rings: vec![square(0.0, 0.0, 4.0)],
            bottom: 0.0,
            top: 2.8,
            psets: vec![Pset {
                name: "TREpys_EmsalOzellikSeti".into(),
                props: vec![("EmsalDurumu".into(), Value::Label("DAHIL".into()))],
            }],
            body: Vec::new(),
            table: None,
        }],
        groups: vec![Group {
            id: None,
            name: "MM-ZON-1".into(),
            long_name: Some("Daire 1".into()),
            object_type: Some("Bağımsız bölüm".into()),
            spaces: vec![0],
            psets: vec![],
        }],
        ..Building::default()
    };
    let f = write(&b);
    let line = |prefix: &str| {
        f.lines()
            .find(|l| {
                l.split_once('=')
                    .is_some_and(|(_, r)| r.starts_with(prefix))
            })
            .unwrap_or_else(|| panic!("{prefix}"))
    };
    let zone = line("IFCSPATIALZONE(");
    assert!(
        zone.contains("'EMSAL'")
            && zone.contains(".USERDEFINED.")
            && zone.contains("'Zemin kat emsale dahil alan'"),
        "{zone}"
    );
    let zone_id = zone
        .split_once('=')
        .map(|(i, _)| i.trim().to_owned())
        .expect("an id");
    assert!(line("IFCRELREFERENCEDINSPATIALSTRUCTURE(").contains(&format!("({zone_id})")));
    assert!(f.contains("'TREpys_EmsalOzellikSeti'") && f.contains("IFCLABEL('DAHIL')"));
    let space_id = line("IFCSPACE(")
        .split_once('=')
        .map(|(i, _)| i.trim().to_owned())
        .expect("an id");
    let group = line("IFCZONE(");
    // Its object type “Bağımsız bölüm”, its Turkish letters in STEP's \\X2\\ escape.
    assert!(
        group.contains("'MM-ZON-1'")
            && group.contains("'Daire 1'")
            && group.contains("\\X2\\011F0131\\X0\\"),
        "{group}"
    );
    assert!(line("IFCRELASSIGNSTOGROUP(").contains(&format!("({space_id})")));
}

/// A curved wall's footprint is written with its arcs (docs/adr/8071 §1): one indexed curve, an arc through each arc's
/// middle and a line for each straight end, closed on its first point; the profile is that curve.
#[test]
fn a_prism_s_arcs_are_written_as_arc_segments() {
    let (r1, r2) = (6.15, 5.85);
    let quarter = crate::math::tan(std::f64::consts::PI / 8.0);
    let wall = Element {
        class: Class::Wall,
        id: Some(7),
        object: None,
        name: "MM-DVR-Egri".into(),
        description: None,
        tag: None,
        predefined: "STANDARD",
        object_type: None,
        part_of: None,
        storey: 0,
        shapes: vec![Shape::Prism {
            rings: vec![vec![[r1, 0.0], [0.0, r1], [0.0, r2], [r2, 0.0]]],
            bulges: vec![vec![quarter, 0.0, -quarter, 0.0]],
            bottom: 0.0,
            top: 3.0,
        }],
        overall: None,
        material: None,
        psets: vec![],
        qtos: vec![],
        stand_in: false,
    };
    let b = Building {
        storeys: vec![Storey {
            id: None,
            name: "MM-BNK-Zemin_kat".into(),
            long_name: None,
            elevation: 0.0,
            psets: vec![],
            qtos: vec![],
            unentered: vec![],
        }],
        elements: vec![wall],
        ..Building::default()
    };
    let f = write(&b);
    let line = |head: &str| {
        f.lines()
            .find(|l| l.contains(head))
            .unwrap_or_else(|| panic!("{head}"))
            .to_owned()
    };
    let id = |l: &str| {
        l.split_once('=')
            .map(|(i, _)| i.trim().to_owned())
            .expect("an id")
    };
    let curve = line("IFCINDEXEDPOLYCURVE(");
    assert!(
        curve.contains("(IFCARCINDEX((1,2,3)),IFCLINEINDEX((3,4)),IFCARCINDEX((4,5,6)),IFCLINEINDEX((6,1))),.F.)"),
        "{curve}"
    );
    let list = line("IFCCARTESIANPOINTLIST2D(");
    assert!(curve.contains(&format!("({},", id(&list))), "{curve}");
    let inside = list
        .split_once("(((")
        .and_then(|(_, r)| r.split_once("))"))
        .map(|(i, _)| i)
        .expect("its points");
    let pts: Vec<[f64; 2]> = inside
        .split("),(")
        .map(|p| {
            let (x, y) = p.split_once(',').expect("x,y");
            [x.parse().expect("x"), y.parse().expect("y")]
        })
        .collect();
    assert_eq!(pts.len(), 6);
    // Each arc's middle on its circle, at 45°.
    let h = std::f64::consts::FRAC_1_SQRT_2;
    for (p, r) in [(pts[1], r1), (pts[4], r2)] {
        assert!(
            (p[0] - r * h).abs() < 1e-9 && (p[1] - r * h).abs() < 1e-9,
            "{p:?}"
        );
    }
    assert!(
        line("IFCARBITRARYCLOSEDPROFILEDEF(")
            .contains(&format!("#{})", id(&curve).trim_start_matches('#')))
    );
    assert!(!f.contains("IFCPOLYLINE("), "no chords");
}

/// A Reference View (docs/adr/8071 §4): its header says so, the wall's body is already cut (the door's band two
/// pieces, the band over it whole) and the opening's shape is 'Reference', not 'Body'.
#[test]
fn a_reference_view_writes_the_wall_cut_and_its_opening_as_reference() {
    let mut b = door_building();
    b.view = View::Reference;
    let f = write(&b);
    assert!(
        f.contains("FILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1');"),
        "{}",
        &f[..200]
    );
    let opening = f
        .lines()
        .find(|l| l.contains("IFCOPENINGELEMENT("))
        .expect("the opening");
    let shape = opening
        .split(',')
        .nth(6)
        .expect("its shape")
        .trim_start_matches('#')
        .to_owned();
    let product = f
        .lines()
        .find(|l| l.starts_with(&format!("#{shape}=")))
        .expect("its product shape");
    let rep = product
        .split("(#")
        .nth(1)
        .and_then(|r| r.split(')').next())
        .expect("its representation");
    let rep_line = f
        .lines()
        .find(|l| l.starts_with(&format!("#{rep}=")))
        .expect("the representation");
    assert!(
        rep_line.contains(",'Reference','SweptSolid',"),
        "{rep_line}"
    );
    assert_eq!(
        f.matches("IFCEXTRUDEDAREASOLID(").count(),
        1 + 3,
        "the opening's and the wall's three bands"
    );
    // Design Transfer: whole, 'Body'.
    let f = write(&door_building());
    assert!(f.contains("ViewDefinition [DesignTransferView]") && !f.contains("'Reference'"));
    assert_eq!(f.matches("IFCEXTRUDEDAREASOLID(").count(), 2);
}

/// A roof's layers (docs/adr/8071 §8): one IfcMaterialLayerSet top down in place of its material, each layer its
/// name, thickness and role; a material written once for two layers of it, a layer without one unsaid.
#[test]
fn a_layered_roof_is_one_material_layer_set() {
    let mut b = door_building();
    b.elements[0].class = Class::Roof;
    b.elements[0].predefined = "NOTDEFINED";
    let layer = |name: &str,
                 material: Option<&str>,
                 thickness: f64,
                 category: Option<&'static str>| Layer {
        name: name.into(),
        material: material.map(Into::into),
        thickness,
        category,
    };
    b.layer_sets = vec![(
        0,
        "Çatı katmanları".into(),
        vec![
            layer("Kaplama", Some("Kiremit"), 0.03, Some("Outer finish")),
            layer("Lata", None, 0.03, None),
            layer("Kaplama tahtası", Some("Çam"), 0.025, None),
            layer("Mertek", Some("Çam"), 0.125, Some("LoadBearing")),
        ],
    )];
    let f = write(&b);
    let layers: Vec<&str> = f
        .lines()
        .filter(|l| l.contains("IFCMATERIALLAYER("))
        .collect();
    assert_eq!(layers.len(), 4, "{layers:?}");
    assert!(
        layers[0].contains(",0.03,$,'Kaplama',$,'Outer finish',$)"),
        "{}",
        layers[0]
    );
    assert!(
        layers[1].contains("IFCMATERIALLAYER($,0.03,$,'Lata',$,$,$)"),
        "{}",
        layers[1]
    );
    assert!(
        layers[3].contains(",0.125,$,'Mertek',$,'LoadBearing',$)"),
        "{}",
        layers[3]
    );
    assert_eq!(
        f.matches(&format!("IFCMATERIAL({},$,$)", text("Çam")))
            .count(),
        1,
        "Çam once"
    );
    let set = f
        .lines()
        .find(|l| l.contains("IFCMATERIALLAYERSET("))
        .expect("the set");
    assert!(
        set.contains(&format!("),{},$)", text("Çatı katmanları"))),
        "{set}"
    );
    // The roof's own material gives way to the set; the set is the roof's.
    assert!(!f.contains("IFCMATERIAL('Tugla'"));
    let roof = f
        .lines()
        .find(|l| l.contains("IFCROOF("))
        .expect("the roof")
        .split('=')
        .next()
        .unwrap()
        .to_owned();
    let set_id = set.split('=').next().unwrap().to_owned();
    assert!(
        f.lines().any(|l| l.contains("IFCRELASSOCIATESMATERIAL(")
            && l.contains(&format!("({roof}),{set_id})")))
    );
}

/// An element rising into the storey over its own (docs/adr/8168): a wall 6 m tall on the ground storey of two 3 m
/// storeys is contained in its own and referenced in the one over it; built up to the next floor it is not; an
/// upper storey's wall standing on the structure under its finished floor does not span the storey under it; a
/// slab is not a vertical element.
#[test]
fn a_wall_two_storeys_tall_is_referenced_in_the_storey_over_its_own() {
    let mut b = door_building();
    let mut upper = b.storeys[0].clone();
    upper.id = Some(77);
    upper.name = "MM-BNK-1._kat".into();
    upper.elevation = 3.0;
    b.storeys.push(upper);
    let raise = |e: &mut Element, bottom_at: f64, top_at: f64| {
        for s in &mut e.shapes {
            if let Shape::Prism { bottom, top, .. } = s {
                (*bottom, *top) = (bottom_at, top_at);
            }
        }
    };
    raise(&mut b.elements[0], 0.0, 6.0);
    let f = write(&b);
    let id = |l: &str| l.split('=').next().unwrap().to_owned();
    let wall = id(f
        .lines()
        .find(|l| l.contains("IFCWALL("))
        .expect("the wall"));
    let upper = f
        .lines()
        .find(|l| l.contains("IFCBUILDINGSTOREY(") && l.contains("1._kat"));
    let upper = id(upper.expect("the storey"));
    let spans: Vec<&str> = f
        .lines()
        .filter(|l| l.contains("IFCRELREFERENCEDINSPATIALSTRUCTURE("))
        .collect();
    assert_eq!(spans.len(), 1, "{spans:?}");
    assert!(
        spans[0].ends_with(&format!("({wall}),{upper});")),
        "{}",
        spans[0]
    );
    // Built up to the next floor, or within 1 mm of it: no reference; 2 mm over it: it spans the storey.
    for (top, spans) in [(3.0, false), (3.0009, false), (3.002, true)] {
        raise(&mut b.elements[0], 0.0, top);
        assert_eq!(
            write(&b).contains("IFCRELREFERENCEDINSPATIALSTRUCTURE("),
            spans,
            "{top}"
        );
    }
    // The upper storey's wall from 7 cm under its floor (on the structure) up to 2.80 m: its own storey's alone.
    b.elements[0].storey = 1;
    raise(&mut b.elements[0], -0.07, 2.8);
    assert!(!write(&b).contains("IFCRELREFERENCEDINSPATIALSTRUCTURE("));
    b.elements[0].storey = 0;
    // Read back (the viewer's details): its own storey, and the one it spans.
    #[cfg(feature = "view")]
    {
        raise(&mut b.elements[0], 0.0, 6.0);
        let f = write(&b);
        let m = crate::read::read(f.as_bytes(), &crate::read::Limits::default(), &|| false)
            .expect("reads");
        let at = m
            .objects
            .iter()
            .position(|o| o.class == "IfcWall")
            .expect("the wall");
        let d = m.details(f.as_bytes(), at).expect("the details");
        let said: Vec<(&str, &str)> = d.groups[0]
            .lines
            .iter()
            .filter(|l| l.name == "Kat" || l.name == "Uzandığı kat")
            .map(|l| (l.name.as_str(), l.value.as_str()))
            .collect();
        assert_eq!(
            said,
            [
                ("Kat", b.storeys[0].name.as_str()),
                ("Uzandığı kat", "MM-BNK-1._kat")
            ]
        );
    }
    // A curtain wall over both storeys (IFC 4.3's own example), its panels its body: referenced the same way.
    b.elements[0].class = Class::CurtainWall;
    raise(&mut b.elements[0], 0.0, 6.0);
    let f = write(&b);
    let wall = id(f
        .lines()
        .find(|l| l.contains("IFCCURTAINWALL("))
        .expect("the curtain wall"));
    assert!(
        f.lines()
            .any(|l| l.contains("IFCRELREFERENCEDINSPATIALSTRUCTURE(")
                && l.contains(&format!("({wall}),")))
    );
    // A slab of the upper storey hanging into the ground storey is the upper storey's alone.
    b.elements[0].class = Class::Slab;
    b.elements[0].storey = 1;
    raise(&mut b.elements[0], -0.25, 0.0);
    assert!(!write(&b).contains("IFCRELREFERENCEDINSPATIALSTRUCTURE("));
}

/// A radial grid (docs/adr/8169): its straight axes polylines, its arcs circles about the centre trimmed at their
/// ends by the points (the master) and their angles in radians, a clockwise one against its circle. Read back, the
/// viewer's details list its axes' tags and the alignment check finds every axis's ends.
#[test]
fn a_radial_grid_s_arcs_are_trimmed_circles() {
    let mut b = door_building();
    let c = [512_340.0, 4_412_350.0];
    let at = |r: f64, deg: f64| {
        let t = deg.to_radians();
        [
            c[0] + r * crate::math::cos(t),
            c[1] + r * crate::math::sin(t),
        ]
    };
    let ray = |tag: &str, deg: f64| Axis {
        id: None,
        tag: tag.into(),
        from: at(2.5, deg),
        to: at(9.5, deg),
        through: None,
    };
    let arc = |tag: &str, r: f64, ccw: bool| {
        let (s, e) = if ccw { (-70.0, 70.0) } else { (70.0, -70.0) };
        Axis {
            id: None,
            tag: tag.into(),
            from: at(r, s),
            to: at(r, e),
            through: Some(at(r, 0.0)),
        }
    };
    b.grids.push(Grid {
        id: Some(9),
        name: "MM-AKS-Eğrisel_aks".into(),
        storey: None,
        u: vec![ray("4", -30.0), ray("5", 0.0), ray("6", 30.0)],
        v: vec![arc("E", 4.0, true), arc("F", 8.0, false)],
        predefined: "RADIAL",
    });
    let f = write(&b);
    let lines = |head: &str| {
        f.lines()
            .filter(|l| l.contains(head))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let args = |l: &str| {
        l.split_once('(')
            .map(|(_, r)| r.trim_end_matches(");").to_owned())
            .unwrap_or_default()
    };
    // Each axis's curve: the straight ones polylines, the arcs trimmed curves.
    let line_of = |id: &str| {
        f.lines()
            .find(|l| l.starts_with(&format!("{id}=")))
            .unwrap_or_default()
            .to_owned()
    };
    let kinds: Vec<String> = lines("IFCGRIDAXIS(")
        .iter()
        .map(|l| {
            format!(
                "#{}",
                l.split(",#")
                    .nth(1)
                    .and_then(|x| x.split(',').next())
                    .unwrap()
            )
        })
        .map(|id| line_of(&id))
        .map(|l| {
            l.split('=')
                .nth(1)
                .unwrap()
                .split('(')
                .next()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "IFCPOLYLINE",
            "IFCPOLYLINE",
            "IFCPOLYLINE",
            "IFCTRIMMEDCURVE",
            "IFCTRIMMEDCURVE"
        ]
    );
    assert!(lines("IFCGRID(").iter().any(|l| l.ends_with(".RADIAL.);")));
    let circles = lines("IFCCIRCLE(");
    let radii: Vec<f64> = circles
        .iter()
        .map(|l| args(l).rsplit(',').next().unwrap().parse().unwrap())
        .collect();
    assert_eq!(radii.len(), 2);
    assert!(
        (radii[0] - 4.0).abs() < 1e-9 && (radii[1] - 8.0).abs() < 1e-9,
        "{radii:?}"
    );
    let trimmed = lines("IFCTRIMMEDCURVE(");
    assert_eq!(trimmed.len(), 2);
    let tau = std::f64::consts::TAU;
    for (l, ccw) in trimmed.iter().zip([true, false]) {
        assert!(
            l.ends_with(&format!(
                ",{},.CARTESIAN.);",
                if ccw { ".T." } else { ".F." }
            )),
            "{l}"
        );
        let params: Vec<f64> = l
            .split("IFCPARAMETERVALUE(")
            .skip(1)
            .map(|x| x.split(')').next().unwrap().parse().unwrap())
            .collect();
        let (low, high) = (70f64.to_radians(), tau - 70f64.to_radians());
        let want = if ccw { [high, low] } else { [low, high] };
        assert!(
            (params[0] - want[0]).abs() < 1e-9 && (params[1] - want[1]).abs() < 1e-9,
            "{params:?}"
        );
    }
    #[cfg(feature = "view")]
    {
        let m = crate::read::read(f.as_bytes(), &crate::read::Limits::default(), &|| false)
            .expect("reads");
        let at_grid = m
            .objects
            .iter()
            .position(|o| o.class == "IfcGrid")
            .expect("the grid");
        let d = m.details(f.as_bytes(), at_grid).expect("the details");
        let group = d
            .groups
            .iter()
            .find(|g| g.title == "Akslar")
            .expect("its axes");
        let said: Vec<(&str, &str)> = group
            .lines
            .iter()
            .map(|l| (l.name.as_str(), l.value.as_str()))
            .collect();
        assert_eq!(said, [("U aksları", "4, 5, 6"), ("V aksları", "E, F")]);
        let axes = m.grid_axes(f.as_bytes()).expect("the axes");
        assert_eq!(
            axes.iter().map(|a| a.tag.as_str()).collect::<Vec<_>>(),
            ["4", "5", "6", "E", "F"]
        );
        let (e, end) = (&axes[3], at(4.0, 70.0));
        assert!(
            (e.b[0] - end[0]).abs() < 1e-6 && (e.b[1] - end[1]).abs() < 1e-6,
            "{:?}",
            e.b
        );
    }
}

/// A column type's section (docs/adr/8167): its rectangle, its material (the one its occurrences name, written
/// once) and its role as one profile set, associated with the type alone; a round one is a circle by its radius,
/// an L an arbitrary closed profile; the occurrence keeps its own material.
#[test]
fn a_column_type_s_section_is_its_profile_set() {
    let mut b = door_building();
    b.elements[0].class = Class::Column;
    b.elements[0].predefined = "COLUMN";
    b.elements[0].material = Some("Betonarme".into());
    let set = |name: &str, profile: &str, section: Section| ProfileSet {
        name: name.into(),
        profile: profile.into(),
        section,
        material: Some("Betonarme".into()),
        category: Some("LoadBearing"),
    };
    let typed = |id: u128, name: &str, profile_set: ProfileSet| TypeObject {
        entity: "IFCCOLUMNTYPE",
        id,
        name: name.into(),
        predefined: "COLUMN",
        layer_set: None,
        profile_set: Some(profile_set),
        members: vec![0],
    };
    b.types = vec![
        typed(
            1,
            "S1",
            set("S1", "40×30", Section::Rectangle { x: 0.4, y: 0.3 }),
        ),
        typed(2, "S2", set("S2", "Ø50", Section::Circle { radius: 0.25 })),
        typed(
            3,
            "S3",
            set(
                "S3",
                "L 50×50",
                Section::Outline(vec![
                    [-0.25, -0.25],
                    [0.25, -0.25],
                    [0.25, -0.05],
                    [-0.05, -0.05],
                    [-0.05, 0.25],
                    [-0.25, 0.25],
                ]),
            ),
        ),
    ];
    let f = write(&b);
    let line = |what: &str| {
        f.lines()
            .find(|l| l.contains(what))
            .unwrap_or_else(|| panic!("{what}"))
            .to_owned()
    };
    assert!(
        line("IFCRECTANGLEPROFILEDEF(")
            .ends_with(&format!("(.AREA.,{},$,0.4,0.3);", text("40×30")))
    );
    assert!(line("IFCCIRCLEPROFILEDEF(").ends_with(&format!("(.AREA.,{},$,0.25);", text("Ø50"))));
    // The bodies' profiles are unnamed; the L's is the section's.
    assert!(f.contains(&format!(
        "IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,{},#",
        text("L 50×50")
    )));
    assert_eq!(
        f.matches("IFCMATERIAL('Betonarme',$,$)").count(),
        1,
        "the material once"
    );
    assert_eq!(f.matches("IFCMATERIALPROFILESET(").count(), 3);
    let profiles: Vec<&str> = f
        .lines()
        .filter(|l| l.contains("IFCMATERIALPROFILE("))
        .collect();
    assert!(
        profiles.iter().all(|l| l.ends_with(",$,'LoadBearing');")),
        "{profiles:?}"
    );
    // Each set the type's; the column keeps its own material.
    let id = |l: &str| l.split('=').next().unwrap().to_owned();
    let s1 = id(&line("IFCMATERIALPROFILESET('S1'"));
    let t1 = id(&line("IFCCOLUMNTYPE("));
    assert!(
        f.contains(&format!("(#{}),{s1});", t1.trim_start_matches('#'))),
        "S1's set is its type's"
    );
    let column = id(&line("IFCCOLUMN("));
    let material = id(&line("IFCMATERIAL('Betonarme'"));
    let own = format!("({column}),{material});");
    assert!(
        f.lines()
            .any(|l| l.contains("IFCRELASSOCIATESMATERIAL(") && l.ends_with(&own))
    );
}

/// A level slab's set laid from its top (docs/adr/8166): the slab is associated with one usage of the set, along
/// its z axis downwards from its top over its storey; two slabs of the same set and top share the usage, another
/// top is another usage of the same set.
#[test]
fn a_level_slab_s_set_is_laid_from_its_top() {
    let mut b = door_building();
    b.elements[0].class = Class::Slab;
    b.elements[0].predefined = "FLOOR";
    b.elements.push(b.elements[0].clone());
    b.elements.push(b.elements[0].clone());
    for (i, e) in b.elements.iter_mut().enumerate() {
        e.id = Some(900 + i as u128);
    }
    let n = b.elements.len();
    let layer =
        |name: &str, material: &str, thickness: f64, category: Option<&'static str>| Layer {
            name: name.into(),
            material: Some(material.into()),
            thickness,
            category,
        };
    let layers = vec![
        layer("Kaplama", "Seramik", 0.02, Some("Inner finish")),
        layer("Şap", "Çimento harcı", 0.05, None),
        layer("Taşıyıcı", "Betonarme", 0.15, Some("LoadBearing")),
        layer("Sıva", "Alçı sıva", 0.02, Some("Inner finish")),
    ];
    let slab_at: Vec<usize> = (0..n)
        .filter(|&k| b.elements[k].class == Class::Slab)
        .collect();
    assert_eq!(slab_at.len(), 3);
    b.layer_sets = slab_at
        .iter()
        .map(|&k| (k, "Döşeme katmanları".to_owned(), layers.clone()))
        .collect();
    b.layer_usages = vec![(slab_at[0], 0.0), (slab_at[1], 0.0), (slab_at[2], -0.3)];
    let f = write(&b);
    assert_eq!(
        f.matches("IFCMATERIALLAYERSET(").count(),
        1,
        "one set shared"
    );
    let set = f
        .lines()
        .find(|l| l.contains("IFCMATERIALLAYERSET("))
        .expect("the set")
        .split('=')
        .next()
        .unwrap();
    let usages: Vec<&str> = f
        .lines()
        .filter(|l| l.contains("IFCMATERIALLAYERSETUSAGE("))
        .collect();
    assert_eq!(usages.len(), 2, "{usages:?}");
    let laid = |top: &str| format!("IFCMATERIALLAYERSETUSAGE({set},.AXIS3.,.NEGATIVE.,{top},$);");
    assert!(usages[0].ends_with(&laid("0.")), "{}", usages[0]);
    assert!(usages[1].ends_with(&laid("-0.3")), "{}", usages[1]);
    // Each slab's one association is its usage's; none is the set's own.
    let slabs: Vec<String> = f
        .lines()
        .filter(|l| l.contains("IFCSLAB("))
        .map(|l| l.split('=').next().unwrap().to_owned())
        .collect();
    assert_eq!(slabs.len(), 3);
    let usage = |i: usize| usages[i].split('=').next().unwrap().to_owned();
    assert!(
        f.contains(&format!("({},{}),{})", slabs[0], slabs[1], usage(0))),
        "the first two share the usage"
    );
    assert!(f.contains(&format!("({}),{})", slabs[2], usage(1))));
    assert!(
        !f.lines()
            .any(|l| l.contains("IFCRELASSOCIATESMATERIAL(") && l.ends_with(&format!(",{set});")))
    );
}

/// A body with faces and a prism (a ramp's sloped run beside its landing, docs/adr/8133) is one tessellation: the
/// prism a closed face set too, its hole a void of its top and of its bottom, no extrusion left. Read back by the
/// engine its volume is the landing's (a 2 m square less a 1 m square hole, 0.5 m high: 1.5 m³) and the faces'
/// (a 1 m cube: 1 m³), so every face closes and faces out; the file says its sets are closed.
#[cfg(feature = "geometry")]
#[test]
fn a_body_of_faces_and_a_prism_is_one_tessellation() {
    let mut b = door_building();
    b.openings.clear();
    b.elements.truncate(1);
    let v = vec![
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [4.0, 1.0, 0.0],
        [3.0, 1.0, 0.0],
        [3.0, 0.0, 1.0],
        [4.0, 0.0, 1.0],
        [4.0, 1.0, 1.0],
        [3.0, 1.0, 1.0],
    ];
    let cube = Shape::Faces {
        vertices: v,
        faces: vec![
            vec![0, 3, 2, 1],
            vec![4, 5, 6, 7],
            vec![0, 1, 5, 4],
            vec![1, 2, 6, 5],
            vec![2, 3, 7, 6],
            vec![3, 0, 4, 7],
        ],
    };
    let landing = Shape::Prism {
        rings: vec![
            vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]],
            vec![[0.5, 0.5], [1.5, 0.5], [1.5, 1.5], [0.5, 1.5]],
        ],
        bulges: Vec::new(),
        bottom: 0.0,
        top: 0.5,
    };
    b.elements[0].shapes = vec![landing, cube];
    let f = write(&b);
    assert!(
        !f.contains("IFCEXTRUDEDAREASOLID"),
        "no extrusion in a tessellation"
    );
    assert!(
        f.lines()
            .any(|l| l.contains("IFCSHAPEREPRESENTATION(") && l.contains("'Body','Tessellation'"))
    );
    assert_eq!(
        f.matches("IFCINDEXEDPOLYGONALFACEWITHVOIDS(").count(),
        2,
        "the landing's top and bottom"
    );
    let bytes = f.as_bytes();
    let m = crate::read::read(bytes, &crate::read::Limits::default(), &|| false).expect("reads");
    let bodies = m.bodies(bytes, &|| false).expect("its bodies");
    let wall = bodies
        .bodies
        .iter()
        .find(|x| m.objects[x.object].class == "IfcWall")
        .expect("the wall's body");
    let (volume, _) = crate::read::bodies::volume_and_area(wall);
    assert!((volume.abs() - 2.5).abs() < 1e-6, "{volume}");
    let facts = m.facts(bytes, "ev.ifc").expect("the facts");
    let o = facts["objects"]
        .as_array()
        .expect("objects")
        .iter()
        .find(|o| o["class"] == "IfcWall")
        .expect("the wall");
    assert_eq!(
        o["shapes"],
        serde_json::json!([{ "identifier": "Body", "type": "Tessellation", "closed": true }])
    );
}

/// A 5 m wall with a 0.9 m door through it, on one storey.
fn door_building() -> Building {
    Building {
        file: "Ev".into(),
        stamp: "2026-11-11T12:00:00".into(),
        application: "KentOS".into(),
        project: Place {
            name: "Ev".into(),
            ..Place::default()
        },
        site: Place {
            name: "MM-SAH-Parsel".into(),
            ..Place::default()
        },
        building: Place {
            name: "MM-BNA-Ev".into(),
            ..Place::default()
        },
        storeys: vec![Storey {
            id: None,
            name: "MM-BNK-Zemin_kat".into(),
            long_name: Some("Zemin kat".into()),
            elevation: 0.0,
            psets: vec![],
            qtos: vec![],
            unentered: vec![],
        }],
        elements: vec![
            Element {
                class: Class::Wall,
                id: Some(7),
                object: None,
                name: "MM-DVR-Dis_duvar".into(),
                description: None,
                tag: None,
                predefined: "STANDARD",
                object_type: None,
                part_of: None,
                storey: 0,
                shapes: vec![Shape::Prism {
                    rings: vec![vec![[0.0, 0.0], [5.0, 0.0], [5.0, 0.2], [0.0, 0.2]]],
                    bulges: Vec::new(),
                    bottom: 0.0,
                    top: 3.0,
                }],
                overall: None,
                material: Some("Tugla".into()),
                psets: vec![Pset {
                    name: "Pset_WallCommon".into(),
                    props: vec![("IsExternal".into(), Value::Bool(true))],
                }],
                qtos: vec![],
                stand_in: false,
            },
            Element {
                class: Class::Door,
                id: Some(8),
                object: None,
                name: "MM-KAP-K1".into(),
                description: None,
                tag: Some("K1".into()),
                predefined: "DOOR",
                object_type: None,
                part_of: None,
                storey: 0,
                shapes: vec![],
                overall: Some((2.1, 0.9)),
                material: None,
                psets: vec![],
                qtos: vec![],
                stand_in: false,
            },
        ],
        openings: vec![Opening {
            id: None,
            name: "MM-ACL-K1".into(),
            host: 0,
            ring: vec![[1.0, 0.0], [1.9, 0.0], [1.9, 0.2], [1.0, 0.2]],
            bulges: vec![],
            bottom: 0.0,
            top: 2.1,
            filler: Some(1),
            predefined: "OPENING",
        }],
        ..Building::default()
    }
}

#[test]
fn a_wall_with_a_door_is_voided_and_filled() {
    let b = door_building();
    let f = write(&b);
    // `KENTOS_IFC_BUILDING_SAMPLE=path` keeps it for an independent validator (scripts/fixtures/arch_ifc_check.py).
    if let Ok(path) = std::env::var("KENTOS_IFC_BUILDING_SAMPLE") {
        std::fs::write(path, &f).expect("the sample kept");
    }
    assert!(f.starts_with("ISO-10303-21;") && f.contains("FILE_SCHEMA(('IFC4X3_ADD2'));"));
    assert!(f.contains("IFCWALL(") && f.contains("IFCDOOR(") && f.contains(",2.1,0.9,.DOOR.,$,$)"));
    assert!(f.contains("IFCRELVOIDSELEMENT(") && f.contains("IFCRELFILLSELEMENT("));
    assert!(
        f.contains("'Pset_WallCommon'")
            && f.contains("IFCBOOLEAN(.T.)")
            && f.contains("IFCMATERIAL('Tugla'")
    );
    // The KentOS id's bits are the GlobalId.
    assert!(f.contains(&text(&guid(7))));
}

#[test]
fn true_north_is_the_model_context_s_direction_and_an_unknown_one_is_not_written() {
    // Sivas on TUREF / TM36: true north 0.0111 rad (0.64°) counter-clockwise from the grid's.
    let b = Building {
        file: "Ev".into(),
        true_north: Some([-0.0111, 0.99993839]),
        ..Building::default()
    };
    let text = write(&b);
    let line = text
        .lines()
        .find(|l| l.contains("IFCGEOMETRICREPRESENTATIONCONTEXT("))
        .expect("the context");
    let north = text
        .lines()
        .find(|l| l.contains("IFCDIRECTION((-0.0111,0.99993839))"))
        .expect("the direction");
    let id = north.split('=').next().unwrap().trim();
    assert!(line.ends_with(&format!(",{id});")), "{line}");
    // Unknown: IFC's default is up the y axis, which would say what is not known; the field stays unset.
    let b = Building {
        file: "Ev".into(),
        ..Building::default()
    };
    let text = write(&b);
    let line = text
        .lines()
        .find(|l| l.contains("IFCGEOMETRICREPRESENTATIONCONTEXT("))
        .expect("the context");
    assert!(line.ends_with(",$);"), "{line}");
}
