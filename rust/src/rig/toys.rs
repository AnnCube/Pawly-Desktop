//! Toy parts live in the play space, independent of the cat's body roll.
use super::*;
use crate::animation::spot;

const GOLD: u32 = 0xffb439;
const BLACK: u32 = 0x302539;
const PINK: u32 = 0xff859e;
const WHITE: u32 = 0xfff4df;
const TEAL: u32 = 0x37b6ce;

struct Toy<'a> {
    parts: &'a mut Vec<Capsule>,
    origin: V3,
    scale: f32,
    heading: f32,
    yaw: f32,
    pitch: f32,
}
impl Toy<'_> {
    fn world(&self, p: V3) -> V3 {
        let (s, c) = self.pitch.sin_cos();
        let local =
            v(p.x * c - p.z * s, p.y, p.x * s + p.z * c).yaw(self.yaw.sin(), self.yaw.cos());
        (self.origin + local * self.scale).yaw(self.heading.sin(), self.heading.cos())
    }
    fn link(&mut self, a: V3, ra: f32, b: V3, rb: f32, color: u32) {
        let a = self.world(a);
        let b = self.world(b);
        let [x, y] = a.shadow();
        let [u, w] = b.shadow();
        let rgb = |shift: u32| ((color >> shift) & 255) as f32 / 255.;
        self.parts.push(Capsule {
            a: a.project().extend(ra * self.scale),
            b: b.project().extend(rb * self.scale),
            shadow: [x, y, u, w],
            up: [rgb(16), rgb(8), rgb(0), 0.],
            info: [ToyPart as i32 as f32, 0., 0., 0.],
        });
    }
    fn bead(&mut self, at: V3, r: f32, color: u32) {
        self.link(at, r, at, r, color);
    }
    fn mouse(&mut self, t: f32) {
        self.origin.z += 2.4;
        self.yaw += 0.22 * (t * 3.).cos();
        self.link(v(-4., 0., 0.), 7.5, v(9., 0., -1.5), 4.7, 0x9993ae);
        self.link(v(6., 0., 0.), 5.8, v(13., 0., -1.), 2.1, 0xb9b2c6);
        self.bead(v(14.4, 0., -0.6), 1.75, PINK);
        for side in [-1., 1.] {
            self.bead(v(3., side * 4.9, 5.2), 3.6, 0x827c97);
            self.bead(v(4.35, side * 5.7, 5.65), 2.65, PINK);
            self.bead(v(9., side * 4.2, 1.45), 1.38, BLACK);
            self.bead(v(9.45, side * 5.1, 1.89), 0.48, WHITE);
            self.link(
                v(-7., side * 4., -5.),
                1.7,
                v(-4., side * 4., -5.),
                1.65,
                0x665d80,
            );
        }
        let mut last = v(-9., 0., -1.);
        for i in 1..=7 {
            let u = i as f32 / 7.;
            let next = v(
                -9. - 13. * u,
                4. * u * (t * 5. + u * 5.).sin(),
                -1. - 5. * (PI * u).sin(),
            );
            self.link(last, 1.05, next, 0.95, PINK);
            last = next;
        }
        self.link(v(-4., 0., 6.), 1.3, v(-4., 0., 13.), 1.05, GOLD);
        let spin = 0.68 * (t * 4.).sin();
        for side in [-1., 1.] {
            let key = |a: f32| {
                let x = side * (2.8 + 2.75 * a.cos());
                v(-4. + spin.cos() * x, spin.sin() * x, 14. + 2.75 * a.sin())
            };
            for i in 0..9 {
                let a = i as f32 * TAU / 9.;
                self.link(key(a), 0.95, key(a + TAU / 9.), 0.95, GOLD);
            }
        }
    }
    fn feather(&mut self, t: f32) {
        self.yaw += 0.36 * (t * 2.3).sin();
        self.pitch += 0.95;
        let spine = |x: f32| v(x, 0.003 * x * x, 0.007 * x * x);
        for i in 0..12 {
            let x = -11. + i as f32 * 2.25;
            let u = i as f32 / 12.;
            let width = 1.4 + 5.6 * (PI * u.sqrt()).sin();
            for sign in [-1., 1.] {
                let tip = spine(x + 6.5 - 1.8 * u) + v(0., -sign * width * 0.24, sign * width);
                let col = match i {
                    0..=2 => 0xdf316e,
                    3..=7 => 0xff6797,
                    8 => WHITE,
                    _ => 0xffaf55,
                };
                self.link(spine(x), 1.55, tip, 0.72, col);
            }
        }
        for side in [-1., 1.] {
            let shaft = |x: f32| spine(x) + v(0., side * 1.24, 0.);
            for i in 0..7 {
                let x = -13. + i as f32 * 4.55;
                self.link(shaft(x), 0.64, shaft(x + 4.55), 0.52, WHITE);
            }
        }
        self.link(spine(-19.), 0.95, spine(-10.), 1., WHITE);
        self.bead(spine(-14.), 3.15, GOLD);
        self.bead(spine(-18.), 2.35, 0x5fc7ca);
    }
    fn fish(&mut self, t: f32) {
        let hug = smooth((self.origin.z - 20.) / 30.);
        self.yaw = self.yaw * (1. - hug) + 0.18 * (t * 4.).sin();
        self.origin.z += 1.9;
        let wag = (t * 11.).sin() * 2.;
        for side in [-1., 1.] {
            self.link(v(-9., 0., 0.), 2., v(-16., wag, side * 4.8), 2.8, 0x1476ab);
        }
        self.link(v(-9., 0., 0.), 3., v(2., 0., 0.), 7.7, TEAL);
        self.link(v(2., 0., 0.), 7.65, v(9., 0., 0.), 5.4, TEAL);
        self.link(v(-4., 0., -3.), 2.55, v(6., 0., -3.6), 4.05, WHITE);
        self.link(v(-4., 0., 4.), 2.8, v(-2., 0., 7.8), 1.85, 0x186eac);
        for side in [-1., 1.] {
            self.bead(v(8., side * 5.15, 1.8), 1.75, BLACK);
            self.bead(v(8.5, side * 6.38, 2.2), 0.55, WHITE);
            self.link(
                v(2., side * 6.9, 0.),
                1.4,
                v(-2., side * 7.4, -1.8),
                1.8,
                0xf6b047,
            );
            for (x, r) in [(-6., 4.65), (-2.6, 6.25), (1., 7.45)] {
                let stripe = |theta: f32| {
                    v(
                        x + theta.sin() * 0.8,
                        side * r * theta.cos(),
                        r * theta.sin(),
                    )
                };
                for j in 0..4 {
                    let a = j as f32 * 0.37 + 0.10;
                    self.link(stripe(a), 0.83, stripe(a + 0.37), 0.83, 0x2266a5);
                }
            }
        }
        self.bead(v(14., 0., -0.65), 1.2, 0xfa8482);
    }
}

pub fn append_toy(parts: &mut Vec<Capsule>, kind: i32, t: f32, heading: f32) {
    let pose = spot(kind, t);
    let mut toy = Toy {
        parts,
        origin: pose.p,
        scale: smooth(t * 5.).max(0.01),
        heading,
        yaw: PI / 2.,
        pitch: -pose.turn,
    };
    match kind {
        3 => toy.mouse(t),
        4 => toy.feather(t),
        5 => toy.fish(t),
        _ => {}
    }
}
