//! What a usage trace does in Farklı kaydet (plan/bakim.md BK-102): its title, and the message a control of it sends,
//! by the words the window shows. A list is picked by its item's words, a field filled, a switch set; Z'ler once the
//! command asked about the Zs. A control the window does not show for the format, or one already so, sends nothing or
//! is refused with what is there instead.

use kentos_commands::ZMove;

use super::{
    EXISTING, EXTENTS, Event, ExportEncoding, ExportExisting, ExportFormat, ExportWindow, FORMATS,
    GEOMETRIES, SYMBOLS, ZS, existing_label, extent_label, format_label, geometry_label, message,
    wgs84_only, z_label,
};
use crate::app::{App, Message};
use crate::exchange::zs;
use crate::traces::Control;

/// The encodings' words, in the list's order.
pub(super) const ENCODINGS: [&str; 2] = ["UTF-8", "Windows-1254 (Türkçe Windows)"];

/// The index of `item` among `labels`, or why there is none.
fn at(
    field: &str,
    labels: impl IntoIterator<Item = &'static str>,
    item: &str,
) -> Result<usize, String> {
    labels
        .into_iter()
        .position(|l| l == item)
        .ok_or_else(|| format!("{field}: “{item}” seçeneği yok"))
}

impl ExportWindow {
    /// The window's title, as it shows it.
    pub(super) fn title_shown(&self) -> String {
        if self.selected {
            format!("Seçilenleri farklı kaydet — {}", self.title)
        } else {
            format!("Farklı kaydet — {}", self.title)
        }
    }

    /// The list of Ne yapılsın for the format: a table's two ways only for a table, no file to overwrite in PostGIS.
    pub(super) fn existing_shown(&self) -> Vec<&'static str> {
        EXISTING
            .iter()
            .filter(|e| {
                self.table() || !matches!(e, ExportExisting::ReplaceLayer | ExportExisting::Append)
            })
            .filter(|e| {
                !(self.format == ExportFormat::Postgis && **e == ExportExisting::OverwriteFile)
            })
            .map(|e| existing_label(*e))
            .collect()
    }
}

impl App {
    /// Farklı kaydet's title, as a usage trace names it.
    pub(crate) fn layer_export_title(&self) -> String {
        self.gis
            .layer_export
            .as_ref()
            .map_or_else(|| "Farklı kaydet".to_owned(), ExportWindow::title_shown)
    }

    /// The message a usage trace's `control` sends in Farklı kaydet.
    pub(crate) fn layer_export_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        let w = self
            .gis
            .layer_export
            .as_ref()
            .ok_or("Farklı kaydet açık değil")?;
        let set =
            |now: bool, on: bool, event: fn(bool) -> Event| (now != on).then(|| message(event(on)));
        let pick =
            |now: usize, i: usize, event: fn(usize) -> Event| (now != i).then(|| message(event(i)));
        let fill = |now: &str, text: &str, event: fn(String) -> Event| {
            (now != text).then(|| message(event(text.to_owned())))
        };
        // While it writes, only Durdur.
        if w.running {
            return match control {
                Control::Press("Durdur") => Ok((!w.stopping).then(|| message(Event::Stop))),
                other => Err(format!(
                    "Dışa aktarım sürerken yalnız Durdur var; {other} yok"
                )),
            };
        }
        let format_at = FORMATS.iter().position(|f| *f == w.format).unwrap_or(0);
        Ok(match control {
            Control::Press("Vazgeç") => Some(message(Event::Close)),
            Control::Press("Dışa aktar") => Some(message(Event::Run)),
            Control::Press("Gözat…") if w.format != ExportFormat::Postgis => {
                Some(message(Event::Browse))
            }
            Control::Press("Tümünü seç") => Some(message(Event::AllFields(true))),
            Control::Press("Hiçbirini seçme") => Some(message(Event::AllFields(false))),
            Control::Pick("Biçim", item) => pick(
                format_at,
                at("Biçim", FORMATS.iter().map(|f| format_label(*f)), item)?,
                Event::Format,
            ),
            Control::Pick("Bağlantı", item) if w.format == ExportFormat::Postgis => {
                let list = kentos_postgis::connections::store().list();
                let i = list
                    .iter()
                    .position(|c| c.name == item)
                    .ok_or_else(|| format!("Bağlantı: “{item}” kayıtlı değil"))?;
                (w.connection != Some(i)).then(|| message(Event::Connection(i)))
            }
            Control::Fill("Şema", text) if w.format == ExportFormat::Postgis => {
                fill(&w.schema, text, Event::Schema)
            }
            Control::Fill("Dosya", text) if w.format != ExportFormat::Postgis => {
                fill(&w.path, text, Event::Path)
            }
            Control::Fill("Tablo adı", text) if w.table() => fill(&w.name, text, Event::Name),
            Control::Fill("Belge adı", text) if w.format == ExportFormat::Kml => {
                fill(&w.name, text, Event::Name)
            }
            Control::Pick("Koordinat sistemi", item) if !wgs84_only(w) => {
                let (label, own) = self.export_default_system(w);
                let project = self
                    .document
                    .as_ref()
                    .map_or(0, |d| d.model.settings().srid);
                let rows = crate::system_select::rows(label, own, project);
                let srid = rows
                    .iter()
                    .find(|(_, words)| words == item)
                    .map(|(srid, _)| *srid)
                    .ok_or_else(|| format!("Koordinat sistemi: “{item}” seçeneği yok"))?;
                (w.srid != srid).then(|| message(Event::Srid(srid)))
            }
            Control::Pick("Kodlama", item)
                if matches!(w.format, ExportFormat::Shapefile | ExportFormat::Csv) =>
            {
                let now = usize::from(w.encoding == ExportEncoding::Windows1254);
                pick(now, at("Kodlama", ENCODINGS, item)?, Event::Encoding)
            }
            Control::Check("Yalnız seçilenleri yaz", on) => set(w.selected, on, Event::Selected),
            Control::Pick("Kapsam", item) => {
                let now = EXTENTS.iter().position(|e| *e == w.extent).unwrap_or(0);
                pick(
                    now,
                    at("Kapsam", EXTENTS.iter().map(|e| extent_label(*e)), item)?,
                    Event::Extent,
                )
            }
            Control::Fill("Süzgeç (İfadeyle seç'in dili)", text) => {
                fill(&w.filter, text, Event::Filter)
            }
            Control::Pick("Geometri türü", item) => {
                let now = GEOMETRIES
                    .iter()
                    .position(|g| *g == w.geometry)
                    .unwrap_or(0);
                pick(
                    now,
                    at(
                        "Geometri türü",
                        GEOMETRIES.iter().map(|g| geometry_label(*g)),
                        item,
                    )?,
                    Event::Geometry,
                )
            }
            Control::Check("Çok parçalıya zorla", on) => set(w.multi, on, Event::Multi),
            Control::Pick("Z boyutu", item) => {
                let now = ZS.iter().position(|z| *z == w.z).unwrap_or(0);
                pick(
                    now,
                    at("Z boyutu", ZS.iter().map(|z| z_label(*z)), item)?,
                    Event::Z,
                )
            }
            Control::Pick(zs::ZS, zs::TURN) if w.offers_zs() => {
                Some(message(Event::ZMove(ZMove::Geoid)))
            }
            Control::Pick(zs::ZS, zs::DROP) if w.offers_zs() => {
                Some(message(Event::ZMove(ZMove::Drop)))
            }
            Control::Check("M boyutunu yaz", on) => set(w.m, on, Event::M),
            Control::Fill("Açıklama", text) if w.table() => {
                fill(&w.description, text, Event::Description)
            }
            Control::Fill("Anahtar sütunu", text) if w.table() => fill(&w.key, text, Event::Key),
            Control::Fill("Geometri sütunu", text) if w.table() => {
                fill(&w.geometry_column, text, Event::GeometryColumn)
            }
            Control::Check("Mekânsal dizin yap", on) if w.table() => {
                set(w.spatial_index, on, Event::SpatialIndex)
            }
            Control::Fill("Ayırıcı", text) if w.format == ExportFormat::Csv => {
                fill(&w.separator, text, Event::Separator)
            }
            Control::Check("Noktaları X ve Y sütunlarıyla yaz (WKT yerine)", on)
                if w.format == ExportFormat::Csv =>
            {
                set(w.xy, on, Event::Xy)
            }
            Control::Check("Proje koordinatlarıyla yaz (eski crs üyesiyle)", on)
                if w.format == ExportFormat::Geojson =>
            {
                set(w.project_coordinates, on, Event::ProjectCoordinates)
            }
            Control::Pick("Semboller", item) if w.format == ExportFormat::Kml => {
                let now = SYMBOLS
                    .iter()
                    .position(|(s, _)| *s == w.symbols)
                    .unwrap_or(0);
                pick(
                    now,
                    at("Semboller", SYMBOLS.iter().map(|(_, l)| *l), item)?,
                    Event::Symbols,
                )
            }
            Control::Check("Katmanın veri kümesi bilgisini üst veri olarak yaz", on)
                if w.format == ExportFormat::Gpkg =>
            {
                set(w.metadata, on, Event::Metadata)
            }
            Control::Check("Yazılan tabloyu haritaya ekle", on) if w.table() => {
                set(w.add_to_map, on, Event::AddToMap)
            }
            Control::Pick("Ne yapılsın", item) => {
                at("Ne yapılsın", w.existing_shown(), item)?;
                let pos = EXISTING
                    .iter()
                    .position(|e| existing_label(*e) == item)
                    .unwrap_or(0);
                (w.existing != EXISTING[pos]).then(|| message(Event::Existing(pos)))
            }
            other => return Err(format!("{}: {other} denetimi yok", w.title_shown())),
        })
    }
}
