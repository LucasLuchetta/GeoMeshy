//! Durable project store and event protocol.
//!
//! A project is any folder with a `.geomeshy/` directory. Everything that builds models
//! (the MCP server, the CLI, workers started by GeoMeshy Studio) writes here directly, so
//! nothing depends on a daemon being alive. Files on disk are the source of truth; the
//! event journal only tells readers when to look again.
//!
//! ```text
//! .geomeshy/
//!   project.json            identity and schema version
//!   assets/<id>.json        one record per model file, with a pointer to its current version
//!   versions/<id>.json      immutable: parent, source, artifacts, validation
//!   operations/<id>.json    what is running or ran, with a heartbeat
//!   requests/<id>.json      what the user asked agents for, and the picture that goes with it
//!   agents/<id>.json        live agent sessions, with a heartbeat
//!   objects/<aa>/<sha256>   content-addressed sources, GLBs, sheets and reports
//!   trash/                  deleted records, until the trash is emptied
//!   previews/<op>.glb       latest unfinished or preview geometry; pruned
//!   journal/<n>.jsonl       append-only events
//! ```
//!
//! This crate knows nothing about geometry. See docs/studio-architecture.md.

mod files;
mod knobs;
mod measures;
mod textures;
mod lineage;
mod models;
mod operation;
mod requests;
mod storage;
mod store;
mod validation;

pub use files::{config_dir, nonce_hex, read_json, scoped, sha256_hex, write_atomic, write_json, LIBRARY};
pub use knobs::{knobs, sample, set_knobs, spread, Knob};
pub use measures::{measures, pictures, reference, set_reference};
pub use textures::set_textures;
pub use models::{beside, complete_imports, discover, imports, outside_file};
pub use operation::{Operation, Session};
pub use requests::NewRequest;
pub use store::{Actor, Store, VersionInput};
pub use validation::findings;

/// Version of the event and state format. Readers ignore unknown event types and fields;
/// this number changes only when an existing field changes meaning.
pub const PROTOCOL: u64 = 1;
/// Version of the files in `.geomeshy/`.
pub const SCHEMA: u64 = 1;
/// Name of the project directory.
pub const DIR: &str = ".geomeshy";

#[cfg(test)]
mod tests;
