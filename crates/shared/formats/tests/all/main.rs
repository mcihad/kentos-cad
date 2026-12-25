//! The formats crate's integration tests as one binary: every module is a test
//! file of its own, the ones run alone (by `--test`) beside this folder.
//! One binary links once where each file was linked on its own.
//! A codec's files build with its feature (docs/adr/8054 §11): `--no-default-features` runs the rest.

#[cfg(feature = "dxf")]
mod cad_io;
#[cfg(feature = "dxf")]
mod cad_sheet;
#[cfg(feature = "dxf")]
mod cad_spatial;
#[cfg(feature = "dxf")]
mod dimension_text_style;
#[cfg(feature = "dxf")]
mod dxf;
mod dxf_bridge;
#[cfg(feature = "dxf")]
mod dxf_units;
#[cfg(feature = "dxf")]
mod dxf_units_once;
mod exif;
#[cfg(feature = "geotiff")]
mod geotiff;
#[cfg(feature = "dxf")]
mod import_decisions;
mod lin;
mod pat;
#[cfg(feature = "pdf")]
mod pdf;
#[cfg(feature = "spreadsheet")]
mod table_file;
#[cfg(feature = "dxf")]
mod table_style_dxf;
#[cfg(feature = "spreadsheet")]
mod workbook;
#[cfg(feature = "spreadsheet")]
mod workbook_timing;
