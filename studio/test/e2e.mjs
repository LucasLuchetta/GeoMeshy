// The whole product, with real processes: `geomeshy studio`, a browser, and an MCP client
// that behaves like Claude Code or Codex. Run after `npm run build` and `cargo build`:
//   node test/e2e.mjs <path to geomeshy> [folder for screenshots]
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import readline from "node:readline";

const { chromium } = createRequire(import.meta.url)("playwright");
const [engine, shots] = process.argv.slice(2).map((p) => path.resolve(p));
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gm-e2e-"));
const work = path.join(dir, "Armory");
fs.mkdirSync(work);
const env = { ...process.env, GEOMESHY_CONFIG_DIR: path.join(dir, "config") };
const examples = path.resolve(import.meta.dirname, "../../examples");
fs.copyFileSync(path.join(examples, "robot_arm/robot_detail.rhai"), path.join(work, "robot.rhai"));

const studio = spawn(engine, ["studio", work, "--no-open"], { env });
const url = await new Promise((ok, no) => {
  readline.createInterface({ input: studio.stdout }).on("line", (l) => l.includes("http://") && ok(l.match(/http:\S+/)[0]));
  studio.on("exit", (c) => no(new Error(`studio exited: ${c}`)));
});

function agent(name) {
  const p = spawn(engine, ["mcp", "--workspace", work, "--allow-build"], { env });
  const waiting = new Map();
  readline.createInterface({ input: p.stdout }).on("line", (l) => {
    const m = JSON.parse(l);
    waiting.get(m.id)?.(m.result);
  });
  let id = 0;
  const send = (method, params) => new Promise((ok) => (waiting.set(++id, ok), p.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n")));
  return { p, ready: send("initialize", { protocolVersion: "2025-06-18", clientInfo: { name, version: "1" } }), tool: (tool, args) => send("tools/call", { name: tool, arguments: args }) };
}

const browser = await chromium.launch();
const failures = [];
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, locale: "en-US" });
  page.setDefaultTimeout(8000);
  page.on("pageerror", (e) => failures.push(String(e)));
  page.on("console", (m) => m.type() === "error" && failures.push(m.text()));
  const outside = [];
  page.on("request", (r) => !/^(http:\/\/127\.0\.0\.1|blob:|data:)/.test(r.url()) && outside.push(r.url()));
  const shot = async (n) => shots && (fs.mkdirSync(shots, { recursive: true }), await page.screenshot({ path: path.join(shots, `${n}.png`) }));
  const step = async (name, f) => {
    const t = performance.now();
    await f();
    console.log(`ok  ${name} (${Math.round(performance.now() - t)} ms)`);
  };
  const text = (s) => page.getByText(s).first().waitFor();
  const parts = () => page.locator(".parts li").count();
  const triangles = () => page.evaluate(() => window.viewer.stats().triangles);

  await page.goto(url.replace("/#", "/?debug#"));
  await step("a plain folder is not changed before the user agrees", async () => {
    await text("Start tracking this folder?");
    assert(!fs.existsSync(path.join(work, ".geomeshy")));
    assert(!page.url().includes("token"));
    await page.getByRole("button", { name: "Start tracking" }).click();
    await text("robot.rhai");
  });
  await step("a build asks for permission, runs outside the Studio and appears", async () => {
    await page.locator(".assets .row", { hasText: "robot.rhai" }).hover();
    await page.getByRole("button", { name: "Build", exact: true }).click();
    await text("Allow builds in this project?");
    await page.getByRole("button", { name: "Allow and build" }).click();
    await page.locator(".right .note", { hasText: "GeoMeshy Studio" }).waitFor({ timeout: 30000 });
    assert((await parts()) > 3);
    await shot("built");
  });

  const claude = agent("claude-code");
  await claude.ready;
  const crate = (lid, extra = "") => `const TITLE = "Crate";
const EXPECT = #{ height: [0.5, 1.5] };
fn build() {
  box(1, 0.8, 1, 0x8a5a33).move(0, 0.4, 0).named("body")
  + box(1.1, ${lid}, 1.1, 0xc98f4e).move(0, 0.8 + ${lid} / 2, 0).named("lid")${extra}
}`;
  await step("a connected agent is visible", () => text("Agents connected: 1"));
  await step("an agent preview appears without files or versions", async () => {
    const r = await claude.tool("preview_model", { source: crate(0.1), size: 128 });
    assert.equal(r.isError, false, r.content[0].text);
    await text("This is a preview from claude-code");
    await page.waitForFunction(() => document.querySelectorAll(".parts li").length === 2);
  });
  await step("an agent build becomes a version", async () => {
    fs.writeFileSync(path.join(work, "crate.rhai"), crate(0.1));
    const r = await claude.tool("build_model", { model: "crate.rhai" });
    assert.equal(r.structuredContent.project.number, 1);
    await page.locator(".assets .row.on", { hasText: "Crate" }).waitFor();
    await text("No problems found");
  });
  await step("only the changed part is sent to the graphics driver", async () => {
    fs.writeFileSync(path.join(work, "crate.rhai"), crate(0.3));
    await claude.tool("build_model", { model: "crate.rhai" });
    await text("1 of 2 parts updated");
  });
  await step("clicking the model selects a part", async () => {
    await page.getByRole("button", { name: "Front", exact: true }).click();
    const b = await page.locator(".canvas canvas").boundingBox();
    await page.mouse.click(b.x + b.width / 2, b.y + b.height * 0.62);
    await page.locator(".right .title", { hasText: "body" }).waitFor();
    await shot("selected");
    await page.locator(".parts .row", { hasText: "lid" }).hover();
    await page.locator(".parts .row", { hasText: "lid" }).getByRole("button", { name: "Hide" }).click();
    await page.getByRole("button", { name: "Show all" }).click();
  });
  await step("an older version can be seen, and stays while the agent works", async () => {
    await page.locator(".right .row", { hasText: "v1" }).click();
    await page.locator(".right .row.on", { hasText: "v1" }).waitFor();
    fs.writeFileSync(path.join(work, "crate.rhai"), crate(0.3, ` + box(0.2, 0.2, 0.05).move(0, 0.7, 0.52).named("lock")`));
    await claude.tool("build_model", { model: "crate.rhai" });
    await page.locator(".right .row", { hasText: "v3" }).waitFor();
    assert.equal(await triangles(), 24);
    await page.getByRole("button", { name: "Follow", exact: true }).click();
    await page.waitForFunction(() => window.viewer.stats().triangles === 36);
  });
  await step("a failed build says why and keeps the model", async () => {
    fs.writeFileSync(path.join(work, "crate.rhai"), "fn build() { boxx(1, 1, 1) }");
    assert.equal((await claude.tool("build_model", { model: "crate.rhai" })).isError, true);
    await page.locator(".status .now").click();
    await page.locator(".activity li", { hasText: "failed" }).filter({ hasText: "boxx" }).waitFor();
    assert.equal(await triangles(), 36);
    await shot("activity");
    await page.locator(".activity").getByRole("button", { name: "Close" }).click();
  });
  await step("names and categories are saved", async () => {
    await page.getByLabel("Category").fill("Props");
    await page.getByLabel("Category").press("Enter");
    await page.locator(".assets h3", { hasText: "Props" }).waitFor();
  });
  await step("view modes, light theme and setup text", async () => {
    for (const b of ["Solid", "Wireframe", "Material"]) await page.getByRole("button", { name: b, exact: true }).click();
    await page.getByRole("button", { name: /^Edges/ }).click();
    await page.getByRole("combobox", { name: "Lighting" }).selectOption("game");
    await page.keyboard.press("o");
    await page.getByRole("button", { name: "Light or dark theme" }).click();
    await shot("light");
    await page.getByRole("button", { name: /^Agents connected/ }).click();
    await page.getByRole("button", { name: "OpenAI Codex" }).click();
    await text("[mcp_servers.geomeshy]");
    await shot("connect");
    await page.keyboard.press("Escape");
  });
  await step("CLI builds are followed too", async () => {
    fs.writeFileSync(path.join(work, "ball.geo"), 'model "Ball"\nsphere ball 0.5 24 16 #3366cc 0 0.5 0\n');
    await new Promise((ok) => spawn(engine, ["build", "ball.geo"], { cwd: work, env: { ...env, GEOMESHY_AGENT: "codex" } }).on("exit", ok));
    await page.locator(".right .note", { hasText: "codex" }).waitFor();
  });
  await step("storage: old versions and whole assets can be deleted, restored and freed", async () => {
    const dialog = page.getByRole("dialog", { name: "Memory and storage" });
    const row = (name) => dialog.locator("li", { hasText: name });
    const yes = (title, action) => page.getByRole("dialog", { name: title }).getByRole("button", { name: action, exact: true }).click();
    await page.locator(".assets .row", { hasText: "Crate" }).getByRole("button").first().click();
    await page.locator(".right .row", { hasText: "v1" }).click();
    await page.getByRole("button", { name: "Memory and storage" }).click();
    await row("Crate").getByText("Versions: 3").waitFor();
    await shot("storage");
    await row("Crate").getByRole("button", { name: /^Delete other versions/ }).click();
    await yes("Delete other versions", "Delete other versions");
    await row("Crate").getByText("Versions: 1").waitFor();
    await page.locator(".right .row.on", { hasText: "v3" }).waitFor();
    await row("Ball").getByRole("button", { name: "Delete", exact: true }).click();
    await yes("Delete this asset?", "Delete");
    await row("Ball").getByText("whole asset").waitFor();
    await page.waitForFunction(() => ![...document.querySelectorAll(".assets .row")].some((r) => r.textContent.includes("Ballv")));
    await row("Ball").getByRole("button", { name: "Restore" }).click();
    await page.locator(".assets .row", { hasText: "Ball" }).waitFor();
    await shot("trash");
    await dialog.getByRole("button", { name: "Empty trash" }).click();
    await yes("Empty the trash?", "Empty trash");
    await dialog.getByText(/ freed$/).waitFor();
    assert.equal(await dialog.getByRole("button", { name: "Restore" }).count(), 0);
    assert(fs.existsSync(path.join(work, "crate.rhai")) && fs.existsSync(path.join(work, "ball.geo")));
    await dialog.getByRole("button", { name: "Close" }).click();
    await page.locator(".assets .row", { hasText: "Crate" }).getByRole("button").first().click();
    await page.locator(".right .row.on", { hasText: "v3" }).waitFor();
    assert.equal(await page.locator(".right .row").count(), 1);
  });
  const knobby = (body = 1) => `const TITLE = "Lamp";
const TALL = vary("height", 1.0);
fn build() {
  box(${body}, 0.2, 1, 0x444a55).move(0, 0.1, 0).named("base")
  + box(0.2, global::TALL, 0.2, 0xe0a030).move(0, 0.2 + global::TALL / 2, 0).named("pole")
}`;
  const lamp = path.join(work, "lamp.rhai");
  const right = page.locator(".right");
  await step("a locked part holds against the agent", async () => {
    await page.getByRole("button", { name: /^Follow/ }).getAttribute("aria-pressed").then((on) => on === "false" && page.getByRole("button", { name: "Follow", exact: true }).click());
    fs.writeFileSync(lamp, knobby());
    await claude.tool("build_model", { model: "lamp.rhai" });
    const base = page.locator(".parts .row", { hasText: "base" });
    await base.hover();
    await base.getByRole("button", { name: /^Lock/ }).click();
    await base.getByRole("button", { name: "Unlock" }).waitFor();
    fs.writeFileSync(lamp, knobby(1.4));
    const r = await claude.tool("build_model", { model: "lamp.rhai", note: "Wider base" });
    assert.deepEqual(r.structuredContent.project.locked_parts_changed, ["base"]);
    await right.locator(".row", { hasText: "set aside" }).click();
    await right.getByText("Wider base").waitFor();
    await right.getByText("Changes locked parts: base").waitFor();
    await right.locator(".row", { hasText: "v1" }).click();
  });
  await step("alternatives are made from adjustable values", async () => {
    await right.getByRole("button", { name: "Alternatives…" }).click();
    const d = page.getByRole("dialog");
    await d.getByLabel("height", { exact: true }).check();
    await d.getByLabel("height: To").fill("2");
    await d.getByLabel("How many").fill("3");
    await shot("variants-dialog");
    await d.getByRole("button", { name: "Make alternatives" }).click();
    await page.waitForFunction(() => document.querySelectorAll(".gallery li img").length === 3, null, { timeout: 30000 });
    assert.equal(fs.readFileSync(lamp, "utf8"), knobby(1.4), "the model file is not touched");
    await page.locator(".gallery li .main").first().click();
    await right.getByText("It becomes current only if").waitFor();
    await shot("gallery");
    const [view, panel] = [await page.locator(".viewport").boundingBox(), await page.locator(".gallery").boundingBox()];
    assert(view.y + view.height <= panel.y + 1, "the panel does not cover the model");
    assert.equal(await page.locator(".gallery .warn").count(), 0);
  });
  await step("two versions are compared with one camera", async () => {
    await page.locator(".gallery li").first().getByRole("button", { name: "Compare" }).click();
    await right.locator("tr.differs", { hasText: "Height" }).waitFor();
    await right.getByText("Changed or moved:").waitFor();
    await page.waitForFunction(() => window.compared?.every((v) => v.stats().triangles === 24));
    const same = () => page.evaluate(() => {
      const [a, b] = window.compared.map((v) => v.camera.position.toArray().concat(v.controls.target.toArray()));
      return a.every((x, i) => Math.abs(x - b[i]) < 1e-6);
    });
    assert(await same());
    await shot("compare-side");
    const box = await page.locator(".compare .canvas").last().boundingBox();
    const before = await page.evaluate(() => window.compared[0].camera.position.x);
    await page.mouse.move(box.x + 100, box.y + 300);
    await page.mouse.down();
    await page.mouse.move(box.x + 220, box.y + 320, { steps: 4 });
    await page.mouse.up();
    assert.notEqual(await page.evaluate(() => window.compared[0].camera.position.x), before);
    assert(await same());
    await page.getByRole("button", { name: "Front", exact: true }).click();
    for (const m of ["Take turns", "Overlay", "Silhouettes"]) {
      await page.getByRole("button", { name: m }).click();
      await page.waitForTimeout(150);
      await shot(`compare-${m.split(" ")[0].toLowerCase()}`);
    }
    await page.keyboard.press("Escape");
    await page.locator(".parts .row", { hasText: "pole" }).waitFor();
  });
  await step("an older version can be duplicated and continued", async () => {
    await right.locator(".row", { hasText: "v1 current" }).click();
    await right.getByRole("button", { name: "Duplicate" }).click();
    await page.getByRole("dialog").getByLabel("Name").fill("Street lamp");
    await page.getByRole("dialog").getByRole("button", { name: "Duplicate" }).click();
    await page.locator(".assets .row.on", { hasText: "Street lamp" }).waitFor();
    await right.getByRole("button", { name: "Lamp v1" }).click();
    assert.equal(fs.readFileSync(path.join(work, "lamp_copy.rhai"), "utf8"), knobby());
    await right.locator(".row", { hasText: "set aside" }).click();
    await right.getByRole("button", { name: "Continue from here" }).click();
    await page.getByRole("dialog").getByRole("button", { name: "Continue from here" }).click();
    await right.locator(".row", { hasText: "current" }).filter({ hasText: "v2" }).waitFor();
    await shot("continued");
  });
  await step("an agent that leaves is noticed", async () => {
    claude.p.stdin.end();
    await page.getByRole("button", { name: "Connect agent" }).waitFor();
  });
  await step("reloading the page brings everything back", async () => {
    await page.reload();
    await page.locator(".assets .row", { hasText: "Crate" }).waitFor();
  });
  assert.deepEqual(outside, [], "no request leaves this computer");
  assert.deepEqual(failures, []);
  console.log("all passed");
} catch (e) {
  if (shots) await browser.contexts()[0]?.pages()[0]?.screenshot({ path: path.join(shots, "failure.png") });
  console.error(failures);
  throw e;
} finally {
  await browser.close();
  studio.kill();
  fs.rmSync(dir, { recursive: true, force: true });
}
