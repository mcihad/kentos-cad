//! KentOS's native project model (TODOS.md §3): the coordinate system registry ([`crs`]), the project's systems as the
//! transforms read them ([`systems`], docs/adr/0168), its variables as Proje ayarları › Değişkenler types them
//! ([`variable_form`]) and the `@` values its texts read ([`variables`]), the scales a drawing is made at ([`scales`]),
//! the drawing a new project starts as ([`new_project`]) and the same choices asked by name from a script or an agent
//! ([`new_request`]). The desktop and the headless command host (Python, AI) use the same.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod crs;
pub mod facts;
/// Numbers as the user reads them: the document's own, so that a dimension recipe places its values by the text a
/// reader sees (docs/adr/0730 §2).
pub use kentos_domain::format;
pub mod new_project;
pub mod new_request;
pub mod scales;
pub mod systems;
pub mod variable_form;
pub mod variables;
pub mod wkt2;
