//! Proje ayarları › Birim ve ölçek › Kalem kalınlıkları (usage review G30-27, docs/adr/9369): the project's named pens,
//! a name and a weight in millimetres each, as typed. Kaydet writes them through `cad.settings.set`: a pen kept by its
//! name with another weight takes the objects and layers at its old weight with it, in one undo step.

use super::*;
use kentos_commands::Pen;
use kentos_ui::widget::Banner;

/// A pen's row as typed.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Row {
    pub name: String,
    pub weight: String,
}

/// The rows of the project's pens.
pub(crate) fn rows(pens: &[Pen]) -> Vec<Row> {
    pens.iter()
        .map(|p| Row {
            name: p.name.clone(),
            weight: kentos_interaction::fixed(p.weight, 2).to_string(),
        })
        .collect()
}

/// The pens the rows give, or what to put right first (a row's weight that is not a number, then the pens' own rules).
pub(super) fn read(rows: &[Row]) -> Result<Vec<Pen>, String> {
    let mut pens = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let weight = crate::numbers::field_number_named(
            &row.weight,
            &format!("{}. kalemin kalınlığı", i + 1),
        )?
        .ok_or_else(|| format!("{}. kalemin kalınlığını milimetre olarak yazın.", i + 1))?;
        pens.push(Pen {
            name: row.name.trim().to_owned(),
            weight,
        });
    }
    match kentos_commands::pens_problem(&pens) {
        Some(why) => Err(format!("Kalem kalınlıkları: {why}.")),
        None => Ok(pens),
    }
}

/// What the drawing took from the pens' new weights, said after Kaydet; none when nothing followed.
pub(super) fn followed_words(out: &kentos_commands::SettingsChanged) -> Option<String> {
    if out.pen_objects == 0 && out.pen_layers == 0 && out.pen_locked == 0 {
        return None;
    }
    let mut words = format!(
        "Kalem kalınlıkları: {} nesne ve {} katman yeni kalınlığı aldı",
        out.pen_objects, out.pen_layers
    );
    if out.pen_locked > 0 {
        words.push_str(&format!(
            "; kilitli katmandaki {} nesne eski kalınlığında kaldı",
            out.pen_locked
        ));
    }
    words.push_str(". Geri al hepsini birlikte geri verir.");
    Some(words)
}

/// An edit of the rows.
#[derive(Debug, Clone)]
pub enum Edit {
    Name(usize, String),
    Weight(usize, String),
    Add,
    Remove(usize),
}

pub(super) fn edit(rows: &mut Vec<Row>, edit: Edit) {
    match edit {
        Edit::Name(i, text) => {
            if let Some(row) = rows.get_mut(i) {
                row.name = text;
            }
        }
        Edit::Weight(i, text) => {
            if let Some(row) = rows.get_mut(i) {
                row.weight = text;
            }
        }
        Edit::Add => rows.push(Row::default()),
        Edit::Remove(i) => {
            if i < rows.len() {
                rows.remove(i);
            }
        }
    }
}

/// The table: each pen's name and weight with its Kaldır, Kalem ekle, and what to put right.
pub(super) fn view(rows: &[Row]) -> Element<'_, Message> {
    let on = |e: Edit| event(Event::Pen(e));
    let mut table = Column::new().spacing(6);
    if !rows.is_empty() {
        table = table.push(
            row![
                container(label::caption("Kalem")).width(typography::scaled(220.0)),
                container(label::caption("Kalınlık (mm)")).width(typography::scaled(110.0)),
            ]
            .spacing(8),
        );
    }
    for (i, r) in rows.iter().enumerate() {
        table = table.push(
            row![
                container(
                    kentos_ui::widget::text_field("Ad (örneğin Kalın)", &r.name)
                        .on_input(move |t| on(Edit::Name(i, t)))
                )
                .width(typography::scaled(220.0)),
                container(
                    kentos_ui::widget::text_field("0.70", &r.weight)
                        .on_input(move |t| on(Edit::Weight(i, t)))
                )
                .width(typography::scaled(110.0)),
                words::secondary("Kaldır", Some(on(Edit::Remove(i)))),
            ]
            .spacing(8)
            .align_y(iced::Center),
        );
    }
    table = table.push(words::secondary("Kalem ekle", Some(on(Edit::Add))));
    let said: Element<'_, Message> = match read(rows) {
        Err(why) => Banner::error(why).into(),
        Ok(_) => label::caption(
            "Kalemler kalınlık listelerinde adlarıyla en üstte durur. Bir kalemin kalınlığı değişince o kalınlıktaki \
             nesneler ve katmanlar da yenisini alır (tek geri alma adımı); kilitli katmandaki nesne kalır.",
        )
        .into(),
    };
    table.push(said).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_rows_read_as_pens_or_say_what_to_put_right() {
        let row = |name: &str, weight: &str| Row {
            name: name.into(),
            weight: weight.into(),
        };
        assert_eq!(
            read(&[row(" Kalın ", "0,70"), row("İnce", "0.18")]),
            Ok(vec![
                Pen {
                    name: "Kalın".into(),
                    weight: 0.7
                },
                Pen {
                    name: "İnce".into(),
                    weight: 0.18
                }
            ])
        );
        assert_eq!(
            read(&[row("Kalın", "")]),
            Err("1. kalemin kalınlığını milimetre olarak yazın.".into())
        );
        assert_eq!(
            read(&[row("Kalın", "0.7"), row("kalın", "1")]),
            Err("Kalem kalınlıkları: “Kalın” adı iki kalemde var.".into())
        );
        let mut rows = rows(&[Pen {
            name: "Orta".into(),
            weight: 0.35,
        }]);
        assert_eq!(rows[0].weight, "0.35");
        edit(&mut rows, Edit::Add);
        edit(&mut rows, Edit::Remove(0));
        assert_eq!(rows, vec![Row::default()]);
    }
}
