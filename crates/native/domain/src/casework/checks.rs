//! The checks of a kitchen run's recipe before it is laid (casework.rs's `lay_casework`; plan/bakim.md BK-40): its
//! level, its ends and corners, its legs, its depth and its modules' settings. A refusal names the input's path.

use super::*;

/// What the checks hand on to the layout: the run's path and legs, its own modules' settings, the side its cabinets
/// stand on, its module width and its depth.
pub(super) struct Checked {
    pub pts: Vec<Vec2>,
    pub own: Vec<kentos_contracts::CaseworkModuleSetting>,
    pub left: bool,
    pub n: usize,
    pub frames: Vec<Frame>,
    pub module: f64,
    pub depth: f64,
}

impl Document {
    /// The recipe checked; its first fault refuses it.
    pub(super) fn casework_checks(&self, recipe: &CaseworkRun) -> Result<Checked, CaseworkStop> {
        let through = recipe.through.clone().unwrap_or_default();
        let pts = recipe.path();
        if let Some(level) = &recipe.level
            && !self
                .settings()
                .arch
                .as_ref()
                .is_some_and(|a| a.levels.iter().any(|l| &l.id == level))
        {
            return Err(invalid(
                format!("Mutfak dizisinin katı projede bulunamadı: {level}."),
                "level",
            ));
        }
        if recipe.filler_ends.len() > pts.len() - 1 {
            return Err(invalid(
                "Dolgu ucu yalnızca dizide bulunan kollar için seçilebilir.".into(),
                "fillerEnds",
            ));
        }
        let mut names: Vec<(String, String)> = vec![("from".into(), "Dizinin başının".into())];
        names.extend(
            (0..through.len()).map(|i| (format!("through[{i}]"), format!("{}. köşenin", i + 1))),
        );
        names.push(("to".into(), "Dizinin sonunun".into()));
        for (p, (path, whose)) in pts.iter().zip(&names) {
            for (axis, name, v) in [("x", "doğu (Y)", p.x), ("y", "kuzey (X)", p.y)] {
                if !v.is_finite() {
                    return Err(CaseworkStop {
                        code: codes::NOT_FINITE,
                        message: format!(
                            "{whose} {name} değeri sonlu bir sayı değil (NaN ya da sonsuz). Koordinatı sonlu bir sayıyla verin."
                        ),
                        path: format!("{path}.{axis}"),
                    });
                }
            }
        }
        for (v, what, path) in [
            (recipe.module, "Modül eni", "module"),
            (recipe.depth, "Tezgâh derinliği", "depth"),
        ] {
            if let Some(x) = v
                && !x.is_finite()
            {
                return Err(CaseworkStop {
                    code: codes::NOT_FINITE,
                    message: format!(
                        "{what} sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin."
                    ),
                    path: path.into(),
                });
            }
        }
        let own = recipe.per_module.clone().unwrap_or_default();
        for (i, m) in own.iter().enumerate() {
            if let Some(w) = m.width
                && !w.is_finite()
            {
                return Err(CaseworkStop {
                    code: codes::NOT_FINITE,
                    message:
                        "Modülün eni sonlu bir sayı değil (NaN ya da sonsuz). Sonlu bir sayı verin."
                            .into(),
                    path: format!("perModule[{i}].width"),
                });
            }
        }
        let left = recipe.side.unwrap_or_default() == CaseworkSide::Left;
        if through.len() > kentos_contracts::CASEWORK_CORNERS_MAX {
            return Err(invalid(
                "Dizi en çok iki köşelidir (U mutfak); köşeleri azaltın.".into(),
                "through",
            ));
        }
        let n = pts.len() - 1;
        let mut frames = Vec::with_capacity(n);
        for j in 0..n {
            match Frame::of(core_vec(pts[j]), core_vec(pts[j + 1]), left) {
                Some(f) => frames.push(f),
                None if n == 1 => {
                    return Err(invalid(
                    "Dizinin başı ile sonu aynı nokta; dolapların sırtının dayandığı çizgiyi verin.".into(),
                    "to",
                ));
                }
                None => {
                    return Err(invalid(
                        format!(
                            "{}. kolun başı ile sonu aynı nokta; kolun çizgisini verin.",
                            j + 1
                        ),
                        leg_path(j, n),
                    ));
                }
            }
        }
        let module = recipe.module.unwrap_or(DEFAULT_CASEWORK_MODULE);
        let depth = recipe.depth.unwrap_or(DEFAULT_CASEWORK_DEPTH);
        if !(DEPTHS.0 - 1e-9..=DEPTHS.1 + 1e-9).contains(&depth) {
            return Err(invalid(
                format!("Tezgâh derinliği {depth} m; 0,30 ile 1,20 m arasında olmalı."),
                "depth",
            ));
        }
        for k in 1..n {
            let (a, b) = (frames[k - 1].along, frames[k].along);
            let dot = a.x * b.x + a.y * b.y;
            let cross = a.x * b.y - a.y * b.x;
            if dot.abs() > 1e-6 {
                return Err(invalid(
                    format!("{k}. köşe dik değil; L ve U dizinin kolları dik birleşir."),
                    format!("through[{}]", k - 1),
                ));
            }
            if (cross > 0.0) != left {
                return Err(invalid(
                    format!(
                        "{k}. köşe dolapların öbür yanına dönüyor; köşe dolapların durduğu yana dönmeli."
                    ),
                    format!("through[{}]", k - 1),
                ));
            }
        }
        let mut seen = HashSet::new();
        for (i, m) in own.iter().enumerate() {
            if m.module < 1 {
                return Err(invalid(
                    "Modül numarası 1'den başlar.".into(),
                    format!("perModule[{i}].module"),
                ));
            }
            if !seen.insert(m.module) {
                return Err(invalid(
                    format!("{}. modülün ayarı iki kez verildi.", m.module),
                    format!("perModule[{i}].module"),
                ));
            }
        }
        Ok(Checked {
            pts,
            own,
            left,
            n,
            frames,
            module,
            depth,
        })
    }
}
