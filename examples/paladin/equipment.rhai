// Equipment set: sword, heater shield, banner.
const TITLE = "Paladin · equipment";
const EXPECT = #{height: [1.6,2.4]};
const RULER = 0.28;
const STYLE = "toon";
const VIEWS = ["front","side","three_quarter"];
const NOTES = ["Sword, shield and banner are separate attachable props"];
const STEEL=[0.78,0.8,0.84]; const STEEL_D=[0.3,0.31,0.35];
const GOLD=[0.86,0.62,0.22]; const RED=[0.66,0.1,0.1];
const LEATHER=[0.4,0.24,0.15]; const BLUE=[0.2,0.45,0.85];

fn cross_mask(q,cy,s,zmin) {
    let x=q.x; let y=q.y-cy;
    let v=abs(x)<0.16*s && abs(y)<s;
    let h=abs(y-0.3*s)<0.16*s && abs(x)<0.6*s;
    let tips=hypot(abs(x)-0.6*s,y-0.3*s)<0.2*s || hypot(x,y-s)<0.2*s;
    q.z>zmin && (v||h||tips)
}
fn sword() {
    let blade=join([box(0.075,0.85,0.016,global::STEEL).move(0,0.55,0),
      cone(0.053,0.14,4,global::STEEL).scale(1,1,0.3).rotate("y",45).move(0,0.975,0)]);
    let fuller=box(0.018,0.7,0.02,global::STEEL_D).move(0,0.5,0);
    let guard=sdf::mesh(sdf::smooth([sdf::capsule([-0.14,0.11,0],[0.14,0.11,0],0.018),sdf::sphere([0,0.11,0],0.034)],0.02),#{res:0.004,color:global::GOLD});
    let gem=sphere(0.017,10,6,global::BLUE).move(0,0.11,0.03);
    let grip=cylinder(0.02,0.18,10,global::LEATHER);
    let pommel=sphere(0.032,12,8,global::GOLD).move(0,-0.03,0);
    join([blade.named("blade"),fuller.named("fuller"),guard.named("guard").metallic(),
          gem.named("gem"),grip.named("grip"),pommel.named("pommel")])
}
fn shield() {
    let outline=[[-0.24,0.6],[0.24,0.6],[0.24,0.32],[0.235,0.275],[0.22,0.235],[0.195,0.19],[0.16,0.135],[0.11,0.075],[0.055,0.025],[0,0],[-0.055,0.025],[-0.11,0.075],[-0.16,0.135],[-0.195,0.19],[-0.22,0.235],[-0.235,0.275],[-0.24,0.32]];
    let inset=[[-0.20,0.56],[0.20,0.56],[0.20,0.32],[0.195,0.275],[0.18,0.235],[0.155,0.19],[0.12,0.135],[0.075,0.085],[0.035,0.055],[0,0.045],[-0.035,0.055],[-0.075,0.085],[-0.12,0.135],[-0.155,0.19],[-0.18,0.235],[-0.195,0.275],[-0.20,0.32]];
    let rim=sdf::mesh(sdf::polygon_extrusion(outline,0,0.012,0.25,0,0),#{res:0.004,color:global::GOLD}).named("rim");
    let face=sdf::mesh(sdf::polygon_extrusion(inset,0.008,0.009,0.25,0,0),#{res:0.004,color:global::STEEL_D})
      .paint_where(|q| cross_mask(q,0.32,0.13,0.005),global::GOLD).named("shield");
    join([rim.metallic(),face.metallic()]).move(0,0.3,0)
}fn banner() {
    let pole=cylinder(0.018,2,10,global::LEATHER).named("pole");
    let finial=cone(0.035,0.12,4,global::GOLD).move(0,2,0).named("finial");
    let bar=box(0.42,0.03,0.03,global::GOLD).move(0,1.82,0).named("bar");
    let shape=[[-0.18,1.8],[0.18,1.8],[0.18,1.18-0.6*0.18],[0,1.18],[-0.18,1.18-0.6*0.18]];
    let cloth=sdf::mesh(sdf::polygon_extrusion(shape,0.03,0.006,0,0.03,14),#{res:0.004,color:global::RED})
      .paint_where(|q| cross_mask(q,1.5,0.11,-1),global::GOLD).named("banner");
    join([pole,finial,bar,cloth])
}fn build_parts() {
    #{ sword: sword().move(-0.55,0.4,0), shield: shield().move(0,0.55,0), banner: banner().move(0.55,0,0) }
}
fn build() { join(build_parts().values()) }
