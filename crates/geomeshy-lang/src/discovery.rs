//! Read-only discovery of the Rhai registration source shipped with this build.
//! This is a navigation index, not a reflection API or a callable tool schema.
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

use crate::help::{signatures, Signature};

struct Route {
    title: &'static str,
    keywords: &'static str,
    docs: &'static str,
    examples: &'static [&'static str],
}

fn route(group: &str) -> Route {
    let (title, keywords, docs, examples): (_, _, _, &[&str]) = match group {
        "asset" => ("Game asset objects with named materials", "asset transparent transparency transparencia glass vidro opacity alpha prop objeto game jogo godot unity unreal blender material materiais named glb export box caixa bevel chanfro lathe tube tubo sweep varrer path caminho curva strap tira correia band sheet armor armadura couraca rings aneis drawing desenho pixel pixels facing orientar plate chapa extrude crystal cristal feather pena leaf blob ship navio chest bau island ilha mirror cut instance kitbash vertex color occlusion", "docs/game-assets.md", &["examples/game_assets/supply_airship.rhai", "examples/game_assets/sky_rock.rhai"]),
        "math" => ("Math, vectors, noise and seeded random", "matematica vetor cor ruido random seed", "docs/agent-tools.md#rhai-tool-map", &["examples/island/island.rhai"]),
        "scene" => ("Full scenes: camera from a picture, ground, lights", "scene cena stage palco night noite reflection reflexo aurora scenery cenario picture image imagem screenshot reference referencia recreate recriar camera lights luz luzes iluminacao fire fires flame flames bonfire torch fogo chama chamas fogueira tocha sparks faiscas ground chao castle castelo beauty render ambiente environment", "docs/scene.md", &["examples/castle/castle.rhai"]),
        "prims" => ("Primitives and raw mesh", "primitive primitiva sphere esfera box cubo cylinder cilindro blockout text texto letters letras letter letra words palavras sign placa letreiro font fonte logo", "docs/agent-tools.md#rhai-tool-map", &["examples/robot_arm/robot_detail.rhai"]),
        "mesh" => ("Mesh assembly and topology", "topology retopology retopologia triangulos triangles low poly lowpoly simplify decimation stitch weld quad quadrangular bridge bevel extrude", "docs/mesh-modifiers.md#advanced-topology-tools", &["examples/mesh_modifiers/topology.rhai", "examples/mesh_modifiers/isotropic_remesh.rhai"]),
        "sdf" => ("Implicit solids and volumetric CSG", "boolean booleana booleanas union difference intersection voxel remesh volume organic anatomy muscle", "docs/mesh-modifiers.md#approximate-mesh-csg-and-volumetric-reconstruction", &["examples/mesh_modifiers/volumetric_operators.rhai"]),
        "procedural" => ("Scenery and architecture", "terrain terreno landscape tree arvore buildings cidade arquitetura vegetation", "docs/agent-tools.md#rhai-tool-map", &["examples/island/island.rhai", "examples/pagoda/pagoda.rhai"]),
        "checks" => ("Validation and inspection", "audit check validar medir geometry quality", "docs/agent-pipeline.md", &["examples/robot_arm/robot.geo"]),
        "surface" => ("Surface detail and colors", "texture material grain noise displacement occlusion", "docs/mesh-modifiers.md", &["examples/mesh_modifiers/showcase.rhai"]),
        "skeleton" => ("Curves, profiles and anatomical skeleton graph", "human humano humanoid humanoide anatomy anatomia body corpo limbs arm braco hand mao fingers dedos continuous organic lowpoly low poly", "docs/skeleton-graph.md", &["examples/ember_mage/body_study.rhai"]),
        "materials" => ("Native PBR material library for parts", "material materials materiais texture textura texturas pbr brick tijolo stone pedra wood madeira metal fabric tecido leather couro grass grama lava ice gelo sci-fi scales escamas roughness normal TEXTURES", "docs/materials.md", &["examples/materials/cottage.rhai"]),
        "sculpt" => ("Procedural sculpt and Bezier surfaces", "sculpt escultura esculpir brush pincel crease grab inflate smooth suavizar deform shape", "docs/mesh-modifiers.md#procedural-sculpting-and-bézier-surfaces", &["examples/mesh_modifiers/artistic_refinement_study.rhai"]),
        "spatial" => ("Surface queries and projection", "bvh raycast distance shrinkwrap projection projetar closest collision", "docs/mesh-modifiers.md#spatial-queries-bvh", &["examples/mesh_modifiers/surface_projection.rhai"]),
        "deform" => ("Deformation fields", "lattice rbf spine deform deformacao curvar bend reshape", "docs/mesh-modifiers.md#generic-deformation-fields", &["examples/mesh_modifiers/deformation_fields.rhai"]),
        "rig" => ("Rigging and weighted skinning", "rig skeleton esqueleto bones ossos weights pesos skin skinning bind glb", "docs/mesh-modifiers.md#rigging-and-skinning", &["examples/mesh_modifiers/two_bone_skin.rhai"]),
        "sewing" => ("Clothes sewn from flat patterns and draped", "sewing sew costura costurar molde moldes pattern patterns padrao drape clothes clothing roupa roupas garment cloth tecido scarf cachecol cape capa corset sleeve manga collar gola skirt saia dress vestido", "docs/sewing.md", &["examples/ember_mage/ember_mage.rhai"]),
        "human" => ("Adult human body, pose and fitted garments", "human humano humana expression expressao blink piscar smile sorriso gaze olhar grip segurar empunhar palm palma dedo punho fist character personagem person pessoa woman mulher man homem body corpo anatomy anatomia hands maos fingers dedos legs pernas pose clothes clothing roupa roupas calca pants gloves luvas boots botas belt cinto anime makehuman basemesh", "docs/human.md", &["examples/ember_mage/ember_mage.rhai", "examples/ember_mage/body_study.rhai"]),
        "animation" => ("Animation and inverse kinematics", "animation animacao movimento movimentacao motion pose ik walk caminhar puppet perform acting film filme video trailer clip", "docs/mesh-modifiers.md#procedural-animation-and-inverse-kinematics", &["examples/ember_mage/cinder_ring.rhai", "examples/mesh_modifiers/procedural_animation.rhai"]),
        "cloth" => ("Cloth simulation", "cloth clothing roupa roupas tecido tecido drape cape capa fabric", "docs/mesh-modifiers.md#position-based-cloth-draping", &["examples/mesh_modifiers/cloth_drape.rhai"]),
        "strands" => ("Hair and guide-based strands", "hair cabelo cabelos strand fios fur pelos beard barba ribbon", "docs/mesh-modifiers.md#guide-based-strand-geometry", &["examples/mesh_modifiers/procedural_strands.rhai"]),
        "face_surfaces" => ("Connected surface patches", "patch coons surface face facial rosto continuity continuidade bezier", "docs/mesh-modifiers.md#facial-surface-foundation", &["examples/mesh_modifiers/surface_refinement_study.rhai"]),
        "facial" => ("Parametric craniofacial geometry", "face facial rosto cara head cabeca cranio cranium eyes olhos eyelid palpebra nose nariz mouth boca lips labios ears orelhas humano character mathematical matematico proportion proporcao superellipse mandibula jaw canthus palpebras anatomical anatomico clay busto sculpt escultura orbit orbita continuity continuidade v3 v4 eyeball globo ocular implicit projection polish polimento v5 nostril narina philtrum labios labial muscle masseter optimizer otimizador fitting ajuste landmarks presets multiview multivista camera projection projecao triangulation triangulacao reference referencia profile perfil frontal silhouette silhueta contour contorno calibration calibracao iou chamfer mask mascara primary cage direct level-zero primary forms formas primarias gaiola topographic topografia variational landmarks planos anatomicos topographic body humanoide corpo inteiro a-pose anatomical planar skeletal landmarks osteology osteologia musculature musculos anatomical body proportions body v3 continuidade anatomica", "docs/mesh-modifiers.md#parametric-craniofacial-geometry", &["examples/human_faces/human_faces.rhai", "examples/from_reference/lesson.rhai"]),
        "facial_edit" => ("Facial editing and morph targets", "face facial rosto expression expressao morph blendshape landmark symmetry simetria fit retouch editar", "docs/mesh-modifiers.md#facial-editing", &["examples/human_faces/human_faces.rhai"]),
        "refinement" => ("Surface refinement and local polish", "smooth smoothing suavizar suavizacao alisar polish polir acabamento spikes pontas pontudo rugoso rough noise irregular faceted serrilhado brush pincel mask mascara volume detail artistic artistico refinamento acabamento jaw mandibula planos flatten scrape clay pinch sharpen grooves sulcos mechas folds dobras seam costura subdivision subdivisao layers camadas curvature curvatura anisotropic level zero nivel base mesh lowpoly low-poly proporcao silhueta joint continuity articulacao continuidade juncoes fairing dihedral screened smoothing", "docs/mesh-modifiers.md#surface-refinement-engine", &["examples/mesh_modifiers/surface_refinement_study.rhai", "examples/mesh_modifiers/adaptive_refinement_study.rhai", "examples/mesh_modifiers/multiscale_refinement_study.rhai", "examples/mesh_modifiers/artistic_refinement_study.rhai"]),
        "repair" => ("Mesh repair and contact diagnostics", "repair reparo consertar buracos holes hole intersection intersecao manifold winding degenerate sanitize defects", "docs/mesh-modifiers.md#mesh-repair-engine", &["examples/mesh_modifiers/mesh_repair_study.rhai"]),
        "optimize" => ("Remove faces nobody can see", "hidden escondidas escondidos ocultas ocultos invisible invisivel invisiveis buried interior inside internal faces remove remover cull culling optimize otimizar economizar triangulos triangles budget", "docs/texture-baking.md#hidden-faces", &["examples/game_assets/baked_shield.rhai"]),
        "uv" => ("Automatic UV atlas and texture baking", "uv uvs unwrap atlas chart seam bake baking assar texture textura texturas textured texturizado normal map mapa normals normais ao ambient occlusion oclusao color cor texel density padding high poly highpoly png roughness metal orm lightmap light luz lights luzes lamp lampada bounce rebatimento indirect indireta gi global illumination iluminacao hdr", "docs/texture-baking.md", &["examples/game_assets/baked_shield.rhai", "examples/game_assets/lit_room.rhai"]),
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

fn inventory() -> BTreeMap<String, Vec<&'static Signature>> {
    let mut groups = BTreeMap::<String, Vec<&Signature>>::new();
    for s in signatures() {
        groups.entry(s.group.clone()).or_default().push(s);
    }
    groups
}

fn score(tokens: &[&str], text: &str) -> usize {
    let n = normalized(text);
    tokens.iter().filter(|t| n.split_whitespace().any(|w| w == **t)).count()
}

/// Words of a request for a whole character, in any of the languages of the index.
const CHARACTER: &str = "character characters personagem personagens humanoid humanoide human humano humana person pessoa mulher woman homem man menina menino girl boy hero heroi heroina warrior guerreiro guerreira mage maga mago knight cavaleiro elf elfo anime chibi concept conceito ficha reference referencia likeness semelhanca avatar boneco npc";

/// Words of what `const STAGE` draws and `const SCENE` does not.
const STAGE: &str = "stage palco night noite aurora eclipse reflection reflexo fire fires flame flames bonfire torch fogo chama chamas fogueira tocha sparks faiscas";

/// Categories and name matches in one answer. Agents pay for every line, and
/// `api_reference` with a category id lists the rest.
const MAX_CATEGORIES: usize = 3;
const MAX_MATCHES: usize = 8;

/// The conventions of the script API and its categories, without signatures.
pub fn api_index() -> String {
    let mut out = String::from(crate::help::CONVENTIONS);
    out += "\nCategories. Query one of these ids, or part of a function name, for signatures; * prints all of them.\n";
    for (group, entries) in inventory() {
        let names: BTreeSet<_> = entries.iter().map(|e| e.name.as_str()).collect();
        out += &format!("{group} ({}): {}\n", names.len(), route(&group).title);
    }
    out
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
                "docs": info.docs, "examples": info.examples, "source": entries[0].source
            });
            if !query.is_empty() {
                if group == "scene" && score(&tokens, STAGE) > 0 {
                    item["docs"] = json!("docs/stage.md");
                    item["examples"] = json!(["examples/ember_mage/cinder_ring.rhai"]);
                }
            }
            categories.push((group_score + if exact { 1000 } else { 0 }, item));
        }
        if !query.is_empty() {
            for name in names {
                let n = normalized(name);
                let s = score(&tokens, name) * 10 + if n == norm { 1000 } else { 0 };
                if s > 0 {
                    let forms: Vec<_> = entries.iter().copied().filter(|e| e.name == name).collect();
                    let lines: Vec<_> = forms.iter().map(|e| e.line).collect();
                    matches.push((s, forms.clone(), json!({"name":name,"signatures":[],"category":group,"source":forms[0].source,"lines":lines})));
                }
            }
        }
    }
    categories.sort_by(|a,b| b.0.cmp(&a.0));
    matches.sort_by(|a,b| b.0.cmp(&a.0));
    let mut lists = crate::help::Lists::default();
    let match_total = matches.len();
    let matches: Vec<_> = matches.into_iter().take(MAX_MATCHES).map(|(_, forms, mut item)| {
        let mut calls: Vec<_> = forms.into_iter().map(|e| lists.text(e)).collect();
        calls.dedup();
        item["signatures"] = json!(calls);
        item
    }).collect();
    let category_total = categories.len();
    // A whole character starts with the method, not with an operator.
    let start = (query.is_empty() || score(&tokens, CHARACTER) > 0).then(|| json!({
        "task": "a character, or anything rebuilt from a reference picture",
        "read_first": "docs/character-from-reference.md",
        "without_the_repository": "CLI `geomeshy guide character`, MCP read_guide with name \"character\"",
        "example": "examples/from_reference/lesson.rhai",
        "then": "compare after every part: CLI `geomeshy likeness`, MCP compare_reference"
    }));
    // Without a match by name, the best categories still say what they have.
    if !query.is_empty() && matches.is_empty() {
        let best = categories.first().map_or(0, |c| c.0);
        for (_, item) in categories.iter_mut().take(MAX_CATEGORIES).filter(|c| c.0 == best) {
            let names: BTreeSet<_> = signatures().iter().filter(|s| item["id"] == s.group.as_str()).map(|s| s.name.as_str()).collect();
            item["functions"] = json!(names);
        }
    }
    let category_limit = if query.is_empty() { usize::MAX } else { MAX_CATEGORIES };
    json!({
        "start_here": start,
        "query": query, "kind": "rhai_registration_source_index",
        "note": "Signatures come from the registration source of this build. Parameters without a type accept numbers, points or colors as named; see the linked docs and example for limits. `geomeshy api ID` or MCP api_reference with a category id lists all its functions.",
        "categories": categories.into_iter().take(category_limit).map(|(_,v)|v).collect::<Vec<_>>(),
        "matches": matches,
        "category_total": category_total, "match_total": match_total,
        "truncated": category_total > category_limit || match_total > MAX_MATCHES,
        "guides": ["docs/character-from-reference.md", "docs/tool-discovery.md", "docs/agent-tools.md", "docs/mesh-modifiers.md"],
        "cli": ["geomeshy --help", "geomeshy tools", "geomeshy tools --query facial_surface", "geomeshy guide", "geomeshy api"]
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
            ("moldes de costura", "sewing"), ("corpo humano", "human"), ("mesh_union", "sdf"), ("navio com material", "asset"), ("sdf::sphere", "sdf"), ("morph_target", "facial_edit"),
            ("normal map", "uv"), ("bake de textura", "uv"), ("remover faces escondidas", "optimize"),
        ] {
            let result = discover(query);
            assert!(result["categories"].as_array().unwrap().iter().any(|v| v["id"] == expected), "{query}: {result}");
        }
        let fire = &discover("fire flame fogo chama")["categories"][0];
        assert_eq!((&fire["id"], &fire["docs"]), (&json!("scene"), &json!("docs/stage.md")));
        assert_eq!(discover("castle scene")["categories"][0]["docs"], "docs/scene.md");
        for name in ["box", "sdf::sphere", "scenery::tree", "arch::pagoda", "facial_surface", "normal_polish", "repair_audit"] {
            let result = discover(name);
            assert!(result["matches"].as_array().unwrap().iter().any(|v| v["name"] == name && !v["lines"].as_array().unwrap().is_empty()), "{name}: {result}");
        }
        for query in ["personagem", "criar um personagem a partir de uma referência", "anime girl from concept art", "guerreira", ""] {
            assert_eq!(discover(query)["start_here"]["read_first"], "docs/character-from-reference.md", "{query}");
        }
        assert_eq!(discover("normal map")["start_here"], Value::Null);
        assert!(crate::guides::guide("character").unwrap().contains("The cycle") && crate::guides::guide("x").unwrap_err().contains("likeness"));
        let named = discover("smooth face");
        assert!(named["categories"].as_array().unwrap().len() <= MAX_CATEGORIES && named["matches"].as_array().unwrap().len() <= MAX_MATCHES);
        assert_eq!((&named["truncated"], &named["categories"][0]["functions"]), (&json!(true), &Value::Null));
        let by_intent = discover("rosto");
        assert!(by_intent["matches"].as_array().unwrap().is_empty() && by_intent["categories"].as_array().unwrap().iter().any(|c| c["id"] == "facial" && c["functions"].as_array().is_some_and(|f| f.contains(&json!("facial_surface")))), "{by_intent}");
        let index = api_index();
        assert!(inventory().keys().all(|g| index.contains(&format!("\n{g} ("))) && index.len() < 5000, "{}", index.len());
        assert_eq!(discover("zzzznotatool")["category_total"], json!(0));
        assert_eq!(discover("normal_polish")["matches"][0]["lines"].as_array().unwrap().len(), 2);
    }
}
