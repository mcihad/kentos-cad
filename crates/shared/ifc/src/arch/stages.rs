//! The stages of the IFC building writer (arch.rs's `building` runs them in order; plan/bakim.md BK-40). Each takes
//! what it reads and gives what the later stages read.

use super::*;

/// The drawing's building elements from the model's solids, by their objects: their classes, bodies, storeys and values.
#[allow(clippy::too_many_arguments)]
pub(super) fn owned_elements(
    by_uid: &BTreeMap<String, (u128, &Entity)>,
    exact: &[Option<ExactShapes>],
    levels: &[(String, String, f64, Option<f64>)],
    owned: &[(String, Vec<usize>)],
    solids: &[Solid],
    storey_of: &dyn Fn(Option<&str>) -> usize,
    wall_style_name: &dyn Fn(Option<&str>) -> String,
    written: &mut Written,
) -> (Vec<Element>, BTreeMap<String, usize>) {
    let mut elements: Vec<Element> = Vec::new();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();
    for (owner, indices) in owned {
        let Some(&(id, e)) = by_uid.get(owner) else {
            continue;
        };
        let storey = storey_of(level_of(e));
        let floor = levels[storey].2;
        let mut shapes_of: Vec<Shape> = Vec::new();
        // A balustered railing's balusters are bodies too (docs/adr/8128).
        let barred = matches!(e, Entity::Railing(r) if r.railing.infill == kentos_contracts::RailingInfill::Balusters);
        for &i in indices {
            shapes_of.extend(shapes(&solids[i], exact.get(i), floor));
            if barred {
                shapes_of.extend(balusters(&solids[i], floor));
            }
        }
        if shapes_of.is_empty() {
            continue;
        }
        let mut object_type = None;
        // A post or a rail (docs/adr/8070 §8; EK-6 Tablo 6.40): an IfcMember of its type, its name's words.
        let member = match e {
            Entity::Column(c) => c.column.member.as_ref(),
            Entity::Beam(b) => b.beam.member.as_ref(),
            _ => None,
        };
        let mut as_member = member.map(|m| {
            let t = kentos_contracts::Member::TYPES
                .iter()
                .find(|t| **t == m.predefined)
                .copied()
                .unwrap_or("NOTDEFINED");
            (Class::Member, t, m.words())
        });
        if let Some(m) = member {
            object_type = m.object_type();
        }
        // A covering (docs/adr/8070 §10), a profile (8173; EK-6 Tablo 6.20): an IfcCovering of its type, its words.
        if let Some(c) = kentos_contracts::Covering::of(e) {
            let t = kentos_contracts::Covering::TYPES
                .iter()
                .find(|t| **t == c.predefined)
                .copied()
                .unwrap_or("NOTDEFINED");
            as_member = Some((Class::Covering, t, c.words()));
            object_type = c.object_type();
        }
        let (class, predefined, words): (Class, &'static str, String) = if let Some(found) =
            as_member
        {
            found
        } else {
            match e {
                // Its style's name (Dış duvar 25), as the plan's legend and the layer key name it.
                Entity::Wall(w) => (
                    Class::Wall,
                    "STANDARD",
                    wall_style_name(w.wall.style.as_deref()),
                ),
                Entity::Slab(s) => (
                    Class::Slab,
                    s.slab.role.ifc_type(),
                    s.slab.role.ifc_words().into(),
                ),
                Entity::Column(c) => (
                    Class::Column,
                    "COLUMN",
                    c.column.kind.clone().unwrap_or_else(|| "Kolon".into()),
                ),
                Entity::Beam(b) => match b.beam.role {
                    BeamRole::Lintel => (Class::Beam, "LINTEL", "Lento".into()),
                    BeamRole::BondBeam => (Class::Beam, "BEAM", "Hatıl".into()),
                    // EK-6 Tablo 6.34's predefined types (docs/adr/8172).
                    BeamRole::PadFooting => (Class::Footing, "PAD_FOOTING", "Tekil temel".into()),
                    BeamRole::StripFooting => {
                        (Class::Footing, "STRIP_FOOTING", "Sürekli temel".into())
                    }
                    _ => (Class::Beam, "BEAM", "Kiriş".into()),
                },
                Entity::Roof(_) => (Class::Roof, "NOTDEFINED", "Çatı".into()),
                Entity::Railing(_) => (Class::Railing, "BALUSTRADE", "Korkuluk".into()),
                // Its type from its walking line's flights and turns (docs/adr/8070 §2).
                Entity::Stair(s) => {
                    let (t, words) = crate::turns::of_stair(&s.stair);
                    object_type = words;
                    (Class::Stair, t, "Merdiven".into())
                }
                Entity::Ramp(r) => {
                    let (t, words) = crate::turns::of_ramp(&r.ramp);
                    object_type = words;
                    (Class::Ramp, t, "Rampa".into())
                }
                _ => continue,
            }
        };
        match class {
            Class::Wall => written.walls += 1,
            Class::Slab => written.slabs += 1,
            Class::Column => written.columns += 1,
            Class::Beam => written.beams += 1,
            Class::Roof => written.roofs += 1,
            Class::Railing => written.railings += 1,
            Class::Stair => written.stairs += 1,
            Class::Ramp => written.ramps += 1,
            Class::Member => written.members += 1,
            Class::Covering => written.coverings += 1,
            Class::Footing => written.footings += 1,
            _ => {}
        }
        // EK-6's properties the drawing knows: a balcony's or a terrace's slab is outside (Tablo 6.56), a roof is
        // (Tablo 6.52), a column carries (Tablo 6.16: KentOS's column is the frame's, Betonarme unless said).
        let psets = match e {
            Entity::Slab(s) if s.slab.covering.is_none() => {
                // Its declared exterior role over its role's reading (docs/adr/8124: a floor over open air).
                let outside = s
                    .slab
                    .arch
                    .external
                    .as_ref()
                    .map_or(s.slab.role != SlabRole::Floor, |x| x.external);
                let mut props = vec![("IsExternal".into(), Value::Bool(outside))];
                // A sloped slab's pitch (EK-6 Tablo 6.123's PitchAngle; docs/adr/8071 §6), radians.
                if let Some(sl) = s.slab.slope {
                    props.push((
                        "PitchAngle".into(),
                        Value::PlaneAngle(crate::math::atan(sl.grade().abs())),
                    ));
                }
                vec![Pset {
                    name: "Pset_SlabCommon".into(),
                    props,
                }]
            }
            // A post carries nothing of the frame's that the drawing knows: no LoadBearing (docs/adr/8070 §8). A column
            // declared not to carry says so (docs/adr/8124).
            Entity::Column(c) if member.is_none() => vec![Pset {
                name: "Pset_ColumnCommon".into(),
                props: vec![(
                    "LoadBearing".into(),
                    Value::Bool(
                        c.column
                            .arch
                            .load_bearing
                            .as_ref()
                            .is_none_or(|b| b.bearing),
                    ),
                )],
            }],
            Entity::Roof(_) => vec![Pset {
                name: "Pset_RoofCommon".into(),
                props: vec![("IsExternal".into(), Value::Bool(true))],
            }],
            _ => Vec::new(),
        };
        // Its material (EK-6, `IfcRelAssociatesMaterial`): a column's and a beam's, Betonarme unless said; a slab's;
        // a wall's core's; a stair's and a ramp's the concrete the section draws them in (docs/adr/8070 §2).
        let made_of = material(match e {
            Entity::Stair(_) | Entity::Ramp(_) => Some("Betonarme".into()),
            Entity::Wall(w) => core_material(&w.wall.components),
            Entity::Slab(s) => s.slab.material.clone(),
            Entity::Column(c) => Some(
                c.column
                    .material
                    .clone()
                    .unwrap_or_else(|| "Betonarme".into()),
            ),
            Entity::Beam(b) => Some(
                b.beam
                    .material
                    .clone()
                    .unwrap_or_else(|| "Betonarme".into()),
            ),
            _ => None,
        });
        index.insert(owner.clone(), elements.len());
        elements.push(Element {
            class,
            id: Some(id),
            object: None,
            name: name(class.code(), &words),
            description: None,
            tag: Some(tag_of(e).unwrap_or_else(|| owner.clone())),
            predefined,
            object_type,
            part_of: None,
            storey,
            shapes: shapes_of,
            overall: None,
            material: made_of,
            psets,
            qtos: Vec::new(),
            stand_in: false,
        });
    }
    (elements, index)
}

/// The spaces: their numbers, names and finishes, each storey's net floor area, the roof faces its rooms rise to and its rooms' votes for its slab levels.
#[allow(clippy::too_many_arguments)]
pub(super) fn spaces(
    arch: Option<&ArchSettings>,
    coverings: &BTreeMap<String, CoveringFigures>,
    entities: &[(u128, String, &Entity)],
    index: &BTreeMap<String, usize>,
    levels: &[(String, String, f64, Option<f64>)],
    net_area: &mut dyn FnMut(&SpaceFields) -> Option<f64>,
    opened: &std::collections::BTreeSet<&str>,
    rooms: &BTreeMap<String, RoomLevels>,
    storey_of: &dyn Fn(Option<&str>) -> usize,
    storeys: &[Storey],
    written: &mut Written,
) -> SpacesMade {
    // The spaces (EK-6 Tablo 6.58): their numbers and names, their finishes as the room list's.
    let mut spaces = Vec::new();
    // Each storey's roof faces its rooms rise to (docs/adr/8071 §11), about the storey: the emsal zones of that storey
    // follow them too (docs/adr/8123).
    let mut storey_roofs: BTreeMap<usize, Vec<crate::under_roof::UnderFace>> = BTreeMap::new();
    let mut net_floor: Vec<Option<f64>> = vec![None; storeys.len()];
    let mut votes: Vec<Vec<Vote>> = (0..storeys.len()).map(|_| Vec::new()).collect();
    for (bits, uid, e) in entities {
        let Entity::Space(s) = e else { continue };
        let f = &s.space;
        let storey = storey_of(f.arch.level.as_deref());
        // Its contour with its arcs (docs/adr/8071 §1): a room along a curved wall is bounded by the arc itself.
        let (rings, bulges): (Vec<Vec<[f64; 2]>>, Vec<Vec<f64>>) = f
            .parts
            .iter()
            .flat_map(|part| std::iter::once(&part.outer).chain(&part.holes))
            .filter(|r| {
                let pts: Vec<P> = r.pts.iter().map(|q| P::new(q.x, q.y)).collect();
                kentos_geometry_core::entity::polygon_ring(&pts, r.bulges.as_deref()).len() >= 3
            })
            .map(|r| {
                (
                    r.pts.iter().map(|q| [q.x, q.y]).collect(),
                    r.bulges.clone().unwrap_or_default(),
                )
            })
            .unzip();
        if rings.is_empty() {
            written.left.push(Left {
                id: uid.clone(),
                what: "mahal",
                why: Why::NoArea,
            });
            continue;
        }
        // From its finished floor to its ceiling (docs/adr/8071 §7): a volume closed by what bounds it.
        let found = rooms.get(uid.as_str()).filter(|r| r.ceiling > r.floor);
        let (bottom, top) = match found {
            Some(r) => (r.floor - levels[storey].2, r.ceiling - levels[storey].2),
            None => {
                let bottom = f.floor_offset.unwrap_or(0.0);
                (
                    bottom,
                    bottom + f.height.or(levels[storey].3).unwrap_or(2.8),
                )
            }
        };
        // Under a roof (docs/adr/8071 §11): its ceiling known no other way, its pieces up to the roof's underside.
        let elevation = levels[storey].2;
        let under = found
            .filter(|r| !r.known && !r.roof.is_empty())
            .and_then(|r| {
                let faces: Vec<crate::under_roof::UnderFace> = r
                    .roof
                    .iter()
                    .map(|(ring, (c, dx, dy))| (ring.clone(), (c - elevation, *dx, *dy)))
                    .collect();
                let p = crate::under_roof::pieces(&rings, &bulges, &faces);
                if p.is_some() {
                    storey_roofs.entry(storey).or_insert(faces);
                }
                p
            });
        let blank = |v: &Option<String>| v.as_deref().is_none_or(|t| t.trim().is_empty());
        if blank(&f.number) || blank(&f.name) {
            written.unnamed.push(uid.clone());
        }
        let words = [f.number.as_deref(), f.name.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        let mut props = Vec::new();
        for (key, v) in [
            ("FloorCovering", &f.finishes.floor),
            ("WallCovering", &f.finishes.wall),
            ("CeilingCovering", &f.finishes.ceiling),
        ] {
            if let Some(v) = v.as_deref().filter(|v| !v.trim().is_empty()) {
                props.push((key.to_owned(), label(v)));
            }
        }
        // Their thicknesses (docs/adr/8070 §6, EK-6 Tablo 6.20's first way): the floor slab's finish and the plaster
        // under the slab over, as the vertical model holds them; the finish of the walls' faces it lies along
        // (docs/adr/8076 §7).
        let (floor_t, ceiling_t, wall_t) =
            coverings.get(uid).copied().unwrap_or((None, None, None));
        if let Some(t) = floor_t {
            props.push((
                "FloorCoveringThickness".to_owned(),
                Value::PositiveLength(t),
            ));
        }
        if let Some(t) = wall_t {
            props.push(("WallCoveringThickness".to_owned(), Value::PositiveLength(t)));
        }
        if let Some(t) = ceiling_t {
            props.push((
                "CeilingCoveringThickness".to_owned(),
                Value::PositiveLength(t),
            ));
        }
        let psets = if props.is_empty() {
            Vec::new()
        } else {
            vec![Pset {
                name: "Pset_SpaceCoveringRequirements".into(),
                props,
            }]
        };
        let net = net_area(f);
        if let Some(a) = net {
            *net_floor[storey].get_or_insert(0.0) += a;
        }
        // Its quantities from its contour with its arcs and its floor and ceiling (docs/adr/8071 §7; EK-6 Tablo 6.125's
        // optional rows): its height where its ceiling is known, its asma tavan's height where it has one, its gross
        // area and perimeter (its outer rings), its volumes by its height.
        let mut q: Vec<(String, Value)> = Vec::new();
        if let Some(a) = net {
            q.push(("NetFloorArea".into(), Value::Area(a)));
        }
        let height = top - bottom;
        if let Some(r) = found.filter(|r| r.known) {
            q.push(("Height".into(), Value::Length(height)));
            if r.suspended {
                q.push(("FinishCeilingHeight".into(), Value::Length(height)));
            }
        }
        let gross = crate::quantities::area(&rings, &bulges);
        // Its say in its storey's structural slab level and heights, by its area (docs/adr/8076 §3).
        let structure = rooms.get(uid.as_str());
        votes[storey].push(Vote {
            weight: gross,
            ssl: structure.and_then(|r| r.structure),
            gross: structure.and_then(|r| Some(r.over?.0 - r.structure?)),
            net: structure.and_then(|r| Some(r.over?.1 - r.structure?)),
        });
        let perimeter: f64 = crate::quantities::areas(&rings, &bulges)
            .iter()
            .map(|a| {
                let pts: Vec<[f64; 2]> = a.outer.pts.iter().map(|p| [p.x, p.y]).collect();
                crate::quantities::path_length(
                    &pts,
                    &a.outer.bulges.clone().unwrap_or_default(),
                    true,
                )
            })
            .sum();
        q.push(("GrossFloorArea".into(), Value::Area(gross)));
        q.push(("GrossPerimeter".into(), Value::Length(perimeter)));
        if found.is_some_and(|r| r.known) {
            q.push(("GrossVolume".into(), Value::Volume(gross * height)));
            if let Some(a) = net {
                q.push(("NetVolume".into(), Value::Volume(a * height)));
            }
        } else if let Some(p) = &under {
            // Its height not constant: no Height (IFC 4.3: "only if the space has a constant height"); its volume up to
            // the roof, net the same when nothing is taken out of its area (what is, stands at heights not known).
            let v = crate::under_roof::volume(p, bottom);
            q.push(("GrossVolume".into(), Value::Volume(v)));
            if net.is_some_and(|a| (a - gross).abs() <= 1e-9 * gross.max(1.0)) {
                q.push(("NetVolume".into(), Value::Volume(v)));
            }
        }
        let qtos = vec![Qto {
            name: "Qto_SpaceBaseQuantities".into(),
            quantities: q,
        }];
        // Its kind (docs/adr/8125; EK-6 Tablo 6.58): a car park PARKING, an outdoor room (its brief's: a balcony, a
        // terrace, an open area) EXTERNAL, else INTERNAL. EK-6 asks the type; IFC 4.3's optional
        // `Pset_SpaceCommon.IsExternal` is not written (K286).
        let outdoor = f
            .usage
            .as_deref()
            .and_then(|u| arch.and_then(|a| a.program.brief(u)))
            .is_some_and(|b| b.outdoor);
        let predefined = if kentos_contracts::is_parking(f.name.as_deref(), f.usage.as_deref()) {
            "PARKING"
        } else if outdoor {
            "EXTERNAL"
        } else {
            "INTERNAL"
        };
        let (top, body) = match &under {
            Some(p) => (
                crate::under_roof::top(p),
                crate::under_roof::shapes(p, bottom),
            ),
            None => (top, Vec::new()),
        };
        spaces.push(Space {
            id: Some(*bits),
            name: name("MHL", if words.is_empty() { "Mahal" } else { &words }),
            long_name: f.name.clone(),
            storey,
            rings,
            bulges,
            bottom,
            top,
            predefined,
            psets,
            qtos,
            body,
        });
    }
    written.spaces = spaces.len();
    for (_, uid, e) in entities {
        let what = match e {
            Entity::Wall(_) => "duvar",
            Entity::Slab(_) => "döşeme",
            Entity::Column(_) => "kolon",
            Entity::Beam(_) => "kiriş",
            Entity::Roof(_) => "çatı",
            Entity::Railing(_) => "korkuluk",
            Entity::Stair(_) => "merdiven",
            Entity::Ramp(_) => "rampa",
            Entity::Opening(o) => match o.opening.form {
                OpeningForm::Door => "kapı",
                OpeningForm::Window => "pencere",
                _ => "açıklık",
            },
            _ => continue,
        };
        let (held, why) = match e {
            Entity::Opening(_) => (opened.contains(uid.as_str()), Why::NoWall),
            _ => (index.contains_key(uid), Why::NoBody),
        };
        if !held {
            written.left.push(Left {
                id: uid.clone(),
                what,
                why,
            });
        }
    }
    (spaces, storey_roofs, net_floor, votes)
}

/// The material layer sets of the layered roofs, the walls, the slabs and the coverings, and the element types.
#[allow(clippy::too_many_arguments)]
pub(super) fn layers_and_types(
    scope: &Option<BuildingOf>,
    arch: Option<&ArchSettings>,
    by_uid: &BTreeMap<String, (u128, &Entity)>,
    elements: &[Element],
    index: &BTreeMap<String, usize>,
    wall_style_name: &dyn Fn(Option<&str>) -> String,
    wall_styles: &[kentos_contracts::WallStyleDef],
) -> RoofLayers {
    // A layered roof's material layer set (docs/adr/8071 §8): top down, each layer its kind's word, its material (the
    // covering's, not given, the roof's covering; another's not given unsaid), its thickness across the roof's face and
    // its role in IFC 4.3's words (`IfcMaterialLayer.Category`): the covering the outer finish, the insulation
    // insulating, the rafters load bearing.
    let layer_sets: Vec<(usize, String, Vec<crate::building::Layer>)> = index
        .iter()
        .filter_map(|(owner, &k)| match by_uid.get(owner) {
            Some(&(_, Entity::Roof(r)))
                if !r.roof.layers.is_empty()
                    && elements.get(k).is_some_and(|e| e.class == Class::Roof) =>
            {
                use kentos_contracts::RoofLayerKind as K;
                let layers = r
                    .roof
                    .layers
                    .iter()
                    .map(|l| crate::building::Layer {
                        name: l.kind.label().to_owned(),
                        material: l.material.clone().or_else(|| {
                            (l.kind == K::Covering).then(|| r.roof.material_name().to_owned())
                        }),
                        thickness: l.thickness,
                        category: match l.kind {
                            K::Covering => Some("Outer finish"),
                            K::Insulation => Some("Insulation"),
                            K::Rafters => Some("LoadBearing"),
                            K::Battens | K::Waterproofing | K::Boarding => None,
                        },
                    })
                    .collect();
                Some((k, "Çatı katmanları".to_owned(), layers))
            }
            _ => None,
        })
        .collect();
    // The walls' layers and their styles' types (docs/adr/8105, IFC-04): each wall its own components as a material
    // layer set, from its left face towards its right, each layer its name, its material (as the model names materials:
    // Ad_Dayanım) and its thickness at the wall's width; each wall style its `IfcWallType`, its set the style's
    // components at the style's own width, the style's walls typed by it. A wall whose set is the style's shares it.
    let mut layer_sets = layer_sets;
    let mut types: Vec<crate::building::TypeObject> = Vec::new();
    // The style each type is of, beside it.
    let mut type_styles: Vec<String> = Vec::new();
    let layers_of =
        |components: &[WallComponent], width: f64| -> Option<Vec<crate::building::Layer>> {
            let thick = kentos_contracts::component_thicknesses(width, components)?;
            let layers: Vec<crate::building::Layer> = components
                .iter()
                .zip(thick)
                .map(|(c, t)| crate::building::Layer {
                    name: c.name.clone(),
                    material: c.material.clone().map(|m| material_named(m, arch)),
                    thickness: t,
                    category: None,
                })
                .collect();
            (!layers.is_empty()).then_some(layers)
        };
    for (owner, &k) in index {
        let Some(&(_, Entity::Wall(w))) = by_uid.get(owner) else {
            continue;
        };
        if elements.get(k).is_none_or(|e| e.class != Class::Wall)
            || layer_sets.iter().any(|(i, ..)| *i == k)
        {
            continue;
        }
        let Some(layers) = layers_of(&w.wall.components, w.wall.width) else {
            continue;
        };
        let style = w.wall.style.as_deref();
        let set_name = Some(wall_style_name(style))
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| "Duvar katmanları".into());
        layer_sets.push((k, set_name, layers));
        let Some(id) = style else { continue };
        match type_styles.iter().position(|s| s == id) {
            Some(at) => types[at].members.push(k),
            None => {
                type_styles.push(id.to_owned());
                let def = wall_styles
                    .iter()
                    .find(|d| d.id == id)
                    .cloned()
                    .or_else(|| {
                        kentos_contracts::builtin_wall_styles()
                            .into_iter()
                            .find(|d| d.id == id)
                    });
                let layer_set = def
                    .as_ref()
                    .and_then(|d| layers_of(&d.components, d.new_width()))
                    .map(|l| (wall_style_name(Some(id)), l));
                let seed = match &scope {
                    Some(b) => format!("kentos-duvar-tipi:{}:{id}", b.id),
                    None => format!("kentos-duvar-tipi:{id}"),
                };
                types.push(crate::building::TypeObject {
                    entity: "IFCWALLTYPE",
                    id: crate::step::fnv(&seed, 0),
                    name: wall_style_name(Some(id)),
                    predefined: "STANDARD",
                    layer_set,
                    profile_set: None,
                    members: vec![k],
                });
            }
        }
    }
    // The layered slabs' and the coverings' sets (docs/adr/8166; IFC-03, IFC-04; EK-6 Tablo 6.20's second way): from
    // the top, each layer over the structure, the structure (its material and thickness; a covering's plate its type's
    // words) and each layer under it; each its kind's word, its material and its role (`IfcMaterialLayer.Category`): a
    // slab's structure load bearing, the insulation insulating, the top finish an inner finish on a floor and an outer
    // one on a balcony or a terrace, the plaster under an inner finish unless open air is under it (a balcony, a floor
    // declared exterior). A slab with no layers keeps its one material. A level one's usage
    // (`IfcMaterialLayerSetUsage`): along its z axis (AXIS3), downwards (NEGATIVE) from its top, its offset over its
    // storey; a sloped one's none.
    let mut layer_usages: Vec<(usize, f64)> = Vec::new();
    for (owner, &k) in index {
        let Some(&(_, Entity::Slab(sl))) = by_uid.get(owner) else {
            continue;
        };
        let s = &sl.slab;
        if !elements
            .get(k)
            .is_some_and(|e| matches!(e.class, Class::Slab | Class::Covering))
            || layer_sets.iter().any(|(i, ..)| *i == k)
            || (s.covering.is_none() && s.layers.is_empty())
        {
            continue;
        }
        use kentos_contracts::SlabLayerKind as L;
        let outside_top = !matches!(s.role, SlabRole::Floor | SlabRole::Raft);
        let open_under = s.role == SlabRole::Balcony
            || (s.role == SlabRole::Floor && s.arch.external.as_ref().is_some_and(|x| x.external));
        let layer = |l: &kentos_contracts::SlabLayer, over: bool| crate::building::Layer {
            name: l.kind.label().to_owned(),
            material: material(l.material.clone()),
            thickness: l.thickness,
            category: match l.kind {
                L::Insulation => Some("Insulation"),
                L::Finish if over => Some(if outside_top {
                    "Outer finish"
                } else {
                    "Inner finish"
                }),
                L::Plaster if !over => Some(if open_under {
                    "Outer finish"
                } else {
                    "Inner finish"
                }),
                _ => None,
            },
        };
        let mut layers: Vec<crate::building::Layer> =
            s.layers.over.iter().map(|l| layer(l, true)).collect();
        layers.push(crate::building::Layer {
            name: s
                .covering
                .as_ref()
                .map_or_else(|| "Taşıyıcı".to_owned(), |c| c.words()),
            material: material(s.material.clone()),
            thickness: s.thickness,
            category: s.covering.is_none().then_some("LoadBearing"),
        });
        layers.extend(s.layers.under.iter().map(|l| layer(l, false)));
        let name = if s.covering.is_some() {
            "Kaplama katmanları"
        } else {
            "Döşeme katmanları"
        };
        layer_sets.push((k, name.to_owned(), layers));
        if s.slope.is_none() {
            layer_usages.push((k, s.offset));
        }
    }
    // The element types (docs/adr/8106, BIM-12): each project type of a column, beam, slab, roof, railing or stair is an
    // IFC type of the class its values make (a post's IfcMemberType, a covering's IfcCoveringType), its elements of
    // that class typed by it — one an exception made another class stays untyped. Its predefined type theirs when they
    // agree (NOTDEFINED else, and for USERDEFINED, whose word the type would need); its layer set theirs when they
    // share one.
    let element_types = arch.map_or(&[][..], |a| a.element_types.as_slice());
    // Each element's object, by its index.
    let entity_at: BTreeMap<usize, &Entity> = index
        .iter()
        .filter_map(|(owner, &k)| by_uid.get(owner).map(|&(_, e)| (k, e)))
        .collect();
    for t in element_types {
        use kentos_contracts::ElementTypeKind as K;
        let class = match t.kind {
            K::Column if t.values.contains_key("member") => Class::Member,
            K::Column => Class::Column,
            K::Beam if t.values.contains_key("member") => Class::Member,
            K::Beam => Class::Beam,
            K::Slab if t.values.contains_key("covering") => Class::Covering,
            K::Slab => Class::Slab,
            K::Roof => Class::Roof,
            K::Railing => Class::Railing,
            K::Stair => Class::Stair,
        };
        let entity = match class {
            Class::Column => "IFCCOLUMNTYPE",
            Class::Member => "IFCMEMBERTYPE",
            Class::Beam => "IFCBEAMTYPE",
            Class::Covering => "IFCCOVERINGTYPE",
            Class::Slab => "IFCSLABTYPE",
            Class::Roof => "IFCROOFTYPE",
            Class::Railing => "IFCRAILINGTYPE",
            _ => "IFCSTAIRTYPE",
        };
        let mut members: Vec<usize> = index
            .iter()
            .filter(|&(owner, &k)| {
                by_uid.get(owner).is_some_and(|&(_, e)| {
                    e.arch_info()
                        .and_then(|a| a.element_type.as_ref())
                        .is_some_and(|l| l.id == t.id)
                }) && elements.get(k).is_some_and(|e| e.class == class)
            })
            .map(|(_, &k)| k)
            .collect();
        if members.is_empty() {
            continue;
        }
        members.sort_unstable();
        members.dedup();
        let first = elements[members[0]].predefined;
        let predefined =
            if first != "USERDEFINED" && members.iter().all(|&k| elements[k].predefined == first) {
                first
            } else {
                "NOTDEFINED"
            };
        let set_of = |k: usize| {
            layer_sets
                .iter()
                .find(|(i, ..)| *i == k)
                .map(|(_, n, l)| (n.clone(), l.clone()))
        };
        let layer_set =
            set_of(members[0]).filter(|s| members.iter().all(|&k| set_of(k).as_ref() == Some(s)));
        // A column type's, a beam type's, a post type's or a rail type's section (docs/adr/8167, 8170), when its
        // elements share one.
        let section_of = |k: usize| section(entity_at.get(&k).copied(), &elements[k]);
        let profile_set = section_of(members[0])
            .filter(|p| members.iter().all(|&k| section_of(k).as_ref() == Some(p)))
            .map(|p| crate::building::ProfileSet {
                name: t.name.clone(),
                ..p
            });
        let seed = match &scope {
            Some(b) => format!("kentos-eleman-tipi:{}:{}", b.id, t.id),
            None => format!("kentos-eleman-tipi:{}", t.id),
        };
        types.push(crate::building::TypeObject {
            entity,
            id: crate::step::fnv(&seed, 0),
            name: t.name.clone(),
            predefined,
            layer_set,
            profile_set,
            members,
        });
    }
    for t in &mut types {
        t.members.sort_unstable();
    }
    (layer_sets, layer_usages, types)
}

/// Each room's coverings: a covering bound to a room is that room's; one drawn by hand covers the room it stands in.
#[allow(clippy::too_many_arguments)]
pub(super) fn covers(
    by_uid: &BTreeMap<String, (u128, &Entity)>,
    elements: &[Element],
    spaces: &[Space],
) -> Vec<(usize, Vec<usize>)> {
    // Each room's coverings (docs/adr/8127; IFC 4.3 `IfcRelCoversSpaces`): a covering bound to a room (its outline
    // the room's, docs/adr/0771 §4) is that room's; one drawn by hand is the room on its storey its inside point stands
    // in; one in no room covers none.
    let covers: Vec<(usize, Vec<usize>)> = {
        use kentos_geometry_core::geom::arrangement::{Area, Ring};
        let area_of = |rings: &[Vec<[f64; 2]>], bulges: &[Vec<f64>]| -> Vec<Area> {
            let ring = |i: usize| Ring {
                pts: kentos_geometry_core::coords::Coords::plane(
                    rings[i]
                        .iter()
                        .map(|p| kentos_geometry_core::Vec2 { x: p[0], y: p[1] })
                        .collect(),
                ),
                bulges: bulges
                    .get(i)
                    .filter(|b| b.iter().any(|x| *x != 0.0))
                    .cloned(),
            };
            if rings.is_empty() {
                return Vec::new();
            }
            vec![Area {
                outer: ring(0),
                holes: (1..rings.len()).map(ring).collect(),
            }]
        };
        let rooms: Vec<(usize, Vec<Area>)> = spaces
            .iter()
            .enumerate()
            .map(|(i, sp)| (i, area_of(&sp.rings, &sp.bulges)))
            .collect();
        let mut out: Vec<(usize, Vec<usize>)> = Vec::new();
        for (k, el) in elements
            .iter()
            .enumerate()
            .filter(|(_, el)| el.class == Class::Covering)
        {
            let Some(id) = el.id else { continue };
            let bound = by_uid
                .values()
                .find(|(bits, _)| *bits == id)
                .and_then(|(_, e)| match e {
                    Entity::Slab(s) => s
                        .slab
                        .bound
                        .as_ref()
                        .filter(|b| b.source == kentos_contracts::SlabSourceKind::Space)
                        .and_then(|b| b.space.clone()),
                    _ => None,
                });
            let room = match bound {
                Some(uid) => kentos_contracts::EntityId::parse(&uid)
                    .map(|u| u128::from_be_bytes(u.0))
                    .and_then(|bits| spaces.iter().position(|sp| sp.id == Some(bits))),
                None => {
                    // Its inside point, from its body's first outline.
                    let at = el.shapes.iter().find_map(|sh| match sh {
                        Shape::Prism { rings, bulges, .. } => {
                            kentos_geometry_core::geom::space::label_at(&area_of(rings, bulges))
                        }
                        _ => None,
                    });
                    at.and_then(|p| {
                        rooms.iter().find(|(i, areas)| {
                            spaces[*i].storey == el.storey
                                && areas
                                    .iter()
                                    .any(|a| kentos_geometry_core::geom::region::inside_area(a, p))
                        })
                    })
                    .map(|(i, _)| *i)
                }
            };
            if let Some(r) = room {
                match out.iter_mut().find(|(s, _)| *s == r) {
                    Some((_, list)) => list.push(k),
                    None => out.push((r, vec![k])),
                }
            }
        }
        out
    };
    covers
}

/// The emsal zones, each storey's rooms by how they count, and the units as groups of their rooms.
#[allow(clippy::too_many_arguments)]
pub(super) fn zones_and_groups(
    storey_scope: &str,
    emsal: &[EmsalArea],
    groups: &[UnitGroup],
    levels: &[(String, String, f64, Option<f64>)],
    spaces: &[Space],
    storey_of: &dyn Fn(Option<&str>) -> usize,
    storey_roofs: &BTreeMap<usize, Vec<crate::under_roof::UnderFace>>,
    storeys: &[Storey],
) -> (Vec<Zone>, Vec<Group>) {
    // The emsal zones (docs/adr/8069): each storey's rooms by how they count, between its floor and its rooms' tops; on a
    // storey whose rooms rise to a roof's underside, cut by the same faces (docs/adr/8123): its tallest room's top would
    // stand out of the roof's slopes as a box.
    let mut zone_keys: Vec<String> = Vec::new();
    let zones: Vec<Zone> = emsal
        .iter()
        .filter(|a| a.rings.iter().any(|r| r.len() >= 3))
        .map(|a| {
            // Derived from the level and how its rooms count (docs/adr/8117).
            let mut key = format!(
                "{storey_scope}|{}|{:?}",
                a.level.as_deref().unwrap_or(""),
                a.count
            );
            while zone_keys.contains(&key) {
                key.push('+');
            }
            zone_keys.push(key.clone());
            let storey = storey_of(a.level.as_deref());
            let (state, words, description) = emsal_state(a);
            let storey_name = storeys.get(storey).map_or_else(String::new, |s| {
                s.long_name.clone().unwrap_or_else(|| s.name.clone())
            });
            let top = spaces
                .iter()
                .filter(|s| s.storey == storey)
                .map(|s| s.top)
                .fold(
                    levels.get(storey).and_then(|l| l.3).unwrap_or(0.0),
                    f64::max,
                );
            let under = storey_roofs
                .get(&storey)
                .and_then(|faces| crate::under_roof::pieces(&a.rings, &[], faces));
            let (top, body) = match &under {
                Some(p) => (crate::under_roof::top(p), crate::under_roof::shapes(p, 0.0)),
                None => (top, Vec::new()),
            };
            Zone {
                id: Some(crate::step::derived_id("emsal", &key)),
                name: name("MZN", &format!("Emsal {state} {storey_name}")),
                long_name: Some(format!("{storey_name} {words}")),
                description: Some(description),
                object_type: Some("EMSAL".into()),
                predefined: "USERDEFINED",
                storey,
                rings: a.rings.clone(),
                bottom: 0.0,
                top: if top > 0.0 { top } else { 3.0 },
                psets: vec![Pset {
                    name: "TREpys_EmsalOzellikSeti".into(),
                    props: vec![("EmsalDurumu".into(), Value::Label(state.into()))],
                }],
                body,
                table: a.table,
            }
        })
        .collect();
    // The units as groups of their rooms (EK-6 Tablo 6.68): an independent unit, an annex, a common area.
    let group_list: Vec<Group> = groups
        .iter()
        .map(|g| {
            use kentos_contracts::UnitKind as K;
            let kind = match g.kind {
                K::Unit => "Bağımsız bölüm",
                K::Annex => "Eklenti",
                K::Common => "Ortak alan",
                K::Outdoor => "Dış alan",
            };
            let spaces_of: Vec<usize> = spaces
                .iter()
                .enumerate()
                .filter(|(_, s)| s.id.is_some_and(|id| g.rooms.contains(&id)))
                .map(|(i, _)| i)
                .collect();
            Group {
                id: g.id,
                name: name("ZON", &g.number),
                long_name: Some(
                    g.name
                        .clone()
                        .unwrap_or_else(|| format!("{kind} {}", g.number)),
                ),
                object_type: Some(kind.into()),
                spaces: spaces_of,
                psets: Vec::new(),
            }
        })
        .filter(|g| !g.spaces.is_empty())
        .collect();
    (zones, group_list)
}

/// The curtain walls with their mullions, transoms and panels, and a stair's or a ramp's railings.
#[allow(clippy::too_many_arguments)]
pub(super) fn curtains_and_railings(
    by_uid: &BTreeMap<String, (u128, &Entity)>,
    curtains: &[(String, Vec<(usize, Part)>)],
    elements: &mut Vec<Element>,
    exact: &[Option<ExactShapes>],
    index: &mut BTreeMap<String, usize>,
    levels: &[(String, String, f64, Option<f64>)],
    rails: &[(String, usize, Vec<usize>)],
    solids: &[Solid],
    storey_of: &dyn Fn(Option<&str>) -> usize,
    wall_style_name: &dyn Fn(Option<&str>) -> String,
    written: &mut Written,
) {
    // The curtain walls (docs/adr/8070 §7; EK-6 Tablo 6.21, 6.40): each an IfcCurtainWall whose own body is its panels
    // (EK-5 has no panel class: K45), and its mullions and transoms each an IfcMember MULLION, its parts.
    for (owner, pieces) in curtains {
        let Some(&(id, e)) = by_uid.get(owner) else {
            continue;
        };
        let Entity::Wall(w) = e else { continue };
        let Some(grid) = w.wall.curtain.as_ref() else {
            continue;
        };
        let storey = storey_of(level_of(e));
        let floor = levels[storey].2;
        let panels: Vec<Shape> = pieces
            .iter()
            .filter(|(_, p)| *p == Part::Panel)
            .flat_map(|(i, _)| shapes(&solids[*i], exact.get(*i), floor))
            .collect();
        let whole = elements.len();
        index.insert(owner.clone(), whole);
        let words = match w.wall.style.as_deref() {
            Some(style) => wall_style_name(Some(style)),
            None => "Giydirme cephe".to_owned(),
        };
        elements.push(Element {
            class: Class::CurtainWall,
            id: Some(id),
            object: None,
            name: name(Class::CurtainWall.code(), &words),
            description: None,
            tag: Some(owner.clone()),
            predefined: "USERDEFINED",
            object_type: Some("Giydirme cephe".to_owned()),
            part_of: None,
            storey,
            shapes: panels,
            overall: None,
            material: material(grid.panel.clone()),
            psets: Vec::new(),
            qtos: Vec::new(),
            stand_in: false,
        });
        written.curtain_walls += 1;
        for (i, part) in pieces {
            let (k, words) = match part {
                Part::Mullion(k) => (*k as u64, "Dikme"),
                Part::Transom(k) => (1_000_000 + *k as u64, "Kayıt"),
                _ => continue,
            };
            let body = shapes(&solids[*i], exact.get(*i), floor);
            if body.is_empty() {
                continue;
            }
            elements.push(Element {
                class: Class::Member,
                id: Some(crate::step::fnv(owner, k)),
                object: Some(id),
                name: name(Class::Member.code(), words),
                description: None,
                tag: Some(owner.clone()),
                predefined: "MULLION",
                object_type: None,
                part_of: Some(whole),
                storey,
                shapes: body,
                overall: None,
                material: material(grid.frames.clone()),
                psets: Vec::new(),
                qtos: Vec::new(),
                stand_in: false,
            });
            written.members += 1;
        }
    }
    // A stair's and a ramp's railings (docs/adr/8128; IFC 4.3 IfcStair, IfcRamp: their railings may be in their
    // aggregation): each side's an IfcRailing BALUSTRADE as a drawn balustered railing is, its body its top rail's
    // pieces and its balusters, a part of its stair or its ramp.
    for (owner, side, pieces) in rails {
        let (Some(&whole), Some(&(id, _))) = (index.get(owner), by_uid.get(owner)) else {
            continue;
        };
        let (storey, floor) = (elements[whole].storey, levels[elements[whole].storey].2);
        let body: Vec<Shape> = pieces
            .iter()
            .flat_map(|&i| {
                shapes(&solids[i], exact.get(i), floor)
                    .into_iter()
                    .chain(balusters(&solids[i], floor))
            })
            .collect();
        if body.is_empty() {
            continue;
        }
        elements.push(Element {
            class: Class::Railing,
            id: Some(crate::step::fnv(owner, 2_000_000 + *side as u64)),
            object: Some(id),
            name: name(Class::Railing.code(), "Korkuluk"),
            description: None,
            tag: Some(owner.clone()),
            predefined: "BALUSTRADE",
            object_type: None,
            part_of: Some(whole),
            storey,
            shapes: body,
            overall: None,
            material: None,
            psets: Vec::new(),
            qtos: Vec::new(),
            stand_in: false,
        });
        written.railings += 1;
    }
}

/// Each wall's Pset_WallCommon IsExternal: on its storey's outline, or as declared; a curtain wall's frames as it is.
#[allow(clippy::too_many_arguments)]
pub(super) fn exterior(
    by_uid: &BTreeMap<String, (u128, &Entity)>,
    elements: &mut [Element],
    index: &BTreeMap<String, usize>,
    storeys: &[Storey],
) -> Vec<bool> {
    // Pset_WallCommon's IsExternal (EK-6 Tablo 6.66): a wall with a corner on the outline of its storey's walls and
    // columns together. The columns close it: the section model stops the walls at them, and the walls of a framed
    // storey alone are pieces with an outline each, an inner wall's end on it (the section building: all 8 inner
    // walls outside).
    let mut exterior: Vec<bool> = vec![false; elements.len()];
    for s in 0..storeys.len() {
        let mut rings: Vec<Vec<P>> = Vec::new();
        let mut whose: Vec<usize> = Vec::new();
        for (k, el) in elements.iter().enumerate().filter(|(_, el)| {
            matches!(el.class, Class::Wall | Class::Column | Class::Member) && el.storey == s
        }) {
            for sh in &el.shapes {
                if let Shape::Prism {
                    rings: rs, bulges, ..
                } = sh
                {
                    for r in &flat_rings(rs, bulges) {
                        rings.push(r.iter().map(|p| P::new(p[0], p[1])).collect());
                        whose.push(k);
                    }
                }
            }
        }
        for i in kentos_geometry_core::geom::wall::exterior(&rings) {
            let k = whose[i];
            match elements[k].class {
                Class::Wall => exterior[k] = true,
                // A curtain wall is outside where one of its frames is on the outline; a post or a rail where it is
                // (docs/adr/8070 §8).
                Class::Member => match elements[k].part_of {
                    Some(whole) => exterior[whole] = true,
                    None => exterior[k] = true,
                },
                _ => {}
            }
        }
    }
    // A wall's declared exterior role over the drawing's reading (docs/adr/8124; a curtain wall's too): its doors,
    // windows and frames follow it.
    for (owner, &k) in index {
        if let Some(&(_, e @ Entity::Wall(_))) = by_uid.get(owner)
            && let Some(x) = e.arch_info().and_then(|a| a.external.as_ref())
            && matches!(elements[k].class, Class::Wall | Class::CurtainWall)
        {
            exterior[k] = x.external;
        }
    }
    // A curtain wall's frames are as outside as it is.
    for k in 0..elements.len() {
        if let Some(whole) = elements[k].part_of {
            exterior[k] = exterior[whole];
        }
    }
    for (k, el) in elements.iter_mut().enumerate() {
        let set = match (el.class, el.part_of) {
            (Class::Wall, _) => "Pset_WallCommon",
            (Class::CurtainWall, _) => "Pset_CurtainWallCommon",
            (Class::Member, _) => "Pset_MemberCommon",
            _ => continue,
        };
        el.psets.push(Pset {
            name: set.into(),
            props: vec![("IsExternal".into(), Value::Bool(exterior[k]))],
        });
    }
    exterior
}

/// Each storey's structural slab level and heights, its and the building's net floor area, and the building's heights.
#[allow(clippy::too_many_arguments)]
pub(super) fn storey_heights(
    net_floor: &[Option<f64>],
    storey_roofs: &BTreeMap<usize, Vec<crate::under_roof::UnderFace>>,
    storeys: &mut [Storey],
    votes: &[Vec<Vote>],
    zero: f64,
) -> Vec<(String, Value)> {
    // Each storey's structural slab level (EK-6 Tablo 6.8 `ElevationOfSSLRelative`, over the building's ±0.00) and its
    // heights (IFC 4.3 `GrossHeight`: from the construction floor's top to the top of the one over it; `NetHeight`: to
    // its underside): what more than half its rooms' area stands on and under (docs/adr/8076 §3). None where the level
    // varies with none prominent (Tablo 6.8: "bu özellik girilmeyebilir").
    let mut storey_heights: Vec<(Option<f64>, Option<f64>)> = Vec::new();
    for (storey_at, (storey, v)) in storeys.iter_mut().zip(votes).enumerate() {
        let total: f64 = v.iter().map(|x| x.weight).sum();
        let ssl = prominent(v.iter().map(|x| (x.ssl, x.weight)), total);
        let gross = prominent(v.iter().map(|x| (x.gross, x.weight)), total);
        let net = prominent(v.iter().map(|x| (x.net, x.weight)), total);
        // What Tablo 6.8 lets go unentered (docs/adr/8124): a level that varies (two known ones, none prominent); the
        // heights of a storey whose rooms rise to a roof's underside, which are not constant.
        let mut known: Vec<f64> = v.iter().filter_map(|x| x.ssl).collect();
        known.sort_by(f64::total_cmp);
        known.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        if ssl.is_none() && known.len() > 1 {
            storey.unentered.push((
                "ElevationOfSSLRelative",
                "taşıyıcı döşemenin kotu değişiyor, baskın kot yok",
            ));
        }
        if storey_roofs.contains_key(&storey_at) {
            if gross.is_none() {
                storey.unentered.push((
                    "GrossHeight",
                    "mahalleri çatının altına yükseliyor: yükseklik sabit değil",
                ));
            }
            if net.is_none() {
                storey.unentered.push((
                    "NetHeight",
                    "mahalleri çatının altına yükseliyor: yükseklik sabit değil",
                ));
            }
        }
        if let Some(l) = ssl {
            storey.psets.push(Pset {
                name: "Pset_BuildingStoreyCommon".into(),
                props: vec![("ElevationOfSSLRelative".into(), Value::Length(l - zero))],
            });
        }
        let mut q = Vec::new();
        if let Some(h) = gross {
            q.push(("GrossHeight".to_owned(), Value::Length(h)));
        }
        if let Some(h) = net {
            q.push(("NetHeight".to_owned(), Value::Length(h)));
        }
        if !q.is_empty() {
            storey.qtos.push(Qto {
                name: "Qto_BuildingStoreyBaseQuantities".into(),
                quantities: q,
            });
        }
        storey_heights.push((gross, net));
    }
    // A storey's and the building's net floor area (EK-6 Tablo 6.8, 6.7): its rooms' net areas summed; the building's
    // heights its storeys', only where they are the same for all (Tablo 6.7: "sadece yüksekliğin sabit olduğu durumda").
    for (storey, net) in storeys.iter_mut().zip(net_floor) {
        if let Some(a) = net {
            match storey
                .qtos
                .iter_mut()
                .find(|q| q.name == "Qto_BuildingStoreyBaseQuantities")
            {
                Some(q) => q.quantities.push(("NetFloorArea".into(), Value::Area(*a))),
                None => storey.qtos.push(Qto {
                    name: "Qto_BuildingStoreyBaseQuantities".into(),
                    quantities: vec![("NetFloorArea".into(), Value::Area(*a))],
                }),
            }
        }
    }
    let mut building_quantities = Vec::new();
    // `Height` the storeys' gross height, `EavesHeight` their net height (Tablo 6.7's text and IFC 4.3's: "bu katın
    // standart net yüksekliği"; docs/adr/8076 §4), each where every storey has the same.
    let constant = |h: Vec<Option<f64>>| -> Option<f64> {
        let first = (*h.first()?)?;
        h.iter()
            .all(|x| x.is_some_and(|x| (x - first).abs() <= 1e-9))
            .then_some(first)
    };
    if let Some(h) = constant(storey_heights.iter().map(|s| s.0).collect()) {
        building_quantities.push(("Height".to_owned(), Value::Length(h)));
    }
    if let Some(h) = constant(storey_heights.iter().map(|s| s.1).collect()) {
        building_quantities.push(("EavesHeight".to_owned(), Value::Length(h)));
    }
    if net_floor.iter().any(Option::is_some) {
        let total: f64 = net_floor.iter().flatten().sum();
        building_quantities.push(("NetFloorArea".to_owned(), Value::Area(total)));
    }
    building_quantities
}

/// The author's declarations: each element's fire resistance class and exit role, its material named with its strength.
#[allow(clippy::too_many_arguments)]
pub(super) fn declarations(
    arch: Option<&ArchSettings>,
    elements: &mut [Element],
    entities: &[(u128, String, &Entity)],
    wall_styles: &[kentos_contracts::WallStyleDef],
) {
    // The author's declarations (docs/adr/8068): each element's fire resistance class and exit role, its material
    // named with its strength.
    {
        let at: std::collections::HashMap<u128, usize> = elements
            .iter()
            .enumerate()
            .filter_map(|(i, e)| Some((e.id?, i)))
            .collect();
        for (id, _, e) in entities {
            let Some(&i) = at.get(id) else { continue };
            let class = elements[i].class;
            let (fire, exit) = declared(e, wall_styles, arch);
            if let (Some(set), Some(f)) = (common_set(class), fire) {
                give(&mut elements[i].psets, set, "FireRating", Value::Label(f));
            }
            // A sloped member's slope to the horizontal (docs/adr/8130; EK-6 Tablo 6.40's optional
            // `Pset_MemberCommon.Slope`), as a sloped slab's pitch is written.
            if let Entity::Beam(b) = e
                && b.beam.rise.is_some()
                && class == Class::Member
            {
                give(
                    &mut elements[i].psets,
                    "Pset_MemberCommon",
                    "Slope",
                    Value::PlaneAngle(crate::math::atan(b.beam.grade().abs())),
                );
            }
            if let (Some(set), Some(x)) = (common_set(class), exit)
                && matches!(class, Class::Door | Class::Stair)
            {
                give(&mut elements[i].psets, set, "FireExit", Value::Bool(x));
            }
            // A wall's declared load-bearing role (docs/adr/8090; EK-6 Tablo 6.133 `Pset_WallCommon.LoadBearing`): its own,
            // else its wall style's (docs/adr/8137), on the wall as its class is.
            if let Entity::Wall(w) = e
                && class == Class::Wall
                && let Some(b) = w.wall.arch.load_bearing.as_ref().or_else(|| {
                    let id = w.wall.style.as_deref()?;
                    wall_styles
                        .iter()
                        .find(|s| s.id == id)?
                        .load_bearing
                        .as_ref()
                })
            {
                give(
                    &mut elements[i].psets,
                    "Pset_WallCommon",
                    "LoadBearing",
                    Value::Bool(b.bearing),
                );
            }
        }
        for e in elements.iter_mut() {
            if let Some(m) = e.material.take() {
                e.material = Some(material_named(m, arch));
            }
        }
    }
}

/// The openings, each with its door or window, and the walls and slabs they are opened in.
#[allow(clippy::too_many_arguments)]
pub(super) fn openings<'g>(
    arch: Option<&ArchSettings>,
    by_uid: &BTreeMap<String, (u128, &Entity)>,
    elements: &mut Vec<Element>,
    exterior: &[bool],
    gaps: &'g [Gap],
    index: &BTreeMap<String, usize>,
    levels: &[(String, String, f64, Option<f64>)],
    written: &mut Written,
) -> (Vec<Opening>, std::collections::BTreeSet<&'g str>) {
    // The openings, each with its door or window (EK-6 Tablo 6.25, 6.67).
    let mut openings: Vec<Opening> = Vec::new();
    let mut opened: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for gap in gaps {
        let Some(owner) = gap.owner.as_ref() else {
            continue;
        };
        // One opening element per opening: a second outline of it would give its door a second GlobalId.
        if opened.contains(owner.as_str()) {
            continue;
        }
        let Some(&(id, Entity::Opening(o))) = by_uid.get(owner) else {
            continue;
        };
        let Some(&host) = index.get(&o.opening.host) else {
            continue;
        };
        // In a curtain wall a door or a window is one of its parts in place of panels, no opening through it (IFC 4.3
        // IfcDoor, IfcWindow: a part of an element assembly, typically an IfcCurtainWall; docs/adr/8129); a bare
        // opening there is an empty cell, nothing of its own.
        let curtain = elements[host].class == Class::CurtainWall;
        if curtain && !matches!(gap.form, OpeningForm::Door | OpeningForm::Window) {
            opened.insert(owner.as_str());
            continue;
        }
        let storey = elements[host].storey;
        let floor = levels[storey].2;
        let ring: Vec<[f64; 2]> = gap.ring.iter().map(|p| pt(*p)).collect();
        let (bottom, top) = (gap.sill - floor, gap.head - floor);
        let mark = o.opening.number.clone();
        // Its Tag (docs/adr/8124): its number, else its type's joinery code, else its id.
        let code = o
            .opening
            .style
            .as_deref()
            .and_then(|id| arch.and_then(|a| a.opening_types.iter().find(|t| t.id == id)))
            .and_then(|t| t.code.clone());
        let filler = match gap.form {
            OpeningForm::Door | OpeningForm::Window => {
                let door = gap.form == OpeningForm::Door;
                let (class, pset) = if door {
                    written.doors += 1;
                    (Class::Door, "Pset_DoorCommon")
                } else {
                    written.windows += 1;
                    (Class::Window, "Pset_WindowCommon")
                };
                let words = mark
                    .clone()
                    .unwrap_or_else(|| if door { "Kapı" } else { "Pencere" }.into());
                elements.push(Element {
                    class,
                    id: Some(id),
                    object: None,
                    name: name(class.code(), &words),
                    description: None,
                    tag: Some(
                        mark.clone()
                            .or_else(|| code.clone())
                            .unwrap_or_else(|| owner.clone()),
                    ),
                    predefined: if door { "DOOR" } else { "WINDOW" },
                    object_type: None,
                    part_of: curtain.then_some(host),
                    storey,
                    shapes: vec![Shape::Prism {
                        rings: vec![filler_ring(
                            &o.opening.place,
                            o.opening.build.as_ref(),
                            o.opening.side == OpeningSide::Right,
                            &ring,
                        )],
                        bulges: Vec::new(),
                        bottom,
                        top,
                    }],
                    overall: Some((gap.head - gap.sill, o.opening.width)),
                    material: None,
                    psets: vec![Pset {
                        name: pset.into(),
                        props: vec![(
                            "IsExternal".into(),
                            Value::Bool(exterior.get(host).copied().unwrap_or(false)),
                        )],
                    }],
                    qtos: Vec::new(),
                    stand_in: false,
                });
                Some(elements.len() - 1)
            }
            _ => None,
        };
        opened.insert(owner.as_str());
        if curtain {
            continue;
        }
        written.openings += 1;
        openings.push(Opening {
            // Derived from the door or window that makes it (docs/adr/8117).
            id: Some(crate::step::derived_id("opening", owner)),
            name: name("ACL", mark.as_deref().unwrap_or("Açıklık")),
            host,
            ring,
            bulges: gap.bulges.clone(),
            bottom,
            top,
            filler,
            predefined: if gap.form == OpeningForm::Niche {
                "RECESS"
            } else {
                "OPENING"
            },
        });
    }
    (openings, opened)
}

/// The chimneys: a flue and the stack over it, and flues over one another, one chimney where they meet in plan.
#[allow(clippy::too_many_arguments)]
pub(super) fn chimneys(
    elements: &mut Vec<Element>,
    levels: &[(String, String, f64, Option<f64>)],
    openings: &mut [Opening],
    pieces: &[Piece],
    written: &mut Written,
) {
    // The chimneys (EK-6 Tablo 6.14): a flue and the stack over it, and the flues over one another, are one chimney
    // where one's middle lies in the other's outline in plan; its storey the lowest piece's.
    for members in chimney_groups(pieces) {
        let low = &pieces[members[0]];
        let (storey, floor) = (low.storey, levels[low.storey].2);
        let flue = members.iter().find_map(|&i| pieces[i].flue.as_ref());
        let stack = members.iter().find_map(|&i| pieces[i].stack.as_ref());
        let words = stack.map_or("Baca", |s| s.3);
        let (id, object, tag) = match (flue, stack) {
            (Some((bits, uid, ..)), _) => (*bits, None, uid.clone()),
            (None, Some((roof_bits, roof, k, _))) => (
                crate::step::fnv(&format!("{roof}/baca"), *k as u64),
                Some(*roof_bits),
                format!("{roof}/{}", k + 1),
            ),
            (None, None) => continue,
        };
        // Its material: the wall its lowest flue is in, else the stack's masonry as the section draws it (K43).
        let made_of = flue
            .and_then(|f| f.3.clone())
            .or_else(|| stack.map(|_| "Tuğla".to_owned()));
        let k = elements.len();
        elements.push(Element {
            class: Class::Chimney,
            id: Some(id),
            object,
            name: name(Class::Chimney.code(), words),
            description: None,
            tag: Some(tag),
            predefined: "USERDEFINED",
            object_type: Some(words.to_owned()),
            part_of: None,
            storey,
            shapes: members
                .iter()
                .map(|&i| Shape::Prism {
                    rings: vec![pieces[i].ring.clone()],
                    bulges: Vec::new(),
                    bottom: pieces[i].bottom - floor,
                    top: pieces[i].top - floor,
                })
                .collect(),
            overall: None,
            material: made_of,
            psets: Vec::new(),
            qtos: Vec::new(),
            stand_in: false,
        });
        written.chimneys += 1;
        for &i in &members {
            if let Some((_, _, o, _)) = pieces[i].flue {
                openings[o].filler = Some(k);
            }
        }
    }
}

/// The spaces made, each storey's roof faces its rooms rise to, the spaces' net areas and the rooms' votes for their
/// storeys.
type SpacesMade = (
    Vec<Space>,
    BTreeMap<usize, Vec<crate::under_roof::UnderFace>>,
    Vec<Option<f64>>,
    Vec<Vec<Vote>>,
);

/// The roofs' material layer sets (each roof's index, its name and its layers), their slopes and their type objects.
type RoofLayers = (
    Vec<(usize, String, Vec<crate::building::Layer>)>,
    Vec<(usize, f64)>,
    Vec<crate::building::TypeObject>,
);
