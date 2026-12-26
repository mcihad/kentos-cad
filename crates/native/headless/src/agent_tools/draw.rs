//! `scene.draw`: many objects in one call (docs/adr/9520 §2). An agent drawing a plan command by command spends a
//! model turn on finding, describing, planning and writing each; here it writes the whole plan as a short list
//! (`{"kind": "wall", "pts": [[0,0],[8,0]]}`), layers by name, an item naming another by its `as`.
//!
//! The list is only translated: every item becomes a step of a product command and the steps run as one change set
//! (`cad.changeset.apply`), one undo step, under the owner's guard. Nothing is computed here and nothing is written
//! past a command, so what an item means, refuses and warns is the command's.

use serde_json::{Map, Value, json};

use super::{Guard, Host, Tool, batch_steps};
use crate::HeadlessError;

/// The most items one call takes: a longer list is a second call.
const MOST_ITEMS: usize = 2_000;

/// Where a group's step goes among the others: an item may name one of an earlier rank, whatever the list's order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    Walls,
    Columns,
    Openings,
    Slabs,
    Spaces,
    Objects,
    /// One step each: a dimension, a block's insert.
    Single,
    /// A command written as it is, in the list's order, after everything drawn.
    Command,
}

/// Items of one command on one layer: a step of the change set.
struct Group {
    rank: Rank,
    command: String,
    layer: Option<String>,
    /// The array of the command's input the items go in; none: `items` holds the one whole input.
    list: Option<&'static str>,
    /// The field of the command's output that gives the ids in the items' order; none: it gives `uid`.
    output: Option<&'static str>,
    items: Vec<Value>,
}

/// Where an item was put: its group and its place in it.
struct Placed {
    group: usize,
    index: usize,
}

fn refused(at: usize, why: impl std::fmt::Display) -> HeadlessError {
    HeadlessError::new("invalid_input", format!("items[{at}]: {why}"))
}

/// The tool as a host lists it.
pub(super) fn tool() -> Tool {
    let point =
        json!({ "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 3 });
    let points = json!({ "type": "array", "items": point });
    let item = json!({
        "type": "object",
        "properties": {
            "kind": { "type": "string", "enum": ["line", "polyline", "area", "rectangle", "circle", "arc", "point",
                "text", "wall", "door", "window", "opening", "column", "space", "slab", "dimension", "block", "command"] },
            "as": { "type": "string", "description": "Öğenin adı (harf, rakam, _); başka bir öğe ona bununla başvurur." },
            "layer": { "type": "string", "description": "Katmanın adı ya da kimliği; yoksa açılır. Verilmezse çağrının layer'ı, o da yoksa etkin katman." },
            "pts": { "type": "array", "items": point, "description": "Köşeler: line, polyline, area, wall, slab; dimension'da ölçülecek noktalar (zincir ölçü için ikiden çok)." },
            "at": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 3,
                "description": "Yer: circle ve arc'ın merkezi, rectangle'ın köşesi, text, point, column, block; space ve slab'ın içinde bir nokta; kapı ve pencerede duvarın üstündeki yer." },
            "size": { "type": "array", "items": { "type": "number" }, "minItems": 1, "maxItems": 2, "description": "rectangle ve column: en, boy." },
            "r": { "type": "number", "description": "Yarıçap." },
            "from": { "type": "number", "description": "arc: başlangıç açısı, derece (doğudan saat yönünün tersine)." },
            "to": { "type": "number", "description": "arc: bitiş açısı, derece." },
            "holes": { "type": "array", "items": points, "description": "area'nın delikleri." },
            "bulges": { "type": "array", "items": { "type": "number" }, "description": "Kenar yayları (tan(açı/4))." },
            "closed": { "type": "boolean" },
            "text": { "type": "string" },
            "height": { "type": "number", "description": "text: yazı yüksekliği; wall: duvar yüksekliği (m)." },
            "rotation": { "type": "number", "description": "Derece, saat yönünün tersine." },
            "align": { "type": "string", "description": "text: at'in yazıdaki yeri (middleCenter, baselineCenter …)." },
            "width": { "type": "number", "description": "wall: kalınlık; door, window, opening: genişlik (m)." },
            "justify": { "type": "string", "enum": ["left", "center", "right"], "description": "wall: çizginin duvardaki yeri; verilmezse ortası." },
            "style": { "type": "string", "description": "wall: duvar stili; dimension: ölçü stili." },
            "wall": { "type": "string", "description": "door, window, opening: duvarın bu listedeki adı (as) ya da kalıcı kimliği." },
            "along": { "type": "number", "description": "at yerine: ortasının duvarın başından uzaklığı (m)." },
            "type": { "type": "string", "description": "Tür adı: Kapı 90, Kapı 80, İki kanatlı kapı 140, Sürme kapı 160, Pencere 120, Sabit pencere 100, Boşluk 100 ya da projenin türü; verilmezse biçimin ilki. Başka genişlik için width." },
            "hand": { "type": "string", "enum": ["start", "end"], "description": "Menteşe duvarın başına mı sonuna mı yakın." },
            "side": { "type": "string", "enum": ["left", "right"], "description": "Duvarın hangi yanına açıldığı." },
            "sill": { "type": "number", "description": "Parapet (m)." },
            "head": { "type": "number", "description": "Lento altı (m)." },
            "name": { "type": "string", "description": "space: mahal adı; block: blok adı." },
            "number": { "type": "string", "description": "space, door, window: numara." },
            "usage": { "type": "string", "description": "space: kullanım." },
            "shape": { "type": "string", "enum": ["rect", "round"], "description": "column." },
            "thickness": { "type": "number", "description": "slab (m)." },
            "offset": { "type": "number", "description": "dimension: ölçü çizgisinin uzaklığı; pozitif, ilk noktadan ikinciye bakınca solda (m)." },
            "color": { "type": "string", "description": "#RRGGBB; verilmezse katmanın rengi." },
            "command": { "type": "string", "description": "kind: command için katalog komutu." },
            "input": { "type": "object", "description": "O komutun girdisi; \"$ad\" as ile adlanan öğenin kimliğidir, layerId'ye katman adı yazılabilir." }
        },
        "required": ["kind"]
    });
    Tool {
        name: "scene.draw",
        title: "Çiz",
        description: "Çizmenin en hızlı yolu: bir planın bütün nesnelerini tek çağrıda, tek geri alma adımında çizer. \
                      Komut aramak ya da şema okumak gerekmez. Noktalar [x, y], metre. Duvar, kapı, pencere, kolon, \
                      mahal ve döşeme gerçek mimari nesnelerdir (çizgi değil). Örnek: {\"layers\":[{\"name\":\"Duvar\",\
                      \"color\":\"#E0B040\"}],\"items\":[{\"kind\":\"wall\",\"as\":\"dis\",\"layer\":\"Duvar\",\
                      \"pts\":[[0,0],[8,0],[8,6],[0,6]],\"closed\":true,\"width\":0.25},{\"kind\":\"door\",\
                      \"layer\":\"Kapı\",\"wall\":\"dis\",\"at\":[2,0],\"type\":\"Kapı 90\"},{\"kind\":\"space\",\
                      \"layer\":\"Mahal\",\"at\":[4,3],\"name\":\"Salon\"}]}. Yalnız ekleyen çağrı hemen yazılır; var \
                      olanı değiştiren planını gösterir (planId). mode: plan yalnız gösterir."
            .into(),
        input: json!({
            "type": "object",
            "properties": {
                "items": { "type": "array", "minItems": 1, "maxItems": MOST_ITEMS, "items": item },
                "layer": { "type": "string", "description": "Katmanı yazılmayan öğelerin katmanı (ad ya da kimlik)." },
                "layers": { "type": "array", "description": "Yoksa açılacak katmanlar ve görünüşleri; var olana dokunulmaz.",
                    "items": { "type": "object", "properties": {
                        "name": { "type": "string" }, "color": { "type": "string" },
                        "lineType": { "type": "string", "enum": ["continuous", "dashed", "dashdot", "dotted"] },
                        "lineWeight": { "type": "number", "description": "mm" } },
                        "required": ["name"], "additionalProperties": false } },
                "level": { "type": "string", "description": "Mimari nesnelerin katı (projenin kat kimliği)." },
                "label": { "type": "string", "description": "Geri alma adımının adı." },
                "mode": { "type": "string", "enum": ["auto", "plan", "execute"], "default": "auto" },
                "planId": { "type": "string", "description": "execute için: gösterilen planın kimliği." }
            },
            "required": ["items"],
            "additionalProperties": false
        }),
        read_only: false,
        destructive: false,
    }
}

/// The drawing's layers by id and by name, and those this call adds.
struct Layers {
    /// Id and Turkish lower-case name of every layer that takes objects.
    there: Vec<(String, String)>,
    active: Option<String>,
    /// Name → its `cad.layers.edit` input, in the order first met.
    new: Vec<(String, Value)>,
    looks: Vec<(String, Value)>,
}

impl Layers {
    fn read(host: &mut dyn Host, args: &Value) -> Result<Layers, HeadlessError> {
        fn walk(node: &Value, out: &mut Vec<(String, String)>) {
            if node["type"] != "layer" {
                let children = node["children"].as_array().into_iter().flatten();
                children.for_each(|c| walk(c, out));
            } else if let (Some(id), Some(name)) = (node["id"].as_str(), node["name"].as_str()) {
                out.push((id.to_owned(), super::lower(name.trim())));
            }
        }
        let tree = host.request("layers", &json!({}))?;
        let mut there = Vec::new();
        for node in tree.as_array().into_iter().flatten() {
            walk(node, &mut there);
        }
        let active = host.request("summary", &json!({}))?["activeLayer"]
            .as_str()
            .map(str::to_owned);
        let mut looks = Vec::new();
        for (i, l) in args["layers"].as_array().into_iter().flatten().enumerate() {
            let name = l["name"]
                .as_str()
                .map(str::trim)
                .filter(|n| !n.is_empty())
                .ok_or_else(|| {
                    HeadlessError::new("invalid_input", format!("layers[{i}]: name gerekli."))
                })?;
            let mut input = l.clone();
            input["name"] = json!(name);
            input["operation"] = json!("add");
            looks.push((super::lower(name), input));
        }
        let mut layers = Layers {
            there,
            active,
            new: Vec::new(),
            looks,
        };
        // A layer the call lists is made even when nothing is drawn on it.
        let listed: Vec<String> = layers
            .looks
            .iter()
            .filter_map(|(_, l)| l["name"].as_str().map(str::to_owned))
            .collect();
        for name in listed {
            layers.of(Some(&name));
        }
        Ok(layers)
    }

    /// The layer `named` (an id or a name): its id, or the reference to the step that adds it. None named: the active one.
    fn of(&mut self, named: Option<&str>) -> Option<String> {
        let Some(named) = named.map(str::trim).filter(|n| !n.is_empty()) else {
            return self.active.clone();
        };
        let low = super::lower(named);
        if let Some((id, _)) = self
            .there
            .iter()
            .find(|(id, _)| id == named)
            .or_else(|| self.there.iter().find(|(_, name)| *name == low))
        {
            return Some(id.clone());
        }
        let at = match self.new.iter().position(|(name, _)| *name == low) {
            Some(at) => at,
            None => {
                let input = self
                    .looks
                    .iter()
                    .find(|(name, _)| *name == low)
                    .map_or_else(
                        || json!({ "operation": "add", "name": named }),
                        |(_, input)| input.clone(),
                    );
                self.new.push((low, input));
                self.new.len() - 1
            }
        };
        Some(format!("$katman{at}.layer"))
    }
}

/// `[x, y]`, `[x, y, z]` or `{x, y}` as the commands take a point.
fn point(v: &Value) -> Option<Value> {
    if v.is_object() {
        return (v["x"].is_number() && v["y"].is_number()).then(|| v.clone());
    }
    let a = v.as_array().filter(|a| (2..=3).contains(&a.len()))?;
    if !a.iter().all(Value::is_number) {
        return None;
    }
    let mut p = json!({ "x": a[0], "y": a[1] });
    if let Some(z) = a.get(2) {
        p["z"] = z.clone();
    }
    Some(p)
}

/// A point in plan, for the fields that take no elevation.
fn flat(v: &Value) -> Option<Value> {
    let p = point(v)?;
    Some(json!({ "x": p["x"], "y": p["y"] }))
}

/// One item being read: its place in the list, for a refusal.
struct Item<'a> {
    at: usize,
    v: &'a Value,
}

impl Item<'_> {
    fn pts(&self, least: usize, plan: bool) -> Result<Vec<Value>, HeadlessError> {
        let read = if plan { flat } else { point };
        let list = self.v["pts"]
            .as_array()
            .map(|a| a.iter().map(read).collect::<Option<Vec<_>>>());
        match list {
            Some(Some(p)) if p.len() >= least => Ok(p),
            _ => Err(refused(
                self.at,
                format!("pts en az {least} nokta ister, her biri [x, y]."),
            )),
        }
    }

    fn place(&self, plan: bool) -> Result<Value, HeadlessError> {
        let read = if plan { flat } else { point };
        read(&self.v["at"]).ok_or_else(|| refused(self.at, "at bir nokta olmalı: [x, y]."))
    }

    fn number(&self, key: &str) -> Result<f64, HeadlessError> {
        self.v[key]
            .as_f64()
            .ok_or_else(|| refused(self.at, format!("{key} gerekli (sayı).")))
    }

    fn degrees(&self, key: &str) -> Option<f64> {
        self.v[key].as_f64().map(f64::to_radians)
    }

    fn words(&self, key: &str) -> Result<&str, HeadlessError> {
        self.v[key]
            .as_str()
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| refused(self.at, format!("{key} gerekli (metin).")))
    }

    /// The item's fields copied into `out` under the command's own names, those it gives.
    fn copy(&self, out: &mut Value, fields: &[(&str, &str)]) {
        for (from, to) in fields {
            if let Some(v) = self.v.get(*from).filter(|v| !v.is_null()) {
                out[*to] = v.clone();
            }
        }
    }
}

/// Every reference (`$ad`) of a written command's input to an item, as the change set refers to it; a layer's name in
/// `layerId` as its layer.
fn refer(value: &mut Value, reference: &dyn Fn(&str) -> Option<String>, layers: &mut Layers) {
    match value {
        Value::String(s) => {
            let Some(rest) = s.strip_prefix('$') else {
                return;
            };
            // `$ad` is the item's object; `$ad.alan[0]` a field of a written command's own output.
            let (name, field) = rest.split_at(rest.find(['.', '[']).unwrap_or(rest.len()));
            if let Some(found) = reference(name) {
                if field.is_empty() {
                    *s = found;
                } else if !found.contains('.') {
                    *s = format!("{found}{field}");
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|v| refer(v, reference, layers)),
        Value::Object(map) => {
            for (k, v) in map.iter_mut() {
                if k == "layerId"
                    && let Some(id) = v
                        .as_str()
                        .filter(|t| !t.starts_with('$'))
                        .and_then(|t| layers.of(Some(t)))
                {
                    *v = json!(id);
                } else {
                    refer(v, reference, layers);
                }
            }
        }
        _ => {}
    }
}

/// The call's groups as they are made, and where each named item went.
#[derive(Default)]
struct Plan {
    groups: Vec<Group>,
    names: Map<String, Value>,
    placed: Vec<(String, Placed)>,
}

impl Plan {
    /// Puts `item` in its command's group on `layer`; one of its own when the command takes no list.
    fn put(&mut self, group: Group, item: Value, name: Option<&str>) {
        let at = self
            .groups
            .iter()
            .position(|g| g.list.is_some() && g.command == group.command && g.layer == group.layer)
            .unwrap_or_else(|| {
                self.groups.push(group);
                self.groups.len() - 1
            });
        self.groups[at].items.push(item);
        if let Some(name) = name {
            self.names.insert(name.to_owned(), Value::Null);
            self.placed.push((
                name.to_owned(),
                Placed {
                    group: at,
                    index: self.groups[at].items.len() - 1,
                },
            ));
        }
    }
}

const DOOR_FIELDS: [(&str, &str); 9] = [
    ("along", "at"),
    ("width", "width"),
    ("type", "type"),
    ("hand", "hand"),
    ("side", "side"),
    ("sill", "sill"),
    ("head", "head"),
    ("number", "number"),
    ("swing", "swing"),
];

/// The change set's steps, and each named item (`as`) with its reference in them.
type Steps = (Vec<Value>, Vec<(String, String)>);

/// The change set's steps for the call, and each named item's reference in it.
fn steps(host: &mut dyn Host, args: &Value) -> Result<Steps, HeadlessError> {
    let items = args["items"]
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or_else(|| HeadlessError::new("invalid_input", "items en az bir öğe ister."))?;
    if items.len() > MOST_ITEMS {
        return Err(HeadlessError::new(
            "invalid_input",
            format!("Bir çağrı en çok {MOST_ITEMS} öğe alır: kalanını ikinci bir çağrıyla çizin."),
        ));
    }
    let mut layers = Layers::read(host, args)?;
    let mut plan = Plan::default();
    let arch = args["level"].as_str().map(|l| json!({ "level": l }));
    for (at, v) in items.iter().enumerate() {
        let item = Item { at, v };
        let kind = item.words("kind")?;
        let name = v["as"].as_str().map(str::trim).filter(|n| !n.is_empty());
        if let Some(n) = name {
            let plain = n
                .chars()
                .next()
                .is_some_and(|c| c.is_alphabetic() || c == '_')
                && n.chars().all(|c| c.is_alphanumeric() || c == '_');
            if !plain || plan.names.contains_key(n) {
                return Err(refused(
                    at,
                    format!(
                        "as “{n}” olamaz: harfle başlar, harf, rakam ve _ içerir, bir kez verilir."
                    ),
                ));
            }
        }
        if kind == "command" {
            let command = item.words("command")?.to_owned();
            let input = v.get("input").cloned().unwrap_or_else(|| json!({}));
            let group = Group {
                rank: Rank::Command,
                command,
                layer: None,
                list: None,
                output: None,
                items: Vec::new(),
            };
            plan.put(group, input, name);
            continue;
        }
        let layer = layers
            .of(v["layer"].as_str().or_else(|| args["layer"].as_str()))
            .ok_or_else(|| refused(at, "katman yok: layer yazın."))?;
        let group = |rank, command: &str, list, output| Group {
            rank,
            command: command.to_owned(),
            layer: Some(layer.clone()),
            list,
            output,
            items: Vec::new(),
        };
        // An architectural object: its level and its own colour are the group's or its fields'.
        let mut built = |rank, command: &str, list, mut out: Value| {
            if let Some(a) = &arch {
                out["arch"] = a.clone();
            }
            plan.put(group(rank, command, Some(list), Some("uids")), out, name);
        };
        match kind {
            "wall" => {
                let mut w = json!({ "pts": item.pts(2, true)? });
                item.copy(
                    &mut w,
                    &[
                        ("width", "width"),
                        ("closed", "closed"),
                        ("height", "height"),
                        ("justify", "justify"),
                        ("style", "style"),
                        ("bulges", "bulges"),
                    ],
                );
                built(Rank::Walls, "cad.walls.create", "walls", w);
            }
            "door" | "window" | "opening" => {
                let mut o = json!({ "host": item.words("wall")? });
                if v["along"].is_null() {
                    o["point"] = item.place(true)?;
                }
                if v["type"].is_null() {
                    o["form"] = json!(kind);
                }
                item.copy(&mut o, &DOOR_FIELDS);
                // An opening is on its wall's level: it takes none of its own.
                plan.put(
                    group(
                        Rank::Openings,
                        "cad.openings.create",
                        Some("openings"),
                        Some("uids"),
                    ),
                    o,
                    name,
                );
            }
            "column" => {
                let size = v["size"].as_array().map_or(&[][..], Vec::as_slice);
                let width = size
                    .first()
                    .cloned()
                    .or_else(|| v["r"].as_f64().map(|r| json!(r * 2.0)))
                    .ok_or_else(|| refused(at, "size gerekli: [en, boy]."))?;
                let mut c = json!({ "at": item.place(true)?, "width": width });
                if let Some(depth) = size.get(1) {
                    c["depth"] = depth.clone();
                }
                if v["shape"].is_null() && !v["r"].is_null() {
                    c["shape"] = json!("round");
                }
                if let Some(turn) = item.degrees("rotation") {
                    c["rotation"] = json!(turn);
                }
                item.copy(&mut c, &[("shape", "shape"), ("number", "tag")]);
                built(Rank::Columns, "cad.columns.create", "columns", c);
            }
            "space" => {
                let mut s = json!({ "seed": item.place(true)? });
                item.copy(
                    &mut s,
                    &[("name", "name"), ("number", "number"), ("usage", "usage")],
                );
                built(Rank::Spaces, "cad.spaces.create", "spaces", s);
            }
            "slab" => {
                let mut s = if v["pts"].is_null() {
                    json!({ "seed": item.place(true)? })
                } else {
                    json!({ "parts": [{ "outer": { "pts": item.pts(3, true)? } }] })
                };
                item.copy(&mut s, &[("thickness", "thickness")]);
                built(Rank::Slabs, "cad.slabs.create", "slabs", s);
            }
            "dimension" => {
                let pts = item.pts(2, true)?;
                let offset = v["offset"].as_f64();
                if v["at"].is_null() && offset.is_none() {
                    return Err(refused(at, "offset ya da at gerekli."));
                }
                for (i, pair) in pts.windows(2).enumerate() {
                    let place = |p: &Value| json!({ "kind": "at", "at": p });
                    let mut d = json!({
                        "layerId": layer,
                        "measure": { "kind": "aligned", "a": place(&pair[0]), "b": place(&pair[1]) },
                        "at": if v["at"].is_null() { pair[0].clone() } else { item.place(true)? },
                    });
                    if let Some(o) = offset {
                        d["offset"] = json!(o);
                    }
                    item.copy(&mut d, &[("style", "dimensionStyle"), ("color", "color")]);
                    plan.put(
                        group(Rank::Single, "cad.dimensions.create", None, Some("created")),
                        d,
                        name.filter(|_| i == 0),
                    );
                }
            }
            "block" => {
                let mut b = json!({ "layerId": layer, "name": item.words("name")?, "at": item.place(true)? });
                if let Some(turn) = item.degrees("rotation") {
                    b["rotation"] = json!(turn);
                }
                item.copy(&mut b, &[("scale", "scale"), ("color", "color")]);
                plan.put(
                    group(Rank::Single, "cad.blocks.insert", None, None),
                    b,
                    name,
                );
            }
            _ => {
                let mut o = json!({ "geometry": geometry(&item, kind)? });
                item.copy(&mut o, &[("color", "color")]);
                plan.put(
                    group(
                        Rank::Objects,
                        "cad.entities.create",
                        Some("objects"),
                        Some("created"),
                    ),
                    o,
                    name,
                );
            }
        }
    }

    // The groups by rank, each its step's name; the named items' references from their groups'.
    let mut order: Vec<usize> = (0..plan.groups.len()).collect();
    order.sort_by_key(|g| plan.groups[*g].rank);
    let references: Vec<(String, String)> = plan
        .placed
        .iter()
        .map(|(name, p)| {
            let reference = match plan.groups[p.group].output {
                Some(field) => format!("$adim{}.{field}[{}]", p.group, p.index),
                None => format!("$adim{}", p.group),
            };
            (name.clone(), reference)
        })
        .collect();
    let find = |name: &str| {
        references
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, r)| r.clone())
    };
    let mut drawn = Vec::new();
    for g in order {
        let Group {
            command,
            layer,
            list,
            items,
            ..
        } = &mut plan.groups[g];
        let mut input = match list {
            Some(list) => json!({ "layerId": layer, *list: items }),
            None => items.pop().unwrap_or_default(),
        };
        if command == "cad.openings.create" {
            for o in input["openings"].as_array_mut().into_iter().flatten() {
                if let Some(r) = o["host"]
                    .as_str()
                    .and_then(|h| find(h.trim_start_matches('$')))
                {
                    o["host"] = json!(r);
                }
            }
        } else if list.is_none() {
            refer(&mut input, &find, &mut layers);
        }
        drawn.push(json!({ "command": command, "as": format!("adim{g}"), "input": input }));
    }
    let mut steps: Vec<Value> = layers
        .new
        .iter()
        .enumerate()
        .map(|(i, (_, input))| {
            json!({ "command": "cad.layers.edit", "as": format!("katman{i}"), "input": input })
        })
        .collect();
    steps.extend(drawn);
    Ok((steps, references))
}

/// A plain object's geometry, as `cad.entities.create` takes it.
fn geometry(item: &Item<'_>, kind: &str) -> Result<Value, HeadlessError> {
    let v = item.v;
    Ok(match kind {
        "line" => {
            let p = item.pts(2, false)?;
            if p.len() == 2 {
                json!({ "kind": "line", "a": p[0], "b": p[1] })
            } else {
                json!({ "kind": "polyline", "pts": p })
            }
        }
        "polyline" => {
            let mut g = json!({ "kind": "polyline", "pts": item.pts(2, false)? });
            item.copy(&mut g, &[("closed", "closed"), ("bulges", "bulges")]);
            g
        }
        "area" => {
            let mut g = json!({ "kind": "polygon", "pts": item.pts(3, false)? });
            item.copy(&mut g, &[("bulges", "bulges")]);
            if let Some(holes) = v["holes"].as_array() {
                let rings: Option<Vec<Value>> = holes
                    .iter()
                    .map(|h| {
                        let pts: Option<Vec<Value>> =
                            h.as_array()?.iter().map(point).collect::<Option<_>>();
                        pts.filter(|p| p.len() >= 3).map(|p| json!({ "pts": p }))
                    })
                    .collect();
                g["holes"] =
                    json!(rings.ok_or_else(|| refused(
                        item.at,
                        "holes'un her deliği en az üç noktadır."
                    ))?);
            }
            g
        }
        "rectangle" => {
            let corner = item.place(true)?;
            let size: Vec<f64> = v["size"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_f64)
                .collect();
            let (Some(x), Some(y), [w, h]) =
                (corner["x"].as_f64(), corner["y"].as_f64(), &size[..])
            else {
                return Err(refused(item.at, "size gerekli: [en, boy]."));
            };
            if item.degrees("rotation").is_some_and(|r| r != 0.0) {
                return Err(refused(
                    item.at,
                    "döndürülmüş dikdörtgenin köşelerini area'nın pts'iyle verin.",
                ));
            }
            json!({ "kind": "polygon", "pts": [
                { "x": x, "y": y }, { "x": x + w, "y": y }, { "x": x + w, "y": y + h }, { "x": x, "y": y + h } ] })
        }
        "circle" => json!({ "kind": "circle", "c": item.place(true)?, "r": item.number("r")? }),
        "arc" => json!({ "kind": "arc", "c": item.place(true)?, "r": item.number("r")?,
            "a0": item.number("from")?.to_radians(), "a1": item.number("to")?.to_radians() }),
        "point" => json!({ "kind": "point", "p": item.place(false)? }),
        "text" => {
            let mut g = json!({ "kind": "text", "p": item.place(true)?, "text": item.words("text")?,
                "height": item.number("height")?, "rotation": v["rotation"].as_f64().unwrap_or(0.0) });
            item.copy(&mut g, &[("align", "align")]);
            g
        }
        other => {
            return Err(refused(
                item.at,
                format!(
                    "“{other}” bilinen bir tür değil: aracın şemasındaki türlerden birini yazın."
                ),
            ));
        }
    })
}

/// Draws the call's items as one undo step; the named items' ids in the answer.
pub(super) fn draw(
    host: &mut dyn Host,
    guard: &mut Guard,
    args: &Value,
) -> Result<Value, HeadlessError> {
    let (steps, references) = steps(host, args)?;
    let mut call = args.clone();
    if call["mode"].is_null() {
        call["mode"] = json!("auto");
    }
    let (raw, mut answer) = batch_steps(host, guard, &steps, &call)?;
    if call["mode"] != "auto" {
        answer = super::auto::brief("cad.changeset.apply", &raw, call["mode"] == "execute");
        if call["mode"] == "plan" {
            answer["planId"] = raw["planId"].clone();
        }
    }
    let uids: Map<String, Value> = references
        .into_iter()
        .filter_map(|(name, reference)| Some((name, output_of(&raw, &steps, &reference)?)))
        .collect();
    if !uids.is_empty() && answer["written"] == true {
        answer["uids"] = Value::Object(uids);
    }
    Ok(answer)
}

/// What `$step.field[i]` or `$step` names in the change set's answer: an object's persistent id.
fn output_of(raw: &Value, steps: &[Value], reference: &str) -> Option<Value> {
    let (step, rest) = match reference.trim_start_matches('$').split_once('.') {
        Some((s, r)) => (s, Some(r)),
        None => (reference.trim_start_matches('$'), None),
    };
    let at = steps.iter().position(|s| s["as"] == step)?;
    let output = &raw["output"]["steps"][at]["output"];
    let found = match rest {
        None => &output["uid"],
        Some(rest) => {
            let (field, index) = rest.strip_suffix(']')?.split_once('[')?;
            &output[field][index.parse::<usize>().ok()?]
        }
    };
    found.is_string().then(|| found.clone())
}
