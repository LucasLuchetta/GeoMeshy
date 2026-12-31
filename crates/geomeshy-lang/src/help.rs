//! Signatures of the script API, read from the registration source compiled into this
//! binary, and error messages that use them. The list cannot drift from the code.

use rhai::Position;
use serde_json::{json, Value};
use std::sync::OnceLock;

const SOURCES: [(&str, &str); 3] = [
    ("crates/geomeshy-lang/src/api.rs", include_str!("api.rs")),
    ("crates/geomeshy-lang/src/asset.rs", include_str!("asset.rs")),
    ("crates/geomeshy-lang/src/puppet.rs", include_str!("puppet.rs")),
];

/// One registered overload.
#[derive(Clone, Debug)]
pub struct Signature {
    pub group: String,
    /// Includes the module: `sdf::sphere`.
    pub name: String,
    /// Type the function is called on, for methods.
    pub receiver: Option<String>,
    /// `None` when the source does not spell the parameters out.
    pub params: Option<Vec<String>>,
    /// Keys accepted by an option map.
    pub options: Vec<String>,
    /// What each option takes and its default, where the source says so: `("smooth", "int", "6")`.
    pub kinds: Vec<(String, &'static str, String)>,
    /// The function refuses any option that is not listed.
    pub strict: bool,
    /// Comment directly above the registration.
    pub note: String,
    pub source: &'static str,
    pub line: usize,
}

impl Signature {
    /// What an option takes, when known.
    pub fn kind(&self, option: &str) -> Option<&'static str> {
        self.kinds.iter().find(|k| k.0 == option).map(|k| k.1)
    }

    /// Options with types and defaults. Those shared by all parts are only named.
    fn options_text(&self) -> String {
        let common = crate::asset::COMMON.iter().all(|c| self.options.iter().any(|o| o == c));
        let mut out: Vec<String> = Vec::new();
        for o in self.options.iter().filter(|o| !common || !crate::asset::COMMON.contains(&o.as_str())) {
            out.push(match self.kinds.iter().find(|k| k.0 == *o) {
                Some((_, kind, default)) if default.is_empty() => format!("{o}: {kind}"),
                Some((_, kind, default)) => format!("{o}: {kind} = {default}"),
                None => o.clone(),
            });
        }
        if common {
            out.push(format!("common ({})", crate::asset::COMMON.join(", ")));
        }
        out.join(", ")
    }

    fn call_text(&self) -> String {
        let on = self.receiver.as_ref().map_or(String::new(), |r| r.to_lowercase() + ".");
        format!("{on}{}({})", self.name, self.params.as_ref().map_or("...".into(), |p| p.join(", ")))
    }
}

impl std::fmt::Display for Signature {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.call_text())?;
        if !self.options.is_empty() {
            write!(f, "  options: {}", self.options_text())?;
        }
        Ok(())
    }
}

/// String literals in `s`.
fn literals(s: &str) -> Vec<String> {
    s.split('"').skip(1).step_by(2).map(String::from).collect()
}

fn is_key(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Option names mentioned as match arms (`"key" =>`) or lookups (`get(&o, "key")`).
fn keys_in(body: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |k: String| {
        if is_key(&k) && !out.contains(&k) {
            out.push(k);
        }
    };
    if let Some(at) = body.find("Opts::") {
        let call = &body[at..];
        if let (Some(a), Some(b)) = (call.find("&["), call.find("])")) {
            literals(&call[a..b.max(a)]).into_iter().for_each(&mut add);
        }
        if call.starts_with("Opts::new") {
            crate::asset::COMMON.iter().for_each(|k| add(k.to_string()));
        }
        return out;
    }
    let parts: Vec<&str> = body.split('"').collect();
    for i in (1..parts.len()).step_by(2) {
        let after = parts.get(i + 1).map_or("", |s| s.trim_start());
        let before = parts[i - 1].trim_end();
        let arm = after.starts_with("=>") || (after.starts_with('|') && !after.starts_with("||"));
        let lookup = ["get(&o,", "get(&m,", "o.get(", "m.get(", "get(&opts,"].iter().any(|p| before.ends_with(p));
        if arm || lookup {
            add(parts[i].to_string());
        }
    }
    out
}

/// Text between the parenthesis that closes just before `s` and its partner.
fn arguments(s: &str) -> &str {
    let mut depth = 1;
    for (i, c) in s.char_indices() {
        depth += match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        };
        if depth == 0 {
            return &s[..i];
        }
    }
    s
}

/// `f(` as a whole word.
fn calls(s: &str, f: &str) -> bool {
    s.match_indices(f).any(|(i, _)| {
        !s[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_')
            && !s[i + f.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
    })
}

/// What a conversion in the source accepts.
fn converted(s: &str) -> Option<&'static str> {
    let has = |f| calls(s, f);
    Some(match () {
        _ if s.contains("<Map>") => "#{ name: number }",
        _ if has("num") && has("pt") => "number or point",
        _ if has("count") || has("whole") || has("as_int") => "int",
        _ if has("as_bool") => "bool",
        _ if has("rotation") => "[x, y, z] degrees",
        _ if has("rgb") => "color",
        _ if has("pt") => "point",
        _ if has("num") => "number",
        _ => return None,
    })
}

/// Types and defaults of the options that `body` reads.
fn kinds_in(body: &str, keys: &[String]) -> Vec<(String, &'static str, String)> {
    let mut out = Vec::new();
    for k in keys {
        let read = [(".num(", "number"), (".count(", "int"), (".flag(", "bool"), (".with(", "")].iter().find_map(|(f, kind)| {
            let call = format!("{f}\"{k}\",");
            let args = arguments(&body[body.find(&call)? + call.len()..]);
            let default = args.split(',').next().unwrap_or("").trim();
            let kind = if kind.is_empty() { converted(args.split_once(',').map_or("", |a| a.1))? } else { kind };
            let default = default.strip_suffix(".0").unwrap_or(default);
            Some((kind, if default.parse::<f64>().is_ok() || default == "true" { default } else { "" }))
        });
        let arm = || {
            let (_, arm) = body.split_once(&format!("\"{k}\""))?;
            let arm = arm.trim_start().strip_prefix("=>")?;
            Some((converted(arm.lines().next()?.split(",\"").next()?)?, ""))
        };
        let shared = || match k.as_str() {
            _ if !body.contains("Opts::") => None,
            "at" | "away" | "toward" | "along" => Some(("point", "")),
            "rot" => Some(("[x, y, z] degrees", "")),
            "color" => Some(("color", "")),
            "colors" => Some(("colors", "")),
            "flat" | "flip" => Some(("bool", "")),
            _ => None,
        };
        if let Some((kind, default)) = read.or_else(arm).or_else(shared) {
            out.push((k.clone(), kind, default.to_string()));
        }
    }
    out
}

/// What an untyped parameter takes, unless that is just a number.
fn argument_kind(name: &str, body: &str) -> Option<&'static str> {
    let with = |f: &str| calls(body, &format!("{f}(&{name}"));
    let list = body.split_once(&format!("list(&{name},")).map(|(_, r)| arguments(r));
    let each = list.and_then(|a| a.split_once(',')).map(|a| a.1.trim());
    Some(match each {
        Some("pair") if with("pair") => "[a, b] or one per point",
        Some("pair") => "[[a, b], ...]",
        Some("pt") if with("pt") => "point or one per point",
        Some("pt") => "points",
        Some(e) if e.contains("list(r") => "rows of points",
        Some(_) => return None,
        None if with("radii") => "number or one per point",
        None if with("points") => "points",
        None if with("num") => return None,
        None if with("pt") => "point",
        None if with("rgb") => "color",
        None if with("count") => "int",
        None => return None,
    })
}

type Keys = (Vec<String>, Vec<(String, &'static str, String)>);

fn type_label(t: &str) -> Option<String> {
    let t = t.trim().trim_start_matches('&').trim_start_matches("mut ").trim();
    Some(match t {
        "Dynamic" => return None,
        "str" | "ImmutableString" => "string".into(),
        "INT" => "int".into(),
        "f64" => "float".into(),
        "Array" => "list".into(),
        "Map" => "#{...}".into(),
        "FnPtr" => "function".into(),
        "Handle" => "Object".into(),
        _ => t.rsplit("::").next().unwrap_or(t).into(),
    })
}

fn parse(source: &'static str, text: &str, out: &mut Vec<Signature>) {
    const CALLS: [&str; 4] = [".register_fn(", "reg!(", "part!(", ".set_native_fn("];
    // Helpers that read option maps: name -> keys.
    let mut helpers: Vec<(String, Keys)> = Vec::new();
    for origin in SOURCES.map(|s| s.1) {
        for (at, _) in origin.match_indices("fn ") {
            // Another file only lends the helpers it shares.
            if origin != text && !origin[..at].ends_with("pub(crate) ") {
                continue;
            }
            let rest = &origin[at + 3..];
            let (Some(open), Some(brace)) = (rest.find('('), rest.find('{')) else {
                continue;
            };
            if open > brace || open > 60 || rest[..open].starts_with("register") {
                continue;
            }
            let sig = &rest[open..brace];
            if sig.contains("Map") && sig.contains(':') {
                let end = rest[brace..]
                    .find("\nfn ")
                    .into_iter()
                    .chain(rest[brace..].find("register_fn("))
                    .min()
                    .unwrap_or(rest.len() - brace);
                let body = &rest[brace..brace + end];
                let keys = keys_in(body);
                let kinds = kinds_in(body, &keys);
                helpers.push((rest[..open].trim().into(), (keys, kinds)));
            }
        }
    }
    let mut found: Vec<(usize, &str)> = CALLS
        .iter()
        .flat_map(|c| text.match_indices(c).map(move |(i, _)| (i, *c)))
        .collect();
    found.sort_unstable();
    for (n, &(at, call)) in found.iter().enumerate() {
        let line_start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let before = text[line_start..at].trim();
        if before.starts_with("//") {
            continue;
        }
        let Some(group) = text[..at]
            .rfind("fn register_")
            .and_then(|i| text[i + 12..].split_once('('))
            .map(|g| g.0)
        else {
            continue;
        };
        let body = &text[at + call.len()..found.get(n + 1).map_or(text.len(), |f| f.0)];
        // The last call of a function ends with it.
        let body = body.split_once("\nfn ").map_or(body, |b| b.0);
        let body = if call == "reg!(" { body.split_once(',').map_or("", |b| b.1) } else { body };
        let Some((name, rest)) = body
            .trim_start()
            .strip_prefix('"')
            .and_then(|s| s.split_once('"'))
        else {
            continue;
        };
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let module = match (group, before) {
            ("sdf", "m") => "sdf::",
            ("procedural", "s") => "scenery::",
            ("procedural", "a") => "arch::",
            _ => "",
        };
        let mut receiver = None;
        let mut map = false;
        // A closure must start right after the name, optionally with `move`.
        let closure = rest.trim_start_matches([',', ' ', '\n', '\r']);
        let closure = closure.strip_prefix("move").map_or(closure, str::trim_start);
        let params = closure.strip_prefix('|').and_then(|c| c.split_once('|')).map(|(args, _)| {
            let args = args.split(';').next().unwrap_or("");
            // `part!` names the receiver without a type and also takes options.
            let part = call == "part!(";
            if part {
                receiver = Some("Object".to_string());
                map = true;
            }
            let mut p: Vec<String> = Vec::new();
            for (i, a) in args.split(',').map(str::trim).filter(|a| !a.is_empty()).enumerate() {
                let (name, ty) = a.split_once(':').map_or((a, "Dynamic"), |(n, t)| (n.trim(), t.trim()));
                if ty.contains("NativeCallContext") || (part && i == 0) {
                    continue;
                }
                if ty.starts_with("&mut") && receiver.is_none() && p.is_empty() {
                    receiver = type_label(ty);
                    continue;
                }
                let name = name.trim_start_matches("mut ").trim_start_matches('_');
                map |= ty == "Map" || ty.ends_with("&Map");
                p.push(type_label(ty).map_or(name.to_string(), |t| match t.as_str() {
                    "#{...}" => "#{...}".into(),
                    t => format!("{name}: {t}"),
                }));
                if ty == "Dynamic" {
                    if let Some(kind) = argument_kind(name, rest).filter(|k| *k != name) {
                        let last = p.len() - 1;
                        p[last] = format!("{name}: {kind}");
                    }
                }
            }
            if part {
                p.push("[#{...}]".into());
            }
            p
        });
        let mut options = Vec::new();
        let mut kinds = Vec::new();
        // Written with `Opts`, which knows every key; other maps may come from helpers.
        let strict = map && rest.contains("Opts::") && name != "drawing";
        if map {
            options = keys_in(rest);
            kinds = kinds_in(rest, &options);
            for (h, (keys, more)) in helpers.iter().filter(|_| !strict) {
                let word = |i: usize| !rest[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_');
                if rest.match_indices(&format!("{h}(")).any(|(i, _)| word(i)) {
                    for k in keys {
                        if !options.contains(k) {
                            kinds.extend(more.iter().filter(|m| m.0 == *k).cloned());
                            options.push(k.clone());
                        }
                    }
                }
            }
        }
        let mut note: Vec<&str> = Vec::new();
        for l in text[..line_start].lines().rev() {
            match l.trim().strip_prefix("//") {
                Some(c) => note.insert(0, c.trim_start_matches('/').trim()),
                None => break,
            }
        }
        out.push(Signature {
            group: group.into(),
            name: format!("{module}{name}"),
            receiver,
            params,
            options,
            kinds,
            strict,
            note: note.join(" "),
            source,
            line: text[..at].matches('\n').count() + 1,
        });
    }
}

/// Every overload in the script API.
pub fn signatures() -> &'static [Signature] {
    static ALL: OnceLock<Vec<Signature>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut out = Vec::new();
        for (path, text) in SOURCES {
            parse(path, text, &mut out);
        }
        out
    })
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let next = (prev + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            prev = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// Closest candidate, if it is plausibly a typo.
pub fn nearest<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let w = word.to_lowercase();
    all.map(|c| (distance(&w, &c.to_lowercase()), c))
        .min_by_key(|x| x.0)
        .filter(|x| x.0 <= (w.len() / 3).max(1))
        .map(|x| x.1)
}

/// Names used by other tools for something that exists here.
pub(crate) const ALIASES: [(&str, &str); 17] = [
    ("translate", "move"), ("rotate_x", "rotate"), ("rotate_y", "rotate"), ("rotate_z", "rotate"),
    ("color", "paint"), ("colour", "paint"), ("set_color", "paint"), ("cube", "box"),
    ("name", "named"), ("union", "mesh_union"), ("difference", "mesh_difference"), ("subtract", "mesh_difference"),
    ("intersect", "mesh_intersection"), ("bevel", "roundbox"), ("revolve", "lathe"), ("group", "join"), ("draped", "sewing"),
];

fn overloads(name: &str) -> Vec<String> {
    let mut v: Vec<String> = signatures().iter().filter(|s| s.name == name).map(|s| s.to_string()).collect();
    v.dedup();
    v
}

/// Add the source line and, for unknown functions, the signatures that do exist.
pub(crate) fn explain(message: &str, pos: Position, src: &str) -> String {
    let mut out = message.to_string();
    if let Some(line) = pos.line() {
        if let Some(text) = src.lines().nth(line - 1) {
            let col = pos.position().unwrap_or(1);
            let n = line.to_string();
            let caret: String = text.chars().take(col.saturating_sub(1)).map(|c| if c == '\t' { '\t' } else { ' ' }).collect();
            out += &format!("\n  {n} | {text}\n  {} | {caret}^", " ".repeat(n.len()));
        }
    }
    if message.contains("Data race detected") {
        out += "\n  a |...| function here reads the same variable that it is called on, as in q[0].map(|p| p + q[1]).\n  copy it first: let a = q[0]; let b = q[1]; a.map(|p| p + b)";
        return out;
    }
    let Some(call) = message.split_once("Function not found: ").map(|m| m.1) else {
        return out;
    };
    let name = call.split([' ', '(']).next().unwrap_or("");
    let known = overloads(name);
    if !known.is_empty() {
        out += "\n  accepted forms:";
        for s in known.iter().take(10) {
            out += &format!("\n    {s}");
        }
        return out;
    }
    if ["sin", "cos", "tan", "sqrt", "exp", "ln", "asin", "acos", "atan", "floor", "ceiling", "round"].contains(&name) {
        out += &format!("\n  {name} takes a float (write 2.0 instead of 2, or x.to_float())");
        return out;
    }
    if name.starts_with("anon$") {
        out += "\n  the |...| function above is called with the values in brackets: write one parameter for each, as |p, region|";
        return out;
    }
    let own: Vec<&str> = src.lines().map(str::trim).filter(|l| l.strip_prefix("fn ").and_then(|r| r.strip_prefix(name)).is_some_and(|r| r.trim_start().starts_with('('))).collect();
    if !own.is_empty() {
        out += &format!("\n  the script has: {}\n  the call gives other arguments. If it should reach a local let {name} = |...|, give the two different names", own.join(" "));
        return out;
    }
    let short = name.rsplit("::").next().unwrap_or(name);
    let guess = ALIASES
        .iter()
        .find(|a| a.0 == short)
        .map(|a| a.1)
        .or_else(|| nearest(name, signatures().iter().map(|s| s.name.as_str())));
    match guess {
        Some(g) => {
            out += "\n  did you mean:";
            for s in overloads(g).iter().take(4) {
                out += &format!("\n    {s}");
            }
        }
        None => out += &format!("\n  search with: geomeshy api {short}"),
    }
    out
}

/// Long option lists that many functions share are written once in an answer.
#[derive(Default)]
pub(crate) struct Lists(Vec<(String, &'static str)>);

impl Lists {
    pub fn text(&mut self, s: &'static Signature) -> String {
        let options = s.options_text();
        match self.0.iter().find(|l| l.0 == options) {
            Some((_, first)) if s.options.len() > 8 && *first != s.name => format!("{}  options: as {first}", s.call_text()),
            _ => {
                self.0.push((options, &s.name));
                s.to_string()
            }
        }
    }
}

/// Compact text reference. An empty query lists everything; otherwise groups or names
/// containing the text.
pub fn reference(query: &str) -> String {
    let q = query.trim().to_lowercase();
    let mut out = String::new();
    if q.is_empty() {
        out += CONVENTIONS;
    }
    let mut group = "";
    let mut last = String::new();
    let mut lists = Lists::default();
    for s in signatures() {
        let hit = q.is_empty() || s.group == q || s.name.to_lowercase().contains(&q);
        let text = s.to_string();
        if !hit || text == last {
            continue;
        }
        if s.group != group {
            group = &s.group;
            out += &format!("\n[{group}]\n");
        }
        out += &lists.text(s);
        if !s.note.is_empty() {
            out += &format!("  // {}", s.note);
        }
        out.push('\n');
        last = text;
    }
    let spelled = format!("common ({})", crate::asset::COMMON.join(", "));
    if out.contains(&spelled) {
        out = out.replace(&spelled, "common");
        out += "\ncommon: at: point; rot: [x, y, z] degrees; color: 0xRRGGBB, or |position, normal| color except on box, crystal, feather; colors: list; flat, flip: bool\n";
    }
    if out.is_empty() {
        if let Some(a) = ALIASES.iter().find(|a| a.0 == q) {
            return reference(a.1);
        }
        let near = nearest(&q, signatures().iter().map(|s| s.name.as_str()));
        out = format!(
            "nothing matches \"{query}\"{}\n",
            near.map_or(String::new(), |n| format!("; closest name: {n}"))
        );
    }
    out
}

pub fn to_json(s: &Signature) -> Value {
    json!({"signature": s.to_string(), "source": s.source, "line": s.line})
}

pub(crate) const CONVENTIONS: &str = "\
GeoMeshy script API (.rhai). Meters, Y up, front is +Z, degrees.
Points: [x, y, z] or vec3(x, y, z). Colors: 0xRRGGBB or [r, g, b] from 0 to 1 (sRGB).
A model defines fn build() returning a mesh (join([...])), an object, or a list of objects.
Mesh methods return a new mesh: chain them. Object methods change the object.
Whole numbers divide to whole numbers: 1 / 4 == 0. Use frac(1, 4) or 1.0 / 4.
Functions only see their arguments and global::CONSTANT, not outer variables.
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signatures_come_from_the_source() {
        let all: Vec<String> = signatures().iter().map(|s| s.to_string()).collect();
        let has = |s: &str| assert!(all.iter().any(|x| x == s), "{s} missing from {all:#?}");
        has("box(width, height, depth)");
        has("mesh.rotate(axis_name: string, degrees)");
        has("sdf::sphere(center: point, radius)");
        has("object.finish(#{...})  options: ao: number, ao_distance: number, rays: int, sharp_angle: number, ground: number, ao_scale: #{ name: number }");
        has("blob(balls: list, voxel, #{...})  options: smooth: int = 6, triangles: int = 1600");
        let unknown = signatures().iter().filter(|s| s.params.is_none()).count();
        assert!(unknown * 20 < all.len(), "{unknown} of {} without parameters", all.len());
        let tube = overloads("tube");
        assert!(tube.iter().any(|s| s.contains("options: segs: int = 8, cap: bool = true, common (at, rot")), "{tube:?}");
        assert!(reference("").len() > 8000);
        assert!(reference("lathee").contains("lathe"));
    }

    #[test]
    fn errors_teach() {
        let e = crate::eval_mesh("let a = 1;\nbox(1, 1, 1).rotate_x(90)").unwrap_err();
        assert!(e.contains("2 | box(1, 1, 1)") && e.contains("mesh.rotate(axis_name: string"), "{e}");
        let e = crate::eval_mesh("cylinder(1)").unwrap_err();
        assert!(e.contains("cylinder(radius, height)"), "{e}");
        let e = crate::eval_mesh("cylindre(1, 2)").unwrap_err();
        assert!(e.contains("did you mean") && e.contains("cylinder(radius"), "{e}");
    }
}
