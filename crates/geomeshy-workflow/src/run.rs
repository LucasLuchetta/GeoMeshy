//! Local, persistent modeling runs.
//!
//! A run owns its plan and immutable revision artifacts. The accepted pointer
//! changes only after explicit review. Source snapshots do not include imports.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use geomeshy_validation::plan::{check_plan, validate_plan};
use geomeshy_validation::quality::{compare_reports, Scope};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::{build, read_json, stem, write_json};

/// Hex string from time, process and a counter (unique per call, not secret).
pub fn nonce_hex(bytes: usize) -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut h = Sha256::new();
    h.update(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
            .to_le_bytes(),
    );
    h.update(std::process::id().to_le_bytes());
    h.update(COUNTER.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    h.finalize()
        .iter()
        .take(bytes)
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub struct Run {
    pub root: PathBuf,
}

struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

impl Run {
    pub fn new(root: &Path) -> Run {
        let root = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
        Run { root }
    }

    fn manifest(&self) -> PathBuf {
        self.root.join("run.json")
    }

    fn lock(&self) -> Result<Lock, String> {
        let path = self.root.join(".lock");
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|_| {
                "run locked; remove .lock only after verifying no writer is active".to_string()
            })?;
        Ok(Lock(path))
    }

    pub fn init(&self, plan: &Value) -> Result<Value, String> {
        validate_plan(plan)?;
        if self.root.exists() {
            return Err(format!("{} already exists", self.root.display()));
        }
        std::fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        write_json(&self.root.join("plan.json"), plan)?;
        write_json(
            &self.manifest(),
            &json!({"schema": 1, "accepted": null, "pending": null, "finished": false, "history": []}),
        )?;
        self.status()
    }

    pub fn status(&self) -> Result<Value, String> {
        read_json(&self.manifest())
    }

    pub fn revision(&self, name: &str) -> Result<PathBuf, String> {
        let ok = name.len() == 36
            && name.starts_with("rev-")
            && name[4..]
                .chars()
                .all(|c| matches!(c, '0'..='9' | 'a'..='f'));
        if !ok {
            return Err("invalid revision ID".into());
        }
        Ok(self.root.join(name))
    }

    pub fn metadata(&self, name: &str) -> Result<Value, String> {
        read_json(&self.revision(name)?.join("revision.json"))
    }

    pub fn report(&self, name: &str) -> Result<Value, String> {
        let meta = self.metadata(name)?;
        let model = meta["model"].as_str().ok_or("revision has no model")?;
        read_json(&self.revision(name)?.join(format!("{model}.json")))
    }

    /// Build a candidate revision. After the first accepted revision, declare the
    /// changed (`changes`) or removed (`removals`) components.
    pub fn candidate(
        &self,
        model: &Path,
        changes: Option<Vec<String>>,
        removals: Vec<String>,
    ) -> Result<Value, String> {
        let model =
            std::fs::canonicalize(model).map_err(|e| format!("{}: {e}", model.display()))?;
        let ext = model.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "geo" | "rhai") || !model.is_file() {
            return Err("expected a .geo or .rhai model file".into());
        }
        let _lock = self.lock()?;
        let mut state = self.status()?;
        if state["finished"] == json!(true) || !state["pending"].is_null() {
            return Err("finished run or pending candidate; resolve it first".into());
        }
        let accepted = state["accepted"].as_str().map(str::to_string);
        let no_changes = changes.as_ref().is_none_or(Vec::is_empty);
        if accepted.is_some() && no_changes && removals.is_empty() {
            return Err("declare at least one changed or removed component".into());
        }
        let changes = if accepted.is_some() {
            Some(changes.unwrap_or_default())
        } else {
            changes
        };
        let plan = read_json(&self.root.join("plan.json"))?;
        let name = format!("rev-{}", nonce_hex(16));
        let target = self.revision(&name)?;
        std::fs::create_dir(&target).map_err(|e| e.to_string())?;
        let result = (|| -> Result<Value, String> {
            let source = std::fs::read(&model).map_err(|e| e.to_string())?;
            let source_name = format!("source.{ext}.txt");
            std::fs::write(target.join(&source_name), &source).map_err(|e| e.to_string())?;
            let built = build(&model, &target);
            let log = match &built {
                Ok((_, rep)) => crate::summary(&model, rep, &target),
                Err(e) => format!("build failed: {e}"),
            };
            std::fs::write(target.join("build.log"), log + "\n").map_err(|e| e.to_string())?;
            let (_, report) = built.map_err(|e| format!("build failed: {e}"))?;
            if std::fs::read(&model).map_err(|e| e.to_string())? != source {
                return Err("source changed during build".into());
            }
            let gate = check_plan(&plan, &report, false)?;
            let diff = match &accepted {
                Some(acc) => {
                    let scope = Scope {
                        allow_changes: changes.clone(),
                        allow_removals: removals.clone(),
                        ..Default::default()
                    };
                    Some(compare_reports(
                        &self.report(acc)?["quality"],
                        &report["quality"],
                        &scope,
                    )?)
                }
                None => None,
            };
            let expectation_ok = report["checks"]
                .as_object()
                .is_none_or(|c| c.values().all(|v| v["ok"] == json!(true)));
            let ok = gate["ok"] == json!(true)
                && diff.as_ref().is_none_or(|d| d["ok"] == json!(true))
                && expectation_ok;
            let meta = json!({"id": name, "model": stem(&model), "source": source_name, "baseline": accepted,
                "source_sha256": sha256_hex(&source), "scope": changes, "removals": removals, "plan": gate,
                "comparison": diff, "expectations_ok": expectation_ok, "ok": ok});
            write_json(&target.join("revision.json"), &meta)?;
            state["pending"] = json!(name);
            state["history"]
                .as_array_mut()
                .ok_or("corrupt run.json")?
                .push(json!({"id": name, "event": "candidate"}));
            write_json(&self.manifest(), &state)?;
            Ok(meta)
        })();
        if result.is_err() {
            let _ = std::fs::remove_dir_all(&target);
        }
        result
    }

    pub fn decide(&self, accept: bool, evidence: &str) -> Result<Value, String> {
        if evidence.trim().is_empty() {
            return Err("provide visual review evidence or rejection reason".into());
        }
        let _lock = self.lock()?;
        let mut state = self.status()?;
        let name = state["pending"]
            .as_str()
            .map(str::to_string)
            .ok_or("no pending revision")?;
        if accept && self.metadata(&name)?["ok"] != json!(true) {
            return Err("candidate failed required checks".into());
        }
        if accept {
            state["accepted"] = json!(name);
        }
        state["pending"] = Value::Null;
        state["history"].as_array_mut().ok_or("corrupt run.json")?.push(json!({"id": name, "event": if accept { "accept" } else { "reject" }, "evidence": evidence}));
        write_json(&self.manifest(), &state)?;
        Ok(state)
    }

    pub fn finish(&self) -> Result<Value, String> {
        let _lock = self.lock()?;
        let mut state = self.status()?;
        let accepted = match (&state["pending"], state["accepted"].as_str()) {
            (Value::Null, Some(a)) => a.to_string(),
            _ => return Err("accept a candidate and resolve pending edits first".into()),
        };
        let gate = check_plan(
            &read_json(&self.root.join("plan.json"))?,
            &self.report(&accepted)?,
            true,
        )?;
        if gate["ok"] != json!(true) {
            return Err(format!("incomplete plan: {gate}"));
        }
        state["finished"] = json!(true);
        write_json(&self.manifest(), &state)?;
        Ok(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str =
        "fn build() { box(1, 1, 1).named(\"base\") + box(1, 1, 1).move(1, 0, 0).named(\"arm\") }\n";

    #[test]
    fn accept_reject_and_finish() {
        let root = std::env::temp_dir().join(format!("gm-run-{}", nonce_hex(6)));
        std::fs::create_dir_all(&root).unwrap();
        let model = root.join("model.rhai");
        std::fs::write(&model, MODEL).unwrap();
        let run = Run::new(&root.join("run"));
        run.init(&json!({"schema": 1, "parts": [{"id": "base"}, {"id": "arm", "parent": "base"}]}))
            .unwrap();
        let first = run.candidate(&model, None, vec![]).unwrap();
        assert_eq!(first["ok"], json!(true), "{first}");
        run.decide(true, "front: both parts present").unwrap();
        std::fs::write(&model, MODEL.replace("move(1, 0, 0)", "move(2, 0, 0)")).unwrap();
        let bad = run
            .candidate(&model, Some(vec!["base".into()]), vec![])
            .unwrap();
        assert_eq!(bad["ok"], json!(false));
        assert!(run.decide(true, "not acceptable").is_err());
        run.decide(false, "arm moved outside scope").unwrap();
        assert_eq!(run.status().unwrap()["accepted"], first["id"]);
        let good = run
            .candidate(&model, Some(vec!["arm".into()]), vec![])
            .unwrap();
        assert_eq!(good["ok"], json!(true));
        run.decide(true, "side: arm moved as planned").unwrap();
        assert_eq!(run.finish().unwrap()["finished"], json!(true));
        let page = std::fs::read_to_string(crate::studio::generate(&run).unwrap()).unwrap();
        assert!(page.contains("GeoMeshy Studio"));
        assert!(run
            .candidate(&model, Some(vec!["arm".into()]), vec![])
            .is_err());
        assert!(run.revision("../escape").is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn failed_build_leaves_no_revision() {
        let root = std::env::temp_dir().join(format!("gm-run-{}", nonce_hex(6)));
        std::fs::create_dir_all(&root).unwrap();
        let model = root.join("broken.rhai");
        std::fs::write(&model, "fn build() { box(1) }").unwrap();
        let run = Run::new(&root.join("run"));
        run.init(&json!({"schema": 1, "parts": [{"id": "a"}]}))
            .unwrap();
        assert!(run
            .candidate(&model, None, vec![])
            .unwrap_err()
            .contains("build failed"));
        let dirs = std::fs::read_dir(&run.root)
            .unwrap()
            .filter(|e| e.as_ref().unwrap().path().is_dir())
            .count();
        assert_eq!(dirs, 0);
        assert!(run.status().unwrap()["pending"].is_null());
        let _ = std::fs::remove_dir_all(root);
    }
}
