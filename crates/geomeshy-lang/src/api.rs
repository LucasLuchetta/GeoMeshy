//! Script API: vectors, colors, primitives, mesh operations, SDF, noise, procedural
//! generators and checks. Numeric parameters accept integers and floats, points
//! accept `vec3(x, y, z)` or `[x, y, z]`, colors accept `[r, g, b]` (0..1) or `0xRRGGBB`.

use std::f64::consts::PI;

use rhai::{Array, Dynamic, Engine, EvalAltResult, FnPtr, Map, Module, NativeCallContext, INT};

use geomeshy_core::{camera, hx, mix, noise, Axis, Rgb, Rng, Vec3};
use geomeshy_mesh::{prims, Mesh, DEFAULT_COLOR};
use geomeshy_procedural::{arch, scenery};
use geomeshy_sdf::{self as sdf, MeshOptions, Part, Scene, Sdf};

type Res<T> = Result<T, Box<EvalAltResult>>;

fn err<T>(msg: impl Into<String>) -> Res<T> {
    Err(msg.into().into())
}

/// Integer or float as f64.
pub fn num(d: &Dynamic) -> Res<f64> {
    if let Ok(f) = d.as_float() {
        Ok(f)
    } else if let Ok(i) = d.as_int() {
        Ok(i as f64)
    } else {
        err(format!("expected a number, got {}", d.type_name()))
    }
}

fn count(d: &Dynamic, what: &str) -> Res<usize> {
    let x = num(d)?;
    if x < 0.0 || x.fract() != 0.0 {
        return err(format!("{what} must be a whole number >= 0"));
    }
    Ok(x as usize)
}

/// `vec3(...)` or `[x, y, z]`.
pub fn pt(d: &Dynamic) -> Res<Vec3> {
    if let Some(v) = d.clone().try_cast::<Vec3>() {
        return Ok(v);
    }
    if let Some(a) = d.read_lock::<Array>() {
        if a.len() == 3 {
            return Ok(Vec3::new(num(&a[0])?, num(&a[1])?, num(&a[2])?));
        }
    }
    err(format!(
        "expected a point: vec3(x, y, z) or [x, y, z], got {}",
        d.type_name()
    ))
}

/// `[r, g, b]` in 0..1 or `0xRRGGBB`.
pub fn rgb(d: &Dynamic) -> Res<Rgb> {
    if let Ok(i) = d.as_int() {
        return Ok(hx(i as u32));
    }
    if let Some(v) = d.clone().try_cast::<Vec3>() {
        return Ok(v.to_array());
    }
    if let Some(a) = d.read_lock::<Array>() {
        if a.len() == 3 {
            return Ok([num(&a[0])?, num(&a[1])?, num(&a[2])?]);
        }
    }
    err(format!(
        "expected a color: [r, g, b] or 0xRRGGBB, got {}",
        d.type_name()
    ))
}

fn color_dyn(c: Rgb) -> Dynamic {
    Dynamic::from_array(c.iter().map(|x| Dynamic::from_float(*x)).collect())
}

fn points(d: &Dynamic) -> Res<Vec<Vec3>> {
    let a = d.read_lock::<Array>().ok_or("expected a list of points")?;
    a.iter().map(pt).collect()
}

fn nums(d: &Dynamic) -> Res<Vec<f64>> {
    if let Ok(x) = num(d) {
        return Ok(vec![x]);
    }
    let a = d
        .read_lock::<Array>()
        .ok_or("expected a number or a list of numbers")?;
    a.iter().map(num).collect()
}

fn axis(s: &str) -> Res<Axis> {
    match s {
        "x" | "X" => Ok(Axis::X),
        "y" | "Y" => Ok(Axis::Y),
        "z" | "Z" => Ok(Axis::Z),
        _ => err(format!("axis must be \"x\", \"y\" or \"z\", got \"{s}\"")),
    }
}

fn pair_list(d: &Dynamic) -> Res<Vec<(f64, f64)>> {
    let a = d
        .read_lock::<Array>()
        .ok_or("expected a list of [a, b] pairs")?;
    a.iter()
        .map(|p| {
            let q = p.read_lock::<Array>().ok_or("expected [a, b]")?;
            if q.len() != 2 {
                return err("expected [a, b]");
            }
            Ok((num(&q[0])?, num(&q[1])?))
        })
        .collect()
}

fn get(o: &Map, k: &str) -> Option<Dynamic> {
    o.get(k).cloned().filter(|d| !d.is_unit())
}

fn call_bool(ctx: &NativeCallContext, f: &FnPtr, args: impl rhai::FuncArgs) -> Res<bool> {
    f.call_within_context::<bool>(ctx, args)
}

macro_rules! reg {
    ($e:ident, $name:expr, |$($a:ident),*| $body:expr) => {
        $e.register_fn($name, move |$($a: Dynamic),*| -> Res<_> { $body });
    };
}

fn register_scene(e: &mut Engine) {
    // reference camera: camera_fit([[x, y, z, px, py], ...], [width, height])
    reg!(e, "camera_fit", |marks, size| {
        let marks = marks
            .read_lock::<Array>()
            .ok_or("camera_fit: expected a list of marks")?;
        let pts = marks
            .iter()
            .map(|m| match nums(m)?.as_slice() {
                [x, y, z, u, v] => Ok(([*x, *y, *z], [*u, *v])),
                _ => err("camera_fit: each mark is [x, y, z, pixel_x, pixel_y]"),
            })
            .collect::<Res<Vec<_>>>()?;
        let size = match nums(&size)?.as_slice() {
            [w, h] => [*w, *h],
            _ => return err("camera_fit: the size is [width, height]"),
        };
        let (cam, error) = camera::fit(&pts, size).map_err(|x| x.to_string())?;
        let list =
            |v: &[f64]| Dynamic::from_array(v.iter().map(|x| Dynamic::from_float(*x)).collect());
        let mut m = Map::new();
        m.insert("pos".into(), list(&cam.pos));
        m.insert("center".into(), list(&cam.center));
        m.insert("image".into(), list(&size));
        for (k, v) in [
            ("yaw", cam.yaw),
            ("pitch", cam.pitch),
            ("roll", cam.roll),
            ("focal", cam.focal),
            ("error", error),
        ] {
            m.insert(k.into(), Dynamic::from_float(v));
        }
        Ok(m)
    });
    // pixels of the reference -> [[x, z], ...] on the ground
    reg!(e, "on_ground", |cam, pixels| {
        let m = cam
            .read_lock::<Map>()
            .ok_or("on_ground: first argument is a camera")?;
        let field = |k: &str| get(&m, k).ok_or_else(|| format!("on_ground: camera has no {k}"));
        let (pos, center) = (pt(&field("pos")?)?, nums(&field("center")?)?);
        if center.len() != 2 {
            return err("on_ground: camera center is [x, y]");
        }
        let c = camera::Camera {
            pos: pos.to_array(),
            yaw: num(&field("yaw")?)?,
            pitch: num(&field("pitch")?)?,
            roll: num(&field("roll")?)?,
            focal: num(&field("focal")?)?,
            center: [center[0], center[1]],
        };
        pair_list(&pixels)?
            .into_iter()
            .map(|(x, y)| {
                let g = c.ground(x, y)?;
                Ok(Dynamic::from_array(
                    g.iter().map(|v| Dynamic::from_float(*v)).collect(),
                ))
            })
            .collect::<Res<Array>>()
    });
}

fn register_math(e: &mut Engine) {
    e.register_type_with_name::<Vec3>("Vec3")
        .register_get_set("x", |v: &mut Vec3| v.x, |v: &mut Vec3, x: f64| v.x = x)
        .register_get_set("y", |v: &mut Vec3| v.y, |v: &mut Vec3, x: f64| v.y = x)
        .register_get_set("z", |v: &mut Vec3| v.z, |v: &mut Vec3, x: f64| v.z = x)
        .register_fn("to_string", |v: &mut Vec3| {
            format!("vec3({}, {}, {})", v.x, v.y, v.z)
        })
        .register_fn("to_debug", |v: &mut Vec3| {
            format!("vec3({}, {}, {})", v.x, v.y, v.z)
        })
        .register_fn("+", |a: Vec3, b: Vec3| a + b)
        .register_fn("-", |a: Vec3, b: Vec3| a - b)
        .register_fn("-", |a: Vec3| -a)
        .register_fn("*", |a: Vec3, b: Vec3| a.mul_elem(b))
        .register_fn("*", |a: Vec3, s: f64| a * s)
        .register_fn("*", |a: Vec3, s: INT| a * s as f64)
        .register_fn("*", |s: f64, a: Vec3| a * s)
        .register_fn("*", |s: INT, a: Vec3| a * s as f64)
        .register_fn("/", |a: Vec3, s: f64| a / s)
        .register_fn("/", |a: Vec3, s: INT| a / s as f64)
        .register_fn("==", |a: Vec3, b: Vec3| a == b)
        .register_fn("dot", |a: Vec3, b: Vec3| a.dot(b))
        .register_fn("cross", |a: Vec3, b: Vec3| a.cross(b))
        .register_fn("length", |a: Vec3| a.length())
        .register_fn("normalize", |a: Vec3| a.normalize())
        .register_fn("to_array", |a: Vec3| color_dyn(a.to_array()));
    reg!(e, "vec3", |x, y, z| Ok(Vec3::new(
        num(&x)?,
        num(&y)?,
        num(&z)?
    )));
    reg!(e, "vec3", |p| pt(&p));
    // points given as arrays mix with vectors
    e.register_fn("+", |a: Vec3, b: Array| -> Res<Vec3> {
        Ok(a + pt(&Dynamic::from_array(b))?)
    });
    e.register_fn("-", |a: Vec3, b: Array| -> Res<Vec3> {
        Ok(a - pt(&Dynamic::from_array(b))?)
    });

    e.register_fn("PI", || PI);
    reg!(e, "radians", |d| Ok(num(&d)?.to_radians()));
    reg!(e, "degrees", |r| Ok(num(&r)?.to_degrees()));
    reg!(e, "atan2", |y, x| Ok(num(&y)?.atan2(num(&x)?)));
    reg!(e, "hypot", |a, b| Ok(num(&a)?.hypot(num(&b)?)));
    reg!(e, "clamp", |x, lo, hi| Ok(
        num(&x)?.clamp(num(&lo)?, num(&hi)?)
    ));
    // Between numbers or between points.
    reg!(e, "lerp", |a, b, t| {
        let t = num(&t)?;
        if a.is::<Vec3>() || a.is_array() {
            let (a, b) = (pt(&a)?, pt(&b)?);
            return Ok(Dynamic::from(a + (b - a) * t));
        }
        let (a, b) = (num(&a)?, num(&b)?);
        Ok(Dynamic::from(a + (b - a) * t))
    });
    reg!(e, "smoothstep", |a, b, x| {
        let t = ((num(&x)? - num(&a)?) / (num(&b)? - num(&a)?)).clamp(0.0, 1.0);
        Ok(t * t * (3.0 - 2.0 * t))
    });
    reg!(e, "linspace", |a, b, n| {
        let (a, b, n) = (num(&a)?, num(&b)?, count(&n, "linspace count")?);
        Ok((0..n)
            .map(|i| {
                Dynamic::from_float(if n == 1 {
                    a
                } else {
                    a + (b - a) * i as f64 / (n - 1) as f64
                })
            })
            .collect::<Array>())
    });
    // np.interp: piecewise linear through (xs, ys), clamped at the ends; xs ascending
    reg!(e, "interp", |x, xs, ys| {
        let (x, xs, ys) = (num(&x)?, nums(&xs)?, nums(&ys)?);
        if xs.len() != ys.len() || xs.is_empty() {
            return err("interp: xs and ys need the same nonzero length");
        }
        if x <= xs[0] {
            return Ok(ys[0]);
        }
        for i in 1..xs.len() {
            if x <= xs[i] {
                let t = (x - xs[i - 1]) / (xs[i] - xs[i - 1]).max(1e-300);
                return Ok(ys[i - 1] + (ys[i] - ys[i - 1]) * t);
            }
        }
        Ok(*ys.last().unwrap())
    });
    reg!(e, "fmin", |a, b| Ok(num(&a)?.min(num(&b)?)));
    reg!(e, "fmax", |a, b| Ok(num(&a)?.max(num(&b)?)));

    // colors
    reg!(e, "hx", |c| Ok(color_dyn(rgb(&c)?)));
    reg!(e, "mix", |a, b, t| Ok(color_dyn(mix(
        rgb(&a)?,
        rgb(&b)?,
        num(&t)?
    ))));

    // noise and seeded randomness
    reg!(e, "fbm", |x, y, seed| Ok(noise::fbm(
        num(&x)?,
        num(&y)?,
        num(&seed)? as i64,
        5
    )));
    reg!(e, "fbm", |x, y, seed, oct| Ok(noise::fbm(
        num(&x)?,
        num(&y)?,
        num(&seed)? as i64,
        count(&oct, "octaves")? as u32
    )));
    reg!(e, "value_noise", |x, y, seed| Ok(noise::value(
        num(&x)?,
        num(&y)?,
        num(&seed)? as i64
    )));
    reg!(e, "hash2", |a, b| Ok(noise::hash2(
        num(&a)? as i64,
        num(&b)? as i64
    )));
    e.register_type_with_name::<Rng>("Rng")
        .register_fn("f", |r: &mut Rng| r.next_f64())
        .register_fn("pick", |r: &mut Rng, a: Array| -> Res<Dynamic> {
            if a.is_empty() {
                return err("pick from an empty list");
            }
            Ok(a[r.below(a.len() as u64) as usize].clone())
        })
        .register_fn("int", |r: &mut Rng, n: INT| -> Res<INT> {
            if n <= 0 {
                return err("rng.int(n) needs n > 0");
            }
            Ok(r.below(n as u64) as INT)
        });
    e.register_fn("range", |r: &mut Rng, a: Dynamic, b: Dynamic| -> Res<f64> {
        Ok(r.range(num(&a)?, num(&b)?))
    });
    reg!(e, "rng", |seed| Ok(Rng::new(num(&seed)? as u64)));
}

fn register_prims(e: &mut Engine) {
    // Solid letters that face +Z, standing on y = 0: text("OPEN", #{ size: 0.3 }). Size is the height of a capital; \n starts a new line.
    e.register_fn("text", |words: &str, options: Map| -> Res<Mesh> {
        let (mut o, mut color) = (geomeshy_mesh::text::TextOptions::default(), geomeshy_mesh::DEFAULT_COLOR);
        for (k, v) in &options {
            match k.as_str() {
                "size" => o.size = num(v)?,
                "depth" => o.depth = num(v)?,
                "align" => {
                    let a = v.clone().into_string().unwrap_or_default();
                    let at = ["left", "center", "right"].iter().position(|k| *k == a);
                    o.align = at.ok_or("text: align must be \"left\", \"center\" or \"right\"")? as f64 / 2.0;
                }
                "line" => o.line = num(v)?,
                "spacing" => o.spacing = num(v)?,
                "steps" => o.steps = num(v)?.clamp(0.0, 99.0) as usize,
                "color" => color = rgb(v)?,
                other => return err(format!("text: unknown option '{other}'; use size, depth, align, line, spacing, steps or color")),
            }
        }
        geomeshy_mesh::text::text(words, &o, color).map_err(|e| e.into())
    });
    reg!(e, "box", |width, height, depth| Ok(prims::box_(
        num(&width)?,
        num(&height)?,
        num(&depth)?,
        DEFAULT_COLOR
    )));
    reg!(e, "roundbox", |width, height, depth, radius, color| Ok(prims::roundbox(
        num(&width)?,
        num(&height)?,
        num(&depth)?,
        num(&radius)?,
        rgb(&color)?,
    )));
    reg!(e, "box", |width, height, depth, color| Ok(prims::box_(
        num(&width)?,
        num(&height)?,
        num(&depth)?,
        rgb(&color)?
    )));
    reg!(e, "cylinder", |radius, height| Ok(prims::cylinder(
        num(&radius)?,
        num(&height)?,
        24,
        DEFAULT_COLOR
    )));
    reg!(e, "cylinder", |radius, height, segments| Ok(prims::cylinder(
        num(&radius)?,
        num(&height)?,
        count(&segments, "segments")?,
        DEFAULT_COLOR
    )));
    reg!(e, "cylinder", |radius, height, segments, color| Ok(prims::cylinder(
        num(&radius)?,
        num(&height)?,
        count(&segments, "segments")?,
        rgb(&color)?
    )));
    reg!(e, "cone", |radius, height| Ok(prims::cone(
        num(&radius)?,
        num(&height)?,
        24,
        DEFAULT_COLOR
    )));
    reg!(e, "cone", |radius, height, segments| Ok(prims::cone(
        num(&radius)?,
        num(&height)?,
        count(&segments, "segments")?,
        DEFAULT_COLOR
    )));
    reg!(e, "cone", |radius, height, segments, color| Ok(prims::cone(
        num(&radius)?,
        num(&height)?,
        count(&segments, "segments")?,
        rgb(&color)?
    )));
    reg!(e, "sphere", |radius| Ok(prims::sphere(
        num(&radius)?,
        24,
        16,
        DEFAULT_COLOR
    )));
    reg!(e, "sphere", |radius, segments, rings| Ok(prims::sphere(
        num(&radius)?,
        count(&segments, "segments")?,
        count(&rings, "rings")?,
        DEFAULT_COLOR
    )));
    reg!(e, "sphere", |radius, segments, rings, color| Ok(prims::sphere(
        num(&radius)?,
        count(&segments, "segments")?,
        count(&rings, "rings")?,
        rgb(&color)?
    )));
    reg!(e, "torus", |ring_radius, tube_radius| Ok(prims::torus(
        num(&ring_radius)?,
        num(&tube_radius)?,
        32,
        12,
        DEFAULT_COLOR
    )));
    reg!(e, "torus", |ring_radius, tube_radius, segments| Ok(prims::torus(
        num(&ring_radius)?,
        num(&tube_radius)?,
        count(&segments, "segments")?,
        12,
        DEFAULT_COLOR
    )));
    reg!(e, "torus", |ring_radius, tube_radius, segments, sides, color| Ok(prims::torus(
        num(&ring_radius)?,
        num(&tube_radius)?,
        count(&segments, "segments")?,
        count(&sides, "sides")?,
        rgb(&color)?
    )));
    reg!(e, "lathe", |profile, segments| Ok(prims::lathe(
        &pair_list(&profile)?,
        count(&segments, "segments")?,
        DEFAULT_COLOR,
        true
    )));
    reg!(e, "lathe", |profile, segments, color| Ok(prims::lathe(
        &pair_list(&profile)?,
        count(&segments, "segments")?,
        rgb(&color)?,
        true
    )));
    reg!(e, "lathe", |profile, segments, color, cap| Ok(prims::lathe(
        &pair_list(&profile)?,
        count(&segments, "segments")?,
        rgb(&color)?,
        cap.as_bool().unwrap_or(true)
    )));
    let tube = |path: Dynamic, r: Dynamic, s: usize, c: Rgb| -> Res<Mesh> {
        let (path, r) = (points(&path)?, nums(&r)?);
        if path.len() < 2 || (r.len() != 1 && r.len() != path.len()) {
            return err("tube: needs >= 2 points and one radius or one per point");
        }
        Ok(prims::tube(&path, &r, s, c))
    };
    e.register_fn("tube", move |points: Dynamic, radius: Dynamic| {
        tube(points, radius, 12, DEFAULT_COLOR)
    });
    e.register_fn("tube", move |points: Dynamic, radius: Dynamic, sides: Dynamic| {
        tube(points, radius, count(&sides, "sides")?, DEFAULT_COLOR)
    });
    // radius: one number or one per point
    e.register_fn(
        "tube",
        move |points: Dynamic, radius: Dynamic, sides: Dynamic, color: Dynamic| {
            tube(points, radius, count(&sides, "sides")?, rgb(&color)?)
        },
    );
    reg!(e, "icosphere", |radius, subdivisions, color| Ok(prims::icosphere(
        num(&radius)?,
        count(&subdivisions, "subdivisions")?.min(6),
        rgb(&color)?
    )));
    reg!(e, "capsule", |radius, height, color| Ok(prims::capsule(
        num(&radius)?,
        num(&height)?,
        16,
        4,
        rgb(&color)?
    )));
    reg!(e, "capsule", |radius, height, segments, rings, color| Ok(prims::capsule(
        num(&radius)?,
        num(&height)?,
        count(&segments, "segments")?,
        count(&rings, "rings")?,
        rgb(&color)?
    )));
    reg!(e, "plane", |width, depth, color| Ok(prims::plane(
        num(&width)?,
        num(&depth)?,
        rgb(&color)?
    )));
    // raw mesh from points and triangles
    reg!(e, "mesh", |v, f, c| {
        let v = points(&v)?;
        let tris = f
            .read_lock::<Array>()
            .ok_or("faces: list of [a, b, c]")?
            .iter()
            .map(|t| {
                let t = t.read_lock::<Array>().ok_or("face: [a, b, c]")?;
                if t.len() != 3 {
                    return err("face: [a, b, c]");
                }
                let ix: Vec<u32> = t
                    .iter()
                    .map(|x| {
                        x.as_int()
                            .map(|i| i as u32)
                            .map_err(|_| "face index must be an integer".into())
                    })
                    .collect::<Res<_>>()?;
                if ix.iter().any(|&i| i as usize >= v.len()) {
                    return err("face index out of range");
                }
                Ok([ix[0], ix[1], ix[2]])
            })
            .collect::<Res<Vec<_>>>()?;
        Ok(Mesh::new(v, tris, rgb(&c)?))
    });
}

fn register_mesh(e: &mut Engine) {
    e.register_type_with_name::<Mesh>("Mesh")
        .register_get_set(
            "name",
            |m: &mut Mesh| rhai::ImmutableString::from(m.name.as_str()),
            |m: &mut Mesh, n: rhai::ImmutableString| m.name = n.to_string(),
        )
        .register_get("triangles", |m: &mut Mesh| m.f.len() as INT)
        .register_get("vertex_count", |m: &mut Mesh| m.v.len() as INT)
        .register_fn("to_string", |m: &mut Mesh| {
            format!("Mesh({:?}, {} triangles)", m.name, m.f.len())
        })
        .register_fn("to_debug", |m: &mut Mesh| {
            format!("Mesh({:?}, {} triangles)", m.name, m.f.len())
        })
        .register_fn("+", |a: Mesh, b: Mesh| a.add(&b))
        .register_fn("named", |m: &mut Mesh, n: &str| m.named(n))
        .register_fn("glowing", |m: &mut Mesh| m.glowing())
        .register_fn("metallic", |m: &mut Mesh| m.metallic())
        .register_fn("shade_smooth", |m: &mut Mesh| m.shade_smooth())
        .register_fn("mirror_x", |m: &mut Mesh| m.mirror_x())
        .register_fn("copy", |m: &mut Mesh| m.clone())
        .register_fn("is_empty", |m: &mut Mesh| m.is_empty())
        .register_fn("volume", |m: &mut Mesh| m.volume())
        .register_fn("layer", |m: &mut Mesh, n: &str| -> Res<Mesh> {
            m.layer(n)
                .ok_or_else(|| format!("no layer named \"{n}\"").into())
        })
        .register_fn("layer_names", |m: &mut Mesh| {
            m.layers()
                .into_iter()
                .map(|(n, _)| Dynamic::from(n))
                .collect::<Array>()
        })
        .register_fn("bounds", |m: &mut Mesh| {
            let (lo, hi) = m.bounds();
            vec![Dynamic::from(lo), Dynamic::from(hi)]
        })
        .register_fn("center", |m: &mut Mesh| {
            let (lo, hi) = m.bounds();
            (lo + hi) * 0.5
        })
        // mean of all vertices (numpy `m.v.mean(0)`)
        .register_fn("mean", |m: &mut Mesh| {
            let n = m.v.len().max(1) as f64;
            m.v.iter().fold(Vec3::ZERO, |a, b| a + *b) / n
        })
        .register_fn("vertices", |m: &mut Mesh| {
            m.v.iter().map(|p| Dynamic::from(*p)).collect::<Array>()
        })
        .register_fn(
            "rotate",
            |m: &mut Mesh, axis_name: &str, degrees: Dynamic| -> Res<Mesh> {
                Ok(m.rotate(axis(axis_name)?, num(&degrees)?))
            },
        )
        .register_fn(
            "rotate",
            |m: &mut Mesh, a: &str, deg: Dynamic, about: Dynamic| -> Res<Mesh> {
                Ok(m.rotate_about(axis(a)?, num(&deg)?, pt(&about)?))
            },
        )
        .register_fn("paint", |m: &mut Mesh, c: Dynamic| -> Res<Mesh> {
            Ok(m.paint(rgb(&c)?))
        });
    e.register_fn(
        "move",
        |m: &mut Mesh, x: Dynamic, y: Dynamic, z: Dynamic| -> Res<Mesh> {
            Ok(m.move_by(num(&x)?, num(&y)?, num(&z)?))
        },
    );
    e.register_fn("move", |m: &mut Mesh, p: Dynamic| -> Res<Mesh> {
        let p = pt(&p)?;
        Ok(m.move_by(p.x, p.y, p.z))
    });
    e.register_fn("scale", |m: &mut Mesh, s: Dynamic| -> Res<Mesh> {
        let s = num(&s)?;
        Ok(m.scale(s, s, s))
    });
    e.register_fn(
        "scale",
        |m: &mut Mesh, x: Dynamic, y: Dynamic, z: Dynamic| -> Res<Mesh> {
            Ok(m.scale(num(&x)?, num(&y)?, num(&z)?))
        },
    );
    // callbacks: f(centroid) for faces, f(point) for vertices
    e.register_fn(
        "paint_where",
        |ctx: NativeCallContext, m: &mut Mesh, f: FnPtr, c: Dynamic| -> Res<Mesh> {
            let col = rgb(&c)?;
            let mut out = m.clone();
            for i in 0..out.f.len() {
                if call_bool(&ctx, &f, (out.centroid(i),))? {
                    out.c[i] = col;
                }
            }
            Ok(out)
        },
    );
    e.register_fn(
        "drop_where",
        |ctx: NativeCallContext, m: &mut Mesh, f: FnPtr| -> Res<Mesh> {
            let mut drop = Vec::with_capacity(m.f.len());
            for i in 0..m.f.len() {
                drop.push(call_bool(&ctx, &f, (m.centroid(i),))?);
            }
            let mut it = drop.into_iter();
            Ok(m.drop_where(|_| it.next().unwrap_or(false)))
        },
    );
    // f(centroid, normal) -> color
    e.register_fn(
        "paint_by",
        |ctx: NativeCallContext, m: &mut Mesh, f: FnPtr| -> Res<Mesh> {
            let mut out = m.clone();
            let normals = out.face_normals();
            for i in 0..out.f.len() {
                let c: Dynamic = f.call_within_context(&ctx, (out.centroid(i), normals[i]))?;
                out.c[i] = rgb(&c)?;
            }
            Ok(out)
        },
    );
    // f(centroid, normal) -> bool: reverse winding of the matching faces
    e.register_fn(
        "flip_where",
        |ctx: NativeCallContext, m: &mut Mesh, f: FnPtr| -> Res<Mesh> {
            let mut out = m.clone();
            let normals = out.face_normals();
            for i in 0..out.f.len() {
                if call_bool(&ctx, &f, (out.centroid(i), normals[i]))? {
                    out.f[i].reverse();
                }
            }
            Ok(out)
        },
    );
    // f(point) -> point
    e.register_fn(
        "map_vertices",
        |ctx: NativeCallContext, m: &mut Mesh, f: FnPtr| -> Res<Mesh> {
            let mut out = m.clone();
            for p in out.v.iter_mut() {
                let q: Dynamic = f.call_within_context(&ctx, (*p,))?;
                *p = pt(&q)?;
            }
            Ok(out)
        },
    );
    // Native mesh modifiers: all are non-mutating and return a new mesh.
    e.register_fn("twist", |m: &mut Mesh, a: &str, degrees: Dynamic| -> Res<Mesh> {
        m.twist(axis(a)?, num(&degrees)?).map_err(|msg| msg.into())
    });
    e.register_fn("taper", |m: &mut Mesh, a: &str, scale: Dynamic| -> Res<Mesh> {
        m.taper(axis(a)?, num(&scale)?).map_err(|msg| msg.into())
    });
    e.register_fn(
        "align",
        |m: &mut Mesh, a: &str, anchor: &str, target: Dynamic| -> Res<Mesh> {
            use geomeshy_mesh::modifiers::Anchor;
            let anchor = match anchor {
                "min" => Anchor::Min,
                "center" => Anchor::Center,
                "max" => Anchor::Max,
                _ => return err("anchor must be min, center or max"),
            };
            m.align(axis(a)?, anchor, num(&target)?)
                .map_err(|msg| msg.into())
        },
    );
    e.register_fn(
        "place_on",
        |m: &mut Mesh, base: Mesh, gap: Dynamic| -> Res<Mesh> {
            m.place_on(&base, num(&gap)?).map_err(|msg| msg.into())
        },
    );
    e.register_fn(
        "pattern_linear",
        |m: &mut Mesh, n: Dynamic, step: Dynamic| -> Res<Mesh> {
            m.pattern_linear(count(&n, "count")?, pt(&step)?)
                .map_err(|msg| msg.into())
        },
    );
    e.register_fn(
        "pattern_radial",
        |m: &mut Mesh, n: Dynamic, a: &str, pivot: Dynamic| -> Res<Mesh> {
            m.pattern_radial(count(&n, "count")?, axis(a)?, pt(&pivot)?)
                .map_err(|msg| msg.into())
        },
    );
    e.register_fn(
        "bend",
        |m: &mut Mesh, a: &str, toward: &str, degrees: Dynamic| -> Res<Mesh> {
            m.bend(axis(a)?, axis(toward)?, num(&degrees)?).map_err(|msg| msg.into())
        },
    );
    e.register_fn("mirror_at", |m: &mut Mesh, a: &str, value: Dynamic| -> Res<Mesh> {
        m.mirror_at(axis(a)?, num(&value)?).map_err(|msg| msg.into())
    });
    e.register_fn("select_facing", |m: &mut Mesh, d: Dynamic, angle: Dynamic| -> Res<Mesh> {
        m.select_facing(pt(&d)?, num(&angle)?).map_err(|msg| msg.into())
    });
    e.register_fn("subdivide", |m: &mut Mesh, levels: Dynamic, smooth: bool| -> Res<Mesh> {
        m.subdivide(count(&levels, "levels")?, smooth).map_err(|msg| msg.into())
    });
    e.register_fn(
        "extrude_facing",
        |m: &mut Mesh, d: Dynamic, angle: Dynamic, distance: Dynamic| -> Res<Mesh> {
            m.extrude_facing(pt(&d)?, num(&angle)?, num(&distance)?).map_err(|msg| msg.into())
        },
    );
    e.register_fn("solidify", |m: &mut Mesh, thickness: Dynamic| -> Res<Mesh> {
        m.solidify(num(&thickness)?).map_err(|msg| msg.into())
    });
    e.register_fn("decimate_qem", |m: &mut Mesh, target: Dynamic| -> Res<Mesh> {
        serr(m.decimate_qem(count(&target, "target triangles")?))
    });
    e.register_fn("boundary_loops", |m: &mut Mesh| -> Res<Array> {
        Ok(serr(m.boundary_loops())?.into_iter().map(|ring| {
            Dynamic::from_array(ring.into_iter().map(|i|Dynamic::from(i as INT)).collect())
        }).collect())
    });
    e.register_fn("bridge_boundaries", |m: &mut Mesh, first: Dynamic, second: Dynamic, color: Dynamic| -> Res<Mesh> {
        serr(m.bridge_boundaries(count(&first, "first loop")?, count(&second, "second loop")?, rgb(&color)?))
    });
    e.register_fn("weld_vertices", |m: &mut Mesh, tolerance: Dynamic| -> Res<Mesh> {
        serr(m.weld_vertices(num(&tolerance)?))
    });
    e.register_fn("validate_vertex_links", |m: &mut Mesh| -> Res<bool> {
        serr(geomeshy_mesh::weld::validate_vertex_links(m))?;
        Ok(true)
    });
    e.register_fn("bridge_adaptive", |m: &mut Mesh, first: Dynamic, second: Dynamic, color: Dynamic| -> Res<Mesh> {
        serr(m.bridge_adaptive(count(&first,"first loop")?,count(&second,"second loop")?,rgb(&color)?))
    });
    e.register_fn("recover_quads", |m: &mut Mesh, angle: Dynamic, quality: Dynamic| -> Res<Array> {
        Ok(serr(m.recover_quads(num(&angle)?,num(&quality)?))?.into_iter().map(|p| {
            let mut row=Map::new();
            row.insert("vertices".into(),Dynamic::from_array(p.vertices.into_iter().map(|i|Dynamic::from(i as INT)).collect()));
            row.insert("source_faces".into(),Dynamic::from_array(p.source_faces.into_iter().map(|i|Dynamic::from(i as INT)).collect()));
            Dynamic::from_map(row)
        }).collect())
    });
    e.register_fn("fill_boundary", |m: &mut Mesh, index: Dynamic, tolerance: Dynamic, color: Dynamic| -> Res<Mesh> {
        serr(m.fill_boundary(count(&index,"loop index")?,num(&tolerance)?,rgb(&color)?))
    });
    e.register_fn("split_long_edges",|m:&mut Mesh,length:Dynamic|->Res<Mesh>{
        serr(m.split_long_edges(num(&length)?))
    });
    e.register_fn("collapse_short_edges",|m:&mut Mesh,length:Dynamic,angle:Dynamic|->Res<Mesh>{
        serr(m.collapse_short_edges(num(&length)?,num(&angle)?))
    });
    e.register_fn("flip_edges",|m:&mut Mesh,angle:Dynamic|->Res<Mesh>{
        serr(m.flip_edges(num(&angle)?))
    });
    e.register_fn("tangential_relax",|m:&mut Mesh,strength:Dynamic,n:Dynamic,angle:Dynamic|->Res<Mesh>{
        serr(m.tangential_relax(num(&strength)?,count(&n,"iterations")?,num(&angle)?))
    });
    e.register_fn("isotropic_remesh",|m:&mut Mesh,o:Map|->Res<Mesh>{
        let mut opt=geomeshy_mesh::isotropic::RemeshOptions::default();
        for (k,v) in &o{
            match k.as_str(){
                "target_length"=>opt.target_length=num(v)?,
                "iterations"=>opt.iterations=count(v,"iterations")?,
                "feature_angle"=>opt.feature_angle=num(v)?,
                "relax_strength"=>opt.relax_strength=num(v)?,
                "reproject"=>opt.reproject=v.as_bool().map_err(|_|->Box<EvalAltResult>{"reproject must be boolean".into()})?,
                other=>return err(format!("isotropic_remesh: unknown option '{other}'")),
            }
        }
        serr(m.isotropic_remesh(opt))
    });
    e.register_fn("mesh_quality",|m:&mut Mesh|->Res<Map>{
        let q=serr(m.mesh_quality())?;
        let mut row=Map::new();
        row.insert("edges".into(),Dynamic::from(q.edges as INT));
        for (k,v) in [("min_edge",q.min_edge),("mean_edge",q.mean_edge),("max_edge",q.max_edge),
            ("edge_cv",q.edge_cv),("min_triangle_quality",q.min_triangle_quality),("mean_triangle_quality",q.mean_triangle_quality)]{
            row.insert(k.into(),Dynamic::from_float(v));
        }
        Ok(row)
    });
    e.register_fn("geodesic_distance",|m:&mut Mesh,seeds:Array,max:Dynamic|->Res<Array>{
        if m.v.len()>50_000{return err("geodesic_distance: Rhai output limited to 50k vertices");}
        let seeds=seeds.iter().map(|v|count(v,"seed vertex")).collect::<Res<Vec<_>>>()?;
        Ok(serr(m.geodesic_distance(&seeds,num(&max)?))?.into_iter()
            .map(|d|d.map(Dynamic::from_float).unwrap_or(Dynamic::UNIT)).collect())
    });
    e.register_fn("curvature_estimate",|m:&mut Mesh|->Res<Array>{
        if m.v.len()>50_000{return err("curvature_estimate: Rhai output limited to 50k vertices");}
        Ok(serr(m.curvature_estimate())?.into_iter().map(|c|{
            let mut row=Map::new();
            row.insert("angle_defect".into(),Dynamic::from_float(c.angle_defect));
            row.insert("area".into(),Dynamic::from_float(c.area));
            row.insert("gaussian".into(),c.gaussian.map(Dynamic::from_float).unwrap_or(Dynamic::UNIT));
            row.insert("boundary".into(),Dynamic::from(c.boundary));
            Dynamic::from_map(row)
        }).collect())
    });
    e.register_fn("outward", |m: &mut Mesh| m.clone().outward());
    e.register_fn("join", |parts: Array| -> Res<Mesh> {
        let ms: Vec<Mesh> = parts
            .into_iter()
            .filter(|d| !d.is_unit())
            .map(|d| {
                d.try_cast::<Mesh>()
                    .ok_or_else(|| "join: every item must be a mesh".into())
            })
            .collect::<Res<_>>()?;
        Ok(Mesh::join(&ms))
    });
}

fn sdf_of(d: &Dynamic) -> Res<Sdf> {
    d.clone()
        .try_cast::<Sdf>()
        .ok_or_else(|| format!("expected an sdf, got {}", d.type_name()).into())
}

fn sdf_list(a: &Array) -> Res<Vec<Sdf>> {
    if a.is_empty() {
        return err("needs at least one sdf");
    }
    a.iter().map(sdf_of).collect()
}

/// Options for `sdf::mesh`, and whether the result must be a closed manifold.
fn mesh_options(o: &Map) -> Res<(MeshOptions, bool)> {
    let mut m = MeshOptions::default();
    for k in o.keys() {
        if !["lo", "hi", "res", "color", "smooth_iter", "closed"].contains(&k.as_str()) {
            return err(format!(
                "sdf::mesh: unknown option \"{k}\" (lo, hi, res, color, smooth_iter, closed)"
            ));
        }
    }
    if let Some(v) = get(o, "lo") {
        m.lo = pt(&v)?;
    }
    if let Some(v) = get(o, "hi") {
        m.hi = pt(&v)?;
    }
    if let Some(v) = get(o, "res") {
        m.res = num(&v)?;
        if !(m.res > 0.0005) {
            return err("sdf::mesh: res must be > 0.0005 m");
        }
    }
    if let Some(v) = get(o, "color") {
        m.color = Some(rgb(&v)?);
    }
    if let Some(v) = get(o, "smooth_iter") {
        m.smooth_iter = count(&v, "smooth_iter")?.min(8);
    }
    let cells = ((m.hi - m.lo).x / m.res) * ((m.hi - m.lo).y / m.res) * ((m.hi - m.lo).z / m.res);
    if cells > 4e8 {
        return err("sdf::mesh: search box too large for this res; tighten lo/hi or raise res");
    }
    let closed = match get(o, "closed") {
        None => false,
        Some(v) => v.as_bool().map_err(|_| "sdf::mesh: closed must be true or false")?,
    };
    Ok((m, closed))
}

fn register_sdf(e: &mut Engine) {
    use sdf::VolumeGrid;
    fn volume_options(o:Map)->Res<sdf::VolumeOptions>{
        let mut v=sdf::VolumeOptions::default();
        for (k,x) in &o{
            match k.as_str(){
                "res"=>v.res=num(x)?,
                "color"=>v.color=rgb(x)?,
                "max_triangles"=>v.max_triangles=count(x,"max triangles")?,
                other=>return err(format!("mesh volume: unknown option '{other}'")),
            }
        }
        Ok(v)
    }
    e.register_fn("mesh_to_sdf",|m:&mut Mesh|->Res<Sdf>{serr(sdf::mesh_to_sdf(m))});
    e.register_fn("mesh_to_udf",|m:&mut Mesh|->Res<Sdf>{serr(sdf::mesh_to_udf(m))});
    e.register_fn("mesh_union",|m:&mut Mesh,b:Mesh,o:Map|->Res<Mesh>{
        serr(sdf::mesh_boolean(m,&b,sdf::BooleanOp::Union,volume_options(o)?))
    });
    e.register_fn("mesh_difference",|m:&mut Mesh,b:Mesh,o:Map|->Res<Mesh>{
        serr(sdf::mesh_boolean(m,&b,sdf::BooleanOp::Difference,volume_options(o)?))
    });
    e.register_fn("mesh_intersection",|m:&mut Mesh,b:Mesh,o:Map|->Res<Mesh>{
        serr(sdf::mesh_boolean(m,&b,sdf::BooleanOp::Intersection,volume_options(o)?))
    });
    e.register_fn("mesh_smooth_union",|m:&mut Mesh,b:Mesh,k:Dynamic,o:Map|->Res<Mesh>{
        serr(sdf::mesh_boolean(m,&b,sdf::BooleanOp::SmoothUnion(num(&k)?),volume_options(o)?))
    });
    e.register_fn("mesh_union_many",|ms:Array,k:Dynamic,o:Map|->Res<Mesh>{
        if ms.len()>16{return err("mesh_union_many: at most 16 meshes");}
        let ms=ms.into_iter().map(|d|d.try_cast::<Mesh>().ok_or_else(||"mesh_union_many: expected Mesh".into())).collect::<Res<Vec<_>>>()?;
        serr(sdf::mesh_union_many(&ms,num(&k)?,volume_options(o)?))
    });
    e.register_fn("voxel_remesh",|m:&mut Mesh,o:Map|->Res<Mesh>{serr(sdf::voxel_remesh(m,volume_options(o)?))});
    e.register_fn("mesh_offset",|m:&mut Mesh,d:Dynamic,o:Map|->Res<Mesh>{serr(sdf::mesh_offset(m,num(&d)?,volume_options(o)?))});
    e.register_fn("mesh_shell",|m:&mut Mesh,inner:Dynamic,outer:Dynamic,o:Map|->Res<Mesh>{
        serr(sdf::mesh_shell(m,num(&inner)?,num(&outer)?,volume_options(o)?))
    });
    e.register_fn("mesh_thicken",|m:&mut Mesh,d:Dynamic,o:Map|->Res<Mesh>{serr(sdf::mesh_thicken(m,num(&d)?,volume_options(o)?))});

    e.register_type_with_name::<VolumeGrid>("VolumeGrid")
        .register_get("sample_count",|g:&mut VolumeGrid|g.sample_count() as INT)
        .register_get("dims",|g:&mut VolumeGrid|->Array{g.dims().into_iter().map(|n|Dynamic::from(n as INT)).collect()});
    e.register_fn("grid_eval",|g:&mut VolumeGrid,p:Dynamic|->Res<f64>{serr(g.evaluate(pt(&p)?))});
    e.register_fn("grid_volume",|g:&mut VolumeGrid,iso:Dynamic|->Res<f64>{serr(g.estimate_volume(num(&iso)?))});
    e.register_fn("grid_extract",|g:&mut VolumeGrid,iso:Dynamic,c:Dynamic,max:Dynamic|->Res<Mesh>{
        serr(g.extract(num(&iso)?,rgb(&c)?,count(&max,"max triangles")?))
    });

    e.register_type_with_name::<Sdf>("Sdf");
    e.register_type_with_name::<Part>("Part");
    e.register_type_with_name::<Scene>("Scene");
    // `eval` is a reserved word in Rhai.
    e.register_fn("distance", |f: &mut Sdf, p: Dynamic| -> Res<f64> {
        Ok(f.eval(pt(&p)?))
    });
    let mut m = Module::new();
    m.set_native_fn("volume_grid",|f:Dynamic,lo:Dynamic,hi:Dynamic,step:Dynamic|->Res<VolumeGrid>{
        serr(VolumeGrid::sample(&sdf_of(&f)?,pt(&lo)?,pt(&hi)?,num(&step)?))
    });
    m.set_native_fn("muscle_volume", |a: Dynamic, b: Dynamic, tendon: Dynamic, belly: Dynamic, peak: Dynamic, width: Dynamic| -> Res<Sdf> {
        let pair = |d: &Dynamic| -> Res<[f64;2]> {
            let p = nums(d)?;
            if p.len()!=2 { return err("muscle_volume: expected two radii"); }
            Ok([p[0],p[1]])
        };
        serr(sdf::muscle_volume(pt(&a)?,pt(&b)?,pair(&tendon)?,pair(&belly)?,num(&peak)?,pt(&width)?))
    });
    m.set_native_fn("gaussian_offset", |f: Dynamic, p: Dynamic, sigma: Dynamic, amount: Dynamic| -> Res<Sdf> {
        serr(sdf::gaussian_offset(&sdf_of(&f)?,pt(&p)?,pt(&sigma)?,num(&amount)?))
    });
    m.set_native_fn("sphere", |center: Dynamic, radius: Dynamic| {
        Ok(sdf::sphere(pt(&center)?, num(&radius)?))
    });
    m.set_native_fn("ellipsoid", |center: Dynamic, radii: Dynamic| {
        Ok(sdf::ellipsoid(pt(&center)?, pt(&radii)?))
    });
    m.set_native_fn("capsule", |a: Dynamic, b: Dynamic, r: Dynamic| {
        let r = num(&r)?;
        Ok(sdf::capsule(pt(&a)?, pt(&b)?, r, r))
    });
    m.set_native_fn(
        "capsule",
        |a: Dynamic, b: Dynamic, ra: Dynamic, rb: Dynamic| {
            Ok(sdf::capsule(pt(&a)?, pt(&b)?, num(&ra)?, num(&rb)?))
        },
    );
    m.set_native_fn("box", |center: Dynamic, half_size: Dynamic| {
        Ok(sdf::box_(pt(&center)?, pt(&half_size)?, 0.0))
    });
    m.set_native_fn("box", |center: Dynamic, half_size: Dynamic, round: Dynamic| {
        Ok(sdf::box_(pt(&center)?, pt(&half_size)?, num(&round)?))
    });
    m.set_native_fn(
        "polygon_extrusion",
        |pts: Array,
         z: Dynamic,
         depth: Dynamic,
         curvature: Dynamic,
         wave: Dynamic,
         frequency: Dynamic| {
            let points: Vec<(f64, f64)> = pts
                .iter()
                .map(|p| {
                    let p = nums(p)?;
                    if p.len() != 2 {
                        return err("polygon_extrusion points must be [x,y]");
                    }
                    Ok((p[0], p[1]))
                })
                .collect::<Res<_>>()?;
            if points.len() < 3 {
                return err("polygon_extrusion needs at least 3 points");
            }
            Ok(sdf::polygon_extrusion(
                &points,
                num(&z)?,
                num(&depth)?,
                num(&curvature)?,
                num(&wave)?,
                num(&frequency)?,
            ))
        },
    );
    m.set_native_fn(
        "cone_y",
        |c: Dynamic, r0: Dynamic, r1: Dynamic, h: Dynamic| {
            Ok(sdf::cone_y(pt(&c)?, num(&r0)?, num(&r1)?, num(&h)?))
        },
    );
    m.set_native_fn("torus", |center: Dynamic, ring_radius: Dynamic, tube_radius: Dynamic| {
        Ok(sdf::torus(pt(&center)?, num(&ring_radius)?, num(&tube_radius)?))
    });
    m.set_native_fn("union", |a: Array| Ok(sdf::union(&sdf_list(&a)?)));
    m.set_native_fn("smooth", |a: Array, k: Dynamic| {
        Ok(sdf::smooth(&sdf_list(&a)?, num(&k)?))
    });
    m.set_native_fn("cut", |f: Dynamic, g: Dynamic| {
        Ok(sdf::cut(&sdf_of(&f)?, &sdf_of(&g)?))
    });
    m.set_native_fn("intersect", |f: Dynamic, g: Dynamic| {
        Ok(sdf::intersect(&sdf_of(&f)?, &sdf_of(&g)?))
    });
    m.set_native_fn("mirror_x", |f: Dynamic| Ok(sdf::mirror_x(&sdf_of(&f)?)));
    m.set_native_fn("shell", |f: Dynamic, gap: Dynamic| {
        Ok(sdf::shell(&sdf_of(&f)?, num(&gap)?))
    });
    m.set_native_fn("slab_y", |f: Dynamic, y0: Dynamic, y1: Dynamic| {
        let b = |d: &Dynamic, inf: f64| if d.is_unit() { Ok(inf) } else { num(d) };
        Ok(sdf::slab_y(
            &sdf_of(&f)?,
            b(&y0, f64::NEG_INFINITY)?,
            b(&y1, f64::INFINITY)?,
        ))
    });
    m.set_native_fn("translate", |f: Dynamic, t: Dynamic| {
        Ok(sdf::translate(&sdf_of(&f)?, pt(&t)?))
    });
    // twist around the Y axis: `rate` radians per meter
    m.set_native_fn("twist_y", |f: Dynamic, rate: Dynamic| {
        let rate = num(&rate)?;
        Ok(sdf::warp(&sdf_of(&f)?, move |p| {
            let (s, c) = (p.y * rate).sin_cos();
            Vec3::new(c * p.x - s * p.z, p.y, s * p.x + c * p.z)
        }))
    });
    m.set_native_fn("part", |f: Dynamic, c: Dynamic| {
        Ok(sdf::part(sdf_of(&f)?, rgb(&c)?, "", None))
    });
    m.set_native_fn("part", |f: Dynamic, c: Dynamic, name: Dynamic| {
        Ok(sdf::part(sdf_of(&f)?, rgb(&c)?, &name.to_string(), None))
    });
    m.set_native_fn(
        "part",
        |f: Dynamic, c: Dynamic, name: Dynamic, k: Dynamic| {
            let k = if k.is_unit() { None } else { Some(num(&k)?) };
            Ok(sdf::part(sdf_of(&f)?, rgb(&c)?, &name.to_string(), k))
        },
    );
    let scene = |parts: Array, k: f64| -> Res<Sdf> {
        if parts.is_empty() {
            return err("sdf::scene needs at least one part");
        }
        let ps: Vec<Part> = parts
            .into_iter()
            .map(|d| {
                d.try_cast::<Part>()
                    .ok_or_else(|| "sdf::scene: items must be sdf::part(...)".into())
            })
            .collect::<Res<_>>()?;
        Ok(Scene::new(ps, k).to_sdf())
    };
    m.set_native_fn("scene", move |parts: Array| scene(parts, 0.02));
    m.set_native_fn("scene", move |parts: Array, k: Dynamic| {
        scene(parts, num(&k)?)
    });
    m.set_native_fn("mirror_scene", |f: Dynamic| {
        let f = sdf_of(&f)?;
        match f.scene() {
            Some(sc) => Ok(sc.mirrored().to_sdf()),
            None => err("sdf::mirror_scene needs a scene"),
        }
    });
    // A surface reaching the search box would come out cut without any sign of it.
    fn boxed(f: &Sdf, (o, closed): &(MeshOptions, bool)) -> Mesh {
        let m = if *closed { sdf::mesh_closed(f, o) } else { sdf::mesh(f, o) };
        if !m.is_empty() {
            let (lo, hi) = m.bounds();
            let (lo, hi) = (lo - o.lo, o.hi - hi);
            let gap = [lo.x, lo.y, lo.z, hi.x, hi.y, hi.z].into_iter().fold(f64::INFINITY, f64::min);
            if gap < o.res * 1.5 {
                eprintln!(
                    "warning: sdf::mesh: the surface reaches the search box and may be cut; pass lo and hi around the whole shape (now {:?} to {:?})",
                    o.lo.to_array(), o.hi.to_array()
                );
            }
        }
        m
    }
    // searches [-1, -0.05, -1] to [1, 2.1, 1] with 1 cm cells; pass options for other sizes.
    // closed: true fills gaps thinner than a cell, so the result can always be decimated
    m.set_native_fn("mesh", |shape: Dynamic| {
        Ok(boxed(&sdf_of(&shape)?, &(MeshOptions::default(), false)))
    });
    m.set_native_fn("mesh", |f: Dynamic, o: Map| {
        Ok(boxed(&sdf_of(&f)?, &mesh_options(&o)?))
    });
    e.register_static_module("sdf", m.into());
}

fn register_procedural(e: &mut Engine) {
    let mut s = Module::new();
    s.set_native_fn("shell_scutes", || Ok(scenery::shell_scutes()));
    s.set_native_fn("tree", |seed: Dynamic| {
        Ok(scenery::tree(num(&seed)? as u64, false))
    });
    s.set_native_fn("tree", |seed: Dynamic, cherry: bool| {
        Ok(scenery::tree(num(&seed)? as u64, cherry))
    });
    s.set_native_fn("pine", |seed: Dynamic| {
        Ok(scenery::pine(num(&seed)? as u64))
    });
    s.set_native_fn("bamboo", |seed: Dynamic| {
        Ok(scenery::bamboo(num(&seed)? as u64))
    });
    s.set_native_fn("rocks", |seed: Dynamic| {
        Ok(scenery::rocks(num(&seed)? as u64, false))
    });
    s.set_native_fn("rocks", |seed: Dynamic, standing: bool| {
        Ok(scenery::rocks(num(&seed)? as u64, standing))
    });
    s.set_native_fn("cloud", |seed: Dynamic| {
        Ok(scenery::cloud(num(&seed)? as u64))
    });
    s.set_native_fn("house", |seed: Dynamic| {
        Ok(scenery::house(num(&seed)? as u64))
    });
    s.set_native_fn("tower", |seed: Dynamic| {
        Ok(scenery::tower(num(&seed)? as u64))
    });
    s.set_native_fn(
        "pagoda",
        |t: Dynamic, b: Dynamic, tp: Dynamic, st: Dynamic| {
            Ok(scenery::pagoda(
                count(&t, "tiers")?,
                num(&b)?,
                num(&tp)?,
                num(&st)?,
            ))
        },
    );
    s.set_native_fn("roof", |w: Dynamic, d: Dynamic, h: Dynamic, c: Dynamic| {
        Ok(scenery::roof(
            num(&w)?,
            num(&d)?,
            num(&h)?,
            rgb(&c)?,
            4,
            0.25,
        ))
    });
    s.set_native_fn(
        "roof",
        |w: Dynamic, d: Dynamic, h: Dynamic, c: Dynamic, segs: Dynamic, curve: Dynamic| {
            Ok(scenery::roof(
                num(&w)?,
                num(&d)?,
                num(&h)?,
                rgb(&c)?,
                count(&segs, "segments")?,
                num(&curve)?,
            ))
        },
    );
    s.set_native_fn("blob", |c: Dynamic, r: Dynamic, pal: Array, rng: Rng| {
        let mut rng = rng;
        Ok(scenery::blob(
            pt(&c)?,
            pt(&r)?,
            palette(&pal)?,
            &mut rng,
            None,
            0.18,
        ))
    });
    s.set_native_fn("bezier", |ctrl: Dynamic, n: Dynamic| {
        let p = points(&ctrl)?;
        if p.len() != 4 {
            return err("bezier needs 4 control points");
        }
        Ok(
            scenery::bezier(&[p[0], p[1], p[2], p[3]], count(&n, "segments")?)
                .into_iter()
                .map(Dynamic::from)
                .collect::<Array>(),
        )
    });
    s.set_native_fn("island", |seed: Dynamic, radius: Dynamic| {
        Ok(scenery::Island::new(
            num(&seed)? as i64,
            num(&radius)?,
            170,
            560,
        ))
    });
    s.set_native_fn(
        "island",
        |seed: Dynamic, radius: Dynamic, rings: Dynamic, slices: Dynamic| {
            Ok(scenery::Island::new(
                num(&seed)? as i64,
                num(&radius)?,
                count(&rings, "rings")?.max(2),
                count(&slices, "slices")?.max(8),
            ))
        },
    );
    e.register_static_module("scenery", s.into());

    e.register_type_with_name::<scenery::Island>("Island")
        .register_get("radius", |i: &mut scenery::Island| i.radius)
        .register_fn("ground", |i: &mut scenery::Island| i.ground())
        .register_fn("cliffs", |i: &mut scenery::Island| i.cliffs())
        .register_fn("water", |i: &mut scenery::Island| i.water());
    e.register_fn(
        "border",
        |i: &mut scenery::Island, a: Dynamic| -> Res<f64> { Ok(i.border(num(&a)?)) },
    );
    e.register_fn(
        "height",
        |i: &mut scenery::Island, x: Dynamic, z: Dynamic| -> Res<f64> {
            Ok(i.height(num(&x)?, num(&z)?))
        },
    );
    e.register_fn(
        "inside",
        |i: &mut scenery::Island, x: Dynamic, z: Dynamic, m: Dynamic| -> Res<bool> {
            Ok(i.inside(num(&x)?, num(&z)?, num(&m)?))
        },
    );
    e.register_fn(
        "occupied",
        |i: &mut scenery::Island, x: Dynamic, z: Dynamic, c: Dynamic| -> Res<bool> {
            Ok(i.occupied(num(&x)?, num(&z)?, num(&c)?))
        },
    );
    e.register_fn(
        "path_dist",
        |i: &mut scenery::Island, x: Dynamic, z: Dynamic| -> Res<f64> {
            Ok(i.path_dist(num(&x)?, num(&z)?))
        },
    );
    e.register_fn(
        "add_path",
        |i: &mut scenery::Island, pts: Dynamic| -> Res<()> {
            let p = pair_list(&pts)?;
            if p.len() < 2 {
                return err("add_path needs >= 2 points");
            }
            i.add_path(&p, 40);
            Ok(())
        },
    );
    e.register_fn(
        "add_pond",
        |i: &mut scenery::Island, x: Dynamic, z: Dynamic, r: Dynamic| -> Res<()> {
            i.ponds.push(((num(&x)?, num(&z)?), num(&r)?));
            Ok(())
        },
    );
    e.register_fn(
        "add_flat",
        |i: &mut scenery::Island, x: Dynamic, z: Dynamic, r: Dynamic| -> Res<()> {
            i.flat.push(((num(&x)?, num(&z)?), num(&r)?));
            Ok(())
        },
    );

    let mut a = Module::new();
    a.set_native_fn("hall", |seed: Dynamic| {
        Ok(arch::hall(num(&seed)? as u64, arch::team_red()))
    });
    a.set_native_fn("hall", |seed: Dynamic, team: Dynamic| {
        Ok(arch::hall(num(&seed)? as u64, rgb(&team)?))
    });
    a.set_native_fn("wall", |l: Dynamic| Ok(arch::wall(num(&l)?)));
    a.set_native_fn("watchtower", |h: Dynamic| Ok(arch::watchtower(num(&h)?)));
    a.set_native_fn("house", |seed: Dynamic| Ok(arch::house(num(&seed)? as u64)));
    a.set_native_fn("pagoda", |floors: Dynamic| {
        Ok(arch::pagoda(count(&floors, "floors")?))
    });
    e.register_static_module("arch", a.into());
}

fn palette(a: &Array) -> Res<[Rgb; 3]> {
    if a.len() != 3 {
        return err("palette: [below, side, top] colors");
    }
    Ok([rgb(&a[0])?, rgb(&a[1])?, rgb(&a[2])?])
}

fn register_checks(e: &mut Engine) {
    // geometric report as a map (same keys as the build JSON)
    e.register_fn("check", |m: &mut Mesh| -> Res<Dynamic> {
        let r = geomeshy_validation::check::report(m, None)?;
        rhai::serde::to_dynamic(r)
    });
    // clothing layer check for extra_checks(m): outer mesh vs inner sdf
    e.register_fn(
        "penetration",
        |outer: Mesh, inner: Sdf, tol: Dynamic| -> Res<Dynamic> {
            let r = geomeshy_validation::check::penetration(&outer, |p| inner.eval(p), num(&tol)?);
            rhai::serde::to_dynamic(r)
        },
    );
}

/// Register the whole GeoMeshy API on an engine.
pub fn register(e: &mut Engine) {
    register_math(e);
    register_scene(e);
    register_prims(e);
    register_mesh(e);
    register_sdf(e);
    register_procedural(e);
    register_checks(e);
    register_surface(e);
    register_spatial(e);
    register_sculpt(e);
    register_face_surfaces(e);
    register_facial(e);
    register_facial_edit(e);
    register_refinement(e);
    register_repair(e);
    register_optimize(e);
    register_uv(e);
    register_deform(e);
    register_rig(e);
    register_human(e);
    register_sewing(e);
    register_animation(e);
    register_cloth(e);
    register_strands(e);
    register_skeleton(e);
    crate::asset::register_asset(e);
    crate::puppet::register_animation(e);
}

/// Surface detail without UVs: displacement, 3D noise, baked occlusion, grain.
fn register_surface(e: &mut Engine) {
    use geomeshy_mesh::surface;
    // f(point, normal) -> meters along the normal
    e.register_fn(
        "displace",
        |ctx: NativeCallContext, m: &mut Mesh, f: FnPtr| -> Res<Mesh> {
            let mut failure = None;
            let out = surface::displace(m, |p, n| {
                if failure.is_some() {
                    return 0.0;
                }
                match f.call_within_context::<Dynamic>(&ctx, (p, n)).and_then(|d| num(&d)) {
                    Ok(x) => x,
                    Err(e) => {
                        failure = Some(e);
                        0.0
                    }
                }
            });
            match failure {
                Some(e) => Err(e),
                None => Ok(out),
            }
        },
    );
    // Noise displacement: amplitude (m), features per meter, seed.
    e.register_fn(
        "displace_noise",
        |m: &mut Mesh, amount: Dynamic, scale: Dynamic, seed: INT| -> Res<Mesh> {
            let (a, s) = (num(&amount)?, num(&scale)?);
            Ok(surface::displace(m, |p, _| a * surface::fbm3(p * s, seed, 4)))
        },
    );
    e.register_fn("noise3", |p: Dynamic, seed: INT| -> Res<f64> {
        Ok(surface::noise3(pt(&p)?, seed))
    });
    e.register_fn("fbm3", |p: Dynamic, seed: INT, octaves: INT| -> Res<f64> {
        Ok(surface::fbm3(pt(&p)?, seed, octaves.clamp(1, 8) as u32))
    });
    e.register_fn(
        "occlusion",
        |m: &mut Mesh, radius: Dynamic, strength: Dynamic| -> Res<Mesh> {
            let r = num(&radius)?;
            if !(0.0..=2.0).contains(&r) {
                return err("occlusion: radius must be 0..2 m");
            }
            Ok(surface::occlusion(m, r, num(&strength)?))
        },
    );
    e.register_fn(
        "grain",
        |m: &mut Mesh, scale: Dynamic, amount: Dynamic, seed: INT| -> Res<Mesh> {
            Ok(surface::grain(m, num(&scale)?, num(&amount)?, seed))
        },
    );
}

fn serr<T>(r: Result<T, String>) -> Res<T> {
    r.map_err(|m| m.into())
}

fn points_out(v: Vec<Vec3>) -> Array {
    v.into_iter().map(Dynamic::from).collect()
}

/// `n`, `[sx, sy]`, or a list of either (one per path point) -> `[sx, sy]` list.
fn scales(d: &Dynamic) -> Res<Vec<[f64; 2]>> {
    if let Ok(x) = num(d) {
        return Ok(vec![[x, x]]);
    }
    let a = d.read_lock::<Array>().ok_or("scale: a number, [sx, sy] or a list of them")?;
    if a.len() == 2 && a.iter().all(|x| num(x).is_ok()) {
        return Ok(vec![[num(&a[0])?, num(&a[1])?]]);
    }
    a.iter()
        .map(|x| {
            if let Ok(v) = num(x) {
                return Ok([v, v]);
            }
            let q = x.read_lock::<Array>().ok_or("scale: a number or [sx, sy]")?;
            if q.len() != 2 {
                return err("scale: a number or [sx, sy]");
            }
            Ok([num(&q[0])?, num(&q[1])?])
        })
        .collect()
}

/// Curves, profile sweeps, lofts and the node-and-edge skeleton graph.
fn register_skeleton(e: &mut Engine) {
    use geomeshy_curves::{self as curves, Profile, SweepSpec};
    use geomeshy_skeleton::{BuildOptions, Interp, SkeletonGraph};

    // Curves -> point lists usable by tube(), sweep_profile() and loft().
    reg!(e, "bezier_curve", |c, n| Ok(points_out(serr(curves::bezier(
        &points(&c)?,
        count(&n, "samples")?
    ))?)));
    reg!(e, "catmull_rom", |c, n| Ok(points_out(serr(curves::catmull_rom(
        &points(&c)?,
        count(&n, "samples per segment")?
    ))?)));
    reg!(e, "bspline", |c, d, n| Ok(points_out(serr(curves::bspline(
        &points(&c)?,
        count(&d, "degree")?,
        count(&n, "samples")?
    ))?)));
    reg!(e, "resample_curve", |c, n| Ok(points_out(serr(curves::resample(
        &points(&c)?,
        count(&n, "samples")?
    ))?)));
    reg!(e, "curve_length", |c| Ok(curves::length(&points(&c)?)));

    // Profiles: closed 2D cross-sections in meters.
    e.register_type_with_name::<Profile>("Profile")
        .register_get("count", |p: &mut Profile| p.len() as INT);
    reg!(e, "ellipse_profile", |rx, ry, n| Ok(serr(Profile::ellipse(
        num(&rx)?,
        num(&ry)?,
        count(&n, "points")?
    ))?));
    reg!(e, "superellipse_profile", |rx, ry, x, n| Ok(serr(Profile::superellipse(
        num(&rx)?,
        num(&ry)?,
        num(&x)?,
        count(&n, "points")?
    ))?));
    reg!(e, "rect_profile", |w, h| Ok(serr(Profile::rect(num(&w)?, num(&h)?))?));
    reg!(e, "profile", |pts| Ok(serr(Profile::new(
        pair_list(&pts)?.into_iter().map(|(x, y)| [x, y]).collect()
    ))?));
    e.register_fn("resample", |p: &mut Profile, n: INT| -> Res<Profile> {
        serr(p.resample(n.max(0) as usize))
    });
    e.register_fn("lerp", |a: &mut Profile, b: Profile, t: Dynamic| -> Res<Profile> {
        serr(a.lerp(&b, num(&t)?))
    });

    let sweep = |path: Dynamic, p: Profile, sc: Dynamic, twist: f64, c: Rgb| -> Res<Mesh> {
        let spec = SweepSpec { profile: &p, end_profile: None, scale: scales(&sc)?, twist_deg: twist, caps: true, reference: None };
        Ok(serr(curves::sweep(&points(&path)?, &spec, c))?.mesh)
    };
    e.register_fn("sweep_profile", move |path: Dynamic, p: Profile, sc: Dynamic| {
        sweep(path, p, sc, 0.0, DEFAULT_COLOR)
    });
    e.register_fn("sweep_profile", move |path: Dynamic, p: Profile, sc: Dynamic, twist: Dynamic| {
        sweep(path, p, sc, num(&twist)?, DEFAULT_COLOR)
    });
    e.register_fn(
        "sweep_profile",
        move |path: Dynamic, p: Profile, sc: Dynamic, twist: Dynamic, c: Dynamic| {
            sweep(path, p, sc, num(&twist)?, rgb(&c)?)
        },
    );
    e.register_fn("sweep_profile_open", |path: Dynamic, p: Profile, sc: Dynamic, twist: Dynamic, c: Dynamic| -> Res<Mesh> {
        let spec = SweepSpec { profile: &p, end_profile: None, scale: scales(&sc)?,
            twist_deg: num(&twist)?, caps: false, reference: None };
        Ok(serr(curves::sweep(&points(&path)?, &spec, rgb(&c)?))?.mesh)
    });
    // One profile per path point, e.g. a limb that turns from a box into a cylinder.
    e.register_fn("loft", |path: Dynamic, profiles: Array| -> Res<Mesh> {
        let path = points(&path)?;
        let profs: Vec<Profile> = profiles
            .into_iter()
            .map(|d| d.try_cast::<Profile>().ok_or_else(|| "loft: expected a list of profiles".into()))
            .collect::<Result<_, Box<EvalAltResult>>>()?;
        if profs.len() != path.len() {
            return err("loft: one profile per path point");
        }
        let n = profs.iter().map(Profile::len).max().unwrap_or(3);
        let fr = serr(curves::frames(&path))?;
        let sections = fr
            .iter()
            .zip(&profs)
            .map(|(f, p)| {
                Ok(curves::Section { origin: f.pos, u: f.normal, v: f.binormal, ring: p.resample(n)? })
            })
            .collect::<Result<Vec<_>, String>>();
        Ok(serr(curves::loft(&serr(sections)?, true, DEFAULT_COLOR))?.mesh)
    });

    // Skeleton graph: named nodes with radius, connected by edges, built into limbs.
    e.register_type_with_name::<SkeletonGraph>("SkeletonGraph")
        .register_get("node_count", |g: &mut SkeletonGraph| g.nodes.len() as INT)
        .register_get("edge_count", |g: &mut SkeletonGraph| g.edges.len() as INT);
    e.register_fn("skeleton_graph", SkeletonGraph::new);
    e.register_fn("node", |g: &mut SkeletonGraph, name: &str, p: Dynamic, r: Dynamic| -> Res<()> {
        serr(g.add_node(name, pt(&p)?, num(&r)?))
    });
    e.register_fn(
        "node",
        |g: &mut SkeletonGraph, name: &str, p: Dynamic, r: Dynamic, w: Dynamic, d: Dynamic| -> Res<()> {
            serr(g.add_node(name, pt(&p)?, num(&r)?))?;
            serr(g.set_profile(name, num(&w)?, num(&d)?))
        },
    );
    e.register_fn("profile", |g: &mut SkeletonGraph, name: &str, w: Dynamic, d: Dynamic| -> Res<()> {
        serr(g.set_profile(name, num(&w)?, num(&d)?))
    });
    e.register_fn("edge", |g: &mut SkeletonGraph, a: &str, b: &str| -> Res<()> { serr(g.add_edge(a, b)) });
    e.register_fn("chain", |g: &mut SkeletonGraph, names: Array| -> Res<()> {
        let names: Vec<String> = names.into_iter().map(|d| d.to_string()).collect();
        serr(g.chain(&names))
    });
    e.register_fn("mirror_x", |g: &mut SkeletonGraph| -> Res<()> { serr(g.mirror_x()) });
    let build = |g: &SkeletonGraph, o: Map| -> Res<Mesh> {
        let mut opt = BuildOptions::default();
        for (k, v) in &o {
            match k.as_str() {
                "sides" => opt.sides = count(v, "sides")?,
                "samples" => opt.samples = count(v, "samples")?,
                "color" => opt.color = rgb(v)?,
                "joints" => opt.joints = v.as_bool().map_err(|_| "joints: true or false")?,
                "interpolation" => {
                    opt.interpolation = match v.clone().into_string()?.as_str() {
                        "linear" => Interp::Linear,
                        "catmull_rom" => Interp::CatmullRom,
                        other => return err(format!("interpolation: 'linear' or 'catmull_rom', got '{other}'")),
                    }
                }
                other => return err(format!("build: unknown option '{other}'")),
            }
        }
        serr(g.build(&opt))
    };
    e.register_fn("build", move |g: &mut SkeletonGraph| build(g, Map::new()));
    e.register_fn("build", move |g: &mut SkeletonGraph, o: Map| build(g, o));

    // Organic exterior surface from the graph, preserving the existing build API.
    fn skin_options(o: Map) -> Res<geomeshy_skeleton::SkinOptions> {
        let mut opt = geomeshy_skeleton::SkinOptions::default();
        for (k, v) in &o {
            match k.as_str() {
                "resolution" => opt.resolution = num(v)?,
                "smoothness" => opt.smoothness = num(v)?,
                "offset" => opt.offset = num(v)?,
                "samples" => opt.samples = count(v, "samples")?,
                "relax" => opt.relax = count(v, "relax")?,
                "max_triangles" => opt.max_triangles = count(v, "max_triangles")?,
                "max_cells" => opt.max_cells = count(v, "max_cells")?,
                "sampling_budget" => {
                    // Rhai integers are signed; reject negative values before conversion.
                    let value = v.as_int().map_err(|_| -> Box<EvalAltResult> {
                        "skin: sampling_budget must be a positive integer".into()
                    })?;
                    opt.sampling_budget = u64::try_from(value).map_err(|_| -> Box<EvalAltResult> {
                        "skin: sampling_budget must be a positive integer".into()
                    })?;
                }
                "color" => opt.color = rgb(v)?,
                "interpolation" => {
                    opt.interpolation = match v.clone().into_string()?.as_str() {
                        "linear" => Interp::Linear,
                        "catmull_rom" => Interp::CatmullRom,
                        other => return err(format!("skin: unknown interpolation '{other}'")),
                    };
                }
                other => return err(format!("skin: unknown option '{other}'")),
            }
        }
        Ok(opt)
    }
    e.register_fn("skin_wrap", |g: &mut SkeletonGraph| -> Res<Mesh> {
        serr(g.skin_wrap(&geomeshy_skeleton::SkinOptions::default()))
    });
    e.register_fn("skin_wrap", |g: &mut SkeletonGraph, o: Map| -> Res<Mesh> {
        serr(g.skin_wrap(&skin_options(o)?))
    });
    e.register_fn("skin_field", |g: &mut SkeletonGraph| -> Res<Sdf> {
        serr(g.skin_field(&geomeshy_skeleton::SkinOptions::default()))
    });
    e.register_fn("skin_field", |g: &mut SkeletonGraph, o: Map| -> Res<Sdf> {
        serr(g.skin_field(&skin_options(o)?))
    });

}

fn register_sculpt(e: &mut Engine) {
    use geomeshy_mesh::sculpt::Brush;
    let brush = |p: Dynamic, r: Dynamic| -> Res<Brush> {
        let radii = match num(&r) {
            Ok(x) => Vec3::new(x,x,x),
            Err(_) => pt(&r)?,
        };
        serr(Brush::new(pt(&p)?,radii))
    };
    e.register_fn("sculpt_inflate", move |m: &mut Mesh, p: Dynamic, r: Dynamic, amount: Dynamic| -> Res<Mesh> {
        serr(m.sculpt_inflate(brush(p,r)?,num(&amount)?))
    });
    e.register_fn("sculpt_grab", move |m: &mut Mesh, p: Dynamic, r: Dynamic, delta: Dynamic| -> Res<Mesh> {
        serr(m.sculpt_grab(brush(p,r)?,pt(&delta)?))
    });
    e.register_fn("sculpt_crease", |m: &mut Mesh, a: Dynamic, b: Dynamic, r: Dynamic, depth: Dynamic| -> Res<Mesh> {
        serr(m.sculpt_crease(pt(&a)?,pt(&b)?,num(&r)?,num(&depth)?))
    });
    e.register_fn("sculpt_smooth", move |m: &mut Mesh, p: Dynamic, r: Dynamic, s: Dynamic, n: Dynamic| -> Res<Mesh> {
        serr(m.sculpt_smooth(brush(p,r)?,num(&s)?,count(&n,"iterations")?))
    });
    e.register_fn("gaussian_deform", |m: &mut Mesh, p: Dynamic, sigma: Dynamic, delta: Dynamic| -> Res<Mesh> {
        serr(m.gaussian_deform(pt(&p)?,pt(&sigma)?,pt(&delta)?))
    });
    e.register_fn("bezier_patch", |ctrl: Dynamic, u: Dynamic, v: Dynamic, color: Dynamic| -> Res<Mesh> {
        let p: [Vec3;16] = points(&ctrl)?.try_into()
            .map_err(|_| -> Box<EvalAltResult> { "bezier_patch: expected 16 control points".into() })?;
        serr(geomeshy_mesh::patch::bezier_patch(&p,count(&u,"u subdivisions")?,count(&v,"v subdivisions")?,rgb(&color)?))
    });
}

fn register_spatial(e: &mut Engine) {
    use geomeshy_mesh::spatial::{Bvh, SurfaceHit};
    fn hit_map(h: Option<SurfaceHit>) -> Dynamic {
        let Some(h)=h else { return Dynamic::UNIT; };
        let mut m=Map::new();
        m.insert("face".into(),Dynamic::from(h.face as INT));
        m.insert("point".into(),Dynamic::from(h.point));
        m.insert("normal".into(),Dynamic::from(h.normal));
        m.insert("barycentric".into(),Dynamic::from_array(h.barycentric.into_iter().map(Dynamic::from_float).collect()));
        m.insert("distance".into(),Dynamic::from_float(h.distance));
        Dynamic::from_map(m)
    }
    e.register_type_with_name::<Bvh>("Bvh")
        .register_get("triangle_count",|b:&mut Bvh|b.triangle_count() as INT)
        .register_get("node_count",|b:&mut Bvh|b.node_count() as INT);
    e.register_fn("bvh",|m:&mut Mesh|->Res<Bvh>{serr(Bvh::new(m))});
    use geomeshy_mesh::spatial::SolidIndex;
    e.register_type_with_name::<SolidIndex>("SolidIndex");
    e.register_fn("solid_index",|m:&mut Mesh|->Res<SolidIndex>{serr(SolidIndex::new(m))});
    e.register_fn("signed_distance",|s:&mut SolidIndex,p:Dynamic|->Res<f64>{serr(s.signed_distance(pt(&p)?))});
    e.register_fn("contains_point",|s:&mut SolidIndex,p:Dynamic|->Res<bool>{serr(s.contains(pt(&p)?))});
    e.register_fn("unsigned_distance",|b:&mut Bvh,p:Dynamic|->Res<f64>{serr(b.unsigned_distance(pt(&p)?))});
    e.register_fn("raycast_all",|b:&mut Bvh,o:Dynamic,d:Dynamic,max:Dynamic,cull:bool|->Res<Array>{
        let hits=serr(b.raycast_all(pt(&o)?,pt(&d)?,num(&max)?,cull))?;
        if hits.len()>50_000{return err("raycast_all: Rhai output limited to 50k hits");}
        Ok(hits.into_iter().map(|h|hit_map(Some(h))).collect())
    });

    e.register_fn("nearest_surface",|b:&mut Bvh,p:Dynamic,max:Dynamic|->Res<Dynamic>{
        Ok(hit_map(serr(b.nearest(pt(&p)?,num(&max)?))?))
    });
    e.register_fn("raycast",|b:&mut Bvh,o:Dynamic,d:Dynamic,max:Dynamic,cull:bool|->Res<Dynamic>{
        Ok(hit_map(serr(b.raycast(pt(&o)?,pt(&d)?,num(&max)?,cull))?))
    });

    use geomeshy_mesh::projection::{ProjectionMode,ProjectionOptions};
    fn projection_options(o:Map)->Res<ProjectionOptions> {
        let mut opt=ProjectionOptions{max_distance:1.0,offset:0.0,strength:1.0};
        for (k,v) in &o {
            match k.as_str() {
                "max_distance"=>opt.max_distance=num(v)?,
                "offset"=>opt.offset=num(v)?,
                "strength"=>opt.strength=num(v)?,
                other=>return err(format!("projection: unknown option '{other}'")),
            }
        }
        Ok(opt)
    }
    e.register_fn("shrinkwrap",|m:&mut Mesh,b:Bvh,o:Map|->Res<Mesh>{
        serr(m.project_surface(&b,projection_options(o)?,ProjectionMode::Nearest))
    });
    e.register_fn("project_along",|m:&mut Mesh,b:Bvh,d:Dynamic,both:bool,cull:bool,o:Map|->Res<Mesh>{
        let mode=ProjectionMode::Directional{direction:pt(&d)?,both_directions:both,cull_backfaces:cull};
        serr(m.project_surface(&b,projection_options(o)?,mode))
    });
    e.register_fn("surface_correspondence",|m:&mut Mesh,b:Bvh,max:Dynamic|->Res<Array>{
        if m.v.len()>50_000 {return err("surface_correspondence: Rhai output limited to 50k vertices");}
        Ok(serr(m.surface_correspondence(&b,num(&max)?,ProjectionMode::Nearest))?.into_iter().map(hit_map).collect())
    });
    e.register_fn("transfer_face_colors",|m:&mut Mesh,target:Mesh,max:Dynamic|->Res<Mesh>{
        serr(m.transfer_face_colors(&target,num(&max)?))
    });

}

fn register_deform(e:&mut Engine){
    use geomeshy_mesh::deform::{Lattice,RbfField};
    e.register_type_with_name::<geomeshy_curves::SpineField>("SpineField");
    e.register_fn("spine_field",|path:Dynamic,lo:Dynamic,hi:Dynamic|->Res<geomeshy_curves::SpineField>{
        serr(geomeshy_curves::SpineField::new(&points(&path)?,num(&lo)?,num(&hi)?))
    });
    e.register_fn("spine_deform",|m:&mut Mesh,f:geomeshy_curves::SpineField|->Res<Mesh>{
        serr(f.deform(m))
    });

    e.register_type_with_name::<Lattice>("Lattice")
        .register_get("control_count",|l:&mut Lattice|l.control_count() as INT);
    e.register_fn("lattice",|lo:Dynamic,hi:Dynamic,nx:Dynamic,ny:Dynamic,nz:Dynamic|->Res<Lattice>{
        serr(Lattice::new(pt(&lo)?,pt(&hi)?,[count(&nx,"nx")?,count(&ny,"ny")?,count(&nz,"nz")?]))
    });
    e.register_fn("set_offset",|l:&mut Lattice,i:Dynamic,j:Dynamic,k:Dynamic,p:Dynamic|->Res<()>{
        serr(l.set(count(&i,"i")?,count(&j,"j")?,count(&k,"k")?,pt(&p)?))
    });
    e.register_fn("lattice_deform",|m:&mut Mesh,l:Lattice|->Res<Mesh>{serr(m.lattice_deform(&l))});
    e.register_type_with_name::<RbfField>("RbfField");
    e.register_fn("rbf_field",|c:Dynamic,d:Dynamic,s:Dynamic,r:Dynamic|->Res<RbfField>{
        serr(RbfField::fit(&points(&c)?,&points(&d)?,num(&s)?,num(&r)?))
    });
    e.register_fn("rbf_deform",|m:&mut Mesh,f:RbfField|->Res<Mesh>{serr(m.rbf_deform(&f))});
    e.register_fn("geodesic_grab",|m:&mut Mesh,seeds:Array,r:Dynamic,d:Dynamic|->Res<Mesh>{
        let seeds=seeds.iter().map(|v|count(v,"seed vertex")).collect::<Res<Vec<_>>>()?;
        serr(m.geodesic_grab(&seeds,num(&r)?,pt(&d)?))
    });
    e.register_fn("laplacian_deform",|m:&mut Mesh,ids:Array,offsets:Dynamic,n:Dynamic|->Res<Mesh>{
        let ids=ids.iter().map(|v|count(v,"anchor vertex")).collect::<Res<Vec<_>>>()?;
        let offsets=points(&offsets)?;
        if ids.len()!=offsets.len(){return err("laplacian_deform: one offset per anchor");}
        let anchors:Vec<_>=ids.into_iter().zip(offsets).collect();
        serr(m.laplacian_deform(&anchors,count(&n,"iterations")?))
    });
}

fn register_rig(e:&mut Engine){
    use geomeshy_mesh::rig::{Rig,Pose,Skin};
    e.register_type_with_name::<Rig>("Rig")
        .register_get("bone_count",|r:&mut Rig|r.bones().len() as INT);
    e.register_fn("rig",Rig::new);
    e.register_fn("bone",|r:&mut Rig,name:&str,parent:&str,p:Dynamic,tip:Dynamic|->Res<()>{
        serr(r.add(name,if parent.is_empty(){None}else{Some(parent)},pt(&p)?,pt(&tip)?))
    });
    e.register_type_with_name::<Pose>("Pose");
    e.register_fn("bind_pose",|r:&mut Rig|->Res<Pose>{serr(r.pose())});
    e.register_fn("rotate_bone",|p:&mut Pose,name:&str,axis:Dynamic,degrees:Dynamic|->Res<()>{
        serr(p.rotate(name,pt(&axis)?,num(&degrees)?))
    });
    e.register_fn("translate_bone",|p:&mut Pose,name:&str,d:Dynamic|->Res<()>{
        serr(p.translate(name,pt(&d)?))
    });
    e.register_fn("joint_position",|p:&mut Pose,name:&str|->Res<Vec3>{serr(p.joint_position(name))});
    e.register_type_with_name::<Skin>("Skin")
        .register_get("vertex_count",|s:&mut Skin|s.weights().len() as INT);
    e.register_fn("bind_distance",|m:&mut Mesh,r:Rig,radius:Dynamic,power:Dynamic|->Res<Skin>{
        serr(Skin::bind_distance(m,&r,num(&radius)?,num(&power)?))
    });
    e.register_fn("skin_weights",|s:&mut Skin,i:Dynamic|->Res<Map>{
        let i=count(&i,"vertex")?;
        let w=s.weights().get(i).ok_or("skin: vertex index out of range")?;
        let mut out=Map::new();
        out.insert("joints".into(),Dynamic::from_array(w.joints.iter().map(|&j|Dynamic::from(j as INT)).collect()));
        out.insert("weights".into(),Dynamic::from_array(w.weights.iter().map(|&w|Dynamic::from_float(w)).collect()));
        Ok(out)
    });
    e.register_fn("set_weights",|s:&mut Skin,i:Dynamic,joints:Array,weights:Array|->Res<()>{
        if joints.len()!=weights.len(){return err("skin: joint and weight counts differ");}
        let v=joints.iter().zip(&weights).map(|(j,w)|Ok((count(j,"joint")?,num(w)?))).collect::<Res<Vec<_>>>()?;
        serr(s.set_weights(count(&i,"vertex")?,&v))
    });
    e.register_fn("smooth_weights",|s:&mut Skin,strength:Dynamic,n:Dynamic|->Res<Skin>{
        serr(s.smooth(num(&strength)?,count(&n,"iterations")?))
    });
    e.register_fn("transfer_weights",|s:&mut Skin,target:Mesh,max:Dynamic|->Res<Skin>{
        serr(s.transfer(&target,num(&max)?))
    });
    e.register_fn("skin_pose",|s:&mut Skin,p:Pose|->Res<Mesh>{serr(s.deform(&p))});
    e.register_fn("rest_mesh",|s:&mut Skin|->Mesh{s.mesh().clone()});
    e.register_fn("pose_blend",|p:&mut Pose,other:Pose,t:Dynamic|->Res<Pose>{
        serr(p.blend(&other,num(&t)?))
    });
    e.register_fn("skin_pose_dual",|s:&mut Skin,p:Pose|->Res<Mesh>{serr(s.deform_dual_quaternion(&p))});
    e.register_fn("bind_geodesic",|m:&mut Mesh,r:Rig,seeds:Array,radius:Dynamic,power:Dynamic,max:Dynamic|->Res<Skin>{
        let seeds=seeds.iter().map(|s|{
            let arr=s.read_lock::<Array>().ok_or("bind_geodesic: expected array of seed index arrays")?;
            arr.iter().map(|v|count(v,"seed index")).collect::<Res<Vec<_>>>()
        }).collect::<Res<Vec<_>>>()?;
        serr(Skin::bind_geodesic(m,&r,&seeds,num(&radius)?,num(&power)?,num(&max)?))
    });

}

// Adult human body (MakeHuman base, CC0). Cuts and sections are written on the rest pose.
fn register_human(e: &mut Engine) {
    use geomeshy_human::{bone_names, expression_names, shape_names, Human, Options, Shell, Spot, Turn};
    fn entries(v: &Dynamic, what: &str) -> Res<Map> {
        v.clone().try_cast::<Map>().ok_or_else(|| format!("human: {what} must be a map of bones").into())
    }
    fn human_options(m: Map) -> Res<Options> {
        let mut o = Options::default();
        for (k, v) in &m {
            match k.as_str() {
                "height" => o.height = Some(num(v)?),
                "legs" => o.legs = num(v)?,
                "head" => o.head = num(v)?,
                "smooth" => o.smooth = count(v, "smooth")?,
                "trunk" | "leg" => {
                    let rows = v.clone().into_array().map_err(|_| format!("human: {k} must be a list of [height, width, depth, out, forward]"))?;
                    let rows = rows.iter().map(|r| {
                        let r = r.clone().into_array().map_err(|_| format!("human: {k} rows are [height, width, depth, out, forward]"))?;
                        let mut row = [0.0; 5];
                        if !(2..=5).contains(&r.len()) {
                            return Err(format!("human: {k} rows are [height, width, depth, out, forward]").into());
                        }
                        for (to, x) in row.iter_mut().zip(&r) { *to = num(x)?; }
                        Ok(row)
                    }).collect::<Res<Vec<_>>>()?;
                    if k == "trunk" { o.trunk = rows } else { o.leg = rows }
                }
                "levels" => for (name, y) in entries(v, "levels")? {
                    o.levels.insert(name.to_string(), num(&y)?);
                },
                "hand_l" => o.hands[0] = Some(crate::puppet::hand(v)?),
                "hand_r" => o.hands[1] = Some(crate::puppet::hand(v)?),
                "face" => for (name, x) in entries(v, "face")? {
                    o.face.insert(name.to_string(), num(&x)?);
                },
                "aim" | "twist" | "pose" => {}
                shape => {
                    o.shapes.insert(shape.into(), num(v)?);
                }
            }
        }
        if let Some(v) = m.get("aim") {
            for (bone, d) in entries(v, "aim")? {
                o.pose.push((bone.to_string(), Turn::Aim(pt(&d)?)));
            }
        }
        if let Some(v) = m.get("twist") {
            for (bone, d) in entries(v, "twist")? {
                o.pose.push((bone.to_string(), Turn::Twist(num(&d)?)));
            }
        }
        if let Some(v) = m.get("pose") {
            for (bone, d) in entries(v, "pose")? {
                let d = pt(&d)?;
                o.pose.push((bone.to_string(), Turn::Rotate(geomeshy_asset::rot(d.x, d.y, d.z))));
            }
        }
        Ok(o)
    }
    fn spot(s: Spot) -> Map {
        [("point".into(), Dynamic::from(s.point)), ("normal".into(), Dynamic::from(s.normal))].into()
    }
    fn names(n: Vec<&str>) -> Array {
        n.into_iter().map(|s| s.to_string().into()).collect()
    }
    e.register_type_with_name::<Human>("Human");
    // Also any name of human_shapes(), -1 to 1. aim: bone -> direction; twist: bone -> degrees; pose: bone -> [x, y, z] degrees;
    // face: #{ eyeBlink: 1, mouthSmileLeft: 0.4 }, names of human_expressions();
    // hand_l, hand_r: #{ fingers, palm } directions with curl 0-1, spread, or hold: radius of a bar
    e.register_fn("human", |o: Map| -> Res<Human> {
        let h = serr(Human::new(&human_options(o)?))?;
        // Only the body was asked for: nothing after this line matters.
        if crate::body::seen(&h) { err("the body is ready") } else { Ok(h) }
    });
    e.register_fn("human_shapes", || names(shape_names()));
    e.register_fn("human_expressions", || names(expression_names()));
    e.register_fn("human_bones", || names(bone_names()));
    // Layers: skin, eyes.
    e.register_fn("body", |h: &mut Human, color: Dynamic| -> Res<Mesh> { Ok(h.mesh(rgb(&color)?)) });
    e.register_fn("joint", |h: &mut Human, bone: &str| -> Res<Vec3> { serr(h.joint(bone, false)) });
    e.register_fn("rest_joint", |h: &mut Human, bone: &str| -> Res<Vec3> { serr(h.joint(bone, true)) });
    e.register_fn("turn_with", |h: &mut Human, bone: &str, direction: Dynamic| -> Res<Vec3> {
        serr(h.turn(bone, pt(&direction)?))
    });
    // What a hand holds, or its palm: #{ at, up, palm }, posed.
    e.register_fn("grip", |h: &mut Human, hand: &str| -> Res<Map> {
        let g = serr(h.grip(hand))?;
        Ok([("at".into(), Dynamic::from(g.at)), ("up".into(), Dynamic::from(g.up)), ("palm".into(), Dynamic::from(g.palm))].into())
    });
    // Eyeball "l" or "r": #{ center, radius, gaze }, to draw an iris on.
    e.register_fn("eye", |h: &mut Human, side: &str| -> Res<Map> {
        let g = serr(h.eye(left(side)?))?;
        Ok([("center".into(), Dynamic::from(g.center)), ("radius".into(), Dynamic::from_float(g.radius)), ("gaze".into(), Dynamic::from(g.gaze))].into())
    });
    // Skin at a rest position: #{ point, normal } on the posed body.
    e.register_fn("skin_point", |h: &mut Human, rest: Dynamic| -> Res<Map> {
        Ok(spot(serr(h.nearest(pt(&rest)?))?))
    });
    // Ray in the REST pose, result #{ point, normal } on the posed body. For a ray at the body as it stands: posed_cast.
    e.register_fn("skin_cast", |h: &mut Human, from: Dynamic, direction: Dynamic| -> Res<Map> {
        Ok(spot(serr(h.cast(pt(&from)?, pt(&direction)?))?))
    });
    // Ray at the body as it stands, such as from a pixel of the drawing: #{ point, normal, rest }.
    e.register_fn("posed_cast", |h: &mut Human, from: Dynamic, direction: Dynamic| -> Res<Map> {
        let (s, rest) = serr(h.posed_cast(pt(&from)?, pt(&direction)?))?;
        let mut m = spot(s);
        m.insert("rest".into(), Dynamic::from(rest));
        Ok(m)
    });
    // Rest point where a ray from inside the body, usually a bone, leaves the skin.
    e.register_fn("rest_around", |h: &mut Human, center: Dynamic, direction: Dynamic| -> Res<Vec3> {
        serr(h.around(pt(&center)?, pt(&direction)?))
    });
    e.register_fn("rest_cast", |h: &mut Human, from: Dynamic, direction: Dynamic| -> Res<Vec3> {
        serr(h.land(pt(&from)?, pt(&direction)?))
    });
    fn left(side: &str) -> Res<bool> {
        match side {
            "l" => Ok(true),
            "r" => Ok(false),
            _ => err(format!("side is \"l\" or \"r\", not \"{side}\"")),
        }
    }
    // Rest skin by angle and height. Angles: 0 front, 90 her left, 180 back, around the middle between belly and back.
    e.register_fn("rest_trunk", |h: &mut Human, angle: Dynamic, y: Dynamic| -> Res<Vec3> { serr(h.rest_trunk(num(&angle)?, num(&y)?)) });
    // side "l" or "r". Angles: 0 front, 90 outside, 180 back, -90 inside, around the bone, which is not the middle of the calf.
    e.register_fn("rest_leg", |h: &mut Human, side: &str, angle: Dynamic, y: Dynamic| -> Res<Vec3> {
        serr(h.rest_leg(left(side)?, num(&angle)?, num(&y)?))
    });
    // along: 0 shoulder, 1 elbow, 2 wrist.
    e.register_fn("rest_arm", |h: &mut Human, side: &str, angle: Dynamic, along: Dynamic| -> Res<Vec3> {
        serr(h.rest_arm(left(side)?, num(&angle)?, num(&along)?))
    });
    // Path of a belt or cuff: #{ points, normals }, closed, from the front.
    e.register_fn(
        "section",
        |h: &mut Human, center: Dynamic, normal: Dynamic, samples: Dynamic| -> Res<Map> {
            let s = serr(h.section(pt(&center)?, pt(&normal)?, count(&samples, "samples")?))?;
            let list = |f: fn(&Spot) -> Vec3| Dynamic::from_array(s.iter().map(|x| Dynamic::from(f(x))).collect());
            Ok([("points".into(), list(|x| x.point)), ("normals".into(), list(|x| x.normal))].into())
        },
    );
    // inside(rest_point, region) > 0 keeps the cloth; gap is meters or a function like inside.
    e.register_fn("garment", |ctx: NativeCallContext, h: &mut Human, inside: FnPtr, o: Map| -> Res<Mesh> {
        let mut shell = Shell { thickness: 0.003, smooth: 2, color: [1.0; 3] };
        let mut gap = Dynamic::from_float(0.004);
        for (k, v) in &o {
            match k.as_str() {
                "gap" => gap = v.clone(),
                "thickness" => shell.thickness = num(v)?,
                "smooth" => shell.smooth = count(v, "smooth")?,
                "color" => shell.color = rgb(v)?,
                other => return err(format!("garment: unknown option '{other}'; use gap, thickness, smooth or color")),
            }
        }
        let call = |f: &FnPtr, p: Vec3, region: &'static str| -> Res<f64> {
            num(&f.call_within_context::<Dynamic>(&ctx, (p, region))?)
        };
        let lift = gap.clone().try_cast::<FnPtr>();
        let flat = if lift.is_none() { num(&gap)? } else { 0.0 };
        h.garment(
            |p, r| call(&inside, p, r),
            |p, r| lift.as_ref().map_or(Ok(flat), |f| call(f, p, r)),
            &shell,
        )
    });
    e.register_fn("human_skin", |h: &mut Human, color: Dynamic| -> Res<geomeshy_mesh::rig::Skin> {
        serr(h.skin(rgb(&color)?))
    });
}

/// A sewing table, with the body its panels are drafted on.
#[derive(Clone)]
struct Tailor {
    human: Option<geomeshy_human::Human>,
    table: geomeshy_mesh::sewing::Sewing,
}

// Clothes from flat pattern pieces: draft or draw them, sew their edges, drape them.
fn register_sewing(e: &mut Engine) {
    use geomeshy_human::Human;
    use geomeshy_mesh::sewing::{drape_layers, Draped, DrapeOptions, LayerOptions, PieceOptions, Sewing, Spot, P2};
    fn pair(v: &Dynamic) -> Res<P2> {
        let a = v.read_lock::<Array>().ok_or("sewing: expected [a, b]")?;
        if a.len() != 2 {
            return err("sewing: expected [a, b]");
        }
        Ok([num(&a[0])?, num(&a[1])?])
    }
    fn pairs(v: &Dynamic) -> Res<Vec<P2>> {
        v.read_lock::<Array>().ok_or("sewing: expected a list of [x, y]")?.iter().map(pair).collect()
    }
    fn flag(v: &Dynamic) -> Res<bool> {
        v.as_bool().or_else(|t| err(format!("sewing: expected true or false, got {t}")))
    }
    fn piece_option(o: &mut PieceOptions, k: &str, v: &Dynamic) -> Res<bool> {
        match k {
            "pull" => o.pull = pt(v)?,
            "stiff" => o.stiff = num(v)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
    fn spot(s: Spot) -> Map {
        [("point".into(), Dynamic::from(s.point)), ("normal".into(), Dynamic::from(s.normal))].into()
    }
    e.register_type_with_name::<Tailor>("Sewing").register_type_with_name::<Draped>("Draped");
    e.register_fn("sewing", |h: Human| -> Res<Tailor> {
        Ok(Tailor { table: serr(Sewing::new(&h.surface()))?, human: Some(h) })
    });
    e.register_fn("sewing", |body: Mesh| -> Res<Tailor> { Ok(Tailor { human: None, table: serr(Sewing::new(&body))? }) });
    // Panel drafted on the human: at(u, v) returns a rest point, u to the right as seen from
    // outside, v down. Edges: left, right, top, bottom.
    e.register_fn("panel", |ctx: NativeCallContext, s: &mut Tailor, name: &str, at: FnPtr, o: Map| -> Res<()> {
        let (mut grid, mut lift, mut taut, mut ease) = ([9, 13], 0.02, 3, [1.0; 2]);
        let mut p = PieceOptions::default();
        let mut room = Dynamic::from_float(0.0);
        for (k, v) in &o {
            match k.as_str() {
                "room" => room = v.clone(),
                "grid" => grid = pair(v)?.map(|x| x.clamp(2.0, 80.0) as usize),
                "lift" => lift = num(v)?,
                "taut" => taut = count(v, "taut")?.min(200),
                "ease" => ease = num(v).map(|x| [x; 2]).or_else(|_| pair(v))?,
                k if piece_option(&mut p, k, v)? => {}
                other => return err(format!("panel: unknown option '{other}'; use grid, room, lift, taut, ease, pull or stiff")),
            }
        }
        let Some(h) = &s.human else {
            return err("panel: needs sewing(human); draw a piece() instead");
        };
        let [nu, nv] = grid;
        let (mut points, mut rooms) = (Vec::with_capacity(nu * nv), Vec::with_capacity(nu * nv));
        let varied = room.clone().try_cast::<FnPtr>();
        let even = if varied.is_none() { num(&room)? } else { 0.0 };
        for j in 0..nv {
            for i in 0..nu {
                let (u, v) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
                points.push(pt(&at.call_within_context::<Dynamic>(&ctx, (u, v))?)?);
                rooms.push(match &varied {
                    Some(f) => num(&f.call_within_context::<Dynamic>(&ctx, (u, v))?)?,
                    None => even,
                });
            }
        }
        let mut d = serr(h.draft(&points, &rooms, nu, nv, lift, taut))?;
        d.ease = ease;
        serr(s.table.panel(name, &d, &p))
    });
    // Free piece: edges [[name, [[x, y], ...]], ...] in order; place(x, y) puts it in space.
    e.register_fn("piece", |ctx: NativeCallContext, s: &mut Tailor, name: &str, edges: Array, o: Map| -> Res<()> {
        let edges = edges
            .iter()
            .map(|e| {
                let e = e.read_lock::<Array>().ok_or("piece: an edge is [name, points]")?;
                if e.len() != 2 {
                    return err("piece: an edge is [name, points]");
                }
                Ok((e[0].clone().into_string()?, pairs(&e[1])?))
            })
            .collect::<Res<Vec<_>>>()?;
        let (mut place, mut holes, mut p) = (None, Vec::new(), PieceOptions::default());
        for (k, v) in &o {
            match k.as_str() {
                "place" => place = v.clone().try_cast::<FnPtr>(),
                "holes" => {
                    let a = v.read_lock::<Array>().ok_or("piece: holes is a list of loops")?;
                    holes = a.iter().map(pairs).collect::<Res<_>>()?;
                }
                k if piece_option(&mut p, k, v)? => {}
                other => return err(format!("piece: unknown option '{other}'; use place, holes, pull or stiff")),
            }
        }
        let Some(place) = place else { return err("piece: place must be a function |x, y| of the pattern") };
        s.table.piece(name, &edges, &holes, |q| pt(&place.call_within_context::<Dynamic>(&ctx, (q[0], q[1]))?), &p)
    });
    // "piece.edge" to "piece.edge"; parts are [from, to], reversed to turn the edge around.
    e.register_fn("sew", |s: &mut Tailor, a: &str, b: &str| -> Res<()> { serr(s.table.sew((a, 0.0, 1.0), (b, 0.0, 1.0))) });
    e.register_fn("sew", |s: &mut Tailor, a: &str, part_a: Dynamic, b: &str, part_b: Dynamic| -> Res<()> {
        let (x, y) = (pair(&part_a)?, pair(&part_b)?);
        serr(s.table.sew((a, x[0], x[1]), (b, y[0], y[1])))
    });
    e.register_fn("pin", |s: &mut Tailor, edge: &str, o: Map| -> Res<()> {
        let (mut part, mut path, mut release) = ([0.0, 1.0], None, false);
        for (k, v) in &o {
            match k.as_str() {
                "part" => part = pair(v)?,
                "path" => path = Some(points(v)?),
                "release" => release = flag(v)?,
                other => return err(format!("pin: unknown option '{other}'; use part, path or release")),
            }
        }
        serr(s.table.pin((edge, part[0], part[1]), path, release))
    });
    e.register_fn("wear_over", |s: &mut Tailor, worn: Draped| -> Res<()> { serr(s.table.wear_over(&worn)) });
    // The paper pattern: [#{ name, loops }], outline first, then holes, in meters.
    e.register_fn("pattern", |s: &mut Tailor| -> Array {
        let list = |r: Vec<P2>| Dynamic::from_array(r.iter().map(|q| Dynamic::from_array(vec![q[0].into(), q[1].into()])).collect());
        s.table
            .pattern()
            .into_iter()
            .map(|(name, loops)| {
                let m: Map = [("name".into(), name.into()), ("loops".into(), Dynamic::from_array(loops.into_iter().map(list).collect()))].into();
                Dynamic::from_map(m)
            })
            .collect()
    });
    e.register_fn("drape", |s: &mut Tailor, o: Map| -> Res<Draped> {
        let mut d = DrapeOptions::default();
        for (k, v) in &o {
            match k.as_str() {
                "res" => d.res = num(v)?,
                "sew" => d.sew = count(v, "sew")?,
                "settle" => d.settle = count(v, "settle")?,
                "substeps" => d.substeps = count(v, "substeps")?,
                "gravity" => d.gravity = num(v)?,
                "bend" => d.bend = num(v)?,
                "friction" => d.friction = num(v)?,
                "gap" => d.gap = num(v)?,
                "fold" => d.fold = flag(v)?,
                other => return err(format!("drape: unknown option '{other}'; use res, sew, settle, substeps, gravity, bend, friction, gap or fold")),
            }
        }
        serr(s.table.drape(&d))
    });
    // Clothes that hang together, inner first, and push each other: returns them in the same order.
    e.register_fn("drape_layers", |worn: Array, o: Map| -> Res<Array> {
        let worn = worn.into_iter().map(|w| w.try_cast::<Draped>().ok_or_else(|| "drape_layers: expected a list of draped clothes".into())).collect::<Res<Vec<_>>>()?;
        let mut d = LayerOptions::default();
        for (k, v) in &o {
            match k.as_str() {
                "settle" => d.settle = count(v, "settle")?,
                "substeps" => d.substeps = count(v, "substeps")?,
                "gap" => d.gap = num(v)?,
                other => return err(format!("drape_layers: unknown option '{other}'; use settle, substeps or gap")),
            }
        }
        Ok(serr(drape_layers(&worn, &d))?.into_iter().map(Dynamic::from).collect())
    });
    // How many pairs of triangles of two clothes cut each other; 0 is clean.
    e.register_fn("layer_crossings", |under: Draped, over: Draped| -> Res<INT> { Ok(serr(under.surface().crossings(&over.surface()))? as INT) });
    // Draped place of a pattern point: #{ point, normal }. a, b are (u, v) on a panel, (x, y) on a piece.
    e.register_fn("at", |d: &mut Draped, piece: &str, a: Dynamic, b: Dynamic, lift: Dynamic| -> Res<Map> {
        Ok(spot(serr(d.at(piece, [num(&a)?, num(&b)?], num(&lift)?))?))
    });
    // Line drawn on the pattern, as points on the draped cloth.
    e.register_fn("trace", |d: &mut Draped, piece: &str, line: Dynamic, lift: Dynamic| -> Res<Array> {
        let lift = num(&lift)?;
        pairs(&line)?.into_iter().map(|q| Ok(Dynamic::from(serr(d.at(piece, q, lift))?.point))).collect()
    });
    // Draped line of an edge or seam: #{ points, normals }.
    e.register_fn("edge", |d: &mut Draped, name: &str, lift: Dynamic| -> Res<Map> {
        let s = serr(d.edge(name, num(&lift)?))?;
        let list = |f: fn(&Spot) -> Vec3| Dynamic::from_array(s.iter().map(|x| Dynamic::from(f(x))).collect());
        Ok([("points".into(), list(|x| x.point)), ("normals".into(), list(|x| x.normal))].into())
    });
    // Pieces around the body before sewing.
    e.register_fn("arranged", |d: &mut Draped| -> Mesh { d.arranged() });
    e.register_fn("drape_quality", |d: &mut Draped| -> Map {
        ["max_stretch", "mean_stretch", "open_seam", "speed"].iter().zip(d.quality).map(|(k, v)| ((*k).into(), Dynamic::from_float(v))).collect()
    });
}

fn register_animation(e:&mut Engine){
    use geomeshy_mesh::rig::{Rig,Pose,AnimationClip,Interpolation,IkResult};
    fn ik_map(r:IkResult)->Map{
        let mut m=Map::new();
        m.insert("pose".into(),Dynamic::from(r.pose));
        m.insert("error".into(),Dynamic::from_float(r.error));
        m.insert("iterations".into(),Dynamic::from(r.iterations as INT));
        m.insert("converged".into(),Dynamic::from(r.converged));m
    }
    e.register_type_with_name::<AnimationClip>("AnimationClip")
        .register_get("duration",|c:&mut AnimationClip|c.duration())
        .register_get("key_count",|c:&mut AnimationClip|c.keys().len() as INT);
    e.register_fn("animation_clip",|r:Rig,name:&str,duration:Dynamic,mode:&str|->Res<AnimationClip>{
        let mode=match mode{"linear"=>Interpolation::Linear,"step"=>Interpolation::Step,_=>return err("animation: interpolation must be linear or step")};
        serr(AnimationClip::new(name,&r,num(&duration)?,mode))
    });
    e.register_fn("keyframe",|c:&mut AnimationClip,time:Dynamic,p:Pose|->Res<()>{serr(c.keyframe(num(&time)?,&p))});
    e.register_fn("sample_animation",|c:&mut AnimationClip,time:Dynamic,looping:bool|->Res<Pose>{
        serr(c.sample(num(&time)?,looping))
    });
    e.register_fn("pose_additive",|p:&mut Pose,reference:Pose,layer:Pose,w:Dynamic|->Res<Pose>{
        serr(p.additive(&reference,&layer,num(&w)?))
    });
    e.register_fn("tip_position",|p:&mut Pose,name:&str|->Res<Vec3>{serr(p.tip_position(name))});
    e.register_fn("look_at_constraint",|p:&mut Pose,name:&str,target:Dynamic|->Res<Pose>{serr(p.look_at(name,pt(&target)?))});
    e.register_fn("ik_two_bone",|p:&mut Pose,root:&str,child:&str,target:Dynamic,pole:Dynamic,tol:Dynamic|->Res<Map>{
        Ok(ik_map(serr(p.ik_two_bone(root,child,pt(&target)?,pt(&pole)?,num(&tol)?))?))
    });
    e.register_fn("ik_fabrik",|p:&mut Pose,root:&str,effector:&str,target:Dynamic,tol:Dynamic,n:Dynamic|->Res<Map>{
        Ok(ik_map(serr(p.ik_fabrik(root,effector,pt(&target)?,num(&tol)?,count(&n,"iterations")?))?))
    });
    e.register_fn("limit_hinge",|p:&mut Pose,bone:&str,axis:Dynamic,lo:Dynamic,hi:Dynamic|->Res<Pose>{
        serr(p.limit_hinge(bone,pt(&axis)?,num(&lo)?,num(&hi)?))
    });
    e.register_fn("ik_ccd",|p:&mut Pose,root:&str,effector:&str,target:Dynamic,tol:Dynamic,n:Dynamic,step:Dynamic|->Res<Map>{
        Ok(ik_map(serr(p.ik_ccd(root,effector,pt(&target)?,num(&tol)?,count(&n,"iterations")?,num(&step)?))?))
    });
}

fn register_cloth(e:&mut Engine){
    use geomeshy_mesh::{cloth::{ClothState,ClothOptions},spatial::SolidIndex};
    fn options(o:Map)->Res<ClothOptions>{
        let mut v=ClothOptions::default();
        for (k,x) in &o{match k.as_str(){
            "dt"=>v.dt=num(x)?,"steps"=>v.steps=count(x,"steps")?,"iterations"=>v.iterations=count(x,"iterations")?,
            "gravity"=>v.gravity=pt(x)?,"damping"=>v.damping=num(x)?,"stretch"=>v.stretch=num(x)?,
            "bend"=>v.bend=num(x)?,"clearance"=>v.clearance=num(x)?,
            other=>return err(format!("cloth: unknown option '{other}'")),
        }}
        Ok(v)
    }
    e.register_type_with_name::<ClothState>("ClothState")
        .register_get("vertex_count",|s:&mut ClothState|s.vertex_count() as INT);
    e.register_fn("cloth_state",|m:&mut Mesh|->Res<ClothState>{serr(ClothState::new(m))});
    e.register_fn("pin_rest",|s:&mut ClothState,i:Dynamic|->Res<()>{serr(s.pin_rest(count(&i,"vertex")?))});
    e.register_fn("pin_vertex",|s:&mut ClothState,i:Dynamic,p:Dynamic|->Res<()>{serr(s.pin(count(&i,"vertex")?,pt(&p)?))});
    e.register_fn("unpin_vertex",|s:&mut ClothState,i:Dynamic|->Res<()>{serr(s.unpin(count(&i,"vertex")?))});
    e.register_fn("cloth_position",|s:&mut ClothState,i:Dynamic|->Res<Vec3>{serr(s.position(count(&i,"vertex")?))});
    e.register_fn("cloth_simulate",|s:&mut ClothState,o:Map|->Res<ClothState>{serr(s.simulate(None,options(o)?))});
    e.register_fn("cloth_simulate",|s:&mut ClothState,solid:SolidIndex,o:Map|->Res<ClothState>{serr(s.simulate(Some(&solid),options(o)?))});
    e.register_fn("cloth_mesh",|s:&mut ClothState|->Res<Mesh>{serr(s.mesh())});
    e.register_fn("cloth_metrics",|s:&mut ClothState|->Map{
        let q=s.metrics();let mut m=Map::new();
        for (k,v) in [("max_relative_stretch",q.max_relative_stretch),("mean_relative_stretch",q.mean_relative_stretch),("max_speed",q.max_speed)]{
            m.insert(k.into(),Dynamic::from_float(v));
        }
        m.insert("pinned_vertices".into(),Dynamic::from(q.pinned_vertices as INT));m
    });
}

fn register_strands(e:&mut Engine){
    use geomeshy_curves::strand::{self,StrandOptions,BundleOptions};
    use geomeshy_mesh::spatial::Bvh;
    fn strand_opt(o:&Map,bundle:bool)->Res<StrandOptions>{
        let mut v=StrandOptions::default();
        for (k,x) in o{match k.as_str(){
            "width"=>v.width=num(x)?,"depth"=>v.depth=num(x)?,"tip_scale"=>v.tip_scale=num(x)?,
            "samples"=>v.samples=count(x,"samples")?,"sides"=>v.sides=count(x,"sides")?,
            "twist_deg"=>v.twist_deg=num(x)?,"color"=>v.color=rgb(x)?,
            "count"|"spread"|"tip_spread"|"seed"|"max_triangles" if bundle=>{},
            other=>return err(format!("strand: unknown option '{other}'")),
        }}
        Ok(v)
    }
    fn bundle_opt(o:Map)->Res<BundleOptions>{
        let mut v=BundleOptions{strand:strand_opt(&o,true)?,..Default::default()};
        for (k,x) in &o{match k.as_str(){
            "count"=>v.count=count(x,"count")?,"spread"=>v.spread=num(x)?,
            "tip_spread"=>v.tip_spread=num(x)?,"seed"=>v.seed=count(x,"seed")? as u64,
            "max_triangles"=>v.max_triangles=count(x,"max triangles")?,_=>{},
        }}
        Ok(v)
    }
    fn array(p:Vec<Vec3>)->Array{p.into_iter().map(Dynamic::from).collect()}
    e.register_fn("blend_guides",|a:Dynamic,b:Dynamic,w:Dynamic,n:Dynamic|->Res<Array>{
        Ok(array(serr(strand::blend_guides(&points(&a)?,&points(&b)?,num(&w)?,count(&n,"samples")?))?))
    });
    e.register_fn("curl_guide",|p:Dynamic,r:Dynamic,t:Dynamic,n:Dynamic|->Res<Array>{
        Ok(array(serr(strand::curl_guide(&points(&p)?,num(&r)?,num(&t)?,count(&n,"samples")?))?))
    });
    e.register_fn("project_guide_root",|p:Dynamic,b:Bvh,max:Dynamic,offset:Dynamic,fade:Dynamic|->Res<Array>{
        Ok(array(serr(strand::project_guide_root(&points(&p)?,&b,num(&max)?,num(&offset)?,num(&fade)?))?))
    });
    e.register_fn("hair_lock",|p:Dynamic,o:Map|->Res<Mesh>{serr(strand::hair_lock(&points(&p)?,strand_opt(&o,false)?))});
    e.register_fn("hair_ribbon",|p:Dynamic,o:Map|->Res<Mesh>{serr(strand::hair_ribbon(&points(&p)?,strand_opt(&o,false)?))});
    e.register_fn("strand_guides",|p:Dynamic,o:Map|->Res<Array>{
        let g=serr(strand::strand_guides(&points(&p)?,bundle_opt(o)?))?;
        Ok(g.into_iter().map(|p|Dynamic::from_array(array(p))).collect())
    });
    e.register_fn("hair_bundle",|p:Dynamic,o:Map|->Res<Mesh>{serr(strand::hair_bundle(&points(&p)?,bundle_opt(o)?))});
}

fn register_face_surfaces(e:&mut Engine){
    use geomeshy_mesh::surface_net::{self,PatchNetwork,Side};
    e.register_fn("coons_patch",|b:Dynamic,t:Dynamic,l:Dynamic,r:Dynamic,u:Dynamic,v:Dynamic,c:Dynamic|->Res<Mesh>{
        serr(surface_net::coons_patch(&points(&b)?,&points(&t)?,&points(&l)?,&points(&r)?,count(&u,"u")?,count(&v,"v")?,rgb(&c)?))
    });
    e.register_type_with_name::<PatchNetwork>("PatchNetwork");
    e.register_fn("patch_network",PatchNetwork::new);
    e.register_fn("add_patch",|n:&mut PatchNetwork,name:&str,p:Dynamic,c:Dynamic|->Res<INT>{
        let p=points(&p)?.try_into().map_err(|_|->Box<EvalAltResult>{"add_patch: expected 16 controls".into()})?;
        Ok(serr(n.add(name,p,rgb(&c)?))? as INT)
    });
    e.register_fn("connect_patch",|n:&mut PatchNetwork,a:Dynamic,sa:&str,b:Dynamic,sb:&str,reverse:bool,c1:bool|->Res<()>{
        serr(n.connect(count(&a,"patch")?,serr(Side::parse(sa))?,count(&b,"patch")?,serr(Side::parse(sb))?,reverse,c1))
    });
    e.register_fn("surface_continuity",|n:&mut PatchNetwork,a:Dynamic,sa:&str,b:Dynamic,sb:&str,reverse:bool|->Res<Map>{
        let q=serr(n.continuity(count(&a,"patch")?,serr(Side::parse(sa))?,count(&b,"patch")?,serr(Side::parse(sb))?,reverse))?;
        let mut m=Map::new();m.insert("position_error".into(),Dynamic::from_float(q.position_error));
        m.insert("derivative_error".into(),Dynamic::from_float(q.derivative_error));Ok(m)
    });
    e.register_fn("build_patches",|n:&mut PatchNetwork,s:Dynamic,tol:Dynamic,c1:bool|->Res<Mesh>{
        serr(n.build(count(&s,"subdivisions")?,num(&tol)?,c1))
    });
}

fn register_facial(e:&mut Engine){
    use geomeshy_mesh::facial::{self,FaceOptions};
    fn anatomical_options(m:Map)->Res<sdf::AnatomicalFaceOptions>{
        let mut o=sdf::AnatomicalFaceOptions::default();
        for (k,v) in &m {match k.as_str(){
            "height"=>o.height=num(v)?,"width"=>o.width=num(v)?,"depth"=>o.depth=num(v)?,
            "jaw"=>o.jaw=num(v)?,"cheek"=>o.cheek=num(v)?,"brow"=>o.brow=num(v)?,
            "nose"=>o.nose=num(v)?,"lip"=>o.lip=num(v)?,"eye_open"=>o.eye_open=num(v)?,
            "eye_gap_ratio"=>o.eye_gap_ratio=num(v)?,"eye_tilt_deg"=>o.eye_tilt_deg=num(v)?,
            "ears"=>o.ears=v.as_bool().map_err(|_|->Box<EvalAltResult>{"ears must be boolean".into()})?,
            "res"=>o.res=num(v)?,"max_triangles"=>o.max_triangles=count(v,"max triangles")?,
            "color"=>o.color=rgb(v)?,
            other=>return err(format!("anatomical face: unknown option '{other}'")),
        }}
        Ok(o)
    }
    fn detail_options(m:Map)->Res<sdf::FacialDetailOptions>{
        let mut d=sdf::FacialDetailOptions::default();
        for (k,v) in &m{match k.as_str(){
            "nasal_width"=>d.nasal_width=num(v)?,"nasal_tip"=>d.nasal_tip=num(v)?,
            "nostril_radius"=>d.nostril_radius=num(v)?,"lip_width"=>d.lip_width=num(v)?,
            "lip_fullness"=>d.lip_fullness=num(v)?,"philtrum"=>d.philtrum=num(v)?,
            "jaw_plane"=>d.jaw_plane=num(v)?,"cheek_plane"=>d.cheek_plane=num(v)?,
            "muscle_definition"=>d.muscle_definition=num(v)?,
            "nostrils"=>d.nostrils=v.as_bool().map_err(|_|->Box<EvalAltResult>{"nostrils must be boolean".into()})?,
            other=>return err(format!("facial V5: unknown detail option '{other}'")),
        }}
        Ok(d)
    }
    fn face_map(o:sdf::AnatomicalFaceOptions)->Map{
        let mut m=Map::new();
        for (k,v) in [("height",o.height),("width",o.width),("depth",o.depth),
            ("jaw",o.jaw),("cheek",o.cheek),("brow",o.brow),("nose",o.nose),("lip",o.lip),
            ("eye_open",o.eye_open),("eye_gap_ratio",o.eye_gap_ratio),("eye_tilt_deg",o.eye_tilt_deg),
            ("res",o.res)]{m.insert(k.into(),Dynamic::from_float(v));}
        m.insert("ears".into(),Dynamic::from(o.ears));
        m.insert("max_triangles".into(),Dynamic::from(o.max_triangles as INT));
        m.insert("color".into(),Dynamic::from_array(o.color.iter().map(|&v|Dynamic::from_float(v)).collect()));
        m
    }
    fn detail_map(d:sdf::FacialDetailOptions)->Map{
        let mut m=Map::new();
        for (k,v) in [("nasal_width",d.nasal_width),("nasal_tip",d.nasal_tip),
            ("nostril_radius",d.nostril_radius),("lip_width",d.lip_width),
            ("lip_fullness",d.lip_fullness),("philtrum",d.philtrum),
            ("jaw_plane",d.jaw_plane),("cheek_plane",d.cheek_plane),
            ("muscle_definition",d.muscle_definition)]{m.insert(k.into(),Dynamic::from_float(v));}
        m.insert("nostrils".into(),Dynamic::from(d.nostrils));m
    }
    fn mv_camera(m:&Map)->Res<sdf::FacialCamera>{
        let mut c=sdf::FacialCamera{yaw_deg:0.,pitch_deg:0.,roll_deg:0.,
            scale:1000.,cx:400.,cy:400.,distance:None,pivot:Vec3::new(0.,0.14,0.)};
        for(k,v)in m{match k.as_str(){
            "yaw"=>c.yaw_deg=num(v)?,"pitch"=>c.pitch_deg=num(v)?,"roll"=>c.roll_deg=num(v)?,
            "scale"=>c.scale=num(v)?,"cx"=>c.cx=num(v)?,"cy"=>c.cy=num(v)?,
            "distance"=>c.distance=Some(num(v)?),"pivot"=>c.pivot=pt(v)?,
            other=>return err(format!("facial camera: unknown option '{other}'")),
        }}
        Ok(c)
    }
    fn mv_map(v:&Dynamic)->Res<Map>{
        v.clone().try_cast::<Map>().ok_or_else(||"facial multiview: expected map".into())
    }
    fn mv_observation(v:&Dynamic)->Res<sdf::FacialObservation>{
        let a=v.read_lock::<Array>().ok_or("facial multiview: expected [u,v] or [u,v,confidence]")?;
        if a.len()!=2&&a.len()!=3{return err("facial multiview: expected [u,v] or [u,v,confidence]");}
        Ok(sdf::FacialObservation{pixel:[num(&a[0])?,num(&a[1])?],
            weight:if a.len()==3{num(&a[2])?}else{1.}})
    }
    fn mv_views(a:Array)->Res<Vec<sdf::FacialView>>{
        if !(2..=8).contains(&a.len()){return err("facial multiview: 2..8 views required");}
        let mut out=Vec::new();
        for v in a{
            let m=mv_map(&v)?;
            if m.keys().any(|k|!matches!(k.as_str(),"camera"|"normalization"|"weight"|"landmarks")){
                return err("facial multiview: unknown view option");
            }
            let camera=mv_camera(&mv_map(m.get("camera").ok_or("facial multiview: camera required")?)?)?;
            let normalization=num(m.get("normalization").ok_or("facial multiview: normalization required")?)?;
            let weight=m.get("weight").map(num).transpose()?.unwrap_or(1.);
            let l=mv_map(m.get("landmarks").ok_or("facial multiview: landmarks required")?)?;
            if l.is_empty()||l.len()>25{return err("facial multiview: 1..25 landmarks per view required");}
            let mut landmarks=std::collections::BTreeMap::new();
            for(k,v)in &l{landmarks.insert(k.to_string(),mv_observation(v)?);}
            out.push(sdf::FacialView{camera,normalization,weight,landmarks});
        }
        Ok(out)
    }
    fn camera_map(c:sdf::FacialCamera)->Map{
        let mut m=Map::new();
        for(k,v)in [("yaw",c.yaw_deg),("pitch",c.pitch_deg),("roll",c.roll_deg),
            ("scale",c.scale),("cx",c.cx),("cy",c.cy)]{m.insert(k.into(),Dynamic::from_float(v));}
        if let Some(v)=c.distance{m.insert("distance".into(),Dynamic::from_float(v));}
        m.insert("pivot".into(),Dynamic::from(c.pivot));m
    }
    fn raster_options(m:&Map)->Res<sdf::SilhouetteRaster>{
        let mut r=sdf::SilhouetteRaster{crop:[0.,0.,800.,800.],width:24,height:24,depth_samples:40};
        for(k,v)in m{match k.as_str(){
            "crop"=>{let a=nums(v)?;if a.len()!=4{return err("silhouette crop: expected [x,y,width,height]");}
                r.crop=[a[0],a[1],a[2],a[3]];},
            "width"=>r.width=count(v,"raster width")?,
            "height"=>r.height=count(v,"raster height")?,
            "depth_samples"=>r.depth_samples=count(v,"ray samples")?,
            other=>return err(format!("facial silhouette: unknown raster option '{other}'")),
        }}
        Ok(r)
    }
    fn mask_rows(v:&Dynamic)->Res<Vec<String>>{
        let a=v.read_lock::<Array>().ok_or("facial silhouette: expected array of row strings")?;
        if a.len()>64{return err("facial silhouette: at most 64 rows");}
        let mut out=Vec::new();
        for x in a.iter(){
            let s=x.clone().try_cast::<rhai::ImmutableString>().ok_or("facial silhouette: expected string row")?;
            if s.len()>64{return err("facial silhouette: at most 64 columns");}
            out.push(s.to_string());
        }
        Ok(out)
    }
    fn metrics_map(m:sdf::SilhouetteMetrics)->Map{
        let mut out=Map::new();
        for(k,v)in [("iou",m.iou),("soft_iou",m.soft_iou),
            ("mean_absolute_error",m.mean_absolute_error),("boundary_chamfer",m.boundary_chamfer)]{
            out.insert(k.into(),Dynamic::from_float(v));
        }
        out.insert("predicted_touches_border".into(),Dynamic::from(m.predicted_touches_border));out
    }
    e.register_fn("calibrate_facial_camera",|o:Map,d:Map,seed:Map,targets:Map|->Res<Map>{
        if !(3..=25).contains(&targets.len()){return err("facial calibration: 3..25 target anchors required");}
        let l=serr(sdf::anatomical_face_v5_landmarks(anatomical_options(o)?,detail_options(d)?))?;
        let mut points=Vec::new();
        for(k,v)in &targets{
            let p=l.get(k.as_str()).ok_or_else(||format!("unknown facial anchor '{k}'"))?;
            points.push((*p,mv_observation(v)?));
        }
        let fit=serr(sdf::calibrate_facial_orthographic(mv_camera(&seed)?,&points))?;
        let mut m=Map::new();
        m.insert("camera".into(),Dynamic::from_map(camera_map(fit.camera)));
        m.insert("rms_pixels".into(),Dynamic::from_float(fit.rms_pixels));
        m.insert("max_error_pixels".into(),Dynamic::from_float(fit.max_error_pixels));
        m.insert("active_points".into(),Dynamic::from(fit.active_points as INT));Ok(m)
    });
    e.register_fn("render_facial_silhouette",|o:Map,d:Map,camera:Map,raster:Map|->Res<Array>{
        let m=serr(sdf::render_facial_silhouette(anatomical_options(o)?,detail_options(d)?,
            mv_camera(&camera)?,raster_options(&raster)?))?;
        Ok(m.rows().into_iter().map(Dynamic::from).collect())
    });
    e.register_fn("compare_facial_silhouette",|o:Map,d:Map,camera:Map,raster:Map,rows:Dynamic|->Res<Map>{
        let r=raster_options(&raster)?;
        let target=serr(sdf::silhouette_from_rows(r,&mask_rows(&rows)?))?;
        let pred=serr(sdf::render_facial_silhouette(anatomical_options(o)?,detail_options(d)?,mv_camera(&camera)?,r))?;
        Ok(metrics_map(serr(sdf::compare_facial_silhouettes(&target,&pred))?))
    });
    e.register_fn("fit_facial_contours",|o:Map,d:Map,views:Array,cfg:Map|->Res<Map>{
        if !(2..=4).contains(&views.len()){return err("facial contours: 2..4 views required");}
        let mut v=Vec::new();
        for item in views{
            let m=mv_map(&item)?;
            if m.keys().any(|k|!matches!(k.as_str(),"camera"|"raster"|"rows"|"weight"|"normalization"|"landmarks")){
                return err("facial contours: unknown view option");
            }
            let camera=mv_camera(&mv_map(m.get("camera").ok_or("facial contours: camera required")?)?)?;
            let raster=raster_options(&mv_map(m.get("raster").ok_or("facial contours: raster required")?)?)?;
            let rows=mask_rows(m.get("rows").ok_or("facial contours: rows required")?)?;
            let target=serr(sdf::silhouette_from_rows(raster,&rows))?;
            let weight=m.get("weight").map(num).transpose()?.unwrap_or(1.);
            let normalization=m.get("normalization").map(num).transpose()?.unwrap_or(raster.crop[3]);
            let mut landmarks=std::collections::BTreeMap::new();
            if let Some(l)=m.get("landmarks"){
                let l=mv_map(l)?;
                if l.len()>25{return err("facial contours: too many landmarks");}
                for(k,p)in &l{landmarks.insert(k.to_string(),mv_observation(p)?);}
            }
            v.push(sdf::FacialContourView{camera,target,weight,normalization,landmarks});
        }
        let mut c=sdf::ContourFitOptions::default();
        for(k,v)in &cfg{match k.as_str(){
            "passes"=>c.passes=count(v,"fit passes")?,
            "silhouette_weight"=>c.silhouette_weight=num(v)?,
            "landmark_weight"=>c.landmark_weight=num(v)?,
            "regularization"=>c.regularization=num(v)?,
            "sample_budget"=>c.sample_budget=count(v,"sample budget")?,
            other=>return err(format!("facial contours: unknown fit option '{other}'")),
        }}
        let fit=serr(sdf::fit_facial_contours(anatomical_options(o)?,detail_options(d)?,&v,c))?;
        let mut m=Map::new();
        m.insert("face".into(),Dynamic::from_map(face_map(fit.face)));
        m.insert("detail".into(),Dynamic::from_map(detail_map(fit.detail)));
        for(k,v)in [("initial_loss",fit.initial_loss),("final_loss",fit.final_loss),
            ("initial_landmark_rms",fit.initial_landmark_rms),("final_landmark_rms",fit.final_landmark_rms)]{
            m.insert(k.into(),Dynamic::from_float(v));
        }
        m.insert("initial_metrics".into(),Dynamic::from_array(fit.initial_metrics.into_iter().map(|m|Dynamic::from_map(metrics_map(m))).collect()));
        m.insert("final_metrics".into(),Dynamic::from_array(fit.final_metrics.into_iter().map(|m|Dynamic::from_map(metrics_map(m))).collect()));
        for(k,v)in [("evaluations",fit.evaluations),("accepted_steps",fit.accepted_steps),
            ("sample_upper_bound",fit.sample_upper_bound)]{m.insert(k.into(),Dynamic::from(v as INT));}
        Ok(m)
    });
    e.register_fn("project_facial_landmarks",|o:Map,d:Map,camera:Map|->Res<Map>{
        Ok(serr(sdf::project_facial_landmarks(anatomical_options(o)?,detail_options(d)?,mv_camera(&camera)?))?
            .into_iter().map(|(k,p)|(k.into(),Dynamic::from_array(p.into_iter().map(Dynamic::from_float).collect()))).collect())
    });
    e.register_fn("triangulate_facial_point",|views:Array|->Res<Vec3>{
        if !(2..=8).contains(&views.len()){return err("facial triangulation: 2..8 views required");}
        let mut rays=Vec::new();
        for v in views{
            let m=mv_map(&v)?;
            if m.keys().any(|k|!matches!(k.as_str(),"camera"|"point")){return err("facial triangulation: unknown option");}
            rays.push((mv_camera(&mv_map(m.get("camera").ok_or("facial triangulation: camera required")?)?)?,
                mv_observation(m.get("point").ok_or("facial triangulation: point required")?)?));
        }
        serr(sdf::triangulate_facial_point(&rays))
    });
    e.register_fn("fit_facial_multiview",|o:Map,d:Map,views:Array,cfg:Map|->Res<Map>{
        let mut c=sdf::MultiviewFitOptions::default();
        for(k,v)in &cfg{match k.as_str(){
            "passes"=>c.passes=count(v,"fit passes")?,
            "huber"=>c.huber=num(v)?,"regularization"=>c.regularization=num(v)?,
            other=>return err(format!("facial multiview: unknown fitting option '{other}'")),
        }}
        let fit=serr(sdf::fit_facial_multiview(anatomical_options(o)?,detail_options(d)?,&mv_views(views)?,c))?;
        let mut m=Map::new();
        m.insert("face".into(),Dynamic::from_map(face_map(fit.face)));
        m.insert("detail".into(),Dynamic::from_map(detail_map(fit.detail)));
        for(k,v)in [("initial_loss",fit.initial_loss),("final_loss",fit.final_loss),
            ("initial_rms",fit.initial_rms),("final_rms",fit.final_rms)]{m.insert(k.into(),Dynamic::from_float(v));}
        m.insert("per_view_rms".into(),Dynamic::from_array(fit.per_view_rms.into_iter().map(Dynamic::from_float).collect()));
        m.insert("evaluations".into(),Dynamic::from(fit.evaluations as INT));
        m.insert("accepted_steps".into(),Dynamic::from(fit.accepted_steps as INT));Ok(m)
    });
    e.register_fn("anatomical_face_v5",|o:Map,d:Map,passes:Dynamic|->Res<Mesh>{
        let o=anatomical_options(o)?;
        serr(sdf::anatomical_face_v5(o,detail_options(d)?,count(&passes,"polish iterations")?,o.color,None))
    });
    e.register_fn("anatomical_face_v5",|o:Map,d:Map,passes:Dynamic,sclera:Dynamic,iris:Dynamic|->Res<Mesh>{
        serr(sdf::anatomical_face_v5(anatomical_options(o)?,detail_options(d)?,
            count(&passes,"polish iterations")?,rgb(&sclera)?,Some(rgb(&iris)?)))
    });
    e.register_fn("anatomical_face_v5_field",|o:Map,d:Map|->Res<Sdf>{
        serr(sdf::anatomical_face_v5_field(anatomical_options(o)?,detail_options(d)?))
    });
    e.register_fn("anatomical_face_v5_landmarks",|o:Map,d:Map|->Res<Map>{
        Ok(serr(sdf::anatomical_face_v5_landmarks(anatomical_options(o)?,detail_options(d)?))?
            .into_iter().map(|(k,v)|(k.into(),Dynamic::from(v))).collect())
    });
    e.register_fn("facial_preset_v5",|name:&str|->Res<Map>{
        let (o,d)=serr(sdf::facial_preset_v5(name))?;
        let mut m=Map::new();
        m.insert("face".into(),Dynamic::from_map(face_map(o)));
        m.insert("detail".into(),Dynamic::from_map(detail_map(d)));Ok(m)
    });
    e.register_fn("fit_facial_landmarks_v5",|o:Map,d:Map,targets:Map,passes:Dynamic|->Res<Map>{
        if targets.is_empty()||targets.len()>25{return err("facial fitting: 1..25 targets required");}
        let mut points=std::collections::BTreeMap::new();
        for (k,v) in &targets{points.insert(k.to_string(),pt(v)?);}
        let fit=serr(sdf::fit_facial_landmarks_v5(anatomical_options(o)?,detail_options(d)?,
            &points,count(&passes,"fit passes")?))?;
        let mut m=Map::new();
        m.insert("face".into(),Dynamic::from_map(face_map(fit.face)));
        m.insert("detail".into(),Dynamic::from_map(detail_map(fit.detail)));
        m.insert("initial_error".into(),Dynamic::from_float(fit.initial_error));
        m.insert("final_error".into(),Dynamic::from_float(fit.final_error));
        m.insert("evaluations".into(),Dynamic::from(fit.evaluations as INT));
        m.insert("accepted_steps".into(),Dynamic::from(fit.accepted_steps as INT));Ok(m)
    });
    e.register_fn("anatomical_face_v4",|o:Map,passes:Dynamic|->Res<Mesh>{
        let o=anatomical_options(o)?;
        serr(sdf::anatomical_face_v4(o,count(&passes,"polish iterations")?,o.color,None))
    });
    e.register_fn("anatomical_face_v4",|o:Map,passes:Dynamic,sclera:Dynamic,iris:Dynamic|->Res<Mesh>{
        serr(sdf::anatomical_face_v4(anatomical_options(o)?,count(&passes,"polish iterations")?,
            rgb(&sclera)?,Some(rgb(&iris)?)))
    });
    e.register_fn("anatomical_face_v4_field",|o:Map|->Res<Sdf>{
        serr(sdf::anatomical_face_v4_field(anatomical_options(o)?))
    });
    e.register_fn("implicit_surface_polish",|m:&mut Mesh,f:Dynamic,step:Dynamic,passes:Dynamic,strength:Dynamic|->Res<Mesh>{
        serr(sdf::implicit_surface_polish(m,&sdf_of(&f)?,num(&step)?,count(&passes,"polish iterations")?,num(&strength)?))
    });
    e.register_fn("primary_face_cage",|o:Map|->Res<Mesh>{
        serr(sdf::primary_face_cage(anatomical_options(o)?))
    });
    fn body_options(m:Map)->Res<sdf::TopographicBodyOptions>{
        let mut o=sdf::TopographicBodyOptions::default();
        for(k,v)in &m{match k.as_str(){
            "height"=>o.height=num(v)?,
            "build"=>o.build=num(v)?,
            "definition"=>o.definition=num(v)?,
            "color"=>o.color=rgb(v)?,
            "smooth"=>o.smooth=v.as_bool().map_err(|_|->Box<EvalAltResult>{"body smooth must be bool".into()})?,
            other=>return err(format!("topographic body V2: unknown option '{other}'")),
        }}
        Ok(o)
    }
    e.register_fn("topographic_human_body_v3",|o:Map,intensity:Dynamic|->Res<Mesh>{
        serr(sdf::topographic_human_body_v3(body_options(o)?,num(&intensity)?))
    });
    e.register_fn("topographic_body_continuity",|o:Map,intensity:Dynamic|->Res<Map>{
        Ok(continuity_map(serr(sdf::topographic_body_continuity(body_options(o)?,num(&intensity)?))?))
    });
    e.register_fn("body_continuity_mask",|m:&mut Mesh,o:Map|->Res<geomeshy_mesh::refine::RefineMask>{
        serr(sdf::body_continuity_mask(m,body_options(o)?))
    });
    e.register_fn("topographic_human_body_v2",|o:Map|->Res<Mesh>{
        serr(sdf::topographic_human_body_v2(body_options(o)?))
    });
    e.register_fn("topographic_body_landmarks",|o:Map|->Res<Map>{
        Ok(serr(sdf::topographic_body_landmarks(body_options(o)?))?
            .into_iter().map(|(k,v)|(k.into(),Dynamic::from(v))).collect())
    });
    e.register_fn("topographic_human_body",|h:Dynamic,b:Dynamic,c:Dynamic,smooth:bool|->Res<Mesh>{
        serr(sdf::topographic_human_body(num(&h)?,num(&b)?,rgb(&c)?,smooth))
    });
    e.register_fn("topographic_face_study",|w:Dynamic,h:Dynamic,d:Dynamic,c:Dynamic,smooth:bool|->Res<Mesh>{
        serr(sdf::topographic_face_study(num(&w)?,num(&h)?,num(&d)?,rgb(&c)?,smooth))
    });
    e.register_fn("anatomical_face_v3",|o:Map|->Res<Mesh>{
        serr(sdf::anatomical_face_v3(anatomical_options(o)?))
    });
    e.register_fn("anatomical_face_field",|o:Map|->Res<Sdf>{
        serr(sdf::anatomical_face_field(anatomical_options(o)?))
    });
    e.register_fn("anatomical_face_v3_landmarks",|o:Map|->Res<Map>{
        Ok(serr(sdf::anatomical_face_v3_landmarks(anatomical_options(o)?))?
            .into_iter().map(|(k,v)|(k.into(),Dynamic::from(v))).collect())
    });
    fn opts(m:Map)->Res<FaceOptions>{
        let mut o=FaceOptions::default();
        for (k,v) in &m{match k.as_str(){
            "width"=>o.width=num(v)?,"height"=>o.height=num(v)?,"depth"=>o.depth=num(v)?,
            "jaw"=>o.jaw=num(v)?,"cheek"=>o.cheek=num(v)?,"brow"=>o.brow=num(v)?,"nose"=>o.nose=num(v)?,
            "eye_open"=>o.eye_open=num(v)?,"mouth_open"=>o.mouth_open=num(v)?,
            "mathematical"=>o.mathematical=v.as_bool().map_err(|_|->Box<EvalAltResult>{"mathematical must be boolean".into()})?,
            "skull_exponent"=>o.skull_exponent=num(v)?,"jaw_exponent"=>o.jaw_exponent=num(v)?,
            "plane_strength"=>o.plane_strength=num(v)?,"eye_gap_ratio"=>o.eye_gap_ratio=num(v)?,
            "eye_scale"=>o.eye_scale=num(v)?,"eye_tilt_deg"=>o.eye_tilt_deg=num(v)?,
            "mouth_width_ratio"=>o.mouth_width_ratio=num(v)?,
            "segments"=>o.segments=count(v,"segments")?,"rows"=>o.rows=count(v,"rows")?,
            "skin"=>o.skin=rgb(v)?,"lips"=>o.lips=rgb(v)?,"cavity"=>o.cavity=rgb(v)?,
            "sclera"=>o.sclera=rgb(v)?,"iris"=>o.iris=rgb(v)?,
            "ears"=>o.ears=v.as_bool().map_err(|_|->Box<EvalAltResult>{"ears must be boolean".into()})?,
            "eyes"=>o.eyes=v.as_bool().map_err(|_|->Box<EvalAltResult>{"eyes must be boolean".into()})?,
            other=>return err(format!("facial surface: unknown option '{other}'")),
        }}
        Ok(o)
    }
    e.register_fn("cranial_surface",|o:Map|->Res<Mesh>{serr(facial::cranial_surface(opts(o)?))});
    e.register_fn("facial_skin",|o:Map|->Res<Mesh>{serr(facial::facial_skin(opts(o)?))});
    e.register_fn("facial_surface",|o:Map|->Res<Mesh>{serr(facial::facial_surface(opts(o)?))});
    e.register_fn("facial_proportions",|o:Map|->Res<Map>{
        Ok(serr(facial::facial_proportions(opts(o)?))?.into_iter()
            .map(|(k,v)|(k.into(),Dynamic::from_float(v))).collect())
    });
    e.register_fn("facial_landmarks",|o:Map|->Res<Map>{
        Ok(serr(facial::facial_landmarks(opts(o)?))?.into_iter().map(|(k,p)|(k.into(),Dynamic::from(p))).collect())
    });
    e.register_fn("eyelid_surface",|p:Dynamic,c:Dynamic,r:Dynamic,w:Dynamic,h:Dynamic,color:Dynamic|->Res<Mesh>{
        serr(facial::eyelid_surface(&points(&p)?,pt(&c)?,num(&r)?,num(&w)?,num(&h)?,rgb(&color)?))
    });
    e.register_fn("orbital_surface",|p:Dynamic,c:Dynamic,r:Dynamic,w:Dynamic,h:Dynamic,color:Dynamic|->Res<Mesh>{
        serr(facial::eyelid_surface(&points(&p)?,pt(&c)?,num(&r)?,num(&w)?,num(&h)?,rgb(&color)?))
    });
    e.register_fn("lip_surface",|o:Map,n:Dynamic|->Res<Mesh>{serr(facial::lip_surface(opts(o)?,count(&n,"samples")?))});
    e.register_fn("nasal_surface",|o:Map,u:Dynamic,v:Dynamic|->Res<Mesh>{serr(facial::nasal_surface(opts(o)?,count(&u,"u")?,count(&v,"v")?))});
    e.register_fn("ear_surface",|o:Map,s:Dynamic,n:Dynamic|->Res<Mesh>{serr(facial::ear_surface(opts(o)?,num(&s)?,count(&n,"samples")?))});
}

fn register_facial_edit(e:&mut Engine){
    use geomeshy_mesh::facial_edit::{self,MorphTarget};
    e.register_fn("landmark_fit",|m:&mut Mesh,a:Dynamic,b:Dynamic,s:Dynamic,r:Dynamic|->Res<Mesh>{
        serr(m.landmark_fit(&points(&a)?,&points(&b)?,num(&s)?,num(&r)?))
    });
    e.register_fn("facial_edge_loops",|m:&mut Mesh,name:&str|->Res<Array>{
        let loops=serr(m.facial_edge_loops(name))?;
        if loops.iter().map(Vec::len).sum::<usize>()>50_000{return err("facial_edge_loops: output budget");}
        Ok(loops.into_iter().map(|r|Dynamic::from_array(r.into_iter().map(|i|Dynamic::from(i as INT)).collect())).collect())
    });
    e.register_fn("adaptive_subdivision",|m:&mut Mesh,p:Dynamic,r:Dynamic,len:Dynamic,n:Dynamic,max:Dynamic|->Res<Mesh>{
        serr(m.adaptive_subdivision(pt(&p)?,pt(&r)?,num(&len)?,count(&n,"iterations")?,count(&max,"max triangles")?))
    });
    e.register_fn("surface_fairing",|m:&mut Mesh,p:Dynamic,r:Dynamic,s:Dynamic,n:Dynamic,protect:bool|->Res<Mesh>{
        serr(m.surface_fairing(pt(&p)?,pt(&r)?,num(&s)?,count(&n,"iterations")?,protect))
    });
    e.register_fn("facial_symmetry",|m:&mut Mesh,p:Dynamic,t:Dynamic,s:Dynamic|->Res<Mesh>{
        serr(m.facial_symmetry(num(&p)?,num(&t)?,num(&s)?))
    });
    e.register_type_with_name::<MorphTarget>("MorphTarget").register_get("vertex_count",|t:&mut MorphTarget|t.vertex_count() as INT);
    e.register_fn("morph_target",|m:&mut Mesh,b:Mesh|->Res<MorphTarget>{serr(MorphTarget::new(m,&b))});
    e.register_fn("apply_morph",|t:&mut MorphTarget,w:Dynamic|->Res<Mesh>{serr(t.apply(num(&w)?))});
    e.register_fn("blend_morphs",|ts:Array,ws:Dynamic|->Res<Mesh>{
        if ts.len()>32{return err("blend_morphs: at most 32 targets");}
        let ts=ts.into_iter().map(|x|x.try_cast::<MorphTarget>().ok_or_else(||"blend_morphs: expected MorphTarget".into())).collect::<Res<Vec<_>>>()?;
        serr(MorphTarget::blend(&ts,&nums(&ws)?))
    });
    e.register_fn("facial_quality",|m:&mut Mesh,plane:Dynamic|->Res<Map>{
        let q=serr(facial_edit::facial_quality(m,num(&plane)?))?;let mut o=Map::new();
        for (k,v) in [("vertices",q.vertices),("triangles",q.triangles),("boundary_loops",q.boundary_loops)]{o.insert(k.into(),Dynamic::from(v as INT));}
        for (k,v) in [("min_triangle_quality",q.min_triangle_quality),("mean_triangle_quality",q.mean_triangle_quality),
            ("max_symmetry_error",q.max_symmetry_error),("rms_symmetry_error",q.rms_symmetry_error)]{o.insert(k.into(),Dynamic::from_float(v));}
        Ok(o)
    });
}

fn continuity_map(r:geomeshy_mesh::refine::ContinuityReport)->Map{
    let mut out=Map::new();
    out.insert("mesh".into(),Dynamic::from(r.mesh));
    for(k,v)in [("accepted_steps",r.accepted_steps),("rejected_trials",r.rejected_trials),
        ("active_vertices",r.active_vertices)]{out.insert(k.into(),Dynamic::from(v as INT));}
    for(k,v)in [("energy_before",r.energy_before),("energy_after",r.energy_after),
        ("max_displacement",r.max_displacement)]{out.insert(k.into(),Dynamic::from_float(v));}
    for(k,v)in [("contacts_before",r.contacts_before),("contacts_after",r.contacts_after)]{
        out.insert(k.into(),v.map(|n|Dynamic::from(n as INT)).unwrap_or(Dynamic::UNIT));
    }
    out
}
fn register_refinement(e:&mut Engine){
    use geomeshy_mesh::refine::{Filter,RefineOptions};
    fn options(m:Map)->Res<RefineOptions>{
        let mut o=RefineOptions::default();
        let (mut point,mut normal)=(None,None);
        for (k,v) in &m{match k.as_str(){
            "strength"=>o.strength=num(v)?,"iterations"=>o.iterations=count(v,"iterations")?,
            "feature_angle"=>o.feature_angle=num(v)?,
            "protect_layers"=>o.protect_layers=v.as_bool().map_err(|_|->Box<EvalAltResult>{"protect_layers must be bool".into()})?,
            "color_seam"=>o.color_seam=Some(num(v)?),
            "layers"=>{
                let ar=v.read_lock::<Array>().ok_or("layers must be an array")?;
                o.layers=ar.iter().map(|x|x.clone().try_cast::<rhai::ImmutableString>().map(|s|s.to_string()).ok_or_else(||"layer name must be a string".into())).collect::<Res<Vec<_>>>()?;
            },
            "range_sigma"=>o.range_sigma=num(v)?,"spike_threshold"=>o.spike_threshold=num(v)?,
            "max_displacement"=>o.max_displacement=num(v)?,"compensation"=>o.compensation=num(v)?,
            "plane_point"=>point=Some(pt(v)?),"plane_normal"=>normal=Some(pt(v)?),
            other=>return err(format!("refine: unknown option '{other}'")),
        }}
        o.plane=match (point,normal){(Some(a),Some(b))=>Some((a,b)),(None,None)=>None,_=>return err("flatten requires both plane_point and plane_normal")};
        Ok(o)
    }
    use geomeshy_mesh::refine::RefineMask;
    e.register_type_with_name::<RefineMask>("RefineMask");
    use geomeshy_mesh::refine::ArtisticBrush;
    e.register_fn("curvature_report",|m:&mut Mesh,o:Map|->Res<Map>{
        let k=serr(m.principal_curvatures(&options(o)?))?;
        let valid=k.iter().filter(|s|s.reliable).count();
        let max=k.iter().filter(|s|s.reliable).map(|s|s.k_min.abs().max(s.k_max.abs())).fold(0.,f64::max);
        let mean=k.iter().filter(|s|s.reliable).map(|s|(s.k_max+s.k_min)*0.5).sum::<f64>()/valid.max(1) as f64;
        let mut out=Map::new();
        out.insert("reliable".into(),Dynamic::from(valid as INT));
        out.insert("vertices".into(),Dynamic::from(k.len() as INT));
        out.insert("max_absolute_curvature".into(),Dynamic::from_float(max));
        out.insert("mean_signed_curvature".into(),Dynamic::from_float(mean));Ok(out)
    });
    e.register_fn("curvature_mask",|m:&mut Mesh,low:Dynamic,high:Dynamic,o:Map|->Res<RefineMask>{
        serr(m.curvature_mask(num(&low)?,num(&high)?,&options(o)?))
    });
    e.register_fn("curvature_relax",|m:&mut Mesh,scale:Dynamic,o:Map|->Res<Mesh>{
        serr(m.curvature_relax(num(&scale)?,&options(o)?))
    });
    e.register_fn("build_base_mesh",|m:&mut Mesh,cfg:Map|->Res<Map>{
        let mut o=geomeshy_mesh::refine::BaseMeshOptions::default();
        for(k,v)in &cfg{match k.as_str(){
            "target_triangles"=>o.target_triangles=count(v,"target triangles")?,
            "max_sample_error"=>o.max_sample_error=num(v)?,
            "max_rms_error"=>o.max_rms_error=num(v)?,
            "max_bounds_error"=>o.max_bounds_error=num(v)?,
            "max_anchor_error"=>o.max_anchor_error=num(v)?,
            "min_quality"=>o.min_quality=num(v)?,
            "samples"=>o.samples=count(v,"samples")?,
            "polish_passes"=>o.polish_passes=count(v,"polish passes")?,
            "anchors"=>o.anchors=points(v)?,
            other=>return err(format!("base mesh: unknown option '{other}'")),
        }}
        let r=serr(m.build_base_mesh(&o))?;
        let mut out=Map::new();
        let triangles=r.mesh.f.len();
        out.insert("mesh".into(),Dynamic::from(r.mesh));
        out.insert("method".into(),Dynamic::from(r.method));
        for(k,v)in [("source_triangles",r.source_triangles),("triangles",triangles),
            ("candidates_evaluated",r.candidates_evaluated)]{
            out.insert(k.into(),Dynamic::from(v as INT));
        }
        for(k,v)in [("normalized_max_error",r.normalized_max_error),
            ("normalized_rms_error",r.normalized_rms_error),("normalized_bounds_error",r.normalized_bounds_error),
            ("normalized_anchor_error",r.normalized_anchor_error),("min_quality",r.min_quality),
            ("mean_quality",r.mean_quality)]{
            out.insert(k.into(),Dynamic::from_float(v));
        }
        Ok(out)
    });
    e.register_fn("landmark_distance_mask",|m:&mut Mesh,centers:Dynamic,inner:Dynamic,outer:Dynamic|->Res<RefineMask>{
        serr(m.landmark_distance_mask(&points(&centers)?,num(&inner)?,num(&outer)?))
    });
    e.register_fn("constrained_joint_fairing",|m:&mut Mesh,mask:RefineMask,anchors:Array,cfg:Map,o:Map|->Res<Map>{
        let mut c=geomeshy_mesh::refine::ContinuityOptions::default();
        for(k,v)in &cfg{match k.as_str(){
            "normal_fraction"=>c.normal_fraction=num(v)?,
            "rest_screen"=>c.rest_screen=num(v)?,
            "guard_contacts"=>c.guard_contacts=v.as_bool().map_err(|_|->Box<EvalAltResult>{"guard_contacts must be bool".into()})?,
            "contact_tolerance"=>c.contact_tolerance=num(v)?,
            other=>return err(format!("continuity: unknown option '{other}'")),
        }}
        let ids=anchors.iter().map(|v|count(v,"anchor index")).collect::<Res<Vec<_>>>()?;
        Ok(continuity_map(serr(m.constrained_joint_fairing(&mask,&ids,c,&options(o)?))?))
    });
    e.register_fn("sculpt_clay",|m:&mut Mesh,mask:RefineMask,amount:Dynamic,o:Map|->Res<Mesh>{
        serr(m.artistic_sculpt(&mask,ArtisticBrush::Clay{amount:num(&amount)?},&options(o)?))
    });
    e.register_fn("sculpt_flatten",|m:&mut Mesh,mask:RefineMask,p:Dynamic,n:Dynamic,o:Map|->Res<Mesh>{
        serr(m.artistic_sculpt(&mask,ArtisticBrush::Plane{point:pt(&p)?,normal:pt(&n)?,scrape_only:false},&options(o)?))
    });
    e.register_fn("sculpt_scrape",|m:&mut Mesh,mask:RefineMask,p:Dynamic,n:Dynamic,o:Map|->Res<Mesh>{
        serr(m.artistic_sculpt(&mask,ArtisticBrush::Plane{point:pt(&p)?,normal:pt(&n)?,scrape_only:true},&options(o)?))
    });
    e.register_fn("sculpt_pinch",|m:&mut Mesh,mask:RefineMask,p:Dynamic,axis:Dynamic,o:Map|->Res<Mesh>{
        serr(m.artistic_sculpt(&mask,ArtisticBrush::Pinch{point:pt(&p)?,axis:pt(&axis)?},&options(o)?))
    });
    e.register_fn("sculpt_sharpen",|m:&mut Mesh,mask:RefineMask,gain:Dynamic,o:Map|->Res<Mesh>{
        serr(m.artistic_sculpt(&mask,ArtisticBrush::Sharpen{gain:num(&gain)?},&options(o)?))
    });
    e.register_fn("sculpt_grooves",|m:&mut Mesh,mask:RefineMask,p:Dynamic,across:Dynamic,wavelength:Dynamic,depth:Dynamic,o:Map|->Res<Mesh>{
        serr(m.artistic_sculpt(&mask,ArtisticBrush::Grooves{origin:pt(&p)?,across:pt(&across)?,wavelength:num(&wavelength)?,depth:num(&depth)?},&options(o)?))
    });
    e.register_fn("sculpt_layer",|m:&mut Mesh,edited:Mesh,mask:RefineMask,gain:Dynamic,o:Map|->Res<Mesh>{
        serr(m.artistic_layer(&edited,&mask,num(&gain)?,&options(o)?))
    });
    e.register_fn("material_boundary_mask",|m:&mut Mesh,threshold:Dynamic,layers:bool,o:Map|->Res<RefineMask>{
        serr(m.material_boundary_mask(num(&threshold)?,layers,&options(o)?))
    });
    e.register_fn("paint_masked_hard",|m:&mut Mesh,mask:RefineMask,color:Dynamic,cutoff:Dynamic,o:Map|->Res<Mesh>{
        serr(m.paint_masked_hard(&mask,rgb(&color)?,num(&cutoff)?,&options(o)?))
    });
    e.register_fn("subdivide_detail",|m:&mut Mesh,mask:RefineMask,weight:Dynamic,edge:Dynamic,budget:Dynamic,o:Map|->Res<Mesh>{
        serr(m.subdivide_detail(&mask,num(&weight)?,num(&edge)?,count(&budget,"triangle budget")?,&options(o)?))
    });
    e.register_fn("spatial_mask",|m:&mut Mesh,p:Dynamic,r:Dynamic|->Res<RefineMask>{
        serr(m.spatial_mask(&points(&p)?,num(&r)?))
    });
    e.register_fn("geodesic_mask",|m:&mut Mesh,seeds:Array,r:Dynamic,o:Map|->Res<RefineMask>{
        let ids=seeds.iter().map(|d|count(d,"seed")).collect::<Res<Vec<_>>>()?;
        serr(m.geodesic_mask(&ids,num(&r)?,&options(o)?))
    });
    e.register_fn("roughness_mask",|m:&mut Mesh,lo:Dynamic,hi:Dynamic,o:Map|->Res<RefineMask>{
        serr(m.roughness_mask(num(&lo)?,num(&hi)?,&options(o)?))
    });
    e.register_fn("mask_invert",|m:&mut RefineMask|m.invert());
    e.register_fn("mask_combine",|m:&mut RefineMask,b:RefineMask,mode:&str|->Res<RefineMask>{
        serr(m.combine(&b,mode))
    });
    e.register_fn("mask_rebind",|m:&mut RefineMask,b:Mesh|->Res<RefineMask>{serr(m.rebind(&b))});
    e.register_fn("mask_feather",|m:&mut RefineMask,r:Dynamic,o:Map|->Res<RefineMask>{
        serr(m.feather(num(&r)?,&options(o)?))
    });
    e.register_fn("mask_stats",|m:&mut RefineMask|->Map{
        let q=m.stats();let mut out=Map::new();
        out.insert("vertices".into(),Dynamic::from(q.vertices as INT));
        out.insert("affected".into(),Dynamic::from(q.affected as INT));
        out.insert("maximum".into(),Dynamic::from_float(q.maximum));
        out.insert("mean".into(),Dynamic::from_float(q.mean));out
    });
    e.register_fn("mask_weights",|m:&mut RefineMask|->Res<Array>{
        if m.weights().len()>50_000{return err("mask weights: output limited to 50k vertices");}
        Ok(m.weights().iter().map(|&w|Dynamic::from_float(w)).collect())
    });
    e.register_fn("refine_masked",|m:&mut Mesh,mode:&str,mask:RefineMask,o:Map|->Res<Mesh>{
        serr(m.refine_masked(serr(Filter::parse(mode))?,&mask,&options(o)?))
    });
    e.register_fn("geodesic_polish",|m:&mut Mesh,seeds:Array,r:Dynamic,o:Map|->Res<Mesh>{
        let ids=seeds.iter().map(|d|count(d,"seed")).collect::<Res<Vec<_>>>()?;
        serr(m.geodesic_polish(&ids,num(&r)?,&options(o)?))
    });
    e.register_fn("adaptive_polish",|m:&mut Mesh,lo:Dynamic,hi:Dynamic,r:Dynamic,o:Map|->Res<Mesh>{
        serr(m.adaptive_polish(num(&lo)?,num(&hi)?,num(&r)?,&options(o)?))
    });
    e.register_fn("inflate_masked",|m:&mut Mesh,mask:RefineMask,amount:Dynamic,o:Map|->Res<Mesh>{
        serr(m.inflate_masked(&mask,num(&amount)?,&options(o)?))
    });
    e.register_fn("normal_polish",|m:&mut Mesh,sigma:Dynamic,passes:Dynamic,o:Map|->Res<Mesh>{
        serr(m.normal_polish(None,num(&sigma)?,count(&passes,"normal passes")?,&options(o)?))
    });
    e.register_fn("normal_polish",|m:&mut Mesh,mask:RefineMask,sigma:Dynamic,passes:Dynamic,o:Map|->Res<Mesh>{
        serr(m.normal_polish(Some(&mask),num(&sigma)?,count(&passes,"normal passes")?,&options(o)?))
    });
    e.register_fn("mask_preview",|m:&mut Mesh,mask:RefineMask|->Res<Mesh>{serr(m.mask_preview(&mask))});
    use geomeshy_mesh::refine::DetailBand;
    fn detail_bands(levels:Array,gains:Array)->Res<Vec<DetailBand>>{
        if levels.len()!=gains.len()||levels.len()>8{return err("multiscale: matching levels/gains, at most 8 bands");}
        levels.iter().zip(&gains).map(|(n,g)|Ok(DetailBand{passes:count(n,"diffusion passes")?,gain:num(g)?})).collect()
    }
    e.register_fn("multiscale_polish",|m:&mut Mesh,levels:Array,gains:Array,normal:bool,o:Map|->Res<Mesh>{
        serr(m.multiscale_polish(&detail_bands(levels,gains)?,None,normal,&options(o)?))
    });
    e.register_fn("multiscale_polish",|m:&mut Mesh,mask:RefineMask,levels:Array,gains:Array,normal:bool,o:Map|->Res<Mesh>{
        serr(m.multiscale_polish(&detail_bands(levels,gains)?,Some(&mask),normal,&options(o)?))
    });
    e.register_fn("detail_energy",|m:&mut Mesh,levels:Array,o:Map|->Res<Array>{
        let spec=levels.iter().map(|n|Ok(DetailBand{passes:count(n,"passes")?,gain:1.})).collect::<Res<Vec<_>>>()?;
        Ok(serr(m.detail_energy(&spec,&options(o)?))?.into_iter().map(|b|{
            let mut m=Map::new();m.insert("passes".into(),Dynamic::from(b.passes as INT));
            m.insert("rms".into(),Dynamic::from_float(b.rms));m.insert("maximum".into(),Dynamic::from_float(b.maximum));Dynamic::from_map(m)
        }).collect())
    });
    e.register_fn("repair_patch",|m:&mut Mesh,mask:RefineMask,n:Dynamic,screen:Dynamic,o:Map|->Res<Mesh>{
        serr(m.repair_patch(&mask,count(&n,"solve steps")?,num(&screen)?,&options(o)?))
    });
    e.register_fn("restore_patch",|m:&mut Mesh,reference:Mesh,mask:RefineMask,o:Map|->Res<Mesh>{
        serr(m.restore_patch(&reference,&mask,&options(o)?))
    });
    e.register_fn("refine_mask",|m:&mut Mesh,w:Array|->Res<RefineMask>{
        if w.len()>250_000{return err("refine_mask: at most 250k weights");}
        let w=w.iter().map(num).collect::<Res<Vec<_>>>()?;
        serr(RefineMask::new(m,w))
    });
    e.register_fn("refinement_report",|m:&mut Mesh,reference:Mesh,o:Map|->Res<Map>{
        let q=serr(m.refinement_report(&reference,&options(o)?))?;let mut out=Map::new();
        for (k,v) in [("vertices",q.vertices),("triangles",q.triangles),("moved_vertices",q.moved_vertices)]{
            out.insert(k.into(),Dynamic::from(v as INT));
        }
        for (k,v) in [("rms_displacement",q.rms_displacement),("p95_displacement",q.p95_displacement),
            ("max_displacement",q.max_displacement),("max_face_rotation_deg",q.max_face_rotation_deg),
            ("area_before",q.area_before),("area_after",q.area_after),
            ("min_quality_before",q.min_quality_before),("min_quality_after",q.min_quality_after),
            ("mean_quality_before",q.mean_quality_before),("mean_quality_after",q.mean_quality_after),
            ("roughness_before",q.roughness_before),("roughness_after",q.roughness_after)]{
            out.insert(k.into(),Dynamic::from_float(v));
        }
        for (k,v) in [("volume_before",q.volume_before),("volume_after",q.volume_after),
            ("max_component_volume_relative_change",q.max_component_volume_relative_change)]{
            out.insert(k.into(),v.map(Dynamic::from_float).unwrap_or(Dynamic::UNIT));
        }
        Ok(out)
    });
    e.register_fn("surface_deviation",|m:&mut Mesh,reference:Mesh,n:Dynamic|->Res<Map>{
        let q=serr(m.surface_deviation(&reference,count(&n,"max samples")?))?;
        let mut out=Map::new();
        for (k,v) in [("forward",q.forward),("reverse",q.reverse)]{
            let mut row=Map::new();row.insert("samples".into(),Dynamic::from(v.samples as INT));
            row.insert("rms".into(),Dynamic::from_float(v.rms));row.insert("maximum".into(),Dynamic::from_float(v.maximum));
            out.insert(k.into(),Dynamic::from_map(row));
        }
        Ok(out)
    });
    e.register_fn("refine_surface",|m:&mut Mesh,mode:&str,o:Map|->Res<Mesh>{
        serr(m.refine_surface(serr(Filter::parse(mode))?,&options(o)?))
    });
    e.register_fn("brush_stroke",|m:&mut Mesh,mode:&str,p:Dynamic,radius:Dynamic,o:Map|->Res<Mesh>{
        serr(m.brush_stroke(serr(Filter::parse(mode))?,&points(&p)?,num(&radius)?,&options(o)?))
    });
    e.register_fn("bilateral_smooth",|m:&mut Mesh,s:Dynamic,n:Dynamic|->Res<Mesh>{
        serr(m.refine_surface(Filter::Bilateral,&RefineOptions{strength:num(&s)?,iterations:count(&n,"iterations")?,..Default::default()}))
    });
    e.register_fn("taubin_smooth",|m:&mut Mesh,s:Dynamic,mu:Dynamic,n:Dynamic|->Res<Mesh>{
        let s=num(&s)?;let mu=num(&mu)?;
        if s<=0.||mu>0.{return err("taubin_smooth: positive lambda and nonpositive mu required");}
        serr(m.refine_surface(Filter::Taubin,&RefineOptions{strength:s,compensation:-mu/s,iterations:count(&n,"iterations")?,..Default::default()}))
    });
    e.register_fn("preserve_volume",|m:&mut Mesh,reference:Mesh,amount:Dynamic,o:Map|->Res<Mesh>{
        serr(m.preserve_volume(&reference,num(&amount)?,&options(o)?))
    });
    e.register_fn("remove_spikes",|m:&mut Mesh,t:Dynamic|->Res<Mesh>{
        serr(m.refine_surface(Filter::Despeckle,&RefineOptions{spike_threshold:num(&t)?,..Default::default()}))
    });
    e.register_fn("smooth_colors",|m:&mut Mesh,s:Dynamic,n:Dynamic|->Res<Mesh>{
        serr(m.smooth_colors(&RefineOptions{strength:num(&s)?,iterations:count(&n,"iterations")?,..Default::default()},0.25))
    });
    e.register_fn("smooth_colors",|m:&mut Mesh,o:Map,sigma:Dynamic|->Res<Mesh>{
        serr(m.smooth_colors(&options(o)?,num(&sigma)?))
    });
}

/// Options of `hidden_faces` and `remove_hidden`.
pub(crate) fn hidden_options(o: Map) -> Res<geomeshy_mesh::hidden::HiddenOptions> {
    let mut opt = geomeshy_mesh::hidden::HiddenOptions::default();
    for (k, v) in &o {
        match k.as_str() {
            "rays" => opt.rays = count(v, "rays")?,
            "spacing" => opt.spacing = num(v)?,
            "ground" => opt.ground = Some(num(v)?),
            "backfaces" => opt.backfaces = v.as_bool().map_err(|_| "backfaces must be true or false")?,
            other => return err(format!("remove_hidden: unknown option '{other}'; options: rays, spacing, ground, backfaces")),
        }
    }
    Ok(opt)
}

fn register_optimize(e: &mut Engine) {
    // Faces no ray from outside can reach: buried in other parts or sealed inside.
    e.register_fn("remove_hidden", |m: &mut Mesh| -> Res<Mesh> { serr(m.remove_hidden(&Default::default())) });
    e.register_fn("remove_hidden", |m: &mut Mesh, options: Map| -> Res<Mesh> {
        serr(m.remove_hidden(&hidden_options(options)?))
    });
    e.register_fn("hidden_faces", |m: &mut Mesh, options: Map| -> Res<Array> {
        let ids = serr(geomeshy_mesh::hidden::hidden_faces(m, &hidden_options(options)?))?;
        Ok(ids.into_iter().map(|i| Dynamic::from(i as INT)).collect())
    });
}

fn register_uv(e: &mut Engine) {
    use geomeshy_mesh::uv::{unwrap, UvOptions};
    fn uv_options(o: Map) -> Res<UvOptions> {
        let mut opt = UvOptions::default();
        for (k, v) in &o {
            match k.as_str() {
                "size" => opt.size = count(v, "size")?,
                "padding" => opt.padding = count(v, "padding")?,
                "hard_angle" => opt.hard_angle = num(v)?,
                "max_stretch" => opt.max_stretch = num(v)?,
                other => return err(format!("uv_report: unknown option '{other}'; options: size, padding, hard_angle, max_stretch")),
            }
        }
        Ok(opt)
    }
    fn report(m: &Mesh, o: &UvOptions) -> Res<Dynamic> {
        let r = serr(unwrap(m, o).and_then(|u| u.report(m)))?;
        rhai::serde::to_dynamic(geomeshy_validation::check::uv_report(&r))
    }
    // Quality of the automatic atlas `geomeshy bake` would make; the mesh does not change.
    e.register_fn("uv_report", |m: &mut Mesh| -> Res<Dynamic> { report(m, &Default::default()) });
    e.register_fn("uv_report", |m: &mut Mesh, options: Map| -> Res<Dynamic> { report(m, &uv_options(options)?) });
}

fn register_repair(e:&mut Engine){
    e.register_fn("excise_faces",|m:&mut Mesh,ids:Array|->Res<Mesh>{
        let ids=ids.iter().map(|v|count(v,"face index")).collect::<Res<Vec<_>>>()?;
        serr(m.excise_faces(&ids))
    });
    e.register_fn("face_indices_facing",|m:&mut Mesh,d:Dynamic,a:Dynamic|->Res<Array>{
        let ids=serr(m.face_indices_facing(pt(&d)?,num(&a)?))?;
        if ids.len()>50_000{return err("face_indices_facing: output limited to 50k indices");}
        Ok(ids.into_iter().map(|i|Dynamic::from(i as INT)).collect())
    });

    use geomeshy_mesh::repair::FillOptions;
    e.register_fn("self_intersections",|m:&mut Mesh,tol:Dynamic,max:Dynamic|->Res<Map>{
        let q=serr(m.self_intersections(num(&tol)?,count(&max,"max hits")?))?;
        let mut out=Map::new();
        let pairs:Array=q.pairs.into_iter().map(|p|{
            let mut row=Map::new();row.insert("first".into(),Dynamic::from(p.first as INT));
            row.insert("second".into(),Dynamic::from(p.second as INT));row.insert("coplanar".into(),Dynamic::from(p.coplanar));
            Dynamic::from_map(row)
        }).collect();
        out.insert("pairs".into(),Dynamic::from_array(pairs));out.insert("truncated".into(),Dynamic::from(q.truncated));
        out.insert("candidate_tests".into(),Dynamic::from(q.candidate_tests as INT));Ok(out)
    });
    e.register_fn("intersection_preview",|m:&mut Mesh,tol:Dynamic,max:Dynamic|->Res<Mesh>{
        serr(m.intersection_preview(num(&tol)?,count(&max,"max hits")?))
    });
    e.register_fn("boundary_info",|m:&mut Mesh|->Res<Array>{
        let q=serr(m.boundary_info())?;
        if q.len()>4096{return err("boundary_info: output budget exceeded");}
        Ok(q.into_iter().map(|b|{
            let mut row=Map::new();row.insert("index".into(),Dynamic::from(b.index as INT));
            row.insert("vertices".into(),Dynamic::from(b.vertices as INT));
            row.insert("perimeter".into(),Dynamic::from_float(b.perimeter));row.insert("diameter".into(),Dynamic::from_float(b.diameter));
            row.insert("max_planarity_error".into(),b.max_planarity_error.map(Dynamic::from_float).unwrap_or(Dynamic::UNIT));Dynamic::from_map(row)
        }).collect())
    });
    e.register_fn("fill_small_holes",|m:&mut Mesh,opts:Map|->Res<Map>{
        let mut o=FillOptions::default();
        for (k,v) in &opts{match k.as_str(){
            "max_perimeter"=>o.max_perimeter=num(v)?,"max_vertices"=>o.max_vertices=count(v,"max vertices")?,
            "planarity"=>o.planarity=num(v)?,"max_holes"=>o.max_holes=count(v,"max holes")?,
            "contact_tolerance"=>o.contact_tolerance=num(v)?,"color"=>o.color=rgb(v)?,
            other=>return err(format!("fill_small_holes: unknown option '{other}'")),
        }}
        let q=serr(m.fill_small_holes(o))?;let mut row=Map::new();
        row.insert("mesh".into(),Dynamic::from(q.mesh));row.insert("filled".into(),Dynamic::from(q.filled as INT));
        row.insert("skipped".into(),Dynamic::from(q.skipped as INT));
        row.insert("rejected".into(),Dynamic::from_array(q.rejected.into_iter().map(|(i,e)|{
            let mut m=Map::new();m.insert("index".into(),Dynamic::from(i as INT));m.insert("reason".into(),Dynamic::from(e));Dynamic::from_map(m)
        }).collect()));Ok(row)
    });

    e.register_fn("repair_audit",|m:&mut Mesh,area:Dynamic|->Res<Map>{
        let q=serr(m.repair_audit(num(&area)?))?;let mut out=Map::new();
        for (k,v) in [("vertices",q.vertices),("faces",q.faces),("invalid_vertices",q.invalid_vertices),
            ("invalid_faces",q.invalid_faces),("degenerate_faces",q.degenerate_faces),("duplicate_faces",q.duplicate_faces),
            ("unused_vertices",q.unused_vertices),("boundary_edges",q.boundary_edges),
            ("nonmanifold_edges",q.nonmanifold_edges),("winding_conflicts",q.winding_conflicts)]{
            out.insert(k.into(),Dynamic::from(v as INT));
        }
        out.insert("valid_vertex_links".into(),Dynamic::from(q.valid_vertex_links));Ok(out)
    });
    e.register_fn("sanitize_mesh",|m:&mut Mesh,area:Dynamic|->Res<Mesh>{serr(m.sanitize_mesh(num(&area)?))});
    e.register_fn("repair_winding",|m:&mut Mesh,outward:bool|->Res<Mesh>{serr(m.repair_winding(outward))});
    e.register_fn("remove_small_components",|m:&mut Mesh,n:Dynamic,area:Dynamic|->Res<Mesh>{
        serr(m.remove_small_components(count(&n,"minimum faces")?,num(&area)?))
    });
}
