//! The black hole: drawn live with additive meshes, so it scales from the 44 px emblem to the full-window opening.
//! Disc colour is the app's accent (white with a blue cast). Nothing here is a bitmap.
use eframe::egui::{self, epaint::Mesh, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::{PI, TAU};

/// Light that adds to what is underneath (premultiplied colour with zero alpha).
fn glow(c: Color32, v: f32) -> Color32 {
    let v = v.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied((c.r() as f32 * v) as u8, (c.g() as f32 * v) as u8, (c.b() as f32 * v) as u8, 0)
}

fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E3779B1) ^ 0x85EBCA6B;
    x ^= x >> 15; x = x.wrapping_mul(0x2C1B3C6D); x ^= x >> 12; x = x.wrapping_mul(0x297A2D39); x ^= x >> 15;
    (x & 0xFFFFFF) as f32 / 16777216.0
}

/// A band between two radii, squashed vertically by `squash`, from angle a0 to a1. `col(angle, u)` gives the light at
/// each vertex, u = 0 on the inner edge and 1 on the outer.
fn band(mesh: &mut Mesh, c: Pos2, r0: f32, r1: f32, squash: f32, a0: f32, a1: f32, seg: usize, rad: usize, col: &dyn Fn(f32, f32) -> Color32) {
    let base = mesh.vertices.len() as u32;
    for k in 0..=seg {
        let a = a0 + (a1 - a0) * k as f32 / seg as f32;
        let (s, co) = a.sin_cos();
        for j in 0..=rad {
            let u = j as f32 / rad as f32;
            let r = r0 + (r1 - r0) * u;
            mesh.colored_vertex(Pos2::new(c.x + co * r, c.y + s * r * squash), col(a, u));
        }
    }
    let row = rad as u32 + 1;
    for k in 0..seg as u32 {
        for j in 0..rad as u32 {
            let (p, q) = (base + k * row + j, base + (k + 1) * row + j);
            mesh.add_triangle(p, q, p + 1);
            mesh.add_triangle(q, q + 1, p + 1);
        }
    }
}

pub const DISC: Color32 = Color32::from_rgb(214, 229, 255);
pub const HALO: Color32 = Color32::from_rgb(70, 130, 255);

/// Draws the hole at `c` with shadow radius `r`. `t` is time in seconds (the disc turns), `power` 0..1 is how lit the
/// disc is. `detail` trades mesh density for speed: 1.0 for the opening, less for the small emblem.
pub fn draw(p: &Painter, c: Pos2, r: f32, t: f32, power: f32, detail: f32) { draw_faded(p, c, r, t, power, detail, 1.0); }

/// As `draw`, with the shadow itself faded by `shadow` (the opening uses it to let the app show through at the end).
pub fn draw_faded(p: &Painter, c: Pos2, r: f32, t: f32, power: f32, detail: f32, shadow: f32) {
    if r < 1.0 { return; }
    let seg = ((96.0 * detail) as usize).max(24);
    let squash = 0.23;
    let (inner, outer) = (r * 1.28, r * 3.3);
    let spin = t * 0.55;
    // light along the disc: bright inner edge, streaks that turn with the disc, approaching side (left) brighter
    let disc = |a: f32, u: f32| {
        let edge = (u * 9.0).min(1.0) * (1.0 - u).powf(1.25);
        let streak = 0.72 + 0.28 * (a * 3.0 - spin * 2.0 + u * 9.0).sin() * (a * 7.0 + spin * 3.1 - u * 5.0).cos();
        let doppler = 1.0 - 0.42 * a.cos();
        glow(DISC, power * edge * streak * doppler * 1.5)
    };
    let mut m = Mesh::default();
    // wide soft halo
    band(&mut m, c, r * 0.9, r * 3.6, 1.0, 0.0, TAU, seg, 4, &|_, u| glow(HALO, power * 0.16 * (1.0 - u).powf(2.2)));
    // far half of the disc, behind the hole
    band(&mut m, c, inner, outer, squash, PI, TAU, seg / 2, 6, &disc);
    p.add(Shape::mesh(m));

    // light from behind the hole, bent over the top and under the bottom of it
    let mut m = Mesh::default();
    band(&mut m, c, r * 0.985, r * 1.95, 1.0, 0.0, TAU, seg, 8, &|a, u| {
        let s = a.sin();
        let lobe = if s < 0.0 { 0.45 + 0.85 * (-s).powf(0.55) } else { 0.30 + 0.45 * s.powf(0.8) };
        let fall = (u * 12.0).min(1.0) * (1.0 - u).powf(2.1);
        let doppler = 1.0 - 0.30 * a.cos();
        let ripple = 0.85 + 0.15 * (a * 5.0 + spin * 1.7).sin();
        glow(DISC, power * lobe * fall * doppler * ripple * 1.35)
    });
    p.add(Shape::mesh(m));

    // the shadow and the photon ring around it
    p.circle_filled(c, r, Color32::from_black_alpha((shadow.clamp(0.0, 1.0) * 255.0) as u8));
    p.circle_stroke(c, r * 1.005, Stroke::new((r * 0.035).clamp(0.8, 3.0), glow(DISC, power * 0.95)));
    p.circle_stroke(c, r * 1.06, Stroke::new((r * 0.02).clamp(0.5, 2.0), glow(DISC, power * 0.35)));

    // near half of the disc, in front of the hole
    let mut m = Mesh::default();
    band(&mut m, c, inner, outer, squash, 0.0, PI, seg / 2, 6, &disc);
    p.add(Shape::mesh(m));
}

/// Fixed stars over `rect`; `seed` keeps separate fields apart, `alpha` scales them.
pub fn stars(p: &Painter, rect: Rect, count: u32, seed: u32, t: f32, alpha: f32) {
    for i in 0..count {
        let n = seed.wrapping_mul(7919).wrapping_add(i * 3);
        let pos = Pos2::new(rect.left() + hash(n) * rect.width(), rect.top() + hash(n + 1) * rect.height());
        let size = 0.5 + hash(n + 2) * 0.9;
        let twinkle = 0.65 + 0.35 * (t * (0.4 + hash(n + 5)) + hash(n + 7) * TAU).sin();
        p.circle_filled(pos, size, glow(DISC, alpha * twinkle * (0.25 + hash(n + 9) * 0.55)));
    }
}

/// Length of the opening in seconds.
pub const INTRO_SECS: f32 = 3.3;

fn ease_out(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); 1.0 - (1.0 - x).powi(3) }
fn ease_in(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * x }
fn ramp(t: f32, a: f32, b: f32) -> f32 { ((t - a) / (b - a)).clamp(0.0, 1.0) }

/// The opening, painted over the whole window on top of the app. Returns how much of the app shows through (0..1).
/// Matter spirals in, the disc lights, the name appears, then the view falls through the horizon into the app.
pub fn intro(p: &Painter, full: Rect, t: f32) -> f32 {
    let reveal = ramp(t, 2.75, INTRO_SECS);
    let cover = 1.0 - ease_out(reveal);
    if cover <= 0.001 { return 1.0; }
    p.rect_filled(full, 0.0, Color32::from_black_alpha((cover * 255.0) as u8));
    let c = Pos2::new(full.center().x, full.center().y - full.height() * 0.04);
    let base = (full.height().min(full.width()) * 0.085).max(30.0);
    let fall = ease_in(ramp(t, 2.15, 2.8));
    let r = base * (0.55 + 0.45 * ease_out(ramp(t, 0.15, 1.3))) * (1.0 + fall * (full.width().max(full.height()) / base) * 1.25);
    let power = ease_out(ramp(t, 0.35, 1.5)) * (1.0 - ramp(t, 2.55, 2.85)) * cover.max(0.0001).powf(0.3);
    stars(p, full, 240, 11, t, ramp(t, 0.0, 0.5) * (1.0 - fall) * cover);

    // matter falling in: each grain spirals inward and leaves a short trail
    let infall = ramp(t, 0.0, 1.7);
    if infall < 1.0 {
        for i in 0..150u32 {
            let start = hash(i * 13 + 1) * 0.55;
            let life = ramp(infall, start, start + 0.45);
            if life <= 0.0 || life >= 1.0 { continue; }
            let r0 = base * (4.0 + hash(i * 13 + 2) * 7.0);
            let a0 = hash(i * 13 + 3) * TAU;
            let mut prev: Option<Pos2> = None;
            for s in 0..16 {
                let l = (life - s as f32 * 0.008).max(0.0);
                let rr = r0 * (1.0 - ease_in(l)).max(0.0) + base * 1.25;
                let a = a0 + l * l * 7.5;
                let pos = Pos2::new(c.x + a.cos() * rr, c.y + a.sin() * rr * (0.23 + 0.77 * (1.0 - l).powi(2)));
                let v = (1.0 - s as f32 / 16.0).powi(2) * (l * 4.0).min(1.0) * (1.0 - l).powf(0.5) * 0.9;
                if let Some(q) = prev { p.line_segment([q, pos], Stroke::new(1.3_f32, glow(DISC, v))); }
                prev = Some(pos);
            }
        }
    }
    draw_faded(p, c, r, t * 1.6 + 2.0, power, 1.0, cover);

    // the name, letter-spaced, under the hole
    let name = ramp(t, 1.15, 1.75) * (1.0 - ramp(t, 2.1, 2.45));
    if name > 0.01 {
        let font = egui::FontId::new(15.0, egui::FontFamily::Name("semi".into()));
        let text = "E V E N T   H O R I Z O N";
        let col = Color32::from_rgba_unmultiplied(DISC.r(), DISC.g(), DISC.b(), (name * 235.0) as u8);
        p.text(Pos2::new(c.x, c.y + base * 3.5), egui::Align2::CENTER_CENTER, text, font, col);
    }
    ease_out(reveal)
}

/// The small emblem in the sidebar. `busy` spins it up while the engine is working.
pub fn emblem(p: &Painter, c: Pos2, r: f32, t: f32, busy: bool) {
    let clip = Rect::from_center_size(c, Vec2::splat(r * 8.0));
    let p = p.with_clip_rect(clip.intersect(p.clip_rect()));
    draw(&p, c, r, if busy { t * 5.0 } else { t * 0.6 }, if busy { 1.0 } else { 0.9 }, 0.5);
}
