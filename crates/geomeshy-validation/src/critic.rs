//! Reference-aware diagnostics for registered foreground masks and landmarks.
//!
//! Masks must be aligned orthographic views with foreground white and background
//! black. No automatic camera matching or artistic judgment is implied.

use std::collections::BTreeMap;
use std::path::Path;

use geomeshy_render::Image;
use serde_json::{json, Value};

fn mask(path: &Path) -> crate::Result<(usize, usize, Vec<bool>)> {
    let im = Image::load(path)?;
    Ok((
        im.w,
        im.h,
        im.luma8().into_iter().map(|l| l >= 128).collect(),
    ))
}

pub fn compare_masks(reference: &Path, candidate: &Path) -> crate::Result<Value> {
    let (aw, ah, a) = mask(reference)?;
    let (bw, bh, b) = mask(candidate)?;
    let (na, nb) = (
        a.iter().filter(|x| **x).count(),
        b.iter().filter(|x| **x).count(),
    );
    if (aw, ah) != (bw, bh) || na == 0 || nb == 0 {
        return Err("masks must share a resolution and contain foreground".into());
    }
    let count = |f: &dyn Fn(bool, bool) -> bool| {
        a.iter().zip(&b).filter(|(x, y)| f(**x, **y)).count() as f64
    };
    let union = count(&|x, y| x || y);
    Ok(json!({
        "iou": count(&|x, y| x && y) / union,
        "missing_fraction": count(&|x, y| x && !y) / na as f64,
        "extra_fraction": count(&|x, y| y && !x) / nb as f64,
    }))
}

fn point(v: &Value) -> Option<(f64, f64)> {
    let a = v.as_array()?;
    if a.len() != 2 {
        return None;
    }
    let (x, y) = (a[0].as_f64()?, a[1].as_f64()?);
    ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some((x, y))
}

pub fn landmark_errors(
    reference: &Value,
    candidate: &Value,
) -> crate::Result<BTreeMap<String, f64>> {
    let (r, c) = match (reference.as_object(), candidate.as_object()) {
        (Some(r), Some(c)) => (r, c),
        _ => return Err("landmarks must be objects".into()),
    };
    let mut rk: Vec<&String> = r.keys().collect();
    let mut ck: Vec<&String> = c.keys().collect();
    rk.sort();
    ck.sort();
    if rk != ck {
        return Err("landmark names must match".into());
    }
    rk.into_iter()
        .map(|name| match (point(&r[name]), point(&c[name])) {
            (Some(a), Some(b)) => Ok((name.clone(), (a.0 - b.0).hypot(a.1 - b.1))),
            _ => Err("landmarks must be normalized 2D coordinates".into()),
        })
        .collect()
}

pub struct Thresholds {
    pub iou_min: f64,
    pub landmark_max: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds {
            iou_min: 0.85,
            landmark_max: 0.05,
        }
    }
}

pub fn diagnose(
    reference_mask: &Path,
    candidate_mask: &Path,
    reference_landmarks: Option<&Value>,
    candidate_landmarks: Option<&Value>,
    view: &str,
    t: &Thresholds,
) -> crate::Result<Value> {
    let metrics = compare_masks(reference_mask, candidate_mask)?;
    let mut issues = Vec::new();
    if metrics["iou"].as_f64().unwrap() < t.iou_min {
        issues.push(
            json!({"severity": "high", "part": "silhouette", "view": view,
            "evidence": metrics, "fix": "review missing and excess silhouette regions"}),
        );
    }
    let landmarks = match (reference_landmarks, candidate_landmarks) {
        (None, None) => BTreeMap::new(),
        (Some(a), Some(b)) => landmark_errors(a, b)?,
        _ => return Err("provide both landmark sets".into()),
    };
    for (name, error) in &landmarks {
        if *error > t.landmark_max {
            issues.push(json!({"severity": "medium", "part": name, "view": view,
                "evidence": {"normalized_distance": error},
                "fix": "inspect alignment and adjust the named landmark"}));
        }
    }
    Ok(
        json!({"view": view, "metrics": metrics, "landmarks": landmarks, "issues": issues,
              "requires_visual_review": true}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(dir: &Path, name: &str, dy: usize) -> std::path::PathBuf {
        let mut im = Image::new(20, 20, [0.0; 3]);
        for y in 2..10 {
            for x in 2..10 {
                im.set(x, y + dy, [1.0; 3]);
            }
        }
        let p = dir.join(name);
        im.save(&p).unwrap();
        p
    }

    #[test]
    fn critic() {
        let dir = std::env::temp_dir().join(format!("gm-critic-{}", std::process::id()));
        let (p, q) = (square(&dir, "a.png", 0), square(&dir, "b.png", 0));
        let r = diagnose(&p, &q, None, None, "front", &Thresholds::default()).unwrap();
        assert_eq!(r["metrics"]["iou"], json!(1.0));
        let q = square(&dir, "c.png", 5);
        let r = diagnose(
            &p,
            &q,
            Some(&json!({"tip": [0.2, 0.2]})),
            Some(&json!({"tip": [0.5, 0.5]})),
            "front",
            &Thresholds::default(),
        )
        .unwrap();
        assert!(r["metrics"]["iou"].as_f64().unwrap() < 0.85);
        assert_eq!(r["issues"].as_array().unwrap().len(), 2);
        assert!(diagnose(
            &p,
            &q,
            Some(&json!({})),
            None,
            "front",
            &Thresholds::default()
        )
        .is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
