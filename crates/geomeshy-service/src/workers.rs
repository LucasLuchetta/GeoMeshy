//! Builds started from the Studio, each in its own `geomeshy` process.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use geomeshy_project::{Operation, Store};

/// Builds at once. Rendering already uses every core.
const SLOTS: usize = 2;
/// Builds waiting or running.
const QUEUE: usize = 32;
const LIMIT: Duration = Duration::from_secs(30 * 60);
const TRIAL_LIMIT: Duration = Duration::from_secs(90);
const TICK: Duration = Duration::from_millis(40);

#[derive(Default)]
struct Shared {
    busy: Mutex<usize>,
    free: Condvar,
    /// Cancel flag of every waiting or running operation.
    active: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

#[derive(Default)]
pub(crate) struct Workers(Arc<Shared>);

impl Workers {
    pub fn active(&self) -> Vec<String> {
        self.0.active.lock().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect()
    }

    pub fn cancel(&self, id: &str) -> bool {
        match self.0.active.lock().unwrap_or_else(|e| e.into_inner()).get(id) {
            Some(flag) => {
                flag.store(true, Ordering::Relaxed);
                self.0.free.notify_all();
                true
            }
            None => false,
        }
    }

    pub fn start(&self, engine: PathBuf, model: PathBuf, op: Operation) -> Result<(), String> {
        let (id, cancel, shared) = (op.id().to_string(), Arc::new(AtomicBool::new(false)), self.0.clone());
        {
            let mut a = shared.active.lock().unwrap_or_else(|e| e.into_inner());
            if a.len() >= QUEUE {
                op.fail("too many builds are waiting");
                return Err("too many builds are waiting".into());
            }
            a.insert(id.clone(), cancel.clone());
        }
        std::thread::Builder::new()
            .name("engine-worker".into())
            .spawn(move || {
                let mut busy = shared.busy.lock().unwrap_or_else(|e| e.into_inner());
                while *busy >= SLOTS && !cancel.load(Ordering::Relaxed) {
                    busy = shared.free.wait(busy).unwrap_or_else(|e| e.into_inner());
                }
                if cancel.load(Ordering::Relaxed) {
                    drop(busy);
                    op.cancel();
                } else {
                    *busy += 1;
                    drop(busy);
                    run(engine, model, op, &cancel);
                    *shared.busy.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
                    shared.free.notify_all();
                }
                shared.active.lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// Wait for a process, or end it when it is cancelled or late. `None` when it ended by
/// itself and well. The text is the end of what it wrote to stderr.
fn watch(mut child: Child, cancel: &AtomicBool, limit: Duration, tick: Duration) -> (Option<&'static str>, String) {
    let err = child.stderr.take();
    let tail = std::thread::spawn(move || {
        let (mut keep, mut buf) = (Vec::new(), [0u8; 4096]);
        if let Some(mut e) = err {
            while let Ok(n @ 1..) = e.read(&mut buf) {
                keep.extend_from_slice(&buf[..n]);
                let cut = keep.len().saturating_sub(4096);
                keep.drain(..cut);
            }
        }
        String::from_utf8_lossy(&keep).trim().to_string()
    });
    let start = Instant::now();
    let end = loop {
        match child.try_wait() {
            Ok(Some(s)) => break (!s.success()).then_some("failed"),
            Err(_) => break Some("failed"),
            Ok(None) => {}
        }
        let late = start.elapsed() > limit;
        if late || cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            break Some(if late { "late" } else { "cancelled" });
        }
        std::thread::sleep(tick);
    };
    (end, tail.join().unwrap_or_default())
}

pub(crate) fn command(engine: &Path) -> Command {
    let mut cmd = Command::new(engine);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console window
    }
    cmd
}

fn run(engine: PathBuf, model: PathBuf, op: Operation, cancel: &AtomicBool) {
    let store = op.store().clone();
    let mut cmd = command(&engine);
    cmd.args(["project", "worker"]).arg(&model).arg("--project").arg(store.root()).args(["--operation", op.id()]);
    let child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return op.fail(&format!("the engine could not start: {e}")),
    };
    // From here the worker owns the record; it takes it over while it is still fresh.
    let id = op.hand_over();
    let (end, tail) = watch(child, cancel, LIMIT, TICK);
    let (state, reason) = match end {
        Some("cancelled") => ("cancelled", "cancelled".into()),
        Some("late") => ("failed", "the build took more than 30 minutes".into()),
        _ if tail.is_empty() => ("failed", "the engine stopped unexpectedly".into()),
        _ => ("failed", tail),
    };
    // Does nothing when the worker recorded its own end.
    if let Err(e) = Operation::close_dead(&store, &id, state, &reason) {
        eprintln!("geomeshy service: {e}");
    }
    if let Ok(d) = store.scratch(&id) {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Short work the user waits for: one at a time for each key, and a new one ends the one
/// before it, whose answer nobody needs any more.
#[derive(Default)]
pub(crate) struct Trials(Mutex<HashMap<String, Arc<AtomicBool>>>);

impl Trials {
    /// Run `geomeshy project <args>` and give its folder to `read`. `None` when superseded.
    pub fn run<T>(&self, key: &str, engine: &Path, store: &Store, args: &[&str], read: impl FnOnce(&Path) -> Result<T, String>) -> Result<Option<T>, String> {
        let flag = Arc::new(AtomicBool::new(false));
        if let Some(old) = self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(key.into(), flag.clone()) {
            old.store(true, Ordering::Relaxed);
        }
        let out = store.scratch_once()?;
        let result = (|| {
            let mut cmd = command(engine);
            cmd.arg("project").args(args).arg("--project").arg(store.root()).arg("--out").arg(&out);
            let child = cmd.spawn().map_err(|e| format!("the engine could not start: {e}"))?;
            match watch(child, &flag, TRIAL_LIMIT, Duration::from_millis(5)) {
                (None, _) => read(&out).map(Some),
                (Some("cancelled"), _) => Ok(None),
                (Some("late"), _) => Err("this model takes too long for a live preview".into()),
                (_, tail) if tail.is_empty() => Err("the engine stopped unexpectedly".into()),
                (_, tail) => Err(tail.trim_start_matches("error: ").into()),
            }
        })();
        let _ = std::fs::remove_dir_all(&out);
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if all.get(key).is_some_and(|f| Arc::ptr_eq(f, &flag)) {
            all.remove(key);
        }
        result
    }

    pub fn stop(&self, key: &str) {
        if let Some(f) = self.0.lock().unwrap_or_else(|e| e.into_inner()).get(key) {
            f.store(true, Ordering::Relaxed);
        }
    }
}
