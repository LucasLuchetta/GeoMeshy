//! `const TEXTURES = #{ part: #{ material: "red-brick" } };` in the text of a model.

use std::ops::Range;

use serde_json::{json, Value};

use crate::knobs::{blank, decimal, skip};

/// The statement at the top level of a source.
fn statement(src: &str) -> Result<Option<Range<usize>>, String> {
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
        let name = blank(s, i);
        if depth != 0 || !matches!(&s[word..i], b"const" | b"let") || !s[name..].starts_with(b"TEXTURES") {
            continue;
        }
        let eq = blank(s, name + "TEXTURES".len());
        if s.get(eq) != Some(&b'=') {
            continue;
        }
        let map = blank(s, eq + 1);
        let end = s[map..].starts_with(b"#{").then(|| blank(s, closing(s, map + 1))).filter(|e| s.get(*e) == Some(&b';'));
        return match end {
            Some(e) => Ok(Some(word..e + 1)),
            None => Err("TEXTURES is not written as a plain #{ ... } map; change it in the model file".into()),
        };
    }
    Ok(None)
}

/// After the brace that closes the one at `i`.
fn closing(s: &[u8], mut i: usize) -> usize {
    let mut open = 0;
    while i < s.len() {
        let next = skip(s, i);
        if next > i {
            i = next;
            continue;
        }
        open += i32::from(s[i] == b'{') - i32::from(s[i] == b'}');
        i += 1;
        if open == 0 {
            break;
        }
    }
    i
}

/// The same source with other library materials: `{part: {material, scale, ...}}`. An empty
/// map takes the statement out. Materials and options are checked by the engine when it
/// builds; this makes sure that they are written as data and nothing else.
pub fn set_textures(src: &str, map: &Value) -> Result<String, String> {
    let map = map.as_object().ok_or("textures: give a map of parts")?;
    let plain = |s: &str| s.len() <= 400 && !s.chars().any(char::is_control);
    let mut lines = String::new();
    for (part, spec) in map {
        let bad = |e: &str| format!("textures, {part}: {e}");
        if !plain(part) {
            return Err("textures: not a part name".into());
        }
        let mut options = Vec::new();
        for (k, v) in spec.as_object().ok_or_else(|| bad("give a material"))? {
            if k.is_empty() || !k.bytes().all(|b| b.is_ascii_lowercase()) {
                return Err(bad("unknown option"));
            }
            options.push(match v {
                Value::String(s) if plain(s) => format!("{k}: {v}"),
                Value::Bool(_) => format!("{k}: {v}"),
                Value::Number(n) if k == "tint" => format!("{k}: 0x{:06X}", n.as_u64().filter(|c| *c <= 0xFFFFFF).ok_or_else(|| bad("not a color"))?),
                Value::Number(n) if n.is_f64() => format!("{k}: {}", decimal(n.as_f64().unwrap_or(1.0))),
                Value::Number(n) => format!("{k}: {n}"),
                _ => return Err(bad(&format!("{k} must be one value"))),
            });
        }
        lines += &format!("    {}: #{{ {} }},\n", json!(part), options.join(", "));
    }
    let text = format!("const TEXTURES = #{{\n{lines}}};");
    let mut out = src.to_string();
    match statement(src)? {
        Some(r) if lines.is_empty() => {
            // Its line goes with it.
            let end = r.end + usize::from(src[r.end..].starts_with('\n'));
            out.replace_range(r.start..end, "");
        }
        Some(r) => out.replace_range(r, &text),
        None if lines.is_empty() => {}
        None => out = format!("{}\n\n{text}\n", src.trim_end()),
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textures_are_added_replaced_and_removed() {
        let src = "// const TEXTURES = no;\nconst H = 1.0;\nfn build() { box(H) }\n";
        let one = set_textures(src, &json!({"wall/a": {"material": "red-brick", "scale": 1.5}})).unwrap();
        assert_eq!(one, format!("{src}\nconst TEXTURES = #{{\n    \"wall/a\": #{{ material: \"red-brick\", scale: 1.5 }},\n}};\n"));
        let two = set_textures(&one, &json!({"b": {"material": "}; \"x", "turned": true, "tint": 255}})).unwrap();
        assert!(two.contains(r#""b": #{ material: "}; \"x", turned: true, tint: 0x0000FF }"#) && !two.contains("wall/a"), "{two}");
        assert_eq!(set_textures(&two, &json!({})).unwrap(), format!("{src}\n"));
        assert_eq!(set_textures(src, &json!({})).unwrap(), src);
        assert!(set_textures("const TEXTURES = pick();", &json!({})).is_err());
        for bad in [json!({"a": {"material": ["x"]}}), json!({"a": {"x: f()": 1}}), json!({"a": "red-brick"}), json!({"a\n": {}}), json!([])] {
            assert!(set_textures(src, &bad).is_err(), "{bad}");
        }
        assert_eq!(crate::knobs(&two).len(), 1, "a scale is not a value of the model");
    }
}
