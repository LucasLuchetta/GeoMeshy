// Hard-surface example: a five-tier pagoda from parametric primitives.
// Everything is a function of a few numbers: change TIERS or the taper and
// the whole building follows.

const TITLE = "Pagoda · parametric hard surface";
const EXPECT = #{ height: [8, 14] };
const NOTES = ["Curved roofs are lathe profiles with 4 segments (square plan) and upturned eaves",
               "TIERS, BASE and TAPER drive the whole building"];

const TIERS = 5;
const BASE = 4.2;
const TAPER = 0.82;
const STORY = 1.55;
const WALL = [0.86, 0.80, 0.68];
const PILLAR = [0.62, 0.14, 0.11];
const ROOF = [0.20, 0.30, 0.30];
const STONE = [0.62, 0.60, 0.56];
const GOLD = [0.85, 0.66, 0.25];

// square roof = 4-sided lathe rotated 45 deg; profile sags then turns up at the eave
fn roof(w, y) {
    let r = w * 0.78;
    let prof = [[r * 1.0, 0.10], [r * 0.98, 0.0], [r * 0.80, 0.16], [r * 0.55, 0.42], [r * 0.30, 0.62], [0.0, 0.70]];
    lathe(prof, 4, global::ROOF).rotate("y", 45).move(0, y, 0)
}

fn build() {
    let B = global::BASE;
    let S = global::STORY;
    let parts = [box(B * 1.35, 0.5, B * 1.35, global::STONE).move(0, 0.25, 0),
                 box(B * 1.15, 0.25, B * 1.15, global::STONE).move(0, 0.62, 0)];
    let y = 0.75;
    let w = B;
    for t in 0..global::TIERS {
        let core = w * 0.7;
        parts.push(box(core, S * 0.75, core, global::WALL).move(0, y + S * 0.375, 0));
        for sx in [-1, 1] {
            for sz in [-1, 1] {
                parts.push(cylinder(0.07 * w / B + 0.03, S * 0.75, 10, global::PILLAR)
                           .move(sx * core / 2, y, sz * core / 2));
            }
        }
        parts.push(box(core * 1.08, 0.08, core * 1.08, global::PILLAR).move(0, y + S * 0.75, 0));
        parts.push(roof(w, y + S * 0.78));
        y += S * 0.95;
        w *= global::TAPER;
    }
    let spire = lathe([[0.12, 0], [0.12, 0.3], [0.22, 0.35], [0.05, 0.45], [0.16, 0.6],
                       [0.05, 0.75], [0.13, 0.9], [0.04, 1.05], [0.0, 1.5]], 16, global::GOLD);
    parts.push(spire.move(0, y + 0.1, 0));
    join(parts)
}
