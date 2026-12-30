import { describe, expect, it } from "vitest";
import type { Rpc } from "../src/api";
import { angles, boards, place, reach, sections, toward } from "../src/character";
import { difference, hex, limits, lookup, partKey, touches, sameGeometry, type Arrays } from "../src/parts";
import { latest, result, sameSubject } from "../src/shown";
import { follow } from "../src/sync";
import { split } from "../src/foreign";
import { tree } from "../src/tree";
import type { Knob, Operation, ProjectState } from "../src/types";

const op = (id: string, o: Partial<Operation>): Operation =>
  ({ id, type: "build", state: "completed", stage: null, agent: { name: "a", via: "mcp", session: null }, asset: null, model: null, result_version: null, preview: null, started: "", ended: null, error: null, ...o });
const asset = (id: string, version: string, glb: string, modified = "1") =>
  ({ id, name: id, category: "", model: `${id}.rhai`, created: "", modified, current: version, versions: 1, version: { id: version, asset: id, files: { glb } } }) as unknown as ProjectState["assets"][0];
const state = (assets: ProjectState["assets"], operations: Operation[]) =>
  ({ protocol: 1, cursor: "1:0", root: "/x", project: { id: "p", name: "p" }, assets, operations, agents: [], permissions: { build: false }, cancellable: [] }) as ProjectState;

describe("what the viewport shows", () => {
  it("prefers the newest geometry", () => {
    expect(latest(state([], []))).toBeNull();
    expect(latest(state([asset("a", "v1", "g1", "1"), asset("b", "v2", "g2", "2")], []))).toMatchObject({ kind: "version", asset: "b" });
    const s = state([asset("a", "v1", "g1")], [op("1", { asset: "a", result_version: "v1", preview: "g1" }), op("2", { state: "running", asset: "a", preview: "g2" })]);
    expect(latest(s)).toMatchObject({ kind: "preview", operation: "2", glb: "g2" });
  });
  it("keeps the last good model while nothing new has geometry", () => {
    const s = state([asset("a", "v1", "g1")], [op("1", { asset: "a", result_version: "v1", preview: "g1" }), op("2", { state: "failed", asset: "a" }), op("3", { state: "running", asset: "a" })]);
    expect(latest(s)).toMatchObject({ kind: "version", version: "v1" });
  });
  it("does not jump to alternatives or versions that are not current", () => {
    const s = state([asset("a", "v1", "g1")], [op("1", { asset: "a", result_version: "v1", preview: "g1" }), op("2", { asset: "a", result_version: "v2", preview: "g2" }), op("3", { type: "variant", state: "running", asset: "a", preview: "g3" })]);
    expect(latest(s)).toMatchObject({ kind: "version", version: "v1" });
    expect(result(s, s.operations[1]!)).toMatchObject({ kind: "version", version: "v2", glb: "g2" });
  });
  it("does not bring deleted assets back", () => {
    const s = state([], [op("1", { asset: "a", result_version: "v1", preview: "g1" }), op("2", { asset: "a", preview: "g2" })]);
    expect(latest(s)).toBeNull();
  });
  it("keeps the camera only for the same model", () => {
    const v = { kind: "version", asset: "a", version: "1", glb: "x" } as const;
    expect(sameSubject(v, { kind: "preview", operation: "o", asset: "a", glb: "y" })).toBe(true);
    expect(sameSubject(v, { kind: "version", asset: "b", version: "2", glb: "y" })).toBe(false);
    expect(sameSubject(v, { kind: "preview", operation: "o", asset: null, glb: "y" })).toBe(false);
    expect(sameSubject(null, v)).toBe(false);
  });
});

describe("comparison", () => {
  it("lists the parts that differ", () => {
    const r = (c: object) => ({ quality: { components: c } }) as never;
    expect(difference(r({ a: { fingerprint: "1" }, b: { fingerprint: "2" }, c: {} }), r({ a: { fingerprint: "1" }, b: { fingerprint: "3" }, d: {} }))).toEqual({ removed: ["c"], added: ["d"], changed: ["b"] });
    expect(difference(null, null)).toEqual({ removed: [], added: [], changed: [] });
  });
});

describe("values", () => {
  it("belong to the parts they change", () => {
    expect(touches(["a/a", "b/x"], "a") && touches(["a/a", "b/x"], "b/x")).toBe(true);
    expect(touches(["a/a", "b/x"], "b")).toBe(false);
  });
  it("get sliders that contain them", () => {
    for (const value of [0, 1, 4, -3, 0.02, -0.5, 1e4]) for (const whole of [true, false]) {
      if (whole && !Number.isInteger(value)) continue;
      const [lo, hi] = limits({ value, whole });
      expect(lo <= value && value < hi).toBe(true);
    }
    expect(hex(0xff)).toBe("#0000ff");
  });
});

describe("parts", () => {
  it("names parts like the engine reports", () => {
    expect(partKey("arm", "")).toBe("arm");
    expect(partKey("arm", "arm")).toBe("arm");
    expect(partKey("crate", "wood")).toBe("crate/wood");
    expect(lookup({ "wood/wood": 1 }, "wood")).toBe(1);
  });
  it("compares geometry by content", () => {
    const g = (x: number, index: number[] | null = [0, 1, 2]): Arrays => ({ attributes: { position: { array: new Float32Array([0, x, 2]), itemSize: 3 } }, index: index && { array: new Uint16Array(index) } });
    expect(sameGeometry(g(1), g(1))).toBe(true);
    expect(sameGeometry(g(1), g(2))).toBe(false);
    expect(sameGeometry(g(1), g(1, null))).toBe(false);
    expect(sameGeometry(g(1), g(1, [0, 2, 1]))).toBe(false);
  });
});

describe("connection", () => {
  const pace = { settle: 0, retry: 1, longest: 2, wait: 1 };
  it("recovers after the service disappears and after a reset", async () => {
    const calls: string[] = [];
    let step = 0;
    const online: boolean[] = [];
    let states = 0;
    await new Promise<void>((done) => {
      const rpc = (async (method: string, params: { cursor?: string }) => {
        calls.push(method);
        step++;
        if (method === "project.state") {
          if (step === 3) throw Object.assign(new Error("gone"), { code: "not_found" });
          return state([], []);
        }
        if (method === "project.open") return {};
        if (step === 2) return { events: [{ type: "x" }], cursor: "1:9", reset: false };
        if (step < 8) return { events: [], cursor: "2:0", reset: true };
        expect(params.cursor).toBe("1:0");
        stop();
        done();
        return { events: [], cursor: "2:0", reset: false };
      }) as unknown as Rpc;
      const stop = follow(rpc, "p", "/x", { state: () => states++, events: () => {}, online: (o) => online.push(o) }, pace);
    });
    expect(online.slice(0, 3)).toEqual([true, false, true]);
    expect(calls).toContain("project.open");
    expect(states).toBeGreaterThan(2);
  });
});

describe("folders of model files", () => {
  it("keeps every level, also those without files of their own", () => {
    const m = (path: string) => ({ path, built: null });
    const root = tree([m("top.geo"), m("a10/x.geo"), m("a2/b/c/y.geo"), m("a2/z.geo")]);
    expect(root.files.map((f) => f.path)).toEqual(["top.geo"]);
    expect(root.folders.map((f) => f.name)).toEqual(["a2", "a10"]);
    const a = root.folders[0]!;
    expect(a.files.map((f) => f.path)).toEqual(["a2/z.geo"]);
    expect(a.folders[0]).toMatchObject({ path: "a2/b", files: [], folders: [{ path: "a2/b/c", files: [m("a2/b/c/y.geo")] }] });
  });
});

describe("models of other programs", () => {
  it("separates the corners of each material", () => {
    const groups = [{ start: 0, count: 3, materialIndex: 1 }, { start: 3, count: 3, materialIndex: 0 }, { start: 6, count: 99, materialIndex: 1 }];
    expect([...split([5, 4, 3, 2, 1, 0, 7, 8, 9], 9, groups)]).toEqual([[1, [5, 4, 3, 7, 8, 9]], [0, [2, 1, 0]]]);
    expect([...split(null, 3, [{ start: 0, count: 3 }])]).toEqual([[0, [0, 1, 2]]]);
  });
});

describe("character", () => {
  const knob = (name: string, value: number, group: "body" | "color" = "body", editable = true) => ({ name, value, whole: false, editable, color: group === "color", group }) as Knob;
  it("turns views the way renders do", () => {
    expect(angles("side")).toEqual([90, 0]);
    expect(angles("25,-4")).toEqual([25, -4]);
    for (const bad of ["left", "25", "a,b", ","]) expect(angles(bad)).toBeNull();
    // The side is seen from +X, and a negative pitch looks from above.
    expect(toward([90, 0]).map((x) => Math.round(x * 1000) / 1000 + 0)).toEqual([1, 0, 0]);
    expect(toward([0, -30])[1]).toBeCloseTo(0.5);
  });
  it("puts the picture at the scale of the model", () => {
    const r = { image: "a.png", height: 1.65, views: [
      { view: "front", center: 258, floor: 716, top: 70, box: [140, 58, 385, 728] },
      { view: "back", image: "b.png", center: 100, floor: 400, top: 100, height: 3 },
      { view: "side", center: null, floor: 716, top: 70 },
      { view: "front", center: 1, floor: 5, top: 9 },
    ] };
    const list = boards(r);
    expect(list.map((b) => [b.view, b.image, b.height])).toEqual([["front", "a.png", 1.65], ["back", "b.png", 3]]);
    const at = place(list[0]!, 1000, 800);
    const k = 1.65 / 646;
    expect(at.left).toBeCloseTo(-118 * k);
    expect(at.bottom).toBeCloseTo(-12 * k);
    expect(at.top - 12 * k).toBeCloseTo(1.65);
    expect(at.crop).toEqual([0.14, 1 - 728 / 800, 0.245, 670 / 800]);
    expect(place(list[1]!, 200, 500)).toMatchObject({ left: -1, right: 1, bottom: -1, top: 4 });
    expect(boards(null)).toEqual([]);
  });
  it("sorts body measures into levels and rows", () => {
    const m = ["body.height", "body.bust", "body.levels.knee", "body.trunk.0.height", "body.trunk.0.width", "body.trunk.1.height", "body.trunk.1.width", "body.trunk.1.out", "body.leg.0.height"].map((n) => knob(n, 1));
    const s = sections([knob("MATERIALS.a.color", 1, "color"), ...m]);
    expect([s.whole.length, s.levels.length, s.trunk.map((r) => r.columns.length), s.leg.length]).toEqual([2, 1, [1, 2], 1]);
  });
  it("gives every measure a range around it", () => {
    for (const [n, v] of [["height", 1.65], ["levels.knee", 0.48], ["trunk.0.width", 0.3], ["trunk.0.out", 0], ["leg.2.forward", -0.016], ["bust", -1.8], ["ideal", 1], ["head", 1.1]] as const) {
      const [lo, hi] = reach(knob(`body.${n}`, v));
      expect(lo <= v && v <= hi && lo < hi, n).toBe(true);
    }
  });
});
