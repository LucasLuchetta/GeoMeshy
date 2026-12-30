//! Agent feedback: geometric checks, named-component diagnostics, revision guards,
//! component plans and reference-aware critique.
//!
//! Port of `check.py`, `quality.py`, `plan.py` and `critic.py`. Reports are JSON
//! (`serde_json::Value`) with the same keys as the Python engine, so agents and
//! tools read them the same way.

pub mod check;
pub mod critic;
pub mod likeness;
pub mod plan;
pub mod quality;

pub type Result<T> = std::result::Result<T, String>;

/// Round to `d` decimals.
pub fn round(x: f64, d: i32) -> f64 {
    let k = 10f64.powi(d);
    let r = (x * k).round() / k;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}
