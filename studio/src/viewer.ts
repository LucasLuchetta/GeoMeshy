/** The 3D viewport. Draws only when something changes: an idle Studio uses no processor. */
import * as THREE from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { RoomEnvironment } from "three/addons/environments/RoomEnvironment.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { angles, place, toward, type Board } from "./character";
import { partKey, sameGeometry, type Arrays } from "./parts";

export type Shading = "material" | "clay" | "wire" | "shape";
export type Light = "studio" | "neutral" | "game";
export type View = "front" | "back" | "left" | "right" | "top" | "bottom" | "threeQuarter";

export interface PartInfo {
  key: string;
  triangles: number;
  material: { name: string; color: string; metallic: number; roughness: number; textured: boolean; mapped: boolean };
}

/** A spot on the surface, in model coordinates: meters, Y up. */
export interface Point {
  part: string;
  position: number[];
  normal: number[];
}

export interface LoadResult {
  parts: PartInfo[];
  /** Parts whose geometry had to be sent to the graphics driver. */
  updated: number;
  milliseconds: number;
}

export interface Stats {
  triangles: number;
  geometryBytes: number;
  calls: number;
  software: boolean;
}

type Part = THREE.Mesh<THREE.BufferGeometry, THREE.MeshStandardMaterial>;

// Models face +Z, Y is up: the same views as the engine renders.
const VIEWS: Record<View, [number, number, number]> = {
  front: [0, 0, 1],
  back: [0, 0, -1],
  left: [-1, 0, 0],
  right: [1, 0, 0],
  top: [0, 1, 0.0001],
  bottom: [0, -1, 0.0001],
  threeQuarter: [0.62, 0.42, 0.9],
};
const SLOW_FRAME = 45;

/** What the part looks like: its vertex colors, tinted by the material. */
function meanColor(meshes: Part[], m: THREE.MeshStandardMaterial): string {
  const sum = new THREE.Color(0, 0, 0);
  const one = new THREE.Color();
  let n = 0;
  for (const { geometry } of meshes) {
    const c = geometry.attributes.color;
    if (!c) continue;
    const step = Math.max(1, Math.floor(c.count / 200));
    for (let i = 0; i < c.count; i += step, n++) sum.add(one.fromBufferAttribute(c as THREE.BufferAttribute, i));
  }
  const mean = n ? sum.multiplyScalar(1 / n).multiply(m.color) : m.color;
  return `#${mean.getHexString()}`;
}

export class Viewer {
  onPick: (key: string | null, point?: Point) => void = () => {};
  /** The camera moved, except when it followed another viewer. */
  onCamera: () => void = () => {};
  /** What `view` frames instead of the model. */
  bounds: THREE.Box3 | null = null;

  private renderer: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private perspective = new THREE.PerspectiveCamera(35, 1, 0.01, 1000);
  private orthographic = new THREE.OrthographicCamera(-1, 1, 1, -1, -1000, 1000);
  private camera: THREE.PerspectiveCamera | THREE.OrthographicCamera = this.perspective;
  private controls: OrbitControls;
  private loader = new GLTFLoader();
  private root: THREE.Object3D | null = null;
  private parts = new Map<string, Part[]>();
  private overlays = new THREE.Group();
  private selection = new THREE.Group();
  private grid: THREE.GridHelper | null = null;
  private axes = new THREE.AxesHelper(1);
  private lights = new THREE.Group();
  private sun = new THREE.DirectionalLight(0xffffff, 1);
  private sky = new THREE.HemisphereLight(0xffffff, 0x445060, 1);
  private room: THREE.Texture;
  private box = new THREE.Box3();
  private clay = new THREE.MeshStandardMaterial({ color: 0xb8bcc4, roughness: 0.8, metalness: 0 });
  private wire = new THREE.MeshBasicMaterial({ color: 0x8fa3b8, wireframe: true });
  private shape = new THREE.MeshBasicMaterial({ toneMapped: false, side: THREE.DoubleSide });
  private following = false;
  private edge = new THREE.MeshBasicMaterial({ color: 0x0a0c10, wireframe: true, transparent: true, opacity: 0.35 });
  private mark = new THREE.MeshBasicMaterial({ color: 0x35b6ff, transparent: true, opacity: 0.13, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 });
  private pin = new THREE.Mesh(new THREE.SphereGeometry(1, 20, 14), new THREE.MeshBasicMaterial({ color: 0xff6b35, depthTest: false, transparent: true, toneMapped: false }));
  private outline = new THREE.LineBasicMaterial({ color: 0x35b6ff });
  /** The reference picture and its height lines, turned to the camera of its view. */
  private board = new THREE.Group();
  private faces: THREE.Vector3 | null = null;
  private ruler = new THREE.LineLoop(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: 0xff6b35, depthTest: false, transparent: true, toneMapped: false }));
  private tints: Record<string, string> = {};
  private shading: Shading = "material";
  private edges = false;
  private flat = false;
  private light: Light = "studio";
  private hidden = new Set<string>();
  private selected: string | null = null;
  private frame = 0;
  private loads = 0;
  private software: boolean;
  private ratio: number;
  private moving = false;
  private lastFrame = 0;
  private slow = 0;
  private resize: ResizeObserver;

  /** Throws when WebGL is not available. */
  constructor(private host: HTMLElement) {
    this.renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
    const gl = this.renderer.getContext();
    const info = gl.getExtension("WEBGL_debug_renderer_info");
    const name = info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "";
    this.software = /swiftshader|llvmpipe|softpipe|software|basic render/i.test(name);
    this.ratio = this.software ? 1 : Math.min(devicePixelRatio, 2);
    this.renderer.toneMapping = THREE.NeutralToneMapping;
    this.renderer.shadowMap.type = THREE.PCFShadowMap;
    this.renderer.shadowMap.autoUpdate = false;
    host.append(this.renderer.domElement);

    const pmrem = new THREE.PMREMGenerator(this.renderer);
    const room = new RoomEnvironment();
    this.room = pmrem.fromScene(room, 0.04).texture;
    room.dispose();
    pmrem.dispose();

    this.lights.add(this.sun, this.sun.target, this.sky);
    this.axes.visible = false;
    this.scene.add(this.lights, this.overlays, this.selection, this.axes);
    this.controls = this.makeControls();
    this.setLight("studio");
    this.view("threeQuarter");

    this.resize = new ResizeObserver(() => this.fit());
    this.pin.visible = false;
    this.pin.renderOrder = 10;
    this.ruler.visible = false;
    this.ruler.renderOrder = 10;
    this.scene.add(this.pin, this.board, this.ruler);
    this.resize.observe(host);
    this.fit();
    this.listen();
  }

  private makeControls(): OrbitControls {
    const c = new OrbitControls(this.camera, this.renderer.domElement);
    c.zoomToCursor = true;
    c.addEventListener("change", () => {
      this.draw();
      if (!this.following) this.onCamera();
    });
    c.addEventListener("start", () => {
      this.moving = true;
      this.slow = 0;
      this.lastFrame = 0;
    });
    c.addEventListener("end", () => {
      this.moving = false;
      this.setRatio(this.ratio);
    });
    return c;
  }

  private listen() {
    const el = this.renderer.domElement;
    let down: [number, number] | null = null;
    el.addEventListener("pointerdown", (e) => (down = e.button === 0 ? [e.clientX, e.clientY] : null));
    el.addEventListener("pointerup", (e) => {
      if (down && Math.hypot(e.clientX - down[0], e.clientY - down[1]) < 4) {
        const hit = this.pick(e.clientX, e.clientY);
        this.onPick(hit?.part ?? null, hit ?? undefined);
      }
      down = null;
    });
    el.addEventListener("webglcontextlost", (e) => e.preventDefault());
    el.addEventListener("webglcontextrestored", () => {
      this.renderer.shadowMap.needsUpdate = true;
      this.draw();
    });
  }

  private pick(x: number, y: number): Point | null {
    const r = this.renderer.domElement.getBoundingClientRect();
    const p = new THREE.Vector2(((x - r.left) / r.width) * 2 - 1, 1 - ((y - r.top) / r.height) * 2);
    // The view may have changed since the last frame.
    this.camera.updateMatrixWorld();
    const ray = new THREE.Raycaster();
    ray.setFromCamera(p, this.camera);
    const visible = [...this.parts.values()].flat().filter((m) => m.visible);
    const hit = ray.intersectObjects(visible, false)[0];
    if (!hit) return null;
    const normal = hit.face ? hit.face.normal.clone().transformDirection(hit.object.matrixWorld) : new THREE.Vector3(0, 1, 0);
    const round = (v: THREE.Vector3) => v.toArray().map((x) => Math.round(x * 1e4) / 1e4);
    return { part: hit.object.userData.key, position: round(hit.point), normal: round(normal) };
  }

  private setRatio(r: number) {
    if (this.renderer.getPixelRatio() !== r) {
      this.renderer.setPixelRatio(r);
      this.draw();
    }
  }

  private fit() {
    const w = Math.max(this.host.clientWidth, 1);
    const h = Math.max(this.host.clientHeight, 1);
    this.renderer.setPixelRatio(this.ratio);
    this.renderer.setSize(w, h);
    this.perspective.aspect = w / h;
    this.perspective.updateProjectionMatrix();
    this.orthographic.left = (this.orthographic.bottom * w) / h;
    this.orthographic.right = (this.orthographic.top * w) / h;
    this.orthographic.updateProjectionMatrix();
    // Resizing clears the canvas; draw now instead of showing an empty frame.
    this.render();
  }

  /** Ask for one frame. Many calls before the next frame still draw once. */
  draw() {
    this.frame ||= requestAnimationFrame(() => {
      this.frame = 0;
      this.render();
    });
  }

  private render() {
    const now = performance.now();
    if (this.moving) {
      // While the camera moves, trade resolution for speed on slow machines.
      if (this.lastFrame && now - this.lastFrame > SLOW_FRAME && now - this.lastFrame < 1000) this.slow++;
      if (this.slow === 3) this.renderer.setPixelRatio(this.ratio * 0.55);
      this.lastFrame = now;
    }
    this.aim();
    this.renderer.render(this.scene, this.camera);
  }

  /** The reference is flat: from any other direction it would say something wrong. */
  private aim() {
    const away = this.camera.position.clone().sub(this.controls.target).normalize();
    this.board.visible = !!this.faces && this.camera === this.orthographic && away.dot(this.faces) > 0.99995;
  }

  /** Show a GLB, or a scene that is ready. Parts whose geometry did not change keep their buffers. `null` when a
   * newer load started meanwhile. What is only `passing` does not end the selection. */
  async load(data: ArrayBuffer | THREE.Object3D, keepCamera: boolean, passing = false): Promise<LoadResult | null> {
    const ticket = ++this.loads;
    const start = performance.now();
    const scene = data instanceof THREE.Object3D ? data : (await this.loader.parseAsync(data, "")).scene;
    const meshes: Part[] = [];
    scene.updateMatrixWorld(true);
    scene.traverse((o) => {
      if ((o as THREE.Mesh).isMesh) meshes.push(o as Part);
    });
    if (ticket !== this.loads) {
      for (const m of meshes) this.release(m, true);
      return null;
    }

    const old = new Map([...this.parts].map(([k, v]) => [k, [...v]]));
    const next = new Map<string, Part[]>();
    let updated = 0;
    for (const m of meshes) {
      const holder = m.userData.name ? m : m.parent;
      const key = partKey(String(holder?.userData.name ?? m.name), m.material.name);
      m.userData.key = key;
      m.userData.base = m.material;
      const candidates = old.get(key);
      const at = candidates?.findIndex((c) => sameGeometry(c.geometry as unknown as Arrays, m.geometry as unknown as Arrays)) ?? -1;
      if (candidates && at >= 0) {
        m.geometry = candidates.splice(at, 1)[0]!.geometry;
      } else {
        updated++;
        // Own arrays: views into the file would keep all of it in memory.
        const g = m.geometry;
        for (const a of [...Object.values(g.attributes), g.index]) if (a && "array" in a) (a as THREE.BufferAttribute).array = a.array.slice() as THREE.TypedArray;
      }
      m.castShadow = m.receiveShadow = true;
      next.set(key, [...(next.get(key) ?? []), m]);
    }
    this.clear(old);
    this.root = scene;
    this.scene.add(scene);
    this.parts = next;
    this.box.setFromObject(scene);
    this.floor();
    this.applyMaterials();
    this.applyHidden();
    this.applyTints();
    if (this.selected && !next.has(this.selected) && !passing) this.onPick(null);
    this.select(this.selected);
    if (!keepCamera) this.view("threeQuarter");
    this.renderer.shadowMap.needsUpdate = true;
    this.render();
    return { parts: this.describe(), updated, milliseconds: performance.now() - start };
  }

  /** Remove the model. `unused` holds the parts whose geometry nobody took over. */
  private clear(unused: Map<string, Part[]>) {
    for (const m of [...this.parts.values()].flat()) this.release(m, false);
    for (const m of [...unused.values()].flat()) m.geometry.dispose();
    this.overlays.clear();
    if (this.root) this.scene.remove(this.root);
    this.root = null;
  }

  private release(m: Part, geometry: boolean) {
    const mat = (m.userData.base ?? m.material) as THREE.MeshStandardMaterial;
    for (const t of [mat.map, mat.normalMap, mat.aoMap, mat.emissiveMap, mat.roughnessMap, mat.metalnessMap, mat.bumpMap, mat.alphaMap]) t?.dispose();
    mat.dispose();
    if (geometry) m.geometry.dispose();
  }

  empty() {
    this.loads++;
    this.clear(this.parts);
    this.parts = new Map();
    this.select(null);
    this.draw();
  }

  private describe(): PartInfo[] {
    return [...this.parts].map(([key, meshes]) => {
      const m = meshes[0]!.userData.base as THREE.MeshStandardMaterial;
      return {
        key,
        triangles: meshes.reduce((n, x) => n + (x.geometry.index?.count ?? x.geometry.attributes.position!.count) / 3, 0),
        material: { name: m.name, color: typeof m.userData.geomeshy_color === "string" ? m.userData.geomeshy_color : meanColor(meshes, m), metallic: m.metalness, roughness: m.roughness, textured: !!m.map, mapped: !!m.roughnessMap },
      };
    });
  }

  private applyMaterials() {
    this.overlays.clear();
    this.clay.flatShading = this.flat;
    this.clay.needsUpdate = true;
    for (const m of [...this.parts.values()].flat()) {
      const base = m.userData.base as THREE.MeshStandardMaterial;
      if (base.flatShading !== this.flat) {
        base.flatShading = this.flat;
        base.needsUpdate = true;
      }
      m.material = this.shading === "material" ? base : (({ clay: this.clay, wire: this.wire, shape: this.shape }[this.shading]) as THREE.MeshStandardMaterial);
      if (this.edges && this.shading !== "wire" && this.shading !== "shape") this.overlays.add(this.twin(m, this.edge));
    }
  }

  /** The same geometry drawn again with another material. */
  private twin(m: Part, material: THREE.Material): THREE.Mesh {
    const t = new THREE.Mesh(m.geometry, material);
    t.matrixAutoUpdate = false;
    t.matrix.copy(m.matrixWorld);
    t.userData.key = m.userData.key;
    t.visible = m.visible;
    return t;
  }

  private applyHidden() {
    for (const m of [...this.parts.values()].flat()) m.visible = !this.hidden.has(m.userData.key);
    for (const o of [...this.overlays.children, ...this.selection.children]) o.visible = !this.hidden.has(o.userData.key);
    this.renderer.shadowMap.needsUpdate = true;
  }

  private floor() {
    const size = this.box.getSize(new THREE.Vector3());
    const span = Math.max(size.x, size.z, 0.01);
    // Cells of 1, 0.1, 10... meters, so the grid is also a ruler.
    const cell = 10 ** Math.floor(Math.log10(span));
    const count = Math.min(40, Math.ceil((span * 2.5) / cell / 2) * 2);
    const visible = this.grid?.visible ?? true;
    if (this.grid) {
      this.scene.remove(this.grid);
      this.grid.dispose();
    }
    this.grid = new THREE.GridHelper(cell * count, count, 0x7a8494, 0x7a8494);
    const m = this.grid.material as THREE.LineBasicMaterial;
    m.transparent = true;
    m.opacity = 0.28;
    m.depthWrite = false;
    this.grid.visible = visible;
    this.scene.add(this.grid);
    this.axes.scale.setScalar(span * 0.6);
    const r = size.length() / 2;
    this.sun.position.copy(this.box.getCenter(new THREE.Vector3())).add(new THREE.Vector3(0.6, 1, 0.8).normalize().multiplyScalar(r * 4));
    this.sun.target.position.copy(this.box.getCenter(new THREE.Vector3()));
    const c = this.sun.shadow.camera;
    [c.left, c.right, c.top, c.bottom, c.near, c.far] = [-r, r, r, -r, r, r * 8];
    c.updateProjectionMatrix();
    this.sun.shadow.normalBias = r * 0.01;
  }

  /** `color` is for "shape", one flat color for the whole model. */
  setShading(s: Shading, edges: boolean, flat: boolean, color = 0) {
    this.shape.color.set(color);
    [this.shading, this.edges, this.flat] = [s, edges, flat];
    this.applyMaterials();
    this.draw();
  }

  setLight(l: Light) {
    this.light = l;
    const [env, sun, sky] = { studio: [0.42, 1.7, 0.15], neutral: [0.8, 0, 0.1], game: [0.18, 2.4, 0.6] }[l] as [number, number, number];
    this.scene.environment = this.room;
    this.scene.environmentIntensity = env;
    this.sun.intensity = sun;
    this.sky.intensity = sky;
    // Shadows are drawn once for each model, not once for each frame.
    const shadows = l === "game";
    this.sun.castShadow = shadows;
    this.renderer.shadowMap.enabled = shadows;
    this.sun.shadow.mapSize.setScalar(this.software ? 1024 : 2048);
    this.renderer.shadowMap.needsUpdate = true;
    for (const m of [...this.parts.values()].flat()) (m.userData.base as THREE.Material).needsUpdate = true;
    this.clay.needsUpdate = true;
    this.draw();
  }

  get currentLight() {
    return this.light;
  }

  setHelpers(grid: boolean, axes: boolean) {
    if (this.grid) this.grid.visible = grid;
    this.axes.visible = axes;
    this.draw();
  }

  setHidden(keys: Iterable<string>) {
    this.hidden = new Set(keys);
    this.applyHidden();
    this.draw();
  }

  select(key: string | null) {
    this.selected = key;
    for (const o of this.selection.children) if (o instanceof THREE.Box3Helper) o.geometry.dispose();
    this.selection.clear();
    for (const m of (key && this.parts.get(key)) || []) {
      this.selection.add(this.twin(m, this.mark));
      const h = new THREE.Box3Helper(new THREE.Box3().setFromObject(m));
      (h.material as THREE.Material).dispose();
      h.material = this.outline;
      h.userData.key = key;
      h.visible = m.visible;
      this.selection.add(h);
    }
    this.draw();
  }

  setPin(p: Point | null) {
    this.pin.visible = !!p;
    if (p) {
      this.pin.position.fromArray(p.position);
      this.pin.scale.setScalar(Math.max(this.box.getSize(new THREE.Vector3()).length() * 0.009, 1e-4));
    }
    this.draw();
  }

  /** Other colors for materials, by name, until they are built. */
  setTints(tints: Record<string, string>) {
    this.tints = tints;
    this.applyTints();
    this.draw();
  }

  private applyTints() {
    for (const p of [...this.parts.values()].flat()) {
      const m = p.userData.base as THREE.MeshStandardMaterial;
      // A library material is not the color of the script.
      if (typeof m.userData.geomeshy_color === "string") continue;
      const was = (m.userData.was ??= { color: m.color.clone(), glow: m.emissive.clone() }) as { color: THREE.Color; glow: THREE.Color };
      const top = Math.max(was.color.r, was.color.g, was.color.b, 1e-6);
      const glow = Math.max(was.glow.r, was.glow.g, was.glow.b) / top;
      const tint = this.tints[m.name];
      m.color.copy(was.color);
      m.emissive.copy(was.glow);
      if (!tint) continue;
      m.color.set(tint);
      if (glow > 0) m.emissive.copy(m.color).multiplyScalar(glow);
    }
  }

  /** The reference over the model, at the scale of the model. `levels` are lines, in meters. */
  setBoard(b: Board | null, picture: HTMLImageElement | null, opacity: number, levels: Record<string, number>) {
    for (const o of this.board.children as (THREE.Mesh | THREE.LineSegments | THREE.Sprite)[]) {
      if (!(o instanceof THREE.Sprite)) o.geometry.dispose();
      (o.material as THREE.MeshBasicMaterial).map?.dispose();
      (o.material as THREE.Material).dispose();
    }
    this.board.clear();
    this.faces = null;
    const turn = b && angles(b.view);
    if (!b || !picture || !turn) return this.draw();
    this.faces = new THREE.Vector3(...toward(turn));
    // Image right, up, and the direction of the camera.
    const right = new THREE.Vector3(0, 1, 0).cross(this.faces).normalize();
    this.board.setRotationFromMatrix(new THREE.Matrix4().makeBasis(right, this.faces.clone().cross(right), this.faces));
    const at = place(b, picture.naturalWidth, picture.naturalHeight);
    const map = new THREE.Texture(picture);
    map.colorSpace = THREE.SRGBColorSpace;
    map.offset.set(at.crop[0], at.crop[1]);
    map.repeat.set(at.crop[2], at.crop[3]);
    map.needsUpdate = true;
    const flat = { depthTest: false, depthWrite: false, transparent: true, toneMapped: false };
    const plane = new THREE.Mesh(new THREE.PlaneGeometry(at.right - at.left, at.top - at.bottom), new THREE.MeshBasicMaterial({ ...flat, map, opacity }));
    plane.position.set((at.left + at.right) / 2, (at.bottom + at.top) / 2, 0);
    plane.renderOrder = 20;
    this.board.add(plane);
    const points: number[] = [];
    // Level lines lie on the ground plane of the view, so a camera from above shortens them.
    const slope = Math.cos((turn[1] * Math.PI) / 180);
    for (const [name, y] of Object.entries(levels)) {
      points.push(at.left, y * slope, 0, at.right, y * slope, 0);
      const tag = this.tag(`${name} ${y.toFixed(2)}`, b.height * 0.022);
      tag.position.set(at.left - tag.scale.x * 0.55, y * slope, 0);
      this.board.add(tag);
    }
    const lines = new THREE.LineSegments(new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(points, 3)), new THREE.LineBasicMaterial({ ...flat, color: 0xff6b35, opacity: 0.9 }));
    lines.renderOrder = 21;
    this.board.add(lines);
    this.draw();
  }

  private tag(text: string, high: number): THREE.Sprite {
    const c = document.createElement("canvas");
    const font = "600 26px Inter Variable, system-ui, sans-serif";
    const g = c.getContext("2d")!;
    g.font = font;
    [c.width, c.height] = [Math.ceil(g.measureText(text).width) + 16, 36];
    Object.assign(g, { font, fillStyle: "#14161a", textBaseline: "middle" });
    g.fillRect(0, 0, c.width, c.height);
    g.fillStyle = "#ff9a70";
    g.fillText(text, 8, 19);
    const map = new THREE.CanvasTexture(c);
    map.colorSpace = THREE.SRGBColorSpace;
    const s = new THREE.Sprite(new THREE.SpriteMaterial({ map, depthTest: false, depthWrite: false, toneMapped: false }));
    s.scale.set((high * c.width) / c.height, high, 1);
    s.renderOrder = 22;
    return s;
  }

  /** Look straight at the reference, framing it and the model. */
  viewBoard(b: Board) {
    const turn = angles(b.view);
    if (!turn) return;
    // Room for the bars above and below, or they would cover the feet.
    const box = this.box.clone().expandByPoint(new THREE.Vector3(0, -b.height * 0.12, 0)).expandByPoint(new THREE.Vector3(0, b.height * 1.08, 0));
    this.place(new THREE.Vector3(...toward(turn)), box);
  }

  /** A line around the model at a height, to show which row of the body a number belongs to. */
  setRuler(y: number | null) {
    this.ruler.visible = y !== null;
    if (y !== null) {
      const { min, max } = this.box;
      const [w, d] = [(max.x - min.x) * 0.04, (max.z - min.z) * 0.04];
      const p = [min.x - w, y, max.z + d, max.x + w, y, max.z + d, max.x + w, y, min.z - d, min.x - w, y, min.z - d];
      this.ruler.geometry.dispose();
      this.ruler.geometry = new THREE.BufferGeometry().setAttribute("position", new THREE.Float32BufferAttribute(p, 3));
    }
    this.draw();
  }

  /** The model alone, without a background, `side` pixels wide or high. */
  still(side: number): string {
    const helpers = [this.grid, this.axes, this.selection, this.pin, this.ruler, this.board].filter((x) => !!x);
    const shown = helpers.map((x) => x.visible);
    const size = this.renderer.getSize(new THREE.Vector2());
    helpers.forEach((x) => (x.visible = false));
    this.renderer.setPixelRatio((side + 0.5) / Math.max(size.x, size.y));
    this.renderer.render(this.scene, this.camera);
    const png = this.renderer.domElement.toDataURL("image/png").split(",")[1] ?? "";
    helpers.forEach((x, i) => (x.visible = shown[i]!));
    this.renderer.setPixelRatio(this.ratio);
    this.render();
    return png;
  }

  /** What is on screen as base64 PNG, at most `side` pixels wide or high. */
  picture(side: number, background: string): string | null {
    // The outline says what is selected; a tint would show the agent a wrong color.
    this.mark.visible = false;
    this.renderer.render(this.scene, this.camera);
    this.mark.visible = true;
    this.draw();
    const from = this.renderer.domElement;
    const k = Math.min(1, side / Math.max(from.width, from.height));
    const to = document.createElement("canvas");
    [to.width, to.height] = [Math.max(1, Math.round(from.width * k)), Math.max(1, Math.round(from.height * k))];
    const c = to.getContext("2d");
    if (!c) return null;
    c.fillStyle = background;
    c.fillRect(0, 0, to.width, to.height);
    c.drawImage(from, 0, 0, to.width, to.height);
    const png = to.toDataURL("image/png").split(",")[1] ?? "";
    // The service refuses more than 1 MiB for one request.
    return png.length < 900_000 ? png || null : side > 200 ? this.picture(side / 2, background) : null;
  }

  /** Look from a direction and frame the selection or the whole model. */
  view(v: View) {
    this.place(new THREE.Vector3(...VIEWS[v]).normalize(), this.bounds ?? this.box);
  }

  get extent(): THREE.Box3 {
    return this.box;
  }

  /** Take the camera of another viewer. */
  follow(o: Viewer) {
    this.following = true;
    this.perspective.position.copy(o.perspective.position);
    this.perspective.near = o.perspective.near;
    this.perspective.far = o.perspective.far;
    this.perspective.updateProjectionMatrix();
    this.controls.target.copy(o.controls.target);
    this.controls.update();
    this.following = false;
    this.draw();
  }

  frameSelection() {
    const box = new THREE.Box3();
    for (const m of (this.selected && this.parts.get(this.selected)) || []) box.expandByObject(m);
    this.place(this.camera.position.clone().sub(this.controls.target).normalize(), box.isEmpty() ? (this.bounds ?? this.box) : box);
  }

  private place(dir: THREE.Vector3, box: THREE.Box3) {
    const empty = box.isEmpty();
    const center = empty ? new THREE.Vector3(0, 0.5, 0) : box.getCenter(new THREE.Vector3());
    const radius = empty ? 1 : Math.max(box.getSize(new THREE.Vector3()).length() / 2, 1e-4);
    const aspect = Math.min(1, this.perspective.aspect);
    const distance = (radius * 1.08) / Math.sin(THREE.MathUtils.degToRad(this.perspective.fov / 2)) / aspect;
    this.perspective.near = distance / 200;
    this.perspective.far = distance * 40;
    this.perspective.updateProjectionMatrix();
    this.orthographic.zoom = 1;
    this.setHeight((radius * 1.08) / aspect);
    this.controls.target.copy(center);
    this.camera.position.copy(center).addScaledVector(dir, distance);
    this.controls.update();
    this.draw();
    this.onCamera();
  }

  private setHeight(half: number) {
    const a = this.perspective.aspect;
    Object.assign(this.orthographic, { top: half, bottom: -half, left: -half * a, right: half * a, near: -half * 60, far: half * 60 });
    this.orthographic.updateProjectionMatrix();
  }

  setOrthographic(on: boolean) {
    const next = on ? this.orthographic : this.perspective;
    if (next === this.camera) return;
    const target = this.controls.target.clone();
    const tan = Math.tan(THREE.MathUtils.degToRad(this.perspective.fov / 2));
    next.position.copy(this.camera.position);
    if (on) {
      this.orthographic.zoom = 1;
      this.setHeight(this.camera.position.distanceTo(target) * tan);
    } else {
      // Keep the size on screen after zooming the orthographic view.
      const dir = this.camera.position.clone().sub(target).normalize();
      next.position.copy(target).addScaledVector(dir, this.orthographic.top / this.orthographic.zoom / tan);
    }
    this.camera = next;
    this.controls.dispose();
    this.controls = this.makeControls();
    this.controls.target.copy(target);
    this.controls.update();
    this.draw();
  }

  stats(): Stats {
    let bytes = 0;
    let triangles = 0;
    const seen = new Set<THREE.BufferGeometry>();
    for (const m of [...this.parts.values()].flat()) {
      const g = m.geometry;
      triangles += (g.index?.count ?? g.attributes.position!.count) / 3;
      if (seen.has(g)) continue;
      seen.add(g);
      for (const a of [...Object.values(g.attributes), g.index]) if (a) bytes += a.array.byteLength;
    }
    return { triangles, geometryBytes: bytes, calls: this.renderer.info.render.calls, software: this.software };
  }

  /** Frame time in milliseconds of `n` forced frames, for the benchmark. */
  measure(n: number): number {
    const gl = this.renderer.getContext();
    const px = new Uint8Array(4);
    const t = performance.now();
    for (let i = 0; i < n; i++) {
      this.renderer.render(this.scene, this.camera);
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px);
    }
    return (performance.now() - t) / n;
  }

  dispose() {
    cancelAnimationFrame(this.frame);
    this.resize.disconnect();
    this.controls.dispose();
    this.empty();
    this.setBoard(null, null, 0, {});
    cancelAnimationFrame(this.frame);
    this.ruler.geometry.dispose();
    this.room.dispose();
    this.pin.geometry.dispose();
    this.pin.material.dispose();
    this.renderer.dispose();
    this.renderer.domElement.remove();
  }
}
