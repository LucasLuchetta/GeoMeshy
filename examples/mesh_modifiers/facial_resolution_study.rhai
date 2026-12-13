// Geometry-only comparison: same analytic shape, low and medium density.
// Y up; +Z forward; no textures or imported character templates.
const TITLE = "Face surface resolution comparison";
const STYLE = "toon";
fn build(){
    let common=#{width:0.24,height:0.28,depth:0.22,jaw:1.15,cheek:0.85,brow:1.0,
        nose:1.15,eye_open:0.48,mouth_open:0.12,skin:0xc99570,lips:0x9b5f49,iris:0x5c492d};
    let low=common;low.segments=32;low.rows=16;
    let medium=common;medium.segments=64;medium.rows=32;
    join([facial_surface(low).move(-0.19,0.08,0),facial_surface(medium).move(0.19,0.08,0)])
}
