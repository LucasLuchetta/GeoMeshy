# Dark fantasy RPG asset workflow

This is a native Rust/Rhai workflow, not an image-to-3D service. The README showcase is a single five-panel image of the user-approved **external prototype**, not a screenshot of the native build. The original scene reference remains in `docs/img/ash-knight-reference.webp`. The native recipe is an artistic approximation; compare the rendered result before claiming parity.

```sh
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/dark_fantasy/ash_knight.rhai examples/dark_fantasy/volcanic_ruins.rhai examples/dark_fantasy/showcase.rhai --out out/dark-fantasy
cargo run --locked -p geomeshy-cli --bin geomeshy -- render examples/dark_fantasy/showcase.rhai -o out/dark-fantasy/pixel.png --preset dark-fantasy --pixel-scale 3
```

The render preset uses a 45° yaw and 35.264° elevation, orthographic projection, violet background, toon shading, world-space sun and native 320×272 rasterization for a 960×816 output. The scale can be 1–8; dimensions must divide exactly. No antialiasing is applied before nearest-neighbor expansion. Override camera, background, style, or sun through the existing flags. GLB/OBJ/STL geometry is unaffected.

The kit provides stone tiles, basalt clusters, broken arch voussoirs, wooden bridges, braziers and procedural emissive lava. The knight has separately named armor, helmet, cape, shield, sword and limbs with rigid pivot tracks for Idle and Walk; inspect its standalone GLB, not the static combined scene, to see animation. The cloth is a closed folded mesh. The existing GLB material factors are not equivalent to hand-painted UV textures.

## Five-view native showcase

```sh
cargo run --locked -p geomeshy-cli --bin geomeshy -- showcase examples/dark_fantasy/ash_knight.rhai examples/dark_fantasy/showcase.rhai -o out/retro-isometric-showcase.png
```

The command renders front, side, back and three-quarter actor views at one shared scale and a wider game view from the scene. All five panels are rendered using the native pixel grid. The CI workflow uploads the resulting PNG for review and eventual replacement of the external reference; it does not automatically modify the README.

## Remaining qualification

- Run Rust workspace tests and the native build/render smoke; inspect native PNG and GLB.
- Validate animation import in a game engine and compare proportions against the reference.
- Add weighted skeletal skinning, UV texture atlases, point-light/emissive bounce, collision/navigation and a playable HTML export in later iterations. The existing HTML orbit viewer is not a game.
- Add additional distinct anatomy/equipment families rather than merely recoloring this knight.

The reference thumbnail is user-supplied, derived from an earlier auxiliary generator, and deliberately labeled as a target. No native render parity or completed skinning is claimed.
