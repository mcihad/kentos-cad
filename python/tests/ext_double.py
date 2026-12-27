"""KentOS's side of an extension's command, strict: a panel that knows its own components and refuses what KentOS
refuses (an unknown id, a choice that is not there, a list where a text belongs), and the command's context. An
extension's commands run on it without a window (test_mevzuat_denetimi.py)."""

from __future__ import annotations

import importlib
import json
from pathlib import Path
from typing import Any

from kentos import ext

LISTS = ("table", "tree", "card", "stats")
TEXTS = ("textField", "filePicker", "dateField", "timeField", "dateTimeField")


class Panel:
    """An open panel as the extension's file declares it: its values, its lists and the tab in front."""

    def __init__(self, folder: Path, id: str) -> None:
        body = json.loads((folder / "ui" / f"{id}.panel.json").read_text(encoding="utf-8"))["body"]
        self.id = id
        self.parts: dict[str, dict[str, Any]] = {part["id"]: dict(part) for part in body if "id" in part}
        self.values: dict[str, Any] = {id: part.get("value") for id, part in self.parts.items()}
        self.values.update({id: bool(part.get("value")) for id, part in self.parts.items() if part["type"] == "checkbox"})
        self.lists: dict[str, list[dict[str, Any]]] = {}
        self.said: list[tuple[str, str]] = []
        self.tab: str | None = None

    def _part(self, id: str, *kinds: str) -> dict[str, Any]:
        if id not in self.parts:
            raise ext.HostError("panel_component_unknown", f"{self.id} panelinde {id} yok.")
        part = self.parts[id]
        assert not kinds or part["type"] in kinds, f"{self.id}/{id}: {part['type']} is not one of {kinds}"
        return part

    def set(self, id: str, **changes: Any) -> bool:
        part = self._part(id)
        for name, value in changes.items():
            getattr(self, f"_{name}")(id, part, value)
        return True

    def _options(self, id: str, part: dict[str, Any], value: Any) -> None:
        self._part(id, "select", "multiSelect")
        options = [o if isinstance(o, dict) else {"value": o, "label": o} for o in value]
        assert options and all(o["value"] and o["label"] for o in options), f"{id}: {options}"
        part["options"] = options

    def _text(self, id: str, part: dict[str, Any], value: Any) -> None:
        self._part(id, "text")
        assert isinstance(value, str), id
        part["text"] = value

    def _image(self, id: str, part: dict[str, Any], value: Any) -> None:
        self._part(id, "image")
        assert value is None or Path(value).is_file(), f"{id}: {value}"
        part["image"] = value

    def _visible(self, id: str, part: dict[str, Any], value: Any) -> None:
        part["visible"] = bool(value)

    def _enabled(self, id: str, part: dict[str, Any], value: Any) -> None:
        self._part(id, "button", "numberField", *TEXTS)
        part["enabled"] = bool(value)

    def _value(self, id: str, part: dict[str, Any], value: Any) -> None:
        kind = part["type"]
        if kind == "select":
            assert value in [o["value"] for o in part["options"]], f"{id}: no choice {value!r}"
        elif kind == "numberField":
            assert value is None or isinstance(value, int | float), f"{id}: {value!r}"
        elif kind == "checkbox":
            assert isinstance(value, bool), f"{id}: {value!r}"
        elif kind in LISTS:
            assert value is None or value in [row.get("key") for row in self.lists.get(id, [])], f"{id}: no row {value!r}"
        else:
            assert kind in TEXTS and (value is None or isinstance(value, str)), f"{id}: {value!r}"
        self.values[id] = value

    def rows(self, id: str, rows: Any, columns: Any = None) -> bool:
        self._part(id, *LISTS)
        listed = [dict(row) for row in rows]
        json.dumps(listed)
        for box in (row["bbox"] for row in listed if "bbox" in row):
            assert len(box) == 4 and box[0] <= box[2] and box[1] <= box[3], f"{id}: {box}"
        self.lists[id], self.values[id] = listed, None
        return True

    def say(self, text: str, kind: str = "info") -> bool:
        self.said.append((kind, text))
        return True

    def show(self, id: str) -> bool:
        self.tab = self._part(id).get("tab")
        return True

    def focus(self, id: str) -> bool:
        return bool(self._part(id))

    def close(self) -> bool:
        return True


class Context:
    """A command's context: the drawing, the panel it was pressed on, what the person answers its questions with."""

    def __init__(self, host: Host, panel: Panel | None, params: dict[str, Any], answers: list[Any], given: dict[str, Any] | None) -> None:
        self.doc, self.data, self.panel, self.params, self.given = host.doc, host.data, panel, params, given
        self.package = host.folder
        self._host, self._answers = host, answers
        self.asked: list[tuple[str, Any]] = []
        #: The field each window was asked again for, and why; None where it was asked first.
        self.wrong: list[tuple[str, str] | None] = []
        self.opened: list[str] = []
        self.steps: list[str] = []

    @property
    def ai(self) -> Any:
        return self._host.agent

    def check(self) -> None:
        pass

    def is_stopped(self) -> bool:
        return False

    def progress(self, done: float, total: float | None = None, text: str | None = None) -> None:
        self.steps.append(text or "")

    def open_panel(self, id: str) -> Panel:
        return self._host.panel(id)

    def message(self, text: str, title: str | None = None, data: Any = None) -> ext.CommandResult:
        return ext.CommandResult(title=title, message=text, data=data)

    def cancelled(self) -> ext.CommandResult:
        return ext.CommandResult(cancelled=True)

    def dialog(self, title: str, body: list[dict[str, Any]], ok: str = "Tamam", cancel: str = "İptal", steps: bool = False, wrong: tuple[str, str] | None = None) -> Any:
        for part in body:
            assert part["type"] != "select" or part["value"] in [o["value"] for o in part["options"]], part
        assert wrong is None or wrong[0] in [part.get("id") for part in body], wrong
        self.asked.append((title, body))
        self.wrong.append(wrong)
        return self._answers.pop(0) if self._answers else None

    def confirm(self, text: str, title: str = "Onay", ok: str = "Evet", cancel: str = "Hayır") -> bool:
        self.asked.append((title, text))
        return bool(self._answers.pop(0)) if self._answers else False

    def open_file(self, path: Any) -> bool:
        assert Path(path).is_file(), path
        self.opened.append(str(path))
        return True


class NoAgent:
    """No AI agent is set in KentOS."""

    def info(self) -> Any:
        raise ext.NoAgent("noAgent", "Yapay zekâ ajanı ayarlı değil.")

    check = usage = info

    def ask(self, *args: Any, **kwargs: Any) -> Any:
        return self.info()

    each = ask


class Host:
    """KentOS with one drawing open and one extension: its commands are run as its buttons run them."""

    def __init__(self, folder: Path, doc: Any, data: Path, agent: Any = None) -> None:
        self.folder, self.doc, self.data, self.agent = folder, doc, data, agent or NoAgent()
        commands = json.loads((folder / "manifest.json").read_text(encoding="utf-8"))["entrypoints"]["commands"]
        self.handlers = {command["id"]: command["handler"] for command in commands}
        self.forms = {command["id"]: (command.get("panel"), command.get("inputs")) for command in commands}
        self.panels: dict[str, Panel] = {}
        self.context: Context | None = None

    def panel(self, id: str) -> Panel:
        return self.panels.setdefault(id, Panel(self.folder, id))

    def run(self, command: str, on: str | None = None, answers: tuple[Any, ...] = (), **params: Any) -> ext.CommandResult:
        """A ribbon button's command, with the values of the panel it reads when that is open; or one of the panel ``on``,
        ``params`` typed and chosen in it before the press."""
        form, _ = self.forms[command]
        panel = self.panel(on) if on else self.panels.get(form)
        if on and panel:
            panel.values.update(params)
        return self._run(command, panel, {**(panel.values if panel else {}), **params}, list(answers), None)

    def ask(self, command: str, **given: Any) -> ext.CommandResult:
        """The command run by an agent: what it gives is written in the panel the command reads, which is opened for it."""
        form, inputs = self.forms[command]
        assert set(given) <= set(inputs or given), f"{command} takes {inputs}"
        panel = self.panel(form) if form else None
        assert panel is not None or not given, f"{command} takes nothing"
        for id, value in given.items():
            panel.set(id, value=value)  # type: ignore[union-attr]
        return self._run(command, panel, dict(panel.values) if panel else {}, [], given)

    def _run(self, command: str, panel: Panel | None, params: dict[str, Any], answers: list[Any], given: dict[str, Any] | None) -> ext.CommandResult:
        module, name = self.handlers[command].split(":")
        self.context = Context(self, panel, params, answers, given)
        return getattr(importlib.import_module(module), name)(self.context)
