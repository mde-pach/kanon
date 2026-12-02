//! The documentation model built from a passing run, and the checks on the hand-written
//! Markdown it includes. Rendering the model is left to each language's package.

mod ids;
mod join;
mod links;
pub mod model;
mod run;
mod site;

pub use join::join;
pub use links::{check_links, documents};
pub use model::{Site, schema};
pub use run::{FixtureInfo, Run, StepInfo};
pub use site::{PAGES_FILE, PagesError, build, write};
