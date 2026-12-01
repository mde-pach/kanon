//! The generated Markdown pages, and the checks on the hand-written Markdown they include.

mod links;
mod markdown;
mod pages;
mod run;

pub use links::{check_links, documents};
pub use pages::{Page, PagesError, build, write};
pub use run::{FixtureInfo, Run, StepInfo};
