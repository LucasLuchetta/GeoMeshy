// Compare authored surface details with the same procedural base.
const TITLE = "Advanced artistic refinement";
const STYLE = "toon";
fn build(){
    let raw=icosphere(0.34,4,0xb88968);
    let o=#{strength:0.6,iterations:8,feature_angle:150,max_displacement:0.025};
    let mask=raw.spatial_mask([[0,0,0.34]],0.23);
    let planar=raw.sculpt_flatten(mask,[0,0,0.315],[0,0,1],o);
    let detailed=raw.subdivide_detail(mask,0.1,0.025,7000,o);
    let local=detailed.spatial_mask([[0,0,0.34]],0.23);
    let grooves=detailed.sculpt_grooves(local,[0,0,0],[1,0,0],0.09,0.012,o);
    let half=detailed.sculpt_layer(grooves,local,0.5,o);
    join([raw.move(-1.2,0.4,0).named("original"),
          planar.move(-0.4,0.4,0).named("planar"),
          half.move(0.4,0.4,0).named("half_detail"),
          grooves.move(1.2,0.4,0).named("directional_grooves")])
}
