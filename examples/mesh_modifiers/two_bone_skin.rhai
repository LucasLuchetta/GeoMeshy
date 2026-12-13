// Generic two-joint flexible beam. No anatomy-specific library.
const TITLE = "Two bone skinning";
const STYLE = "toon";

fn build_skin(){
    let r=rig();
    r.bone("root","",[0,0,0],[0,0.75,0]);
    r.bone("tip","root",[0,0.75,0],[0,1.5,0]);
    let model=box(0.23,1.5,0.23,0x789eb7).move(0,0.75,0)
        .subdivide(4,false).named("beam").shade_smooth();
    model.bind_distance(r,0.08,4).smooth_weights(0.25,2)
}

fn build(){
    let s=build_skin();
    let r=rig();
    r.bone("root","",[0,0,0],[0,0.75,0]);
    r.bone("tip","root",[0,0.75,0],[0,1.5,0]);
    let p=r.bind_pose();
    p.rotate_bone("tip",[0,0,1],35);
    join([s.rest_mesh().move(-0.65,0,0).named("rest"),
          s.skin_pose(p).move(0.65,0,0).named("posed")])
}
