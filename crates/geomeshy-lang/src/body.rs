//! The body a model starts from, without waiting for its clothes.

use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

use geomeshy_core::Vec3;
use geomeshy_human::{Human, Shell};
use geomeshy_mesh::Mesh;

enum Wish {
    Asked,
    Got(Box<Human>),
}
thread_local! {
    static WISH: RefCell<Option<Wish>> = const { RefCell::new(None) };
}

/// Called with every body a script makes. `true` stops the script.
pub(crate) fn seen(h: &Human) -> bool {
    WISH.with_borrow_mut(|w| match w {
        None => false,
        Some(Wish::Got(_)) => true,
        Some(ask) => {
            *ask = Wish::Got(Box::new(h.clone()));
            true
        }
    })
}

/// First `human(...)` of a model, posed, in a plain suit from the neck to the wrists. The script
/// runs only up to that call, so it takes a moment even when the clothes take half a minute.
pub fn load_body(path: &Path, limit: Option<Duration>) -> Result<Mesh, String> {
    WISH.set(Some(Wish::Asked));
    let ran = crate::load_model_limited(path, limit);
    match (WISH.take(), ran) {
        (Some(Wish::Got(h)), _) => dressed(&h),
        (_, Err(e)) => Err(e),
        _ => Err("the model does not use the human base".into()),
    }
}

fn dressed(h: &Human) -> Result<Mesh, String> {
    let (skin, suit) = ([0.72, 0.70, 0.68], [0.24, 0.27, 0.32]);
    let (neck, wrist, elbow) = (h.joint("neck_01", true)?, h.joint("hand_l", true)?, h.joint("lowerarm_l", true)?);
    let arm = (wrist - elbow).normalize();
    // Above zero under the suit.
    let covered = |p: Vec3, region: &'static str| {
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        match region {
            "head" | "torso" => neck.y + 0.01 - p.y,
            r if r.starts_with("hand") || r.starts_with("arm") => (wrist - q).dot(arm) - 0.02,
            _ => 1.0,
        }
    };
    // Both are the skin itself: a thicker suit would show a wider silhouette than what was asked for.
    let look = |color| Shell { thickness: 0.0, smooth: 0, color };
    let flat = |_: Vec3, _: &'static str| Ok::<f64, String>(0.0);
    let cloth = h.garment(|p, r| Ok::<f64, String>(covered(p, r)), flat, &look(suit))?;
    let bare = h.garment(|p, r| Ok::<f64, String>(-covered(p, r)), flat, &look(skin))?;
    let eyes = h.mesh(skin).layer("eyes").unwrap_or_default();
    Ok(Mesh::join([&bare.named("body"), &eyes.named("eyes"), &cloth.named("suit")]))
}
