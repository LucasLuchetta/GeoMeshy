// Compare two simple procedural base mesh budgets on a round form.
// This is a generic operator study, not a finished character.
const TITLE = "Level zero - shape budget study";
const STYLE = "toon";
fn build(){
    let source=icosphere(0.3,3,0x999999).named("source");
    let a=source.build_base_mesh(#{target_triangles:400,samples:1024});
    let b=source.build_base_mesh(#{target_triangles:800,samples:1024});
    join([source.move(-0.8,0.4,0),a.mesh.named("base_400").move(0,0.4,0),
        b.mesh.named("base_800").move(0.8,0.4,0)])
}
