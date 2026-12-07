// Seeded RTS island. Layout precedes terrain so roads, villages and ponds
// influence the surface before buildings and vegetation are placed.
const SEED = 1;
const TITLE = `Island · seed ${SEED}`;
// The outer cloud drift reaches slightly beyond the 120 m island diameter.
const EXPECT = #{ width: [90, 180] };
const NOTES = ["Layout -> terrain -> dressing. Same seed, same island.",
               "Palette and shapes ported from the RTS 'Ascensão das Seitas'"];

fn polar(a, d) { vec3(cos(a)*d, 0, sin(a)*d) }
fn road(isl, a, mid, b) {
    isl.add_path([[a.x,a.z], [mid.x,mid.z], [b.x,b.z]]);
    isl
}
fn layout(seed) {
    let isl = scenery::island(seed, 60);
    let r = rng(seed + 100);
    let a0 = r.f() * 2 * PI();
    let villages = [];
    for k in 0..3 {
        let a = a0 + k * 2 * PI()/3 + r.range(-0.3,0.3);
        villages.push(polar(a, isl.border(a) * r.range(0.45,0.58)));
    }
    let plaza = vec3(r.range(-5,5), 0, r.range(-5,5));
    isl.add_flat(plaza.x, plaza.z, 11);
    for v in villages {
        isl.add_flat(v.x,v.z,11);
        let mid = (v+plaza)*0.5 + vec3(r.range(-8,8),0,r.range(-8,8));
        isl = road(isl, plaza, mid, v);
    }
    for i in 0..3 {
        let a = villages[i];
        let b = villages[(i+1)%3];
        let mid = (a+b)*0.5;
        let d = sqrt(mid.x*mid.x + mid.z*mid.z);
        isl = road(isl,a,mid*((d+12)/d),b);
    }
    let ponds = [];
    for k in 0..2 {
        let a = a0 + PI()/3 + k*2*PI()/3 + r.range(-0.2,0.2);
        let p = polar(a, isl.border(a)*0.32);
        let rad = r.range(4.0,5.5);
        isl.add_pond(p.x,p.z,rad);
        ponds.push([p,rad]);
    }
    [isl,plaza,villages,ponds]
}

fn put(isl, m, p, rot, scale, sink) {
    m.scale(scale).rotate("y",rot).move(p.x,isl.height(p.x,p.z)-sink,p.z)
}
fn build_seed(seed) {
    let plan = layout(seed);
    let isl = plan[0];
    let plaza = plan[1];
    let villages = plan[2];
    let r = rng(seed+200);
    let parts = [isl.ground(),isl.cliffs(),isl.water()];
    let dir = villages[0]-plaza;
    parts.push(put(isl,arch::hall(seed),plaza,degrees(atan2(dir.x,dir.z)),1,0.1));
    for (v,i) in villages {
        let dir = plaza-v;
        let face = degrees(atan2(dir.x,dir.z));
        for k in 0..5 {
            let a = k/5.0*2*PI()+r.f()*0.4+0.6;
            let p = v + polar(a,r.range(7.0,8.5));
            parts.push(put(isl,arch::house(seed*31+i*7+k),p,face+r.range(-15,15),1,0.1));
        }
        let landmark = if i==0 { arch::pagoda(5) } else { arch::watchtower(16-i*2) };
        parts.push(put(isl,landmark,v,face,1,0.1));
    }
    for pond in plan[3] {
        let n = (pond[1]*5).to_int();
        for k in 0..n {
            let a = k*2.0*PI()/n;
            let p = pond[0]+polar(a,pond[1]+0.45);
            let stone = scenery::blob([0,0.12,0],[0.42,0.22,0.32],
                [hx(0x8c8a80),hx(0xb3b0a4),hx(0xd4d0c4)],rng(seed*13+k));
            parts.push(put(isl,stone,p,-degrees(a),1,0.05));
        }
    }
    let placed = 0;
    for attempt in 0..6000 {
        if placed == 320 { break; }
        let p = polar(r.f()*2*PI(),sqrt(r.f())*isl.radius);
        if !isl.inside(p.x,p.z,3) || isl.occupied(p.x,p.z,2.5) { continue; }
        let b = fbm(p.x*0.03,p.z*0.03,seed+50);
        let s = seed*1000+placed;
        let m = if b>0.62 { scenery::bamboo(s) } else if b>0.5 { scenery::tree(s,true) }
                else if b<0.33 { scenery::pine(s) } else { scenery::tree(s) };
        // Keep each tree as one editable GLB node instead of exporting every
        // foliage cushion as its own node; geometry and materials stay intact.
        let m = m.named("tree_"+placed.to_string());
        parts.push(put(isl,m,p,r.range(0,360),r.range(0.8,1.15),0.05));
        placed += 1;
    }
    for k in 0..30 {
        let p = polar(r.f()*2*PI(),sqrt(r.f())*isl.radius*0.95);
        if isl.inside(p.x,p.z,2) && !isl.occupied(p.x,p.z,1) {
            let rock=scenery::rocks(seed*7+k,k%6==0).named("rock_"+k.to_string());
            parts.push(put(isl,rock,p,r.range(0,360),1,0.05));
        }
    }
    for k in 0..5 {
        let p = polar(r.f()*2*PI(),isl.radius*r.range(1.2,1.45));
        parts.push(scenery::cloud(seed+k).move(p.x,r.range(14,18),p.z));
    }
    join(parts)
}
fn build() { build_seed(global::SEED) }
