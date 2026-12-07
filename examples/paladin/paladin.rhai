// Order paladin, in the same six-head scale as the Python source.
const TITLE = "Paladin of the Order";
const EXPECT = #{height: [1.8,2.15]};
const RULER = 0.28;
const STYLE = "toon";
const VIEWS = ["front","side","back","three_quarter","game"];
const NOTES = ["Articulated steel armor, heraldic cloth, plume and back-mounted sword"];
const H=0.28;
const STEEL=[0.74,0.77,0.80]; const STEEL_D=[0.42,0.45,0.50];
const GOLD=[0.90,0.70,0.28]; const LEATHER=[0.45,0.28,0.17];
const NAVY=[0.14,0.17,0.27]; const DARK=[0.07,0.07,0.09];
const RED=[0.62,0.13,0.15]; const PLUME=[0.78,0.16,0.13];

fn j(x,y,z) { [x*global::H,y*global::H,z*global::H] }
fn shape(name,f,color,res) { sdf::mesh(f,#{res:res,color:color}).named(name).shade_smooth() }
fn sph(name,p,r,c) { sphere(1,28,20,c).scale(r[0],r[1],r[2]).move(p[0],p[1],p[2]).named(name).shade_smooth() }
fn cap(name,a,b,r,c) { shape(name,sdf::capsule(a,b,r),c,0.006).shade_smooth() }
fn plate(name,p,r,gap,ycut,color) {
    let e=sdf::ellipsoid(p,r);
    shape(name,sdf::slab_y(sdf::cut(sdf::shell(e,gap),e),ycut,()),color,0.0055).metallic()
}
fn cross_mesh(name,cy,z,size) {
    let x=size*0.16; let w=size*0.60; let top=size;
    let pts=[[-x,-top],[x,-top],[x,0.12*size],[w,0.12*size],[w,0.48*size],[x,0.48*size],[x,top],[-x,top],[-x,0.48*size],[-w,0.48*size],[-w,0.12*size],[-x,0.12*size]];
    sdf::mesh(sdf::polygon_extrusion(pts,0.0,0.006,0,0,0),#{res:0.004,color:global::GOLD}).move(0,cy,z).named(name).metallic()
}
fn build() {
    let p=[];
    // Cloth silhouette beneath the plates.
    p.push(sph("torso_undercoat",j(0,3.93,0),[0.23,0.49,0.15],global::NAVY));
    p.push(sph("neck",j(0,5.02,0),[0.07,0.15,0.07],[0.93,0.74,0.60]));
    p.push(shape("cape",sdf::slab_y(sdf::shell(sdf::ellipsoid(j(0,3.0,-0.1),[0.39,1.25,0.16]),0.011),1.65*global::H,4.5*global::H),global::RED,0.006));
    p.push(cross_mesh("cape_order_cross",3.6*global::H,-0.265,0.19).rotate("x",180).move(0,7.2*global::H,-0.53));
    p.push(plate("gorget",j(0,4.85,-0.02),[0.15,0.12,0.12],0.012,4.6*global::H,global::STEEL));
    let chest_rim=[[-0.25,0.94],[-0.225,1.33],[-0.18,1.40],[0.18,1.40],[0.225,1.33],[0.25,0.94],[0.16,0.90],[-0.16,0.90]];
    let chest_face=[[-0.222,0.97],[-0.198,1.33],[-0.158,1.37],[0.158,1.37],[0.198,1.33],[0.222,0.97],[0.15,0.94],[-0.15,0.94]];
    p.push(shape("breastplate_rim",sdf::polygon_extrusion(chest_rim,0.145,0.026,0.02,0,0),global::GOLD,0.0035).metallic());
    p.push(shape("breastplate",sdf::polygon_extrusion(chest_face,0.169,0.027,0.025,0,0),global::STEEL,0.0035).metallic());
    p.push(cross_mesh("order_cross",1.16,0.198,0.11));
    p.push(plate("plackart",j(0,3.55,0.13),[0.15,0.13,0.11],0.007,3.45*global::H,global::STEEL));
    p.push(sph("waist_leather",j(0,3.12,0.03),[0.18,0.13,0.135],global::LEATHER));
    p.push(box(0.36,0.07,0.045,global::GOLD).move(0,3.125*global::H,0.157).named("belt_buckle").metallic());
    p.push(cone(0.20,0.24,8,[0.30,0.10,0.12]).move(0,2.72*global::H,0).named("skirt_cloth"));
    let tab=[[-0.13,0.84],[0.13,0.84],[0.13,0.27],[0.0,0.17],[-0.13,0.27]];
    let tab_rim=[[-0.15,0.85],[0.15,0.85],[0.15,0.25],[0,0.14],[-0.15,0.25]];
    p.push(sdf::mesh(sdf::polygon_extrusion(tab_rim,0.192,0.012,0,0,0),#{res:0.0045,color:global::GOLD}).named("tabard_rim").metallic());
    p.push(sdf::mesh(sdf::polygon_extrusion(tab,0.207,0.012,0,0.004,18),#{res:0.0045,color:global::RED}).named("tabard"));
    p.push(cross_mesh("tabard_cross",2.15*global::H,0.224,0.07));
    // Helmet with eye slit, brow ridge, cheek plates and a five-feather crest.
    p.push(plate("helmet_shell",j(0,5.55,0),[0.135,0.155,0.145],0.017,5.40*global::H,global::STEEL));
    p.push(shape("visor",sdf::box(j(0,5.51,0.112),[0.14,0.065,0.045],0.025),global::STEEL_D,0.004).metallic());
    for s in [-1,1] { p.push(box(0.068,0.012,0.014,global::DARK).move(s*0.045,5.555*global::H,0.158).named("visor_eye_slit")); }
    for s in [-1,1] { p.push(plate("cheek_guard",j(s*0.105,5.40,0.01),[0.050,0.095,0.105],0.010,5.30*global::H,global::STEEL)); }
    for i in -2..3 {
        let x=i*0.025;
        let x=i*0.028;
        p.push(cap("plume_feather",[x,1.61,0.005],[x*1.8,1.87,-0.15],0.033-abs(i)*0.003,global::PLUME));
    }
    // Three stepped pauldrons and articulated arms.
    for s in [-1,1] {
        p.push(plate("pauldron",j(s*1.12,4.48,0),[0.24,0.19,0.22],0.014,4.45*global::H,global::STEEL));
        p.push(plate("pauldron_lame",j(s*1.24,4.22,0.015),[0.19,0.14,0.19],0.012,4.18*global::H,global::STEEL));
        p.push(sph("pauldron_rivet",j(s*1.12,4.53,0.18),[0.035,0.035,0.025],global::GOLD).metallic());
        p.push(cap("sleeve",j(s*1.12,4.4,-0.05),j(s*1.38,3.50,-0.08),0.085,global::NAVY));
        p.push(cap("vambrace",j(s*1.38,3.47,-0.08),j(s*1.45,2.72,0.08),0.092,global::STEEL).metallic());
        p.push(cylinder(0.101,0.035,20,global::GOLD).rotate("x",90).move(s*1.44*global::H,2.78*global::H,0.08*global::H).named("wrist_cuff").metallic());
        p.push(sph("elbow",j(s*1.40,3.49,0.10),[0.105,0.10,0.08],global::STEEL).metallic());
        p.push(sph("gauntlet",j(s*1.45,2.42,0.08),[0.11,0.14,0.095],global::STEEL_D).metallic());
        for k in 0..4 { p.push(cap("finger",j(s*(1.39+k*0.04),2.34,0.13),j(s*(1.39+k*0.04),2.19,0.13),0.023,global::STEEL_D)); }
        p.push(plate("cuisses",j(s*0.55,2.58,0),[0.16,0.34,0.14],0.014,2.25*global::H,global::STEEL));
        p.push(sph("knee",j(s*0.62,1.67,0.22),[0.13,0.13,0.08],global::STEEL).metallic());
        p.push(cap("greave",j(s*0.62,1.52,0.02),j(s*0.68,0.42,-0.02),0.092,global::STEEL).metallic());
        p.push(cap("boot",j(s*0.68,0.53,0.01),j(s*0.68,0.12,0.08),0.105,global::LEATHER));
        p.push(box(0.23*global::H,0.09*global::H,0.15*global::H,global::LEATHER).move(s*0.68*global::H,0.065*global::H,0.09*global::H).named("boot_toe"));
    }
    p.push(cap("sword_blade",j(0.15,3.90,-0.33),j(0.34,1.92,-0.55),0.036,global::STEEL).metallic());
    p.push(cap("sword_edge",j(0.15,3.90,-0.365),j(0.34,1.92,-0.585),0.008,global::STEEL_D));
    p.push(box(0.36,0.06,0.055,global::GOLD).rotate("z",28).move(0.17*global::H,3.24*global::H,-0.38*global::H).named("sword_guard").metallic());
    p.push(cap("sword_grip",j(0.12,3.2,-0.38),j(0.04,2.91,-0.38),0.035,global::LEATHER));
    join(p)
}
