# Python → Rust/Rhai baseline

Measurements captured on Windows from the same checkout. Build time includes
model evaluation, validation, PNG render, and GLB/OBJ/STL/HTML export. Rust was
run from an already-built `opt-level=2` development binary. Each row is one
sample, so treat the times as an initial baseline rather than a statistical
benchmark.

| Example | Python bytes | Rhai bytes | Source-size change | Python s | Rust s | Speed-up | Python tris | Rust tris |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Robot arm | 1,182 | 1,091 | −7.7% | 1.00 | 0.27 | 3.70× | 36 | 36 |
| Crab, iteration 04 | 2,970 | 3,112 | +4.8% | 2.11 | 1.48 | 1.43× | 3,396 | 3,396 |
| Guardian | 6,704 | 7,670 | +14.4% | 6.70 | 0.56 | 11.96× | 33,352 | 33,352 |
| Paladin equipment | 3,896 | 3,028 | −22.3% | 30.32 | 4.14 | 7.32× | 226,948 | 201,572 |
| Island | 4,822 | 4,292 | −11.0% | 151.68 | 10.74 | 14.12× | 922,368 | 920,928 |
| Diorama | 15,863 | 7,297 | −54.0% | 9.94 | 1.01 | 9.84× | 44,334 | 73,868 |
| **Total source** | **35,437** | **26,490** | **−25.3%** |  |  |  |  |  |

### Declarative language against Rhai

The first `.geo` static-assembly sample describes the robot's same three boxes,
colors, placement and checked 1.0 m height as the Rhai build function. Both
produce 36 triangles, three closed components, identical component fingerprints
and the same 0.6 × 1.0 × 0.5 m bounds. The entire `.geo` file is 164 UTF-8 bytes,
85.0% fewer than the full Rhai file's 1,091 bytes. This is not feature parity:
the Rhai file also carries PBR factors, a rigid rig, animation and LOD data that
`.geo` does not represent yet.

Seven warm end-to-end CLI builds on the same Windows host measured a median of
250.5 ms for `.geo` and 252.9 ms for Rhai (1.01× at this model size). Preview
and export dominate this tiny build; the parser difference is below the noise
of the complete CLI path. These byte and wall-clock measurements do not equal
LLM token counts or prove savings for generated prompts.

The original source column measures UTF-8 bytes, **not model tokens**. A
separate `js-tiktoken` run now records exact `cl100k_base` and `o200k_base`
source counts for the detailed robot and Forma counterpart in
[`token-count.md`](token-count.md). These counts exclude prompts, retries and
actual generation API usage; the project has no generation traces yet.

### Geometry coverage added to `.geo`

To raise the static language's visual ceiling beyond the original three-box
robot, `.geo` now supports rounded boxes, native capsules and tori, per-part
`metal`, `smooth` and `glow` modifiers, and X-axis mirroring. `robot_detail.geo`
uses a beveled foot, rounded links, metal joint rings and mirrored gripper fingers.
The capsule generator was fixed to use single pole vertices. The original
SDF-rounded foot produced 31,512 triangles. It is now a direct parametric bevel
mesh with three segments along each corner arc. The model drops to 4,728
triangles, an 85.0% reduction, while retaining a closed surface and the same
840×840 preview silhouette. The equivalent Rhai script calls the same
primitive, so both formats produce identical components and PNGs.

An equivalent Rhai file was built from the same source geometry. The CLI
component comparison reports all 11 named components unchanged, with matching
fingerprints and mesh-quality facts.

| Format | Source bytes | Triangles | Rust release load samples (ms) | Median |
| --- | ---: | ---: | --- | ---: |
| `.geo` | 752 | 4,728 | 0.740, 0.767, 0.768, 0.776, 0.782, 0.815, 0.893, 0.920, 1.001 | 0.782 |
| Rhai | 1,451 | 4,728 | 1.824, 1.885, 1.892, 1.989, 1.990, 2.012, 2.145, 2.290, 2.557 | 1.990 |
| Forma-Pipe | 1,689 | 4,660 | 11.551, 11.674, 12.340, 12.718, 13.002, 13.308, 13.541, 13.943, 15.616 | 13.002* |

`*` Cached-WASM `evalPipe` median from a separate 3-warmup/9-sample run. The
three results have the same declared dimensions and 11 parts; GeoMeshy has 68
more triangles than Forma (1.5%). Loading `.geo` is 2.54× faster than the
equivalent Rhai file in this release benchmark. Rhai creates an engine per call
while Forma uses a cached WASM engine, so cross-engine times are indicative,
not perfectly like-for-like.

For this pair, `.geo` uses 48.2% fewer bytes than Rhai and 55.5% fewer bytes
than the Forma fixture. The in-process timings measure model evaluation and
mesh generation only; they exclude PNG rendering, validation
reports and file export. The older end-to-end CLI results above measured a
different, higher-resolution build and should not be mixed with the table.
Forma's strict one-shot CLI run includes render and GLB/SVG export, so its wall
time also must not be compared directly with the in-process measurements.

The hand-authored Forma comparison fixture now builds locally with version
0.4.5. Both renders use the same dimensions, 11 named parts and 840-pixel
diagonal views with similar framing; they retain their native materials and
renderer styling, so this is a matched-task styling review rather than a neutral
renderer test or an LLM-generation trial. GeoMeshy's image has a
stronger toon identity and clearer color accents; Forma's is a restrained CAD
studio preview. This single task does not establish universal visual
superiority. Forma's repository describes bevel, shell, loft, sweep and pattern
operators and reports a larger token/pass-rate study; those published results
are Forma's own and have not been reproduced here. See the
[Forma repository](https://github.com/wrong-nebula/forma).

### Visual quality gate

The current Rust gallery has been reviewed for framing and readable silhouettes,
and a diagonal-view clipping issue was fixed across contact sheets. The robot
task has also been reviewed against Forma 0.4.5 at the same dimensions and part
count with similarly framed diagonal views. Future superiority claims still need a wider task set and a
neutral renderer or blind rubric covering silhouette, proportions, detail,
materials, attachments and clipping.

Geometry counts match exactly for the crab and guardian. Equipment has fewer
triangles in Rhai while retaining its checked bounds; its detailed surface
curvature still needs a dedicated visual comparison. The diorama intentionally
adds a waterfall and uses a different tree mix, so its triangle count is not a
parity measure. The island port trims the Python sea disc from an 8× radius to a
1.3× framing shelf: both previews showed the Python-sized ocean reducing the
island to a dot, and the Rust version now frames the island at a useful scale.

The temporary `out/python-bench/`, `out/rust-bench/`, and `out/biomes-final/`
folders were removed after capturing the measurements to recover disk space.
Current Rhai previews are under `out/migration-validation/`; the Rust gallery
is committed under `docs/img/`. The Python build artifacts are no longer
available in this checkout, so a fresh side-by-side render requires restoring
the pre-migration sources from Git history.
