//! Named-component diagnostics and deterministic revision guards.
//!
//! Reports measure geometry, not artistic quality. Intentional separations and
//! intersections are common in game assets; they are not automatic failures.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use geomeshy_mesh::Mesh;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::check::topology;
use crate::round;

/// Schema 2: Rust engine fingerprints (integer quantization). Schema 1 reports came
/// from the Python engine and are not comparable.
pub const SCHEMA: u64 = 2;

/// Independent of vertex indexing, face order and cyclic triangle rotation.
/// Preserves winding and face colors; quantizes to 10 micrometers.
pub fn fingerprint(m: &Mesh) -> String {
    let q = |x: f64| (x * 1e5).round() as i64;
    let mut rows: Vec<Vec<i64>> = (0..m.f.len())
        .map(|i| {
            let pts: Vec<[i64; 3]> = m.tri(i).iter().map(|p| [q(p.x), q(p.y), q(p.z)]).collect();
            let order = (0..3)
                .map(|s| [pts[s], pts[(s + 1) % 3], pts[(s + 2) % 3]])
                .min()
                .unwrap();
            let mut row: Vec<i64> = order.iter().flatten().copied().collect();
            row.extend(m.c[i].map(q));
            row
        })
        .collect();
    rows.sort();
    let mut h = Sha256::new();
    for r in rows {
        for x in r {
            h.update(x.to_le_bytes());
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Aggregate repeated names, using only vertices referenced by each part.
pub fn component_report(mesh: &Mesh) -> Value {
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for g in mesh.grp() {
        if g.end > g.start {
            groups.entry(g.name).or_default().extend(g.start..g.end);
        }
    }
    let mut comps = serde_json::Map::new();
    for (name, ix) in groups {
        let part = mesh.subset(&ix, &name);
        let t = topology(&part);
        let (lo, hi) = part.bounds();
        let d = hi - lo;
        comps.insert(
            name.clone(),
            json!({
                "triangles": part.f.len(),
                "bounds_m": [lo.to_array(), hi.to_array()],
                "size_m": {"width": round(d.x, 3), "height": round(d.y, 3), "depth": round(d.z, 3)},
                "connected_components": t.parts,
                "open_edges": t.open_edges,
                "nonmanifold_edges": t.nonmanifold_edges,
                "degenerate_tris": t.degenerate_tris,
                "fingerprint": fingerprint(&part),
                "smooth": mesh.smooth.contains(&name),
                "metal": mesh.metal.contains(&name),
                "glow": mesh.glow.contains(&name),
            }),
        );
    }
    json!({"schema": SCHEMA, "components": comps})
}

/// Edit scope for [`compare_reports`].
#[derive(Clone, Debug)]
pub struct Scope {
    /// `None`: any part may change. `Some`: only these may change or be added.
    pub allow_changes: Option<Vec<String>>,
    pub allow_removals: Vec<String>,
    pub min_triangle_ratio: f64,
}

impl Default for Scope {
    fn default() -> Self {
        Scope {
            allow_changes: None,
            allow_removals: Vec::new(),
            min_triangle_ratio: 0.6,
        }
    }
}

const SAME_KEYS: [&str; 8] = [
    "fingerprint",
    "smooth",
    "metal",
    "glow",
    "material",
    "texture",
    "joint",
    "animation_tracks",
];
const METRICS: [&str; 4] = [
    "open_edges",
    "nonmanifold_edges",
    "degenerate_tris",
    "connected_components",
];

/// Compare reports; explicit scope protects parts outside a targeted edit.
///
/// A topology increase is a warning, not a rejection: open sheets and intentional
/// disconnected layers can be valid. Triangle loss is a heuristic warning, never a
/// proxy for visual quality.
pub fn compare_reports(before: &Value, after: &Value, scope: &Scope) -> crate::Result<Value> {
    if !(0.0..=1.0).contains(&scope.min_triangle_ratio) {
        return Err("min_triangle_ratio must be between 0 and 1".into());
    }
    if before["schema"] != json!(SCHEMA) || after["schema"] != json!(SCHEMA) {
        return Err("unsupported component report schema; rebuild both models".into());
    }
    let (old, new) = match (
        before["components"].as_object(),
        after["components"].as_object(),
    ) {
        (Some(a), Some(b)) => (a, b),
        _ => return Err("report has no components".into()),
    };
    let allowed: Option<HashSet<&str>> = scope
        .allow_changes
        .as_ref()
        .map(|v| v.iter().map(String::as_str).collect());
    let removals: HashSet<&str> = scope.allow_removals.iter().map(String::as_str).collect();
    let ok_keys: BTreeSet<&str> = old.keys().map(String::as_str).collect();
    let nk_keys: BTreeSet<&str> = new.keys().map(String::as_str).collect();
    let removed: Vec<&str> = ok_keys.difference(&nk_keys).copied().collect();
    let added: Vec<&str> = nk_keys.difference(&ok_keys).copied().collect();
    let (mut changed, mut unchanged, mut errors, mut warnings) = (vec![], vec![], vec![], vec![]);
    for name in &removed {
        if !removals.contains(name) {
            errors.push(json!({"part": name, "code": "unexpected_removal"}));
        }
    }
    let num = |v: &Value, k: &str| v[k].as_f64().unwrap_or(0.0);
    for name in ok_keys.intersection(&nk_keys) {
        let (a, b) = (&old[*name], &new[*name]);
        if SAME_KEYS.iter().all(|k| a.get(*k) == b.get(*k)) {
            unchanged.push(*name);
        } else {
            changed.push(*name);
            if allowed.as_ref().is_some_and(|al| !al.contains(name)) {
                errors.push(json!({"part": name, "code": "outside_edit_scope"}));
            }
            if num(b, "triangles") < num(a, "triangles") * scope.min_triangle_ratio {
                warnings.push(json!({"part": name, "code": "triangle_loss", "before": a["triangles"], "after": b["triangles"]}));
            }
        }
        // Topology metrics can change below the fingerprint's position precision.
        for m in METRICS {
            if num(b, m) > num(a, m) {
                warnings.push(json!({"part": name, "code": format!("{m}_increased"), "before": a[m], "after": b[m]}));
            }
        }
    }
    if let Some(al) = &allowed {
        for name in &added {
            if !al.contains(name) {
                errors.push(json!({"part": name, "code": "unexpected_addition"}));
            }
        }
    }
    Ok(
        json!({"ok": errors.is_empty(), "removed": removed, "added": added, "changed": changed,
              "unchanged": unchanged, "errors": errors, "warnings": warnings}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_core::Vec3;

    fn tetra(name: &str, x: f64) -> Mesh {
        let v = vec![
            Vec3::new(x, 0.0, 0.0),
            Vec3::new(x + 1.0, 0.0, 0.0),
            Vec3::new(x, 1.0, 0.0),
            Vec3::new(x, 0.0, 1.0),
        ];
        Mesh::new(
            v,
            vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
            [0.8; 3],
        )
        .named(name)
    }
    fn plus(a: &Mesh, b: &Mesh) -> Mesh {
        a.add(b)
    }
    fn scope(ch: &[&str], rm: &[&str]) -> Scope {
        Scope {
            allow_changes: Some(ch.iter().map(|s| s.to_string()).collect()),
            allow_removals: rm.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn local_bounds_and_repeated_names() {
        let model = plus(
            &plus(&tetra("body", 0.0), &tetra("eye", 10.0)),
            &tetra("eye", 12.0),
        );
        let parts = &component_report(&model)["components"];
        assert_eq!(parts["body"]["size_m"]["width"], json!(1.0));
        assert_eq!(parts["eye"]["triangles"], json!(8));
        assert_eq!(parts["eye"]["connected_components"], json!(2));
        assert_eq!(parts["eye"]["bounds_m"][0][0], json!(10.0));
    }

    #[test]
    fn edit_scope() {
        let before = component_report(&plus(&tetra("body", 0.0), &tetra("eye", 2.0)));
        let after = component_report(&plus(&tetra("body", 0.0), &tetra("eye", 3.0)));
        assert_eq!(
            compare_reports(&before, &after, &scope(&["eye"], &[])).unwrap()["ok"],
            json!(true)
        );
        let fail = compare_reports(&before, &after, &scope(&["body"], &[])).unwrap();
        assert_eq!(fail["ok"], json!(false));
        assert_eq!(fail["changed"], json!(["eye"]));
    }

    #[test]
    fn removal_and_addition() {
        let a = component_report(&plus(&tetra("body", 0.0), &tetra("eye", 2.0)));
        let b = component_report(&plus(&tetra("body", 0.0), &tetra("nose", 2.0)));
        assert_eq!(
            compare_reports(&a, &b, &Scope::default()).unwrap()["ok"],
            json!(false)
        );
        assert_eq!(
            compare_reports(&a, &b, &scope(&["nose"], &["eye"])).unwrap()["ok"],
            json!(true)
        );
    }

    #[test]
    fn comparison_detects_a_newly_degenerate_face_at_the_same_fingerprint() {
        let thin = |height| {
            Mesh::new(
                vec![
                    Vec3::new(0.0, 0.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                    Vec3::new(0.5, height, 0.0),
                ],
                vec![[0, 1, 2]],
                [0.8; 3],
            )
            .named("sheet")
        };
        let before = component_report(&thin(3e-10));
        let after = component_report(&thin(1e-10));
        assert_eq!(
            before["components"]["sheet"]["fingerprint"],
            after["components"]["sheet"]["fingerprint"],
        );
        assert_eq!(before["components"]["sheet"]["degenerate_tris"], json!(0));
        assert_eq!(after["components"]["sheet"]["degenerate_tris"], json!(1));
        let diff = compare_reports(&before, &after, &Scope::default()).unwrap();
        assert_eq!(
            diff["warnings"],
            json!([{"part": "sheet", "code": "degenerate_tris_increased", "before": 0, "after": 1}]),
        );
        assert_eq!(diff["unchanged"], json!(["sheet"]));
        assert_eq!(diff["ok"], json!(true));
        let control = compare_reports(&after, &before, &Scope::default()).unwrap();
        assert_eq!(control["warnings"], json!([]));
    }

    #[test]
    fn fingerprint_ignores_face_order() {
        let a = tetra("body", 0.0);
        let mut b = a.clone();
        b.f.reverse();
        b.f.iter_mut().for_each(|t| t.rotate_left(1));
        let r = compare_reports(
            &component_report(&a),
            &component_report(&b),
            &Scope::default(),
        )
        .unwrap();
        assert_eq!(r["unchanged"], json!(["body"]));
    }

    #[test]
    fn material_change() {
        let a = tetra("body", 0.0);
        let r = compare_reports(
            &component_report(&a),
            &component_report(&a.glowing()),
            &Scope::default(),
        )
        .unwrap();
        assert_eq!(r["changed"], json!(["body"]));
    }

    #[test]
    fn topology_warning() {
        let a = tetra("body", 0.0);
        let mut b = a.clone();
        b.f.truncate(2);
        b.c.truncate(2);
        let r = compare_reports(
            &component_report(&a),
            &component_report(&b),
            &Scope::default(),
        )
        .unwrap();
        assert_eq!(r["ok"], json!(true));
        let codes: Vec<&str> = r["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| w["code"].as_str().unwrap())
            .collect();
        assert!(codes.contains(&"triangle_loss") && codes.contains(&"open_edges_increased"));
    }

    #[test]
    fn rejects_old_schema() {
        let a = component_report(&tetra("body", 0.0));
        let mut old = a.clone();
        old["schema"] = json!(1);
        assert!(compare_reports(&old, &a, &Scope::default()).is_err());
    }
}
