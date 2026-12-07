// Guardião da lanterna. Cada peça tem um nome estável no GLB.
const TITLE = "Guardião da lanterna";
const EXPECT = #{height: [6.7, 7.2]};

fn add_part(name, m) {
    let suffix = this.len().to_string();
    while suffix.len() < 3 { suffix = "0" + suffix; }
    this.push(m.named(name + "_" + suffix));
}
fn oval(name, center, scale, color) {
    this.add_part(name, sphere(1,24,16,color).scale(scale[0],scale[1],scale[2]).move(center).shade_smooth());
}
fn curve(name, points, radii, color, sides) {
    this.add_part(name,tube(points,radii,sides,color).shade_smooth());
}
fn blade(name,a,b,c,width,color,axis,ridge) {
    a = vec3(a); b = vec3(b); c = vec3(c); axis = vec3(axis);
    let verts = []; let faces = []; let ribs = [];
    for (t,i) in linspace(0,1,13) {
        let u = 1-t;
        let p = u*u*a + 2*t*u*b + t*t*c;
        let tangent = (u*(b-a)+t*(c-b)).normalize();
        let side = (axis-tangent*axis.dot(tangent)).normalize();
        let normal = tangent.cross(side);
        let flip = normal.z < 0;
        if axis == vec3(0,0,1) {
            // The shoulder normals lie in XY. Preserve the reference winding
            // explicitly where the sign of their Z component is roundoff.
            flip = if a.x < 0 { i == 6 } else { i in [0,7,8,10,11] };
        }
        if flip { normal = -normal; }
        let w = width*(0.018+sin(PI()*t)**0.85*(1.25-0.55*t));
        if i>0 && i<12 { ribs.push(p+normal*w*0.43); }
        for j in 0..12 {
            let angle = j*PI()/6;
            verts.push(p+w*(cos(angle)*side+0.43*sin(angle)*normal));
            if i>0 {
                let s=(i-1)*12+j; let v=(i-1)*12+(j+1)%12;
                faces.push([s,v,s+12]); faces.push([v,v+12,s+12]);
            }
        }
    }
    for j in 1..11 { faces.push([0,j+1,j]); faces.push([144,144+j,145+j]); }
    this.add_part(name,mesh(verts,faces,color).outward().shade_smooth());
    if ridge {
        let radii = linspace(0.12,3,11).map(|t| sin(t)*width*0.06);
        this.curve("nervura",ribs,radii,color.map(|x| min(1.0,x*1.15)),6);
    }
}
fn limb(s,name,seq,r,col) {
    this.curve(name,seq.map(|p| [s*p[0],p[1],p[2]]),r,col,12);
}
fn plate(s,name,seq,w,col,axis) {
    let p = seq.map(|p| [s*p[0],p[1],p[2]]);
    this.blade(name,p[0],p[1],p[2],w,col,axis,true);
}
fn build() {
    let parts = [];
    let wood=[0.29,0.145,0.25];
    let bark=[0.38,0.225,0.29];
    let root=[0.31,0.21,0.16];
    let leaf=[0.56,0.59,0.135];
    let moss=[0.38,0.44,0.105];
    let lime=[0.68,0.66,0.18];
    let bronze=[0.34,0.205,0.22];
    let gold=[0.95,0.62,0.12];
    let light=[1,0.80,0.22];
    parts.oval("cerne",[0,3.58,0],[0.72,1.08,0.46],wood);
    parts.oval("rosto",[0,5.12,0.11],[0.62,0.72,0.52],[0.16,0.09,0.16]);
    for s in [-1,1] {
        parts.oval("olho",[s*0.228,5.19,0.585],[0.105,0.196,0.058],light);
        parts.limb(s,"coxa",[[0.45,2.99,0],[0.55,2.47,-0.05],[0.64,1.72,0.08]],[0.32,0.27,0.18],wood);
        parts.oval("joelho",[s*0.64,1.72,0.09],[0.255,0.28,0.24],moss);
        parts.limb(s,"tronco_da_perna",[[0.64,1.69,0.02],[0.65,1.33,-0.09],[0.72,0.89,-0.14],[0.80,0.40,0.02],[0.82,0.20,0.07]],[0.18,0.235,0.29,0.385,0.32],root);
        for row in [[-0.42,0.47],[0.02,0.66],[0.48,0.41],[0.29,-0.43]] {
            let dx = row[0]; let dz = row[1];
            parts.limb(s,"raiz",[[0.66,1.42,0],[0.73+dx*0.18,0.85,dz*0.12],[0.81+dx*0.45,0.42,dz*0.55],[0.83+dx*0.86,0.21,dz*0.85],[0.84+dx,0.10,dz]],[0.09,0.13,0.185,0.158,0.065],if dx<0 { root } else { [0.38,0.275,0.155] });
        }
        parts.limb(s,"braco",[[0.71,4.55,0],[1.02,4.32,-0.02],[1.35,3.80,0.01],[1.46,3.64,0.05]],[0.27,0.23,0.15,0.16],wood);
        parts.limb(s,"antebraco",[[1.46,3.67,0.05],[1.54,3.42,0.09],[1.66,3.14,0.16],[1.74,2.92,0.21]],[0.15,0.23,0.245,0.185],bark);
        parts.plate(s,"bracadeira",[[1.46,3.78,0.08],[1.78,3.53,0.26],[1.98,3.08,0.18]],0.19,leaf,[1,0,0]);
        parts.limb(s,"fibra_do_braco",[[0.84,4.58,0.15],[1.10,4.22,0.16],[1.37,3.84,0.12]],[0.072,0.080,0.029],bark);
        parts.limb(s,"fibra_da_coxa",[[0.44,2.91,0.22],[0.54,2.54,0.23],[0.61,1.92,0.16]],[0.095,0.084,0.034],bark);
        parts.plate(s,"folha_do_joelho",[[0.64,1.94,0.19],[0.67,1.84,0.39],[0.63,1.51,0.24]],0.17,leaf,[1,0,0]);
        parts.plate(s,"caneleira",[[0.66,1.53,0.13],[0.78,1.09,0.23],[0.94,0.58,0.24]],0.115,moss,[1,0,0]);
        parts.oval("punho",[s*1.74,2.88,0.20],[0.21,0.14,0.21],moss);
        parts.oval("palma",[s*1.75,2.69,0.22],[0.27,0.26,0.21],wood);
        for k in [-1,1] {
            let seq=[[1.75+k*0.13,2.73,0.23],[1.76+k*0.27,2.53,0.25],[1.76+k*0.32,2.29,0.29],[1.76+k*0.27,2.07,0.32],[1.75+k*0.13,1.88+0.10*(if k<0 {1} else {0}),0.36]];
            parts.limb(s,"garra",seq,[0.135,0.15,0.115,0.074,0.009],wood);
            if k==1 { parts.limb(s,"ambar_da_garra",seq.extract(0,3).map(|v| [v[0]+0.075,v[1]+0.035,v[2]+0.075]),[0.095,0.092,0.013],gold); }
        }
        parts.plate(s,"ombreira",[[0.48,4.66,-0.04],[0.93,4.97,0.09],[1.46,4.67,0.04]],0.37,leaf,[0,0,1]);
        parts.plate(s,"folha_do_ombro",[[0.53,4.72,0.1],[0.85,4.67,0.36],[1.33,4.40,0.25]],0.25,lime,[1,0,0]);
        parts.plate(s,"gola",[[0.18,4.73,0.30],[0.57,4.59,0.52],[0.85,3.99,0.36]],0.245,leaf,[1,0,0]);
        parts.plate(s,"saia_lateral",[[0.36,3.32,0.04],[0.75,2.99,0.19],[0.95,2.43,0.12]],0.27,leaf,[1,0,0]);
        parts.plate(s,"saia_traseira",[[0.30,3.28,-0.15],[0.57,2.91,-0.46],[0.66,2.36,-0.29]],0.27,moss,[1,0,0]);
    }
    parts.blade("saia_central",[0,3.37,0.19],[0,2.96,0.66],[0,2.19,0.29],0.42,leaf,[1,0,0],true);
    parts.blade("peitoral",[0,4.67,0.30],[0,4.23,0.75],[0,3.43,0.48],0.55,leaf,[1,0,0],true);
    for row in [[0.24,0.865,gold],[0.112,0.892,moss]] {
        let size = row[0]; let z = row[1]; let col = row[2];
        parts.add_part("losango",box(size*1.42,size*1.42,0.036,col).rotate("z",45).move(0,4.12,z));
    }
    // Overlapping hood lobes sweep outwards, then turn up at the brim.
    parts.oval("capuz",[0,5.44,0],[0.72,0.60,0.59],moss);
    for j in 0..10 {
        let a=j*2*PI()/10;
        let x=sin(a); let z=cos(a);
        let front=max(z,0);
        parts.blade("sepala",[x*0.056,6.02,z*0.05],[x*0.64,5.90,z*0.54],[x*(1.13-0.30*front),5.18+0.32*front+0.28*abs(x),z*0.68],0.32,if j%2==1 { leaf } else { lime },[cos(a),0,-sin(a)],false);
    }
    parts.curve("haste",[[0,5.94,0],[-0.11,6.22,-0.04],[-0.29,6.46,-0.02],[-0.53,6.59,0.03],[-0.78,6.56,0.08],[-0.91,6.38,0.13]],[0.14,0.13,0.11,0.088,0.07,0.067],wood,12);
    parts.oval("calice",[-0.91,6.37,0.13],[0.14,0.12,0.14],moss);
    parts.blade("broto",[-0.91,6.39,0.13],[-1.05,6.17,0.21],[-1.10,5.92,0.25],0.18,gold,[1,0,0],true);
    // Lantern with amber panes, corner pillars, metal bands and carrying handle.
    for row in [[4.42,0.50,1.21,gold],[3.78,0.53,0.17,bronze],[5.05,0.53,0.17,bronze],[3.65,0.38,0.13,wood],[5.17,0.38,0.13,wood]] {
        let y = row[0]; let r = row[1]; let h = row[2]; let col = row[3];
        parts.add_part("lanterna",cylinder(r,h,12,col).move(0,y-h/2,-0.68));
    }
    for j in 0..6 {
        let a = j*PI()/3;
        let x=0.48*sin(a); let z=-0.68+0.48*cos(a);
        parts.curve("montante",[[x,3.79,z],[x,5.05,z]],[0.051,0.051],bronze,12);
        for y in [3.81,5.04] {
            parts.oval("rebite",[x*1.075,y,-0.68+(z+0.68)*1.075],[0.057,0.054,0.057],gold);
        }
    }
    parts.curve("alca",[[-0.27,5.15,-0.68],[-0.24,5.42,-0.68],[-0.14,5.49,-0.68],[0.18,5.49,-0.68],[0.27,5.40,-0.68],[0.27,5.15,-0.68]],0.065,wood,12);
    let m = join(parts).scale(1,1.035,1);
    m.move(0,-m.bounds()[0].y,0)
}
