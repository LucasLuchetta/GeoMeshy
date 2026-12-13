// Generic projection demo: a planar mesh follows a curved target.
const TITLE = "Surface projection and offset";
const STYLE = "toon";

fn build() {
    let target = icosphere(0.8,3,0x66819e).named("target").shade_smooth();
    let panel = box(0.8,0.02,0.8).select_facing([0,1,0],1)
        .subdivide(4,false).move(0,0.95,0);
    let index = target.bvh();
    let fitted = panel.project_along(index,[0,-1,0],false,true,
        #{max_distance:0.7,offset:0.018,strength:1.0})
        .paint(0xe8b46f).named("fitted_panel").shade_smooth();
    join([target,fitted])
}
