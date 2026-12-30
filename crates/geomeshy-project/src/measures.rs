//! Numbers and colors written inside plain maps of a model, found and changed without running it:
//! `MATERIALS`, the body of `human(#{ ... })`, and `REFERENCE`. An edit replaces only the
//! characters of the number, so comments, spaces and formulas stay as they were written.

use std::ops::Range;

use serde_json::{json, Value};

use crate::knobs::{blank, decimal, declared, number, plain, skip, Knob};

/// A value of the source as it is written.
struct Data {
    span: Range<usize>,
    kind: Kind,
}

enum Kind {
    Number { value: f64, whole: bool, color: bool },
    Text(String),
    Bool(bool),
    List(Vec<Data>),
    Map(Vec<(String, Data)>),
    /// Anything that has to be calculated.
    Formula,
}

impl Data {
    fn get(&self, key: &str) -> Option<&Data> {
        match &self.kind {
            Kind::Map(m) => m.iter().find(|e| e.0 == key).map(|e| &e.1),
            _ => None,
        }
    }
    fn map(&self) -> &[(String, Data)] {
        if let Kind::Map(m) = &self.kind { m } else { &[] }
    }
    fn list(&self) -> &[Data] {
        if let Kind::List(l) = &self.kind { l } else { &[] }
    }
    fn text(&self) -> Option<&str> {
        if let Kind::Text(t) = &self.kind { Some(t) } else { None }
    }
    fn number(&self) -> Option<f64> {
        if let Kind::Number { value, .. } = self.kind { Some(value) } else { None }
    }
    /// A formula is null.
    fn json(&self) -> Value {
        match &self.kind {
            Kind::Number { value, whole: true, .. } => json!(*value as i64),
            Kind::Number { value, .. } => json!(value),
            Kind::Text(t) => json!(t),
            Kind::Bool(b) => json!(b),
            Kind::List(l) => l.iter().map(Data::json).collect(),
            Kind::Map(m) => Value::Object(m.iter().map(|(k, v)| (k.clone(), v.json())).collect()),
            Kind::Formula => Value::Null,
        }
    }
}

fn ends(s: &[u8], i: usize) -> bool {
    matches!(s.get(i), None | Some(b',' | b';' | b')' | b']' | b'}'))
}

fn word(s: &[u8], i: usize) -> usize {
    i + s[i..].iter().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count()
}

/// The value that starts at or after `i`.
fn read(src: &str, i: usize) -> Data {
    let s = src.as_bytes();
    let a = blank(s, i);
    if let Some((end, kind)) = literal(src, a) {
        if ends(s, blank(s, end)) {
            return Data { span: a..end, kind };
        }
    }
    // Up to the comma or bracket that ends it.
    let (mut k, mut depth, mut last) = (a, 0i32, a);
    while k < s.len() && (depth > 0 || !ends(s, k)) {
        let next = skip(s, k);
        if next > k {
            // A comment after the value does not belong to it.
            last = if s[k] == b'/' { last } else { next };
            k = next;
            continue;
        }
        depth += i32::from(matches!(s[k], b'{' | b'(' | b'[')) - i32::from(matches!(s[k], b'}' | b')' | b']'));
        k += 1;
        last = if s[k - 1].is_ascii_whitespace() { last } else { k };
    }
    Data { span: a..last, kind: Kind::Formula }
}

fn literal(src: &str, a: usize) -> Option<(usize, Kind)> {
    let s = src.as_bytes();
    match s.get(a)? {
        b'"' => {
            let end = skip(s, a);
            Some((end, Kind::Text(serde_json::from_str(src.get(a..end)?).ok()?)))
        }
        b'[' => {
            let (mut list, mut i) = (Vec::new(), blank(s, a + 1));
            while *s.get(i)? != b']' {
                let v = read(src, i);
                i = blank(s, v.span.end);
                list.push(v);
                if s.get(i) == Some(&b',') {
                    i = blank(s, i + 1);
                } else if s.get(i) != Some(&b']') {
                    return None;
                }
            }
            Some((i + 1, Kind::List(list)))
        }
        b'#' if s.get(a + 1) == Some(&b'{') => {
            let (mut map, mut i) = (Vec::new(), blank(s, a + 2));
            while *s.get(i)? != b'}' {
                let (key, end) = if s[i] == b'"' {
                    let end = skip(s, i);
                    (serde_json::from_str(src.get(i..end)?).ok()?, end)
                } else {
                    let end = word(s, i);
                    (src[i..end].to_string(), end)
                };
                let colon = blank(s, end);
                if key.is_empty() || s.get(colon) != Some(&b':') {
                    return None;
                }
                let v = read(src, colon + 1);
                i = blank(s, v.span.end);
                map.push((key, v));
                if s.get(i) == Some(&b',') {
                    i = blank(s, i + 1);
                } else if s.get(i) != Some(&b'}') {
                    return None;
                }
            }
            Some((i + 1, Kind::Map(map)))
        }
        b'0' if s.get(a + 1) == Some(&b'x') => {
            let end = word(s, a);
            let value = u32::from_str_radix(&src[a + 2..end], 16).ok().filter(|_| end == a + 8)?;
            Some((end, Kind::Number { value: value.into(), whole: true, color: true }))
        }
        b'-' | b'0'..=b'9' => {
            let end = plain(s, a).1;
            let value = number(&src[a..end])?;
            Some((end, Kind::Number { value, whole: !src[a..end].contains(['.', 'e', 'E']), color: false }))
        }
        _ => {
            let end = word(s, a);
            matches!(&src[a..end], "true" | "false").then(|| (end, Kind::Bool(&src[a..end] == "true")))
        }
    }
}

/// The `#{ ... }` maps written as arguments of `human(...)`, one for each call that has one.
fn bodies(src: &str) -> Vec<Data> {
    let s = src.as_bytes();
    let (mut out, mut i, mut before) = (Vec::new(), 0, 0..0);
    while i < s.len() {
        let next = skip(s, i);
        if next > i {
            i = next;
            continue;
        }
        let end = word(s, i);
        if end == i {
            i += 1;
            continue;
        }
        let (open, called) = (blank(s, end), &s[i..end] == b"human" && &s[before.clone()] != b"fn" && (i == 0 || s[i - 1] != b'.'));
        (before, i) = (i..end, end);
        if !called || s.get(open) != Some(&b'(') {
            continue;
        }
        // `pose + #{ ... }` is common: take the last map of the argument.
        let (mut k, mut depth, mut found) = (open + 1, 0i32, None);
        while k < s.len() && depth >= 0 {
            let next = skip(s, k);
            if next > k {
                k = next;
                continue;
            }
            if depth == 0 && s[k..].starts_with(b"#{") {
                if let Some((end, kind)) = literal(src, k) {
                    found = Some(Data { span: k..end, kind });
                    k = end;
                    continue;
                }
            }
            depth += i32::from(matches!(s[k], b'{' | b'(' | b'[')) - i32::from(matches!(s[k], b'}' | b')' | b']'));
            k += 1;
        }
        out.extend(found);
    }
    out
}

const COLUMNS: [&str; 5] = ["height", "width", "depth", "out", "forward"];

/// The colors of `MATERIALS` and the measures of the body, by names such as
/// `MATERIALS.cloth.color`, `body.levels.knee` and `body.trunk.0.width`. A value that is
/// calculated is listed too, and cannot be edited.
pub fn measures(src: &str) -> Vec<Knob> {
    let mut out: Vec<Knob> = Vec::new();
    let mut add = |name: String, group: &'static str, d: &Data| {
        let (value, whole, color, editable) = match d.kind {
            Kind::Number { value, whole, color } if color == (group == "color") => (value, whole, color, true),
            Kind::Formula => (0.0, false, group == "color", false),
            _ => return,
        };
        // A whole number in a measure is a length that happens to be round.
        let whole = whole && color;
        let formula = (!editable).then(|| src[d.span.clone()].to_string());
        match out.iter_mut().find(|k| k.name == name) {
            Some(k) => k.editable = false,
            None => out.push(Knob { name, value, whole, editable, color, group, formula, spans: vec![d.span.clone()] }),
        }
    };
    if let Some((_, at)) = declared(src, "MATERIALS") {
        for (part, m) in read(src, at).map() {
            if let Some(c) = m.get("color") {
                add(format!("MATERIALS.{part}.color"), "color", c);
            }
        }
    }
    for (n, body) in bodies(src).iter().enumerate() {
        let root = if n == 0 { "body".into() } else { format!("body{}", n + 1) };
        for (key, d) in body.map() {
            match key.as_str() {
                // How it is calculated or posed, not a measure.
                "smooth" | "aim" | "twist" | "pose" | "hand_l" | "hand_r" | "face" => {}
                "levels" => d.map().iter().for_each(|(k, v)| add(format!("{root}.levels.{k}"), "body", v)),
                "trunk" | "leg" => {
                    for (r, row) in d.list().iter().enumerate() {
                        row.list().iter().zip(COLUMNS).for_each(|(v, c)| add(format!("{root}.{key}.{r}.{c}"), "body", v));
                    }
                }
                _ => add(format!("{root}.{key}"), "body", d),
            }
        }
    }
    out
}

/// `REFERENCE` as it is written, with null for what is calculated. `None` without one.
pub fn reference(src: &str) -> Option<Value> {
    declared(src, "REFERENCE").map(|(_, at)| read(src, at).json())
}

fn pixels(v: f64) -> String {
    let v = (v * 10.0).round() / 10.0;
    if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v:.1}") }
}

/// The same source with one view of `REFERENCE` calibrated:
/// `{height, view, image, center, floor, top, box}`. Views, levels and details that are already
/// there stay. When the view gets another picture, its details are moved to the same places of
/// the figure in the new one.
pub fn set_reference(src: &str, new: &Value) -> Result<String, String> {
    let num = |k: &str| new[k].as_f64().filter(|x| x.is_finite() && x.abs() < 1e5).ok_or_else(|| format!("reference: {k} must be a number"));
    let text = |k: &str| new[k].as_str().filter(|t| !t.is_empty() && t.len() <= 400 && !t.chars().any(char::is_control)).ok_or_else(|| format!("reference: {k} must be text"));
    let (view, image, height) = (text("view")?, text("image")?, num("height")?);
    let marks = [("center", num("center")?), ("floor", num("floor")?), ("top", num("top")?)];
    if height <= 0.0 || height > 1000.0 {
        return Err("reference: height must be the meters between floor and top".into());
    }
    if marks[1].1 - marks[2].1 < 1.0 {
        return Err("reference: the floor must be below the top".into());
    }
    let region = match &new["box"] {
        Value::Null => None,
        b => {
            let b: Vec<f64> = b.as_array().into_iter().flatten().filter_map(Value::as_f64).filter(|x| x.is_finite() && x.abs() < 1e5).collect();
            if b.len() != 4 || b[0] >= b[2] || b[1] >= b[3] {
                return Err("reference: box must be [left, top, right, bottom]".into());
            }
            Some(format!("[{}]", b.into_iter().map(pixels).collect::<Vec<_>>().join(", ")))
        }
    };
    let written = |image: Option<&str>| {
        let mut parts = vec![format!("view: {}", json!(view))];
        parts.extend(image.map(|i| format!("image: {}", json!(i))));
        parts.extend(region.iter().map(|b| format!("box: {b}")));
        parts.extend(marks.iter().map(|(k, v)| format!("{k}: {}", pixels(*v))));
        format!("#{{ {} }}", parts.join(", "))
    };
    let Some((_, at)) = declared(src, "REFERENCE") else {
        return Ok(format!("{}\n\nconst REFERENCE = #{{ image: {}, height: {},\n    views: [{}] }};\n", src.trim_end(), json!(image), decimal(height), written(None)));
    };
    let odd = |what: &str| format!("{what} of REFERENCE is calculated in the script; change it in the model file");
    let r = read(src, at);
    let (Kind::Map(_), Some(Data { kind: Kind::List(views), span: list })) = (&r.kind, r.get("views")) else { return Err(odd("the list of views")) };
    let mut edits: Vec<(Range<usize>, String)> = Vec::new();
    let shared = r.get("height").ok_or("REFERENCE has no height")?;
    let general = r.get("image").and_then(Data::text);
    let own = |v: &Data| v.get("image").map_or(general.map(String::from), |i| i.text().map(String::from));
    match views.iter().find(|v| v.get("view").and_then(Data::text) == Some(view)) {
        None => {
            let one = written((general != Some(image)).then_some(image));
            match views.last() {
                Some(v) => {
                    // Below the others, with the same margin.
                    let line = src[..v.span.start].rfind('\n').map_or(0, |n| n + 1);
                    edits.push((v.span.end..v.span.end, format!(",\n{}{one}", " ".repeat(src[line..v.span.start].chars().count()))));
                }
                None => edits.push((list.start + 1..list.start + 1, one)),
            }
        }
        Some(v) if own(v).as_deref() == Some(image) => {
            for (k, x) in &marks {
                let d = v.get(k).ok_or_else(|| format!("REFERENCE: view {view} has no {k}"))?;
                let was = d.number().ok_or_else(|| odd(k))?;
                if pixels(was) != pixels(*x) {
                    edits.push((d.span.clone(), pixels(*x)));
                }
            }
            match (v.get("box"), &region) {
                (Some(old), Some(b)) if old.json() != serde_json::from_str::<Value>(b).unwrap_or_default() => edits.push((old.span.clone(), b.clone())),
                (None, Some(b)) => {
                    let after = v.get("center").map_or(v.span.start + 2, |c| c.span.end);
                    edits.push((after..after, format!(", box: {b}")));
                }
                _ => {}
            }
        }
        Some(v) => {
            edits.push((v.span.clone(), written((general != Some(image)).then_some(image))));
            let old = |k: &str| v.get(k).and_then(Data::number);
            let first = views.first().and_then(|f| f.get("view")).and_then(Data::text) == Some(view);
            if let (Some(center), Some(floor), Some(top)) = (old("center"), old("floor"), old("top")) {
                let k = (marks[1].1 - marks[2].1) / (floor - top);
                for (_, d) in r.get("details").map(Data::map).unwrap_or_default() {
                    let here = d.get("view").map_or(first, |x| x.text() == Some(view));
                    let (Some(at), Some(size)) = (d.get("at"), d.get("size")) else { continue };
                    let ([x, y], true, true) = (at.list(), here, k.is_finite()) else { continue };
                    let (Some(px), Some(py), Some(ps)) = (x.number(), y.number(), size.number()) else { continue };
                    edits.push((x.span.clone(), pixels(marks[0].1 + (px - center) * k)));
                    edits.push((y.span.clone(), pixels(marks[1].1 - (floor - py) * k)));
                    edits.push((size.span.clone(), pixels(ps * k)));
                }
            }
        }
    }
    let was = shared.number();
    if was != Some(height) {
        if was.is_none() {
            return Err(odd("the height"));
        }
        edits.push((shared.span.clone(), decimal(height)));
    }
    edits.sort_by_key(|e| std::cmp::Reverse(e.0.start));
    let mut out = src.to_string();
    for (r, text) in edits {
        out.replace_range(r, &text);
    }
    Ok(out)
}

/// Pictures that `REFERENCE` names, as they are written.
pub fn pictures(reference: &Value) -> Vec<&str> {
    let views = reference["views"].as_array().into_iter().flatten();
    std::iter::once(&reference["image"]).chain(views.map(|v| &v["image"])).filter_map(Value::as_str).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{knobs, set_knobs};

    const MODEL: &str = r#"// A "human(#{ height: 9 })" in a comment is not one.
export const MATERIALS = #{
    skin:  #{ color: 0xf2cdb4, roughness: 0.6 },
    cloth: #{ color: mixed(0x112233), roughness: 0.9 }, // calculated
};
const REFERENCE = #{ image: "sheet.jpg", height: 1.66, levels: #{ knee: 0.48 }, // measured
    views: [#{ view: "front", box: [30, 10, 350, 620], center: 190, floor: 605, top: 35 }],
    details: #{ face: #{ at: [190, 95], size: 57 }, back: #{ view: "back", at: [1, 2], size: 3 } } };
fn human_like(human) { 1 }
fn figure(pose) {
    human(pose + #{
        height: 1.66, ideal: 1, smooth: 150, waist: NARROW * 2,
        levels: #{ knee: 0.48, neck: 1.40 },
        //      height, width, depth
        trunk: [[0.88, 0.320, 0.215], [1.07, 0.215, 0.160, 0, 0.008]],
        aim: #{ upperarm_l: [0.62, -0.78, 0] },
    })
}
"#;

    #[test]
    fn colors_and_body_measures_are_found_where_they_are_written() {
        let all = measures(MODEL);
        let names: Vec<&str> = all.iter().filter(|k| k.editable).map(|k| k.name.as_str()).collect();
        assert_eq!(names[..5], ["MATERIALS.skin.color", "body.height", "body.ideal", "body.levels.knee", "body.levels.neck"]);
        assert_eq!(names.len(), 5 + 8, "{names:?}");
        let locked: Vec<_> = all.iter().filter(|k| !k.editable).map(|k| (k.name.as_str(), k.formula.as_deref())).collect();
        assert_eq!(locked, [("MATERIALS.cloth.color", Some("mixed(0x112233)")), ("body.waist", Some("NARROW * 2"))]);
        assert!(knobs(MODEL).is_empty(), "alternatives and influence keep working with declared values only");
    }

    #[test]
    fn an_edit_changes_only_its_number() {
        let out = set_knobs(MODEL, &[("body.trunk.1.width".into(), 0.2305), ("MATERIALS.skin.color".into(), f64::from(0xABCDEF)), ("body.ideal".into(), 0.8)]).unwrap();
        assert_eq!(out, MODEL.replace("[1.07, 0.215,", "[1.07, 0.2305,").replace("0xf2cdb4", "0xABCDEF").replace("ideal: 1,", "ideal: 0.8,"));
        assert!(set_knobs(MODEL, &[("body.waist".into(), 1.0)]).unwrap_err().contains("body.waist"));
        assert_eq!(crate::knobs::changes(MODEL, &out)["body.trunk.1.width"], json!({"from": 0.215, "to": 0.2305}));
    }

    #[test]
    fn a_view_is_calibrated_in_place() {
        let front = json!({"height": 1.66, "view": "front", "image": "sheet.jpg", "center": 192.04, "floor": 605, "top": 35, "box": [30, 10, 350, 620]});
        assert_eq!(set_reference(MODEL, &front).unwrap(), MODEL.replace("center: 190", "center: 192"));
        let side = json!({"height": 1.7, "view": "side", "image": "it's \"side\".png", "center": 50, "floor": 400, "top": 20.26});
        let out = set_reference(MODEL, &side).unwrap();
        assert_eq!(
            out,
            MODEL.replace("height: 1.66, levels", "height: 1.7, levels").replace("top: 35 }]", "top: 35 },\n            #{ view: \"side\", image: \"it's \\\"side\\\".png\", center: 50, floor: 400, top: 20.3 }]")
        );
        assert_eq!(reference(&out).unwrap()["views"][1]["image"], "it's \"side\".png");
        assert_eq!(pictures(&reference(&out).unwrap()).len(), 2);
    }

    #[test]
    fn another_picture_keeps_the_details_on_the_figure() {
        // Half the size: 570 pixels became 285.
        let new = json!({"height": 1.66, "view": "front", "image": "new.png", "center": 100, "floor": 300, "top": 15});
        let r = reference(&set_reference(MODEL, &new).unwrap()).unwrap();
        assert_eq!(r["views"][0], json!({"view": "front", "image": "new.png", "center": 100, "floor": 300, "top": 15}));
        assert_eq!(r["details"]["face"], json!({"at": [100, 45], "size": 28.5}));
        assert_eq!(r["details"]["back"]["at"], json!([1, 2]));
        assert_eq!(r["levels"]["knee"], 0.48);
    }

    #[test]
    fn the_characters_of_the_repository_are_adjustable() {
        for (file, colors, body) in [("ember_mage/ember_mage", 20, 90), ("from_reference/lesson", 8, 35), ("sweater/sweater", 15, 60)] {
            let src = std::fs::read_to_string(format!("{}/../../examples/{file}.rhai", env!("CARGO_MANIFEST_DIR"))).unwrap();
            let all = measures(&src);
            let count = |g: &str| all.iter().filter(|k| k.group == g && k.editable).count();
            assert!(count("color") >= colors && count("body") >= body, "{file}: {} colors, {} measures", count("color"), count("body"));
            for k in all.iter().filter(|k| k.editable) {
                let v = if k.color { k.value.min(65535.0) + 1.0 } else { k.value + 0.0125 };
                let out = set_knobs(&src, &[(k.name.clone(), v)]).unwrap();
                let lines: Vec<_> = src.lines().zip(out.lines()).filter(|(a, b)| a != b).collect();
                assert_eq!((lines.len(), src.lines().count()), (1, out.lines().count()), "{file}, {}", k.name);
                assert_eq!(set_knobs(&out, &[(k.name.clone(), k.value)]).map(|s| knobs_only(&s)), Ok(knobs_only(&src)), "{file}, {}", k.name);
            }
            let front = &reference(&src);
            if let Some(r) = front {
                let v = &r["views"][0];
                let same = json!({"height": r["height"], "view": v["view"], "image": r["image"], "center": v["center"], "floor": v["floor"], "top": v["top"], "box": v["box"]});
                assert_eq!(set_reference(&src, &same).unwrap(), src, "{file}");
            }
        }
    }
    /// Values without their spelling: `1` may come back as `1.0`.
    fn knobs_only(src: &str) -> Vec<(String, f64)> {
        measures(src).into_iter().map(|k| (k.name, k.value)).collect()
    }

    #[test]
    fn a_reference_is_added_or_refused() {
        let new = json!({"height": 1.8, "view": "front", "image": "a.png", "center": 100, "floor": 300, "top": 15, "box": [0, 0, 200, 320]});
        let out = set_reference("fn build() { box(1, 1, 1) }\n", &new).unwrap();
        assert!(out.starts_with("fn build() { box(1, 1, 1) }\n\nconst REFERENCE = "));
        assert_eq!(reference(&out).unwrap(), json!({"image": "a.png", "height": 1.8, "views": [{"view": "front", "box": [0, 0, 200, 320], "center": 100, "floor": 300, "top": 15}]}));
        assert!(set_reference("const REFERENCE = make();", &new).unwrap_err().contains("calculated"));
        for bad in [json!({"floor": 10}), json!({"height": 0}), json!({"view": ""}), json!({"box": [5, 0, 1, 9]})] {
            let mut n = new.clone();
            n.as_object_mut().unwrap().extend(bad.as_object().unwrap().clone());
            assert!(set_reference("", &n).is_err(), "{bad}");
        }
    }
}
