// Generic remesh comparison, no character library.
const TITLE = "Triangular remeshing";
const STYLE = "toon";

fn build() {
    let source=icosphere(0.6,2,0x7598ac).scale(1.6,0.65,1);
    let fitted=source.isotropic_remesh(#{target_length:0.13,iterations:3,
        feature_angle:60,relax_strength:0.35,reproject:true});
    join([source.move(-1.15,0.65,0).named("input"),
          fitted.move(1.15,0.65,0).named("remeshed")])
}
