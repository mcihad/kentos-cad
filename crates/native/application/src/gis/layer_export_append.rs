//! An export added to a table there (`append`, plan/geometri.md GM-38): the rows are made as the table's geometry column
//! holds them, not as the layer has them.
//!
//! - **Type.** The column's: an object of another kind is made one as an export makes it (an area's outline for a line
//!   column), else left out with why (`export_skipped`). A kind asked (`geometry`) that the column does not hold is
//!   refused (`geometry_mismatch`).
//! - **M.** The column's, by Z's rule for measures (docs/adr/0584 §2, plan/geometri.md GM-37): without `m` an object
//!   with measures is not written into a column without them, nor one without into a column with them (left out with
//!   why); an `m` the column does not hold is refused.
//! - **System.** The column's: the rows are moved into it from the project's, their Zs as they are (docs/adr/9407
//!   decision 37); a `srid` other than it is refused, a system this project cannot write too (`unknown_srid`).
//! - **Column.** The column's name: the layer added reads it.
//!
//! Z is the column's as layer_export_z.rs says; a table without geometry, or one not there, is made as the layer has it.

use kentos_commands::{ExportExisting, ExportFormat, ExportGeometry};
use kentos_data::{Family, GeometryField};

use crate::checks::Stop;
use crate::codes;
use crate::layer_export::{Plan, fail, unreachable};
use crate::sources::TableSystem;

/// Makes the plan's geometry the column of the table there it adds to; nothing when it makes a table.
pub(crate) fn into_table(plan: &mut Plan<'_>) -> Result<(), Stop> {
    let Some(column) = appended_column(plan)? else {
        return Ok(());
    };
    let Some(z) = plan.schema.geometry.as_ref().map(|g| g.z) else {
        return Ok(());
    };
    let table = crate::layer_export_sinks::table_of(plan).unwrap_or_default();
    let asked = match plan.input.geometry.unwrap_or_default() {
        ExportGeometry::Point => Some((Family::Point, "nokta")),
        ExportGeometry::Line => Some((Family::Line, "çizgi")),
        ExportGeometry::Area => Some((Family::Area, "alan")),
        ExportGeometry::Auto | ExportGeometry::None => None,
    };
    if let Some((family, word)) = asked
        && !matches!(column.family(), Family::Any)
        && column.family() != family
    {
        return Err(mismatch(
            format!(
                "“{table}” tablosunun geometri sütunu {} tutar ({}); {word} olarak eklenemez. Geometriyi sütunun türünde \
                 yazın ya da başka bir tabloya yazın.",
                family_word(column.family()),
                column.type_name
            ),
            "geometry",
        ));
    }
    if let Some(m) = plan.input.m
        && m != column.m
    {
        return Err(mismatch(
            if column.m {
                format!(
                    "“{table}” tablosunun geometri sütunu her satırda ölçü (M) ister; ölçüsüz (m: false) eklenemez. \
                     M'yi yazın (m: true) ya da ölçüsüz bir tabloya yazın."
                )
            } else {
                format!(
                    "“{table}” tablosunun geometri sütunu ölçü (M) almaz; ölçülü (m: true) eklenemez. M'yi yazmayın \
                     (m: false) ya da M'li bir tabloya yazın."
                )
            },
            "m",
        ));
    }
    let srid = column.srid.and_then(|s| u32::try_from(s).ok());
    if let (Some(asked), Some(own)) = (plan.input.srid, srid)
        && asked != own
    {
        return Err(mismatch(
            format!(
                "“{table}” tablosunun koordinat sistemi EPSG:{own}; EPSG:{asked} olarak eklenemez. Sistemi vermeyin \
                 (satırlar tablonunkine çevrilir) ya da başka bir tabloya yazın."
            ),
            "srid",
        ));
    }
    if let Some(s) = srid {
        TableSystem::of(plan.settings, Some(s)).map_err(|why| {
            fail(
                codes::UNKNOWN_SRID,
                format!(
                    "“{table}” tablosunun koordinat sistemi EPSG:{s} bu projede yazılamaz: {why}"
                ),
                "srid",
            )
        })?;
        plan.srid = Some(s);
    }
    plan.schema.geometry = Some(GeometryField {
        // Its Z is the column's as layer_export_z.rs makes it.
        z,
        ..column
    });
    plan.into_table = true;
    Ok(())
}

/// The geometry column of the table there an `append` adds to; none when a table is made or it has no geometry.
fn appended_column(plan: &Plan<'_>) -> Result<Option<GeometryField>, Stop> {
    if plan.input.existing != Some(ExportExisting::Append) {
        return Ok(None);
    }
    let address = match plan.input.format {
        ExportFormat::Gpkg => plan.input.path.as_deref(),
        ExportFormat::Postgis => plan.input.address.as_deref(),
        _ => return Ok(None),
    }
    .unwrap_or_default()
    .trim();
    let Some(table) = crate::layer_export_sinks::table_of(plan) else {
        return Ok(None);
    };
    if plan.input.format == ExportFormat::Gpkg && !std::path::Path::new(address).exists() {
        return Ok(None);
    }
    let source = kentos_data::registry()
        .source(address)
        .map_err(unreachable)?;
    if !source
        .tables()
        .map_err(unreachable)?
        .iter()
        .any(|t| t.name == table)
    {
        return Ok(None);
    }
    Ok(source.schema(&table).map_err(unreachable)?.geometry)
}

fn family_word(family: Family) -> &'static str {
    match family {
        Family::Point => "nokta",
        Family::Line => "çizgi",
        Family::Area => "alan",
        Family::Any => "her tür geometri",
    }
}

fn mismatch(message: String, path: &str) -> Stop {
    fail(codes::GEOMETRY_MISMATCH, message, path)
}
