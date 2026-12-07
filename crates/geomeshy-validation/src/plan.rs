//! Declarative component plan for incremental builds.

use std::collections::{BTreeSet, HashSet};

use serde_json::{json, Value};

/// Validate a plan and return its parts.
pub fn validate_plan(plan: &Value) -> crate::Result<&Vec<Value>> {
    if plan.get("schema") != Some(&json!(1)) {
        return Err("plan schema must be 1".into());
    }
    let parts = match plan.get("parts").and_then(Value::as_array) {
        Some(p) if !p.is_empty() => p,
        _ => return Err("plan requires a nonempty parts list".into()),
    };
    let mut known: HashSet<&str> = HashSet::new();
    for p in parts {
        let p = p.as_object().ok_or("part must be an object")?;
        let name = match p.get("id").and_then(Value::as_str) {
            Some(n) if !n.trim().is_empty() && !known.contains(n) => n,
            other => {
                return Err(format!(
                    "invalid or duplicate part id: {}",
                    other.map(|s| format!("'{s}'")).unwrap_or("None".into())
                ))
            }
        };
        let parent = p.get("parent").filter(|v| !v.is_null());
        if let Some(par) = parent {
            if !par.as_str().is_some_and(|s| known.contains(s)) {
                return Err(format!("{name}: parent must precede child"));
            }
        }
        if let Some(v) = p.get("anchor_m") {
            let ok = v.as_array().is_some_and(|a| {
                a.len() == 3 && a.iter().all(|x| x.as_f64().is_some_and(f64::is_finite))
            });
            if !ok {
                return Err(format!("{name}: invalid anchor_m"));
            }
        }
        if let Some(v) = p.get("max_triangles") {
            if !v.as_u64().is_some_and(|n| n >= 1) {
                return Err(format!("{name}: invalid triangle budget"));
            }
        }
        if let Some(v) = p.get("max_gap_m") {
            if parent.is_none() || !v.as_f64().is_some_and(|g| g.is_finite() && g >= 0.0) {
                return Err(format!("{name}: invalid max_gap_m"));
            }
        }
        known.insert(name);
    }
    Ok(parts)
}

/// Check a build report against the plan. `complete` also requires every part.
pub fn check_plan(plan: &Value, report: &Value, complete: bool) -> crate::Result<Value> {
    let parts = validate_plan(plan)?;
    let actual = report["quality"]["components"]
        .as_object()
        .ok_or("report has no quality.components")?;
    let expected: BTreeSet<&str> = parts.iter().filter_map(|p| p["id"].as_str()).collect();
    let mut issues = Vec::new();
    let mut names: Vec<&String> = actual.keys().collect();
    names.sort();
    for name in names {
        if !expected.contains(name.as_str()) {
            issues.push(json!({"part": name, "code": "unplanned_part"}));
        }
    }
    for p in parts {
        let name = p["id"].as_str().unwrap();
        let Some(a) = actual.get(name) else {
            if complete {
                issues.push(json!({"part": name, "code": "missing_part"}));
            }
            continue;
        };
        let parent = p.get("parent").and_then(Value::as_str);
        if let Some(par) = parent {
            match actual.get(par) {
                None => issues.push(json!({"part": name, "code": "missing_parent"})),
                Some(b) => {
                    if let Some(max_gap) = p.get("max_gap_m").and_then(Value::as_f64) {
                        // AABB gap is a cheap lower bound on surface distance, not contact proof.
                        let v = |x: &Value, i: usize, j: usize| {
                            x["bounds_m"][i][j].as_f64().unwrap_or(0.0)
                        };
                        let gap = (0..3)
                            .map(|i| {
                                0f64.max(v(a, 0, i) - v(b, 1, i))
                                    .max(v(b, 0, i) - v(a, 1, i))
                                    .powi(2)
                            })
                            .sum::<f64>()
                            .sqrt();
                        if gap > max_gap + 1e-9 {
                            issues.push(
                                json!({"part": name, "code": "parent_bounds_gap", "gap_m": gap}),
                            );
                        }
                    }
                }
            }
        }
        if let Some(budget) = p.get("max_triangles").and_then(Value::as_u64) {
            if a["triangles"].as_u64().unwrap_or(0) > budget {
                issues.push(json!({"part": name, "code": "triangle_budget"}));
            }
        }
    }
    let missing: Vec<&str> = parts
        .iter()
        .filter_map(|p| p["id"].as_str())
        .filter(|n| !actual.contains_key(*n))
        .collect();
    let got: BTreeSet<&str> = actual.keys().map(String::as_str).collect();
    Ok(
        json!({"ok": issues.is_empty(), "issues": issues, "missing": missing, "complete": expected == got}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quality::component_report;
    use geomeshy_mesh::prims::box_;

    fn plan() -> Value {
        json!({"schema": 1, "parts": [{"id": "base"}, {"id": "arm", "parent": "base"}]})
    }

    #[test]
    fn parent_order() {
        assert!(validate_plan(
            &json!({"schema": 1, "parts": [{"id": "arm", "parent": "base"}, {"id": "base"}]})
        )
        .is_err());
        let report =
            json!({"quality": component_report(&box_(1.0, 1.0, 1.0, [0.8; 3]).named("base"))});
        assert_eq!(
            check_plan(&plan(), &report, false).unwrap()["ok"],
            json!(true)
        );
        assert_eq!(
            check_plan(&plan(), &report, true).unwrap()["ok"],
            json!(false)
        );
    }

    #[test]
    fn parent_bounds_gap() {
        let plan = json!({"schema": 1, "parts": [{"id": "base"}, {"id": "arm", "parent": "base", "max_gap_m": 0.1}]});
        let b = box_(1.0, 1.0, 1.0, [0.8; 3]);
        let report = json!({"quality": component_report(&b.named("base").add(&b.move_by(3.0, 0.0, 0.0).named("arm")))});
        assert_eq!(
            check_plan(&plan, &report, false).unwrap()["ok"],
            json!(false)
        );
    }

    #[test]
    fn rejects_bad_fields() {
        for bad in [
            json!({"schema": 2, "parts": [{"id": "a"}]}),
            json!({"schema": 1, "parts": []}),
            json!({"schema": 1, "parts": [{"id": "a"}, {"id": "a"}]}),
            json!({"schema": 1, "parts": [{"id": "a", "max_triangles": 0}]}),
            json!({"schema": 1, "parts": [{"id": "a", "max_gap_m": 0.1}]}),
            json!({"schema": 1, "parts": [{"id": "a", "anchor_m": [0, 1]}]}),
        ] {
            assert!(validate_plan(&bad).is_err(), "{bad}");
        }
    }
}
