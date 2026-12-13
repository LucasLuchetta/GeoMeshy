// Controlled hole repair and contact diagnostics; no external geometry.
const TITLE = "Mesh repair and intersection diagnostics";
const STYLE = "toon";
fn build(){
    let source=box(0.58,0.58,0.58,0x879dae);
    let ids=source.face_indices_facing([0,1,0],1);
    let damaged=source.excise_faces(ids);
    let report=damaged.fill_small_holes(#{max_perimeter:2.4,max_vertices:8,planarity:0.00001,color:0x8bb991});
    let overlapping=source+box(0.46,0.46,0.46,0x997f68).move(0.23,0.14,0.16);
    let diagnostic=overlapping.intersection_preview(0.000000001,1000);
    join([damaged.move(-0.85,0.3,0).named("open_hole"),
        report.mesh.move(0,0.3,0),
        diagnostic.move(0.85,0.3,0).named("contact_diagnostic")])
}
