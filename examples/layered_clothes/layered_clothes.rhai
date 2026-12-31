// A gathered petticoat and a dress on a dress form. Each is draped alone, so they cut through
// each other. Then both hang together: the dress presses the petticoat, which lifts its hem.
// See docs/sewing.md#layers-that-push-each-other.
const TITLE = "Layered clothes";
const MATERIALS = #{ form: #{ color: 0x9a9a9c, roughness: 0.8 }, linen: #{ color: 0xd8c59c, roughness: 0.95 }, wool: #{ color: 0x35586b, roughness: 0.9 } };

// Front and back between two heights; `more` is room at the hem, `ease` extra cloth around.
fn tube(t, h, high, low, room, more, ease) {
    for q in [["front", -90, 90], ["back", 90, 270]] {
        t.panel(q[0], |u, v| { let a = radians(lerp(q[1], q[2], u)); h.rest_around([0, lerp(high, low, v), 0], [sin(a), 0, cos(a)]) },
            #{ grid: [17, 17], ease: [ease, 1], room: |u, v| room + more * v ** 2.0 });
        t.pin(q[0] + ".top", #{});
    }
    t.sew("front.right", "back.left"); t.sew("back.right", "front.left");
    t
}
fn build() {
    let h = human(#{ height: 1.68 });
    let petticoat = tube(sewing(h), h, 1.04, 0.86, 0.004, 0.030, 1.25).drape(#{ res: 0.013, settle: 60, bend: 0.1, gap: 0.004 });
    let dress = tube(sewing(h), h, 1.23, 0.90, 0.006, 0.030, 1.0).drape(#{ res: 0.017, settle: 60, bend: 0.4, gap: 0.006 });
    let before = layer_crossings(petticoat, dress);
    let both = drape_layers([petticoat, dress], #{ settle: 60, gap: 0.005 });
    print(`pairs of triangles that cut each other: ${before} before, ${layer_crossings(both[0], both[1])} after`);
    let b = object("form"); b.mesh(h.body(0xffffff), "form");
    let o = object("petticoat"); o.cloth(both[0], [], "linen", #{ thickness: 0.002, refine: 1 });
    let w = object("dress"); w.cloth(both[1], [], "wool", #{ thickness: 0.003, refine: 1 });
    [b, o, w]
}
