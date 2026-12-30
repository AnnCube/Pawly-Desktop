use super::*;
use base64::Engine;
use egui::{vec2, Align2, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, UiBuilder, Vec2};
use egui::{Color32, RichText, Ui};
use std::fs;
const INK: Color32 = Color32::from_rgb(47, 40, 43);
const MUTED: Color32 = Color32::from_rgb(112, 102, 104);
const LINE: Color32 = Color32::from_rgb(232, 226, 224);
const PAPER: Color32 = Color32::from_rgb(250, 248, 247);
fn accent(ui: &Ui) -> Color32 {
    ui.visuals().selection.stroke.color
}
fn pale(ui: &Ui) -> Color32 {
    ui.visuals().selection.bg_fill
}
fn title(ui: &mut Ui, label: String) {
    ui.add_space(5.);
    ui.label(RichText::new(label).size(15.).strong().color(INK));
}
fn chip(ui: &mut Ui, selected: bool, label: String) -> egui::Response {
    let color = if selected { accent(ui) } else { INK };
    ui.add(
        egui::Button::new(RichText::new(label).color(color))
            .corner_radius(8)
            .fill(if selected { pale(ui) } else { Color32::WHITE })
            .stroke(Stroke::new(1_f32, if selected { accent(ui) } else { LINE })),
    )
}
fn action(ui: &mut Ui, label: String) -> egui::Response {
    let color = accent(ui);
    ui.add(
        egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(color)
            .stroke(Stroke::NONE)
            .corner_radius(9)
            .min_size(vec2(80., 33.)),
    )
}
fn toggle(ui: &mut Ui, b: &mut bool, label: String) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.), Sense::click());
    if response.clicked() {
        *b = !*b
    }
    let bg = if *b {
        accent(ui)
    } else {
        Color32::from_rgb(200, 195, 196)
    };
    let bar = Rect::from_center_size(r.right_center() - vec2(19., 0.), vec2(38., 22.));
    ui.painter().rect_filled(bar, 11., bg);
    ui.painter().circle_filled(
        bar.center() + vec2(if *b { 8. } else { -8. }, 0.),
        8.,
        Color32::WHITE,
    );
    ui.painter().text(
        r.left_center(),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.),
        INK,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Category {
    #[default]
    Any,
    Classic,
    Theme,
    OddEyes,
    Other,
}
impl Category {
    const OPTIONS: [(Self, &'static str); 5] = [
        (Self::Any, "gallery.any"),
        (Self::Classic, "gallery.classic"),
        (Self::Theme, "gallery.theme"),
        (Self::OddEyes, "gallery.odd"),
        (Self::Other, "gallery.other"),
    ];
    pub(super) fn matches(self, s: &Value) -> bool {
        if self == Self::Any {
            return true;
        }
        if string(s, "animal", "cat") != "cat" {
            return self == Self::Other;
        }
        let [left, right] = eye_colors(s);
        let odd = left != right;
        if self == Self::OddEyes {
            return odd;
        }
        let wear = outfit(s);
        let theme = index(SLOTS[0].2, &wear["hat"]) > 0
            || SLOTS
                .iter()
                .filter(|(slot, _, items)| index(items, &wear[*slot]) > 0)
                .take(2)
                .count()
                == 2;
        match self {
            Self::Theme => theme,
            Self::Classic => !theme && !odd,
            _ => false,
        }
    }
}

#[derive(Default)]
pub struct Studio {
    logo: Option<egui::TextureHandle>,
    thumbs: std::collections::HashMap<String, (Value, egui::TextureHandle)>,
    pointers: Vec<egui::TextureHandle>,
    pub model: Model,
    pub tab: usize,
    pub act: usize,

    pub(super) turn: f32,
    bones: bool,
    delete: Option<String>,
    filter: usize,
    pub(super) category: Category,
    focus_new_style: bool,
    custom: Option<(String, egui::TextureHandle)>,
    pub login: Option<auto_launch::AutoLaunch>,
    pub startup: bool,
    pub gnome: bool,
    pub quit: bool,
    pub ball: bool,
    pub(super) voice_defaults: bool,
    pub(super) purr_until: Option<Instant>,
    listening: Option<(&'static str, f64)>,
}
fn slide(ui: &mut Ui, v: &mut Value, k: &str, label: String, min: f64, max: f64) {
    let mut val = num(v, k, 1.);
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(132., 32.),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(124.);
                ui.label(label);
            },
        );
        let percent = matches!(k, "opacity" | "soundVolume");
        let factor = if percent { 100. } else { 1. };
        let mut x = val * factor;
        ui.spacing_mut().slider_width = (ui.available_width() - 80.).max(70.);
        let slider = egui::Slider::new(&mut x, (min * factor)..=(max * factor))
            .clamping(egui::SliderClamping::Edits)
            .suffix(if percent { "%" } else { "" })
            .max_decimals(if percent { 0 } else { 2 });
        if ui.add(slider).changed() {
            val = x / factor;
            v[k] = val.into()
        }
    });
}
fn check(ui: &mut Ui, v: &mut Value, k: &str, label: String) {
    let mut b = yes(v, k);
    if toggle(ui, &mut b, label) {
        v[k] = b.into()
    }
}
fn odd_eyes(ui: &mut Ui, c: &Config, s: &mut Value) {
    const KEYS: [&str; 4] = ["leftEye", "rightEye", "leftPupil", "rightPupil"];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.strong(c.l("ui.oddEyes"));
        for preset in &c.styles[..c.base] {
            let Some(name) = preset["eyePreset"].as_str() else {
                continue;
            };
            let colors = KEYS.map(|key| string(preset, key, "000000"));
            let selected = yes(s, "splitEyes")
                && yes(s, "splitPupils")
                && KEYS.into_iter().zip(colors).all(|(k, v)| s[k] == v);
            let (rect, response) = ui.allocate_exact_size(vec2(48., 32.), Sense::click());
            if response.clicked() {
                s["splitEyes"] = true.into();
                s["splitPupils"] = true.into();
                for (k, v) in KEYS.into_iter().zip(colors) {
                    s[k] = v.into();
                }
            }
            ui.painter().rect(
                rect,
                8.,
                if selected { pale(ui) } else { Color32::WHITE },
                Stroke::new(
                    1_f32,
                    if selected || response.hovered() {
                        accent(ui)
                    } else {
                        LINE
                    },
                ),
                StrokeKind::Inside,
            );
            // Mirror the front-facing cat in the preview.
            for (i, x) in [(1, -9.), (0, 9.)] {
                let center = rect.center() + vec2(x, 0.);
                for (hex, r) in [(colors[i], 8.), (colors[i + 2], 4.)] {
                    let [r8, g, b] = rgb(hex);
                    ui.painter()
                        .circle_filled(center, r, Color32::from_rgb(r8, g, b));
                }
            }
            response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(c.l(name));
        }
    });
}
fn tint(ui: &mut Ui, s: &mut Value, k: &str, label: String, default: &str) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(132., 32.),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(124.);
                ui.label(label);
            },
        );
        let raw = string(s, k, default);
        let mut col = rgb(if raw == "calico" { "FF91AB" } else { raw });
        let mut code = format!("{:02X}{:02X}{:02X}", col[0], col[1], col[2]);
        let id = ui.make_persistent_id(("hex", k));
        if ui.color_edit_button_srgb(&mut col).changed() {
            code = format!("{:02X}{:02X}{:02X}", col[0], col[1], col[2]);
            s[k] = code.clone().into()
        }
        ui.weak("#");
        if ui.memory(|m| m.has_focus(id)) {
            code = ui.data(|d| d.get_temp::<String>(id)).unwrap_or(code);
        }
        let field = ui.add(
            egui::TextEdit::singleline(&mut code)
                .id(id)
                .char_limit(7)
                .desired_width(76.)
                .margin(egui::Margin::symmetric(8, 7))
                .font(egui::TextStyle::Monospace),
        );
        if field.has_focus() {
            ui.data_mut(|d| d.insert_temp(id, code.clone()));
        }
        if field.changed() {
            let value = code.trim_start_matches('#');
            if value.len() == 6 && value.chars().all(|c| c.is_ascii_hexdigit()) {
                s[k] = value.to_uppercase().into()
            }
        }
    });
}
fn choices(ui: &mut Ui, c: &Config, v: &mut Value, k: &str, prefix: &str, items: &[&str]) {
    ui.horizontal_wrapped(|ui| {
        for (i, label) in items.iter().enumerate() {
            let val = if k == "pattern" {
                json!(i)
            } else {
                json!(label)
            };
            if chip(ui, v[k] == val, c.l(&format!("{prefix}.{label}"))).clicked() {
                v[k] = val;
            }
        }
    });
}
fn pick() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Image", &["png", "jpg", "jpeg", "gif", "webp"])
        .pick_file()
}
fn import_pointer(v: &mut Value) -> Result<bool, String> {
    let Some(file) = pick() else { return Ok(false) };
    let p =
        image::open(file)
            .map_err(|e| e.to_string())?
            .resize(128, 128, image::imageops::Lanczos3);
    let mut out = image::RgbaImage::new(128, 128);
    image::imageops::overlay(
        &mut out,
        &p,
        (128 - p.width() as i64) / 2,
        (128 - p.height() as i64) / 2,
    );
    let mut bytes = std::io::Cursor::new(Vec::new());
    out.write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    v["pointerPng"] = base64::engine::general_purpose::STANDARD
        .encode(bytes.into_inner())
        .into();
    v["pointerShape"] = "custom".into();
    Ok(true)
}
fn coat_controls(ui: &mut Ui, c: &Config, s: &mut Value) -> bool {
    let id = egui::Id::new("coatGroup");
    let mut group = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0);
    ui.horizontal_wrapped(|ui| {
        for (i, key) in ["base", "face", "body", "legs", "paws", "tail"]
            .iter()
            .enumerate()
        {
            if chip(ui, group == i, c.l(&format!("coat.{key}"))).clicked() {
                group = i;
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, group));
    if group == 0 {
        return false;
    }
    let range = match group {
        1 => 0..7,
        2 => 7..11,
        3 => 11..15,
        4 => 15..19,
        _ => 19..21,
    };
    ui.separator();
    let mut local = s["coatParts"]
        .as_object()
        .cloned()
        .map(Value::Object)
        .unwrap_or_else(|| json!({}));
    let old = local.clone();
    let base = string(s, "fur", "FFFFFF").to_owned();
    for &key in &COAT_KEYS[range] {
        ui.horizontal_wrapped(|ui| {
            let active = local[key].is_string();
            let default = if key == "tailTip" {
                string(&local, "tail", &base).to_owned()
            } else if matches!(key, "forehead" | "leftFace" | "rightFace" | "muzzle") {
                string(&local, "head", &base).to_owned()
            } else {
                base.clone()
            };
            tint(ui, &mut local, key, c.l(&format!("coat.{key}")), &default);
            if active {
                if ui.button(c.l("coat.reset")).clicked() {
                    local.as_object_mut().unwrap().remove(key);
                }
            } else if ui.button(c.l("coat.auto")).clicked() {
                local[key] = default.into();
            }
        });
    }
    ui.separator();
    ui.weak(c.l("coat.hint"));
    if !local.as_object().unwrap().is_empty() && ui.button(c.l("coat.clear")).clicked() {
        local = json!({});
    }
    if local != old {
        if local.as_object().unwrap().is_empty() {
            s.as_object_mut().unwrap().remove("coatParts");
        } else {
            s["coatParts"] = local;
        }
    }
    true
}
fn edit(ui: &mut Ui, c: &Config, s: &mut Value, tab: usize) -> Result<(), String> {
    let l = |k| c.l(k);
    match tab {
        0 => {
            if s["animal"] != "picture" && coat_controls(ui, c, s) {
                return Ok(());
            }
            title(ui, l("edit.name"));
            let mut name = if c.selected() < c.base {
                c.name(c.selected())
            } else {
                string(s, "name", "").to_owned()
            };
            if ui
                .add(
                    egui::TextEdit::singleline(&mut name)
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::symmetric(10, 7)),
                )
                .changed()
            {
                s["name"] = name.into()
            }
            title(ui, l("edit.character"));
            choices(ui, c, s, "animal", "animal", ANIMALS);
            if s["animal"] == "picture" {
                let mut emoji = string(s, "emoji", "🐸").to_owned();
                ui.label(l("edit.emoji"));
                if ui.text_edit_singleline(&mut emoji).changed() {
                    s["emoji"] = emoji.into();
                    s["imageFile"] = Value::Null;
                }
                if ui.button(l("edit.ownPicture")).clicked() {
                    if let Some(file) = pick() {
                        let name = format!("{}.png", uid());
                        image::open(file)
                            .map_err(|e| e.to_string())?
                            .thumbnail(1024, 1024)
                            .save(c.dir.join(&name))
                            .map_err(|e| e.to_string())?;
                        s["imageFile"] = name.into();
                    }
                }
            }
            ui.separator();
            title(ui, l("edit.pattern"));
            choices(
                ui,
                c,
                s,
                "pattern",
                "pattern",
                &["solid", "tabby", "tuxedo", "patches", "points", "spots"],
            );
            title(ui, l("edit.coat"));
            for (k, label) in [
                ("fur", "mainColour"),
                ("fur2", "secondColour"),
                ("inner", "insideEars"),
            ] {
                tint(ui, s, k, c.l(&format!("edit.{label}")), "000000")
            }
        }
        1 => {
            odd_eyes(ui, c, s);
            for (key, split, left, right, swap, label, default) in [
                (
                    "eye",
                    "splitEyes",
                    "leftEye",
                    "rightEye",
                    "ui.swapEyes",
                    "edit.eyes",
                    "E5B437",
                ),
                (
                    "pupil",
                    "splitPupils",
                    "leftPupil",
                    "rightPupil",
                    "ui.swapPupils",
                    "edit.pupils",
                    "050505",
                ),
            ] {
                let was_split = yes(s, split);
                check(ui, s, split, c.l(&format!("ui.{split}")));
                if yes(s, split) {
                    let common = string(s, key, default).to_owned();
                    if !was_split {
                        for side in [left, right] {
                            if !s[side].is_string() {
                                s[side] = common.clone().into();
                            }
                        }
                    }
                    for side in [left, right] {
                        tint(ui, s, side, c.l(&format!("ui.{side}")), &common);
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(l(swap)).clicked() {
                            let old = string(s, left, &common).to_owned();
                            s[left] = string(s, right, &common).to_owned().into();
                            s[right] = old.into();
                        }
                        if key == "eye" || !yes(s, "splitEyes") {
                            ui.weak(l("ui.eyeSide"));
                        }
                    });
                } else {
                    tint(ui, s, key, l(label), default);
                }
            }
            slide(ui, s, "eyeSize", l("edit.eyeSize"), 0.6, 1.4);
            slide(ui, s, "pupilSize", l("edit.pupilSize"), 0.3, 0.95);
            ui.separator();
            check(ui, s, "nose", l("edit.nose"));
            let old = s["noseColor"].clone();
            let nose = if matches!(index(ANIMALS, &s["animal"]), 0 | 2) {
                "ED808C"
            } else {
                "1A1212"
            };
            tint(ui, s, "noseColor", l("edit.noseColour"), nose);
            if old != s["noseColor"] {
                s["nose"] = true.into()
            }
            ui.separator();
            ui.horizontal(|ui| {
                ui.strong(l("edit.pads"));
                if chip(ui, false, l("ui.showpads")).clicked() {
                    ui.data_mut(|d| d.insert_temp(egui::Id::new("lift"), true));
                }
            });
            ui.horizontal_wrapped(|ui| {
                for (k, label) in [
                    ("FF91AB", "edit.padPink"),
                    ("241E24", "edit.padBlack"),
                    ("calico", "style.calico"),
                ] {
                    if chip(ui, string(s, "padColor", "FF91AB") == k, l(label)).clicked() {
                        s["padColor"] = k.into();
                        ui.data_mut(|d| d.insert_temp(egui::Id::new("lift"), true));
                    }
                }
            });
            tint(ui, s, "padColor", l("edit.padCustom"), "FF91AB");
        }
        2 => {
            for (k, label, min, max) in [
                ("chub", "body", 0.8, 1.35),
                ("head", "head", 0.8, 1.25),
                ("ears", "ears", 0.5, 1.5),
                ("tail", "tail", 0.4, 1.3),
                ("fluff", "fluff", 0.8, 3.),
            ] {
                slide(ui, s, k, c.l(&format!("edit.{label}")), min, max)
            }
        }
        _ => {
            if s["animal"] != "picture" {
                let mut w = outfit(s);
                let before = w.clone();
                ui.horizontal(|ui| {
                    title(ui, l("edit.wearing"));
                    if ui.button(l("wear.clear")).clicked() {
                        w = json!({});
                    }
                });
                for (slot, key, items) in SLOTS {
                    let old = string(&w, slot, "none").to_owned();
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(c.l(&format!("wear.{slot}")));
                        for &item in items {
                            if chip(ui, old == item, c.l(&format!("wear.{item}"))).clicked()
                                && old != item
                            {
                                w[slot] = item.into();
                                if item != "none" {
                                    w[key] = wear_default(item).into();
                                }
                            }
                        }
                    });
                    let item = string(&w, slot, "none");
                    if item != "none" {
                        let default = wear_default(item);
                        tint(ui, &mut w, key, l("edit.itsColour"), default);
                    }
                }
                if before != w {
                    save_outfit(s, w);
                }
                ui.separator();
            }
            slide(ui, s, "outlineWidth", l("edit.edgeWidth"), 0., 2.);
            tint(ui, s, "outline", l("edit.edgeColour"), "FAFAF7");
            title(ui, l("edit.says"));
            let mut w = string(s, "word", "MEOW!").to_owned();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut w)
                        .char_limit(10)
                        .margin(egui::Margin::symmetric(10, 7)),
                )
                .changed()
            {
                s["word"] = w.into()
            }
            tint(ui, s, "accent", l("edit.hearts"), "E5B437");
        }
    }
    Ok(())
}
fn languages(ui: &mut Ui, c: &mut Config, v: &mut Value) -> Result<(), String> {
    let mut code = string(v, "language", "").to_owned();
    egui::ComboBox::from_id_salt("languages")
        .selected_text(if code.is_empty() {
            c.l("language.auto")
        } else {
            string(&c.langs[c.lang()], "language", "English").into()
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut code, String::new(), c.l("language.auto"));
            for lang in &c.langs {
                ui.selectable_value(
                    &mut code,
                    string(lang, "code", "").into(),
                    string(lang, "language", ""),
                );
            }
        });
    let dir = c.dir.join("Languages");
    let i = c.lang();
    if ui.button(c.l("language.add")).clicked() {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        {
            let mut lang = read(&p)?;
            if !valid_lang(&lang) {
                return Err(c.l("language.badJson"));
            }
            let filename = format!("{}.json", uid());
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            write(&dir.join(&filename), &lang).map_err(|e| e.to_string())?;
            code = format!("added/{filename}");
            lang["code"] = code.clone().into();
            c.langs.retain(|l| l["code"] != code);
            c.langs.push(lang)
        }
    }
    if ui.button(c.l("language.create")).clicked() {
        if let Some(p) = rfd::FileDialog::new()
            .set_file_name("language.json")
            .save_file()
        {
            let mut template = c.langs[0].clone();
            template["code"] = "".into();
            template["language"] = "My Language".into();
            template["author"] = "".into();
            write(&p, &template).map_err(|e| e.to_string())?;
        }
    }
    if i >= 5 && ui.button(c.l("language.remove")).clicked() {
        let file = std::path::Path::new(string(&c.langs[i], "code", ""))
            .file_name()
            .ok_or("Invalid language file")?;
        let p = dir.join(file);
        fs::remove_file(p).map_err(|e| e.to_string())?;
        c.langs.remove(i);
        code.clear()
    }
    v["language"] = code.into();
    Ok(())
}

const PAGES: [&str; 11] = [
    "coat", "face", "body", "extras", "cursor", "general", "play", "library", "motion", "wheel",
    "voices",
];
const MOVES: [&str; 17] = [
    "idle", "walk", "run", "sit", "loading", "sleep", "wake", "leftPaw", "rightPaw", "bothPaws",
    "drag", "fall", "purr", "stretch", "meow", "roll", "play",
];
fn page(c: &Config, t: usize) -> String {
    c.l(&format!("ui.{}", PAGES[t]))
}
const EXTRA_MOVES: [&str; 13] = [
    "routine.paw",
    "routine.face",
    "routine.scratch",
    "routine.lick",
    "ui.skidPose",
    "ui.dizzyPose",
    "ui.padPose",
    "toy.yarn",
    "toy.mouse",
    "toy.feather",
    "toy.fish",
    "ui.liftPet",
    "ui.shakeHead",
];
const PREVIEW_ROWS: [[usize; 4]; 7] = [
    [0, 1, 2, 3],
    [4, 5, 6, 13],
    [7, 8, 9, 10],
    [11, 12, 14, 15],
    [17, 18, 19, 20],
    [21, 22, 23, 16],
    [24, 25, 26, 27],
];
fn movement(c: &Config, a: usize) -> String {
    if let Some(key) = MOVES.get(a) {
        c.l(&format!("move.{key}"))
    } else {
        c.l(EXTRA_MOVES[a - MOVES.len()])
    }
}
fn preview_action(a: usize) -> Action {
    match a {
        17..=20 | 22 | 23 => Action::Sit,
        21 => Action::Run,
        24..=27 => Action::Play,
        28 => Action::Lift,
        29 => Action::ShakeHead,
        _ => ACTIONS[a],
    }
}
fn part(ui: &mut Ui, id: &str, rect: Rect) -> Ui {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}
fn icon(ui: &Ui, o: Pos2, t: usize, color: Color32) {
    let p = ui.painter();
    let s = Stroke::new(1.6_f32, color);
    let pt = |x, y| o + vec2(x, y);
    let line = |points: &[(f32, f32)]| {
        p.add(egui::Shape::line(
            points.iter().map(|&(x, y)| pt(x, y)).collect(),
            s,
        ));
    };
    let ring = |x, y, r| {
        p.circle_stroke(pt(x, y), r, s);
    };
    let dot = |x, y, r| {
        p.circle_filled(pt(x, y), r, color);
    };
    match t {
        10 => {
            line(&[
                (-9., -3.),
                (-5., -3.),
                (0., -7.),
                (0., 7.),
                (-5., 3.),
                (-9., 3.),
                (-9., -3.),
            ]);
            line(&[(3., -3.5), (4.5, 0.), (3., 3.5)]);
            line(&[(6., -6.5), (8., -3.5), (8.6, 0.), (8., 3.5), (6., 6.5)]);
        }
        9 => {
            p.rect_stroke(
                Rect::from_center_size(o, vec2(13., 19.)),
                6.,
                s,
                StrokeKind::Inside,
            );
            line(&[(0., -5.), (0., -1.)]);
        }
        8 => {
            line(&[
                (-8., 5.),
                (-8., 0.),
                (-6., -4.),
                (-3., -6.),
                (2., -6.),
                (6., -4.),
                (8., 0.),
                (8., 5.),
            ]);
            line(&[(0., 3.), (4., -2.)]);
            dot(0., 3., 2.);
        }
        7 => {
            for x in [-5., 5.] {
                for y in [-5., 5.] {
                    p.rect_stroke(
                        Rect::from_center_size(pt(x, y), Vec2::splat(6.7)),
                        2.,
                        s,
                        StrokeKind::Middle,
                    );
                }
            }
        }
        0 => {
            ring(0., 0., 8.5);
            for (x, y) in [(-4., 1.), (-2., -4.), (3., -3.), (4., 2.)] {
                dot(x, y, 1.6)
            }
        }
        1 => {
            dot(0., 3., 4.6);
            dot(-3., 4., 2.5);
            dot(3., 4., 2.5);
            for (x, y) in [(-7., -2.), (-2.5, -6.), (2.5, -6.), (7., -2.)] {
                dot(x, y, 2.3)
            }
        }
        2 => {
            for (y, x) in [(-6., -3.), (0., 4.), (6., -1.)] {
                line(&[(-8., y), (8., y)]);
                dot(x, y, 2.6)
            }
        }
        3 => {
            line(&[(-2., -2.), (-8., -6.), (-8., 6.), (-2., 2.)]);
            line(&[(2., -2.), (8., -6.), (8., 6.), (2., 2.)]);
            ring(0., 0., 2.8)
        }
        4 => line(&[
            (-7., -9.),
            (8., 0.),
            (2., 1.),
            (6., 7.),
            (2., 9.),
            (-2., 2.),
            (-5., 7.),
            (-7., -9.),
        ]),
        6 => {
            ring(-1., -1., 7.);
            line(&[(-7., -3.), (-2., -3.), (2., -1.), (5., 2.)]);
            line(&[(-7., 0.), (-3., 0.), (1., 2.), (3., 5.), (6., 7.), (9., 5.)]);
        }
        5 => {
            ring(0., 0., 6.8);
            ring(0., 0., 2.3);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                line(&[(a.cos() * 7., a.sin() * 7.), (a.cos() * 9., a.sin() * 9.)])
            }
        }
        _ => {}
    }
}
fn tick(ui: &Ui, pos: Pos2) {
    let p = ui.painter();
    p.circle_filled(pos, 9., accent(ui));
    p.add(egui::Shape::line(
        vec![
            pos + vec2(-4., 0.),
            pos + vec2(-1., 3.),
            pos + vec2(4., -3.),
        ],
        Stroke::new(1.8_f32, Color32::WHITE),
    ));
}
impl Studio {
    fn navigation(&mut self, ui: &mut Ui, c: &Config) {
        let row_height = if ui.available_height() < 610. {
            37.
        } else {
            40.
        };
        for (label, tabs) in [
            ("ui.pet", &[7, 0, 1, 2, 3][..]),
            ("ui.desktop", &[4, 8, 6, 9, 10, 5][..]),
        ] {
            ui.add_space(12.);
            ui.horizontal(|ui| {
                ui.add_space(4.);
                ui.label(RichText::new(c.l(label)).size(13.).color(MUTED));
            });
            for &tab in tabs {
                let (r, hit) =
                    ui.allocate_exact_size(vec2(ui.available_width(), row_height), Sense::click());
                let active = self.tab == tab;
                if active || hit.hovered() {
                    ui.painter()
                        .rect_filled(r, 10., if active { pale(ui) } else { PAPER });
                }
                let text = if active { accent(ui) } else { INK };
                icon(ui, r.left_center() + vec2(22., 0.), tab, text);
                ui.painter().text(
                    r.left_center() + vec2(43., 0.),
                    Align2::LEFT_CENTER,
                    page(c, tab),
                    FontId::proportional(14.5),
                    text,
                );
                if hit
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    self.tab = tab;
                    if self.act == 23 {
                        self.act = 3;
                    }
                    self.model.pads = false;
                    self.delete = None
                }
            }
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            if ui
                .add(egui::Button::new(RichText::new(c.l("menu.quit")).color(MUTED)).frame(false))
                .clicked()
            {
                self.quit = true
            }
            ui.separator();
        });
    }

    fn preview(&mut self, ui: &mut Ui, c: &mut Config, dt: f32, time: f32) {
        let i = c.selected();
        let outer = ui.max_rect();
        let stage = Rect::from_min_max(outer.min, outer.right_bottom() - vec2(0., 299.));
        let bg = if c.cfg["look"] == "parts" {
            Color32::from_rgb(253, 242, 213)
        } else {
            Color32::from_rgb(254, 231, 227)
        };
        let p = ui.painter().clone();
        p.rect_filled(stage, 18., bg);
        let hit = ui
            .interact(stage, ui.id().with("rotate"), Sense::drag())
            .on_hover_cursor(egui::CursorIcon::Grab);
        self.turn += hit.drag_delta().x * 0.014;
        for x in 0..(stage.width() / 22.) as i32 {
            for y in 0..((stage.height() - 114.) / 22.) as i32 {
                let d = stage.min + vec2(18. + x as f32 * 22., 83. + y as f32 * 22.);
                if d.distance(stage.center()) > stage.width() * 0.30 {
                    p.circle_filled(d, 1.25, accent(ui).gamma_multiply(0.14));
                }
            }
        }
        let mut head = part(
            ui,
            "preview_head",
            Rect::from_min_size(stage.min + vec2(19., 16.), vec2(stage.width() - 38., 62.)),
        );
        head.spacing_mut().item_spacing.y = 4.;
        head.label(RichText::new(c.l("ui.preview")).size(13.).color(accent(ui)));
        head.add(egui::Label::new(RichText::new(c.name(i)).size(22.).strong()).truncate());
        let size = (stage.height() - 68.).min(stage.width() * 1.07);
        let size = if matches!(self.tab, 0 | 3) && self.act == 0 {
            size * 1.32
        } else {
            size
        };
        let r = Rect::from_center_size(
            stage.center() + vec2(0., 8.),
            vec2(size * 240. / 220., size),
        );
        let wheel = motion(&c.cfg).wheel;
        if self.act == 22 && self.model.t as f64 >= wheel.seconds + wheel.recovery {
            self.act = 0;
        }
        if self.act == 29 && self.model.t >= 0.95 {
            self.act = 0;
        }
        let a = self.act;
        let f = Frame {
            heading: self.turn as f64
                + if a == 28 {
                    cat_engine::behavior::LIFT_HEADING
                } else {
                    -1.95
                },
            push: if a == 28 {
                let t = self.model.t as f64;
                0.92 * (t * 3.0).sin() * ((t - 1.25) * 2.).clamp(0., 1.)
            } else {
                0.
            },
            action: preview_action(a),
            restart: (self.model.t == 0.) as i32,
            gait: if matches!(a, 2 | 21) { 2.6 } else { 1.3 },
            roll: 6. * wheel.speed,
            dizzy: if a == 22 { wheel.seconds } else { 0. },
            grooming: if (17..=20).contains(&a) {
                (a - 16) as i32
            } else {
                0
            },
            skid: if a == 21 {
                let phase = self.model.t as f64 % 2.;
                ((phase - 0.35) * 8.).clamp(0., 1.) * ((1.65 - phase) * 2.).clamp(0., 1.)
            } else {
                0.
            },
            gaze: f64::NAN,
            ..Default::default()
        };
        let toy = if (24..=27).contains(&a) {
            (a - 22) as i32
        } else {
            index(TOYS, &c.cfg["toy"])
        };
        if !self.model.draw(
            ui,
            r,
            &c.styles[i],
            f,
            dt,
            time,
            if toy == 0 { 2 } else { toy },
            1.,
            self.bones,
            c,
        ) {
            c.err = "GPU rendering failed".into()
        }
        if self.model.pads && self.model.t > 2.5 {
            self.model.pads = false;
            if self.act == 23 {
                self.act = 3;
            }
        }
        p.text(
            stage.center_bottom() - vec2(0., 21.),
            Align2::CENTER_CENTER,
            format!("↔   {}", c.l("stage.turn")),
            FontId::proportional(13.),
            MUTED,
        );
        let mut controls = part(
            ui,
            "actions",
            Rect::from_min_max(
                stage.left_bottom() + vec2(1., 10.),
                outer.max - vec2(1., 1.),
            ),
        );
        let ui = &mut controls;
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                vec2(158., 32.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    toggle(ui, &mut self.bones, c.l("stage.bones"));
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(c.l("ui.reset")).clicked() {
                    self.turn = 0.;
                    self.bones = false
                }
            });
        });
        ui.separator();
        ui.spacing_mut().item_spacing = vec2(5., 4.);
        ui.spacing_mut().button_padding = vec2(2., 2.);
        ui.spacing_mut().interact_size.y = 24.;
        let mut next = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new(c.l("ui.actions")).size(15.).strong());
            for a in [28, 29] {
                if ui
                    .add_sized(
                        [72., 24.],
                        egui::Button::new(RichText::new(movement(c, a)).size(13.))
                            .selected(self.act == a)
                            .truncate(),
                    )
                    .clicked()
                {
                    next = Some(a);
                }
            }
        });
        let w = (ui.available_width() - 15.) / 4.;
        for row in PREVIEW_ROWS {
            ui.horizontal(|ui| {
                for a in row {
                    let chosen = self.act == a;
                    let label = movement(c, a);
                    let btn = egui::Button::new(RichText::new(&label).size(13.).color(if chosen {
                        accent(ui)
                    } else {
                        INK
                    }))
                    .truncate()
                    .corner_radius(7)
                    .fill(if chosen { pale(ui) } else { Color32::WHITE })
                    .stroke(Stroke::new(1_f32, if chosen { accent(ui) } else { LINE }));
                    if ui.add_sized([w, 25.], btn).on_hover_text(label).clicked() {
                        next = Some(a);
                    }
                }
            });
        }
        if let Some(a) = next {
            shell::sound(c, preview_action(a) as i32);
            self.act = a;
            self.model.t = 0.;
            self.model.pads = a == 23;
            self.model.reset_spin();
        }
    }

    fn gallery(&mut self, ui: &mut Ui, c: &mut Config, v: &mut Value, time: f32) {
        let i = c.selected();
        ui.horizontal_wrapped(|ui| {
            for (j, k) in ["ui.all", "ui.built", "ui.mine"].iter().enumerate() {
                if chip(ui, self.filter == j, c.l(k)).clicked() {
                    self.filter = j;
                    self.category = Category::Any;
                }
            }
        });
        let mut items: Vec<_> = (c.base..c.styles.len())
            .rev()
            .chain(0..c.base)
            .filter(|&j| match self.filter {
                1 => j < c.base,
                2 => j >= c.base,
                _ => true,
            })
            .collect();
        if !items.is_empty() {
            if !items.iter().any(|&j| self.category.matches(&c.styles[j])) {
                self.category = Category::Any;
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.;
                ui.spacing_mut().button_padding.x = 7.;
                for (category, key) in Category::OPTIONS {
                    let count = items
                        .iter()
                        .filter(|&&j| category.matches(&c.styles[j]))
                        .count();
                    if count > 0
                        && chip(
                            ui,
                            self.category == category,
                            format!("{}  {count}", c.l(key)),
                        )
                        .clicked()
                    {
                        self.category = category;
                    }
                }
            });
            items.retain(|&j| self.category.matches(&c.styles[j]));
        }
        let footer = if ui.available_width() < 408. && c.lang() != 1 {
            102.
        } else {
            61.
        };
        let height = (ui.available_height() - footer).max(140.);
        let width = ui.available_width();
        ui.spacing_mut().scroll.floating = false;
        ui.spacing_mut().scroll.bar_width = 6.;
        ui.spacing_mut().scroll.bar_inner_margin = 5.;
        egui::ScrollArea::vertical()
            .id_salt(("gallery", self.filter, self.category))
            .max_height(height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if items.is_empty() {
                    ui.add_space(24.);
                    ui.label(c.l("ui.empty"));
                }
                let cols = if width > 442. { 4 } else { 3 };
                let w = ((width - 12. - (cols - 1) as f32 * 10.) / cols as f32).floor();
                let h = (w * 0.92).clamp(103., 120.);
                for row in items.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.;
                        for &j in row {
                            let (r, hit) = ui.allocate_exact_size(vec2(w, h), Sense::click());
                            if j == i && self.focus_new_style {
                                ui.scroll_to_rect(r, Some(egui::Align::Min));
                                self.focus_new_style = false;
                            }
                            if !ui.is_rect_visible(r) {
                                continue;
                            }
                            let selected = j == i;
                            let color = if selected {
                                accent(ui)
                            } else if hit.hovered() {
                                Color32::from_gray(165)
                            } else {
                                LINE
                            };
                            ui.painter().rect(
                                r,
                                13.,
                                if selected { pale(ui) } else { PAPER },
                                Stroke::new(if selected { 1.8_f32 } else { 1. }, color),
                                StrokeKind::Inside,
                            );
                            let name = c.name(j);
                            let id = string(&c.styles[j], "id", "").to_owned();
                            let sz = (h - 29.) * 1.52;
                            let surface = Rect::from_center_size(
                                r.center() - vec2(0., 10.),
                                vec2(sz * 240. / 220., sz),
                            );
                            let clip = part(
                                ui,
                                &id,
                                Rect::from_min_max(r.min + vec2(2., 3.), r.max - vec2(2., 27.)),
                            );
                            if let Some((_, tex)) =
                                self.thumbs.get(&id).filter(|(old, _)| *old == c.styles[j])
                            {
                                egui::Image::new(tex).paint_at(&clip, surface)
                            } else {
                                let mut thumb = Model::default();
                                thumb.draw(
                                    &clip,
                                    surface,
                                    &c.styles[j],
                                    Frame {
                                        heading: -1.95,
                                        gaze: f64::NAN,
                                        ..Default::default()
                                    },
                                    0.02,
                                    0.4,
                                    2,
                                    1.,
                                    false,
                                    c,
                                );
                                if let Some(tex) = thumb.tex {
                                    self.thumbs.insert(id, (c.styles[j].clone(), tex));
                                }
                            }
                            if selected {
                                tick(ui, r.right_top() + vec2(-15., 15.))
                            }
                            let label = RichText::new(&name).size(13.5).color(if selected {
                                color
                            } else {
                                INK
                            });
                            let text_rect = Rect::from_center_size(
                                r.center_bottom() - vec2(0., 17.),
                                vec2(w - 10., 23.),
                            );
                            ui.put(
                                text_rect,
                                egui::Label::new(label).truncate().sense(Sense::hover()),
                            );
                            if hit
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(name)
                                .clicked()
                            {
                                v["selected"] = c.styles[j]["id"].clone();
                                self.delete = None;
                            }
                        }
                    });
                }
            });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if action(ui, c.l("ui.edit")).clicked() {
                self.tab = 0;
            }
            for random in [false, true] {
                if ui
                    .button(c.l(if random {
                        "gallery.surprise"
                    } else {
                        "ui.copy"
                    }))
                    .clicked()
                {
                    let mut new = c.styles[i].clone();
                    new["name"] = c.l("edit.copyName").replace("{name}", &c.name(i)).into();
                    if random {
                        let seed = uid().replace("-", "");
                        new["fur"] = seed[26..].into();
                        new["fur2"] = seed[20..26].into();
                        new["pattern"] = ((time * 100.) as usize % 6).into();
                        new["animal"] = "cat".into();
                    }
                    c.duplicate(new);
                    v["selected"] = c.cfg["selected"].clone();
                    self.filter = 2;
                    self.category = Category::Any;
                    self.focus_new_style = true;
                }
            }
            if i >= c.base
                && ui
                    .button(
                        RichText::new(c.l("gallery.delete")).color(Color32::from_rgb(179, 55, 59)),
                    )
                    .clicked()
            {
                self.delete = Some(string(&c.styles[i], "id", "").into());
            }
        });
    }
    fn options(
        &mut self,
        ui: &mut Ui,
        c: &mut Config,
        v: &mut Value,
        icons: &[egui::TextureHandle],
        ball: bool,
    ) -> Result<(), String> {
        if self.tab == 4 {
            if self.gnome {
                ui.label(c.l("ui.gnomePointer"));
                return Ok(());
            }
            title(ui, c.l("ui.mode"));
            let mode = if !yes(v, "hidePointer") {
                0
            } else if yes(v, "showDot") {
                1
            } else {
                2
            };
            ui.horizontal_wrapped(|ui| {
                for (i, key) in ["ui.system", "ui.marker", "ui.hidden"].iter().enumerate() {
                    if chip(ui, mode == i, c.l(key)).clicked() {
                        v["hidePointer"] = (i != 0).into();
                        v["showDot"] = (i != 2).into();
                    }
                }
            });
            ui.separator();
            title(ui, c.l("cursor.shape"));
            if self.pointers.is_empty() {
                for shape in ["dot", "mouse", "yarn", "feather", "fish"] {
                    self.pointers
                        .push(texture(ui.ctx(), pointer(&json!({"pointerShape":shape})).0));
                }
            }
            let encoded = string(v, "pointerPng", "");
            if !encoded.is_empty() && self.custom.as_ref().is_none_or(|(k, _)| k != encoded) {
                self.custom = Some((
                    encoded.to_owned(),
                    texture(
                        ui.ctx(),
                        pointer(&json!({"pointerShape":"custom","pointerPng":encoded})).0,
                    ),
                ));
            }
            let w = (ui.available_width() - 22.) / 3.;
            for row in [["dot", "mouse", "yarn"], ["feather", "fish", "custom"]] {
                ui.horizontal(|ui| -> Result<(), String> {
                    for shape in row {
                        let label = match shape {
                            "dot" => c.l("cursor.dotName"),
                            "custom" => c.l("cursor.customName"),
                            _ => c.l(&format!("toy.{shape}")),
                        };
                        let j = ["dot", "mouse", "yarn", "feather", "fish"]
                            .iter()
                            .position(|&s| s == shape);
                        let icon = j
                            .map(|idx| &self.pointers[idx])
                            .or_else(|| self.custom.as_ref().map(|v| &v.1));
                        let selected = mode == 1 && v["pointerShape"] == shape;
                        let (r, hit) = ui.allocate_exact_size(vec2(w, 100.), Sense::click());
                        let outline = if selected || hit.hovered() {
                            accent(ui)
                        } else {
                            LINE
                        };
                        ui.painter().rect(
                            r,
                            13.,
                            if selected { pale(ui) } else { PAPER },
                            Stroke::new(1.5_f32, outline),
                            StrokeKind::Inside,
                        );
                        let center = r.center() - vec2(0., 11.);
                        if let Some(icon) = icon {
                            egui::Image::new(icon)
                                .paint_at(ui, Rect::from_center_size(center, Vec2::splat(48.)));
                        } else {
                            ui.painter().text(
                                center,
                                Align2::CENTER_CENTER,
                                "+",
                                FontId::proportional(32.),
                                accent(ui),
                            );
                        }
                        ui.painter().text(
                            r.center_bottom() - vec2(0., 18.),
                            Align2::CENTER_CENTER,
                            label,
                            FontId::proportional(13.5),
                            INK,
                        );
                        if selected {
                            tick(ui, r.right_top() + vec2(-15., 15.))
                        }
                        if hit
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            if shape == "custom" && (selected || self.custom.is_none()) {
                                if !import_pointer(v)? {
                                    continue;
                                }
                            } else {
                                v["pointerShape"] = shape.into()
                            }
                            v["hidePointer"] = true.into();
                            v["showDot"] = true.into();
                        }
                    }
                    Ok(())
                })
                .inner?;
            }
            if self.custom.is_some() && ui.button(c.l("ui.replace")).clicked() && import_pointer(v)?
            {
                v["hidePointer"] = true.into();
                v["showDot"] = true.into()
            }
            ui.add_space(5.);
            ui.weak(c.l("cursor.shapeNote"));
        } else if self.tab == 9 {
            if let Some(act) = wheel_controls(ui, c, v) {
                self.model = Model::default();
                self.act = act;
            }
        } else if self.tab == 8 {
            motion_controls(ui, c, v);
        } else if self.tab == 6 {
            ui.horizontal_wrapped(|ui| {
                let custom = yes(v, "customRoutine");
                for (on, key) in [(false, "routine.natural"), (true, "routine.custom")] {
                    if chip(ui, custom == on, c.l(key)).clicked() && custom != on {
                        v["customRoutine"] = on.into();
                    }
                }
            });
            if yes(v, "customRoutine") {
                routine_controls(ui, c, v, ball);
                ui.separator();
            }
            title(ui, c.l("ui.idle"));
            check(ui, v, "hideTyping", c.l("cursor.typing"));
            check(ui, v, "naps", c.l("cursor.naps"));
            ui.separator();
            title(ui, c.l("toy.title"));
            let prev = v["toy"].clone();
            ui.horizontal_wrapped(|ui| {
                for (i, toy) in TOYS.iter().enumerate() {
                    let label = c.l(&format!("toy.{toy}"));
                    let hit = if i < 2 {
                        chip(ui, v["toy"] == *toy, label)
                    } else {
                        ui.add(
                            egui::Button::image_and_text(
                                egui::Image::new(&icons[i - 2]).fit_to_exact_size(Vec2::splat(29.)),
                                label,
                            )
                            .selected(v["toy"] == *toy),
                        )
                    };
                    if hit.clicked() {
                        v["toy"] = (*toy).into()
                    }
                }
            });
            if prev != v["toy"] {
                self.act = if v["toy"] == "none" { 0 } else { 16 };
                self.model = Model::default();
            }
            ui.weak(c.l("ui.playHint"));
            ui.separator();
            ui.collapsing(c.l("cursor.reactsTitle"), |ui| {
                for k in [
                    "click", "drag", "scroll", "volume", "gentle", "hard", "opening", "alone",
                ] {
                    ui.label(c.l(&format!("reacts.{k}")));
                }
            });
        } else if self.tab == 10 {
            ui.horizontal_wrapped(|ui| {
                if chip(ui, !self.voice_defaults, c.l("voice.triggers")).clicked() {
                    self.voice_defaults = false;
                }
                if chip(ui, self.voice_defaults, c.l("voice.defaults")).clicked() {
                    self.voice_defaults = true;
                }
            });
            let now = ui.input(|i| i.time);
            if self.listening.is_some_and(|(_, until)| now >= until) {
                self.listening = None;
            }
            if !self.voice_defaults {
                ui.separator();
                for event in shell::TRIGGERS {
                    let current = shell::trigger_choice(v, event).to_owned();
                    let label = |id: &str| c.l(&format!("voice.{id}"));
                    ui.horizontal_wrapped(|ui| {
                        ui.allocate_ui_with_layout(
                            vec2(111., 32.),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_width(103.);
                                ui.label(label(event));
                            },
                        );
                        egui::ComboBox::from_id_salt(("voice", event))
                            .width(136.)
                            .selected_text(label(&current))
                            .show_ui(ui, |ui| {
                                for key in ["off", "inherit", "random", "alternate"]
                                    .into_iter()
                                    .chain(shell::MEOWS.iter().map(|(k, _)| *k))
                                {
                                    if ui.selectable_label(current == key, label(key)).clicked() {
                                        if !v["catTriggers"].is_object() {
                                            v["catTriggers"] = json!({});
                                        }
                                        v["catTriggers"][event] = key.into();
                                    }
                                }
                            });
                        let playing = self.listening.is_some_and(|(id, _)| event == id);
                        if ui
                            .add_enabled(
                                yes(v, "sounds") && current != "off" && self.listening.is_none(),
                                egui::Button::new(label(if playing {
                                    "playing"
                                } else {
                                    "listen"
                                })),
                            )
                            .clicked()
                        {
                            let choice = shell::resolved_voice(v, event);
                            if let Some(duration) = shell::preview_trigger(v, choice) {
                                self.listening = Some((event, now + duration));
                            }
                        }
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    let mut enabled = purr::enabled(v);
                    ui.allocate_ui_with_layout(
                        vec2(247., 32.),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            if toggle(ui, &mut enabled, c.l("voice.sleepPurr")) {
                                v["sleepPurr"] = enabled.into();
                                self.purr_until = None;
                                self.listening = None;
                            }
                        },
                    );
                    let playing = self.listening.is_some_and(|(key, _)| key == "sleepPurr");
                    let text = c.l(if playing {
                        "voice.playing"
                    } else {
                        "voice.listen"
                    });
                    if ui
                        .add_enabled(
                            yes(v, "sounds") && self.listening.is_none(),
                            egui::Button::new(text),
                        )
                        .clicked()
                    {
                        self.purr_until = Some(Instant::now() + Duration::from_secs(3));
                        self.listening = Some(("sleepPurr", now + 3.));
                    }
                });
                if shell::trigger_choice(v, "roam") != "off" {
                    if let Some(seconds) = parameter(
                        ui,
                        c.l("voice.interval"),
                        shell::call_interval(v),
                        5.0..=600.0,
                        &c.l("ui.seconds"),
                        1.,
                    ) {
                        v["roamMeowSeconds"] = seconds.into();
                    }
                    ui.weak(c.l("voice.awake"));
                }
                ui.separator();
                ui.label(format!(
                    "{} · {}",
                    c.l("voice.defaults"),
                    c.l(&format!("voice.{}", shell::voice_choice(v)))
                ));
                ui.weak(c.l("voice.liftTip"));
                if !yes(v, "sounds") {
                    ui.weak(c.l("voice.muted"));
                }
            } else {
                title(ui, c.l("voice.mode"));
                ui.horizontal_wrapped(|ui| {
                    for key in ["alternate", "random"] {
                        if chip(
                            ui,
                            shell::voice_choice(v) == key,
                            c.l(&format!("voice.{key}")),
                        )
                        .clicked()
                        {
                            v["catVoice"] = key.into();
                        }
                    }
                });
                ui.separator();
                title(ui, c.l("voice.fixed"));
                let columns = if ui.available_width() >= 355. && c.lang() == 1 {
                    2
                } else {
                    1
                };
                for row in shell::MEOWS.chunks(columns) {
                    ui.columns(columns, |cols| {
                        for (col, &(key, clip)) in cols.iter_mut().zip(row) {
                            col.horizontal(|ui| {
                                if chip(
                                    ui,
                                    shell::voice_choice(v) == key,
                                    c.l(&format!("voice.{key}")),
                                )
                                .clicked()
                                {
                                    v["catVoice"] = key.into();
                                }
                                let playing =
                                    self.listening.is_some_and(|(current, _)| key == current);
                                let label = c.l(if playing {
                                    "voice.playing"
                                } else {
                                    "voice.listen"
                                });
                                if ui
                                    .add_enabled(
                                        yes(v, "sounds") && self.listening.is_none(),
                                        egui::Button::new(label),
                                    )
                                    .clicked()
                                {
                                    shell::preview_voice(v, key);
                                    self.listening =
                                        Some((key, now + (clip.len() - 44) as f64 / 96000.));
                                }
                            });
                        }
                    });
                }
                ui.weak(c.l(if yes(v, "sounds") {
                    "voice.tip"
                } else {
                    "voice.muted"
                }));
            }
            ui.separator();
            if ui.link(c.l("voice.settings")).clicked() {
                self.tab = 5;
            }
        } else {
            title(ui, c.l("ui.sound"));
            check(ui, v, "sounds", c.l("cursor.sounds"));
            ui.add_enabled_ui(yes(v, "sounds"), |ui| {
                slide(ui, v, "soundVolume", c.l("cursor.volume"), 0.05, 1.)
            });
            ui.separator();
            title(ui, c.l("ui.start"));
            if let Some(login) = &self.login {
                if toggle(ui, &mut self.startup, c.l("cursor.login"))
                    && (if self.startup {
                        login.enable()
                    } else {
                        login.disable()
                    })
                    .is_err()
                {
                    self.startup = !self.startup;
                    return Err(c.l("cursor.loginRefused").replace("{reason}", "Pawly"));
                }
            }
            if self.gnome {
                ui.weak(c.l("ui.gnomeExtension"));
            } else {
                ui.weak(c.l("cursor.shortcut").replace(
                    "{keys}",
                    if cfg!(target_os = "macos") {
                        "Control + Option + Shift + C"
                    } else {
                        "Ctrl + Alt + Shift + C"
                    },
                ));
            }
            ui.separator();
            title(ui, c.l("look.title"));
            choices(ui, c, v, "look", "look", &["yarn", "parts"]);
            ui.separator();
            title(ui, c.l("language.title"));
            ui.horizontal_wrapped(|ui| languages(ui, c, v)).inner?;
        }
        Ok(())
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        c: &mut Config,
        icons: &[egui::TextureHandle],
        dt: f32,
        time: f32,
        ball: bool,
    ) {
        let red = c.cfg["look"] != "parts";
        let ink = if red {
            Color32::from_rgb(186, 49, 80)
        } else {
            Color32::from_rgb(145, 84, 13)
        };
        let soft = if red {
            Color32::from_rgb(255, 232, 235)
        } else {
            Color32::from_rgb(255, 239, 202)
        };
        let mut v = c.cfg.clone();
        let i = c.selected();
        let mut s = c.styles[i].clone();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(PAPER))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = vec2(8., 9.);
                ui.spacing_mut().button_padding = vec2(11., 6.);
                ui.spacing_mut().interact_size.y = 31.;
                ui.style_mut()
                    .text_styles
                    .insert(egui::TextStyle::Body, FontId::proportional(14.5));
                ui.style_mut()
                    .text_styles
                    .insert(egui::TextStyle::Button, FontId::proportional(14.));
                let visual = ui.visuals_mut();
                visual.selection.bg_fill = soft;
                visual.selection.stroke.color = ink;
                visual.override_text_color = Some(INK);
                visual.widgets.inactive.weak_bg_fill = PAPER;
                visual.widgets.inactive.bg_fill = Color32::from_rgb(224, 216, 215);
                visual.widgets.inactive.bg_stroke = Stroke::new(1_f32, LINE);
                visual.widgets.inactive.corner_radius = 8.into();
                visual.widgets.hovered.weak_bg_fill = soft;
                visual.widgets.hovered.bg_stroke = Stroke::new(1_f32, ink);
                visual.widgets.active.weak_bg_fill = soft;
                visual.extreme_bg_color = PAPER;
                let rect = ui.max_rect();
                let top = Rect::from_min_size(rect.min, vec2(rect.width(), 68.));
                let left = Rect::from_min_max(
                    rect.min + vec2(0., 68.),
                    rect.left_bottom() + vec2(176., 0.),
                );
                ui.painter().rect_filled(top, 0., Color32::WHITE);
                ui.painter().rect_filled(left, 0., Color32::WHITE);
                ui.painter()
                    .hline(top.x_range(), top.bottom(), Stroke::new(1_f32, LINE));
                ui.painter()
                    .vline(left.right(), left.y_range(), Stroke::new(1_f32, LINE));
                let logo = self.logo.get_or_insert_with(|| {
                    let icon = app_icon();
                    ctx.load_texture(
                        "pawly",
                        egui::ColorImage::from_rgba_unmultiplied(
                            [icon.width as usize, icon.height as usize],
                            &icon.rgba,
                        ),
                        Default::default(),
                    )
                });
                egui::Image::new(&*logo).paint_at(
                    ui,
                    Rect::from_center_size(top.left_center() + vec2(34., 0.), Vec2::splat(38.)),
                );
                ui.painter().text(
                    top.left_center() + vec2(62., 0.),
                    Align2::LEFT_CENTER,
                    "Pawly",
                    FontId::proportional(22.),
                    INK,
                );
                let mut head = part(
                    ui,
                    "header",
                    Rect::from_min_max(top.min + vec2(192., 0.), top.max - vec2(22., 0.)),
                );
                head.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if action(
                        ui,
                        c.l(if ball {
                            "menu.yarnAway"
                        } else {
                            "menu.yarnThrow"
                        }),
                    )
                    .clicked()
                    {
                        self.ball = true;
                        if !ball {
                            v["enabled"] = true.into()
                        }
                    }
                    ui.add_space(16.);
                    ui.allocate_ui_with_layout(
                        vec2(176., 34.),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| check(ui, &mut v, "enabled", c.l("ui.enabled")),
                    );
                    ui.add_space(16.);
                    ui.allocate_ui_with_layout(
                        vec2(164., 34.),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            let mut on = follows(&v);
                            if toggle(ui, &mut on, c.l("ui.followCursor")) {
                                v["followCursor"] = on.into();
                            }
                        },
                    );
                });
                let mut nav = part(ui, "navigation", left.shrink2(vec2(12., 14.)));
                nav.spacing_mut().item_spacing.y = if rect.height() < 706. { 1. } else { 6. };
                self.navigation(&mut nav, c);
                let main = Rect::from_min_max(
                    left.right_top() + vec2(21., 20.),
                    rect.max - vec2(21., 20.),
                );
                let preview = Rect::from_min_max(
                    main.right_top() - vec2((main.width() * 0.395).clamp(292., 410.), 0.),
                    main.max,
                );
                let settings = Rect::from_min_max(main.min, preview.left_bottom() - vec2(18., 0.));
                ui.painter().rect(
                    settings,
                    18.,
                    Color32::WHITE,
                    Stroke::new(1_f32, LINE),
                    StrokeKind::Inside,
                );
                let mut pane = part(ui, "editor", settings.shrink2(vec2(21., 20.)));
                let root = ui;
                let ui = &mut pane;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(page(c, self.tab)).size(22.).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if c.err.is_empty() {
                            ui.label(
                                RichText::new(if c.dirty {
                                    c.l("ui.saving")
                                } else {
                                    let saved = c.l("ui.saved");
                                    if ui.fonts(|f| {
                                        f.has_glyph(&egui::FontId::proportional(12.5), '✓')
                                    }) {
                                        format!("✓  {saved}")
                                    } else {
                                        saved
                                    }
                                })
                                .size(12.5)
                                .color(MUTED),
                            )
                            .on_hover_text(c.l("ui.auto"));
                        }
                    });
                });
                if !c.err.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(Color32::DARK_RED, &c.err);
                        if ui.small_button("×").clicked() {
                            c.err.clear()
                        }
                    });
                }
                if self.tab == 7 {
                    ui.label(RichText::new(c.l("ui.choose")).color(MUTED));
                    self.gallery(ui, c, &mut v, time);
                } else {
                    if self.tab < 4 {
                        ui.label(
                            RichText::new(if i < c.base {
                                c.l("edit.copyNote")
                            } else {
                                c.name(i)
                            })
                            .color(MUTED),
                        );
                    }
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt(("edit_page", self.tab))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width() - 5.);
                            if self.tab == 2 {
                                title(ui, c.l("ui.display"));
                                slide(ui, &mut v, "size", c.l("cursor.size"), 36., 150.);
                                slide(ui, &mut v, "opacity", c.l("cursor.opacity"), 0.3, 1.);
                                ui.separator();
                                title(ui, c.l("edit.shape"));
                            }
                            let result = if self.tab < 4 {
                                edit(ui, c, &mut s, self.tab)
                            } else {
                                self.options(ui, c, &mut v, icons, ball)
                            };
                            if let Err(e) = result {
                                c.err = e
                            }
                        });
                }
                if ctx.data_mut(|d| {
                    d.remove_temp::<bool>(egui::Id::new("lift"))
                        .unwrap_or(false)
                }) || s["padColor"] != c.styles[i]["padColor"]
                {
                    self.act = 23;
                    self.model.pads = true;
                    self.model.t = 0.;
                    self.model.reset_spin();
                }
                if [
                    "eye",
                    "leftEye",
                    "rightEye",
                    "splitEyes",
                    "pupil",
                    "leftPupil",
                    "rightPupil",
                    "splitPupils",
                ]
                .iter()
                .any(|&key| s[key] != c.styles[i][key])
                {
                    self.act = 0;
                    self.turn = 1.95 - std::f32::consts::FRAC_PI_2;
                    self.model.pads = false;
                }
                if s != c.styles[i] {
                    if i < c.base {
                        if s["name"] == c.styles[i]["name"] {
                            s["name"] = c.l("edit.copyName").replace("{name}", &c.name(i)).into()
                        }
                        c.duplicate(s);
                        v["selected"] = c.cfg["selected"].clone();
                        self.filter = 0;
                        self.category = Category::Any;
                    } else {
                        c.styles[i] = s;
                        c.dirty = true
                    }
                }
                if let Some(id) = self.delete.clone() {
                    if i < c.base || c.styles[i]["id"] != id {
                        self.delete = None
                    } else {
                        egui::Modal::new(egui::Id::new("confirm_delete")).show(ctx, |ui| {
                            ui.set_width(310.);
                            ui.heading(c.l("delete.title"));
                            ui.label(c.l("delete.ask").replace("{name}", &c.name(i)));
                            ui.weak(c.l("delete.warning"));
                            ui.horizontal(|ui| {
                                if ui.button(c.l("ui.cancel")).clicked() {
                                    self.delete = None
                                }
                                if action(ui, c.l("gallery.delete")).clicked() {
                                    self.thumbs.remove(&id);
                                    c.styles.remove(i);
                                    v["selected"] = "midnight".into();
                                    self.delete = None;
                                    self.filter = 0;
                                    self.category = Category::Any;
                                }
                            });
                        });
                    }
                }
                if c.cfg != v {
                    c.cfg = v;
                    c.dirty = true
                }
                let mut stage = part(root, "stage", preview);
                stage.set_clip_rect(preview);
                self.preview(&mut stage, c, dt, time);
            });
    }
}

fn parameter(
    ui: &mut Ui,
    label: String,
    mut val: f64,
    range: std::ops::RangeInclusive<f64>,
    unit: &str,
    step: f64,
) -> Option<f64> {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(
            vec2(116., 32.),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(116.);
                ui.label(label);
            },
        );
        ui.spacing_mut().slider_width = (ui.available_width() - 84.).max(74.);
        let changed = ui
            .add(
                egui::Slider::new(&mut val, range)
                    .clamping(egui::SliderClamping::Edits)
                    .step_by(step)
                    .max_decimals(if step < 0.1 {
                        2
                    } else if step < 1. {
                        1
                    } else {
                        0
                    })
                    .suffix(unit),
            )
            .changed();
        changed.then_some(val)
    })
    .inner
}
fn motion_controls(ui: &mut Ui, c: &Config, v: &mut Value) {
    let current = motion(v);
    let slider = |ui: &mut Ui, label: &str, val, range, unit: &str| {
        parameter(ui, c.l(label), val, range, unit, 1.)
    };
    if let Some(speed) = slider(ui, "ui.chase", current.chase * 100., 50.0..=200.0, "%") {
        v["chaseSpeed"] = (speed / 100.).into();
    }
    ui.weak(c.l("ui.chaseHint"));
    ui.add_space(3.);
    if let Some(brake) = slider(ui, "ui.brake", current.brake * 100., 0.0..=200.0, "%") {
        v["brakeDistance"] = (brake / 100.).into();
    }
    ui.weak(c.l("ui.brakeHint"));
    ui.add_space(3.);
    if let Some(distance) = slider(
        ui,
        "ui.chaseDistance",
        current.chase_distance,
        24.0..=360.0,
        " px",
    ) {
        v["chaseDistance"] = distance.into();
    }
    let start = motion(v).chase_distance;
    if let Some(distance) = slider(
        ui,
        "ui.stopDistance",
        current.stop_distance.min(start),
        0.0..=start,
        " px",
    ) {
        v["stopDistance"] = distance.into();
    }
    ui.weak(c.l("ui.chaseDistanceHint"));
    ui.separator();
    title(ui, c.l("ui.roam"));
    ui.horizontal_wrapped(|ui| {
        if chip(ui, current.idle_seconds.is_none(), c.l("ui.autoTime")).clicked() {
            v.as_object_mut().unwrap().remove("idleSeconds");
        }
        if chip(ui, current.idle_seconds.is_some(), c.l("ui.fixedTime")).clicked()
            && current.idle_seconds.is_none()
        {
            v["idleSeconds"] = 6.into();
        }
    });
    if let Some(delay) = v["idleSeconds"].as_f64() {
        if let Some(seconds) = slider(ui, "ui.wait", delay, 1.0..=120.0, &c.l("ui.seconds")) {
            v["idleSeconds"] = seconds.into()
        }
        ui.weak(c.l("ui.fixedHint"));
    } else {
        ui.weak(c.l("ui.autoHint"));
    }
    ui.separator();
    if ui.button(c.l("ui.restoreMotion")).clicked() {
        for k in [
            "chaseSpeed",
            "brakeDistance",
            "chaseDistance",
            "stopDistance",
            "idleSeconds",
        ] {
            v.as_object_mut().unwrap().remove(k);
        }
    }
}

fn wheel_controls(ui: &mut Ui, c: &Config, v: &mut Value) -> Option<usize> {
    let wheel = motion(v).wheel;
    if let Some(x) = parameter(
        ui,
        c.l("ui.rollSpeed"),
        wheel.speed * 100.,
        25.0..=200.0,
        "%",
        1.,
    ) {
        v["rollSpeed"] = (x / 100.).into();
    }
    ui.weak(c.l(if follows(v) {
        "ui.rollHint"
    } else {
        "ui.rollPaused"
    }));
    ui.separator();
    if let Some(x) = parameter(
        ui,
        c.l("ui.turns"),
        wheel.turns as f64,
        1.0..=20.0,
        &c.l("ui.turnUnit"),
        1.,
    ) {
        v["dizzyTurns"] = (x as u32).into();
    }
    title(ui, c.l("ui.duration"));
    ui.horizontal_wrapped(|ui| {
        for (fixed, key) in [(false, "ui.adaptive"), (true, "ui.fixedDuration")] {
            if chip(ui, wheel.fixed == fixed, c.l(key)).clicked() {
                v["fixedDizzy"] = fixed.into()
            }
        }
    });
    let fixed = yes(v, "fixedDizzy");
    if let Some(x) = parameter(
        ui,
        c.l(if fixed {
            "ui.duration"
        } else {
            "ui.baseDuration"
        }),
        wheel.seconds,
        0.5..=10.,
        &c.l("ui.seconds"),
        0.1,
    ) {
        let seconds = (x * 10.).round() / 10.;
        v["dizzySeconds"] = seconds.into();
        v["dizzyMax"] = wheel.maximum.max(seconds).into();
    }
    let updated = motion(v).wheel;
    let unit = c.l("ui.seconds");
    if !fixed {
        if let Some(x) = parameter(
            ui,
            c.l("ui.perTurn"),
            updated.per_turn,
            0.05..=3.,
            &unit,
            0.05,
        ) {
            v["dizzyPerTurn"] = ((x * 100.).round() / 100.).into();
        }
        if let Some(x) = parameter(
            ui,
            c.l("ui.maxDuration"),
            updated.maximum,
            updated.seconds..=30.,
            &unit,
            0.1,
        ) {
            v["dizzyMax"] = ((x * 10.).round() / 10.).into();
        }
    }
    if let Some(x) = parameter(
        ui,
        c.l("ui.recovery"),
        updated.recovery,
        0.0..=10.,
        &unit,
        0.1,
    ) {
        v["dizzyRecovery"] = ((x * 10.).round() / 10.).into();
    }
    ui.weak(
        c.l(if fixed {
            "ui.fixedRollHint"
        } else {
            "ui.adaptiveHint"
        })
        .replace("{turns}", &updated.turns.to_string()),
    );
    ui.separator();
    let mut preview = None;
    ui.horizontal_wrapped(|ui| {
        if action(ui, c.l("ui.tryRoll")).clicked() {
            preview = Some(15)
        }
        if ui.button(c.l("ui.tryDizzy")).clicked() {
            preview = Some(22)
        }
        if ui.button(c.l("ui.restoreMotion")).clicked() {
            for k in [
                "rollSpeed",
                "dizzyTurns",
                "dizzySeconds",
                "fixedDizzy",
                "dizzyMax",
                "dizzyPerTurn",
                "dizzyRecovery",
            ] {
                v.as_object_mut().unwrap().remove(k);
            }
            preview = Some(0);
        }
    });
    #[cfg(target_os = "macos")]
    if !unix::mac::wheel_active() {
        ui.label(c.l("ui.macScroll"));
    }
    preview
}
fn routine_controls(ui: &mut Ui, c: &Config, v: &mut Value, ball: bool) {
    ui.weak(c.l("routine.hint"));
    let mut rules = routine(v);
    let cat = c.styles[c.selected()]["animal"] == "cat";
    let toy = index(TOYS, &v["toy"]) != 0;
    let naps = yes(v, "naps");
    let available = |h: Habit| h.available(cat, toy, ball, naps);
    let total: u32 = HABITS
        .into_iter()
        .filter(|h| available(*h))
        .map(|h| rules[h as usize].weight)
        .sum();
    let seconds = c.l("ui.seconds");
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 267.).clamp(60., 135.);
        ui.spacing_mut().interact_size = vec2(38., 22.);
        ui.spacing_mut().button_padding = vec2(5., 3.);
        egui::Grid::new("habit_settings")
            .striped(true)
            .spacing(vec2(9., 4.))
            .min_col_width(35.)
            .show(ui, |ui| {
                for key in ["activity", "weight", "chance", "duration"] {
                    ui.strong(c.l(&format!("routine.{key}")));
                }
                ui.end_row();
                for h in HABITS {
                    let r = &mut rules[h as usize];
                    let label = c.l(&format!("routine.{}", h.key()));
                    if available(h) {
                        ui.label(label);
                    } else {
                        ui.weak(label);
                    }
                    let chance = if available(h) && total > 0 {
                        format!("{:.1}%", 100. * r.weight as f64 / total as f64)
                    } else {
                        "—".to_owned()
                    };
                    if ui.add(egui::Slider::new(&mut r.weight, 0..=100)).changed() {
                        v["routine"][h.key()]["weight"] = r.weight.into();
                    }
                    ui.label(chance);
                    if ui
                        .add(
                            egui::DragValue::new(&mut r.seconds)
                                .speed(0.1)
                                .range(1.0..=h.max_seconds())
                                .max_decimals(1)
                                .suffix(&seconds),
                        )
                        .changed()
                    {
                        v["routine"][h.key()]["seconds"] = ((r.seconds * 10.).round() / 10.).into();
                    }
                    ui.end_row();
                }
            });
    });
    if total == 0 {
        ui.colored_label(Color32::DARK_RED, c.l("routine.empty"));
    }
    ui.weak(c.l("routine.needs"));
    if ui.button(c.l("routine.reset")).clicked() {
        v.as_object_mut().unwrap().remove("routine");
    }
}
