// Four-biome cutaway tile with a meandering river, waterfall, village and forest.
const TITLE = "Four-biome valley diorama";
const STYLE = "studio";
const VIEWS = ["three_quarter","front","side"];
const NOTES = ["Cutaway terrain tile with river, waterfall, bridge, village and planted forest"];
const HALF=20.0; const BOTTOM=-4.5; const SEED=3; const RES=0.5;
const PALETTES=#{spring:[0x73a83a,0xa9b85a,0x7a5536,0x8d8a80,0x5fc3d6,0x2f8fb0,0x5a9a35],
                 autumn:[0xa39a3c,0xc49a4a,0x6e4a30,0x8a857a,0x58a9c0,0x2c7593,0xc8582a],
                 winter:[0xeef3f7,0xc8d6e2,0x5e4a3c,0x7f8691,0x9fd6e8,0x6aaed0,0x3b6249],
                 desert:[0xe4c58a,0xc79a5c,0xa8683a,0xb3764a,0x3fbfc0,0x1f8f9a,0x52963f]};
fn bc(b,i) { hx(global::PALETTES[b][i]) }
fn river_x(z) { 5*sin(z*0.16+global::SEED)+2*sin(z*0.41+2*global::SEED)-3 }
fn river_slope(z) { 0.8*cos(z*0.16+global::SEED)+0.82*cos(z*0.41+2*global::SEED) }
fn river_dist(x,z) { abs(x-river_x(z))/sqrt(1+river_slope(z)**2) }
fn base_height(x,z) {
    1+1.6*fbm(x*0.06,z*0.06,global::SEED,4)+5/(1+exp((z+9)*1.4))+2.5*clamp((x-8)/12,0,1)**2
}
fn height(x,z) { let d=river_dist(x,z);base_height(x,z)-1.1*clamp(1-d/2.6,0,1)**1.5 }
fn terrain(biome) {
    let n=(2*global::HALF/global::RES).to_int();let xs=linspace(-global::HALF,global::HALF,n+1);
    let v=[];let f=[];
    for i in 0..n+1 { for j in 0..n+1 { let x=xs[i];let z=xs[j];v.push([x,height(x,z),z]); } }
    for i in 0..n { for j in 0..n {
        let a=i*(n+1)+j;let b=(i+1)*(n+1)+j;let c=b+1;let d=a+1;
        f.push([a,c,b]);f.push([a,d,c]);
    }}
    let m=mesh(v,f,bc(biome,0)).outward().named("grass").shade_smooth();
    m.paint_where(|q|river_dist(q.x,q.z)<2.4,bc(biome,1))
     .paint_where(|q|q.y<0.5,bc(biome,2))
}
fn cliff_side(axis,sgn,xs,biome) {
    let v=[];let f=[];let cuts=[0,0.45,1.6,2.2,3.6,4.8,8.0];
    for i in 0..xs.len()-1 {
        let a=xs[i];let b=xs[i+1];
        let x0=if axis==0 {sgn*global::HALF}else{a};let z0=if axis==0 {a}else{sgn*global::HALF};
        let x1=if axis==0 {sgn*global::HALF}else{b};let z1=if axis==0 {b}else{sgn*global::HALF};
        let y0=height(x0,z0);let y1=height(x1,z1);
        for k in 0..cuts.len() {
            let d0=cuts[k];let d1=if k+1<cuts.len(){cuts[k+1]}else{10};
            let a0=max(global::BOTTOM,y0-d0);let a1=max(global::BOTTOM,y0-d1);
            let b0=max(global::BOTTOM,y1-d0);let b1=max(global::BOTTOM,y1-d1);
            let base=v.len();v.push([x0,a0,z0]);v.push([x1,b0,z1]);v.push([x1,b1,z1]);v.push([x0,a1,z0]);
            f.push([base,base+1,base+2]);f.push([base,base+2,base+3]);
        }
    }
    mesh(v,f,bc(biome,2)).outward().named("cutaway_wall")
        .paint_where(|q|q.y>1.4,bc(biome,0))
        .paint_where(|q|q.y>0.1 && q.y<=1.4,bc(biome,2))
        .paint_where(|q|q.y<=0.1,bc(biome,3))
}
fn water(biome) {
    let zs=linspace(-global::HALF,global::HALF,120);let v=[];let f=[];let level=1000.0;
    for i in 0..zs.len() {
        let z=zs[i];let x=river_x(z);let dx=river_slope(z);let len=sqrt(dx*dx+1);let ox=1.9/len;let oz=-1.9*dx/len;
        level=min(level,height(x,z)+0.55);v.push([x+ox,level,z+oz]);v.push([x-ox,level,z-oz]);
        if i>0 { let a=2*(i-1);f.push([a,a+1,a+2]);f.push([a+1,a+3,a+2]); }
    }
    let surface=mesh(v,f,bc(biome,4)).named("river_surface").shade_smooth()
        .paint_where(|q|fbm(q.x*0.45,q.z*0.45,global::SEED+20)<0.48,bc(biome,5));
    // Move the falling sheet just outside the cut wall to avoid z-fighting.
    let z=global::HALF+0.04;let x=river_x(global::HALF);let top=level;
    let fall=mesh([[x-1.9,top,z],[x+1.9,top,z],[x-1.9,global::BOTTOM+0.15,z],[x+1.9,global::BOTTOM+0.15,z]],
        [[0,2,1],[1,2,3]],bc(biome,4)).named("waterfall");
    join([surface,fall])
}
fn gable(w,d,h,color) {
    let sl=sqrt(h*h+d*d/4)+0.22;let ang=degrees(atan2(h,d/2));
    let a=box(w+0.3,0.14,sl,color).move(0,0,sl/2-0.22).rotate("x",-ang).move(0,0,-d/2);
    let b=box(w+0.3,0.14,sl,color).move(0,0,-sl/2+0.22).rotate("x",ang).move(0,0,d/2);
    join([a,b])
}
fn cabin(biome) {
    let p=[];
    if biome=="desert" {
        p.push(box(4.0,2.4,3.4,bc(biome,1)).move(0,1.2,0));
        p.push(box(2.2,1.4,2.2,mix(bc(biome,1),[1,1,1],0.15)).move(-0.8,3.1,-0.4));
        p.push(box(0.8,1.4,0.08,hx(0x5a3a26)).move(0.6,0.7,1.72));
        for i in 0..5 { p.push(cylinder(0.07,0.5,6,hx(0x7a5232)).rotate("x",90).move(-1.6+i*0.8,2.2,1.9)); }
        return join(p)
    }
    for k in 0..8 { p.push(box(4.2,0.25,3.2,if k%2==0 {hx(0x7a4d2e)}else{hx(0x8a5a36)}).move(0,0.125+k*0.25,0)); }
    p.push(gable(4.2,3.2,1.5,hx(0x8e3b2e)).move(0,2,0));
    p.push(box(0.8,1.3,0.08,hx(0x4a2e1e)).move(0,0.65,1.62));
    for x in [-1.3,1.3] { p.push(box(0.7,0.6,0.08,hx(0xf2d27a)).move(x,1.1,1.62)); }
    join(p)
}
fn bridge(x,z) {
    let p=[];
    for k in 0..12 { p.push(box(0.45,0.12,2.0,if k%2==0 {hx(0x7a5a38)}else{hx(0x8a6a44)}).move(-2.8+k*0.5,0,0)); }
    for s in [-1,1] { p.push(box(6,0.12,0.12,hx(0x5a3a26)).move(0,0.8,s*0.95));for xx in [-2.8,0,2.8] { p.push(box(0.12,0.8,0.12,hx(0x5a3a26)).move(xx,0.4,s*0.95)); } }
    join(p).rotate("y",degrees(atan2(-river_slope(z),1))).move(x,height(x,z)-0.1,z)
}
fn cactus(seed) {
    let r=rng(seed);let h=r.range(1.8,3.0);let g=[0.37,0.60,0.28];
    let p=[cylinder(0.25,h,9,g).move(0,h/2,0)];
    for s in [-1,1] { if r.f()<0.8 { let y=r.range(0.7,1.4);p.push(tube([[0,y,0],[s*0.55,y,0],[s*0.6,y+0.3,0],[s*0.6,y+0.9,0]],[0.15,0.15,0.13,0.11],8,g)); } }
    join(p)
}
fn build_biome(biome) {
    let xs=linspace(-global::HALF,global::HALF,(2*global::HALF/global::RES).to_int()+1);
    let p=[terrain(biome),cliff_side(0,-1,xs,biome),cliff_side(0,1,xs,biome),cliff_side(1,-1,xs,biome),cliff_side(1,1,xs,biome),
           box(2*global::HALF,0.2,2*global::HALF,[0.35,0.33,0.33]).move(0,global::BOTTOM-0.1,0),water(biome)];
    p.push(cabin(biome).rotate("y",-15).move(9,height(9,6),6).named("cabin"));
    p.push(bridge(river_x(4),4));
    // A windmill gives the village a readable landmark above the tree canopy.
    let wind=[];
    wind.push(cylinder(1.05,5.3,10,hx(0xe8dcc0)));
    wind.push(cone(1.1,1.1,8,hx(0x8e3b2e)).move(0,5.25,0));
    wind.push(cylinder(0.20,0.45,10,hx(0x5a3a26)).rotate("x",90).move(0,5.4,1.0));
    for k in 0..4 {
        let blade=join([box(0.10,3.4,0.08,hx(0x6e4a30)).move(0,1.75,0),box(0.92,2.25,0.05,hx(0xf3ecd8)).move(0.48,2.0,0)]);
        wind.push(blade.rotate("z",k*90+20).move(0,5.4,1.3));
    }
    p.push(join(wind).move(12.5,height(12.5,-2),-2).named("windmill"));
    let r=rng(global::SEED+17);let placed=0;
    for attempt in 0..300 {
        if placed>=28 { break; }
        let x=r.range(-17,17);let z=r.range(-17,17);
        if river_dist(x,z)<3.1 || (x-9)**2+(z-6)**2<25 || (x-12.5)**2+(z+2)**2<20 { continue; }
        let seed=global::SEED*100+placed;
        let tree=if biome=="desert" {cactus(seed)}
                 else if biome=="winter" || placed%5==0 {scenery::pine(seed)}
                 else {scenery::tree(seed,if biome=="autumn" {true}else{placed%9==0})};
        let tree=if biome=="autumn" {tree.paint_where(|q|q.y>1.4,hx(0xc8582a))} else {tree};
        p.push(tree.named("grove_"+placed.to_string()).scale(r.range(0.8,1.15)).move(x,height(x,z)-0.08,z));placed+=1;
    }
    join(p)
}
fn build() { build_biome("spring") }
