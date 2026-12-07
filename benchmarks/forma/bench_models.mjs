import { readFile } from "node:fs/promises";
import { performance } from "node:perf_hooks";

import { evalPipe, loadForma } from "forma-3d";

const script = await readFile("benchmarks/forma/robot_detail.forma", "utf8");
const engine = await loadForma();
const warmups = 3;
const samples = 9;
const times = [];
let last;

for (let i = 0; i < warmups + samples; i++) {
  const start = performance.now();
  last = await evalPipe(script, { strict: true });
  times.push(performance.now() - start);
  if (!last.ok) throw new Error(last.text);
}

const measured = times.slice(warmups).sort((a, b) => a - b);
const triangles = Object.values(last.parts).reduce((sum, part) => sum + part.tris, 0);
console.log("warmups\tsamples_ms\tmedian_ms\tparts\ttriangles");
console.log(`${warmups}\t${measured.map((ms) => ms.toFixed(3)).join(",")}\t${measured[4].toFixed(3)}\t${Object.keys(last.parts).length}\t${triangles}`);
