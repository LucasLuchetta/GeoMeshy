# Sewn clothes and characters from a concept sheet

`sewing(human)` makes clothes the way a tailor does: flat pieces, placed around the body, joined
edge to edge and draped. Use it for anything that is cloth or leather. Use `garment` from the
[human base](human.md) for a second skin, such as gloves.

```rhai
fn tunic(h) {
    let t = sewing(h);
    for q in [["front", -90, 90], ["back", 90, 270]] {
        t.panel(q[0], |u, v| {
            let a = radians(lerp(q[1], q[2], u));
            h.rest_around([0, lerp(1.20, 0.95, v), 0], [sin(a), 0, cos(a)])
        }, #{ grid: [13, 13], room: |u, v| 0.004 + 0.02 * v });
    }
    t.sew("front.right", "back.left"); t.sew("back.right", "front.left");
    t.pin("front.top", #{}); t.pin("back.top", #{});
    t.drape(#{ res: 0.012, gap: 0.005 })
}
```

## Method: from a sheet to a character

The [ember mage](../examples/ember_mage/ember_mage.rhai) follows these steps. For another
character keep the functions and change the measures.

1. **Scale.** Pick meters per pixel from the height of the character: `y = (soles - py) / scale`.
2. **Body.** Read the heights of knee, crotch, waist, bust, shoulders and neck, then width and
   depth at about ten heights. They go to `levels`, `trunk` and `leg` of `human`. Compare the
   silhouette with the sheet before any clothes: every garment inherits its errors.
3. **Head.** Write the outline of the face as rows `[height, half width, front, back]`. Eyes,
   brows and mouth are thin layers over it, with a `painted` material so light does not dirty them.
4. **Hair.** Trace each lock in pixels on the front, side and back views and lift it onto a shell
   around the skull. Long under layer first, fringe last.
5. **Patterns.** Close clothes are panels drafted on the body, with a seam wherever the drawing has
   one. A corner in a hem needs a seam there too. Loose clothes are free pieces drawn flat.
6. **Sew and drape,** inner layers first. Give each layer the ones below with `wear_over`.
7. **Trims.** Piping follows `edge`, prints are a `band` or `color` function of the pattern, buckles
   and pins sit on `at`. They stay in place when the cloth or the pose changes.
8. **Compare** front, side, back and three-quarter views at the scale of the sheet, then a close-up.

## Pieces

| Call | Use |
| --- | --- |
| `t.panel(name, \|u, v\| point, #{...})` | Drafts a flat panel from rest-pose points: `u` to the right seen from outside, `v` down. Edges `left`, `right`, `top`, `bottom` |
| `t.piece(name, [[edge, points], ...], #{ place, holes })` | Free outline in meters, edges in order. `place(x, y)` says where it starts in space |
| `t.sew("a.right", "b.left")` | Joins two edges. With parts: `t.sew("a.top", [0, 0.5], "b.top", [1, 0.5])`; reverse a part to turn it |
| `t.pin(edge, #{ part, path, release })` | Holds an edge where it is, or on `path`. `release` lets go after sewing |
| `t.wear_over(draped)` | Makes finished clothes solid for this one |
| `drape_layers([under, over], #{ settle, gap })` | Lets finished clothes hang together, inner first, and push each other |
| `t.pattern()` | Flat outlines, `[#{ name, loops }]` |

Panel options: `grid`, `room` (space from the skin, number or `|u, v|`), `ease` (extra cloth, number
or `[across, down]`), `lift` (start distance), `taut` (bridge hollows as leather does). Both kinds
take `pull` (constant acceleration, to hold a train or a cape open) and `stiff`.

`drape` options: `res` (size of the cloth triangles), `sew`, `settle` and `substeps`, `gravity` (9.81 meters per second squared; 0 keeps the cut), `bend`
(0 silk, 1 boiled leather), `friction`, `gap` (from the body), `fold` (cloth hits itself).
Structured parts such as a corset or a collar want `bend: 1`, `gravity: 0` and few `settle` steps.

## The draped result

- `object.cloth(draped, pieces, material, #{ thickness, refine, color, band, lining })` adds the
  closed cloth; `[]` means every piece. `material` can be a list, one per band, so a print can shine. `color` is a color or `|piece, u, v, band|`. `band` is
  `|piece, u, v|`: triangles split where it crosses a whole number, so prints have clean edges.
- `at(piece, a, b, lift)` gives `#{ point, normal }`. `a` and `b` are places on the flat pattern: `u, v` of a panel, the `x, y` you drew for a
  piece. They are not heights in the world, since draped cloth sinks and turns; `trace(piece, points, lift)` a line drawn on the
  pattern; `edge("piece.edge", lift)` the points and normals of an edge or seam.
- `arranged()` is the mesh before sewing. Look at it first when a result is wrong.
- `drape_quality()` reports `max_stretch`, `mean_stretch`, `open_seam` and `speed`. Seams should
  close to about a millimeter. `max_stretch` above 1.6 usually means a seam joined backwards or a piece too small, and a high `speed` means that it needs more `settle`.

## Layers that push each other

With `wear_over` the upper layer yields and the lower one stays as it was. That is enough for a belt or a
scarf. When a coat has to press the skirt below it, let both hang together afterwards:

```rhai
let both = drape_layers([skirt, coat], #{ settle: 60, gap: 0.005 });
if layer_crossings(both[0], both[1]) > 0 { print("still cut each other"); }
```

- It takes 2 to 8 draped clothes, inner first, and returns them in that order. Use the new ones for `cloth`, `at` and `edge`.
- Each keeps its body, pins, stiffness and weight. `gap` is the distance between layers, 0.004: more than the `thickness` of the inner one.
- `layer_crossings(under, over)` counts pairs of triangles that cut each other. 0 is clean.
- Example: [layered clothes](../examples/layered_clothes/layered_clothes.rhai), from 1181 pairs to 0.

## Limits

- `drape_layers` tells the outer side of a layer by its normals, so crumpled cloth on the floor or folded over itself may stay tangled. Check `layer_crossings`.
- The drape is made for one pose. [`puppet`](human.md#bring-it-to-life) moves it with the body and swings
  loose pieces, but does not fold it again.
- A stripe or line in `color` or `band` narrower than `res` turns into a zigzag. Draw it wider, use `refine: 1`, or lay a `tube` along `trace`.
- Extra length curls up when something below holds it. Let it hang over a pinned edge, or lower `friction`.
- Cloth thinner than `res` folds badly. Lower `res` for ruffles; the time grows fast.
