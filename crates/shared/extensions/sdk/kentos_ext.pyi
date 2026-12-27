# kentos.ext: what an extension's Python uses (`from kentos import ext`). Generated from python/kentos/ext.py by
# `KENTOS_WRITE_SDK=1 cargo test -p kentos-extensions --lib -- sdk_pack`; do not edit.
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Callable, Iterable, Iterator, Literal, Mapping, Sequence, TypeVar

F = TypeVar("F", bound=Callable[..., Any])
T = TypeVar("T")
R = TypeVar("R")
FieldKind = Literal["text", "number", "integer", "flag", "choice", "texts", "rows"]


class TryAgain(Exception):
    """Raised by a tool's function: what is wrong with the call and what to do, for the model to read and mend."""


class AgentFailed(Exception):
    """The agent could not be asked, or did not answer: ``kind`` (``auth``, ``rateLimit``, ``overloaded``, ``network``, ``stream``, ``badRequest``, ``budget``, ``refused``, ``valuesWithheld``, ``contextCut``) and the words for the user."""
    kind: Any


class NoAgent(AgentFailed):
    """The user set no AI agent up, or its key is missing: the message says where to."""


@dataclass(frozen=True)
class Field:
    """A tool's input: its kind (``text``, ``number``, ``integer``, ``flag``: yes or no, ``choice``: one of ``options``, ``texts``: a list of texts, ``rows``: a list of objects of ``fields``), what it is, whether it is needed."""
    kind: FieldKind
    about: str
    required: bool = True
    options: Sequence[str] = ()
    unit: str | None = None
    fields: Mapping[str, Field] | None = None
    also: Mapping[str, str] | None = None
    def schema(self) -> dict[str, Any]:
        """Its JSON Schema."""


class Tool:
    """A tool the model may call: ``name`` (small letters, digits, ``_``), ``about`` (when to use it and what it gives, in a sentence or two), ``run`` (called with the fields the model gave, by name; returns what JSON can hold) and its inputs, each a :class:`Field` given by name."""
    name: Any
    about: Any
    run: Any
    fields: dict[str, Field]
    def spec(self) -> dict[str, Any]:
        """As KentOS offers it to the model."""
    def example(self) -> dict[str, Any]:
        """A call's input in the right form, with its needed fields."""
    def read(self, raw: Any) -> dict[str, Any]:
        """What the model wrote as the function's inputs; :class:`TryAgain` when it cannot be read, with the right form."""


@dataclass
class AgentCall:
    """A tool the model called: its input as read, what it was given back, whether that was an answer or a refusal."""
    name: str
    input: dict[str, Any]
    result: Any
    ok: bool = True
    seconds: float = 0.0


@dataclass
class AgentUsage:
    """The tokens spent: sent, of them found in the provider's cache, written by the model."""
    input: int = 0
    cached: int = 0
    output: int = 0
    @property
    def total(self) -> int:
        """Sent and written."""


@dataclass
class AgentReply:
    """What a question came to: ``value`` (what ``finish`` returned; None when the model did not get there, ``why`` saying it), the model's last ``text``, every tool ``calls`` in order, the tokens."""
    value: Any = None
    why: str | None = None
    text: str = ""
    calls: list[AgentCall] = field(default_factory=list)
    usage: AgentUsage = field(default_factory=AgentUsage)


@dataclass(frozen=True)
class AgentInfo:
    """The agent that answers: the name the user gave it, its provider and model, whether it runs on this computer (``local``) or in the office's own network (``near``: what it is sent does not leave the office)."""
    name: str
    provider: str
    model: str
    local: bool = False
    near: bool = False


@dataclass(frozen=True)
class AgentCheck:
    """What trying the agent showed (:meth:`Agent.check`): whether it can do an extension's work (``ok``), said for the user (``words``), whether it calls tools itself or writes them in words, and the seconds an answer took."""
    ok: bool
    words: str
    calls_tools: bool = True
    seconds: float = 0.0


class Agent:
    """The user's AI agent, as an extension asks it (``ctx.ai``)."""
    #: What every question asked so far spent.
    usage: Any
    def info(self) -> AgentInfo:
        """The agent that would answer; :class:`NoAgent` when the user set none up."""
    def check(self, reads: int = 24_000) -> AgentCheck:
        """Tries the agent once, as a long work will use it: a text of ``reads`` characters with a number at its very beginning, to be given back by calling a tool."""
    def ask(self, task: str, *, system: str = "", tools: Sequence[Tool] = (), finish: Tool | None = None, max_calls: int = 12, max_refusals: int = 3, watch: Callable[[AgentCall], None] | None = None) -> AgentReply:
        """Puts ``task`` to the agent and lets it call ``tools`` until it calls ``finish`` (or, without one, answers in words: ``reply.text``)."""
    def each(self, items: Iterable[T], work: Callable[[T], R], *, at_once: int | None = None) -> Iterator[tuple[T, R]]:
        """Runs ``work`` (which asks the agent) on every item, several at a time, and gives each with its answer as they come."""


def command(local: str) -> Callable[[F], F]:
    """A command (``entrypoints.commands``): a button, a menu item, a context menu entry."""


def audit(local: str) -> Callable[[F], F]:
    """An audit rule (``entrypoints.audits``)."""


def drawing_tool(local: str) -> Callable[[F], F]:
    """A drawing tool (``entrypoints.drawingTools``)."""


def marked(fn: Any) -> tuple[str, str] | None:
    """The kind and local id a function is marked with; none when it is not."""


class Stopped(Exception):
    """The user stopped the run (Durdur)."""


class NotAvailable(Exception):
    """What this KentOS cannot do (yet, or in this runtime): the run ends, what it wrote is taken back, and KentOS says the ability is missing instead of reporting the extension's code as failed."""


@dataclass
class CommandResult:
    """What a command says when it ends: a line, and rows to show (a report)."""
    title: str | None = None
    message: str | None = None
    rows: list[dict[str, Any]] | None = None
    cancelled: bool = False
    data: Any = None


class PanelSession:
    """One of the extension's panels, changed as the run goes: ``ctx.panel`` (the panel whose button or changed input started the run; None when it did not start from a panel) or what :meth:`CommandContext.open_panel` gives."""
    #: The panel's id in the manifest (``entrypoints.panels[].id``).
    id: str
    def set(self, id: str, *, value: Any = ..., options: Iterable[Any] | None = None, enabled: bool | None = None, visible: bool | None = None, text: str | None = None, image: Any = ...) -> bool:
        """Changes component ``id``: ``value`` (a field's text or number, a date as ``datetime.date`` or ISO text, a choice's value, a multiple choice's values, a check's True or False, a layer picker's layer id, a feature picker's persistent ids, the ``key`` of the row to choose in a table, a tree, cards or figures; None empties it), ``options`` (a choice's or a multiple choice's: values, or dicts with ``va…"""
    def rows(self, id: str, rows: Iterable[dict[str, Any]], columns: Sequence[str] | None = None) -> bool:
        """Puts ``rows`` (each a dict of column → value) in table, tree, cards, figures or chart ``id`` now, as a command's report would at its end; ``columns`` in their order, else in the order the rows first give them."""
    def say(self, text: str, kind: str = "info") -> bool:
        """A line under the panel's form (``info``, ``success``, ``warning``, ``error``); kept when the run ends without words of its own."""
    def show(self, id: str) -> bool:
        """Brings component ``id``'s page up in the panel (its tab; its section opened when folded), as the user would press them: the results, once there are any."""
    def focus(self, id: str) -> bool:
        """Puts the cursor in typed field ``id``; only in the panel shown (False otherwise: the code does not bring its tab in front of what the user looks at)."""
    def close(self) -> bool:
        """Closes the panel (its values with it)."""


class CommandContext:
    """What a command is given: the drawing, its settings and parameters, and its run's controls."""
    #: The drawing open in KentOS (kentos.cad.Document); none when no drawing is open.
    doc: Any
    settings: dict[str, Any]
    params: dict[str, Any]
    #: None when the user ran the command.
    given: dict[str, Any] | None
    #: The panel whose button (or changed input) started the run, to change as it goes (:class:`PanelSession`); None when it did not start from a panel.
    panel: PanelSession | None
    @property
    def data(self) -> Path:
        """The extension's own folder on this computer, the user's own: what it keeps from one run to the next (the documents given to it, its lists, its results)."""
    @property
    def package(self) -> Path:
        """The package's folder as installed, to read the files it brings (never to write: they are checked before each run)."""
    @property
    def ai(self) -> Agent:
        """The user's own AI agent, the one chosen in KentOS's settings, to ask with the extension's tools (:class:`Agent`, docs/adr/9521)."""
    def is_stopped(self) -> bool:
        """The user pressed Durdur."""
    def check(self) -> None:
        """Raises :class:`Stopped` once the user pressed Durdur: call it in long loops."""
    def progress(self, done: float, total: float | None = None, text: str | None = None) -> None:
        """How far the run is; also a place where Durdur is answered."""
    def log(self, text: str, level: str = "info") -> None:
        """A line in the extension's log as the run goes (``info``, ``warning``, ``error``)."""
    def report(self, rows: list[dict[str, Any]], title: str | None = None, message: str | None = None, data: Any = None) -> CommandResult:
        """Rows to show the user, each a dict of column → value; none is an answer too (a panel's table empties)."""
    def message(self, text: str, title: str | None = None, data: Any = None) -> CommandResult:
        """A line to show the user."""
    def dialog(self, title: str, body: list[dict[str, Any]], ok: str = "Tamam", cancel: str = "İptal", steps: bool = False, wrong: tuple[str, str] | None = None) -> dict[str, Any] | None:
        """Asks the user in a KentOS window over the drawing and waits for the answer: ``body`` is a panel's fields (``kentos.ui.panel`` components: ``text``, ``textField``, ``numberField``, ``dateField``, ``timeField``, ``dateTimeField``, ``select``, ``multiSelect``, ``checkbox``, ``layerPicker``, ``fieldPicker``), no buttons or commands."""
    def confirm(self, text: str, title: str = "Onay", ok: str = "Evet", cancel: str = "Hayır") -> bool:
        """Asks the user yes or no in a KentOS window (:meth:`dialog` with ``text``): True for ``ok``."""
    def open_panel(self, id: str) -> PanelSession:
        """Opens the extension's panel ``id`` (``entrypoints.panels[].id``; brought in front when it is open) and gives it to change as the run goes (:class:`PanelSession`): a command run from the ribbon shows what it did in its panel."""
    def open_file(self, path: Any) -> bool:
        """Opens a document the run wrote (or the user gave) in the computer's own program for it: a PDF, a picture, a text, a table; one a run."""
    def cancelled(self) -> CommandResult:
        """What a run that saw Durdur returns; its writes are taken back."""
    def apply_declarative_schema(self, path: str = "schema.json") -> CommandResult:
        """Sets up the layers the package's ``schema.json`` declares, in the run's one undo step, and says what it did, a row each."""


class Feature:
    """An object an audit rule reads, as it was when the audit began: its persistent id (``uid``), its kind, its layer's name, its attributes (texts, as KentOS keeps them) and its shape as GeoJSON (``geometry``; arcs tessellated as the drawing draws them)."""
    uid: str
    kind: str
    layer: str
    attrs: dict[str, str]
    #: Its shape, a GeoJSON geometry (Point, LineString, Polygon, their multi-part kinds); none for a kind GeoJSON has no shape for (a text, a dimension).
    geometry: dict[str, Any] | None
    @property
    def __geo_interface__(self) -> dict[str, Any]:
        """The object as a GeoJSON feature: its id, its shape and its attributes as properties."""
    @property
    def id(self) -> str:
        """Its persistent id (``uid``): what a finding names (``AuditFinding.feature_id``) and a fix writes to."""
    @property
    def entity(self) -> Any:
        """Its whole object as :mod:`kentos.cad` types it (what ``ctx.doc.entities`` gives a command)."""
    @property
    def pts(self) -> list[tuple[float, float]]:
        """Its vertices, ``(x, y)`` in metres, arcs tessellated: a point's one, a line's, an area's outline (without repeating the first); its first part's for a multi-part one; none for a kind without a shape."""
    def number(self, name: str, default: float | None = None) -> float | None:
        """An attribute as a number (``12,5`` read as 12.5); ``default`` when it is empty or not a number."""


def point(x: float, y: float) -> dict[str, Any]:
    """A point, GeoJSON, in metres."""


def polyline(pts: Iterable[Any]) -> dict[str, Any]:
    """A line, GeoJSON: its vertices, ``(x, y)`` pairs (an array of them too)."""


def polygon(pts: Iterable[Any], holes: Iterable[Iterable[Any]] = ()) -> dict[str, Any]:
    """An area, GeoJSON: its outline's vertices and its holes', each ring closed as GeoJSON writes it."""


class Shape:
    """A shape the user drew with an extension's drawing tool, as GeoJSON (``__geo_interface__``, RFC 7946): a ``Point``, a ``LineString`` or a ``Polygon`` (a rectangle's four corners; a circle's ring of chords, with ``circle`` its centre and radius), in the project's plane: x east, y north, metres."""
    type: str
    coordinates: Any
    #: A circle's centre ``(x, y)`` and radius, when the tool drew a circle; none otherwise.
    circle: tuple[tuple[float, float], float] | None
    @property
    def __geo_interface__(self) -> dict[str, Any]:
        ...
    @property
    def points(self) -> list[tuple[float, float]]:
        """Its corners in order: a point's one, a line's, an area's outer ring without its closing repeat."""


class DrawingToolContext(CommandContext):
    """A drawing tool's context: a command's, and the writes of what the user drew."""
    def add_feature(self, layer: str, shape: Any, attrs: dict[str, Any] | None = None) -> CommandResult:
        """Writes ``shape`` (a :class:`Shape`, any GeoJSON geometry or anything with ``__geo_interface__``) as a new object of ``layer`` (its id, or its name when only one layer has it) with ``attrs``, and says what it wrote: an area for a polygon, a line for a line string, a point for a point."""


class AuditFacts:
    """What an audit rule reads: the drawing's layers holding objects, each object a :class:`Feature` (persistent id, kind, layer, attributes, shape as GeoJSON), taken when the audit began, and what KentOS measured in it (:attr:`project`)."""
    #: KentOS gave only the first objects of a very large drawing (its limit): a rule may say so.
    cut: bool
    @property
    def project(self) -> ProjectAuditFacts:
        """What KentOS measured in the drawing, once and in Rust (:class:`ProjectAuditFacts`): read it rather than working the geometry out again."""
    def layers(self) -> list[tuple[str, str]]:
        """The layers holding objects, ``(id, name)``, in the layer tree's order."""
    def features(self, layer: str) -> list[Feature]:
        """A layer's objects, by its id or its name; none when no layer has it."""
    def all_features(self) -> list[Feature]:
        """Every object given, layer by layer."""
    def group_related(self, layer: str, foreign_key: str) -> dict[str, list[Feature]]:
        """A layer's objects grouped by their ``foreign_key`` attribute's value (a related table's key); objects without it are left out."""


class ProjectAuditFacts:
    """What KentOS measured in the drawing for an audit (``kentos.auditFacts`` 1, the SDK's ``factsSchema``): each layer's objects by geometry, its invalid geometries, the overlaps of its areas and the gaps their union closes in, worked out once in Rust within `tolerance`."""
    #: In metres: areas nearer than it touch, a piece no wider is no overlap or gap.
    tolerance: float
    #: KentOS measured only the first objects of a very large drawing (by persistent id): a rule may say so.
    cut: bool
    #: The drawing's storeys, rooms, program groups and escape routes; empty without rooms.
    architecture: ArchitectureFacts
    #: The permit's particulars the dated scope decision reads, the building's area and storeys; empty when the drawing gives none of the particulars.
    permit: PermitFacts
    #: The CAD drawing's layers, blocks, dimension typefaces, grids and rooms' numbers, names, storey codes and centres, as EK-3 and EK-4 read them (the SDK's ``factsSchema`` gives its shape), and the rooms of one storey that share ground with how much (``roomOverlaps``, docs/adr/8067); empty when the drawing has neither a layer holding objects nor a room.
    cad: dict[str, Any]
    #: Each storey's rooms by group and its elevators, the units (shape in ``factsSchema``).
    building: dict[str, Any]
    def layers(self) -> list[LayerFacts]:
        """The layers holding objects, in the layer tree's order."""
    def layer(self, layer: str) -> LayerFacts:
        """A layer's facts, by its id or its name (``parsel``, ``Parsel``); an empty one when no layer holding objects has it."""


class LayerFacts:
    """One layer's measured facts (:class:`ProjectAuditFacts`); a list holds at most 10 000 items, the first in its order (invalid by object, overlaps by their pair, gaps north to south), and :attr:`totals` counts all of them."""
    id: str
    name: str
    #: Its objects by geometry: points, lines (a closed polyline too), areas and the rest (texts, blocks …).
    points: int
    lines: int
    areas: int
    other: int
    #: Its areas' area summed, m²: holes out, arcs exact (not the tessellated GeoJSON's).
    area: float
    #: Its lines' length summed, m, arcs exact.
    length: float
    invalid: list[InvalidGeometry]
    overlaps: list[Overlap]
    gaps: list[Gap]
    #: How many it has in all: ``{"invalid": …, "overlaps": …, "gaps": …}``.
    totals: dict[str, int]


@dataclass(frozen=True)
class InvalidGeometry:
    """An object whose shape is not valid: its id, the problem (``repeated``, ``zeroArea``, ``ringCrossing``, ``pathCrossing``, ``holeOutside``, ``holesOverlap``) and where it first shows."""
    uid: str
    problem: str
    at: tuple[float, float]


@dataclass(frozen=True)
class Overlap:
    """Two areas of one layer covering each other: their ids (``a`` the smaller), the area both cover (m²) and the centroid of its largest piece."""
    a: str
    b: str
    area: float
    at: tuple[float, float]


@dataclass(frozen=True)
class Gap:
    """What a layer's areas close in and none covers (a gap between parcels, an area's hole): its area (m²), its centroid and the areas around it, the one sharing the longest boundary first."""
    area: float
    at: tuple[float, float]
    around: tuple[str, ...]


class ArchitectureFacts:
    """The drawing's architecture as KentOS Mimari measured it; each field in factsSchema."""
    #: The project's storeys, lowest first.
    levels: list[Storey]
    #: Every room, a void and an outdoor one too, by persistent id.
    rooms: list[RoomFacts]
    #: The program's groups that have rooms, in the program's order.
    units: list[UnitFacts]
    #: Each dwelling unit's door and its walk to the nearest storey exit (BYKHY 48/4).
    doors: list[DoorEscape]
    #: The project says the building has sprinklers: BYKHY's sprinklered distances hold.
    sprinklers: bool
    #: İmar durumu and the areas against it; None without one.
    zoning: ZoningFacts | None
    def exits(self, level: str | None) -> int:
        """How many storey exits a storey has (BYKHY 4/u: an escape stair's room, an open stair, a door out on the ground storey), by its id; 0 for a storey without rooms."""
    def room(self, uid: str) -> RoomFacts | None:
        """A room by its persistent id; none when the drawing has no such room."""
    def unit(self, unit: str) -> UnitFacts | None:
        """A program group by its id or its number; none when no group with rooms has it."""


@dataclass(frozen=True)
class Storey:
    """A storey of the project: its id, its name, its floor's elevation (m) and its height (m; None when not given)."""
    id: str
    name: str
    elevation: float
    height: float | None


@dataclass(frozen=True)
class EscapeWalk:
    """A walk (m) along its points; ``one_way`` its dead end's part (tek yön), ``exits`` the exits its start reaches."""
    length: float
    path: tuple[tuple[float, float], ...]
    one_way: float | None = None
    exits: int | None = None


@dataclass(frozen=True)
class RoomEscape:
    """A room's walks from its farthest point (BYKHY 32/6) to the nearest storey exit and its dwelling's door."""
    exit: EscapeWalk | None
    storey_exits: bool
    entrance: EscapeWalk | None
    has_entrance: bool
    passages: int


@dataclass(frozen=True)
class RoomFacts:
    """A room (persistent id, storey, group, net and axis areas in m², walks); ``kind``, ``narrow`` and ``occupancy`` as factsSchema says."""
    uid: str
    number: str | None
    name: str | None
    usage: str | None
    level: str | None
    unit: str | None
    void: bool
    outdoor: bool
    broken: bool
    stair: bool
    net: float
    axis: float
    escape: RoomEscape | None
    kind: str | None = None
    narrow: float | None = None
    occupancy: str | None = None


@dataclass(frozen=True)
class UnitLevel:
    """A group's gross and net area on one storey (m²)."""
    level: str | None
    gross: float
    net: float


@dataclass(frozen=True)
class UnitFacts:
    """A program group with PAİY 4/ğ's areas (m²) and its Ek-5/B ``occupancy``; each field in factsSchema."""
    id: str
    number: str
    name: str | None
    kind: str
    nature: str | None
    annex_of: str | None
    dwelling: bool
    gross: float
    net: float
    annex_gross: float
    annex_net: float
    total: float
    share: float | None
    general: float | None
    levels: tuple[UnitLevel, ...]
    occupancy: str | None = None


@dataclass(frozen=True)
class ZoningFacts:
    """İmar durumu (``far`` emsal, ``coverage`` TAKS; None: not given) and the areas against it, m²; where the emsal and the TAKS are read from (``far_source``, ``coverage_source``; None: not said); the building's layout (``layout``: detached, attached, block, twin; None: not said); see factsSchema."""
    parcel: float
    far: float | None
    coverage: float | None
    floors: float
    included: float
    exempt: float
    outside: float
    cap: float | None
    over: float
    footprint: float
    far_source: str | None = None
    coverage_source: str | None = None
    layout: str | None = None


@dataclass(frozen=True)
class DoorEscape:
    """A dwelling unit's door and its walk to the nearest storey exit (BYKHY 48/4); see factsSchema."""
    uid: str
    unit: str
    level: str | None
    at: tuple[float, float]
    exit: EscapeWalk | None
    into_stair: bool = False


@dataclass
class SemanticFix:
    """A finding's fix: a KentOS command and its arguments, run by the user's choice as one undo step."""
    title: str
    command: str
    args: dict[str, Any] = field(default_factory=dict)


@dataclass
class AuditFinding:
    """One finding of an audit rule: ``error``, ``warning`` or ``info``; the object it is about; how to fix it."""
    message: str
    severity: str = "warning"
    feature_id: str | None = None
    fix: SemanticFix | None = None
