//! The line weights every list offers (usage review G30-27, docs/adr/9369): the project's pens by name, the ISO 128
//! series, DXF's other weights under “Diğer kalınlıklar”, the weight in use when it is none of them, and “Diğer…” for a
//! typed one. The ribbon's Kalınlık, the layer menu, Öznitelikler and the dimension styles all take them from here.

use kentos_commands::Pen;
use kentos_commands::line_weights::{ISO_SERIES, dxf_weights, pen_of};
use kentos_ui::widget::Menu;

use super::weight_text;

/// The weights a list offers, in its order.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct WeightChoices {
    /// The project's pens, thinnest first: their names and weights.
    pub pens: Vec<(String, f64)>,
    /// The ISO 128 series, but a pen's weight.
    pub series: Vec<f64>,
    /// DXF's other weights, but a pen's.
    pub more: Vec<f64>,
    /// The weight in use when none of the above is it (a typed or an imported one).
    pub own: Option<f64>,
}

impl WeightChoices {
    pub(crate) fn of(pens: &[Pen], current: Option<f64>) -> Self {
        let mut named: Vec<(String, f64)> =
            pens.iter().map(|p| (p.name.clone(), p.weight)).collect();
        named.sort_by(|a, b| a.1.total_cmp(&b.1));
        let is_pen = |w: f64| named.iter().any(|(_, p)| *p == w);
        let series: Vec<f64> = ISO_SERIES.iter().copied().filter(|w| !is_pen(*w)).collect();
        let more: Vec<f64> = dxf_weights()
            .filter(|w| !is_pen(*w) && !ISO_SERIES.contains(w))
            .collect();
        let own = current.filter(|w| !is_pen(*w) && !series.contains(w) && !more.contains(w));
        Self {
            pens: named,
            series,
            more,
            own,
        }
    }

    /// Every weight in the list's order: pens, series, the one in use, the others.
    pub(crate) fn all(&self) -> Vec<f64> {
        self.pens
            .iter()
            .map(|(_, w)| *w)
            .chain(self.series.iter().copied())
            .chain(self.own)
            .chain(self.more.iter().copied())
            .collect()
    }
}

/// A weight as a list names it: “Orta · 0.35 mm” for a pen of the project, else “0.35 mm”.
pub(crate) fn weight_named(pens: &[Pen], weight: f64) -> String {
    match pen_of(pens, weight) {
        Some(pen) => format!("{} · {}", pen.name, weight_text(weight)),
        None => weight_text(weight),
    }
}

/// The weights as radio items of `menu` (after what the caller put first, “Katmana göre”): the pens, the series, the one
/// in use, “Diğer kalınlıklar” with DXF's others, and “Diğer…” when `other` is given.
pub(crate) fn weight_items<M: Clone>(
    mut menu: Menu<M>,
    pens: &[Pen],
    current: Option<f64>,
    set: impl Fn(f64) -> M,
    other: Option<M>,
) -> Menu<M> {
    let choices = WeightChoices::of(pens, current);
    let on = |w: f64| current == Some(w);
    if !choices.pens.is_empty() {
        menu = menu.header("Kalemler");
        for (_, w) in &choices.pens {
            menu = menu.radio(weight_named(pens, *w), on(*w), set(*w));
        }
        menu = menu.separator();
    }
    for w in choices.series.iter().copied().chain(choices.own) {
        menu = menu.radio(weight_text(w), on(w), set(w));
    }
    let more = choices.more.iter().fold(Menu::new(), |m, w| {
        m.radio(weight_text(*w), on(*w), set(*w))
    });
    menu = menu.submenu("Diğer kalınlıklar", more);
    if let Some(other) = other {
        menu = menu.separator().item("Diğer…", Some(other));
    }
    menu
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pen(name: &str, weight: f64) -> Pen {
        Pen {
            name: name.into(),
            weight,
        }
    }

    #[test]
    fn the_list_holds_the_pens_the_series_and_every_dxf_weight_once() {
        let pens = [pen("Kalın", 0.7), pen("İnce", 0.18)];
        let c = WeightChoices::of(&pens, Some(1.25));
        assert_eq!(c.pens, vec![("İnce".into(), 0.18), ("Kalın".into(), 0.7)]);
        assert_eq!(c.series, vec![0.13, 0.25, 0.35, 0.5, 1.0, 1.4, 2.0]);
        assert_eq!(c.own, Some(1.25));
        let all = c.all();
        // The 24 DXF weights once each, and the typed one.
        assert_eq!(all.len(), 25);
        for w in [1.0, 1.4, 2.0, 0.05, 2.11] {
            assert_eq!(all.iter().filter(|x| **x == w).count(), 1, "{w}");
        }
        assert_eq!(weight_named(&pens, 0.7), "Kalın · 0.70 mm");
        assert_eq!(weight_named(&pens, 1.4), "1.40 mm");
        assert_eq!(WeightChoices::of(&[], Some(0.35)).own, None);
    }
}
