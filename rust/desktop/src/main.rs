#![cfg_attr(windows, windows_subsystem = "windows")]
use cat_engine::behavior::{Action, Behavior, Frame, Input, Point};
use eframe::egui;
use serde_json::{json, Value};
use std::time::{Duration, Instant};
mod config;
#[cfg(target_os = "linux")]
mod gnome;
mod render;
mod studio;
#[cfg(windows)]
mod win;
use config::*;
use render::*;
#[cfg(windows)]
use win::System;

mod purr;
mod shell;
#[cfg(not(windows))]
mod unix;
mod yarn;
use egui::{pos2, vec2, ViewportBuilder as Window, ViewportCommand as Cmd, ViewportId as Id};
use std::{fs, path::Path};
#[cfg(not(windows))]
use unix::System;
fn app_icon() -> std::sync::Arc<egui::IconData> {
    static ICON: std::sync::OnceLock<std::sync::Arc<egui::IconData>> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        std::sync::Arc::new(
            eframe::icon_data::from_png_bytes(include_bytes!("../assets/pawly-128.png")).unwrap(),
        )
    })
    .clone()
}
fn overlay(name: &str, size: [f32; 2], pass: bool) -> Window {
    Window::default()
        .with_title(name)
        .with_inner_size(size)
        .with_decorations(false)
        .with_transparent(true)
        .with_mouse_passthrough(pass)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(false)
        .with_resizable(false)
}
fn fonts(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::light());
    let mut fonts = egui::FontDefinitions::default();
    for (i, paths) in [
        &[
            "C:/Windows/Fonts/msyh.ttc",
            "/System/Library/Fonts/PingFang.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/google-noto-sans-cjk-fonts/NotoSansCJK-Regular.ttc",
        ][..],
        &[
            "C:/Windows/Fonts/seguiemj.ttf",
            "/usr/share/fonts/truetype/noto/NotoEmoji-Regular.ttf",
            "/System/Library/Fonts/Apple Symbols.ttf",
        ][..],
    ]
    .iter()
    .enumerate()
    {
        if let Some(data) = paths.iter().find_map(|p| fs::read(p).ok()) {
            let name = format!("fallback{i}");
            fonts
                .font_data
                .insert(name.clone(), egui::FontData::from_owned(data).into());
            for f in fonts.families.values_mut() {
                f.push(name.clone())
            }
        }
    }
    ctx.set_fonts(fonts)
}
fn capture(ctx: &egui::Context, dir: &Path, name: &str, request: bool) {
    if request {
        ctx.send_viewport_cmd(Cmd::Screenshot(Default::default()))
    }
    ctx.input(|input| {
        for e in &input.events {
            if let egui::Event::Screenshot { image, .. } = e {
                let bytes: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                let _ = image::save_buffer(
                    dir.join(format!("{name}.png")),
                    &bytes,
                    image.width() as _,
                    image.height() as _,
                    image::ColorType::Rgba8,
                );
            }
        }
    })
}
struct App {
    #[cfg(windows)]
    layer: win::Layer,
    #[cfg(windows)]
    yarn: win::Yarn,
    #[cfg(not(windows))]
    yarn: yarn::View,
    c: Config,
    studio: studio::Studio,
    open: bool,
    focus: bool,
    sys: Option<System>,
    tray: Option<tray_icon::TrayIcon>,
    start: Instant,
    last: Instant,
    save: Instant,
    icons: Vec<egui::TextureHandle>,
    model: Model,
    brain: Behavior,
    interactions: shell::Interactions,
    purr: purr::Player,
    ball: Option<shell::Ball>,
    smoke: bool,
    count: u64,
    dpi: f64,
    independent_bounds: Option<(Point, Point)>,
    fade: f32,
    menu_key: String,
}
impl App {
    // Both the native window and the GNOME Shell worker use the same simulation.
    fn advance(
        &mut self,
        ctx: &egui::Context,
        mut m: Input,
        away: bool,
        time: f32,
        dpi: f64,
    ) -> (Input, Frame, f32, egui::Pos2) {
        #[cfg(windows)]
        let _ = ctx;
        let c = &mut self.c;
        let dt = m.dt;
        let on = yes(&c.cfg, "enabled");
        m.size = num(&c.cfg, "size", 72.).clamp(36., 150.) / 100.;
        m.toy = index(TOYS, &c.cfg["toy"]);
        m.roam = yes(&c.cfg, "hideTyping") as _;
        m.sleep = yes(&c.cfg, "naps") as _;
        m.cat = (c.styles[c.selected()]["animal"] == "cat") as _;
        let settings = motion(&c.cfg);
        if self.dpi != dpi {
            let pos = if self.dpi > 0. && !settings.follow {
                self.brain.position() * (self.dpi / dpi)
            } else {
                m.cursor
            };
            self.dpi = dpi;
            self.brain.jump(pos);
            self.independent_bounds = None;
        }
        // Keep roaming on the cat's display when the pointer moves to another one.
        if settings.follow || self.brain.carrying() {
            self.independent_bounds = None;
        } else {
            let bounds = self.independent_bounds.get_or_insert((m.min, m.max));
            #[cfg(windows)]
            if !self.smoke {
                if let Some(area) = win::work_area(self.brain.position(), dpi) {
                    *bounds = area;
                }
            }
            #[cfg(target_os = "macos")]
            if let Some(area) = unix::mac::work_area(self.brain.position()) {
                *bounds = area;
            }
            (m.min, m.max) = *bounds;
        }
        if std::mem::take(&mut self.studio.ball) || self.smoke && self.count == 2 {
            self.ball = if self.ball.is_some() {
                None
            } else {
                Some(shell::Ball::toss(m.cursor, time))
            }
        }
        #[cfg(windows)]
        {
            let (grab, remove) = self.yarn.input();
            if remove {
                self.ball = None
            } else if grab {
                if let Some(b) = &mut self.ball {
                    b.grabbed = true;
                    b.vel = Point::default();
                }
            }
        }
        if on {
            if let Some(b) = &mut self.ball {
                let bounds = (m.min, m.max);
                #[cfg(windows)]
                let bounds = if self.smoke {
                    bounds
                } else {
                    win::work_area(b.pos, dpi).unwrap_or(bounds)
                };
                #[cfg(target_os = "macos")]
                let bounds = if b.grabbed {
                    bounds
                } else {
                    unix::mac::work_area(b.pos).unwrap_or(bounds)
                };
                b.step(&m, bounds);
                // Do not send the cat to another display when the pointer crosses a seam.
                m.has_ball = (!b.grabbed
                    && b.pos.x >= m.min.x
                    && b.pos.x <= m.max.x
                    && b.pos.y >= m.min.y
                    && b.pos.y <= m.max.y) as _;
                m.ball = b.pos;
            }
        }
        self.brain.set_motion(settings);
        let grab_enabled = on && !away && !settings.follow && !self.smoke;
        #[cfg(windows)]
        let pressed = self.layer.cat_press(grab_enabled, dpi);
        #[cfg(not(windows))]
        let pressed = {
            let over = grab_enabled && self.model.hit_cat(m.cursor);
            ctx.send_viewport_cmd(Cmd::MousePassthrough(!over && !self.brain.carrying()));
            (over && m.clicks & 1 != 0).then_some(m.cursor)
        };
        if !grab_enabled {
            self.brain.cancel_carry();
        } else if let Some(at) = pressed {
            self.brain.press_cat(at);
        }
        let live = on && !away && !self.smoke;
        let cat = live && m.cat != 0;
        if cat && shell::trigger_choice(&c.cfg, "volume") == "off" {
            m.volume = -1.;
        }
        let hit = if settings.follow {
            (m.clicks & 1 != 0 && self.model.hit_cat(m.cursor)).then_some(m.cursor)
        } else {
            pressed
        };
        let f = self.brain.step(&m);
        let asleep = cat
            && f.action == Action::Sleep
            && self.model.a == Action::Sleep
            && self.model.t >= 0.45;
        let preview = !self.smoke
            && self.open
            && self
                .studio
                .purr_until
                .is_some_and(|until| Instant::now() < until);
        self.purr.update(&c.cfg, asleep, preview);
        if cat && yes(&c.cfg, "sounds") {
            let carrying = self.brain.carrying();
            let roaming = self.brain.roaming() && !matches!(f.action, Action::Sleep | Action::Wake);
            if f.action == Action::ShakeHead && f.restart != 0 {
                self.interactions.released();
            }
            let event = self.interactions.step(
                &c.cfg,
                hit,
                m.cursor,
                m.buttons & 1 != 0,
                carrying,
                roaming,
                dt,
            );
            if f.cue == Action::Meow as i32 {
                shell::cat_call(&c.cfg, shell::resolved_voice(&c.cfg, "volume"), false);
            } else if let Some(event) = event.filter(|e| shell::trigger_choice(&c.cfg, e) != "off")
            {
                if let Some(seconds) = shell::cat_call(
                    &c.cfg,
                    shell::resolved_voice(&c.cfg, event),
                    event == "drop",
                ) {
                    self.model.calling_until = time + seconds;
                    self.model.calling_start = time;
                } else if event == "drop" {
                    self.interactions.released();
                } else if event == "drag" {
                    self.interactions.defer_drag();
                }
            } else if f.cue >= 0 {
                shell::sound(c, f.cue);
            }
        } else {
            self.interactions = Default::default();
            if live && f.cue >= 0 {
                shell::sound(c, f.cue);
            }
        }
        self.fade += ((if away { 0. } else { 1. }) - self.fade) * (1. - (-10. * dt as f32).exp());
        let k = (m.size * f.shrink) as f32;
        let loc = pos2(f.pos.x as f32 - 120. * k, -f.pos.y as f32 - 162. * k);
        (m, f, k, loc)
    }

    fn new(ctx: &egui::Context, c: Config, smoke: bool, open: bool, native: bool) -> Self {
        fonts(ctx);
        let now = Instant::now();
        let mut icons = vec![texture(ctx, yarn::icon(72))];
        for data in [
            include_bytes!("../assets/mouse.png").as_slice(),
            include_bytes!("../assets/feather.png"),
            include_bytes!("../assets/fish.png"),
        ] {
            icons.push(texture(
                ctx,
                image::load_from_memory(data).unwrap().into_rgba8(),
            ));
        }
        let mut studio = studio::Studio::default();
        studio.tab = 7;
        studio.gnome = !native;
        studio.ball = !smoke && std::env::args().any(|arg| arg == "--yarn");
        if native && !smoke {
            studio.login = std::env::current_exe().ok().and_then(|p| {
                let path = p.to_str()?;
                let path = if cfg!(windows) {
                    format!("\"{path}\"")
                } else {
                    path.to_owned()
                };
                let entry = |name: &str| {
                    auto_launch::AutoLaunchBuilder::new()
                        .set_app_name(name)
                        .set_app_path(&path)
                        .set_use_launch_agent(true)
                        .set_args(&["--background"])
                        .build()
                        .ok()
                };
                let login = entry("Pawly")?;
                if let Some(old) = entry("Cat Cursor Rust") {
                    if old.is_enabled().unwrap_or(false) && !login.is_enabled().unwrap_or(false) {
                        if login.enable().is_err() {
                            return Some(old);
                        }
                        if old.disable().is_err() {
                            let _ = login.disable();
                            return Some(old);
                        }
                    }
                }
                Some(login)
            });
            studio.startup = studio
                .login
                .as_ref()
                .is_some_and(|l| l.is_enabled().unwrap_or(false));
        }
        let tray = native.then(|| shell::tray(&c)).flatten();
        let sys = (native && !smoke).then(|| System::new(&c.dir));
        let open = open || (native && tray.is_none());
        Self {
            #[cfg(windows)]
            layer: win::Layer::new(),
            #[cfg(windows)]
            yarn: win::Yarn::new(),
            #[cfg(not(windows))]
            yarn: Default::default(),
            c,
            studio,
            sys,
            open,
            focus: true,
            tray,
            start: now,
            last: now,
            save: now,
            icons,
            model: Default::default(),
            interactions: Default::default(),
            purr: Default::default(),
            brain: Behavior::new(std::process::id() as u64),
            ball: None,
            smoke,
            count: 0,
            dpi: 0.,
            independent_bounds: None,
            fade: 1.,
            menu_key: String::new(),
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let time = self.start.elapsed().as_secs_f32();
        let dt = self.last.elapsed().as_secs_f64().clamp(0.001, 0.05);
        self.last = Instant::now();
        if self.smoke && self.count >= 30 {
            #[cfg(windows)]
            {
                self.layer.hide();
                self.yarn.hide();
            }
            let size = if self.count < 120 || self.count >= 268 {
                vec2(1100., 760.)
            } else {
                vec2(940., 650.)
            };
            ctx.send_viewport_cmd(Cmd::InnerSize(size));
            let (page, name, shot) = match self.count {
                0..=61 => (7, "settings", 52),
                62..=99 => (1, "pads", 93),
                100..=119 => (4, "cursor", 115),
                120..=139 => (6, "play", 135),
                140..=149 => (0, "coat", 147),
                150..=159 => (0, "coat-parts", 157),
                160..=179 => (2, "body", 175),
                180..=199 => (3, "extras", 195),
                200..=209 => (5, "general", 207),
                210..=214 => (10, "triggers", 211),
                215..=219 => (10, "voices", 216),
                220..=239 => (8, "motion", 235),
                240..=267 => (9, "wheel", 261),
                268..=279 => (6, "mouse-front", 275),
                280..=291 => (6, "mouse-side", 287),
                292..=304 => (6, "mouse-back", 299),
                305..=324 => (6, "feather-back", 321),
                325..=344 => (6, "fish-back", 341),
                345..=364 => (6, "fish-held", 361),
                365..=384 => (6, "yarn-back", 381),
                385..=408 => (6, "wash", 403),
                409..=433 => (6, "lift", 429),
                434..=458 => (6, "shake", 451),
                459..=483 => (6, "swing-left", 479),
                484..=509 => (6, "swing-right", 503),
                510..=533 => (1, "pads-front", 529),
                534..=557 => (1, "pads-side", 553),
                558..=582 => (1, "pads-back", 577),
                583..=608 => (6, "feather-front", 604),
                609..=633 => (6, "fish-front", 629),
                634..=658 => (6, "mouse-caught", 654),
                659..=684 => (6, "fish-side", 679),
                _ => (1, "eyes", 707),
            };
            self.studio.voice_defaults = name == "voices";
            if self.count == 150 || self.count == 160 {
                ctx.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new("coatGroup"),
                        if self.count == 150 { 1usize } else { 0 },
                    )
                });
            }
            if self.studio.tab != page {
                self.studio.tab = page;
                self.studio.act = match page {
                    1 => 23,
                    6 => 16,
                    9 => 15,
                    _ => 0,
                };
                self.studio.model.pads = page == 1 && name != "eyes";
                self.studio.model.t = 0.;
            }
            if self.count >= 268 {
                let (act, heading, t) = match name {
                    "eyes" => (0, -std::f32::consts::FRAC_PI_2, 1.),
                    "pads-front" => (23, -std::f32::consts::FRAC_PI_2, 1.),
                    "pads-side" => (23, 0., 1.),
                    "pads-back" => (23, std::f32::consts::FRAC_PI_2, 1.),
                    "feather-front" => (26, -1.42, 0.65),
                    "fish-front" => (27, -1.72, 0.32),
                    "mouse-caught" => (25, -1.57, 3.7),
                    "fish-side" => (27, -0.4, 3.1),
                    "mouse-front" => (25, -1.57, 0.62),
                    "mouse-side" => (25, 0., 0.62),
                    "mouse-back" => (25, 1.57, 0.62),
                    "feather-back" => (26, 1.57, 0.6),
                    "fish-back" => (27, 1.57, 0.12),
                    "fish-held" => (27, 1.57, 3.1),
                    "yarn-back" => (24, 1.57, 0.52),
                    "lift" => (28, 0., 1.1),
                    "swing-left" => (28, 0., 3.665),
                    "swing-right" => (28, 0., 2.618),
                    "shake" => (29, -0.54, 0.48),
                    _ => (18, -1.95, 1.76),
                };
                self.studio.turn = if act == 28 { heading } else { 1.95 + heading };
                self.studio.model.t = if self.studio.act == act { t } else { 0. };
                self.studio.act = act;
            }
            self.studio.show(
                ctx,
                &mut self.c,
                &self.icons,
                1. / 45.,
                time,
                self.ball.is_some(),
            );
            capture(ctx, &self.c.dir, name, self.count == shot);
            self.count += 1;
            if self.count > 712 {
                ctx.send_viewport_cmd(Cmd::Close)
            }
            ctx.request_repaint_after(Duration::from_millis(14));
            return;
        }
        let was = self.open;
        if self.smoke && self.count == 15 {
            self.open = false
        }
        if self.smoke && self.count == 22 {
            self.open = true
        }
        if self.smoke && self.count == 26 {
            let _ = fs::write(
                self.c.dir.join("integration.json"),
                json!({"tray":self.tray.is_some(),"settings":self.open,"ball":self.ball.is_some()})
                    .to_string(),
            );
        }
        shell::events(&mut self.c, &mut self.open, &mut self.studio);
        if self.count % 12 == 0
            && self.c.dir.join("show-rust").is_file()
            && fs::remove_file(self.c.dir.join("show-rust")).is_ok()
        {
            self.open = true;
            self.focus = true
        }
        self.focus |= !was && self.open;
        #[cfg(target_os = "macos")]
        let dpi = 1.; // Cocoa window and pointer coordinates are already in logical points.
        #[cfg(not(target_os = "macos"))]
        let dpi = ctx.pixels_per_point() as f64;
        let mut m = Input {
            dt,
            elapsed: self.model.t as f64,
            volume: -1.,
            min: Point { x: 0., y: -900. },
            max: Point { x: 1440., y: 0. },
            cursor: Point {
                x: 204. + (time * 3.).sin() as f64 * 90.,
                y: -320.,
            },
            ..Default::default()
        };
        let (hot, away) = self
            .sys
            .as_mut()
            .map(|s| s.poll(&mut m, dpi))
            .unwrap_or_default();
        let c = &mut self.c;
        if hot {
            c.cfg["enabled"] = (!yes(&c.cfg, "enabled")).into();
            c.dirty = true
        }
        let on = yes(&c.cfg, "enabled");
        let (m, f, k, loc) = self.advance(ctx, m, away, time, dpi);
        let c = &mut self.c;
        #[cfg(not(windows))]
        if on
            && ctx.input(|i| {
                i.viewport()
                    .outer_rect
                    .is_none_or(|r| r.min.distance(loc) > 0.75)
            })
        {
            ctx.send_viewport_cmd(Cmd::OuterPosition(loc));
        }
        let size = vec2(240., 220.) * k;
        if (ctx.screen_rect().size() - size).length() > 1.5 {
            ctx.send_viewport_cmd(Cmd::InnerSize(size))
        }
        let mut ready = false;
        self.model.desktop = true;
        self.model.origin = loc;
        self.model.viewport = size;
        if on && self.fade > 0.01 {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ctx, |ui| {
                    ready = self.model.draw(
                        ui,
                        egui::Rect::from_min_size(egui::Pos2::ZERO, size),
                        &c.styles[c.selected()],
                        f,
                        dt as _,
                        time,
                        m.toy,
                        self.fade * num(&c.cfg, "opacity", 1.).clamp(0.3, 1.) as f32,
                        false,
                        c,
                    );
                });
        }
        #[cfg(windows)]
        let ready = self
            .layer
            .present(ctx, ready, loc, self.model.frame.as_ref());
        if let Some(sys) = &mut self.sys {
            sys.cursor(
                #[cfg(not(windows))]
                ctx,
                &c.cfg,
                !ready || away || !yes(&c.cfg, "hidePointer"),
                !yes(&c.cfg, "showDot") || f.typing != 0,
            )
        }
        #[cfg(windows)]
        if self.smoke && matches!(self.count, 22 | 23) {
            self.layer
                .snapshot(&c.dir.join("overlay.png"))
                .expect("Windows layer verification failed");
        }
        // Screenshot requests are applied after painting. The result may arrive
        // two or more frames later, especially when a second viewport opens.
        #[cfg(not(windows))]
        if self.smoke && (17..30).contains(&self.count) {
            capture(ctx, &c.dir, "overlay", self.count == 17 || self.count == 22);
        }
        if let Some(b) = self.ball.as_mut().filter(|_| on) {
            if f.kicked != 0 {
                b.vel = f.kick
            }
            #[cfg(windows)]
            {
                let shown = self.yarn.present(b, dpi as f32, &self.layer);
                if self.smoke && matches!(self.count, 12 | 19 | 27) {
                    assert!(shown);
                    self.yarn
                        .snapshot(&c.dir.join(format!("yarn-{}.png", self.count)))
                        .expect("Windows yarn verification failed");
                }
            }
            #[cfg(not(windows))]
            {
                let mut remove = false;
                ctx.show_viewport_immediate(
                    Id::from_hash_of("ball"),
                    overlay("Pawly Yarn", [66., 66.], false),
                    |ctx, _| {
                        ctx.send_viewport_cmd(Cmd::OuterPosition(pos2(
                            b.pos.x as f32 - 33.,
                            -b.pos.y as f32 - 33.,
                        )));
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE)
                            .show(ctx, |ui| {
                                let r = ui.max_rect();
                                let response = ui.interact(
                                    r.shrink(15.),
                                    ui.id(),
                                    egui::Sense::click_and_drag(),
                                );
                                if response.is_pointer_button_down_on() {
                                    b.grabbed = true
                                }
                                remove = response.secondary_clicked();
                                let handle = self.yarn.update(
                                    ctx,
                                    b.rotation,
                                    (66. * ctx.pixels_per_point()).round() as usize,
                                );
                                egui::Image::new(handle).paint_at(ui, r);
                            });
                    },
                );
                if remove {
                    self.ball = None
                }
            }
        } else {
            #[cfg(windows)]
            self.yarn.hide();
        }
        if self.open && (!self.smoke || self.count < 15 || self.count >= 22) {
            ctx.show_viewport_immediate(
                Id::from_hash_of("settings"),
                Window::default()
                    .with_title("Pawly")
                    .with_icon(app_icon())
                    .with_inner_size([1100., 760.])
                    .with_min_inner_size([940., 650.]),
                |ctx, _| {
                    if std::mem::take(&mut self.focus) {
                        ctx.send_viewport_cmd(Cmd::Focus)
                    }
                    if ctx.input(|i| i.viewport().close_requested()) {
                        self.open = false;
                        if self.tray.is_none() {
                            self.studio.quit = true
                        }
                    }
                    self.studio
                        .show(ctx, c, &self.icons, dt as _, time, self.ball.is_some());
                },
            );
        }
        #[cfg(target_os = "macos")]
        unix::mac::overlays();
        let key = format!(
            "{}-{}-{}-{}-{}-{}",
            on,
            c.selected(),
            c.lang(),
            yes(&c.cfg, "sounds"),
            self.ball.is_some(),
            c.name(c.selected())
        );
        if self.menu_key != key {
            if let Some(tray) = &self.tray {
                tray.set_menu(Some(Box::new(shell::menu(c, self.ball.is_some()))))
            }
            self.menu_key = key
        }
        if c.dirty && self.save.elapsed().as_millis() > 400 {
            c.save();
            self.save = Instant::now()
        }
        if self.studio.quit {
            ctx.send_viewport_cmd(Cmd::Close)
        }
        self.count += 1;
        ctx.request_repaint_after(Duration::from_millis(if self.open || self.ball.is_some() {
            14
        } else if !on || away {
            90
        } else if f.idle > 1.5 && f.action == Action::Sleep {
            44
        } else {
            14
        }));
    }
}
impl Drop for App {
    fn drop(&mut self) {
        self.c.save()
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().collect();
    #[cfg(windows)]
    if args.get(1).is_some_and(|s| s == "--guard") {
        if let (Some(pid), Some(marker)) = (args.get(2).and_then(|v| v.parse().ok()), args.get(3)) {
            let dir = folder()?;
            if dir.join(format!("cursor-{pid}")) == Path::new(marker) {
                win::guard(pid, Path::new(marker))
            }
        }
        return Ok(());
    }
    let smoke = args.iter().any(|a| a == "--smoke");
    let dir = if smoke {
        config_override()
            .map(std::path::PathBuf::from)
            .ok_or("--smoke requires PAWLY_DIR")?
    } else {
        folder()?
    };
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    if args.iter().any(|s| s == "--gnome-worker") {
        return gnome::worker(dir);
    }
    let lock = fs::File::create(dir.join("desktop-rust.lock")).map_err(|e| e.to_string())?;
    if fs2::FileExt::try_lock_exclusive(&lock).is_err() {
        fs::write(dir.join("show-rust"), []).map_err(|e| e.to_string())?;
        return Ok(());
    }
    #[cfg(windows)]
    if !smoke && !win::single() {
        return Err("原版 Cat Cursor 正在运行，请先从托盘退出原版。\nPlease quit the original Cat Cursor first.".into());
    }
    #[cfg(target_os = "linux")]
    {
        if !smoke
            && (args.iter().any(|s| s == "--settings")
                || std::env::var_os("WAYLAND_DISPLAY").is_some())
        {
            return gnome::settings(Config::load(dir)?);
        }
        if std::env::var_os("DISPLAY").is_none() {
            return Err(
                "Pawly needs an X11 desktop for global input and overlay positioning.".into(),
            );
        }
        std::env::remove_var("WAYLAND_DISPLAY");
    }
    #[cfg(target_os = "linux")]
    gtk::init().map_err(|e| e.to_string())?;
    let c = Config::load(dir)?;
    let open = !args.iter().any(|a| a == "--background");
    let mut options = eframe::NativeOptions {
        #[cfg(windows)]
        viewport: overlay("Pawly Renderer", [174., 160.], true).with_position([-20000., -20000.]),
        #[cfg(not(windows))]
        viewport: overlay("Pawly Overlay", [174., 160.], true),
        vsync: false,
        persist_window: false,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        options.event_loop_builder = Some(Box::new(move |builder| {
            builder
                .with_activation_policy(ActivationPolicy::Accessory)
                .with_activate_ignoring_other_apps(open);
        }));
    }
    options.viewport = options.viewport.with_icon(app_icon());
    eframe::run_native(
        "Pawly",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx, c, smoke, open, true)))),
    )
    .map_err(|e| e.to_string())
}
fn config_override() -> Option<std::ffi::OsString> {
    std::env::var_os("PAWLY_DIR").or_else(|| std::env::var_os("CATCURSOR_DIR"))
}
fn config_path(base: &Path) -> std::path::PathBuf {
    let current = base.join("Pawly");
    let legacy = base.join("Cat Cursor");
    if !current.exists() && legacy.is_dir() {
        legacy
    } else {
        current
    }
}
fn folder() -> Result<std::path::PathBuf, String> {
    config_override()
        .map(Into::into)
        .or_else(|| directories::BaseDirs::new().map(|b| config_path(b.config_dir())))
        .ok_or("No config directory".into())
}
fn main() {
    if let Some(dir) = config_override() {
        std::panic::set_hook(Box::new(move |info| {
            let _ = fs::write(Path::new(&dir).join("desktop-panic.txt"), info.to_string());
        }))
    }
    if let Err(err) = run() {
        eprintln!("Pawly: {err}");
        #[cfg(target_os = "linux")]
        if std::env::args().any(|s| s == "--gnome-worker")
            || (std::env::var_os("DISPLAY").is_none()
                && std::env::var_os("WAYLAND_DISPLAY").is_none())
        {
            std::process::exit(1);
        }
        if std::env::args().any(|s| s == "--smoke") {
            if let Ok(dir) = folder() {
                let _ = fs::write(dir.join("error.txt"), err);
            }
            std::process::exit(1)
        }
        rfd::MessageDialog::new()
            .set_title("Pawly")
            .set_description(err)
            .show();
    }
}

#[cfg(test)]
mod tests;
