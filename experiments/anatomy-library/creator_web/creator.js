import * as THREE from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';

const $=id=>document.getElementById(id), view=$('view'), loader=new GLTFLoader();
const renderer=new THREE.WebGLRenderer({antialias:true});
renderer.setPixelRatio(Math.min(devicePixelRatio,2));renderer.setClearColor(0x1d242d);
view.prepend(renderer.domElement);
const scene=new THREE.Scene(), camera=new THREE.PerspectiveCamera(37,1,.001,100);
scene.add(new THREE.HemisphereLight(0xe4edff,0x52483e,2.1));
for(const [position,intensity] of [[[3,4,5],2],[[-3,2,-4],1.2]]){
  const l=new THREE.DirectionalLight(0xfff0df,intensity);l.position.set(...position);scene.add(l);
}
let model=null, catalog={}, weights={}, recipe=null, lastBlob=null, neutral=false, wire=false, clay=false;
let yaw=0,pitch=.08,dist=4,target=new THREE.Vector3(0,1,0), bounds=null, requestId=0,timer=null;
const originals=new Map(), clayMaterial=new THREE.MeshStandardMaterial({color:0xc8bfb2,roughness:.85});
function resize(){const w=view.clientWidth,h=view.clientHeight;if(!w||!h)return;renderer.setSize(w,h,false);camera.aspect=w/h;camera.updateProjectionMatrix();draw()}
function draw(){camera.position.copy(target).add(new THREE.Vector3(Math.sin(yaw)*Math.cos(pitch),Math.sin(pitch),Math.cos(yaw)*Math.cos(pitch)).multiplyScalar(dist));camera.lookAt(target);renderer.render(scene,camera)}
new ResizeObserver(resize).observe(view);
function appearance(){if(!model)return;model.traverse(o=>{if(!o.isMesh)return;if(!originals.has(o))originals.set(o,o.material);o.material=clay?clayMaterial:originals.get(o);for(const m of [].concat(o.material))m.wireframe=wire;});draw()}
function disposeModel(){if(!model)return;scene.remove(model);model.traverse(o=>{if(o.isMesh){o.geometry.dispose();for(const m of [].concat(originals.get(o)||o.material)){for(const value of Object.values(m))if(value?.isTexture)value.dispose();m.dispose()}}});originals.clear()}
function setView(name){if(!bounds)return;const size=bounds.getSize(new THREE.Vector3()),center=bounds.getCenter(new THREE.Vector3());target.copy(center);dist=Math.max(size.x,size.y,size.z)*1.85;pitch=.04;yaw=name==='side'?Math.PI/2:name==='back'?Math.PI:0;if(name==='face'){target.y=bounds.max.y-size.y*.12;dist=size.y*.46}draw()}
let drag=null;
renderer.domElement.addEventListener('pointerdown',e=>{drag={x:e.clientX,y:e.clientY,pan:e.shiftKey||e.button===2};renderer.domElement.setPointerCapture(e.pointerId)});
renderer.domElement.addEventListener('pointermove',e=>{if(!drag)return;const dx=e.clientX-drag.x,dy=e.clientY-drag.y;if(drag.pan){const right=new THREE.Vector3().setFromMatrixColumn(camera.matrix,0);target.addScaledVector(right,-dx*dist*.001).addScaledVector(new THREE.Vector3(0,1,0),dy*dist*.001)}else{yaw-=dx*.008;pitch=Math.max(-1.4,Math.min(1.4,pitch+dy*.008))}drag.x=e.clientX;drag.y=e.clientY;draw()});
for(const ev of ['pointerup','pointercancel'])renderer.domElement.addEventListener(ev,()=>drag=null);
renderer.domElement.addEventListener('contextmenu',e=>e.preventDefault());
renderer.domElement.addEventListener('wheel',e=>{e.preventDefault();dist=Math.max(.05,Math.min(25,dist*Math.exp(e.deltaY*.001)));draw()},{passive:false});
document.querySelectorAll('[data-view]').forEach(b=>b.onclick=()=>setView(b.dataset.view));
$('wire').onclick=()=>{wire=!wire;appearance()};$('clay').onclick=()=>{clay=!clay;appearance()};

function current(){return catalog[$('anatomy').value]}
function option(value,label=value){const el=document.createElement('option');el.value=value;el.textContent=label;return el}
function refreshControls(){const root=$('controls');root.replaceChildren();const query=$('search').value.toLowerCase();const groups=new Map();for(const c of current().controls){if(!c.id.toLowerCase().includes(query))continue;const cat=c.category||'other';if(!groups.has(cat)){const details=document.createElement('details');details.open=groups.size<3||!!query;const summary=document.createElement('summary');summary.textContent=cat;details.append(summary);root.append(details);groups.set(cat,details)}
  const row=document.createElement('div');row.className='control';const label=document.createElement('label');label.textContent=c.id.replaceAll('_',' ')+(c.installed===false?' (not installed)':'');const slider=document.createElement('input');slider.type='range';slider.min=c.signed===false?0:-1;slider.max=1;slider.step=.01;slider.value=weights[c.id]||0;slider.disabled=c.installed===false;const output=document.createElement('span');output.textContent=Number(slider.value).toFixed(2);
  const reset=document.createElement('button');reset.textContent='×';reset.disabled=slider.disabled;
  function update(){weights[c.id]=Number(slider.value);if(!weights[c.id])delete weights[c.id];output.textContent=Number(slider.value).toFixed(2);neutral=false;schedule()}
  slider.oninput=update;reset.onclick=()=>{slider.value=0;update()};row.append(label,slider,output,reset);groups.get(cat).append(row);
}}
function schedule(){clearTimeout(timer);requestId++;$('glb').disabled=$('recipe').disabled=true;timer=setTimeout(()=>build(),250)}
async function build(imported=null, preset=null){clearTimeout(timer);const id=++requestId;const anatomy=$('anatomy').value;const payload=imported?{anatomy,recipe:imported}:{anatomy,preset:preset||'neutral',weights:neutral?{}:weights};$('status').textContent='Building geometry…';$('glb').disabled=$('recipe').disabled=true;
  try{const res=await fetch('/api/build',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(payload)});if(!res.ok)throw Error((await res.json()).error);const meta=JSON.parse(res.headers.get('X-Character-Metadata'));const blob=await res.blob();const gltf=await loader.parseAsync(await blob.arrayBuffer(),'');if(id!==requestId){gltf.scene.traverse(o=>{if(o.isMesh){o.geometry.dispose();for(const m of [].concat(o.material))m.dispose()}});return}
    const initial=!model||preset!==null||imported!==null;disposeModel();model=gltf.scene;scene.add(model);bounds=new THREE.Box3().setFromObject(model);if(initial)setView('front');appearance();if(!neutral){lastBlob=blob;recipe=meta.recipe;if(preset||imported){weights={...recipe.weights};refreshControls()}$('glb').disabled=$('recipe').disabled=false}
    const warnings=Object.values(meta.surface_quality).reduce((s,v)=>s+v.normal_flip_warnings+v.near_collapsed_faces,0);$('status').textContent=meta.triangles.toLocaleString()+' triangles · '+warnings+' local geometry warnings'+(neutral?' · neutral comparison':'')+'\nIntersection and artistic review not qualified.';
  }catch(e){if(id===requestId)$('status').textContent='Build rejected: '+e.message}
}
function selectAnatomy(){weights={};recipe=null;lastBlob=null;neutral=false;const p=$('preset');p.replaceChildren(...current().presets.map(v=>option(v)));refreshControls();build(null,'neutral')}
$('anatomy').onchange=selectAnatomy;$('search').oninput=refreshControls;
$('preset').onchange=()=>{weights={};neutral=false;build(null,$('preset').value)};
$('reset').onclick=()=>{weights={};neutral=false;$('preset').value='neutral';refreshControls();build()};
$('random').onclick=()=>{weights={};neutral=false;const available=current().controls.filter(c=>c.installed!==false&&!['expression','asym','bodyshapes','measure'].includes(c.category));for(let i=0;i<Math.min(6,available.length);i++){const c=available[Math.floor(Math.random()*available.length)];weights[c.id]=Math.round((c.signed===false?Math.random()*.25:(Math.random()-.5)*.5)*100)/100}refreshControls();build()};
$('compare').onclick=()=>{neutral=!neutral;$('compare').textContent=neutral?'Show character':'Compare neutral';build()};
function download(blob,name){const url=URL.createObjectURL(blob),a=document.createElement('a');a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000)}
$('glb').onclick=()=>{if(lastBlob&&!neutral)download(lastBlob,'character.glb')};
$('recipe').onclick=()=>{if(recipe&&!neutral)download(new Blob([JSON.stringify(recipe,null,2)],{type:'application/json'}),'character.recipe.json')};
$('import').onclick=()=>$('file').click();
$('file').onchange=async()=>{try{const file=$('file').files[0];if(!file)return;if(file.size>65536)throw Error('Recipe too large');const value=JSON.parse(await file.text());if(!catalog[value.anatomy])throw Error('Anatomy not installed');$('anatomy').value=value.anatomy;$('preset').replaceChildren(...current().presets.map(v=>option(v)));neutral=false;await build(value)}catch(e){$('status').textContent=e.message}finally{$('file').value=''}};
try{const response=await fetch('/api/discover');if(!response.ok)throw Error('Discovery failed');catalog=await response.json();$('anatomy').replaceChildren(...Object.keys(catalog).map(v=>option(v)));selectAnatomy()}catch(e){$('status').textContent=e.message}
