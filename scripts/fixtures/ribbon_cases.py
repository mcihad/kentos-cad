"""The ribbon's rules for both platforms: the key tips (letters, levels,
keys), the quick access bar's menu and how a command is added or taken off,
what a right click offers, and a split button's list (format in
fixtures/shell/README.md; docs/specs/ribbon.md).

    python3 scripts/fixtures/ribbon_cases.py           # writes the file
    python3 scripts/fixtures/ribbon_cases.py --check   # writes nothing; compares

Writes fixtures/shell/v1/ribbon.json. The words and the offers are written
here by hand; the tabs come from the desktop's ribbon (catalog/v1/ribbon.json,
written by scripts/ui/ribbon.py), so the two cannot drift apart. Every answer
below is worked out here, apart from the desktop's Rust, which reads the
same file (the cancelled web app read it too).

`--check` rebuilds the file in memory and compares it with the one on disk.
"""
import json
import re
import sys

OUT = 'fixtures/shell/v1/ribbon.json'

# ── Words and tables, as the web's ribbon has them ───────────────────

QUICK_ACCESS = ['file.save', 'edit.undo', 'edit.redo']
OFFERS = ['file.new', 'file.open', 'file.saveAs', 'edit.paste', 'view.zoomExtents', 'tool.zoomWindow', 'tool.pan', 'tools.options', 'view.theme.toggle']
TEXTS = {
    'quickAccess': 'Hızlı erişim',
    'customize': 'Hızlı erişimi özelleştir',
    'customizeTip': 'Şeritteki bir düğmeye sağ tıklayarak da ekleyebilirsiniz.',
    'fixedHint': 'sabit',
    'add': 'Hızlı erişime ekle',
    'remove': 'Hızlı erişimden kaldır',
    'fixed': 'Hızlı erişimde (sabit)',
    'fold': 'Şeridi daralt',
    'pin': 'Şeridi sabitle',
    'foldTip': 'Daraltılmış şerit bir sekmeye tıklayınca çizimin üstünde açılır.',
    'others': None,
    'method': None,
    'panelMore': None,
    'cannotStart': None,
}
SAMPLES = {
    'others': (['Daire'], lambda t: f'{t}: diğer seçenekler'),
    'method': (['Daire', '3 nokta'], lambda t, l: f'{t}: {l}'),
    'panelMore': (['Eğri'], lambda p: f'{p}: diğer araçlar'),
    'cannotStart': (['Daire', '3 nokta'], lambda t, l: f'“{t}: {l}” şu an başlatılamadı.'),
}

# The tab lists the key tip cases below were written with (the web's former CAD_RIBBON_TABS and GIS_RIBBON_TABS,
# docs/adr/0165 §6): samples for the key tip rules, not today's ribbon. The tabs the file lists come from the desktop's
# ribbon (`ribbon_tabs`).
SAMPLE_TABS = {
    'cad': [('file', 'Dosya'), ('home', 'Giriş'), ('insert', 'Ekle'), ('annotate', 'Açıklama'), ('modify', 'Değiştir'), ('view', 'Görünüm'), ('manage', 'Yönet'), ('output', 'Çıktı'), ('selection', 'Seçim')],
    'gis': [('file', 'Dosya'), ('home', 'Giriş'), ('map', 'Harita'), ('data', 'Veri'), ('edit', 'Düzenle'), ('analysis', 'Analiz'), ('raster', 'Raster'), ('survey', 'Ölçme'), ('view', 'Görünüm'), ('output', 'Çıktı'), ('selection', 'Seçim')],
}

# A project type's tabs as the desktop's ribbon has them (catalog/v1/ribbon.json, written by scripts/ui/ribbon.py):
# its own tabs, then the contextual tabs that open in it (a contextual tab with no `modes` opens in both).
RIBBON = json.loads(open('catalog/v1/ribbon.json', encoding='utf-8').read())


def ribbon_tabs(mode):
    own = [(t['id'], t['label'], False) for t in RIBBON['tabs'][mode]]
    contextual = [(t['id'], t['label'], True) for t in RIBBON['contextual'] if mode in t.get('modes', [mode])]
    return own + contextual

# ── Answers ─────────────────────────────────────────────────────────

FOLD = {'ç': 'C', 'ğ': 'G', 'ı': 'I', 'i': 'I', 'ö': 'O', 'ş': 'S', 'ü': 'U', 'â': 'A', 'î': 'I', 'û': 'U'}
ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'


def tr_lower(ch):
    return {'I': 'ı', 'İ': 'i'}.get(ch, ch.lower())


def letters_of(label):
    """Upper case, Turkish letters folded, anything but A–Z and 0–9 dropped."""
    out = ''
    for ch in label:
        lower = tr_lower(ch)
        up = FOLD.get(lower, lower.upper())
        if re.fullmatch(r'[A-Z0-9]', up):
            out += up
    return out


def initials(label):
    return ''.join((letters_of(w) or ' ')[0].strip() for w in re.split(r'[\s/–-]+', label))


def assign_key_tips(labels, reserved=()):
    """One letter where a label's first letter is its own; two for the rest, never starting with a single."""
    used = set(reserved)
    out = [''] * len(labels)
    singles = set()
    firsts = [letters_of(l)[:1] for l in labels]
    counts = {}
    for f in firsts:
        counts[f] = counts.get(f, 0) + 1
    for i, f in enumerate(firsts):
        if f and counts[f] == 1 and f not in used:
            out[i] = f
            used.add(f)
            singles.add(f)
    for i, label in enumerate(labels):
        if out[i]:
            continue
        letters = letters_of(label) or 'X'
        ini = initials(label)
        candidates = [ini[:2] if len(ini) >= 2 else ''] + [letters[0] + c for c in letters[1:]] + [letters[0] + c for c in ALPHABET]
        starts = ([letters[0]] if letters[0] and letters[0] not in singles else []) + [c for c in ALPHABET if c not in singles]
        tip = next((c for c in candidates if len(c) == 2 and c not in used and c[0] not in singles), None)
        if not tip:
            tip = next((s + c for s in starts for c in ALPHABET if (s + c) not in used), None)
        out[i] = tip or ''
        if tip:
            used.add(tip)
    return out


def first_level(quick, tab_labels):
    digits = [str(i + 1) for i in range(min(9, quick))]
    return {'quickAccess': digits, 'tabs': assign_key_tips(tab_labels, digits)}


def key_step(level, typed, tips, key, ctrl=False, meta=False):
    if key in ('Alt', 'Shift'):
        return {'kind': 'ignore'}
    if key == 'Escape':
        return {'kind': 'typed', 'typed': ''} if typed else {'kind': 'back'} if level == 'controls' else {'kind': 'hide'}
    if key == 'Backspace' and typed:
        return {'kind': 'typed', 'typed': typed[:-1]}
    ch = letters_of(key)
    if len(ch) != 1 or ctrl or meta:
        return {'kind': 'hide'}
    nxt = typed + ch
    if nxt in tips:
        return {'kind': 'run', 'tip': nxt}
    return {'kind': 'typed', 'typed': nxt} if any(t.startswith(nxt) for t in tips) else {'kind': 'ignore'}


def with_quick_access(kept, cmd, on):
    rest = [x for x in kept if x != cmd]
    return rest + [cmd] if on else rest


def quick_access_menu(bar, exists):
    offers = []
    for c in bar + OFFERS:
        if c not in offers and c in exists:
            offers.append(c)
    rows = [{'kind': 'header', 'label': TEXTS['quickAccess']}]
    for c in offers:
        fixed = c in QUICK_ACCESS
        row = {'kind': 'quick', 'command': c, 'checked': c in bar}
        row.update({'disabled': True, 'hint': TEXTS['fixedHint']} if fixed else {'set': c not in bar})
        rows.append(row)
    return rows + [{'kind': 'separator'}, {'kind': 'command', 'command': 'view.ribbonCollapse'}]


def command_menu(cmd, bar):
    if cmd in QUICK_ACCESS:
        first = {'kind': 'quick', 'command': cmd, 'label': TEXTS['fixed'], 'icon': 'pin', 'disabled': True}
    elif cmd in bar:
        first = {'kind': 'quick', 'command': cmd, 'label': TEXTS['remove'], 'icon': 'close', 'set': False}
    else:
        first = {'kind': 'quick', 'command': cmd, 'label': TEXTS['add'], 'icon': 'pin', 'set': True}
    return [first, {'kind': 'separator'}, {'kind': 'command', 'command': 'view.ribbonCollapse'}]


def split_menu(entries):
    methods = all(e['command'] == entries[0]['command'] for e in entries)
    rows = []
    for e in entries:
        r = {'command': e['command']}
        if e.get('option'):
            r['option'] = e['option']
        r['label'] = e['label']
        if e.get('description'):
            r['hint'] = e['description']
        # A method's own icon (Ölçülendirme's kinds, docs/adr/0147 §7); else its command's, which the plan does not know.
        if e.get('icon'):
            r['icon'] = e['icon']
        rows.append(r)
    return {'header': entries[0]['title'] if methods else None, 'rows': rows}


def split_face(e):
    label = e['title'][:-1] if e['title'].endswith('…') else e['title']
    aria = f"{e['title']}: {e['label']}" if e.get('option') or e['label'] != e['title'] else e['title']
    face = {'label': label, 'aria': aria}
    if e.get('icon'):
        face['icon'] = e['icon']
    return face


# ── Cases ───────────────────────────────────────────────────────────

LETTERS = ['Çizim', 'İşlemler', 'Görünüm: ölçü', 'Değiştir', 'Kâğıt', 'ışık', 'I/O 2', 'Yeni proje', 'Kaydet…', '3 nokta', 'Aç–kapat']
ASSIGNS = [
    ('the tabs of the CBS type', [l for _, l in SAMPLE_TABS['gis'][:-1]], []),
    ('one first letter each', ['Dosya', 'Giriş', 'Harita'], []),
    ('shared first letters get two, from the initials first', ['Yeni proje', 'Yapıştır', 'Yakınlaştır', 'Yay'], []),
    ('a reserved tip is never given', ['1. adım', 'Kaydet', 'Kes'], ['1', '2']),
    ('many look-alike labels all get two letters', [f'Komut {i}' for i in range(30)], ['1', '2']),
    ('a label without letters', ['…', '—', 'Dosya'], []),
    ('the controls of a panel', ['Yapıştır', 'Kes', 'Panoya kopyala', 'Özgün koordinatlara yapıştır', 'Seç', 'Pencere yakınlaştır', 'Kaydır', 'Çizgi', 'Çoklu çizgi', 'Daire: Merkez, yarıçap', 'Daire: diğer seçenekler', 'Yay: 3 nokta', 'Yay: diğer seçenekler', 'Kapalı alan'], []),
]
FIRST_LEVELS = [
    (4, 'gis', False), (5, 'gis', True), (3, 'cad', False), (3, 'gis', False), (12, 'gis', False), (0, 'cad', True),
]
TIPS = ['1', '2', '3', 'D', 'GI', 'C', 'DE', 'H', 'GO', 'I', 'A', 'S']
STEPS = [
    ('tabs', '', 'd', False), ('tabs', '', 'D', False), ('tabs', '', 'g', False), ('tabs', 'G', 'i', False), ('tabs', 'G', 'ı', False),
    ('tabs', 'G', 'x', False), ('tabs', '', 'z', False), ('tabs', '', '1', False), ('tabs', '', 'ç', False), ('tabs', 'G', 'Backspace', False),
    ('tabs', '', 'Backspace', False), ('tabs', 'G', 'Escape', False), ('tabs', '', 'Escape', False), ('controls', '', 'Escape', False),
    ('controls', 'G', 'Escape', False), ('tabs', '', 'Alt', False), ('tabs', '', 'Shift', False), ('tabs', '', 'Enter', False),
    ('tabs', '', 'ArrowDown', False), ('tabs', '', ' ', False), ('tabs', '', 'd', True), ('tabs', '', 'Tab', False),
]
BARS = [
    ('the fixed three only', QUICK_ACCESS, OFFERS + QUICK_ACCESS),
    ('two added, one of them an offer', QUICK_ACCESS + ['view.zoomExtents', 'tool.line'], OFFERS + QUICK_ACCESS + ['tool.line']),
    ('an offer this app does not have is not listed', QUICK_ACCESS + ['tool.pan'], [c for c in OFFERS if c != 'file.saveAs'] + QUICK_ACCESS),
]
TOGGLES = [
    ([], 'view.zoomExtents', True), (['view.zoomExtents'], 'tool.line', True), (['view.zoomExtents', 'tool.line'], 'view.zoomExtents', False),
    (['tool.line'], 'tool.line', True), (['tool.line'], 'tool.arc', False),
]
RIGHT_CLICKS = [
    ('file.save', QUICK_ACCESS), ('edit.redo', QUICK_ACCESS), ('view.zoomExtents', QUICK_ACCESS), ('view.zoomExtents', QUICK_ACCESS + ['view.zoomExtents']), ('tool.circle', QUICK_ACCESS + ['tool.line']),
]
CIRCLE = [
    {'command': 'tool.circle', 'title': 'Daire', 'label': 'Merkez, yarıçap'},
    {'command': 'tool.circle', 'option': '2N', 'title': 'Daire', 'label': '2 nokta', 'description': 'Çapın iki ucundan'},
    {'command': 'tool.circle', 'option': '3N', 'title': 'Daire', 'label': '3 nokta', 'description': 'Çember üzerindeki üç noktadan'},
]
FAMILY = [
    {'command': 'tool.rectangle', 'title': 'Dikdörtgen', 'label': 'Dikdörtgen'},
    {'command': 'tool.rectangle3', 'title': 'Döndürülmüş dikdörtgen', 'label': 'Döndürülmüş dikdörtgen'},
    {'command': 'tool.regularPolygon', 'title': 'Düzgün çokgen', 'label': 'Düzgün çokgen'},
]
# Ölçülendirme: its methods with their own icons, then a family's tool with its command's.
DIMENSION = [
    {'command': 'tool.dimension', 'option': 'H', 'title': 'Ölçülendirme', 'label': 'Hizalı', 'description': 'İki nokta arası, kendi doğrultusunda', 'icon': 'dimAligned'},
    {'command': 'tool.dimension', 'option': 'A', 'title': 'Ölçülendirme', 'label': 'Açı', 'description': 'İki kenar ya da iki kol arası', 'icon': 'dimAngular'},
    {'command': 'tool.quickDimension', 'title': 'Hızlı ölçü', 'label': 'Hızlı ölçü'},
]
FACES = [CIRCLE[0], CIRCLE[2], FAMILY[1], {'command': 'tool.hatch', 'title': 'Tarama…', 'label': 'Tarama…'}, DIMENSION[1], DIMENSION[2]]


def fill(o):
    for k, v in o.items():
        if v is None:
            sample, fn = SAMPLES[k]
            o[k] = {'sample': sample, 'text': fn(*sample)}
    return o


def tabs_of(mode, selection):
    return [label for tid, label in SAMPLE_TABS[mode] if tid != 'selection' or selection]


# ── The Özellikler panel's lists and a command's row in a menu ──────
# Moved here from the classic shell's file (docs/adr/0155): the ribbon's
# Özellikler panel offers these values, and its menus show commands so.

DRAW_COLORS = [
    {'name': 'Siyah', 'value': 'ink'},
    {'name': 'Kırmızı', 'value': '#E5484D'},
    {'name': 'Sarı', 'value': '#F2C94C'},
    {'name': 'Yeşil', 'value': '#5FBF77'},
    {'name': 'Camgöbeği', 'value': '#4CC3D9'},
    {'name': 'Mavi', 'value': '#4F8EF7'},
    {'name': 'Eflatun', 'value': '#C86DD7'},
    {'name': 'Gri', 'value': '#8C9AAA'},
]
LINE_TYPES = {'continuous': 'Sürekli', 'dashed': 'Kesikli', 'dashdot': 'Noktalı kesik', 'dotted': 'Noktalı'}
# The weights Kalınlık offers first (ADR 9369): the ISO 128 series of line widths, each about √2 times the one before;
# DXF's other weights (group code 370) under Diğer kalınlıklar.
LINE_WEIGHTS = [0.13, 0.18, 0.25, 0.35, 0.5, 0.7, 1.0, 1.4, 2.0]
DXF_WEIGHTS = [0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200, 211]
# The plot scales Ölçek offers (docs/adr/0205 §4): a CAD project's drawing scales, else the map scales (the new project
# wizard's), with the current one in its place when it is none of them; each written as 1:N, N's thousands parted by a no-break space from 10 000 on.
CAD_SCALES = [1, 2, 5, 10, 20, 50, 100, 200, 500, 1000]
GIS_SCALES = [500, 1000, 2000, 5000, 10000, 25000, 50000]


def project_scales(cad, current):
    out = list(CAD_SCALES if cad else GIS_SCALES)
    if current not in out:
        out = sorted(out + [current])
    return out


def scale_text(n):
    # No point between a scale's digits (it reads as a decimal one); from 10 000 on its thousands parted by a no-break
    # space (docs/adr/9365).
    if n < 10000:
        return f'1:{n}'
    return '1:' + f'{n:,}'.replace(',', '\u00a0')


SCALE_CASES = [(False, 1000), (True, 1), (True, 75), (False, 100000), (False, 2500), (True, 1000)]
# Every one-of-several view menu the same mark (docs/adr/9368).
RADIO_PREFIXES = ('view.renderer.', 'view.symbols.', 'view.colorMode.', 'view.annotationSize.', 'view.lineWeightSize.', 'view.lineWeightScale.',
                  'workspace.')


def row_look(cid, checked):
    """A toggle shows a check instead of its icon; the themes (but the toggle), the drawing engines, the symbol sizes and
    the work modes are radios and keep their icons; a tool reads as an action (its icon, no check)."""
    radio = (cid.startswith('view.theme.') and cid != 'view.theme.toggle') or cid.startswith(RADIO_PREFIXES)
    tool = cid.startswith('tool.')
    return {'icon': checked is None or radio or tool, 'checked': None if tool else checked, 'radio': radio}


def num(v):
    """A number as JSON writes it from JavaScript: whole numbers without a decimal point."""
    return int(v) if float(v).is_integer() else v


ROWS = [
    ('file.save', None), ('view.rightPanel', True), ('view.rightPanel', False), ('view.theme.dark', True),
    ('view.theme.light', False), ('view.theme.toggle', None), ('view.renderer.webgpu', False), ('view.symbols.plain', True),
    ('workspace.cad', True), ('tool.line', True), ('tool.select', False), ('view.lineWeights', False),
]


file = {
    'format': 'kentos.ribbon',
    'version': 1,
    'texts': fill(dict(TEXTS)),
    'quickAccessFixed': QUICK_ACCESS,
    'quickAccessOffers': OFFERS,
    'tabs': {mode: [{'id': tid, 'label': label, **({'contextual': True} if contextual else {})}
                   for tid, label, contextual in ribbon_tabs(mode)] for mode in ('cad', 'gis')},
    'keyTips': {
        'letters': [{'label': l, 'letters': letters_of(l)} for l in LETTERS],
        'assign': [{'title': t, 'labels': labels, 'reserved': reserved, 'tips': assign_key_tips(labels, reserved)} for t, labels, reserved in ASSIGNS],
        'firstLevel': [{'mode': m, 'selection': sel, 'quickAccess': q, 'tabLabels': tabs_of(m, sel), 'tips': first_level(q, tabs_of(m, sel))} for q, m, sel in FIRST_LEVELS],
        'steps': [{'level': lv, 'typed': ty, 'key': k, **({'ctrl': True} if c else {}), 'tips': TIPS, 'step': key_step(lv, ty, TIPS, k, c)} for lv, ty, k, c in STEPS],
    },
    'quickAccessMenus': [{'title': t, 'bar': bar, 'exists': sorted(set(ex)), 'rows': quick_access_menu(bar, set(ex))} for t, bar, ex in BARS],
    'toggles': [{'kept': k, 'command': c, 'on': on, 'result': with_quick_access(k, c, on)} for k, c, on in TOGGLES],
    'commandMenus': [{'command': c, 'bar': bar, 'rows': command_menu(c, bar)} for c, bar in RIGHT_CLICKS],
    'ribbonMenu': [{'kind': 'command', 'command': 'view.ribbonCollapse'}],
    'splitMenus': [{'entries': e, 'menu': split_menu(e)} for e in [CIRCLE, FAMILY, DIMENSION]],
    'splitFaces': [{'entry': e, 'face': split_face(e)} for e in FACES],
    'fields': {
        'byLayer': 'Katmana göre',
        'colors': DRAW_COLORS,
        'lineTypes': LINE_TYPES,
        'weights': [{'mm': num(w), 'text': f'{w:.2f} mm'} for w in LINE_WEIGHTS],
        'moreWeights': [{'mm': num(h / 100), 'text': f'{h / 100:.2f} mm'} for h in DXF_WEIGHTS if h / 100 not in LINE_WEIGHTS],
        'scales': [
            {'cad': cad, 'current': cur, 'offered': [{'denominator': s, 'text': scale_text(s)} for s in project_scales(cad, cur)]}
            for cad, cur in SCALE_CASES
        ],
    },
    'menuRows': [{'id': i, 'checked': c, 'expect': row_look(i, c)} for i, c in ROWS],
}

text = json.dumps(file, ensure_ascii=False, indent=1) + '\n'
if '--check' in sys.argv[1:]:
    with open(OUT, encoding='utf-8') as f:
        if f.read() != text:
            sys.exit(f'{OUT} is not what this script writes: run it without --check and read the difference.')
    print(f'{OUT} matches')
else:
    import os
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, 'w', encoding='utf-8') as f:
        f.write(text)
    print(f'{OUT} written')
