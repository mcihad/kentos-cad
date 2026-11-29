//! The audit of openings, spaces, numbers and tags (arch_audit.rs re-exports it).

use super::*;

// ── Openings, spaces, numbers, tags ─────────────────────────────────────────────────────────────────────────────

/// An opening's point: its place's points' mean.
/// A grid's middle: its line's, or its arc's.
pub(super) fn grid_middle(g: &kentos_commands::GridFields) -> V {
    match g.pts.as_slice() {
        [a, b] => kentos_geometry_core::geom::bulge::segment_mid(
            core(*a),
            core(*b),
            g.bulges
                .as_ref()
                .and_then(|x| x.first().copied())
                .unwrap_or(0.0),
        ),
        _ => V::new(0.0, 0.0),
    }
}

/// Whether grid `g` lies on grid `h`: the same ends, the other way round with its arc turned over too, within a
/// nanometre.
pub(super) fn lies_on(g: &kentos_commands::GridFields, h: &kentos_commands::GridFields) -> bool {
    let near = |p: Vec2, q: Vec2| (p.x - q.x).abs() <= 1e-9 && (p.y - q.y).abs() <= 1e-9;
    let bulge = |f: &kentos_commands::GridFields| {
        f.bulges
            .as_ref()
            .and_then(|x| x.first().copied())
            .unwrap_or(0.0)
    };
    let ([a, b], [c, d]) = (g.pts.as_slice(), h.pts.as_slice()) else {
        return false;
    };
    (near(*a, *c) && near(*b, *d) && (bulge(g) - bulge(h)).abs() <= 1e-12)
        || (near(*a, *d) && near(*b, *c) && (bulge(g) + bulge(h)).abs() <= 1e-12)
}

pub(super) fn opening_point(place: &[Vec2]) -> V {
    if place.is_empty() {
        return V::new(0.0, 0.0);
    }
    let n = place.len() as f64;
    V::new(
        place.iter().map(|p| p.x).sum::<f64>() / n,
        place.iter().map(|p| p.y).sum::<f64>() / n,
    )
}

/// A space's point: its first part's outer ring's centroid by its vertices (their mean when it has no area).
pub(super) fn space_point(parts: &[kentos_commands::SpacePart]) -> V {
    let Some(ring) = parts
        .first()
        .map(|p| &p.outer.pts)
        .filter(|r| !r.is_empty())
    else {
        return V::new(0.0, 0.0);
    };
    match kentos_geometry_core::geometry::ring_centroid(ring) {
        Some([x, y]) => V::new(x, y),
        None => {
            let m = ring.len() as f64;
            V::new(
                ring.iter().map(|p| p.x).sum::<f64>() / m,
                ring.iter().map(|p| p.y).sum::<f64>() / m,
            )
        }
    }
}

pub(super) fn space_label(s: &kentos_commands::SpaceFields) -> String {
    let words: Vec<&str> = [s.number.as_deref(), s.name.as_deref()]
        .into_iter()
        .flatten()
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        "Adsız mahal".into()
    } else {
        words.join(" ")
    }
}

pub(super) const SMALL_REPAIR: &str =
    "İki duvar arasında kalan bir boşluk mahal sayılmış olabilir; gereksizse mahalı silin.";

impl Audit<'_> {
    pub(super) fn openings(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::Opening(o) = e else { continue };
            let o = &o.opening;
            let n = o.number.as_deref().filter(|n| !n.is_empty());
            let at = opening_point(&o.place);
            if let Some(b) = o.broken {
                let (mut what, repair) = split(b.words());
                if let Some(n) = n {
                    what = format!("{} ({n}).", what.trim_end_matches('.'));
                }
                out.push(finding(
                    ArchAuditCheck::Openings,
                    codes::ARCH_OPENING_BROKEN,
                    what,
                    repair,
                    vec![self.uid_of(e)],
                    at,
                    None,
                ));
            }
            // Behind its type's version (docs/adr/0772 §4).
            if o.follows_type()
                && let Some(t) = o
                    .style
                    .as_deref()
                    .and_then(|s| self.doc.opening_types().iter().find(|t| t.id == s))
                && o.type_version.unwrap_or(0) < t.version
            {
                let n = n.map_or_else(
                    || "Numarasız açıklık".to_owned(),
                    |n| format!("“{n}” açıklığı"),
                );
                let fix = (!self.locked(e)).then(|| {
                    fix(
                        "Tipi yeniden uygula",
                        "cad.openings.edit",
                        json!({"uids": [self.uid_of(e)], "operation": {"kind": "refresh"}}),
                    )
                });
                out.push(finding(
                    ArchAuditCheck::Openings,
                    codes::ARCH_OPENING_TYPE_STALE,
                    format!(
                        "{n} “{}” tipinin {}. sürümünü taşıyor; tipin son sürümü {}.",
                        t.name,
                        o.type_version.unwrap_or(0),
                        t.version
                    ),
                    "Kilidi açıp tipi yeniden uygulayın (Tipe döndür) ya da açıklığı tipten ayırın.",
                    vec![self.uid_of(e)],
                    at,
                    fix,
                ));
            }
            if o.style.as_deref().is_none_or(str::is_empty) {
                let message = match n {
                    Some(n) => format!("“{n}” açıklığının türü yok."),
                    None => "Numarasız açıklığın türü yok.".into(),
                };
                out.push(finding(
                    ArchAuditCheck::Openings,
                    codes::TAG_MISSING_TYPE,
                    message,
                    "Öznitelikler'de açıklığın Tür'ünü seçin.",
                    vec![self.uid_of(e)],
                    at,
                    None,
                ));
            }
        }
        out
    }

    pub(super) fn spaces(&self, limits: &Limits) -> Vec<ArchAuditFinding> {
        let mut out = self.bound_slabs();
        for e in self.doc.entities() {
            let Entity::Space(s) = e else { continue };
            let s = &s.space;
            let label = space_label(s);
            let at = space_point(&s.parts);
            if let Some(b) = s.broken {
                let (what, repair) = split(b.words());
                out.push(finding(
                    ArchAuditCheck::Spaces,
                    codes::ARCH_SPACE_BROKEN,
                    format!("{label}: {what}"),
                    repair,
                    vec![self.uid_of(e)],
                    at,
                    None,
                ));
            }
            // A void (a shaft, docs/adr/0708) is small and narrow by design: no leftover-piece finding.
            if s.void {
                continue;
            }
            let area = crate::spaces::area_of(&s.parts);
            let perimeter = crate::spaces::perimeter_of(&s.parts);
            if area < limits.min_area {
                out.push(finding(
                    ArchAuditCheck::Spaces,
                    codes::ARCH_SPACE_SMALL,
                    format!("{label}: alanı {area:.3} m²; çok küçük bir parça."),
                    SMALL_REPAIR,
                    vec![self.uid_of(e)],
                    at,
                    None,
                ));
            } else if perimeter > 0.0 && 2.0 * area / perimeter < limits.min_width {
                out.push(finding(
                    ArchAuditCheck::Spaces,
                    codes::ARCH_SPACE_NARROW,
                    format!(
                        "{label}: ortalama eni {:.3} m; çok dar bir parça.",
                        2.0 * area / perimeter
                    ),
                    SMALL_REPAIR,
                    vec![self.uid_of(e)],
                    at,
                    None,
                ));
            }
        }
        out
    }

    pub(super) fn numbers(&self) -> Vec<ArchAuditFinding> {
        // The tags check's grouping (docs/adr/0344 §2): openings and spaces apart, in first appearance order.
        let mut order: Vec<(bool, String)> = Vec::new();
        let mut groups: BTreeMap<(bool, String), Vec<&Entity>> = BTreeMap::new();
        for e in self.doc.entities() {
            let key = match e {
                Entity::Opening(o) => o.opening.number.as_ref().map(|n| (true, n.clone())),
                Entity::Space(s) => s.space.number.as_ref().map(|n| (false, n.clone())),
                _ => None,
            };
            let Some(key) = key.filter(|(_, n)| !n.is_empty()) else {
                continue;
            };
            if !groups.contains_key(&key) {
                order.push(key.clone());
            }
            groups.entry(key).or_default().push(e);
        }
        let mut out = Vec::new();
        for key in order {
            let list = &groups[&key];
            if list.len() < 2 {
                continue;
            }
            let at = match list[0] {
                Entity::Opening(o) => opening_point(&o.opening.place),
                Entity::Space(s) => space_point(&s.space.parts),
                _ => V::new(0.0, 0.0),
            };
            let what = if key.0 { "açıklıkta" } else { "mahalde" };
            out.push(finding(
                ArchAuditCheck::Numbers,
                codes::TAG_DUPLICATE_NUMBER,
                format!("“{}” numarası {} {what}.", key.1, list.len()),
                "Numaralardan birini değiştirin (Öznitelikler ya da Numarala).",
                list.iter().map(|e| self.uid_of(e)).collect(),
                at,
                None,
            ));
        }
        out
    }

    pub(super) fn tags(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::Tag(t) = e else { continue };
            if self.doc.tag_target(&t.tag.of).is_some() {
                // Its words empty: its object has none of its template's values (docs/adr/0344's 27 October addendum).
                if t.tag.text.trim().is_empty() {
                    out.push(finding(
                        ArchAuditCheck::Tags,
                        codes::TAG_EMPTY,
                        "Etiketin yazısı boş: nesnesinin şablondaki değerleri yok.".into(),
                        "Nesnenin değerlerini verin (numara, ad, tür) ya da etiketin şablonunu değiştirin.",
                        vec![self.uid_of(e)],
                        core(t.tag.at),
                        None,
                    ));
                }
                continue;
            }
            let message = if t.tag.text.is_empty() {
                "Etiketin nesnesi çizimde yok.".to_owned()
            } else {
                format!(
                    "“{}” etiketinin nesnesi çizimde yok.",
                    t.tag.text.replace('\n', " ")
                )
            };
            let fix = (!self.locked(e)).then(|| {
                fix(
                    "Etiketi sil",
                    "cad.entities.delete",
                    json!({"uids": [self.uid_of(e)]}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Tags,
                codes::TAG_TARGET_GONE,
                message,
                "Nesneyi geri getirin ya da etiketi silin.",
                vec![self.uid_of(e)],
                core(t.tag.at),
                fix,
            ));
        }
        out
    }
}
