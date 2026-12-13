// Generic deformation test: same source geometry, different fields.
const TITLE = "Deformation fields";
const STYLE = "toon";

fn build(){
    let base=box(0.24,1.4,0.24,0x779ab5).move(0,0.7,0).subdivide(3,false);
    let l=lattice([-0.12,0,-0.12],[0.12,1.4,0.12],2,3,2);
    for i in 0..2 {for k in 0..2 {
        l.set_offset(i,1,k,[0.22,0,0]);
        l.set_offset(i,2,k,[0.38,0,0]);
    }}
    let a=base.lattice_deform(l);
    let f=rbf_field([[0,0,0],[0,0.7,0],[0,1.4,0]],[[0,0,0],[0.20,0,0],[0,0,0]],0.45,0.0001);
    let b=base.rbf_deform(f);
    let path=catmull_rom([[0,0,0],[0.1,0.45,0],[0.25,0.95,0],[0.2,1.4,0]],8);
    let s=base.spine_deform(spine_field(path,0,1.4));
    join([base.move(-1.5,0,0).named("original"),
          a.move(-0.5,0,0).named("lattice"),
          b.move(0.5,0,0).named("rbf"),
          s.move(1.5,0,0).named("spine")])
}
