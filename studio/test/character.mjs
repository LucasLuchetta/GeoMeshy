// The character tools with the real characters of the repository: body, colors, reference and picture.
//   node test/character.mjs <path to geomeshy> [folder for screenshots] [lesson,sweater,ember_mage]
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import readline from "node:readline";

const { chromium } = createRequire(import.meta.url)("playwright");
const [engine, shots] = process.argv.slice(2, 4).map((p) => path.resolve(p));
const wanted = (process.argv[4] ?? "lesson,sweater,ember_mage").split(",");
const repo = path.resolve(import.meta.dirname, "../..");
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gm-character-"));
const env = { ...process.env, GEOMESHY_CONFIG_DIR: path.join(dir, "config") };
const work = path.join(dir, "People");
// The same folders as in the repository: the lesson finds its picture two levels up.
const copy = (rel) => {
  fs.mkdirSync(path.dirname(path.join(work, rel)), { recursive: true });
  fs.copyFileSync(path.join(repo, rel), path.join(work, rel));
};
const CAST = {
  lesson: { files: ["examples/from_reference/lesson.rhai", "docs/img/lesson.jpg"], row: "Lesson: traveler", material: "cloth", views: 1 },
  sweater: { files: ["examples/sweater/sweater.rhai", "examples/sweater/reference.jpg"], row: "Sweater and jeans", material: "knit", views: 3 },
  ember_mage: { files: ["examples/ember_mage/ember_mage.rhai"], row: "Ember Mage", material: "leather", views: 0 },
};
for (const c of wanted) CAST[c].files.forEach(copy);
execFileSync(engine, ["project", "init", work], { env });
const built = performance.now();
await Promise.all(wanted.map((c) => new Promise((ok, no) => spawn(engine, ["build", CAST[c].files[0]], { cwd: work, env }).on("exit", (x) => (x ? no(new Error(`${c}: build ${x}`)) : ok())))));
console.log(`built in ${Math.round((performance.now() - built) / 1000)} s`);

const studio = spawn(engine, ["studio", work, "--no-open"], { env });
const url = await new Promise((ok) => readline.createInterface({ input: studio.stdout }).on("line", (l) => l.includes("http://") && ok(l.match(/http:\S+/)[0])));
const browser = await chromium.launch();
const failures = [];
/** Lines that differ, as pairs. */
const lines = (a, b) => {
  const [x, y] = [a.split("\n"), b.split("\n")];
  assert.equal(x.length, y.length);
  return x.flatMap((l, i) => (l === y[i] ? [] : [[l, y[i]]]));
};
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1, locale: "en-US" });
  page.setDefaultTimeout(10000);
  page.on("pageerror", (e) => failures.push(String(e)));
  page.on("console", (m) => m.type() === "error" && failures.push(m.text()));
  const shot = async (n) => shots && (fs.mkdirSync(shots, { recursive: true }), await page.screenshot({ path: path.join(shots, `${n}.png`) }));
  const step = async (name, f) => {
    const t = performance.now();
    await f();
    console.log(`ok  ${name} (${Math.round(performance.now() - t)} ms)`);
  };
  const right = page.locator(".right");
  const keys = () => page.evaluate(() => [...window.viewer.parts.keys()].sort().join());
  await page.goto(url.replace("/#", "/?debug#"));
  await page.locator(".assets .row").first().waitFor();

  let allowed = false;
  const allow = async () => {
    if (allowed) return;
    await page.getByRole("button", { name: "Allow and build" }).click();
    allowed = true;
  };
  for (const id of wanted) {
    const c = CAST[id];
    const file = path.join(work, c.files[0]);
    const text = fs.readFileSync(file, "utf8");
    let whole;
    await step(`${id}: opens`, async () => {
      await page.locator(".assets .row", { hasText: c.row }).getByRole("button").first().click();
      await right.locator(".fold h2", { hasText: "Body" }).waitFor();
      await page.waitForFunction(() => window.viewer.parts.size > 3);
      whole = await keys();
      await page.getByRole("button", { name: "Front", exact: true }).first().click();
    });
    if (c.views) {
      await step(`${id}: the reference lies over the model`, async () => {
        await page.getByRole("button", { name: "Reference", exact: true }).click();
        await page.waitForFunction(() => window.viewer.board.visible && window.viewer.board.children.length > 2);
        assert.equal(await page.locator(".reference button.text").count(), 1 + c.views + 1);
        await shot(`${id}-reference`);
        // From another side it would lie.
        await page.locator(".viewport .bar.bottom .group").nth(1).getByRole("button", { name: "Top" }).click();
        await page.waitForFunction(() => !window.viewer.board.visible);
        await page.locator(".reference button.text").nth(1).click();
        await page.waitForFunction(() => window.viewer.board.visible);
      });
    }
    const knob = `MATERIALS.${c.material}.color`;
    const color = page.locator(`[id="value-${knob}"]`);
    await step(`${id}: a color is seen at once`, async () => {
      await color.fill("#2f7fd6");
      await page.waitForFunction((m) => [...window.viewer.parts.values()].flat().some((p) => p.userData.base.name === m && p.userData.base.color.getHexString() === "2f7fd6"), c.material);
      assert.equal(await right.getByRole("button", { name: "Keep" }).isEnabled(), true);
      await shot(`${id}-color`);
    });
    await step(`${id}: the body follows the slider, the clothes follow the release`, async () => {
      const field = page.locator('[id="value-body.levels.knee"]');
      const height = Number(await field.inputValue());
      const slider = right.getByRole("slider", { name: "Knee", exact: true });
      await slider.scrollIntoViewIfNeeded();
      const b = await slider.boundingBox();
      await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
      await page.mouse.down();
      if (id === wanted[0]) {
        await page.mouse.move(b.x + b.width * 0.52, b.y + b.height / 2);
        await page.mouse.up();
        await allow();
        await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
        await page.mouse.down();
      }
      await page.mouse.move(b.x + b.width * 0.54, b.y + b.height / 2, { steps: 5 });
      await page.waitForFunction(() => [...window.viewer.parts.keys()].join() === "body,eyes,suit");
      await page.waitForTimeout(100);
      await shot(`${id}-body`);
      await page.mouse.up();
      await page.waitForFunction((w) => [...window.viewer.parts.keys()].sort().join() === w, whole, { timeout: 45000 });
      assert(Number(await field.inputValue()) > height);
      assert.equal(fs.readFileSync(file, "utf8"), text, "trying writes nothing");
      await right.getByRole("button", { name: "Discard" }).click();
    });
  }

  const id = wanted[0];
  const file = path.join(work, CAST[id].files[0]);
  await step(`${id}: only the changed numbers differ in the script`, async () => {
    const text = fs.readFileSync(file, "utf8");
    await page.locator(".assets .row", { hasText: CAST[id].row }).getByRole("button").first().click();
    await page.locator(`[id="value-MATERIALS.${CAST[id].material}.color"]`).fill("#2f7fd6");
    await right.locator("summary", { hasText: /^Trunk/ }).click();
    const width = right.locator("fieldset").first().locator("input[inputmode]").first();
    const now = Number(await width.inputValue());
    await width.fill(String(now + 0.01));
    await width.press("Enter");
    const keep = right.getByRole("button", { name: "Keep" });
    await page.waitForFunction((b) => !b.disabled, await keep.elementHandle(), { timeout: 45000 });
    await shot(`${id}-kept`);
    await keep.click();
    await right.locator(".row", { hasText: "v2" }).waitFor({ timeout: 60000 });
    const after = lines(text, fs.readFileSync(file, "utf8"));
    assert.equal(after.length, 2, JSON.stringify(after));
    assert(after[0][1].includes("0x2F7FD6") && after[1][1].includes(String(Number((now + 0.01).toFixed(5)))), JSON.stringify(after));
  });
  await step("a picture becomes the side view", async () => {
    const text = fs.readFileSync(file, "utf8");
    const views = await page.locator(".reference button.text").count();
    if (views === 1 && (await page.getByRole("button", { name: "Load reference…" }).count())) await page.getByRole("button", { name: "Load reference…" }).click();
    else {
      await page.getByRole("button", { name: "Reference", exact: true }).click();
      await page.getByRole("button", { name: "Adjust…" }).click();
    }
    const d = page.getByRole("dialog");
    await d.getByRole("button", { name: "Side" }).click();
    await d.locator("input[type=file]").setInputFiles({ name: "side.jpg", mimeType: "image/jpeg", buffer: fs.readFileSync(path.join(repo, "examples/sweater/reference.jpg")) });
    const picture = d.locator(".calibrate");
    await picture.waitFor();
    // The picture of before stays until the new one is read, and marks made on it are dropped.
    await d.getByTitle("side.jpg").waitFor();
    const b = await picture.boundingBox();
    // Top, floor and middle, one after the other without choosing again.
    for (const [x, y] of [[0.5, 0.1], [0.5, 0.95], [0.53, 0.5]]) await page.mouse.click(b.x + b.width * x, b.y + b.height * y);
    await d.getByRole("button", { name: /Area$/ }).click();
    await page.mouse.move(b.x + b.width * 0.42, b.y + b.height * 0.05);
    await page.mouse.down();
    await page.mouse.move(b.x + b.width * 0.62, b.y + b.height * 0.98, { steps: 4 });
    await page.mouse.up();
    await shot("calibrate");
    await d.getByRole("button", { name: "Save reference" }).click();
    await d.waitFor({ state: "detached" });
    await right.locator(".row", { hasText: "v3" }).waitFor({ timeout: 60000 });
    const now = fs.readFileSync(file, "utf8");
    assert(now.includes('view: "side"') && now.length > text.length);
    const [a, z] = [text.split("\n"), now.split("\n")];
    assert.equal(a.filter((l) => !z.includes(l)).length, text.includes("const REFERENCE") ? 1 : 0, "the rest stays as it was");
    await page.waitForFunction(() => document.querySelector(".reference"));
    if (!(await page.getByRole("button", { name: "Side", exact: true }).count())) await page.getByRole("button", { name: "Reference", exact: true }).click();
    await page.locator(".reference").getByRole("button", { name: "Side", exact: true }).click();
    await page.waitForFunction(() => window.viewer.board.visible);
    await shot("side");
  });
  await step("the view is saved as a picture", async () => {
    await page.getByRole("button", { name: "Save this view as a picture" }).click();
    const said = await page.getByText("Picture saved:").innerText();
    const png = fs.readFileSync(path.join(work, said.split(": ")[1]));
    assert.equal(Math.max(png.readUInt32BE(16), png.readUInt32BE(20)), 2048);
  });
  assert.deepEqual(failures, []);
  console.log("all good");
} catch (e) {
  if (shots) await browser.contexts()[0]?.pages()[0]?.screenshot({ path: path.join(shots, "failed.png") });
  console.error(failures);
  throw e;
} finally {
  await browser.close();
  studio.kill();
  fs.rmSync(dir, { recursive: true, force: true });
}
