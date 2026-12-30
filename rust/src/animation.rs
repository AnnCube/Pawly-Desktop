//! Procedural joint targets and damped animation springs.
use crate::behavior::Action::{self, *};
use std::f32::consts::{PI, TAU};
use std::ops::{Add, AddAssign, Mul, Sub};
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub fn v(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
impl Add for V3 {
    type Output = Self;
    fn add(self, t: Self) -> Self {
        v(self.x + t.x, self.y + t.y, self.z + t.z)
    }
}
impl Sub for V3 {
    type Output = Self;
    fn sub(self, t: Self) -> Self {
        v(self.x - t.x, self.y - t.y, self.z - t.z)
    }
}
impl Mul<f32> for V3 {
    type Output = Self;
    fn mul(self, t: f32) -> Self {
        v(self.x * t, self.y * t, self.z * t)
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, t: Self) {
        *self = *self + t;
    }
}
pub fn mix(a: V3, b: V3, t: f32) -> V3 {
    a + (b - a) * t
}
fn sin(a: f32) -> f32 {
    a.sin()
}
fn cos(a: f32) -> f32 {
    a.cos()
}
fn min(a: f32, b: f32) -> f32 {
    a.min(b)
}
fn max(a: f32, b: f32) -> f32 {
    a.max(b)
}
fn abs(a: f32) -> f32 {
    a.abs()
}
fn frac(a: f32) -> f32 {
    a - a.floor()
}
pub fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(2. * PI) - PI
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Pose {
    pub hip: V3,
    pub chest: V3,
    pub head: V3,
    pub fl: V3,
    pub fr: V3,
    pub hl: V3,
    pub hr: V3,
    pub tail_base: V3,
    pub head_yaw: f32,
    pub head_pitch: f32,
    pub head_roll: f32,
    pub ear_back: f32,
    pub tail_up: f32,
    pub tail_curl: f32,
    pub tail_side: f32,
    pub tail_side_curl: f32,
    pub roll_x: f32,
    pub roll_y: f32,
    pub lift: f32,
    pub hip_r: f32,
    pub chest_r: f32,
    pub eye_open: f32,
    pub mouth: f32,
    pub tuck: f32,
    pub squash: f32,
    pub tail_wave: f32,
}
pub fn rest() -> Pose {
    Pose {
        hip: v(-17., 0., 33.),
        chest: v(11., 0., 34.),
        head: v(23., 0., 58.),
        fl: v(13., 7., 5.),
        fr: v(13., -7., 5.),
        hl: v(-20., 7.5, 5.),
        hr: v(-20., -7.5, 5.),
        tail_base: v(-11., 0., 7.),
        head_pitch: 0.24,
        tail_up: 0.98,
        tail_curl: 0.135,
        hip_r: 14.5,
        chest_r: 13.5,
        eye_open: 1.,
        tail_wave: 0.1,
        ..Default::default()
    }
}
fn speed() -> Pose {
    Pose {
        hip: all(1.),
        chest: all(1.),
        head: all(0.82),
        fl: all(1.5),
        fr: all(1.5),
        hl: all(1.5),
        hr: all(1.5),
        tail_base: all(1.),
        head_yaw: 0.8,
        head_pitch: 0.8,
        head_roll: 0.7,
        ear_back: 0.95,
        tail_up: 0.55,
        tail_curl: 0.42,
        tail_side: 0.5,
        tail_side_curl: 0.4,
        roll_x: 0.8,
        roll_y: 0.8,
        lift: 1.,
        hip_r: 1.,
        chest_r: 1.,
        eye_open: 2.,
        mouth: 1.4,
        tuck: 1.2,
        squash: 0.9,
        tail_wave: 0.6,
    }
}
fn calm() -> Pose {
    Pose {
        hip: all(0.68),
        chest: all(0.68),
        head: all(0.55),
        fl: all(1.),
        fr: all(1.),
        hl: all(1.),
        hr: all(1.),
        tail_base: all(1.),
        head_yaw: 0.6,
        head_pitch: 0.5,
        head_roll: 0.5,
        ear_back: 0.35,
        tail_up: 0.75,
        tail_curl: 0.7,
        tail_side: 0.5,
        tail_side_curl: 0.55,
        roll_x: 0.8,
        roll_y: 1.,
        lift: 0.8,
        hip_r: 0.6,
        chest_r: 0.6,
        eye_open: 1.,
        mouth: 0.7,
        tuck: 1.,
        squash: 0.34,
        tail_wave: 1.,
    }
}

fn all(a: f32) -> V3 {
    v(a, a, a)
}
const _: () = assert!(std::mem::size_of::<Pose>() == 42 * 4);
/// # Safety
/// x and velocity must address disjoint poses. goal is read only.
pub unsafe fn cat_spring(x: &mut Pose, velocity: &mut Pose, goal: &Pose, rate: f32, dt: f32) {
    // Pose consists exclusively of 42 contiguous f32 channels.
    let x = &mut *(x as *mut Pose as *mut [f32; 42]);
    let vel = &mut *(velocity as *mut Pose as *mut [f32; 42]);
    let goal = &*(goal as *const Pose as *const [f32; 42]);
    let speed = std::mem::transmute::<Pose, [f32; 42]>(speed());
    let calm = std::mem::transmute::<Pose, [f32; 42]>(calm());
    let steps = (dt * 240.).ceil().clamp(1., 12.) as usize;
    let h = dt / steps as f32;
    for i in 0..42 {
        let w = rate * speed[i];
        for _ in 0..steps {
            vel[i] = (vel[i] + w * w * h * (goal[i] - x[i])) / (1. + 2. * calm[i] * w * h);
            x[i] += vel[i] * h;
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Params {
    pub act: Action,
    pub groom: i32,
    pub toy: i32,
    pub batting: i32,
    pub t: f32,
    pub time: f32,
    pub phase: f32,
    pub heading: f32,
    pub wheel_dizzy_for: f32,
    pub roll_angle: f32,
    pub push: f32,
    pub turn_rate: f32,
    pub blink_at: f32,
    pub twitch_at: f32,
    pub skid: f32,
    pub pad_lift: f32,
    pub look_at: f32,
}
pub fn target(a: Params) -> Pose {
    target_with_recovery(a, 1.5)
}
pub fn target_with_recovery(a: Params, recovery: f32) -> Pose {
    let Params {
        act,
        groom,
        toy,
        batting,
        t,
        time,
        phase,
        heading,
        wheel_dizzy_for,
        roll_angle,
        push,
        turn_rate,
        blink_at,
        twitch_at,
        skid,
        pad_lift,
        look_at,
    } = a;
    let batting = batting != 0;
    let view_side = if heading.cos() <= 0. { 1. } else { -1. };
    let mut p = rest();

    if wheel_dizzy_for > 0. {
        let progress = (t - wheel_dizzy_for) / recovery.max(0.001);
        let rise = smooth(progress);
        let slump = 1. - rise;
        let sway = sin(t * 6.) * slump;
        p.hip.z -= 16. * slump;
        p.chest.z -= 10. * slump;
        p.head += v(-8. * slump, 6. * sway, -20. * slump);
        p.head_roll = 0.42 * sway;
        p.head_pitch -= 0.34 * slump;
        p.ear_back = 0.65 * slump;
        p.tail_up -= 0.95 * slump;
        p.eye_open = if t < wheel_dizzy_for {
            1.
        } else {
            smooth((progress * 1.5 - 0.35) / 0.55)
        };
        return p;
    }
    let breathe = sin(time * 2.4);
    match act {
        Idle | Purr | Meow | LeftPaw | RightPaw | BothPaws => {
            p.head.z += breathe * 0.7;
            p.chest.z += breathe * 0.4;
            p.tail_up += sin(time * 1.7) * 0.14;
            p.tail_curl += sin(time * 1.7 - 0.9) * 0.1;
            p.tail_side = sin(time * 1.1) * 0.3;
        }
        Walk => {
            walk(&mut p, phase);
        }
        Run => {
            run(&mut p, phase);
        }
        Sit => {
            sit(&mut p, time);
        }
        Play => {
            toy_pose(&mut p, toy, t);
        }
        Loading => {
            sit(&mut p, time);
            p.head_roll = sin(time * 2.6) * 0.2;
            p.head.y = -sin(time * 2.6) * 2.5;
        }
        Sleep => {
            if t < 0.45 {
                sit(&mut p, time);
            } else {
                loaf(&mut p, time);
            }
        }
        Wake => {
            if t < 0.12 {
                loaf(&mut p, time);
            } else if t < 0.65 {
                bow(&mut p);
            }
        }
        Stretch => {
            if t < 1.1 {
                bow(&mut p);
                p.tail_up += sin(time * 6.) * 0.1;
            }
        }
        Lift => {
            use crate::behavior::{SCRUFF_X, SCRUFF_Z};
            let neck = v(SCRUFF_X as f32, 0., SCRUFF_Z as f32);
            let swing = (0.76 * push + 0.04 * sin(4.6 * t)).clamp(-0.95, 0.95);
            let arc = |x, y, z, amount: f32| {
                let (sn, cs) = (swing * amount).sin_cos();
                let d = v(x, y, z) - neck;
                neck + v(cs * d.x - sn * d.z, d.y, sn * d.x + cs * d.z)
            };
            let dangle = 1.8 * sin(5.1 * t + 0.7);
            let bob = turn_rate * 5.;
            p.head = v(22., 0., 82. + 0.7 * sin(t * 3.1));
            p.chest = arc(0., 0., 68., 0.28);
            p.hip = arc(-8., 0., 41. - bob * 0.45, 0.94);
            p.head_pitch = -0.32;
            p.head_yaw = 0.38 * view_side;
            p.head_roll = 0.06 * sin(t * 3.1) - 0.11 * swing;
            p.ear_back = 0.38;
            p.eye_open = 0.88 - 0.8 * smooth((0.1 - abs(t % 2.8 - 1.9)) / 0.08);
            p.fl = arc(17., 9., 37. + dangle - bob, 0.64);
            p.fr = arc(14., -9., 37. - dangle - bob, 0.64);
            p.hl = arc(-4., 8., 12. - dangle - bob, 1.1);
            p.hr = arc(-7., -8., 12. + dangle - bob, 1.1);
            p.tail_base = v(-10., 0., -5.);
            p.tail_up = -1.28 - swing;
            p.tail_curl = 0.055;
            p.tail_side = 0.46 * sin(t * 3.);
            p.tail_wave = 0.06;
        }
        ShakeHead => {
            let impact = sin(PI * (t / 0.26).clamp(0., 1.));
            let u = ((t - 0.19) / 0.68).clamp(0., 1.);
            let envelope = sin(PI * u);
            let shake = sin(u * TAU * 3.) * envelope;
            p.chest.z -= 8. * impact;
            p.hip.z -= 6. * impact;
            p.head.z -= 11. * impact + 3. * envelope;
            p.head_yaw = 1.05 * shake;
            p.head_roll = 0.45 * cos(u * TAU * 3.) * envelope;
            p.head.y = 4. * shake;
            p.ear_back = 0.67 * envelope;
            p.eye_open = 1. - smooth(envelope * 2.3);
            p.tail_up -= 0.55 * impact;
            p.tail_side = -0.42 * shake;
        }
        Drag => {
            walk(&mut p, phase);
            let hl = p.hl;
            let hr = p.hr;
            bow(&mut p);
            p.hl = hl;
            p.hr = hr;
            p.hip = v(-13., 0., 35.);
            p.chest = v(15., 0., 24.);
            p.head = v(25., 0., 41.);
            p.fl = v(32., 5., 7.);
            p.fr = v(32., -5., 7.);
        }
        Roll => {
            p.hip = v(-6., 0., 21.);
            p.chest = v(6., 0., 23.);
            p.head = v(9., 0., 27.);
            p.hip_r = 18.5;
            p.chest_r = 18.;
            p.fl = v(12., 5., 11.);
            p.fr = v(12., -5., 11.);
            p.hl = v(3., 7., 7.);
            p.hr = v(3., -7., 7.);
            p.head_pitch = -0.7;
            p.ear_back = 0.8;
            p.tuck = 1.;
            p.tail_base = v(-13., 0., -4.);
            p.tail_up = -1.2;
            p.tail_curl = 0.62;
            p.tail_wave = 0.;
            p.roll_y = roll_angle;
        }
        Fall => {
            p.tail_up = 0.5;
            if t < 0.8 {
                run(&mut p, phase);
                p.head.z += 4.;
            } else if t < 2.15 {
                let k = sin(time * 9.) * 1.5;
                p.roll_x = PI * 0.9;
                p.lift = 2.;
                p.hip = v(-16., 0., 33.);
                p.chest = v(12., 0., 34.);
                p.head = v(34., 0., 37.);
                p.head_pitch = -0.85;
                p.head_yaw = 0.35 * view_side;
                p.fl = v(14. + k, 8., 1.);
                p.fr = v(10. - k, -8., 1.);
                p.hl = v(-20. - k, 8., 1.);
                p.hr = v(-16. + k, -8., 1.);
                p.tail_up = 0.;
                p.tail_curl = 0.02;
            } else {
                loaf(&mut p, time);
                p.head.z += 8.;
            }
        }
    }

    match act {
        LeftPaw | RightPaw | BothPaws => {
            let both = act == BothPaws;
            let hit = 0.07;
            if batting {
                let side = if act == LeftPaw { 1. } else { -1. };
                let sweep = smooth((t - 0.09) / 0.17);
                let paw = v(
                    33.,
                    side * (22. - 24. * sweep + 20. * smooth((t - 0.3) / 0.25)),
                    5. + 10. * (1. - smooth(t / 0.14)),
                );
                p.fl = if side > 0. { paw } else { v(27., 18., 5.) };
                p.fr = if side < 0. { paw } else { v(27., -18., 5.) };
                p.head.y += side * (5. - 10. * smooth(t / 0.55));
                p.head_pitch = -0.22;
            } else if t < hit {
                // lift the paw
                let up = v(25., 0., 32.);
                p.squash = 0.07;
                if both {
                    p.lift = 9.;
                    p.fl = up + v(4., 6., -6.);
                    p.fr = up + v(4., -6., -6.);
                    p.chest.z += 6.;
                    p.head += v(0., 0., 5.);
                } else {
                    p.chest += v(0., 0., 4.);
                    p.head += v(-2., 0., 4.);
                    if act == LeftPaw {
                        p.fl = up + v(0., 7., 0.);
                    } else {
                        p.fr = up + v(0., -7., 0.);
                    }
                }
            } else if t < 0.3 {
                // and slap it down on the pointer
                p.chest = v(16., 0., 26.);
                p.head = v(28., 0., 45.);
                p.head_pitch = 0.05;
                if both || act == LeftPaw {
                    p.fl = v(32., 4., 5.);
                }
                if both || act == RightPaw {
                    p.fr = v(32., -4., 5.);
                }
                p.tail_up = 1.5;
                p.squash = if both { -0.12 } else { -0.07 };
            }
        }
        Meow => {
            let k = smooth(t / 0.12) * (1. - smooth((t - 0.8) / 0.25));
            p.squash = 0.07 * k;
            p.head_pitch = 0.24 + 0.3 * k;
            p.head.z += 3. * k;
            p.mouth = k;
            p.ear_back = 0.35 * k;
        }
        Purr => {
            p.head.y = sin(time * 40.) * 0.5;
            p.hip.y = -sin(time * 40.) * 0.5;
            p.head_pitch = 0.22;
            let f = phase * 1.;
            p.fl += foot(f, 3., 4.);
            p.hr += foot(f, 3., 4.);
            p.fr += foot(f + 0.5, 3., 4.);
            p.hl += foot(f + 0.5, 3., 4.);
        }
        _ => {}
    }

    // At rest, look towards the person at the screen, and keep the resting tail on the visible side.
    let look = wrap(-PI / 2. - heading);
    match act {
        Sit | Loading | Sleep => {
            p.head_yaw = max(-0.5, min(0.5, look));
            p.tail_side *= view_side;
            p.tail_side_curl *= view_side;
        }
        Idle => {
            p.head_yaw = max(-0.25, min(0.25, look));
        }
        _ => {}
    }
    if act == Idle || act == Walk || act == Run {
        let lean = push * 6.;
        let bend = max(-1., min(1., turn_rate * 0.09));
        p.chest.x -= lean * 0.4;
        p.head.x -= lean;
        p.head.z -= abs(lean) * 0.3;
        p.hip.z -= max(0., -lean) * 0.6;
        p.ear_back += max(0., push) * 0.5;
        p.tail_up -= push * 0.12;
        p.tail_side -= bend * 0.8;
        p.tail_side_curl -= bend * 0.05;
        p.head_yaw += bend * 0.35;
        p.head_roll -= bend * 0.16;
        p.head.y += bend * 3.;
        p.hip.y -= bend * 2.;
    }
    if act == Idle || act == Sit || act == Walk || act == Loading || act == Play {
        if time > blink_at {
            p.eye_open = 0.;
        }
        if time > twitch_at {
            p.ear_back += 0.3;
        }
    }
    if skid > 0. && matches!(act, Run | Walk | Idle) {
        p.hip = mix(p.hip, v(-18., 0., 18.), skid);
        p.chest = mix(p.chest, v(9., 0., 19.), skid);
        p.head = mix(p.head, v(21., 0., 37.), skid);
        p.fl = mix(p.fl, v(38., 11., 5.), skid);
        p.fr = mix(p.fr, v(35., -11., 5.), skid);
        p.hl = mix(p.hl, v(-9., 10., 5.), skid);
        p.hr = mix(p.hr, v(-13., -10., 5.), skid);
        p.lift *= 1. - skid;
        p.ear_back += skid * 0.8;
        p.tail_up -= skid * 0.55;
    }
    if pad_lift > 0. {
        p.fl = mix(p.fl, v(26., 10., 31.), pad_lift);
        p.fr = mix(p.fr, v(26., -10., 31.), pad_lift);
        p.head_yaw *= 1. - pad_lift;
    }
    if !look_at.is_nan() {
        p.head_yaw = look_at;
    }
    if act == Sit && groom != 0 {
        groom_pose(&mut p, groom, t, view_side);
    }
    p
}

fn foot(mut p: f32, amp: f32, lift: f32) -> V3 {
    p = frac(p);
    if p < 0.55 {
        return v(amp * (1. - 2. * p / 0.55), 0., 0.);
    }
    let q = (p - 0.55) / 0.45;
    v(amp * (-1. + 2. * smooth(q)), 0., lift * sin(PI * q))
}

fn walk(p: &mut Pose, phase: f32) {
    let a = 11.;
    let w = phase * 2. * PI;
    p.fl += foot(phase, a, 8.);
    p.hr += foot(phase + 0.08, a, 7.);
    p.fr += foot(phase + 0.5, a, 8.);
    p.hl += foot(phase + 0.58, a, 7.);
    let bob = sin(w * 2.) * 1.6;
    p.hip.z += bob;
    p.chest.z -= bob * 0.6;
    p.head.z -= bob * 0.5;
    p.head.x += sin(w * 2. + 0.6) * 0.9;
    p.hip.y = sin(w) * 1.2;
    p.chest.y = -sin(w) * 1.;
    p.tail_up = 0.95 + sin(w * 2.) * 0.07;
    p.tail_side = sin(w) * 0.32;
    p.tail_curl = 0.15;
    p.tail_wave = 0.14;
    p.squash = sin(w * 2. + 0.5) * 0.022;
    p.head_roll = sin(w) * 0.045;
}
fn run(p: &mut Pose, phase: f32) {
    let w = phase * 2. * PI;
    let s = sin(w);
    let c = cos(w);
    p.hip = v(-18. - s * 4., 0., 29. + c * 4.);
    p.chest = v(12. + s * 4., 0., 30. - c * 3.);
    p.head = v(27. + s * 3., 0., 50. - c * 2.5);
    p.lift = max(0., s) * 7.;
    p.fl = v(14. + s * 20., 6., 5. + max(0., c) * 9.);
    p.fr = v(
        14. + sin(w - 0.5) * 20.,
        -6.,
        5. + max(0., cos(w - 0.5)) * 9.,
    );
    p.hl = v(-17. - s * 19., 6.5, 5. + max(0., -c) * 7.);
    p.hr = v(
        -17. - sin(w - 0.4) * 19.,
        -6.5,
        5. + max(0., -cos(w - 0.4)) * 7.,
    );
    p.squash = s * 0.05;
    p.tail_up = 0.6 + c * 0.2;
    p.tail_curl = 0.07 + s * 0.05;
    p.tail_wave = 0.16;
    p.ear_back = 0.35;
    p.hip_r = 13.5;
    p.chest_r = 12.5;
}
// Work on the camera-facing side. Ease out to the same seated pose before wandering on.
fn groom_pose(p: &mut Pose, groom: i32, t: f32, view_side: f32) {
    let side = view_side;
    let u = t - 0.28;
    let weight = smooth(u / 0.5) * smooth((3.6 - t) / 0.55);
    let lick = 0.5 - 0.5 * cos((u - 0.45) * 2. * PI / 0.56);
    let (yaw, pitch, tilt);
    let mut ear = 0.;
    let mut mouth = 0.;
    let head;
    if groom == 3 {
        let kick = sin(u * 2. * PI * 3.8);
        head = v(7., side * 4., 48. + kick * 1.4);
        yaw = -0.32;
        pitch = 0.2;
        tilt = -0.55 + 0.09 * kick;
        ear = 0.5 + 0.28 * kick;
        let paw = v(-3., side * (27. - 3. * kick), 48. + 8. * kick);
        if side > 0. {
            p.hl = mix(p.hl, paw, weight);
        } else {
            p.hr = mix(p.hr, paw, weight);
        }
        p.chest.z -= 6. * weight;
    } else if groom == 4 {
        let stroke = 0.5 - 0.5 * cos(u * 2. * PI / 0.78);
        head = v(8. - 6. * stroke, -side * 2., 55. - 6. * stroke);
        yaw = 0.96 + 0.44 * stroke;
        pitch = -0.38 - 0.35 * stroke;
        tilt = -0.28;
        mouth = stroke * 0.72;
        p.chest.y += side * 3. * weight;
        p.chest.z -= 5. * weight;
    } else {
        let wash = if groom == 2 {
            smooth((u - 1.) / 0.32)
        } else {
            0.
        };
        let wipe = 0.5 - 0.5 * cos((u - 1.14) * 2. * PI / 0.82);
        head = v(11., side * 3., 57. - 3. * lick * (1. - wash));
        yaw = 0.25;
        pitch = -0.34 - 0.17 * lick + wash * 0.38;
        tilt = -0.14 - wash * wipe * 0.28;
        mouth = lick * (1. - wash) * 0.85;
        let paw = mix(
            v(29., side * 10., 36. + 3. * lick),
            v(
                31. - 10. * wipe,
                side * (13. + 11. * wipe),
                47. + 21. * wipe,
            ),
            wash,
        );
        if side > 0. {
            p.fl = mix(p.fl, paw, weight);
        } else {
            p.fr = mix(p.fr, paw, weight);
        }
    }
    p.head = mix(p.head, head, weight);
    p.head_yaw += (side * yaw - p.head_yaw) * weight;
    p.head_pitch += (pitch - p.head_pitch) * weight;
    p.head_roll = side * tilt * weight;
    p.ear_back += ear * weight;
    p.mouth = mouth * weight;
    p.tail_side_curl += side * sin(u * 4.) * 0.14 * weight;
}

fn sit(p: &mut Pose, time: f32) {
    let b = sin(time * 2.1);
    p.hip = v(-8., 0., 17.);
    p.chest = v(4., 0., 38. + b * 0.5);
    p.head = v(9., 0., 63. + b * 0.8);
    p.hip_r = 18.5 + b * 0.2;
    p.chest_r = 14.5;
    p.fl = v(12., 5., 5.);
    p.fr = v(12., -5., 5.);
    p.hl = v(5., 11., 5.);
    p.hr = v(5., -11., 5.);
    p.tail_base = v(-13., 0., -10.);
    p.tail_up = -0.1;
    p.tail_curl = 0.07 + max(0., sin(time * 1.3)) * 0.09;
    p.tail_side = 0.85 + sin(time * 0.9) * 0.12;
    p.tail_side_curl = 0.25 + sin(time * 0.9 - 0.8) * 0.07;
    p.tail_wave = 0.;
}
fn loaf(p: &mut Pose, time: f32) {
    let b = sin(time * 1.6);
    p.hip = v(-12., 0., 15. + b * 0.5);
    p.chest = v(6., 0., 14.);
    p.head = v(17., 3., 20. + b * 0.5);
    p.hip_r = 16. + b * 0.5;
    p.chest_r = 14.;
    p.fl = v(14., 7., 5.);
    p.fr = v(14., -7., 5.);
    p.hl = v(-6., 11., 5.);
    p.hr = v(-6., -11., 5.);
    p.head_pitch = 0.1;
    p.head_roll = 0.13;
    p.tail_base = v(-13., 0., -9.);
    p.tail_up = 0.;
    p.tail_curl = 0.;
    p.tail_side = 1.;
    p.tail_side_curl = 0.42;
    p.tail_wave = 0.;
}
fn bow(p: &mut Pose) {
    p.hip = v(-14., 0., 37.);
    p.chest = v(15., 0., 19.);
    p.head = v(24., 0., 34.);
    p.head_pitch = 0.2;
    p.fl = v(35., 6., 5.);
    p.fr = v(35., -6., 5.);
    p.tail_up = 1.2;
    p.tail_curl = 0.1;
}

fn bat(t: f32) -> (f32, f32, bool) {
    let c = t / 0.75;
    let n = c as i32;
    (if n % 2 == 0 { 1. } else { -1. }, frac(c), n % 5 == 4)
}
#[repr(C)]
#[derive(Default)]
pub struct Spot {
    pub p: V3,
    pub turn: f32,
    pub back: i32,
}
pub fn spot(toy: i32, t: f32) -> Spot {
    let mut s = Spot::default();

    match toy {
        3 => {
            let u = t % 5.6;
            let g = 2. * PI * smooth(u / 2.8);
            s.p = v(48. + 7. * sin(2. * g), 22. * sin(g), 5.);
            s.back = (u < 2.8 && cos(g) < 0.) as i32;
            if u > 3.1 && u < 4.6 {
                s.p.y = sin(t * 42.) * 0.7;
                s.turn = sin(t * 31.) * 0.05;
            }
        }
        4 => {
            s.p = v(
                37. + 3. * sin(t * 2.3),
                15. * sin(t * 1.9),
                47. + 9. * sin(t * 3.1),
            );
            s.turn = 0.45 * sin(t * 1.9 + 1.2) + 0.12 * sin(t * 9.);
        }
        5 => {
            let u = t % 6.4;
            let floor = v(42., 0., 6.);
            let held = v(-1., 0., 53.);
            if u < 2.1 {
                let q = frac(u / 0.7);
                let hop = 4. * q * (1. - q);
                s.p = floor + v(0., 0., 13. * hop);
                s.turn = sin(q * 2. * PI) * 0.5;
            } else if u < 5.4 {
                let k = smooth((u - 2.1) / 0.4);
                s.p = mix(floor, held, k)
                    + v(
                        0.,
                        sin(t * 15.) * 0.8 * k,
                        sin(t * 15.) * 1.2 * k + 10. * sin(k * PI),
                    );
                s.turn = k * (0.25 + sin(t * 15.) * 0.09);
            } else {
                let k = smooth((u - 5.4) / 0.5);
                s.p = mix(held, floor, k) + v(0., 0., 10. * sin(k * PI));
                s.turn = (1. - k) * 0.25;
            }
        }
        _ => {
            let (a, q, high) = bat(t);
            let e = 1. - (1. - q) * (1. - q);
            s.p = v(
                42.,
                a * 12. * (1. - 2. * e),
                8.5 + (if high { 34. } else { 4. }) * 4. * q * (1. - q),
            );
            s.turn = -s.p.y / 8.5;
        }
    }
    s
}

/// The pose that goes with the toy.
fn toy_pose(p: &mut Pose, toy: i32, t: f32) {
    let y = spot(toy, t).p.y;
    let z = spot(toy, t).p.z;
    p.tail_base = v(-13., 0., -4.);
    p.tail_up = 0.35;
    p.tail_curl = 0.1;
    p.tail_side = sin(t * 5.) * 0.6;
    p.tail_side_curl = sin(t * 5. - 0.9) * 0.12;
    match toy {
        3 => {
            let u = t % 5.6;
            p.tail_base = v(-11., 0., 5.);
            p.tail_up = 1.;
            if u < 2.8
            // low in front, back end wiggling
            {
                let w = if u > 1.7 { 1. } else { 0.3 };
                p.hip = v(-15., sin(t * 17.) * 2.6 * w, 33.);
                p.chest = v(9., 0., 20.);
                p.head = v(20., y * 0.22, 35.);
                p.head_pitch = -0.12;
                p.head_yaw = y * 0.034;
                p.fl = v(25., 6., 5.);
                p.fr = v(25., -6., 5.);
                p.tail_side = sin(t * 9.) * 0.5;
            } else if u < 3.1
            // jump
            {
                p.lift = 15. * sin((u - 2.8) / 0.3 * PI);
                p.squash = 0.07;
                p.hip = v(-10., 0., 35.);
                p.chest = v(15., 0., 33.);
                p.head = v(28., 0., 49.);
                p.head_pitch = -0.25;
                p.fl = v(36., 6., 20.);
                p.fr = v(36., -6., 20.);
            } else if u < 4.6
            // got it
            {
                let b = sin(t * 12.) * 1.3;
                p.hip = v(-13., 0., 36.);
                p.chest = v(15., 0., 21.);
                p.head = v(25., 0., 38. + b);
                p.head_pitch = -0.3 + b * 0.04;
                p.head_roll = sin(t * 6.) * 0.12;
                p.fl = v(42., 6., 7.);
                p.fr = v(42., -6., 7.);
                p.squash = if u < 3.25 { -0.1 } else { 0. };
                p.tail_side = sin(t * 11.) * 0.5;
            } else {
                p.hip = v(-14., 0., 28.);
                p.chest = v(6., 0., 29.);
                p.head = v(17., 0., 51.);
                p.head_roll = 0.2;
                p.head_pitch = -0.1;
                p.fl = v(24., 7., 5.);
                p.fr = v(20., -7., 5.);
            }
        }
        4 => {
            let c = t / 0.7;
            let q = frac(c);
            let jump = (c as i32) % 4 == 3;
            let left = y > 0.;
            p.hip = v(-9., 0., 18.);
            p.chest = v(3., 0., 38.);
            p.head = v(9., y * 0.18, 63.);
            p.hip_r = 18.;
            p.chest_r = 14.;
            p.fl = v(13., 6., 5.);
            p.fr = v(13., -6., 5.);
            p.hl = v(3., 11., 5.);
            p.hr = v(3., -11., 5.);
            p.head_yaw = y * 0.03;
            p.head_pitch = 0.1 + (z - 47.) * 0.02;
            p.head_roll = y * 0.01;
            if jump && q < 0.6 {
                let k = sin(q / 0.6 * PI);
                p.lift = 9. * k;
                p.hip.z += 8. * k;
                p.squash = 0.06 * k;
                p.fl = v(31., y + 5., z - 8.);
                p.fr = v(31., y - 5., z - 8.);
            } else {
                let to = if q < 0.45 {
                    v(30., y, z - 6. + 6. * cos(q / 0.45 * PI))
                } else {
                    v(23., if left { 8. } else { -8. }, 27.)
                };
                if left {
                    p.fl = to;
                } else {
                    p.fr = to;
                }
            }
        }
        5 => {
            let u = t % 6.4;
            if u < 2.1 {
                let q = frac(u / 0.7);
                let left = ((u / 0.7) as i32) % 2 == 0;
                crouch(p);
                p.head.z += (z - 6.) * 0.35;
                p.head_pitch = -0.3 + (z - 6.) * 0.025;
                let paw = if q < 0.25 {
                    v(38., if left { 3. } else { -3. }, 9.)
                } else {
                    v(
                        28.,
                        if left { 7. } else { -7. },
                        5. + 14. * smooth((q - 0.6) / 0.3),
                    )
                };
                if left {
                    p.fl = paw;
                } else {
                    p.fr = paw;
                }
            } else if u < 5.4
            // on its back, hugging and kicking
            {
                let k = sin(t * 15.) * 6.;
                p.roll_x = PI * 0.92;
                p.lift = 2.;
                p.hip = v(-16., 0., 33.);
                p.chest = v(12., 0., 34.);
                p.head = v(31., 0., 33.);
                p.head_pitch = -0.6;
                p.head_yaw = 0.3;
                p.fl = v(13., 9., -4.);
                p.fr = v(13., -9., -4.);
                p.hl = v(-15. + k, 7., -2.);
                p.hr = v(-15. - k, -7., -2.);
                p.tail_up = 0.;
                p.tail_curl = 0.03;
                p.tail_base = v(-13., 0., 0.);
            } else {
                crouch(p);
            }
        }
        _ => {
            let (a, q, high) = bat(t);
            crouch(p);
            p.head.y = y * 0.3;
            p.head_yaw = y * 0.035;
            p.head_roll = -y * 0.008;
            if high {
                p.head.z += (z - 8.) * 0.3;
                p.head_pitch += (z - 8.) * 0.022;
            }
            let hit = v(36., a * (12. - 10. * min(1., q / 0.25)), 11.);
            let wait = v(30., -a * 13., 7. + 11. * smooth((q - 0.45) / 0.3));
            if q < 0.35 {
                if a > 0. {
                    p.fl = hit;
                } else {
                    p.fr = hit;
                }
            }
            if q > 0.45 {
                if a > 0. {
                    p.fr = wait;
                } else {
                    p.fl = wait;
                }
            }
        }
    }
}
fn crouch(p: &mut Pose) {
    p.hip = v(-11., 0., 18.);
    p.chest = v(6., 0., 30.);
    p.head = v(17., 0., 50.);
    p.hip_r = 18.;
    p.chest_r = 14.;
    p.head_pitch = -0.22;
    p.fl = v(19., 7., 5.);
    p.fr = v(19., -7., 5.);
    p.hl = v(-1., 11., 5.);
    p.hr = v(-1., -11., 5.);
}
