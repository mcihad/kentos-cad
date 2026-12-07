//! The Z an export writes (docs/adr/9407 decision 28): `z` as asked; without it the layer's own, a data layer's
//! column's or a drawing layer's objects' (none with Zs: without; every one: with; some: each its own).
//!
//! - A target that holds rows of one kind (a Shapefile, a PostGIS table made) asks about a layer of some with Zs
//!   (`mixed_elevations`); a move into a source (`cad.layers.migrate`, which has no `z`) refuses it with how to put
//!   the objects right (`unwritable_objects`).
//! - A table there added to (`append`) has its own Z, its column's: a column with Z takes every row with one, a column
//!   without takes none, a column whose Z is optional each as written. What does not fit it, and a `z` it cannot take,
//!   is asked about (`unfit_elevations`) and refused to a move: a Z is never made up or dropped unasked.

use kentos_commands::{Entity, ExportExisting, ExportFormat};
use kentos_data::Presence;

use crate::checks::Stop;
use crate::codes;
use crate::geopackage::geometry_of;
use crate::layer_export::{Plan, fail, unreachable};

/// What a layer's Zs are counted of: its objects, its texts (moved into a table of their own).
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Objects,
    Texts,
}

impl Kind {
    /// One of the layer's: “nesnesi”, “yazısı”.
    fn of_layer(self) -> &'static str {
        match self {
            Kind::Objects => "nesnesi",
            Kind::Texts => "yazısı",
        }
    }

    /// Them, given something: “nesnelere”, “yazılara”.
    fn to_them(self) -> &'static str {
        match self {
            Kind::Objects => "nesnelere",
            Kind::Texts => "yazılara",
        }
    }

    /// Each of them: “nesne”, “yazı”.
    fn each(self) -> &'static str {
        match self {
            Kind::Objects => "nesne",
            Kind::Texts => "yazı",
        }
    }
}

/// A layer's objects or texts by their Zs: how many have them, how many lack them.
#[derive(Clone, Copy)]
pub(crate) struct Zs {
    pub kind: Kind,
    pub with: u64,
    pub without: u64,
}

impl Zs {
    /// Their Z: every one with, with; none with, without; some, each its own.
    pub(crate) fn z(&self) -> Presence {
        match (self.with > 0, self.without > 0) {
            (true, true) => Presence::Optional,
            (true, false) => Presence::Mandatory,
            (false, _) => Presence::Prohibited,
        }
    }

    /// In words: “Katmanın 1 nesnesi Z'li, 1 nesnesi Z'siz”, “Katmanın 2 yazısı Z'li”.
    pub(crate) fn said(&self) -> String {
        let one = self.kind.of_layer();
        match (self.with, self.without) {
            (with, 0) => format!("Katmanın {with} {one} Z'li"),
            (0, without) => format!("Katmanın {without} {one} Z'siz"),
            (with, without) => format!("Katmanın {with} {one} Z'li, {without} {one} Z'siz"),
        }
    }

    /// Why they cannot be moved into `target` (“PostGIS tablosu”), which holds rows of one kind: some have Zs and some
    /// lack them. None when they can.
    pub(crate) fn mixed_move(&self, target: &str) -> Option<String> {
        (self.z() == Presence::Optional).then(|| {
            format!(
                "{}; {target} ya hep Z'li ya hep Z'siz satır tutar, hiçbir şey yazılmadı. Z'siz {} kot verin (Kot ver › Sabit) ya da öbürlerinin kotunu kaldırın (Kot ver › Kotu kaldır); bir GeoPackage'a her {} kendi Z'siyle taşınır.",
                self.said(),
                self.kind.to_them(),
                self.kind.each()
            )
        })
    }

    /// Why they cannot be moved into `table`, there already, whose column's Z is `column`: some lack Zs it asks of every
    /// row, or some have Zs it takes none of. None when they can (a column whose Z is optional takes each one's own).
    pub(crate) fn unfit_move(&self, table: &str, column: Presence) -> Option<String> {
        match column {
            Presence::Mandatory if self.without > 0 => Some(format!(
                "{}; “{table}” tablosunun geometri sütunu her satırda Z ister, hiçbir şey yazılmadı. Z'siz {} kot verin (Kot ver › Sabit) ya da Z'siz bir tabloya taşıyın.",
                self.said(),
                self.kind.to_them()
            )),
            Presence::Prohibited if self.with > 0 => Some(format!(
                "{}; “{table}” tablosunun geometri sütunu Z almaz, taşınırsa kotları kaybolurdu; hiçbir şey yazılmadı. Kotları kaldırın (Kot ver › Kotu kaldır) ya da Z'li bir tabloya taşıyın.",
                self.said()
            )),
            _ => None,
        }
    }
}

/// What is written's own Z: a drawing layer's objects', a data layer's column's.
enum Own {
    Objects(Zs),
    Column { table: String, z: Presence },
}

impl Own {
    fn z(&self) -> Presence {
        match self {
            Own::Objects(zs) => zs.z(),
            Own::Column { z, .. } => *z,
        }
    }

    /// Whether a column whose Z is `column` takes it as it is: one with Z takes none lacking Zs, one without none
    /// having them (a data layer's column: none that may).
    fn fits(&self, column: Presence) -> bool {
        let (has, lacks) = match self {
            Own::Objects(zs) => (zs.with > 0, zs.without > 0),
            Own::Column { z, .. } => (z.allowed(), *z != Presence::Mandatory),
        };
        match column {
            Presence::Mandatory => !lacks,
            Presence::Prohibited => !has,
            Presence::Optional => true,
        }
    }

    /// Its Zs in words: “Katmanın 1 nesnesi Z'li, 1 nesnesi Z'siz”, ““serbest” tablosunun satırları Z'li”.
    fn said(&self) -> String {
        match self {
            Own::Objects(zs) => zs.said(),
            Own::Column { table, z } => match z {
                Presence::Mandatory => format!("“{table}” tablosunun satırları Z'li"),
                Presence::Prohibited => format!("“{table}” tablosunun satırları Z'siz"),
                Presence::Optional => {
                    format!("“{table}” tablosunun satırları Z'li de Z'siz de olabilir")
                }
            },
        }
    }
}

/// The Z of what is written, put in the plan's geometry (a table added to: its column's, kept in `appended` too). For a
/// WGS 84 writer, what its heights' rule asks about (docs/adr/9407 decision 33): how many objects are written with Zs,
/// and they in words; none when no row is. A data layer's rows are not counted before they are read: its column's Z
/// stands for them (one).
pub(crate) fn written_z(
    plan: &mut Plan<'_>,
    objects: Option<&[Entity]>,
) -> Result<Option<(u32, String)>, Stop> {
    if plan.schema.geometry.is_none() {
        return Ok(None);
    }
    let own = match plan.input.z {
        Some(_) if !plan.wgs84 => None,
        _ => own_z(plan, objects)?,
    };
    let written = match appended_column(plan)? {
        Some((table, column)) => {
            plan.appended = Some(column);
            into_column(plan, own.as_ref(), &table, column)?
        }
        None => match (plan.input.z, &own) {
            (Some(z), _) => Presence::of(z),
            (None, Some(own)) => of_one_kind(plan, own)?,
            (None, None) => return Ok(None),
        },
    };
    if let Some(g) = plan.schema.geometry.as_mut() {
        g.z = written;
    }
    Ok(match &own {
        _ if written == Presence::Prohibited => None,
        Some(Own::Objects(zs)) if zs.with > 0 => {
            Some((u32::try_from(zs.with).unwrap_or(u32::MAX), zs.said()))
        }
        Some(own @ Own::Column { z, .. }) if z.allowed() => Some((1, own.said())),
        _ => None,
    })
}

/// The layer's own Z: a drawing layer's objects' (counted), a data layer's column's.
fn own_z(plan: &Plan<'_>, objects: Option<&[Entity]>) -> Result<Option<Own>, Stop> {
    Ok(match (objects, &plan.node.data) {
        (Some(list), _) => {
            let mut zs = Zs {
                kind: Kind::Objects,
                with: 0,
                without: 0,
            };
            for e in list {
                if let Ok(Some((g, _))) = geometry_of(e) {
                    if g.dims_of_all()[0].0 {
                        zs.with += 1;
                    } else {
                        zs.without += 1;
                    }
                }
            }
            Some(Own::Objects(zs))
        }
        (None, Some(data)) => {
            let source = kentos_data::registry()
                .source(&data.address)
                .map_err(unreachable)?;
            let schema = source.schema(&data.table).map_err(unreachable)?;
            Some(Own::Column {
                table: data.table.clone(),
                z: schema.geometry.map_or(Presence::Prohibited, |g| g.z),
            })
        }
        (None, None) => None,
    })
}

/// A target that holds rows of one kind and a layer of some with Zs: asked, or refused to a move. Else the layer's own.
fn of_one_kind(plan: &Plan<'_>, own: &Own) -> Result<Presence, Stop> {
    let z = own.z();
    let target = match plan.input.format {
        ExportFormat::Shapefile => "Shapefile",
        ExportFormat::Postgis => "PostGIS tablosu",
        _ => return Ok(z),
    };
    if z != Presence::Optional {
        return Ok(z);
    }
    if plan.moving
        && let Own::Objects(zs) = own
        && let Some(why) = zs.mixed_move(target)
    {
        return Err(fail(codes::UNWRITABLE_OBJECTS, why, "layer"));
    }
    Err(fail(
        codes::MIXED_ELEVATIONS,
        format!(
            "{}; {target} ya hep Z'li ya hep Z'siz satır tutar. Z boyutunu seçin (z): yazılsın (Z'siz nesneler 0 alır) ya da yazılmasın.",
            own.said()
        ),
        "z",
    ))
}

/// The Z of the geometry column of `table` in the source at `address`: none when the table is not there (a GeoPackage
/// file that is not there has none) or has no geometry.
pub(crate) fn column_z(
    format: ExportFormat,
    address: &str,
    table: &str,
) -> Result<Option<Presence>, Stop> {
    if format == ExportFormat::Gpkg && !std::path::Path::new(address).exists() {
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
    let schema = source.schema(table).map_err(unreachable)?;
    Ok(schema.geometry.map(|g| g.z))
}

/// The table there an `append` adds to and its column's Z; none when a table is made (or the one there has no
/// geometry).
fn appended_column(plan: &Plan<'_>) -> Result<Option<(String, Presence)>, Stop> {
    if plan.input.existing != Some(ExportExisting::Append) {
        return Ok(None);
    }
    let address = match plan.input.format {
        ExportFormat::Gpkg => plan.input.path.as_deref(),
        ExportFormat::Postgis => plan.input.address.as_deref(),
        _ => return Ok(None),
    };
    let address = address.unwrap_or_default().trim();
    let Some(table) = crate::layer_export_sinks::table_of(plan) else {
        return Ok(None);
    };
    Ok(column_z(plan.input.format, address, &table)?.map(|z| (table, z)))
}

/// The Z written into a table there: its column's. What the layer has otherwise, or a `z` the column cannot take, is
/// asked about; a move refuses it.
fn into_column(
    plan: &Plan<'_>,
    own: Option<&Own>,
    table: &str,
    column: Presence,
) -> Result<Presence, Stop> {
    let ask = |message: String| Err(fail(codes::UNFIT_ELEVATIONS, message, "z"));
    match (column, plan.input.z) {
        (Presence::Optional, Some(z)) => Ok(Presence::of(z)),
        (Presence::Mandatory, Some(true)) | (Presence::Prohibited, Some(false)) => Ok(column),
        (Presence::Mandatory, Some(false)) => ask(format!(
            "“{table}” tablosunun geometri sütunu her satırda Z ister; Z'siz (z: false) eklenemez. Z'yi yazın (z: true; Z'siz nesneler 0 alır) ya da Z'siz bir tabloya yazın."
        )),
        (Presence::Prohibited, Some(true)) => ask(format!(
            "“{table}” tablosunun geometri sütunu Z almaz; Z'li (z: true) eklenemez. Z'yi yazmayın (z: false) ya da Z'li bir tabloya yazın."
        )),
        (_, None) => {
            let Some(own) = own else {
                return Ok(column);
            };
            if own.fits(column) {
                // A column whose Z is optional takes each row as the layer has it.
                return Ok(if column == Presence::Optional {
                    own.z()
                } else {
                    column
                });
            }
            if plan.moving
                && let Own::Objects(zs) = own
                && let Some(why) = zs.unfit_move(table, column)
            {
                return Err(fail(codes::UNWRITABLE_OBJECTS, why, "layer"));
            }
            let said = own.said();
            match (column, own) {
                (Presence::Mandatory, Own::Objects(_)) => ask(format!(
                    "{said}; “{table}” tablosunun geometri sütunu her satırda Z ister. Z'yi yazın (z: true; Z'siz nesneler 0 alır) ya da Z'siz nesnelere kot verin (Kot ver › Sabit)."
                )),
                (Presence::Mandatory, Own::Column { .. }) => ask(format!(
                    "{said}; “{table}” tablosunun geometri sütunu her satırda Z ister. Z'yi yazın (z: true; Z'siz satırlar 0 alır) ya da Z'siz bir tabloya yazın."
                )),
                _ => ask(format!(
                    "{said}; “{table}” tablosunun geometri sütunu Z almaz. Z'leri yazmayın (z: false) ya da Z'li bir tabloya yazın."
                )),
            }
        }
    }
}
