// Exports real models with every profile through the MCP server and checks the files with
// programs that are not GeoMeshy: the Khronos glTF validator and, when GODOT names a Godot 4
// program, a headless import. Run after `cargo build`:
//   node test/exports.mjs <path to geomeshy>
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import readline from "node:readline";
import validator from "gltf-validator";

const engine = path.resolve(process.argv[2]);
const examples = path.resolve(import.meta.dirname, "../../examples");
const dir = fs.mkdtempSync(path.join(os.tmpdir(), "gm-exports-"));
const MODELS = ["robot_arm/robot.rhai", "warrior/warrior.rhai", "game_assets/baked_shield.rhai", "game_assets/supply_airship.rhai", "materials/cottage.rhai"];
const PROFILES = ["glb", "gltf", "obj", "stl", "godot", "unity", "unreal"];

const p = spawn(engine, ["mcp", "--workspace", dir, "--allow-build"]);
const waiting = new Map();
readline.createInterface({ input: p.stdout }).on("line", (l) => {
  const m = JSON.parse(l);
  waiting.get(m.id)?.(m.result);
});
let id = 0;
const call = async (name, args) => {
  const r = await new Promise((ok) => (waiting.set(++id, ok), p.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method: "tools/call", params: { name, arguments: args } }) + "\n")));
  assert(!r.isError, JSON.stringify(r.content));
  return r.structuredContent;
};

try {
  await call("init_project", {});
  const made = [];
  for (const m of MODELS) {
    const file = path.basename(m);
    fs.copyFileSync(path.join(examples, m), path.join(dir, file));
    await call("build_model", { model: file });
    const q = await call("quality_report", { model: file });
    console.log(file, q.state, q.checks.filter((c) => c.items.length).map((c) => `${c.id}: ${c.items.map((i) => i.code).join(" ")}`).join("; "));
    for (const profile of PROFILES) {
      const r = await call("export_model", { model: file, profile });
      assert.equal(r.state, "exported", JSON.stringify(r));
      made.push(...r.files.map((f) => f.file));
    }
    assert.equal((await call("export_model", { model: file, profile: "glb" })).state, "exported", "the same bytes are not a conflict");
  }
  fs.writeFileSync(path.join(dir, "exports/robot/glb/robot.glb"), "mine");
  assert.equal((await call("export_model", { model: "robot.rhai", profile: "glb" })).state, "conflict");
  assert.equal(fs.readFileSync(path.join(dir, "exports/robot/glb/robot.glb"), "utf8"), "mine");
  assert.equal((await call("export_model", { model: "robot.rhai", profile: "glb", overwrite: true })).state, "exported");

  let checked = 0;
  for (const f of made.filter((f) => /\.gl(b|tf)$/.test(f))) {
    const full = path.join(dir, f);
    const r = await validator.validateBytes(new Uint8Array(fs.readFileSync(full)), {
      uri: path.basename(f),
      externalResourceFunction: async (u) => new Uint8Array(fs.readFileSync(path.join(path.dirname(full), decodeURIComponent(u)))),
    });
    assert.equal(r.issues.numErrors, 0, `${f}: ${JSON.stringify(r.issues.messages.slice(0, 3))}`);
    checked++;
  }
  console.log(`Khronos validator: ${checked} files, no errors`);

  if (process.env.GODOT) {
    const game = path.join(dir, "game");
    fs.mkdirSync(game);
    fs.writeFileSync(path.join(game, "project.godot"), 'config_version=5\n[application]\nconfig/name="t"\n');
    const names = MODELS.map((m) => path.basename(m, ".rhai"));
    for (const n of names) fs.copyFileSync(path.join(dir, `exports/${n}/godot/${n}.glb`), path.join(game, `${n}.glb`));
    fs.writeFileSync(
      path.join(game, "look.gd"),
      `extends SceneTree
func walk(n, out):
	if n is MeshInstance3D:
		out.meshes += 1
		for i in n.mesh.get_surface_count():
			out.triangles += n.mesh.surface_get_array_index_len(i) / 3
			var m = n.mesh.surface_get_material(i)
			out.colors = out.colors or (m is BaseMaterial3D and m.vertex_color_use_as_albedo)
	if n is CollisionShape3D: out.colliders += 1
	if n is AnimationPlayer: out.clips += n.get_animation_list().size()
	for c in n.get_children(): walk(c, out)
func _init():
	for f in ${JSON.stringify(names)}:
		var out = {"name": f, "meshes": 0, "triangles": 0, "colliders": 0, "clips": 0, "colors": false}
		walk(load("res://" + f + ".glb").instantiate(), out)
		print("RESULT ", JSON.stringify(out))
	quit()
`,
    );
    const godot = (...a) => execFileSync(process.env.GODOT, ["--headless", "--path", game, ...a], { encoding: "utf8", timeout: 120000, stdio: ["ignore", "pipe", "pipe"] });
    godot("--import");
    const seen = godot("--script", "look.gd").split("\n").filter((l) => l.startsWith("RESULT ")).map((l) => JSON.parse(l.slice(7)));
    assert.equal(seen.length, names.length);
    for (const s of seen) {
      const q = await call("quality_report", { model: `${s.name}.rhai` });
      console.log("Godot:", JSON.stringify(s));
      assert.equal(s.triangles, q.facts.triangles, s.name);
      assert.equal(s.colliders > 0, q.facts.collision_triangles > 0, s.name);
      assert.equal(s.clips, q.facts.clips.length, s.name);
    }
  }
  console.log("all passed");
} finally {
  p.stdin.end();
  fs.rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
}
