// Same geometry and seed, different refinement filters. Not an art asset.
const TITLE = "Surface refinement - original versus filters";
const STYLE = "toon";
fn build(){
    let raw=icosphere(0.36,4,0xb88968).displace_noise(0.014,22,17);
    let o=#{strength:0.55,iterations:8,feature_angle:100,max_displacement:0.035};
    let clean=raw.refine_surface("despeckle",#{strength:0.5,iterations:3,feature_angle:120,spike_threshold:0.003});
    let bilateral=clean.refine_surface("polish",o);
    let hc=clean.refine_surface("hc",o);
    let compensated=bilateral.preserve_volume(raw,0.9,#{strength:0.5,iterations:8,feature_angle:100,max_displacement:0.015});
    join([raw.move(-1.35,0.45,0).named("original"),
          bilateral.move(-0.45,0.45,0).named("bilateral"),
          hc.move(0.45,0.45,0).named("hc"),
          compensated.move(1.35,0.45,0).named("volume_compensated")])
}
