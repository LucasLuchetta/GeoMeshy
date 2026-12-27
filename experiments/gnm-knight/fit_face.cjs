// Fits Google GNM to one face picture on the CPU, using the solver of a local github.com/super3/photohuman checkout.
// usage: node fit_face.cjs <photohuman checkout> <face.png> <fit.json>   (needs Playwright; nothing is uploaded)
const {chromium}=require('playwright'),http=require('http'),fs=require('fs'),path=require('path');
const root=path.resolve(process.argv[2]),img=path.resolve(process.argv[3]),out=path.resolve(process.argv[4]);
const mt={'.js':'text/javascript','.mjs':'text/javascript','.wasm':'application/wasm','.json':'application/json','.png':'image/png'};
const srv=http.createServer((q,r)=>{const p=path.normalize(q.url.split('?')[0]);if(p=='/blank.html'){r.setHeader('content-type','text/html');return r.end('<!doctype html>')}
 const f=p=='/input.png'?img:path.join(root,p);if(!fs.existsSync(f)||fs.statSync(f).isDirectory()){r.statusCode=404;return r.end()}
 r.setHeader('content-type',mt[path.extname(f)]||'application/octet-stream');fs.createReadStream(f).pipe(r)});
srv.listen(8124,async()=>{const b=await chromium.launch({args:['--disable-gpu']});
 try{const pg=await b.newPage();await pg.goto('http://localhost:8124/blank.html');
 const o=await pg.evaluate(async()=>{const D=await import('/src/photo/detect.js'),P=await import('/src/photo/person.js'),F=await import('/src/photo/fit.js');
  const base='http://localhost:8124/assets/',photo=await P.readPhoto(await(await fetch('/input.png')).blob());
  const faces=await D.run('find',photo,null,{base});const f=await D.run('fit',photo,faces[0],{base});const B=await F.body(base),g=B.a.rGeo,tris={};
  for(const k of Object.keys(B.a))if(k.startsWith('idx_'))tris[k]=Array.from(B.a[k],i=>g[i]);
  return{n:faces.length,yaw:f.yaw,pitch:f.pitch,errorPx:f.errorPx,faceSize:f.faceSize,size:f.size,K:Array.from(f.K),eyes:f.eyes,lm:Array.from(f.lm2d),posed:Array.from(f.posed),base:Array.from(f.base),h2g:Array.from(B.a.headToGeo),tris}});
 fs.writeFileSync(out,JSON.stringify(o));console.log({n:o.n,yaw:o.yaw,pitch:o.pitch,err:o.errorPx,size:o.size,fs:o.faceSize,K:o.K,eyes:o.eyes,p0:o.posed.slice(0,3)});
 }catch(e){console.log('ERR',e.message)}finally{await b.close();srv.close()}});
