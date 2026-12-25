// Low-poly shield with its detail baked into textures:
//   geomeshy bake examples/game_assets/baked_shield.rhai --out out/shield
// build() is what the game draws. build_high() is only baked: plank grooves, wood
// grain, rivets and an engraved boss become a normal map, occlusion and color.
const TITLE = "Baked shield";
const MATERIALS = #{
    wood: #{ color: 0xffffff, roughness: 0.8 },
    iron: #{ color: 0x8d95a3, metallic: 0.6, roughness: 0.4 },
};
const EXPECT = #{ width: [0.9, 1.1], height: [0.9, 1.1], triangles: [100, 700] };

const FACE_ON = [90, 0, 0]; // lathes turn around Y, bottom to top; the shield faces +Z

fn dome(r) { 0.095 * (1.0 - (r / 0.45) ** 2) }

fn rim(o, segs) {
    o.lathe([[0.43, -0.045], [0.5, -0.035], [0.5, 0.02], [0.43, 0.03], [0.43, -0.045]], "iron",
        #{ segs: segs, rot: global::FACE_ON });
}

fn build() {
    let o = object("shield");
    // Shallow dome, radius then height, closed at the back.
    let profile = [[0.0, -0.03], [0.45, -0.03]];
    for r in [0.45, 0.3, 0.15, 0.0] { profile.push([r, dome(r)]); }
    o.lathe(profile, "wood", #{ segs: 24, rot: global::FACE_ON, color: 0x8a5a34 });
    rim(o, 24);
    o.lathe([[0.0, 0.06], [0.14, 0.06], [0.12, 0.1], [0.07, 0.15], [0.0, 0.17]], "iron", #{ segs: 16, rot: global::FACE_ON });
    o.box([0, 0, -0.07], [0.05, 0.3, 0.02], "wood", #{ color: 0x4d3322 }); // grip
    for y in [-0.14, 0.14] { o.box([0, y, -0.045], [0.05, 0.03, 0.05], "iron"); }
    // The dome runs under the rim and the boss: those faces never show.
    o.remove_hidden();
    o.finish(#{ ao: 0.9, ao_distance: 0.12 })
}

fn build_high() {
    let o = object("shield");
    // One grid per plank, cut to the round: the gaps follow the mesh and stay straight.
    for k in -3..=3 {
        let x0 = max(k * 0.13 - 0.065, -0.4499);
        let x1 = min(k * 0.13 + 0.065, 0.4499);
        let tone = 0.86 + 0.28 * noise3([k * 7.3, 0, 0], 5);
        let rows = [];
        let colors = [];
        for i in 0..=32 {
            let x = x0 + (x1 - x0) * i / 32.0;
            let half = sqrt(0.45 * 0.45 - x * x);
            let edge = smoothstep(0.0, 0.009, min(x - x0, x1 - x));
            let row = [];
            for j in 0..=100 {
                let y = half * (j / 50.0 - 1.0);
                let grain = fbm3([x * 60.0, y * 5.0, k * 9.0], 3, 3);
                row.push([x, y, dome(sqrt(x * x + y * y)) - 0.006 * (1.0 - edge) + 0.0025 * grain]);
                colors.push(shade(0x9a6538, (tone + 0.3 * grain) * (0.6 + 0.4 * edge)));
            }
            rows.push(row);
        }
        o.grid(rows, "wood", #{ toward: [0, 0, 1], colors: colors });
    }
    o.lathe([[0.0, -0.03], [0.45, -0.03], [0.45, 0.0]], "wood", #{ segs: 96, rot: global::FACE_ON, color: 0x8a5a34 });
    rim(o, 96);
    for i in 0..12 {
        let a = 2.0 * PI() * (i + 0.5) / 12.0;
        o.lathe([[0.0, 0.0], [0.016, 0.0], [0.011, 0.011], [0.0, 0.016]], "iron",
            #{ segs: 16, rot: global::FACE_ON, at: [0.465 * cos(a), 0.465 * sin(a), 0.024], color: 0xffe2a8 });
    }
    // Rings engraved in the boss.
    let profile = [[0.0, 0.05]];
    for i in 0..=90 {
        let t = 1.0 - i / 90.0;
        let r = 0.14 * t;
        let dome = 0.17 - 0.11 * t * t;
        profile.push([r, dome - if abs((t * 5.0) % 1.0 - 0.5) < 0.12 { 0.004 } else { 0.0 }]);
    }
    o.lathe(profile, "iron", #{ segs: 64, rot: global::FACE_ON });
    o.box([0, 0, -0.07], [0.05, 0.3, 0.02], "wood", #{ color: 0x4d3322, bevel: 0.006 });
    for y in [-0.14, 0.14] { o.box([0, y, -0.045], [0.05, 0.03, 0.05], "iron", #{ bevel: 0.004 }); }
    o.finish(#{ ao: 0.0 })
}
