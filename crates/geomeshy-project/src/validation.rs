//! Turn a build report into findings a person can act on.

use serde_json::{json, Value};

/// `{state, items}`. `state` is `failed`, `warnings` or `passed` and describes only the
/// checks listed here: it is not a claim that an asset is ready for a game.
pub fn findings(report: &Value) -> Value {
    let mut items = Vec::new();
    let mut add = |level: &str, code: &str, data: Value| items.push(json!({"level": level, "code": code, "data": data}));
    let checks = report["checks"].as_object();
    for (name, c) in checks.into_iter().flatten() {
        if c["ok"] != json!(true) {
            add("error", "expectation_failed", json!({"name": name, "value": c["value"], "range": c["range"]}));
        }
    }
    if checks.is_none_or(|c| c.is_empty()) {
        add("info", "no_expectations", json!({}));
    }
    // Open sheets such as capes and leaves are valid, so open edges are only information.
    for (key, level) in [("degenerate_tris", "warning"), ("nonmanifold_edges", "warning"), ("open_edges", "info")] {
        let n = report[key].as_u64().unwrap_or(0);
        if n > 0 {
            add(level, key, json!({"count": n}));
        }
    }
    for w in report["warnings"].as_array().into_iter().flatten() {
        add("warning", "engine", json!({"text": w}));
    }
    let has = |l: &str| items.iter().any(|i| i["level"] == json!(l));
    let state = if has("error") { "failed" } else if has("warning") { "warnings" } else { "passed" };
    json!({"state": state, "items": items})
}
