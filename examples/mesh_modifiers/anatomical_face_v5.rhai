// Neutral material isolates anatomical geometry. Same dimensions and
// 250k cap as V4; 3.2 mm initial comparison, 2.8 mm can be tried explicitly.
const TITLE = "Anatomical face V5 - angular clay";
const STYLE = "toon";
fn build(){
    let p=facial_preset_v5("angular");
    let o=p.face;
    o.height=0.28; o.width=0.202; o.depth=0.224;
    o.res=0.0032; o.max_triangles=250000; o.color=0x999999;
    anatomical_face_v5(o,p.detail,2)
}
