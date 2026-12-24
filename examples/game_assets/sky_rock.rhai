// Floating rock with grass: voxel blob sculpted with Perlin and Voronoi noise.
const TITLE = "Sky rock";
const VIEWS = ["front", "35,-25", "35,20"];
const MATERIALS = #{ rock: #{ color: 0x9a8f86, roughness: 0.95 }, grass: #{ color: 0x7fae4a }, crystal: #{ color: 0x86d8ff, glow: 0.5 } };

fn build() {
    random_seed(11);
    let balls = [[[0, -0.6, 0], [4.2, 1.5, 3.6]]];
    for i in 0..13 {
        let a = i * 2.4; let r = 2.9 * sqrt(i / 13.0);
        let h = random(1.6, 2.4) * (1.35 - r / 3.4);
        balls.push([[cos(a) * r * 1.1, -1.0 - h, sin(a) * r * 0.95], [random(0.8, 1.2), h, random(0.8, 1.2)]]);
    }
    let body = blob(balls, 0.16, #{ smooth: 3, triangles: 6000 });
    let rock = body.displace(|p, n| {
        let side = 1.0 - n.y.max(0.0);
        let c = voronoi3([p.x * 0.9, p.y * 0.3, p.z * 0.9]);
        let crack = smoothstep(0.14, 0.0, c.d2 - c.d1);
        (perlin3(p * 0.8) * 0.25 + perlin3(c.cell * 5.3) * 0.35 - crack * 0.22) * side
    });

    let o = object("rock");
    o.mesh(rock.drop_where(|p| p.y > 0.55), "rock", #{ color: |p, n| shade([1, 0.96, 0.9], 0.75 + 0.25 * smoothstep(-5, 0.5, p.y) + 0.12 * perlin3(p * 2.0)) });
    // Lawn that drapes over the rim, thicker where the noise says so.
    let rows = [];
    for i in 0..=9 {
        let t = i / 9.0; let row = [];
        for j in 0..=40 {
            let a = j * 2.0 * PI() / 40; let k = j % 40;
            let rim = 1.0 + 0.05 * perlin3([cos(a) * 2.0, sin(a) * 2.0, 3]);
            let drop = if i == 9 { 0.55 + 0.35 * perlin3([k * 0.9, 1.5, 0.5]) } else { 0.0 };
            let p = vec3(cos(a) * 4.15 * rim * t.min(0.97), 0, sin(a) * 3.6 * rim * t.min(0.97));
            row.push(vec3(p.x, 0.98 - 0.45 * t ** 4 + 0.14 * perlin3(p * 0.7) - drop, p.z));
        }
        rows.push(row);
    }
    o.grid(rows, "grass", #{ away: [0, -3, 0], colors: rows.reduce(|all, r| all + r.map(|p| shade([1, 1, 0.9], 0.9 + 0.3 * perlin3(p * 1.7))), []) });
    for k in 0..16 {
        let a = random(0, 6.28); let r = random(0.5, 3.0);
        let base = vec3(cos(a) * r * 1.1, 0.88, sin(a) * r);
        for j in 0..5 { o.feather(base, [cos(j * 1.3) * 0.5, 1, sin(j * 1.3) * 0.5], [cos(j * 1.3), -0.4, sin(j * 1.3)], random(0.35, 0.6), 0.12, "grass", #{ color: [0.7, 0.8, 0.5], to: [1.15, 1.1, 0.8], steps: 3 }); }
    }
    for c in [[1.9, 0.75, 0.9, 0.3, 1.5, 14], [2.4, 0.7, 0.6, 0.2, 0.9, -24], [1.6, 0.75, 1.4, 0.18, 0.8, 30]] {
        o.crystal([c[0], c[1], c[2]], c[3], c[4], "crystal", #{ rot: [c[5], 0, -c[5]] });
    }
    o.finish(#{ ao: 0.75, ao_distance: 1.6, sharp_angle: 30 })
}
