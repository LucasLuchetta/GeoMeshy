// Synthetic calibrated multi-view reference. All observations are generated
// from a different procedural preset; no imported mesh or external image.
const TITLE = "Multi-view facial fitting";
const STYLE = "toon";
fn build(){
    let initial=facial_preset_v5("neutral");
    let target=facial_preset_v5("angular");
    let cameras=[
        #{yaw:0.0,scale:1800.0,cx:512.0,cy:512.0},
        #{yaw:90.0,scale:1800.0,cx:512.0,cy:512.0},
        #{yaw:-40.0,pitch:8.0,scale:1200.0,distance:0.65,cx:512.0,cy:512.0}
    ];
    let views=[];
    for c in cameras {
        let l=project_facial_landmarks(target.face,target.detail,c);
        views.push(#{camera:c,normalization:504.0,weight:1.0,landmarks:l});
    }
    let fit=fit_facial_multiview(initial.face,initial.detail,views,
        #{passes:10,huber:0.025,regularization:0.00001});
    anatomical_face_v5(fit.face,fit.detail,2)
}
