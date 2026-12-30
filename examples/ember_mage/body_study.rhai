// The human base on its own: shape controls, a pose, and clothes cut from the body.
const TITLE = "Human base study";
const VIEWS = ["front", "side", "back"];
const MATERIALS = #{
    skin:  #{ color: 0xf0c3a6, roughness: 0.6 },
    eyes:  #{ color: 0xf4f1ec, roughness: 0.3 },
    cloth: #{ color: 0x34343c, roughness: 0.8 },
    trim:  #{ color: 0x8a2433, roughness: 0.7 },
};
fn figure(name, x, options) {
    let h = human(options); let o = object(name);
    let at = #{ at: [x, 0, 0] };
    o.mesh(h.body(0xffffff).layer("skin"), "skin", at);
    o.mesh(h.body(0xffffff).layer("eyes"), "eyes", at);
    let neck = h.rest_joint("neck_01").y; let wrist = h.rest_joint("hand_l"); let elbow = h.rest_joint("lowerarm_l");
    let arm = normalize(wrist - elbow);
    // One suit: from the neck down, open at the wrists.
    let suit = h.garment(|p, region| {
        let q = vec3(abs(p.x), p.y, p.z);
        if region == "head" || region == "torso" { neck + 0.01 - p.y }
        else if region.starts_with("hand") || region.starts_with("arm") { dot(wrist - q, arm) - 0.02 }
        else { 1.0 }
    }, #{ gap: 0.006, thickness: 0.003, smooth: 3, color: 0xffffff });
    o.mesh(suit, "cloth", at);
    let waist = h.section(h.rest_joint("spine_01"), [0, 1, 0], 48);
    o.tube(waist.points.map(|p| p + vec3(x, 0, 0)) + [waist.points[0] + vec3(x, 0, 0)], 0.012, "trim");
    o.finish(#{ ao: 0.5, ao_distance: 0.2 })
}
fn build() {
    [
        figure("woman", -0.75, #{ height: 1.65 }),
        figure("stylized", 0.0, #{ height: 1.70, legs: 1.12, ideal: 1.0, waist: -0.5, weight: -0.4,
            aim: #{ lowerarm_l: [0.75, 0.25, 0.6] }, pose: #{ hand_l: [0, 0, 20] } }),
        figure("man", 0.85, #{ height: 1.82, male: 1.0, muscle: 0.4 }),
    ]
}
