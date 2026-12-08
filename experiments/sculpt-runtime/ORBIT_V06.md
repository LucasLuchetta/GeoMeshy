# V0.6 — shared orbital profile and eye style

Optional corner_power controls the asymmetric aperture profile and matching
eyeliner pigment. Older recipes retain the original aperture behavior.
The illustrative eye preset modifies iris/pupil proportions and painted highlights.

Run:
```sh
python -m unittest discover -s tests -v
python -m sculpt_runtime recipes/head_v11.json --out outputs/head_v11
python -m sculpt_runtime recipes/head_v12.json --out outputs/head_v12
```

Local portable Python runtime: 24/24 tests passed. V11: 58,176 triangles;
V12: 58,392. Each of the three input components has zero open/nonmanifold
edges and zero degenerate triangles. UV/base-color GLB reload passed.
The audit does not test inter-part collisions or animation topology.
V12 reduces aperture height and eye protrusion; it is not artist-approved.
Hair, expression, external-engine validation and native Rust port remain open.
The checked-in branch has not been tested by CI. Keep V10 as a baseline.
