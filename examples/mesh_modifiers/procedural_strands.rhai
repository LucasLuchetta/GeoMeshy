// Generic guide-based strand study, no scalp or character library.
const TITLE = "Procedural strand operators";
const STYLE = "toon";
fn build(){
    let g=catmull_rom([[0,0.1,0],[0.05,0.45,0],[0.22,0.85,0],[0.18,1.15,0.1]],8);
    let lock=hair_lock(g,#{width:0.12,depth:0.055,samples:24,sides:8,tip_scale:0.04,color:0x7a462e});
    let bundle=hair_bundle(g,#{count:18,width:0.018,depth:0.012,spread:0.09,tip_spread:0.15,
        samples:20,sides:5,color:0x925c3e,seed:14,max_triangles:4000});
    let curled=curl_guide(g,0.055,2,64);
    let ribbon=hair_ribbon(curled,#{width:0.07,samples:48,twist_deg:45,color:0xc49a68});
    join([lock.move(-0.7,0,0).named("lock").shade_smooth(),
          bundle.move(0,0,0),
          ribbon.move(0.7,0,0).named("ribbon")])
}
