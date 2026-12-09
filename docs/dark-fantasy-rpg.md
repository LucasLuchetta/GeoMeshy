# Dark fantasy RPG asset workflow

This is a native Rust/Rhai workflow, not an image-to-3D service. The README hero image is a compressed copy of the user-approved **external prototype**, not a screenshot of the native build. The native recipe is an artistic approximation; compare the rendered result before claiming parity.

```sh
cargo run --locked -p geomeshy-cli --bin geomeshy -- build examples/dark_fantasy/ash_knight.rhai examples/dark_fantasy/volcanic_ruins.rhai examples/dark_fantasy/showcase.rhai --out out/dark-fantasy
cargo run --locked -p geomeshy-cli --bin geomeshy -- render examples/dark_fantasy/showcase.rhai -o out/dark-fantasy/pixel.png --preset dark-fantasy --pixel-scale 3
```

The render preset uses a 45° yaw and 35.264° elevation, orthographic projection, violet background, toon shading, world-space sun and native 320×272 rasterization for a 960×816 output. The scale can be 1–8; dimensions must divide exactly. No antialiasing is applied before nearest-neighbor expansion. Override camera, background, style, or sun through the existing flags. GLB/OBJ/STL geometry is unaffected.

The kit provides stone tiles, basalt clusters, broken arch voussoirs, wooden bridges, braziers and procedural emissive lava. The knight has separately named armor, helmet, cape, shield, sword and limbs with rigid pivot tracks for Idle and Walk, exported as a glTF skin with inverse bind matrices and one joint weight per vertex; inspect its standalone GLB, not the static combined scene, to see animation. The cloth is a closed folded mesh. Native metal and glow flags now export as GLB material factors; these are not equivalent to hand-painted UV textures. The opt-in `RIG.skin: true` mode preserves legacy pivot-only export by default. It is suitable for armor and rigid attachments, not soft anatomical deformation.

## Remaining qualification

- Run Rust workspace tests and the native build/render smoke; inspect native PNG and GLB.
- Validate animation import in a game engine and compare proportions against the reference.
- Add smooth multi-joint weighting, UV texture atlases, point-light/emissive bounce, collision/navigation and a playable HTML export in later iterations. The existing HTML orbit viewer is not a game.
- Six class recipes now share the same rigid body and pivots but have distinct weapon, off-hand and head geometry. Independent anatomy, clothing fit and animation sets still need qualification. The expanded `realms.rhai` example adds four connected regions, with matching walkable/obstacle rectangles in `navigation.json`.

The reference thumbnail is user-supplied, derived from an earlier auxiliary generator, and deliberately labeled as a target. No native render parity or completed smooth skinning is claimed.
