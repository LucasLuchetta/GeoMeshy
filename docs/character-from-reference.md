# A character from any reference

How to turn a picture into a 3D character: what to look at, which technique to choose and why, how to check it,
and the mistakes that cost us most. There is no catalog of boots or hair here. Every drawing needs its own, and
the reasoning is what carries over.

![The lesson character: front, side, back, and moving](img/lesson.jpg)

The code blocks come from [lesson.rhai](../examples/from_reference/lesson.rhai), a small complete character with
one part for each technique. The [ember mage](../examples/ember_mage/ember_mage.rhai) is the same method taken to the end.

**Contents:** [order](#order-of-work) · [cycle](#the-cycle) · [measure](#1-measure-the-reference) ·
[choose a technique](#2-choose-the-technique) · [body](#3-body) · [face](#4-face) · [hair](#5-hair) ·
[clothes](#6-clothes) · [shoes](#7-shoes) · [accessories](#8-accessories) · [materials](#9-materials) ·
[pose and hands](#10-pose-and-hands) · [movement](#11-movement) · [scene](#12-scene) ·
[one view only](#only-one-view) · [redo or adjust](#redo-or-adjust)

## Order of work

Body, head, hair, inner clothes, outer clothes, shoes, accessories, colors, pose, movement, scene. Each part inherits the
errors of the ones before it, so do not start the next while the current one fails its check.

Write one file with one function for each part, and pass the body to all of them. Then every part can be rebuilt alone
and a change of proportions reaches the clothes by itself.

## The cycle

Repeat this for **every part**, not once at the end:

1. **Build** the part.
2. **Render** it from the front, the side and close up. Delete the old picture first: after a script error you would
   be looking at the previous one.
3. **Compare** with `geomeshy likeness model.rhai -o out/likeness` ([how to read it](likeness.md)).
4. **List the three largest differences** in words, such as "the left forearm is 4 cm too low". Take them from the
   numbers and from your eyes. If you cannot name three, look closer: face, hands, feet, junctions.
5. **Correct** the first one, the cause and not the symptom. Then go back to 1.

Go on to the next part when:

| Part | Ready when |
| --- | --- |
| Calibration | No `notes` in the report; the height lines cross the same landmarks on both figures |
| Body | Edges within 1.5 cm at each level, front and side, where clothes do not hide them |
| Face | At the size of the close-up you would say it is the same person, from the front and at 35 degrees |
| Hair | Same outline in all views, no scalp showing, fringe tips within 1 cm |
| Clothes | Edges and seams at the right heights, nothing pokes through in any view, folds hang down |
| Hands and feet | Seen up close: five separate fingers, palm to the right side, nothing enters what is held, soles on the floor |
| Everything | Three turns of the cycle changed nothing that you can see at the size of the final picture |

**The overlap number is for the start.** It finds errors of scale, pose and proportion, and stops telling you anything
near 0.85. From there work on close-ups: `render --focus PART`, and `details` in `REFERENCE` for face, hands, feet and junctions.

**Keep a turn short.** `check`, `likeness` and `render` each build the model again, and sewing is the slow part. Run them as separate
commands, or at the same time, with `--size` and `--ss 1` while you explore. For one part, use a second script that imports the character
and builds only the body and that part.

Stop adjusting a part after three turns without progress and [redo it](#redo-or-adjust) with another technique.

## 1. Measure the reference

Look at the whole picture before measuring. Write down in a comment: age and build, attitude, the three shapes you would
remember, the layers of clothing from the skin out, the materials, what is asymmetric. That list decides what matters.

Then calibrate one view: meters per pixel from the floor and the top of the head, and the column of the body axis. Put
it in `const REFERENCE` ([format](likeness.md)):

```rhai
const REFERENCE = #{ image: "../../docs/img/lesson.jpg", height: 1.66, levels: #{ knee: 0.48, crotch: 0.82, waist: 1.07, shoulders: 1.34 },
    views: [#{ view: "front", box: [30, 10, 350, 620], center: 190, floor: 605, top: 35 }] };
```

If the figure does not come out clean from the background, trace it once with `outline`, some 60 points, instead of fighting `tolerance`.
 `drawing("front", global::REFERENCE).at(px, py)` turns any pixel into meters.

- **Take the crown of the skull, not the hair.** Hair adds 3 to 6 cm. Check with the head: a realistic adult is 7 to 8
  heads tall, an anime one 6 to 7.
- Read these heights: ankle, knee, crotch, waist, bust, shoulders, chin. The crotch is about half the height, the
  knee a quarter or a little more.
- A foot seen from the front is drawn lower than the heel. The floor is the middle of the sole.
- **Measure each part by its own color, not by the outline.** Hair behind a neck is not neck, and a sleeve against the body is
  not body. Mark where skin ends and hair begins at three or four heights before you write a width.
- Zoom in. Crop the picture around each part at two or four times its size before you read a number or a detail.
- Is it in perspective, or in a pose? Then measure only what lies in the picture plane, and use known proportions for the rest.

*Our mistake:* the first comparison of the mage said that everything was too wide. Nothing was: we had given 1.66 m for a figure that is
1.74 m with heels and hair. An error of scale looks like many small errors in every part.

## 2. Choose the technique

Ask how the real thing is made. The answer is nearly always the right tool.

| The part is | Technique | Calls | Because |
| --- | --- | --- | --- |
| Cloth that hangs or folds | Sew: flat pieces, seams, gravity | `sewing`, `piece`, `panel`, `drape` | Folds and hems come out right by themselves |
| A second skin: gloves, tights, bodysuit | Cut from the body | `garment` | It has no folds, and fingers need no seams |
| Skull, shoe, armor, a hard shell | Rows of sections measured on the drawing | `rings`, `grid`, `sheet` | Each number is one place on the outline, so each error has one cause |
| A long bent tube: a wide sleeve, a hose, a rolled scarf | Rings along a curve | `rings`, `sweep` | A `grid` has one inside and one outside; around a bend `away` turns some faces |
| A strand, horn, tail, strap end, lash | A curve with a changing width | `sweep` | The drawing already gives you the curve |
| Round about an axis: button, cup, gem, staff | Turn a profile | `lathe` | The outline is the profile |
| Belt, cuff, bandage | A band lying on a surface | `strap` | It follows what is under it |
| Soft volume without clear edges | Melt a few balls | `blob` | Only for small things: you cannot aim an outline with it |
| Hard, flat, cut: buckle, plate, pin | Beveled boxes and plates | `box`, `plate` | The bevel catches the light and makes it read |
| Drawn, not shaped: brows, mouth, print | Thin painted layer or color function | `tube`, `grid`, `color` | Relief would only add wrong shadows |

If a part needs more than two corrections with `if` for special places, the technique is wrong.

## 3. Body

**Look at** the outline without clothes: imagine it under them, from the places where they are tight. Then the center line
from the side, which is where most of the life is.

**Technique:** start from `human` ([guide](human.md)). Give it `levels`, then rows of `trunk` and `leg`: height, width,
depth, and how far the middle moves out and forward.

```rhai
        levels: #{ knee: 0.48, crotch: 0.82, waist: 1.07, bust: 1.21, shoulders: 1.34, neck: 1.40 },
        //      height, width, depth, out, forward
        trunk: [[0.88, 0.320, 0.215, 0, -0.012], [1.07, 0.215, 0.160, 0, 0.008], [1.21, 0.255, 0.195, 0, 0.004], [1.32, 0.265, 0.150, 0, -0.004]],
        leg:   [[0.10, 0.056, 0.070], [0.33, 0.104, 0.112, 0.006, -0.016], [0.48, 0.092, 0.100, 0, 0.004], [0.70, 0.150, 0.158, 0.004, 0.016]],
```

A figure that leans or stands on one leg is a matter of pose, not of rows: `out` moves flesh, not neck and head. Turn `pelvis`,
then `spine_03` and `neck_01` back, until the center line passes where the drawing has it.

**Check** the silhouette alone, front and side, before any clothes. Finish it: every garment is cut on this body.

**Our mistakes**

- *A post.* Widths were right but the middle of every row was on one straight line, so the figure was stiff from the
  side. Real bodies are an S: chest forward, waist back, thigh forward, calf back. Two centimeters are enough.
- *Legs like tubes.* Too few rows. The knee is narrow between two wide places, and the calf is widest high up.
- *Bodies made of primitives* never looked human. Do not start there.

## 4. Face

**Look at** it four times larger. Measure from the chin: mouth, nose, lower lid, upper lid, brow, hairline, crown; then the
half width at each. Eyes in anime sit below the middle of the head. Note the angle of the lids and brows: they carry
the expression.

**Technique:** a realistic face is `human` with its face shapes. A stylized one is a head of its own: cut the body
at the neck and build rows `[height, half width, front, back]` in a local frame.

```rhai
const HEAD = [[-0.108, 0.006, 0.060, 0.045], [-0.095, 0.026, 0.069, 0.010], [-0.076, 0.045, 0.076, -0.020], [-0.050, 0.059, 0.080, -0.052], [-0.020, 0.066, 0.079, -0.080],
              [0.020, 0.072, 0.083, -0.100], [0.055, 0.075, 0.080, -0.100], [0.085, 0.064, 0.062, -0.088], [0.105, 0.040, 0.025, -0.055], [0.112, 0.006, -0.010, -0.022]];
```

Write the depth of the face as a function of x and y. Everything drawn on it uses that function plus half a
millimeter, so it can never sink in or float:

```rhai
fn on_face(x, y, out) { vec3(x, y, face_z(x, y) + out) }
```

Eyes are layers from back to front: white, iris, pupil, glint, lashes. Lids are two curves, and `open` moves the upper one to the lower
one. The iris is **cut by the lids**, never a full circle, or the character looks scared. Lashes are thickest toward the temple.

**Check** at the size of the close-up, front and 35 degrees, with the hair on. Then without it, for the jaw.

**Our mistakes**

- *The first two faces were horrible,* in the words of the user. We moved features by eye on a general head. What worked: rows
  measured from the drawing for the head, then a flat drawing on it, traced as well. Relief only for the tip of the nose.
- *A neck as wide as the hair behind it.* The agent without context built it from the outline, and the overlap did not change when it
  was fixed, since skin and hair are both figure. The user saw it. Now `inside` in the report and the yellow areas show it.
- *Half the face in shadow.* An anime face is lit like a drawing: `painted: true` on face, eyes and brows.
- *A hole in the chin.* A `grid` is open at both ends. Nobody saw it until she looked up in the film. Close each end with a row
  drawn together at its middle, and look at the head from below:

```rhai
    for end in [0, 59] { let c = (rows[end][0] + rows[end][36]) / 2.0; let tip = rows[end].map(|p| lerp(c, p, 0.02)); if end == 0 { rows.insert(0, tip); } else { rows.push(tip); } }
```

- *A head off its neck,* too high and too far back. Anchor it on `h.joint("head")`, build the neck from a `section` of the body up into
  the skull, and look at the side view without hair or collar: ear over shoulder, chin slightly forward.

Light comes from one side, so glints sit on the same side of both eyes; they are not mirrored.

## 5. Hair

**Look at** the outline first, then the big groups, then the direction of each. Count the locks of the fringe and note where each tip ends
against the eyes. From the side find where hair leaves the skull.

**Technique:** a shell around the skull, a cap on it so no scalp shows, and each lock a curve on the shell: long under layer,
sides, crown, fringe last. A point is an angle and a height, or a pixel of the drawing lifted onto the shell.

```rhai
fn shell(turn, y, k) {
    let up = clamp((y - 0.02) / 0.106, 0.0, 1.0); let r = fmax(1.0 - up * up, 0.0) ** 0.5;
    vec3(sin(radians(turn)) * 0.086 * r * k, fmin(y, 0.126) + 0.10 * (k - 1.0) * up, -0.008 + cos(radians(turn)) * 0.106 * r * k)
}
```

Give neighbors different layers `k`, widths and tones. Make each lock wide and flat, widest at a third of its length, thin at the tip.

A band of shine follows the rings of a lock: with few rings along it, the band turns into steps. Give a lock with shine 20 or more.

**Check** the outline in all views, then the fringe from close up. Some forty broad locks were enough for the mage.

**Our mistakes**

- *Guessing where locks go.* Several rounds of adjusting did less than tracing every lock in pixels once, in each view.
- *Square and swollen tips.* Let the width go to zero as `1 - t ** 3`, and flatten the lock toward the viewer where it leaves the head.
- *Gaps at the crown.* Start every high lock from the same crown point, over the cap.
- *Hair that hid the face from the side.* The fringe and side locks were right from the front and covered eye and cheek in profile. Set their depth in the side view.
- *Dark hair in the wrong places:* faces turned inside out. If a part is darker than its color, check that first.

## 6. Clothes

**Look at** seams, edges, layers and how each piece stays up: a belt, a strap, friction. Note where cloth is tight, where it hangs and
where folds start. Read each edge as a height at an angle around the body.

**Technique:** [sew](sewing.md) whatever is cloth. **Loose** clothes are `piece`s: flat outlines in meters, like a real pattern, placed in front of
and behind the body. **Tight** ones are `panel`s drafted on the body, with a seam wherever the drawing has one.

```rhai
    for e in ["side_l", "side_r", "shoulder_l", "shoulder_r"] { t.sew("front." + e, "back." + e); }
    t.drape(#{ res: 0.013, gap: 0.006, bend: 0.35, friction: 0.2, sew: 60, settle: 120 })
```

Half the girth of the body plus 1 to 3 cm is the width of a piece at that height; a skirt needs a third more at its hem. Sew the
inner layer first and give it to the next with `wear_over`. Leave out what is hidden: a layer that is not there cannot poke through. If two still
cut each other, let them hang together with [`drape_layers`](sewing.md#layers-that-push-each-other).

```rhai
// What the tunic hides is left out: layers that are not there cannot poke through.
```

A sweater that puffs over its ribs is two things: ribbed bands for neck, cuffs and hem, built as `sheet` rings around the
body, and the knit, pinned to the seam of each band with `path` and cut 10 to 20 percent longer than the distance between them.

Piping, prints and buckles sit on the **finished cloth**, through `edge`, `at` and `color`, not on the body.

**Check** `drape_quality()`, then the front, side and back. Look at armpits, waist and hem from close up.

**Our mistakes**

- *Clothes cut from the skin.* They had no folds, like paint. The user saw it at once. Cut only second skins from the body.
- *"The outline crosses itself".* Trousers did it at the crotch, a mantle at the shoulder, a tunic over bust, waist and hip. One panel cannot lie
  flat on such a shape: split it with a seam, or cut a loose piece, as a flat ring for a mantle.
- *A corset that slid down the back.* Nothing held it. Every garment needs a reason to stay: a pin, a strap, a belt.
- *Anatomy printed through leather.* Stiff cloth bridges hollows: raise `taut` and `bend`. A bodice that is a shell, without one fold, is
  better as a `garment` with `smooth` near 10 and seams laid on it.
- *The layer below came through the chest.* It was complete under there. Remove what is covered.
- *A sleeve sewn upside down.* On the mirrored side the edge runs the other way. Nothing failed: only `max_stretch` was above 2.
  Turn one part of the seam: `t.sew("sleeve.cap", [0, 1], "front.arm", [1, 0])`.
- *A hem that curled under.* Too narrow and too much friction. Widen the hem, lower `friction`, raise `bend`.

## 7. Shoes

**Look at** the side view: height of the heel, length and thickness of the sole, how the toe lifts. From the front only the width counts.

**Technique:** the shaft is cloth, or a `garment` flared by its `gap`. The foot is stiff: sections from heel to toe.
Add sole, welt and heel as separate parts, because their outlines differ.

```rhai
// Sections from the heel to the toe: [z, half width, sole, top], read from the side and top views.
const SHOE = [[-0.066, 0.020, 0.012, 0.075], [-0.045, 0.034, 0.008, 0.115], [0.000, 0.036, 0.008, 0.118], [0.045, 0.040, 0.008, 0.088], [0.090, 0.046, 0.006, 0.062], [0.130, 0.040, 0.008, 0.052], [0.158, 0.018, 0.014, 0.036]];
```

A foot is about 15 percent of the height. With a heel, build everything barefoot, then lift the whole character by it.

**Check** from the side, from the front and slightly from below: the sole is on y = 0, and shaft and foot overlap.

**Our mistake:** *boots like tubes.* One width from knee to toe. The shaft narrows to the ankle, the foot is another part, and the heel
gives the whole figure its stance.

## 8. Accessories

**Look at** what the eye goes to: usually two or three pieces near the face, the waist and the hands. Draw those well and simplify the others.

**Technique:** by how it is made, from the table above. Build each in its own `object` at the origin, facing +Z, and place it with
`at` and `rot: facing(up, normal)`. A belt is tight, so it bridges hollows:

```rhai
// A belt lies on the finished cloth, and it is tight: it crosses the hollow of the back.
// A point that sticks out wins several directions in a row: keep it once.
fn tight(points) { let out = [];
    for a in linspace(0, 354, 60) { let d = vec3(sin(radians(a)), 0, cos(radians(a))); let best = points[0]; for p in points { if dot(p, d) > dot(best, d) { best = p; } }
        if out.is_empty() || length(best - out[-1]) > 0.002 { out.push(best); } }
    out }
```

**Check** that it touches what carries it, all the way around. Buckles need a hole of another color, or they read as blocks.

**Our mistakes**

- *A belt inside the back.* It followed the skin, and cloth stood in front of it. Take its line from the cloth.
- *Stars and piping half sunk in the cloth.* Lift them along the normal by half their thickness plus the thickness of the cloth.
- *A staff too simple.* A staff is a profile with grip, collars and a forged head, not a stick. The user asked for it again.
- *Fire made of solid drops.* We changed its shape twice and it still looked like plastic, because fire is not a surface: it tears, has
  holes and lets light through. For pictures and films name the part in [`fires`](stage.md) of the stage, and keep the solid one for the GLB.

## 9. Materials

**Look at** each color in the light, not in the shadow, and pick it there. Then count: most designs have one dark, one light, one accent.

Name materials by what they are (`hide`, `cloth`, `brass`). Leave the shine to `roughness` and `metallic`; do not paint light into the
color, except on hair and face, where the drawing does. Two darks side by side need different values, or they merge.

There is no transparency: a part is there or not. For gauze, glass or a glowing ribbon use a pale color, a lighter edge and gaps between
strips, and say so in the answer.

Compare colors in the even light of `likeness`. The dramatic picture for the end is made with `stage`, and is no evidence about colors.

**Check** the `colors` of the likeness report, then look at the picture in gray: the figure must still read.

**Our mistakes:** *facets on smooth skin,* because each face was shaded alone (`finish` with a `sharp_angle` near 80); and *props lighter than
the character,* which took the eye away from the legs. The brightest and most saturated color belongs to the character.

## 10. Pose and hands

**Look at** the line of the spine, the leg that carries the weight, the tilt of hips against shoulders, then the direction of each limb.

**Technique:** `aim` turns bones to directions in the world. Hands are told where fingers and palm look:

```rhai
    hand_l: #{ fingers: [0.4, -0.9, 0.2], palm: [-0.9, -0.4, 0.1], curl: 0.25 },
```

Make clothes in the pose of the drawing, or in one near all the poses that you will need. For something held use `hold` and put it at `h.grip(...)`.

**Check** each hand alone, from two sides, at 600 pixels or more.

**Our mistakes**

- *Broken hands.* We set fingers one by one. The palm faced away, fingertips went through the staff, and later through the belt. We did
  not see it in the full figure; the user did. Anatomy decides: the wrist bends less than 90 degrees, and the forearm does the rest.
- *A pose that did nothing.* Reading a map from a function or constant gives a copy in Rhai: change it, then write it back.

## 11. Movement

**Look at** a video of the same action, frame by frame: which part starts, what follows late, when the weight changes. Copy timing, not the character.

**Technique:** `h.puppet` binds the finished objects; `skin.perform` gives the pose at each second. Hair and cloth swing on chains.
A blink is the head built again with closed lids:

```rhai
    // The same head with the lids down: the points moved, none came or went.
    let shut = head(0.0); shut.finish(#{}); shut.place(p.head);
```

Start from the pelvis, then the chest late, then the head later still. Even a still figure breathes, shifts and blinks.

**Check** stills of the extremes (`geomeshy film --at 0.5,1.2`), then the clip at half size. Feet must not slide.

**Our mistakes**

- *Hair and tails that whipped.* Raise `drag` above 5 and ease every movement with `smoothstep`.
- *Torn elbows in the close-up.* The clip was far from the pose in which the sleeve was sewn.
- *A look past the flame.* Eyes and head must point at something: compute the direction, then place the camera on that side.

## 12. Scene

**Look at** where the light comes from, what is brightest, and how the figure separates from the back: value, hue or a rim of light.

**Technique:** `const STAGE` ([guide](stage.md)). Dark simple shapes behind, clear space around the head, one key, one rim of the opposite hue.

**Check** at the size of a thumbnail: the figure is the first thing you see.

**Our mistakes**

- *We copied the city of the reference video.* A reference for movement is not a reference for the place. Ask what each picture is for, and
  make the rest your own.
- *An orange sky behind red hair.* The hair vanished. Choose the background against the character, not to match it.

## Only one view

- Measure what you see. For the side use proportions: head depth is 1.25 times its width, chest about 0.70 and hips 0.72 of their width.
- For a three-quarter picture give its angle as the view, such as `view: "35,0"`, and compare in it. The angle is positive when the figure looks toward the left of the picture. Widths are foreshortened: use the center line of face and buttons to find the angle.
- Depth is told by overlaps, folds and cast shadows. Straps that go around must come back at a sensible height.
- Decide the back by function: how does it close, what holds the cape? Keep it simpler than the front, with the same materials.
- Say in the answer which parts you invented. Show side and back, so the user can object early.
- Do not use an image generator or another model to make the missing views unless the user agrees: they contradict each other.

## Redo or adjust

Adjust when the kind of shape is right and a number is wrong. **Redo** when:

- three corrections in a row changed the picture but not your list of differences;
- one fix breaks another place, or the code fills with exceptions;
- the error is in what everything rests on: scale, body, head. Fix it now, even with the clothes done. They follow it;
- someone who sees it for the first time says that it looks wrong, and you were only going to change a detail.

A new part with the right technique takes less time than the fifth correction. We rebuilt the clothes, the face and the
hands from zero, and each time that was the largest step forward.

## What this method does not give you

The likeness report measures outlines and colors. It does not know if a face is appealing or a pose has weight: look at the
picture yourself, at full size, as a stranger would. If you cannot see images, say so and do not claim a likeness.
