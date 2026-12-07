// A tiny rigid robot arm, with independent materials and a rotating claw.

const TITLE = "Robot arm";
const STYLE = "toon";
const EXPECT = #{ height: [0.8, 1.2] };
const MATERIALS = #{
    base: #{ metallic: 0.7, roughness: 0.3 },
    arm: #{ metallic: 0.4, roughness: 0.45 },
    claw: #{ metallic: 0.8, roughness: 0.2 },
};
const RIG = #{
    joints: #{
        arm: #{ parent: "base", pivot: [0, 0.2, 0] },
        claw: #{ parent: "arm", pivot: [0, 0.8, 0] },
    },
    animations: [#{ name: "wave", tracks: [
        #{ part: "claw", axis: [0, 0, 1], keys: [[0, 0], [0.5, 40], [1, 0]] },
    ] }],
};

fn build() {
    join([
        box(0.6, 0.2, 0.5).move(0, 0.1, 0).named("base"),
        box(0.2, 0.6, 0.2, hx(0x4D80CC)).move(0, 0.5, 0).named("arm"),
        box(0.35, 0.2, 0.2, hx(0xCCA633)).move(0, 0.9, 0).named("claw"),
    ])
}

fn build_lods() {
    #{ "1": join([
        box(0.6, 0.2, 0.5).move(0, 0.1, 0).named("base"),
        box(0.25, 0.8, 0.2).move(0, 0.6, 0).named("arm"),
    ]) }
}

fn build_collision() {
    box(0.6, 1, 0.5).move(0, 0.5, 0).named("collision")
}
