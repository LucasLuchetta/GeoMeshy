//! glTF 2.0 skin export. Mesh positions are in bind space; each emitted
//! corner receives the influence of its original indexed vertex.
use geomeshy_mesh::rig::Skin;
use serde_json::{json,Value};
use crate::{pack_glb,unpack_glb,to_glb,Result,ExportError};

fn append(doc:&mut Value,bin:&mut Vec<u8>,bytes:&[u8],component:u32,count:usize,kind:&str,target:Option<u32>)->usize{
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
