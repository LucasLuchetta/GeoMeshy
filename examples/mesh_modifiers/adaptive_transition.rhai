// Generic topology demo: two uncapped sweeps with different ring counts.
const TITLE = "Adaptive sweep transition";
const STYLE = "studio";

fn build() {
    let a = sweep_profile_open([[0,0,0],[0,0.6,0]],
        ellipse_profile(0.24,0.24,8),1,0,0x8598b1).named("lower");
    let b = sweep_profile_open([[0,0.9,0],[0,1.4,0]],
        ellipse_profile(0.16,0.16,15),1,0,0x8598b1).named("upper");
    // Loops of joined meshes are in vertex-index order.
    // a bottom=0, a top=1, b bottom=2, b top=3.
    let m = join([a,b]).bridge_adaptive(1,2,0x8598b1);
    m.fill_boundary(0,0.00001,0x8598b1).fill_boundary(0,0.00001,0x8598b1)
}
