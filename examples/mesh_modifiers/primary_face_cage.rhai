// Direct level-zero head, no volumetric extraction or decimation.
// Evaluate the planes, silhouette and regularity, not microdetails.
const TITLE = "Primary face cage - direct 1920 triangles";
const STYLE = "toon";
fn build(){
    primary_face_cage(#{
        height:0.28,width:0.200,depth:0.214,
        jaw:1.18,cheek:1.02,brow:0.90,nose:0.88,lip:0.85,
        eye_gap_ratio:1.0,ears:true,max_triangles:2000,color:0x999999
    })
}
