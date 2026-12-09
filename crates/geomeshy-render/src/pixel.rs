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
    fn preset_is_low_resolution_friendly() {
        let o = dark_fantasy_options();
        assert_eq!(o.size.0 % 3, 0);
        assert_eq!(o.size.1 % 3, 0);
        assert_eq!(o.ss, 1);
        assert_eq!(o.style, Style::Toon);
    }
}
