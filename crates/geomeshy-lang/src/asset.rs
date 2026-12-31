//! Script API for game asset objects (`object(...)`): parts with named materials.
//!
//! Objects are shared handles, so a helper `fn wheel(o, x) { o.lathe(...) }` changes the
//! caller's object. Angles are degrees, sizes meters, colors sRGB.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use geomeshy_validation::likeness::{drawing_of, Drawing};
use geomeshy_asset::{self as asset, Ball, Baked, Colors, Facing, Material, Object, Place};
use geomeshy_core::{Axis, Mat3, Rgb, Rng, Vec3};
use geomeshy_mesh::sewing::{Draped, SheetOptions};
use geomeshy_mesh::Mesh;
use rhai::{Array, Dynamic, Engine, EvalAltResult, FnPtr, Map, NativeCallContext, INT};
use serde_json::Value;

use crate::api::{num, pt, rgb};
use crate::help::nearest;

type Res<T> = Result<T, Box<EvalAltResult>>;
pub type Handle = Rc<RefCell<Object>>;

/// Objects and materials of an asset model.
#[derive(Clone, Debug)]
pub struct Asset {
    pub objects: Vec<Baked>,
    pub materials: Vec<Material>,
}

impl Asset {
    pub fn glb(&self) -> Vec<u8> {
        asset::to_glb(&self.objects, &self.materials)
    }
    /// One preview mesh per object, at its own origin.
    pub fn previews(&self) -> Vec<(String, Mesh)> {
        self.objects
            .iter()
            .map(|o| (o.name.clone(), asset::preview(std::slice::from_ref(o), &self.materials)))
            .collect()
    }
    /// Every object at its node position, as exported.
    pub fn assembled(&self) -> Mesh {
        asset::assembled(&self.objects, &self.materials)
    }
    /// Like `assembled`, carrying the finished shading; for the toon renderer.
    pub(crate) fn shaded_with_source(&self) -> (Mesh, Vec<(usize, u32)>) {
        asset::shaded_with_source(&self.objects, &self.materials)
    }
    pub fn shaded(&self) -> Mesh {
        asset::shaded(&self.objects, &self.materials)
    }
    /// Per-object numbers, plus warnings for defects that previews hide.
    pub fn report(&self) -> (Value, Vec<String>) {
        let mut warnings = Vec::new();
        let r3 = |v: Vec3| v.to_array().map(|x| (x * 1000.0).round() / 1000.0);
        let objects: serde_json::Map<String, Value> = self
            .objects
            .iter()
            .map(|o| {
                let (a, (lo, hi)) = (o.audit(), o.bounds());
                if !a.inverted.is_empty() {
                    warnings.push(format!(
                        "{}: {} closed part(s) face inward ({}); add flip: true to them",
                        o.name, a.inverted.len(), a.inverted.join(", ")
                    ));
                }
                let used: Vec<&String> = o.mats.iter().enumerate()
                    .filter(|(i, _)| o.mat.iter().any(|m| *m as usize == *i)).map(|(_, m)| m).collect();
                (o.name.clone(), serde_json::json!({"triangles": a.triangles, "materials": used,
                    "min": r3(lo), "max": r3(hi), "open_edges": a.open_edges, "hidden_removed": o.removed}))
            })
            .collect();
        (Value::Object(objects), warnings)
    }
}

fn err<T>(m: impl Into<String>) -> Res<T> {
    Err(m.into().into())
}
fn ok<T>(r: Result<T, String>) -> Res<T> {
    r.map_err(|e| e.into())
}

/// The message of an error raised here, without Rhai's prefix.
fn reason(e: EvalAltResult) -> String {
    match e {
        EvalAltResult::ErrorRuntime(d, _) => d.to_string(),
        e => e.to_string(),
    }
}

/// Option map with every accepted key declared up front.
struct Opts<'a> {
    what: &'static str,
    map: &'a Map,
}

/// Accepted by every part.
pub(crate) const COMMON: [&str; 6] = ["at", "rot", "color", "colors", "flat", "flip"];

impl<'a> Opts<'a> {
    fn new(what: &'static str, map: &'a Map, extra: &[&str]) -> Res<Opts<'a>> {
        let all: Vec<&str> = extra.iter().chain(&COMMON).copied().collect();
        Self::only(what, map, &all)
    }
    fn only(what: &'static str, map: &'a Map, all: &[&str]) -> Res<Opts<'a>> {
        for k in map.keys() {
            if !all.contains(&k.as_str()) {
                let hint = nearest(k, all.iter().copied())
                    .map_or(String::new(), |n| format!(" (did you mean \"{n}\"?)"));
                return err(format!(
                    "{what}: unknown option \"{k}\"{hint}; options: {}",
                    all.join(", ")
                ));
            }
        }
        Ok(Opts { what, map })
    }
    fn get(&self, k: &str) -> Option<&Dynamic> {
        self.map.get(k).filter(|d| !d.is_unit())
    }
    fn with<T>(&self, k: &str, default: T, f: impl Fn(&Dynamic) -> Res<T>) -> Res<T> {
        match self.get(k) {
            None => Ok(default),
            Some(d) => f(d).map_err(|e| {
                format!("{}: option {k}: {}", self.what, reason(*e)).into()
            }),
        }
    }
    fn num(&self, k: &str, default: f64) -> Res<f64> {
        self.with(k, default, num)
    }
    fn count(&self, k: &str, default: usize) -> Res<usize> {
        self.with(k, default, whole)
    }
    fn flag(&self, k: &str, default: bool) -> Res<bool> {
        self.with(k, default, |d| {
            d.as_bool().or_else(|t| err(format!("expected true or false, got {t}")))
        })
    }
    fn color(&self) -> Res<Rgb> {
        self.with("color", [1.0; 3], rgb)
    }
    fn colors(&self) -> Res<Colors> {
        let one = Colors::One(self.color()?);
        self.with("colors", one, |d| {
            let a = d.read_lock::<Array>().ok_or("expected a list of colors")?;
            Ok(Colors::Each(a.iter().map(rgb).collect::<Res<_>>()?))
        })
    }
    fn facing(&self) -> Res<Facing> {
        let mut facing = Facing::Keep;
        for (k, f) in [("away", Facing::AwayFrom as fn(Vec3) -> Facing), ("toward", Facing::Toward), ("along", Facing::Along)] {
            facing = self.with(k, facing, |d| Ok(f(pt(d)?)))?;
        }
        Ok(facing)
    }
    fn place(&self, at: Vec3) -> Res<Place> {
        Ok(Place {
            at: self.with("at", at, pt)?,
            rot: self.with("rot", Mat3::IDENTITY, rotation)?,
            flat: self.flag("flat", false)?,
            flip: self.flag("flip", false)?,
        })
    }
}

fn whole(d: &Dynamic) -> Res<usize> {
    let x = num(d)?;
    if x < 0.0 || x.fract() != 0.0 || x > 1e9 {
        return err(format!("expected a whole number, got {x}"));
    }
    Ok(x as usize)
}

/// `rot(x, y, z)` or `[x, y, z]` in degrees.
fn rotation(d: &Dynamic) -> Res<Mat3> {
    if let Some(m) = d.clone().try_cast::<Mat3>() {
        return Ok(m);
    }
    let p = pt(d).map_err(|_| "expected rot(x, y, z) or [x, y, z] degrees")?;
    Ok(asset::rot(p.x, p.y, p.z))
}

fn list<T>(d: &Dynamic, what: &str, f: impl Fn(&Dynamic) -> Res<T>) -> Res<Vec<T>> {
    let a = d
        .read_lock::<Array>()
        .ok_or_else(|| format!("{what}: expected a list, got {}", d.type_name()))?;
    a.iter().map(f).collect()
}

fn pair(d: &Dynamic) -> Res<(f64, f64)> {
    let two = d.read_lock::<Array>().filter(|a| a.len() == 2);
    match two {
        Some(a) => Ok((num(&a[0])?, num(&a[1])?)),
        None => err(format!("expected [a, b], got {}", d.type_name())),
    }
}

fn radii(d: &Dynamic) -> Res<Vec<f64>> {
    match num(d) {
        Ok(r) => Ok(vec![r]),
        Err(_) => list(d, "radius", num),
    }
}

/// Parts with enough vertices for a color that changes along them.
const PAINTED: [&str; 9] = ["lathe", "tube", "sweep", "rings", "strap", "sheet", "plate", "raw", "grid"];

/// Marks the vertices that wait for the color function; a lining keeps its own color.
const UNPAINTED: Rgb = [0.123_456_789, 0.987_654_321, 0.192_837_465];

/// Take `color: |position, normal| color` out of the options of a part.
fn color_function(name: &str, mut options: Map) -> Res<(Map, Option<FnPtr>)> {
    let f = options.get("color").and_then(|d| d.clone().try_cast::<FnPtr>()).filter(|_| PAINTED.contains(&name));
    if f.is_some() {
        if options.get("colors").is_some_and(|d| !d.is_unit()) {
            return err(format!("{name}: give color or colors, not both"));
        }
        let mark = UNPAINTED.iter().map(|x| Dynamic::from_float(*x)).collect::<Array>();
        options.insert("color".into(), mark.into());
    }
    Ok((options, f))
}

/// Color the vertices added since `first`. Like `mesh`, the function sees the part before `at` and `rot`.
fn paint(ctx: &NativeCallContext, name: &'static str, o: &Handle, first: usize, options: &Map, f: &FnPtr) -> Res<()> {
    let place = Opts { what: name, map: options }.place(Vec3::ZERO)?;
    let r = &place.rot.0;
    let back = |p: Vec3| Vec3::from_fn(|i| r[0][i] * p.x + r[1][i] * p.y + r[2][i] * p.z);
    // The function may read the object, so it is not held borrowed while the function runs.
    let (points, normals, waiting) = {
        let o = o.borrow();
        let mut normals = vec![Vec3::ZERO; o.v.len() - first];
        for face in o.f.iter().filter(|f| f.v.iter().all(|i| *i as usize >= first)) {
            let at = |k: usize| o.v[face.v[k % face.v.len()] as usize];
            let n = (1..face.v.len() - 1).fold(Vec3::ZERO, |n, k| n + (at(k) - at(0)).cross(at(k + 1) - at(0)));
            for i in &face.v {
                normals[*i as usize - first] = normals[*i as usize - first] + n;
            }
        }
        let waiting: Vec<bool> = o.c[first..].iter().map(|c| *c == UNPAINTED).collect();
        (o.v[first..].to_vec(), normals, waiting)
    };
    for i in (0..points.len()).filter(|i| waiting[*i]) {
        let n = if normals[i].length() > 0.0 { back(normals[i]).normalize() } else { Vec3::ZERO };
        let c = f.call_within_context::<Dynamic>(ctx, (back(points[i] - place.at), n))?;
        let c = rgb(&c).map_err(|e| format!("{name}: option color: the function must return a color: {}", reason(*e)))?;
        if let Some(x) = o.borrow_mut().c.get_mut(first + i) {
            *x = c.map(|x| x.clamp(0.0, 1.0));
        }
    }
    Ok(())
}

pub fn register_asset(e: &mut Engine) {
    // `geomeshy vary` replaces this one to try other values.
    e.register_fn("vary", |_name: &str, value: Dynamic| value);
    e.register_type_with_name::<Mat3>("Rot");
    e.register_fn("rot", |x: Dynamic, y: Dynamic, z: Dynamic| -> Res<Mat3> {
        Ok(asset::rot(num(&x)?, num(&y)?, num(&z)?))
    });
    e.register_fn("*", |r: Mat3, p: Vec3| r.mul_vec(p));
    e.register_fn("*", |r: Mat3, p: Array| -> Res<Vec3> {
        Ok(r.mul_vec(pt(&Dynamic::from_array(p))?))
    });
    e.register_fn("*", |a: Mat3, b: Mat3| a.mul_mat(&b));

    // One seeded stream for the whole script, usable inside functions.
    let rng = Rc::new(RefCell::new(Rng::new(0)));
    let r = rng.clone();
    e.register_fn("random_seed", move |seed: INT| {
        *r.borrow_mut() = Rng::new(seed as u64);
    });
    let r = rng.clone();
    e.register_fn("random", move |lo: Dynamic, hi: Dynamic| -> Res<f64> {
        Ok(r.borrow_mut().range(num(&lo)?, num(&hi)?))
    });
    let r = rng;
    e.register_fn("random_pick", move |items: Array| -> Res<Dynamic> {
        if items.is_empty() {
            return err("random_pick: the list is empty");
        }
        let i = r.borrow_mut().below(items.len() as u64) as usize;
        Ok(items[i].clone())
    });
    // Whole numbers divide to whole numbers in Rhai (1 / 4 == 0); this never does.
    e.register_fn("frac", |a: Dynamic, b: Dynamic| -> Res<f64> {
        Ok(num(&a)? / num(&b)?)
    });
    e.register_fn("shade", |color: Dynamic, k: Dynamic| -> Res<Dynamic> {
        let k = num(&k)?;
        Ok(rgb(&color)?
            .iter()
            .map(|x| Dynamic::from_float((x * k).clamp(0.0, 1.0)))
            .collect::<Array>()
            .into())
    });
    e.register_fn("perlin3", |p: Dynamic| -> Res<f64> {
        Ok(geomeshy_asset::noise::perlin(pt(&p)?))
    });
    e.register_fn("voronoi3", |p: Dynamic| -> Res<Map> {
        let c = geomeshy_asset::noise::voronoi(pt(&p)?);
        Ok(Map::from([
            ("d1".into(), Dynamic::from_float(c.d1)),
            ("d2".into(), Dynamic::from_float(c.d2)),
            ("cell".into(), Dynamic::from(c.cell)),
        ]))
    });

    // Rotation that turns local Y to `up` and local Z toward `front`: places a part on a surface.
    e.register_fn("facing", |up: Dynamic, front: Dynamic| -> Res<Mat3> { ok(asset::facing(pt(&up)?, pt(&front)?)) });
    e.register_fn("smooth_path", |points: Dynamic, passes: INT| -> Res<Array> {
        let p = list(&points, "smooth_path", pt)?;
        Ok(asset::smooth_path(&p, passes.clamp(0, 1000) as usize).into_iter().map(Dynamic::from).collect())
    });
    // Reads a flat view of a reference in pixels. view: front, back or side (seen from +X).
    // options may also be the whole const REFERENCE of geomeshy likeness.
    e.register_type_with_name::<Drawing>("Drawing");
    e.register_fn("drawing", |view: &str, options: Map| -> Res<Drawing> {
        if options.contains_key("views") {
            return ok(drawing_of(&crate::to_json(&Dynamic::from(options))?, view));
        }
        let s = Opts::only("drawing", &options, &["center", "floor", "top", "height", "origin"])?;
        for k in ["center", "floor", "top", "height"] {
            if s.get(k).is_none() {
                return err(format!("drawing: needs {k}; center is the pixel column of the axis, floor and top are pixel rows, height is the meters between them"));
            }
        }
        ok(Drawing::new(view, s.num("center", 0.0)?, s.num("floor", 0.0)?, s.num("top", 0.0)?, s.num("height", 1.0)?, s.with("origin", Vec3::ZERO, pt)?))
    });
    e.register_fn("at", |d: &mut Drawing, x: Dynamic, y: Dynamic| -> Res<Vec3> { Ok(d.at(num(&x)?, num(&y)?, 0.0)) });
    // depth: the coordinate the view does not show, x for side and z for the others
    e.register_fn("at", |d: &mut Drawing, x: Dynamic, y: Dynamic, depth: Dynamic| -> Res<Vec3> {
        Ok(d.at(num(&x)?, num(&y)?, num(&depth)?))
    });
    e.register_fn("size", |d: &mut Drawing, pixels: Dynamic| -> Res<f64> { Ok(num(&pixels)? * d.scale) });
    e.register_type_with_name::<Handle>("Object");
    e.register_fn("object", |name: &str| -> Res<Handle> {
        Ok(Rc::new(RefCell::new(ok(Object::new(name))?)))
    });
    e.register_fn("copy", |o: &mut Handle, name: &str| -> Res<Handle> {
        let mut c = o.borrow().clone();
        c.name = ok(Object::new(name))?.name;
        Ok(Rc::new(RefCell::new(c)))
    });
    e.register_get("triangles", |o: &mut Handle| o.borrow().triangles() as INT);
    e.register_fn("bounds", |o: &mut Handle| -> Res<Array> {
        let (lo, hi) = o.borrow().bounds().ok_or("bounds: the object is empty")?;
        Ok(vec![Dynamic::from(lo), Dynamic::from(hi)])
    });

    macro_rules! part {
        ($name:literal, |$o:ident, $($a:ident: $t:ty),+; $opts:ident| $body:expr) => {
            e.register_fn($name, |$o: &mut Handle, $($a: $t),+| -> Res<()> {
                let $opts = &Map::new();
                $body
            });
            e.register_fn($name, |ctx: NativeCallContext, $o: &mut Handle, $($a: $t),+, options: Map| -> Res<()> {
                let (options, color) = color_function($name, options)?;
                let first = $o.borrow().v.len();
                let done: Res<()> = {
                    let $opts = &options;
                    $body
                };
                done?;
                match color {
                    Some(f) => paint(&ctx, $name, $o, first, &options, &f),
                    None => Ok(()),
                }
            });
        };
    }
    part!("box", |o, center: Dynamic, size: Dynamic, material: &str; m| {
        let s = Opts::new("box", m, &["bevel", "jitter", "taper"])?;
        let (bevel, jitter, taper) = (s.num("bevel", 0.0)?, s.num("jitter", 0.0)?, s.num("taper", 1.0)?);
        ok(o.borrow_mut().cuboid(pt(&size)?, material, s.color()?, bevel, jitter, taper, &s.place(pt(&center)?)?))
    });
    part!("lathe", |o, profile: Dynamic, material: &str; m| {
        let s = Opts::new("lathe", m, &["segs", "wobble"])?;
        ok(o.borrow_mut().lathe(&list(&profile, "lathe", pair)?, material, &s.colors()?, s.count("segs", 20)?,
            s.num("wobble", 0.0)?, &s.place(Vec3::ZERO)?))
    });
    part!("tube", |o, points: Dynamic, radius: Dynamic, material: &str; m| {
        let s = Opts::new("tube", m, &["segs", "cap"])?;
        ok(o.borrow_mut().tube(&list(&points, "tube", pt)?, &radii(&radius)?, material, &s.colors()?,
            s.count("segs", 8)?, s.flag("cap", true)?, &s.place(Vec3::ZERO)?))
    });
    // Skin over a path. sizes: half widths [side, front], one or one per point; front: direction
    // the second one looks to; square below 1 makes it boxier.
    part!("sweep", |o, path: Dynamic, sizes: Dynamic, material: &str; m| {
        let s = Opts::new("sweep", m, &["front", "segs", "square", "cap"])?;
        let sizes = pair(&sizes).map(|p| vec![p]).or_else(|_| list(&sizes, "sweep sizes", pair))
            .map_err(|e| format!("sweep: sizes are half widths, one [side, front] or a list with one [side, front] per point; {}", reason(*e)))?;
        ok(o.borrow_mut().sweep(&list(&path, "sweep", pt)?, &sizes, material, &s.colors()?, s.with("front", Vec3::Z, pt)?,
            s.count("segs", 14)?, s.num("square", 1.0)?, s.flag("cap", true)?, &s.place(Vec3::ZERO)?))
    });
    // Closed tube through rings of points; colors: one, one per ring or one per point.
    part!("rings", |o, rows: Dynamic, material: &str; m| {
        let s = Opts::new("rings", m, &["cap"])?;
        ok(o.borrow_mut().rings(&list(&rows, "rings", |r| list(r, "ring", pt))?, material, &s.colors()?, s.flag("cap", true)?,
            &s.place(Vec3::ZERO)?))
    });
    // Belt or band lying on a surface; path and normals as section() gives them.
    part!("strap", |o, path: Dynamic, normals: Dynamic, width: Dynamic, thickness: Dynamic, material: &str; m| {
        let s = Opts::new("strap", m, &["gap", "closed"])?;
        let normals = pt(&normals).map(|n| vec![n]).or_else(|_| list(&normals, "strap normals", pt))?;
        ok(o.borrow_mut().strap(&list(&path, "strap", pt)?, &normals, num(&width)?, num(&thickness)?, material, &s.colors()?,
            s.num("gap", 0.0)?, s.flag("closed", false)?, &s.place(Vec3::ZERO)?))
    });
    // Armor plate or stiff leather: rows of its outer face; away, toward or along say which side that is.
    part!("sheet", |o, rows: Dynamic, thickness: Dynamic, material: &str; m| {
        let s = Opts::new("sheet", m, &["away", "toward", "along", "lining"])?;
        ok(o.borrow_mut().sheet(&list(&rows, "sheet", |r| list(r, "sheet row", pt))?, num(&thickness)?, material, &s.colors()?,
            s.with("lining", None, |d| rgb(d).map(Some))?, s.facing()?, &s.place(Vec3::ZERO)?))
    });
    part!("plate", |o, outline: Dynamic, depth: Dynamic, material: &str; m| {
        let s = Opts::new("plate", m, &["bevel"])?;
        let p: Vec<[f64; 2]> = list(&outline, "plate", pair)?.into_iter().map(|(a, b)| [a, b]).collect();
        ok(o.borrow_mut().plate(&p, num(&depth)?, s.num("bevel", 0.0)?, material, s.color()?, &s.place(Vec3::ZERO)?))
    });
    part!("crystal", |o, base: Dynamic, radius: Dynamic, height: Dynamic, material: &str; m| {
        let s = Opts::new("crystal", m, &["sides"])?;
        ok(o.borrow_mut().crystal(num(&radius)?, num(&height)?, material, s.color()?, s.count("sides", 6)?,
            &s.place(pt(&base)?)?))
    });
    part!("feather", |o, base: Dynamic, dir: Dynamic, up: Dynamic, length: Dynamic, width: Dynamic, material: &str; m| {
        let s = Opts::new("feather", m, &["to", "tip", "droop", "camber", "steps"])?;
        let c0 = s.color()?;
        ok(o.borrow_mut().feather(pt(&dir)?, pt(&up)?, num(&length)?, num(&width)?, material, c0,
            s.with("to", c0, rgb)?, s.with("tip", None, |d| rgb(d).map(Some))?, s.num("droop", 0.08)?,
            s.num("camber", 0.12)?, s.count("steps", 5)?, &s.place(pt(&base)?)?))
    });
    part!("raw", |o, vertices: Dynamic, faces: Dynamic, material: &str; m| {
        let s = Opts::new("raw", m, &[])?;
        let f = list(&faces, "raw faces", |f| list(f, "raw face", |i| Ok(whole(i)? as u32)))?;
        ok(o.borrow_mut().raw(&list(&vertices, "raw", pt)?, &f, material, &s.colors()?, &s.place(Vec3::ZERO)?))
    });
    part!("grid", |o, rows: Dynamic, material: &str; m| {
        let s = Opts::new("grid", m, &["away", "toward", "along"])?;
        ok(o.borrow_mut().grid(&list(&rows, "grid", |r| list(r, "grid row", pt))?, material, &s.colors()?, s.facing()?,
            &s.place(Vec3::ZERO)?))
    });
    e.register_fn("mesh", |o: &mut Handle, mesh: Mesh, material: &str| -> Res<()> {
        ok(o.borrow_mut().mesh(&mesh, material, None, &Place::default()))
    });
    // color: one color or |position, normal| color
    e.register_fn(
        "mesh",
        |ctx: NativeCallContext, o: &mut Handle, mesh: Mesh, material: &str, options: Map| -> Res<()> {
            let s = Opts::new("mesh", &options, &[])?;
            let place = s.place(Vec3::ZERO)?;
            let mut paint = |p: Vec3, n: Vec3| -> Result<Rgb, String> {
                match s.get("color").and_then(|d| d.clone().try_cast::<FnPtr>()) {
                    Some(f) => f
                        .call_within_context::<Dynamic>(&ctx, (p, n))
                        .and_then(|c| rgb(&c))
                        .map_err(|e| e.to_string()),
                    None => s.color().map_err(|e| e.to_string()),
                }
            };
            let color: Option<&mut dyn FnMut(Vec3, Vec3) -> Result<Rgb, String>> =
                if s.get("color").is_some() { Some(&mut paint) } else { None };
            // The callback may read the object, so do not hold it borrowed meanwhile.
            let mut part = ok(Object::new("part"))?;
            ok(part.mesh(&mesh, material, color, &place))?;
            ok(o.borrow_mut().add(&part, Vec3::ZERO, &Mat3::IDENTITY))
        },
    );
    // Sewn clothes: pieces is a list of names, [] for all. color: one color or |piece, a, b, band|
    // on the pattern; band: |piece, a, b| number, crisp color borders at whole values.
    e.register_fn(
        "cloth",
        |ctx: NativeCallContext, o: &mut Handle, worn: Draped, pieces: Array, material: Dynamic, options: Map| -> Res<()> {
            let s = Opts::only("cloth", &options, &["thickness", "refine", "color", "band", "lining"])?;
            // One material, or one per band; the last one serves the bands after it.
            let materials: Vec<String> = match material.read_lock::<Array>() {
                Some(a) => a.iter().map(|m| Ok(m.clone().into_string()?)).collect::<Res<_>>()?,
                None => vec![material.clone().into_string()?],
            };
            if materials.is_empty() {
                return err("cloth: give at least one material");
            }
            let names = pieces.into_iter().map(|p| Ok(p.into_string()?)).collect::<Res<Vec<_>>>()?;
            let shape = SheetOptions { thickness: s.num("thickness", 0.002)?, refine: s.count("refine", 1)? };
            let call = |f: &FnPtr, name: &str, q: [f64; 2], band: Option<i64>| -> Res<Dynamic> {
                match band {
                    Some(b) => f.call_within_context(&ctx, (name.to_string(), q[0], q[1], b)),
                    None => f.call_within_context(&ctx, (name.to_string(), q[0], q[1])),
                }
            };
            let paint = s.get("color").and_then(|d| d.clone().try_cast::<FnPtr>());
            let flat = if paint.is_none() { s.with("color", [1.0; 3], rgb)? } else { [1.0; 3] };
            let lining = s.with("lining", None, |d| rgb(d).map(Some))?;
            let band = s.get("band").map(|d| d.clone().try_cast::<FnPtr>().ok_or("cloth: band must be a function"));
            let band = match band {
                Some(f) => Some(f?),
                None => None,
            };
            let bands = std::cell::RefCell::new(Vec::new());
            let sheet = worn.sheet::<Rgb, Box<EvalAltResult>>(
                &names,
                &shape,
                band.as_ref().map(|f| move |n: &str, q: [f64; 2]| num(&call(f, n, q, None)?)),
                |n, q, b, outside| {
                    bands.borrow_mut().push(b);
                    match (&paint, lining) {
                        (_, Some(c)) if !outside => Ok(c),
                        (Some(f), _) => rgb(&call(f, n, q, Some(b))?),
                        _ => Ok(flat),
                    }
                },
            )?;
            let bands = bands.into_inner();
            for (k, material) in materials.iter().enumerate() {
                // A vertex belongs to one band only.
                let mine = |t: &[u32; 3]| bands[t[0] as usize].clamp(0, materials.len() as i64 - 1) as usize == k;
                let (mut ids, mut v, mut faces, mut colors) = (HashMap::new(), Vec::new(), Vec::new(), Vec::new());
                for t in sheet.f.iter().filter(|t| mine(t)) {
                    faces.push(
                        t.iter()
                            .map(|p| {
                                *ids.entry(*p).or_insert_with(|| {
                                    v.push(sheet.v[*p as usize]);
                                    colors.push(sheet.c[*p as usize]);
                                    v.len() as u32 - 1
                                })
                            })
                            .collect::<Vec<u32>>(),
                    );
                }
                if !faces.is_empty() {
                    ok(o.borrow_mut().raw(&v, &faces, material, &Colors::Each(colors), &Place::default()))?;
                }
            }
            Ok(())
        },
    );
    // Instance another object; scale may be negative to mirror.
    fn add(o: &mut Handle, other: Handle, m: &Map) -> Res<()> {
        let s = Opts::only("add", m, &["at", "rot", "scale"])?;
        let scale = s.with("scale", Vec3::splat(1.0), |d| match num(d) {
            Ok(k) => Ok(Vec3::splat(k)),
            Err(_) => pt(d),
        })?;
        let linear = s.with("rot", Mat3::IDENTITY, rotation)?.mul_mat(&Mat3::scale(scale));
        let source = other.borrow().clone();
        ok(o.borrow_mut().add(&source, s.with("at", Vec3::ZERO, pt)?, &linear))
    }
    e.register_fn("add", |o: &mut Handle, other: Handle| add(o, other, &Map::new()));
    e.register_fn("add", |o: &mut Handle, other: Handle, options: Map| add(o, other, &options));
    // Where this node sits in the exported scene. Model the piece around its own pivot.
    e.register_fn("place", |o: &mut Handle, position: Dynamic| -> Res<Handle> {
        o.borrow_mut().place = pt(&position)?;
        Ok(o.clone())
    });
    // Mirrored copy of everything added so far, across the plane axis = 0.
    e.register_fn("mirror", |o: &mut Handle, axis: &str| -> Res<()> {
        let k = match axis {
            "x" => Axis::X,
            "y" => Axis::Y,
            "z" => Axis::Z,
            _ => return err("mirror: axis must be \"x\", \"y\" or \"z\""),
        } as usize;
        let s = Vec3::from_fn(|a| if a == k { -1.0 } else { 1.0 });
        let source = o.borrow().clone();
        ok(o.borrow_mut().add(&source, Vec3::ZERO, &Mat3::scale(s)))
    });
    // Remove what lies on the side the normal points to.
    e.register_fn("cut", |o: &mut Handle, point: Dynamic, normal: Dynamic| -> Res<()> {
        ok(o.borrow_mut().cut(pt(&point)?, pt(&normal)?))
    });
    e.register_fn("finish", |o: &mut Handle, options: Map| -> Res<Handle> {
        let s = Opts::only("finish", &options, &["ao", "ao_distance", "rays", "sharp_angle", "ground", "ao_scale"])?;
        {
            let f = &mut o.borrow_mut().finish;
            f.ao = s.num("ao", f.ao)?;
            f.ao_distance = s.num("ao_distance", f.ao_distance)?;
            f.rays = s.count("rays", f.rays)?;
            f.sharp_angle = s.num("sharp_angle", f.sharp_angle)?;
            f.ground = s.with("ground", None, |d| num(d).map(Some))?;
            f.ao_scale = s.with("ao_scale", Vec::new(), |d| {
                let m = d.read_lock::<Map>().ok_or("expected #{ material: factor }")?;
                m.iter().map(|(k, v)| Ok((k.to_string(), num(v)?))).collect()
            })?;
            if !(0.0..=1.0).contains(&f.ao) || f.ao_distance.is_nan() || f.ao_distance <= 0.0 || f.rays > 512 {
                return err("finish: ao must be 0..1, ao_distance positive, rays at most 512");
            }
        }
        Ok(o.clone())
    });
    // Drop triangles nobody can see once the object is finished, whatever is added later.
    e.register_fn("remove_hidden", |o: &mut Handle| -> Res<Handle> {
        o.borrow_mut().finish.hidden = Some(Default::default());
        Ok(o.clone())
    });
    e.register_fn("remove_hidden", |o: &mut Handle, options: Map| -> Res<Handle> {
        o.borrow_mut().finish.hidden = Some(crate::api::hidden_options(options)?);
        Ok(o.clone())
    });
    // balls: [center, radii] or [center, radii, rot]
    e.register_fn("blob", |balls: Array, voxel: Dynamic, options: Map| -> Res<Mesh> {
        let s = Opts::only("blob", &options, &["smooth", "triangles"])?;
        let balls = balls
            .iter()
            .map(|b| {
                let b = b.read_lock::<Array>().ok_or("blob: each ball is [center, radii] or [center, radii, rot]")?;
                if !(2..=3).contains(&b.len()) {
                    return err("blob: each ball is [center, radii] or [center, radii, rot]");
                }
                Ok(Ball {
                    center: pt(&b[0])?,
                    radii: num(&b[1]).map(Vec3::splat).or_else(|_| pt(&b[1]))?,
                    rot: b.get(2).map_or(Ok(Mat3::IDENTITY), rotation)?,
                })
            })
            .collect::<Res<Vec<_>>>()?;
        ok(asset::blob(&balls, num(&voxel)?, s.count("smooth", 6)?, s.count("triangles", 1600)?))
    });
    // Mesh version of plate: 2D outline in XY, extruded along Z.
    e.register_fn("extrude", |outline: Array, depth: Dynamic, color: Dynamic| -> Res<Mesh> {
        let p: Vec<[f64; 2]> = outline.iter().map(|d| pair(d).map(|(a, b)| [a, b])).collect::<Res<_>>()?;
        let mut o = ok(Object::new("extrude"))?;
        ok(o.plate(&p, num(&depth)?, 0.0, "m", [1.0; 3], &Place::default()))?;
        o.finish.ao = 0.0;
        let b = ok(asset::bake(&o))?;
        Ok(Mesh::new(b.v, b.f, rgb(&color)?))
    });
}

/// What `build()` returned, when it is an asset.
pub(crate) fn objects(d: &Dynamic) -> Option<Result<Vec<Object>, String>> {
    if let Some(h) = d.clone().try_cast::<Handle>() {
        return Some(Ok(vec![h.borrow().clone()]));
    }
    let a = d.read_lock::<Array>()?;
    Some(
        a.iter()
            .map(|x| {
                x.clone()
                    .try_cast::<Handle>()
                    .map(|h| h.borrow().clone())
                    .ok_or_else(|| {
                        format!("build() list must contain only objects, got {}; use join([...]) for meshes", x.type_name())
                    })
            })
            .collect(),
    )
}

/// `MATERIALS` of an asset: name -> look. When present, it is the full list of
/// allowed names, so a typo cannot reach the engine.
pub(crate) fn finish(objects: Vec<Object>, materials: Option<&Value>) -> Result<Asset, String> {
    let mut looks = Vec::new();
    if let Some(m) = materials {
        let m = m.as_object().ok_or("MATERIALS must be a map: name -> #{ color, metallic, roughness, glow }")?;
        for (name, spec) in m {
            let mut look = Material::named(name);
            let spec = spec.as_object().ok_or_else(|| format!("MATERIALS.{name} must be a map"))?;
            for (k, v) in spec {
                let unit = || {
                    v.as_f64()
                        .filter(|x| (0.0..=1.0).contains(x))
                        .ok_or_else(|| format!("MATERIALS.{name}.{k} must be a number from 0 to 1"))
                };
                match k.as_str() {
                    "color" => {
                        look.color = match v {
                            Value::Number(n) if n.is_i64() => geomeshy_core::hx(n.as_i64().unwrap_or(0) as u32),
                            _ => serde_json::from_value(v.clone())
                                .map_err(|_| format!("MATERIALS.{name}.color must be 0xRRGGBB or [r, g, b]"))?,
                        }
                    }
                    "metallic" => look.metallic = unit()?,
                    "roughness" => look.roughness = unit()?,
                    "glow" => look.glow = unit()?,
                    "clear" => look.clear = unit()?,
                    "double_sided" | "painted" => {
                        let on = v.as_bool().ok_or_else(|| format!("MATERIALS.{name}.{k} must be true or false"))?;
                        *if k == "painted" { &mut look.painted } else { &mut look.double_sided } = on;
                    }
                    _ => {
                        return Err(format!(
                            "MATERIALS.{name}: unknown key \"{k}\"; keys: color, metallic, roughness, glow, clear, double_sided, painted"
                        ))
                    }
                }
            }
            looks.push(look);
        }
        for o in &objects {
            for used in &o.mats {
                if !looks.iter().any(|l| &l.name == used) {
                    let hint = nearest(used, looks.iter().map(|l| l.name.as_str()))
                        .map_or(String::new(), |n| format!(" (did you mean \"{n}\"?)"));
                    return Err(format!("object \"{}\" uses material \"{used}\", which is not in MATERIALS{hint}", o.name));
                }
            }
        }
    }
    Ok(Asset {
        objects: asset::bake_all(&objects)?,
        materials: looks,
    })
}
