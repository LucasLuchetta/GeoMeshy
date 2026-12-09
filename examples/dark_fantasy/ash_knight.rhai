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
fn build() {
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
