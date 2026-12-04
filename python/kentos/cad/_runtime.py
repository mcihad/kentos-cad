"""The hand-written core under the generated types and wrappers
(docs/adr/0131): the unset marker, the codecs' helpers, the bases of the
command wrappers and their answers.
"""

from __future__ import annotations

import json
import warnings
from collections.abc import Callable, Mapping
from dataclasses import dataclass
from enum import Enum
from typing import TYPE_CHECKING, Any, ClassVar, Final, Generic, TypeVar

from .errors import (
    BondInTheWay,
    CommandCancelled,
    CommandError,
    CommandFailed,
    CommandWarning,
    DecodeError,
    InvalidInput,
    NeedsInput,
    RevisionConflict,
)

if TYPE_CHECKING:
    from .connection import ProjectRef, TenantRef
    from .document import Document


class Unset(Enum):
    """The value of an optional field that is left out (:data:`UNSET`): it is
    not sent, and the command treats it as absent. ``None`` sends null.
    A one-member enum, so a type checker narrows ``x is not UNSET``."""

    UNSET = "UNSET"

    def __repr__(self) -> str:
        return "UNSET"

    def __bool__(self) -> bool:
        return False


UNSET: Final = Unset.UNSET
"""An optional field left out."""


class _StrEnum(str, Enum):
    """A catalog enum: its members are its names on the wire, and print as
    them (``str(ProjectRole.OWNER) == "owner"``), as 3.11's StrEnum does."""

    def __str__(self) -> str:
        return str(self.value)


class _Model:
    """A catalog type: its JSON with ``to_json()``, read with ``from_json()``."""

    __slots__ = ()

    def to_json(self) -> dict[str, Any]:
        raise NotImplementedError

    @classmethod
    def from_json(cls, data: Mapping[str, Any]) -> Any:
        raise NotImplementedError


class _Union(_Model):
    """A tagged union: the base of its variants; ``TAG`` names the field the
    wire tells them apart by, ``TAG_VALUE`` is each variant's."""

    __slots__ = ()
    TAG: ClassVar[str]
    TAG_VALUE: ClassVar[str]


def _enum_out(value: Any) -> Any:
    return value.value if isinstance(value, Enum) else value


def _enum_in(cls: type[Enum], value: Any) -> Any:
    # A name this package does not know (a newer server) stays the plain text.
    try:
        return cls(value)
    except ValueError:
        return value


def _vec2_out(value: Any) -> dict[str, float]:
    if hasattr(value, "x") and hasattr(value, "y"):
        return {"x": float(value.x), "y": float(value.y)}
    x, y = value
    return {"x": float(x), "y": float(y)}


def _coord_out(value: Any) -> dict[str, Any]:
    """A point with its Z as the contract writes it (docs/adr/9407 decision 16): a ``Coord``, a ``Vec2``, anything with
    ``x`` and ``y`` (and ``z``), a pair ``(x, y)`` or a triple ``(x, y, z)``; a ``z`` of ``None`` is written null (a point
    without one in a list with Zs), a ``z`` left out or ``UNSET`` is not written."""
    if hasattr(value, "x") and hasattr(value, "y"):
        out: dict[str, Any] = {"x": float(value.x), "y": float(value.y)}
        z = getattr(value, "z", UNSET)
    else:
        parts = list(value)
        if len(parts) not in (2, 3):
            raise ValueError(f"Bir nokta (x, y) ya da (x, y, z) olmalı; {len(parts)} sayı verildi.")
        out = {"x": float(parts[0]), "y": float(parts[1])}
        z = parts[2] if len(parts) == 3 else UNSET
    if z is not UNSET:
        out["z"] = None if z is None else float(z)
    return out


# ---------------------------------------------------------------- old Zs

_TWICE: Final = (
    "Bir noktanın kotu iki kez verildi: noktanın z'si ile eski alan (zs, za, zb ya da noktanın ayrı z'si) birlikte. "
    "Kotu yalnız noktaların z'siyle verin."
)

# The contract's ``FIT_ZS_ALONE`` (docs/adr/9407 decision 18), word for word.
_FIT_ZS_ALONE: Final = (
    "Eğrinin uydurma noktası (fit) yok ama uydurma noktalarının kotları (fitZs) verildi. "
    "fitZs'i kaldırın ya da noktalarını fit ile verin."
)


def _has_z(points: Any) -> bool:
    return isinstance(points, list) and any(isinstance(p, Mapping) and "z" in p for p in points)


def _with_z(point: Any, z: Any) -> Any:
    return {**point, "z": z} if isinstance(point, Mapping) else point


def _maps(v: Any) -> list[Mapping[str, Any]]:
    return [m for m in v if isinstance(m, Mapping)] if isinstance(v, list) else []


def _counted(zs: Any, points: Any) -> None:
    """An old ``zs`` of an edit's geometry one per vertex, else refused in the command's words: points cannot hold
    another count, and leaving it out would write the object in plan without saying so (the command refuses it,
    ``invalid_elevations``; an object of the drawing is in plan then, docs/adr/9407 decision 6)."""
    vertices = len(points) if isinstance(points, list) else 0
    if isinstance(zs, list) and len(zs) != vertices:
        raise DecodeError(
            "decode",
            f"Kotların sayısı köşelerin sayısıyla aynı olmalı; {vertices} köşeye {len(zs)} kot verildi. Her köşeye "
            "bir kot verin; kotsuz köşeye null.",
        )


def _beside(data: Mapping[str, Any], points: str, key: str) -> Mapping[str, Any]:
    """``data`` with the Zs beside its places (``key``) in its points (``points``): one per point, else left out (they
    are no path's, docs/adr/9407 decision 6); a Z given both ways is refused."""
    if data.get(key) is None:
        return {k: v for k, v in data.items() if k != key} if key in data else data
    out = dict(data)
    zs = out.pop(key)
    places = out.get(points)
    if _has_z(places):
        raise DecodeError("decode", _TWICE)
    if isinstance(places, list) and isinstance(zs, list) and len(zs) == len(places):
        out[points] = [_with_z(p, z) for p, z in zip(places, zs)]
    return out


def _old_zs(data: Mapping[str, Any], shape: str) -> Mapping[str, Any]:
    """``data`` with the old fields beside its places in its points' ``z``, as the contract reads them
    (docs/adr/9407 decisions 16 and 18): a path's ``zs`` (``path``), a line's or a dimension's ``za`` and ``zb``
    (``ends``), a geometry's line's two ``zs`` (``line``), a point's ``z`` with a multi-point's other points'
    (``point``), a multi-point's point's own (``part``), a spline's ``zs`` (``spline``), a NURBS curve's control
    points' ``zs`` and fit points' ``fitZs`` (``curve``; ``fitZs`` without ``fit`` is refused). They are read and
    turned, never written; a Z given both ways is refused. Zs that are not one per vertex are no path's (decision 6):
    an object's are left out, an edit's geometry's (``geometry``, a path with its parts and holes, ``line``,
    ``spline_geometry`` and ``curve_geometry``) refused, as the command refuses them."""
    if not isinstance(data, Mapping):
        return data
    if shape in ("curve", "curve_geometry"):
        if data.get("fitZs") is not None and data.get("fit") is None:
            raise DecodeError("decode", _FIT_ZS_ALONE)
        if shape == "curve_geometry":
            _counted(data.get("zs"), data.get("ctrl"))
            _counted(data.get("fitZs"), data.get("fit"))
        return _beside(_beside(data, "ctrl", "zs"), "fit", "fitZs")
    if shape == "spline_geometry":
        _counted(data.get("zs"), data.get("pts"))
    if shape in ("spline", "spline_geometry"):
        return _beside(data, "pts", "zs")
    if shape == "geometry":
        # Its parts and holes are read as an object's are: their counts are checked here, before.
        _counted(data.get("zs"), data.get("pts"))
        for p in _maps(data.get("parts")):
            _counted(p.get("zs"), p.get("pts"))
            for h in _maps(p.get("holes")):
                _counted(h.get("zs"), h.get("pts"))
        for h in _maps(data.get("holes")):
            _counted(h.get("zs"), h.get("pts"))
        shape = "path"
    if shape == "path":
        return _beside(data, "pts", "zs")
    if shape == "line":
        if data.get("zs") is None:
            return {k: v for k, v in data.items() if k != "zs"} if "zs" in data else data
        out = dict(data)
        zs = out.pop("zs")
        if _has_z([out.get("a"), out.get("b")]):
            raise DecodeError("decode", _TWICE)
        if isinstance(zs, list):
            _counted(zs, [out.get("a"), out.get("b")])
            out["a"], out["b"] = _with_z(out.get("a"), zs[0]), _with_z(out.get("b"), zs[1])
        return out
    if shape == "ends":
        if "za" not in data and "zb" not in data:
            return data
        out = dict(data)
        za, zb = out.pop("za", None), out.pop("zb", None)
        if za is None and zb is None:
            return out
        if _has_z([out.get("a"), out.get("b")]):
            raise DecodeError("decode", _TWICE)
        out["a"], out["b"] = _with_z(out.get("a"), za), _with_z(out.get("b"), zb)
        return out
    if shape == "part":
        if "z" not in data:
            return data
        out = dict(data)
        z = out.pop("z")
        if z is None:
            return out
        if _has_z([out.get("p")]):
            raise DecodeError("decode", _TWICE)
        out["p"] = _with_z(out.get("p"), z)
        return out
    # A point's place and a multi-point's other points, one list.
    parts = data.get("parts")
    parts = [dict(q) if isinstance(q, Mapping) else q for q in parts] if isinstance(parts, list) else None
    if "z" not in data and not any(isinstance(q, dict) and "z" in q for q in parts or []):
        return data
    out = dict(data)
    zs = [out.pop("z", None)] + [q.pop("z", None) if isinstance(q, dict) else None for q in parts or []]
    if parts is not None:
        out["parts"] = parts
    if all(z is None for z in zs):
        return out
    if _has_z([out.get("p")] + [q.get("p") for q in parts or [] if isinstance(q, dict)]):
        raise DecodeError("decode", _TWICE)
    out["p"] = _with_z(out.get("p"), zs[0])
    for q, z in zip(parts or [], zs[1:]):
        if isinstance(q, dict):
            q["p"] = _with_z(q.get("p"), z)
    return out


_U = TypeVar("_U")


def _variant(table: Mapping[str, type[_U]], union: str, tag: str, data: Mapping[str, Any]) -> type[_U]:
    # Not a map at all (a bare text where the union's object should be) is no variant either, said the same way.
    try:
        return table[data[tag]]
    except (KeyError, TypeError):
        name = data.get(tag) if isinstance(data, Mapping) else data
        raise DecodeError(
            "decode",
            f"{union}: “{name!s}” bilinen bir {tag} değil. Paket sunucudan eski olabilir; güncelleyin.",
        ) from None


def _opt(value: Any, convert: Callable[[Any], Any]) -> Any:
    return value if value is UNSET or value is None else convert(value)


def dumps(value: Any) -> str:
    """JSON text as the host reads it; NaN and infinity cannot cross."""
    try:
        return json.dumps(value, ensure_ascii=False, allow_nan=False, separators=(",", ":"))
    except ValueError:
        raise InvalidInput(
            "not_finite",
            "Girdide NaN ya da sonsuz bir sayı var; JSON bunları taşımaz. Değerleri denetleyin.",
        ) from None


def decode(cls: type[Any], data: Any, where: str) -> Any:
    """``cls.from_json(data)``, a mismatch reported as :class:`DecodeError`."""
    try:
        return cls.from_json(data)
    except DecodeError:
        raise
    except (KeyError, TypeError, ValueError, AttributeError) as e:
        raise DecodeError(
            "decode",
            f"{where}: yanıt {cls.__name__} olarak okunamadı ({type(e).__name__}: {e}). "
            "Paket sunucudan ya da yerel modülden eski olabilir; güncelleyin.",
        ) from e


# ---------------------------------------------------------------- answers


@dataclass(frozen=True, slots=True)
class CommandNote:
    """A warning of a command that completed: ``code`` for programs,
    ``message`` for people."""

    code: str
    message: str
    path: str | None = None
    """The input field it is about (``layerId``), when one is."""


O = TypeVar("O")
I = TypeVar("I", bound=_Model)  # noqa: E741
P = TypeVar("P")

_ERRORS: dict[str, type[CommandError]] = {
    "failed": CommandFailed,
    "needs_input": NeedsInput,
    "conflict": RevisionConflict,
}


@dataclass(frozen=True, slots=True)
class Outcome(Generic[O]):
    """A command's whole answer (its ``CommandResult``), when the caller
    wants it rather than a raised refusal (``wrapper.run``); by the protocol
    (``wrapper.answer``, ``Document.call``, docs/adr/0253) with what it
    touched, the plan's id and its journal row."""

    command: str
    status: str
    """``completed``, ``queued``, ``needs_input``, ``conflict``, ``cancelled`` or ``failed``."""
    output: O | None = None
    warnings: tuple[CommandNote, ...] = ()
    error: CommandError | None = None
    job_id: str | None = None
    summary: Any = None
    """What a plan or a write touched (:class:`kentos.cad.protocol.Summary`); by the protocol only."""
    plan_id: str | None = None
    """A plan's id: given as ``expected=Expected(plan=…)``, the write must equal it."""
    replayed: bool = False
    """The request was executed before: this is its answer then, nothing was applied now."""
    undone: bool = False
    """The request's write was undone since (only with ``replayed``)."""
    call: int | None = None
    """The journal's row of the write."""

    @property
    def ok(self) -> bool:
        return self.status == "completed"

    def unwrap(self) -> O:
        """The output; the refusal raised."""
        if self.error is not None:
            raise self.error
        return self.output  # type: ignore[return-value]


def outcome(command: str, answer: Mapping[str, Any], output_type: type[Any] | None) -> Outcome[Any]:
    status = answer.get("status")
    if status == "completed":
        notes = tuple(CommandNote(w["code"], w["message"], w.get("path")) for w in answer.get("warnings") or [])
        raw = answer.get("output")
        output = None if output_type is None or raw is None else decode(output_type, raw, command)
        return Outcome(command, status, output, notes)
    if status == "queued":
        return Outcome(command, status, job_id=answer.get("jobId"))
    if status == "cancelled":
        return Outcome(
            command,
            status,
            error=CommandCancelled(command, "cancelled", "Komut iptal edildi; hiçbir şey yazılmadı."),
        )
    cls = _ERRORS.get(str(status))
    if cls is None:
        raise DecodeError("decode", f"{command}: bilinmeyen sonuç durumu “{status}”.")
    e = answer.get("error") or {}
    return Outcome(
        command,
        str(status),
        error=cls(
            command,
            e.get("code", "unknown"),
            e.get("message", ""),
            e.get("path"),
            e.get("revision"),
            tuple(e.get("uids") or ()),
            bool(e.get("retryable", False)),
            tuple(BondInTheWay.from_json(b) for b in e.get("bonds") or ()),
        ),
    )


def call_outcome(command: str, answer: Mapping[str, Any], output_type: type[Any] | None) -> Outcome[Any]:
    """The protocol's answer (``CallAnswer``, docs/adr/0253): the command's
    result with its summary, plan id, replay and journal row."""
    from .protocol import Summary  # noqa: PLC0415 - the protocol's types read the runtime's

    base = outcome(command, answer, output_type)
    raw = answer.get("summary")
    return Outcome(
        base.command,
        base.status,
        base.output,
        base.warnings,
        base.error,
        base.job_id,
        summary=None if raw is None else Summary.from_json(raw),
        plan_id=answer.get("planId"),
        replayed=bool(answer.get("replayed", False)),
        undone=bool(answer.get("undone", False)),
        call=answer.get("call"),
    )


def _warn(result: Outcome[Any]) -> None:
    # user code → the wrapper's call → execute_input → _warn → warn
    for n in result.warnings:
        warnings.warn(CommandWarning(result.command, n.code, n.message), stacklevel=4)


# ---------------------------------------------------------------- the wrappers' bases


class LocalCommand(Generic[I, O, P]):
    """A command of a drawing (``cad.*``), run here by the desktop's own
    handler: the call writes one undo step, ``plan`` shows what it would
    write, ``validate`` checks; ``run`` gives the whole answer."""

    __slots__ = ()
    id: ClassVar[str]
    version: ClassVar[int]
    title: ClassVar[str]
    scope: ClassVar[str]
    input_type: ClassVar[type[Any]]
    output_type: ClassVar[type[Any]]
    plan_type: ClassVar[type[Any]]

    def run(
        self,
        doc: Document,
        input: I,
        /,
        *,
        op: str = "execute",
        request_id: str | None = None,
        expected: Any = None,
    ) -> Outcome[Any]:
        """Runs ``op`` (``execute``, ``plan`` or ``validate``) with a built
        input; a refusal is in the answer, not raised. With ``request_id``
        or ``expected`` (:class:`kentos.cad.protocol.Expected`) the call goes
        by the protocol (docs/adr/0253) and the answer carries its summary."""
        if not isinstance(input, self.input_type):
            raise TypeError(f"{self.id} girdisi {self.input_type.__name__} olmalı, {type(input).__name__} değil.")
        types = {"execute": self.output_type, "plan": self.plan_type, "validate": None}
        if op not in types:
            raise ValueError(f"“{op}” bir çağrı biçimi değil: execute, plan ya da validate.")
        if request_id is not None or expected is not None:
            return self.answer_input(doc, input, op=op, request_id=request_id, expected=expected)
        answer = doc._command(self.id, self.version, op, input.to_json())
        return outcome(self.id, answer, types[op])

    def answer_input(
        self,
        doc: Document,
        input: I,
        /,
        *,
        op: str = "execute",
        request_id: str | None = None,
        expected: Any = None,
    ) -> Outcome[Any]:
        """``op`` by the protocol (docs/adr/0253): the answer with what it
        touched (``summary``), the plan's id (``plan_id``), whether the
        request was answered before (``replayed``), its journal row (``call``)."""
        types = {"execute": self.output_type, "plan": self.plan_type, "validate": None}
        answer = doc._call(self.id, self.version, op, input.to_json(), request_id, expected)
        return call_outcome(self.id, answer, types[op])

    def execute_input(self, doc: Document, input: I, /, *, request_id: str | None = None, expected: Any = None) -> O:
        result = self.run(doc, input, request_id=request_id, expected=expected)
        _warn(result)
        return result.unwrap()  # type: ignore[no-any-return]

    def plan_input(self, doc: Document, input: I, /) -> P:
        result = self.run(doc, input, op="plan")
        return result.unwrap()  # type: ignore[no-any-return]

    def validate_input(self, doc: Document, input: I, /) -> list[CommandNote]:
        result = self.run(doc, input, op="validate")
        if result.error is not None:
            raise result.error
        return list(result.warnings)

    def __repr__(self) -> str:
        return f"<kentos.cad {self.id} v{self.version}: {self.title}>"


class ServerCommand(Generic[I, O]):
    """A command the KentOS server runs (``project.*``), through a
    :class:`kentos.cad.Connection`; the server checks the account's rights."""

    __slots__ = ()
    id: ClassVar[str]
    version: ClassVar[int]
    title: ClassVar[str]
    scope: ClassVar[str]
    input_type: ClassVar[type[Any]]
    output_type: ClassVar[type[Any]]

    def execute_input(
        self,
        target: ProjectRef | TenantRef,
        input: I,
        /,
        *,
        expected_versions: Mapping[str, str] | None = None,
        idempotency_key: str | None = None,
    ) -> O:
        if not isinstance(input, self.input_type):
            raise TypeError(f"{self.id} girdisi {self.input_type.__name__} olmalı, {type(input).__name__} değil.")
        payload = input.to_json()
        version = self.version
        # This additive metadata field cannot safely cross a v1 server. Keep
        # legacy requests on v1; [] is an explicit clear and still requires v2.
        if self.id == "project.changes":
            project = payload.get("project")
            if isinstance(project, Mapping) and "dimensionSets" in project:
                version = 2
        data = target._command(self.id, version, payload, expected_versions, idempotency_key)
        return decode(self.output_type, data, self.id)  # type: ignore[no-any-return]

    def __repr__(self) -> str:
        return f"<kentos.cad {self.id} v{self.version}: {self.title} (sunucu)>"
