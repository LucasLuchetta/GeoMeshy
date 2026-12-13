// Arm volume study: analytic muscles blended into the graph field before meshing.
const TITLE = "Implicit arm anatomy";
const STYLE = "toon";

fn build() {
    let g = skeleton_graph();
    g.node("shoulder",[0,0.73,0],0.072);
    g.node("elbow",[0.035,0.41,0],0.042);
    g.node("wrist",[0.07,0.14,0.01],0.027);
    g.chain(["shoulder","elbow","wrist"]);
    let base=g.skin_field(#{smoothness:0.012,samples:5});
    let biceps=sdf::muscle_volume([0,0.69,0.025],[0.035,0.43,0.025],
        [0.024,0.017],[0.053,0.052],0.45,[1,0,0]);
    let triceps=sdf::muscle_volume([0,0.72,-0.028],[0.035,0.43,-0.016],
        [0.029,0.017],[0.054,0.045],0.40,[1,0,0]);
    let forearm=sdf::muscle_volume([0.035,0.43,0.015],[0.07,0.15,0.01],
        [0.025,0.012],[0.043,0.043],0.28,[1,0,0]);
    let f=sdf::smooth([base,biceps,triceps,forearm],0.015);
    let f=sdf::gaussian_offset(f,[0.035,0.41,0.06],[0.04,0.032,0.04],-0.006);
    sdf::mesh(f,#{lo:[-0.15,0.05,-0.15],hi:[0.22,0.86,0.15],
        res:0.009,color:0xc99779,smooth_iter:1}).named("arm").shade_smooth()
}
