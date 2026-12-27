// Reproducible measurements of the Studio on real models. Takes under a minute.
//   node test/bench.mjs <path to a release geomeshy>
import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const engine = path.resolve(process.argv[2]);
const examples = path.resolve(import.meta.dirname, "../../examples");
const work = fs.mkdtempSync(path.join(os.tmpdir(), "gm-bench-"));
const env = { ...process.env, GEOMESHY_CONFIG_DIR: path.join(work, ".cfg") };
const models = ["robot_arm/robot_detail.rhai", "paladin/iter_02_paladin.rhai", "diorama/iter_02_seasons.rhai", "castle/castle.rhai"];
const run = (...a) => execFileSync(engine, a, { cwd: work, env, stdio: ["ignore", "pipe", "ignore"] });
const time = (f) => {
  const t = performance.now();
  f();
  return performance.now() - t;
};
const median = (v) => v.sort((a, b) => a - b)[v.length >> 1];
const rss = (pid) => Number(fs.readFileSync(`/proc/${pid}/status`, "utf8").match(/VmRSS:\s+(\d+)/)[1]) / 1024;
const cpu = (pid) => fs.readFileSync(`/proc/${pid}/stat`, "utf8").split(") ")[1].split(" ").slice(11, 13).reduce((a, b) => a + Number(b), 0) * 10;

for (const m of models) {
  for (const f of fs.readdirSync(path.dirname(path.join(examples, m)))) {
    if (f.endsWith(".rhai")) fs.copyFileSync(path.join(examples, path.dirname(m), f), path.join(work, f));
  }
}
const names = models.map((m) => path.basename(m));
const small = names[0];
const plain = median([1, 2, 3, 4, 5].map(() => time(() => run("build", small))));
run("project", "init", ".");
const tracked = median([1, 2, 3, 4, 5].map(() => time(() => run("build", small))));
run("build", ...names.slice(1));

let t = performance.now();
const studio = spawn(engine, ["studio", work, "--no-open"], { env });
const url = await new Promise((ok) => studio.stdout.on("data", (d) => String(d).includes("http") && ok(String(d).match(/http:\S+/)[0])));
const result = { cpu: os.cpus()[0].model, cores: os.cpus().length, "service start ms": performance.now() - t, "build ms": plain, "tracked build ms": tracked };
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
t = performance.now();
await page.goto(url.replace("/#", "/?debug#"));
await page.waitForFunction(() => window.viewer?.parts.size > 0);
result["window to first model ms"] = performance.now() - t;
result["service MB"] = rss(studio.pid);
// Pictures of the material library that are in view are made once for each window.
const made = cpu(studio.pid);
await page.waitForTimeout(3500);
result["material pictures"] = await page.locator(".swatches img:not(.blank)").count();
result["their cpu ms"] = cpu(studio.pid) - made;
const before = cpu(studio.pid);
await page.waitForTimeout(5000);
result["service idle cpu %"] = (cpu(studio.pid) - before) / 50;
console.log(result);

const state = JSON.parse(run("project", "status", "."));
const rows = [];
for (const name of names) {
  const sha = state.assets.find((a) => a.model === name).version.files.glb;
  const file = path.join(work, ".geomeshy/objects", sha.slice(0, 2), sha);
  const data = fs.readFileSync(file).toString("base64");
  rows.push(
    await page.evaluate(
      async ([name, data]) => {
        const buffer = () => Uint8Array.from(atob(data), (c) => c.charCodeAt(0)).buffer;
        const v = window.viewer;
        const first = await v.load(buffer(), false);
        const again = await v.load(buffer(), true);
        const s = v.stats();
        const mb = (n) => Math.round(n / 104857.6) / 10;
        return { model: name, "GLB MB": mb(buffer().byteLength), triangles: s.triangles, parts: first.parts.length, "first load ms": Math.round(first.milliseconds), "same again ms": Math.round(again.milliseconds), "parts resent": again.updated, "frame ms": Math.round(v.measure(5)), "geometry MB": mb(s.geometryBytes), software: s.software };
      },
      [name, data],
    ),
  );
}
console.table(rows);
await browser.close();
studio.kill();
fs.rmSync(work, { recursive: true, force: true });
