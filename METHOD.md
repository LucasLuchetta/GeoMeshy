# The GeoMeshy method

How an AI agent builds a 3D model it cannot see the way we do: by writing
geometry as code, looking at its own renders, measuring, and fixing what
the picture shows without breaking what already works.

GeoMeshy implements this loop with its Rust geometry engine, compact `.geo`
language for static assemblies and Rhai API for computed models. The method
also applies when working in another 3D tool.

## The loop

```
 ┌─► 1. PLAN      landmarks, proportions, palette, what "done" means (EXPECT)
 │   2. BUILD     one model file = one iteration, build or reuse geometry
 │   3. LOOK      render the same views, at the same scale, every time
 │   4. MEASURE   numeric checks: size, parts, open edges, penetration
 │   5. CRITIQUE  list what is wrong, worst first, in the next file's docstring
 └── 6. FIX       new iteration imports the previous one and changes only that
```

### 1. Plan before geometry

- Write the **landmarks** in a unit that means something: head heights for a
  figure (7.5-head canon: chin 6.5, nipples 5.5, navel 4.6, crotch 3.75),
  story heights for a building, meters for a map.
- Write **EXPECT**: the measurable ranges the result must hit
  (`{"height": (1.70, 1.85)}`). The agent will be told when it misses.
- Pick a **palette** of 4–8 named colors. Color is part of the design, not
  a final coat of paint.

### 2. Build in passes, coarse to fine

| pass | what | tools |
| --- | --- | --- |
| blockout | silhouette and proportions only | boxes, spheres |
| form | organic volumes that blend | SDF capsules, ellipsoids, `smooth` |
| costume / material | what makes it *this* thing | shells, lathes, sweeps |
| detail | face, trims, small parts | `paint_where`, small parts |
| polish | whatever the checks and the last render flagged | |

Never add detail to a form that is still wrong. A face on a bad skull is
wasted work.

### 3. Look the same way every time

`sheet()` renders front, side, back and 3/4 **at one fixed scale** with a
ruler in the chosen unit. Fixed views are what make two iterations
comparable: if the camera moves, the agent cannot tell whether the model
changed.

For scenery, use one fixed aerial camera with a sun and cast shadows
(`render(..., sun=...)`). Shadows show what is floating and what is buried.

### 4. Measure what eyes miss

`check.report()` returns numbers next to every render:

- `size_m` vs `EXPECT` → pass/fail
- `parts` → loose pieces (a hand that floats off the arm)
- `open_edges`, `nonmanifold_edges` → holes and broken topology
- `check.penetration(clothes, body)` → where one layer pokes through another

A failed check is a critique the agent did not have to notice by itself.

### 5. Critique in writing

Each iteration starts with a docstring:

```rhai
// Iteration 4 · face, hands, flying sword.
// Critique of 03 -> fixes: wrists were hidden; move hands forward and down.
import "iter_03_claws" as base;

fn build() {
    let old = base::build();
    // Keep parts that passed review and replace only the named hand geometry.
    old
}
```

Worst problem first. Each line names what is wrong **and** where it shows
(which view, which check).

### 6. Fix without breaking

- The new iteration **imports** the previous one and overrides only what the
  critique names. Working parts are never retyped, so they cannot regress.
- Keep every iteration file. The evolution is the documentation, and it lets
  anyone (human or agent) see why each decision was made.
- If a fix makes something else worse, the next render shows it, and that
  goes into the next critique.

## Organic shapes: what makes them work

Humanoids start from the built-in [human base](docs/human.md); everything worn or stylized on top follows the same procedural methods as any other model.

Characters and faces are where code-built models usually fail. The method that works is in
[character from a reference](docs/character-from-reference.md). The notes below are for simple creatures and
mascots built from volumes:

1. **Signed distance fields with smooth blends.** A body is a handful of
   capsules and ellipsoids joined with `smooth(k=...)`; joints stay round.
2. **Model one side, mirror the other** (`mirror_x`, `mirror_scene`).
3. **Shared joints.** Upper arm and forearm meet at the same point, so
   nothing detaches.
4. **Paint before you sculpt.** Collars, trims, eyes and brows are colors on
   the surface (`paint_where`). Only sculpt what changes the silhouette.
5. **Clothes are layers, not part of the body.** A robe is a `shell` of the
   body plus its own volumes. Body and clothes stay separate meshes, so
   outfits can be swapped and the body can change underneath. The
   penetration check guards the gap.

## Scenery: layout → terrain → dressing

1. **Layout**: where villages, roads, rivers, ponds and the landmark go.
2. **Terrain** reads the layout: flat pads under buildings, beds carved
   under rivers, dips under ponds.
3. **Dressing** fills what is left: vegetation picked by a noise "biome",
   rocks, clouds. Nothing is placed on a road, in water or on a cliff.

Everything is seeded. One seed always gives the same world, so a critique
of seed 1 can be checked against seed 1.
