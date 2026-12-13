//! A single UV atlas on the animated corner stream, including UV seams.
use crate::{pack_glb, to_animated_glb, unpack_glb, ExportError, Result};
use geomeshy_mesh::rig::{AnimationClip, Skin};
use serde_json::json;

/// Texture coordinates in glTF convention, indexed by original triangle and corner.
/// The caller supplies encoded PNGs, which are embedded without decoding.
pub struct Atlas<'a> {
    pub uv: &'a [[[f32; 2]; 3]],
    pub albedo: &'a [u8],
    pub normal: Option<&'a [u8]>,
}

/// Preserve the skin's corner order even when named layers reorder faces.
pub fn to_textured_glb(skin: &Skin, clips: &[AnimationClip], atlas: Atlas<'_>) -> Result<Vec<u8>> {
    let mesh = skin.mesh();
    if atlas.uv.len() != mesh.f.len() || atlas.uv.iter().flatten().flatten().any(|x| !x.is_finite())
    {
        return Err(ExportError::Invalid(
            "expected finite UVs for every face corner".into(),
        ));
    }
    let (mut doc, mut bin) = unpack_glb(&to_animated_glb(skin, clips)?)?;
    for (mi, (_, faces)) in mesh
        .layers()
        .into_iter()
        .filter(|(_, f)| !f.is_empty())
        .enumerate()
    {
        let bytes: Vec<_> = faces
            .iter()
            .flat_map(|&i| atlas.uv[i])
            .flatten()
            .flat_map(f32::to_le_bytes)
            .collect();
        let id = super::skin::append(
            &mut doc,
            &mut bin,
            &bytes,
            5126,
            faces.len() * 3,
            "VEC2",
            Some(34962),
        );
        let a = &mut doc["meshes"][mi]["primitives"][0]["attributes"];
        a.as_object_mut().unwrap().remove("COLOR_0");
        a["TEXCOORD_0"] = json!(id);
    }
    let mut images = Vec::new();
    let mut textures = Vec::new();
    for png in std::iter::once(atlas.albedo).chain(atlas.normal) {
        if !png.starts_with(b"\x89PNG\r\n\x1a\n") || png.len() > 256 * 1024 * 1024 {
            return Err(ExportError::Invalid(
                "expected a PNG atlas up to 256 MiB".into(),
            ));
        }
        bin.resize(bin.len().next_multiple_of(4), 0);
        let views = doc["bufferViews"].as_array_mut().unwrap();
        images.push(json!({"bufferView":views.len(),"mimeType":"image/png"}));
        views.push(json!({"buffer":0,"byteOffset":bin.len(),"byteLength":png.len()}));
        bin.extend_from_slice(png);
        textures.push(json!({"source":textures.len()}));
    }
    doc["images"] = json!(images);
    doc["textures"] = json!(textures);
    doc["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({"index":0});
    if atlas.normal.is_some() {
        doc["materials"][0]["normalTexture"] = json!({"index":1});
    }
    Ok(pack_glb(doc, bin))
}

#[cfg(test)]
mod tests {
    use super::*;
    use geomeshy_mesh::{
        prims,
        rig::{Interpolation, Rig},
        Vec3,
    };
    #[test]
    fn animated_atlas_preserves_skin_and_seams() {
        let mut r = Rig::new();
        r.add("root", None, Vec3::ZERO, Vec3::Y).unwrap();
        let mesh = prims::box_(1., 1., 1., [1.; 3]);
        let skin = Skin::bind_distance(&mesh, &r, 0.1, 4.).unwrap();
        let mut c = AnimationClip::new("idle", &r, 1., Interpolation::Linear).unwrap();
        c.keyframe(0., &r.pose().unwrap()).unwrap();
        let uv = vec![[[0., 0.], [1., 0.], [0., 1.]]; mesh.f.len()];
        let png = &[
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
            8, 4, 0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 100, 248, 15,
            0, 1, 5, 1, 1, 39, 24, 227, 102, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
        ];
        let raw = to_textured_glb(
            &skin,
            &[c],
            Atlas {
                uv: &uv,
                albedo: png,
                normal: Some(png),
            },
        )
        .unwrap();
        let (doc, bin) = unpack_glb(&raw).unwrap();
        let a = &doc["meshes"][0]["primitives"][0]["attributes"];
        assert!(a["COLOR_0"].is_null() && a["JOINTS_0"].is_number() && a["WEIGHTS_0"].is_number());
        let acc = &doc["accessors"][a["TEXCOORD_0"].as_u64().unwrap() as usize];
        assert_eq!(acc["count"], mesh.f.len() * 3);
        let start = doc["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize]["byteOffset"]
            .as_u64()
            .unwrap() as usize;
        let bytes: Vec<_> = uv
            .iter()
            .flatten()
            .flatten()
            .flat_map(|x| x.to_le_bytes())
            .collect();
        assert_eq!(&bin[start..start + bytes.len()], bytes);
        assert_eq!(doc["animations"][0]["name"], "idle");
        assert_eq!(doc["materials"][0]["normalTexture"]["index"], 1);
        assert!(to_textured_glb(
            &skin,
            &[],
            Atlas {
                uv: &[],
                albedo: png,
                normal: None
            }
        )
        .is_err());
    }
}
