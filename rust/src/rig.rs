//! Project an animated skeleton into tapered capsules, shadows and overlay anchors.
use crate::animation::{mix, smooth, v, Pose, V3};
use std::f32::consts::{PI, TAU};
mod toys;
mod wear;
pub use toys::append_toy;
pub use wear::append_wear;
type Vec4 = [f32; 4];
type Vec2 = [f32; 2];
impl V3 {
    fn unit(self) -> Self {
        self * (1.
            / (self.x * self.x + self.y * self.y + self.z * self.z)
                .sqrt()
                .max(0.00001))
    }
    fn cross(self, b: Self) -> Self {
        v(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }
    fn extend(self, w: f32) -> Vec4 {
        [self.x, self.y, self.z, w]
    }
    fn yaw(self, s: f32, c: f32) -> Self {
        v(self.x * c - self.y * s, self.x * s + self.y * c, self.z)
    }
    fn view(self) -> Self {
        v(
            self.x,
            self.y * 0.42 + self.z * 0.9075,
            -self.y * 0.9075 + self.z * 0.42,
        )
    }
    fn project(self) -> Self {
        self.view() + v(120., 58., 0.)
    }
    fn shadow(self) -> Vec2 {
        [
            self.x + self.z * 0.24 + 120.,
            (self.y - self.z * 0.02) * 0.42 + 57.,
        ]
    }
}
#[repr(C)]
pub struct Shape {
    pub animal: i32,
    pub accessory: i32,
    pub grooming: i32,
    pub heading: f32,
    pub time: f32,
    pub chub: f32,
    pub head: f32,
    pub ears: f32,
    pub tail: f32,
    pub fluff: f32,
}
#[repr(C)]
#[derive(Default, Copy, Clone)]
pub struct Capsule {
    a: Vec4,
    b: Vec4,
    shadow: Vec4,
    up: Vec4,
    info: Vec4,
}
#[repr(C)]
pub struct Geometry {
    pub head: Vec4,
    pub forward: Vec4,
    pub left: Vec4,
    pub up: Vec4,
    pub pads: Vec4,
    pub ear: Vec2,
    pub paw: Vec2,
    pub count: i32,
    pub tail_len: i32,
    pub bones: [Vec2; 47],
    pub parts: [Capsule; 100],
}
#[repr(i32)]
enum Part {
    Body,
    Neck,
    Head,
    Foreleg,
    Forelow,
    Hindleg,
    Hindlow,
    Paw,
    Ear,
    Tail,
    Accessory,
    White,
    Muzzle,
    Pad,
    InnerEar,
    ToyPart,
}
use Part::*;
pub fn cat_rig(p: &Pose, s: &Shape, out: &mut Geometry) {
    let (sh, ch) = s.heading.sin_cos();
    let (sx, cx) = p.roll_x.sin_cos();
    let (sy, cy) = p.roll_y.sin_cos();
    let rolling = p.roll_x.abs() > 0.01 || p.roll_y.abs() > 0.01;
    let rotate = |a: V3| {
        if !rolling {
            return a;
        }
        let z = -a.x * sy + a.z * cy;
        v(a.x * cy + a.z * sy, a.y * cx - z * sx, a.y * sx + z * cx)
    };
    let world = |a: V3| {
        let q = rotate(a - v(0., 0., 23.)) + v(0., 0., 23.);
        let k = 1. - p.squash * 0.5;
        v(q.x * k, q.y * k, q.z * (1. + p.squash) + p.lift).yaw(sh, ch)
    };
    let dir = |a| rotate(a).yaw(sh, ch).view();
    let flat = |a| {
        let q = world(a).project();
        [q.x, q.y]
    };
    let z = v(0., 0., 1.);
    let mut count = 0;
    let mut emit =
        |a: V3, ra: f32, b: V3, rb: f32, kind: Part, blend: f32, up: V3, span: [f32; 3]| {
            let a = world(a);
            let b = world(b);
            let [x, y] = a.shadow();
            let [xx, yy] = b.shadow();
            out.parts[count] = Capsule {
                a: a.project().extend(ra),
                b: b.project().extend(rb),
                shadow: [x, y, xx, yy],
                up: dir(up).extend(blend),
                info: [kind as i32 as f32, span[0], span[1], span[2]],
            };
            count += 1;
        };
    let mut add =
        |a: V3, ra: f32, b: V3, rb: f32, kind: Part, blend: f32, up: V3, span: [f32; 3]| {
            let ear = matches!(kind, Ear) && s.animal != 4;
            emit(a, ra, b, rb, kind, blend, up, span);
            if ear {
                // Seat a smaller, tapering inner surface on the front of each
                // pinna. Both pieces use the same skeletal and camera transforms.
                let axis = (b - a).unit();
                let outward = axis.cross(up.cross(axis)).unit();
                let start = if span[0] == 0. { 0.56 } else { 0. };
                let end = if span[1] == 1. { 0.78 } else { 1. };
                let at = |k: f32| {
                    let r = ra + (rb - ra) * k;
                    (mix(a, b, k) + outward * (0.57 * r), r * 0.59)
                };
                let (pa, r1) = at(start);
                let (pb, r2) = at(end);
                emit(pa, r1, pb, r2, InnerEar, 0., outward, span)
            }
        };
    let full = [0., 1., 0.];
    let axis = (p.chest - p.hip).unit();
    let dorsal = v(-axis.z, 0., axis.x + 0.001).unit();
    let hr = p.hip_r * s.chub;
    let cr = p.chest_r * s.chub;
    add(p.hip, hr, p.chest, cr, Body, 0., dorsal, full);
    let (yaw, cyaw) = p.head_yaw.sin_cos();
    let (pitch, cp) = p.head_pitch.sin_cos();
    let (roll, cr) = p.head_roll.sin_cos();
    let f = v(cyaw * cp, yaw * cp, pitch);
    let l0 = v(-yaw, cyaw, 0.);
    let u0 = f.cross(l0);
    let l = l0 * cr + u0 * roll;
    let u = u0 * cr - l0 * roll;
    let hs = s.head * 1.1;
    let h = |x, y, z| p.head + (f * x + l * y + u * z) * hs;
    let neck = mix(p.chest, p.head, 0.6);
    add(
        p.chest,
        p.chest_r * s.chub * 0.92,
        neck,
        13. * hs,
        Neck,
        9.,
        dorsal,
        full,
    );
    add(
        h(-1.5, 0., 2.),
        18. * hs,
        h(3., 0., -3.),
        16. * hs,
        Head,
        8.,
        u,
        full,
    );
    let fox = s.animal == 1;
    let bunny = s.animal == 2;
    let bear = s.animal == 3;
    let dog = s.animal == 4;
    if fox || dog {
        add(
            h(8., 0., -6.),
            10. * hs,
            h(if fox { 23. } else { 19. }, 0., -7.),
            (if fox { 3.2 } else { 7. }) * hs,
            Muzzle,
            5.,
            u,
            full,
        )
    }
    if bear {
        add(
            h(8., 0., -6.),
            9. * hs,
            h(15., 0., -6.),
            7. * hs,
            Muzzle,
            3.,
            u,
            full,
        )
    }
    let e = s.ears;
    let back = p.ear_back;
    for side in [1., -1.] {
        let base = [0., 0.5, side];
        let tip = [0.5, 1., side];
        if bunny {
            let flop = 0.12 + back * 0.7;
            let mid = h(-3. - 18. * flop, side * 9., 12. + 22. * e);
            add(h(-1., side * 7., 11.), 6., mid, 7.2, Ear, 5., f, base);
            add(
                mid,
                7.2,
                h(
                    -4. - 46. * flop,
                    side * (11. + 6. * flop),
                    10. + 46. * e * (1. - flop * 0.5),
                ),
                3.6,
                Ear,
                3.,
                f,
                tip,
            );
        } else if bear {
            add(
                h(-2., side * 12., 12.),
                7. * e,
                h(-3. - 4. * back, side * 14., 17.),
                7. * e,
                Ear,
                2.,
                f,
                [0., 1., side],
            )
        } else if dog {
            let mid = h(-3. - 6. * back, side * 20., 6.);
            add(h(-2., side * 13., 12.), 6., mid, 7.5 * e, Ear, 3., f, base);
            add(
                mid,
                7.5 * e,
                h(-2. - 12. * back, side * 21., 6. - 15. * e),
                6. * e,
                Ear,
                2.,
                f,
                tip,
            );
        } else {
            let tall = (24. - 6. * back) * e * (1. - p.tuck * 0.55);
            let mid = h(-2.5 - 4. * back, side * (11. + 2. * back), 9. + tall * 0.5);
            add(h(-2., side * 9., 7.), 10.5, mid, 6.9, Ear, 6., f, base);
            add(
                mid,
                6.9,
                h(-4. - 11. * back, side * (13. + 6. * back), 9. + tall),
                1.5 + p.tuck * 3.,
                Ear,
                5.,
                f,
                tip,
            );
        }
    }
    for (i, paw) in [p.fl, p.fr, p.hl, p.hr].into_iter().enumerate() {
        let front = i < 2;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let root = if front {
            p.chest + v(0., side * 6., -3.)
        } else {
            p.hip + v(-1., side * 7., -3.)
        };
        let raised = if s.grooming != 0 {
            smooth((paw.z - 16.) / 18.)
        } else {
            0.
        };
        let mut knee = mix(root, paw, 0.52) + v(if front { -2. } else { 4. }, 0., 0.);
        knee.y += raised * (if paw.y > 0. { 1. } else { -1. }) * (if front { 5. } else { 12. });
        knee.z -= raised * if front { 6. } else { 10. };
        // Flex the wrist with the lower limb. Planted feet lie flat in
        // model space, then the whole assembly rolls with the skeleton.
        let flex = (paw.x - knee.x).atan2((knee.z - paw.z).max(0.1));
        let pitch = if s.animal == 0 {
            (flex * 1.20).clamp(-1.35, 1.95) * smooth((paw.z - 5.) / 12.) * (1. - p.tuck)
        } else {
            0.
        };
        let (sn, cs) = pitch.sin_cos();
        let toes = v(cs, 0., sn);
        let sole = v(sn, 0., -cs);
        let foot = paw + toes * if s.animal == 0 { 4.8 } else { 3.2 };
        add(
            root,
            if front { 8. } else { 9.4 },
            knee,
            6.7,
            if front { Foreleg } else { Hindleg },
            6.,
            z,
            [0., 0.5, i as f32],
        );
        add(
            knee,
            6.7,
            paw,
            6.,
            if front { Forelow } else { Hindlow },
            4.,
            z,
            [0.5, 1., i as f32],
        );
        add(paw, 6.2, foot, 6.2, Paw, 2., sole, [i as f32, 1., raised]);
        if s.animal == 0 {
            // Round pads embedded in the sole. Each toe has a stable material
            // index, so calico markings stay on the same toe during rotation.
            let center = paw + toes * 1.6;
            let mut pad = |x: f32, y: f32, depth: f32, r: f32, kind: f32| {
                let at = center + v(0., x, 0.) + toes * y + sole * depth;
                add(at, r, at, r, Pad, 0., sole, [i as f32, kind, x]);
            };
            pad(0., -1.05, 4.52, 2.65, 0.);
            for side in [-1., 1.] {
                pad(1.62 * side, -2.32, 4.70, 2.03, 0.);
                pad(1.47 * side, 3.22, 4.93, 1.49, 1.);
                pad(3.62 * side, 1.56, 4.03, 1.40, 2.);
            }
        }
        out.bones[i * 4..i * 4 + 4].copy_from_slice(&[root, knee, paw, foot].map(flat));
    }
    let mut tp = p.hip + p.tail_base;
    let mut el = p.tail_up;
    let mut sd = p.tail_side;
    out.bones[16] = flat(p.hip);
    out.bones[17] = flat(tp);
    out.tail_len = if bunny || bear { 2 } else { 20 };
    if bunny || bear {
        let n = p.hip + v(-hr * 0.95, 0., 4.);
        add(
            n,
            7. * s.tail,
            n + v(-1., 0., 1.),
            7. * s.tail,
            if bunny { White } else { Tail },
            1.,
            z,
            full,
        );
    } else {
        let seg = 60. * s.tail * (1. - p.tuck * 0.55) / 18.;
        let rad = |t: f32| {
            5.2 - 2.2 * t
                + (s.fluff - 1.) * 4.2 * (PI * (0.12 + t * 0.86).min(1.)).sin()
                + if t == 0. { 0.8 } else { 0. }
        };
        for i in 0..18 {
            let mut q = tp + v(-el.cos() * sd.cos(), el.cos() * sd.sin(), el.sin()) * seg;
            if !rolling {
                q.z = q.z.max(4.5)
            }
            let t = i as f32 / 18.;
            let end = (i + 1) as f32 / 18.;
            add(
                tp,
                rad(t),
                q,
                rad(end),
                Tail,
                if i == 0 { 7. } else { 1.5 },
                v(-1., 0., 0.),
                [t, end, 0.],
            );
            tp = q;
            out.bones[18 + i] = flat(q);
            let w = i as f32 / 17.;
            let share = 7. / 18. * (0.55 + 0.9 * w);
            el += p.tail_curl * 1.16 * share;
            sd += (p.tail_side_curl + p.tail_wave * (s.time * 3.2 - w * 3.4).sin()) * share
        }
    }

    if matches!(s.accessory, 1 | 2 | 4) {
        let n = mix(p.chest, p.head, 0.42);
        let neck_axis = (p.head - p.chest).unit();
        let fw = v(neck_axis.z + 0.001, 0., -neck_axis.x).unit();
        let r = 12.6 * s.chub.max(hs);
        let mut prev = n + fw * (r * 0.9);
        for i in 1..=10 {
            let a = i as f32 / 10. * TAU;
            let q = n + (fw * (a.cos() * 0.9) + v(0., 1., 0.) * a.sin()) * r;
            let width = if s.accessory == 4 { 4.3 } else { 2.6 };
            add(prev, width, q, width, Accessory, 0., z, full);
            prev = q;
        }
        let c = n + fw * (r + 2.5) - neck_axis;
        if s.accessory == 4 {
            let end = c + v(0., 8., 0.) - neck_axis * 12.;
            add(c, 4., end, 3.6, Accessory, 0., z, full);
            add(end, 3.7, end - neck_axis * 2., 3.7, White, 0., z, full);
        } else if s.accessory == 1 {
            add(
                c + fw * 1.5 - neck_axis * 4.,
                4.,
                c + fw * 1.5 - neck_axis * 5.,
                4.,
                White,
                0.,
                z,
                [0., 1., 1.],
            )
        } else {
            for y in [1., -1.] {
                add(
                    c + v(0., y, 0.),
                    1.6,
                    c + v(0., y * 8.5, 0.) + neck_axis * 0.5,
                    5.,
                    Accessory,
                    0.,
                    z,
                    full,
                )
            }
            add(c + fw * 2., 2.6, c + fw * 2., 2.5, White, 0., z, full)
        }
    } else if s.accessory == 3 {
        let tilt = (s.time * 2.).sin() * 2.;
        let mut prev = h(1., 12.5, 14.5);
        for i in 1..=10 {
            let a = i as f32 / 10. * TAU;
            let q = h(1. - 10. * a.sin(), 12.5 * a.cos(), 14.5);
            add(prev, 3.6, q, 3.6, White, 0., z, full);
            prev = q
        }
        add(
            h(0., 0., 17.),
            11.5,
            h(-5., 4., 33.),
            5.5,
            Accessory,
            0.,
            z,
            full,
        );
        add(
            h(-5., 4., 33.),
            5.5,
            h(-12., 14. + tilt, 34.),
            2.6,
            Accessory,
            1.,
            z,
            full,
        );
        add(
            h(-13., 18. + tilt, 30.),
            4.8,
            h(-13., 18. + tilt, 30.1),
            4.8,
            White,
            0.,
            z,
            full,
        )
    }
    out.count = count as i32;
    out.head = world(h(1.2, 0., 0.)).project().extend(19. * hs);
    out.forward = dir(f).extend(0.);
    out.left = dir(l).extend(0.);
    out.up = dir(u).extend(0.);
    out.pads = dir(v(0., 1., 0.)).extend(0.);
    out.ear = [
        out.head[0],
        flat(h(-4., 13., 38.))[1].max(flat(h(-4., -13., 38.))[1]),
    ];
    out.paw = flat(mix(p.fl, p.fr, ((p.fr.x - p.fl.x) / 12. + 0.5).clamp(0., 1.)) + v(5., 0., -4.));
    out.bones[36..41]
        .copy_from_slice(&[p.hip, mix(p.hip, p.chest, 0.5), p.chest, neck, p.head].map(flat));
    out.bones[41..47].copy_from_slice(
        &[
            p.head,
            h(-2., 9., 14.),
            h(-4., 13., 36.),
            p.head,
            h(-2., -9., 14.),
            h(-4., -13., 36.),
        ]
        .map(flat),
    );
}

#[cfg(test)]
mod scene_tests {
    use super::*;
    use crate::animation::{target, Params};
    use crate::behavior::Action::{self, *};

    fn model(action: Action, heading: f32, angle: f32, lift: f32, accessory: i32) -> Geometry {
        make_model(action, heading, angle, lift, accessory, 0, 1.)
    }
    fn make_model(
        action: Action,
        heading: f32,
        angle: f32,
        lift: f32,
        accessory: i32,
        toy: i32,
        t: f32,
    ) -> Geometry {
        let pose = target(Params {
            act: action,
            heading,
            roll_angle: angle,
            pad_lift: lift,
            t,
            time: t,
            phase: 0.,
            groom: 0,
            toy,
            batting: 0,
            wheel_dizzy_for: 0.,
            push: 0.,
            turn_rate: 0.,
            blink_at: 2.,
            twitch_at: 2.,
            skid: 0.,
            look_at: f32::NAN,
        });
        let mut g: Geometry = unsafe { std::mem::zeroed() };
        cat_rig(
            &pose,
            &Shape {
                animal: 0,
                accessory,
                grooming: 0,
                heading,
                time: 1.,
                chub: 1.,
                head: 1.,
                ears: 1.,
                tail: 1.,
                fluff: 1.,
            },
            &mut g,
        );
        g
    }

    #[test]
    fn all_four_soles_keep_their_pads() {
        for accessory in 0..4 {
            for (act, angle) in [
                (Idle, 0.),
                (Sit, 0.),
                (Lift, 0.),
                (Roll, PI / 2.),
                (Roll, PI),
            ] {
                let g = model(act, 0.7, angle, 0., accessory);
                assert!(g.count as usize <= g.parts.len());
                let parts = &g.parts[..g.count as usize];
                for id in 0..4 {
                    let pads = parts
                        .iter()
                        .filter(|p| p.info[0] == Pad as i32 as f32 && p.info[1] == id as f32);
                    assert_eq!(pads.clone().count(), 7);
                    assert_eq!(pads.filter(|p| p.info[2] > 0.).count(), 4);
                }
            }
        }
    }

    // Recolor just one material. A hidden surface must not affect a pixel.
    fn visible(g: &Geometry, parts: &[Capsule], material: Part) -> usize {
        let mut u = [[0.5f32; 4]; 20];
        u[0] = [2., 440., 0., 1.];
        u[1..5].copy_from_slice(&[g.head, g.forward, g.left, g.up]);
        u[16] = [0., 0., 0., 1.];
        u[18] = [0., 1., 0., 0.];
        let mut parts = parts.to_vec();
        let mut draw = |color: Vec4| {
            match material {
                Pad => u[14] = color,
                InnerEar => u[11] = color,
                ToyPart => {
                    for part in &mut parts {
                        if part.info[0] == ToyPart as i32 as f32 {
                            part.up = color;
                        }
                    }
                }
                _ => unreachable!(),
            }
            let mut pixels = vec![0u8; 480 * 440 * 4];
            assert!(crate::gpu::render_scene(480, 440, &u, &parts, &mut pixels) >= 0);
            pixels
        };
        let a = draw([1., 0., 0., 0.]);
        let b = draw([0., 1., 0., 0.]);
        a.chunks_exact(4)
            .zip(b.chunks_exact(4))
            .filter(|(x, y)| x[1].abs_diff(y[1]) > 40)
            .count()
    }
    #[test]
    fn pads_obey_occlusion() {
        let front = -PI / 2.;
        let cases = [
            (Idle, front, 0., 0.),
            (Sit, front, 0., 1.),
            (Sit, 0., 0., 1.),
            (Sit, -front, 0., 1.),
            (Roll, front, 0., 0.),
            (Roll, front, PI, 0.),
            (Lift, -0.36, 0., 0.),
        ];
        let counts = cases.map(|(act, heading, angle, lift)| {
            let g = model(act, heading, angle, lift, 0);
            visible(&g, &g.parts[..g.count as usize], Pad)
        });
        println!("pad pixels {counts:?}");
        assert!(counts[1] > 100 && counts[1] > counts[2] && counts[2] >= counts[3]);
        assert_eq!(counts[0], 0, "planted soles should be hidden");
        assert_eq!(counts[3], 0, "raised paw backs must hide the pads");
        assert!(counts[5] > counts[4]);
    }

    #[test]
    fn local_coat_colors_reach_every_region() {
        use crate::gpu::{render_with_coat, CoatPalette, COAT_KEYS};
        let mut seen = [false; COAT_KEYS.len()];
        for (action, heading, angle) in [
            (Sit, -PI / 2., 0.),
            (Idle, 0., 0.),
            (Idle, PI, 0.),
            (Roll, 0., PI),
            (Idle, PI / 2., 0.),
        ] {
            let g = model(action, heading, angle, 0., 0);
            let mut u = [[0.4; 4]; 20];
            u[0] = [1., 220., 0., 0.];
            u[1..5].copy_from_slice(&[g.head, g.forward, g.left, g.up]);
            u[16] = [1., 0., 0., 1.];
            u[17] = [0., -1., 0., 1.];
            u[18] = [0., 0.6, 0., 0.];
            let parts = &g.parts[..g.count as usize];
            let mut pixels = vec![0; 240 * 220 * 4];
            for (idx, hit) in seen.iter_mut().enumerate() {
                if *hit {
                    continue;
                }
                let mut coat = CoatPalette::default();
                coat[idx] = [1., 0., 0., 1.];
                assert!(render_with_coat(240, 220, &u, &coat, parts, &mut pixels) >= 0);
                *hit = pixels
                    .chunks_exact(4)
                    .filter(|px| px[2] > 180 && px[0] < 60)
                    .count()
                    > 4;
            }
        }
        for (key, hit) in COAT_KEYS.into_iter().zip(seen) {
            assert!(hit, "no visible area for {key}");
        }
    }

    #[test]
    fn iris_colors_follow_the_head() {
        check_eye_sides(false);
    }
    #[test]
    fn pupil_colors_follow_the_head() {
        check_eye_sides(true);
    }
    fn check_eye_sides(pupil: bool) {
        for (heading, roll) in [(-PI / 2., 0.), (-1.2, 0.), (-1.9, 0.), (PI / 2., PI)] {
            let g = model(if roll == 0. { Sit } else { Roll }, heading, roll, 0., 0);
            let mut u = [[0.45f32; 4]; 20];
            u[0] = [2., 440., 0., 1.];
            u[1..5].copy_from_slice(&[g.head, g.forward, g.left, g.up]);
            u[if pupil { 8 } else { 7 }] = [1., 0., 0., 1.];
            u[if pupil { 19 } else { 15 }] = [0., 0., 1., 1.];
            u[16] = [0., 0., 0., 1.];
            u[17] = [0., -1., 0., 1.];
            u[18] = [0., 0.5, 0., 0.];
            let mut pixels = vec![0u8; 480 * 440 * 4];
            assert!(
                crate::gpu::render_scene(480, 440, &u, &g.parts[..g.count as usize], &mut pixels)
                    >= 0
            );
            let mut hits = [0, 0];
            for (i, px) in pixels.chunks_exact(4).enumerate() {
                let side = if px[2] > 200 && px[0] < 40 {
                    0
                } else if px[0] > 200 && px[2] < 40 {
                    1
                } else {
                    continue;
                };
                let x = ((i % 480) as f32 + 0.5) / 2. - g.head[0];
                let y = (439.5 - (i / 480) as f32) / 2. - g.head[1];
                let z = (g.head[3] * g.head[3] - x * x - y * y).max(0.).sqrt();
                assert_eq!(
                    x * g.left[0] + y * g.left[1] + z * g.left[2] > 0.,
                    side == 0
                );
                hits[side] += 1;
            }
            assert!(hits.iter().all(|n| *n > 10), "{heading} {roll} {hits:?}");
        }
    }
    #[test]
    fn ear_lining_is_hidden_from_behind() {
        let counts = [-PI / 2., 0., PI / 2.].map(|heading| {
            let g = model(Sit, heading, 0., 1., 0);
            visible(&g, &g.parts[..g.count as usize], InnerEar)
        });
        println!("ear pixels {counts:?}");
        assert!(counts[0] > counts[1] && counts[1] > 0);
        assert_eq!(counts[2], 0);
    }
    #[test]
    fn toys_share_depth_with_the_cat() {
        for (toy, t) in [(3, 0.62), (4, 0.6), (5, 0.12), (5, 3.1)] {
            let counts = [-PI / 2., -0.4, PI / 2.].map(|heading| {
                let g = make_model(Play, heading, 0., 0., 0, toy, t);
                let mut scene = g.parts[..g.count as usize].to_vec();
                append_toy(&mut scene, toy, t, heading);
                let isolated = visible(&g, &scene[g.count as usize..], ToyPart);
                let combined = visible(&g, &scene, ToyPart);
                assert!(isolated > 0);
                (isolated, combined)
            });
            println!("toy {toy} at {t}: {counts:?}");
            if t < 1. {
                assert!(counts[0].1 > counts[2].1 && counts[2].1 < counts[2].0);
            } else {
                assert!(counts[1].1 > 0 && counts[1].1 < counts[1].0);
            }
        }
    }
    #[test]
    fn accessories_and_toys_fit_gpu_buffer() {
        for accessory in 0..=4 {
            let g = model(Play, 0., 0., 0., accessory);
            for toy in 3..=5 {
                let mut scene = g.parts[..g.count as usize].to_vec();
                for (slot, item) in [
                    ("hat", "crown"),
                    ("leftEar", "flower"),
                    ("rightEar", "flower"),
                    ("tail", "flower"),
                ] {
                    let count = scene.len();
                    append_wear(&mut scene, &g, slot, item, [255, 20, 50], 1.);
                    assert!(scene.len() > count);
                }
                append_toy(&mut scene, toy, 3.7, 0.);
                assert!(scene.len() <= 192 && scene.len() > g.count as usize);
            }
        }
    }
}
