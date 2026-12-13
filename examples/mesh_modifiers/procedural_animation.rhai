// Generic articulated beam; no character or motion library.
const TITLE = "Procedural animation and IK";
const STYLE = "toon";

fn beam_rig(){
    let r=rig();
    r.bone("root","",[0,0,0],[0,0.75,0]);
    r.bone("tip","root",[0,0.75,0],[0,1.5,0]);
    r
}
fn build_skin(){
    let r=beam_rig();
    box(0.18,1.5,0.18,0x789eb7).move(0,0.75,0).subdivide(4,false)
        .named("beam").bind_distance(r,0.08,4).smooth_weights(0.25,2)
}
fn build_animations(){
    let r=beam_rig();
    let rest=r.bind_pose();
    let a=rest.ik_two_bone("root","tip",[0.75,1.1,0],[1,0.75,0],0.00001);
    let b=rest.ik_two_bone("root","tip",[-0.75,1.1,0],[-1,0.75,0],0.00001);
    let clip=animation_clip(r,"reach_cycle",2,"linear");
    clip.keyframe(0,rest);
    clip.keyframe(0.5,a.pose);
    clip.keyframe(1,rest);
    clip.keyframe(1.5,b.pose);
    clip.keyframe(2,rest);
    [clip]
}
fn build(){
    let skin=build_skin();
    let clips=build_animations();
    let c=clips[0];
    join([skin.skin_pose(c.sample_animation(0,false)).move(-1.8,0,0).named("rest"),
          skin.skin_pose(c.sample_animation(0.5,false)).named("right"),
          skin.skin_pose(c.sample_animation(1.5,false)).move(1.8,0,0).named("left")])
}
