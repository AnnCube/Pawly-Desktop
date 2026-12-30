//! Anchors use the same projected 3D coordinates as the animated capsules.
use super::*;

fn point(a: Vec4) -> V3 {
    v(a[0], a[1], a[2])
}

pub fn append_wear(
    parts: &mut Vec<Capsule>,
    g: &Geometry,
    slot: &str,
    item: &str,
    color: [u8; 3],
    time: f32,
) {
    let base = &g.parts[..g.count as usize];
    let f = point(g.forward);
    let l = point(g.left);
    let u = point(g.up);
    let scale = g.head[3] / 19.;
    let h = |x, y, z| point(g.head) + (f * (x - 1.2) + l * y + u * z) * scale;
    let mut link = |a: V3, ra: f32, b: V3, rb: f32, col: [u8; 3]| {
        // Invert view projection for floor shadows.
        let floor = |p: V3| {
            v(
                p.x - 120.,
                (p.y - 58.) * 0.42 - p.z * 0.9075,
                (p.y - 58.) * 0.9075 + p.z * 0.42,
            )
            .shadow()
        };
        let [x, y] = floor(a);
        let [xx, yy] = floor(b);
        let [r, g, b8] = col.map(|v| v as f32 / 255.);
        parts.push(Capsule {
            a: a.extend(ra),
            b: b.extend(rb),
            shadow: [x, y, xx, yy],
            up: [r, g, b8, 0.],
            info: [ToyPart as i32 as f32, 0., 0., 0.],
        });
    };
    let cream = [255, 248, 225];
    let gold = [255, 181, 44];
    let pink = [255, 97, 132];
    let mut at = h(0., 0., 0.);
    let mut size = scale;
    let (mut across, mut up, mut front) = (l, u, f);
    if slot == "leftEar" || slot == "rightEar" {
        let side = if slot == "leftEar" { 1. } else { -1. };
        let Some(ear) = base
            .iter()
            .find(|p| p.info[0] == Ear as i32 as f32 && p.info[3] == side)
        else {
            return;
        };
        at = point(ear.b) + f * (ear.b[3] + 1.4) + l * (side * 2.5);
        size *= 0.84;
    } else if slot == "tail" {
        // Short tails are a single sphere, before any white neck trim.
        let tail = if g.tail_len == 2 {
            base.iter()
                .find(|p| p.info[0] == Tail as i32 as f32 || p.info[0] == White as i32 as f32)
        } else {
            base.iter()
                .rev()
                .find(|p| p.info[0] == Tail as i32 as f32 && p.info[1] <= 0.78)
        };
        let Some(tail) = tail else { return };
        // Orient the knot with the tail segment, independent of head turns.
        up = (point(tail.b) - point(tail.a)).unit();
        front = up.cross(point(g.pads)).unit();
        across = front.cross(up).unit();
        at = point(tail.a);
        size = 1.1;
        let r = tail.a[3] + 1.6;
        link(at, r, point(tail.b), r, color);
        at = at + front * r;
    }
    match item {
        "santa" => {
            let mut prev = h(1., 12.5, 14.5);
            for i in 1..=10 {
                let a = i as f32 * TAU / 10.;
                let q = h(1. - 10. * a.sin(), 12.5 * a.cos(), 14.5);
                link(prev, 3.6, q, 3.6, cream);
                prev = q;
            }
            let tilt = (time * 2.).sin() * 2.;
            link(h(0., 0., 17.), 11.5, h(-5., 4., 33.), 5.5, color);
            link(h(-5., 4., 33.), 5.5, h(-12., 14. + tilt, 34.), 2.6, color);
            let pom = h(-13., 18. + tilt, 30.);
            link(pom, 4.8, pom, 4.8, cream);
        }
        "crown" => {
            for i in 0..8 {
                let a = i as f32 * TAU / 8.;
                let rim = |a: f32| h(8. * a.cos(), 8. * a.sin(), 19.);
                let b = rim(a);
                link(b, 2.6 * size, rim(a + TAU / 8.), 2.6 * size, color);
                if i % 2 == 0 {
                    let tip = h(10. * a.cos(), 10. * a.sin(), 27.);
                    link(b, 3.8 * size, tip, 1.1 * size, color);
                    link(
                        tip,
                        1.8 * size,
                        tip,
                        1.8 * size,
                        if i == 0 { pink } else { cream },
                    );
                }
            }
        }
        "sprout" => {
            let top = h(0., (time * 3.).sin() * 1.6, 28.);
            link(h(0., 0., 16.), 1.6, top, 1.3, color);
            for side in [-1., 1.] {
                let mid = top + (l * (side * 5.) + u * 3.) * size;
                link(top, 1.2, mid, 3.6 * size, color);
                link(
                    mid,
                    3.6 * size,
                    mid + (l * (side * 5.) + u * 2.) * size,
                    0.6,
                    color,
                );
            }
        }
        "beret" => {
            for i in 0..10 {
                let edge = |a: f32| h(8. * a.cos(), 3. + 8. * a.sin(), 19. - 2.3 * a.sin());
                let a = i as f32 * TAU / 10.;
                link(edge(a), 4. * size, edge(a + TAU / 10.), 4. * size, color);
            }
            link(h(0., 3., 19.), 7. * size, h(0., 3., 20.), 7. * size, color);
            link(h(0., 3., 25.), 1.8, h(0., 4., 28.), 1.5, color);
        }
        "ribbon" => {
            for side in [-1., 1.] {
                let edge = at + (across * (side * 5.3) + up * (side * 1.6)) * size;
                link(at, 1.7 * size, edge, 3.9 * size, color);
                link(
                    at,
                    1.9 * size,
                    at + (across * (side * 3.) - up * 6.) * size,
                    1.4 * size,
                    color,
                );
            }
            let knot = at + front * 2.;
            link(knot, 2.3 * size, knot, 2.3 * size, cream);
        }
        "flower" => {
            for i in 0..5 {
                let a = i as f32 * TAU / 5.;
                link(
                    at,
                    1.6 * size,
                    at + (across * a.sin() + up * a.cos()) * (4.6 * size),
                    3. * size,
                    color,
                );
            }
            let center = at + front * (2. * size);
            link(center, 2.8 * size, center, 2.8 * size, gold);
        }
        "heart" => {
            for side in [-1., 1.] {
                link(
                    at - up * (5. * size),
                    1. * size,
                    at + (across * (side * 3.) + up * 2.) * size,
                    4.2 * size,
                    color,
                );
            }
        }
        _ => {}
    }
}
