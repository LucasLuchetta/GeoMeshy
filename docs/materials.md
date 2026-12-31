# Native materials

GeoMeshy has its own library of 1,188 PBR materials: 295 basic ones, and those in finishes such as
mossy, wet or rusty. They are made by code when they are used, so they add no image files to the program,
repeat without a seam, and need no network. The ideas come from procedural texture tools in general;
no graph, image or code of another library is included.

## Use

Name the material of a part in the model. No UVs are needed.

```rhai
const TEXTURES = #{
    walls: "red-brick",
    door: #{ material: "oak-planks", scale: 0.8 },
    frames: #{ material: "pine-planks", turned: true, tint: 0xD8D0C0 },
};
```

| Option | Meaning |
| --- | --- |
| `material` | Id from the library |
| `scale` | Size of the pattern; 1.0 is its real size, 2.0 is twice as large |
| `turned` | Turned by 90°, for planks that lie down |
| `tint` | Color multiplied with the material |
| `resolution` | 128, 256, 512 (default), 1024 or 2048 pixels for each map |

A key is a part name. For models that return objects it is `object/material`, or an object for all of its
materials. A wrong part or material stops the build and lists the right ones.
See [the cottage](../examples/materials/cottage.rhai).

## Find

```bash
geomeshy materials --query "mossy stone" --out stones.png
```

`--category` and `--finish` narrow the list (`--finish plain` leaves out finishes). Agents use the MCP tool
`search_materials`, which returns ids with one picture. GeoMeshy Studio has a **Materials** section. Search
understands English and common Portuguese words.

## Create your own

When the library has nothing that fits, an agent designs a material with the MCP tool `create_material`. Without
arguments it lists the patterns, their number of colors and the range of their values; with them it returns a
picture and the material as one line of text, which goes into the model as it is:

```rhai
const TEXTURES = #{
    chest: #{ material: "Green Dragon Hide | brick | 0.8 | 0.03 | mossy | 2F4A2A 3C5A33 101810 | cols=4 | hide" },
};
```

The fields are name, pattern, tile size in meters, relief depth, finish, colors, values and search words. The model
holds the whole recipe, so old versions and other computers give the same maps. Materials are made by code from
the patterns that exist; image files are not read.

In GeoMeshy Studio select a part that has such a material and press **Save to my library**. It is then in every
project, first in the list and under **My library**, and `search_materials` shows it to agents. The library is
`materials.txt` in the configuration folder of GeoMeshy (`%APPDATA%\geomeshy` on Windows, `~/.config/geomeshy`
on Linux), one material in each line, so it can be copied to another computer. Agents cannot write to it with
their tools. Removing a material from it changes no model. The `materials` command lists only the built-in ones.

## What is exported

Each material becomes a glTF PBR material with base color, normal (OpenGL, +Y up), and one image with
occlusion, roughness and metal in red, green and blue. Materials that glow also have an emission map. Maps are
stored once for each material, however many parts use it. Texture coordinates are projected from the side each
triangle faces, in meters, so patterns have the same size on every part. This applies to the model, its LODs,
rigged parts and trials.

At 512 pixels a material takes 0.3 to 1.1 MB in the GLB and 30 to 90 ms to make; at 1024 pixels, 0.7 to 3.2 MB
and 150 to 400 ms (four processor cores).

Contact sheets, `photo`, `turntable` and the HTML report show the materials. `beauty` and OBJ show the mean
color of the material instead, and STL has no color.

## Limits

- On round surfaces the projection changes side at 45°, and the pattern breaks there.
- Vertex colors of a textured part are not used.
- `build_skin()` ignores `TEXTURES`. [`geomeshy bake`](texture-baking.md#library-materials) paints them into its atlas.
- `.geo` files cannot hold them.
- Every version in a Studio project stores its GLB with the maps in it.

## Add a material

Add a line to [catalog.txt](../crates/geomeshy-materials/src/catalog.txt): name, pattern, tile size in
meters, relief depth, finishes, colors, values and search words. Patterns are in `patterns.rs`. Look at the
result, and run the tests, which check that every material repeats without a seam:

```bash
cargo run -p geomeshy-materials --example sheet Bricks bricks.png
```

```bash
cargo test -p geomeshy-materials
```
