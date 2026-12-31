//! Guides shipped inside the engine, for agents that have the program but not the repository.

/// Name, what it teaches, text.
pub const GUIDES: &[(&str, &str, &str)] = &[
    ("quick", "one page: the most used functions in a script that runs, and what usually goes wrong", include_str!("../../../docs/quick-reference.md")),
    ("character", "a 3D character from any reference: measure, choose a technique, compare, correct", include_str!("../../../docs/character-from-reference.md")),
    ("lesson", "the small complete character script that the character guide explains", include_str!("../../../examples/from_reference/lesson.rhai")),
    ("likeness", "compare a model with its reference picture at the same scale", include_str!("../../../docs/likeness.md")),
    ("human", "the human base: shapes, pose, hands, faces, clothes, movement", include_str!("../../../docs/human.md")),
    ("sewing", "clothes from flat patterns", include_str!("../../../docs/sewing.md")),
    ("stage", "finished anime pictures and trailers", include_str!("../../../docs/stage.md")),
    ("scene", "a picture rebuilt as a full lit scene", include_str!("../../../docs/scene.md")),
    ("assets", "props with named materials for game engines", include_str!("../../../docs/game-assets.md")),
];

/// Text of a guide; an empty name lists them.
pub fn guide(name: &str) -> Result<String, String> {
    let list = || GUIDES.iter().map(|g| format!("{:<10} {}", g.0, g.1)).collect::<Vec<_>>().join("\n");
    match GUIDES.iter().find(|g| g.0 == name.trim()) {
        Some(g) => Ok(g.2.into()),
        None if name.trim().is_empty() => Ok(list() + "\n"),
        None => Err(format!("no guide \"{name}\"; choose one:\n{}", list())),
    }
}
