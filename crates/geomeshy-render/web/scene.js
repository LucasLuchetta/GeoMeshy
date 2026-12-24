// GeoMeshy scene renderer: draws a model that declares `const SCENE`.
// Painted ground, scattered plants, named materials, ink outline, many lights,
// ambient occlusion, edge highlights, glow and grading. See docs/scene.md.
import * as THREE from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {toCreasedNormals} from 'three/addons/utils/BufferGeometryUtils.js';

const J = window.JOB, S = J.scene, W = J.width, H = J.height, SS = S.supersample ?? 2;
const lin = c => { const k = new THREE.Color(); return typeof c === 'string' ? k.set(c) : k.setRGB(...c); };
const fl = x => { const s = String(Number(x)); return /[.e]/.test(s) ? s : s + '.0'; };
const v2 = p => `vec2(${fl(p[0])},${fl(p[1])})`;
let seed = 7;
const rnd = () => { seed = (seed + 0x6D2B79F5) | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const rr = (a, b) => a + (b - a) * rnd();

const r = new THREE.WebGLRenderer({antialias: false, preserveDrawingBuffer: true});
r.setPixelRatio(1); r.setSize(W, H);
r.toneMapping = THREE.AgXToneMapping; r.toneMappingExposure = S.post?.exposure ?? 1;
r.shadowMap.enabled = true; r.shadowMap.type = THREE.PCFSoftShadowMap;
document.body.appendChild(r.domElement);

const NOISE = `
float h21(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*f*(f*(f*6.-15.)+10.);
 return mix(mix(h21(i),h21(i+vec2(1,0)),f.x),mix(h21(i+vec2(0,1)),h21(i+vec2(1,1)),f.x),f.y);}
float ns(vec2 p,float cell,float sd){p=mat2(.8,.6,-.6,.8)*p/cell+sd*17.31+100.;return (vn(p)*.72+vn(p*2.03+9.7)*.28-.5)*4.4;}
float vn3(vec3 p){vec3 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);float a=i.z*37.;
 #define L(o) mix(mix(h21(i.xy+a+o),h21(i.xy+vec2(1,0)+a+o),f.x),mix(h21(i.xy+vec2(0,1)+a+o),h21(i.xy+vec2(1,1)+a+o),f.x),f.y)
 return mix(L(0.),L(37.),f.z);}
float fb3(vec3 p){p+=200.;return vn3(p)*.5+vn3(p*2.1)*.28+vn3(p*4.3)*.22;}
float sg(vec2 p,vec2 a,vec2 b){vec2 u=p-a,v=b-a;return length(u-v*clamp(dot(u,v)/dot(v,v),0.,1.));}
`;
const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2)); quad.frustumCulled = false;
const qs = new THREE.Scene(); qs.add(quad); const qc = new THREE.Camera();
function pass(target, frag, uniforms, toned = false) {
  quad.material = new THREE.ShaderMaterial({uniforms, toneMapped: toned, depthTest: false, depthWrite: false,
    vertexShader: 'varying vec2 vUv;void main(){vUv=uv;gl_Position=vec4(position.xy,0.,1.);}',
    fragmentShader: 'varying vec2 vUv;\n' + frag});
  r.setRenderTarget(target); r.render(qs, qc); r.setRenderTarget(null);
}
const rt = (w, h, o = {}) => new THREE.WebGLRenderTarget(w, h, {type: THREE.HalfFloatType, depthBuffer: false, ...o});

// ---- ground: every layer is a distance field painted over the previous ones
function dist(l, k) {
  let d;
  if (l.noise) return `float d${k}=${fl(l.above ?? 0)}-ns(p,${fl(l.noise)},${fl(l.seed ?? k)});`;
  if (l.rect) d = `length(max(abs(p-${v2(l.rect)})-${v2(l.rect.slice(2))},0.))+min(max(abs(p.x-${fl(l.rect[0])})-${fl(l.rect[2])},abs(p.y-${fl(l.rect[1])})-${fl(l.rect[3])}),0.)`;
  else if (l.paths) d = l.paths.flatMap(P => P.slice(1).map((b, i) => `sg(p,${v2(P[i])},${v2(b)})`)).reduce((a, b) => `min(${a},${b})`) + `-${fl(l.width ?? 1)}`;
  else if (l.ellipses) d = '(' + l.ellipses.map(c => `length((p-${v2(c)})/${v2(l.size)})`).reduce((a, b) => `min(${a},${b})`) + `-1.)*${fl(Math.min(...l.size))}`;
  else if (l.ring) d = `abs(length(p-${v2(l.ring)})-${fl(l.ring[2])})-${fl(l.width ?? .05)}+(sin(atan(p.y-${fl(l.ring[1])},p.x-${fl(l.ring[0])})*${fl(l.dashes ?? 0)})<-.3?1.:0.)`;
  else if (l.poly) return `vec2 P${k}[${l.poly.length}]=vec2[](${l.poly.map(v2)});float d${k}=1e9;float s${k}=1.;
    for(int i=0,j=${l.poly.length - 1};i<${l.poly.length};j=i,i++){vec2 a=P${k}[i],b=P${k}[j];d${k}=min(d${k},sg(p,a,b));
    if((a.y>p.y)!=(b.y>p.y)&&p.x<(b.x-a.x)*(p.y-a.y)/(b.y-a.y)+a.x)s${k}=-s${k};}d${k}*=s${k};` + wob(l, k);
  else if (l.spots) { const c = fl(l.spots); d = `length((p-(floor(p/${c})+.3+.4*vec2(h21(floor(p/${c})),h21(floor(p/${c})+7.)))*${c})*vec2(1.,2.1))-${c}*(.02+.2*h21(floor(p/${c})+3.))`; }
  else d = '-1.';
  return `float d${k}=${d};` + wob(l, k);
}
// wobble: [[amplitude, cell], ...] roughens the outline; same seed keeps borders parallel
const wob = (l, k) => `d${k}+=-${fl(l.grow ?? 0)}` + (l.wobble ?? []).map((w, i) => `+${fl(w[0])}*ns(p,${fl(w[1])},${fl((l.seed ?? 0) + i)})`).join('') + ';';
function groundGLSL(G) {
  let s = NOISE + `uniform vec4 A;uniform float mode;void main(){vec2 p=vec2(mix(A.x,A.y,vUv.x),mix(A.w,A.z,vUv.y));
   vec3 c=vec3(${lin(G.color).toArray().map(fl)});float y=0.,z=0.,m;\n`;
  G.layers.forEach((l, k) => {
    const soft = fl(l.soft ?? .05);
    s += `{${dist(l, k)} m=1.-smoothstep(-${soft},${soft},d${k});`;
    if (l.within) s += `m*=step(abs(p.x-${fl(l.within[0])}),${fl(l.within[2])})*step(abs(p.y-${fl(l.within[1])}),${fl(l.within[3])});`;
    if (l.zones) s += `m*=${l.zones.map(q => `step(abs(z-${fl(q)}),.4)`).join('+')};`;
    if (l.color) s += `c=mix(c,vec3(${lin(l.color).toArray().map(fl)}),m*${fl(l.alpha ?? 1)});`;
    if (l.lift != null) s += `y=mix(y,${fl(l.lift)},1.-smoothstep(-.12,.12,d${k}+(1.-step(.001,m))*9.));`;
    if (l.zone != null) s += `if(m>.5)z=${fl(l.zone)};`;
    s += '}\n';
  });
  const b = fl(G.bumps ?? .06);
  return s + `float n=ns(p,.45,3.),n2=ns(p,.13,5.),n1=ns(p,1.6,8.);y+=${b}*ns(p,3.5,2.)+${b}*.25*n;
   c*=1.+.05*n+.04*n2+.05*n1;gl_FragColor=mode<.5?vec4(c,1.):vec4(y,z,0.,1.);}`;
}
const sc = new THREE.Scene(); let hAt = () => 0, zAt = () => 0;
const G = S.ground;
if (G) {
  const [x0, x1, z0, z1] = G.area, asp = (z1 - z0) / (x1 - x0), tw = Math.min(G.texture ?? 4096, r.capabilities.maxTextureSize), th = Math.round(tw * asp);
  const A = {value: new THREE.Vector4(x0, x1, z0, z1)}, frag = groundGLSL(G);
  const tex = rt(tw, th, {generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter}); tex.texture.anisotropy = 8;
  pass(tex, frag, {A, mode: {value: 0}});
  const gw = 900, gh = Math.round(gw * asp), ht = rt(gw, gh, {type: THREE.FloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter});
  pass(ht, frag, {A, mode: {value: 1}});
  const px = new Float32Array(gw * gh * 4); r.readRenderTargetPixels(ht, 0, 0, gw, gh, px);
  const at = (x, z) => 4 * (Math.min(gw - 1, Math.max(0, Math.floor((x - x0) / (x1 - x0) * gw))) + gw * Math.min(gh - 1, Math.max(0, Math.floor((z1 - z) / (z1 - z0) * gh))));
  hAt = (x, z) => px[at(x, z)]; zAt = (x, z) => px[at(x, z) + 1];
  const geo = new THREE.PlaneGeometry(x1 - x0, z1 - z0, gw - 1, gh - 1); geo.rotateX(-Math.PI / 2); geo.translate((x0 + x1) / 2, 0, (z0 + z1) / 2);
  const P = geo.attributes.position; for (let i = 0; i < P.count; i++) P.setY(i, hAt(P.getX(i), P.getZ(i)));
  geo.computeVertexNormals();
  const m = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({map: tex.texture, roughness: .95})); m.receiveShadow = true; sc.add(m);
}

// ---- scatter: grass, pebbles, flowers merged into one mesh each
function scatter(o) {
  const P = [], C = [], I = [], col = lin(o.color).toArray(), [s0, s1] = o.size ?? [.25, .55];
  const put = (x, z) => {
    const y = hAt(x, z), s = rr(s0, s1), k = P.length / 3;
    if (o.kind === 'grass') for (let b = 0; b < (o.blades ?? 4); b++) {
      const a = rr(0, 6.283), l = s * rr(.6, 1.2), be = l * rr(.2, .7), w = .035 + .03 * s, d = rr(0, .15), ca = Math.cos(a), sa = Math.sin(a), t0 = rr(.75, 1.25), q = P.length / 3;
      for (const t of [0, .5, 1]) for (const e of [-1, 1]) { const R = d + be * t * t, ww = w * (1 - t * .95); P.push(x + R * ca - e * ww * sa, y + l * t - .02, z + R * sa + e * ww * ca); C.push(...col.map(c => c * t0 * (.55 + .6 * t))); }
      for (const i of [0, 2]) I.push(q + i, q + i + 1, q + i + 3, q + i, q + i + 3, q + i + 2);
    } else if (o.kind === 'flowers') {
      const h = y + rr(.15, .35); P.push(x, h + .05, z); C.push(.9, .7, .3);
      for (let i = 0; i < 10; i++) { const R = s * (i % 2 ? 1 : .55), a = i * .6283; P.push(x + R * Math.cos(a), h + rr(0, .05), z + R * Math.sin(a)); C.push(...col); I.push(k, k + 1 + (i + 1) % 10, k + 1 + i); }
    } else {
      const a0 = rnd(), g = rr(.7, 1.25); [[1, 0], [.85, .5], [.4, .75]].forEach(([R, hh]) => { for (let i = 0; i < 6; i++) { const a = i * 1.047 + a0; P.push(x + s * R * 1.3 * Math.cos(a), y + s * hh, z + s * R * Math.sin(a)); C.push(...col.map(c => c * g)); } });
      for (const L of [0, 6]) for (let i = 0; i < 6; i++) { const j = (i + 1) % 6; I.push(k + L + i, k + L + 6 + i, k + L + j, k + L + j, k + L + 6 + i, k + L + 6 + j); }
      for (let i = 1; i < 5; i++) I.push(k + 12, k + 12 + i + 1, k + 12 + i);
    }
  };
  const gs = () => Math.sqrt(-2 * Math.log(rnd() + 1e-9)) * Math.cos(6.283 * rnd());
  if (o.at) for (const [x, z, R, n] of o.at) for (let i = 0; i < n; i++) put(x + gs() * R * .5, z + gs() * R * .4);
  else for (let i = 0, n = 0; n < o.count && i < o.count * 60; i++) { const x = rr(G.area[0], G.area[1]), z = rr(G.area[2], G.area[3]); if (!o.zones.includes(Math.round(zAt(x, z)))) continue; if (o.kind === 'grass' && rnd() > .6 + .4 * Math.sin(x * .45 + 2 * Math.sin(z * .3))) continue; put(x, z); n++; }
  const g = new THREE.BufferGeometry(); g.setIndex(I); g.setAttribute('position', new THREE.Float32BufferAttribute(P, 3)); g.setAttribute('color', new THREE.Float32BufferAttribute(C, 3));
  g.computeVertexNormals(); if (o.kind !== 'pebbles') { const N = g.attributes.normal; for (let i = 0; i < N.count; i++) N.setXYZ(i, 0, 1, 0); }
  const m = new THREE.Mesh(g, new THREE.MeshStandardMaterial({vertexColors: true, roughness: .8, side: THREE.DoubleSide})); m.receiveShadow = true; m.castShadow = o.kind !== 'grass'; sc.add(m);
}
(S.scatter ?? []).forEach(scatter);

// ---- lights
const sky = S.sky ?? {}; sc.background = lin(sky.background ?? '#0b1622'); sc.add(new THREE.AmbientLight(lin(sky.color ?? '#8fa8d8'), sky.power ?? 1.5));
for (const l of S.lights ?? []) {
  const c = lin(l.color ?? '#ffffff'), p = l.power ?? 1; let o;
  if (l.kind === 'point') { for (const q of l.at) { o = new THREE.PointLight(c, p, l.range ?? 0, 2); o.position.set(...q); sc.add(o); } continue; }
  if (l.kind === 'sun') { o = new THREE.DirectionalLight(c, p); const R = l.radius ?? 50; Object.assign(o.shadow.camera, {left: -R, right: R, top: R, bottom: -R, near: 1, far: 400}); }
  else { o = new THREE.SpotLight(c, p, 0, THREE.MathUtils.degToRad((l.angle ?? 60) / 2), l.blend ?? .7, 2); o.shadow.camera.near = 2; o.shadow.camera.far = 200; }
  o.position.set(...l.at); o.target.position.set(...(l.target ?? [0, 0, 0]));
  if (l.kind === 'sun') o.position.sub(o.target.position).normalize().multiplyScalar(150).add(o.target.position);
  o.castShadow = l.shadow ?? true; o.shadow.mapSize.set(4096, 4096); o.shadow.bias = -.0004; o.shadow.normalBias = .05; o.shadow.radius = l.softness ?? 3; sc.add(o, o.target);
}

// ---- camera: pinhole with a free optical centre, so cropped references match
const K = S.camera, F = K.frame ?? [0, 0, K.image[0], K.image[1]], cam = new THREE.PerspectiveCamera(30, W / H, .5, 600);
{ const cy = Math.cos(K.yaw), sy = Math.sin(K.yaw), cp = Math.cos(K.pitch), sp = Math.sin(K.pitch), cr = Math.cos(K.roll ?? 0), sr = Math.sin(K.roll ?? 0);
  const f = new THREE.Vector3(sy * cp, -sp, -cy * cp), a = new THREE.Vector3(cy, 0, sy), b = new THREE.Vector3().crossVectors(a, f);
  const R = a.clone().multiplyScalar(cr).addScaledVector(b, sr), U = b.clone().multiplyScalar(cr).addScaledVector(a, -sr);
  cam.matrixAutoUpdate = false; cam.matrix.makeBasis(R, U, f.clone().negate()).setPosition(...K.pos); cam.updateMatrixWorld(true);
  const w = F[2] - F[0], h = w * H / W, y0 = (F[1] + F[3]) / 2 - h / 2, n = .5, fr = 600;
  cam.projectionMatrix.set(2 * K.focal / w, 0, 1 - 2 * (K.center[0] - F[0]) / w, 0, 0, 2 * K.focal / h, 2 * (K.center[1] - y0) / h - 1, 0, 0, 0, -(fr + n) / (fr - n), -2 * fr * n / (fr - n), 0, 0, -1, 0);
  cam.projectionMatrixInverse.copy(cam.projectionMatrix).invert(); }

// ---- model parts, one material per part name
function material(q) {
  if (q.glow) { const m = new THREE.MeshBasicMaterial({vertexColors: true}); m.color.setScalar(q.glow); return m; }
  const m = new THREE.MeshStandardMaterial({vertexColors: true, roughness: q.roughness ?? .8, metalness: q.metal ?? 0, side: THREE.DoubleSide}); m.color.setRGB(...(q.tint ?? [1, 1, 1]));
  m.onBeforeCompile = s => {
    s.vertexShader = s.vertexShader.replace('#include <common>', '#include <common>\nvarying vec3 vW;').replace('#include <project_vertex>', '#include <project_vertex>\nvW=(modelMatrix*vec4(transformed,1.)).xyz;');
    s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec3 vW;' + NOISE)
      .replace('#include <color_fragment>', `#include <color_fragment>\nfloat gn=fb3(vW*${fl(q.grain_scale ?? 1.6)});diffuseColor.rgb*=1.+${fl(q.grain ?? .3)}*2.4*(gn-.52);`)
      .replace('#include <normal_fragment_maps>', `#include <normal_fragment_maps>\n{float e=.03,b0=fb3(vW*6.);vec3 g=vec3(fb3((vW+vec3(e,0,0))*6.)-b0,fb3((vW+vec3(0,e,0))*6.)-b0,fb3((vW+vec3(0,0,e))*6.)-b0)/e;normal=normalize(normal-(viewMatrix*vec4(g,0.)).xyz*${fl((q.bump ?? .5) * .12)});}`);
  };
  return m;
}
const ink = w => new THREE.ShaderMaterial({side: THREE.BackSide, uniforms: {w: {value: w}, c: {value: lin(S.ink ?? '#1a1020')}},
  vertexShader: 'uniform float w;void main(){gl_Position=projectionMatrix*modelViewMatrix*vec4(position+normal*w,1.);}', fragmentShader: 'uniform vec3 c;void main(){gl_FragColor=vec4(c,1.);}'});

const bin = Uint8Array.from(atob(J.glb), c => c.charCodeAt(0)).buffer;
new GLTFLoader().parse(bin, '', gl => {
  const list = []; gl.scene.updateMatrixWorld(true); gl.scene.traverse(o => o.isMesh && list.push(o));
  for (const o of list) {
    const name = o.name || o.parent?.name || '', q = {...(S.materials?.default ?? {}), ...(S.materials?.[name.replace(/_\d+$/, '')] ?? S.materials?.[name] ?? {})};
    const base = o.geometry.clone().applyMatrix4(o.matrixWorld);
    const m = new THREE.Mesh(toCreasedNormals(base, THREE.MathUtils.degToRad(q.crease ?? 46)), material(q));
    m.castShadow = !q.glow; m.receiveShadow = !q.glow; sc.add(m);
    if (q.outline) sc.add(new THREE.Mesh(toCreasedNormals(base, Math.PI), ink(q.outline)));
  }
  const w = W * SS, h = H * SS, main = new THREE.WebGLRenderTarget(w, h, {type: THREE.HalfFloatType, depthTexture: new THREE.DepthTexture(w, h, THREE.UnsignedIntType)});
  r.setRenderTarget(main); r.render(sc, cam); r.setRenderTarget(null);
  // ambient occlusion and convex-edge highlight from depth
  const po = S.post ?? {}, U = {D: {value: main.depthTexture}, P: {value: cam.projectionMatrix}, Q: {value: cam.projectionMatrixInverse}, px: {value: new THREE.Vector2(1 / W, 1 / H)}, R: {value: po.ao_radius ?? .9}};
  const ao = rt(W, H); pass(ao, `uniform sampler2D D;uniform mat4 P,Q;uniform vec2 px;uniform float R;
   vec3 at(vec2 u){vec4 a=Q*vec4(vec3(u,texture2D(D,u).r)*2.-1.,1.);return a.xyz/a.w;}
   void main(){vec3 p=at(vUv);vec3 l=at(vUv-vec2(px.x,0)),r=at(vUv+vec2(px.x,0)),d=at(vUv-vec2(0,px.y)),u=at(vUv+vec2(0,px.y));
    vec3 dx=abs(l.z-p.z)<abs(r.z-p.z)?p-l:r-p,dy=abs(d.z-p.z)<abs(u.z-p.z)?p-d:u-p;vec3 n=normalize(cross(dx,dy));
    float o=0.,a0=fract(52.98*fract(dot(gl_FragCoord.xy,vec2(.0671,.00584))))*6.283;
    for(int i=0;i<24;i++){float t=(float(i)+.5)/24.,a=a0+float(i)*2.39996;vec2 q=vec2(cos(a),sin(a))*sqrt(t)*R*vec2(P[0][0],P[1][1])*.5/-p.z;
     vec3 v=at(vUv+q)-p;float L=length(v);o+=max(dot(n,v)/(L+1e-4)-.12,0.)*smoothstep(R*2.,R*.5,L);}
    float cv=p.z-(l.z+r.z+d.z+u.z)*.25,s=-p.z*px.x*.6;gl_FragColor=vec4(clamp(1.-o/24.*2.6,0.,1.),smoothstep(s*.15,s*.7,cv)*(1.-smoothstep(s*2.,s*6.,cv)),-p.z,1.);}`, U);
  const aob = rt(W, H); pass(aob, `uniform sampler2D T;uniform vec2 px;void main(){vec4 c=texture2D(T,vUv);float s=0.,w=0.;for(int x=-2;x<=2;x++)for(int y=-2;y<=2;y++){vec4 q=texture2D(T,vUv+vec2(x,y)*px);float k=exp(-abs(q.z-c.z)*3.);s+=q.x*k;w+=k;}gl_FragColor=vec4(s/w,c.y,c.z,1.);}`, {T: {value: ao.texture}, px: U.px});
  // glow from warm bright pixels, three widths
  const bw = W >> 2, bh = H >> 2, gl0 = rt(bw, bh); pass(gl0, `uniform sampler2D T;uniform vec2 px;void main(){vec3 s=vec3(0);for(int x=0;x<4;x++)for(int y=0;y<4;y++){vec3 c=min(texture2D(T,vUv+(vec2(x,y)-1.5)*px).rgb,4.);s+=c*smoothstep(.9,1.8,max(c.r,max(c.g,c.b)))*clamp((c.r-c.b)*2.,0.,1.);}gl_FragColor=vec4(s/16.,1.);}`, {T: {value: main.texture}, px: U.px});
  const blur = sg => { let a = gl0; for (const d of [[1 / bw, 0], [0, 1 / bh]]) { const t = rt(bw, bh); pass(t, `uniform sampler2D T;uniform vec2 d;void main(){vec3 s=vec3(0);float w=0.;for(int i=-24;i<=24;i++){float x=float(i)/10.,k=exp(-x*x*.5);s+=texture2D(T,vUv+d*x*${fl(sg)}).rgb*k;w+=k;}gl_FragColor=vec4(s/w,1.);}`, {T: {value: a.texture}, d: {value: new THREE.Vector2(...d)}}); a = t; } return {value: a.texture}; };
  const k = W / 1920;
  pass(null, `uniform sampler2D T,A,B1,B2,B3;uniform vec2 px;uniform vec3 sh;uniform float ao,ed,gw,sa,co,vi;
   void main(){vec3 c=vec3(0);for(int x=0;x<${SS};x++)for(int y=0;y<${SS};y++){vec3 q=texture2D(T,vUv+((vec2(x,y)+.5)/${fl(SS)}-.5)*px).rgb;c+=q/(1.+max(q.r,max(q.g,q.b)));}
    c/=${fl(SS * SS)};c/=max(1.-max(c.r,max(c.g,c.b)),.02);vec4 a=texture2D(A,vUv);c*=mix(vec3(1),mix(sh,vec3(1),a.x),ao);c*=1.+ed*a.y;
    c+=gw*(texture2D(B1,vUv).rgb*.35+texture2D(B2,vUv).rgb*.4+texture2D(B3,vUv).rgb*.5);
    c=toneMapping(c);c=sRGBTransferOETF(vec4(clamp(c,0.,1.),1.)).rgb;c=mix(c,c*c*(3.-2.*c),co);float l=dot(c,vec3(.33));c=l+(c-l)*sa;
    vec2 q=vUv*2.-1.;c*=1.-vi*clamp(dot(q*q,vec2(.6,.45))-.25,0.,1.);gl_FragColor=vec4(c,1.);}`,
    {T: {value: main.texture}, A: {value: aob.texture}, B1: blur(2 * k), B2: blur(6 * k), B3: blur(16 * k), px: U.px, sh: {value: lin(po.shadow ?? '#4a3a5c')}, ao: {value: po.ao ?? .8}, ed: {value: po.edges ?? .5}, gw: {value: po.glow ?? .6}, sa: {value: po.saturation ?? 1.15}, co: {value: po.contrast ?? .3}, vi: {value: po.vignette ?? .3}}, true);
  document.title = 'done';
}, e => { throw e; });
