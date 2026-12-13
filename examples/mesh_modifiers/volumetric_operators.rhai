// Same source mesh, different approximate volumetric operations.
const TITLE = "Volumetric mesh operators";
const STYLE = "toon";
fn build(){
    let a=box(0.65,0.65,0.65,0x8197a8);
    let b=icosphere(0.43,2,0x8197a8).move(0.33,0.12,0.08);
    let opt=#{res:0.045,color:0x8197a8,max_triangles:80000};
    let u=a.mesh_smooth_union(b,0.09,opt).move(-1.4,0.5,0).named("smooth_union");
    let c=a.mesh_difference(b,opt).move(0,0.5,0).named("difference");
    let i=a.mesh_intersection(b,opt).move(1.4,0.5,0).named("intersection");
    join([u,c,i])
}
