// Synthetic two-view contour study, including calibrated landmarks.
const TITLE = "Procedural facial contour fitting";
const STYLE = "toon";
fn build(){
    let p=facial_preset_v5("neutral");
    let target=p.face;
    target.width=target.height*0.79;
    target.depth=target.height*0.85;
    target.nose=1.22;
    let r=#{crop:[0,0,400,400],width:24,height:24,depth_samples:40};
    let views=[];
    for yaw in [0,90]{
        let c=#{yaw:yaw,scale:1000,cx:200,cy:200};
        let rows=render_facial_silhouette(target,p.detail,c,r);
        let l=project_facial_landmarks(target,p.detail,c);
        views.push(#{camera:c,raster:r,rows:rows,normalization:280,landmarks:l});
    }
    let fit=fit_facial_contours(p.face,p.detail,views,#{passes:3,sample_budget:8000000});
    anatomical_face_v5(fit.face,fit.detail,1)
}
