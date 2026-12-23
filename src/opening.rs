//! The opening: the camera swings in over the disc, falls through the horizon and comes out into the app. Every pixel
//! follows its own ray of light round the hole, on the graphics card. Where that will not run, the drawn one plays.
use crate::blackhole::{band, ease_in, ease_out, glow_of, hash, ramp, DISC};
use eframe::egui::{self, epaint::Mesh, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use eframe::glow::{self, HasContext};
use eframe::egui_glow;
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, Mutex};

pub const END: f32 = 4.75;
/// Inside the horizon: nothing of the scene is left on screen, and nothing of the app yet.
const TRIES: &str = "opening-tries.txt";
pub const DARK: f32 = 3.45;
const FALL: f32 = 2.15;

const VERT: &str = "
out vec2 uv;
void main() { vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)); uv = p; gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0); }";

const RAY: &str = "
in vec2 uv; out vec4 color;
uniform vec3 cam, right, up, fwd; uniform vec2 lens; uniform float time, reach, power, sky;
const float IN = 2.7, OUT = 12.5;
float h21(vec2 p) { vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973)); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float h31(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
vec3 h33(vec3 p) { p = fract(p * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yxz + 33.33); return fract((p.xxy + p.yxx) * p.zyx); }
float ring(vec2 p, float lap) {
    vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
    float x0 = mod(i.x, lap), x1 = mod(i.x + 1.0, lap);
    return mix(mix(h21(vec2(x0, i.y)), h21(vec2(x1, i.y)), f.x), mix(h21(vec2(x0, i.y + 1.0)), h21(vec2(x1, i.y + 1.0)), f.x), f.y);
}
float cloud(vec3 p) {
    vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
    return mix(mix(mix(h31(i), h31(i + vec3(1,0,0)), f.x), mix(h31(i + vec3(0,1,0)), h31(i + vec3(1,1,0)), f.x), f.y),
               mix(mix(h31(i + vec3(0,0,1)), h31(i + vec3(1,0,1)), f.x), mix(h31(i + vec3(0,1,1)), h31(i + vec3(1,1,1)), f.x), f.y), f.z);
}
float gas(float a, float r, float close) {
    float turn = a / 6.2831853 + 0.5, q = log(r) * 7.0, sum = 0.0;
    for (int k = 0; k < 2; k++) {
        float at = time / 9.0 + float(k) * 0.5, f = fract(at), seed = floor(at) * 13.7 + float(k) * 31.0;
        float w = turn + 5.2 * pow(r, -1.5) * (f - 0.5) * 9.0 / 6.2831853;
        float v = 0.38 * ring(vec2(w * 5.0, q * 0.8 + seed), 5.0) + 0.32 * ring(vec2(w * 11.0 + q * 0.6, q * 2.6 + seed), 11.0)
                + 0.20 * ring(vec2(w * 23.0 - q, q * 7.0 + seed), 23.0) + 0.10 * ring(vec2(w * 47.0, q * 17.0 + seed), 47.0);
        if (close > 0.0) v += close * (0.34 * ring(vec2(w * 61.0 + q, q * 34.0 + seed), 61.0) + 0.26 * ring(vec2(w * 89.0, q * 71.0 + seed), 89.0) - 0.30);
        sum += v * (1.0 - abs(2.0 * f - 1.0));
    }
    return clamp((sum - 0.24) * 2.0, 0.0, 1.0);
}
vec3 heavens(vec3 d) {
    vec3 c = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        vec3 p = d * (38.0 + 44.0 * float(i)), id = floor(p), f = fract(p) - 0.5;
        float h = h31(id + float(i) * 19.0);
        if (h > 0.955) {
            vec3 o = (h33(id) - 0.5) * 0.7; float m = pow(h31(id + 7.0), 4.0);
            float s = length(f - o);
            c += mix(vec3(0.72, 0.82, 1.0), vec3(1.0), h31(id + 3.0)) * smoothstep(0.15, 0.0, s) * (0.35 + 5.0 * m);
        }
    }
    float b = dot(d, normalize(vec3(0.32, 0.88, 0.34)));
    float n = cloud(d * 3.0) * 0.5 + cloud(d * 7.0) * 0.3 + cloud(d * 15.0) * 0.2;
    float dust = cloud(d * 5.0 + 9.0) * 0.6 + cloud(d * 11.0) * 0.4;
    c += vec3(0.34, 0.46, 0.78) * exp(-b * b * 16.0) * pow(n, 2.6) * 0.55 * smoothstep(0.75, 0.35, dust);
    return c;
}
void main() {
    vec2 s = uv * 2.0 - 1.0;
    vec3 v = normalize(fwd + right * s.x * lens.x + up * s.y * lens.y), p = cam;
    vec3 first = v, h = cross(p, v); float h2 = dot(h, h);
    vec3 light = vec3(0.0); float clear = 1.0; bool fell = false;
    p += v * 0.05 * h21(gl_FragCoord.xy + time);
    for (int i = 0; i < 150; i++) {
        float r2 = dot(p, p), r = sqrt(r2);
        if (r < 1.0) { fell = true; break; }
        if (r > 34.0 && dot(p, v) > 0.0) break;
        float dt = clamp(0.085 * (r - 0.72), 0.018, 2.2);
        if (abs(p.y) < 0.6 && r < OUT + 1.0) dt = min(dt, 0.30 + abs(p.y));
        vec3 o = p;
        v += -1.5 * h2 * p / (r2 * r2 * r) * dt;
        p += v * dt;
        // a breath of glowing gas above and below the disc
        float haze = exp(-abs(p.y) * 3.4) * smoothstep(IN * 0.72, IN * 1.3, r) * smoothstep(min(OUT, reach), 3.0, r);
        light += clear * vec3(0.42, 0.62, 1.0) * haze * haze * dt * 0.016 / (0.35 + 0.12 * r);
        if (o.y * p.y < 0.0) {
            vec3 at = mix(o, p, o.y / (o.y - p.y)); float ar = length(at);
            if (ar > IN && ar < min(OUT, reach)) {
                float g = gas(atan(at.z, at.x), ar, smoothstep(5.0, 1.2, length(at - cam)));
                float edge = smoothstep(IN, IN * 1.16, ar) * pow(1.0 - (ar - IN) / (OUT - IN), 1.35) * smoothstep(reach, reach - 1.6, ar);
                float beta = min(0.72, sqrt(0.5 / (ar - 1.0)));
                float turn = dot(normalize(vec3(-at.z, 0.0, at.x)), -normalize(v));
                float boost = sqrt(1.0 - beta * beta) / (1.0 - beta * turn);
                float front = exp(-pow((ar - reach + 0.9) * 1.3, 2.0)) * 2.2;
                float heat = pow(IN / ar, 1.7) * pow(boost, 2.6) * sqrt(1.0 - 1.0 / ar);
                vec3 tint = mix(vec3(0.40, 0.62, 1.0), vec3(1.0, 0.99, 0.98), clamp(heat * 1.5, 0.0, 1.0));
                float thick = edge * (0.035 + 1.7 * g * g * sqrt(g));
                light += clear * tint * (thick * heat * 4.4 + front * edge * 0.5);
                clear *= 1.0 - clamp(thick * 1.1, 0.0, 0.93);
            }
        }
        if (clear < 0.02) break;
    }
    light *= power;
    if (!fell) { vec3 d = normalize(v); float bent = smoothstep(-0.2, 0.75, dot(d, first)); light += clear * (heavens(d) * bent + vec3(0.007, 0.010, 0.018) * (1.0 - bent)) * sky; }
    if (!(light.x < 1e4)) light = vec3(0.0);
    color = vec4(min(light, vec3(40.0)), 1.0);
}";

const POST: &str = "
in vec2 uv; out vec4 color;
uniform sampler2D scene; uniform vec2 mid; uniform float rush, seed;
float h21(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
void main() {
    vec3 c = vec3(0.0); float w = 0.0, j = h21(gl_FragCoord.xy + seed);
    for (int i = 0; i < 16; i++) {
        float f = (float(i) + j) / 16.0, k = 1.0 - 0.55 * f; vec2 at = mid + (uv - mid) * (1.0 - rush * f);
        c += texture(scene, at).rgb * k; w += k;
    }
    c /= w;
    vec3 b = textureLod(scene, uv, 2.5).rgb * 0.30 + textureLod(scene, uv, 4.0).rgb * 0.28 + textureLod(scene, uv, 5.3).rgb * 0.26 + textureLod(scene, uv, 6.6).rgb * 0.22;
    c = c * 0.92 + max(b - 0.05, 0.0) * 0.34;
    c = c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14);
    vec2 e = uv - 0.5; c *= 1.0 - dot(e, e) * 0.55;
    c = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.1)) + (j - 0.5) / 255.0;
    color = vec4(c, 1.0);
}";

struct Parts { ray: glow::Program, post: glow::Program, vao: glow::VertexArray, tex: glow::Texture, fbo: glow::Framebuffer, size: (i32, i32) }
struct Card { tried: bool, parts: Option<Parts>, scale: f32 }

pub struct Opening { card: Arc<Mutex<Card>>, last: std::time::Instant, slow: u32, frames: u32, proven: bool }

type V3 = [f32; 3];
fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn add(a: V3, b: V3, k: f32) -> V3 { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }
fn unit(a: V3) -> V3 { let l = dot(a, a).sqrt().max(1e-6); [a[0] / l, a[1] / l, a[2] / l] }
fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
fn smooth(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * x * (x * (x * 6.0 - 15.0) + 10.0) }

#[derive(Clone, Copy)]
struct Shot { cam: V3, right: V3, up: V3, fwd: V3, lens: [f32; 2], mid: [f32; 2], reach: f32, power: f32, sky: f32, rush: f32, time: f32 }

/// Where the camera is at `t`: high and far, round and down to the disc, along it, and in.
fn shot(t: f32, aspect: f32) -> Shot {
    let near = smooth(t / 2.5);
    let fall = ramp(t, FALL, DARK - 0.05);
    let gone = fall.powf(1.75);
    let far = mix(27.0, 10.5, near) * (1.62f32 / 10.5).powf(gone);
    let lift = mix(0.60, 0.135, near) * (1.0 - 0.62 * smooth(fall * 1.3));
    let round = -1.75 + 1.55 * near + 0.95 * fall * fall;
    let cam = [far * lift.cos() * round.sin(), far * lift.sin(), far * lift.cos() * round.cos()];
    let roll = mix(-0.34, 0.10, near) + 0.46 * smooth(fall);
    let aside = 0.17 * (1.0 - near) + 0.05 * smooth(fall * 2.0) * (1.0 - fall);
    let to = unit([-cam[0], -cam[1], -cam[2]]);
    let flat = unit(cross(to, [0.0, 1.0, 0.0]));
    let fwd = unit(add(add(to, flat, -aside), [0.0, 1.0, 0.0], 0.04 * (1.0 - fall)));
    let (r0, u0) = { let r = unit(cross(fwd, [0.0, 1.0, 0.0])); (r, cross(r, fwd)) };
    let (s, c) = roll.sin_cos();
    let right = add([r0[0] * c, r0[1] * c, r0[2] * c], u0, s);
    let up = add([u0[0] * c, u0[1] * c, u0[2] * c], r0, -s);
    let wide = mix(0.50, 0.98, fall * fall);
    let lens = [wide * aspect, wide];
    let deep = dot(to, fwd).max(0.05);
    let mid = [0.5 + 0.5 * dot(to, right) / deep / lens[0], 0.5 + 0.5 * dot(to, up) / deep / lens[1]];
    Shot { cam, right, up, fwd, lens, mid, reach: mix(2.4, 14.0, ease_out(ramp(t, 0.30, 1.75))), power: ramp(t, 0.2, 1.0) * (1.0 - 0.55 * smooth(fall * 1.4)) * (1.0 - ramp(t, DARK - 0.14, DARK)),
        sky: ease_out(ramp(t, 0.0, 0.7)) * (1.0 - ramp(t, DARK - 0.14, DARK)), rush: 0.012 + 0.20 * fall.powi(3), time: 20.0 + t * 1.25 }
}

unsafe fn program(gl: &glow::Context, head: &str, frag: &str) -> Result<glow::Program, String> {
    let p = gl.create_program()?;
    let mut parts = Vec::new();
    for (kind, src) in [(glow::VERTEX_SHADER, VERT), (glow::FRAGMENT_SHADER, frag)] {
        let s = gl.create_shader(kind)?;
        gl.shader_source(s, &format!("{head}{src}"));
        gl.compile_shader(s);
        if !gl.get_shader_compile_status(s) { let why = gl.get_shader_info_log(s); gl.delete_shader(s); gl.delete_program(p); return Err(why); }
        gl.attach_shader(p, s);
        parts.push(s);
    }
    gl.link_program(p);
    for s in parts { gl.detach_shader(p, s); gl.delete_shader(s); }
    if !gl.get_program_link_status(p) { let why = gl.get_program_info_log(p); gl.delete_program(p); return Err(why); }
    Ok(p)
}

unsafe fn build(gl: &glow::Context) -> Result<Parts, String> {
    // some drivers crash, rather than complain, when handed a newer version than they report
    let v = gl.version();
    let head = match (v.is_embedded, v.major, v.minor) {
        (true, 3.., _) => "#version 300 es\nprecision highp float; precision highp int;\n",
        (false, 4.., _) | (false, 3, 3..) => "#version 330 core\n",
        (false, 3, 1..) => "#version 140\n",
        _ => return Err(format!("OpenGL {}.{} is too old", v.major, v.minor)),
    };
    let ray = program(gl, head, RAY)?;
    let post = match program(gl, head, POST) { Ok(p) => p, Err(e) => { gl.delete_program(ray); return Err(e); } };
    Ok(Parts { ray, post, vao: gl.create_vertex_array()?, tex: gl.create_texture()?, fbo: gl.create_framebuffer()?, size: (0, 0) })
}

unsafe fn paint(gl: &glow::Context, g: &mut Parts, s: &Shot, view: [i32; 4], scale: f32, back: Option<glow::Framebuffer>) -> Result<(), String> {
    let size = (((view[2] as f32 * scale) as i32).max(16), ((view[3] as f32 * scale) as i32).max(16));
    gl.active_texture(glow::TEXTURE0);
    gl.bind_texture(glow::TEXTURE_2D, Some(g.tex));
    if g.size != size {
        gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA16F as i32, size.0, size.1, 0, glow::RGBA, glow::HALF_FLOAT, glow::PixelUnpackData::Slice(None));
        for (k, v) in [(glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR), (glow::TEXTURE_MAG_FILTER, glow::LINEAR), (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE), (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE)] { gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32); }
        g.size = size;
    }
    gl.bind_vertex_array(Some(g.vao));
    gl.disable(glow::BLEND); gl.disable(glow::SCISSOR_TEST); gl.disable(glow::DEPTH_TEST); gl.disable(glow::CULL_FACE);
    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(g.fbo));
    gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(g.tex), 0);
    if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE { gl.bind_framebuffer(glow::FRAMEBUFFER, back); return Err("no float target".into()); }
    gl.viewport(0, 0, size.0, size.1);
    gl.use_program(Some(g.ray));
    let at = |p, n: &str| gl.get_uniform_location(p, n);
    for (n, v) in [("cam", s.cam), ("right", s.right), ("up", s.up), ("fwd", s.fwd)] { gl.uniform_3_f32(at(g.ray, n).as_ref(), v[0], v[1], v[2]); }
    gl.uniform_2_f32(at(g.ray, "lens").as_ref(), s.lens[0], s.lens[1]);
    for (n, v) in [("time", s.time), ("reach", s.reach), ("power", s.power), ("sky", s.sky)] { gl.uniform_1_f32(at(g.ray, n).as_ref(), v); }
    gl.draw_arrays(glow::TRIANGLES, 0, 3);
    gl.generate_mipmap(glow::TEXTURE_2D);
    gl.bind_framebuffer(glow::FRAMEBUFFER, back);
    gl.viewport(view[0], view[1], view[2], view[3]);
    gl.use_program(Some(g.post));
    gl.uniform_1_i32(at(g.post, "scene").as_ref(), 0);
    gl.uniform_2_f32(at(g.post, "mid").as_ref(), s.mid[0], s.mid[1]);
    gl.uniform_1_f32(at(g.post, "rush").as_ref(), s.rush);
    gl.uniform_1_f32(at(g.post, "seed").as_ref(), s.time.fract() * 97.0);
    gl.draw_arrays(glow::TRIANGLES, 0, 3);
    gl.bind_vertex_array(None);
    Ok(())
}

/// Starts of this version that never got past the first frames: a graphics driver that crashes on the shaders would
/// otherwise take the app down every time.
fn tries() -> u32 {
    let text = std::fs::read_to_string(crate::sys::data_dir().join(TRIES)).unwrap_or_default();
    match text.trim().split_once(' ') { Some((v, n)) if v == crate::app::VERSION => n.parse().unwrap_or(0), _ => 0 }
}

impl Opening {
    pub fn new() -> Self { Opening { card: Arc::new(Mutex::new(Card { tried: tries() >= 2, parts: None, scale: 1.0 })), last: std::time::Instant::now(), slow: 0, frames: 0, proven: tries() >= 2 } }

    pub fn works(&self) -> bool { self.card.lock().map(|c| !c.tried || c.parts.is_some()).unwrap_or(false) }

    /// Draws the frame at `t`. True once the app is fully out in the open.
    pub fn frame(&mut self, p: &Painter, full: Rect, t: f32, ppp: f32) -> bool {
        if !self.proven && (self.frames >= 6 || (self.frames > 0 && t >= DARK)) { self.proven = true; let _ = std::fs::remove_file(crate::sys::data_dir().join(TRIES)); }
        if t >= END { self.clear(p, full); return true; }
        if t < DARK { self.scene(p, full, t, ppp); self.title(p, full, t); } else { through(p, full, t); }
        if t > DARK - 0.42 && t < END { rushing(p, full, t); }
        false
    }

    fn scene(&mut self, p: &Painter, full: Rect, t: f32, ppp: f32) {
        // a card that cannot keep up draws fewer pixels rather than fewer frames
        let took = self.last.elapsed().as_secs_f32();
        self.last = std::time::Instant::now();
        self.frames += 1;
        if self.frames > 4 && took > 0.024 { self.slow += 1; } else { self.slow = self.slow.saturating_sub(1); }
        if let Ok(mut c) = self.card.lock() {
            if self.frames == 1 { let px = full.width() * full.height() * ppp * ppp; c.scale = (2.2e6 / px.max(1.0)).sqrt().min(1.0); }
            if self.slow >= 4 { self.slow = 0; c.scale = (c.scale * 0.72).max(0.30); }
        }
        let s = shot(t, full.width() / full.height().max(1.0));
        let card = self.card.clone();
        p.rect_filled(full, 0.0, Color32::BLACK);
        p.add(egui::PaintCallback { rect: full, callback: Arc::new(egui_glow::CallbackFn::new(move |info, painter| {
            let Ok(mut c) = card.lock() else { return };
            let gl = painter.gl();
            unsafe {
                if !c.tried { c.tried = true; let _ = std::fs::write(crate::sys::data_dir().join(TRIES), format!("{} {}", crate::app::VERSION, tries() + 1)); match build(gl) { Ok(g) => c.parts = Some(g), Err(e) => { let _ = std::fs::remove_file(crate::sys::data_dir().join(TRIES)); let _ = std::fs::write(crate::sys::data_dir().join("opening-note.txt"), e); } } }
                let scale = c.scale;
                let v = info.viewport_in_pixels();
                let Some(g) = c.parts.as_mut() else { return };
                if paint(gl, g, &s, [v.left_px, v.from_bottom_px, v.width_px, v.height_px], scale, painter.intermediate_fbo()).is_err() { drop_parts(gl, c.parts.take()); }
            }
        })) });
    }

    fn clear(&self, p: &Painter, full: Rect) {
        let card = self.card.clone();
        p.add(egui::PaintCallback { rect: full, callback: Arc::new(egui_glow::CallbackFn::new(move |_, painter| { if let Ok(mut c) = card.lock() { unsafe { drop_parts(painter.gl(), c.parts.take()); } } })) });
    }

    /// The name, letter by letter, until the hole takes it.
    fn title(&self, p: &Painter, full: Rect, t: f32) {
        let s = shot(t, full.width() / full.height().max(1.0));
        let hole = Pos2::new(full.left() + s.mid[0] * full.width(), full.bottom() - s.mid[1] * full.height());
        let word = "EVENT HORIZON";
        let n = word.chars().count() as f32;
        let size = (full.height() * 0.030).clamp(18.0, 44.0);
        let step = size * 1.62;
        let base = Pos2::new(full.center().x, full.bottom() - full.height() * 0.15);
        for (i, ch) in word.chars().enumerate() {
            if ch == ' ' { continue; }
            let k = i as f32;
            let born = ease_out(ramp(t, 0.75 + k * 0.035, 1.35 + k * 0.035));
            let far = (k - (n - 1.0) / 2.0).abs() / n;
            let pull = ease_in(ramp(t, FALL - 0.05 + far * 0.30, FALL + 0.62 + far * 0.30));
            let v = born * (1.0 - pull.powf(1.6));
            if v < 0.01 { continue; }
            let home = base + Vec2::new((k - (n - 1.0) / 2.0) * step * (1.0 + 0.35 * (1.0 - born)), 10.0 * (1.0 - born));
            let to = hole - home;
            let turn = pull * 0.9;
            let (sn, cs) = turn.sin_cos();
            let left = to * (1.0 - pull);
            let pos = hole - Vec2::new(left.x * cs - left.y * sn, left.x * sn + left.y * cs);
            let px = (size * (1.0 - 0.7 * pull)).round().max(6.0);
            let col = Color32::from_rgba_unmultiplied(232, 240, 255, (v * 240.0) as u8);
            let g = p.layout_no_wrap(ch.to_string(), egui::FontId::new(px, egui::FontFamily::Name("semi".into())), col);
            let half = g.size() / 2.0;
            let angle = turn * 1.6;
            let (sa, ca) = angle.sin_cos();
            let mut shape = egui::epaint::TextShape::new(pos - Vec2::new(half.x * ca - half.y * sa, half.x * sa + half.y * ca), g, col);
            shape.angle = angle;
            p.add(shape);
        }
    }
}

unsafe fn drop_parts(gl: &glow::Context, g: Option<Parts>) {
    let Some(g) = g else { return };
    gl.delete_program(g.ray); gl.delete_program(g.post); gl.delete_vertex_array(g.vao); gl.delete_texture(g.tex); gl.delete_framebuffer(g.fbo);
}

/// How far the way out has opened, and its radius.
fn gap(full: Rect, t: f32) -> (f32, f32) {
    let k = ramp(t, DARK + 0.22, END - 0.08);
    (k, (full.size().length() * 0.5 + 40.0) * 1.12 * (k * k * (0.35 + 0.65 * k)).max(0.0))
}

/// Light overtaking you inside: streaks from the point ahead, faster and longer the closer they pass.
fn rushing(p: &Painter, full: Rect, t: f32) {
    let c = full.center();
    let edge = full.size().length() * 0.5;
    let v = ramp(t, DARK - 0.40, DARK + 0.02) * (1.0 - ramp(t, END - 0.80, END - 0.35));
    if v <= 0.0 { return; }
    let hole = gap(full, t).1;
    let mut m = Mesh::default();
    let ahead = v * ramp(t, DARK - 0.25, DARK + 0.45);
    band(&mut m, c, hole, hole + edge * 0.55, 1.0, 0.0, TAU, 72, 8, &|_, u| glow_of(Color32::from_rgb(120, 165, 255), ahead * 0.42 * (1.0 - u).powf(3.0)));
    p.add(Shape::mesh(m));
    for i in 0..340u32 {
        let a = hash(i * 11 + 1) * TAU;
        let lane = 0.06 + hash(i * 11 + 2) * 0.94;
        let z = 1.0 - (hash(i * 11 + 3) + (t - DARK) * (0.75 + 0.75 * hash(i * 11 + 4)) + 4.0).fract();
        let at = |z: f32| lane * edge * 0.15 / z.max(0.02);
        let (r0, r1) = (at(z + 0.05 + 0.11 * v).max(hole), at(z));
        if r0 > edge || r1 <= hole { continue; }
        let b = v * (1.0 - z).powf(1.1) * (0.40 + 0.60 * hash(i * 11 + 5));
        let twist = |r: f32| c + Vec2::angled(a + 0.22 * (r / edge)) * r.min(edge * 1.05);
        let tint = if hash(i * 11 + 6) > 0.55 { DISC } else { Color32::from_rgb(130, 172, 255) };
        let (mut q, n) = (twist(r0), 5);
        for s in 1..=n {
            let k = s as f32 / n as f32;
            let to = twist(r0 + (r1 - r0) * k);
            p.line_segment([q, to], Stroke::new(0.9 + 1.5 * (1.0 - z) * k, glow_of(tint, b * k * k)));
            q = to;
        }
    }
}

/// Out the other side: the app opens up from the point ahead, behind a ring of light.
fn through(p: &Painter, full: Rect, t: f32) {
    let c = full.center();
    let edge = full.size().length() * 0.5 + 40.0;
    let (k, r) = gap(full, t);
    let soft = 10.0 + r * 0.16;
    let mut m = Mesh::default();
    if r > 1.0 { band(&mut m, c, (r - soft).max(0.0), r, 1.0, 0.0, TAU, 180, 4, &|_, u| Color32::from_black_alpha((ease_in(u) * 255.0) as u8)); }
    if r < edge { band(&mut m, c, r, edge.max(r + 1.0), 1.0, 0.0, TAU, 180, 1, &|_, _| Color32::BLACK); }
    p.add(Shape::mesh(m));
    // the point ahead, then the ring it opens into
    let v = ramp(t, DARK + 0.02, DARK + 0.30) * (1.0 - ramp(k, 0.55, 1.0));
    if v <= 0.0 { return; }
    let w = 5.0 + r * 0.05;
    let mut m = Mesh::default();
    let ripple = |a: f32| 0.80 + 0.20 * (a * 7.0 + t * 5.0).sin() * (a * 3.0 - t * 3.0).cos();
    band(&mut m, c, (r - w * 1.1).max(0.0), r, 1.0, 0.0, TAU, 180, 5, &|a, u| glow_of(DISC, v * u.powf(2.2) * ripple(a)));
    band(&mut m, c, r, r + w * 2.6, 1.0, 0.0, TAU, 180, 8, &|a, u| glow_of(DISC, v * (1.0 - u).powf(2.8) * ripple(a)));
    band(&mut m, c, r, r + 60.0 + r * 0.55, 1.0, 0.0, TAU, 120, 6, &|_, u| glow_of(Color32::from_rgb(120, 165, 255), v * 0.34 * (1.0 - u).powf(2.4)));
    p.add(Shape::mesh(m));
    if r < 90.0 {
        // a cross of light on the point while it is still small
        let f = v * (1.0 - r / 90.0) * ramp(t, DARK + 0.02, DARK + 0.16);
        for (d, l) in [(0.0, 1.0), (PI / 2.0, 0.42)] {
            let d = Vec2::angled(d) * full.width() * 0.20 * l * f;
            for s in 0..10 { let (x, y) = (s as f32 / 10.0, (s + 1) as f32 / 10.0); if d.length() * y < r { continue; } for q in [1.0, -1.0] { p.line_segment([c + d * x * q, c + d * y * q], Stroke::new(1.6 * (1.0 - x) + 0.4, glow_of(DISC, f * (1.0 - x).powi(2)))); } }
        }
    }
}
