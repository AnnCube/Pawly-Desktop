use super::*;
use std::{
    cell::Cell,
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use windows::Win32::{
    Media::Audio::{Endpoints::IAudioEndpointVolume, *},
    System::Com::*,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::*},
    UI::{
        Input::{KeyboardAndMouse::*, *},
        Shell::SHQueryUserNotificationState,
        WindowsAndMessaging::*,
    },
};
thread_local! {static RAW:Cell<(i32,i32,bool,bool)>=const{Cell::new((0,0,false,false))};}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    let (mut clicks, mut wheel, mut event, mut hot) = RAW.get();
    if msg == WM_INPUT {
        let mut raw: RAWINPUT = zeroed();
        let mut n = size_of::<RAWINPUT>() as u32;
        if GetRawInputData(
            l as _,
            RID_INPUT,
            (&mut raw as *mut RAWINPUT).cast(),
            &mut n,
            size_of::<RAWINPUTHEADER>() as _,
        ) != u32::MAX
            && raw.header.dwType == RIM_TYPEMOUSE
        {
            let data = raw.data.mouse.Anonymous.Anonymous;
            let f = data.usButtonFlags as i32;
            clicks |= (f & 1) | ((f & 4) >> 1) | ((f & 16) >> 2);
            if f & 0xc00 != 0 {
                wheel += data.usButtonData as i16 as i32
            }
            event = true
        }
    }
    if msg == WM_HOTKEY {
        hot = true
    }
    RAW.set((clicks, wheel, event, hot));
    DefWindowProcW(hwnd, msg, w, l)
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn single() -> bool {
    unsafe {
        let h = CreateMutexW(null_mut(), 0, wide("Local\\CatCursor.App").as_ptr());
        !h.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}
fn restore() {
    unsafe {
        SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0);
    }
}
pub fn guard(pid: u32, marker: &std::path::Path) {
    unsafe {
        let p = OpenProcess(0x100000, 0, pid);
        if !p.is_null() {
            WaitForSingleObject(p, INFINITE);
            CloseHandle(p);
        }
        if marker.exists() {
            restore();
            let _ = std::fs::remove_file(marker);
        }
    }
}
unsafe fn volume_device() -> Option<IAudioEndpointVolume> {
    let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    e.GetDefaultAudioEndpoint(eRender, eMultimedia)
        .ok()?
        .Activate(CLSCTX_ALL, None)
        .ok()
}
pub struct System {
    hwnd: HWND,
    last: u32,
    prev: i32,
    key: String,
    marker: std::path::PathBuf,
    guarded: bool,
    audio: Option<IAudioEndpointVolume>,
    level: Option<f32>,
    check: Instant,
}
impl System {
    pub fn new(dir: &std::path::Path) -> Self {
        unsafe {
            let name = wide("CatCursorInput");
            let h = GetModuleHandleW(null_mut());
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                lpszClassName: name.as_ptr(),
                hInstance: h,
                ..zeroed()
            };
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                0,
                name.as_ptr(),
                name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                h,
                null_mut(),
            );
            assert!(!hwnd.is_null());
            let dev = RAWINPUTDEVICE {
                usUsagePage: 1,
                usUsage: 2,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            };
            RegisterRawInputDevices(&dev, 1, size_of::<RAWINPUTDEVICE>() as _);
            RegisterHotKey(hwnd, 1, 0x4007, 67);
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            Self {
                hwnd,
                last: 0,
                prev: 0,
                key: String::new(),
                marker: dir.join(format!("cursor-{}", std::process::id())),
                guarded: false,
                audio: volume_device(),
                level: None,
                check: Instant::now(),
            }
        }
    }
    pub fn poll(&mut self, m: &mut Input, dpi: f64) -> (bool, bool) {
        unsafe {
            let mut p = zeroed();
            GetCursorPos(&mut p);
            m.cursor = Point {
                x: p.x as f64 / dpi,
                y: -p.y as f64 / dpi,
            };
            if let Some((min, max)) = work_area(m.cursor, dpi) {
                m.min = min;
                m.max = max;
            }
            let (clicks, wheel, event, hot) = RAW.take();
            m.scroll = wheel as f64 / 20.;
            let down = |key| (GetAsyncKeyState(key) < 0) as i32;
            let swap = GetSystemMetrics(SM_SWAPBUTTON) != 0;
            m.buttons = down(1) | down(2) << 1 | down(4) << 2;
            m.clicks = clicks | (m.buttons & !self.prev);
            self.prev = m.buttons;
            if swap {
                for v in [&mut m.clicks, &mut m.buttons] {
                    *v = (*v & 4) | ((*v & 1) << 1) | ((*v & 2) >> 1)
                }
            }
            let mut li = LASTINPUTINFO {
                cbSize: 8,
                dwTime: 0,
            };
            GetLastInputInfo(&mut li);
            m.typed = (self.last != 0 && self.last != li.dwTime && !event) as i32;
            self.last = li.dwTime;
            let mut ci: CURSORINFO = zeroed();
            ci.cbSize = size_of::<CURSORINFO>() as _;
            if GetCursorInfo(&mut ci) != 0 {
                m.busy = (ci.hCursor == LoadCursorW(null_mut(), IDC_WAIT)
                    || ci.hCursor == LoadCursorW(null_mut(), IDC_APPSTARTING))
                    as i32
            }
            let mut info: GUITHREADINFO = zeroed();
            info.cbSize = size_of::<GUITHREADINFO>() as _;
            if GetGUIThreadInfo(0, &mut info) != 0 {
                m.small = (info.flags & 0x1c != 0) as i32
            }
            if self.check.elapsed().as_millis() > 120 {
                self.check = Instant::now();
                let level = self
                    .audio
                    .as_ref()
                    .and_then(|a| a.GetMasterVolumeLevelScalar().ok());
                if let (Some(old), Some(new)) = (self.level, level) {
                    if (old - new).abs() > 0.004 {
                        m.volume = new as f64
                    }
                }
                self.level = level;
                if level.is_none() {
                    self.audio = volume_device()
                }
            }
            let mut q = 0;
            (hot, SHQueryUserNotificationState(&mut q) == 0 && q == 3)
        }
    }
    pub fn cursor(&mut self, cfg: &Value, own: bool, hidden: bool) {
        if own {
            if !self.key.is_empty() {
                restore();
                self.key.clear();
                let _ = std::fs::remove_file(&self.marker);
            }
            return;
        }
        let key = if hidden {
            "none".to_owned()
        } else {
            format!(
                "{}{}",
                string(cfg, "pointerShape", "dot"),
                string(cfg, "pointerPng", "")
            )
        };
        if self.key == key {
            return;
        }
        if !self.guarded {
            let Ok(exe) = std::env::current_exe() else {
                return;
            };
            if std::process::Command::new(exe)
                .arg("--guard")
                .arg(std::process::id().to_string())
                .arg(&self.marker)
                .spawn()
                .is_err()
            {
                return;
            }
            self.guarded = true;
        }
        if std::fs::write(&self.marker, []).is_err() {
            return;
        }
        let (img, (hx, hy)) = pointer(cfg);
        unsafe {
            let n = GetSystemMetrics(SM_CXCURSOR).max(32);
            let mut pixels =
                image::imageops::resize(&img, n as _, n as _, image::imageops::Lanczos3);
            for px in pixels.pixels_mut() {
                if hidden {
                    px.0 = [0; 4]
                } else {
                    px.0.swap(0, 2);
                    for i in 0..3 {
                        px[i] = (px[i] as u16 * px[3] as u16 / 255) as u8
                    }
                }
            }
            let mask = vec![255u8; ((n + 15) / 16 * 2 * n) as usize];
            let info = ICONINFO {
                fIcon: 0,
                xHotspot: hx * n as u32 / 144,
                yHotspot: hy * n as u32 / 144,
                hbmMask: CreateBitmap(n, n, 1, 1, mask.as_ptr().cast()),
                hbmColor: CreateBitmap(n, n, 1, 32, pixels.as_ptr().cast()),
            };
            for id in [32512, 32650] {
                let cur = CreateIconIndirect(&info);
                if !cur.is_null() && SetSystemCursor(cur, id) == 0 {
                    DestroyCursor(cur);
                }
            }
            DeleteObject(info.hbmColor);
            DeleteObject(info.hbmMask);
        }
        self.key = key
    }
}
impl Drop for System {
    fn drop(&mut self) {
        self.cursor(&Value::Null, true, false);
        unsafe {
            UnregisterHotKey(self.hwnd, 1);
            DestroyWindow(self.hwnd);
        }
    }
}

thread_local! {static CAT_PRESS:Cell<Option<POINT>>=const{Cell::new(None)};}
unsafe extern "system" fn cat_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        WM_LBUTTONDOWN => {
            let mut point = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ClientToScreen(hwnd, &mut point);
            CAT_PRESS.set(Some(point));
            SetCapture(hwnd);
            0
        }
        WM_LBUTTONUP => {
            if GetCapture() == hwnd {
                ReleaseCapture();
            }
            0
        }
        WM_CLOSE => 0,
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

/// Present premultiplied pixels explicitly. A WGL swap on a WS_EX_LAYERED
/// passthrough window can succeed without updating the desktop compositor.
pub struct Layer {
    hwnd: HWND,
    dc: HDC,
    bitmap: HBITMAP,
    original: HGDIOBJ,
    bits: *mut u8,
    size: [usize; 2],
    visible: bool,
    accepts_press: bool,
}
impl Layer {
    pub fn new() -> Self {
        Self::create(false)
    }
    fn create(interactive: bool) -> Self {
        unsafe {
            let class = wide(if interactive {
                "CatCursorYarnLayer"
            } else {
                "CatCursorPetLayer"
            });
            {
                let wc = WNDCLASSW {
                    lpfnWndProc: if interactive {
                        Some(yarn_proc)
                    } else {
                        Some(cat_proc)
                    },
                    lpszClassName: class.as_ptr(),
                    hInstance: GetModuleHandleW(null_mut()),
                    hCursor: LoadCursorW(null_mut(), IDC_HAND),
                    ..zeroed()
                };
                RegisterClassW(&wc);
            }
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TOPMOST
                    | (if interactive { 0 } else { WS_EX_TRANSPARENT })
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE,
                class.as_ptr(),
                wide(if interactive {
                    "Pawly Yarn"
                } else {
                    "Pawly Overlay"
                })
                .as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null_mut()),
                null_mut(),
            );
            let dc = CreateCompatibleDC(null_mut());
            assert!(
                !hwnd.is_null() && !dc.is_null(),
                "Cannot create desktop layer"
            );
            Self {
                hwnd,
                dc,
                bitmap: null_mut(),
                original: null_mut(),
                bits: null_mut(),
                size: [0, 0],
                visible: false,
                accepts_press: false,
            }
        }
    }
    pub fn cat_press(&mut self, enable: bool, dpi: f64) -> Option<Point> {
        if enable != self.accepts_press {
            unsafe {
                let style = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
                let new = if enable {
                    style & !WS_EX_TRANSPARENT
                } else {
                    style | WS_EX_TRANSPARENT
                };
                SetWindowLongW(self.hwnd, GWL_EXSTYLE, new as i32);
                if !enable && GetCapture() == self.hwnd {
                    ReleaseCapture();
                }
            }
            self.accepts_press = enable;
        }
        CAT_PRESS.take().filter(|_| enable).map(|p| Point {
            x: p.x as f64 / dpi,
            y: -p.y as f64 / dpi,
        })
    }
    pub fn hide(&mut self) {
        if self.visible {
            unsafe {
                ShowWindow(self.hwnd, SW_HIDE);
            }
            self.visible = false;
        }
    }
    fn draw(
        &mut self,
        frame: &egui::ColorImage,
        loc: egui::Pos2,
        dpi: f32,
        above: Option<&Layer>,
    ) -> bool {
        unsafe {
            let [w, h] = frame.size;
            if w == 0 || h == 0 || w * h != frame.pixels.len() {
                return false;
            }
            if self.size != frame.size {
                let mut info: BITMAPINFO = zeroed();
                info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
                info.bmiHeader.biWidth = w as _;
                info.bmiHeader.biHeight = -(h as i32);
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                info.bmiHeader.biCompression = BI_RGB;
                let mut bits = null_mut();
                let bitmap =
                    CreateDIBSection(self.dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
                if bitmap.is_null() {
                    return false;
                }
                let old = SelectObject(self.dc, bitmap);
                if old.is_null() {
                    DeleteObject(bitmap);
                    return false;
                }
                if self.original.is_null() {
                    self.original = old
                } else {
                    DeleteObject(self.bitmap);
                }
                self.bitmap = bitmap;
                self.bits = bits.cast();
                self.size = frame.size;
            }
            let dest = std::slice::from_raw_parts_mut(self.bits, w * h * 4);
            for (rgba, bgra) in frame.pixels.iter().zip(dest.chunks_exact_mut(4)) {
                let [r, g, b, a] = rgba.to_array();
                bgra.copy_from_slice(&[b, g, r, a]);
            }
            let pos = POINT {
                x: (loc.x * dpi).round() as _,
                y: (loc.y * dpi).round() as _,
            };
            let size = SIZE {
                cx: w as _,
                cy: h as _,
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as _,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as _,
            };
            if UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &pos,
                &size,
                self.dc,
                &POINT { x: 0, y: 0 },
                0,
                &blend,
                ULW_ALPHA,
            ) == 0
            {
                return false;
            }
            // Place the ball directly behind the cat on first show and
            // repair the order if Windows raises it during interaction.
            let above = above.filter(|layer| layer.visible);
            let misplaced =
                above.is_some_and(|layer| GetWindow(self.hwnd, GW_HWNDPREV) != layer.hwnd);
            if !self.visible || IsWindowVisible(self.hwnd) == 0 || misplaced {
                SetWindowPos(
                    self.hwnd,
                    above.map_or(HWND_TOPMOST, |layer| layer.hwnd),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                self.visible = IsWindowVisible(self.hwnd) != 0;
            }
            self.visible
        }
    }
    // Smoke tests inspect the native DIB after UpdateLayeredWindow succeeds.
    pub fn snapshot(&self, path: &Path) -> Result<(), String> {
        if !self.visible || self.bits.is_null() {
            return Err("No presented desktop layer".into());
        }
        let [w, h] = self.size;
        let mut data = unsafe { std::slice::from_raw_parts(self.bits, w * h * 4) }.to_owned();
        let mut lit = 0;
        let mut clear = 0;
        for p in data.chunks_exact_mut(4) {
            p.swap(0, 2);
            if p[3] > 60 {
                lit += 1
            } else if p[3] == 0 {
                clear += 1
            }
        }
        if lit < 40 || clear < 40 {
            return Err(format!(
                "Unexpected layer alpha: {lit} visible, {clear} transparent"
            ));
        }
        image::save_buffer(path, &data, w as _, h as _, image::ColorType::Rgba8)
            .map_err(|e| e.to_string())
    }
    pub fn present(
        &mut self,
        ctx: &egui::Context,
        ready: bool,
        loc: egui::Pos2,
        direct: Option<&egui::ColorImage>,
    ) -> bool {
        if !ready {
            self.hide();
            return false;
        }
        if let Some(frame) = direct {
            if !self.draw(frame, loc, ctx.pixels_per_point(), None) {
                self.hide();
            }
            return self.visible;
        }
        let frame = ctx.input(|i| {
            i.events.iter().rev().find_map(|e| match e {
                egui::Event::Screenshot {
                    image, viewport_id, ..
                } if *viewport_id == Id::ROOT => Some(image.clone()),
                _ => None,
            })
        });
        ctx.send_viewport_cmd(Cmd::Screenshot(Default::default()));
        if let Some(frame) = frame {
            if !self.draw(&frame, loc, ctx.pixels_per_point(), None) {
                self.hide();
            }
        }
        self.visible
    }
}
impl Drop for Layer {
    fn drop(&mut self) {
        unsafe {
            if !self.bitmap.is_null() {
                SelectObject(self.dc, self.original);
                DeleteObject(self.bitmap);
            }
            DeleteDC(self.dc);
            DestroyWindow(self.hwnd);
        }
    }
}

pub fn work_area(pos: Point, dpi: f64) -> Option<(Point, Point)> {
    unsafe {
        let at = POINT {
            x: (pos.x * dpi).round() as _,
            y: (-pos.y * dpi).round() as _,
        };
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as _;
        if GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return None;
        }
        let r = info.rcWork;
        Some((
            Point {
                x: r.left as f64 / dpi,
                y: -(r.bottom as f64) / dpi,
            },
            Point {
                x: r.right as f64 / dpi,
                y: -(r.top as f64) / dpi,
            },
        ))
    }
}

// Hit-testing on a layered HWND skips the fully transparent pixels.
// Only button presses delivered to the yarn itself may grab or put it away.
thread_local! {static YARN_INPUT:Cell<(bool,bool)>=const{Cell::new((false,false))};}
unsafe extern "system" fn yarn_proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        WM_LBUTTONDOWN => {
            YARN_INPUT.set((true, false));
            0
        }
        WM_RBUTTONDOWN => {
            YARN_INPUT.set((false, true));
            0
        }
        WM_CLOSE => 0,
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

pub struct Yarn {
    layer: Layer,
    frame: egui::ColorImage,
    orientation: Option<yarn::Rotation>,
}
impl Yarn {
    pub fn new() -> Self {
        Self {
            layer: Layer::create(true),
            frame: egui::ColorImage::default(),
            orientation: None,
        }
    }
    pub fn input(&self) -> (bool, bool) {
        YARN_INPUT.take()
    }
    pub fn hide(&mut self) {
        self.layer.hide();
        YARN_INPUT.take();
    }
    pub fn present(&mut self, b: &shell::Ball, dpi: f32, cat: &Layer) -> bool {
        let n = (66. * dpi).round().max(1.) as usize;
        let mid = n as f32 / 2.;
        if self.orientation != Some(b.rotation) || self.frame.size != [n, n] {
            self.frame = yarn::render(b.rotation, n);
            self.orientation = Some(b.rotation);
        }
        let loc = pos2(b.pos.x as f32 - mid / dpi, -b.pos.y as f32 - mid / dpi);
        self.layer.draw(&self.frame, loc, dpi, Some(cat))
    }
    pub fn snapshot(&self, p: &Path) -> Result<(), String> {
        self.layer.snapshot(p)
    }
}

#[cfg(test)]
#[test]
fn yarn_stays_below_cat_after_show_and_raise() {
    let mut cat = Layer::new();
    let mut yarn = Yarn::new();
    let b = shell::Ball::toss(
        Point {
            x: -13500.,
            y: 13500.,
        },
        0.,
    );
    let image = egui::ColorImage::new([66, 66], egui::Color32::WHITE);
    assert!(cat.draw(&image, pos2(-13533., -13533.), 1., None));
    for step in 0..3 {
        if step == 1 {
            yarn.hide();
        }
        if step == 2 {
            unsafe {
                SetWindowPos(
                    yarn.layer.hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
                );
            }
        }
        assert!(yarn.present(&b, 1., &cat));
        assert_eq!(unsafe { GetWindow(yarn.layer.hwnd, GW_HWNDPREV) }, cat.hwnd);
    }
}

#[test]
fn cat_accepts_presses_only_in_independent_mode() {
    let mut cat = Layer::new();
    let transparent = |cat: &Layer| unsafe {
        GetWindowLongW(cat.hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT != 0
    };
    assert!(transparent(&cat));
    assert!(cat.cat_press(true, 1.).is_none());
    assert!(!transparent(&cat));
    unsafe {
        SendMessageW(cat.hwnd, WM_LBUTTONDOWN, 1, (40 << 16) | 30);
        SendMessageW(cat.hwnd, WM_LBUTTONUP, 0, 0);
    }
    let point = cat.cat_press(true, 2.).unwrap();
    assert_eq!((point.x, point.y), (15., -20.));
    assert!(cat.cat_press(false, 1.).is_none());
    assert!(transparent(&cat));
}
