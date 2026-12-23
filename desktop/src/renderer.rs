use crate::orbs::{generate_frame, OrbState, LOGICAL_SIZE};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

pub const WINDOW_PAD: i32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeMode {
    Circle,
    Horizontal,
}

impl Default for ShapeMode {
    fn default() -> Self {
        Self::Circle
    }
}

/// Returns `(win_w, win_h, body_w, body_h)` in pixels.
pub fn widget_dimensions(size: i32, shape: ShapeMode) -> (usize, usize, usize, usize) {
    let pad = (WINDOW_PAD as usize) * 2;
    match shape {
        ShapeMode::Circle => {
            let d = size.max(36) as usize;
            (d + pad, d + pad, d, d)
        }
        ShapeMode::Horizontal => {
            let body_h = ((size as f64) * 0.45).round().clamp(34.0, 68.0) as usize;
            let body_w = ((body_h as f64) * 4.4).round() as usize;
            (body_w + pad, body_h + pad, body_w, body_h)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Palette {
    Rainbow,
    Aurora,
    Sunset,
    Ocean,
    Neon,
    Emerald,
    Gold,
    Rose,
    Reactive,
    Black,
    FrostedLight,
    Transparent,
}

impl Palette {
    pub const ALL: [Palette; 12] = [
        Palette::Rainbow,
        Palette::Aurora,
        Palette::Sunset,
        Palette::Ocean,
        Palette::Neon,
        Palette::Emerald,
        Palette::Gold,
        Palette::Rose,
        Palette::Reactive,
        Palette::Black,
        Palette::FrostedLight,
        Palette::Transparent,
    ];

    pub fn pt_label(&self) -> &'static str {
        match self {
            Self::Rainbow => "Arco-íris",
            Self::Aurora => "Aurora",
            Self::Sunset => "Pôr do Sol",
            Self::Ocean => "Oceano",
            Self::Neon => "Neon Cyber",
            Self::Emerald => "Esmeralda",
            Self::Gold => "Ouro & Âmbar",
            Self::Rose => "Rosa & Rubi",
            Self::Reactive => "Reativo ao Estado",
            Self::Black => "Preto (Obsidian)",
            Self::FrostedLight => "Branco (Claro)",
            Self::Transparent => "Transparente (Sem Fundo)",
        }
    }

    pub fn is_light_ink_backdrop(&self) -> bool {
        matches!(self, Self::FrostedLight)
    }
}

const RAINBOW_STOPS: [[f64; 3]; 6] = [
    [255.0, 61.0, 119.0],  // #ff3d77
    [168.0, 85.0, 247.0],  // #a855f7
    [59.0, 130.0, 246.0],  // #3b82f6
    [6.0, 182.0, 212.0],   // #06b6d4
    [16.0, 185.0, 129.0],  // #10b981
    [245.0, 158.0, 11.0],  // #f59e0b
];

const AURORA_STOPS: [[f64; 3]; 5] = [
    [16.0, 185.0, 129.0],  // emerald
    [6.0, 182.0, 212.0],   // cyan
    [99.0, 102.0, 241.0],  // indigo
    [168.0, 85.0, 247.0],  // violet
    [244.0, 63.0, 94.0],   // rose
];

const SUNSET_STOPS: [[f64; 3]; 5] = [
    [255.0, 107.0, 107.0], // coral
    [236.0, 72.0, 153.0],  // magenta
    [139.0, 92.0, 246.0],  // violet
    [250.0, 204.0, 21.0],  // gold
    [245.0, 158.0, 11.0],  // amber
];

const OCEAN_STOPS: [[f64; 3]; 5] = [
    [37.0, 99.0, 235.0],   // sapphire
    [59.0, 130.0, 246.0],  // azure
    [6.0, 182.0, 212.0],   // cyan
    [20.0, 184.0, 166.0],  // teal
    [56.0, 189.0, 248.0],  // sky
];

const NEON_STOPS: [[f64; 3]; 4] = [
    [0.0, 245.0, 255.0],   // #00f5ff
    [255.0, 0.0, 170.0],   // #ff00aa
    [124.0, 58.0, 237.0],  // #7c3aed
    [57.0, 255.0, 20.0],   // #39ff14
];

const EMERALD_STOPS: [[f64; 3]; 4] = [
    [5.0, 150.0, 105.0],   // #059669
    [16.0, 185.0, 129.0],  // #10b981
    [52.0, 211.0, 153.0],  // #34d399
    [20.0, 184.0, 166.0],  // #14b8a6
];

const GOLD_STOPS: [[f64; 3]; 4] = [
    [217.0, 119.0, 6.0],   // #d97706
    [245.0, 158.0, 11.0],  // #f59e0b
    [253.0, 224.0, 71.0],  // #fde047
    [251.0, 146.0, 60.0],  // #fb923c
];

const ROSE_STOPS: [[f64; 3]; 4] = [
    [225.0, 29.0, 72.0],   // #e11d48
    [251.0, 113.0, 133.0], // #fb7185
    [236.0, 72.0, 153.0],  // #ec4899
    [192.0, 132.0, 252.0], // #c084fc
];

const ERROR_STOPS: [[f64; 3]; 3] = [
    [239.0, 68.0, 68.0],   // #ef4444
    [255.0, 46.0, 85.0],   // #ff2e55
    [185.0, 28.0, 28.0],   // #b91c1c
];

fn reactive_stops(state: OrbState) -> &'static [[f64; 3]] {
    match state {
        OrbState::Working => &[
            [245.0, 158.0, 11.0],
            [249.0, 115.0, 22.0],
            [236.0, 72.0, 153.0],
            [168.0, 85.0, 247.0],
        ],
        OrbState::Searching => &[
            [6.0, 182.0, 212.0],
            [59.0, 130.0, 246.0],
            [99.0, 102.0, 241.0],
            [45.0, 212.0, 191.0],
        ],
        OrbState::Solving => &[
            [168.0, 85.0, 247.0],
            [139.0, 92.0, 246.0],
            [236.0, 72.0, 153.0],
            [59.0, 130.0, 246.0],
        ],
        OrbState::Listening => &[
            [16.0, 185.0, 129.0],
            [6.0, 182.0, 212.0],
            [52.0, 211.0, 153.0],
            [56.0, 189.0, 248.0],
        ],
        OrbState::Connecting => &[
            [99.0, 102.0, 241.0],
            [168.0, 85.0, 247.0],
            [6.0, 182.0, 212.0],
            [244.0, 63.0, 94.0],
        ],
        OrbState::Weaving => &[
            [217.0, 70.0, 239.0],
            [99.0, 102.0, 241.0],
            [56.0, 189.0, 248.0],
            [244.0, 114.0, 182.0],
        ],
        OrbState::Composing => &[
            [236.0, 72.0, 153.0],
            [251.0, 146.0, 60.0],
            [250.0, 204.0, 21.0],
            [168.0, 85.0, 247.0],
        ],
        OrbState::Breathing => &[
            [56.0, 189.0, 248.0],
            [129.0, 140.0, 248.0],
            [192.0, 132.0, 252.0],
            [45.0, 212.0, 191.0],
        ],
        OrbState::Shaping => &[
            [250.0, 204.0, 21.0],
            [16.0, 185.0, 129.0],
            [6.0, 182.0, 212.0],
            [244.0, 63.0, 94.0],
        ],
    }
}

#[inline]
fn sample_stops(stops: &[[f64; 3]], u: f64) -> [f64; 3] {
    let n = stops.len();
    let t = u.rem_euclid(1.0) * (n as f64);
    let idx = t.floor() as usize % n;
    let next = (idx + 1) % n;
    let f = t - t.floor();
    let sf = f * f * (3.0 - 2.0 * f);
    [
        stops[idx][0] + (stops[next][0] - stops[idx][0]) * sf,
        stops[idx][1] + (stops[next][1] - stops[idx][1]) * sf,
        stops[idx][2] + (stops[next][2] - stops[idx][2]) * sf,
    ]
}

#[inline]
fn palette_color(palette: Palette, state: OrbState, u: f64) -> [f64; 3] {
    match palette {
        Palette::Rainbow => sample_stops(&RAINBOW_STOPS, u),
        Palette::Aurora => sample_stops(&AURORA_STOPS, u),
        Palette::Sunset => sample_stops(&SUNSET_STOPS, u),
        Palette::Ocean => sample_stops(&OCEAN_STOPS, u),
        Palette::Neon => sample_stops(&NEON_STOPS, u),
        Palette::Emerald => sample_stops(&EMERALD_STOPS, u),
        Palette::Gold => sample_stops(&GOLD_STOPS, u),
        Palette::Rose => sample_stops(&ROSE_STOPS, u),
        Palette::Reactive => sample_stops(reactive_stops(state), u),
        Palette::Black => [9.0, 11.0, 16.0],
        Palette::FrostedLight => [241.0, 245.0, 249.0],
        Palette::Transparent => [0.0, 0.0, 0.0],
    }
}

#[inline]
fn ink_rgb(palette: Palette, is_error: bool, w: f64) -> (f64, f64, f64) {
    let w = w.clamp(0.0, 1.0);
    if palette.is_light_ink_backdrop() {
        if is_error {
            let r = 190.0 + (220.0 - 190.0) * (1.0 - w);
            let g = 38.0 + (72.0 - 38.0) * w;
            let b = 38.0 + (72.0 - 38.0) * w;
            (r, g, b)
        } else {
            let ink = 20.0 + (95.0 - 20.0) * w;
            (ink, ink, ink + 6.0)
        }
    } else {
        let ink = 175.0 + (255.0 - 175.0) * (1.0 - w);
        if is_error {
            (255.0, (ink * 0.90).min(255.0), (ink * 0.90).min(255.0))
        } else {
            (ink, ink, ink)
        }
    }
}

/// Premultiplied Porter-Duff source-over composite onto BGRA pixel.
#[inline]
fn blend_src_over(px: &mut [u8], sr: f64, sg: f64, sb: f64, sa: f64) {
    let sa = sa.clamp(0.0, 1.0);
    if sa <= 0.001 {
        return;
    }
    let inv = 1.0 - sa;
    let db = px[0] as f64;
    let dg = px[1] as f64;
    let dr = px[2] as f64;
    let da = px[3] as f64 / 255.0;

    let out_a = (sa + da * inv).clamp(0.0, 1.0);
    let out_r = (sr * sa + dr * inv).clamp(0.0, out_a * 255.0);
    let out_g = (sg * sa + dg * inv).clamp(0.0, out_a * 255.0);
    let out_b = (sb * sa + db * inv).clamp(0.0, out_a * 255.0);

    px[0] = out_b.round() as u8;
    px[1] = out_g.round() as u8;
    px[2] = out_r.round() as u8;
    px[3] = (out_a * 255.0).round() as u8;
}

#[allow(clippy::too_many_arguments)]
fn draw_line_aa(
    buf: &mut [u8],
    win_w: usize,
    win_h: usize,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    half_w: f64,
    sr: f64,
    sg: f64,
    sb: f64,
    alpha: f64,
) {
    let pad = half_w + 1.5;
    let min_x = (x1.min(x2) - pad).floor().max(0.0) as usize;
    let max_x = (x1.max(x2) + pad).ceil().min((win_w.saturating_sub(1)) as f64) as usize;
    let min_y = (y1.min(y2) - pad).floor().max(0.0) as usize;
    let max_y = (y1.max(y2) + pad).ceil().min((win_h.saturating_sub(1)) as f64) as usize;

    let vx = x2 - x1;
    let vy = y2 - y1;
    let seg_len_sq = vx * vx + vy * vy;

    for y in min_y..=max_y {
        let py = y as f64 + 0.5;
        for x in min_x..=max_x {
            let px = x as f64 + 0.5;
            let t = if seg_len_sq > 1e-6 {
                (((px - x1) * vx + (py - y1) * vy) / seg_len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cx = x1 + vx * t;
            let cy = y1 + vy * t;
            let dist = (px - cx).hypot(py - cy);
            let cov = (half_w + 0.5 - dist).clamp(0.0, 1.0);
            if cov > 0.004 {
                let idx = (y * win_w + x) * 4;
                blend_src_over(&mut buf[idx..idx + 4], sr, sg, sb, alpha * cov);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_circle_aa(
    buf: &mut [u8],
    win_w: usize,
    win_h: usize,
    cx: f64,
    cy: f64,
    r: f64,
    sr: f64,
    sg: f64,
    sb: f64,
    alpha: f64,
) {
    let pad = r + 1.5;
    let min_x = (cx - pad).floor().max(0.0) as usize;
    let max_x = (cx + pad).ceil().min((win_w.saturating_sub(1)) as f64) as usize;
    let min_y = (cy - pad).floor().max(0.0) as usize;
    let max_y = (cy + pad).ceil().min((win_h.saturating_sub(1)) as f64) as usize;

    for y in min_y..=max_y {
        let dy = (y as f64 + 0.5) - cy;
        for x in min_x..=max_x {
            let dx = (x as f64 + 0.5) - cx;
            let dist = dx.hypot(dy);
            let cov = (r + 0.55 - dist).clamp(0.0, 1.0);
            if cov > 0.004 {
                let idx = (y * win_w + x) * 4;
                blend_src_over(&mut buf[idx..idx + 4], sr, sg, sb, alpha * cov);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_dot_with_style(
    buf: &mut [u8],
    win_w: usize,
    win_h: usize,
    x: f64,
    y: f64,
    r: f64,
    w: f64,
    alpha: f64,
    palette: Palette,
    is_error: bool,
) {
    let (sr, sg, sb) = ink_rgb(palette, is_error, w);
    if matches!(palette, Palette::Transparent) {
        // Subtle soft dark drop-shadow behind floating dots for legibility on light/dark wallpapers
        draw_circle_aa(buf, win_w, win_h, x + 0.6, y + 0.9, r + 0.55, 8.0, 10.0, 16.0, alpha * 0.42);
    }
    draw_circle_aa(buf, win_w, win_h, x, y, r, sr, sg, sb, alpha);
}

#[allow(clippy::too_many_arguments)]
fn draw_line_with_style(
    buf: &mut [u8],
    win_w: usize,
    win_h: usize,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    half_w: f64,
    w: f64,
    alpha: f64,
    palette: Palette,
    is_error: bool,
) {
    let (sr, sg, sb) = ink_rgb(palette, is_error, w);
    if matches!(palette, Palette::Transparent) {
        draw_line_aa(buf, win_w, win_h, x1 + 0.5, y1 + 0.8, x2 + 0.5, y2 + 0.8, half_w + 0.4, 8.0, 10.0, 16.0, alpha * 0.34);
    }
    draw_line_aa(buf, win_w, win_h, x1, y1, x2, y2, half_w, sr, sg, sb, alpha);
}

#[allow(clippy::too_many_arguments)]
fn composite_orb(
    buf: &mut [u8],
    win_w: usize,
    win_h: usize,
    orb_cx: f64,
    orb_cy: f64,
    orb_diameter: f64,
    state: OrbState,
    palette: Palette,
    is_error: bool,
    time_sec: f64,
    speed_mult: f64,
) {
    let frame = generate_frame(state, time_sec, speed_mult);
    let scale = (orb_diameter * 0.79) / LOGICAL_SIZE;
    let half_log = LOGICAL_SIZE / 2.0;

    for l in &frame.lines {
        let x1 = orb_cx + (l.x1 - half_log) * scale;
        let y1 = orb_cy + (l.y1 - half_log) * scale;
        let x2 = orb_cx + (l.x2 - half_log) * scale;
        let y2 = orb_cy + (l.y2 - half_log) * scale;
        let half_w = (l.w * scale * 0.5).max(0.45);
        draw_line_with_style(
            buf, win_w, win_h, x1, y1, x2, y2, half_w, l.white, l.a, palette, is_error,
        );
    }

    for d in &frame.dots {
        let dx = orb_cx + (d.x - half_log) * scale;
        let dy = orb_cy + (d.y - half_log) * scale;
        let r = (d.r * scale).max(0.6);
        draw_dot_with_style(buf, win_w, win_h, dx, dy, r, d.white, d.a, palette, is_error);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_horizontal_visualizer(
    buf: &mut [u8],
    win_w: usize,
    win_h: usize,
    x0: f64,
    x1: f64,
    cy: f64,
    amp: f64,
    state: OrbState,
    palette: Palette,
    is_error: bool,
    time_sec: f64,
    speed_mult: f64,
) {
    let t = time_sec * speed_mult;
    let span = (x1 - x0).max(20.0);
    let base_r = (amp * 0.165).clamp(1.6, 3.0);

    match state {
        OrbState::Breathing => {
            let n = 13_usize;
            for i in 0..n {
                let u = i as f64 / (n - 1) as f64;
                let env = (u * PI).sin().powf(0.6);
                let wave = (t * 2.1 - u * 2.8).sin() * 0.5 + 0.5;
                let x = x0 + u * span;
                let r = base_r * (0.62 + 0.55 * wave * env);
                let a = 0.34 + 0.62 * wave * env;
                draw_dot_with_style(buf, win_w, win_h, x, cy, r, 0.25 * (1.0 - wave), a, palette, is_error);
            }
        }
        OrbState::Working => {
            // 3-lane racing particles with faint track dots
            let lanes = [-0.52_f64, 0.0, 0.52];
            let track_n = 11_usize;
            for (li, &lane_y) in lanes.iter().enumerate() {
                let y = cy + lane_y * amp;
                for i in 0..track_n {
                    let u = i as f64 / (track_n - 1) as f64;
                    let x = x0 + u * span;
                    draw_dot_with_style(buf, win_w, win_h, x, y, base_r * 0.44, 0.72, 0.24, palette, is_error);
                }
                let dir = if li % 2 == 0 { 1.0 } else { -1.0 };
                let speed = 0.65 + (li as f64) * 0.22;
                for p in 0..2 {
                    let mut u = (t * speed + (p as f64) * 0.5 + (li as f64) * 0.17).rem_euclid(1.0);
                    if dir < 0.0 {
                        u = 1.0 - u;
                    }
                    let env = (u * PI).sin().clamp(0.15, 1.0);
                    let x = x0 + u * span;
                    draw_dot_with_style(buf, win_w, win_h, x, y, base_r * (0.8 + 0.45 * env), 0.05, 0.45 + 0.55 * env, palette, is_error);
                }
            }
        }
        OrbState::Searching => {
            // Sweeping scanner beam over a 3x13 dotted matrix
            let cols = 13_usize;
            let rows = [-0.50_f64, 0.0, 0.50];
            let scan_u = ((t * 1.15).sin() * 0.5 + 0.5) * 0.92 + 0.04;
            for c in 0..cols {
                let u = c as f64 / (cols - 1) as f64;
                let x = x0 + u * span;
                let dist = (u - scan_u).abs();
                let boost = (-(dist * dist) / 0.018).exp();
                for &ry in &rows {
                    let y = cy + ry * amp;
                    let r = base_r * (0.50 + 0.78 * boost);
                    let a = 0.25 + 0.75 * boost;
                    draw_dot_with_style(buf, win_w, win_h, x, y, r, 0.6 * (1.0 - boost), a, palette, is_error);
                }
            }
        }
        OrbState::Solving => {
            // Shifting & aligning dot blocks
            let cols = 10_usize;
            let rows = 3_usize;
            for r_i in 0..rows {
                let base_y = cy + (r_i as f64 - 1.0) * (amp * 0.52);
                for c in 0..cols {
                    let u = c as f64 / (cols - 1) as f64;
                    let slot_phase = (t * 2.2 + (r_i as f64) * 1.3 + (c as f64) * 0.6).sin();
                    let snap = slot_phase.powi(3);
                    let x = x0 + u * span + snap * 3.2;
                    let y = base_y + (t * 1.6 + (c as f64) * 0.85).cos() * (amp * 0.14);
                    let active = (slot_phase.abs()).clamp(0.0, 1.0);
                    let r = base_r * (0.62 + 0.48 * active);
                    let a = 0.42 + 0.55 * active;
                    draw_dot_with_style(buf, win_w, win_h, x, y, r, 0.45 * (1.0 - active), a, palette, is_error);
                }
            }
        }
        OrbState::Listening => {
            // Multi-harmonic rolling dot waveform
            let cols = 15_usize;
            for c in 0..cols {
                let u = c as f64 / (cols - 1) as f64;
                let env = (u * PI).sin().powf(0.55);
                let h = (0.58 * (t * 5.2 - u * 9.0).sin() + 0.42 * (t * 3.1 + u * 13.0).sin()).abs();
                let x = x0 + u * span;
                let peak_y = h * amp * 0.72 * env;
                draw_dot_with_style(buf, win_w, win_h, x, cy - peak_y, base_r * (0.72 + 0.35 * h), 0.1, 0.92, palette, is_error);
                draw_dot_with_style(buf, win_w, win_h, x, cy + peak_y, base_r * (0.72 + 0.35 * h), 0.1, 0.92, palette, is_error);
                if peak_y > amp * 0.28 {
                    draw_dot_with_style(buf, win_w, win_h, x, cy, base_r * 0.52, 0.45, 0.48, palette, is_error);
                }
            }
        }
        OrbState::Connecting => {
            // Horizontal linked constellation with traveling signal pulses
            let n = 8_usize;
            let mut pts = Vec::with_capacity(n);
            for i in 0..n {
                let u = i as f64 / (n - 1) as f64;
                let x = x0 + u * span;
                let y = cy + (t * 1.65 + (i as f64) * 1.9).sin() * (amp * 0.52);
                pts.push((x, y));
            }
            for i in 0..(n - 1) {
                let (x1, y1) = pts[i];
                let (x2, y2) = pts[i + 1];
                draw_line_with_style(buf, win_w, win_h, x1, y1, x2, y2, 0.65, 0.45, 0.48, palette, is_error);
            }
            for i in 0..(n - 2) {
                if i % 2 == 0 {
                    let (x1, y1) = pts[i];
                    let (x2, y2) = pts[i + 2];
                    draw_line_with_style(buf, win_w, win_h, x1, y1, x2, y2, 0.5, 0.6, 0.26, palette, is_error);
                }
            }
            for (i, &(x, y)) in pts.iter().enumerate() {
                let pulse = 0.78 + 0.34 * (t * 2.8 + (i as f64) * 1.7).sin();
                draw_dot_with_style(buf, win_w, win_h, x, y, base_r * pulse, 0.15, 0.94, palette, is_error);
            }
            for s in 0..2 {
                let pos = (t * 0.75 + (s as f64) * 0.5).rem_euclid(1.0) * (n - 1) as f64;
                let idx = (pos.floor() as usize).min(n - 2);
                let f = pos - pos.floor();
                let sx = pts[idx].0 + (pts[idx + 1].0 - pts[idx].0) * f;
                let sy = pts[idx].1 + (pts[idx + 1].1 - pts[idx].1) * f;
                draw_dot_with_style(buf, win_w, win_h, sx, sy, base_r * 1.15, 0.0, 1.0, palette, is_error);
            }
        }
        OrbState::Weaving => {
            // 3 braided horizontal strands
            let n = 16_usize;
            for strand in 0..3 {
                let phase = (strand as f64) / 3.0 * TAU;
                for i in 0..n {
                    let u = i as f64 / (n - 1) as f64;
                    let ang = u * TAU * 1.25 - t * 2.6 + phase;
                    let x = x0 + u * span;
                    let y = cy + ang.sin() * (amp * 0.56);
                    let depth = (ang.cos() + 1.0) * 0.5;
                    let r = base_r * (0.55 + 0.62 * depth);
                    let a = 0.35 + 0.65 * depth;
                    draw_dot_with_style(buf, win_w, win_h, x, y, r, 0.55 * (1.0 - depth), a, palette, is_error);
                }
            }
        }
        OrbState::Composing => {
            // Undulating multi-band horizontal ribbon
            let cols = 16_usize;
            for band in 0..3 {
                let b_off = (band as f64 - 1.0) * (amp * 0.34);
                for c in 0..cols {
                    let u = c as f64 / (cols - 1) as f64;
                    let x = x0 + u * span;
                    let wave = (u * 7.5 - t * 3.8 + (band as f64) * 0.45).sin() * (amp * 0.36);
                    let y = cy + b_off + wave;
                    let depth = ((band as f64) == 1.0) as u8 as f64;
                    let r = base_r * (0.68 + 0.32 * depth);
                    let a = 0.48 + 0.45 * depth;
                    draw_dot_with_style(buf, win_w, win_h, x, y, r, 0.35 * (1.0 - depth), a, palette, is_error);
                }
            }
        }
        OrbState::Shaping => {
            // Symmetric expanding/contracting geometric dot formation
            let n = 13_usize;
            let cycle = (t * 1.35).rem_euclid(3.0);
            let mode = cycle.floor() as usize;
            let local = cycle - cycle.floor();
            let morph = if local > 0.6 { (local - 0.6) / 0.4 } else { 0.0 };
            let mid_x = (x0 + x1) * 0.5;
            for i in 0..n {
                let u = i as f64 / (n - 1) as f64;
                let s = (u - 0.5) * 2.0; // -1..1
                let diamond = (1.0 - s.abs()) * amp * 0.68;
                let bar = amp * 0.46;
                let wave = (s * PI).cos().abs() * amp * 0.62;
                let h = match mode {
                    0 => bar + (diamond - bar) * morph,
                    1 => diamond + (wave - diamond) * morph,
                    _ => wave + (bar - wave) * morph,
                };
                let x = mid_x + s * (span * 0.5);
                draw_dot_with_style(buf, win_w, win_h, x, cy - h, base_r * 0.78, 0.12, 0.9, palette, is_error);
                draw_dot_with_style(buf, win_w, win_h, x, cy + h, base_r * 0.78, 0.12, 0.9, palette, is_error);
            }
        }
    }
}

/// Renders the backdrop (`Circle` or `Horizontal` stadium/capsule) + anti-aliased Thinking Orb into a premultiplied BGRA buffer.
#[allow(clippy::too_many_arguments)]
pub fn render_frame(
    buf: &mut [u8],
    win_w: usize,
    win_h: usize,
    body_w: usize,
    body_h: usize,
    shape: ShapeMode,
    state: OrbState,
    palette: Palette,
    is_error: bool,
    time_sec: f64,
    speed_mult: f64,
) {
    let expected = win_w * win_h * 4;
    debug_assert_eq!(buf.len(), expected);
    buf.fill(0);

    let cx = win_w as f64 / 2.0;
    let cy = win_h as f64 / 2.0;
    let half_h = body_h as f64 / 2.0;
    let half_seg = match shape {
        ShapeMode::Circle => 0.0,
        ShapeMode::Horizontal => ((body_w.saturating_sub(body_h)) as f64) / 2.0,
    };
    let halo_w = 10.5_f64;
    let err_pulse = if is_error {
        0.72 + 0.24 * (time_sec * 4.8).sin()
    } else {
        0.0
    };

    let skip_backdrop = matches!(palette, Palette::Transparent) && !is_error;
    if !skip_backdrop {
        let max_rx = half_seg + half_h + halo_w;
        let max_ry = half_h + halo_w;
        let min_x = (cx - max_rx - 1.0).floor().max(0.0) as usize;
        let max_x = (cx + max_rx + 1.0).ceil().min((win_w.saturating_sub(1)) as f64) as usize;
        let min_y = (cy - max_ry - 1.0).floor().max(0.0) as usize;
        let max_y = (cy + max_ry + 1.0).ceil().min((win_h.saturating_sub(1)) as f64) as usize;

        for y in min_y..=max_y {
            let dy = (y as f64 + 0.5) - cy;
            for x in min_x..=max_x {
                let dx = (x as f64 + 0.5) - cx;
                let qx = (dx.abs() - half_seg).max(0.0);
                let dist = qx.hypot(dy);
                if dist > half_h + halo_w {
                    continue;
                }

                let idx = (y * win_w + x) * 4;

                // Transparent mode only draws a subtle pulsing red outline when errored
                if matches!(palette, Palette::Transparent) && is_error {
                    let rim_dist = (dist - (half_h - 1.2)).abs();
                    if rim_dist < 2.2 {
                        let a = (1.0 - rim_dist / 2.2).powi(2) * 0.85 * err_pulse;
                        let pr = (239.0 * a).round() as u8;
                        let pg = (68.0 * a).round() as u8;
                        let pb = (68.0 * a).round() as u8;
                        let pa = (a * 255.0).round() as u8;
                        buf[idx] = pb.min(pa);
                        buf[idx + 1] = pg.min(pa);
                        buf[idx + 2] = pr.min(pa);
                        buf[idx + 3] = pa;
                    }
                    continue;
                }

                let ang = dy.atan2(dx) + time_sec * 0.55;
                let swirl = 0.18 * (dist * 0.08 - time_sec * 1.1).sin();
                let u = match shape {
                    ShapeMode::Circle => ang / TAU + swirl,
                    ShapeMode::Horizontal => dx / (body_w as f64) + time_sec * 0.24 + swirl * 0.65,
                };

                let mut rgb = palette_color(palette, state, u);
                if is_error && !matches!(palette, Palette::Black | Palette::FrostedLight) {
                    let err_rgb = sample_stops(&ERROR_STOPS, u - time_sec * 0.55);
                    rgb = [
                        rgb[0] * (1.0 - err_pulse) + err_rgb[0] * err_pulse,
                        rgb[1] * (1.0 - err_pulse) + err_rgb[1] * err_pulse,
                        rgb[2] * (1.0 - err_pulse) + err_rgb[2] * err_pulse,
                    ];
                }

                if dist < half_h + 0.75 {
                    let edge_a = (half_h + 0.65 - dist).clamp(0.0, 1.0);
                    let r_norm = (dist / half_h).clamp(0.0, 1.0);

                    let (mut cr, mut cg, mut cb, base_alpha) = match palette {
                        Palette::Black => {
                            let core = 0.08 * (1.0 - r_norm.powf(1.5));
                            let r = 9.0 + 18.0 * (1.0 - core) * r_norm.powi(2);
                            let g = 11.0 + 20.0 * (1.0 - core) * r_norm.powi(2);
                            let b = 16.0 + 26.0 * (1.0 - core) * r_norm.powi(2);
                            (r, g, b, 0.94)
                        }
                        Palette::FrostedLight => {
                            let r = 248.0 - 16.0 * r_norm.powi(2);
                            let g = 250.0 - 15.0 * r_norm.powi(2);
                            let b = 253.0 - 12.0 * r_norm.powi(2);
                            (r, g, b, 0.95)
                        }
                        _ => {
                            let center_dark = 0.58 * (1.0 - r_norm.powf(1.8));
                            let r = rgb[0] * (1.0 - center_dark) + 12.0 * center_dark;
                            let g = rgb[1] * (1.0 - center_dark) + 14.0 * center_dark;
                            let b = rgb[2] * (1.0 - center_dark) + 22.0 * center_dark;
                            (r, g, b, 0.96)
                        }
                    };

                    // Subtle top specular sheen
                    if dy < 0.0 {
                        let ny = (-dy / half_h).clamp(0.0, 1.0);
                        let sheen_str = match palette {
                            Palette::Black => 0.08,
                            Palette::FrostedLight => 0.25,
                            _ => 0.16,
                        };
                        let sheen = sheen_str * ny.powf(2.2) * (1.0 - r_norm * 0.55);
                        cr += (255.0 - cr) * sheen;
                        cg += (255.0 - cg) * sheen;
                        cb += (255.0 - cb) * sheen;
                    }

                    // Crisp inner rim highlight (or pulsing red error rim on Black/FrostedLight)
                    let rim_dist = (dist - (half_h - 1.5)).abs();
                    if rim_dist < 2.2 {
                        let rim_k = (1.0 - rim_dist / 2.2).powi(2);
                        if is_error && matches!(palette, Palette::Black | Palette::FrostedLight) {
                            let ek = rim_k * 0.88 * err_pulse;
                            cr = cr * (1.0 - ek) + 239.0 * ek;
                            cg = cg * (1.0 - ek) + 68.0 * ek;
                            cb = cb * (1.0 - ek) + 68.0 * ek;
                        } else {
                            match palette {
                                Palette::Black => {
                                    let gk = rim_k * 0.28;
                                    cr += (148.0 - cr) * gk;
                                    cg += (163.0 - cg) * gk;
                                    cb += (184.0 - cb) * gk;
                                }
                                Palette::FrostedLight => {
                                    let gk = rim_k * 0.35;
                                    cr *= 1.0 - gk * 0.25;
                                    cg *= 1.0 - gk * 0.24;
                                    cb *= 1.0 - gk * 0.20;
                                }
                                _ => {
                                    let wk = rim_k * 0.42;
                                    cr += (255.0 - cr) * wk;
                                    cg += (255.0 - cg) * wk;
                                    cb += (255.0 - cb) * wk;
                                }
                            }
                        }
                    }

                    let a = edge_a * base_alpha;
                    let pr = (cr.clamp(0.0, 255.0) * a).round() as u8;
                    let pg = (cg.clamp(0.0, 255.0) * a).round() as u8;
                    let pb = (cb.clamp(0.0, 255.0) * a).round() as u8;
                    let pa = (a * 255.0).round() as u8;
                    buf[idx] = pb.min(pa);
                    buf[idx + 1] = pg.min(pa);
                    buf[idx + 2] = pr.min(pa);
                    buf[idx + 3] = pa;
                } else {
                    // Soft ambient outer halo
                    let frac_out = ((dist - half_h) / halo_w).clamp(0.0, 1.0);
                    let (hr, hg, hb, halo_strength) = if is_error && matches!(palette, Palette::Black | Palette::FrostedLight) {
                        (239.0, 68.0, 68.0, 0.34 * err_pulse)
                    } else {
                        match palette {
                            Palette::Black => (0.0, 0.0, 0.0, 0.28),
                            Palette::FrostedLight => (15.0, 23.0, 42.0, 0.16),
                            _ => (rgb[0], rgb[1], rgb[2], 0.30),
                        }
                    };
                    let halo_a = halo_strength * (1.0 - frac_out).powi(2);
                    let pr = (hr.clamp(0.0, 255.0) * halo_a).round() as u8;
                    let pg = (hg.clamp(0.0, 255.0) * halo_a).round() as u8;
                    let pb = (hb.clamp(0.0, 255.0) * halo_a).round() as u8;
                    let pa = (halo_a * 255.0).round() as u8;
                    buf[idx] = pb.min(pa);
                    buf[idx + 1] = pg.min(pa);
                    buf[idx + 2] = pr.min(pa);
                    buf[idx + 3] = pa;
                }
            }
        }
    }

    match shape {
        ShapeMode::Circle => {
            composite_orb(
                buf,
                win_w,
                win_h,
                cx,
                cy,
                body_h as f64,
                state,
                palette,
                is_error,
                time_sec,
                speed_mult,
            );
        }
        ShapeMode::Horizontal => {
            let left_cap_cx = cx - half_seg + 2.0;
            composite_orb(
                buf,
                win_w,
                win_h,
                left_cap_cx,
                cy,
                (body_h as f64) * 0.78,
                state,
                palette,
                is_error,
                time_sec,
                speed_mult,
            );
            let bar_x0 = left_cap_cx + half_h * 0.88;
            let bar_x1 = cx + half_seg + half_h * 0.35;
            draw_horizontal_visualizer(
                buf,
                win_w,
                win_h,
                bar_x0,
                bar_x1,
                cy,
                half_h * 0.62,
                state,
                palette,
                is_error,
                time_sec,
                speed_mult,
            );
        }
    }
}

/// Renders a crisp multicolor circular tray icon (BGRA premultiplied).
pub fn render_tray_icon_bgra(size: usize) -> Vec<u8> {
    let mut buf = vec![0_u8; size * size * 4];
    let orb_d = ((size as f64) * 0.88).round().max(8.0) as usize;
    render_frame(
        &mut buf,
        size,
        size,
        orb_d,
        orb_d,
        ShapeMode::Circle,
        OrbState::Searching,
        Palette::Rainbow,
        false,
        0.8,
        1.0,
    );
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_valid_premul(buf: &[u8]) {
        for chunk in buf.chunks_exact(4) {
            let a = chunk[3];
            assert!(
                chunk[0] <= a && chunk[1] <= a && chunk[2] <= a,
                "invalid premultiplied pixel: {:?}",
                chunk
            );
        }
    }

    fn assert_transparent_corners(buf: &[u8], w: usize, h: usize) {
        for (x, y) in [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)] {
            let idx = (y * w + x) * 4;
            assert_eq!(buf[idx + 3], 0, "corner ({}, {}) must be transparent", x, y);
        }
    }

    #[test]
    fn test_circle_rainbow_transparent_and_black() {
        let (win_w, win_h, body_w, body_h) = widget_dimensions(96, ShapeMode::Circle);
        let mut buf = vec![0_u8; win_w * win_h * 4];

        // Rainbow
        render_frame(&mut buf, win_w, win_h, body_w, body_h, ShapeMode::Circle, OrbState::Searching, Palette::Rainbow, false, 0.5, 1.0);
        assert_transparent_corners(&buf, win_w, win_h);
        assert_valid_premul(&buf);

        let cx = win_w as f64 / 2.0;
        let cy = win_h as f64 / 2.0;
        let r = body_h as f64 / 2.0 - 4.0;
        let sample = |deg: f64| {
            let rad = deg.to_radians();
            let x = (cx + rad.cos() * r).round() as usize;
            let y = (cy + rad.sin() * r).round() as usize;
            let idx = (y * win_w + x) * 4;
            (buf[idx + 2], buf[idx + 1], buf[idx])
        };
        assert_ne!(sample(0.0), sample(120.0));
        assert_ne!(sample(120.0), sample(240.0));

        // Transparent: ring edge outside orb dots must stay completely transparent, while orb dots exist
        render_frame(&mut buf, win_w, win_h, body_w, body_h, ShapeMode::Circle, OrbState::Breathing, Palette::Transparent, false, 0.5, 1.0);
        assert_transparent_corners(&buf, win_w, win_h);
        assert_valid_premul(&buf);
        let top_ring_idx = ((WINDOW_PAD as usize + 1) * win_w + (win_w / 2)) * 4;
        assert_eq!(buf[top_ring_idx + 3], 0, "transparent backdrop must have alpha 0 on empty rim");
        assert!(buf.chunks_exact(4).any(|p| p[3] > 100), "transparent mode must still draw visible orb dots");

        // Black obsidian: dark opaque pixel near inner rim
        render_frame(&mut buf, win_w, win_h, body_w, body_h, ShapeMode::Circle, OrbState::Breathing, Palette::Black, false, 0.5, 1.0);
        assert_transparent_corners(&buf, win_w, win_h);
        assert_valid_premul(&buf);
        let mid_idx = ((win_h / 2) * win_w + (win_w / 2)) * 4;
        assert!(buf[mid_idx + 3] > 200, "black mode must be mostly opaque inside circle");
        assert!(buf[mid_idx + 2] < 45 && buf[mid_idx + 1] < 45, "black mode core must be dark");
    }

    #[test]
    fn test_horizontal_all_states_rainbow_and_transparent() {
        let (win_w, win_h, body_w, body_h) = widget_dimensions(116, ShapeMode::Horizontal);
        assert!(win_w > win_h, "horizontal layout must be wider than tall");
        let mut buf = vec![0_u8; win_w * win_h * 4];

        for &state in &OrbState::ALL {
            for &pal in &[Palette::Rainbow, Palette::Transparent] {
                render_frame(&mut buf, win_w, win_h, body_w, body_h, ShapeMode::Horizontal, state, pal, false, 1.1, 1.0);
                assert_transparent_corners(&buf, win_w, win_h);
                assert_valid_premul(&buf);
                assert!(
                    buf.chunks_exact(4).any(|p| p[3] > 100),
                    "horizontal {:?} / {:?} produced no visible pixels",
                    state,
                    pal
                );
            }
        }
    }
}
