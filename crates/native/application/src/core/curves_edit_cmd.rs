//! `cad.curves.edit` v1 (docs/adr/0303, Eğriyi düzenle): a polyline or a NURBS curve edited by what changes, as one
//! undo step “Eğriyi düzenle”. The curve is the shared core's (`nurbs_build::through_z`, `through_tangents_z`,
//! `by_control_z`; `Nurbs::insert`, `tessellate_z`), written through `cad.entities.edit`'s `curveEdit` operation as
//! an `update`, so the object keeps its layer, look and data. The shared cases are
//! `fixtures/commands/v1/cad.curves.edit.json` and, the Zs, `cad.curves.edit.z.json`.
//!
//! A closed (periodic) curve keeps its first `degree` control points (and weights) wrapped after the last:
//! moving or weighing one moves or weighs its copy too, and its points are numbered without the copies.
//!
//! The points keep their Zs (docs/adr/9407 decision 25): a curve drawn again through its fit points passes each at its
//! Z (the moved one at its own, an added one on the curve at the curve's there and off it without), one built on its
//! control points keeps theirs, and a polyline made of a curve's points takes the curve's Z at each. Fit points with Zs
//! and without give no Z to solve: the input's `mixedDimensions` settles them, or the command asks.

use kentos_commands::{
    CommandResult, CurveEdit, CurvesEdit, EditOperation, EntitiesEdit, EntitiesEditPlan,
    EntitiesEdited, Entity, EntityEdit, EntityGeometry, MixedDimensions, NurbsEntity, PathEntity,
    Vec2,
};
use kentos_domain::Document;
use kentos_geometry_core::Vec2 as CoreVec2;
use kentos_geometry_core::geom::nurbs::{OwnedNurbs, WithZs};
use kentos_geometry_core::geom::nurbs_build::{self, BuildError};

use crate::ExecutionContext;
use crate::break_join::{Checked, Ties, execute_with, plan_with, validate_with};
use crate::checks::{self, Stop, error, is_uid_text};
use crate::codes;

/// The default degree of a curve made from a polyline: cubic.
const DEGREE: u32 = 3;

fn refuse(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.into())))
}

fn core(p: &Vec2) -> CoreVec2 {
    CoreVec2::new(p.x, p.y)
}

fn back(p: &CoreVec2) -> Vec2 {
    Vec2 { x: p.x, y: p.y }
}

/// The edit's own numbers, in its fields' order.
fn check_numbers(edit: &CurveEdit) -> Result<(), Stop> {
    let point = |p: &Vec2, path: &str| checks::point(*p, "Noktanın", path);
    match edit {
        CurveEdit::AddFit { at, .. }
        | CurveEdit::MoveFit { at, .. }
        | CurveEdit::MoveControl { at, .. } => point(at, "edit.at"),
        CurveEdit::Tangents { start, end } => {
            if let Some(s) = start {
                point(s, "edit.start")?;
            }
            if let Some(e) = end {
                point(e, "edit.end")?;
            }
            Ok(())
        }
        CurveEdit::Weight { weight, .. } => {
            checks::finite(
                *weight,
                "Ağırlık",
                "Ağırlığı sonlu bir sayıyla verin.",
                "edit.weight",
            )?;
            if *weight <= 0.0 {
                return Err(refuse(
                    codes::INVALID_WEIGHT,
                    "Ağırlık sıfırdan büyük olmalı. Başka bir ağırlık verin.",
                    "edit.weight",
                ));
            }
            Ok(())
        }
        CurveEdit::InsertKnot { at } => {
            checks::finite(*at, "Düğüm", "Düğümü sonlu bir sayıyla verin.", "edit.at")
        }
        CurveEdit::ToPolyline { tolerance } => {
            checks::finite(
                *tolerance,
                "Tolerans",
                "Toleransı sonlu bir sayıyla verin.",
                "edit.tolerance",
            )?;
            if *tolerance <= 0.0 {
                return Err(refuse(
                    codes::INVALID_TOLERANCE,
                    "Tolerans sıfırdan büyük olmalı. Başka bir tolerans verin.",
                    "edit.tolerance",
                ));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// A refusal for an edit this kind does not take.
fn not_for(message: &str) -> Stop {
    refuse(codes::EDIT_NOT_APPLICABLE, message, "edit")
}

/// The curve a build gives, or its refusal.
fn built<T>(result: Result<T, BuildError>, path: &str) -> Result<T, Stop> {
    result.map_err(|e| match e {
        BuildError::Coincident(i) => refuse(
            codes::COINCIDENT_POINTS,
            format!(
                "{}. ve {}. nokta aynı yerde; eğri her noktadan bir kez geçer. Noktalardan birini taşıyın ya da çıkarın.",
                i + 1,
                i + 2
            ),
            path,
        ),
        BuildError::Invalid(why) => refuse(codes::INVALID_NURBS, why, path),
    })
}

/// Points a curve is drawn through, each with its Z where it has one.
struct Fit {
    pts: Vec<Vec2>,
    zs: Vec<Option<f64>>,
}

/// How the edit settles fit points with Zs and without (docs/adr/9407 decision 25): the input's choice, the project's
/// working elevation and the curve asked about.
struct Settle<'a> {
    how: Option<MixedDimensions>,
    level: f64,
    uid: &'a str,
}

/// Zs as an object holds them (docs/adr/0142): none when no point has one.
fn held(zs: Vec<Option<f64>>) -> Option<Vec<Option<f64>>> {
    zs.iter().any(Option::is_some).then_some(zs)
}

/// A curve the core built in plan, its control points without Zs.
fn plan(curve: OwnedNurbs) -> WithZs {
    let zs = vec![None; curve.ctrl.len()];
    WithZs { curve, zs }
}

/// A NURBS geometry from a curve the core built with its control points' Zs and, drawn through fit points, theirs
/// (docs/adr/9407 decision 25). A geometry without Zs from a curve with them is in plan: the edit says so
/// (`elevation_lost`, decision 18).
fn nurbs_geometry(
    c: WithZs,
    closed: bool,
    fit: Option<Fit>,
    tangents: Option<[Option<Vec2>; 2]>,
) -> EntityGeometry {
    let (fit, fit_zs) = match fit {
        Some(f) => (Some(f.pts), held(f.zs)),
        None => (None, None),
    };
    EntityGeometry::Nurbs {
        degree: c.curve.degree as u32,
        ctrl: c.curve.ctrl.iter().map(back).collect(),
        knots: c.curve.knots,
        weights: c.curve.weights,
        closed,
        periodic: closed,
        fit,
        tangents,
        fit_tolerance: None,
        zs: held(c.zs),
        fit_zs,
    }
}

/// The Zs of a curve's first `count` control points (its drawn ones), none each when it has none.
fn drawn_zs(c: &NurbsEntity, count: usize) -> Vec<Option<f64>> {
    match &c.zs {
        Some(zs) => zs[..count].to_vec(),
        None => vec![None; count],
    }
}

/// The Zs a curve is drawn through (docs/adr/9407 decision 25): all the points', or none when no point has one. Some
/// with and some without give no Z to solve: the ones without take the working elevation (`work`), or the curve is in
/// plan (`drop`; the edit says what it lost, `elevation_lost`); without a choice the command asks.
fn settled(zs: &[Option<f64>], s: &Settle) -> Result<Option<Vec<f64>>, Stop> {
    let with = zs.iter().filter(|z| z.is_some()).count();
    if with == 0 {
        return Ok(None);
    }
    match s.how {
        _ if with == zs.len() => Ok(Some(zs.iter().flatten().copied().collect())),
        Some(MixedDimensions::Work) => Ok(Some(zs.iter().map(|z| z.unwrap_or(s.level)).collect())),
        Some(MixedDimensions::Drop) => Ok(None),
        None => Err(crate::mixed_dimensions::asked(s.uid, s.level)),
    }
}

/// The curve as it is: its numbers for the core.
fn owned(n: &NurbsEntity) -> OwnedNurbs {
    OwnedNurbs {
        degree: n.degree as usize,
        ctrl: n.ctrl.iter().map(core).collect(),
        knots: n.knots.clone(),
        weights: n.weights.clone(),
    }
}

/// A NURBS curve's control points as drawn: a closed one's without its wrapped copies.
fn drawn(n: &NurbsEntity) -> usize {
    if n.closed && n.periodic {
        n.ctrl.len().saturating_sub(n.degree as usize)
    } else {
        n.ctrl.len()
    }
}

/// A polyline's geometry as it is, with `closed` and `bulges` given.
fn polyline(p: &PathEntity, closed: bool, bulges: Option<Vec<f64>>) -> EntityGeometry {
    EntityGeometry::Polyline {
        pts: p.pts.clone(),
        bulges,
        zs: p.zs.clone(),
        ms: p.ms.clone(),
        parts: None,
        closed,
        widths: p.widths.clone(),
    }
}

/// The fit points drawn again through, with the tangents an open curve keeps, each at its Z ([`settled`]).
fn refit(
    fit: Fit,
    degree: u32,
    closed: bool,
    tangents: Option<[Option<Vec2>; 2]>,
    path: &str,
    settle: &Settle,
) -> Result<EntityGeometry, Stop> {
    let pts: Vec<CoreVec2> = fit.pts.iter().map(core).collect();
    let [start, end] = tangents.unwrap_or([None, None]);
    let (start, end) = (start.map(|v| core(&v)), end.map(|v| core(&v)));
    let d = degree as usize;
    let build = |zs: Option<&[f64]>| {
        built(
            match (closed, zs) {
                (true, None) => nurbs_build::through(&pts, d, true).map(plan),
                (true, Some(zs)) => nurbs_build::through_z(&pts, zs, d, true),
                (false, None) => nurbs_build::through_tangents(&pts, d, start, end).map(plan),
                (false, Some(zs)) => nurbs_build::through_tangents_z(&pts, zs, d, start, end),
            },
            path,
        )
    };
    let zs = match settled(&fit.zs, settle) {
        Ok(zs) => zs,
        Err(ask) => {
            // The curve's own refusals come first: the question is the write's.
            build(None)?;
            return Err(ask);
        }
    };
    let curve = build(zs.as_deref())?;
    // A closed curve's last fit point at its first's place is its first, its Z with it.
    let n = if closed {
        nurbs_build::closed_fit(&pts).len()
    } else {
        pts.len()
    };
    let kept = Fit {
        zs: match &zs {
            Some(zs) => zs[..n].iter().copied().map(Some).collect(),
            None => vec![None; n],
        },
        pts: fit.pts[..n].to_vec(),
    };
    let tangents = tangents.filter(|t| !closed && (t[0].is_some() || t[1].is_some()));
    Ok(nurbs_geometry(curve, closed, Some(kept), tangents))
}

fn index_check(index: u32, count: usize, what: &str) -> Result<usize, Stop> {
    let i = index as usize;
    if i >= count {
        return Err(refuse(
            codes::INVALID_INDEX,
            format!(
                "Eğrinin {count} {what} var; {index} numaralısı yok. 0 ile {} arasında bir numara verin.",
                count.saturating_sub(1)
            ),
            "edit.index",
        ));
    }
    Ok(i)
}

/// A polyline's edit.
fn polyline_edit(
    p: &PathEntity,
    edit: &CurveEdit,
    settle: &Settle,
) -> Result<EntityGeometry, Stop> {
    if p.parts.as_ref().is_some_and(|parts| !parts.is_empty()) {
        return Err(refuse(
            codes::MULTI_PART,
            "Çok parçalı çoklu çizgi düzenlenmez; önce Parçalara ayır.",
            "uid",
        ));
    }
    let n = p.pts.len();
    match edit {
        CurveEdit::Close => {
            if p.closed {
                return Err(not_for("Çoklu çizgi zaten kapalı."));
            }
            if n < 3 {
                return Err(refuse(
                    codes::TOO_FEW_POINTS,
                    "Kapanan çoklu çizginin en az üç köşesi olmalı.",
                    "uid",
                ));
            }
            Ok(polyline(p, true, p.bulges.clone()))
        }
        CurveEdit::Open => {
            if !p.closed {
                return Err(not_for("Çoklu çizgi zaten açık."));
            }
            // The closing edge's bulge goes with it.
            let bulges = p.bulges.clone().map(|mut b| {
                if b.len() >= n && n > 0 {
                    b[n - 1] = 0.0;
                }
                b
            });
            let mut g = polyline(p, false, bulges);
            if let EntityGeometry::Polyline {
                widths: Some(w), ..
            } = &mut g
                && w.len() == n
                && let Some(last) = w.last_mut()
            {
                *last = [0.0, 0.0];
            }
            Ok(g)
        }
        CurveEdit::Decurve => {
            if !p
                .bulges
                .as_ref()
                .is_some_and(|b| b.iter().any(|x| *x != 0.0))
            {
                return Err(not_for("Çoklu çizginin yay kenarı yok; zaten düz."));
            }
            Ok(polyline(p, p.closed, None))
        }
        CurveEdit::ToSpline { degree, through } => {
            if p.space_separator.is_some() {
                return Err(not_for(
                    "Mahal ayırıcı NURBS eğrisine çevrilemez; önce ayırıcı rolünü kaldırın.",
                ));
            }
            let degree = degree.unwrap_or(DEGREE);
            if !(1..=nurbs_build::MAX_DEGREE as u32).contains(&degree) {
                return Err(refuse(
                    codes::INVALID_NURBS,
                    format!(
                        "Derece {degree}; 1 ile {} arasında olmalı.",
                        nurbs_build::MAX_DEGREE
                    ),
                    "edit.degree",
                ));
            }
            // The vertices with their Zs: the fit points, or the control points.
            let zs = p.zs.clone().unwrap_or_else(|| vec![None; n]);
            if *through {
                let fit = Fit {
                    pts: p.pts.clone(),
                    zs,
                };
                refit(fit, degree, p.closed, None, "edit", settle)
            } else {
                let pts: Vec<CoreVec2> = p.pts.iter().map(core).collect();
                let p_degree = nurbs_build::fit_degree(degree as usize, n);
                let curve = built(
                    nurbs_build::by_control_z(p_degree, &pts, &zs, None, p.closed),
                    "edit",
                )?;
                Ok(nurbs_geometry(curve, p.closed, None, None))
            }
        }
        _ => Err(not_for(
            "Çoklu çizgide Kapat, Aç, Düzleştir ve Eğriye çevir yapılır; nokta ve düğüm düzenlemeleri NURBS eğrisinindir.",
        )),
    }
}

/// A NURBS curve's edit.
fn nurbs_edit(c: &NurbsEntity, edit: &CurveEdit, settle: &Settle) -> Result<EntityGeometry, Stop> {
    let p = c.degree as usize;
    // The fit points with their Zs, none each when they have none.
    let fit_of = || {
        let pts = c.fit.clone().ok_or_else(|| {
            refuse(
                codes::NO_FIT_POINTS,
                "Eğrinin geçiş noktası yok: denetim noktalarıyla çizilmiş ya da denetim noktası düzenlenmiş. Denetim noktası düzenlemelerini kullanın.",
                "edit",
            )
        })?;
        let zs = c.fit_zs.clone().unwrap_or_else(|| vec![None; pts.len()]);
        Ok::<Fit, Stop>(Fit { pts, zs })
    };
    match edit {
        CurveEdit::Close | CurveEdit::Open => {
            let closing = matches!(edit, CurveEdit::Close);
            if c.closed == closing {
                return Err(not_for(if closing {
                    "Eğri zaten kapalı."
                } else {
                    "Eğri zaten açık."
                }));
            }
            if c.fit.is_some() {
                return refit(
                    fit_of()?,
                    c.degree,
                    closing,
                    if closing { None } else { c.tangents },
                    "edit",
                    settle,
                );
            }
            let count = drawn(c);
            let ctrl: Vec<CoreVec2> = c.ctrl[..count].iter().map(core).collect();
            let weights = c.weights.as_ref().map(|w| w[..count].to_vec());
            let curve = built(
                nurbs_build::by_control_z(
                    p,
                    &ctrl,
                    &drawn_zs(c, count),
                    weights.as_deref(),
                    closing,
                ),
                "edit",
            )?;
            Ok(nurbs_geometry(curve, closing, None, None))
        }
        CurveEdit::AddFit { index, at } => {
            let mut fit = fit_of()?;
            if *index as usize > fit.pts.len() {
                return Err(refuse(
                    codes::INVALID_INDEX,
                    format!(
                        "Yeni geçiş noktası 0 ile {} arasındaki bir yere eklenir; {index} numaralı yer yok.",
                        fit.pts.len()
                    ),
                    "edit.index",
                ));
            }
            // Put on the curve, the new point takes the curve's Z there; off it, none (docs/adr/9407 decisions 8 and
            // 25). Fit points without Zs draw the curve in plan whatever it is.
            let z = if fit.zs.iter().any(Option::is_some) {
                let zs = c.zs.as_deref().unwrap_or_default();
                owned(c).view().z_put_on(zs, core(at))
            } else {
                None
            };
            fit.pts.insert(*index as usize, *at);
            fit.zs.insert(*index as usize, z);
            refit(fit, c.degree, c.closed, c.tangents, "edit.at", settle)
        }
        CurveEdit::MoveFit { index, at } => {
            // The moved point keeps its Z (docs/adr/9407 decision 11).
            let mut fit = fit_of()?;
            let i = index_check(*index, fit.pts.len(), "geçiş noktası")?;
            fit.pts[i] = *at;
            refit(fit, c.degree, c.closed, c.tangents, "edit.at", settle)
        }
        CurveEdit::RemoveFit { index } => {
            let mut fit = fit_of()?;
            let i = index_check(*index, fit.pts.len(), "geçiş noktası")?;
            fit.pts.remove(i);
            fit.zs.remove(i);
            refit(fit, c.degree, c.closed, c.tangents, "edit.index", settle)
        }
        CurveEdit::Tangents { start, end } => {
            let fit = fit_of()?;
            if c.closed {
                return Err(not_for("Kapalı eğrinin uç teğeti olmaz; önce Aç."));
            }
            refit(fit, c.degree, false, Some([*start, *end]), "edit", settle)
        }
        CurveEdit::MoveControl { index, at } => {
            let count = drawn(c);
            let i = index_check(*index, count, "denetim noktası")?;
            let mut ctrl = c.ctrl.clone();
            ctrl[i] = *at;
            if count < ctrl.len() && i < ctrl.len() - count {
                ctrl[i + count] = *at;
            }
            Ok(EntityGeometry::Nurbs {
                degree: c.degree,
                ctrl,
                knots: c.knots.clone(),
                weights: c.weights.clone(),
                closed: c.closed,
                periodic: c.periodic,
                fit: None,
                tangents: None,
                fit_tolerance: None,
                // The same control points: each keeps its Z, the moved one too (docs/adr/9407 decision 11).
                zs: c.zs.clone(),
                fit_zs: None,
            })
        }
        CurveEdit::Weight { index, weight } => {
            let count = drawn(c);
            let i = index_check(*index, count, "denetim noktası")?;
            let mut w = c.weights.clone().unwrap_or_else(|| vec![1.0; c.ctrl.len()]);
            w[i] = *weight;
            if count < w.len() && i < w.len() - count {
                w[i + count] = *weight;
            }
            let weights = w.iter().any(|x| *x != 1.0).then_some(w);
            Ok(EntityGeometry::Nurbs {
                degree: c.degree,
                ctrl: c.ctrl.clone(),
                knots: c.knots.clone(),
                weights,
                closed: c.closed,
                periodic: c.periodic,
                fit: None,
                tangents: None,
                fit_tolerance: None,
                zs: c.zs.clone(),
                fit_zs: None,
            })
        }
        CurveEdit::RemoveControl { index } => {
            let count = drawn(c);
            let i = index_check(*index, count, "denetim noktası")?;
            let mut ctrl: Vec<CoreVec2> = c.ctrl[..count].iter().map(core).collect();
            ctrl.remove(i);
            // The others keep their Zs.
            let mut zs = drawn_zs(c, count);
            zs.remove(i);
            let weights = c.weights.as_ref().map(|w| {
                let mut w = w[..count].to_vec();
                w.remove(i);
                w
            });
            let least = if c.closed { p.max(3) } else { p + 1 };
            if ctrl.len() < least {
                return Err(refuse(
                    codes::TOO_FEW_POINTS,
                    format!(
                        "{}. dereceden {} eğrinin en az {least} denetim noktası olmalı; silinirse {} kalır.",
                        p,
                        if c.closed { "kapalı" } else { "açık" },
                        ctrl.len()
                    ),
                    "edit.index",
                ));
            }
            let curve = built(
                nurbs_build::by_control_z(p, &ctrl, &zs, weights.as_deref(), c.closed),
                "edit.index",
            )?;
            Ok(nurbs_geometry(curve, c.closed, None, None))
        }
        CurveEdit::InsertKnot { at } => {
            if c.closed {
                return Err(refuse(
                    codes::INVALID_KNOT,
                    "Kapalı eğriye düğüm eklenmez; önce Aç.",
                    "edit.at",
                ));
            }
            let curve = owned(c);
            let (u0, u1) = curve.view().domain();
            let s = c.knots.iter().filter(|k| **k == *at).count();
            if !(*at > u0 && *at < u1) || s >= p {
                return Err(refuse(
                    codes::INVALID_KNOT,
                    format!(
                        "Düğüm eğrinin aralığının içinde ({u0} ile {u1} arasında) ve orada {p} kereden az olmalı."
                    ),
                    "edit.at",
                ));
            }
            // The curve in space as it was (docs/adr/9407 decisions 23 and 24).
            let more = curve
                .view()
                .insert(c.zs.as_deref().unwrap_or_default(), *at, 1);
            Ok(nurbs_geometry(more, false, None, None))
        }
        CurveEdit::ToPolyline { tolerance } => {
            // Each point at the curve's Z there, every chord within the tolerance of the curve in space
            // (docs/adr/9407 decision 21).
            let curve = owned(c);
            let mut points = curve
                .view()
                .tessellate_z(c.zs.as_deref().unwrap_or_default(), *tolerance);
            // A closed curve ends where it starts: its last point is its first.
            if c.closed && points.len() > 1 {
                points.pop();
            }
            let (pts, zs): (Vec<Vec2>, Vec<Option<f64>>) =
                points.iter().map(|(q, z)| (back(q), *z)).unzip();
            Ok(EntityGeometry::Polyline {
                pts,
                bulges: None,
                zs: held(zs),
                ms: None,
                parts: None,
                closed: c.closed,
                widths: None,
            })
        }
        _ => Err(not_for(
            "NURBS eğrisinde Düzleştir ve Eğriye çevir yapılmaz; onlar çoklu çizginin.",
        )),
    }
}

/// The checks in the contract's order, and the edit.
fn check(doc: &Document, input: &CurvesEdit) -> Result<Checked, Stop> {
    if !is_uid_text(&input.uid) {
        return Err(refuse(
            codes::INVALID_UID,
            format!(
                "“{}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın.",
                input.uid
            ),
            "uid",
        ));
    }
    check_numbers(&input.edit)?;
    checks::revision(doc, input.expected_revision.as_deref())?;
    let uids = [input.uid.clone()];
    // One object: its refusals are said at `uid`.
    let at_uid = |stop: Stop| {
        let mut e = stop.into_error();
        e.path = Some("uid".into());
        Stop::failed(e)
    };
    let found = checks::named(doc, &uids).map_err(at_uid)?;
    let (open, _) = checks::skip_locked(doc, found).map_err(at_uid)?;
    let Some((_, _, e, _)) = open.into_iter().next() else {
        return Err(not_for("Düzenlenecek eğri yok."));
    };
    let settle = Settle {
        how: input.mixed_dimensions,
        level: doc.settings().working_elevation(),
        uid: &input.uid,
    };
    let geometry = match e {
        Entity::Polyline(p) => polyline_edit(p, &input.edit, &settle)?,
        Entity::Nurbs(c) => nurbs_edit(c, &input.edit, &settle)?,
        _ => {
            return Err(refuse(
                codes::NOT_A_CURVE,
                "Eğriyi düzenle çoklu çizgide ve NURBS eğrisinde çalışır. Bir çoklu çizgi ya da NURBS eğrisi verin.",
                "uid",
            ));
        }
    };
    Ok((
        EntitiesEdit {
            operation: EditOperation::CurveEdit,
            changes: vec![EntityEdit::Update {
                uid: input.uid.clone(),
                geometry,
            }],
            mixed_dimensions: input.mixed_dimensions,
            expected_revision: None,
        },
        Vec::new(),
        Ties::default(),
    ))
}

/// `cad.curves.edit` v1: Eğriyi düzenle.
pub mod curves_edit {
    use super::*;

    pub fn validate(cx: &ExecutionContext<'_>, input: &CurvesEdit) -> CommandResult<()> {
        validate_with(check(cx.doc, input))
    }

    pub fn plan(cx: &ExecutionContext<'_>, input: &CurvesEdit) -> CommandResult<EntitiesEditPlan> {
        plan_in(cx.doc, input)
    }

    /// [`plan`] over the document alone (the tool's preview).
    pub fn plan_in(doc: &Document, input: &CurvesEdit) -> CommandResult<EntitiesEditPlan> {
        plan_with(doc, check(doc, input))
    }

    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: CurvesEdit,
    ) -> CommandResult<EntitiesEdited> {
        crate::call::recorded(
            cx,
            kentos_commands::CAD_CURVES_EDIT,
            kentos_commands::CAD_CURVES_EDIT_VERSION,
            input,
            |cx, input| {
                let checked = check(cx.doc, &input);
                execute_with(cx, checked)
            },
        )
    }
}
