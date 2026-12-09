# Reference-derived anatomy, first experiment

Source: [Quaternius Universal Base Characters](https://quaternius.com/packs/universalbasecharacters.html), Superhero Male, CC0-1.0; [mirror provenance](https://github.com/programasweights/avatar/blob/main/ASSETS.md). Exact mirror GLB Git blob: b3fd79533fdb9fcedd077744f7e120920eb6cc97. The original model is a stylized adult male T-pose, not a chibi character. Its three mesh primitives were read directly from GLB accessors; original rest positions were quantized to 0.01 mm. The source indices are retained. No textures, weights or animation are included.

Two deliberately separate modes:

* **Template**: reusable topology + continuous proportion and pose field. This is a licensed derivative of the original mesh, not independent procedural anatomy. Stylization zero returns the quantized reference; 1 is an experimental chibi-proportioned variant. Arms are approximated by a blended coordinate transform; no skinning is exported.
* **Sections**: actual triangle-plane intersections from the reference yielded 29 measured head sections, each with 33 radial samples. The runtime constructs a new closed loft, independent of source vertex/face topology. It approximates outer surfaces; internal cavities, mouth, orbit and separate ears are not faithfully reconstructed. First rows include neck/shoulder transition. The bottom is capped.

```sh
python -m sculpt_runtime.anatomy --mode template --stylization 0 --out outputs/reference.glb
python -m sculpt_runtime.anatomy --mode template --stylization 1 --out outputs/chibi.glb
python -m sculpt_runtime.anatomy --mode sections --stylization 0 --out outputs/head_loft.glb
python -m unittest discover -s tests -v
```

The source data was inspected and the body primitive has 12,566 triangles and 7,281 indexed vertices before welding. The three parts have 14318 triangles in total. The new Python module and integration tests are not yet executed against the complete reference in this environment. Do not claim visual approval, game engine validation, rigging, collision checks or successful chibi appearance. The next independent procedural step is regional surface fitting for torso, limbs, ears, nose and orbital anatomy with symmetric surface-distance and silhouette gates. No changes to the Rust runtime.
