// Synthetic target study: obtain landmarks from a procedural variant,
// fit another procedural head to those targets, then build the result.
// No external meshes or image landmarks.
const TITLE = "V5 deterministic landmark fitting study";
const STYLE = "toon";
fn build(){
    let initial=facial_preset_v5("neutral");
    let target=facial_preset_v5("angular");
    let anchors=anatomical_face_v5_landmarks(target.face,target.detail);
    let fit=fit_facial_landmarks_v5(initial.face,initial.detail,anchors,6);
    let o=fit.face;
    o.res=0.0032; o.max_triangles=250000;
    anatomical_face_v5(o,fit.detail,1)
}
