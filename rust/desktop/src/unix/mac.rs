use super::*;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSScreen, NSWindowCollectionBehavior as BehaviorFlags};

// Cocoa uses points measured upwards from the primary display's bottom edge.
// Pawly also measures upwards, but its origin is the primary display's top left.
fn bounds(top: f64, x: f64, y: f64, w: f64, h: f64) -> (Point, Point) {
    (
        Point { x, y: y - top },
        Point {
            x: x + w,
            y: y + h - top,
        },
    )
}

pub(crate) fn work_area(p: Point) -> Option<(Point, Point)> {
    let screens = NSScreen::screens(MainThreadMarker::new()?);
    let top = screens.firstObject()?.frame().size.height;
    for screen in screens.iter() {
        let r = screen.frame();
        let (min, max) = bounds(top, r.origin.x, r.origin.y, r.size.width, r.size.height);
        if p.x >= min.x && p.x < max.x && p.y <= max.y && p.y > min.y {
            let v = screen.visibleFrame();
            return Some(bounds(
                top,
                v.origin.x,
                v.origin.y,
                v.size.width,
                v.size.height,
            ));
        }
    }
    None
}

// Keep the three borderless windows out of Cmd-` cycling and Mission Control.
// eframe recreates the pointer and yarn windows when their visibility changes.
pub(crate) fn overlays() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let flags = BehaviorFlags::CanJoinAllSpaces
        | BehaviorFlags::Stationary
        | BehaviorFlags::IgnoresCycle
        | BehaviorFlags::FullScreenAuxiliary;
    for window in NSApplication::sharedApplication(mtm).windows().iter() {
        if window.collectionBehavior() == flags {
            continue;
        }
        let level = match window.title().to_string().as_str() {
            "Pawly Yarn" => 3,
            "Pawly Overlay" => 4,
            "Pawly Pointer" => 5,
            _ => continue,
        };
        window.setHasShadow(false);
        window.setHidesOnDeactivate(false);
        window.setExcludedFromWindowsMenu(true);
        window.setLevel(level);
        window.setCollectionBehavior(flags);
    }
}

#[cfg(test)]
#[test]
fn visible_frame_handles_dock_and_left_display() {
    let (a, b) = bounds(900., -1280., 48., 1280., 824.);
    assert_eq!((a.x, a.y, b.x, b.y), (-1280., -852., 0., -28.));
}

use std::{
    ffi::c_void,
    ptr::null_mut,
    sync::atomic::{AtomicI32, Ordering},
};
type Ref = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct XY {
    x: f64,
    y: f64,
}
#[repr(C)]
struct Rect {
    origin: XY,
    size: XY,
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreate(source: Ref) -> Ref;
    fn CGEventGetLocation(event: Ref) -> XY;
    fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    fn CGEventSourceKeyState(state: i32, key: u16) -> bool;
    fn CGEventSourceFlagsState(state: i32) -> u64;
    fn CGEventSourceCounterForEventType(state: i32, kind: u32) -> u32;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(id: u32) -> Rect;
    fn CGGetDisplaysWithPoint(p: XY, n: u32, list: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayHideCursor(id: u32) -> i32;
    fn CGDisplayShowCursor(id: u32) -> i32;
    fn CGEventTapCreate(
        location: u32,
        placement: u32,
        options: u32,
        events: u64,
        callback: unsafe extern "C" fn(Ref, u32, Ref, Ref) -> Ref,
        data: Ref,
    ) -> Ref;
    fn CGEventTapEnable(tap: Ref, enabled: bool);
    fn CGEventGetIntegerValueField(event: Ref, field: u32) -> i64;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(obj: Ref);
    fn CFMachPortCreateRunLoopSource(allocator: Ref, port: Ref, order: isize) -> Ref;
    fn CFMachPortInvalidate(port: Ref);
    fn CFRunLoopGetCurrent() -> Ref;
    fn CFRunLoopAddSource(run: Ref, source: Ref, mode: Ref);
    static kCFRunLoopCommonModes: Ref;
}
static WHEEL_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(crate) fn wheel_active() -> bool {
    WHEEL_ACTIVE.load(Ordering::Relaxed)
}
static RESTART: AtomicI32 = AtomicI32::new(0);
static WHEEL: AtomicI32 = AtomicI32::new(0);
unsafe extern "C" fn wheel(_: Ref, kind: u32, e: Ref, _: Ref) -> Ref {
    if kind == 22 {
        // Preserve fractional trackpad movement. Only vertical deltas drive rolls.
        let units = if CGEventGetIntegerValueField(e, 88) != 0 {
            CGEventGetIntegerValueField(e, 96).clamp(-400, 400)
        } else {
            CGEventGetIntegerValueField(e, 11).clamp(-40, 40) * 10
        };
        WHEEL.fetch_add(units as i32, Ordering::Relaxed);
    } else if kind == u32::MAX {
        RESTART.store(1, Ordering::Relaxed);
    }
    e
}
pub struct Native {
    tap: Ref,
    keys: u32,
    buttons: i32,
    hot: bool,
    press: [u32; 3],
}
impl Native {
    pub fn new() -> Self {
        unsafe {
            let tap = CGEventTapCreate(1, 1, 1, 1 << 22, wheel, null_mut());
            if !tap.is_null() {
                let src = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
                if !src.is_null() {
                    CFRunLoopAddSource(CFRunLoopGetCurrent(), src, kCFRunLoopCommonModes);
                    CFRelease(src);
                    WHEEL_ACTIVE.store(true, Ordering::Relaxed);
                }
            }
            Self {
                tap,
                keys: CGEventSourceCounterForEventType(0, 10),
                buttons: 0,
                hot: false,
                press: [1, 3, 25].map(|kind| CGEventSourceCounterForEventType(0, kind)),
            }
        }
    }
    pub fn poll(&mut self, m: &mut Input, _: f64) -> (bool, bool) {
        unsafe {
            if RESTART.swap(0, Ordering::Relaxed) != 0 && !self.tap.is_null() {
                CGEventTapEnable(self.tap, true);
            }
            let event = CGEventCreate(null_mut());
            if event.is_null() {
                return (false, true);
            }
            let p = CGEventGetLocation(event);
            CFRelease(event);
            m.cursor = Point { x: p.x, y: -p.y };
            let mut id = CGMainDisplayID();
            let mut count = 0;
            CGGetDisplaysWithPoint(p, 1, &mut id, &mut count);
            let r = CGDisplayBounds(id);
            m.min = Point {
                x: r.origin.x,
                y: -r.origin.y - r.size.y,
            };
            m.max = Point {
                x: r.origin.x + r.size.x,
                y: -r.origin.y,
            };
            if let Some(area) = work_area(m.cursor) {
                (m.min, m.max) = area;
            }
            for (i, kind) in [1, 3, 25].iter().enumerate() {
                if CGEventSourceButtonState(0, i as u32) {
                    m.buttons |= 1 << i
                }
                let total = CGEventSourceCounterForEventType(0, *kind);
                if total != self.press[i] {
                    m.clicks |= 1 << i
                }
                self.press[i] = total;
            }
            m.clicks |= m.buttons & !self.buttons;
            self.buttons = m.buttons;
            let keys = CGEventSourceCounterForEventType(0, 10);
            m.typed = (keys != self.keys) as i32;
            self.keys = keys;
            m.scroll = WHEEL.swap(0, Ordering::Relaxed) as f64 * 0.3;
            let state =
                CGEventSourceFlagsState(0) & 0xe0000 == 0xe0000 && CGEventSourceKeyState(0, 8);
            let hot = state && !self.hot;
            self.hot = state;
            (hot, false)
        }
    }
    pub fn hide(&self, hide: bool) -> bool {
        unsafe {
            let id = CGMainDisplayID();
            (if hide {
                CGDisplayHideCursor(id)
            } else {
                CGDisplayShowCursor(id)
            }) == 0
        }
    }
}
impl Drop for Native {
    fn drop(&mut self) {
        unsafe {
            if !self.tap.is_null() {
                WHEEL_ACTIVE.store(false, Ordering::Relaxed);
                CFMachPortInvalidate(self.tap);
                CFRelease(self.tap)
            }
        }
    }
}

pub(crate) fn sound(bytes: &[u8]) -> Option<objc2::rc::Retained<objc2_app_kit::NSSound>> {
    use objc2::AnyThread;
    use objc2_app_kit::NSSound;
    NSSound::initWithData(
        NSSound::alloc(),
        &objc2_foundation::NSData::with_bytes(bytes),
    )
}
