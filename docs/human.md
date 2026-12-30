# Human base

`human(#{...})` is an adult body with named shape controls, 52 bones and hands with fingers. Clothes
are cut from its own surface, so they fit any shape and pose. Start every human or humanoid here.

```rhai
let h = human(#{
    height: 1.65, legs: 1.1, waist: -0.7, bust: 0.4,
    aim:   #{ upperarm_r: [-0.5, -0.85, 0], lowerarm_l: [0.7, 0.5, 0.5] },
    twist: #{ lowerarm_l: 110 },
});
let hip = h.rest_joint("spine_01").y;
let trousers = h.garment(|p, region| if region == "torso" || region.starts_with("leg") { fmin(hip - p.y, p.y - 0.3) } else { -1.0 },
    #{ gap: 0.005, thickness: 0.003, smooth: 6 });
```

| Option | Meaning |
| --- | --- |
| `height` | Meters, before the pose. The feet stand on y = 0 |
| `legs`, `head` | Scale of leg length and head size, 0.5 to 2 |
| `levels` | Heights in meters of `knee`, `crotch`, `waist`, `bust`, `shoulders`, `neck`, read from a drawing |
| `trunk`, `leg` | Silhouette read from a drawing: rows of `[height, width, depth]` in meters, 0 keeps one. `trunk` starts at the crotch |
| `smooth` | Passes that melt muscle relief into clean anime volumes; about 150. Hands, feet and head keep theirs |
| Any name of `human_shapes()` | -1 to 1, up to 1.5 to exaggerate; 0 is an average woman. `male: 1` is an average man |
| `aim` | Bone to world direction. The easy way to pose limbs |
| `twist` | Bone to degrees around itself, spread along the bone: turn a palm with `lowerarm_*` |
| `pose` | Bone to `[x, y, z]` degrees in world axes, after `aim` and `twist` |

`_l` is the character's left, at +X. `human_bones()` lists the bones.

## Dress it

Cloth and leather look best [sewn from patterns](sewing.md). `garment` below is a second skin.

**Cuts are written on the rest pose, results come back on the posed body.** In the rest pose arms and
legs are straight, so a sleeve ends where a plane crosses the arm. `rest_joint(bone)` gives rest
positions for cuts; `joint(bone)` gives posed ones, to place props.

- `garment(|p, region| ..., #{ gap, thickness, smooth })` keeps the skin where the function is positive
  and lifts it. Return a distance, not 1 or -1 around an edge: the edge follows the zero line. `gap`
  can be a function too: folds, flared boots, puffed sleeves. Raise `smooth` to hide anatomy.
- Regions: `head` (with the neck), `torso`, `arm_l/r`, `hand_l/r`, `leg_l/r`, `foot_l/r`. They change
  abruptly, so use them only to exclude far parts; an edge that crosses two regions needs one formula.
- `section(center, normal, samples)`: closed path of a belt, strap or cuff, with normals.
- `skin_cast(from, direction)` and `skin_point(p)`: a posed point and normal, for seams and buckles.
- Keep only the visible skin: `garment` with `gap: 0, thickness: 0`. Nothing can poke through then.
- `human_skin(color)` returns a `Skin` in the rest pose for `build_skin()` and `geomeshy skin`.

## Limits

- The head is realistic. For a stylized one, stop the skin at the neck and model the head, as the
  [ember mage](../examples/ember_mage/ember_mage.rhai) does.
- Adults only, bare anatomy without detail. No facial expressions and no toe bones.
- Linear skinning: bends over about 100 degrees lose volume. `garment` layers do not collide with
  each other: give each a larger `gap`.
- `human_skin` binds the body. Transfer its weights to garments with `transfer_weights`.

The mesh comes from MakeHuman under CC0; see [its notice](../crates/geomeshy-human/data/README.md).
