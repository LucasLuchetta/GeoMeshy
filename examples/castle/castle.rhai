// Castle at dusk: a full scene rebuilt from one game screenshot.
// Everything is in this file: camera recovery, models, painted ground, plants,
// materials and lights. Render it with:
//   geomeshy beauty examples/castle/castle.rhai -o out/castle.png --device gpu

const TITLE = "Castle at dusk";
const STYLE = "toon";
const VIEWS = ["three_quarter"];

// 1. Camera: known courtyard points and the pixels where the screenshot shows them.
const CAM = camera_fit([
  [-16,0,-11.93, 672,112], [16,0,-11.93, 1205,112], [-16,0,11.93, 683,508], [16,0,11.93, 1500,508],
  [-16,0,0, 683,285], [16,0,0, 1335,285], [0,0,-11.93, 935,112], [0,0,11.93, 1050,508],
  [0,0,0, 995,285], [0,14,0, 1040,62]], [1582,560]);

// 2. Props: pixels picked on the screenshot, turned into ground positions.
const LOGS = on_ground(CAM, [[702, 112], [1172, 114], [662, 134], [662, 190], [664, 437], [1234, 160], [1268, 206], [1387, 380], [1437, 442]]);
const HAY = on_ground(CAM, [[816, 114], [663, 155], [1214, 133], [1476, 497]]);
const SPEARS = on_ground(CAM, [[749, 110], [1078, 110], [1122, 110]]);
const RUBBLE = on_ground(CAM, [[692, 153], [1190, 201], [1222, 185], [845, 157], [768, 400], [703, 476], [1340, 420], [1436, 495], [1205, 452]]);
const WOOD = on_ground(CAM, [[846, 137], [805, 155], [760, 453], [874, 486], [1222, 446], [1272, 357], [1352, 438]]);
const TUFT = on_ground(CAM, [[700, 131], [742, 138], [783, 136], [724, 218], [714, 378], [699, 452], [819, 485], [890, 472], [904, 448], [1186, 170], [1135, 130], [1333, 404], [1192, 463], [1360, 495], [735, 330], [1300, 300]]);
const STAKES = on_ground(CAM, [[770, 166], [779, 170], [770, 207], [1128, 167], [1158, 208], [792, 358], [800, 422], [818, 429], [903, 430], [1184, 428], [1247, 355], [1274, 422]]);
const BOULDER = on_ground(CAM, [[151, 114], [262, 92], [347, 132], [295, 67], [73, 38], [1146, 37], [1442, 142], [560, 612], [300, 600], [40, 470], [420, 470]]);
const CROSS = on_ground(CAM, [[373, 25], [402, 46], [417, 65], [463, 26], [487, 45]]);
const TOMB = on_ground(CAM, [[403, 26], [435, 27], [492, 27], [363, 45], [430, 43], [458, 46], [361, 67], [387, 65], [457, 66], [480, 64]]);
const TREE = on_ground(CAM, [[312, 38]]);
const GHOUL = on_ground(CAM, [[47, 187], [60, 209], [95, 236], [13, 242], [8, 268]]);
const PW = on_ground(CAM, [[692, 286], [703, 286], [715, 286], [748, 286], [762, 286], [777, 286], [793, 286], [808, 286], [841, 286], [873, 286]]);
const PE = on_ground(CAM, [[1103, 286], [1138, 286], [1168, 286], [1182, 286], [1196, 286], [1211, 286], [1225, 286], [1240, 286], [1266, 286], [1280, 286], [1295, 286], [1310, 286], [1325, 286]]);
const PN = on_ground(CAM, [[932, 119], [932, 127], [932, 136], [932, 150], [932, 159], [932, 172], [932, 184]]);
const PS = on_ground(CAM, [[1018, 364], [1022, 387], [1036, 411], [1040, 424], [1044, 438], [1048, 452], [1052, 466], [1060, 492]]);
const HOUSE1 = on_ground(CAM, [[1322, 22]]);
const WELL = on_ground(CAM, [[1408, 34]]);
const HOUSE2 = on_ground(CAM, [[1500, 42]]);
const FENCE = on_ground(CAM, [[1345, 55], [1418, 66]]);

const GRAVES = on_ground(CAM, [[420,45]])[0];
const RUINS = on_ground(CAM, [[1410,40]])[0];
const PLAZA = on_ground(CAM, [[778,178],[935,176],[1115,172],[1152,192],[1172,230],[1200,300],[1250,362],[1262,415],[1235,436],[1040,436],[815,432],[797,400],[790,310],[784,245]]);
const ROADS = [[[-74,0.9],[-17,0.55]], [[17,0.55],[52,0.7]], [[-0.4,-13],[-0.2,-22],[-2,-46]], [[1.3,13],[1.5,24]]];
const TRAILS = [on_ground(CAM, [[150,272],[200,200],[262,150],[340,105],[430,68]]), on_ground(CAM, [[1385,40],[1490,92],[1582,140],[1700,200]])];
const COURT = [0,0,16.6,12.6];
const COURT_PATHS = [[[-16.6,0.55],[-4,0.55]], [[4,0.55],[16.6,0.55]], [[-0.44,-12.6],[-0.3,-4]], [[-0.2,4],[1.3,12.6]]];
fn flowers_at(px, radius, n) { let p = on_ground(global::CAM, [px])[0]; [p[0], p[1], radius, n] }
fn braziers(y) { let n = global::PN[0][0]; let s = global::PS[7][0]; let o = [];
  for k in [-1.72,1.72] { o += [[n+k,y,-12.65],[s+k,y,12.65],[-16.65,y,k],[16.65,y,k]]; } o }
fn gate_lamps(y) { let n = global::PN[0][0]; let s = global::PS[7][0]; let o = [];
  for k in [-1.7,1.7] { o += [[n,y,-12.65+k],[s,y,12.65+k],[-16.65+k,y,0],[16.65+k,y,0]]; } o }

// 3. Look: read by `geomeshy beauty` (docs/scene.md).
const EDGE = [[1.1,4],[0.35,1]];
const ROUGH = [[0.10,2],[0.05,1]];
const SCENE = #{
  size: [1920, 810],
  camera: CAM + #{ frame: [0,-27,1582,640] },
  ground: #{ area: [-74,52,-46,24], color: "#3d6b5c", bumps: 0.07, layers: [
    // night grass; zone 1 grows grass
    #{ color:"#4a7a62", noise:4, above:0.28, alpha:0.8, zone:1 }, #{ rect:[0,0,99,99], zone:1 },
    #{ color:"#335e57", noise:4, seed:21, above:0.55, alpha:0.8 }, #{ color:"#5b8a60", noise:2, above:1.15, alpha:0.6 },
    // graveyard and ruins
    #{ color:"#28483f", ellipses:[GRAVES], size:[9.5,5.2], wobble:[[0.35,2]], seed:3, grow:0.35, zone:0 }, #{ color:"#45545a", ellipses:[GRAVES], size:[9.5,5.2], wobble:[[0.35,2]], seed:3 },
    #{ color:"#28483f", ellipses:[RUINS], size:[10.5,5], wobble:[[0.35,2]], seed:4, grow:0.35, zone:0 }, #{ color:"#45545a", ellipses:[RUINS], size:[10.5,5], wobble:[[0.35,2]], seed:4 },
    // pale patches under the creatures
    #{ color:"#55776c", ellipses:GHOUL, size:[2.7,2.2], wobble:[[0.1,1]], grow:0.35, zone:0 }, #{ color:"#86a193", ellipses:GHOUL, size:[2.7,2.2], wobble:[[0.1,1]] },
    // mauve dirt around the walls and along the roads: dark rim first, then the fill
    #{ color:"#264239", rect:[0,0,17.3,13.3], grow:4.95, wobble:EDGE, seed:9, zone:0 }, #{ color:"#264239", paths:ROADS, width:1.5, grow:0.33, wobble:ROUGH, seed:5, zone:0 }, #{ color:"#264239", paths:TRAILS, width:1.15, grow:0.33, wobble:ROUGH, seed:5, zone:0 },
    #{ color:"#6d5a5c", rect:[0,0,17.3,13.3], grow:4.6, wobble:EDGE, seed:9, lift:-0.14, zone:2 }, #{ color:"#7a6462", noise:2, seed:6, above:0.44, zones:[2], alpha:0.9 },
    #{ color:"#8d7674", paths:ROADS, width:1.5, wobble:ROUGH, seed:5, lift:-0.14, zone:2 }, #{ color:"#8d7674", paths:TRAILS, width:1.15, wobble:ROUGH, seed:5, lift:-0.14, zone:2 },
    #{ color:"#9c8580", paths:ROADS, width:0.95, wobble:[[0.3,2]], seed:8, alpha:0.8 }, #{ color:"#594447", spots:6, wobble:[[0.06,1]], zones:[2], alpha:0.75, lift:-0.19 },
    // courtyard; zone 3 grows warm grass
    #{ color:"#8a6b41", rect:COURT, lift:0, zone:3 }, #{ color:"#9a7a4c", noise:2, seed:11, above:0.24, within:COURT }, #{ color:"#6f7c33", noise:3, seed:12, above:0.55, within:COURT }, #{ color:"#869039", noise:3, seed:12, above:1.05, within:COURT }, #{ color:"#74552f", noise:4, seed:13, above:1.0, within:COURT },
    #{ color:"#4f321f", poly:PLAZA, wobble:[[0.1,2],[0.05,0.5]], seed:14, grow:0.13, zone:4 }, #{ color:"#b98f66", poly:PLAZA, wobble:[[0.1,2],[0.05,0.5]], seed:14, lift:0.12, zone:5 },
    #{ color:"#c9a078", noise:2, seed:15, above:0.14, zones:[5] }, #{ color:"#ab8059", noise:4, seed:16, above:0.84, zones:[5] },
    #{ color:"#8f6a48", paths:COURT_PATHS, width:1.05, wobble:[[0.18,0.8]], seed:17, grow:0.12, within:COURT, alpha:0.6 }, #{ color:"#d3ab80", paths:COURT_PATHS, width:1.05, wobble:[[0.18,0.8]], seed:17, within:COURT, lift:0.10, zone:4 },
    #{ color:"#d2a87c", ellipses:[[0,0]], size:[5,5], wobble:[[0.05,1]], lift:0.10, zone:4 }, #{ color:"#ddb68a", ellipses:[[0,0]], size:[4.3,4.3], wobble:[[0.12,1]] },
    #{ color:"#8a6444", ring:[0,0,5], width:0.045, dashes:30, soft:0.02 }
  ] },
  scatter: [
    #{ kind:"grass", zones:[1], count:6500, size:[0.25,0.6], color:[0.10,0.27,0.15] },
    #{ kind:"grass", zones:[3], count:1300, size:[0.2,0.5], color:[0.30,0.36,0.08] },
    #{ kind:"pebbles", zones:[2,3,4,5], count:1000, size:[0.05,0.15], color:[0.30,0.27,0.26] },
    #{ kind:"flowers", size:[0.10,0.17], color:[0.8,0.86,0.95], at:[flowers_at([95,135],4.2,60), flowers_at([190,495],2.8,75), flowers_at([5,378],2,30), flowers_at([160,520],2,25), flowers_at([130,100],3.5,40), flowers_at([330,470],2,18)] }
  ],
  materials: #{
    "default": #{ roughness:0.8, grain:0.3, outline:0.03 },
    pedra: #{ tint:[1.45,1.36,1.46], roughness:0.85, outline:0.032 }, rocha: #{ tint:[1.35,1.3,1.4], outline:0.035 },
    telha: #{ tint:[0.7,1.25,2.0], roughness:0.5 }, ouro: #{ tint:[1.5,1.4,1.2], roughness:0.35, metal:0.35, grain:0.1, bump:0.1 },
    madeira: #{ tint:[1.9,1.7,1.5], roughness:0.7, grain:0.45, grain_scale:4 }, casca: #{ grain:0.5, grain_scale:5, bump:1 },
    ferro: #{ roughness:0.45, metal:0.4 }, metal: #{ roughness:0.3, metal:0.6 }, pano: #{ tint:[1.5,1.4,1.6], outline:0, bump:0.1, crease:180 },
    feno: #{ grain:0.6, grain_scale:9, bump:1 }, capim: #{ outline:0 }, terra: #{ outline:0 }, agua: #{ roughness:0.1, outline:0 }, bicho: #{ tint:[2.2,2.4,2.3], crease:180 }, reboco: #{ tint:[1.0,0.98,1.0], outline:0.04 },
    vidro: #{ glow:2.4 }, chama: #{ glow:2.6 }, brasa: #{ glow:6 }, olho: #{ glow:6 }
  },
  sky: #{ color:[0.13,0.22,0.42], power:2.1 },
  lights: [
    #{ kind:"sun", at:[-10,30,-14], color:[0.42,0.58,1], power:1.25, radius:48 },
    #{ kind:"spot", at:[-15,27,19], target:[1.5,0,-0.5], angle:62, blend:0.75, color:[1,0.64,0.36], power:5000, softness:5 },
    #{ kind:"point", at:[[0,3.2,7.5]], color:[1,0.62,0.3], power:22 },
    #{ kind:"point", at:braziers(5.7), color:[1,0.42,0.12], power:13 },
    #{ kind:"point", at:gate_lamps(2.7), color:[1,0.6,0.25], power:5 },
    #{ kind:"point", at:[[-1.0,2.1,4.5],[1.0,2.1,4.5]], color:[1,0.6,0.25], power:3 },
    #{ kind:"point", at:[[HOUSE2[0][0],0.8,HOUSE2[0][1]]], color:[1,0.35,0.08], power:5 }
  ],
  post: #{ exposure:1.25, ao:0.8, ao_radius:0.9, shadow:"#4a3a5c", edges:0.35, glow:0.7, contrast:0.5, saturation:1.22, vignette:0.4 }
};


// bloco com quina chanfrada, centrado na origem
fn cb(w,h,d,b,c){
  let e=[w/2.0,h/2.0,d/2.0]; let v=[];
  for sx in [-1.0,1.0]{for sy in [-1.0,1.0]{for sz in [-1.0,1.0]{
    let s=[sx,sy,sz];
    for a in 0..3 { let p=[]; for k in 0..3 { p.push(if k==a {s[k]*e[k]} else {s[k]*(e[k]-b)}); } v.push(p); }
  }}}
  let st=[4,2,1]; let f=[];
  for a in 0..3 { let o=(a+1)%3; let q=(a+2)%3;
    for s in 0..2 { let i=s*st[a]; let A=i*3+a; let B=(i+st[o])*3+a; let D=(i+st[q])*3+a; let E=(i+st[o]+st[q])*3+a;
      f.push([A,B,E]); f.push([A,E,D]); }
    for s in 0..2 { for t in 0..2 { let i=s*st[o]+t*st[q]; let j=i+st[a];
      f.push([i*3+o,j*3+o,j*3+q]); f.push([i*3+o,j*3+q,i*3+q]); } }
  }
  for i in 0..8 { f.push([i*3,i*3+1,i*3+2]); }
  mesh(v,f,c).outward()
}
fn pedra(r){ let k=r.range(-0.05,0.05); let w=r.range(0.0,0.035); [0.56+k+w,0.535+k,0.54+k-w*0.4] }
fn madeira(r){ let k=r.range(-0.05,0.07); [0.40+k*1.4,0.235+k,0.125+k*0.6] }

// anel de blocos soltos sobre um tambor
fn anel(r0,r1,y0,y1,fil,cheio,r){
  let o=[]; let h=(y1-y0)/fil;
  for i in 0..fil { let ra=lerp(r0,r1,(i+0.5)/fil); let n=(ra*6.283/1.02).to_int(); let off=r.range(0.0,360.0);
    let tilt=degrees(atan2(r0-r1,y1-y0));
    for j in 0..n { if r.f()<cheio { let w=6.283*ra/n;
      o.push(cb(w*r.range(0.80,0.97),h*r.range(0.82,0.95),0.26,0.055,pedra(r)).rotate("x",-tilt)
        .move(0,y0+h*(i+0.5),ra-0.045+r.range(0.0,0.035)).rotate("y",off+j*360.0/n)); } } }
  join(o)
}
fn ameias(ra,y,n,w,h,t,r){ let o=[];
  for j in 0..n { o.push(cb(w,h,t,0.07,pedra(r)).move(0,y+h/2,ra).rotate("y",(j+0.5)*360.0/n+r.range(-1.5,1.5)));
    o.push(cb(w*1.12,0.13,t*1.2,0.04,[0.66,0.63,0.62]).move(0,y+h+0.03,ra).rotate("y",(j+0.5)*360.0/n)); }
  join(o) }

// telhado: perfil em sino, telhas em fileiras
fn telhado(R,H,fil,r){
  let o=[]; let pr=[]; let N=fil;
  for i in 0..(N+1) { let t=i*1.0/N; pr.push([R*((1.0-t)*0.80+0.20*(1.0-t)**3.0)+0.03, H*t]); }
  let miolo=[]; for p in pr { miolo.push([fmax(p[0]-0.07,0.01),p[1]]); }
  o.push(lathe(miolo,32,hx(0x123a86)).named("telha"));
  let ts=[];
  for i in 0..(N-1) { let a=pr[i]; let b=pr[i+1]; let rm=(a[0]+b[0])/2; let L=hypot(a[0]-b[0],b[1]-a[1]);
    let th=degrees(atan2(a[0]-b[0],b[1]-a[1])); let n=fmax(7.0,(6.283*a[0]/0.40)).to_int(); let w=6.283*a[0]/n;
    for j in 0..n { let k=r.range(-0.035,0.05);
      ts.push(cb(w*0.97,L*1.32,0.085,0.03,[0.055+k*0.5,0.20+k,0.60+k*1.9]).rotate("x",-th-4.0+r.range(-2.0,2.0))
        .move(0,(a[1]+b[1])/2-L*0.12,rm+0.03).rotate("y",(j+(i%2)*0.5)*360.0/n)); } }
  o.push(join(ts).named("telha"));
  o.push(torus(R+0.02,0.075,40,8,hx(0xe0a62c)).move(0,-0.03,0).named("ouro"));
  o.push(lathe([[0.0,-0.35],[0.16,-0.3],[0.12,-0.12],[0.2,-0.06],[0.2,0.0],[0.1,0.06],[0.21,0.2],[0.24,0.34],[0.19,0.48],[0.07,0.56],[0.05,0.8],[0.0,1.05]],16,hx(0xe8b13a)).scale(0.5+R*0.2).move(0,H*0.97,0).named("ouro"));
  join(o)
}
fn arco(w,h,d,c){ // porta/janela em arco (solido), base em y=0
  let v=[];let f=[];let n=14; let pts=[[-w/2.0,0.0],[w/2.0,0.0]];
  for i in 0..(n+1){ let a=PI()*i/n; pts.push([w/2.0*cos(a),h-w/2.0+w*0.62*sin(a)]); }
  let m=pts.len();
  for z in [d/2.0,-d/2.0]{ for p in pts { v.push([p[0],p[1],z]); } }
  for i in 1..(m-1){ f.push([0,i,i+1]); f.push([m,m+i+1,m+i]); }
  for i in 0..m { let j=(i+1)%m; f.push([i,m+i,m+j]); f.push([i,m+j,j]); }
  mesh(v,f,c)
}
fn aduelas(w,h,d,t,r){ // moldura de pedras do arco
  let o=[]; let n=7; let cy=h-w/2.0;
  for i in 0..n { let a=180.0*(i+0.5)/n; let ar=radians(a); let R=w/2.0+t/2.0;
    o.push(cb(t*(if i==3 {1.35}else{1.0}),3.1416*R/n*1.02,d*(if i==3 {1.2}else{1.0}),0.05,[0.68+r.range(-0.04,0.04),0.65,0.63]).rotate("z",a).move(R*cos(ar),cy+(w*0.62+t/2)*sin(ar),0)); }
  let k=fmax(1.0,(cy/0.42)).to_int();
  for s in [-1,1]{ for i in 0..k { o.push(cb(t*r.range(0.95,1.2),cy/k*0.97,d,0.05,[0.66+r.range(-0.05,0.04),0.63,0.61]).move(s*(w/2.0+t/2.0),cy/k*(i+0.5),0)); } }
  join(o).named("pedra") }
fn janela(w,h,r){ let o=[arco(w,h,0.1,hx(0xffd27a)).named("vidro"),aduelas(w,h,0.24,0.16,r)];
  o.push(box(0.045,h,0.05,hx(0x3a2a22)).move(0,h/2,0.07).named("ferro"));
  o.push(box(w,0.045,0.05,hx(0x3a2a22)).move(0,h*0.5,0.07).named("ferro"));
  o.push(cb(w+0.5,0.13,0.36,0.04,[0.68,0.65,0.63]).move(0,-0.05,0.03).named("pedra")); join(o) }
fn porta(w,h,r){ let o=[arco(w,h,0.12,hx(0x2c180e)).named("madeira"),aduelas(w,h,0.42,0.3,r)]; let n=5;
  for i in 0..n { let x=-w/2.0+w/n*(i+0.5); let hh=h-w/2.0+w*0.62*sin(acos(x/(w/2.0)))-0.05;
    o.push(cb(w/n*0.94,hh,0.1,0.02,madeira(r)).move(x,hh/2,0.08).named("madeira")); }
  for y in [0.25,0.66]{ o.push(cb(w*0.96,0.1,0.06,0.015,hx(0x35343c)).move(0,h*y,0.16).named("ferro"));
    for i in 0..n { o.push(sphere(0.04,8,6,hx(0x8a8890)).move(-w/2.0+w/n*(i+0.5),h*y,0.2).named("ferro")); } }
  o.push(torus(0.09,0.022,14,6,hx(0xd9a441)).rotate("x",90).move(w*0.2,h*0.46,0.2).named("ouro")); join(o) }

fn castelo(r){
  let o=[]; let M=[0.47,0.45,0.465];
  o.push(lathe([[3.75,0],[3.7,0.35],[3.3,0.9],[2.95,2.2],[2.72,4.2],[2.72,5.7],[2.95,6.0],[2.95,6.25],[0,6.25]],56,M).named("pedra"));
  o.push(anel(3.72,3.26,0.08,0.95,2,1.0,r).named("pedra"));
  o.push(anel(3.24,2.95,0.98,2.2,3,0.62,r).named("pedra"));
  o.push(anel(2.95,2.72,2.2,4.2,5,0.42,r).named("pedra"));
  o.push(anel(2.72,2.72,4.2,5.6,3,0.5,r).named("pedra"));
  o.push(torus(2.92,0.12,56,8,hx(0xe0a62c)).move(0,5.85,0).named("ouro"));
  o.push(ameias(2.82,6.2,16,0.74,0.62,0.36,r).named("pedra"));
  o.push(cylinder(2.1,3.0,40,M).move(0,6.2,0).named("pedra"));
  o.push(anel(2.1,2.1,6.3,8.9,5,0.55,r).named("pedra"));
  o.push(torus(2.2,0.14,48,8,[0.62,0.6,0.6]).move(0,9.0,0).named("pedra"));
  o.push(telhado(2.75,5.6,15,r).move(0,9.0,0));
  // bandeira vermelha
  o.push(cylinder(0.04,1.7,8,hx(0x5b3a22)).move(0,14.6,0).named("madeira"));
  let fv=[];let ff=[]; for i in 0..13 { let t=i/12.0; for s in [0.0,1.0]{ fv.push([0.04+t*1.35,15.5+(s-0.5)*0.8*(1.0-t*0.75)+0.05*sin(t*7.0),0.13*sin(t*8.0)]); } }
  for i in 0..12 { let a=i*2; ff.push([a,a+2,a+3]); ff.push([a,a+3,a+1]); }
  o.push(mesh(fv,ff,hx(0xc4202c)).named("pano"));
  // quatro torretas
  for a in [38,142,218,322]{ let t=[];
    t.push(lathe([[0,-0.55],[0.12,-0.5],[0.3,-0.2],[0.42,0.0],[0.95,0.95],[0.92,1.1],[0.92,3.7],[1.05,3.85],[1.05,4.0]],28,M).named("pedra"));
    t.push(anel(0.92,0.92,1.15,3.6,5,0.55,r).named("pedra"));
    t.push(torus(0.97,0.08,28,8,hx(0xe0a62c)).move(0,1.08,0).named("ouro"));
    t.push(janela(0.36,0.85,r).move(0,2.1,0.93)); 
    t.push(telhado(1.2,2.9,9,r).move(0,4.0,0));
    o.push(join(t).move(0,3.35,2.75).rotate("y",a)); }
  // contrafortes
  for a in [32,88,148,212,272,328]{ let t=[]; let n=6;
    for i in 0..n { let k=i*1.0/n; t.push(cb(1.0-k*0.25,0.62,1.25-k*0.85,0.1,pedra(r)).move(r.range(-0.02,0.02),0.3+i*0.56,3.35-k*0.55)); }
    t.push(cb(0.72,0.5,0.55,0.16,[0.66,0.63,0.62]).rotate("x",30).move(0,3.55,2.85));
    o.push(join(t).rotate("y",a).named("pedra")); }
  // entrada
  o.push(cb(2.7,2.9,1.0,0.12,M).move(0,1.3,3.25).named("pedra"));
  o.push(porta(1.45,2.05,r).move(0,0.42,3.78));
  o.push(cb(3.1,0.22,1.7,0.07,[0.62,0.6,0.59]).move(0,0.1,4.3).named("pedra"));
  o.push(cb(2.5,0.22,1.1,0.07,[0.68,0.65,0.63]).move(0,0.3,4.15).named("pedra"));
  for s in [-1,1]{ o.push(lanterna().move(s*1.12,2.1,3.98)); }
  o.push(janela(0.7,1.35,r).rotate("x",-5).move(0,3.75,2.82));
  o.push(janela(0.55,1.1,r).move(0,7.25,2.13));
  for a in [-70,70,180]{ o.push(janela(0.5,1.05,r).move(0,7.25,2.13).rotate("y",a)); }
  for a in [-62,62]{ o.push(janela(0.55,1.1,r).rotate("x",-5).move(0,3.6,2.86).rotate("y",a)); }
  // estandartes azuis
  for a in [-88,88]{ let e=[]; let v=[];let f=[]; for i in 0..13 { let t=i/12.0; let z=0.07*sin(t*9.0);
      v.push([-0.5,-t*3.0,z]);v.push([0.0,-t*3.0-(if i==12 {0.45}else{0.0}),z+0.06]);v.push([0.5,-t*3.0,z]); }
    for i in 0..12 { let q=i*3; for k in 0..2 { f.push([q+k,q+k+3,q+k+4]); f.push([q+k,q+k+4,q+k+1]); } }
    e.push(mesh(v,f,hx(0x1b55c4)).named("pano"));
    e.push(cylinder(0.05,1.3,8,hx(0xe0a62c)).move(0,-0.65,0).rotate("z",90).move(0,0.02,0).named("ouro"));
    e.push(cb(0.4,0.4,0.05,0.02,hx(0xf0bf45)).rotate("z",45).move(0,-1.2,0.12).named("ouro"));
    o.push(join(e).move(0,5.5,3.12).rotate("y",a)); }
  join(o)
}
fn lanterna(){ join([cb(0.2,0.3,0.2,0.03,hx(0xffb545)).named("vidro"),cone(0.2,0.18,6,hx(0x33323a)).move(0,0.15,0).named("ferro"),
  cb(0.24,0.06,0.24,0.02,hx(0x33323a)).move(0,-0.17,0).named("ferro"),box(0.05,0.05,0.35,hx(0x33323a)).move(0,0.34,-0.12).named("ferro")]) }
fn chama(){ let o=[];
  for q in [[0,0,1.0,0],[0.17,0.06,0.62,1],[-0.15,0.1,0.55,1],[0.02,-0.17,0.6,1]]{ let k=q[2];
    let c=if q[3]==0 {[1.0,0.42,0.10]} else {[1.0,0.27,0.05]};
    o.push(lathe([[0,0],[0.17,0.05],[0.27,0.22],[0.25,0.42],[0.16,0.68],[0.07,0.95],[0,1.22]],14,c)
      .map_vertices(|p| vec3(p.x+0.10*p.y*p.y*sin(p.y*5.0),p.y,p.z+0.05*sin(p.y*6.0))).scale(k,k,k).move(q[0],0,q[1])); }
  o.push(lathe([[0,0.02],[0.15,0.1],[0.16,0.25],[0.08,0.5],[0,0.7]],12,[1.0,0.72,0.30]).move(0,0,0.16));
  join(o).glowing().named("chama") }

fn torre(R,H,n,r){ let M=[0.47,0.45,0.465];
  join([lathe([[R*1.16,0],[R*1.12,0.3],[R,0.6],[R,H-0.5],[R*1.2,H-0.15],[R*1.2,H],[0,H]],32,M),
    anel(R*1.14,R*1.03,0.05,0.62,1,1.0,r),anel(R,R,0.65,H-0.55,((H-1.1)/0.46).to_int(),0.6,r),
    ameias(R*1.1,H-0.02,n,R*6.6/n*0.64,0.52,0.3,r)]).named("pedra") }
fn braseiro(r){ join([torre(0.88,3.7,8,r),
  lathe([[0.1,0],[0.14,0.25],[0.42,0.45],[0.55,0.72],[0.48,0.74],[0.3,0.55],[0,0.5]],16,hx(0x2e2c34)).move(0,3.65,0).named("ferro"),
  torus(0.53,0.05,20,6,hx(0x6a5a48)).move(0,4.38,0).named("ferro"),chama().scale(1.15).move(0,4.22,0)]) }

// trecho de muralha: x0..x1, face externa em -z, centrado em z=0
fn muro(x0,x1,r){ let L=x1-x0; let H=2.7; let T=1.35; let o=[]; let M=[0.45,0.43,0.45]; let cx=(x0+x1)/2.0;
  o.push(box(L,H,T,M).move(cx,H/2,0));
  for s in [-1,1]{ let z=s*T/2;
    let nb=(L/1.5).to_int(); for j in 0..nb { let w=L/nb; o.push(cb(w*0.97,0.5,0.34,0.09,pedra(r)).move(x0+w*(j+0.5),0.22,z)); }
    for i in 0..4 { let x=x0; while x<x1-0.3 { let w=fmin(r.range(0.7,1.35),x1-x); if r.f()<0.58 { o.push(cb(w*0.95,0.44,0.2,0.05,pedra(r)).move(x+w/2,0.72+i*0.48,z-s*0.05+s*r.range(0.0,0.04))); } x+=w; } }
    let nc=(L/1.25).to_int(); for j in 0..nc { let w=L/nc; o.push(cb(w*0.98,0.2,0.36,0.05,[0.63+r.range(-0.03,0.03),0.605,0.6]).move(x0+w*(j+0.5),H+0.02,z)); } }
  let np=(L/0.95).to_int(); for j in 0..np { let w=L/np; o.push(cb(w*0.95,0.1,T*0.72,0.03,pedra(r)).move(x0+w*(j+0.5),H+0.03,0)); }
  let nm=(L/1.42).to_int(); for j in 0..nm { let w=L/nm; let h=0.74+r.range(-0.03,0.03); let x=x0+w*(j+0.5);
    o.push(cb(w*0.64,h,0.42,0.08,pedra(r)).rotate("y",r.range(-2.0,2.0)).move(x,H+0.1+h/2,-T/2+0.06));
    o.push(cb(w*0.72,0.14,0.52,0.045,[0.67,0.64,0.63]).move(x,H+0.14+h,-T/2+0.06)); }
  join(o).named("pedra") }
fn portao(r){ let o=[];
  for s in [-1,1]{ o.push(braseiro(r).move(s*1.72,0,0)); }
  o.push(box(2.6,3.1,1.3,[0.47,0.45,0.465]).move(0,1.55,0).named("pedra"));
  for x in [-0.62,0.0,0.62]{ for z in [-0.6,0.6]{ o.push(cb(0.4,0.42,0.36,0.06,pedra(r)).move(x,3.3,z).named("pedra")); } }
  o.push(porta(1.4,2.2,r).move(0,0.05,0.7)); o.push(porta(1.4,2.2,r).rotate("y",180).move(0,0.05,-0.7));
  o.push(lanterna().move(0,2.86,1.02)); o.push(lanterna().rotate("y",180).move(0,2.86,-1.02)); join(o) }
fn muralha(r){ let o=[]; let X=16.65; let Z=12.65;
  for q in [[0,Z,X,-0.9],[180,Z,X,0.9]]{ // norte e sul; portao fora do centro como na imagem
    let c=if q[0]==0 {global::PN[0][0]} else {-1.0*global::PS[7][0]};
    o.push(join([muro(-X+1.4,c-2.3,r),muro(c+2.3,X-1.4,r),portao(r).move(c,0,0)]).move(0,0,-Z).rotate("y",q[0])); }
  for q in [90,-90]{ o.push(join([muro(-Z+1.4,-2.3,r),muro(2.3,Z-1.4,r),portao(r)]).move(0,0,-X).rotate("y",q)); }
  for sx in [-1,1]{ for sz in [-1,1]{ o.push(torre(1.75,3.75,12,r).move(sx*X,0,sz*Z)); } }
  join(o) }

fn rocha(s,r){ let a=r.int(1000);
  icosphere(1.0,2,pedra(r)).map_vertices(|p|{ let k=0.82+0.42*value_noise(p.x*1.6+a,p.y*1.6+p.z*1.9,a); vec3(p.x*k,fmax(p.y*k*0.75,-0.3),p.z*k)}).scale(s,s*r.range(0.8,1.1),s*r.range(0.7,1.0)).rotate("y",r.range(0.0,360.0)).named("rocha") }
fn tufo(s,n,r){ let v=[];let f=[];
  for j in 0..n { let a=r.range(0.0,6.283); let l=s*r.range(0.6,1.15); let b=r.range(0.25,0.6)*l; let w=0.055*s+0.02; let q=v.len(); let d=r.range(0.0,0.12)*s;
    for i in 0..4 { let t=i/3.0; let ww=w*(1.0-t); let rr=d+b*t*t; let cx=rr*cos(a);let cz=rr*sin(a);
      v.push([cx-ww*sin(a),l*t,cz+ww*cos(a)]);v.push([cx+ww*sin(a),l*t,cz-ww*cos(a)]); }
    for i in 0..3 { let k=q+i*2; f.push([k,k+1,k+3]);f.push([k,k+3,k+2]); } }
  mesh(v,f,[0.22,0.34,0.13]).named("capim") }
fn tabua(l,w,r){ cb(l,0.11,w,0.03,madeira(r)).named("madeira") }
fn tora(l,R,r){ join([cylinder(R,l,14,hx(0x5e3518)).named("casca"),cylinder(R*0.86,l+0.04,14,hx(0xc58a4c)).move(0,-0.02,0).named("madeira"),cylinder(R*0.5,l+0.06,12,hx(0xa66d38)).move(0,-0.03,0).named("madeira")]).move(0,-l/2,0).rotate("x",90) }
fn cruz(h,c,r){ join([cb(0.24,h,0.2,0.05,c).move(0,h/2,0),cb(h*0.62,0.24,0.2,0.05,c).move(0,h*0.68,0)]).named("pedra") }
fn carnical(r){ let c=[0.16,0.22,0.17]; // figura encurvada
  let s=sdf::smooth([sdf::ellipsoid([0,0.85,-0.1],[0.5,0.42,0.6]),sdf::ellipsoid([0,0.95,0.45],[0.27,0.25,0.3]),
    sdf::capsule([0.4,0.9,0.2],[0.62,0.45,0.5],0.13),sdf::capsule([0.62,0.45,0.5],[0.5,0.06,0.85],0.11),
    sdf::capsule([-0.4,0.9,0.2],[-0.62,0.45,0.5],0.13),sdf::capsule([-0.62,0.45,0.5],[-0.5,0.06,0.85],0.11),
    sdf::capsule([0.25,0.6,-0.4],[0.42,0.08,-0.5],0.15),sdf::capsule([-0.25,0.6,-0.4],[-0.42,0.08,-0.5],0.15)],0.13);
  let o=[sdf::mesh(s,#{res:0.05,color:c,lo:[-1.4,-0.4,-1.4],hi:[1.4,1.8,1.6]}).named("bicho")];
  for i in 0..6 { o.push(cone(0.08,0.36,6,[0.30,0.33,0.27]).rotate("x",-35+i*3).move(r.range(-0.1,0.1),1.12-abs(i-2.0)*0.05,0.25-i*0.16).named("bicho")); }
  for s2 in [-1,1]{ o.push(sphere(0.055,8,6,hx(0xff5a30)).move(s2*0.11,1.02,0.72).glowing().named("olho")); }
  join(o) }

fn build(){
  let r=rng(77); let o=[];
  o.push(castelo(r).scale(0.9,1.0,0.9)); o.push(muralha(r));
  for p in global::LOGS { let g=[]; let R=0.36; for q in [[-0.38,R],[0.38,R],[0.0,R+0.64]]{ g.push(tora(r.range(1.0,1.25),R,r).move(q[0],q[1],0)); }
    o.push(join(g).rotate("y",(if abs(p[0])>13.0 {90}else{0})+r.range(-9.0,9.0)).move(clamp(p[0],-14.9,14.9),0,clamp(p[1],-11.0,11.0))); }
  for p in global::HAY { let g=[cb(1.35,0.7,0.85,0.14,hx(0xd9a53a)).move(0,0.35,0).named("feno"),cb(1.0,0.5,0.7,0.12,hx(0xe8bb52)).rotate("y",14).move(0.05,0.93,0).named("feno")];
    for x in [-0.36,0.36]{ g.push(cb(0.07,0.74,0.89,0.02,hx(0x7a4a22)).move(x,0.35,0).named("madeira")); }
    o.push(join(g).rotate("y",r.range(-15.0,15.0)+(if abs(p[0])>13.0 {90}else{0})).move(clamp(p[0],-14.9,14.9),0,clamp(p[1],-11.1,11.0))); }
  for p in global::SPEARS { let g=[]; for s in [-0.75,0.75]{ g.push(cb(0.14,1.15,0.14,0.03,madeira(r)).move(s,0.57,0).named("madeira")); }
    for y in [0.4,0.95]{ g.push(cb(1.7,0.12,0.12,0.03,madeira(r)).move(0,y,0.06).named("madeira")); }
    for i in 0..5 { g.push(join([cylinder(0.035,1.75,6,hx(0x7a5230)).named("madeira"),lathe([[0.03,0],[0.1,0.1],[0.0,0.42]],4,hx(0xb9c0cc)).metallic().move(0,1.72,0).named("metal")]).rotate("x",-6).move(-0.56+i*0.28,0.05,0.2)); }
    o.push(join(g).move(p[0],0,fmax(p[1],-11.2))); }
  for p in global::RUBBLE { for i in 0..9 { let a=r.range(0.0,6.283); let d=r.range(0.0,0.95); let s=r.range(0.2,0.42)*(1.15-d*0.4);
      let m=if i%2==0 { rocha(s,r) } else { cb(s*2.0,s*1.3,s*1.4,0.08,pedra(r)).rotate("x",r.range(-25.0,25.0)).rotate("y",r.range(0.0,180.0)).named("rocha") };
      o.push(m.move(p[0]+d*cos(a)*1.2,s*0.35+(if d<0.4 {0.28}else{0.0}),p[1]+d*sin(a)*0.8)); } }
  for p in global::WOOD { for i in 0..4 { o.push(tabua(r.range(1.0,2.0),0.2,r).rotate("z",r.range(-14.0,14.0)).rotate("y",r.range(0.0,180.0)).move(p[0]+r.range(-0.2,0.2),0.14+i*0.12,p[1]+r.range(-0.2,0.2))); } 
    o.push(rocha(0.24,r).move(p[0]+0.6,0.1,p[1]+0.4)); }
  for p in global::TUFT { o.push(tufo(1.0,14,r).move(p[0],0,p[1])); }
  for p in global::STAKES { for i in 0..2 { let h=r.range(0.7,1.1); o.push(join([cylinder(0.1,h,7,hx(0x6b3d1e)).named("madeira"),cone(0.1,0.3,7,hx(0xd8562a)).move(0,h,0).named("madeira")]).rotate("z",r.range(-38.0,38.0)).rotate("x",r.range(-25.0,25.0)).move(p[0]+(i-0.5)*0.34,-0.05,p[1])); } }
  for p in global::PW+global::PE { o.push(tabua(1.75+r.range(-0.12,0.12),0.36,r).rotate("y",90+r.range(-8.0,8.0)).move(p[0],0.19,p[1]+r.range(-0.08,0.08))); }
  for p in global::PN+global::PS { o.push(tabua(1.75+r.range(-0.12,0.12),0.36,r).rotate("y",r.range(-7.0,7.0)).move(p[0]+r.range(-0.08,0.08),0.19,p[1])); }
  for p in global::BOULDER { o.push(rocha(r.range(0.6,0.95),r).move(p[0],0.15,p[1])); o.push(rocha(0.3,r).move(p[0]+0.9,0.05,p[1]+0.3)); }
  for p in global::CROSS { o.push(cruz(1.7,pedra(r),r).rotate("z",r.range(-7.0,7.0)).rotate("y",r.range(-12.0,12.0)).move(p[0],0,p[1])); }
  for p in global::TOMB { o.push(join([arco(0.85,1.25,0.26,[0.66,0.65,0.67]).named("pedra"),cb(1.1,0.18,0.5,0.05,pedra(r)).move(0,0.08,0).named("pedra")]).rotate("z",r.range(-6.0,6.0)).rotate("y",r.range(-12.0,12.0)).move(p[0],0,p[1])); }
  for p in global::CROSS+global::TOMB { o.push(sphere(1,16,8,[0.17,0.12,0.13]).scale(0.62,0.16,0.85).move(p[0],0,p[1]+0.85).named("terra")); }
  for p in global::TREE { let g=[tube([[0,-0.1,0],[0.1,1.3,0],[-0.1,2.6,0.1],[0.2,3.8,0]],[0.48,0.33,0.26,0.16],10,hx(0x3a2830))];
    for q in [[1.6,4.6,0.4],[-1.8,4.2,0.2],[0.5,5.6,-0.6],[-0.9,5.3,0.6],[1.9,3.4,-0.7]]{ g.push(tube([[0,2.4,0.05],[q[0]*0.45,q[1]*0.72,q[2]*0.4],[q[0],q[1],q[2]]],[0.19,0.11,0.03],7,hx(0x3a2830)));
      g.push(tube([[q[0]*0.5,q[1]*0.75,q[2]*0.5],[q[0]*0.6,q[1]*0.98,q[2]+0.5]],[0.08,0.02],6,hx(0x3a2830))); }
    for a in 0..5 { g.push(tube([[0,0.35,0],[0.7*cos(a*1.26),0.02,0.7*sin(a*1.26)],[1.1*cos(a*1.26+0.2),-0.1,1.1*sin(a*1.26+0.2)]],[0.2,0.13,0.04],7,hx(0x3a2830))); }
    o.push(join(g).move(p[0],0,p[1]).named("casca")); }
  for p in global::GHOUL { o.push(carnical(r).scale(1.05).rotate("y",70+r.range(-25.0,25.0)).move(p[0],0,p[1])); }
  let W=hx(0xc9bfb2); let K=hx(0x2b2024);
  let p=global::HOUSE1[0]; o.push(join([cb(3.6,0.2,3.0,0.06,[0.42,0.4,0.42]).move(0,0.1,0).named("pedra"),cb(3.0,2.0,0.26,0.06,W).move(-0.2,1.1,1.2).named("reboco"),cb(0.26,2.6,2.4,0.06,W).move(-1.6,1.3,0).named("reboco"),cb(0.26,1.1,1.6,0.06,W).move(1.5,0.6,0.5).named("reboco"),
     cb(0.2,3.0,0.2,0.04,K).rotate("z",35).move(0.4,1.5,-0.3).named("carvao"),cb(0.2,2.4,0.2,0.04,K).rotate("x",50).move(1.0,1.0,0.0).named("carvao")]).rotate("y",24).move(p[0],0,p[1]));
  let p=global::HOUSE2[0]; let g=[cb(4.6,0.2,3.6,0.06,[0.42,0.4,0.42]).move(0,0.1,0).named("pedra"),cb(1.6,1.7,0.26,0.06,W).move(-1.3,0.95,1.3).named("reboco"),cb(4.0,1.5,0.26,0.06,W).move(0,0.85,-1.5).named("reboco"),cb(0.26,2.0,2.6,0.06,W).move(-2.0,1.1,0).named("reboco"),cb(0.7,3.9,0.7,0.08,[0.5,0.47,0.48]).move(1.9,1.95,-0.6).named("pedra"),cb(0.95,0.25,0.95,0.06,[0.58,0.55,0.55]).move(1.9,3.95,-0.6).named("pedra")];
  for i in 0..7 { g.push(cb(0.24,0.12,2.6,0.03,K).move(-2.2+i*0.33,0,0).rotate("z",22).move(0.2,2.7,-0.6).named("carvao")); }
  for a in [20,-32,75]{ g.push(cb(2.0,0.22,0.22,0.05,K).rotate("y",a).move(0.6,0.4,0.6).named("carvao")); }
  for i in 0..7 { g.push(sphere(0.09,8,6,hx(0xff7a22)).move(r.range(0.0,1.2),0.34,r.range(0.3,1.0)).glowing().named("brasa")); }
  o.push(join(g).rotate("y",-14).move(p[0],0,p[1]));
  let p=global::WELL[0]; let g=[lathe([[0.95,0],[0.95,0.9],[0.7,0.9],[0.7,0.5],[0,0.5]],24,[0.5,0.49,0.5]).named("pedra"),anel(0.95,0.95,0.05,0.88,2,1.0,r).named("pedra"),cylinder(0.7,0.03,24,hx(0x3b8fd0)).move(0,0.62,0).named("agua")];
  for s in [-1,1]{ g.push(cb(0.17,2.6,0.17,0.04,madeira(r)).move(s*1.0,1.3,0).named("madeira")); for i in 0..5 { g.push(cb(2.7,0.1,0.34,0.03,if i==2 {hx(0xd9b45a)}else{hx(0xa82026)}).move(0,0,0.16+i*0.28).rotate("x",32).move(0,3.15,0).rotate("y",if s==1 {0}else{180}).named("telha")); } }
  g.push(cylinder(0.09,2.0,10,hx(0x6b4424)).move(0,-1.0,0).rotate("z",90).move(0,2.1,0).named("madeira"));
  o.push(join(g).rotate("y",22).move(p[0],0,p[1]));
  for p in global::FENCE { let g=[]; for i in 0..6 { g.push(cb(0.15,r.range(0.75,1.0),0.15,0.03,madeira(r)).rotate("z",r.range(-10.0,10.0)).move(-1.5+i*0.6,0.42,0)); } g.push(cb(3.4,0.12,0.1,0.02,madeira(r)).move(0,0.5,0.1)); o.push(join(g).named("madeira").rotate("y",-4).move(p[0],0,p[1])); }
  join(o)
}
