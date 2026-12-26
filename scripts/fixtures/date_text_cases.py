#!/usr/bin/env python3
"""Independent reference of a date and time written as text, without KentOS code.

An attribute's text read as a moment (the date and time grammar with zones, years 1–9999, milliseconds since 1970-01-01
on the proleptic Gregorian calendar) and a moment written as text. The calendar is Python's `datetime`; the grammar a
regular expression of ASCII digits.

Writes fixtures/date-text/v1/cases.json; the geometry core (crates/shared/geometry-core/tests/all/time.rs) must give the
same.

    python3 scripts/fixtures/date_text_cases.py           # writes the file
    python3 scripts/fixtures/date_text_cases.py --check   # compares it with the one on disk
"""

import calendar
import datetime as dt
import json
import pathlib
import re
import sys

OUT = pathlib.Path(__file__).resolve().parents[2] / 'fixtures' / 'date-text' / 'v1' / 'cases.json'

SECOND = 1000
MINUTE = 60 * SECOND
HOUR = 60 * MINUTE
DAY = 24 * HOUR
EPOCH = dt.date(1970, 1, 1).toordinal()

D = '[0-9]'
ISO = re.compile(rf'^({D}{{4}})-({D}{{2}})-({D}{{2}})$')
TR = re.compile(rf'^({D}{{1,2}})\.({D}{{1,2}})\.({D}{{4}})$')
CLOCK = re.compile(rf'^({D}{{2}}):({D}{{2}})(?::({D}{{2}})(?:\.({D}{{1,9}}))?)?(Z|[+-]{D}{{2}}(?::{D}{{2}}|{D}{{2}})?)?$')


def day_of(text):
    """A date's (y, m, d), or None."""
    m = ISO.match(text)
    if m:
        y, mo, d = (int(x) for x in m.groups())
    else:
        m = TR.match(text)
        if not m:
            return None
        d, mo, y = (int(x) for x in m.groups())
    if not (1 <= y <= 9999 and 1 <= mo <= 12):
        return None
    if not 1 <= d <= calendar.monthrange(y, mo)[1]:
        return None
    return y, mo, d


def read(text):
    """'empty', 'unreadable' or the moment in milliseconds."""
    s = text.strip(' \t')
    if not s:
        return 'empty'
    if not s.isascii():
        return 'unreadable'
    cut = min([i for i in (s.find('T'), s.find(' ')) if i >= 0], default=-1)
    date_text, time_text = (s, None) if cut < 0 else (s[:cut], s[cut + 1:])
    ymd = day_of(date_text)
    if ymd is None:
        return 'unreadable'
    into = offset = 0
    if time_text is not None:
        m = CLOCK.match(time_text)
        if not m:
            return 'unreadable'
        h, mi, sec, frac, zone = m.groups()
        h, mi, sec = int(h), int(mi), int(sec or 0)
        if h > 23 or mi > 59 or sec > 59:
            return 'unreadable'
        ms = int((frac or '').ljust(3, '0')[:3]) if frac else 0
        into = h * HOUR + mi * MINUTE + sec * SECOND + ms
        if zone and zone != 'Z':
            sign = 1 if zone[0] == '+' else -1
            rest = zone[1:].replace(':', '')
            zh, zm = int(rest[:2]), int(rest[2:4] or 0)
            if zh > 23 or zm > 59:
                return 'unreadable'
            offset = sign * (zh * HOUR + zm * MINUTE)
    days = dt.date(*ymd).toordinal() - EPOCH
    return days * DAY + into - offset


def split(t):
    """A moment's date and milliseconds into the day."""
    days, into = divmod(t, DAY)
    return dt.date.fromordinal(days + EPOCH), into


def write(t, date_only):
    d, into = split(t)
    day = f'{d.year:04}-{d.month:02}-{d.day:02}'
    if date_only or into == 0:
        return day
    h, rest = divmod(into, HOUR)
    mi, rest = divmod(rest, MINUTE)
    s, ms = divmod(rest, SECOND)
    return f'{day}T{h:02}:{mi:02}:{s:02}' + (f'.{ms:03}' if ms else '')


READS = [
    '1970-01-01', '01.01.1970', '1.1.1970', '2.1.1970', '1969-12-31', '0001-01-01', '9999-12-31', '2024-02-29',
    '29.02.2024', '2023-02-29', '29.2.2023', '2100-02-29', '2000-02-29', '2024-13-01', '2024-00-10', '2024-04-31',
    '2024-1-01', '24-01-01', '2024/01/01', '  2024-03-05\t', '', '   ', 'yarın', '2024-03-05T', '2024-03-05 ',
    '2024-03-05T12:30', '2024-03-05 12:30', '05.03.2024 12:30', '05.03.2024T12:30', '2024-03-05T12:30:45',
    '2024-03-05T12:30:45.1', '2024-03-05T12:30:45.12', '2024-03-05T12:30:45.123', '2024-03-05T12:30:45.123456789',
    '2024-03-05T12:30:45.1234567891', '2024-03-05T12:30:45.', '2024-03-05T24:00', '2024-03-05T23:60',
    '2024-03-05T23:59:60', '2024-03-05T7:30', '2024-03-05T12:30Z', '2024-03-05T12:30:45Z', '2024-03-05T12:30+03:00',
    '2024-03-05T12:30-03:00', '2024-03-05T12:30+0330', '2024-03-05T12:30+03', '2024-03-05T00:30+03:00',
    '2024-03-05T12:30+24:00', '2024-03-05T12:30+03:60', '2024-03-05T12:30+3', '2024-03-05Z', '2024-03-05+03:00',
    '2024-03-05T12:30 +03:00', '1969-12-31T23:59:59.999', '0001-01-01T00:00:00.001', '9999-12-31T23:59:59.999',
    '2024-03-05T12:30:45.999+14:00', 'şubat', '2024-03-05ü', '０２.03.2024', '2024-03-05TT12:30',
    '2024-03-05T12:30:45.5-00:30', '31.12.1899', '15.10.1582', '04.10.1582 23:59:59',
]

WRITES = [
    ('2024-03-05', False), ('2024-03-05T12:30', False), ('2024-03-05T12:30', True), ('2024-03-05T12:30:45.120', False),
    ('1969-12-31T23:59:59.999', False), ('0001-01-01', False), ('9999-12-31T23:59:59', False),
    ('2024-03-05T00:00:00.001', False),
]

def cases():
    out = {'format': 'kentos.date-text-cases', 'version': 1, 'source': 'scripts/fixtures/date_text_cases.py'}
    out['reads'] = [{'text': t, 'expect': read(t)} for t in READS]
    out['writes'] = [{'ms': read(t), 'dateOnly': d, 'expect': write(read(t), d)} for t, d in WRITES]
    return out


def main():
    text = json.dumps(cases(), ensure_ascii=False, indent=1) + '\n'
    if '--check' in sys.argv:
        if not OUT.exists() or OUT.read_text() != text:
            print(f'{OUT.relative_to(OUT.parents[3])} differs: run without --check and read the difference', file=sys.stderr)
            sys.exit(1)
        print(f'{OUT.relative_to(OUT.parents[3])} matches')
        return
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text)
    print(f'wrote {OUT.relative_to(OUT.parents[3])}')


if __name__ == '__main__':
    main()
