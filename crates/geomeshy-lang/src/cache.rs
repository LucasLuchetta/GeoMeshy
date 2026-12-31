//! Built skins kept on disk between runs. A model is taken from there only when every source it was
//! built from is the same, letter by letter, and so is this program.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use geomeshy_mesh::rig::{store, AnimationClip, Skin};

/// Models kept; the oldest leave first.
const KEEP: usize = 8;
/// Constants that `build_skin` and `build_animations` do not see unless they name them.
const STAGING: [&str; 2] = ["FILM", "STAGE"];

pub(super) struct Entry {
    file: PathBuf,
    base: PathBuf,
    /// Program and model source.
    key: Vec<u8>,
}

impl Entry {
    /// `None` when the model must not be kept.
    pub(super) fn new(dir: &Path, path: &Path, base: &Path, source: &str) -> Option<Entry> {
        if changes_by_itself(source) {
            return None;
        }
        let program = std::env::current_exe().and_then(std::fs::metadata).ok()?;
        let built = program.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
        let mut key = format!("{} {} {built}\n", env!("CARGO_PKG_VERSION"), program.len()).into_bytes();
        key.extend(without_staging(source).as_bytes());
        // One file for each model, so an edit replaces what it makes useless.
        let name = std::fs::canonicalize(path).ok()?;
        let id = name.to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        Some(Entry { file: dir.join(format!("{id:016x}.skin")), base: base.to_path_buf(), key })
    }

    pub(super) fn read(&self) -> Option<(Skin, Vec<AnimationClip>)> {
        let all = std::fs::read(&self.file).ok()?;
        let mut rest = all.as_slice();
        if part(&mut rest)? != self.key {
            return None;
        }
        let count = u64::from_le_bytes(rest.get(..8)?.try_into().ok()?);
        rest = &rest[8..];
        for _ in 0..count {
            let name = std::str::from_utf8(part(&mut rest)?).ok()?;
            if part(&mut rest)? != std::fs::read(self.base.join(name)).ok()? {
                return None;
            }
        }
        store::read(rest)
    }

    /// Failing to save is no error: the next run builds again.
    pub(super) fn write(&self, imports: &BTreeMap<PathBuf, Vec<u8>>, skin: &Skin, clips: &[AnimationClip]) -> Option<()> {
        if imports.values().any(|s| changes_by_itself(&String::from_utf8_lossy(s))) {
            return None;
        }
        let mut out = Vec::new();
        let mut put = |b: &[u8]| {
            out.extend((b.len() as u64).to_le_bytes());
            out.extend(b);
        };
        put(&self.key);
        let mut list = (imports.len() as u64).to_le_bytes().to_vec();
        for (name, source) in imports {
            for b in [name.to_str()?.as_bytes(), source] {
                list.extend((b.len() as u64).to_le_bytes());
                list.extend(b);
            }
        }
        out.extend(list);
        out.extend(store::write(skin, clips)?);
        let dir = self.file.parent()?;
        std::fs::create_dir_all(dir).ok()?;
        // Whole or not at all, also when two runs save the same model.
        let draft = self.file.with_extension(format!("{}.part", std::process::id()));
        if std::fs::write(&draft, out).and_then(|()| std::fs::rename(&draft, &self.file)).is_err() {
            let _ = std::fs::remove_file(&draft);
            return None;
        }
        let mut kept: Vec<_> = std::fs::read_dir(dir).ok()?.flatten()
            .filter(|f| f.path().extension().is_some_and(|e| e == "skin"))
            .filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path())))
            .collect();
        kept.sort();
        for (_, old) in kept.iter().take(kept.len().saturating_sub(KEEP)) {
            let _ = std::fs::remove_file(old);
        }
        Some(())
    }
}

fn part<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let n = u64::from_le_bytes(rest.get(..8)?.try_into().ok()?).try_into().ok()?;
    let (a, b) = rest[8..].split_at_checked(n)?;
    *rest = b;
    Some(a)
}

/// The clock, and code that this file cannot see, may give another model from the same source.
fn changes_by_itself(source: &str) -> bool {
    source.contains("timestamp") || source.contains("eval")
}

/// The source without `const FILM` and `const STAGE`, so new shots and lights keep the model.
/// All of it when in doubt: when they are named elsewhere, call a function, or are hard to read.
fn without_staging(source: &str) -> String {
    let whole = || source.to_string();
    // Comments and strings blank, everything else in place.
    let Some(code) = code_only(source) else { return whole() };
    let (mut cuts, mut depth, mut i): (Vec<(usize, usize)>, i64, usize) = (Vec::new(), 0, 0);
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    while i < code.len() {
        let start = i == 0 || !word(code[i - 1]);
        if depth == 0 && start && code[i..].starts_with(b"const") {
            let name = i + 5 + code[i + 5..].iter().take_while(|b| b.is_ascii_whitespace()).count();
            let end = name + code[name..].iter().take_while(|b| word(**b)).count();
            if name > i + 5 && STAGING.iter().any(|s| s.as_bytes() == &code[name..end]) {
                let (mut level, mut j) = (0i64, end);
                while j < code.len() && (level > 0 || code[j] != b';') {
                    match code[j] {
                        b'[' | b'{' => level += 1,
                        b']' | b'}' => level -= 1,
                        // A call could change what comes after, such as the next random number.
                        b'(' => return whole(),
                        _ => {}
                    }
                    j += 1;
                }
                cuts.push((i, j));
                i = j;
                continue;
            }
        }
        match code[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    let (mut out, mut at) = (Vec::new(), 0);
    for (a, b) in cuts {
        out.extend(&source.as_bytes()[at..a]);
        at = b;
    }
    out.extend(&source.as_bytes()[at.min(source.len())..]);
    match String::from_utf8(out) {
        Ok(s) if !STAGING.iter().any(|name| s.contains(name)) => s,
        _ => whole(),
    }
}

/// Source bytes with comments and strings as spaces; `None` for text with code inside.
fn code_only(source: &str) -> Option<Vec<u8>> {
    let src = source.as_bytes();
    let mut out = src.to_vec();
    let mut i = 0;
    while i < src.len() {
        let from = i;
        match src[i] {
            b'`' => return None,
            b'#' if matches!(src.get(i + 1), Some(b'"' | b'#' | b'!')) => return None,
            b'/' if src.get(i + 1) == Some(&b'/') => i += src[i..].iter().take_while(|b| **b != b'\n').count(),
            b'/' if src.get(i + 1) == Some(&b'*') => {
                let mut level = 0;
                loop {
                    match src.get(i..i + 2)? {
                        b"/*" => (level, i) = (level + 1, i + 2),
                        b"*/" => (level, i) = (level - 1, i + 2),
                        _ => i += 1,
                    }
                    if level == 0 {
                        break;
                    }
                }
            }
            q @ (b'"' | b'\'') => {
                i += 1;
                while *src.get(i)? != q {
                    i += if src[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            _ => {
                i += 1;
                continue;
            }
        }
        out[from..i].fill(b' ');
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_shots_and_lights_leave_the_key() {
        let model = |stage: &str, rest: &str| format!("const A = 1; // const STAGE = 2;\nconst STAGE = {stage};\nfn build() {{ A }}\n{rest}");
        let key = |stage: &str, rest: &str| without_staging(&model(stage, rest));
        assert_eq!(key("#{ a: [1, 2] }", ""), model("#{ a: [1, 2] }", ""), "a comment that names it keeps all");
        let model = |stage: &str, rest: &str| format!("const A = \"a;b\";\nconst STAGE = {stage};\nfn build() {{ A }}\n{rest}");
        let key = |stage: &str, rest: &str| without_staging(&model(stage, rest));
        assert_eq!(key("#{ a: [1, 2] }", ""), key("#{ /* ; } */ b: \"};\" }", ""));
        assert_ne!(key("1", ""), key("1", "fn more() {}"));
        assert!(!key("1", "").contains("STAGE") && key("1", "").contains("fn build() { A }"));
        // In doubt nothing is left out.
        for (stage, rest) in [("random(0, 1)", ""), ("1", "fn f() { global::STAGE }"), ("`${A}`", ""), ("1", "fn f() { \"STAGE\" }"), ("\"open", "")] {
            assert_eq!(key(stage, rest), model(stage, rest));
        }
        assert!(without_staging("fn f() { const FILM = 1; }").contains("FILM"));
    }
}
