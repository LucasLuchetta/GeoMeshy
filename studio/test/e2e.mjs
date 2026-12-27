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
    await row("Crate").getByRole("button", { name: /^Delete old versions/ }).click();
    await yes("Delete old versions", "Delete old versions");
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
