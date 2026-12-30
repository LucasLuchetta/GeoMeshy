//! Values a model exposes, found without running it: `vary("name", default)`, and constants
//! at the top of the file that are one plain number or one `0xRRGGBB` color.

use std::ops::Range;

use serde_json::{json, Value};

#[derive(Clone, Debug, PartialEq)]
pub struct Knob {
    pub name: String,
    pub value: f64,
    /// Written as a whole number, so it may be a count and must stay whole.
    pub whole: bool,
    /// `false` when the default is an expression, or differs between two calls.
    pub editable: bool,
    /// Written as `0xRRGGBB`.
    pub color: bool,
    /// Where a value of [`crate::measures`] belongs: `color` or `body`. Empty for a knob.
    pub group: &'static str,
    /// What the script says when the value is not a plain number.
    pub formula: Option<String>,
    pub(crate) spans: Vec<Range<usize>>,
}

impl Knob {
    pub fn json(&self) -> Value {
        let mut v = json!({"name": self.name, "value": self.value, "whole": self.whole, "editable": self.editable, "color": self.color});
        if !self.group.is_empty() {
            v["group"] = json!(self.group);
        }
        if let Some(f) = &self.formula {
            v["formula"] = json!(f);
        }
        v
    }
}

/// End of the string or comment that starts at `i`, or `i` when none does.
pub(crate) fn skip(s: &[u8], i: usize) -> usize {
    let until_quote = |q: u8| {
        let mut k = i + 1;
        while k < s.len() && s[k] != q {
            k += if s[k] == b'\\' { 2 } else { 1 };
        }
        (k + 1).min(s.len())
    };
    match (s[i], s.get(i + 1)) {
        (b'/', Some(b'/')) => s[i..].iter().position(|b| *b == b'\n').map_or(s.len(), |n| i + n),
        (b'/', Some(b'*')) => {
            // Block comments nest in Rhai.
            let (mut k, mut depth) = (i + 2, 1);
            while k < s.len() && depth > 0 {
                match (s[k], s.get(k + 1)) {
                    (b'/', Some(b'*')) => (depth, k) = (depth + 1, k + 2),
                    (b'*', Some(b'/')) => (depth, k) = (depth - 1, k + 2),
                    _ => k += 1,
                }
            }
            k.min(s.len())
        }
        (q @ (b'"' | b'`' | b'\''), _) => until_quote(q),
        _ => i,
    }
}

/// Next byte that is neither space nor comment.
pub(crate) fn blank(s: &[u8], mut i: usize) -> usize {
    while i < s.len() {
        if s[i].is_ascii_whitespace() {
            i += 1;
        } else if s[i] == b'/' && skip(s, i) > i {
            i = skip(s, i);
        } else {
            break;
        }
    }
    i
}

/// A constant or variable at the top level: where its statement starts and where its value does.
pub(crate) fn declared(src: &str, name: &str) -> Option<(usize, usize)> {
    let s = src.as_bytes();
    let (mut i, mut depth) = (0, 0i32);
    while i < s.len() {
        let next = skip(s, i);
        if next > i {
            i = next;
            continue;
        }
        if !(s[i].is_ascii_alphabetic() || s[i] == b'_') {
            depth += i32::from(matches!(s[i], b'{' | b'(' | b'[')) - i32::from(matches!(s[i], b'}' | b')' | b']'));
            i += 1;
            continue;
        }
        let word = i;
        while i < s.len() && (s[i].is_ascii_alphanumeric() || s[i] == b'_') {
            i += 1;
        }
        let at = blank(s, i);
        if depth != 0 || !matches!(&s[word..i], b"const" | b"let") || !s[at..].starts_with(name.as_bytes()) {
            continue;
        }
        let eq = blank(s, at + name.len());
        if s.get(eq) == Some(&b'=') {
            return Some((word, blank(s, eq + 1)));
        }
    }
    None
}

/// Name, and the span of the default when it is a plain number, for a call whose
/// parenthesis opens at `i`.
fn call(src: &str, i: usize) -> Option<(String, Option<Range<usize>>)> {
    let s = src.as_bytes();
    let q = blank(s, i + 1);
    if s.get(q) != Some(&b'"') {
        return None;
    }
    let end = skip(s, q);
    let name = src.get(q + 1..end - 1)?;
    let comma = blank(s, end);
    if s.get(comma) != Some(&b',') || name.is_empty() || name.contains(['\\', '\n']) {
        return None;
    }
    let (a, b) = plain(s, comma + 1);
    let whole = s.get(blank(s, b)) == Some(&b')') && number(&src[a..b]).is_some();
    Some((name.into(), whole.then_some(a..b)))
}

/// Where a decimal number after `i` starts and ends. It may be empty or not a number.
pub(crate) fn plain(s: &[u8], i: usize) -> (usize, usize) {
    let a = blank(s, i);
    let mut b = a + usize::from(s.get(a) == Some(&b'-'));
    while b < s.len() && (matches!(s[b], b'0'..=b'9' | b'.' | b'_' | b'e' | b'E') || (matches!(s[b], b'-' | b'+') && matches!(s[b - 1], b'e' | b'E'))) {
        b += 1;
    }
    (a, b)
}

/// `NAME = value;` after the word `const`.
fn constant(src: &str, i: usize) -> Option<(String, Range<usize>)> {
    let s = src.as_bytes();
    let a = blank(s, i);
    let end = a + s[a..].iter().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count();
    let eq = blank(s, end);
    // The ruler belongs to the contact sheet, not to the model.
    if end == a || &src[a..end] == "RULER" || s.get(eq) != Some(&b'=') {
        return None;
    }
    let (from, mut to) = plain(s, eq + 1);
    if src[from..].starts_with("0x") {
        to = from + 2 + s[from + 2..].iter().take_while(|b| b.is_ascii_hexdigit()).count();
        if to != from + 8 {
            return None;
        }
    } else {
        number(&src[from..to])?;
    }
    (s.get(blank(s, to)) == Some(&b';')).then(|| (src[a..end].into(), from..to))
}

pub(crate) fn number(s: &str) -> Option<f64> {
    s.replace('_', "").parse::<f64>().ok().filter(|x| x.is_finite())
}

/// Every knob of a Rhai source, in the order they are written.
pub fn knobs(src: &str) -> Vec<Knob> {
    let s = src.as_bytes();
    let mut out: Vec<Knob> = Vec::new();
    let (mut i, mut depth) = (0, 0i32);
    while i < s.len() {
        let next = skip(s, i);
        if next > i {
            i = next;
            continue;
        }
        if !(s[i].is_ascii_alphabetic() || s[i] == b'_') {
            depth += i32::from(matches!(s[i], b'{' | b'(' | b'[')) - i32::from(matches!(s[i], b'}' | b')' | b']'));
            i += 1;
            continue;
        }
        let word = i;
        while i < s.len() && (s[i].is_ascii_alphanumeric() || s[i] == b'_') {
            i += 1;
        }
        if depth == 0 && &s[word..i] == b"const" {
            if let Some((name, r)) = constant(src, i) {
                let color = src[r.clone()].starts_with("0x");
                let value = if color { u32::from_str_radix(&src[r.start + 2..r.end], 16).ok().map(f64::from) } else { number(&src[r.clone()]) };
                let whole = color || !src[r.clone()].contains(['.', 'e', 'E']);
                i = r.end;
                match out.iter_mut().find(|k| k.name == name) {
                    // Two values with one name: nobody could tell which one is meant.
                    Some(k) => k.editable = false,
                    None => out.push(Knob { name, value: value.unwrap_or(0.0), whole, editable: value.is_some(), color, group: "", formula: None, spans: vec![r] }),
                }
            }
            continue;
        }
        let open = blank(s, i);
        if &s[word..i] != b"vary" || s.get(open) != Some(&b'(') || (word > 0 && s[word - 1].is_ascii_digit()) {
            continue;
        }
        let Some((name, span)) = call(src, open) else { continue };
        let value = span.clone().and_then(|r| number(&src[r]));
        let whole = span.clone().is_some_and(|r| !src[r].contains(['.', 'e', 'E']));
        match out.iter_mut().find(|k| k.name == name) {
            Some(k) => {
                k.editable &= value == Some(k.value) && whole == k.whole && !k.color;
                k.spans.extend(span);
            }
            None => out.push(Knob { name, value: value.unwrap_or(0.0), whole, editable: value.is_some(), color: false, group: "", formula: None, spans: span.into_iter().collect() }),
        }
    }
    out
}

/// The same source with other defaults. Everything else stays as it was written.
pub fn set_knobs(src: &str, values: &[(String, f64)]) -> Result<String, String> {
    let mut known = knobs(src);
    known.extend(crate::measures(src));
    let mut edits = Vec::new();
    for (name, v) in values {
        let k = known.iter().find(|k| k.name == *name).ok_or_else(|| format!("the model has no adjustable value called {name}"))?;
        if !k.editable {
            return Err(format!("{name} is not written as a single plain number"));
        }
        if !v.is_finite() {
            return Err(format!("{name}: not a number"));
        }
        let text = if k.color {
            if !(0.0..=16777215.0).contains(v) {
                return Err(format!("{name}: not a color"));
            }
            format!("0x{:06X}", *v as u32)
        } else if k.whole { format!("{:.0}", v.round()) } else { decimal(*v) };
        edits.extend(k.spans.iter().map(|r| (r.clone(), text.clone())));
    }
    edits.sort_by_key(|e| std::cmp::Reverse(e.0.start));
    let mut out = src.to_string();
    for (r, text) in edits {
        out.replace_range(r, &text);
    }
    Ok(out)
}

pub(crate) fn decimal(v: f64) -> String {
    let s = format!("{v:.5}");
    let s = s.trim_end_matches('0');
    if s.ends_with('.') { format!("{s}0") } else { s.into() }
}

/// Point `i` of an evenly spread sequence in `[0, 1)` with `dims` dimensions. Low
/// discrepancy, and the same on every run.
pub fn spread(dims: usize) -> impl Fn(usize, usize) -> f64 {
    let mut g = 1.5f64;
    for _ in 0..40 {
        g = (1.0 + g).powf(1.0 / (dims as f64 + 1.0));
    }
    move |i, k| (0.5 + (i + 1) as f64 * g.powi(-(k as i32 + 1))).fract()
}

/// Up to `count` different value sets inside `ranges`, never the defaults themselves.
pub fn sample(knobs: &[Knob], ranges: &[(String, f64, f64)], count: usize) -> Result<Vec<Vec<(String, f64)>>, String> {
    let mut used = Vec::new();
    for (name, lo, hi) in ranges {
        let k = knobs.iter().find(|k| k.name == *name && k.editable && !k.color).ok_or_else(|| format!("{name} cannot be varied"))?;
        if !(lo.is_finite() && hi.is_finite() && lo < hi) {
            return Err(format!("{name}: the lower limit must be below the upper one"));
        }
        used.push((k, *lo, *hi));
    }
    if used.is_empty() {
        return Err("choose at least one value to vary".into());
    }
    let (at, mut out) = (spread(used.len()), Vec::new());
    for i in 0..count * 8 {
        let set: Vec<(String, f64)> = used
            .iter()
            .enumerate()
            .map(|(d, (k, lo, hi))| {
                let x = lo + (hi - lo) * at(i, d);
                // Whole values share the range evenly and stay inside it.
                let x = if k.whole { (lo.ceil() + ((hi.floor() - lo.ceil() + 1.0).max(1.0) * at(i, d)).floor()).min(hi.floor()) } else { (x * 1e5).round() / 1e5 };
                (k.name.clone(), x)
            })
            .collect();
        if used.iter().any(|(k, lo, hi)| k.whole && lo.ceil() > hi.floor()) {
            return Err("a whole number has no value inside its limits".into());
        }
        if out.len() < count && !out.contains(&set) && set.iter().zip(&used).any(|(s, u)| s.1 != u.0.value) {
            out.push(set);
        }
    }
    Ok(out)
}

/// `{name: {from, to}}` for the defaults that differ between two sources.
pub(crate) fn changes(before: &str, after: &str) -> Value {
    let all = |src: &str| knobs(src).into_iter().chain(crate::measures(src));
    let old: Vec<Knob> = all(before).collect();
    let map = all(after)
        .filter(|k| k.editable)
        .filter_map(|k| {
            let o = old.iter().find(|o| o.name == k.name && o.editable && o.value != k.value)?;
            Some((k.name.clone(), json!({"from": o.value, "to": k.value})))
        })
        .collect();
    Value::Object(map)
}
