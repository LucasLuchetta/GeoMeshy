// V3 continuity study: same indexed geometry as V2; diagnostic comparison.
// Single-body examples retain the 1936-triangle budget.
const TITLE = "topographic human body v3 comparison";
const STYLE = "toon";
fn build(){
    let o=#{height:1.8,build:1.0,definition:0.7,color:0xB9B5A5,smooth:false};
    let a=topographic_human_body_v2(o);
    let r=topographic_body_continuity(o,0.8);
    let mask=a.body_continuity_mask(o);
    join([a.named("v2_original").move(-1.2,0,0),
        r.mesh.named("v3_continuity"),
        a.mask_preview(mask).named("junction_mask").move(1.2,0,0)])
}
