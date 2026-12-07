import { readFile, mkdir, writeFile } from "node:fs/promises";
import { performance } from "node:perf_hooks";
import { resolve } from "node:path";
import { evalPipe, exportMesh, renderPng } from "../../out/forma-main/node_modules/forma-3d/lib/index.mjs";

const sourcePath = "benchmarks/forma/crab.forma";
const source = await readFile(sourcePath, "utf8");
const warmups = 3;
const samples = 9;
const times = [];
let last;
for (let i = 0; i < warmups + samples; i++) {
  const start = performance.now();
  last = await evalPipe(source, { strict: true });
  times.push(performance.now() - start);
  if (!last.ok) throw new Error(last.text);
}

const measured = times.slice(warmups).sort((a, b) => a - b);
const partValues = Object.values(last.parts);
const triangles = partValues.reduce((sum, part) => sum + part.tris, 0);
const bboxMin = [0, 1, 2].map(i => Math.min(...partValues.map(part => part.bbox_min[i])));
const bboxMax = [0, 1, 2].map(i => Math.max(...partValues.map(part => part.bbox_max[i])));
const size = bboxMax.map((v, i) => (v - bboxMin[i]).toFixed(3));
const out = resolve("out/crab-forma-main");
await mkdir(out, { recursive: true });
const [glb, png] = await Promise.all([
  exportMesh(source, "glb", { strict: true, scene: true }),
  renderPng(source, 1024, { strict: true, scene: true, view: "back" }),
]);
await Promise.all([
  writeFile(resolve(out, "crab.glb"), glb),
  writeFile(resolve(out, "crab-front.png"), png),
]);

console.log("forma_version\twarmups\tsamples_ms\tmedian_ms\tparts\ttriangles\tbbox_size");
console.log(`0.4.6-main-wasm\t${warmups}\t${measured.map(ms => ms.toFixed(3)).join(",")}\t${measured[4].toFixed(3)}\t${partValues.length}\t${triangles}\t${size.join("x")}`);
console.log(`artifacts\t${resolve(out, "crab.glb")}\t${resolve(out, "crab-front.png")}`);
