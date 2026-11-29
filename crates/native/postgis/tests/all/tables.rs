//! Lost pages, foreign keys, defaults, generated columns, constraints, time and forms of a table.

use super::*;

/// A page a database does not give (docs/adr/0740 §1): its table renamed (`table_not_found`, linked again), its
/// server not answering (`source_unreachable`, asked again); the same question asked again once it is back goes on
/// from its cursor: the pages are the table's rows in key order, none twice, none skipped. A copy of the order cases'
/// table, so theirs stays as it is.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_page_lost_with_its_table_or_its_server_goes_on_from_its_cursor() {
    use kentos_native_application::sources::trouble::Trouble;
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    let Ok(password) = std::env::var("PGPASSWORD") else {
        return;
    };
    kentos_postgis::register();
    let sql = |statements: &[&'static str]| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        runtime.block_on(async {
            use sqlx::{Connection, Executor};
            use std::str::FromStr;
            let options = sqlx::postgres::PgConnectOptions::from_str(&url)
                .expect("url")
                .password(&password);
            let mut conn = sqlx::postgres::PgConnection::connect_with(&options)
                .await
                .expect("owner");
            for s in statements {
                conn.execute(*s).await.expect(s);
            }
        });
    };
    sql(&[
        "DROP TABLE IF EXISTS sira.sorun",
        "DROP TABLE IF EXISTS sira.sorun_eski",
        "CREATE TABLE sira.sorun AS SELECT * FROM sira.olay",
        "ALTER TABLE sira.sorun ADD PRIMARY KEY (fid)",
    ]);
    // An address of the same database whose port nothing listens on.
    let closed = {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .expect("a free port")
            .port();
        let at = url.find('@').map_or(0, |i| i + 1);
        let slash = url[at..].find('/').map_or(url.len(), |i| at + i);
        let host = &url[at..slash];
        let host = host.rsplit_once(':').map_or(host, |(h, _)| h);
        format!("{}{host}:{port}{}", &url[..at], &url[slash..])
    };
    let mut d = doc();
    let ask = |d: &mut Document, address: &str, cursor: &Value| {
        let mut input =
            json!({ "path": address, "table": "sira.sorun", "limit": 700, "fields": ["ad"] });
        if !cursor.is_null() {
            input["cursor"] = cursor.clone();
        }
        run(d, "cad.sources.query", CallOp::Execute, input)
    };
    let keys_of = |a: &Value| -> Vec<i64> {
        a["output"]["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .map(|r| r["key"].as_i64().expect("a key"))
            .collect()
    };
    let mut keys = Vec::new();
    let first = ask(&mut d, &url, &Value::Null);
    ok(&first);
    keys.extend(keys_of(&first));
    let next = first["output"]["next"].clone();
    // The table renamed under the question: not there, nothing read; renamed back, the page goes on.
    sql(&["ALTER TABLE sira.sorun RENAME TO sorun_eski"]);
    let refused = ask(&mut d, &url, &next);
    assert_eq!(refused["status"], "failed", "{refused}");
    let code = refused["error"]["code"].as_str().expect("a code");
    assert_eq!(code, "table_not_found", "{refused}");
    assert_eq!(Trouble::of(code), Some(Trouble::Relink));
    sql(&["ALTER TABLE sira.sorun_eski RENAME TO sorun"]);
    let second = ask(&mut d, &url, &next);
    ok(&second);
    keys.extend(keys_of(&second));
    let next = second["output"]["next"].clone();
    // The server not answering: asked again once it does, the page goes on.
    let refused = ask(&mut d, &closed, &next);
    let code = refused["error"]["code"].as_str().expect("a code");
    assert_eq!(code, "source_unreachable", "{refused}");
    assert_eq!(Trouble::of(code), Some(Trouble::Retry));
    let mut next = next;
    loop {
        let page = ask(&mut d, &url, &next);
        ok(&page);
        keys.extend(keys_of(&page));
        next = page["output"]["next"].clone();
        if next.is_null() {
            break;
        }
    }
    assert_eq!(keys, (1..=2400).collect::<Vec<i64>>());
    sql(&["DROP TABLE sira.sorun"]);
}

/// The owner's tables (`kbs.iller`, `kbs.ilceler`: identity keys, a province key and an upper district key, a UUID and a
/// time stamp the database makes; docs/adr/0753): bound, the province field lists the provinces by their names and the
/// upper district field the districts, the made columns say what makes them; a province added in the database comes with
/// the next reading; a value the list lacks is refused before it is written, one it holds goes into the table.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_tables_foreign_keys_list_their_rows() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    let Ok(password) = std::env::var("PGPASSWORD") else {
        return;
    };
    kentos_postgis::register();
    let sql = |statements: &[&'static str]| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        runtime.block_on(async {
            use sqlx::{Connection, Executor};
            use std::str::FromStr;
            let options = sqlx::postgres::PgConnectOptions::from_str(&url)
                .expect("url")
                .password(&password);
            let mut conn = sqlx::postgres::PgConnection::connect_with(&options)
                .await
                .expect("owner");
            for s in statements {
                conn.execute(*s).await.expect(s);
            }
        });
    };
    let mut d = doc();
    let (layer, _) = bind(&mut d, &url, "kbs.ilceler");
    let field = |d: &Document, name: &str| {
        let fields = serde_json::to_value(&d.layers().get(&layer).expect("the layer").fields)
            .expect("fields");
        fields
            .as_array()
            .and_then(|a| a.iter().find(|f| f["name"] == name))
            .cloned()
            .unwrap_or(Value::Null)
    };
    let labels = |f: &Value| -> Vec<String> {
        f["values"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| {
                format!(
                    "{}={}",
                    v["code"].as_str().unwrap_or("?"),
                    v["label"].as_str().unwrap_or("?")
                )
            })
            .collect()
    };
    let il = field(&d, "il_id");
    assert_eq!(
        il["column"],
        json!({ "refers": { "table": "kbs.iller", "column": "id", "label": "ad" } }),
        "{il}"
    );
    assert_eq!(
        labels(&il),
        ["1=Ankara", "3=İstanbul", "2=Sivas", "4=Tokat"],
        "{il}"
    );
    let ust = field(&d, "ust_id");
    assert_eq!(ust["column"]["refers"]["table"], "kbs.ilceler", "{ust}");
    assert_eq!(
        labels(&ust),
        ["1=Merkez (1)", "3=Merkez (3)", "2=Suşehri"],
        "{ust}"
    );
    assert_eq!(
        field(&d, "genel_id")["column"],
        json!({ "made": "uuidv7()" })
    );
    assert_eq!(
        field(&d, "olusturma_tarihi")["column"],
        json!({ "made": "now()" })
    );
    assert!(field(&d, "ad")["column"].is_null());
    // A province added in the database: the next reading lists it.
    sql(&["INSERT INTO kbs.iller (ad, plaka) VALUES ('Adana', '01')"]);
    ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "read" }),
    ));
    assert_eq!(
        labels(&field(&d, "il_id")),
        ["5=Adana", "1=Ankara", "3=İstanbul", "2=Sivas", "4=Tokat"]
    );
    // A value the list lacks is refused; one it holds is written, the key kept by the table.
    let uid = d
        .by_layer_with_uids(&layer)
        .map(|(u, _)| u.to_string())
        .next()
        .expect("a district");
    let refused = run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "il_id": "99" }, "operation": "attributes" }),
    );
    assert_eq!(refused["error"]["code"], "invalid_attribute", "{refused}");
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "il_id": "5" }, "operation": "attributes" }),
    ));
    let written = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    ))
    .clone();
    assert_eq!(written["modified"], 1, "{written}");
}

/// A table like a municipality's (`kurallar.ilce`: an identity key, NOT NULL columns, a UUID, a time stamp, JSON and
/// literal defaults; docs/adr/0750): bound, its fields take the table's rules; a new district written with only its
/// name gets what the database works out back on its object in the write's step, a read after it changes nothing; a
/// district without its name is refused before anything is written.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_new_row_takes_the_tables_defaults() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let (layer, _) = bind(&mut d, &url, "kurallar.ilce");
    let fields =
        serde_json::to_value(&d.layers().get(&layer).expect("the layer").fields).expect("fields");
    let field = |name: &str| {
        fields
            .as_array()
            .and_then(|a| a.iter().find(|f| f["name"] == name))
            .cloned()
            .unwrap_or(Value::Null)
    };
    assert_eq!(field("ad")["required"], true, "{fields}");
    assert_eq!(field("tur")["default"], "İlçe", "{fields}");
    assert_eq!(field("merkez_mi")["default"], "false", "{fields}");
    assert_eq!(field("aktif")["default"], "true", "{fields}");
    assert_eq!(field("kod")["default"], "-1", "{fields}");
    assert_eq!(field("ek_veri")["default"], "{}", "{fields}");
    for computed in ["genel_id", "olusturma_tarihi"] {
        assert!(
            field(computed)["default"].is_null() && field(computed)["required"].is_null(),
            "{fields}"
        );
    }
    let ring = json!([{ "x": 487200.0, "y": 4420000.0 }, { "x": 487240.0, "y": 4420000.0 },
                      { "x": 487240.0, "y": 4420030.0 }, { "x": 487200.0, "y": 4420030.0 }]);
    let made = ok(&run(
        &mut d,
        "cad.polygon.create",
        CallOp::Execute,
        json!({ "layerId": layer, "pts": ring, "attrs": { "ad": "Yeni ilçe" } }),
    ))
    .clone();
    let uid = made["uid"].as_str().expect("a uid").to_owned();
    ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    ));
    let slot = d.slot_of(uid.parse().expect("uid")).expect("the district");
    let attrs = d.get(slot).expect("the district").base().attrs.clone();
    assert_eq!(
        attrs.get("tur").map(String::as_str),
        Some("İlçe"),
        "{attrs:?}"
    );
    assert_eq!(
        attrs.get("ek_veri").map(String::as_str),
        Some("{}"),
        "{attrs:?}"
    );
    assert!(
        attrs.get("genel_id").is_some_and(|u| u.len() == 36),
        "the database's UUID came back: {attrs:?}"
    );
    assert!(
        attrs
            .get("olusturma_tarihi")
            .is_some_and(|t| t.contains('T')),
        "the database's time came back: {attrs:?}"
    );
    // The layer and the table match: a read changes nothing.
    let before = d.revision();
    let read = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "read" }),
    ))
    .clone();
    assert_eq!(
        (read["added"].clone(), read["modified"].clone()),
        (json!(0), json!(0)),
        "{read}"
    );
    assert_eq!(d.revision(), before, "the read changed the drawing");
    // A district without its name: refused, the object named, nothing written.
    let nameless = ok(&run(
        &mut d,
        "cad.polygon.create",
        CallOp::Execute,
        json!({ "layerId": layer, "pts": ring }),
    ))["uid"]
        .as_str()
        .expect("a uid")
        .to_owned();
    let refused = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    );
    assert_eq!(refused["status"], "failed", "{refused}");
    assert_eq!(refused["error"]["code"], "source_not_null", "{refused}");
    assert_eq!(refused["error"]["uids"], json!([nameless]), "{refused}");
    record(
        json!({ "defaults": { "uid": uid, "genel_id": attrs.get("genel_id"), "olusturma_tarihi": attrs.get("olusturma_tarihi") } }),
    );
}

/// A ledger table like the owner's (`muhasebe.hesap_plani`: an identity key, an identity the table always numbers and one
/// it numbers by default, stored and virtual generated columns, one NOT NULL; docs/adr/0754): bound, the made columns'
/// fields say their clauses and none is required; an edit of the code is written (an update never sets a generated
/// column) and the table's worked-out values come back on the object in the write's step; a kept record's generated or
/// always-numbered value is refused before anything is written; a new account gets the table's numbers and values, and
/// a read after it changes nothing.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_tables_generated_columns_come_from_it() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let (layer, _) = bind(&mut d, &url, "muhasebe.hesap_plani");
    let fields =
        serde_json::to_value(&d.layers().get(&layer).expect("the layer").fields).expect("fields");
    let field = |name: &str| {
        fields
            .as_array()
            .and_then(|a| a.iter().find(|f| f["name"] == name))
            .cloned()
            .unwrap_or(Value::Null)
    };
    for (name, made) in [
        ("sira", "GENERATED ALWAYS AS IDENTITY"),
        ("numara", "GENERATED BY DEFAULT AS IDENTITY"),
        (
            "ana_kod",
            "GENERATED ALWAYS AS (split_part((kod)::text, '.'::text, 1)) STORED",
        ),
        (
            "duz_kod",
            "GENERATED ALWAYS AS (replace((kod)::text, '.'::text, ''::text)) VIRTUAL",
        ),
        (
            "seviye",
            "GENERATED ALWAYS AS (array_length(string_to_array((kod)::text, '.'::text), 1)) STORED",
        ),
        ("olusturma", "now()"),
    ] {
        let f = field(name);
        assert_eq!(f["column"]["made"], made, "{fields}");
        assert!(
            f["required"].is_null() && f["default"].is_null(),
            "{name} is neither required nor defaulted: {fields}"
        );
    }
    assert_eq!(field("kod")["required"], true, "{fields}");
    let (uid, attrs) = d
        .by_layer_with_uids(&layer)
        .map(|(u, e)| (u.to_string(), e.base().attrs.clone()))
        .find(|(_, a)| a.get("kod").map(String::as_str) == Some("100.01"))
        .expect("the cash account");
    for (k, v) in [
        ("ana_kod", "100"),
        ("duz_kod", "10001"),
        ("seviye", "2"),
        ("sira", "1"),
    ] {
        assert_eq!(attrs.get(k).map(String::as_str), Some(v), "{attrs:?}");
    }
    let attrs_of = |d: &Document, uid: &str| {
        let slot = d.slot_of(uid.parse().expect("uid")).expect("the account");
        d.get(slot).expect("the account").base().attrs.clone()
    };
    // The code edited and written: the table works the rest out, the object takes it.
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "kod": "100.02.007" }, "operation": "attributes" }),
    ));
    let written = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    ))
    .clone();
    assert_eq!(written["modified"], 1, "{written}");
    let after = attrs_of(&d, &uid);
    for (k, v) in [("ana_kod", "100"), ("duz_kod", "10002007"), ("seviye", "3")] {
        assert_eq!(after.get(k).map(String::as_str), Some(v), "{after:?}");
    }
    // A kept record's generated value and always-numbered identity are refused, nothing written.
    for (attrs, code_path, says) in [
        (
            json!({ "ana_kod": "999" }),
            "attrs.ana_kod",
            "tablo onu hesaplıyor: split_part((kod)::text, '.'::text, 1)",
        ),
        (
            json!({ "sira": "42" }),
            "attrs.sira",
            "tablo onu her zaman kendisi numaralıyor (GENERATED ALWAYS AS IDENTITY)",
        ),
    ] {
        let before = d.revision();
        let refused = run(
            &mut d,
            "cad.entities.set",
            CallOp::Execute,
            json!({ "uids": [uid], "attrs": attrs, "operation": "attributes" }),
        );
        assert_eq!(refused["error"]["code"], "attribute_generated", "{refused}");
        assert_eq!(refused["error"]["path"], code_path, "{refused}");
        assert!(
            refused["error"]["message"]
                .as_str()
                .is_some_and(|m| m.contains(says)),
            "{refused}"
        );
        assert_eq!(d.revision(), before, "the refusal changed the drawing");
    }
    // The number the table gives by default is the user's to give.
    ok(&run(
        &mut d,
        "cad.entities.set",
        CallOp::Execute,
        json!({ "uids": [uid], "attrs": { "numara": "77" }, "operation": "attributes" }),
    ));
    // A new account: the table's numbers and values come back.
    let made = ok(&run(
        &mut d,
        "cad.point.create",
        CallOp::Execute,
        json!({ "layerId": layer, "p": { "x": 487030.0, "y": 4420030.0 },
                "attrs": { "kod": "600.10", "ad": "Yurt içi satışlar" } }),
    ))
    .clone();
    let new = made["uid"].as_str().expect("a uid").to_owned();
    let written = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "write" }),
    ))
    .clone();
    assert_eq!(
        (written["added"].clone(), written["modified"].clone()),
        (json!(1), json!(1)),
        "{written}"
    );
    let fresh = attrs_of(&d, &new);
    for (k, v) in [
        ("ana_kod", "600"),
        ("duz_kod", "60010"),
        ("seviye", "2"),
        ("sira", "3"),
        ("numara", "3"),
    ] {
        assert_eq!(fresh.get(k).map(String::as_str), Some(v), "{fresh:?}");
    }
    assert!(fresh.contains_key("olusturma"), "{fresh:?}");
    assert_eq!(
        attrs_of(&d, &uid).get("numara").map(String::as_str),
        Some("77")
    );
    // The layer and the table match: a read changes nothing.
    let before = d.revision();
    let read = ok(&run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": layer, "direction": "read" }),
    ))
    .clone();
    assert_eq!(
        (read["added"].clone(), read["modified"].clone()),
        (json!(0), json!(0)),
        "{read}"
    );
    assert_eq!(d.revision(), before, "the read changed the drawing");
}

/// A voucher table like the owner's (`muhasebe.fis`: a list, a range, a date pair, a numeric minimum, a JSON shape, a
/// blank-padded code, a unique pair taking NULLs as the same, a unique index, a partial one, a foreign key;
/// docs/adr/0755): bound, the link holds the CHECKs (the blank-padded one the table's only) and the unique ones (not the
/// partial index), the use's list becomes the field's; KentOS refuses what breaks a CHECK it judges and a repeated pair
/// before anything is written; what only the table judges is refused at the write by its name and nothing is written.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_tables_constraints_come_from_it() {
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let (layer, _) = bind(&mut d, &url, "muhasebe.fis");
    let link = d
        .settings()
        .sources
        .iter()
        .find(|s| s.layer == layer)
        .expect("the link")
        .clone();
    let names: Vec<&str> = link
        .checks
        .iter()
        .filter_map(|c| c.name.as_deref())
        .collect();
    for n in [
        "fis_durum_check",
        "fis_oncelik",
        "fis_tarih",
        "fis_tur_check",
        "fis_tutar",
        "fis_veri_check",
    ] {
        assert!(names.contains(&n), "{n}: {names:?}");
    }
    let durum = link
        .checks
        .iter()
        .find(|c| c.name.as_deref() == Some("fis_durum_check"))
        .expect("durum");
    assert!(
        durum.table_only,
        "a blank-padded column is the table's only: {durum:?}"
    );
    let tarih = link
        .checks
        .iter()
        .find(|c| c.name.as_deref() == Some("fis_tarih"))
        .expect("tarih");
    assert_eq!(tarih.columns, ["baslangic", "bitis"]);
    let pair = link
        .uniques
        .iter()
        .find(|u| u.name.as_deref() == Some("fis_yil_no"))
        .expect("the pair");
    assert_eq!(pair.columns, ["mali_yil", "yevmiye_no"]);
    assert!(pair.nulls_equal, "NULLS NOT DISTINCT: {pair:?}");
    assert!(
        link.uniques
            .iter()
            .any(|u| u.name.as_deref() == Some("fis_kod") && u.columns == ["kod"])
    );
    assert!(
        link.uniques
            .iter()
            .all(|u| u.name.as_deref() != Some("fis_kismi")),
        "a partial index is not kept"
    );
    let fields =
        serde_json::to_value(&d.layers().get(&layer).expect("the layer").fields).expect("fields");
    let field = |name: &str| {
        fields
            .as_array()
            .and_then(|a| a.iter().find(|f| f["name"] == name))
            .cloned()
            .unwrap_or(Value::Null)
    };
    assert_eq!(
        field("tur")["values"],
        json!([{ "code": "butce_disi", "label": "butce_disi" }, { "code": "is", "label": "is" },
               { "code": "personel", "label": "personel" }]),
        "{fields}"
    );
    assert_eq!(field("tur")["column"]["check"], "fis_tur_check", "{fields}");
    assert!(
        field("durum")["values"].is_null(),
        "the table's only gives no list: {fields}"
    );
    assert_eq!(
        field("tutar")["scale"],
        2,
        "numeric(14,2) keeps two decimals: {fields}"
    );
    let uid_of = |d: &Document, no: &str| {
        d.by_layer_with_uids(&layer)
            .find(|(_, e)| e.base().attrs.get("yevmiye_no").map(String::as_str) == Some(no))
            .map(|(u, _)| u.to_string())
            .expect("a voucher")
    };
    let first = uid_of(&d, "1");
    let set = |d: &mut Document, uid: &str, attrs: Value| {
        run(
            d,
            "cad.entities.set",
            CallOp::Execute,
            json!({ "uids": [uid], "attrs": attrs, "operation": "attributes" }),
        )
    };
    // What KentOS judges is refused before anything is written.
    for (attrs, code, path, says) in [
        (
            json!({ "oncelik": "4" }),
            "rule_broken",
            "attrs.oncelik",
            "Tablonun “fis_oncelik” kısıtı: oncelik 1 ile 3 arasında olmalı.",
        ),
        (
            json!({ "tutar": "0" }),
            "rule_broken",
            "attrs.tutar",
            "Tablonun “fis_tutar” kısıtı: tutar en az 0.01 olmalı.",
        ),
        (
            json!({ "bitis": "2025-12-31" }),
            "rule_broken",
            "attrs.baslangic",
            "Tablonun “fis_tarih” kısıtı: bitis, baslangic alanından büyük olmalı.",
        ),
        (
            json!({ "yevmiye_no": "2" }),
            "not_unique",
            "attrs.mali_yil",
            "“mali_yil”, “yevmiye_no” alanları tabloda birlikte tekil; (“2026”, “2”) başka bir kayıtta var. Başka değerler verin.",
        ),
    ] {
        let before = d.revision();
        let refused = set(&mut d, &first, attrs);
        assert_eq!(refused["error"]["code"], code, "{refused}");
        assert_eq!(refused["error"]["path"], path, "{refused}");
        assert_eq!(refused["error"]["message"], says, "{refused}");
        assert_eq!(d.revision(), before, "the refusal changed the drawing");
    }
    // What only the table judges is refused at the write, by its name; nothing is written.
    let write = |d: &mut Document| {
        run(
            d,
            "cad.sources.sync",
            CallOp::Execute,
            json!({ "layer": layer, "direction": "write" }),
        )
    };
    let discard = |d: &mut Document| {
        ok(&run(
            d,
            "cad.sources.sync",
            CallOp::Execute,
            json!({ "layer": layer, "direction": "read", "discard": true }),
        ));
    };
    for (attrs, code, says) in [
        (
            json!({ "veri": "{}" }),
            "source_check",
            "“muhasebe.fis” tablosunun “fis_veri_check” kısıtı yazmayı reddetti: (jsonb_typeof(veri) = 'array'::text).",
        ),
        (
            json!({ "durum": "X" }),
            "source_check",
            "“muhasebe.fis” tablosunun “fis_durum_check” kısıtı yazmayı reddetti: (durum = ANY (ARRAY['A'::bpchar, 'P'::bpchar])).",
        ),
        (
            json!({ "oncelik": "3" }),
            "source_unique",
            "“muhasebe.fis” tablosunun tekil kısıtı “fis_kismi” yazmayı reddetti",
        ),
    ] {
        ok(&set(&mut d, &first, attrs));
        let refused = write(&mut d);
        assert_eq!(refused["status"], "failed", "{refused}");
        assert_eq!(refused["error"]["code"], code, "{refused}");
        assert!(
            refused["error"]["message"]
                .as_str()
                .is_some_and(|m| m.starts_with(says)),
            "{refused}"
        );
        discard(&mut d);
    }
    // A province a voucher refers to, deleted: the foreign key refuses the write.
    let (iller, _) = bind(&mut d, &url, "kbs.iller");
    let ankara = d
        .by_layer_with_uids(&iller)
        .find(|(_, e)| e.base().attrs.get("ad").map(String::as_str) == Some("Ankara"))
        .map(|(u, _)| u.to_string())
        .expect("Ankara");
    ok(&run(
        &mut d,
        "cad.entities.delete",
        CallOp::Execute,
        json!({ "uids": [ankara] }),
    ));
    let refused = run(
        &mut d,
        "cad.sources.sync",
        CallOp::Execute,
        json!({ "layer": iller, "direction": "write" }),
    );
    assert_eq!(refused["error"]["code"], "source_reference", "{refused}");
    // A voucher the table takes is written.
    ok(&set(
        &mut d,
        &first,
        json!({ "oncelik": "1", "tutar": "12.50" }),
    ));
    let written = ok(&write(&mut d)).clone();
    assert_eq!(written["modified"], 1, "{written}");
    record(json!({ "constraints": { "uid": first } }));
}

#[test]
#[ignore = "a measurement on a throwaway PostGIS with a large table (docs/adr/0757)"]
pub(super) fn a_whole_table_binds_in_time() {
    let (Ok(url), Ok(table)) = (
        std::env::var("KENTOS_PG_URL"),
        std::env::var("KENTOS_PG_BIND"),
    ) else {
        return;
    };
    kentos_postgis::register();
    let mut d = doc();
    let t = std::time::Instant::now();
    let linked = ok(&run(
        &mut d,
        "cad.sources.edit",
        CallOp::Execute,
        json!({ "edit": { "kind": "link", "path": url, "table": table } }),
    ))
    .clone();
    println!(
        "{:<56} {:>10.1} ms",
        format!("bütün tablonun bağlanması ({} nesne)", linked["objects"]),
        t.elapsed().as_secs_f64() * 1000.0
    );
    // The same bind as a job (the desktop's way, docs/adr/0757 §1): each step's time, from when the job says it begins.
    let mut d = doc();
    let input: kentos_commands::SourcesEdit =
        serde_json::from_value(json!({ "edit": { "kind": "link", "path": url, "table": table } }))
            .expect("the bind's input");
    let began = std::time::Instant::now();
    let mut job = kentos_native_application::sources::edit_job("olcum".into(), &d, input);
    let mut marks: Vec<(f64, std::time::Duration)> = vec![(0.0, std::time::Duration::ZERO)];
    // The look that writes the job's patch into the drawing is the interface's frame's share of it.
    let (status, written) = loop {
        let looked = std::time::Instant::now();
        let status = job.status(&mut d);
        if let Some(share) = status.progress
            && marks.last().is_some_and(|(last, _)| share > *last)
        {
            marks.push((share, began.elapsed()));
        }
        if status.phase.finished() {
            break (status, looked.elapsed());
        }
        std::thread::sleep(std::time::Duration::from_micros(200));
    };
    let done = began.elapsed();
    assert!(
        status
            .answer
            .as_ref()
            .is_some_and(|a| matches!(a.result, kentos_contracts::CommandResult::Completed { .. })),
        "{:?}",
        status.answer.map(|a| a.result)
    );
    marks.push((1.0, done));
    for w in marks.windows(2) {
        let (step, _) = kentos_native_application::sources::bind_step(w[0].0);
        println!(
            "  {:<54} {:>10.1} ms",
            kentos_native_application::sources::BIND_STEPS[step].1,
            (w[1].1 - w[0].1).as_secs_f64() * 1000.0
        );
    }
    println!(
        "{:<56} {:>10.1} ms",
        "iş olarak, çizime yazılana dek",
        done.as_secs_f64() * 1000.0
    );
    println!(
        "{:<56} {:>10.1} ms",
        "  bunun çizime yazma payı (arayüzün karesinde)",
        written.as_secs_f64() * 1000.0
    );
}

/// A form's lists' sources on a real server (docs/adr/0763 §1): a table there and readable is ready; one not there, a
/// database not there, a wrong login, a table the account may not read and a schema it may not look into are each said
/// by their own kind.
#[test]
#[ignore = "needs the throwaway PostGIS of scripts/fixtures/postgis_cases.py (KENTOS_PG_URL)"]
pub(super) fn a_form_says_each_database_source_apart() {
    use kentos_native_application::provider::Unreached;
    let Ok(url) = std::env::var("KENTOS_PG_URL") else {
        eprintln!("KENTOS_PG_URL yok: atlandı");
        return;
    };
    kentos_postgis::register();
    let p = kentos_native_application::provider::postgis().expect("provider");
    let wait = std::time::Duration::from_secs(5);
    let at = |user: &str, database: &str| {
        url.replace("postgres@", &format!("{user}@"))
            .rsplit_once('/')
            .map(|(head, _)| format!("{head}/{database}"))
            .expect("address")
    };
    assert_eq!(p.reach(&url, "kadastro.parsel", wait), Ok(()));
    let kind = |address: &str, table: &str| {
        p.reach(address, table, wait)
            .map_err(|r| (r.problem, r.message))
    };
    let (k, m) = kind(&url, "kadastro.yok").expect_err("no table");
    assert_eq!(k, Unreached::Missing, "{m}");
    let (k, m) = kind(&at("postgres", "yok_boyle"), "kadastro.parsel").expect_err("no database");
    assert_eq!(k, Unreached::Missing, "{m}");
    let (k, m) = kind(&at("tanimsiz", "postgres"), "kadastro.parsel").expect_err("no such user");
    assert_eq!(k, Unreached::Denied, "{m}");
    // kisitli has the same password, USAGE on komsu and SELECT on komsu.kisitli alone.
    assert_eq!(
        p.reach(&at("kisitli", "postgres"), "komsu.kisitli", wait),
        Ok(())
    );
    let (k, m) = kind(&at("kisitli", "postgres"), "komsu.parsel").expect_err("no select");
    assert_eq!(k, Unreached::Denied, "{m}");
    assert!(m.contains("SELECT"), "{m}");
    let (k, m) = kind(&at("kisitli", "postgres"), "kadastro.parsel").expect_err("no usage");
    assert_eq!(k, Unreached::Denied, "{m}");
    // The command says the same through a form whose list's layer is bound to the table kisitli may not read.
    let layer = |id: &str, name: &str| {
        json!({ "id": id, "name": name, "type": "layer", "visible": true, "locked": false, "expanded": true,
                "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 }, "children": [],
                "fields": [{ "name": "Parsel", "kind": "text" }, { "name": "kod", "kind": "text" }] })
    };
    let form = json!({ "revision": 1, "items": [
        { "type": "field", "id": "parsel", "field": "Parsel", "lookup": { "layer": "liste", "key": "kod" } }] });
    let setup = json!({
        "format": "kentos.document", "version": 1, "name": "Kaynaklar",
        "settings": { "srid": 5256, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
                      "plotScale": 1000, "workspace": "gis",
                      "forms": [{ "id": "f", "name": "Form", "layer": "bina", "draft": form }],
                      "sources": [{ "id": "k", "kind": "postgis", "path": at("kisitli", "postgres"),
                                    "table": "komsu.parsel", "layer": "liste", "revision": "0".repeat(64),
                                    "digest": "f".repeat(64), "writable": false }] },
        "origin": { "x": 0.0, "y": 0.0 },
        "layers": [layer("bina", "Bina"), layer("liste", "Liste")],
        "activeLayer": "bina", "entities": [], "styles": { "items": [], "categories": [] }
    });
    let mut d = Document::from_snapshot(
        kentos_contracts::DocumentSnapshotV1::from_json(&setup.to_string()).expect("setup"),
    )
    .expect("setup");
    let answer = run(
        &mut d,
        "cad.forms.sources",
        CallOp::Execute,
        json!({ "form": "f", "draft": true }),
    );
    let source = &ok(&answer)["sources"][0];
    assert_eq!(source["state"], "denied", "{answer}");
    assert_eq!(source["code"], "form_source_denied");
    assert_eq!(source["retry"], "credentials");
}
