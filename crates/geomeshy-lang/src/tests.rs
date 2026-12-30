use super::*;

fn mesh(src: &str) -> Mesh {
    eval_mesh(src).unwrap_or_else(|e| panic!("{src}\n{e}"))
}

#[test]
fn ints_and_floats_both_work() {
    assert_eq!(mesh("box(1, 0.6, 0.08)").f.len(), 12);
    assert_eq!(mesh("cylinder(0.5, 1, 8, [1, 0, 0])").c[0], [1.0, 0.0, 0.0]);
    assert_eq!(mesh("sphere(1, 8, 6, 0xff0000)").c[0], [1.0, 0.0, 0.0]);
}

#[test]
fn parametric_roundbox_is_available_to_rhai() {
    let m = mesh("roundbox(0.64, 0.12, 0.52, 0.025, hx(0x28394b))");
    assert_eq!(m.f.len(), 588);
    assert!(m.volume() > 0.0);
}

#[test]
fn transforms_and_names() {
    let m = mesh("join([box(1, 1, 1).move(0, 0.5, 0).named(\"a\"), box(1, 1, 1).move([2, 0, 0]).named(\"b\").metallic()])");
    assert_eq!(m.grp().len(), 2);
    assert!(m.metal.contains("b"));
    let r = mesh("box(1, 2, 3).rotate(\"y\", 90).scale(2)");
    assert!((r.volume() - 48.0).abs() < 1e-9);
    assert!(eval_mesh("box(1, 1, 1).rotate(\"w\", 90)")
        .unwrap_err()
        .contains("axis"));
}

#[test]
fn callbacks() {
    let m = mesh("box(1, 1, 1).paint_where(|p| p.y > 0.4, [1, 0, 0])");
    assert_eq!(m.c.iter().filter(|c| **c == [1.0, 0.0, 0.0]).count(), 2);
    assert_eq!(mesh("box(1, 1, 1).drop_where(|p| p.y > 0.4)").f.len(), 10);
    let k = 0.25;
    let s = mesh(&format!(
        "let k = {k}; box(1, 1, 1).map_vertices(|p| p * 2.0 + vec3(0, k, 0))"
    ));
    assert!((s.bounds().0.y - (-1.0 + k)).abs() < 1e-12);
    let c =
        mesh("box(1, 1, 1).paint_by(|c, n| if n.y > 0.5 { 0x00ff00 } else { [0.1, 0.1, 0.1] })");
    assert_eq!(c.c.iter().filter(|c| **c == [0.0, 1.0, 0.0]).count(), 2);
}

#[test]
fn sdf_scene_mesh() {
    let m = mesh(
        r#"let body = sdf::scene([sdf::part(sdf::sphere([0, 0.5, 0], 0.2), [1, 0, 0], "a"),
                                    sdf::part(sdf::capsule([0, 0.5, 0], [0.3, 0.5, 0], 0.08), [0, 0, 1], "b")], 0.02);
           sdf::mesh(body, #{ res: 0.02 })"#,
    );
    assert!(m.f.len() > 300);
    assert!(m.c.iter().any(|c| c[0] > 0.3 && c[2] == 0.0) && m.c.iter().any(|c| c[2] > 0.3 && c[0] == 0.0));
    assert!(
        eval_mesh("sdf::mesh(sdf::sphere([0,0,0], 1), #{ resolution: 1 })")
            .unwrap_err()
            .contains("unknown option")
    );
}

#[test]
fn procedural_and_noise() {
    assert!(mesh("arch::wall(12)").f.len() == 1458);
    assert!(!mesh("scenery::tree(3, true)").is_empty());
    assert!(!mesh(
        "let i = scenery::island(1, 20, 20, 60); i.add_pond(3, 3, 2); i.ground() + i.water()"
    )
    .is_empty());
    let e = engine(None);
    let v: f64 = e.eval("fbm(0.4, 0.9, 3)").unwrap();
    assert!((v - 0.6547940164676604).abs() < 1e-12);
    let r: f64 = e.eval("let r = rng(5); r.range(2, 3)").unwrap();
    assert!((2.0..3.0).contains(&r));
}

#[test]
fn model_contract() {
    let src = r#"
        const TITLE = "Robot";
        const EXPECT = #{ height: [0.8, 1.2] };
        const RULER = 0.1;
        const NOTES = ["a", "b"];
        const VIEWS = ["front", "side"];
        const STYLE = "toon";
        const MATERIALS = #{ base: #{ metallic: 0.7 } };
        const H = 1.0;
        fn build() { box(0.6, global::H, 0.5).move(0, 0.5, 0).named("base") }
        fn build_lods() { #{ "10": box(1, 1, 1), "2": box(1, 1, 1) } }
        fn build_collision() { box(1, 1, 1).named("collision") }
        fn extra_checks(m) { #{ tris: m.triangles } }
    "#;
    let m = run_model(src, None).unwrap();
    assert_eq!(m.meta.title.as_deref(), Some("Robot"));
    assert_eq!(m.meta.ruler, Some(0.1));
    assert_eq!(m.meta.notes, vec!["a", "b"]);
    assert_eq!(m.meta.expect.unwrap()["height"][1], serde_json::json!(1.2));
    assert_eq!(
        m.meta.materials.unwrap()["base"]["metallic"],
        serde_json::json!(0.7)
    );
    assert_eq!(
        m.lods.iter().map(|l| l.0.as_str()).collect::<Vec<_>>(),
        vec!["2", "10"]
    );
    assert!(m.collision.is_some());
    assert_eq!(m.extra.unwrap()["tris"], serde_json::json!(12));
    assert!((m.mesh.bounds().1.y - 1.0).abs() < 1e-12);
}

#[test]
fn errors_are_helpful() {
    assert!(run_model("fn nope() { 1 }", None)
        .unwrap_err()
        .contains("fn build()"));
    assert!(run_model("fn build() { 1 }", None)
        .unwrap_err()
        .contains("must return a mesh"));
    assert!(run_model("fn build() { box(1, 1) }", None)
        .unwrap_err()
        .contains("box"));
    let e = run_model("const RULER = \"x\"; fn build() { box(1,1,1) }", None).unwrap_err();
    assert!(e.contains("RULER"), "{e}");
}

#[test]
fn sandbox_has_no_imports_without_base() {
    assert!(run_model("import \"x\" as x; fn build() { box(1,1,1) }", None).is_err());
}

#[test]
fn imports_resolve_next_to_the_model() {
    let dir = std::env::temp_dir().join(format!("gm-lang-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("base.rhai"),
        "export const W = 2.0;\nfn part() { box(global::W, 1, 1) }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("model.rhai"),
        "import \"base\" as b;\nfn build() { b::part().named(\"p\") }\n",
    )
    .unwrap();
    let m = load_model(&dir.join("model.rhai")).unwrap();
    assert!((m.mesh.bounds().1.x - 1.0).abs() < 1e-12);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn time_limit_stops_runaway_scripts() {
    let e = run_model_limited(
        "fn build() { loop { } }",
        None,
        Some(Duration::from_millis(50)),
    )
    .unwrap_err();
    assert!(e.contains("time limit"), "{e}");
}

#[test]
fn native_mesh_modifiers_are_available_to_rhai() {
    let m = mesh("box(2,2,2).taper(\"y\", 0.5).twist(\"y\", 30).pattern_linear(3, [3,0,0])");
    assert_eq!(m.f.len(), 36);
    let m = mesh("box(1,1,1).move(3,0,0).pattern_radial(4, \"y\", [0,0,0])");
    assert_eq!(m.f.len(), 48);
    let m = mesh("box(1,1,1).align(\"x\", \"min\", 2).place_on(box(2,2,2), 0.25)");
    assert!((m.used_bounds().0.x - 2.0).abs() < 1e-10);
    assert!((m.used_bounds().0.y - 1.25).abs() < 1e-10);
    assert!(eval_mesh("box(1,1,1).taper(\"y\", 0)").is_err());
    assert!(eval_mesh("box(1,1,1).pattern_linear(257, [1,0,0])").is_err());
    assert!(eval_mesh("box(1,1,1).align(\"x\", \"middle\", 0)").is_err());
}

#[test]
fn topology_modifiers_and_deformations_are_available_to_rhai() {
    let m = mesh("box(2,2,2).subdivide(1, false).bend(\"y\", \"x\", 30)");
    assert_eq!(m.f.len(), 48);
    let m = mesh("box(2,2,2).select_facing([0,1,0], 1).solidify(0.1)");
    assert_eq!(m.f.len(), 12);
    let m = mesh("box(2,2,2).extrude_facing([0,1,0], 1, 0.5).mirror_at(\"x\", 3)");
    assert!((m.volume() - 10.0).abs() < 1e-9);
    assert!((m.used_bounds().0.x - 5.0).abs() < 1e-9);
    assert!(eval_mesh("box(1,1,1).solidify(0.1)").is_err());
    assert!(eval_mesh("box(1,1,1).bend(\"x\", \"x\", 30)").is_err());
}

#[test]
fn skeleton_graph_builds_a_mirrored_arm() {
    let m = mesh(
        r#"
        let g = skeleton_graph();
        g.node("chest", [0, 1.3, 0], 0.15);
        g.node("shoulder", [0.2, 1.35, 0], 0.06);
        g.node("elbow", [0.4, 1.1, 0], 0.045, 1.3, 0.8);
        g.node("wrist", [0.6, 0.9, 0], 0.03);
        g.chain(["chest", "shoulder", "elbow", "wrist"]);
        g.mirror_x();
        g.build(#{ sides: 10, samples: 4 })
        "#,
    );
    assert!(m.volume() > 0.0);
    let (lo, hi) = m.bounds();
    assert!((lo.x + hi.x).abs() < 1e-6, "mirrored arms are symmetric");
    assert!(m.grp().iter().any(|g| g.name.starts_with("limb:") && g.name.contains("_mirror")), "{:?}", m.grp());
}

#[test]
fn skeleton_errors_are_readable() {
    let e = eval_mesh("let g = skeleton_graph(); g.node(\"a\", [0,0,0], 0.1); g.edge(\"a\", \"b\"); g.build()")
        .unwrap_err();
    assert!(e.contains("unknown node 'b'"), "{e}");
    let e = eval_mesh("let g = skeleton_graph(); g.build(#{ nope: 1 })").unwrap_err();
    assert!(e.contains("unknown option"), "{e}");
}

#[test]
fn curves_and_profile_sweeps() {
    let m = mesh(
        r#"
        let path = catmull_rom([[0,0,0],[0.3,0.5,0],[0.3,1,0.2]], 8);
        sweep_profile(path, superellipse_profile(0.1, 0.05, 3.0, 24), [1.0, 1.5], 45)
        "#,
    );
    assert!(m.volume() > 0.0);
    let len = mesh_len("curve_length(bezier_curve([[0,0,0],[1,0,0],[2,0,0]], 9))");
    assert!((len - 2.0).abs() < 1e-9);
    let l = mesh(
        "loft([[0,0,0],[0,1,0],[0,2,0]], [rect_profile(1,1), ellipse_profile(0.6,0.6,8), ellipse_profile(0.3,0.3,8)])",
    );
    assert!(l.volume() > 0.0);
    assert!(eval_mesh("loft([[0,0,0],[0,1,0]], [rect_profile(1,1)])").unwrap_err().contains("one profile per path point"));
}

fn mesh_len(src: &str) -> f64 {
    let mut e = rhai::Engine::new();
    crate::api::register(&mut e);
    e.eval::<f64>(src).unwrap()
}

#[test]
fn skeleton_skin_wrap_is_available_to_rhai() {
    let m = mesh(r#"
        let g = skeleton_graph();
        g.node("base", [0,0,0], 0.1);
        g.node("top", [0,0.4,0], 0.1);
        g.edge("base","top");
        g.skin_wrap(#{resolution:0.035, max_triangles:10000})
    "#);
    assert!(m.volume() > 0.0);
    assert_eq!(m.name, "skin");
    let e = eval_mesh("let g = skeleton_graph(); g.skin_wrap(#{nope: 1})").unwrap_err();
    assert!(e.contains("unknown option"), "{e}");
}

#[test]
fn skeleton_skin_budget_options_are_enforced_in_rhai() {
    let graph = r#"let g = skeleton_graph();
        g.node("base", [0,0,0], 0.1);
        g.node("top", [0,0.4,0], 0.1);
        g.edge("base","top");"#;
    let m = mesh(&format!(
        "{graph} g.skin_wrap(#{{resolution:0.035, max_cells:4000000, sampling_budget:1200000000}})"
    ));
    assert!(m.volume() > 0.0);
    for options in [
        "max_cells:1", "sampling_budget:1", "max_cells:0",
        "max_cells:8000001", "sampling_budget:0", "sampling_budget:3000000001",
        "sampling_budget:-1", "sampling_budget:1.5",
    ] {
        let e = eval_mesh(&format!("{graph} g.skin_wrap(#{{resolution:0.035, {options}}})")).unwrap_err();
        assert!(e.contains("sampling") || e.contains("max_cells"), "{options}: {e}");
    }
}

#[test]
fn native_decimation_and_stitching_are_available() {
    let m = mesh("icosphere(1.0, 2, 0xaaaaaa).decimate_qem(160)");
    assert!(m.f.len() <= 160);
    let m = mesh(r#"
        let b = box(1,1,1).select_facing([0,-1,0],1);
        let t = box(1,1,1).select_facing([0,1,0],1);
        join([b,t]).bridge_boundaries(0,1,0xaaaaaa)
    "#);
    assert_eq!(m.f.len(),12);
    assert!((m.volume()-1.0).abs()<1e-9);
    assert!(eval_mesh("box(1,1,1).decimate_qem(0)").is_err());
}

#[test]
fn native_sculpt_and_patch_are_available() {
    let m=mesh("icosphere(1.0, 2, 0xaaaaaa).sculpt_inflate([0,0,1], [0.6,0.6,0.6], 0.03).sculpt_grab([0,0,1], 0.6, [0,0,0.02])");
    assert!(m.bounds().1.z>1.0);
    let p=mesh(r#"
        let ctrl = [];
        for j in 0..4 {
            for i in 0..4 {
                ctrl.push([i*1.0/3.0,j*1.0/3.0,0]);
            }
        }
        bezier_patch(ctrl,8,6,0xaaaaaa)
    "#);
    assert_eq!(p.f.len(),96);
    assert!(eval_mesh("box(1,1,1).sculpt_inflate([0,0,0],0,1)").is_err());
    assert!(eval_mesh("bezier_patch([],8,8,0xffffff)").is_err());
}

#[test]
fn implicit_anatomy_is_available_to_rhai() {
    let m=mesh(r#"
        let f = sdf::muscle_volume([0,0,0],[0,1,0],[0.04,0.05],[0.2,0.1],0.4,[1,0,0]);
        let f = sdf::gaussian_offset(f,[0,0.4,0.1],[0.1,0.2,0.1],0.01);
        sdf::mesh(f,#{lo:[-0.3,-0.15,-0.2],hi:[0.3,1.15,0.2],res:0.025})
    "#);
    assert!(m.volume()>0.0);
    assert!(eval_mesh("sdf::mesh(sdf::muscle_volume([0,0,0],[0,1,0],[0.04,0.05],[0.2,0.1],0.4,[0,1,0]))").is_err());
}

#[test]
fn adaptive_topology_tools_are_registered() {
    let m=mesh("box(1,1,1).weld_vertices(0.00001)");
    assert_eq!(m.v.len(),8);
    let mut e=rhai::Engine::new();
    crate::api::register(&mut e);
    let q=e.eval::<rhai::Array>("box(1,1,1).recover_quads(5,0.3)").unwrap();
    assert_eq!(q.len(),6);
    assert!(e.eval::<bool>("box(1,1,1).validate_vertex_links()").unwrap());
    assert!(eval_mesh("box(1,1,1).bridge_adaptive(0,1,0xaaaaaa)").is_err());
}

#[test]
fn open_sweep_can_be_capped_in_rhai() {
    let m=mesh(r#"
        let m = sweep_profile_open([[0,0,0],[0,1,0]],ellipse_profile(0.2,0.2,12),1,0,0xaaaaaa);
        m.fill_boundary(0,0.00001,0xaaaaaa).fill_boundary(0,0.00001,0xaaaaaa)
    "#);
    assert_eq!(m.f.len(),44);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.volume()>0.0);
}

#[test]
fn spatial_queries_are_available_to_rhai() {
    let mut e=rhai::Engine::new();
    crate::api::register(&mut e);
    let src=r#"
        let target=box(1,1,1);
        let b=target.bvh();
        let h=b.raycast([0,0,2],[0,0,-2],3,true);
        h.distance
    "#;
    assert!((e.eval::<f64>(src).unwrap()-1.5).abs()<1e-12);
    assert!(e.eval::<bool>("let b=box(1,1,1).bvh(); b.nearest_surface([0,0,2],0.1)==()").unwrap());
}

#[test]
fn projection_and_color_transfer_are_available_to_rhai() {
    let m=mesh(r#"
        let target=box(2,0.1,2,0x445566).select_facing([0,1,0],1);
        let source=box(1,0.1,1).select_facing([0,1,0],1).move(0,0.4,0);
        source.project_along(target.bvh(),[0,-1,0],false,true,#{max_distance:1,offset:0.01})
            .transfer_face_colors(target,0.1)
    "#);
    assert!(m.v.iter().all(|p|(p.y-0.06).abs()<1e-10));
    assert_eq!(m.c[0],geomeshy_core::hx(0x445566));
    assert!(eval_mesh("box(1,1,1).shrinkwrap(box(1,1,1).bvh(),#{bad:1})").is_err());
}

#[test]
fn edge_remeshing_operators_are_available() {
    let m=mesh("box(1,1,1).split_long_edges(1.1).collapse_short_edges(0.01,45).flip_edges(45)");
    assert_eq!(m.f.len(),24);
    assert!((m.volume()-1.0).abs()<1e-10);
}

#[test]
fn isotropic_remeshing_and_quality_are_registered(){
    let m=mesh("box(1,1,1).isotropic_remesh(#{target_length:0.45,iterations:2})");
    assert!(m.f.len()>12);
    assert!(m.boundary_loops().unwrap().is_empty());
    let mut e=rhai::Engine::new();
    crate::api::register(&mut e);
    assert_eq!(e.eval::<rhai::INT>("box(1,1,1).mesh_quality().edges").unwrap(),18);
    assert!(eval_mesh("box(1,1,1).isotropic_remesh(#{unknown:1})").is_err());
}

#[test]
fn surface_analysis_is_registered(){
    let mut e=rhai::Engine::new();
    crate::api::register(&mut e);
    let n=e.eval::<rhai::INT>("box(1,1,1).curvature_estimate().len()").unwrap();
    assert_eq!(n,8);
    let d=e.eval::<f64>("box(1,1,1).geodesic_distance([0],10)[0]").unwrap();
    assert_eq!(d,0.0);
}

#[test]
fn deformation_fields_are_registered(){
    let m=mesh(r#"
        let l=lattice([-0.5,-0.5,-0.5],[0.5,0.5,0.5],2,2,2);
        l.set_offset(1,1,1,[0.05,0,0]);
        let f=rbf_field([[0,0,0]],[[0,0.01,0]],0.5,0);
        box(1,1,1).lattice_deform(l).rbf_deform(f)
    "#);
    assert_eq!(m.f.len(),12);
    assert!(m.bounds().1.x>0.5);
    assert!(eval_mesh("box(1,1,1).laplacian_deform([0,1],[[0,0,0]],4)").is_err());
}

#[test]
fn spine_field_is_available_to_rhai(){
    let m=mesh(r#"
        let f=spine_field([[0,0,0],[0,1,0]],0,1);
        box(0.1,1,0.1).move(0,0.5,0).spine_deform(f)
    "#);
    assert_eq!(m.f.len(),12);
    assert!((m.volume()-0.01).abs()<1e-10);
}

#[test]
fn rig_and_skin_are_registered(){
    let m=mesh(r#"
        let r=rig();
        r.bone("root","",[0,0,0],[0,1,0]);
        r.bone("tip","root",[0,1,0],[0,2,0]);
        let m=box(0.2,2,0.2).move(0,1,0);
        let s=m.bind_distance(r,0.05,4);
        let p=r.bind_pose();
        p.rotate_bone("root",[0,0,1],90);
        s.skin_pose(p)
    "#);
    assert_eq!(m.f.len(),12);
    assert!(m.bounds().0.x< -1.9);
    assert!((m.volume()-0.08).abs()<1e-9);
}

#[test]
fn advanced_skinning_is_registered(){
    let m=mesh(r#"
        let r=rig();
        r.bone("root","",[0,0,0],[0,1,0]);
        let s=box(1,1,1).bind_geodesic(r,[[0]],0.1,4,10);
        let a=r.bind_pose();
        let b=r.bind_pose();
        b.rotate_bone("root",[0,0,1],90);
        s.skin_pose_dual(a.pose_blend(b,0.5))
    "#);
    assert!((m.volume()-1.0).abs()<1e-9);
}

#[test]
fn animation_and_ik_are_registered(){
    let mut e=rhai::Engine::new();
    crate::api::register(&mut e);
    let ok=e.eval::<bool>(r#"
        let r=rig();
        r.bone("a","",[0,0,0],[0,1,0]);
        r.bone("b","a",[0,1,0],[0,2,0]);
        let p=r.bind_pose();
        let q=p.ik_two_bone("a","b",[1,1,0],[0,0,1],0.00001);
        let c=animation_clip(r,"bend",1,"linear");
        c.keyframe(0,p);
        c.keyframe(1,q.pose);
        let end=c.sample_animation(1,false).tip_position("b");
        q.converged && (end-vec3(1,1,0)).length()<0.00001
    "#).unwrap();
    assert!(ok);
}

#[test]
fn fabrik_and_hinge_are_registered(){
    let mut e=rhai::Engine::new();
    crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let r=rig();
        r.bone("a","",[0,0,0],[0,1,0]);
        r.bone("b","a",[0,1,0],[0,2,0]);
        let p=r.bind_pose();
        let q=p.ik_fabrik("a","b",[1,1,0],0.00001,128);
        let limited=q.pose.limit_hinge("b",[0,0,1],-45,45);
        q.converged && limited.tip_position("b").length()>0
    "#).unwrap());
}

#[test]
fn solid_distance_queries_are_registered(){
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert_eq!(e.eval::<f64>("let m=box(2,2,2); let s=m.solid_index(); s.signed_distance([0,0,0])").unwrap(),-1.);
    assert!(e.eval::<bool>("let s=box(2,2,2).solid_index(); s.contains_point([0,0,0])").unwrap());
    assert_eq!(e.eval::<rhai::INT>("let b=box(2,2,2).bvh(); b.raycast_all([0.2,0.3,3],[0,0,-1],10,false).len()").unwrap(),2);
}

#[test]
fn volume_grid_is_registered(){
    let m=mesh(r#"
        let g=sdf::volume_grid(sdf::sphere([0,0,0],0.73),[-1.17,-1.17,-1.17],[1.17,1.17,1.17],0.08);
        g.grid_extract(0,0xaaaaaa,100000)
    "#);
    assert!(!m.f.is_empty());
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn sampled_mesh_booleans_are_registered(){
    let m=mesh(r#"
        let a=box(1,1,1);
        let b=box(1,1,1).move(0.5,0,0);
        a.mesh_difference(b,#{res:0.08,color:0x8899aa})
    "#);
    assert!((m.volume()-0.5).abs()<0.13);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(eval_mesh("box(1,1,1).mesh_offset(0.1,#{unknown:1})").is_err());
}

#[test]
fn cloth_simulation_is_registered(){
    let m=mesh(r#"
        let panel=box(0.4,0.02,0.4).select_facing([0,1,0],1).move(0,0.8,0);
        let s=panel.cloth_state();
        let solid=box(1,1,1).solid_index();
        s.cloth_simulate(solid,#{steps:40,clearance:0.02}).cloth_mesh()
    "#);
    assert!(m.v.iter().all(|p|p.y>=0.51999));
}

#[test]
fn strand_geometry_is_registered(){
    let m=mesh(r#"
        let g=curl_guide([[0,0,0],[0,1,0]],0.03,1,16);
        hair_bundle(g,#{count:4,samples:12,sides:5,width:0.02,depth:0.01,
            spread:0.03,seed:3,max_triangles:500})
    "#);
    assert_eq!(m.f.len(),480);
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn coons_surface_is_registered(){
    let m=mesh("coons_patch([[0,0,0],[1,0,0]],[[0,1,0],[1,1,0]],[[0,0,0],[0,1,0]],[[1,0,0],[1,1,0]],8,4,0xaaaaaa)");
    assert_eq!(m.f.len(),64);
}

#[test]
fn facial_surface_engine_is_registered(){
    let m=mesh("facial_skin(#{segments:32,rows:16,jaw:1.1,nose:1.2})");
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.grp().iter().any(|g|g.name=="lips"));
    assert!(m.f.len()<2000);
    assert!(eval_mesh("facial_surface(#{rows:1})").is_err());
}

#[test]
fn facial_editing_is_registered(){
    let m=mesh(r#"
        let base=facial_skin(#{segments:32,rows:16});
        let edited=base.landmark_fit([[0,0.1,0.1]],[[0,0.1,0.101]],0.04,0.001);
        let target=base.morph_target(edited);
        target.apply_morph(0.5)
    "#);
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn facial_examples_execute_as_models(){
    for src in [
        include_str!("../../../examples/mesh_modifiers/facial_surface_study.rhai"),
        include_str!("../../../examples/mesh_modifiers/facial_resolution_study.rhai"),
    ]{
        let m=run_model(src,None).unwrap().mesh;
        assert!(!m.f.is_empty());
        assert!(m.v.iter().all(|p|p.to_array().iter().all(|x|x.is_finite())));
        assert!(m.grp().iter().any(|g|g.name=="lips"));
    }
}

#[test]
fn surface_refinement_is_registered(){
    let a=mesh("icosphere(1,2,0xaaaaaa)");
    let b=mesh(r#"icosphere(1,2,0xaaaaaa).refine_surface("bilateral",#{strength:0.4,iterations:2}).taubin_smooth(0.4,-0.42,2).smooth_colors(0.25,2)"#);
    assert_eq!(a.f,b.f);assert!(a.c.iter().zip(&b.c).all(|(a,b)|a.iter().zip(b).all(|(x,y)|(x-y).abs()<1e-12)));
    let c=mesh(r#"icosphere(1,2,0xaaaaaa).brush_stroke("polish",[[0,0,1],[0,0.2,0.98]],0.4,#{iterations:2,max_displacement:0.01})"#);
    assert_eq!(a.f,c.f);
    assert!(a.v.iter().zip(&c.v).all(|(a,b)|(*a-*b).length()<=0.010000001));
    assert!(eval_mesh(r#"box(1,1,1).refine_surface("unknown",#{})"#).is_err());
}

#[test]
fn refinement_demo_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/surface_refinement_study.rhai"),None).unwrap().mesh;
    assert!(!m.f.is_empty());
    assert!(m.grp().iter().any(|g|g.name=="volume_compensated"));
}

#[test]
fn adaptive_refinement_masks_are_registered(){
    let m=mesh(r#"
        let a=icosphere(1,2,0xaaaaaa);
        let o=#{feature_angle:180,iterations:2};
        let mask=a.geodesic_mask([0],0.4,o);
        let mask=mask.mask_feather(0.5,o);
        a.refine_masked("polish",mask,o)
    "#);
    assert_eq!(m.f.len(),320);
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn adaptive_refinement_study_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/adaptive_refinement_study.rhai"),None).unwrap().mesh;
    assert!(!m.f.is_empty());
    assert!(m.grp().iter().any(|g|g.name=="roughness_mask"));
    assert!(m.grp().iter().any(|g|g.name=="normal_polish"));
}

#[test]
fn multiscale_and_repair_are_registered(){
    let m=mesh(r#"
        let a=icosphere(1,2,0xaaaaaa);
        let o=#{feature_angle:180,iterations:3,max_displacement:0.02};
        let mask=a.geodesic_mask([0],0.3,o);
        let b=a.multiscale_polish(mask,[1,4,12],[0.1,0.7,1.0],true,o);
        let mask=mask.mask_rebind(b);
        b.restore_patch(a,mask,o)
    "#);
    assert_eq!(m.f.len(),320);
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn multiscale_study_and_report_execute(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/multiscale_refinement_study.rhai"),None).unwrap().mesh;
    assert!(m.grp().iter().any(|g|g.name=="harmonic_repair"));
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let a=icosphere(1,2,0xaaaaaa);
        let o=#{feature_angle:180,iterations:3};
        let b=a.multiscale_polish([1,4],[0.0,1.0],true,o);
        let q=b.refinement_report(a,o);
        let d=b.surface_deviation(a,100);
        q.triangles == 320 && q.max_displacement > 0.0 && d.forward.samples == 100
    "#).unwrap());
}

#[test]
fn mesh_repair_is_registered(){
    let m=mesh(r#"box(1,1,1).sanitize_mesh(0).repair_winding(true).remove_small_components(4,0)"#);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert_eq!(m.f.len(),12);
}

#[test]
fn intersection_and_hole_tools_are_registered(){
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let a=box(1,1,1);
        let b=a+a.move(0.3,0.3,0.3);
        let q=b.self_intersections(0.000000001,100);
        q.pairs.len()>0 && a.boundary_info().len()==0
    "#).unwrap());
}

#[test]
fn mesh_repair_study_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/mesh_repair_study.rhai"),None).unwrap().mesh;
    assert!(m.grp().iter().any(|g|g.name=="cap"));
    assert!(m.grp().iter().any(|g|g.name=="contact_diagnostic"));
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let a=box(1,1,1);
        let ids=a.face_indices_facing([0,1,0],1);
        let b=a.excise_faces(ids);
        let r=b.fill_small_holes(#{max_perimeter:4.1});
        r.filled==1 && r.mesh.boundary_info().len()==0
    "#).unwrap());
}

#[test]
fn artistic_refinement_is_registered(){
    let m=mesh(r#"
        let a=icosphere(1,2,0xaaaaaa);
        let o=#{feature_angle:180,iterations:3,max_displacement:0.02};
        let mask=a.spatial_mask([[0,0,1]],0.5);
        let b=a.sculpt_clay(mask,0.01,o);
        let b=a.sculpt_layer(b,mask,0.5,o);
        let mask=mask.mask_rebind(b);
        let b=b.sculpt_grooves(mask,[0,0,0],[1,0,0],0.2,0.01,o);
        let mask=mask.mask_rebind(b);
        b.subdivide_detail(mask,0.1,0.05,400,o)
    "#);
    assert!(m.f.len()>320 && m.f.len()<=400);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(eval_mesh(r#"let a=icosphere(1,2,0xaaaaaa); let m=a.spatial_mask([[0,0,1]],0.5); a.sculpt_grooves(m,[0,0,0],[0,0,0],0.2,0.01,#{})"#).is_err());
}

#[test]
fn artistic_refinement_study_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/artistic_refinement_study.rhai"),None).unwrap().mesh;
    assert!(m.grp().iter().any(|g|g.name=="directional_grooves"));
    assert!(m.grp().iter().any(|g|g.name=="planar"));
}

#[test]
fn mathematical_face_v2_is_registered(){
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let p=facial_proportions(#{mathematical:true,eye_gap_ratio:1.0,mouth_width_ratio:0.36});
        (p.eye_gap_ratio-1.0).abs()<0.000001 && (p.mouth_width_ratio-0.36).abs()<0.000001
    "#).unwrap());
    let m=run_model(include_str!("../../../examples/mesh_modifiers/mathematical_face_v2.rhai"),None).unwrap().mesh;
    assert!(m.grp().iter().any(|g|g.name=="eyelid_L"));
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn anatomical_face_v3_is_registered(){
    let m=mesh(r#"anatomical_face_v3(#{res:0.0045, max_triangles:100000})"#);
    assert!(m.f.len()>1000 && m.f.len()<=100000);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert_eq!(m.grp()[0].name,"anatomical_face_v3");
    assert!(eval_mesh(r#"anatomical_face_v3(#{res:0})"#).is_err());
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let o=#{};
        let l=anatomical_face_v3_landmarks(o);
        let f=anatomical_face_field(o);
        f.distance(l.nose_tip).abs()<0.000001
    "#).unwrap());
}
#[test]
fn anatomical_face_v3_example_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/anatomical_face_v3.rhai"),None).unwrap().mesh;
    assert!(!m.f.is_empty());
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.f.len()<=250000);
}

#[test]
fn anatomical_face_v4_and_polish_are_registered(){
    let m=mesh(r#"anatomical_face_v4(#{res:0.0038,max_triangles:250000},1)"#);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.grp().iter().any(|g|g.name=="eyeball_L"));
    assert!(m.grp().iter().any(|g|g.name=="eyeball_R"));
    assert!(m.f.len()<=250000);
    assert!(eval_mesh(r#"anatomical_face_v4(#{res:0.01},1)"#).is_err());
    let m=mesh(r#"icosphere(1.02,2,0x999999).implicit_surface_polish(sdf::sphere([0,0,0],1),0.1,2,0.25)"#);
    assert_eq!(m.f.len(),320);
}
#[test]
fn anatomical_face_v4_hq_example_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/anatomical_face_v4.rhai"),None).unwrap().mesh;
    assert!(m.f.len()<=250000);
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn anatomical_face_v5_rhai_presets_and_fitting(){
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let p=facial_preset_v5("neutral");
        let target=p.face;
        target.nose=1.25;
        let a=anatomical_face_v5_landmarks(target,p.detail);
        let f=fit_facial_landmarks_v5(p.face,p.detail,a,4);
        f.final_error < f.initial_error && f.evaluations > 1
    "#).unwrap());
    assert!(eval_mesh(r#"let p=facial_preset_v5("unknown"); anatomical_face_v5(p.face,p.detail,0)"#).is_err());
}
#[test]
fn anatomical_face_v5_example_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/anatomical_face_v5.rhai"),None).unwrap().mesh;
    assert!(m.f.len()<=250000);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.grp().iter().any(|g|g.name=="anatomical_face_v5_skin"));
}

#[test]
fn facial_multiview_rhai_projection_and_fit(){
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let p=facial_preset_v5("neutral");
        let target=p.face;
        target.eye_gap_ratio=1.1;
        target.nose=1.24;
        let a=#{yaw:0,scale:1000,cx:400,cy:400};
        let b=#{yaw:90,scale:1000,cx:400,cy:400};
        let x=project_facial_landmarks(target,p.detail,a);
        let y=project_facial_landmarks(target,p.detail,b);
        let q=triangulate_facial_point([#{camera:a,point:x.nose_tip},#{camera:b,point:y.nose_tip}]);
        let l=anatomical_face_v5_landmarks(target,p.detail);
        let fit=fit_facial_multiview(p.face,p.detail,[
            #{camera:a,normalization:280,landmarks:x},
            #{camera:b,normalization:280,landmarks:y}
        ],#{passes:6,regularization:0.0});
        (q.z-l.nose_tip.z).abs()<0.000001 && fit.final_loss<fit.initial_loss
    "#).unwrap());
}
#[test]
fn facial_multiview_study_executes(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/facial_multiview_study.rhai"),None).unwrap().mesh;
    assert!(m.f.len()<=250000);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.grp().iter().any(|g|g.name=="anatomical_face_v5_skin"));
}

#[test]
fn facial_contour_rhai_calibration_and_masks(){
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let p=facial_preset_v5("neutral");
        let c=#{yaw:0,roll:8,scale:1000,cx:200,cy:200};
        let l=project_facial_landmarks(p.face,p.detail,c);
        let q=calibrate_facial_camera(p.face,p.detail,#{yaw:0},l);
        let r=#{crop:[0,0,400,400],width:16,height:16,depth_samples:24};
        let rows=render_facial_silhouette(p.face,p.detail,c,r);
        let m=compare_facial_silhouette(p.face,p.detail,c,r,rows);
        q.rms_pixels<0.00001 && m.iou==1.0
    "#).unwrap());
}
#[test]
fn facial_contour_fit_rhai_returns_diagnostics(){
    let mut e=rhai::Engine::new();crate::api::register(&mut e);
    assert!(e.eval::<bool>(r#"
        let p=facial_preset_v5("neutral");
        let r=#{crop:[0,0,400,400],width:16,height:16,depth_samples:24};
        let target=p.face;
        target.width=target.height*0.80;
        let views=[];
        for yaw in [0,90]{
            let c=#{yaw:yaw,scale:1000,cx:200,cy:200};
            let rows=render_facial_silhouette(target,p.detail,c,r);
            views.push(#{camera:c,raster:r,rows:rows});
        }
        let fit=fit_facial_contours(p.face,p.detail,views,#{passes:1});
        fit.final_loss<=fit.initial_loss && fit.final_metrics.len()==2 && fit.evaluations<=18
    "#).unwrap());
}

#[test]
fn level_zero_curvature_and_base_mesh_rhai(){
    let m=mesh(r#"
        let source=icosphere(1.0,3,0x999999);
        let r=source.build_base_mesh(#{target_triangles:400,samples:512,
            max_sample_error:0.08,max_rms_error:0.04,max_bounds_error:0.06});
        r.mesh
    "#);
    assert!(m.f.len()<=400);
    assert!(m.boundary_loops().unwrap().is_empty());
    let e=engine(None);
    assert!(e.eval::<bool>(r#"
        let m=icosphere(2.0,3,0x999999);
        let r=m.curvature_report(#{});
        let mask=m.curvature_mask(0.1,0.9,#{});
        r.reliable>0 && r.mean_signed_curvature>0.0 && mask.mask_stats().affected>0
    "#).unwrap());
    assert!(eval_mesh("icosphere(1,2,0x999999).build_base_mesh(#{target_triangles:0}).mesh").is_err());
}

#[test]
fn primary_face_cage_example_is_direct_and_closed(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/primary_face_cage.rhai"),None).unwrap().mesh;
    assert_eq!(m.f.len(),1920);
    assert_eq!(m.v.len(),962);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.volume()>0.);
    assert!(eval_mesh("primary_face_cage(#{max_triangles:1900})").is_err());
}

#[test]
fn topographic_face_study_example(){
    let m=run_model(include_str!("../../../examples/mesh_modifiers/topographic_face_study.rhai"),None).unwrap().mesh;
    assert_eq!(m.f.len(),544);
    assert_eq!(m.v.len(),274);
    assert!(m.boundary_loops().unwrap().is_empty());
}

#[test]
fn topographic_human_body_example_is_closed_and_budgeted(){
    let m=run_model(include_str!("../../../examples/skeleton/topographic_human_body.rhai"),None).unwrap().mesh;
    let s=run_model(include_str!("../../../examples/skeleton/topographic_human_body_smooth.rhai"),None).unwrap().mesh;
    assert_eq!(m.f.len(),1728);
    assert_eq!(m.v.len(),866);
    assert_eq!(m.v,s.v);assert_eq!(m.f,s.f);
    assert!(m.boundary_loops().unwrap().is_empty());
    assert!(m.volume()>0.);
}

#[test]
fn topographic_body_v2_rhai_examples_and_guides(){
    let m=run_model(include_str!("../../../examples/skeleton/topographic_human_body_v2.rhai"),None).unwrap().mesh;
    let s=run_model(include_str!("../../../examples/skeleton/topographic_human_body_v2_smooth.rhai"),None).unwrap().mesh;
    let a=run_model(include_str!("../../../examples/skeleton/topographic_human_body_v2_athletic.rhai"),None).unwrap().mesh;
    assert_eq!(m.f.len(),1936);
    assert_eq!(m.v.len(),970);
    assert_eq!(m.f,s.f);assert_eq!(m.v,s.v);
    assert_eq!(a.f.len(),1936);
    assert!(a.boundary_loops().unwrap().is_empty());
    assert_ne!(a.v,m.v);
    let e=engine(None);
    assert!(e.eval::<bool>(r#"let p=topographic_body_landmarks(#{height:1.8}); p.len()==17"#).unwrap());
    assert!(eval_mesh("topographic_human_body_v2(#{definition:2.0})").is_err());
}

#[test]
fn body_v3_continuity_api_preserves_topology_and_budget(){
    let m=run_model(include_str!("../../../examples/skeleton/topographic_human_body_v3.rhai"),None).unwrap().mesh;
    assert_eq!(m.f.len(),1936);
    assert_eq!(m.v.len(),970);
    assert!(m.boundary_loops().unwrap().is_empty());
    let e=engine(None);
    assert!(e.eval::<bool>(r#"let r=topographic_body_continuity(#{},0.8);
        r.energy_after<=r.energy_before+0.000000000001 &&
        r.contacts_after<=r.contacts_before"#).unwrap());
    assert!(eval_mesh("topographic_human_body_v3(#{},2.0)").is_err());
}

#[test]
fn vary_replaces_named_numbers() {
    let dir = std::env::temp_dir().join(format!("geomeshy-vary-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("m.rhai");
    std::fs::write(&path, "const W = vary(\"wide\", 1);\nfn build() { box(global::W, vary(\"tall\", 2.0), 1) }").unwrap();
    let size = |v: &[(&str, f64)]| {
        let v: Vec<_> = v.iter().map(|(n, x)| (n.to_string(), *x)).collect();
        load_variant(&path, None, &v).map(|m| {
            let (lo, hi) = m.mesh.bounds();
            (hi.x - lo.x, hi.y - lo.y)
        })
    };
    assert_eq!(size(&[]).unwrap(), (1.0, 2.0));
    assert_eq!(size(&[("wide", 3.0), ("tall", 0.5)]).unwrap(), (3.0, 0.5));
    let e = size(&[("deep", 1.0)]).unwrap_err();
    assert!(e.contains("deep") && e.contains("tall, wide"), "{e}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn closed_sdf_meshes_can_always_be_decimated() {
    // Two balls touching at a point pinch an ordinary surface net.
    let src = |closed: bool| {
        format!("sdf::mesh(sdf::union([sdf::sphere([0.0, 0.5, 0.0], 0.1), sdf::sphere([0.14, 0.64, 0.0], 0.1), sdf::sphere([0.0, 0.5, 0.203], 0.1)]), #{{ lo: [-0.2, 0.3, -0.2], hi: [0.35, 0.85, 0.4], res: 0.02, closed: {closed} }}).repair_winding(true).decimate_qem(300)")
    };
    let m = eval_mesh(&src(true)).unwrap();
    assert!(m.f.len() <= 300 && m.f.len() > 100, "{}", m.f.len());
    assert!(eval_mesh("sdf::mesh(sdf::sphere([0, 0.5, 0], 0.1), #{ closed: 1 })").unwrap_err().contains("closed"));
}

#[test]
fn scene_and_camera_reach_the_model() {
    let m = run_model(
        r#"
        const CAM = camera_fit([[-16,0,-12,672,112],[16,0,-12,1205,112],[-16,0,12,683,508],
            [16,0,12,1500,508],[0,0,0,995,285],[0,14,0,1040,62]], [1582,560]);
        const AT = on_ground(CAM, [[995,285]]);
        const SCENE = #{ size: [640, 270], camera: CAM };
        fn build() { box(1, 1, 1).move(global::AT[0][0], 0.5, global::AT[0][1]).named("a") }
        "#,
        None,
    )
    .unwrap();
    let scene = m.meta.scene.unwrap();
    assert_eq!(scene["size"][0], 640);
    assert!(scene["camera"]["error"].as_f64().unwrap() < 15.0);
    let c = m.mesh.v.iter().fold(0.0, |a, p| a + p.x) / m.mesh.v.len() as f64;
    assert!(c.abs() < 1.5, "{c}");
}

#[test]
fn hidden_faces_and_uv_report_from_scripts() {
    let nested = "join([box(1, 1, 1), box(0.2, 0.2, 0.2)])";
    assert_eq!(eval_mesh(nested).unwrap().f.len(), 24);
    assert_eq!(eval_mesh(&format!("{nested}.remove_hidden()")).unwrap().f.len(), 12);
    let e = eval_mesh(&format!("{nested}.remove_hidden(#{{ ray: 8 }})")).unwrap_err();
    assert!(e.contains("rays, spacing"), "{e}");
    let m = run_model(
        r#"
        fn build() {
            let r = box(1, 1, 1).uv_report(#{ size: 256 });
            if !r.ok || r.faces != 12 || r.overlap_texels != 0 { throw "uv report: " + r; }
            if join([box(1, 1, 1), box(0.2, 0.2, 0.2)]).hidden_faces(#{}).len() != 12 { throw "hidden faces"; }
            let o = object("crate");
            o.remove_hidden();
            o.box([0, 0, 0], [1, 1, 1], "wood");
            o.box([0, 0, 0], [0.2, 0.2, 0.2], "wood"); // added later, still removed
            o
        }
        "#,
        None,
    )
    .unwrap();
    let asset = m.asset.unwrap();
    assert_eq!(asset.objects[0].f.len(), 12);
    let (report, warnings) = asset.report();
    assert_eq!(report["crate"]["hidden_removed"], 12);
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn hidden_and_uv_options_are_listed_apart() {
    let options = |name: &str| {
        let all = help::signatures().iter().filter(|s| s.name == name);
        all.flat_map(|s| s.options.clone()).collect::<Vec<_>>()
    };
    assert_eq!(options("hidden_faces"), ["rays", "spacing", "ground", "backfaces"]);
    assert_eq!(options("uv_report"), ["size", "padding", "hard_angle", "max_stretch"]);
}

#[test]
fn detailed_version_is_optional_and_checked() {
    let dir = std::env::temp_dir().join(format!("gm-high-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let high = |src: &str| {
        let p = dir.join("m.rhai");
        std::fs::write(&p, src).unwrap();
        load_high(&p, None)
    };
    let low = "fn build() { box(1, 1, 1) }";
    assert!(high(low).unwrap().is_none());
    assert_eq!(high(&format!("{low} fn build_high() {{ sphere(1, 8, 6) }}")).unwrap().unwrap().0.f.len(), 96);
    let object = r#"fn build_high() { let o = object("a"); o.box([0, 0, 0], [1, 1, 1], "wood"); o }"#;
    assert_eq!(high(&format!("{low} {object}")).unwrap().unwrap().1.unwrap().objects.len(), 1);
    let e = high(&format!("{low} fn build_high() {{ 3 }}")).unwrap_err();
    assert!(e.contains("build_high() must return"), "{e}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_tunic_is_drafted_sewn_and_draped_on_a_human() {
    let src = r#"
const MATERIALS = #{ skin: #{ color: 0xffdcc8, painted: true }, wool: #{ color: 0xffffff }, trim: #{ color: 0xffffff, glow: 1 } };
const STAGE = #{ camera: #{ from: [0, 1, 5] } };
fn build() {
    let h = human(#{ height: 1.6, levels: #{ waist: 1.05 }, trunk: [[1.05, 0.18, 0.14]], smooth: 20 });
    let t = sewing(h);
    for q in [["front", -90, 90], ["back", 90, 270]] {
        t.panel(q[0], |u, v| { let a = radians(lerp(q[1], q[2], u)); h.rest_around([0, lerp(1.10, 0.92, v), 0], [sin(a), 0, cos(a)]) },
            #{ grid: [9, 9], room: |u, v| 0.004 + 0.02 * v });
    }
    t.sew("front.right", "back.left"); t.sew("back.right", "front.left");
    t.pin("front.top", #{}); t.pin("back.top", #{});
    let d = t.drape(#{ res: 0.025, sew: 20, settle: 20, gap: 0.005 });
    if d.drape_quality().open_seam > 0.004 { throw `open seam: ${d.drape_quality()}`; }
    if t.pattern().len() != 2 || d.edge("front.top", 0).points.len() < 5 { throw "pattern"; }
    let spot = d.at("front", 0.5, 0.5, 0.0);
    if spot.normal.z < 0.5 { throw "the front must face +Z"; }
    let o = object("tunic");
    o.cloth(d, [], ["wool", "trim"], #{ thickness: 0.003, band: |p, u, v| v * 4.0, color: |p, u, v, b| if b % 2 == 0 { [1, 0, 0] } else { [0, 0, 1] } });
    let b = object("body"); b.mesh(h.body(0xffffff), "skin");
    [b, o]
}"#;
    let model = run_model(src, None).unwrap();
    assert_eq!(model.meta.stage.unwrap()["camera"]["from"][2], 5);
    let m = model.mesh;
    assert!(m.glow.contains("tunic/trim"), "{:?}", m.glow);
    assert!(m.c.iter().any(|c| c[0] > 0.3 && c[2] == 0.0) && m.c.iter().any(|c| c[2] > 0.3 && c[0] == 0.0));
    assert_eq!(m.painted.len(), 1);
    let bad = src.replace("\"front.right\", \"back.left\"", "\"front.side\", \"back.left\"");
    assert!(run_model(&bad, None).err().unwrap().contains("side"));
}

#[test]
fn a_dressed_human_performs_with_loose_and_free_objects() {
    let dir = std::env::temp_dir().join(format!("geomeshy-puppet-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("act.rhai");
    let src = r#"
const MATERIALS = #{ skin: #{ color: 0xffdcc8 }, wood: #{ color: 0x805030 } };
const FILM = #{ shots: [#{ clip: "nod", seconds: 0.5 }] };
fn build_skin() {
    let h = human(#{ height: 1.6, trunk: [[1.0, 0.24, 0.17, 0.0, 0.02]] });
    let body = object("body"); body.mesh(h.body(0xffffff).layer("skin"), "skin");
    let shut = object("body"); shut.mesh(human(#{ height: 1.6, trunk: [[1.0, 0.24, 0.17, 0.0, 0.02]], face: #{ eyeBlink: 1 } }).body(0xffffff).layer("skin"), "skin");
    let hand = h.joint("hand_r"); let staff = object("staff"); staff.box(hand, [0.02, 1, 0.02], "wood");
    let tail = object("tail"); tail.box([0, 1.0, -0.3], [0.04, 0.4, 0.01], "wood");
    let rock = object("rock"); rock.box([1, 0, 0], [0.2, 0.2, 0.2], "wood");
    h.puppet([body, staff, tail, rock], #{ materials: global::MATERIALS, hold: #{ staff: "hand_r" }, free: #{ rock: [1, 0, 0] }, shapes: #{ blink: [shut] },
        loose: #{ tail: [#{ name: "tail", from: "pelvis", path: [[0, 1.2, -0.3], [0, 1.0, -0.3], [0, 0.8, -0.3]], stiff: 40, drag: 6, hang: 1 }] } })
}
fn build_animations(skin) {
    [skin.perform("nod", 0.5, 20, |t| #{ face: #{ blink: 2 * t }, hand_l: #{ fingers: [0, 0, 1], palm: [0, 1, 0], curl: 0 }, turn: #{ head: [30 * t, 0, 0] }, move: #{ pelvis: [0, -0.05 * t, 0], rock: [0, 2 * t, 0] }, foot_l: #{}, foot_r: #{}, wind: [4, 0, 0] })]
}"#;
    std::fs::write(&file, src).unwrap();
    let (skin, clips, meta) = load_performance(&file).unwrap();
    assert_eq!(meta.film.unwrap()["shots"][0]["clip"], "nod");
    let at = |t: f64| skin.posed(&clips[0].sample(t, false).unwrap()).unwrap();
    let (a, b) = (at(0.0), at(0.5));
    let mesh = skin.mesh();
    let span = |name: &str| {
        let g = mesh.grp().into_iter().find(|g| g.name.starts_with(name)).unwrap();
        mesh.f[g.start..g.end].iter().flatten().map(|&i| i as usize).collect::<Vec<_>>()
    };
    for i in span("rock") {
        assert!((b[i] - a[i] - geomeshy_core::Vec3::new(0.0, 1.0, 0.0)).length() < 1e-6);
    }
    let low = span("tail").into_iter().min_by(|&i, &j| mesh.v[i].y.total_cmp(&mesh.v[j].y)).unwrap();
    assert!(b[low].x > 0.005, "the wind pushes the tail: {:?}", b[low]);
    // The clip turned the left hand: its middle finger points forward.
    let pose = clips[0].sample(0.5, false).unwrap().world();
    let at = |bone: &str| pose[skin.rig().index(bone).unwrap()].translation;
    assert!((at("middle_03_l") - at("middle_01_l")).normalize().z > 0.999);
    // The clip ends with closed eyes: only the lids moved on the skin, down over the eyes.
    let blink = &skin.shapes()[0];
    assert!(blink.name == "blink" && (100..4000).contains(&blink.moves.len()), "{}", blink.moves.len());
    let lid = blink.moves.iter().max_by(|a, b| a.1.length().total_cmp(&b.1.length())).unwrap();
    assert!(lid.1.y < -0.003, "{:?}", lid.1);
    let mut open = clips[0].sample(0.5, false).unwrap();
    open.set_shape("blink", 0.0).unwrap();
    let still = skin.posed(&open).unwrap()[lid.0 as usize];
    assert!(((b[lid.0 as usize] - still).length() - lid.1.length()).abs() < 1e-9);
    let sole = span("body").into_iter().min_by(|&i, &j| mesh.v[i].y.total_cmp(&mesh.v[j].y)).unwrap();
    assert!((b[sole] - a[sole]).length() < 0.004, "the feet stay planted");
    let fails = |from: &str, to: &str| {
        std::fs::write(&file, src.replace(from, to)).unwrap();
        load_performance(&file).err().expect("must fail")
    };
    assert!(fails("hold: #{ staff", "hold: #{ stick").contains("no object named"));
    assert!(fails("wind: [4", "gust: [4").contains("gust"));
    assert!(fails("face: #{ blink", "face: #{ wink").contains("the puppet has: blink"));
    assert!(fails("blink: [shut]", "blink: [rock, tail, staff, object(\"body\")]").contains("same points"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn hands_drawings_and_parts_along_a_path() {
    let o = run_model(r#"
const MATERIALS = #{ m: #{ color: 0x808080 } };
const REFERENCE = #{ image: "a.png", height: 2.0, views: [#{ view: "side", center: 100, floor: 500, top: 100 }] };
fn build() {
    let h = human(#{ height: 1.7, hand_r: #{ fingers: [0, 0, 1], palm: [1, 0, 0], hold: 0.015 }, hand_l: #{ fingers: [1, 0, 0], palm: [0, 1, 0] } });
    // One calibration for measuring and for comparing.
    let d = drawing("side", global::REFERENCE).at(90, 300); assert(abs(d.y - 1.0) < 1e-9 && abs(d.z - 0.05) < 1e-9, "reference");
    let g = h.grip("hand_r");
    assert(dot(g.up, vec3(0, 1, 0)) > 0.99 && dot(h.grip("hand_l").palm, vec3(0, 1, 0)) > 0.99, "hands");
    // The same place on both legs and arms.
    let a = h.rest_leg("l", 90, 0.5); let b = h.rest_leg("r", 90, 0.5);
    assert(abs(a.x + b.x) < 0.002 && a.x > 0.05 && abs(a.y - 0.5) < 0.001, "legs");
    assert(h.rest_arm("l", 90, 0.5).y > h.rest_arm("l", -90, 0.5).y && h.rest_trunk(0, 1.1).z > h.rest_trunk(180, 1.1).z, "around");
    let front = drawing("front", #{ center: 300, floor: 900, top: 50, height: 1.7 });
    let side = drawing("side", #{ center: 300, floor: 900, top: 50, height: 1.7 });
    assert(length(front.at(400, 400) - vec3(0.2, 1.0, 0)) < 1e-9 && length(side.at(200, 400, 0.1) - vec3(0.1, 1.0, 0.2)) < 1e-9, "drawing");
    let o = object("parts");
    let s = h.section([0, 1.0, 0], [0, 1, 0], 32);
    o.strap(s.points, s.normals, 0.03, 0.004, "m", #{ gap: 0.004, closed: true });
    o.sweep([g.at - g.up * 0.1, g.at, g.at + g.up * 0.1], [0.015, 0.015], "m", #{ colors: [0xff0000, 0x00ff00, 0x0000ff] });
    o.sheet([[[0, 0, 1], [0, 1, 1]], [[1, 0, 1], [1, 1, 1]]], 0.05, "m", #{ away: [0, 0, 0], rot: facing([0, 1, 0], [1, 0, 0]) });
    o
}
fn assert(ok, what) { if !ok { throw what; } }"#, None).unwrap();
    let asset = o.asset.expect("an asset");
    let (report, warnings) = asset.report();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(report["parts"]["open_edges"], 0);
}

/// The guide shows pieces of a script that runs, and the script holds up as a character.
#[test]
fn the_lesson_of_the_guide_builds_and_moves() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let guide = std::fs::read_to_string(root.join("docs/character-from-reference.md")).unwrap().replace("\r\n", "\n");
    let path = root.join("examples/from_reference/lesson.rhai");
    let script = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    let blocks: Vec<&str> = guide.split("```rhai\n").skip(1).map(|b| b.split("```").next().unwrap().trim_end()).collect();
    assert!(blocks.len() > 8);
    for b in blocks {
        assert!(script.contains(b), "not in the lesson:\n{b}");
    }
    let (_, warnings) = load_model(&path).unwrap().asset.expect("objects").report();
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn a_character_script_gets_what_it_expects() {
    let m = run_model(r#"
const MATERIALS = #{ m: #{ color: 0x4060c0 } };
fn build() {
    let h = human(#{ height: 1.7, aim: #{ thigh_l: [0.3, -1, 0.1] } });
    // A pixel of the drawing looks at the body as it stands, and tells which skin that is.
    let knee = h.joint("calf_l"); let q = h.posed_cast([knee.x, knee.y, 1], [0, 0, -1]);
    if length(h.skin_point(q.rest).point - q.point) > 1e-6 || q.normal.z < 0.5 { throw "posed"; }
    let o = object("o"); let glove = h.garment(|p, region| if region == "hand_l" { 1.0 } else { -1.0 }, #{ thickness: 0 }); o.mesh(glove, "m");
    // A profile may be written from either end.
    o.lathe([[0, 0], [0.1, 0], [0.1, 0.2], [0, 0.2]], "m", #{ at: [1, 0, 0] });
    o.lathe([[0, 0.2], [0.1, 0.2], [0.1, 0], [0, 0]], "m", #{ at: [2, 0, 0] });
    o
}"#, None).unwrap().mesh;
    let c = m.c[0];
    assert!((c[2] / c[0] - 3.0).abs() < 1.5 && c[2] > 0.5, "the color of the material, not a gray one: {c:?}");
    for f in m.f.iter().filter(|f| m.v[f[0] as usize].x > 0.8) {
        let [a, b, c] = [0, 1, 2].map(|k| m.v[f[k] as usize]);
        let axis = geomeshy_core::Vec3::new(if a.x > 1.5 { 2.0 } else { 1.0 }, 0.1, 0.0);
        assert!((b - a).cross(c - a).dot((a + b + c) / 3.0 - axis) > 0.0, "inside out at {a:?}");
    }
    let e = run_model("fn build() { let q = [[1, 2], 3]; q[0].map(|p| p + q[1]); box(1, 1, 1) }", None).unwrap_err();
    assert!(e.contains("copy it first"), "{e}");
}

