"""Self-contained HTML viewer (Three.js from a CDN, model embedded as base64 GLB)."""
from __future__ import annotations

import base64
from html import escape
from pathlib import Path

from .mesh import Mesh

TEMPLATE = """<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>{title} · MeshCraft</title>
<meta name="viewport" content="width=device-width,initial-scale=1">
<style>
html,body{{margin:0;height:100%;background:#24201c;color:#efe4c8;font:14px system-ui,sans-serif}}
#info{{position:fixed;left:14px;top:12px;pointer-events:none}}
#info b{{font-size:17px}} #info span{{opacity:.7}}
</style>
<script type="importmap">{{"imports":{{"three":"https://unpkg.com/three@0.170.0/build/three.module.js","three/addons/":"https://unpkg.com/three@0.170.0/examples/jsm/"}}}}</script>
</head><body>
<div id="info"><b>{title}</b><br><span>{tris} triangles · drag to orbit · scroll to zoom</span></div>
<script type="module">
import * as THREE from 'three';
import {{OrbitControls}} from 'three/addons/controls/OrbitControls.js';
import {{GLTFLoader}} from 'three/addons/loaders/GLTFLoader.js';
const r=new THREE.WebGLRenderer({{antialias:true}});r.setPixelRatio(devicePixelRatio);
r.setSize(innerWidth,innerHeight);document.body.appendChild(r.domElement);
const s=new THREE.Scene();s.background=new THREE.Color(0x24201c);
const c=new THREE.PerspectiveCamera(35,innerWidth/innerHeight,0.01,100);
s.add(new THREE.HemisphereLight(0xfff4e0,0x403020,1.6));
const d=new THREE.DirectionalLight(0xffffff,2.2);d.position.set(-2,3,3);s.add(d);
const g=new THREE.GridHelper(4,40,0x6a5a48,0x3a3028);s.add(g);
const o=new OrbitControls(c,r.domElement);o.enableDamping=true;
const clock=new THREE.Clock();let mixer=null;
const bin=Uint8Array.from(atob("{b64}"),ch=>ch.charCodeAt(0)).buffer;
new GLTFLoader().parse(bin,'',gl=>{{
  gl.scene.traverse(m=>{{if(m.isMesh){{m.material.vertexColors=true;}}}});
  s.add(gl.scene);
  if(gl.animations.length){{mixer=new THREE.AnimationMixer(gl.scene);mixer.clipAction(gl.animations[0]).play();}}
  const b=new THREE.Box3().setFromObject(gl.scene),z=b.getSize(new THREE.Vector3()),m=b.getCenter(new THREE.Vector3());
  o.target.copy(m);c.position.set(m.x+z.y*1.1,m.y+z.y*0.3,m.z+z.y*1.9);o.update();
}});
addEventListener('resize',()=>{{c.aspect=innerWidth/innerHeight;c.updateProjectionMatrix();r.setSize(innerWidth,innerHeight);}});
(function f(){{requestAnimationFrame(f);if(mixer)mixer.update(clock.getDelta());o.update();r.render(s,c);}})();
</script></body></html>
"""


def html(m: Mesh, path, title="model", *, glb=None) -> Path:
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    b64 = base64.b64encode(m.to_glb() if glb is None else glb).decode()
    path.write_text(TEMPLATE.format(title=escape(str(title)), tris=f"{len(m.f):,}", b64=b64), encoding="utf-8")
    return path
