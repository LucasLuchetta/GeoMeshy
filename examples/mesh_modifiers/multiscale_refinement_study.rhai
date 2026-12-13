// Position-only multiscale denoising and reference-free patch repair.
const TITLE = "Multiscale polishing and patch repair";
const STYLE = "toon";
fn build(){
    let raw=icosphere(0.34,3,0xb88968).displace_noise(0.012,22,17);
    let o=#{strength:0.55,iterations:8,feature_angle:140,max_displacement:0.025};
    let filtered=raw.multiscale_polish([1,4,12],[0.15,0.65,1.0],true,o);
    let mask=raw.spatial_mask([[0,0,0.34]],0.095);
    let damaged=raw.inflate_masked(mask,-0.07,#{strength:0.75,iterations:8,feature_angle:140});
    let selection=damaged.spatial_mask([[0,0,0.31]],0.13);
    let repaired=damaged.repair_patch(selection,48,0.03,o);
    join([raw.move(-1.2,0.4,0).named("original"),
        filtered.move(-0.4,0.4,0).named("multiscale"),
        damaged.move(0.4,0.4,0).named("damaged"),
        repaired.move(1.2,0.4,0).named("harmonic_repair")])
}
