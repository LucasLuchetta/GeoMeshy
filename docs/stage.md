# Anime pictures and trailers: `const STAGE`, `const FILM`

`geomeshy stage model.rhai -o out.png` draws a finished picture of a character in a place: camera with
perspective, colored lights, night sky, a wet floor that mirrors the scene, fog, sparks and bloom. It
uses the `anime` shading and needs no browser or graphics card. Example:
[cinder ring](../examples/ember_mage/cinder_ring.rhai). For a realistic place use [`SCENE`](scene.md).

![The ember mage among basalt pillars under an eclipse](img/cinder_ring.jpg)

Units are meters, Y is up and the floor is y = 0. Colors are `[r, g, b]` or `0xRRGGBB`. Every field
has a default; an unknown name is an error that lists the valid ones.

| Field | Content |
| --- | --- |
| `size` | `[width, height]`; `--size WxH` replaces it |
| `camera` | `from`, `to`, `fov` (vertical degrees). 15 to 25 flatters a figure |
| `key` | Main light: `dir` toward the light, `color`, `power`. The only one with shadows |
| `ambient` | Color of what the key does not reach |
| `rims` | List of `dir`, `color`, `power`: edge light. Two different hues separate a figure from the night |
| `lamps` | List of `at`, `color`, `power`, `reach`: screens, magic, a glow. `fires` bring their own |
| `fires` | List of fires. `on`: part of the name of the mesh parts that burn, required. `core` `[1.0, 0.88, 0.46]`, `color` `[1.0, 0.42, 0.05]`, `tip` `[0.82, 0.08, 0.02]`: hot heart, body, cool edge. `power` 1: brightness. `light` 1: its lamp, 0 for none. `height` 1, `width` 1: times the size of the shape. `speed` 1. `lick` 1: width of the tongues, 0.2 to 5. `sparks` 10 for each flame, up to 500. `seed` 1. See [fire](#fire) |
| `sky` | `top`, `horizon`, `stars`; `smoke`: `color`, `power`, `size`, `seed`; `eclipse`: `at` `[azimuth, elevation]`, `size`, `color`, `disk`, `power`; `aurora`: a list of `color`, `tip`, `at`, `width`, `base`, `height` (degrees), `power`, `seed`. Azimuth 0 is -Z, positive toward +X |
| `floor` | `color`, `mirror` 0 to 1, `ripple`, `cracks`: `color`, `cell`, `width`, `at`, `reach` |
| `fog` | `color`, `near`, `far`. Take the color from the horizon |
| `sparks` | `count`, `color`, `size`, `low`, `high` (corners of a box), `seed` |
| `time` | Seconds. Moves sparks, ripples, smoke and aurora |
| `post` | `bloom`, `blur` past `focus` meters, `vignette`, `line` |

Materials with `glow` shine and bloom; their center turns hotter and their edge deeper. Put a lamp
next to them, since glow alone does not light its neighbors. `painted` faces take the color of the
place but no shadow.

## Fire

`fires` draws flames with tongues that tear, holes and soft edges. A mesh part only places them: it
gives the foot, the size and the lean of each flame, and is not drawn.

```rhai
const STAGE = #{ fires: [#{ on: "torch/fire" }, #{ on: "bed", lick: 1.6, sparks: 30 }] };
fn build() {
    let o = object("torch");
    // An egg as tall and wide as the flame.
    o.lathe([[0, 0], [0.06, 0.03], [0.09, 0.12], [0.05, 0.29], [0, 0.42]], "fire", #{ at: [0, 1.1, 0] });
    [o]
}
```

- Use a simple closed shape: do not model tongues. The tips move above and below its top.
- Pieces of one part that touch become one flame. Leave a gap to get two.
- Pieces under a fifth of the height of the tallest in their part are left out as loose drops. Give a
  small flame its own part. A flat shape gives no fire.
- Each flame brings its own flickering light and its sparks. It needs no entry in `lamps`.
- If two entries name the same part, the first one has it. A name that no part has draws nothing.
- `time` moves the fire. In a film the shape follows the clip, so a flame rides on a hand or a bone.
  With its shape below the floor it is out; lift it to light it.

GLB, OBJ and STL exports carry the solid shape, not this fire. Give it a `glow` material so it still
looks like a flame there.

## Order of work

1. Place the camera and check the figure alone. The horizon near the hips makes it look tall.
2. Add dark shapes behind it: big and simple, cut by the frame. Leave the sky clear around the head.
3. Set the key and ambient until the face reads, then the rims, then the lamps.
4. Add glow, sparks and bloom last, and keep the brightest spots near the face and hands.

Draft with `--ss 1 --size 590x770`. The whole model is built each time, so test the place first with a
light stand-in for the figure.

## Film

`geomeshy film model.rhai -o film.mp4` cuts clips into a trailer. The model has `build_skin()` and
`build_animations(skin)`, see [how a character moves](human.md#bring-it-to-life), and lists its shots:

```rhai
const FILM = #{ fps: 24, shots: [
    #{ clip: "walk", at: 1.2, seconds: 1.5, speed: 0.6, fade: [0.3, 0],
       stage: #{ camera: #{ from: [1.2, 0.1, 0], to: [0, 0.2, -1] } },
       end:   #{ camera: #{ from: [1.1, 0.2, 0] } } },
] };
```

`stage` is laid over `STAGE` for this shot, and its numbers travel to those of `end`: camera, lamps, the
reach of the cracks. `at` and `speed` read the clip; `ease: true` starts and stops gently.

- Check stills first: `--at 0.5,2,3.5 --size 360x640 --ss 1`. Then the whole film with `--fast`.
- `--fast` is for previews and quick clips: it draws at half the width and height with one sample per
  pixel, lighter shadows and reflections, and enlarges the MP4 to the full size. Small details, such
  as a distant face, come out softer. PNG frames and `--at` pictures stay at the size drawn.
- The built model is kept, so the next film or `geomeshy skin` of it starts at once. Edits to `FILM` and
  `STAGE` keep it; any other edit, also in an imported file, builds it again. To keep it, write
  both as plain values, without function calls, and do not name them elsewhere in the file.
- Kept models are in `~/.cache/geomeshy` (macOS `~/Library/Caches/geomeshy`, Windows
  `%LOCALAPPDATA%\GeoMeshy\cache`), the last 8, some 50 MB for a dressed character with its place.
  `GEOMESHY_CACHE` names another folder; `GEOMESHY_CACHE=off` keeps none.
- A folder as output gets PNG frames, `--from` and `--to` a part. MP4 needs `ffmpeg`.
- A frame of 1080x1920 takes about 1.3 GB, one of a fast film far less. Frames are drawn at the same
  time, up to one per processor; `--jobs 1` draws one at a time when memory is short.
- Change distance and angle at each cut: detail, whole figure, pose, close-up, reveal.
- Build things that appear, such as pillars or flames, below the floor and lift them in the clip.

## Limits

- Lamps cast no shadows, and the floor mirrors only what is above it, once.
- The film has no sound and no motion blur.
- Fire casts no shadow, and fog does not dim it.
- Library textures are not read. The floor is always flat.
