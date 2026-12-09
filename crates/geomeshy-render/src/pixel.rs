//! Pixel-art rendering is a presentation pass over the existing 3D rasterizer.
use crate::{render, Image, RenderOptions, Style};
use geomeshy_core::Vec3;
use geomeshy_mesh::Mesh;

/// Orthographic dimetric camera and a muted, violet-shadow toon palette.
/// Explicit CLI options may override these defaults.
pub fn dark_fantasy_options() -> RenderOptions {
    RenderOptions {
        view: (45.0, -35.2643897),
        size: (960, 816),
        bg: Some([0.075, 0.059, 0.106]),
        sun: Some(Vec3::new(-0.65, 0.85, 0.4)),
        style: Style::Toon,
        ss: 1,
        ink: 0.45,
        line: 0.7,
        ..Default::default()
    }
}

/// Render at the native pixel grid, then replicate each pixel exactly.
/// A scale of 1 uses the same path without supersampling.
pub fn render_pixel(mesh: &Mesh, options: &RenderOptions, scale: usize) -> Result<Image, String> {
    let (w, h) = options.size;
    if !(1..=8).contains(&scale) || w == 0 || h == 0
        || w % scale != 0 || h % scale != 0
        || w / scale < 16 || h / scale < 16
        || w.checked_mul(h).map_or(true, |n| n > 16_777_216)
    {
        return Err("pixel rendering requires scale 1..8, divisible dimensions, native size >=16 and at most 16M output pixels".into());
    }
    let mut native = options.clone();
    native.size = (w / scale, h / scale);
    native.ss = 1;
    let small = render(mesh, &native);
    Ok(upscale(&small, scale))
}

fn upscale(small: &Image, scale: usize) -> Image {
    let mut out = Image::new(small.w * scale, small.h * scale, [0.0; 3]);
    for y in 0..out.h {
        for x in 0..out.w {
            out.set(x, y, small.get(x / scale, y / scale));
        }
    }
    out
}

/// Create one horizontal contact sheet: four comparable views of the actor
/// and a larger orthographic game view of the supplied scene.
/// Native rendering is repeated for each view; the strip does not resample it.
pub fn showcase(actor: &Mesh, scene: &Mesh, scale: usize) -> Result<Image, String> {
    if actor.f.is_empty() || scene.f.is_empty() {
        return Err("showcase requires non-empty actor and scene meshes".into());
    }
    // Dimensions are multiples of every allowed integer scale 1..=8 only
    // after rounding up. Keep the common panel aspect ratio approximately 2:3.
    if !(1..=8).contains(&scale) {
        return Err("showcase pixel scale must be 1..8".into());
    }
    let round = |n: usize| n.div_ceil(scale) * scale;
    let w = round(216);
    let h = round(324);
    let game_w = 2 * w;
    let gap = 6;
    let header = 32;
    let footer = 28;
    let mut out = Image::new(4*w + game_w + 6*gap, h+header+footer, [0.065,0.052,0.092]);
    let (lo, hi) = actor.bounds();
    let center = (lo + hi) * 0.5;
    let d = hi-lo;
    let diagonal = (d.x*d.x + d.y*d.y + d.z*d.z).sqrt();
    // A bounding sphere fits every camera, including horizontal 3/4 yaw,
    // in the narrower portrait panels. All four use the same metric scale.
    let half = (diagonal * 0.5 * (h as f64 / w as f64).max(1.0) * 1.08).max(1e-6);
    let views = [("FRONT",(0.0,0.0)),("SIDE",(90.0,0.0)),
        ("BACK",(180.0,0.0)),("THREE QUARTER",(35.0,-15.0))];
    let label = [0.87,0.80,0.75];
    for (i,(name, view)) in views.into_iter().enumerate() {
        let mut opts = dark_fantasy_options();
        opts.size = (w,h);
        opts.frame = Some((center,half));
        opts.view = view;
        let image = render_pixel(actor,&opts,scale)?;
        let x = gap+i*(w+gap);
        out.paste(&image,x as i64,header as i64);
        out.text((x+w/2) as f64,9.0,name,label,14.0,"ma");
    }
    let mut opts = dark_fantasy_options();
    opts.size = (game_w,h);
    let image = render_pixel(scene,&opts,scale)?;
    let x = gap+4*(w+gap);
    out.paste(&image,x as i64,header as i64);
    out.text((x+game_w/2) as f64,9.0,"GAME",label,14.0,"ma");
    out.text((out.w/2) as f64,(header+h+7) as f64,
        "GEOMESHY / NATIVE ORTHOGRAPHIC PIXEL RENDER",label,13.0,"ma");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_pixel_replication() {
        let mut source = Image::new(2, 2, [0.0; 3]);
        source.set(1, 0, [1.0, 0.5, 0.0]);
        source.set(0, 1, [0.0, 1.0, 0.2]);
        let out = upscale(&source, 3);
        assert_eq!((out.w, out.h), (6, 6));
        for y in 0..6 {
            for x in 0..6 {
                assert_eq!(out.get(x, y), source.get(x / 3, y / 3));
            }
        }
        assert_eq!(upscale(&source, 1), source);
    }

    #[test]
    fn showcase_has_five_panels_and_is_deterministic() {
        let actor = geomeshy_mesh::prims::box_(0.5,1.8,0.4,[0.7,0.5,0.3]);
        let scene = geomeshy_mesh::prims::box_(4.0,0.5,4.0,[0.5,0.2,0.1]);
        let a = showcase(&actor,&scene,3).unwrap();
        assert_eq!((a.w,a.h),(1332,384));
        let b = showcase(&actor,&scene,3).unwrap();
        assert_eq!(a,b);
        assert!(showcase(&actor,&scene,0).is_err());
        for x in [6,228,450,672,894] {
            assert_ne!(a.get(x+108,194),[0.075,0.059,0.106]);
        }
    }

    #[test]
    fn preset_is_low_resolution_friendly() {
        let o = dark_fantasy_options();
        assert_eq!(o.size.0 % 3, 0);
        assert_eq!(o.size.1 % 3, 0);
        assert_eq!(o.ss, 1);
        assert_eq!(o.style, Style::Toon);
    }
}
