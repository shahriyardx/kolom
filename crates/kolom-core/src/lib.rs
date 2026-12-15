//! Kolom core: Bangla phonetic typing on top of riti.

mod avro;
pub mod emoji;
pub mod english;
pub mod ffi;
pub mod files;
mod handle;
pub mod import;
pub mod keys;
pub mod paths;
mod rank;
pub mod session;
pub mod settings;
pub mod stats;
pub mod status;
pub mod words;

pub use handle::{KeyKind, Mods, Outcome};
pub use paths::Paths;
pub use session::{Session, View};
pub use settings::Settings;
pub use stats::Stats;
pub use status::Status;
