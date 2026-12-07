// Four source-matched animal mascots. Meshes use the same swept elliptical
// sections and surface markings as the Python originals.
const TITLE = "Animal mascots";
const STYLE = "studio";
// The four-creature layout is a diorama: use its diagonal composition rather
// than orthographic views that stack creatures placed at different depths.
const VIEWS = ["three_quarter"];
const NOTES = ["Fox, owl, turtle and frog retain the source silhouettes and palette"];
fn add(name,m) { m.named(name+"_"+m.triangles.to_string()).shade_smooth() }
fn oval(name,p,r,c) { add(name,sphere(1,24,16,c).scale(r[0],r[1],r[2]).move(p[0],p[1],p[2])) }
fn loft(name,rows,c,n) {
    let v=[];let f=[];
    for j in 0..rows.len() {
        let row=rows[j];
        for i in 0..n {
            let a=i*2*PI()/n;
            v.push([row[0]+row[3]*sin(a),row[1],row[2]+row[4]*cos(a)]);
            if j>0 {
                let k=(j-1)*n+i; let l=(j-1)*n+(i+1)%n;
                f.push([k,l,k+n]); f.push([l,l+n,k+n]);
            }
        }
    }
    let base=(rows.len()-1)*n;
    for i in 1..n-1 { f.push([0,i+1,i]); f.push([base,base+i,base+i+1]); }
    add(name,mesh(v,f,c).outward())
}
fn eye(x,y,z,w,h,ink) {
    [oval("eye",[x,y,z],[w,h,w*0.66],ink),oval("glint",[x-w*0.20,y+h*0.36,z+w*0.57],[w*0.22,h*0.16,w*0.13],[1,0.97,0.88])]
}
fn ellipsoid_patch(name,center,radii,az,el,width,height,color,shape) {
    let vertices=[[center[0],center[1]+radii[1]*sin(el)*1.005,center[2]+radii[2]*cos(el)*1.005]];
    let faces=[];let n=96;
    for j in 1..10 {
        for i in 0..n {
            let a=i*2*PI()/n;let vv=sin(a);let uu=cos(a)*(1+shape*0.14*vv);
            let u=j*uu/9;let v=j*vv/9;
            let aa=az+u*width;let bb=el+v*height;
            vertices.push([center[0]+radii[0]*sin(aa)*cos(bb)*1.005,center[1]+radii[1]*sin(bb)*1.005,center[2]+radii[2]*cos(aa)*cos(bb)*1.005]);
            let k=1+(j-1)*n+i;let l=1+(j-1)*n+(i+1)%n;
            if j==1 { faces.push([0,k,l]); } else { faces.push([k-n,k,l]);faces.push([k-n,l,l-n]); }
        }
    }
    mesh(vertices,faces,color).named(name).shade_smooth()
}
fn fox() {
    let parts=[];
    let orange=[0.98,0.47,0.15]; let cream=[1,0.865,0.68]; let ink=[0.14,0.085,0.085];
    parts.push(oval("quadril",[0,0.59,-0.08],[0.45,0.60,0.47],orange));
    parts.push(loft("tronco",[[0,0.20,-0.02,0.36,0.35],[0,0.40,-0.02,0.45,0.39],[0,0.72,-0.01,0.405,0.355],[0,1.10,0.05,0.305,0.29],[0,1.24,0.10,0.255,0.245]],orange,24));
    parts.push(loft("juba",[[0,0.35,0.354,0.009,0.02],[0,0.60,0.325,0.158,0.097],[0,0.91,0.28,0.263,0.142],[0,1.145,0.215,0.317,0.188],[0,1.255,0.18,0.22,0.14]],cream,24));
    let rows=[[1.026,0.20,0.23,0.11],[1.095,0.40,0.336,0.13],[1.205,0.573,0.420,0.16],[1.34,0.747,0.53,0.15],[1.495,0.637,0.475,0.105],[1.665,0.564,0.422,0.075],[1.80,0.436,0.339,0.04],[1.894,0.267,0.216,0.035],[1.925,0.095,0.102,0.03]];
    let v=[];let f=[];let n=44;
    for j in 0..rows.len() {
        let row=rows[j];
        for i in 0..n {
            let a=2*PI()*i/n;let front=max(0,cos(a));
            let u=(row[0]-1.34)/0.135;
            let snout=front**5*exp(-u*u);
            let y=row[0]+0.042*front*snout+(0.075*sin(a)**2-0.032*cos(2*a))*(if j==3 {1} else {0});
            v.push([row[1]*sin(a),y,row[3]+row[2]*cos(a)+0.153*snout]);
            if j>0 {
                let k=(j-1)*n+i;let l=(j-1)*n+(i+1)%n;
                f.push([k,l,k+n]);f.push([l,l+n,k+n]);
            }
        }
    }
    let end=(rows.len()-1)*n;
    for i in 1..n-1 { f.push([0,i+1,i]);f.push([end,end+i,end+i+1]); }
    parts.push(mesh(v,f,orange).outward().named("rosto").shade_smooth());
    parts.push(oval("trufa",[0,1.433,0.89],[0.10,0.045,0.045],ink));
    for s in [-1,1] {
        parts.push(oval("anca",[s*0.34,0.315,-0.12],[0.263,0.318,0.30],[0.95,0.40,0.10]));
        parts.push(oval("pata",[s*0.405,0.11,0.07],[0.163,0.11,0.201],[0.33,0.158,0.105]));
        parts.push(loft("orelha",[[s*0.365,1.606,-0.035,0.255,0.162],[s*0.416,1.802,-0.049,0.242,0.156],[s*0.478,2.03,-0.063,0.174,0.103],[s*0.555,2.242,-0.081,0.082,0.062],[s*0.607,2.353,-0.08,0.01,0.015]],[0.52,0.222,0.156],20));
        parts.push(loft("forro",[[s*0.405,1.78,0.089,0.160,0.05],[s*0.458,1.946,0.068,0.147,0.052],[s*0.512,2.105,0.03,0.087,0.039],[s*0.565,2.235,-0.01,0.013,0.014]],cream,20));
        parts.push(loft("bochecha",[[s*0.27,1.112,0.331,0.102,0.074],[s*0.36,1.167,0.341,0.179,0.106],[s*0.416,1.23,0.321,0.214,0.133],[s*0.48,1.285,0.272,0.183,0.108],[s*0.518,1.323,0.249,0.106,0.066]],cream,22));
        parts += eye(s*0.238,1.554,0.525,0.071,0.099,ink);
    }
    parts.push(oval("mecha",[-0.079,0.835,0.393],[0.046,0.105,0.024],[0.995,0.841,0.628]));
    parts.push(oval("mecha",[0.073,0.775,0.393],[0.044,0.095,0.024],[0.995,0.841,0.628]));
    parts.push(oval("mecha",[0,0.675,0.383],[0.052,0.095,0.022],[0.995,0.841,0.628]));
    parts.push(loft("cauda",[[0.19,0.17,-0.24,0.144,0.16],[0.42,0.232,-0.35,0.228,0.25],[0.624,0.358,-0.48,0.306,0.337],[0.78,0.543,-0.59,0.34,0.34],[0.897,0.772,-0.66,0.29,0.298],[0.973,0.973,-0.687,0.25,0.245],[1.01,1.131,-0.68,0.184,0.180],[1.07,1.30,-0.65,0.115,0.108],[1.126,1.432,-0.612,0.008,0.01]],orange,32));
    parts
}
fn owl() {
    let parts=[];
    let center=[0,0.846,0]; let r=[0.626,0.807,0.495];
    parts.push(oval("plumagem",center,r,[0.66,0.349,0.235]));
    parts.push(ellipsoid_patch("babador",center,r,0,-0.48,1.17,0.75,[0.94,0.744,0.554],1));
    for s in [-1,1] {
        parts.push(loft("asa",[[s*0.692,0.232,0.015,0.011,0.019],[s*0.682,0.354,0.044,0.079,0.139],[s*0.651,0.537,0.091,0.142,0.232],[s*0.606,0.74,0.112,0.172,0.262],[s*0.579,0.891,0.108,0.168,0.228],[s*0.557,1.023,0.082,0.114,0.152],[s*0.545,1.079,0.068,0.032,0.051]],[0.575,0.28,0.18],20));
        for k in 0..3 {
            let z=0.189-0.097*k;
            parts.push(loft("pena_primaria",[[s*(0.682+0.014*k),0.337+0.043*k,z-0.11,0.008,0.013],[s*(0.692+0.013*k),0.463+0.045*k,z-0.07,0.047,0.061],[s*(0.677+0.016*k),0.658+0.042*k,z,0.077,0.088],[s*0.65,0.783+0.035*k,z+0.016,0.064,0.084],[s*0.619,0.858+0.027*k,z+0.001,0.024,0.043]],[0.562+0.018*k,0.282+0.014*k,0.181+0.012*k],18));
        }
        parts.push(loft("penacho",[[s*0.299,1.385,0.055,0.217,0.164],[s*0.378,1.492,0.056,0.207,0.177],[s*0.449,1.577,0.055,0.17,0.137],[s*0.519,1.655,0.047,0.108,0.088],[s*0.585,1.765,0.03,0.022,0.024]],[0.637,0.316,0.205],20));
        parts.push(oval("disco_facial",[s*0.249,1.219,0.376],[0.293,0.313,0.103],[0.94,0.744,0.554]));
        parts += eye(s*0.233,1.244,0.471,0.125,0.152,[0.14,0.085,0.085]);
        let marks=[[0.12,0.838],[0.24,0.757],[0.093,0.685]];
        for (mark,mi) in marks {
            let x=mark[0];let y=mark[1];
            let path=[];
            let offsets=[[-0.04,0.015],[-0.02,-0.009],[0,-0.018],[0.022,-0.008],[0.042,0.017]];
            for (offset,oi) in offsets {
                let dx=offset[0];let dy=offset[1];
                let px=s*(x+dx);let py=y+dy;
                let q=max(0.01,1-(px/0.626)**2-((py-0.846)/0.807)**2);
                path.push([px,py,0.495*sqrt(q)+0.009]);
            }
            parts.push(tube(path,0.006,6,[0.823,0.593,0.414]).named("marca_de_pena"));
        }
        for dx in [-0.059,0.059] { oval("dedo",[s*0.223+dx,0.082,0.231],[0.087,0.081,0.132],[1,0.69,0.14]); }
    }
    parts.push(loft("bico",[[0,0.966,0.495,0.012,0.022],[0,1.058,0.517,0.083,0.079],[0,1.145,0.509,0.103,0.091],[0,1.213,0.475,0.058,0.048],[0,1.236,0.456,0.016,0.022]],[1,0.69,0.14],16));
    parts
}
fn turtle() {
    let parts=[];
    let green=[0.63,0.76,0.22];
    for s in [-1,1] { for z in [-0.45,0.38] {
        parts.push(loft("perna",[[s*0.468,0.014,z+0.018,0.163,0.17],[s*0.469,0.082,z+0.016,0.178,0.18],[s*0.448,0.229,z,0.17,0.155],[s*0.399,0.385,z-0.012,0.118,0.124]],green,22));
    }}
    parts.push(oval("ventre",[0,0.377,-0.085],[0.638,0.238,0.825],[0.716,0.445,0.21]));
    let shell=[]; for t in linspace(PI()/2,0.002,23) { shell.push([0,0.428+0.645*cos(t),-0.105,0.695*sin(t),0.843*sin(t)]); }
    parts.push(loft("casca",shell,[0.485,0.241,0.154],64));
    parts.push(scenery::shell_scutes().named("placas_casca"));
    parts.push(oval("pescoco",[0,0.438,0.62],[0.248,0.224,0.345],green));
    parts.push(oval("cabeca",[0,0.587,0.857],[0.336,0.319,0.33],[0.68,0.79,0.24]));
    for s in [-1,1] { parts += eye(s*0.207,0.642,1.101,0.051,0.084,[0.14,0.085,0.085]); }
    for s in [-1,1] {
        let x=s*0.071;let y=0.60;
        let q=max(0.01,1-(x/0.336)**2-((y-0.587)/0.319)**2);
        parts.push(oval("narina",[x,y,0.857+0.33*sqrt(q)],[0.011,0.008,0.005],[0.35,0.445,0.12]));
    }
    let smile=[];
    for x in linspace(-0.226,0.226,17) {
        let y=0.508+0.043*(abs(x)/0.226)**1.8;
        let q=max(0.01,1-(x/0.336)**2-((y-0.587)/0.319)**2);
        smile.push([x,y,0.857+0.33*sqrt(q)+0.003]);
    }
    parts.push(tube(smile,0.006,7,[0.444,0.524,0.14]).named("linha_do_bico"));
    for s in [-1,1] { for z in [-0.45,0.38] { for k in [-1,0,1] {
        parts.push(oval("unha",[s*0.463+k*0.065,0.043,z+0.173-0.015*abs(k)],[0.029,0.017,0.023],[0.69,0.738,0.327]));
    }}}
    parts
}
fn frog() {
    let parts=[];
    let center=[0,0.589,0];let r=[0.657,0.567,0.509];let green=[0.63,0.76,0.22];
    parts.push(oval("corpo",center,r,[0.645,0.762,0.188]));
    for s in [-1,1] {
        parts.push(oval("coxa",[s*0.537,0.325,-0.145],[0.237,0.308,0.281],[0.536,0.684,0.166]));
        parts.push(oval("canela",[s*0.520,0.147,-0.055],[0.179,0.129,0.259],[0.48,0.64,0.135]));
        parts.push(oval("braco",[s*0.417,0.249,0.26],[0.125,0.222,0.135],[0.59,0.72,0.165]).rotate("z",s*27));
        for k in [-1,0,1] { parts.push(oval("dedo",[s*0.484+k*0.072,0.069,0.363+(if k==0 {0.042}else{0.0})],[0.083,0.067,0.108],green)); }
        parts.push(oval("orbita",[s*0.308,1.071,0.076],[0.235,0.232,0.209],[0.61,0.74,0.175]));
        parts.push(oval("iris",[s*0.318,1.089,0.173],[0.196,0.194,0.149],[0.99,0.894,0.643]));
        parts += eye(s*0.312,1.104,0.282,0.115,0.133,[0.14,0.085,0.085]);
    }
    parts.push(ellipsoid_patch("garganta",center,r,0,-0.385,1.20,0.81,[0.968,0.798,0.407],1));
    let smile=[];
    for x in linspace(-0.474,0.474,29) {
        let y=0.674+0.076*(abs(x)/0.474)**2;
        let q=max(0.01,1-(x/0.657)**2-((y-0.589)/0.567)**2);
        smile.push([x,y,0.509*sqrt(q)+0.004]);
    }
    parts.push(tube(smile,0.008,7,[0.386,0.489,0.108]).named("sorriso"));
    let spots=[[0.87,0.536,0.049],[1.05,0.45,0.035],[1.18,0.58,0.03]];
    for s in [-1,1] { for (spot,si) in spots {
        parts.push(ellipsoid_patch("pinta",center,r,s*spot[0],spot[1],spot[2]*1.2,spot[2],[0.541,0.682,0.155],0));
    }}
    parts
}
fn build() {
    let f=join(fox()).move(-1.25,0,0).named("raposa");
    let o=join(owl()).move(1.25,0,0).named("coruja");
    let t=join(turtle()).move(-1.25,0,2.4).named("tartaruga");
    let g=join(frog()).move(1.25,0,2.4).named("sapo");
    join([f,o,t,g])
}
