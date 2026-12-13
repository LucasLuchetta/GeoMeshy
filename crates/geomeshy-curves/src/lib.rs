//! Parametric curves, closed 2D profiles and profile sweeps / lofts.
//!
//! Everything is deterministic and CPU-only. Curves are plain `Vec<Vec3>` polylines so
//! they feed the existing `tube` and the new `sweep` / `loft` unchanged.
//! The `loft` result exposes per-ring vertex indices, which later stitching and
//! skinning stages need to keep vertex provenance.

pub mod curve;
pub mod profile;
pub mod sweep;
pub mod spine;
pub mod strand;
pub use spine::SpineField;

pub use curve::{bezier, bspline, catmull_rom, frames, frames_with_reference, length, resample, Frame};
pub use profile::Profile;
pub use sweep::{loft, sweep, Lofted, Section, SweepSpec};
