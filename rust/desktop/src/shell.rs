use super::*;
use tray_icon::{menu::*, *};
pub fn menu(c: &Config, ball: bool) -> Menu {
    let menu = Menu::new();
    let item = |id: &str, k: &str| {
        let _ = menu.append(&MenuItem::with_id(id, c.l(k), true, None));
    };
    item("show", "menu.customize");
    item(
        "toggle",
        if yes(&c.cfg, "enabled") {
            "menu.off"
        } else {
            "menu.on"
        },
    );
    let list = Submenu::new(c.l("menu.style"), true);
    for i in 0..c.styles.len() {
        let _ = list.append(&CheckMenuItem::with_id(
            format!("style{i}"),
            c.name(i),
            true,
            i == c.selected(),
            None,
        ));
    }
    let _ = menu.append(&list);
    item(
        "ball",
        if ball {
            "menu.yarnAway"
        } else {
            "menu.yarnThrow"
        },
    );
    let _ = menu.append(&CheckMenuItem::with_id(
        "sounds",
        c.l("menu.sounds"),
        true,
        yes(&c.cfg, "sounds"),
        None,
    ));
    item("quit", "menu.quit");
    menu
}
pub fn tray(c: &Config) -> Option<TrayIcon> {
    let p = image::load_from_memory(include_bytes!("../assets/pawly-48.png"))
        .ok()?
        .into_rgba8();
    TrayIconBuilder::new()
        .with_icon(tray_icon::Icon::from_rgba(p.into_raw(), 48, 48).ok()?)
        .with_tooltip("Pawly")
        .with_menu_on_left_click(cfg!(target_os = "macos"))
        .with_menu(Box::new(menu(c, false)))
        .build()
        .ok()
}
pub fn events(c: &mut Config, open: &mut bool, studio: &mut studio::Studio) {
    #[cfg(target_os = "linux")]
    while gtk::events_pending() {
        gtk::main_iteration_do(false);
    }
    while let Ok(event) = MenuEvent::receiver().try_recv() {
        match event.id.0.as_str() {
            "show" => *open = true,
            "quit" => studio.quit = true,
            "ball" => studio.ball = true,
            id @ ("toggle" | "sounds") => {
                let k = if id == "toggle" { "enabled" } else { "sounds" };
                c.cfg[k] = (!yes(&c.cfg, k)).into();
                c.dirty = true
            }
            id => {
                if let Some(style) = id
                    .strip_prefix("style")
                    .and_then(|s| s.parse::<usize>().ok())
                    .and_then(|i| c.styles.get(i))
                {
                    c.cfg["selected"] = style["id"].clone();
                    c.dirty = true
                }
            }
        }
    }
    while let Ok(event) = TrayIconEvent::receiver().try_recv() {
        if !cfg!(target_os = "macos")
            && matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            )
        {
            *open = true
        }
    }
}
pub const MEOWS: [(&str, &[u8]); 8] = [
    ("gentle", include_bytes!("../assets/meow-1.wav")),
    ("long", include_bytes!("../assets/meow-2.wav")),
    ("kitten", include_bytes!("../assets/meow-3.wav")),
    ("sweet", include_bytes!("../assets/meow-4.wav")),
    ("trill", include_bytes!("../assets/meow-5.wav")),
    ("low", include_bytes!("../assets/meow-6.wav")),
    ("question", include_bytes!("../assets/meow-question.wav")),
    ("sulk", include_bytes!("../assets/meow-sulk.wav")),
];

pub fn voice_choice(cfg: &Value) -> &str {
    let key = string(cfg, "catVoice", "alternate");
    if key == "random" || MEOWS.iter().any(|(id, _)| *id == key) {
        key
    } else {
        "alternate"
    }
}

pub const TRIGGERS: [&str; 6] = ["click", "lift", "drag", "drop", "roam", "volume"];

pub fn trigger_choice<'a>(cfg: &'a Value, event: &str) -> &'a str {
    let default = match event {
        "roam" => "off",
        "drag" => "question",
        "drop" => "sulk",
        _ => "inherit",
    };
    let id = string(&cfg["catTriggers"], event, default);
    if matches!(id, "inherit" | "off" | "alternate" | "random")
        || MEOWS.iter().any(|(k, _)| *k == id)
    {
        id
    } else {
        default
    }
}
pub fn resolved_voice<'a>(cfg: &'a Value, event: &str) -> &'a str {
    match trigger_choice(cfg, event) {
        "inherit" => voice_choice(cfg),
        other => other,
    }
}
pub fn call_interval(cfg: &Value) -> f64 {
    num(cfg, "roamMeowSeconds", 60.).clamp(5., 600.)
}

#[derive(Default)]
pub struct Interactions {
    pressed: Option<Point>,
    held_for: f64,
    lifted: bool,
    drag_pending: bool,
    drop_pending: bool,
    roaming_for: f64,
}
impl Interactions {
    pub fn released(&mut self) {
        self.pressed = None;
        self.drag_pending = false;
        self.drop_pending = true;
    }
    // A stationary pickup may still be audible when motion begins.
    pub fn defer_drag(&mut self) {
        self.drag_pending = true;
    }

    pub fn step(
        &mut self,
        cfg: &Value,
        press: Option<Point>,
        cursor: Point,
        down: bool,
        carrying: bool,
        awake_roam: bool,
        dt: f64,
    ) -> Option<&'static str> {
        if std::mem::take(&mut self.drop_pending) && press.is_none() && !carrying {
            return Some("drop");
        }
        if std::mem::take(&mut self.drag_pending) && carrying && press.is_none() {
            return Some("drag");
        }
        if let Some(at) = press {
            self.pressed = Some(at);
            self.held_for = 0.;
            self.lifted = false;
        }
        if let Some(at) = self.pressed {
            if carrying {
                self.held_for += dt;
                let delta = cursor - at;
                // Use the same movement threshold as the scruff grab. Allow a
                // short grace period so a slow start doesn't play both sounds.
                if delta.x.hypot(delta.y) >= 3. && trigger_choice(cfg, "drag") != "off" {
                    self.pressed = None;
                    return Some("drag");
                }
                if !self.lifted && self.held_for >= 0.18 {
                    self.lifted = true;
                    return Some("lift");
                }
            } else if !down {
                self.pressed = None;
                if self.lifted {
                    return None;
                }
                return Some(if self.held_for > 0. { "lift" } else { "click" });
            }
            return None;
        }
        if carrying {
            return None;
        }
        if trigger_choice(cfg, "roam") == "off" {
            self.roaming_for = 0.;
        } else if awake_roam {
            self.roaming_for += dt;
            if self.roaming_for >= call_interval(cfg) {
                self.roaming_for = 0.;
                return Some("roam");
            }
        }
        None
    }
}

#[derive(Default)]
struct CatVoice {
    last: Option<Instant>,
    previous: Option<usize>,
}
impl CatVoice {
    fn trigger_event(
        &mut self,
        now: Instant,
        choice: &str,
        release: bool,
    ) -> Option<&'static [u8]> {
        // A fast drop can follow the questioning chirp before the usual
        // volume-key debounce expires. Wait for the actual clip to finish.
        let gap = if release {
            self.previous
                .map_or(0., |i| clip_seconds(MEOWS[i].1) + 0.045)
        } else {
            1.1
        };
        if self
            .last
            .is_some_and(|t| now.duration_since(t).as_secs_f32() < gap)
        {
            return None;
        }
        self.last = Some(now);
        Some(self.pick(choice))
    }
    fn pick(&mut self, choice: &str) -> &'static [u8] {
        let previous = self.previous;
        let i = if choice == "random" {
            if let Some(skip) = previous {
                let n = fastrand::usize(0..MEOWS.len() - 1);
                n + usize::from(n >= skip)
            } else {
                fastrand::usize(0..MEOWS.len())
            }
        } else {
            MEOWS
                .iter()
                .position(|(key, _)| *key == choice)
                .unwrap_or_else(|| usize::from(previous == Some(0)))
        };
        self.previous = Some(i);
        MEOWS[i].1
    }
}

fn clip_seconds(clip: &[u8]) -> f32 {
    (clip.len() - 44) as f32 / 96000.
}
pub fn preview_trigger(cfg: &Value, choice: &str) -> Option<f64> {
    if !yes(cfg, "sounds") || choice == "off" {
        return None;
    }
    thread_local! {static PREVIEW: std::cell::RefCell<CatVoice> = Default::default();}
    let clip = PREVIEW.with(|v| v.borrow_mut().pick(choice));
    play_clip(cfg, clip);
    Some(clip_seconds(clip) as f64)
}

pub fn preview_voice(cfg: &Value, key: &str) {
    if !yes(cfg, "sounds") {
        return;
    }
    if let Some(&(_, clip)) = MEOWS.iter().find(|(k, _)| *k == key) {
        play_clip(cfg, clip);
    }
}

pub fn cat_call(cfg: &Value, choice: &str, release: bool) -> Option<f32> {
    if choice == "off" || !yes(cfg, "sounds") {
        return None;
    }
    thread_local! { static VOICE: std::cell::RefCell<CatVoice> = Default::default(); }
    let clip = VOICE.with(|v| {
        v.borrow_mut()
            .trigger_event(Instant::now(), choice, release)
    })?;
    play_clip(cfg, clip);
    Some(clip_seconds(clip))
}

pub fn sound(c: &Config, cue: i32) {
    if !yes(&c.cfg, "sounds") {
        return;
    }
    macro_rules! wav {
        ($name:literal) => {
            include_bytes!(concat!("../../../Sounds/", $name, ".wav")) as &'static [u8]
        };
    }
    let bytes = match cue {
        7 | 9 => wav!("tap"),
        8 => wav!("tap2"),
        11 => wav!("fall"),
        12 => wav!("purr"),
        15 => wav!("roll"),
        14 => match string(&c.styles[c.selected()], "animal", "cat") {
            "fox" => wav!("voice-fox"),
            "bunny" => wav!("voice-bunny"),
            "bear" => wav!("voice-bear"),
            "dog" => wav!("voice-dog"),
            "picture" => wav!("voice-picture"),
            _ => {
                cat_call(&c.cfg, voice_choice(&c.cfg), false);
                return;
            }
        },
        _ => return,
    };
    play_clip(&c.cfg, bytes);
}

fn play_clip(cfg: &Value, bytes: &'static [u8]) {
    let volume = num(cfg, "soundVolume", 0.5).clamp(0., 1.) as f32;
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Media::Audio::*;
            let mut pcm = bytes.to_vec();
            for sample in pcm[44..].chunks_exact_mut(2) {
                sample.copy_from_slice(
                    &((i16::from_le_bytes([sample[0], sample[1]]) as f32 * volume) as i16)
                        .to_le_bytes(),
                );
            }
            unsafe {
                PlaySoundW(
                    pcm.as_ptr().cast(),
                    std::ptr::null_mut(),
                    SND_MEMORY | SND_NODEFAULT,
                );
            }
        }
        #[cfg(target_os = "macos")]
        objc2::rc::autoreleasepool(|_| {
            if let Some(sound) = unix::mac::sound(bytes) {
                sound.setVolume(volume);
                if sound.play() {
                    std::thread::sleep(Duration::from_secs_f64(sound.duration() + 0.1));
                }
            }
        });
        #[cfg(target_os = "linux")]
        {
            if let Ok((_stream, handle)) = rodio::OutputStream::try_default() {
                if let Ok(sink) = handle.play_once(std::io::Cursor::new(bytes)) {
                    sink.set_volume(volume);
                    sink.sleep_until_end()
                }
            }
        }
    });
}
#[derive(Default)]
pub struct Ball {
    pub pos: Point,
    pub vel: Point,
    pub rotation: yarn::Rotation,
    pub grabbed: bool,
    last: Point,
}
impl Ball {
    pub fn toss(p: Point, t: f32) -> Self {
        Self {
            pos: p,
            last: p,
            vel: Point {
                x: if t.sin() > 0. { 500. } else { -500. },
                y: t.cos() as f64 * 300.,
            },
            ..Default::default()
        }
    }
    pub fn step(&mut self, m: &Input, (min, max): (Point, Point)) {
        let dt = m.dt;
        let motion = (m.cursor - self.last) * (1. / dt);
        self.last = m.cursor;
        let held = m.buttons & 1 != 0;
        if self.grabbed && held {
            self.vel = self.vel * 0.65 + motion * 0.35;
            let d = m.cursor - self.pos;
            self.rotation.roll((d.x / 17.) as _, (d.y / 17.) as _);
            self.pos = m.cursor;
            return;
        }
        if self.grabbed {
            self.grabbed = false;
            self.vel = self.vel * (1600. / self.vel.x.hypot(self.vel.y).max(1600.))
        }
        let d = self.pos - m.cursor;
        let speed = motion.x.hypot(motion.y);
        if !held && d.x.hypot(d.y) < 21. && speed > 420. {
            self.vel = motion * (0.45_f64.min(700. / speed))
        }
        let before = self.pos;
        self.pos = self.pos + self.vel * dt;

        self.vel = self.vel * (-1.5 * dt).exp();
        if self.vel.x.hypot(self.vel.y) < 3. {
            self.vel = Point::default()
        }
        for (p, v, lo, hi) in [
            (&mut self.pos.x, &mut self.vel.x, min.x, max.x),
            (&mut self.pos.y, &mut self.vel.y, min.y, max.y),
        ] {
            if *p < lo + 17. {
                *p = lo + 17.;
                *v = v.abs() * 0.7
            } else if *p > hi - 17. {
                *p = hi - 17.;
                *v = -v.abs() * 0.7
            }
        }
        let d = self.pos - before;
        self.rotation.roll((d.x / 17.) as _, (d.y / 17.) as _);
    }
}

#[cfg(test)]
mod voice_tests {
    use super::*;
    #[test]
    fn interaction_choices_are_independent() {
        let mut cfg = json!({"catVoice":"gentle"});
        assert_eq!(trigger_choice(&cfg, "roam"), "off");
        assert_eq!(resolved_voice(&cfg, "click"), "gentle");
        cfg["catTriggers"] =
            json!({"click":"kitten","lift":"trill","roam":"random","volume":"off"});
        cfg["catVoice"] = "low".into();
        assert_eq!(
            TRIGGERS.map(|event| resolved_voice(&cfg, event)),
            ["kitten", "trill", "question", "sulk", "random", "off"]
        );
        cfg["catTriggers"]["lift"] = "inherit".into();
        assert_eq!(resolved_voice(&cfg, "lift"), "low");
    }

    #[test]
    fn drop_replaces_pending_drag_and_waits_for_the_previous_clip() {
        let mut state = Interactions::default();
        let cfg = json!({});
        let at = Point::default();
        state.defer_drag();
        state.released();
        assert_eq!(
            state.step(&cfg, None, at, false, false, false, 0.016),
            Some("drop")
        );
        assert_eq!(state.step(&cfg, None, at, false, false, false, 0.016), None);
        assert_eq!(resolved_voice(&cfg, "drop"), "sulk");
        assert_eq!(
            resolved_voice(&json!({"catTriggers":{"drop":"off"}}), "drop"),
            "off"
        );
        let mut voice = CatVoice::default();
        let now = Instant::now();
        let clip = voice.trigger_event(now, "question", false).unwrap();
        assert!(voice
            .trigger_event(now + Duration::from_millis(60), "sulk", true)
            .is_none());
        let after = now + Duration::from_secs_f32(clip_seconds(clip) + 0.06);
        assert!(voice.trigger_event(after, "sulk", true) == Some(MEOWS[7].1));
        state.released();
        assert_eq!(
            state.step(&cfg, Some(at), at, true, false, false, 0.016),
            None
        );
    }
    #[test]
    fn a_press_resolves_to_one_click_or_lift() {
        let mut interactions = Interactions::default();
        let cfg = json!({});
        let mut step = |press: bool, down, held, x| {
            interactions.step(
                &cfg,
                press.then_some(Point::default()),
                Point { x, y: 0. },
                down,
                held,
                false,
                0.1,
            )
        };
        assert_eq!(step(false, true, false, 5.), None);
        assert_eq!(step(true, true, false, 0.), None);
        assert_eq!(step(false, false, false, 0.), Some("click"));
        assert_eq!(step(true, true, true, 1.), None);
        assert_eq!(step(false, true, true, 2.), Some("lift"));
        assert_eq!(step(false, true, true, 2.), None);
        assert_eq!(step(false, false, false, 0.), None);
        assert_eq!(step(true, false, false, 0.), Some("click"));
        assert_eq!(step(true, true, true, 4.), Some("drag"));
        assert_eq!(step(false, true, true, 8.), None);
        assert_eq!(step(false, false, false, 8.), None);
        assert_eq!(step(true, true, true, 1.), None);
        assert_eq!(step(false, true, true, 5.), Some("drag"));
    }
    #[test]
    fn dragging_after_a_hold_waits_for_audio_but_cancels_on_release() {
        let mut state = Interactions::default();
        let cfg = json!({});
        let at = Point::default();
        let to = Point { x: 12., y: 0. };
        assert_eq!(
            state.step(&cfg, Some(at), at, true, true, false, 0.2),
            Some("lift")
        );
        assert_eq!(
            state.step(&cfg, None, to, true, true, false, 0.1),
            Some("drag")
        );
        state.defer_drag();
        assert_eq!(
            state.step(&cfg, None, to, true, true, false, 0.1),
            Some("drag")
        );
        assert_eq!(state.step(&cfg, None, to, true, true, false, 0.1), None);
        state.defer_drag();
        assert_eq!(state.step(&cfg, None, to, false, false, false, 0.1), None);
        assert_eq!(resolved_voice(&cfg, "drag"), "question");
        assert_eq!(
            resolved_voice(&json!({"catTriggers":{"drag":"off"}}), "drag"),
            "off"
        );
    }
    #[test]
    fn only_awake_roaming_advances_voice_timer() {
        let mut interactions = Interactions::default();
        let cfg = json!({"catTriggers":{"roam":"random"},"roamMeowSeconds":5});
        let mut advance =
            |active, dt| interactions.step(&cfg, None, Point::default(), false, false, active, dt);
        assert_eq!(advance(true, 4.), None);
        assert_eq!(advance(false, 100.), None);
        assert_eq!(advance(true, 1.), Some("roam"));
        assert_eq!(advance(true, 1.), None);
        assert_eq!(
            interactions.step(&json!({}), None, Point::default(), false, false, true, 600.),
            None
        );
    }
    #[test]
    fn cat_calls_alternate_without_retriggering() {
        let mut voice = CatVoice::default();
        let t = std::time::Instant::now();
        let ms = std::time::Duration::from_millis;
        assert_eq!(voice.trigger_event(t, "alternate", false), Some(MEOWS[0].1));
        assert!(voice
            .trigger_event(t + ms(1000), "alternate", false)
            .is_none());
        assert_eq!(
            voice.trigger_event(t + ms(1100), "alternate", false),
            Some(MEOWS[1].1)
        );
        assert_eq!(
            voice.trigger_event(t + ms(2300), "alternate", false),
            Some(MEOWS[0].1)
        );
    }
    #[test]
    fn selected_and_random_calls_respect_choice() {
        assert_eq!(voice_choice(&json!({})), "alternate");
        assert_eq!(voice_choice(&json!({"catVoice":"unknown"})), "alternate");
        let mut voice = CatVoice::default();
        let mut t = Instant::now();
        for (key, clip) in MEOWS {
            t += Duration::from_secs(2);
            assert!(voice.trigger_event(t, key, false) == Some(clip));
        }
        for _ in 0..100 {
            let prev = voice.previous.unwrap();
            t += Duration::from_secs(2);
            assert!(voice.trigger_event(t, "random", false).is_some());
            assert_ne!(prev, voice.previous.unwrap());
        }
    }
    #[test]
    fn cat_calls_fit_pcm_player_and_animation() {
        for (_, wav) in MEOWS {
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..16], b"WAVEfmt ");
            assert_eq!(&wav[20..24], &[1, 0, 1, 0]);
            assert_eq!(&wav[24..28], &48000u32.to_le_bytes());
            assert_eq!(&wav[34..36], &16u16.to_le_bytes());
            assert_eq!(&wav[36..40], b"data");
            assert_eq!(&wav[40..44], &((wav.len() - 44) as u32).to_le_bytes());
            let pcm = &wav[44..];
            assert!(pcm.len() <= 105600);
            assert_eq!(&pcm[..2], &[0, 0]);
            assert_eq!(&pcm[pcm.len() - 2..], &[0, 0]);
            let peak = pcm
                .chunks_exact(2)
                .map(|b| i16::from_le_bytes([b[0], b[1]]).unsigned_abs())
                .max()
                .unwrap();
            assert!((12000..25000).contains(&peak));
        }
    }
}
