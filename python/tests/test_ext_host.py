"""An extension's own process (kentos.ext_host) against a stand-in KentOS: this test starts
`python -m kentos.ext_host` as KentOS does, says hello with a package of its own, invokes its contributions and answers
their requests on a headless drawing, as KentOS answers them on its open one."""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
import textwrap
import time
import unittest
from typing import Any

import kentos.cad as cad

#: What KentOS's Rust measured in fixtures/audit-facts/v1/denetim.kcad (`kentos_standards::audit_facts`).
FACTS = os.path.join(os.path.dirname(__file__), "..", "..", "fixtures", "audit-facts", "v1", "denetim.json")

LOGIC = '''
"""A stand-in extension's functions."""
import os
import pathlib

from kentos import ext

# Imported only when a contribution is invoked: this file says when.
pathlib.Path(os.environ["KENTOS_TEST_IMPORTED"]).write_text("imported")


@ext.command("count-layers")
def count_layers(ctx):
    print("katmanlar okunuyor")
    names = [layer.name for layer in ctx.doc.layers()]
    ctx.log(f"{len(names)} katman")
    return ctx.report([{"katman": n} for n in names], title="Katmanlar")


@ext.command("loop")
def loop(ctx):
    n = 0
    while True:
        n += 1
        ctx.check()


@ext.command("raises")
def raises(ctx):
    return 1 / 0


@ext.audit("no-number")
def no_number(facts):
    findings = []
    for f in facts.features("Yapı"):
        if not f.attrs.get("no"):
            findings.append(ext.AuditFinding(
                message=f"{f.id} numarasız", feature_id=f.id,
                fix=ext.SemanticFix(title="Numara ver", command="cad.entities.set",
                                    args={"uids": [f.id], "operation": "attributes", "attrs": {"no": "Y-99"}})))
    if facts.cut:
        findings.append(ext.AuditFinding(message="çizimin yalnız bir kısmı denetlendi", severity="info"))
    return findings


@ext.audit("not-findings")
def not_findings(facts):
    return ["bir bulgu değil"]


@ext.audit("overlaps")
def overlaps(facts):
    # What KentOS measured: the rule does no geometry of its own (docs/adr/8057 §36).
    parcels = facts.project.layer("Parsel")
    return [ext.AuditFinding(message=f"{o.area:g} m² çakışma", severity="error", feature_id=o.a)
            for o in parcels.overlaps]


@ext.command("ordered")
def ordered(ctx):
    return ctx.report([{"yapı": "B1", "mesafe_m": 2.0}, {"yapı": "B2", "durum": "parsel dışında"}])


@ext.command("found")
def found(ctx):
    # docs/adr/8057 §131: what an agent that ran the command reads beside the line the user sees.
    import datetime
    return ctx.message("1 aykırı", data={"bulgular": [{"madde": "6", "olcu": 2.5, "gun": datetime.date(2026, 12, 27)}]})


@ext.command("given")
def given(ctx):
    return ctx.message("ajan" if ctx.given is not None else "kullanıcı", data={"given": ctx.given})


@ext.command("ask")
def ask(ctx):
    values = ctx.dialog(
        "Numarala",
        [{"type": "textField", "id": "onek", "label": "Önek", "value": "Y-"},
         {"type": "numberField", "id": "ilk", "label": "İlk numara", "value": 1}],
        ok="Numarala",
        wrong=("ilk", "Bu numara var.") if ctx.params.get("again") else None,
    )
    if values is None:
        return ctx.message("Vazgeçildi.")
    if not ctx.confirm(f"{values['onek']}{int(values['ilk'])} ile başlansın mı?"):
        return ctx.message("Onaylanmadı.")
    return ctx.report([values])


@ext.command("wizard")
def wizard(ctx):
    # docs/adr/8057 §60: a dialog whose tabs are a wizard's steps.
    values = ctx.dialog(
        "Sihirbaz",
        [{"type": "textField", "id": "a", "label": "A", "tab": "Bir"},
         {"type": "textField", "id": "b", "label": "B", "tab": "İki"}],
        ok="Bitir",
        steps=True,
    )
    return ctx.report([values or {}])


@ext.command("fill")
def fill(ctx):
    # docs/adr/8057 §32: a panel's command changes its panel as it runs.
    if ctx.panel is None:
        return ctx.message("Panel yok.")
    import datetime
    kept = ctx.panel.set("mahalle", options=[{"value": "m1", "label": "Merkez"}, "Yeni"], value="Yeni")
    ctx.panel.set("ara", enabled=False)
    ctx.panel.set("gun", value=datetime.date(2026, 11, 15))
    ctx.panel.rows("liste", [{"ad": "A", "alan": 12.5}], columns=["ad", "alan"])
    ctx.panel.say("Yüklendi.", "success")
    ctx.panel.focus("ad")
    shown = ctx.open_panel("sonuc-paneli")
    shown.rows("tablo", [{"no": 1}])
    # docs/adr/8057 §127: a row chosen by its key, a component's page brought up, a document opened.
    shown.set("tablo", value=1)
    shown.show("tablo")
    ctx.open_file("rapor.pdf")
    return ctx.report([{"panel": ctx.panel.id, "kept": kept}])


@ext.command("picture")
def picture(ctx):
    # docs/adr/8057 §40: a picture its code made, as PNG bytes or a PNG file; None takes it away.
    import pathlib
    import tempfile
    png = bytes([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) + "-kucuk".encode()
    ctx.panel.set("grafik", image=png)
    path = pathlib.Path(tempfile.mkdtemp()) / "grafik.png"
    path.write_bytes(png)
    ctx.panel.set("grafik", image=path)
    ctx.panel.set("grafik", image=None)
    return ctx.message("Çizildi.")


@ext.command("schema")
def schema(ctx):
    return ctx.apply_declarative_schema("schema.json")


@ext.drawing_tool("place")
def place(ctx, shape):
    print(repr(shape))
    return ctx.add_feature(ctx.doc.active_layer, shape, {"durum": "BOS", "boyut": 1.1})


@ext.command("another-id")
def wrong_id(ctx):
    return ctx.message("çalışmamalıydı")


def unmarked(ctx):
    return ctx.message("çalışmamalıydı")


@ext.command("asks-host")
def asks_host(ctx):
    """Asks KentOS for something it refuses: the failure says KentOS's words."""
    ctx.doc.blocks()
'''


class Kentos:
    """Runs an extension's process as KentOS starts it (extensions/runner.rs `interpreter_args`) and answers it on a
    headless drawing."""

    def __init__(self, package: str, imported: str, pycache: str) -> None:
        self.drawing = cad.Document.new("Eklenti")
        self.session = self.drawing._session
        env = dict(os.environ, KENTOS_TEST_IMPORTED=imported)
        self.process = subprocess.Popen(
            [sys.executable, "-I", "-X", f"pycache_prefix={pycache}", "-m", "kentos.ext_host"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env=env,
        )
        self.package = package
        self.runs = 0
        #: What the user answers each dialog, in turn (None: İptal); the dialogs asked, as they came.
        self.dialog_answers: list[Any] = []
        self.dialogs: list[dict[str, Any]] = []
        self.panel_calls: list[tuple[str, dict[str, Any]]] = []
        self.touched: set[str] = set()
        #: The documents a run had opened (``ctx.open_file``).
        self.opened: list[str] = []

    def receive(self) -> dict[str, Any]:
        assert self.process.stdout is not None
        line = self.process.stdout.readline()
        assert line, "the process ended"
        message: dict[str, Any] = json.loads(line)
        return message

    def send(self, message: dict[str, Any]) -> None:
        assert self.process.stdin is not None
        self.process.stdin.write((json.dumps(message) + "\n").encode())
        self.process.stdin.flush()

    def hello(self, protocol: int = 1) -> dict[str, Any]:
        self.send(
            {
                "type": "hello",
                "protocol": protocol,
                "extension": "tr.ornek.deneme",
                "version": "1.0.0",
                "digest": "sha256:0",
                "source": self.package,
                "paths": ["src"],
            }
        )
        return self.receive()

    def invoke(
        self,
        local: str,
        handler: str,
        cancel_after: float | None = None,
        kind: str = "command",
        params: dict[str, Any] | None = None,
        document: bool | None = None,
        panel: str | None = None,
        given: list[str] | None = None,
    ) -> tuple[dict[str, Any], list[dict[str, Any]]]:
        """(done, what came before it)."""
        self.runs += 1
        message: dict[str, Any] = {
            "type": "invoke",
            "id": self.runs,
            "kind": kind,
            "local": local,
            "handler": handler,
            "params": params or {},
            "settings": {},
            "document": kind in ("command", "drawingTool") if document is None else document,
        }
        if panel is not None:
            message["panel"] = panel
        if given is not None:
            message["given"] = given
        self.send(message)
        if cancel_after is not None:
            time.sleep(cancel_after)
            self.send({"type": "cancel", "id": self.runs})
        said: list[dict[str, Any]] = []
        while True:
            m = self.receive()
            if m["type"] == "call":
                self.answer(m)
            elif m["type"] == "done":
                assert m["id"] == self.runs
                return m, said
            else:
                said.append(m)

    def answer(self, call: dict[str, Any]) -> None:
        method, params = call["method"], call["params"]
        if method in ("summary", "layers"):
            result: Any = json.loads(getattr(self.session, method)())
            self.send({"type": "reply", "id": call["id"], "ok": True, "result": result})
        elif method == "entities":
            # A page of objects, as KentOS reads its open drawing for doc.entities.
            bbox = params.get("bbox")
            result = json.loads(
                self.session.entities(
                    params.get("layer"),
                    params.get("kinds"),
                    None if bbox is None else tuple(bbox),
                    params.get("after"),
                    params.get("limit"),
                )
            )
            self.send({"type": "reply", "id": call["id"], "ok": True, "result": result})
        elif method == "dialog":
            # The user answers in KentOS's window: here, the next answer given.
            self.dialogs.append(params)
            answer = self.dialog_answers.pop(0) if self.dialog_answers else None
            self.send({"type": "reply", "id": call["id"], "ok": True, "result": answer})
        elif method.startswith("panel."):
            # The panel the run started from, changed as KentOS's panel session would: applied, else not (the user
            # changed that input).
            self.panel_calls.append((method, params))
            applied = not (method == "panel.set" and params.get("id") in self.touched)
            self.send({"type": "reply", "id": call["id"], "ok": True, "result": {"applied": applied}})
        elif method == "file.open":
            self.opened.append(params["path"])
            self.send({"type": "reply", "id": call["id"], "ok": True, "result": {"opened": True}})
        elif method == "run":
            # A write, as KentOS's broker runs it on its drawing (the drawing tool's add_feature).
            result = json.loads(
                self.session.run(params["command"], params["op"], json.dumps(params["input"]), params.get("version"))
            )
            self.send({"type": "reply", "id": call["id"], "ok": True, "result": result})
        else:
            self.send({"type": "reply", "id": call["id"], "ok": False, "code": "capability", "message": method})

    def close(self) -> None:
        if self.process.poll() is None:
            self.send({"type": "quit"})
            try:
                self.process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.process.kill()
        for stream in (self.process.stdin, self.process.stdout, self.process.stderr):
            if stream is not None:
                stream.close()


class ExtHostTest(unittest.TestCase):
    def setUp(self) -> None:
        self.folder = tempfile.mkdtemp(prefix="kentos-ext-host-")
        source = os.path.join(self.folder, "src", "deneme")
        os.makedirs(source)
        with open(os.path.join(source, "__init__.py"), "w", encoding="utf-8") as f:
            f.write("")
        with open(os.path.join(source, "logic.py"), "w", encoding="utf-8") as f:
            f.write(textwrap.dedent(LOGIC))
        self.imported = os.path.join(self.folder, "imported.txt")
        self.pycache = tempfile.mkdtemp(prefix="kentos-ext-pyc-")
        self.kentos = Kentos(self.folder, self.imported, self.pycache)

    def tearDown(self) -> None:
        self.kentos.close()
        shutil.rmtree(self.folder, ignore_errors=True)
        shutil.rmtree(self.pycache, ignore_errors=True)

    def test_code_is_imported_only_when_invoked_and_answers_with_its_report(self) -> None:
        ready = self.kentos.hello()
        self.assertEqual(ready["type"], "ready")
        self.assertEqual(ready["protocol"], 1)
        self.assertFalse(os.path.exists(self.imported), "nothing imported at hello")
        done, said = self.kentos.invoke("count-layers", "deneme.logic:count_layers")
        self.assertTrue(done["ok"], done)
        self.assertTrue(os.path.exists(self.imported))
        result = done["result"]
        self.assertEqual(result["kind"], "report")
        self.assertEqual(result["title"], "Katmanlar")
        self.assertGreaterEqual(len(result["rows"]), 1)
        printed = [m for m in said if m["type"] == "out"]
        self.assertEqual(printed[0]["text"], "katmanlar okunuyor\n")
        self.assertEqual(printed[0]["id"], 1, "what a run prints carries its id")
        logged = [m for m in said if m["type"] == "log"]
        self.assertTrue(logged and logged[0]["text"].endswith("katman"))

    def test_a_reports_columns_keep_the_order_its_rows_give(self) -> None:
        self.kentos.hello()
        done, _ = self.kentos.invoke("ordered", "deneme.logic:ordered")
        self.assertEqual(done["result"]["columns"], ["yapı", "mesafe_m", "durum"])

    def test_what_a_command_found_goes_beside_its_line_for_an_agent(self) -> None:
        self.kentos.hello()
        done, _ = self.kentos.invoke("found", "deneme.logic:found")
        self.assertTrue(done["ok"], done)
        found = {"bulgular": [{"madde": "6", "olcu": 2.5, "gun": "2026-12-27"}]}
        self.assertEqual(done["result"], {"kind": "message", "message": "1 aykırı", "data": found})

    def test_a_command_knows_an_agents_run_and_what_it_gave(self) -> None:
        self.kentos.hello()
        form = {"yan_bahce": 3.0, "kullanim": "Konut"}
        for given, who, held in ((None, "kullanıcı", None), ([], "ajan", {}), (["yan_bahce"], "ajan", {"yan_bahce": 3.0})):
            with self.subTest(given):
                done, _ = self.kentos.invoke("given", "deneme.logic:given", params=form, given=given)
                self.assertEqual((done["result"]["message"], done["result"]["data"]), (who, {"given": held}))

    def test_a_command_asks_the_user_in_a_dialog_and_goes_on_with_the_answer(self) -> None:
        # docs/adr/8057 §29: ctx.dialog sends a panel's fields and waits; Tamam's values come back by id, İptal's None;
        # ctx.confirm is a dialog of words, True for its yes.
        self.kentos.hello()
        self.kentos.dialog_answers = [{"onek": "A-", "ilk": 7}, {}]
        done, _ = self.kentos.invoke("ask", "deneme.logic:ask")
        self.assertTrue(done["ok"], done)
        self.assertEqual(done["result"]["rows"], [{"onek": "A-", "ilk": 7}])
        first, second = self.kentos.dialogs
        self.assertEqual((first["title"], first["ok"], first["cancel"]), ("Numarala", "Numarala", "İptal"))
        self.assertNotIn("steps", first, "a dialog that is no wizard does not say so")
        self.assertNotIn("wrong", first)
        self.assertEqual([c["id"] for c in first["body"]], ["onek", "ilk"])
        self.assertEqual(second["body"], [{"type": "text", "text": "A-7 ile başlansın mı?"}])
        self.assertEqual((second["ok"], second["cancel"]), ("Evet", "Hayır"))
        # İptal: None, the code says so.
        self.kentos.dialog_answers = [None]
        done, _ = self.kentos.invoke("ask", "deneme.logic:ask")
        self.assertEqual(done["result"]["message"], "Vazgeçildi.")
        # Asked again (docs/adr/8057 §137): the field the code found wrong, and why.
        self.kentos.dialog_answers = [None]
        self.kentos.invoke("ask", "deneme.logic:ask", params={"again": True})
        self.assertEqual(self.kentos.dialogs[-1]["wrong"], {"id": "ilk", "why": "Bu numara var."})
        # Onaylanmadı: the second dialog's İptal.
        self.kentos.dialog_answers = [{"onek": "Y-", "ilk": 1}, None]
        done, _ = self.kentos.invoke("ask", "deneme.logic:ask")
        self.assertEqual(done["result"]["message"], "Onaylanmadı.")

    def test_a_wizard_dialog_says_its_steps(self) -> None:
        # docs/adr/8057 §60: steps=True goes with the dialog; its values come back as a dialog's.
        self.kentos.hello()
        self.kentos.dialog_answers = [{"a": "1", "b": "2"}]
        done, _ = self.kentos.invoke("wizard", "deneme.logic:wizard")
        self.assertTrue(done["ok"], done)
        self.assertEqual(done["result"]["rows"], [{"a": "1", "b": "2"}])
        (asked,) = self.kentos.dialogs
        self.assertIs(asked["steps"], True)
        self.assertEqual(asked["ok"], "Bitir")

    def test_a_panels_command_changes_its_panel_as_it_runs(self) -> None:
        # docs/adr/8057 §32: ctx.panel is the panel the run started from; its changes go to KentOS as calls, values
        # made plain (a date as ISO text); a value the user typed meanwhile is kept (False). Without a panel, None.
        self.kentos.hello()
        self.kentos.touched = {"mahalle"}
        done, _ = self.kentos.invoke("fill", "deneme.logic:fill", panel="arama")
        self.assertTrue(done["ok"], done)
        self.assertEqual(done["result"]["rows"], [{"panel": "arama", "kept": False}])
        calls = self.kentos.panel_calls
        self.assertEqual(
            [m for m, _ in calls],
            [
                "panel.set", "panel.set", "panel.set", "panel.rows", "panel.say", "panel.focus", "panel.open", "panel.rows",
                "panel.set", "panel.show",
            ],
        )
        self.assertEqual(calls[8][1], {"id": "tablo", "value": 1, "panel": "sonuc-paneli"})
        self.assertEqual(calls[9][1], {"id": "tablo", "panel": "sonuc-paneli"})
        self.assertEqual(self.kentos.opened, [os.path.abspath("rapor.pdf")])
        self.assertEqual(
            calls[0][1],
            {"id": "mahalle", "value": "Yeni", "options": [{"value": "m1", "label": "Merkez"}, "Yeni"], "panel": "arama"},
        )
        self.assertEqual(calls[1][1], {"id": "ara", "enabled": False, "panel": "arama"})
        self.assertEqual(calls[2][1], {"id": "gun", "value": "2026-11-15", "panel": "arama"})
        self.assertEqual(
            calls[3][1], {"id": "liste", "rows": [{"ad": "A", "alan": 12.5}], "columns": ["ad", "alan"], "panel": "arama"}
        )
        self.assertEqual(calls[4][1], {"text": "Yüklendi.", "kind": "success", "panel": "arama"})
        # Another of its panels, opened by the code: its requests name it.
        self.assertEqual(calls[6][1], {"panel": "sonuc-paneli"})
        self.assertEqual(calls[7][1], {"id": "tablo", "rows": [{"no": 1}], "columns": ["no"], "panel": "sonuc-paneli"})
        done, _ = self.kentos.invoke("fill", "deneme.logic:fill")
        self.assertEqual(done["result"]["message"], "Panel yok.")

    def test_a_panels_picture_goes_as_base64_png(self) -> None:
        # docs/adr/8057 §40: bytes or a file's, as base64; None clears it; KentOS checks the PNG.
        import base64
        self.kentos.hello()
        done, _ = self.kentos.invoke("picture", "deneme.logic:picture", panel="arama")
        self.assertTrue(done["ok"], done)
        sent = base64.b64encode(bytes([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) + b"-kucuk").decode("ascii")
        self.assertEqual(
            [p for _, p in self.kentos.panel_calls],
            [
                {"id": "grafik", "image": sent, "panel": "arama"},
                {"id": "grafik", "image": sent, "panel": "arama"},
                {"id": "grafik", "image": None, "panel": "arama"},
            ],
        )

    def test_what_this_kentos_cannot_do_is_said_as_unavailable(self) -> None:
        # A schema without a drawing it may write to: a missing ability, not the extension's failure.
        self.kentos.hello()
        done, _ = self.kentos.invoke("schema", "deneme.logic:schema", document=False)
        self.assertFalse(done["ok"])
        self.assertTrue(done.get("unavailable"), done)
        self.assertIn("katman şeması", done["message"])
        self.assertNotIn("error", done, "no traceback: the extension's code did not fail")

    def test_a_packages_schema_is_set_up_through_the_broker(self) -> None:
        # docs/adr/8057 §23: schema.json read from the package's own folder, its layer written through KentOS's broker
        # with its schema name as its id.
        with open(os.path.join(self.folder, "schema.json"), "w", encoding="utf-8") as f:
            json.dump({"layers": [{"name": "oda", "title": "Oda", "geometry": "area",
                                   "fields": [{"name": "oda_no", "kind": "text"}]}]}, f)
        self.kentos.hello()
        done, _ = self.kentos.invoke("schema", "deneme.logic:schema")
        self.assertTrue(done["ok"], done)
        self.assertEqual(done["result"]["message"], "1 grup ve katman kuruldu.")
        self.assertEqual(done["result"]["rows"], [{"Tür": "Katman", "Kimlik": "oda", "Ad": "Oda",
                                                   "Sonuç": "eklendi"}])
        layers = json.loads(self.kentos.session.layers())
        found = [n for n in layers if n["id"] == "oda"]
        self.assertEqual([n["name"] for n in found], ["Oda"])
        self.assertEqual([f["name"] for f in found[0]["fields"]], ["oda_no"])

    def test_the_package_stays_as_installed(self) -> None:
        # Its integrity check refuses files added to it: the bytecode goes to the environment's folder (14 November 2026:
        # an extension stopped at the next start after its first run).
        self.kentos.hello()
        done, _ = self.kentos.invoke("count-layers", "deneme.logic:count_layers")
        self.assertTrue(done["ok"], done)
        added = [
            os.path.join(root, name)
            for root, dirs, files in os.walk(os.path.join(self.folder, "src"))
            for name in dirs + files
            if name == "__pycache__" or name.endswith(".pyc")
        ]
        self.assertEqual(added, [])
        compiled = [name for _, _, files in os.walk(self.pycache) for name in files if name.startswith("logic.")]
        self.assertTrue(compiled, "its bytecode is kept in the environment's folder")

    def test_a_function_not_marked_as_the_manifest_says_is_refused(self) -> None:
        self.kentos.hello()
        done, _ = self.kentos.invoke("count-layers", "deneme.logic:wrong_id")
        self.assertTrue(done.get("refused"), done)
        self.assertIn("@ext.command(\"another-id\")", done["message"])
        done, _ = self.kentos.invoke("count-layers", "deneme.logic:unmarked")
        self.assertTrue(done.get("refused"), done)
        self.assertIn("işaretsiz", done["message"])
        done, _ = self.kentos.invoke("count-layers", "deneme.logic:missing")
        self.assertTrue(done.get("refused"), done)
        done, _ = self.kentos.invoke("count-layers", "no-colon")
        self.assertTrue(done.get("refused"), done)

    def test_an_exception_is_reported_with_its_traceback(self) -> None:
        self.kentos.hello()
        done, _ = self.kentos.invoke("raises", "deneme.logic:raises")
        self.assertFalse(done["ok"])
        self.assertEqual(done["exception"], "ZeroDivisionError")
        self.assertIn("1 / 0", done["error"])

    def test_a_hosts_refusal_reads_as_its_words(self) -> None:
        # docs/adr/8057 §73: KentOS's refusal as its words and its code, not as the pair's tuple.
        self.kentos.hello()
        done, _ = self.kentos.invoke("asks-host", "deneme.logic:asks_host")
        self.assertFalse(done["ok"])
        self.assertEqual(done["exception"], "HostError")
        self.assertEqual(done["message"], "blocks (capability)")

    def test_durdur_is_heard_while_the_code_computes(self) -> None:
        self.kentos.hello()
        started = time.monotonic()
        done, _ = self.kentos.invoke("loop", "deneme.logic:loop", cancel_after=0.3)
        self.assertTrue(done.get("stopped"), done)
        self.assertLess(time.monotonic() - started, 3.0, "stopped within a second of Durdur")
        # The process goes on: the next run works.
        done, _ = self.kentos.invoke("count-layers", "deneme.logic:count_layers")
        self.assertTrue(done["ok"], done)

    def test_a_package_carrying_kentos_is_refused(self) -> None:
        # KentOS's library comes from the environment (PY-UV-31): a package's own `kentos` would shadow it.
        os.makedirs(os.path.join(self.folder, "src", "kentos"))
        with open(os.path.join(self.folder, "src", "kentos", "__init__.py"), "w", encoding="utf-8") as f:
            f.write("")
        refused = self.kentos.hello()
        self.assertEqual(refused["type"], "refused")
        self.assertIn("kentos", refused["message"])

    def audit(self, local: str, handler: str, facts: dict[str, Any]) -> dict[str, Any]:
        """An audit rule run on `facts` (docs/adr/8057 §17): its done."""
        self.kentos.runs += 1
        self.kentos.send({"type": "invoke", "id": self.kentos.runs, "kind": "audit", "local": local,
                          "handler": handler, "facts": facts, "document": False})
        while True:
            done = self.kentos.receive()
            if done["type"] == "done":
                return done

    def test_an_audit_rule_reads_the_layers_as_data_and_answers_findings(self) -> None:
        self.kentos.hello()
        building = lambda uid, attrs: {"uid": uid, "layer": "Yapı", "geometry": None,  # noqa: E731
                                       "entity": {"kind": "polygon", "attrs": attrs}}
        facts = {"layers": [{"id": "yapi", "name": "Yapı",
                             "features": [building("u1", {"no": "Y-01"}), building("u2", {})]}], "cut": True}
        done = self.audit("no-number", "deneme.logic:no_number", facts)
        self.assertTrue(done["ok"], done)
        self.assertEqual(done["result"]["kind"], "findings")
        findings = done["result"]["findings"]
        self.assertEqual([f.get("featureId") for f in findings], ["u2", None])
        self.assertEqual(findings[0]["severity"], "warning")
        self.assertEqual(findings[0]["fix"], {"title": "Numara ver", "command": "cad.entities.set",
                                              "args": {"uids": ["u2"], "operation": "attributes",
                                                       "attrs": {"no": "Y-99"}}})
        self.assertEqual(findings[1]["severity"], "info", "the rule knows the facts were cut")
        # What is not a finding is the rule's mistake, said with what to return.
        done = self.audit("not-findings", "deneme.logic:not_findings", facts)
        self.assertFalse(done["ok"])
        self.assertEqual(done["exception"], "TypeError")
        self.assertIn("ext.AuditFinding listesi", done["message"])

    def test_an_audit_rule_reads_what_kentos_measured(self) -> None:
        self.kentos.hello()
        # The facts KentOS's Rust measured on fixtures/audit-facts/v1/denetim.kcad, byte for byte.
        with open(FACTS, encoding="utf-8") as f:
            project = json.load(f)
        done = self.audit("overlaps", "deneme.logic:overlaps", {"layers": [], "cut": False, "project": project})
        self.assertTrue(done["ok"], done)
        self.assertEqual(done["result"]["findings"], [
            {"severity": "error", "message": "50 m² çakışma", "featureId": "0192f5a1-2590-7000-8000-000000000002"}])
        # A KentOS that does not measure them: the ability is missing, not the rule broken.
        done = self.audit("overlaps", "deneme.logic:overlaps", {"layers": [], "cut": False})
        self.assertFalse(done["ok"])
        self.assertTrue(done.get("unavailable"), done)
        self.assertIn("facts.project", done["message"])

    def test_a_drawing_tool_writes_the_shape_the_user_drew(self) -> None:
        # KentOS gives the drawn shape (GeoJSON) to the marked function with a command's
        # context; add_feature writes it to the layer through KentOS's commands (one undo step there).
        self.kentos.hello()
        ring = [[0, 0], [1.1, 0], [1.1, 2.2], [0, 2.2], [0, 0]]
        done, said = self.kentos.invoke(
            "place",
            "deneme.logic:place",
            kind="drawingTool",
            params={"shape": {"type": "Polygon", "coordinates": [ring]}},
        )
        self.assertTrue(done["ok"], done)
        self.assertIn("bir alan yazıldı", done["result"]["message"])
        self.assertIn("Shape(Polygon, 4 köşe)", "".join(m.get("text", "") for m in said))
        entities = json.loads(self.kentos.session.entities(None, None, None, None, None))["items"]
        self.assertEqual(len(entities), 1)
        made = entities[0]["entity"]
        self.assertEqual((made["kind"], made["attrs"]), ("polygon", {"durum": "BOS", "boyut": "1.1"}))
        self.assertEqual(len(made["pts"]), 4)

    def test_a_map_tool_is_not_run_as_a_command(self) -> None:
        self.kentos.hello()
        done, _ = self.kentos.invoke("place", "deneme.logic:place")
        self.assertTrue(done.get("refused"), done)

    def test_another_protocol_is_refused(self) -> None:
        refused = self.kentos.hello(protocol=99)
        self.assertEqual(refused["type"], "refused")
        self.assertIn("protokol", refused["message"])


class ReferenceExtensionTest(unittest.TestCase):
    """Mahal, the reference extension (fixtures/extensions/v1/mahal), run from its own folder as KentOS runs it."""

    def setUp(self) -> None:
        here = os.path.dirname(os.path.abspath(__file__))
        self.package = os.path.normpath(os.path.join(here, "..", "..", "fixtures", "extensions", "v1", "mahal"))
        self.pycache = tempfile.mkdtemp(prefix="kentos-ext-pyc-")
        self.kentos = Kentos(self.package, os.path.join(self.pycache, "imported.txt"), self.pycache)

    def tearDown(self) -> None:
        self.kentos.close()
        shutil.rmtree(self.pycache, ignore_errors=True)

    def test_its_search_lists_the_rooms_whose_number_or_status_has_the_query(self) -> None:
        # Real window, 14 November 2026: the panel's search read the record instead of its object and found no room.
        self.kentos.hello()
        done, _ = self.kentos.invoke("search", "mahal.logic:search", params={"query": "BOS"})
        self.assertTrue(done["ok"], done)
        self.assertIn("Mahal katmanlarını kur", done["result"]["message"], "no layer yet: said, not a traceback")
        doc = self.kentos.drawing
        cad.layers.edit(doc, operation="add", id="oda", name="Oda", geometry="area")
        ring = [(0.0, 0.0), (1.1, 0.0), (1.1, 2.2), (0.0, 2.2)]
        empty = cad.polygon.create(doc, layer_id="oda", pts=ring, attrs={"oda_no": "O-12", "durum": "BOS"})
        cad.polygon.create(doc, layer_id="oda", pts=[(x + 2, y) for x, y in ring],
                           attrs={"oda_no": "O-13", "durum": "DOLU"})
        for query in ("bos", "Boş"):
            done, _ = self.kentos.invoke("search", "mahal.logic:search", params={"query": query})
            self.assertTrue(done["ok"], done)
            result = done["result"]
            self.assertEqual(result["message"], "1 oda bulundu.", query)
            # The row's uid shows the room when clicked; its columns are the user's words.
            self.assertEqual(result["rows"], [{"uid": empty.uid, "Oda no": "O-12", "Kat no": "—", "Durum": "Boş"}])
        done, _ = self.kentos.invoke("search", "mahal.logic:search", params={"query": ""})
        self.assertEqual([r["Oda no"] for r in done["result"]["rows"]], ["O-12", "O-13"])
        # Nothing found is a report of no rows, not a message: the panel's table empties (it kept the rows before).
        done, _ = self.kentos.invoke("search", "mahal.logic:search", params={"query": "yok"})
        self.assertEqual((done["result"]["kind"], done["result"]["rows"]), ("report", []))


if __name__ == "__main__":
    unittest.main()
