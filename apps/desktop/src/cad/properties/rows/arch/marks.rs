//! The rows of a view mark and a tag of Öznitelikler (arch.rs asks; plan/bakim.md BK-40).

use super::*;

/// A view mark's rows: its kind, number, sheet and the view it names.
pub(super) fn view_mark(e: &Entity, doc: &Document, slot: Slot, locked: bool) -> Vec<Row> {
    let Entity::ViewMark(m) = e else {
        return Vec::new();
    };
    let edit = |editor: Editor| (!locked).then_some(editor);
    let mut out = Vec::new();
    use kentos_commands::{ViewMarkChange, ViewMarkForm, ViewMarksOperation};
    let x = &m.mark;
    let op = |o: ViewMarksOperation| {
        Message::Cad(crate::cad::Event::Properties(Event::ViewMark(slot, o)))
    };
    out.push(Row::text("Biçim", x.form.label()));
    out.push(
        Row::text(
            "Numara",
            if x.mark.is_empty() {
                "Pencerenin sırası"
            } else {
                &x.mark
            },
        )
        .editor(edit(Editor::Text(Field::Arch(slot, ArchField::MarkNumber)))),
    );
    // The project's targets, none first; the mark's own marked.
    let refs = kentos_native_application::viewmarks::references_of(&doc.model);
    let own = refs
        .targets
        .iter()
        .find(|t| Some(&t.target) == x.target.as_ref());
    let now = match (&x.target, own) {
        (None, _) => "Yok".to_owned(),
        (Some(_), Some(t)) => t.name.clone(),
        (Some(_), None) => "Kayıp".to_owned(),
    };
    let mut targets = vec![pick(
        "Yok".into(),
        x.target.is_none(),
        op(ViewMarksOperation::Detach),
        None,
    )];
    for t in &refs.targets {
        targets.push(pick(
            t.name.clone(),
            Some(&t.target) == x.target.as_ref(),
            op(ViewMarksOperation::Retarget {
                target: t.target.clone(),
            }),
            None,
        ));
    }
    out.push(Row::text("Hedef", now.clone()).editor(edit(select(now, targets))));
    out.push(Row::text(
        "Yazısı",
        format!("{} / {}", x.words.top, x.words.bottom),
    ));
    if x.form == ViewMarkForm::Section {
        let side = if x.flip { "Sağa" } else { "Sola" };
        out.push(Row::text("Bakış", side).editor(edit(select(
            side.to_owned(),
            vec![
                pick(
                    "Sola".into(),
                    !x.flip,
                    op(ViewMarksOperation::Set(Box::new(ViewMarkChange {
                        flip: Some(false),
                        ..Default::default()
                    }))),
                    None,
                ),
                pick(
                    "Sağa".into(),
                    x.flip,
                    op(ViewMarksOperation::Set(Box::new(ViewMarkChange {
                        flip: Some(true),
                        ..Default::default()
                    }))),
                    None,
                ),
            ],
        ))));
    }
    out.push(
        Row::figure("Yazı yüksekliği", fixed(x.size(), 1))
            .unit("mm")
            .editor(edit(Editor::Number(Field::Arch(slot, ArchField::MarkSize)))),
    );
    if let Some(b) = x.broken {
        out.push(Row {
            warn: true,
            ..Row::text("Durum", b.words())
        });
    }
    out
}

/// A tag's rows: what it tags, its content and size.
pub(super) fn tag(e: &Entity, doc: &Document, slot: Slot, locked: bool) -> Vec<Row> {
    let Entity::Tag(t) = e else {
        return Vec::new();
    };
    let edit = |editor: Editor| (!locked).then_some(editor);
    let mut out = Vec::new();
    let x = &t.tag;
    let tag = |c: TagChange| Message::Cad(crate::cad::Event::Properties(Event::Tag(slot, c)));
    let target = doc.model.tag_target(&x.of);
    let of = match &target {
        Some(e) => crate::selecting::kind_title(e.kind()).to_owned(),
        None => "Yok".to_owned(),
    };
    out.push(Row::text("Nesnesi", of));
    let content = x.content.clone().unwrap_or_default().replace('\n', "\\n");
    out.push(
        Row::text(
            "Şablon",
            if content.is_empty() {
                "Türün".to_owned()
            } else {
                content
            },
        )
        .editor(edit(Editor::Text(Field::Arch(slot, ArchField::TagContent)))),
    );
    out.push(Row::text("Yazısı", x.text.replace('\n', " / ")));
    let shapes = TagShape::ALL
        .iter()
        .map(|&sh| {
            pick(
                sh.label().to_owned(),
                sh == x.shape,
                tag(TagChange {
                    shape: Some(sh),
                    ..Default::default()
                }),
                None,
            )
        })
        .collect();
    out.push(
        Row::text("Çerçeve", x.shape.label())
            .editor(edit(select(x.shape.label().to_owned(), shapes))),
    );
    out.push(
        Row::figure("Yazı yüksekliği", fixed(x.size(), 1))
            .unit("mm")
            .editor(edit(Editor::Number(Field::Arch(slot, ArchField::TagSize)))),
    );
    let lead = if x.leader { "Var" } else { "Yok" };
    out.push(Row::text("Kol", lead).editor(edit(select(
        lead.to_owned(),
        vec![
            pick(
                "Var".into(),
                x.leader,
                tag(TagChange {
                    leader: Some(true),
                    ..Default::default()
                }),
                None,
            ),
            pick(
                "Yok".into(),
                !x.leader,
                tag(TagChange {
                    leader: Some(false),
                    ..Default::default()
                }),
                None,
            ),
        ],
    ))));
    if let Some(b) = x.broken {
        out.push(Row {
            warn: true,
            ..Row::text("Durum", b.words())
        });
    }
    out
}
