//! Usage review G30-42 (docs/adr/9376): MPYY's building order and density symbols read the imar planı profile's decision
//! area fields by their names (`Nizam`, `KatAdedi`, `OnCekme`, `YanCekme`, `TAKS`, `KAKS`, `Hmax`): a symbol bound to a
//! decision area of the profile is drawn without its placeholders. One table, the profile; no alias counts.

use std::collections::BTreeSet;

const LIBRARY: &str = include_str!("../../assets/system-library.kstil");
const PROFILE: &str = include_str!("../../../../../catalog/v1/profiles/imar-plani.json");

/// The `[field]`s an expression names.
fn fields(expr: &str, out: &mut BTreeSet<String>) {
    let mut rest = expr;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            break;
        };
        out.insert(after[..close].to_owned());
        rest = &after[close + 1..];
    }
}

fn expressions(v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::Object(m) => {
            if let Some(serde_json::Value::String(e)) = m.get("expr") {
                out.push(e.clone());
            }
            m.values().for_each(|x| expressions(x, out));
        }
        serde_json::Value::Array(a) => a.iter().for_each(|x| expressions(x, out)),
        _ => {}
    }
}

#[test]
fn mpyy_building_symbols_read_the_profile_s_field_names() {
    let library: serde_json::Value = serde_json::from_str(LIBRARY).expect("the library");
    let profile: serde_json::Value = serde_json::from_str(PROFILE).expect("the profile");
    // Every field of every layer of the profile, by its name (not its alias).
    let mut names = BTreeSet::new();
    let mut walk = vec![&profile];
    while let Some(v) = walk.pop() {
        match v {
            serde_json::Value::Object(m) => {
                if let (Some(serde_json::Value::String(n)), Some(_)) =
                    (m.get("name"), m.get("kind"))
                {
                    names.insert(n.clone());
                }
                walk.extend(m.values());
            }
            serde_json::Value::Array(a) => walk.extend(a.iter()),
            _ => {}
        }
    }
    let order = [
        "Ayrık düzen",
        "Bitişik düzen",
        "Blok düzen",
        "Kat adedi",
        "Emsal",
        "Bina yüksekliği",
        "Ön bahçe mesafesi",
        "Yan bahçe mesafesi",
        "Taban alanı kat sayısı (TAKS)",
        "Kat alanı kat sayısı (KAKS/Emsal)",
    ];
    let mut seen = 0;
    for item in library["items"].as_array().expect("items") {
        let name = item["name"].as_str().unwrap_or_default();
        let path = item["path"].as_array().map(|p| {
            p.iter()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join("/")
        });
        if !order.contains(&name) || !path.is_some_and(|p| p.starts_with("MPYY")) {
            continue;
        }
        seen += 1;
        let mut exprs = Vec::new();
        expressions(&item["symbol"], &mut exprs);
        let mut read = BTreeSet::new();
        exprs.iter().for_each(|e| fields(e, &mut read));
        for f in &read {
            assert!(
                names.contains(f),
                "{name}: [{f}] is no field of the imar planı profile ({names:?})"
            );
        }
    }
    assert!(seen >= order.len(), "{seen} symbols checked");
}
