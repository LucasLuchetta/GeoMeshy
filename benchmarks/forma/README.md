# Forma comparison fixture

`robot_detail.forma` is a hand-authored counterpart to GeoMeshy's
`examples/robot_arm/robot_detail.geo`. It matches the overall dimensions,
silhouette, part count, palette and presentation intent. Forma uses native
bevel and PBR materials; GeoMeshy uses a parametric bevel foot and toon finishes,
so this is a controlled task comparison, not a claim of identical topology.

The Forma 0.4.5 npm package is installed locally in the ignored benchmark
workspace for this run; no Forma runtime is committed to this project. Build
and inspect the fixture from the repository root with:

```powershell
npx --yes --package forma-3d@0.4.5 forma-3d eval --strict --critique --scene `
  --size 840 --view iso --out out/forma/robot_detail.glb --render out/forma/robot_detail.png `
  benchmarks/forma/robot_detail.forma
```

The current fixture build passes strict manifold validation with 11 parts and
zero boundary/non-manifold edges on every part. The `0.02` rim bevel widths
avoid Forma's earlier clamp warning. The preview is an 840-pixel iso view so it
can be reviewed beside GeoMeshy's 840-pixel three-quarter view. The framing is
similar but not numerically registered. Both retain their native materials and
renderer styling.

Run the in-process Forma geometry benchmark with:

```powershell
node benchmarks/forma/bench_models.mjs
```

The Forma `evalPipe` benchmark uses three warmups and nine samples with cached
WASM initialization. Record the engine version and preserve the raw samples;
review silhouette, proportions, part attachment, smoothness, material
readability and topology. The file uses Forma's published Forma-Pipe primitive
and operator syntax. These paired renders share dimensions and part count but
use different renderers, so they support a qualitative styling review rather
than a renderer-neutral score.

## Crab comparison with Forma 0.4.6

`crab.forma` is a hand-authored equivalent of GeoMeshy's final crab iteration,
not an official Forma example or an automatic translation. It is intended for
visual and runtime comparison; its dimensions and topology are not identical.

Install Forma's current package version into the ignored output folder and run
the benchmark from the repository root:

```powershell
npm install --prefix out/forma-main forma-3d@0.4.6 --no-save --package-lock=false
node benchmarks/forma/bench_crab_main.mjs
```

The harness records three warmups and nine evaluation timings, then writes the
GLB and front preview under `out/crab-forma-main/`. The comparison results and
methodology are in [`../crab-comparison.md`](../crab-comparison.md).

Exact tokenizer counts are recorded in [`../token-count.md`](../token-count.md).
The source comparison is not feature parity: Forma uses PBR materials and
native bevel operators while the paired `.geo` and Rhai scripts use the
GeoMeshy toon style and three-segment parametric bevel.
