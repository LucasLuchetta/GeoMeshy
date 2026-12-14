// Level zero: only the accepted V3 craniofacial shape. No hair,
// eyes as separate globes, microdetails or textures. 2000 triangles hard cap.
const TITLE = "Level zero - craniofacial base (2000 triangles)";
const STYLE = "toon";
fn build(){
    let reference=anatomical_face_v3(#{
        height:0.28,width:0.202,depth:0.224,
        jaw:1.12,cheek:1.05,brow:0.95,nose:0.95,lip:0.9,
        eye_open:0.70,eye_gap_ratio:1.0,eye_tilt_deg:5.0,
        ears:true,res:0.0045,max_triangles:100000,color:0x999999
    });
    let result=reference.build_base_mesh(#{
        target_triangles:2000,samples:8000,polish_passes:2,
        max_sample_error:0.035,max_rms_error:0.012,
        max_bounds_error:0.02,min_quality:0.005
    });
    result.mesh
}
