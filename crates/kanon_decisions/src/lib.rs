//! MADR decision records, and the `@adr-NNNN` tags that link scenarios to them.

mod record;
mod tags;

pub use record::{Record, Status, read_records};
pub use tags::{TagUse, check_code, check_tags, tag_uses};
