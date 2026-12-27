//! Builds started from the Studio, each in its own `geomeshy` process.

use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use geomeshy_project::Operation;

/// Builds at once. Rendering already uses every core.
const SLOTS: usize = 2;
/// Builds waiting or running.
const QUEUE: usize = 32;
const LIMIT: Duration = Duration::from_secs(30 * 60);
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

fn run(engine: PathBuf, model: PathBuf, op: Operation, cancel: &AtomicBool) {
    let store = op.store().clone();
    let mut cmd = Command::new(engine);
    cmd.args(["project", "worker"]).arg(&model).arg("--project").arg(store.root()).args(["--operation", op.id()]);
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console window
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return op.fail(&format!("the engine could not start: {e}")),
    };
    // From here the worker owns the record; it takes it over while it is still fresh.
    let id = op.hand_over();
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
    let (state, reason) = loop {
        match child.try_wait() {
            Ok(Some(_)) => break ("failed", None),
            Err(e) => break ("failed", Some(e.to_string())),
            Ok(None) => {}
        }
        let late = start.elapsed() > LIMIT;
        if late || cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            break if late { ("failed", Some("the build took more than 30 minutes".into())) } else { ("cancelled", Some("cancelled".into())) };
        }
        std::thread::sleep(TICK);
    };
    let tail = tail.join().unwrap_or_default();
    // Does nothing when the worker recorded its own end.
    let reason = reason.unwrap_or(if tail.is_empty() { "the engine stopped unexpectedly".into() } else { tail });
    if let Err(e) = Operation::close_dead(&store, &id, state, &reason) {
        eprintln!("geomeshy service: {e}");
    }
    if let Ok(d) = store.scratch(&id) {
        let _ = std::fs::remove_dir_all(d);
    }
}
