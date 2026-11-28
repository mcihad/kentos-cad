#!/usr/bin/env python3
"""Moves a window of the plain shape onto the shell's window interface (plan/bakim.md BK-30, docs/kilavuz §9.7a): its
variants of Dialog and Message, its arms in the update, the view, the traces and the command runner and its one plain arm of the closing go; the
window's file takes a `WINDOW` that says them, and the list at the crate's root (dialog_list.rs) a row. The window's
state stays where it is. Plain shape: a unit variant of Dialog, `Message::V(module::Event)`, `fn msg` in the window's
file, and arms that only call `self.<prefix>_view()`, `_event(event)`, `_control(control)` and a title.

A tool for the move alone: it goes when the last window has moved. After it: cargo fmt, cargo check (an unused
`Dialog` import, a `Task` not imported), the window's tests and its picture.

    python3 scripts/dev/dialog_move.py Variant module prefix [Variant module prefix …]
    python3 scripts/dev/dialog_move.py --row Variant STATIC id file module [… five each]

`--row` is for a window whose messages are its feature's own (`Message::Blocks`…): only its place on screen moves,
as a `dialogs::Plain` row written into `file` (under apps/desktop/src), which is the module `module`.
"""
import re, sys, subprocess
from pathlib import Path
R = Path(__file__).resolve().parents[2]
D = R / 'apps/desktop/src'

def take(text, pattern, what, flags=re.M):
    m = re.search(pattern, text, flags)
    assert m, what
    return text[:m.start()] + text[m.end():], m

def move(variant, module, prefix):
    path = module.replace('::', '/')
    files = [str(f.relative_to(R)) for f in D.rglob('*.rs') if str(f).endswith(f'/{path}.rs') and len(f.relative_to(D).parts) == len(path.split('/')) + 1]
    assert len(files) == 1, (module, files)
    wf = R / files[0]
    w = wf.read_text()
    # the shell's arms
    app = (D / 'shell/app.rs').read_text()
    app, _ = take(app, r'(?:^    ///[^\n]*\n)*^    ' + variant + r',\n', f'Dialog::{variant}')
    app, _ = take(app, r'(?:^    ///[^\n]*\n)*^    ' + variant + r'\(crate::' + module + r'::Event\),\n', f'Message::{variant}')
    (D / 'shell/app.rs').write_text(app)
    upd = (D / 'shell/app/update.rs').read_text()
    upd, m = take(upd, r'^\s+Message::' + variant + r'\((\w+)\) => return self\.(\w+)\(\1\),\n', 'the update arm')
    event_fn = m.group(2)
    (D / 'shell/app/update.rs').write_text(upd)
    view = (D / 'shell/view.rs').read_text()
    view, m = take(view, r'^\s+Asking::' + variant + r' => self\.(\w+)\(\),\n', 'the view arm')
    view_fn = m.group(1)
    (D / 'shell/view.rs').write_text(view)
    ans = (D / 'shell/traces/answers.rs').read_text()
    # A window the traces did not answer was named by its variant and refused in these words: it stays so.
    title, control = f'"{variant}".to_owned()', f'Err("{variant} penceresi izden yanıtlanamıyor".to_owned())'
    if re.search(r'^\s+Dialog::' + variant + r' => ', ans, re.M):
        ans, m = take(ans, r'^\s+Dialog::' + variant + r' => ([^\n]+),\n', 'the title arm')
        title = m.group(1).replace(f'crate::{module}::', '').replace('self.', 'app.')
    if re.search(r'^\s+Some\(Dialog::' + variant + r'\) => ', ans, re.M):
        ans, m = take(ans, r'^\s+Some\(Dialog::' + variant + r'\) => self\.(\w+)\(control\),\n', 'the control arm')
        control = f'app.{m.group(1)}(control)'
    (D / 'shell/traces/answers.rs').write_text(ans)
    cmd = (D / 'shell/app/commands.rs').read_text()
    opener = re.search(r'^\s+"([A-Za-z0-9_.]+)" => return self\.(open_' + prefix + r')\(\),\n', cmd, re.M)
    command = None
    if opener:
        command, open_fn = opener.group(1), opener.group(2)
        cmd = cmd[:opener.start()] + cmd[opener.end():]
        (D / 'shell/app/commands.rs').write_text(cmd)
    # what the shell did when it closed the window: one plain arm moves with it
    closing = D / 'shell/cloud/mod.rs'
    ct = closing.read_text()
    closes = re.findall(r'^(\s+Some\(Dialog::' + variant + r'\)( if [^=]+)? => ([^\n{]+),\n)', ct, re.M)
    closed = ''
    if len(closes) == 1 and not closes[0][1]:
        ct = ct.replace(closes[0][0], '', 1)
        closing.write_text(ct)
        closed = f'''
    fn closed(&self, app: &mut App) {{
        {closes[0][2].replace('self.', 'app.')};
    }}
'''
    elif closes:
        print(f'{variant}: its closing has a condition or several arms; left in shell/cloud/mod.rs:', [c[0].strip() for c in closes])
    # the window's own file
    old_msg = re.search(r'(?:pub(?:\(crate\))? )?fn (\w+)\((\w+): Event\) -> Message \{\n    Message::' + variant + r'\(\2\)\n\}\n', w)
    assert old_msg, 'the function that makes the window\'s message'
    msg_fn = old_msg.group(1)
    type_name = ''.join(part.capitalize() for part in prefix.split('_')) + 'Window'
    opens = (f'''
    fn command(&self) -> Option<&'static str> {{
        Some("{command}")
    }}

    fn open(&self, app: &mut App) -> iced::Task<Message> {{
        app.{open_fn}()
    }}
''' if command else '')
    block = f'''pub fn {msg_fn}(e: Event) -> Message {{
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}}

/// The window as the shell knows it (dialogs.rs).
pub struct {type_name};
pub static WINDOW: {type_name} = {type_name};

impl DialogWindow for {type_name} {{
    fn id(&self) -> &'static str {{
        "{prefix}"
    }}
{opens}
    fn title(&self, {'app' if 'app.' in title else '_app'}: &App) -> String {{
        {title}
    }}

    fn view<'a>(&self, app: &'a App) -> iced::Element<'a, Message> {{
        app.{view_fn}()
    }}

    fn event(&self, app: &mut App, event: DialogEvent) -> iced::Task<Message> {{
        match event.take::<Event>() {{
            Some(event) => app.{event_fn}(event),
            None => iced::Task::none(),
        }}
    }}

    fn control(&self, {'app' if 'app.' in control else '_app'}: &App, {'control' if '(control)' in control else '_control'}: crate::traces::Control<'_>) -> Result<Option<Message>, String> {{
        {control}
    }}
{closed}}}
'''
    w = w[:old_msg.start()] + block + w[old_msg.end():]
    w = w.replace(f'Dialog::{variant}', 'Dialog::Own(crate::dialogs::Shown(&WINDOW))')
    last_use = [m for m in re.finditer(r'^use [^;]+;\n', w, re.M)][-1]
    w = w[:last_use.end()] + 'use crate::dialogs::{DialogEvent, DialogWindow};\n' + w[last_use.end():]
    wf.write_text(w)
    # every other mention
    others = [str(f.relative_to(R)) for base in ('apps/desktop/src', 'apps/desktop-arch/src', 'apps/desktop-cbs/src', 'apps/desktop-map/src', 'apps/desktop-road/src', 'apps/kentos-cad') for f in (R / base).rglob('*.rs') if re.search(r'(Dialog|Message|Asking)::' + variant + r'\b', f.read_text())]
    left = []
    for f in others:
        p = R / f
        t = p.read_text()
        t2 = re.sub(r'\b(?:crate::app::)?Message::' + variant + r'\(', f'crate::{module}::{msg_fn}(', t)
        t2 = re.sub(r'Some\((?:crate::app::)?Dialog::' + variant + r'\)', f'Some(Dialog::Own(crate::dialogs::Shown(&crate::{module}::WINDOW)))', t2)
        if re.search(r'(Dialog|Message|Asking)::' + variant + r'\b', t2):
            left.append(f)
        if t2 != t:
            p.write_text(t2)
    lst = D / 'dialog_list.rs'
    lt = lst.read_text()
    a = lt.index('pub(crate) static ALL: &[&dyn DialogWindow] = &[')
    b = lt.index('];', a)
    rows = [r.strip().rstrip(',') for r in lt[a + len('pub(crate) static ALL: &[&dyn DialogWindow] = &['):b].split(',') if r.strip()]
    rows.append(f'&crate::{module}::WINDOW')
    lst.write_text(lt[:a] + 'pub(crate) static ALL: &[&dyn DialogWindow] = &[\n' + ''.join(f'    {r},\n' for r in rows) + lt[b:])
    print(f'{variant}: command {command}; title {title}; still named by hand in: {left}')

def row(variant, static, ident, file, module):
    """A window whose messages are its feature's own: only its place on screen moves. Its variant of Dialog and its
    arms in the view, the traces and the closing go; `file` (the module `module`) takes a `dialogs::Plain` row."""
    app = (D / 'shell/app.rs').read_text()
    app, _ = take(app, r'(?:^    ///[^\n]*\n)*^    ' + variant + r',\n', f'Dialog::{variant}')
    view = (D / 'shell/view.rs').read_text()
    view, m = take(view, r'^\s+Asking::' + variant + r' => self\.(\w+)\(\),\n', 'the view arm')
    parts = [f'crate::dialogs::Plain::shown("{ident}", "{variant}", App::{m.group(1)})']
    ans = (D / 'shell/traces/answers.rs').read_text()
    if re.search(r'^\s+Dialog::' + variant + r' => ', ans, re.M):
        ans, m = take(ans, r'^\s+Dialog::' + variant + r' => ([^\n]+),\n', 'the title arm')
        title = m.group(1)
        parts.append(f'.titled(|{"app" if "self." in title else "_"}| {title.replace("self.", "app.")})')
    if re.search(r'^\s+Some\(Dialog::' + variant + r'\) => ', ans, re.M):
        ans, m = take(ans, r'^\s+Some\(Dialog::' + variant + r'\) => self\.(\w+)\(control\),\n', 'the control arm')
        parts.append(f'.answered(App::{m.group(1)})')
    closing = D / 'shell/cloud/mod.rs'
    ct = closing.read_text()
    closes = re.findall(r'^(\s+Some\(Dialog::' + variant + r'\)( if [^=]+)? => ([^\n{]+),\n)', ct, re.M)
    if len(closes) == 1 and not closes[0][1]:
        ct = ct.replace(closes[0][0], '', 1)
        body = closes[0][2].replace('self.', 'app.')
        parts.append('.closing(|app| ' + (('{ ' + body + '; }') if ' = ' in body else body) + ')')
    elif closes or re.search(r'Dialog::' + variant + r'\b', ct):
        print(f'{variant}: its closing is not one plain arm; left in shell/cloud/mod.rs')
    wf = D / file
    w = wf.read_text()
    last_use = [m for m in re.finditer(r'^use [^;]+;\n', w, re.M)][-1]
    decl = f'\n/// The window as the shell knows it (dialogs.rs).\npub static {static}: crate::dialogs::Plain = ' + '\n    '.join(parts) + ';\n'
    w = w[:last_use.end()] + decl + w[last_use.end():]
    wf.write_text(w)
    (D / 'shell/app.rs').write_text(app)
    (D / 'shell/view.rs').write_text(view)
    (D / 'shell/traces/answers.rs').write_text(ans)
    closing.write_text(ct)
    left = []
    for base in ('apps/desktop/src', 'apps/desktop-arch/src', 'apps/desktop-cbs/src', 'apps/desktop-map/src', 'apps/desktop-road/src', 'apps/kentos-cad'):
        for f in (R / base).rglob('*.rs'):
            x = f.read_text()
            if not re.search(r'(Dialog|Asking)::' + variant + r'\b', x):
                continue
            here = f == wf
            name = static if here else f'crate::{module}::{static}'
            x2 = re.sub(r'self\.dialog = Some\((?:crate::app::)?Dialog::' + variant + r'\);', f'self.show(&{name});', x)
            x2 = re.sub(r'(\w+)\.dialog == Some\((?:crate::app::)?Dialog::' + variant + r'\)', r'\1.shows(&' + name + ')', x2)
            x2 = re.sub(r'matches!\(\s*(\w+)\.dialog,\s*Some\((?:crate::app::)?Dialog::' + variant + r'\)\s*\)', r'\1.shows(&' + name + ')', x2)
            x2 = re.sub(r'((?:crate::app::)?)Dialog::' + variant + r'\b', r'\1Dialog::Own(crate::dialogs::Shown(&' + name + '))', x2)
            if x2 != x:
                f.write_text(x2)
            if re.search(r'(Dialog|Asking)::' + variant + r'\b', x2):
                left.append(str(f.relative_to(R)))
    lst = D / 'dialog_list.rs'
    lt = lst.read_text()
    lst.write_text(lt.replace('];', f'    &crate::{module}::{static},\n];'))
    print(f'{variant}: ' + ' '.join(parts)[:150] + f'; still named by hand in: {left}')


if __name__ == '__main__':
    args = sys.argv[1:]
    if args and args[0] == '--row':
        for i in range(1, len(args), 5):
            row(*args[i:i + 5])
    else:
        for i in range(0, len(args), 3):
            move(*args[i:i + 3])
