// Generic cloth panel falling over a closed obstacle.
const TITLE = "Position-based cloth drape";
const STYLE = "toon";
fn build(){
    let obstacle=icosphere(0.48,3,0x647f98).move(0,0.5,0);
    let panel=box(1.15,0.02,1.15,0xd9ab6e).select_facing([0,1,0],1)
        .subdivide(4,false).move(0,1.04,0);
    let s=panel.cloth_state();
    let d=s.cloth_simulate(obstacle.solid_index(),
        #{steps:80,iterations:10,stretch:0.98,bend:0.25,damping:0.08,clearance:0.015});
    join([obstacle.named("obstacle"),d.cloth_mesh().named("cloth").shade_smooth()])
}
