//! glTF 2.0 skin export. Mesh positions are in bind space; each emitted
//! corner receives the influence of its original indexed vertex.
use geomeshy_mesh::rig::{Skin,AnimationClip,Interpolation};
use serde_json::{json,Value};
use crate::{pack_glb,unpack_glb,to_glb,Result,ExportError};

pub(super) fn append(doc:&mut Value,bin:&mut Vec<u8>,bytes:&[u8],component:u32,count:usize,kind:&str,target:Option<u32>)->usize{
    bin.resize(bin.len().next_multiple_of(4),0);
    let offset=bin.len();
    bin.extend_from_slice(bytes);
    let views=doc["bufferViews"].as_array_mut().unwrap();
    let view=views.len();
    let mut v=json!({"buffer":0,"byteOffset":offset,"byteLength":bytes.len()});
    if let Some(t)=target{v["target"]=json!(t);}
    views.push(v);
    let accessors=doc["accessors"].as_array_mut().unwrap();
    let idx=accessors.len();
    accessors.push(json!({"bufferView":view,"componentType":component,"count":count,"type":kind}));
    idx
}

/// Export bind geometry with JOINTS_0, WEIGHTS_0, one skin, joint nodes
/// and column-major inverse bind matrices. Uses flat corner geometry
/// to preserve exact source positions and per-corner weight provenance.
/// No animation clips are emitted yet.
pub fn to_skinned_glb(skin:&Skin)->Result<Vec<u8>>{
    let mut mesh=skin.mesh().clone();
    mesh.smooth.clear();
    if let Some(g)=&mut mesh.groups{g.retain(|x|x.start<x.end);}
    let layers=mesh.layers();
    let (mut doc,mut bin)=unpack_glb(&to_glb(&mesh))?;
    let base=doc["nodes"].as_array().unwrap().len();
    for (mi,(_,faces)) in layers.iter().enumerate(){
        let mut joints=Vec::with_capacity(faces.len()*3*8);
        let mut weights=Vec::with_capacity(faces.len()*3*16);
        for &fi in faces{
            for &vi in &mesh.f[fi]{
                let w=skin.weights()[vi as usize];
                for j in w.joints{joints.extend(j.to_le_bytes());}
                // Normalize after casting to f32; preserve the largest
                // weight as the residual to reduce rounding drift.
                let mut w=w.weights.map(|x|x as f32);
                w[0]=1.0-w[1]-w[2]-w[3];
                for x in w{weights.extend(x.to_le_bytes());}
            }
        }
        let count=faces.len()*3;
        let j=append(&mut doc,&mut bin,&joints,5123,count,"VEC4",Some(34962));
        let w=append(&mut doc,&mut bin,&weights,5126,count,"VEC4",Some(34962));
        let attr=&mut doc["meshes"][mi]["primitives"][0]["attributes"];
        attr["JOINTS_0"]=json!(j);attr["WEIGHTS_0"]=json!(w);
        // Each mesh lists only the shapes that move it.
        let corners:Vec<u32>=faces.iter().flat_map(|&f|mesh.f[f]).collect();
        let (mut targets,mut names)=(Vec::new(),Vec::new());
        for s in skin.shapes(){
            let moves:std::collections::HashMap<u32,geomeshy_mesh::Vec3>=s.moves.iter().copied().collect();
            if !corners.iter().any(|v|moves.contains_key(v)){continue;}
            let (mut bytes,mut lo,mut hi)=(Vec::with_capacity(count*12),[f32::MAX;3],[f32::MIN;3]);
            for v in &corners{
                let d=moves.get(v).map_or([0f32;3],|d|d.to_array().map(|x|x as f32));
                for k in 0..3{lo[k]=lo[k].min(d[k]);hi[k]=hi[k].max(d[k]);bytes.extend(d[k].to_le_bytes());}
            }
            let a=append(&mut doc,&mut bin,&bytes,5126,count,"VEC3",Some(34962));
            doc["accessors"][a]["min"]=json!(lo);doc["accessors"][a]["max"]=json!(hi);
            targets.push(json!({"POSITION":a}));names.push(s.name.clone());
        }
        if !targets.is_empty(){
            doc["meshes"][mi]["weights"]=json!(vec![0.;targets.len()]);
            doc["meshes"][mi]["primitives"][0]["targets"]=json!(targets);
            doc["meshes"][mi]["extras"]["targetNames"]=json!(names);
        }
        doc["nodes"][mi]["skin"]=json!(0);
    }
    let rig=skin.rig();
    if rig.bones().is_empty(){return Err(ExportError::Invalid("skin: empty hierarchy".into()));}
    let mut matrices=Vec::with_capacity(rig.bones().len()*64);
    for t in rig.inverse_bind(){
        // glTF matrices use column-major float32 storage.
        for col in 0..4{
            for row in 0..4{
                let v=if col==3&&row==3{1.}
                else if col==3{t.translation.to_array()[row]}
                else if row==3{0.}
                else{t.linear.0[row][col]};
                matrices.extend((v as f32).to_le_bytes());
            }
        }
    }
    let ibm=append(&mut doc,&mut bin,&matrices,5126,rig.bones().len(),"MAT4",None);
    let mut children=vec![Vec::new();rig.bones().len()];
    for (i,b) in rig.bones().iter().enumerate(){
        if let Some(p)=b.parent{children[p].push(base+i);}
    }
    let nodes=doc["nodes"].as_array_mut().unwrap();
    for (i,b) in rig.bones().iter().enumerate(){
        let mut node=json!({"name":b.name,"translation":rig.rest_local(i).translation.to_array()});
        if !children[i].is_empty(){node["children"]=json!(children[i]);}
        nodes.push(node);
    }
    doc["skins"]=json!([{"name":"GeoMeshy skin","joints":(base..base+rig.bones().len()).collect::<Vec<_>>(),
        "skeleton":base,"inverseBindMatrices":ibm}]);
    doc["scenes"][0]["nodes"].as_array_mut().unwrap().push(json!(base));
    Ok(pack_glb(doc,bin))
}

#[cfg(test)]
mod tests{
    use super::*;
    use geomeshy_mesh::{prims,Vec3,rig::Rig};
    fn accessor_bytes<'a>(doc:&Value,bin:&'a[u8],id:usize)->&'a[u8]{
        let a=&doc["accessors"][id];
        let v=&doc["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        let start=v["byteOffset"].as_u64().unwrap() as usize;
        &bin[start..start+v["byteLength"].as_u64().unwrap() as usize]
    }
    #[test]
    fn glb_contains_skin_hierarchy_and_correct_corner_weights(){
        let mut r=Rig::new();
        r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        r.add("child",Some("root"),Vec3::Y,Vec3::Y*2.).unwrap();
        let m=prims::box_(0.2,2.,0.2,[0.5;3]).move_by(0.,1.,0.).named("body");
        let s=Skin::bind_distance(&m,&r,0.05,4.).unwrap();
        let raw=to_skinned_glb(&s).unwrap();
        let (doc,bin)=unpack_glb(&raw).unwrap();
        assert_eq!(doc["skins"][0]["joints"],json!([1,2]));
        assert_eq!(doc["nodes"][0]["skin"],json!(0));
        assert_eq!(doc["nodes"][1]["children"],json!([2]));
        assert_eq!(doc["nodes"][2]["translation"],json!([0.0,1.0,0.0]));
        let attr=&doc["meshes"][0]["primitives"][0]["attributes"];
        let j=attr["JOINTS_0"].as_u64().unwrap() as usize;
        let w=attr["WEIGHTS_0"].as_u64().unwrap() as usize;
        assert_eq!(doc["accessors"][j]["componentType"],json!(5123));
        assert_eq!(doc["accessors"][w]["count"],json!(36));
        let jb=accessor_bytes(&doc,&bin,j);
        let wb=accessor_bytes(&doc,&bin,w);
        for (i,&vi) in m.f.iter().flatten().enumerate(){
            let expected=s.weights()[vi as usize];
            for k in 0..4{
                let a=i*8+k*2;let b=i*16+k*4;
                assert_eq!(u16::from_le_bytes(jb[a..a+2].try_into().unwrap()),expected.joints[k]);
                let weight=f32::from_le_bytes(wb[b..b+4].try_into().unwrap()) as f64;
                assert!((weight-expected.weights[k]).abs()<1e-6);
            }
        }
        let ibm=doc["skins"][0]["inverseBindMatrices"].as_u64().unwrap() as usize;
        let data=accessor_bytes(&doc,&bin,ibm);
        assert_eq!(data.len(),128);
        let y=f32::from_le_bytes(data[116..120].try_into().unwrap());
        assert_eq!(y,-1.);
    }
}

/// Export a skinned GLB with full-pose clips. Keys are converted to local
/// TRS channels, with hemisphere-continuous XYZW quaternions. Explicitly
/// add held endpoints at zero/duration so the authored clip duration survives.
pub fn to_animated_glb(skin:&Skin,clips:&[AnimationClip])->Result<Vec<u8>>{
    let bad=|s:&str|ExportError::Invalid(s.into());
    if clips.len()>32{return Err(bad("animation export: at most 32 clips"));}
    let mut names=std::collections::BTreeSet::new();
    let mut work=0usize;
    for c in clips{
        if c.rig()!=skin.rig()||c.keys().is_empty()||!names.insert(c.name()){
            return Err(bad("animation export: nonempty clips, unique names and matching rig required"));
        }
        work=work.saturating_add((c.keys().len()+2)*skin.rig().bones().len());
    }
    if work>1_000_000{return Err(bad("animation export: key/joint budget exceeded"));}
    let (mut doc,mut bin)=unpack_glb(&to_skinned_glb(skin)?)?;
    let base=doc["skins"][0]["skeleton"].as_u64().unwrap() as usize;
    let mut animations=Vec::new();
    for clip in clips{
        let mut keys=clip.keys().to_vec();
        if keys[0].0>0.{keys.insert(0,(0.,keys[0].1.clone()));}
        if keys.last().unwrap().0<clip.duration(){
            keys.push((clip.duration(),keys.last().unwrap().1.clone()));
        }
        let times:Vec<f32>=keys.iter().map(|(t,_)|*t as f32).collect();
        if times.windows(2).any(|w|w[0]>=w[1]){
            return Err(bad("animation export: key times collide at float32 precision"));
        }
        let bytes:Vec<_>=times.iter().flat_map(|t|t.to_le_bytes()).collect();
        let input=append(&mut doc,&mut bin,&bytes,5126,times.len(),"SCALAR",None);
        doc["accessors"][input]["min"]=json!([times[0]]);
        doc["accessors"][input]["max"]=json!([times[times.len()-1]]);
        let mode=match clip.interpolation(){Interpolation::Linear=>"LINEAR",Interpolation::Step=>"STEP"};
        let mut samplers=Vec::new();
        let mut channels=Vec::new();
        for j in 0..skin.rig().bones().len(){
            let mut translations=Vec::with_capacity(keys.len()*12);
            let mut rotations=Vec::with_capacity(keys.len()*16);
            let mut prev:Option<[f64;4]>=None;
            for (_,pose) in &keys{
                let (t,mut q)=pose.local_trs(j).map_err(ExportError::Invalid)?;
                if let Some(p)=prev{
                    if p.iter().zip(q).map(|(a,b)|a*b).sum::<f64>()<0.{
                        q=q.map(|v|-v);
                    }
                }
                prev=Some(q);
                for x in t.to_array(){translations.extend((x as f32).to_le_bytes());}
                for x in q{rotations.extend((x as f32).to_le_bytes());}
            }
            for (bytes,kind,path) in [(&translations,"VEC3","translation"),(&rotations,"VEC4","rotation")]{
                let output=append(&mut doc,&mut bin,bytes,5126,keys.len(),kind,None);
                let sampler=samplers.len();
                samplers.push(json!({"input":input,"output":output,"interpolation":mode}));
                channels.push(json!({"sampler":sampler,"target":{"node":base+j,"path":path}}));
            }
        }
        for node in 0..base{
            let names:Vec<String>=doc["nodes"][node]["mesh"].as_u64()
                .and_then(|m|doc["meshes"][m as usize]["extras"]["targetNames"].as_array())
                .into_iter().flatten().filter_map(|n|n.as_str().map(String::from)).collect();
            // A mesh without weights in this clip keeps its rest shape.
            if !names.iter().any(|n|keys.iter().any(|(_,p)|p.shapes().get(n).is_some_and(|x|*x!=0.))){continue;}
            let bytes:Vec<u8>=keys.iter().flat_map(|(_,p)|names.iter().map(|n|p.shapes().get(n).copied().unwrap_or(0.) as f32))
                .flat_map(f32::to_le_bytes).collect();
            let output=append(&mut doc,&mut bin,&bytes,5126,keys.len()*names.len(),"SCALAR",None);
            channels.push(json!({"sampler":samplers.len(),"target":{"node":node,"path":"weights"}}));
            samplers.push(json!({"input":input,"output":output,"interpolation":mode}));
        }
        animations.push(json!({"name":clip.name(),"samplers":samplers,"channels":channels}));
    }
    if !animations.is_empty(){doc["animations"]=json!(animations);}
    Ok(pack_glb(doc,bin))
}

#[cfg(test)]
mod animation_tests{
    use super::*;
    use geomeshy_mesh::{prims,Vec3,rig::Rig};
    #[test]
    fn exports_duration_and_joint_local_channels(){
        let mut r=Rig::new();
        r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        r.add("child",Some("root"),Vec3::Y,Vec3::Y*2.).unwrap();
        let m=prims::box_(1.,2.,1.,[0.5;3]);
        let skin=Skin::bind_distance(&m,&r,0.1,4.).unwrap();
        let mut c=AnimationClip::new("bend",&r,2.,Interpolation::Linear).unwrap();
        let a=r.pose().unwrap();let mut b=a.clone();
        b.rotate("child",Vec3::Z,90.).unwrap();
        c.keyframe(0.5,&a).unwrap();c.keyframe(1.5,&b).unwrap();
        let (doc,bin)=unpack_glb(&to_animated_glb(&skin,&[c.clone()]).unwrap()).unwrap();
        let a=&doc["animations"][0];
        assert_eq!(a["name"],"bend");
        assert_eq!(a["channels"].as_array().unwrap().len(),4);
        assert_eq!(a["channels"][3]["target"],json!({"node":2,"path":"rotation"}));
        let input=a["samplers"][0]["input"].as_u64().unwrap() as usize;
        assert_eq!(doc["accessors"][input]["count"],4);
        assert_eq!(doc["accessors"][input]["min"],json!([0.0]));
        assert_eq!(doc["accessors"][input]["max"],json!([2.0]));
        let output=a["samplers"][3]["output"].as_u64().unwrap() as usize;
        let view=doc["accessors"][output]["bufferView"].as_u64().unwrap() as usize;
        let offset=doc["bufferViews"][view]["byteOffset"].as_u64().unwrap() as usize;
        let z=f32::from_le_bytes(bin[offset+2*16+8..offset+2*16+12].try_into().unwrap());
        assert!((z-0.5f32.sqrt()).abs()<1e-6);
        assert!(to_animated_glb(&skin,&[c.clone(),c]).is_err());
    }
    #[test]
    fn shapes_become_morph_targets_that_a_clip_drives(){
        use geomeshy_mesh::rig::Shape;
        let mut r=Rig::new();r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        let m=prims::box_(1.,1.,1.,[0.5;3]).named("face");
        let shape=Shape{name:"blink".into(),moves:vec![(0,Vec3::new(0.,-0.25,0.))]};
        let skin=Skin::bind_distance(&m,&r,0.1,4.).unwrap().with_shapes(vec![shape]).unwrap();
        let mut c=AnimationClip::new("wink",&r,1.,Interpolation::Linear).unwrap();
        let a=r.pose().unwrap();let mut b=a.clone();b.set_shape("blink",1.).unwrap();
        c.keyframe(0.,&a).unwrap();c.keyframe(1.,&b).unwrap();
        // Halfway through, the picture and the file agree.
        let half=skin.posed(&c.sample(0.5,false).unwrap()).unwrap();
        assert!((half[0]-m.v[0]-Vec3::new(0.,-0.125,0.)).length()<1e-12);
        let raw=to_animated_glb(&skin,&[c]).unwrap();
        for raw in [raw.clone(),crate::weld_glb(&raw,50.).unwrap()]{
            assert_eq!(crate::audit::audit(&raw)["ok"],json!(true));
            let (doc,bin)=unpack_glb(&raw).unwrap();
            let mesh=&doc["meshes"][0];let p=&mesh["primitives"][0];
            assert_eq!(mesh["extras"]["targetNames"],json!(["blink"]));
            let t=&doc["accessors"][p["targets"][0]["POSITION"].as_u64().unwrap() as usize];
            assert_eq!(t["count"],doc["accessors"][p["attributes"]["POSITION"].as_u64().unwrap() as usize]["count"]);
            assert_eq!(t["min"],json!([0.0,-0.25,0.0]));
            let a=&doc["animations"][0];
            let ch=a["channels"].as_array().unwrap().iter().find(|c|c["target"]["path"]=="weights").unwrap();
            assert_eq!(ch["target"]["node"],0);
            let out=&doc["accessors"][a["samplers"][ch["sampler"].as_u64().unwrap() as usize]["output"].as_u64().unwrap() as usize];
            let at=doc["bufferViews"][out["bufferView"].as_u64().unwrap() as usize]["byteOffset"].as_u64().unwrap() as usize;
            assert_eq!(bin[at..at+8],[0f32.to_le_bytes(),1f32.to_le_bytes()].concat());
        }
    }
    #[test]
    fn rejects_float32_time_collisions(){
        let mut r=Rig::new();r.add("root",None,Vec3::ZERO,Vec3::Y).unwrap();
        let skin=Skin::bind_distance(&prims::box_(1.,1.,1.,[0.5;3]),&r,0.1,4.).unwrap();
        let p=r.pose().unwrap();
        let mut c=AnimationClip::new("collision",&r,2.,Interpolation::Step).unwrap();
        c.keyframe(1.,&p).unwrap();c.keyframe(1.+1e-10,&p).unwrap();
        assert!(to_animated_glb(&skin,&[c]).is_err());
    }
}
