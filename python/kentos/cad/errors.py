"""The errors and warnings of ``kentos.cad`` (docs/adr/0131).

Two families, as the answers come:

- :class:`CommandError`: a command's own refusal, its ``CommandResult``
  (``failed``, ``needs_input``, ``conflict``, ``cancelled``). Nothing was
  written. ``code`` is the catalog's stable code (``layer_locked``), ``path``
  the input field it is about (``pts[2].y``).
- :class:`HostError`: the host could not do what it was asked: an unknown
  command, input that is not the command's type, a file that cannot be read
  or written.

Every one is a :class:`KentosError` with a stable ``code`` for programs and a
Turkish ``message`` for people. Programs branch on the code, never on the
message.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any, ClassVar


class KentosError(Exception):
    """Every error ``kentos.cad`` raises."""

    def __init__(self, code: str, message: str) -> None:
        super().__init__(code, message)
        self.code = code
        self.message = message

    def __str__(self) -> str:
        return f"{self.message} ({self.code})"


# ---------------------------------------------------------------- a command's refusal


@dataclass(frozen=True)
class BondInTheWay:
    """An architectural bond in the way of a write (``constraint_conflict``, docs/adr/0780 §1).

    ``parts`` are the wall lines and jambs it names as the wire gives them
    (``{"uid": …, "element": {"kind": "wall", "edge": 0, "line": "leftFace"}}``),
    ``kept`` the value it keeps and ``measured`` the clear distance the write
    leaves before the bonds follow (metres; ``None`` for a bond without a
    value), ``frees`` whether taking it away alone lets the write through:
    ``cad.constraints.edit(doc, edit=ConstraintEditRemove(ids=[bond.id]))``.
    When none does alone, ``frees_with`` names the other bonds (their ids) of
    the smallest set whose taking away together does (docs/adr/0790 §2):
    ``ConstraintEditRemove(ids=[bond.id, *bond.frees_with])``.
    """

    id: str
    label: str
    parts: tuple[dict[str, Any], ...]
    frees: bool
    parameter: str | None = None
    kept: float | None = None
    measured: float | None = None
    frees_with: tuple[str, ...] = ()

    @classmethod
    def from_json(cls, raw: dict[str, Any]) -> BondInTheWay:
        return cls(
            id=str(raw["id"]),
            label=str(raw.get("label", "")),
            parts=tuple(raw.get("parts") or ()),
            frees=bool(raw.get("frees", False)),
            parameter=raw.get("parameter"),
            kept=raw.get("kept"),
            measured=raw.get("measured"),
            frees_with=tuple(str(i) for i in raw.get("freesWith") or ()),
        )

    def to_json(self) -> dict[str, Any]:
        """The wire's form: the fields without a value left out."""
        out: dict[str, Any] = {"id": self.id, "label": self.label}
        if self.parameter is not None:
            out["parameter"] = self.parameter
        out["parts"] = list(self.parts)
        if self.kept is not None:
            out["kept"] = self.kept
        if self.measured is not None:
            out["measured"] = self.measured
        out["frees"] = self.frees
        if self.frees_with:
            out["freesWith"] = list(self.frees_with)
        return out


class CommandError(KentosError):
    """A command refused; nothing was written."""

    status: ClassVar[str] = ""

    def __init__(
        self,
        command: str,
        code: str,
        message: str,
        path: str | None = None,
        revision: str | None = None,
        uids: tuple[str, ...] = (),
        retryable: bool = False,
        bonds: tuple[BondInTheWay, ...] = (),
    ) -> None:
        super().__init__(code, message)
        self.command = command
        self.path = path
        self.revision = revision
        self.uids = uids
        """The objects it is about, by persistent id (docs/adr/0253 §7)."""
        self.retryable = retryable
        """Whether calling again may succeed: a conflict's (prepare the input again, or send it again)."""
        self.bonds = bonds
        """A ``constraint_conflict``'s architectural bonds in the way (docs/adr/0780 §1); empty otherwise."""

    def __str__(self) -> str:
        where = f", {self.path}" if self.path else ""
        return f"{self.command}: {self.message} ({self.code}{where})"


class CommandFailed(CommandError):
    """Refused: ``message`` says why and how to fix it."""

    status = "failed"


class NeedsInput(CommandError):
    """Something only the user can give is missing; ``path`` names it."""

    status = "needs_input"


class RevisionConflict(CommandError):
    """The drawing is no longer as the input was prepared for: its
    ``expected_revision`` (``revision_conflict``), an expected stamp
    (``stale_state``, ``uids`` names the objects), the plan the write had to
    equal (``plan_changed``), or a job's document (``document_changed``).
    ``revision`` is where it is now; ``retryable`` is true. Plan again from
    the drawing as it is."""

    status = "conflict"


class CommandCancelled(CommandError):
    """Cancelled; nothing was written."""

    status = "cancelled"


# ---------------------------------------------------------------- the host


class HostError(KentosError):
    """The host could not do what it was asked."""


class InvalidInput(HostError):
    """Input that is not the command's type, or a value JSON cannot carry
    (``invalid_input``, ``not_finite``)."""


class UnknownObject(HostError):
    """No object, or layer, with that id in this drawing (``unknown_object``)."""


class FileError(HostError):
    """A file that cannot be read or written (``file_unreadable``,
    ``file_unwritable``), an old v1 file a save would write over
    (``legacy_file``), another program's drawing it would write over
    (``source_overwrite``), a path of a kind that is not written
    (``invalid_file_path``), a save with nowhere to go (``no_path``)."""


class NotRunHere(HostError):
    """Not done here: an unknown command (``unknown_command``) or another
    version of one (``unknown_version``); in the
    desktop's console what the desktop does itself (``not_in_console``: undo,
    save), no drawing open (``no_document``); outside it, the desktop's
    drawing (``no_desktop``)."""


class Busy(HostError):
    """The drawing is in a state that refuses it: an open group (``busy``)."""


class UnknownSystem(HostError):
    """A coordinate system the registry does not know (``unknown_system``)."""


_HOST: dict[str, type[HostError]] = {
    "invalid_input": InvalidInput,
    "not_finite": InvalidInput,
    "unknown_object": UnknownObject,
    "file_unreadable": FileError,
    "file_unwritable": FileError,
    "legacy_file": FileError,
    "no_path": FileError,
    "source_overwrite": FileError,
    "invalid_file_path": FileError,
    "not_in_console": NotRunHere,
    "no_desktop": NotRunHere,
    "no_document": NotRunHere,
    "unknown_command": NotRunHere,
    "unknown_version": NotRunHere,
    "busy": Busy,
    "unknown_system": UnknownSystem,
}


def host_error(code: str, message: str) -> HostError:
    """The typed error of a host code (``HostError`` for a code it does not know)."""
    return _HOST.get(code, HostError)(code, message)


class DecodeError(KentosError):
    """An answer that is not of the type it should be: a native module newer
    than this package (``decode``). Update the package."""


# ---------------------------------------------------------------- warnings


class CommandWarning(UserWarning):
    """What a command that completed wants its caller to know (a hidden
    layer). It goes to :mod:`warnings`; ``code`` is the catalog's."""

    def __init__(self, command: str, code: str, message: str) -> None:
        super().__init__(f"{command}: {message} ({code})")
        self.command = command
        self.code = code
        self.message = message


# Named where they are used: `kentos.cad.CommandFailed` in a traceback.
for _error in (
    KentosError, CommandError, CommandFailed, NeedsInput, RevisionConflict, CommandCancelled,
    HostError, InvalidInput, UnknownObject, FileError, NotRunHere, Busy, UnknownSystem,
    DecodeError, CommandWarning,
):
    _error.__module__ = "kentos.cad"

__all__ = [
    "BondInTheWay",
    "Busy",
    "CommandCancelled",
    "CommandError",
    "CommandFailed",
    "CommandWarning",
    "DecodeError",
    "FileError",
    "HostError",
    "InvalidInput",
    "KentosError",
    "NeedsInput",
    "NotRunHere",
    "RevisionConflict",
    "UnknownObject",
    "UnknownSystem",
]
