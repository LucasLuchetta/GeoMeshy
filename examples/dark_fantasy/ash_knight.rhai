// Closed armor pieces, rigid animation pivots, and swappable weapon kit.
// Each named mesh part receives a single rigid joint weight in GLB.
const TITLE = "Ash Knight";
const STYLE = "toon";
const VIEWS = ["front","side","back","game"];
const EXPECT = #{height:[1.75,2.15]};
export const RIG = #{skin:true,joints: #{
    cuirass: #{pivot:[0,1.1,0]},
    helmet: #{parent:"cuirass",pivot:[0,1.62,0]},
    cape: #{parent:"cuirass",pivot:[0,1.50,-0.16]},
    arm_l: #{parent:"cuirass",pivot:[-0.32,1.43,0]},
    arm_r: #{parent:"cuirass",pivot:[0.32,1.43,0]},
    shield: #{parent:"arm_l",pivot:[-0.49,1.05,0.10]},
    sword: #{parent:"arm_r",pivot:[0.49,1.02,0.15]},
    leg_l: #{pivot:[-0.14,0.88,0]},
    leg_r: #{pivot:[0.14,0.88,0]}
}, animations: [
    #{name:"Idle",tracks:[#{part:"cape",axis:[1,0,0],keys:[[0,0],[0.75,4],[1.5,0]]}]},
    #{name:"Walk",tracks:[
       #{part:"leg_l",axis:[1,0,0],keys:[[0,20],[0.4,-20],[0.8,20]]},
       #{part:"leg_r",axis:[1,0,0],keys:[[0,-20],[0.4,20],[0.8,-20]]},
       #{part:"arm_l",axis:[1,0,0],keys:[[0,-12],[0.4,12],[0.8,-12]]},
       #{part:"arm_r",axis:[1,0,0],keys:[[0,12],[0.4,-12],[0.8,12]]}
    ]}
]};
const STEEL=[0.36,0.39,0.47]; const BRASS=[0.72,0.53,0.25]; const CLOTH=[0.29,0.08,0.12]; const DARK=[0.10,0.09,0.13];
fn df_armor(s) {
    let x=s*0.39;
    join([
        sphere(0.20,12,8,global::STEEL).scale(1,0.72,0.91).move(s*0.31,1.43,0).metallic(),
        sphere(0.15,10,7,global::BRASS).scale(1,0.48,0.95).move(s*0.36,1.36,0).metallic(),
        capsule(0.092,0.37,12,6,global::DARK).rotate("z",s*12).move(x,1.20,0),
        capsule(0.101,0.32,12,6,global::STEEL).rotate("z",s*15).move(s*0.47,1.00,0.035).metallic(),
        sphere(0.10,12,8,global::DARK).move(s*0.49,0.90,0.08)
    ]).named(if s<0 {"arm_l"}else{"arm_r"}).metallic()
}
fn df_leg(s) {
    let x=s*0.14;
    join([
        capsule(0.125,0.45,12,6,global::DARK).move(x,0.68,0),
        sphere(0.13,12,7,global::STEEL).scale(1,1,0.73).move(x,0.46,0.09).metallic(),
        capsule(0.10,0.39,12,6,global::STEEL).move(x,0.27,0).metallic(),
        roundbox(0.24,0.14,0.36,0.045,global::DARK).move(x,0.08,0.08)
    ]).named(if s<0 {"leg_l"}else{"leg_r"}).metallic()
}
fn df_cape() {
    // Solid folded cloth with a tapered shoulder and flared hem.
    let v=[];let f=[];let n=10;
    for k in 0..2 { for j in 0..2 { for i in 0..n+1 {
        let u=i*2.0/n-1;let w=if j==0 {0.23}else{0.40};
        v.push([u*w,if j==0 {1.49}else{0.39+0.055*cos(u*9)},-0.17-j*0.15+sin(u*12)*0.028+k*0.025]);
    }}}
    let row=n+1;let half=2*row;
    for k in 0..2 { for i in 0..n {
        let a=k*half+i;let b=a+row;
        if k==0 { f.push([a,b,a+1]);f.push([a+1,b,b+1]); }
        else { f.push([a,a+1,b]);f.push([a+1,b+1,b]); }
    }}
    for j in 0..2 { for i in 0..n {
        let a=j*row+i;let b=a+half;
        if j==0 { f.push([a,a+1,b]);f.push([a+1,b+1,b]); }
        else { f.push([a,b,a+1]);f.push([a+1,b,b+1]); }
    }}
    for i in [0,n] {
        let a=i;let b=i+row;let c=i+half;let d=c+row;
        if i==0 { f.push([a,c,b]);f.push([b,c,d]); }
        else { f.push([a,b,c]);f.push([b,d,c]); }
    }
    mesh(v,f,global::CLOTH).outward().named("cape")
}
fn df_sword() {
    let p=[];
    // Diamond cross-section blade, real volume and tapered point.
    let v=[[-0.095,0,0],[0,0,0.035],[0.095,0,0],[0,0,-0.035],[-0.068,-0.88,0],[0,-0.88,0.025],[0.068,-0.88,0],[0,-0.88,-0.025],[0,-1.07,0]];
    let f=[[0,2,1],[0,3,2]];
    for i in 0..4 { let j=(i+1)%4;f.push([i,j,j+4]);f.push([i,j+4,i+4]);f.push([i+4,j+4,8]); }
    p.push(mesh(v,f,[0.65,0.68,0.74]).outward().metallic());
    p.push(box(0.32,0.06,0.08,global::BRASS).metallic());
    p.push(cylinder(0.038,0.19,10,global::DARK).move(0,0.11,0));
    p.push(sphere(0.048,8,6,global::BRASS).move(0,0.23,0).metallic());
    join(p).rotate("z",22).move(0.49,1.02,0.20).named("sword").metallic()
}
fn df_hero_base() {
    let p=[];
    p.push(join([
        sphere(1,16,12,global::STEEL).scale(0.31,0.35,0.18).move(0,1.26,0).metallic(),
        sphere(1,14,8,global::DARK).scale(0.22,0.23,0.14).move(0,0.94,0),
        box(0.42,0.08,0.29,global::BRASS).move(0,0.94,0).metallic(),
        box(0.085,0.31,0.045,global::BRASS).move(0,1.28,0.18).metallic(),
        box(0.27,0.06,0.045,global::BRASS).move(0,1.34,0.18).metallic()
    ]).named("cuirass").metallic());
    p.push(join([
        sphere(1,16,12,global::STEEL).scale(0.145,0.19,0.145).move(0,1.77,0).metallic(),
        box(0.23,0.042,0.12,global::DARK).move(0,1.78,0.105),
        box(0.025,0.14,0.025,global::BRASS).move(0,1.78,0.168).metallic(),
        cone(0.058,0.22,8,global::BRASS).rotate("z",-35).move(-0.13,1.91,0).metallic(),
        cone(0.058,0.22,8,global::BRASS).rotate("z",35).move(0.13,1.91,0).metallic()
    ]).named("helmet").metallic());
    p.push(df_cape());p.push(df_armor(-1));p.push(df_armor(1));p.push(df_leg(-1));p.push(df_leg(1));p.push(df_sword());
    p.push(join([
        cylinder(0.27,0.07,8,global::BRASS).rotate("x",90).move(-0.49,1.05,0.25).metallic(),
        cylinder(0.23,0.085,8,global::DARK).rotate("x",90).move(-0.49,1.05,0.28),
        sphere(0.09,10,6,global::BRASS).scale(1,1,0.5).move(-0.49,1.05,0.34).metallic()
    ]).named("shield").metallic());
    join(p)
}

// Variations share armor articulation and exact pivots; geometry and
// equipment vary, but these are not six independent anatomical base meshes.
fn df_class_weapon(kind) {
    let p=[];let dark=global::DARK;let brass=global::BRASS;let steel=global::STEEL;
    if kind=="templar" {
        p.push(cylinder(0.04,0.92,10,dark).move(0,-0.32,0));
        p.push(sphere(0.16,8,6,steel).move(0,-0.81,0));
        for k in 0..6 { let a=radians(k*60);p.push(cone(0.07,0.15,5,brass).rotate("z",90).rotate("y",-k*60).move(cos(a)*0.17,-0.81,sin(a)*0.17)); }
    } else if kind=="ranger" {
        let pts=[];let radii=[];
        for i in 0..13 { let a=radians(-90+i*15);pts.push([0.19*cos(a),0.67*sin(a),0.0]);radii.push(0.028); }
        p.push(tube(pts,radii,8,hx(0x7b5735)));
        p.push(tube([[0,-0.67,0],[0.035,0,0],[0,0.67,0]],[0.009,0.009,0.009],5,hx(0xb5a47d)));
        p.push(cylinder(0.038,0.20,10,dark));
    } else if kind=="mage" {
        p.push(cylinder(0.045,1.65,10,hx(0x49343a)).move(0,-0.15,0));
        p.push(torus(0.16,0.035,14,8,brass).rotate("x",90).move(0,0.78,0));
        p.push(join([cone(0.115,0.25,5,hx(0x54b9d9)).move(0,0.93,0),cone(0.115,0.25,5,hx(0x54b9d9)).rotate("x",180).move(0,0.68,0)]));
    } else if kind=="berserker" {
        p.push(cylinder(0.052,1.13,10,dark).move(0,-0.34,0));
        let v=[[-0.02,-0.49,-0.045],[0.35,-0.37,-0.045],[0.45,-0.65,-0.045],[0.34,-0.93,-0.045],[-0.02,-0.78,-0.045],
               [-0.02,-0.49,0.045],[0.35,-0.37,0.045],[0.45,-0.65,0.045],[0.34,-0.93,0.045],[-0.02,-0.78,0.045]];
        let f=[[0,2,1],[0,3,2],[0,4,3],[5,6,7],[5,7,8],[5,8,9]];
        for i in 0..5 { let j=(i+1)%5;f.push([i,j,j+5]);f.push([i,j+5,i+5]); }
        p.push(mesh(v,f,steel).outward());
        p.push(cylinder(0.08,0.20,8,brass).move(0,-0.63,0));
    } else {
        p.push(cylinder(0.031,0.14,8,dark).move(0,0.08,0));
        p.push(box(0.19,0.04,0.065,brass));
        p.push(cone(0.072,0.43,4,steel).rotate("x",180).move(0,-0.22,0));
    }
    let m=join(p);
    if kind=="mage" { return m.move(0.49,1.02,0.20).named("sword"); }
    m.rotate("z",if kind=="ranger" {0}else{12}).move(0.49,1.02,0.20).named("sword").metallic()
}
fn df_class_offhand(kind) {
    let p=[];
    if kind=="templar" {
        p.push(roundbox(0.46,0.80,0.10,0.045,hx(0xc0ab77)).move(-0.49,1.07,0.28));
        p.push(roundbox(0.37,0.70,0.105,0.035,hx(0x554c53)).move(-0.49,1.07,0.31));
        p.push(box(0.055,0.52,0.035,global::BRASS).move(-0.49,1.07,0.38));
        p.push(box(0.28,0.055,0.035,global::BRASS).move(-0.49,1.19,0.38));
    } else if kind=="ranger" {
        // Small forearm bracer; bow is the primary weapon.
        p.push(roundbox(0.17,0.23,0.08,0.025,hx(0x6c5137)).move(-0.49,1.05,0.18));
    } else if kind=="mage" {
        p.push(sphere(0.12,8,6,hx(0x9b82e2)).move(-0.49,1.05,0.20));
        p.push(torus(0.17,0.025,12,6,global::BRASS).rotate("x",90).move(-0.49,1.05,0.20));
    } else if kind=="berserker" {
        p.push(cylinder(0.15,0.095,8,global::STEEL).rotate("x",90).move(-0.49,1.05,0.22));
        p.push(cone(0.085,0.17,6,global::BRASS).rotate("x",90).move(-0.49,1.05,0.31));
    } else {
        p.push(cylinder(0.03,0.15,8,global::DARK).move(-0.49,1.08,0.20));
        p.push(box(0.18,0.04,0.06,global::BRASS).move(-0.49,1.0,0.20));
        p.push(cone(0.07,0.40,4,global::STEEL).rotate("x",180).move(-0.49,0.78,0.20));
    }
    let m=join(p).named("shield");
    if kind=="mage" { return m.glowing(); }
    m.metallic()
}
fn df_class_helmet(kind) {
    let col=if kind=="templar" {hx(0x9a9a9b)}else if kind=="ranger" {hx(0x53634b)}else if kind=="mage" {hx(0x48405b)}else if kind=="berserker" {hx(0x604b47)}else{hx(0x242630)};
    let p=[sphere(1,16,12,col).scale(0.145,0.19,0.145).move(0,1.77,0)];
    p.push(box(0.22,0.042,0.12,global::DARK).move(0,1.78,0.105));
    if kind=="mage" {
        p.push(cone(0.23,0.40,9,col).move(0,2.04,-0.03));
        p.push(cylinder(0.29,0.045,12,hx(0x624d78)).move(0,1.87,0));
    } else if kind=="berserker" {
        for d in [-1,1] {
            p.push(cone(0.085,0.34,7,hx(0xc4b091)).rotate("z",d*55).move(d*0.20,1.92,0));
        }
    } else if kind=="templar" {
        p.push(box(0.03,0.21,0.04,global::BRASS).move(0,1.78,0.17));
        p.push(box(0.22,0.035,0.035,global::BRASS).move(0,1.85,0.17));
        p.push(cylinder(0.055,0.15,8,hx(0xe2d8bc)).move(0,1.98,0));
    } else {
        p.push(cone(0.17,0.20,8,col).move(0,1.92,-0.04));
    }
    let m=join(p).named("helmet");
    if kind=="templar" || kind=="berserker" { return m.metallic(); }
    m
}
fn build_class(kind) {
    let original=df_hero_base();
    if kind=="knight" { return original; }
    let c=if kind=="templar" {hx(0x978a77)}else if kind=="ranger" {hx(0x465d4b)}else if kind=="mage" {hx(0x4d456f)}else if kind=="berserker" {hx(0x78513d)}else{hx(0x2b303d)};
    let cloth=if kind=="templar" {hx(0x9e8f6f)}else if kind=="ranger" {hx(0x304733)}else if kind=="mage" {hx(0x46345f)}else if kind=="berserker" {hx(0x613122)}else{hx(0x202536)};
    let p=[];
    for part in ["cuirass","arm_l","arm_r","leg_l","leg_r","cape"] {
        let layer=original.layer(part);
        let tone=if part=="cape" {cloth}else{c};
        let m=layer.paint(tone).paint_where(|q| sin(q.y*16)>0.85,mix(tone,hx(0xbaa06b),0.28));
        if part=="cape" || kind=="ranger" || kind=="mage" || kind=="assassin" { p.push(m); }
        else { p.push(m.metallic()); }
    }
    p.push(df_class_helmet(kind));p.push(df_class_weapon(kind));p.push(df_class_offhand(kind));
    join(p)
}
fn build() { build_class("knight") }
