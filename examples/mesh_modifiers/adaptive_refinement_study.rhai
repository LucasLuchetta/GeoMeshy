// Compare adaptive polish with an explicit roughness diagnostic.
const TITLE = "Adaptive surface refinement";
const STYLE = "toon";
fn build(){
    let raw=icosphere(0.34,3,0xb88968).displace_noise(0.012,22,17);
    let o=#{strength:0.55,iterations:5,feature_angle:120,max_displacement:0.018};
    let mask=raw.roughness_mask(0.025,0.12,o).mask_feather(0.05,o);
    let diagnostic=raw.mask_preview(mask);
    let polished=raw.refine_masked("polish",mask,o);
    let normal_filtered=raw.normal_polish(mask,40,5,o);
    join([raw.move(-1.2,0.4,0).named("raw"),
        diagnostic.move(-0.4,0.4,0).named("roughness_mask"),
        polished.move(0.4,0.4,0).named("adaptive_polish"),
        normal_filtered.move(1.2,0.4,0).named("normal_polish")])
}
