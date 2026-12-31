//! Pointer coordinates are logical desktop points, with Y pointing up.
use std::f64::consts::{PI, TAU};
use std::ops::{Add, Mul, Sub};
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
impl Point {
    fn len(self) -> f64 {
        self.x.hypot(self.y)
    }
    fn dot(self, p: Self) -> f64 {
        self.x * p.x + self.y * p.y
    }
    fn bearing(self, slope: f64) -> f64 {
        (self.y / slope).atan2(self.x)
    }
    fn along(angle: f64) -> Self {
        p(angle.cos(), angle.sin())
    }
    fn ground(self) -> Self {
        p(self.x, self.y * 0.42)
    }
}
fn p(x: f64, y: f64) -> Point {
    Point { x, y }
}
impl Add for Point {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        p(self.x + b.x, self.y + b.y)
    }
}
impl Sub for Point {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        p(self.x - b.x, self.y - b.y)
    }
}
impl Mul<f64> for Point {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        p(self.x * b, self.y * b)
    }
}
fn smooth(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn ease(t: f64) -> f64 {
    1. - (-t).exp()
}
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}
#[repr(i32)]
#[derive(Default, PartialEq, Clone, Copy, Debug)]
pub enum Action {
    #[default]
    Idle,
    Walk,
    Run,
    Sit,
    Loading,
    Sleep,
    Wake,
    LeftPaw,
    RightPaw,
    BothPaws,
    Drag,
    Fall,
    Purr,
    Stretch,
    Meow,
    Roll,
    Play,
    Lift,
    ShakeHead,
}
use Action::*;
impl Action {
    pub fn duration(self) -> Option<f32> {
        Some(match self {
            LeftPaw | RightPaw => 0.42,
            BothPaws => 0.5,
            Fall => 2.6,
            Purr => 2.,
            Stretch => 1.3,
            Wake => 0.9,
            Meow => 1.1,
            _ => return None,
        })
    }
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Input {
    pub cursor: Point,
    pub ball: Point,
    pub min: Point,
    pub max: Point,
    pub dt: f64,
    pub size: f64,
    pub scroll: f64,
    pub elapsed: f64,
    pub volume: f64,
    pub buttons: i32,
    pub clicks: i32,
    pub toy: i32,
    pub has_ball: i32,
    pub typed: i32,
    pub busy: i32,
    pub small: i32,
    pub sleep: i32,
    pub roam: i32,
    pub cat: i32,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Frame {
    pub pos: Point,
    pub kick: Point,
    pub calm: f64,
    pub idle: f64,
    pub shrink: f64,
    pub gap: f64,
    pub heading: f64,
    pub turn: f64,
    pub push: f64,
    pub skid: f64,
    pub gait: f64,
    pub gaze: f64,
    pub dizzy: f64,
    pub roll: f64,
    pub action: Action,
    pub restart: i32,
    pub cue: i32,
    pub held: i32,
    pub batting: i32,
    pub grooming: i32,
    pub typing: i32,
    pub kicked: i32,
}
impl Frame {
    fn play(&mut self, a: Action) {
        self.action = a
    }
    fn restart(&mut self, a: Action) {
        self.action = a;
        self.restart = 1
    }
    fn hit(&mut self, a: Action) {
        self.restart(a);
        self.cue = a as i32
    }
}
#[derive(Default, PartialEq, Clone, Copy)]
enum Activity {
    #[default]
    None,
    Watch,
    Yarn,
    Stroll,
    Rest,
    Toy,
    Stretch,
    Nap,
    Waking,
}
/// Scroll events supply angular momentum; the threshold counts full
/// revolutions in either direction, not wheel detents.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    pub speed: f64,
    pub turns: u32,
    pub seconds: f64,
    pub per_turn: f64,
    pub maximum: f64,
    pub recovery: f64,
    pub fixed: bool,
}
impl Default for Wheel {
    fn default() -> Self {
        Self {
            speed: 1.,
            turns: 4,
            seconds: 1.5,
            per_turn: 0.45,
            maximum: 6.,
            recovery: 1.5,
            fixed: false,
        }
    }
}
impl Wheel {
    pub fn normalized(self) -> Self {
        let finite = |v: f64, fallback| if v.is_finite() { v } else { fallback };
        let seconds = finite(self.seconds, 1.5).clamp(0.5, 10.);
        Self {
            speed: if self.speed.is_finite() {
                self.speed.clamp(0.25, 2.)
            } else {
                1.
            },
            turns: self.turns.clamp(1, 20),
            seconds,
            per_turn: finite(self.per_turn, 0.45).clamp(0.05, 3.),
            maximum: finite(self.maximum, 6.).clamp(seconds, 30.),
            recovery: finite(self.recovery, 1.5).clamp(0., 10.),
            fixed: self.fixed,
        }
    }
    pub fn duration(self, turns: u32) -> f64 {
        if turns < self.turns {
            return 0.;
        }
        if self.fixed {
            return self.seconds;
        }
        let time = self.seconds + f64::from(turns - self.turns) * self.per_turn;
        if time + 1e-9 >= self.maximum {
            self.maximum
        } else {
            time
        }
    }
}
/// Global motion preferences. Kept outside the C input frame so older
/// desktop hosts keep both their ABI and their original behavior.
pub mod routine;
use routine::{Habit, Routine, HABITS};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    pub follow: bool,
    pub routine: Option<Routine>,
    pub wheel: Wheel,
    pub chase: f64,
    pub chase_distance: f64,
    pub stop_distance: f64,
    pub brake: f64,
    pub idle_seconds: Option<f64>,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            follow: true,
            wheel: Wheel::default(),
            routine: None,
            chase: 1.,
            chase_distance: 72.,
            stop_distance: 72.,
            brake: 1.,
            idle_seconds: None,
        }
    }
}
impl Motion {
    pub fn normalized(self) -> Self {
        let chase_distance = if self.chase_distance.is_finite() {
            self.chase_distance.clamp(24., 360.)
        } else {
            Self::default().chase_distance
        };
        Self {
            follow: self.follow,
            wheel: self.wheel.normalized(),
            routine: self.routine.map(|rules| {
                HABITS.map(|h| {
                    let mut r = rules[h as usize];
                    r.weight = r.weight.min(100);
                    r.seconds = if r.seconds.is_finite() {
                        r.seconds.clamp(1., h.max_seconds())
                    } else {
                        h.default_rule().seconds
                    };
                    r
                })
            }),
            chase: if self.chase.is_finite() {
                self.chase.clamp(0.5, 2.)
            } else {
                1.
            },
            chase_distance,
            stop_distance: if self.stop_distance.is_finite() {
                self.stop_distance.clamp(0., chase_distance)
            } else {
                Self::default().stop_distance.min(chase_distance)
            },
            brake: if self.brake.is_finite() {
                self.brake.clamp(0., 2.)
            } else {
                1.
            },
            idle_seconds: self
                .idle_seconds
                .filter(|x| x.is_finite())
                .map(|x| x.clamp(1., 120.)),
        }
    }
}

// The pointer and the painted fingertips meet on the back of the neck.
pub const SCRUFF_X: f64 = -12.;
pub const SCRUFF_Z: f64 = 71.;
pub const LIFT_HEADING: f64 = -0.36;
pub fn scruff(heading: f64) -> Point {
    let (sn, cs) = heading.sin_cos();
    p(SCRUFF_X * cs, 0.42 * SCRUFF_X * sn + 0.9075 * SCRUFF_Z)
}

// Exact damped spring step for a constant cursor velocity over this frame.
fn swing_step(x: f64, speed: f64, target: f64, dt: f64) -> (f64, f64) {
    let decay = (-6. * dt).exp();
    let (sn, cs) = (14. * dt).sin_cos();
    let d = x - target;
    (
        target + decay * (d * cs + (speed + 6. * d) * sn / 14.),
        decay * (speed * cs - (6. * speed + 232. * d) * sn / 14.),
    )
}

enum Carry {
    Pressed(Point, f64),
    Held {
        since: f64,
        offset: Point,
        facing: f64,
        swing_speed: f64,
    },
    Released(f64),
}
#[derive(Default)]
pub struct Behavior {
    carry: Option<Carry>,
    roaming: bool,
    motion: Motion,
    frame: Frame,
    seed: u64,
    clock: f64,
    activity: Activity,
    habit: Option<Habit>,
    deadline: f64,
    last_nap: f64,
    next_toy: f64,
    next_yarn: f64,
    stretch_at: f64,
    walk_start: f64,
    walk_pace: f64,
    last_walk: f64,
    last_sit: f64,
    destination: Point,
    sitting: bool,
    groom: i32,
    last_groom: i32,
    groom_after: f64,
    last_ball: Option<Point>,
    taps: u32,
    last: Option<Point>,
    down: Option<Point>,
    velocity: Point,
    pursuing: bool,
    skid_velocity: Point,
    skid_start: f64,
    skid_duration: f64,
    turn_origin: Point,
    turn_since: f64,
    speed: f64,
    wanted: f64,
    dragging: bool,
    returning: bool,
    recovered: f64,
    play_from: f64,
    play_for: f64,
    next_stretch: f64,
    scroll_idle: f64,
    momentum: f64,
    radians: f64,
    run_x: f64,
    run_start: f64,
    cooldown: f64,
    reversals: Vec<(f64, f64)>,
}
fn in_paw_range(f: &Frame, cursor: Point, k: f64) -> bool {
    let to = cursor - f.pos;
    let center = to - p(0., 24. * k);
    let gap = center.len();
    gap <= 76. * k && (to.len() <= 18. * k || center.dot(Point::along(f.heading)) >= 0.45 * gap)
}
impl Behavior {
    pub fn new(seed: u64) -> Self {
        Self {
            seed: seed.max(1),
            frame: Frame {
                pos: p(400., 400.),
                heading: -2.3,
                shrink: 1.,
                gait: 1.3,
                roll: 5.,
                ..Default::default()
            },
            skid_start: -1.,
            turn_since: -1.,
            wanted: -2.3,
            recovered: -10.,
            play_from: 12.,
            play_for: 15.,
            next_stretch: 14.,
            scroll_idle: 9.,
            ..Default::default()
        }
    }
    pub fn set_motion(&mut self, motion: Motion) {
        let motion = motion.normalized();
        if self.motion.chase_distance != motion.chase_distance
            || self.motion.follow != motion.follow
        {
            self.pursuing = false;
        }
        if self.motion.follow != motion.follow {
            self.carry = None;
            self.returning = motion.follow;
            if !motion.follow {
                self.scroll_idle = 1.;
                self.momentum = 0.;
                self.radians = 0.;
                self.frame.roll = 0.;
                if self.frame.action == Roll {
                    self.frame.play(Idle);
                }
            }
            self.frame.idle = 0.;
            self.frame.calm = 0.;
            self.frame.held = 0;
            self.frame.typing = 0;
            self.velocity = Point::default();
            self.speed = 0.;
            self.down = None;
            self.dragging = false;
            self.skid_duration = 0.;
            self.turn_since = -1.;
            self.run_x = 0.;
            self.reversals.clear();
            self.wanted = self.frame.heading;
        }
        if self.motion.routine != motion.routine {
            self.activity = Activity::None;
            self.habit = None;
            self.frame.batting = 0;
            self.taps = 0;
        }
        self.motion = motion;
        if self.motion.brake == 0. {
            self.skid_duration = 0.;
            self.turn_since = -1.;
        }
    }
    /// Called only for a primary press delivered to the cat itself.
    pub fn press_cat(&mut self, cursor: Point) {
        if !self.motion.follow && self.frame.dizzy == 0. {
            self.carry = Some(Carry::Pressed(cursor, self.clock));
        }
    }
    pub fn cancel_carry(&mut self) {
        self.carry = None;
    }
    pub fn roaming(&self) -> bool {
        self.roaming
    }
    pub fn carrying(&self) -> bool {
        matches!(self.carry, Some(Carry::Held { .. }))
    }

    fn carry_step(&mut self, m: &Input, f: &mut Frame, delta: Point) -> bool {
        let Some(state) = self.carry.take() else {
            return false;
        };
        let now = self.clock;
        let k = m.size * f.shrink;
        let down = m.buttons & 1 != 0;
        let state = match state {
            Carry::Pressed(at, start) => {
                if !down || f.dizzy > 0. {
                    return false;
                }
                if (m.cursor - at).len() < 3. && now - start < 0.15 {
                    self.carry = Some(Carry::Pressed(at, start));
                    return false;
                }
                self.activity = Activity::None;
                self.habit = None;
                self.taps = 0;
                self.last_ball = None;
                self.dragging = false;
                self.down = None;
                self.momentum = 0.;
                self.radians = 0.;
                self.scroll_idle = 1.;
                f.batting = 0;
                f.held = 0;
                f.push = 0.;
                f.turn = 0.;
                f.restart(Lift);
                let facing = if f.heading.cos() < 0. {
                    -PI - LIFT_HEADING
                } else {
                    LIFT_HEADING
                };
                Carry::Held {
                    since: now,
                    offset: f.pos - at,
                    swing_speed: 0.,
                    facing,
                }
            }
            other => other,
        };
        f.idle = 0.;
        f.calm = 0.;
        f.typing = 0;
        match state {
            Carry::Held {
                since,
                offset,
                facing,
                swing_speed,
            } => {
                // Ease the nape under the pointer, keeping the drag itself 1:1.
                let u = smooth((now - since) / 0.16);
                f.heading = wrap(f.heading + wrap(facing - f.heading) * ease(22. * m.dt));
                f.pos = m.cursor + offset * (1. - u) - scruff(f.heading) * (k * u);
                if down {
                    let velocity = delta * (1. / m.dt.max(0.001));
                    let target = -(velocity.x / 1350.).tanh() * facing.cos().signum();
                    let (swing, swing_speed) = swing_step(f.push, swing_speed, target, m.dt);
                    f.push = swing;
                    f.turn += ((velocity.y / 1100.).tanh() - f.turn) * ease(13. * m.dt);
                    self.carry = Some(Carry::Held {
                        since,
                        swing_speed,
                        offset,
                        facing,
                    });
                } else {
                    // Leave enough room for the resting pose on the drop display.
                    let clamp =
                        |v: f64, lo: f64, hi: f64| if lo < hi { v.clamp(lo, hi) } else { v };
                    f.pos.x = clamp(f.pos.x, m.min.x + 50. * k, m.max.x - 50. * k);
                    f.pos.y = clamp(f.pos.y, m.min.y + 18. * k, m.max.y - 95. * k);
                    f.push = 0.;
                    f.turn = 0.;
                    self.wanted = f.heading;
                    f.restart(ShakeHead);
                    self.carry = Some(Carry::Released(now));
                }
            }
            Carry::Released(start) => {
                if m.clicks != 0 || m.scroll != 0. || now - start >= 3. {
                    return false;
                }
                if now - start >= 0.95 {
                    f.play(Idle);
                }
                self.carry = Some(Carry::Released(start));
            }
            Carry::Pressed(..) => unreachable!(),
        }
        f.gap = (m.cursor - f.pos).len();
        true
    }
    pub fn position(&self) -> Point {
        self.frame.pos
    }
    pub fn jump(&mut self, pos: Point) {
        self.pursuing = false;
        self.frame.pos = pos;
        self.last = Some(pos);
        self.velocity = Point::default();
        self.skid_duration = 0.;
        self.turn_since = -1.;
    }
    fn random(&mut self, lo: f64, hi: f64) -> f64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        lo + (hi - lo) * ((x >> 11) as f64 / 9007199254740992.)
    }
    pub fn step(&mut self, m: &Input) -> Frame {
        if !(m.dt > 0. && m.dt.is_finite() && m.size > 0. && m.size.is_finite()) {
            return self.frame;
        }
        self.roaming = false;
        let mut f = self.frame;
        f.cue = -1;
        f.restart = 0;
        f.skid = 0.;
        f.kicked = 0;
        f.gaze = f64::NAN;
        f.grooming = 0;
        // Ignore scrolling before it can reset idle time, interrupt a drop,
        // or feed the roll and dizziness timers.
        if !self.motion.follow && m.scroll != 0. {
            self.advance(&Input { scroll: 0., ..*m }, &mut f);
        } else {
            self.advance(m, &mut f);
        }
        self.frame = f;
        f
    }
    fn advance(&mut self, m: &Input, f: &mut Frame) {
        let dt = m.dt;
        self.clock += dt;
        self.cooldown -= dt;
        let prev = std::mem::take(&mut self.velocity);
        let from = self.last.replace(m.cursor).unwrap_or(m.cursor);
        if self.carry_step(m, f, m.cursor - from) {
            return;
        }
        let follow = self.motion.follow;
        let change = if follow {
            m.cursor - from
        } else {
            Point::default()
        };
        let moved = change.len();
        let old = f.idle;
        if moved > 0.5 || (follow && m.clicks != 0) || m.scroll != 0. {
            f.idle = 0.
        } else {
            f.idle += dt
        }
        if f.idle < old {
            self.next_stretch = self.random(12., 17.)
        }
        if f.idle == 0. || (follow && m.typed != 0) {
            if f.calm > 0. {
                self.play_from = self.random(11., 14.);
                self.play_for = self.random(14., 20.)
            }
            f.calm = 0.;
        } else {
            f.calm += dt
        }
        f.shrink += ((if m.small != 0 { 0.62 } else { 1. }) - f.shrink) * ease(12. * dt);
        let k = m.size * f.shrink;
        self.scroll_idle = if m.scroll != 0. {
            0.
        } else {
            self.scroll_idle + dt
        };
        let wheel = self.motion.wheel;
        // In adaptive mode let the current gesture finish, stopping at
        // the duration cap. A fixed timer can start at the threshold.

        let turns = (self.radians / TAU).floor() as u32;
        if f.action == Roll
            && (self.scroll_idle >= 0.32
                || wheel.fixed && turns >= wheel.turns
                || wheel.duration(turns) >= wheel.maximum)
        {
            if turns >= wheel.turns {
                f.dizzy = wheel.duration(turns);
                f.restart(Sit);
                f.cue = Fall as i32;
                self.momentum = 0.;
                self.radians = 0.;
                self.speed = 0.;
                self.run_x = 0.;
                self.reversals.clear();
                self.down = None;
                self.dragging = false;
                f.typing = 0;
                f.held = 0;
                f.push = 0.;
                f.turn = 0.;
            }
        }
        if f.dizzy > 0. {
            f.gap = (m.cursor - f.pos).len();
            f.idle = 0.;
            f.calm = 0.;
            if f.restart != 0 || m.elapsed < f.dizzy + wheel.recovery {
                self.wanted = if f.heading.cos() < 0. { -2.1 } else { -1.04 };
                f.heading =
                    wrap(f.heading + wrap(self.wanted - f.heading).clamp(-5. * dt, 5. * dt));
                return;
            }
            f.dizzy = 0.;
            f.play(Idle);
            self.returning = follow;
            self.recovered = self.clock;
        }
        if m.roam == 0 || moved > 0. || f.idle == 0. || m.buttons != 0 {
            f.typing = 0
        } else if m.typed != 0 {
            f.typing = 1
        }
        let free = !self.returning
            && moved == 0.
            && m.buttons == 0
            && m.busy == 0
            && m.small == 0
            && m.volume < 0.
            && (self.activity != Activity::None
                || f.action.duration().is_none_or(|d| m.elapsed as f32 >= d));
        let ball = m.has_ball != 0;
        if self.last_ball.is_some() && !ball && f.typing == 0 {
            f.calm = 0.
        }
        let idle = if f.typing != 0 { f.idle } else { f.calm };
        let ready = if let Some(delay) = self.motion.idle_seconds {
            idle >= delay
        } else if ball {
            idle > 2.
        } else {
            f.typing != 0 && f.idle > 0.6 || f.calm > 6.
        };
        // Nearby petting and sound reactions can still interrupt roaming.
        let independent = !follow
            && m.volume < 0.
            && !(m.clicks != 0 && in_paw_range(f, m.cursor, k))
            && !(f.held != 0 && m.buttons != 0)
            && (self.activity != Activity::None
                || f.action.duration().is_none_or(|d| m.elapsed as f32 >= d));
        if independent || (follow && free && ready) {
            if !follow {
                self.down = None;
                self.dragging = false;
                self.momentum = 0.;
                self.radians = 0.;
            }
            self.roaming = true;
            self.pursuing = false;
            self.relax(f, m, k);
            return;
        }
        if self.activity != Activity::None {
            self.activity = Activity::None;
            self.habit = None;
            self.returning = follow;
            self.last_ball = None;
            if f.batting != 0 {
                f.batting = 0;
                f.play(Idle)
            }
            self.taps = 0;
        }
        let shake = self.shake(change.x, dt, m.buttons & 1 != 0);
        self.follow(f, m, k, prev, change, shake);
    }
    fn shake(&mut self, dx: f64, dt: f64, left: bool) -> Option<Action> {
        if dx != 0. {
            if dx * self.run_x < 0. {
                let time = self.clock - self.run_start;
                if self.run_x.abs() > 14. && time < 0.6 {
                    self.reversals
                        .push((self.clock, self.run_x.abs() / time.max(0.01)))
                }
                self.run_x = 0.;
            }
            if self.run_x == 0. {
                self.run_start = self.clock - dt
            }
            self.run_x += dx;
        }
        self.reversals.retain(|r| self.clock - r.0 <= 1.3);
        if self.reversals.len() >= 5 && self.cooldown <= 0. && !left {
            let hard = self.reversals.iter().map(|r| r.1).sum::<f64>()
                > 1100. * self.reversals.len() as f64;
            self.reversals.clear();
            self.cooldown = 3.;
            Some(if hard { Fall } else { Purr })
        } else {
            None
        }
    }

    fn follow(
        &mut self,
        f: &mut Frame,
        m: &Input,
        k: f64,
        prev: Point,
        delta: Point,
        shake: Option<Action>,
    ) {
        let dt = m.dt;
        let moved = delta.len();
        let to = m.cursor - f.pos;
        f.gap = to.len();
        let center = to - p(0., 24. * k);
        let gap = center.len();
        let reaching = if m.clicks != 0 {
            in_paw_range(f, m.cursor, k)
        } else {
            gap <= 76. * k && m.buttons != 0 && f.held != 0
        };
        if !self.motion.follow {
            self.wanted = f.heading;
        } else if self.returning && f.gap > 35. * k && f.gap <= 125. * k {
            self.wanted = to.bearing(0.42)
        } else if gap > 30. * k && !reaching {
            self.wanted = center.bearing(0.62)
        } else {
            self.wanted = f.heading
        }
        let busy = f.action.duration().is_some_and(|d| (m.elapsed as f32) < d);
        let locked = matches!(f.action, Fall | Purr) && busy;
        let chasing = self.motion.follow
            && !locked
            && !self.returning
            && !reaching
            && f.action != Roll
            && m.scroll == 0.
            && shake.is_none();
        let prior = prev.len();
        if !chasing {
            self.skid_duration = 0.
        }
        // A small correction can't start a slide. Measure net travel in a short window.
        if !chasing
            || self.motion.brake == 0.
            || prior <= 300.
            || self.clock - self.skid_start <= self.skid_duration + 0.16
            || (moved > 0. && delta.dot(prev) >= 0.4 * moved * prior)
        {
            self.turn_since = -1.
        } else if moved > 0. {
            if self.turn_since < 0. || self.clock - self.turn_since > 0.055 {
                self.turn_origin = m.cursor - delta;
                self.turn_since = self.clock - dt;
                self.skid_velocity = prev
            }
            if (m.cursor - self.turn_origin).len() >= 20. {
                self.skid_start = self.turn_since;
                // Carry more momentum through a sprint reversal without
                // widening the turn detection window for small corrections.
                self.skid_duration =
                    (0.28 + self.skid_velocity.len().min(1300.) * 0.00021) * self.motion.brake;
                self.turn_since = -1.
            }
        }
        let phase = if self.skid_duration > 0. {
            (self.clock - self.skid_start - 0.5 * dt) / self.skid_duration
        } else {
            1.
        };
        f.skid = smooth((1. - phase) / 0.48);
        let start = self.motion.chase_distance * k;
        let stop = self.motion.stop_distance * k;
        // Once running, keep closing the gap until within one scaled pixel
        // of the stop radius. At rest only the start radius matters.
        self.pursuing =
            self.motion.follow && !reaching && (gap > start || (self.pursuing && gap > stop + k));
        if moved == 0. && (!self.pursuing || gap <= stop + 2. * k) {
            self.wanted = f.heading
        }
        if !locked {
            let mut turn = wrap(self.wanted - f.heading);
            if turn.abs() > 2.2 && self.wanted.sin() < 0.4 && (f.heading + turn / 2.).sin() > 0.1 {
                turn -= turn.signum() * TAU
            }
            let limit = dt * 15. * smooth((phase - 0.31) / 0.28);
            let change = (turn * ease(18. * dt)).clamp(-limit, limit);
            f.heading = wrap(f.heading + change);
            f.turn += (change / dt - f.turn) * ease(20. * dt);
        } else {
            f.turn = 0.
        }
        let error = if !self.motion.follow || (!self.pursuing && !reaching) {
            Point::default()
        } else if reaching {
            to - Point::along(f.heading).ground() * (33. * k) + p(0., 1.)
        } else {
            // Only close excess distance. Turning to watch a passing pointer
            // must never push the cat backwards or sideways.
            center * (1. - stop / gap.max(0.001)).max(0.)
        };
        let err = error.len();
        let pull_in = if locked {
            (1. - 90. / err.max(1.)).max(0.)
        } else {
            1.
        };
        if self.returning && err < 12. * k {
            self.returning = false
        }
        // Do not speed up a paw strike, drag, or a locked animation.
        let chase = if chasing || self.returning {
            self.motion.chase
        } else {
            1.
        };
        let mut rate = ease(if reaching && m.buttons & 1 != 0 {
            22. * dt
        } else {
            11. * dt * chase
        }) * pull_in;
        if !locked {
            let boost = 1500. * smooth((gap - 200.) / 1100.);
            let cruise = if self.returning { 680. } else { 1100. };
            let mut pace =
                ((cruise + boost) * chase).min((cruise * chase).max(prior + 5800. * dt * chase));
            if self.returning {
                pace = 100. + (pace - 100.) * smooth((self.clock - self.recovered) / 0.7)
            }
            rate = rate.min(pace * dt / err.max(1.));
        }
        let mut v = error * (rate / dt);
        if phase < 1. {
            // Ease into braking so the incoming velocity carries the cat
            // farther before the new target pulls it back.
            let blend = smooth(phase - 0.53 * phase * (1. - phase));
            v = self.skid_velocity + (v - self.skid_velocity) * blend;
            // Stop only the outward component at the work-area edge. A cat
            // arriving from another monitor must still be free to cross.
            for (speed, pos, low, high) in [
                (&mut v.x, f.pos.x, m.min.x, m.max.x),
                (&mut v.y, f.pos.y, m.min.y, m.max.y),
            ] {
                if low < high && (low..=high).contains(&pos) {
                    *speed = speed.clamp((low - pos) / dt, (high - pos) / dt);
                }
            }
        }
        if chasing || self.returning {
            self.velocity = v
        }
        f.pos = f.pos + v * dt;
        let speed = v.len();
        let unit = speed / k;
        let push = (unit - self.speed) * ease(9. * dt);
        self.speed += push;
        f.push = (push / dt / 2200.).clamp(-1., 1.);
        f.held = (reaching && m.buttons != 0) as i32;
        if reaching && m.clicks & 1 != 0 {
            self.down = Some(m.cursor)
        }
        if !reaching || m.buttons & 1 == 0 {
            self.down = None;
            self.dragging = false
        } else if self.down.is_some_and(|d| (m.cursor - d).len() > 6.) {
            self.dragging = true
        }
        let moving = unit > 26. || err > 9. * k;
        if let Some(a) = shake {
            if a == Fall {
                f.heading = if f.heading.cos() <= 0. { -2.75 } else { -0.4 };
                self.wanted = f.heading
            }
            f.hit(a)
        } else if reaching && m.clicks != 0 {
            f.hit(if m.clicks & 1 != 0 {
                LeftPaw
            } else if m.clicks & 2 != 0 {
                RightPaw
            } else {
                BothPaws
            })
        } else if self.dragging {
            f.play(Drag)
        } else if m.volume >= 0. {
            f.hit(Meow)
        } else if busy && !(moving && matches!(f.action, Stretch | Wake) && f.gap > 70. * k) {
        } else if self.scroll_idle < 0.32 && (m.scroll != 0. || f.action == Roll) {
            if f.action != Roll {
                f.cue = Roll as i32
            }
            f.play(Roll)
        } else if moving {
            if f.action == Sleep && m.elapsed > 3. && (self.returning || f.gap < 90. * k) {
                f.play(Wake)
            } else {
                f.play(if unit > if f.action == Run { 190. } else { 260. } {
                    Run
                } else {
                    Walk
                })
            }
        } else if m.busy != 0 {
            f.play(Loading)
        } else if f.action == Sleep && f.idle < 0.1 {
            f.play(Wake)
        } else if self.motion.idle_seconds.is_some() || self.motion.routine.is_some() {
            // A long custom wait must not be bypassed by legacy toy timers.
            f.play(if self.motion.routine.is_none() && f.idle > 6. {
                Sit
            } else {
                Idle
            })
        } else if m.has_ball == 0 && m.toy != 0 && f.calm > self.play_from {
            if f.calm < self.play_from + self.play_for {
                f.play(Play)
            } else {
                self.play_from = f.calm + self.random(8., 14.);
                self.play_for = self.random(14., 20.);
                f.play(Sit)
            }
        } else if f.idle > 6. {
            if f.idle > self.next_stretch {
                self.next_stretch = f.idle + self.random(14., 24.);
                f.restart(Stretch)
            } else {
                f.play(Sit)
            }
        } else {
            f.play(Idle)
        }
        f.gait = if f.action == Run {
            (unit / 120.).clamp(2., 3.4 + 1.7 * smooth((speed - 520.) / 1900.))
        } else {
            (unit / 55.).clamp(1.1, 2.6)
        };
        if self.scroll_idle >= 0.32 || m.scroll * self.momentum < 0. {
            self.momentum = 0.
        }
        self.momentum = (self.momentum * (-dt / 0.16).exp() + m.scroll * 1.4).clamp(-42., 42.);
        if f.action == Roll {
            f.roll = -self.momentum * self.motion.wheel.speed;
            self.radians += f.roll.abs() * dt
        } else {
            self.radians = 0.
        }
    }

    fn pause(&mut self, f: &mut Frame, m: &Input, played: bool) {
        self.activity = Activity::Rest;
        self.sitting = played || self.clock - self.last_sit > 11. || self.random(0., 1.) < 0.35;
        if self.sitting {
            self.last_sit = self.clock
        }
        self.deadline = self.clock
            + if self.sitting {
                self.random(2., 4.)
            } else {
                self.random(0.6, 1.8)
            };
        self.groom = 0;
        if m.cat != 0 && self.sitting && self.clock >= self.groom_after && self.random(0., 1.) < 0.7
        {
            loop {
                self.groom = self.random(1., 5.) as i32;
                if self.groom != self.last_groom {
                    break;
                }
            }
            self.last_groom = self.groom;
            self.deadline = self.clock + 3.6 + self.random(0.25, 1.);
            self.groom_after = self.deadline + self.random(6., 12.);
            f.restart(Sit)
        }
        f.batting = 0;
        self.taps = 0;
    }
    fn relax(&mut self, f: &mut Frame, m: &Input, k: f64) {
        use Activity as A;
        f.held = 0;
        f.push = 0.;
        f.turn = 0.;
        f.gap = (f.pos - m.cursor).len();
        if let Some(rules) = self.motion.routine {
            self.custom_relax(f, m, k, rules);
            return;
        }
        let ball = (m.has_ball != 0).then_some(m.ball);
        let range = ball.map_or(f64::INFINITY, |b| (b - f.pos).len());
        let rolling = ball
            .zip(self.last_ball)
            .is_some_and(|(b, old)| (b - old).len() > 40. * m.dt);
        self.last_ball = ball;
        let start = self.activity == A::None;
        let now = self.clock;
        if start {
            self.last_walk = now;
            self.last_sit = now;
            self.next_toy = now
                + if ball.is_some() {
                    self.random(10., 14.)
                } else {
                    self.random(4., 6.)
                };
            self.stretch_at = now + self.random(15., 28.);
            self.next_yarn = now;
        }
        // Count the extra waiting time separately from time spent free.
        let extra_wait =
            (self.motion.idle_seconds.unwrap_or(0.) - if ball.is_some() { 2. } else { 6. }).max(0.);
        // Keep the cursor idle timer intact so waking never triggers a return
        // to the pointer. Only time spent awake counts towards the next nap.
        let awake = (f.calm - extra_wait).min(now - self.last_nap);
        let nap_after = if m.toy == 0 && ball.is_none() {
            40.
        } else {
            80.
        };
        if self.activity == A::Nap {
            self.last_nap = now;
            if m.sleep != 0 && now < self.deadline {
                f.play(Sleep);
            } else {
                self.activity = A::Waking;
                self.deadline = now + f64::from(Wake.duration().unwrap());
                f.restart(Wake);
            }
            return;
        }
        if self.activity == A::Waking {
            if now >= self.deadline {
                self.start_stretch(f);
            }
            return;
        }
        if m.sleep != 0 && awake > nap_after {
            self.activity = A::Nap;
            self.last_nap = now;
            self.deadline = now + self.random(20., 60.);
            f.batting = 0;
            self.taps = 0;
            f.restart(Sleep);
            return;
        }
        if self.activity == A::Stretch && now >= self.deadline {
            self.pause(f, m, false)
        } else if self.activity == A::Toy && (m.toy == 0 || now >= self.deadline) {
            self.next_toy = now + self.random(14., 26.);
            self.pause(f, m, true)
        } else if self.activity == A::Yarn
            && (ball.is_none() || now >= self.deadline && (f.batting == 0 || m.elapsed > 0.35))
        {
            self.next_yarn = now + self.random(16., 28.);
            self.pause(f, m, true)
        }
        let mut deciding = start || self.activity == A::Rest && now >= self.deadline;
        let passing = self.activity == A::Stroll
            && if rolling {
                range < 220.
            } else {
                range < 95. && now - self.walk_start > 1.2
            };
        let wander = now - self.last_walk > 17.;
        if (deciding || passing)
            && (!wander || rolling)
            && now >= self.next_yarn
            && range < if rolling { 480. } else { 370. }
        {
            self.next_yarn = now + self.random(3., 6.);
            if start || rolling || self.random(0., 1.) < 0.72 {
                self.activity = A::Watch;
                self.deadline = now + self.random(0.35, 0.8);
                deciding = false;
            }
        }
        if self.activity == A::Watch {
            if range > 540. {
                self.pause(f, m, false)
            } else if now >= self.deadline {
                self.activity = A::Yarn;
                self.deadline = now + self.random(7., 12.)
            }
        }
        if self.activity == A::Yarn && ball.is_some() {
            self.yarn(f, m, k);
            return;
        }
        if deciding
            && !wander
            && m.toy != 0
            && now >= self.next_toy
            && (now < self.stretch_at || self.next_toy <= self.stretch_at)
        {
            self.activity = A::Toy;
            self.deadline = now + self.random(14., 20.);
        } else if deciding && !wander && now >= self.stretch_at {
            self.start_stretch(f)
        } else if deciding {
            self.plan_walk(f, m, k, range);
        }
        self.walk_or_watch(f, m, k);
        match self.activity {
            A::Toy => f.play(Play),
            A::Rest => {
                if m.cat != 0 {
                    f.grooming = self.groom
                }
                f.gaze = 0.38 * (now * 1.7).sin();
                f.play(if self.sitting { Sit } else { Idle })
            }
            _ => (),
        }
    }
    fn start_stretch(&mut self, f: &mut Frame) {
        self.activity = Activity::Stretch;
        self.deadline = self.clock + f64::from(Stretch.duration().unwrap());
        self.stretch_at = self.clock + self.random(20., 36.);
        f.restart(Stretch);
    }
    fn plan_walk(&mut self, f: &Frame, m: &Input, k: f64, range: f64) {
        use Activity as A;
        let now = self.clock;
        let mut min = m.min + p(100., 45.) * k;
        let mut max = m.max - p(100., 125.) * k;
        if min.x >= max.x || min.y >= max.y {
            min = m.cursor - p(300., 180.);
            max = m.cursor + p(300., 180.)
        }
        let mut angle = f.heading + self.random(-1.35, 1.35);
        if range < 650. && now >= self.next_yarn && self.random(0., 1.) < 0.5 {
            angle = (m.ball - f.pos).bearing(1.)
        }
        let mut step = Point::along(angle) * (self.random(55., 225.) * k.sqrt());
        step.y *= 0.65;
        let candidate = f.pos + step;
        if candidate.x < min.x || candidate.x > max.x {
            step.x = -step.x
        }
        if candidate.y < min.y || candidate.y > max.y {
            step.y = -step.y
        }
        self.destination = p(
            (f.pos.x + step.x).clamp(min.x, max.x),
            (f.pos.y + step.y).clamp(min.y, max.y),
        );
        self.activity = A::Stroll;
        self.walk_start = now;
        self.last_walk = now;
        self.walk_pace = self.random(78., 142.) * k.sqrt()
    }
    fn walk_or_watch(&mut self, f: &mut Frame, m: &Input, k: f64) {
        use Activity as A;
        let now = self.clock;
        if matches!(self.activity, A::Stroll | A::Watch) {
            let to = if self.activity == A::Watch {
                m.ball
            } else {
                self.destination
            } - f.pos;
            self.wanted = to.bearing(0.42);
            let delta = wrap(self.wanted - f.heading);
            let turn = m.dt * 4.;
            f.gaze = delta.clamp(-0.65, 0.65);
            f.heading = wrap(f.heading + delta.clamp(-turn, turn));
            if self.activity == A::Watch || delta.abs() > 0.65 {
                self.walk_start = now;
                f.play(Idle)
            } else if to.len() <= 3. {
                if self.motion.routine.is_some() {
                    f.play(Idle)
                } else {
                    self.pause(f, m, false)
                }
            } else {
                let speed =
                    (to.len() * 3.5).min(self.walk_pace * smooth((now - self.walk_start) / 0.5));
                f.pos = f.pos + to * (speed * m.dt / to.len()).min(1.);
                f.gait = (speed / k / 70.).clamp(0.8, 2.5);
                f.play(Walk)
            }
        }
    }
    fn yarn(&mut self, f: &mut Frame, m: &Input, k: f64) {
        let to = m.ball - f.pos;
        f.gap = to.len();
        if f.batting != 0 {
            let arm = Point::along(f.heading);
            let offset = to - arm.ground() * (33. * k);
            let left = p(-arm.y, arm.x).ground() * (16. * k);
            if offset.len() > left.len() + 17. {
                f.batting = 0;
                self.taps = 0;
            } else {
                let mut t = m.elapsed as f32;
                if t >= 0.65 {
                    f.restart(if self.taps.is_multiple_of(2) {
                        LeftPaw
                    } else {
                        RightPaw
                    });
                    t = 0.
                }
                if t < 0.14 && t + m.dt as f32 >= 0.14 {
                    let side = if f.action == LeftPaw { 1. } else { -1. };
                    if (offset - left * if self.taps == 0 { 0. } else { side }).len() <= 17. {
                        f.kicked = 1;
                        if self.taps >= 4 && self.random(0., 1.) < 0.12 {
                            let angle = f.heading - side * self.random(0.55, 1.25);
                            f.kick = Point::along(angle) * self.random(1500., 2000.);
                            self.taps = 0;
                        } else {
                            let gain = 1.5 / ease(1.5 * 0.65);
                            f.kick = (left * (-side) - offset) * gain;
                            self.taps += 1;
                        }
                    } else {
                        f.batting = 0;
                        self.taps = 0
                    }
                }
                return;
            }
        }
        self.wanted = to.bearing(0.42);
        let err = to - Point::along(self.wanted).ground() * (33. * k);
        let limit = m.dt * 12.;
        f.heading = wrap(f.heading + wrap(self.wanted - f.heading).clamp(-limit, limit));
        if err.len() <= 4. && wrap(self.wanted - f.heading).abs() < 0.1 {
            f.batting = 1;
            f.restart(LeftPaw)
        } else if err.len() > 4. {
            let pace = if self.taps == 0 && f.gap < 180. {
                155.
            } else {
                530.
            };
            let speed = (pace * k.sqrt()).min(err.len() * 6.);
            f.pos = f.pos + err * (speed * m.dt / err.len()).min(1.);
            f.play(if speed > 210. * k { Run } else { Walk });
            f.gait = (speed / k / 110.).clamp(1.2, 3.4)
        } else {
            f.play(Idle)
        }
    }
}

#[cfg(test)]
mod motion_tests {
    use super::*;
    fn sample() -> Input {
        Input {
            cursor: p(0., 0.),
            min: p(-5000., -2000.),
            max: p(5000., 2000.),
            dt: 1. / 60.,
            size: 0.95,
            volume: -1.,
            roam: 1,
            cat: 1,
            ball: p(120., 0.),
            toy: 2,
            sleep: 1,
            ..Default::default()
        }
    }
    #[test]
    fn default_naps_vary_and_wake_into_stretch_then_roaming() {
        for (follow, toy, wait) in [(false, 1, 80.), (true, 0, 40.)] {
            let mut cat = Behavior::new(7024);
            let mut m = sample();
            m.toy = toy;
            cat.set_motion(Motion {
                follow,
                ..Default::default()
            });
            let mut durations = vec![];
            let mut since = 0.;
            let mut woke_at = 0.;
            let mut resumed = false;
            for _ in 0..30000 {
                let previous = cat.frame.action;
                let f = cat.step(&m);
                if previous != f.action {
                    let duration = cat.clock - since;
                    match previous {
                        Sleep => {
                            assert_eq!(f.action, Wake);
                            assert!((20.0..=60.0 + m.dt).contains(&duration));
                            durations.push(duration);
                            woke_at = cat.clock;
                        }
                        Wake => {
                            assert_eq!(f.action, Stretch);
                            assert!((duration - 0.9).abs() <= m.dt);
                        }
                        Stretch if !durations.is_empty() && !resumed => {
                            assert!((duration - 1.3).abs() <= m.dt);
                            assert!(cat.activity == Activity::Rest);
                            resumed = true;
                        }
                        _ => (),
                    }
                    if f.action == Sleep {
                        if durations.is_empty() {
                            assert!((cat.clock - wait).abs() <= m.dt * 1.01);
                        } else {
                            assert!(resumed && cat.clock - woke_at >= wait - m.dt);
                        }
                        resumed = false;
                    }
                    since = cat.clock;
                    m.elapsed = 0.;
                }
                m.elapsed += m.dt;
                if durations.len() == 2 && resumed {
                    break;
                }
            }
            assert_eq!(durations.len(), 2);
            assert_ne!(durations[0], durations[1]);
            assert!(resumed);
        }
    }

    #[test]
    fn default_nap_can_be_interrupted() {
        let mut cat = Behavior::new(7);
        let mut m = sample();
        m.toy = 0;
        for _ in 0..2700 {
            cat.step(&m);
        }
        assert_eq!(cat.frame.action, Sleep);
        m.cursor.x += 100.;
        m.elapsed = 5.;
        assert_ne!(cat.step(&m).action, Sleep);
        assert!(cat.activity == Activity::None);
    }

    #[test]
    fn custom_habits_expire_and_yield_to_pointer() {
        for h in HABITS {
            let mut cat = Behavior::new(7024);
            cat.jump(Point::default());
            let mut m = sample();
            m.has_ball = 1;
            m.typed = 1;
            cat.set_motion(Motion {
                idle_seconds: Some(1.),
                routine: Some(HABITS.map(|a| routine::Rule {
                    weight: u32::from(a == h),
                    seconds: 2.5,
                })),
                ..Default::default()
            });
            for _ in 0..61 {
                cat.step(&m);
            }
            assert_eq!(cat.habit, Some(h));
            let mut seen = false;
            for _ in 0..147 {
                let f = cat.step(&m);
                assert_eq!(cat.habit, Some(h));
                seen |= match h {
                    Habit::Wander => f.action == Walk,
                    Habit::Pause => f.action == Idle,
                    Habit::SitDown => f.action == Sit && f.grooming == 0,
                    Habit::Paw => f.grooming == 1,
                    Habit::Face => f.grooming == 2,
                    Habit::Scratch => f.grooming == 3,
                    Habit::Lick => f.grooming == 4,
                    Habit::Bow => f.action == Stretch,
                    Habit::Sleepy => f.action == Sleep,
                    Habit::PlayToy => f.action == Play,
                    Habit::ChaseBall => f.batting != 0,
                }
            }
            assert!(seen, "{h:?}");
            for _ in 0..5 {
                cat.step(&m);
            }
            assert_eq!(cat.habit, None);
            for _ in 0..48 {
                cat.step(&m);
            }
            assert_eq!(cat.habit, Some(h));
            m.cursor.x += 125.;
            cat.step(&m);
            assert_eq!(cat.habit, None);
            assert!(cat.activity == Activity::None);
        }
    }
    #[test]
    fn custom_weights_and_unavailable_habits() {
        use Habit::*;
        let mut cat = Behavior::new(799);
        let mut m = sample();
        m.sleep = 0;
        m.cat = 0;
        m.toy = 0;
        let rules = HABITS.map(|h| routine::Rule {
            weight: match h {
                Pause => 1,
                SitDown => 3,
                PlayToy | Sleepy | Scratch | ChaseBall => 100,
                _ => 0,
            },
            seconds: 1.,
        });
        let mut count = 0;
        for _ in 0..10000 {
            cat.activity = Activity::None;
            cat.custom_relax(&mut Frame::default(), &m, 1., rules);
            match cat.habit {
                Some(Pause) => count += 1,
                Some(SitDown) => (),
                h => panic!("{h:?}"),
            }
        }
        assert!((2300..2700).contains(&count));
        cat.activity = Activity::None;
        let mut f = Frame::default();
        cat.custom_relax(
            &mut f,
            &m,
            1.,
            rules.map(|r| routine::Rule { weight: 0, ..r }),
        );
        assert_eq!(cat.habit, None);
        assert_eq!(f.action, Idle);
    }
    #[test]
    fn faster_drags_swing_farther_then_settle() {
        for fps in [30, 60, 120] {
            let mut last = 0.;
            for speed in [180., 720., 1700., 3200.] {
                let mut cat = Behavior::new(44);
                let mut m = sample();
                m.dt = 1. / fps as f64;
                cat.jump(m.cursor);
                cat.set_motion(Motion {
                    follow: false,
                    ..Default::default()
                });
                m.buttons = 1;
                cat.press_cat(m.cursor);
                for _ in 0..fps / 2 {
                    cat.step(&m);
                }
                let mut peak: f64 = 0.;
                for _ in 0..fps / 2 {
                    m.cursor.x += speed * m.dt;
                    let f = cat.step(&m);
                    assert!((f.pos + scruff(f.heading) * m.size - m.cursor).len() < 1e-6);
                    peak = peak.max(f.push.abs());
                }
                assert!(peak > last && peak < 1.3);
                last = peak;
                let mut bounced = false;
                for _ in 0..fps {
                    bounced |= cat.step(&m).push < 0.;
                }
                assert!(bounced && cat.frame.push.abs() < 0.01);
            }
        }
    }
    #[test]
    fn drag_by_scruff_then_shake_idle_and_resume() {
        let mut cat = Behavior::new(22);
        let mut m = sample();
        cat.jump(m.cursor);
        cat.set_motion(Motion {
            follow: false,
            ..Default::default()
        });
        m.buttons = 1;
        cat.press_cat(m.cursor);
        for _ in 0..4 {
            assert_ne!(cat.step(&m).action, Lift);
        }
        m.cursor = p(-750., 380.);
        for _ in 0..20 {
            assert_eq!(cat.step(&m).action, Lift);
        }
        assert!(cat.carrying());
        assert!(!cat.roaming());
        let at = cat.position();
        assert!((at + scruff(cat.frame.heading) * m.size - m.cursor).len() < 0.01);
        m.cursor.x += 158.;
        let held = cat.step(&m);
        assert!((held.pos + scruff(held.heading) * m.size - m.cursor).len() < 0.01);
        m.buttons = 0;
        let drop = cat.step(&m);
        assert_eq!(drop.action, ShakeHead);
        assert!(!cat.carrying());
        m.cursor.x += 800.;
        for _ in 0..45 {
            assert_eq!(cat.step(&m).action, ShakeHead);
        }
        for _ in 0..20 {
            cat.step(&m);
        }
        for _ in 0..105 {
            let f = cat.step(&m);
            assert_eq!(f.action, Idle);
            assert_eq!((f.pos - drop.pos).len(), 0.);
        }
        for _ in 0..20 {
            cat.step(&m);
        }
        assert!(cat.activity != Activity::None);
        assert!(cat.roaming());
    }
    #[test]
    fn pickup_requires_cat_press_and_disabled_follow() {
        let mut cat = Behavior::new(73);
        let mut m = sample();
        cat.jump(m.cursor);
        m.buttons = 1;
        cat.press_cat(m.cursor);
        for _ in 0..20 {
            assert_ne!(cat.step(&m).action, Lift);
        }
        cat.set_motion(Motion {
            follow: false,
            ..Default::default()
        });
        for _ in 0..20 {
            assert_ne!(cat.step(&m).action, Lift);
        }
        cat.press_cat(m.cursor);
        m.buttons = 0;
        assert_ne!(cat.step(&m).action, Lift);
        m.buttons = 1;
        cat.press_cat(m.cursor);
        for _ in 0..15 {
            cat.step(&m);
        }
        assert!(cat.carrying());
        m.cursor = m.max;
        m.buttons = 0;
        let f = cat.step(&m);
        assert_eq!(f.action, ShakeHead);
        assert!(f.pos.x < m.max.x - 40. && f.pos.y < m.max.y - 70.);
        cat.set_motion(Motion::default());
        assert_ne!(cat.step(&m).action, ShakeHead);
    }
    #[test]
    fn independent_activity_ignores_distant_clicks_and_resumes_smoothly() {
        let mut b = Behavior::new(44);
        let mut m = sample();
        b.jump(m.cursor);
        m.cursor.x = 1300.;
        b.step(&m);
        let start = b.position();
        let routine = HABITS.map(|h| routine::Rule {
            weight: u32::from(h == Habit::Face),
            seconds: 10.,
        });
        let mut motion = Motion {
            follow: false,
            routine: Some(routine),
            ..Default::default()
        };
        b.set_motion(motion);
        for i in 0..180 {
            m.cursor.x = if i % 2 == 0 { -900. } else { 1500. };
            m.clicks = 1;
            m.buttons = 1;
            let f = b.step(&m);
            assert_eq!(f.grooming, 2);
            assert_eq!((f.pos - start).len(), 0.);
        }
        m.buttons = 0;
        m.clicks = 0;
        motion.follow = true;
        b.set_motion(motion);
        let f = b.step(&m);
        assert_eq!(f.grooming, 0);
        assert!(f.pos.x > start.x && f.pos.x - start.x < 50.);
        for _ in 0..180 {
            b.step(&m);
        }
        assert!((b.position() - m.cursor).len() < 100.);
    }
    #[test]
    fn independent_cat_can_bat_but_ignores_wheel() {
        let mut b = Behavior::new(9);
        let mut m = sample();
        b.jump(m.cursor);
        b.set_motion(Motion {
            follow: false,
            ..Default::default()
        });
        m.clicks = 1;
        let f = b.step(&m);
        assert_eq!(f.action, LeftPaw);
        m.clicks = 0;
        m.elapsed = 1.;
        m.cursor.x = 900.;
        for i in 0..360 {
            m.scroll = if i % 45 < 22 { 15. } else { -15. };
            let f = b.step(&m);
            assert_ne!(f.action, Roll);
            assert_eq!(f.dizzy, 0.);
            assert_eq!(b.radians, 0.);
            assert!(b.activity != Activity::None);
        }
        assert!(b.frame.idle > 5.);
    }
    #[test]
    fn disabling_follow_cancels_pending_wheel_dizziness() {
        let mut b = Behavior::new(17);
        let mut m = sample();
        b.jump(m.cursor);
        m.scroll = 10.;
        for _ in 0..50 {
            assert_eq!(b.step(&m).action, Roll);
        }
        assert!(b.radians >= 4. * TAU);
        b.set_motion(Motion {
            follow: false,
            ..Default::default()
        });
        for _ in 0..40 {
            let f = b.step(&m);
            assert_ne!(f.action, Roll);
            assert_eq!(f.dizzy, 0.);
        }
        assert_eq!(b.momentum, 0.);
        b.set_motion(Motion::default());
        assert_eq!(b.step(&m).action, Roll);
        assert!(b.radians < TAU);
    }
    #[test]
    fn idle_delay_applies_with_or_without_ball_and_typing() {
        for (ball, typing, automatic) in [(0, 0, 6.), (1, 0, 2.), (0, 1, 0.6), (1, 1, 2.)] {
            for delay in [None, Some(1.), Some(15.), Some(120.)] {
                let mut b = Behavior::new(44);
                b.jump(Point::default());
                b.set_motion(Motion {
                    idle_seconds: delay,
                    ..Default::default()
                });
                let mut m = sample();
                m.has_ball = ball;
                m.typed = typing;
                let wait = delay.unwrap_or(automatic);
                for tick in 1..=(wait * 60.) as usize + 2 {
                    m.elapsed = tick as f64 * m.dt;
                    let f = b.step(&m);
                    if m.elapsed < wait - 1e-6 {
                        assert!(b.activity == Activity::None);
                        assert!(!matches!(f.action, Play | Sleep | Stretch));
                    }
                }
                assert!(b.activity != Activity::None && b.activity != Activity::Nap);
                m.cursor.x += 80.;
                b.step(&m);
                assert!(b.activity == Activity::None);
            }
        }
    }
    #[test]
    fn pointer_can_cross_a_resting_cat_before_it_gives_chase() {
        for dir in [p(1., 0.), p(-1., 0.), p(0., 1.), p(0., -1.), p(0.6, 0.8)] {
            let mut b = Behavior::new(11);
            let mut m = sample();
            b.jump(Point::default());
            let center = p(0., 24. * m.size);
            for i in (-7..=7).rev() {
                m.cursor = center + dir * (i as f64 * 10. * m.size);
                let f = b.step(&m);
                assert!(
                    f.pos.len() < 1e-8,
                    "pointer at {i}, cat moved {} px",
                    f.pos.len()
                );
            }
            m.cursor = center - dir * (100. * m.size);
            let f = b.step(&m);
            assert!(f.pos.dot(dir) < 0.);
            assert!((f.pos.len() + f.pos.dot(dir)).abs() < 1e-8);
        }
    }

    #[test]
    fn chase_distance_delays_departure_but_keeps_the_pointer_reachable() {
        for size in [0.75, 1., 1.5] {
            let mut m = sample();
            m.size = size;
            let mut cat = Behavior::new(3);
            cat.jump(Point::default());
            cat.set_motion(Motion {
                chase_distance: 180.,
                ..Default::default()
            });
            m.cursor = p(180., 24.) * size;
            assert_eq!(cat.step(&m).pos.x, 0.);
            m.cursor.x += size;
            assert!(cat.step(&m).pos.x > 0.);
            for _ in 0..90 {
                cat.step(&m);
            }
            let x = cat.position().x;
            assert!((m.cursor.x - x) <= 73. * size);
            m.cursor.x += 50. * size;
            assert_eq!(cat.step(&m).pos.x, x);
            cat.set_motion(Motion {
                chase_distance: 36.,
                ..Default::default()
            });
            for _ in 0..90 {
                cat.step(&m);
            }
            assert!((m.cursor.x - cat.position().x) <= 37. * size);
        }
    }

    #[test]
    fn custom_stop_distance_only_applies_after_departure() {
        for stop in [0., 36., 120., 179., 180., 240.] {
            let mut m = sample();
            let mut cat = Behavior::new(3);
            cat.jump(Point::default());
            cat.set_motion(Motion {
                chase_distance: 180.,
                stop_distance: stop,
                ..Default::default()
            });
            m.cursor = p(160., 24.) * m.size;
            assert_eq!(cat.step(&m).pos.x, 0.);
            m.cursor.x = 240. * m.size;
            for _ in 0..100 {
                cat.step(&m);
            }
            let x = cat.position().x;
            let remaining = (m.cursor.x - x) / m.size;
            assert!((remaining - stop.min(180.)).abs() <= 1.);
            m.cursor.x = x + 175. * m.size;
            assert!((cat.step(&m).pos.x - x).abs() < 1e-6);
        }
    }

    #[test]
    fn speed_changes_apply_without_restarting() {
        let mut b = Behavior::new(42);
        b.jump(Point::default());
        let mut m = sample();
        m.max.x = 10000.;
        m.cursor.x = 9000.;
        let mut last = Point::default();
        for speed in [0.5, 1., 2., 0.5] {
            b.set_motion(Motion {
                chase: speed,
                ..Default::default()
            });
            // Give the distance boost time to ramp up to its speed limit.
            let mut pace = 0.;
            for _ in 0..24 {
                let pos = b.step(&m).pos;
                pace = (pos - last).len() / m.dt;
                last = pos;
            }
            assert!((pace - 2600. * speed).abs() < 0.01, "{speed}: {pace}");
        }
    }
    #[test]
    fn brake_distance_scale_and_off() {
        let mut distances = Vec::new();
        for brake in [0., 0.5, 1., 2.] {
            let mut b = Behavior::new(11);
            let mut m = sample();
            b.jump(Point::default());
            b.set_motion(Motion {
                brake,
                ..Default::default()
            });
            for i in 1..=60 {
                m.cursor.x = i as f64 * 25.;
                b.step(&m);
            }
            let start = b.frame.pos.x;
            let mut peak = start;
            m.cursor.x = 0.;
            for _ in 0..100 {
                let f = b.step(&m);
                if brake == 0. {
                    assert_eq!(f.skid, 0.)
                }
                peak = peak.max(f.pos.x);
            }
            distances.push(peak - start);
        }
        println!("Slide distances at 0/50/100/200%: {distances:?}");
        assert_eq!(distances[0], 0.);
        assert!(distances[1] > 0. && distances[1] < distances[2] && distances[2] < distances[3]);
    }
}

#[cfg(test)]
mod wheel_tests {
    use super::*;
    fn setup(wheel: Wheel) -> (Behavior, Input) {
        let mut cat = Behavior::new(43);
        cat.jump(Point::default());
        cat.set_motion(Motion {
            wheel,
            ..Default::default()
        });
        (
            cat,
            Input {
                dt: 1. / 60.,
                size: 1.,
                volume: -1.,
                cat: 1,
                scroll: 6.,
                ..Default::default()
            },
        )
    }
    #[test]
    fn wheel_speed_scales_coasting_and_reverse() {
        let (mut slow, mut m) = setup(Wheel {
            speed: 0.5,
            ..Default::default()
        });
        let (mut fast, _) = setup(Wheel {
            speed: 2.,
            ..Default::default()
        });
        for delta in [6., 6., 0., -6., 0.] {
            m.scroll = delta;
            let a = slow.step(&m);
            let b = fast.step(&m);
            assert_eq!(a.action, Roll);
            assert!(a.roll.abs() > 0.);
            assert!((b.roll - 4. * a.roll).abs() < 1e-6);
            if delta != 0. {
                assert!(a.roll * delta < 0.);
            }
        }
    }
    #[test]
    fn adaptive_timer_counts_complete_turns_and_caps() {
        for (turns, expected) in [(3, 0.), (4, 1.5), (6, 2.4), (14, 6.)] {
            let (mut cat, mut m) = setup(Wheel::default());
            cat.step(&m);
            cat.radians = turns as f64 * TAU + 0.1;
            m.scroll = 0.;
            cat.scroll_idle = 0.31;
            assert!((cat.step(&m).dizzy - expected).abs() < 1e-6);
        }
        let (mut cat, m) = setup(Wheel {
            turns: 20,
            seconds: 3.,
            maximum: 7.5,
            ..Default::default()
        });
        let mut angle = 0.;
        for tick in 0..400 {
            let f = cat.step(&Input {
                scroll: if tick % 60 < 30 { 15. } else { -15. },
                ..m
            });
            if f.dizzy > 0. {
                assert_eq!((angle / TAU).floor(), 30.);
                assert_eq!(f.dizzy, 7.5);
                return;
            }
            angle += f.roll.abs() * m.dt;
        }
        panic!("continuous roll never reached cap")
    }
    #[test]
    fn custom_cap_and_recovery() {
        let wheel = Wheel {
            per_turn: 0.2,
            maximum: 4.25,
            recovery: 3.,
            ..Default::default()
        };
        assert_eq!(wheel.duration(15), 3.7);
        assert_eq!(wheel.duration(18), 4.25);
        let (mut cat, mut m) = setup(wheel);
        cat.radians = 18.1 * TAU;
        cat.frame.action = Roll;
        assert_eq!(cat.step(&m).dizzy, 4.25);
        m.scroll = 0.;
        m.elapsed = 7.24;
        assert_eq!(cat.step(&m).dizzy, 4.25);
        m.elapsed = 7.26;
        assert_eq!(cat.step(&m).dizzy, 0.);
    }
    #[test]
    fn fixed_timer_locks_chase_then_recovers() {
        let (mut cat, mut m) = setup(Wheel {
            turns: 2,
            seconds: 2.7,
            fixed: true,
            ..Default::default()
        });
        let mut angle = 0.;
        for _ in 0..100 {
            let f = cat.step(&m);
            if f.dizzy > 0. {
                assert_eq!((angle / TAU).floor(), 2.);
                assert_eq!(f.dizzy, 2.7);
                m.cursor.x = 1000.;
                m.scroll = 0.;
                for elapsed in [0.5, 2.69, 2.8, 4.19] {
                    m.elapsed = elapsed;
                    let held = cat.step(&m);
                    assert_eq!(held.pos.x, f.pos.x);
                    assert_eq!(held.action, Sit);
                }
                m.elapsed = 4.21;
                let recovered = cat.step(&m);
                assert_eq!(recovered.dizzy, 0.);
                assert!(recovered.pos.x > f.pos.x && recovered.pos.x < f.pos.x + 10.);
                return;
            }
            angle += f.roll.abs() * m.dt;
        }
        panic!("fixed threshold not reached")
    }
}
