// EMBER SCOUT - stylized game character, procedural geometry, no external assets.
// GeoMeshy main API. Y up, +Z front, meters. Static relaxed pose for cinema.
// Target budget: 8,000 triangles (measure the actual build; not a guarantee).
const TITLE = "Ember Scout - Toon Low Poly";
const STYLE = "toon";
const VIEWS = ["front", "side", "back", "three_quarter", "game"];
const EXPECT = #{height:[1.72,2.05]};
const NOTES = ["Stylized relaxed-pose scout", "Separate clothing, hair, face and equipment", "Target 8000 triangles; static mesh"];
const TEAL = 0x316C71;
const TEAL_D = 0x20484F;
const TEAL_L = 0x519092;
const INK = 0x242B3A;
const LEATHER = 0x47332F;
const LEATHER_L = 0x785043;
const GOLD = 0xDBAA62;
const SCARF = 0xB24D32;
const SCARF_L = 0xD76F42;
const SKIN = 0xDDA17D;
const HAIR = 0x402B2B;
const HAIR_L = 0x624137;
const EYE = 0x28202A;

// Closed elliptical ring mesh. Each row: [center x,y,z, radius x,z].
// The cross sections are intentionally sparse; extra rings are placed at folds.
fn es_form(name, rings, n, color) {
    let v=[]; let f=[];
    for r in rings {
        for i in 0..n {
            let a=6.28318530718*i/n;
            v.push([r[0]+r[3]*cos(a),r[1],r[2]+r[4]*sin(a)]);
        }
    }
    let count=rings.len();
    for j in 0..(count-1) {
        for i in 0..n {
            let a=j*n+i; let b=j*n+(i+1)%n;
            let c=a+n; let d=b+n;
            f.push([a,c,b]); f.push([b,c,d]);
        }
    }
    let lo=v.len(); let r=rings[0]; v.push([r[0],r[1],r[2]]);
    let hi=v.len(); let r=rings[count-1]; v.push([r[0],r[1],r[2]]);
    for i in 0..n {
        f.push([lo,i,(i+1)%n]);
        f.push([hi,(count-1)*n+(i+1)%n,(count-1)*n+i]);
    }
    mesh(v,f,color).outward().named(name)
}
fn es_ball(name,x,y,z,rx,ry,rz,color) {
    sphere(1,12,8,color).scale(rx,ry,rz).move(x,y,z).shade_smooth().named(name)
}
fn es_lock(name,pts,w,d,color) {
    let g=catmull_rom(pts,5);
    hair_lock(g,#{width:w,depth:d,samples:8,sides:6,tip_scale:0.035,color:color}).shade_smooth().named(name)
}
// Closed tapered scarf tail with folds, not a zero-thickness plane.
fn es_tail() {
    let v=[[-0.10,1.40,-0.15],[0.04,1.40,-0.16],[-0.15,1.25,-0.20],[0.06,1.25,-0.23],[-0.27,1.04,-0.24],[-0.06,1.06,-0.27],[-0.31,0.92,-0.23],[-0.14,0.96,-0.28]];
    let count=v.len();
    for i in 0..count { let q=v[i]; v.push([q[0],q[1],q[2]-0.025]); }
    let f=[];
    for j in 0..3 { let a=j*2; let b=a+1; let c=a+2; let d=a+3; f.push([a,b,c]);f.push([b,d,c]); f.push([a+8,c+8,b+8]);f.push([b+8,c+8,d+8]); }
    let edge=[0,1,3,5,7,6,4,2];
    for i in 0..8 { let a=edge[i]; let b=edge[(i+1)%8]; f.push([a,a+8,b]); f.push([b,a+8,b+8]); }
    mesh(v,f,global::SCARF).outward().named("scarf_tail")
}
fn es_leg(s,tag) {
    let x=s*0.135;
    let p=[];
    p.push(es_form("trousers_"+tag,[[x,0.30,0,0.071,0.075],[x,0.39,-0.012,0.092,0.085],[x,0.51,0.013,0.088,0.092],[x,0.65,0.00,0.114,0.108],[s*0.125,0.84,0,0.124,0.118],[s*0.106,0.92,0,0.122,0.119]],10,global::INK));
    p.push(es_form("boot_"+tag,[[x,0.035,0.049,0.110,0.175],[x,0.075,0.049,0.112,0.177],[x,0.13,0.043,0.100,0.158],[x,0.21,0.005,0.081,0.096],[x,0.34,-0.005,0.098,0.096]],10,global::LEATHER));
    p.push(es_form("sole_"+tag,[[x,0.00,0.05,0.111,0.178],[x,0.035,0.05,0.115,0.18]],10,global::INK));
    p.push(es_form("boot_cuff_"+tag,[[x,0.30,-0.005,0.103,0.103],[x,0.36,-0.005,0.104,0.103]],10,global::LEATHER_L));
    p.push(roundbox(0.063,0.045,0.022,0.008,global::GOLD).move(x,0.325,0.10).named("boot_buckle_"+tag));
    join(p)
}
fn es_arm(s,tag) {
    let p=[];
    p.push(es_form("sleeve_"+tag,[[s*0.46,0.94,0.015,0.063,0.065],[s*0.425,1.04,0.010,0.078,0.076],[s*0.367,1.14,0,0.086,0.083],[s*0.30,1.26,0,0.112,0.096],[s*0.245,1.36,0,0.109,0.105],[s*0.225,1.40,0,0.077,0.078]],10,global::TEAL));
    p.push(es_form("bracer_"+tag,[[s*0.47,0.90,0.015,0.061,0.067],[s*0.45,0.96,0.015,0.071,0.074],[s*0.413,1.04,0.01,0.083,0.081],[s*0.405,1.06,0.01,0.081,0.079]],10,global::LEATHER));
    p.push(es_form("bracer_trim_"+tag,[[s*0.417,1.02,0.01,0.085,0.083],[s*0.409,1.055,0.01,0.086,0.083]],10,global::GOLD));
    p.push(es_ball("glove_"+tag,s*0.50,0.86,0.02,0.067,0.091,0.044,global::LEATHER_L).rotate("z",0));
    p.push(es_ball("thumb_"+tag,s*0.453,0.86,0.052,0.025,0.048,0.027,global::LEATHER_L));
    join(p)
}
fn build() {
    let p=[];
    // Tailored jacket with shoulder/waist/hem shaping and a split-colored lower layer.
    p.push(es_form("jacket",[[0,0.84,0,0.223,0.137],[0,0.89,0,0.229,0.141],[0,1.00,0,0.174,0.122],[0,1.12,0,0.188,0.132],[0,1.26,0,0.235,0.142],[0,1.35,0,0.24,0.134],[0,1.40,0,0.139,0.10]],12,global::TEAL));
    p.push(es_form("hem",[[0,0.83,0,0.224,0.139],[0,0.875,0,0.23,0.144]],12,global::TEAL_D));
    p.push(es_form("belt",[[0,0.97,0,0.194,0.136],[0,1.035,0,0.184,0.133]],12,global::LEATHER));
    p.push(roundbox(0.098,0.075,0.035,0.012,global::GOLD).move(0,1.002,0.145).named("belt_buckle"));
    p.push(roundbox(0.049,0.035,0.038,0.005,global::LEATHER).move(0,1.002,0.16).named("buckle_inset"));
    p.push(roundbox(0.13,0.14,0.10,0.025,global::LEATHER_L).move(0.20,0.94,-0.05).named("utility_pouch"));
    p.push(roundbox(0.125,0.045,0.11,0.012,global::LEATHER).move(0.20,0.99,-0.05).named("pouch_flap"));
    // Diagonal leather harness follows the curved chest front.
    p.push(mesh([[-0.19,1.35,0.109],[-0.13,1.38,0.115],[0.16,1.06,0.128],[0.12,1.025,0.13],[-0.19,1.35,0.132],[-0.13,1.38,0.138],[0.16,1.06,0.151],[0.12,1.025,0.153]],[[0,1,2],[0,2,3],[4,6,5],[4,7,6],[0,4,5],[0,5,1],[1,5,6],[1,6,2],[2,6,7],[2,7,3],[3,7,4],[3,4,0]],global::LEATHER).outward().named("chest_harness"));
    p.push(roundbox(0.062,0.047,0.024,0.007,global::GOLD).rotate("z",-42).move(-0.065,1.25,0.153).named("harness_buckle"));
    p.push(es_leg(-1,"L")); p.push(es_leg(1,"R"));
    p.push(es_arm(-1,"L").move(0.225,-1.36,0).rotate("z",18).move(-0.225,1.36,0));
    p.push(es_arm(1,"R").move(-0.225,-1.36,0).rotate("z",-18).move(0.225,1.36,0));
    // Oversized head, tapered jaw and planar cheeks, face stays visible above scarf.
    p.push(es_form("neck",[[0,1.33,0,0.063,0.059],[0,1.49,0,0.073,0.064]],10,global::SKIN));
    p.push(es_form("head",[[0,1.445,0.020,0.058,0.064],[0,1.49,0.022,0.112,0.100],[0,1.56,0.010,0.153,0.128],[0,1.65,0.000,0.174,0.144],[0,1.73,-0.008,0.164,0.145],[0,1.80,-0.014,0.120,0.120],[0,1.83,-0.014,0.036,0.044]],16,global::SKIN).shade_smooth());
    for s in [-1,1] {
        let tag=if s<0 {"L"}else{"R"};
        p.push(es_ball("ear_"+tag,s*0.169,1.605,0.006,0.028,0.050,0.029,global::SKIN));
        p.push(es_ball("eye_outline_"+tag,s*0.072,1.655,0.126,0.047,0.034,0.024,global::HAIR));
        p.push(es_ball("eye_white_"+tag,s*0.072,1.654,0.142,0.040,0.027,0.018,0xF8E8D6));
        p.push(es_ball("iris_"+tag,s*0.071,1.652,0.157,0.018,0.024,0.009,0x617D68));
        p.push(es_ball("pupil_"+tag,s*0.071,1.652,0.164,0.010,0.017,0.005,global::EYE));
        p.push(es_ball("eye_glint_"+tag,s*0.071-0.005,1.661,0.169,0.004,0.005,0.003,0xFFF6E5));
        p.push(roundbox(0.073,0.014,0.016,0.006,global::HAIR).rotate("z",s*9).move(s*0.073,1.705,0.132).named("brow_"+tag));
    }
    p.push(es_ball("nose",0,1.609,0.139,0.024,0.030,0.028,global::SKIN));
    // Scarf wraps the lower face and neck; second layer gives a readable fold.
    p.push(es_form("scarf_wrap",[[0,1.36,0,0.144,0.112],[0,1.39,0.01,0.152,0.128],[0,1.44,0.022,0.138,0.137],[0,1.49,0.030,0.126,0.129],[0,1.525,0.035,0.131,0.114]],14,global::SCARF).shade_smooth());
    p.push(es_form("scarf_fold",[[0,1.403,0.016,0.151,0.133],[0,1.428,0.023,0.151,0.142],[0,1.452,0.025,0.14,0.14]],14,global::SCARF_L));
    p.push(es_tail());
    // Hair cap sits back from the eyes. Native tapered locks build the silhouette.
    p.push(es_form("hair_cap",[[0,1.585,-0.055,0.165,0.087],[0,1.68,-0.054,0.180,0.119],[0,1.76,-0.029,0.176,0.146],[0,1.83,-0.019,0.128,0.118],[0,1.875,-0.020,0.045,0.058]],14,global::HAIR).shade_smooth());
    p.push(es_lock("fringe_main",[[-0.115,1.81,0.071],[-0.052,1.83,0.129],[0.027,1.785,0.164],[0.108,1.706,0.149]],0.123,0.062,global::HAIR_L));
    p.push(es_lock("fringe_left",[[-0.111,1.83,0.055],[-0.126,1.775,0.115],[-0.147,1.693,0.11],[-0.155,1.625,0.062]],0.083,0.055,global::HAIR));
    p.push(es_lock("fringe_right",[[0.008,1.85,0.065],[0.085,1.825,0.107],[0.143,1.752,0.11],[0.171,1.667,0.035]],0.105,0.058,global::HAIR));
    p.push(es_lock("crown_sweep",[[-0.123,1.79,-0.025],[-0.07,1.872,0.013],[0.038,1.888,-0.012],[0.14,1.838,-0.065]],0.125,0.065,global::HAIR_L));
    p.push(es_lock("back_lock_L",[[-0.087,1.81,-0.10],[-0.145,1.72,-0.15],[-0.142,1.63,-0.112],[-0.11,1.58,-0.07]],0.087,0.05,global::HAIR));
    p.push(es_lock("back_lock_R",[[0.075,1.82,-0.10],[0.133,1.74,-0.15],[0.155,1.65,-0.11],[0.14,1.59,-0.07]],0.095,0.053,global::HAIR_L));
    join(p)
}
