//! The label engine (docs/adr/0212): where an object's label goes at a scale. The settings (`style`), the page's
//! geometry (`geom`), the words (`text`) and the placing (`engine`). Only a text linked to its object's label asks it
//! (`crate::ops::label_text`); `geom` serves the plan's geometry too.

pub mod engine;
pub mod geom;
pub mod style;
pub mod text;
