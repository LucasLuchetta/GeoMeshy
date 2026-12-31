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
| `face` | Expressions, `#{ eyeBlink: 1, mouthSmileLeft: 0.5 }`: see [face](#face) |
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

## Face

Two separate things: **who it is** (shapes, plain options such as `jaw: 0.6`) and **what it feels** (`face`).
[human_faces.rhai](../examples/human_faces/human_faces.rhai) draws both:

![Six different faces above, six expressions below](img/human_faces.jpg)

- Expressions go from 0 to 1 and add up. `human_expressions()` lists the 51 names, the ones that face capture
  uses. A name without `Left` or `Right` moves both sides: `eyeBlink`, `mouthSmile`, `browDown`.
- One alone looks like a mask. A smile is `mouthSmile` with `cheekSquint` and some `eyeSquint`; surprise is
  `eyeWide`, `browInnerUp` and `jawOpen`; anger is `browDown`, `noseSneer` and `mouthFrown`.
- Eyeballs come white. `h.eye("l")` returns `#{ center, radius, gaze }`: put the iris there with a `lathe` cap
  turned by `facing(gaze, [0, 1, 0])`. It follows `eyeLookUp`, `eyeLookInLeft` and the others.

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
  The angle turns around the bone, or for the trunk around the middle between belly and back. The calf lies behind its
  bone, so 90 there is not the outermost point.
- **Two spaces.** `rest_*`, `garment`, `section`, `skin_point(p)` and `skin_cast(from, direction)` take places in the **rest pose**.
  The last three return the point and normal on the **posed** body.
- `posed_cast(from, direction)` takes a ray at the body **as it stands**, such as from a pixel of the drawing. It returns
  `point`, `normal` and `rest`, the place to give to the calls above.
- Keep only the visible skin: `garment` with `gap: 0, thickness: 0`. Nothing can poke through then.
- `human_skin(color)` returns a `Skin` in the rest pose for `build_skin()` and `geomeshy skin`.

## Bring it to life

`h.puppet(objects, options)` binds the finished, dressed character to its bones and returns the `Skin`
for `build_skin()`. Objects that no option names follow the skin under them.

| Option | Meaning |
| --- | --- |
| `hold` | Object to bone, for stiff things: `#{ staff: "hand_r", head: "head", rocks: "root" }` |
| `loose` | Object to a list of chains that swing: hair, tails, sashes, flames |
| `shapes` | Name to objects built again in another state, as `blink: [head with closed eyes]` |
| `free` | Object to a pivot; a clip moves it with `move` and `turn` under its own name |
| `materials`, `lift` | The `MATERIALS` map, and how far the objects stand above the body (heels) |

A chain is `#{ name, from, path, stiff, drag, hang, wind }`: `from` is the bone that carries it, `path` its
points from root to tip, `stiff` about 25 for silk and 400 for a fringe, `hang` 0 for hair that keeps its
shape to 1 for cloth. Give tails a `drag` above 5, or they whip.

**Shapes** make faces move, of this body, of a head you modeled or of any object. Write the part as a function
of its state, call it once for the list and once for each state, and give the results a name. Points may move
but not appear or vanish: do not change `segs`, counts or cuts with the state.

```rhai
let calm = #{ height: 1.7 };
let skin_of = |h| { let o = object("body"); o.mesh(h.body(0xffffff), "skin"); o };
h.puppet([skin_of.call(human(calm))], #{ materials: MATERIALS,
    shapes: #{ blink: [skin_of.call(human(calm + #{ face: #{ eyeBlink: 1 } }))] } })
```

They leave as morph targets in the GLB, driven by the clips, and `geomeshy film` shows them.

`skin.perform(name, seconds, fps, |t| #{...})` makes a clip. The function returns the pose at second `t`:

- `turn`: bone to degrees around X, Y, Z, added to the built pose. `aim`: bone to direction.
- `move`: bone to meters. Move the `pelvis`; the feet stay where `foot_l` and `foot_r` put them.
- `hand_l`, `hand_r`: the same map as in `human`, seen from the root. Blend the directions between poses.
- `face`: shape name to 0..1. A blink closes in 0.08 s and opens in 0.16 s, every 2 to 5 seconds and on turns
  of the head. Never leave a face without one for longer than that.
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
- Adults only, bare anatomy without detail. No teeth, tongue or toe bones: a wide open mouth shows a hollow.
- Linear skinning: bends over about 100 degrees lose volume. `garment` layers do not collide with
  each other: give each a larger `gap`.
- `on: #{ tunic: ["pelvis", "spine", "upperarm"] }` lets an object follow only bones whose names start so.
  Without it the closest skin counts, and a skirt beside a hanging hand is bound to the hand.
- `geomeshy flex model.rhai` plays every clip and names the parts whose edges stretch most, and between
  which bones. Test with extreme poses, as in [moves](../examples/battle_remaster/moves.rhai), and bind with open hands.
- A puppet keeps the folds of the pose in which its clothes were draped. Build it close to the pose of the
  close-ups; an elbow far from it shows creases.
- `human_skin` binds the body. Transfer its weights to garments with `transfer_weights`.

## What the file holds

One embedded file of 2.5 MB. Sizes in KB, both directions together. `*` only goes up from 0.

| Part | Shapes |
| --- | --- |
| Mesh, 52 bones, weights | 477 |
| Whole body | `male`* 106, `african`* 106, `asian`* 106, `age`* 106, `muscle` 51, `weight` 58, `ideal` 207 |
| Trunk | `shoulders` 73, `chest_depth` 26, `chest_muscle` 7, `back_muscle` 7, `bust` 6, `underbust` 17, `waist` 13, `belly` 4, `stomach_tone` 3, `hips` 11, `buttocks` 5, `neck` 8, `neck_length` 70 |
| Limbs | `upper_arms` 8, `upper_arm_length` 66, `forearm_length` 58, `wrists` 7, `hands` 54, `fingers_length` 40, `fingers_width` 46, `thighs` 8, `knees` 8, `calves` 6, `knock_knees` 16, `ankles` 8, `feet` 37 |
| Outline of the face | `face_round`* 14, `face_oval`* 15, `face_triangular`* 15, `face_square`* 4, `face_rectangular`* 4, `face_diamond`* 4, `head_fat` 12, `head_age` 46, `cheeks` 6, `cheekbones` 2, `jaw` 6, `chin_width` 3, `chin_height` 6, `chin_forward` 2, `forehead` 2 |
| Eyes and brows | `eyes` 14, `eyes_height` 9, `eyes_apart` 19, `eyes_deep` 6, `eyes_inner` 4, `eyes_outer` 5, `eyelid_fold` 2, `eye_bags` 1, `brow_height` 6, `brow_angle` 6 |
| Nose, mouth, ears | `nose_width` 6, `nose_height` 6, `nose_depth` 6, `nose_tip` 1, `nose_hump` 3, `nostrils` 4, `mouth_width` 12, `mouth_height` 10, `mouth_corners` 7, `upper_lip` 2, `lower_lip` 1, `ears` 16, `ears_long` 13, `ears_out` 11, `ears_pointed`* 2 |
| Expressions | 380: blink 11, gaze 32, lids and brows 30, jaw 61, mouth 214, cheeks and nose 43 |

Left out, and what they would add:

| Data | KB | Verdict |
| --- | --- | --- |
| Teeth, tongue and eyelashes | about 40 | Bring these first: open mouths, speech and close-ups need them |
| Finer lids, lips, nose, ears and chin | 267 | Bring for realistic portraits; too small to see in a full body |
| Left and right different | 294 | The same |
| Size, tilt and place of the head by axis | 464 | `head` and the face outlines do most of it |
| Fat, muscle and thickness of each limb | 807 | `leg` rows and the limb shapes above reach the same outlines |
| More of trunk, hips and neck | 1383 | `trunk` rows reach the same outlines |
| Other mixes of sex, age, muscle and weight | 106 each | The single shapes add up close enough |
| Children, genitals | | Never: adults only, bare anatomy without detail |

The data comes from MakeHuman under CC0; [the record](../crates/geomeshy-human/data/README.md) lists every source file.
