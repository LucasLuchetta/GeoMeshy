//! East Asian architecture kit: curved roofs, columned halls, walls, towers (port of `arch.py`).
//!
//! Roofs with upturned eaves and tile grooves, bodies with red columns, lattice
//! windows and dougong brackets, stone platforms, stairs, balustrades, rammed-earth
//! walls with crenellations, lanterns, banners and guardian lions.
//!
//! Every generator returns a mesh standing on y = 0, front facing +Z.

use geomeshy_core::noise::hash2;
use geomeshy_core::{hx, mix, Rgb, Rng, Vec3};
use geomeshy_mesh::kit::{Kit, Paint};
use geomeshy_mesh::Mesh;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

fn red() -> Rgb {
    hx(0xbd3a2e)
}
fn red_d() -> Rgb {
    hx(0x86241c)
}
fn gold() -> Rgb {
    hx(0xe3b84e)
}
fn gold_d() -> Rgb {
    hx(0xa8842e)
}
fn gold_l() -> Rgb {
    hx(0xf6d888)
}
fn plaster() -> Rgb {
    hx(0xe8e0cc)
}
fn plaster_d() -> Rgb {
    hx(0xb9b09c)
}
fn wood() -> Rgb {
    hx(0x7a5232)
}
fn wood_d() -> Rgb {
    hx(0x4e331e)
}
fn stone() -> Rgb {
    hx(0xa9aca2)
}
fn stone_d() -> Rgb {
    hx(0x74776e)
}
fn teal() -> Rgb {
    hx(0x2f7a76)
}
fn dark() -> Rgb {
    hx(0x24180f)
}

pub fn tile_green() -> (Rgb, Rgb) {
    (hx(0x3d6b46), hx(0x2b5134))
}
pub fn tile_grey() -> (Rgb, Rgb) {
    (hx(0x5b6168), hx(0x3e434a))
}
pub fn terracotta() -> (Rgb, Rgb) {
    (hx(0xc0603a), hx(0x8e3f25))
}
pub fn team_red() -> Rgb {
    hx(0xc0302a)
}

fn golds() -> [Rgb; 3] {
    [gold_d(), gold(), gold_l()]
}

/// Four sides of a rectangle: (side center, outward normal, tangent, half length).
pub fn sides(hx_: f64, hz: f64) -> [(Vec3, Vec3, Vec3, f64); 4] {
    [
        (v(0.0, 0.0, -hz), -Z, X, hx_),
        (v(hx_, 0.0, 0.0), X, Z, hz),
        (v(0.0, 0.0, hz), Z, -X, hx_),
        (v(-hx_, 0.0, 0.0), -X, -Z, hz),
    ]
}

// ------------------------------------------------------------------- roof
#[derive(Clone, Debug)]
pub struct Roof {
    pub hx: f64,
    pub hz: f64,
    pub eave: f64,
    pub height: f64,
    /// How much the corners turn up.
    pub lift: f64,
    /// Two slopes with gable walls, else a hip roof.
    pub gable: bool,
    pub tiles: (Rgb, Rgb),
    /// Golden ridge and finials.
    pub ornate: bool,
}

impl Roof {
    pub fn new(hx: f64, hz: f64, eave: f64, height: f64) -> Roof {
        Roof {
            hx,
            hz,
            eave,
            height,
            lift: 0.4,
            gable: false,
            tiles: tile_green(),
            ornate: false,
        }
    }
    pub fn lift(mut self, l: f64) -> Roof {
        self.lift = l;
        self
    }
    pub fn ornate(mut self) -> Roof {
        self.ornate = true;
        self
    }
}

/// Roof whose base (top of the wall) is centered at `c`. Returns the ridge height.
pub fn roof(k: &mut Kit, c: Vec3, t: &Roof, r: &mut Rng) -> f64 {
    const N: usize = 4;
    let (light, dk) = t.tiles;
    let (groove, tip) = (mix(light, dk, 0.6), mix(dk, [0.0; 3], 0.35));
    let (ax0, az0) = (t.hx + t.eave, t.hz + t.eave);
    let rx = if t.gable { ax0 } else { (ax0 - az0).max(0.03) };
    let z0 = 0.1;
    let ring = |kk: usize| {
        let s = kk as f64 / N as f64;
        (
            ax0 + (rx - ax0) * s,
            az0 * (1.0 - s),
            z0 + (t.height - z0) * s.powf(1.7),
        )
    };
    let pt = |kk: usize, side: usize, s: f64| {
        let (ax, az, y) = ring(kk);
        let cs = [(-ax, -az), (ax, -az), (ax, az), (-ax, az)];
        let (a, b) = (cs[side], cs[(side + 1) % 4]);
        let (x, z) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
        let w = match kk {
            0 => 1.0,
            1 => 0.3,
            _ => 0.0,
        };
        let e = (2.0 * s - 1.0).abs().powi(5);
        let fl = 1.0 + 0.05 * e * w;
        c + v(x * fl, y + t.lift * e * w, z * fl)
    };
    let ls = sides(t.hx, t.hz);
    let wall = |side: usize, s: f64| {
        let (m, _, tg, h) = ls[side];
        c + m + tg * (-h + 2.0 * h * s)
    };
    let th = 0.17;
    for side in 0..4 {
        let n = ls[side].1;
        let length = if side % 2 == 0 { 2.0 * ax0 } else { 2.0 * az0 };
        let cols = ((length / 0.42).round() as usize).max(3);
        let gable_wall = t.gable && side % 2 == 1;
        for j in 0..cols {
            let (s0, s1) = (j as f64 / cols as f64, (j + 1) as f64 / cols as f64);
            for kk in 0..N {
                let (a, b, cc, d) = (
                    pt(kk, side, s0),
                    pt(kk, side, s1),
                    pt(kk + 1, side, s1),
                    pt(kk + 1, side, s0),
                );
                if gable_wall {
                    let f = |p: Vec3| v(c.x + n.x * t.hx, p.y, p.z);
                    let col = if kk == 0 {
                        wood_d()
                    } else {
                        mix(plaster(), plaster_d(), 0.25)
                    };
                    k.quad(f(a), f(b), f(cc), f(d), col, n);
                } else {
                    k.quad(a, b, cc, d, if j % 2 == 0 { light } else { groove }, n + Y);
                }
            }
            let (a, b) = (pt(0, side, s0), pt(0, side, s1));
            let dn = Y * th;
            k.quad(a, b, b - dn, a - dn, if j % 2 == 0 { tip } else { dk }, n);
            k.quad(
                a - dn,
                b - dn,
                wall(side, s1),
                wall(side, s0),
                hx(0x5e261b),
                n * 0.3 - Y,
            );
        }
        if t.eave > 0.45 {
            // rafters under the eave
            let (m, n2, tg, h) = ls[side];
            let q = (2.0 * h / 0.36) as usize;
            for i in 0..=q {
                let u = -h + 2.0 * h * i as f64 / q.max(1) as f64;
                k.box_(
                    c + m,
                    tg,
                    n2,
                    (u - 0.05, u + 0.05),
                    (0.0, t.eave * 0.82),
                    (-0.17, -0.05),
                    hx(0x8c3a26),
                    hx(0x4a1c12),
                );
            }
        }
    }
    for i in 0..4 {
        // hips with upturned tips
        let mut pts: Vec<Vec3> = (0..=N).map(|kk| pt(kk, i, 0.0) + Y * 0.07).collect();
        let out = pts[0] - pts[1];
        let out = out / (out.length() + 1e-12);
        pts.insert(0, pts[0] + out * 0.25 + Y * (0.2 + t.lift * 0.4));
        k.tube(&pts, 0.07, 0.12, 4, dk);
        if t.ornate {
            k.blob(pts[0] + Y * 0.08, v(0.1, 0.1, 0.1), golds(), r, None);
        }
    }
    let top = c.y + t.height;
    let (ridge, ridge_d) = if t.ornate {
        (gold(), gold_d())
    } else {
        (dk, tip)
    };
    if rx > 0.2 {
        k.box_(
            c,
            X,
            Z,
            (-rx - 0.1, rx + 0.1),
            (-0.13, 0.13),
            (t.height - 0.06, t.height + 0.22),
            ridge,
            ridge_d,
        );
        k.box_(
            c,
            X,
            Z,
            (-rx, rx),
            (-0.08, 0.08),
            (t.height + 0.22, t.height + 0.3),
            dk,
            tip,
        );
        for s in [-1.0, 1.0] {
            // chiwen hooks at the ridge ends
            let p = c + v(s * (rx + 0.05), t.height + 0.15, 0.0);
            let kk = (t.height * 0.18).clamp(0.35, 0.7);
            k.tube(
                &[
                    p,
                    p + Y * (kk * 0.8),
                    p + v(-s * 0.15, kk * 1.25, 0.0),
                    p + v(s * 0.08, kk * 1.45, 0.0),
                ],
                0.16,
                0.05,
                5,
                ridge,
            );
        }
        if t.ornate {
            k.blob(
                c + Y * (t.height + 0.5),
                v(0.22, 0.22, 0.22),
                golds(),
                r,
                None,
            );
        }
        return top + 0.3;
    }
    let p = c + Y * (t.height - 0.1); // pyramidal roof: finial
    k.tube(&[p, p + Y * 1.2], 0.1, 0.05, 6, gold_d());
    for (i, rr) in [0.26, 0.2, 0.15].into_iter().enumerate() {
        k.blob(
            p + Y * (0.25 + i as f64 * 0.32),
            v(rr, 0.1, rr),
            golds(),
            r,
            None,
        );
    }
    k.blob(p + Y * 1.35, v(0.17, 0.17, 0.17), golds(), r, None);
    top + 1.5
}

/// Small two-slope tile cap along u (wall copings, merlons).
#[allow(clippy::too_many_arguments)]
pub fn cap(
    k: &mut Kit,
    o: Vec3,
    eu: Vec3,
    ev: Vec3,
    u: (f64, f64),
    vv: (f64, f64),
    z: f64,
    alt: f64,
    tiles: (Rgb, Rgb),
) {
    let ((u0, u1), (v0, v1)) = (u, vv);
    let vm = (v0 + v1) / 2.0;
    let p = |a: f64, b: f64, h: f64| o + eu * a + ev * b + Y * h;
    let n = (((u1 - u0) / 0.28).round() as usize).max(1);
    let groove = mix(tiles.0, tiles.1, 0.6);
    for i in 0..n {
        let (a, b) = (
            u0 + (u1 - u0) * i as f64 / n as f64,
            u0 + (u1 - u0) * (i + 1) as f64 / n as f64,
        );
        let col = if i % 2 == 0 { tiles.0 } else { groove };
        k.quad(
            p(a, v0, z),
            p(b, v0, z),
            p(b, vm, z + alt),
            p(a, vm, z + alt),
            col,
            Y - ev,
        );
        k.quad(
            p(a, v1, z),
            p(b, v1, z),
            p(b, vm, z + alt),
            p(a, vm, z + alt),
            col,
            Y + ev,
        );
        k.quad(
            p(a, v0, z),
            p(b, v0, z),
            p(b, v0, z - 0.08),
            p(a, v0, z - 0.08),
            tiles.1,
            -ev,
        );
        k.quad(
            p(a, v1, z),
            p(b, v1, z),
            p(b, v1, z - 0.08),
            p(a, v1, z - 0.08),
            tiles.1,
            ev,
        );
    }
    for (uu, s) in [(u0, -1.0), (u1, 1.0)] {
        k.tri(
            p(uu, v0, z),
            p(uu, v1, z),
            p(uu, vm, z + alt),
            tiles.1,
            eu * s,
        );
    }
    k.box_(
        o,
        eu,
        ev,
        (u0 - 0.04, u1 + 0.04),
        (vm - 0.06, vm + 0.06),
        (z + alt - 0.04, z + alt + 0.07),
        tiles.1,
        tiles.1,
    );
}

// ------------------------------------------------------------------- body
#[derive(Clone, Debug)]
pub struct Body {
    pub hx: f64,
    pub hz: f64,
    pub h: f64,
    pub open_front: bool,
    pub door: bool,
    pub windows: bool,
    /// Red columns, teal band, golden brackets.
    pub noble: bool,
    /// Target spacing between columns.
    pub bay: f64,
}

impl Body {
    pub fn new(hx: f64, hz: f64, h: f64) -> Body {
        Body {
            hx,
            hz,
            h,
            open_front: false,
            door: true,
            windows: true,
            noble: true,
            bay: 2.3,
        }
    }
    pub fn bay(mut self, b: f64) -> Body {
        self.bay = b;
        self
    }
    pub fn door(mut self, d: bool) -> Body {
        self.door = d;
        self
    }
}

pub fn body(k: &mut Kit, c: Vec3, b: &Body) {
    let (col, col_d) = if b.noble {
        (red(), red_d())
    } else {
        (hx(0x6a4226), hx(0x3e2716))
    };
    let rc = (0.09 + b.h * 0.025).min(0.2);
    let shade = move |_: usize, f: Vec3| if f.x + f.z > 0.0 { col } else { col_d };
    for (side, (m, n, tg, h)) in sides(b.hx, b.hz).into_iter().enumerate() {
        let nb = ((2.0 * h / b.bay).round() as usize).max(1);
        let bw = 2.0 * h / nb as f64;
        for i in 0..nb {
            // columns (the next corner belongs to the next side)
            let p = c + m + tg * (-h + i as f64 * bw);
            k.box_(
                p,
                X,
                Z,
                (-rc - 0.1, rc + 0.1),
                (-rc - 0.1, rc + 0.1),
                (0.0, 0.16),
                stone(),
                stone_d(),
            );
            k.tube(
                &[p + Y * 0.16, p + Y * (b.h - 0.3)],
                rc,
                rc * 0.92,
                8,
                Paint::By(&shade),
            );
        }
        let is_open = b.open_front && side == 2;
        if !is_open {
            k.box_(
                c + m,
                tg,
                n,
                (-h, h),
                (-0.16, -0.05),
                (0.0, b.h - 0.55),
                plaster(),
                plaster_d(),
            );
            let skirt = if b.noble { hx(0x8a3527) } else { hx(0x6b5a48) };
            k.box_(
                c + m,
                tg,
                n,
                (-h, h),
                (-0.17, -0.02),
                (0.0, 0.55),
                skirt,
                mix(skirt, dark(), 0.4),
            );
        }
        for i in 0..nb {
            let uc = -h + (i as f64 + 0.5) * bw;
            let o = c + m;
            if side == 2 && b.door && i == nb / 2 {
                let (w, ph) = ((bw - 0.6).min(1.7) * 0.5, (b.h - 0.9).min(2.5));
                k.box_(
                    o,
                    tg,
                    n,
                    (uc - w - 0.12, uc + w + 0.12),
                    (-0.1, 0.0),
                    (0.0, ph + 0.14),
                    dark(),
                    dark(),
                );
                for s in [-1.0, 1.0] {
                    let (a, z) = if s < 0.0 {
                        (uc - w, uc - 0.02)
                    } else {
                        (uc + 0.02, uc + w)
                    };
                    k.box_(
                        o,
                        tg,
                        n,
                        (a, z),
                        (-0.08, 0.02),
                        (0.05, ph),
                        hx(0x9a2c20),
                        red_d(),
                    );
                    for fy in 0..4 {
                        for fx in 0..2 {
                            let (x, y) = (
                                a + (z - a) * (0.3 + 0.4 * fx as f64),
                                0.5 + fy as f64 * (ph - 0.8) / 3.0,
                            );
                            k.box_(
                                o,
                                tg,
                                n,
                                (x - 0.04, x + 0.04),
                                (0.0, 0.05),
                                (y - 0.04, y + 0.04),
                                gold(),
                                gold_d(),
                            );
                        }
                    }
                }
                k.box_(
                    o,
                    tg,
                    n,
                    (uc - w - 0.3, uc + w + 0.3),
                    (-0.1, 0.35),
                    (0.0, 0.12),
                    stone(),
                    stone_d(),
                );
            } else if b.windows && !is_open && b.h > 1.6 {
                let w = ((bw - 0.7).min(1.5) * 0.5).max(0.25);
                let (y0, y1) = (if b.h > 3.0 { 0.95 } else { 0.75 }, b.h - 0.85);
                if y1 - y0 < 0.4 {
                    continue;
                }
                let grid = if b.noble { hx(0xa8392b) } else { hx(0x8a6a44) };
                k.box_(
                    o,
                    tg,
                    n,
                    (uc - w, uc + w),
                    (-0.1, 0.01),
                    (y0, y1),
                    hx(0x2a1c14),
                    hx(0x2a1c14),
                );
                for (a, z, b0, b1) in [
                    (uc - w - 0.08, uc + w + 0.08, y0 - 0.08, y0),
                    (uc - w - 0.08, uc + w + 0.08, y1, y1 + 0.08),
                    (uc - w - 0.08, uc - w, y0, y1),
                    (uc + w, uc + w + 0.08, y0, y1),
                ] {
                    k.box_(
                        o,
                        tg,
                        n,
                        (a, z),
                        (-0.1, 0.06),
                        (b0, b1),
                        grid,
                        mix(grid, dark(), 0.4),
                    );
                }
                let nv = ((2.0 * w / 0.22) as usize).max(2);
                for j in 1..nv {
                    let x = uc - w + 2.0 * w * j as f64 / nv as f64;
                    k.box_(
                        o,
                        tg,
                        n,
                        (x - 0.025, x + 0.025),
                        (-0.05, 0.04),
                        (y0, y1),
                        grid,
                        grid,
                    );
                }
                let nh = (((y1 - y0) / 0.25) as usize).max(2);
                for j in 1..nh {
                    let y = y0 + (y1 - y0) * j as f64 / nh as f64;
                    k.box_(
                        o,
                        tg,
                        n,
                        (uc - w, uc + w),
                        (-0.05, 0.04),
                        (y - 0.025, y + 0.025),
                        grid,
                        grid,
                    );
                }
            }
        }
        if b.noble {
            // dougong brackets
            let q = (2.0 * h / 0.5) as usize;
            for i in 0..=q {
                let u = -h + 2.0 * h * i as f64 / q.max(1) as f64;
                let cc = if i % 2 == 0 { gold() } else { teal() };
                k.box_(
                    c + m,
                    tg,
                    n,
                    (u - 0.1, u + 0.1),
                    (0.05, 0.3),
                    (b.h - 0.22, b.h - 0.04),
                    cc,
                    mix(cc, dark(), 0.5),
                );
            }
        }
    }
    let e = 0.13;
    k.box_(
        c,
        X,
        Z,
        (-b.hx - e, b.hx + e),
        (-b.hz - e, b.hz + e),
        (b.h - 0.6, b.h - 0.3),
        col,
        col_d,
    );
    if b.noble {
        k.box_(
            c,
            X,
            Z,
            (-b.hx - e - 0.01, b.hx + e + 0.01),
            (-b.hz - e - 0.01, b.hz + e + 0.01),
            (b.h - 0.52, b.h - 0.4),
            teal(),
            teal(),
        );
        k.box_(
            c,
            X,
            Z,
            (-b.hx - e, b.hx + e),
            (-b.hz - e, b.hz + e),
            (b.h - 0.3, b.h - 0.22),
            hx(0x2a5f66),
            hx(0x1d4248),
        );
        k.box_(
            c,
            X,
            Z,
            (-b.hx - 0.3, b.hx + 0.3),
            (-b.hz - 0.3, b.hz + 0.3),
            (b.h - 0.05, b.h),
            red_d(),
            red_d(),
        );
    } else {
        k.box_(
            c,
            X,
            Z,
            (-b.hx - e, b.hx + e),
            (-b.hz - e, b.hz + e),
            (b.h - 0.3, b.h),
            wood(),
            wood_d(),
        );
    }
}

// ------------------------------------------------------------------- parts
/// Rammed earth / stone block tapering from base to top half-sizes, in courses.
#[allow(clippy::too_many_arguments)]
pub fn rammed(
    k: &mut Kit,
    c: Vec3,
    base: (f64, f64),
    top: (f64, f64),
    y0: f64,
    y1: f64,
    course: f64,
    block: f64,
    colors: (Rgb, Rgb),
) {
    let rows = (((y1 - y0) / course).round() as usize).max(1);
    let half = |y: f64| {
        let t = (y - y0) / (y1 - y0);
        (base.0 + (top.0 - base.0) * t, base.1 + (top.1 - base.1) * t)
    };
    let corner = |m: (f64, f64), i: usize, y: f64| {
        let cs = [(-m.0, -m.1), (m.0, -m.1), (m.0, m.1), (-m.0, m.1)];
        c + v(cs[i % 4].0, y, cs[i % 4].1)
    };
    for f in 0..rows {
        let (ya, yb) = (
            y0 + (y1 - y0) * f as f64 / rows as f64,
            y0 + (y1 - y0) * (f + 1) as f64 / rows as f64,
        );
        let (ma, mb) = (half(ya), half(yb));
        for side in 0..4 {
            let (a0, a1, b0, b1) = (
                corner(ma, side, ya),
                corner(ma, side + 1, ya),
                corner(mb, side, yb),
                corner(mb, side + 1, yb),
            );
            let n = sides(1.0, 1.0)[side].1;
            let length = (a1 - a0).length();
            let nb = ((length / if block > 0.0 { block } else { 2.2 }).round() as usize).max(1);
            let shift = if block > 0.0 && f % 2 == 1 { 0.5 } else { 0.0 };
            let mut cuts = vec![0.0];
            cuts.extend(
                (0..nb)
                    .map(|i| (i as f64 + shift) / nb as f64)
                    .filter(|s| *s > 0.0 && *s < 1.0),
            );
            cuts.push(1.0);
            for w in 0..cuts.len() - 1 {
                let (s0, s1) = (cuts[w], cuts[w + 1]);
                let hsh = hash2(
                    (f * 31 + side * 7) as i64 + (c.x * 3.0) as i64,
                    w as i64 + (c.z * 3.0) as i64,
                );
                let col = if block > 0.0 {
                    mix(colors.0, colors.1, hsh)
                } else {
                    mix(
                        colors.0,
                        colors.1,
                        if f % 2 == 0 {
                            0.15 + hsh * 0.2
                        } else {
                            0.7 + hsh * 0.3
                        },
                    )
                };
                k.quad(
                    a0 + (a1 - a0) * s0,
                    a0 + (a1 - a0) * s1,
                    b0 + (b1 - b0) * s1,
                    b0 + (b1 - b0) * s0,
                    col,
                    n,
                );
            }
        }
    }
    let m = top;
    k.quad(
        c + v(-m.0, y1, -m.1),
        c + v(m.0, y1, -m.1),
        c + v(m.0, y1, m.1),
        c + v(-m.0, y1, m.1),
        mix(colors.1, [1.0; 3], 0.1),
        Y,
    );
}

pub fn platform(k: &mut Kit, c: Vec3, hx_: f64, hz: f64, alt: f64) -> f64 {
    rammed(
        k,
        c,
        (hx_, hz),
        (hx_, hz),
        0.0,
        alt - 0.14,
        0.3,
        1.1,
        (stone_d(), mix(stone_d(), stone(), 0.4)),
    );
    k.box_(
        c,
        X,
        Z,
        (-hx_ - 0.12, hx_ + 0.12),
        (-hz - 0.12, hz + 0.12),
        (alt - 0.16, alt),
        stone(),
        stone_d(),
    );
    alt
}

pub fn stairs(k: &mut Kit, o: Vec3, n: Vec3, width: f64, alt: f64) {
    let tg = Y.cross(n).normalize();
    let q = ((alt / 0.2).ceil() as usize).max(1);
    let tread = 0.34;
    for i in 0..q {
        let col = if i % 2 == 0 {
            stone()
        } else {
            mix(stone(), stone_d(), 0.3)
        };
        k.box_(
            o,
            tg,
            n,
            (-width / 2.0, width / 2.0),
            (-0.1, (i + 1) as f64 * tread),
            (0.0, alt * (q - i) as f64 / q as f64),
            col,
            stone_d(),
        );
    }
    let length = q as f64 * tread;
    for s in [-1.0, 1.0] {
        let u = s * (width / 2.0 + 0.14);
        let p = |vv: f64, z: f64| o + tg * u + n * vv + Y * z;
        k.box_(
            o,
            tg,
            n,
            (u - 0.16, u + 0.16),
            (-0.1, length + 0.15),
            (0.0, 0.35),
            stone_d(),
            stone_d(),
        );
        k.tube(
            &[p(0.0, alt + 0.25), p(length + 0.1, 0.35)],
            0.15,
            0.15,
            4,
            stone(),
        );
        k.box_(
            o + n * (length + 0.1),
            tg,
            n,
            (u - 0.18, u + 0.18),
            (-0.18, 0.18),
            (0.0, 0.6),
            stone(),
            stone_d(),
        );
    }
}

pub fn balustrade(k: &mut Kit, c: Vec3, hx_: f64, hz: f64, gap: f64) {
    let (m_, m_d) = (hx(0xe6e4da), hx(0xa8a69a));
    for (side, (mm, n, tg, h)) in sides(hx_, hz).into_iter().enumerate() {
        let runs: Vec<(f64, f64)> = if side == 2 {
            vec![(-h, -gap / 2.0), (gap / 2.0, h)]
        } else {
            vec![(-h, h)]
        };
        for (a, b) in runs {
            k.box_(c + mm, tg, n, (a, b), (-0.07, 0.07), (0.32, 0.42), m_, m_d);
            k.box_(c + mm, tg, n, (a, b), (-0.05, 0.05), (0.0, 0.1), m_, m_d);
            let q = (((b - a) / 0.65) as usize).max(1);
            for i in 0..=q {
                let u = a + (b - a) * i as f64 / q as f64;
                k.box_(
                    c + mm,
                    tg,
                    n,
                    (u - 0.07, u + 0.07),
                    (-0.07, 0.07),
                    (0.0, 0.55),
                    m_,
                    m_d,
                );
            }
        }
    }
}

pub fn lantern(k: &mut Kit, p: Vec3, r: &mut Rng) {
    k.box_(
        p,
        X,
        Z,
        (-0.02, 0.02),
        (-0.02, 0.02),
        (-0.35, 0.0),
        dark(),
        dark(),
    );
    let c = p - Y * 0.65;
    k.box_(
        c,
        X,
        Z,
        (-0.11, 0.11),
        (-0.11, 0.11),
        (0.24, 0.32),
        gold(),
        gold_d(),
    );
    k.box_(
        c,
        X,
        Z,
        (-0.11, 0.11),
        (-0.11, 0.11),
        (-0.32, -0.24),
        gold(),
        gold_d(),
    );
    k.blob(
        c,
        v(0.22, 0.3, 0.22),
        [hx(0x8e2018), hx(0xd23a2c), hx(0xf0624c)],
        r,
        None,
    );
    k.box_(
        c,
        X,
        Z,
        (-0.02, 0.02),
        (-0.02, 0.02),
        (-0.55, -0.3),
        gold(),
        gold(),
    );
}

pub fn banner(k: &mut Kit, p: Vec3, alt: f64, team: Rgb, r: &mut Rng) {
    k.box_(
        p,
        X,
        Z,
        (-0.22, 0.22),
        (-0.22, 0.22),
        (0.0, 0.3),
        stone(),
        stone_d(),
    );
    k.tube(&[p, p + Y * alt], 0.07, 0.05, 6, wood_d());
    k.blob(p + Y * (alt + 0.12), v(0.12, 0.12, 0.12), golds(), r, None);
    let top = p + Y * (alt - 0.15);
    let w = 0.85;
    k.box_(
        top,
        X,
        Z,
        (0.0, w + 0.1),
        (-0.03, 0.03),
        (-0.04, 0.04),
        wood_d(),
        wood_d(),
    );
    let (length, q) = (alt * 0.5, 6);
    let edge = mix(team, dark(), 0.45);
    let wave = |y: f64| (y * 3.0).sin() * 0.06;
    for i in 0..q {
        let (y0, y1) = (
            length * i as f64 / q as f64,
            length * (i + 1) as f64 / q as f64,
        );
        for (a, b, col) in [
            (0.06, 0.16, gold()),
            (0.16, w - 0.1, team),
            (w - 0.1, w, edge),
        ] {
            for out in [Z, -Z] {
                k.quad(
                    top + v(a, -y0, wave(y0)),
                    top + v(b, -y0, wave(y0)),
                    top + v(b, -y1, wave(y1)),
                    top + v(a, -y1, wave(y1)),
                    col,
                    out,
                );
            }
        }
    }
    let y = length;
    k.tri(
        top + v(0.06, -y, 0.0),
        top + v(w / 2.0, -y, 0.0),
        top + v(0.06, -y - 0.3, 0.0),
        team,
        Z,
    );
    k.tri(
        top + v(w / 2.0, -y, 0.0),
        top + v(w, -y, 0.0),
        top + v(w, -y - 0.3, 0.0),
        edge,
        Z,
    );
}

pub fn lion(k: &mut Kit, p: Vec3, r: &mut Rng) {
    k.box_(
        p,
        X,
        Z,
        (-0.4, 0.4),
        (-0.5, 0.5),
        (0.0, 0.6),
        stone(),
        stone_d(),
    );
    let tones = [hx(0x6e6f68), hx(0x9a9c92), hx(0xc4c6bc)];
    k.blob(p + v(0.0, 0.95, -0.1), v(0.32, 0.4, 0.38), tones, r, None);
    k.blob(p + v(0.0, 1.45, 0.12), v(0.3, 0.28, 0.28), tones, r, None);
}

pub fn censer(k: &mut Kit, p: Vec3, r: &mut Rng) {
    let br = |_: usize, f: Vec3| {
        if f.x + f.z > 0.0 {
            hx(0x8a6a3a)
        } else {
            hx(0x5a4426)
        }
    };
    for (dx, dz) in [(-0.35, -0.35), (0.35, -0.35), (0.35, 0.35), (-0.35, 0.35)] {
        k.tube(
            &[p + v(dx, 0.0, dz), p + v(dx * 0.8, 0.5, dz * 0.8)],
            0.06,
            0.08,
            4,
            Paint::By(&br),
        );
    }
    k.tube(
        &[p + Y * 0.45, p + Y * 0.7, p + Y * 1.05],
        0.45,
        0.6,
        8,
        Paint::By(&br),
    );
    for s in [-1.0, 1.0] {
        k.box_(
            p,
            X,
            Z,
            (s * 0.5 - 0.05, s * 0.5 + 0.05),
            (-0.2, 0.2),
            (1.0, 1.3),
            hx(0x8a6a3a),
            hx(0x5a4426),
        );
    }
    for i in 0..3 {
        let c = p + v(
            r.range(-0.1, 0.1),
            1.5 + i as f64 * 0.45,
            r.range(-0.1, 0.1),
        );
        let s = 0.2 + i as f64 * 0.07;
        k.blob(
            c,
            v(s, s, s),
            [hx(0xb8bcbc), hx(0xd8dcdc), hx(0xf0f2f2)],
            r,
            None,
        );
    }
}

pub fn firewood(k: &mut Kit, p: Vec3, eu: Vec3, r: &mut Rng) {
    let ev = Y.cross(eu);
    for f in 0..3 {
        for i in 0..5 - f {
            let q =
                p + ev * ((i as f64 - (4 - f) as f64 * 0.5) * 0.2) + Y * (0.1 + f as f64 * 0.17);
            let tone = mix(hx(0x8a6440), hx(0xc49a68), r.next_f64());
            let paint = move |_: usize, o: Vec3| {
                if o.y > 0.03 {
                    tone
                } else {
                    mix(tone, dark(), 0.3)
                }
            };
            k.tube(
                &[q - eu * 0.5, q + eu * 0.5],
                0.09,
                0.09,
                5,
                Paint::By(&paint),
            );
        }
    }
}

pub fn barrel(k: &mut Kit, p: Vec3, rr: f64, h: f64) {
    let staves = |_: usize, f: Vec3| if f.x > 0.0 { wood() } else { wood_d() };
    k.tube(
        &[p, p + Y * (h * 0.5), p + Y * h],
        rr,
        rr * 0.9,
        8,
        Paint::By(&staves),
    );
    k.box_(
        p,
        X,
        Z,
        (-rr * 0.85, rr * 0.85),
        (-rr * 0.85, rr * 0.85),
        (h - 0.03, h),
        hx(0x2a3a44),
        hx(0x2a3a44),
    );
    for y in [0.15, h - 0.2] {
        k.tube(
            &[p + Y * y, p + Y * (y + 0.06)],
            rr * 1.04,
            rr,
            8,
            hx(0x3a3a3a),
        );
    }
}

// --------------------------------------------------------------- buildings
pub const WALL_H: f64 = 4.2;

/// Main sect hall: stone platform, stairs, red columns, two green eaves. ~15 x 13 m, 11 m tall.
pub fn hall(seed: u64, team: Rgb) -> Mesh {
    let (mut k, mut r) = (Kit::new(), Rng::new(seed));
    let (phx, phz, palt) = (7.0, 5.4, 1.1);
    platform(&mut k, Vec3::ZERO, phx, phz, palt);
    stairs(&mut k, v(0.0, 0.0, phz + 0.12), Z, 3.6, palt);
    balustrade(&mut k, v(0.0, palt, 0.0), phx - 0.05, phz - 0.05, 4.2);
    let b1 = Body::new(5.0, 3.3, 4.0).bay(2.0);
    body(&mut k, v(0.0, palt, 0.0), &b1);
    roof(
        &mut k,
        v(0.0, palt + b1.h, 0.0),
        &Roof::new(b1.hx, b1.hz, 1.35, 1.0).lift(0.55),
        &mut r,
    );
    let b2 = Body::new(3.9, 2.2, 1.7).door(false).bay(1.3);
    let y2 = palt + b1.h + 0.35;
    body(&mut k, v(0.0, y2, 0.0), &b2);
    roof(
        &mut k,
        v(0.0, y2 + b2.h, 0.0),
        &Roof::new(b2.hx, b2.hz, 1.35, 2.7).lift(0.7).ornate(),
        &mut r,
    );
    let pz = b1.hz + 0.2;
    k.box_(
        v(0.0, palt + b1.h - 0.95, pz),
        X,
        Z,
        (-0.85, 0.85),
        (-0.05, 0.05),
        (-0.42, 0.42),
        gold(),
        gold_d(),
    );
    k.box_(
        v(0.0, palt + b1.h - 0.95, pz),
        X,
        Z,
        (-0.72, 0.72),
        (0.0, 0.08),
        (-0.3, 0.3),
        hx(0x1f3550),
        hx(0x1f3550),
    );
    for s in [-1.0, 1.0] {
        lantern(
            &mut k,
            v(s * (b1.hx + 0.7), palt + b1.h - 0.1, b1.hz + 0.7),
            &mut r,
        );
        lantern(
            &mut k,
            v(s * (b1.hx + 0.7), palt + b1.h - 0.1, -b1.hz - 0.7),
            &mut r,
        );
        lion(&mut k, v(s * 2.6, 0.0, phz + 1.0), &mut r);
        banner(
            &mut k,
            v(s * (phx - 0.5), palt, phz - 0.5),
            4.2,
            team,
            &mut r,
        );
    }
    censer(&mut k, v(0.0, palt, b1.hz + 1.1), &mut r);
    k.mesh("hall")
}

#[allow(clippy::too_many_arguments)]
pub fn crenellations(k: &mut Kit, o: Vec3, eu: Vec3, ev: Vec3, half: f64, vv: f64, alt: f64) {
    let (bc, bd) = (hx(0xb89c72), hx(0x8a7050));
    k.box_(
        o,
        eu,
        ev,
        (-half, half),
        (vv, vv + 0.42),
        (0.0, 0.55),
        bc,
        bd,
    );
    let q = ((2.0 * half / 1.25).round() as usize).max(1);
    let step = 2.0 * half / q as f64;
    for i in 0..q {
        let u = -half + (i as f64 + 0.5) * step;
        let w = step * 0.3;
        k.box_(
            o,
            eu,
            ev,
            (u - w, u + w),
            (vv, vv + 0.42),
            (0.55, 0.55 + alt * 0.6),
            bc,
            bd,
        );
        k.box_(
            o,
            eu,
            ev,
            (u - 0.05, u + 0.05),
            (vv - 0.01, vv + 0.43),
            (0.7, 0.55 + alt * 0.45),
            dark(),
            dark(),
        );
        cap(
            k,
            o,
            eu,
            ev,
            (u - w - 0.06, u + w + 0.06),
            (vv - 0.1, vv + 0.52),
            0.55 + alt * 0.6,
            0.14,
            tile_grey(),
        );
    }
}

/// Rammed-earth city wall along X, outside (high merlons) facing -Z.
pub fn wall(length: f64) -> Mesh {
    let mut k = Kit::new();
    let l = length / 2.0;
    let (hb, ht, h) = (1.45, 1.05, WALL_H);
    let earth = (hx(0xc2a57a), hx(0x9c8058));
    rammed(
        &mut k,
        Vec3::ZERO,
        (l, hb + 0.08),
        (l, hb + 0.02),
        0.0,
        1.0,
        0.33,
        0.75,
        (stone_d(), stone()),
    );
    rammed(
        &mut k,
        Vec3::ZERO,
        (l, hb),
        (l, ht),
        1.0,
        h,
        0.42,
        0.0,
        earth,
    );
    k.box_(
        Vec3::ZERO,
        X,
        Z,
        (-l, l),
        (-ht, ht),
        (h, h + 0.08),
        hx(0x8f8676),
        hx(0x6a6356),
    );
    crenellations(&mut k, Y * (h + 0.08), X, Z, l, -ht, 1.0);
    k.box_(
        Vec3::ZERO,
        X,
        Z,
        (-l, l),
        (ht - 0.32, ht),
        (h, h + 0.6),
        hx(0xb89c72),
        hx(0x8a7050),
    );
    cap(
        &mut k,
        Vec3::ZERO,
        X,
        Z,
        (-l, l),
        (ht - 0.45, ht + 0.13),
        h + 0.6,
        0.16,
        tile_grey(),
    );
    k.mesh("wall")
}

/// Rammed base 5 x 5 m with 2-3 stacked pavilions.
pub fn watchtower(height: f64) -> Mesh {
    let (mut k, mut r) = (Kit::new(), Rng::new(77));
    let hb = (height * 0.4).max(WALL_H + 0.6);
    rammed(
        &mut k,
        Vec3::ZERO,
        (2.6, 2.6),
        (2.5, 2.5),
        0.0,
        1.2,
        0.3,
        0.7,
        (stone_d(), stone()),
    );
    rammed(
        &mut k,
        Vec3::ZERO,
        (2.5, 2.5),
        (2.2, 2.2),
        1.2,
        hb,
        0.42,
        0.0,
        (hx(0xc2a57a), hx(0x9c8058)),
    );
    for (m, n, tg, _) in sides(2.36, 2.36) {
        k.box_(
            Y * (hb - 1.4) + m,
            tg,
            n,
            (-0.07, 0.07),
            (-0.1, 0.06),
            (0.0, 0.7),
            dark(),
            dark(),
        );
    }
    k.box_(
        Vec3::ZERO,
        X,
        Z,
        (-2.3, 2.3),
        (-2.3, 2.3),
        (hb, hb + 0.12),
        hx(0x8f8676),
        hx(0x6a6356),
    );
    for (m, n, tg, h) in sides(2.3, 2.3) {
        crenellations(&mut k, Y * (hb + 0.12) + m, tg, -n, h, 0.0, 0.8);
    }
    let floors = if height >= 14.0 { 3 } else { 2 };
    let (mut y, mut side) = (hb + 0.12, 1.5);
    for a in 0..floors {
        let last = a == floors - 1;
        let h = if a == 0 { 2.3 } else { 1.8 };
        body(
            &mut k,
            v(0.0, y, 0.0),
            &Body::new(side, side, h).door(a == 0).bay(1.6),
        );
        let t = if last {
            Roof::new(side, side, 0.9, 2.0).lift(0.5).ornate()
        } else {
            Roof::new(side, side, 0.9, 0.75).lift(0.45)
        };
        roof(&mut k, v(0.0, y + h, 0.0), &t, &mut r);
        if a == 0 {
            for s in [-1.0, 1.0] {
                lantern(&mut k, v(s * (side + 0.6), y + h - 0.1, side + 0.6), &mut r);
            }
        }
        y += h + 0.45;
        side *= 0.8;
    }
    k.mesh("watchtower")
}

/// Dwelling: timber frame, plaster, gable roof (grey or green), little yard.
pub fn house(seed: u64) -> Mesh {
    let (mut k, mut r) = (Kit::new(), Rng::new(seed.wrapping_mul(7).wrapping_add(3)));
    let (hx_, hz) = (r.range(1.9, 2.3), r.range(1.4, 1.7));
    let base = 0.35;
    rammed(
        &mut k,
        Vec3::ZERO,
        (hx_ + 0.25, hz + 0.25),
        (hx_ + 0.2, hz + 0.2),
        0.0,
        base,
        0.35,
        0.6,
        (stone_d(), stone()),
    );
    stairs(&mut k, v(0.0, 0.0, hz + 0.2), Z, 1.2, base);
    let mut b = Body::new(hx_, hz, 2.5).bay(1.7);
    b.noble = false;
    body(&mut k, v(0.0, base, 0.0), &b);
    let green = r.next_f64() < 0.35;
    let mut t = Roof::new(hx_, hz, 0.6, 1.5).lift(0.25);
    t.gable = true;
    t.tiles = if green { tile_green() } else { tile_grey() };
    roof(&mut k, v(0.0, base + b.h, 0.0), &t, &mut r);
    let cx = r.range(-hx_ * 0.5, hx_ * 0.5);
    k.box_(
        v(cx, 0.0, -hz * 0.45),
        X,
        Z,
        (-0.22, 0.22),
        (-0.22, 0.22),
        (base + b.h, base + b.h + 1.75),
        hx(0x8a7a68),
        hx(0x5e5246),
    );
    k.box_(
        v(cx, 0.0, -hz * 0.45),
        X,
        Z,
        (-0.3, 0.3),
        (-0.3, 0.3),
        (base + b.h + 1.75, base + b.h + 1.88),
        tile_grey().1,
        tile_grey().1,
    );
    let side = if r.next_f64() < 0.5 { -1.0 } else { 1.0 };
    firewood(&mut k, v(side * (hx_ + 0.55), 0.0, 0.0), Z, &mut r);
    barrel(&mut k, v(-side * hx_ * 0.55, 0.0, hz + 0.75), 0.28, 0.65);
    if r.next_f64() < 0.6 {
        lantern(&mut k, v(0.9, base + b.h - 0.1, hz + 0.45), &mut r);
    }
    if r.next_f64() < 0.7 {
        // drying line with cloth
        let x0 = side * hx_ * 0.2;
        for s in [0.0, 1.6] {
            k.box_(
                v(x0 + side * s, 0.0, hz + 1.3),
                X,
                Z,
                (-0.04, 0.04),
                (-0.04, 0.04),
                (0.0, 1.5),
                wood_d(),
                wood_d(),
            );
        }
        k.box_(
            v(x0 + side * 0.8, 1.45, hz + 1.3),
            X,
            Z,
            (-0.82, 0.82),
            (-0.02, 0.02),
            (0.0, 0.03),
            dark(),
            dark(),
        );
        let cloth = *r.pick(&[hx(0x4a6fa5), hx(0xd8c8a0), hx(0xa03a30)]);
        k.box_(
            v(x0 + side * 0.8, 1.45, hz + 1.3),
            X,
            Z,
            (-0.4, 0.3),
            (-0.02, 0.02),
            (-0.7, 0.0),
            cloth,
            mix(cloth, dark(), 0.3),
        );
    }
    k.mesh("house")
}

pub fn pagoda(floors: usize) -> Mesh {
    let (mut k, mut r) = (Kit::new(), Rng::new(1234 + floors as u64));
    let palt = platform(&mut k, Vec3::ZERO, 4.0, 4.0, 0.9);
    stairs(&mut k, v(0.0, 0.0, 4.1), Z, 2.4, palt);
    balustrade(&mut k, v(0.0, palt, 0.0), 3.95, 3.95, 2.8);
    let mut y = palt;
    let n = floors.clamp(3, 9);
    for a in 0..n {
        let f = 1.0 - 0.085 * a as f64;
        let side = 2.5 * f;
        let h = if a == 0 { 3.0 } else { 2.0 };
        body(
            &mut k,
            v(0.0, y, 0.0),
            &Body::new(side, side, h)
                .door(a == 0)
                .bay(if a == 0 { 1.7 } else { 1.4 }),
        );
        let last = a == n - 1;
        let t = if last {
            Roof::new(side, side, 1.1 * f + 0.2, 2.4).lift(0.6).ornate()
        } else {
            Roof::new(side, side, 1.25 * f, 0.7).lift(0.5)
        };
        let top = roof(&mut k, v(0.0, y + h, 0.0), &t, &mut r);
        let e = side + t.eave + 0.1;
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            // corner bells
            let p = v(sx * e, y + h + t.lift - 0.05, sz * e);
            k.box_(
                p,
                X,
                Z,
                (-0.015, 0.015),
                (-0.015, 0.015),
                (-0.25, 0.0),
                dark(),
                dark(),
            );
            k.blob(p - Y * 0.35, v(0.1, 0.13, 0.1), golds(), &mut r, None);
        }
        if last {
            let p = Y * top;
            k.tube(&[p - Y * 0.5, p + Y * 2.2], 0.08, 0.05, 6, gold_d());
            for i in 0..5 {
                let s = 0.34 - i as f64 * 0.04;
                k.blob(
                    p + Y * (0.1 + i as f64 * 0.35),
                    v(s, 0.07, s),
                    golds(),
                    &mut r,
                    None,
                );
            }
            k.blob(
                p + Y * 2.35,
                v(0.22, 0.22, 0.22),
                [hx(0xb04030), hx(0xe0503c), hx(0xff9a7a)],
                &mut r,
                None,
            );
        }
        y += h + 0.45;
    }
    for s in [-1.0, 1.0] {
        lion(&mut k, v(s * 1.9, 0.0, 4.9), &mut r);
    }
    k.mesh("pagoda")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buildings_stand_on_ground_and_are_deterministic() {
        for (name, a, b) in [
            ("hall", hall(1, team_red()), hall(1, team_red())),
            ("wall", wall(12.0), wall(12.0)),
            ("tower", watchtower(14.0), watchtower(14.0)),
            ("house", house(3), house(3)),
            ("pagoda", pagoda(5), pagoda(5)),
        ] {
            assert!(a.f.len() > 100, "{name}");
            assert_eq!(a.v, b.v, "{name}");
            let (lo, hi) = a.bounds();
            assert!(lo.y > -0.01 && hi.y > 3.0, "{name}: {lo:?} {hi:?}");
            assert!(a
                .face_normals()
                .iter()
                .all(|n| n.length() > 0.5 || n.length() == 0.0));
        }
    }

    #[test]
    fn rammed_hash_matches_python() {
        // python arch._hash(31, 7)
        assert!((hash2(31, 7) - 0.5797431218471004).abs() < 1e-15);
    }

    #[test]
    fn triangle_counts_match_python() {
        // python: len(arch.wall(12).f), pagoda(5), hall(1), watchtower(14)
        assert_eq!(wall(12.0).f.len(), 1458);
        assert_eq!(pagoda(5).f.len(), 18294);
        assert_eq!(hall(1, team_red()).f.len(), 13702);
        assert_eq!(watchtower(14.0).f.len(), 8436);
    }
}
