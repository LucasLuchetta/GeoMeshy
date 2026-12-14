// Opt-in procedural face; dimensions are in meters. No imported base.
const TITLE = "Mathematical craniofacial V2";
const STYLE = "toon";
fn build(){
    facial_surface(#{
        mathematical:true,
        width:0.202,height:0.28,depth:0.224,
        jaw:1.35,cheek:1.10,brow:1.15,nose:0.85,
        skull_exponent:2.4,jaw_exponent:3.6,plane_strength:0.35,
        eye_gap_ratio:1.0,eye_scale:1.12,eye_tilt_deg:6,
        eye_open:0.55,mouth_open:0.05,mouth_width_ratio:0.36,
        segments:128,rows:64,
        skin:0xD5A385,lips:0xAD7566,sclera:0xF5EEE5,iris:0x62472E,
        ears:true,eyes:true
    })
}
