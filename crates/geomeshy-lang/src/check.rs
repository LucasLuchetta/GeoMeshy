//! Mistakes a failed script has besides the one that stopped it. A script that runs is never
//! checked, so nothing here can reject a valid model; only written-out values are judged.

use std::collections::BTreeSet;

use rhai::{ASTNode, Engine, Expr, FnCallExpr, OptimizationLevel, Position};

use crate::help::{nearest, signatures, Signature, ALIASES};

/// Functions of Rhai itself. A name listed here is left alone.
const RHAI: &str = "E PI abs acos acosh all append as_string asin asinh atan atanh bits blob bytes call ceiling chars chop clear contains cos cosh crop curry debug dedup drain elapsed end ends_with eval exit exp extract fill_with filter find find_map floor Fn for_each fraction get get_bit get_bits get_fn_metadata_list hypot index_of insert int is_anonymous is_def_fn is_def_var is_empty is_even is_exclusive is_finite is_inclusive is_infinite is_nan is_odd is_shared is_zero keys len ln log make_lower make_upper map max min mixin name order order_by order_desc pad parse_be_float parse_be_int parse_float parse_int parse_json parse_le_float parse_le_int pop print push range reduce reduce_rev remove replace retain reverse round set set_bit set_bits set_tag shift sign sin sinh sleep some sort sort_by sort_desc splice split split_rev sqrt start starts_with sub_string tag take tan tanh timestamp to_array to_binary to_blob to_chars to_debug to_degrees to_float to_hex to_int to_json to_lower to_octal to_radians to_string to_upper trim truncate type_of values write_ascii write_be write_le write_utf8 zip";

const MOST: usize = 8;

struct Found {
    at: Position,
    /// What the main error would mention if it were about this.
    word: String,
    text: String,
}

/// `Some(got)` when a written-out value cannot be what `kind` asks for.
fn wrong(kind: &str, e: &Expr) -> Option<String> {
    enum Is {
        Number(f64),
        Bool,
        Text,
        List(usize),
        Map,
    }
    let (is, got) = match e {
        Expr::IntegerConstant(i, _) => (Is::Number(*i as f64), i.to_string()),
        Expr::FloatConstant(f, _) => (Is::Number(**f), f.to_string()),
        Expr::BoolConstant(b, _) => (Is::Bool, b.to_string()),
        Expr::StringConstant(s, _) => (Is::Text, format!("\"{s}\"")),
        Expr::Array(a, _) => (Is::List(a.len()), format!("a list of {}", a.len())),
        Expr::Map(..) => (Is::Map, "#{...}".into()),
        _ => return None,
    };
    let fits = match kind {
        "number" => matches!(is, Is::Number(_)),
        "int" => matches!(is, Is::Number(x) if x.fract() == 0.0 && x >= 0.0),
        "bool" => matches!(is, Is::Bool),
        "string" => matches!(is, Is::Text),
        "color" => matches!(is, Is::Number(_) | Is::List(3)),
        "point" | "[x, y, z] degrees" => matches!(is, Is::List(3)),
        "number or point" => matches!(is, Is::Number(_) | Is::List(3)),
        "#{...}" | "#{ name: number }" => matches!(is, Is::Map),
        "list" | "points" | "colors" | "rows of points" | "[[a, b], ...]" | "[a, b] or one per point" | "point or one per point" => {
            matches!(is, Is::List(_))
        }
        "number or one per point" => matches!(is, Is::Number(_) | Is::List(_)),
        _ => true,
    };
    (!fits).then_some(got)
}

fn call(f: &FnCallExpr, at: Position, method: bool, own: &BTreeSet<String>, out: &mut Vec<Found>) {
    let name = f.name.as_str();
    if f.op_token.is_some() || !f.namespace.is_empty() || own.contains(name) || RHAI.split(' ').any(|n| n == name) {
        return;
    }
    let known: Vec<&Signature> = signatures().iter().filter(|s| s.name == name).collect();
    if known.is_empty() {
        // Without a likely meaning this may be a name the index does not have.
        let guess = ALIASES.iter().find(|a| a.0 == name).map(|a| a.1);
        if let Some(g) = guess.or_else(|| nearest(name, signatures().iter().map(|s| s.name.as_str()))) {
            let form = signatures().iter().find(|s| s.name == g).map_or(g.to_string(), |s| s.to_string());
            out.push(Found { at, word: name.into(), text: format!("unknown function {name}; did you mean {form}") });
        }
        return;
    }
    // Every form of the function, with the object it is called on as the first argument.
    let mut forms = Vec::new();
    for s in &known {
        let Some(p) = &s.params else { return };
        let mut kinds: Vec<&str> = s.receiver.iter().map(|_| "").collect();
        kinds.extend(p.iter().map(|p| p.split_once(": ").map_or(if p.starts_with("#{") { "#{...}" } else { "" }, |k| k.1)));
        if p.last().is_some_and(|p| p.starts_with("[#{")) {
            kinds.pop();
            forms.push((*s, kinds.clone()));
            kinds.push("#{...}");
        }
        forms.push((*s, kinds));
    }
    let given = f.args.len() + usize::from(method);
    forms.retain(|x| x.1.len() == given);
    if forms.is_empty() {
        let accepted: Vec<String> = known.iter().take(3).map(|s| s.to_string()).collect();
        out.push(Found { at, word: name.into(), text: format!("{name}: no form takes these {} arguments; accepted: {}", f.args.len(), accepted.join(" | ")) });
        return;
    }
    let skip = usize::from(method);
    for (i, a) in f.args.iter().enumerate() {
        let bad: Vec<_> = forms.iter().filter_map(|x| wrong(x.1[i + skip], a).map(|got| (x, got))).collect();
        if bad.len() == forms.len() {
            let ((s, kinds), got) = &bad[0];
            let label = s.params.as_ref().and_then(|p| p[(i + skip).saturating_sub(usize::from(s.receiver.is_some()))].split(':').next());
            let label = label.unwrap_or("argument");
            out.push(Found { at: a.position(), word: name.into(), text: format!("{name}: {label}: expected {}, got {got}", kinds[i + skip]) });
        }
        let Expr::Map(m, _) = a else { continue };
        if !forms.iter().all(|x| x.0.strict) {
            continue;
        }
        for (key, value) in &m.0 {
            let k = key.name.as_str();
            let all: BTreeSet<&str> = forms.iter().flat_map(|x| x.0.options.iter().map(String::as_str)).collect();
            if !all.contains(k) {
                let hint = nearest(k, all.iter().copied()).map_or(String::new(), |n| format!(" (did you mean \"{n}\"?)"));
                let all: Vec<&str> = all.into_iter().collect();
                out.push(Found { at: key.pos, word: format!("\"{k}\""), text: format!("{name}: unknown option \"{k}\"{hint}; options: {}", all.join(", ")) });
                continue;
            }
            let kinds: Vec<&str> = forms.iter().filter_map(|x| x.0.kind(k)).collect();
            if let (true, Some(got)) = (kinds.len() == forms.len(), kinds.first().and_then(|kind| wrong(kind, value))) {
                out.push(Found { at: key.pos, word: format!("option {k}:"), text: format!("{name}: option {k}: expected {}, got {got}", kinds[0]) });
            }
        }
    }
}

fn find(src: &str) -> Vec<Found> {
    let mut e = Engine::new();
    // Folding would hide the written values.
    e.set_optimization_level(OptimizationLevel::None);
    e.set_max_expr_depths(256, 256);
    let Ok(ast) = e.compile(src) else { return Vec::new() };
    let mut own = BTreeSet::new();
    for f in ast.iter_functions() {
        own.insert(f.name.to_string());
        own.extend(f.params.iter().map(|p| p.to_string()));
    }
    let words: Vec<&str> = src.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).collect();
    own.extend(words.windows(2).filter(|w| ["let", "const", "for"].contains(&w[0])).map(|w| w[1].to_string()));
    let mut out = Vec::new();
    ast.walk(&mut |path: &[ASTNode]| {
        match path.last() {
            Some(ASTNode::Expr(Expr::FnCall(f, at))) => call(f, *at, false, &own, &mut out),
            Some(ASTNode::Expr(Expr::MethodCall(f, at))) => call(f, *at, true, &own, &mut out),
            Some(ASTNode::Stmt(rhai::Stmt::FnCall(f, at))) => call(f, *at, false, &own, &mut out),
            _ => {}
        }
        true
    });
    out.sort_by_key(|f| (f.at.line(), f.at.position()));
    out.dedup_by(|a, b| a.at == b.at && a.text == b.text);
    out
}

/// The other mistakes, as lines to add to the error `main` raised at `line`.
pub(crate) fn others(src: &str, main: &str, line: Option<usize>) -> String {
    let mut found = find(src);
    found.retain(|f| line.is_none() || f.at.line() != line || !main.contains(&f.word));
    if found.is_empty() {
        return String::new();
    }
    let mut out = String::from("\nother mistakes in this script, fix them together:");
    for f in found.iter().take(MOST) {
        out += &format!("\n  line {}: {}", f.at.line().unwrap_or(0), f.text);
    }
    if found.len() > MOST {
        out += &format!("\n  and {} more", found.len() - MOST);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn working_examples_have_nothing_to_report() {
        fn scripts(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    scripts(&p, out);
                } else if p.extension().is_some_and(|x| x == "rhai") {
                    out.push(p);
                }
            }
        }
        let mut all = Vec::new();
        scripts(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples")), &mut all);
        assert!(all.len() > 40, "{}", all.len());
        let mut bad = Vec::new();
        for p in all {
            let text = others(&std::fs::read_to_string(&p).unwrap(), "", None);
            if !text.is_empty() {
                bad.push(format!("{}{text}", p.display()));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn one_run_tells_every_mistake() {
        let src = "fn build() {\n let o = object(\"a\");\n o.mesh(blob([[[0, 0, 0], 1]], 0.2, #{ smooth: 0.02 }), \"m\", #{});\n o.box([0, 0], [1, 1, 1], \"m\", #{ bevell: 0.1 });\n o.sweep([[0, 0, 0], [0, 1, 0]], 0.1);\n o.finish(#{ ground: true });\n o\n}";
        let e = crate::run_model(src, None).unwrap_err();
        assert_eq!(e.matches("option smooth").count(), 1, "{e}");
        for part in ["line 4: box: center: expected point, got a list of 2", "line 4: box: unknown option \"bevell\" (did you mean \"bevel\"?)",
            "line 5: sweep: no form takes these 2 arguments", "line 6: finish: option ground: expected number, got true"] {
            assert!(e.contains(part), "{part}\n{e}");
        }
    }

    #[test]
    fn quick_reference_runs() {
        let guide = crate::guides::guide("quick").unwrap();
        assert!(guide.len() < 4500, "{}", guide.len());
        let script = guide.split("```rhai\n").nth(1).unwrap().split("```").next().unwrap();
        let (report, warnings) = crate::run_model(script, None).unwrap().asset.unwrap().report();
        assert!(warnings.is_empty() && report["sample"]["open_edges"] == 0, "{report} {warnings:?}");
    }

    #[test]
    fn own_and_unknown_names() {
        assert_eq!(others("fn boxx(a) { a } fn build() { let tub = |x| x; boxx(1); tub(2) }", "", None), "");
        assert!(others("fn build() { cube(1, 1, 1) }", "", None).contains("did you mean box("));
    }
}
