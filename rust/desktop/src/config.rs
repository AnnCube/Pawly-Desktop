use super::*;
use std::{
    fs,
    path::{Path, PathBuf},
};
pub fn string<'a>(s: &'a Value, k: &str, d: &'a str) -> &'a str {
    s[k].as_str().unwrap_or(d)
}
pub fn num(s: &Value, k: &str, d: f64) -> f64 {
    s[k].as_f64().unwrap_or(d)
}
pub fn yes(s: &Value, k: &str) -> bool {
    s[k] == true
}
pub fn index(options: &[&str], v: &Value) -> i32 {
    options.iter().position(|k| v == *k).unwrap_or(0) as i32
}
pub fn uid() -> String {
    let id = format!(
        "{:032X}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    format!(
        "{}-{}-{}-{}-{}",
        &id[..8],
        &id[8..12],
        &id[12..16],
        &id[16..20],
        &id[20..]
    )
}
pub fn read(p: &Path) -> Result<Value, String> {
    let t = fs::read_to_string(p).map_err(|e| e.to_string())?;
    serde_json::from_str(t.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("{} {e}", p.display()))
}
pub fn write(p: &Path, value: &Value) -> std::io::Result<()> {
    let tmp = p.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    fs::rename(tmp, p)
}
pub struct Config {
    pub dir: PathBuf,
    pub cfg: Value,
    pub styles: Vec<Value>,
    pub base: usize,
    pub langs: Vec<Value>,
    pub err: String,
    pub dirty: bool,
    pub locale: String,
}
impl Config {
    pub fn load(dir: PathBuf) -> Result<Self, String> {
        let mut cfg = json!({"selected":"midnight","language":"","look":"yarn","toy":"yarn","pointerShape":"dot","enabled":true,"hidePointer":true,"showDot":true,"hideTyping":true,"naps":true,"sounds":true,"size":72,"opacity":1,"soundVolume":0.5});
        let p = dir.join("settings.json");
        if p.try_exists().map_err(|e| e.to_string())? {
            let v = read(&p)?;
            cfg.as_object_mut()
                .unwrap()
                .extend(v.as_object().ok_or("Invalid settings.json")?.clone())
        }
        let mut styles: Vec<Value> = serde_json::from_str(
            include_str!("../assets/styles.json").trim_start_matches('\u{feff}'),
        )
        .unwrap();
        let base = styles.len();
        let p = dir.join("styles.json");
        if p.try_exists().map_err(|e| e.to_string())? {
            for v in read(&p)?.as_array().ok_or("Invalid styles.json")? {
                if !v["id"].is_string() {
                    return Err("Invalid style ID".into());
                }
                styles.push(v.clone())
            }
        }
        let mut langs: Vec<Value> = [
            include_str!("../../../Languages/en.json"),
            include_str!("../../../Languages/zh-Hans.json"),
            include_str!("../../../Languages/ja.json"),
            include_str!("../../../Languages/fr.json"),
            include_str!("../../../Languages/es.json"),
        ]
        .into_iter()
        .map(|t| serde_json::from_str(t).unwrap())
        .collect();
        let labels: Value = serde_json::from_str(include_str!("../assets/ui.json")).unwrap();
        for (key, translations) in labels.as_object().unwrap() {
            for (i, lang) in langs.iter_mut().enumerate() {
                lang["texts"][key] = translations[i].clone();
            }
        }
        for entry in fs::read_dir(dir.join("Languages"))
            .into_iter()
            .flatten()
            .flatten()
        {
            if let Ok(mut v) = read(&entry.path()) {
                if valid_lang(&v) {
                    v["code"] = format!("added/{}", entry.file_name().to_string_lossy()).into();
                    langs.push(v)
                }
            }
        }
        Ok(Self {
            dir,
            cfg,
            styles,
            base,
            langs,
            dirty: false,
            err: String::new(),
            locale: sys_locale::get_locale().unwrap_or_default(),
        })
    }
    pub fn lang(&self) -> usize {
        let code = string(&self.cfg, "language", "");
        let c = if code.is_empty() { &self.locale } else { code };
        self.langs
            .iter()
            .position(|v| v["code"] == c)
            .or_else(|| {
                self.langs.iter().position(|v| {
                    string(v, "code", "").split('-').next() == c.split(['-', '_']).next()
                })
            })
            .unwrap_or_default()
    }
    pub fn l(&self, k: &str) -> String {
        string(
            &self.langs[self.lang()]["texts"],
            k,
            string(&self.langs[0]["texts"], k, k),
        )
        // User-imported translation packs may still contain the old name.
        .replace("Cat Cursor", "Pawly")
    }
    pub fn selected(&self) -> usize {
        self.styles
            .iter()
            .position(|v| v["id"] == self.cfg["selected"])
            .unwrap_or_default()
    }
    pub fn name(&self, i: usize) -> String {
        if i < self.base {
            self.l(&format!("style.{}", string(&self.styles[i], "id", "")))
        } else {
            string(&self.styles[i], "name", "").into()
        }
    }
    pub fn duplicate(&mut self, mut style: Value) {
        style["id"] = uid().into();
        self.cfg["selected"] = style["id"].clone();
        self.styles.push(style);
        self.dirty = true
    }
    pub fn save(&mut self) {
        if !self.dirty {
            return;
        }
        match write(
            &self.dir.join("styles.json"),
            &json!(self.styles[self.base..]),
        )
        .and_then(|_| write(&self.dir.join("settings.json"), &self.cfg))
        {
            Ok(()) => self.dirty = false,
            Err(e) => self.err = e.to_string(),
        }
    }
}
pub fn valid_lang(v: &Value) -> bool {
    v["language"].as_str().is_some_and(|s| !s.trim().is_empty())
        && v["texts"].as_object().is_some_and(|m| !m.is_empty())
}
pub fn texture(ctx: &egui::Context, p: image::RgbaImage) -> egui::TextureHandle {
    ctx.load_texture(
        "asset",
        egui::ColorImage::from_rgba_unmultiplied([p.width() as _, p.height() as _], p.as_raw()),
        Default::default(),
    )
}
pub fn pointer(cfg: &Value) -> (image::RgbaImage, (u32, u32)) {
    use base64::Engine;
    let shape = string(cfg, "pointerShape", "dot");
    let (bytes, hot): (&[u8], _) = match shape {
        "mouse" => (include_bytes!("../assets/cursor-mouse.png"), (28, 17)),
        "fish" => (include_bytes!("../assets/cursor-fish.png"), (38, 20)),
        "yarn" => return (yarn::icon(144), (72, 72)),
        "feather" => (include_bytes!("../assets/cursor-feather.png"), (72, 32)),
        _ => (include_bytes!("../assets/cursor-dot.png"), (72, 72)),
    };
    if shape == "custom" {
        if let Some(pic) = base64::engine::general_purpose::STANDARD
            .decode(string(cfg, "pointerPng", ""))
            .ok()
            .and_then(|b| image::load_from_memory(&b).ok())
        {
            return (
                pic.resize_exact(144, 144, image::imageops::Lanczos3)
                    .to_rgba8(),
                (72, 72),
            );
        }
    }
    (image::load_from_memory(bytes).unwrap().into_rgba8(), hot)
}

pub use cat_engine::behavior::routine::{Habit, Routine, Rule, HABITS};
pub fn routine(cfg: &Value) -> Routine {
    HABITS.map(|h| {
        let defaults = h.default_rule();
        let v = &cfg["routine"][h.key()];
        Rule {
            weight: num(v, "weight", defaults.weight as f64)
                .round()
                .clamp(0., 100.) as u32,
            seconds: num(v, "seconds", defaults.seconds).clamp(1., h.max_seconds()),
        }
    })
}

pub fn follows(cfg: &Value) -> bool {
    cfg["followCursor"].as_bool().unwrap_or(true)
}
pub fn motion(cfg: &Value) -> cat_engine::behavior::Motion {
    cat_engine::behavior::Motion {
        follow: follows(cfg),
        routine: yes(cfg, "customRoutine").then(|| routine(cfg)),
        wheel: cat_engine::behavior::Wheel {
            speed: num(cfg, "rollSpeed", 1.),
            turns: num(cfg, "dizzyTurns", 4.).round() as u32,
            seconds: num(cfg, "dizzySeconds", 1.5),
            per_turn: num(cfg, "dizzyPerTurn", 0.45),
            // Older profiles capped extra time at ten 0.45-second increments.
            maximum: num(cfg, "dizzyMax", num(cfg, "dizzySeconds", 1.5) + 4.5),
            recovery: num(cfg, "dizzyRecovery", 1.5),
            fixed: yes(cfg, "fixedDizzy"),
        },
        chase: num(cfg, "chaseSpeed", 1.),
        chase_distance: num(cfg, "chaseDistance", 72.),
        stop_distance: num(cfg, "stopDistance", 72.),
        brake: num(cfg, "brakeDistance", 1.),
        idle_seconds: cfg["idleSeconds"].as_f64(),
    }
    .normalized()
}
