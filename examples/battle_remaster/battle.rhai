// Fire against ice: a duel of the two warriors as an anime game cinematic.
// Film:  geomeshy film examples/battle_remaster/battle.rhai -o out/battle.mp4
// Still: geomeshy film examples/battle_remaster/battle.rhai -o out/still --at 7.0
// GLB:   geomeshy skin examples/battle_remaster/battle.rhai -o out/ice.glb --smooth --actor 1   (2: fire)
// Three actors: ice at -Z, fire at +Z, and the world with everything of magic that belongs to no body.
// The camera stays on +X, as the original screen; each fighter looks along +Z of his own root.
import "caped" as ice;
import "blonde" as fire;
import "arena" as arena;
const TITLE = "Fire against ice";
const STYLE = "anime";
const GLOW = #{
    ice:    #{ color: 0xffffff, painted: true },
    frost:  #{ color: 0x9af4ff, glow: 1.0 },
    cold:   #{ color: 0x4fc8f4, glow: 1.0 },
    chill:  #{ color: 0xe8fdff, glow: 1.0 },
    heat:   #{ color: 0xff7a1e, glow: 1.0 },
    core:   #{ color: 0xfff0b0, glow: 1.0 },
    flame:  #{ color: 0xff8a2a, glow: 1.0 },
    ring:   #{ color: 0xfff0c0, glow: 1.0 },
};
export const MATERIALS = ice::MATERIALS + fire::MATERIALS + arena::MATERIALS + GLOW;
fn V(p) { vec3(p) }

// ---------- Things of magic. Each is built small for the rest state and full as a shape ----------
// k scales a whole part about its own origin, so it can grow.
fn grown(name, k, make) { let o = object(name); let q = object("part"); make.call(q); o.add(q, #{ scale: k }); o }
// One crystal: uneven sides, a shoulder at its own height for each edge, the point off the middle. Deep blue at the foot, white at the point,
// each face in its own tone, and light along the edges.
fn prism(o, at, dir, w, h, seed) {
    let r = rng(seed); let n = 5 + seed % 2; let v = []; let f = []; let c = []; let ev = []; let ef = []; let z = normalize(dir); let x = normalize(cross(z, vec3(0.31, 0.1, 0.94))); let y = cross(z, x); let P = |a, q, t| V(at) + (x * cos(a) + y * sin(a)) * (w * q) + z * (h * t);
    let foot = []; let ring = []; for k in 0..n { let a = 6.2832 * (k + r.range(-0.24, 0.24)) / n; let q = r.range(0.80, 1.12); foot.push(P.call(a, q * 0.72, -0.10)); ring.push(P.call(a + 0.10, q, r.range(0.56, 0.80))); } let tip = P.call(r.range(0, 6.28), 0.22, 1.0);
    for k in 0..n { let j = (k + 1) % n; let tone = [0.62, 1.18, 0.80, 1.38, 0.70, 1.05][(k + seed) % 6]; let i = v.len(); v.push(foot[k]); v.push(foot[j]); v.push(ring[j]); v.push(ring[k]); f.push([i, i + 1, i + 2, i + 3]); let low = shade([0.02, 0.13, 0.52], tone); let mid = shade([0.10, 0.52, 0.92], tone); c.push(low); c.push(low); c.push(mid); c.push(mid);
        v.push(ring[k]); v.push(ring[j]); v.push(tip); f.push([i + 4, i + 5, i + 6]); let up = shade([0.26, 0.72, 0.98], 0.75 + 0.35 * tone); c.push(up); c.push(up); c.push([0.80, 0.98, 1.0]);
        // A line of light on each edge.
        for q in [[foot[k], ring[k], 0.25, 1.0], [ring[k], tip, 1.0, 0.4]] { let along = normalize(q[1] - q[0]); let out = normalize((q[0] + q[1]) * 0.5 - (V(at) + z * dot((q[0] + q[1]) * 0.5 - V(at), z))); let s = normalize(cross(along, out)) * (w * 0.045); let m = ev.len(); let e = out * (w * 0.02); ev.push(q[0] + e - s * q[2]); ev.push(q[0] + e + s * q[2]); ev.push(q[1] + e + s * q[3]); ev.push(q[1] + e - s * q[3]); ef.push([m, m + 1, m + 2, m + 3]); } }
    o.raw(v, f, "ice", #{ colors: c }); o.raw(ev, ef, "frost", #{});
}
fn ice_wall(name, seed, side, k) {
    grown(name, k, |o| { let r = rng(seed);
        for n in 0..46 { let u = r.range(-1.0, 1.0); let row = n % 3; let x = u * 1.25; let z = side * (0.34 * row + r.range(-0.12, 0.12));
            let h = (0.75 + 0.75 * row) * r.range(0.65, 1.15) * (1.0 - 0.38 * u * u); let d = normalize(vec3(u * 0.55 + r.range(-0.18, 0.18), 1.0, side * (0.25 + 0.30 * row + r.range(-0.15, 0.2))));
            let w = h * r.range(0.105, 0.15); let turn = facing(d, [r.range(-1, 1), 0.1, 1]); let tone = r.range(0.0, 1.0);
            let body = mix([0.16, 0.72, 0.86], [0.55, 0.95, 1.0], tone);
            prism(o, [x, 0, z], d, w, h, seed * 100 + n); }
        for n in 0..34 { let a = r.range(0, 6.28); let d = r.range(0.7, 1.7); let h = r.range(0.10, 0.34); let out = vec3(cos(a) * d, 0, side * abs(sin(a)) * d * 0.8 - side * 0.2);
            o.lathe([[h * 0.16, -0.05], [h * 0.2, h * 0.3], [0, h]], "ice", #{ segs: 5, at: out, rot: facing(normalize(vec3(cos(a) * 0.5, 1, side * 0.5)), [0, 0, 1]), flat: true, color: [0.62, 0.95, 1.0] }); } })
}
fn shard(name, seed) { let o = object(name); let r = rng(seed); let s = r.range(0.07, 0.20); let d = normalize(vec3(r.range(-1, 1), r.range(-1, 1), r.range(-1, 1))); prism(o, d * (-s), d, s * r.range(0.35, 0.6), s * 2.0, seed); o }
fn SHARDS() { 60 }
fn egg(o, at, w, h) { o.lathe([[0, 0], [w * 0.7, h * 0.08], [w, h * 0.30], [w * 0.55, h * 0.70], [0, h]], "flame", #{ segs: 12, at: at }); }
fn landed(k) { let o = object("landed_" + k); for i in 0..3 { egg(o, [0.42 * (i - 1), 0, 0.16 * sin(i * 3.0 + k)], 0.18, if i == 1 { 0.80 } else { 0.5 }); } o }
fn wave_ring(k) { let o = object("shock"); let rows = [[1.0, 0.0], [0.992, 0.12], [0.980, 0.03], [0.972, 0.0]].map(|q| linspace(0, 360, 61).map(|a| vec3(sin(radians(a)) * q[0] * k, q[1] * (0.25 + 0.75 * k / 6.0) * (1.0 + 0.35 * sin(radians(a * 13.0))), cos(radians(a)) * q[0] * k))); o.grid(rows, "ring", #{ along: [0, 1, 0] }); o }
fn ball(name, k, mat, spikes) { grown(name, k, |o| { o.lathe(linspace(-90, 90, 17).map(|e| [cos(radians(e)), sin(radians(e))]), mat, #{ segs: 28 });
    for n in 0..spikes { let y = 1.0 - 2.0 * (n + 0.5) / spikes; let q = (1.0 - y * y) ** 0.5; let a = 2.39996 * n; let d = vec3(q * cos(a), y, q * sin(a)); o.lathe([[0.16, 0], [0, 0.45 + 0.5 * abs(sin(n * 2.7))]], mat, #{ segs: 5, at: d * 0.93, rot: facing(d, [0.1, 0.2, 1]) }); } }) }
// Star of a blow: a small white heart and long thin rays of uneven length.
fn star(name, k) { grown(name, k, |o| { o.lathe(linspace(-90, 90, 13).map(|e| [0.20 * cos(radians(e)), 0.20 * sin(radians(e))]), "core", #{ segs: 18 });
    for n in 0..30 { let y = 1.0 - 2.0 * (n + 0.5) / 30.0; let q = (1.0 - y * y) ** 0.5; let a = 2.39996 * n; let d = vec3(q * cos(a), y, q * sin(a)); o.lathe([[0.050, 0], [0.022, 0.4], [0, 0.45 + 1.25 * abs(sin(n * 2.7)) ** 3.0]], "core", #{ segs: 4, at: d * 0.14, rot: facing(d, [0.1, 0.2, 1]) }); } }) }
fn boom() { let o = object("boom"); let r = rng(8); for k in 0..7 { let a = 0.9 * k; let d = if k == 0 { 0.0 } else { r.range(1.2, 1.9) }; egg(o, [cos(a) * d, 0, sin(a) * d], if k == 0 { 1.35 } else { 0.80 }, if k == 0 { 4.4 } else { r.range(1.8, 3.0) }); } o }


fn LEN() { 7.0 }
// Beam along +Z. wide and long are separate shapes: it shoots out thin and then swells.
fn beam(name, wide, long, inner, outer) {
    let o = object(name); let rows = [];
    for i in 0..=50 { let t = i / 50.0; let swell = 0.22 * wide * smoothstep(0.0, 0.05, t) ** 0.5 * (1.0 + 0.10 * sin(t * 44.0)); rows.push(linspace(0, 345, 24).map(|a| vec3(sin(radians(a)) * swell, cos(radians(a)) * swell, long * t))); } o.rings(rows, inner);
    for s in 0..3 { let path = linspace(0, 1, 91).map(|t| { let a = 6.283 * (s / 3.0 + t * 1.7); let r = (0.23 + 0.05 * sin(t * 30.0 + s)) * wide; vec3(sin(a) * r, cos(a) * r, long * (0.01 + 0.98 * t)) }); o.tube(path, 0.050 * wide, outer, #{ segs: 8 }); }
    o
}
// Trail of the blade in the air: a crescent in the plane of the cut.
fn arc() { let o = object("arc"); let rows = linspace(-1, 1, 41).map(|q| { let e = radians(105.0 * q); let w = 0.26 * (1.0 - q * q) * (0.45 + 0.55 * smoothstep(-1.0, 0.5, q)); let d = vec3(sin(e), 0, cos(e)); [0, 1, 2, 3, 4, 5].map(|k| { let a = 6.283 * k / 6.0; d * (1.35 - w * (0.5 - 0.5 * cos(a))) + vec3(0, 0.018 * sin(a), 0) }) }); o.rings(rows, "chill"); o }
// Small cluster for the row of spikes that runs over the ground.
fn spike(name, seed) { let o = object(name); let r = rng(seed);
    for n in 0..9 { let a = n * 0.7; let d = if n == 0 { 0.0 } else { r.range(0.12, 0.34) }; let h = if n == 0 { 1.25 } else { r.range(0.45, 0.95) }; let w = h * r.range(0.11, 0.15); 
        prism(o, [cos(a) * d, 0, sin(a) * d], vec3(cos(a) * d * 1.3, 1.0, sin(a) * d * 0.8 + 0.42), w * 1.1, h, seed * 20 + n); } o }

// ---------- What each fighter carries ----------
// k: 0.02 hidden inside the fist, 1 full.
fn blade(at, k) { let o = object("blade"); let q = object("part"); q.rings([[0.0, 0.020, 0.020], [0.10, 0.030, 0.022], [0.16, 0.075, 0.030], [0.24, 0.050, 0.024], [0.55, 0.066, 0.022], [0.90, 0.052, 0.017], [1.22, 0.001, 0.001]].map(|r| [[0, 1], [1, 0], [0, -1], [-1, 0]].map(|e| vec3(e[0] * r[2], e[1] * r[1], r[0]))), "ice", #{ flat: true, color: [0.50, 0.92, 1.0] });
    q.tube([[0, 0, 0.2], [0, 0, 0.7], [0, 0, 1.15]], [0.030, 0.026, 0.002], "frost", #{ segs: 6 }); for n in 0..6 { let z = 0.22 + 0.15 * n; let s = if n % 2 == 0 { 1 } else { -1 }; q.crystal([0, s * 0.045, z], 0.022, 0.13 - 0.012 * n, "ice", #{ sides: 5, rot: facing(normalize(vec3(0, s, 0.9)), [1, 0, 0]), color: [0.75, 0.98, 1.0] }); }
    o.add(q, #{ at: at, scale: k }); o }
fn orb(at, k) { let o = object("orb"); let q = ball("part", 0.15, "frost", 26); o.add(q, #{ at: at, scale: k }); o }
fn torch(name, at, k) { let o = object(name); let q = object("part"); egg(q, [0, -0.10, 0], 0.13, 0.46); o.add(q, #{ at: at, scale: k }); o }
fn aura(h, k) { let o = object("aura"); for q in [["spine_03", 0.0, 0.0, 0.26, 0.95], ["pelvis", 0.10, -0.12, 0.20, 0.80], ["pelvis", -0.12, -0.12, 0.20, 0.75], ["neck_01", 0.0, -0.12, 0.17, 0.70]] { let p = h.joint(q[0]) + vec3(q[1], -0.10, q[2] - 0.10); let g = object("part"); egg(g, [0, 0, 0], q[3], q[4]); o.add(g, #{ at: p, scale: k }); } o }

fn SPIKES() { 8 }
fn TRAIL() { 11 }
fn cast_list() {
    let list = [ice_wall("wall", 3, 1, 0.02), beam("ray_fire", 0.03, 0.2, "core", "heat"), beam("ray_ice", 0.03, 0.2, "chill", "cold"), wave_ring(0.1), star("flash", 0.05), ball("knot", 0.05, "chill", 30), ball("comet", 0.17, "frost", 18), arc(), boom()];
    for k in 0..SHARDS() { list.push(shard("shard_" + k, 100 + k)); } for k in 0..SPIKES() { list.push(spike("spike_" + k, 60 + k)); } for k in 0..TRAIL() { let o = object("trail_" + k); egg(o, [0.10 * sin(k * 2.1), 0, 0], 0.20, 0.55 + 0.25 * abs(sin(k * 1.7))); list.push(o); }
    for k in 0..4 { list.push(landed(k)); } list
}
fn NAMES() { let list = ["wall", "ray_fire", "ray_ice", "shock", "flash", "knot", "comet", "arc", "boom"]; for k in 0..SHARDS() { list.push("shard_" + k); } for k in 0..SPIKES() { list.push("spike_" + k); } for k in 0..TRAIL() { list.push("trail_" + k); } for k in 0..4 { list.push("landed_" + k); } list }
fn build() { ice::person().objects + arena::place() }
// Both warriors on their skeletons, with what they carry: ice, then fire.
fn fighters() {
    let a = ice::person(); let b = fire::person(); let grip = |h, s| h.joint("hand_" + s) + normalize(h.joint("hand_" + s) - h.joint("lowerarm_" + s)) * 0.10;
    let at = grip.call(a.human, "r"); let l = grip.call(b.human, "l"); let r = grip.call(b.human, "r");
    let cold = a.human.puppet(a.objects + [blade(at, 0.02), orb(at, 0.02)], #{ materials: global::MATERIALS, hold: #{ head: "head", blade: "hand_r", orb: "hand_r" }, on: ice::ice_on(), loose: ice::ice_chains(a), shapes: a.faces + #{ blade: [blade(at, 1.0)], orb: [orb(at, 1.0)] } });
    let hot = b.human.puppet(b.objects + [torch("torch_l", l, 0.02), torch("torch_r", r, 0.02), aura(b.human, 0.02)], #{ materials: global::MATERIALS, hold: #{ head: "head", torch_l: "hand_l", torch_r: "hand_r", aura: "spine_02" }, on: fire::fire_on(), loose: fire::fire_chains(b), shapes: b.faces + #{ torch: [torch("torch_l", l, 1.0), torch("torch_r", r, 1.0)], aura: [aura(b.human, 1.0)] } });
    [cold, hot]
}
// The place and all the magic, as a third actor.
fn scenery() {
    let still = #{}; for n in arena::PLACES() { still[n] = "root"; } let free = #{}; for n in NAMES() { free[n] = [0, 0, 0]; }
    let world = human(#{ height: 1.7 }).puppet(arena::place() + cast_list(), #{ materials: global::MATERIALS, hold: still, free: free, shapes: #{ wall: [ice_wall("wall", 3, 1, 1.0)], fire_wide: [beam("ray_fire", 1.0, 0.2, "core", "heat")], fire_long: [beam("ray_fire", 0.03, LEN(), "core", "heat")], ice_wide: [beam("ray_ice", 1.0, 0.2, "chill", "cold")], ice_long: [beam("ray_ice", 0.03, LEN(), "chill", "cold")], shock: [wave_ring(6.0)], flash: [star("flash", 3.0)], knot: [ball("knot", 1.0, "chill", 30)] } });
    world
}
fn build_skin() { fighters() + [scenery()] }

// ---------- Acting ----------
fn HIDE() { vec3(0, -9, 0) }
fn sm(a, b, t) { smoothstep(a, b, t) }
fn pop(t) { if t <= 0.0 { 0.0 } else { 1.0 - exp(-10.0 * t) * cos(13.0 * t) } }
fn blink(t, at) { smoothstep(at, at + 0.08, t) * smoothstep(at + 0.26, at + 0.10, t) }
fn RUN(which) { switch which {
    "run_a" => #{ thigh_l: [0.03, -0.70, 0.75], calf_l: [0, -0.95, -0.30], thigh_r: [-0.03, -0.85, -0.50], calf_r: [0, -0.25, -0.95], upperarm_l: [0.25, -0.70, -0.65], lowerarm_l: [0.05, -0.75, 0.65], upperarm_r: [-0.25, -0.70, 0.65], lowerarm_r: [0.10, 0.35, 0.95] },
    "run_b" => #{ thigh_r: [-0.03, -0.70, 0.75], calf_r: [0, -0.95, -0.30], thigh_l: [0.03, -0.85, -0.50], calf_l: [0, -0.25, -0.95], upperarm_r: [-0.25, -0.70, -0.65], lowerarm_r: [-0.05, -0.75, 0.65], upperarm_l: [0.25, -0.70, 0.65], lowerarm_l: [-0.10, 0.35, 0.95] } } }
// Arms: upper, fore, fingers, palm, curl for his left, then for his right.
fn ARM(which) { switch which {
    "rest"  => [[0.42, -0.86, 0.10], [0.30, -0.72, 0.55], [0.15, -0.55, 0.80], [-0.9, -0.2, -0.2], 0.95, [-0.50, -0.80, -0.20], [-0.30, -0.70, 0.55], [-0.15, -0.55, 0.80], [0.9, -0.2, -0.2], 0.95],
    "cross" => [[0.30, -0.62, 0.70], [-0.62, 0.55, 0.50], [-0.60, 0.75, 0.20], [-0.2, 0.0, -1.0], 1.0, [-0.30, -0.62, 0.70], [0.62, 0.45, 0.60], [0.60, 0.75, 0.20], [0.2, 0.0, -1.0], 1.0],
    "burst" => [[0.62, -0.72, -0.30], [0.42, -0.62, 0.60], [0.30, -0.45, 0.80], [-0.7, -0.5, 0.2], 1.0, [-0.62, -0.72, -0.30], [-0.42, -0.62, 0.60], [-0.30, -0.45, 0.80], [0.7, -0.5, 0.2], 1.0],
    "charge" => [[0.10, -0.75, -0.20], [-0.42, -0.35, -0.35], [-0.55, -0.1, 0.1], [-0.2, -1, -0.2], 0.35, [-0.50, -0.55, -0.70], [0.10, -0.55, 0.45], [0.30, 0.1, 0.6], [0.1, 1, 0.1], 0.35],
    "push"  => [[0.10, -0.12, 1.0], [-0.14, 0.02, 1.0], [0.05, 0.92, 0.40], [0, -0.3, 1.0], 0.12, [-0.10, -0.12, 1.0], [0.14, 0.02, 1.0], [-0.05, 0.92, 0.40], [0, -0.3, 1.0], 0.12],
    "high"  => [[0.42, 0.90, 0.10], [0.05, 1.0, 0.05], [0.15, 0.85, -0.3], [-0.2, 1, 0.2], 0.12, [-0.42, 0.90, 0.10], [-0.05, 1.0, 0.05], [-0.15, 0.85, -0.3], [0.2, 1, 0.2], 0.12],
    "jab"   => [[0.30, -0.70, 0.45], [-0.25, 0.55, 0.80], [-0.2, 0.6, 0.75], [-0.9, 0.0, 0.2], 1.0, [-0.12, -0.02, 1.0], [0.06, 0.04, 1.0], [0.05, 0.02, 1.0], [0, -1, 0], 1.0],
    "cut"   => [[0.05, -0.05, 1.0], [-0.12, 0.05, 1.0], [-0.05, 0.02, 1.0], [0, -1, 0], 1.0, [-0.30, -0.70, 0.40], [0.25, 0.50, 0.80], [0.2, 0.6, 0.75], [0.9, 0.0, 0.2], 1.0],
    "lift"  => [[0.35, -0.60, 0.60], [-0.10, 0.20, 0.95], [0, 0.3, 1.0], [-1, 0, 0], 1.0, [-0.62, 0.62, -0.42], [-0.10, 0.92, -0.38], [0.05, 0.9, -0.4], [0.9, 0.1, 0.3], 1.0],
    "swing" => [[0.55, -0.60, -0.35], [0.30, -0.50, 0.60], [0.1, -0.4, 0.9], [-1, 0, 0], 1.0, [0.45, -0.25, 0.85], [0.80, -0.20, 0.50], [0.85, -0.15, 0.5], [0.1, -1, 0.1], 1.0],
    "slam"  => [[0.62, -0.35, -0.55], [0.55, -0.55, 0.10], [0.4, -0.8, 0.2], [-0.8, -0.5, 0.2], 1.0, [-0.10, -0.70, 0.70], [0.02, -0.98, 0.20], [0, -1, 0.1], [0, 0.1, -1], 1.0],
    "wind"  => [[0.30, -0.55, 0.75], [-0.20, 0.45, 0.85], [-0.2, 0.6, 0.75], [-0.9, 0, 0.2], 1.0, [-0.45, -0.45, -0.80], [-0.10, -0.40, 0.75], [0, -0.1, 1.0], [0.9, 0, 0.1], 1.0],
    _       => [[0.55, -0.60, 0.30], [0.35, -0.20, 0.90], [0.2, 0.0, 1.0], [-0.3, -1.0, 0.0], 0.2, [-0.45, 0.10, 0.90], [-0.05, -0.05, 1.0], [0.0, 0.05, 1.0], [0.2, -1.0, 0.0], 0.1] } }
fn arms(m, a, b, t) { let p = if type_of(a) == "array" { a } else { ARM(a) }; let q = if type_of(b) == "array" { b } else { ARM(b) }; let at = |k| lerp(V(p[k]), V(q[k]), t);
    m.aim.upperarm_l = at.call(0); m.aim.lowerarm_l = at.call(1); m.hand_l = #{ fingers: at.call(2), palm: at.call(3), curl: lerp(p[4], q[4], t) };
    m.aim.upperarm_r = at.call(5); m.aim.lowerarm_r = at.call(6); m.hand_r = #{ fingers: at.call(7), palm: at.call(8), curl: lerp(p[9], q[9], t) }; m }
// Fighting stance: feet apart along the fight, chest a little toward the camera. low bends the knees.
fn stance(m, t, low, open) {
    let b = sin(t * 2.6); m.move.pelvis = vec3(0, -0.075 - 0.17 * low - 0.006 * b, 0.02);
    m.foot_l = #{ at: [-0.04, 0, 0.27 + 0.10 * low], yaw: 10 }; m.foot_r = #{ at: [0.02, 0, -0.25 - 0.10 * low], yaw: -42 };
    m.turn += #{ pelvis: [6 * low, open * 0.6, 0], spine_01: [4 * low, open * 0.2, 0], spine_02: [3 + 4 * low + b, open * 0.2, 0], spine_03: [1.2 * b, 0, 0], neck_01: [-3 * low, -open * 0.45, 0], head: [-4 * low - 0.5 * b, -open * 0.45, 0] }; m
}
fn plus(m, bone, d) { m.turn[bone] = V(m.turn[bone]) + V(d); m }
fn fly(m, name, seed, from, speed, t) {
    if t <= 0.0 { return m; } let r = rng(seed); let v = V(speed) * r.range(0.4, 1.3) + vec3(r.range(-2.6, 2.6), r.range(1.8, 6.5), r.range(-2.6, 2.6)); let p = V(from) + vec3(r.range(-0.9, 0.9), r.range(-0.7, 1.2), r.range(-0.5, 0.5)) + v * t - vec3(0, 6.5 * t * t, 0);
    let rest = 0.05; if p.y < rest { p.y = rest; }
    let spin = fmin(t, 1.1); m.move[name] = p; m.turn[name] = vec3(r.range(-500, 500), r.range(-300, 300), r.range(-400, 400)) * spin; m }
// One moment of a fighter: where his root stands and which way he looks.
fn actor(t, z, yaw) { #{ turn: #{ root: [0, yaw, 0] }, aim: #{}, move: #{ root: [0, 0, z] }, face: #{ blink: 0.0, shout: 0.0 }, wind: vec3(0.6, 0.6, -2.6 + 1.2 * sin(t * 1.9)) } }
fn cold(t, z) { actor(t, z, 0) }
fn hot(t, z) { let m = actor(t, z, 180); m.wind.z = -m.wind.z; m }
fn world(t) { let m = #{ move: #{}, turn: #{}, face: #{} }; for n in NAMES() { m.move[n] = HIDE(); } m }
// List of [second, pose]: arms rush from one to the next with a fast attack and a soft end.
fn act(m, t, keys) { let i = 0; while i < keys.len() - 1 && t >= keys[i + 1][0] { i += 1; } if i == 0 { return arms(m, keys[0][1], keys[0][1], 0.0); } let u = clamp((t - keys[i][0]) / (if keys[i].len() > 2 { keys[i][2] } else { 0.12 }), 0.0, 1.0); arms(m, keys[i - 1][1], keys[i][1], 1.0 - (1.0 - u) ** 2.2) }
fn run(m, t, pace) { let w = 0.5 + 0.5 * sin(t * pace); let a = RUN("run_a"); let b = RUN("run_b"); for k in a.keys() { m.aim[k] = lerp(V(b[k]), V(a[k]), w); } m.remove("foot_l"); m.remove("foot_r");
    m.move.pelvis = vec3(0, -0.06 + 0.05 * abs(cos(t * pace)), 0); m.turn.pelvis = [14, 12.0 * (w - 0.5), 0]; m.turn.spine_01 = [8, 0, 0]; m.turn.spine_02 = [6, -18.0 * (w - 0.5), 0]; m.turn.neck_01 = [-10, 0, 0]; m.turn.head = [-14, 0, 0];
    let fist = |s| #{ fingers: [0, 0.2, 1], palm: [-s, 0, 0], curl: 1.0 }; m.hand_l = fist.call(1); m.hand_r = fist.call(-1); m }
fn burst(m, n, seed, at, speed, u, first) { for i in 0..n { m = fly(m, "shard_" + ((first + i) % SHARDS()), seed + i, at, speed, u); } m }
fn hit(m, at, u, size) { if u > 0.0 && u < 0.17 { m.move.flash = at; m.turn.flash = [u * 200.0, 40, 0]; m.face.flash = size / 3.0 * 0.5 * sm(-0.02, 0.05, u) * sm(0.17, 0.06, u); } m }
fn wave(m, at, u, size, long) { let s = u / long; if s > 0.0 && s < 1.0 { m.move.shock = V(at) + vec3(0, 0.05 - 0.10 * s, 0); m.face.shock = s ** 0.6 * size; } m }

// Where the runner is during the dash, and when he passes a place.
fn DASH(t) { 3.0 - 4.7 * sm(0.75, 1.75, t) }
fn passed(z, t) { if DASH(t) > z { return -1.0; } let a = 0.75; let b = 1.75; for i in 0..14 { let c = (a + b) / 2.0; if DASH(c) > z { a = c; } else { b = c; } } t - a }
// Where the two rays meet.
fn MEET(t) { let k = sm(1.7, 2.1, t); k * (-0.75 * sm(1.9, 2.6, t) * sm(3.2, 2.7, t) + 0.75 * sm(2.9, 3.5, t) * sm(4.1, 3.7, t)) + 0.05 * sin(t * 23.0) }

fn build_animations(actors) { let snow = actors[0]; let ember = actors[1]; let place = actors[2]; [
    [
        snow.perform("stare", 5.0, 24, |t| { let m = stance(cold(t, -2.7), t, 0.12 + 0.18 * sm(2.6, 3.2, t), 34); m = act(m, t, [[0.0, "rest"], [2.6, "charge", 0.6]]); m.face.orb = sm(2.9, 3.8, t) * (1.0 + 0.08 * sin(t * 40.0)); m.face.blink = fmax(blink(t, 0.9), blink(t, 3.1)); m }),
        // Fist into the ground; then arms crossed against the charge.
        snow.perform("dash", 3.6, 24, |t| { let down = sm(0.55, 0.72, t) * sm(1.35, 1.10, t); let push = sm(1.70, 2.30, t); let m = stance(cold(t, -2.7 - 1.7 * push), t, 0.25 + 1.55 * down + 0.4 * sm(1.4, 1.6, t), 30); m = act(m, t, [[0.0, "rest"], [0.10, "lift", 0.35], [0.55, "slam", 0.14], [1.15, "cross", 0.25], [2.7, "rest", 0.5]]);
            m = plus(m, "spine_01", vec3(20, 0, 0) * down); m = plus(m, "spine_02", vec3(10, 0, 0) * down); m = plus(m, "head", vec3(-26, 0, 0) * down); m = plus(m, "spine_02", vec3(-12, 0, 0) * (sm(1.68, 1.76, t) * sm(2.6, 2.0, t))); m.face.shout = sm(0.5, 0.6, t) * sm(1.2, 1.0, t); m.wind += vec3(0, 2, -14) * (sm(1.68, 1.75, t) * sm(2.7, 1.9, t)); m }),
        // Block, block, kick; then the blade.
        snow.perform("melee", 4.6, 24, |t| { let back = 0.35 * sm(0.24, 0.40, t) + 0.35 * sm(0.70, 0.86, t); let z = -0.62 - back + 0.5 * sm(1.15, 1.35, t) + 1.55 * sm(2.55, 2.85, t) - 2.6 * sm(3.02, 3.7, t); let kick = sm(1.15, 1.32, t) * sm(1.70, 1.45, t);
            let m = stance(cold(t, z), t, 0.35 + 0.35 * sm(2.2, 2.5, t), lerp(28, 6, sm(2.8, 2.95, t))); m = act(m, t, [[0.0, "wind"], [0.16, "cross", 0.12], [0.55, "wind", 0.12], [0.66, "cross", 0.12], [1.10, "rest", 0.2], [1.75, "lift", 0.40], [2.80, "swing", 0.16], [3.45, "rest", 0.5]]);
            if kick > 0.0 { m.foot_r = (); m.remove("foot_r"); m.aim.thigh_r = lerp(vec3(-0.1, -1, 0.05), vec3(-0.12, 0.10, 1.0), kick); m.aim.calf_r = lerp(vec3(-0.05, -1, -0.3), vec3(-0.05, 0.18, 1.0), kick); m = plus(m, "spine_01", vec3(-20, 0, 0) * kick); }
            m.face.blade = pop((t - 1.95) * 0.8) * sm(4.5, 4.2, t); m = plus(m, "spine_02", vec3(0, 24, 0) * (sm(1.9, 2.3, t) * sm(2.92, 2.80, t) * -1.0)); m = plus(m, "spine_02", vec3(10, 20, 0) * (sm(2.80, 2.95, t) * sm(3.6, 3.2, t))); m.face.shout = fmax(kick, sm(2.7, 2.8, t) * sm(3.3, 3.1, t)); m }),
        snow.perform("clash", 6.2, 24, |t| { let rush = sm(1.50, 1.62, t); let off = sm(4.45, 4.60, t); let shake = rush * (1.0 - off); let m = stance(cold(t, -2.9 - 1.5 * sm(4.45, 5.3, t) - 0.25 * shake * sm(2.0, 2.6, t) * sm(3.2, 2.7, t)), t, 0.55 + 0.35 * sm(0, 1.0, t), lerp(50, 8, rush)); m = act(m, t, [[0.0, "rest"], [0.05, "charge", 0.5], [1.50, "push", 0.12], [4.48, "cross", 0.15]]);
            m = plus(m, "spine_02", vec3(9, 0, 0) * shake); m.move.pelvis += vec3(0.006 * sin(t * 97.0), 0.004 * sin(t * 83.0), -0.05 + 0.15 * rush); m.face.orb = sm(0.4, 1.4, t) * (1.0 - rush) * 1.3; m.face.shout = shake; m.wind += vec3(0, 1, -12) * shake + vec3(0, 3, -18) * (sm(4.45, 4.5, t) * sm(5.4, 4.6, t)); m = plus(m, "spine_02", vec3(-16, 0, 0) * (off * sm(5.6, 5.0, t))); m }),
        snow.perform("after", 6.0, 24, |t| { let up = sm(1.2, 2.6, t); let m = stance(cold(t, -3.1), t, lerp(1.35, 0.08, up), lerp(20, 40, up)); m = act(m, t, [[0.0, "slam"], [1.3, "rest", 0.9]]); m = plus(m, "spine_01", vec3(20, 0, 0) * (1.0 - up)); m = plus(m, "head", vec3(10, 0, 0) * (1.0 - up)); m.face.blink = fmax(blink(t, 1.5), blink(t, 3.6)); m }),
    ], [
        ember.perform("stare", 5.0, 24, |t| { let m = stance(hot(t, 2.7), t + 1.3, 0.12 + 0.12 * sm(1.6, 2.2, t), -34); m = act(m, t, [[0.0, "rest"], [1.6, "burst", 0.35]]); m.face.torch = pop((t - 1.8) * 0.7); m.face.shout = sm(1.7, 1.9, t) * sm(3.0, 2.6, t); m.face.blink = fmax(blink(t, 1.1), blink(t, 3.6)); m.wind += vec3(0, 14, 0) * (sm(1.75, 1.9, t) * sm(3.2, 2.2, t)); m }),
        ember.perform("dash", 3.6, 24, |t| { let rush = sm(0.62, 0.78, t); let end = sm(1.55, 1.68, t); let m = hot(t, DASH(t)); if rush > 0.5 && end < 0.5 { m = run(m, t, 17.0); m.move.pelvis += vec3(0, 0.0, 0); } else { m = stance(m, t, lerp(0.9 * sm(0.1, 0.5, t), 0.55, end), -20); m = act(m, t, [[0.0, "burst"], [0.2, "wind", 0.3], [1.55, "wind"], [1.62, "jab", 0.10], [2.6, "rest", 0.5]]); m = plus(m, "spine_01", vec3(12, 0, 0)); }
            m.face.torch = 1.0; m.face.aura = sm(0.55, 0.85, t) * sm(2.6, 2.1, t); m.face.shout = rush * sm(2.3, 2.0, t); m }),
        ember.perform("melee", 4.6, 24, |t| { let z = 0.62 - 0.30 * sm(0.0, 0.2, t) - 0.38 * sm(0.5, 0.66, t) + 1.35 * sm(1.32, 1.75, t) + 0.0 * t + 1.55 * sm(3.0, 3.7, t); let hurt = sm(1.32, 1.42, t) * sm(2.1, 1.7, t); let m = stance(hot(t, z), t, 0.35 + 0.3 * hurt + 0.4 * sm(2.6, 2.8, t) * sm(3.6, 3.2, t), -14);
            m = act(m, t, [[0.0, "wind"], [0.14, "jab", 0.10], [0.42, "wind", 0.16], [0.62, "cut", 0.10], [1.05, "rest", 0.2], [1.30, "cross", 0.10], [2.0, "rest", 0.4], [2.62, "cross", 0.16], [3.5, "burst", 0.4]]);
            let twist = sm(0.14, 0.24, t) * sm(0.55, 0.42, t) - sm(0.62, 0.72, t) * sm(1.1, 0.9, t); m = plus(m, "spine_02", vec3(4, 24, 0) * twist); m = plus(m, "spine_02", vec3(-14, 0, 0) * hurt); m.face.torch = 0.8; m.face.shout = fmax(sm(0.1, 0.2, t) * sm(1.0, 0.8, t), sm(2.9, 3.0, t) * sm(3.8, 3.4, t)); m }),
        ember.perform("clash", 6.2, 24, |t| { let rush = sm(1.50, 1.62, t); let off = sm(4.45, 4.60, t); let shake = rush * (1.0 - off); let m = stance(hot(t, 2.9 + 1.5 * sm(4.45, 5.3, t) + 0.25 * shake * sm(2.9, 3.5, t) * sm(4.1, 3.7, t)), t, 0.55 + 0.35 * sm(0, 1.0, t), lerp(-50, -8, rush)); m = act(m, t, [[0.0, "rest"], [0.05, "charge", 0.5], [1.50, "push", 0.12], [4.48, "cross", 0.15]]);
            m = plus(m, "spine_02", vec3(9, 0, 0) * shake); m.move.pelvis += vec3(0.006 * sin(t * 91.0), 0.004 * sin(t * 79.0), -0.05 + 0.15 * rush); m.face.torch = (0.6 + 0.6 * sm(0.4, 1.4, t)) * (1.0 - off); m.face.aura = 0.55 * sm(0.8, 1.6, t) * (1.0 - off); m.face.shout = shake; m.wind += vec3(0, 4, 18) * shake + vec3(0, 12, 30) * (sm(4.45, 4.5, t) * sm(5.4, 4.6, t)); m = plus(m, "spine_02", vec3(-16, 0, 0) * (off * sm(5.6, 5.0, t))); m }),
        ember.perform("after", 6.0, 24, |t| { let up = sm(1.5, 2.9, t); let m = stance(hot(t, 3.1), t + 0.8, lerp(1.35, 0.08, up), lerp(-20, -40, up)); m = act(m, t, [[0.0, "slam"], [1.6, "rest", 0.9]]); m = plus(m, "spine_01", vec3(20, 0, 0) * (1.0 - up)); m = plus(m, "head", vec3(10, 0, 0) * (1.0 - up)); m.face.torch = 0.7 * sm(3.0, 3.4, t); m.face.blink = fmax(blink(t, 1.9), blink(t, 4.1)); m }),
    ], [
        place.perform("stare", 5.0, 24, |t| { let m = world(t); m = wave(m, [0, 0, 2.7], t - 1.8, 0.45, 0.6); m }),
        // A row of spikes runs at him, he burns through all of them.
        place.perform("dash", 3.6, 24, |t| { let m = world(t); m = wave(m, [0, 0, -2.2], t - 0.68, 0.35, 0.5);
            for k in 0..SPIKES() { let z = -1.75 + 0.42 * k; let g = pop((t - 0.70 - 0.055 * k) * 1.3); let gone = passed(z + 0.35, t); if g > 0.0 && gone < 0.0 { m.move["spike_" + k] = vec3(0.12 * sin(k * 2.3), -1.3 * (1.0 - g), z); m.turn["spike_" + k] = [0, k * 47 % 50 - 25, 0]; } if gone > 0.0 { m = burst(m, 7, 300 + 10 * k, vec3(0, 0.6, z), vec3(0, 0.5, -2.0), gone, k * 7); } }
            for k in 0..TRAIL() { let z = 2.9 - 0.42 * k; let u = passed(z - 0.3, t); if u > 0.0 { m.move["trail_" + k] = vec3(0, -0.8 * (1.0 - pop(u * 1.2)) - 0.9 * sm(1.1, 1.9, u), z); } }
            m = hit(m, vec3(0.05, 1.18, -2.05), t - 1.70, 0.85); m = wave(m, [0, 0, -2.0], t - 1.70, 0.75, 0.6); m }),
        place.perform("melee", 4.6, 24, |t| { let m = world(t); m = hit(m, vec3(0.05, 1.20, -0.42), t - 0.24, 0.34); m = hit(m, vec3(0.05, 1.20, -0.72), t - 0.71, 0.34); m = hit(m, vec3(0.05, 1.12, 0.05), t - 1.32, 0.55); m = wave(m, [0, 0, 0.1], t - 1.32, 0.35, 0.4);
            if t > 2.84 && t < 3.10 { m.move.arc = vec3(0.0, 1.15, 0.05); m.turn.arc = vec3(0, lerp(-70, 25, sm(2.84, 2.98, t)), 24); } m = hit(m, vec3(0.05, 1.15, 0.95), t - 2.92, 0.95); m = wave(m, [0, 0, 0.9], t - 2.92, 0.8, 0.6); if t > 2.92 { m = burst(m, 36, 900, vec3(0, 1.0, 0.9), vec3(0, 0.6, 1.0), t - 2.92, 0); } m }),
        place.perform("clash", 6.2, 24, |t| { let m = world(t); let rush = t - 1.55; let off = sm(4.40, 4.55, t); let p = 1.93; let y = 1.17;
            if rush > 0.0 && off < 1.0 { let c = MEET(t); let wide = (0.5 + 0.6 * sm(0.05, 0.35, rush) + 0.08 * sin(t * 71.0)) * (1.0 - off); let reach = clamp(rush / 0.18, 0.0, 1.0); m.move.ray_ice = vec3(0, y, -p); m.turn.ray_ice = [0, 0, t * 500]; m.move.ray_fire = vec3(0, y, p); m.turn.ray_fire = [0, 180, t * 500]; m.face.ice_wide = wide; m.face.fire_wide = wide; m.face.ice_long = ((c + p) * reach - 0.2) / (LEN() - 0.2); m.face.fire_long = ((p - c) * reach - 0.2) / (LEN() - 0.2);
                if rush > 0.16 { let k = 0.30 + 0.12 * sin(t * 47.0) + 0.75 * sm(3.6, 4.5, t); m.move.knot = vec3(0, y, c); m.turn.knot = [t * 300, t * 420, 0]; m.face.knot = k; m = burst(m, 30, 1300 + 40 * (rush * 2.0).to_int(), vec3(0, y, c), vec3(0, 0.4, 0), rush * 2.0 % 1.0 * 0.5 + 0.02, 0); } }
            let u = t - 4.5; if u > 0.0 { m.move.boom = vec3(0, -4.6 * (1.0 - pop(u * 0.6)) - 5.0 * sm(0.9, 1.7, u), 0.75);
                // The other half of the blast freezes as it bursts out.
                m.move.wall = vec3(-0.2, 0, -1.15); m.turn.wall = [0, 90, 0]; m.face.wall = pop(u * 1.1); for k in 0..SPIKES() { let a = radians(200.0 + 20.0 * k); let g = pop((u - 0.04 * (k % 3)) * 1.4); m.move["spike_" + k] = vec3(cos(a) * 1.5, -1.3 * (1.0 - g), -0.7 + sin(a) * 1.3); m.turn["spike_" + k] = [0, 90.0 - degrees(a), 0]; } for k in 0..TRAIL() { let a = radians(12.0 + 15.6 * k); m.move["trail_" + k] = vec3(cos(a) * 1.6, -0.8 * (1.0 - pop(u * 1.4)), 0.7 + sin(a) * 1.5); } m = hit(m, vec3(0, 1.2, 0), u, 2.6); m = wave(m, [0, 0, 0], u, 1.5, 0.8); m = burst(m, 60, 2000, vec3(0, 0.8, 0), vec3(0, 1.6, 0), u, 0); } m }),
        // Half of the meadow frozen, half on fire.
        place.perform("after", 6.0, 24, |t| { let m = world(t); m.move.wall = vec3(-1.7, 0, -4.6); m.turn.wall = [0, 35, 0]; m.face.wall = 1.0; for k in 0..SPIKES() { m.move["spike_" + k] = [vec3(-1.6, 0, -0.9), vec3(-2.3, 0, -2.1), vec3(1.3, -0.45, -1.4), vec3(-0.9, -0.3, -0.5), vec3(-2.9, 0, -3.3), vec3(1.7, -0.5, -4.4), vec3(-3.2, 0, -1.0), vec3(-1.3, -0.3, -2.9)][k]; m.turn["spike_" + k] = [0, k * 67, 0]; }
            for k in 0..4 { m.move["landed_" + k] = [vec3(-1.6, 0, 1.2), vec3(-2.6, 0, 2.7), vec3(-1.5, 0, 4.4), vec3(1.4, -0.25, 1.6)][k]; } for k in 0..TRAIL() { m.move["trail_" + k] = vec3(-0.9 - 0.25 * (k % 4), -0.15, 0.7 + 0.42 * k); } for k in 0..SHARDS() { let r = rng(k + 77); m.move["shard_" + k] = vec3(r.range(-2.8, 1.8), 0.05, r.range(-4.5, 1.0)); } m }),
    ]] }

const FIRES = [#{ on: "torch", light: 0.30, sparks: 6, lick: 1.4 }, #{ on: "aura", light: 0.5, sparks: 20, lick: 1.6 }, #{ on: "trail", light: 0.35, sparks: 5, lick: 1.3 }, #{ on: "landed", light: 0.5, sparks: 8 }, #{ on: "boom", light: 1.0, sparks: 60, lick: 1.8, power: 1.15 }];
export const STAGE = arena::STAGE + #{ fires: FIRES, rims: [#{ dir: [-0.7, 0.5, -0.5], color: [1.0, 0.92, 0.75], power: 0.55 }], ambient: [0.62, 0.68, 0.84],
    camera: #{ from: [8.6, 1.5, 0], to: [0, 1.35, 0], fov: 36 }, sparks: #{ count: 60, color: [0.95, 1.0, 0.75], size: 0.006, low: [-4, 0.1, -4], high: [3, 3, 5], seed: 3 }, post: #{ bloom: 0.9, vignette: 0.28, line: 1.1, plain: ["grass", "leaf", "petal", "hill", "mist", "ground", "bark"] } };
const HOT = [1.0, 0.55, 0.20]; const COLD = [0.35, 0.85, 1.0];
const FILM = #{ fps: 24, shots: [
    #{ clip: "stare", at: 0.0, seconds: 2.0, fade: [0.5, 0], stage: #{ camera: #{ from: [7.0, 1.9, 0], to: [0, 1.55, 0], fov: 36 } }, end: #{ camera: #{ from: [5.6, 1.3, 0], to: [0, 1.35, 0] } } },
    #{ clip: "stare", at: 1.5, seconds: 1.6, stage: #{ camera: #{ from: [1.25, 1.35, 1.0], to: [0, 1.50, 2.72], fov: 34 }, post: #{ blur: 4.0, focus: 3.4 } }, end: #{ camera: #{ from: [1.05, 1.32, 1.15] } } },
    #{ clip: "stare", at: 2.7, seconds: 1.6, stage: #{ camera: #{ from: [1.25, 1.30, -1.0], to: [0, 1.50, -2.72], fov: 34 }, post: #{ blur: 4.0, focus: 3.4 } }, end: #{ camera: #{ from: [1.0, 1.32, -1.2] } } },
    #{ clip: "dash", at: 0.05, seconds: 0.95, stage: #{ camera: #{ from: [2.9, 0.55, 0.1], to: [0, 0.95, -2.3], fov: 42 }, lamps: [#{ at: [0.4, 0.2, -1.6], color: COLD, power: 0.0, reach: 1.0 }] }, end: #{ camera: #{ from: [3.1, 0.5, 0.3] }, lamps: [#{ power: 0.8 }] } },
    #{ clip: "dash", at: 0.95, seconds: 0.75, speed: 0.75, stage: #{ camera: #{ from: [4.6, 0.8, 1.0], to: [0, 1.05, 0.9], fov: 44 } }, end: #{ camera: #{ from: [4.4, 0.8, -1.4], to: [0, 1.05, -1.6] } } },
    #{ clip: "dash", at: 1.62, seconds: 1.5, stage: #{ camera: #{ from: [3.7, 1.1, -1.6], to: [0, 1.15, -2.2], fov: 38 } }, end: #{ camera: #{ from: [4.6, 1.1, -2.0], to: [0, 1.15, -2.6] } } },
    #{ clip: "melee", at: 0.0, seconds: 1.15, stage: #{ camera: #{ from: [3.0, 1.25, 0.5], to: [0, 1.25, -0.2], fov: 38 } }, end: #{ camera: #{ from: [2.8, 1.25, -0.5], to: [0, 1.25, -0.3] } } },
    #{ clip: "melee", at: 1.15, seconds: 0.85, stage: #{ camera: #{ from: [2.9, 0.7, -1.1], to: [0, 1.15, 0.2], fov: 42 } }, end: #{ camera: #{ from: [3.3, 0.7, -0.6], to: [0, 1.15, 0.4] } } },
    #{ clip: "melee", at: 1.95, seconds: 0.85, stage: #{ camera: #{ from: [1.9, 1.0, 0.9], to: [-0.1, 1.55, -0.85], fov: 42 }, lamps: [#{ at: [-0.3, 2.2, -0.9], color: COLD, power: 0.7, reach: 0.8 }], post: #{ blur: 2.0, focus: 5.0 } }, end: #{ camera: #{ from: [1.7, 1.0, 0.7] } } },
    #{ clip: "melee", at: 2.70, seconds: 1.5, speed: 0.9, stage: #{ camera: #{ from: [3.3, 1.2, 0.8], to: [0, 1.2, 0.4], fov: 42 } }, end: #{ camera: #{ from: [5.0, 1.25, 0.3], to: [0, 1.2, 0.3] } } },
    #{ clip: "clash", at: 0.35, seconds: 0.75, stage: #{ camera: #{ from: [2.0, 1.0, 1.1], to: [-0.05, 1.15, 2.9], fov: 38 }, lamps: [#{ at: [0.3, 0.9, 2.9], color: HOT, power: 0.2, reach: 0.7 }] }, end: #{ camera: #{ from: [1.7, 0.95, 1.2] }, lamps: [#{ power: 1.2 }] } },
    #{ clip: "clash", at: 0.75, seconds: 0.75, stage: #{ camera: #{ from: [2.0, 1.0, -1.1], to: [-0.05, 1.15, -2.9], fov: 38 }, lamps: [#{ at: [0.3, 0.9, -2.7], color: COLD, power: 0.2, reach: 0.7 }] }, end: #{ camera: #{ from: [1.7, 0.95, -1.2] }, lamps: [#{ power: 1.2 }] } },
    #{ clip: "clash", at: 1.50, seconds: 1.5, stage: #{ camera: #{ from: [5.0, 1.0, 0], to: [0, 1.25, 0], fov: 42 }, lamps: [#{ at: [0.4, 1.2, 1.6], color: HOT, power: 1.1, reach: 1.1 }, #{ at: [0.4, 1.2, -1.6], color: COLD, power: 1.1, reach: 1.1 }] }, end: #{ camera: #{ from: [4.5, 0.9, 0] } } },
    #{ clip: "clash", at: 3.0, seconds: 0.75, stage: #{ camera: #{ from: [1.5, 1.75, 4.6], to: [-0.1, 1.2, 0.6], fov: 46 }, lamps: [#{ at: [0.3, 1.2, 1.8], color: HOT, power: 1.2, reach: 1.0 }] }, end: #{ camera: #{ from: [1.4, 1.7, 4.4] } } },
    #{ clip: "clash", at: 3.55, seconds: 0.75, stage: #{ camera: #{ from: [1.5, 1.75, -4.6], to: [-0.1, 1.2, -0.6], fov: 46 }, lamps: [#{ at: [0.3, 1.2, -1.8], color: COLD, power: 1.2, reach: 1.0 }] }, end: #{ camera: #{ from: [1.4, 1.7, -4.4] } } },
    #{ clip: "clash", at: 4.20, seconds: 1.8, stage: #{ camera: #{ from: [5.6, 1.1, 0], to: [0, 1.75, 0], fov: 46 }, lamps: [#{ at: [0.6, 1.2, 0], color: HOT, power: 1.4, reach: 2.4 }] }, end: #{ camera: #{ from: [7.0, 1.4, 0] } } },
    #{ clip: "after", at: 0.4, seconds: 5.2, fade: [0.25, 1.0], ease: true, stage: #{ camera: #{ from: [4.4, 0.8, 0], to: [0, 1.05, 0], fov: 46 } }, end: #{ camera: #{ from: [6.6, 1.5, 0], to: [0, 1.5, 0] } } },
] };
