//! A new project asked by name (docs/adr/0245): what the headless host, the Python SDK (`Document.new`) and the MCP
//! server's `drawing.new` take. It is an architectural drawing (docs/adr/9500), local or on a coordinate system. What it
//! cannot be (a unit for a project with a coordinate system, an unknown system) is refused here rather than dropped,
//! since a script cannot see what was ignored.
//!
//! Geometry stays in metres in the project's plane whatever the unit; the drawing unit is only how the windows read and
//! write lengths (docs/adr/0165 §2).

use kentos_contracts::{DrawingFont, DrawingUnit};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::crs::{LOCAL_SRID, system};
use crate::new_project::{NEW_PROJECT_NAME, NewProject};
use crate::scales::default_scale;

/// The fields a request may have, as the refusal of another names them.
pub const FIELDS: [&str; 5] = ["name", "srid", "drawingUnit", "plotScale", "drawingFont"];

/// The plot scale of a project on a coordinate system when none is asked: its plan's (1:N).
const SYSTEM_SCALE: f64 = 1000.0;

/// What a new project is asked with; none: the program's own choice.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewRequest {
    pub name: Option<String>,
    /// The coordinate system; 0, or none: a local drawing.
    pub srid: Option<u32>,
    /// A local project's unit (mm, cm, m).
    pub drawing_unit: Option<DrawingUnit>,
    /// The plot scale's denominator (100: 1:100).
    pub plot_scale: Option<f64>,
    pub drawing_font: Option<DrawingFont>,
}

/// Why a request makes no project: a stable code and the reason in Turkish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// `invalid_input`, or `unknown_system` for a system the registry lacks.
    pub code: &'static str,
    pub message: String,
}

fn invalid(message: impl Into<String>) -> Refusal {
    Refusal {
        code: "invalid_input",
        message: message.into(),
    }
}

fn field<T: DeserializeOwned>(
    fields: &Map<String, Value>,
    key: &str,
    what: &str,
) -> Result<Option<T>, Refusal> {
    match fields.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => serde_json::from_value(v.clone())
            .map(Some)
            .map_err(|_| invalid(format!("{key}: {what} olmalı."))),
    }
}

impl NewRequest {
    /// A request from its JSON object (camelCase names; null is absent).
    pub fn read(input: &Value) -> Result<Self, Refusal> {
        let empty = Map::new();
        let fields = match input {
            Value::Null => &empty,
            Value::Object(f) => f,
            _ => return Err(invalid("Yeni çizimin seçenekleri bir JSON nesnesi olmalı.")),
        };
        if let Some(other) = fields.keys().find(|k| !FIELDS.contains(&k.as_str())) {
            return Err(invalid(format!(
                "“{other}” yeni çizimin bir seçeneği değil: {}.",
                FIELDS.join(", ")
            )));
        }
        Ok(Self {
            name: field(fields, "name", "metin")?,
            srid: field(
                fields,
                "srid",
                "bir EPSG kodu (ör. 5256) ya da yerel için 0",
            )?,
            drawing_unit: field(fields, "drawingUnit", "mm, cm ya da m")?,
            plot_scale: field(fields, "plotScale", "çizim ölçeğinin paydası (100: 1:100)")?,
            drawing_font: field(
                fields,
                "drawingFont",
                "bilinen bir yazı tipi (barlow, arimo …)",
            )?,
        })
    }

    /// The project these choices make.
    pub fn project(&self) -> Result<NewProject, Refusal> {
        let srid = self.srid.unwrap_or(LOCAL_SRID);
        let local = srid == LOCAL_SRID;
        if system(srid).is_none() {
            return Err(Refusal {
                code: "unknown_system",
                message: format!(
                    "EPSG:{srid} bu sürümde tanımlı değil; listeden bir sistem seçin."
                ),
            });
        }
        if !local && self.drawing_unit.is_some_and(|u| u != DrawingUnit::M) {
            return Err(invalid(
                "drawingUnit yalnız yerel (koordinat sistemsiz) projede seçilir; koordinat sistemli proje metrede çizilir.",
            ));
        }
        if let Some(s) = self.plot_scale
            && !(s.is_finite() && s > 0.0)
        {
            return Err(invalid(
                "plotScale sıfırdan büyük bir sayı olmalı (100: 1:100).",
            ));
        }
        let name = self.name.as_deref().unwrap_or(NEW_PROJECT_NAME).trim();
        if name.is_empty() {
            return Err(invalid("Proje adı boş olamaz."));
        }
        let unit = self.drawing_unit.unwrap_or(DrawingUnit::M);
        Ok(NewProject {
            name: name.to_owned(),
            srid,
            plot_scale: self.plot_scale.unwrap_or(if local {
                default_scale(unit)
            } else {
                SYSTEM_SCALE
            }),
            drawing_font: self.drawing_font.unwrap_or(DrawingFont::NEW_PROJECT),
            drawing_unit: local.then_some(unit),
            building: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn made(input: Value) -> Result<NewProject, Refusal> {
        NewRequest::read(&input)?.project()
    }

    #[test]
    fn a_local_project_starts_at_its_unit_s_scale() {
        let p = made(json!({ "name": " Daire ", "drawingUnit": "mm" })).expect("a project");
        assert_eq!(
            p,
            NewProject {
                name: "Daire".into(),
                srid: LOCAL_SRID,
                plot_scale: 1.0,
                // A new project's typeface when none is asked (docs/adr/9311).
                drawing_font: DrawingFont::NEW_PROJECT,
                drawing_unit: Some(DrawingUnit::Mm),
                building: true,
            }
        );
        // srid 0 says the same.
        assert_eq!(
            made(json!({ "name": "Daire", "srid": 0, "drawingUnit": "mm" })),
            Ok(p)
        );
        // Nothing asked: a building in metres at 1:100, in no coordinate system.
        let plain = made(Value::Null).expect("a project");
        assert_eq!(
            (plain.name.as_str(), plain.srid, plain.plot_scale),
            (NEW_PROJECT_NAME, LOCAL_SRID, 100.0)
        );
        assert_eq!(made(json!({ "srid": null })), Ok(plain));
    }

    #[test]
    fn a_project_on_a_system_is_metres_at_a_plan_s_scale() {
        let p = made(json!({ "srid": 5256 })).expect("a project");
        assert_eq!((p.srid, p.plot_scale, p.drawing_unit), (5256, 1000.0, None));
        assert_eq!(
            made(json!({ "srid": 5256, "drawingUnit": "m", "plotScale": 200 }))
                .map(|p| (p.plot_scale, p.drawing_unit)),
            Ok((200.0, None))
        );
    }

    /// A building's drawing (docs/adr/9500), on a coordinate system too.
    #[test]
    fn what_is_made_is_a_building_s() {
        use kentos_contracts::{CadWork, Workspace};
        for input in [json!({}), json!({ "srid": 5256 })] {
            let drawing =
                crate::new_project::new_project(&made(input).expect("a project")).expect("made");
            assert_eq!(drawing.settings.workspace, Some(Workspace::Cad));
            assert_eq!(drawing.settings.cad_work, Some(CadWork::Architecture));
            assert!(drawing.settings.arch.is_some());
        }
    }

    #[test]
    fn what_a_project_cannot_be_is_refused_with_its_reason() {
        let refused = |input: Value| made(input).expect_err("refused");
        for input in [
            json!({ "srid": 5256, "drawingUnit": "mm" }),
            json!({ "srid": 5256, "plotScale": 0 }),
            json!({ "drawingUnit": "inch" }),
            json!({ "unit": "mm" }),
            json!({ "workspace": "cad" }),
            json!({ "cadWork": "architecture" }),
            json!({ "coords": "local" }),
            json!({ "province": 58 }),
            json!([1]),
        ] {
            assert_eq!(refused(input.clone()).code, "invalid_input", "{input}");
        }
        assert!(
            refused(json!({ "province": 58 }))
                .message
                .contains("“province”")
        );
        assert_eq!(
            refused(json!({ "name": " " })).message,
            "Proje adı boş olamaz."
        );
        assert_eq!(
            refused(json!({ "srid": 4 })),
            Refusal {
                code: "unknown_system",
                message: "EPSG:4 bu sürümde tanımlı değil; listeden bir sistem seçin.".into(),
            }
        );
    }
}
