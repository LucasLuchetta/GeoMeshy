// Rhai reference for robot_detail.geo: same parts, tessellation and colors.
const TITLE = "Articulated robot arm";
const STYLE = "toon";
const EXPECT = #{height: [0.9, 1.4]};

fn build() {
    let foot = roundbox(0.64, 0.12, 0.52, 0.025, hx(0x28394b))
        .move(0, 0.06, 0)
        .named("foot");
    let left_finger = capsule(0.035, 0.28, 16, 6, hx(0xd7e0e8))
        .move(0, -0.14, 0).rotate("z", -24).move(-0.085, 1.22, 0)
        .named("left_finger").metallic();
    let right_finger = left_finger.mirror_x().named("right_finger").metallic();
    join([
        foot,
        torus(0.21, 0.018, 32, 8, hx(0xe3aa38)).move(0, 0.13, 0).named("foot_trim").metallic(),
        cylinder(0.17, 0.1, 32, hx(0x536d86)).move(0, -0.05, 0).move(0, 0.17, 0).named("turntable"),
        torus(0.135, 0.026, 28, 8, hx(0xe7b743)).move(0, 0.24, 0).named("base_joint").metallic(),
        capsule(0.09, 0.48, 24, 8, hx(0x4385c6)).move(0, -0.24, 0).move(0, 0.48, 0).named("lower_link").shade_smooth(),
        torus(0.135, 0.03, 28, 8, hx(0xe7b743)).move(0, 0.73, 0).named("shoulder_joint").metallic(),
        capsule(0.075, 0.4, 24, 8, hx(0x579ad6)).move(0, -0.2, 0).move(0, 0.77, 0).named("upper_link").shade_smooth(),
        torus(0.095, 0.022, 28, 8, hx(0xe7b743)).move(0, 0.98, 0).named("wrist_joint").metallic(),
        box(0.19, 0.09, 0.15, hx(0x354d65)).move(0, 1.08, 0).named("gripper_mount"),
        left_finger,
        right_finger,
    ])
}
