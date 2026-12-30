use super::*;
struct Temp(std::path::PathBuf);
impl Temp {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("cat-desktop-{}-{}", uid(), fastrand::u64(..)));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn load(&self) -> Config {
        Config::load(self.0.clone()).unwrap()
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn legacy_and_custom_settings_roundtrip() {
    let dir = Temp::new();
    let path = dir.0.join("settings.json");
    fs::write(
        &path,
        "\u{feff}{\"selected\":\"fox\",\"future\":17,\"language\":\"zh-Hans\"}",
    )
    .unwrap();
    let mut c = dir.load();
    assert_eq!(c.base, 25);
    assert_eq!(c.l("edit.pads"), "肉垫");
    let original = c.selected();
    let style = c.styles[original].clone();
    c.duplicate(style.clone());
    let i = c.selected();
    assert!(i >= c.base);
    c.styles[i]["padColor"] = "calico".into();
    c.styles[i]["noseColor"] = "FF0000".into();
    c.cfg["pointerShape"] = "fish".into();
    c.save();
    let c = dir.load();
    assert_eq!(c.selected(), i);
    assert_eq!(c.styles[original], style);
    assert_eq!(c.styles[i]["padColor"], "calico");
    assert_eq!(c.styles[i]["noseColor"], "FF0000");
    assert_eq!(c.cfg["future"], 17);
    assert_eq!(c.cfg["pointerShape"], "fish");
    assert_eq!(
        read(&dir.0.join("styles.json"))
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
#[test]
fn invalid_settings_remain_intact() {
    let dir = Temp::new();
    let p = dir.0.join("styles.json");
    fs::write(&p, b"[{").unwrap();
    assert!(Config::load(dir.0.clone()).is_err());
    assert_eq!(fs::read(&p).unwrap(), b"[{")
}
#[test]
fn windows_language_ids_and_fallback() {
    let dir = Temp::new();
    fs::create_dir(dir.0.join("Languages")).unwrap();
    write(
        &dir.0.join("Languages/demo.json"),
        &json!({"language":"Demo","texts":{"tab.style":"Test"}}),
    )
    .unwrap();
    let mut c = dir.load();
    c.cfg["language"] = "added/demo.json".into();
    assert_eq!(c.l("tab.style"), "Test");
    assert_eq!(c.l("menu.quit"), "Quit Pawly")
}
#[test]
fn cursor_assets_and_hotspots() {
    for (shape, hot) in [
        ("mouse", (28, 17)),
        ("fish", (38, 20)),
        ("feather", (72, 32)),
        ("dot", (72, 72)),
        ("yarn", (72, 72)),
    ] {
        let (img, p) = pointer(&json!({"pointerShape":shape}));
        assert_eq!(p, hot);
        assert_eq!(img.dimensions(), (144, 144));
        assert!(img.pixels().any(|p| p[3] > 150));
        assert_eq!(img.get_pixel(0, 0)[3], 0);
    }
}
#[test]
fn ball_drag_release_and_rebound() {
    let mut b = shell::Ball::toss(Point { x: 300., y: -300. }, 0.);
    let mut m = Input {
        buttons: 1,
        dt: 1. / 60.,
        cursor: Point { x: 550., y: -300. },
        min: Point { x: 0., y: -500. },
        max: Point { x: 580., y: 0. },
        ..Default::default()
    };
    b.grabbed = true;
    b.step(&m, (m.min, m.max));
    assert_eq!(b.pos.x, 550.);
    m.buttons = 0;
    b.step(&m, (m.min, m.max));
    assert!(!b.grabbed);
    assert!(b.vel.x < 0.);
    assert!(b.pos.x <= 563.);
    for _ in 0..300 {
        b.step(&m, (m.min, m.max))
    }
    assert_eq!(b.vel.x, 0.);
}
#[test]
fn shader_layout() {
    assert_eq!(std::mem::size_of::<cat_engine::rig::Capsule>(), 80);
    assert_eq!(std::mem::size_of::<[[f32; 4]; 19]>(), 304)
}
#[cfg(windows)]
#[test]
fn input_probe_does_not_change_system_cursor() {
    let dir = Temp::new();
    let mut sys = System::new(&dir.0);
    let mut m = Input::default();
    sys.poll(&mut m, 1.);
    assert!(m.min.x < m.max.x && m.min.y < m.max.y);
    drop(sys);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 0)
}

#[test]
fn resting_ball_stays_on_its_monitor_when_pointer_crosses() {
    let bounds = (Point { x: 0., y: -1440. }, Point { x: 2560., y: 0. });
    let mut b = shell::Ball::toss(Point { x: 800., y: -520. }, 0.);
    b.vel = Point::default();
    let m = Input {
        dt: 1. / 60.,
        cursor: Point { x: 3600., y: -300. },
        min: Point {
            x: 2560.,
            y: -1440.,
        },
        max: Point { x: 5120., y: 0. },
        ..Default::default()
    };
    for _ in 0..3600 {
        b.step(&m, bounds);
    }
    assert_eq!((b.pos.x, b.pos.y), (800., -520.));
}

#[cfg(windows)]
#[test]
fn yarn_has_transparent_edges_at_multiple_angles() {
    let dir = Temp::new();
    let mut yarn = win::Yarn::new();
    let cat = win::Layer::new();
    let mut b = shell::Ball::toss(
        Point {
            x: -15000.,
            y: 15000.,
        },
        0.,
    );
    for dpi in [1., 1.5, 2.] {
        for spin in [0., 0.76, 2.1, 4.7] {
            b.rotation.roll(spin, spin * 0.55);
            assert!(yarn.present(&b, dpi, &cat));
            let file = dir.0.join("ball.png");
            yarn.snapshot(&file).unwrap();
            let im = image::open(file).unwrap().into_rgba8();
            let w = im.width();
            assert!(im.get_pixel(w / 2, w / 2)[3] > 245);
            for i in 0..w {
                for (x, y) in [(i, 0), (i, w - 1), (0, i), (w - 1, i)] {
                    assert_eq!(im.get_pixel(x, y)[3], 0);
                }
            }
            assert!(im
                .pixels()
                .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]));
        }
    }
}

#[test]
fn yarn_rolls_in_both_axes_and_reverses() {
    let mut x = yarn::Rotation::default();
    let mut y = x;
    x.roll(1.5, 0.);
    y.roll(0., 1.5);
    assert_ne!(yarn::render(x, 66).pixels, yarn::render(y, 66).pixels);
    y.roll(0., -1.5);
    assert_eq!(
        yarn::render(y, 66).pixels,
        yarn::render(Default::default(), 66).pixels
    );
}

#[test]
#[ignore = "Exports a visual comparison of the actual model"]
fn yarn_preview() {
    let path = std::path::PathBuf::from(config_override().unwrap());
    let mut rot = yarn::Rotation::default();
    for (i, (dx, dy)) in [(0., 0.), (1.5, 0.), (0., 1.5), (-0.8, 1.2)]
        .into_iter()
        .enumerate()
    {
        rot.roll(dx, dy);
        for n in [66, 300] {
            let frame = yarn::render(rot, n);
            let rgba: Vec<_> = frame
                .pixels
                .iter()
                .flat_map(|p| p.to_srgba_unmultiplied())
                .collect();
            image::save_buffer(
                path.join(format!("wool-{i}-{n}.png")),
                &rgba,
                n as _,
                n as _,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
    let start = Instant::now();
    for _ in 0..200 {
        rot.roll(0.1, 0.05);
        std::hint::black_box(yarn::render(rot, 66));
    }
    println!("mean render {:?}", start.elapsed() / 200);
}

#[test]
fn studio_navigation_is_read_only_and_choices_apply() {
    let dir = Temp::new();
    let mut c = dir.load();
    c.cfg["language"] = "zh-Hans".into();
    c.cfg["sounds"] = false.into();
    c.cfg["size"] = 95.19.into();
    c.cfg["opacity"] = 0.876.into();
    let original = c.cfg.clone();
    let styles = c.styles.clone();
    let ctx = egui::Context::default();
    fonts(&ctx);
    let icons: Vec<_> = (0..4).map(|_| texture(&ctx, yarn::icon(40))).collect();
    let mut studio = studio::Studio::default();
    studio.tab = 7;
    let frame = |events: Vec<egui::Event>, studio: &mut studio::Studio, c: &mut Config| {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1100., 760.),
                )),
                events,
                ..Default::default()
            },
            |ctx| studio.show(ctx, c, &icons, 1. / 60., 0.5, false),
        );
    };
    frame(vec![], &mut studio, &mut c);
    let click = |x, y, studio: &mut studio::Studio, c: &mut Config| {
        let pos = pos2(x, y);
        frame(vec![egui::Event::PointerMoved(pos)], studio, c);
        for pressed in [true, false] {
            frame(
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
                studio,
                c,
            );
        }
    };
    for (tab, y) in [
        (0, 197.),
        (1, 243.),
        (2, 289.),
        (3, 335.),
        (4, 431.),
        (8, 477.),
        (6, 523.),
        (9, 569.),
        (10, 615.),
        (5, 661.),
        (7, 151.),
    ] {
        click(82., y, &mut studio, &mut c);
        assert_eq!(studio.tab, tab);
        assert_eq!(c.cfg, original);
        assert_eq!(c.styles, styles);
        assert!(!c.dirty);
    }
    for (x, id) in [(831., 28), (905., 29)] {
        click(x, 521., &mut studio, &mut c);
        assert_eq!(studio.act, id);
        frame(vec![], &mut studio, &mut c);
        assert_eq!(
            studio.model.a,
            if id == 28 {
                Action::Lift
            } else {
                Action::ShakeHead
            }
        );
    }
    for (row, ids) in [
        [0, 1, 2, 3],
        [4, 5, 6, 13],
        [7, 8, 9, 10],
        [11, 12, 14, 15],
        [17, 18, 19, 20],
        [21, 22, 23, 16],
        [24, 25, 26, 27],
    ]
    .into_iter()
    .enumerate()
    {
        for (col, id) in ids.into_iter().enumerate() {
            click(
                770. + 90. * col as f32,
                547. + 29. * row as f32,
                &mut studio,
                &mut c,
            );
            assert_eq!(studio.act, id);
            frame(vec![], &mut studio, &mut c);
            assert_eq!(studio.model.pads, id == 23);
            if (24..=27).contains(&id) {
                assert_eq!(studio.model.a, Action::Play);
            }
            if (17..=20).contains(&id) {
                assert_eq!(studio.model.a, Action::Sit);
            }
            assert_eq!(c.cfg, original);
        }
    }
    click(82., 523., &mut studio, &mut c);
    click(372., 178., &mut studio, &mut c);
    assert!(motion(&c.cfg).routine.is_some());
    click(410., 282., &mut studio, &mut c);
    assert!(
        routine(&c.cfg)[Habit::Wander as usize].weight > 30,
        "{:?}",
        c.cfg["routine"]
    );
    c.cfg["routine"]["paw"]["seconds"] = 12.3.into();
    c.save();
    assert_eq!(motion(&dir.load().cfg), motion(&c.cfg));
    click(249., 178., &mut studio, &mut c);
    assert!(motion(&c.cfg).routine.is_none());
    c.cfg = original.clone();
    click(82., 569., &mut studio, &mut c);
    click(525., 178., &mut studio, &mut c);
    click(501., 261., &mut studio, &mut c);
    click(480., 413., &mut studio, &mut c);
    click(490., 453., &mut studio, &mut c);
    click(490., 493., &mut studio, &mut c);
    let adaptive = motion(&c.cfg).wheel;
    assert!(
        adaptive.per_turn > 0.45 && adaptive.maximum > 6. && adaptive.recovery > 1.5,
        "{adaptive:?}"
    );
    click(354., 333., &mut studio, &mut c);
    click(447., 373., &mut studio, &mut c);
    let wheel = motion(&c.cfg).wheel;
    assert!(
        wheel.speed > 1. && wheel.turns > 4 && wheel.fixed && wheel.seconds > 1.5,
        "{wheel:?}"
    );
    c.save();
    assert_eq!(motion(&dir.load().cfg).wheel, wheel);
    click(82., 477., &mut studio, &mut c);
    click(525., 178., &mut studio, &mut c);
    click(401., 248., &mut studio, &mut c);
    click(465., 318., &mut studio, &mut c);
    click(425., 359., &mut studio, &mut c);
    click(309., 471., &mut studio, &mut c);
    click(439., 512., &mut studio, &mut c);
    let tuned = motion(&c.cfg);
    assert!(
        tuned.chase > 1.
            && tuned.brake < 1.
            && tuned.chase_distance > 72.
            && (1.0..72.0).contains(&tuned.stop_distance)
            && tuned.stop_distance < tuned.chase_distance
            && tuned.idle_seconds.is_some_and(|s| s > 6.),
        "{tuned:?}"
    );
    c.save();
    assert_eq!(motion(&dir.load().cfg), tuned);
    click(280., 611., &mut studio, &mut c);
    assert_eq!(motion(&c.cfg).wheel, wheel);
    click(82., 569., &mut studio, &mut c);
    click(450., 493., &mut studio, &mut c);
    assert_eq!(motion(&c.cfg), Default::default());
    assert_eq!(c.cfg, original);
    click(82., 151., &mut studio, &mut c);
    for (x, category) in [
        (315., studio::Category::Classic),
        (392., studio::Category::Theme),
        (465., studio::Category::OddEyes),
        (547., studio::Category::Other),
    ] {
        click(x, 230., &mut studio, &mut c);
        assert_eq!(studio.category, category);
        assert_eq!(c.cfg, original);
    }
    click(300., 190., &mut studio, &mut c);
    assert_eq!(studio.category, studio::Category::Any);
    click(392., 230., &mut studio, &mut c);
    click(265., 306., &mut studio, &mut c);
    assert_eq!(c.cfg["selected"], "moonPrince");
    click(245., 190., &mut studio, &mut c);
    click(380., 306., &mut studio, &mut c);
    assert_eq!(c.selected(), 1);
    click(380., 411., &mut studio, &mut c);
    assert_eq!(c.cfg["selected"], "caramelArtist");
    c.save();
    assert_eq!(dir.load().cfg["selected"], "caramelArtist");
    click(380., 306., &mut studio, &mut c);
    click(80., 431., &mut studio, &mut c);
    click(455., 323., &mut studio, &mut c);
    assert_eq!(c.cfg["pointerShape"], "mouse");
    assert!(motion(&c.cfg).follow);
    click(735., 34., &mut studio, &mut c);
    assert!(!motion(&c.cfg).follow && yes(&c.cfg, "enabled"));
    c.save();
    assert!(!motion(&dir.load().cfg).follow);
    click(735., 34., &mut studio, &mut c);
    assert!(motion(&c.cfg).follow);
    click(935., 34., &mut studio, &mut c);
    assert!(!yes(&c.cfg, "enabled"));
    click(80., 243., &mut studio, &mut c);
    click(292., 630., &mut studio, &mut c);
    assert_eq!(c.styles.len(), c.base + 1);
    assert!(studio.model.pads);
    click(665., 246., &mut studio, &mut c);
    let i = c.selected();
    assert!(yes(&c.styles[i], "splitEyes"));
    assert_eq!(c.styles[i]["leftEye"], c.styles[i]["eye"]);
    c.styles[i]["leftEye"] = "28BCFF".into();
    c.styles[i]["rightEye"] = "FFAD23".into();
    let colors = eye_colors(&c.styles[i]);
    assert_ne!(colors[0], colors[1]);
    click(268., 369., &mut studio, &mut c);
    assert_eq!(eye_colors(&c.styles[i]), [colors[1], colors[0]]);
    click(665., 246., &mut studio, &mut c);
    let unified = eye_colors(&c.styles[i]);
    assert_eq!(unified[0], unified[1]);
    click(665., 246., &mut studio, &mut c);
    c.save();
    assert_eq!(eye_colors(&dir.load().styles[i]), [colors[1], colors[0]]);
    click(665., 410., &mut studio, &mut c);
    assert!(yes(&c.styles[i], "splitPupils"));
    assert_eq!(c.styles[i]["leftPupil"], c.styles[i]["pupil"]);
    c.styles[i]["leftPupil"] = "822590".into();
    c.styles[i]["rightPupil"] = "136269".into();
    let pupils = pupil_colors(&c.styles[i]);
    click(268., 532., &mut studio, &mut c);
    assert_eq!(pupil_colors(&c.styles[i]), [pupils[1], pupils[0]]);
    click(665., 410., &mut studio, &mut c);
    let same = pupil_colors(&c.styles[i]);
    assert_eq!(same[0], same[1]);
    click(665., 410., &mut studio, &mut c);
    c.save();
    let saved = dir.load();
    assert_eq!(pupil_colors(&saved.styles[i]), [pupils[1], pupils[0]]);
    assert_eq!(eye_colors(&saved.styles[i]), [colors[1], colors[0]]);
    let original = c.styles[i].clone();
    for (j, expected) in [
        "72C7EF", "8DD8F8", "438BDE", "65B58A", "75CDF5", "87CEEB", "D84A55",
    ]
    .into_iter()
    .enumerate()
    {
        click(309. + j as f32 * 54., 205., &mut studio, &mut c);
        assert_ne!(eye_colors(&c.styles[i])[0], eye_colors(&c.styles[i])[1]);
        assert_eq!(c.styles[i]["leftEye"], expected);
        assert_eq!(c.styles[i]["fur"], original["fur"]);
        assert_eq!(c.styles[i]["padColor"], original["padColor"]);
        let preset = c.styles[..c.base]
            .iter()
            .filter(|v| v["eyePreset"].is_string())
            .nth(j)
            .unwrap();
        assert_eq!(eye_colors(&c.styles[i]), eye_colors(preset));
        assert_eq!(pupil_colors(&c.styles[i]), pupil_colors(preset));
        assert!(yes(preset, "nose") && preset["padColor"].is_string());
    }
    c.save();
    assert_eq!(dir.load().styles[i]["leftEye"], "D84A55");
    click(82., 335., &mut studio, &mut c);
    for (x, y, slot, item) in [
        (390., 245., "hat", "crown"),
        (490., 326., "neck", "scarf"),
        (321., 407., "leftEar", "flower"),
        (468., 488., "rightEar", "heart"),
        (332., 569., "tail", "ribbon"),
    ] {
        click(x, y, &mut studio, &mut c);
        assert_eq!(c.styles[i]["wear"][slot], item, "{slot}");
    }
    c.save();
    let saved = dir.load();
    assert_eq!(saved.styles[i]["wear"], c.styles[i]["wear"]);
    assert_eq!(saved.styles[i]["wear"]["neckColor"], "34AFA3");
    assert_eq!(saved.styles[i]["wear"]["hatColor"], "FFC033");
    click(302., 205., &mut studio, &mut c);
    assert_eq!(outfit(&c.styles[i]), json!({}));
    assert_eq!(c.styles[i]["accessory"], "none");
    click(82., 197., &mut studio, &mut c);
    let uncolored = c.styles[i].clone();
    click(300., 205., &mut studio, &mut c);
    assert_eq!(c.styles[i], uncolored);
    click(535., 302., &mut studio, &mut c);
    assert_eq!(c.styles[i]["coatParts"]["forehead"], uncolored["fur"]);
    click(535., 302., &mut studio, &mut c);
    assert_eq!(c.styles[i], uncolored);
    click(475., 205., &mut studio, &mut c);
    click(535., 261., &mut studio, &mut c);
    assert_eq!(c.styles[i]["coatParts"]["leftForepaw"], uncolored["fur"]);
    c.save();
    assert_eq!(dir.load().styles[i], c.styles[i]);
    click(82., 615., &mut studio, &mut c);
    assert!(purr::enabled(&c.cfg));
    click(444., 480., &mut studio, &mut c);
    c.save();
    assert!(!purr::enabled(&dir.load().cfg));
    click(445., 235., &mut studio, &mut c);
    for _ in 0..10 {
        frame(vec![], &mut studio, &mut c);
    }
    click(369., 269., &mut studio, &mut c);
    assert_eq!(c.cfg["catTriggers"]["click"], "off");
    c.save();
    assert_eq!(shell::trigger_choice(&dir.load().cfg, "click"), "off");
    click(340., 178., &mut studio, &mut c);
    assert!(studio.voice_defaults);
    click(340., 251., &mut studio, &mut c);
    assert_eq!(shell::voice_choice(&c.cfg), "random");
    c.save();
    assert_eq!(shell::voice_choice(&dir.load().cfg), "random");
    for (j, (key, _)) in shell::MEOWS.iter().enumerate() {
        click(
            if j % 2 == 0 { 250. } else { 490. },
            336. + 40. * (j / 2) as f32,
            &mut studio,
            &mut c,
        );
        assert_eq!(shell::voice_choice(&c.cfg), *key);
    }
    c.save();
    assert_eq!(shell::voice_choice(&dir.load().cfg), "sulk");
    click(295., 531., &mut studio, &mut c);
    assert_eq!(studio.tab, 5);
    assert_eq!(shell::voice_choice(&c.cfg), "sulk");
    assert!(!yes(&c.cfg, "sounds"));
}

#[test]
fn pawly_brand_and_legacy_config() {
    let dir = Temp::new();
    let new = dir.0.join("Pawly");
    let old = dir.0.join("Cat Cursor");
    assert_eq!(config_path(&dir.0), new);
    fs::create_dir(&old).unwrap();
    assert_eq!(config_path(&dir.0), old);
    fs::create_dir(&new).unwrap();
    assert_eq!(config_path(&dir.0), new);
    let mut c = dir.load();
    for lang in c.langs.clone() {
        c.cfg["language"] = lang["code"].clone();
        for k in ["menu.quit", "menu.hide", "error.stopped"] {
            assert!(c.l(k).contains("Pawly"));
        }
    }
}

#[test]
fn legacy_accessories_keep_color_when_combined() {
    for (item, slot, key) in [
        ("santa", "hat", "hatColor"),
        ("collar", "neck", "neckColor"),
        ("bow", "neck", "neckColor"),
    ] {
        let mut s = json!({"accessory":item,"accessoryColor":"123456"});
        let mut w = outfit(&s);
        w["tail"] = "ribbon".into();
        save_outfit(&mut s, w);
        assert_eq!(outfit(&s)[slot], item);
        assert_eq!(outfit(&s)[key], "123456");
        assert_eq!(s["accessory"], item);
    }
}

#[test]
fn styled_cats_have_valid_local_colors_and_accessories() {
    let dir = Temp::new();
    let mut c = dir.load();
    let ids = [
        "moonPrince",
        "matchaBun",
        "berryPudding",
        "caramelArtist",
        "snowCourier",
        "violetMist",
    ];
    for id in ids {
        c.cfg["selected"] = id.into();
        c.dirty = true;
        let i = c.selected();
        let s = &c.styles[i];
        assert!(i < c.base && s["id"] == id);
        let valid = |v: &Value| {
            v.as_str()
                .is_some_and(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        };
        let parts = s["coatParts"].as_object().unwrap();
        assert!(
            parts.len() >= 5
                && parts
                    .iter()
                    .all(|(k, v)| COAT_KEYS.contains(&k.as_str()) && valid(v))
        );
        let wear = outfit(s);
        let mut count = 0;
        for (slot, color, items) in SLOTS {
            if !wear[slot].is_null() {
                assert!(index(items, &wear[slot]) > 0 && valid(&wear[color]));
                count += 1;
            }
        }
        assert!(count >= 2);
        for lang in &c.langs {
            assert!(lang["texts"][format!("style.{id}")].is_string());
        }
        c.save();
        assert_eq!(dir.load().selected(), i);
    }
}

#[test]
fn gallery_categories_cover_presets_and_follow_edits() {
    use studio::Category::*;
    let c = Temp::new().load();
    let cats = [Classic, Theme, OddEyes, Other];
    for s in &c.styles[..c.base] {
        assert!(cats.iter().any(|k| k.matches(s)), "{}", s["id"]);
    }
    assert_eq!(
        cats.map(|k| c.styles[..c.base].iter().filter(|s| k.matches(s)).count()),
        [6, 7, 9, 5]
    );
    let mut s = json!({"animal":"cat","splitEyes":true,"leftEye":"79DCFE","rightEye":"FDD855","wear":{"hat":"crown"}});
    assert!(OddEyes.matches(&s) && Theme.matches(&s));
    s["rightEye"] = s["leftEye"].clone();
    assert!(!OddEyes.matches(&s));
    s["wear"] = json!({});
    assert!(Classic.matches(&s));
    s["animal"] = "fox".into();
    assert!(Other.matches(&s) && !Classic.matches(&s));
}
