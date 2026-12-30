use super::*;
use cat_engine::{animation::*, rig::*};
use std::f32::consts::{PI, TAU};
use Action::*;
pub const ACTIONS: [Action; 17] = [
    Idle, Walk, Run, Sit, Loading, Sleep, Wake, LeftPaw, RightPaw, BothPaws, Drag, Fall, Purr,
    Stretch, Meow, Roll, Play,
];
pub const ANIMALS: &[&str] = &["cat", "fox", "bunny", "bear", "dog", "picture"];
pub const SLOTS: [(&str, &str, &[&str]); 5] = [
    (
        "hat",
        "hatColor",
        &["none", "santa", "crown", "sprout", "beret"],
    ),
    ("neck", "neckColor", &["none", "collar", "bow", "scarf"]),
    (
        "leftEar",
        "leftEarColor",
        &["none", "flower", "ribbon", "heart"],
    ),
    (
        "rightEar",
        "rightEarColor",
        &["none", "flower", "ribbon", "heart"],
    ),
    ("tail", "tailColor", &["none", "ribbon", "flower", "heart"]),
];
pub fn outfit(s: &Value) -> Value {
    let mut result = s["wear"].clone();
    let old = string(s, "accessory", "none");
    if !result.is_object() {
        result = json!({});
        if old == "santa" {
            result["hat"] = old.into();
            result["hatColor"] = string(s, "accessoryColor", "D8392F").into();
        } else if matches!(old, "bow" | "collar") {
            result["neck"] = old.into();
            result["neckColor"] = string(s, "accessoryColor", "D8392F").into();
        }
    }
    result
}
pub fn wear_default(item: &str) -> &'static str {
    match item {
        "crown" => "FFC033",
        "sprout" => "69BD45",
        "beret" => "7555B3",
        "scarf" => "34AFA3",
        "flower" => "FF95BF",
        "heart" => "FC476D",
        _ => "D8392F",
    }
}
pub fn save_outfit(s: &mut Value, w: Value) {
    // Keep one compatible item for the original clients.
    let (slot, key) = if w["neck"] == "none" || w["neck"].is_null() {
        ("hat", "hatColor")
    } else {
        ("neck", "neckColor")
    };
    let item = string(&w, slot, "none");
    s["accessory"] = if matches!(item, "collar" | "bow" | "santa") {
        item
    } else {
        "none"
    }
    .into();
    s["accessoryColor"] = string(&w, key, wear_default(item)).into();
    s["wear"] = w;
}
pub const TOYS: &[&str] = &["none", "any", "yarn", "mouse", "feather", "fish"];
pub fn rgb(s: &str) -> [u8; 3] {
    let x = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    [(x >> 16) as u8, (x >> 8) as u8, x as u8]
}
pub use cat_engine::gpu::COAT_KEYS;
pub fn coat_palette(s: &Value) -> cat_engine::gpu::CoatPalette {
    COAT_KEYS.map(|k| s["coatParts"][k].as_str().map(color).unwrap_or_default())
}
fn color(s: &str) -> [f32; 4] {
    let [r, g, b] = rgb(s).map(|v| v as f32 / 255.);
    [r, g, b, 1.]
}
pub(super) fn eye_colors(s: &Value) -> [[f32; 4]; 2] {
    paired_colors(s, "eye", "splitEyes", "leftEye", "rightEye", "E5B437")
}
pub(super) fn pupil_colors(s: &Value) -> [[f32; 4]; 2] {
    paired_colors(
        s,
        "pupil",
        "splitPupils",
        "leftPupil",
        "rightPupil",
        "050505",
    )
}
fn paired_colors(
    s: &Value,
    key: &str,
    split: &str,
    left: &str,
    right: &str,
    default: &str,
) -> [[f32; 4]; 2] {
    let common = string(s, key, default);
    if yes(s, split) {
        [left, right].map(|k| color(string(s, k, common)))
    } else {
        [color(common); 2]
    }
}
pub struct Model {
    yarn: yarn::View,
    pub desktop: bool,
    pub calling_start: f32,
    pub calling_until: f32,
    hit_map: Option<egui::ColorImage>,
    pub origin: egui::Pos2,
    pub viewport: egui::Vec2,
    pub frame: Option<egui::ColorImage>,
    pub t: f32,
    pub a: Action,
    pub pads: bool,
    phase: f32,
    roll: f32,
    p: Pose,
    v: Pose,
    toy: i32,
    pub tex: Option<egui::TextureHandle>,
    picture: String,
    pic: Option<egui::TextureHandle>,
}
impl Default for Model {
    fn default() -> Self {
        Self {
            desktop: false,
            calling_start: 0.,
            calling_until: 0.,
            hit_map: None,
            origin: egui::Pos2::ZERO,
            viewport: egui::Vec2::ZERO,
            frame: None,
            yarn: Default::default(),
            t: 0.,
            a: Idle,
            pads: false,
            phase: 0.,
            roll: 0.,
            p: rest(),
            v: Pose::default(),
            toy: 2,
            tex: None,
            picture: String::new(),
            pic: None,
        }
    }
}
impl Model {
    pub fn hit_cat(&self, p: Point) -> bool {
        let Some(im) = self.frame.as_ref().or(self.hit_map.as_ref()) else {
            return false;
        };
        let d = egui::pos2(p.x as f32, -p.y as f32) - self.origin;
        if d.x < 0. || d.y < 0. || d.x >= self.viewport.x || d.y >= self.viewport.y {
            return false;
        }
        let x = (d.x / self.viewport.x * im.width() as f32) as usize;
        let y = (d.y / self.viewport.y * im.height() as f32) as usize;
        x < im.width() && y < im.height() && im[(x, y)].a() > 64
    }
    pub fn draw(
        &mut self,
        ui: &egui::Ui,
        rect: egui::Rect,
        s: &Value,
        f: Frame,
        dt: f32,
        time: f32,
        toy: i32,
        opacity: f32,
        bones: bool,
        config: &Config,
    ) -> bool {
        self.frame = None;
        self.hit_map = None;
        let a = f.action;
        if self.a != a || f.restart != 0 {
            self.a = a;
            self.t = 0.;
            self.roll = 0.;
            self.toy = if toy == 1 {
                2 + (time * 1000.) as i32 % 4
            } else {
                toy
            };
            self.v.squash += match a {
                Run | Sit | Sleep => -1.5,
                Meow | Purr | BothPaws => 2.,
                _ => 0.,
            };
        }
        self.t += dt;
        if f.held != 0 && matches!(a, LeftPaw | RightPaw | BothPaws) {
            self.t = self.t.min(0.16)
        }
        let t = self.t;
        self.phase = (self.phase + dt * f.gait as f32).fract();
        if a == Roll {
            self.roll += dt * f.roll as f32
        } else {
            self.p.roll_y = (self.p.roll_y + PI).rem_euclid(TAU) - PI
        }
        let lift = if self.pads {
            smooth(t / 0.28) * smooth((2.5 - t) / 0.35)
        } else {
            0.
        };
        let heading = f.heading as f32;
        let mut pose_time = t.min(a.duration().unwrap_or(t));
        if f.batting != 0 || f.dizzy > 0. {
            pose_time = t;
        } else if (f.grooming != 0 || a == Stretch) && yes(&config.cfg, "customRoutine") {
            let habit = match f.grooming {
                1 => Habit::Paw,
                2 => Habit::Face,
                3 => Habit::Scratch,
                4 => Habit::Lick,
                _ => Habit::Bow,
            };
            let seconds = routine(&config.cfg)[habit as usize].seconds as f32;
            let period = if a == Stretch { 1.3 } else { 3.6 };
            let cycles = (seconds / period).round().max(1.);
            pose_time = (t / seconds * cycles).fract() * period;
        }
        let goal = target_with_recovery(
            Params {
                act: a,
                groom: f.grooming,
                toy: self.toy,
                batting: f.batting,
                t: pose_time,
                time,
                phase: self.phase,
                heading,
                wheel_dizzy_for: f.dizzy as _,
                roll_angle: self.roll,
                push: f.push as _,
                turn_rate: f.turn as _,
                blink_at: time - time % 3.71 + 3.55,
                twitch_at: time - time % 5.19 + 4.94,
                skid: f.skid as _,
                pad_lift: lift,
                look_at: f.gaze as _,
            },
            if f.dizzy > 0. {
                motion(&config.cfg).wheel.recovery as f32
            } else {
                1.5
            },
        );
        let rate = match a {
            LeftPaw | RightPaw | BothPaws => 46.,
            Lift | ShakeHead => 44.,
            Walk | Run | Drag | Roll => 34.,
            Sleep | Sit | Loading => 11.,
            Play => 24.,
            _ => 19.,
        };
        unsafe { cat_spring(&mut self.p, &mut self.v, &goal, rate, dt) }
        let angle = heading
            + match a {
                Purr => smooth(t / 2.) * TAU,
                Fall => smooth(t / 0.8) * 2. * TAU,
                _ => 0.,
            };
        let n = |k: &str| num(s, k, 1.) as f32;
        let animal = index(ANIMALS, &s["animal"]);
        let wear = outfit(s);
        let shape = Shape {
            animal,
            accessory: match string(&wear, "neck", "none") {
                "collar" => 1,
                "bow" => 2,
                "scarf" => 4,
                _ => 0,
            },
            grooming: f.grooming,
            heading: angle,
            time,
            chub: n("chub"),
            head: n("head"),
            ears: n("ears"),
            tail: n("tail"),
            fluff: n("fluff"),
        };
        let mut g: Geometry = unsafe { std::mem::zeroed() };
        cat_rig(&self.p, &shape, &mut g);
        let scale = rect.width() / 240.;
        let pos = |x, y| rect.min + egui::vec2(x, 220. - y) * scale;
        let painter = ui.painter().with_clip_rect(rect);
        let tint = egui::Color32::WHITE.gamma_multiply(opacity);
        let text = |p, size, c: [u8; 3], w: &str| {
            painter.text(
                p,
                egui::Align2::CENTER_CENTER,
                w,
                egui::FontId::proportional(size * scale),
                egui::Color32::from_rgb(c[0], c[1], c[2]).gamma_multiply(opacity),
            );
        };
        let spot = spot(self.toy, t);
        let ball = if a == Play && self.toy == 2 && f.batting == 0 {
            let mut rot = yarn::Rotation::default();
            rot.roll(spot.turn * angle.sin(), -spot.turn * angle.cos());
            Some(
                self.yarn.update(
                    ui.ctx(),
                    rot,
                    (38. * scale * ui.ctx().pixels_per_point())
                        .round()
                        .clamp(40., 160.) as usize,
                ),
            )
        } else {
            None
        };
        if let Some(ball) = ball {
            let (sn, cs) = angle.sin_cos();
            let q = spot.p;
            let loc = pos(
                120. + q.x * cs - q.y * sn,
                58. + 0.42 * (q.x * sn + q.y * cs) + 0.9075 * q.z,
            );
            egui::Image::new(ball).tint(tint).paint_at(
                ui,
                egui::Rect::from_center_size(loc, egui::Vec2::splat(38. * scale * smooth(t * 5.))),
            );
        }
        let has_toy = a == Play && (3..=5).contains(&self.toy) && f.batting == 0;
        let mut scene = Vec::new();
        let mut parts = &g.parts[..g.count as usize];
        let extras = SLOTS
            .iter()
            .any(|(slot, _, items)| *slot != "neck" && index(items, &wear[*slot]) > 0);
        if has_toy || (extras && animal != 5) {
            scene.reserve(192);
            if animal != 5 {
                scene.extend_from_slice(parts);
                for (slot, key, items) in SLOTS {
                    if slot != "neck" && index(items, &wear[slot]) > 0 {
                        let item = string(&wear, slot, "none");
                        append_wear(
                            &mut scene,
                            &g,
                            slot,
                            item,
                            rgb(string(&wear, key, wear_default(item))),
                            time,
                        );
                    }
                }
            }
            if has_toy {
                append_toy(&mut scene, self.toy, t, angle);
            }
            parts = &scene;
        }
        let head = pos(g.head[0], g.head[1]);
        if animal == 5 {
            let file = string(s, "imageFile", "");
            if file != self.picture {
                self.picture = file.into();
                self.pic = std::path::Path::new(file)
                    .file_name()
                    .filter(|name| *name == file)
                    .and_then(|_| image::open(config.dir.join(file)).ok())
                    .map(|pic| texture(ui.ctx(), pic.thumbnail(512, 512).to_rgba8()));
            }
            let loc = pos(
                120.,
                100. + self.p.lift
                    + self.p.squash * 5.
                    + (self.phase * TAU).sin() * if matches!(a, Walk | Run) { 6. } else { 0. },
            );
            if let Some(pic) = &self.pic {
                let size = pic.size_vec2();
                egui::Image::new(pic)
                    .tint(tint)
                    .rotate(self.p.roll_y, egui::Vec2::splat(0.5))
                    .paint_at(
                        ui,
                        egui::Rect::from_center_size(loc, size * (90. * scale / size.max_elem())),
                    )
            } else {
                text(loc, 72., [48, 114, 77], string(s, "emoji", "🐸"))
            }
        }
        if animal != 5 || has_toy {
            let eyes = match a {
                _ if f.dizzy > 0. && t < f.dizzy as f32 => 3.,
                Fall if f.dizzy == 0. => 3.,
                Sleep if t > 0.8 => 2.,
                Wake if t < 0.55 => 2.,
                Stretch if (0.35..0.95).contains(&pose_time) => 2.,
                Sit if f.grooming != 0 && (0.62..3.1).contains(&pose_time) => 2.,
                Purr | Meow => 1.,
                _ => 0.,
            };
            let c = |k| color(string(s, k, "000000"));
            let fur = c("fur");
            let [left_eye, right_eye] = eye_colors(s);
            let [left_pupil, right_pupil] = pupil_colors(s);
            let mut line = fur;
            for x in &mut line[..3] {
                *x = if fur[0] * 0.299 + fur[1] * 0.587 + fur[2] * 0.114 < 0.25 {
                    *x + (1. - *x) * 0.26
                } else {
                    *x * 0.72
                }
            }
            let mut pad = color(string(s, "padColor", "FF91AB"));
            pad[3] = 0.;
            if s["padColor"] == "calico" {
                pad = color("FF91AB")
            }
            let size = (scale * ui.ctx().pixels_per_point() * 20.)
                .round()
                .clamp(5., 60.) as u32;
            let (w, h) = (12 * size, 11 * size);
            let u = [
                [size as f32 / 20., h as f32, parts.len() as f32, time],
                g.head,
                g.forward,
                g.left,
                g.up,
                fur,
                c("fur2"),
                left_eye,
                left_pupil,
                c("outline"),
                line,
                c("inner"),
                color(string(
                    &wear,
                    "neckColor",
                    wear_default(string(&wear, "neck", "none")),
                )),
                color(string(
                    s,
                    "noseColor",
                    if matches!(animal, 0 | 2) {
                        "ED808C"
                    } else {
                        "1A1212"
                    },
                )),
                pad,
                right_eye,
                [
                    num(s, "pattern", 0.) as f32,
                    3.4 * n("outlineWidth"),
                    eyes,
                    self.p.eye_open,
                ],
                [
                    if self.desktop && time < self.calling_until {
                        let remaining = self.calling_until - time;
                        self.p.mouth.max(
                            smooth((time - self.calling_start) / 0.10) * smooth(remaining / 0.24),
                        )
                    } else {
                        self.p.mouth
                    },
                    if a == Loading {
                        (time * 1.1).fract()
                    } else {
                        -1.
                    },
                    (yes(s, "nose") || matches!(animal, 1 | 4)) as i32 as f32,
                    n("eyeSize"),
                ],
                [0.17, n("pupilSize"), animal as f32, 0.],
                right_pupil,
            ];
            let mut pixels = vec![0; (w * h * 4) as usize];
            if cat_engine::gpu::render_with_coat(w, h, &u, &coat_palette(s), parts, &mut pixels) < 0
            {
                return false;
            }
            for px in pixels.chunks_exact_mut(4) {
                px.swap(0, 2)
            }
            let im = egui::ColorImage::from_rgba_premultiplied([w as _, h as _], &pixels);
            // Ordinary desktop poses can go straight to the layered window.
            // Only additional painter effects need the composited egui frame.
            #[cfg(windows)]
            if self.desktop
                && animal != 5
                && (a != Play || has_toy)
                && !eyes_dizzy(f, t)
                && !matches!(
                    a,
                    Sleep | Meow | Purr | LeftPaw | RightPaw | BothPaws | Lift
                )
            {
                let mut im = im;
                if opacity < 1. {
                    for px in &mut im.pixels {
                        *px = px.gamma_multiply(opacity)
                    }
                }
                self.frame = Some(im);
                return true;
            }
            if self.desktop
                && (!follows(&config.cfg) || shell::trigger_choice(&config.cfg, "click") != "off")
            {
                self.hit_map = Some(im.clone());
            }
            let tex = match &mut self.tex {
                Some(tex) => {
                    tex.set(im, Default::default());
                    tex
                }
                None => self
                    .tex
                    .insert(ui.ctx().load_texture("cat", im, Default::default())),
            };
            painter.image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                tint,
            );
            if bones && animal != 5 {
                for range in [
                    0..4,
                    4..8,
                    8..12,
                    12..16,
                    16..18 + g.tail_len.min(18) as usize,
                    36..41,
                    41..47,
                ] {
                    let pts = g.bones[range].iter().map(|v| pos(v[0], v[1])).collect();
                    painter.add(egui::Shape::line(
                        pts,
                        egui::Stroke::new(1.5_f32, egui::Color32::LIGHT_BLUE),
                    ));
                }
            }
        }
        if a == Lift {
            let neck = cat_engine::behavior::scruff(angle as f64);
            let anchor = pos(120. + neck.x as f32, 58. + neck.y as f32);
            pinch_glove(&painter, anchor, angle.cos().signum(), scale, opacity, t);
        }
        let above = head - egui::vec2(0., 42. * scale);
        let accent = rgb(string(s, "accent", "E5B437"));
        match a {
            LeftPaw | RightPaw | BothPaws if (0.09..0.39).contains(&t) => {
                let progress = (t - 0.09) / 0.30;
                let center = pos(g.paw[0], g.paw[1]);
                let way = (angle.sin() * 0.42).atan2(angle.cos());
                for i in -2..=2 {
                    let a = way + i as f32 * 0.5;
                    let dir = egui::vec2(a.cos(), -a.sin() * 0.75) * scale;
                    let start = center + dir * (9. + 7. * progress);
                    let line = [start, start + dir * (7. - 4. * progress)];
                    for (width, c) in [(3.4, egui::Color32::WHITE), (1.7, egui::Color32::BLACK)] {
                        painter.line_segment(
                            line,
                            egui::Stroke::new(
                                width * scale,
                                c.gamma_multiply(opacity * (1. - progress)),
                            ),
                        );
                    }
                }
            }
            Sleep if t > 1.2 => {
                for i in 0..3 {
                    let q = ((t - 1.2) / 2.7 + i as f32 / 3.).fract();
                    text(
                        above + egui::vec2(12. + 17. * q, -30. * q) * scale,
                        9. + 9. * q,
                        accent,
                        "Z",
                    );
                }
            }
            Purr => {
                for i in 0..4 {
                    let q = t / 1.5 - i as f32 * 0.16;
                    if (0.0..1.).contains(&q) {
                        let dx = (17. + i as f32 * 4.) * if i % 2 == 0 { 1. } else { -1. };
                        text(
                            above + egui::vec2(dx + 2. * (q * 8.).sin(), 12. - q * 34.) * scale,
                            18. * (1. - q * q),
                            accent,
                            "♥",
                        );
                    }
                }
            }
            Meow if t < 1.1 => {
                let w = string(s, "word", "MEOW!");
                let k = smooth(t / 0.12) * smooth((1.1 - t) / 0.18);
                let width = (w.chars().count() as f32 * 16. + 22.).clamp(62., 208.);
                let size = egui::vec2(width, 34.) * scale * k;
                let loc = egui::pos2(
                    above
                        .x
                        .clamp(rect.left() + size.x / 2., rect.right() - size.x / 2.),
                    above.y.max(rect.top() + size.y / 2.),
                );
                let bubble = egui::Rect::from_center_size(loc, size);
                painter.rect_filled(bubble, 16., egui::Color32::WHITE.gamma_multiply(opacity));
                painter.rect_stroke(
                    bubble,
                    16.,
                    egui::Stroke::new(2. * scale, egui::Color32::BLACK.gamma_multiply(opacity)),
                    egui::StrokeKind::Inside,
                );
                text(loc, 18. * k, [30, 22, 22], w)
            }
            _ if eyes_dizzy(f, t) => {
                for i in 0..3 {
                    let b = time * 4. + i as f32 * TAU / 3.;
                    text(
                        above + egui::vec2(b.cos() * 25., b.sin() * 7.) * scale,
                        14.,
                        accent,
                        "★",
                    )
                }
            }
            _ => (),
        }
        true
    }
}
fn eyes_dizzy(f: Frame, t: f32) -> bool {
    f.dizzy as f32 > t || f.action == Fall
}

impl Model {
    pub fn reset_spin(&mut self) {
        self.roll = 0.
    }
}

fn pinch_glove(
    painter: &egui::Painter,
    anchor: egui::Pos2,
    side: f32,
    scale: f32,
    opacity: f32,
    t: f32,
) {
    let point = |x: f32, y: f32| anchor + egui::vec2(side * x, y) * scale;
    let rgb = |r, g, b| egui::Color32::from_rgb(r, g, b).gamma_multiply(opacity);
    let ink = rgb(78, 53, 55);
    let ivory = rgb(255, 249, 237);
    let shade = rgb(241, 213, 193);
    let opening = 5. * (1. - smooth(t / 0.16));
    // Round caps keep each knuckle continuous even at small desktop sizes.
    let stroke = |path: &[(f32, f32)], radius: f32, color: egui::Color32| {
        for &(x, y) in path {
            painter.circle_filled(point(x, y), radius * scale, color);
        }
        for ab in path.windows(2) {
            painter.line_segment(
                [point(ab[0].0, ab[0].1), point(ab[1].0, ab[1].1)],
                egui::Stroke::new(2. * radius * scale, color),
            );
        }
    };
    // Curled little, ring and middle fingers behind the palm.
    for (x, y) in [(-26., -16.), (-22., -13.), (-17., -11.)] {
        let shape = [(x - 1., y - 6.), (x, y), (x + 3., y + 2.)];
        stroke(&shape, 5.5, ink);
        stroke(&shape, 3.6, shade);
    }
    let palm = [(-23., -26.), (-17., -22.), (-12., -21.)];
    let index = [
        (-15., -25.),
        (-5., -24.),
        (4. + opening, -18.),
        (7. + opening, -12.),
        (5. + opening, -4.),
    ];
    let thumb = [(-18., -19.), (-15., -12.), (-10., -5.), (-4. - opening, 0.)];
    for (edge, color) in [(2., ink), (0., ivory)] {
        stroke(&palm, 9.5 + edge, color);
        stroke(&index, 4.7 + edge, color);
        stroke(&thumb, 5.1 + edge, color);
    }
    stroke(
        &[(-9., -17.), (-5., -15.), (-3., -11.)],
        1.,
        rgb(156, 106, 93),
    );
    stroke(
        &[(-15., -10.), (-10., -5.), (-6. - opening, -3.)],
        1.1,
        shade,
    );
    let cuff = [(-33., -23.), (-24., -36.)];
    stroke(&cuff, 6.1, ink);
    stroke(&cuff, 4.1, rgb(246, 131, 146));
    stroke(&[(-33., -24.), (-27., -33.)], 1., rgb(255, 202, 202));
}
