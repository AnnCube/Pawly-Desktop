use super::*;
use x11rb::{
    connection::Connection,
    protocol::{
        screensaver::ConnectionExt as _,
        xfixes::ConnectionExt as _,
        xinput::{ConnectionExt as _, EventMask, XIEventMask},
        xproto::{ConnectionExt as _, GrabMode, ModMask},
        Event,
    },
    rust_connection::RustConnection,
};
pub struct Native {
    conn: RustConnection,
    root: u32,
    w: f64,
    h: f64,
    prev: i32,
    pos: Point,
    idle: u32,
    fixes: bool,
}
impl Native {
    pub fn new() -> Self {
        let (conn, i) = x11rb::connect(None).expect("X11 display");
        let screen = &conn.setup().roots[i];
        let (root, w, h) = (
            screen.root,
            screen.width_in_pixels as f64,
            screen.height_in_pixels as f64,
        );
        let fixes = conn
            .xfixes_query_version(4, 0)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some();
        if conn
            .xinput_xi_query_version(2, 0)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some()
        {
            let mask = EventMask {
                deviceid: 1,
                mask: vec![XIEventMask::RAW_BUTTON_PRESS],
            };
            let _ = conn.xinput_xi_select_events(root, &[mask]);
        }
        let min = conn.setup().min_keycode;
        if let Some(keys) = conn
            .get_keyboard_mapping(min, conn.setup().max_keycode - min + 1)
            .ok()
            .and_then(|v| v.reply().ok())
        {
            if let Some(k) = keys
                .keysyms
                .chunks(keys.keysyms_per_keycode as usize)
                .position(|s| s.contains(&99))
            {
                for locks in [0u16, 2, 16, 18] {
                    let _ = conn.grab_key(
                        false,
                        root,
                        ModMask::from(13 | locks),
                        min + k as u8,
                        GrabMode::ASYNC,
                        GrabMode::ASYNC,
                    );
                }
            }
        }
        let _ = conn.flush();
        Self {
            conn,
            root,
            w,
            h,
            prev: 0,
            pos: Point::default(),
            idle: 0,
            fixes,
        }
    }
    pub fn poll(&mut self, m: &mut Input, dpi: f64) -> (bool, bool) {
        let mut hot = false;
        while let Ok(Some(ev)) = self.conn.poll_for_event() {
            match ev {
                Event::KeyPress(_) => hot = true,
                Event::XinputRawButtonPress(b) => match b.detail {
                    4 | 6 => m.scroll += 6.,
                    5 | 7 => m.scroll -= 6.,
                    1 => m.clicks |= 1,
                    2 => m.clicks |= 4,
                    3 => m.clicks |= 2,
                    _ => (),
                },
                _ => (),
            }
        }
        let Some(p) = self
            .conn
            .query_pointer(self.root)
            .ok()
            .and_then(|v| v.reply().ok())
        else {
            return (hot, true);
        };
        m.cursor = Point {
            x: p.root_x as f64 / dpi,
            y: -(p.root_y as f64) / dpi,
        };
        m.min.y = -self.h / dpi;
        m.max.x = self.w / dpi;
        let mask = u16::from(p.mask) as i32;
        m.buttons = (mask >> 8 & 1) | (mask >> 9 & 2) | (mask >> 7 & 4);
        m.clicks |= m.buttons & !self.prev;
        if let Some(info) = self
            .conn
            .screensaver_query_info(self.root)
            .ok()
            .and_then(|v| v.reply().ok())
        {
            let idle = info.ms_since_user_input;
            m.typed = (idle < self.idle
                && m.cursor.x == self.pos.x
                && m.cursor.y == self.pos.y
                && m.scroll == 0.
                && m.buttons == self.prev
                && m.clicks == 0) as i32;
            self.idle = idle;
        }
        self.pos = m.cursor;
        self.prev = m.buttons;
        (hot, false)
    }
    pub fn hide(&self, hide: bool) -> bool {
        if !self.fixes {
            return false;
        }
        let req = if hide {
            self.conn.xfixes_hide_cursor(self.root)
        } else {
            self.conn.xfixes_show_cursor(self.root)
        };
        req.is_ok_and(|v| v.check().is_ok())
    }
}
