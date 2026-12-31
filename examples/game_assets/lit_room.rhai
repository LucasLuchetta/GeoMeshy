// A reading corner with its light baked in: library materials, a lamp, moonlight through
// a window, and letters on the wall.
//   geomeshy bake examples/game_assets/lit_room.rhai --out out/room --size 2048
//   geomeshy beauty out/room/lit_room_lit.glb -o out/room.png --yaw 38 --pitch 24
const TITLE = "Lit room";
const EXPECT = #{ triangles: [500, 12000] };

const TEXTURES = #{
    floor: #{ material: "oak-planks", turned: true },
    walls: #{ material: "red-brick", scale: 0.8 },
    shelf: "pine-planks",
    chair: "pine-planks",
};

// Units are meters and watts. `color` is sRGB as 0xRRGGBB, or linear as [r, g, b].
const LIGHT = #{
    sky: #{ color: 0x6f8fd0, power: 0.35 },
    lights: [
        #{ kind: "point", at: [0.95, 1.32, -0.95], radius: 0.05, color: 0xffb060, power: 90 },
        #{ kind: "sun", dir: [-0.9, 0.75, 0.35], angle: 1.5, color: 0x9ab8ff, power: 5.0 },
    ],
    bounces: 3,
};

fn wall(w, h, at, turn, hole) {
    // Four pieces around a window, or one whole wall.
    if hole == () { return box(w, h, 0.1).move(0, h / 2, 0).rotate("y", turn).move(at); }
    let x = hole[0]; let y = hole[1]; let a = hole[2]; let b = hole[3];
    join([
        box(w, y, 0.1).move(0, y / 2, 0),
        box(w, h - y - b, 0.1).move(0, (h + y + b) / 2, 0),
        box(w / 2 + x - a / 2, b, 0.1).move((x - a / 2 - w / 2) / 2, y + b / 2, 0),
        box(w / 2 - x - a / 2, b, 0.1).move((x + a / 2 + w / 2) / 2, y + b / 2, 0),
    ]).rotate("y", turn).move(at)
}

fn build() {
    let floor = box(3.2, 0.1, 3.2).move(0, -0.05, 0).named("floor");
    let walls = join([
        wall(3.2, 2.4, [0, 0, -1.55], 0, ()),
        wall(3.0, 2.4, [-1.55, 0, 0.05], 90, [0.2, 0.9, 1.0, 0.9]),
    ]).named("walls");
    let shelf = [];
    for y in [0.5, 0.95] { shelf.push(box(1.0, 0.04, 0.26).move(-0.6, y, -1.36)); }
    for x in [-1.08, -0.12] { shelf.push(box(0.04, 0.97, 0.26).move(x, 0.485, -1.36)); }
    let books = [];
    let x = -1.03;
    let colors = [0x9c3b2e, 0x2f5d50, 0xd9a441, 0x35507a, 0xe8dcc0, 0x7a3b5d];
    for i in 0..15 {
        let w = 0.035 + 0.012 * (i * 7 % 4);
        let h = 0.22 + 0.03 * (i * 5 % 4);
        books.push(box(w, h, 0.18, colors[i % 6]).move(x + w / 2, 0.52 + h / 2, -1.36));
        x += w + 0.004;
    }
    let chair = [box(0.5, 0.05, 0.5).move(0, 0.45, 0), box(0.5, 0.55, 0.05).move(0, 0.75, -0.225)];
    for a in [-0.21, 0.21] { for b in [-0.21, 0.21] { chair.push(box(0.05, 0.43, 0.05).move(a, 0.215, b)); } }
    // Lamp: the shade has no caps, so the light inside gets out below and above.
    let lamp = join([
        cylinder(0.16, 0.03, 32, 0x2a2a2e).move(0.95, 0, -0.95),
        cylinder(0.014, 1.22, 12, 0x2a2a2e).move(0.95, 0, -0.95),
        lathe([[0.22, 1.2], [0.13, 1.46], [0.12, 1.46], [0.21, 1.2], [0.22, 1.2]], 40, 0xf0dcb8, false).move(0.95, 0, -0.95),
    ]);
    join([
        floor, walls,
        join(shelf).named("shelf"), join(books).named("books"),
        join(chair).rotate("y", -35).move(0.45, 0, -0.5).named("chair"),
        lamp.named("lamp"),
        text("READ", #{ size: 0.26, depth: 0.05, color: 0xf4e8d0 }).move(-0.45, 1.55, -1.47).named("letters"),
    ])
}
