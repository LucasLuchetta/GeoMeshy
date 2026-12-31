//! Solid letters: outlines of a built-in font, filled and extruded.
//!
//! The font is Inter Bold (SIL Open Font License, `text/OFL.txt`), kept as a list of
//! contours in `text/inter-bold.txt`. No font of the computer is read, so a model gives
//! the same letters everywhere.
use std::collections::HashMap;
use std::sync::OnceLock;

use geomeshy_core::{Rgb, Vec3};

use crate::Mesh;

type P = [f64; 2];

/// Units of the font for the height of a capital letter.
const CAPITAL: f64 = 1490.0;
const FONT: &str = include_str!("text/inter-bold.txt");
/// Letters of one text.
pub const MAX_LETTERS: usize = 2000;

struct Glyph {
    advance: f64,
    /// Points, and whether the outline passes through them or only bends toward them.
    contours: Vec<Vec<(P, bool)>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextOptions {
    /// Height of a capital letter, in meters.
    pub size: f64,
    /// Thickness, in meters, half to each side of z = 0.
    pub depth: f64,
    /// 0 starts at x = 0, 0.5 is centered and 1 ends there.
    pub align: f64,
    /// Distance between lines, in capital heights.
    pub line: f64,
    /// Extra space between letters, in capital heights.
    pub spacing: f64,
    /// Straight pieces of each curve.
    pub steps: usize,
}

impl Default for TextOptions {
    fn default() -> Self {
        TextOptions { size: 0.2, depth: 0.02, align: 0.5, line: 1.6, spacing: 0.0, steps: 4 }
    }
}

fn font() -> &'static HashMap<char, Glyph> {
    static CELL: OnceLock<HashMap<char, Glyph>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut out = HashMap::new();
        // The first two lines are the license note; a glyph line starts with its character.
        for line in FONT.lines().skip(2) {
            let mut chars = line.chars();
            let Some(c) = chars.next() else { continue };
            let rest = chars.as_str().trim_start();
            let (advance, shape) = rest.split_once(' ').unwrap_or((rest, ""));
            let point = |s: &str| -> Option<(P, bool)> {
                let on = !s.ends_with('*');
                let (x, y) = s.trim_end_matches('*').split_once(',')?;
                Some(([x.parse().ok()?, y.parse().ok()?], on))
            };
            let contours = shape
                .split(';')
                .map(|k| k.split_whitespace().filter_map(point).collect::<Vec<_>>())
                .filter(|k| k.len() > 1)
                .collect();
            out.insert(c, Glyph { advance: advance.parse().unwrap_or(0.0), contours });
        }
        out
    })
}

fn turn(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn area(p: &[P]) -> f64 {
    (0..p.len()).map(|i| p[i][0] * p[(i + 1) % p.len()][1] - p[(i + 1) % p.len()][0] * p[i][1]).sum::<f64>() / 2.0
}

/// Quadratic outline to a polygon without repeated or collinear points.
fn flatten(k: &[(P, bool)], steps: usize) -> Vec<P> {
    let mid = |a: P, b: P| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    // Two control points in a row have an unwritten point of the outline between them.
    let mut full: Vec<(P, bool)> = Vec::with_capacity(k.len() * 2);
    for (i, &(p, on)) in k.iter().enumerate() {
        let (q, was) = k[(i + k.len() - 1) % k.len()];
        if !on && !was {
            full.push((mid(q, p), true));
        }
        full.push((p, on));
    }
    let start = full.iter().position(|p| p.1).unwrap_or(0);
    full.rotate_left(start);
    let mut out: Vec<P> = Vec::new();
    for i in 0..full.len() {
        let (p, on) = full[i];
        if on {
            out.push(p);
            continue;
        }
        let (a, b) = (full[(i + full.len() - 1) % full.len()].0, full[(i + 1) % full.len()].0);
        for s in 1..steps {
            let t = s as f64 / steps as f64;
            let w = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
            out.push([0, 1].map(|c| a[c] * w[0] + p[c] * w[1] + b[c] * w[2]));
        }
    }
    let mut i = 0;
    while out.len() > 3 && i < out.len() {
        let n = out.len();
        let (a, b, c) = (out[(i + n - 1) % n], out[i], out[(i + 1) % n]);
        if turn(a, b, c).abs() < 1.0 {
            out.remove(i);
            i = i.saturating_sub(1);
        } else {
            i += 1;
        }
    }
    out
}

fn inside(p: P, poly: &[P]) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            odd = !odd;
        }
    }
    odd
}

/// Whether two segments touch anywhere but at a shared end.
fn crosses(a: P, b: P, c: P, d: P) -> bool {
    if [c, d].contains(&a) || [c, d].contains(&b) {
        return false;
    }
    let (s, t) = (turn(a, b, c) * turn(a, b, d), turn(c, d, a) * turn(c, d, b));
    s <= 0.0 && t <= 0.0
}

/// Triangles of an outline with holes: indices into the outline followed by the holes.
/// The outline runs counter-clockwise and the holes clockwise.
fn fill(outline: &[P], holes: &[Vec<P>]) -> Vec<[usize; 3]> {
    let points: Vec<P> = outline.iter().chain(holes.iter().flatten()).copied().collect();
    let mut edges: Vec<(usize, usize)> = (0..outline.len()).map(|i| (i, (i + 1) % outline.len())).collect();
    let mut loops = Vec::new();
    let mut at = outline.len();
    for h in holes {
        edges.extend((0..h.len()).map(|i| (at + i, at + (i + 1) % h.len())));
        loops.push((at..at + h.len()).collect::<Vec<_>>());
        at += h.len();
    }
    // Join each hole to the outline by the shortest line that crosses nothing.
    let mut ring: Vec<usize> = (0..outline.len()).collect();
    while !loops.is_empty() {
        let mut best: Option<(f64, usize, usize, usize)> = None;
        for (l, hole) in loops.iter().enumerate() {
            for (j, &h) in hole.iter().enumerate() {
                for (i, &r) in ring.iter().enumerate() {
                    let (a, b) = (points[r], points[h]);
                    let d = (a[0] - b[0]).hypot(a[1] - b[1]);
                    if best.is_none_or(|x| d < x.0) && !edges.iter().any(|&(c, e)| crosses(a, b, points[c], points[e])) {
                        best = Some((d, l, i, j));
                    }
                }
            }
        }
        let (_, l, i, j) = best.unwrap_or((0.0, 0, 0, 0));
        let hole = loops.remove(l);
        edges.push((ring[i], hole[j]));
        let way = (0..=hole.len()).map(|k| hole[(j + k) % hole.len()]).chain([ring[i]]).collect::<Vec<_>>();
        ring.splice(i + 1..i + 1, way);
    }
    let mut out = Vec::with_capacity(ring.len());
    while ring.len() > 3 {
        let n = ring.len();
        let mut best: Option<(f64, usize)> = None;
        for i in 0..n {
            let ids = [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]];
            let [a, b, c] = ids.map(|k| points[k]);
            let ar = turn(a, b, c);
            if ar <= 0.0 {
                continue;
            }
            // Roundest ear first avoids long slivers.
            let per = [(a, b), (b, c), (c, a)].iter().map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1])).sum::<f64>();
            let q = ar / (per * per);
            if best.is_some_and(|x| x.0 >= q) {
                continue;
            }
            let blocked = ring.iter().any(|k| {
                let p = points[*k];
                !ids.contains(k) && turn(a, b, p) >= 0.0 && turn(b, c, p) >= 0.0 && turn(c, a, p) >= 0.0
            });
            if !blocked {
                best = Some((q, i));
            }
        }
        let i = best.map_or(0, |b| b.1);
        out.push([ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]]);
        ring.remove(i);
    }
    out.push([ring[0], ring[1], ring[2]]);
    out
}

/// Flat shapes of a letter: points and triangles, in units of the font.
type Shape = (Vec<P>, Vec<Vec<usize>>, Vec<[usize; 3]>);

fn shapes(g: &Glyph, steps: usize) -> Vec<Shape> {
    let mut outer: Vec<(Vec<P>, Vec<Vec<P>>)> = Vec::new();
    let mut inner = Vec::new();
    for k in &g.contours {
        let mut p = flatten(k, steps);
        // The font draws outlines clockwise and holes the other way round.
        let a = area(&p);
        p.reverse();
        if a < 0.0 { outer.push((p, Vec::new())) } else { inner.push(p) }
    }
    for h in inner {
        // The smallest outline around it, as in a ring inside a ring.
        let around = outer.iter_mut().filter(|o| inside(h[0], &o.0)).min_by(|a, b| area(&a.0).total_cmp(&area(&b.0)));
        if let Some(o) = around {
            o.1.push(h);
        }
    }
    outer
        .into_iter()
        .map(|(o, holes)| {
            let tris = fill(&o, &holes);
            let mut loops = vec![(0..o.len()).collect::<Vec<_>>()];
            let mut points = o;
            for h in holes {
                loops.push((points.len()..points.len() + h.len()).collect());
                points.extend(h);
            }
            (points, loops, tris)
        })
        .collect()
}

/// Closed letters that face +Z. The first line stands on y = 0; `\n` starts a new one.
pub fn text(s: &str, o: &TextOptions, color: Rgb) -> Result<Mesh, String> {
    if !(o.size > 0.0 && o.depth > 0.0 && o.size.is_finite() && o.depth.is_finite()) {
        return Err("text: size and depth must be positive".into());
    }
    if !(1..=16).contains(&o.steps) || ![o.align, o.line, o.spacing].iter().all(|x| x.is_finite()) {
        return Err("text: steps must be 1 to 16, and align, line and spacing numbers".into());
    }
    if s.chars().count() > MAX_LETTERS {
        return Err(format!("text: at most {MAX_LETTERS} letters"));
    }
    let font = font();
    let unknown: String = s.chars().filter(|c| *c != '\n' && !font.contains_key(c)).collect();
    if !unknown.is_empty() {
        return Err(format!("text: the font has no \"{unknown}\"; it covers Latin letters, digits and common signs"));
    }
    let k = o.size / CAPITAL;
    let mut made: HashMap<char, Vec<Shape>> = HashMap::new();
    let (mut v, mut f): (Vec<Vec3>, Vec<[u32; 3]>) = (Vec::new(), Vec::new());
    for (row, line) in s.split('\n').enumerate() {
        let gap = o.spacing * CAPITAL;
        let width = line.chars().map(|c| font[&c].advance + gap).sum::<f64>() - if line.is_empty() { 0.0 } else { gap };
        let (mut x, y) = (-width * o.align, -(row as f64) * o.line * CAPITAL);
        for c in line.chars() {
            for (points, loops, tris) in made.entry(c).or_insert_with(|| shapes(&font[&c], o.steps)).iter() {
                let (first, n) = (v.len() as u32, points.len() as u32);
                for z in [o.depth / 2.0, -o.depth / 2.0] {
                    v.extend(points.iter().map(|p| Vec3::new((p[0] + x) * k, (p[1] + y) * k, z)));
                }
                for t in tris {
                    let [a, b, c] = t.map(|i| first + i as u32);
                    f.push([a, b, c]);
                    f.push([a + n, c + n, b + n]);
                }
                for l in loops {
                    for i in 0..l.len() {
                        let (a, b) = (first + l[i] as u32, first + l[(i + 1) % l.len()] as u32);
                        f.push([a, a + n, b + n]);
                        f.push([a, b + n, b]);
                    }
                }
            }
            x += font[&c].advance + gap;
        }
    }
    if f.is_empty() {
        return Err("text: nothing to write".into());
    }
    Ok(Mesh::new(v, f, color))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Six times the volume: positive only when a closed surface faces outward.
    fn volume(m: &Mesh) -> f64 {
        m.f.iter().map(|t| t.map(|i| m.v[i as usize])).map(|[a, b, c]| a.dot(b.cross(c))).sum::<f64>() / 6.0
    }

    #[test]
    fn every_letter_is_a_closed_solid_of_its_own_area() {
        let o = TextOptions { size: 1490.0, depth: 1.0, steps: 3, ..Default::default() };
        for (c, g) in font() {
            if g.contours.is_empty() {
                continue;
            }
            let m = text(&c.to_string(), &o, [1.0; 3]).unwrap();
            let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
            for t in &m.f {
                for i in 0..3 {
                    let (a, b) = (t[i], t[(i + 1) % 3]);
                    *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
                }
            }
            assert!(edges.values().all(|n| *n == 0), "{c}: open");
            // Outlines are clockwise, holes are not: the sum is the area of the ink.
            let ink = -g.contours.iter().map(|k| area(&flatten(k, 3))).sum::<f64>();
            assert!((volume(&m) - ink).abs() < ink * 1e-6, "{c}: {} instead of {ink}", volume(&m));
            // Triangles that overlap would add up to more than the ink.
            let front: f64 = m.f.iter().map(|t| t.map(|i| m.v[i as usize]))
                .filter(|t| t.iter().all(|p| p.z > 0.0))
                .map(|[a, b, c]| (b - a).cross(c - a).length() / 2.0).sum();
            assert!((front - ink).abs() < ink * 1e-6, "{c}: front {front} instead of {ink}");
        }
    }

    #[test]
    fn lines_size_and_alignment() {
        let o = TextOptions { size: 0.5, depth: 0.1, ..Default::default() };
        let bounds = |m: &Mesh| m.v.iter().fold((m.v[0], m.v[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        let (lo, hi) = bounds(&text("H", &o, [1.0; 3]).unwrap());
        assert!(lo.y.abs() < 1e-9 && (hi.y - 0.5).abs() < 1e-9 && (hi.z - 0.05).abs() < 1e-9);
        assert!((lo.x + hi.x).abs() < 1e-3, "centered");
        let (lo, _) = bounds(&text("H", &TextOptions { align: 0.0, ..o }, [1.0; 3]).unwrap());
        assert!(lo.x >= 0.0);
        let (lo, _) = bounds(&text("H\nH", &o, [1.0; 3]).unwrap());
        assert!((lo.y + 0.8).abs() < 1e-9);
        assert_eq!(text("Ação é ñ ß", &o, [1.0; 3]).map(|m| m.is_empty()), Ok(false));
        assert!(text("日", &o, [1.0; 3]).unwrap_err().contains('日'));
        assert!(text(" ", &o, [1.0; 3]).is_err());
    }
}
