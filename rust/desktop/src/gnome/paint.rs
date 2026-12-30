//! Composite the same egui meshes used by desktop overlays (including
//! yarn, paw effects, the lifting hand and custom pictures) without a window.
use eframe::egui::{
    self,
    epaint::{ImageData, Primitive, Vertex},
    Color32, TextureId,
};
use std::collections::HashMap;
#[derive(Default)]
pub struct Painter {
    textures: HashMap<TextureId, egui::ColorImage>,
}
impl Painter {
    pub fn draw(
        &mut self,
        ctx: &egui::Context,
        frame: egui::FullOutput,
        w: usize,
        h: usize,
    ) -> Vec<u8> {
        for (id, delta) in frame.textures_delta.set {
            let patch = match delta.image {
                ImageData::Color(im) => (*im).clone(),
                ImageData::Font(im) => egui::ColorImage {
                    size: im.size,
                    pixels: im.srgba_pixels(None).collect(),
                },
            };
            if let Some([x, y]) = delta.pos {
                if let Some(tex) = self.textures.get_mut(&id) {
                    let stride = tex.width();
                    for (row, src) in patch.pixels.chunks(patch.width()).enumerate() {
                        let i = (row + y) * stride + x;
                        tex.pixels[i..i + src.len()].copy_from_slice(src);
                    }
                }
            } else {
                self.textures.insert(id, patch);
            }
        }
        let mut canvas = vec![0; w * h * 4];
        for shape in ctx.tessellate(frame.shapes, frame.pixels_per_point) {
            let Primitive::Mesh(mesh) = shape.primitive else {
                continue;
            };
            let Some(tex) = self.textures.get(&mesh.texture_id) else {
                continue;
            };
            for tri in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[tri[i] as usize]);
                triangle(&mut canvas, w, h, tex, [a, b, c], shape.clip_rect);
            }
        }
        for id in frame.textures_delta.free {
            self.textures.remove(&id);
        }
        canvas
    }
}
fn triangle(
    dst: &mut [u8],
    w: usize,
    h: usize,
    tex: &egui::ColorImage,
    [a, b, c]: [Vertex; 3],
    clip: egui::Rect,
) {
    let bounds = egui::Rect::from_two_pos(a.pos, b.pos)
        .union(egui::Rect::from_pos(c.pos))
        .intersect(clip);
    let u = b.pos - a.pos;
    let v = c.pos - a.pos;
    let det = u.x * v.y - u.y * v.x;
    if det.abs() < 1e-6 {
        return;
    }
    let white = a.color == Color32::WHITE && b.color == a.color && c.color == a.color;
    let du = b.uv - a.uv;
    let dv = c.uv - a.uv;
    for y in bounds.min.y as usize..(bounds.max.y.ceil() as usize).min(h) {
        for x in bounds.min.x as usize..(bounds.max.x.ceil() as usize).min(w) {
            let d = egui::pos2(x as f32 + 0.5, y as f32 + 0.5) - a.pos;
            let i = (d.x * v.y - d.y * v.x) / det;
            let j = (d.y * u.x - d.x * u.y) / det;
            if i < 0. || j < 0. || i + j > 1. {
                continue;
            }
            let uv = a.uv + du * i + dv * j;
            let tx = ((uv.x * tex.width() as f32) as usize).min(tex.width() - 1);
            let ty = ((uv.y * tex.height() as f32) as usize).min(tex.height() - 1);
            let mut src = tex[(tx, ty)].to_array();
            if src[3] == 0 {
                continue;
            }
            if !white {
                for (k, p) in src.iter_mut().enumerate() {
                    let tint = a.color[k] as f32 * (1. - i - j)
                        + b.color[k] as f32 * i
                        + c.color[k] as f32 * j;
                    *p = (*p as f32 * tint / 255.) as u8;
                }
            }
            let offset = (y * w + x) * 4;
            let inv = 255 - src[3] as u16;
            for k in 0..4 {
                let old = dst[offset + k] as u16;
                dst[offset + k] = src[k].saturating_add(((old * inv + 127) / 255) as u8);
            }
        }
    }
}
