//! An edit's geometry checked (edit.rs re-exports it).

use super::*;

/// The `i`-th geometry of the input's `list` (`changes`; `objects` of
/// `cad.entities.create`): enough points for its kind, a text that is not
/// empty or only white space, every number finite, a positive radius.
/// `whose` names it in a message: “değişikliğin”.
pub(crate) fn check_geometry(
    g: &EntityGeometry,
    list: &str,
    i: usize,
    whose: &str,
) -> Result<(), Stop> {
    let at = |field: &str| Some(format!("{list}[{i}].geometry{field}"));
    match g {
        EntityGeometry::Polyline { pts, .. } if pts.len() < 2 => {
            return Err(Stop::failed(error(
                codes::TOO_FEW_POINTS,
                format!(
                    "Çoklu çizginin en az 2 noktası olmalı; {} nokta verildi. Eksik noktaları ekleyin.",
                    pts.len()
                ),
                at(".pts"),
            )));
        }
        // A multi-part polyline's other parts are paths as its own is, without holes (docs/adr/0174).
        EntityGeometry::Polyline {
            parts: Some(parts), ..
        } => {
            for (k, part) in parts.iter().enumerate() {
                if part.pts.len() < 2 {
                    return Err(Stop::failed(error(
                        codes::TOO_FEW_POINTS,
                        format!(
                            "{}. parçanın en az 2 noktası olmalı; {} nokta verildi. Eksik noktaları ekleyin ya da parçayı çıkarın.",
                            k + 2,
                            part.pts.len()
                        ),
                        at(&format!(".parts[{k}].pts")),
                    )));
                }
                if part.holes.is_some() {
                    return Err(Stop::failed(error(
                        codes::PART_HOLES,
                        format!(
                            "Çoklu çizginin {}. parçasının deliği olamaz; delik yalnız kapalı alanda olur. Deliği çıkarın.",
                            k + 2
                        ),
                        at(&format!(".parts[{k}].holes")),
                    )));
                }
            }
        }
        EntityGeometry::Polygon {
            pts,
            bulges,
            holes,
            parts,
            ..
        } => {
            if !ring_closes(pts.len(), bulges.as_deref()) {
                return Err(Stop::failed(error(
                    codes::TOO_FEW_CORNERS,
                    format!(
                        "Kapalı alanın en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin.",
                        pts.len()
                    ),
                    at(".pts"),
                )));
            }
            for (h, ring) in holes.iter().flatten().enumerate() {
                if !ring_closes(ring.pts.len(), ring.bulges.as_deref()) {
                    return Err(Stop::failed(error(
                        codes::TOO_FEW_CORNERS,
                        format!(
                            "{}. deliğin en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın.",
                            h + 1,
                            ring.pts.len()
                        ),
                        at(&format!(".holes[{h}].pts")),
                    )));
                }
            }
            // A multi-part area's other parts close as its own ring does (docs/adr/0143).
            for (k, part) in parts.iter().flatten().enumerate() {
                if !ring_closes(part.pts.len(), part.bulges.as_deref()) {
                    return Err(Stop::failed(error(
                        codes::TOO_FEW_CORNERS,
                        format!(
                            "{}. parçanın en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin ya da parçayı çıkarın.",
                            k + 2,
                            part.pts.len()
                        ),
                        at(&format!(".parts[{k}].pts")),
                    )));
                }
                for (h, ring) in part.holes.iter().flatten().enumerate() {
                    if !ring_closes(ring.pts.len(), ring.bulges.as_deref()) {
                        return Err(Stop::failed(error(
                            codes::TOO_FEW_CORNERS,
                            format!(
                                "{}. parçanın {}. deliğinin en az 3 köşesi olmalı (kenarlarından biri yaysa 2); {} köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın.",
                                k + 2,
                                h + 1,
                                ring.pts.len()
                            ),
                            at(&format!(".parts[{k}].holes[{h}].pts")),
                        )));
                    }
                }
            }
        }
        EntityGeometry::Hatch {
            ring,
            holes,
            pattern,
            assoc,
            boundary,
            ..
        } => {
            // Its pattern's own fields within their bounds, its tie's too (docs/adr/0186 §1, §6); a
            // number that is not finite is said as such below (`not_finite`).
            if finite(g)
                && let Some((field, words)) = pattern
                    .problem()
                    .or_else(|| assoc.as_ref().and_then(HatchAssoc::problem))
            {
                return Err(Stop::failed(error(
                    codes::INVALID_HATCH,
                    words,
                    at(&format!(".{field}")),
                )));
            }
            // Its exact boundary in the contract's form, its curves ending at its points (docs/adr/0328 §1); the
            // ring is then drawn from it.
            if let Some(b) = boundary {
                let words = kentos_commands::boundary_problem(b).or_else(|| {
                    kentos_domain::hatch_boundaries::drawn(b)
                        .is_none()
                        .then(|| "Tarama sınırının eğrileri kenarlarının uçlarında başlayıp bitmiyor ya da sınır bir alan kapatmıyor.".to_owned())
                });
                if let Some(words) = words {
                    return Err(Stop::failed(error(
                        codes::INVALID_HATCH,
                        words,
                        at(".boundary"),
                    )));
                }
            }
            if boundary.is_none() && ring.len() < 3 {
                return Err(Stop::failed(error(
                    codes::TOO_FEW_CORNERS,
                    format!(
                        "Taramanın en az 3 köşesi olmalı; {} köşe verildi. Eksik köşeleri ekleyin.",
                        ring.len()
                    ),
                    at(".ring"),
                )));
            }
            for (h, hole) in holes.iter().flatten().enumerate() {
                if hole.len() < 3 {
                    return Err(Stop::failed(error(
                        codes::TOO_FEW_CORNERS,
                        format!(
                            "{}. deliğin en az 3 köşesi olmalı; {} köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın.",
                            h + 1,
                            hole.len()
                        ),
                        at(&format!(".holes[{h}]")),
                    )));
                }
            }
        }
        // A dimension's text is not checked: an empty one shows the measured value.
        EntityGeometry::Text { text, .. } if is_blank(text) => {
            return Err(Stop::failed(error(
                codes::EMPTY_TEXT,
                "Yazının metni boş olamaz; yalnız boşluktan oluşan metin de boştur. Yazıya bir metin verin.".into(),
                at(".text"),
            )));
        }
        // A leader (docs/adr/0146 §1): its tip and one vertex more; no note is the field's absence.
        EntityGeometry::Leader { pts, .. } if pts.len() < 2 => {
            return Err(Stop::failed(error(
                codes::TOO_FEW_POINTS,
                format!(
                    "Kılavuzun en az 2 köşesi olmalı; {} köşe verildi. Okun ucunu ve en az bir köşe daha verin.",
                    pts.len()
                ),
                at(".pts"),
            )));
        }
        EntityGeometry::Leader {
            text: Some(text), ..
        } if is_blank(text) => {
            return Err(Stop::failed(error(
                codes::EMPTY_TEXT,
                "Kılavuzun notu boş olamaz; yalnız boşluktan oluşan not da boştur. Notu yazın ya da notsuz kılavuz için alanı kaldırın.".into(),
                at(".text"),
            )));
        }
        _ => {}
    }
    // A NURBS curve's fit points' Zs without its fit points (docs/adr/9407 decision 18): the wire refuses them too.
    if let EntityGeometry::Nurbs {
        fit: None,
        fit_zs: Some(_),
        ..
    } = g
    {
        return Err(Stop::failed(error(
            codes::INVALID_ELEVATIONS,
            kentos_commands::FIT_ZS_ALONE.into(),
            at(".fitZs"),
        )));
    }
    // Elevations as written (docs/adr/0142): one for each vertex.
    for (zs, n, path) in written_elevations(g) {
        if zs.len() != n {
            return Err(Stop::failed(error(
                codes::INVALID_ELEVATIONS,
                format!(
                    "Kotların sayısı köşelerin sayısıyla aynı olmalı; {n} köşeye {} kot verildi. Her köşeye bir kot verin; kotsuz köşeye null.",
                    zs.len()
                ),
                at(&path),
            )));
        }
    }
    // Measures as written (docs/adr/0224 §2): a route's, one for each vertex; an area has none.
    if let EntityGeometry::Polygon { parts, .. } = g
        && let Some(k) = parts.iter().flatten().position(|q| q.ms.is_some())
    {
        return Err(Stop::failed(error(
            codes::INVALID_MEASURES,
            "Kapalı alanın ölçüsü (M) olamaz; ölçü yalnız çizginin ve çoklu çizginin köşelerinde olur. Parçanın ölçülerini kaldırın.".into(),
            at(&format!(".parts[{k}].ms")),
        )));
    }
    for (ms, n, path) in written_measures(g) {
        if ms.len() != n {
            return Err(Stop::failed(error(
                codes::INVALID_MEASURES,
                format!(
                    "Ölçülerin sayısı köşelerin sayısıyla aynı olmalı; {n} köşeye {} ölçü verildi. Her köşeye bir ölçü verin; ölçüsüz köşeye null.",
                    ms.len()
                ),
                at(&path),
            )));
        }
    }
    if !finite(g) {
        return Err(Stop::failed(error(
            codes::NOT_FINITE,
            format!(
                "{}. {whose} geometrisinde sonlu olmayan bir değer var (NaN ya da sonsuz). Geometriyi sonlu sayılarla verin.",
                i + 1
            ),
            at(""),
        )));
    }
    // A closed and a wide polyline's rules (docs/adr/0258); widths all 0 are none.
    if let EntityGeometry::Polyline {
        pts,
        closed,
        widths,
        parts,
        ..
    } = g
    {
        let given = widths
            .as_deref()
            .filter(|w| w.iter().any(|[a, b]| *a != 0.0 || *b != 0.0));
        if let Some(why) =
            kentos_commands::path_extras_problem(pts.len(), *closed, given, parts.is_some(), false)
        {
            return Err(Stop::failed(error(
                codes::INVALID_POLYLINE,
                why,
                at(if given.is_some() {
                    ".widths"
                } else {
                    ".closed"
                }),
            )));
        }
    }
    // A NURBS curve's numbers make a curve (docs/adr/0259 §1).
    if let EntityGeometry::Nurbs {
        degree,
        ctrl,
        knots,
        weights,
        fit,
        fit_tolerance,
        ..
    } = g
        && let Some(why) = kentos_commands::nurbs_problem(
            *degree,
            ctrl,
            knots,
            weights.as_deref(),
            fit.as_deref(),
            *fit_tolerance,
        )
    {
        return Err(Stop::failed(error(codes::INVALID_NURBS, why, at(""))));
    }
    // A dimension its kind's rules and the core can draw (docs/adr/0147 §6).
    crate::dimension::check(g, &at)?;
    if let EntityGeometry::Circle { r, .. } | EntityGeometry::Arc { r, .. } = g
        && *r <= 0.0
    {
        return Err(Stop::failed(error(
            codes::INVALID_RADIUS,
            "Yarıçap sıfırdan büyük olmalı. Pozitif bir yarıçap verin.".into(),
            at(".r"),
        )));
    }
    // An insert's scale (docs/adr/0144).
    if let EntityGeometry::Insert { scale, .. } = g
        && *scale <= 0.0
    {
        return Err(Stop::failed(error(
            codes::INVALID_SCALE,
            "Blok ölçeği sıfırdan büyük olmalı. Pozitif bir ölçek verin.".into(),
            at(".scale"),
        )));
    }
    // Its own y factor (docs/adr/0315 §3).
    if let EntityGeometry::Insert {
        y_scale: Some(y), ..
    } = g
        && *y <= 0.0
    {
        return Err(Stop::failed(error(
            codes::INVALID_SCALE,
            "Bloğun y ölçeği sıfırdan büyük olmalı. Pozitif bir ölçek verin.".into(),
            at(".yScale"),
        )));
    }
    // A leader's height measures its note, arrowhead and landing (docs/adr/0146 §1).
    if let EntityGeometry::Leader { height, .. } = g
        && *height <= 0.0
    {
        return Err(Stop::failed(error(
            codes::INVALID_HEIGHT,
            format!(
                "Kılavuzun yüksekliği sıfırdan büyük olmalı; {height} verildi. Notun yüksekliğini metre olarak, pozitif verin."
            ),
            at(".height"),
        )));
    }
    // A leader's arrowhead size, times its note's height (docs/adr/0205 §7).
    if let EntityGeometry::Leader {
        arrow_size: Some(size),
        ..
    } = g
        && !kentos_commands::leader_arrow_holds(*size)
    {
        return Err(Stop::failed(error(
            codes::INVALID_ARROW_SIZE,
            format!(
                "Kılavuzun ok boyu notun yüksekliğinin {} ile {} katı olmalı; {size} verildi. Bu aralıkta verin ya da alanı kaldırın (notun yüksekliği kadar).",
                kentos_commands::MIN_LEADER_ARROW,
                kentos_commands::MAX_LEADER_ARROW
            ),
            at(".arrowSize"),
        )));
    }
    // A text's width factor (docs/adr/0145).
    if let EntityGeometry::Text {
        width_factor: Some(w),
        ..
    } = g
        && !kentos_commands::width_factor_ok(*w)
    {
        return Err(Stop::failed(error(
            codes::INVALID_WIDTH_FACTOR,
            format!(
                "Yazının genişlik çarpanı 0'dan büyük, en çok {} olmalı; {w} verildi. Çarpanı bu aralıkta verin ya da alanı kaldırın (1).",
                kentos_commands::MAX_WIDTH_FACTOR
            ),
            at(".widthFactor"),
        )));
    }
    // A multi-line text's box, spacing and letter formats (docs/adr/0182 §6).
    if let EntityGeometry::Text {
        text,
        box_width,
        line_spacing,
        runs,
        layout,
        ..
    } = g
    {
        // An empty layout is the edit's way to take one away (docs/adr/0324 §3), not a layout to check.
        let paragraph = kentos_commands::Paragraph {
            fields: Vec::new(),
            layout: layout.clone().filter(|l| !l.is_plain()),
            box_width: *box_width,
            line_spacing: *line_spacing,
            runs: runs.clone(),
        };
        if let Some((field, words)) = paragraph.problem(text) {
            return Err(Stop::failed(error(
                codes::INVALID_PARAGRAPH,
                words,
                at(&format!(".{field}")),
            )));
        }
        // Its curve (docs/adr/0196 §1): a text of one line; a link is the create command's to refuse.
        if let EntityGeometry::Text {
            path: Some(path), ..
        } = g
            && let Some(words) = kentos_commands::text_path_problem(path, text, &paragraph, false)
        {
            return Err(Stop::failed(error(codes::INVALID_PATH, words, at(".path"))));
        }
    }
    // A table's rows, columns, cells, merged ranges and source (docs/adr/0184 §6).
    if let EntityGeometry::Table {
        height,
        rows,
        columns,
        cells,
        merges,
        aligns,
        frame,
        source,
        ..
    } = g
    {
        let shape = kentos_commands::TableShape {
            height: *height,
            rows,
            columns,
            cells,
            merges,
            aligns: aligns.as_deref(),
            frame: *frame,
            source: source.as_ref(),
            breaks: None,
        };
        if let Some((field, words)) = shape.problem() {
            return Err(Stop::failed(error(
                codes::INVALID_TABLE,
                words,
                at(&format!(".{field}")),
            )));
        }
    }
    // Its cells' styles, formulas and fields (docs/adr/0327), when the edit gives them.
    if let EntityGeometry::Table {
        rows,
        columns,
        cells,
        merges,
        styles,
        formulas,
        fields,
        ..
    } = g
        && (styles.is_some() || formulas.is_some() || fields.is_some())
    {
        let (none_s, none_f, none_d) = (Vec::new(), Vec::new(), Vec::new());
        let problem = kentos_commands::cells_problem_of(
            rows.len(),
            columns.len(),
            merges,
            styles.as_ref().unwrap_or(&none_s),
            formulas.as_ref().unwrap_or(&none_f),
            fields.as_ref().unwrap_or(&none_d),
        );
        let _ = cells;
        if let Some((field, words)) = problem {
            return Err(Stop::failed(error(
                codes::INVALID_TABLE,
                words,
                at(&format!(".{field}")),
            )));
        }
    }
    // A picture's size, its one source, its clip and opacity (docs/adr/0192 §6); a number that
    // is not finite is `not_finite`'s.
    if let EntityGeometry::Image(image) = g
        && image_finite(image)
        && let Some(words) = image.problem()
    {
        return Err(Stop::failed(error(codes::INVALID_IMAGE, words, at(""))));
    }
    // A raster's affine, size, bands, samples, source, look and opacity (docs/adr/0204 §9).
    if let EntityGeometry::Raster(raster) = g
        && raster_finite(raster)
        && let Some(words) = raster.problem()
    {
        return Err(Stop::failed(error(codes::INVALID_RASTER, words, at(""))));
    }
    // A point cloud's files, bounds, points, look and opacity (docs/adr/0207 §10).
    if let EntityGeometry::PointCloud(cloud) = g
        && cloud_finite(cloud)
        && let Some(words) = cloud.problem()
    {
        return Err(Stop::failed(error(
            codes::INVALID_POINTCLOUD,
            words,
            at(""),
        )));
    }
    // A dimension's references (docs/adr/0249 §3) and their rule's kinds (docs/adr/0320 §1).
    if let EntityGeometry::Dimension {
        refs: Some(refs),
        style,
        ..
    } = g
        && let Some(words) = refs.problem().or_else(|| refs.rule_problem(*style))
    {
        return Err(Stop::failed(error(codes::INVALID_REFS, words, at(".refs"))));
    }
    // A text's face and a dimension's look (docs/adr/0183 §9).
    let style = match g {
        EntityGeometry::Text { face, .. } | EntityGeometry::Table { face, .. } => face.problem(),
        EntityGeometry::Dimension { look, .. } => look.problem(),
        _ => None,
    };
    if let Some((field, words)) = style {
        return Err(Stop::failed(error(
            codes::INVALID_STYLE,
            words,
            at(&format!(".{field}")),
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A NURBS geometry made in code with its fit points' Zs and without its fit points is refused as the wire refuses
    /// it (docs/adr/9407 decision 18).
    #[test]
    fn fit_points_zs_without_fit_points_are_refused() {
        let mut g: EntityGeometry = serde_json::from_value(serde_json::json!({"kind": "nurbs", "degree": 2,
            "ctrl": [{"x": 0, "y": 0}, {"x": 1, "y": 2}, {"x": 3, "y": 0}], "knots": [0, 0, 0, 1, 1, 1],
            "fit": [{"x": 0, "y": 0, "z": 1043.25}, {"x": 3, "y": 0, "z": 1044}]}))
        .expect("a curve");
        assert!(check_geometry(&g, "changes", 0, "değişikliğin").is_ok());
        let EntityGeometry::Nurbs { fit, .. } = &mut g else {
            panic!("a NURBS curve");
        };
        *fit = None;
        let e = check_geometry(&g, "changes", 0, "değişikliğin")
            .err()
            .map(Stop::into_error)
            .expect("refused");
        assert_eq!(
            (e.code.as_str(), e.message.as_str(), e.path.as_deref()),
            (
                codes::INVALID_ELEVATIONS,
                kentos_commands::FIT_ZS_ALONE,
                Some("changes[0].geometry.fitZs")
            )
        );
    }
}
