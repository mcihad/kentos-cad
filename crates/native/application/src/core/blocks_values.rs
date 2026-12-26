//! `cad.blocks.edit` `values` (docs/adr/9510): inserts' own attributes, their values and how they are written, in one
//! undo step “Öznitelik düzenle”. A look that is the definition's is not kept: the insert follows the definition again.

use kentos_commands::{AttributeSync, AttributeText, BlocksEdit, CommandWarning, Entity};
use kentos_domain::Document;

use crate::blocks_sync::Synced;
use crate::checks::{self, Stop, error};
use crate::codes;

/// The checks that need no drawing, in the contract's order.
pub(crate) fn input(input: &BlocksEdit, uids: &[String]) -> Result<(), Stop> {
    checks::uids(uids, "Öznitelikleri değişecek yerleştirme verilmedi.")?;
    let none = |empty: Option<bool>| empty.unwrap_or(true);
    if none(input.values.as_ref().map(|v| v.is_empty()))
        && none(input.looks.as_ref().map(|l| l.is_empty()))
    {
        return Err(Stop::failed(error(
            codes::UNKNOWN_TAG,
            "Değişecek öznitelik verilmedi. values ile etiketin değerini ya da looks ile görünümünü verin.".into(),
            Some("values".into()),
        )));
    }
    for (tag, look) in input.looks.iter().flatten() {
        if let Some((field, words)) = look.problem() {
            let code = match field {
                "text.height" => codes::INVALID_HEIGHT,
                "text.rotation" => codes::NOT_FINITE,
                "color" => codes::INVALID_COLOR,
                "lineWeight" => codes::INVALID_LINE_WEIGHT,
                _ => codes::INVALID_ATTRIBUTE_OPTIONS,
            };
            return Err(Stop::failed(error(
                code,
                format!("“{tag}”: {words}"),
                Some(format!("looks.{tag}.{field}")),
            )));
        }
    }
    Ok(())
}

/// The inserts as they would be; those on a locked layer left out and said.
pub(crate) fn check(
    doc: &Document,
    input: &BlocksEdit,
    uids: &[String],
) -> Result<(Synced, Option<CommandWarning>), Stop> {
    let named = checks::named(doc, uids)?;
    let (open, warning) = checks::skip_locked(doc, named)?;
    let mut changes = Vec::with_capacity(open.len());
    for (i, slot, e, _) in open {
        let Entity::Insert(insert) = e else {
            return Err(Stop::failed(error(
                codes::NOT_INSERT,
                "Verilen nesne bir blok yerleştirmesi değil. Bir bloğun yerleştirmesini verin."
                    .into(),
                Some(format!("uids[{i}]")),
            )));
        };
        let Some(block) = doc.block(insert.block) else {
            continue;
        };
        let defined = |tag: &str, list: &str| {
            block
                .attributes
                .iter()
                .find(|a| a.tag == tag && !a.options.constant)
                .ok_or_else(|| {
                    Stop::failed(error(
                        codes::UNKNOWN_TAG,
                        format!(
                            "“{}” bloğunda “{tag}” etiketli, değeri yerleştirmede değişen bir öznitelik yok. Sabit özniteliğin değeri Blok öznitelikleri penceresinde değişir.",
                            block.name
                        ),
                        Some(format!("{list}.{tag}")),
                    ))
                })
        };
        let mut next = insert.clone();
        for (tag, value) in input.values.iter().flatten() {
            defined(tag, "values")?;
            next.base.attrs.insert(tag.clone(), value.clone());
        }
        for (tag, look) in input.looks.iter().flatten() {
            let a = defined(tag, "looks")?;
            let mut look = look.clone();
            look.text = look.text.filter(|t| *t != AttributeText::of(a));
            if look.is_empty() {
                next.attribute_looks.remove(tag);
            } else {
                next.attribute_looks.insert(tag.clone(), look);
            }
        }
        if next != *insert {
            changes.push((slot, Entity::Insert(next)));
        }
    }
    let report = AttributeSync {
        inserts: u32::try_from(changes.len()).unwrap_or(u32::MAX),
        ..Default::default()
    };
    Ok((
        Synced {
            changes,
            report,
            locked: 0,
        },
        warning,
    ))
}
