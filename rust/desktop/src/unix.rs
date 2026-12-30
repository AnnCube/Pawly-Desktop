use super::*;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux::Native;
#[cfg(target_os = "macos")]
pub(crate) mod mac;
#[cfg(target_os = "macos")]
use mac::Native;
pub struct System {
    native: Native,
    hidden: bool,
    texture: Option<egui::TextureHandle>,
    key: String,
    hot: egui::Vec2,
    pos: Point,
}
impl System {
    pub fn new(_dir: &Path) -> Self {
        Self {
            native: Native::new(),
            hidden: false,
            texture: None,
            key: String::new(),
            hot: egui::Vec2::ZERO,
            pos: Point::default(),
        }
    }
    pub fn poll(&mut self, m: &mut Input, dpi: f64) -> (bool, bool) {
        let result = self.native.poll(m, dpi);
        self.pos = m.cursor;
        result
    }
    pub fn cursor(&mut self, ctx: &egui::Context, cfg: &Value, own: bool, hidden: bool) {
        if self.hidden == own && self.native.hide(!own) {
            self.hidden = !own
        }
        if own || hidden || !self.hidden {
            return;
        }
        let key = format!(
            "{}{}",
            string(cfg, "pointerShape", "dot"),
            string(cfg, "pointerPng", "")
        );
        if key != self.key {
            let (pic, (x, y)) = pointer(cfg);
            self.texture = Some(texture(ctx, pic));
            self.hot = vec2(x as _, y as _) / 4.5;
            self.key = key
        }
        if let Some(pic) = &self.texture {
            ctx.show_viewport_immediate(
                Id::from_hash_of("pointer"),
                overlay("Pawly Pointer", [32., 32.], true),
                |ctx, _| {
                    ctx.send_viewport_cmd(Cmd::OuterPosition(
                        pos2(self.pos.x as f32, -self.pos.y as f32) - self.hot,
                    ));
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            egui::Image::new(pic).paint_at(ui, ui.max_rect());
                        });
                },
            );
        }
    }
}
impl Drop for System {
    fn drop(&mut self) {
        if self.hidden {
            self.native.hide(false);
        }
    }
}
