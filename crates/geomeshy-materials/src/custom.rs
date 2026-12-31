//! Materials that are not in the catalog, written out in full where they are used.
//!
//! A recipe is a catalog line: `name | pattern | meters | depth | finish | colors | values
//! | tags`. A model holds the whole recipe, so it gives the same maps on any computer and
//! in every old version. Recipes come from models and agents, so only values within what
//! the catalog itself uses are accepted.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use serde_json::{json, Value};

use crate::{all, color, slug, Material, FINISHES};

/// Longest recipe; a model source accepts strings of this size.
const LONGEST: usize = 400;
/// Recipes are kept until the program ends.
const MOST: usize = 4000;

/// What the catalog uses of a pattern. Every pattern works with two colors.
pub(crate) struct Range {
    pub colors: (usize, usize),
    /// Smallest and largest value, and whether it is always a whole number.
    pub values: BTreeMap<&'static str, (f32, f32, bool)>,
    example: &'static str,
}

pub(crate) fn patterns() -> &'static BTreeMap<&'static str, Range> {
    static ALL: OnceLock<BTreeMap<&'static str, Range>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out: BTreeMap<&'static str, Range> = BTreeMap::new();
        for m in all().iter().filter(|m| m.finish.is_none()) {
            let n = m.colors.len();
            let r = out.entry(m.pattern).or_insert_with(|| Range { colors: (2, n), values: BTreeMap::new(), example: &m.id });
            r.colors.1 = r.colors.1.max(n);
            for (k, v) in &m.values {
                let e = r.values.entry(k.as_str()).or_insert((*v, *v, true));
                *e = (e.0.min(*v), e.1.max(*v), e.2 && v.fract() == 0.0);
            }
        }
        out
    })
}

/// The patterns a recipe can use, with the range of every value.
pub fn guide() -> Value {
    let list: serde_json::Map<_, _> = patterns()
        .iter()
        .map(|(k, r)| {
            let short = |x: f32| (f64::from(x) * 1e4).round() / 1e4;
            let values: serde_json::Map<_, _> = r.values.iter().map(|(k, v)| (k.to_string(), json!([short(v.0), short(v.1)]))).collect();
            (k.to_string(), json!({"like": r.example, "colors": [r.colors.0, r.colors.1], "values": values}))
        })
        .collect();
    json!({"patterns": list, "finishes": FINISHES})
}

/// The material of a recipe, or why it is not one.
pub fn custom(recipe: &str) -> Result<&'static Material, String> {
    let f: Vec<&str> = recipe.split('|').map(str::trim).collect();
    let [name, pattern, meters, depth, finish, colors, values, tags] = f[..] else {
        return Err("a material recipe has 8 fields: name | pattern | meters | depth | finish | colors | values | tags".into());
    };
    let plain = |s: &str| s.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-'));
    if recipe.len() > LONGEST || name.is_empty() || !plain(name) || !plain(tags) {
        return Err(format!("the name and tags of a material take letters, digits, spaces and hyphens, and the recipe at most {LONGEST} bytes"));
    }
    let (pattern, range) = patterns()
        .get_key_value(pattern)
        .ok_or_else(|| format!("unknown pattern \"{pattern}\"; patterns: {}", patterns().keys().copied().collect::<Vec<_>>().join(", ")))?;
    let number = |what: &str, s: &str, lo: f32, hi: f32| {
        s.parse::<f32>().ok().filter(|x| (lo..=hi).contains(x)).ok_or_else(|| format!("{what} must be a number from {lo} to {hi}"))
    };
    let meters = number("meters", meters, 0.02, 50.0)?;
    let depth = number("depth", depth, 0.0001, 1.0)?;
    let finish = match finish {
        "" => None,
        f => Some(*FINISHES.iter().find(|n| **n == f).ok_or_else(|| format!("unknown finish \"{f}\"; finishes: {}", FINISHES.join(", ")))?),
    };
    let hex: Vec<&str> = colors.split_whitespace().map(|c| c.trim_start_matches('#')).collect();
    let (few, many) = range.colors;
    let colors: Vec<_> = hex.iter().filter_map(|c| color(c)).collect();
    if colors.len() != hex.len() || !(few..=many).contains(&colors.len()) {
        return Err(format!("{pattern} takes {few} to {many} colors such as 8A3B26"));
    }
    let mut set = Vec::new();
    for v in values.split_whitespace() {
        let (k, x) = v.split_once('=').ok_or("write values as name=number")?;
        let (lo, hi, whole) = *range.values.get(k).ok_or_else(|| format!("{pattern} has no value \"{k}\"; values: {}", range.values.keys().copied().collect::<Vec<_>>().join(", ")))?;
        let x = number(k, x, lo, hi)?;
        if whole && x.fract() != 0.0 {
            return Err(format!("{k} must be a whole number"));
        }
        if set.iter().any(|(n, _)| n == k) {
            return Err(format!("{k} is given twice"));
        }
        set.push((k.to_string(), x));
    }
    let text = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let key = [
        text(name),
        pattern.to_string(),
        meters.to_string(),
        depth.to_string(),
        finish.unwrap_or_default().into(),
        hex.join(" ").to_uppercase(),
        set.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "),
        text(tags),
    ]
    .join(" | ");
    static KEPT: OnceLock<Mutex<HashMap<String, &'static Material>>> = OnceLock::new();
    let mut kept = KEPT.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    if let Some(m) = kept.get(&key) {
        return Ok(m);
    }
    if kept.len() >= MOST {
        return Err("too many different materials".into());
    }
    // Two recipes may share a name; files and maps must not.
    let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let tags: &'static str = Box::leak(text(tags).into_boxed_str());
    let m: &'static Material = Box::leak(Box::new(Material {
        id: format!("{}-{:08x}", slug(&text(name)), (hash >> 32) as u32 ^ hash as u32),
        name: text(name),
        category: "Custom",
        finish,
        tags: tags.split_whitespace().collect(),
        meters,
        pattern,
        depth,
        colors,
        values: set,
        recipe: Some(key.clone()),
        relief: Default::default(),
        paint: Default::default(),
    }));
    kept.insert(key, m);
    Ok(m)
}

/// The user's own library: one recipe in each line, newest first. Lines that are not
/// valid are left out.
pub fn saved(file: &Path) -> Vec<&'static Material> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')).filter_map(|l| custom(l).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{find, uses};

    const HIDE: &str = "Couro de dragão | brick | 0.8 | 0.03 | mossy | 2f4a2a #3c5a33 101810 | cols=4 | dragon hide";

    #[test]
    fn a_recipe_is_a_material_like_any_other() {
        let m = custom(HIDE).unwrap();
        assert!(std::ptr::eq(m, custom(m.key()).unwrap()) && std::ptr::eq(m, find(m.key()).unwrap()), "one form, kept once");
        assert!(m.id.starts_with("couro-de-drag-o-") && m.maps(128).base_color == m.maps(128).base_color);
        let other = custom(&HIDE.replace("0.8", "0.9")).unwrap();
        assert_ne!(m.id, other.id, "same name, other maps");
        let u = uses(&json!({"wall": {"material": HIDE, "scale": 2}})).unwrap();
        assert_eq!(uses(&json!({"wall": u[0].json()})).unwrap()[0].material.id, m.id, "survives the report");
    }

    #[test]
    fn wrong_recipes_say_why() {
        for (from, to, why) in [
            ("brick", "bricks", "unknown pattern"),
            ("cols=4", "cols=0", "cols must be"),
            ("cols=4", "cols=1e9", "cols must be"),
            ("cols=4", "cols=NaN", "cols must be"),
            ("cols=4", "cols=4.5", "whole"),
            ("cols=4", "size=4", "no value"),
            ("101810", "xyz", "colors"),
            ("0.8", "0", "meters"),
            ("mossy", "shiny", "finish"),
            ("Couro", "a/b", "name"),
            (" | dragon hide", "", "8 fields"),
        ] {
            let e = custom(&HIDE.replace(from, to)).map(|m| m.id.clone()).unwrap_err();
            assert!(e.contains(why), "{to}: {e}");
        }
        assert!(uses(&json!({"wall": "a | b"})).unwrap_err().contains("8 fields"));
    }

    #[test]
    fn every_accepted_value_gives_a_picture() {
        // The smallest, the largest and no value, in every combination.
        for (name, r) in patterns() {
            let keys: Vec<_> = r.values.iter().collect();
            let total = 3usize.pow(keys.len() as u32);
            let step = total.div_ceil(4000) | 1;
            for n in (0..total).step_by(step) {
                let values: Vec<_> = keys
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (k, v))| match n / 3usize.pow(i as u32) % 3 {
                        0 => None,
                        1 => Some((k.to_string(), v.0)),
                        _ => Some((k.to_string(), v.1)),
                    })
                    .collect();
                let colors = vec![[0.2, 0.4, 0.6]; if n % 2 == 0 { r.colors.0 } else { r.colors.1 }];
                let m = Material {
                    id: "x".into(), name: "x".into(), category: "Custom", finish: None, tags: vec![], meters: 1.0, pattern: name, depth: 0.01,
                    colors, values, recipe: None, relief: Default::default(), paint: Default::default(),
                };
                let p = m.pixels(8);
                assert!(p.len() == 64 && p.iter().all(|q| q.c.iter().chain(&q.e).chain([&q.h, &q.r, &q.m]).all(|x| x.is_finite())), "{name} {:?}", m.values);
            }
        }
    }
}
