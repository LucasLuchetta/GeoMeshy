//! `geomeshy`: the GeoMeshy command line.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use geomeshy_render::photo::{gif, photo, PhotoOptions};
use geomeshy_render::{beauty, pixel, render, view_angles, RenderOptions, Style};
use geomeshy_validation::{critic, quality};
use geomeshy_workflow::{default_out, deliver, read_json, studio, summary, tracked, Run};
use serde_json::{json, Value};

const HELP: &str = "geomeshy — the 3D geometry engine built for AI agents

USAGE
  geomeshy build <model.geo|model.rhai>... [--out DIR]
      Build models: GLB/OBJ/STL, HTML viewer, PNG contact sheet, JSON checks.
  geomeshy skin <model.rhai> -o <file.glb> [--smooth]
      Export a bind skeleton, vertex weights and optional build_animations() clips.
      --smooth blends normals under 55 degrees and shares vertices: smaller, no facets.
  geomeshy eval <expression> -o <file.glb|obj|stl> [--png FILE]
      Evaluate a one-off expression, e.g. 'box(1, 0.6, 0.08).named(\"plate\")'.
  geomeshy render <model.geo|model.rhai> -o <file.png> [--view NAME|YAW,PITCH] [--size W[xH]] [--focus PART]
                  [--style studio|toon|toon-advanced|anime] [--sun X,Y,Z] [--bg R,G,B]
                  [--line 0..4] [--ink 0..1] (toon-advanced and anime controls)
                  [--preset dark-fantasy] [--pixel-scale 1..8]
  geomeshy showcase <actor.geo|rhai> <scene.geo|rhai> -o <file.png> [--pixel-scale 1..8]
      One horizontal strip: front, side, back, three-quarter and game view.
  geomeshy stage <model.rhai> -o <file.png> [--size WxH] [--ss 1..4]
      Finished anime picture from const STAGE: lights, sky, wet floor, fog, sparks and bloom.
  geomeshy film <model.rhai> -o <file.mp4|DIR> [--size WxH] [--ss 1..4] [--from S] [--to S] [--at S,S,...] [--jobs N] [--fast]
      Moving anime picture from const FILM and the clips of build_animations(). MP4 needs
      ffmpeg; a folder gets PNG frames; --at saves only those seconds as pictures.
      --fast draws at half size with lighter shadows and reflections, and enlarges the MP4.
  geomeshy beauty <model.geo|model.rhai> -o <file.png> [--yaw D] [--pitch D] [--size WxH] [--device cpu|gpu]
      PBR presentation shot via headless Chrome/Edge (GEOMESHY_BROWSER).
      Also takes a .glb, for example a baked one, and shows its textures.
  geomeshy run <dir> init <plan.json>
  geomeshy run <dir> candidate <model.geo|model.rhai> [--change PART]... [--remove PART]...
  geomeshy run <dir> accept|reject <evidence>
  geomeshy run <dir> status|finish|studio
  geomeshy compare <before.json> <after.json> [--allow-change P]... [--allow-removal P]...
                   [--min-triangle-ratio R] [--out FILE]
  geomeshy likeness <model.rhai> -o <DIR> [--view NAME]
      Compare with the pictures of const REFERENCE at the same scale: side by side, overlaid,
      silhouettes, height lines and close-ups. Prints the largest differences in meters.
  geomeshy critic <reference.png> <candidate.png> [--view NAME] [--landmarks FILE]
  geomeshy look <model.geo|model.rhai> -o <file.png> [--views A,B] [--angle YAW,PITCH]... [--focus PART] [--size N]
      Fast contact sheet without exports. --focus zooms on matching parts.
  geomeshy photo <model.geo|model.rhai> -o <file.png> [--yaw D] [--pitch D] [--size WxH] [--samples N]
                 [--zoom K] [--fov D] [--bg R,G,B] [--sun X,Y,Z] [--exposure K] [--object NAME] [--focus PART] [--no-floor]
                 [--light day|studio] [--lens K]
      Presentation render on the CPU: soft shadows, sky light, metals, glow. --light studio is a dark
      set with soft boxes, a polished floor and the relief of materials; --lens 0.02 blurs the distance.
  geomeshy turntable <model.geo|model.rhai> -o <file.gif|file.mp4> [--frames N] [--seconds S] [photo options]
      Looping GIF of the model turning.
  geomeshy vary <model.rhai> -o <sheet.png> --set NAME=A,B,C|LOW..HIGH ... [--count N] [photo options]
      Build many versions at once and compare them on one sheet. The script marks
      its knobs with vary(\"name\", default). Lists are combined; ranges are sampled.
  geomeshy uv <model.geo|model.rhai> -o <layout.png> [--size N] [--padding N] [--hard-angle D] [--max-stretch K]
      Automatic UV atlas: saves the layout and prints its quality report.
  geomeshy bake <model.geo|model.rhai> [--out DIR] [--size N] [--maps color,ao,normal,orm,light] [--remove-hidden]
                [--ao-in-color] [--rays N] [--ao-distance M] [--cage M] [--samples 1..4] [uv options]
                [--light-size N] [--light-rays N]
      Textured GLB plus PNG maps, UV layout and report. The normal map needs a
      detailed version of the model in the same file, fn build_high(), or const TEXTURES,
      whose materials are painted into the maps. With const LIGHT (sun, lamps, sky) it also
      writes a light map with bounces (.hdr) and a GLB that shows it.
  geomeshy api [TEXT]
      Exact signatures of the script API, all of it or what matches TEXT.
  geomeshy check <file.glb>
      Read a GLB the way an engine would and list errors and warnings as JSON.
  geomeshy materials [--query TEXT] [--category NAME] [--finish NAME] [--out SHEET.png]   native PBR materials
  geomeshy guide [NAME]
      Print a guide; without a name, list them. For a character start with `geomeshy guide character`.
  geomeshy tools [--query TEXT]
      Discover native Rhai capabilities, source locations and example recipes.
  geomeshy mcp --workspace <dir> [--allow-build]
  geomeshy studio [dir] [--port N] [--no-open]
      GeoMeshy Studio in the browser: follow agents live, inspect models and versions.
      Listens only on this computer. The desktop application needs no port.
  geomeshy project init [dir] [--name TEXT]
      Keep every build of this folder as a version and show it in the Studio.
  geomeshy project status [dir]
  geomeshy --version | --help
";

struct Args {
    pos: Vec<String>,
    flags: Vec<(String, Option<String>)>,
}

impl Args {
    /// `--name value` pairs; listed `switches` take no value.
    fn parse(raw: &[String], switches: &[&str]) -> Result<Args, String> {
        let (mut pos, mut flags) = (Vec::new(), Vec::new());
        let mut it = raw.iter();
        while let Some(a) = it.next() {
            if let Some(name) = a
                .strip_prefix("--")
                .or_else(|| (a == "-o").then_some("out"))
            {
                // Both --name value and --name=value.
                let (name, joined) = name.split_once('=').map_or((name, None), |(n, v)| (n, Some(v.to_string())));
                if switches.contains(&name) {
                    flags.push((name.to_string(), None));
                } else {
                    let v = joined.or_else(|| it.next().cloned()).ok_or_else(|| format!("--{name} needs a value"))?;
                    flags.push((name.to_string(), Some(v)));
                }
            } else {
                pos.push(a.clone());
            }
        }
        Ok(Args { pos, flags })
    }
    fn one(&self, k: &str) -> Option<&str> {
        self.flags
            .iter()
            .rev()
            .find(|f| f.0 == k)
            .and_then(|f| f.1.as_deref())
    }
    fn many(&self, k: &str) -> Vec<String> {
        self.flags
            .iter()
            .filter(|f| f.0 == k)
            .filter_map(|f| f.1.clone())
            .collect()
    }
    fn number(&self, k: &str, default: f64) -> Result<f64, String> {
        match self.one(k) {
            None => Ok(default),
            Some(v) => v.parse::<f64>().ok().filter(|x| x.is_finite()).ok_or(format!("--{k}: expected a number")),
        }
    }
    fn has(&self, k: &str) -> bool {
        self.flags.iter().any(|f| f.0 == k)
    }
    fn check(&self, allowed: &[&str]) -> Result<(), String> {
        match self.flags.iter().find(|f| !allowed.contains(&f.0.as_str())) {
            Some(f) => Err(format!("unknown option --{}", f.0)),
            None => Ok(()),
        }
    }
}

fn floats(s: &str, n: usize, what: &str) -> Result<Vec<f64>, String> {
    let v: Vec<f64> = s
        .split(',')
        .map(|x| x.trim().parse::<f64>())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("{what}: expected {n} comma-separated numbers"))?;
    if v.len() != n {
        return Err(format!("{what}: expected {n} comma-separated numbers"));
    }
    Ok(v)
}

fn size(s: &str) -> Result<(usize, usize), String> {
    let parts: Vec<&str> = s.split(['x', 'X']).collect();
    let p = |x: &str| {
        x.trim()
            .parse::<usize>()
            .ok()
            .filter(|v| (16..=8192).contains(v))
            .ok_or_else(|| format!("bad size {s}"))
    };
    match parts.as_slice() {
        [a] => Ok((p(a)?, p(a)?)),
        [a, b] => Ok((p(a)?, p(b)?)),
        _ => Err(format!("bad size {s}")),
    }
}

fn print_json(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

fn cmd_build(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out"])?;
    if a.pos.is_empty() {
        return Err("build: give at least one model file".into());
    }
    let mut failed = false;
    // Codex, scripts and people that use the CLI are followed like MCP agents.
    let name = std::env::var("GEOMESHY_AGENT").unwrap_or_else(|_| "cli".into());
    let actor = geomeshy_project::Actor::new(&name, "cli");
    for p in &a.pos {
        let path = Path::new(p);
        let out = a
            .one("out")
            .map(PathBuf::from)
            .unwrap_or_else(|| default_out(path));
        let store = geomeshy_project::Store::find(path);
        match tracked::build(tracked::begin(store.as_ref(), &actor, "build", Some(path)), path, &out) {
            Ok((_, rep)) => {
                println!("{}", summary(path, &rep, &out));
                failed |= rep["checks"]
                    .as_object()
                    .is_some_and(|c| c.values().any(|v| v["ok"] != json!(true)));
            }
            Err(e) => {
                eprintln!("error: {e}");
                failed = true;
            }
        }
    }
    Ok(if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

/// Where built skins wait for the next run: `GEOMESHY_CACHE`, or the cache folder of the user.
/// `GEOMESHY_CACHE=off` keeps none.
fn cache_dir() -> Option<std::path::PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    match var("GEOMESHY_CACHE") {
        Some(d) if d == Path::new("off") => None,
        Some(d) => Some(d),
        None if cfg!(windows) => var("LOCALAPPDATA").map(|d| d.join("GeoMeshy").join("cache")),
        None if cfg!(target_os = "macos") => var("HOME").map(|d| d.join("Library/Caches/geomeshy")),
        None => var("XDG_CACHE_HOME").or_else(|| var("HOME").map(|d| d.join(".cache"))).map(|d| d.join("geomeshy")),
    }
}

fn cmd_skin(a:&Args)->Result<ExitCode,String>{
    a.check(&["out","smooth"])?;
    let [src]=a.pos.as_slice() else{return Err("skin: give one Rhai model file".into());};
    let out=Path::new(a.one("out").ok_or("skin: give -o <file.glb>")?);
    if !out.extension().is_some_and(|e|e.eq_ignore_ascii_case("glb")){
        return Err("skin: output must be .glb".into());
    }
    let (skin,clips,_)=geomeshy_lang::load_performance_kept(Path::new(src),cache_dir().as_deref())?;
    let mut bytes=geomeshy_export::to_animated_glb(&skin,&clips).map_err(|e|e.to_string())?;
    if a.has("smooth"){bytes=geomeshy_export::weld_glb(&bytes,55.0).map_err(|e|e.to_string())?;}
    if let Some(dir)=out.parent().filter(|p|!p.as_os_str().is_empty()){
        std::fs::create_dir_all(dir).map_err(|e|e.to_string())?;
    }
    std::fs::write(out,bytes).map_err(|e|e.to_string())?;
    print_json(&json!({"file":out.display().to_string(),"bones":skin.rig().bones().len(),
        "vertices":skin.mesh().v.len(),"triangles":skin.mesh().f.len(),"animations":clips.len()}));
    Ok(ExitCode::SUCCESS)
}

fn cmd_eval(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "png"])?;
    let src = a.pos.first().ok_or("eval: give an expression")?;
    let out = a.one("out").ok_or("eval: give -o <file>")?;
    let m = geomeshy_lang::eval_mesh(src)?;
    geomeshy_export::export(&m, Path::new(out)).map_err(|e| e.to_string())?;
    if let Some(png) = a.one("png") {
        geomeshy_render::sheet(&m, &Default::default())?
            .save(Path::new(png))
            .map_err(|e| e.to_string())?;
    }
    print_json(&geomeshy_validation::check::report(&m, None)?);
    Ok(ExitCode::SUCCESS)
}

fn load(path: &str) -> Result<geomeshy_lang::Model, String> {
    geomeshy_lang::load_model_limited(Path::new(path), Some(geomeshy_workflow::BUILD_LIMIT))
}

fn cmd_render(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "view", "size", "style", "sun", "bg", "ss", "preset", "pixel-scale", "line", "ink", "focus"])?;
    let m = load(a.pos.first().ok_or("render: give a model file")?)?;
    let mut o = match a.one("preset") {
        None => RenderOptions::default(),
        Some("dark-fantasy") => pixel::dark_fantasy_options(),
        Some(_) => return Err("--preset: expected dark-fantasy".into()),
    };
    if let Some(v) = a.one("view") {
        o.view = match view_angles(v) {
            Some(x) => x,
            None => {
                let f = floats(v, 2, "--view")?;
                (f[0], f[1])
            }
        };
    }
    if let Some(s) = a.one("size") {
        o.size = size(s)?;
    }
    let style = a
        .one("style")
        .or(if a.has("preset") { None } else { m.meta.style.as_deref() });
    if let Some(style) = style {
        o.style = Style::parse(style).ok_or("--style: studio, toon, toon-advanced or anime")?;
    }
    for (flag, target, max) in [("line", &mut o.line, 4.0), ("ink", &mut o.ink, 1.0)] {
        if a.has(flag) {
            if !matches!(o.style, Style::ToonAdvanced | Style::Anime) {
                return Err(format!("--{flag}: requires --style toon-advanced or anime"));
            }
            *target = a.one(flag)
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite() && (0.0..=max).contains(v))
                .ok_or_else(|| format!("--{flag}: expected a finite number from 0 to {max}"))?;
        }
    }
    if let Some(s) = a.one("sun") {
        let f = floats(s, 3, "--sun")?;
        o.sun = Some(geomeshy_core::Vec3::new(f[0], f[1], f[2]));
    }
    if let Some(b) = a.one("bg") {
        let f = floats(b, 3, "--bg")?;
        o.bg = Some([f[0], f[1], f[2]]);
    }
    if let Some(ss) = a.one("ss") {
        o.ss = ss
            .parse()
            .ok()
            .filter(|v| (1..=4).contains(v))
            .ok_or("--ss: 1 to 4")?;
    }
    let out = a.one("out").ok_or("render: give -o <file.png>")?;
    let scale = a.one("pixel-scale").map(|v| v.parse::<usize>().map_err(|_| "--pixel-scale: expected integer 1..8")).transpose()?.or(if a.has("preset") { Some(3) } else { None });
    if scale.is_some() && a.one("ss").is_some_and(|v| v != "1") {
        return Err("pixel rendering requires --ss 1".into());
    }
    // Objects stay where the script put them, as in `photo` and the exported GLB.
    let mesh = m.asset.as_ref().map_or_else(|| m.mesh.clone(), |a| {
        if matches!(o.style, Style::ToonAdvanced | Style::Anime) { a.shaded() } else { a.assembled() }
    });
    if let Some(part) = a.one("focus") {
        o.frame = Some(geomeshy_render::focus_frame(&mesh, part)?);
    }
    let img = match scale {
        Some(scale) => pixel::render_pixel(&mesh, &o, scale)?,
        None => render(&mesh, &o),
    };
    img.save(Path::new(out))
        .map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(ExitCode::SUCCESS)
}

fn cmd_stage(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "size", "ss"])?;
    let m = load(a.pos.first().ok_or("stage: give a model file")?)?;
    let v = m.meta.stage.as_ref().ok_or("stage: the model needs a const STAGE; see docs/stage.md")?;
    let mut s = geomeshy_render::stage::Stage::parse(v)?;
    if let Some(x) = a.one("size") {
        s.size = size(x)?;
    }
    let ss = match a.one("ss") {
        Some(x) => x.parse().ok().filter(|v| (1..=4).contains(v)).ok_or("--ss: 1 to 4")?,
        None => 2,
    };
    let out = a.one("out").ok_or("stage: give -o <file.png>")?;
    let mesh = m.asset.as_ref().map_or_else(|| m.mesh.clone(), |a| a.shaded());
    geomeshy_render::stage::render_stage(&mesh, &s, ss).save(Path::new(out)).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(ExitCode::SUCCESS)
}

/// MP4 written by `ffmpeg` while the frames come.
struct Movie {
    ffmpeg: std::process::Child,
    pipe: std::process::ChildStdin,
}
impl Movie {
    /// `drawn` is the size of the frames and `size` that of the film.
    fn new(out: &Path, drawn: (usize, usize), size: (usize, usize), fps: f64, fast: bool) -> Result<Movie, String> {
        if size.0 % 2 + size.1 % 2 > 0 {
            return Err("MP4 needs an even width and height".into());
        }
        let mut run = std::process::Command::new("ffmpeg");
        run.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", &format!("{}x{}", drawn.0, drawn.1)])
            .args(["-r", &fps.to_string(), "-i", "-"]);
        if drawn != size {
            run.args(["-vf", &format!("scale={}:{}:flags=lanczos", size.0, size.1)]);
        }
        let (preset, crf) = if fast { ("veryfast", "18") } else { ("slow", "15") };
        let mut ffmpeg = run
            .args(["-c:v", "libx264", "-preset", preset, "-crf", crf, "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
            .arg(out)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("cannot run ffmpeg ({e}), which MP4 needs"))?;
        let pipe = ffmpeg.stdin.take().expect("piped");
        Ok(Movie { ffmpeg, pipe })
    }
    fn push(&mut self, im: &geomeshy_render::Image) -> Result<(), String> {
        std::io::Write::write_all(&mut self.pipe, &im.to_rgb8()).map_err(|e| format!("ffmpeg stopped: {e}"))
    }
    fn finish(mut self) -> Result<(), String> {
        drop(self.pipe);
        match self.ffmpeg.wait() {
            Ok(end) if end.success() => Ok(()),
            _ => Err("ffmpeg failed".into()),
        }
    }
}

fn cmd_film(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "size", "ss", "from", "to", "at", "jobs", "fast"])?;
    let src = a.pos.first().ok_or("film: give a model file")?;
    let out = Path::new(a.one("out").ok_or("film: give -o <file.mp4> or a folder")?);
    let clock = std::time::Instant::now();
    let (skin, clips, meta) = geomeshy_lang::load_performance_kept(Path::new(src), cache_dir().as_deref())?;
    let built = clock.elapsed().as_secs_f64();
    let none = json!({});
    let film = geomeshy_render::film::Film::parse(
        meta.film.as_ref().ok_or("film: the model needs a const FILM; see docs/stage.md")?,
        meta.stage.as_ref().unwrap_or(&none),
    )?;
    for s in &film.shots {
        if !clips.iter().any(|c| c.name() == s.clip) {
            let names: Vec<_> = clips.iter().map(|c| c.name()).collect();
            return Err(format!("film: no clip named \"{}\"; build_animations() has: {}", s.clip, names.join(", ")));
        }
    }
    let ss = match a.one("ss") {
        Some(x) => x.parse().ok().filter(|v| (1..=4).contains(v)).ok_or("--ss: 1 to 4")?,
        None if a.has("fast") => 1,
        None => 2,
    };
    // The size of the film, and that of the drawing: half of it in a fast one, which `ffmpeg` enlarges.
    let fast = a.has("fast");
    let forced = a.one("size").map(size).transpose()?;
    let drawn = |(w, h): (usize, usize)| if fast && w.min(h) > 320 { (w.div_ceil(2), h.div_ceil(2)) } else { (w, h) };
    let second = |k: &str, d: f64| a.one(k).map_or(Ok(d), |x| x.parse::<f64>().map_err(|_| format!("--{k}: give seconds")));
    let smooth = geomeshy_render::Smooth::of(skin.mesh());
    // The mesh is a copy of the skin's; only its points change.
    let draw = &|mesh: &mut geomeshy_mesh::Mesh, time: f64| -> Result<geomeshy_render::Image, String> {
        let mut f = film.frame(time)?;
        f.stage.size = drawn(forced.unwrap_or(f.stage.size));
        f.stage.draft = fast;
        let clip = clips.iter().find(|c| c.name() == f.shot.clip).expect("checked above");
        mesh.v = skin.posed(&clip.sample(f.at, false)?)?;
        let mut im = geomeshy_render::stage::render_posed(mesh, &smooth, &f.stage, ss);
        if f.light < 1.0 {
            im.px.iter_mut().flatten().for_each(|c| *c *= f.light);
        }
        Ok(im)
    };
    let (from, to) = (second("from", 0.0)?.max(0.0), second("to", film.seconds())?.min(film.seconds()));
    // Whole frames share the processor. A large one needs more than 1 GB, so fewer run at once.
    let (w, h) = drawn(forced.unwrap_or(film.frame(from)?.stage.size));
    let fit = (34_000_000 / (w * h * ss * ss).max(1)).clamp(1, 64);
    let cores = std::thread::available_parallelism().map_or(1, |x| x.get());
    let jobs = match a.one("jobs") {
        Some(x) => x.parse().ok().filter(|n| (1..=64).contains(n)).ok_or("--jobs: frames drawn at the same time, 1 to 64")?,
        None => cores.min(fit),
    };
    // Draws on `jobs` threads and hands the frames over in order. A thread holds its frame until its
    // turn, so memory stays bounded when the output is slow.
    let play = |frames: std::ops::Range<usize>, sink: &mut (dyn FnMut(usize, geomeshy_render::Image) -> Result<(), String> + Send)| -> Result<(), String> {
        use std::sync::{atomic::{AtomicUsize, Ordering}, Condvar, Mutex};
        let next = AtomicUsize::new(frames.start);
        let turn = Mutex::new((frames.start, Ok(()), sink));
        let ready = Condvar::new();
        std::thread::scope(|s| {
            for _ in 0..jobs.min(frames.len()) {
                s.spawn(|| geomeshy_render::with_threads(cores.div_ceil(jobs), || {
                    let mut mesh = skin.mesh().clone();
                    loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= frames.end {
                        break;
                    }
                    let im = draw(&mut mesh, i as f64 / film.fps);
                    let held = turn.lock().expect("film: a frame failed");
                    let mut t = ready.wait_while(held, |t| t.0 != i && t.1.is_ok()).expect("film: a frame failed");
                    if t.1.is_ok() {
                        t.1 = im.and_then(|im| (t.2)(i, im));
                        t.0 += 1;
                    }
                    let stop = t.1.is_err();
                    drop(t);
                    ready.notify_all();
                    if stop {
                        break;
                    }
                    }
                }));
            }
        });
        turn.into_inner().map_err(|_| "film: a frame failed".to_string())?.1
    };
    let report = |frames: usize| {
        let drawn = clock.elapsed().as_secs_f64() - built;
        eprintln!("model {built:.1} s, {frames} frames {drawn:.1} s ({:.2} s each)", drawn / frames.max(1) as f64);
    };
    let save = |im: geomeshy_render::Image, p: &Path| im.save(p).map_err(|e| format!("{}: {e}", p.display()));
    if let Some(list) = a.one("at") {
        for t in list.split(',') {
            let t: f64 = t.trim().parse().map_err(|_| "--at: give seconds, as in 0.5,2")?;
            let stem = out.with_extension("");
            let p = format!("{}_{t:05.2}.png", stem.display());
            save(draw(&mut skin.mesh().clone(), t)?, Path::new(&p))?;
            println!("{p}");
        }
        return Ok(ExitCode::SUCCESS);
    }
    let (first, last) = ((from * film.fps).round() as usize, (to * film.fps).round() as usize);
    if last <= first {
        return Err("film: --from must be before --to".into());
    }
    if out.extension().is_none() {
        std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
        play(first..last, &mut |i, im| save(im, &out.join(format!("{i:05}.png"))))?;
        report(last - first);
        println!("{}", out.display());
        return Ok(ExitCode::SUCCESS);
    }
    let size = film.frame(from)?.stage.size;
    let size = forced.unwrap_or(size);
    if size.0 % 2 + size.1 % 2 > 0 {
        return Err("film: MP4 needs an even width and height".into());
    }
    let mut movie = Movie::new(out, drawn(size), size, film.fps, fast)?;
    play(first..last, &mut |_, im| {
        if (im.w, im.h) != drawn(size) {
            return Err("film: every shot needs the same size".into());
        }
        movie.push(&im)
    })?;
    movie.finish()?;
    report(last - first);
    println!("{}", out.display());
    Ok(ExitCode::SUCCESS)
}

fn cmd_look(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "views", "angle", "focus", "size"])?;
    let m = load(a.pos.first().ok_or("look: give a model file")?)?;
    let mut o = geomeshy_render::SheetOptions {
        title: m.meta.title.clone().unwrap_or_default(),
        focus: a.one("focus").map(String::from),
        ..Default::default()
    };
    if let Some(s) = &m.meta.style {
        o.style = Style::parse(s).ok_or("STYLE must be studio, toon, toon-advanced or anime")?;
    }
    if let Some(v) = &m.meta.views {
        o.views = v.clone();
    }
    if a.has("views") || a.has("angle") {
        o.views = a.one("views").map(split_views).unwrap_or_default();
        o.views.extend(a.many("angle"));
    }
    if let Some(s) = a.one("size") {
        o.size = size(s)?.0;
    }
    let out = a.one("out").ok_or("look: give -o <file.png>")?;
    geomeshy_workflow::sheet_of(&m, &o)?
        .save(Path::new(out))
        .map_err(|e| format!("{out}: {e}"))?;
    println!("{out}: {} triangles", m.mesh.f.len());
    for w in m.asset.iter().flat_map(|a| a.report().1) {
        println!("  WARNING {w}");
    }
    Ok(ExitCode::SUCCESS)
}

const PHOTO_FLAGS: [&str; 15] = ["light", "lens", "out", "yaw", "pitch", "size", "samples", "zoom", "fov", "bg", "sun", "exposure", "object", "focus", "no-floor"];

/// Camera, light and quality flags shared by `photo`, `turntable` and `vary`.
fn photo_options(a: &Args, mut o: PhotoOptions) -> Result<PhotoOptions, String> {
    o.yaw = a.number("yaw", o.yaw)?;
    o.pitch = a.number("pitch", o.pitch)?;
    o.zoom = a.number("zoom", o.zoom)?.max(0.01);
    o.fov = a.number("fov", o.fov)?.clamp(2.0, 120.0);
    o.exposure = a.number("exposure", o.exposure)?;
    o.samples = a.number("samples", o.samples as f64)? as usize;
    o.floor = !a.has("no-floor");
    o.lens = a.number("lens", o.lens)?.clamp(0.0, 0.5);
    if let Some(l) = a.one("light") {
        o.light = match l {
            "day" => geomeshy_render::photo::Light::Day,
            "studio" => geomeshy_render::photo::Light::Studio,
            _ => return Err("--light: day or studio".into()),
        };
        if o.light == geomeshy_render::photo::Light::Studio {
            // Dark backdrop and more samples, unless the flags below say otherwise.
            o.background = [0.17, 0.19, 0.23];
            o.samples = o.samples.max(a.number("samples", 160.0)? as usize);
        }
    }
    if let Some(s) = a.one("size") {
        o.size = size(s)?;
    }
    if let Some(b) = a.one("bg") {
        let f = floats(b, 3, "--bg")?;
        o.background = [f[0], f[1], f[2]];
    }
    if let Some(s) = a.one("sun") {
        let f = floats(s, 3, "--sun")?;
        o.sun = geomeshy_core::Vec3::new(f[0], f[1], f[2]);
    }
    Ok(o)
}

/// Apply `--focus` and collect the triangles to trace.
fn photo_setup(a: &Args, m: &geomeshy_lang::Model, o: &mut PhotoOptions) -> Result<geomeshy_render::photo::Scene, String> {
    if let Some(f) = a.one("focus") {
        o.frame = Some(match &m.asset {
            Some(s) => geomeshy_render::focus_frame(&s.assembled(), f)?,
            None => geomeshy_render::focus_frame(&m.mesh, f)?,
        });
    }
    geomeshy_workflow::photo_scene(m, a.one("object"))
}

fn cmd_photo(a: &Args, turn: bool) -> Result<ExitCode, String> {
    let extra: &[&str] = if turn { &["frames", "seconds"] } else { &[] };
    a.check(&[&PHOTO_FLAGS, extra].concat())?;
    let m = load(a.pos.first().ok_or("give a model file")?)?;
    let out = a.one("out").ok_or("give -o <file>")?;
    let mut o = PhotoOptions::default();
    if turn {
        (o.size, o.samples, o.all_around) = ((480, 480), 24, true);
    }
    let mut o = photo_options(a, o)?;
    let mut scene = photo_setup(a, &m, &mut o)?;
    let bytes = if turn && out.to_lowercase().ends_with(".mp4") {
        // One turn at 30 frames per second, unless --frames says how many.
        let seconds = a.number("seconds", 4.0)?.clamp(0.5, 60.0);
        let n = (a.number("frames", seconds * 30.0)? as usize).clamp(2, 1800);
        let mut movie = Movie::new(Path::new(out), o.size, o.size, n as f64 / seconds, false)?;
        for i in 0..n {
            o.spin = i as f64 * 360.0 / n as f64;
            movie.push(&photo(&mut scene, &o)?)?;
        }
        movie.finish()?;
        println!("{out}");
        return Ok(ExitCode::SUCCESS);
    } else if turn {
        let n = (a.number("frames", 36.0)? as usize).clamp(2, 240);
        let seconds = a.number("seconds", 4.0)?;
        let mut frames = Vec::with_capacity(n);
        for i in 0..n {
            o.spin = i as f64 * 360.0 / n as f64;
            frames.push(photo(&mut scene, &o)?);
        }
        gif(&frames, seconds)?
    } else {
        photo(&mut scene, &o)?.encode_png()
    };
    std::fs::write(out, bytes).map_err(|e| format!("{out}: {e}"))?;
    println!("{out}");
    Ok(ExitCode::SUCCESS)
}

/// Whole-number flag within what a usize can hold.
fn whole(a: &Args, k: &str, default: usize) -> Result<usize, String> {
    match a.one(k) {
        None => Ok(default),
        Some(v) => v.parse().map_err(|_| format!("--{k}: expected a whole number")),
    }
}

const UV_FLAGS: [&str; 5] = ["out", "size", "padding", "hard-angle", "max-stretch"];

fn uv_options(a: &Args) -> Result<geomeshy_mesh::uv::UvOptions, String> {
    let d = geomeshy_mesh::uv::UvOptions::default();
    let size = whole(a, "size", d.size)?;
    Ok(geomeshy_mesh::uv::UvOptions {
        size,
        // The default gutter shrinks with the texture.
        padding: whole(a, "padding", d.padding.min(size / 128).max(1))?,
        hard_angle: a.number("hard-angle", d.hard_angle)?,
        max_stretch: a.number("max-stretch", d.max_stretch)?,
    })
}

fn cmd_uv(a: &Args) -> Result<ExitCode, String> {
    a.check(&UV_FLAGS)?;
    let [src] = a.pos.as_slice() else { return Err("uv: give one model file".into()) };
    let out = a.one("out").ok_or("uv: give -o <layout.png>")?;
    let r = geomeshy_workflow::bake::uv_model(Path::new(src), Path::new(out), &uv_options(a)?)?;
    print_json(&r);
    Ok(if r["ok"] == json!(true) { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn cmd_bake(a: &Args) -> Result<ExitCode, String> {
    a.check(&[&UV_FLAGS[..], &["maps", "remove-hidden", "ao-in-color", "rays", "ao-distance", "cage", "samples", "light-size", "light-rays"]].concat())?;
    let [src] = a.pos.as_slice() else { return Err("bake: give one model file".into()) };
    let path = Path::new(src);
    let d = geomeshy_bake::BakeOptions::default();
    let asked = a.one("maps");
    let maps: Vec<&str> = asked.unwrap_or("color,ao,normal,light").split(',').map(str::trim).collect();
    if let Some(m) = maps.iter().find(|m| !["color", "ao", "normal", "orm", "light"].contains(m)) {
        return Err(format!("--maps: expected color, ao, normal, orm or light, not \"{m}\""));
    }
    let meters = |k: &str| if a.has(k) { a.number(k, 0.0).map(Some) } else { Ok(None) };
    let o = geomeshy_bake::BakeOptions {
        uv: uv_options(a)?,
        color: maps.contains(&"color"),
        ao: maps.contains(&"ao"),
        normal: maps.contains(&"normal"),
        orm: asked.map(|_| maps.contains(&"orm")),
        light: None,
        light_size: if a.has("light-size") { Some(whole(a, "light-size", 0)?) } else { None },
        light_rays: whole(a, "light-rays", d.light_rays)?,
        ao_in_color: a.has("ao-in-color"),
        rays: whole(a, "rays", d.rays)?,
        ao_distance: meters("ao-distance")?,
        cage: meters("cage")?,
        samples: whole(a, "samples", d.samples)?,
    };
    if o.ao_in_color && !(o.color && o.ao) {
        return Err("--ao-in-color needs both color and ao in --maps".into());
    }
    let out = a.one("out").map(PathBuf::from).unwrap_or_else(|| default_out(path));
    let hidden = a.has("remove-hidden").then(Default::default);
    let r = geomeshy_workflow::bake::bake_model(path, &out, &o, maps.contains(&"light"), hidden.as_ref())?;
    print_json(&r);
    Ok(if r["uv"]["ok"] == json!(true) { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

/// Every value set `vary` should try. `a,b,c` lists are combined with each other; as soon as
/// one entry is a `lo..hi` range, `count` evenly spread samples are taken instead.
fn variants(sets: &[String], count: Option<usize>) -> Result<Vec<Vec<(String, f64)>>, String> {
    enum Values {
        List(Vec<f64>),
        Range(f64, f64),
    }
    let bad = |s: &str| format!("--set {s}: expected NAME=A,B,C or NAME=LOW..HIGH");
    let num = |s: &str| s.trim().parse::<f64>().ok().filter(|x| x.is_finite());
    let mut all = Vec::new();
    for s in sets {
        let (name, v) = s.split_once('=').ok_or_else(|| bad(s))?;
        let v = match v.split_once("..") {
            Some((a, b)) => Values::Range(num(a).ok_or_else(|| bad(s))?, num(b).ok_or_else(|| bad(s))?),
            None => Values::List(v.split(',').map(num).collect::<Option<_>>().ok_or_else(|| bad(s))?),
        };
        all.push((name.trim().to_string(), v));
    }
    if all.is_empty() {
        return Err("vary: give at least one --set NAME=A,B,C or NAME=LOW..HIGH".into());
    }
    let sampled = count.is_some() || all.iter().any(|v| matches!(v.1, Values::Range(..)));
    let mut out = vec![Vec::new()];
    if sampled {
        let spread = geomeshy_project::spread(all.len());
        out = (0..count.unwrap_or(12))
            .map(|i| {
                let at = |k: usize| spread(i, k);
                all.iter()
                    .enumerate()
                    .map(|(k, (n, v))| {
                        let x = match v {
                            Values::Range(a, b) => a + (b - a) * at(k),
                            Values::List(l) => l[(at(k) * l.len() as f64) as usize],
                        };
                        (n.clone(), (x * 1e5).round() / 1e5)
                    })
                    .collect()
            })
            .collect();
    } else {
        for (n, v) in &all {
            let Values::List(l) = v else { continue };
            out = out.iter().flat_map(|o| l.iter().map(|x| [o.clone(), vec![(n.clone(), *x)]].concat())).collect();
            if out.len() > MAX_VARIANTS {
                break;
            }
        }
    }
    if out.is_empty() || out.len() > MAX_VARIANTS {
        return Err(format!("vary: 1 to {MAX_VARIANTS} variants at a time"));
    }
    Ok(out)
}
const MAX_VARIANTS: usize = 48;

/// Build and photograph many versions of a model at once, on one numbered sheet.
fn cmd_vary(a: &Args) -> Result<ExitCode, String> {
    a.check(&[&PHOTO_FLAGS[..], &["set", "count"]].concat())?;
    let path = Path::new(a.pos.first().ok_or("vary: give a model file")?);
    let out = a.one("out").ok_or("vary: give -o <file.png>")?;
    let count = a.one("count").map(|c| c.parse().map_err(|_| "--count: expected a whole number")).transpose()?;
    let sets = variants(&a.many("set"), count)?;
    let base = photo_options(a, PhotoOptions { size: (360, 360), samples: 12, ..Default::default() })?;
    let one = |values: &[(String, f64)]| {
        let m = geomeshy_lang::load_variant(path, Some(geomeshy_workflow::BUILD_LIMIT), values)?;
        let mut o = base.clone();
        photo(&mut photo_setup(a, &m, &mut o)?, &o)
    };
    // Scripts are single-threaded, shading is not: half the cores keeps both busy.
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2)).min(sets.len());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![None; sets.len()]);
    std::thread::scope(|sc| -> Result<(), String> {
        for _ in 0..workers {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(sc, || loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(v) = sets.get(i) else { break };
                    let r = one(v);
                    if let Ok(mut d) = done.lock() {
                        d[i] = Some(r);
                    }
                })
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })?;
    let shots = done.into_inner().map_err(|e| e.to_string())?;
    let (w, h) = base.size;
    let cols = (1..=sets.len()).find(|c| c * c * w >= sets.len() * h).unwrap_or(1).min(sets.len());
    let bar = 22;
    let mut sheet = geomeshy_render::Image::new(cols * w, sets.len().div_ceil(cols) * (h + bar), [0.10, 0.11, 0.14]);
    let mut failed = 0;
    for (i, (values, shot)) in sets.iter().zip(shots).enumerate() {
        let (x, y) = ((i % cols * w) as i64, (i / cols * (h + bar)) as i64);
        let text: Vec<_> = values.iter().map(|(n, v)| format!("{n} {v}")).collect();
        let text = format!("{}  {}", i + 1, text.join("  "));
        match shot.unwrap_or_else(|| Err("not built".into())) {
            Ok(img) => {
                sheet.paste(&img, x, y + bar as i64);
                println!("{text}");
            }
            Err(e) => {
                failed += 1;
                println!("{text}  FAILED: {e}");
            }
        }
        sheet.text(x as f64 + 6.0, y as f64 + 6.0, &text, [0.95, 0.95, 0.97], 11.0, "la");
    }
    if failed == sets.len() {
        return Err("vary: no variant could be built".into());
    }
    sheet.save(Path::new(out)).map_err(|e| format!("{out}: {e}"))?;
    println!("{out}");
    Ok(if failed > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}

fn cmd_api(a: &Args) -> Result<ExitCode, String> {
    a.check(&[])?;
    print!("{}", geomeshy_lang::help::reference(&a.pos.join(" ")));
    Ok(ExitCode::SUCCESS)
}

fn cmd_showcase(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "pixel-scale"])?;
    let [actor, scene] = a.pos.as_slice() else {
        return Err("showcase: give an actor and a scene model".into());
    };
    let actor = load(actor)?;
    let scene = load(scene)?;
    let scale = a.one("pixel-scale").unwrap_or("3").parse::<usize>()
        .map_err(|_| "--pixel-scale: expected integer 1..8")?;
    let out = a.one("out").ok_or("showcase: give -o <file.png>")?;
    pixel::showcase(&actor.mesh,&scene.mesh,scale)?
        .save(Path::new(out)).map_err(|e| e.to_string())?;
    println!("{out}");
    Ok(ExitCode::SUCCESS)
}

fn cmd_beauty(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "yaw", "pitch", "size", "fov", "dist", "device"])?;
    let src = a.pos.first().ok_or("beauty: give a model file")?;
    let mut s = beauty::Shot::default();
    let glb = if Path::new(src).extension().is_some_and(|e| e.eq_ignore_ascii_case("glb")) {
        s.extra.insert("materials".into(), json!(true));
        std::fs::read(src).map_err(|e| format!("{src}: {e}"))?
    } else {
        let m = load(src)?;
        s.scene = m.meta.scene.clone();
        geomeshy_export::to_glb(&m.mesh)
    };
    s.gpu = match a.one("device") {
        None | Some("cpu") => false,
        Some("gpu") => true,
        Some(d) => return Err(format!("--device: cpu or gpu, not {d}")),
    };
    if let Some(size) = s.scene.as_ref().and_then(|v| v["size"].as_array()) {
        match size.iter().map(|v| v.as_u64()).collect::<Vec<_>>().as_slice() {
            [Some(w), Some(h)] if *w > 0 && *h > 0 => s.size = (*w as usize, *h as usize),
            _ => return Err("SCENE.size must be [width, height]".into()),
        }
    }
    let f = |k: &str| {
        a.one(k)
            .map(|v| v.parse::<f64>().map_err(|_| format!("--{k}: number")))
    };
    if let Some(v) = f("yaw") {
        s.yaw = v?;
    }
    if let Some(v) = f("pitch") {
        s.pitch = v?;
    }
    if let Some(v) = a.one("size") {
        s.size = size(v)?;
    }
    for k in ["fov", "dist"] {
        if let Some(v) = f(k) {
            s.extra.insert(k.into(), json!(v?));
        }
    }
    let out = beauty::shot(
        &glb,
        Path::new(a.one("out").ok_or("beauty: give -o <file.png>")?),
        &s,
    )?;
    println!("{}", out.display());
    Ok(ExitCode::SUCCESS)
}

fn cmd_run(a: &Args) -> Result<ExitCode, String> {
    a.check(&["change", "remove"])?;
    let (dir, cmd) = match a.pos.as_slice() {
        [d, c, ..] => (d, c.as_str()),
        _ => {
            return Err(
                "run: geomeshy run <dir> <init|candidate|accept|reject|status|finish|studio>"
                    .into(),
            )
        }
    };
    let run = Run::new(Path::new(dir));
    let arg = |what: &str| {
        a.pos
            .get(2)
            .cloned()
            .ok_or(format!("run {cmd}: give {what}"))
    };
    let result = match cmd {
        "init" => run.init(&read_json(Path::new(&arg("a plan file")?))?)?,
        "candidate" => {
            let changes = a.has("change").then(|| a.many("change"));
            run.candidate(Path::new(&arg("a model file")?), changes, a.many("remove"))?
        }
        "accept" | "reject" => run.decide(cmd == "accept", &arg("evidence")?)?,
        "status" => run.status()?,
        "finish" => run.finish()?,
        "studio" => json!({"studio": studio::generate(&run)?.display().to_string()}),
        _ => return Err(format!("run: unknown command {cmd}")),
    };
    print_json(&result);
    Ok(if cmd == "candidate" && result["ok"] != json!(true) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn cmd_compare(a: &Args) -> Result<ExitCode, String> {
    a.check(&["allow-change", "allow-removal", "min-triangle-ratio", "out"])?;
    let [before, after] = a.pos.as_slice() else {
        return Err("compare: give <before.json> <after.json>".into());
    };
    let q = |p: &str| -> Result<Value, String> { Ok(read_json(Path::new(p))?["quality"].clone()) };
    let scope = quality::Scope {
        allow_changes: a.has("allow-change").then(|| a.many("allow-change")),
        allow_removals: a.many("allow-removal"),
        min_triangle_ratio: a
            .one("min-triangle-ratio")
            .map(|v| v.parse().map_err(|_| "--min-triangle-ratio: number"))
            .transpose()?
            .unwrap_or(0.6),
    };
    let r = quality::compare_reports(&q(before)?, &q(after)?, &scope)?;
    if let Some(out) = a.one("out") {
        std::fs::write(
            out,
            serde_json::to_string_pretty(&r).unwrap_or_default() + "\n",
        )
        .map_err(|e| e.to_string())?;
    }
    print_json(&r);
    Ok(if r["ok"] == json!(true) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn cmd_likeness(a: &Args) -> Result<ExitCode, String> {
    a.check(&["out", "view"])?;
    let file = a.pos.first().ok_or("likeness: give a model file")?;
    let out = Path::new(a.one("out").ok_or("likeness: give -o <folder>")?);
    print_json(&geomeshy_workflow::likeness(Path::new(file), None, out, a.one("view"))?);
    Ok(ExitCode::SUCCESS)
}

fn cmd_critic(a: &Args) -> Result<ExitCode, String> {
    a.check(&["view", "landmarks"])?;
    let [reference, candidate] = a.pos.as_slice() else {
        return Err("critic: give <reference.png> <candidate.png>".into());
    };
    let lm = a
        .one("landmarks")
        .map(|p| read_json(Path::new(p)))
        .transpose()?
        .unwrap_or(json!({}));
    let r = critic::diagnose(
        Path::new(reference),
        Path::new(candidate),
        lm.get("reference"),
        lm.get("candidate"),
        a.one("view").unwrap_or("front"),
        &critic::Thresholds::default(),
    )?;
    print_json(&r);
    Ok(ExitCode::SUCCESS)
}

fn cmd_check(a: &Args) -> Result<ExitCode, String> {
    a.check(&[])?;
    let [file] = a.pos.as_slice() else { return Err("check: give one .glb file".into()) };
    let r = deliver::check_file(Path::new(file))?;
    print_json(&r);
    Ok(if r["ok"] == json!(true) { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn cmd_guide(a: &Args) -> Result<ExitCode, String> {
    a.check(&[])?;
    print!("{}", geomeshy_lang::guides::guide(&a.pos.join(" "))?);
    Ok(ExitCode::SUCCESS)
}

fn cmd_tools(a: &Args) -> Result<ExitCode, String> {
    a.check(&["query"])?;
    if !a.pos.is_empty() { return Err("tools: use --query TEXT".into()); }
    print_json(&geomeshy_lang::discovery::discover(a.one("query").unwrap_or("")));
    Ok(ExitCode::SUCCESS)
}

/// Names of the native materials, and a picture of the first ones with `--out`.
fn cmd_materials(a: &Args) -> Result<ExitCode, String> {
    a.check(&["query", "category", "finish", "out"])?;
    let found = geomeshy_materials::search(a.one("query").unwrap_or(""), a.one("category"), a.one("finish"));
    if found.is_empty() {
        return Err(format!("no material found; categories: {}; finishes: plain, {}", geomeshy_materials::categories().join(", "), geomeshy_materials::finishes().join(", ")));
    }
    for m in &found {
        println!("{:<36} {:<18} {} m", m.id, m.category, m.meters);
    }
    if let Some(out) = a.one("out") {
        let first = &found[..found.len().min(64)];
        std::fs::write(out, geomeshy_materials::sheet(first, 8, 160)).map_err(|e| format!("{out}: {e}"))?;
        println!("{out}: the first {} in this order, 8 in each row", first.len());
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_mcp(a: &Args) -> Result<ExitCode, String> {
    a.check(&["workspace", "allow-build"])?;
    let ws = a.one("workspace").ok_or("mcp: give --workspace <dir>")?;
    let srv = geomeshy_mcp::Server::new(Path::new(ws), a.has("allow-build"))?;
    srv.serve(std::io::stdin().lock(), std::io::stdout().lock())
        .map_err(|e| e.to_string())?;
    Ok(ExitCode::SUCCESS)
}

fn cmd_project(a: &Args) -> Result<ExitCode, String> {
    use geomeshy_project::{Actor, Operation, Store};
    a.check(&["name", "project", "operation", "version", "values", "textures", "body", "out", "profile", "to", "overwrite", "force"])?;
    let dir = || Path::new(a.pos.get(1).map_or(".", String::as_str));
    match a.pos.first().map(String::as_str) {
        Some("init") => print_json(&Store::init(dir(), a.one("name"))?.state()?),
        Some("status") => print_json(&Store::open(dir()).map_err(|e| format!("not a project ({e}); run geomeshy project init"))?.state()?),
        // Started by the Studio, one process for each build.
        Some("worker") => {
            let [_, model] = a.pos.as_slice() else { return Err("project worker: give one model".into()) };
            let store = Store::open(Path::new(a.one("project").ok_or("give --project")?))?;
            let id = a.one("operation").ok_or("give --operation")?;
            let op = Operation::adopt(&store, &Actor::new("GeoMeshy Studio", "studio"), id)?;
            let out = store.scratch(id)?;
            let r = if matches!(op.record()["type"].as_str(), Some("variant" | "adjust")) {
                tracked::variant(op, &out)
            } else {
                tracked::build(Some(op), Path::new(model), &out).map(drop)
            };
            let _ = std::fs::remove_dir_all(&out);
            r?;
        }
        // Also started by the Studio: geometry of a version with other values. The folder is
        // private to the caller, who removes it.
        Some("try") => {
            let store = Store::open(Path::new(a.one("project").ok_or("give --project")?))?;
            let (version, out) = (a.one("version").ok_or("give --version")?, Path::new(a.one("out").ok_or("give --out")?));
            let write = |name: &str, bytes: &[u8]| std::fs::write(out.join(name), bytes).map_err(|e| format!("{name}: {e}"));
            match a.one("values") {
                Some(v) => {
                    let values: Value = serde_json::from_str(v).map_err(|e| format!("--values: {e}"))?;
                    let textures = a.one("textures").map(serde_json::from_str::<Value>).transpose().map_err(|e| format!("--textures: {e}"))?;
                    let (glb, info) = match a.has("body") {
                        true => tracked::body(&store, version, &values, &out.join("source"))?,
                        false => tracked::trial(&store, version, &values, textures.as_ref(), &out.join("source"))?,
                    };
                    write("model.glb", &glb)?;
                    write("info.json", info.to_string().as_bytes())?;
                }
                None => tracked::influence(&store, version, &out.join("source"), std::time::Duration::from_secs(20), |v| write("info.json", v.to_string().as_bytes()))?,
            }
        }
        // Report and export of a stored version. The answer goes to the folder of the caller.
        Some(kind @ ("quality" | "export")) => {
            let store = Store::open(Path::new(a.one("project").ok_or("give --project")?))?;
            let (version, out) = (a.one("version").ok_or("give --version")?, Path::new(a.one("out").ok_or("give --out")?));
            let r = if kind == "quality" {
                deliver::quality(&store, version)?
            } else {
                let e = deliver::Export { version, profile: a.one("profile").ok_or("give --profile")?, folder: a.one("to"), overwrite: a.has("overwrite"), force: a.has("force") };
                deliver::export(&store, &Actor::new("GeoMeshy Studio", "studio"), &e, &out.join("source"))?
            };
            std::fs::write(out.join("info.json"), r.to_string()).map_err(|e| e.to_string())?;
        }
        _ => return Err("project: geomeshy project <init|status> [dir]".into()),
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_studio(a: &Args) -> Result<ExitCode, String> {
    a.check(&["port", "no-open"])?;
    let port = u16::try_from(whole(a, "port", 0)?).map_err(|_| "--port: 0 to 65535")?;
    let dir = a.pos.first().map(|d| std::fs::canonicalize(d).map_err(|e| format!("{d}: {e}"))).transpose()?;
    let engine = std::env::current_exe().ok().or_else(geomeshy_service::find_engine);
    let service = std::sync::Arc::new(geomeshy_service::Service::new(engine, None));
    let server = geomeshy_service::http::Loopback::bind(port)?;
    let url = server.url(dir.map(|d| d.display().to_string()).as_deref());
    // The address carries the access token: do not share it.
    println!("GeoMeshy Studio: {url}\nStop with Ctrl+C.");
    if !a.has("no-open") {
        let (cmd, args): (&str, &[&str]) = if cfg!(windows) {
            ("rundll32", &["url.dll,FileProtocolHandler"])
        } else if cfg!(target_os = "macos") {
            ("open", &[])
        } else {
            ("xdg-open", &[])
        };
        let _ = std::process::Command::new(cmd).args(args).arg(&url).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    }
    server.serve(service);
    Ok(ExitCode::SUCCESS)
}

/// `front,35,-20,back` -> `front`, `35,-20`, `back`.
fn split_views(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut yaw: Option<&str> = None;
    for part in text.split(',').map(str::trim) {
        match yaw.take() {
            Some(y) if part.parse::<f64>().is_ok() => out.push(format!("{y},{part}")),
            Some(y) => out.extend([y.to_string(), part.to_string()]),
            None if part.parse::<f64>().is_ok() => yaw = Some(part),
            None => out.push(part.to_string()),
        }
    }
    out.extend(yaw.map(String::from));
    out
}

fn main() -> ExitCode {
    // Scripts may recurse; the default 1 MB stack on Windows ends before the script limit.
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(run)
        .ok()
        .and_then(|t| t.join().ok())
        .unwrap_or(ExitCode::FAILURE)
}

fn run() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = raw.first().cloned() else {
        eprint!("{HELP}");
        return ExitCode::from(2);
    };
    let rest = &raw[1..];
    let result = match cmd.as_str() {
        "--help" | "-h" | "help" => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        "--version" | "-V" => {
            println!("geomeshy {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        _ if rest.iter().any(|a| a == "--help" || a == "-h") => {
            print!("{HELP}");
            Ok(ExitCode::SUCCESS)
        }
        _ => {
            let switches: &[&str] = match cmd.as_str() {
                "mcp" => &["allow-build"],
                "skin" => &["smooth"],
                "studio" => &["no-open"],
                "project" => &["overwrite", "force", "body"],
                "photo" | "turntable" | "vary" => &["no-floor"],
                "film" => &["fast"],
                "bake" => &["remove-hidden", "ao-in-color"],
                _ => &[],
            };
            Args::parse(rest, switches).and_then(|a| match cmd.as_str() {
                "build" => cmd_build(&a),
                "eval" => cmd_eval(&a),
                "skin" => cmd_skin(&a),
                "render" => cmd_render(&a),
                "stage" => cmd_stage(&a),
                "film" => cmd_film(&a),
                "beauty" => cmd_beauty(&a),
                "showcase" => cmd_showcase(&a),
                "run" => cmd_run(&a),
                "compare" => cmd_compare(&a),
                "critic" => cmd_critic(&a),
                "likeness" => cmd_likeness(&a),
                "look" => cmd_look(&a),
                "photo" => cmd_photo(&a, false),
                "turntable" => cmd_photo(&a, true),
                "vary" => cmd_vary(&a),
                "uv" => cmd_uv(&a),
                "bake" => cmd_bake(&a),
                "api" => cmd_api(&a),
                "tools" => cmd_tools(&a),
                "guide" => cmd_guide(&a),
                "materials" => cmd_materials(&a),
                "check" => cmd_check(&a),
                "mcp" => cmd_mcp(&a),
                "project" => cmd_project(&a),
                "studio" => cmd_studio(&a),
                _ => Err(format!("unknown command {cmd}; see geomeshy --help")),
            })
        }
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn variants_combine_lists_and_sample_ranges() {
        let set = |s: &[&str], n| super::variants(&s.iter().map(|s| s.to_string()).collect::<Vec<_>>(), n);
        let v = set(&["a=1,2,3", "b=-0.5,4"], None).unwrap();
        assert_eq!(v.len(), 6);
        assert_eq!(v[1], [("a".to_string(), 1.0), ("b".to_string(), 4.0)]);
        let v = set(&["a=-1..1", "b=5,6"], Some(20)).unwrap();
        assert_eq!(v.len(), 20);
        assert!(v.iter().all(|v| v[0].1.abs() <= 1.0 && [5.0, 6.0].contains(&v[1].1)));
        assert!(v.iter().filter(|v| v[0].1 < 0.0).count().abs_diff(10) <= 1);
        assert!(set(&["a=x"], None).is_err() && set(&[], None).is_err() && set(&["a=0..1"], Some(500)).is_err());
    }

    #[test]
    fn views_keep_angle_pairs() {
        assert_eq!(super::split_views("front, 35,-20,back"), ["front", "35,-20", "back"]);
        assert_eq!(super::split_views("side"), ["side"]);
    }
}
