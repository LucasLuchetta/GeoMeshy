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
| `trunk`, `leg` | Silhouette read from a drawing: rows of `[height, width, depth, out, forward]` in meters, 0 keeps one. `trunk` starts at the crotch. `out` and `forward` (up to 0.1) move the middle of the row |
| `smooth` | Passes that melt muscle relief into clean anime volumes; about 150. Hands, feet and head keep theirs |
| Any name of `human_shapes()` | -1 to 1, up to 1.5 to exaggerate; 0 is an average woman. `male: 1` is an average man |
| `aim` | Bone to world direction. The easy way to pose limbs |
| `hand_l`, `hand_r` | `#{ fingers, palm, curl, spread, hold }`: see [hands](#hands) |
| `twist` | Bone to degrees around itself, spread along the bone: turn a palm with `lowerarm_*` |
| `pose` | Bone to `[x, y, z]` degrees in world axes, after `aim` and `twist` |

## Hands

Never pose fingers one by one. Say where the **fingers** and the **palm** look, as two directions, and the
engine turns the hand, rolls the forearm and bends the fingers.

- `curl` 0 is flat, 0.25 relaxed, 1 a fist. `spread` 1 is natural, 0 closed.
- `hold: radius` closes the hand on a bar. `h.grip("hand_r")` then returns `#{ at, up, palm }`: put the staff or
  sword there, along `up`. Without `hold` it is the middle of the palm, for a flame or a cup.

```rhai
let h = human(#{ aim: #{ lowerarm_r: [-0.7, -0.2, 0.6] },
    hand_r: #{ fingers: [-0.8, -0.1, 0.6], palm: [0.6, 0, 0.8], hold: 0.016 },
    hand_l: #{ fingers: [0.8, 0.2, 0.5], palm: [0, 1, 0], curl: 0.2 } });
let g = h.grip("hand_r");
staff.sweep([g.at - g.up * 0.6, g.at + g.up * 0.9], [0.016, 0.016], "wood");
```

Look at every hand up close before going on. A palm that faces away and fingers that enter what they hold
are invisible in a full body picture and the first thing people notice.

`_l` is the character's left, at +X. `human_bones()` lists the bones.

**A body with straight middle lines looks like a post.** Real ones are S-curves: seen from the side the
chest is forward, the waist back, the thigh forward and the calf back. Give the rows `forward`, a few
centimeters are enough, and put heels under the feet.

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
- `rest_trunk(angle, y)`, `rest_leg(side, angle, y)`, `rest_arm(side, angle, along)`: rest points by angle around
  a part (0 front, 90 outside) and height, or 0 shoulder to 2 wrist. Draft panels and place trims with them.
- `skin_cast(from, direction)` and `skin_point(p)`: a posed point and normal, for seams and buckles.
- Keep only the visible skin: `garment` with `gap: 0, thickness: 0`. Nothing can poke through then.
- `human_skin(color)` returns a `Skin` in the rest pose for `build_skin()` and `geomeshy skin`.

## Bring it to life

`h.puppet(objects, options)` binds the finished, dressed character to its bones and returns the `Skin`
for `build_skin()`. Objects that no option names follow the skin under them.

| Option | Meaning |
| --- | --- |
| `hold` | Object to bone, for stiff things: `#{ staff: "hand_r", head: "head", rocks: "root" }` |
| `loose` | Object to a list of chains that swing: hair, tails, sashes, flames |
| `free` | Object to a pivot; a clip moves it with `move` and `turn` under its own name |
| `materials`, `lift` | The `MATERIALS` map, and how far the objects stand above the body (heels) |

A chain is `#{ name, from, path, stiff, drag, hang, wind }`: `from` is the bone that carries it, `path` its
points from root to tip, `stiff` about 25 for silk and 400 for a fringe, `hang` 0 for hair that keeps its
shape to 1 for cloth. Give tails a `drag` above 5, or they whip.

`skin.perform(name, seconds, fps, |t| #{...})` makes a clip. The function returns the pose at second `t`:

- `turn`: bone to degrees around X, Y, Z, added to the built pose. `aim`: bone to direction.
- `move`: bone to meters. Move the `pelvis`; the feet stay where `foot_l` and `foot_r` put them.
- `hand_l`, `hand_r`: the same map as in `human`, seen from the root. Blend the directions between poses.
- `foot_l`, `foot_r`: `#{ at, pitch, yaw }` from the built place. A positive `pitch` lifts the heel.
- `wind`: acceleration for the chains.

`geomeshy skin model.rhai -o model.glb --smooth` exports the character with its clips for a game engine or
Blender; [`geomeshy film`](stage.md#film) renders them.

What makes it look alive: the weight on one leg, hips and shoulders tilted against each other, the
chest late behind the hips, breathing in every hold, and steps that land on one line. The
[cinder ring](../examples/ember_mage/cinder_ring.rhai) has a catwalk, a pose, a look and a reveal to copy.

## Limits

- The head is realistic. For a stylized one, stop the skin at the neck and model the head, as the
  [ember mage](../examples/ember_mage/ember_mage.rhai) does.
- Adults only, bare anatomy without detail. No facial expressions and no toe bones.
- Linear skinning: bends over about 100 degrees lose volume. `garment` layers do not collide with
  each other: give each a larger `gap`.
- A puppet keeps the folds of the pose in which its clothes were draped. Build it close to the pose of the
  close-ups; an elbow far from it shows creases.
- `human_skin` binds the body. Transfer its weights to garments with `transfer_weights`.

The mesh comes from MakeHuman under CC0; see [its notice](../crates/geomeshy-human/data/README.md).
