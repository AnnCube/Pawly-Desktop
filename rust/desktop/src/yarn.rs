//! A ball of wound yarn in world coordinates (+Y up, +Z toward the viewer).
//! The small desktop layer needs CPU pixels. Project the tubes into a depth
//! buffer here so all platforms can use the same model without GPU readback.
use cat_engine::animation::{v, V3};
use eframe::egui::{self, Color32, ColorImage};
use std::{f32::consts::TAU, sync::OnceLock};

fn dot(a: V3, b: V3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
fn cross(a: V3, b: V3) -> V3 {
    v(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
fn unit(a: V3) -> V3 {
    a * (1. / dot(a, a).sqrt())
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rotation([f32; 4]);
impl Default for Rotation {
    fn default() -> Self {
        Self([0., 0., 0., 1.])
    }
}
impl Rotation {
    // dx and dy are displacement divided by the rolling radius.
    pub fn roll(&mut self, dx: f32, dy: f32) {
        let angle = dx.hypot(dy);
        if angle < 1e-6 {
            return;
        }
        let (s, c) = (angle * 0.5).sin_cos();
        let axis = v(-dy, dx, 0.) * (s / angle);
        let [x, y, z, w] = self.0;
        let prev = v(x, y, z);
        let p = prev * c + axis * w + cross(axis, prev);
        let t = c * w - dot(axis, prev);
        let norm = (dot(p, p) + t * t).sqrt();
        self.0 = [p.x / norm, p.y / norm, p.z / norm, t / norm];
    }
    fn transform(self, p: V3) -> V3 {
        let [x, y, z, w] = self.0;
        let a = v(x, y, z);
        let t = cross(a, p) * 2.;
        p + t * w + cross(a, t)
    }
}

struct Strand {
    path: Vec<V3>,
    color: f32,
}
fn model() -> &'static [Strand] {
    static STRANDS: OnceLock<Vec<Strand>> = OnceLock::new();
    STRANDS.get_or_init(|| {
        let mut strands = Vec::new();
        // Overlapping helical windings, each wound around a different axis.
        for (layer, (axis, offset, count)) in [
            (v(0.1, 0.98, 0.15), 0., 8),
            (v(0.91, 0.22, -0.43), 0., 7),
            (v(-0.47, 0.8, 0.5), 0.05, 6),
            (v(0.62, 0.67, 0.41), -0.06, 5),
            (v(-0.89, 0.42, 0.31), 0.03, 4),
        ]
        .into_iter()
        .enumerate()
        {
            let axis = unit(axis);
            let a = unit(cross(axis, v(0., 0., 1.)));
            let b = cross(axis, a);
            let mut path = Vec::new();
            for i in 0..=count * 56 {
                let turn = i as f32 / 56.;
                let angle = turn * TAU;
                let h = (turn - count as f32 / 2.) * 0.175 + offset;
                let radial = a * angle.cos() + b * angle.sin();
                let dir = radial * (1. - h * h).sqrt() + axis * h;
                let tuck = (turn.min(count as f32 - turn) * 3.).min(1.);
                let radius =
                    0.85 + 0.021 * layer as f32 + 0.006 * (angle * 3.).sin() - 0.16 * (1. - tuck);
                path.push(dir * radius)
            }
            strands.push(Strand {
                path,
                color: [0.87, 0.93, 1.04, 0.96, 1.08][layer],
            })
        }
        strands
    })
}

struct Raster {
    n: usize,
    scale: f32,
    depth: Vec<f32>,
    pixels: Vec<Color32>,
}
impl Raster {
    fn tube(&mut self, from: V3, to: V3, r: f32, tint: f32, tail: bool) {
        let scale = self.scale;
        let center = self.n as f32 * 0.5 - 0.5;
        let project = |p: V3| v(center + p.x * scale, center - p.y * scale, p.z * scale);
        let a = project(from);
        let b = project(to);
        let d = b - a;
        let inv = 1. / (d.x * d.x + d.y * d.y).max(1e-6);
        let radius = r * scale;
        let tilt = d.z * (inv / dot(d, d).max(1e-6)).sqrt();
        let inv_r = radius.recip();
        let lo = |x: f32, y: f32| (x.min(y) - radius).ceil().max(0.) as usize;
        let hi = |x: f32, y: f32| ((x.max(y) + radius).floor() as usize).min(self.n - 1);
        for y in lo(a.y, b.y)..=hi(a.y, b.y) {
            for x in lo(a.x, b.x)..=hi(a.x, b.x) {
                let qx = x as f32 - a.x;
                let qy = y as f32 - a.y;
                // Intersect an orthographic sight ray with the swept sphere.
                // Correct for depth slope before clamping to the round ends.
                let foot = (qx * d.x + qy * d.y) * inv;
                let dx = qx - foot * d.x;
                let dy = qy - foot * d.y;
                let h2 = radius * radius - dx * dx - dy * dy;
                if h2 < 0. {
                    continue;
                }
                let u = (foot + h2.sqrt() * tilt).clamp(0., 1.);
                let nx = (qx - u * d.x) * inv_r;
                let ny = (qy - u * d.y) * inv_r;
                let nz2 = 1. - nx * nx - ny * ny;
                if nz2 < 0. {
                    continue;
                }
                let nz = nz2.sqrt();
                let z = a.z + u * d.z + nz * radius;
                let k = y * self.n + x;
                if self.depth[k] >= z {
                    continue;
                }
                self.depth[k] = z;
                // Keep the light stationary as the winding moves beneath it.
                let body = if tail {
                    0.38
                } else {
                    ((center - x as f32) * 0.42 + (center - y as f32) * 0.65 + z * 0.61) / scale
                };
                let strand = -0.44 * nx - 0.58 * ny + 0.68 * nz;
                let light = (0.38 + 0.38 * body + 0.31 * strand + 0.19 * nz) * tint;
                self.pixels[k] = Color32::from_rgb(
                    (88. + 168. * light) as u8,
                    (8. + 63. * light + 140. * (light - 0.89).max(0.)) as u8,
                    (36. + 78. * light + 115. * (light - 0.89).max(0.)) as u8,
                );
            }
        }
    }
}

pub fn render(rotation: Rotation, side: usize) -> ColorImage {
    let samples = if side <= 80 { 3 } else { 2 };
    let n = side * samples;
    let scale = n as f32 * 17. / 66.;
    let mut raster = Raster {
        n,
        scale,
        depth: vec![f32::NEG_INFINITY; n * n],
        pixels: vec![Color32::TRANSPARENT; n * n],
    };
    raster.tube(v(0., 0., 0.), v(0., 0., 0.), 0.858, 0.64, false);
    for strand in model() {
        let mut a = rotation.transform(strand.path[0]);
        for &pt in &strand.path[1..] {
            let b = rotation.transform(pt);
            if a.z.max(b.z) > -0.1 {
                raster.tube(a, b, 0.091, strand.color, false)
            }
            a = b;
        }
    }
    // A short loose end rests on the desktop instead of spinning like a propeller.
    let bend = rotation.transform(v(1., 0., 0.)).y * 0.09;
    let end = |t: f32| {
        v(
            0.48 + 1.23 * t,
            -0.76 - 0.16 * (t * TAU).sin() - t * 0.12 + bend * t,
            -0.18,
        )
    };
    for i in 0..24 {
        raster.tube(
            end(i as f32 / 24.),
            end((i + 1) as f32 / 24.),
            0.075,
            1.,
            true,
        )
    }
    // A narrow light rim keeps the thread legible against dark wallpaper.
    let rim = (scale * 0.068).round().max(1.) as usize;
    for y in rim..n - rim {
        for x in rim..n - rim {
            let k = y * n + x;
            if raster.depth[k].is_finite() {
                continue;
            }
            if [k - rim, k + rim, k - rim * n, k + rim * n]
                .iter()
                .any(|&i| raster.depth[i].is_finite())
            {
                raster.pixels[k] = Color32::from_rgb(255, 240, 230);
            }
        }
    }
    let mut image = ColorImage::new([side, side], Color32::TRANSPARENT);
    for (i, p) in image.pixels.iter_mut().enumerate() {
        let first = (i / side * n + i % side) * samples;
        let mut total = [0u32; 4];
        for y in 0..samples {
            for x in 0..samples {
                let px = raster.pixels[first + y * n + x].to_array();
                for c in 0..4 {
                    total[c] += px[c] as u32
                }
            }
        }
        let [r, g, b, a] = total.map(|c| (c / (samples * samples) as u32) as u8);
        *p = Color32::from_rgba_premultiplied(r, g, b, a);
    }
    image
}

#[derive(Default)]
pub struct View {
    state: Option<(Rotation, usize)>,
    texture: Option<egui::TextureHandle>,
}
impl View {
    pub fn update(&mut self, ctx: &egui::Context, rot: Rotation, n: usize) -> &egui::TextureHandle {
        if self.state != Some((rot, n)) {
            let frame = render(rot, n);
            if let Some(t) = &mut self.texture {
                t.set(frame, Default::default())
            } else {
                self.texture = Some(ctx.load_texture("wound yarn", frame, Default::default()))
            }
            self.state = Some((rot, n));
        }
        self.texture.as_ref().unwrap()
    }
}

/// Native cursor and tray APIs require a static bitmap. Sample the same model
/// as the toy, retaining the ball center as the click hotspot.
pub fn icon(side: usize) -> image::RgbaImage {
    let im = render(Rotation::default(), side);
    image::RgbaImage::from_fn(side as _, side as _, |x, y| {
        image::Rgba(im.pixels[y as usize * side + x as usize].to_srgba_unmultiplied())
    })
}
