#!/usr/bin/env python3
"""Independent reader of KCAD v2, the KentOS project file (`.kcad`).

Written from docs/specs/kcad-v2.md with Python's standard library only, never
from KentOS code, so the file format is held to an outside implementation
(TODOS.md FILE-23, docs/adr/0025): the Rust codec (crates/shared/kcad) and this
reader read the same
fixtures (fixtures/kcad/v2, expected.json) and must agree on every one.

    python3 tools/kcad/kcad.py inspect FILE       # header and a summary of the drawing
    python3 tools/kcad/kcad.py validate FILE...   # valid, or the error code and its message
    python3 tools/kcad/kcad.py dump FILE          # the drawing as JSON, in the contract's form
    python3 tools/kcad/kcad.py sniff FILE...      # what a file is by its content

Exit status: 0 when every file is valid, 1 when one is not, 2 on a usage error.

The reader checks the container (signature, versions, lengths, SHA-256),
decodes the payload by the KentOS CBOR profile (definite lengths, shortest
integers, binary64 floats only, text keys in RFC 8949 §4.2.1 order, no
duplicates, no tags, size and depth limits) and then checks the document
schema, the block rules with it (§6.9). The document rules the apps add on
top (layer references, known CRS, vertex counts; spec §6.11) are not checked
here.
"""

import base64
import copy
import hashlib
import json
import math
import re
import struct
import sys
import unicodedata
from collections import Counter

# ── Container (spec §2, §3) ─────────────────────────────────────────────

MAGIC = b"\x89KCAD\r\n\x1a\n"
MAGIC_PREFIX = MAGIC[:5]
FIXED_HEADER = 36
MAJOR = 2
MINOR = 0
ENCODING_CBOR_PROFILE_1 = 1
CODEC_NONE = 0
HASH_SIZE = 32
MAX_PAYLOAD = 1 << 30
MAX_EXTENSIONS = 64
MAX_EXTENSION_NAME = 64
# The required extensions this reader knows (spec §3.6.1); the document schema stopped at 257 (ADR 9404).
# `kentos.pens` (ADR 9369): the project's named pens, `settings.pens`.
PENS_EXTENSION = "kentos.pens"
# `kentos.symbol-places` (ADR 9377): a point's own symbol size and turn, `symbolPlace`.
SYMBOL_PLACES_EXTENSION = "kentos.symbol-places"
# `kentos.symbol-of` (ADR 9378): the object whose attributes a point's symbol reads, `symbolOf`.
SYMBOL_OF_EXTENSION = "kentos.symbol-of"
# `kentos.hatch-backgrounds` (ADR 9382): a hatch's background colour, `background`.
HATCH_BACKGROUNDS_EXTENSION = "kentos.hatch-backgrounds"
# `kentos.hatch-tiles` (ADR 9388): a tile pattern's drawing, `tile` on a hatch's pattern and a project pattern.
HATCH_TILES_EXTENSION = "kentos.hatch-tiles"
# `kentos.hatch-pattern-categories` (ADR 9389): a project pattern's category, `category`.
PATTERN_CATEGORIES_EXTENSION = "kentos.hatch-pattern-categories"
# `kentos.annotative-inserts` (ADR 9385): an insert's scales, `annotative`.
ANNOTATIVE_INSERTS_EXTENSION = "kentos.annotative-inserts"
# `kentos.working-elevation` (ADR 9407 §4): the project's working elevation, `settings.workingElevation`.
WORKING_ELEVATION_EXTENSION = "kentos.working-elevation"
# `kentos.xyz` (ADR 9407 decision 18): the plane's Z of nine kinds, `z`; a spline's Zs, `zs`; a NURBS curve's control
# points' and fit points' Zs, `zs` and `fitZs`.
XYZ_EXTENSION = "kentos.xyz"
# `kentos.plan-parts` (ADR 9255): what an object is in the drawing's zoning plan, `planPart`.
PLAN_PARTS_EXTENSION = "kentos.plan-parts"
KNOWN_EXTENSIONS = (PENS_EXTENSION, SYMBOL_PLACES_EXTENSION, SYMBOL_OF_EXTENSION, HATCH_BACKGROUNDS_EXTENSION,
                    ANNOTATIVE_INSERTS_EXTENSION, HATCH_TILES_EXTENSION, PATTERN_CATEGORIES_EXTENSION,
                    WORKING_ELEVATION_EXTENSION, XYZ_EXTENSION, PLAN_PARTS_EXTENSION)
# A zoning plan's parts and the kinds that can be each (ADR 9255 §2).
PLAN_PARTS = {"boundary": ("polygon", "polyline", "circle"), "road": ("line", "polyline", "arc", "circle"),
              "divider": ("line", "polyline", "arc"), "block": ("polygon",), "area": ("polygon",), "edge": ("polygon",)}
# A placed symbol's largest size: paper mm, ground metres (ADR 9377).
MAX_SYMBOL_PAPER_MM = 1000.0
MAX_SYMBOL_WORLD_M = 100000.0
EXTENSION_CHARS = set(b"abcdefghijklmnopqrstuvwxyz0123456789._-")

# ── CBOR profile 1 (spec §5) ────────────────────────────────────────────

MAX_DEPTH = 64
MAX_ITEMS = 1 << 24
MAX_STRING = 1 << 24

DOCUMENT_FORMAT = "kentos.document"
DOCUMENT_VERSION = 2
# Schema 3: schema 2 and an object's own line weight (`lineWeight`, mm; docs/adr/0139).
SCHEMA_WITH_LINE_WEIGHTS = 3
MAX_LINE_WEIGHT = 100.0
# Schema 4: schema 3 and vertex elevations (`za`, `zb` of a line, `zs` of a polyline, a polygon and a hole; docs/adr/0142).
SCHEMA_WITH_ELEVATIONS = 4
# Schema 5: schema 4 and multi-part areas (`parts` of a polygon; docs/adr/0143).
SCHEMA_WITH_PARTS = 5
# Schema 6: schema 5 and blocks (the document's `blocks`, the `insert` kind; docs/adr/0144).
SCHEMA_WITH_BLOCKS = 6
# Schema 7: schema 6 and a text's `align`, `widthFactor` and `mask`, an attribute definition's `align` and
# `widthFactor` (docs/adr/0145).
SCHEMA_WITH_TEXT_EXTRAS = 7
# Schema 8: schema 7 and the `leader` kind (docs/adr/0146).
SCHEMA_WITH_LEADERS = 8
# Schema 9: schema 8 and the dimension's new kinds, its `mask`, a slope's `za` and `zb` (docs/adr/0147).
SCHEMA_WITH_DIMENSIONS = 9
# Schema 10: schema 9 and a layer's own snapping, a layer node's `snap` (docs/adr/0163 §4).
SCHEMA_WITH_LAYER_SNAP = 10
# Schema 11: schema 10 and a local project's drawing unit, the settings' `drawingUnit` (docs/adr/0165 §2).
SCHEMA_WITH_DRAWING_UNIT = 11
# Schema 12: schema 11 and the project's second coordinate system, the settings' `secondSrid` (docs/adr/0167 §1).
SCHEMA_WITH_SECOND_SRID = 12
# Schema 13: schema 12 and the project's own coordinate systems and datum choices, the settings' `customCrs`,
# `secondCustomCrs` and `datumTransforms` (docs/adr/0168).
SCHEMA_WITH_CUSTOM_CRS = 13
# Schema 14: schema 13 and the project's survey constants and tolerances, the settings' `survey` (docs/adr/0169 §3).
SCHEMA_WITH_SURVEY = 14
# Schema 15: schema 14 and the survey settings' traverse tolerances, `twoWay`, `traverseAngle`, `traverseCoord` (docs/adr/0169 §3).
SCHEMA_WITH_TRAVERSE_TOLERANCES = 15
# Schema 16: schema 15 and the survey settings' ground, `groundHeight` and `reduceToGrid` (docs/adr/0171 §2, §4).
SCHEMA_WITH_GROUND = 16
# Schema 17: schema 16 and multi-part polylines and points, a polyline's and a point's `parts` (docs/adr/0174).
SCHEMA_WITH_LINE_PARTS = 17
# Schema 18: schema 17 and the text that writes an object's label, a text's `labelOf` and `labelScale` (docs/adr/0175 §4).
SCHEMA_WITH_LINKED_TEXTS = 18
# Schema 19: schema 18 and the project's named layer states, the settings' `layerStates` (docs/adr/0177 §4).
SCHEMA_WITH_LAYER_STATES = 19
# Schema 20: schema 19 and a multi-line text's `boxWidth`, `lineSpacing` and `runs` (docs/adr/0182 §1).
SCHEMA_WITH_PARAGRAPHS = 20
# Schema 21: schema 20 and the named text and dimension styles, the settings' `textStyles` and `dimensionStyles`, a text's
# face (`textStyle`, `font`, `bold`, `italic`, `oblique`) and a dimension's look (`dimStyle`, `arrow`, `arrowSize`,
# `extOffset`, `extBeyond`, `textGap`, `textPlace`, `decimals`, `unit`, `prefix`, `suffix`, `font`; docs/adr/0183).
SCHEMA_WITH_STYLES = 21
# Schema 22: schema 21 and the `table` kind, only in the drawing (docs/adr/0184 §1).
SCHEMA_WITH_TABLES = 22
# Schema 23: schema 22 and the hatch's patterns, gradients and ties: `pattern`'s types `pattern` and `gradient`, its
# `name`, `scale`, `lines` and `gradient`; a hatch's `assoc`, only in the drawing (docs/adr/0186).
SCHEMA_WITH_HATCH_PATTERNS = 23
# Schema 24: schema 23 and the `image` kind, only in the drawing (docs/adr/0192 §1).
SCHEMA_WITH_IMAGES = 24
# Schema 25: schema 24 and a text's curve, `path`, in the drawing and in block definitions (docs/adr/0196 §1).
SCHEMA_WITH_TEXT_PATHS = 25
# Schema 26: schema 25 and a layer's fields, a layer node's `fields` (docs/adr/0199 §1).
SCHEMA_WITH_LAYER_FIELDS = 26
# Schema 27: schema 26 and the project's topology rules, tolerance and exceptions, the settings' `topology` (docs/adr/0202 §7).
SCHEMA_WITH_TOPOLOGY = 27
# Schema 28: schema 27 and the survey settings' a priori standard deviations, `sigmaDirection`, `sigmaDistance`,
# `sigmaPpm`, `sigmaCentering`, `sigmaZenith`, `sigmaLevelling` (docs/adr/0203 §1).
SCHEMA_WITH_SURVEY_SIGMAS = 28
# Schema 29: schema 28 and the `raster` kind, only in the drawing (docs/adr/0204 §2).
SCHEMA_WITH_RASTERS = 29
# Schema 30: schema 29 and the project's annotation heights, the settings' `annotation`; a dimension's and a dimension
# style's lines (`dimLineColor`, `dimLineWeight`, `dimLineType`, `extColor`, `extWeight`, `extLineType`, `textColor`); a
# leader's DXF arrowheads and `arrowSize` (docs/adr/0205).
SCHEMA_WITH_ANNOTATION = 30
# Schema 31: schema 30 and the `pointcloud` kind, only in the drawing, and a raster's `url` (docs/adr/0207 §1, §3).
SCHEMA_WITH_POINT_CLOUDS = 31
# Schema 32: schema 31 and map services (docs/adr/0208 §2): a layer node's `service` and `feed`, the settings'
# `connections` (without their secrets).
SCHEMA_WITH_SERVICES = 32
# Schema 33: schema 32 and the settings' `networks` (docs/adr/0209 §2).
SCHEMA_WITH_NETWORKS = 33
# Schema 34: schema 33 and a layer node's `time`, a group's `scenario`, a scenario layer's `replaces` (docs/adr/0210 §2).
SCHEMA_WITH_TEMPORAL = 34
# Schema 35: schema 34 and a layer node's `filter` (docs/adr/0211 §2).
SCHEMA_WITH_FILTERS = 35
# Schema 36: schema 35 and the label engine (docs/adr/0212 §2): a label style's engine fields, a layer style's
# `labels`, an object's `labelPins`.
SCHEMA_WITH_LABELS = 36
# Schema 37: schema 36 and the settings' `variables`, the project's `@` values (docs/adr/0214 §2.3).
SCHEMA_WITH_VARIABLES = 37
# A project's variables' bounds (kentos_contracts::variables).
VARIABLES_MAX = 200
VARIABLE_NAME_MAX = 64
VARIABLE_TEXT_MAX = 4000
VARIABLE_KINDS = ("text", "number", "bool", "date")
BUILTIN_VARIABLES = ("proje_adi", "koordinat_sistemi", "epsg", "olcek", "tarih", "simdi", "katman_adi", "katman", "kullanici")
# Schema 38: schema 37 and multidimensional rasters (docs/adr/0243 §6): a raster's `dataset` (a NetCDF variable and its
# slice) and its look's `edges` (a mesh's lines).
SCHEMA_WITH_MULTIDIM = 38
# Schema 39: schema 38 and vertex measures (M), a line's `ma`, `mb`, a polyline's and its parts' `ms` (docs/adr/0224 §1).
SCHEMA_WITH_MEASURES = 39
# Schema 40: schema 39 and an object's `attachments`, a layer's `actions` and `card` (docs/adr/0225).
SCHEMA_WITH_ATTACHMENTS = 40
# Schema 41: schema 40 and a layer's `compose`: its opacity, blending mode and mask (docs/adr/0226 §3, §4).
SCHEMA_WITH_COMPOSE = 41
# Schema 42: schema 41 and the settings' `addressLocators`, the project's address data (docs/adr/0229 §2).
SCHEMA_WITH_ADDRESSES = 42
# Schema 43: schema 42 and a dimension's `refs`, the places on objects its points follow; only in the drawing
# (docs/adr/0249 §4).
SCHEMA_WITH_DIMENSION_REFS = 43
# Schema 44: schema 43 and the document's `sheets`, the project's sheet book and its pictures' bytes (docs/adr/0251).
SCHEMA_WITH_SHEETS = 44
# Schema 45: schema 44 and the document's `requests`, the requests the drawing executed (docs/adr/0253 §6).
SCHEMA_WITH_REQUESTS = 45
# Schema 46: schema 45 and a polyline's `closed` (a closed line, not an area) and `widths` (each vertex's edge's start
# and end width in the drawing's length), in the drawing and in a block definition (docs/adr/0258).
SCHEMA_WITH_POLYLINE_EXTRAS = 46
# Schema 47: schema 46 and the `nurbs` kind, a general NURBS curve as given, in the drawing and in a block definition
# (docs/adr/0259).
SCHEMA_WITH_NURBS = 47
# Schema 48: schema 47 and an object's `lineType`, `lineTypeScale`, `transparency`, `order` (the drawing's objects) and
# `byLayer` (a block's objects), a layer's `plot` (docs/adr/0260).
SCHEMA_WITH_LOOK = 48
# Schema 49: schema 48 and the settings' `ucs` and `namedUcs`, the drawing's user coordinate systems (docs/adr/0261 §1).
SCHEMA_WITH_UCS = 49
# Schema 50: schema 49, the drawing units `in` and `ft` and the settings' `lengthStyle` (docs/adr/0262).
SCHEMA_WITH_IMPERIAL = 50
# Schema 51: schema 50, a reference's place `along` (part, ring, index, t) and its block `path` (docs/adr/0263).
SCHEMA_WITH_SUBREF_EXTRAS = 51
# Schema 52: schema 51 and the settings' `namedViews`, the project's named views (docs/adr/0285 §1).
SCHEMA_WITH_VIEWS = 52
# Schema 53: schema 52 and the document's `arrays`, its associative arrays (docs/adr/0300).
SCHEMA_WITH_ARRAYS = 53
# Schema 54: schema 53 and an area's mask, `wipeout` (`{ frame }`; docs/adr/0310).
SCHEMA_WITH_WIPEOUTS = 54
# Schema 55: schema 54 and a layer's `frozen` (only true), a layer state node's `frozen` and `plot` (docs/adr/0311).
SCHEMA_WITH_FROZEN = 55
# Schema 56: schema 55 and the settings' line types with patterns (`lineTypes`) and line type scale (`lineTypeScale`),
# a layer style's and an object's `linePattern` (docs/adr/0313 §1).
SCHEMA_WITH_PATTERNS = 56
# Schema 57: schema 56 and an insert's own y factor (`yScale`, only when it is not `scale`) and a block definition's
# `units` (docs/adr/0315 §3, §4).
SCHEMA_WITH_BLOCK_EXTRAS = 57
# Schema 58: schema 57 and an attribute definition's options (`invisible`, `constant`, `verify`, `preset`, `movable`,
# `multiline`, `boxWidth`, `field`), an insert's `attributePlaces` and a block definition's `card` (docs/adr/0317).
SCHEMA_WITH_BLOCK_CARDS = 58
# Schema 59: a block definition's `dynamic` part (parameters and actions, as their JSON) and an insert's `parameters`
# (docs/adr/0318).
SCHEMA_WITH_DYNAMIC_BLOCKS = 59
# Schema 60: schema 59 and a dimension's references' `rule` (`curve` or `edges`): how its points no place names follow
# (docs/adr/0320 §1).
SCHEMA_WITH_DIMENSION_RULES = 60
# Schema 61: schema 60, a dimension's and a dimension style's `options` and a dimension's `textShift` and `breaks`
# (docs/adr/0321).
SCHEMA_WITH_DIMENSION_OPTIONS = 61
# Schema 62: schema 61, a dimension's kinds `centerMark`, `centerLine`, `elevation` and its references' rule `pair`
# (docs/adr/0322).
SCHEMA_WITH_DIMENSION_MARKS = 62
# Schema 63: schema 62, a text's and a dimension's `overrides`: the fields set apart from their style (docs/adr/0322 §5).
SCHEMA_WITH_OVERRIDES = 63
# Schema 64: schema 63, a text's, a dimension's and a leader's `annotative`: its scales (docs/adr/0323).
SCHEMA_WITH_ANNOTATIVE = 64
# Schema 65: schema 64, a multi-line text's `layout` (indents, tab stops, columns) and a run's `stack` script (docs/adr/0324).
SCHEMA_WITH_PARAGRAPH_LAYOUT = 65
# Schema 66: schema 65, a text's `fields`: ranges of its letters bound to a source (docs/adr/0325).
SCHEMA_WITH_TEXT_FIELDS = 66
FIELD_OBJECT_VALUES = ("area", "perimeter", "length", "layer", "label", "attribute", "text", "x", "y")
FIELD_PROJECT_VALUES = ("name", "scale", "unit", "crs", "variable", "blockCount")
FIELD_UNITS = ("mm", "cm", "m", "km", "m2", "donum", "ha")
FIELD_BROKEN = ("removed", "noValue", "notNamed", "cycle")
MAX_FIELDS = 256
# Schema 67: schema 66, a leader's `arms`, `tip`, `blocks`, `leaderStyle` and the settings' `leaderStyles` (docs/adr/0326).
SCHEMA_WITH_MULTILEADER = 67
MAX_LEADER_ARMS = 64
# Schema 68: schema 67, a table's `styles`, `formulas`, `fields`, its linked file's `link` and a block schedule's
# `schedule` (docs/adr/0327).
SCHEMA_WITH_TABLE_CELLS = 68
# Schema 69: schema 68, a hatch's exact `boundary` (loops of lines, arcs, ellipses' arcs and NURBS curves) and a tie's
# `bounds` (the line work a face follows; `outer` then absent) (docs/adr/0328).
SCHEMA_WITH_HATCH_BOUNDARIES = 69
# Schema 70: schema 69 and a face's tie's `gap` (docs/adr/0329 §3).
SCHEMA_WITH_HATCH_GAPS = 70
# Schema 71: schema 70, the settings' `hatchPatterns` (a project's own patterns), a pattern's `origin` and a hatch's
# `annotative` (docs/adr/0331).
SCHEMA_WITH_HATCH_EXTRAS = 71
MAX_HATCH_GAP = 1000.0
MAX_BOUNDARY_LOOPS = 100_000
MAX_LOOP_EDGES = 1_000_000
MAX_CURVE_POINTS = 100_000
MAX_CURVE_DEGREE = 10
MAX_CELL_STYLES = 1000
MAX_FORMULAS = 10_000
MAX_CELL_FIELDS = 1000
MAX_FORMULA_LETTERS = 1000
MAX_CELL_DECIMALS = 10
COLOUR = re.compile(r"#[0-9A-Fa-f]{6}")
SHA256_HEX = re.compile(r"[0-9A-Fa-f]{64}")
UUID_TEXT = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")
# A layout's numbers in the text's height, at most this much; at most this many tab stops (docs/adr/0324 §1).
MAX_PARAGRAPH_HEIGHTS = 1000.0
MAX_TABS = 32
MAX_ANNOTATIVE_SCALES = 32
MAX_ANNOTATIVE_SCALE = 1.0e6
TEXT_OVERRIDES = ("font", "bold", "italic", "oblique", "widthFactor", "height")
DIMENSION_OVERRIDES = ("arrow", "arrowSize", "extOffset", "extBeyond", "textGap", "textPlace", "decimals", "unit", "prefix", "suffix",
                       "font", "dimLineColor", "dimLineWeight", "dimLineType", "extColor", "extWeight", "extLineType", "textColor",
                       "options", "height")
# Schema 72: schema 71, the settings' `forms` (the project's forms) and a layer field's stable `id` (docs/adr/0401).
SCHEMA_WITH_FORMS = 72
# Schema 73: schema 72 and the document's `constraints` (the geometric and dimensional constraints and the parameter
# table, docs/adr/0334).
SCHEMA_WITH_CONSTRAINTS = 73
# The most constraints and parameters a drawing keeps, the longest expression and parameter name (docs/adr/0334 §1, §3).
CONSTRAINTS_MAX = 10_000
PARAMETERS_MAX = 10_000
EXPRESSION_MAX = 1_000
PARAMETER_NAME_MAX = 64
PARAMETER_FUNCTIONS = {"sin": 1, "cos": 1, "tan": 1, "asin": 1, "acos": 1, "atan": 1, "sqrt": 1, "abs": 1, "round": 1,
                       "floor": 1, "ceil": 1, "min": 2, "max": 2}
LITERAL_UNITS = ("mm", "cm", "km", "m", "ft", "in", "deg", "grad", "rad")
# Schema 74: schema 73 and the settings' `sources`: layers bound to a table of a file (docs/adr/0503).
SCHEMA_WITH_SOURCES = 74
# Schema 75: schema 74, the `wall` kind (its path, width, justification, offset, style, components, ends, fill, height
# and architectural information) and the settings' `wallStyles` and `arch` (docs/adr/0339).
SCHEMA_WITH_WALLS = 75
# Schema 76: schema 75, a wall's `joins` (its start's and end's join when not automatic) and `cleanup` (only when
# false), and a wall component's `priority` (1 to 9) on a wall and in a wall style (docs/adr/0340 §1).
SCHEMA_WITH_WALL_JOINS = 76
WALL_JOINS = ("auto", "none", "miter", "butt", "through")
# Schema 77: schema 76 and the `opening` kind: a door, a window or a bare opening in a wall (its wall, its place
# along it, its width, its jambs and the rest of its fields as one map; docs/adr/0341 §1).
SCHEMA_WITH_OPENINGS = 77
OPENING_MAX_WIDTH = 100.0
OPENING_FORMS = ("door", "window", "opening")
# Schema 78: schema 77, the `space` kind (its boundary's parts and the rest of its fields as one map) and the settings'
# `arch.spaceMethod` (docs/adr/0342 §1).
SCHEMA_WITH_SPACES = 78
# Schema 79: schema 78, the `grid`, `column`, `stair` and `ramp` kinds, each's fields as one map under its kind's name
# (docs/adr/0343 §1).
SCHEMA_WITH_ARCH_ELEMENTS = 79
ARCH_ELEMENTS = ("grid", "column", "stair", "ramp")
ARCH_NAMES = {"grid": "aks", "column": "kolon", "stair": "merdiven", "ramp": "rampa"}
# Schema 80: schema 79, the `tag` kind (its fields as one map under `tag`) and a table's schedule of the drawing's
# openings, spaces, columns or walls under `schedule` (docs/adr/0344 §1, §3).
SCHEMA_WITH_TAGS = 80
TAG_PLACES = ("number", "type", "form", "width", "height", "sill", "head", "name", "usage", "area", "perimeter", "level",
              "phase", "tag", "place", "label", "style", "risers", "slope", "floorElevation", "ceilingElevation", "netArea")
SCHEDULE_FIELDS = ("number", "type", "form", "width", "height", "sill", "head", "wall", "level", "phase", "count", "area",
                   "perimeter", "volume", "name", "usage", "tag", "place", "length", "thickness", "attr")
# Schema 81: schema 80, the `viewmark` kind (its fields as one map under `viewmark`) and a named view's `id`
# (docs/adr/0345 §1, §2).
SCHEMA_WITH_VIEWMARKS = 81
# Schema 82: schema 81 and the architectural settings' `phaseView` (docs/adr/0346 §2).
SCHEMA_WITH_PHASES = 82
# Schema 83: schema 82 and a block definition's external reference source `xref` (docs/adr/0348 §1).
SCHEMA_WITH_XREFS = 83
# Schema 84: schema 83 and the settings' `xrefPaths`, the folders external references are looked for in (docs/adr/0349 §1).
SCHEMA_WITH_XREF_PATHS = 84
# Schema 85: schema 84, an insert's `clipping` and an external reference's `page` and `underlay` (a PDF underlay;
# docs/adr/0351 §1, §2).
SCHEMA_WITH_CLIPPING = 85
MAX_CLIPPING_CORNERS = 10_000
MAX_UNDERLAY_FADE = 80
# Schema 86: schema 85 and the settings' `heights` and `coordinateEpoch` (docs/adr/0519 §1).
SCHEMA_WITH_HEIGHTS = 86
# Schema 87: schema 86 and a network's `turns` and `levels` and a speed cost's `periods` (docs/adr/0521).
SCHEMA_WITH_NETWORK_TURNS = 87
# The vertical systems a project may name (kentos_contracts::VERTICAL_SYSTEMS, EPSG's registry).
VERTICAL_SRIDS = (5775, 3855, 5773, 5714, 8050, 5735)
# Schema 88: schema 87 and a raster's georeference record `georef` (docs/adr/0518 §1).
SCHEMA_WITH_GEOREF = 88
# Schema 89: schema 88 and the settings' join views `joinViews` (docs/adr/0527).
SCHEMA_WITH_JOIN_VIEWS = 89
# Schema 90: schema 89 and a layer time's `recordedStart` and `recordedEnd`, its versions' system time (docs/adr/0537).
SCHEMA_WITH_RECORDED_TIME = 90
# Schema 91: schema 90 and the settings' `sourceBases`, each bound layer's objects' hashes when the layer and its table
# last matched (docs/adr/0538 §1).
SCHEMA_WITH_SOURCE_BASES = 91
# Schema 92: schema 91 and a source base's `fields`, what each object held besides its hashes (docs/adr/0553 §1).
SCHEMA_WITH_SOURCE_FIELD_BASES = 92
# Schema 93: schema 92 and a network's `terminals` and `subnetworks` (docs/adr/0557).
SCHEMA_WITH_NETWORK_TERMINALS = 93
# Schema 94: schema 93 and a network device's `by` and `configs` and the subnetworks' `keepCurrent` (docs/adr/0562).
SCHEMA_WITH_NETWORK_CONFIGS = 94
# Schema 95: schema 94 and a network's vehicle `profiles` and dated `closures` (docs/adr/0567).
SCHEMA_WITH_NETWORK_PROFILES = 95
# Schema 96: schema 95 and a closure's `days` and `hours` (docs/adr/0568).
SCHEMA_WITH_TIMED_CLOSURES = 96
# Schema 97: schema 96 and the settings' links of event layers to their routes `linearEvents` (docs/adr/0569).
SCHEMA_WITH_LINEAR_EVENTS = 97
# Schema 98 (docs/adr/0583): a layer's `sourceCrs` and the settings' `mapSrid`.
SCHEMA_WITH_SOURCE_CRS = 98
# Schema 99 (docs/adr/0589 §3): a topology exception's `digest`, its objects' geometry when marked.
SCHEMA_WITH_EXCEPTION_DIGESTS = 99
# Schema 100 (docs/adr/0594 §1): a georeference record's `crs`, the targets' system as a definition.
SCHEMA_WITH_GEOREF_CRS = 100
# Schema 101 (docs/adr/0598 §1): the settings' `lineage`, what the split and merged objects came from.
SCHEMA_WITH_LINEAGE = 101
# Schema 102 (docs/adr/0622 §5): a layer's `geometry` (what it holds) and the settings' `autoSelect` (Otomatik seçim).
SCHEMA_WITH_LAYER_GEOMETRY = 102
# Schema 103 (docs/adr/0627 §3): a raster's `tiles`, the GeoPackage tile table it shows from its file.
SCHEMA_WITH_RASTER_TILES = 103
# Schema 104 (docs/adr/0629 §5): a layer field of the kinds bigint, instant, uuid, json, binary.
SCHEMA_WITH_FIELD_KINDS = 104
# Schema 105 (docs/adr/0632 §4): a join view's `source` (a source's table) and `aggregates` (its summing columns).
SCHEMA_WITH_JOIN_SOURCES = 105
# Schema 106 (docs/adr/0633 §3): a layer's `dataset` (its description as a dataset) and `derivation` (what a tool made
# it from).
SCHEMA_WITH_DATASETS = 106
# Schema 107 (docs/adr/0638 §5): a layer field's `withheld` (its values do not leave the drawing).
SCHEMA_WITH_WITHHELD_FIELDS = 107
MAX_TILE_TABLE_NAME = 256
# Schema 108 (docs/adr/0672): persistent column deductions on associative spaces.
SCHEMA_WITH_SPACE_COLUMNS = 108
# Schema 109 (docs/adr/0674): an associative space's unassigned source scope.
SCHEMA_WITH_SPACE_SCOPE = 109
# Schema 110 (docs/adr/0678): persistent explicit architectural source UUIDs.
SCHEMA_WITH_SPACE_SOURCES = 110
# Schema 111 (docs/adr/0679): explicit virtual room separators.
SCHEMA_WITH_SPACE_SEPARATORS = 111
# Schema 112 (docs/adr/0690): the project's room names, usages and level prefixes.
SCHEMA_WITH_SPACE_CHOICES = 112
# Schema 113: persistent architectural dimension recipes, JSON-shaped maps.
SCHEMA_WITH_DIMENSION_SETS = 113
# Schema 114 (docs/adr/0700): a dimension recipe's `edge`, the straight wall edge it measures.
SCHEMA_WITH_DIMENSION_SET_EDGES = 114
# Schema 115 (docs/adr/0705): a stair's and a ramp's `railings` (left, right or both).
SCHEMA_WITH_RAILINGS = 115
# Schema 116 (docs/adr/0708): a space's `void` (a shaft, a lift shaft, an opening in the floor).
SCHEMA_WITH_SPACE_VOIDS = 116
# Schema 117 (docs/adr/0709): a curved (spiral) stair's `bulges` (its two-point walking line's arc).
SCHEMA_WITH_STAIR_ARCS = 117
# Schema 118 (docs/adr/0711): a dimension's references' rule `cross` (a linear dimension along a cut).
SCHEMA_WITH_DIMENSION_CROSS = 118
# Schema 119 (docs/adr/0719): a niche and a flue (an opening's forms `niche`, `flue`), an opening's `depth` and `inset`,
# the break `tooDeep`, and a schedule's filter naming them.
SCHEMA_WITH_RECESSES = 119
# Schema 120 (docs/adr/0720): the architectural settings' `activeLevel` (a level's id, or null for Katsız) and
# `levelView` (`active`, `below`): the level and view a drawing opens with.
SCHEMA_WITH_LEVEL_STATE = 120
# Schema 121 (docs/adr/0721 §2): a Kot's `level` (`{id, offset?}`): an elevation mark bound to a level of the project,
# its value the level's elevation plus the offset.
SCHEMA_WITH_DIMENSION_LEVELS = 121
MAX_LEVEL_OFFSET = 1000.0
# Schema 122 (docs/adr/0721 §4): a block schedule's `columns`: the attributes or data each row shows besides its count
# (Revizyon listesi's Tarih and Açıklama), at most ten, none blank.
SCHEMA_WITH_SCHEDULE_COLUMNS = 122
MAX_SCHEDULE_DATA = 10
# Schema 123 (docs/adr/0722): the `slab` kind (a floor, a balcony or a terrace; its fields as one map under `slab`).
SCHEMA_WITH_SLABS = 123
# Schema 124 (docs/adr/0723 §2): a ramp's `baseOffset`: its start's elevation over its level's, its `base` the level's
# elevation plus it; it needs the ramp's level.
SCHEMA_WITH_RAMP_LEVELS = 124
# Schema 125 (docs/adr/0724): a stair's `heightFromLevel` (its rise its level's height; needs its level, only true is
# written) and `post` (a curved stair's centre post, its diameter, less than its inner side's).
SCHEMA_WITH_STAIR_LEVELS = 125
# Schema 126 (docs/adr/0725): a grid's `ends` (a gapped grid's end segments on paper, mm), a column's `anchor` (which
# of its box's nine points its `at` is) and an L column (`lShape`, its `legs`).
SCHEMA_WITH_GRID_COLUMN_FORMS = 126
# Schema 127 (docs/adr/0727): the drawing's kitchen runs (`casework`), written only when it has one.
SCHEMA_WITH_CASEWORK = 127
# Schema 128 (docs/adr/0729): a dimension recipe over a façade of walls or a space's outline (its `span`) and its rows
# `walls` and `grids`, written only when a recipe has one.
SCHEMA_WITH_DIMENSION_SET_SPANS = 128
# Schema 129 (docs/adr/0730): a dimension recipe's sheet scales (`scales`), its values shifted where they do not fit
# (`tight`) and a member's value place (`shift`), written only when a recipe has one.
SCHEMA_WITH_DIMENSION_SET_SCALES = 129
# Schema 130 (docs/adr/0732 §3): Mimari denetim's exceptions in the architectural settings (`auditExceptions`), written
# only when a project has one.
SCHEMA_WITH_AUDIT_EXCEPTIONS = 130
# Schema 131 (docs/adr/0733): a block insert's level and phase (`arch`), a space's skirting finish (`finishes.base`) and a
# schedule's fixtures, new fields, type filter, headings and subtotals, written only when one is.
SCHEMA_WITH_FIXTURES = 131
SCHEDULE_EXTRA_FIELDS = ("floorFinish", "baseFinish", "wallFinish", "ceilingFinish", "baseboard", "category", "space")
# Schema 132 (docs/adr/0735): the data profiles and mappings a project carries inside its file (`profileFiles`), written
# only when it carries one: each a profile or a mapping, its name and its document as text.
SCHEMA_WITH_PROFILE_FILES = 132
# Schema 133 (docs/adr/0753): a layer field's bound column (`column`): the default the table makes for a new row itself
# (`made`) and the table its foreign key refers to (`refers`: table, column, label), written only when a field has one.
SCHEMA_WITH_FIELD_COLUMNS = 133
# Schema 134 (docs/adr/0755): a bound table's CHECK and unique constraints in its link (`checks`, `uniques`) and the
# CHECK a field's bound column takes its list from (`column.check`), written only when a link or a field has one.
SCHEMA_WITH_TABLE_CONSTRAINTS = 134
# Schema 135 (docs/adr/0801): what a CAD project is drawn for (`cadWork`: `architecture`, `map`, `detail`), its KentOS
# program and its ribbon; written only when a CAD project has one, and only a CAD project has one.
SCHEMA_WITH_CAD_WORK = 135
# Schema 136 (docs/adr/0758): a layer's indexes (`indexes`: name, fields' keys, `unique`, `nullsEqual`), its keys when
# unique; written only when a layer has one.
SCHEMA_WITH_LAYER_INDEXES = 136
# Schema 137 (docs/adr/0770): constraints naming a wall's line (`wall`: edge, line) or an opening's jamb (`jamb`: end),
# the architectural bonds: only distance, parallel, symmetric and fix, their parts all architectural.
SCHEMA_WITH_ARCH_BONDS = 137
# Schema 138 (docs/adr/0771): a wall component that turns at the wall's ends and its openings' jambs (`wrap`), a wall
# end's node decision (`joins.startPass`, `joins.endPass`), a slab bound to its walls or its space (`bound`); written
# only when a wall, a project wall style or a slab has one.
SCHEMA_WITH_BUILDING_PARTS = 138
# Schema 139 (docs/adr/0772): the project's door and window types (`arch.openingTypes`), an opening following one
# (`typeVersion`, `overrides`) or with a construction (`build`), a schedule's width columns; written only when one is.
SCHEMA_WITH_OPENING_TYPES = 139
OPENING_TYPE_FIELDS = ("width", "leaves", "operation", "swing", "showSwing", "frame", "sill", "head", "depth", "sizeBy",
                       "fit", "leafThickness", "split", "frameDepth", "frameOffset", "threshold", "casing", "sillBoard",
                       "mullions", "transoms", "useZone")
SCHEDULE_SIZED_FIELDS = ("roughWidth", "unitWidth", "leafWidth", "clearWidth")
# Schema 220 (docs/adr/8028): an opening's type's joinery code as a schedule's column.
SCHEDULE_CODE_FIELDS = ("code",)
# Schema 221 (docs/adr/8029): a units schedule's regulation areas.
SCHEDULE_PAIY_FIELDS = ("paiyNet", "paiyGross", "paiyShare", "generalGross")
SCHEDULE_LAND_FIELDS = ("nature", "annexNet", "annexGross", "annexes", "totalGross", "landShare")
# Schema 228 (docs/adr/8038): Mahal listesi's columns.
SCHEDULE_ROOM_LIST_FIELDS = ("sillFinish", "stairFinish", "railingFinish", "doors", "windows")
# Schema 140 (docs/adr/0773): the building program (`arch.program`: buildings, wings, units, design brief, fixture
# clearances), a space's group (`unit`) and a schedule's program fields (`unit`, `target`, `targetDiff`); written only
# when the project or a space has one.
SCHEMA_WITH_BUILDING_PROGRAM = 140
# Schema 141 (docs/adr/0774): a named view's `recipe` (a version, then a level, a phase view, a layer state, the
# categories left out and a scale), what a sheet's map linked to the view draws; written only when a view has one.
SCHEMA_WITH_VIEW_RECIPES = 141
# Schema 142 (docs/adr/0775): the project's room modules (`arch.modules`): definitions and their linked instances.
SCHEMA_WITH_MODULES = 142
# Schema 143 (docs/adr/0781): a view recipe's walls' detail (`detail`) and crop (`crop`).
SCHEMA_WITH_RECIPE_DETAIL = 143
# Schema 145 (docs/adr/0779): a room module instance's building-program group (`unit`).
SCHEMA_WITH_MODULE_UNITS = 145
# Schema 146 (docs/adr/0783): the settings' `viewTemplates` and a view recipe's `pens`, `mono` and `template`.
SCHEMA_WITH_VIEW_TEMPLATES = 146
PEN_CATEGORIES = ("walls", "openings", "columns", "stairs", "slabs", "spaces", "dimensions", "tags", "texts", "hatches",
                  "blocks", "grids", "viewmarks", "others")
MOST_VIEW_TEMPLATES = 50
# Schema 147 (docs/adr/0784): the program's shares (`shareRule`, a unit's
# `shareWeight`), a building's and a wing's `levels` and a schedule's share fields (`share`, `gross`).
SCHEMA_WITH_PROGRAM_SHARES = 147
SCHEDULE_SHARE_FIELDS = ("share", "gross")
SHARE_RULES = ("equal", "net", "weight")
# Schema 148 (docs/adr/0785): the project's building materials (`arch.materials`) and a wall component's or a
# slab's binding to one (`materialId`).
SCHEMA_WITH_MATERIALS = 148
# Schema 151 (docs/adr/0795): a schedule of the building program's units
# (`of: units`), its fields, its filter's `buildings`, `wings`, `kinds` and its rows' `units`.
SCHEMA_WITH_UNIT_SCHEDULES = 151
# Schema 152 (docs/adr/0796): a room module member's storey above its instance's
# base level (`arch.modules[].members[].storey`).
SCHEMA_WITH_MODULE_STOREYS = 152
# Schema 153 (docs/adr/0807): an XOX slide (three sliding leaves with build.bothSides) and two unequal sliding leaves
# (build.split on a two-leaf slide).
SCHEMA_WITH_SLIDE_MORE = 153
# Schema 154 (docs/adr/0808): a project's combinations of design options (`arch.optionCombos`) and a view recipe's
# combination (`recipe.combo`).
SCHEMA_WITH_OPTION_COMBOS = 154
# Schema 155 (docs/adr/0811): a room module instance holding one storey of its module only
# (`arch.modules[].instances[].storey`).
SCHEMA_WITH_ARC_EDGE_BONDS = 157  # ADR 0837: variable circular path edges in constraints
SCHEMA_WITH_BLOCK_PUBLICATIONS = 158  # ADR 0856: component family/type/release
SCHEMA_WITH_BLOCK_PARAMETER_GROUPS = 159  # ADR 0858: ordered property headings
SCHEMA_WITH_BLOCK_TYPE_VALUES = 160  # ADR 0863: common drawing-type parameter values
SCHEMA_WITH_LATTICE_ARRAYS = 161  # ADR 0882: independently directed grid axes
SCHEMA_WITH_ROAD_WORK = 162  # plan/road.md Y1.1: cadWork may be road (KentOS Yol)
SCHEMA_WITH_SHAPE_RESOURCES = 164
SCHEMA_WITH_STANDARD_DOCS = 165
SCHEMA_WITH_TEXT_ENGINE = 163  # ADR 0914: opt-in frozen Unicode text layout
SCHEMA_WITH_ROAD_PAVEMENT = 166  # docs/adr/0975 §2: a road template's pavement and a volume's rule
SCHEMA_WITH_ROAD_PIVOT = 167  # docs/adr/0931 §2: a superelevation's axis of rotation
SCHEMA_WITH_SECTION_BREAKS = 168  # docs/adr/0933 §3: a sample line set's clip, breaks method and curve step
SCHEMA_WITH_VOLUME_CURVE = 169  # docs/adr/0934 §2: an earthwork volume's curve correction
SCHEMA_WITH_CORRIDOR_SAMPLING = 170  # docs/adr/0939: a corridor's vertical chord height and sampling check
SCHEMA_WITH_HAUL_SORTING = 171  # docs/adr/0944: a mass haul diagram's unsuitable cut and barriers
SCHEMA_WITH_PROFILE_CROSSINGS = 172  # docs/adr/0946: a profile's crossings
SCHEMA_WITH_VOLUME_HISTORY = 173  # docs/adr/0950: a volume's numbered approvals and their history
SCHEMA_WITH_HAUL_APPROVAL = 174  # docs/adr/0954: a mass haul diagram's approved plan and its history
SCHEMA_WITH_HAUL_NETWORK = 175  # docs/adr/0955: a mass haul diagram's haul road network and its sites off the road
SCHEMA_WITH_VOLUME_STATES = 176  # docs/adr/0957: a volume factor row's soil densities and source
SCHEMA_WITH_CUT_BENCHES = 177  # docs/adr/0958: a template side's cut and fill slope benches
SCHEMA_WITH_SLOPE_TRANSITIONS = 178  # docs/adr/0960: a corridor region's slope transition
SCHEMA_WITH_VOLUME_GRID = 179  # docs/adr/0974: an earthwork volume on a grid and its cell
SCHEMA_WITH_REVIEW_NOTES = 180  # docs/adr/1000 §2: the review notes a drawing carries
SCHEMA_WITH_LONG_PATTERNS = 181  # docs/adr/1001 §1: a pattern past a LIN file's 12 elements, up to 256
# docs/adr/1030: a table's parts (`breaks`), cells of several lines and a data extraction table (`schedule` of kind
# `extraction`). Temporary number on the CAD-ADV-13 branch.
SCHEMA_WITH_EXTRACTION = 182
# docs/adr/1100 §3: the sheet template revisions the bound office standards approved. Temporary number on the
# CAD-ADV-12 branch.
SCHEMA_WITH_APPROVED_SHEET_TEMPLATES = 183
# docs/adr/1120 §4: a text style's Big Font file and SHX unifont/bigfont resources. Temporary number on the
# CAD-ADV-11 branch.
SCHEMA_WITH_SHX_FONTS = 184
# docs/adr/1126 §2–§3: the project's named table styles (`settings.tableStyles`) and a table's `tableStyle`.
# Temporary number on the CAD-ADV-12 branch.
SCHEMA_WITH_TABLE_STYLES = 185
SCHEMA_WITH_DIMENSION_TEXT_STYLES = 186
SCHEMA_WITH_LEADER_TEXT_STYLES = 187
# docs/adr/1200 §2: a map project's work structure (`settings.mapWork`).
SCHEMA_WITH_MAP_WORK = 188
# docs/adr/1260: the topology quality profile and an exception's decision, reason, rule version and scope.
SCHEMA_WITH_TOPOLOGY_REVIEWS = 189
# docs/adr/1129: the standards findings the project accepts with a reason (`settings.standardExceptions`).
SCHEMA_WITH_STANDARD_EXCEPTIONS = 190
# docs/adr/0977: a road project's grades (cross slopes, superelevation, a culvert's fall, a pad's grade, a benched
# ground's slope) as rise over run; an older file's are percent and are divided by 100 as they are read.
SCHEMA_WITH_ROAD_GRADES = 191
# docs/adr/0979: an alignment PI's `ove`, an ove clothoid into the next PI's curve.
SCHEMA_WITH_ROAD_OVE = 192
# docs/adr/1201 §1: a map work item's file keeps its path from the project file's folder (`relative`).
SCHEMA_WITH_MAP_WORK_RELATIVE = 193
# docs/adr/1340 §5: a map project's GNSS archive (`settings.mapSurvey`).
SCHEMA_WITH_MAP_SURVEY = 194
# docs/adr/1520: a map project's terrain surfaces (`settings.road` holding `surfaces` only).
SCHEMA_WITH_MAP_SURFACES = 195
# docs/adr/1560: a terrain surface's edits (`settings.road.surfaces[].edits`).
SCHEMA_WITH_SURFACE_EDITS = 196
# docs/adr/1580: a map project's graded pads (`settings.road.platforms`).
SCHEMA_WITH_MAP_PLATFORMS = 197
# Schema 198 (docs/adr/1720): a map project's drawings kept with their sources' stamps (`settings.road.drawings`).
SCHEMA_WITH_MAP_DRAWINGS = 198
# Schema 199 (docs/adr/1740): a GNSS archive's baselines, known points and network adjustments, and its points made by a
# network (`settings.mapSurvey`).
SCHEMA_WITH_GNSS_NETWORK = 199
# Docs/adr/0985: an alignment's design speed and a PI's own, km/h.
SCHEMA_WITH_ROAD_SPEED = 200
# Docs/adr/1028: an alignment's places beyond its start and its end.
SCHEMA_WITH_ROAD_PLACES = 201
# Docs/adr/1029: a cloud record's vertical system, as its files name it.
SCHEMA_WITH_ROAD_CLOUD_HEIGHTS = 202
# Docs/adr/1032: a cloud record's heights, the clouds' as the call said them and the project's.
SCHEMA_WITH_ROAD_CLOUD_CONVERSIONS = 203
# Docs/adr/1041: a volume approval's sources and algorithm, what its figures were computed from.
SCHEMA_WITH_ROAD_APPROVAL_SOURCES = 204
# Schema 205: two surfaces' cut and fill zones kept as a drawing (docs/adr/1840).
SCHEMA_WITH_CUTFILL_DRAWINGS = 205
# Schema 206: a map work item's approval stamp and derivations from an item without a file (docs/adr/2080).
SCHEMA_WITH_WORK_STAMPS = 206
# Schema 207: a GNSS archive's known point's own velocity, Earth-centred X, Y, Z in m/yr (docs/adr/2520).
SCHEMA_WITH_KNOWN_VELOCITIES = 207
# Schema 208: a constraint naming a boundary edge (`boundary`: part, ring, index), the map bond: a distance from a
# straight segment or another boundary edge to it (docs/adr/2580).
SCHEMA_WITH_BOUNDARY_BONDS = 208
# Schema 209: a road drawing's record keeps the command's version that drew it (`version`) and the drawing's revision
# its write made (`revision`, decimal digits) (docs/adr/2840).
SCHEMA_WITH_DRAWING_PROVENANCE = 209
# Schema 210: a map work item's approval keeps its objects' digests (`approvedObjects`: [persistent id, object digest]
# by id, the list its `approved` stamp is the SHA-256 of) (docs/adr/2880).
SCHEMA_WITH_APPROVED_OBJECTS = 210
# Schema 211: a map work item's approval keeps its objects' parts' digests (`approvedParts`: geometry, attributes, layer
# and look, 16 hex digits each, one to one with `approvedObjects`) (docs/adr/3280).
SCHEMA_WITH_APPROVED_PARTS = 211
# Schema 212: a utility network's pipe run profile kept as a drawing, the network its source (docs/adr/3560).
SCHEMA_WITH_PIPE_PROFILE_DRAWINGS = 212
# Schema 213: a map work item's approval keeps its objects' values (`approvedValues`: each the text its object digest is
# the SHA-256 of, one to one with `approvedObjects`, at most 4 MiB together) (docs/adr/3680).
SCHEMA_WITH_APPROVED_VALUES = 213
MAX_APPROVED_VALUES_BYTES = 4 * 1024 * 1024
# Schema 214: a terrain surface's edit that pastes another surface of the project (`{"op": "paste", "terrain": <id>}`)
# (docs/adr/3920).
SCHEMA_WITH_SURFACE_PASTES = 214
# Schema 215: a review note records a decision a command took on a reviewer's word (`decision`: its command,
# candidate, source, accept, class, fields, reject and asset) (docs/adr/4140).
SCHEMA_WITH_REVIEW_DECISIONS = 215
# Schema 216: the parcel register (`settings.parcelRegister`): documents, boundaries and parcels whose rings are chains
# of boundaries (docs/adr/4220).
SCHEMA_WITH_PARCEL_REGISTER = 216
# Docs/adr/8012: the project's plan cut height, the height its plans are cut at.
SCHEMA_WITH_PLAN_CUT = 217
# Docs/adr/8013: how the project's plan lines are weighted (lineGroups: own, byScale).
SCHEMA_WITH_LINE_GROUPS = 218
# Docs/adr/8027: a tag framed by an ellipse round its first line (a room's number, Mimarlar Odası's).
SCHEMA_WITH_ELLIPSE_TAGS = 219
# Docs/adr/8028: a door or window type's joinery code (openingTypes[].code) and a tag naming it or an opening's size.
SCHEMA_WITH_OPENING_CODES = 220
# Docs/adr/8029: a units schedule's Planlı Alanlar İmar Yönetmeliği 4 areas.
SCHEMA_WITH_PAIY_AREAS = 221
# Docs/adr/8030: the parcel's zoning (arch.zoning) and a brief's floor area ratio count (briefs[].emsal).
SCHEMA_WITH_ZONING = 222
# Docs/adr/8031: kat irtifakı: annexes (kind annex, annexOf), a unit's nature and value factor (landFactor), the land
# shares' whole (program.landTotal) and a units schedule's kat irtifakı fields.
SCHEMA_WITH_LAND_SHARES = 223
# Docs/adr/8032: the site plan (arch.site: the parcel, its edges' kinds and setbacks, ±0.00's elevation, the setback
# line).
SCHEMA_WITH_SITE_PLAN = 224
# Docs/adr/8034: the municipality's regulation the audit reads (arch.localRules).
SCHEMA_WITH_LOCAL_RULES = 225
# Docs/adr/8035: the building's sprinkler system (arch.sprinklers).
SCHEMA_WITH_SPRINKLERS = 226
# Docs/adr/8036: Otopark and Sığınak hesabı (a table's source parking, shelter).
SCHEMA_WITH_PROVISION_TABLES = 227
# Docs/adr/8038: Mahal listesi (a space's finishes sill, stair, railing; a spaces schedule's room list columns).
SCHEMA_WITH_ROOM_LIST = 228
# Docs/adr/8038: a door or window type's frame and leaves and its U value (openingTypes[].material, uValue).
SCHEMA_WITH_OPENING_SPECS = 229
# Docs/adr/8039: a door's or window's own phase (an opening's `phase`).
SCHEMA_WITH_OPENING_PHASES = 230
# Docs/adr/8039 §5: the Tadilat projesi view (`renovation`), the project's phaseView or a recipe's phase.
SCHEMA_WITH_RENOVATION_VIEW = 231
# Docs/adr/8040 §2: a slab's layers besides its structure (a slab's `layers`: kaplama, şap, yalıtım over it, sıva under).
SCHEMA_WITH_SLAB_LAYERS = 232
# Docs/adr/8040 §3: a room's floor offset (`floorOffset`, Döşeme kot farkı) and asma tavan (`suspendedCeiling`).
SCHEMA_WITH_ROOM_HEIGHTS = 233
# Docs/adr/8041 §1: beams (`beam`), the drawing's only.
SCHEMA_WITH_BEAMS = 234
# Docs/adr/8041 §2: a column's material (`material` of a column).
SCHEMA_WITH_COLUMN_MATERIAL = 235
# Docs/adr/8041 §3: a beam's role (`role`: lintel, bond beam) and its base over its storey's floor (`baseOffset`).
SCHEMA_WITH_BEAM_ROLES = 236
# Docs/adr/8044 §1: roofs (`roof`), the drawing's only.
SCHEMA_WITH_ROOFS = 237
# Docs/adr/8044 §6: a roof's chimneys, vents and windows (`parts` of a roof).
SCHEMA_WITH_ROOF_PARTS = 238
# Docs/adr/8044 §8: a roof's gutter and snow guard (`gutter`, `snowGuard` of a roof).
SCHEMA_WITH_ROOF_EDGES = 239
# Docs/adr/8044 §8: a roof's downpipes (`downpipe` among its parts' kinds).
SCHEMA_WITH_ROOF_DOWNPIPES = 240
# Docs/adr/8045 §1: a balanced stair's winders (`winders` of a stair).
SCHEMA_WITH_STAIR_WINDERS = 241
# Docs/adr/8045 §3: free-standing railings (`railing`), the drawing's only.
SCHEMA_WITH_RAILING_OBJECTS = 242
# Docs/adr/8049 §2: a constraint naming a straight grid's line (`grid`), an architectural bond's part as a wall's line.
SCHEMA_WITH_GRID_BONDS = 243
# Docs/adr/8049 §3: a constraint naming a column's side (`columnSide`: side 0–3), a line as a wall's.
SCHEMA_WITH_COLUMN_SIDE_BONDS = 244
# Docs/adr/8050: a room module's columns, stairs, ramps, slabs and room separators, and its kitchen runs (`runs` of a
# module, its recipes; of an instance, its runs' ids).
SCHEMA_WITH_MODULE_SCOPE = 245
# Harita's schemas, written as 238–245 on map-cad-bitir beside Mimari's own on main, follow Mimari's from 246 (the
# merge of 12 November 2026).
# Docs/adr/4740: a sheet's contour lines kept as a drawing (`road.terrains.sheetcontours`), a layer as a drawing's source
# (`layer`), and drawing again whole (`road.rebuildWhole`).
SCHEMA_WITH_SHEET_CONTOUR_DRAWINGS = 246
# Docs/adr/4880: a map work item's typed layers' profile (`profile`: a data profile's name and its classes).
SCHEMA_WITH_WORK_PROFILES = 247
# Docs/adr/4920: a GNSS archive's baseline sessions with their cross-correlations (`baselineSessions`), an adjustment's
# sessions, the known points' place limits kept with their source (`tolerance`) and a network point's velocity.
SCHEMA_WITH_GNSS_SESSIONS = 248
# Docs/adr/5020: the parcel register's stated lengths (`lengths`), drafts (`drafts`) and a document's approval
# (`approval`).
SCHEMA_WITH_PARCEL_DRAFTS = 249
# Docs/adr/5040: a zoning plan's kept symbol choices and plan change drafts (`settings.zoningPlan`).
SCHEMA_WITH_ZONING_DRAFTS = 250
# Docs/adr/5100: a point cloud file's place in the drawing, kept without writing the file (`pose`).
SCHEMA_WITH_CLOUD_POSES = 251
# Docs/adr/5200: the adjustments the project keeps (`surveyAdjustments`).
SCHEMA_WITH_KEPT_ADJUSTMENTS = 252
# Docs/adr/5220: the reviews the project keeps of its monitoring jobs (`monitoringReviews`).
SCHEMA_WITH_MONITORING_REVIEWS = 253
# Docs/adr/8054 §10: the payload root's module versions (`modules`): each module's and each .kek extension's own
# version of the data it adds, before `version` and the document.
SCHEMA_WITH_MODULE_VERSIONS = 254
# Usage review UR-003: the layer each annotation tool draws on (`toolLayers`).
SCHEMA_WITH_TOOL_LAYERS = 255
# docs/adr/9198: a layer's or group's place on the mobile clients (`mobile`: `edit` or `hide`).
SCHEMA_WITH_LAYER_MOBILE = 256
# docs/adr/9314: a text linked to a point without a scale (`labelOf` alone), the point's name that moves with it.
SCHEMA_WITH_NAME_LINKS = 257
# The modules a root's `modules` may name: their names for people and the version of their data this reader knows
# (0: not raised). A newer one, an unknown module or an extension's data is a newer KentOS's file.
# GIS 1 (docs/adr/8057 §15): a layer's derivation names the extension whose tool made it and where its code ran.
GIS_WITH_EXTENSION_DERIVATIONS = 1
# GIS 2 (docs/adr/9101 §3): a data layer (`data` of a layer node), a table drawn as it is now, its rows not in the file.
GIS_WITH_DATA_LAYERS = 2
# GIS data 3 (docs/adr/9104 §2): the settings' `editGrouping`, how the data layers' edit sessions go together.
GIS_WITH_EDIT_GROUPING = 3
# GIS data 4 (docs/adr/9105 §4): a layer's `classCounts`, the tree saying how many objects it and its classes hold.
GIS_WITH_CLASS_COUNTS = 4
# GIS data 5 (docs/adr/9114 §1): a data layer whose rows are texts (`text` of a data layer).
GIS_WITH_TEXT_TABLES = 5
# GIS data 6 (docs/adr/9135): a relation by a parent key (`parentKey` of a relation).
GIS_WITH_RELATION_KEYS = 6
# GIS data 7 (docs/adr/9192): where a layer's objects were copied from (`origin` of a layer node).
GIS_WITH_LAYER_ORIGINS = 7
ARCH_WITH_BLOCK_ELEMENTS = 2
# Architecture data 3 (docs/adr/8070 §7): a curtain wall's grid (`curtain` of a wall).
ARCH_WITH_CURTAINS = 3
# A curtain grid's least and largest spacing and its frame's face when none is written, metres.
CURTAIN_SPACING = (0.3, 10.0)
CURTAIN_FRAME = 0.05
ARCH_WITH_COVERINGS = 5
ARCH_WITH_SLAB_EDGE_BINDINGS = 36
ARCH_WITH_CEILING_RECIPE = 37
ARCH_WITH_ELECTRIC_APPLIANCES = 38
ARCH_WITH_CASEWORK_PLACEMENT = 39
# Architecture data 40 (docs/adr/8172): a footing, a beam of a pad or strip footing role (`padFooting`, `stripFooting`).
ARCH_WITH_FOOTINGS = 40
# Architecture data 41 (docs/adr/8172 §6): a raft, a slab of the raft role (`raft`).
ARCH_WITH_RAFTS = 41
# Architecture data 42 (docs/adr/8173): a profile, a beam's band covering a wall (`covering`).
ARCH_WITH_PROFILES = 42
# Architecture data 43 (docs/adr/8174): the site's natural and graded ground, each its survey's layers.
ARCH_WITH_GROUND = 43
# Architecture data 44 (docs/adr/8176): the plan's colour plan (`colorPlan`, its scheme).
ARCH_WITH_COLOR_PLAN = 44
# Architecture data 45 (docs/adr/8178): a mass (`mass`), a massing study's prism, the drawing's only.
ARCH_WITH_MASSES = 45
MODULE_VERSIONS = {"arch": ("mimari", ARCH_WITH_MASSES), "gis": ("CBS", GIS_WITH_LAYER_ORIGINS), "map": ("harita", 0),
                   "road": ("yol", 0)}
# The plan cut height's range in metres (docs/adr/8012).
CUT_HEIGHT_RANGE = (0.3, 3.0)
def grades_from_percent(road):
    """A road project's settings written before schema 191 (docs/adr/0977): its grades were percent, each is divided
    by 100 (the same IEEE division KentOS makes). Anything not shaped as expected is left for the checks to refuse."""
    if not isinstance(road, dict):
        return road
    road = copy.deepcopy(road)

    def scale(o, k):
        if isinstance(o, dict) and isinstance(o.get(k), (int, float)) and not isinstance(o.get(k), bool):
            o[k] = o[k] / 100

    def items(o, k):
        x = o.get(k) if isinstance(o, dict) else None
        return [i for i in x if isinstance(i, dict)] if isinstance(x, list) else []

    for t in items(road, "templates"):
        for side in (t.get("left"), t.get("right")):
            for c in items(side, "components"):
                scale(c, "slope")
            for b in ("bench", "fillBench"):
                scale(side.get(b) if isinstance(side, dict) else None, "fall")
    for d in items(road, "superelevations"):
        scale(d, "normalLeft")
        scale(d, "normalRight")
        m = d.get("method")
        for c in items(m, "curves"):
            scale(c, "rate")
        for r in items(m, "rows"):
            scale(r, "left")
            scale(r, "right")
    for c in items(road, "culverts"):
        scale(c, "slope")
    for p in items(road, "platforms"):
        scale(p, "grade")
    for v in items(road, "volumes"):
        scale(v.get("bench"), "slope")
    return road


SHX_FORMS_164 = (b"AutoCAD-86 shapes 1.0\r\n\x1a", b"AutoCAD-86 shapes 1.1\r\n\x1a")
SHX_FONT_FORMS = (b"AutoCAD-86 unifont 1.0\r\n\x1a", b"AutoCAD-86 bigfont 1.0\r\n\x1a")
MAX_CELL_LINES = 20  # docs/adr/1030 §7: the most lines a cell runs to
SCHEMA_WITH_INSTANCE_STOREYS = 155
SCHEDULE_UNIT_FIELDS = ("unitKind", "building", "wing", "recordedArea", "shareWeight")
UNIT_KINDS = ("unit", "common", "outdoor")
MATERIAL_ID = re.compile(r"[a-z0-9-]{1,64}")
MATERIAL_CATEGORIES = ("structure", "insulation", "finish", "membrane", "other")
# Schema 149 (docs/adr/0788; provisional): a project's design option sets (`options` of its architectural settings)
# and a view recipe's chosen options.
SCHEMA_WITH_OPTIONS = 149
MODULE_KINDS = ("wall", "opening", "space", "insert", "dimension", "tag", "text")
# Schema 245 (docs/adr/8050): a module's columns, stairs, ramps, slabs and room separators (a polyline with its role).
MODULE_SCOPE_KINDS = ("column", "stair", "ramp", "slab", "polyline")
RECIPE_CATEGORIES = ("dimensions", "tags", "texts", "hatches", "blocks", "spaces", "grids", "viewmarks")
RECIPE_PHASES = ("all", "existing", "demolition", "proposed")
SCHEDULE_PROGRAM_FIELDS = ("unit", "target", "targetDiff")
# Schema 143 (docs/adr/0777): revolving, pocket and folding doors (their operations, up to 4 wings and 6 panels), a sliding
# door's track and overlap, their construction's fields and a schedule's operation, leaves, drum and pocket columns;
# written only when one is. (141 and 142 are other features' numbers.)
SCHEMA_WITH_SPECIAL_DOORS = 144
SPECIAL_OPERATIONS = ("revolving", "pocket", "folding")
SPECIAL_TYPE_FIELDS = ("drum", "overlap", "track", "bothSides", "lip")
SCHEDULE_SPECIAL_FIELDS = ("operation", "leaves", "drum", "pocket")
# Schema 150 (docs/adr/0792): three- and four-leaf sliding doors and windows (`leaves` 3–4 on `slide`), their tracks
# (`build.tracks`, 2 or 3), a four-leaf one parting to both jambs (`build.bothSides`) and a schedule's `tracks` and
# `panels` columns; written only when one is.
SCHEMA_WITH_MULTI_SLIDE = 150
MULTI_SLIDE_TYPE_FIELDS = ("tracks",)
SCHEDULE_MULTI_SLIDE_FIELDS = ("tracks", "panels")
MAX_TABLE_CONSTRAINTS = 256
MAX_CHECK_SQL = 8000
MAX_CONSTRAINT_NAME = 256


def table_constraints_problem(checks, uniques):
    """What is wrong with a link's constraints (docs/adr/0755 §1): at most 256 of each, a CHECK's text not blank, not
    padded and at most 8000 characters, names and columns' names not blank, not padded, not long, without a control
    character, a unique constraint with a column and each column once."""
    def bad(n):
        return not n.strip() or n.strip() != n or len(n) > MAX_CONSTRAINT_NAME or any(
            unicodedata.category(ch) == "Cc" for ch in n)

    def columns(cs, need):
        if need and not cs:
            return "sütunu yok"
        if len(cs) > MAX_TABLE_CONSTRAINTS:
            return "çok sütunu var"
        if any(bad(c) for c in cs):
            return "sütunlarından birinin adı boş, çok uzun ya da denetim karakteri taşıyor"
        if len(set(cs)) != len(cs):
            return "bir sütunu iki kez geçiyor"
        return None

    if len(checks) > MAX_TABLE_CONSTRAINTS or len(uniques) > MAX_TABLE_CONSTRAINTS:
        return f"en çok {MAX_TABLE_CONSTRAINTS} CHECK ve {MAX_TABLE_CONSTRAINTS} tekil kısıt tutulur"
    for i, c in enumerate(checks, 1):
        if "name" in c and bad(c["name"]):
            return f"{i}. CHECK kısıtı: adı boş, çok uzun ya da denetim karakteri taşıyor"
        if not c["sql"].strip() or c["sql"].strip() != c["sql"] or len(c["sql"]) > MAX_CHECK_SQL:
            return f"{i}. CHECK kısıtı: metni boş, başında ya da sonunda boşluk var ya da {MAX_CHECK_SQL} karakteri aşıyor"
        why = columns(c["columns"], False)
        if why:
            return f"{i}. CHECK kısıtı: {why}"
    for i, u in enumerate(uniques, 1):
        if "name" in u and bad(u["name"]):
            return f"{i}. tekil kısıt: adı boş, çok uzun ya da denetim karakteri taşıyor"
        why = columns(u["columns"], True)
        if why:
            return f"{i}. tekil kısıt: {why}"
    return None
MAX_MADE = 1000
MAX_REFERS_NAME = 256
MAX_PROJECT_PROFILE_FILES = 256
MAX_PROFILE_TEXT_BYTES = 4 * 1024 * 1024
PROFILE_NAME = re.compile(r"[a-z0-9-]{1,64}")
# Rust's `char::is_whitespace`, the Unicode White_Space property: what a text of nothing but is blank.
WHITE_SPACE = frozenset(
    "\u0009\u000a\u000b\u000c\u000d\u0020\u0085\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006"
    "\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000"
)
COLUMN_ANCHORS = ("center", "left", "right", "bottom", "top", "bottomLeft", "bottomRight", "topLeft", "topRight")
MAX_SLAB_THICKNESS = 5.0
MAX_SLAB_OFFSET = 100.0
MAX_SLAB_EDGE = 2.0
MAX_SLAB_MATERIAL = 120
LEVEL_VIEWS = ("all", "active", "below")
RECESS_FORMS = ("niche", "flue")
MAX_RECESS_DEPTH = 10.0
MAX_GEOREF_CRS = 16 * 1024
# The most bytes a base's field records take decoded, and the most vertex hashes a record keeps.
MAX_FIELD_BASE_BYTES = 8 * 1024 * 1024
MAX_BASE_VERTICES = 128
# A base's rows: 16 bytes of lasting id, the layer's 8-byte hash and the table's, at most this many.
BASE_ROW = 32
MAX_BASE_ROWS = 200_000
GEOREF_METHODS = ("helmert", "affine", "projective", "poly2", "poly3", "thinPlate")
# The fewest control points each method is fitted to.
GEOREF_NEED = {"helmert": 2, "affine": 3, "projective": 4, "poly2": 6, "poly3": 10, "thinPlate": 3}
MAX_GEOREF_POINTS = 1000
MAX_GEOREF_NAME = 64
MAX_XREF_PATHS = 64
MAX_XREF_PATH = 1024
SPACE_METHODS = ("net", "centerline", "gross")
SPACE_MAX_POINTS = 10_000
# A wall's bounds (kentos_contracts::arch).
WALL_MAX_POINTS = 10_000
WALL_MAX_COMPONENTS = 16
WALL_MAX_WIDTH = 100.0
WALL_DETAILS = ("schematic", "standard", "detailed")
ARCH_PHASES = ("existing", "demolish", "new", "temporary")
ARCH_STATUSES = ("proposed", "approved", "underConstruction", "built")
ARCH_DISCIPLINES = ("architecture", "structure", "mechanical", "electrical", "plumbing", "landscape", "interior")
# A definition opens into at most a million pieces (kentos_contracts::blocks::MAX_BLOCK_PIECES, docs/adr/0316 §4).
MAX_BLOCK_PIECES = 1_000_000
# A pattern has at most 12 elements (a LIN file's limit, kentos_contracts::MAX_PATTERN_ELEMENTS).
MOST_PATTERN_ELEMENTS = 12
# From schema 181 (docs/adr/1001 §1) a drawing keeps up to 256 (a DXF/DWG LTYPE's).
MOST_STORED_PATTERN_ELEMENTS = 256
# An associative array holds 2 to 10 000 places (kentos_contracts::ARRAY_PLACES_MAX).
ARRAY_PLACES_MAX = 10_000
# A named view's bounds (kentos_contracts::cad_views): a middle within 10 000 km, a width and a height above 0 and at
# most 20 000 km, a twist in [0, 2π), at most 100 named, a name trimmed, 1 to 64 characters, no control characters.
MOST_VIEW_SIZE = 2.0e7
MOST_NAMED_VIEWS = 100
# A UCS's bounds (kentos_contracts::cad_ucs): an origin within 10 000 km, an angle in [0, 2π), at most 100 named, a name
# trimmed, 1 to 64 characters, no control characters.
UCS_REACH = 1.0e7
MOST_NAMED_UCS = 100
MOST_UCS_NAME = 64
LOOK_PARTS = ("color", "lineType", "lineWeight", "transparency")
# A NURBS curve's bounds (kentos_contracts::nurbs).
NURBS_MAX_DEGREE = 11
NURBS_MAX_POINTS = 100_000
# The request ledger's bounds (kentos_contracts::command_call).
REQUEST_LEDGER = 256
REQUEST_ANSWER_LIMIT = 64 * 1024
# A reference's places and how many numbers (part, ring, index) each has; the codes of a broken one
# (kentos_contracts::subref).
SUBREF_PLACES = {"node": 1, "start": 0, "end": 0, "center": 0, "vertex": 3, "mid": 3, "along": 3}
SUBREF_INDEX_LIMIT = 10_000_000
SUBREF_BROKEN = ("object_gone", "kind_changed", "no_such_place", "vertex_gone", "ambiguous", "piece_gone")
# A block path's most levels (the block core's MAX_DEPTH, docs/adr/0263 §3).
SUBREF_PATH_DEPTH = 16
# Address data's bounds and levels (kentos_contracts::address).
ADDRESS_LOCATOR_LIMIT = 16
ADDRESS_MIN_SCORES = (50, 100)
ADDRESS_REACH_LIMIT = 10_000.0
AREA_LEVELS = ("neighbourhood", "district", "province")
# A composition's bounds and modes (kentos_contracts::layer_compose); `normal` is never written.
MAX_MASK_SIZE = 10.0
MAX_MASK_TARGETS = 64
BLEND_MODES = ("multiply", "screen", "overlay", "darken", "lighten", "colorDodge", "colorBurn", "hardLight", "softLight", "difference", "exclusion", "addition")
# Attachments' and actions' bounds (kentos_contracts::attachment, ::layer_info).
MAX_ATTACHMENTS = 64
MAX_ATTACHMENT_NAME = 256
MAX_ATTACHMENT_NOTE = 1000
MAX_ATTACHMENT_LINK = 4096
MAX_ACTIONS = 32
MAX_ACTION_NAME = 100
MAX_ACTION_TARGET = 4096
MAX_CARD_TITLE = 1000
MAX_CARD_TEXT = 10000
MAX_CARD_FIELDS = 200
# A dataset's bounds (kentos_contracts::raster).
MAX_DATASET_NAME = 256
MAX_DATASET_DIMS = 8
MAX_DIM_VALUES = 100_000
# The label engine's bounds (kentos_contracts::labels).
LABEL_CLASSES_MAX = 64
LABEL_EXPRESSION_MAX = 10_000
LABEL_NAME_MAX = 100
LABEL_WORDS_MAX = 500
LABEL_PINS_MAX = 64
# A filter's bounds (kentos_contracts::layer_filter).
FILTER_EXPRESSION_MAX = 10_000
FILTER_OBJECTS_MAX = 100_000
# A time setting's field names and a scenario's note (kentos_contracts::temporal).
TIME_FIELD_MAX = 64
SCENARIO_NOTE_MAX = 500
# Networks' bounds and names (kentos_contracts::network).
NETWORK_KINDS = ("road", "utility")
NETWORK_CONNECTS = ("ends", "vertices")
JUNCTION_ROLES = ("junction", "source", "valve")
NETWORK_COST_KINDS = ("speed", "field")
DIRECTION_KINDS = ("both", "digitized", "field")
U_TURNS = ("allowed", "deadEnds", "never")
SUBNETWORK_REACHES = ("downstream", "connected")
# Map services' bounds and names (kentos_contracts::service).
SERVICE_KINDS = ("xyz", "wms", "wmts", "ogcTiles", "arcgis", "google", "vector")
FEED_KINDS = ("wfs", "ogcFeatures", "arcgis", "geojson")
AUTH_KINDS = ("none", "query", "header", "basic", "bearer", "arcgis", "oauth2", "google")
GOOGLE_MAP_TYPES = ("roadmap", "satellite", "terrain", "hybrid")
WMS_VERSIONS = ("1.1.1", "1.3.0")
WFS_VERSIONS = ("1.0.0", "1.1.0", "2.0.0")
MAX_SERVICE_URL = 4096
MAX_SERVICE_LAYERS = 64
MAX_TILE_MATRICES = 40
MAX_SERVICE_PARAMS = 32
MAX_SUBDOMAINS = 16
MAX_ZOOM = 30
MAX_FEED_LIMIT = 500_000
MAX_CONNECTIONS = 256
MAX_AUTH_NAMES = 8
# A point cloud's bounds (kentos_contracts::pointcloud): its files, a path's or an address's letters, a point's size,
# its opacity; its files' formats, looks, units (px is the field's absence) and shapes (round is the field's absence).
MAX_CLOUD_SOURCES = 4096
MAX_CLOUD_PATH = 4096
MIN_POINT_SIZE = 0.5
MAX_POINT_SIZE = 32.0
MIN_CLOUD_OPACITY = 0.1
MAX_CLOUD_OPACITY = 1.0
CLOUD_FORMATS = ("las", "laz", "copc", "xyz")
CLOUD_RENDERS = ("rgb", "classification", "elevation", "intensity", "returns", "single")
# The project's annotation heights by kind (docs/adr/0205 §1): each on paper, over 0 and at most 100 mm.
ANNOTATION_KINDS = ("text", "leader", "dimension", "table", "coordinate", "station", "measure")
MAX_ANNOTATION_MM = 100.0
# A leader's arrowhead's size, times its note's height (docs/adr/0205 §7).
MIN_LEADER_ARROW = 0.1
MAX_LEADER_ARROW = 10.0
LINE_TYPES = ("continuous", "dashed", "dashdot", "dotted")
# The topology rules' kinds (docs/adr/0202 §1): whether each is between two layers and what value it takes.
TOPOLOGY_KINDS = {
    "mustNotOverlap": (False, None),
    "mustNotHaveGaps": (False, None),
    "mustNotHaveSlivers": (False, "length"),
    "mustNotHaveDuplicates": (False, None),
    "mustNotHaveDangles": (False, None),
    "mustNotHaveShortEdges": (False, "length"),
    "mustNotHaveSmallAngles": (False, "angle"),
    "mustBeValid": (False, None),
    "mustNotHaveMissingVertices": (False, None),
    "mustNotOverlapWith": (True, None),
    "mustBeCoveredBy": (True, None),
    "boundaryMustBeCoveredBy": (True, None),
    "mustBeOnEndOf": (True, None),
}
# A picture's bounds (kentos_contracts::image): its opacity, its clip's corners, a side (m), a linked file's letters.
MIN_IMAGE_OPACITY = 0.1
MAX_IMAGE_OPACITY = 1.0
MAX_CLIP_CORNERS = 10_000
MAX_IMAGE_SIZE = 1e7
MAX_IMAGE_PATH = 4096
# A raster's bounds (kentos_contracts::raster): a side (pixels), its bands, a linked file's letters, its opacity; its
# samples, looks, stretches (none is the field's absence), resamplings (bilinear is the field's absence) and ramps.
MAX_RASTER_SIDE = 4_000_000
MAX_RASTER_BANDS = 255
MAX_RASTER_PATH = 4096
MIN_RASTER_OPACITY = 0.1
MAX_RASTER_OPACITY = 1.0
RASTER_SAMPLES = ("u8", "i8", "u16", "i16", "u32", "i32", "f32", "f64")
RASTER_RENDERS = ("rgb", "gray", "palette", "ramp", "hillshade", "rampShade")
RASTER_STRETCHES = ("minMax", "percent", "manual")
RASTER_RESAMPLINGS = ("nearest",)
RASTER_RAMPS = ("Gri", "Arazi", "Spektral", "Viridis", "Mavi-kırmızı", "Sıcaklık")
HATCH_TYPES = ("solid", "lines", "cross", "pattern", "gradient")
GRADIENT_SHAPES = ("linear", "cylinder", "spherical")
# A pattern's bounds (kentos_contracts::hatch): families, dashes a family, its name's letters, a number; a tie's objects.
MAX_PATTERN_LINES = 64
MAX_PATTERN_DASHES = 16
MAX_PATTERN_NAME = 64
MAX_PATTERN_SIZE = 1e6
MAX_ASSOC_OBJECTS = 100_000
DRAWING_FONTS = ("barlow", "arimo", "overpass", "quicksand", "architects-daughter", "courier-prime", "plex-mono")
DIMENSION_ARROWS = ("closed", "open", "dot", "none")
MAX_OBLIQUE = 85.0
MAX_DIMENSION_RATIO = 100.0
MAX_DIMENSION_DECIMALS = 8
MAX_AFFIX = 32
MAX_STYLE_NAME = 64
MAX_STYLE_MM = 1000.0
# A multi-line text's line spacing's bounds (docs/adr/0205).
MIN_LINE_SPACING = 0.25
MAX_LINE_SPACING = 4.0
REGISTRY_DATUMS = ("TUREF", "ED50", "WGS84")
# The kinds a layer may keep to; `endpoint` brings the quadrants with it, so `quadrant` is none of them.
LAYER_SNAP_KINDS = ("endpoint", "midpoint", "center", "node", "intersection", "perpendicular", "tangent", "nearest", "centroid", "extension", "parallel", "grid")
# A dimension's kinds; schema 9 added the last five.
DIMENSION_STYLES = ("aligned", "linear", "angular", "radius", "diameter", "ordinate", "arcLength", "jogged", "azimuth", "slope",
                    "centerMark", "centerLine", "elevation")
# A leader's arrowheads (spec §6.6); the filled arrow is the field's absence, no value. Schema 30 added the common
# others (docs/adr/0205 §7).
LEADER_ARROWS = ("open", "dot", "none")
LEADER_ARROWS_30 = LEADER_ARROWS + ("closed", "open30", "open90", "dotSmall", "dotBlank", "oblique", "archTick", "boxFilled", "boxBlank", "datumFilled")
# A table's bounds (kentos_contracts::table): rows, columns, cells, a cell's letters, a size (m), a source's objects.
MAX_TABLE_ROWS = 10_000
MAX_TABLE_COLUMNS = 100
MAX_TABLE_CELLS = 100_000
MAX_CELL_LETTERS = 1000
MAX_TABLE_SIZE = 1e6
MAX_SOURCE_OBJECTS = 100_000
# A table's columns' alignments and its lines (spec §6.6); all lines is the field's absence, no value.
TABLE_ALIGNS = ("left", "center", "right")
TABLE_GRIDS = ("outer", "rows", "none")
# A text's alignments (spec §6.6); the left of the baseline is the field's absence, no value.
TEXT_ALIGNS = ("baselineCenter", "baselineRight", "bottomLeft", "bottomCenter", "bottomRight", "middleLeft", "middleCenter", "middleRight", "topLeft", "topCenter", "topRight")
# The widest a text's letters may be drawn, times their width.
MAX_WIDTH_FACTOR = 100.0
MAX_BLOCK_DEPTH = 16
def field_records_ok(raw, count):
    """Whether `raw` is `count` whole field records (docs/adr/0553 §1): two 8-byte shape hashes, a flag byte (1:
    attributes, 2: vertices), a 2-byte attribute count and that many (4-byte name hash, 8-byte value hash) in strictly
    rising name hash order, a 2-byte vertex count (at most 128) and that many 4-byte hashes in strictly rising order;
    what a flag does not name is empty."""
    at = 0

    def take(n):
        nonlocal at
        if at + n > len(raw):
            raise ValueError
        part = raw[at:at + n]
        at += n
        return part

    try:
        for _ in range(count):
            take(16)
            flags = take(1)[0]
            if flags & ~3:
                return False
            na = int.from_bytes(take(2), "big")
            names = [int.from_bytes(take(12)[:4], "big") for _ in range(na)]
            nv = int.from_bytes(take(2), "big")
            if nv > MAX_BASE_VERTICES:
                return False
            vertices = [int.from_bytes(take(4), "big") for _ in range(nv)]
            if any(a >= b for a, b in zip(names, names[1:])) or any(a >= b for a, b in zip(vertices, vertices[1:])):
                return False
            if (not flags & 1 and na) or (not flags & 2 and nv):
                return False
    except ValueError:
        return False
    return at == len(raw)


SCHEMAS = (DOCUMENT_VERSION, SCHEMA_WITH_LINE_WEIGHTS, SCHEMA_WITH_ELEVATIONS, SCHEMA_WITH_PARTS, SCHEMA_WITH_BLOCKS, SCHEMA_WITH_TEXT_EXTRAS, SCHEMA_WITH_LEADERS, SCHEMA_WITH_DIMENSIONS, SCHEMA_WITH_LAYER_SNAP, SCHEMA_WITH_DRAWING_UNIT, SCHEMA_WITH_SECOND_SRID, SCHEMA_WITH_CUSTOM_CRS, SCHEMA_WITH_SURVEY, SCHEMA_WITH_TRAVERSE_TOLERANCES, SCHEMA_WITH_GROUND, SCHEMA_WITH_LINE_PARTS, SCHEMA_WITH_LINKED_TEXTS, SCHEMA_WITH_LAYER_STATES, SCHEMA_WITH_PARAGRAPHS, SCHEMA_WITH_STYLES, SCHEMA_WITH_TABLES, SCHEMA_WITH_HATCH_PATTERNS, SCHEMA_WITH_IMAGES, SCHEMA_WITH_TEXT_PATHS, SCHEMA_WITH_LAYER_FIELDS, SCHEMA_WITH_TOPOLOGY, SCHEMA_WITH_SURVEY_SIGMAS, SCHEMA_WITH_RASTERS, SCHEMA_WITH_ANNOTATION, SCHEMA_WITH_POINT_CLOUDS, SCHEMA_WITH_SERVICES, SCHEMA_WITH_NETWORKS, SCHEMA_WITH_TEMPORAL, SCHEMA_WITH_FILTERS, SCHEMA_WITH_LABELS, SCHEMA_WITH_VARIABLES, SCHEMA_WITH_MULTIDIM, SCHEMA_WITH_MEASURES, SCHEMA_WITH_ATTACHMENTS, SCHEMA_WITH_COMPOSE, SCHEMA_WITH_ADDRESSES, SCHEMA_WITH_DIMENSION_REFS, SCHEMA_WITH_SHEETS, SCHEMA_WITH_REQUESTS, SCHEMA_WITH_POLYLINE_EXTRAS, SCHEMA_WITH_NURBS, SCHEMA_WITH_LOOK, SCHEMA_WITH_UCS, SCHEMA_WITH_IMPERIAL, SCHEMA_WITH_SUBREF_EXTRAS, SCHEMA_WITH_VIEWS, SCHEMA_WITH_ARRAYS, SCHEMA_WITH_WIPEOUTS, SCHEMA_WITH_FROZEN, SCHEMA_WITH_PATTERNS, SCHEMA_WITH_BLOCK_EXTRAS, SCHEMA_WITH_BLOCK_CARDS, SCHEMA_WITH_DYNAMIC_BLOCKS, SCHEMA_WITH_DIMENSION_RULES, SCHEMA_WITH_DIMENSION_OPTIONS, SCHEMA_WITH_DIMENSION_MARKS, SCHEMA_WITH_OVERRIDES, SCHEMA_WITH_ANNOTATIVE, SCHEMA_WITH_PARAGRAPH_LAYOUT, SCHEMA_WITH_TEXT_FIELDS, SCHEMA_WITH_MULTILEADER, SCHEMA_WITH_TABLE_CELLS, SCHEMA_WITH_HATCH_BOUNDARIES, SCHEMA_WITH_HATCH_GAPS, SCHEMA_WITH_HATCH_EXTRAS, SCHEMA_WITH_FORMS, SCHEMA_WITH_CONSTRAINTS, SCHEMA_WITH_SOURCES, SCHEMA_WITH_WALLS, SCHEMA_WITH_WALL_JOINS, SCHEMA_WITH_OPENINGS, SCHEMA_WITH_SPACES, SCHEMA_WITH_ARCH_ELEMENTS, SCHEMA_WITH_TAGS, SCHEMA_WITH_VIEWMARKS, SCHEMA_WITH_PHASES, SCHEMA_WITH_XREFS, SCHEMA_WITH_XREF_PATHS, SCHEMA_WITH_CLIPPING, SCHEMA_WITH_HEIGHTS, SCHEMA_WITH_NETWORK_TURNS, SCHEMA_WITH_GEOREF, SCHEMA_WITH_JOIN_VIEWS, SCHEMA_WITH_RECORDED_TIME, SCHEMA_WITH_SOURCE_BASES, SCHEMA_WITH_SOURCE_FIELD_BASES, SCHEMA_WITH_NETWORK_TERMINALS, SCHEMA_WITH_NETWORK_CONFIGS, SCHEMA_WITH_NETWORK_PROFILES, SCHEMA_WITH_TIMED_CLOSURES, SCHEMA_WITH_LINEAR_EVENTS, SCHEMA_WITH_SOURCE_CRS, SCHEMA_WITH_EXCEPTION_DIGESTS, SCHEMA_WITH_GEOREF_CRS, SCHEMA_WITH_LINEAGE, SCHEMA_WITH_LAYER_GEOMETRY, SCHEMA_WITH_RASTER_TILES, SCHEMA_WITH_FIELD_KINDS, SCHEMA_WITH_JOIN_SOURCES, SCHEMA_WITH_DATASETS, SCHEMA_WITH_WITHHELD_FIELDS, SCHEMA_WITH_SPACE_COLUMNS, SCHEMA_WITH_SPACE_SCOPE, SCHEMA_WITH_SPACE_SOURCES, SCHEMA_WITH_SPACE_SEPARATORS, SCHEMA_WITH_SPACE_CHOICES, SCHEMA_WITH_DIMENSION_SETS, SCHEMA_WITH_DIMENSION_SET_EDGES, SCHEMA_WITH_RAILINGS, SCHEMA_WITH_SPACE_VOIDS, SCHEMA_WITH_STAIR_ARCS, SCHEMA_WITH_DIMENSION_CROSS, SCHEMA_WITH_RECESSES, SCHEMA_WITH_LEVEL_STATE, SCHEMA_WITH_DIMENSION_LEVELS, SCHEMA_WITH_SCHEDULE_COLUMNS, SCHEMA_WITH_SLABS, SCHEMA_WITH_RAMP_LEVELS, SCHEMA_WITH_STAIR_LEVELS, SCHEMA_WITH_GRID_COLUMN_FORMS, SCHEMA_WITH_CASEWORK, SCHEMA_WITH_DIMENSION_SET_SPANS, SCHEMA_WITH_DIMENSION_SET_SCALES, SCHEMA_WITH_AUDIT_EXCEPTIONS, SCHEMA_WITH_FIXTURES, SCHEMA_WITH_PROFILE_FILES, SCHEMA_WITH_FIELD_COLUMNS, SCHEMA_WITH_TABLE_CONSTRAINTS, SCHEMA_WITH_CAD_WORK, SCHEMA_WITH_LAYER_INDEXES, SCHEMA_WITH_ARCH_BONDS, SCHEMA_WITH_BUILDING_PARTS, SCHEMA_WITH_OPENING_TYPES, SCHEMA_WITH_BUILDING_PROGRAM, SCHEMA_WITH_VIEW_RECIPES, SCHEMA_WITH_MODULES, SCHEMA_WITH_RECIPE_DETAIL, SCHEMA_WITH_SPECIAL_DOORS, SCHEMA_WITH_MODULE_UNITS, SCHEMA_WITH_VIEW_TEMPLATES, SCHEMA_WITH_PROGRAM_SHARES, SCHEMA_WITH_MATERIALS, SCHEMA_WITH_OPTIONS, SCHEMA_WITH_MULTI_SLIDE, SCHEMA_WITH_UNIT_SCHEDULES, SCHEMA_WITH_MODULE_STOREYS, SCHEMA_WITH_SLIDE_MORE, SCHEMA_WITH_OPTION_COMBOS, SCHEMA_WITH_INSTANCE_STOREYS, SCHEMA_WITH_ARC_EDGE_BONDS, SCHEMA_WITH_BLOCK_PUBLICATIONS, SCHEMA_WITH_BLOCK_PARAMETER_GROUPS, SCHEMA_WITH_BLOCK_TYPE_VALUES, SCHEMA_WITH_LATTICE_ARRAYS, SCHEMA_WITH_ROAD_WORK, SCHEMA_WITH_TEXT_ENGINE, SCHEMA_WITH_SHAPE_RESOURCES, SCHEMA_WITH_STANDARD_DOCS, SCHEMA_WITH_ROAD_PAVEMENT, SCHEMA_WITH_ROAD_PIVOT, SCHEMA_WITH_SECTION_BREAKS, SCHEMA_WITH_VOLUME_CURVE, SCHEMA_WITH_CORRIDOR_SAMPLING, SCHEMA_WITH_HAUL_SORTING, SCHEMA_WITH_PROFILE_CROSSINGS, SCHEMA_WITH_VOLUME_HISTORY, SCHEMA_WITH_HAUL_APPROVAL, SCHEMA_WITH_HAUL_NETWORK, SCHEMA_WITH_VOLUME_STATES, SCHEMA_WITH_CUT_BENCHES, SCHEMA_WITH_SLOPE_TRANSITIONS, SCHEMA_WITH_VOLUME_GRID, SCHEMA_WITH_REVIEW_NOTES, SCHEMA_WITH_LONG_PATTERNS, SCHEMA_WITH_EXTRACTION, SCHEMA_WITH_APPROVED_SHEET_TEMPLATES, SCHEMA_WITH_SHX_FONTS, SCHEMA_WITH_TABLE_STYLES, SCHEMA_WITH_DIMENSION_TEXT_STYLES, SCHEMA_WITH_LEADER_TEXT_STYLES, SCHEMA_WITH_MAP_WORK, SCHEMA_WITH_TOPOLOGY_REVIEWS, SCHEMA_WITH_STANDARD_EXCEPTIONS, SCHEMA_WITH_ROAD_GRADES, SCHEMA_WITH_ROAD_OVE, SCHEMA_WITH_MAP_WORK_RELATIVE, SCHEMA_WITH_MAP_SURVEY, SCHEMA_WITH_MAP_SURFACES, SCHEMA_WITH_SURFACE_EDITS, SCHEMA_WITH_MAP_PLATFORMS, SCHEMA_WITH_MAP_DRAWINGS, SCHEMA_WITH_GNSS_NETWORK, SCHEMA_WITH_ROAD_SPEED, SCHEMA_WITH_ROAD_PLACES, SCHEMA_WITH_ROAD_CLOUD_HEIGHTS, SCHEMA_WITH_ROAD_CLOUD_CONVERSIONS, SCHEMA_WITH_ROAD_APPROVAL_SOURCES, SCHEMA_WITH_CUTFILL_DRAWINGS, SCHEMA_WITH_WORK_STAMPS, SCHEMA_WITH_KNOWN_VELOCITIES, SCHEMA_WITH_BOUNDARY_BONDS, SCHEMA_WITH_DRAWING_PROVENANCE, SCHEMA_WITH_APPROVED_OBJECTS, SCHEMA_WITH_APPROVED_PARTS, SCHEMA_WITH_PIPE_PROFILE_DRAWINGS, SCHEMA_WITH_APPROVED_VALUES, SCHEMA_WITH_SURFACE_PASTES, SCHEMA_WITH_REVIEW_DECISIONS, SCHEMA_WITH_PARCEL_REGISTER, SCHEMA_WITH_PLAN_CUT, SCHEMA_WITH_LINE_GROUPS, SCHEMA_WITH_ELLIPSE_TAGS, SCHEMA_WITH_OPENING_CODES, SCHEMA_WITH_PAIY_AREAS, SCHEMA_WITH_ZONING, SCHEMA_WITH_LAND_SHARES, SCHEMA_WITH_SITE_PLAN, SCHEMA_WITH_LOCAL_RULES, SCHEMA_WITH_SPRINKLERS, SCHEMA_WITH_PROVISION_TABLES, SCHEMA_WITH_ROOM_LIST, SCHEMA_WITH_OPENING_SPECS, SCHEMA_WITH_OPENING_PHASES, SCHEMA_WITH_RENOVATION_VIEW, SCHEMA_WITH_SLAB_LAYERS, SCHEMA_WITH_ROOM_HEIGHTS, SCHEMA_WITH_BEAMS, SCHEMA_WITH_COLUMN_MATERIAL, SCHEMA_WITH_BEAM_ROLES, SCHEMA_WITH_ROOFS, SCHEMA_WITH_ROOF_PARTS, SCHEMA_WITH_ROOF_EDGES, SCHEMA_WITH_ROOF_DOWNPIPES, SCHEMA_WITH_STAIR_WINDERS, SCHEMA_WITH_RAILING_OBJECTS, SCHEMA_WITH_GRID_BONDS, SCHEMA_WITH_COLUMN_SIDE_BONDS, SCHEMA_WITH_MODULE_SCOPE, SCHEMA_WITH_SHEET_CONTOUR_DRAWINGS, SCHEMA_WITH_WORK_PROFILES, SCHEMA_WITH_GNSS_SESSIONS, SCHEMA_WITH_PARCEL_DRAFTS, SCHEMA_WITH_ZONING_DRAFTS, SCHEMA_WITH_CLOUD_POSES, SCHEMA_WITH_KEPT_ADJUSTMENTS, SCHEMA_WITH_MONITORING_REVIEWS, SCHEMA_WITH_MODULE_VERSIONS, SCHEMA_WITH_TOOL_LAYERS, SCHEMA_WITH_LAYER_MOBILE, SCHEMA_WITH_NAME_LINKS)
# Unicode's White_Space characters: a block's name is not made of these alone.
WHITE_SPACE = set("\t\n\x0b\x0c\r \x85\xa0\u1680\u2028\u2029\u202f\u205f\u3000") | {chr(c) for c in range(0x2000, 0x200B)}


# ── The project's coordinate systems' rules (spec §6.4.1; kentos_contracts::crs) ────────────────────────────────


def finite_all(values):
    return all(math.isfinite(x) for x in values)


def helmert_problem(h):
    if not finite_all(h["translation"] + h["rotation"] + [h["scale"]]):
        return "yedi parametre sonlu sayılar olmalı"
    if "accuracy" in h and not (math.isfinite(h["accuracy"]) and h["accuracy"] >= 0):
        return "doğruluk 0 ya da büyük bir sayı olmalı"
    return None


def datum_problem(s):
    """A definition's datum: exactly one of `datum` and `customDatum`, the project's by its rules."""
    if ("datum" in s) == ("customDatum" in s):
        return "datum ya kayıttaki bir ad ya projenin datumu olur, yalnız biri"
    if "datum" in s:
        return None
    d = s["customDatum"]
    e = d["ellipsoid"]
    if not d["name"].strip() or not e["name"].strip():
        return "datumun ve elipsoidin adı boş olamaz"
    ok = math.isfinite(e["semiMajor"]) and e["semiMajor"] > 0 and math.isfinite(e["inverseFlattening"]) and e["inverseFlattening"] > 1
    if not ok:
        return "elipsoidin büyük yarı ekseni 0'dan, ters basıklığı 1'den büyük olmalı"
    return helmert_problem(d["toWgs84"]) if "toWgs84" in d else None


def plane_problem(p):
    if p["kind"] == "similarity":
        if not finite_all([p["east"], p["north"], p["rotation"], p["scale"]]) or p["scale"] <= 0:
            return "benzerliğin değerleri sonlu, ölçeği 0'dan büyük olmalı"
        return None
    if not finite_all([p[k] for k in "abcdef"]) or p["a"] * p["e"] - p["b"] * p["d"] == 0:
        return "afinin katsayıları sonlu olmalı, düzlemi katlamamalı"
    return None


def crs_problem(d, base=False):
    """What is wrong with a definition (kentos_contracts::CrsDefinition::problem), or None."""
    if not d["name"].strip():
        return "tanımın adı boş olamaz"
    s = d["system"]
    if s["kind"] == "tm":
        lat0 = s.get("latitudeOfOrigin", 0.0)
        if not finite_all([lat0, s["centralMeridian"], s["scaleFactor"], s["falseEasting"], s["falseNorthing"]]):
            return "izdüşümün değerleri sonlu sayılar olmalı"
        if s["scaleFactor"] <= 0:
            return "ölçek 0'dan büyük olmalı"
        if abs(s["centralMeridian"]) > 180 or abs(lat0) > 90:
            return "orta meridyen ya da başlangıç enlemi aralık dışında"
        return datum_problem(s)
    if base:
        return "yerel sistemin tabanı bir TM izdüşümü olmalı"
    if s["kind"] == "geographic":
        return datum_problem(s)
    b = s["base"]
    if ("srid" in b) == ("definition" in b):
        return "yerel sistemin tabanı ya bir EPSG kodu ya bir tanımdır, yalnız biri"
    if "srid" in b:
        return "yerel sistemin tabanı kayıttaki bir sistem olmalı" if b["srid"] == 0 else plane_problem(s["plane"])
    return crs_problem(b["definition"], True) or plane_problem(s["plane"])


# A layer's fields (docs/adr/0199 §1): kinds, and the rules a field list keeps.
FIELD_KINDS = ("text", "integer", "decimal", "date", "boolean")
# docs/adr/0629 §2: schema 104's kinds.
WIDE_KINDS = ("bigint", "instant", "uuid", "json", "binary")
JS_SPACE = " \t\n\v\f\r\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000\ufeff"


def _fold(text):
    out = []
    for c in text:
        low = "ı" if c == "I" else "i" if c == "İ" else c.lower()
        out.append(low if len(low) == 1 else c)
    return "".join(out)


def _canonical(kind, scale, v):
    """The canonical text of `v` in a field of `kind` (None: it is no value of the kind)."""
    s = v.strip(JS_SPACE)
    if kind in ("integer", "bigint"):
        m = re.fullmatch(r"([+-]?)([0-9]+)", s)
        if not m:
            return None
        n = int(m.group(2)) * (-1 if m.group(1) == "-" else 1)
        # docs/adr/0629 §2: a big integer is a 64-bit one.
        if (kind == "integer" and abs(n) > 9007199254740991) or not -(1 << 63) <= n < (1 << 63):
            return None
        return str(n)
    if kind == "decimal":
        m = re.fullmatch(r"([+-]?)([0-9]*)(?:[.,]([0-9]*))?", s)
        if not m or not (m.group(2) or m.group(3)) or len(m.group(2)) + len(m.group(3) or "") > 30:
            return None
        frac = m.group(3) or ""
        if scale is not None and len(frac) > scale:
            return None
        whole = m.group(2).lstrip("0") or "0"
        zero = set(whole + frac) <= {"0"}
        return ("-" if m.group(1) == "-" and not zero else "") + whole + ("." + frac if frac else "")
    return s


def _instant_moment(t):
    """A time stamp's canonical text (docs/adr/0629 §2) as its moment in UTC: seconds and nanoseconds; None if it is
    not one."""
    import datetime

    m = re.fullmatch(r"(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.(\d{0,8}[1-9]))?(Z|[+-]\d{2}:\d{2})", t)
    if not m:
        return None
    try:
        day = datetime.date(int(m.group(1)), int(m.group(2)), int(m.group(3)))
    except ValueError:
        return None
    h, mi, sec = int(m.group(4)), int(m.group(5)), int(m.group(6))
    if h > 23 or mi > 59 or sec > 59:
        return None
    z = m.group(8)
    offset = 0
    if z != "Z":
        oh, om = int(z[1:3]), int(z[4:6])
        if om > 59 or oh * 60 + om > 18 * 60 or (oh == 0 and om == 0):
            return None
        offset = (oh * 3600 + om * 60) * (1 if z[0] == "+" else -1)
    days = (day - datetime.date(1970, 1, 1)).days
    return (days * 86400 + h * 3600 + mi * 60 + sec - offset, int((m.group(7) or "").ljust(9, "0")))


def _number(text):
    from fractions import Fraction

    return Fraction(text)


def _control(text):
    return any(unicodedata.category(c) == "Cc" for c in text)


def http_problem(what, text):
    """Why `text` is no HTTP or HTTPS address of at most MAX_SERVICE_URL letters without control characters
    (kentos_contracts::service::http_problem)."""
    lower = text.strip().lower()
    rest = lower[8:] if lower.startswith("https://") else lower[7:] if lower.startswith("http://") else None
    if rest is None or not rest or rest.startswith("/"):
        return f"{what} bir HTTP ya da HTTPS adresi olmalı (http:// ya da https:// ile başlamalı); “{text}” değil."
    if len(text) > MAX_SERVICE_URL or _control(text):
        return f"{what} en çok {MAX_SERVICE_URL} harf olmalı ve denetim karakteri içermemeli."
    return None


def _token(name):
    return 0 < len(name) <= 64 and all(c.isascii() and (c.isalnum() or c in "-_.") for c in name)


def _plain(text, most):
    return len(text) <= most and not _control(text)


def grid_problem(g):
    if g["srid"] == 0:
        return "Karo ızgarasının sistemi bir EPSG kodu olmalı."
    ms = g["matrices"]
    if not 0 < len(ms) <= MAX_TILE_MATRICES:
        return f"Karo ızgarasının 1 ile {MAX_TILE_MATRICES} arasında matrisi olmalı."
    for i, m in enumerate(ms, 1):
        if not m["id"] or not _plain(m["id"], 128):
            return f"{i}. matrisin adı 1 ile 128 harf arasında olmalı."
        if any(o["id"] == m["id"] for o in ms[: i - 1]):
            return f"“{m['id']}” matrisi iki kez var."
        if not (math.isfinite(m["resolution"]) and m["resolution"] > 0):
            return f"{i}. matrisin pikseli sıfırdan büyük, sonlu olmalı."
        if not all(1 <= m[k] <= 4096 for k in ("tileWidth", "tileHeight")):
            return f"{i}. matrisin karosu 1 ile 4096 piksel arasında olmalı."
        if not all(1 <= m[k] <= 1 << 40 for k in ("matrixWidth", "matrixHeight")):
            return f"{i}. matrisin karo sayısı 1 ile 2⁴⁰ arasında olmalı."
    return None


def service_problem(s):
    """A layer's map service by the contract's rules (kentos_contracts::service::ServiceLayer::problem), in their order."""
    kind = s["kind"]
    if kind == "google":
        if s["url"]:
            return "Google katmanının adresi boş olmalı; karoların adresi oturumdan gelir."
        if s.get("style") not in GOOGLE_MAP_TYPES:
            return "Google katmanının harita türü bir Google harita türü olmalı."
        if "connection" not in s:
            return "Google katmanının API anahtarı bir bağlantıda olmalı."
    else:
        p = http_problem("Servisin adresi", s["url"])
        if p:
            return p
    u = s["url"]
    layers = s.get("layers", [])
    if kind == "xyz":
        if not ("{quadkey}" in u or ("{z}" in u and "{x}" in u and ("{y}" in u or "{-y}" in u))):
            return "XYZ şablonunda {z}, {x} ve {y} (ya da {-y}) ya da {quadkey} olmalı."
        if "{s}" in u and not s.get("subdomains"):
            return "Şablonda {s} var; alt alanları verin."
    elif kind == "wms":
        if not layers:
            return "WMS katmanı en az bir katman adı istemeli."
        if "srid" not in s:
            return "WMS katmanının istenen sistemi (srid) olmalı."
        if "version" in s and s["version"] not in WMS_VERSIONS:
            return "WMS sürümü 1.1.1 ya da 1.3.0 olmalı."
    elif kind == "wmts":
        if len(layers) != 1:
            return "WMTS katmanı tek bir katman göstermeli."
        if "grid" not in s or "matrixSet" not in s:
            return "WMTS katmanının karo ızgarası ve matris kümesinin adı olmalı."
    elif kind == "ogcTiles":
        if "grid" not in s or "template" not in s:
            return "OGC API Tiles katmanının ızgarası ve karo şablonu olmalı."
    elif kind == "arcgis":
        if "srid" not in s and "grid" not in s:
            return "ArcGIS katmanının ızgarası ya da istenen sistemi olmalı."
    if len(layers) > MAX_SERVICE_LAYERS or any(not l or not _plain(l, 256) for l in layers):
        return "Katman adları en çok 64 tane ve 1 ile 256 harf arasında olmalı."
    for key, most in (("style", 256), ("format", 128), ("attribution", 512), ("version", 16), ("preset", 64), ("connection", 64), ("matrixSet", 256)):
        if key in s and (not s[key] or not _plain(s[key], most)):
            return f"{key} 1 ile {most} harf arasında olmalı ve denetim karakteri içermemeli."
    if "template" in s:
        p = http_problem("Karo şablonu", s["template"])
        if p:
            return p
    if s.get("srid") == 0:
        return "İstenen sistem bir EPSG kodu olmalı."
    if "grid" in s:
        p = grid_problem(s["grid"])
        if p:
            return p
    if "tileSize" in s and not 64 <= s["tileSize"] <= 4096:
        return "Karonun boyu 64 ile 4096 piksel arasında olmalı."
    lo, hi = s.get("minZoom", 0), s.get("maxZoom", MAX_ZOOM)
    if lo > hi or hi > MAX_ZOOM:
        return "Katlar 0 ile 30 arasında olmalı, en küçüğü en büyüğünden büyük olmamalı."
    subs = s.get("subdomains", [])
    if len(subs) > MAX_SUBDOMAINS or not all(_token(x) for x in subs):
        return "Alt alanlar en çok 16 tane; her biri harf, rakam ve tire olmalı."
    params = s.get("params", [])
    if len(params) > MAX_SERVICE_PARAMS:
        return "En çok 32 ek parametre olabilir."
    for p in params:
        if not _token(p["name"]) or not _plain(p["value"], 1024):
            return f"Ek parametre “{p['name']}”: adı ve değeri uygun değil."
    o = s.get("opacity")
    if o is not None and not (math.isfinite(o) and 0.1 <= o <= 1.0):
        return f"Servis katmanının donukluğu 0.1 ile 1 arasında olmalı; {o} verildi."
    b = s.get("bbox")
    if b is not None:
        w, so, e, n = b
        if not (all(math.isfinite(x) for x in b) and -180 <= w <= e <= 180 and -90 <= so <= n <= 90):
            return "Servisin kapsamı WGS 84 derecesinde batı, güney, doğu ve kuzey olmalı."
    return None


def feed_problem(f):
    """A layer's feed by the contract's rules (kentos_contracts::service::FeatureFeed::problem), in their order."""
    p = http_problem("Verinin adresi", f["url"])
    if p:
        return p
    if "name" not in f and f["kind"] in ("wfs", "ogcFeatures", "arcgis"):
        return "Kaynağın tür, koleksiyon ya da katman adı (name) olmalı."
    if "name" in f and (not f["name"] or not _plain(f["name"], 256)):
        return "Tür adı 1 ile 256 harf arasında olmalı."
    if "version" in f:
        if f["kind"] != "wfs":
            return "Sürüm yalnız WFS kaynağının olur."
        if f["version"] not in WFS_VERSIONS:
            return "WFS sürümü 1.0.0, 1.1.0 ya da 2.0.0 olmalı."
    if f.get("srid") == 0:
        return "İstenen sistem bir EPSG kodu olmalı."
    b = f.get("bbox")
    if b is not None and not (all(math.isfinite(x) for x in b) and b[0] <= b[2] and b[1] <= b[3]):
        return "İstenen alan sonlu dört sayı olmalı, en küçükler en büyüklerden büyük olmamalı."
    if "limit" in f and not 1 <= f["limit"] <= MAX_FEED_LIMIT:
        return "En çok nesne 1 ile 500000 arasında olmalı."
    for key, most in (("filter", 8192), ("key", 128), ("connection", 64), ("fetched", 40)):
        if key in f and (not f[key] or not _plain(f[key], most)):
            return f"{key} 1 ile {most} harf arasında olmalı ve denetim karakteri içermemeli."
    return None


def origin_problem(origin):
    """Why `origin` is no lower-case `http(s)://host[:port]` without a path (kentos_contracts::service::origin_problem)."""
    rest = origin[8:] if origin.startswith("https://") else origin[7:] if origin.startswith("http://") else None
    bad = f"Bağlantının kökeni şema ve makine olmalı, yolu olmamalı; “{origin}” değil."
    if rest is None or any(c in rest for c in "/?#@"):
        return bad
    if rest.startswith("["):
        close = rest.find("]")
        if close < 0:
            return bad
        host, after = rest[: close + 1], rest[close + 1:]
        if after and not after.startswith(":"):
            return bad
        port = after[1:] if after else None
        ok = len(host) > 2 and all(c in "0123456789abcdef:." for c in host[1:-1])
    else:
        host, _, port = rest.rpartition(":") if ":" in rest else (rest, "", None)
        port = port if ":" in rest else None
        ok = 0 < len(host) <= 253 and all(c in "abcdefghijklmnopqrstuvwxyz0123456789-." for c in host)
    if port is not None and not (port.isdigit() and 0 < int(port) <= 65535):
        ok = False
    return None if ok else bad


def connections_problem(list_):
    """The project's connections by the contract's rules (kentos_contracts::service::connections_problem)."""
    if len(list_) > MAX_CONNECTIONS:
        return "Projenin en çok 256 bağlantısı olabilir."
    for i, c in enumerate(list_):
        cid = c["id"]
        if not (0 < len(cid) <= 64 and all(ch.isascii() and (ch.isalnum() or ch in "-_") for ch in cid)):
            return "Bağlantının kimliği 1 ile 64 harf, rakam, tire ya da alt çizgi olmalı."
        if not c["name"].strip() or not _plain(c["name"], 128):
            return "Bağlantının adı 1 ile 128 harf arasında olmalı."
        p = origin_problem(c["origin"])
        if p:
            return p
        names = c.get("names", [])
        named = c["auth"] in ("query", "header")
        if named and not 0 < len(names) <= MAX_AUTH_NAMES:
            return "Parametre ya da başlık bağlantısının 1 ile 8 arasında adı olmalı."
        if not named and names:
            return "Bu doğrulama türü ad taşımaz."
        if not all(_token(n) for n in names):
            return "Parametre ve başlık adları harf, rakam, tire, nokta ve alt çizgiden olmalı."
        token = c.get("tokenUrl")
        if token is None and c["auth"] == "oauth2":
            return "OAuth 2 bağlantısının belirteç adresi olmalı."
        if token is not None:
            if c["auth"] not in ("arcgis", "oauth2"):
                return "Belirteç adresi yalnız ArcGIS ve OAuth 2 bağlantısının olur."
            p = http_problem("Belirteç adresi", token)
            if p:
                return p
        if "scope" in c:
            if c["auth"] != "oauth2":
                return "Kapsam yalnız OAuth 2 bağlantısının olur."
            if not c["scope"] or not _plain(c["scope"], 256):
                return "Kapsam 1 ile 256 harf arasında olmalı."
        if any(o["id"] == cid for o in list_[:i]):
            return f"“{cid}” kimlikli bağlantı iki kez var."
    return None


def caseless(s):
    """A text as the networks' rules compare it: trimmed, upper and lower case the same in Turkish (I is ı's, İ is i's)."""
    out = []
    for ch in s.strip():
        if ch == "I":
            out.append("ı")
        elif ch == "İ":
            out.append("i")
        else:
            low = ch.lower()
            out.append(low if len(low) == 1 else ch)
    return "".join(out)


def network_problem(n):
    """A network by the rules of docs/adr/0209 §2 (kentos_contracts::network::NetworkDef::problem)."""
    nid = n["id"]
    if not (1 <= len(nid) <= 40 and all(c in "abcdefghijklmnopqrstuvwxyz0123456789-" for c in nid)):
        return "Ağın kimliği 1–40 küçük harf, rakam ya da tire olmalı."
    name = n["name"]
    if not name.strip() or name.strip() != name or len(name) > 80:
        return "Ağın adı boş, kırpılmamış ya da 80 karakterden uzun."

    def bad_expression(e):
        return e is not None and (not e.strip() or len(e) > 1000)

    edges, junctions = n["edges"], n.get("junctions", [])
    if not edges:
        return "Ağın kenar katmanı yok."
    if len(edges) > 16 or len(junctions) > 16:
        return "Ağın en çok 16 kenar ve 16 düğüm katmanı olur."
    seen = []
    for e in edges:
        key = (e["layer"], e.get("filter"))
        if not e["layer"] or bad_expression(e.get("filter")) or key in seen:
            return "Kenar katmanı boş, süzgeci boş ya da uzun, ya da aynı süzgeçle iki kez var."
        seen.append(key)
    seen = []
    for j in junctions:
        key = (j["layer"], j.get("filter"))
        if not j["layer"] or bad_expression(j.get("filter")) or bad_expression(j.get("closed")) or key in seen:
            return "Düğüm katmanı boş, ifadesi boş ya da uzun, ya da aynı süzgeçle iki kez var."
        seen.append(key)
    tol = n["tolerance"]
    if not (math.isfinite(tol) and 0.0001 <= tol <= 10.0):
        return "Ağın toleransı 0,0001 ile 10 m arasında olmalı."
    d = n["direction"]
    if d["kind"] == "field":
        if not d["field"].strip() or len(d["field"]) > 64:
            return "Yön alanı boş ya da çok uzun."
        lists = [d.get("forward", []), d.get("backward", []), d.get("closed", [])]
        if not any(lists):
            return "Yön alanının en az bir değeri olmalı."
        values = []
        for lst in lists:
            if len(lst) > 16:
                return "Yön listesinde en çok 16 değer olur."
            for v in lst:
                if not v.strip() or len(v) > 40:
                    return "Yön değeri boş ya da 40 karakterden uzun."
                if caseless(v) in values:
                    return "Yön değeri iki kez var."
                values.append(caseless(v))
    costs = n.get("costs", [])
    if len(costs) > 8:
        return "Ağın en çok 8 ek maliyeti olur."
    names = []
    for c in costs:
        cname = c["name"]
        if not cname.strip() or cname.strip() != cname or len(cname) > 40:
            return "Maliyetin adı boş, kırpılmamış ya da uzun."
        if caseless(cname) == caseless("Uzunluk") or caseless(cname) in names:
            return "Maliyetin adı Uzunluk ya da iki kez var."
        names.append(caseless(cname))
        if not c["field"].strip() or len(c["field"]) > 64:
            return "Maliyetin alanı boş ya da çok uzun."
        unit, speed = c.get("unit", ""), c.get("speed")
        if c["kind"] == "speed":
            if unit or speed is None or not (math.isfinite(speed) and 0.0 < speed <= 1000.0):
                return "Süre maliyeti birim almaz; varsayılan hızı 0 ile 1000 km/sa arasında olmalı."
        elif speed is not None or len(unit) > 12 or unit.strip() != unit:
            return "Alan maliyeti hız almaz; birimi kırpılmış ve en çok 12 karakter olmalı."
        if c.get("periods"):
            if c["kind"] != "speed":
                return "Zaman profili yalnız hızla maliyette olur."
            p = periods_problem(c["periods"])
            if p:
                return f"Maliyetin zaman profili: {p}"
    if bad_expression(n.get("closed")):
        return "Kapalı kenarlar ifadesi boş ya da uzun."

    def bad_field(f):
        return not f.strip() or f.strip() != f or len(f) > 64

    t = n.get("turns")
    if t is not None:
        for key in ("straight", "right", "left", "back"):
            d = t.get(key, 0.0)
            if not (math.isfinite(d) and 0.0 <= d <= 3600.0):
                return "Dönüş gecikmesi 0 ile 3600 sn arasında olmalı."
        layers = t.get("layers", [])
        if len(layers) > 4:
            return "En çok 4 dönüş katmanı olur."
        seen = []
        for l_ in layers:
            key = (l_["layer"], l_.get("filter"))
            if not l_["layer"] or bad_expression(l_.get("filter")) or ("field" in l_ and bad_field(l_["field"])) or key in seen:
                return "Dönüş katmanı boş, süzgeci ya da alanı bozuk, ya da aynı süzgeçle iki kez var."
            seen.append(key)
    lv = n.get("levels")
    if lv is not None and (bad_field(lv["start"]) or bad_field(lv["end"]) or ("inside" in lv and bad_field(lv["inside"]))):
        return "Seviye alanı boş, kırpılmamış ya da çok uzun."
    tm = n.get("terminals")
    if tm is not None:
        p = terminals_problem(n, tm, bad_field)
        if p:
            return p
    p = profiles_problem(n.get("profiles", []), bad_field)
    if p:
        return p
    cl = n.get("closures")
    if cl is not None:
        if bad_field(cl["from"]) or bad_field(cl["to"]):
            return "Kapanmanın tarih alanı boş, kırpılmamış ya da çok uzun."
        if cl["from"] == cl["to"]:
            return "Kapanmanın ilk ve son gününün alanı aynı."
        for key, what in (("days", "haftanın günleri"), ("hours", "saat")):
            if key in cl and bad_field(cl[key]):
                return f"Kapanmanın {what} alanı boş, kırpılmamış ya da çok uzun."
        names = [cl[key] for key in ("from", "to", "days", "hours") if key in cl]
        if len(set(names)) != len(names):
            return "Kapanmanın iki alanı aynı."
    sn = n.get("subnetworks")
    if sn is not None:
        p = subnetworks_problem(n, sn, bad_field)
        if p:
            return p
    return None


def profiles_problem(profiles, bad_field):
    """A network's vehicle profiles (docs/adr/0567 §1; kentos_contracts::network::NetworkDef::profiles_problem): at most
    8, each named once (Turkish case aside), at most 8 limits and 8 forbidding fields, a limit's value above zero, a
    forbidding field's 1–16 trimmed values, a top speed in (0, 300] km/h."""
    if len(profiles) > 8:
        return "En çok 8 araç profili olur."
    seen = []
    for p in profiles:
        name = p["name"]
        if not name.strip() or name.strip() != name or len(name) > 40:
            return "Araç profilinin adı boş, kırpılmamış ya da çok uzun."
        key = network_caseless(name)
        if key in seen:
            return "Araç profili iki kez var."
        seen.append(key)
        limits, forbidden = p.get("limits", []), p.get("forbidden", [])
        if len(limits) > 8 or len(forbidden) > 8:
            return "Araç profilinin sınırı ya da yasağı çok."
        for l_ in limits:
            if bad_field(l_["field"]):
                return "Araç profilinin sınır alanı bozuk."
            if not (math.isfinite(l_["value"]) and l_["value"] > 0):
                return "Araç profilinin sınırı sıfırdan büyük olmalı."
        for f in forbidden:
            if bad_field(f["field"]):
                return "Araç profilinin yasak alanı bozuk."
            vs = f["values"]
            if not 1 <= len(vs) <= 16 or any(not v.strip() or v.strip() != v or len(v) > 40 for v in vs):
                return "Araç profilinin yasak değerleri bozuk."
        t = p.get("topSpeed")
        if t is not None and not (math.isfinite(t) and 0 < t <= 300):
            return "Araç profilinin en yüksek hızı 0 ile 300 km/sa arasında olmalı."
    return None


def network_caseless(text):
    """Trimmed, case folded with Turkish I and İ (kentos_contracts::network::network_caseless)."""
    return "".join({"I": "ı", "İ": "i"}.get(c, c.lower()) for c in text.strip())


def network_id_holds(i):
    return 1 <= len(i) <= 40 and all(c in "abcdefghijklmnopqrstuvwxyz0123456789-" for c in i)


def terminals_problem(n, t, bad_field):
    """A network's terminals (docs/adr/0557 §1; kentos_contracts::network::NetworkDef::terminals_problem)."""
    if bad_field(t["start"]) or bad_field(t["end"]):
        return "Terminal alanı boş, kırpılmamış ya da çok uzun."
    if t["start"] == t["end"]:
        return "Başlangıç ve bitiş terminal alanları aynı."
    devices = t["devices"]
    if not devices or len(devices) > 16:
        return "Terminalli cihaz yok ya da çok."
    layers = [j["layer"] for j in n.get("junctions", [])]
    for i, d in enumerate(devices):
        if d["layer"] not in layers:
            return "Cihazın katmanı ağın düğüm katmanlarından biri değil."
        if any(o["layer"] == d["layer"] for o in devices[:i]):
            return "Cihazın katmanı iki kez var."
        p = terminal_set_problem(d["terminals"], d["paths"])
        if p:
            return p
        p = configs_problem(d, bad_field)
        if p:
            return p
    return None


def terminal_set_problem(terms, paths):
    """A device's (or a configuration's) terminals and paths (kentos_contracts::network::terminal_set_problem)."""
    if not 2 <= len(terms) <= 8:
        return "Cihazın terminalleri 2–8 olmalı."
    keys = []
    for tm in terms:
        if not network_id_holds(tm["id"]):
            return "Terminal kimliği 1–40 küçük harf, rakam ya da tire olmalı."
        name = tm["name"]
        if not name.strip() or name.strip() != name or len(name) > 40:
            return "Terminal adı boş, kırpılmamış ya da 40 karakterden uzun."
        mine = [network_caseless(tm["id"])]
        if network_caseless(name) != mine[0]:
            mine.append(network_caseless(name))
        for k in mine:
            if k in keys:
                return "Cihazın terminalleri karışıyor."
            keys.append(k)
    if not paths or len(paths) > 16:
        return "Cihazın yolu yok ya da çok."
    ids = [tm["id"] for tm in terms]
    for path in paths:
        if len(path) < 2:
            return "Yol en az iki terminal içermeli."
        for m, x in enumerate(path):
            if x not in ids:
                return "Yoldaki terminal cihazın terminali değil."
            if x in path[:m]:
                return "Yolda terminal iki kez var."
    return None


def configs_problem(d, bad_field):
    """A device's configurations (docs/adr/0562 §2; kentos_contracts::network::NetworkDef::configs_problem)."""
    configs = d.get("configs", [])
    if "by" not in d:
        return "Cihazın yapılandırmaları var ama hangi öznitelikle seçildiği yok." if configs else None
    if not configs:
        return "Cihazın yapılandırma özniteliği var ama yapılandırması yok."
    if bad_field(d["by"]):
        return "Cihazın yapılandırma özniteliği boş, kırpılmamış ya da çok uzun."
    if len(configs) > 16:
        return "Cihazın yapılandırması çok."
    seen = []
    for c in configs:
        v = c["value"]
        if not v.strip() or v.strip() != v or len(v) > 40:
            return "Cihazın yapılandırma değeri boş, kırpılmamış ya da 40 karakterden uzun."
        key = network_caseless(v)
        if key in seen:
            return "Cihazın yapılandırması iki kez var."
        seen.append(key)
        p = terminal_set_problem(c["terminals"], c["paths"])
        if p:
            return p
    return None


def subnetworks_problem(n, s, bad_field):
    """A network's subnetworks (docs/adr/0557 §2; kentos_contracts::network::NetworkDef::subnetworks_problem)."""
    if not any(j["role"] == "source" for j in n.get("junctions", [])):
        return "Alt ağların denetleyicisi yok."
    if bad_field(s["attribute"]):
        return "Alt ağ özniteliği boş, kırpılmamış ya da çok uzun."
    if "name" in s and bad_field(s["name"]):
        return "Alt ağ adı alanı boş, kırpılmamış ya da çok uzun."
    reads = [s["name"]] if "name" in s else []
    if "terminals" in n:
        reads += [n["terminals"]["start"], n["terminals"]["end"]]
        reads += [d["by"] for d in n["terminals"]["devices"] if "by" in d]
    d = n["direction"]
    if d["kind"] == "field":
        reads.append(d["field"])
    for p in n.get("profiles", []):
        reads += [l_["field"] for l_ in p.get("limits", [])] + [f["field"] for f in p.get("forbidden", [])]
    if "closures" in n:
        reads += [n["closures"][key] for key in ("from", "to", "days", "hours") if key in n["closures"]]
    if s["attribute"] in reads:
        return "Alt ağ özniteliği ağın okuduğu bir alanın üstüne yazar."
    return None


def periods_problem(periods):
    """A speed cost's time profile (kentos_contracts::network::periods_problem): at most 24 periods within the day, in
    the day's order without overlapping, each a factor (0–10) or a field, not both; not the whole day closed."""
    if len(periods) > 24:
        return "en çok 24 dönem"
    last = 0
    for i, p in enumerate(periods):
        if p["from"] >= p["to"] or p["to"] > 1440:
            return f"{i + 1}. dönem günün içinde değil"
        if i > 0 and p["from"] < last:
            return f"{i + 1}. dönem bir öncekiyle örtüşüyor"
        last = p["to"]
        factor, field = p.get("factor"), p.get("field")
        if (factor is None) == (field is None):
            return f"{i + 1}. dönemin ya çarpanı ya hız alanı olur"
        if factor is not None and not (math.isfinite(factor) and 0.0 <= factor <= 10.0):
            return f"{i + 1}. dönemin çarpanı 0 ile 10 arasında olmalı"
        if field is not None and (not field.strip() or field.strip() != field or len(field) > 64):
            return f"{i + 1}. dönemin hız alanı bozuk"
    if sum(p["to"] - p["from"] for p in periods if p.get("factor") == 0.0) == 1440:
        return "bütün gün kapalı"
    return None


def variable_key(name):
    """A variable's name as names are compared: case and the Turkish letters' marks aside (ı and i alike)."""
    marks = {"ı": "I", "i": "I", "İ": "I", "ğ": "G", "Ğ": "G", "ü": "U", "Ü": "U", "ş": "S", "Ş": "S", "ö": "O", "Ö": "O", "ç": "C", "Ç": "C"}
    return "".join(marks.get(c, c.upper()) for c in name)


def is_iso_date(t):
    m = re.fullmatch(r"(\d{4})-(\d{2})-(\d{2})", t)
    if not m:
        return False
    y, mo, d = map(int, m.groups())
    if not (1 <= y <= 9999 and 1 <= mo <= 12):
        return False
    leap = y % 4 == 0 and (y % 100 != 0 or y % 400 == 0)
    days = [31, 29 if leap else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][mo - 1]
    return 1 <= d <= days


def variables_problem(list_):
    """A project's variables (kentos_contracts::variables::variables_problem): at most 200; a name a letter or _ then
    letters, digits and _, at most 64 characters, no built-in one's, each once; a value of its kind."""
    if len(list_) > VARIABLES_MAX:
        return f"projede {len(list_)} değişken var; en çok {VARIABLES_MAX}"
    seen = set()
    builtins = {variable_key(b) for b in BUILTIN_VARIABLES}
    for v in list_:
        name = v["name"]
        if not name:
            return "değişkenin adı boş"
        if len(name) > VARIABLE_NAME_MAX:
            return f"“{name}” değişken adı {VARIABLE_NAME_MAX} karakterden uzun"
        if not (name[0].isalpha() or name[0] == "_") or not all(c.isalnum() or c == "_" for c in name):
            return f"“{name}” değişken adı olamaz"
        if variable_key(name) in builtins:
            return f"@{name} yerleşik bir değişkendir"
        value, kind = v.get("value"), v["kind"]
        if value is not None:
            ok = {"number": type(value) is float, "bool": type(value) is bool,
                  "text": type(value) is str and len(value) <= VARIABLE_TEXT_MAX,
                  "date": type(value) is str and is_iso_date(value)}[kind]
            if not ok:
                return f"@{name} değeri türüne uymuyor"
        if variable_key(name) in seen:
            return f"@{name} adında iki değişken var"
        seen.add(variable_key(name))
    return None


def address_field_problem(name):
    """A field's name as the address data's rules take one: not blank, trimmed, at most 64 characters, no control ones."""
    if not name.strip():
        return "alan boş"
    if name.strip() != name or len(name) > 64 or any(unicodedata.category(c) == "Cc" for c in name):
        return "alan kırpılmamış, 64 karakterden uzun ya da denetim karakterli"
    return None


def address_locator_problem(l_):
    """A locator by the rules of docs/adr/0229 §2 (kentos_contracts::address::AddressLocator::problem)."""
    lid = l_["id"]
    if not (1 <= len(lid) <= 40 and all(c in "abcdefghijklmnopqrstuvwxyz0123456789-" for c in lid)):
        return "Adres verisinin kimliği 1–40 küçük harf, rakam ya da tire olmalı."
    name = l_["name"]
    if not name.strip() or name.strip() != name or len(name) > 80:
        return "Adres verisinin adı boş, kırpılmamış ya da 80 karakterden uzun."
    doors, streets, areas = l_.get("doors"), l_.get("streets"), l_.get("areas", [])
    if doors is None and streets is None and not areas:
        return "Adres verisinin kaynağı yok."
    if doors is not None:
        if not doors["layer"]:
            return "Kapı katmanının kimliği boş."
        for key in ("street", "door", "neighbourhood", "district", "province", "postcode", "building", "code"):
            if key in doors and address_field_problem(doors[key]):
                return f"Kapıların {key} {address_field_problem(doors[key])}."
    if streets is not None:
        if not streets["layer"]:
            return "Yol katmanının kimliği boş."
        for key in ("name", "neighbourhood", "district"):
            if key in streets and address_field_problem(streets[key]):
                return f"Yolların {key} {address_field_problem(streets[key])}."
    if len(areas) > 3:
        return "Bölge katmanları en çok üç."
    levels = []
    for a in areas:
        if not a["layer"]:
            return "Bölge katmanının kimliği boş."
        if address_field_problem(a["name"]):
            return f"Bölgenin adı {address_field_problem(a['name'])}."
        if "district" in a:
            if a["level"] != "neighbourhood":
                return "Yalnız mahalle alanlarının ilçesi yazılır."
            if address_field_problem(a["district"]):
                return f"Mahalle alanlarının ilçesi {address_field_problem(a['district'])}."
        if a["level"] in levels:
            return "Bir bölge düzeyi iki kez var."
        levels.append(a["level"])
    if not (ADDRESS_MIN_SCORES[0] <= l_["minScore"] <= ADDRESS_MIN_SCORES[1]):
        return "En düşük puan 50 ile 100 arasında olmalı."
    reach = l_["reach"]
    if not (math.isfinite(reach) and 0.0 < reach <= ADDRESS_REACH_LIMIT):
        return "Uzaklık 0'dan büyük, en çok 10 000 m olmalı."
    return None


def address_locators_problem(list_):
    """A project's address data (kentos_contracts::address::address_locators_problem): at most 16, each holding, ids
    and names once."""
    if len(list_) > ADDRESS_LOCATOR_LIMIT:
        return "Projenin en çok 16 adres verisi olur."
    for i, l_ in enumerate(list_):
        p = address_locator_problem(l_)
        if p:
            return p
        if any(o["id"] == l_["id"] for o in list_[:i]):
            return f"“{l_['id']}” kimlikli adres verisi iki kez var."
        if any(caseless(o["name"]) == caseless(l_["name"]) for o in list_[:i]):
            return f"“{l_['name']}” adlı adres verisi iki kez var."
    return None


def networks_problem(list_):
    """A project's networks (kentos_contracts::network::networks_problem): at most 32, each holding, ids and names once."""
    if len(list_) > 32:
        return "Projenin en çok 32 ağı olur."
    for i, n in enumerate(list_):
        p = network_problem(n)
        if p:
            return p
        if any(o["id"] == n["id"] for o in list_[:i]):
            return f"“{n['id']}” kimlikli ağ iki kez var."
        if any(caseless(o["name"]) == caseless(n["name"]) for o in list_[:i]):
            return f"“{n['name']}” adlı ağ iki kez var."
    return None


def time_field_problem(what, name):
    if name.strip() != name:
        return f"{what} alanının adının başında ya da sonunda boşluk var"
    if not name:
        return f"{what} alanının adı boş"
    if len(name) > TIME_FIELD_MAX:
        return f"{what} alanının adı {TIME_FIELD_MAX} karakterden uzun"
    return None


def layer_time_problem(t):
    """A layer's time setting (kentos_contracts::temporal::LayerTime::problem): its fields' names trimmed, 1–64 characters;
    the end another field than the start."""
    for what, key in (("başlangıç", "start"), ("bitiş", "end"), ("kimlik", "key")):
        if key in t:
            p = time_field_problem(what, t[key])
            if p:
                return p
    if t.get("end") == t["start"]:
        return "başlangıç ve bitiş aynı alan olamaz"
    for what, key in (("kayıt başlangıcı", "recordedStart"), ("kayıt bitişi", "recordedEnd")):
        if key in t:
            p = time_field_problem(what, t[key])
            if p:
                return p
    if "recordedEnd" in t and "recordedStart" not in t:
        return "kayıt bitişi kayıt başlangıcı ister"
    valid = {t["start"], t.get("end"), t.get("key")} - {None}
    for key in ("recordedStart", "recordedEnd"):
        if t.get(key) in valid:
            return f"kayıt zamanının “{t[key]}” alanı geçerlilik zamanının ya da kimliğin alanı olamaz"
    if "recordedStart" in t and t.get("recordedStart") == t.get("recordedEnd"):
        return "kayıt başlangıcı ve bitişi aynı alan olamaz"
    return None


def scenario_problem(s):
    """A scenario's note (kentos_contracts::temporal::ScenarioInfo::problem): trimmed, 1–500 characters."""
    note = s.get("note")
    if note is None:
        return None
    if note.strip() != note or not note:
        return "senaryonun notu boş ya da başında veya sonunda boşluk var"
    if len(note) > SCENARIO_NOTE_MAX:
        return f"senaryonun notu {SCENARIO_NOTE_MAX} karakterden uzun"
    return None


def layer_filter_problem(f):
    """A layer's filter (kentos_contracts::layer_filter::LayerFilter::problem, docs/adr/0211 §2): a condition or a list
    of objects or both; the condition trimmed, 1–10 000 characters; the list at most 100 000 ids, each once (the reader
    refuses an empty one: an empty list is not written)."""
    if "expression" not in f and not f.get("objects"):
        return "süzgeçte ne ifade ne nesne listesi var"
    e = f.get("expression")
    if e is not None:
        if e.strip() != e or not e:
            return "süzgecin ifadesi boş ya da başında veya sonunda boşluk var"
        if len(e) > FILTER_EXPRESSION_MAX:
            return f"süzgecin ifadesi {FILTER_EXPRESSION_MAX} karakterden uzun"
    objects = f.get("objects")
    if objects is not None:
        if not objects:
            return "süzgecin nesne listesi boş; boş liste yazılmaz"
        if len(objects) > FILTER_OBJECTS_MAX:
            return f"süzgecin listesinde {len(objects)} nesne var; en çok {FILTER_OBJECTS_MAX}"
        seen = set()
        for x in objects:
            if x in seen:
                return f"süzgecin listesinde {x} iki kez var"
            seen.add(x)
    return None


def label_color_ok(c):
    """A colour a label may name (kentos_contracts::labels::label_color_ok): `#rrggbb`, `#rrggbbaa` or a theme name."""
    if c in ("fg", "fg-dim", "label", "ink", "paper"):
        return True
    if not c.startswith("#"):
        return False
    h = c[1:]
    return len(h) in (6, 8) and all(ch in "0123456789abcdefABCDEF" for ch in h)


def label_style_problem(s):
    """A label style with the label engine's fields (kentos_contracts::labels::style_problem, docs/adr/0212 §2): its
    numbers in their ranges, its colours and expressions as the rules say."""

    def out(x, lo, hi):
        return not (lo <= x <= hi)

    def bad_expr(e):
        return e is not None and (e.strip() != e or not e or len(e) > LABEL_EXPRESSION_MAX)

    def bad_color(c):
        return c is not None and not label_color_ok(c)

    for k, lo, hi in (("size", 1, 200), ("grow", 0, 1000), ("maxSize", 1, 200), ("minFeaturePx", 0, 100_000), ("minScale", 0, 1e9),
                      ("maxScale", 0, 1e9), ("distance", 0, 500), ("repeat", 20, 100_000), ("maxAngle", 5, 90), ("shrink", 0.5, 1),
                      ("duplicates", 1, 10_000)):
        if k in s and out(s[k], lo, hi):
            return f"{k} {lo}–{hi} arasında olmalı"
    if "weight" in s and out(s["weight"], 100, 900):
        return "kalınlık 100–900 olmalı"
    if "priority" in s and s["priority"] > 10:
        return "öncelik 0–10 olmalı"
    if bad_expr(s.get("text")):
        return "metnin ifadesi boş, uzun ya da başında veya sonunda boşluk var"
    if bad_color(s.get("color")):
        return "yazının rengi renk değil"
    h = s.get("halo")
    if h is not None and (out(h["width"], 0, 10) or bad_color(h.get("color"))):
        return "hale geçersiz"
    b = s.get("background")
    if b is not None and (bad_color(b.get("fill")) or bad_color(b.get("stroke")) or ("padding" in b and out(b["padding"], 0, 50))):
        return "zemin geçersiz"
    h = s.get("shadow")
    if h is not None and (out(h["dx"], -50, 50) or out(h["dy"], -50, 50) or bad_color(h.get("color")) or ("opacity" in h and out(h["opacity"], 0, 1))):
        return "gölge geçersiz"
    c = s.get("callout")
    if c is not None and (bad_color(c.get("color")) or ("width" in c and out(c["width"], 0.1, 10)) or ("minLength" in c and out(c["minLength"], 0, 1000))):
        return "çağrı çizgisi geçersiz"
    k = s.get("stack")
    if k is not None:
        if out(k["chars"], 2, 500):
            return "yığmanın satırı 2–500 harf olmalı"
        if "at" in k and (not k["at"] or len(k["at"]) > 20):
            return "yığmanın bölme karakterleri 1–20 harf olmalı"
    a = s.get("abbreviate")
    if a is not None:
        words = a["words"]
        if not words or len(words) > LABEL_WORDS_MAX:
            return f"kısaltma sözlüğü 1–{LABEL_WORDS_MAX} sözcük olmalı"
        seen = set()
        for w in words:
            for t in (w["word"], w["short"]):
                if not t or len(t) > 100 or any(ch.isspace() for ch in t):
                    return "kısaltma sözlüğünün sözcüğü ve kısası 1–100 harf, boşluksuz olmalı"
            if w["word"] in seen:
                return f"kısaltma sözlüğünde “{w['word']}” iki kez var"
            seen.add(w["word"])
    return None


def layer_labels_problem(l):
    """A layer's labelling (kentos_contracts::labels::layer_labels_problem): 1–64 named classes in rules, none
    otherwise; each class's name trimmed, 1–100 characters, once; its condition and style by their rules; an
    obstacle's weight 1–10."""
    classes = l.get("classes", [])
    if l["mode"] == "rules":
        if not classes or len(classes) > LABEL_CLASSES_MAX:
            return f"kurallı etiketlemede 1–{LABEL_CLASSES_MAX} sınıf olmalı"
    elif classes:
        return "sınıflar yalnız kurallı etiketlemede olur"
    names = set()
    for c in classes:
        n = c["name"]
        if not n or n.strip() != n or len(n) > LABEL_NAME_MAX:
            return "sınıfın adı geçersiz"
        if n in names:
            return f"“{n}” adlı sınıf iki kez var"
        names.add(n)
        w = c.get("when")
        if w is not None and (w.strip() != w or not w or len(w) > LABEL_EXPRESSION_MAX):
            return f"“{n}” sınıfının koşulu geçersiz"
        p = label_style_problem(c["style"])
        if p:
            return f"“{n}” sınıfı: {p}"
    o = l.get("obstacle")
    if o is not None and not 1 <= o["weight"] <= 10:
        return "engelin ağırlığı 1–10 olmalı"
    return None


def pins_problem(pins):
    """An object's pins (kentos_contracts::labels::pins_problem): at most 64, one a class, a place or hidden (true
    only), a turn only with a place, the numbers finite and in their ranges."""
    if len(pins) > LABEL_PINS_MAX:
        return f"en çok {LABEL_PINS_MAX} etiket iğnesi"
    classes = []
    for p in pins:
        c = p.get("class")
        if c is not None and (c.strip() != c or not c or len(c) > LABEL_NAME_MAX):
            return "etiket iğnesinin sınıfı geçerli bir ad değil"
        if c in classes:
            return "aynı sınıfın iki etiket iğnesi var"
        classes.append(c)
        if "at" not in p and "rotation" in p:
            return "etiket iğnesinin açısı yerle birlikte verilir"
        if "at" not in p and p.get("hidden") is not True:
            return "etiket iğnesi ya bir yer ya da gizli olur"
        if p.get("hidden") is False:
            return "etiket iğnesinin hidden'ı yalnız true yazılır"
        if "at" in p and any(not (abs(p["at"][k]) <= 1e7) for k in ("x", "y")):
            return "etiket iğnesinin yeri sonlu ve 10 000 km'den yakın olmalı"
        if "rotation" in p and not abs(p["rotation"]) <= 360:
            return "etiket iğnesinin açısı −360–360 derece olmalı"
    return None


def labels_problem(layers):
    """The tree's labelling (kentos_contracts::labels::labels_problem): no group labels."""
    for n in layers:
        if n["type"] == "group" and "labels" in n["style"]:
            return f"“{n['name']}” bir grup; grubun etiketlemesi olmaz, etiketleme katmanındır"
        p = labels_problem(n["children"])
        if p:
            return p
    return None


def _control(text, allowed=""):
    """A control character (Unicode Cc) other than those allowed."""
    return any(unicodedata.category(c) == "Cc" and c not in allowed for c in text)


def attachments_problem(xs):
    """An object's attachments (docs/adr/0225 §1): at most 64; each a name (not blank, at most 256 characters, no control
    character), exactly one source (an asset id, a file's path or an http or https address without white space; at most
    4 096 characters, no control character) and a note (at most 1 000 characters, line breaks only)."""
    if len(xs) > MAX_ATTACHMENTS:
        return f"nesnenin {len(xs)} eki var; en çok {MAX_ATTACHMENTS}"
    for a in xs:
        name = a["name"]
        if not name.strip():
            return "ekin adı boş"
        if len(name) > MAX_ATTACHMENT_NAME or _control(name):
            return f"“{name.strip()}” ekinin adı uzun ya da denetim karakteri içeriyor"
        sources = [k for k in ("asset", "file", "url") if k in a]
        if len(sources) != 1:
            return f"“{name}” ekinin kaynağı tek olmalı"
        if "asset" in a and (not a["asset"].strip() or len(a["asset"]) > MAX_ATTACHMENT_NAME or _control(a["asset"])):
            return f"“{name}” ekinin varlık kimliği geçersiz"
        for k in ("file", "url"):
            if k in a and (not a[k].strip() or len(a[k]) > MAX_ATTACHMENT_LINK or _control(a[k])):
                return f"“{name}” ekinin yolu ya da adresi geçersiz"
        if "url" in a:
            u, lower = a["url"], a["url"].lower()
            web = (lower.startswith("http://") and len(u.encode()) > 7) or (lower.startswith("https://") and len(u.encode()) > 8)
            if not web or any(c.isspace() for c in u):
                return f"“{name}” ekinin adresi http:// ya da https:// ile başlamalı ve boşluk içermemeli"
        if "note" in a and (len(a["note"]) > MAX_ATTACHMENT_NOTE or _control(a["note"], "\n")):
            return f"“{name}” ekinin notu uzun ya da denetim karakteri içeriyor"
    return None


def actions_problem(xs):
    """A layer's actions (docs/adr/0225 §4): at most 32; each a trimmed name (at most 100 characters, no control
    character, once whatever its case) and a target (not blank, at most 4 096 characters, no control character)."""
    if len(xs) > MAX_ACTIONS:
        return f"katmanın {len(xs)} eylemi var; en çok {MAX_ACTIONS}"
    seen = set()
    for a in xs:
        name = a["name"]
        if not name.strip() or name.strip() != name:
            return "eylemin adı boş ya da başında veya sonunda boşluk var"
        if len(name) > MAX_ACTION_NAME or _control(name):
            return f"“{name}” eyleminin adı uzun ya da denetim karakteri içeriyor"
        if name.lower() in seen:
            return f"“{name}” adlı iki eylem var"
        seen.add(name.lower())
        t = a["target"]
        if not t.strip():
            return f"“{name}” eyleminin hedefi boş"
        if len(t) > MAX_ACTION_TARGET or _control(t):
            return f"“{name}” eyleminin hedefi uzun ya da denetim karakteri içeriyor"
    return None


def card_problem(c):
    """A layer's information card (docs/adr/0225 §5): a title not blank, at most 1 000 characters, one line; a text not
    blank, at most 10 000 characters, line breaks only; at most 200 fields, none blank, each once."""
    if "title" in c and (not c["title"].strip() or len(c["title"]) > MAX_CARD_TITLE or _control(c["title"])):
        return "kartın başlığı boş, uzun ya da satır sonu içeriyor"
    if "text" in c and (not c["text"].strip() or len(c["text"]) > MAX_CARD_TEXT or _control(c["text"], "\n")):
        return "kartın metni boş, uzun ya da denetim karakteri içeriyor"
    fs = c.get("fields", [])
    if len(fs) > MAX_CARD_FIELDS:
        return f"kart {len(fs)} alan gösteriyor; en çok {MAX_CARD_FIELDS}"
    if any(not f.strip() for f in fs):
        return "kartın alanlarında boş ad var"
    if len(set(fs)) != len(fs):
        return "kart bir alanı iki kez gösteriyor"
    return None


def infos_problem(layers):
    """The tree's actions and cards (kentos_contracts::layer_info::infos_problem, docs/adr/0225 §4, §5): only on a layer
    that holds objects (not a group, not a layer drawn from a service), each by its rule."""
    for n in layers:
        if ("actions" in n or "card" in n) and (n["type"] != "layer" or "service" in n):
            return f"“{n['name']}”: eylemler ve bilgi kartı yalnız nesneleri olan katmanda olur"
        p = actions_problem(n.get("actions", [])) or (card_problem(n["card"]) if "card" in n else None)
        if p:
            return f"“{n['name']}”: {p}"
        p = infos_problem(n["children"])
        if p:
            return p
    return None


def compose_problem(c):
    """A layer's composition alone (docs/adr/0226 §3, §4): an opacity in 0–1; a mask with a source, a growth in 0–10 mm
    and 1–64 targets, none blank, each once; something said."""
    if "opacity" in c and not (math.isfinite(c["opacity"]) and 0.0 <= c["opacity"] <= 1.0):
        return "saydamlık 0 ile 1 arasında olmalı"
    m = c.get("mask")
    if m is not None:
        if not m.get("labels") and not m.get("markers"):
            return "maskenin kaynağı yok: etiketler ya da işaretler seçilmeli"
        if not (math.isfinite(m["size"]) and 0.0 <= m["size"] <= MAX_MASK_SIZE):
            return "maskenin boyu 0 ile 10 mm arasında olmalı"
        ts = m["targets"]
        if not ts:
            return "maskelenecek katman yok"
        if len(ts) > MAX_MASK_TARGETS:
            return f"maske en çok {MAX_MASK_TARGETS} katmanı maskeler"
        seen = set()
        for t in ts:
            if not t.strip():
                return "maskelenen katmanlar arasında boş kimlik var"
            if t in seen:
                return f"“{t}” katmanı iki kez maskeleniyor"
            seen.add(t)
    if not ({"opacity", "blend", "mask"} & set(c)):
        return "katman çizimi boş"
    return None


def composes_problem(layers):
    """The tree's compositions (kentos_contracts::layer_compose::composes_problem, docs/adr/0226 §3, §4): only on a
    layer, each by its rule. A mask's target the tree does not have as another layer is skipped when drawn, not refused."""
    for n in layers:
        c = n.get("compose")
        if c is not None:
            if n["type"] != "layer":
                return f"“{n['name']}” bir grup; katman çizimi yalnız katmanın olur"
            p = compose_problem(c)
            if p:
                return f"“{n['name']}”: {p}"
        p = composes_problem(n["children"])
        if p:
            return p
    return None


def filters_problem(layers):
    """The tree's filters (kentos_contracts::layer_filter::filters_problem, docs/adr/0211 §2): a filter only on a layer
    that holds objects (not a group, not a layer drawn from a service), and every filter by its rule."""
    for n in layers:
        if "filter" in n:
            if n["type"] == "group":
                return f"“{n['name']}” bir grup; grubun süzgeci olmaz, süzgeç katmanındır"
            if "service" in n:
                return f"“{n['name']}” servisten çizilir; nesnesi olmayan katmanın süzgeci olmaz"
            p = layer_filter_problem(n["filter"])
            if p:
                return f"“{n['name']}” katmanının süzgeci: {p}"
        p = filters_problem(n["children"])
        if p:
            return p
    return None


def scenarios_problem(layers):
    """The tree's time settings and scenarios (kentos_contracts::temporal::scenarios_problem, docs/adr/0210 §2): a time
    only on a layer that holds objects; a scenario only a group, never inside another; `replaces` only on a layer inside
    a scenario, not empty, not itself, naming a base layer (a layer outside every scenario) when the node is in the tree,
    each base layer replaced at most once in a scenario. A `replaces` naming no node is left out."""
    where = {}

    def index(nodes, inside):
        for n in nodes:
            where[n["id"]] = (n, inside)
            index(n["children"], inside or "scenario" in n)

    index(layers, False)
    replaced = set()

    def walk(nodes, scenario):
        for n in nodes:
            if "time" in n:
                if n["type"] == "group":
                    return f"“{n['name']}” bir grup; grubun zamanı olmaz, zaman katmanındır"
                if "service" in n:
                    return f"“{n['name']}” servisten çizilir; nesnesi olmayan katmanın zamanı olmaz"
                p = layer_time_problem(n["time"])
                if p:
                    return f"“{n['name']}” katmanının zamanı: {p}"
            if "scenario" in n:
                if n["type"] == "layer":
                    return f"“{n['name']}” bir katman; yalnız grup senaryo olur"
                if scenario is not None:
                    return f"“{n['name']}” senaryosu “{scenario['name']}” senaryosunun içinde; senaryo iç içe olmaz"
                p = scenario_problem(n["scenario"])
                if p:
                    return f"“{n['name']}” senaryosu: {p}"
            if "replaces" in n:
                target = n["replaces"]
                if scenario is None:
                    return f"“{n['name']}” bir senaryonun içinde değil; yalnız senaryo katmanı bir katmanın yerine geçer"
                if n["type"] == "group":
                    return f"“{n['name']}” bir grup; yalnız katman bir katmanın yerine geçer"
                if not target:
                    return f"“{n['name']}” katmanının yerine geçtiği katman boş"
                if target == n["id"]:
                    return f"“{n['name']}” katmanı kendi yerine geçemez"
                if target in where:
                    base, inside = where[target]
                    if base["type"] != "layer" or inside or "scenario" in base:
                        return (f"“{n['name']}” katmanı “{base['name']}” düğümünün yerine geçiyor; yalnız bir ana katmanın "
                                "(senaryo dışındaki katmanın) yerine geçilir")
                    if (scenario["id"], target) in replaced:
                        return f"“{scenario['name']}” senaryosunda “{base['name']}” katmanının yerine iki katman geçiyor"
                    replaced.add((scenario["id"], target))
            p = walk(n["children"], n if "scenario" in n else scenario)
            if p:
                return p
        return None

    return walk(layers, None)


def service_links_problem(layers, connections, entities):
    """The drawing's services' links (kentos_contracts::service::service_links): a connection named is the project's;
    an object is on no layer drawn from a service. Returns (place, words) or None."""
    known = {c["id"] for c in connections}
    served = set()

    def walk(nodes):
        for n in nodes:
            yield n
            yield from walk(n["children"])

    for n in walk(layers):
        for owner in ("service", "feed"):
            c = n.get(owner, {}).get("connection")
            if c is not None and c not in known:
                return ("layers", f"“{n['name']}” katmanının bağlantısı “{c}” projenin bağlantıları arasında yok")
        if "service" in n:
            served.add(n["id"])
    for i, e in enumerate(entities):
        if e["layerId"] in served:
            return (f"entities/{i}", "nesne bir servis katmanında; servis katmanı nesne tutmaz")
    return None


def contingents_problem(fields, subtypes, groups):
    """The contract's `contingents_problem` (docs/adr/0423 §1): at most 50 groups, each named once, 2–8 single-valued
    listed fields each once, 1–10000 rows of a cell per field, codes of the fields' lists, subtypes of the layer's, no
    row twice."""
    def key(f):
        return f.get("id") or f["name"]

    if len(groups) > 50:
        return "bir katmanın en çok 50 değer grubu olur"
    names = set()
    for g in groups:
        if not g["name"] or len(g["name"]) > 64 or g["name"].strip() != g["name"] or g["name"] in names:
            return f"“{g['name']}” bir grup adı olamaz ya da iki kez var"
        names.add(g["name"])
        if not 2 <= len(g["fields"]) <= 8 or len(set(g["fields"])) != len(g["fields"]):
            return f"“{g['name']}” grubunun alanları olamaz"
        listed = []
        for k in g["fields"]:
            f = next((x for x in fields if key(x) == k), None)
            if f is None or not f.get("values") or (f.get("multiple") and f["kind"] == "text"):
                return f"“{k}” alanı “{g['name']}” grubuna giremez"
            listed.append([c["code"] for c in f["values"]])
        if not 1 <= len(g["rows"]) <= 10000:
            return f"“{g['name']}” grubunun bileşimleri olamaz"
        seen = []
        codes = [t["code"] for t in (subtypes or {}).get("types", [])]
        for r in g["rows"]:
            if len(r["cells"]) != len(g["fields"]):
                return f"“{g['name']}” grubunda hücre sayısı alanlarınkinden farklı"
            if any(c["kind"] == "code" and c["code"] not in ok for c, ok in zip(r["cells"], listed)):
                return f"“{g['name']}” grubunda listede olmayan bir kod var"
            if "subtype" in r and r["subtype"] not in codes:
                return f"“{g['name']}” grubunda olmayan bir alt tür var"
            if r in seen:
                return f"“{g['name']}” grubunda bir bileşim iki kez var"
            seen.append(r)
    return None


def subtypes_problem(fields, st):
    """The contract's `subtypes_problem` (docs/adr/0422 §1): the subtype field a single-valued listed field, the
    subtypes its codes, each once, labels within 64 characters; each rule a field of the layer, not the subtype field,
    once; values of the field's list, each once, not none; a default not empty and offered by its subtype."""
    def key(f):
        return f.get("id") or f["name"]

    def many(f):
        return bool(f.get("multiple")) and f["kind"] == "text"

    sorter = next((f for f in fields if key(f) == st["field"]), None)
    if sorter is None or not sorter.get("values") or many(sorter):
        return f"“{st['field']}” alt tür alanı olamaz: katmanın tek değerli, listeli bir alanı olmalı"
    if not st["types"] or len(st["types"]) > 256:
        return "bir katmanın 1–256 alt türü olur"
    codes = [c["code"] for c in sorter["values"]]
    seen = set()
    for t in st["types"]:
        if t["code"] not in codes or t["code"] in seen:
            return f"“{t['code']}” alt türü listede yok ya da iki kez var"
        seen.add(t["code"])
        lab = t.get("label", "")
        if len(lab) > 64 or lab.strip() != lab:
            return f"“{lab}” bir alt tür adı olamaz"
        named = set()
        for r in t.get("fields", []):
            f = next((x for x in fields if key(x) == r["field"]), None)
            if f is None or key(f) == key(sorter) or r["field"] in named:
                return f"“{r['field']}” alanının “{t['code']}” alt türündeki kuralı olamaz"
            named.add(r["field"])
            if "values" in r:
                listed = [c["code"] for c in f.get("values") or []]
                if not f.get("values") or not r["values"] or len(set(r["values"])) != len(r["values"]) or any(
                        c not in listed for c in r["values"]):
                    return f"“{r['field']}” alanının “{t['code']}” alt türündeki değerleri olamaz"
            if "default" in r:
                d = r["default"]
                parts = [p.strip() for p in d.split(";") if p.strip()] if many(f) else [d]
                if not d or (f.get("values") and "values" in r and any(p not in r["values"] for p in parts)):
                    return f"“{r['field']}” alanının “{t['code']}” alt türündeki varsayılanı olamaz"
    return None


def _is_date(s):
    """A real calendar day written `YYYY-AA-GG`."""
    import datetime
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", s):
        return False
    try:
        datetime.date(int(s[:4]), int(s[5:7]), int(s[8:]))
    except ValueError:
        return False
    return True


def layer_rules_problem(fields, rules):
    """The contract's `layer_rules_problem` (docs/adr/0438 §1): at most 64 rules, each its id once, a name, an
    expression and a message within their lengths, its fields the layer's, each once (the expressions are the forms
    core's to compile)."""
    keys = [f.get("id", f["name"]) for f in fields]
    if len(rules) > 64:
        return "bir katmanın en çok 64 kayıt kuralı olur"
    seen = set()
    for r in rules:
        for k, most in (("id", 64), ("name", 64)):
            t = r[k]
            if not t.strip(JS_SPACE) or t.strip(JS_SPACE) != t or len(t) > most or any(unicodedata.category(c) == "Cc" for c in t):
                return f"kuralın {k} geçersiz"
        if r["id"] in seen:
            return f"“{r['id']}” kuralı iki kez var"
        seen.add(r["id"])
        if not r["rule"].strip(JS_SPACE) or len(r["rule"]) > 2000:
            return f"“{r['name']}” kuralının ifadesi geçersiz"
        if not r["message"].strip(JS_SPACE) or len(r["message"]) > 500:
            return f"“{r['name']}” kuralının iletisi geçersiz"
        named = r.get("fields", [])
        if any(k not in keys for k in named) or len(set(named)) != len(named):
            return f"“{r['name']}” kuralının alanları geçersiz"
    return None


def fold_tr(text):
    """The contract's `fold`: I is ı's, İ is i's, any other letter its lowercase when that is one letter."""
    out = []
    for c in text:
        if c == "I":
            out.append("ı")
        elif c == "İ":
            out.append("i")
        else:
            low = c.lower()
            out.append(low if len(low) == 1 else c)
    return "".join(out)


def layer_indexes_problem(fields, indexes):
    """The contract's `layer_indexes_problem` (docs/adr/0758 §1): at most 64 indexes, each its name once (folded the
    Turkish way) within its length, 1–32 fields of the layer by their keys, each once, none holding bytes,
    `nullsEqual` only with `unique`, no two over the same fields in the same order."""
    kinds = {f.get("id", f["name"]): f["kind"] for f in fields}
    if len(indexes) > 64:
        return "bir katmanın en çok 64 dizini olur"
    seen = []
    for x in indexes:
        t = x["name"]
        if not t.strip(JS_SPACE) or t.strip(JS_SPACE) != t or len(t) > 64 or any(unicodedata.category(c) == "Cc" for c in t):
            return "dizinin adı geçersiz"
        if fold_tr(t) in [fold_tr(o["name"]) for o in seen]:
            return f"“{t}” dizini iki kez var"
        named = x["fields"]
        if not 1 <= len(named) <= 32:
            return f"“{t}” dizininin 1–32 alanı olur"
        if any(k not in kinds for k in named) or len(set(named)) != len(named):
            return f"“{t}” dizininin alanları geçersiz"
        if any(kinds[k] == "binary" for k in named):
            return f"“{t}” dizini bayt tutan alana kurulmaz"
        if x.get("nullsEqual") and not x.get("unique"):
            return f"“{t}” dizini tekil değil; boşlar aynı sayılmaz"
        if any(o["fields"] == named for o in seen):
            return f"“{t}” dizini başka bir dizinin alanlarını aynı sırayla tutar"
        seen.append(x)
    return None


def fields_problem(fields):
    """The contract's `layer_fields_problem` (kentos_contracts::fields): a list that is not empty, each field's own
    rules, no name twice (folded)."""
    if not fields:
        return "katmanın alan listesi boş olamaz"
    seen = set()
    keys = set()
    for f in fields:
        name, kind = f["name"], f["kind"]
        if not name.strip(JS_SPACE) or name.strip(JS_SPACE) != name or len(name) > 64:
            return f"“{name}” alanının adı geçersiz"
        if any(ord(c) < 32 or 127 <= ord(c) < 160 for c in name):
            return f"“{name}” alanının adında denetim karakteri var"
        if "alias" in f and (not f["alias"].strip(JS_SPACE) or len(f["alias"]) > 64):
            return f"“{name}” alanının takma adı geçersiz"
        if "length" in f and (kind != "text" or not 1 <= f["length"] <= 10000):
            return f"“{name}” alanının uzunluğu geçersiz"
        if "scale" in f and (kind != "decimal" or f["scale"] > 15):
            return f"“{name}” alanının ondalık basamağı geçersiz"
        ends = [f[k] for k in ("min", "max") if k in f]
        if ends:
            # docs/adr/0436: a date, a date and time or a time of day too, its text sorting as written.
            temporal = {"date": r"\d{4}-\d{2}-\d{2}", "datetime": r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}",
                        "time": r"\d{2}:\d{2}:\d{2}"}
            if kind == "instant":
                moments = [_instant_moment(v) for v in ends]
                if None in moments:
                    return f"“{name}” alanının aralığı geçersiz"
                if len(ends) == 2 and moments[0] > moments[1]:
                    return f"“{name}” alanının en azı en çoğundan büyük"
            elif kind in temporal:
                if any(not re.fullmatch(temporal[kind], v) for v in ends):
                    return f"“{name}” alanının aralığı geçersiz"
                if len(ends) == 2 and ends[0] > ends[1]:
                    return f"“{name}” alanının en azı en çoğundan büyük"
            elif kind not in ("integer", "decimal", "bigint") or any(_canonical(kind, f.get("scale"), v) != v for v in ends):
                return f"“{name}” alanının aralığı geçersiz"
            elif len(ends) == 2 and _number(ends[0]) > _number(ends[1]):
                return f"“{name}” alanının en azı en çoğundan büyük"
        if "values" in f:
            vs = f["values"]
            if kind not in ("text", "integer", "decimal", "bigint") or not vs:
                return f"“{name}” alanının değer listesi geçersiz"
            codes = [c["code"] for c in vs]
            labels = [_fold(c["label"].strip(JS_SPACE)) for c in vs]
            if any(c == "" or (kind != "text" and _canonical(kind, f.get("scale"), c) != c) for c in codes):
                return f"“{name}” alanının değer listesinde geçersiz kod var"
            if any(not lb for lb in labels) or len(set(codes)) != len(codes) or len(set(labels)) != len(labels):
                return f"“{name}” alanının değer listesinde boş ya da iki kez yazılmış değer var"
            if f.get("multiple") and any(";" in c["code"] or ";" in c["label"] for c in vs):
                return f"“{name}” çok değerli; değer listesinde “;” olamaz"
            if all(c.get("retired") for c in vs):
                return f"“{name}” alanının bütün değerleri kullanımdan kalkmış"
            # Schema 60 (docs/adr/0438 §5): a value's description and days.
            for c in vs:
                if "description" in c and (not c["description"].strip(JS_SPACE) or len(c["description"]) > 500):
                    return f"“{name}” alanının “{c['code']}” değerinin açıklaması geçersiz"
                for k in ("from", "until"):
                    if k in c and not _is_date(c[k]):
                        return f"“{name}” alanının “{c['code']}” değerinin geçerlilik tarihi geçersiz"
                if "from" in c and "until" in c and c["from"] > c["until"]:
                    return f"“{name}” alanının “{c['code']}” değerinin geçerliliği bitişinden sonra başlıyor"
        # Schema 60 (docs/adr/0438 §3, §4): the range's left-out ends, the unit, unique.
        if f.get("minExclusive") and "min" not in f:
            return f"“{name}” alanının alt ucu en azı olmadan hariç tutulamaz"
        if f.get("maxExclusive") and "max" not in f:
            return f"“{name}” alanının üst ucu en çoğu olmadan hariç tutulamaz"
        if (f.get("minExclusive") or f.get("maxExclusive")) and "min" in f and "max" in f and (
                f["min"] == f["max"] if kind in ("date", "datetime", "time")
                else _instant_moment(f["min"]) == _instant_moment(f["max"]) if kind == "instant"
                else _number(f["min"]) == _number(f["max"])):
            return f"“{name}” alanının aralığı boş"
        if "unit" in f:
            u = f["unit"]
            if kind not in ("integer", "decimal", "bigint") or not u.strip(JS_SPACE) or u.strip(JS_SPACE) != u or len(u) > 16 \
                    or any(unicodedata.category(c) == "Cc" for c in u):
                return f"“{name}” alanının birimi geçersiz"
        if f.get("unique") and (kind == "boolean" or f.get("multiple")):
            return f"“{name}” alanı tekil olamaz"
        units = kind in ("integer", "bigint") or (kind == "decimal" and "scale" in f)
        if f.get("split") == "ratio" and not units:
            return f"“{name}” alanı oranla paylaştırılamaz"
        if f.get("merge") == "sum" and not units:
            return f"“{name}” alanı toplanamaz"
        if f.get("merge") in ("min", "max") and kind not in ("integer", "decimal"):
            return f"“{name}” alanında en küçüğü ve en büyüğü yalnız sayı alanlarında olur"
        if f.get("multiple") and kind != "text":
            return f"“{name}” alanı çok değerli olamaz"
        if "default" in f and not _default_fits(f, f["default"]):
            return f"“{name}” alanının varsayılanı alanın kurallarına uymuyor"
        # Schema 133 (docs/adr/0753): the bound column's texts: not blank, not padded, no control character.
        if "column" in f:
            c = f["column"]

            def bad(s, most):
                return not s.strip(JS_SPACE) or s.strip(JS_SPACE) != s or len(s) > most \
                    or any(unicodedata.category(ch) == "Cc" for ch in s)

            if "made" in c and bad(c["made"], MAX_MADE):
                return f"“{name}” alanında veritabanının verdiği değerin metni geçersiz"
            r = c.get("refers")
            if r and any(bad(r[k], MAX_REFERS_NAME) for k in ("table", "column", "label") if k in r):
                return f"“{name}” alanının başvurduğu tablonun adı geçersiz"
            if "check" in c and bad(c["check"], MAX_CHECK_SQL):
                return f"“{name}” alanının değerlerini veren kısıtın adı geçersiz"
        retired = [c["code"] for c in f.get("values", []) if c.get("retired")]
        parts = f["default"].split("; ") if f.get("multiple") and "default" in f else [f.get("default")]
        if "default" in f and any(p in retired for p in parts):
            return f"“{name}” alanının varsayılanı kullanımdan kalkmış bir değer"
        key = _fold(name)
        if key in seen:
            return f"“{name}” adlı iki alan var"
        seen.add(key)
        # Schema 60 (docs/adr/0401 §2): the stable id, and no field's key (its id, else its name) twice.
        if "id" in f:
            fid = f["id"]
            if not fid.strip(JS_SPACE) or fid.strip(JS_SPACE) != fid or len(fid) > 64 or any(ord(c) < 32 or 127 <= ord(c) < 160 for c in fid):
                return f"“{name}” alanının kimliği geçersiz"
        # Schema 60 (docs/adr/0430): the value list it links, by its id.
        if "domain" in f and (not f["domain"] or len(f["domain"]) > 64):
            return f"“{name}” alanının değer listesi kimliği geçersiz"
        stable = f.get("id", name)
        if stable in keys:
            return f"“{stable}” kimliği iki alanda var"
        keys.add(stable)
    return None


MOST_DOMAINS = 200


def domains_problem(domains):
    """The contract's `domains_problem` (docs/adr/0430): at most 200 lists, ids and names that hold (names unique,
    folded to lower case), a description within 500 characters, a coded list or a range, never both, not every code
    retired, the values and bounds a field of the list's kind could hold."""
    if len(domains) > MOST_DOMAINS:
        return f"projede en çok {MOST_DOMAINS} değer listesi olur"
    ids, names = set(), set()
    for d in domains:
        for k in ("id", "name"):
            t = d[k]
            if not t.strip() or t.strip() != t or len(t) > 64 or any(unicodedata.category(c) == "Cc" for c in t):
                return f"değer listesinin {k} geçersiz"
        if "description" in d and (not d["description"].strip() or len(d["description"]) > 500):
            return f"“{d['name']}” listesinin açıklaması geçersiz"
        ranged = "min" in d or "max" in d
        if ("values" in d) == ranged:
            return f"“{d['name']}” listesi ya kod listesi ya aralık olmalı"
        if "values" in d and all(c.get("retired") for c in d["values"]):
            return f"“{d['name']}” listesinin bütün kodları kullanımdan kalkmış"
        probe = {"name": d["name"], "kind": d["kind"],
                 **{k: d[k] for k in ("values", "min", "max", "minExclusive", "maxExclusive", "unit") if k in d}}
        problem = fields_problem([probe])
        if problem:
            return problem
        if d["id"] in ids:
            return f"“{d['id']}” kimlikli iki değer listesi var"
        if d["name"].lower() in names:
            return f"“{d['name']}” adlı iki değer listesi var"
        ids.add(d["id"])
        names.add(d["name"].lower())
    return None


# The forms' bounds (kentos_contracts::forms).
MOST_FORMS = 100
MOST_FORM_ITEMS = 500
MOST_FORM_RELEASES = 50
MOST_FORM_NAME = 64
# docs/adr/8057 §12: `ext.`, an extension's id (128) and its tool's (63).
MOST_EXTENSION_TOOL = 196
_EXTENSION_PART = re.compile(r"[a-z](?:[a-z0-9-]*[a-z0-9])?")
_PIN_DIGEST = re.compile(r"sha256:[0-9a-f]{64}")


def _action_tool_ok(tool):
    """A registered processing tool's id (docs/adr/0441 §6): dotted parts of ASCII letters and digits, a letter
    first, at most 64; an extension's tool `ext.<eklenti>.<araç>` (docs/adr/8057 §12) in lower-case letters, digits
    and hyphens, at most 196."""
    if tool.startswith("ext."):
        parts = tool[4:].split(".")
        return len(tool) <= MOST_EXTENSION_TOOL and len(parts) >= 3 and all(
            len(p) <= 63 and _EXTENSION_PART.fullmatch(p) for p in parts)
    parts = tool.split(".")
    return len(tool) <= MOST_FORM_NAME and len(parts) >= 2 and all(
        p and p[0].isascii() and p[0].isalpha() and all(c.isascii() and c.isalnum() for c in p) for p in parts)


def _action_pin_ok(pin, tool):
    """An extension tool's pin: that tool's extension, a version and a sha256 digest (docs/adr/8057 §12)."""
    if not tool.startswith("ext.") or not _action_tool_ok(tool):
        return False
    version = pin["version"]
    return (pin["extension"] == tool[4:].rsplit(".", 1)[0] and 0 < len(version) <= MOST_FORM_NAME
            and all(c.isascii() and (c.isalnum() or c in ".-+") for c in version)
            and _PIN_DIGEST.fullmatch(pin["digest"]) is not None)
MOST_FORM_TEXT = 1000
MOST_FORM_RULE = 2000
MOST_FORM_CHECKS = 20
MOST_FORM_DEPTH = 4


def canonical_json(v):
    """The canonical JSON of docs/adr/0253 §2 for the values a form holds (texts, whole numbers, true, lists, maps): no
    white space, keys by their UTF-8 bytes (code points), only the escapes JSON requires."""
    if v is True:
        return "true"
    if v is False:
        return "false"
    if v is None:
        return "null"
    if type(v) is int:
        return str(v)
    if type(v) is str:
        out = ['"']
        for c in v:
            o = ord(c)
            if c == '"':
                out.append('\\"')
            elif c == "\\":
                out.append("\\\\")
            elif c in "\b\f\n\r\t":
                out.append({"\b": "\\b", "\f": "\\f", "\n": "\\n", "\r": "\\r", "\t": "\\t"}[c])
            elif o < 0x20:
                out.append("\\u%04x" % o)
            else:
                out.append(c)
        out.append('"')
        return "".join(out)
    if type(v) is list:
        return "[" + ",".join(canonical_json(x) for x in v) + "]"
    if type(v) is dict:
        return "{" + ",".join(canonical_json(k) + ":" + canonical_json(v[k]) for k in sorted(v, key=lambda k: k.encode("utf-8"))) + "}"
    raise ValueError(f"formda beklenmeyen değer: {v!r}")


def _form_id_ok(i):
    return 1 <= len(i) <= MOST_FORM_NAME and all(c.isalnum() or c in "-_." for c in i)


def _form_name_ok(n):
    t = n.strip()
    return bool(t) and t == n and len(n) <= MOST_FORM_NAME and not any(unicodedata.category(c) == "Cc" for c in n)


def _form_text_ok(t, most):
    return len(t) <= most and not any(unicodedata.category(c) == "Cc" and c != "\n" for c in t)


def _rule_ok(r):
    return bool(r.strip()) and _form_text_ok(r, MOST_FORM_RULE)


def body_problem(body):
    """The contract's `body_problem`: unique ids that hold, tabs only at the top and alone there, four levels, 500 items,
    names, texts and rules within their lengths, one or two columns, checks with a rule and a message."""
    walked = []

    def walk(items, depth):
        for i in items:
            walked.append((depth, i))
            walk(i.get("items", []), depth + 1)

    walk(body["items"], 0)
    if len(walked) > MOST_FORM_ITEMS:
        return "formda çok öğe var"
    tops = [i for i in body["items"] if i["type"] == "tab"]
    if tops and len(tops) != len(body["items"]):
        return "formun üstünde sekmelerle başka öğeler var"
    # docs/adr/0437: a form of steps is one of two or more tabs.
    if body.get("steps") and len(tops) < 2:
        return "adım adım form en az iki sekmeden olur"
    seen = set()
    for depth, i in walked:
        iid = i["id"]
        if not _form_id_ok(iid):
            return f"“{iid}” bir öğe kimliği olamaz"
        if iid in seen:
            return f"“{iid}” kimliği iki kez kullanılmış"
        seen.add(iid)
        if depth >= MOST_FORM_DEPTH:
            return f"“{iid}” çok derinde"
        t = i["type"]
        if t == "tab" and (depth > 0 or not _form_name_ok(i["label"])):
            return f"“{iid}” sekmesi yalnız üstte ve adlı olur"
        if t == "tab" and "visibleWhen" in i and not _rule_ok(i["visibleWhen"]):
            return f"“{iid}” sekmesinin kuralı geçersiz"
        if t == "group":
            if "label" in i and not _form_name_ok(i["label"]):
                return f"“{iid}” grubunun adı geçersiz"
            if "columns" in i and i["columns"] not in (1, 2):
                return f"“{iid}” grubu bir ya da iki sütun olur"
            if "visibleWhen" in i and not _rule_ok(i["visibleWhen"]):
                return f"“{iid}” grubunun kuralı geçersiz"
        if t == "note" and (not i["text"].strip() or not _form_text_ok(i["text"], MOST_FORM_TEXT)):
            return f"“{iid}” notu geçersiz"
        if t == "related":
            # docs/adr/0404 §4: the objects of another layer whose field holds this record's id.
            if "label" in i and not _form_name_ok(i["label"]):
                return f"“{iid}” öğesinin adı geçersiz"
            if any(not i[k].strip() or len(i[k]) > MOST_FORM_NAME for k in ("layer", "field")):
                return f"“{iid}” öğesinin katmanı ve alanı yazılmalı"
            if "visibleWhen" in i and not _rule_ok(i["visibleWhen"]):
                return f"“{iid}” öğesinin kuralı geçersiz"
            cols = i.get("columns", [])
            if "columns" in i and not cols:
                return f"“{iid}” öğesinin boş sütun listesi yazılmaz"
            if len(cols) > 8 or len(set(cols)) != len(cols) or any(not c.strip() for c in cols):
                return f"“{iid}” öğesinin sütunları geçersiz"
            acts = i.get("actions", [])
            if len(set(acts)) != len(acts):
                return f"“{iid}” öğesinin eylemleri birer kez yazılır"
        if t == "attachments":
            if "label" in i and not _form_name_ok(i["label"]):
                return f"“{iid}” öğesinin adı geçersiz"
            lo, hi = i.get("min"), i.get("max")
            if any(n is not None and n > 100 for n in (lo, hi)) or (lo is not None and hi is not None and lo > hi):
                return f"“{iid}” öğesinin sayıları geçersiz"
            if "visibleWhen" in i and not _rule_ok(i["visibleWhen"]):
                return f"“{iid}” öğesinin kuralı geçersiz"
        if t in ("location", "divider") and "label" in i and not _form_name_ok(i["label"]):
            return f"“{iid}” öğesinin adı geçersiz"
        if t in ("location", "divider", "action") and "visibleWhen" in i and not _rule_ok(i["visibleWhen"]):
            return f"“{iid}” öğesinin kuralı geçersiz"
        if t == "action":
            # docs/adr/0441 §6, 0442 §5: a tool by its id, a step by its label, the others no target.
            kind = i.get("kind", "tool")
            if not _form_name_ok(i["label"]):
                return f"“{iid}” eylemi geçersiz"
            if kind == "tool":
                tool = i.get("tool")
                if tool is None or "step" in i or not _action_tool_ok(tool):
                    return f"“{iid}” eylemi geçersiz"
                if "pin" in i and not _action_pin_ok(i["pin"], tool):
                    return f"“{iid}” eyleminin sabitlemesi geçersiz"
            elif kind == "step":
                if "tool" in i or "step" not in i or not _form_name_ok(i["step"]) or "runs" in i or "pin" in i:
                    return f"“{iid}” eylemi geçersiz"
            elif "tool" in i or "step" in i or "runs" in i or "pin" in i:
                return f"“{iid}” eylemi geçersiz"
        if t == "field":
            if not i["field"].strip() or len(i["field"]) > MOST_FORM_NAME:
                return f"“{iid}” öğesinin alanı yazılmamış"
            if "label" in i and not _form_name_ok(i["label"]):
                return f"“{iid}” alanının etiketi geçersiz"
            if any(k in i and not _form_text_ok(i[k], MOST_FORM_TEXT) for k in ("help", "placeholder", "default")):
                return f"“{iid}” alanının bir metni çok uzun"
            if any(k in i and not _rule_ok(i[k]) for k in ("visibleWhen", "requiredWhen", "readOnlyWhen", "defaultExpr",
                                                         "calculate", "choiceFilter")):
                return f"“{iid}” öğesinin kuralı geçersiz"
            lk = i.get("lookup")
            if lk is not None:
                # docs/adr/0404 §1: a field's list from another layer; docs/adr/0439: its order,
                # columns, page, copies, stamp and tolerance.
                names = [lk["layer"], lk["key"]] + ([lk["label"]] if "label" in lk else []) + \
                    [n for m in lk.get("matches", []) for n in (m["field"], m["record"])] + \
                    ([lk["sort"]["field"]] if "sort" in lk else []) + lk.get("columns", []) + \
                    [n for c in lk.get("copy", []) for n in (c["from"], c["to"])] + \
                    ([lk["stamp"]] if "stamp" in lk else [])
                if any(not n.strip() or len(n) > MOST_FORM_NAME for n in names) \
                        or len(lk.get("matches", [])) > MOST_FORM_CHECKS \
                        or len(lk.get("copy", [])) > MOST_FORM_CHECKS \
                        or ("filter" in lk and not _rule_ok(lk["filter"])):
                    return f"“{iid}” alanının listesi geçersiz"
                tol = lk.get("spatial", {}).get("tolerance")
                if len(lk.get("columns", [])) > 4 or not 0 < lk.get("limit", 1) <= 1000 \
                        or (tol is not None and (tol != tol or tol in (float("inf"), float("-inf")) or tol < 0)):
                    return f"“{iid}” alanının listesinin sınırları geçersiz"
            if "minSearch" in i and not 0 < i["minSearch"] <= 10:
                return f"“{iid}” alanının aramaya başlama harf sayısı geçersiz"
            checks = i.get("checks", [])
            if len(checks) > MOST_FORM_CHECKS or any(not _rule_ok(c["rule"]) or not c["message"].strip() or not _form_text_ok(c["message"], MOST_FORM_TEXT) for c in checks):
                return f"“{iid}” alanının denetimi geçersiz"
    # docs/adr/0420: at most 50 scenarios, each named once, 1–64 characters, no white space at its ends.
    tests = body.get("tests", [])
    if len(tests) > 50:
        return f"Bir formda en çok 50 senaryo olur; {len(tests)} var."
    names = set()
    for t in tests:
        n = t["name"]
        if not n.strip() or n.strip() != n or len(n) > 64:
            return f"“{n}” bir senaryo adı olamaz"
        if n in names:
            return f"“{n}” senaryosu formda iki kez var."
        names.add(n)
    return None


def relations_problem(relations):
    """The contract's `relations_problem` (docs/adr/0405 §1): at most 100, ids and names that hold, ids unique, the
    layers and the field written."""
    if len(relations) > 100:
        return "projede çok ilişki var"
    ids = set()
    for r in relations:
        if not _form_id_ok(r["id"]) or r["id"] in ids:
            return f"“{r['id']}” bir ilişki kimliği olamaz ya da iki kez kullanılmış"
        ids.add(r["id"])
        if not _form_name_ok(r["name"]):
            return f"“{r['id']}” ilişkisinin adı geçersiz"
        if any(not r[k].strip() or len(r[k]) > MOST_FORM_NAME for k in ("parent", "child", "field")):
            return f"“{r['id']}” ilişkisinin katmanları ve alanı yazılmalı"
        # A parent key (docs/adr/9135) is never blank: none is not written.
        if "parentKey" in r and (not r["parentKey"].strip() or len(r["parentKey"]) > MOST_FORM_NAME):
            return f"“{r['id']}” ilişkisinin üst anahtarı boş olamaz"
    return None


def join_views_problem(views):
    """The contract's `join_views_problem` (docs/adr/0527): at most 50, each view's id and name holding, its layers
    and keys written, at most 200 fields none empty or twice, ids unique."""
    if len(views) > 50:
        return "projede çok birleşik görünüm var"
    ids = set()
    for v in views:
        if not _form_id_ok(v["id"]):
            return f"“{v['id']}” bir görünüm kimliği olamaz"
        if not _form_name_ok(v["name"]):
            return f"“{v['id']}” görünümünün adı geçersiz"
        if any(not v[k] for k in ("layer", "key", "withKey")):
            return f"“{v['name']}” görünümünün katmanları ve anahtarları yazılmalı"
        # docs/adr/0632 §1: the joined records are a layer's (`with`) or a source's table's (`source`), never both.
        source = v.get("source")
        if (source is None) == (not v["with"]):
            return f"“{v['name']}” görünümü ya bir katmanla ya bir kaynak tablosuyla birleşir"
        if source is not None:
            if not source["path"].strip() or not source["table"].strip():
                return f"“{v['name']}” görünümünün kaynak tablosunun yolu ya da adı yazılmamış"
            low = source["path"].lower()
            for scheme in ("postgresql://", "postgres://"):
                if low.startswith(scheme) and ":" in low[len(scheme):].split("@", 1)[0] and "@" in low[len(scheme):]:
                    return f"“{v['name']}” görünümünün kaynak adresinde parola var"
        # docs/adr/0632 §2: at most 20 summing columns, names holding and unique, a field for all but a count.
        aggregates = v.get("aggregates", [])
        if len(aggregates) > 20:
            return f"“{v['name']}” görünümünde çok toplama sütunu var"
        names = set()
        for a in aggregates:
            if not _form_name_ok(a["name"]) or a["name"] in names:
                return f"“{v['name']}” görünümünün toplama sütunlarının adları geçersiz"
            names.add(a["name"])
            if "field" not in a and a["how"] != "count":
                return f"“{a['name']}” toplama sütunu bir alan ister"
            if "field" in a and not a["field"]:
                return f"“{a['name']}” toplama sütununun alanı boş"
        fields = v.get("fields", [])
        if len(fields) > 200 or any(not f for f in fields) or len(set(fields)) != len(fields):
            return f"“{v['name']}” görünümünün alanları geçersiz"
        if v["id"] in ids:
            return f"“{v['id']}” kimlikli iki birleşik görünüm var"
        ids.add(v["id"])
    return None


def event_links_problem(links):
    """The contract's `event_links_problem` (docs/adr/0569): at most 50 links, each link's id and name holding, an
    event layer, 1-16 distinct route layers none the event layer, the field names written, a point link's measure or
    a line link's from and to (never the other's), a tolerance of zero or more; ids unique, an event layer of one
    link only and never another link's route layer."""
    if len(links) > 50:
        return "projede çok olay bağı var"
    ids, layers = set(), set()
    for l in links:
        if not _form_id_ok(l["id"]):
            return f"“{l['id']}” bir bağ kimliği olamaz"
        if not _form_name_ok(l["name"]):
            return f"“{l['id']}” bağının adı geçersiz"
        routes = l["routes"]
        if not l["events"] or not 1 <= len(routes) <= 16 or any(not r for r in routes) or len(set(routes)) != len(routes) \
                or l["events"] in routes:
            return f"“{l['name']}” bağının katmanları geçersiz"
        names = [l["routeField"], l["eventRoute"]] + [l[k] for k in ("measure", "from", "to", "offset") if k in l]
        if any(not n for n in names):
            return f"“{l['name']}” bağının bir alanı boş"
        if l["kind"] == "point":
            if "measure" not in l or "from" in l or "to" in l:
                return f"“{l['name']}” nokta bağının ölçü alanı yanlış"
        elif "from" not in l or "to" not in l or "measure" in l:
            return f"“{l['name']}” çizgi bağının ölçü alanları yanlış"
        if "tolerance" in l and not l["tolerance"] >= 0:
            return f"“{l['name']}” bağının toleransı geçersiz"
        if l["id"] in ids:
            return f"“{l['id']}” kimlikli iki olay bağı var"
        if l["events"] in layers:
            return f"“{l['events']}” katmanının olayları iki bağda"
        ids.add(l["id"])
        layers.add(l["events"])
    for l in links:
        if any(l["events"] in m["routes"] for m in links):
            return f"“{l['events']}” katmanı hem olay hem rota katmanı"
    return None


def forms_problem(forms):
    """The contract's `forms_problem`: at most 100 forms with ids and names that hold, ids unique, a layer, bodies that
    hold, releases numbered on from the first with their body's digest (the first 32 hex digits of the SHA-256 of its
    canonical JSON), at most 50, `enforce` only with a release."""
    if len(forms) > MOST_FORMS:
        return "projede çok form var"
    ids = set()
    for f in forms:
        if not _form_id_ok(f["id"]) or f["id"] in ids:
            return f"“{f['id']}” bir form kimliği olamaz ya da iki kez kullanılmış"
        ids.add(f["id"])
        if not _form_name_ok(f["name"]):
            return f"“{f['id']}” formunun adı geçersiz"
        if not f["layer"].strip():
            return f"“{f['name']}” formunun katmanı yazılmamış"
        problem = body_problem(f["draft"])
        if problem:
            return problem
        releases = f.get("releases", [])
        if len(releases) > MOST_FORM_RELEASES:
            return f"“{f['name']}” formunun çok yayını var"
        for k, r in enumerate(releases):
            if r["version"] == 0 or r["version"] != releases[0]["version"] + k:
                return f"“{f['name']}” formunun yayınları sırayla numaralanmamış"
            problem = body_problem(r["body"])
            if problem:
                return problem
            if r["digest"] != hashlib.sha256(canonical_json(r["body"]).encode("utf-8")).hexdigest()[:32]:
                return f"“{f['name']}” formunun {r['version']}. yayınının özeti içeriğine uymuyor"
            if "note" in r and not _form_text_ok(r["note"], MOST_FORM_TEXT):
                return f"“{f['name']}” formunun yayın notu çok uzun"
        if f.get("enforce") and not releases:
            return f"“{f['name']}” formu yayınlanmadan kuralları uygulanamaz"
        # docs/adr/0441 §5: at most 200 comments, numbered once, with a text.
        comments = f.get("comments", [])
        if len(comments) > 200 or len({c["id"] for c in comments}) != len(comments) or any(
                c["id"] == 0 or not c["text"].strip() or not _form_text_ok(c["text"], MOST_FORM_TEXT) for c in comments):
            return f"“{f['name']}” formunun yorumları geçersiz"
    return None


def _default_fits(f, d):
    """Whether a default is a value of its field in its canonical text."""
    kind = f["kind"]
    s = d.strip(JS_SPACE)
    if not s:
        return False
    if kind == "text":
        ok = "length" not in f or len(d) <= f["length"]
        codes = [c["code"] for c in f.get("values", [])]
        if f.get("multiple"):
            # docs/adr/0408 §1, 0409 §1: listed codes in the list's order, free values in theirs, once each,
            # joined with "; ", each trimmed and not empty.
            parts = d.split("; ")
            ok = ok and all(p and p.strip(JS_SPACE) == p and ";" not in p for p in parts) and len(set(parts)) == len(parts)
            if not codes:
                return ok
            return ok and all(p in codes for p in parts) and [c for c in codes if c in parts] == parts
        return ok and ("values" not in f or d in codes)
    if kind == "date":
        m = re.fullmatch(r"([0-9]{4})-([0-9]{2})-([0-9]{2})", d)
        if not m:
            return False
        y, mo, da = (int(x) for x in m.groups())
        import calendar

        return 1 <= y <= 9999 and 1 <= mo <= 12 and 1 <= da <= calendar.monthrange(y, mo)[1]
    if kind == "boolean":
        return d in ("true", "false")
    if _canonical(kind, f.get("scale"), d) != d:
        return False
    if "values" in f and d not in [c["code"] for c in f["values"]]:
        return False
    if "min" in f and _number(d) < _number(f["min"]):
        return False
    return not ("max" in f and _number(d) > _number(f["max"]))


def choices_problem(choices):
    """What is wrong with a project's datum choices together (kentos_contracts::crs::choices_problem), or None."""
    pairs = []
    for t in choices:
        if t["from"] == t["to"]:
            return "datum seçimi iki ayrı datum arasında olur"
        if not t["name"].strip():
            return "datum seçiminin adı boş olamaz"
        if ("helmert" in t) == ("grid" in t):
            return "datum seçimi ya yedi parametre ya ızgaradır, yalnız biri"
        if "helmert" in t:
            problem = helmert_problem(t["helmert"])
            if problem:
                return problem
        else:
            g = t["grid"]
            if not re.fullmatch(r"[0-9a-f]{64}", g["id"]):
                return "ızgaranın kimliği küçük harfli 64 onaltılık rakamla SHA-256 olmalı"
            if g["size"] == 0:
                return "ızgaranın boyu 0 olamaz"
            if "accuracy" in g and not (math.isfinite(g["accuracy"]) and g["accuracy"] >= 0):
                return "doğruluk 0 ya da büyük bir sayı olmalı"
        pair = frozenset((t["from"], t["to"]))
        if pair in pairs:
            return "bir datum çifti için en çok bir seçim olur"
        pairs.append(pair)
    return None



def parameter_name_ok(name):
    """A parameter's name (docs/adr/0334 §3): a letter or `_` first, then letters, digits and `_`, at most 64
    characters, not a function's name nor `pi`."""
    return (
        bool(name)
        and (name[0].isalpha() or name[0] == "_")
        and all(c.isalnum() or c == "_" for c in name)
        and len(name) <= PARAMETER_NAME_MAX
        and name != "pi"
        and name not in PARAMETER_FUNCTIONS
    )


def expression_names(text):
    """The parameter names an expression reads (docs/adr/0334 §3), parsed by its grammar; ValueError when it is not
    one: numbers (with a unit right after), names, + - * / ^, parentheses, the functions with their argument counts."""
    if len(text) > EXPRESSION_MAX:
        raise ValueError("ifade çok uzun")
    at, names = 0, set()

    def space():
        nonlocal at
        while at < len(text) and text[at].isspace():
            at += 1

    def peek():
        space()
        return text[at] if at < len(text) else None

    def summ(depth):
        nonlocal at
        product(depth)
        while peek() in ("+", "-"):
            at += 1
            product(depth)

    def product(depth):
        nonlocal at
        power(depth)
        while peek() in ("*", "/"):
            at += 1
            power(depth)

    def power(depth):
        nonlocal at
        if depth > 64:
            raise ValueError("ifade çok derin")
        if peek() in ("+", "-"):
            at += 1
            return power(depth + 1)
        atom(depth + 1)
        if peek() == "^":
            at += 1
            power(depth + 1)

    def atom(depth):
        nonlocal at
        c = peek()
        if c is None:
            raise ValueError("ifade yarım kaldı")
        if c == "(":
            at += 1
            summ(depth + 1)
            if peek() != ")":
                raise ValueError("“)” bekleniyordu")
            at += 1
            return
        m = re.match(r"(\d+\.?\d*|\.\d+)", text[at:])
        if m:
            at += m.end()
            e = re.match(r"[eE][+-]?\d+", text[at:])
            if e:
                at += e.end()
            u = re.match(r"\w+", text[at:])
            if u:
                if u.group(0) not in LITERAL_UNITS:
                    raise ValueError(f"“{u.group(0)}” bilinen bir birim değil")
                at += u.end()
            return
        m = re.match(r"[^\W\d]\w*", text[at:])
        if not m:
            raise ValueError(f"“{c}” beklenmiyordu")
        word = m.group(0)
        at += m.end()
        if peek() == "(":
            if word not in PARAMETER_FUNCTIONS:
                raise ValueError(f"“{word}” bilinen bir işlev değil")
            at += 1
            count = 0
            if peek() != ")":
                while True:
                    summ(depth + 1)
                    count += 1
                    if peek() in (",", ";"):
                        at += 1
                        continue
                    break
            if peek() != ")":
                raise ValueError("“)” bekleniyordu")
            at += 1
            if count != PARAMETER_FUNCTIONS[word]:
                raise ValueError(f"“{word}” {PARAMETER_FUNCTIONS[word]} değer alır")
            return
        if word in PARAMETER_FUNCTIONS:
            raise ValueError(f"“{word}” bir işlevdir")
        if word != "pi":
            names.add(word)

    if peek() is None:
        raise ValueError("ifade boş")
    summ(0)
    if peek() is not None:
        raise ValueError(f"“{peek()}” beklenmiyordu")
    return names


class KcadError(Exception):
    """A file the reader refuses: `code` is from the specification's table (§9)."""

    def __init__(self, code, message):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


def sniff(data):
    """What a file is by content (spec §8): kcad, kcad-damaged, json, empty or foreign."""
    if data[: len(MAGIC)] == MAGIC:
        return "kcad"
    if data[: len(MAGIC_PREFIX)] == MAGIC_PREFIX:
        return "kcad-damaged"
    rest = data[3:] if data[:3] == b"\xef\xbb\xbf" else data
    rest = rest.lstrip(b" \t\r\n")
    if not rest:
        return "empty"
    if rest[:1] == b"{":
        return "json"
    return "foreign"


def _u16(data, at):
    return int.from_bytes(data[at : at + 2], "little")


def _u64(data, at):
    return int.from_bytes(data[at : at + 8], "little")


def read_header(data):
    """Checks the container in the specification's order (§4); returns the header and the payload."""
    size = len(data)
    if size == 0:
        raise KcadError("empty", "Dosya boş; içinde çizim yok.")
    if data[: len(MAGIC)] != MAGIC:
        if data[: len(MAGIC_PREFIX)] == MAGIC_PREFIX:
            if size < len(MAGIC) and MAGIC.startswith(bytes(data)):
                raise KcadError("truncated", f"Dosya eksik: {size} bayt, imza bile tamamlanmıyor.")
            raise KcadError("damaged_signature", "KCAD imzası bozuk: dosya metin olarak aktarılmış (satır sonları değişmiş) olabilir.")
        raise KcadError("not_kcad", "KCAD (v2) çizim dosyası değil: imza yok.")
    if size < FIXED_HEADER:
        raise KcadError("truncated", f"Dosya eksik: başlık {FIXED_HEADER} bayt olmalı, dosya {size} bayt.")
    major, minor, min_reader = data[9], data[10], data[11]
    if major != MAJOR:
        raise KcadError("unsupported_version", f"KCAD ana sürümü {major}; bu okuyucu yalnız {MAJOR}'yi okur.")
    if min_reader > MINOR:
        raise KcadError("newer_version", f"Dosya en az KCAD {MAJOR}.{min_reader} okuyucusu istiyor; bu okuyucu {MAJOR}.{MINOR}.")
    header_length = _u16(data, 12)
    encoding, codec = data[14], data[15]
    payload_length = _u64(data, 16)
    decoded_length = _u64(data, 24)
    flags = _u16(data, 32)
    count = _u16(data, 34)
    if header_length < FIXED_HEADER:
        raise KcadError("bad_header", f"Başlık uzunluğu {header_length}; en az {FIXED_HEADER} olmalı.")
    if payload_length > MAX_PAYLOAD or decoded_length > MAX_PAYLOAD:
        raise KcadError("too_large", f"Yük {max(payload_length, decoded_length)} bayt; sınır {MAX_PAYLOAD}.")
    total = header_length + payload_length + HASH_SIZE
    if size < total:
        raise KcadError("truncated", f"Dosya eksik: {total} bayt olmalı, {size} bayt var.")
    if size > total:
        raise KcadError("trailing_data", f"Dosyanın sonunda {size - total} fazla bayt var.")
    if hashlib.sha256(data[: size - HASH_SIZE]).digest() != bytes(data[size - HASH_SIZE :]):
        raise KcadError("hash_mismatch", "SHA-256 özeti tutmuyor: dosya bozulmuş.")
    if minor < min_reader:
        raise KcadError("bad_header", f"Küçük sürüm {minor}, en az okuyucu sürümünden ({min_reader}) küçük.")
    if flags != 0:
        raise KcadError("bad_header", f"Bilinmeyen başlık bayrakları: {flags:#06x}.")
    if count > MAX_EXTENSIONS:
        raise KcadError("bad_header", f"{count} zorunlu uzantı; en çok {MAX_EXTENSIONS}.")
    extensions = []
    at = FIXED_HEADER
    for _ in range(count):
        if at >= header_length:
            raise KcadError("bad_header", "Uzantı listesi başlığın dışına taşıyor.")
        length = data[at]
        name = bytes(data[at + 1 : at + 1 + length])
        if not 1 <= length <= MAX_EXTENSION_NAME or at + 1 + length > header_length or not set(name) <= EXTENSION_CHARS:
            raise KcadError("bad_header", "Uzantı adı geçersiz.")
        extensions.append(name.decode("ascii"))
        at += 1 + length
    if at != header_length:
        raise KcadError("bad_header", "Başlık uzunluğu uzantı listesiyle bitmiyor.")
    if encoding != ENCODING_CBOR_PROFILE_1:
        raise KcadError("unknown_encoding", f"Yük kodlaması {encoding} tanımsız.")
    if codec != CODEC_NONE:
        raise KcadError("unknown_codec", f"Sıkıştırma kodeki {codec} tanımsız.")
    if decoded_length != payload_length:
        raise KcadError("bad_header", "Sıkıştırmasız yükte çözülmüş uzunluk yük uzunluğuna eşit olmalı.")
    unknown = [name for name in extensions if name not in KNOWN_EXTENSIONS]
    if unknown:
        raise KcadError("unknown_extension", f"Tanınmayan zorunlu uzantı: {', '.join(unknown)}.")
    header = {
        "major": major,
        "minor": minor,
        "minReader": f"{MAJOR}.{min_reader}",
        "headerLength": header_length,
        "encoding": encoding,
        "codec": codec,
        "payloadLength": payload_length,
        "sha256": bytes(data[size - HASH_SIZE :]).hex(),
        "extensions": extensions,
    }
    return header, bytes(data[header_length : header_length + payload_length])


class _Cbor:
    """A decoder of the KentOS CBOR profile: every rule of spec §5 is checked while reading."""

    def __init__(self, data):
        self.data = data
        self.pos = 0

    def fail(self, code, message):
        raise KcadError(code, f"{message} (yükün {self.pos}. baytı)")

    def need(self, n):
        if self.pos + n > len(self.data):
            self.fail("cbor_truncated", "Yük bir öğenin ortasında bitiyor")

    def head(self):
        self.need(1)
        initial = self.data[self.pos]
        self.pos += 1
        major, info = initial >> 5, initial & 31
        if info < 24:
            return major, info, info
        if info in (28, 29, 30):
            self.fail("malformed", f"Ayrılmış ek bilgi {info}")
        if info == 31:
            if major in (2, 3, 4, 5):
                self.fail("indefinite_length", "Belirsiz uzunluk kullanılamaz")
            self.fail("malformed", "Yerinde olmayan belirsiz uzunluk ya da kırma baytı")
        if major == 7:
            return major, info, None
        size = {24: 1, 25: 2, 26: 4, 27: 8}[info]
        self.need(size)
        arg = int.from_bytes(self.data[self.pos : self.pos + size], "big")
        self.pos += size
        if arg < {24: 24, 25: 256, 26: 65536, 27: 1 << 32}[info]:
            self.fail("non_shortest", f"{arg} en kısa biçimde yazılmamış")
        return major, info, arg

    def item(self, depth):
        major, info, arg = self.head()
        if major == 0:
            return arg
        if major == 1:
            return -1 - arg
        if major in (2, 3):
            if arg > MAX_STRING:
                self.fail("too_long", f"{arg} baytlık dizgi; sınır {MAX_STRING}")
            self.need(arg)
            raw = self.data[self.pos : self.pos + arg]
            self.pos += arg
            if major == 2:
                return bytes(raw)
            try:
                return bytes(raw).decode("utf-8")
            except UnicodeDecodeError:
                self.fail("invalid_utf8", "Metin geçerli UTF-8 değil")
        if major in (4, 5):
            if depth > MAX_DEPTH:
                self.fail("too_deep", f"İç içe derinlik {MAX_DEPTH}'ı aşıyor")
            if arg > MAX_ITEMS:
                self.fail("too_long", f"{arg} öğe; sınır {MAX_ITEMS}")
            if (arg if major == 4 else 2 * arg) > len(self.data) - self.pos:
                self.fail("cbor_truncated", f"{arg} öğe yükte kalan baytlara sığmıyor")
            if major == 4:
                return [self.item(depth + 1) for _ in range(arg)]
            result = {}
            previous = None
            for _ in range(arg):
                self.need(1)
                if self.data[self.pos] >> 5 != 3:
                    self.fail("non_text_key", "Harita anahtarı metin değil")
                start = self.pos
                key = self.item(depth + 1)
                raw = bytes(self.data[start : self.pos])
                if previous is not None:
                    if raw == previous:
                        self.fail("duplicate_key", f"“{key}” anahtarı iki kez yazılmış")
                    if raw < previous:
                        self.fail("unsorted_keys", f"“{key}” anahtarı sırasında değil")
                previous = raw
                result[key] = self.item(depth + 1)
            return result
        if major == 6:
            self.fail("tag", "CBOR etiketi kullanılamaz")
        if info == 20:
            return False
        if info == 21:
            return True
        if info == 22:
            return None
        if info in (25, 26):
            self.fail("narrow_float", "Kayan noktalı sayı binary64 (8 bayt) yazılmalı")
        if info == 27:
            self.need(8)
            (value,) = struct.unpack(">d", self.data[self.pos : self.pos + 8])
            self.pos += 8
            if math.isnan(value) or math.isinf(value):
                self.fail("non_finite", "NaN ya da sonsuz sayı yazılamaz")
            return value
        self.fail("simple_value", "Bu basit değer kullanılamaz (yalnız true, false, null)")


def decode_payload(payload):
    """The payload as Python values: dict, list, str, bytes, int, float, bool, None."""
    decoder = _Cbor(payload)
    value = decoder.item(1)
    if decoder.pos != len(payload):
        decoder.fail("cbor_trailing", "Yükte belgeden sonra fazladan bayt var")
    return value


# ── Document schemas 2 to 10 (spec §6) ──────────────────────────────────


def view_id_of_name(name):
    """A named view's id from its name (docs/adr/0345 §2): `v-` and the name's FNV-1a, 32 bits, 8 lowercase hex digits."""
    h = 0x811C9DC5
    for b in name.encode():
        h = ((h ^ b) * 0x01000193) & 0xFFFFFFFF
    return f"v-{h:08x}"


def tile_problem(t):
    """A tile's rule (ADR 9388): an asset id trimmed, not empty, at most 200 letters; a size above 0 and at most 10⁶; a
    raster image edge to edge (no spacing, no stagger); an SVG's spacing each above 0 and at most 10⁶."""
    a = t["asset"]
    if not a.strip() or a != a.strip() or len(a) > 200:
        return "karonun çizimi kitaplıkta bir öğenin kimliği olmalı (boş değil, en çok 200 harf)"
    if not (math.isfinite(t["size"]) and 0.0 < t["size"] <= MAX_PATTERN_SIZE):
        return "karonun boyu sıfırdan büyük ve sonlu olmalı"
    if t["kind"] == "raster":
        if t.get("stagger"):
            return "görüntü karosu kenar kenara dizilir; kaydırması olmaz"
        if "spacing" in t:
            return "görüntü karosu kenar kenara dizilir; aralığı olmaz"
        return None
    if "spacing" in t and not all(math.isfinite(x) and 0.0 < x <= MAX_PATTERN_SIZE for x in t["spacing"]):
        return "karoların aralığı sıfırdan büyük ve sonlu olmalı"
    return None


class _Schema:
    """Checks the decoded payload and turns it into the contract's JSON form (`DocumentSnapshotV2`)."""

    def __init__(self, extensions=()):
        self.path = []
        # The required extensions the file names (spec §3.6.1): their fields are read only then.
        self.pens = PENS_EXTENSION in extensions
        self.symbol_places = SYMBOL_PLACES_EXTENSION in extensions
        self.symbol_of = SYMBOL_OF_EXTENSION in extensions
        self.hatch_backgrounds = HATCH_BACKGROUNDS_EXTENSION in extensions
        self.hatch_tiles = HATCH_TILES_EXTENSION in extensions
        self.pattern_categories = PATTERN_CATEGORIES_EXTENSION in extensions
        self.annotative_inserts = ANNOTATIVE_INSERTS_EXTENSION in extensions
        self.working_elevation = WORKING_ELEVATION_EXTENSION in extensions
        self.xyz = XYZ_EXTENSION in extensions
        self.plan_parts = PLAN_PARTS_EXTENSION in extensions
        self.uids = []
        self.seen = set()
        # What the payload's schema lets an object hold: its own line weight (schema 3 and up), vertex elevations
        # (schema 4 and up), an area's parts (schema 5 and up), blocks (schema 6 and up), a text's extras (schema 7).
        self.weights = False
        self.elevations = False
        self.parts = False
        self.line_parts = False
        self.linked_texts = False
        self.paragraphs = False
        self.styles = False
        self.blocks = False
        self.texts = False
        # While a block definition's objects are read: how many so far (they have no persistent ids).
        self.inside = None
        # The definitions' ids and places, once read; where each insert inside them is.
        self.index = {}
        self.movable = {}
        self.dynamics = {}

    def where(self):
        return "/".join(self.path) or "(kök)"

    def fail(self, code, message):
        raise KcadError(code, f"{self.where()}: {message}")

    def at(self, segment, check, value):
        self.path.append(str(segment))
        try:
            return check(value)
        finally:
            self.path.pop()

    # Scalars.

    def text(self, v):
        if type(v) is not str:
            self.fail("wrong_type", "metin olmalı")
        return v

    def float(self, v):
        if type(v) is not float:
            self.fail("wrong_type", "float64 olmalı")
        return v

    def uint(self, bits):
        def check(v):
            if type(v) is not int:
                self.fail("wrong_type", "tam sayı olmalı")
            if not 0 <= v < (1 << bits):
                self.fail("bad_value", f"{v} aralık dışında (0…{(1 << bits) - 1})")
            return v

        return check

    def bool(self, v):
        if type(v) is not bool:
            self.fail("wrong_type", "true ya da false olmalı")
        return v

    def enum(self, values):
        def check(v):
            self.text(v)
            if v not in values:
                self.fail("bad_value", f"“{v}” bilinmiyor ({', '.join(values)})")
            return v

        return check

    def id16(self, v):
        if type(v) is not bytes:
            self.fail("wrong_type", "16 baytlık bayt dizgisi olmalı")
        if len(v) != 16:
            self.fail("bad_value", f"{len(v)} bayt; kimlik 16 bayt olmalı")
        if v == bytes(16):
            self.fail("bad_value", "kimlik boş (sıfır) olamaz")
        return uuid_text(v)

    def sha256(self, v):
        if type(v) is not bytes:
            self.fail("wrong_type", "32 baytlık bayt dizgisi olmalı")
        if len(v) != 32:
            self.fail("bad_value", f"{len(v)} bayt; SHA-256 32 bayt olmalı")
        return v.hex()

    # Compounds.

    def array(self, item):
        def check(v):
            if type(v) is not list:
                self.fail("wrong_type", "dizi olmalı")
            return [self.at(i, item, x) for i, x in enumerate(v)]

        return check

    def point(self, v):
        if type(v) is not list:
            self.fail("wrong_type", "nokta [x, y] dizisi olmalı")
        if len(v) != 2:
            self.fail("bad_value", f"nokta 2 sayı olmalı, {len(v)} var")
        return {"x": self.at(0, self.float, v[0]), "y": self.at(1, self.float, v[1])}

    def bounds(self, v):
        if type(v) is not list:
            self.fail("wrong_type", "sınırlar [minX, minY, maxX, maxY] dizisi olmalı")
        if len(v) != 4:
            self.fail("bad_value", f"sınırlar 4 sayı olmalı, {len(v)} var")
        names = ("minX", "minY", "maxX", "maxY")
        return {n: self.at(i, self.float, x) for i, (n, x) in enumerate(zip(names, v))}

    def keyed(self, of):
        """A map of text keys to values `of` reads."""
        def read(v):
            if type(v) is not dict:
                self.fail("wrong_type", "harita olmalı")
            return {k: self.at(k, of, x) for k, x in v.items()}
        return read

    def attrs(self, v):
        if type(v) is not dict:
            self.fail("wrong_type", "harita olmalı")
        return {k: self.at(k, self.text, x) for k, x in v.items()}

    def any(self, v):
        """An opaque part: JSON-compatible values, integers within JSON's 64-bit range."""
        if v is None or type(v) in (bool, str, float):
            return v
        if type(v) is int:
            if not -(1 << 63) <= v < (1 << 64):
                self.fail("bad_value", f"{v} 64 bit tam sayı aralığının dışında")
            return v
        if type(v) is list:
            return [self.at(i, self.any, x) for i, x in enumerate(v)]
        if type(v) is dict:
            return {k: self.at(k, self.any, x) for k, x in v.items()}
        self.fail("wrong_type", "JSON'la gösterilebilen bir değer olmalı (bayt dizgisi olamaz)")

    def not_null(self, v):
        if v is None:
            self.fail("bad_value", "null yazılmaz; değer yoksa alan hiç yazılmaz")
        return self.any(v)

    def fields(self, table, rename=None):
        """A map with the given fields: {key: (check, required)}; unknown keys and missing required ones are refused."""

        def check(v):
            if type(v) is not dict:
                self.fail("wrong_type", "harita olmalı")
            for key in v:
                if key not in table:
                    self.path.append(key)
                    self.fail("unknown_field", "bilinmeyen alan")
            for key, (_, required) in table.items():
                if required and key not in v:
                    self.path.append(key)
                    self.fail("missing_field", "zorunlu alan yok")
            return {(rename or {}).get(k, k): self.at(k, table[k][0], x) for k, x in v.items()}

        return check

    # The document.

    def root(self, v):
        if type(v) is not dict:
            self.fail("wrong_type", "yük bir harita olmalı")
        if v.get("format") != DOCUMENT_FORMAT:
            self.fail("schema_format", f"KentOS çizimi değil (format ≠ {DOCUMENT_FORMAT})")
        version = v.get("version")
        if type(version) is not int or version not in SCHEMAS:
            self.fail("schema_version", f"belge şeması sürümü {version!r} okunamıyor (desteklenen: {', '.join(map(str, SCHEMAS))})")
        # In an older schema these fields are unknown ones.
        self.weights = version >= SCHEMA_WITH_LINE_WEIGHTS
        self.elevations = version >= SCHEMA_WITH_ELEVATIONS
        self.parts = version >= SCHEMA_WITH_PARTS
        self.line_parts = version >= SCHEMA_WITH_LINE_PARTS
        self.linked_texts = version >= SCHEMA_WITH_LINKED_TEXTS
        self.paragraphs = version >= SCHEMA_WITH_PARAGRAPHS
        self.styles = version >= SCHEMA_WITH_STYLES
        self.tables = version >= SCHEMA_WITH_TABLES
        self.hatches = version >= SCHEMA_WITH_HATCH_PATTERNS
        self.images = version >= SCHEMA_WITH_IMAGES
        self.rasters = version >= SCHEMA_WITH_RASTERS
        self.point_clouds = version >= SCHEMA_WITH_POINT_CLOUDS
        self.multidim = version >= SCHEMA_WITH_MULTIDIM
        self.measures = version >= SCHEMA_WITH_MEASURES
        self.attachments = version >= SCHEMA_WITH_ATTACHMENTS
        self.compose = version >= SCHEMA_WITH_COMPOSE
        self.addresses = version >= SCHEMA_WITH_ADDRESSES
        self.dim_refs = version >= SCHEMA_WITH_DIMENSION_REFS
        self.sheets = version >= SCHEMA_WITH_SHEETS
        self.requests = version >= SCHEMA_WITH_REQUESTS
        self.polyline_extras = version >= SCHEMA_WITH_POLYLINE_EXTRAS
        self.nurbs = version >= SCHEMA_WITH_NURBS
        self.look = version >= SCHEMA_WITH_LOOK
        self.ucs = version >= SCHEMA_WITH_UCS
        self.imperial = version >= SCHEMA_WITH_IMPERIAL
        self.subref_extras = version >= SCHEMA_WITH_SUBREF_EXTRAS
        self.views = version >= SCHEMA_WITH_VIEWS
        self.arrays = version >= SCHEMA_WITH_ARRAYS
        self.wipeouts = version >= SCHEMA_WITH_WIPEOUTS
        self.frozen = version >= SCHEMA_WITH_FROZEN
        self.patterns = version >= SCHEMA_WITH_PATTERNS
        self.block_extras = version >= SCHEMA_WITH_BLOCK_EXTRAS
        self.block_cards = version >= SCHEMA_WITH_BLOCK_CARDS
        self.dynamic_blocks = version >= SCHEMA_WITH_DYNAMIC_BLOCKS
        self.dim_rules = version >= SCHEMA_WITH_DIMENSION_RULES
        self.dim_options = version >= SCHEMA_WITH_DIMENSION_OPTIONS
        self.dim_marks = version >= SCHEMA_WITH_DIMENSION_MARKS
        self.overrides = version >= SCHEMA_WITH_OVERRIDES
        self.annotative = version >= SCHEMA_WITH_ANNOTATIVE
        self.paragraph_layout = version >= SCHEMA_WITH_PARAGRAPH_LAYOUT
        self.standard_docs = version >= SCHEMA_WITH_STANDARD_DOCS
        self.review_notes = version >= SCHEMA_WITH_REVIEW_NOTES
        self.approved_sheet_templates = version >= SCHEMA_WITH_APPROVED_SHEET_TEMPLATES
        self.shx_fonts = version >= SCHEMA_WITH_SHX_FONTS
        self.table_style_defs = version >= SCHEMA_WITH_TABLE_STYLES
        self.dimension_text_styles = version >= SCHEMA_WITH_DIMENSION_TEXT_STYLES
        self.leader_text_styles = version >= SCHEMA_WITH_LEADER_TEXT_STYLES
        self.map_work = version >= SCHEMA_WITH_MAP_WORK
        self.map_work_relative = version >= SCHEMA_WITH_MAP_WORK_RELATIVE
        self.map_survey = version >= SCHEMA_WITH_MAP_SURVEY
        self.map_surfaces = version >= SCHEMA_WITH_MAP_SURFACES
        self.surface_edits = version >= SCHEMA_WITH_SURFACE_EDITS
        self.map_platforms = version >= SCHEMA_WITH_MAP_PLATFORMS
        self.map_drawings = version >= SCHEMA_WITH_MAP_DRAWINGS
        self.cutfill_drawings = version >= SCHEMA_WITH_CUTFILL_DRAWINGS
        self.pipe_profile_drawings = version >= SCHEMA_WITH_PIPE_PROFILE_DRAWINGS
        self.sheet_contour_drawings = version >= SCHEMA_WITH_SHEET_CONTOUR_DRAWINGS
        self.work_stamps = version >= SCHEMA_WITH_WORK_STAMPS
        self.known_velocities = version >= SCHEMA_WITH_KNOWN_VELOCITIES
        self.gnss_network = version >= SCHEMA_WITH_GNSS_NETWORK
        self.standard_exceptions = version >= SCHEMA_WITH_STANDARD_EXCEPTIONS
        self.long_patterns = version >= SCHEMA_WITH_LONG_PATTERNS
        self.shape_resources = version >= SCHEMA_WITH_SHAPE_RESOURCES
        self.text_engine = version >= SCHEMA_WITH_TEXT_ENGINE
        self.text_fields = version >= SCHEMA_WITH_TEXT_FIELDS
        self.multileader = version >= SCHEMA_WITH_MULTILEADER
        self.table_cells = version >= SCHEMA_WITH_TABLE_CELLS
        self.hatch_boundaries = version >= SCHEMA_WITH_HATCH_BOUNDARIES
        self.hatch_gaps = version >= SCHEMA_WITH_HATCH_GAPS
        self.hatch_extras = version >= SCHEMA_WITH_HATCH_EXTRAS
        self.forms = version >= SCHEMA_WITH_FORMS
        self.constraints = version >= SCHEMA_WITH_CONSTRAINTS
        self.sources = version >= SCHEMA_WITH_SOURCES
        self.walls = version >= SCHEMA_WITH_WALLS
        self.wall_joins = version >= SCHEMA_WITH_WALL_JOINS
        self.openings = version >= SCHEMA_WITH_OPENINGS
        self.spaces = version >= SCHEMA_WITH_SPACES
        self.space_columns = version >= SCHEMA_WITH_SPACE_COLUMNS
        self.space_scope = version >= SCHEMA_WITH_SPACE_SCOPE
        self.space_sources = version >= SCHEMA_WITH_SPACE_SOURCES
        self.space_separators = version >= SCHEMA_WITH_SPACE_SEPARATORS
        self.space_choices = version >= SCHEMA_WITH_SPACE_CHOICES
        self.dimension_sets = version >= SCHEMA_WITH_DIMENSION_SETS
        self.dimension_set_edges = version >= SCHEMA_WITH_DIMENSION_SET_EDGES
        self.railings = version >= SCHEMA_WITH_RAILINGS
        self.space_voids = version >= SCHEMA_WITH_SPACE_VOIDS
        self.stair_arcs = version >= SCHEMA_WITH_STAIR_ARCS
        self.dim_cross = version >= SCHEMA_WITH_DIMENSION_CROSS
        self.recesses = version >= SCHEMA_WITH_RECESSES
        self.level_state = version >= SCHEMA_WITH_LEVEL_STATE
        self.dim_levels = version >= SCHEMA_WITH_DIMENSION_LEVELS
        self.schedule_columns = version >= SCHEMA_WITH_SCHEDULE_COLUMNS
        self.slabs = version >= SCHEMA_WITH_SLABS
        self.ramp_levels = version >= SCHEMA_WITH_RAMP_LEVELS
        self.stair_levels = version >= SCHEMA_WITH_STAIR_LEVELS
        self.grid_column_forms = version >= SCHEMA_WITH_GRID_COLUMN_FORMS
        self.casework = version >= SCHEMA_WITH_CASEWORK
        self.dimension_set_spans = version >= SCHEMA_WITH_DIMENSION_SET_SPANS
        self.dimension_set_scales = version >= SCHEMA_WITH_DIMENSION_SET_SCALES
        self.audit_exceptions = version >= SCHEMA_WITH_AUDIT_EXCEPTIONS
        self.fixtures = version >= SCHEMA_WITH_FIXTURES
        self.arch_elements = version >= SCHEMA_WITH_ARCH_ELEMENTS
        self.tags = version >= SCHEMA_WITH_TAGS
        self.viewmarks = version >= SCHEMA_WITH_VIEWMARKS
        self.phases = version >= SCHEMA_WITH_PHASES
        self.xrefs = version >= SCHEMA_WITH_XREFS
        self.xref_paths = version >= SCHEMA_WITH_XREF_PATHS
        self.clipping = version >= SCHEMA_WITH_CLIPPING
        self.heights = version >= SCHEMA_WITH_HEIGHTS
        self.network_turns = version >= SCHEMA_WITH_NETWORK_TURNS
        self.georef = version >= SCHEMA_WITH_GEOREF
        self.join_views = version >= SCHEMA_WITH_JOIN_VIEWS
        self.recorded_time = version >= SCHEMA_WITH_RECORDED_TIME
        self.source_bases = version >= SCHEMA_WITH_SOURCE_BASES
        self.source_field_bases = version >= SCHEMA_WITH_SOURCE_FIELD_BASES
        self.network_terminals = version >= SCHEMA_WITH_NETWORK_TERMINALS
        self.network_configs = version >= SCHEMA_WITH_NETWORK_CONFIGS
        self.network_profiles = version >= SCHEMA_WITH_NETWORK_PROFILES
        self.timed_closures = version >= SCHEMA_WITH_TIMED_CLOSURES
        self.linear_events = version >= SCHEMA_WITH_LINEAR_EVENTS
        self.profile_files = version >= SCHEMA_WITH_PROFILE_FILES
        self.source_crs = version >= SCHEMA_WITH_SOURCE_CRS
        self.exception_digests = version >= SCHEMA_WITH_EXCEPTION_DIGESTS
        self.topology_reviews = version >= SCHEMA_WITH_TOPOLOGY_REVIEWS
        self.georef_crs = version >= SCHEMA_WITH_GEOREF_CRS
        self.lineage = version >= SCHEMA_WITH_LINEAGE
        self.layer_geometry = version >= SCHEMA_WITH_LAYER_GEOMETRY
        self.tile_tables = version >= SCHEMA_WITH_RASTER_TILES
        self.field_kinds = version >= SCHEMA_WITH_FIELD_KINDS
        self.join_sources = version >= SCHEMA_WITH_JOIN_SOURCES
        self.datasets = version >= SCHEMA_WITH_DATASETS
        self.withheld_fields = version >= SCHEMA_WITH_WITHHELD_FIELDS
        self.field_columns = version >= SCHEMA_WITH_FIELD_COLUMNS
        self.table_constraints = version >= SCHEMA_WITH_TABLE_CONSTRAINTS
        self.cad_work = version >= SCHEMA_WITH_CAD_WORK
        self.road_work = version >= SCHEMA_WITH_ROAD_WORK
        self.road_pavement = version >= SCHEMA_WITH_ROAD_PAVEMENT
        self.road_pivot = version >= SCHEMA_WITH_ROAD_PIVOT
        self.road_grades = version >= SCHEMA_WITH_ROAD_GRADES
        self.road_ove = version >= SCHEMA_WITH_ROAD_OVE
        self.road_speed = version >= SCHEMA_WITH_ROAD_SPEED
        self.road_places = version >= SCHEMA_WITH_ROAD_PLACES
        self.road_cloud_heights = version >= SCHEMA_WITH_ROAD_CLOUD_HEIGHTS
        self.road_cloud_conversions = version >= SCHEMA_WITH_ROAD_CLOUD_CONVERSIONS
        self.road_approval_sources = version >= SCHEMA_WITH_ROAD_APPROVAL_SOURCES
        self.plan_cut = version >= SCHEMA_WITH_PLAN_CUT
        self.line_groups = version >= SCHEMA_WITH_LINE_GROUPS
        self.ellipse_tags = version >= SCHEMA_WITH_ELLIPSE_TAGS
        self.opening_codes = version >= SCHEMA_WITH_OPENING_CODES
        self.paiy_areas = version >= SCHEMA_WITH_PAIY_AREAS
        self.zoning = version >= SCHEMA_WITH_ZONING
        self.land_shares = version >= SCHEMA_WITH_LAND_SHARES
        self.site_plan = version >= SCHEMA_WITH_SITE_PLAN
        self.local_rules = version >= SCHEMA_WITH_LOCAL_RULES
        self.sprinklers = version >= SCHEMA_WITH_SPRINKLERS
        self.provision_tables = version >= SCHEMA_WITH_PROVISION_TABLES
        self.room_list = version >= SCHEMA_WITH_ROOM_LIST
        self.opening_specs = version >= SCHEMA_WITH_OPENING_SPECS
        self.opening_phases = version >= SCHEMA_WITH_OPENING_PHASES
        self.renovation_view = version >= SCHEMA_WITH_RENOVATION_VIEW
        self.slab_layers = version >= SCHEMA_WITH_SLAB_LAYERS
        self.room_heights = version >= SCHEMA_WITH_ROOM_HEIGHTS
        self.beams = version >= SCHEMA_WITH_BEAMS
        self.column_material = version >= SCHEMA_WITH_COLUMN_MATERIAL
        self.beam_roles = version >= SCHEMA_WITH_BEAM_ROLES
        self.roofs = version >= SCHEMA_WITH_ROOFS
        self.roof_parts = version >= SCHEMA_WITH_ROOF_PARTS
        self.roof_edges = version >= SCHEMA_WITH_ROOF_EDGES
        self.roof_downpipes = version >= SCHEMA_WITH_ROOF_DOWNPIPES
        self.stair_winders = version >= SCHEMA_WITH_STAIR_WINDERS
        self.railing_objects = version >= SCHEMA_WITH_RAILING_OBJECTS
        self.grid_bonds = version >= SCHEMA_WITH_GRID_BONDS
        self.column_side_bonds = version >= SCHEMA_WITH_COLUMN_SIDE_BONDS
        self.module_scope = version >= SCHEMA_WITH_MODULE_SCOPE
        self.section_breaks = version >= SCHEMA_WITH_SECTION_BREAKS
        self.volume_curve = version >= SCHEMA_WITH_VOLUME_CURVE
        self.corridor_sampling = version >= SCHEMA_WITH_CORRIDOR_SAMPLING
        self.haul_sorting = version >= SCHEMA_WITH_HAUL_SORTING
        self.profile_crossings = version >= SCHEMA_WITH_PROFILE_CROSSINGS
        self.volume_history = version >= SCHEMA_WITH_VOLUME_HISTORY
        self.haul_approval = version >= SCHEMA_WITH_HAUL_APPROVAL
        self.haul_network = version >= SCHEMA_WITH_HAUL_NETWORK
        self.volume_states = version >= SCHEMA_WITH_VOLUME_STATES
        self.cut_benches = version >= SCHEMA_WITH_CUT_BENCHES
        self.slope_transitions = version >= SCHEMA_WITH_SLOPE_TRANSITIONS
        self.volume_grid = version >= SCHEMA_WITH_VOLUME_GRID
        self.extraction = version >= SCHEMA_WITH_EXTRACTION
        self.layer_indexes = version >= SCHEMA_WITH_LAYER_INDEXES
        self.arc_edge_bonds = version >= SCHEMA_WITH_ARC_EDGE_BONDS
        self.block_publications = version >= SCHEMA_WITH_BLOCK_PUBLICATIONS
        self.block_parameter_groups = version >= SCHEMA_WITH_BLOCK_PARAMETER_GROUPS
        self.block_type_values = version >= SCHEMA_WITH_BLOCK_TYPE_VALUES
        self.lattice_arrays = version >= SCHEMA_WITH_LATTICE_ARRAYS
        self.arch_bonds = version >= SCHEMA_WITH_ARCH_BONDS
        self.boundary_bonds = version >= SCHEMA_WITH_BOUNDARY_BONDS
        self.drawing_provenance = version >= SCHEMA_WITH_DRAWING_PROVENANCE
        self.approved_objects = version >= SCHEMA_WITH_APPROVED_OBJECTS
        self.approved_parts = version >= SCHEMA_WITH_APPROVED_PARTS
        self.approved_values = version >= SCHEMA_WITH_APPROVED_VALUES
        self.work_profiles = version >= SCHEMA_WITH_WORK_PROFILES
        self.gnss_sessions = version >= SCHEMA_WITH_GNSS_SESSIONS
        self.parcel_drafts = version >= SCHEMA_WITH_PARCEL_DRAFTS
        self.surface_pastes = version >= SCHEMA_WITH_SURFACE_PASTES
        self.review_decisions = version >= SCHEMA_WITH_REVIEW_DECISIONS
        self.parcel_register = version >= SCHEMA_WITH_PARCEL_REGISTER
        self.zoning_drafts = version >= SCHEMA_WITH_ZONING_DRAFTS
        self.cloud_poses = version >= SCHEMA_WITH_CLOUD_POSES
        self.kept_adjustments = version >= SCHEMA_WITH_KEPT_ADJUSTMENTS
        self.monitoring_reviews = version >= SCHEMA_WITH_MONITORING_REVIEWS
        self.tool_layers = version >= SCHEMA_WITH_TOOL_LAYERS
        # A module's data versions (schema 254): what a mass (architecture data 45) needs.
        self.module_data = version >= SCHEMA_WITH_MODULE_VERSIONS
        self.layer_mobile = version >= SCHEMA_WITH_LAYER_MOBILE
        self.name_links = version >= SCHEMA_WITH_NAME_LINKS
        self.building_parts = version >= SCHEMA_WITH_BUILDING_PARTS
        self.opening_types = version >= SCHEMA_WITH_OPENING_TYPES
        self.building_program = version >= SCHEMA_WITH_BUILDING_PROGRAM
        self.view_recipes = version >= SCHEMA_WITH_VIEW_RECIPES
        self.modules = version >= SCHEMA_WITH_MODULES
        self.recipe_detail = version >= SCHEMA_WITH_RECIPE_DETAIL
        self.special_doors = version >= SCHEMA_WITH_SPECIAL_DOORS
        self.module_units = version >= SCHEMA_WITH_MODULE_UNITS
        self.module_storeys = version >= SCHEMA_WITH_MODULE_STOREYS
        self.slide_more = version >= SCHEMA_WITH_SLIDE_MORE
        self.option_combos = version >= SCHEMA_WITH_OPTION_COMBOS
        self.instance_storeys = version >= SCHEMA_WITH_INSTANCE_STOREYS
        self.view_templates = version >= SCHEMA_WITH_VIEW_TEMPLATES
        self.program_shares = version >= SCHEMA_WITH_PROGRAM_SHARES
        self.materials = version >= SCHEMA_WITH_MATERIALS
        self.options = version >= SCHEMA_WITH_OPTIONS
        self.multi_slide = version >= SCHEMA_WITH_MULTI_SLIDE
        self.unit_schedules = version >= SCHEMA_WITH_UNIT_SCHEDULES
        self.text_paths = version >= SCHEMA_WITH_TEXT_PATHS
        self.layer_fields = version >= SCHEMA_WITH_LAYER_FIELDS
        self.blocks = version >= SCHEMA_WITH_BLOCKS
        self.texts = version >= SCHEMA_WITH_TEXT_EXTRAS
        self.leaders = version >= SCHEMA_WITH_LEADERS
        self.dimensions = version >= SCHEMA_WITH_DIMENSIONS
        self.layer_snap = version >= SCHEMA_WITH_LAYER_SNAP
        self.drawing_unit = version >= SCHEMA_WITH_DRAWING_UNIT
        self.second_srid = version >= SCHEMA_WITH_SECOND_SRID
        self.custom_crs = version >= SCHEMA_WITH_CUSTOM_CRS
        self.survey_fields = version >= SCHEMA_WITH_SURVEY
        self.traverse_tolerances = version >= SCHEMA_WITH_TRAVERSE_TOLERANCES
        self.ground = version >= SCHEMA_WITH_GROUND
        self.layer_states = version >= SCHEMA_WITH_LAYER_STATES
        self.topology = version >= SCHEMA_WITH_TOPOLOGY
        self.survey_sigmas = version >= SCHEMA_WITH_SURVEY_SIGMAS
        self.annotation = version >= SCHEMA_WITH_ANNOTATION
        self.services = version >= SCHEMA_WITH_SERVICES
        self.networks = version >= SCHEMA_WITH_NETWORKS
        self.temporal = version >= SCHEMA_WITH_TEMPORAL
        self.filters = version >= SCHEMA_WITH_FILTERS
        self.labels = version >= SCHEMA_WITH_LABELS
        self.variables = version >= SCHEMA_WITH_VARIABLES
        modules = {"modules": (self.module_versions, False)} if version >= SCHEMA_WITH_MODULE_VERSIONS else {}
        # The GIS data's version (docs/adr/8057 §15); `module_versions` reads it before the document.
        self.gis_version = 0
        self.arch_version = 0
        checked = self.fields({"format": (self.text, True), **modules, "version": (self.uint(32), True), "document": (self.document, True)})(v)
        return checked["document"]

    def module_versions(self, m):
        """`modules` (schema 254, docs/adr/8054 §10): each module's and, under `ext`, each extension's version of its data,
        above 0, neither map empty. A version newer than this reader knows, a module it does not know and an extension's
        data are a newer KentOS's file (schema_version), refused before the document."""
        if type(m) is not dict:
            self.fail("wrong_type", "modül sürümleri bir harita olmalı")
        if not m:
            self.fail("bad_value", "boş modül sürümleri yazılmaz")

        def version(x):
            if type(x) is not int:
                self.fail("wrong_type", "sürüm bir sayı olmalı")
            if x == 0:
                self.fail("bad_value", "sürüm 0 yazılmaz: sürümünü yükseltmemiş modül yazılmaz")
            if x > 0xFFFF:
                self.fail("bad_value", "sürüm en çok 65535")

        ext = m.get("ext")
        if ext is not None:
            if type(ext) is not dict:
                self.fail("wrong_type", "eklenti sürümleri bir harita olmalı")
            if not ext:
                self.fail("bad_value", "boş eklenti sürümleri yazılmaz")
            for x in ext.values():
                version(x)
        for k, x in m.items():
            if k != "ext":
                version(x)
        for k, x in m.items():
            if k == "ext":
                continue
            if k not in MODULE_VERSIONS:
                self.fail("schema_version", f"bu sürümün tanımadığı bir modülün (`{k}`, sürüm {x}) verisi")
            name, known = MODULE_VERSIONS[k]
            if x > known:
                self.fail("schema_version", f"{name} verisi sürüm {x}; bu okuyucunun bildiği: {known}")
        self.gis_version = m.get("gis", 0)
        self.arch_version = m.get("arch", 0)
        if ext:
            first, x = next(iter(ext.items()))
            self.fail("schema_version", f"`{first}` eklentisinin verisi (sürüm {x})")
        return m

    def document(self, v):
        d = self.fields(
            {
                "name": (self.text, True),
                **({"blocks": (self.definitions, False)} if self.blocks else {}),
                "layers": (self.array(self.layer), True),
                "origin": (self.point, True),
                "styles": (self.fields({"items": (self.array(self.any), True), "categories": (self.array(self.any), True)}), True),
                "entities": (self.array(self.entity), True),
                "homeView": (self.bounds, False),
                "settings": (self.settings, True),
                "projectId": (self.id16, False),
                "activeLayer": (self.text, True),
                "migratedFrom": (self.source, False),
                **({"sheets": (self.sheets_, False)} if self.sheets else {}),
                **({"requests": (self.requests_, False)} if self.requests else {}),
                **({"arrays": (self.arrays_, False)} if self.arrays else {}),
                **({"constraints": (self.constraints_, False)} if self.constraints else {}),
                **({"dimensionSets": (self.dimension_sets_, False)} if self.dimension_sets else {}),
                **({"casework": (self.casework_, False)} if self.casework else {}),
            }
        )(v)
        # Schema 53's rules (docs/adr/0300 §1), once the blocks and the objects are known.
        if "arrays" in d:
            self.check_arrays(d["arrays"], [b["id"] for b in d.get("blocks", [])], set(self.uids))
        # Schema 73's rules (docs/adr/0334 §1), once the objects are known.
        if "constraints" in d:
            self.check_constraints(d["constraints"], set(self.uids))
        # Schema 32's links (docs/adr/0208 §2).
        links = service_links_problem(d["layers"], d["settings"].get("connections", []), d["entities"])
        if links:
            place, words = links
            self.path.extend(place.split("/"))
            self.fail("bad_value", words)
        # Schema 34's tree rules (docs/adr/0210 §2).
        tree = scenarios_problem(d["layers"])
        if tree:
            self.path.append("layers")
            self.fail("bad_value", tree)
        # Schema 35's tree rule (docs/adr/0211 §2).
        tree = filters_problem(d["layers"])
        if tree:
            self.path.append("layers")
            self.fail("bad_value", tree)
        # Schema 36's tree rule (docs/adr/0212 §2).
        tree = labels_problem(d["layers"])
        if tree:
            self.path.append("layers")
            self.fail("bad_value", tree)
        # Schema 40's tree rule (docs/adr/0225 §4, §5).
        tree = infos_problem(d["layers"])
        if tree:
            self.path.append("layers")
            self.fail("bad_value", tree)
        # Schema 41's tree rule (docs/adr/0226 §3, §4).
        tree = composes_problem(d["layers"])
        if tree:
            self.path.append("layers")
            self.fail("bad_value", tree)
        out = {
            "format": DOCUMENT_FORMAT,
            "version": DOCUMENT_VERSION,
            "name": d["name"],
            "settings": d["settings"],
            "origin": d["origin"],
        }
        if "homeView" in d:
            out["homeView"] = d["homeView"]
        out["layers"] = d["layers"]
        out["activeLayer"] = d["activeLayer"]
        out["entities"] = d["entities"]
        out["uids"] = list(self.uids)
        if not self.shape_resources and any(i.get("kind")=="asset" and i.get("format")=="shx" for i in d["styles"]["items"] if isinstance(i,dict)):
            self.fail("unknown_field", "SHX kaynakları belge şeması 164 gerektirir")
        seen_shapes=set()
        for item in d["styles"]["items"]:
            if not isinstance(item,dict) or item.get("kind")!="asset" or item.get("format")!="shx":
                continue
            file=item.get("file","")
            if not isinstance(file,str) or not file or len(file.encode())>255 or any(c in file for c in "/\\:") or any(unicodedata.category(c)=="Cc" for c in file) or not file.lower().endswith(".shx") or item.get("id")!="shx:"+file.lower() or item["id"] in seen_shapes:
                self.fail("bad_value","SHX dosya adı veya kimliği geçersiz")
            seen_shapes.add(item["id"])
            text=item.get("data","")
            prefix="data:application/x-autocad-shx;base64,"
            if not isinstance(text,str) or not text.startswith(prefix) or len(text)-len(prefix)>((4*1024*1024+2)//3)*4:
                self.fail("bad_value","SHX gömülü verisi geçersiz")
            try:
                raw=base64.b64decode(text[len(prefix):],validate=True)
            except ValueError:
                self.fail("bad_value","SHX base64 verisi geçersiz")
            if len(raw)>4*1024*1024 or base64.b64encode(raw).decode()!=text[len(prefix):] or hashlib.sha256(raw).hexdigest()!=item.get("sha256") or not raw.startswith(SHX_FORMS_164 + SHX_FONT_FORMS):
                self.fail("bad_value","SHX veri özeti veya biçimi geçersiz")
            # docs/adr/1120 §4: unifont and Big Font resources are schema 184; a unifont that forbids embedding
            # (its definition record's type bit 1) is never a resource.
            if raw.startswith(SHX_FONT_FORMS) and not self.shx_fonts:
                self.fail("bad_value","SHX unifont ve Big Font kaynakları belge şeması 184 gerektirir")
            if raw.startswith(SHX_FONT_FORMS[0]):
                at=len(SHX_FONT_FORMS[0])+4
                size=int.from_bytes(raw[at:at+2],"little") if len(raw)>=at+2 else -1
                record=raw[at+2:at+2+size]
                end=record.find(b"\0")
                rest=record[end+1:] if size>=0 and len(record)==size and end>=0 else b""
                if len(rest)!=6 or rest[5]!=0 or rest[4]&1:
                    self.fail("bad_value","SHX unifont tanımı geçersiz veya gömülmesine izin vermiyor")
        out["styles"] = d["styles"]
        if "blocks" in d:
            out["blocks"] = d["blocks"]
        if "projectId" in d:
            out["projectId"] = d["projectId"]
        if "migratedFrom" in d:
            out["migratedFrom"] = d["migratedFrom"]
        if "sheets" in d:
            out["sheets"] = d["sheets"]
        if "arrays" in d:
            out["arrays"] = d["arrays"]
        if "constraints" in d:
            out["constraints"] = d["constraints"]
        if "dimensionSets" in d:
            out["dimensionSets"] = d["dimensionSets"]
        if "casework" in d:
            out["casework"] = d["casework"]
        if "requests" in d:
            out["requests"] = d["requests"]
        return out

    def casework_(self, v):
        """Schema 127 (docs/adr/0727 §5): the kitchen runs, the contract's JSON: each run's id, its recipe (the command's
        input without an expected revision), a wall face tie or null for each leg, its objects by persistent id with
        their part and number, why it broke. At most 10 000 runs and 10 000 objects a run, an object in one run."""
        try:
            return self.casework_checked(v)
        except KcadError as error:
            raise KcadError("bad_value", error.message) from error

    def casework_recipe(self, value):
        """A kitchen run's recipe (docs/adr/0727 §5): `cad.casework.run`'s input without an expected revision."""
        def nonempty(check):
            def read(v):
                result = self.array(check)(v)
                if not result:
                    self.fail("bad_value", "boş isteğe bağlı liste yazılmaz")
                return result
            return read

        def finite(v):
            v = self.float(v)
            if not math.isfinite(v):
                self.fail("bad_value", "sayı sonlu olmalı")
            return v

        def point(v):
            return self.fields({"x": (finite, True), "y": (finite, True)})(v)

        setting = self.fields({
            "module": (self.uint(32), True), "width": (finite, False),
            "hand": (self.enum(("left", "right")), False),
        })
        end = self.enum(("start", "end"))
        placement = {}
        if self.arch_version >= ARCH_WITH_CASEWORK_PLACEMENT:
            placement = {"level": (self.text, False),
                         "fillerEnds": (nonempty(lambda v: None if v is None else end(v)), False)}
        recipe = self.fields({
            **placement,
            "layerId": (self.text, True), "from": (point, True), "through": (nonempty(point), False),
            "to": (point, True), "side": (self.enum(("left", "right")), False), "module": (finite, False),
            "depth": (finite, False), "corner": (self.enum(("blind", "open")), False),
            "sink": (self.uint(32), False), "cooktop": (self.uint(32), False), "dishwasher": (self.uint(32), False),
            "oven": (self.bool, False), "fridge": (self.enum(("start", "end")), False),
            "perModule": (nonempty(setting), False), "upper": (self.bool, False), "color": (self.text, False),
            "lineWeight": (finite, False),
        })(value)
        if "level" in recipe and not recipe["level"].strip():
            self.fail("bad_value", "mutfak dizisinin katı boş")
        if len(recipe.get("fillerEnds", [])) > 1 + len(recipe.get("through", [])):
            self.fail("bad_value", "dizide bulunmayan kol için dolgu ucu verilmiş")
        return recipe

    def casework_checked(self, v):
        def uid(value):
            value = self.text(value)
            if not UUID_TEXT.fullmatch(value) or value == "00000000-0000-0000-0000-000000000000":
                self.fail("bad_value", "mutfak dizisinin kimliği dolu, küçük harfli UUID olmalı")
            return value

        def nonempty(check):
            def read(value):
                result = self.array(check)(value)
                if not result:
                    self.fail("bad_value", "boş isteğe bağlı liste yazılmaz")
                return result
            return read

        recipe = self.casework_recipe
        tie_fields = self.fields({
            "wall": (uid, True), "edge": (self.uint(32), True), "face": (self.enum(("left", "right")), True),
        })

        def tie(value):
            return None if value is None else tie_fields(value)

        member = self.fields({
            "uid": (uid, True),
            "part": (self.enum(("module", "sink", "cooktop", "fridge", "upper", "filler", "corner", "counter")), True),
            "index": (self.uint(32), False),
        })
        runs = nonempty(self.fields({
            "id": (uid, True), "recipe": (recipe, True), "ties": (self.array(tie), True),
            "members": (self.array(member), True), "broken": (self.enum(("wallGone", "notBuilt")), False),
        }))(v)
        if len(runs) > 10000:
            self.fail("bad_value", "çok fazla mutfak dizisi")
        ids, members = set(), set()
        for run in runs:
            if run["id"] in ids:
                self.fail("bad_value", "mutfak dizisinin kimliği yineleniyor")
            ids.add(run["id"])
            r = run["recipe"]
            if not r["layerId"]:
                self.fail("bad_value", "mutfak dizisinin katmanı boş")
            corners = len(r.get("through", []))
            if corners > 2:
                self.fail("bad_value", "mutfak dizisi en çok iki köşelidir")
            if len(run["ties"]) != corners + 1:
                self.fail("bad_value", "mutfak dizisinin her kolunun bir duvar bağı yeri olmalı")
            if len(run["members"]) > 10000:
                self.fail("bad_value", "mutfak dizisinin nesne sınırı aşıldı")
            for m in run["members"]:
                if m["uid"] in members:
                    self.fail("bad_value", "mutfak dizisinin nesnesi iki dizide")
                members.add(m["uid"])
        return runs

    def dimension_sets_(self, v):
        """Schema 113: JSON-shaped ids/points, recipes and stable ordinary member ids.

        A recipe is preserved when a host disappears; shape validation deliberately
        does not prune unresolved sources. Object/layer integrity is the application's.
        """
        try:
            return self.dimension_sets_checked(v)
        except KcadError as error:
            # This JSON-shaped root field has one shape-error code, like the Rust reader.
            raise KcadError("bad_value", error.message) from error

    def dimension_sets_checked(self, v):
        def uid(value):
            value = self.text(value)
            if not UUID_TEXT.fullmatch(value) or value == "00000000-0000-0000-0000-000000000000":
                self.fail("bad_value", "ölçü dizisinin kimliği dolu, küçük harfli UUID olmalı")
            return value
        row = self.enum(("openings", "overall", "walls", "grids"))
        def source(value):
            def place(value):
                if type(value) is not dict:
                    self.fail("bad_value", "kaynak yeri harita olmalı")
                kind = value.get("kind")
                # A grid's end (start, end) since schema 128 (docs/adr/0729).
                table = {"kind": (self.enum(("vertex", "center", "start", "end")), True)}
                if kind == "vertex":
                    table.update({key:(self.uint(32), True) for key in ("part", "ring", "index")})
                result = self.fields(table)(value)
                if any(result.get(key, 0) > SUBREF_INDEX_LIMIT for key in ("part", "ring", "index")):
                    self.fail("bad_value", "kaynak yerinin sırası çok büyük")
                return result
            return self.fields({"uid": (uid, True), "place": (place, True)})(value)
        def look(value):
            table = {
                "dimStyle": (self.style_id, False), "arrow": (self.enum(DIMENSION_ARROWS), False),
                "arrowSize": (self.size(True), False), "extOffset": (self.size(False), False),
                "extBeyond": (self.size(False), False), "textGap": (self.size(False), False),
                "textPlace": (self.enum(("centre",)), False), "decimals": (self.decimals, False),
                "unit": (self.enum(("mm", "cm", "m", "in", "ft")), False),
                "prefix": (self.affix("prefix"), False), "suffix": (self.affix("suffix"), False),
                "font": (self.enum(DRAWING_FONTS), False), "dimLineColor": (self.dimension_colour("dimLineColor"), False),
                "dimLineWeight": (self.dimension_weight("dimLineWeight"), False), "dimLineType": (self.enum(LINE_TYPES), False),
                "extColor": (self.dimension_colour("extColor"), False), "extWeight": (self.dimension_weight("extWeight"), False),
                "extLineType": (self.enum(LINE_TYPES), False), "textColor": (self.dimension_colour("textColor"), False),
                "options": (self.dimension_options, False), "overrides": (self.overrides_of(DIMENSION_OVERRIDES), False),
            }
            return self.fields(table)(value)
        segment = {"row": (row, True), "a": (source, True), "b": (source, True)}
        def nonempty_array(check):
            def read(value):
                result = self.array(check)(value)
                if not result:
                    self.fail("bad_value", "boş isteğe bağlı liste yazılmaz")
                return result
            return read
        def edge(value):
            # Schema 114 (docs/adr/0700): the straight edge of a closed or many-edged wall.
            if not self.dimension_set_edges:
                self.fail("bad_value", "ölçü dizisinin kenarı (edge) şema 114 ister")
            value = self.uint(32)(value)
            if value >= 100000:
                self.fail("bad_value", "ölçü dizisinin kenar numarası çok büyük")
            return value
        def span(value):
            # Schema 128 (docs/adr/0729): a façade of walls or a space's outline along a unit direction.
            if not self.dimension_set_spans:
                self.fail("bad_value", "cephe ya da mahal ölçüsü (span) şema 128 ister")
            def true(value):
                if self.bool(value) is not True:
                    self.fail("bad_value", "yalnız doğruyken yazılır")
                return True
            result = self.fields({
                "walls": (nonempty_array(uid), False), "space": (true, False),
                "direction": (self.json_point, True), "reference": (self.enum(("core",)), False),
                "level": (self.text, False),
            })(value)
            d = result["direction"]
            if abs(math.hypot(d["x"], d["y"]) - 1.0) > 1e-9:
                self.fail("bad_value", "ölçü dizisinin doğrultusu birim vektör olmalı")
            if result.get("space") and result.get("walls"):
                self.fail("bad_value", "mahal ölçü dizisinin başka kaynak duvarı olmaz")
            if "level" in result and not result["level"]:
                self.fail("bad_value", "ölçü dizisinin katı boş olamaz")
            return result
        def since_129(check, what):
            # Schema 129 (docs/adr/0730): sheet scales, values shifted, a member's value place.
            def read(value):
                if not self.dimension_set_scales:
                    self.fail("bad_value", what + " şema 129 ister")
                return check(value)
            return read
        def scales(value):
            result = nonempty_array(self.float)(value)
            same = lambda a, b: abs(a - b) <= 1e-9 * max(abs(a), abs(b))
            if len(result) > 32 or any(not math.isfinite(x) or x < 1.0 or x > 1.0e6 for x in result):
                self.fail("bad_value", "ölçü dizisinin pafta ölçeği 1 ile 1000000 arasında olmalı")
            if any(b <= a or same(a, b) for a, b in zip(result, result[1:])):
                self.fail("bad_value", "ölçü dizisinin pafta ölçekleri artan sırada ve birbirinden farklı olmalı")
            return result
        shift = self.fields({"along": (self.float, True), "across": (self.float, True)})
        sets = nonempty_array(self.fields({
            "id": (uid, True), "wall": (uid, True), "edge": (edge, False),
            "face": (self.enum(("left", "right")), True),
            "rows": (self.array(row), True), "openings": (self.enum(("ends", "centers")), True),
            "layerId": (self.text, True), "at": (self.json_point, True), "gapMm": (self.float, True),
            "height": (self.float, True), "look": (look, True),
            "rowPlaces": (nonempty_array(self.fields({"row": (row, True), "at": (self.json_point, True)})), False),
            "members": (nonempty_array(self.fields({**segment, "uid": (uid, True),
                "shift": (since_129(shift, "üyenin yazı yeri"), False)})), False),
            "suppressed": (nonempty_array(self.fields(segment)), False),
            "broken": (self.enum(("hostGone", "unsupportedWall", "openingUnplaced", "mixedSources")), False),
            "span": (span, False),
            "scales": (since_129(scales, "pafta ölçekleri"), False),
            "tight": (since_129(self.enum(("shift",)), "sığmayan yazının yeri"), False),
        }))(v)
        if len(sets) > 10000:
            self.fail("bad_value", "çok fazla ölçü dizisi")
        ids, member_ids = set(), set()
        for item in sets:
            spanned = "span" in item
            most = 4 if spanned else 2
            if item["id"] in ids or not item["layerId"] or not 1 <= len(item["rows"]) <= most or len(set(item["rows"])) != len(item["rows"]):
                self.fail("bad_value", "ölçü dizisinin kimliği, katmanı veya sıraları geçersiz")
            if not spanned and any(r in ("walls", "grids") for r in item["rows"]):
                self.fail("bad_value", "duvarlar ve akslar sırası yalnız cephe ya da mahal ölçü dizisinde olur")
            if spanned and "edge" in item:
                self.fail("bad_value", "cephe ya da mahal ölçü dizisinin kenar numarası olmaz")
            if spanned and (item["wall"] in item["span"].get("walls", []) or len(set(item["span"].get("walls", []))) != len(item["span"].get("walls", []))):
                self.fail("bad_value", "ölçü dizisinin kaynak duvarları yineleniyor")
            ids.add(item["id"])
            if item["gapMm"] <= 0 or item["height"] <= 0:
                self.fail("bad_value", "aralık ve yazı yüksekliği pozitif olmalı")
            places = [p["row"] for p in item.get("rowPlaces", [])]
            if len(set(places)) != len(places):
                self.fail("bad_value", "elle sıra yeri yineleniyor")
            members = item.get("members", [])
            segments = members + item.get("suppressed", [])
            if len(segments) > 10000:
                self.fail("bad_value", "çok fazla ölçü segmenti")
            keys = set()
            for k, part in enumerate(segments):
                key = json.dumps({n:part[n] for n in ("row", "a", "b")}, sort_keys=True)
                if part["a"] == part["b"] or key in keys or (k < len(members) and part["row"] not in item["rows"]):
                    self.fail("bad_value", "ölçü segmenti geçersiz veya yineleniyor")
                keys.add(key)
            for part in members:
                if part["uid"] in member_ids:
                    self.fail("bad_value", "ölçü üyesi yineleniyor")
                member_ids.add(part["uid"])
        return sets

    # Schema 53's associative arrays (docs/adr/0300 §1): read field by field (true flags only, a layout's own fields
    # only), then checked against the blocks and the objects.

    def arrays_(self, v):
        def true(v):
            if self.bool(v) is not True:
                self.fail("bad_value", "yalnız doğruyken yazılır")
            return True

        def count(v):
            n = self.uint(64)(v)
            if n > ARRAY_PLACES_MAX:
                self.fail("bad_value", f"{n} aralık dışında (0…{ARRAY_PLACES_MAX})")
            return n

        kinds = {
            "grid": {"rows": (count, True), "cols": (count, True), "dx": (self.float, True), "dy": (self.float, True)},
            "lattice": {"rows": (count, True), "cols": (count, True), "dx": (self.float, True), "dy": (self.float, True), "columnAngle": (self.float, True), "rowAngle": (self.float, True)},
            "polar": {"center": (self.point, True), "count": (count, True), "fill": (self.float, True), "rotate": (self.bool, True)},
            "line": {"count": (count, True), "dx": (self.float, True), "dy": (self.float, True), "fit": (true, False)},
            "path": {"path": (self.id16, True), "count": (count, True), "spacing": (self.float, False), "align": (self.bool, True)},
        }

        def layout(v):
            if type(v) is not dict:
                self.fail("wrong_type", "harita olmalı")
            kind = self.at("kind", self.enum(tuple(kinds)), v.get("kind"))
            if kind == "lattice" and not self.lattice_arrays:
                self.fail("bad_value", "eğik ızgara şema 161 veya üstünü gerektirir")
            if kind != "lattice" and any(k in v for k in ("rowAngle", "columnAngle")):
                self.fail("bad_value", "columnAngle/rowAngle bu yerleşimin alanı değil")
            return self.fields({"kind": (self.text, True), **kinds[kind]})(v)

        item = self.fields({"uid": (self.id16, False), "kept": (true, False)})
        array = self.fields(
            {
                "p": (self.point, True),
                "id": (self.id16, True),
                "block": (self.id16, True),
                "items": (self.array(item), True),
                "scale": (self.float, True),
                "layout": (layout, True),
                "mirror": (true, False),
                "layerId": (self.text, True),
                "rotation": (self.float, True),
            }
        )
        if type(v) is list and not v:
            self.fail("bad_value", "boş dizi listesi yazılmaz")
        return self.array(array)(v)

    # Schema 73's constraints and parameters (docs/adr/0334 §1): read field by field (flags only when true, an axis only
    # when not aligned, no empty lists), then checked against the rules and the objects.

    def constraints_(self, v):
        def true(v):
            if self.bool(v) is not True:
                self.fail("bad_value", "yalnız doğruyken yazılır")
            return True

        def uuid(v):
            self.text(v)
            if not re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", v) or v == "00000000-0000-0000-0000-000000000000":
                self.fail("bad_value", "küçük harfli, tireli, boş olmayan bir UUID olmalı")
            return v

        index = self.uint(32)
        places = {
            "start": {}, "end": {}, "center": {},
            "node": {"part": (index, True)},
            "vertex": {"part": (index, True), "ring": (index, True), "index": (index, True)},
        }

        def place(v):
            if type(v) is not dict:
                self.fail("wrong_type", "harita olmalı")
            kind = self.at("kind", self.enum(tuple(places)), v.get("kind"))
            return self.fields({"kind": (self.text, True), **places[kind]})(v)

        elements = {
            "point": {"place": (place, True)},
            "segment": {"part": (index, True), "ring": (index, True), "index": (index, True)},
            "circle": {},
        }
        if self.arc_edge_bonds:
            elements["arcEdge"] = {"part": (index, True), "ring": (index, True), "index": (index, True)}
        if self.arch_bonds:
            # Schema 137 (docs/adr/0770 §4): a wall's line, an opening's jamb.
            elements["wall"] = {"edge": (index, True), "line": (self.enum(("leftFace", "rightFace", "axis", "leftCore", "rightCore")), True)}
            elements["jamb"] = {"end": (self.enum(("start", "end")), True)}
        if self.boundary_bonds:
            # Schema 208 (docs/adr/2580): a boundary edge, the map bond's.
            elements["boundary"] = {"part": (index, True), "ring": (index, True), "index": (index, True)}
        if self.grid_bonds:
            # Schema 243 (docs/adr/8049 §2): a straight grid's line.
            elements["grid"] = {}
        if self.column_side_bonds:
            # Schema 244 (docs/adr/8049 §3): a column's side, 0–3.
            elements["columnSide"] = {"side": (index, True)}

        def element(v):
            if type(v) is not dict:
                self.fail("wrong_type", "harita olmalı")
            if v.get("kind") == "arcEdge" and not self.arc_edge_bonds:
                self.fail("bad_value", "yaylı kenar kısıtları şema 157 ister")
            if v.get("kind") == "boundary" and not self.boundary_bonds:
                self.fail("bad_value", "sınır kenarı kısıtları (harita bağları) şema 208'den önce yazılmaz")
            if v.get("kind") == "grid" and not self.grid_bonds:
                self.fail("bad_value", "aks kısıtları şema 243'ten önce yazılmaz")
            if v.get("kind") == "columnSide" and not self.column_side_bonds:
                self.fail("bad_value", "kolon yanı kısıtları şema 244'ten önce yazılmaz")
            kind = self.at("kind", self.enum(tuple(elements)), v.get("kind"))
            result = self.fields({"kind": (self.text, True), **elements[kind]})(v)
            if kind in ("segment", "arcEdge", "boundary") and any(result[k] > SUBREF_INDEX_LIMIT for k in ("part", "ring", "index")):
                self.fail("bad_value", "kenarın sırası sınırı aşıyor")
            if kind == "columnSide" and result["side"] > 3:
                self.fail("bad_value", "kolonun yanı 0, 1, 2 ya da 3'tür")
            return result

        ref = self.fields({"uid": (uuid, True), "element": (element, True)})
        pair = {"a": (ref, True), "b": (ref, True)}
        rules = {
            "coincident": pair,
            "horizontal": {"a": (ref, True), "b": (ref, False)},
            "vertical": {"a": (ref, True), "b": (ref, False)},
            "parallel": pair,
            "perpendicular": pair,
            "tangent": {**pair, "inside": (true, False), "left": (true, False)},
            "concentric": pair,
            "collinear": pair,
            "equal": pair,
            "symmetric": {**pair, "axis": (ref, True)},
            "fix": {"a": (ref, True)},
            "distance": {**pair, "axis": (self.enum(("horizontal", "vertical")), False), "left": (true, False), "parameter": (self.text, True)},
            "angle": {**pair, "reverseA": (true, False), "reverseB": (true, False), "parameter": (self.text, True)},
            "radius": {"a": (ref, True), "parameter": (self.text, True)},
            "diameter": {"a": (ref, True), "parameter": (self.text, True)},
        }

        def rule(v):
            if type(v) is not dict:
                self.fail("wrong_type", "harita olmalı")
            kind = self.at("kind", self.enum(tuple(rules)), v.get("kind"))
            return self.fields({"kind": (self.text, True), **rules[kind]})(v)

        def bound(v):
            self.float(v)
            if not math.isfinite(v):
                self.fail("bad_value", "sınır sonlu bir sayı olmalı")
            return v

        def nonempty(v):
            self.text(v)
            if not v:
                self.fail("bad_value", "boş metin yazılmaz; yoksa alan hiç yazılmaz")
            return v

        def nonempty_list(item):
            def check(v):
                if type(v) is list and not v:
                    self.fail("bad_value", "boş liste yazılmaz; yoksa alan hiç yazılmaz")
                return self.array(item)(v)
            return check

        constraint = self.fields({"id": (uuid, True), "rule": (rule, True), "reference": (true, False)})
        parameter = self.fields({
            "name": (self.text, True),
            "kind": (self.enum(("length", "angle", "number")), True),
            "expression": (nonempty, False),
            "min": (bound, False),
            "max": (bound, False),
            "description": (nonempty, False),
        })
        out = self.fields({"parameters": (nonempty_list(parameter), False), "constraints": (nonempty_list(constraint), False)})(v)
        if not out:
            self.fail("bad_value", "boş kısıt kümesi yazılmaz; kısıt yoksa alan hiç yazılmaz")
        return out

    def check_constraints(self, cs, uids):
        """The contract's rules (`constraints_problem`, docs/adr/0334 §1) as the ADR says them, and every object an
        object of the drawing."""
        params = cs.get("parameters", [])
        cons = cs.get("constraints", [])
        self.path.append("constraints")
        if len(cons) > CONSTRAINTS_MAX or len(params) > PARAMETERS_MAX:
            self.fail("bad_value", "çok fazla kısıt ya da parametre")
        names = {}
        for i, p in enumerate(params):
            self.path.extend(["parameters", str(i)])
            if not parameter_name_ok(p["name"]):
                self.fail("bad_value", f"“{p['name']}” bir parametre adı değil")
            if p["name"] in names:
                self.fail("bad_value", "ad iki kez verilmiş")
            names[p["name"]] = i
            if "min" in p and "max" in p and p["min"] > p["max"]:
                self.fail("bad_value", "en az değer en çok değerden büyük")
            del self.path[-2:]
        shape = lambda r: "circle" if r["element"]["kind"] == "arcEdge" else r["element"]["kind"]  # noqa: E731
        owner, ids = {}, set()
        for i, c in enumerate(cons):
            self.path.extend(["constraints", str(i)])
            r = c["rule"]
            if c["id"] in ids:
                self.fail("bad_value", "kısıtın kimliği iki kez verilmiş")
            ids.add(c["id"])
            refs = [r[k] for k in ("a", "b", "axis") if k in r and type(r[k]) is dict]
            for e in refs:
                if e["element"]["kind"] == "point" and e["element"]["place"]["kind"] not in ("start", "end", "center", "node", "vertex"):
                    self.fail("bad_value", "nokta öğesi bir uç, köşe, merkez ya da düğümdür")
                if e["uid"] not in uids:
                    self.fail("bad_value", "kısıtın nesnesi çizimde yok")
            for k, e in enumerate(refs):
                if e in refs[k + 1:]:
                    self.fail("bad_value", "aynı öğe iki kez anılmış")
            kinds = [shape(e) for e in refs]
            kind = r["kind"]
            if "boundary" in kinds:
                # The map bond (docs/adr/2580): a distance along the line between them, from a straight segment or a
                # boundary edge to a boundary edge; never with a wall's line, a grid's or a jamb.
                if any(k in ("wall", "jamb", "grid", "columnSide") for k in kinds):
                    self.fail("bad_value", "sınır kenarı duvar çizgisi, aks, kolon yanı ve pervazla bağlanmaz")
                if not (kind == "distance" and "axis" not in r and kinds in (["segment", "boundary"], ["boundary", "boundary"])):
                    self.fail("bad_value", f"{kind} kısıtı sınır kenarı almaz")
            elif any(k in ("wall", "jamb", "grid", "columnSide") for k in kinds):
                # The architectural rules (docs/adr/0770 §4): their parts all architectural; a grid's line and a
                # column's side are lines as a wall's is (docs/adr/8049 §2, §3).
                lines = [k in ("wall", "grid", "columnSide") for k in kinds]
                archfits = all(k in ("wall", "jamb", "grid", "columnSide") for k in kinds) and {
                    "distance": "axis" not in r and (lines == [True, True] or (kinds[0] == "jamb" and lines[1])
                                                    or (kinds == ["jamb", "jamb"] and "left" not in r)),
                    "parallel": lines == [True, True],
                    "symmetric": lines == [True, True, True],
                    "fix": True,
                }.get(kind, False)
                if not archfits:
                    self.fail("bad_value", f"{kind} kısıtı duvar çizgisi, aks, kolon yanı ve pervaz almaz")
            fits = any(k in ("wall", "jamb", "boundary", "grid", "columnSide") for k in kinds) or {
                "coincident": kinds[0] == "point",
                "horizontal": kinds == ["segment"] or kinds == ["point", "point"],
                "vertical": kinds == ["segment"] or kinds == ["point", "point"],
                "parallel": kinds == ["segment", "segment"],
                "perpendicular": kinds == ["segment", "segment"],
                "collinear": kinds == ["segment", "segment"],
                "tangent": (kinds == ["segment", "circle"] and "inside" not in r) or (kinds == ["circle", "circle"] and "left" not in r),
                "concentric": kinds == ["circle", "circle"],
                "equal": kinds in (["segment", "segment"], ["circle", "circle"]),
                "symmetric": kinds == ["point", "point", "segment"],
                "fix": True,
                "distance": (kinds == ["point", "point"] and "left" not in r) or (kinds == ["point", "segment"] and "axis" not in r),
                "angle": kinds == ["segment", "segment"],
                "radius": kinds == ["circle"],
                "diameter": kinds == ["circle"],
            }[kind]
            if not fits:
                self.fail("bad_value", f"{kind} kısıtı bu öğeleri almaz")
            reference = c.get("reference", False)
            if "parameter" not in r:
                if reference:
                    self.fail("bad_value", "yalnız ölçü kısıtı başvuru olur")
            else:
                name = r["parameter"]
                if name not in names:
                    self.fail("bad_value", f"“{name}” diye bir parametre yok")
                if name in owner:
                    self.fail("bad_value", "parametre iki kısıtın")
                owner[name] = i
                p = params[names[name]]
                if p["kind"] != ("angle" if kind == "angle" else "length"):
                    self.fail("bad_value", "parametrenin türü kısıta uymuyor")
                if reference != ("expression" not in p):
                    self.fail("bad_value", "başvuru kısıtının parametresi ölçülür; sürücününkinin ifadesi olur")
            del self.path[-2:]
        reads = {}
        for i, p in enumerate(params):
            self.path.extend(["parameters", str(i)])
            if "expression" not in p:
                if p["name"] not in owner:
                    self.fail("bad_value", "kullanıcı parametresinin bir ifadesi olur")
                reads[p["name"]] = set()
            else:
                try:
                    used = expression_names(p["expression"])
                except ValueError as e:
                    self.fail("bad_value", f"ifade okunamadı: {e}")
                missing = sorted(used - set(names))
                if missing:
                    self.fail("bad_value", f"“{missing[0]}” diye bir parametre yok")
                reads[p["name"]] = used
            del self.path[-2:]
        # Names reading each other round: a depth-first search for a circle.
        state = {}

        def visit(n):
            state[n] = 1
            for m in reads[n]:
                if state.get(m) == 1 or (m not in state and visit(m)):
                    return True
            state[n] = 2
            return False

        for n in sorted(reads):
            if n not in state and visit(n):
                self.fail("bad_value", "parametreler birbirini okuyor")
        self.path.pop()

    def check_arrays(self, arrays, blocks, uids):
        """The contract's rules (`arrays_problem`), and every item's insert an object of the drawing."""
        ids, used = set(), set()
        for i, a in enumerate(arrays):
            self.path.extend(["arrays", str(i)])
            if a["id"] in ids:
                self.fail("bad_value", "dizinin kimliği iki kez verilmiş")
            ids.add(a["id"])
            if a["block"] not in blocks:
                self.fail("bad_value", "dizinin bloğu çizimde tanımlı değil")
            if not a["layerId"]:
                self.fail("bad_value", "dizinin katmanı boş")
            if not (math.isfinite(a["p"]["x"]) and math.isfinite(a["p"]["y"]) and math.isfinite(a["rotation"])):
                self.fail("bad_value", "dizinin yeri ya da dönüşü sonlu değil")
            if not (math.isfinite(a["scale"]) and a["scale"] > 0):
                self.fail("bad_value", "dizinin ölçeği sıfırdan büyük sonlu bir sayı olmalı")
            lay = a["layout"]
            numbers = [lay[k] for k in ("dx", "dy", "fill", "spacing", "columnAngle", "rowAngle") if k in lay]
            if "center" in lay:
                numbers += [lay["center"]["x"], lay["center"]["y"]]
            if not all(math.isfinite(x) for x in numbers):
                self.fail("bad_value", "dizinin yerleşiminde sonlu olmayan sayı var")
            if lay["kind"] == "lattice":
                separation = abs(math.sin(math.radians(lay["rowAngle"] % 360 - lay["columnAngle"] % 360)))
                if lay["rows"] < 1 or lay["cols"] < 1 or (lay["cols"] > 1 and abs(lay["dx"]) < 1e-9) or (lay["rows"] > 1 and abs(lay["dy"]) < 1e-9) or separation < 1e-6:
                    self.fail("bad_value", "eğik ızgara eksenleri paralel olamaz; gerekli aralıklar sıfırdan farklı olmalı")
            if "spacing" in lay and lay["spacing"] <= 0:
                self.fail("bad_value", "yol dizisinin aralığı sıfırdan büyük olmalı")
            places = lay["rows"] * lay["cols"] if lay["kind"] in ("grid", "lattice") else lay["count"]
            if not 2 <= places <= ARRAY_PLACES_MAX:
                self.fail("bad_value", "dizinin yeri 2 ile 10 000 arasında olmalı")
            if len(a["items"]) != places:
                self.fail("bad_value", "dizinin her yerinin bir öğesi olmalı")
            for k, item in enumerate(a["items"]):
                if "uid" in item:
                    self.path.extend(["items", str(k)])
                    if item["uid"] in used:
                        self.fail("bad_value", "bir yerleştirme iki öğede")
                    used.add(item["uid"])
                    if item["uid"] not in uids:
                        self.path.append("uid")
                        self.fail("bad_value", "öğenin yerleştirmesi çizimde yok")
                    del self.path[-2:]
            del self.path[-2:]

    def requests_(self, v):
        """The request ledger (schema 45, docs/adr/0253 §6): not empty, at most 256; each request's id 1–128 of letters,
        digits and `. _ : -`, none twice; its fingerprint 16 bytes (32 hex digits in the JSON form); a command named,
        a version from 1, the revision decimal digits, its status done or undone, an answer of at most 64 KiB."""
        seen = set()

        def request(r):
            q = self.fields(
                {
                    "answer": (self.text, False),
                    "status": (self.enum(("done", "undone")), True),
                    "command": (self.text, True),
                    "version": (self.uint(32), True),
                    "revision": (self.text, True),
                    "requestId": (self.text, True),
                    "fingerprint": (self.fingerprint_, True),
                }
            )(r)
            rid = q["requestId"]
            if not (1 <= len(rid) <= 128 and all(c.isascii() and (c.isalnum() or c in "._:-") for c in rid)):
                self.path.append("requestId")
                self.fail("bad_value", "istek kimliği 1–128 karakter, yalnız harf, rakam ve . _ : - olmalı")
            if rid in seen:
                self.path.append("requestId")
                self.fail("bad_value", "aynı istek iki kez yazılmış")
            seen.add(rid)
            if not q["command"]:
                self.path.append("command")
                self.fail("bad_value", "komut adı boş")
            if q["version"] == 0:
                self.path.append("version")
                self.fail("bad_value", "sürüm 1'den başlar")
            if not q["revision"] or not all("0" <= c <= "9" for c in q["revision"]):
                self.path.append("revision")
                self.fail("bad_value", "sürüm ondalık bir sayı metni olmalı")
            if "answer" in q and len(q["answer"].encode("utf-8")) > REQUEST_ANSWER_LIMIT:
                self.path.append("answer")
                self.fail("bad_value", "cevap en çok 65536 bayt olabilir")
            out = {
                "requestId": rid,
                "fingerprint": q["fingerprint"],
                "command": q["command"],
                "version": q["version"],
                "revision": q["revision"],
                "status": q["status"],
            }
            if "answer" in q:
                out["answer"] = q["answer"]
            return out

        if type(v) is list and not v:
            self.fail("bad_value", "boş istek listesi yazılmaz")
        if type(v) is list and len(v) > REQUEST_LEDGER:
            self.fail("bad_value", "en çok 256 istek yazılır")
        return self.array(request)(v)

    def fingerprint_(self, v):
        if type(v) is not bytes:
            self.fail("wrong_type", "16 baytlık bayt dizgisi olmalı")
        if len(v) != 16:
            self.fail("bad_value", f"{len(v)} bayt; parmak izi 16 bayt olmalı")
        return v.hex()

    def sheets_(self, v):
        """The project's sheet book (schema 44, docs/adr/0251): the book an opaque map; each picture's bytes held to
        its 32-byte SHA-256, none given twice; an empty picture list refused. The JSON form writes the bytes as base64."""
        seen = set()

        def book(b):
            if type(b) is not dict:
                self.fail("wrong_type", "pafta kitabı bir harita olmalı")
            return self.any(b)

        def picture(p):
            q = self.fields({"bytes": (self.blob_, True), "sha256": (self.sha256, True)})(p)
            if hashlib.sha256(q["bytes"]).hexdigest() != q["sha256"]:
                self.fail("bad_value", "resmin baytları SHA-256'sına uymuyor")
            if q["sha256"] in seen:
                self.fail("bad_value", "aynı resim iki kez verilmiş")
            seen.add(q["sha256"])
            return {"sha256": q["sha256"], "bytes": base64.b64encode(q["bytes"]).decode("ascii")}

        def pictures(ps):
            if type(ps) is list and not ps:
                self.fail("bad_value", "boş resim listesi yazılmaz")
            return self.array(picture)(ps)

        return self.fields({"book": (book, True), "pictures": (pictures, False)})(v)

    def blob_(self, v):
        if type(v) is not bytes:
            self.fail("wrong_type", "bayt dizgisi olmalı")
        return v

    def settings(self, v):
        s = self.fields(
            {
                "srid": (self.uint(32), True),
                "areaUnit": (self.enum(("m2", "donum", "ha")), True),
                "angleUnit": (self.enum(("grad", "deg")), True),
                "plotScale": (self.float, True),
                "workspace": (self.enum(("hybrid", "cad", "gis", "plan3d", "disaster")), False),
                **({"cadWork": (self.enum(("architecture", "map", "detail") + (("road",) if self.road_work else ())), False)} if self.cad_work else {}),
                **({"secondSrid": (self.uint(32), False)} if self.second_srid else {}),
                "drawingFont": (self.enum(("barlow", "arimo", "overpass", "quicksand", "architects-daughter", "courier-prime", "plex-mono")), False),
                **({"drawingUnit": (self.enum(("mm", "cm", "m", "in", "ft") if self.imperial else ("mm", "cm", "m")), False)} if self.drawing_unit else {}),
                "areaDecimals": (self.uint(32), True),
                "lengthDecimals": (self.uint(32), True),
                **(
                    {
                        "customCrs": (self.crs_definition, False),
                        "secondCustomCrs": (self.crs_definition, False),
                        "datumTransforms": (self.datum_transforms, False),
                    }
                    if self.custom_crs
                    else {}
                ),
                **({"survey": (self.survey, False)} if self.survey_fields else {}),
                **({"layerStates": (self.layer_states_, False)} if self.layer_states else {}),
                **({"textStyles": (self.text_styles, False), "dimensionStyles": (self.dimension_styles, False)} if self.styles else {}),
                **({"leaderStyles": (self.leader_styles, False)} if self.multileader else {}),
                **({"topology": (self.topology_, False)} if self.topology else {}),
                **({"annotation": (self.annotation_, False)} if self.annotation else {}),
                **({"connections": (self.connections_, False)} if self.services else {}),
                **({"networks": (self.networks_, False)} if self.networks else {}),
                **({"variables": (self.variables_, False)} if self.variables else {}),
                **({"addressLocators": (self.address_locators_, False)} if self.addresses else {}),
                **({"ucs": (self.ucs_, False), "namedUcs": (self.named_ucs_, False)} if self.ucs else {}),
                **({"lengthStyle": (self.enum(("architectural", "engineering", "fractional")), False)} if self.imperial else {}),
                **({"namedViews": (self.named_views_, False)} if self.views else {}),
                **({"viewTemplates": (self.view_templates_, False)} if self.view_templates else {}),
                **({"lineTypes": (self.line_types_, False), "lineTypeScale": (self.line_type_scale_, False)} if self.patterns else {}),
                **({"sources": (self.sources_, False)} if self.sources else {}),
                **({"sourceBases": (self.source_bases_, False)} if self.source_bases else {}),
                **({"wallStyles": (self.wall_styles_, False), "arch": (self.arch_, False)} if self.walls else {}),
                **({"forms": (self.forms_, False), "relations": (self.relations_, False),
                    "domains": (self.domains_, False)} if self.forms else {}),
                **({"hatchPatterns": (self.hatch_patterns_, False)} if self.hatch_extras else {}),
                **({"xrefPaths": (self.xref_paths_, False)} if self.xref_paths else {}),
                **({"joinViews": (self.join_views_, False)} if self.join_views else {}),
                **({"linearEvents": (self.linear_events_, False)} if self.linear_events else {}),
                **({"profileFiles": (self.profile_files_, False)} if self.profile_files else {}),
                **({"standardDocs": (self.standard_docs_, False)} if self.standard_docs else {}),
                **({"reviewNotes": (self.review_notes_, False)} if self.review_notes else {}),
                **({"standardExceptions": (self.standard_exceptions_, False)} if self.standard_exceptions else {}),
                **({"approvedSheetTemplates": (self.approved_sheet_templates_, False)}
                   if self.approved_sheet_templates else {}),
                **({"tableStyles": (self.table_style_defs_, False)} if self.table_style_defs else {}),
                **({"lineage": (self.lineage_, False)} if self.lineage else {}),
                **({"mapSrid": (self.uint(32), False)} if self.source_crs else {}),
                **({"autoSelect": (self.bool, False)} if self.layer_geometry else {}),
                **({"editGrouping": (self.enum(("layer", "source", "all")), False)}
                   if getattr(self, "gis_version", 0) >= GIS_WITH_EDIT_GROUPING else {}),
                **({"heights": (self.heights_, False), "coordinateEpoch": (self.epoch_, False)} if self.heights else {}),
                **({"road": (self.road_, False)} if self.road_work else {}),
                **({"mapWork": (self.map_work_, False)} if self.map_work else {}),
                **({"mapSurvey": (self.map_survey_, False)} if self.map_survey else {}),
                **({"parcelRegister": (self.parcel_register_, False)} if self.parcel_register else {}),
                **({"zoningPlan": (self.zoning_plan_, False)} if self.zoning_drafts else {}),
                **({"surveyAdjustments": (self.kept_adjustments_, False)} if self.kept_adjustments else {}),
                **({"monitoringReviews": (self.monitoring_reviews_, False)} if self.monitoring_reviews else {}),
                **({"toolLayers": (self.tool_layers_, False)} if self.tool_layers else {}),
                **({"pens": (self.pens_, False)} if self.pens else {}),
                # The extension `kentos.working-elevation` (ADR 9407 §4): any finite float64 (the CBOR reading refuses
                # the others).
                **({"workingElevation": (self.float, False)} if self.working_elevation else {}),
            }
        )(v)
        # A map's work structure is a map project's (docs/adr/1200 §2).
        # A map's GNSS archive is a map project's (docs/adr/1340 §5).
        if "mapSurvey" in s and s.get("cadWork") != "map":
            self.path.append("mapSurvey")
            self.fail("bad_value", "GNSS arşivi yalnız harita projesinin olur (cadWork map)")
        if "mapWork" in s and s.get("cadWork") != "map":
            self.path.append("mapWork")
            self.fail("bad_value", "harita işi yalnız harita projesinin olur (cadWork map)")
        # A road's settings are a road project's (plan/road.md Y2.2); since schema 195 a map project's terrain surfaces
        # are written there too, and nothing else of a road (docs/adr/1520).
        if "road" in s and s.get("cadWork") != "road":
            on_map = s.get("cadWork") == "map" and self.map_surfaces
            # Since schema 197 its graded pads, since 198 what its commands drew from them (docs/adr/1580, 1720).
            allowed = ({"surfaces", "platforms", "drawings", "autoRebuild", "rebuildWhole"} if self.map_drawings
                       else {"surfaces", "platforms"} if self.map_platforms else {"surfaces"})
            if not (on_map and set(s["road"]) <= allowed):
                self.path.append("road")
                self.fail("bad_value", "harita projesinde yol ayarlarından yalnız arazi yüzeyleri, platformlar ve onlardan yapılan çizimler yazılır (cadWork map)"
                          if on_map else "yol ayarları yalnız yol projesinin olur (cadWork road)")
        # A second coordinate system is another system than the project's own; a project without one has none (a
        # definition of its own is one, docs/adr/0168 §1).
        has_system = s["srid"] != 0 or "customCrs" in s
        second = s.get("secondSrid")
        if second is not None and (second == 0 or not has_system or second == s["srid"]):
            self.path.append("secondSrid")
            self.fail("bad_value", "ikinci koordinat sistemi projeninkinden başka bir sistem olmalı; yerel projenin ikinci sistemi olmaz")
        # A base is a link's, one a link (docs/adr/0538 §1).
        bases = s.get("sourceBases", [])
        links = {x["id"] for x in s.get("sources", [])}
        seen = set()
        for i, b in enumerate(bases):
            if b["source"] not in links or b["source"] in seen:
                self.path.extend(["sourceBases", str(i)])
                self.fail("bad_value", f"“{b['source']}” bağı yok ya da ikinci tabanı")
            seen.add(b["source"])
        # The map's system is another EPSG system than the project's; a project without one has none (docs/adr/0583 §3).
        if "mapSrid" in s and (s["mapSrid"] == 0 or s["srid"] == 0 or s["mapSrid"] == s["srid"]):
            self.path.append("mapSrid")
            self.fail("bad_value", "harita sistemi projeninkinden başka bir EPSG sistemi olmalı; yerel projenin harita sistemi olmaz")
        # A feet-and-inches style is an inch or foot drawing's (docs/adr/0262 §2).
        if "lengthStyle" in s and s.get("drawingUnit") not in ("in", "ft"):
            self.path.append("lengthStyle")
            self.fail("bad_value", "ayak ve inç biçimi yalnız inç ya da ayak birimli projede olur")
        if "customCrs" in s and s["srid"] != 0:
            self.path.append("customCrs")
            self.fail("bad_value", "projenin kendi tanımı yalnız EPSG kodu olmayan (srid 0) projede olur")
        if "secondCustomCrs" in s and ("secondSrid" in s or not has_system):
            self.path.append("secondCustomCrs")
            self.fail("bad_value", "ikinci sistem ya EPSG kodu ya tanımdır; koordinat sistemi olmayan projenin ikinci sistemi olmaz")
        # A work is a CAD project's (docs/adr/0801): not a CBS project's, nor one's whose type is not asked.
        if "cadWork" in s and s.get("workspace") != "cad":
            self.path.append("cadWork")
            self.fail("bad_value", "iş yalnız CAD projesinin olur; başka türde ya da türü seçilmemiş projede yazılmaz")
        # Ellipsoidal heights and an epoch rest on a datum (docs/adr/0519 §1).
        if not has_system and s.get("heights", {}).get("kind") == "ellipsoidal":
            self.path.append("heights")
            self.fail("bad_value", "elipsoit yüksekliği bir koordinat sistemi ister")
        if not has_system and "coordinateEpoch" in s:
            self.path.append("coordinateEpoch")
            self.fail("bad_value", "koordinat epoku bir koordinat sistemi ister")
        # A view's template is one of the project's (docs/adr/0783 §2).
        ids = {t["id"] for t in s.get("viewTemplates", [])}
        for w in s.get("namedViews", []):
            t = (w.get("recipe") or {}).get("template")
            if t is not None and t not in ids:
                self.fail("bad_value", f"“{w['name']}” görünümünün şablonu “{t}” projede yok")
        return s

    def heights_(self, v):
        # What the elevations are (schema 85, docs/adr/0519 §1): ellipsoidal or orthometric; only an orthometric height
        # names a vertical system (one of VERTICAL_SRIDS) and a geoid model (a trimmed name of at most 128 letters, a
        # lower-case 64-digit SHA-256).
        h = self.fields({"kind": (self.text, True), "verticalSrid": (self.uint(32), False),
                         "geoid": (self.fields({"name": (self.text, True), "sha256": (self.text, False)}), False)})(v)
        if h["kind"] not in ("ellipsoidal", "orthometric"):
            self.fail("bad_value", f"“{h['kind']}” bir yükseklik türü değil")
        if h["kind"] != "orthometric" and ("verticalSrid" in h or "geoid" in h):
            self.fail("bad_value", "düşey sistem ve geoit yalnız ortometrik yüksekliğin olur")
        if "verticalSrid" in h and h["verticalSrid"] not in VERTICAL_SRIDS:
            self.fail("bad_value", f"EPSG:{h['verticalSrid']} bilinen düşey sistemlerden değil")
        g = h.get("geoid")
        if g is not None:
            name = g["name"]
            if not name or name != name.strip() or len(name) > 128:
                self.fail("bad_value", "geoit modelinin adı kırpılmış, boş olmayan ve en çok 128 harf olmalı")
            sha = g.get("sha256")
            if sha is not None and not (len(sha) == 64 and all(c in "0123456789abcdef" for c in sha)):
                self.fail("bad_value", "geoit dosyasının özeti küçük harfli 64 onaltılık rakam olmalı")
        return h

    def epoch_(self, v):
        # The coordinates' epoch (schema 85): a decimal year from 1900 to 2100.
        e = self.float(v)
        if not (1900.0 <= e <= 2100.0):
            self.fail("bad_value", "koordinat epoku 1900 ile 2100 arasında olmalı")
        return e

    def xref_paths_(self, v):
        # The external references' search paths (schema 84, docs/adr/0349 §1): not empty, each trimmed, not blank, at most
        # 1024 letters, none twice, at most 64.
        paths = self.array(self.text)(v)
        if not paths:
            self.fail("bad_value", "boş arama yolu listesi yazılmaz")
        if len(paths) > MAX_XREF_PATHS:
            self.fail("bad_value", f"{len(paths)} arama yolu; en çok {MAX_XREF_PATHS}")
        for k, p in enumerate(paths):
            if p != p.strip() or not p or len(p) > MAX_XREF_PATH or p in paths[:k]:
                self.path.append(str(k))
                self.fail("bad_value", "arama yolu kırpılmış, boş olmayan, en çok 1024 harf ve bir kez olmalı")
        return paths

    def annotation_(self, v):
        # The project's annotation heights (schema 30, spec §6.4.6, docs/adr/0205 §1): a kind's height on paper, finite,
        # over 0 and at most 100 mm; not empty.
        h = self.fields({k: (self.float, False) for k in ANNOTATION_KINDS})(v)
        if not h:
            self.fail("bad_value", "yazı yükseklikleri boş; yüksekliği olmayan proje alanı yazmaz")
        for kind in ANNOTATION_KINDS:
            mm = h.get(kind)
            if mm is not None and not (0.0 < mm <= MAX_ANNOTATION_MM):
                self.path.append(kind)
                self.fail("bad_value", f"{kind} yüksekliği {mm:g} mm; sıfırdan büyük, en çok 100 olmalı")
        return h

    def topology_(self, v):
        # The project's topology settings (schema 27, spec §6.4.5, docs/adr/0202 §7): a tolerance within [1e-6, 1] m; rules
        # with an id neither empty nor twice, a known kind, a layer, another layer only between two layers (neither empty
        # nor the rule's own), a value only for a kind that takes one (finite, above zero, an angle below a right
        # angle); exceptions of a rule there is, with objects; not all empty.
        rule = self.fields({"id": (self.text, True), "kind": (self.enum(tuple(TOPOLOGY_KINDS)), True), "layer": (self.text, True),
                            "other": (self.text, False), "value": (self.float, False)})
        def digest(x):
            # Schema 99 (docs/adr/0589 §3): the objects' geometry when marked, 16 lowercase hexadecimal digits.
            d = self.text(x)
            if len(d) != 16 or any(c not in "0123456789abcdef" for c in d):
                self.fail("bad_value", "istisnanın geometri özeti 16 küçük onaltılık rakam değil")
            return d

        def rule_digest(x):
            # Schema 190 (docs/adr/1260 §3): the rule's version when marked, 16 lowercase hexadecimal digits.
            d = self.text(x)
            if len(d) != 16 or any(c not in "0123456789abcdef" for c in d):
                self.fail("bad_value", "istisnanın kural sürümü 16 küçük onaltılık rakam değil")
            return d

        def reason(x):
            r = self.text(x)
            if not r.strip():
                self.fail("bad_value", "istisnanın gerekçe boş")
            if len(r) > 500:
                self.fail("bad_value", "istisnanın gerekçe 500 karakteri aşıyor")
            return r

        reviews = {"decision": (self.enum(("exception", "error")), False), "reason": (reason, False),
                   "ruleDigest": (rule_digest, False), "scope": (self.enum(("finding", "objects")), False)}
        exception = self.fields({"at": (self.point, True), "rule": (self.text, True), "objects": (self.array(self.id16), True),
                                 **({"digest": (digest, False)} if self.exception_digests else {}),
                                 **(reviews if self.topology_reviews else {})})
        # Schema 190 (docs/adr/1260 §2): the quality profile.
        profile = self.fields({"name": (self.text, True), "edition": (self.text, False), "precision": (self.float, True),
                               "acceptance": (self.float, True)})
        t = self.fields({"rules": (self.array(rule), False), "tolerance": (self.float, False), "exceptions": (self.array(exception), False),
                         **({"profile": (profile, False)} if self.topology_reviews else {})})(v)
        rules, exceptions = t.get("rules", []), t.get("exceptions", [])
        if not rules and not exceptions and "tolerance" not in t and "profile" not in t:
            self.fail("bad_value", "topoloji ayarı boş; ayarı olmayan proje alanı yazmaz")
        if "tolerance" in t and not (1e-6 <= t["tolerance"] <= 1):
            self.fail("bad_value", f"topoloji toleransı {t['tolerance']} m; 0,000001 ile 1 arasında olmalı")
        ids = set()
        for r in rules:
            between, value = TOPOLOGY_KINDS[r["kind"]]
            if not r["id"]:
                self.fail("bad_value", "topoloji kuralının kimliği boş")
            if r["id"] in ids:
                self.fail("bad_value", f"“{r['id']}” kimlikli topoloji kuralı iki kez var")
            ids.add(r["id"])
            if not r["layer"]:
                self.fail("bad_value", f"“{r['id']}” kuralının katmanı boş")
            if between and "other" not in r:
                self.fail("bad_value", f"“{r['id']}” kuralının öbür katmanı yok")
            if between and (not r["other"] or r["other"] == r["layer"]):
                self.fail("bad_value", f"“{r['id']}” kuralının öbür katmanı boş ya da kendi katmanı")
            if not between and "other" in r:
                self.fail("bad_value", f"“{r['id']}” kuralı tek katmanlıdır; öbür katmanı olmaz")
            if "value" in r:
                if value is None:
                    self.fail("bad_value", f"“{r['id']}” kuralı değer almaz")
                if not (r["value"] > 0 and (value != "angle" or r["value"] < math.pi / 2)):
                    self.fail("bad_value", f"“{r['id']}” kuralının değeri {r['value']}; sıfırdan büyük olmalı (açı dik açıdan küçük)")
        for x in exceptions:
            if x["rule"] not in ids:
                self.fail("bad_value", f"istisnanın kuralı “{x['rule']}” yok")
            if not x["objects"]:
                self.fail("bad_value", "istisnanın nesnesi yok")
        if "profile" in t:
            p, tol = t["profile"], t.get("tolerance", 0.001)
            if not p["name"].strip() or len(p["name"]) > 200:
                self.fail("bad_value", "kalite profilinin adı boş ya da 200 karakterden uzun")
            if "edition" in p and (not p["edition"].strip() or len(p["edition"]) > 50):
                self.fail("bad_value", "kalite profilinin sürümü boş ya da 50 karakterden uzun")
            if not (1e-9 <= p["precision"] <= 0.5):
                self.fail("bad_value", f"kalite profilinin depolama hassasiyeti {p['precision']} m; 0,000000001 ile 0,5 arasında olmalı")
            if tol < 2 * p["precision"]:
                self.fail("bad_value", "topoloji toleransı depolama hassasiyetinin iki katından küçük")
            if not (math.isfinite(p["acceptance"]) and p["acceptance"] >= p["precision"]):
                self.fail("bad_value", "kalite profilinin kabul eşiği depolama hassasiyetinden küçük")
        return t

    def layer_states_(self, v):
        # The project's named layer states (schema 19, spec §6.4.3, docs/adr/0177 §4): an id and a name, neither empty
        # nor twice (a name as written, the spaces at its ends aside); in each, the nodes, none empty or twice, each
        # with its visibility and, when kept, its lock and a layer's style.
        node = self.fields({"node": (self.text, True), "style": (self.layer_style, False), "locked": (self.bool, False), "visible": (self.bool, True),
                            **({"frozen": (self.bool, False), "plot": (self.bool, False)} if self.frozen else {})})
        states = self.array(self.fields({"id": (self.text, True), "name": (self.text, True), "nodes": (self.array(node), True)}))(v)
        ids, names = set(), set()
        for s in states:
            name = s["name"].strip()
            if not s["id"]:
                self.fail("bad_value", "katman durumunun kimliği boş")
            if s["id"] in ids:
                self.fail("bad_value", f"“{s['id']}” kimlikli katman durumu iki kez var")
            if not name:
                self.fail("bad_value", "katman durumunun adı boş")
            if name in names:
                self.fail("bad_value", f"“{name}” adlı katman durumu iki kez var")
            ids.add(s["id"])
            names.add(name)
            seen = set()
            for n in s["nodes"]:
                if not n["node"]:
                    self.fail("bad_value", f"“{name}” durumunda düğüm kimliği boş")
                if n["node"] in seen:
                    self.fail("bad_value", f"“{name}” durumunda “{n['node']}” düğümü iki kez var")
                seen.add(n["node"])
        return states

    # The named text and dimension styles (schema 21, spec §6.4.4, docs/adr/0183): the tables' rule (an id neither empty
    # nor twice; a name not empty, without spaces at its ends, at most 64 letters, without a line break, not
    # “Standart” and not twice, whatever its letters' case), then each style's values.

    def style_names(self, kind, styles):
        ids, names = set(), set()
        for st in styles:
            sid, name = st["id"], st["name"]
            if not sid:
                self.fail("bad_value", f"{kind} kimliği boş")
            if sid in ids:
                self.fail("bad_value", f"“{sid}” kimlikli {kind} iki kez var")
            trimmed = name.strip()
            if not trimmed:
                self.fail("bad_value", f"{kind} adı boş")
            if trimmed != name:
                self.fail("bad_value", f"“{name}” {kind} adının başında ya da sonunda boşluk var")
            if len(trimmed) > MAX_STYLE_NAME:
                self.fail("bad_value", f"“{trimmed}” {kind} adı {MAX_STYLE_NAME} harften uzun")
            if any(ord(c) < 32 or 0x7F <= ord(c) <= 0x9F for c in trimmed):
                self.fail("bad_value", f"“{trimmed}” {kind} adında satır sonu ya da denetim karakteri var")
            folded = trimmed.lower()
            if folded == "standart":
                self.fail("bad_value", f"“{trimmed}” adı Standart'ındır; {kind} başka bir ad almalı")
            if folded in names:
                self.fail("bad_value", f"“{trimmed}” adlı {kind} iki kez var")
            ids.add(sid)
            names.add(folded)

    def style_flag(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "false yazılmaz; alan yoksa stil öyle değildir")
        return True

    def text_styles(self, v):
        styles = self.array(
            self.fields(
                {
                    "id": (self.text, True),
                    "name": (self.text, True),
                    "font": (self.enum(DRAWING_FONTS), True),
                    "bold": (self.style_flag, False),
                    "italic": (self.style_flag, False),
                    "oblique": (self.float, False),
                    "height": (self.float, False),
                    "widthFactor": (self.float, False),
                    "fontFile": (self.text, False),
                    **({"bigFontFile": (self.text, False)} if self.shx_fonts else {}),
                }
            )
        )(v)
        self.style_names("yazı stili", styles)
        for st in styles:
            name = st["name"]
            o = st.get("oblique")
            if o is not None and not (o != 0.0 and abs(o) < MAX_OBLIQUE):
                self.fail("bad_value", f"“{name}” yazı stilinin eğikliği {o:g}; −85 ile 85 arasında ve sıfırdan farklı olmalı")
            h = st.get("height")
            if h is not None and not 0.0 < h <= MAX_STYLE_MM:
                self.fail("bad_value", f"“{name}” yazı stilinin yüksekliği {h:g} mm; sıfırdan büyük, en çok 1000 olmalı")
            w = st.get("widthFactor")
            if w is not None and not (0.0 < w <= MAX_WIDTH_FACTOR and w != 1.0):
                self.fail("bad_value", f"“{name}” yazı stilinin genişlik çarpanı {w:g}; sıfırdan büyük, en çok 100 ve 1'den farklı olmalı (1 yazılmaz)")
            if st.get("fontFile") == "":
                self.fail("bad_value", f"“{name}” yazı stilinin yazı tipi dosyası boş")
            big = st.get("bigFontFile")
            if big is not None and (big == "" or len(big.encode()) > 255 or any(unicodedata.category(c) == "Cc" for c in big)
                                    or not big.lower().endswith(".shx")):
                self.fail("bad_value", f"“{name}” yazı stilinin Big Font dosyası geçersiz")
        return styles

    def dimension_styles(self, v):
        styles = self.array(
            self.fields(
                {
                    "id": (self.text, True),
                    "name": (self.text, True),
                    "height": (self.float, True),
                    "arrow": (self.enum(DIMENSION_ARROWS), False),
                    "arrowSize": (self.float, False),
                    "extOffset": (self.float, False),
                    "extBeyond": (self.float, False),
                    "textGap": (self.float, False),
                    "textPlace": (self.enum(("centre",)), False),
                    "decimals": (self.uint(32), False),
                    "unit": (self.enum(("mm", "cm", "m")), False),
                    "prefix": (self.text, False),
                    "suffix": (self.text, False),
                    "font": (self.enum(DRAWING_FONTS), False),
                    # Schema 186 (docs/adr/1023): the text style its value is written in, by name.
                    **({"textStyle": (self.text, False)} if self.dimension_text_styles else {}),
                    # Schema 61 (docs/adr/0321): its options.
                    **({"options": (self.dimension_options, False)} if self.dim_options else {}),
                    # Schema 30 (docs/adr/0205 §6): its lines.
                    **(
                        {
                            "dimLineColor": (self.text, False),
                            "dimLineWeight": (self.float, False),
                            "dimLineType": (self.enum(LINE_TYPES), False),
                            "extColor": (self.text, False),
                            "extWeight": (self.float, False),
                            "extLineType": (self.enum(LINE_TYPES), False),
                            "textColor": (self.text, False),
                        }
                        if self.annotation
                        else {}
                    ),
                }
            )
        )(v)
        self.style_names("ölçü stili", styles)
        for st in styles:
            name, h = st["name"], st["height"]
            if not 0.0 < h <= MAX_STYLE_MM:
                self.fail("bad_value", f"“{name}” ölçü stilinin değer yüksekliği {h:g} mm; sıfırdan büyük, en çok 1000 olmalı")
            for key, positive in (("arrowSize", True), ("extOffset", False), ("extBeyond", False), ("textGap", False)):
                x = st.get(key)
                if x is not None and not ((x > 0.0 if positive else x >= 0.0) and x <= MAX_STYLE_MM and x / h <= MAX_DIMENSION_RATIO):
                    self.fail("bad_value", f"“{name}” ölçü stilinin {key} değeri {x:g} mm; sınırların dışında")
            if st.get("decimals", 0) > MAX_DIMENSION_DECIMALS:
                self.fail("bad_value", f"“{name}” ölçü stilinin basamak sayısı {st['decimals']}; en çok 8 olmalı")
            for key in ("prefix", "suffix"):
                if key in st:
                    self.affix_rule(st[key], key)
            t = st.get("textStyle")
            if t is not None and (not t.strip() or t.strip() != t or len(t.encode()) > 256
                                  or any(ord(c) < 32 or 127 <= ord(c) < 160 for c in t)):
                self.fail("bad_value", f"“{name}” ölçü stilinin yazı stili adı “{t}” geçersiz")
            for key in ("dimLineColor", "extColor", "textColor"):
                if key in st:
                    self.colour_rule(st[key], key)
            for key in ("dimLineWeight", "extWeight"):
                if key in st:
                    self.weight_rule(st[key], key)
        return styles

    # A dimension's lines (schema 30, docs/adr/0205 §6): colours #RRGGBB, weights 0 to 100 paper mm.

    def colour_rule(self, c, key):
        if not (len(c) == 7 and c[0] == "#" and all(ch in "0123456789abcdefABCDEF" for ch in c[1:])):
            self.fail("bad_value", f"ölçünün {key} değeri “{c}”; #RRGGBB olmalı")

    def weight_rule(self, w, key):
        if not 0.0 <= w <= MAX_LINE_WEIGHT:
            self.fail("bad_value", f"ölçünün {key} değeri {w:g}; 0 ile 100 mm arasında olmalı")

    def dimension_colour(self, key):
        def read(v):
            c = self.text(v)
            self.colour_rule(c, key)
            return c

        return read

    def dimension_weight(self, key):
        def read(v):
            w = self.float(v)
            self.weight_rule(w, key)
            return w

        return read

    def leader_arrow_size(self, v):
        x = self.float(v)
        if not MIN_LEADER_ARROW <= x <= MAX_LEADER_ARROW:
            self.fail("bad_value", f"kılavuzun ok boyu {x:g}; notun yüksekliğinin 0,1 ile 10 katı olmalı")
        return x

    def affix_rule(self, text, key):
        if not text or len(text) > MAX_AFFIX or any(ord(c) < 32 or 0x7F <= ord(c) <= 0x9F for c in text):
            self.fail("bad_value", f"ölçünün {key} değeri yazılamaz: boş olmamalı, en çok 32 harf, satır sonu ya da denetim karakteri yok")

    # A text's face and a dimension's look (schema 21, spec §6.6, docs/adr/0183).

    def style_id(self, v):
        t = self.text(v)
        if not t:
            self.fail("bad_value", "stil kimliği boş")
        return t

    def oblique(self, v):
        x = self.float(v)
        if not (x != 0.0 and abs(x) < MAX_OBLIQUE):
            self.fail("bad_value", f"yazının eğikliği {x:g}; −85 ile 85 arasında ve sıfırdan farklı olmalı")
        return x

    def face_flag(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "false yazılmaz; alan yoksa yazı öyle değildir")
        return True

    def size(self, positive):
        def read(v):
            x = self.float(v)
            if not ((x > 0.0 if positive else x >= 0.0) and x <= MAX_DIMENSION_RATIO):
                self.fail("bad_value", f"ölçünün boyu {x:g}; {'sıfırdan büyük' if positive else '0 ya da büyük'} ve en çok 100 olmalı")
            return x

        return read

    def decimals(self, v):
        n = self.uint(32)(v)
        if n > MAX_DIMENSION_DECIMALS:
            self.fail("bad_value", f"ölçünün basamak sayısı {n}; en çok 8 olmalı")
        return n

    def affix(self, key):
        def read(v):
            t = self.text(v)
            self.affix_rule(t, key)
            return t

        return read

    def survey(self, v):
        # The project's survey constants and tolerances (schema 14, spec §6.4.2, docs/adr/0169 §3): at least one, k
        # within [−1, 1], tolerances above zero; schema 16's ground height within [−500, 9000] m, the reduction to the
        # grid only with one (docs/adr/0171); schema 28's a priori standard deviations above zero, the parts per million
        # and the centering not below (docs/adr/0203 §1).
        table = {"index": (self.float, False), "faceHz": (self.float, False), "faceSlope": (self.float, False), "refraction": (self.float, False)}
        if self.traverse_tolerances:
            # Schema 15: the traverse tolerances.
            table.update({"twoWay": (self.float, False), "traverseAngle": (self.float, False), "traverseCoord": (self.float, False)})
        if self.ground:
            # Schema 16: the mean ellipsoidal height and the reduction to the grid (docs/adr/0171).
            table.update({"groundHeight": (self.float, False), "reduceToGrid": (self.bool, False)})
        if self.survey_sigmas:
            # Schema 28: the a priori standard deviations of a network adjustment (docs/adr/0203 §1).
            table.update({k: (self.float, False) for k in ("sigmaDirection", "sigmaDistance", "sigmaPpm", "sigmaCentering", "sigmaZenith", "sigmaLevelling")})
        s = self.fields(table)(v)
        if not s:
            self.fail("bad_value", "ölçme ayarları boş; ayarı olmayan proje alanı yazmaz")
        k = s.get("refraction")
        if k is not None and not -1.0 <= k <= 1.0:
            self.fail("bad_value", f"kırılma katsayısı k {k}; −1 ile 1 arasında olmalı")
        h = s.get("groundHeight")
        if h is not None and not -500.0 <= h <= 9000.0:
            self.fail("bad_value", f"ortalama elipsoit yüksekliği {h} m; −500 ile 9000 arasında olmalı")
        if s.get("reduceToGrid") is True and h is None:
            self.fail("bad_value", "uzunlukları projeksiyona indirmek ortalama elipsoit yüksekliği ister")
        for key in ("faceHz", "index", "faceSlope", "twoWay", "traverseAngle", "traverseCoord"):
            if key in s and not s[key] > 0.0:
                self.fail("bad_value", f"{key} toleransı {s[key]}; sıfırdan büyük olmalı")
        for key in ("sigmaDirection", "sigmaDistance", "sigmaZenith", "sigmaLevelling"):
            if key in s and not s[key] > 0.0:
                self.fail("bad_value", f"{key} önsel doğruluğu {s[key]}; sıfırdan büyük olmalı")
        for key in ("sigmaPpm", "sigmaCentering"):
            if key in s and not s[key] >= 0.0:
                self.fail("bad_value", f"{key} {s[key]}; sıfırdan küçük olamaz")
        return s

    def source(self, v):
        s = self.fields({"format": (self.text, True), "version": (self.uint(32), True), "sourceSha256": (self.sha256, True)})(v)
        if s["format"] != DOCUMENT_FORMAT or s["version"] != 1:
            self.fail("bad_value", "göç kaynağı yalnız kentos.document sürüm 1 olabilir")
        return s

    def layer(self, v):
        n = self.fields(
            {
                "id": (self.text, True),
                "name": (self.text, True),
                **({"snap": (self.layer_snap_, False)} if self.layer_snap else {}),
                **({"fields": (self.layer_fields_, False)} if self.layer_fields else {}),
                **({"service": (self.service_, False), "feed": (self.feed_, False)} if self.services else {}),
                **({"time": (self.layer_time_, False), "scenario": (self.scenario_, False), "replaces": (self.text, False)} if self.temporal else {}),
                **({"filter": (self.layer_filter_, False)} if self.filters else {}),
                **({"actions": (self.layer_actions_, False), "card": (self.info_card_, False)} if self.attachments else {}),
                **({"compose": (self.layer_compose_, False)} if self.compose else {}),
                **({"plot": (self.only_false, False)} if self.look else {}),
                **({"frozen": (self.only_true, False)} if self.frozen else {}),
                # Schema 256 (docs/adr/9198): the node on the mobile clients; shown, the default, is never written.
                **({"mobile": (self.layer_mobile_, False)} if self.layer_mobile else {}),
                # Schema 60 (docs/adr/0413 §3): the attribute table's rules.
                **({"tableStyles": (self.table_styles_, False)} if self.forms else {}),
                # Schema 60 (docs/adr/0422 §4): the subtypes.
                **({"subtypes": (self.subtypes_, False)} if self.forms else {}),
                # Schema 60 (docs/adr/0423 §4): the value groups.
                **({"contingents": (self.contingents_, False)} if self.forms else {}),
                # Schema 60 (docs/adr/0438 §1): the record rules.
                **({"rules": (self.layer_rules_, False)} if self.forms else {}),
                # Schema 136 (docs/adr/0758): the indexes.
                **({"indexes": (self.layer_indexes_, False)} if self.layer_indexes else {}),
                # Schema 98 (docs/adr/0583 §1): the system its objects came from.
                **({"sourceCrs": (self.source_crs_, False)} if self.source_crs else {}),
                # Schema 106 (docs/adr/0633 §3): the layer as a dataset and what it was derived from.
                **({"dataset": (self.dataset_, False), "derivation": (self.derivation_, False)} if self.datasets else {}),
                # GIS data 2 (docs/adr/9101 §3): a data layer's table.
                **({"data": (self.data_layer_, False)} if getattr(self, "gis_version", 0) >= GIS_WITH_DATA_LAYERS else {}),
                # GIS data 4 (docs/adr/9105 §4): Nesne sayısını göster, only true.
                **({"classCounts": (self.only_true, False)} if getattr(self, "gis_version", 0) >= GIS_WITH_CLASS_COUNTS else {}),
                # GIS data 7 (docs/adr/9192): where the layer's objects were copied from.
                **({"origin": (self.layer_origin_, False)} if getattr(self, "gis_version", 0) >= GIS_WITH_LAYER_ORIGINS else {}),
                # Schema 102 (docs/adr/0622 §5): what the layer holds.
                **({"geometry": (self.enum(("point", "line", "area", "annotation")), False)} if self.layer_geometry else {}),
                "type": (self.enum(("group", "layer")), True),
                "style": (self.layer_style, True),
                "locked": (self.bool, True),
                "visible": (self.bool, True),
                "children": (self.array(self.layer), True),
                "expanded": (self.bool, True),
            }
        )(v)
        if "snap" in n and n["type"] == "group":
            self.fail("bad_value", "grubun keneti olmaz; kenet yalnız katmanındır")
        if "fields" in n and n["type"] == "group":
            self.fail("bad_value", "grubun alanları olmaz; alanlar yalnız katmanındır")
        if "service" in n and "feed" in n:
            self.fail("bad_value", "katman hem servisten çizilir hem nesnelerini bir kaynaktan alır; ikisi birden olmaz")
        if "service" in n and n["type"] == "group":
            self.fail("bad_value", "grubun servisi olmaz; servis yalnız katmanındır")
        if "feed" in n and n["type"] == "group":
            self.fail("bad_value", "grubun veri kaynağı olmaz; kaynak yalnız katmanındır")
        if "time" in n and n["type"] == "group":
            self.fail("bad_value", "grubun zamanı olmaz; zaman yalnız katmanındır")
        if "scenario" in n and n["type"] == "layer":
            self.fail("bad_value", "katman senaryo olmaz; yalnız grup senaryodur")
        if "replaces" in n and n["type"] == "group":
            self.fail("bad_value", "grup bir katmanın yerine geçmez; yalnız katman geçer")
        if "filter" in n and n["type"] == "group":
            self.fail("bad_value", "grubun süzgeci olmaz; süzgeç yalnız katmanındır")
        if "actions" in n and n["type"] == "group":
            self.fail("bad_value", "grubun eylemi olmaz; eylemler yalnız katmanındır")
        if "card" in n and n["type"] == "group":
            self.fail("bad_value", "grubun bilgi kartı olmaz; kart yalnız katmanındır")
        if "compose" in n and n["type"] == "group":
            self.fail("bad_value", "grubun katman çizimi olmaz; katman çizimi yalnız katmanındır")
        if "tableStyles" in n and n["type"] == "group":
            self.fail("bad_value", "grubun koşullu biçimi olmaz; yalnız katmanın olur")
        if ("dataset" in n or "derivation" in n) and n["type"] == "group":
            self.fail("bad_value", "grubun veri kümesi bilgisi ve türetim kaydı olmaz; yalnız katmanın olur")
        if "data" in n and n["type"] == "group":
            self.fail("bad_value", "grubun veri tablosu olmaz; yalnız katmanın olur")
        if "classCounts" in n and n["type"] == "group":
            self.fail("bad_value", "grubun nesne sayısı gösterilmez; yalnız katmanınki gösterilir")
        if "origin" in n and n["type"] == "group":
            self.fail("bad_value", "grubun kaynağı olmaz; yalnız katmanın olur")
        if sum(k in n for k in ("service", "feed", "data")) > 1:
            self.fail("bad_value", "katman tek bir yerden gelir: bir harita servisinden, bir servisin nesnelerinden ya da bir veri tablosundan")
        if "sourceCrs" in n and n["type"] == "group":
            self.fail("bad_value", "grubun kaynak sistemi olmaz; yalnız katmanın olur")
        if "geometry" in n and n["type"] == "group":
            self.fail("bad_value", "grubun türü olmaz; nokta, çizgi, alan ya da açıklama yalnız katmanın türüdür")
        if "contingents" in n:
            if n["type"] == "group":
                self.fail("bad_value", "grubun değer bileşimleri olmaz; yalnız katmanın olur")
            problem = contingents_problem(n.get("fields", []), n.get("subtypes"), n["contingents"])
            if problem:
                self.fail("bad_value", problem)
        if "indexes" in n:
            if n["type"] == "group":
                self.fail("bad_value", "grubun dizinleri olmaz; yalnız katmanın olur")
            problem = layer_indexes_problem(n.get("fields", []), n["indexes"])
            if problem:
                self.fail("bad_value", problem)
        if "rules" in n:
            if n["type"] == "group":
                self.fail("bad_value", "grubun kayıt kuralları olmaz; yalnız katmanın olur")
            problem = layer_rules_problem(n.get("fields", []), n["rules"])
            if problem:
                self.fail("bad_value", problem)
        if "subtypes" in n:
            if n["type"] == "group":
                self.fail("bad_value", "grubun alt türleri olmaz; yalnız katmanın olur")
            problem = subtypes_problem(n.get("fields", []), n["subtypes"])
            if problem:
                self.fail("bad_value", problem)
        return n

    # Schema 60's record rules (docs/adr/0438 §1): rule by rule; `warning` only true, the list not empty.

    # Schema 136's indexes (docs/adr/0758): index by index; `unique` and `nullsEqual` only true, the list not empty.

    def layer_indexes_(self, v):
        def only_true(x):
            if self.bool(x) is not True:
                self.fail("bad_value", "unique ve nullsEqual yalnız true yazılır")
            return True

        index = self.fields({"name": (self.text, True), "fields": (self.array(self.text), True),
                             "unique": (only_true, False), "nullsEqual": (only_true, False)})
        out = self.array(index)(v)
        if not out:
            self.fail("bad_value", "boş liste yazılmaz; dizin yoksa alan hiç yazılmaz")
        return out

    def layer_rules_(self, v):
        def only_true(x):
            if self.bool(x) is not True:
                self.fail("bad_value", "warning yalnız true yazılır")
            return True

        def nonempty_texts(x):
            out = self.array(self.text)(x)
            if not out:
                self.fail("bad_value", "boş alan listesi yazılmaz")
            return out

        rule = self.fields({"id": (self.text, True), "name": (self.text, True), "rule": (self.text, True),
                            "message": (self.text, True), "warning": (only_true, False),
                            "fields": (nonempty_texts, False)})
        out = self.array(rule)(v)
        if not out:
            self.fail("bad_value", "boş liste yazılmaz; kural yoksa alan hiç yazılmaz")
        return out

    # Schema 60's value groups (docs/adr/0423 §1): field by field; `restrictive` only true, the list not empty.

    def contingents_(self, v):
        def only_true(x):
            if self.bool(x) is not True:
                self.fail("bad_value", "restrictive yalnız true yazılır")
            return True

        def cell(x):
            c = self.fields({"kind": (self.enum(("any", "empty", "code")), True), "code": (self.text, False)})(x)
            if (c["kind"] == "code") != ("code" in c):
                self.fail("bad_value", "kod yalnız code hücresinde yazılır, orada zorunludur")
            return c

        row = self.fields({"cells": (self.array(cell), True), "subtype": (self.text, False)})
        group = self.fields({"name": (self.text, True), "fields": (self.array(self.text), True),
                             "restrictive": (only_true, False), "rows": (self.array(row), True)})
        out = self.array(group)(v)
        if not out:
            self.fail("bad_value", "boş liste yazılmaz; grup yoksa alan hiç yazılmaz")
        return out

    # Schema 60's subtypes (docs/adr/0422 §1): field by field; `required` only true, the label and the lists not
    # written empty. Their fit to the layer's fields is checked with the layer.

    def dataset_(self, v):
        """Schema 106 (docs/adr/0633 §1): a layer's description as a dataset; an absent part is not written, nothing
        empty is."""
        def line(x):
            t = self.text(x)
            if not (1 <= len(t) <= 200) or t.strip() != t or any(unicodedata.category(c) == "Cc" for c in t):
                self.fail("bad_value", "satır boş, baş ya da sonda boşluklu, 200 karakterden uzun ya da denetim karakterli")
            return t

        def long_text(x):
            t = self.text(x)
            if not (1 <= len(t) <= 10000) or not t.strip():
                self.fail("bad_value", "metin boş ya da 10000 karakterden uzun")
            return t

        def email(x):
            t = line(x)
            user, at, host = t.partition("@")
            if not at or not user or "." not in host or host.startswith(".") or host.endswith(".") or any(c.isspace() for c in t):
                self.fail("bad_value", f"“{t}” bir e-posta adresi değil")
            return t

        def party(x):
            p = self.fields({"name": (line, False), "organisation": (line, False), "email": (email, False)})(x)
            if not p:
                self.fail("bad_value", "sorumlunun adı, kurumu ya da e-postası yazılmalı")
            return p

        def keywords(x):
            lst = self.array(line)(x)
            if not lst or len(lst) > 50 or len(set(lst)) != len(lst):
                self.fail("bad_value", "anahtar sözcükler boş, 50'den çok ya da yinelenmiş")
            return lst

        def day(x):
            t = self.text(x)
            if not _is_date(t):
                self.fail("bad_value", f"“{t}” bir gün değil (YYYY-AA-GG)")
            return t

        def scale(x):
            n = self.uint(32)(x)
            if n == 0:
                self.fail("bad_value", "ölçeğin paydası sıfırdan büyük olur")
            return n

        def metres(x):
            f = self.float(x)
            if not (math.isfinite(f) and f > 0):
                self.fail("bad_value", "değer sıfırdan büyük bir metre olur")
            return f

        d = self.fields({
            "title": (line, False), "description": (long_text, False), "responsible": (party, False),
            "license": (line, False), "constraints": (long_text, False), "keywords": (keywords, False),
            "updated": (day, False), "scale": (scale, False), "resolution": (metres, False),
            "accuracy": (metres, False), "completeness": (long_text, False), "statement": (long_text, False),
        })(v)
        if not d:
            self.fail("bad_value", "boş veri kümesi bilgisi yazılmaz")
        return d

    def data_layer_(self, v):
        """GIS data 2 (docs/adr/9101 §2): where a data layer's rows are. A flag is written only when true; a database's
        address carries no password and names a server and a database; a file's relative path uses `/`."""
        def text_(x):
            t = self.text(x)
            if not t.strip() or len(t) > 2048:
                self.fail("bad_value", "boş ya da 2048 karakterden uzun metin")
            return t

        def flag(x):
            if x is not True:
                self.fail("bad_value", "bayrak yalnız true yazılır")
            return x

        def srid(x):
            n = self.uint(32)(x)
            if n == 0:
                self.fail("bad_value", "tanımsız sistemin EPSG kodu yazılmaz")
            return n

        types = ("GEOMETRY", "POINT", "LINESTRING", "POLYGON", "MULTIPOINT", "MULTILINESTRING", "MULTIPOLYGON",
                 "GEOMETRYCOLLECTION", "CIRCULARSTRING", "COMPOUNDCURVE", "CURVEPOLYGON", "MULTICURVE", "MULTISURFACE")
        geometry = self.fields({"column": (text_, True), "typeName": (self.enum(types), True), "srid": (srid, False),
                                "z": (flag, False), "m": (flag, False)})
        def extent(x):
            if type(x) is not list or len(x) != 4:
                self.fail("bad_value", "tablonun kutusu dört sayıdır")
            b = [self.float(n) for n in x]
            if any(n != n or n in (float("inf"), float("-inf")) for n in b) or b[0] > b[2] or b[1] > b[3]:
                self.fail("bad_value", "tablonun kutusu dört sonlu sayıdır, en küçükler en büyüklerden önce")
            return b

        # GIS data 5 (docs/adr/9114 §1): which columns hold a text's words, height, angle, alignment and width factor.
        text_map = self.fields({"text": (text_, True), "height": (text_, False), "angle": (text_, False),
                                "align": (text_, False), "width": (text_, False)})
        texts = {"text": (text_map, False)} if getattr(self, "gis_version", 0) >= GIS_WITH_TEXT_TABLES else {}
        d = self.fields({"driver": (self.enum(("gpkg", "postgis")), True), "address": (text_, True),
                         "relative": (text_, False), "table": (text_, True), "key": (text_, True),
                         "geometry": (geometry, False), "extent": (extent, False), "readOnly": (flag, False),
                         **texts})(v)
        if "extent" in d and "geometry" not in d:
            self.fail("bad_value", "geometrisiz tablonun kutusu olmaz")
        if d["driver"] == "postgis":
            a = d["address"]
            if not (a.startswith("postgresql://") or a.startswith("postgres://")):
                self.fail("bad_value", "veritabanı adresi postgresql:// ile başlar")
            rest = a.split("://", 1)[1]
            authority, _, tail = rest.partition("/")
            user, at, host = authority.rpartition("@")
            database, _, query = tail.partition("?")
            if (at and ":" in user) or any(kv.split("=", 1)[0].lower() == "password" for kv in query.split("&") if kv):
                self.fail("bad_value", "adreste parola var; parola projeye yazılmaz")
            if not host.strip() or not database.strip():
                self.fail("bad_value", "adreste sunucu ya da veritabanı yok")
            if "relative" in d:
                self.fail("bad_value", "veritabanının göreli yolu olmaz")
        if "\\" in d.get("relative", ""):
            self.fail("bad_value", "göreli yol / ile yazılır")
        if "geometry" in d and d["geometry"]["column"] == d["key"]:
            self.fail("bad_value", "geometri sütunu anahtar olamaz")
        if "text" in d:
            columns = [d["text"][k] for k in ("text", "height", "angle", "align", "width") if k in d["text"]]
            if len(set(columns)) != len(columns):
                self.fail("bad_value", "bir sütun yazının iki parçası olamaz")
            if d.get("geometry", {}).get("typeName") not in ("POINT", "MULTIPOINT"):
                self.fail("bad_value", "yazıların tablosunun geometrisi nokta olmalı (POINT ya da MULTIPOINT)")
            if d["key"] in columns or d["geometry"]["column"] in columns:
                self.fail("bad_value", "yazı sütunu anahtar ya da geometri olamaz")
        return d

    def layer_origin_(self, v):
        """GIS data 7 (docs/adr/9192): where a layer's objects were copied from: the format, the file or database address
        (no password), the table, the file's SHA-256 and when it was read (UTC, to the second)."""
        def word(x):
            t = self.text(x)
            if not t or any(c not in "abcdefghijklmnopqrstuvwxyz0123456789" for c in t):
                self.fail("bad_value", "kaynağın biçimi küçük harflerle bir sözcük olur")
            return t

        def address(x):
            t = self.text(x)
            if not t.strip() or t.strip() != t:
                self.fail("bad_value", "kaynağın adresi boş ya da baş veya sonda boşluklu olamaz")
            auth = t.split("://", 1)[1].split("/", 1)[0] if "://" in t else ""
            if "password=" in t or ("@" in auth and ":" in auth.split("@", 1)[0]):
                self.fail("bad_value", "kaynağın adresi parola taşımaz")
            return t

        def table(x):
            t = self.text(x)
            if not t.strip():
                self.fail("bad_value", "kaynağın tablosu boş olamaz")
            return t

        def hex64(x):
            t = self.text(x)
            if len(t) != 64 or any(c not in "0123456789abcdef" for c in t):
                self.fail("bad_value", "kaynağın özeti 64 haneli küçük harfli SHA-256 olur")
            return t

        def instant(x):
            t = self.text(x)
            if not re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z", t):
                self.fail("bad_value", "kaynağın okunduğu zaman 2026-11-23T09:30:00Z biçiminde olur")
            return t

        return self.fields({"driver": (word, True), "address": (address, True), "table": (table, False),
                            "sha256": (hex64, False), "at": (instant, True)})(v)

    def derivation_(self, v):
        """Schema 106 (docs/adr/0633 §2): what a processing tool made the layer from."""
        def hex64(x):
            t = self.text(x)
            if len(t) != 64 or any(c not in "0123456789abcdef" for c in t):
                self.fail("bad_value", "özet 64 haneli küçük harfli SHA-256 olur")
            return t

        def nonempty(x):
            t = self.text(x)
            if not t:
                self.fail("bad_value", "boş metin yazılmaz")
            return t

        def revision(x):
            t = nonempty(x)
            if not t.isdigit():
                self.fail("bad_value", "çizim sürümü bir sayı olur")
            return t

        def inputs(x):
            lst = self.array(self.fields({"layer": (nonempty, True), "name": (self.text, True),
                                          "digest": (hex64, True), "source": (nonempty, False)}))(x)
            if not lst or len(lst) > 200 or len({i["layer"] for i in lst}) != len(lst):
                self.fail("bad_value", "girdiler boş, 200'den çok ya da bir katmanı iki kez anıyor")
            return lst

        def parameters(x):
            if type(x) is not dict or not x:
                self.fail("bad_value", "değerler boş olmayan bir harita olur")
            return self.any(x)

        def environment(x):
            t = nonempty(x)
            if len(t) > 200 or t.strip() != t or any(c < " " for c in t):
                self.fail("bad_value", "ortam en çok 200 karakterlik tek satırdır")
            return t

        # GIS data 1 (docs/adr/8057 §15): the extension whose tool made the layer, and where its code ran.
        extended = {
            "extension": (self.fields({"extension": (nonempty, True), "version": (nonempty, True),
                                       "digest": (nonempty, True)}), False),
            "environment": (environment, False),
        } if getattr(self, "gis_version", 0) >= GIS_WITH_EXTENSION_DERIVATIONS else {}
        d = self.fields({
            "tool": (nonempty, True), "label": (nonempty, True), "toolVersion": (self.uint(32), True),
            "parameters": (parameters, False), "inputs": (inputs, False), "documentRevision": (revision, True),
            "engine": (nonempty, True), "at": (nonempty, True), **extended,
        })(v)
        pin = d.get("extension")
        if pin is not None:
            tool = d["tool"]
            if not (tool.startswith("ext.") and tool[4:].rsplit(".", 1)[0] == pin["extension"]) \
                    or re.fullmatch(r"sha256:[0-9a-f]{64}", pin["digest"]) is None \
                    or not all(c.isascii() and (c.isalnum() or c in ".-+") for c in pin["version"]):
                self.fail("bad_value", "türetim kaydının eklentisi aracına uymuyor")
        return d

    def source_crs_(self, v):
        """Schema 98 (docs/adr/0583 §1): the system a layer's objects came from; `srid` and `area` written only when
        known."""
        def nonempty(x):
            t = self.text(x)
            if t.strip() == "":
                self.fail("bad_value", "boş metin yazılmaz")
            return t

        def axis(x):
            if x not in ("en", "ne", "latlon"):
                self.fail("bad_value", f"eksen sırası “{x}” olamaz: en, ne ya da latlon")
            return x

        def unit(x):
            if x not in ("metre", "degree"):
                self.fail("bad_value", f"birim “{x}” olamaz: metre ya da degree")
            return x

        def srid(x):
            n = self.uint(32)(x)
            if n == 0:
                self.fail("bad_value", "yerel sistemin EPSG kodu yoktur; srid yazılmaz")
            return n

        def wkt(x):
            t = nonempty(x)
            if len(t) > 16384:
                self.fail("bad_value", "WKT 16384 karakterden uzun")
            return t

        return self.fields({"srid": (srid, False), "name": (nonempty, True), "wkt": (wkt, True),
                            "axisOrder": (axis, True), "unit": (unit, True), "area": (self.text, False)})(v)

    def subtypes_(self, v):
        def only_true(x):
            if self.bool(x) is not True:
                self.fail("bad_value", "required yalnız true yazılır")
            return True

        def label(x):
            t = self.text(x)
            if t == "":
                self.fail("bad_value", "boş ad yazılmaz; ad yoksa alan hiç yazılmaz")
            return t

        rule = self.fields({"field": (self.text, True), "values": (self.array(self.text), False),
                            "default": (self.text, False), "required": (only_true, False)})

        def rules(x):
            out = self.array(rule)(x)
            if not out:
                self.fail("bad_value", "boş liste yazılmaz; kural yoksa alan hiç yazılmaz")
            return out

        kind = self.fields({"code": (self.text, True), "label": (label, False), "fields": (rules, False)})
        return self.fields({"field": (self.text, True), "types": (self.array(kind), True)})(v)

    # Schema 60's table rules (docs/adr/0413 §1): field by field, then the rules' rule; `bold` only true, the list not
    # empty, at most 50.

    def table_styles_(self, v):
        def only_true(v):
            if self.bool(v) is not True:
                self.fail("bad_value", "bold yalnız true yazılır")
            return True

        rule = self.fields({"field": (self.text, False), "condition": (self.text, True), "background": (self.text, False),
                            "color": (self.text, False), "bold": (only_true, False)})
        rules = self.array(rule)(v)
        if not rules:
            self.fail("bad_value", "boş liste yazılmaz; kural yoksa alan hiç yazılmaz")
        if len(rules) > 50:
            self.fail("bad_value", f"Bir katmanın tablosunda en çok 50 biçim kuralı olur; {len(rules)} verildi.")
        hexed = lambda c: len(c) == 7 and c[0] == "#" and all(x in "0123456789abcdefABCDEF" for x in c[1:])  # noqa: E731
        for i, r in enumerate(rules, 1):
            if not r["condition"].strip():
                self.fail("bad_value", f"{i}. kuralın koşulu boş.")
            if len(r["condition"]) > 2000:
                self.fail("bad_value", f"{i}. kuralın koşulu en çok 2000 karakter olabilir.")
            if "field" in r and not r["field"].strip():
                self.fail("bad_value", f"{i}. kuralın alanı boş; satır için alanı vermeyin.")
            for key, word in (("background", "zemin"), ("color", "yazı")):
                if key in r and not hexed(r[key]):
                    self.fail("bad_value", f"{i}. kuralın {word} rengi “{r[key]}” #RRGGBB biçiminde değil.")
            if "background" not in r and "color" not in r and not r.get("bold"):
                self.fail("bad_value", f"{i}. kural hiçbir şey vermiyor: zemin rengi, yazı rengi ya da kalınlık verin.")
        return rules

    # Schema 41's composition (docs/adr/0226 §3, §4): read field by field, then checked by the contract's rule; what says
    # nothing (an opacity of 1, the normal mode, a mask's switch off) is not written.

    def layer_compose_(self, v):
        def opacity(v):
            o = self.float(v)
            if o == 1.0:
                self.fail("bad_value", "1 saydamlığı yazılmaz; katman opaksa alan boş bırakılır")
            return o

        def blend(v):
            name = self.text(v)
            if name == "normal":
                self.fail("bad_value", "normal karışım kipi yazılmaz; kip normalse alan boş bırakılır")
            if name not in BLEND_MODES:
                self.fail("bad_value", f"bilinmeyen karışım kipi “{name}”")
            return name

        def switch(v):
            if self.bool(v) is not True:
                self.fail("bad_value", "maskenin kaynağı yalnız true yazılır; kapalıysa yazılmaz")
            return True

        mask = self.fields({"size": (self.float, True), "labels": (switch, False), "markers": (switch, False), "targets": (self.array(self.text), True)})
        c = self.fields({"mask": (mask, False), "blend": (blend, False), "opacity": (opacity, False)})(v)
        p = compose_problem(c)
        if p:
            self.fail("bad_value", p)
        return c

    # Schema 40's actions, card and attachments (docs/adr/0225): read field by field, then checked by the contract's rules;
    # an empty list and a card's switch written on are not written.

    def layer_actions_(self, v):
        xs = self.array(self.fields({"name": (self.text, True), "target": (self.text, True)}))(v)
        if not xs:
            self.fail("bad_value", "katmanın eylem listesi boş; boş liste yazılmaz")
        p = actions_problem(xs)
        if p:
            self.fail("bad_value", p)
        return xs

    def info_card_(self, v):
        c = self.fields(
            {"text": (self.text, False), "title": (self.text, False), "fields": (self.array(self.text), False), "actions": (self.bool, False), "attachments": (self.bool, False)}
        )(v)
        if "fields" in c and not c["fields"]:
            self.fail("bad_value", "kartın alan listesi boş; boş liste yazılmaz")
        if c.get("actions") is True or c.get("attachments") is True:
            self.fail("bad_value", "kartın düğmesi açıkken yazılmaz; yalnız kapalısı (false) yazılır")
        p = card_problem(c)
        if p:
            self.fail("bad_value", p)
        return c

    def attachments_(self, v):
        xs = self.array(self.fields({"url": (self.text, False), "file": (self.text, False), "name": (self.text, True), "note": (self.text, False), "asset": (self.text, False)}))(v)
        if not xs:
            self.fail("bad_value", "nesnenin ek listesi boş; boş liste yazılmaz")
        p = attachments_problem(xs)
        if p:
            self.fail("bad_value", p)
        return xs

    # Schema 35's layer filter (docs/adr/0211 §2): read field by field, then checked by the contract's rule.

    def layer_filter_(self, v):
        f = self.fields({"objects": (self.array(self.id16), False), "expression": (self.text, False)})(v)
        p = layer_filter_problem(f)
        if p:
            self.fail("bad_value", p)
        return f

    # Schema 34's time settings and scenarios (docs/adr/0210 §2): read field by field, then checked by the contract's rules.

    def layer_time_(self, v):
        t = self.fields({"start": (self.text, True), "end": (self.text, False), "key": (self.text, False), "cumulative": (self.only_true, False),
                         **({"recordedStart": (self.text, False), "recordedEnd": (self.text, False)} if self.recorded_time else {})})(v)
        p = layer_time_problem(t)
        if p:
            self.fail("bad_value", p)
        return t

    def scenario_(self, v):
        s = self.fields({"note": (self.text, False)})(v)
        p = scenario_problem(s)
        if p:
            self.fail("bad_value", p)
        return s

    # Schema 32's map services (docs/adr/0208 §2): read field by field, then checked whole by the contract's rules.

    def nonempty_texts(self, v):
        texts = self.array(self.text)(v)
        if not texts:
            self.fail("bad_value", "boş liste yazılmaz")
        return texts

    def layer_mobile_(self, v):
        if self.text(v) not in ("edit", "hide"):
            self.fail("bad_value", f"mobile “{v}” olamaz: edit ya da hide yazılır (gösterilen katmanda alan yoktur)")
        return v

    def only_false(self, v):
        if self.bool(v) is not False:
            self.fail("bad_value", "plot yalnız false yazılır; yazdırılan katmanda alan yoktur")
        return False

    def only_true(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "false yazılmaz; alan yalnız true iken vardır")
        return True

    def tile_grid(self, v):
        matrix = self.fields(
            {
                "id": (self.text, True),
                "x0": (self.float, True),
                "y0": (self.float, True),
                "resolution": (self.float, True),
                "tileWidth": (self.uint(32), True),
                "tileHeight": (self.uint(32), True),
                "matrixWidth": (self.uint(64), True),
                "matrixHeight": (self.uint(64), True),
            }
        )
        return self.fields({"srid": (self.uint(32), True), "matrices": (self.array(matrix), True)})(v)

    def service_(self, v):
        s = self.fields(
            {
                "kind": (self.enum(SERVICE_KINDS), True),
                "url": (self.text, True),
                "layers": (self.nonempty_texts, False),
                "style": (self.text, False),
                "format": (self.text, False),
                "srid": (self.uint(32), False),
                "grid": (self.tile_grid, False),
                "matrixSet": (self.text, False),
                "template": (self.text, False),
                "tileSize": (self.uint(32), False),
                "minZoom": (self.uint(32), False),
                "maxZoom": (self.uint(32), False),
                "subdomains": (self.nonempty_texts, False),
                "yFlip": (self.only_true, False),
                "transparent": (self.only_true, False),
                "version": (self.text, False),
                "params": (self.array(self.fields({"name": (self.text, True), "value": (self.text, True)})), False),
                "dynamic": (self.only_true, False),
                "attribution": (self.text, False),
                "opacity": (self.float, False),
                "connection": (self.text, False),
                "preset": (self.text, False),
                "bbox": (self.array(self.float), False),
            }
        )(v)
        if "params" in s and not s["params"]:
            self.fail("bad_value", "boş parametre listesi yazılmaz")
        if "bbox" in s and len(s["bbox"]) != 4:
            self.fail("bad_value", f"servisin kapsamı 4 sayı olmalı, {len(s['bbox'])} var")
        problem = service_problem(s)
        if problem:
            self.fail("bad_value", problem)
        return s

    def feed_(self, v):
        f = self.fields(
            {
                "kind": (self.enum(FEED_KINDS), True),
                "url": (self.text, True),
                "name": (self.text, False),
                "srid": (self.uint(32), False),
                "filter": (self.text, False),
                "bbox": (self.array(self.float), False),
                "limit": (self.uint(64), False),
                "version": (self.text, False),
                "key": (self.text, False),
                "connection": (self.text, False),
                "fetched": (self.text, False),
            }
        )(v)
        if "bbox" in f and len(f["bbox"]) != 4:
            self.fail("bad_value", f"istenen alan 4 sayı olmalı, {len(f['bbox'])} var")
        problem = feed_problem(f)
        if problem:
            self.fail("bad_value", problem)
        return f

    def connections_(self, v):
        conn = self.fields(
            {
                "id": (self.text, True),
                "name": (self.text, True),
                "origin": (self.text, True),
                "auth": (self.enum(AUTH_KINDS), True),
                "names": (self.nonempty_texts, False),
                "tokenUrl": (self.text, False),
                "scope": (self.text, False),
            }
        )
        all_ = self.array(conn)(v)
        if not all_:
            self.fail("bad_value", "boş bağlantı listesi yazılmaz")
        problem = connections_problem(all_)
        if problem:
            self.fail("bad_value", problem)
        return all_

    def address_locators_(self, v):
        """The project's address data (schema 42, docs/adr/0229 §2): read field by field, an area list and a field's
        name never empty; then checked whole."""

        def field(v):
            t = self.text(v)
            if not t:
                self.fail("bad_value", "boş alan adı yazılmaz")
            return t

        optional = ("neighbourhood", "district", "province", "postcode", "building", "code")
        doors = self.fields({"layer": (self.text, True), "street": (field, True), "door": (field, True), **{k: (field, False) for k in optional}})
        streets = self.fields({"layer": (self.text, True), "name": (field, True), "neighbourhood": (field, False), "district": (field, False)})
        area = self.fields({"layer": (self.text, True), "level": (self.enum(AREA_LEVELS), True), "name": (field, True), "district": (field, False)})

        def areas(v):
            all_ = self.array(area)(v)
            if not all_:
                self.fail("bad_value", "boş bölge listesi yazılmaz")
            return all_

        locator = self.fields(
            {
                "id": (self.text, True),
                "name": (self.text, True),
                "doors": (doors, False),
                "streets": (streets, False),
                "areas": (areas, False),
                "minScore": (self.uint(32), True),
                "reach": (self.float, True),
            }
        )
        all_ = self.array(locator)(v)
        if not all_:
            self.fail("bad_value", "boş adres verisi listesi yazılmaz")
        problem = address_locators_problem(all_)
        if problem:
            self.fail("bad_value", problem)
        return all_

    def networks_(self, v):
        """The project's networks (schema 33, docs/adr/0209 §2): read field by field, lists only when not empty, a
        direction's field and values only with a field direction; then checked whole. A field direction's lists come
        back as the contract's JSON form writes them: all three, an empty one too."""

        def direction(v):
            d = self.fields(
                {
                    "kind": (self.enum(DIRECTION_KINDS), True),
                    "field": (self.text, False),
                    "forward": (self.nonempty_texts, False),
                    "backward": (self.nonempty_texts, False),
                    "closed": (self.nonempty_texts, False),
                }
            )(v)
            if d["kind"] != "field":
                if len(d) > 1:
                    self.fail("bad_value", "yönün alanı ve değerleri yalnız alanla yönde yazılır")
                return d
            if "field" not in d:
                self.fail("missing_field", "alanla yönün alanı yok")
            return {"kind": "field", "field": d["field"], "forward": d.get("forward", []), "backward": d.get("backward", []), "closed": d.get("closed", [])}

        def nonempty(item, words):
            def read(v):
                all_ = self.array(item)(v)
                if not all_:
                    self.fail("bad_value", words)
                return all_

            return read

        def unit(v):
            u = self.text(v)
            if not u:
                self.fail("bad_value", "boş birim yazılmaz")
            return u

        edge = self.fields({"layer": (self.text, True), "filter": (self.text, False)})
        junction = self.fields(
            {"layer": (self.text, True), "role": (self.enum(JUNCTION_ROLES), True), "filter": (self.text, False), "closed": (self.text, False)}
        )
        def delay(v):
            d = self.float(v)
            if d == 0.0:
                self.fail("bad_value", "sıfır gecikme yazılmaz")
            return d

        period = self.fields(
            {"from": (self.uint(32), True), "to": (self.uint(32), True), "factor": (self.float, False), "field": (self.text, False)}
        )
        turn_layer = self.fields({"layer": (self.text, True), "filter": (self.text, False), "field": (self.text, False)})
        turned = self.network_turns
        cost = self.fields(
            {
                "name": (self.text, True),
                "kind": (self.enum(NETWORK_COST_KINDS), True),
                "field": (self.text, True),
                "unit": (unit, False),
                "speed": (self.float, False),
                **({"periods": (nonempty(period, "boş dönem listesi yazılmaz"), False)} if turned else {}),
            }
        )
        turns = self.fields(
            {
                "uTurns": (self.enum(U_TURNS), True),
                "straight": (delay, False),
                "right": (delay, False),
                "left": (delay, False),
                "back": (delay, False),
                "layers": (nonempty(turn_layer, "boş dönüş katmanı listesi yazılmaz"), False),
            }
        )
        levels = self.fields({"start": (self.text, True), "end": (self.text, True), "inside": (self.text, False)})
        terminal = self.fields({"id": (self.text, True), "name": (self.text, True)})
        config = self.fields({"value": (self.text, True), "terminals": (self.array(terminal), True),
                              "paths": (self.array(self.array(self.text)), True)})
        device = self.fields({"layer": (self.text, True), "terminals": (self.array(terminal), True),
                              "paths": (self.array(self.array(self.text)), True),
                              **({"by": (self.text, False), "configs": (nonempty(config, "boş yapılandırma listesi yazılmaz"), False)}
                                 if self.network_configs else {})})
        terminals = self.fields({"start": (self.text, True), "end": (self.text, True), "devices": (self.array(device), True)})
        subnetworks = self.fields({"name": (self.text, False), "attribute": (self.text, True),
                                   "reach": (self.enum(SUBNETWORK_REACHES), True),
                                   **({"keepCurrent": (self.true_only, False)} if self.network_configs else {})})
        limit = self.fields({"field": (self.text, True), "value": (self.float, True)})
        forbid = self.fields({"field": (self.text, True),
                              "values": (lambda x: self.nonempty_texts(x), True)})
        profile = self.fields({"name": (self.text, True),
                               "limits": (nonempty(limit, "boş sınır listesi yazılmaz"), False),
                               "forbidden": (nonempty(forbid, "boş yasak listesi yazılmaz"), False),
                               "topSpeed": (self.float, False), "bothWays": (self.true_only, False)})
        closures = self.fields({"from": (self.text, True), "to": (self.text, True),
                                **({"days": (self.text, False), "hours": (self.text, False)} if self.timed_closures else {})})
        network = self.fields(
            {
                "id": (self.text, True),
                "name": (self.text, True),
                "kind": (self.enum(NETWORK_KINDS), True),
                "edges": (self.array(edge), True),
                "junctions": (nonempty(junction, "boş düğüm katmanı listesi yazılmaz"), False),
                "connect": (self.enum(NETWORK_CONNECTS), True),
                "tolerance": (self.float, True),
                "direction": (direction, True),
                "costs": (nonempty(cost, "boş maliyet listesi yazılmaz"), False),
                "closed": (self.text, False),
                **({"turns": (turns, False), "levels": (levels, False)} if turned else {}),
                **({"terminals": (terminals, False), "subnetworks": (subnetworks, False)} if self.network_terminals else {}),
                **({"profiles": (nonempty(profile, "boş araç profili listesi yazılmaz"), False),
                    "closures": (closures, False)} if self.network_profiles else {}),
            }
        )
        all_ = self.array(network)(v)
        if not all_:
            self.fail("bad_value", "boş ağ listesi yazılmaz")
        problem = networks_problem(all_)
        if problem:
            self.fail("bad_value", problem)
        return all_

    def ucs_frame(self, more=None):
        """A UCS's origin and angle (schema 49, docs/adr/0261 §1): the origin within 10 000 km, the angle in [0, 2π)."""
        read = self.fields({**(more or {}), "origin": (self.point, True), "angle": (self.float, True)})

        def frame(v):
            u = read(v)
            if abs(u["origin"]["x"]) > UCS_REACH or abs(u["origin"]["y"]) > UCS_REACH:
                self.fail("bad_value", "UCS'in başlangıcı 10 000 km içinde olmalı")
            if not 0.0 <= u["angle"] < 2.0 * math.pi:
                self.fail("bad_value", "UCS'in açısı [0, 2π) aralığında olmalı")
            return u

        return frame

    def ucs_(self, v):
        """The current UCS (schema 49): never the world's, which is no setting."""
        u = self.ucs_frame()(v)
        if u["origin"]["x"] == 0 and u["origin"]["y"] == 0 and u["angle"] == 0:
            self.fail("bad_value", "dünya UCS'i yazılmaz")
        return u

    def named_ucs_(self, v):
        """The named UCSs (schema 49): names trimmed, 1 to 64 characters without control characters, unique, at most
        100; an empty list is not written."""
        all_ = self.array(self.ucs_frame({"name": (self.text, True)}))(v)
        if not all_:
            self.fail("bad_value", "boş adlı UCS listesi yazılmaz")
        if len(all_) > MOST_NAMED_UCS:
            self.fail("bad_value", f"en çok {MOST_NAMED_UCS} adlı UCS olur")
        seen = set()
        for n in all_:
            name = n["name"]
            if name != name.strip() or not name or len(name) > MOST_UCS_NAME or any(unicodedata.category(c) == "Cc" for c in name):
                self.fail("bad_value", f"“{name}” bir UCS adı olamaz")
            if name in seen:
                self.fail("bad_value", f"“{name}” adlı iki UCS var")
            seen.add(name)
        return all_

    def view_recipe_(self, v):
        """A view's recipe (schema 141, docs/adr/0774 §1): a version of at least 1 and at least one more field; a
        level's id (`below` written only true), a phase view, a layer state's name of 1 to 64 characters, the
        categories left out each once (an unknown one is an unknown field), a scale's denominator from 1 to 100 000."""
        def level(lv):
            out = self.fields({"id": (self.text, True), "below": (self.bool, False)})(lv)
            if not out["id"].strip() or len(out["id"]) > MOST_UCS_NAME or any(unicodedata.category(c) == "Cc" for c in out["id"]):
                self.fail("bad_value", "görünüş tarifinin katı bir kat kimliği olmalı")
            if out.get("below") is False:
                self.fail("bad_value", "görünüş tarifinde `below` yalnız true yazılır")
            return out

        def category(c):
            self.text(c)
            if c not in RECIPE_CATEGORIES:
                self.fail("unknown_field", f"“{c}” bilinen bir tür değil")
            return c

        def detail(d):
            self.text(d)
            if d not in ("schematic", "standard", "detailed"):
                self.fail("unknown_field", f"“{d}” bilinen bir duvar ayrıntısı değil")
            return d

        def crop(b):
            if self.bool(b) is not True:
                self.fail("bad_value", "görünüş tarifinde `crop` yalnız true yazılır")
            return True

        # Schema 143 (docs/adr/0781): the walls' detail and the crop.
        extra = {"detail": (detail, False), "crop": (crop, False)} if self.recipe_detail else {}

        def pen(p):
            out = self.fields({"of": (self.enum(PEN_CATEGORIES), True), "weight": (self.float, False),
                               "color": (self.text, False)})(p)
            if "weight" not in out and "color" not in out:
                self.fail("bad_value", "kalemin kalınlığı ya da rengi olmalı")
            if "weight" in out and not 0.0 <= out["weight"] <= 5.0:
                self.fail("bad_value", "kalemin kalınlığı 0 ile 5 mm arasında olur")
            if "color" in out and not re.fullmatch(r"#[0-9a-fA-F]{6}", out["color"]):
                self.fail("bad_value", "kalemin rengi #rrggbb biçiminde olur")
            return out

        def mono(b):
            if self.bool(b) is not True:
                self.fail("bad_value", "görünüş tarifinde `mono` yalnız true yazılır")
            return True

        # Schema 146 (docs/adr/0783): pens, black and white, the template it follows.
        if self.view_templates:
            extra = {**extra, "pens": (self.array(pen), False), "mono": (mono, False), "template": (self.text, False)}

        def choice(c):
            out = self.fields({"set": (self.text, True), "option": (self.text, True)})(c)
            if not re.match(r"^[a-z0-9-]{1,64}$", out["set"]) or not re.match(r"^[a-z0-9-]{1,64}$", out["option"]):
                self.fail("bad_value", "görünüş tarifinin seçeneği kümenin ve seçeneğin kimliğiyle verilir")
            return out

        # Schema 149 (docs/adr/0788 §3): the design options the view shows.
        if self.options:
            extra = {**extra, "options": (self.array(choice), False)}

        def combo(c):
            if type(c) is not str or not re.match(r"^[a-z0-9-]{1,64}$", c):
                self.fail("bad_value", "görünüş tarifinin bileşimi bir bileşimin kimliğiyle verilir")
            return c

        # Schema 154 (docs/adr/0808): the combination of design options the view shows.
        if self.option_combos:
            extra = {**extra, "combo": (combo, False)}
        r = self.fields({"version": (self.uint(32), True), "level": (level, False), "phase": (self.enum(RECIPE_PHASES + (("renovation",) if self.renovation_view else ())), False),
                         "ceiling": (self.fields({"low": (self.float, True), "high": (self.float, True)}), False),
                         "layerState": (self.text, False), "hidden": (self.array(category), False),
                         "scale": (self.uint(32), False), **extra})(v)
        if "pens" in r:
            ofs = [p["of"] for p in r["pens"]]
            if not ofs or len(set(ofs)) != len(ofs):
                self.fail("bad_value", "görünüş tarifinin kalemleri boş olmaz, her tür bir kez")
        if "ceiling" in r and not 0 <= r["ceiling"]["low"] < r["ceiling"]["high"] <= 100:
            self.fail("bad_value", "tavan görünüşü aralığı 0 ile 100 m arasında olur")
        if "ceiling" in r and self.arch_version < ARCH_WITH_CEILING_RECIPE:
            self.fail("unknown_field", "yansıtılmış tavan planı mimari veri sürümü 37'den önce yok")
        if "template" in r:
            t = r["template"]
            if not t.strip() or len(t) > MOST_UCS_NAME or any(unicodedata.category(c) == "Cc" for c in t):
                self.fail("bad_value", "görünüş tarifinin şablonu bir şablonun kimliği olmalı")
            if set(r) - {"version", "level", "crop", "template", "options", "combo"}:
                self.fail("bad_value", "şablona bağlı tarifte yalnız kat ve kırpma görünümündür")
        if r["version"] < 1:
            self.fail("bad_value", "görünüş tarifinin sürümü en az 1 olur")
        if len(r) == 1:
            self.fail("bad_value", "boş görünüş tarifi yazılmaz")
        if "layerState" in r and (not r["layerState"].strip() or len(r["layerState"]) > 64):
            self.fail("bad_value", "görünüş tarifinin katman durumu bir durumun adı olmalı")
        if "hidden" in r and (not r["hidden"] or len(set(r["hidden"])) != len(r["hidden"])):
            self.fail("bad_value", "görünüş tarifinin gizlenen türleri boş olmaz, her biri bir kez")
        if "scale" in r and not 1 <= r["scale"] <= 100_000:
            self.fail("bad_value", "görünüş tarifinin ölçeği 1:1 ile 1:100 000 arasında olur")
        if "options" in r:
            sets = [c["set"] for c in r["options"]]
            if not sets or len(set(sets)) != len(sets):
                self.fail("bad_value", "görünüş tarifinin seçenekleri boş olmaz, her küme bir kez")
        return r

    def view_templates_(self, v):
        """The project's view templates (schema 146, docs/adr/0783 §2): not empty, at most 50; each an id and a name
        (trimmed, 1–64 characters, no control characters, both unique) and a recipe with no level, crop, template or design options (docs/adr/0788 §3)."""
        def one(t):
            out = self.fields({"id": (self.text, True), "name": (self.text, True), "recipe": (self.view_recipe_, True)})(t)
            for k in ("id", "name"):
                w = out[k]
                if w != w.strip() or not w or len(w) > MOST_UCS_NAME or any(unicodedata.category(c) == "Cc" for c in w):
                    self.fail("bad_value", f"“{w}” bir şablon {'kimliği' if k == 'id' else 'adı'} olamaz")
            if {"level", "crop", "template", "options", "combo"} & set(out["recipe"]):
                self.fail("bad_value", "görünüş şablonu kat, kırpma, tasarım seçeneği ya da başka şablon taşımaz")
            return out
        all_ = self.array(one)(v)
        if not all_:
            self.fail("bad_value", "boş görünüş şablonu listesi yazılmaz")
        if len(all_) > MOST_VIEW_TEMPLATES:
            self.fail("bad_value", f"en çok {MOST_VIEW_TEMPLATES} görünüş şablonu olur")
        for k in ("id", "name"):
            vals = [t[k] for t in all_]
            if len(set(vals)) != len(vals):
                self.fail("bad_value", "aynı adlı ya da kimlikli iki şablon var")
        return all_

    def named_views_(self, v):
        """The named views (schema 52, docs/adr/0285 §1): each a name, a middle within 10 000 km, a width and a height
        above 0 and at most 20 000 km, a twist in [0, 2π); names trimmed, 1 to 64 characters without control
        characters, unique, at most 100; an empty list is not written."""
        read = self.fields({**({"id": (self.text, False)} if self.viewmarks else {}), "name": (self.text, True), "center": (self.point, True), "width": (self.float, True), "height": (self.float, True), "twist": (self.float, True),
                            **({"recipe": (self.view_recipe_, False)} if self.view_recipes else {})})
        all_ = self.array(read)(v)
        if not all_:
            self.fail("bad_value", "boş adlı görünüm listesi yazılmaz")
        if len(all_) > MOST_NAMED_VIEWS:
            self.fail("bad_value", f"en çok {MOST_NAMED_VIEWS} adlı görünüm olur")
        seen, keys = set(), set()
        for w in all_:
            name = w["name"]
            if name != name.strip() or not name or len(name) > MOST_UCS_NAME or any(unicodedata.category(c) == "Cc" for c in name):
                self.fail("bad_value", f"“{name}” bir görünüm adı olamaz")
            if name in seen:
                self.fail("bad_value", f"“{name}” adlı iki görünüm var")
            seen.add(name)
            # A view's stable id (schema 81, docs/adr/0345 §2): its own, else `v-` and its name's FNV-1a; unique.
            if w.get("id") == "":
                self.fail("bad_value", "boş görünüm kimliği yazılmaz")
            if len(w.get("id", "")) > MOST_UCS_NAME or any(unicodedata.category(c) == "Cc" for c in w.get("id", "")):
                self.fail("bad_value", f"“{name}” görünümünün kimliği tutmuyor")
            key = w.get("id") or view_id_of_name(name)
            if key in keys:
                self.fail("bad_value", f"“{name}” görünümünün kimliği başka bir görünümünkiyle aynı")
            keys.add(key)
            if abs(w["center"]["x"]) > UCS_REACH or abs(w["center"]["y"]) > UCS_REACH:
                self.fail("bad_value", "görünümün ortası 10 000 km içinde olmalı")
            if not all(0.0 < w[k] <= MOST_VIEW_SIZE for k in ("width", "height")):
                self.fail("bad_value", "görünümün eni ve boyu 0'dan büyük ve en çok 20 000 km olmalı")
            if not 0.0 <= w["twist"] < 2.0 * math.pi:
                self.fail("bad_value", "görünümün dönüşü [0, 2π) aralığında olmalı")
        return all_

    def variables_(self, v):
        """The project's variables (schema 37, docs/adr/0214 §2.3): each its kind and name, its label and value when
        given (null, true/false, a float64 or text); then checked whole."""

        def value(v):
            if v is None or type(v) in (bool, float, str):
                return v
            self.fail("wrong_type", "null, true/false, float64 ya da metin olmalı")

        def nonempty_label(v):
            t = self.text(v)
            if not t:
                self.fail("bad_value", "boş etiket yazılmaz")
            return t

        variable = self.fields(
            {"name": (self.text, True), "label": (nonempty_label, False), "kind": (self.enum(VARIABLE_KINDS), True), "value": (value, False)}
        )
        all_ = self.array(variable)(v)
        if not all_:
            self.fail("bad_value", "boş değişken listesi yazılmaz")
        problem = variables_problem(all_)
        if problem:
            self.fail("bad_value", problem)
        return all_

    def field_column_(self, v):
        """A field's bound column (schema 133, docs/adr/0753): `made` and `refers` (its table and column, a label),
        at least one."""
        refers = self.fields({"table": (self.text, True), "column": (self.text, True), "label": (self.text, False)})
        c = self.fields({"made": (self.text, False), "refers": (refers, False),
                         # Schema 134 (docs/adr/0755 §4): the CHECK its list comes from.
                         **({"check": (self.text, False)} if self.table_constraints else {})})(v)
        if not c:
            self.fail("bad_value", "column boş yazılmaz")
        return c

    def layer_fields_(self, v):
        """A layer's fields (schema 26, docs/adr/0199 §1): each its name and kind and what it has, `required` only
        true; the list checked whole."""
        field = self.fields(
            {
                **({"id": (self.text, False)} if self.forms else {}),
                "max": (self.text, False),
                "min": (self.text, False),
                # Schema 60 (docs/adr/0412 §4): a date and time, a time of day.
                "kind": (self.enum(FIELD_KINDS + (("datetime", "time") if self.forms else ())
                                   + (WIDE_KINDS if self.field_kinds else ())), True),
                "name": (self.text, True),
                "alias": (self.text, False),
                "scale": (self.uint(32), False),
                "length": (self.uint(32), False),
                # Schema 60 (docs/adr/0418): a retired value.
                "values": (self.array(self.fields({"code": (self.text, True), "label": (self.text, True),
                                                   **({"retired": (self.bool, False), "description": (self.text, False),
                                                       "from": (self.text, False), "until": (self.text, False)}
                                                      if self.forms else {})})), False),
                "default": (self.text, False),
                # Schema 60 (docs/adr/0408 §1): a listed text field holding several codes.
                **({"multiple": (self.bool, False)} if self.forms else {}),
                # Schema 60 (docs/adr/0419): the split and merge policies.
                **({"split": (self.enum(("copy", "clear", "default", "ratio")), False),
                    "merge": (self.enum(("first", "clear", "sum", "min", "max")), False)} if self.forms else {}),
                # Schema 60 (docs/adr/0430): the value list it links.
                **({"domain": (self.text, False)} if self.forms else {}),
                # Schema 60 (docs/adr/0438 §3, §4): unique, the left-out ends, the unit.
                **({"unique": (self.bool, False), "minExclusive": (self.bool, False),
                    "maxExclusive": (self.bool, False), "unit": (self.text, False)} if self.forms else {}),
                # Schema 107 (docs/adr/0638 §5): its values do not leave the drawing.
                **({"withheld": (self.bool, False)} if self.withheld_fields else {}),
                # Schema 133 (docs/adr/0753): the bound table's column.
                **({"column": (self.field_column_, False)} if self.field_columns else {}),
                "required": (self.bool, False),
            }
        )
        all_ = self.array(field)(v)
        if any(f.get("withheld") is False for f in all_):
            self.fail("bad_value", "withheld yalnız true yazılır")
        if any(f.get("required") is False or f.get("multiple") is False for f in all_):
            self.fail("bad_value", "required ve multiple yalnız true yazılır")
        if any(f.get(k) is False for f in all_ for k in ("unique", "minExclusive", "maxExclusive")):
            self.fail("bad_value", "unique, minExclusive ve maxExclusive yalnız true yazılır")
        if any(c.get("retired") is False for f in all_ for c in f.get("values", [])):
            self.fail("bad_value", "retired yalnız true yazılır")
        problem = fields_problem(all_)
        if problem:
            self.fail("bad_value", problem)
        return all_

    # The project's forms (schema 60, spec §6.11, docs/adr/0401).

    def forms_(self, v):
        """The project's forms: each its id, name, layer, draft, releases and `enforce` (true only), each item by its
        type's fields; the list checked whole (`forms_problem`)."""

        def true_(x):
            if self.bool(x) is not True:
                self.fail("bad_value", "yalnız true yazılır")
            return True

        def nonempty(read):
            def check(x):
                lst = read(x)
                if not lst:
                    self.fail("bad_value", "boş liste yazılmaz")
                return lst
            return check

        widgets = ("text", "textArea", "number", "date", "check", "switch", "list", "radio", "segmented", "slider",
                   "color", "checkList", "search", "chips", "tree")
        # docs/adr/0438 §2: when a check is asked (save or submit; as the value changes it is written not at all).
        check = self.fields({"rule": (self.text, True), "message": (self.text, True), "warning": (true_, False),
                             "on": (self.enum(("save", "submit", "leave")), False)})
        # docs/adr/0404 §1: a field's list from another layer, its chain's matches.
        match = self.fields({"field": (self.text, True), "record": (self.text, True),
                             # docs/adr/0439 §4: compared folded.
                             "fold": (true_, False)})
        # docs/adr/0439: the list's order, columns, page, copies, stamp, duplicates and geometry.
        sort = self.fields({"field": (self.text, True), "descending": (true_, False)})
        copy = self.fields({"from": (self.text, True), "to": (self.text, True)})

        def tolerance(v):
            if type(v) not in (int, float) or type(v) is bool:
                self.fail("wrong_type", "sayı olmalı")
            return v

        spatial = self.fields({"relation": (self.enum(("contains", "within", "intersects", "nearest")), True),
                               "tolerance": (tolerance, False)})
        lookup = self.fields({
            "layer": (self.text, True),
            "key": (self.text, True),
            "label": (self.text, False),
            "matches": (nonempty(self.array(match)), False),
            "filter": (self.text, False),
            "sort": (sort, False),
            "columns": (nonempty(self.array(self.text)), False),
            "limit": (self.uint(32), False),
            "copy": (nonempty(self.array(copy)), False),
            "stamp": (self.text, False),
            # "warn" is the default and is not written.
            "duplicates": (self.enum(("first", "refuse")), False),
            "spatial": (spatial, False),
        })

        def item(x):
            if type(x) is not dict:
                self.fail("wrong_type", "harita olmalı")
            shapes = {
                "tab": {"id": (self.text, True), "label": (self.text, True), "items": (items, True),
                        # docs/adr/0426: a tab's visibility rule.
                        "visibleWhen": (self.text, False)},
                "group": {
                    "id": (self.text, True),
                    "label": (self.text, False),
                    "columns": (self.uint(8), False),
                    "visibleWhen": (self.text, False),
                    "collapsed": (true_, False),
                    # docs/adr/0443 §6: two columns filled a row at a time.
                    "across": (true_, False),
                    "items": (items, True),
                },
                "field": {
                    "id": (self.text, True),
                    "field": (self.text, True),
                    "label": (self.text, False),
                    "help": (self.text, False),
                    "placeholder": (self.text, False),
                    "widget": (self.enum(widgets), False),
                    "readOnly": (true_, False),
                    "required": (true_, False),
                    "visibleWhen": (self.text, False),
                    "requiredWhen": (self.text, False),
                    "readOnlyWhen": (self.text, False),
                    "default": (self.text, False),
                    "defaultExpr": (self.text, False),
                    "calculate": (self.text, False),
                    "choiceFilter": (self.text, False),
                    "unique": (true_, False),
                    "reuseLast": (true_, False),
                    "overridable": (true_, False),
                    "suggest": (true_, False),
                    "lookup": (lookup, False),
                    # docs/adr/0439 §6: a searched list's letters before it searches.
                    "minSearch": (self.uint(32), False),
                    "checks": (nonempty(self.array(check)), False),
                    # docs/adr/0437: the field shown again, read-only.
                    "mirror": (true_, False),
                    # docs/adr/0443 §2: kept out of the recorder's examples.
                    "redact": (true_, False),
                },
                "note": {"id": (self.text, True), "text": (self.text, True)},
                "related": {
                    "id": (self.text, True),
                    "label": (self.text, False),
                    "layer": (self.text, True),
                    "field": (self.text, True),
                    "visibleWhen": (self.text, False),
                    # docs/adr/0425: a table of the other layer's fields; a list is not written.
                    "view": (self.enum(("table", "cards", "chart")), False),
                    "columns": (self.array(self.text), False),
                    # docs/adr/0444 §1: the fewest and most related objects.
                    "min": (self.uint(32), False),
                    "max": (self.uint(32), False),
                    # docs/adr/0762 §1: what the item lets do with the children.
                    "actions": (self.array(self.enum(("create", "update", "delete", "link", "unlink", "view",
                                                      "show"))), False),
                },
                # docs/adr/0407 §1: the record's photos and documents.
                "attachments": {
                    "id": (self.text, True),
                    "label": (self.text, False),
                    "accept": (self.enum(("any", "photo", "document")), False),
                    "min": (self.uint(32), False),
                    "max": (self.uint(32), False),
                    "visibleWhen": (self.text, False),
                },
                # docs/adr/0433: the record's place.
                "location": {
                    "id": (self.text, True),
                    "label": (self.text, False),
                    "visibleWhen": (self.text, False),
                },
                # docs/adr/0441 §2, §6: a divider and an action opening a registered processing tool.
                "divider": {
                    "id": (self.text, True),
                    "label": (self.text, False),
                    "visibleWhen": (self.text, False),
                },
                "action": {
                    "id": (self.text, True),
                    "label": (self.text, True),
                    # docs/adr/0442 §5, §6: its kind, its target and where a tool runs.
                    "kind": (self.enum(("recompute", "step", "show")), False),
                    "tool": (self.text, False),
                    "step": (self.text, False),
                    "runs": (self.enum(("here", "background")), False),
                    # docs/adr/8057 §12: the extension an extension tool was chosen with.
                    "pin": (self.fields({
                        "extension": (self.text, True),
                        "version": (self.text, True),
                        "digest": (self.text, True),
                    }), False),
                    "visibleWhen": (self.text, False),
                },
            }
            kind = x.get("type")
            if kind not in shapes:
                self.path.append("type")
                self.fail("bad_value", f"“{kind}” bilinmiyor ({', '.join(shapes)})")
            return {"type": kind, **self.fields({"type": (self.text, True), **shapes[kind]})(x)}

        def items(x):
            return self.array(item)(x)

        # docs/adr/0420: the designer's scenarios.
        strings = self.attrs
        expect = self.fields({"attrs": (strings, False), "shown": (self.array(self.text), False),
                              "required": (self.array(self.text), False), "readOnly": (self.array(self.text), False),
                              "issues": (self.array(self.text), False)})
        scenario = self.fields({"name": (self.text, True), "values": (strings, False), "new": (true_, False),
                                "expect": (expect, True)})
        # docs/adr/0428: the records' workflow; its fit to the layer's fields is the preflight's.
        step = self.fields({"label": (self.text, True), "from": (nonempty(self.array(self.text)), False),
                            "to": (self.text, True), "valid": (true_, False), "reason": (self.text, False)})
        workflow = self.fields({"field": (self.text, True), "initial": (self.text, True),
                                "locked": (nonempty(self.array(self.text)), False), "steps": (nonempty(self.array(step)), True),
                                # docs/adr/0429: the field each step appends its line to.
                                "log": (self.text, False),
                                # docs/adr/0432: the states a record may be kept incomplete in.
                                "drafts": (nonempty(self.array(self.text)), False),
                                # docs/adr/0442 §4: the field the steps' notes are written to.
                                "notes": (self.text, False)})
        words = self.fields({"label": (self.text, False), "help": (self.text, False), "placeholder": (self.text, False),
                             "choices": (lambda v: nonempty(self.keyed(self.text))(v), False)})
        translation = self.fields({"name": (self.text, False),
                                   "items": (lambda v: nonempty(self.keyed(words))(v), False)})
        body = self.fields({"revision": (self.uint(32), True), "items": (items, True), "clearHidden": (true_, False),
                            "steps": (true_, False),
                            "tests": (nonempty(self.array(scenario)), False), "workflow": (workflow, False),
                            # docs/adr/0443 §5: the form's words in other languages, by tag.
                            "translations": (lambda v: nonempty(self.keyed(translation))(v), False)})
        release = self.fields(
            {"version": (self.uint(32), True), "digest": (self.text, True), "body": (body, True), "note": (self.text, False),
             # docs/adr/0444 §2: the bound fields' digest at publishing.
             "fields": (self.text, False)}
        )
        form = self.fields(
            {
                "id": (self.text, True),
                "name": (self.text, True),
                "layer": (self.text, True),
                "draft": (body, True),
                "releases": (nonempty(self.array(release)), False),
                # docs/adr/0445 §1: withdrawn; written only as true.
                "withdrawn": (true_, False),
                "enforce": (true_, False),
                # docs/adr/0441 §5: the reviewers' comments.
                "comments": (nonempty(self.array(self.fields({
                    "id": (self.uint(32), True), "item": (self.text, False), "author": (self.text, False),
                    "at": (self.text, False), "text": (self.text, True), "resolved": (true_, False)}))), False),
            }
        )
        all_ = nonempty(self.array(form))(v)
        problem = forms_problem(all_)
        if problem:
            self.fail("bad_value", problem)
        return all_

    def domains_(self, v):
        """Schema 60 (docs/adr/0430): the project's value lists, each its id, name, kind and its values or bounds;
        the list checked whole (`domains_problem`)."""
        choice = self.fields({"code": (self.text, True), "label": (self.text, True), "retired": (self.bool, False),
                              "description": (self.text, False), "from": (self.text, False),
                              "until": (self.text, False)})
        domain = self.fields({
            "id": (self.text, True),
            "name": (self.text, True),
            "description": (self.text, False),
            "kind": (self.enum(FIELD_KINDS + ("datetime", "time")), True),
            "values": (self.array(choice), False),
            "min": (self.text, False),
            "max": (self.text, False),
            "minExclusive": (self.bool, False),
            "maxExclusive": (self.bool, False),
            "unit": (self.text, False),
        })
        lst = self.array(domain)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz")
        if any(c.get("retired") is False for d in lst for c in d.get("values", [])):
            self.fail("bad_value", "retired yalnız true yazılır")
        problem = domains_problem(lst)
        if problem:
            self.fail("bad_value", problem)
        return lst

    def join_views_(self, v):
        """Schema 89 (docs/adr/0527): the project's join views; `keep` written only when not `all`, `fields` only when
        some."""
        def keep(x):
            if x != "matched":
                self.fail("bad_value", f"“{x}” bilinmiyor (matched; all yazılmaz)")
            return x

        def fields(x):
            lst = self.array(self.text)(x)
            if not lst:
                self.fail("bad_value", "boş alan listesi yazılmaz")
            return lst

        def how(x):
            if x not in ("count", "sum", "min", "max", "mean"):
                self.fail("bad_value", f"“{x}” bilinmiyor (count, sum, min, max, mean)")
            return x

        def aggregates(x):
            lst = self.array(self.fields({"name": (self.text, True), "how": (how, True),
                                          "field": (self.text, False)}))(x)
            if not lst:
                self.fail("bad_value", "boş toplama listesi yazılmaz")
            return lst

        # Schema 105 (docs/adr/0632 §4): a source's table and the summing columns; before it unknown fields.
        extra = {"source": (self.fields({"path": (self.text, True), "table": (self.text, True)}), False),
                 "aggregates": (aggregates, False)} if self.join_sources else {}
        view = self.fields({
            "id": (self.text, True),
            "name": (self.text, True),
            "layer": (self.text, True),
            "key": (self.text, True),
            "with": (self.text, True),
            "withKey": (self.text, True),
            "keep": (keep, False),
            "fields": (fields, False),
            **extra,
        })
        lst = self.array(view)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz")
        problem = join_views_problem(lst)
        if problem:
            self.fail("bad_value", problem)
        return lst

    def linear_events_(self, v):
        """Schema 97 (docs/adr/0569): the project's links of event layers to their routes; `side` written only when
        `left`, `tolerance` only when given."""
        def kind(x):
            if x not in ("point", "line"):
                self.fail("bad_value", f"“{x}” bilinmiyor (point, line)")
            return x

        def side(x):
            if x != "left":
                self.fail("bad_value", f"“{x}” bilinmiyor (left; right yazılmaz)")
            return x

        link = self.fields({
            "id": (self.text, True),
            "name": (self.text, True),
            "events": (self.text, True),
            "kind": (kind, True),
            "routes": (self.array(self.text), True),
            "routeField": (self.text, True),
            "eventRoute": (self.text, True),
            "measure": (self.text, False),
            "from": (self.text, False),
            "to": (self.text, False),
            "offset": (self.text, False),
            "side": (side, False),
            "tolerance": (self.float, False),
        })
        lst = self.array(link)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz")
        problem = event_links_problem(lst)
        if problem:
            self.fail("bad_value", problem)
        return lst

    def profile_files_(self, v):
        """Schema 132 (docs/adr/0735): the profiles and mappings a project carries: each its kind, a name of small
        letters, digits and `-` (1–64), a text not blank and at most 4 MiB in UTF-8; at most 256, in order of their names
        (a profile before a mapping of the same name), none twice. The text's document is the profile commands' to read,
        not the file format's."""
        def kind(x):
            if x not in ("profile", "mapping"):
                self.fail("bad_value", f"“{x}” bilinmiyor (profile, mapping)")
            return x

        entry = self.fields({"kind": (kind, True), "name": (self.text, True), "text": (self.text, True)})
        lst = self.array(entry)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz; profil yoksa alan hiç yazılmaz")
        if len(lst) > MAX_PROJECT_PROFILE_FILES:
            self.fail("bad_value", f"{len(lst)} profil ve eşleme; en çok {MAX_PROJECT_PROFILE_FILES} olur")
        for f in lst:
            if not PROFILE_NAME.fullmatch(f["name"]):
                self.fail("bad_value", f"“{f['name']}” bir profil ya da eşleme adı olamaz: küçük harf, rakam ve tire, en çok 64")
            if all(c in WHITE_SPACE for c in f["text"]):
                self.fail("bad_value", f"“{f['name']}” boş metinle yazılmaz")
            size = len(f["text"].encode("utf-8"))
            if size > MAX_PROFILE_TEXT_BYTES:
                self.fail("bad_value", f"“{f['name']}” {size} bayt; en çok {MAX_PROFILE_TEXT_BYTES} bayt olur")
        order = {"profile": 0, "mapping": 1}
        keys = [(f["name"].encode("utf-8"), order[f["kind"]]) for f in lst]
        for a, b in zip(keys, keys[1:]):
            if a == b:
                self.fail("bad_value", "aynı profil ya da eşleme iki kez yazılmış")
            if a > b:
                self.fail("bad_value", "profiller ve eşlemeler adlarının sırasıyla yazılır (aynı adda önce profil)")
        return lst

    def tool_layers_(self, v):
        """Schema 255 (usage review UR-003): the layer each annotation tool draws on, never empty: each a tool
        (dimension, text, hatch, each at most once) and a layer id that is not blank."""
        item = self.fields({"tool": (self.text, True), "layer": (self.text, True)})
        lst = self.array(item)(v)
        if not lst:
            self.fail("bad_value", "boş araç katmanları yazılmaz")
        seen = set()
        for t in lst:
            if t["tool"] not in ("dimension", "text", "hatch"):
                self.fail("bad_value", f"bilinmeyen araç: {t['tool']}")
            if not t["layer"].strip():
                self.fail("bad_value", "araç katmanının katmanı boş")
            if t["tool"] in seen:
                self.fail("bad_value", "bir aracın katmanı iki kez yazılmış")
            seen.add(t["tool"])
        return lst

    def pens_(self, v):
        """The extension `kentos.pens` (ADR 9369): the project's named pens, never empty, at most 64: each a name (1 to 64
        characters, no white space around, unique whatever the case, Turkish I as Turkish) and a weight on paper (a
        float64 from 0 to 100 mm, no other pen's)."""
        item = self.fields({"name": (self.text, True), "weight": (self.float, True)})
        lst = self.array(item)(v)
        if not lst:
            self.fail("bad_value", "boş kalem kalınlıkları yazılmaz")
        if len(lst) > 64:
            self.fail("bad_value", f"{len(lst)} kalem var; bir proje en çok 64 kalem tanımlar")
        names, weights = set(), set()
        for p in lst:
            name, weight = p["name"], p["weight"]
            if not name.strip() or name.strip() != name or len(name) > 64:
                self.fail("bad_value", "kalemin adı boş, uzun ya da başında/sonunda boşluk var")
            if not (math.isfinite(weight) and 0.0 <= weight <= 100.0):
                self.fail("bad_value", f"“{name}” kaleminin kalınlığı 0 ile 100 mm arasında değil")
            if name_key(name) in names:
                self.fail("bad_value", f"“{name}” adı iki kalemde var")
            if weight in weights:
                self.fail("bad_value", f"“{name}” kalemi başka bir kalemle aynı kalınlıkta")
            names.add(name_key(name))
            weights.add(weight)
        return lst

    def monitoring_reviews_(self, v):
        """Schema 253 (docs/adr/5220): the reviews the project keeps of its monitoring jobs, never empty, at most 1000:
        each a name (a short label of at most 120 characters, unique); the job (its layers, the names' attribute and the
        control marks short labels, its days Gregorian days YYYY-MM-DD, at most 1000 earlier epochs, the limits finite
        and not below nought, the confidence between 0 and 1, the thresholds' limits above nought with a source of at
        most 500 characters); the digest (64 lowercase hex); the marks (at most 100 000, names unique short labels, the
        movement and the speed finite and not below nought, the height movement finite, the limits beyond only with a
        state and of the four kinds); the reviewer (role, title and name short labels, a day, phrase, signature, a note
        of at most 500 characters)."""
        def label_ok(t):
            return t != "" and t.strip() == t and len(t) <= 120 and not any(unicodedata.category(c) == "Cc" for c in t)

        def text_ok(t):
            return (t != "" and t.strip() == t and len(t) <= 500
                    and not any(unicodedata.category(c) == "Cc" and c != "\n" for c in t))

        def day_ok(t):
            if len(t) != 10 or t[4] != "-" or t[7] != "-" or not (t[:4] + t[5:7] + t[8:]).isdigit() or not t.isascii():
                return False
            y, m, d = int(t[:4]), int(t[5:7]), int(t[8:])
            leap = (y % 4 == 0 and y % 100 != 0) or y % 400 == 0
            days = {1: 31, 2: 29 if leap else 28, 3: 31, 4: 30, 5: 31, 6: 30, 7: 31, 8: 31, 9: 30, 10: 31, 11: 30, 12: 31}
            return m in days and 1 <= d <= days[m]

        limits = ("horizontal", "vertical", "horizontalRate", "verticalRate")
        level = self.fields({k: (self.float, False) for k in limits})
        thresholds = self.fields({"warning": (level, True), "alarm": (level, True), "source": (self.text, True)})
        epoch = self.fields({"layer": (self.text, True), "date": (self.text, False)})
        job = self.fields({"measured": (self.text, True), "design": (self.text, True), "epochs": (self.array(epoch), False),
                           "date": (self.text, False), "field": (self.text, False),
                           "control": (self.array(self.text), False), "horizontal": (self.float, False),
                           "vertical": (self.float, False), "confidence": (self.float, False),
                           "thresholds": (thresholds, False)})
        states = ("normal", "warning", "alarm")
        mark = self.fields({"name": (self.text, True), "horizontal": (self.float, True), "vertical": (self.float, False),
                            "speed": (self.float, False), "state": (self.enum(states), False),
                            "exceeded": (self.array(self.text), False)})
        reviewer = self.fields({"role": (self.enum(("responsible", "control", "staff", "approver")), True),
                                "title": (self.text, True), "name": (self.text, True), "date": (self.text, True),
                                "phrase": (self.enum(("checked", "seen")), True),
                                "signature": (self.enum(("wet", "electronic")), True), "note": (self.text, False)})
        review = self.fields({"name": (self.text, True), "job": (job, True), "digest": (self.text, True),
                              "marks": (self.array(mark), True), "reviewer": (reviewer, True)})
        out = self.array(review)(v)
        if not out:
            self.fail("bad_value", "boş izleme incelemeleri yazılmaz")
        if len(out) > 1000:
            self.fail("bad_value", "en çok 1000 izleme incelemesi olur")
        names = set()
        for r in out:
            if not label_ok(r["name"]) or r["name"] in names:
                self.fail("bad_value", f"“{r['name']}” izleme incelemesinin adı geçersiz ya da iki kez")
            names.add(r["name"])
            j = r["job"]
            not_below = all(math.isfinite(j[k]) and j[k] >= 0 for k in ("horizontal", "vertical") if k in j)
            levels_ok = "thresholds" not in j or (
                all(math.isfinite(lv[k]) and lv[k] > 0 for lv in (j["thresholds"]["warning"], j["thresholds"]["alarm"])
                    for k in limits if k in lv) and text_ok(j["thresholds"]["source"]))
            if (not label_ok(j["measured"]) or not label_ok(j["design"]) or len(j.get("epochs", [])) > 1000
                    or not all(label_ok(e["layer"]) and ("date" not in e or day_ok(e["date"])) for e in j.get("epochs", []))
                    or ("date" in j and not day_ok(j["date"])) or ("field" in j and not label_ok(j["field"]))
                    or not all(label_ok(c) for c in j.get("control", [])) or not not_below
                    or ("confidence" in j and not (math.isfinite(j["confidence"]) and 0 < j["confidence"] < 1))
                    or not levels_ok):
                self.fail("bad_value", f"“{r['name']}” izleme incelemesinin işi geçersiz")
            if len(r["digest"]) != 64 or any(c not in "0123456789abcdef" for c in r["digest"]):
                self.fail("bad_value", "izleme incelemesinin özeti 64 küçük onaltılık hane olmalı")
            if len(r["marks"]) > 100_000:
                self.fail("bad_value", "izleme incelemesi en çok 100 000 nokta tutar")
            seen = set()
            for m in r["marks"]:
                fine = lambda x: math.isfinite(x) and x >= 0  # noqa: E731
                if (not label_ok(m["name"]) or m["name"] in seen or not fine(m["horizontal"])
                        or ("vertical" in m and not math.isfinite(m["vertical"])) or ("speed" in m and not fine(m["speed"]))
                        or ("state" not in m and m.get("exceeded")) or any(k not in limits for k in m.get("exceeded", []))):
                    self.fail("bad_value", f"izleme incelemesinin “{m['name']}” noktası geçersiz")
                seen.add(m["name"])
            w = r["reviewer"]
            if (not label_ok(w["title"]) or not label_ok(w["name"]) or not day_ok(w["date"])
                    or ("note" in w and not text_ok(w["note"]))):
                self.fail("bad_value", "izleme incelemesinin inceleyeni geçersiz")
        return out

    def kept_adjustments_(self, v):
        """Schema 252 (docs/adr/5200): the adjustments the project keeps, never empty: each a name (a short label of at most
        120 characters, unique), a kind (horizontal, height), the revision it was made on (a whole number's text), its
        points (at most 100 000; a name unique in it; a horizontal one's place and no height, a height one's height and no
        place; σ finite and not below nought), f, and m0 (finite, not below nought) and the test only with f above
        nought."""
        def label_ok(t):
            return t != "" and t.strip() == t and len(t) <= 120 and not any(unicodedata.category(c) == "Cc" for c in t)

        place = self.fields({"x": (self.float, True), "y": (self.float, True)})
        point = self.fields({"name": (self.text, True), "at": (place, False), "h": (self.float, False),
                             "sigma": (self.float, True)})
        record = self.fields({"name": (self.text, True), "kind": (self.enum(("horizontal", "height")), True),
                              "revision": (self.text, True), "points": (self.array(point), True),
                              "f": (self.uint(32), True), "m0": (self.float, False), "passed": (self.bool, False)})
        out = self.array(record)(v)
        if not out:
            self.fail("bad_value", "boş dengeleme kayıtları yazılmaz")
        if len(out) > 1000:
            self.fail("bad_value", "en çok 1000 dengeleme kaydı olur")
        names = set()
        for r in out:
            if not label_ok(r["name"]) or r["name"] in names:
                self.fail("bad_value", f"“{r['name']}” dengeleme kaydının adı geçersiz ya da iki kez")
            names.add(r["name"])
            if not r["revision"].isdigit() or not r["revision"].isascii():
                self.fail("bad_value", "dengeleme kaydının sürümü tamsayı yazısı olmalı")
            if len(r["points"]) > 100_000:
                self.fail("bad_value", "dengeleme kaydı en çok 100 000 nokta tutar")
            seen = set()
            for p in r["points"]:
                horizontal = r["kind"] == "horizontal"
                placed = ("at" in p and "h" not in p) if horizontal else ("h" in p and "at" not in p)
                if (not label_ok(p["name"]) or p["name"] in seen or not placed or not math.isfinite(p["sigma"])
                        or p["sigma"] < 0 or (horizontal and not all(math.isfinite(c) for c in p["at"].values()))
                        or (not horizontal and not math.isfinite(p["h"]))):
                    self.fail("bad_value", f"dengeleme kaydının “{p['name']}” noktası geçersiz")
                seen.add(p["name"])
            if ("m0" in r and not (math.isfinite(r["m0"]) and r["m0"] >= 0)) or (
                    r["f"] == 0 and ("m0" in r or "passed" in r)):
                self.fail("bad_value", "dengeleme kaydının m0'ı ya da testi geçersiz")
        return out

    def zoning_plan_(self, v):
        """Schema 250 (docs/adr/5040): a zoning plan's data, never empty: symbol choices (level, use and symbol, each a
        short label of at most 200 characters; a level and use once; at most 1000) and plan change drafts (at most 100;
        an id of at most 64 characters, once; a plan id (200); the revision a run of digits; a reason of at most 4000
        characters; 1–10000 changes, each a decision area's lowercase UUID, one of the nine fields a draft changes,
        a value before (empty or a short label) and after (a short label) that differ, an area's field once)."""
        def label_ok(t, most):
            return t != "" and t.strip() == t and len(t) <= most and not any(unicodedata.category(c) == "Cc" for c in t)

        fields_ = ("Kullanim", "Nizam", "TAKS", "KAKS", "KatAdedi", "Hmax", "OnCekme", "YanCekme", "ArkaCekme")
        pick = self.fields({"level": (self.text, True), "use": (self.text, True), "symbol": (self.text, True)})
        change = self.fields({"area": (self.text, True), "field": (self.text, True), "before": (self.text, False),
                              "after": (self.text, True)})
        draft = self.fields({"id": (self.text, True), "plan": (self.text, True), "revision": (self.text, True),
                             "reason": (self.text, True), "changes": (self.array(change), True)})
        data = self.fields({"symbols": (self.array(pick), False), "drafts": (self.array(draft), False)})(v)
        symbols, drafts = data.get("symbols", []), data.get("drafts", [])
        if not (symbols or drafts):
            self.fail("bad_value", "boş imar planı verisi yazılmaz")
        if len(symbols) > 1000 or len(drafts) > 100:
            self.fail("bad_value", "imar planı verisi sınırlarını aşıyor")
        seen = set()
        for s in symbols:
            if not all(label_ok(s[k], 200) for k in ("level", "use", "symbol")):
                self.fail("bad_value", "sembol seçiminin kademesi, kullanımı ya da sembolü geçersiz")
            if (s["level"], s["use"]) in seen:
                self.fail("bad_value", "aynı kademe ve kullanımın sembolü iki kez yazılmış")
            seen.add((s["level"], s["use"]))
        ids = set()
        for d in drafts:
            if not label_ok(d["id"], 64) or d["id"] in ids:
                self.fail("bad_value", "taslağın kimliği geçersiz ya da yinelenmiş")
            ids.add(d["id"])
            if not label_ok(d["plan"], 200) or re.fullmatch(r"[0-9]+", d["revision"]) is None:
                self.fail("bad_value", "taslağın planı ya da sürümü geçersiz")
            if not (d["reason"] != "" and d["reason"].strip() == d["reason"] and len(d["reason"]) <= 4000):
                self.fail("bad_value", "taslağın gerekçesi boş ya da geçersiz")
            if not 1 <= len(d["changes"]) <= 10_000:
                self.fail("bad_value", "taslakta 1–10000 değişiklik olur")
            pairs = set()
            for c in d["changes"]:
                before = c.get("before", "")
                if re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", c["area"]) is None:
                    self.fail("bad_value", "değişikliğin karar alanı bir UUID değil")
                if c["field"] not in fields_:
                    self.fail("bad_value", f"taslak “{c['field']}” alanını değiştirmez")
                if (c["area"], c["field"]) in pairs:
                    self.fail("bad_value", "aynı karar alanının aynı alanı iki kez değişiyor")
                pairs.add((c["area"], c["field"]))
                if not ((before == "" or label_ok(before, 200)) and label_ok(c["after"], 200)) or before == c["after"]:
                    self.fail("bad_value", "değişikliğin değerleri geçersiz ya da aynı")
        return v

    def parcel_register_(self, v):
        """Schema 216 (docs/adr/4220): the parcel register, never empty: documents (number 1 or more, unique; a name,
        unique, a short label of at most 120 characters; kind (120) and date (64) short labels; a note of at most 4000
        characters), boundaries (number unique; two places, the lesser by east then north first, not one place; a finite
        bulge; made by a document and closed by a later one) and parcels (number unique; İl, İlçe, Mahalle short labels
        or none, Ada and Parsel short labels; made by a document and closed by a later one; a stated area that is a
        plain decimal; an area (lowercase UUID) while current and none once closed; rings of three boundaries or more,
        parts 0, 1, 2 … in order, each opening with its outline, the holes after it, each boundary ending where the next
        starts). The current parcels hold different areas and identities and use current boundaries only; every boundary
        is some parcel's, a current one a current parcel's."""
        def text_ok(t):
            return (t != "" and t.strip() == t and len(t) <= 4000
                    and not any(unicodedata.category(c) == "Cc" and c not in "\n\t" for c in t))

        def label_ok(t, most):
            return t != "" and t.strip() == t and len(t) <= most and not any(unicodedata.category(c) == "Cc" for c in t)

        def maybe(t, most):
            return t == "" or label_ok(t, most)

        def decimal_ok(t):
            return re.fullmatch(r"[0-9]+([.,][0-9]+)?", t) is not None and len(t) <= 64

        def uuid_ok(t):
            return re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", t) is not None

        def signed(x):
            if type(x) is not int:
                self.fail("wrong_type", "tam sayı olmalı")
            if not -(1 << 31) <= x < (1 << 31):
                self.fail("bad_value", f"{x} aralık dışında")
            return x

        place = self.fields({"x": (self.float, True), "y": (self.float, True)})
        # Schema 249 (docs/adr/5020): a document's approval, the stated lengths, the drafts.
        drafts_ok = self.parcel_drafts
        approval = self.fields({"reference": (self.text, True), "date": (self.text, False), "by": (self.text, False)})
        document = self.fields({"number": (self.uint(32), True), "name": (self.text, True), "kind": (self.text, False),
                                "date": (self.text, False), "note": (self.text, False),
                                **({"approval": (approval, False)} if drafts_ok else {})})
        boundary = self.fields({"number": (self.uint(32), True), "from": (place, True), "to": (place, True),
                                "bulge": (self.float, False), "createdBy": (self.uint(32), True),
                                "closedBy": (self.uint(32), False)})
        ring = self.fields({"part": (self.uint(32), False), "hole": (self.bool, False),
                            "edges": (self.array(signed), True)})
        parcel = self.fields({"number": (self.uint(32), True), "il": (self.text, False), "ilce": (self.text, False),
                              "mahalle": (self.text, False), "ada": (self.text, True), "parsel": (self.text, True),
                              "createdBy": (self.uint(32), True), "closedBy": (self.uint(32), False),
                              "statedArea": (self.text, False), "uid": (self.text, False),
                              "rings": (self.array(ring), True)})
        stated = self.fields({"boundary": (self.uint(32), True), "document": (self.uint(32), True),
                              "length": (self.text, True)})
        edge_length = self.fields({"ring": (self.uint(32), False), "edge": (self.uint(32), True),
                                   "length": (self.text, True)})
        draft_ring = self.fields({"part": (self.uint(32), False), "hole": (self.bool, False),
                                  "pts": (self.array(place), True), "bulges": (self.array(self.float), False)})
        draft_parcel = self.fields({"uid": (self.text, True), "il": (self.text, False), "ilce": (self.text, False),
                                    "mahalle": (self.text, False), "ada": (self.text, True), "parsel": (self.text, True),
                                    "statedArea": (self.text, False), "rings": (self.array(draft_ring), True),
                                    "lengths": (self.array(edge_length), False)})
        draft = self.fields({"number": (self.uint(32), True), "name": (self.text, True), "kind": (self.text, False),
                             "date": (self.text, False), "note": (self.text, False),
                             "create": (self.array(draft_parcel), False), "close": (self.array(self.uint(32)), False)})
        reg = self.fields({"documents": (self.array(document), True), "boundaries": (self.array(boundary), True),
                           "parcels": (self.array(parcel), True),
                           **({"lengths": (self.array(stated), False), "drafts": (self.array(draft), False)}
                              if drafts_ok else {})})(v)
        docs, bounds, parcels = reg["documents"], reg["boundaries"], reg["parcels"]
        if not (docs or bounds or parcels or reg.get("drafts")):
            self.fail("bad_value", "boş parsel kayıtları yazılmaz")
        if len(docs) > 10_000 or len(parcels) > 100_000 or len(bounds) > 1_000_000:
            self.fail("bad_value", "parsel kayıtları sınırlarını aşıyor")
        numbers, names = set(), set()
        for d in docs:
            if d["number"] == 0 or d["number"] in numbers:
                self.fail("bad_value", f"{d['number']}. parsel belgesinin numarası sıfır ya da yinelenmiş")
            numbers.add(d["number"])
            if not (label_ok(d["name"], 120) and maybe(d.get("kind", ""), 120) and maybe(d.get("date", ""), 64)
                    and (d.get("note", "") == "" or text_ok(d["note"]))):
                self.fail("bad_value", f"{d['number']}. parsel belgesinin alanları geçersiz")
            if d["name"] in names:
                self.fail("bad_value", f"“{d['name']}” adlı parsel belgesi iki kez yazılmış")
            names.add(d["name"])
            a = d.get("approval")
            if a is not None and not (label_ok(a["reference"], 64) and maybe(a.get("date", ""), 64)
                                      and maybe(a.get("by", ""), 120)):
                self.fail("bad_value", f"{d['number']}. parsel belgesinin onayı geçersiz")

        def lived(x):
            made, closed = x["createdBy"], x.get("closedBy")
            return made in numbers and (closed is None or (closed in numbers and closed > made))

        by = {}
        for b in bounds:
            n = b["number"]
            if n == 0 or n in by:
                self.fail("bad_value", f"{n}. sınırın numarası sıfır ya da yinelenmiş")
            by[n] = b
            a, z = (b["from"]["x"], b["from"]["y"]), (b["to"]["x"], b["to"]["y"])
            if not all(math.isfinite(c) for c in a + z) or a == z or not math.isfinite(b.get("bulge", 0.0)):
                self.fail("bad_value", f"{n}. sınırın uçları ya da yayı geçersiz")
            if a > z:
                self.fail("bad_value", f"{n}. sınırın başı küçük uç değil")
            if not lived(b):
                self.fail("bad_value", f"{n}. sınırın belgeleri geçersiz")
        seen, areas, keys, used, used_now = set(), set(), set(), set(), set()
        for p in parcels:
            n = p["number"]
            if n == 0 or n in seen:
                self.fail("bad_value", f"{n}. parsel kaydının numarası sıfır ya da yinelenmiş")
            seen.add(n)
            if not (label_ok(p["ada"], 120) and label_ok(p["parsel"], 120)
                    and all(maybe(p.get(k, ""), 120) for k in ("il", "ilce", "mahalle"))):
                self.fail("bad_value", f"{n}. parsel kaydının kimliği geçersiz")
            if not lived(p):
                self.fail("bad_value", f"{n}. parsel kaydının belgeleri geçersiz")
            if p.get("statedArea", "") != "" and not decimal_ok(p["statedArea"]):
                self.fail("bad_value", f"{n}. parsel kaydının belgedeki alanı düz bir ondalık değil")
            current = "closedBy" not in p
            if current != ("uid" in p) or (current and not uuid_ok(p["uid"])):
                self.fail("bad_value", f"{n}. parsel kaydının alanı geçersiz")
            if current:
                if p["uid"] in areas:
                    self.fail("bad_value", f"“{p['uid']}” alanı iki güncel parsel kaydını çiziyor")
                areas.add(p["uid"])
                key = "/".join(p.get(k, "") for k in ("il", "ilce", "mahalle", "ada", "parsel"))
                if key in keys:
                    self.fail("bad_value", f"{key} kimlikli iki güncel parsel kaydı var")
                keys.add(key)
            rings = p["rings"]
            if not rings:
                self.fail("bad_value", f"{n}. parsel kaydının halkası yok")
            part = 0
            for i, r in enumerate(rings):
                rp, hole = r.get("part", 0), r.get("hole", False)
                opens = rp == 0 if i == 0 else rp == part + 1
                goes_on = i > 0 and rp == part
                if not ((opens and not hole) or (goes_on and hole)):
                    self.fail("bad_value", f"{n}. parsel kaydının parçaları sırasız")
                part = rp
                edges = r["edges"]
                if len(edges) < 3 or any(e == 0 or abs(e) not in by for e in edges):
                    self.fail("bad_value", f"{n}. parsel kaydının halkası geçersiz bir sınır taşıyor")
                starts = [by[abs(e)]["from"] if e > 0 else by[abs(e)]["to"] for e in edges]
                ends = [by[abs(e)]["to"] if e > 0 else by[abs(e)]["from"] for e in edges]
                if any(ends[k] != starts[(k + 1) % len(edges)] for k in range(len(edges))):
                    self.fail("bad_value", f"{n}. parsel kaydının halkası uç uca değmiyor")
                for e in edges:
                    used.add(abs(e))
                    if current:
                        if "closedBy" in by[abs(e)]:
                            self.fail("bad_value", f"{n}. güncel parsel kaydı kapanmış bir sınırı kullanıyor")
                        used_now.add(abs(e))
        for b in bounds:
            if b["number"] not in used or ("closedBy" not in b and b["number"] not in used_now):
                self.fail("bad_value", f"{b['number']}. sınırı hiçbir parsel kullanmıyor")
        # Schema 249 (docs/adr/5020): each stated length a boundary's, of a document not before it, a plain decimal above
        # 0, once per boundary and document; drafts numbered apart, named apart from the documents and each other, each
        # making or closing something, closing recorded parcels once, its parcels' areas once, identities, rings of three
        # vertices or more (finite, no two in one place, a bulge per edge or none, parts in order) and lengths on their
        # edges once.
        def length_ok(t):
            return decimal_ok(t) and any(c in "123456789" for c in t)

        lengths = reg.get("lengths", [])
        if len(lengths) > 1_000_000:
            self.fail("bad_value", "parsel kayıtları sınırlarını aşıyor")
        pairs = set()
        for x in lengths:
            b = by.get(x["boundary"])
            if b is None or x["document"] not in numbers or x["document"] < b["createdBy"]:
                self.fail("bad_value", f"{x['boundary']}. sınırın ölçüsü geçersiz")
            if not length_ok(x["length"]) or (x["boundary"], x["document"]) in pairs:
                self.fail("bad_value", f"{x['boundary']}. sınırın ölçüsü geçersiz")
            pairs.add((x["boundary"], x["document"]))
        drafts = reg.get("drafts", [])
        if len(docs) + len(drafts) > 10_000:
            self.fail("bad_value", "parsel kayıtları sınırlarını aşıyor")
        draft_numbers = set()
        for d in drafts:
            if d["number"] == 0 or d["number"] in draft_numbers:
                self.fail("bad_value", f"{d['number']}. belge taslağının numarası sıfır ya da yinelenmiş")
            draft_numbers.add(d["number"])
            if not (label_ok(d["name"], 120) and maybe(d.get("kind", ""), 120) and maybe(d.get("date", ""), 64)
                    and (d.get("note", "") == "" or text_ok(d["note"]))) or d["name"] in names:
                self.fail("bad_value", f"{d['number']}. belge taslağının alanları geçersiz")
            names.add(d["name"])
            create, close = d.get("create", []), d.get("close", [])
            if not create and not close:
                self.fail("bad_value", f"{d['number']}. belge taslağı boş")
            if len(set(close)) != len(close) or any(c not in seen for c in close):
                self.fail("bad_value", f"{d['number']}. belge taslağının kapatacakları geçersiz")
            uids = set()
            for q in create:
                if not uuid_ok(q["uid"]) or q["uid"] in uids:
                    self.fail("bad_value", f"{d['number']}. belge taslağının alanı geçersiz")
                uids.add(q["uid"])
                if not (label_ok(q["ada"], 120) and label_ok(q["parsel"], 120)
                        and all(maybe(q.get(k, ""), 120) for k in ("il", "ilce", "mahalle"))):
                    self.fail("bad_value", f"{d['number']}. belge taslağının kimliği geçersiz")
                if q.get("statedArea", "") != "" and not decimal_ok(q["statedArea"]):
                    self.fail("bad_value", f"{d['number']}. belge taslağının alanı düz ondalık değil")
                rings = q["rings"]
                if not rings:
                    self.fail("bad_value", f"{d['number']}. belge taslağının halkası yok")
                part = 0
                for i, r in enumerate(rings):
                    rp, hole = r.get("part", 0), r.get("hole", False)
                    opens = rp == 0 if i == 0 else rp == part + 1
                    if not ((opens and not hole) or (i > 0 and rp == part and hole)):
                        self.fail("bad_value", f"{d['number']}. belge taslağının parçaları sırasız")
                    part = rp
                    pts = [(t["x"], t["y"]) for t in r["pts"]]
                    bulges = r.get("bulges", [])
                    n = len(pts)
                    if (n < 3 or bulges and len(bulges) != n
                            or not all(math.isfinite(c) for t in pts for c in t)
                            or not all(math.isfinite(w) for w in bulges)
                            or any(pts[k] == pts[(k + 1) % n] for k in range(n))):
                        self.fail("bad_value", f"{d['number']}. belge taslağının halkası geçersiz")
                taken = set()
                for x in q.get("lengths", []):
                    ring = x.get("ring", 0)
                    if ring >= len(rings) or x["edge"] >= len(rings[ring]["pts"]) or (ring, x["edge"]) in taken:
                        self.fail("bad_value", f"{d['number']}. belge taslağının kenar ölçüsü geçersiz")
                    taken.add((ring, x["edge"]))
                    if not length_ok(x["length"]):
                        self.fail("bad_value", f"{d['number']}. belge taslağının kenar ölçüsü geçersiz")
        return reg

    def map_survey_(self, v):
        """Schema 194 (docs/adr/1340 §2, §5): a map project's GNSS archive, never empty, its empty lists unwritten: its
        campaigns (kp-N), sessions (os-N, of a campaign; a mark; times YYYY-MM-DDThh:mm:ss[.f]Z, the end not before the
        start; an antenna 0–100 m, slant with 0 < radius < height, a radius and an offset only when slant; a file with
        its SHA-256 (rinex, nmea or gpx); positions only from an NMEA or GPX file, at most 86 400), solutions (cz-N, of a
        session; latitude ±90, longitude ±180, an EPSG code, an epoch 1900–2100, the antenna applied 0–100 m, σ above 0,
        a covariance whose leading minors are above 0, positions from..to within the session's), accepted points (kn-N,
        a mark once, an object once, revisions 1, 2 … with the result last, its solutions of its mark) and uses (kb-N,
        objects once, points with a revision they had). Ids are unique across the lists."""
        def numbered(t, prefix):
            n = t[len(prefix):] if t.startswith(prefix) else ""
            return n != "" and n[0] != "0" and len(n) <= 9 and all(c in "0123456789" for c in n)

        def named(t, most=200):
            return 0 < len(t) <= most and t.strip() == t

        def when(t):
            m = re.fullmatch(r"(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.(\d{1,9}))?Z", t)
            if not m:
                return None
            y, mo, d, h, mi, s = (int(m.group(k)) for k in range(1, 7))
            leap = (y % 4 == 0 and y % 100 != 0) or y % 400 == 0
            days = [31, 29 if leap else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
            if not (1900 <= y <= 2100 and 1 <= mo <= 12 and 1 <= d <= days[mo - 1] and h <= 23 and mi <= 59 and s <= 60):
                return None
            return (y, mo, d, h, mi, s, (m.group(7) or "").rstrip("0"))

        def finite(x):
            return x == x and x not in (float("inf"), float("-inf"))

        def fail(words):
            self.fail("bad_value", words)

        number = self.float
        u32 = self.uint(32)
        texts = self.array(self.text)
        file_ = self.fields({"path": (self.text, True), "revision": (self.text, True),
                             "format": (self.enum(("rinex", "nmea", "gpx", "report", "gvx", "text")), True)})
        grid = self.fields({"name": (self.text, True), "sha256": (self.text, True)})
        campaign = self.fields({"id": (self.text, True), "name": (self.text, True), "work": (self.text, False),
                                "operator": (self.text, False), "epoch": (number, False), "velocity": (grid, False)})
        antenna = self.fields({"type": (self.text, False), "serial": (self.text, False), "height": (number, True),
                               "reference": (self.enum(("arp", "slant")), False), "radius": (number, False),
                               "offset": (number, False), "east": (number, False), "north": (number, False)})
        receiver = self.fields({"type": (self.text, True), "serial": (self.text, False), "firmware": (self.text, False)})
        facts = self.fields({"version": (self.text, True), "markerNumber": (self.text, False),
                             "interval": (number, False), "approximate": (self.array(number), False)})
        position = self.fields({"kind": (self.text, True), "name": (self.text, False), "lat": (number, True),
                                "lon": (number, True), "height": (number, False), "geoid": (number, False),
                                "ellipsoidal": (number, False), "time": (self.text, False), "fix": (self.text, False),
                                "satellites": (u32, False), "hdop": (number, False), "line": (u32, True)})
        session = self.fields({
            "id": (self.text, True), "campaign": (self.text, True), "mark": (self.text, True),
            "start": (self.text, False), "end": (self.text, False),
            "timeSystem": (self.enum(("gps", "utc", "glo", "gal", "bdt", "qzs", "irn")), False),
            "receiver": (receiver, False), "antenna": (antenna, False), "operator": (self.text, False),
            "file": (file_, False), "rinex": (facts, False), "observations": (self.array(position), False)})
        solution = self.fields({
            "id": (self.text, True), "session": (self.text, True),
            "kind": (self.enum(("receiver", "processed", "ppp")), True),
            "lat": (number, True), "lon": (number, True), "height": (number, True), "srid": (u32, True),
            "epoch": (number, False), "antennaApplied": (number, True), "fix": (self.text, False),
            "epochs": (u32, False), "satellites": (u32, False), "hdop": (number, False),
            "sigma": (self.array(number), False), "covariance": (self.array(number), False),
            "correction": (self.text, False), "age": (number, False), "report": (file_, False),
            "recipe": (self.text, False), "from": (u32, False), "to": (u32, False), "fixes": (texts, False),
            "excluded": (self.text, False), "adjust": (self.bool, False)})
        used = self.fields({"session": (self.text, True), "height": (number, True)})
        result = self.fields({
            "revision": (u32, True), "solutions": (texts, True),
            "method": (self.enum(("single", "mean", "weighted", "network")), True), "lat": (number, True),
            "lon": (number, True), "height": (number, True), "srid": (u32, True), "epoch": (number, False),
            "targetEpoch": (number, False), "antenna": (self.array(used), True), "sigma": (self.array(number), False),
            "x": (number, True), "y": (number, True), "z": (number, False),
            "chain": (self.enum(("complete", "limited")), True), "reasons": (texts, False),
            "adjustment": (self.text, False),
            **({"velocity": (self.fields({"enu": (self.array(number), True), "grid": (grid, True)}), False)}
               if self.gnss_sessions else {})})
        point = self.fields({"id": (self.text, True), "mark": (self.text, True), "uid": (self.text, True),
                             "result": (result, True), "history": (self.array(result), False)})
        revision = self.fields({"point": (self.text, True), "revision": (u32, True)})
        use = self.fields({"id": (self.text, True), "operation": (self.text, True), "uids": (texts, True),
                           "points": (self.array(revision), True)})
        baseline = self.fields({
            "id": (self.text, True), "campaign": (self.text, True), "from": (self.text, True), "to": (self.text, True),
            "d": (self.array(number), True), "covariance": (self.array(number), True), "start": (self.text, False),
            "end": (self.text, False),
            "solution": (self.enum(("postProcessed", "singleBaseRtk", "networkRtk")), False),
            "software": (self.text, False), "epochs": (u32, False), "satellites": (u32, False),
            "file": (file_, False), "source": (self.text, False), "recipe": (self.text, False),
            "excluded": (self.text, False), "adjust": (self.bool, True)})
        known = self.fields({
            "id": (self.text, True), "mark": (self.text, True), "lat": (number, True), "lon": (number, True),
            "height": (number, True), "srid": (u32, True), "epoch": (number, False),
            "sigma": (self.array(number), False),
            **({"velocity": (self.array(number), False)} if self.known_velocities else {}),
            "source": (self.text, False), "excluded": (self.text, False)})
        adjustment = self.fields({
            "id": (self.text, True), "baselines": (texts, True), "known": (texts, True), "hold": (self.text, True),
            "scale": (number, True), "class": (self.text, False), "rules": (self.text, False),
            "rulesPassed": (self.bool, False), "freeM0": (number, False), "freeDof": (u32, True),
            "m0": (number, False), "dof": (u32, True), "srid": (u32, True), "epoch": (number, False),
            **({"sessions": (texts, False)} if self.gnss_sessions else {})})
        # Schema 248 (docs/adr/4920): baseline sessions and the kept place limits.
        block = self.fields({"row": (self.text, True), "col": (self.text, True), "r": (self.array(number), True)})
        bsession = self.fields({
            "id": (self.text, True), "campaign": (self.text, True), "name": (self.text, True),
            "start": (self.text, False), "end": (self.text, False), "baselines": (texts, True),
            "blocks": (self.array(block), True), "file": (file_, False)})
        tolerance = self.fields({"horizontal": (number, False), "vertical": (number, False), "source": (self.text, True)})
        w = self.fields({"campaigns": (self.array(campaign), False), "sessions": (self.array(session), False),
                         "solutions": (self.array(solution), False), "points": (self.array(point), False),
                         "uses": (self.array(use), False), "baselines": (self.array(baseline), False),
                         "known": (self.array(known), False), "adjustments": (self.array(adjustment), False),
                         **({"baselineSessions": (self.array(bsession), False), "tolerance": (tolerance, False)}
                            if self.gnss_sessions else {})})(v)
        if not any(w.values()):
            fail("boş GNSS arşivi yazılmaz")
        if any(k in w and not w[k] for k in w):
            fail("boş liste yazılmaz")
        names = ("campaigns", "sessions", "solutions", "points", "uses", "baselines", "known", "adjustments")
        lists = {k: w.get(k, []) for k in names}
        for k, most in (("campaigns", 1000), ("sessions", 10_000), ("solutions", 100_000), ("points", 10_000),
                        ("uses", 10_000), ("baselines", 100_000), ("known", 10_000), ("adjustments", 1000)):
            if len(lists[k]) > most:
                fail(f"en çok {most} kayıt olur")
        networked = any(r.get("method") == "network" or "adjustment" in r
                        for p in lists["points"] for r in [p["result"], *p.get("history", [])])
        if not self.gnss_network and (networked or any(lists[k] for k in ("baselines", "known", "adjustments"))):
            fail("GNSS arşivinin bazları, bilinen noktaları ve ağ dengelemeleri şema 199'dan önce yazılmaz")
        ids = set()
        prefix = {"campaigns": "kp-", "sessions": "os-", "solutions": "cz-", "baselines": "bz-", "known": "bn-",
                  "adjustments": "da-", "points": "kn-", "uses": "kb-"}
        for k, p in prefix.items():
            for r in lists[k]:
                if not numbered(r["id"], p) or r["id"] in ids:
                    fail("kaydın kimliği geçersiz ya da yinelenmiş")
                ids.add(r["id"])
        camps = {c["id"]: c for c in lists["campaigns"]}
        for c in lists["campaigns"]:
            if not named(c["name"]) or ("operator" in c and not named(c["operator"])):
                fail("ad ya da operatör geçersiz")
            if "work" in c and not numbered(c["work"], "is-"):
                fail("bağlı harita işi öğesi is-N olur")
            if "epoch" in c and not (finite(c["epoch"]) and 1900 <= c["epoch"] <= 2100):
                fail("epok 1900–2100 olur")
            g = c.get("velocity")
            if g and (not named(g["name"]) or not re.fullmatch(r"[0-9a-f]{64}", g["sha256"])):
                fail("hız ızgarası geçersiz")
        sessions = {}
        for s in lists["sessions"]:
            sessions[s["id"]] = s
            if s["campaign"] not in camps or not named(s["mark"]) or ("operator" in s and not named(s["operator"])):
                fail("oturumun arazi ölçümü, işareti ya da operatörü geçersiz")
            a, b = (when(s[k]) if k in s else None for k in ("start", "end"))
            if ("start" in s and a is None) or ("end" in s and b is None) or (a and b and b < a):
                fail("oturumun zamanları geçersiz")
            r = s.get("receiver")
            if r and (not named(r["type"]) or any(k in r and not named(r[k]) for k in ("serial", "firmware"))):
                fail("alıcı geçersiz")
            an = s.get("antenna")
            if an:
                slant = an.get("reference") == "slant"
                if not (finite(an["height"]) and 0 <= an["height"] <= 100):
                    fail("anten yüksekliği 0–100 m olur")
                if slant and not ("radius" in an and finite(an["radius"]) and 0 < an["radius"] < an["height"]):
                    fail("eğik yükseklikte yarıçap 0 ile yükseklik arasında olur")
                if not slant and ("radius" in an or "offset" in an or an.get("reference") == "arp"):
                    fail("yarıçap ve ofset yalnız eğik yükseklikte; arp yazılmaz")
                for k in ("offset", "east", "north"):
                    if k in an and not (finite(an[k]) and abs(an[k]) <= 100):
                        fail("anten değeri en çok 100 m olur")
                if any(k in an and not named(an[k]) for k in ("type", "serial")):
                    fail("antenin türü ya da seri no'su geçersiz")
            f = s.get("file")
            if f and (f["path"].strip() == "" or f["path"].strip() != f["path"]
                      or not re.fullmatch(r"[0-9a-f]{64}", f["revision"]) or f["format"] not in ("rinex", "nmea", "gpx")):
                fail("oturumun dosyası geçersiz")
            obs = s.get("observations", [])
            if len(obs) > 86_400 or (obs and not (f and f["format"] in ("nmea", "gpx"))):
                fail("ham ölçümler yalnız NMEA ya da GPX dosyasından, en çok 86 400")
            if any(not (finite(o["lat"]) and finite(o["lon"])) for o in obs):
                fail("ham ölçümün konumu sonlu olmalı")
        sols = {}
        for x in lists["solutions"]:
            sols[x["id"]] = x
            s = sessions.get(x["session"])
            if s is None:
                fail("çözümün oturumu arşivde olmalı")
            if not (finite(x["lat"]) and -90 <= x["lat"] <= 90 and finite(x["lon"]) and -180 <= x["lon"] <= 180):
                fail("enlem ya da boylam aralık dışında")
            if not (finite(x["height"]) and abs(x["height"]) <= 100_000) or x["srid"] == 0:
                fail("yükseklik ya da çerçeve geçersiz")
            if "epoch" in x and not (finite(x["epoch"]) and 1900 <= x["epoch"] <= 2100):
                fail("epok 1900–2100 olur")
            if not (finite(x["antennaApplied"]) and 0 <= x["antennaApplied"] <= 100):
                fail("uygulanmış anten yüksekliği 0–100 m olur")
            if "hdop" in x and not (finite(x["hdop"]) and x["hdop"] >= 0):
                fail("HDOP eksi olamaz")
            if "sigma" in x and (len(x["sigma"]) != 3 or not all(finite(g) and g > 0 for g in x["sigma"])):
                fail("σ üç pozitif sayı olur")
            if "covariance" in x:
                c = x["covariance"]
                if len(c) != 6 or not all(finite(g) for g in c):
                    fail("kovaryans altı sayı olur")
                nn, ne, nu, ee, eu, uu = c
                m2 = nn * ee - ne * ne
                m3 = nn * (ee * uu - eu * eu) - ne * (ne * uu - eu * nu) + nu * (ne * eu - ee * nu)
                if not (nn > 0 and m2 > 0 and m3 > 0):
                    fail("kovaryans pozitif tanımlı olmalı")
            if "age" in x and not (finite(x["age"]) and x["age"] >= 0):
                fail("düzeltme yaşı eksi olamaz")
            for k, most in (("fix", 200), ("correction", 200), ("recipe", 2000), ("excluded", 500)):
                if k in x and not named(x[k], most):
                    fail("metin geçersiz")
            rep = x.get("report")
            if rep and (rep["format"] != "report" or not re.fullmatch(r"[0-9a-f]{64}", rep["revision"])):
                fail("işleme raporu geçersiz")
            if ("from" in x) != ("to" in x) or ("from" in x and not (
                    x["from"] <= x["to"] < len(s.get("observations", [])))):
                fail("ham ölçüm aralığı oturumun içinde olmalı")
            if x.get("adjust") is False:
                fail("varsayılan değer yazılmaz")
        def pd(c):
            nn, ne, nu, ee, eu, uu = c
            m2 = nn * ee - ne * ne
            m3 = nn * (ee * uu - eu * eu) - ne * (ne * uu - eu * nu) + nu * (ne * eu - ee * nu)
            return nn > 0 and m2 > 0 and m3 > 0

        # Schema 199 (docs/adr/1740): baselines (bz-N: a campaign's, from one mark to another, ΔX ΔY ΔZ each at most
        # 2·10⁷ m and not all 0, a positive definite covariance, times as a session's, a file gvx or text), known points
        # (bn-N: a mark with one known point not excluded, latitude ±90, longitude ±180, an EPSG code, an epoch
        # 1900–2100, σ above 0) and network adjustments (da-N: their baselines and known points in the archive and once,
        # the held one among its known points, a variance factor above 0, a class and its package together, the rules'
        # outcome only with them, m0 not below 0).
        bases = {}
        for b in lists["baselines"]:
            bases[b["id"]] = b
            if b["campaign"] not in camps or not named(b["from"]) or not named(b["to"]) or b["from"] == b["to"]:
                fail("bazın arazi ölçümü ya da uçları geçersiz")
            if len(b["d"]) != 3 or not all(finite(x) and abs(x) <= 2e7 for x in b["d"]) or all(x == 0 for x in b["d"]):
                fail("bazın bileşenleri geçersiz")
            if len(b["covariance"]) != 6 or not all(finite(x) for x in b["covariance"]) or not pd(b["covariance"]):
                fail("bazın kovaryansı pozitif tanımlı olmalı")
            a, z = (when(b[k]) if k in b else None for k in ("start", "end"))
            if ("start" in b and a is None) or ("end" in b and z is None) or (a and z and z < a):
                fail("bazın zamanları geçersiz")
            for k, most in (("software", 200), ("source", 200), ("recipe", 2000), ("excluded", 500)):
                if k in b and not named(b[k], most):
                    fail("metin geçersiz")
            f = b.get("file")
            if f and (f["path"].strip() == "" or f["path"].strip() != f["path"]
                      or not re.fullmatch(r"[0-9a-f]{64}", f["revision"]) or f["format"] not in ("gvx", "text")):
                fail("bazın dosyası geçersiz")
        knowns = {}
        held_marks = set()
        for k in lists["known"]:
            knowns[k["id"]] = k
            if not named(k["mark"]):
                fail("bilinen noktanın işareti geçersiz")
            if "excluded" not in k:
                if k["mark"] in held_marks:
                    fail("bir işaretin dışlanmamış tek bilinen noktası olur")
                held_marks.add(k["mark"])
            if not (finite(k["lat"]) and -90 <= k["lat"] <= 90 and finite(k["lon"]) and -180 <= k["lon"] <= 180):
                fail("enlem ya da boylam aralık dışında")
            if not (finite(k["height"]) and abs(k["height"]) <= 100_000) or k["srid"] == 0:
                fail("yükseklik ya da çerçeve geçersiz")
            if "epoch" in k and not (finite(k["epoch"]) and 1900 <= k["epoch"] <= 2100):
                fail("epok 1900–2100 olur")
            if "sigma" in k and (len(k["sigma"]) != 3 or not all(finite(g) and g > 0 for g in k["sigma"])):
                fail("σ üç pozitif sayı olur")
            # Schema 207 (docs/adr/2520): a velocity is three components of at most 1 m/yr, from the point's epoch.
            if "velocity" in k and (len(k["velocity"]) != 3 or not all(finite(v) and abs(v) <= 1 for v in k["velocity"])):
                fail("hız en çok 1 m/yıl olan üç bileşen olur")
            if "velocity" in k and "epoch" not in k:
                fail("hızı olan bilinen noktanın epoku olur")
            for key in ("source", "excluded"):
                if key in k and not named(k[key], 500):
                    fail("metin geçersiz")
        adjs = {}
        for a in lists["adjustments"]:
            adjs[a["id"]] = a
            if not a["baselines"] or len(set(a["baselines"])) != len(a["baselines"]) or any(
                    x not in bases for x in a["baselines"]):
                fail("dengelemenin bazları arşivde ve tek tek olmalı")
            if not a["known"] or len(set(a["known"])) != len(a["known"]) or any(x not in knowns for x in a["known"]):
                fail("dengelemenin bilinen noktaları arşivde ve tek tek olmalı")
            if a["hold"] not in a["known"]:
                fail("tutulan nokta dengelemenin bilinen noktalarından olmalı")
            if not (finite(a["scale"]) and a["scale"] > 0):
                fail("varyans çarpanı 0'dan büyük olmalı")
            if ("class" in a) != ("rules" in a) or any(k in a and not named(a[k]) for k in ("class", "rules")):
                fail("sınıf ve kural paketi birlikte yazılır")
            if ("rulesPassed" in a) != ("class" in a):
                fail("kuralların sonucu yalnız sınıfla yazılır")
            if any(k in a and not (finite(a[k]) and a[k] >= 0) for k in ("freeM0", "m0")) or a["srid"] == 0:
                fail("dengelemenin sayıları geçersiz")
            if "epoch" in a and not (finite(a["epoch"]) and 1900 <= a["epoch"] <= 2100):
                fail("epok 1900–2100 olur")
        marks, objects = set(), set()
        points = {}
        for p in lists["points"]:
            points[p["id"]] = p
            if not named(p["mark"]) or p["mark"] in marks:
                fail("bir işaretin tek kabul edilen noktası olur")
            marks.add(p["mark"])
            if p["uid"] in objects or p["uid"] == "00000000-0000-0000-0000-000000000000":
                fail("noktanın nesnesi tek olur")
            objects.add(p["uid"])
            hist = p.get("history", [])
            if len(hist) > 100 or p["result"]["revision"] != len(hist) + 1 or any(
                    r["revision"] != k + 1 for k, r in enumerate(hist)):
                fail("revizyonlar 1'den sırayla, bugünkü sonuncu")
            if p["result"]["method"] == "network":
                if p["result"]["solutions"] or p["result"].get("adjustment") not in adjs:
                    fail("ağla kabul edilen noktanın çözümü olmaz, dengelemesi arşivde olur")
            elif "adjustment" in p["result"]:
                fail("yalnız ağla kabul edilen noktanın dengelemesi olur")
            elif not p["result"]["solutions"]:
                fail("kabul edilen noktanın en az bir çözümü olur")
            for sid in p["result"]["solutions"]:
                x = sols.get(sid)
                if x is None or sessions[x["session"]]["mark"] != p["mark"]:
                    fail("noktanın çözümleri arşivde ve işaretinin olmalı")
        used_objects = set()
        for u in lists["uses"]:
            if not named(u["operation"]) or not u["uids"] or not u["points"]:
                fail("dayanan geçersiz")
            for x in u["uids"]:
                if x in used_objects:
                    fail("bir nesne tek dayananda olur")
                used_objects.add(x)
            for pr in u["points"]:
                p = points.get(pr["point"])
                if p is None or not 1 <= pr["revision"] <= p["result"]["revision"]:
                    fail("dayananın noktası ve revizyonu geçerli olmalı")
        # Schema 248 (docs/adr/4920): a baseline session names 2–100 of its campaign's baselines, each baseline in one
        # session at most; at most n(n − 1)/2 blocks, each two different baselines of it once, nine correlations in
        # [−1, 1]; its file a GVX file. The kept limits: one at least, above 0, a source. A velocity: three components
        # of at most 1 m/yr and its grid.
        bsessions = w.get("baselineSessions", [])
        if len(bsessions) > 10_000:
            fail("en çok 10000 kayıt olur")
        by_id = {b["id"]: b for b in lists["baselines"]}
        taken = set()
        for b in bsessions:
            if not numbered(b["id"], "bo-") or b["id"] in ids:
                fail("baz oturumunun kimliği bo-N biçiminde ve tek olmalı")
            ids.add(b["id"])
            if b["campaign"] not in camps or not named(b["name"]):
                fail("baz oturumunun arazi ölçümü ve adı geçerli olmalı")
            if any(k in b and when(b[k]) is None for k in ("start", "end")) or (
                    "start" in b and "end" in b and when(b["end"]) < when(b["start"])):
                fail("baz oturumunun zamanı geçerli olmalı")
            members = b["baselines"]
            if not 2 <= len(members) <= 100 or any(
                    m not in by_id or by_id[m]["campaign"] != b["campaign"] or m in taken for m in members):
                fail("baz oturumunun bazları arşivde, arazi ölçümünün ve tek oturumda olmalı")
            taken.update(members)
            n = len(members)
            if len(b["blocks"]) > n * (n - 1) // 2:
                fail("baz oturumunda en çok n(n − 1)/2 blok olur")
            pairs = set()
            for x in b["blocks"]:
                pair = tuple(sorted((x["row"], x["col"])))
                if x["row"] == x["col"] or x["row"] not in members or x["col"] not in members or pair in pairs:
                    fail("bloğun iki bazı oturumun iki ayrı bazı olmalı")
                pairs.add(pair)
                if len(x["r"]) != 9 or not all(finite(r) and -1 <= r <= 1 for r in x["r"]):
                    fail("korelasyonlar −1 ile 1 arasında dokuz sayı olmalı")
            if "file" in b and (b["file"]["format"] != "gvx" or b["file"]["path"].strip() != b["file"]["path"]
                                or not b["file"]["path"] or re.fullmatch(r"[0-9a-f]{64}", b["file"]["revision"]) is None):
                fail("oturumun dosyası bir GVX dosyasıdır")
        for a in lists["adjustments"]:
            if any(x not in {b["id"] for b in bsessions} for x in a.get("sessions", [])):
                fail("dengelemenin baz oturumları arşivde olmalı")
        if "tolerance" in w:
            t = w["tolerance"]
            if ("horizontal" not in t and "vertical" not in t) or any(
                    k in t and not (finite(t[k]) and t[k] > 0) for k in ("horizontal", "vertical")) or not named(
                    t["source"], 500):
                fail("kabul farkı sınırı geçersiz")
        for p in lists["points"]:
            for r in [p["result"], *p.get("history", [])]:
                if "velocity" in r:
                    v = r["velocity"]
                    if len(v["enu"]) != 3 or not all(finite(x) and abs(x) <= 1.0 for x in v["enu"]) or not named(
                            v["grid"]["name"]) or re.fullmatch(r"[0-9a-f]{64}", v["grid"]["sha256"]) is None:
                        fail("noktanın hızı geçersiz")
        return w

    def map_work_(self, v):
        """Schema 188 (docs/adr/1200 §2): a map project's work structure, never empty: its items (at most 1000, each
        an id is-N without leading zeros and once, a kind, a name of 1–200 characters without space at its ends, a status
        written only when it is not draft, layers written only when there are any, a layer in one item at most, a file
        with a path not blank and its SHA-256 revision of 64 lower-case hex digits) and its derivations (at most 10 000,
        each an id tr-N once, a source item with a file, a revision of 64 lower-case hex digits, an operation of 1–200
        characters, 1 to 1 000 000 objects as lower-case UUIDs, an object in one derivation at most). Schema 206
        (docs/adr/2080): an approved item's stamp (`approved`, a SHA-256, only on an approved item) and a derivation from
        an item without a file."""
        def numbered(t, prefix):
            n = t[len(prefix):] if t.startswith(prefix) else ""
            return n != "" and n[0] != "0" and len(n) <= 9 and all(c in "0123456789" for c in n)

        def named(t):
            return 0 < len(t) <= 200 and t.strip() == t

        def sha(t):
            return re.fullmatch(r"[0-9a-f]{64}", t) is not None

        def uuid_ok(t):
            return re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", t) is not None and t != "00000000-0000-0000-0000-000000000000"

        # Schema 193 (docs/adr/1201 §1): the file's path from the project file's folder.
        file_ = self.fields({"path": (self.text, True), "revision": (self.text, True),
                             **({"relative": (self.text, False)} if self.map_work_relative else {})})
        item = self.fields({
            "id": (self.text, True),
            "kind": (self.enum(("campaign", "reference", "working", "design", "check", "delivery")), True),
            "name": (self.text, True),
            "status": (self.enum(("draft", "review", "approved")), False),
            "layers": (self.array(self.text), False),
            "file": (file_, False),
            **({"approved": (self.text, False)} if self.work_stamps else {}),
            **({"approvedObjects": (self.array(self.array(self.text)), False)} if self.approved_objects else {}),
            **({"approvedParts": (self.array(self.array(self.text)), False)} if self.approved_parts else {}),
            **({"approvedValues": (self.array(self.text), False)} if self.approved_values else {}),
            **({"profile": (self.fields({"name": (self.text, True), "classes": (self.array(self.text), False)}), False)}
               if self.work_profiles else {})})
        derivation = self.fields({
            "id": (self.text, True), "source": (self.text, True), "revision": (self.text, True),
            "operation": (self.text, True), "uids": (self.array(self.text), True)})
        w = self.fields({"items": (self.array(item), False), "derivations": (self.array(derivation), False)})(v)
        items, derivations = w.get("items", []), w.get("derivations", [])
        if not items and not derivations:
            self.fail("bad_value", "boş harita işi yazılmaz")
        if ("items" in w and not items) or ("derivations" in w and not derivations):
            self.fail("bad_value", "boş liste yazılmaz")
        if len(items) > 1000 or len(derivations) > 10_000:
            self.fail("bad_value", "en çok 1000 iş öğesi ve 10 000 türetme olur")
        ids, layers = {}, set()
        for i in items:
            if not numbered(i["id"], "is-") or i["id"] in ids:
                self.fail("bad_value", "öğenin kimliği geçersiz ya da yinelenmiş")
            ids[i["id"]] = i
            if not named(i["name"]):
                self.fail("bad_value", "öğenin adı geçersiz")
            if i.get("status") == "draft" or ("layers" in i and not i["layers"]):
                self.fail("bad_value", "varsayılan değer yazılmaz")
            if len(i.get("layers", [])) > 1000:
                self.fail("bad_value", "bir öğede en çok 1000 katman olur")
            for layer in i.get("layers", []):
                if layer == "" or layer in layers:
                    self.fail("bad_value", "katman boş ya da iki öğede")
                layers.add(layer)
            f = i.get("file")
            if f is not None and (f["path"].strip() == "" or f["path"].strip() != f["path"] or not sha(f["revision"])):
                self.fail("bad_value", "öğenin dosyası geçersiz")
            # Schema 247 (docs/adr/4880): the typed layers' profile: a name, its classes each once (none written empty).
            if "profile" in i:
                pr = i["profile"]
                cl = pr.get("classes")
                if not named(pr["name"]) or (cl is not None and (not cl or len(cl) > 64 or len(set(cl)) != len(cl)
                                                                  or not all(named(c) for c in cl))):
                    self.fail("bad_value", "öğenin profili geçersiz")
            if "approved" in i and (i.get("status") != "approved" or not sha(i["approved"])):
                self.fail("bad_value", "onay damgası yalnız onaylı öğede, SHA-256 olur")
            # Schema 210 (docs/adr/2880): the objects an approval stamped, the list its stamp is the SHA-256 of.
            if "approvedObjects" in i:
                pairs = i["approvedObjects"]
                if not pairs:
                    self.fail("bad_value", "boş liste yazılmaz")
                if "approved" not in i or "file" in i or len(pairs) > 100_000:
                    self.fail("bad_value", "nesne başına özet yalnız onay damgalı, dosyasız öğede, en çok 100 000 nesne")
                for k, pair in enumerate(pairs):
                    if len(pair) != 2 or not uuid_ok(pair[0]) or not sha(pair[1]):
                        self.fail("bad_value", "her nesne boş olmayan bir kimlik ve 64 küçük onaltılık haneli özettir")
                    if k and pairs[k - 1][0] >= pair[0]:
                        self.fail("bad_value", "nesneler kimliğe göre sıralı ve birer kez yazılır")
                text = json.dumps(pairs, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
                if hashlib.sha256(text).hexdigest() != i["approved"]:
                    self.fail("bad_value", "nesnelerin listesi onay damgasını vermiyor")
            # Schema 211 (docs/adr/3280): each approved object's parts' digests, one to one with the list.
            if "approvedParts" in i:
                parts = i["approvedParts"]
                if len(parts) != len(i.get("approvedObjects", [])):
                    self.fail("bad_value", "nesnelerin parçaları onaylanan nesnelerle bire birdir")
                for four in parts:
                    if len(four) != 4 or not all(len(d) == 16 and all(c in "0123456789abcdef" for c in d) for d in four):
                        self.fail("bad_value", "her nesnenin dört parçası 16 küçük onaltılık haneli özettir")
            # Schema 213 (docs/adr/3680): each approved object's value, one to one with the list, its SHA-256 the
            # object's digest; at most 4 MiB together.
            if "approvedValues" in i:
                values, pairs = i["approvedValues"], i.get("approvedObjects", [])
                if len(values) != len(pairs):
                    self.fail("bad_value", "onaylı değerler onaylanan nesnelerle bire birdir")
                if sum(len(v.encode("utf-8")) for v in values) > MAX_APPROVED_VALUES_BYTES:
                    self.fail("bad_value", "onay nesnelerin değerlerinden en çok 4 MiB tutar")
                for v, pair in zip(values, pairs):
                    if hashlib.sha256(v.encode("utf-8")).hexdigest() != pair[1]:
                        self.fail("bad_value", "her onaylı değerin SHA-256'sı nesnenin onaylanan özetidir")
            if f is not None and "relative" in f:
                # From the project file's folder, parts by "/", ".." only at the start (as a source's, docs/adr/0506).
                r, up = f["relative"], True
                if not r or len(r) > 4096 or "\0" in r or r.startswith("/") or "\\" in r or r[1:2] == ":":
                    self.fail("bad_value", f"“{r}” göreli bir yol değil")
                for part in r.split("/"):
                    if part in ("", "."):
                        self.fail("bad_value", f"“{r}” boş ya da . parçası taşıyor")
                    if part == "..":
                        if not up:
                            self.fail("bad_value", f"“{r}” ortasında .. taşıyor")
                    else:
                        up = False
                if up:
                    self.fail("bad_value", f"“{r}” bir dosyayı göstermiyor")
        dids, objects = set(), set()
        for d in derivations:
            if not numbered(d["id"], "tr-") or d["id"] in dids:
                self.fail("bad_value", "türetmenin kimliği geçersiz ya da yinelenmiş")
            dids.add(d["id"])
            if d["source"] not in ids:
                self.fail("bad_value", "türetmenin kaynağı projenin bir öğesi olmalı")
            if "file" not in ids[d["source"]] and not self.work_stamps:
                self.fail("bad_value", "dosyası olmayan öğeden türetme şema 206'dan önce yazılmaz")
            if not sha(d["revision"]) or not named(d["operation"]):
                self.fail("bad_value", "türetmenin revizyonu ya da işlemi geçersiz")
            if not 0 < len(d["uids"]) <= 1_000_000:
                self.fail("bad_value", "türetmede 1 ile 1 000 000 arasında nesne olur")
            for u in d["uids"]:
                if not uuid_ok(u) or u in objects:
                    self.fail("bad_value", "türetmenin nesnesi geçersiz ya da iki türetmede")
                objects.add(u)
        return w

    def review_notes_(self, v):
        """Schema 180 (docs/adr/1000 §2): the review notes, each its id (lowercase UUID, unique), number (1 or more,
        unique), text (not blank, no space at its edges, no control character but a line break or a tab, at most 4000
        characters), status, origin, short labels, point, anchors (at most 1000, unique, each a uid and stamps) and
        replies (at most 200); at most 10 000 notes; never an empty list. Schema 215 (docs/adr/4140): a note's decision,
        its command and source short labels, its candidate and asset lowercase UUIDs the note is bound to, and what it
        says (accept, a class, fields, a rejection's reason): something, never accept with reject nor a rejection with an
        asset."""
        def text_ok(t):
            return (isinstance(t, str) and t != "" and t.strip() == t and len(t) <= 4000
                    and not any((unicodedata.category(c) == "Cc") and c not in "\n\t" for c in t))
        def label_ok(t, most):
            return (isinstance(t, str) and t != "" and t.strip() == t and len(t) <= most
                    and not any(unicodedata.category(c) == "Cc" for c in t))
        def uuid_ok(t):
            return isinstance(t, str) and re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", t) is not None
        def opt_label(most):
            return lambda x: x if label_ok(x, most) else self.fail("bad_value", "inceleme notunun kısa alanı geçersiz")
        anchor = self.fields({"uid": (self.text, True), "stamp": (self.text, True), "blockStamp": (self.text, False)})
        reply = self.fields({"text": (self.text, True), "author": (self.text, False), "createdAt": (self.text, False)})
        point = self.fields({"x": (self.float, True), "y": (self.float, True)})

        def field_map(x):
            if not isinstance(x, dict) or not all(isinstance(k, str) and isinstance(t, str) for k, t in x.items()):
                self.fail("wrong_type", "kararın alanları yazı haritası olmalı")
            return x
        decision = self.fields({
            "command": (self.text, True), "candidate": (self.text, True), "source": (self.text, True),
            "accept": (self.bool, False), "class": (self.text, False), "fields": (field_map, False),
            "reject": (self.text, False), "asset": (self.text, False)})
        note = self.fields({
            "id": (self.text, True), "number": (self.uint(32), True), "text": (self.text, True),
            "status": (self.enum(("open", "answered", "resolved")), False),
            "origin": (self.enum(("user", "pdf", "ai")), False),
            "author": (self.text, False), "createdAt": (self.text, False), "revision": (self.text, False),
            "at": (point, False), "sheet": (self.text, False), "view": (self.text, False),
            "anchors": (self.array(anchor), False), "replies": (self.array(reply), False),
            **({"decision": (decision, False)} if self.review_decisions else {})})
        notes = self.array(note)(v)
        if not notes or len(notes) > 10_000:
            self.fail("bad_value", "1 ile 10 000 arasında inceleme notu gerekir")
        ids, numbers = set(), set()
        for n in notes:
            if not uuid_ok(n["id"]) or n["id"] in ids:
                self.fail("bad_value", "inceleme notunun kimliği geçersiz ya da yinelenmiş")
            if n["number"] == 0 or n["number"] in numbers:
                self.fail("bad_value", "inceleme notunun numarası geçersiz ya da yinelenmiş")
            ids.add(n["id"]); numbers.add(n["number"])
            if not text_ok(n["text"]):
                self.fail("bad_value", "inceleme notunun metni geçersiz")
            for key, most in (("author", 120), ("createdAt", 64), ("revision", 64), ("sheet", 64), ("view", 64)):
                if key in n and not label_ok(n[key], most):
                    self.fail("bad_value", "inceleme notunun kısa alanı geçersiz")
            if "at" in n and not (math.isfinite(n["at"]["x"]) and math.isfinite(n["at"]["y"])):
                self.fail("bad_value", "inceleme notunun noktası sonlu değil")
            anchors = n.get("anchors", [])
            if len(anchors) > 1000 or len({a["uid"] for a in anchors}) != len(anchors):
                self.fail("bad_value", "inceleme notunun bağları geçersiz")
            for a in anchors:
                if not uuid_ok(a["uid"]) or not label_ok(a["stamp"], 64) or ("blockStamp" in a and not label_ok(a["blockStamp"], 64)):
                    self.fail("bad_value", "inceleme notunun bağı geçersiz")
            replies = n.get("replies", [])
            if len(replies) > 200:
                self.fail("bad_value", "inceleme notunun yanıtları 200'ü aşıyor")
            for r in replies:
                if not text_ok(r["text"]) or ("author" in r and not label_ok(r["author"], 120)) or ("createdAt" in r and not label_ok(r["createdAt"], 64)):
                    self.fail("bad_value", "inceleme notunun yanıtı geçersiz")
            d = n.get("decision")
            if d is not None:
                bound = {a["uid"] for a in anchors}
                if not label_ok(d["command"], 64) or not label_ok(d["source"], 120):
                    self.fail("bad_value", "inceleme notunun kararının komutu ya da kaynağı geçersiz")
                if not uuid_ok(d["candidate"]) or ("asset" in d and not uuid_ok(d["asset"])):
                    self.fail("bad_value", "inceleme notunun kararının kimliği geçersiz")
                if d["candidate"] not in bound or ("asset" in d and d["asset"] not in bound):
                    self.fail("bad_value", "inceleme notu kararının adayına ve varlığına bağlı değil")
                fields = d.get("fields", {})
                says = d.get("accept", False) or "class" in d or bool(fields) or "reject" in d
                parts = (("class" not in d or label_ok(d["class"], 64))
                         and all(label_ok(k, 64) and text_ok(t) for k, t in fields.items())
                         and ("reject" not in d or text_ok(d["reject"])))
                fits = not (d.get("accept", False) and "reject" in d) and not ("reject" in d and "asset" in d)
                if not (says and parts and fits):
                    self.fail("bad_value", "inceleme notunun kararı geçersiz")
        return notes

    def table_style_defs_(self, v):
        """Schema 185 (docs/adr/1126 §2): the project's table styles, never an empty list: each an id (not empty, once),
        a name (not empty, no edge space, at most 64 characters, no control character, not Standart's, once case
        aside) and its title, header and data cell styles, each field optional: a text style name (no edge space,
        1–255 bytes, no control character), a text height (over 0, at most 100 mm), an alignment, a text, fill and
        border colour (#rrggbb), horizontal and vertical margins and a border weight (0 to 100 mm)."""
        def hex_colour(c):
            t = self.text(c)
            if not re.fullmatch(r"#[0-9A-Fa-f]{6}", t):
                self.fail("bad_value", "tablo stilinin rengi #rrggbb olmalı")
            return t

        def size(positive):
            def check(x):
                x = self.float(x)
                if not (math.isfinite(x) and x <= 100.0 and (x > 0.0 if positive else x >= 0.0)):
                    self.fail("bad_value", "tablo stilinin ölçüsü aralık dışında")
                return x
            return check

        def text_style(t):
            t = self.text(t)
            if not t or t.strip() != t or len(t.encode("utf-8")) > 255 or any(unicodedata.category(c) == "Cc" for c in t):
                self.fail("bad_value", "tablo stilinin yazı stili adı geçersiz")
            return t

        cell = self.fields({"textStyle": (text_style, False), "height": (size(True), False),
                            "align": (self.enum(TABLE_ALIGNS), False), "color": (hex_colour, False),
                            "fill": (hex_colour, False), "horizontalMargin": (size(False), False),
                            "verticalMargin": (size(False), False), "borderWeight": (size(False), False),
                            "borderColor": (hex_colour, False)})
        style = self.fields({"id": (self.text, True), "name": (self.text, True), "title": (cell, False),
                             "header": (cell, False), "data": (cell, False)})
        styles = self.array(style)(v)
        if not styles:
            self.fail("bad_value", "boş tablo stili listesi yazılmaz")
        ids, names = set(), set()
        for t in styles:
            name = t["name"]
            if not t["id"] or t["id"] in ids:
                self.fail("bad_value", "tablo stilinin kimliği boş ya da yinelenmiş")
            if (not name.strip() or name.strip() != name or len(name) > 64
                    or any(unicodedata.category(c) == "Cc" for c in name)):
                self.fail("bad_value", "tablo stilinin adı geçersiz")
            if name.lower() == "standart" or name.lower() in names:
                self.fail("bad_value", "tablo stilinin adı yinelenmiş ya da Standart'ın")
            ids.add(t["id"]); names.add(name.lower())
        return styles

    def standard_exceptions_(self, v):
        """Schema 190 (docs/adr/1129): the accepted standards findings, never an empty list, at most 10 000: each a
        kind, a subject and a standard (not empty), a revision, an expected and a found value, the layer, a reason (not
        only white space, at most 500 characters), who and when (not empty, at most 200 characters, no control
        character); the same kind, subject and layer against the same standard once."""
        def short(t):
            t = self.text(t)
            if len(t) > 200 or any(unicodedata.category(c) == "Cc" for c in t):
                self.fail("bad_value", "kabul edilmiş bulgunun alanı geçersiz")
            return t

        def filled(t):
            t = short(t)
            if not t.strip():
                self.fail("bad_value", "kabul edilmiş bulgunun alanı boş")
            return t

        def reason(t):
            t = self.text(t)
            if not t.strip() or len(t) > 500:
                self.fail("bad_value", "kabul edilmiş bulgunun gerekçesi boş ya da uzun")
            return t

        one = self.fields({"kind": (filled, True), "subject": (self.text, True), "layer": (self.text, False),
                           "standard": (filled, True), "revision": (short, False), "expected": (self.text, False),
                           "found": (self.text, False), "reason": (reason, True), "by": (filled, False),
                           "at": (filled, False)})
        found = self.array(one)(v)
        if not found or len(found) > 10000:
            self.fail("bad_value", "kabul edilmiş bulgu listesi boş ya da çok uzun")
        seen = set()
        for e in found:
            if not e["subject"]:
                self.fail("bad_value", "kabul edilmiş bulgunun konusu boş")
            key = (e["kind"], e["subject"], e.get("layer"), e["standard"])
            if key in seen:
                self.fail("bad_value", "aynı bulgu aynı standart için iki kez kabul edilmiş")
            seen.add(key)
        return found

    def approved_sheet_templates_(self, v):
        """Schema 183 (docs/adr/1100 §3): the approved sheet template revisions, 1 to 256: each its template id
        (1–128 bytes, no edge space or control character, unique case aside), revision (1 or more) and the standard
        that approved it with its office revision (1–128 bytes each); never an empty list."""
        def short(t):
            return (isinstance(t, str) and t != "" and t.strip() == t and len(t.encode("utf-8")) <= 128
                    and not any(unicodedata.category(c) == "Cc" for c in t))
        entry = self.fields({"templateId": (self.text, True), "revision": (self.uint(32), True),
                             "standard": (self.text, True), "standardRevision": (self.text, True)})
        items = self.array(entry)(v)
        if not items or len(items) > 256:
            self.fail("bad_value", "1 ile 256 arasında onaylı pafta şablonu gerekir")
        ids = set()
        for item in items:
            if not short(item["templateId"]) or item["revision"] == 0:
                self.fail("bad_value", "onaylı pafta şablonunun kimliği ya da revizyonu geçersiz")
            if not short(item["standard"]) or not short(item["standardRevision"]):
                self.fail("bad_value", "onaylı pafta şablonunun standardı geçersiz")
            if item["templateId"].lower() in ids:
                self.fail("bad_value", "onaylı pafta şablonu iki kez kayıtlı")
            ids.add(item["templateId"].lower())
        return items

    def standard_docs_(self, v):
        """Schema 165: ordered versioned standard documents, retained as JSON text."""
        entry = self.fields({"text": (self.text, True)})
        documents = self.array(entry)(v)
        if not documents or len(documents) > 16:
            self.fail("bad_value", "1 ile 16 arasında standart belgesi gerekir")
        total = 0
        ids = set()
        for document in documents:
            raw = document["text"]
            size = len(raw.encode("utf-8"))
            total += size
            if not size or size > 1_048_576:
                self.fail("bad_value", "standart belgesi boş veya 1 MiB sınırından büyük")
            try:
                def finite_number(number):
                    value = float(number)
                    if not math.isfinite(value):
                        raise ValueError("non-finite JSON number")
                    return value
                def bad_constant(_):
                    raise ValueError("non-finite JSON constant")
                package = json.loads(raw, parse_float=finite_number, parse_constant=bad_constant)
            except (ValueError, RecursionError):
                self.fail("bad_value", "standart belgesi geçerli JSON değil")
            if (not isinstance(package, dict) or package.get("format") != "kentos.drawing-standard"
                    or type(package.get("version")) is not int or package["version"] != 1
                    or not isinstance(package.get("standard"), dict)):
                self.fail("bad_value", "standart belgesinin biçimi veya sürümü desteklenmiyor")
            identity, revision = package.get("id"), package.get("revision")
            if (not isinstance(identity, str) or not isinstance(revision, str)
                    or not identity.strip() or not revision.strip()
                    or len(identity.encode("utf-8")) > 128 or len(revision.encode("utf-8")) > 128):
                self.fail("bad_value", "standart kimliği veya revizyonu geçersiz")
            if identity in ids:
                self.fail("bad_value", "aynı standart kimliği iki kez bağlanamaz")
            ids.add(identity)
        if total > 4 * 1_048_576:
            self.fail("bad_value", "standart belgelerinin toplamı 4 MiB sınırını aşıyor")
        return documents

    def lineage_(self, v):
        """Schema 101 (docs/adr/0598 §1): what the split and merged objects came from: each record a child, its
        parents (never itself, none twice), `split` or `merge` and the step's name (1–200 characters, trimmed); no
        record twice, at most 100 000."""
        def uid(x):
            if not isinstance(x, str) or not UUID_TEXT.fullmatch(x) or x == "00000000-0000-0000-0000-000000000000":
                self.fail("bad_value", f"“{x}” bir nesne kimliği değil")
            return x

        def operation(x):
            if x not in ("split", "merge"):
                self.fail("bad_value", f"“{x}” bilinmiyor (split, merge)")
            return x

        def step(x):
            if not isinstance(x, str) or not 1 <= len(x) <= 200 or x.strip() != x:
                self.fail("bad_value", "adımın adı boşluksuz başlayıp biten 1–200 karakter olmalı")
            return x

        record = self.fields({
            "child": (uid, True),
            "parents": (self.array(uid), True),
            "operation": (operation, True),
            "step": (step, True),
        })
        lst = self.array(record)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz")
        if len(lst) > 100000:
            self.fail("bad_value", "en çok 100 000 soy kaydı olur")
        seen = set()
        for r in lst:
            parents = r["parents"]
            if not 1 <= len(parents) <= 10000 or r["child"] in parents or len(set(parents)) != len(parents):
                self.fail("bad_value", "soy kaydının ataları 1–10 000, kendisi değil, her biri bir kez")
            key = (r["child"], tuple(parents), r["operation"], r["step"])
            if key in seen:
                self.fail("bad_value", "soy kaydı önceki bir kaydın aynısı")
            seen.add(key)
        return lst

    def relations_(self, v):
        """Schema 60 (docs/adr/0405 §1): the project's relations; `onDelete` written only when not `unlink`."""
        def policy(x):
            if x not in ("keep", "cascade", "restrict"):
                self.fail("bad_value", f"“{x}” bilinmiyor (keep, cascade, restrict; unlink yazılmaz)")
            return x

        # GIS data 6 (docs/adr/9135): the parent field whose value the child field holds.
        keys = {"parentKey": (self.text, False)} if getattr(self, "gis_version", 0) >= GIS_WITH_RELATION_KEYS else {}
        relation = self.fields({
            "id": (self.text, True),
            "name": (self.text, True),
            "parent": (self.text, True),
            "child": (self.text, True),
            "field": (self.text, True),
            **keys,
            "onDelete": (policy, False),
        })
        lst = self.array(relation)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz")
        problem = relations_problem(lst)
        if problem:
            self.fail("bad_value", problem)
        return lst

    def source_bases_(self, v):
        """Schema 91 (docs/adr/0538 §1): each bound layer's base; its revision and digest 64 lower-case hex digits, its
        rows base64 (RFC 4648 with padding) of whole 32-byte rows in strictly rising lasting id order, at most 200 000."""
        import base64
        import binascii

        def hex64(x):
            t = self.text(x)
            if len(t) != 64 or any(c not in "0123456789abcdef" for c in t):
                self.fail("bad_value", "64 küçük onaltılı hane değil")
            return t

        def rows(x):
            t = self.text(x)
            try:
                raw = base64.b64decode(t, validate=True)
            except (binascii.Error, ValueError):
                self.fail("bad_value", "satırlar base64 değil")
            if base64.b64encode(raw).decode() != t:
                self.fail("bad_value", "satırlar yazıcının base64'ünde değil")
            if len(raw) % BASE_ROW or len(raw) // BASE_ROW > MAX_BASE_ROWS:
                self.fail("bad_value", f"satırlar {BASE_ROW} baytlık değil ya da {MAX_BASE_ROWS}'den çok")
            ids = [raw[i:i + 16] for i in range(0, len(raw), BASE_ROW)]
            if any(a >= b for a, b in zip(ids, ids[1:])):
                self.fail("bad_value", "satırlar kalıcı kimliklerin artan sırasında değil")
            return t

        def field_text(x):
            if not self.source_field_bases:
                self.fail("unknown_field", "kaynak tabanının alan kayıtları şema 92'den önce yok")
            t = self.text(x)
            try:
                raw = base64.b64decode(t, validate=True)
            except (binascii.Error, ValueError):
                self.fail("bad_value", "alan kayıtları base64 değil")
            if base64.b64encode(raw).decode() != t:
                self.fail("bad_value", "alan kayıtları yazıcının base64'ünde değil")
            if len(raw) > MAX_FIELD_BASE_BYTES:
                self.fail("bad_value", f"alan kayıtları {MAX_FIELD_BASE_BYTES} bayttan çok")
            return t

        base = self.fields({"source": (self.text, True), "revision": (hex64, True), "digest": (hex64, True),
                            "rows": (rows, True), "fields": (field_text, False)})
        lst = self.array(base)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz")
        # The field records: one a row, whole, their hashes in rising order (docs/adr/0553 §1).
        for i, b in enumerate(lst):
            if "fields" not in b:
                continue
            count = len(base64.b64decode(b["rows"])) // BASE_ROW
            if not field_records_ok(base64.b64decode(b["fields"]), count):
                self.path.extend([str(i), "fields"])
                self.fail("bad_value", "alan kayıtları satır başına bir bütün kayıt, artan özetlerle olmalı")
        return lst

    def sources_(self, v):
        """Schema 74 (docs/adr/0503): the layers bound to a table of a file; `srid` written only when the table
        declares one; ids and layers once each, an absolute path, a table, the file's SHA-256."""
        def kind(x):
            if x not in ("geopackage", "postgis"):
                self.fail("bad_value", f"“{x}” bilinmeyen kaynak türü (geopackage, postgis)")
            return x

        def box(x):
            # docs/adr/0510: [minX, minY, maxX, maxY] as written, kept a list (the writer writes it back as one).
            if type(x) is not list or len(x) != 4:
                self.fail("bad_value", "alan sınırı 4 sayılık dizi olmalı")
            return [self.at(i, self.float, v) for i, v in enumerate(x)]

        def at(x):
            return self.fields({"x": (self.float, True), "y": (self.float, True)})(x)

        def pins(x):
            # docs/adr/0578 §3: the pins of an object whose row is outside the part, as an object's own are.
            return self.array(self.fields({"at": (at, False), "class": (self.text, False), "hidden": (self.bool, False),
                                           "rotation": (self.float, False)}))(x)

        def parked(x):
            return self.array(self.fields({"uid": (self.text, True), "key": (self.text, False), "pins": (pins, True)}))(x)

        source = self.fields({
            "id": (self.text, True),
            "kind": (kind, True),
            "path": (self.text, True),
            "relative": (self.text, False),
            "table": (self.text, True),
            "layer": (self.text, True),
            "revision": (self.text, True),
            "digest": (self.text, True),
            "srid": (self.uint(32), False),
            "extent": (box, False),
            "key": (self.text, False),
            "parked": (parked, False),
            # Schema 134 (docs/adr/0755 §1): the table's CHECK and unique constraints.
            **({"checks": (self.array(self.fields({"name": (self.text, False), "sql": (self.text, True),
                                                   "columns": (self.array(self.text), True),
                                                   "tableOnly": (self.true_only, False)})), False),
                "uniques": (self.array(self.fields({"name": (self.text, False),
                                                    "columns": (self.array(self.text), True),
                                                    "nullsEqual": (self.true_only, False)})), False)}
               if self.table_constraints else {}),
            "writable": (self.bool, True),
        })
        lst = self.array(source)(v)
        if not lst:
            self.fail("bad_value", "boş liste yazılmaz")
        ids, layers = set(), set()
        for s in lst:
            if not s["id"].strip() or s["id"] in ids:
                self.fail("bad_value", f"“{s['id']}” kaynak kimliği boş ya da iki kez kullanılmış")
            ids.add(s["id"])
            if "key" in s and (not s["key"].strip() or len(s["key"]) > 128 or _control(s["key"])):
                # docs/adr/0533 §1: a column's name, the key that ties a row to its object across rewrites.
                self.fail("bad_value", "anahtar alanının adı boş, çok uzun ya da denetim karakteri taşıyor")
            if "parked" in s:
                # docs/adr/0578 §3: at most 100 000 objects, each once with a lasting id and pins, a key value not empty.
                if len(s["parked"]) > 100000:
                    self.fail("bad_value", "en çok 100 000 nesnenin iğneleri park edilir")
                seen_uids = set()
                for p in s["parked"]:
                    if not p["uid"].strip() or p["uid"] in seen_uids:
                        self.fail("bad_value", "park edilen iğnenin nesne kimliği boş ya da iki kez geçiyor")
                    seen_uids.add(p["uid"])
                    if not p["pins"]:
                        self.fail("bad_value", "park edilen nesnenin iğnesi yok")
                    if "key" in p and not p["key"]:
                        self.fail("bad_value", "park edilen nesnenin anahtar değeri boş")
                    bad = pins_problem(p["pins"])
                    if bad:
                        self.fail("bad_value", bad)
            problem = table_constraints_problem(s.get("checks", []), s.get("uniques", []))
            if problem:
                self.fail("bad_value", problem)
            if s["kind"] == "geopackage" and "extent" in s:
                # docs/adr/0510: the area of a part's working copy, finite, its minimum below its maximum.
                e = s["extent"]
                if any(x != x or x in (float("inf"), float("-inf")) for x in e) or e[0] >= e[2] or e[1] >= e[3]:
                    self.fail("bad_value", "alan sınırının en küçüğü en büyüğünden küçük ve sonlu olmalı")
            if s["kind"] == "postgis":
                # docs/adr/0505: a database's address, no password in it.
                if not s["path"].startswith(("postgresql://", "postgres://")):
                    self.fail("bad_value", f"“{s['path']}” bir veritabanı adresi değil")
                rest = s["path"].split("://", 1)[1]
                authority, _, tail = rest.partition("/")
                user, at, _ = authority.rpartition("@")
                if (at and ":" in user) or any(kv.split("=")[0].lower() == "password"
                                               for kv in tail.partition("?")[2].split("&") if kv):
                    self.fail("bad_value", "adreste parola var; parola projeye yazılmaz")
                if "relative" in s:
                    self.fail("bad_value", "veritabanının göreli yolu olmaz")
                if "extent" in s:
                    self.fail("bad_value", "veritabanı tablosunun alan sınırı henüz olmaz")
            elif not (s["path"].startswith("/") or s["path"][1:3] == ":\\"):
                self.fail("bad_value", f"“{s['path']}” mutlak bir yol değil")
            elif "relative" in s:
                # docs/adr/0506: from the project file's folder, parts by "/", ".." only at the start.
                r, up = s["relative"], True
                if not r or len(r) > 4096 or "\0" in r or r.startswith("/") or "\\" in r or r[1:2] == ":":
                    self.fail("bad_value", f"“{r}” göreli bir yol değil")
                for part in r.split("/"):
                    if part in ("", "."):
                        self.fail("bad_value", f"“{r}” boş ya da . parçası taşıyor")
                    if part == "..":
                        if not up:
                            self.fail("bad_value", f"“{r}” ortasında .. taşıyor")
                    else:
                        up = False
                if up:
                    self.fail("bad_value", f"“{r}” bir dosyayı göstermiyor")
            if not s["table"].strip():
                self.fail("bad_value", "kaynağın tablosu boş")
            if s["layer"] in layers:
                self.fail("bad_value", f"“{s['layer']}” katmanı iki kaynağa bağlı")
            layers.add(s["layer"])
            for k, what in (("revision", "sürümü"), ("digest", "katmanın özeti")):
                if len(s[k]) != 64 or any(c not in "0123456789abcdef" for c in s[k]):
                    self.fail("bad_value", f"kaynağın {what} 64 küçük onaltılı hane değil")
        return lst

    # The project's coordinate systems and datum choices (schema 13, spec §6.4.1, docs/adr/0168).

    def three(self, v):
        a = self.array(self.float)(v)
        if len(a) != 3:
            self.fail("bad_value", f"3 sayı olmalı, {len(a)} var")
        return a

    def helmert(self, v):
        h = self.fields(
            {
                "scale": (self.float, True),
                "accuracy": (self.float, False),
                "rotation": (self.three, True),
                "convention": (self.enum(("positionVector", "coordinateFrame")), True),
                "translation": (self.three, True),
            }
        )(v)
        return {k: h[k] for k in ("translation", "rotation", "scale", "convention", "accuracy") if k in h}

    def custom_datum(self, v):
        ellipsoid = self.fields({"name": (self.text, True), "semiMajor": (self.float, True), "inverseFlattening": (self.float, True)})
        d = self.fields({"name": (self.text, True), "toWgs84": (self.helmert, False), "ellipsoid": (ellipsoid, True)})(v)
        e = d["ellipsoid"]
        out = {"name": d["name"], "ellipsoid": {"name": e["name"], "semiMajor": e["semiMajor"], "inverseFlattening": e["inverseFlattening"]}}
        if "toWgs84" in d:
            out["toWgs84"] = d["toWgs84"]
        return out

    def crs_plane(self, v):
        similarity = ("east", "north", "rotation", "scale")
        table = {"kind": (self.enum(("similarity", "affine")), True), **{k: (self.float, False) for k in "abcdef"},
                 **{k: (self.float, False) for k in similarity}}
        p = self.fields(table)(v)
        affine = p["kind"] == "affine"
        if any(k in p for k in (similarity if affine else tuple("abcdef"))):
            self.fail("unknown_field", "düzlem dönüşümünde türünün olmayan bir alanı var")
        for k in (tuple("abcdef") if affine else similarity):
            if k not in p:
                self.path.append(k)
                self.fail("missing_field", "zorunlu alan yok")
        return {"kind": p["kind"], **{k: p[k] for k in (tuple("abcdef") if affine else similarity)}}

    def crs_base(self, v):
        b = self.fields({"srid": (self.uint(32), False), "definition": (self.crs_definition_raw, False)})(v)
        return {k: b[k] for k in ("srid", "definition") if k in b}

    def crs_system(self, v):
        allowed = {
            "tm": ("kind", "datum", "customDatum", "latitudeOfOrigin", "centralMeridian", "scaleFactor", "falseEasting", "falseNorthing"),
            "geographic": ("kind", "datum", "customDatum"),
            "local": ("kind", "base", "plane"),
        }
        s = self.fields(
            {
                "kind": (self.enum(("tm", "geographic", "local")), True),
                "datum": (self.enum(REGISTRY_DATUMS), False),
                "customDatum": (self.custom_datum, False),
                "latitudeOfOrigin": (self.float, False),
                "centralMeridian": (self.float, False),
                "scaleFactor": (self.float, False),
                "falseEasting": (self.float, False),
                "falseNorthing": (self.float, False),
                "base": (self.crs_base, False),
                "plane": (self.crs_plane, False),
            }
        )(v)
        kind = s["kind"]
        stray = [k for k in s if k not in allowed[kind]]
        if stray:
            self.path.append(stray[0])
            self.fail("unknown_field", f"“{kind}” sisteminde bu alan olmaz")
        required = {"tm": ("centralMeridian", "scaleFactor", "falseEasting", "falseNorthing"), "geographic": (), "local": ("base", "plane")}[kind]
        for k in required:
            if k not in s:
                self.path.append(k)
                self.fail("missing_field", "zorunlu alan yok")
        return {"kind": kind, **{k: s[k] for k in allowed[kind][1:] if k in s}}

    def crs_definition_raw(self, v):
        d = self.fields({"name": (self.text, True), "system": (self.crs_system, True)})(v)
        return {"name": d["name"], "system": d["system"]}

    def crs_definition(self, v):
        d = self.crs_definition_raw(v)
        problem = crs_problem(d)
        if problem:
            self.fail("bad_value", problem)
        return d

    def datum_transform(self, v):
        grid = self.fields({"id": (self.text, True), "file": (self.text, True), "size": (self.uint(64), True), "accuracy": (self.float, False)})
        t = self.fields({"to": (self.enum(REGISTRY_DATUMS), True), "from": (self.enum(REGISTRY_DATUMS), True), "grid": (grid, False),
                         "name": (self.text, True), "helmert": (self.helmert, False)})(v)
        out = {"from": t["from"], "to": t["to"], "name": t["name"]}
        if "helmert" in t:
            out["helmert"] = t["helmert"]
        if "grid" in t:
            g = t["grid"]
            out["grid"] = {k: g[k] for k in ("id", "file", "size", "accuracy") if k in g}
        return out

    def datum_transforms(self, v):
        all_ = self.array(self.datum_transform)(v)
        problem = choices_problem(all_)
        if problem:
            self.fail("bad_value", problem)
        return all_

    def layer_snap_(self, v):
        """A layer's own snapping (schema 10): exactly one of `off` (true only) and a non-empty list of known,
        distinct kinds."""
        s = self.fields({"off": (self.bool, False), "kinds": (self.array(self.text), False)})(v)
        if s.get("off") is False:
            self.fail("bad_value", "off yalnız true yazılır")
        if ("off" in s) == ("kinds" in s):
            self.fail("bad_value", "katmanın keneti ya off ya kinds taşır, tam biri")
        kinds = s.get("kinds", [])
        if "kinds" in s and not kinds:
            self.fail("bad_value", "kenet türleri boş olamaz")
        for i, k in enumerate(kinds):
            if k not in LAYER_SNAP_KINDS:
                self.fail("bad_value", f"bilinmeyen kenet türü: {k}")
            if k in kinds[:i]:
                self.fail("bad_value", f"kenet türü iki kez yazılmış: {k}")
        return s

    def layer_style(self, v):
        return self.fields(
            {
                "fill": (self.text, False),
                "color": (self.text, True),
                "label": (self.label_style, False),
                **({"labels": (self.layer_labels_, False)} if self.labels else {}),
                "point": (self.fields({"size": (self.float, True), "symbol": (self.enum(("ring", "cross", "triangle")), True)}), False),
                "lineType": (self.enum(("continuous", "dashed", "dashdot", "dotted")), True),
                "renderer": (self.not_null, False),
                "lineWeight": (self.float, True),
                "pickInterior": (self.bool, False),
                **({"linePattern": (self.text, False)} if self.patterns else {}),
            }
        )(v)

    def line_type_scale_(self, v):
        """The project's line type scale (schema 56, docs/adr/0313 §3): above 0, at most 1000, never 1 (its absence)."""
        self.float(v)
        if not (0.0 < v <= 1000.0) or v == 1.0:
            self.fail("bad_value", "çizgi tipi ölçeği 0'dan büyük ve en çok 1000 olmalı; 1 yazılmaz")
        return v

    def hatch_patterns_(self, v):
        """The project's own hatch patterns (schema 71, docs/adr/0331 §1): a name trimmed, not empty, without a comma, at
        most 64 letters, once (case aside); 1 to 64 families, each at most 16 dashes not all 0, its numbers finite and
        at most 10⁶ in size, its lines' distance not 0; the unit mm, inch or drawing; an empty list is not written."""
        family = self.fields({"angle": (self.float, True), "origin": (self.pair, True), "offset": (self.pair, True),
                              "dashes": (self.array(self.float), False)})
        read = self.fields({"name": (self.text, True), "description": (self.text, False), "unit": (self.enum(("mm", "inch", "drawing")), True),
                            "lines": (self.array(family), not self.hatch_tiles), "source": (self.text, False),
                            # The extension `kentos.hatch-tiles` (ADR 9388): a tile pattern, its tile and no families.
                            **({"tile": (self.pattern_tile, False)} if self.hatch_tiles else {}),
                            # The extension `kentos.hatch-pattern-categories` (ADR 9389): its category, a path by /.
                            **({"category": (self.text, False)} if self.pattern_categories else {})})
        all_ = self.array(read)(v)
        if not all_:
            self.fail("bad_value", "boş liste yazılmaz; tarama deseni yoksa alan hiç yazılmaz")
        seen = set()
        fits = lambda x: math.isfinite(x) and abs(x) <= MAX_PATTERN_SIZE  # noqa: E731
        for d in all_:
            name = d["name"]
            if not name or name != name.strip() or "," in name or len(name) > MAX_PATTERN_NAME:
                self.fail("bad_value", f"“{name}” bir tarama deseni adı olamaz")
            if name.lower() in seen:
                self.fail("bad_value", f"“{name}” tarama deseni iki kez var")
            seen.add(name.lower())
            if "description" in d and not d["description"]:
                self.fail("bad_value", "boş açıklama yazılmaz")
            c = d.get("category")
            if c is not None and (len(c) > 100 or any(not p or p != p.strip() for p in c.split("/"))):
                self.fail("bad_value", f"“{name}” tarama deseninin kategorisi geçersiz")
            if "tile" in d:
                if "lines" in d:
                    self.fail("bad_value", f"“{name}” karolu tarama deseninin çizgi ailesi olmaz")
                continue
            if "lines" not in d:
                self.fail("bad_value", f"“{name}” tarama deseninin çizgi ailesi yok")
            if not 1 <= len(d["lines"]) <= MAX_PATTERN_LINES:
                self.fail("bad_value", f"“{name}” tarama deseninin ailesi en az 1, en çok {MAX_PATTERN_LINES} olur")
            for l in d["lines"]:
                dashes = l.get("dashes", [])
                if len(dashes) > MAX_PATTERN_DASHES or not all(fits(x) for x in [l["angle"], *l["origin"], *l["offset"], *dashes]):
                    self.fail("bad_value", f"“{name}” tarama deseninin bir ailesi geçersiz")
                if l["offset"][1] == 0.0 or (dashes and all(x == 0.0 for x in dashes)):
                    self.fail("bad_value", f"“{name}” tarama deseninin bir ailesi çizmiyor")
        return all_

    def line_types_(self, v):
        """The project's line types (schema 56, docs/adr/0313 §1): a name trimmed, not empty, once (case aside); at most
        12 elements, a text or a shape of length 0, the first that draws not a gap; the unit paper or drawing; an empty
        list is not written."""
        place = {"scale": (self.float, False), "rotation": (self.float, False), "absolute": (self.bool, False),
                 "upright": (self.bool, False), "x": (self.float, False), "y": (self.float, False)}
        element = self.fields({
            "length": (self.float, True),
            "text": (self.fields({"text": (self.text, True), "style": (self.text, True), **place}), False),
            "shape": (self.fields({"name": (self.text, True), "file": (self.text, True), **place}), False),
        })
        read = self.fields({"name": (self.text, True), "description": (self.text, False), "elements": (self.array(element), True),
                            "unit": (self.enum(("paper", "drawing")), True), "source": (self.text, False)})
        all_ = self.array(read)(v)
        if not all_:
            self.fail("bad_value", "boş liste yazılmaz; çizgi tipi yoksa alan hiç yazılmaz")
        seen = set()
        for t in all_:
            name = t["name"]
            if not name or name != name.strip():
                self.fail("bad_value", f"“{name}” bir çizgi tipi adı olamaz")
            if name.lower() in seen:
                self.fail("bad_value", f"“{name}” çizgi tipi iki kez var")
            seen.add(name.lower())
            els = t["elements"]
            most = MOST_STORED_PATTERN_ELEMENTS if self.long_patterns else MOST_PATTERN_ELEMENTS
            if len(els) > most:
                self.fail("bad_value", f"“{name}” çizgi tipinin deseni en çok {most} öğe olur")
            for e in els:
                if ("text" in e or "shape" in e) and e["length"] != 0.0:
                    self.fail("bad_value", f"“{name}” çizgi tipinde yazı ya da şeklin uzunluğu 0 olmalı")
                for c in (e.get("text"), e.get("shape")):
                    if c is not None and c.get("scale", 1.0) <= 0.0:
                        self.fail("bad_value", f"“{name}” çizgi tipinde bir yazının ya da şeklin ölçeği 0'dan büyük olmalı")
            drawn = [e["length"] for e in els if "text" not in e and "shape" not in e]
            if drawn and drawn[0] < 0.0:
                self.fail("bad_value", f"“{name}” çizgi tipinin deseni bir çizgi ya da noktayla başlamalı")
        return all_

    def label_style(self, v):
        engine = {}
        if self.labels:
            # The label engine's fields (schema 36, docs/adr/0212 §2).
            engine = {
                "text": (self.text, False),
                "color": (self.text, False),
                "italic": (self.bool, False),
                "align": (self.enum(("left", "center", "right")), False),
                "point": (self.enum(("around", "center")), False),
                "line": (self.enum(("parallel", "curved", "horizontal", "contour")), False),
                "area": (self.enum(("horizontal", "free", "perimeter", "boundary", "parcel", "corner")), False),
                "position": (self.enum(("on", "above", "below", "sides")), False),
                "distance": (self.float, False),
                "repeat": (self.float, False),
                "maxAngle": (self.float, False),
                "curved": (self.bool, False),
                "mergeLines": (self.bool, False),
                "inside": (self.bool, False),
                "outside": (self.bool, False),
                "halo": (self.fields({"width": (self.float, True), "color": (self.text, False)}), False),
                "background": (
                    self.fields({"shape": (self.enum(("rect", "round", "ellipse")), True), "fill": (self.text, False), "stroke": (self.text, False), "padding": (self.float, False)}),
                    False,
                ),
                "shadow": (self.fields({"dx": (self.float, True), "dy": (self.float, True), "color": (self.text, False), "opacity": (self.float, False)}), False),
                "callout": (
                    self.fields({"kind": (self.enum(("straight", "manhattan")), True), "color": (self.text, False), "width": (self.float, False), "minLength": (self.float, False)}),
                    False,
                ),
                "stack": (self.fields({"mode": (self.enum(("ifNeeded", "always")), True), "chars": (self.uint(32), True), "at": (self.text, False)}), False),
                "abbreviate": (
                    self.fields({"always": (self.bool, False), "words": (self.array(self.fields({"word": (self.text, True), "short": (self.text, True)})), True)}),
                    False,
                ),
                "shrink": (self.float, False),
                "priority": (self.uint(8), False),
                "overlap": (self.enum(("never", "ifNeeded", "always")), False),
                "duplicates": (self.float, False),
            }
        s = self.fields(
            {
                "ink": (self.enum(("fg", "fg-dim", "label")), False),
                "grow": (self.float, False),
                "size": (self.float, True),
                "weight": (self.uint(16), False),
                "maxSize": (self.float, False),
                "maxScale": (self.float, False),
                "minScale": (self.float, False),
                "template": (self.text, False),
                "placement": (self.enum(("center", "corner", "beside", "along")), True),
                "minFeaturePx": (self.float, False),
                **engine,
            }
        )(v)
        # The old fields keep the old readers' leniency; a schema 36 style is checked whole.
        if self.labels:
            p = label_style_problem(s)
            if p:
                self.fail("bad_value", p)
        return s

    # Schema 36's labelling (docs/adr/0212 §2): read field by field, then checked by the contract's rule.

    def layer_labels_(self, v):
        cls = self.fields({"name": (self.text, True), "when": (self.text, False), "style": (self.label_style, True)})
        l = self.fields(
            {
                "mode": (self.enum(("single", "rules", "off")), True),
                "classes": (self.array(cls), False),
                "obstacle": (self.fields({"kind": (self.enum(("interior", "boundary")), False), "weight": (self.uint(8), True)}), False),
            }
        )(v)
        if "classes" in l and not l["classes"]:
            self.fail("bad_value", "sınıf listesi boş; boş liste yazılmaz")
        p = layer_labels_problem(l)
        if p:
            self.fail("bad_value", p)
        return l

    def label_pins_(self, v):
        pins = self.array(self.fields({"at": (self.point, False), "class": (self.text, False), "hidden": (self.bool, False), "rotation": (self.float, False)}))(v)
        if not pins:
            self.fail("bad_value", "etiket iğneleri boş; boş liste yazılmaz")
        p = pins_problem(pins)
        if p:
            self.fail("bad_value", p)
        return pins

    def uid(self, v):
        text = self.id16(v)
        if text in self.seen:
            self.fail("duplicate_uid", f"kalıcı kimlik {text} iki nesnede var")
        self.seen.add(text)
        self.uids.append(text)
        return text

    def entity(self, v):
        if type(v) is not dict:
            self.fail("wrong_type", "nesne tek anahtarlı bir harita olmalı")
        if len(v) != 1:
            self.fail("bad_value", f"nesne haritasında tek anahtar (tür) olmalı, {len(v)} var")
        ((kind, body),) = v.items()
        if kind not in ENTITY_KINDS or (kind == "insert" and not self.blocks) or (kind == "leader" and not self.leaders) or (kind == "table" and not self.tables) or (kind == "image" and not self.images) or (kind == "raster" and not self.rasters) or (kind == "pointcloud" and not self.point_clouds) or (kind == "nurbs" and not self.nurbs) or (kind == "record" and not self.forms) or (kind == "wall" and not self.walls) or (kind == "opening" and not self.openings) or (kind == "space" and not self.spaces) or (kind in ARCH_ELEMENTS and not self.arch_elements) or (kind == "tag" and not self.tags) or (kind == "viewmark" and not self.viewmarks) or (kind == "slab" and not self.slabs) or (kind == "beam" and not self.beams) or (kind == "roof" and not self.roofs) or (kind == "railing" and not self.railing_objects) or (kind == "mass" and not self.module_data):
            self.path.append(kind)
            self.fail("unknown_kind", f"“{kind}” nesne türü bilinmiyor")
        # A block definition holds no table (docs/adr/0184 §1).
        if kind == "table" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında tablo olamaz")
        # Nor a picture (docs/adr/0192 §1).
        if kind == "image" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında resim olamaz")
        # Nor a raster (docs/adr/0204 §2).
        if kind == "raster" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında raster olamaz")
        # Nor a point cloud (docs/adr/0207 §3).
        if kind == "pointcloud" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında nokta bulutu olamaz")
        # Nor a wall (docs/adr/0339 §4).
        if kind == "wall" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında duvar olamaz")
        # Nor a grid, a column, a stair or a ramp (docs/adr/0343 §1).
        if kind in ARCH_ELEMENTS and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında aks, kolon, merdiven ya da rampa olamaz")
        # Nor a tag: its object is the drawing's (docs/adr/0344 §1).
        if kind == "tag" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında etiket olamaz")
        # Nor a view mark: its target is the project's (docs/adr/0345 §1).
        if kind == "viewmark" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında görünüm işareti olamaz")
        # Nor a slab: its walls are the drawing's (docs/adr/0722 §1).
        if kind == "slab" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında döşeme olamaz")
        # Nor a beam: it hangs from the drawing's storeys and slabs (docs/adr/8041 §1).
        if kind == "beam" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında kiriş olamaz")
        # Nor a roof: it stands on the drawing's storeys (docs/adr/8044 §1).
        if kind == "roof" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında çatı olamaz")
        # Nor a railing: it stands on the drawing's storeys (docs/adr/8045 §3).
        if kind == "railing" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında korkuluk olamaz")
        # Nor a mass: it stands on the drawing's storeys (docs/adr/8178).
        if kind == "mass" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında kütle olamaz")
        if kind == "mass" and self.arch_version < ARCH_WITH_MASSES:
            self.path.append(kind)
            self.fail("unknown_field", "kütle mimari veri sürümü 45 gerektirir")
        # Nor a space: its walls are the drawing's (docs/adr/0342 §1).
        if kind == "space" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında mahal olamaz")
        # Nor an opening: its wall is the drawing's (docs/adr/0341 §1).
        if kind == "opening" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında açıklık olamaz")
        # Nor a record without a geometry (docs/adr/0410 §2).
        if kind == "record" and self.inside is not None:
            self.path.append(kind)
            self.fail("bad_value", "blok tanımında geometrisiz kayıt olamaz")
        table = dict(self.common())
        table.update(ENTITY_KINDS[kind](self))
        # The extension `kentos.xyz` (ADR 9407 decision 18): the plane's Z, a spline's and a NURBS curve's Zs.
        if self.xyz:
            table.update(xyz_fields(self, kind))
        self.path.append(kind)
        try:
            fields = self.fields(table)(body)
            # One way to write an insert: its y factor only when it is not the x one (docs/adr/0315 §3).
            if kind == "insert" and fields.get("yScale") == fields["scale"]:
                self.path.append("yScale")
                self.fail("bad_value", "y ölçeği x ölçeğine eşitse yazılmaz")
            if kind in ("polyline", "polygon"):
                self.same_length(fields)
            if kind == "polyline":
                self.polyline_extras_rules(fields)
                if "spaceSeparator" in fields:
                    self.space_separator_rules(fields)
            if kind == "nurbs":
                self.nurbs_rules(fields)
            if kind in CURVE_ZS:
                self.curve_zs_rules(kind, fields)
            if kind == "wall":
                self.wall_rules(fields)
            if kind == "opening":
                self.opening_rules(fields)
            if kind == "space":
                self.space_rules(fields)
            if kind in ARCH_ELEMENTS:
                self.arch_element_rules(kind, fields[kind])
            self.look_rules(fields)
            if "wipeout" in fields and kind != "polygon":
                self.path.append("wipeout")
                self.fail("bad_value", f"maske yalnız alanda olur; bu nesne bir {kind}")
            # A symbol's own size and turn: a point's with its own symbol (ADR 9377).
            if "symbolPlace" in fields and (kind != "point" or "symbol" not in fields):
                self.path.append("symbolPlace")
                self.fail("bad_value", "sembolün kendi boyu ve dönüşü yalnız kendi sembolü olan noktada olur")
            if "symbolOf" in fields and (kind != "point" or "symbol" not in fields):
                self.path.append("symbolOf")
                self.fail("bad_value", "sembolün bağlı nesnesi yalnız kendi sembolü olan noktada olur")
            # A background: a hatch's, `#RRGGBB` in capitals (ADR 9382).
            if "background" in fields and (kind != "hatch" or not re.fullmatch(r"#[0-9A-F]{6}", fields["background"])):
                self.path.append("background")
                self.fail("bad_value", "arka plan yalnız taramada olur ve #RRGGBB biçiminde büyük harfli bir renktir")
            # A zoning plan's part is of a kind that can be it (ADR 9255).
            if "planPart" in fields and kind not in PLAN_PARTS[fields["planPart"]]:
                self.path.append("planPart")
                self.fail("bad_value", f"imar planında “{fields['planPart']}” bir {kind} olamaz")
            if kind == "dimension":
                self.dimension_rules(fields)
            # A scale never comes without its object; from schema 257 an object alone is a point's name (docs/adr/9314).
            if kind == "text" and ("labelScale" in fields and "labelOf" not in fields
                                   or "labelOf" in fields and "labelScale" not in fields and not self.name_links):
                self.path.append("labelOf" if "labelOf" in fields else "labelScale")
                self.fail("bad_value", "bağlı yazının nesnesi ve ölçeği birlikte verilir")
            if kind == "text" and "runs" in fields:
                self.path.append("runs")
                self.runs_rules(fields["text"], fields["runs"])
                self.path.pop()
            if kind == "text" and "layout" in fields:
                self.path.append("layout")
                self.layout_rules(fields["layout"], "boxWidth" in fields)
                self.path.pop()
            # A leader with content blocks has no note (docs/adr/0326 §2).
            if kind == "leader" and "blocks" in fields and "text" in fields:
                self.path.append("blocks")
                self.fail("bad_value", "blok içerikli kılavuzun notu olmaz")
            if kind == "text" and "fields" in fields:
                self.path.append("fields")
                self.text_fields_rules(fields["text"], fields["fields"])
                self.path.pop()
            # A text along a curve or linked to an object is not annotative (docs/adr/0323 §1).
            if kind == "text" and "annotative" in fields and ("path" in fields or "labelOf" in fields):
                self.path.append("annotative")
                self.fail("bad_value", "eğri boyunca ve nesneye bağlı yazı ölçekli olamaz")
            # A solid or gradient hatch has no pattern to scale (docs/adr/0331 §3).
            if kind == "hatch" and "annotative" in fields and fields["pattern"]["type"] in ("solid", "gradient"):
                self.path.append("annotative")
                self.fail("bad_value", "dolu ve degrade tarama ölçekli olamaz")
            if kind == "text" and "path" in fields:
                self.path.append("path")
                self.text_path_rules(fields)
                self.path.pop()
            if kind == "table":
                self.table_sources(fields)
                self.table_rules(fields)
            if kind == "image":
                self.image_rules(fields)
            if kind == "raster":
                self.raster_rules(fields)
            if kind == "pointcloud":
                self.cloud_rules(fields)
            # Bold, italic and a slant need a typeface (docs/adr/0183 §2); a table's face is a text's.
            if kind in ("text", "table") and "font" not in fields and any(k in fields for k in ("bold", "italic", "oblique")):
                self.path.append(next(k for k in ("textStyle", "bold", "italic", "oblique") if k in fields))
                self.fail("bad_value", "Kalın, eğik ve yatık yazı bir yazı tipiyle olur; yazının yazı tipi yok")
            # The drawing's own insert names a definition read before it (`blocks` comes before `entities`).
            if kind == "insert" and self.inside is None and fields["block"] not in self.index:
                self.path.append("block")
                self.fail("unknown_block", "yerleştirilen blok çizimde tanımlı değil")
            if kind == "insert" and self.inside is None:
                self.values_rule(fields, self.dynamics.get(fields["block"]))
                self.places_rule(fields, self.movable.get(fields["block"], set()))
        finally:
            self.path.pop()
        # An opening's map is its own fields, as the contract's JSON has them (docs/adr/0341 §1).
        if kind == "opening":
            fields = {**{k: v for k, v in fields.items() if k != "opening"}, **fields["opening"]}
        if kind == "space":
            fields = {**{k: v for k, v in fields.items() if k != "space"}, **fields["space"]}
        if kind in ARCH_ELEMENTS or kind in ("tag", "viewmark", "slab", "beam", "roof", "railing", "mass"):
            fields = {**{k: v for k, v in fields.items() if k != kind}, **fields[kind]}
        if self.inside is None:
            fields.pop("uid")
            return {"kind": kind, "id": len(self.uids), **fields}
        self.inside += 1
        return {"kind": kind, "id": self.inside, **fields}

    # Blocks (§6.9, docs/adr/0144).

    def definitions(self, v):
        if type(v) is list and not v:
            self.fail("bad_value", "blok listesi boş; tanımı olmayan çizimde alan yazılmaz")
        blocks = self.array(self.definition)(v)
        self.check_blocks(blocks)
        self.index = {b["id"]: i for i, b in enumerate(blocks)}
        self.movable = {b["id"]: {a["tag"] for a in b.get("attributes", []) if a.get("movable")} for b in blocks}
        self.dynamics = {b["id"]: b.get("dynamic") for b in blocks}
        return blocks

    def definition(self, v):
        def content(x):
            self.inside = 0
            try:
                return self.array(self.entity)(x)
            finally:
                self.inside = None

        def attributes(x):
            if type(x) is list and not x:
                self.fail("bad_value", "öznitelik listesi boş; öznitelik tanımı yoksa alan yazılmaz")
            return self.array(self.attribute)(x)

        d = self.fields(
            {
                "id": (self.id16, True),
                "base": (self.point, True),
                "name": (self.text, True),
                "entities": (content, True),
                "attributes": (attributes, False),
                "description": (self.text, False),
                # The unit it is drawn in (schema 57, docs/adr/0315 §4).
                **({"units": (self.enum(("mm", "cm", "m", "in", "ft", "unitless")), False)} if self.block_extras else {}),
                # Its library card (schema 58, docs/adr/0317 §4).
                **({"card": (self.card, False)} if self.block_cards else {}),
                # Its parameters and actions (schema 59, docs/adr/0318).
                **({"dynamic": (self.dynamic, False)} if self.dynamic_blocks else {}),
                # Its external reference source (schema 83, docs/adr/0348 §1).
                **({"xref": (self.xref, False)} if self.xrefs else {}),
            }
        )(v)
        if "xref" in d and "objects" in d["xref"] and len(d["xref"]["objects"]) != len(d["entities"]):
            self.fail("bad_value", f"dış başvurunun {len(d['xref']['objects'])} nesne kimliği var, tanımının {len(d['entities'])} nesnesi")
        return {k: d[k] for k in ("id", "name", "base", "entities", "attributes", "description", "units", "card", "dynamic", "xref") if k in d}

    def xref(self, v):
        """An external reference's source (docs/adr/0348 §1): its path, relative path, kind, digest, unloaded, layer group
        and parent; a default is not written (`attach`, `unloaded` false)."""
        def filled(x):
            t = self.text(x)
            if not t.strip():
                self.fail("bad_value", "boş olamaz")
            return t

        def digest(x):
            t = self.text(x)
            if len(t) != 64 or any(c not in "0123456789abcdef" for c in t):
                self.fail("bad_value", "dış başvurunun özeti 64 küçük onaltılık rakam olmalı")
            return t

        def uuid_text(x):
            t = self.text(x)
            if not re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", t):
                self.fail("bad_value", "bir blok kimliği değil")
            return t

        def nonempty_uids(x):
            out = self.array(uuid_text)(x)
            if not out:
                self.fail("bad_value", "boş liste yazılmaz")
            return out

        def page(x):
            n = self.uint(32)(x)
            if n == 0:
                self.fail("bad_value", "PDF'in sayfası 1'den başlar")
            return n

        def underlay(x):
            # A PDF underlay's look (schema 85, docs/adr/0351 §2): a field at its default not written, nor a look that
            # changes nothing.
            def fade(f):
                n = self.uint(8)(f)
                if not 1 <= n <= MAX_UNDERLAY_FADE:
                    self.fail("bad_value", f"soldurma 1…{MAX_UNDERLAY_FADE} olmalı (0 yazılmaz)")
                return n

            def no_plot(p):
                if self.bool(p) is not False:
                    self.fail("bad_value", "plot yalnız false yazılır; yazdırılan altlıkta alan yoktur")
                return False

            out = self.fields({"fade": (fade, False), "monochrome": (self.only_true, False), "plot": (no_plot, False)})(x)
            if not out:
                self.fail("bad_value", "değişmeyen altlık görünüşü yazılmaz")
            return out

        out = self.fields({"path": (filled, True), "relative": (filled, False), "kind": (self.enum(("overlay",)), False),
                           "digest": (digest, True), "unloaded": (self.only_true, False), "group": (filled, False),
                           "parent": (uuid_text, False), "objects": (nonempty_uids, False),
                           **({"page": (page, False), "underlay": (underlay, False)} if self.clipping else {})})(v)
        if "underlay" in out and "page" not in out:
            self.fail("bad_value", "sayfası olmayan dış başvurunun altlık görünüşü olmaz")
        return out

    def insert_clipping(self, v):
        """An insert's clipping (schema 85, docs/adr/0351 §1): its corners in the definition, three or more, with an
        area; `inverted` only true, `frame` only show or plot."""
        out = self.fields({"boundary": (self.array(self.jpoint), True), "inverted": (self.only_true, False),
                           "frame": (self.enum(("show", "plot")), False)})(v)
        ring = [(p["x"], p["y"]) for p in out["boundary"]]
        if len(ring) < 3:
            self.fail("bad_value", "kırpma sınırı en az üç köşeli olmalı")
        if len(ring) > MAX_CLIPPING_CORNERS:
            self.fail("bad_value", f"kırpma sınırı en çok {MAX_CLIPPING_CORNERS} köşeli olabilir")
        n = len(ring)
        if sum(ring[i][0] * ring[(i + 1) % n][1] - ring[(i + 1) % n][0] * ring[i][1] for i in range(n)) == 0.0:
            self.fail("bad_value", "kırpma sınırının alanı yok")
        return out

    # Dynamic blocks (schema 59, docs/adr/0318): the part is the contract's JSON, points as {x, y}, numbers floats,
    # ids whole numbers, a field at its default (an empty list, a free rule) not written.

    def jpoint(self, v):
        return self.fields({"x": (self.float, True), "y": (self.float, True)})(v)

    def ids(self, v):
        return self.array(self.uint(32))(v)

    def rule(self, v):
        def floats(x):
            if type(x) is list and not x:
                self.fail("bad_value", "boş liste yazılmaz")
            return self.array(self.float)(x)

        r = self.fields({"min": (self.float, False), "max": (self.float, False), "step": (self.float, False),
                         "list": (floats, False), "expression": (self.text, False)})(v)
        if not r:
            self.fail("bad_value", "serbest kural yazılmaz")
        return r

    def dynamic(self, v):
        def kinded(kinds):
            def check(x):
                if type(x) is not dict:
                    self.fail("wrong_type", "harita olmalı")
                kind = x.get("kind")
                if kind not in kinds:
                    self.path.append("kind")
                    self.fail("bad_value", f"“{kind}” bilinmiyor ({', '.join(kinds)})")
                return {"kind": kind, **self.fields({"kind": (self.text, True), **kinds[kind]})(x)}
            return check

        def states(x):
            def state(s):
                def hidden(h):
                    if type(h) is list and not h:
                        self.fail("bad_value", "boş liste yazılmaz")
                    return self.ids(h)
                return self.fields({"name": (self.text, True), "hidden": (hidden, False)})(s)
            return self.array(state)(x)

        def rows(x):
            def row(r):
                def values(m):
                    if type(m) is not dict:
                        self.fail("wrong_type", "harita olmalı")
                    return {k: self.at(k, self.json_value, x) for k, x in m.items()}
                return self.fields({"label": (self.text, True), "values": (values, True)})(r)
            return self.array(row)(x)

        rule = {"rule": (self.rule, False)}
        parameters = {
            "linear": {"name": (self.text, True), "from": (self.jpoint, True), "to": (self.jpoint, True), **rule},
            "polar": {"name": (self.text, True), "from": (self.jpoint, True), "to": (self.jpoint, True), **rule},
            "angle": {"name": (self.text, True), "center": (self.jpoint, True), "base": (self.float, True), **rule},
            "point": {"name": (self.text, True), "at": (self.jpoint, True)},
            "flip": {"name": (self.text, True), "a": (self.jpoint, True), "b": (self.jpoint, True)},
            "visibility": {"name": (self.text, True), "states": (states, True)},
            "lookup": {"name": (self.text, True), "rows": (rows, True)},
        }
        acts = {"parameter": (self.text, True), "pieces": (self.ids, True)}
        actions = {
            "move": acts, "scale": acts, "rotate": acts, "flip": acts,
            "stretch": {**acts, "min": (self.jpoint, True), "max": (self.jpoint, True)},
            "array": {**acts, "spacing": (self.float, True)},
        }

        def action_list(x):
            if type(x) is list and not x:
                self.fail("bad_value", "boş eylem listesi yazılmaz")
            return self.array(kinded(actions))(x)

        fields = {"parameters": (self.array(kinded(parameters)), True), "actions": (action_list, False)}
        if self.block_parameter_groups:
            def groups(x):
                if type(x) is list and not x:
                    self.fail("bad_value", "boş parametre grubu listesi yazılmaz")
                return self.array(self.fields({"name": (self.text, True), "parameters": (self.array(self.text), True)}))(x)
            fields["parameterGroups"] = (groups, False)
        if self.block_type_values:
            fields["typeParameters"] = (self.array(self.text), False)
            def common_values(x):
                if type(x) is not dict or not x:
                    self.fail("bad_value", "tip değerleri boş olmayan harita olmalı")
                return {name: self.json_value(value) for name, value in x.items()}
            fields["typeValues"] = (common_values, False)
        return self.fields(fields)(v)

    def json_value(self, v):
        """A parameter's value in the JSON form: true or false, a float, a text or a point {x, y}."""
        if type(v) in (bool, float, str):
            return v
        if type(v) is dict:
            return self.jpoint(v)
        self.fail("wrong_type", "değer true/false, float, metin ya da {x, y} noktası olmalı")

    def param_values(self, v):
        """An insert's parameter values (schema 59): name → true/false, a float, a text or a point [x, y]; not empty."""
        if type(v) is not dict:
            self.fail("wrong_type", "harita olmalı")
        if not v:
            self.fail("bad_value", "boş parametre değerleri yazılmaz")
        out = {}
        for k, x in v.items():
            self.path.append(k)
            if type(x) in (bool, float, str):
                out[k] = x
            elif type(x) is list:
                out[k] = self.point(x)
            else:
                self.fail("wrong_type", "değer true/false, float, metin ya da [x, y] olmalı")
            self.path.pop()
        return out

    def values_rule(self, fields, dynamic):
        """An insert's values only for its block's parameters, each one of its (docs/adr/0318 §3)."""
        values = fields.get("parameters")
        if values is None:
            return
        problem = "blok dinamik değil" if dynamic is None else values_problem(dynamic, values)
        if problem:
            self.path.append("parameters")
            self.fail("bad_value", f"parametre değerleri: {problem}")

    def block_element(self, v):
        types = {
            "furniture": ("BED", "CHAIR", "DESK", "FILECABINET", "SHELF", "SOFA", "TABLE", "TECHNICALCABINET"),
            "sanitaryTerminal": ("BATH", "BIDET", "CISTERN", "SANITARYFOUNTAIN", "SHOWER", "SINK", "TOILETPAN", "URINAL", "WASHHANDBASIN", "WCSEAT"),
            "transportElement": ("CRANEWAY", "ELEVATOR", "ESCALATOR", "HAULINGGEAR", "LIFTINGGEAR", "MOVINGWALKWAY"),
        }
        if self.arch_version >= ARCH_WITH_ELECTRIC_APPLIANCES:
            types["electricAppliance"] = (
                "DISHWASHER", "ELECTRICCOOKER", "FREESTANDINGELECTRICHEATER",
                "FREESTANDINGFAN", "FREESTANDINGWATERCOOLER", "FREESTANDINGWATERHEATER",
                "FREEZER", "FRIDGE_FREEZER", "HANDDRYER",
                "KITCHENMACHINE", "MICROWAVE", "PHOTOCOPIER",
                "REFRIGERATOR", "TUMBLEDRYER", "VENDINGMACHINE",
                "WASHINGMACHINE",
            )
        e = self.fields({"class": (self.enum(types), True), "predefined": (self.text, False),
                         "height": (self.float, False), "elevation": (self.float, False)})(v)
        if "predefined" in e and e["predefined"] not in (*types[e["class"]], "USERDEFINED"):
            self.fail("bad_value", "Blok tipi seçilen yapı elemanı sınıfına uygun olmalı.")
        if "height" in e and not 0 < e["height"] <= 20:
            self.fail("bad_value", "Blok gövdesinin yüksekliği sıfırdan büyük ve en çok 20 m olmalı.")
        if "elevation" in e and not 0 <= e["elevation"] <= 20:
            self.fail("bad_value", "Blok gövdesinin alt kotu 0 ile 20 m arasında olmalı.")
        return e

    def card(self, v):
        """A block's card (schema 58): a version from 1, a category and tags trimmed and not blank, each tag once
        (Turkish case folded); an empty tag list is not written."""
        def tags(x):
            if type(x) is list and not x:
                self.fail("bad_value", "boş etiket listesi yazılmaz")
            return self.array(self.text)(x)

        def publication(x):
            p = self.fields({"familyId": (self.id16, True), "typeId": (self.id16, True), "typeName": (self.text, True), "release": (self.uint(32), True)})(x)
            if p["familyId"] == "00000000-0000-0000-0000-000000000000" or p["typeId"] == "00000000-0000-0000-0000-000000000000" or not 1 <= p["release"] <= 0xFFFFFFFF:
                self.fail("bad_value", "aile kimliği ve yayın numarası geçerli olmalı")
            if not p["typeName"].strip() or p["typeName"].strip() != p["typeName"] or len(p["typeName"]) > 128 or any(ord(c) < 32 or 127 <= ord(c) < 160 for c in p["typeName"]):
                self.fail("bad_value", "bileşen tipi 1–128 karakter olmalı, kenarında boşluk olamaz")
            return p

        c = self.fields({"category": (self.text, False), "tags": (tags, False), "version": (self.uint(32), True),
                         **({"element": (self.block_element, False)} if self.arch_version >= ARCH_WITH_BLOCK_ELEMENTS else {}),
                         **({"publication": (publication, False)} if self.block_publications else {})})(v)
        if c["version"] < 1 or c["version"] > 0xFFFFFFFF:
            self.path.append("version")
            self.fail("bad_value", "sürüm en az 1 olmalı")
        cat = c.get("category")
        if cat is not None and (not cat.strip() or cat.strip() != cat):
            self.path.append("category")
            self.fail("bad_value", f"“{cat}” kategorisi boş ya da başında, sonunda boşluk var")
        seen = set()
        for t in c.get("tags", []):
            if not t.strip() or t.strip() != t:
                self.path.append("tags")
                self.fail("bad_value", f"“{t}” etiketi boş ya da başında, sonunda boşluk var")
            if name_key(t) in seen:
                self.path.append("tags")
                self.fail("bad_value", f"“{t}” etiketi iki kez var")
            seen.add(name_key(t))
        return {k: c[k] for k in ("category", "tags", "version", "publication", "element") if k in c}

    def attribute(self, v):
        table = {
            "p": (self.point, True),
            "tag": (self.text, True),
            "value": (self.text, False),
            "height": (self.float, True),
            "prompt": (self.text, False),
            "rotation": (self.float, True),
        }
        if self.texts:
            table.update(text_extras(self, mask=False))
        if self.block_cards:
            # Its options (schema 58, docs/adr/0317 §1): a flag only when on.
            for flag in ("invisible", "constant", "verify", "preset", "movable", "multiline"):
                table[flag] = (self.true_only, False)
            table["boxWidth"] = (self.box_width, False)
            table["field"] = (self.text, False)
        a = self.fields(table)(v)
        problem = attribute_options_problem(a)
        if problem:
            self.fail("bad_value", problem)
        return {k: a[k] for k in ("tag", "prompt", "value", "p", "height", "rotation", "align", "widthFactor", "invisible", "constant", "verify", "preset", "movable", "multiline", "boxWidth", "field") if k in a}

    def true_only(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "kapalı seçenek yazılmaz")
        return True

    def width_factor(self, v):
        x = self.float(v)
        if not (0.0 < x <= MAX_WIDTH_FACTOR):
            self.fail("bad_value", f"genişlik çarpanı {x}; 0'dan büyük, en çok {MAX_WIDTH_FACTOR:g} olmalı")
        return x

    def mask(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "zemin false yazılmaz; zeminsiz yazıda alan yoktur")
        return True

    def box_width(self, v):
        x = self.float(v)
        if not x > 0.0:
            self.fail("bad_value", f"çok satırlı yazının kutu genişliği {x:g}; sıfırdan büyük olmalı")
        return x

    def line_spacing(self, v):
        x = self.float(v)
        if not MIN_LINE_SPACING <= x <= MAX_LINE_SPACING:
            self.fail("bad_value", f"çok satırlı yazının satır aralığı {x:g}; {MIN_LINE_SPACING:g} ile {MAX_LINE_SPACING:g} arasında olmalı")
        return x

    def true_flag(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "false yazılmaz; biçimsiz dilimde alan yoktur")
        return True

    def runs(self, v):
        """A multi-line text's letter formats (§6.6, docs/adr/0182): a list that is not empty, each run its range and format."""
        if type(v) is list and not v:
            self.fail("bad_value", "biçim dilimi listesi boş; dilimsiz yazıda alan yazılmaz")
        run = self.fields(
            {
                "start": (self.uint(32), True),
                "end": (self.uint(32), True),
                "bold": (self.true_flag, False),
                "italic": (self.true_flag, False),
                "underline": (self.true_flag, False),
                "script": (self.enum(("super", "sub", "stack") if self.paragraph_layout else ("super", "sub")), False),
                "color": (self.text, False),
            }
        )
        return self.array(run)(v)

    def runs_rules(self, text, runs):
        """The runs inside the text's letters (Unicode scalar values), in order, apart, each with a format, touching runs
        of one format joined (docs/adr/0182 §1)."""
        letters = len(text)
        keys = ("bold", "italic", "underline", "script", "color")
        before = None
        for i, r in enumerate(runs):
            n = i + 1
            if r["start"] >= r["end"] or r["end"] > letters:
                self.fail("bad_value", f"{n}. biçim dilimi {r['start']}–{r['end']}; yazının {letters} harfi içinde, başı sonundan önce olmalı")
            if not any(k in r for k in keys):
                self.fail("bad_value", f"{n}. biçim diliminin biçimi yok; biçimsiz dilim yazılmaz")
            if r.get("script") == "stack" and not any(c in "/#^" for c in text[r["start"]:r["end"]]):
                self.fail("bad_value", f"{n}. biçim dilimi kesir, ama harflerinde ayıraç (/, # ya da ^) yok")
            if r.get("color") == "":
                self.fail("bad_value", f"{n}. biçim diliminin rengi boş")
            if before is not None:
                if r["start"] < before["end"]:
                    self.fail("bad_value", f"{n}. biçim dilimi öncekiyle örtüşüyor; dilimler sıralı ve ayrı olmalı")
                if r["start"] == before["end"] and all(r.get(k) == before.get(k) for k in keys):
                    self.fail("bad_value", f"{n}. biçim dilimi aynı biçimdeki öncekine bitişik; ikisi tek dilimdir")
            before = r

    def layout_of(self, v):
        """A text's indents, tab stops and columns (docs/adr/0324 §1), in its height (a column's height in metres)."""
        def columns(c):
            return self.fields({"count": (self.uint(32), True), "gap": (self.float, True), "height": (self.float, True)})(c)

        floats = lambda a: [self.float(x) for x in self.array(lambda x: x)(a)]  # noqa: E731
        return self.fields({"indent": (self.float, False), "leftIndent": (self.float, False), "tabs": (floats, False), "columns": (columns, False), **({"engine": (self.enum(("unicode-v1",)), False)} if self.text_engine else {})})(v)

    def text_fields_of(self, v):
        """A text's fields (docs/adr/0325 §1): ranges of its letters bound to an object's or the project's value."""
        def uid(u):
            if type(u) is not str or not re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", u):
                self.fail("bad_value", "nesnenin kimliği küçük harfli, tireli bir UUID olmalı")
            return u

        def source(src):
            if type(src) is not dict:
                self.fail("wrong_type", "harita olmalı")
            if src.get("kind") == "object":
                return self.fields({"kind": (self.text, True), "uid": (uid, True), "value": (self.enum(FIELD_OBJECT_VALUES), True), "name": (self.text, False)})(src)
            if src.get("kind") == "project":
                return self.fields({"kind": (self.text, True), "value": (self.enum(FIELD_PROJECT_VALUES), True), "name": (self.text, False)})(src)
            self.fail("bad_value", f"alanın kaynağı {src.get('kind')!r}: object ya da project olmalı")

        fmt = self.fields({"decimals": (self.uint(8), False), "unit": (self.enum(FIELD_UNITS), False), "comma": (self.true_flag, False), "prefix": (self.text, False), "suffix": (self.text, False)})
        one = self.fields({"start": (self.uint(32), True), "end": (self.uint(32), True), "source": (source, True), "format": (fmt, False), "broken": (self.enum(FIELD_BROKEN), False)})
        return self.array(one)(v)

    def text_fields_rules(self, text, fields):
        """The fields as the contract allows them (`text_fields_problem`): some, in the letters, in order, apart, the
        names they need, a format that sets something, a unit of their value's kind, a broken one's letters ####."""
        letters = len(text)
        if not fields:
            self.fail("bad_value", "boş alan listesi yazılmaz")
        if len(fields) > MAX_FIELDS:
            self.fail("bad_value", f"bir yazıda en çok {MAX_FIELDS} alan olur")
        last = 0
        for i, f in enumerate(fields):
            n = i + 1
            if f["start"] >= f["end"] or f["end"] > letters or (i > 0 and f["start"] < last):
                self.fail("bad_value", f"{n}. alan {f['start']}–{f['end']}: yazının {letters} harfi içinde, sırayla ve ayrı olmalı")
            last = f["end"]
            src = f["source"]
            if self.field_source_problem(src):
                self.fail("bad_value", f"{n}. alan: {self.field_source_problem(src)}")
            fm = f.get("format")
            if fm is not None:
                if fm.get("decimals", 0) > 10:
                    self.fail("bad_value", f"{n}. alan: basamak en çok 10 olur")
                if not fm:
                    self.fail("bad_value", f"{n}. alan: boş biçim yazılmaz")
                unit = fm.get("unit")
                if unit is not None:
                    if src["kind"] == "project":
                        self.fail("bad_value", f"{n}. alan: projenin değeri birimle yazılmaz")
                    number = src["value"] in ("area", "perimeter", "length", "x", "y")
                    if not number or (unit in ("m2", "donum", "ha")) != (src["value"] == "area"):
                        self.fail("bad_value", f"{n}. alan: {src['value']} değeri {unit} biriminde yazılamaz")
            if "broken" in f and text[f["start"]:f["end"]] != "####":
                self.fail("bad_value", f"{n}. alan kopuk: harfleri #### olmalı")

    def layout_rules(self, layout, boxed):
        """The layout as the contract allows it (`ParagraphLayout::problem`): not empty, in range, columns in a box."""
        fits = lambda x: math.isfinite(x) and abs(x) <= MAX_PARAGRAPH_HEIGHTS  # noqa: E731
        if not (layout.get("indent") or layout.get("leftIndent") or layout.get("tabs") or "columns" in layout or "engine" in layout):
            self.fail("bad_value", "boş yazı düzeni yazılmaz; düzensiz yazıda alan yoktur")
        left, first = layout.get("leftIndent", 0.0), layout.get("indent", 0.0)
        if not fits(left) or left < 0.0:
            self.fail("bad_value", f"sol girinti {left}: 0 ile {MAX_PARAGRAPH_HEIGHTS:g} yükseklik arasında olmalı")
        if not fits(first) or left + first < 0.0:
            self.fail("bad_value", f"ilk satırın girintisi {first}: sol girintiden fazla geri gidemez")
        if layout.get("indent") == 0.0 or layout.get("leftIndent") == 0.0:
            self.fail("bad_value", "sıfır girinti yazılmaz")
        tabs = layout.get("tabs", [])
        if len(tabs) > MAX_TABS:
            self.fail("bad_value", f"en çok {MAX_TABS} sekme durağı olur")
        last = 0.0
        for t in tabs:
            if not fits(t) or t <= last:
                self.fail("bad_value", "sekme durakları sıfırdan büyük, küçükten büyüğe ve birer kez olmalı")
            last = t
        c = layout.get("columns")
        if c is not None:
            if not boxed:
                self.fail("bad_value", "sütunlar kutu genişliği ister")
            if not 2 <= c["count"] <= 16:
                self.fail("bad_value", f"sütun sayısı {c['count']}: 2 ile 16 arasında olmalı")
            if not fits(c["gap"]) or c["gap"] < 0.0:
                self.fail("bad_value", f"sütun aralığı {c['gap']}: sıfır ya da pozitif olmalı")
            if not (math.isfinite(c["height"]) and c["height"] > 0.0):
                self.fail("bad_value", f"sütun yüksekliği {c['height']}: sıfırdan büyük olmalı")

    def label_scale(self, v):
        x = self.float(v)
        if not x > 0.0:
            self.fail("bad_value", f"bağlı yazının ölçeği 1:{x:g}; sıfırdan büyük olmalı")
        return x

    def dimension_mask(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "zemin false yazılmaz; zeminsiz ölçüde alan yoktur")
        return True

    def annotative_of(self, kind):
        """An annotation's scales (docs/adr/0323): its own scale, the others ascending, each with what its kind sets apart."""
        values = {"dimension": ("offset", "textShift"), "hatch": ()}.get(kind, ("point", "rotation"))

        def scale(v):
            x = self.float(v)
            if not (math.isfinite(x) and 0.0 < x <= MAX_ANNOTATIVE_SCALE):
                self.fail("bad_value", f"ölçek {x} olamaz: sıfırdan büyük, en çok {MAX_ANNOTATIVE_SCALE:g}")
            return x

        def entry(v):
            # A point as JSON writes it: {x, y} (the scales are their JSON, as the writer writes them).
            xy = self.fields({"x": (self.float, True), "y": (self.float, True)})
            table = {"scale": (scale, True), "point": (xy, False), "rotation": (self.float, False),
                     "offset": (self.float, False), "textShift": (self.text_shift, False)}
            e = self.fields(table)(v)
            for key in e:
                if key != "scale" and key not in values:
                    self.path.append(key)
                    self.fail("bad_value", f"{key} bu nesnenin ölçeğinde olmaz")
            for key in ("rotation", "offset"):
                if key in e and not math.isfinite(e[key]):
                    self.path.append(key)
                    self.fail("bad_value", "sonlu bir sayı olmalı")
            return e

        def read(v):
            a = self.fields({"at": (scale, True), "scales": (self.array(entry), False)})(v)
            scales = a.get("scales")
            if scales is not None:
                if not scales:
                    self.fail("bad_value", "boş ölçek listesi yazılmaz")
                if len(scales) > MAX_ANNOTATIVE_SCALES:
                    self.fail("bad_value", f"kendi ölçeğinden başka en çok {MAX_ANNOTATIVE_SCALES} ölçek olur")
                last = None
                for e in scales:
                    if abs(e["scale"] - a["at"]) <= 1e-9 * max(e["scale"], a["at"]):
                        self.fail("bad_value", "nesnenin kendi ölçeği öbür ölçeklerde yinelenmez")
                    if last is not None and (e["scale"] <= last or abs(e["scale"] - last) <= 1e-9 * e["scale"]):
                        self.fail("bad_value", "ölçekler küçükten büyüğe ve birer kez yazılır")
                    last = e["scale"]
            return a

        return read

    def overrides_of(self, names):
        """A text's or a dimension's overrides (docs/adr/0322 §5): not empty, each one of the kind's names, once."""
        def read(v):
            o = self.array(self.text)(v)
            if not o:
                self.fail("bad_value", "boş geçersiz kılma listesi yazılmaz")
            for i, n in enumerate(o):
                if n not in names:
                    self.fail("bad_value", f"“{n}” stilin bir alanı değil")
                if n in o[:i]:
                    self.fail("bad_value", f"“{n}” geçersiz kılınanlarda iki kez var")
            return o
        return read

    def dimension_options(self, v):
        """A dimension's options (docs/adr/0321 §1, §2): none empty; an increment over 0, a break size over 0 and at most
        100, a tolerance's values 0 or more (a symmetric one has no lower), at most 8 decimals; lengths at most 10⁶ m."""
        o = self.fields({
            "fit": (self.enum(("auto", "outside")), False),
            "round": (self.float, False),
            "zeros": (self.enum(("leading", "trailing", "both")), False),
            "lengthStyle": (self.enum(("decimal", "architectural", "engineering", "fractional")), False),
            "alt": (self.fields({"unit": (self.enum(("mm", "cm", "m", "in", "ft")), True), "decimals": (self.uint(32), False)}), False),
            "tolerance": (self.fields({"kind": (self.enum(("symmetric", "deviation", "limits")), True), "upper": (self.float, True),
                                       "lower": (self.float, False), "decimals": (self.uint(32), False)}), False),
            "breakSize": (self.float, False),
        })(v)
        bad = lambda words: self.fail("bad_value", words)  # noqa: E731
        holds = lambda x, positive: math.isfinite(x) and abs(x) <= 1e6 and (x > 0 if positive else x >= 0)  # noqa: E731
        if not o:
            bad("Ölçünün seçenekleri boş: hiçbiri yoksa alan yazılmaz.")
        if "round" in o and not holds(o["round"], True):
            bad("yuvarlama artışı sıfırdan büyük, en çok 10⁶ m olmalı")
        if "breakSize" in o and not (math.isfinite(o["breakSize"]) and 0 < o["breakSize"] <= 100):
            bad("kırma genişliği sıfırdan büyük, en çok 100 olmalı")
        if o.get("alt", {}).get("decimals", 0) > 8:
            bad("alternatif birimin basamağı en çok 8")
        t = o.get("tolerance")
        if t is not None:
            if not holds(t["upper"], False) or ("lower" in t and not holds(t["lower"], False)):
                bad("toleransın değerleri 0 ya da büyük olmalı")
            if t["kind"] == "symmetric" and "lower" in t:
                bad("simetrik toleransın alt değeri yoktur")
            if t.get("decimals", 0) > 8:
                bad("toleransın basamağı en çok 8")
        return o

    def text_shift(self, v):
        s = self.fields({"along": (self.float, True), "across": (self.float, True)})(v)
        if not all(math.isfinite(x) and abs(x) <= 1e6 for x in s.values()):
            self.fail("bad_value", "değerin kayması sonlu ve en çok 10⁶ m olmalı")
        return s

    def dimension_breaks(self, v):
        b = self.array(self.fields({"line": (self.enum(("dimension", "first", "second")), True), "t": (self.float, True)}))(v)
        if not b:
            self.fail("bad_value", "boş kırma listesi yazılmaz")
        if len(b) > 64:
            self.fail("bad_value", f"ölçünün {len(b)} kırması var; en çok 64")
        if any(not 0.0 <= x["t"] <= 1.0 for x in b):
            self.fail("bad_value", "kırmanın yeri (t) 0 ile 1 arasında olmalı")
        return b

    def dimension_level(self, v):
        """A Kot's level (docs/adr/0721 §2): the level's id, neither blank nor edged with spaces nor with control
        characters, and a finite offset of at most 1000 m either way."""
        # A JSON part read as its contract's (spec §6): another type is a bad value, not a wrong CBOR type.
        if type(v) is not dict:
            self.fail("bad_value", "kot işaretinin katı bir harita olmalı")
        level = self.fields({"id": (self.text, True), "offset": (self.float, False)})(v)
        words = level["id"]
        if not words or words.strip() != words or any(ord(c) < 32 or 127 <= ord(c) < 160 for c in words):
            self.fail("bad_value", "kot işaretinin katı boş, kenarı boşluklu ya da denetim karakterli olamaz")
        if "offset" in level and not (math.isfinite(level["offset"]) and abs(level["offset"]) <= MAX_LEVEL_OFFSET):
            self.fail("bad_value", "kot işaretinin kata göre farkı sonlu ve en çok 1000 m olmalı")
        return level

    def dimension_rules(self, d):
        """What a dimension's style needs, and what only a slope has (docs/adr/0147)."""
        style = d.get("style")
        # A level only a Kot names (docs/adr/0721 §2).
        if "level" in d and style != "elevation":
            self.path.append("level")
            self.fail("bad_value", "katı yalnız kot ölçüsü anar")
        needs = ["c"] if style in ("arcLength", "jogged") else ["za", "zb"] if style == "slope" else ["za"] if style == "elevation" else []
        for key in needs:
            if key not in d:
                self.path.append(key)
                self.fail("missing_field", "zorunlu alan yok")
        # A level's one elevation (docs/adr/0322).
        if style == "elevation" and "zb" in d:
            self.path.append("zb")
            self.fail("bad_value", "kot ölçüsünün yalnız bir kotu (za) olur")
        if style not in ("slope", "elevation"):
            for key in ("za", "zb"):
                if key in d:
                    self.path.append(key)
                    self.fail("bad_value", "kot (za, zb) yalnız eğim ve kot ölçüsünde yazılır")
        if style == "ordinate" and "angle" in d and d["angle"] not in (0.0, 90.0):
            self.path.append("angle")
            self.fail("bad_value", f"koordinat ölçüsünün ekseni {d['angle']}; 0 (Y) ya da 90 (X) olmalı")

    # Tables (schema 22, spec §6.6, docs/adr/0184).

    def merges(self, v):
        ranges = self.array(self.fields({k: (self.uint(32), True) for k in ("row", "col", "rows", "cols")}))(v)
        if not ranges:
            self.fail("bad_value", "birleşik alan listesi boş; birleşik alanı olmayan tabloda alan yazılmaz")
        return ranges

    def table_header(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "başlık false yazılmaz; başlıksız tabloda alan yoktur")
        return True

    def table_source(self, v):
        d = self.fields(
            {
                "kind": (self.enum(("coordinates", "areas", "attributes", "file")), True),
                "objects": (self.array(self.id16), False),
                "name": (self.text, False),
                "sheet": (self.text, False),
            }
        )(v)
        if d["kind"] == "file":
            if "objects" in d:
                self.fail("bad_value", "dosyadan gelen tablonun kaynağında nesne yazılmaz")
            if "name" not in d:
                self.path.append("name")
                self.fail("missing_field", "“name” alanı yok")
        else:
            if "name" in d or "sheet" in d:
                self.fail("bad_value", "nesnelerden gelen tablonun kaynağında dosya adı yazılmaz")
            if "objects" not in d:
                self.path.append("objects")
                self.fail("missing_field", "“objects” alanı yok")
        return d

    def text_path(self, v):
        """A text's curve (schema 25, §6.6, docs/adr/0196 §1): its vertices after its point, in its frame, and each
        edge's bulge."""
        return self.fields({"pts": (self.array(self.point), True), "bulges": (self.array(self.float), False)})(v)

    def text_path_rules(self, t):
        """The contract's `text_path_problem` (kentos_contracts::entity), in its order; the numbers are finite already."""
        c = t["path"]
        if not c["pts"]:
            self.fail("bad_value", "Eğri boyunca yazının eğrisinde köşe yok.")
        if "bulges" in c and len(c["bulges"]) != len(c["pts"]):
            self.fail("bad_value", f"Eğri boyunca yazının kavis sayısı ({len(c['bulges'])}) köşe sayısından ({len(c['pts'])}) farklı.")
        if all(q["x"] == 0.0 and q["y"] == 0.0 for q in c["pts"]):
            self.fail("bad_value", "Eğri boyunca yazının eğrisinin uzunluğu sıfır: bütün köşeleri yazının noktasında.")
        if "\n" in t["text"] or "boxWidth" in t or "lineSpacing" in t:
            self.fail("bad_value", "Eğri boyunca yazı tek satırdır: satır sonu, kutu genişliği ve satır aralığı olmaz.")
        if "labelOf" in t:
            self.fail("bad_value", "Nesneye bağlı yazının eğrisi olmaz.")

    def image_rules(self, i):
        """The contract's `ImageFields::problem` (kentos_contracts::image), in its order; the numbers are finite already."""
        if not (0.0 < i["width"] <= MAX_IMAGE_SIZE and 0.0 < i["height"] <= MAX_IMAGE_SIZE):
            self.fail("bad_value", f"Resmin genişliği ve yüksekliği sıfırdan büyük ve en çok {MAX_IMAGE_SIZE:g} m olmalı.")
        asset = i.get("asset", "").strip() or None
        file = i.get("file", "").strip() or None
        if asset and file:
            self.fail("bad_value", "Resmin kaynağı ya gömülü varlık (asset) ya bağlı dosya (file) olmalı, ikisi birden değil.")
        if not ((asset and "file" not in i) or (file and "asset" not in i)):
            self.fail("bad_value", "Resmin kaynağı yok: gömülü varlığın kimliğini (asset) ya da bağlı dosyanın yolunu (file) verin.")
        if file and (len(file) > MAX_IMAGE_PATH or any(ord(c) < 32 or 0x7F <= ord(c) <= 0x9F for c in file)):
            self.fail("bad_value", f"Bağlı dosyanın yolu en çok {MAX_IMAGE_PATH} harf olmalı ve denetim karakteri içermemeli.")
        clip = i.get("clip")
        if clip is not None and not (3 <= len(clip) <= MAX_CLIP_CORNERS and all(0.0 <= q["x"] <= 1.0 and 0.0 <= q["y"] <= 1.0 for q in clip)):
            self.fail("bad_value", f"Resmin kırpma sınırı en az 3, en çok {MAX_CLIP_CORNERS} köşe olmalı, köşeleri resmin kesirleriyle 0 ile 1 arasında.")
        o = i.get("opacity")
        if o is not None and not (MIN_IMAGE_OPACITY <= o <= MAX_IMAGE_OPACITY):
            self.fail("bad_value", f"Resmin donukluğu {MIN_IMAGE_OPACITY} ile {MAX_IMAGE_OPACITY} arasında olmalı; {o} verildi.")

    def raster_side(self, most):
        def check(v):
            n = self.uint(32)(v)
            if n > most:
                self.fail("bad_value", f"{n} aralık dışında (0…{most})")
            return n

        return check

    def raster_affine(self, v):
        a = self.array(self.float)(v)
        if len(a) != 6:
            self.fail("bad_value", f"rasterin dönüşümü 6 sayı olmalı, {len(a)} var")
        return a

    def raster_style(self, v):
        """A raster's look (§6.6, docs/adr/0204 §4): `render` and `bands`; the rest only when not their default."""
        def flag(v):
            if self.bool(v) is not True:
                self.fail("bad_value", "ters çevirme false yazılmaz; çevrilmemiş rampada alan yoktur")
            return True

        def stretch(v):
            if self.text(v) == "none":
                self.fail("bad_value", "gerdirme “none” yazılmaz; gerdirmesiz görünüşte alan yoktur")
            return self.enum(RASTER_STRETCHES)(v)

        def resampling(v):
            if self.text(v) == "bilinear":
                self.fail("bad_value", "örnekleme “bilinear” yazılmaz; çift doğrusal görünüşte alan yoktur")
            return self.enum(RASTER_RESAMPLINGS)(v)

        return self.fields(
            {
                "render": (self.enum(RASTER_RENDERS), True),
                "bands": (self.array(self.raster_side(MAX_RASTER_BANDS)), True),
                "stretch": (stretch, False),
                "min": (self.float, False),
                "max": (self.float, False),
                "ramp": (self.text, False),
                "invert": (flag, False),
                "azimuth": (self.float, False),
                "altitude": (self.float, False),
                "zFactor": (self.float, False),
                "nodata": (self.float, False),
                "resampling": (resampling, False),
                # Schema 38 (docs/adr/0243 §5): a mesh's lines.
                **({"edges": (self.text, False)} if self.multidim else {}),
            }
        )(v)

    def raster_dataset(self, v):
        """A raster's NetCDF variable and slice (§6.6, docs/adr/0243 §6): `variable`; `vector`, `mesh`, `dims` and
        `followTime` only when given (no empty list, no false)."""
        def dims(v):
            d = self.array(self.dataset_dim)(v)
            if not d:
                self.fail("bad_value", "boş dilim boyutu listesi yazılmaz")
            return d

        def flag(words):
            def check(v):
                if self.bool(v) is not True:
                    self.fail("bad_value", words)
                return True
            return check

        return self.fields(
            {
                "variable": (self.text, True),
                "vector": (self.text, False),
                "mesh": (self.text, False),
                "dims": (dims, False),
                "followTime": (flag("followTime false yazılmaz"), False),
            }
        )(v)

    def dataset_dim(self, v):
        def flag(v):
            if self.bool(v) is not True:
                self.fail("bad_value", "time false yazılmaz")
            return True

        return self.fields(
            {
                "name": (self.text, True),
                "index": (self.uint(32), True),
                "values": (self.array(self.float), True),
                "time": (flag, False),
                "units": (self.text, False),
            }
        )(v)

    def raster_rules(self, r):
        """The contract's `RasterFields::problem` and `RasterStyle::problem` (kentos_contracts::raster), in their order;
        the numbers are finite already."""
        x0, a, b, y0, c, d = r["affine"]
        det = a * d - b * c
        if not (math.isfinite(det) and det != 0.0):
            self.fail("bad_value", "Rasterin dönüşümü tersinmiyor: pikselin iki kenarı aynı doğrultuda ya da sıfır.")
        if not (1 <= r["width"] <= MAX_RASTER_SIDE and 1 <= r["height"] <= MAX_RASTER_SIDE):
            self.fail("bad_value", f"Rasterin genişliği ve yüksekliği 1 ile {MAX_RASTER_SIDE} piksel arasında olmalı.")
        if not 1 <= r["bands"] <= MAX_RASTER_BANDS:
            self.fail("bad_value", f"Rasterin 1 ile {MAX_RASTER_BANDS} arasında bandı olmalı.")
        asset = r.get("asset", "").strip() or None
        file = r.get("file", "").strip() or None
        url = r.get("url", "").strip() or None
        # One source given, the others absent (schema 31's address beside the asset and the file, docs/adr/0207 §1).
        given = (asset is not None) + (file is not None) + (url is not None)
        named = ("asset" in r) + ("file" in r) + ("url" in r)
        if given == 0:
            self.fail("bad_value", "Rasterin kaynağı yok: gömülü varlığın kimliğini (asset), bağlı dosyanın yolunu (file) ya da adresini (url) verin.")
        if given != 1 or named != 1:
            self.fail("bad_value", "Rasterin kaynağı ya gömülü varlık (asset), ya bağlı dosya (file), ya adres (url) olmalı; yalnız biri.")
        if url:
            self.url_rule(url)
        if file and (len(file) > MAX_RASTER_PATH or any(ord(ch) < 32 or 0x7F <= ord(ch) <= 0x9F for ch in file)):
            self.fail("bad_value", f"Bağlı dosyanın yolu en çok {MAX_RASTER_PATH} harf olmalı ve denetim karakteri içermemeli.")
        st = r["style"]
        need, alpha = (3, True) if st["render"] == "rgb" else (1, False)
        n = len(st["bands"])
        if not (n == need or (alpha and n == need + 1)):
            self.fail("bad_value", "RGB görünüş üç bant ister (dördüncüsü alfa olabilir)." if st["render"] == "rgb" else "Bu görünüş tek bant ister.")
        wrong = [x for x in st["bands"] if x == 0 or x > r["bands"]]
        if wrong:
            self.fail("bad_value", f"Rasterin {r['bands']} bandı var; {wrong[0]}. bant gösterilemez.")
        if st.get("stretch") == "manual" and not ("min" in st and "max" in st and st["min"] < st["max"]):
            self.fail("bad_value", "Elle gerdirmenin en küçüğü ve en büyüğü sonlu sayılar olmalı, en küçük en büyükten küçük.")
        if "ramp" in st and st["ramp"] not in RASTER_RAMPS:
            self.fail("bad_value", f"“{st['ramp']}” diye bir renk rampası yok; {', '.join(RASTER_RAMPS)} rampalarından biri seçilmeli.")
        az, alt, z = st.get("azimuth", 315.0), st.get("altitude", 45.0), st.get("zFactor", 1.0)
        if not (0.0 <= az <= 360.0 and 0.0 <= alt <= 90.0 and z > 0.0):
            self.fail("bad_value", "Gölgeli kabartmanın ışığı 0–360° doğrultudan, 0–90° yükseklikten gelmeli; yükseklik çarpanı sıfırdan büyük olmalı.")
        if "edges" in st:
            c = st["edges"]
            if not (len(c) == 7 and c[0] == "#" and all(ch in "0123456789abcdefABCDEF" for ch in c[1:])):
                self.fail("bad_value", f"Ağ çizgilerinin rengi #RRGGBB olmalı; “{c}” verildi.")
        d = r.get("dataset")
        if d is not None:
            self.dataset_rules(d)
            if r["bands"] != 1:
                self.fail("bad_value", "Veri setini gösteren rasterin tek bandı olur.")
        if "edges" in st and (d is None or "mesh" not in d):
            self.fail("bad_value", "Ağ çizgileri yalnız mesh'te çizilir.")
        o = r.get("opacity")
        if o is not None and not (MIN_RASTER_OPACITY <= o <= MAX_RASTER_OPACITY):
            self.fail("bad_value", f"Rasterin donukluğu {MIN_RASTER_OPACITY} ile {MAX_RASTER_OPACITY} arasında olmalı; {o} verildi.")
        g = r.get("georef")
        if g is not None:
            self.path.append("georef")
            self.georef_rules(g, r)
            self.path.pop()
            if d is not None:
                self.fail("bad_value", "Veri setini gösteren raster oturtulmaz; oturtma kaydı olamaz.")
        t = r.get("tiles")
        if t is not None:
            if "file" not in r or not r["file"].strip():
                self.fail("bad_value", "Karo tablosunu gösteren rasterin kaynağı bağlı GeoPackage dosyasıdır (file); gömülü ya da adresten olamaz.")
            name = t["table"]
            if not name.strip() or len(name) > MAX_TILE_TABLE_NAME or any(unicodedata.category(c) == "Cc" for c in name):
                self.fail("bad_value", f"Karo tablosunun adı boş olamaz, en çok {MAX_TILE_TABLE_NAME} harftir ve denetim karakteri içermez.")
            if d is not None:
                self.fail("bad_value", "Karo tablosunu gösteren raster veri seti gösteremez.")
            if not ((r["bands"] == 4 and r["sample"] == "u8") or (r["bands"] == 1 and r["sample"] in ("u16", "i16", "f32"))):
                self.fail("bad_value", "Karo tablosunu gösteren raster ya 4 bantlı 8 bitlik (resim) ya da tek bantlı U16, I16 veya F32 (kapsam) olur.")

    def raster_tiles(self, v):
        """A raster's GeoPackage tile table (§6.6, docs/adr/0627 §3): its table, the zoom of the raster's own pixels and
        the raster's first column and row in that zoom's matrix of pixels (not negative)."""
        return self.fields({"table": (self.text, True), "zoom": (self.uint(32), True),
                            "x": (self.uint(63), True), "y": (self.uint(63), True)})(v)

    def raster_georef(self, v):
        """A raster's georeference record (§6.6, docs/adr/0518 §1), the contract's JSON: the method, the points (pixel
        and target pairs of floats; `check` and `off` only when true; a name when given), the targets' system when not
        the project's, the source (size, one of asset, file, url; its SHA-256 as hex), m0 and the check points' errors
        when there are, and a resampled raster's output grid (`resampling` only when nearest)."""
        def pair(x):
            a = self.array(self.float)(x)
            if len(a) != 2:
                self.fail("bad_value", f"2 sayı olmalı, {len(a)} var")
            return a

        def six(x):
            a = self.array(self.float)(x)
            if len(a) != 6:
                self.fail("bad_value", f"6 sayı olmalı, {len(a)} var")
            return a

        point = self.fields({"name": (self.text, False), "pixel": (pair, True), "target": (pair, True),
                             "check": (self.only_true, False), "off": (self.only_true, False)})
        source = self.fields({"width": (self.uint(32), True), "height": (self.uint(32), True), "asset": (self.text, False),
                              "file": (self.text, False), "url": (self.text, False), "digest": (self.text, False)})
        output = self.fields({"affine": (six, True), "width": (self.uint(32), True), "height": (self.uint(32), True),
                              "pixel": (self.float, True), "resampling": (self.enum(("nearest",)), False),
                              "digest": (self.text, False)})
        return self.fields({"method": (self.enum(GEOREF_METHODS), True), "points": (self.array(point), True),
                            "srid": (self.uint(32), False), **({"crs": (self.text, False)} if self.georef_crs else {}),
                            "source": (source, True), "m0": (self.float, False),
                            "checkRmse": (self.float, False), "checkMax": (self.float, False),
                            "output": (output, False)})(v)

    def georef_rules(self, g, r):
        """The contract's `RasterGeoref::problem` and `misfit` (kentos_contracts::raster_georef), in their order."""
        pts = g["points"]
        if not 1 <= len(pts) <= MAX_GEOREF_POINTS:
            self.fail("bad_value", f"Kaydın 1 ile {MAX_GEOREF_POINTS} arasında noktası olmalı.")
        for p in pts:
            if not all(math.isfinite(x) for x in p["pixel"] + p["target"]):
                self.fail("bad_value", "Noktanın pikseli ve hedefi sonlu sayılar olmalı.")
            if p.get("check") and p.get("off"):
                self.fail("bad_value", "Kullanılmayan nokta denetim noktası olamaz; denetim noktası Kullan'da kalır.")
            n = p.get("name")
            if n is not None and (n.strip() == "" or n.strip() != n or len(n) > MAX_GEOREF_NAME or any(unicodedata.category(ch) == "Cc" for ch in n)):
                self.fail("bad_value", f"Noktanın adı kırpılmış, boş olmayan ve en çok {MAX_GEOREF_NAME} harf olmalı.")
        control = sum(1 for p in pts if not p.get("check") and not p.get("off"))
        checks = sum(1 for p in pts if p.get("check"))
        if control < GEOREF_NEED[g["method"]]:
            self.fail("bad_value", f"{g['method']} en az {GEOREF_NEED[g['method']]} kontrol noktası ister; kayıtta {control} var.")
        if g.get("srid") == 0:
            self.fail("bad_value", "Hedeflerin sistemi verildiyse bir EPSG kodu olmalı.")
        c = g.get("crs")
        if c is not None and "srid" in g:
            self.fail("bad_value", "Hedeflerin sistemi ya EPSG kodu (srid) ya tanım metni (crs) olarak verilir, ikisi birden değil.")
        if c is not None and (c.strip() == "" or len(c.encode()) > MAX_GEOREF_CRS):
            self.fail("bad_value", f"Hedeflerin sisteminin tanımı boş olmamalı, en çok {MAX_GEOREF_CRS // 1024} KB olmalı.")
        s = g["source"]
        if not (1 <= s["width"] <= MAX_RASTER_SIDE and 1 <= s["height"] <= MAX_RASTER_SIDE):
            self.fail("bad_value", f"Kaynağın genişliği ve yüksekliği 1 ile {MAX_RASTER_SIDE} piksel arasında olmalı.")
        named = [s[k] for k in ("asset", "file", "url") if k in s]
        if len(named) != 1:
            self.fail("bad_value", "Kaynak ya gömülü varlık (asset), ya bağlı dosya (file), ya adres (url) olmalı; yalnız biri.")
        if any(t.strip() == "" or len(t) > MAX_RASTER_PATH or any(unicodedata.category(ch) == "Cc" for ch in t) for t in named):
            self.fail("bad_value", f"Kaynağın adı boş olmamalı, en çok {MAX_RASTER_PATH} harf olmalı.")

        def digest_bad(d):
            return d is not None and (len(d) != 64 or any(ch not in "0123456789abcdef" for ch in d))

        if digest_bad(s.get("digest")):
            self.fail("bad_value", "SHA-256 özeti 64 küçük onaltılık hane olmalı.")
        for k in ("m0", "checkRmse", "checkMax"):
            if k in g and not (math.isfinite(g[k]) and g[k] >= 0.0):
                self.fail("bad_value", "m0 ve denetim hataları sonlu ve eksi olmayan sayılar olmalı.")
        if ("checkRmse" in g) != ("checkMax" in g) or ("checkRmse" in g) != (checks > 0):
            self.fail("bad_value", "Denetim noktası varken denetimin karesel ortalama hatası ve en büyük hatası birlikte yazılır, yokken hiçbiri.")
        places = g["method"] in ("helmert", "affine")
        o = g.get("output")
        if o is not None and places:
            self.fail("bad_value", "Bu yöntem rasteri yeniden örneklemez; çıktı ızgarası yazılmaz.")
        if o is None and not places:
            self.fail("bad_value", "Bu yöntem rasteri yeniden örnekler; çıktı ızgarası yazılır.")
        if o is not None:
            x0, a, b, y0, c, d = o["affine"]
            px = o["pixel"]
            if not (math.isfinite(px) and px > 0.0 and math.isfinite(x0) and math.isfinite(y0) and a == px and b == 0.0 and c == 0.0 and d == -px):
                self.fail("bad_value", "Çıktı ızgarası kuzeye bakan ve pikseli kare olmalı: [x₀, s, 0, y₀, 0, −s].")
            if not (1 <= o["width"] <= MAX_RASTER_SIDE and 1 <= o["height"] <= MAX_RASTER_SIDE):
                self.fail("bad_value", f"Çıktının genişliği ve yüksekliği 1 ile {MAX_RASTER_SIDE} piksel arasında olmalı.")
            if digest_bad(o.get("digest")):
                self.fail("bad_value", "SHA-256 özeti 64 küçük onaltılık hane olmalı.")
            if o["affine"] != r["affine"] or o["width"] != r["width"] or o["height"] != r["height"]:
                self.fail("bad_value", "Kaydın çıktı ızgarası rasterin dönüşümü ve boyu değil.")
        elif s["width"] != r["width"] or s["height"] != r["height"]:
            self.fail("bad_value", "Kaydın kaynağının boyu rasterin boyu değil.")

    def dataset_rules(self, d):
        """The contract's `RasterDataset::problem` (kentos_contracts::raster), in its order."""
        def name_ok(t):
            return t.strip() != "" and len(t) <= MAX_DATASET_NAME and not any(unicodedata.category(ch) == "Cc" for ch in t)

        if not name_ok(d["variable"]) or ("vector" in d and not name_ok(d["vector"])) or ("mesh" in d and not name_ok(d["mesh"])):
            self.fail("bad_value", f"Veri setinin değişken adları 1 ile {MAX_DATASET_NAME} harf arasında olmalı ve denetim karakteri içermemeli.")
        dims = d.get("dims", [])
        if len(dims) > MAX_DATASET_DIMS:
            self.fail("bad_value", f"Veri setinin en çok {MAX_DATASET_DIMS} dilim boyutu olabilir.")
        for dim in dims:
            if not name_ok(dim["name"]):
                self.fail("bad_value", "Dilim boyutunun adı boş olamaz.")
            vals = dim["values"]
            if not vals or len(vals) > MAX_DIM_VALUES or not all(math.isfinite(x) for x in vals):
                self.fail("bad_value", f"“{dim['name']}” boyutunun 1 ile {MAX_DIM_VALUES} arasında sonlu değeri olmalı.")
            if dim["index"] >= len(vals):
                self.fail("bad_value", f"“{dim['name']}” boyutunun {len(vals)} değeri var; gösterilen {dim['index'] + 1}. değer yok.")
            if dim.get("time") and any(vals[k + 1] < vals[k] for k in range(len(vals) - 1)):
                self.fail("bad_value", f"“{dim['name']}” zaman boyutunun değerleri azalmamalı.")
        if sum(1 for dim in dims if dim.get("time")) > 1:
            self.fail("bad_value", "Veri setinin en çok bir zaman boyutu olabilir.")
        if d.get("followTime") and not any(dim.get("time") for dim in dims):
            self.fail("bad_value", "Zaman sürgüsünü izlemek için veri setinin zaman boyutu olmalı.")

    def url_rule(self, u):
        """The contract's `url_problem`: an HTTP or HTTPS address, its letters few and printable."""
        lower = u.strip().lower()
        if not (lower.startswith("http://") or lower.startswith("https://")) or len(u.strip()) < 9:
            self.fail("bad_value", f"“{u}” bir HTTP ya da HTTPS adresi değil (http:// ya da https:// ile başlamalı).")
        if len(u) > MAX_CLOUD_PATH or any(ord(ch) < 32 or 0x7F <= ord(ch) <= 0x9F for ch in u):
            self.fail("bad_value", f"Adres en çok {MAX_CLOUD_PATH} harf olmalı ve denetim karakteri içermemeli.")

    def bounds6(self, v):
        a = self.array(self.float)(v)
        if len(a) != 6:
            self.fail("bad_value", f"kapsam 6 sayı olmalı, {len(a)} var")
        return a

    def cloud_source(self, v):
        """A point cloud's file (§6.6, docs/adr/0207 §3): its one source, its format, points and bounds."""
        return self.fields(
            {
                "asset": (self.text, False),
                "file": (self.text, False),
                "url": (self.text, False),
                "format": (self.enum(CLOUD_FORMATS), True),
                "count": (self.uint(64), True),
                "bounds": (self.bounds6, True),
                # Schema 251 (docs/adr/5100): the file's place, 16 numbers row by row.
                **({"pose": (self.array(self.float), False)} if self.cloud_poses else {}),
            }
        )(v)

    def cloud_style(self, v):
        """A point cloud's look (§6.6, docs/adr/0207 §5): `render` and `size`; the rest only when not their default."""
        def only_true(words):
            def check(v):
                if self.bool(v) is not True:
                    self.fail("bad_value", words)
                return True

            return check

        def hidden(v):
            h = self.array(lambda x: self.uint(8)(x))(v)
            if not h:
                self.fail("bad_value", "gizlenen sınıf listesi boş; gizlenen sınıf yoksa alan yazılmaz")
            return h

        def size_unit(v):
            if self.text(v) == "px":
                self.fail("bad_value", "boyun birimi “px” yazılmaz; piksel boyda alan yoktur")
            return self.enum(("m",))(v)

        def shape(v):
            if self.text(v) == "round":
                self.fail("bad_value", "biçim “round” yazılmaz; yuvarlak noktada alan yoktur")
            return self.enum(("square",))(v)

        return self.fields(
            {
                "render": (self.enum(CLOUD_RENDERS), True),
                "ramp": (self.text, False),
                "invert": (only_true("ters çevirme false yazılmaz; çevrilmemiş rampada alan yoktur"), False),
                "min": (self.float, False),
                "max": (self.float, False),
                "hidden": (hidden, False),
                "rgb8": (only_true("rgb8 false yazılmaz; 16 bitlik renklerde alan yoktur"), False),
                "size": (self.float, True),
                "sizeUnit": (size_unit, False),
                "shape": (shape, False),
            }
        )(v)

    def cloud_rules(self, c):
        """The contract's `PointCloudFields::problem` and `PointCloudStyle::problem` (kentos_contracts::pointcloud), in
        their order; the numbers are finite already."""
        def bad(b):
            return not (b[0] <= b[3] and b[1] <= b[4] and b[2] <= b[5])

        sources = c["sources"]
        if not sources:
            self.fail("bad_value", "Nokta bulutunun en az bir dosyası olmalı.")
        if len(sources) > MAX_CLOUD_SOURCES:
            self.fail("bad_value", f"Sanal bulutun en çok {MAX_CLOUD_SOURCES} dosyası olabilir.")
        for i, f in enumerate(sources, 1):
            given = [f.get(k, "").strip() or None for k in ("asset", "file", "url")]
            if sum(g is not None for g in given) != 1 or sum(k in f for k in ("asset", "file", "url")) != 1:
                self.fail("bad_value", f"{i}. dosyanın kaynağı ya gömülü varlık (asset), ya bağlı dosya (file), ya adres (url) olmalı; yalnız biri.")
            path = given[1]
            if path and (len(path) > MAX_CLOUD_PATH or any(ord(ch) < 32 or 0x7F <= ord(ch) <= 0x9F for ch in path)):
                self.fail("bad_value", f"Bağlı dosyanın yolu en çok {MAX_CLOUD_PATH} harf olmalı ve denetim karakteri içermemeli.")
            if given[2]:
                self.url_rule(given[2])
            if bad(f["bounds"]):
                self.fail("bad_value", f"{i}. dosyanın kapsamı sonlu altı sayı olmalı, her eksende en küçük en büyükten büyük olmamalı.")
            # Schema 251 (docs/adr/5100): a place is a rigid map, 16 numbers row by row: the bottom row 0 0 0 1, the
            # rotation's columns orthonormal within 1e-9, its determinant above nought.
            m = f.get("pose")
            if m is not None:
                if len(m) != 16 or not all(math.isfinite(x) for x in m) or m[12:] != [0.0, 0.0, 0.0, 1.0]:
                    self.fail("bad_value", f"{i}. dosyanın konumu 16 sonlu sayı, son satırı 0 0 0 1 olmalı.")
                cols = [[m[j], m[4 + j], m[8 + j]] for j in range(3)]
                for a in range(3):
                    for b in range(3):
                        dot = sum(x * y for x, y in zip(cols[a], cols[b]))
                        if abs(dot - (1.0 if a == b else 0.0)) > 1e-9:
                            self.fail("bad_value", f"{i}. dosyanın konumu katı dönüşüm değil.")
                r = [m[0:3], m[4:7], m[8:11]]
                det = (r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1]) - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
                       + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0]))
                if det <= 0:
                    self.fail("bad_value", f"{i}. dosyanın konumu katı dönüşüm değil.")
        if bad(c["bounds"]):
            self.fail("bad_value", "Nokta bulutunun kapsamı sonlu altı sayı olmalı, her eksende en küçük en büyükten büyük olmamalı.")
        if sum(f["count"] for f in sources) != c["count"]:
            self.fail("bad_value", "Nokta bulutunun nokta sayısı dosyalarınkinin toplamı olmalı.")
        st = c["style"]
        if "ramp" in st and st["ramp"] not in RASTER_RAMPS:
            self.fail("bad_value", f"“{st['ramp']}” diye bir renk rampası yok; {', '.join(RASTER_RAMPS)} rampalarından biri seçilmeli.")
        lo, hi = st.get("min"), st.get("max")
        if (lo is None) != (hi is None) or (lo is not None and not lo < hi):
            self.fail("bad_value", "Görünüşün aralığı iki sonlu sayı olmalı, en küçük en büyükten küçük.")
        if st["render"] in ("elevation", "intensity") and lo is None:
            self.fail("bad_value", "Rampalı görünüşün aralığı (en küçük ve en büyük) verilmeli.")
        if not MIN_POINT_SIZE <= st["size"] <= MAX_POINT_SIZE:
            self.fail("bad_value", "Noktanın boyu 0.5 ile 32 arasında olmalı.")
        h = st.get("hidden", [])
        if any(a >= b for a, b in zip(h, h[1:])):
            self.fail("bad_value", "Gizlenen sınıflar küçükten büyüğe ve birer kez yazılmalı.")
        o = c.get("opacity")
        if o is not None and not (MIN_CLOUD_OPACITY <= o <= MAX_CLOUD_OPACITY):
            self.fail("bad_value", f"Nokta bulutunun donukluğu 0.1 ile 1 arasında olmalı; {o} verildi.")

    def field_source_problem(self, src):
        """A field's source's names as the contract wants them (`FieldSource::problem`): an attribute's, a variable's
        and a block count's name, no other."""
        needs = src["value"] in ("attribute", "variable", "blockCount")
        named = bool(src.get("name", "").strip())
        if needs and not named:
            return "ad öznitelik, değişken ve blok sayısı alanında zorunlu"
        if named and not needs:
            return "ad yalnız öznitelik, değişken ve blok sayısı alanında verilir"
        return None

    # A table's cells beyond their words (schema 68, docs/adr/0327).

    def cell_styles(self, v):
        one = self.fields({**{k: (self.uint(32), True) for k in ("row", "col", "rows", "cols")},
                           "align": (self.enum(("left", "center", "right")), False), "bold": (self.bool, False),
                           "color": (self.text, False), "fill": (self.text, False), "decimals": (self.uint(32), False)})
        styles = self.array(one)(v)
        if not styles:
            self.fail("bad_value", "boş biçim listesi yazılmaz")
        return styles

    def cell_formulas(self, v):
        formulas = self.array(self.fields({"row": (self.uint(32), True), "col": (self.uint(32), True), "formula": (self.text, True)}))(v)
        if not formulas:
            self.fail("bad_value", "boş formül listesi yazılmaz")
        return formulas

    def cell_fields(self, v):
        def source(src):
            if type(src) is not dict:
                self.fail("wrong_type", "harita olmalı")
            if src.get("kind") == "object":
                return self.fields({"kind": (self.text, True), "uid": (self.uid_text, True), "value": (self.enum(FIELD_OBJECT_VALUES), True), "name": (self.text, False)})(src)
            if src.get("kind") == "project":
                return self.fields({"kind": (self.text, True), "value": (self.enum(FIELD_PROJECT_VALUES), True), "name": (self.text, False)})(src)
            self.fail("bad_value", f"alanın kaynağı {src.get('kind')!r}: object ya da project olmalı")

        fmt = self.fields({"decimals": (self.uint(8), False), "unit": (self.enum(FIELD_UNITS), False), "comma": (self.true_flag, False), "prefix": (self.text, False), "suffix": (self.text, False)})
        one = self.fields({"row": (self.uint(32), True), "col": (self.uint(32), True), "source": (source, True), "format": (fmt, False), "broken": (self.enum(FIELD_BROKEN), False)})
        fields = self.array(one)(v)
        if not fields:
            self.fail("bad_value", "boş alan listesi yazılmaz")
        return fields

    def uid_text(self, u):
        if type(u) is not str or not UUID_TEXT.fullmatch(u):
            self.fail("bad_value", "nesnenin kimliği küçük harfli, tireli bir UUID olmalı")
        return u

    def table_link(self, v):
        copy_ = lambda rs: [[self.text(w) for w in self.array(lambda x: x)(r)] for r in self.array(lambda x: x)(rs)]  # noqa: E731
        d = self.fields({"path": (self.text, False), "digest": (self.text, False), "copy": (copy_, False),
                         "overrides": (self.enum(("keep", "replace")), False)})(v)
        if d.get("overrides") == "keep":
            self.path.append("overrides")
            self.fail("bad_value", "keep yazılmaz; bağın varsayılanıdır")
        if not d:
            self.fail("bad_value", "boş bağ yazılmaz")
        return d

    def table_breaks(self, v):
        """A table's parts (schema 182, docs/adr/1030 §7): a depth over zero, a gap of zero or more, `once` only true."""
        d = self.fields({"height": (self.float, True), "gap": (self.float, False), "once": (self.true_flag, False)})(v)
        if not (math.isfinite(d["height"]) and 0 < d["height"] <= MAX_TABLE_SIZE):
            self.path.append("height")
            self.fail("bad_value", "tablo parçasının derinliği sıfırdan büyük ve sonlu olmalı")
        if not (math.isfinite(d.get("gap", 0.0)) and 0 <= d.get("gap", 0.0) <= MAX_TABLE_SIZE):
            self.path.append("gap")
            self.fail("bad_value", "tablo parçaları arasındaki aralık sıfır ya da daha büyük olmalı")
        return d

    def extraction_source(self, v):
        """A data extraction table's source (schema 182, docs/adr/1030 §6): its recipe (a name, columns), what it read
        (paths and SHA-256 digests), its rows' keys (unique, not empty) and the cells last extracted (one line each)."""
        lines = lambda rs: [[self.text(w) for w in self.array(lambda x: x)(r)] for r in self.array(lambda x: x)(rs)]  # noqa: E731
        read = self.fields({"path": (self.text, True), "digest": (self.text, True)})
        d = self.fields({"kind": (self.enum(("extraction",)), True), "recipe": (lambda x: x, True),
                         "read": (self.array(read), False), "keys": (self.array(self.text), False),
                         "copy": (lines, False), "overrides": (self.enum(("replace",)), False)})(v)
        recipe = d["recipe"]
        if not (isinstance(recipe, dict) and isinstance(recipe.get("name"), str) and recipe["name"].strip()
                and isinstance(recipe.get("columns"), list) and recipe["columns"]):
            self.path.append("recipe")
            self.fail("bad_value", "çıkarım tarifinin adı ve sütunları olmalı")
        if any(not SHA256_HEX.fullmatch(r["digest"]) for r in d.get("read", [])):
            self.path.append("read")
            self.fail("bad_value", "okunan kaynağın özeti 64 onaltılık rakamlık bir SHA-256 olmalı")
        keys = d.get("keys", [])
        if any(not k for k in keys) or len(set(keys)) != len(keys):
            self.path.append("keys")
            self.fail("bad_value", "çıkarımın satır anahtarları boş olamaz ve her biri bir kez geçer")
        if any("\n" in w or any(unicodedata.category(c) == "Cc" for c in w) for r in d.get("copy", []) for w in r):
            self.path.append("copy")
            self.fail("bad_value", "çıkarımın son kopyasının hücreleri tek satırdır")
        return d

    def table_schedule(self, v):
        if self.extraction and isinstance(v, dict) and v.get("kind") == "extraction":
            return self.extraction_source(v)
        # Schema 222 (docs/adr/8030): Emsal ve TAKS tablosu; its rows are the document's.
        if isinstance(v, dict) and v.get("kind") == "zoning":
            if not self.zoning:
                self.fail("unknown_field", "emsal ve TAKS tablosunun kaynağı şema 222'den beri yazılır")
            return self.fields({"kind": (self.enum(("zoning",)), True)})(v)
        # Schema 227 (docs/adr/8036): Otopark and Sığınak hesabı; their rows are the document's.
        if isinstance(v, dict) and v.get("kind") in ("parking", "shelter"):
            if not self.provision_tables:
                self.fail("unknown_field", "otopark ve sığınak hesabı tablolarının kaynağı şema 227'den beri yazılır")
            return self.fields({"kind": (self.enum(("parking", "shelter")), True)})(v)
        if self.tags and isinstance(v, dict) and v.get("kind") == "schedule":
            return self.arch_schedule(v)
        # A JSON part read as its contract's (spec §6): another type is a bad value, not a wrong CBOR type.
        if isinstance(v, dict) and "columns" in v and type(v["columns"]) is not list:
            self.path.append("columns")
            self.fail("bad_value", "blok çizelgesinin sütunları bir liste olmalı")
        d = self.fields({"kind": (self.enum(("blocks",)), True), "names": (self.array(self.text), False), "by": (self.text, False),
                         # Schema 122 (docs/adr/0721 §4): the further columns.
                         **({"columns": (self.array(self.text), False)} if self.schedule_columns else {})})(v)
        for key in ("names", "columns"):
            if key in d and not d[key]:
                self.path.append(key)
                self.fail("bad_value", "boş liste yazılmaz")
        return d

    def arch_schedule(self, v):
        """A schedule of the drawing's objects (schema 80, docs/adr/0344 §3): its kind, columns, filter, sort, grouping,
        total and the members the document wrote; a flag only when true, no empty list."""
        def true_only(x):
            x = self.bool(x)
            if x is not True:
                self.fail("bad_value", "false yazılmaz; varsayılandır")
            return x
        # Schema 131 (docs/adr/0733): the fixtures, the new fields, a type filter, headings and subtotals.
        extra = self.fixtures

        def type_name(v):
            # A type's name: one line, not blank, at most 200 letters (docs/adr/0733 §4).
            t = self.text(v)
            if not t.strip() or any(unicodedata.category(c) == "Cc" for c in t) or len(t) > 200:
                self.fail("bad_value", "tür süzgecinin her adı boş olmayan tek satırdır, en çok 200 harftir")
            return t
        later = {**{f: ("şema 220", self.opening_codes) for f in SCHEDULE_CODE_FIELDS},
                 **{f: ("şema 221", self.paiy_areas) for f in SCHEDULE_PAIY_FIELDS},
                 **{f: ("şema 223", self.land_shares) for f in SCHEDULE_LAND_FIELDS},
                 **{f: ("şema 228", self.room_list) for f in SCHEDULE_ROOM_LIST_FIELDS}}

        def field_of(read):
            # A field a later schema brought is unknown before it (docs/adr/8028, 8029), as the Rust reader says.
            def f(x):
                if isinstance(x, str) and x in later and not later[x][1]:
                    self.fail("unknown_field", f"çizelge sütunu “{x}” {later[x][0]} ister")
                return read(x)
            return f
        column = self.fields({"field": (field_of(self.enum(SCHEDULE_FIELDS + (SCHEDULE_EXTRA_FIELDS if extra else ())
                                                  + (SCHEDULE_SIZED_FIELDS if self.opening_types else ())
                                                  + (SCHEDULE_PROGRAM_FIELDS if self.building_program else ())
                                                  + (SCHEDULE_SPECIAL_FIELDS if self.special_doors else ())
                                                  + (SCHEDULE_SHARE_FIELDS if self.program_shares else ())
                                                  + (SCHEDULE_MULTI_SLIDE_FIELDS if self.multi_slide else ())
                                                  + (SCHEDULE_UNIT_FIELDS if self.unit_schedules else ())
                                                  + (SCHEDULE_CODE_FIELDS if self.opening_codes else ())
                                                  + (SCHEDULE_PAIY_FIELDS if self.paiy_areas else ())
                                                  + (SCHEDULE_LAND_FIELDS if self.land_shares else ())
                                                  + (SCHEDULE_ROOM_LIST_FIELDS if self.room_list else ()))), True),
                              "title": (self.text, False), "attr": (self.text, False)})
        flt = self.fields({"levels": (self.array(self.text), False), "phases": (self.array(self.enum(("existing", "demolish", "new", "temporary"))), False),
                           "forms": (self.array(self.opening_form), False), "layers": (self.array(self.text), False),
                           **({"types": (self.array(type_name), False)} if extra else {}),
                           **({"buildings": (self.array(self.text), False), "wings": (self.array(self.text), False),
                               "kinds": (self.array(self.enum(UNIT_KINDS + (("annex",) if self.land_shares else ()))), False)} if self.unit_schedules else {})})
        sort = self.fields({"column": (self.uint(32), True), "descending": (true_only, False),
                            **({"header": (true_only, False), "footer": (true_only, False)} if extra else {})})
        kinds = (("openings", "spaces", "columns", "walls") + (("fixtures",) if extra else ())
                 + (("units",) if self.unit_schedules else ()))
        d = self.fields({"kind": (self.enum(("schedule",)), True), "of": (self.enum(kinds), True),
                         "columns": (self.array(column), True), "filter": (flt, False), "sort": (self.array(sort), False),
                         "group": (true_only, False), "total": (true_only, False),
                         "members": (self.array(self.array(self.text)), False),
                         **({"units": (self.array(self.array(self.text)), False)} if self.unit_schedules else {}),
                         # Schema 221 (docs/adr/8029): a units schedule storey by storey.
                         **({"byLevel": (true_only, False)} if self.paiy_areas else {})})(v)
        if not 1 <= len(d["columns"]) <= 30:
            self.path.append("columns")
            self.fail("bad_value", "çizelgenin 1 ile 30 arası sütunu olur")
        for c in d["columns"]:
            if (c["field"] == "attr") != ("attr" in c):
                self.fail("bad_value", "öznitelik adı yalnız ve her öznitelik sütununda verilir")
        for s in d.get("sort", []):
            if s["column"] >= len(d["columns"]):
                self.fail("bad_value", "sıralama olmayan bir sütunu istiyor")
        for key in ("sort", "members", "units"):
            if key in d and not d[key]:
                self.path.append(key)
                self.fail("bad_value", "boş liste yazılmaz")
        # A units schedule's (docs/adr/0795): its filter its groups', its rows' units beside their members.
        flt_keys = set(d.get("filter", {}))
        if d["of"] == "units" and flt_keys & {"phases", "forms", "layers", "types"}:
            self.fail("bad_value", "bölüm çizelgesi tadilat durumu, biçim, katman ve tür adıyla süzülmez")
        if d.get("byLevel") and d["of"] != "units":
            self.fail("bad_value", "kat kat satırlar yalnız bölüm çizelgesindedir")
        if d["of"] != "units" and flt_keys & {"buildings", "wings", "kinds"}:
            self.fail("bad_value", "bina, kanat ve bölüm türü süzgeci yalnız bölüm çizelgesindedir")
        if "units" in d and (d["of"] != "units" or len(d["units"]) != len(d.get("members", []))
                             or any(not u.strip() for r in d["units"] for u in r)):
            self.fail("bad_value", "satırların bölümleri yalnız bölüm çizelgesinde, satır başına bir liste ve boş "
                                   "olmayan kimliklerle yazılır")
        return d

    def tag_fields(self, v):
        """A tag's fields (schema 80, docs/adr/0344 §1), as the contract's JSON has them; the frame only when not a circle,
        the leader only when on, no empty words."""
        def not_circle(x):
            x = self.enum(("circle", "hexagon", "rectangle", "rounded", "none", "ellipse"))(x)
            if x == "circle":
                self.fail("bad_value", "varsayılan çerçeve (circle) yazılmaz")
            if x == "ellipse" and not self.ellipse_tags:
                # Schema 219 (docs/adr/8027): before it a tag's frame was one of five.
                self.fail("unknown_field", "etiketin elips çerçevesi (ellipse) şema 219 ister")
            return x
        def true_only(x):
            x = self.bool(x)
            if x is not True:
                self.fail("bad_value", "false yazılmaz; varsayılandır")
            return x
        f = self.fields({"of": (self.text, True), "at": (self.jpoint, True), "content": (self.text, False),
                         "shape": (not_circle, False), "size": (self.float, False), "leader": (true_only, False),
                         "text": (self.text, False), "anchor": (self.jpoint, False),
                         "broken": (self.enum(("targetGone",)), False)})(v)
        bad = lambda words: self.fail("bad_value", words)  # noqa: E731
        if not f["of"].strip():
            bad("Etiketin nesnesi verilmeli.")
        if not (math.isfinite(f["at"]["x"]) and math.isfinite(f["at"]["y"])):
            bad("Etiketin yerinin koordinatları sonlu olmalı.")
        if "content" in f:
            c = f["content"]
            if not c.strip() or len(c) > 200 or c.count("\n") + 1 > 6:
                bad("Etiketin şablonu boş olamaz, en çok 200 harf ve 6 satırdır.")
            for name in [part.split("}")[0] for part in c.split("{")[1:]]:
                if name in ("code", "size"):
                    if not self.opening_codes:
                        # Schema 220 (docs/adr/8028): before it neither was a place.
                        self.fail("unknown_field", "etiketin doğrama kodu ya da ölçü yeri ({code}, {size}) şema 220 ister")
                    continue
                if not (name in TAG_PLACES or (name.startswith("attr:") and name[5:].strip())):
                    bad(f"Şablonda bilinmeyen yer “{{{name}}}”.")
        if "size" in f and not (math.isfinite(f["size"]) and 0 < f["size"] <= 50):
            bad("Etiketin yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı.")
        if f.get("text") == "":
            bad("boş yazı yazılmaz")
        return f

    def viewmark_fields(self, v):
        """A view mark's fields (schema 81, docs/adr/0345 §1), as the contract's JSON has them; a flag only when true,
        no empty number or words; then the contract's rule (`ViewMarkFields::problem`)."""
        def true_only(x):
            x = self.bool(x)
            if x is not True:
                self.fail("bad_value", "false yazılmaz; varsayılandır")
            return x
        target = self.fields({"view": (self.text, False), "sheet": (self.text, False), "item": (self.text, False)})
        words = self.fields({"top": (self.text, True), "bottom": (self.text, True)})
        f = self.fields({"form": (self.enum(("section", "elevation", "detail")), True), "points": (self.array(self.jpoint), True),
                         "radius": (self.float, False), "at": (self.jpoint, False), "angle": (self.float, False),
                         "flip": (true_only, False), "mark": (self.text, False), "target": (target, False),
                         "size": (self.float, False), "words": (words, False), "broken": (self.enum(("targetGone",)), False)})(v)
        bad = lambda words: self.fail("bad_value", words)  # noqa: E731
        pts = f["points"]
        if not all(math.isfinite(p["x"]) and math.isfinite(p["y"]) for p in pts):
            bad("İşaretin noktalarının koordinatları sonlu olmalı.")
        if f["form"] == "section":
            if not 2 <= len(pts) <= 32:
                bad("Kesitin kesme çizgisi 2 ile 32 arası nokta ister.")
            if any(pts[k] == pts[k + 1] for k in range(len(pts) - 1)):
                bad("Kesme çizgisinin art arda iki noktası aynı olamaz.")
        elif len(pts) != 1:
            bad("Görünüş ve detay tek nokta ister.")
        if f["form"] == "detail":
            if not ("radius" in f and math.isfinite(f["radius"]) and f["radius"] > 0):
                bad("Detayın sınırının yarıçapı sıfırdan büyük olmalı.")
        elif "radius" in f:
            bad("Yarıçap yalnız detayın sınırınındır.")
        if "at" in f and not (math.isfinite(f["at"]["x"]) and math.isfinite(f["at"]["y"])):
            bad("Balonun yerinin koordinatları sonlu olmalı.")
        if "angle" in f and not math.isfinite(f["angle"]):
            bad("Bakış yönü sonlu olmalı.")
        if f.get("mark") == "":
            bad("boş numara yazılmaz")
        if len(f.get("mark", "")) > 16 or any(unicodedata.category(c) == "Cc" for c in f.get("mark", "")):
            bad("İşaretin numarası en çok 16 harftir, denetim karakteri olmaz.")
        if "size" in f and not (math.isfinite(f["size"]) and 0 < f["size"] <= 50):
            bad("İşaretin yazı yüksekliği sıfırdan büyük, en çok 50 mm olmalı.")
        t = f.get("target")
        if t is not None:
            if any(not x.strip() for x in t.values()):
                bad("Hedefin kimlikleri boş olamaz.")
            if set(t) not in ({"view"}, {"sheet", "item"}):
                bad("Hedef ya bir adlı görünümdür ya da bir paftadaki görünüm penceresi.")
        w = f.get("words")
        if w is not None:
            if not w["top"] and not w["bottom"]:
                bad("boş yazı yazılmaz")
            if any(len(x) > 128 or any(unicodedata.category(c) == "Cc" for c in x) for x in w.values()):
                bad("İşaretin yazısı en çok 128 harftir, denetim karakteri olmaz.")
        return f

    def slab_fields(self, v):
        """A slab's fields (schema 123, docs/adr/0722 §1), as the contract's JSON has them: each only when not its
        default (a floor, a top on its level, no edge runs, summed); then the contract's rule (`SlabFields::problem`)."""
        covering = self.covering

        def not_default(read, default, words):
            def check(x):
                x = read(x)
                if x == default:
                    self.fail("bad_value", words)
                return x
            return check
        def run(x):
            r = self.fields({"pts": (self.array(self.jpoint), True), "bulges": (self.array(self.float), False)})(x)
            if len(r["pts"]) < 2 or not all(math.isfinite(p["x"]) and math.isfinite(p["y"]) for p in r["pts"]):
                self.fail("bad_value", "Kenarın her parçası en az iki sonlu noktadır.")
            if "bulges" in r and (len(r["bulges"]) + 1 != len(r["pts"]) or not all(math.isfinite(b) for b in r["bulges"])):
                self.fail("bad_value", "Kenar parçasının her kenarının bir sonlu bükümü olmalı.")
            return r
        edge = self.fields({"kind": (self.enum(("railing", "parapet")), True), "width": (self.float, True),
                            "runs": (not_default(self.array(run), [], "boş kenar parçası listesi yazılmaz"), False)})
        f = self.fields({"parts": (self.array(self.space_part), True),
                         "role": (not_default(self.enum(("floor", "balcony", "terrace")
                                                        + (("raft",) if self.arch_version >= ARCH_WITH_RAFTS else ())),
                                              "floor", "varsayılan tür ('floor') yazılmaz"), False),
                         "thickness": (self.float, True),
                         "offset": (not_default(self.float, 0.0, "sıfır kot farkı yazılmaz"), False),
                         "arch": (not_default(self.arch_info, {}, "boş mimari bilgi yazılmaz"), False),
                         "material": (self.text, False), "edge": (edge, False),
                         **({"covering": (covering, False)} if self.arch_version >= ARCH_WITH_COVERINGS else {}),
                         "excluded": (not_default(self.bool, False, "false yazılmaz; varsayılandır"), False),
                         # Schema 138 (docs/adr/0771 §4): an outline bound to its walls or its space.
                         **({"bound": (self.slab_bound, False)} if self.building_parts else {}),
                         # Schema 148 (docs/adr/0785): the project material it binds to.
                         **({"materialId": (self.material_ref, False)} if self.materials else {}),
                         # Schema 232 (docs/adr/8040 §2): its layers besides its structure.
                         **({"layers": (self.slab_layers_field, False)} if self.slab_layers else {})})(v)
        bad = lambda words: self.fail("bad_value", words)  # noqa: E731
        if "covering" in f and any(key in f for key in ("edge", "layers", "role")):
            bad("Kaplama, kenarı veya katmanları olan bir döşeme, balkon ya da teras olamaz.")
        if not f["parts"]:
            bad("Döşemenin sınırı yok: en az bir halka verin.")
        total = sum(len(p["outer"]["pts"]) + sum(len(h["pts"]) for h in p.get("holes", [])) for p in f["parts"])
        if total > SPACE_MAX_POINTS:
            bad(f"Döşemenin halkalarında {total} köşe var; en çok {SPACE_MAX_POINTS}.")
        if not (math.isfinite(f["thickness"]) and 0 < f["thickness"] <= MAX_SLAB_THICKNESS):
            bad("Döşemenin kalınlığı sıfırdan büyük, en çok 5 m olmalı.")
        if "offset" in f and not (math.isfinite(f["offset"]) and abs(f["offset"]) <= MAX_SLAB_OFFSET):
            bad("Döşemenin kata göre kotu sonlu, en çok ±100 m olmalı.")
        m = f.get("material")
        if m is not None and (not m.strip() or m.strip() != m or any(unicodedata.category(c) == "Cc" for c in m) or len(m) > MAX_SLAB_MATERIAL):
            bad("Döşemenin malzemesi boş, kenarı boşluklu ya da denetim karakterli olamaz; en çok 120 karakter.")
        e = f.get("edge")
        if e is not None and not (math.isfinite(e["width"]) and 0 < e["width"] <= MAX_SLAB_EDGE):
            bad("Kenarın eni sıfırdan büyük, en çok 2 m olmalı.")
        return f

    def beam_fields(self, v):
        """A beam's fields (schema 234, docs/adr/8041 §1): its axis (at least two points, at most 1000, none twice in a
        row), its width (over 0, at most 3 m) and height (over 0, at most 5 m); its justification, offset (at most ±10
        m), number and material only when not their defaults. The contract's rule (`BeamFields::problem`)."""
        def text(x):
            x = self.text(x)
            if not x.strip() or x.strip() != x or any(unicodedata.category(c) == "Cc" for c in x) or len(x) > 120:
                self.fail("bad_value", "Boş, kenarı boşluklu ya da denetim karakterli metin yazılmaz; en çok 120 karakter.")
            return x
        def justify(x):
            j = self.enum(("left", "center", "right"))(x)
            if j == "center":
                self.fail("bad_value", "varsayılan hiza ('center') yazılmaz")
            return j
        def offset(x):
            x = self.float(x)
            if x == 0:
                self.fail("bad_value", "varsayılan kot farkı (0) yazılmaz")
            return x
        def role(x):
            footings = ("padFooting", "stripFooting") if self.arch_version >= ARCH_WITH_FOOTINGS else ()
            r = self.enum(("beam", "lintel", "bondBeam") + footings)(x)
            if r == "beam":
                self.fail("bad_value", "varsayılan tür ('beam') yazılmaz")
            return r
        # Schema 236 (docs/adr/8041 §3): its role and its base over its storey's floor.
        roles = {"role": (role, False), "baseOffset": (self.float, False)} if self.beam_roles else {}
        # Architecture data 42 (docs/adr/8173): a profile, the band's covering.
        profiles = {"covering": (self.covering, False)} if self.arch_version >= ARCH_WITH_PROFILES else {}
        f = self.fields({"pts": (self.array(self.jpoint), True), "width": (self.float, True), "height": (self.float, True),
                         "justify": (justify, False), "offset": (offset, False), **roles, "tag": (text, False),
                         "material": (text, False), **profiles, "arch": (self.arch_info, False)})(v)
        if "covering" in f:
            if f.get("role", "beam") != "beam":
                self.fail("bad_value", "Lento, hatıl ve temel profil olamaz; profilin türü Kiriş olmalı.")
            if "baseOffset" not in f:
                self.fail("bad_value", "Profilin kattan yüksekliği verilmeli: profil katın döşemesinden o kadar yukarıda durur.")
        pts = f["pts"]
        if not 2 <= len(pts) <= 1000:
            self.fail("bad_value", f"Kirişin ekseni en az iki, en çok 1000 noktadır; {len(pts)} verildi.")
        if any(not (math.isfinite(p["x"]) and math.isfinite(p["y"])) for p in pts):
            self.fail("bad_value", "Kirişin ekseninin noktaları sonlu olmalı.")
        if any(a == b for a, b in zip(pts, pts[1:])):
            self.fail("bad_value", "Kirişin ekseninde art arda iki aynı nokta var; birini kaldırın.")
        if not (math.isfinite(f["width"]) and 0 < f["width"] <= 3):
            self.fail("bad_value", "Kirişin genişliği sıfırdan büyük, en çok 3 m olmalı.")
        if not (math.isfinite(f["height"]) and 0 < f["height"] <= 5):
            self.fail("bad_value", "Kirişin yüksekliği sıfırdan büyük, en çok 5 m olmalı.")
        if "baseOffset" in f:
            if not (math.isfinite(f["baseOffset"]) and abs(f["baseOffset"]) <= 10):
                self.fail("bad_value", "Kirişin kattan yüksekliği en çok ±10 m olmalı.")
            if "offset" in f:
                self.fail("bad_value", "Kattan yüksekliği olan kirişin kot farkı olmaz: biri ya da öbürü verilir.")
        if "offset" in f and not (math.isfinite(f["offset"]) and abs(f["offset"]) <= 10):
            self.fail("bad_value", "Kirişin kot farkı en çok ±10 m olmalı.")
        return f

    def covering(self, x):
        """A covering's type and name (docs/adr/8070 §10): a slab's plate, a beam's profile (docs/adr/8173)."""
        kinds = ("CEILING", "CLADDING", "COPING", "FLOORING", "INSULATION", "MEMBRANE", "MOLDING",
                 "ROOFING", "SKIRTINGBOARD", "SLEEVING", "TOPPING", "WRAPPING", "USERDEFINED")
        c = self.fields({"predefined": (self.enum(kinds), True), "name": (self.text, False)})(x)
        name = c.get("name")
        if name is not None and (not name or name.strip() != name or len(name) > 120 or any(unicodedata.category(ch) == "Cc" for ch in name)):
            self.fail("bad_value", "Kaplama adı 1–120 karakter olmalı, kenar boşluğu veya denetim karakteri içeremez.")
        if c["predefined"] == "USERDEFINED" and name is None:
            self.fail("bad_value", "Kullanıcı tanımlı kaplama için ad gerekir.")
        return c

    def mass_fields(self, v):
        """A mass's fields (architecture data 45, docs/adr/8178): its footprint (one part or more, each an outer ring of
        three corners or more, or two with an arc, and its holes; at most 10000 corners in all), its height (over 0, at
        most 300 m); its bottom over its storey's floor (at most ±100 m), its storey and its name (not blank, no space
        at its ends, no control character, at most 80 characters) only when not their defaults. The contract's rule
        (`MassFields::problem`)."""
        def ring(x):
            r = self.fields({"pts": (self.array(self.jpoint), True), "bulges": (self.array(self.float), False)})(x)
            n = len(r["pts"])
            curved = any(b != 0 for b in r.get("bulges", []))
            if n < 3 and not (n == 2 and curved):
                self.fail("bad_value", f"Kütlenin halkası en az üç köşedir; {n} verildi.")
            if any(not (math.isfinite(p["x"]) and math.isfinite(p["y"])) for p in r["pts"]):
                self.fail("bad_value", "Halkanın köşelerinin koordinatları sonlu olmalı.")
            if "bulges" in r and len(r["bulges"]) != n:
                self.fail("bad_value", f"Halkanın {n} köşesi, {len(r['bulges'])} bükümü var; eşit olmalı.")
            if any(not math.isfinite(b) for b in r.get("bulges", [])):
                self.fail("bad_value", "Halkanın bükümleri sonlu olmalı.")
            return r
        def part(x):
            p = self.fields({"outer": (ring, True), "holes": (self.array(ring), False)})(x)
            if "holes" in p and not p["holes"]:
                self.fail("bad_value", "boş delik listesi yazılmaz")
            return p
        def offset(x):
            x = self.float(x)
            if x == 0:
                self.fail("bad_value", "varsayılan kot farkı (0) yazılmaz")
            return x
        f = self.fields({"parts": (self.array(part), True), "height": (self.float, True), "offset": (offset, False),
                         "arch": (self.arch_info, False), "name": (self.text, False)})(v)
        if not f["parts"]:
            self.fail("bad_value", "Kütlenin oturumu yok: en az bir halka verin.")
        total = sum(len(p["outer"]["pts"]) + sum(len(h["pts"]) for h in p.get("holes", [])) for p in f["parts"])
        if total > 10000:
            self.fail("bad_value", f"Kütlenin halkalarında {total} köşe var; en çok 10000.")
        h = f["height"]
        if not (math.isfinite(h) and 0 < h <= 300):
            self.fail("bad_value", f"Kütlenin yüksekliği sıfırdan büyük, en çok 300 m olmalı; {h} verildi.")
        o = f.get("offset", 0.0)
        if not (math.isfinite(o) and abs(o) <= 100):
            self.fail("bad_value", f"Kütlenin kata göre tabanı sonlu, en çok ±100 m olmalı; {o} verildi.")
        name = f.get("name")
        if name is not None and (name.strip() == "" or name.strip() != name or len(name) > 80
                                 or any(unicodedata.category(c) == "Cc" for c in name)):
            self.fail("bad_value", "Kütlenin adı boş, kenarı boşluklu ya da denetim karakterli olamaz; en çok 80 karakter.")
        return f

    def railing_fields(self, v):
        """A railing's fields (schema 242, docs/adr/8045 §3): its line (at least two points, three when closed, at most
        1000, none twice in a row, a closed one's last not its first), its height (over 0, at most 3 m) and its top
        rail's width (over 0, at most 0.5 m); whether it closes, its infill, its balusters' clear gap (over 0, at most
        1 m) and its offset (at most ±10 m) only when not their defaults. The contract's rule
        (`RailingFields::problem`)."""
        def closed(x):
            if self.bool(x) is not True:
                self.fail("bad_value", "varsayılan açık korkuluk (false) yazılmaz")
            return True
        def infill(x):
            i = self.enum(("balusters", "glass", "solid"))(x)
            if i == "balusters":
                self.fail("bad_value", "varsayılan dolgu ('balusters') yazılmaz")
            return i
        def offset(x):
            x = self.float(x)
            if x == 0:
                self.fail("bad_value", "varsayılan kot farkı (0) yazılmaz")
            return x
        f = self.fields({"pts": (self.array(self.jpoint), True), "closed": (closed, False),
                         "height": (self.float, True), "width": (self.float, True), "infill": (infill, False),
                         "gap": (self.float, False), "offset": (offset, False), "arch": (self.arch_info, False)})(v)
        pts = f["pts"]
        n = len(pts)
        shut = f.get("closed", False)
        least = 3 if shut else 2
        if not least <= n <= 1000:
            self.fail("bad_value", f"Korkuluğun çizgisi {'kapalıyken' if shut else 'açıkken'} en az {least}, en çok 1000 noktadır; {n} verildi.")
        if any(not (math.isfinite(p["x"]) and math.isfinite(p["y"])) for p in pts):
            self.fail("bad_value", "Korkuluğun çizgisinin noktaları sonlu olmalı.")
        if any(a == b for a, b in zip(pts, pts[1:])) or (shut and pts[0] == pts[-1]):
            self.fail("bad_value", "Korkuluğun çizgisinde art arda iki aynı nokta var; birini kaldırın (kapalı korkuluğun ilk noktası sonda yinelenmez).")
        if not (math.isfinite(f["height"]) and 0 < f["height"] <= 3):
            self.fail("bad_value", "Korkuluğun yüksekliği sıfırdan büyük, en çok 3 m olmalı.")
        if not (math.isfinite(f["width"]) and 0 < f["width"] <= 0.5):
            self.fail("bad_value", "Korkuluğun küpeşte eni sıfırdan büyük, en çok 0.5 m olmalı.")
        if "gap" in f and not (math.isfinite(f["gap"]) and 0 < f["gap"] <= 1):
            self.fail("bad_value", "Korkuluğun çubuk aralığı sıfırdan büyük, en çok 1 m olmalı.")
        if "offset" in f and not (math.isfinite(f["offset"]) and abs(f["offset"]) <= 10):
            self.fail("bad_value", "Korkuluğun kot farkı en çok ±10 m olmalı.")
        return f

    def roof_fields(self, v):
        """A roof's fields (schema 237, docs/adr/8044 §1): its eaves line (at least three points, at most 1000, none twice
        in a row, the last not the first), a slope (above 0, at most 500 per cent) or null for each edge; its offset (at
        most ±10 m), thickness (above 0, at most 2 m), overhang (0 to 5 m) and covering only when given. The contract's
        rule (`RoofFields::problem`)."""
        def text(x):
            x = self.text(x)
            if not x.strip() or x.strip() != x or any(unicodedata.category(c) == "Cc" for c in x) or len(x) > 120:
                self.fail("bad_value", "Boş, kenarı boşluklu ya da denetim karakterli metin yazılmaz; en çok 120 karakter.")
            return x
        def offset(x):
            x = self.float(x)
            if x == 0:
                self.fail("bad_value", "varsayılan kot farkı (0) yazılmaz")
            return x
        def slope(x):
            if x is None:
                return None
            x = self.float(x)
            if not (math.isfinite(x) and 0 < x <= 500):
                self.fail("bad_value", "Çatının eğimi sıfırdan büyük, en çok %500 olmalı (kalkan: eğimsiz).")
            return x
        labels = {"chimney": "Duman bacasının", "vent": "Hava bacasının", "window": "Çatı penceresinin",
                  "downpipe": "İniş borusunun"}
        kinds = ("chimney", "vent", "window", "downpipe")
        def part(x):
            q = self.fields({"kind": (self.enum(kinds), True), "at": (self.jpoint, True),
                             "width": (self.float, True), "depth": (self.float, True),
                             "rotation": (self.float, False), "rise": (self.float, False)})(x)
            whose = labels[q["kind"]]
            # Schema 240 (docs/adr/8044 §8): a downpipe among them.
            if q["kind"] == "downpipe" and not self.roof_downpipes:
                self.fail("unknown_field", "çatının iniş boruları (downpipe) şema 240 ister")
            if not (math.isfinite(q["at"]["x"]) and math.isfinite(q["at"]["y"])):
                self.fail("bad_value", f"{whose} yeri sonlu olmalı.")
            for k, words in (("width", "eni"), ("depth", "derinliği")):
                if not (math.isfinite(q[k]) and 0 < q[k] <= 10):
                    self.fail("bad_value", f"{whose} {words} sıfırdan büyük, en çok 10 m olmalı.")
            if "rotation" in q and not math.isfinite(q["rotation"]):
                self.fail("bad_value", "Dönüş sonlu olmalı.")
            if "rise" in q:
                if q["kind"] == "window":
                    self.fail("bad_value", "Çatı penceresi çatının düzlemindedir; yüksekliği verilmez.")
                if q["kind"] == "downpipe":
                    self.fail("bad_value", "İniş borusu oluktan zemine iner; yüksekliği verilmez.")
                if not (math.isfinite(q["rise"]) and abs(q["rise"]) <= 10):
                    self.fail("bad_value", f"{whose} yüksekliği en çok ±10 m olmalı.")
            return q
        def parts(x):
            ps = self.array(part)(x)
            if not ps:
                self.fail("bad_value", "boş parça listesi yazılmaz")
            if len(ps) > 100:
                self.fail("bad_value", "Bir çatıda en çok 100 baca ya da pencere olur.")
            return ps
        # Schema 238 (docs/adr/8044 §6): its chimneys, vents and windows.
        extra = {"parts": (parts, False)} if self.roof_parts else {}
        # Schema 239 (docs/adr/8044 §8): its gutter, its width, and its snow guard, its distance in from the eaves.
        def gutter(x):
            g = self.float(x)
            if not (math.isfinite(g) and 0 < g <= 0.5):
                self.fail("bad_value", "Çatının oluğu sıfırdan büyük, en çok 0.5 m olmalı.")
            return g
        def snow_guard(x):
            d = self.float(x)
            if not (math.isfinite(d) and 0 <= d <= 2):
                self.fail("bad_value", "Kar siperliğinin saçaktan uzaklığı sıfırla 2 m arasında olmalı.")
            return d
        if self.roof_edges:
            extra = {**extra, "gutter": (gutter, False), "snowGuard": (snow_guard, False)}
        f = self.fields({"pts": (self.array(self.jpoint), True), "slopes": (self.array(slope), True),
                         "offset": (offset, False), "thickness": (self.float, False), "overhang": (self.float, False),
                         "material": (text, False), **extra, "arch": (self.arch_info, False)})(v)
        pts = f["pts"]
        n = len(pts)
        if not 3 <= n <= 1000:
            self.fail("bad_value", f"Çatının saçak çizgisi en az üç, en çok 1000 noktadır; {n} verildi.")
        if any(not (math.isfinite(p["x"]) and math.isfinite(p["y"])) for p in pts):
            self.fail("bad_value", "Çatının saçak çizgisinin noktaları sonlu olmalı.")
        if any(pts[i] == pts[(i + 1) % n] for i in range(n)):
            self.fail("bad_value", "Çatının saçak çizgisinde art arda iki aynı nokta var; birini kaldırın.")
        if len(f["slopes"]) != n:
            self.fail("bad_value", f"Çatının her kenarının bir eğimi (ya da kalkanı) olur: {n} kenar, {len(f['slopes'])} eğim verildi.")
        if "offset" in f and not (math.isfinite(f["offset"]) and abs(f["offset"]) <= 10):
            self.fail("bad_value", "Çatının kot farkı en çok ±10 m olmalı.")
        if "thickness" in f and not (math.isfinite(f["thickness"]) and 0 < f["thickness"] <= 2):
            self.fail("bad_value", "Çatının kalınlığı sıfırdan büyük, en çok 2 m olmalı.")
        if "overhang" in f and not (math.isfinite(f["overhang"]) and 0 <= f["overhang"] <= 5):
            self.fail("bad_value", "Çatının saçağı sıfırla 5 m arasında olmalı.")
        return f

    def slab_layers_field(self, v):
        """A slab's layers besides its structure (schema 232, docs/adr/8040 §2): those over it and those under it, each
        list only when not empty, each layer its kind, its thickness (above 0, at most 1 m) and its material; at most 8
        a side. The contract's rule (`SlabLayers::problem`)."""
        layer = self.fields({"kind": (self.enum(("finish", "screed", "insulation", "waterproofing", "plaster")), True),
                             "thickness": (self.float, True), "material": (self.text, False)})
        def side(x):
            r = self.array(layer)(x)
            if not r:
                self.fail("bad_value", "boş katman listesi yazılmaz")
            if len(r) > 8:
                self.fail("bad_value", "Döşemenin bir yanında en çok 8 katman olur.")
            for item in r:
                if not (math.isfinite(item["thickness"]) and 0 < item["thickness"] <= 1.0):
                    self.fail("bad_value", "Katmanın kalınlığı sıfırdan büyük, en çok 1 m olmalı.")
                m = item.get("material")
                if m is not None and (not m.strip() or m.strip() != m or any(unicodedata.category(c) == "Cc" for c in m) or len(m) > MAX_SLAB_MATERIAL):
                    self.fail("bad_value", "Katmanın malzemesi boş, kenarı boşluklu ya da denetim karakterli olamaz; en çok 120 karakter.")
            return r
        f = self.fields({"over": (side, False), "under": (side, False)})(v)
        if not f:
            self.fail("bad_value", "boş katmanlar yazılmaz")
        return f

    def slab_bound(self, v):
        """A slab's bound (schema 138, docs/adr/0771 §4): walls round a seed or a space; each field only when not its
        default (outer faces, no offset, no walls, not broken)."""
        def not_default(read, default, words):
            def check(x):
                x = read(x)
                if x == default:
                    self.fail("bad_value", words)
                return x
            return check
        edge_link = self.fields({"edge": (self.uint(32), True), "wall": (self.text, True), "segment": (self.uint(32), True),
                                 "face": (self.uint(32), False), "offset": (self.float, True), "locked": (self.bool, True)})
        edges = self.fields({"reference": (self.space_part, True), "links": (self.array(edge_link), True)})
        b = self.fields({"source": (self.enum(("walls", "space", "edges")), True), "seed": (self.jpoint, False),
                         "face": (not_default(self.enum(("outline", "room")), "outline", "varsayılan yüz ('outline') yazılmaz"), False),
                         "space": (self.text, False),
                         "offset": (not_default(self.float, 0.0, "sıfır öteleme yazılmaz"), False),
                         "uids": (not_default(self.array(self.text), [], "boş duvar listesi yazılmaz"), False),
                         "broken": (self.enum(("lostEnclosure", "sourceGone", "edgeSourceGone", "edgeShapeInvalid")), False),
                         "edges": (edges, False)})(v)
        if (b["source"] == "walls") != ("seed" in b) or (b["source"] == "space") != ("space" in b):
            self.fail("bad_value", "Duvarlara bağlı döşemenin iç noktası, mahale bağlının mahali verilir; ötekisi verilmez.")
        if "offset" in b and not (math.isfinite(b["offset"]) and abs(b["offset"]) <= 10):
            self.fail("bad_value", "Kenar ötelemesi en çok ±10 m olur.")
        if (b["source"] == "edges") != ("edges" in b) or ("edges" in b and "offset" in b):
            self.fail("bad_value", "Tekil kenar bağlantıları yalnız edges kaynağında, ortak öteleme olmadan yazılır.")
        if "edges" in b:
            if self.arch_version < ARCH_WITH_SLAB_EDGE_BINDINGS:
                self.fail("unknown_field", "tekil döşeme kenar bağları mimari veri sürümü 36'dan önce yok")
            e = b["edges"]
            ring = e["reference"]["outer"]
            n = len(ring["pts"])
            ids = [l["edge"] for l in e["links"]]
            if not 3 <= n <= 512 or any(ring.get("bulges", [])) or not ids or len(set(ids)) != len(ids) or max(ids) >= n:
                self.fail("bad_value", "Geçersiz doğrusal döşeme kenar kayıtları.")
            if any(not l["wall"].strip() or not math.isfinite(l["offset"]) or abs(l["offset"]) > 10 for l in e["links"]):
                self.fail("bad_value", "Kenar bağlantısının duvarı ve ±10 m içindeki ötelemesi verilir.")
        return b

    def table_sources(self, t):
        """A table's schedule is its source; a link joins its file source (docs/adr/0327 §4–§5)."""
        if "schedule" in t:
            if "source" in t:
                self.path.append("schedule")
                self.fail("bad_value", "çizelge yalnız blok çizelgesidir ve kaynakla birlikte yazılmaz")
            t["source"] = t.pop("schedule")
        if "link" in t:
            link = t.pop("link")
            src = t.get("source")
            if src is None or src["kind"] != "file":
                self.path.append("link")
                self.fail("bad_value", "bağ yalnız dosyadan gelen tablonun kaynağıyla yazılır")
            src.update(link)

    def cells_rules(self, t, n, m, refuse):
        """The contract's `cells_problem_of` (kentos_contracts::table_cells), in its order."""
        merges = t.get("merges", [])

        def hidden(r, c):
            return any(g["row"] <= r < g["row"] + g["rows"] and g["col"] <= c < g["col"] + g["cols"] and (g["row"], g["col"]) != (r, c) for g in merges)

        styles = t.get("styles", [])
        if len(styles) > MAX_CELL_STYLES:
            refuse("styles", f"bir tabloda en çok {MAX_CELL_STYLES} biçim olur")
        for k, st in enumerate(styles):
            if st["rows"] == 0 or st["cols"] == 0 or st["row"] + st["rows"] > n or st["col"] + st["cols"] > m:
                refuse("styles", f"{k + 1}. biçimin aralığı tablonun içinde olmalı")
            for what in ("color", "fill"):
                if what in st and not COLOUR.fullmatch(st[what]):
                    refuse("styles", f"{k + 1}. biçimin rengi “{st[what]}”; #rrggbb olmalı")
            if st.get("decimals", 0) > MAX_CELL_DECIMALS:
                refuse("styles", f"{k + 1}. biçimin basamağı en çok {MAX_CELL_DECIMALS} olur")
            if not any(x in st for x in ("align", "bold", "color", "fill", "decimals")):
                refuse("styles", f"{k + 1}. biçim hiçbir şey vermiyor")
        formulas = t.get("formulas", [])
        if len(formulas) > MAX_FORMULAS:
            refuse("formulas", f"bir tabloda en çok {MAX_FORMULAS} formül olur")
        seen = set()
        for f in formulas:
            r, c, words = f["row"], f["col"], f["formula"]
            if not (r < n and c < m):
                refuse("formulas", "formülün hücresi tablonun içinde olmalı")
            if hidden(r, c):
                refuse("formulas", "formülün hücresi birleşik bir alanın içinde")
            if not (words.startswith("=") and len(words.encode("utf-8")) > 1) or len(words) > MAX_FORMULA_LETTERS or any(unicodedata.category(x) == "Cc" for x in words):
                refuse("formulas", "formül “=” ile başlayan, tek satırlık bir yazıdır")
            if (r, c) in seen:
                refuse("formulas", "bir hücreye iki formül verildi")
            seen.add((r, c))
        fields = t.get("fields", [])
        if len(fields) > MAX_CELL_FIELDS:
            refuse("fields", f"bir tabloda en çok {MAX_CELL_FIELDS} alan olur")
        fielded = set()
        for f in fields:
            r, c = f["row"], f["col"]
            if not (r < n and c < m) or hidden(r, c):
                refuse("fields", "alanın hücresi tablonun içinde ve birleşik alanın sol üst hücresi olmalı")
            if (r, c) in seen:
                refuse("fields", "bir hücre hem formül hem alan olamaz")
            if (r, c) in fielded:
                refuse("fields", "bir hücreye iki alan verildi")
            fielded.add((r, c))
            why = self.field_source_problem(f["source"])
            if why:
                refuse("fields", why)
            fm = f.get("format")
            if fm is not None:
                if fm.get("decimals", 0) > 10:
                    refuse("fields", "alanın basamağı en çok 10 olur")
                if not fm:
                    refuse("fields", "boş biçim yazılmaz")

    def table_rules(self, t):
        """The contract's `TableShape::problem` (kentos_contracts::table), in its order: what it names is refused at its field."""
        def refuse(field, words):
            self.path.append(field)
            self.fail("bad_value", words)

        holds = lambda x: math.isfinite(x) and 0.0 < x <= MAX_TABLE_SIZE  # noqa: E731
        if not holds(t["height"]):
            refuse("height", f"tablonun yazı yüksekliği {t['height']}; sıfırdan büyük ve sonlu olmalı")
        rows, columns, cells = t["rows"], t["columns"], t["cells"]
        n, m = len(rows), len(columns)
        if not 0 < n <= MAX_TABLE_ROWS:
            refuse("rows", f"tablonun {n} satırı var")
        if not 0 < m <= MAX_TABLE_COLUMNS:
            refuse("columns", f"tablonun {m} sütunu var")
        if n * m > MAX_TABLE_CELLS:
            refuse("cells", f"tablonun {n * m} hücresi var")
        if not all(holds(h) for h in rows):
            refuse("rows", "bir satırın yüksekliği sıfırdan büyük ve sonlu değil")
        if not all(holds(w) for w in columns):
            refuse("columns", "bir sütunun genişliği sıfırdan büyük ve sonlu değil")
        if len(cells) != n or any(len(r) != m for r in cells):
            refuse("cells", "hücreler satır ve sütun sayısı kadar değil")
        for r in cells:
            for words in r:
                # Schema 182 (docs/adr/1030 §7): a line break, at most 20 lines.
                lines_ok = self.extraction and words.count("\n") < MAX_CELL_LINES
                if (any(unicodedata.category(c) == "Cc" and not (c == "\n" and lines_ok) for c in words)
                        or len(words) > MAX_CELL_LETTERS):
                    refuse("cells", "hücrede satır sonu ya da denetim karakteri var ya da harf çok")
        merges = t.get("merges", [])
        for k, g in enumerate(merges):
            if g["rows"] == 0 or g["cols"] == 0 or g["rows"] * g["cols"] < 2 or g["row"] + g["rows"] > n or g["col"] + g["cols"] > m:
                refuse("merges", f"{k + 1}. birleşik alan tablonun içinde ve birden çok hücre değil")
            for o in merges[:k]:
                if o["row"] < g["row"] + g["rows"] and g["row"] < o["row"] + o["rows"] and o["col"] < g["col"] + g["cols"] and g["col"] < o["col"] + o["cols"]:
                    refuse("merges", f"{k + 1}. birleşik alan öncekiyle örtüşüyor")
            for i in range(g["row"], g["row"] + g["rows"]):
                for j in range(g["col"], g["col"] + g["cols"]):
                    if (i, j) != (g["row"], g["col"]) and cells[i][j]:
                        refuse("merges", "birleşik alanın içindeki bir hücre boş değil")
        if "frame" in t:
            f = t["frame"]
            if not (math.isfinite(f) and f > 0.0 and 2.0 * f < min(math.fsum(columns), math.fsum(rows))):
                refuse("frame", f"tablonun çerçeve kalınlığı {f}; sıfırdan büyük, tablonun eninin ve boyunun yarısından küçük olmalı")
        if "aligns" in t and len(t["aligns"]) != m:
            refuse("aligns", "her sütunun hizası verilmeli")
        src = t.get("source")
        if src is not None:
            if src["kind"] == "blocks":
                if (any(not x.strip() for x in src.get("names", []) + src.get("columns", []))
                        or ("by" in src and not src["by"].strip())):
                    refuse("source", "blok çizelgesinin blok, öznitelik ve sütun adları boş olamaz")
                if len(src.get("columns", [])) > MAX_SCHEDULE_DATA:
                    refuse("source", f"blok çizelgesine en çok {MAX_SCHEDULE_DATA} sütun verilir")
            elif src["kind"] == "file":
                if "path" in src and (not src["path"].strip() or any(unicodedata.category(c) == "Cc" for c in src["path"])):
                    refuse("source", "tablonun bağlı dosyasının yolu boş olamaz")
                if "digest" in src and not SHA256_HEX.fullmatch(src["digest"]):
                    refuse("source", "bağlı dosyanın özeti 64 onaltılık rakamlık bir SHA-256 olmalı")
                if "copy" in src and (len(src["copy"]) > MAX_TABLE_ROWS or any(len(r) > MAX_TABLE_COLUMNS or any(any(unicodedata.category(c) == "Cc" for c in w) or len(w) > MAX_CELL_LETTERS for w in r) for r in src["copy"])):
                    refuse("source", "dosyanın gömülü kopyası bir tablonun sınırlarını aşıyor")
                name = src["name"]
                if not name.strip() or any(unicodedata.category(c) == "Cc" for c in name):
                    refuse("source", "kaynak dosyanın adı boş olamaz")
                if "sheet" in src and not src["sheet"].strip():
                    refuse("source", "kaynak sayfanın adı boş olamaz")
            elif src["kind"] in ("schedule", "zoning", "parking", "shelter"):
                pass  # Its columns are checked as it is read (`arch_schedule`); its rows are the document's.
            elif src["kind"] == "extraction":
                # Its copy is its heading, a row per key and a total, the recipe's columns wide (docs/adr/1030 §6).
                width = len(src["recipe"]["columns"])
                copy_ = src.get("copy", [])
                if width > m or (copy_ and (len(copy_) != 1 + len(src.get("keys", [])) + (1 if src["recipe"].get("total") else 0)
                                             or any(len(r) != width for r in copy_))):
                    refuse("source", "çıkarımın son kopyası başlık, her anahtar için bir satır ve toplamdır")
                if not t.get("header"):
                    refuse("source", "çıkarım tablosunun başlık satırı açık olmalı")
            elif not 0 < len(src["objects"]) <= MAX_SOURCE_OBJECTS:
                refuse("source", f"tablonun kaynağı {len(src['objects'])} nesne gösteriyor")
        self.cells_rules(t, n, m, refuse)

    # Hatches (docs/adr/0186).

    def hatch_pattern(self, v):
        table = {"type": (self.enum(HATCH_TYPES if self.hatches else HATCH_TYPES[:3]), True), "angle": (self.float, True), "spacing": (self.float, True)}
        if self.hatches:
            table.update(
                {
                    "name": (self.text, False),
                    "scale": (self.float, False),
                    "lines": (self.array(self.pattern_line), False),
                    "gradient": (self.hatch_gradient, False),
                }
            )
        if self.hatch_extras:
            # Schema 71 (docs/adr/0331 §2): where its lines are anchored; only lines' and a pattern's.
            table["origin"] = (self.point, False)
        if self.hatch_tiles:
            # The extension `kentos.hatch-tiles` (ADR 9388): a tile pattern's drawing.
            table["tile"] = (self.pattern_tile, False)
        p = self.fields(table)(v)
        self.pattern_rules(p)
        if "origin" in p:
            if p["type"] in ("solid", "gradient"):
                self.fail("bad_value", "dolu ve degrade taramanın başlangıç noktası olmaz")
            if not all(math.isfinite(p["origin"][k]) for k in ("x", "y")):
                self.fail("bad_value", "desenin başlangıç noktası sonlu olmalı")
        return p

    def pair(self, v):
        q = self.point(v)
        return [q["x"], q["y"]]

    def stagger_true(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "karonun “stagger”ı yanlışken yazılmaz")
        return True

    def pattern_tile(self, v):
        """A tile pattern's drawing (ADR 9388): svg or raster, an asset id, a size, an SVG's spacing and stagger."""
        t = self.fields({"kind": (self.enum(("svg", "raster")), True), "asset": (self.text, True), "size": (self.float, True),
                         "spacing": (self.pair, False), "stagger": (self.stagger_true, False)})(v)
        why = tile_problem(t)
        if why:
            self.fail("bad_value", f"desenin {why}")
        return t

    def dashes(self, v):
        if type(v) is list and not v:
            self.fail("bad_value", "kesik listesi boş; bütün çizgili ailede alan yazılmaz")
        return self.array(self.float)(v)

    def pattern_line(self, v):
        return self.fields({"angle": (self.float, True), "origin": (self.pair, True), "offset": (self.pair, True), "dashes": (self.dashes, False)})(v)

    def gradient_inverted(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "degradenin “inverted”ı yanlışken yazılmaz")
        return True

    def hatch_gradient(self, v):
        return self.fields({"shape": (self.enum(GRADIENT_SHAPES), True), "color2": (self.text, True), "inverted": (self.gradient_inverted, False)})(v)

    def assoc_ids(self, v):
        if type(v) is list and not v:
            self.fail("bad_value", "nesne listesi boş; nesnesi olmayan listenin alanı yazılmaz")
        return self.array(self.id16)(v)

    def hatch_assoc(self, v):
        # Schema 69 (docs/adr/0328 §3): a face's tie names its line work (`bounds`) and no closed object.
        table = {"outer": (self.id16, not self.hatch_boundaries), "islands": (self.assoc_ids, False), "cutouts": (self.assoc_ids, False), "seed": (self.point, True)}
        if self.hatch_boundaries:
            table["bounds"] = (self.assoc_ids, False)
        if self.hatch_gaps:
            table["gap"] = (self.float, False)
        a = self.fields(table)(v)
        if "gap" in a and ("outer" in a or not 0.0 < a["gap"] <= MAX_HATCH_GAP):
            self.fail("bad_value", "taramanın boşluk toleransı yalnız yüzün ilişkisinde, 0'dan büyük ve en çok 1000 m olur")
        if ("outer" in a) == ("bounds" in a):
            self.fail("bad_value", "taramanın ilişkisi ya kapalı nesneyi (outer) ya da sınır nesnelerini (bounds) gösterir")
        named = [*([a["outer"]] if "outer" in a else []), *a.get("bounds", []), *a.get("islands", []), *a.get("cutouts", [])]
        if len(named) - ("outer" in a) > MAX_ASSOC_OBJECTS:
            self.fail("bad_value", f"taramanın ilişkisi {len(named)} nesne gösteriyor; en çok {MAX_ASSOC_OBJECTS} olmalı")
        if len(set(named)) != len(named):
            self.fail("bad_value", "taramanın ilişkisi bir nesneyi iki kez gösteriyor")
        return a

    # A hatch's exact boundary (schema 69, docs/adr/0328 §1): the contract's form (kentos_contracts::boundary_problem),
    # in its order; whether a curve ends at its loop's points is the geometry's, not the file's.

    def xy(self, v):
        return self.fields({"x": (self.float, True), "y": (self.float, True)})(v)

    def hatch_curve(self, v):
        if type(v) is not dict:
            self.fail("wrong_type", "harita olmalı")
        if v.get("kind") == "ellipse":
            c = self.fields({"kind": (self.text, True), "c": (self.xy, True), "major": (self.xy, True), "ratio": (self.float, True), "t0": (self.float, True), "t1": (self.float, True)})(v)
            nums = [c["c"]["x"], c["c"]["y"], c["major"]["x"], c["major"]["y"], c["ratio"], c["t0"], c["t1"]]
            if not all(math.isfinite(x) for x in nums):
                self.fail("bad_value", "elips kenarında sonlu olmayan bir sayı var")
            if not 0.0 < c["ratio"] <= 1.0 or (c["major"]["x"] == 0.0 and c["major"]["y"] == 0.0):
                self.fail("bad_value", "elips kenarının büyük ekseni sıfır olamaz, oranı 0 ile 1 arasında olmalı")
            sweep = abs(c["t1"] - c["t0"])
            if sweep == 0.0 or sweep > 2 * math.pi * (1 + 1e-12):
                self.fail("bad_value", "elips kenarının açıklığı sıfır olamaz ve bir turu aşamaz")
            return c
        if v.get("kind") == "nurbs":
            c = self.fields({"kind": (self.text, True), "degree": (self.uint(32), True), "ctrl": (self.array(self.xy), True), "knots": (self.array(self.float), True), "weights": (self.array(self.float), False)})(v)
            p, ctrl, knots = c["degree"], c["ctrl"], c["knots"]
            n = len(ctrl)
            if not 1 <= p <= MAX_CURVE_DEGREE:
                self.fail("bad_value", f"NURBS kenarının derecesi {p}; 1 ile {MAX_CURVE_DEGREE} arasında olmalı")
            if n <= p or n > MAX_CURVE_POINTS:
                self.fail("bad_value", f"NURBS kenarının {n} denetim noktası var")
            if len(knots) != n + p + 1:
                self.fail("bad_value", f"NURBS kenarının {len(knots)} düğümü var; {n + p + 1} olmalı")
            if (not all(math.isfinite(q["x"]) and math.isfinite(q["y"]) for q in ctrl) or not all(math.isfinite(k) for k in knots)
                    or any(b < a for a, b in zip(knots, knots[1:])) or knots[p] >= knots[n]):
                self.fail("bad_value", "NURBS kenarının noktaları sonlu, düğümleri artan olmalı")
            if "weights" in c and (len(c["weights"]) != n or not all(math.isfinite(w) and w > 0 for w in c["weights"])):
                self.fail("bad_value", "NURBS kenarının ağırlıkları denetim noktaları kadar ve sıfırdan büyük olmalı")
            return c
        self.fail("bad_value", f"eğri kenarı “{v.get('kind')}” bilinmiyor (ellipse, nurbs)")

    def hatch_loop(self, v):
        def curve_or_null(c):
            return None if c is None else self.hatch_curve(c)
        lp = self.fields({"pts": (self.array(self.xy), True), "bulges": (self.array(self.float), False), "curves": (self.array(curve_or_null), False)})(v)
        pts, n = lp["pts"], len(lp["pts"])
        if n == 0 or n > MAX_LOOP_EDGES:
            self.fail("bad_value", f"tarama sınırının bir halkasında {n} nokta var")
        if not all(math.isfinite(q["x"]) and math.isfinite(q["y"]) for q in pts):
            self.fail("bad_value", "tarama sınırında sonlu olmayan bir nokta var")
        bulges = lp.get("bulges")
        if bulges is not None and (len(bulges) != n or not all(math.isfinite(b) for b in bulges)):
            self.fail("bad_value", "tarama sınırının bükümleri noktaları kadar ve sonlu olmalı")
        curves = lp.get("curves")
        if curves is not None:
            if len(curves) != n:
                self.fail("bad_value", "tarama sınırının eğrileri noktaları kadar olmalı")
            for i, c in enumerate(curves):
                if c is not None and bulges is not None and bulges[i] != 0.0:
                    self.fail("bad_value", "tarama sınırının eğri kenarının bükümü 0 olmalı")

        def curved(i):
            return (curves is not None and curves[i] is not None) or (bulges is not None and bulges[i] != 0.0)
        if n == 1 and not (curves is not None and curves[0] is not None):
            self.fail("bad_value", "tek noktalı halka kapalı bir eğri olmalı")
        if n == 2 and not (curved(0) or curved(1)):
            self.fail("bad_value", "iki noktalı halkanın en az bir kenarı eğri olmalı")
        return lp

    def hatch_boundary(self, v):
        loops = self.array(self.hatch_loop)(v)
        if not loops or len(loops) > MAX_BOUNDARY_LOOPS:
            self.fail("bad_value", f"tarama sınırında {len(loops)} halka var; en az 1 olmalı")
        return loops

    def sub_place(self, v):
        """A place on an object (docs/adr/0249 §1): its `kind`, then the numbers that kind has, each at most
        SUBREF_INDEX_LIMIT; a number its kind does not have is an unknown field."""
        n = 0
        kinds = tuple(k for k in SUBREF_PLACES if k != "along" or self.subref_extras)
        kind = None
        if type(v) is dict and "t" in v and not self.subref_extras:
            # The shortest key comes first: before schema 51 an along place's t is an unknown field.
            return self.fields({"kind": (self.text, True)})(v)
        if type(v) is dict and "kind" in v:
            kind = self.at("kind", self.enum(kinds), v["kind"])
            n = SUBREF_PLACES[kind]
        table = {"kind": (self.text, True)}
        for key in ("part", "ring", "index")[:n]:
            table[key] = (self.sub_index, True)
        if kind == "along":
            table["t"] = (self.fraction, True)
        return self.fields(table)(v)

    def fraction(self, v):
        x = self.float(v)
        if not (0.0 <= x <= 1.0):
            self.fail("bad_value", f"{x} 0 ile 1 arasında olmalı")
        return x

    def sub_path(self, v):
        path = self.array(self.sub_index)(v)
        if not path:
            self.fail("bad_value", "Başvurunun blok yolu boş: boşsa alan yazılmaz.")
        if len(path) > SUBREF_PATH_DEPTH:
            self.fail("bad_value", f"Başvurunun blok yolu {len(path)} düzey; en çok {SUBREF_PATH_DEPTH} olmalı.")
        return path

    def sub_index(self, v):
        x = self.uint(64)(v)
        if x > SUBREF_INDEX_LIMIT:
            self.fail("bad_value", f"{x} aralık dışında (0…{SUBREF_INDEX_LIMIT})")
        return x

    def subref(self, v):
        table = {"uid": (self.id16, True), "place": (self.sub_place, True), "broken": (self.text, False)}
        if self.subref_extras:
            table["path"] = (self.sub_path, False)
        r = self.fields(table)(v)
        if "broken" in r and r["broken"] not in SUBREF_BROKEN:
            self.fail("bad_value", f"Başvurunun kopma nedeni “{r['broken']}” bilinmiyor.")
        return r

    def dimension_refs(self, v):
        """What a dimension's points follow (docs/adr/0249 §4): `a`, `b`, `c`; references none of its points has
        are not written."""
        table = {"a": (self.subref, False), "b": (self.subref, False), "c": (self.subref, False)}
        if self.dim_rules:
            # Schema 60 (docs/adr/0320 §1): how the points no place names follow.
            # Schema 62 (docs/adr/0322): the axis's pair. Schema 118 (docs/adr/0711): the cut's.
            rules = ("curve", "edges", "pair") if self.dim_marks else ("curve", "edges")
            table["rule"] = (self.enum(rules + ("cross",) if self.dim_cross else rules), False)
        refs = self.fields(table)(v)
        if not any(k in refs for k in "abc"):
            self.fail("bad_value", "Ölçünün başvuruları boş: hiç başvuru yoksa alan yazılmaz.")
        return refs

    def pattern_rules(self, p):
        """A pattern's and a gradient's fields (docs/adr/0186 §1) as the commands check them; the first three kinds as
        they always were (their angle and spacing unread here)."""
        kind = p["type"]
        if kind not in ("pattern", "gradient") and not any(k in p for k in ("name", "scale", "lines", "gradient")):
            return
        fits = lambda x: math.isfinite(x) and abs(x) <= MAX_PATTERN_SIZE
        if kind != "pattern" and any(k in p for k in ("name", "scale", "lines", "tile")):
            self.fail("bad_value", "yalnız desen türündeki taramanın adı, ölçeği ve çizgi aileleri olur")
        if kind != "gradient" and "gradient" in p:
            self.fail("bad_value", "yalnız degrade taramanın ikinci rengi ve biçimi olur")
        if kind in ("lines", "cross") and not 0.0 < p["spacing"] <= MAX_PATTERN_SIZE:
            self.fail("bad_value", f"çizgi aralığı {p['spacing']}; sıfırdan büyük ve sonlu olmalı")
        if kind == "pattern":
            name = p.get("name", "")
            if all(c in WHITE_SPACE for c in name) or len(name) > MAX_PATTERN_NAME:
                self.fail("bad_value", f"desenin adı boş olamaz ve en çok {MAX_PATTERN_NAME} harf olabilir")
            scale = p.get("scale", math.nan)
            if not 0.0 < scale <= MAX_PATTERN_SIZE:
                self.fail("bad_value", f"desenin ölçeği {scale}; sıfırdan büyük ve sonlu olmalı")
            # A tile pattern (ADR 9388): its tile, no families.
            if "tile" in p:
                if p.get("lines"):
                    self.fail("bad_value", "karolu desenin çizgi ailesi olmaz")
                return
            lines = p.get("lines", [])
            if not 1 <= len(lines) <= MAX_PATTERN_LINES:
                self.fail("bad_value", f"desenin {len(lines)} çizgi ailesi var; en az 1, en çok {MAX_PATTERN_LINES} olmalı")
            for n, l in enumerate(lines, 1):
                dashes = l.get("dashes", [])
                if not all(fits(x) for x in [l["angle"], *l["origin"], *l["offset"], *dashes]):
                    self.fail("bad_value", f"desenin {n}. çizgi ailesinde sonlu olmayan ya da çok büyük bir sayı var")
                if l["offset"][1] == 0.0:
                    self.fail("bad_value", f"desenin {n}. çizgi ailesinin çizgileri arası 0")
                if len(dashes) > MAX_PATTERN_DASHES:
                    self.fail("bad_value", f"desenin {n}. çizgi ailesinde {len(dashes)} kesik var; en çok {MAX_PATTERN_DASHES} olmalı")
                if dashes and all(d == 0.0 for d in dashes):
                    self.fail("bad_value", f"desenin {n}. çizgi ailesinin kesiklerinin hepsi 0")
        if kind == "gradient":
            g = p.get("gradient")
            if g is None:
                self.fail("bad_value", "degrade taramanın ikinci rengi ve biçimi verilmeli")
            c = g["color2"]
            if not (len(c) == 7 and c[0] == "#" and all(x in "0123456789abcdefABCDEF" for x in c[1:])):
                self.fail("bad_value", f"degradenin ikinci rengi “{c}”; #RRGGBB biçiminde olmalı")

    def json_point(self, v):
        """A point as its JSON writes it: {x, y}."""
        return self.fields({"x": (self.float, True), "y": (self.float, True)})(v)

    def json_subref(self, v):
        """A place on an object as its JSON writes it (docs/adr/0249, 0326 §3): the object's id as text."""
        def uid(u):
            if type(u) is not str or not UUID_TEXT.fullmatch(u):
                self.fail("bad_value", "başvurunun nesnesi küçük harfli, tireli bir UUID olmalı")
            return u

        def place(p):
            if type(p) is not dict or "kind" not in p:
                self.fail("bad_value", "başvurunun yeri bir harita olmalı")
            return p

        return self.fields({"uid": (uid, True), "place": (place, True), "path": (self.array(self.uint(32)), False),
                            "broken": (self.text, False)})(v)

    def leader_arms(self, v):
        """A leader's other arms (docs/adr/0326 §1): some, each with its tip and bends, at most 63."""
        arms = self.array(self.fields({"pts": (self.array(self.json_point), True), "tip": (self.json_subref, False)}))(v)
        if not arms:
            self.fail("bad_value", "boş kol listesi yazılmaz")
        if len(arms) + 1 > MAX_LEADER_ARMS:
            self.fail("bad_value", f"bir kılavuzun en çok {MAX_LEADER_ARMS} kolu olur")
        for i, a in enumerate(arms):
            if not a["pts"]:
                self.fail("bad_value", f"{i + 2}. kolun ucu yok: her kolun en az bir noktası olmalı")
        return arms

    def leader_blocks(self, v):
        """A leader's content blocks: some inserts' ids, each once."""
        ids = self.array(self.text)(v)
        if not ids:
            self.fail("bad_value", "boş blok listesi yazılmaz")
        if len(set(ids)) != len(ids):
            self.fail("bad_value", "kılavuzun bir bloğu iki kez verilmiş")
        for u in ids:
            if not UUID_TEXT.fullmatch(u):
                self.fail("bad_value", "bloğun kimliği küçük harfli, tireli bir UUID olmalı")
        return ids

    def leader_styles(self, v):
        """The project's leader styles (docs/adr/0326 §4): the note's paper height over 0 and at most 1000 mm."""
        styles = self.array(self.fields({"id": (self.text, True), "name": (self.text, True), "height": (self.float, True),
                                         "arrow": (self.enum(LEADER_ARROWS_30), False), "arrowSize": (self.leader_arrow_size, False),
                                         "mask": (self.true_flag, False),
                                         # Schema 187 (docs/adr/1025): the note's text style, by name.
                                         **({"textStyle": (self.text, False)} if self.leader_text_styles else {})}))(v)
        for st in styles:
            t = st.get("textStyle")
            if t is not None and (not t.strip() or t.strip() != t or len(t.encode()) > 256
                                  or any(ord(c) < 32 or 127 <= ord(c) < 160 for c in t)):
                self.fail("bad_value", f"“{st['name']}” kılavuz stilinin yazı stili adı “{t}” geçersiz")
            if not 0 < st["height"] <= 1000:
                self.fail("bad_value", f"“{st['name']}” kılavuz stilinin not yüksekliği {st['height']:g} mm; sıfırdan büyük, en çok 1000 olmalı")
        return styles

    # ── Walls (schema 75, docs/adr/0339) ──────────────────────────────────────────────────────────────────────────

    def wall_colour(self, what):
        def read(v):
            c = self.text(v)
            if not COLOUR.fullmatch(c):
                self.fail("bad_value", f"{what} “{c}”; #RRGGBB olmalı")
            return c
        return read

    def wall_component(self, v):
        def weight(v):
            w = self.float(v)
            if not 0.0 <= w <= MAX_LINE_WEIGHT:
                self.fail("bad_value", f"bileşenin çizgi kalınlığı {w:g}; 0 ile 100 mm arasında olmalı")
            return w
        edge = self.fields({"color": (self.wall_colour("bileşenin çizgi rengi"), False), "lineWeight": (weight, False),
                            "lineType": (self.enum(("continuous", "dashed", "dashdot", "dotted")), False)})
        hatch = self.fields({"pattern": (self.text, True), "scale": (self.float, True), "angle": (self.float, True),
                             "color": (self.wall_colour("bileşenin tarama rengi"), False)})
        def priority(v):
            p = self.uint(8)(v)
            if not 1 <= p <= 9:
                self.fail("bad_value", f"bileşenin önceliği {p}; 1 ile 9 arasında olmalı")
            return p
        def wrap(v):
            if not self.bool(v):
                self.fail("bad_value", "dönmeyen bileşenin wrap'ı yazılmaz; alan yalnız true iken yazılır")
            return True
        return self.fields({"name": (self.text, True), "material": (self.text, False), "thickness": (self.float, False),
                            "edge": (edge, False), "hatch": (hatch, False), "detail": (self.enum(WALL_DETAILS), True),
                            **({"priority": (priority, False)} if self.wall_joins else {}),
                            # Schema 138 (docs/adr/0771 §3): a layer that turns at the wall's ends and jambs.
                            **({"wrap": (wrap, False)} if self.building_parts else {}),
                            # Schema 148 (docs/adr/0785): the project material it binds to.
                            **({"materialId": (self.material_ref, False)} if self.materials else {})})(v)

    def material_ref(self, v):
        """A project material's id (docs/adr/0785): lower-case letters, digits and “-”, 1 to 64."""
        t = self.text(v)
        if not MATERIAL_ID.fullmatch(t):
            self.fail("bad_value", f"“{t}” malzeme kimliği olamaz")
        return t

    def material_(self, v):
        """A project material (docs/adr/0785): id, name, category and counting (each only when not its default), its
        cut's hatch and pen."""
        def not_default(read, default):
            def check(x):
                x = read(x)
                if x == default:
                    self.fail("bad_value", "varsayılan değer yazılmaz")
                return x
            return check
        def weight(v):
            w = self.float(v)
            if not 0.0 <= w <= MAX_LINE_WEIGHT:
                self.fail("bad_value", f"malzemenin kesit kalemi {w:g}; 0 ile 100 mm arasında olmalı")
            return w
        cut = self.fields({"color": (self.wall_colour("malzemenin kalem rengi"), False), "lineWeight": (weight, False),
                           "lineType": (self.enum(("continuous", "dashed", "dashdot", "dotted")), False)})
        hatch = self.fields({"pattern": (self.text, True), "scale": (self.float, True), "angle": (self.float, True),
                             "color": (self.wall_colour("malzemenin tarama rengi"), False)})
        m = self.fields({"id": (self.material_ref, True), "name": (self.text, True),
                         "category": (not_default(self.enum(MATERIAL_CATEGORIES), "other"), False),
                         "quantity": (not_default(self.enum(("area", "volume")), "volume"), False),
                         "hatch": (hatch, False), "cut": (cut, False)})(v)
        name = m["name"]
        if not name.strip() or name.strip() != name or len(name) > 128 or any(unicodedata.category(c) == "Cc" for c in name):
            self.fail("bad_value", f"“{name}” malzeme adı olamaz")
        h = m.get("hatch")
        if h is not None and (not h["pattern"].strip() or not (math.isfinite(h["scale"]) and h["scale"] > 0) or not math.isfinite(h["angle"])):
            self.fail("bad_value", f"“{name}” malzemesinin taraması geçersiz")
        return m

    def wall_components_rules(self, comps, width, owner):
        """A wall's (or a style's, `width` None) components: names, thicknesses above 0, at most one without (it takes
        the rest), hatches' scales above 0; with a width, the given ones leave the rest room, or add up to it."""
        if len(comps) > WALL_MAX_COMPONENTS:
            self.fail("bad_value", f"{owner} en çok {WALL_MAX_COMPONENTS} bileşeni olur; {len(comps)} var")
        rest = [c for c in comps if "thickness" not in c]
        if len(rest) > 1:
            self.fail("bad_value", f"{owner} kalınlığı verilmeyen iki bileşeni var; genişliğin kalanını yalnız biri alır")
        for c in comps:
            if not c["name"].strip():
                self.fail("bad_value", f"{owner} bir bileşeninin adı boş")
            t = c.get("thickness")
            if t is not None and not (math.isfinite(t) and 0 < t <= WALL_MAX_WIDTH):
                self.fail("bad_value", f"“{c['name']}” bileşeninin kalınlığı {t:g}; sıfırdan büyük, en çok {WALL_MAX_WIDTH:g} m olmalı")
            h = c.get("hatch")
            if h is not None and (not h["pattern"].strip() or not (math.isfinite(h["scale"]) and h["scale"] > 0) or not math.isfinite(h["angle"])):
                self.fail("bad_value", f"“{c['name']}” bileşeninin taraması: desen dolu, ölçek sıfırdan büyük, açı sonlu olmalı")
        if width is None or not comps:
            return
        fixed = sum(c["thickness"] for c in comps if "thickness" in c)
        slack = 1e-9 * max(1.0, width)
        if rest and not fixed < width - slack:
            self.fail("bad_value", f"{owner} genişliği {width:g} m; kalınlığı belli bileşenler {fixed:g} m, kalana yer kalmıyor")
        if not rest and abs(fixed - width) > slack:
            self.fail("bad_value", f"{owner} genişliği {width:g} m, bileşenlerinin toplamı {fixed:g} m; eşit olmalı")

    def curtain_grid(self, v):
        """A curtain wall's grid (architecture data 3, docs/adr/8070 §7): its largest mullion and transom spacings from
        0.3 to 10 m, a frame's face (absent: 0.05 m) above 0 and below half of the smaller spacing, so a panel is left,
        the panels' and the frames' materials not blank."""
        g = self.fields({
            "spacing": (self.float, True),
            "rows": (self.float, True),
            "frame": (self.float, False),
            "panel": (self.text, False),
            "frames": (self.text, False),
        })(v)
        least, most = CURTAIN_SPACING
        for key, what in (("spacing", "dikme aralığı"), ("rows", "kayıt aralığı")):
            x = g[key]
            if not (math.isfinite(x) and least <= x <= most):
                self.fail("bad_value", f"giydirme cephenin {what} {x:g} m; {least:g} ile {most:g} m arasında olmalı")
        f = g.get("frame", CURTAIN_FRAME)
        if not (math.isfinite(f) and f > 0 and 2 * f < min(g["spacing"], g["rows"])):
            self.fail("bad_value", f"giydirme cephenin çerçevesi {f:g} m; sıfırdan büyük, aralıkların yarısından küçük olmalı")
        for key in ("panel", "frames"):
            if key in g and not g[key].strip():
                self.fail("bad_value", "giydirme cephede boş malzeme adı yazılmaz")
        return g

    def wall_rules(self, w):
        """A wall (schema 75, docs/adr/0339 §1): two vertices or more (a closed one three, or two with an arc), as many
        bulges as vertices with an open wall's last 0, no edge of no length, a width above 0 and at most 100 m, an offset
        written only when not 0, its components fitting its width, a height above 0."""
        pts, n = w["pts"], len(w["pts"])
        closed = w.get("closed", False)
        if not 2 <= n <= WALL_MAX_POINTS:
            self.fail("bad_value", f"duvarın yolunun {n} noktası var; en az 2, en çok {WALL_MAX_POINTS}")
        bulges = w.get("bulges")
        if bulges is not None:
            if len(bulges) != n:
                self.fail("bad_value", f"duvarın {n} noktası, {len(bulges)} bükümü var; eşit olmalı")
            if not closed and bulges[-1] != 0:
                self.fail("bad_value", "açık duvarın son bükümü 0 olmalı")
        for i in range(n if closed else n - 1):
            a, b = pts[i], pts[(i + 1) % n]
            if a["x"] == b["x"] and a["y"] == b["y"]:
                self.fail("bad_value", f"duvarın {i + 1}. ve {(i + 1) % n + 1}. noktası aynı yerde")
        if closed and n < 3 and not any(x != 0 for x in (bulges or [])):
            self.fail("bad_value", "kapalı duvar düz kenarlarla en az üç noktadır")
        if not (math.isfinite(w["width"]) and 0 < w["width"] <= WALL_MAX_WIDTH):
            self.fail("bad_value", f"duvarın genişliği {w['width']:g}; sıfırdan büyük, en çok {WALL_MAX_WIDTH:g} m olmalı")
        if "offset" in w and (w["offset"] == 0 or not abs(w["offset"]) <= 1000):
            self.fail("bad_value", "duvarın ötelemesi 0 iken yazılmaz, en çok 1000 m")
        if "components" in w and not w["components"]:
            self.fail("bad_value", "boş bileşen listesi yazılmaz")
        self.wall_components_rules(w.get("components", []), w["width"], "duvarın")
        if "height" in w and not w["height"] > 0:
            self.fail("bad_value", f"duvarın yüksekliği {w['height']:g}; sıfırdan büyük olmalı")
        if "arch" in w and not w["arch"]:
            self.fail("bad_value", "boş mimari bilgi yazılmaz")
        if w.get("arch", {}).get("level", "x").strip() == "":
            self.fail("bad_value", "duvarın katı boş olamaz")
        # A curtain wall is straight pieces of frames and panels: no arc, no components (docs/adr/8070 §7).
        if "curtain" in w:
            if any(b != 0 for b in w.get("bulges", [])):
                self.fail("bad_value", "giydirme cephe düz parçalardan olur; yaylı kenarı olamaz")
            if "components" in w:
                self.fail("bad_value", "giydirme cephenin bileşeni olmaz")

    def space_ring(self, v):
        r = self.fields({"pts": (self.array(self.jpoint), True), "bulges": (self.array(self.float), False)})(v)
        n = len(r["pts"])
        curved = any(b != 0 for b in r.get("bulges", []))
        if n < 3 and not (n == 2 and curved):
            self.fail("bad_value", f"Mahalin halkası en az üç köşedir; {n} verildi.")
        if "bulges" in r and len(r["bulges"]) != n:
            self.fail("bad_value", f"Halkanın {n} köşesi, {len(r['bulges'])} bükümü var; eşit olmalı.")
        return r

    def space_part(self, v):
        return self.fields({"outer": (self.space_ring, True), "holes": (self.array(self.space_ring), False)})(v)

    def space_fields(self, v):
        """A space's fields beside its parts (schema 78, docs/adr/0342 §1): each only when not its default."""
        def text_not_blank(x):
            x = self.text(x)
            if x.strip() == "":
                self.fail("bad_value", "Boş metin yazılmaz; alanı kaldırın ya da bir değer yazın.")
            return x
        def method(x):
            m = self.enum(SPACE_METHODS)(x)
            if m == "net":
                self.fail("bad_value", "varsayılan değer ('net') yazılmaz")
            return m
        def columns(x):
            if type(x) is not str:
                self.fail("bad_value", "kolon tercihi metin olmalı")
            value = self.enum(("ignore", "net", "all"))(x)
            if value == "ignore":
                self.fail("bad_value", "varsayılan kolon tercihi ('ignore') yazılmaz")
            return value
        table = {
            "seed": (self.jpoint, False),
            "method": (method, False),
            "number": (text_not_blank, False),
            "name": (text_not_blank, False),
            "usage": (text_not_blank, False),
            "arch": (self.arch_info, False),
            "height": (self.float, False),
            "finishes": (self.fields({"floor": (text_not_blank, False), "wall": (text_not_blank, False),
                                      "ceiling": (text_not_blank, False),
                                      # Schema 131 (docs/adr/0733 §3): the skirting's finish.
                                      **({"base": (text_not_blank, False)} if self.fixtures else {}),
                                      # Schema 228 (docs/adr/8038): the room list's finishes.
                                      **({"sill": (text_not_blank, False), "stair": (text_not_blank, False),
                                          "railing": (text_not_blank, False)} if self.room_list else {})}), False),
            "broken": (self.enum(("lostEnclosure", "noFreeArea", "invalidBoundarySource", "sourceUnavailable") if self.space_sources else ("lostEnclosure", "noFreeArea", "invalidBoundarySource") if self.space_columns else ("lostEnclosure",)), False),
        }
        if self.space_columns:
            table["columns"] = (columns, False)
        if self.space_sources:
            def sources(value):
                ids = self.array(self.uid_text)(value)
                if not ids or len(ids) > SPACE_MAX_POINTS or ids != sorted(set(ids)) or "00000000-0000-0000-0000-000000000000" in ids:
                    self.fail("bad_value", "Kaynak listesi boş olmayan, sıralı ve tekrarsız en çok 10000 UUID olmalı")
                return ids
            table["sources"] = (sources, False)
        if self.space_scope:
            def scope(value):
                if type(value) is not str:
                    self.fail("bad_value", "kaynak kapsamı metin olmalı")
                return self.enum(("unassigned",))(value)
            table["scope"] = (scope, False)
        if self.building_program:
            # Schema 140 (docs/adr/0773 §1): the program's group it belongs to.
            table["unit"] = (text_not_blank, False)
        if self.room_heights:
            # Schema 233 (docs/adr/8040 §3): its floor offset and its asma tavan.
            table["floorOffset"] = (self.float, False)
            table["suspendedCeiling"] = (self.float, False)
        if self.space_voids:
            def void(value):
                # Schema 116 (docs/adr/0708): written only when true.
                if value is not True:
                    self.fail("bad_value", "mahalın boşluk işareti yalnız true olarak yazılır")
                return value
            table["void"] = (void, False)
        return self.fields(table)(v)

    def space_rules(self, s):
        """A space (schema 78, docs/adr/0342 §1): one part or more, at most 10 000 vertices, a height above 0."""
        if not s["parts"]:
            self.fail("bad_value", "Mahalin sınırı yok: en az bir halka verin.")
        total = sum(len(p["outer"]["pts"]) + sum(len(h["pts"]) for h in p.get("holes", [])) for p in s["parts"])
        if total > SPACE_MAX_POINTS:
            self.fail("bad_value", f"Mahalin halkalarında {total} köşe var; en çok {SPACE_MAX_POINTS}.")
        if "sources" in s["space"] and "seed" not in s["space"]:
            self.fail("bad_value", "Seçilmiş kaynaklar ilişkili mahal gerektirir")
        if "columns" in s["space"] and "seed" not in s["space"]:
            self.fail("bad_value", "Kolon alanı yalnız duvarlardan bulunan ilişkili mahalda düşülür")
        if "scope" in s["space"] and ("seed" not in s["space"] or "level" in s["space"].get("arch", {})):
            self.fail("bad_value", "Atanmamış kaynak kapsamı katı olmayan ilişkili mahal gerektirir")
        h = s["space"].get("height")
        if h is not None and not (math.isfinite(h) and 0 < h <= 1000):
            self.fail("bad_value", "Mahalin yüksekliği sıfırdan büyük, en çok 1000 m olmalı.")
        f = s["space"].get("floorOffset")
        if f is not None and not (math.isfinite(f) and abs(f) <= 10.0):
            self.fail("bad_value", "Mahalin döşeme kot farkı katın kotuna göre en çok ±10 m olmalı.")
        c = s["space"].get("suspendedCeiling")
        if c is not None and not (math.isfinite(c) and 0 < c <= 1000):
            self.fail("bad_value", "Asma tavanın yüksekliği döşemeden sıfırdan büyük, en çok 1000 m olmalı.")
        if s["space"].get("arch") == {}:
            self.fail("bad_value", "boş mimari bilgi yazılmaz")
        if s["space"].get("finishes") == {}:
            self.fail("bad_value", "boş kaplama yazılmaz")

    def opening_fields(self, v):
        """An opening's fields beside its wall, place, width and jambs (schema 77, docs/adr/0341 §1): each only when it
        is not its default (a centred anchor, one leaf, a swinging operation, the start's hand, the left side, the
        swing's arc drawn), its form always."""
        def unless(default, read):
            def f(x):
                x = read(x)
                if x == default:
                    self.fail("bad_value", f"varsayılan değer ({default!r}) yazılmaz")
                return x
            return f
        def recess(read, words):
            # Schema 119 (docs/adr/0719): a niche's and flue's fields.
            def f(x):
                if not self.recesses:
                    self.fail("bad_value", f"{words} şema 119 ister")
                return read(x)
            return f

        def broken(x):
            x = self.enum(("hostGone", "offWall", "overlap", "tooDeep"))(x)
            if x == "tooDeep" and not self.recesses:
                self.fail("bad_value", "tooDeep şema 119 ister")
            return x
        return self.fields({
            "anchor": (unless("center", self.enum(("start", "center", "end"))), False),
            "form": (self.opening_form, True),
            "leaves": (unless(1, self.uint(8)), False),
            "operation": (unless("swing", self.enum(self.operations())), False),
            "hand": (unless("start", self.enum(("start", "end"))), False),
            "side": (unless("left", self.enum(("left", "right"))), False),
            "swing": (self.float, False),
            "showSwing": (unless(True, self.bool), False),
            "frame": (self.float, False),
            "sill": (self.float, False),
            "head": (self.float, False),
            "depth": (recess(self.float, "derinlik (depth)"), False),
            "inset": (recess(self.float, "yüzden uzaklık (inset)"), False),
            "style": (self.text, False),
            "number": (self.text, False),
            "broken": (broken, False),
            # Schema 139 (docs/adr/0772): the type it follows, its exceptions, its construction.
            **({"typeVersion": (self.uint(32), False),
                "overrides": (self.array(self.enum(OPENING_TYPE_FIELDS + (SPECIAL_TYPE_FIELDS if self.special_doors else ())
                                                   + (MULTI_SLIDE_TYPE_FIELDS if self.multi_slide else ()))), False),
                "build": (self.opening_build, False)} if self.opening_types else {}),
            # Schema 230 (docs/adr/8039): its own phase; absent: its wall's.
            **({"phase": (self.enum(ARCH_PHASES), False)} if self.opening_phases else {}),
        })(v)

    def operations(self):
        """How an opening's leaves may move: swing, slide, fixed; from schema 144 (docs/adr/0777) revolving, pocket and
        folding too."""
        return ("swing", "slide", "fixed") + (SPECIAL_OPERATIONS if self.special_doors else ())

    def leaf_rules(self, f, form, words):
        """Its leaves for how they move (docs/adr/0777): a revolving door 3 or 4 wings, a folding one 2–6 panels, a pocket
        door 1 or 2 leaves, those three doors only; a sliding door's track and overlap, a folding door's both sides, a
        pocket's lip only on theirs; an overlap two leaves'."""
        op = f.get("operation", "swing")
        leaves = f.get("leaves", 1)
        lo, hi = {"revolving": (3, 4), "folding": (2, 6)}.get(op, (1, 2))
        # Schema 150 (docs/adr/0792): a sliding door or window of up to four leaves.
        if op == "slide" and self.multi_slide:
            hi = 4
        if op in SPECIAL_OPERATIONS and form != "door":
            self.fail("bad_value", f"{words}: döner, cebe giren ve katlanır yalnız kapıdır")
        if not lo <= leaves <= hi:
            if op == "slide" and leaves in (3, 4):
                self.fail("unknown_field", f"{words}: üç ve dört kanatlı sürme şema 150 ister")
            self.fail("bad_value", f"{words}: kanat sayısı {leaves}; {lo}–{hi} olmalı")
        b = f.get("build") or {}
        allowed = {"drum": ("revolving",), "overlap": ("slide",), "track": ("slide",), "bothSides": ("folding", "slide"),
                   "lip": ("pocket",), "tracks": ("slide",)}
        for k, ops in allowed.items():
            if k in b and op not in ops:
                self.fail("bad_value", f"{words}: yapının {k} alanı bu açılışın değil")
        if "overlap" in b and leaves < 2:
            self.fail("bad_value", f"{words}: kanat bindirmesi çok kanatlı sürmenindir")
        if "bothSides" in b and op == "folding" and leaves % 2:
            self.fail("bad_value", f"{words}: iki yana toplanan katlanır kapının kanat sayısı çift olmalı")
        if "bothSides" in b and op == "slide" and leaves == 3 and not self.slide_more:
            self.fail("bad_value", f"{words}: üç kanatlı sürmenin iki yana açılması (XOX) şema 153 ister")
        if "bothSides" in b and op == "slide" and leaves not in (3, 4):
            self.fail("bad_value", f"{words}: iki yana açılma üç ya da dört kanatlı sürmenindir")
        if "tracks" in b:
            if leaves < 3:
                self.fail("bad_value", f"{words}: ray sayısı üç ya da dört kanatlı sürmenindir")
            if b["tracks"] not in (2, 3):
                self.fail("bad_value", f"{words}: ray sayısı 2 ya da 3 olmalı")
            if b["tracks"] == 3 and b.get("bothSides"):
                self.fail("bad_value", f"{words}: iki yana açılan dört kanat iki raydadır")

    def opening_build(self, v):
        """An opening's or a type's construction (docs/adr/0772 §3): each field only when given, none empty."""
        def special(read, name):
            def f(x):
                if not self.special_doors:
                    self.fail("unknown_field", f"yapının {name} alanı şema 144 ister")
                x = read(x)
                if x is False:
                    self.fail("bad_value", f"{name} false yazılmaz")
                if isinstance(x, float) and not (math.isfinite(x) and x >= 0 and (x > 0 or name != "drum")):
                    self.fail("bad_value", f"yapının {name} değeri geçersiz")
                return x
            return f
        b = self.fields({"sizeBy": (self.enum(("rough", "unit", "leaf")), False), "fit": (self.float, False),
                         "leafThickness": (self.float, False), "split": (self.float, False),
                         "frameDepth": (self.float, False), "frameOffset": (self.float, False),
                         "threshold": (self.float, False), "casing": (self.float, False), "sillBoard": (self.float, False),
                         "mullions": (self.uint(8), False), "transoms": (self.uint(8), False),
                         "useZone": (self.float, False),
                         "drum": (special(self.float, "drum"), False), "overlap": (special(self.float, "overlap"), False),
                         "track": (special(self.bool, "track"), False),
                         "bothSides": (special(self.bool, "bothSides"), False),
                         "lip": (special(self.float, "lip"), False),
                         "tracks": (self.multi_slide_tracks, False)})(v)
        if not b:
            self.fail("bad_value", "boş yapı (build) yazılmaz")
        return b

    def multi_slide_tracks(self, x):
        """A three- or four-leaf sliding door's tracks (schema 150, docs/adr/0792)."""
        if not self.multi_slide:
            self.fail("unknown_field", "yapının tracks alanı şema 150 ister")
        return self.uint(8)(x)

    def opening_form(self, x):
        """An opening's form: a door, a window, a bare opening, and from schema 119 a niche and a flue."""
        x = self.enum(OPENING_FORMS + RECESS_FORMS)(x)
        if x in RECESS_FORMS and not self.recesses:
            self.fail("bad_value", "niş ve baca şema 119 ister")
        return x

    def opening_rules(self, o):
        """An opening (schema 77, docs/adr/0341 §1): a wall, a finite place along it, a width above 0 and at most
        100 m, one or two leaves, a swing above 0° and at most 180°, a frame 0 or more and under half the width, finite
        sill and head with the head above the sill, a number not blank, four finite jamb points."""
        f = o["opening"]
        bad = lambda words: self.fail("bad_value", words)  # noqa: E731
        if o["host"].strip() == "":
            bad("Açıklığın duvarı belirtilmeli.")
        if not math.isfinite(o["at"]):
            bad("Açıklığın konumu sonlu olmalı.")
        w = o["width"]
        if not (math.isfinite(w) and 0 < w <= OPENING_MAX_WIDTH):
            bad(f"Açıklığın genişliği {w:g}; sıfırdan büyük, en çok {OPENING_MAX_WIDTH:g} m olmalı.")
        self.leaf_rules(f, f["form"], "açıklık")
        if "swing" in f and not (math.isfinite(f["swing"]) and 0 < f["swing"] <= 180):
            bad("Kanadın açılma açısı sıfırdan büyük, en çok 180° olmalı.")
        if "frame" in f and not (math.isfinite(f["frame"]) and 0 <= f["frame"] and 2 * f["frame"] < w):
            bad("Kasa genişliği sıfır ya da daha büyük, açıklığın yarısından küçük olmalı.")
        for k in ("sill", "head"):
            if k in f and not (math.isfinite(f[k]) and abs(f[k]) <= 1000):
                bad("Açıklığın denizlik ya da lento yüksekliği sonlu olmalı.")
        if "sill" in f and "head" in f and f["head"] <= f["sill"]:
            bad("Lento denizlikten yüksek olmalı.")
        # A niche and a flue (docs/adr/0719 §1): a depth above 0, at most 10 m; a flue's inset above 0; a niche none; one
        # that goes through neither.
        form = f["form"]
        if form in RECESS_FORMS:
            if "depth" not in f:
                bad("Niş ya da bacanın derinliği belirtilmeli.")
            if not (math.isfinite(f["depth"]) and 0 < f["depth"] <= MAX_RECESS_DEPTH):
                bad("Derinlik sıfırdan büyük, en çok 10 m olmalı.")
            if "inset" in f and form == "niche":
                bad("Nişin yüzden uzaklığı olmaz.")
            if "inset" in f and not (math.isfinite(f["inset"]) and 0 < f["inset"] <= MAX_RECESS_DEPTH):
                bad("Bacanın yüzden uzaklığı sıfırdan büyük olmalı.")
        elif "depth" in f or "inset" in f:
            bad("Derinlik ve yüzden uzaklık yalnız niş ve bacanındır.")
        if "number" in f and f["number"].strip() == "":
            bad("Açıklığın numarası boş olamaz.")
        # Schema 139 (docs/adr/0772 §1): a version only with a type, from 1; exceptions only on one that follows.
        if "typeVersion" in f and ("style" not in f or f["typeVersion"] < 1):
            bad("Tipin sürümü 1 ya da daha büyük olmalı ve tipin kimliği (style) verilmeli.")
        if f.get("overrides") is not None:
            if "typeVersion" not in f:
                bad("Örnek istisnası yalnız bir tipi izleyen açıklığındır.")
            order = [(OPENING_TYPE_FIELDS + SPECIAL_TYPE_FIELDS + MULTI_SLIDE_TYPE_FIELDS).index(k) for k in f["overrides"]]
            if not f["overrides"] or order != sorted(set(order)):
                bad("Örnek istisnaları alanların sırasıyla ve birer kez yazılır.")
        if len(o["place"]) != 4:
            bad(f"Açıklığın pervazları dört noktadır; {len(o['place'])} verildi.")

    def arch_element(self, kind):
        """A grid's, column's, stair's or ramp's fields (schema 79, docs/adr/0343 §1), as the contract's JSON has them:
        each only when it is not its default (both bubbles, a rectangle, no turn, not filled, no numbers)."""
        def unless(default, read):
            def f(x):
                x = read(x)
                if x == default:
                    self.fail("bad_value", f"varsayılan değer ({default!r}) yazılmaz")
                return x
            return f
        points = self.array(self.jpoint)
        arch = (self.arch_info, False)

        def railings(x):
            # Schema 115 (docs/adr/0705): the sides a stair's or ramp's railings run on.
            if not self.railings:
                self.fail("bad_value", "korkuluk (railings) şema 115 ister")
            return self.enum(("left", "right", "both"))(x)
        def base_offset(x):
            # Schema 124 (docs/adr/0723 §2): a ramp's start over its level's.
            if not self.ramp_levels:
                self.fail("bad_value", "rampanın kata göre başlangıç kotu (baseOffset) şema 124 ister")
            return self.float(x)
        def stair_level(read):
            # Schema 125 (docs/adr/0724): a stair's height from its level and its centre post.
            def f(x):
                if not self.stair_levels:
                    self.fail("bad_value", "merdivenin kata bağlı yüksekliği (heightFromLevel) ve merkez direği (post) şema 125 ister")
                return read(x)
            return f
        def formed(read):
            # Schema 126 (docs/adr/0725): a gapped grid, an anchored or an L column.
            def f(x):
                if not self.grid_column_forms:
                    self.fail("bad_value", "kesik aks (ends), kolonun hizası (anchor) ve L kolon (lShape, legs) şema 126 ister")
                return read(x)
            return f
        def column_shape(x):
            shape = unless("rect", self.enum(("rect", "round", "lShape")))(x)
            if shape == "lShape" and not self.grid_column_forms:
                self.fail("bad_value", "kesik aks (ends), kolonun hizası (anchor) ve L kolon (lShape, legs) şema 126 ister")
            return shape
        def stair_winders(x):
            # Schema 241 (docs/adr/8045 §1): a balanced stair's winders.
            if not self.stair_winders:
                self.fail("unknown_field", "merdivenin balansmanı (winders) şema 241 ister")
            return self.uint(32)(x)
        def stair_bulges(x):
            # Schema 117 (docs/adr/0709): a curved stair's walking line's two bulges.
            if not self.stair_arcs:
                self.fail("bad_value", "döner merdivenin bükümü (bulges) şema 117 ister")
            return self.array(self.float)(x)
        tables = {
            "grid": {"pts": (points, True), "bulges": (self.array(self.float), False), "name": (self.text, True),
                     "bubbles": (unless("both", self.enum(("both", "start", "end", "none"))), False),
                     "bubbleSize": (self.float, False), "ends": (formed(self.float), False), "arch": arch},
            "column": {"at": (self.jpoint, True), "shape": (column_shape, False),
                       "width": (self.float, True), "depth": (self.float, False),
                       "legs": (formed(self.array(self.float)), False), "rotation": (unless(0.0, self.float), False),
                       "anchor": (formed(unless("center", self.enum(COLUMN_ANCHORS))), False),
                       "type": (self.text, False), "tag": (self.text, False), "fill": (unless(False, self.bool), False),
                       "grids": (self.array(self.text), False), "place": (self.text, False),
                       "broken": (self.enum(("gridGone",)), False), "arch": arch,
                       # Schema 235 (docs/adr/8041 §2): its material.
                       **({"material": (self.text, False)} if self.column_material else {})},
            "stair": {"pts": (points, True), "bulges": (stair_bulges, False), "width": (self.float, True), "risers": (self.uint(32), True),
                      "riserHeight": (self.float, True), "tread": (self.float, True), "landing": (self.float, False),
                      "cut": (self.uint(32), False), "numbering": (unless(False, self.bool), False),
                      "railings": (railings, False), "heightFromLevel": (stair_level(unless(False, self.bool)), False),
                      "post": (stair_level(self.float), False), "winders": (stair_winders, False), "arch": arch},
            "ramp": {"pts": (points, True), "width": (self.float, True), "rise": (self.float, True),
                     "slope": (self.float, False), "base": (self.float, False), "baseOffset": (base_offset, False),
                     "landing": (self.float, False), "railings": (railings, False), "arch": arch},
        }
        return self.fields(tables[kind])

    def arch_element_rules(self, kind, f):
        """The contract's problems of a grid, column, stair or ramp (docs/adr/0343 §1)."""
        bad = lambda words: self.fail("bad_value", words)  # noqa: E731
        def positive(v, whose, top=100.0):
            if not (math.isfinite(v) and 0 < v <= top):
                bad(f"{whose} sıfırdan büyük, en çok {top:g} olmalı.")
        def finite_points(pts):
            if any(not (math.isfinite(p["x"]) and math.isfinite(p["y"])) for p in pts):
                bad("Koordinatlar sonlu olmalı.")
        def flight(pts, what):
            if not 2 <= len(pts) <= 4:
                bad(f"{what} yolu 2, 3 ya da 4 noktadır; {len(pts)} verildi.")
            finite_points(pts)
            if any(a == b for a, b in zip(pts, pts[1:])):
                bad(f"{what} yolunun ard arda iki noktası aynı.")
        if f.get("arch") == {}:
            bad("boş mimari bilgi yazılmaz")
        if kind == "grid":
            if len(f["pts"]) != 2:
                bad(f"Aks iki noktadır; {len(f['pts'])} verildi.")
            finite_points(f["pts"])
            if f["pts"][0] == f["pts"][1]:
                bad("Aksın başı ve sonu aynı.")
            if "bulges" in f and (len(f["bulges"]) != 2 or not all(math.isfinite(b) for b in f["bulges"])):
                bad("Aksın iki sonlu bükümü olur.")
            if f["name"].strip() == "":
                bad("Aksın etiketi boş olamaz.")
            if "bubbleSize" in f:
                positive(f["bubbleSize"], "Balonun çapı")
            if "ends" in f:
                positive(f["ends"], "Kesik aksın uç parçası", 1000.0)
        elif kind == "column":
            finite_points([f["at"]])
            positive(f["width"], "Kolonun eni")
            if "depth" in f:
                positive(f["depth"], "Kolonun boyu")
            if not math.isfinite(f.get("rotation", 0.0)):
                bad("Kolonun dönüşü sonlu olmalı.")
            # An L's legs (docs/adr/0725 §3): only an L's, which needs both, each above 0 and thinner than its side.
            if (f.get("shape") == "lShape") != ("legs" in f):
                bad("L kolonun kolları olur, yalnız onun.")
            if "legs" in f:
                legs = f["legs"]
                if len(legs) != 2:
                    bad("L kolonun iki kolu olur.")
                for t, side in ((legs[0], f.get("depth", f["width"])), (legs[1], f["width"])):
                    if not (math.isfinite(t) and 0 < t < side):
                        bad("L kolonun kolu sıfırdan büyük, kolonun yanından ince olmalı.")
            g = f.get("grids")
            if g is not None and (len(g) != 2 or g[0] == g[1]):
                bad("Kolon iki ayrı aksın kesişimine bağlanır.")
            for k in ("type", "tag", "material"):
                if k in f and f[k].strip() == "":
                    bad("Boş metin yazılmaz.")
        elif kind == "stair":
            flight(f["pts"], "Merdivenin")
            if "bulges" in f:
                # A curved stair (docs/adr/0709): two points, its arc's bulge then 0, its walking line's radius more
                # than half its width.
                b = f["bulges"]
                if len(f["pts"]) != 2:
                    bad("Döner merdivenin yürüme çizgisi iki noktadır (başı ve sonu) ve bir yaydır.")
                if len(b) != 2 or not all(math.isfinite(x) for x in b) or b[1] != 0.0 or b[0] == 0.0:
                    bad("Döner merdivenin iki bükümü olur: ilki yayınki (sıfır değil, sonlu), ikincisi 0.")
                a, c = f["pts"]
                chord = math.sqrt((c["x"] - a["x"]) ** 2 + (c["y"] - a["y"]) ** 2)
                r = chord * (1.0 + b[0] * b[0]) / (4.0 * abs(b[0]))
                if math.isfinite(f["width"]) and r - f["width"] / 2.0 <= 1e-9:
                    bad("Döner merdivenin yürüme çizgisinin yarıçapı genişliğinin yarısından büyük olmalı.")
            for k, whose in (("width", "Merdivenin genişliği"), ("riserHeight", "Rıht yüksekliği"), ("tread", "Basamak derinliği")):
                positive(f[k], whose)
            if not 1 <= f["risers"] <= 400:
                bad(f"Rıht sayısı {f['risers']}; 1 ile 400 arasında olmalı.")
            if "landing" in f:
                positive(f["landing"], "Sahanlığın boyu")
            if "cut" in f and not 1 <= f["cut"] <= f["risers"]:
                bad("Kesme çizgisi rıhtların arasında olmalı.")
            if "post" in f:
                # A curved stair's centre post (docs/adr/0724 §3): its radius less than the stair's inner radius.
                if "bulges" not in f:
                    bad("Merkez direği yalnız döner merdivende olur.")
                d, b = f["post"], f["bulges"][0]
                a, c = f["pts"]
                chord = math.sqrt((c["x"] - a["x"]) ** 2 + (c["y"] - a["y"]) ** 2)
                inner = chord * (1.0 + b * b) / (4.0 * abs(b)) - f["width"] / 2.0
                if not (math.isfinite(d) and d > 0 and d / 2.0 < inner - 1e-9):
                    bad("Merkez direğinin çapı sıfırdan büyük, yarıçapı merdivenin iç yarıçapından küçük olmalı.")
            if "winders" in f:
                # A balanced stair (docs/adr/8045 §1): winders either side of its turns instead of landings.
                if f["winders"] == 0:
                    bad("Balansman basamağı dönüşün iki yanında en az 1 olur; balansman istemiyorsanız alanı boş bırakın.")
                elif "bulges" in f and f["bulges"] and f["bulges"][0] != 0.0:
                    bad("Döner merdivende balansman olmaz: basamakları zaten yay boyunca dengeli.")
                elif len(f["pts"]) < 3:
                    bad("Balansman merdivenin dönüşünde olur; düz merdivenin dönüşü yok.")
                elif "landing" in f:
                    bad("Dönüşte ya sahanlık (landing) ya balansman (winders) olur; ikisini birden vermeyin.")
            if f.get("heightFromLevel") and "level" not in f.get("arch", {}):
                bad("Merdivenin yüksekliği kata bağlı ama merdivenin katı yok.")
        else:
            flight(f["pts"], "Rampanın")
            positive(f["width"], "Rampanın genişliği")
            if not (math.isfinite(f["rise"]) and abs(f["rise"]) <= 1000):
                bad("Rampanın yüksekliği sonlu ve en çok 1000 m olmalı.")
            if "slope" in f:
                positive(f["slope"], "Rampanın eğimi", 1000.0)
            if "base" in f and not math.isfinite(f["base"]):
                bad("Rampanın başlangıç kotu sonlu olmalı.")
            if "baseOffset" in f:
                if not (math.isfinite(f["baseOffset"]) and abs(f["baseOffset"]) <= MAX_LEVEL_OFFSET):
                    bad("Rampanın kata göre başlangıç kotu sonlu ve en çok 1000 m olmalı.")
                if "level" not in f.get("arch", {}):
                    bad("Rampanın başlangıç kotu kata göre verildi ama rampanın katı yok.")
            if "landing" in f:
                positive(f["landing"], "Sahanlığın boyu")

    def not_empty_arch(self, v):
        """A block insert's level and phase (schema 131, docs/adr/0733 §1): an architectural information, never empty."""
        a = self.arch_info(v)
        if not a:
            self.fail("bad_value", "boş mimari bilgi yazılmaz")
        return a

    def arch_info(self, v):
        return self.fields({"level": (self.text, False), "phase": (self.enum(ARCH_PHASES), False),
                            "status": (self.enum(ARCH_STATUSES), False), "discipline": (self.enum(ARCH_DISCIPLINES), False)})(v)

    def wall_joins_(self, v):
        """A wall's joins (schema 76, docs/adr/0340 §1): an automatic end is not written, nor are both."""
        def passes(v):
            p = self.array(self.uint(8))(v)
            if not p or any(x > 16 for x in p):
                self.fail("bad_value", "düğüm kararı en az bir sayıdır, her biri en çok 16")
            return p
        # Schema 138 (docs/adr/0771 §1): the ends' node decisions.
        extra = {"startPass": (passes, False), "endPass": (passes, False)} if self.building_parts else {}
        j = self.fields({"start": (self.enum(WALL_JOINS), False), "end": (self.enum(WALL_JOINS), False), **extra})(v)
        if any(j.get(k) == "auto" for k in ("start", "end")) or not j:
            self.fail("bad_value", "otomatik birleşim yazılmaz; iki ucu da otomatikse alan yazılmaz")
        return j

    def only_false(self, v):
        if self.bool(v):
            self.fail("bad_value", "temizlik açıkken yazılmaz; alan yalnız false iken yazılır")
        return False

    def wall_caps(self, v):
        if self.text(v) != "open":
            self.fail("bad_value", "uçlar kapalıyken yazılmaz; alan yalnız open iken yazılır")
        return "open"

    def wall_styles_(self, v):
        """The project's wall styles (docs/adr/0339 §2): ids and names one of a kind, each's components holding."""
        styles = self.array(self.fields({"id": (self.text, True), "name": (self.text, True),
                                         "components": (self.array(self.wall_component), True),
                                         "caps": (self.wall_caps, False), "fill": (self.wall_colour("duvar stilinin dolgu rengi"), False),
                                         "width": (self.float, False)}))(v)
        if not styles:
            self.fail("bad_value", "boş duvar stili listesi yazılmaz")
        ids, names = set(), set()
        for st in styles:
            if st["id"] in ids or not st["id"]:
                self.fail("bad_value", f"duvar stilinin kimliği “{st['id']}” boş ya da iki kez var")
            ids.add(st["id"])
            name = st["name"]
            if not name.strip() or name != name.strip() or name.lower() in names or name.lower() == "standart":
                self.fail("bad_value", f"duvar stilinin adı “{name}” boş, kenarı boşluklu, Standart ya da iki kez var")
            names.add(name.lower())
            self.wall_components_rules(st["components"], None, f"“{name}” duvar stilinin")
            if "width" in st:
                fixed = sum(c["thickness"] for c in st["components"] if "thickness" in c)
                if st["components"] and all("thickness" in c for c in st["components"]):
                    self.fail("bad_value", f"“{name}” duvar stilinin genişliği bileşenlerinin toplamıdır, ayrıca yazılmaz")
                if not fixed < st["width"] <= WALL_MAX_WIDTH:
                    self.fail("bad_value", f"“{name}” duvar stilinin genişliği {st['width']:g} m; {fixed:g} m'den büyük olmalı")
        return styles

    def program_(self, v):
        """The building program (schema 140, docs/adr/0773): its buildings and wings, its groups, the design brief and
        the fixtures' clearances; ids, numbers and usages each once, a wing of its building, a range in order; an empty
        one is not written."""
        def positive(x):
            x = self.float(x)
            if not (math.isfinite(x) and 0 < x <= 1e6):
                self.fail("bad_value", "sıfırdan büyük, sonlu bir sayı olmalı")
            return x

        def word(x):
            t = self.text(x)
            if not t.strip() or t.strip() != t or len(t) > 120:
                self.fail("bad_value", "boş, kenarı boşluklu ya da 120 harften uzun metin yazılmaz")
            return t
        def weight(x):
            t = self.text(x)
            if not re.fullmatch(r"[0-9]{1,12}(\.[0-9]{1,6})?", t):
                self.fail("bad_value", "pay ağırlığı noktadan önce en çok 12, sonra en çok 6 basamaklı bir sayıdır")
            return t

        def levels(x):
            ls = self.array(word)(x)
            if not ls or len(ls) != len(set(ls)):
                self.fail("bad_value", "katlar boş yazılmaz, her kat bir kez yazılır")
            return ls
        # Schema 147 (docs/adr/0784): the levels a building or a wing spans, a unit's weight, the rule.
        spans = {"levels": (levels, False)} if self.program_shares else {}
        wing = self.fields({"id": (word, True), "name": (word, True), **spans})
        building = self.fields({"id": (word, True), "name": (word, True), "wings": (self.array(wing), False), **spans})
        def factor(x):
            t = weight(x)
            if not re.search(r"[1-9]", t):
                self.fail("bad_value", "değer katsayısı sıfırdan büyük olmalı")
            return t

        def land_total(x):
            n = self.uint(64)(x)
            if not 1 <= n <= 100_000_000:
                self.fail("bad_value", "arsa payı paydası 1 ile 100000000 arasında bir tam sayıdır")
            return n
        # Schema 223 (docs/adr/8031): an annex and its unit, a unit's nature and value factor, the land shares' whole.
        land = self.land_shares
        unit = self.fields({"id": (word, True), "number": (word, True), "name": (word, False),
                            "kind": (self.enum(("common", "outdoor") + (("annex",) if land else ())), False),
                            "building": (word, False), "wing": (word, False), "recordedArea": (positive, False),
                            **({"shareWeight": (weight, False)} if self.program_shares else {}),
                            **({"nature": (word, False), "annexOf": (word, False), "landFactor": (factor, False)} if land else {})})
        brief = self.fields({"usage": (word, True), "areaMin": (positive, False), "areaMax": (positive, False),
                             "minWidth": (positive, False), "minPassage": (positive, False),
                             "adjacent": (self.array(word), False), "reach": (self.array(word), False),
                             "outdoor": (lambda x: x if x is True else self.fail("bad_value", "dış mahal yalnız true yazılır"), False),
                             # Schema 222 (docs/adr/8030): how its rooms count for the floor area ratio.
                             **({"emsal": (self.enum(("included", "exempt", "outside")), False)} if self.zoning else {})})
        clearance = self.fields({"block": (word, True), "width": (positive, True), "depth": (positive, True)})
        p = self.fields({"buildings": (self.array(building), False), "units": (self.array(unit), False),
                         "briefs": (self.array(brief), False), "clearances": (self.array(clearance), False),
                         "version": (word, False),
                         **({"shareRule": (self.enum(SHARE_RULES), False)} if self.program_shares else {}),
                         **({"landTotal": (land_total, False)} if land else {})})(v)
        if not p:
            self.fail("bad_value", "boş bina programı yazılmaz")
        for b in p.get("buildings", []):
            for w in b.get("wings", []):
                if b.get("levels") and any(lv not in b["levels"] for lv in w.get("levels", [])):
                    self.fail("bad_value", "kanadın katı binasının katlarından olmalı")
        for key in ("buildings", "units", "briefs", "clearances"):
            if key in p and not p[key]:
                self.fail("bad_value", "boş liste yazılmaz")
        ids = [b["id"] for b in p.get("buildings", [])] + [w["id"] for b in p.get("buildings", []) for w in b.get("wings", [])]
        if len(ids) != len(set(ids)):
            self.fail("bad_value", "bina ve kanat kimlikleri ayrı olmalı")
        units = p.get("units", [])
        for key in ("id", "number"):
            values = [u[key] for u in units]
            if len(values) != len(set(values)):
                self.fail("bad_value", f"bölümlerin {key} değerleri ayrı olmalı")
        for u in units:
            b = next((x for x in p.get("buildings", []) if x["id"] == u.get("building")), None)
            if "building" in u and b is None:
                self.fail("bad_value", "bölümün binası programda yok")
            if "wing" in u and (b is None or u["wing"] not in [w["id"] for w in b.get("wings", [])]):
                self.fail("bad_value", "bölümün kanadı binasının değil")
            # Docs/adr/8031: an annex names its independent unit; only an annex does; a value factor is a unit's.
            annex = u.get("kind") == "annex"
            if annex and "annexOf" not in u:
                self.fail("bad_value", "eklentinin ait olduğu bağımsız bölüm yazılmalı")
            if not annex and "annexOf" in u:
                self.fail("bad_value", "ait olduğu bölüm yalnız eklentide yazılır")
            if "landFactor" in u and "kind" in u:
                self.fail("bad_value", "değer katsayısı yalnız bağımsız bölümde yazılır")
        for u in units:
            if "annexOf" in u and not any(x["id"] == u["annexOf"] and "kind" not in x for x in units):
                self.fail("bad_value", "eklentinin ait olduğu bölüm programda bir bağımsız bölüm değil")
        usages = [b["usage"] for b in p.get("briefs", [])]
        if len(usages) != len(set(usages)):
            self.fail("bad_value", "bir kullanımın hedefi bir kez yazılır")
        for b in p.get("briefs", []):
            if "areaMin" in b and "areaMax" in b and b["areaMin"] > b["areaMax"]:
                self.fail("bad_value", "en çok alan en az alandan küçük")
        blocks = [c["block"] for c in p.get("clearances", [])]
        if len(blocks) != len(set(blocks)):
            self.fail("bad_value", "bir bloğun kullanım alanı bir kez yazılır")
        return p

    def road_(self, v):
        """A road project's terrain surfaces' definitions (plan/road.md Y2.2): what each is made of, never its
        triangles; ids and names (case aside) unique, points or breaklines named, the boundary no void."""
        if not self.road_grades:
            v = grades_from_percent(v)
        def word(x):
            t = self.text(x)
            if not t or len(t) > 64 or any(c.isspace() for c in t):
                self.fail("bad_value", "boş olmayan, boşluksuz, en çok 64 karakterlik bir kimlik olmalı")
            return t

        def words(x):
            got = self.array(word)(x)
            if len(set(got)) != len(got):
                self.fail("bad_value", "bir kimlik iki kez yazılmış")
            return got

        def positive(most):
            def read(x):
                f = self.float(x)
                if not (f > 0 and (most is None or f <= most)):
                    self.fail("bad_value", "0'dan büyük olmalı" + (f", en çok {most}" if most else ""))
                return f
            return read

        def digest(x):
            t = self.text(x)
            if len(t) != 64 or any(c not in "0123456789abcdef" for c in t):
                self.fail("bad_value", "özet 64 küçük onaltılık rakam olmalı")
            return t

        sources = self.fields({"layers": (words, False), "uids": (words, False)})

        def nonempty_sources(x):
            got = sources(x)
            if not got:
                self.fail("bad_value", "boş kaynak yazılmaz")
            return got

        def share(x):
            f = self.float(x)
            if not 0.0 <= f <= 1.0:
                self.fail("bad_value", "0 ile 1 arası olmalı")
            return f

        def non_negative(x):
            f = self.float(x)
            if not f >= 0.0:
                self.fail("bad_value", "eksi olamaz")
            return f

        def vertical(x):
            # Docs/adr/1029: the vertical system the files name, trimmed, not empty, at most 200 characters (schema 202).
            t = self.text(x)
            if not t or t.strip() != t or len(t) > 200 or any(ord(c) < 32 or 127 <= ord(c) < 160 for c in t):
                self.fail("bad_value", "bulut kaydının düşey sistemi boş olmayan, kenarında boşluk olmayan, en çok 200 harf olmalı")
            return t

        def cloud(x):
            # The ground points taken from point clouds (plan/road.md Y15, docs/adr/0928 §2).
            t = self.fields({"layer": (word, True), "clouds": (words, True), "classes": (self.array(self.uint(8)), True),
                             "returns": (self.enum(("all", "first", "last", "single")), False), "area": (word, False),
                             "cell": (positive(None), True), "zTolerance": (positive(None), False),
                             "near": (positive(None), False), "read": (self.uint(64), True),
                             "kept": (self.uint(64), True), "coverage": (share, True), "density": (non_negative, True),
                             "errorMax": (non_negative, False), "errorRms": (non_negative, False),
                             "outside": (self.uint(64), False),
                             **({"vertical": (vertical, False)} if self.road_cloud_heights else {}),
                             **({"heights": (self.fields({"from": (self.heights_, True), "to": (self.heights_, True)}),
                                             False)} if self.road_cloud_conversions else {})})(x)
            if not t["clouds"] or len(t["clouds"]) > 64 or not t["classes"] or t["kept"] > t["read"]:
                self.fail("bad_value", "bulut kaydı: en az bir bulut ve sınıf, kalan okunandan çok değil")
            return t

        def clouds(x):
            got = self.array(cloud)(x)
            layers = [c["layer"] for c in got]
            if not got or len(got) > 64 or len(set(layers)) != len(layers):
                self.fail("bad_value", "yüzeyin bulut kayıtları 1 ile 64 arası, her katman bir kez")
            return got

        def exclusions(x):
            # The point records a repair left out (plan/road.md Y18.6, docs/adr/0916 §6): places, each once.
            got = self.array(self.fields({"x": (finite, True), "y": (finite, True)}))(x)
            places = [(e["x"] + 0.0, e["y"] + 0.0) for e in got]
            if not got or len(got) > 100_000 or len(set(places)) != len(places):
                self.fail("bad_value", "dışarıda bırakılanlar 1 ile 100 000 arası, her yer bir kez")
            return got

        def edit(x):
            # Docs/adr/1560: an edit, tagged by its op; numbers finite, an edge's ends at two places. Schema 214
            # (docs/adr/3920): a paste names a surface by its id, not empty.
            if isinstance(x, dict) and x.get("op") == "paste":
                if not self.surface_pastes:
                    self.fail("unknown_field", "yüzey yapıştırma şema 214 ister")
                t = self.fields({"op": (self.text, True), "terrain": (self.text, True)})(x)
                if not t["terrain"].strip():
                    self.fail("bad_value", "yapıştırılacak yüzeyin kimliği boş")
                return t
            if not isinstance(x, dict) or x.get("op") not in ("addPoint", "setHeight", "addEdge", "removeTriangle"):
                self.fail("bad_value", "düzenlemenin işlemi addPoint, setHeight, addEdge, removeTriangle ya da paste olmalı")
            keys = {"addPoint": ("x", "y", "z"), "setHeight": ("x", "y", "z"), "addEdge": ("ax", "ay", "bx", "by"),
                    "removeTriangle": ("x", "y")}[x["op"]]
            t = self.fields({"op": (self.text, True), **{k: (finite, True) for k in keys}})(x)
            if t["op"] == "addEdge" and (t["ax"], t["ay"]) == (t["bx"], t["by"]):
                self.fail("bad_value", "kenarın iki ucu aynı yerde")
            return t

        def edits(x):
            got = self.array(edit)(x)
            if not got or len(got) > 10_000:
                self.fail("bad_value", "düzenlemeler 1 ile 10 000 arası")
            return got

        def surface(x):
            t = self.fields({"id": (word, True), "name": (self.text, True), "points": (nonempty_sources, False),
                             "breaklines": (nonempty_sources, False), "boundary": (word, False),
                             "voids": (words, False), "tolerance": (positive(1.0), False),
                             "maxEdge": (positive(None), False), "built": (digest, False),
                             "clouds": (clouds, False), "excluded": (exclusions, False),
                             **({"edits": (edits, False)} if self.surface_edits else {})})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "yüzeyin adı boş, boşluklu ya da çok uzun")
            if "points" not in t and "breaklines" not in t:
                self.fail("bad_value", "yüzeyin noktası ya da kırık hattı olmalı")
            if "boundary" in t and t["boundary"] in t.get("voids", []):
                self.fail("bad_value", "sınır aynı zamanda boşluk olamaz")
            if "voids" in t and not t["voids"]:
                self.fail("bad_value", "boş boşluk listesi yazılmaz")
            if any(e["op"] == "paste" and e["terrain"] == t["id"] for e in t.get("edits", [])):
                self.fail("bad_value", "yüzey kendini yapıştıramaz")
            return t

        def finite(x):
            f = self.float(x)
            if not math.isfinite(f):
                self.fail("bad_value", "sonlu bir sayı olmalı")
            return f

        def not_negative(x):
            f = finite(x)
            if f < 0:
                self.fail("bad_value", "eksi olamaz")
            return f

        def speed(x):
            # Docs/adr/0985: a design speed above 0, at most 200 km/h (schema 200).
            f = finite(x)
            if not 0 < f <= 200:
                self.fail("bad_value", "proje hızı 0'dan büyük, en çok 200 km/sa olmalı")
            return f

        def place(x):
            # Docs/adr/1028: a place name, trimmed, not empty, at most 80 characters, no control character (schema 201).
            t = self.text(x)
            if not t or t.strip() != t or len(t) > 80 or any(ord(c) < 32 or 127 <= ord(c) < 160 for c in t):
                self.fail("bad_value", "yer adı boş olmayan, kenarında boşluk olmayan, en çok 80 harf olmalı")
            return t

        def pi(x):
            return self.fields({"id": (word, True), "x": (finite, True), "y": (finite, True),
                                "radius": (not_negative, False), "spiralIn": (not_negative, False),
                                "spiralOut": (not_negative, False),
                                # Docs/adr/0979: an ove into the next PI's curve (schema 192).
                                **({"ove": (self.bool, False)} if self.road_ove else {}),
                                **({"speed": (speed, False)} if self.road_speed else {})})(x)

        equation = self.fields({"back": (finite, True), "ahead": (finite, True), "increasing": (self.bool, False)})

        def alignment(x):
            # Docs/adr/0901: an alignment of its PIs or a parallel axis of one; its km; its revision.
            t = self.fields({"id": (word, True), "name": (self.text, True), "revision": (self.uint(32), False),
                             "pis": (self.array(pi), False),
                             "offsetOf": (self.fields({"alignment": (word, True), "offset": (finite, True)}), False),
                             "stationing": (self.fields({"start": (finite, False),
                                                         "equations": (self.array(equation), False)}), False),
                             **({"designSpeed": (speed, False)} if self.road_speed else {}),
                             **({"startPlace": (place, False), "endPlace": (place, False)} if self.road_places else {})})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "aksın adı boş, boşluklu ya da çok uzun")
            pis = t.get("pis", [])
            if ("offsetOf" in t) == bool(pis):
                self.fail("bad_value", "aks ya PI'larıyla ya bir aksa paralel kurulur")
            if pis and not 2 <= len(pis) <= 10000:
                self.fail("bad_value", "aksın 2 ile 10000 arası noktası olur")
            if len({p["id"] for p in pis}) != len(pis):
                self.fail("bad_value", "aksta iki noktanın kimliği aynı")
            if "offsetOf" in t:
                if "stationing" in t:
                    self.fail("bad_value", "paralel aksın km'si kaynağınındır")
                if "designSpeed" in t:
                    self.fail("bad_value", "paralel aksın proje hızı kaynağınındır")
                if "startPlace" in t or "endPlace" in t:
                    self.fail("bad_value", "paralel aksın gittiği yerler kaynağınındır")
                if not (t["offsetOf"]["offset"] != 0 and abs(t["offsetOf"]["offset"]) <= 1000):
                    self.fail("bad_value", "öteleme 0 olmayan, en çok 1000 m bir sayı olmalı")
            return t

        def pvi(x):
            t = self.fields({"id": (word, True), "station": (finite, True), "elevation": (finite, True),
                             "length": (not_negative, False), "lengthIn": (not_negative, False),
                             "lengthOut": (not_negative, False), "radius": (not_negative, False)})(x)
            asym = t.get("lengthIn", 0) > 0 or t.get("lengthOut", 0) > 0
            if sum([t.get("length", 0) > 0, asym, t.get("radius", 0) > 0]) > 1:
                self.fail("bad_value", "bir PVI'de tek kurp olur")
            if asym and not (t.get("lengthIn", 0) > 0 and t.get("lengthOut", 0) > 0):
                self.fail("bad_value", "asimetrik kurbun iki kolu birlikte verilir")
            return t

        def crossing(x):
            # Docs/adr/0946: what the road crosses, its side, elevation and clearance or cover.
            t = self.fields({"name": (self.text, True), "station": (finite, True),
                             "side": (self.enum(("above", "below")), True), "elevation": (finite, True),
                             "clearance": (finite, True)})(x)
            if not t["name"] or t["name"].strip() != t["name"] or len(t["name"]) > 120:
                self.fail("bad_value", "kesişmenin adı boş, boşluklu ya da çok uzun")
            if not 0 <= t["clearance"] <= 100:
                self.fail("bad_value", "açıklık ya da örtü 0 ile 100 m arası olur")
            return t

        def profile(x):
            # Docs/adr/0902: a vertical alignment's PVIs on an alignment, the revision it was made against, a surface;
            # 0946: what it crosses (schema 172).
            t = self.fields({"id": (word, True), "name": (self.text, True), "alignment": (word, True),
                             "alignmentRevision": (self.uint(32), False), "revision": (self.uint(32), False),
                             "pvis": (self.array(pvi), True), "surface": (word, False),
                             **({"crossings": (self.array(crossing), False)} if self.profile_crossings else {})})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "boykesitin adı boş, boşluklu ya da çok uzun")
            if not 2 <= len(t["pvis"]) <= 10000:
                self.fail("bad_value", "boykesitin 2 ile 10000 arası PVI'si olur")
            if len({p["id"] for p in t["pvis"]}) != len(t["pvis"]):
                self.fail("bad_value", "boykesitte iki PVI'nin kimliği aynı")
            if len(t.get("crossings", [])) > 10000:
                self.fail("bad_value", "en çok 10000 kesişme olur")
            return t

        def side(x):
            # Docs/adr/0903 §3: a template's side, its components outward from the axis and its end condition.
            comp = self.fields({"kind": (self.enum(("lane", "shoulder")), True), "width": (finite, True),
                                "slope": (finite, True)})
            ditch = self.fields({"fore": (finite, True), "depth": (finite, True), "bottom": (finite, False)})
            # Docs/adr/0958: the cut and fill slopes' benches (schema 177).
            bench = self.fields({"height": (finite, True), "width": (finite, True), "fall": (finite, False)})
            benches = {"bench": (bench, False), "fillBench": (bench, False)} if self.cut_benches else {}
            t = self.fields({"components": (self.array(comp), False), "cut": (finite, True), "fill": (finite, True),
                             "ditch": (ditch, False), **benches})(x)
            for b in (t.get("bench"), t.get("fillBench")):
                if b and not (0 < b["height"] <= 100 and 0 < b["width"] <= 50 and 0 <= b.get("fall", 0) <= 0.5):
                    self.fail("bad_value", "basamağın yüksekliği (0, 100], genişliği (0, 50] m, eğimi oranla 0–0,5 (%0–50) olur")
            if len(t.get("components", [])) > 32:
                self.fail("bad_value", "bir yanda en çok 32 bileşen olur")
            for c in t.get("components", []):
                if not c["width"] > 0 or abs(c["slope"]) > 1:
                    self.fail("bad_value", "bileşenin genişliği 0'dan büyük, enine eğimi oranla en çok 1 (%100) olur")
            d = t.get("ditch")
            if not (t["cut"] > 0 and t["fill"] > 0) or (d and not (d["fore"] > 0 and d["depth"] > 0 and d.get("bottom", 0) >= 0)):
                self.fail("bad_value", "şevler ve hendeğin iç şevi ile derinliği 0'dan büyük, tabanı eksi olmamalı")
            return t

        def pavement_layer(x):
            t = self.fields({"name": (self.text, True), "thickness": (finite, True), "material": (self.text, False)})(x)
            if not t["name"] or t["name"].strip() != t["name"] or len(t["name"]) > 60:
                self.fail("bad_value", "tabakanın adı boş, boşluklu ya da çok uzun")
            if not 0 < t["thickness"] <= 2:
                self.fail("bad_value", "tabakanın kalınlığı 0'dan büyük, en çok 2 m")
            if "material" in t and (not t["material"].strip() or len(t["material"]) > 64):
                self.fail("bad_value", "malzeme kodu boş ya da çok uzun")
            return t

        def pavement_edge(x):
            if not isinstance(x, dict) or x.get("kind") not in ("vertical", "slope"):
                self.fail("bad_value", "üstyapının kenarı vertical ya da slope olur")
            if x["kind"] == "vertical":
                return self.fields({"kind": (self.text, True)})(x)
            t = self.fields({"kind": (self.text, True), "h": (finite, True)})(x)
            if not 0 < t["h"] <= 100:
                self.fail("bad_value", "kenar şevi 0'dan büyük, en çok 100")
            return t

        def pavement(x):
            # Docs/adr/0975 §2 (schema 166): the layers from the top down, how they end at the hinge.
            t = self.fields({"layers": (self.array(pavement_layer), True), "edge": (pavement_edge, True)})(x)
            if not 1 <= len(t["layers"]) <= 12 or sum(l["thickness"] for l in t["layers"]) > 5:
                self.fail("bad_value", "üstyapının 1 ile 12 arasında tabakası olur, toplamı en çok 5 m")
            return t

        def template(x):
            t = self.fields({"id": (word, True), "name": (self.text, True), "revision": (self.uint(32), False),
                             "left": (side, True), "right": (side, False),
                             **({"pavement": (pavement, False)} if self.road_pavement else {})})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "tip kesitin adı boş, boşluklu ya da çok uzun")
            return t

        def stations(x):
            # Docs/adr/0903 §2: a range, the stations written, or the lines crossing the alignment.
            methods = ("range", "stations", "lines") + (("breaks",) if self.section_breaks else ())
            if not isinstance(x, dict) or x.get("method") not in methods:
                self.fail("bad_value", "kesit takımının km yöntemi range, stations, lines ya da (şema 168) breaks olur")
            m = x["method"]
            if m == "range":
                t = self.fields({"method": (self.text, True), "from": (finite, True), "to": (finite, True),
                                 "every": (finite, True), "geometry": (self.bool, False),
                                 **({"curve": (finite, False)} if self.section_breaks else {})})(x)
                if not (t["from"] < t["to"] and t["every"] > 0):
                    self.fail("bad_value", "km aralığının başı sonundan küçük, aralığı 0'dan büyük olmalı")
                if "curve" in t and not t["curve"] > 0:
                    self.fail("bad_value", "kurptaki aralık 0'dan büyük olmalı")
                return t
            if m == "breaks":
                # Docs/adr/0933 §3: the centreline's ground breaks within a height tolerance.
                t = self.fields({"method": (self.text, True), "from": (finite, True), "to": (finite, True),
                                 "tolerance": (finite, True), "most": (finite, False), "geometry": (self.bool, False)})(x)
                if not (t["from"] < t["to"] and t["tolerance"] >= 0 and t.get("most", 1) > 0):
                    self.fail("bad_value", "km aralığının başı sonundan küçük, tolerans eksi olmayan, aralık 0'dan büyük olmalı")
                return t
            if m == "stations":
                t = self.fields({"method": (self.text, True), "stations": (self.array(finite), True)})(x)
                if not 1 <= len(t["stations"]) <= 10000:
                    self.fail("bad_value", "1 ile 10000 arası km olur")
                return t
            t = self.fields({"method": (self.text, True), "uids": (self.array(self.text), True)})(x)
            if not 1 <= len(t["uids"]) <= 10000:
                self.fail("bad_value", "1 ile 10000 arası çizgi olur")
            return t

        def section_set(x):
            t = self.fields({"id": (word, True), "name": (self.text, True), "alignment": (word, True),
                             "alignmentRevision": (self.uint(32), False), "revision": (self.uint(32), False),
                             "profile": (word, False), "template": (word, False), "surface": (word, False),
                             "superelevation": (word, False),
                             "left": (finite, True), "right": (finite, True), "stations": (stations, True),
                             **({"clip": (self.bool, False)} if self.section_breaks else {})})(x)
            if t["stations"]["method"] == "breaks" and "surface" not in t:
                self.fail("bad_value", "arazi kırıklarında kesit bir yüzey ister")
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "kesit takımının adı boş, boşluklu ya da çok uzun")
            if not (0 < t["left"] <= 1000 and 0 < t["right"] <= 1000):
                self.fail("bad_value", "şerit genişliği 0'dan büyük, en çok 1000 m olmalı")
            return t

        def super_method(x):
            # Docs/adr/0904 §2: from the curves or from rows of stations.
            if not isinstance(x, dict) or x.get("method") not in ("curves", "stations"):
                self.fail("bad_value", "dever çizelgesinin yöntemi curves ya da stations olur")
            if x["method"] == "curves":
                curve = self.fields({"pi": (word, True), "rate": (finite, True), "runoff": (finite, True),
                                     "onTangent": (finite, True), "widening": (finite, False)})
                t = self.fields({"method": (self.text, True), "curves": (self.array(curve), True)})(x)
                if not 1 <= len(t["curves"]) <= 10000:
                    self.fail("bad_value", "1 ile 10000 arası kurp olur")
                return t
            row = self.fields({"station": (finite, True), "left": (finite, True), "right": (finite, True)})
            t = self.fields({"method": (self.text, True), "rows": (self.array(row), True)})(x)
            if not 1 <= len(t["rows"]) <= 10000:
                self.fail("bad_value", "1 ile 10000 arası satır olur")
            return t

        def superelevation(x):
            t = self.fields({"id": (word, True), "name": (self.text, True), "alignment": (word, True),
                             "alignmentRevision": (self.uint(32), False), "revision": (self.uint(32), False),
                             "normalLeft": (finite, True), "normalRight": (finite, True),
                             "method": (super_method, True),
                             **({"pivot": (self.enum(("centerline", "leftEdge", "rightEdge", "insideEdge", "outsideEdge")), False)}
                                if self.road_pivot else {})})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "dever çizelgesinin adı boş, boşluklu ya da çok uzun")
            if abs(t["normalLeft"]) > 1 or abs(t["normalRight"]) > 1:
                self.fail("bad_value", "normal enine eğim oranla en çok 1 (%100) olur")
            return t

        def corridor_region(x):
            # Docs/adr/0960: a region's slope transition from the region before (schema 178).
            more = {"transition": (finite, False)} if self.slope_transitions else {}
            t = self.fields({"from": (finite, True), "to": (finite, True), "template": (word, True), **more})(x)
            if "transition" in t and not 0 < t["transition"] <= t["to"] - t["from"]:
                self.fail("bad_value", "şev geçişi 0'dan uzun, bölgeden kısa olur")
            return t

        def corridor_refine(x):
            # Docs/adr/0939 §2: the tolerances a corridor's sampling is checked against and the least step.
            t = self.fields({"plan": (finite, False), "height": (finite, False), "least": (finite, True)})(x)
            if any(not 0 < t[k] <= 10 for k in ("plan", "height") if k in t):
                self.fail("bad_value", "sapma toleransı 0'dan büyük, en çok 10 m olur")
            if not 0.01 <= t["least"] <= 100:
                self.fail("bad_value", "en kısa adım 0,01 ile 100 m arası olur")
            return t

        def corridor(x):
            # Docs/adr/0905 §1: an alignment's regions with their templates and how often it is sampled.
            t = self.fields({"id": (word, True), "name": (self.text, True), "alignment": (word, True),
                             "alignmentRevision": (self.uint(32), False), "revision": (self.uint(32), False),
                             "profile": (word, True), "surface": (word, True), "superelevation": (word, False),
                             "left": (finite, True), "right": (finite, True), "tangent": (finite, True),
                             "curve": (finite, True), "sag": (finite, False), "profilePoints": (self.bool, False),
                             "critical": (self.bool, False), "stations": (self.array(finite), False),
                             "regions": (self.array(corridor_region), True),
                             **({"verticalSag": (finite, False), "refine": (corridor_refine, False)}
                                if self.corridor_sampling else {})})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "koridorun adı boş, boşluklu ya da çok uzun")
            if not (0 < t["left"] <= 1000 and 0 < t["right"] <= 1000):
                self.fail("bad_value", "arama genişliği 0'dan büyük, en çok 1000 m olmalı")
            if not (0 < t["tangent"] <= 1000 and 0 < t["curve"] <= 1000):
                self.fail("bad_value", "aralık 0'dan büyük, en çok 1000 m olur")
            if "sag" in t and not 0 < t["sag"] <= 10:
                self.fail("bad_value", "sapma toleransı 0'dan büyük, en çok 10 m olur")
            if "verticalSag" in t and not 0 < t["verticalSag"] <= 10:
                self.fail("bad_value", "düşey kiriş yüksekliği 0'dan büyük, en çok 10 m olur")
            if not 1 <= len(t["regions"]) <= 256:
                self.fail("bad_value", "1 ile 256 arası bölge olur")
            for j, g in enumerate(t["regions"]):
                if "transition" in g and (j == 0 or abs(t["regions"][j - 1]["to"] - g["from"]) > 1e-3):
                    self.fail("bad_value", "şev geçişi ancak önceki bölgenin bittiği yerde başlayan bölgede olur")
            return t

        def volume_densities(x):
            t = self.fields({"bank": (finite, True), "loose": (finite, True), "compacted": (finite, True)})(x)
            if any(not 0.5 <= t[k] <= 4 for k in t):
                self.fail("bad_value", "yoğunluk 0,5 ile 4 t/m³ arası olur")
            return t

        def volume_factor(x):
            # Docs/adr/0957: a row's soil densities and its source (schema 176).
            t = self.fields({"from": (finite, True), "to": (finite, True), "cut": (finite, False),
                             "fill": (finite, False),
                             **({"densities": (volume_densities, False), "source": (self.text, False)}
                                if self.volume_states else {})})(x)
            if not t["to"] > t["from"]:
                self.fail("bad_value", "katsayı satırının sonu başından sonra olmalı")
            if any(not 0 < t[k] <= 10 for k in ("cut", "fill") if k in t):
                self.fail("bad_value", "katsayı 0'dan büyük, en çok 10 olur")
            if "densities" in t and ("cut" in t or "fill" in t):
                self.fail("bad_value", "yoğunluk verilen satıra katsayı yazılmaz")
            if "source" in t and (not t["source"].strip() or len(t["source"]) > 200):
                self.fail("bad_value", "katsayının kaynağı boş olmaz, en çok 200 karakter")
            return t

        def volume_strip(x):
            t = self.fields({"from": (finite, True), "to": (finite, True), "depth": (finite, True)})(x)
            if not t["to"] > t["from"]:
                self.fail("bad_value", "sıyırma satırının sonu başından sonra olmalı")
            if not 0 < t["depth"] <= 5:
                self.fail("bad_value", "bitkisel toprak kalınlığı 0'dan büyük, en çok 5 m olur")
            return t

        def volume_bench(x):
            t = self.fields({"slope": (finite, True), "height": (finite, True)})(x)
            if not (0 < t["slope"] <= 10 and 0 < t["height"] <= 10):
                self.fail("bad_value", "diş kazısının eğimi ya da basamak yüksekliği aralığın dışında")
            return t

        def approval_end(x):
            # Docs/adr/0950: how an approval ended.
            t = self.fields({"at": (self.text, False), "revoked": (self.bool, False), "note": (self.text, False)})(x)
            if "at" in t and not re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", t["at"]):
                self.fail("bad_value", "onayın bitiş günü YYYY-AA-GG biçiminde olmalı")
            if len(t.get("note", "")) > 500:
                self.fail("bad_value", "onayın bitiş notu en çok 500 karakter olur")
            return t

        def source_id(x):
            t = self.text(x)
            if not t or len(t) > 64 or any(c.isspace() for c in t):
                self.fail("bad_value", "kaynağın kimliği boş olmayan, en çok 64 karakterlik bir sözcük olmalı")
            return t

        road_source = self.fields({"id": (source_id, True), "revision": (self.uint(32), True)})

        def digest(x):
            t = self.text(x)
            if not re.fullmatch(r"[0-9a-f]{64}", t):
                self.fail("bad_value", "arazinin özeti 64 küçük onaltılık rakam olmalı")
            return t

        def volume_sources(x):
            # Docs/adr/1041: what an approval's figures were computed from (schema 204).
            t = self.fields({"corridor": (road_source, True), "alignment": (road_source, True),
                             "profile": (road_source, True), "templates": (self.array(road_source), True),
                             "superelevation": (road_source, False),
                             "surface": (self.fields({"id": (source_id, True), "digest": (digest, False),
                                                      "built": (digest, False)}), True)})(x)
            if len(t["templates"]) > 256:
                self.fail("bad_value", "en çok 256 tip kesit olur")
            return t

        def algorithm(x):
            # Docs/adr/1040: name/version, lower-case letters, digits, dots and dashes, at most 64 characters.
            t = self.text(x)
            if len(t) > 64 or not re.fullmatch(r"[a-z0-9.-]+/[0-9]+", t):
                self.fail("bad_value", "algoritma ad/sürüm biçiminde olmalı (küçük harf, rakam, nokta ve tire; en çok 64 harf)")
            return t

        def volume_approval(x):
            # Docs/adr/0906 §5: the figures as approved; 0950: its number and how it ended (schema 173); 1041: what they
            # were computed from and by which algorithm (schema 204).
            t = self.fields({"revision": (self.uint(32), True), "at": (self.text, True), "note": (self.text, False),
                             "cut": (finite, True), "fill": (finite, True), "factoredCut": (finite, True),
                             "factoredFill": (finite, True), "strip": (finite, False), "bench": (finite, False),
                             "rows": (self.array(self.array(finite)), True),
                             **({"number": (self.uint(32), False), "ended": (approval_end, False)}
                                if self.volume_history else {}),
                             **({"sources": (volume_sources, False), "algorithm": (algorithm, False)}
                                if self.road_approval_sources else {})})(x)
            if not re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", t["at"]):
                self.fail("bad_value", "onay günü YYYY-AA-GG biçiminde olmalı")
            if len(t.get("note", "")) > 500 or len(t["rows"]) > 20000 or any(len(r) != 4 for r in t["rows"]):
                self.fail("bad_value", "onayın notu ya da satırları kuralın dışında")
            return t

        def volume(x):
            # Docs/adr/0906 §4, §6: a corridor's earthwork volume by a method, its factors, topsoil and benches.
            t = self.fields({"id": (word, True), "name": (self.text, True), "corridor": (word, True),
                             "revision": (self.uint(32), False),
                             "method": (self.enum(("endArea", "prismoidal", "surfaces")
                                                  + (("grid",) if self.volume_grid else ())), True),
                             "factors": (self.array(volume_factor), False),
                             "strip": (self.array(volume_strip), False), "bench": (volume_bench, False),
                             "approved": (volume_approval, False),
                             **({"history": (self.array(volume_approval), False)} if self.volume_history else {}),
                             **({"rule": (self.enum(("roadGround", "formationGround", "roadTopsoil", "formationTopsoil")), False)}
                                if self.road_pavement else {}),
                             **({"curve": (self.bool, False)} if self.volume_curve else {}),
                             # Docs/adr/0974: the grid method's cell (schema 179).
                             **({"cell": (finite, False)} if self.volume_grid else {})})(x)
            if t["method"] == "grid" and not 0.01 <= t.get("cell", 0) <= 1000:
                self.fail("bad_value", "ızgara yöntemi 0,01 ile 1000 m arası bir hücre boyu ister")
            if t["method"] != "grid" and "cell" in t:
                self.fail("bad_value", "hücre boyu yalnız ızgara yönteminin")
            if t.get("curve") and t["method"] != "endArea":
                self.fail("bad_value", "kurp düzeltmesi yalnız ortalama alan yönteminde olur")
            history = t.get("history", [])
            if "ended" in t.get("approved", {}) or any("ended" not in a for a in history) or len(history) > 200:
                self.fail("bad_value", "geçerli onayın bitişi olmaz, geçmişteki her onayın olur; en çok 200")
            numbers = [a["number"] for a in history if a.get("number")]
            if any(b <= a for a, b in zip(numbers, numbers[1:])):
                self.fail("bad_value", "geçmişteki onayların sıra numaraları artarak gider")
            strips = t.get("strip", [])
            if len(strips) > 1000 or any(b["from"] < a["to"] for a, b in zip(strips, strips[1:])):
                self.fail("bad_value", "sıyırma satırları artan km'lerle, birbirine binmeden, en çok 1000")
            if t["method"] in ("surfaces", "grid") and ("strip" in t or "bench" in t):
                self.fail("bad_value", "sıyırma ve diş kazısı yalnız kesit yöntemleriyle")
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "kübaj hesabının adı boş, boşluklu ya da çok uzun")
            rows = t.get("factors", [])
            if len(rows) > 1000 or any(b["from"] < a["to"] for a, b in zip(rows, rows[1:])):
                self.fail("bad_value", "katsayı satırları artan km'lerle, birbirine binmeden, en çok 1000")
            return t

        def haul_point(x):
            return self.fields({"x": (finite, True), "y": (finite, True)})(x)

        def haul_network(x):
            # Docs/adr/0955: the layers of a diagram's haul roads, the connection tolerance and the reach (schema 175).
            t = self.fields({"layers": (self.array(self.text), True), "connect": (finite, True),
                             "reach": (finite, False)})(x)
            if not 1 <= len(t["layers"]) <= 20 or any(not l or len(l) > 128 for l in t["layers"]):
                self.fail("bad_value", "taşıma ağının 1 ile 20 arası katmanı olur")
            if not 0 < t["connect"] <= 50 or not 0 < t.get("reach", 1.0) <= 200:
                self.fail("bad_value", "bağlantı toleransı (0, 50] m, aksa erişim (0, 200] m olur")
            return t

        def haul_site(x):
            t = self.fields({"name": (self.text, True), "kind": (self.enum(("borrow", "waste")), True),
                             "station": (finite, True), "volume": (finite, True),
                             **({"at": (haul_point, False)} if self.haul_network else {})})(x)
            if not t["name"] or t["name"].strip() != t["name"] or not 0 < t["volume"] <= 1e12:
                self.fail("bad_value", "ödünç ya da döküm alanının adı ya da hacmi kuralın dışında")
            return t

        def haul_cost(x):
            t = self.fields({"currency": (self.text, True), "overhaul": (finite, False), "waste": (finite, False),
                             "borrow": (finite, False), "payload": (finite, False)})(x)
            cur = t["currency"]
            if not cur or cur.strip() != cur or len(cur) > 12:
                self.fail("bad_value", "para birimi boş, boşluklu ya da çok uzun")
            if any(not 0 <= t[k] <= 1e9 for k in ("overhaul", "waste", "borrow") if k in t):
                self.fail("bad_value", "birim fiyat 0 ya da daha büyük olmalı")
            if "payload" in t and not 0 < t["payload"] <= 1000:
                self.fail("bad_value", "kamyon yükü 0'dan büyük, en çok 1000 m³ olur")
            return t

        def haul_unsuitable(x):
            # Docs/adr/0944: the share of the cut unsuitable for fill between two stations.
            t = self.fields({"from": (finite, True), "to": (finite, True), "share": (finite, True)})(x)
            if not t["to"] > t["from"] or not 0 <= t["share"] <= 100:
                self.fail("bad_value", "uygunsuz malzeme satırının aralığı ya da payı kuralın dışında")
            return t

        def haul_barrier(x):
            # Docs/adr/0944: something the haul road crosses, its detour or closed.
            t = self.fields({"name": (self.text, True), "station": (finite, True), "detour": (finite, False)})(x)
            if not t["name"] or t["name"].strip() != t["name"] or len(t["name"]) > 120:
                self.fail("bad_value", "engelin adı boş, boşluklu ya da çok uzun")
            if "detour" in t and not 0 <= t["detour"] <= 100000:
                self.fail("bad_value", "dolaşma uzunluğu 0 ile 100 km arası olur")
            return t

        def haul_approved_site(x):
            t = self.fields({"name": (self.text, True), "capacity": (finite, True), "used": (finite, True)})(x)
            if not t["name"] or len(t["name"]) > 120:
                self.fail("bad_value", "onaylı alanın adı boş ya da çok uzun")
            return t

        def haul_approval(x):
            # Docs/adr/0954: a haul plan as approved, its number and how it ended (schema 174).
            t = self.fields({"number": (self.uint(32), True), "at": (self.text, True), "note": (self.text, False),
                             "revision": (self.uint(32), True), "volumeRevision": (self.uint(32), True),
                             "volumeApproval": (self.uint(32), False), "cost": (self.bool, False),
                             "moment": (finite, True), "moved": (finite, True), "total": (finite, False),
                             "sites": (self.array(haul_approved_site), False), "ended": (approval_end, False)})(x)
            if not re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", t["at"]):
                self.fail("bad_value", "taşıma planı onayının günü YYYY-AA-GG biçiminde olmalı")
            if t["number"] < 1 or len(t.get("note", "")) > 500 or len(t.get("sites", [])) > 1000:
                self.fail("bad_value", "taşıma planı onayının numarası, notu ya da alanları kuralın dışında")
            return t

        def haul(x):
            # Docs/adr/0907: a volume's mass haul diagram, its balance line, free haul, sites and prices; 0944: its
            # unsuitable cut and barriers (schema 171); 0954: its approved plan and history (schema 174).
            t = self.fields({"id": (word, True), "name": (self.text, True), "volume": (word, True),
                             "revision": (self.uint(32), False), "balance": (finite, False), "free": (finite, False),
                             "sites": (self.array(haul_site), False), "cost": (haul_cost, False),
                             **({"unsuitable": (self.array(haul_unsuitable), False),
                                 "barriers": (self.array(haul_barrier), False)} if self.haul_sorting else {}),
                             **({"approved": (haul_approval, False), "history": (self.array(haul_approval), False)}
                                if self.haul_approval else {}),
                             **({"network": (haul_network, False)} if self.haul_network else {})})(x)
            if any("at" in s for s in t.get("sites", [])) and "network" not in t:
                self.fail("bad_value", "konumu verilen alana taşıma ağıyla gidilir; taşıma ağı yok")
            history = t.get("history", [])
            if "ended" in t.get("approved", {}) or any("ended" not in a for a in history) or len(history) > 200:
                self.fail("bad_value", "geçerli taşıma onayının bitişi olmaz, geçmişteki her onayın olur; en çok 200")
            numbers = [a["number"] for a in history] + ([t["approved"]["number"]] if "approved" in t else [])
            if any(b <= a for a, b in zip(numbers, numbers[1:])):
                self.fail("bad_value", "taşıma planı onaylarının numaraları artarak gider")
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "Brüknerin adı boş, boşluklu ya da çok uzun")
            if "free" in t and not 0 < t["free"] <= 100000:
                self.fail("bad_value", "serbest taşıma 0'dan büyük, en çok 100 km olur")
            if len(t.get("sites", [])) > 64:
                self.fail("bad_value", "en çok 64 ödünç ve döküm alanı olur")
            if len(t.get("unsuitable", [])) > 64 or len(t.get("barriers", [])) > 64:
                self.fail("bad_value", "en çok 64 uygunsuz malzeme satırı ve 64 engel olur")
            rows = t.get("unsuitable", [])
            if any(a["from"] < b["to"] and b["from"] < a["to"] for i, a in enumerate(rows) for b in rows[:i]):
                self.fail("bad_value", "uygunsuz malzeme satırları kesişmemeli")
            return t

        def road_sheet(x):
            t = self.fields({"sheet": (word, True), "from": (finite, True), "to": (finite, True),
                             "view": (self.array(self.array(finite)), False)})(x)
            if not t["from"] <= t["to"]:
                self.fail("bad_value", "paftanın aralığının başı sonundan sonra olamaz")
            if "view" in t and (len(t["view"]) != 2 or any(len(c) != 2 for c in t["view"])):
                self.fail("bad_value", "boykesit görünümünün çerçevesi iki köşedir")
            return t

        def sheet_set(x):
            # Docs/adr/0908 §10: a plan–profile sheet set along an alignment, with its sources' revisions.
            t = self.fields({"id": (word, True), "name": (self.text, True), "alignment": (word, True),
                             "alignmentRevision": (self.uint(32), False), "profile": (word, False),
                             "profileRevision": (self.uint(32), False), "sections": (word, False),
                             "sectionsRevision": (self.uint(32), False), "from": (finite, True), "to": (finite, True),
                             "scale": (self.uint(32), True), "overlap": (finite, False),
                             "sheets": (self.array(road_sheet), True)})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "pafta takımının adı boş, boşluklu ya da çok uzun")
            if not t["from"] <= t["to"] or not 1 <= t["scale"] <= 1_000_000 or t.get("overlap", 0) < 0:
                self.fail("bad_value", "pafta takımının aralığı, ölçeği ya da bindirmesi kuralın dışında")
            if not 1 <= len(t["sheets"]) <= 500 or len({y["sheet"] for y in t["sheets"]}) != len(t["sheets"]):
                self.fail("bad_value", "pafta takımında 1 ile 500 arası, kimlikleri tek pafta olur")
            return t

        def guardrail(x):
            # Docs/adr/0909 §1: a guardrail along a corridor by the project's own rule, with its source.
            warrant = self.fields({"height": (finite, True), "slope": (finite, False)})
            rule = self.fields({"source": (self.text, True), "warrants": (self.array(warrant), True),
                                "approach": (finite, True), "leaving": (finite, True), "gap": (finite, True)})
            t = self.fields({"id": (word, True), "name": (self.text, True), "corridor": (word, True),
                             "corridorRevision": (self.uint(32), False), "revision": (self.uint(32), False),
                             "rule": (rule, True), "step": (finite, True), "offset": (finite, False)})(x)
            name, r = t["name"], t["rule"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "otokorkuluğun adı boş, boşluklu ya da çok uzun")
            if not r["source"] or r["source"].strip() != r["source"] or len(r["source"]) > 200:
                self.fail("bad_value", "otokorkuluk kuralının kaynağı boş, boşluklu ya da çok uzun")
            if not 1 <= len(r["warrants"]) <= 32 or any(not 0 <= w["height"] <= 1000 or not 0 < w.get("slope", 1) <= 1000
                                                         for w in r["warrants"]):
                self.fail("bad_value", "otokorkuluk kuralının satırları kuralın dışında")
            if any(not 0 <= r[f] <= 10_000 for f in ("approach", "leaving", "gap")) or not 0 < t["step"] <= 1000 \
                    or abs(t.get("offset", 0)) > 100:
                self.fail("bad_value", "otokorkuluğun uzunlukları, okuma aralığı ya da uzaklığı kuralın dışında")
            return t

        def culvert(x):
            # Docs/adr/0909 §2: a culvert across a corridor, a pipe or box barrel of the project's sizes.
            def shape(y):
                if not isinstance(y, dict) or y.get("kind") not in ("pipe", "box"):
                    self.fail("bad_value", "menfezin kesiti boru ya da kutudur")
                if y["kind"] == "pipe":
                    s = self.fields({"kind": (self.text, True), "diameter": (finite, True), "thickness": (finite, True),
                                     "count": (self.uint(32), True), "spacing": (finite, False)})(y)
                    sizes, n = [s["diameter"], s["thickness"]], s["count"]
                    if not 0 <= s.get("spacing", 0) <= 100:
                        self.fail("bad_value", "borular arası boşluk kuralın dışında")
                else:
                    s = self.fields({"kind": (self.text, True), "width": (finite, True), "height": (finite, True),
                                     "thickness": (finite, True), "slab": (finite, True), "cells": (self.uint(32), True)})(y)
                    sizes, n = [s["width"], s["height"], s["thickness"], s["slab"]], s["cells"]
                if any(not 0 < v <= 100 for v in sizes) or not 1 <= n <= 20:
                    self.fail("bad_value", "menfezin ölçüleri ya da göz ve boru sayısı kuralın dışında")
                return s
            t = self.fields({"id": (word, True), "name": (self.text, True), "corridor": (word, True),
                             "corridorRevision": (self.uint(32), False), "revision": (self.uint(32), False),
                             "station": (finite, True), "skew": (finite, False), "shape": (shape, True),
                             "invert": (finite, True), "slope": (finite, True),
                             "flow": (self.enum(("right", "left")), True), "extend": (finite, False),
                             "cover": (finite, False), "material": (self.text, False), "roughness": (finite, False)})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "menfezin adı boş, boşluklu ya da çok uzun")
            if not abs(t.get("skew", 0)) < 90 or not 0 <= t["slope"] <= 1 or not 0 <= t.get("extend", 0) <= 100 \
                    or not 0 <= t.get("cover", 0) <= 100 or not 0 < t.get("roughness", 0.5) <= 1:
                self.fail("bad_value", "menfezin açısı, eğimi, uzatması, örtüsü ya da pürüzlülüğü kuralın dışında")
            return t

        def wall(x):
            # Docs/adr/0909 §3: a retaining wall along a corridor's side, a cantilever cross of the project's sizes.
            def shape(y):
                s = self.fields({"top": (finite, True), "batter": (finite, False), "footing": (finite, True),
                                 "base": (finite, True), "toe": (finite, False), "cover": (finite, False),
                                 "above": (finite, False)})(y)
                if any(not 0 < s[k] <= 100 for k in ("top", "footing", "base")) or not 0 <= s.get("batter", 0) <= 10 \
                        or any(not 0 <= s.get(k, 0) <= 100 for k in ("toe", "cover", "above")) \
                        or s.get("toe", 0) + s["top"] > s["footing"] + 1e-9:
                    self.fail("bad_value", "istinat duvarının ölçüleri kuralın dışında")
                return s
            t = self.fields({"id": (word, True), "name": (self.text, True), "corridor": (word, True),
                             "corridorRevision": (self.uint(32), False), "revision": (self.uint(32), False),
                             "side": (self.enum(("left", "right")), True), "from": (finite, True), "to": (finite, True),
                             "step": (finite, True), "shape": (shape, True), "highest": (finite, False),
                             "material": (self.text, False)})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "istinat duvarının adı boş, boşluklu ya da çok uzun")
            if not t["from"] < t["to"] or not 0 < t["step"] <= 1000 or (t["to"] - t["from"]) / t["step"] > 5000 \
                    or not 0 < t.get("highest", 1) <= 100:
                self.fail("bad_value", "istinat duvarının km'leri, okuma aralığı ya da en yükseği kuralın dışında")
            return t

        def platform(x):
            # Docs/adr/0927: a graded pad, a plane inside a closed boundary, its slopes run out to a terrain surface.
            corner = self.array(finite)
            t = self.fields({"id": (word, True), "name": (self.text, True), "revision": (self.uint(32), False),
                             "corners": (self.array(corner), True), "base": (self.array(finite), True),
                             "grade": (finite, False), "direction": (finite, False), "cut": (finite, True),
                             "fill": (finite, True), "step": (finite, True), "fan": (finite, True),
                             "reach": (finite, True), "surface": (word, True)})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "platformun adı boş, boşluklu ya da çok uzun")
            if not 3 <= len(t["corners"]) <= 1000 or any(len(c) != 2 for c in t["corners"]) or len(t["base"]) != 3:
                self.fail("bad_value", "platformun sınırı 3 ile 1000 arası köşe, tabanı üç sayı olur")
            if abs(t.get("grade", 0)) > 1 or not -360 <= t.get("direction", 0) <= 360 or \
                    not 0 < t["cut"] <= 100 or not 0 < t["fill"] <= 100 or not 0 < t["step"] <= 1000 or \
                    not 0 < t["reach"] <= 10000 or not 0 < t["fan"] <= 90:
                self.fail("bad_value", "platformun eğimi, yönü, şevleri, aralığı, yelpazesi ya da erimi kuralın dışında")
            return t

        def junction(x):
            # Docs/adr/0910 §2: a junction of two alignments, at grade with its curb returns' radii or separated.
            leg = self.fields({"alignment": (word, True), "alignmentRevision": (self.uint(32), False),
                               "left": (finite, True), "right": (finite, True)})
            t = self.fields({"id": (word, True), "name": (self.text, True), "revision": (self.uint(32), False),
                             "kind": (self.enum(("atGrade", "separated")), True), "legs": (self.array(leg), True),
                             "at": (self.uint(32), False), "radius": (finite, False),
                             "radii": (self.array(finite), False)})(x)
            name = t["name"]
            if not name or name.strip() != name or len(name) > 120:
                self.fail("bad_value", "kavşağın adı boş, boşluklu ya da çok uzun")
            legs = t["legs"]
            if len(legs) != 2 or legs[0]["alignment"] == legs[1]["alignment"] or t.get("at", 0) > 64 or any(
                    not 0 < g[k] <= 100 for g in legs for k in ("left", "right")):
                self.fail("bad_value", "kavşağın iki kolu ayrı akslarda, kenarları (0, 100] m olur")
            size = lambda v: 0 < v <= 1000  # noqa: E731
            if t["kind"] == "atGrade":
                if not size(t.get("radius", 0)) or ("radii" in t and (len(t["radii"]) != 4
                                                                     or not all(size(v) for v in t["radii"]))):
                    self.fail("bad_value", "hemzemin kavşağın yarıçapları kuralın dışında")
            elif "radius" in t or "radii" in t:
                self.fail("bad_value", "katlı kavşakta dönüş yayı olmaz")
            return t

        def pay(x):
            # Docs/adr/0909 §4: the pay item book, the agency's items and the rules giving them KentOS's quantities.
            measures = ("guardrailLength", "culvertLength", "culvertPipes", "culvertConcrete", "wallLength", "wallFace",
                        "wallConcrete", "volumeCut", "volumeFill", "volumeFactoredCut", "volumeFactoredFill")
            item = self.fields({"code": (self.text, True), "name": (self.text, True), "unit": (self.text, True),
                                "price": (finite, False)})
            rule = self.fields({"measure": (self.enum(measures), True), "item": (self.text, True),
                                "factor": (finite, True), "material": (self.text, False)})
            t = self.fields({"source": (self.text, True), "version": (self.text, True),
                             "revision": (self.uint(32), False), "currency": (self.text, False),
                             "items": (self.array(item), True), "rules": (self.array(rule), False)})(x)

            def ok(s, most):
                return bool(s.strip()) and s.strip() == s and len(s) <= most
            if not ok(t["source"], 200) or not ok(t["version"], 64) or not ok(t.get("currency", "x"), 12):
                self.fail("bad_value", "poz defterinin kaynağı, sürümü ya da para birimi kuralın dışında")
            if not 1 <= len(t["items"]) <= 2000 or len(t.get("rules", [])) > 2000:
                self.fail("bad_value", "poz defterinde 1 ile 2000 arası poz ve en çok 2000 kural olur")
            codes = [i["code"] for i in t["items"]]
            if len(set(codes)) != len(codes) or any(not ok(i["code"], 64) or not ok(i["name"], 300)
                                                    or not ok(i["unit"], 16) or not 0 <= i.get("price", 0) <= 1e12
                                                    for i in t["items"]):
                self.fail("bad_value", "poz defterinin pozları kuralın dışında")
            for r_ in t.get("rules", []):
                if r_["item"] not in codes or not 0 < r_["factor"] <= 1e6:
                    self.fail("bad_value", "poz defterinin kuralı defterde olmayan poza ya da kuralın dışında çarpanla")
                if "material" in r_ and (not r_["measure"].startswith(("culvert", "wall")) or not ok(r_["material"], 120)):
                    self.fail("bad_value", "malzeme yalnız menfez ve istinat duvarı ölçülerinde olur")
            return t

        def drawing(x):
            # Docs/adr/0911 §1: what a road command drew, its sources' stamps and its objects.
            commands = ("road.alignments.label", "road.profiles.draw", "road.sections.draw", "road.corridors.draw",
                        "road.guardrails.draw", "road.culverts.draw", "road.walls.draw", "road.junctions.draw",
                        "road.terrains.contours", "road.platforms.draw")
            # A zero line's drawing since schema 198 (docs/adr/1720).
            if self.map_drawings:
                commands += ("road.terrains.zeroline",)
            # Cut and fill zones' drawing since schema 205 (docs/adr/1840).
            if self.cutfill_drawings:
                commands += ("road.terrains.cutfill",)
            kinds = ("surface", "alignment", "profile", "template", "sections", "superelevation", "corridor",
                     "guardrail", "culvert", "wall", "junction", "platform")
            # A pipe run profile's drawing and a network as a source since schema 212 (docs/adr/3560).
            if self.pipe_profile_drawings:
                commands += ("cad.pipes.profile",)
                kinds += ("network",)
            # A sheet's contour lines' drawing and a layer as a source since schema 246 (docs/adr/4740); before it they
            # are refused as values.
            commands += ("road.terrains.sheetcontours",)
            kinds += ("layer",)
            source = self.fields({"kind": (self.enum(kinds), True), "id": (self.text, True), "digest": (self.text, True)})
            t = self.fields({"id": (self.text, True), "command": (self.enum(commands), True), "input": (self.any, True),
                             "sources": (self.array(source), True), "uids": (self.array(self.text), False),
                             "digest": (self.text, True), "version": (self.uint(32), False),
                             "revision": (self.text, False)})(x)
            # The version that drew it and the revision its write made, since schema 209 (docs/adr/2840).
            if not self.drawing_provenance and ("version" in t or "revision" in t):
                self.fail("bad_value", "çizim kaydının işlem sürümü ve çıktı revizyonu şema 209'dan önce yazılmaz")
            if t.get("version") == 0:
                self.fail("bad_value", "çizimin işlem sürümü 1 ya da daha büyük olur")
            rev = t.get("revision")
            if rev is not None and (not 1 <= len(rev) <= 20 or not rev.isascii() or not rev.isdigit()
                                    or int(rev) >= 2 ** 64):
                self.fail("bad_value", "çizimin çıktı revizyonu bir doğal sayı olur (en çok 20 hane)")
            stamp = lambda s: len(s) == 16 and all(c in "0123456789abcdef" for c in s)  # noqa: E731
            if not isinstance(t["input"], dict):
                self.fail("bad_value", "çizimin girdisi bir nesne olur")
            if not 1 <= len(t["sources"]) <= 256 or not stamp(t["digest"]) or \
                    any(not stamp(s["digest"]) for s in t["sources"]) or \
                    len({(s["kind"], s["id"]) for s in t["sources"]}) != len(t["sources"]):
                self.fail("bad_value", "çizimin 1 ile 256 arası ayrı kaynağı olur, özetleri 16 onaltılık hane")
            if len(t.get("uids", [])) > 1_000_000:
                self.fail("bad_value", "çizimin en çok 1 000 000 nesnesi olur")
            if not self.sheet_contour_drawings and (t["command"] == "road.terrains.sheetcontours"
                                                    or any(s["kind"] == "layer" for s in t["sources"])):
                self.fail("bad_value", "pafta eğrileri çizimi ve katman kaynağı şema 246'dan önce yazılmaz")
            return t

        r = self.fields({"surfaces": (self.array(surface), False), "alignments": (self.array(alignment), False),
                         "profiles": (self.array(profile), False), "templates": (self.array(template), False),
                         "sections": (self.array(section_set), False),
                         "superelevations": (self.array(superelevation), False),
                         "corridors": (self.array(corridor), False),
                         "volumes": (self.array(volume), False), "hauls": (self.array(haul), False),
                         "sheetSets": (self.array(sheet_set), False),
                         "guardrails": (self.array(guardrail), False),
                         "culverts": (self.array(culvert), False),
                         "walls": (self.array(wall), False), "platforms": (self.array(platform), False),
                         "pay": (pay, False),
                         "junctions": (self.array(junction), False),
                         "drawings": (self.array(drawing), False), "autoRebuild": (self.bool, False),
                         "rebuildWhole": (self.bool, False)})(v)
        # Drawing again whole is schema 246's (docs/adr/4740); a sheet's contour lines' drawing and a layer source too.
        if not self.sheet_contour_drawings and r.get("rebuildWhole"):
            self.fail("bad_value", "bütün yeniden üretim şema 246'dan önce yazılmaz")
        got = r.get("surfaces", [])
        lines = r.get("alignments", [])
        profiles = r.get("profiles", [])
        templates = r.get("templates", [])
        sets = r.get("sections", [])
        supers = r.get("superelevations", [])
        corridors = r.get("corridors", [])
        volumes = r.get("volumes", [])
        hauls = r.get("hauls", [])
        sheet_sets = r.get("sheetSets", [])
        guardrails = r.get("guardrails", [])
        culverts = r.get("culverts", [])
        walls = r.get("walls", [])
        platforms = r.get("platforms", [])
        if not (got or lines or profiles or templates or sets or supers or corridors or volumes or hauls or sheet_sets
                or guardrails or culverts or walls or platforms or "pay" in r or r.get("junctions") or r.get("drawings")
                or r.get("autoRebuild") or r.get("rebuildWhole")):
            self.fail("bad_value", "boş yol ayarı yazılmaz")
        if len(got) > 64 or ("surfaces" in r and not got):
            self.fail("bad_value", "yol ayarında 1 ile 64 arası yüzey olur")
        if len({x["id"] for x in got}) != len(got) or len({x["name"].lower() for x in got}) != len(got):
            self.fail("bad_value", "iki yüzeyin kimliği ya da adı aynı")
        if "alignments" in r and not lines or len(lines) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası aks olur")
        if len({x["id"] for x in lines}) != len(lines) or len({x["name"].lower() for x in lines}) != len(lines):
            self.fail("bad_value", "iki aksın kimliği ya da adı aynı")
        for x in lines:
            if "offsetOf" in x:
                src = next((y for y in lines if y["id"] == x["offsetOf"]["alignment"]), None)
                if src is None or "offsetOf" in src:
                    self.fail("bad_value", "paralel aks yalnız PI'larıyla kurulan aksa bağlanır")
        if "profiles" in r and not profiles or len(profiles) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası boykesit olur")
        if len({x["id"] for x in profiles}) != len(profiles) or len({x["name"].lower() for x in profiles}) != len(profiles):
            self.fail("bad_value", "iki boykesitin kimliği ya da adı aynı")
        for x in profiles:
            src = next((y for y in lines if y["id"] == x["alignment"]), None)
            if src is None or "offsetOf" in src:
                self.fail("bad_value", "boykesit yalnız PI'larıyla kurulan aksa bağlanır")
        if "templates" in r and not templates or len(templates) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası tip kesit olur")
        if len({x["id"] for x in templates}) != len(templates) or len({x["name"].lower() for x in templates}) != len(templates):
            self.fail("bad_value", "iki tip kesitin kimliği ya da adı aynı")
        if "sections" in r and not sets or len(sets) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası kesit takımı olur")
        if len({x["id"] for x in sets}) != len(sets) or len({x["name"].lower() for x in sets}) != len(sets):
            self.fail("bad_value", "iki kesit takımının kimliği ya da adı aynı")
        for x in sets:
            src = next((y for y in lines if y["id"] == x["alignment"]), None)
            if src is None or "offsetOf" in src:
                self.fail("bad_value", "kesit takımı yalnız PI'larıyla kurulan aksa bağlanır")
            prof = next((y for y in profiles if y["id"] == x.get("profile")), None) if "profile" in x else None
            if "profile" in x and (prof is None or prof["alignment"] != x["alignment"]):
                self.fail("bad_value", "kesit takımının boykesiti projede yok ya da takımın aksında değil")
            if "template" in x and all(y["id"] != x["template"] for y in templates):
                self.fail("bad_value", "kesit takımının tip kesiti projede yok")
            sup = next((y for y in supers if y["id"] == x.get("superelevation")), None) if "superelevation" in x else None
            if "superelevation" in x and (sup is None or sup["alignment"] != x["alignment"]):
                self.fail("bad_value", "kesit takımının dever çizelgesi projede yok ya da takımın aksında değil")
        if "superelevations" in r and not supers or len(supers) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası dever çizelgesi olur")
        if len({x["id"] for x in supers}) != len(supers) or len({x["name"].lower() for x in supers}) != len(supers):
            self.fail("bad_value", "iki dever çizelgesinin kimliği ya da adı aynı")
        for x in supers:
            src = next((y for y in lines if y["id"] == x["alignment"]), None)
            if src is None or "offsetOf" in src:
                self.fail("bad_value", "dever çizelgesi yalnız PI'larıyla kurulan aksa bağlanır")
        if "corridors" in r and not corridors or len(corridors) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası koridor olur")
        if len({x["id"] for x in corridors}) != len(corridors) or len({x["name"].lower() for x in corridors}) != len(corridors):
            self.fail("bad_value", "iki koridorun kimliği ya da adı aynı")
        for x in corridors:
            src = next((y for y in lines if y["id"] == x["alignment"]), None)
            if src is None or "offsetOf" in src:
                self.fail("bad_value", "koridor yalnız PI'larıyla kurulan aksa bağlanır")
            prof = next((y for y in profiles if y["id"] == x["profile"]), None)
            if prof is None or prof["alignment"] != x["alignment"]:
                self.fail("bad_value", "koridorun boykesiti projede yok ya da koridorun aksında değil")
            if "superelevation" in x:
                sup = next((y for y in supers if y["id"] == x["superelevation"]), None)
                if sup is None or sup["alignment"] != x["alignment"]:
                    self.fail("bad_value", "koridorun dever çizelgesi projede yok ya da koridorun aksında değil")
            if any(all(y["id"] != g["template"] for y in templates) for g in x["regions"]):
                self.fail("bad_value", "koridor bölgesinin tip kesiti projede yok")
        if "volumes" in r and not volumes or len(volumes) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası kübaj hesabı olur")
        if len({x["id"] for x in volumes}) != len(volumes) or len({x["name"].lower() for x in volumes}) != len(volumes):
            self.fail("bad_value", "iki kübaj hesabının kimliği ya da adı aynı")
        if any(all(y["id"] != x["corridor"] for y in corridors) for x in volumes):
            self.fail("bad_value", "kübaj hesabının koridoru projede yok")
        if "hauls" in r and not hauls or len(hauls) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası Brükner olur")
        if len({x["id"] for x in hauls}) != len(hauls) or len({x["name"].lower() for x in hauls}) != len(hauls):
            self.fail("bad_value", "iki Brüknerin kimliği ya da adı aynı")
        if any(all(y["id"] != x["volume"] for y in volumes) for x in hauls):
            self.fail("bad_value", "Brüknerin kübaj hesabı projede yok")
        if "sheetSets" in r and not sheet_sets or len(sheet_sets) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası pafta takımı olur")
        if len({x["id"] for x in sheet_sets}) != len(sheet_sets) or \
                len({x["name"].lower() for x in sheet_sets}) != len(sheet_sets):
            self.fail("bad_value", "iki pafta takımının kimliği ya da adı aynı")
        for x in sheet_sets:
            a = next((y for y in lines if y["id"] == x["alignment"]), None)
            if a is None or "offsetOf" in a:
                self.fail("bad_value", "pafta takımının aksı projede yok ya da paralel aks")
            if "profile" in x and all(y["id"] != x["profile"] or y["alignment"] != x["alignment"] for y in profiles):
                self.fail("bad_value", "pafta takımının boykesiti projede aynı aksta yok")
            if "sections" in x and all(y["id"] != x["sections"] or y["alignment"] != x["alignment"] for y in sets):
                self.fail("bad_value", "pafta takımının kesit takımı projede aynı aksta yok")
        if "guardrails" in r and not guardrails or len(guardrails) > 256:
            self.fail("bad_value", "yol ayarında 1 ile 256 arası otokorkuluk olur")
        if len({x["id"] for x in guardrails}) != len(guardrails) or \
                len({x["name"].lower() for x in guardrails}) != len(guardrails):
            self.fail("bad_value", "iki otokorkuluğun kimliği ya da adı aynı")
        if any(all(y["id"] != x["corridor"] for y in corridors) for x in guardrails):
            self.fail("bad_value", "otokorkuluğun koridoru projede yok")
        if "culverts" in r and not culverts or len(culverts) > 1000:
            self.fail("bad_value", "yol ayarında 1 ile 1000 arası menfez olur")
        if len({x["id"] for x in culverts}) != len(culverts) or \
                len({x["name"].lower() for x in culverts}) != len(culverts):
            self.fail("bad_value", "iki menfezin kimliği ya da adı aynı")
        if any(all(y["id"] != x["corridor"] for y in corridors) for x in culverts):
            self.fail("bad_value", "menfezin koridoru projede yok")
        if "walls" in r and not walls or len(walls) > 1000:
            self.fail("bad_value", "yol ayarında 1 ile 1000 arası istinat duvarı olur")
        if len({x["id"] for x in walls}) != len(walls) or len({x["name"].lower() for x in walls}) != len(walls):
            self.fail("bad_value", "iki istinat duvarının kimliği ya da adı aynı")
        if any(all(y["id"] != x["corridor"] for y in corridors) for x in walls):
            self.fail("bad_value", "istinat duvarının koridoru projede yok")
        if "platforms" in r and not platforms or len(platforms) > 1000:
            self.fail("bad_value", "yol ayarında 1 ile 1000 arası platform olur")
        if len({x["id"] for x in platforms}) != len(platforms) or \
                len({x["name"].lower() for x in platforms}) != len(platforms):
            self.fail("bad_value", "iki platformun kimliği ya da adı aynı")
        if any(all(y["id"] != x["surface"] for y in got) for x in platforms):
            self.fail("bad_value", "platformun arazi yüzeyi projede yok")
        drawings = r.get("drawings", [])
        if "drawings" in r and not drawings or len(drawings) > 1000 or \
                len({d["id"] for d in drawings}) != len(drawings):
            self.fail("bad_value", "yol ayarında 1 ile 1000 arası, kimlikleri ayrı yol çizimi olur")
        junctions = r.get("junctions", [])
        if "junctions" in r and not junctions or len(junctions) > 1000:
            self.fail("bad_value", "yol ayarında 1 ile 1000 arası kavşak olur")
        if len({x["id"] for x in junctions}) != len(junctions) or \
                len({x["name"].lower() for x in junctions}) != len(junctions):
            self.fail("bad_value", "iki kavşağın kimliği ya da adı aynı")
        for x in junctions:
            for g in x["legs"]:
                a = next((y for y in lines if y["id"] == g["alignment"]), None)
                if a is None or "offsetOf" in a:
                    self.fail("bad_value", "kavşağın kolu projede PI'larıyla kurulan bir aks olmalı")
        return r

    def arch_(self, v):
        """The project's levels and the walls' detail (docs/adr/0339 §3); an empty one is not written."""
        a = self.fields({"levels": (self.array(self.fields({"id": (self.text, True), "name": (self.text, True),
                                                            "elevation": (self.float, True), "height": (self.float, False)})), False),
                         "detail": (self.enum(WALL_DETAILS), False),
                         # Schema 78 (docs/adr/0342 §1): the project's space method.
                         **({"spaceMethod": (self.enum(SPACE_METHODS), False)} if self.spaces else {}),
                         # Schema 82 (docs/adr/0346 §2): the phases the drawing shows.
                         **({"phaseView": (self.enum(("all", "existing", "demolition", "proposed")
                                                      + (("renovation",) if self.renovation_view else ())), False)}
                            if self.phases else {}),
                         **({key:(self.any, False) for key in ("spaceNames","spaceUsages","spaceNumberPrefixes")} if self.space_choices else {}),
                         # Schema 120 (docs/adr/0720): the level and view the drawing opens with.
                         **({"activeLevel": (lambda x: None if x is None else self.text(x), False),
                             "levelView": (self.enum(LEVEL_VIEWS), False)} if self.level_state else {}),
                         # Schema 139 (docs/adr/0772): the project's door and window types.
                         **({"openingTypes": (self.array(self.opening_type), False)} if self.opening_types else {}),
                         # Schema 138 (docs/adr/0775): the project's room modules.
                         **({"modules": (self.any, False)} if self.modules else {}),
                         # Schema 149 (docs/adr/0788): the project's design option sets.
                         **({"options": (self.any, False)} if self.options else {}),
                         # Schema 154 (docs/adr/0808): combinations of the sets' options.
                         **({"optionCombos": (self.any, False)} if self.option_combos else {}),
                         # Schema 130 (docs/adr/0732 §3): Mimari denetim's exceptions.
                         **({"auditExceptions": (self.array(self.fields({
                             "key": (self.text, True), "code": (self.text, True),
                             "uids": (self.array(self.uid_text), True), "digest": (self.text, True),
                             "note": (self.text, False)})), False)} if self.audit_exceptions else {}),
                         # Schema 140 (docs/adr/0773): the building program.
                         **({"program": (self.program_, False)} if self.building_program else {}),
                         # Schema 148 (docs/adr/0785): the project's building materials.
                         **({"materials": (self.array(self.material_), False)} if self.materials else {}),
                         # Schema 217 (docs/adr/8012): the height the project's plans are cut at.
                         **({"cutHeight": (self.float, False)} if self.plan_cut else {}),
                         # Schema 218 (docs/adr/8013): how the plan's lines are weighted.
                         **({"lineGroups": (self.enum(("own", "byScale")), False)} if self.line_groups else {}),
                         # Schema 222 (docs/adr/8030): the parcel's zoning.
                         **({"zoning": (self.fields({"parcelArea": (self.float, True), "far": (self.float, False),
                                                      "coverage": (self.float, False)}), False)} if self.zoning else {}),
                         # Schema 224 (docs/adr/8032): the site plan.
                         **({"site": (self.fields({"parcel": (self.text, False),
                                                    "edges": (self.array(self.fields({"kind": (self.enum(("front", "back", "public")), False),
                                                                                      "setback": (self.float, False)})), False),
                                                    "datum": (self.float, False), "envelope": (self.text, False),
                                                    # Architecture data 43 (docs/adr/8174): the natural and the graded ground,
                                                    # each its survey's layers.
                                                    **({"naturalGround": (self.fields({"layers": (self.array(self.text), True)}), False),
                                                        "gradedGround": (self.fields({"layers": (self.array(self.text), True)}), False)}
                                                       if self.arch_version >= ARCH_WITH_GROUND else {})}), False)}
                            if self.site_plan else {}),
                         # Schema 225 (docs/adr/8034): the municipality's regulation.
                         **({"localRules": (self.enum(("sivas",)), False)} if self.local_rules else {}),
                         # Schema 226 (docs/adr/8035): the building's sprinkler system.
                         **({"sprinklers": (self.only_true, False)} if self.sprinklers else {}),
                         # Architecture data 44 (docs/adr/8176): the colour plan.
                         **({"colorPlan": (self.fields({"scheme": (self.enum(("usage", "unit")), True)}), False)}
                            if self.arch_version >= ARCH_WITH_COLOR_PLAN else {})})(v)
        if not a:
            self.fail("bad_value", "boş mimari ayar yazılmaz")
        if "zoning" in a:
            z = a["zoning"]
            if not (math.isfinite(z["parcelArea"]) and 0 < z["parcelArea"] <= 1e8):
                self.fail("bad_value", "parsel alanı sıfırdan büyük olur")
            if "far" in z and not (math.isfinite(z["far"]) and 0 < z["far"] <= 50):
                self.fail("bad_value", "emsal sıfırdan büyük, en çok 50 olur")
            if "coverage" in z and not (math.isfinite(z["coverage"]) and 0 < z["coverage"] <= 1):
                self.fail("bad_value", "TAKS sıfırdan büyük, en çok 1 olur")
        if "site" in a:
            site = a["site"]
            if not site:
                self.fail("bad_value", "boş vaziyet planı yazılmaz")
            for key in ("parcel", "envelope"):
                if key in site and not site[key].strip():
                    self.fail("bad_value", "parselin ve yaklaşma sınırının kimliği boş olamaz")
            edges = site.get("edges")
            if edges is not None and (not edges or len(edges) > 1000):
                self.fail("bad_value", "parselin kenarları boş yazılmaz, en çok 1000 olur")
            for e in edges or []:
                if "setback" in e and not (math.isfinite(e["setback"]) and 0 < e["setback"] <= 100):
                    self.fail("bad_value", "bahçe mesafesi sıfırdan büyük, en çok 100 m olur")
            if "datum" in site and not (math.isfinite(site["datum"]) and abs(site["datum"]) <= 10000):
                self.fail("bad_value", "±0,00 kotu en çok ±10 000 m olur")
            for key in ("naturalGround", "gradedGround"):
                layers = site.get(key, {}).get("layers")
                if layers is not None and (not layers or len(layers) > 16 or any(not l.strip() for l in layers)
                                           or len(set(layers)) != len(layers)):
                    self.fail("bad_value", "zemin 1–16 katmandan kurulur; kimlikleri dolu ve birer kez")
            if "naturalGround" in site and "gradedGround" in site \
                    and set(site["naturalGround"]["layers"]) == set(site["gradedGround"]["layers"]):
                self.fail("bad_value", "tabii ve tesviye zemin aynı katmanlardan kurulamaz")
        if "cutHeight" in a and not (math.isfinite(a["cutHeight"]) and CUT_HEIGHT_RANGE[0] <= a["cutHeight"] <= CUT_HEIGHT_RANGE[1]):
            self.fail("bad_value", "planın kesme yüksekliği 0,3 ile 3 m arasında olur")
        ids, names = set(), set()
        for lv in a.get("levels", []):
            if not lv["id"] or lv["id"] in ids or not lv["name"].strip() or lv["name"].lower() in names or lv["name"].lower() == "standart":
                self.fail("bad_value", f"kat “{lv['name']}”: kimliği ve adı dolu ve tek olmalı")
            ids.add(lv["id"])
            names.add(lv["name"].lower())
            if "height" in lv and not lv["height"] > 0:
                self.fail("bad_value", f"“{lv['name']}” katının yüksekliği sıfırdan büyük olmalı")
        if "levels" in a and not a["levels"]:
            self.fail("bad_value", "boş kat listesi yazılmaz")
        for key in ("spaceNames", "spaceUsages"):
            if key not in a:
                continue
            values = a[key]
            if type(values) is not list or not 1 <= len(values) <= 256:
                self.fail("bad_value", f"{key}: 1–256 metin olmalı; boş liste yazılmaz")
            seen = set()
            for value in values:
                if type(value) is not str or not value or value.strip() != value or len(value) > 256 or any(unicodedata.category(c) == "Cc" for c in value):
                    self.fail("bad_value", f"{key}: boş/kenarı boşluklu/kontrol karakterli veya uzun değer")
                if value in seen:
                    self.fail("bad_value", f"{key}: yinelenen tam değer")
                seen.add(value)
        if ("activeLevel" in a or "levelView" in a) and not a.get("levels"):
            self.fail("bad_value", "katı olmayan projenin etkin katı ve kat görünümü olmaz")
        if a.get("activeLevel") is not None and a["activeLevel"] not in ids:
            self.fail("bad_value", "etkin kat projede yok")
        if "spaceNumberPrefixes" in a:
            prefixes = a["spaceNumberPrefixes"]
            if type(prefixes) is not dict or not prefixes:
                self.fail("bad_value", "kat önekleri boş olmayan harita olmalı")
            for level, prefix in prefixes.items():
                if level not in ids:
                    self.fail("bad_value", "mahal önekinin katı projede yok")
                if type(prefix) is not str or not prefix or prefix.strip() != prefix or len(prefix) > 253 or any(unicodedata.category(c) == "Cc" for c in prefix):
                    self.fail("bad_value", "geçersiz mahal numara öneki")
        if "auditExceptions" in a:
            self.audit_exceptions_(a["auditExceptions"])
        if "materials" in a:
            mats = a["materials"]
            if not 1 <= len(mats) <= 256:
                self.fail("bad_value", "malzemeler 1–256 olmalı; boş liste yazılmaz")
            mids, mnames = set(), set()
            for m in mats:
                if m["id"] in mids or m["name"].lower() in mnames:
                    self.fail("bad_value", f"“{m['name']}” malzemesinin kimliği ya da adı iki kez var")
                mids.add(m["id"])
                mnames.add(m["name"].lower())
        if "modules" in a:
            self.arch_modules(a["modules"])
        if "options" in a:
            self.arch_options(a["options"])
        if "optionCombos" in a:
            self.option_combos_(a.get("options", []), a["optionCombos"])
        if "openingTypes" in a:
            types = a["openingTypes"]
            if not 1 <= len(types) <= 1000:
                self.fail("bad_value", "kapı ve pencere tipleri 1–1000 olmalı; boş liste yazılmaz")
            ids, names, codes = set(), set(), set()
            for t in types:
                if t["id"] in ids or t["name"].lower() in names:
                    self.fail("bad_value", f"“{t['name']}” tipinin kimliği ya da adı iki kez var")
                if "code" in t and t["code"].lower() in codes:
                    self.fail("bad_value", f"“{t['code']}” doğrama kodu iki tipte var")
                ids.add(t["id"])
                names.add(t["name"].lower())
                if "code" in t:
                    codes.add(t["code"].lower())
        return a

    def option_combos_(self, sets, combos):
        """Combinations of design options (docs/adr/0808 §1): 1–50, ids of lower-case letters, digits and “-” and names
        (trimmed, 1–120 characters) each once; each choice a set of the project and one of its options, a set once."""
        if type(combos) is not list or not 1 <= len(combos) <= 50:
            self.fail("bad_value", "seçenek bileşimleri 1–50 olmalı; boş liste yazılmaz")
        ident = re.compile(r"^[a-z0-9-]{1,64}$")
        ids, names = set(), set()
        for c in combos:
            if type(c) is not dict or set(c) - {"id", "name", "choices"} or "id" not in c or "name" not in c:
                self.fail("bad_value", "bileşim kimlik, ad ve seçimlerden oluşur")
            if type(c["id"]) is not str or not ident.match(c["id"]) or c["id"] in ids:
                self.fail("bad_value", f"“{c['id']}” bileşim kimliği olamaz ya da yineleniyor")
            n = c["name"]
            if type(n) is not str or not n or n != n.strip() or len(n) > 120 or any(unicodedata.category(x) == "Cc" for x in n):
                self.fail("bad_value", "bileşimin adı boş olamaz; en çok 120 karakter")
            if n.lower() in names:
                self.fail("bad_value", f"“{n}” adlı iki bileşim var")
            ids.add(c["id"])
            names.add(n.lower())
            if "choices" in c and (type(c["choices"]) is not list or not c["choices"]):
                self.fail("bad_value", "bileşimin boş seçim listesi yazılmaz")
            seen = set()
            for ch in c.get("choices", []):
                if type(ch) is not dict or set(ch) != {"set", "option"}:
                    self.fail("bad_value", "bileşimin seçimi küme ve seçenektir")
                s = next((x for x in sets if x.get("id") == ch["set"]), None)
                if s is None or not any(o.get("id") == ch["option"] for o in s.get("options", [])):
                    self.fail("bad_value", "bileşimin seçimi projenin kümesi ve seçeneği olmalı")
                if ch["set"] in seen:
                    self.fail("bad_value", "bileşimde bir küme iki kez seçilmiş")
                seen.add(ch["set"])

    def arch_options(self, sets):
        """Design option sets (docs/adr/0788 §6): 1–50 sets, ids of lower-case letters, digits and “-” and names each
        once; each 1–12 options, ids and names once in the set, members lower-case UUID texts, an object in one option
        only (20 000 at most in all); the primary one of the set's options."""
        if type(sets) is not list or not 1 <= len(sets) <= 50:
            self.fail("bad_value", "seçenek kümeleri 1–50 olmalı; boş liste yazılmaz")
        uuid = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
        ident = re.compile(r"^[a-z0-9-]{1,64}$")
        ids, names, uids = set(), set(), set()

        def name_ok(n):
            return type(n) is str and n.strip() and len(n.strip()) <= 120 and not any(unicodedata.category(c) == "Cc" for c in n)

        for s in sets:
            if type(s) is not dict or set(s) != {"id", "name", "primary", "options"}:
                self.fail("bad_value", "seçenek kümesinin alanları geçersiz")
            if type(s["id"]) is not str or not ident.match(s["id"]) or s["id"] in ids:
                self.fail("bad_value", "seçenek kümesinin kimliği geçersiz ya da yineleniyor")
            if not name_ok(s["name"]) or s["name"].strip().lower() in names:
                self.fail("bad_value", "seçenek kümesinin adı boş ya da yineleniyor")
            ids.add(s["id"])
            names.add(s["name"].strip().lower())
            options = s["options"]
            if type(options) is not list or not 1 <= len(options) <= 12:
                self.fail("bad_value", "bir kümede 1–12 seçenek olur")
            oids, onames = set(), set()
            for o in options:
                if type(o) is not dict or not {"id", "name"} <= set(o) or not set(o) <= {"id", "name", "members"}:
                    self.fail("bad_value", "seçeneğin alanları geçersiz")
                if type(o["id"]) is not str or not ident.match(o["id"]) or o["id"] in oids:
                    self.fail("bad_value", "seçeneğin kimliği geçersiz ya da kümede yineleniyor")
                if not name_ok(o["name"]) or o["name"].strip().lower() in onames:
                    self.fail("bad_value", "seçeneğin adı boş ya da kümede yineleniyor")
                oids.add(o["id"])
                onames.add(o["name"].strip().lower())
                members = o.get("members", [])
                if "members" in o and (type(members) is not list or not members):
                    self.fail("bad_value", "seçeneğin boş nesne listesi yazılmaz")
                for m in members:
                    if type(m) is not str or not uuid.match(m) or m in uids:
                        self.fail("bad_value", "seçeneğin nesnesi UUID metni olur ve bir seçenekte geçer")
                    uids.add(m)
            if s["primary"] not in oids:
                self.fail("bad_value", "kümenin birincil seçeneği kümenin seçeneklerinden biri olur")
        if len(uids) > 20_000:
            self.fail("bad_value", "seçeneklerde en çok 20 000 nesne olur")

    def arch_modules(self, modules):
        """Room modules (docs/adr/0775): 1–200, ids of lower-case letters, digits and “-” and names each once, versions
        from 1; a definition's members of the kinds a module takes, keys UUID texts once; instances' ids once, versions
        up to the module's, objects naming keys of the definition and objects of one instance only, exceptions among
        their keys; a removed module has no members and its instances are broken."""
        if type(modules) is not list or not 1 <= len(modules) <= 200:
            self.fail("bad_value", "oda modülleri 1–200 olmalı; boş liste yazılmaz")
        uuid = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
        ident = re.compile(r"^[a-z0-9-]{1,64}$")
        ids, names, uids, instance_runs = set(), set(), set(), set()
        for m in modules:
            if type(m) is not dict or not set(m) <= {"id", "name", "version", "members", "runs", "instances", "removed"}:
                self.fail("bad_value", "oda modülünün alanları geçersiz")
            if type(m.get("id")) is not str or not ident.match(m["id"]) or m["id"] in ids:
                self.fail("bad_value", "oda modülünün kimliği geçersiz ya da yineleniyor")
            name = m.get("name")
            if type(name) is not str or not name.strip() or name.strip().lower() in names:
                self.fail("bad_value", "oda modülünün adı boş ya da yineleniyor")
            ids.add(m["id"])
            names.add(name.strip().lower())
            version = m.get("version")
            if type(version) is not int or version < 1:
                self.fail("bad_value", "oda modülünün sürümü 1 ya da daha büyük olmalı")
            if "removed" in m and m["removed"] is not True:
                self.fail("bad_value", "removed yalnız true olarak yazılır")
            removed = m.get("removed", False)
            members = m.get("members", [])
            runs = m.get("runs", [])
            if "runs" in m:
                # A module's kitchen runs (docs/adr/8050 §5): their recipes about its base.
                if not self.module_scope:
                    self.fail("unknown_field", "oda modülünün mutfak dizisi şema 245'ten beri yazılır")
                if type(runs) is not list or not runs:
                    self.fail("bad_value", "boş mutfak dizisi listesi yazılmaz")
            if removed == bool(members or runs):
                self.fail("bad_value", "kaldırılmamış modülün tanımı dolu, kaldırılmışınki boş olur")
            keys = set()
            for mem in members:
                kind = mem.get("entity", {}).get("kind") if type(mem) is dict and type(mem.get("entity")) is dict else None
                if kind in MODULE_SCOPE_KINDS and not self.module_scope:
                    self.fail("unknown_field", "oda modülünün kolonu, merdiveni, rampası, döşemesi ve mahal ayırıcısı şema 245'ten beri yazılır")
                scope = kind in MODULE_SCOPE_KINDS and (kind != "polyline" or "spaceSeparator" in mem["entity"])
                if (type(mem) is not dict or not {"key", "entity"} <= set(mem) <= {"key", "entity", "storey"}
                        or not uuid.match(str(mem["key"])) or mem["key"] in keys or type(mem["entity"]) is not dict
                        or (kind not in MODULE_KINDS and not scope)):
                    self.fail("bad_value", "modül nesnesi geçersiz")
                if "storey" in mem:
                    # A member on a storey above its instance's base level (docs/adr/0796 §1): 1–15, an object's with a
                    # level of its own only (a wall's, a space's, a fixture's; with schema 245 a column's, a stair's, a
                    # ramp's, a slab's and a room separator's too).
                    if not self.module_storeys:
                        self.fail("unknown_field", "oda modülü nesnesinin katı şema 152'den beri yazılır")
                    st = mem["storey"]
                    if type(st) is not int or not 1 <= st <= 15 or (kind not in ("wall", "space", "insert") and not scope):
                        self.fail("bad_value", "modül nesnesinin katı 1–15 olur ve yalnız kendi katı olan nesnenin olur")
                keys.add(mem["key"])
            run_keys = set()
            for r in runs:
                if (type(r) is not dict or not {"key", "recipe"} <= set(r) <= {"key", "recipe", "storey"}
                        or not uuid.match(str(r["key"])) or r["key"] in keys or r["key"] in run_keys):
                    self.fail("bad_value", "modülün mutfak dizisi geçersiz ya da anahtarı yineleniyor")
                recipe = self.casework_recipe(r["recipe"])
                if not recipe["layerId"] or len(recipe.get("through", [])) > 2:
                    self.fail("bad_value", "modülün mutfak dizisinin katmanı boş ya da ikiden çok köşesi var")
                if "storey" in r and (type(r["storey"]) is not int or not 1 <= r["storey"] <= 15):
                    self.fail("bad_value", "mutfak dizisinin katı 1–15 olur")
                run_keys.add(r["key"])
            seen = set()
            for inst in m.get("instances", []):
                if type(inst) is not dict or not ident.match(str(inst.get("id"))) or inst["id"] in seen:
                    self.fail("bad_value", "modül örneğinin kimliği geçersiz ya da yineleniyor")
                seen.add(inst["id"])
                v = inst.get("version")
                if type(v) is not int or not 1 <= v <= version:
                    self.fail("bad_value", "modül örneğinin sürümü 1 ile modülün sürümü arasında olur")
                if removed != (inst.get("broken") == "sourceGone"):
                    self.fail("bad_value", "kaldırılmış modülün örnekleri kopuk olur, öbürleri olmaz")
                if "unit" in inst:
                    # A flat's instance in its own group of the building program (docs/adr/0779 §4).
                    if not self.module_units:
                        self.fail("unknown_field", "oda modülü örneğinin bölümü şema 145'ten beri yazılır")
                    u = inst["unit"]
                    if type(u) is not str or not u.strip() or len(u) > 64:
                        self.fail("bad_value", "örneğin bölümü boş olamaz; en çok 64 karakter")
                if "storey" in inst:
                    # An instance holding one storey of its module only (docs/adr/0811): 0–15.
                    if not self.instance_storeys:
                        self.fail("unknown_field", "tek katlı modül örneği şema 155'ten beri yazılır")
                    st = inst["storey"]
                    if type(st) is not int or not 0 <= st <= 15:
                        self.fail("bad_value", "örneğin katı 0 ile 15 arasındadır")
                own = set()
                for o in inst.get("members", []):
                    if (type(o) is not dict or set(o) != {"key", "uid"} or o["key"] in own
                            or (not removed and o["key"] not in keys) or not uuid.match(str(o["uid"]))
                            or o["uid"] in uids):
                        self.fail("bad_value", "modül örneğinin nesnesi geçersiz")
                    own.add(o["key"])
                    uids.add(o["uid"])
                if "runs" in inst:
                    # An instance's kitchen runs by their ids (docs/adr/8050 §5).
                    if not self.module_scope:
                        self.fail("unknown_field", "modül örneğinin mutfak dizisi şema 245'ten beri yazılır")
                    if type(inst["runs"]) is not list or not inst["runs"]:
                        self.fail("bad_value", "boş mutfak dizisi listesi yazılmaz")
                for o in inst.get("runs", []):
                    if (type(o) is not dict or set(o) != {"key", "uid"} or o["key"] in own
                            or (not removed and o["key"] not in run_keys) or not uuid.match(str(o["uid"]))
                            or o["uid"] in instance_runs):
                        self.fail("bad_value", "modül örneğinin mutfak dizisi geçersiz")
                    own.add(o["key"])
                    instance_runs.add(o["uid"])
                exc = inst.get("exceptions", [])
                if len(set(exc)) != len(exc) or not set(exc) <= own:
                    self.fail("bad_value", "örnek istisnası örneğin bir anahtarı olur")

    def opening_type(self, v):
        """A door or window type (docs/adr/0772 §1): an id of lower-case letters, digits and “-”, not KentOS's, a name,
        a version from 1, its source, form and values, defaults left out."""
        def unless(default, read):
            def f(x):
                x = read(x)
                if x == default:
                    self.fail("bad_value", f"varsayılan değer ({default!r}) yazılmaz")
                return x
            return f
        t = self.fields({"id": (self.text, True), "name": (self.text, True), "version": (self.uint(32), True),
                         # Schema 220 (docs/adr/8028): its joinery code.
                         **({"code": (self.text, False)} if self.opening_codes else {}),
                         "source": (self.text, False), "form": (self.opening_form, True), "width": (self.float, True),
                         "leaves": (unless(1, self.uint(8)), False),
                         "operation": (unless("swing", self.enum(self.operations())), False),
                         "swing": (self.float, False), "showSwing": (unless(True, self.bool), False),
                         "frame": (self.float, False), "sill": (self.float, False), "head": (self.float, False),
                         "depth": (self.float, False), "build": (self.opening_build, False),
                         # Schema 229 (docs/adr/8038): its frame and leaves and its U value.
                         **({"material": (self.text, False), "uValue": (self.float, False)}
                            if self.opening_specs else {})})(v)
        i = t["id"]
        if not i or len(i) > 64 or i.startswith("kentos-") or any(not (c.isascii() and (c.islower() or c.isdigit()) or c == "-") for c in i):
            self.fail("bad_value", f"“{i}” tip kimliği olamaz")
        if t["version"] < 1:
            self.fail("bad_value", "tipin sürümü 1'den başlar")
        if not t["name"].strip() or t["name"].strip() != t["name"]:
            self.fail("bad_value", "tipin adı boş ya da kenarı boşluklu")
        if "code" in t:
            c = t["code"]
            if not (c and c[0].isalpha() and len(c) <= 16 and all(ch.isalnum() or ch in "-." for ch in c[1:])):
                self.fail("bad_value", f"“{c}” doğrama kodu olamaz")
        if "material" in t:
            m = t["material"]
            if not m.strip() or m.strip() != m or len(m) > 200 or any(unicodedata.category(c) == "Cc" for c in m):
                self.fail("bad_value", "kasa ve kanat tek satır, boş değil, kenarı boşluksuz ve en çok 200 harftir")
        if "uValue" in t and not (math.isfinite(t["uValue"]) and 0 < t["uValue"] <= 10):
            self.fail("bad_value", "U değeri sıfırdan büyük, en çok 10 W/m²K olur")
        w = t["width"]
        if not (math.isfinite(w) and 0 < w <= OPENING_MAX_WIDTH):
            self.fail("bad_value", "tipin kaba boşluğu sıfırdan büyük, en çok 100 m olmalı")
        if "frame" in t and not (0 <= t["frame"] and 2 * t["frame"] < w):
            self.fail("bad_value", "tipin kasası kaba boşluğun yarısından küçük olmalı")
        self.leaf_rules(t, t["form"], "tip")
        return t

    def audit_exceptions_(self, items):
        """Mimari denetim's exceptions (docs/adr/0732 §3): at most 10 000, keys given once and not empty, codes of
        lowercase letters and underscores, at least one object, a digest of sixteen lowercase hexadecimal digits, a note
        of at most 1000 characters without control characters but line breaks; an empty list is not written."""
        if not 1 <= len(items) <= 10000:
            self.fail("bad_value", "denetimin istisnaları 1–10000 olmalı; boş liste yazılmaz")
        keys = set()
        for x in items:
            if not x["key"] or len(x["key"]) > 4096 or x["key"] in keys:
                self.fail("bad_value", "istisnanın anahtarı boş, uzun ya da iki kez var")
            keys.add(x["key"])
            if not x["code"] or any(not (c.islower() and c.isascii() or c == "_") for c in x["code"]):
                self.fail("bad_value", "istisnanın kodu küçük harf ve alt çizgi olmalı")
            if not x["uids"]:
                self.fail("bad_value", "istisnanın nesnesi yok")
            if len(x["digest"]) != 16 or any(c not in "0123456789abcdef" for c in x["digest"]):
                self.fail("bad_value", "istisnanın özeti on altı küçük onaltılık rakam olmalı")
            note = x.get("note")
            if note is not None and (len(note) > 1000 or any(unicodedata.category(c) == "Cc" and c != "\n" for c in note)):
                self.fail("bad_value", "istisnanın notu uzun ya da denetim karakterli")

    def leader_points(self, v):
        pts = self.array(self.point)(v)
        if len(pts) < 2:
            self.fail("bad_value", f"kılavuzun {len(pts)} köşesi var; en az iki olmalı")
        return pts

    def leader_height(self, v):
        x = self.float(v)
        if not x > 0.0:
            self.fail("bad_value", f"kılavuzun yüksekliği {x}; 0'dan büyük olmalı")
        return x

    def note(self, v):
        t = self.text(v)
        if t == "":
            self.fail("bad_value", "kılavuzun notu boş; notsuz kılavuzun not alanı yazılmaz")
        return t

    def scale(self, v):
        x = self.float(v)
        if not x > 0.0:
            self.fail("bad_value", f"blok ölçeği {x}; pozitif olmalı")
        return x

    def attribute_places(self, v):
        """An insert's moved attributes (schema 58, docs/adr/0317 §1): tag → point, not empty."""
        if type(v) is dict and not v:
            self.fail("bad_value", "boş öznitelik yerleri yazılmaz")
        if type(v) is not dict:
            self.fail("wrong_type", "harita olmalı")
        out = {}
        for k, p in v.items():
            self.path.append(k)
            out[k] = self.point(p)
            self.path.pop()
        return out

    def places_rule(self, fields, movable):
        """A place only for a movable attribute of the insert's block (docs/adr/0317 §1)."""
        for tag in fields.get("attributePlaces", {}):
            if tag not in movable:
                self.path.append("attributePlaces")
                self.fail("bad_value", f"“{tag}” özniteliği blokta taşınabilir değil; yeri yazılmaz")

    def y_scale(self, v):
        """An insert's own y factor (schema 57, docs/adr/0315 §3): positive."""
        x = self.float(v)
        if not x > 0.0:
            self.fail("bad_value", f"blok y ölçeği {x}; pozitif olmalı")
        return x

    def mirror(self, v):
        if self.bool(v) is not True:
            self.fail("bad_value", "aynalama false yazılmaz; aynalı olmayan yerleştirmede alan yoktur")
        return True

    def check_blocks(self, blocks):
        """The block rules over the whole list, in their order: each definition's name, id and tags; the inserts in
        the definitions; then the nesting. The first broken one is said at its definition."""
        ids, names = {}, {}
        for i, b in enumerate(blocks):
            self.path.append(str(i))
            if all(c in WHITE_SPACE for c in b["name"]):
                self.path.append("name")
                self.fail("bad_value", "blok adı boş ya da yalnız boşluk olamaz")
            if b["id"] in ids:
                self.path.append("id")
                self.fail("duplicate_block", f"blok kimliği {b['id']} {ids[b['id']] + 1}. tanımda da var")
            ids[b["id"]] = i
            key = name_key(b["name"])
            if key in names:
                self.path.append("name")
                self.fail("duplicate_block", f"“{b['name']}” adı {names[key] + 1}. tanımda da var")
            names[key] = i
            if "dynamic" in b:
                problem = dynamic_problem(b["dynamic"], {e["id"] for e in b["entities"]})
                if problem:
                    self.path.append("dynamic")
                    self.fail("bad_value", problem)
            tags = {}
            for a, attribute in enumerate(b.get("attributes", [])):
                self.path += ["attributes", str(a), "tag"]
                if not attribute["tag"]:
                    self.fail("bad_value", "öznitelik etiketi boş")
                if attribute["tag"] in tags:
                    self.fail("bad_value", f"“{attribute['tag']}” etiketi {tags[attribute['tag']] + 1}. öznitelikte de var")
                tags[attribute["tag"]] = a
                del self.path[-3:]
            self.path.pop()
        for i, b in enumerate(blocks):
            for j, e in enumerate(b["entities"]):
                if e["kind"] == "insert" and e["block"] not in ids:
                    self.path += [str(i), "entities", str(j), "insert", "block"]
                    self.fail("unknown_block", "yerleştirilen blok çizimde tanımlı değil")
                if e["kind"] == "insert":
                    movable = {a["tag"] for a in blocks[ids[e["block"]]].get("attributes", []) if a.get("movable")}
                    self.path += [str(i), "entities", str(j), "insert"]
                    self.values_rule(e, blocks[ids[e["block"]]].get("dynamic"))
                    self.places_rule(e, movable)
                    del self.path[-4:]
        depth = [0] * len(blocks)
        stack = []

        def visit(i):
            stack.append(i)
            deepest = 0
            for e in blocks[i]["entities"]:
                if e["kind"] != "insert":
                    continue
                k = ids[e["block"]]
                if depth[k] == 0:
                    if k in stack:
                        self.path.append(str(k))
                        self.fail("block_cycle", f"“{blocks[k]['name']}” bloğu kendini içeriyor")
                    if len(stack) == MAX_BLOCK_DEPTH:
                        self.path.append(str(stack[0]))
                        self.fail("block_too_deep", f"bloklar {MAX_BLOCK_DEPTH} düzeyden derin iç içe")
                    visit(k)
                if len(stack) + depth[k] > MAX_BLOCK_DEPTH:
                    self.path.append(str(stack[0]))
                    self.fail("block_too_deep", f"bloklar {MAX_BLOCK_DEPTH} düzeyden derin iç içe")
                deepest = max(deepest, depth[k])
            stack.pop()
            depth[i] = deepest + 1

        for i in range(len(blocks)):
            if depth[i] == 0:
                visit(i)
        # No definition opens into more than a million pieces, nested inserts counted through, attributes with them
        # (docs/adr/0316 §4); shallowest first, the first in the list's order over the limit named.
        size = [0] * len(blocks)
        for i in sorted(range(len(blocks)), key=lambda i: (depth[i], i)):
            n = len(blocks[i].get("attributes", []))
            for e in blocks[i]["entities"]:
                n += size[ids[e["block"]]] if e["kind"] == "insert" else 1
            size[i] = n
        for i in range(len(blocks)):
            if size[i] > MAX_BLOCK_PIECES:
                self.path.append(str(i))
                self.fail("block_too_large", f"“{blocks[i]['name']}” bloğu {MAX_BLOCK_PIECES} parçadan çoğuna açılıyor")

    def common(self):
        return {
            **({"uid": (self.uid, True)} if self.inside is None else {}),
            "attrs": (self.attrs, True),
            "color": (self.text, False),
            "label": (self.text, False),
            "symbol": (self.text, False),
            "layerId": (self.text, True),
            **({"lineWeight": (self.line_weight, False)} if self.weights else {}),
            # Labels pinned by hand (schema 36, docs/adr/0212 §2): the drawing's objects only.
            **({"labelPins": (self.label_pins_, False)} if self.labels and self.inside is None else {}),
            # Photos and documents (schema 40, docs/adr/0225 §1): the drawing's objects only.
            **({"attachments": (self.attachments_, False)} if self.attachments and self.inside is None else {}),
            # An object's look (schema 48, docs/adr/0260): the order the drawing's objects', `byLayer` a block's.
            **({"lineType": (self.enum(LINE_TYPES), False), "lineTypeScale": (self.float, False), "transparency": (self.float, False)} if self.look else {}),
            **({"order": (self.order, False)} if self.look and self.inside is None else {}),
            **({"byLayer": (self.array(self.enum(LOOK_PARTS)), False)} if self.look and self.inside is not None else {}),
            # An area's mask (schema 54, docs/adr/0310): `{ frame }`; only an area has it.
            **({"wipeout": (self.fields({"frame": (self.bool, True)}), False)} if self.wipeouts else {}),
            # Its own project line type (schema 56, docs/adr/0313 §1).
            **({"linePattern": (self.text, False)} if self.patterns else {}),
            # A point's own symbol size and turn (the extension `kentos.symbol-places`, ADR 9377).
            **({"symbolPlace": (self.symbol_place_, False)} if self.symbol_places else {}),
            # The object a point's symbol reads (the extension `kentos.symbol-of`, ADR 9378): the drawing's objects only.
            **({"symbolOf": (self.id16, False)} if self.symbol_of and self.inside is None else {}),
            # A hatch's background colour (the extension `kentos.hatch-backgrounds`, ADR 9382).
            **({"background": (self.text, False)} if self.hatch_backgrounds else {}),
            # What it is in the zoning plan (the extension `kentos.plan-parts`, ADR 9255): the drawing's objects only.
            **({"planPart": (self.enum(tuple(PLAN_PARTS)), False)} if self.plan_parts and self.inside is None else {}),
        }

    def symbol_place_(self, v):
        """A point's own symbol size and turn (ADR 9377): its size above 0, at most 1000 paper mm or 100000 m, its unit
        `paper` or `world`, its angle (degrees, written only when not 0) a finite float64."""
        place = self.fields({"size": (self.float, True), "unit": (self.enum(("paper", "world")), True),
                             "angle": (self.float, False)})(v)
        most = MAX_SYMBOL_PAPER_MM if place["unit"] == "paper" else MAX_SYMBOL_WORLD_M
        if not (math.isfinite(place["size"]) and 0 < place["size"] <= most):
            self.fail("bad_value", f"sembolün boyu {place['size']}; 0'dan büyük, en çok {most} olmalı")
        if "angle" in place and not math.isfinite(place["angle"]):
            self.fail("bad_value", "sembolün dönüşü sonlu bir sayı olmalı")
        if place.get("angle") == 0:
            self.fail("bad_value", "sembolün dönüşü 0 ise yazılmaz")
        return place

    def order(self, v):
        """An object's drawing order (schema 48): a 32-bit whole number."""
        if type(v) is not int:
            self.fail("wrong_type", "tam sayı olmalı")
        if not -(2**31) <= v < 2**31:
            self.fail("bad_value", f"çizim sırası {v} aralık dışında")
        return v

    def look_rules(self, obj):
        """An object's look (schema 48, docs/adr/0260 §1–§3): a scale above 0 and at most 1000, a transparency from 0
        to 0.9; the by-layer parts in order, once, none with a value of its own."""
        s = obj.get("lineTypeScale")
        if s is not None and not 0 < s <= 1000:
            self.fail("bad_value", f"çizgi tipi ölçeği {s}; 0'dan büyük, en çok 1000 olmalı")
        t = obj.get("transparency")
        if t is not None and not 0 <= t <= 0.9:
            self.fail("bad_value", f"saydamlık {t}; 0 ile 0,9 arası olmalı")
        parts = obj.get("byLayer", [])
        if "byLayer" in obj and not parts:
            self.fail("bad_value", "boş katmana göre listesi yazılmaz")
        idx = [LOOK_PARTS.index(p) for p in parts]
        if idx != sorted(set(idx)):
            self.fail("bad_value", "katmana göre parçalar sırayla ve birer kez yazılır")
        if any(p in obj for p in parts):
            self.fail("bad_value", "kendi değeri olan parça katmana göre olamaz")

    def line_weight(self, v):
        w = self.float(v)
        if not 0.0 <= w <= MAX_LINE_WEIGHT:
            self.fail("bad_value", f"çizgi kalınlığı {w} mm; 0 ile {MAX_LINE_WEIGHT:g} arasında olmalı")
        return w

    def elevation(self, v):
        """A vertex's elevation: a float, or `null` for a vertex without one (§6.6)."""
        return None if v is None else self.float(v)

    def same_length(self, obj):
        """One elevation per vertex (§6.6): `zs` as long as `pts`. Keys come in encoded order, `zs` before `pts`, so this is checked once the map is read."""
        if "zs" in obj and len(obj["zs"]) != len(obj["pts"]):
            self.path.append("zs")
            self.fail("bad_value", f"{len(obj['zs'])} kot var ama {len(obj['pts'])} köşe var; her köşenin bir kotu olmalı (kotsuz köşe için null)")
        # One measure per vertex (schema 39, §6.6), alike.
        if "ms" in obj and len(obj["ms"]) != len(obj["pts"]):
            self.path.append("ms")
            self.fail("bad_value", f"{len(obj['ms'])} ölçü var ama {len(obj['pts'])} köşe var; her köşenin bir ölçüsü olmalı (ölçüsüz köşe için null)")

    def space_separator_role(self, value):
        if type(value) is not dict:
            self.fail("bad_value", "mahal ayırıcı rolü harita olmalı")
        return self.arch_info(value)

    def space_separator_rules(self, obj):
        """Independent schema 111 role constraints; ordinary paths are unchanged."""
        pts=obj["pts"]
        if not 2 <= len(pts) <= 10_000 or any(a==b for a,b in zip(pts,pts[1:])) or (obj.get("closed") and pts[0]==pts[-1]):
            self.fail("bad_value", "mahal ayırıcının köşeleri/kenarları geçersiz")
        if any(k in obj for k in ("holes","parts","widths","zs","ms")):
            self.fail("bad_value", "mahal ayırıcı tek parçalı, düzlemsel ve genişliksiz olmalı")
        if "bulges" in obj and len(obj["bulges"])!=len(pts):
            self.fail("bad_value", "mahal ayırıcı büküm sayısı köşe sayısıyla eşleşmeli")

    def width_pair(self, v):
        """A polyline edge's start and end width (schema 46, docs/adr/0258 §2): two numbers."""
        if type(v) is not list:
            self.fail("wrong_type", "genişlik [başlangıç, bitiş] dizisi olmalı")
        if len(v) != 2:
            self.fail("bad_value", f"genişlik 2 sayı olmalı (başlangıç, bitiş), {len(v)} var")
        return [self.at(0, self.float, v[0]), self.at(1, self.float, v[1])]

    def degree(self, v):
        """A NURBS curve's degree (schema 47): a whole number from 1 to 11."""
        if type(v) is not int:
            self.fail("wrong_type", "tam sayı olmalı")
        if not 1 <= v <= NURBS_MAX_DEGREE:
            self.fail("bad_value", f"derece {v}; 1 ile {NURBS_MAX_DEGREE} arasında olmalı")
        return v

    def tangents(self, v):
        """A NURBS curve's fit points' end tangents (schema 47): two entries, each a point or `null`."""
        if type(v) is not list:
            self.fail("wrong_type", "teğetler [başlangıç, bitiş] dizisi olmalı")
        if len(v) != 2:
            self.fail("bad_value", f"teğetler 2 öğe olmalı, {len(v)} var")
        return [None if t is None else self.at(i, self.point, t) for i, t in enumerate(v)]

    def nurbs_rules(self, obj):
        """A NURBS curve's numbers make a curve (schema 47, docs/adr/0259 §1): at least degree + 1 control points, as
        many knots as control points + degree + 1, never decreasing, a span that is not empty, an inner knot at most
        degree times, one positive weight per control point, a fit tolerance not below 0."""
        p, n, knots = obj["degree"], len(obj["ctrl"]), obj["knots"]
        if not p + 1 <= n <= NURBS_MAX_POINTS:
            self.fail("bad_value", f"{p}. dereceden eğrinin {n} denetim noktası var; en az {p + 1}, en çok {NURBS_MAX_POINTS}")
        if len(knots) != n + p + 1:
            self.fail("bad_value", f"{len(knots)} düğüm var; denetim noktası + derece + 1 = {n + p + 1} olmalı")
        if any(b < a for a, b in zip(knots, knots[1:])):
            self.fail("bad_value", "düğümler azalmamalı")
        if not knots[n] > knots[p]:
            self.fail("bad_value", "eğrinin aralığı boş")
        run, inner = 1, knots[1:-1]
        for a, b in zip(inner, inner[1:]):
            run = run + 1 if a == b else 1
            if run > p:
                self.fail("bad_value", f"iç düğüm {run} kez yinelenmiş; en çok derece ({p}) kez")
        if "weights" in obj:
            w = obj["weights"]
            if len(w) != n:
                self.fail("bad_value", f"{len(w)} ağırlık var ama {n} denetim noktası var")
            if any(not x > 0 for x in w):
                self.fail("bad_value", "ağırlıklar sıfırdan büyük olmalı")
        if obj.get("fitTolerance", 0.0) < 0:
            self.fail("bad_value", "geçiş toleransı sıfır ya da büyük olmalı")

    def curve_zs_rules(self, kind, obj):
        """A spline's and a NURBS curve's Zs (`kentos.xyz`, ADR 9407 decision 18): one per point of their list, a point
        without one `null`; the fit points' only with the fit points."""
        for pts, zs in CURVE_ZS[kind]:
            if zs not in obj:
                continue
            if pts not in obj:
                self.path.append(zs)
                self.fail("bad_value", f"{zs} yalnız {pts} ile yazılır; eğrinin {pts} noktası yok")
            if len(obj[zs]) != len(obj[pts]):
                self.path.append(zs)
                self.fail("bad_value", f"{len(obj[zs])} kot var ama {len(obj[pts])} nokta var; her noktanın bir kotu olmalı (kotsuz nokta için null)")

    def polyline_extras_rules(self, obj):
        """A closed and a wide polyline (schema 46, docs/adr/0258): of one part; a closed one of two vertices or more;
        widths one pair for each vertex, not below 0, the last pair 0 on an open line and not all 0."""
        closed = obj.get("closed", False)
        widths = obj.get("widths")
        if (closed or widths is not None) and "parts" in obj:
            self.path.append("parts")
            self.fail("bad_value", "kapalı ya da genişlikli çoklu çizgi tek parçalıdır")
        n = len(obj["pts"])
        if closed and n < 2:
            self.path.append("closed")
            self.fail("bad_value", f"kapalı çoklu çizginin {n} köşesi var; en az iki olmalı")
        if widths is None:
            return
        self.path.append("widths")
        if len(widths) != n:
            self.fail("bad_value", f"{len(widths)} genişlik var ama {n} köşe var; her köşeden çıkan kenara bir genişlik çifti")
        for i, (a, b) in enumerate(widths):
            if not (a >= 0 and b >= 0):
                self.path.append(str(i))
                self.fail("bad_value", "genişlik sıfır ya da büyük olmalı")
        if not closed and widths[-1] != [0.0, 0.0]:
            self.path.append(str(n - 1))
            self.fail("bad_value", "açık çoklu çizginin son köşesinden kenar çıkmaz; son genişlik [0, 0] olmalı")
        if all(a == 0 and b == 0 for a, b in widths):
            self.fail("bad_value", "bütün genişlikler sıfır; genişliksiz çizginin alanı yazılmaz")
        self.path.pop()

    def ring(self, v):
        table = {"pts": (self.array(self.point), True), "bulges": (self.array(self.float), False)}
        if self.elevations:
            table["zs"] = (self.array(self.elevation), False)
        ring = self.fields(table)(v)
        self.same_length(ring)
        return ring

    def line_part(self, v):
        """A part of a multi-part polyline past its first (schema 17, §6.6): two vertices or more, its arcs and
        elevations; no holes."""
        table = {"pts": (self.array(self.point), True), "bulges": (self.array(self.float), False)}
        if self.elevations:
            table["zs"] = (self.array(self.elevation), False)
        # A polyline's part's measures from schema 39 on (docs/adr/0224).
        if self.measures:
            table["ms"] = (self.array(self.elevation), False)
        part = self.fields(table)(v)
        if len(part["pts"]) < 2:
            self.path.append("pts")
            self.fail("bad_value", f"çoklu çizginin parçasının {len(part['pts'])} köşesi var; en az iki olmalı")
        self.same_length(part)
        return part

    def point_part(self, v):
        """A point of a multi-point object past its first (schema 17, §6.6): its place and elevation."""
        return self.fields({"p": (self.point, True), "z": (self.float, False)})(v)

    def part(self, v):
        """A part of a multi-part area past its first (§6.6): its ring, arcs, holes and elevations, as the area's own."""
        table = {"pts": (self.array(self.point), True), "bulges": (self.array(self.float), False), "holes": (self.array(self.ring), False)}
        if self.elevations:
            table["zs"] = (self.array(self.elevation), False)
        part = self.fields(table)(v)
        self.same_length(part)
        return part


def _path(s, holes):
    table = {"pts": (s.array(s.point), True), "bulges": (s.array(s.float), False)}
    if holes:
        table["holes"] = (s.array(s.ring), False)
        # An area has parts from schema 5 on.
        if s.parts:
            table["parts"] = (s.array(s.part), False)
    elif s.line_parts:
        # A polyline from schema 17 on (docs/adr/0174).
        table["parts"] = (s.array(s.line_part), False)
    if s.elevations:
        table["zs"] = (s.array(s.elevation), False)
    # A polyline's measures from schema 39 on (docs/adr/0224): a route's; an area has none.
    if s.measures and not holes:
        table["ms"] = (s.array(s.elevation), False)
    # A polyline's `closed` and `widths` from schema 46 on (docs/adr/0258): a line's; an area has neither.
    if s.space_separators and not holes:
        table["spaceSeparator"] = (s.space_separator_role, False)
    if s.polyline_extras and not holes:
        table["closed"] = (s.only_true, False)
        table["widths"] = (s.array(s.width_pair), False)
    return table


# The extension `kentos.xyz` (ADR 9407 decision 18): the kinds whose plane has a Z, `z`, and the curves whose lists of
# points have Zs beside them.
PLANE_Z_KINDS = ("circle", "arc", "ellipse", "text", "hatch", "insert", "leader", "table", "image")
CURVE_ZS = {"spline": (("pts", "zs"),), "nurbs": (("ctrl", "zs"), ("fit", "fitZs"))}


def xyz_fields(s, kind):
    if kind in PLANE_Z_KINDS:
        return {"z": (s.float, False)}
    return {zs: (s.array(s.elevation), False) for _, zs in CURVE_ZS.get(kind, ())}


ENTITY_KINDS = {
    "point": lambda s: {"p": (s.point, True), "z": (s.float, False), **({"parts": (s.array(s.point_part), False)} if s.line_parts else {})},
    # A line's end without an elevation has no key: `null` is not written there (§5.2).
    "line": lambda s: {
        "a": (s.point, True),
        "b": (s.point, True),
        **({"za": (s.float, False), "zb": (s.float, False)} if s.elevations else {}),
        # Its ends' measures from schema 39 on (docs/adr/0224), as its elevations.
        **({"ma": (s.float, False), "mb": (s.float, False)} if s.measures else {}),
    },
    "polyline": lambda s: _path(s, holes=False),
    "polygon": lambda s: _path(s, holes=True),
    "circle": lambda s: {"c": (s.point, True), "r": (s.float, True)},
    "arc": lambda s: {"c": (s.point, True), "r": (s.float, True), "a0": (s.float, True), "a1": (s.float, True)},
    "ellipse": lambda s: {"c": (s.point, True), "major": (s.point, True), "ratio": (s.float, True), "t0": (s.float, True), "t1": (s.float, True)},
    "spline": lambda s: {"pts": (s.array(s.point), True), "closed": (s.bool, True)},
    # Schema 47 (docs/adr/0259): a NURBS curve; `closed` and `periodic` only when true.
    "nurbs": lambda s: {
        "degree": (s.degree, True),
        "ctrl": (s.array(s.point), True),
        "knots": (s.array(s.float), True),
        "weights": (s.array(s.float), False),
        "closed": (s.only_true, False),
        "periodic": (s.only_true, False),
        "fit": (s.array(s.point), False),
        "tangents": (s.tangents, False),
        "fitTolerance": (s.float, False),
    },
    "xline": lambda s: {"p": (s.point, True), "dir": (s.point, True)},
    "ray": lambda s: {"p": (s.point, True), "dir": (s.point, True)},
    "text": lambda s: {
        "p": (s.point, True),
        "text": (s.text, True),
        "height": (s.float, True),
        "rotation": (s.float, True),
        **(text_extras(s, mask=True) if s.texts else {}),
        # Schema 18 (docs/adr/0175 §4): the object whose label it writes and the scale, only where objects have ids.
        **({"labelOf": (s.id16, False), "labelScale": (s.label_scale, False)} if s.linked_texts and s.inside is None else {}),
        # Schema 20 (docs/adr/0182 §1): a multi-line text's box, line spacing and letter formats.
        **({"boxWidth": (s.box_width, False), "lineSpacing": (s.line_spacing, False), "runs": (s.runs, False)} if s.paragraphs else {}),
        # Schema 21 (docs/adr/0183 §2): its style, typeface, bold, italic and slant.
        **(
            {
                "textStyle": (s.style_id, False),
                "font": (s.enum(DRAWING_FONTS), False),
                "bold": (s.face_flag, False),
                "italic": (s.face_flag, False),
                "oblique": (s.oblique, False),
            }
            if s.styles
            else {}
        ),
        # Schema 25 (docs/adr/0196 §1): the curve its letters stand on.
        **({"path": (s.text_path, False)} if s.text_paths else {}),
        # Schema 63 (docs/adr/0322 §5): the fields set apart from its style.
        **({"overrides": (s.overrides_of(TEXT_OVERRIDES), False)} if s.overrides else {}),
        # Schema 64 (docs/adr/0323): its scales.
        **({"annotative": (s.annotative_of("text"), False)} if s.annotative else {}),
        **({"layout": (s.layout_of, False)} if s.paragraph_layout else {}),
        **({"fields": (s.text_fields_of, False)} if s.text_fields else {}),
    },
    # Schema 9 (docs/adr/0147): five more kinds, `mask` only when true, a slope's two elevations.
    "dimension": lambda s: {
        "a": (s.point, True),
        "b": (s.point, True),
        "c": (s.point, False),
        "text": (s.text, False),
        "angle": (s.float, False),
        "style": (s.enum(DIMENSION_STYLES if s.dim_marks else DIMENSION_STYLES[:10] if s.dimensions else DIMENSION_STYLES[:5]), False),
        "height": (s.float, True),
        "offset": (s.float, True),
        **({"mask": (s.dimension_mask, False), "za": (s.float, False), "zb": (s.float, False)} if s.dimensions else {}),
        # Schema 21 (docs/adr/0183 §3): its style, arrowheads, sizes, value's place and writing, typeface.
        **(
            {
                "dimStyle": (s.style_id, False),
                "arrow": (s.enum(DIMENSION_ARROWS), False),
                "arrowSize": (s.size(True), False),
                "extOffset": (s.size(False), False),
                "extBeyond": (s.size(False), False),
                "textGap": (s.size(False), False),
                "textPlace": (s.enum(("centre",)), False),
                "decimals": (s.decimals, False),
                "unit": (s.enum(("mm", "cm", "m")), False),
                "prefix": (s.affix("prefix"), False),
                "suffix": (s.affix("suffix"), False),
                "font": (s.enum(DRAWING_FONTS), False),
            }
            if s.styles
            else {}
        ),
        # Schema 30 (docs/adr/0205 §6): its lines.
        **(
            {
                "dimLineColor": (s.dimension_colour("dimLineColor"), False),
                "dimLineWeight": (s.dimension_weight("dimLineWeight"), False),
                "dimLineType": (s.enum(LINE_TYPES), False),
                "extColor": (s.dimension_colour("extColor"), False),
                "extWeight": (s.dimension_weight("extWeight"), False),
                "extLineType": (s.enum(LINE_TYPES), False),
                "textColor": (s.dimension_colour("textColor"), False),
            }
            if s.annotation
            else {}
        ),
        # Schema 43 (docs/adr/0249 §4): what its points follow, only in the drawing (a block definition's objects have
        # no persistent ids to name).
        **({"refs": (s.dimension_refs, False)} if s.dim_refs and s.inside is None else {}),
        # Schema 61 (docs/adr/0321): its options, its moved value and its breaks.
        **({"options": (s.dimension_options, False), "textShift": (s.text_shift, False), "breaks": (s.dimension_breaks, False)}
           if s.dim_options else {}),
        # Schema 63 (docs/adr/0322 §5): the fields set apart from its style.
        **({"overrides": (s.overrides_of(DIMENSION_OVERRIDES), False)} if s.overrides else {}),
        # Schema 64 (docs/adr/0323): its scales.
        **({"annotative": (s.annotative_of("dimension"), False)} if s.annotative else {}),
        # Schema 121 (docs/adr/0721 §2): a Kot's level.
        **({"level": (s.dimension_level, False)} if s.dim_levels else {}),
    },
    # Schema 23 (docs/adr/0186): a pattern's name, scale and families, a gradient; the objects it follows, only in the
    # drawing (a block definition's objects have no persistent ids to name).
    "hatch": lambda s: {
        "ring": (s.array(s.point), True),
        "holes": (s.array(s.array(s.point)), False),
        "pattern": (s.hatch_pattern, True),
        **({"assoc": (s.hatch_assoc, False)} if s.hatches and s.inside is None else {}),
        # Schema 69 (docs/adr/0328 §1): its exact boundary.
        **({"boundary": (s.hatch_boundary, False)} if s.hatch_boundaries else {}),
        # Schema 71 (docs/adr/0331 §3): its scales; a pattern with lines only.
        **({"annotative": (s.annotative_of("hatch"), False)} if s.hatch_extras else {}),
    },
    # Schema 6 (docs/adr/0144): `mirror` only when true.
    "insert": lambda s: {"block": (s.id16, True), "p": (s.point, True), "scale": (s.scale, True), "rotation": (s.float, True), "mirror": (s.mirror, False),
                         **({"yScale": (s.y_scale, False)} if s.block_extras else {}),
                         **({"attributePlaces": (s.attribute_places, False)} if s.block_cards else {}),
                         **({"parameters": (s.param_values, False)} if s.dynamic_blocks else {}),
                         **({"clipping": (s.insert_clipping, False)} if s.clipping else {}),
                         # Schema 131 (docs/adr/0733 §1): its level and phase, no field when none.
                         **({"arch": (lambda x: s.not_empty_arch(x), False)} if s.fixtures else {}),
                         # The extension `kentos.annotative-inserts` (ADR 9385): its scales, a text's point and turn apart.
                         **({"annotative": (s.annotative_of("insert"), False)} if s.annotative_inserts else {})},
    # Schema 22 (docs/adr/0184): rows and columns of one-line cells, merged ranges, alignments, a heading row only when
    # true, lines by name (all: no field), a frame's width, a text's face, a source; only in the drawing.
    "table": lambda s: {
        "p": (s.point, True),
        "rotation": (s.float, True),
        "height": (s.float, True),
        "rows": (s.array(s.float), True),
        "columns": (s.array(s.float), True),
        "cells": (s.array(s.array(s.text)), True),
        "merges": (s.merges, False),
        "aligns": (s.array(s.enum(TABLE_ALIGNS)), False),
        "header": (s.table_header, False),
        "grid": (s.enum(TABLE_GRIDS), False),
        "frame": (s.float, False),
        "textStyle": (s.style_id, False),
        "font": (s.enum(DRAWING_FONTS), False),
        "bold": (s.face_flag, False),
        "italic": (s.face_flag, False),
        "oblique": (s.oblique, False),
        "source": (s.table_source, False),
        # Schema 68 (docs/adr/0327): the cells' styles, formulas and fields, a linked file's data, a block schedule.
        **({"styles": (s.cell_styles, False), "formulas": (s.cell_formulas, False), "fields": (s.cell_fields, False),
            "link": (s.table_link, False), "schedule": (s.table_schedule, False)} if s.table_cells else {}),
        # Schema 182 (docs/adr/1030 §7): its parts.
        **({"breaks": (s.table_breaks, False)} if s.extraction else {}),
        # Schema 185 (docs/adr/1126 §3): the table style it follows, by id.
        **({"tableStyle": (s.style_id, False)} if s.table_style_defs else {}),
    },
    # Schema 24 (docs/adr/0192): a picture's frame, its one source, its clip and opacity; `mirror` only when true; only in
    # the drawing.
    "image": lambda s: {
        "p": (s.point, True),
        "width": (s.float, True),
        "height": (s.float, True),
        "rotation": (s.float, True),
        "mirror": (s.mirror, False),
        "asset": (s.text, False),
        "file": (s.text, False),
        "clip": (s.array(s.point), False),
        "opacity": (s.float, False),
    },
    # Schema 29 (docs/adr/0204 §2): a raster's affine, size, bands and samples, its one source, its file's system, its
    # look and opacity; only in the drawing.
    "raster": lambda s: {
        "affine": (s.raster_affine, True),
        "width": (s.raster_side(MAX_RASTER_SIDE), True),
        "height": (s.raster_side(MAX_RASTER_SIDE), True),
        "bands": (s.raster_side(MAX_RASTER_BANDS), True),
        "sample": (s.enum(RASTER_SAMPLES), True),
        "asset": (s.text, False),
        "file": (s.text, False),
        # Schema 31 (docs/adr/0207 §1): an address read by ranges.
        **({"url": (s.text, False)} if s.point_clouds else {}),
        "srid": (s.uint(32), True),
        "style": (s.raster_style, True),
        "opacity": (s.float, False),
        # Schema 38 (docs/adr/0243 §6): a NetCDF variable and its slice.
        **({"dataset": (s.raster_dataset, False)} if s.multidim else {}),
        # Schema 88 (docs/adr/0518 §1): how it was georeferenced.
        **({"georef": (s.raster_georef, False)} if s.georef else {}),
        # Schema 103 (docs/adr/0627 §3): the GeoPackage tile table it shows from its file.
        **({"tiles": (s.raster_tiles, False)} if s.tile_tables else {}),
    },
    # Schema 31 (docs/adr/0207 §3): a point cloud's files, their bounds and points together, the files' system, its
    # look and opacity; only in the drawing.
    "pointcloud": lambda s: {
        "sources": (s.array(s.cloud_source), True),
        "bounds": (s.bounds6, True),
        "count": (s.uint(64), True),
        "srid": (s.uint(32), True),
        "style": (s.cloud_style, True),
        "opacity": (s.float, False),
    },
    # Schema 60 (docs/adr/0410 §2): a record without a geometry, no fields of its own.
    "record": lambda s: {},
    # Schema 75 (docs/adr/0339 §4): a wall; `closed` only when true, `caps` only when open.
    "wall": lambda s: {
        "pts": (s.array(s.point), True),
        "bulges": (s.array(s.float), False),
        "closed": (s.only_true, False),
        "width": (s.float, True),
        "justify": (s.enum(("left", "center", "right")), True),
        "offset": (s.float, False),
        "style": (s.text, False),
        "components": (s.array(s.wall_component), False),
        "caps": (s.wall_caps, False),
        "fill": (s.wall_colour("duvarın dolgu rengi"), False),
        "height": (s.float, False),
        "arch": (s.arch_info, False),
        # Schema 76 (docs/adr/0340 §1): its joins, its cleanup only when off.
        **({"joins": (s.wall_joins_, False), "cleanup": (s.only_false, False)} if s.wall_joins else {}),
        # Architecture data 3 (docs/adr/8070 §7): a curtain wall's grid.
        **({"curtain": (s.curtain_grid, False)} if s.arch_version >= ARCH_WITH_CURTAINS else {}),
    },
    # Schema 79 (docs/adr/0343 §1): a grid, a column, a stair, a ramp; its fields as one map under its kind's name.
    "grid": lambda s: {"grid": (s.arch_element("grid"), True)},
    "column": lambda s: {"column": (s.arch_element("column"), True)},
    "stair": lambda s: {"stair": (s.arch_element("stair"), True)},
    "ramp": lambda s: {"ramp": (s.arch_element("ramp"), True)},
    # Schema 80 (docs/adr/0344 §1): a tag; its fields as one map.
    "tag": lambda s: {"tag": (s.tag_fields, True)},
    # Schema 81 (docs/adr/0345 §1): a view mark; its fields as one map.
    "viewmark": lambda s: {"viewmark": (s.viewmark_fields, True)},
    "slab": lambda s: {"slab": (s.slab_fields, True)},
    # Schema 234 (docs/adr/8041 §1): a beam; its fields as one map.
    "beam": lambda s: {"beam": (s.beam_fields, True)},
    # Schema 237 (docs/adr/8044 §1): a roof; its fields as one map.
    "roof": lambda s: {"roof": (s.roof_fields, True)},
    # Schema 242 (docs/adr/8045 §3): a free-standing railing; its fields as one map.
    "railing": lambda s: {"railing": (s.railing_fields, True)},
    # Architecture data 45 (docs/adr/8178): a mass; its fields as one map.
    "mass": lambda s: {"mass": (s.mass_fields, True)},
    # Schema 78 (docs/adr/0342 §1): a space; its parts and the rest of its fields.
    "space": lambda s: {
        "parts": (s.array(s.space_part), True),
        "space": (s.space_fields, True),
    },
    # Schema 77 (docs/adr/0341 §1): an opening; its jambs written from its wall.
    "opening": lambda s: {
        "host": (s.text, True),
        "at": (s.float, True),
        "width": (s.float, True),
        "place": (s.array(s.point), True),
        "opening": (s.opening_fields, True),
    },
    # Schema 8 (docs/adr/0146): two vertices or more, a positive height, a note that is not empty, `mask` only when true.
    # Schema 30 (docs/adr/0205 §7): the common arrowheads, the arrowhead's size times the note's height.
    "leader": lambda s: {
        "pts": (s.leader_points, True),
        "text": (s.note, False),
        "height": (s.leader_height, True),
        "rotation": (s.float, True),
        "arrow": (s.enum(LEADER_ARROWS_30 if s.annotation else LEADER_ARROWS), False),
        "mask": (s.mask, False),
        **({"arrowSize": (s.leader_arrow_size, False)} if s.annotation else {}),
        # Schema 64 (docs/adr/0323): its scales.
        **({"annotative": (s.annotative_of("leader"), False)} if s.annotative else {}),
        # Schema 67 (docs/adr/0326): its arms, tip, content blocks and style.
        **({"arms": (s.leader_arms, False), "tip": (s.json_subref, False), "blocks": (s.leader_blocks, False),
            "leaderStyle": (s.text, False)} if s.multileader else {}),
    },
}


def text_extras(s, mask):
    """Schema 7's fields of a text (`mask` too) or an attribute definition (docs/adr/0145)."""
    table = {"align": (s.enum(TEXT_ALIGNS), False), "widthFactor": (s.width_factor, False)}
    if mask:
        table["mask"] = (s.mask, False)
    return table


def attribute_options_problem(a):
    """What is wrong with an attribute definition's options (kentos_contracts::blocks::options_problem), or None."""
    constant = a.get("constant", False)
    if constant and (a.get("verify") or a.get("preset")):
        return "sabit öznitelik sorulmaz; doğrula ve ön ayarlı seçilemez"
    if constant and a.get("movable"):
        return "sabit özniteliğin yeri yerleştirmede değişmez; taşınabilir seçilemez"
    if constant and "field" in a:
        return "sabit öznitelik alan olamaz"
    if "boxWidth" in a and not a.get("multiline"):
        return "kutu genişliği yalnız çok satırlı öznitelikte olur"
    if "field" in a and not a["field"].strip():
        return "alan boş olamaz"
    return None


def name_key(name):
    """A block's name as names are compared: each character lowercased, Turkish I (I → ı, İ → i)."""
    return "".join("ı" if c == "I" else "i" if c == "İ" else c.lower() for c in name)


def uuid_text(raw):
    h = raw.hex()
    return f"{h[0:8]}-{h[8:12]}-{h[12:16]}-{h[16:20]}-{h[20:32]}"


def read(data):
    """Reads a whole file: (header, document in the contract's JSON form); raises KcadError."""
    header, payload = read_header(data)
    return header, _Schema(header["extensions"]).root(decode_payload(payload))


# ── Command line ────────────────────────────────────────────────────────


def _summary(header, doc):
    kinds = Counter(e["kind"] for e in doc["entities"])
    versions = Counter(int(u[14], 16) for u in doc["uids"])
    layers = []

    def walk(nodes):
        for n in nodes:
            layers.append(n)
            walk(n["children"])

    walk(doc["layers"])
    lines = [
        f"KCAD {header['major']}.{header['minor']} (en az okuyucu {header['minReader']}), kodlama {header['encoding']} (CBOR profili 1), sıkıştırma yok",
        f"Yük: {header['payloadLength']} bayt, SHA-256 doğru ({header['sha256'][:16]}…)",
        f"Belge: {doc['format']} sürüm {doc['version']}",
        f"Ad: {doc['name']}",
        f"Koordinat sistemi: EPSG:{doc['settings']['srid']}, ölçek 1:{doc['settings']['plotScale']:g}",
        f"Katmanlar: {sum(1 for n in layers if n['type'] == 'layer')} katman, {sum(1 for n in layers if n['type'] == 'group')} grup; etkin: {doc['activeLayer']}",
        f"Nesneler: {len(doc['entities'])}" + (" — " + ", ".join(f"{k} {n}" for k, n in sorted(kinds.items())) if kinds else ""),
        f"Kalıcı kimlikler: {len(doc['uids'])}, benzersiz" + (" (" + ", ".join(f"v{v}: {n}" for v, n in sorted(versions.items())) + ")" if versions else ""),
        f"Proje kimliği: {doc.get('projectId', 'yok')}",
    ]
    source = doc.get("migratedFrom")
    lines.append(f"Göç kaynağı: {source['format']} sürüm {source['version']}, sha256 {source['sourceSha256']}" if source else "Göç kaynağı: yok")
    lines.append(f"Proje stilleri: {len(doc['styles']['items'])} öğe, {len(doc['styles']['categories'])} kategori")
    return "\n".join(lines)


def _json_default(v):
    raise TypeError(f"JSON'a yazılamıyor: {type(v).__name__}")


def main(argv):
    usage = "Kullanım: kcad.py inspect DOSYA | validate DOSYA… | dump DOSYA | sniff DOSYA…"
    if len(argv) < 2 or argv[0] not in ("inspect", "validate", "dump", "sniff"):
        print(usage, file=sys.stderr)
        return 2
    command, files = argv[0], argv[1:]
    if command in ("inspect", "dump") and len(files) != 1:
        print(usage, file=sys.stderr)
        return 2
    status = 0
    for name in files:
        try:
            with open(name, "rb") as f:
                data = f.read()
        except OSError as e:
            print(f"{name}: okunamadı ({e.strerror})", file=sys.stderr)
            status = 1
            continue
        if command == "sniff":
            print(f"{name}: {sniff(data)}")
            continue
        try:
            header, doc = read(data)
        except KcadError as e:
            print(f"{name}: {e.code}: {e.message}", file=sys.stderr if command != "validate" else sys.stdout)
            status = 1
            continue
        if command == "validate":
            print(f"{name}: geçerli ({len(doc['entities'])} nesne)")
        elif command == "inspect":
            print(_summary(header, doc))
        else:
            json.dump(doc, sys.stdout, ensure_ascii=False, indent=2, default=_json_default)
            print()
    return status




# Dynamic blocks (docs/adr/0318): the definition's rules and a value's, written from the ADR.

MAX_DYNAMIC_ITEMS = 256


def _dist(a, b):
    return math.hypot(b["x"] - a["x"], b["y"] - a["y"])


def _slack(x):
    return 1e-9 * max(abs(x), 1.0)


def number_problem(rule, v):
    """Why a number does not meet a rule: within min and max, on steps from min (or 0), one of the list."""
    if not math.isfinite(v):
        return "sonlu değil"
    if "min" in rule and v < rule["min"] - _slack(rule["min"]):
        return "en küçükten küçük"
    if "max" in rule and v > rule["max"] + _slack(rule["max"]):
        return "en büyükten büyük"
    if "step" in rule:
        k = (v - rule.get("min", 0.0)) / rule["step"]
        if abs(k - round(k)) * rule["step"] > _slack(v):
            return "adımda değil"
    if rule.get("list") and not any(abs(x - v) <= _slack(v) for x in rule["list"]):
        return "listede değil"
    return None


def default_number(p):
    if p["kind"] == "linear":
        return _dist(p["from"], p["to"])
    if p["kind"] == "polar":
        return _dist(p["from"], p["to"])
    return p["base"]


def value_problem(p, v):
    kind = p["kind"]
    if kind in ("linear", "angle"):
        return None if type(v) is float and number_problem(p.get("rule", {}), v) is None else "sayı kurala uymuyor"
    if kind == "polar":
        return None if type(v) is dict and number_problem(p.get("rule", {}), _dist(p["from"], v)) is None else "nokta kurala uymuyor"
    if kind == "point":
        return None if type(v) is dict else "nokta değil"
    if kind == "flip":
        return None if type(v) is bool else "açık ya da kapalı değil"
    if kind == "visibility":
        return None if type(v) is str and any(s["name"] == v for s in p["states"]) else "durum değil"
    return None if type(v) is str and any(r["label"] == v for r in p["rows"]) else "satır değil"


ACTION_FITS = {
    "move": ("linear", "polar", "point"), "stretch": ("linear", "polar", "point"), "scale": ("linear", "polar"),
    "array": ("linear",), "rotate": ("angle",), "flip": ("flip",),
}


def dynamic_problem(d, ids):
    """Why a dynamic part is not one (docs/adr/0318 §1), in the contract's order; None when it is."""
    params, actions = d["parameters"], d.get("actions", [])
    common = d.get("typeValues", {})
    scoped = d.get("typeParameters", [])
    by_name = {p["name"]: p for p in params}
    if len(set(scoped)) != len(scoped) or set(common) != set(scoped):
        return "tip kapsamı/değerleri eşleşmeli ve tekrarsız olmalı"
    for name in scoped:
        p = by_name.get(name)
        if p is None or p["kind"] == "lookup" or value_problem(p, common[name]):
            return "geçersiz tip parametresi veya ortak değer"
    for p in params:
        if p["kind"] == "lookup" and len({name in scoped for row in p["rows"] for name in row["values"]}) > 1:
            return "tablo tip ve örnek kapsamlarını karıştıramaz"
    groups, members = set(), set()
    if len(d.get("parameterGroups", [])) > MAX_DYNAMIC_ITEMS:
        return "çok fazla parametre grubu"
    for g in d.get("parameterGroups", []):
        name = g["name"]
        if not name or name.strip() != name or len(name) > 64 or any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in name):
            return "geçersiz parametre grubu adı"
        if name_key(name) in groups:
            return "parametre grubu adı iki kez"
        groups.add(name_key(name))
        if not g["parameters"] or len(g["parameters"]) > MAX_DYNAMIC_ITEMS:
            return "geçersiz grup üye sayısı"
        for member in g["parameters"]:
            if not any(p["name"] == member for p in params):
                return "gruptaki parametre tanımda yok"
            if member in members:
                return "parametre iki kez gruplandı"
            members.add(member)
    if not params:
        return "en az bir parametre olmalı"
    if len(params) > MAX_DYNAMIC_ITEMS or len(actions) > MAX_DYNAMIC_ITEMS:
        return "çok fazla parametre ya da eylem"
    names, visibility = set(), 0
    for p in params:
        name = p["name"]
        if not name.strip() or name.strip() != name:
            return "parametrenin adı boş ya da boşlukla çevrili"
        if name_key(name) in names:
            return f"“{name}” iki kez"
        names.add(name_key(name))
        pts = [p[k] for k in ("from", "to", "center", "at", "a", "b") if k in p]
        if any(not (math.isfinite(q["x"]) and math.isfinite(q["y"])) for q in pts):
            return "nokta sonlu değil"
        if p["kind"] in ("linear", "polar") and _dist(p["from"], p["to"]) == 0.0:
            return "iki nokta aynı"
        if p["kind"] == "flip" and _dist(p["a"], p["b"]) == 0.0:
            return "iki nokta aynı"
        if p["kind"] == "angle" and not math.isfinite(p["base"]):
            return "açı sonlu değil"
        if p["kind"] == "visibility":
            visibility += 1
            if visibility > 1:
                return "tek görünürlük parametresi olur"
            states = p["states"]
            if not states or len(states) > MAX_DYNAMIC_ITEMS:
                return "durum sayısı"
            seen = set()
            for s in states:
                if not s["name"].strip() or name_key(s["name"]) in seen:
                    return "durum adı"
                seen.add(name_key(s["name"]))
                if any(h not in ids for h in s.get("hidden", [])):
                    return "olmayan nesneyi gizliyor"
        if p["kind"] in ("linear", "polar", "angle"):
            r = p.get("rule", {})
            for k in ("min", "max", "step"):
                if k in r and not math.isfinite(r[k]):
                    return "kural sonlu değil"
            if "min" in r and "max" in r and r["min"] > r["max"]:
                return "en küçük en büyükten büyük"
            if "step" in r and r["step"] <= 0.0:
                return "adım artı değil"
            if any(not math.isfinite(x) for x in r.get("list", [])):
                return "liste sonlu değil"
            if "expression" in r and not r["expression"].strip():
                return "ifade boş"
            if "expression" in r and ("list" in r or "step" in r):
                return "ifadenin listesi ya da adımı olmaz"
            if "expression" not in r and number_problem(r, default_number(p)) is not None:
                return "varsayılan değer kurala uymuyor"
    by_name = {p["name"]: p for p in params}
    for p in params:
        if p["kind"] != "lookup":
            continue
        rows = p["rows"]
        if not rows or len(rows) > MAX_DYNAMIC_ITEMS:
            return "satır sayısı"
        labels = set()
        for row in rows:
            if not row["label"].strip() or name_key(row["label"]) in labels:
                return "satır adı"
            labels.add(name_key(row["label"]))
            if not row["values"]:
                return "satır değer vermiyor"
            for key, v in row["values"].items():
                t = by_name.get(key)
                if t is None or t["kind"] == "lookup":
                    return "satır olmayan parametreye değer veriyor"
                if "expression" in t.get("rule", {}):
                    return "satır hesaplanan parametreye değer veriyor"
                if value_problem(t, v):
                    return "satırın değeri uymuyor"
    for a in actions:
        p = by_name.get(a["parameter"])
        if p is None:
            return "eylemin parametresi yok"
        if p["kind"] not in ACTION_FITS[a["kind"]]:
            return "eylem parametreye uymuyor"
        pieces = a["pieces"]
        if not pieces or len(pieces) > MAX_DYNAMIC_ITEMS or len(set(pieces)) != len(pieces) or any(i not in ids for i in pieces):
            return "eylemin nesneleri"
        if a["kind"] == "stretch":
            lo, hi = a["min"], a["max"]
            if not all(math.isfinite(q) for q in (lo["x"], lo["y"], hi["x"], hi["y"])) or not (lo["x"] < hi["x"] and lo["y"] < hi["y"]):
                return "esnetmenin kutusu"
        if a["kind"] == "array" and not (math.isfinite(a["spacing"]) and a["spacing"] > 0.0):
            return "dizinin aralığı"
    return None


def values_problem(d, values):
    """Why an insert's kept values are not its block's (docs/adr/0318 §3)."""
    by_name = {p["name"]: p for p in d["parameters"]}
    for name, v in values.items():
        if name in d.get("typeParameters", []):
            return "tip değeri örnekte saklanamaz"
        p = by_name.get(name)
        if p is None:
            return f"blokta “{name}” yok"
        if p["kind"] == "lookup":
            return f"“{name}” bir tablo"
        if value_problem(p, v):
            return f"“{name}” uymuyor"
    return None


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
