//! Contact sheet of one category: `cargo run -p geomeshy-materials --example sheet -- Metal out.png [finish]`
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let list = geomeshy_materials::search("", Some(&a[1]), Some(a.get(3).map_or("plain", |s| s)));
    println!("{}", list.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join(", "));
    std::fs::write(&a[2], geomeshy_materials::sheet(&list, 8, 200)).unwrap();
}
