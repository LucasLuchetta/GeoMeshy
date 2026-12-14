// Compare a softer anime-oriented preset, with colored spherical eyes.
const TITLE = "Anatomical face V5 - anime";
const STYLE = "toon";
fn build(){
    let p=facial_preset_v5("anime");
    let o=p.face;
    o.color=0xD5A385;
    anatomical_face_v5(o,p.detail,2,0xF4EEE7,0x62472E)
}
