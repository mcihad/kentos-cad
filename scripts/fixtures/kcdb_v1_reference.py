"""Independent reference writer of the KCDB v1 fixtures (docs/specs/kcdb-v1.md §12, docs/adr/9408).

Writes fixtures/kcdb/v1 with Python's standard library only, never with KentOS code. Every valid file is the project
database the independent writer (tools/kcdb/kcdb.py) writes of a drawing of the KCAD v2 fixtures (its contract JSON and
its .kcad bytes, fixtures/kcad/v2), some then changed in a way the specification allows: the file's own tables, a
write-only extension, another program's JSON formatting, columns a later version adds, a WAL header. Every broken one
(broken/) is a valid file changed to break exactly one rule. expected.json, written by hand from the specification,
says what each file is: its sniffed kind and, for a valid file, the .kcad bytes of its drawing, for a broken one the
error code. The Rust reader (crates/native/kcdb, tests/all/fixtures.rs) and tools/kcdb/kcdb.py must agree with it.
kentos/ holds a file KentOS's own writer wrote (KENTOS_WRITE_KCDB=1 cargo test -p kentos-kcdb fixtures): this script
does not write it, `--check` reads it, so the independent reader is held to the writer the program uses.

    python3 scripts/fixtures/kcdb_v1_reference.py           # writes the fixtures
    python3 scripts/fixtures/kcdb_v1_reference.py --check   # writes nothing; compares and reads

SQLite writes the same database to other bytes in another version (the header names the version that wrote it,
https://www.sqlite.org/fileformat2.html), so `--check` compares what each file holds, not its bytes: the header fields
the format names, the schema and every table's rows. A file made byte by byte (empty, foreign) is compared byte for
byte; a damaged one is only read. Then every file expected.json lists is read with tools/kcdb/kcdb.py.

The files use 1 KiB pages (a writer's choice, spec §3), so they stay small and a reader is seen not to assume SQLite's
default page size.
"""
import json
import sqlite3
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DIR = ROOT / "fixtures/kcdb/v1"
KCAD = ROOT / "fixtures/kcad/v2"
sys.dont_write_bytecode = True  # no __pycache__ in the tree
sys.path.insert(0, str(ROOT / "tools/kcdb"))
import kcdb  # noqa: E402  (the independent reader and writer)

PAGE = 1024
WRITTEN_BY = "scripts/fixtures/kcdb_v1_reference.py"


def drawing(name):
    """A drawing of the KCAD v2 fixtures: its contract JSON and its .kcad bytes."""
    return json.loads((KCAD / f"{name}.json").read_text("utf-8")), (KCAD / f"{name}.kcad").read_bytes()


def written(name):
    d, k = drawing(name)
    return kcdb.write(d, k, written_by=WRITTEN_BY, page_size=PAGE)


def edit(data, script):
    """`data` with an SQL script run on it, as another program would (foreign keys off, SQLite's default)."""
    db = sqlite3.connect(":memory:", isolation_level=None)
    try:
        db.deserialize(data)
        db.executescript(script)
        db.execute("VACUUM")  # no free pages left behind: the file stays as small as a fresh one
        return db.serialize()
    finally:
        db.close()


def database(script, application_id):
    db = sqlite3.connect(":memory:", isolation_level=None)
    try:
        db.execute(f"PRAGMA page_size = {PAGE}")
        db.execute(f"PRAGMA application_id = {application_id}")
        db.executescript(script)
        return db.serialize()
    finally:
        db.close()


def pages(data):
    return int.from_bytes(data[16:18], "big") or 65536


def root_page(data, table):
    db = sqlite3.connect(":memory:")
    try:
        db.deserialize(data)
        return db.execute("SELECT rootpage FROM sqlite_schema WHERE name = ?", (table,)).fetchone()[0]
    finally:
        db.close()


def damaged(data):
    """`data` with the first page of kcdb_entities' tree no longer a b-tree page: its type byte is 0."""
    size = pages(data)
    at = (root_page(data, "kcdb_entities") - 1) * size
    out = bytearray(data)
    out[at] = 0
    return bytes(out)


def truncated(data):
    """`data` cut after half its pages, as a copy stopped part way."""
    size = pages(data)
    count = len(data) // size
    return data[: (count // 2) * size]


def pretty(data):
    """Every JSON value written another way: indented, members in reverse order (spec §6.5)."""
    def turn(value):
        if isinstance(value, dict):
            return {k: turn(value[k]) for k in reversed(list(value))}
        if isinstance(value, list):
            return [turn(v) for v in value]
        return value

    def text(raw):
        return json.dumps(turn(json.loads(raw)), ensure_ascii=False, indent=2)

    db = sqlite3.connect(":memory:", isolation_level=None)
    try:
        db.deserialize(data)
        db.execute("BEGIN")
        for table, key, column in (("kcdb_document", "part", "value"), ("kcdb_layers", "ord", "definition"),
                                   ("kcdb_entities", "ord", "definition"), ("kcdb_blocks", "ord", "definition")):
            for k, raw in db.execute(f"SELECT {key}, {column} FROM {table}").fetchall():
                db.execute(f"UPDATE {table} SET {column} = ? WHERE {key} = ?", (text(raw), k))
        db.execute("COMMIT")
        db.execute("VACUUM")
        return db.serialize()
    finally:
        db.close()


OWN_TABLES = """
CREATE TABLE parsel_malik (
  uid TEXT NOT NULL REFERENCES kcdb_entities (uid),
  malik TEXT NOT NULL,
  hisse TEXT
);
INSERT INTO parsel_malik (uid, malik, hisse)
  SELECT uid, 'Örnek Malik 1', '1/2' FROM kcdb_entities WHERE layer_id = 'parsel' AND kind = 'polygon' LIMIT 1;
INSERT INTO parsel_malik (uid, malik, hisse)
  SELECT uid, 'Örnek Malik 2', '1/2' FROM kcdb_entities WHERE layer_id = 'parsel' AND kind = 'polygon' LIMIT 1;
CREATE INDEX parsel_malik_uid ON parsel_malik (uid);
CREATE VIEW parsel_malikleri AS
  SELECT e.ord, e.uid, m.malik, m.hisse FROM kcdb_entities e JOIN parsel_malik m ON m.uid = e.uid;
CREATE TRIGGER parsel_malik_bos BEFORE INSERT ON parsel_malik WHEN NEW.malik = ''
  BEGIN SELECT RAISE(ABORT, 'malik boş olamaz'); END;
"""

EXTENSION = ("INSERT INTO kcdb_extensions (table_name, column_name, extension_name, definition, scope) VALUES "
             "('parsel_malik', NULL, 'kentos.parsel-malik', 'Gelecekteki bir sürümün parsel malik tablosu (örnek).', "
             "'{scope}');")

LATER = """
PRAGMA user_version = 10400;
UPDATE kcdb_meta SET value = '1.4' WHERE key = 'version';
INSERT INTO kcdb_meta (key, value) VALUES ('locale', 'tr-TR');
ALTER TABLE kcdb_layers ADD COLUMN locked_by TEXT;
ALTER TABLE kcdb_entities ADD COLUMN edited_by TEXT;
UPDATE kcdb_entities SET edited_by = 'operatör' WHERE ord = 1;
CREATE TABLE kcdb_history (ord INTEGER PRIMARY KEY, what TEXT NOT NULL);
INSERT INTO kcdb_history (what) VALUES ('kaydedildi');
"""


def build():
    """Every file: path → (bytes, how --check compares it: bytes, rows or read)."""
    out = {}
    base = written("drawing")
    for name in ("drawing", "pens", "blocks", "clipping"):
        out[f"{name}.kcdb"] = (base if name == "drawing" else written(name), "rows")
    out["own-tables.kcdb"] = (edit(base, OWN_TABLES), "rows")
    out["write-only-extension.kcdb"] = (edit(base, OWN_TABLES + EXTENSION.format(scope="write-only")), "rows")
    out["pretty-json.kcdb"] = (pretty(base), "rows")
    out["newer-writer.kcdb"] = (edit(base, LATER), "rows")
    wal = bytearray(base)
    wal[18] = wal[19] = 2
    out["wal-header.kcdb"] = (bytes(wal), "rows")

    broken = {
        "empty.kcdb": (b"", "bytes"),
        "foreign.kcdb": ("Bu dosya bir proje veritabanı değil.\n".encode("utf-8"), "bytes"),
        "short-header.kcdb": (kcdb.SQLITE_MAGIC + bytes(40), "bytes"),
        "geopackage.kcdb": (database("CREATE TABLE gpkg_contents (table_name TEXT NOT NULL PRIMARY KEY);",
                                     0x47504B47), "rows"),
        "sqlite.kcdb": (database("CREATE TABLE notlar (metin TEXT); INSERT INTO notlar VALUES ('bir not');", 0),
                        "rows"),
        "major-2.kcdb": (edit(base, "PRAGMA user_version = 20000;"), "rows"),
        "no-version.kcdb": (edit(base, "PRAGMA user_version = 0;"), "rows"),
        "damaged.kcdb": (damaged(base), "read"),
        "truncated.kcdb": (truncated(base), "read"),
        "missing-table.kcdb": (edit(base, "DROP TABLE kcdb_blocks;"), "rows"),
        "missing-column.kcdb": (edit(base, "ALTER TABLE kcdb_extensions DROP COLUMN scope;"), "rows"),
        "view-table.kcdb": (edit(base, "DROP TABLE kcdb_blocks; "
                                       "CREATE VIEW kcdb_blocks AS SELECT 1 AS ord, '{}' AS definition WHERE 0;"),
                            "rows"),
        "missing-meta.kcdb": (edit(base, "DELETE FROM kcdb_meta WHERE key = 'kcad_sha256';"), "rows"),
        "bad-format.kcdb": (edit(base, "UPDATE kcdb_meta SET value = 'kentos.kcad' WHERE key = 'format';"), "rows"),
        "bad-number.kcdb": (edit(base, "UPDATE kcdb_meta SET value = '+' || value WHERE key = 'kcad_length';"),
                            "rows"),
        "blob-value.kcdb": (edit(base, "UPDATE kcdb_meta SET value = CAST(value AS BLOB) "
                                       "WHERE key = 'kcad_length';"), "rows"),
        "newer-reader.kcdb": (edit(base, "PRAGMA user_version = 10100; UPDATE kcdb_meta SET value = '1.1' "
                                         "WHERE key IN ('version', 'min_reader');"), "rows"),
        "newer-kcad-reader.kcdb": (edit(base, "UPDATE kcdb_meta SET value = '1' "
                                              "WHERE key = 'kcad_min_reader_minor';"), "rows"),
        "unknown-kcad-extension.kcdb": (edit(base, "UPDATE kcdb_meta SET value = '[\"kentos.gelecek\"]' "
                                                   "WHERE key = 'kcad_extensions';"), "rows"),
        "unknown-extension.kcdb": (edit(base, OWN_TABLES + EXTENSION.format(scope="read-write")), "rows"),
        "unknown-part.kcdb": (edit(base, "INSERT INTO kcdb_document (part, value) VALUES ('gelecek', '1');"),
                              "rows"),
        "empty-part.kcdb": (edit(base, "INSERT INTO kcdb_document (part, value) VALUES ('arrays', '[]');"), "rows"),
        "layer-parent.kcdb": (edit(base, "UPDATE kcdb_layers SET ord = ord + 10 WHERE id = 'kadastro';"), "rows"),
        "layer-id.kcdb": (edit(base, "UPDATE kcdb_layers SET definition = json_set(definition, '$.id', 'parsel') "
                                     "WHERE id = 'parsel';"), "rows"),
        "entity-order.kcdb": (edit(base, "UPDATE kcdb_entities SET ord = 16 WHERE ord = 15;"), "rows"),
        "slot-id.kcdb": (edit(base, "UPDATE kcdb_entities SET definition = json_set(definition, '$.id', 1) "
                                    "WHERE ord = 1;"), "rows"),
        "uppercase-uid.kcdb": (edit(base, "UPDATE kcdb_entities SET uid = upper(uid) WHERE ord = 1;"), "rows"),
        "hash-mismatch.kcdb": (edit(base, "UPDATE kcdb_entities SET definition = "
                                          "json_set(definition, '$.attrs.Ad', 'P2') WHERE ord = 1;"), "rows"),
        "other-header.kcdb": (edit(base, "UPDATE kcdb_meta SET value = '[\"kentos.pens\"]' "
                                         "WHERE key = 'kcad_extensions';"), "rows"),
    }
    for name, value in broken.items():
        out[f"broken/{name}"] = value
    return out


def content(data):
    """What a database holds, whatever SQLite version wrote it: the header fields the format names (§3), the schema
    and every table's rows."""
    fields = {
        "applicationId": int.from_bytes(data[68:72], "big"),
        "userVersion": int.from_bytes(data[60:64], "big"),
        "journal": [data[18], data[19]],
        "pageSize": pages(data),
        "encoding": int.from_bytes(data[56:60], "big"),
    }
    head = bytearray(data[: kcdb.HEADER])
    for at in (18, 19):
        if head[at] == 2:
            head[at] = 1
    db = sqlite3.connect(":memory:")
    db.text_factory = bytes
    try:
        db.deserialize(bytes(head) + data[kcdb.HEADER :])
        schema = sorted(map(repr, db.execute("SELECT type, name, tbl_name, sql FROM sqlite_schema")))
        rows = {}
        for (name,) in db.execute("SELECT name FROM sqlite_schema WHERE type = 'table'").fetchall():
            table = name.decode("utf-8")
            rows[table] = sorted(map(repr, db.execute(f'SELECT * FROM "{table}"')))
    finally:
        db.close()
    return fields, schema, rows


def check(files):
    problems = []
    for rel, (data, how) in files.items():
        path = DIR / rel
        if not path.exists():
            problems.append(f"{rel}: diskte yok (betiği --check olmadan çalıştırın)")
            continue
        disk = path.read_bytes()
        if how == "bytes" and disk != data:
            problems.append(f"{rel}: diskteki dosya yeniden üretilenle aynı değil (betiği --check olmadan çalıştırın)")
        elif how == "rows" and content(disk) != content(data):
            problems.append(f"{rel}: diskteki veritabanının içeriği yeniden üretilenle aynı değil "
                            "(betiği --check olmadan çalıştırın)")
    expected = json.loads((DIR / "expected.json").read_text("utf-8"))
    for case in expected["files"]:
        name = case["file"]
        data = (DIR / name).read_bytes()
        got = kcdb.sniff(data)
        if got != case["sniff"]:
            problems.append(f"{name}: koklama {got}, beklenen {case['sniff']}")
        try:
            out = kcdb.to_kcad(data)
            kcdb.read(data)
        except kcdb.KcdbError as e:
            if case.get("error") != e.code:
                problems.append(f"{name}: {e.code} ({e.message}), beklenen {case.get('error') or 'geçerli'}")
            continue
        if "error" in case:
            problems.append(f"{name}: okundu, beklenen hata {case['error']}")
        elif out != (DIR / case["kcad"]).read_bytes():
            problems.append(f"{name}: çiziminin .kcad'i {case['kcad']} ile aynı değil")
    listed = {c["file"] for c in expected["files"]}
    for rel in files:
        if rel not in listed:
            problems.append(f"{rel}: expected.json'da yok")
    for name in sorted(listed - set(files)):
        if not name.startswith("kentos/"):  # KentOS's own writer's
            problems.append(f"{name}: expected.json'da var, üreteç yazmıyor")
    return problems


def main():
    files = build()
    if "--check" in sys.argv[1:]:
        problems = check(files)
        for p in problems:
            print(p, file=sys.stderr)
        if problems:
            return 1
        print(f"KCDB v1 fixture'ları tutarlı: {len(files)} dosya, expected.json'daki her dosya okuyucuyla aynı "
              "sonucu veriyor.")
        return 0
    for rel, (data, _) in files.items():
        path = DIR / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    print(f"{len(files)} dosya yazıldı: {DIR.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
