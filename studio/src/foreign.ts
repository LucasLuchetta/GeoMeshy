/** Models from other programs, made into what the viewer draws: still meshes with one
 * standard material each, in meters, Y up. Loaded only when such a file is opened. */
import * as THREE from "three";
import { FBXLoader } from "three/addons/loaders/FBXLoader.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { MTLLoader } from "three/addons/loaders/MTLLoader.js";
import { OBJLoader } from "three/addons/loaders/OBJLoader.js";
import { STLLoader } from "three/addons/loaders/STLLoader.js";

/** The files of the project the model may use. */
export interface Files {
  read(path: string): Promise<ArrayBuffer>;
  /** Where the files a model names are, or null for those that are not there. */
  find(names: string[]): Promise<Record<string, string | null>>;
}

export interface Opened {
  scene: THREE.Object3D;
  /** Textures the model names that cannot be shown. */
  missing: string[];
}

export class Compressed extends Error {}

// Stands for a texture that is not there: white, so that the color of the material shows.
const WHITE = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8/5+hHgAHggJ/PchI7wAAAABJRU5ErkJggg==";
const inside = (url: string) => /^(data|blob):/.test(url);
const text = (b: ArrayBuffer) => new TextDecoder().decode(b);

export async function open(path: string, files: Files): Promise<Opened> {
  const data = await files.read(path);
  const kind = path.split(".").pop()!.toLowerCase();
  const urls = new Map<string, string>();
  const missing = new Set<string>();
  /** Read what the model names, so that its loader finds it. */
  const fetch = async (names: string[]) => {
    const wanted = [...new Set(names)].filter((n) => !inside(n) && !urls.has(n));
    if (!wanted.length) return;
    const found = await files.find(wanted);
    await Promise.all(
      wanted.map(async (n) => {
        const at = found[n];
        if (at) urls.set(n, URL.createObjectURL(new Blob([await files.read(at)])));
        else missing.add(n);
      }),
    );
  };
  /** Run a loader and wait for its images. Tells which names it asked for in vain. */
  const run = async (load: (m: THREE.LoadingManager) => THREE.Object3D | Promise<THREE.Object3D>) => {
    const asked = new Set<string>();
    let done = () => {};
    let images: Promise<void> | null = null;
    const m = new THREE.LoadingManager(() => done());
    m.onStart = () => (images = new Promise((ok) => (done = ok)));
    m.setURLModifier((u) => {
      if (inside(u)) return u;
      if (!urls.has(u)) asked.add(u);
      return urls.get(u) ?? WHITE;
    });
    const scene = await load(m);
    await images;
    return { scene, asked: [...asked].filter((n) => !missing.has(n)) };
  };
  /** Loaders of old formats only say while they work which images they need. */
  const twice = async (load: Parameters<typeof run>[0]) => {
    const first = await run(load);
    if (!first.asked.length) return first.scene;
    await fetch(first.asked);
    if (first.asked.every((n) => missing.has(n))) return first.scene;
    return (await run(load)).scene;
  };

  try {
    let scene: THREE.Object3D;
    if (kind === "glb" || kind === "gltf") {
      scene = await gltf(data, kind === "gltf", fetch, missing, async (d) => (await run(async (m) => (await new GLTFLoader(m).parseAsync(d, "")).scene)).scene);
    } else if (kind === "obj") {
      const source = text(data);
      const names = [...source.matchAll(/^\s*mtllib\s+(.+?)\s*$/gm)].map((x) => x[1]!);
      const found = names.length ? await files.find(names) : {};
      const libraries = await Promise.all(names.map(async (n) => (found[n] ? text(await files.read(found[n]!)) : (missing.add(n), ""))));
      scene = await twice((m) => {
        const loader = new OBJLoader(m);
        if (names.length) {
          const materials = new MTLLoader(m).parse(libraries.join("\n"), "");
          materials.preload();
          loader.setMaterials(materials);
        }
        return loader.parse(source);
      });
    } else if (kind === "stl") {
      const mesh = new THREE.Mesh(new STLLoader().parse(data), new THREE.MeshStandardMaterial({ color: 0xb8bcc4, roughness: 0.7 }));
      // STL says nothing about its axes. Printing programs use Z up; GeoMeshy writes Y up.
      if (!text(data.slice(0, 8)).startsWith("GeoMeshy")) mesh.rotation.x = -Math.PI / 2;
      mesh.name = path.split("/").pop()!.replace(/\.[^.]+$/, "");
      scene = new THREE.Group().add(mesh);
    } else if (kind === "fbx") {
      scene = await twice((m) => new FBXLoader(m).parse(data, ""));
      // The unit is given in centimeters.
      scene.scale.multiplyScalar((Number(scene.userData.unitScaleFactor) || 1) / 100);
    } else throw new Error(`.${kind}`);
    const still = new THREE.Group().add(scene);
    settle(still);
    return { scene: still, missing: [...missing].map((n) => n.split(/[\\/]/).pop()!) };
  } catch (e) {
    if (/DRACOLoader|MeshoptDecoder|KTX2Loader/.test(String(e))) throw new Compressed();
    throw e;
  } finally {
    for (const u of urls.values()) URL.revokeObjectURL(u);
  }
}

type Named = { uri?: string };

async function gltf(data: ArrayBuffer, plain: boolean, fetch: (names: string[]) => Promise<void>, missing: Set<string>, parse: (d: ArrayBuffer | string) => Promise<THREE.Object3D>) {
  const binary = !plain || new DataView(data).getUint32(0, true) === 0x46546c67;
  const source = binary ? text(data.slice(20, 20 + new DataView(data).getUint32(12, true))) : text(data);
  const doc = JSON.parse(source) as { buffers?: Named[]; images?: Named[] };
  const names = (list?: Named[]) => (list ?? []).map((x) => x.uri ?? "").filter((u) => u && !inside(u));
  const buffers = names(doc.buffers);
  await fetch([...buffers, ...names(doc.images)]);
  const lost = buffers.find((b) => missing.has(b));
  if (lost) throw new Error(lost);
  return parse(binary ? data : source);
}

/** Corners of each material of a mesh. */
export function split(index: ArrayLike<number> | null, count: number, groups: { start: number; count: number; materialIndex?: number }[]): Map<number, number[]> {
  const out = new Map<number, number[]>();
  for (const g of groups) {
    const list = out.get(g.materialIndex ?? 0) ?? [];
    for (let i = g.start; i < Math.min(g.start + g.count, count); i++) list.push(index ? index[i]! : i);
    if (list.length) out.set(g.materialIndex ?? 0, list);
  }
  return out;
}

function settle(root: THREE.Object3D) {
  root.updateMatrixWorld(true);
  const meshes: THREE.Mesh[] = [];
  const extra: THREE.Object3D[] = [];
  root.traverse((o) => {
    if ((o as THREE.Mesh).isMesh) meshes.push(o as THREE.Mesh);
    else if ((o as THREE.Light).isLight || (o as THREE.Line).isLine || (o as THREE.Points).isPoints) extra.push(o);
  });
  for (const o of extra) o.removeFromParent();
  const made = new Map<THREE.Material, THREE.MeshStandardMaterial>();
  const still: THREE.Mesh[] = [];
  let unnamed = 0;
  for (const m of meshes) {
    const up = m.parent;
    const name = String(m.userData.name || up?.userData.name || m.name || (up !== root && up?.name) || `Part ${++unnamed}`);
    const whole = pose(m);
    // Attributes that share one array cannot be kept or compared one by one.
    for (const [k, a] of Object.entries(whole.attributes)) if ((a as THREE.InterleavedBufferAttribute).isInterleavedBufferAttribute) whole.setAttribute(k, own(a, [...Array(a.count).keys()]));
    const list = Array.isArray(m.material) ? m.material : [m.material];
    const parts = list.length > 1 && whole.groups.length ? split(whole.index?.array ?? null, whole.index?.count ?? whole.attributes.position!.count, whole.groups) : null;
    const add = (g: THREE.BufferGeometry, from: THREE.Material | undefined) => {
      const old = from ?? new THREE.MeshStandardMaterial({ color: 0xb8bcc4 });
      if (!made.has(old)) made.set(old, standard(old));
      if (!g.attributes.normal) {
        g = g.index ? g.toNonIndexed() : g;
        g.computeVertexNormals();
      }
      const part = new THREE.Mesh(g, made.get(old)!);
      part.name = name;
      part.userData.name = name;
      part.matrixAutoUpdate = false;
      part.matrix.copy(m.matrixWorld);
      still.push(part);
    };
    if (parts) for (const [i, corners] of parts) add(only(whole, corners), list[i]);
    else add(whole, list[0]);
  }
  root.clear();
  if (still.length) root.add(...still);
  root.updateMatrixWorld(true);
}

/** A geometry with these corners and nothing else. */
function only(g: THREE.BufferGeometry, corners: number[]): THREE.BufferGeometry {
  const at = new Map<number, number>();
  const index = corners.map((c) => at.get(c) ?? (at.set(c, at.size), at.size - 1));
  const from = [...at.keys()];
  const out = new THREE.BufferGeometry();
  for (const [k, a] of Object.entries(g.attributes)) out.setAttribute(k, own(a, from));
  return out.setIndex(index);
}

function own(a: THREE.BufferAttribute | THREE.InterleavedBufferAttribute, from: number[]): THREE.BufferAttribute {
  const n = a.itemSize;
  const array = new Float32Array(from.length * n);
  from.forEach((v, i) => {
    for (let c = 0; c < n; c++) array[i * n + c] = a.getComponent(v, c);
  });
  return new THREE.BufferAttribute(array, n);
}

/** The shape as it stands in the file, without bones or morphs. */
function pose(m: THREE.Mesh): THREE.BufferGeometry {
  const g = m.geometry;
  const skin = (m as THREE.SkinnedMesh).isSkinnedMesh ? (m as THREE.SkinnedMesh) : null;
  if (!skin && !m.morphTargetInfluences?.some((x) => x)) {
    g.morphAttributes = {};
    return g;
  }
  const out = g.clone();
  const count = g.attributes.position!.count;
  const at = new Float32Array(count * 3);
  const normal = g.attributes.normal && new Float32Array(count * 3);
  const [p, q, n] = [new THREE.Vector3(), new THREE.Vector3(), new THREE.Vector3()];
  for (let i = 0; i < count; i++) {
    m.getVertexPosition(i, p).toArray(at, i * 3);
    if (!normal) continue;
    n.fromBufferAttribute(g.attributes.normal as THREE.BufferAttribute, i);
    if (skin) {
      q.fromBufferAttribute(g.attributes.position as THREE.BufferAttribute, i);
      const tip = q.clone().add(n);
      n.copy(skin.applyBoneTransform(i, tip)).sub(skin.applyBoneTransform(i, q)).normalize();
    }
    n.toArray(normal, i * 3);
  }
  out.morphAttributes = {};
  out.deleteAttribute("skinIndex");
  out.deleteAttribute("skinWeight");
  out.setAttribute("position", new THREE.BufferAttribute(at, 3));
  if (normal) out.setAttribute("normal", new THREE.BufferAttribute(normal, 3));
  return out;
}

/** The closest metal and roughness material. */
function standard(m: THREE.Material): THREE.MeshStandardMaterial {
  if ((m as THREE.MeshStandardMaterial).isMeshStandardMaterial) return m as THREE.MeshStandardMaterial;
  const o = m as THREE.MeshPhongMaterial;
  const out = new THREE.MeshStandardMaterial({
    name: o.name, side: o.side, transparent: o.transparent, opacity: o.opacity, alphaTest: o.alphaTest, vertexColors: o.vertexColors,
    metalness: 0, roughness: o.shininess === undefined ? 0.85 : Math.min(1, Math.max(0.15, Math.sqrt(2 / (o.shininess + 2)))),
  });
  if (o.color) out.color.copy(o.color);
  if (o.emissive) out.emissive.copy(o.emissive);
  for (const k of ["map", "normalMap", "bumpMap", "emissiveMap", "alphaMap", "aoMap"] as const) if (o[k]) out[k] = o[k];
  if (o.normalMap) out.normalScale.copy(o.normalScale);
  if (o.bumpMap) out.bumpScale = o.bumpScale;
  out.userData = o.userData;
  return out;
}
