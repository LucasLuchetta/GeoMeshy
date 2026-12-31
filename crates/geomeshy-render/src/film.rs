//! Shots of `const FILM`: which clip plays, and how the stage changes meanwhile.
use crate::{stage::Stage, Image};
use serde_json::{json, Value};

/// One continuous take.
pub struct Shot {
    pub clip: String,
    /// Second of the clip where the shot starts.
    pub at: f64,
    pub seconds: f64,
    /// Speed of the clip; the stage keeps real time.
    pub speed: f64,
    fade: [f64; 2],
    ease: bool,
    stage: Value,
    end: Value,
}

pub struct Film {
    pub fps: f64,
    /// Degrees of a full turn that the shutter stays open, 0 to 360. Film cameras use 180; 0 is sharp.
    pub shutter: f64,
    /// Moments drawn while it is open.
    pub moments: usize,
    pub shots: Vec<Shot>,
}

/// What a frame needs.
pub struct Frame<'a> {
    pub shot: &'a Shot,
    /// Second of the clip.
    pub at: f64,
    pub stage: Stage,
    /// Brightness, below 1 while fading.
    pub light: f64,
}

/// `over` on top of `base`, map by map.
fn laid(base: &Value, over: &Value) -> Value {
    match (base, over) {
        (Value::Object(a), Value::Object(b)) => {
            let mut out = a.clone();
            for (k, v) in b {
                let v = out.get(k).map_or_else(|| v.clone(), |old| laid(old, v));
                out.insert(k.clone(), v);
            }
            Value::Object(out)
        }
        _ => over.clone(),
    }
}

/// Numbers move from `a` to `b`; everything else stays as in `a`. Lists match by position.
fn between(a: &Value, b: &Value, t: f64) -> Value {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            Value::Object(x.iter().map(|(k, v)| (k.clone(), y.get(k).map_or_else(|| v.clone(), |w| between(v, w, t)))).collect())
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            Value::Array(x.iter().zip(y).map(|(v, w)| between(v, w, t)).collect())
        }
        (Value::Number(x), Value::Number(y)) if x != y => {
            let (x, y) = (x.as_f64().unwrap_or(0.0), y.as_f64().unwrap_or(0.0));
            json!(x + (y - x) * t)
        }
        _ => a.clone(),
    }
}

impl Film {
    /// `film` is `const FILM`, `stage` is `const STAGE`.
    pub fn parse(film: &Value, stage: &Value) -> Result<Film, String> {
        let known = |v: &Value, name: &str, keys: &[&str]| -> Result<(), String> {
            let m = v.as_object().ok_or(format!("{name} must be a map"))?;
            match m.keys().find(|k| !keys.contains(&k.as_str())) {
                Some(k) => Err(format!("{name}: unknown key \"{k}\"; use {}", keys.join(", "))),
                None => Ok(()),
            }
        };
        known(film, "FILM", &["fps", "shots", "shutter", "moments"])?;
        let fps = film.get("fps").map_or(Some(24.0), Value::as_f64).filter(|x| (1.0..=60.0).contains(x)).ok_or("FILM.fps must be from 1 to 60")?;
        let shutter = film.get("shutter").map_or(Some(0.0), Value::as_f64).filter(|x| (0.0..=360.0).contains(x)).ok_or("FILM.shutter must be from 0 to 360 degrees; 180 is usual, 0 is sharp")?;
        let moments = film.get("moments").map_or(Some(8), Value::as_u64).filter(|x| (2..=64).contains(x)).ok_or("FILM.moments must be a whole number from 2 to 64")? as usize;
        let list = film.get("shots").and_then(Value::as_array).filter(|a| !a.is_empty()).ok_or("FILM.shots must be a list of shots")?;
        let mut shots = Vec::new();
        for (i, v) in list.iter().enumerate() {
            let name = format!("FILM.shots[{i}]");
            known(v, &name, &["clip", "at", "seconds", "speed", "fade", "ease", "stage", "end"])?;
            let num = |k: &str, d: f64| v.get(k).map_or(Some(d), Value::as_f64).filter(|x| x.is_finite()).ok_or(format!("{name}.{k} must be a number"));
            let empty = json!({});
            let first = laid(stage, v.get("stage").unwrap_or(&empty));
            let last = laid(&first, v.get("end").unwrap_or(&empty));
            let fade = v.get("fade").and_then(Value::as_array).map_or([0.0; 2], |a| [0, 1].map(|k| a.get(k).and_then(Value::as_f64).unwrap_or(0.0)));
            let shot = Shot {
                clip: v.get("clip").and_then(Value::as_str).ok_or(format!("{name} needs a clip name"))?.to_string(),
                at: num("at", 0.0)?,
                seconds: num("seconds", 2.0)?,
                speed: num("speed", 1.0)?,
                fade,
                ease: v.get("ease").and_then(Value::as_bool).unwrap_or(false),
                stage: first,
                end: last,
            };
            if !(0.02..=120.0).contains(&shot.seconds) {
                return Err(format!("{name}.seconds must be from 0.02 to 120"));
            }
            for s in [&shot.stage, &shot.end] {
                Stage::parse(s).map_err(|e| format!("{name}: {e}"))?;
            }
            shots.push(shot);
        }
        Ok(Film { fps, shutter, moments, shots })
    }

    pub fn seconds(&self) -> f64 {
        self.shots.iter().map(|s| s.seconds).sum()
    }

    /// Seconds to draw and [`blend`] for the picture at `time`: one, or several while the
    /// shutter is open. They never reach into the next shot.
    pub fn exposure(&self, time: f64) -> Vec<f64> {
        let open = self.shutter / 360.0 / self.fps;
        if open <= 0.0 {
            return vec![time];
        }
        let mut end = 0.0;
        for s in &self.shots {
            end += s.seconds;
            if time < end - 1e-9 {
                break;
            }
        }
        (0..self.moments).map(|k| (time + open * (k as f64 + 0.5) / self.moments as f64).min(end - 1e-6).max(time.min(end))).collect()
    }

    /// The frame at a second of the film.
    pub fn frame(&self, time: f64) -> Result<Frame<'_>, String> {
        let mut start = 0.0;
        let last = self.shots.len() - 1;
        for (i, shot) in self.shots.iter().enumerate() {
            let local = time - start;
            if local < shot.seconds - 1e-9 || i == last {
                let local = local.clamp(0.0, shot.seconds);
                let t = local / shot.seconds;
                let mut v = between(&shot.stage, &shot.end, if shot.ease { t * t * (3.0 - 2.0 * t) } else { t });
                if shot.stage.get("time").is_none() {
                    v["time"] = json!(time);
                }
                let ramp = |s: f64, x: f64| if s > 0.0 { (x / s).clamp(0.0, 1.0) } else { 1.0 };
                return Ok(Frame {
                    shot,
                    at: shot.at + local * shot.speed,
                    stage: Stage::parse(&v)?,
                    light: ramp(shot.fade[0], local) * ramp(shot.fade[1], shot.seconds - local),
                });
            }
            start += shot.seconds;
        }
        unreachable!("the last shot takes what is left")
    }
}

/// Mean of pictures of the same size as light adds up, one at a time to keep memory small.
pub fn blend(count: usize, mut draw: impl FnMut(usize) -> Result<Image, String>) -> Result<Image, String> {
    let mut sum = draw(0)?;
    if count < 2 {
        return Ok(sum);
    }
    let light = |x: f64| if x > 0.04045 { ((x + 0.055) / 1.055).powf(2.4) } else { x / 12.92 };
    sum.px.iter_mut().flatten().for_each(|x| *x = light(x.clamp(0.0, 1.0)));
    for k in 1..count {
        let im = draw(k)?;
        if (im.w, im.h) != (sum.w, sum.h) {
            return Err("film: moments of one frame need the same size".into());
        }
        sum.px.iter_mut().flatten().zip(im.px.iter().flatten()).for_each(|(s, x)| *s += light(x.clamp(0.0, 1.0)));
    }
    sum.px.iter_mut().flatten().for_each(|s| {
        let x = *s / count as f64;
        *s = if x > 0.0031308 { 1.055 * x.powf(1.0 / 2.4) - 0.055 } else { x * 12.92 };
    });
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shutter_opens_inside_the_shot_and_light_adds_up() {
        let film = |more: Value| {
            let mut v = json!({ "fps": 10, "shots": [{ "clip": "a", "seconds": 1 }, { "clip": "b", "seconds": 1 }] });
            more.as_object().unwrap().iter().for_each(|(k, x)| v[k] = x.clone());
            Film::parse(&v, &json!({}))
        };
        assert_eq!(film(json!({})).unwrap().exposure(0.3), [0.3]);
        let f = film(json!({ "shutter": 180, "moments": 4 })).unwrap();
        let t = f.exposure(0.3);
        assert!(t.len() == 4 && t[0] > 0.3 && t[3] < 0.35 && t.windows(2).all(|w| w[0] < w[1]), "{t:?}");
        // The cut stays a cut, also with the shutter open over it.
        assert!(f.exposure(0.98).iter().all(|&t| f.frame(t).unwrap().shot.clip == "a"));
        assert!(f.exposure(1.0).iter().all(|&t| f.frame(t).unwrap().shot.clip == "b"));
        assert!(film(json!({ "shutter": 400 })).err().unwrap().contains("shutter") && film(json!({ "moments": 1 })).is_err());
        // Half of the time white is 50% of the light, brighter than the middle of the numbers.
        let im = blend(2, |k| Ok(Image::new(2, 2, [k as f64; 3]))).unwrap();
        assert!((im.px[0][0] - 0.735).abs() < 0.002, "{:?}", im.px[0]);
    }

    #[test]
    fn shots_follow_each_other_and_move_the_stage() {
        let stage = json!({ "camera": { "from": [0, 1, 4], "fov": 30 } });
        let film = json!({ "fps": 10, "shots": [
            { "clip": "a", "seconds": 1 },
            { "clip": "b", "at": 0.5, "seconds": 2, "speed": 0.5, "fade": [0, 1], "end": { "camera": { "fov": 50 } } },
        ] });
        let f = Film::parse(&film, &stage).unwrap();
        assert_eq!(f.seconds(), 3.0);
        assert_eq!(f.frame(0.9).unwrap().shot.clip, "a");
        let q = f.frame(2.0).unwrap();
        assert_eq!((q.shot.clip.as_str(), q.at, q.light), ("b", 1.0, 1.0));
        assert_eq!(between(&q.shot.stage, &q.shot.end, 0.5)["camera"]["fov"], 40.0);
        assert!((f.frame(2.5).unwrap().light - 0.5).abs() < 1e-9);
        assert!(f.frame(9.0).unwrap().light < 1e-9);
    }

    #[test]
    fn mistakes_name_the_shot() {
        let bad = |v: Value| Film::parse(&v, &json!({})).err().expect("must fail");
        assert!(bad(json!({ "shots": [] })).contains("shots"));
        assert!(bad(json!({ "shots": [{ "clip": "a", "zoom": 1 }] })).contains("shots[0]: unknown key"));
        assert!(bad(json!({ "shots": [{ "clip": "a", "stage": { "camera": { "fov": 1 } } }] })).contains("fov"));
    }
}
