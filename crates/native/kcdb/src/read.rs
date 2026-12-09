//! Reading a project database (docs/specs/kcdb-v1.md §8): the header, the format's tables, the versions and the
//! extensions, the drawing from its rows, and the check that it is the drawing whose `.kcad` the file names. What comes
//! out is those `.kcad` bytes: a program opens them as it opens a `.kcad`, with the same rules and the same result.

use std::collections::HashMap;
use std::io::Read;

use kentos_contracts::{BlockDefinition, DocumentSnapshotV2, Entity, EntityId, LayerNode};
use kentos_kcad::{Step, Watch};
use rusqlite::{Connection, MAIN_DB};
use serde_json::{Map, Value};

use crate::error::{Code, KcdbError, bad_value, cancelled, reading, sqlite};
use crate::schema::{self, BLOCKS, DOCUMENT, ENTITIES, EXTENSIONS, LAYERS, META, PARTS, meta};
use crate::sniff::{self, SQLITE_HEADER, Sniff};
use crate::{EVERY, FORMAT, MAJOR, MAX_FILE, MINOR, sha256_hex};

/// What `kcdb_meta` says of the drawing's `.kcad` bytes (§5).
pub(crate) struct Meta {
    pub sha256: String,
    pub length: u64,
    pub extensions: Vec<String>,
    pub min_reader_minor: u8,
}

/// The database in memory, read only, its header, pages and tables checked (§8 steps 1–5).
pub(crate) fn open(data: &[u8]) -> Result<Connection, KcdbError> {
    check_header(data)?;
    let db = deserialize(data, true)?;
    let verdict: String = db
        .query_row("PRAGMA quick_check", [], |r| r.get(0))
        .map_err(reading)?;
    if verdict != "ok" {
        return Err(KcdbError::new(
            Code::Damaged,
            format!(
                "Proje veritabanı okunamıyor: SQLite dosyanın sayfalarını bozuk buldu ({verdict}). Dosyanın bir yedeğini ya da .kcad kopyasını açın."
            ),
        ));
    }
    schema::check(&db, false)?;
    Ok(db)
}

/// The header's checks (§8 steps 1–3).
pub(crate) fn check_header(data: &[u8]) -> Result<(), KcdbError> {
    match sniff::sniff(data) {
        Sniff::Kcdb => {}
        Sniff::Empty => {
            return Err(KcdbError::new(
                Code::Empty,
                "Dosya boş; içinde proje yok. Başka bir dosya seçin ya da bir yedeği açın.",
            ));
        }
        Sniff::GeoPackage => {
            return Err(KcdbError::new(
                Code::NotKcdb,
                "Bu bir GeoPackage, KentOS proje veritabanı değil: tabloları CBS projesinde Katman ekle ile veri olarak açılır.",
            ));
        }
        Sniff::Sqlite => {
            return Err(KcdbError::new(
                Code::NotKcdb,
                "Bu bir SQLite veritabanı ama KentOS proje veritabanı değil (application_id başka bir programın). Projeyi .kcad ya da .kcdb dosyasından açın.",
            ));
        }
        Sniff::Foreign => {
            return Err(KcdbError::new(
                Code::NotKcdb,
                "KentOS proje veritabanı (.kcdb) değil: dosyanın başında SQLite başlığı yok. Projeyi .kcad ya da .kcdb dosyasından açın.",
            ));
        }
    }
    if data.len() as u64 > MAX_FILE {
        return Err(KcdbError::new(
            Code::TooLarge,
            format!(
                "Proje veritabanı {} bayt; KentOS en çok {MAX_FILE} baytlık bir .kcdb açar. Projeyi .kcad olarak kaydedip açın ya da daha küçük projelere bölün.",
                data.len()
            ),
        ));
    }
    let major = sniff::user_version(data) / 10_000;
    if major != MAJOR {
        let which = if major > MAJOR {
            "daha yeni bir sürüm"
        } else {
            "sürümü yazılmamış"
        };
        return Err(KcdbError::new(
            Code::UnsupportedVersion,
            format!(
                "Bu dosya KCDB {major} biçiminde ({which}); bu KentOS yalnız KCDB {MAJOR}'i okur. KentOS'u güncelleyin ya da dosyayı yazan sürümle açın."
            ),
        ));
    }
    Ok(())
}

/// A connection holding `data`, a database whose header the caller checked, as its main database, in memory.
pub(crate) fn deserialize(data: &[u8], read_only: bool) -> Result<Connection, KcdbError> {
    let (Some(head), Some(rest)) = (data.get(..SQLITE_HEADER), data.get(SQLITE_HEADER..)) else {
        return Err(bad_value("SQLite başlığı eksik"));
    };
    let mut head: [u8; SQLITE_HEADER] = head
        .try_into()
        .map_err(|_| bad_value("SQLite başlığı eksik"))?;
    // A database in WAL mode (header bytes 18 and 19 are 2) is read as its last checkpoint: SQLite deserializes only a
    // rollback-journal database (sqlite.org/c3ref/deserialize.html), and the file's own bytes are all there is (§3).
    for at in [18, 19] {
        if head[at] == 2 {
            head[at] = 1;
        }
    }
    let mut db = Connection::open_in_memory().map_err(sqlite)?;
    db.deserialize_read_exact(MAIN_DB, head.as_slice().chain(rest), data.len(), read_only)
        .map_err(reading)?;
    // The file is not trusted (sqlite.org/security.html): no function with side effects runs from its schema, and a
    // damaged page is found as it is read.
    db.execute_batch("PRAGMA trusted_schema = OFF; PRAGMA cell_size_check = ON;")
        .map_err(reading)?;
    Ok(db)
}

/// `kcdb_meta` read and its versions checked (§5, §8 steps 6–8).
pub(crate) fn meta(db: &Connection) -> Result<Meta, KcdbError> {
    let mut stmt = db
        .prepare(&format!("SELECT key, value FROM {META}"))
        .map_err(reading)?;
    let rows: HashMap<String, String> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(reading)?
        .collect::<Result<_, _>>()
        .map_err(reading)?;
    let get = |key: &str| {
        rows.get(key).map(String::as_str).ok_or_else(|| {
            KcdbError::new(
                Code::MissingMeta,
                format!(
                    "Proje veritabanının “{META}” tablosunda “{key}” yok. Dosya KentOS dışında değiştirilmiş ya da bozulmuş olabilir; bir yedeğini ya da .kcad kopyasını açın."
                ),
            )
        })
    };
    if get(meta::FORMAT)? != FORMAT {
        return Err(bad_value(format!("“{}” {FORMAT} değil", meta::FORMAT)));
    }
    let (writer_major, writer_minor) = version(get(meta::VERSION)?, meta::VERSION)?;
    let (reader_major, reader_minor) = version(get(meta::MIN_READER)?, meta::MIN_READER)?;
    if writer_major != MAJOR || reader_major != MAJOR || reader_minor > writer_minor {
        return Err(bad_value(format!(
            "“{}” ile “{}” bu biçimin sürümleri değil ya da birbirini tutmuyor",
            meta::VERSION,
            meta::MIN_READER
        )));
    }
    if reader_minor > MINOR {
        return Err(KcdbError::new(
            Code::NewerVersion,
            format!(
                "Bu dosya KCDB {MAJOR}.{reader_minor} özellikleri kullanıyor; bu KentOS {MAJOR}.{MINOR}'ı okuyor. Dosyayı açmak için KentOS'u güncelleyin."
            ),
        ));
    }
    let kcad_minor: u8 = decimal(get(meta::KCAD_MIN_READER_MINOR)?)
        .ok_or_else(|| bad_value(format!("“{}” bir sayı değil", meta::KCAD_MIN_READER_MINOR)))?;
    if kcad_minor > kentos_kcad::MINOR {
        return Err(KcdbError::new(
            Code::NewerVersion,
            format!(
                "Bu projenin çizimi KCAD {major}.{kcad_minor} özellikleri kullanıyor; bu KentOS {major}.{}'ı okuyor. Dosyayı açmak için KentOS'u güncelleyin.",
                kentos_kcad::MINOR,
                major = kentos_kcad::MAJOR,
            ),
        ));
    }
    let names: Vec<String> = serde_json::from_str(get(meta::KCAD_EXTENSIONS)?)
        .map_err(|_| bad_value(format!("“{}” bir ad dizisi değil", meta::KCAD_EXTENSIONS)))?;
    let unknown: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| !kentos_kcad::EXTENSIONS.contains(n))
        .collect();
    if !unknown.is_empty() {
        return Err(KcdbError::new(
            Code::UnknownExtension,
            format!(
                "Bu projenin çizimi bu KentOS'un tanımadığı içerik taşıyor ({}). Dosyayı açmak için KentOS'u güncelleyin.",
                unknown.join(", ")
            ),
        ));
    }
    let sha256 = get(meta::KCAD_SHA256)?;
    if sha256.len() != 64
        || !sha256
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(bad_value(format!(
            "“{}” 64 küçük onaltılık hane değil",
            meta::KCAD_SHA256
        )));
    }
    let length: u64 = decimal(get(meta::KCAD_LENGTH)?)
        .ok_or_else(|| bad_value(format!("“{}” bir sayı değil", meta::KCAD_LENGTH)))?;
    Ok(Meta {
        sha256: sha256.to_owned(),
        length,
        extensions: names,
        min_reader_minor: kcad_minor,
    })
}

/// `MAJOR.MINOR` as two numbers.
fn version(text: &str, key: &str) -> Result<(u32, u32), KcdbError> {
    let parsed = text
        .split_once('.')
        .and_then(|(a, b)| Some((decimal(a)?, decimal(b)?)));
    parsed.ok_or_else(|| bad_value(format!("“{key}” sürümü “{text}” (BÜYÜK.KÜÇÜK olmalı)")))
}

/// A number written in decimal digits alone (§5): no sign, no space, not empty.
fn decimal<T: std::str::FromStr>(text: &str) -> Option<T> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// The extensions the file lists (§7), every one unknown to this version, which defines none: a reader stops at one
/// whose scope is not `write-only`, a writer at any (its data would no longer hold for the drawing written).
pub(crate) fn check_extensions(db: &Connection, writing: bool) -> Result<(), KcdbError> {
    let filter = if writing {
        ""
    } else {
        " WHERE scope IS NOT 'write-only'"
    };
    let mut stmt = db
        .prepare(&format!(
            "SELECT DISTINCT extension_name FROM {EXTENSIONS}{filter} ORDER BY extension_name"
        ))
        .map_err(reading)?;
    let unknown: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .map_err(reading)?
        .collect::<Result<_, _>>()
        .map_err(reading)?;
    if unknown.is_empty() {
        return Ok(());
    }
    let names = unknown.join(", ");
    Err(if writing {
        KcdbError::new(
            Code::Unwritable,
            format!(
                "Var olan proje veritabanının üzerine yazılmadı: bu KentOS'un tanımadığı uzantılar var ({names}); yazılsaydı onların verisi çizime uymazdı. KentOS'u güncelleyin ya da projeyi başka bir adla kaydedin."
            ),
        )
    } else {
        KcdbError::new(
            Code::UnknownExtension,
            format!(
                "Bu proje veritabanı bu KentOS'un tanımadığı uzantılar kullanıyor ({names}). Dosyayı açmak için KentOS'u güncelleyin."
            ),
        )
    })
}

/// The drawing the rows hold (§6, §8 steps 9–12), its objects numbered 1, 2, 3 … in their order as a `.kcad` reader
/// numbers them.
pub(crate) fn drawing(
    db: &Connection,
    watch: &mut dyn Watch,
) -> Result<DocumentSnapshotV2, KcdbError> {
    let mut head = parts(db)?;
    let stored: Vec<String> = head.keys().cloned().collect();
    for name in schema::TABLED {
        head.insert(name.to_owned(), Value::Array(Vec::new()));
    }
    let mut doc: DocumentSnapshotV2 = serde_json::from_value(Value::Object(head))
        .map_err(|e| bad_value(format!("“{DOCUMENT}” projenin bilgisini vermiyor ({e})")))?;
    // A part is a member the contract writes (§6.1): an empty list, an empty set or `null` is no row of the drawing.
    let written = serde_json::to_value(&doc)
        .map_err(|e| bad_value(format!("“{DOCUMENT}” projenin bilgisini vermiyor ({e})")))?;
    if let Some(part) = stored.iter().find(|p| written.get(p.as_str()).is_none()) {
        return Err(bad_value(format!(
            "“{part}” boş ya da verilmemiş bir değer taşıyor; çizimde olmayan bilgi satır olmaz"
        )));
    }
    doc.layers = layers(db)?;
    let total: i64 = db
        .query_row(&format!("SELECT count(*) FROM {ENTITIES}"), [], |r| {
            r.get(0)
        })
        .map_err(reading)?;
    let total = usize::try_from(total).map_err(|_| bad_value("nesne sayısı"))?;
    report(
        watch,
        Step::Project {
            name: &doc.name,
            layers: doc.layers.len(),
            objects: total,
        },
    )?;
    let (entities, uids) = entities(db, total, watch)?;
    doc.entities = entities;
    doc.uids = uids;
    doc.blocks = blocks(db)?;
    Ok(doc)
}

/// `kcdb_document`'s rows as the members of the contract's JSON.
fn parts(db: &Connection) -> Result<Map<String, Value>, KcdbError> {
    let mut stmt = db
        .prepare(&format!("SELECT part, value FROM {DOCUMENT} ORDER BY part"))
        .map_err(reading)?;
    let rows: Vec<(String, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(reading)?
        .collect::<Result<_, _>>()
        .map_err(reading)?;
    let mut out = Map::new();
    for (part, value) in rows {
        if !PARTS.contains(&part.as_str()) {
            return Err(KcdbError::new(
                Code::UnknownPart,
                format!(
                    "Proje veritabanında bu KentOS'un bilmediği bir proje bilgisi var (“{part}”): dosya daha yeni bir sürümle yazılmış olabilir. KentOS'u güncelleyin."
                ),
            ));
        }
        let value: Value = serde_json::from_str(&value)
            .map_err(|e| bad_value(format!("“{part}” JSON değil ({e})")))?;
        out.insert(part, value);
    }
    Ok(out)
}

/// One row of `kcdb_layers`: the node's JSON with its id, and the rows under it.
struct Node {
    json: Map<String, Value>,
    children: Vec<usize>,
}

/// The layer tree from its rows (§6.2): each node under its parent, siblings in their order.
fn layers(db: &Connection) -> Result<Vec<LayerNode>, KcdbError> {
    let mut stmt = db
        .prepare(&format!(
            "SELECT id, parent, definition FROM {LAYERS} ORDER BY ord"
        ))
        .map_err(reading)?;
    let rows: Vec<(String, Option<String>, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(reading)?
        .collect::<Result<_, _>>()
        .map_err(reading)?;
    let mut nodes: Vec<Node> = Vec::with_capacity(rows.len());
    let mut index: HashMap<String, usize> = HashMap::with_capacity(rows.len());
    let mut roots = Vec::new();
    for (id, parent, definition) in rows {
        let mut json = object(&definition, || format!("“{id}” katmanının tanımı"))?;
        if json.contains_key("id") || json.contains_key("children") {
            return Err(bad_value(format!(
                "“{id}” katmanının tanımında “id” ya da “children” var; ikisi de satırdan gelir"
            )));
        }
        if index.contains_key(&id) {
            return Err(bad_value(format!("“{id}” katman kimliği iki kez geçiyor")));
        }
        json.insert("id".into(), Value::String(id.clone()));
        let at = nodes.len();
        match parent {
            None => roots.push(at),
            Some(p) => match index.get(&p).and_then(|&up| nodes.get_mut(up)) {
                Some(up) => up.children.push(at),
                None => {
                    return Err(bad_value(format!(
                        "“{id}” katmanının üstü “{p}” kendisinden önce gelmiyor"
                    )));
                }
            },
        }
        index.insert(id, at);
        nodes.push(Node {
            json,
            children: Vec::new(),
        });
    }
    // Children before their parents (each node comes after its parent), so every list is whole when it is taken.
    let mut built: Vec<Option<Value>> = vec![None; nodes.len()];
    for at in (0..nodes.len()).rev() {
        let Some(node) = nodes.get_mut(at) else {
            continue;
        };
        let kids: Vec<Value> = node
            .children
            .iter()
            .filter_map(|&c| built.get_mut(c).and_then(Option::take))
            .collect();
        let mut json = std::mem::take(&mut node.json);
        json.insert("children".into(), Value::Array(kids));
        if let Some(slot) = built.get_mut(at) {
            *slot = Some(Value::Object(json));
        }
    }
    let tree: Vec<Value> = roots
        .iter()
        .filter_map(|&r| built.get_mut(r).and_then(Option::take))
        .collect();
    serde_json::from_value(Value::Array(tree))
        .map_err(|e| bad_value(format!("katman ağacı okunmuyor ({e})")))
}

/// The objects and their ids, in their order (§6.3).
fn entities(
    db: &Connection,
    total: usize,
    watch: &mut dyn Watch,
) -> Result<(Vec<Entity>, Vec<EntityId>), KcdbError> {
    let mut stmt = db
        .prepare(&format!(
            "SELECT ord, uid, definition FROM {ENTITIES} ORDER BY ord"
        ))
        .map_err(reading)?;
    let mut rows = stmt.query([]).map_err(reading)?;
    let mut entities = Vec::with_capacity(total);
    let mut uids = Vec::with_capacity(total);
    while let Some(row) = rows.next().map_err(reading)? {
        let n = entities.len() + 1;
        let ord: i64 = row.get(0).map_err(reading)?;
        if usize::try_from(ord).ok() != Some(n) {
            return Err(bad_value(format!(
                "nesnelerin sıra numarası {n} beklenirken {ord}: sıra 1'den başlar ve aralıksız artar"
            )));
        }
        let uid: String = row.get(1).map_err(reading)?;
        let uid = EntityId::parse(&uid)
            .ok_or_else(|| bad_value(format!("{n}. nesnenin kimliği “{uid}” bir UUID değil")))?;
        let definition: String = row.get(2).map_err(reading)?;
        let slot = u32::try_from(n).map_err(|_| bad_value("nesne sayısı"))?;
        let text = with_id(&definition, slot)
            .ok_or_else(|| bad_value(format!("{n}. nesnenin tanımı bir JSON nesnesi değil")))?;
        let entity: Entity = serde_json::from_str(&text)
            .map_err(|e| bad_value(format!("{n}. nesne okunmuyor ({e})")))?;
        entities.push(entity);
        uids.push(uid);
        if n % EVERY == 0 {
            report(watch, Step::Reading { done: n, total })?;
        }
    }
    report(
        watch,
        Step::Reading {
            done: entities.len(),
            total,
        },
    )?;
    Ok((entities, uids))
}

/// An object's definition with the slot `id` the open document numbers it by, as its first member: parsed once,
/// straight into the contract (no `Value` tree of the object besides the one the contract's own reading makes).
fn with_id(definition: &str, id: u32) -> Option<String> {
    let body = definition.trim_start().strip_prefix('{')?;
    let sep = if body.trim_start().starts_with('}') {
        ""
    } else {
        ","
    };
    Some(format!("{{\"id\":{id}{sep}{body}"))
}

/// The block definitions, in their order (§6.4).
fn blocks(db: &Connection) -> Result<Vec<BlockDefinition>, KcdbError> {
    let mut stmt = db
        .prepare(&format!(
            "SELECT ord, definition FROM {BLOCKS} ORDER BY ord"
        ))
        .map_err(reading)?;
    let rows: Vec<(i64, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(reading)?
        .collect::<Result<_, _>>()
        .map_err(reading)?;
    let mut out = Vec::with_capacity(rows.len());
    for (i, (ord, definition)) in rows.into_iter().enumerate() {
        let n = i + 1;
        if usize::try_from(ord).ok() != Some(n) {
            return Err(bad_value(format!(
                "blokların sıra numarası {n} beklenirken {ord}"
            )));
        }
        let block: BlockDefinition = serde_json::from_str(&definition)
            .map_err(|e| bad_value(format!("{n}. blok tanımı okunmuyor ({e})")))?;
        out.push(block);
    }
    Ok(out)
}

/// A JSON object, or the refusal naming `what`.
fn object(text: &str, what: impl Fn() -> String) -> Result<Map<String, Value>, KcdbError> {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(bad_value(format!("{} bir JSON nesnesi değil", what()))),
        Err(e) => Err(bad_value(format!("{} JSON değil ({e})", what()))),
    }
}

/// The drawing's `.kcad` bytes, checked against what the file names (§8 step 13): the same length and SHA-256, and a
/// header naming the extensions and the oldest reader `kcdb_meta` names.
pub(crate) fn kcad(
    doc: &DocumentSnapshotV2,
    meta: &Meta,
    watch: &mut dyn Watch,
) -> Result<Vec<u8>, KcdbError> {
    let bytes = kentos_kcad::encode_watched(doc, &mut AsCheck(watch))?;
    let header = kentos_kcad::header_of(&bytes)?;
    if bytes.len() as u64 != meta.length
        || sha256_hex(&bytes) != meta.sha256
        || header.extensions != meta.extensions
        || header.min_reader_minor != meta.min_reader_minor
    {
        return Err(KcdbError::new(
            Code::HashMismatch,
            "Proje veritabanının KentOS tablolarındaki çizim, dosya kaydedilirken adı yazılan çizimle aynı değil: dosya KentOS dışında değiştirilmiş, bozulmuş ya da bu sürümün tanımadığı verilerle yazılmış. KentOS'u güncelleyin; güncelse dosyanın bir yedeğini ya da .kcad kopyasını açın.",
        ));
    }
    Ok(bytes)
}

/// The project file codec's writing, heard as the integrity check it is here (objects for bytes: the proportion is
/// what a progress bar shows).
struct AsCheck<'w>(&'w mut dyn Watch);

impl Watch for AsCheck<'_> {
    fn step(&mut self, step: Step<'_>) -> bool {
        match step {
            Step::Writing { done, total } => self.0.step(Step::Checking {
                done: done as u64,
                total: total as u64,
            }),
            other => self.0.step(other),
        }
    }
}

/// Reports a step; stops with `cancelled` when the watcher says so.
pub(crate) fn report(watch: &mut dyn Watch, step: Step<'_>) -> Result<(), KcdbError> {
    if watch.step(step) {
        Ok(())
    } else {
        Err(cancelled())
    }
}
