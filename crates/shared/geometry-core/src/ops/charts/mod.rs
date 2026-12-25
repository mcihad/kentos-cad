//! Grafikler (docs/adr/0227, `kentos.charts/1`): the data ([`data`]), the six charts' models ([`model`]), the axes
//! ([`ticks`]), the drawing list ([`layout`]) with the text's estimated width ([`fonts`]) and the work kept between
//! calls ([`work`]). The independent reference is `scripts/fixtures/chart_cases.py`.

pub mod data;
pub mod fonts;
pub mod layout;
pub mod model;
pub mod ticks;
pub mod work;

pub use data::{Cell, Column, DataSet, Kind};
pub use layout::{Frame, Layout, Prim, Role};
pub use model::{Aggregate, ChartKind, Model, Sort, Spec};
pub use work::Work;
