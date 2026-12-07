import { execFileSync, spawnSync } from "node:child_process";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const root = process.cwd();
const snapshot = resolve(root, "out/python-main");
const archive = resolve(root, "out/python-main.tar");
const python = process.argv[2] ?? "python";
await mkdir(snapshot, { recursive: true });
execFileSync("git", ["archive", "--format=tar", `--output=${archive}`, "main", "meshcraft", "examples/crab", "pyproject.toml"], { cwd: root });
execFileSync("tar", ["-xf", archive, "-C", snapshot], { cwd: root });

const harness = String.raw`
import statistics
import sys
import time
from pathlib import Path

legacy = Path("out/python-main").resolve()
sys.path.insert(0, str(legacy))
from meshcraft.__main__ import load

path = legacy / "examples/crab/iter_04_glow.py"
names = ["iter_01_blockout", "iter_02_form", "iter_03_claws", "iter_04_glow"]
warmups, samples = 3, 9
times = []
mesh = None
for _ in range(warmups + samples):
    for name in names:
        sys.modules.pop(name, None)
    start = time.perf_counter()
    model = load(path)
    mesh = model.build()
    times.append((time.perf_counter() - start) * 1000.0)
measured = sorted(times[warmups:])
size = mesh.v.max(axis=0) - mesh.v.min(axis=0)
print("python_version\twarmups\tsamples_ms\tmedian_ms\tparts\ttriangles\tsize_xyz")
print(f"{sys.version.split()[0]}\t{warmups}\t{','.join(f'{t:.3f}' for t in measured)}\t{statistics.median(measured):.3f}\t{len({g[0] for g in mesh._grp()})}\t{len(mesh.f)}\t{'x'.join(f'{x:.3f}' for x in size)}")
`;
const temporaryHarness = resolve(snapshot, "bench.py");
await writeFile(temporaryHarness, harness, "utf8");
const result = spawnSync(python, [temporaryHarness], {
  cwd: root,
  encoding: "utf8",
  env: { ...process.env, PYTHONPATH: snapshot },
});
if (result.stdout) process.stdout.write(result.stdout);
if (result.stderr) process.stderr.write(result.stderr);
if (result.error) throw result.error;
if (result.status !== 0) process.exitCode = result.status ?? 1;
