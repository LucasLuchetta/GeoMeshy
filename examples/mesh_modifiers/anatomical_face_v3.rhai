// Experimental continuous facial sculpt. Gray clay, no hair or color masks.
// Explicit 250k cap allows the denser tetrahedral fallback; resolution is unchanged.
// All dimensions are meters. Compare front, profile and three-quarter views.
const TITLE = "Anatomical face V3 - neutral clay study";
const STYLE = "toon";
fn build(){
    anatomical_face_v3(#{
        height:0.28,width:0.202,depth:0.224,
        jaw:1.12,cheek:1.05,brow:0.95,nose:0.95,lip:0.9,
        eye_open:0.70,eye_gap_ratio:1.0,eye_tilt_deg:5.0,
        ears:true,res:0.0028,max_triangles:250000,color:0x999999
    })
}
