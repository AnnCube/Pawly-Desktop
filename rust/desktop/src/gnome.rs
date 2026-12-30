//! GNOME owns the actors. A private pair of pipes carries pointer samples
//! and premultiplied RGBA frames, with only one outstanding request.
use super::*;
use std::{
    io::{self, BufRead, Write},
    path::PathBuf,
};
mod paint;

struct Settings(App, bool);
impl eframe::App for Settings {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let a = &mut self.0;
        let time = a.start.elapsed().as_secs_f32();
        let dt = a.last.elapsed().as_secs_f32().clamp(0.001, 0.05);
        a.last = Instant::now();
        if fs::remove_file(a.c.dir.join("show-rust")).is_ok() {
            ctx.send_viewport_cmd(Cmd::Focus);
        }
        if a.save.elapsed() > Duration::from_millis(500) {
            a.c.save();
            a.save = Instant::now();
            self.1 = worker_missing(&a.c.dir);
            if self.1 {
                let _ = fs::remove_file(a.c.dir.join("gnome-yarn-on"));
            }
        }
        if self.1 {
            egui::TopBottomPanel::top("gnome-help").show(ctx, |ui| {
                ui.label(a.c.l("ui.gnomeExtension"));
            });
        }
        let ball = a.c.dir.join("gnome-yarn-on").exists();
        a.studio.show(ctx, &mut a.c, &a.icons, dt, time, ball);
        if std::mem::take(&mut a.studio.ball) {
            let _ = fs::write(a.c.dir.join("gnome-toggle-yarn"), []);
        }
        a.purr.update(
            &a.c.cfg,
            false,
            a.studio.purr_until.is_some_and(|t| Instant::now() < t),
        );

        if a.studio.quit {
            let _ = fs::write(a.c.dir.join("gnome-stop"), []);
            ctx.send_viewport_cmd(Cmd::Close);
        }
        ctx.request_repaint_after(Duration::from_millis(30));
    }
}
pub fn settings(c: Config) -> Result<(), String> {
    let viewport = Window::default()
        .with_title("Pawly")
        .with_icon(app_icon())
        .with_inner_size([1100., 760.])
        .with_min_inner_size([940., 650.]);
    eframe::run_native(
        "Pawly",
        eframe::NativeOptions {
            viewport,
            persist_window: false,
            ..Default::default()
        },
        Box::new(move |cc| {
            Ok(Box::new(Settings(
                App::new(&cc.egui_ctx, c, false, true, false),
                false,
            )))
        }),
    )
    .map_err(|e| e.to_string())
}

fn worker_missing(dir: &Path) -> bool {
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dir.join("gnome.lock"))
        .map_or(true, |f| fs2::FileExt::try_lock_exclusive(&f).is_ok())
}
fn modified(dir: &Path) -> [Option<std::time::SystemTime>; 2] {
    ["settings.json", "styles.json"]
        .map(|p| fs::metadata(dir.join(p)).and_then(|m| m.modified()).ok())
}
fn input(line: &str) -> Option<(Input, bool)> {
    let values: Vec<_> = line
        .split_whitespace()
        .map(str::parse::<f64>)
        .collect::<Result<_, _>>()
        .ok()?;
    let [x, y, buttons, clicks, scroll, left, top, width, height, typed, toggle] =
        values.as_slice()
    else {
        return None;
    };
    if !values.iter().all(|v| v.is_finite()) || *width <= 0. || *height <= 0. {
        return None;
    }
    Some((
        Input {
            cursor: Point { x: *x, y: -y },
            buttons: *buttons as i32 & 7,
            clicks: *clicks as i32 & 7,
            scroll: *scroll,
            min: Point {
                x: *left,
                y: -(top + height),
            },
            max: Point {
                x: left + width,
                y: -top,
            },
            typed: (*typed != 0.) as i32,
            volume: -1.,
            ..Default::default()
        },
        *toggle != 0.,
    ))
}

pub fn worker(dir: PathBuf) -> Result<(), String> {
    let lock = fs::File::create(dir.join("gnome.lock")).map_err(|e| e.to_string())?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(|e| e.to_string())?;
    let ctx = egui::Context::default();
    let mut a = App::new(&ctx, Config::load(dir.clone())?, false, false, false);
    let mut painter = paint::Painter::default();
    let mut stamp = modified(&dir);
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut last_ball = false;
    let marker = dir.join("gnome-yarn-on");
    let _ = fs::remove_file(&marker);
    let _ = fs::remove_file(dir.join("gnome-stop"));
    for line in io::stdin().lock().lines() {
        let Some((mut m, toggle)) = input(&line.map_err(|e| e.to_string())?) else {
            return Err("Invalid GNOME sample".into());
        };
        if a.save.elapsed() > Duration::from_millis(200) {
            a.save = Instant::now();
            let now = modified(&dir);
            if stamp != now {
                if let Ok(c) = Config::load(dir.clone()) {
                    a.c = c;
                    stamp = now;
                }
            }
            if fs::remove_file(dir.join("gnome-stop")).is_ok() {
                break;
            }
            a.studio.ball |= fs::remove_file(dir.join("gnome-toggle-yarn")).is_ok();
        }
        a.studio.ball |= toggle;
        m.dt = a.last.elapsed().as_secs_f64().clamp(0.001, 0.05);
        a.last = Instant::now();
        m.elapsed = a.model.t as f64;
        let on = yes(&a.c.cfg, "enabled");
        if on
            && a.ball
                .as_ref()
                .is_some_and(|b| (b.pos.x - m.cursor.x).hypot(b.pos.y - m.cursor.y) < 22.)
        {
            if m.clicks & 2 != 0 {
                a.ball = None;
            } else if m.clicks & 1 != 0 {
                a.ball.as_mut().unwrap().grabbed = true;
            }
        }
        let time = a.start.elapsed().as_secs_f32();
        let (m, f, k, loc) = a.advance(&ctx, m, false, time, 1.);
        let size = vec2(240., 220.) * k;
        let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        let mut pixels = vec![];
        let mut header = [0i32; 9];
        if on {
            a.model.desktop = true;
            a.model.origin = loc;
            a.model.viewport = size;
            let raw = egui::RawInput {
                screen_rect: Some(rect),
                time: Some(time as f64),
                ..Default::default()
            };
            let mut ready = false;
            let frame = ctx.run(raw, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        ready = a.model.draw(
                            ui,
                            rect,
                            &a.c.styles[a.c.selected()],
                            f,
                            m.dt as _,
                            time,
                            m.toy,
                            num(&a.c.cfg, "opacity", 1.).clamp(0.3, 1.) as _,
                            false,
                            &a.c,
                        );
                    });
            });
            if !ready {
                return Err("Pawly renderer unavailable".into());
            }
            let (w, h) = (size.x.ceil() as usize, size.y.ceil() as usize);
            pixels = painter.draw(&ctx, frame, w, h);
            let grab = !follows(&a.c.cfg) && (a.brain.carrying() || a.model.hit_cat(m.cursor));
            header[..5].copy_from_slice(&[
                loc.x.round() as _,
                loc.y.round() as _,
                w as _,
                h as _,
                grab as _,
            ]);
            if let Some(b) = a.ball.as_mut() {
                if f.kicked != 0 {
                    b.vel = f.kick;
                }
                let ball = yarn::render(b.rotation, 66);
                header[5..].copy_from_slice(&[
                    b.pos.x.round() as i32 - 33,
                    -(b.pos.y.round() as i32) - 33,
                    66,
                    66,
                ]);
                pixels.extend(ball.pixels.iter().flat_map(|p| p.to_array()));
            }
        }
        if a.ball.is_some() != last_ball {
            last_ball = a.ball.is_some();
            if last_ball {
                let _ = fs::write(&marker, []);
            } else {
                let _ = fs::remove_file(&marker);
            }
        }
        if out
            .write_all(
                &header
                    .into_iter()
                    .flat_map(i32::to_le_bytes)
                    .collect::<Vec<_>>(),
            )
            .and_then(|_| out.write_all(&pixels))
            .and_then(|_| out.flush())
            .is_err()
        {
            break;
        }
    }
    let _ = fs::remove_file(marker);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stage_coordinates_and_scroll() {
        let (m, t) = input("-100 220 1 2 -6 -1920 30 1920 1050 0 1").unwrap();
        assert_eq!(
            (m.cursor.x, m.cursor.y, m.min.x, m.min.y, m.max.x, m.max.y),
            (-100., -220., -1920., -1080., 0., -30.)
        );
        assert_eq!((m.buttons, m.clicks, m.scroll, t), (1, 2, -6., true));
        assert!(input("NaN 0 0 0 0 0 0 0 0 0 0").is_none());
    }
}
