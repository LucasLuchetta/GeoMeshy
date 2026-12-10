# V0.5 — shared facial-hair field

Two checkpoints extend the V08 facial recipe without modifying the Rust engine.
`facial_hair.py` evaluates beard, moustache and grouped-lock masks in head-local
coordinates. The sculpt subtracts a positive growth field from its implicit
surface, while the painter evaluates the same masks at baked UV positions.
Parameters: `center`, `scale`, `fullness`, `softness`, and geometric `strength`.
The operation is head-specific rather than a general-purpose grooming system.
The default behavior of older recipes is unchanged.

```sh
python -m unittest discover -s tests -v
python -m sculpt_runtime recipes/head_v09.json --out outputs/head_v09
python -m sculpt_runtime recipes/head_v10.json --out outputs/head_v10
```

Local Python tests: 19/19 passed. V09: 59,964 triangles; V10: 58,660.
For both, the three input mesh components have zero open/nonmanifold edges
and zero degenerate triangles; GLB reload retained UV/base-color textures.
These audits precede UV seam splitting and do not test intersections between
parts. PNGs are CPU previews of actual geometry and texture, not image-generated
art. V10 reduces growth strength and lock amplitude and softens the beard edge.
The reference is not visually matched; eyes, lips, eyelid integration and
facial appeal remain unapproved. Native Rust, CI, rigging and game-engine
validation are pending. Preserve V08/V09 for comparison; do not merge as a
production-ready asset.
