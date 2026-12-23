//! The black hole: drawn live with additive meshes, so it scales from the 44 px emblem to the full-window opening.
use eframe::egui::{self, epaint::Mesh, Color32, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::{PI, TAU};

pub fn glow_of(c: Color32, v: f32) -> Color32 { glow(c, v) }
fn glow(c: Color32, v: f32) -> Color32 {
    let v = v.clamp(0.0, 1.0);
    Color32::from_rgba_premultiplied((c.r() as f32 * v) as u8, (c.g() as f32 * v) as u8, (c.b() as f32 * v) as u8, 0)
}

pub fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E3779B1) ^ 0x85EBCA6B;
    x ^= x >> 15; x = x.wrapping_mul(0x2C1B3C6D); x ^= x >> 12; x = x.wrapping_mul(0x297A2D39); x ^= x >> 15;
    (x & 0xFFFFFF) as f32 / 16777216.0
}

pub fn band(mesh: &mut Mesh, c: Pos2, r0: f32, r1: f32, squash: f32, a0: f32, a1: f32, seg: usize, rad: usize, col: &dyn Fn(f32, f32) -> Color32) {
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

const CELLS: usize = 64;
fn grain() -> &'static [f32; CELLS * CELLS] {
    static G: std::sync::OnceLock<Box<[f32; CELLS * CELLS]>> = std::sync::OnceLock::new();
    G.get_or_init(|| { let mut g = Box::new([0.0; CELLS * CELLS]); for (i, v) in g.iter_mut().enumerate() { *v = hash(i as u32 * 7 + 5); } g })
}
/// Smooth noise that repeats every `lap` cells along x, so going once round the disc has no seam.
fn noise(x: f32, y: f32, lap: i32) -> f32 {
    let g = grain();
    let (xf, yf) = (x.floor(), y.floor());
    let (mut u, mut v) = (x - xf, y - yf);
    u = u * u * (3.0 - 2.0 * u); v = v * v * (3.0 - 2.0 * v);
    let x0 = (xf as i32).rem_euclid(lap) as usize;
    let y0 = (yf as i32).rem_euclid(CELLS as i32) as usize;
    let (x1, y1) = ((x0 + 1) % lap as usize, (y0 + 1) % CELLS);
    let top = g[y0 * CELLS + x0] * (1.0 - u) + g[y0 * CELLS + x1] * u;
    let low = g[y1 * CELLS + x0] * (1.0 - u) + g[y1 * CELLS + x1] * u;
    top * (1.0 - v) + low * v
}

/// How bright the gas is at angle `a`, `q` of the way from the inner to the outer edge. The inside runs round faster
/// than the outside; left alone that winds the streaks up tighter for ever, so two copies take turns starting afresh.
fn gas(a: f32, q: f32, t: f32) -> f32 {
    const LAP: f32 = 16.0;
    let speed = (1.0 + 2.0 * q).powf(-1.5) * 0.9;
    let turn = (a + TAU) / TAU;
    let mut sum = 0.0;
    for k in 0..2 {
        let at = t / LAP + k as f32 * 0.5;
        let f = at.fract();
        let round = turn - speed * (f - 0.5) * LAP / TAU - t * 0.035;
        let seed = at.floor() * 11.3 + k as f32 * 29.0;
        let broad = noise(round * 4.0, q * 5.0 + seed, 4);
        let mid = noise(round * 8.0 + q * 3.0, q * 17.0 + seed * 1.7, 8);
        let fine = noise(round * 16.0 - q * 4.0, q * 46.0 + seed * 2.3, 16);
        let v = broad * 0.40 + mid * 0.36 + fine * 0.24;
        sum += v * (1.0 - (2.0 * f - 1.0).abs());
    }
    let v = ((sum - 0.26) * 2.05).clamp(0.0, 1.0);
    0.10 + 1.25 * v * v
}

pub fn draw(p: &Painter, c: Pos2, r: f32, t: f32, power: f32, detail: f32) { draw_faded(p, c, r, t, power, detail, 1.0); }

pub fn draw_faded(p: &Painter, c: Pos2, r: f32, t: f32, power: f32, detail: f32, shadow: f32) {
    if r < 1.0 { return; }
    let round = ((r * 3.0 * detail) as usize).clamp(48, 280);
    let across = ((r * 0.62 * detail) as usize).clamp(8, 52);
    let squash = 0.23;
    let (inner, outer) = (r * 1.32, r * 3.45);
    let spin = t * 1.4;
    // the side turning towards you is brighter than the side turning away
    let beam = |a: f32| 1.0 - 0.45 * a.cos();
    let hot = |v: f32, q: f32| {
        let w = (1.0 - q).powi(2);
        glow(Color32::from_rgb((206.0 + 44.0 * w) as u8, (223.0 + 28.0 * w) as u8, 255), v)
    };
    let disc = |a: f32, u: f32| {
        let edge = (u * 14.0).min(1.0) * (1.0 - u).powf(1.15) * (0.80 + 0.45 * (-u * 6.0).exp());
        hot(power * edge * gas(a, u, spin) * beam(a) * 1.55, u)
    };
    let mut m = Mesh::default();
    band(&mut m, c, r * 0.9, r * 4.4, 1.0, 0.0, TAU, round / 2, 8, &|_, u| glow(HALO, power * 0.13 * (1.0 - u).powf(2.6)));
    band(&mut m, c, inner * 0.92, outer * 1.12, squash * 1.5, 0.0, TAU, round / 2, 6, &|a, u| glow(HALO, power * 0.11 * beam(a) * (u * 5.0).min(1.0) * (1.0 - u).powf(1.6)));
    p.add(Shape::mesh(m));

    // starlight from behind the hole, bent into short arcs round it
    if r >= 24.0 {
        for i in 0..11u32 {
            let rr = r * (1.55 + hash(i * 17 + 3) * 1.35);
            let a0 = hash(i * 17 + 5) * TAU + t * 0.010;
            let long = (0.22 + 0.30 * hash(i * 17 + 7)) * r / rr;
            let v = power * (0.07 + 0.13 * hash(i * 17 + 9)) * (0.75 + 0.25 * (t * 0.8 + i as f32 * 1.7).sin());
            let at = |x: f32| Pos2::new(c.x + (a0 + long * x).cos() * rr, c.y + (a0 + long * x).sin() * rr);
            for s in 0..12 {
                let (x, y) = (s as f32 / 12.0, (s + 1) as f32 / 12.0);
                p.line_segment([at(x), at(y)], Stroke::new(0.9_f32, glow(DISC, v * (1.0 - (x + y - 1.0).powi(2)))));
            }
        }
    }

    let mut m = Mesh::default();
    band(&mut m, c, inner, outer, squash, PI, TAU, round / 2, across, &disc);
    // the far side of the disc, lifted over the top by the hole's pull, and a thinner slice of its underside below
    band(&mut m, c, r * 0.985, r * 2.05, 1.0, 0.0, TAU, round, across * 2 / 3, &|a, u| {
        let s = -a.sin();
        let lobe = if s > 0.0 { 0.30 + 0.66 * s.powf(0.7) } else { 0.30 + 0.28 * (-s).powf(0.8) };
        let reach = if s > 0.0 { 1.0 } else { 0.62 };
        let u = (u / (reach + (1.0 - reach) * (1.0 - s.abs()))).min(1.0);
        let fall = (u * 16.0).min(1.0) * (1.0 - u).powf(1.9);
        let soft = 0.42 * (1.0 - u).powi(2);
        hot(power * lobe * fall * (gas(a + 1.3, u * 0.85, spin) * 1.12 + soft) * (1.0 - 0.30 * a.cos()) * 1.35, u)
    });
    p.add(Shape::mesh(m));

    p.circle_filled(c, r, Color32::from_black_alpha((shadow.clamp(0.0, 1.0) * 255.0) as u8));

    // light that has gone round the hole: a sharp ring, a fainter one outside it, both brighter on the near-turning side
    let mut m = Mesh::default();
    let w = (r * 0.030).clamp(0.8, 3.2);
    let shimmer = |a: f32| 0.86 + 0.14 * noise((a + TAU) / TAU * 16.0 - t * 0.5, 3.0, 16);
    band(&mut m, c, r * 1.004 - w, r * 1.004 + w, 1.0, 0.0, TAU, round, 4, &|a, u| glow(Color32::from_rgb(240, 246, 255), power * (1.0 - (2.0 * u - 1.0).abs()).powf(0.7) * (1.0 - 0.22 * a.cos()) * shimmer(a)));
    band(&mut m, c, r * 1.075 - w * 0.6, r * 1.075 + w * 0.6, 1.0, 0.0, TAU, round, 2, &|a, u| glow(DISC, power * 0.42 * (1.0 - (2.0 * u - 1.0).abs()) * (1.0 - 0.35 * a.cos())));
    p.add(Shape::mesh(m));

    let mut m = Mesh::default();
    band(&mut m, c, inner, outer, squash, 0.0, PI, round / 2, across, &disc);
    p.add(Shape::mesh(m));

    // sparks riding the disc
    if r >= 24.0 {
        for i in 0..18u32 {
            let q = 0.05 + hash(i * 19 + 2) * 0.75;
            let a = hash(i * 19 + 4) * TAU + spin * (1.0 + 2.0 * q).powf(-1.5) * 0.9;
            let rr = inner + (outer - inner) * q;
            let pos = Pos2::new(c.x + a.cos() * rr, c.y + a.sin() * rr * squash);
            if (pos.x - c.x).abs() < r * 1.05 { continue; }
            let v = power * (1.0 - q) * beam(a) * (0.25 + 0.45 * hash(i * 19 + 6)) * (0.7 + 0.3 * (t * 1.3 + i as f32).sin());
            p.circle_filled(pos, (r * 0.024).clamp(0.9, 2.2), glow(DISC, v * 0.35));
            p.circle_filled(pos, (r * 0.010).clamp(0.4, 1.0), glow(Color32::WHITE, v));
        }
    }
}

pub fn stars(p: &Painter, rect: Rect, count: u32, seed: u32, t: f32, alpha: f32) {
    for i in 0..count {
        let n = seed.wrapping_mul(7919).wrapping_add(i * 3);
        let pos = Pos2::new(rect.left() + hash(n) * rect.width(), rect.top() + hash(n + 1) * rect.height());
        let size = 0.5 + hash(n + 2) * 0.9;
        let twinkle = 0.65 + 0.35 * (t * (0.4 + hash(n + 5)) + hash(n + 7) * TAU).sin();
        p.circle_filled(pos, size, glow(DISC, alpha * twinkle * (0.25 + hash(n + 9) * 0.55)));
    }
}

pub const INTRO_SECS: f32 = 3.3;

pub fn ease_out(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); 1.0 - (1.0 - x).powi(3) }
pub fn ease_in(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * x }
pub fn ramp(t: f32, a: f32, b: f32) -> f32 { ((t - a) / (b - a)).clamp(0.0, 1.0) }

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

    let name = ramp(t, 1.15, 1.75) * (1.0 - ramp(t, 2.1, 2.45));
    if name > 0.01 {
        let font = egui::FontId::new(15.0, egui::FontFamily::Name("semi".into()));
        let text = "E V E N T   H O R I Z O N";
        let col = Color32::from_rgba_unmultiplied(DISC.r(), DISC.g(), DISC.b(), (name * 235.0) as u8);
        p.text(Pos2::new(c.x, c.y + base * 3.5), egui::Align2::CENTER_CENTER, text, font, col);
    }
    ease_out(reveal)
}
