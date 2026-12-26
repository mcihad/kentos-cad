//! Dimensions: KentOS's own read back, another program's taken as KentOS's own where KentOS writes and draws what the
//! file shows (docs/adr/0147 §8, 9517), the rest drawn by their blocks.
use super::*;
use crate::dimension_text::Units;
use crate::dxf::dimension_foreign::{self, Left, Shown, is_angle, is_common};
use crate::dxf::styles::{self, DimSaid, DimVars, FileUnits};
use kentos_contracts::{DimensionEntity, DimensionStyleDef};

impl Emitter<'_> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn dimension(
        &mut self,
        ctx: &Ctx,
        e: &Parsed,
        layer: &str,
        base: EntityBase,
        upright: bool,
        block: &str,
        groups: &dimension::Groups,
        named: &str,
        own_style: &DimStyle,
        overrides: &DimVars,
    ) {
        // A dimension KentOS wrote comes back as the same dimension, while nothing moved it
        // (at the top of the file, in the plane); another program's comes in as KentOS's own where it can;
        // otherwise its block draws it, as any other's.
        let what = match groups.entity.as_str() {
            "ARC_DIMENSION" => "Yay uzunluğu ölçüsü (ARC_DIMENSION)",
            "LARGE_RADIAL_DIMENSION" => "Kırıklı yarıçap ölçüsü (LARGE_RADIAL_DIMENSION)",
            _ => "Ölçü (DIMENSION)",
        };
        let meta = e.meta.as_ref();
        let own = meta.and_then(|m| m.dimension.as_ref());
        let flat = ctx.tf.is_identity() && upright;
        if let Some(k) = own {
            let mask = meta.is_some_and(|m| m.mask);
            match dimension::read_back(groups, k, base, mask).filter(|_| flat) {
                Some(mut d) => {
                    // Its look as KentOS wrote it, its style the reader's (docs/adr/0183 §7).
                    d.look = self.kentos_look(named, meta);
                    self.push(Entity::Dimension(Box::new(d)))
                }
                None => {
                    self.note(
                        what,
                        "KentOS ölçüsü başka bir programda değiştirilmiş; ölçü olarak geri alınamadı",
                        e.line,
                    );
                    self.anonymous_block(ctx, e, layer, block, what);
                }
            }
            return;
        }
        // Its style's text height (DIMTXT × DIMSCALE, the entity's own changes first) and fill; DIMTXT is the
        // value's capitals' height, KentOS's em over its face's share (docs/adr/8046 §3).
        let style = own_style.over(self.dim_style(named));
        // Its style's variables as the file has them (no style is taken in for this).
        let vars = match self.lib.dim_records.get(&named.to_uppercase()) {
            Some((_, v)) => overrides.clone().over(v),
            None => overrides.clone(),
        };
        let share = styles::dim_share(&vars, &self.lib.style_handles, &self.lib.text_records);
        let capitals = style.text_length().unwrap_or(DIMENSION_HEIGHT);
        let height = crate::dxf::capitals::read(capitals, share);
        let mask = style.fill == Some(1);
        if is_common(groups) {
            if !flat || self.units.is_none() {
                return self.anonymous_block(ctx, e, layer, block, what);
            }
            // Only the styles of the objects taken are.
            let styles = self.dim_used.len();
            match self.common_dimension(
                ctx, groups, base, height, capitals, mask, block, named, overrides, &vars,
            ) {
                Ok(d) => self.push(Entity::Dimension(Box::new(d))),
                Err(left) => {
                    self.dim_used.truncate(styles);
                    self.block_lines(ctx, e, layer, block, what, left.why());
                }
            }
            return;
        }
        match dimension::foreign(groups, base, height, mask) {
            dimension::Foreign::Taken(mut d) if flat => {
                // Its look from its DIMSTYLE and its own changes (docs/adr/0183 §7).
                d.look = self.look_of_vars(named, overrides.clone());
                self.push(Entity::Dimension(Box::new(*d)))
            }
            dimension::Foreign::Taken(_) => {
                self.anonymous_block(ctx, e, layer, block, what);
            }
            dimension::Foreign::Block(why) => {
                if let Some(why) = why {
                    self.note(what, why, e.line);
                }
                self.anonymous_block(ctx, e, layer, block, what);
            }
        }
    }

    /// Another program's linear, aligned, radius, diameter or angular dimension (docs/adr/9517).
    #[allow(clippy::too_many_arguments)]
    fn common_dimension(
        &mut self,
        ctx: &Ctx,
        groups: &dimension::Groups,
        base: EntityBase,
        height: f64,
        capitals: f64,
        mask: bool,
        block: &str,
        named: &str,
        overrides: &DimVars,
        vars: &DimVars,
    ) -> Result<DimensionEntity, Left> {
        let (units, code) = self.units.ok_or(Left::Value)?;
        // A block of a unit of its own is turned to metres by it, not by the file's.
        if ctx.definition
            && let Some(name) = ctx.chain.first()
            && self
                .lib
                .block_units
                .iter()
                .any(|(n, c)| n.eq_ignore_ascii_case(name) && *c != 0 && *c != code)
        {
            return Err(Left::Value);
        }
        if vars.draws_more() {
            return Err(Left::Style);
        }
        let (drawn, said) = self
            .style_of_vars(named, overrides.clone())
            .ok_or(Left::Value)?;
        if said.arrow.is_some() || said.uneven {
            return Err(Left::Style);
        }
        if said.unitless {
            return Err(Left::Value);
        }
        let mut look = look_of(&drawn);
        // The numbers as the file's program writes them, not as the project counts.
        if is_angle(groups) {
            let mut options = look.options.as_deref().cloned().unwrap_or_default();
            options.zeros = vars.angle_zeros();
            let decimals = vars.dimdec.and_then(|d| u32::try_from(d).ok()).unwrap_or(0);
            options.angle_decimals.get_or_insert(decimals);
            if options.problem().is_some() {
                return Err(Left::Value);
            }
            look.options = Some(Box::new(options));
        } else {
            look.decimals.get_or_insert(DEFAULT_DECIMALS);
        }
        // What it sets apart from its style stays its own when the style changes (docs/adr/0322 §5).
        if look.dim_style.is_some()
            && let Some((styled, _)) = self.style_of_vars(named, DimVars::default())
        {
            look.overrides = kentos_contracts::dimension_overrides(
                (&look_of(&styled), styled.height),
                (&look, drawn.height),
                &styled,
                1000.0,
            );
        }
        let shown = match self.lib.blocks.get(&block.to_uppercase()) {
            Some(b) => Some(shown_in(&b.entities).ok_or(Left::Value)?),
            None => None,
        };
        let project = Units {
            unit: units.project,
            style: kentos_geometry_core::tools::imperial::Style::Decimal,
            length_decimals: DEFAULT_DECIMALS as usize,
            grads: false,
        };
        dimension_foreign::common(
            groups,
            base,
            height,
            capitals,
            mask,
            look,
            &project,
            units.metres,
            shown.as_ref(),
        )
    }

    /// The dimension style `style` names, as its DIMSTYLE's record: its
    /// reader id (none for Standard: Standart, its look the dimension's own)
    /// and variables; none for one the file does not have.
    fn dim_record(&mut self, style: &str) -> Option<(Option<String>, DimVars)> {
        let key = style.to_uppercase();
        let (name, vars) = self.lib.dim_records.get(&key)?.clone();
        let id = (!styles::is_standard(&name)).then(|| self.dim_style_id(&key));
        Some((id, vars))
    }

    /// A KentOS dimension's look (its KENTOS data), its style the reader's.
    fn kentos_look(&mut self, style: &str, meta: Option<&Meta>) -> kentos_contracts::DimensionLook {
        let mut look: kentos_contracts::DimensionLook = meta
            .and_then(|m| m.look.as_deref())
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        look.dim_style = self
            .lib
            .dim_records
            .get(&style.to_uppercase())
            .filter(|(_, v)| v.kentos.is_some())
            .map(|_| style.to_uppercase())
            .map(|key| self.dim_style_id(&key));
        look
    }

    /// Another program's dimension's look: its DIMSTYLE's variables under
    /// its own changes (DSTYLE), as KentOS's style would give it.
    fn look_of_vars(&mut self, style: &str, overrides: DimVars) -> kentos_contracts::DimensionLook {
        self.style_of_vars(style, overrides)
            .map(|(def, _)| look_of(&def))
            .unwrap_or_default()
    }

    /// The style `style` names, `overrides` over its variables, its sizes lengths of the file; its id empty for
    /// Standart. None for one the file does not have.
    fn style_of_vars(
        &mut self,
        style: &str,
        overrides: DimVars,
    ) -> Option<(DimensionStyleDef, DimSaid)> {
        let (id, vars) = self.dim_record(style)?;
        let vars = overrides.over(&vars);
        let font = vars
            .dimtxsty
            .and_then(|h| self.lib.style_handles.get(&h))
            .and_then(|name| self.lib.text_records.get(name))
            .filter(|r| !styles::is_standard(&r.name))
            .and_then(|r| {
                r.kentos.as_ref().map(|k| k.font).or_else(|| {
                    styles::family_of(r.family.as_deref().unwrap_or(&r.file))
                        .or_else(|| styles::family_of(&r.file))
                })
            });
        let share = styles::dim_share(&vars, &self.lib.style_handles, &self.lib.text_records);
        let units = match self.units {
            Some((units, _)) => units,
            None => FileUnits {
                metres: 1.0,
                project: kentos_contracts::DrawingUnit::M,
            },
        };
        Some(styles::dimension_style(
            &vars,
            id.unwrap_or_default(),
            style,
            &self.lib.block_records,
            &self.lib.ltype_handles,
            font,
            &|x| x,
            units,
            1000.0,
            share,
        ))
    }
}

/// A dimension's look in the style `def`; Standart's names no style.
fn look_of(def: &DimensionStyleDef) -> kentos_contracts::DimensionLook {
    kentos_contracts::DimensionLook {
        dim_style: Some(def.id.clone()).filter(|id| !id.is_empty()),
        ..def.look()
    }
}

/// DIMDEC of a file that does not say it.
const DEFAULT_DECIMALS: u32 = 4;

/// The one text a dimension's block writes; none when it has none or several.
fn shown_in(entities: &[Parsed]) -> Option<Shown> {
    let mut found = None;
    for e in entities {
        let shown = match &e.kind {
            Kind::Text { text, rotation, .. } => Shown {
                text: text.clone(),
                rotation: *rotation,
            },
            Kind::MText {
                text,
                rotation,
                xdir,
                ..
            } => Shown {
                text: mtext_content(&caret_decode(text)).text,
                rotation: match (rotation, xdir) {
                    (_, Some(d)) if d[0] != 0.0 || d[1] != 0.0 => deg(atan2(d[1], d[0])),
                    (Some(r), _) => *r,
                    _ => 0.0,
                },
            },
            _ => continue,
        };
        if found.replace(shown).is_some() {
            return None;
        }
    }
    found
}
