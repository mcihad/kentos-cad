#!/usr/bin/env python3
"""Independent reader and writer of KCDB v1, the KentOS project database (`.kcdb`).

Written from docs/specs/kcdb-v1.md with Python's standard library only (sqlite3, json, hashlib), never from KentOS
code, so the format is held to an outside implementation (docs/adr/9408): the Rust crate (crates/native/kcdb) and this
tool read the same fixtures (fixtures/kcdb/v1, expected.json) and must agree on every one.

    python3 tools/kcdb/kcdb.py sniff FILE...         # what a file is by its content (spec §3.1)
    python3 tools/kcdb/kcdb.py validate FILE...      # valid, or the error code and its message
    python3 tools/kcdb/kcdb.py dump FILE             # the drawing as JSON, in the contract's form (spec §6)
    python3 tools/kcdb/kcdb.py kcad FILE OUT         # the drawing's .kcad bytes into OUT (spec §8 step 14)
    python3 tools/kcdb/kcdb.py write JSON KCAD OUT   # a project database of a drawing and its .kcad (spec §9.1)

Exit status: 0 when every file is valid, 1 when one is not, 2 on a usage error.

The drawing's integrity (spec §8 step 13) is checked by encoding it as KCAD v2 with the independent KCAD writer of the
fixtures (scripts/fixtures/kcad_v2_reference.py), with the extensions kcdb_meta names; the bytes that come out are read
with the independent KCAD reader (tools/kcad/kcad.py). Both are Python's standard library alone too.
"""

import hashlib
import json
import sqlite3
import sys
from pathlib import Path

sys.dont_write_bytecode = True  # no __pycache__ in the tree

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/kcad"))
sys.path.insert(0, str(ROOT / "scripts/fixtures"))
import kcad  # noqa: E402  (the independent KCAD reader: its header, its known extensions)
import xyz_wire  # noqa: E402  (the contract's points with their Zs, docs/adr/9407 decision 16)

# ── Identity (spec §3) ──────────────────────────────────────────────────

SQLITE_MAGIC = b"SQLite format 3\x00"
HEADER = 100
APPLICATION_ID = 0x4B434442  # "KCDB"
GEOPACKAGE_IDS = (0x47504B47, 0x47503130, 0x47503131)  # "GPKG", "GP10", "GP11"
MAJOR, MINOR = 1, 0
USER_VERSION = MAJOR * 10000 + MINOR * 100
MAX_FILE = 1 << 30
FORMAT = "kentos.kcdb"

# ── Tables (spec §4) ────────────────────────────────────────────────────

CREATE = """CREATE TABLE kcdb_meta (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE kcdb_document (
  part TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL CHECK (json_valid(value))
) WITHOUT ROWID;
CREATE TABLE kcdb_layers (
  ord INTEGER PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  parent TEXT REFERENCES kcdb_layers (id),
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  name TEXT GENERATED ALWAYS AS (json_extract(definition, '$.name')) VIRTUAL,
  type TEXT GENERATED ALWAYS AS (json_extract(definition, '$.type')) VIRTUAL
);
CREATE TABLE kcdb_entities (
  ord INTEGER PRIMARY KEY,
  uid TEXT NOT NULL UNIQUE CHECK (length(uid) = 36),
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  kind TEXT GENERATED ALWAYS AS (json_extract(definition, '$.kind')) VIRTUAL,
  layer_id TEXT GENERATED ALWAYS AS (json_extract(definition, '$.layerId')) VIRTUAL
);
CREATE INDEX kcdb_entities_layer ON kcdb_entities (layer_id);
CREATE TABLE kcdb_blocks (
  ord INTEGER PRIMARY KEY,
  definition TEXT NOT NULL CHECK (json_valid(definition)),
  name TEXT GENERATED ALWAYS AS (json_extract(definition, '$.name')) VIRTUAL
);
CREATE TABLE kcdb_extensions (
  table_name TEXT,
  column_name TEXT,
  extension_name TEXT NOT NULL,
  definition TEXT NOT NULL,
  scope TEXT NOT NULL CHECK (scope IN ('read-write', 'write-only')),
  CONSTRAINT kcdb_extensions_tce UNIQUE (table_name, column_name, extension_name)
);"""

COLUMNS = (
    ("kcdb_meta", ("key", "value")),
    ("kcdb_document", ("part", "value")),
    ("kcdb_layers", ("ord", "id", "parent", "definition")),
    ("kcdb_entities", ("ord", "uid", "definition")),
    ("kcdb_blocks", ("ord", "definition")),
    ("kcdb_extensions", ("table_name", "column_name", "extension_name", "definition", "scope")),
)

# The members of the drawing kcdb_document holds (spec §6.1), and those with tables of their own.
PARTS = ("format", "version", "name", "settings", "origin", "homeView", "activeLayer", "styles", "projectId",
         "migratedFrom", "sheets", "arrays", "dimensionSets", "casework", "constraints", "requests")
TABLED = ("layers", "entities", "uids", "blocks")
# The parts the contract leaves out when they hold nothing (kcad-v2 §6.2): a value not given, an empty list, a
# constraint set with no parameter and no constraint.
OPTIONAL = ("homeView", "projectId", "migratedFrom", "sheets", "arrays", "dimensionSets", "casework", "constraints",
            "requests")
HEX = set("0123456789abcdef")
UUID_SHAPE = (8, 4, 4, 4, 12)


class KcdbError(Exception):
    def __init__(self, code, message):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


# ── Sniffing (spec §3.1) ────────────────────────────────────────────────


def _u32(data, at):
    return int.from_bytes(data[at : at + 4], "big")


def sniff(data):
    """What a file is by content: kcdb, geopackage, sqlite, empty or foreign."""
    if not data:
        return "empty"
    if len(data) < HEADER or data[: len(SQLITE_MAGIC)] != SQLITE_MAGIC:
        return "foreign"
    app = _u32(data, 68)
    if app == APPLICATION_ID:
        return "kcdb"
    if app in GEOPACKAGE_IDS:
        return "geopackage"
    return "sqlite"


# ── Reading (spec §8) ───────────────────────────────────────────────────


def _sql(e):
    """An SQLite error: `damaged` when SQLite found the pages broken or no database, else `sqlite`."""
    code = getattr(e, "sqlite_errorcode", None)
    if code is not None and code & 0xFF in (sqlite3.SQLITE_CORRUPT, sqlite3.SQLITE_NOTADB):
        return KcdbError("damaged", f"SQLite dosyayı bozuk buldu ({e}).")
    return KcdbError("sqlite", f"SQLite hatası: {e}.")


def _rows(db, sql, args=()):
    try:
        return db.execute(sql, args).fetchall()
    except sqlite3.DatabaseError as e:
        raise _sql(e) from None


def _decimal(text):
    """A number in decimal digits alone (spec §5), or None."""
    if not isinstance(text, str) or not text or not all("0" <= c <= "9" for c in text):
        return None
    return int(text)


def _version(text, key):
    a, dot, b = text.partition(".") if isinstance(text, str) else ("", "", "")
    major, minor = _decimal(a), _decimal(b)
    if not dot or major is None or minor is None:
        raise KcdbError("bad_value", f"“{key}” sürümü “{text}” (BÜYÜK.KÜÇÜK olmalı).")
    return major, minor


def _json(text, what):
    def no_constant(name):
        raise ValueError(f"{name} JSON değil")

    if not isinstance(text, str):
        raise KcdbError("bad_value", f"{what} metin değil.")
    try:
        return json.loads(text, parse_constant=no_constant)
    except ValueError as e:
        raise KcdbError("bad_value", f"{what} JSON değil ({e}).") from None


def _object(text, what):
    value = _json(text, what)
    if not isinstance(value, dict):
        raise KcdbError("bad_value", f"{what} bir JSON nesnesi değil.")
    return value


def _unwritten(part, value):
    """Whether `value` is one the contract does not write for `part` (spec §6.1): such a row is no part of a drawing."""
    if part not in OPTIONAL:
        return False
    if value is None or value == []:
        return True
    return part == "constraints" and isinstance(value, dict) and not value.get("parameters") \
        and not value.get("constraints")


def _text_of(raw):
    """A TEXT value as Python text; one that is not UTF-8 (spec §3) does not read."""
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        raise KcdbError("bad_value", "Bir metin değeri UTF-8 değil.") from None


def _is_uid(text):
    if not isinstance(text, str) or len(text) != 36:
        return False
    parts = text.split("-")
    return len(parts) == 5 and all(len(p) == n and set(p) <= HEX for p, n in zip(parts, UUID_SHAPE))


def open_database(data):
    """The database in memory, its header, pages and tables checked (steps 1–6)."""
    kind = sniff(data)
    if kind == "empty":
        raise KcdbError("empty", "Dosya boş; içinde proje yok.")
    if kind != "kcdb":
        raise KcdbError("not_kcdb", {
            "geopackage": "Bir GeoPackage; KentOS proje veritabanı değil.",
            "sqlite": "Bir SQLite veritabanı ama KentOS proje veritabanı değil (application_id başka).",
            "foreign": "KentOS proje veritabanı değil: SQLite başlığı yok.",
        }[kind])
    if len(data) > MAX_FILE:
        raise KcdbError("too_large", f"Dosya {len(data)} bayt; sınır {MAX_FILE}.")
    major = _u32(data, 60) // 10000
    if major != MAJOR:
        raise KcdbError("unsupported_version", f"KCDB {major}; bu okuyucu yalnız {MAJOR}'i okur.")
    head = bytearray(data[:HEADER])
    for at in (18, 19):  # WAL: read as its last checkpoint (step 4)
        if head[at] == 2:
            head[at] = 1
    db = sqlite3.connect(":memory:")
    db.text_factory = _text_of
    try:
        db.deserialize(bytes(head) + bytes(data[HEADER:]))
        db.execute("PRAGMA trusted_schema = OFF")
        db.execute("PRAGMA cell_size_check = ON")
        verdict = db.execute("PRAGMA quick_check").fetchone()[0]
    except sqlite3.DatabaseError as e:
        db.close()
        raise _sql(e) from None
    if verdict != "ok":
        db.close()
        raise KcdbError("damaged", f"SQLite dosyanın sayfalarını bozuk buldu ({verdict}).")
    for table, columns in COLUMNS:
        found = _rows(db, "SELECT type, sql FROM sqlite_schema WHERE name = ?", (table,))
        problem = None
        if not found:
            problem = f"“{table}” tablosu yok"
        elif found[0][0] != "table":
            problem = f"“{table}” bir tablo değil ({found[0][0]})"
        elif [w.lower() for w in (found[0][1] or "").split()[:2]] == ["create", "virtual"]:
            problem = f"“{table}” bir sanal tablo"
        else:
            names = {r[0] for r in _rows(db, "SELECT name FROM pragma_table_xinfo(?)", (table,))}
            missing = [c for c in columns if c not in names]
            if missing:
                problem = f"“{table}” tablosunda “{missing[0]}” sütunu yok"
        if problem:
            db.close()
            raise KcdbError("bad_schema", problem + ".")
    return db


def read_meta(db):
    """kcdb_meta read and checked (spec §5; step 7, in its order)."""
    rows = dict(_rows(db, "SELECT key, value FROM kcdb_meta"))

    def get(key):
        if key not in rows:
            raise KcdbError("missing_meta", f"kcdb_meta'da “{key}” yok.")
        return rows[key]

    if get("format") != FORMAT:
        raise KcdbError("bad_value", f"“format” {FORMAT} değil.")
    writer = _version(get("version"), "version")
    reader = _version(get("min_reader"), "min_reader")
    if writer[0] != MAJOR or reader[0] != MAJOR or reader[1] > writer[1]:
        raise KcdbError("bad_value", "“version” ile “min_reader” bu biçimin sürümleri değil ya da birbirini tutmuyor.")
    if reader[1] > MINOR:
        raise KcdbError("newer_version", f"Dosya KCDB {MAJOR}.{reader[1]} okuyucusu istiyor; bu {MAJOR}.{MINOR}.")
    kcad_minor = _decimal(get("kcad_min_reader_minor"))
    if kcad_minor is None:
        raise KcdbError("bad_value", "“kcad_min_reader_minor” bir sayı değil.")
    if kcad_minor > kcad.MINOR:
        raise KcdbError("newer_version",
                        f"Çizim KCAD {kcad.MAJOR}.{kcad_minor} okuyucusu istiyor; bu {kcad.MAJOR}.{kcad.MINOR}.")
    names = _json(get("kcad_extensions"), "“kcad_extensions”")
    if not isinstance(names, list) or not all(isinstance(n, str) for n in names):
        raise KcdbError("bad_value", "“kcad_extensions” bir ad dizisi değil.")
    unknown = [n for n in names if n not in kcad.KNOWN_EXTENSIONS]
    if unknown:
        raise KcdbError("unknown_extension", f"Çizim tanınmayan KCAD uzantıları kullanıyor ({', '.join(unknown)}).")
    sha = get("kcad_sha256")
    if not isinstance(sha, str) or len(sha) != 64 or not set(sha) <= HEX:
        raise KcdbError("bad_value", "“kcad_sha256” 64 küçük onaltılık hane değil.")
    length = _decimal(get("kcad_length"))
    if length is None:
        raise KcdbError("bad_value", "“kcad_length” bir sayı değil.")
    return {"sha256": sha, "length": length, "extensions": names, "minReader": kcad_minor}


def check_extensions(db):
    """Step 8: KCDB 1.0 defines no extension; one whose scope is not write-only stops the reader (spec §7.2)."""
    names = [r[0] for r in _rows(db, "SELECT DISTINCT extension_name FROM kcdb_extensions "
                                     "WHERE scope IS NOT 'write-only' ORDER BY extension_name")]
    if not all(isinstance(n, str) for n in names):
        raise KcdbError("bad_value", "Bir uzantının adı metin değil.")
    if names:
        raise KcdbError("unknown_extension", f"Tanınmayan uzantılar ({', '.join(map(str, names))}).")


def read_drawing(db):
    """The drawing from the rows, in the contract's JSON form (steps 9–12)."""
    drawing = {}
    for part, value in _rows(db, "SELECT part, value FROM kcdb_document ORDER BY part"):
        if part not in PARTS:
            raise KcdbError("unknown_part", f"Bilinmeyen proje bilgisi “{part}”.")
        drawing[part] = _json(value, f"“{part}”")
        if _unwritten(part, drawing[part]):
            raise KcdbError("bad_value",
                            f"“{part}” boş ya da verilmemiş bir değer taşıyor; çizimde olmayan bilgi satır olmaz.")
    # The layer tree (spec §6.2).
    nodes, roots = {}, []
    for ident, parent, definition in _rows(db, "SELECT id, parent, definition FROM kcdb_layers ORDER BY ord"):
        if not isinstance(ident, str) or not isinstance(parent, (str, type(None))):
            raise KcdbError("bad_value", "Bir katmanın kimliği ya da üstü metin değil.")
        node = _object(definition, f"“{ident}” katmanının tanımı")
        if "id" in node or "children" in node:
            raise KcdbError("bad_value",
                            f"“{ident}” katmanının tanımında “id” ya da “children” var; ikisi de satırdan gelir.")
        if ident in nodes:
            raise KcdbError("bad_value", f"“{ident}” katman kimliği iki kez geçiyor.")
        node["id"] = ident
        node["children"] = []
        if parent is None:
            roots.append(node)
        elif parent in nodes:
            nodes[parent]["children"].append(node)
        else:
            raise KcdbError("bad_value", f"“{ident}” katmanının üstü “{parent}” kendisinden önce gelmiyor.")
        nodes[ident] = node
    drawing["layers"] = roots
    # The objects and their ids (spec §6.3).
    entities, uids = [], []
    rows = _rows(db, "SELECT ord, uid, definition FROM kcdb_entities ORDER BY ord")
    for n, (ord_, uid, definition) in enumerate(rows, 1):
        if ord_ != n:
            raise KcdbError("bad_value", f"Nesnelerin sıra numarası {n} beklenirken {ord_}.")
        if not _is_uid(uid):
            raise KcdbError("bad_value", f"{n}. nesnenin kimliği “{uid}” küçük harfli, tireli bir UUID değil.")
        entity = _object(definition, f"{n}. nesnenin tanımı")
        if "id" in entity:
            raise KcdbError("bad_value", f"{n}. nesnenin tanımında “id” var; nesnenin numarası sırasıdır.")
        entities.append({"id": n, **entity})
        uids.append(uid)
    drawing["entities"] = entities
    drawing["uids"] = uids
    # The block definitions (spec §6.4).
    blocks = []
    for n, (ord_, definition) in enumerate(_rows(db, "SELECT ord, definition FROM kcdb_blocks ORDER BY ord"), 1):
        if ord_ != n:
            raise KcdbError("bad_value", f"Blokların sıra numarası {n} beklenirken {ord_}.")
        blocks.append(_object(definition, f"{n}. blok tanımı"))
    if blocks:
        drawing["blocks"] = blocks
    return drawing


def encode_kcad(drawing, meta):
    """The drawing as KCAD v2, as a 2.0 writer writes it, with the extensions kcdb_meta names (step 13)."""
    import kcad_v2_reference as ref  # the independent KCAD writer; loaded when a drawing is checked

    try:
        payload = ref.document(drawing)
    except Exception as e:  # the reference refuses what is not a drawing of the contract
        raise KcdbError("bad_value", f"Satırlar sözleşmenin bir çizimini vermiyor ({type(e).__name__}: {e}).") from None
    return ref.container(payload, min_reader=meta["minReader"], extensions=tuple(meta["extensions"]))


def to_kcad(data):
    """The drawing's .kcad bytes (spec §8): every check, then the integrity of the drawing."""
    db = open_database(data)
    try:
        meta = read_meta(db)
        check_extensions(db)
        drawing = read_drawing(db)
    finally:
        db.close()
    bytes_ = encode_kcad(drawing, meta)
    if len(bytes_) != meta["length"] or hashlib.sha256(bytes_).hexdigest() != meta["sha256"]:
        raise KcdbError("hash_mismatch", "Satırlardaki çizim, dosyanın adını verdiği çizim değil.")
    return bytes_


def read(data):
    """The drawing of a project database, opened as its .kcad is (step 14): the contract's JSON form, every point with
    its Z (the KCAD reader gives the file's own fields beside the places)."""
    bytes_ = to_kcad(data)
    try:
        _, doc = kcad.read(bytes_)
    except kcad.KcadError as e:
        raise KcdbError(f"kcad:{e.code}", e.message) from None
    return xyz_wire.wire(doc)


# ── Writing (spec §9.1) ─────────────────────────────────────────────────


def _text(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), allow_nan=False)


def write(drawing, kcad_bytes, written_by="tools/kcdb/kcdb.py", page_size=None):
    """A new project database of `drawing` (the contract's JSON form) whose .kcad bytes are `kcad_bytes`; `page_size`
    is SQLite's (a power of two from 512 to 65536), its default when not given. The rows hold the contract as it is
    written now: a drawing whose Zs are beside its places, the form older drawings were given in, is written with
    them in its points (docs/adr/9407 decision 16)."""
    header, _ = kcad.read_header(kcad_bytes)
    drawing = xyz_wire.wire(drawing)
    unknown = [k for k in drawing if k not in PARTS and k not in TABLED]
    if unknown:
        raise KcdbError("bad_value", f"Çizimde bu biçimin yerini bilmediği üyeler var: {', '.join(unknown)}.")
    entities, uids = drawing.get("entities", []), drawing.get("uids", [])
    if len(entities) != len(uids):
        raise KcdbError("bad_value", "Nesne sayısı ile kimlik sayısı farklı.")
    db = sqlite3.connect(":memory:", isolation_level=None)
    try:
        if page_size is not None:
            db.execute(f"PRAGMA page_size = {int(page_size)}")
        db.execute(f"PRAGMA application_id = {APPLICATION_ID}")
        db.execute(f"PRAGMA user_version = {USER_VERSION}")
        db.executescript(CREATE)
        db.execute("BEGIN")
        meta = [
            ("format", FORMAT),
            ("version", f"{MAJOR}.{MINOR}"),
            ("min_reader", f"{MAJOR}.0"),
            ("kcad_sha256", hashlib.sha256(kcad_bytes).hexdigest()),
            ("kcad_length", str(len(kcad_bytes))),
            ("kcad_extensions", _text(list(header["extensions"]))),
            ("kcad_min_reader_minor", str(kcad_bytes[11])),  # the header's minReaderMinor (kcad-v2 §3)
            ("written_by", written_by),
        ]
        db.executemany("INSERT INTO kcdb_meta (key, value) VALUES (?, ?)", meta)
        db.executemany("INSERT INTO kcdb_document (part, value) VALUES (?, ?)",
                       [(k, _text(drawing[k])) for k in PARTS if k in drawing])
        seen, ord_ = set(), 0
        stack = [(node, None) for node in reversed(drawing.get("layers", []))]
        while stack:  # depth first, each node before the nodes under it (spec §6.2)
            node, parent = stack.pop()
            ident = node["id"]
            if ident in seen:
                raise KcdbError("bad_value", f"Çizimde “{ident}” kimlikli iki katman var.")
            seen.add(ident)
            ord_ += 1
            definition = {k: v for k, v in node.items() if k not in ("id", "children")}
            db.execute("INSERT INTO kcdb_layers (ord, id, parent, definition) VALUES (?, ?, ?, ?)",
                       (ord_, ident, parent, _text(definition)))
            stack.extend((child, ident) for child in reversed(node.get("children", [])))
        db.executemany("INSERT INTO kcdb_entities (ord, uid, definition) VALUES (?, ?, ?)",
                       [(n, uid, _text({k: v for k, v in e.items() if k != "id"}))
                        for n, (e, uid) in enumerate(zip(entities, uids), 1)])
        db.executemany("INSERT INTO kcdb_blocks (ord, definition) VALUES (?, ?)",
                       [(n, _text(b)) for n, b in enumerate(drawing.get("blocks", []), 1)])
        db.execute("COMMIT")
        data = db.serialize()
    finally:
        db.close()
    if len(data) > MAX_FILE:
        raise KcdbError("too_large", f"Veritabanı {len(data)} bayt; sınır {MAX_FILE}.")
    return data


# ── Command line ────────────────────────────────────────────────────────


def main(argv):
    usage = ("Kullanım: kcdb.py sniff DOSYA… | validate DOSYA… | dump DOSYA | kcad DOSYA ÇIKTI | "
             "write ÇİZİM.json ÇİZİM.kcad ÇIKTI")
    shapes = {"sniff": None, "validate": None, "dump": 1, "kcad": 2, "write": 3}
    if not argv or argv[0] not in shapes or len(argv) < 2 or (shapes[argv[0]] and len(argv) - 1 != shapes[argv[0]]):
        print(usage, file=sys.stderr)
        return 2
    command, args = argv[0], argv[1:]
    try:
        if command == "write":
            drawing = json.loads(Path(args[0]).read_text("utf-8"))
            Path(args[2]).write_bytes(write(drawing, Path(args[1]).read_bytes()))
            return 0
        if command == "kcad":
            Path(args[1]).write_bytes(to_kcad(Path(args[0]).read_bytes()))
            return 0
    except OSError as e:
        print(f"okunamadı ya da yazılamadı: {e}", file=sys.stderr)
        return 1
    except KcdbError as e:
        print(f"{e.code}: {e.message}", file=sys.stderr)
        return 1
    status = 0
    for name in args:
        try:
            data = Path(name).read_bytes()
        except OSError as e:
            print(f"{name}: okunamadı ({e.strerror})", file=sys.stderr)
            status = 1
            continue
        if command == "sniff":
            print(f"{name}: {sniff(data)}")
            continue
        try:
            doc = read(data)
        except KcdbError as e:
            print(f"{name}: {e.code}: {e.message}", file=sys.stderr if command != "validate" else sys.stdout)
            status = 1
            continue
        if command == "validate":
            print(f"{name}: geçerli ({len(doc['entities'])} nesne)")
        else:
            json.dump(doc, sys.stdout, ensure_ascii=False, indent=2)
            print()
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
