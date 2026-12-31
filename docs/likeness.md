# Compare with the reference

`geomeshy likeness model.rhai -o out/likeness` draws the model over its reference at the same scale and says, in
meters, where they differ. Run it after every part. MCP: `compare_reference`.

Measure the picture once, in pixels, in the script:

```rhai
const REFERENCE = #{
    image: "sheet.png",            // PNG or JPEG next to the script; transparent parts count as background
    height: 1.70,                  // meters between floor and top
    views: [
        #{ view: "front", box: [30, 30, 430, 835], center: 233, floor: 822, top: 67 },
        #{ view: "side", box: [535, 30, 730, 835], center: 602, floor: 822, top: 67 },
    ],
    levels: #{ knee: 0.50, crotch: 0.87, waist: 1.12, shoulders: 1.33, chin: 1.42 },
    details: #{ face: #{ at: [233, 130], size: 170 }, hand: #{ at: [395, 235], size: 110 } },
    hide: ["staff"],
};
```

| Key | Meaning |
| --- | --- |
| `views` | One entry per figure in the picture. `view` is `front`, `side` (seen from +X, its left), `back` or `"YAW,PITCH"` |
| `center` | Column of the body axis: between the feet, or through the ankle from the side |
| `floor`, `top` | Rows of the sole and of the crown of the head. Leave out horns, raised hair and hats |
| `box` | `[left, top, right, bottom]` around this figure alone |
| `outline` | On a busy background: a polygon `[[x, y], ...]` around the figure, or a list of them. Everything else is background |
| `ignore` | Boxes to paint out: labels, props, a second figure |
| `image`, `height`, `mask` | For one view, when it has its own file or scale. A mask is an image of the same size, white on the figure |
| `levels` | Lines to draw and measure, in meters. Use the ones of `human` |
| `details` | Close-ups: middle and width in pixels, and `view` when it is not the first. Give face, hands, feet and every junction |
| `hide` | Model parts that the reference does not show |
| `tolerance` | How far a background color may drift, 0.09. Raise it for a busy background, lower it if clothes vanish |

The same constant reads positions in the script: `drawing("front", global::REFERENCE).at(310, 420)` is that pixel
in meters, so what you measure and what you compare never drift apart.

## What comes out

- `front.png`, and one for each view: reference, model, both with the edge of the model in pink, and silhouettes. Red
  is missing in the model, blue is extra, yellow has another color. Boxes 1 to 3 mark the largest differences of shape, A to C of color.
- `front_clay.png`: the reference in gray, the model in one gray material, and that clay with the edge of the reference in
  pink. It has no color or texture, so what is wrong here is shape.
- `details_1.png` and on: the same four pictures and the clay for each close-up, then for boxes 1 to 3.
- On the terminal, for each view: `overlap` (1 is identical) and `overlap_before` of the last run in that folder;
  `differences` with place, direction, size and nearest parts; `inside`, places inside both silhouettes with another color, and the likely `cause`; `colors` that are furthest off; `widths` of both at each
  level as `[left end, right end, filled]`.

## Read it in this order

1. **`notes`.** They mean the measuring is wrong, not the model. If scaling the whole model would help, fix `height`,
   `center` or `floor` before touching a part. If the figure covers most of the box, the background was not found.
2. **Silhouettes**, front before side. Blue along one whole side of a limb is a wrong pose; blue on both sides is a
   wrong width; red and blue stripes side by side are a part in the wrong place.
3. **Yellow** and `inside`. The outline does not know skin from hair, so a neck as wide as the ponytail behind it costs nothing in
   `overlap`. Here it shows, as do a hem at the wrong height or a missing strap. A cast shadow can show too: compare the two colors.
4. **Clay, before you change a color.** `cause` says whether a place has another hue, which only a material or a part in
   the wrong place can give, or is just lighter or darker. In that case look at the clay: if the fold, plane or hollow of
   the drawing is missing there too, fix the shape. If the clay is right, fix the material.
5. **Close-ups**, by eye. Overlap does not see a face, a crooked finger, a fold or a material. A figure can reach 0.9
   and still look wrong.

Lines of the sheet that touch the figure count as `missing`, and so does background that hair or an arm encloses. Look before you believe it.

A realistic goal for a drawn reference is 0.80 to 0.90 without hair and loose cloth. Drawings are not
orthographic and their views disagree with each other: when front and side ask for different heights, follow the front.
