// Dark-fantasy modular environment. All shapes are native GeoMeshy geometry.
// Y up, +Z front, meters. Deterministic variation; no voxel grid.
fn df_stone(i) {
    let colors = [0x544550,0x6c555b,0x52424e,0x73585b,0x65505a];
    hx(colors[abs(i)%colors.len()])
}
fn df_tile(x,z,i) {
    roundbox(0.94,0.24,0.94,0.035,df_stone(i))
      .move(x,0.12,z).named("tile_"+i+"_"+x+"_"+z)
}
fn df_column(x,z,h,id) {
    let p=[];
    p.push(cylinder(0.43,h,6,hx(0x453745)).scale(1.0,1.0,0.86)
      .rotate("y",id*21).move(x,h/2-0.18,z).named("basalt_"+id));
    p.push(cylinder(0.36,h*0.64,6,hx(0x584552)).move(x+0.32,h*0.32-0.18,z+0.10).named("basalt_spur_"+id));
    join(p)
}
fn df_bridge(x,z,n) {
    let p=[];
    for k in 0..n {
        let zz=z+k*0.31;
        p.push(roundbox(1.42,0.14,0.29,0.025,hx(if k%2==0 {0x694534}else{0x80543b}))
          .move(x,0.19,zz).named("bridge_plank_"+k));
        for s in [-1,1] {
            if k%3==0 { p.push(box(0.10,0.48,0.12,hx(0x49313a)).move(x+s*0.66,0.42,zz).named("bridge_post_"+s+"_"+k)); }
        }
    }
    for s in [-1,1] {
        p.push(box(0.12,0.10,n*0.31,hx(0x49313a)).move(x+s*0.66,0.62,z+(n-1)*0.155).named("bridge_rail_"+s));
    }
    join(p)
}
fn df_arch(x,z,side) {
    let p=[];
    p.push(box(0.87,0.22,0.86,hx(0x453645)).move(x,0.29,z).named("arch_foot_"+side));
    for k in 0..5 {
        p.push(roundbox(0.68,0.36,0.66,0.035,df_stone(k+side+7)).move(x,0.53+k*0.37,z).named("arch_block_"+side+"_"+k));
    }
    for k in 0..3 {
        let a=(k+1)*18.0;
        p.push(roundbox(0.70,0.44,0.66,0.035,df_stone(k+4)).rotate("z",-side*a)
          .move(x-side*(1.0-cos(radians(a)))*1.35,2.18+sin(radians(a))*1.10,z).named("arch_voussoir_"+side+"_"+k));
    }
    join(p)
}
fn df_brazier(x,z,id) {
    let p=[];
    p.push(cylinder(0.31,0.13,10,hx(0x433842)).move(x,0.30,z).named("brazier_base_"+id));
    p.push(cylinder(0.17,0.55,10,hx(0x574b57)).move(x,0.60,z).named("brazier_stem_"+id));
    p.push(sphere(0.34,10,6,hx(0x715044)).scale(1.0,0.36,1.0).move(x,0.94,z).named("brazier_bowl_"+id).metallic());
    p.push(sphere(0.22,8,6,hx(0xff8b1f)).scale(1.0,0.65,1.0).move(x,1.05,z).named("ember_"+id).glowing());
    for k in 0..5 {
        let a=radians(k*72);
        p.push(cone(0.075,0.30+(k%3)*0.06,5,hx(if k%2==0 {0xffd26a}else{0xff881f})).rotate("z",k*8-16)
          .move(x+cos(a)*0.11,1.20,z+sin(a)*0.11).named("flame_"+id+"_"+k).glowing());
    }
    join(p)
}
// Lava is a mesh painted by deterministic noise; bright fissures are face colors,
// not an image billboard. Emissive export uses the existing glow flag.
fn df_lava_span(half,n) {
    let v=[];let f=[];let step=2.0*half/n;
    for i in 0..n+1 { for j in 0..n+1 { v.push([-half+i*step,-0.12,-half+j*step]); }}
    for i in 0..n { for j in 0..n {
        let a=i*(n+1)+j;let b=a+n+1;
        f.push([a,a+1,b]);f.push([a+1,b+1,b]);
    }}
    mesh(v,f,hx(0x9b3026)).named("lava")
       .paint_where(|q| abs(sin(q.x*2.2+sin(q.z*1.8)*1.7)+sin(q.z*2.7))<0.19,hx(0xffa52b))
       .paint_where(|q| abs(sin(q.x*2.2+sin(q.z*1.8)*1.7)+sin(q.z*2.7))<0.07,hx(0xffda73))
       .glowing()
}
fn df_lava() { df_lava_span(4.5,64) }
fn df_ruins() {
    let p=[box(9.0,0.65,9.0,hx(0x322735)).move(0,-0.49,0).named("foundation"),df_lava()];
    for i in -2..3 { for j in -2..3 { p.push(df_tile(i,j,(i+3)*5+j+3)); }}
    p.push(df_arch(-1.65,-1.70,-1));p.push(df_arch(1.65,-1.70,1));
    p.push(df_bridge(0.0,2.45,7));p.push(df_brazier(-1.7,1.0,0));p.push(df_brazier(1.7,1.0,1));
    let cols=[[-3.4,-3.0,2.6],[-3.7,0.5,1.6],[-3.3,2.8,2.0],[3.2,-3.5,1.8],[3.7,-0.8,2.3],[3.3,2.9,1.35],[0.0,-3.6,2.1]];
    for i in 0..cols.len() { let c=cols[i]; p.push(df_column(c[0],c[1],c[2],i)); }
    join(p)
}

fn df_island(cx,cz,id) {
    let p=[];
    for i in -2..3 { for j in -2..3 {
        p.push(df_tile(cx+i,cz+j,id*25+(i+2)*5+j+2));
    }}
    p
}
fn df_realms() {
    let p=[box(23.0,0.65,23.0,hx(0x322735)).move(0,-0.49,0).named("realm_foundation"),
           df_lava_span(11.5,100)];
    // Central court, northern volcanic gate, eastern forge and western crypt.
    p+=df_island(0,0,0);p+=df_island(0,-7,1);p+=df_island(7,0,2);p+=df_island(-7,0,3);
    p.push(df_bridge(0,0,8).rotate("y",180).move(0,0,-2.38).named("north_bridge"));
    p.push(df_bridge(0,0,8).rotate("y",90).move(2.38,0,0).named("east_bridge"));
    p.push(df_bridge(0,0,8).rotate("y",-90).move(-2.38,0,0).named("west_bridge"));
    p.push(df_arch(-1.65,-8.7,-1));p.push(df_arch(1.65,-8.7,1));
    for k in 0..4 {
        let a=[[0,0],[0,-7],[7,0],[-7,0]][k];
        p.push(df_brazier(a[0]-1.7,a[1]+1.4,k*2));
        p.push(df_brazier(a[0]+1.7,a[1]+1.4,k*2+1));
    }
    for k in 0..3 {
        let x=-8.4+k*1.4;
        p.push(roundbox(0.85,0.38,1.55,0.035,hx(0x514956)).move(x,0.43,-1.2).named("crypt_tomb_"+k));
        p.push(box(0.64,0.09,1.30,hx(0x746775)).move(x,0.67,-1.2).named("crypt_lid_"+k));
    }
    p.push(box(1.25,0.72,1.1,hx(0x443642)).move(7,0.60,-1.25).named("forge_base"));
    p.push(box(0.78,0.17,0.72,hx(0xf26c28)).move(7,1.04,-1.25).named("forge_fire").glowing());
    for k in 0..6 {
        p.push(df_column(-10.4+k*4.0,3.7,1.3+(k%3)*0.36,100+k));
        p.push(df_column(-10.4+k*4.0,-10.4,1.6+(k%2)*0.5,110+k));
    }
    join(p)
}
