// The whole product, with real processes: `geomeshy studio`, a browser, and an MCP client
// that behaves like Claude Code or Codex. Run after `npm run build` and `cargo build`:
//   node test/e2e.mjs <path to geomeshy> [folder for screenshots]
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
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
const env = { ...process.env, GEOMESHY_CONFIG_DIR: path.join(dir, "config"), GEOMESHY_DEMO_DIR: path.join(dir, "home") };
const examples = path.resolve(import.meta.dirname, "../../examples");
fs.copyFileSync(path.join(examples, "robot_arm/robot_detail.rhai"), path.join(work, "robot.rhai"));
const nested = "props/a/b/c/d/e/f/g";
fs.mkdirSync(path.join(work, nested), { recursive: true });
fs.writeFileSync(path.join(work, nested, "deep.geo"), "box a 1 1 1 #ffffff 0 0 0");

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
  await step("models in subfolders are listed under their folders", async () => {
    const folder = page.locator(".folder > details", { has: page.locator("summary", { hasText: "props" }) }).first();
    await folder.locator(".row", { hasText: "deep.geo" }).waitFor();
    await shot("folders");
    await folder.locator("summary").first().click();
    await folder.locator(".row", { hasText: "deep.geo" }).waitFor({ state: "hidden" });
    await folder.locator("summary").first().click();
  });
  await step("models of other programs are shown", async () => {
    const at = path.join(work, "outside");
    fs.mkdirSync(path.join(at, "Textures"), { recursive: true });
    const put = (name, data) => fs.writeFileSync(path.join(at, name), data);
    const red = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg==", "base64");
    put("Textures/Red.png", red);
    // Two materials in one object, a texture found by its name alone and one that is lost.
    put("house.mtl", "newmtl wall\nKd 0.2 0.4 0.8\nmap_Kd C:\\work\\red.png\nnewmtl roof\nKd 1 0 0\nmap_Kd lost.tga\n");
    const square = "v 0 0 0\nv 1 0 0\nv 1 2 0\nv 0 2 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n";
    put("house.obj", `mtllib house.mtl\no house\n${square}usemtl wall\nf 1/1 2/2 3/3\nusemtl roof\nf 1/1 3/3 4/4\n`);
    // Printing programs put the height in Z.
    const tall = (h) => `solid x\nfacet normal 0 -1 0\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 0 ${h}\nendloop\nendfacet\nendsolid x\n`;
    put("bracket.stl", tall(3));
    // A shared array, no normals, and a bone two meters up.
    const bin = Buffer.alloc(48 + 12 + 48 + 64);
    [0, 0, 0, 1, 0, 0, 0, 1, 0].forEach((x, i) => bin.writeFloatLE(x, Math.floor(i / 3) * 16 + (i % 3) * 4));
    for (let i = 0; i < 3; i++) bin.writeFloatLE(1, 60 + i * 16);
    for (let i = 0; i < 4; i++) bin.writeFloatLE(1, 108 + i * 20);
    put("skin data.bin", bin);
    const view = (byteOffset, byteLength) => ({ buffer: 0, byteOffset, byteLength });
    put("rig.gltf", JSON.stringify({
      asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0, 1] }], buffers: [{ uri: "skin%20data.bin", byteLength: bin.length }],
      nodes: [{ name: "body", mesh: 0, skin: 0 }, { name: "bone", translation: [0, 2, 0] }], skins: [{ joints: [1], inverseBindMatrices: 3 }],
      meshes: [{ primitives: [{ attributes: { POSITION: 0, JOINTS_0: 1, WEIGHTS_0: 2 } }] }],
      bufferViews: [{ ...view(0, 48), byteStride: 16 }, view(48, 12), view(60, 48), view(108, 64)],
      accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }, { bufferView: 1, componentType: 5121, count: 3, type: "VEC4" },
        { bufferView: 2, componentType: 5126, count: 3, type: "VEC4" }, { bufferView: 3, componentType: 5126, count: 1, type: "MAT4" }],
    }));
    // Centimeters, Z up.
    put("car.fbx", `; FBX 7.4.0 project file
FBXHeaderExtension:  {
	FBXVersion: 7400
}
GlobalSettings:  {
	Version: 1000
	Properties70:  {
		P: "UpAxis", "int", "Integer", "",2
		P: "UnitScaleFactor", "double", "Number", "",1
	}
}
Objects:  {
	Geometry: 10, "Geometry::hood", "Mesh" {
		Vertices: *9 {
			a: 0,0,0,100,0,0,0,0,400
		}
		PolygonVertexIndex: *3 {
			a: 0,1,-3
		}
		GeometryVersion: 124
	}
	Model: 20, "Model::hood", "Mesh" {
		Version: 232
	}
	Material: 30, "Material::paint", "" {
		Version: 102
		ShadingModel: "phong"
		Properties70:  {
			P: "DiffuseColor", "Color", "", "A",0,0.5,0
		}
	}
}
Connections:  {
	C: "OO",20,0
	C: "OO",10,20
	C: "OO",30,20
}
`);
    fs.writeFileSync(path.join(at, "broken.glb"), "not a model");
    await page.evaluate(() => dispatchEvent(new Event("focus")));
    const show = async (name, height) => {
      await page.locator(".folder .row", { hasText: name }).click();
      await page.waitForFunction((h) => window.viewer.parts.size && Math.abs(window.viewer.extent.max.y - h) < 1e-3, height).catch(async (e) => {
        throw new Error(`${name}: ${JSON.stringify(await page.evaluate(() => [window.viewer.parts.size, window.viewer.extent]))} ${await page.locator(".viewport .problem").allInnerTexts()} ${e.message}`);
      });
    };
    const keys = () => page.evaluate(() => [...window.viewer.parts.keys()]);
    await show("house.obj", 2);
    assert.deepEqual(await keys(), ["house/wall", "house/roof"]);
    await text("cannot be shown: lost.tga");
    assert.equal(await page.evaluate(() => window.viewer.parts.get("house/wall")[0].userData.base.map.image.width), 1);
    await shot("outside");
    await show("bracket.stl", 3);
    await show("rig.gltf", 3);
    await show("car.fbx", 4);
    assert.deepEqual(await keys(), ["hood/paint"]);
    await text("A model from another program.");
    // Saved again by the other program.
    await show("bracket.stl", 3);
    put("bracket.stl", tall(5));
    await page.evaluate(() => dispatchEvent(new Event("focus")));
    await page.waitForFunction(() => Math.abs(window.viewer.extent.max.y - 5) < 1e-3);
    await page.locator(".folder .row", { hasText: "broken.glb" }).click();
    await page.locator(".viewport .problem").waitFor();
    assert.equal(await page.locator(".folder .row", { hasText: "car.fbx" }).getByRole("button", { name: "Build" }).count(), 0);
    fs.rmSync(at, { recursive: true });
    await page.evaluate(() => dispatchEvent(new Event("focus")));
    await page.locator(".folder", { hasText: "outside" }).waitFor({ state: "detached" });
    await page.getByRole("button", { name: "Follow", exact: true }).click();
  });
  await step("a build asks for permission, runs outside the Studio and appears", async () => {
    await page.locator(".assets .row", { hasText: "robot.rhai" }).hover();
    await page.locator(".assets .row", { hasText: "robot.rhai" }).getByRole("button", { name: "Build", exact: true }).click();
    await text("Allow builds in this project?");
    await page.getByRole("button", { name: "Allow and build" }).click();
    await page.locator(".right .note", { hasText: "GeoMeshy Studio" }).waitFor({ timeout: 30000 });
    assert((await parts()) > 3);
    await page.locator(".folder .row", { hasText: "deep.geo" }).waitFor();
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
  await step("something new is asked for before there is a model", async () => {
    const field = page.locator(".chat").getByLabel("Ask the agent");
    await field.fill("A wooden crate");
    await field.press("Enter");
    const q = (await claude.tool("next_request", { wait_seconds: 5 })).structuredContent;
    assert.deepEqual([q.text, q.model, q.rules.length], ["A wooden crate", undefined, 1]);
    await claude.tool("finish_request", { request: q.request, reply: "Next step." });
    await page.locator(".chat .answer", { hasText: "Next step." }).waitFor();
    await page.locator(".chat .latest").click();
  });
  await step("something new is asked for with only a picture", async () => {
    const bar = page.locator(".chat");
    const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==", "base64");
    const input = bar.locator("input[type=file]");
    await input.setInputFiles({ name: "chair.png", mimeType: "image/png", buffer: png });
    await bar.getByText("chair.png").waitFor();
    await shot("from-picture");
    await bar.getByRole("button", { name: "Remove the picture" }).click();
    assert(await bar.getByRole("button", { name: "Send", exact: true }).isDisabled(), "nothing to send");
    await input.setInputFiles({ name: "chair.png", mimeType: "image/png", buffer: png });
    await bar.getByText("chair.png").waitFor();
    await bar.getByRole("button", { name: "Send", exact: true }).click();
    const r = await claude.tool("next_request", { wait_seconds: 5 });
    const q = r.structuredContent;
    assert.deepEqual([q.text, q.model, q.reference, q.rules.length], ["Make a new model from this reference picture.", undefined, "references/reference.png", 2]);
    assert.equal(r.content[1].data, png.toString("base64"), "the agent sees the picture");
    assert(fs.readFileSync(path.join(work, q.reference)).equals(png));
    await claude.tool("finish_request", { request: q.request, reply: "Seen." });
    await bar.locator(".answer", { hasText: "Seen." }).waitFor();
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
    await page.locator(".right .fold", { hasText: "Part body" }).waitFor();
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
    await page.locator(".right summary", { hasText: "Details" }).click();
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
  const chat = page.locator(".chat");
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
  const post = path.join(work, "post.rhai");
  const postText = `const TITLE = "Post";
const TALL = 1.0;
const CLOTH = 0x316C71;
fn build() {
  box(1, 0.2, 1, 0x444a55).move(0, 0.1, 0).named("foot")
  + box(0.2, global::TALL, 0.2, 0x8a6a40).move(0, 0.2 + global::TALL / 2, 0).named("pole")
  + box(0.5, 0.3, 0.02, global::CLOTH).move(0.35, 0.6, 0).named("flag")
}`;
  const height = () => page.evaluate(() => window.viewer.extent.max.y);
  const until = (h) => page.waitForFunction((h) => Math.abs(window.viewer.extent.max.y - h) < 1e-3, h);
  await step("a value is tried live, then kept in the model file", async () => {
    fs.writeFileSync(post, postText);
    await claude.tool("build_model", { model: "post.rhai" });
    await page.locator(".assets .row", { hasText: /^Post/ }).click();
    await until(1.2);
    await page.locator(".parts .row", { hasText: "pole" }).click();
    await right.getByText("Values that do not change this part (1)").waitFor();
    const versions = await right.locator(".row", { hasText: /^v\d/ }).count();
    const field = right.locator("#value-TALL");
    await field.fill("2");
    await field.press("Enter");
    await until(2.2);
    await right.getByText("Changes pole.").waitFor();
    assert.equal(fs.readFileSync(post, "utf8"), postText, "trying writes nothing");
    assert.equal(await right.locator(".row", { hasText: /^v\d/ }).count(), versions);
    await shot("trial");
    await right.getByRole("button", { name: "Discard" }).click();
    await until(1.2);
    await right.getByLabel("TALL").first().fill("1.496");
    await until(1.696);
    await right.getByRole("button", { name: "Keep" }).click();
    await right.locator(".row", { hasText: "v2 current" }).waitFor();
    assert.equal(await height().then((h) => h.toFixed(3)), "1.696");
    assert.equal(fs.readFileSync(post, "utf8"), postText.replace("TALL = 1.0", "TALL = 1.496"));
    await right.getByText("TALL: 1 → 1.496").waitFor();
  });
  await step("a color is a value too, and a bad value says why", async () => {
    await page.locator(".parts .row", { hasText: "flag" }).click();
    await right.locator("#value-CLOTH").fill("#aa3322");
    await right.getByText("Changes flag.").waitFor();
    await right.getByRole("button", { name: "Discard" }).click();
    await right.getByText(/Values that do not change/).click();
    await right.locator("#value-TALL").fill("0");
    await right.locator("#value-TALL").press("Enter");
    await right.getByText(/does not work with these values|Changes/).waitFor();
    await right.getByRole("button", { name: "Discard" }).click();
  });
  await step("a library material is found, tried, kept and removed", async () => {
    await page.locator(".parts .row", { hasText: "foot" }).click();
    const library = right.locator(".materials");
    const before = fs.readFileSync(post, "utf8");
    await library.getByLabel(/^Search/).fill("tijolo vermelho");
    await library.getByRole("button", { name: "Red Brick", exact: true }).click();
    await page.waitForFunction(() => window.viewer.parts.get("foot")[0].userData.base.map);
    assert.equal(fs.readFileSync(post, "utf8"), before, "trying writes nothing");
    await right.getByText("Changes foot.").waitFor();
    await library.locator("#material-scale").fill("0.5");
    await library.locator("#material-scale").press("Enter");
    await page.waitForFunction(() => [...document.querySelectorAll(".used img")].every((i) => i.naturalWidth > 0));
    await page.waitForFunction(() => !document.querySelector(".adjust .busy"));
    await library.scrollIntoViewIfNeeded();
    await shot("materials");
    await right.getByRole("button", { name: "Keep" }).click();
    await right.locator(".row", { hasText: "v3 current" }).waitFor();
    assert.match(fs.readFileSync(post, "utf8"), /const TEXTURES = #\{\n    "foot": #\{ scale: 0\.5, material: "red-brick" \},\n\};\n$/);
    // The row of the new version can appear before its model is on screen.
    await page.waitForFunction(() => [...(window.viewer.parts.get("foot") ?? [])][0]?.userData.base.map?.name === "red-brick_base_color");
    // Every page of a large list can be reached, and pictures come only when seen.
    await library.getByLabel(/^Search/).fill("");
    await library.getByLabel("Finish").selectOption("");
    await page.waitForFunction(() => Number((document.querySelector(".materials h2 .note")?.textContent ?? "").replace(/\D/g, "")) > 1000);
    await page.waitForFunction(() => document.querySelectorAll(".swatches li").length === 48);
    assert((await library.locator(".swatches img.blank").count()) > 10);
    await library.locator(".swatches").evaluate((x) => x.scrollTo(0, x.scrollHeight));
    await page.waitForFunction(() => document.querySelectorAll(".swatches li").length === 96);
    await library.getByRole("button", { name: "Remove material" }).click();
    await page.waitForFunction(() => !window.viewer.parts.get("foot")[0].userData.base.map);
    await right.getByRole("button", { name: "Keep" }).click();
    await right.locator(".row", { hasText: "v4 current" }).waitFor();
    assert.equal(fs.readFileSync(post, "utf8").trim(), before.trim());
  });
  await step("an agent sees the library", async () => {
    const r = await claude.tool("search_materials", { query: "dragon scales", limit: 6 });
    assert(r.structuredContent.materials.some((m) => m.id === "red-dragon-scales") && r.content[1].type === "image");
  });
  await step("a material made by an agent is saved for every project", async () => {
    const r = await claude.tool("create_material", { name: "Couro de dragão", pattern: "brick", colors: ["2F4A2A", "3C5A33", "101810"], tags: "dragon hide" });
    assert.equal(r.isError, false, r.content[0].text);
    assert.equal(r.content[1].type, "image");
    const { material } = r.structuredContent;
    const before = fs.readFileSync(post, "utf8");
    fs.writeFileSync(post, `${before.trim()}\nconst TEXTURES = #{ foot: #{ material: ${JSON.stringify(material)} } };\n`);
    await claude.tool("build_model", { model: "post.rhai" });
    await right.locator(".row", { hasText: "v5 current" }).waitFor();
    const library = right.locator(".materials");
    await library.locator(".used .name", { hasText: "Couro de dragão" }).waitFor();
    await library.getByLabel("Kind").selectOption("Mine");
    await library.getByText("Nothing saved yet.").waitFor();
    await library.getByRole("button", { name: "Save to my library" }).click();
    await library.locator(".swatches button[aria-label='Couro de dragão'][aria-pressed=true]").waitFor();
    await library.getByRole("button", { name: "Remove from my library" }).waitFor();
    await library.locator(".used").scrollIntoViewIfNeeded();
    await page.waitForFunction(() => [...document.querySelectorAll(".used img")].every((i) => i.naturalWidth > 0));
    await library.locator(".swatches").scrollIntoViewIfNeeded();
    await page.waitForFunction(() => [...document.querySelectorAll(".swatches img")].every((i) => i.naturalWidth > 0));
    await shot("my-library");
    assert.equal(fs.readFileSync(path.join(dir, "config/materials.txt"), "utf8"), `${material}\n`);
    const found = await claude.tool("search_materials", { category: "Mine" });
    assert.deepEqual(found.structuredContent.materials.map((m) => m.id), [material]);
    // From the library to another part, and into the file.
    await page.locator(".parts .row", { hasText: "pole" }).click();
    await library.getByRole("button", { name: "Couro de dragão" }).click();
    await page.waitForFunction(() => window.viewer.parts.get("pole")[0].userData.base.map);
    await right.getByRole("button", { name: "Keep" }).click();
    await right.locator(".row", { hasText: "v6 current" }).waitFor();
    assert.equal(fs.readFileSync(post, "utf8").split(material).length, 3);
    fs.writeFileSync(post, before);
    await claude.tool("build_model", { model: "post.rhai" });
    await right.locator(".row", { hasText: "v7 current" }).waitFor();
    await library.getByLabel("Kind").selectOption("");
  });
  await step("a request reaches the agent with the part, the spot and a picture", async () => {
    const waiting = claude.tool("next_request", { wait_seconds: 20 });
    await page.getByRole("button", { name: "Front", exact: true }).click();
    await chat.getByRole("button", { name: "Point to a spot" }).click();
    const c = await page.locator(".canvas canvas").boundingBox();
    await page.mouse.click(c.x + c.width / 2, c.y + c.height / 2);
    await chat.getByRole("button", { name: "Remove the spot" }).waitFor();
    const words = chat.getByLabel("Ask the agent");
    await words.fill("Make it sturdier");
    await chat.getByText("claude-code is waiting for your requests").waitFor();
    await shot("request");
    await chat.getByRole("button", { name: "Send" }).click();
    const r = await waiting;
    const q = r.structuredContent;
    assert.deepEqual([q.text, q.model, q.parts, q.point.part], ["Make it sturdier", "post.rhai", ["pole"], "pole"]);
    assert(Math.abs(q.point.position[2] - 0.1) < 1e-3, "the front face of the pole");
    assert.equal(r.content[1].type, "image");
    if (shots) fs.writeFileSync(path.join(shots, "request-picture.png"), Buffer.from(r.content[1].data, "base64"));
    await chat.locator(".answer", { hasText: "claude-code is working on it" }).waitFor();
    fs.writeFileSync(post, fs.readFileSync(post, "utf8").replace("box(0.2, global::TALL, 0.2", "box(0.3, global::TALL, 0.3"));
    await claude.tool("build_model", { model: "post.rhai", note: "Sturdier pole" });
    await claude.tool("finish_request", { request: q.request, reply: "The pole is 30 cm wide now." });
    await chat.locator(".answer", { hasText: "The pole is 30 cm wide now." }).waitFor();
    await shot("request-done");
    await chat.getByRole("button", { name: "Compare before and after" }).click();
    await right.locator(".diff", { hasText: "pole" }).waitFor();
    await page.keyboard.press("Escape");
  });
  await step("the user chooses which agent gets a request", async () => {
    assert.equal(await chat.getByLabel("Send to").count(), 0, "one agent needs no choice");
    const codex = agent("codex");
    await codex.ready;
    await chat.getByLabel("Send to").selectOption("codex");
    const send = async (words) => {
      await chat.getByLabel("Ask the agent").fill(words);
      await chat.getByRole("button", { name: "Send", exact: true }).click();
      await chat.locator(".requests", { hasText: words }).waitFor();
    };
    await send("Only for codex");
    await chat.locator(".answer", { hasText: "Waiting for codex" }).waitFor();
    await shot("send-to");
    const next = async (a) => (await a.tool("next_request", {})).structuredContent;
    assert.equal((await next(claude)).request, null);
    const q = await next(codex);
    assert.equal(q.text, "Only for codex");
    await codex.tool("finish_request", { request: q.request, reply: "Codex did it." });
    await chat.locator(".answer", { hasText: "Codex did it." }).waitFor();
    codex.p.stdin.end();
    await chat.locator("select option", { hasText: "codex (not connected)" }).waitFor({ state: "attached" });
    await send("For whoever is here");
    assert.equal((await next(claude)).request, null);
    await chat.getByRole("button", { name: "Let any agent take it" }).click();
    await chat.locator(".answer", { hasText: "Waiting for an agent" }).waitFor();
    const free = await next(claude);
    assert.equal(free.text, "For whoever is here");
    await claude.tool("finish_request", { request: free.request, reply: "Claude did it." });
    await chat.getByLabel("Send to").selectOption("");
    await chat.getByLabel("Send to").waitFor({ state: "detached" });
  });
  await step("lists fold away and stay so", async () => {
    const versions = right.locator(".fold", { hasText: "Versions" });
    await versions.locator("summary").click();
    await versions.locator(".row").first().waitFor({ state: "hidden" });
    await page.locator(".assets summary", { hasText: "Assets" }).click();
    await page.locator(".assets .row", { hasText: "Crate" }).waitFor({ state: "hidden" });
    await page.waitForFunction(() => localStorage.getItem("geomeshy.fold.assets") === "0");
    await page.reload();
    await page.locator(".assets summary", { hasText: "Assets" }).waitFor();
    assert.equal(await page.locator(".assets .row", { hasText: "Crate" }).isVisible(), false);
    await page.locator(".assets summary", { hasText: "Assets" }).click();
    await page.locator(".assets .row", { hasText: /^Post/ }).click();
    await versions.locator("summary").click();
    await versions.locator(".row").first().waitFor();
    for (const width of [900, 480]) {
      await page.setViewportSize({ width, height: 900 });
      await chat.getByLabel("Ask the agent").scrollIntoViewIfNeeded();
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), `nothing sticks out at ${width}`);
      await shot(`narrow-${width}`);
    }
    await page.setViewportSize({ width: 1440, height: 900 });
  });
  await step("an agent that leaves is noticed", async () => {
    claude.p.stdin.end();
    await page.getByRole("button", { name: "Connect agent" }).waitFor();
  });
  await step("the quality report separates errors, warnings and what does not apply", async () => {
    await page.locator(".assets .row", { hasText: "post" }).first().click();
    await right.locator("summary", { hasText: "Checks" }).click();
    await right.getByRole("button", { name: "Quality report" }).click();
    const d = page.getByRole("dialog");
    for (const s of ["Errors", "Warnings", "Information"]) await d.getByRole("heading", { name: s }).waitFor();
    await d.getByText(/Not applicable:.*UVs.*Skeleton/).waitFor();
    await d.getByText("Triangles", { exact: true }).waitFor();
    await shot("quality");
    await d.getByRole("button", { name: "Export" }).click();
  });
  await step("an export never replaces a different file without asking", async () => {
    const d = page.getByRole("dialog");
    const file = path.join(work, "exports/post/godot/post.glb");
    await d.getByRole("button", { name: "Export", exact: true }).click();
    await d.getByText("Exported to exports/post/godot").waitFor();
    assert.equal(fs.readFileSync(file).subarray(0, 4).toString(), "glTF");
    await shot("exported");
    fs.writeFileSync(file, "mine");
    await d.getByRole("button", { name: "OBJ" }).click();
    await d.getByRole("button", { name: "Godot" }).click();
    await d.getByRole("button", { name: "Export", exact: true }).click();
    await d.getByText(/already exist/).waitFor();
    assert.equal(fs.readFileSync(file, "utf8"), "mine");
    await d.getByRole("button", { name: "Replace these files" }).click();
    await d.getByText("Exported to exports/post/godot").waitFor();
    assert.notEqual(fs.readFileSync(file, "utf8"), "mine");
    await page.keyboard.press("Escape");
  });
  await step("an agent is set up, tested and removed only on request", async () => {
    const file = path.join(work, ".mcp.json");
    const mine = { mcpServers: { other: { command: "x" } } };
    fs.writeFileSync(file, JSON.stringify(mine));
    await page.getByRole("button", { name: "Connect agent" }).click();
    const d = page.getByRole("dialog");
    await d.getByRole("button", { name: "Test now" }).click();
    await d.getByText(/answered in \d+ ms/).waitFor();
    assert.deepEqual(JSON.parse(fs.readFileSync(file, "utf8")), mine);
    await shot("connect");
    await d.getByRole("button", { name: "Write .mcp.json" }).click();
    await d.getByText(/the agent can build models/).waitFor();
    const now = JSON.parse(fs.readFileSync(file, "utf8"));
    assert.deepEqual(now.mcpServers.other, mine.mcpServers.other);
    // What was written really starts the server.
    const { command, args } = now.mcpServers.geomeshy;
    assert(execFileSync(command, args, { env, input: '{"jsonrpc":"2.0","id":1,"method":"tools/list"}\n', encoding: "utf8" }).includes("export_model"));
    await d.getByRole("button", { name: "Remove", exact: true }).click();
    await d.getByText(/does not have GeoMeshy yet/).waitFor();
    assert.deepEqual(JSON.parse(fs.readFileSync(file, "utf8")), mine);
    await page.keyboard.press("Escape");
  });
  await step("reloading the page brings everything back", async () => {
    await page.reload();
    await page.locator(".assets .row", { hasText: "Crate" }).waitFor();
  });
  await step("the demo project opens and builds from the first screen", async () => {
    await page.locator(".brand").click();
    await shot("welcome");
    await page.getByRole("button", { name: "Create the demo project" }).click();
    await page.locator(".assets .row", { hasText: "lantern" }).getByRole("button", { name: /Build/ }).click();
    await page.getByRole("dialog").getByRole("button").last().click();
    await page.locator(".parts .row", { hasText: "glass" }).waitFor({ timeout: 20000 });
    await shot("demo");
    assert(fs.existsSync(path.join(dir, "home/GeoMeshy Demo/lantern.rhai")));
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
