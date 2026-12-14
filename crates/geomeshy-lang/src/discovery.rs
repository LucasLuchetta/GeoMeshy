//! Read-only discovery of the Rhai registration source shipped with this build.
//! This is a navigation index, not a reflection API or a callable tool schema.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const API: &str = include_str!("api.rs");
const SOURCE: &str = "crates/geomeshy-lang/src/api.rs";

struct Route {
    title: &'static str,
    keywords: &'static str,
    docs: &'static str,
    examples: &'static [&'static str],
}

fn route(group: &str) -> Route {
    let (title, keywords, docs, examples): (_, _, _, &[&str]) = match group {
        "math" => ("Math, vectors, noise and seeded random", "matematica vetor cor ruido random seed", "docs/agent-tools.md#rhai-tool-map", &["examples/island/island.rhai"]),
        "prims" => ("Primitives and raw mesh", "primitive primitiva sphere esfera box cubo cylinder cilindro blockout", "docs/agent-tools.md#rhai-tool-map", &["examples/robot_arm/robot_detail.rhai"]),
        "mesh" => ("Mesh assembly and topology", "topology retopology retopologia triangulos triangles low poly lowpoly simplify decimation stitch weld quad quadrangular bridge bevel extrude", "docs/mesh-modifiers.md#advanced-topology-tools", &["examples/mesh_modifiers/topology.rhai", "examples/mesh_modifiers/isotropic_remesh.rhai"]),
        "sdf" => ("Implicit solids and volumetric CSG", "boolean booleana booleanas union difference intersection voxel remesh volume organic anatomy muscle", "docs/mesh-modifiers.md#approximate-mesh-csg-and-volumetric-reconstruction", &["examples/mesh_modifiers/volumetric_operators.rhai", "examples/skeleton/arm_anatomy_study.rhai"]),
        "procedural" => ("Scenery and architecture", "terrain terreno landscape tree arvore buildings cidade arquitetura vegetation", "docs/agent-tools.md#rhai-tool-map", &["examples/island/island.rhai", "examples/pagoda/pagoda.rhai"]),
        "checks" => ("Validation and inspection", "audit check validar medir geometry quality", "docs/agent-pipeline.md", &["examples/robot_arm/robot.geo"]),
        "surface" => ("Surface detail and colors", "texture textura material grain noise displacement occlusion", "docs/mesh-modifiers.md", &["examples/mesh_modifiers/showcase.rhai"]),
        "skeleton" => ("Curves, profiles and anatomical skeleton graph", "human humano humanoid humanoide anatomy anatomia body corpo limbs arm braco hand mao fingers dedos continuous organic lowpoly low poly", "docs/skeleton-graph.md", &["examples/skeleton/organic_humanoid.rhai", "examples/skeleton/organic_humanoid_lowpoly.rhai", "examples/skeleton/arm_and_hand.rhai"]),
        "sculpt" => ("Procedural sculpt and Bezier surfaces", "sculpt escultura esculpir brush pincel crease grab inflate smooth suavizar deform shape", "docs/mesh-modifiers.md#procedural-sculpting-and-bézier-surfaces", &["examples/skeleton/face_volume_study.rhai"]),
        "spatial" => ("Surface queries and projection", "bvh raycast distance shrinkwrap projection projetar closest collision", "docs/mesh-modifiers.md#spatial-queries-bvh", &["examples/mesh_modifiers/surface_projection.rhai"]),
        "deform" => ("Deformation fields", "lattice rbf spine deform deformacao curvar bend reshape", "docs/mesh-modifiers.md#generic-deformation-fields", &["examples/mesh_modifiers/deformation_fields.rhai"]),
        "rig" => ("Rigging and weighted skinning", "rig skeleton esqueleto bones ossos weights pesos skin skinning bind glb", "docs/mesh-modifiers.md#rigging-and-skinning", &["examples/mesh_modifiers/two_bone_skin.rhai"]),
        "animation" => ("Animation and inverse kinematics", "animation animacao movimento motion pose ik walk caminhar", "docs/mesh-modifiers.md#procedural-animation-and-inverse-kinematics", &["examples/mesh_modifiers/procedural_animation.rhai"]),
        "cloth" => ("Cloth simulation", "cloth clothing roupa roupas tecido tecido drape cape capa fabric", "docs/mesh-modifiers.md#position-based-cloth-draping", &["examples/mesh_modifiers/cloth_drape.rhai"]),
        "strands" => ("Hair and guide-based strands", "hair cabelo cabelos strand fios fur pelos beard barba ribbon", "docs/mesh-modifiers.md#guide-based-strand-geometry", &["examples/mesh_modifiers/procedural_strands.rhai"]),
        "face_surfaces" => ("Connected surface patches", "patch coons surface face facial rosto continuity continuidade bezier", "docs/mesh-modifiers.md#facial-surface-foundation", &["examples/mesh_modifiers/facial_surface_study.rhai"]),
        "facial" => ("Parametric craniofacial geometry", "face facial rosto cara head cabeca cranio cranium eyes olhos eyelid palpebra nose nariz mouth boca lips labios ears orelhas humano character mathematical matematico proportion proporcao superellipse mandibula jaw canthus palpebras anatomical anatomico clay busto sculpt escultura orbit orbita continuity continuidade v3 v4 eyeball globo ocular implicit projection polish polimento v5 nostril narina philtrum labios labial muscle masseter optimizer otimizador fitting ajuste landmarks presets multiview multivista camera projection projecao triangulation triangulacao reference referencia profile perfil frontal silhouette silhueta contour contorno calibration calibracao iou chamfer mask mascara primary cage direct level-zero primary forms formas primarias gaiola topographic topografia variational landmarks planos anatomicos topographic body humanoide corpo inteiro a-pose anatomical planar skeletal landmarks osteology osteologia musculature musculos anatomical body proportions body v3 continuidade anatomica", "docs/mesh-modifiers.md#parametric-craniofacial-geometry", &["examples/mesh_modifiers/facial_surface_study.rhai", "examples/mesh_modifiers/facial_resolution_study.rhai", "examples/mesh_modifiers/mathematical_face_v2.rhai", "examples/mesh_modifiers/anatomical_face_v3.rhai", "examples/mesh_modifiers/anatomical_face_v4.rhai", "examples/mesh_modifiers/anatomical_face_v5.rhai", "examples/mesh_modifiers/facial_fit_v5_study.rhai", "examples/mesh_modifiers/anatomical_face_v5_anime.rhai", "examples/mesh_modifiers/facial_multiview_study.rhai", "examples/mesh_modifiers/facial_contour_fit_study.rhai", "examples/mesh_modifiers/primary_face_cage.rhai", "examples/mesh_modifiers/topographic_face_study.rhai", "examples/skeleton/topographic_human_body.rhai", "examples/skeleton/topographic_human_body_v2.rhai", "examples/skeleton/topographic_human_body_v3.rhai"]),
        "facial_edit" => ("Facial editing and morph targets", "face facial rosto expression expressao morph blendshape landmark symmetry simetria fit retouch editar", "docs/mesh-modifiers.md#facial-editing", &["examples/mesh_modifiers/facial_surface_study.rhai"]),
        "refinement" => ("Surface refinement and local polish", "smooth smoothing suavizar suavizacao alisar polish polir acabamento spikes pontas pontudo rugoso rough noise irregular faceted serrilhado brush pincel mask mascara volume detail artistic artistico refinamento acabamento jaw mandibula planos flatten scrape clay pinch sharpen grooves sulcos mechas folds dobras seam costura subdivision subdivisao layers camadas curvature curvatura anisotropic level zero nivel base mesh lowpoly low-poly proporcao silhueta joint continuity articulacao continuidade juncoes fairing dihedral screened smoothing", "docs/mesh-modifiers.md#surface-refinement-engine", &["examples/mesh_modifiers/surface_refinement_study.rhai", "examples/mesh_modifiers/adaptive_refinement_study.rhai", "examples/mesh_modifiers/multiscale_refinement_study.rhai", "examples/mesh_modifiers/artistic_refinement_study.rhai", "examples/mesh_modifiers/level_zero_face.rhai", "examples/skeleton/topographic_human_body_v3_comparison.rhai"]),
        "repair" => ("Mesh repair and contact diagnostics", "repair reparo consertar buracos holes hole intersection intersecao manifold winding degenerate sanitize defects", "docs/mesh-modifiers.md#mesh-repair-engine", &["examples/mesh_modifiers/mesh_repair_study.rhai"]),
        _ => ("Additional Rhai registrations", "", "docs/agent-tools.md#rhai-tool-map", &[]),
    };
    Route { title, keywords, docs, examples }
}

fn normalized(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'ê' | 'è' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c if c.is_alphanumeric() => c,
        _ => ' ',
    }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Debug)]
struct Entry {
    name: String,
    line: usize,
}

// Read literal registrations, including the reg! macro and static modules.
// Preserve overload locations. Dynamic or computed registrations are not
// introspected; this index must not be treated as proof of a callable signature.
fn inventory() -> BTreeMap<String, Vec<Entry>> {
    let mut groups = BTreeMap::<String, Vec<Entry>>::new();
    let mut group = "";
    let mut offset = 0;
    for (index, chunk) in API.split_inclusive('\n').enumerate() {
        let line = chunk.trim_end_matches(['\r', '\n']);
        if let Some(name) = line.strip_prefix("fn register_").and_then(|x| x.split_once('(')) {
            group = name.0;
        } else if line.starts_with("fn ") || line.starts_with("pub fn ") {
            group = "";
        }
        let tail = &API[offset..];
        offset += chunk.len(); // handles LF and CRLF checkouts
        if group.is_empty() || line.trim_start().starts_with("//") {
            continue;
        }
        let found = if let Some((_, _)) = line.split_once(".register_fn(") {
            tail.split_once(".register_fn(").map(|(_, rest)| ("", rest))
        } else if let Some((_, _)) = line.split_once("reg!(") {
            tail.split_once("reg!(").and_then(|(_, rest)| rest.split_once(',')).map(|(_, rest)| ("", rest))
        } else if let Some((before, _)) = line.split_once(".set_native_fn(") {
            let module = match (group, before.trim()) {
                ("sdf", "m") => "sdf::",
                ("procedural", "s") => "scenery::",
                ("procedural", "a") => "arch::",
                _ => "",
            };
            tail.split_once(".set_native_fn(").map(|(_, rest)| (module, rest))
        } else {
            None
        };
        if let Some((prefix, rest)) = found {
            if let Some((name, _)) = rest.trim_start().strip_prefix('"').and_then(|s| s.split_once('"')) {
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    groups.entry(group.to_string()).or_default().push(Entry {
                        name: format!("{prefix}{name}"),
                        line: index + 1,
                    });
                }
            }
        }
    }
    groups
}

fn score(tokens: &[&str], text: &str) -> usize {
    let n = normalized(text);
    tokens.iter().filter(|t| n.split_whitespace().any(|w| w == **t)).count()
}

/// Return a compact category index, or ranked categories and literal registration
/// locations for a query. No scripts run and no workspace files are read.
pub fn discover(query: &str) -> Value {
    let query = query.trim();
    let norm = normalized(query);
    let tokens: Vec<_> = norm.split_whitespace().filter(|t| !matches!(*t,
        "a" | "o" | "as" | "os" | "de" | "do" | "da" | "um" | "uma" | "para" |
        "como" | "quero" | "the" | "to" | "for" | "how" | "i" | "want")).collect();
    let mut categories = Vec::new();
    let mut matches = Vec::new();
    for (group, entries) in inventory() {
        let info = route(&group);
        let names: BTreeSet<_> = entries.iter().map(|e| e.name.as_str()).collect();
        let name_text = names.iter().copied().collect::<Vec<_>>().join(" ");
        let group_score = score(&tokens, &format!("{group} {} {} {name_text}", info.title, info.keywords));
        let exact = !norm.is_empty() && names.iter().any(|n| normalized(n) == norm);
        if query.is_empty() || group_score > 0 || exact {
            let mut item = json!({
                "id": group, "purpose": info.title, "function_count": names.len(),
                "docs": info.docs, "examples": info.examples, "source": SOURCE
            });
            if !query.is_empty() {
                item["functions"] = json!(names);
            }
            categories.push((group_score + if exact { 1000 } else { 0 }, item));
        }
        if !query.is_empty() {
            for name in names {
                let n = normalized(name);
                let s = score(&tokens, name) * 10 + if n == norm { 1000 } else { 0 };
                if s > 0 {
                    let lines: Vec<_> = entries.iter().filter(|e| e.name == name).map(|e| e.line).collect();
                    matches.push((s, json!({"name":name,"category":group,"source":SOURCE,"lines":lines})));
                }
            }
        }
    }
    categories.sort_by(|a,b| b.0.cmp(&a.0));
    matches.sort_by(|a,b| b.0.cmp(&a.0));
    let category_total = categories.len();
    let match_total = matches.len();
    let category_limit = if query.is_empty() { usize::MAX } else { 6 };
    json!({
        "query": query, "kind": "rhai_registration_source_index",
        "note": "Names and source lines, not callable schemas. Read the linked docs, example and registration for exact arguments, supported input types and limits. Rust-only, CLI-only and experimental tools are not inferred.",
        "categories": categories.into_iter().take(category_limit).map(|(_,v)|v).collect::<Vec<_>>(),
        "matches": matches.into_iter().take(24).map(|(_,v)|v).collect::<Vec<_>>(),
        "category_total": category_total, "match_total": match_total,
        "truncated": category_total > category_limit || match_total > 24,
        "guides": ["docs/tool-discovery.md", "docs/agent-tools.md", "docs/mesh-modifiers.md"],
        "cli": ["geomeshy --help", "geomeshy tools", "geomeshy tools --query facial_surface"]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_inventory_and_intent() {
        let all = discover("");
        assert!(all["category_total"].as_u64().unwrap() >= 20);
        for (query, expected) in [
            ("rosto", "facial"), ("remover pontas", "refinement"),
            ("buracos", "repair"), ("cabelo", "strands"), ("tecido", "cloth"),
            ("mesh_union", "sdf"), ("sdf::sphere", "sdf"), ("morph_target", "facial_edit"),
        ] {
            let result = discover(query);
            assert!(result["categories"].as_array().unwrap().iter().any(|v| v["id"] == expected), "{query}: {result}");
        }
        for name in ["box", "sdf::sphere", "scenery::tree", "arch::pagoda", "facial_surface", "normal_polish", "repair_audit"] {
            let result = discover(name);
            assert!(result["matches"].as_array().unwrap().iter().any(|v| v["name"] == name && !v["lines"].as_array().unwrap().is_empty()), "{name}: {result}");
        }
        assert_eq!(discover("zzzznotatool")["category_total"], json!(0));
        assert_eq!(discover("normal_polish")["matches"][0]["lines"].as_array().unwrap().len(), 2);
    }
}
