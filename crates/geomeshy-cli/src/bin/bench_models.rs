use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use geomeshy_lang::load_model;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if paths.is_empty() {
        eprintln!("usage: cargo run --release --bin bench_models -- <model.geo|model.rhai>...");
        std::process::exit(2);
    }

    const WARMUPS: usize = 3;
    const SAMPLES: usize = 9;
    println!("model\ttriangles\twarmups\tsamples_ms\tmedian_ms");
    for path in paths {
        for _ in 0..WARMUPS {
            let model = load_model(&path).map_err(std::io::Error::other)?;
            black_box(model.mesh.f.len());
        }
        let mut times = Vec::with_capacity(SAMPLES);
        let mut triangles = 0;
        for _ in 0..SAMPLES {
            let start = Instant::now();
            let model = load_model(&path).map_err(std::io::Error::other)?;
            triangles = black_box(model.mesh.f.len());
            times.push(start.elapsed());
        }
        times.sort_unstable();
        let median = times[times.len() / 2];
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let samples = times
            .iter()
            .map(|d| d.as_secs_f64())
            .map(|s| format!("{:.3}", s * 1000.0))
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{name}\t{triangles}\t{WARMUPS}\t{samples}\t{:.3}",
            median.as_secs_f64() * 1000.0
        );
    }
    Ok(())
}
