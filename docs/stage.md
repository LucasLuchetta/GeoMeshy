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
| `lamps` | List of `at`, `color`, `power`, `reach`: fire, screens, magic |
| `sky` | `top`, `horizon`, `stars`; `smoke`: `color`, `power`, `size`, `seed`; `eclipse`: `at` `[azimuth, elevation]`, `size`, `color`, `disk`, `power`; `aurora`: a list of `color`, `tip`, `at`, `width`, `base`, `height` (degrees), `power`, `seed`. Azimuth 0 is -Z, positive toward +X |
| `floor` | `color`, `mirror` 0 to 1, `ripple`, `cracks`: `color`, `cell`, `width`, `at`, `reach` |
| `fog` | `color`, `near`, `far`. Take the color from the horizon |
| `sparks` | `count`, `color`, `size`, `low`, `high` (corners of a box), `seed` |
| `time` | Seconds. Moves sparks, ripples, smoke and aurora |
| `post` | `bloom`, `blur` past `focus` meters, `vignette`, `line` |

Materials with `glow` shine and bloom; their center turns hotter and their edge deeper. Put a lamp
next to a flame, since glow alone does not light its neighbors. `painted` faces take the color of the
place but no shadow.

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

- Check stills first: `--at 0.5,2,3.5 --size 360x640 --ss 1`. Then the whole film at that size.
- A folder as output gets PNG frames, `--from` and `--to` a part. MP4 needs `ffmpeg`.
- Change distance and angle at each cut: detail, whole figure, pose, close-up, reveal.
- Build things that appear, such as pillars or flames, below the floor and lift them in the clip.

## Limits

- Lamps cast no shadows, and the floor mirrors only what is above it, once.
- The film has no sound and no motion blur. The face does not change.
- Library textures are not read. The floor is always flat.
