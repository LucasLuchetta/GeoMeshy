"""Local, persistent modeling runs. Only execute Python models you trust.

A run owns its plan and immutable revision artifacts. The accepted pointer
changes only after explicit review. Source snapshots do not include imports.
"""
from __future__ import annotations

import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import uuid

from .plan import validate_plan, check_plan
from .quality import compare_reports


def read(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def write(path, value):
    path = Path(path)
    fd, tmp = tempfile.mkstemp(dir=path.parent, prefix=".write-")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            json.dump(value, f, indent=2, allow_nan=False)
            f.write("\n")
        os.replace(tmp, path)
    finally:
        if os.path.exists(tmp):
            os.unlink(tmp)


class Run:
    def __init__(self, root):
        self.root = Path(root).resolve()

    @property
    def manifest(self):
        return self.root / "run.json"

    @contextmanager
    def lock(self):
        path = self.root / ".lock"
        try:
            fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
        except FileExistsError:
            raise ValueError("run locked; remove .lock only after verifying no writer is active")
        try:
            os.close(fd)
            yield
        finally:
            path.unlink(missing_ok=True)

    def init(self, plan):
        validate_plan(plan)
        self.root.mkdir(parents=True, exist_ok=False)
        write(self.root / "plan.json", plan)
        write(self.manifest, {"schema": 1, "accepted": None, "pending": None,
                              "finished": False, "history": []})
        return self.status()

    def status(self):
        return read(self.manifest)

    def revision(self, name):
        if not isinstance(name, str) or not name.startswith("rev-") or len(name) != 36 or any(c not in "0123456789abcdef" for c in name[4:]):
            raise ValueError("invalid revision ID")
        return self.root / name

    def metadata(self, name):
        return read(self.revision(name) / "revision.json")

    def report(self, name):
        meta = self.metadata(name)
        return read(self.revision(name) / (meta["model"] + ".json"))

    def candidate(self, model, changes=None, removals=()):
        model = Path(model).resolve(strict=True)
        if model.suffix != ".py" or not model.is_file():
            raise ValueError("expected a trusted Python model file")
        with self.lock():
            state = self.status()
            if state["finished"] or state["pending"]:
                raise ValueError("finished run or pending candidate; resolve it first")
            if state["accepted"] and not changes and not removals:
                raise ValueError("declare at least one changed or removed component")
            if state["accepted"] and changes is None:
                changes = []
            plan = read(self.root / "plan.json")
            name = "rev-" + uuid.uuid4().hex
            target = self.revision(name)
            target.mkdir()
            try:
                source = model.read_bytes()
                (target / "source.py.txt").write_bytes(source)
                # Fresh interpreter prevents cached imports from prior revisions.
                proc = subprocess.run([sys.executable, "-m", "meshcraft", "build",
                                       str(model), "--out", str(target)], capture_output=True,
                                      text=True, encoding="utf-8", errors="replace", timeout=900)
                (target / "build.log").write_text(proc.stdout + "\n" + proc.stderr, encoding="utf-8")
                if proc.returncode:
                    raise ValueError("build failed: " + proc.stderr[-4000:])
                if model.read_bytes() != source:
                    raise ValueError("source changed during build")
                report = read(target / (model.stem + ".json"))
                gate = check_plan(plan, report)
                diff = None
                if state["accepted"]:
                    diff = compare_reports(self.report(state["accepted"])["quality"],
                                           report["quality"], allow_changes=changes,
                                           allow_removals=removals)
                expectation_ok = all(c["ok"] for c in report.get("checks", {}).values())
                ok = gate["ok"] and (diff is None or diff["ok"]) and expectation_ok
                meta = {"id": name, "model": model.stem, "baseline": state["accepted"],
                        "source_sha256": hashlib.sha256(source).hexdigest(),
                        "scope": changes, "removals": list(removals), "plan": gate,
                        "comparison": diff, "expectations_ok": expectation_ok, "ok": ok}
                write(target / "revision.json", meta)
                state["pending"] = name
                state["history"].append({"id": name, "event": "candidate"})
                write(self.manifest, state)
                return meta
            except BaseException:
                shutil.rmtree(target, ignore_errors=True)
                raise

    def decide(self, accept, evidence):
        if not isinstance(evidence, str) or not evidence.strip():
            raise ValueError("provide visual review evidence or rejection reason")
        with self.lock():
            state = self.status()
            name = state["pending"]
            if not name:
                raise ValueError("no pending revision")
            if accept and not self.metadata(name)["ok"]:
                raise ValueError("candidate failed required checks")
            if accept:
                state["accepted"] = name
            state["pending"] = None
            state["history"].append({"id": name, "event": "accept" if accept else "reject",
                                     "evidence": evidence})
            write(self.manifest, state)
            return state

    def finish(self):
        with self.lock():
            state = self.status()
            if state["pending"] or not state["accepted"]:
                raise ValueError("accept a candidate and resolve pending edits first")
            gate = check_plan(read(self.root / "plan.json"),
                              self.report(state["accepted"]), complete=True)
            if not gate["ok"]:
                raise ValueError("incomplete plan: " + json.dumps(gate))
            state["finished"] = True
            write(self.manifest, state)
            return state


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("run", type=Path)
    sub = p.add_subparsers(dest="cmd", required=True)
    sub.add_parser("init").add_argument("plan", type=Path)
    c = sub.add_parser("candidate")
    c.add_argument("model", type=Path)
    c.add_argument("--change", action="append")
    c.add_argument("--remove", action="append", default=[])
    for cmd in ("accept", "reject"):
        sub.add_parser(cmd).add_argument("evidence")
    for cmd in ("status", "finish", "studio"):
        sub.add_parser(cmd)
    a = p.parse_args(argv)
    run = Run(a.run)
    try:
        if a.cmd == "init":
            result = run.init(read(a.plan))
        elif a.cmd == "candidate":
            result = run.candidate(a.model, a.change, a.remove)
        elif a.cmd in ("accept", "reject"):
            result = run.decide(a.cmd == "accept", a.evidence)
        elif a.cmd == "finish":
            result = run.finish()
        elif a.cmd == "studio":
            from .studio import generate
            result = {"studio": str(generate(run))}
        else:
            result = run.status()
    except (ValueError, OSError, KeyError, subprocess.SubprocessError) as exc:
        p.error(str(exc))
    print(json.dumps(result, indent=2))
    return 1 if a.cmd == "candidate" and not result["ok"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
