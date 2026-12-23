use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const LOGICAL_SIZE: f64 = 64.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OrbState {
    Working,
    Searching,
    Solving,
    Listening,
    Connecting,
    Weaving,
    Composing,
    Breathing,
    Shaping,
}

impl OrbState {
    pub const ALL: [OrbState; 9] = [
        OrbState::Working,
        OrbState::Searching,
        OrbState::Solving,
        OrbState::Listening,
        OrbState::Connecting,
        OrbState::Weaving,
        OrbState::Composing,
        OrbState::Breathing,
        OrbState::Shaping,
    ];

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "working" => Some(Self::Working),
            "searching" => Some(Self::Searching),
            "solving" => Some(Self::Solving),
            "listening" => Some(Self::Listening),
            "connecting" => Some(Self::Connecting),
            "weaving" => Some(Self::Weaving),
            "composing" => Some(Self::Composing),
            "breathing" => Some(Self::Breathing),
            "shaping" => Some(Self::Shaping),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Searching => "searching",
            Self::Solving => "solving",
            Self::Listening => "listening",
            Self::Connecting => "connecting",
            Self::Weaving => "weaving",
            Self::Composing => "composing",
            Self::Breathing => "breathing",
            Self::Shaping => "shaping",
        }
    }

    pub fn pt_label(&self) -> &'static str {
        match self {
            Self::Working => "Executando",
            Self::Searching => "Pesquisando",
            Self::Solving => "Analisando",
            Self::Listening => "Inspecionando",
            Self::Connecting => "Conectando",
            Self::Weaving => "Sintetizando",
            Self::Composing => "Escrevendo",
            Self::Breathing => "Pronto",
            Self::Shaping => "Estruturando",
        }
    }

    pub fn speed(&self) -> f64 {
        match self {
            Self::Working => 1.885,
            Self::Searching => 2.015,
            Self::Solving => 1.82,
            Self::Listening => 4.388,
            Self::Connecting => 3.315,
            Self::Weaving => 1.625,
            Self::Composing => 2.34,
            Self::Breathing => 3.24,
            Self::Shaping => 2.405,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Dot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub r: f64,
    pub white: f64,
    pub a: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub white: f64,
    pub a: f64,
    pub w: f64,
}

#[derive(Debug, Clone)]
pub struct OrbFrame {
    pub dots: Vec<Dot>,
    pub lines: Vec<Line>,
}

#[inline]
fn lerp(a: f64, b: f64, f: f64) -> f64 {
    a + (b - a) * f
}

#[inline]
fn frac(x: f64) -> f64 {
    x - x.floor()
}

#[inline]
fn hash_d(a: f64, b: f64) -> f64 {
    let h = (a * 12.9898 + b * 78.233).sin() * 43758.5453;
    h - h.floor()
}

fn vnoise(x: f64, y: f64) -> f64 {
    let xi = x.floor();
    let yi = y.floor();
    let mut fx = x - xi;
    let mut fy = y - yi;
    fx = fx * fx * (3.0 - 2.0 * fx);
    fy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash_d(xi, yi);
    let b = hash_d(xi + 1.0, yi);
    let c = hash_d(xi, yi + 1.0);
    let d = hash_d(xi + 1.0, yi + 1.0);
    a + (b - a) * fx + (c - a) * fy + (a - b - c + d) * fx * fy
}

fn fib_dir(i: usize, n: usize) -> [f64; 3] {
    let golden = PI * (3.0 - 5.0_f64.sqrt());
    let y = 1.0 - 2.0 * (i as f64 + 0.5) / (n as f64);
    let rad = (1.0 - y * y).max(0.0).sqrt();
    let a = (i as f64) * golden;
    [rad * a.cos(), y, rad * a.sin()]
}

#[inline]
fn angle_delta(a: f64, b: f64) -> f64 {
    (a - b).sin().atan2((a - b).cos())
}

#[derive(Clone, Copy)]
struct Proj {
    st: f64,
    ct: f64,
    sy: f64,
    cyw: f64,
    cx: f64,
    cy: f64,
    scale: f64,
}

impl Proj {
    fn new(yaw: f64, tilt: f64, cx: f64, cy: f64, scale: f64) -> Self {
        Self {
            st: tilt.sin(),
            ct: tilt.cos(),
            sy: yaw.sin(),
            cyw: yaw.cos(),
            cx,
            cy,
            scale,
        }
    }

    #[inline]
    fn project(&self, x: f64, y: f64, z: f64) -> (f64, f64, f64) {
        let x1 = x * self.cyw + z * self.sy;
        let z1 = -x * self.sy + z * self.cyw;
        let y1 = y * self.ct - z1 * self.st;
        let z2 = y * self.st + z1 * self.ct;
        (self.cx + x1 * self.scale, self.cy - y1 * self.scale, z2)
    }
}

#[inline]
fn radius_scale(size: f64, pow: f64) -> f64 {
    (size / 300.0).powf(pow)
}

#[inline]
fn smooth_e(x: f64) -> f64 {
    x * x * (3.0 - 2.0 * x)
}

fn finalize_frame(mut dots: Vec<Dot>, lines: Vec<Line>, r_min: f64) -> OrbFrame {
    dots.retain_mut(|d| {
        if d.a < 0.02 {
            return false;
        }
        if d.r < r_min {
            d.r = r_min;
        }
        true
    });
    dots.sort_by(|a, b| a.z.total_cmp(&b.z));
    let visible_lines = lines.into_iter().filter(|l| l.a >= 0.02).collect();
    OrbFrame {
        dots,
        lines: visible_lines,
    }
}

/// Generates a frame using the official tuned `size = 64` presets.
pub fn generate_frame(state: OrbState, time_sec: f64, speed_mult: f64) -> OrbFrame {
    let t = time_sec * state.speed() * speed_mult;
    match state {
        OrbState::Working => frame_orbits(LOGICAL_SIZE, t),
        OrbState::Searching => frame_globe(LOGICAL_SIZE, t),
        OrbState::Solving => frame_rubik(LOGICAL_SIZE, t),
        OrbState::Listening => frame_wave(LOGICAL_SIZE, t),
        OrbState::Connecting => frame_web(LOGICAL_SIZE, t),
        OrbState::Weaving => frame_braid(LOGICAL_SIZE, t),
        OrbState::Composing => frame_ribbon(LOGICAL_SIZE, t, false),
        OrbState::Breathing => frame_ribbon(LOGICAL_SIZE, t, true),
        OrbState::Shaping => frame_morph(LOGICAL_SIZE, t),
    }
}

fn frame_orbits(size: f64, t: f64) -> OrbFrame {
    let cx = size / 2.0;
    let cy = size / 2.0;
    let r = (size / 2.0) * 0.82;
    let pt = Proj::new(t * 0.12, 0.3, cx, cy, 1.0);
    let rs = radius_scale(size, 0.6);

    let orbit_n = 12_usize;
    let ghost_n = 40_usize;
    let particles = 3_usize;
    let mut dots = Vec::with_capacity(orbit_n * (ghost_n + particles));

    for orb in 0..orbit_n {
        let h1 = hash_d(orb as f64, 1.7);
        let h2 = hash_d(orb as f64, 5.2);
        let h3 = hash_d(orb as f64, 8.9);
        let ro = r * (0.45 + 0.52 * h1);
        let th = h1 * 2.0 * PI;
        let phi = (2.0 * h2 - 1.0).clamp(-1.0, 1.0).acos();
        let nx = phi.sin() * th.cos();
        let ny = phi.cos();
        let nz = phi.sin() * th.sin();
        let mut ux = -ny;
        let mut uy = nx;
        let uz = 0.0;
        let ul = (ux * ux + uy * uy).sqrt().max(1e-6);
        ux /= ul;
        uy /= ul;
        let vx = ny * uz - nz * uy;
        let vy = nz * ux - nx * uz;
        let vz = nx * uy - ny * ux;
        let speed = (0.25 + 0.55 * h3) * if h3 > 0.5 { 1.0 } else { -1.0 };

        for k in 0..ghost_n {
            let a = (k as f64) / (ghost_n as f64) * 2.0 * PI;
            let ca = a.cos();
            let sa = a.sin();
            let (px, py, z) = pt.project(
                (ux * ca + vx * sa) * ro,
                (uy * ca + vy * sa) * ro,
                (uz * ca + vz * sa) * ro,
            );
            let depth = (z / ro + 1.0) / 2.0;
            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: 0.9 * rs,
                white: 0.72,
                a: 0.5 * (0.4 + 0.6 * depth),
            });
        }

        for m in 0..particles {
            let a = t * speed + (m as f64) / (particles as f64) * 2.0 * PI + h2 * 6.0;
            let ca = a.cos();
            let sa = a.sin();
            let (px, py, z) = pt.project(
                (ux * ca + vx * sa) * ro,
                (uy * ca + vy * sa) * ro,
                (uz * ca + vz * sa) * ro,
            );
            let depth = (z / ro + 1.0) / 2.0;
            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: (1.2 + 1.6 * depth) * rs,
                white: 0.3 - 0.22 * depth,
                a: 1.0,
            });
        }
    }

    finalize_frame(dots, Vec::new(), 0.3)
}

fn frame_globe(size: f64, t: f64) -> OrbFrame {
    let spin = 0.5;
    let cx = size / 2.0;
    let cy = size / 2.0;
    let radius = (size / 2.0) * 0.82;
    let tilt = 0.4 + 0.06 * (t * 0.35).sin();
    let pt = Proj::new(t * spin, tilt, cx, cy, radius);
    let scan = t * (spin + (1.7 - spin) * 4.08);
    let rs = radius_scale(size, 0.6);
    let dim_base = 0.45;
    let lat_rings = 11_usize; // round(17 * sqrt(0.42))
    let lon_density = 29.0; // round(44 * sqrt(0.42))
    let r_base = 0.6 * 1.15;
    let r_depth = 1.7 * 1.15;

    let mut dots = Vec::with_capacity(260);
    for li in 0..=lat_rings {
        let lat = -PI / 2.0 + (li as f64) / (lat_rings as f64) * PI;
        let cos_lat = lat.cos();
        let sin_lat = lat.sin();
        let lon_count = (cos_lat.abs() * lon_density).round().max(1.0) as usize;
        for lj in 0..lon_count {
            let lon = (lj as f64) / (lon_count as f64) * 2.0 * PI;
            let (px, py, z) = pt.project(cos_lat * lon.cos(), sin_lat, cos_lat * lon.sin());
            let depth = (z + 1.0) / 2.0;
            let d = angle_delta(lon + t * spin, scan);
            let boost = (-(d * d) / 0.18).exp() * z.max(0.0);
            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: (r_base + r_depth * depth + boost) * rs,
                white: 0.62 - 0.54 * depth,
                a: dim_base + (1.0 - dim_base) * boost.min(1.0),
            });
        }
    }

    finalize_frame(dots, Vec::new(), 0.3)
}

#[derive(Clone, Copy)]
struct MoveSpec {
    axis: usize,
    lo: f64,
    hi: f64,
    ang: f64,
}

fn solve_cycle(time: f64, count: usize, slot_dur: f64, rest: f64) -> (Vec<f64>, isize) {
    let cyc = 2.0 * (count as f64) * slot_dur + rest;
    let tc = time.rem_euclid(cyc);
    let mut amount = vec![0.0; count];
    let mut active = -1_isize;

    if tc < 2.0 * (count as f64) * slot_dur {
        let slot = (tc / slot_dur).floor() as usize;
        let p = (tc - (slot as f64) * slot_dur) / slot_dur;
        let cl = (p / 0.7).min(1.0);
        let ep = 1.0 - (1.0 - cl).powi(3);
        if slot < count {
            for val in amount.iter_mut().take(slot) {
                *val = 1.0;
            }
            amount[slot] = ep;
            active = slot as isize;
        } else {
            let u = 2 * count - 1 - slot;
            for val in amount.iter_mut().take(u) {
                *val = 1.0;
            }
            amount[u] = 1.0 - ep;
            active = u as isize;
        }
    }

    (amount, active)
}

fn frame_rubik(size: f64, t: f64) -> OrbFrame {
    let cx = size / 2.0;
    let cy = size / 2.0;
    let r = (size / 2.0) * 0.82;
    let pt = Proj::new(t * 0.55, 0.35 + 0.1 * (t * 0.9).sin(), cx, cy, r);
    let rs = radius_scale(size, 0.6);

    let move_count = 14_usize;
    let mut moves = Vec::with_capacity(move_count);
    for i in 0..move_count {
        let axis = ((hash_d(i as f64, 2.3) * 3.0).floor() as usize).min(2);
        let lo = -1.0 + 0.5 * ((hash_d(i as f64, 5.9) * 4.0).floor().min(3.0));
        let dir = if hash_d(i as f64, 7.7) < 0.5 { 1.0 } else { -1.0 };
        moves.push(MoveSpec {
            axis,
            lo,
            hi: lo + 0.5,
            ang: dir * PI / 2.0,
        });
    }
    let (amount, active) = solve_cycle(t, move_count, 0.42, 1.2);

    let lat_rings = 9_usize; // round(15 * sqrt(0.35))
    let lon_density = 24.0; // round(40 * sqrt(0.35))
    let r_base = 0.6 * 1.05;
    let r_depth = 1.7 * 1.05;
    let r_active = 0.3 * 1.05;

    let mut dots = Vec::with_capacity(200);
    for li in 0..=lat_rings {
        let lat = -PI / 2.0 + (li as f64) / (lat_rings as f64) * PI;
        let cos_lat = lat.cos();
        let sin_lat = lat.sin();
        let lon_count = (cos_lat.abs() * lon_density).round().max(1.0) as usize;
        for lj in 0..lon_count {
            let lon = (lj as f64) / (lon_count as f64) * 2.0 * PI;
            let mut x = cos_lat * lon.cos();
            let mut y = sin_lat;
            let mut z = cos_lat * lon.sin();
            let mut in_active = false;

            for (i, mv) in moves.iter().enumerate() {
                if amount[i] <= 0.0 {
                    continue;
                }
                let coord = match mv.axis {
                    0 => x,
                    1 => y,
                    _ => z,
                };
                if coord < mv.lo || coord >= mv.hi {
                    continue;
                }
                if i as isize == active {
                    in_active = true;
                }
                let a = mv.ang * amount[i];
                let ca = a.cos();
                let sa = a.sin();
                match mv.axis {
                    0 => {
                        let y2 = y * ca - z * sa;
                        z = y * sa + z * ca;
                        y = y2;
                    }
                    1 => {
                        let x2 = x * ca + z * sa;
                        z = -x * sa + z * ca;
                        x = x2;
                    }
                    _ => {
                        let x2 = x * ca - y * sa;
                        y = x * sa + y * ca;
                        x = x2;
                    }
                }
            }

            let (px, py, zr) = pt.project(x, y, z);
            let depth = (zr + 1.0) / 2.0;
            dots.push(Dot {
                x: px,
                y: py,
                z: zr,
                r: (r_base + r_depth * depth + if in_active { r_active } else { 0.0 }) * rs,
                white: 0.62 - 0.54 * depth - if in_active { 0.14 } else { 0.0 },
                a: 1.0,
            });
        }
    }

    finalize_frame(dots, Vec::new(), 0.3)
}

fn frame_wave(size: f64, t: f64) -> OrbFrame {
    let cx = size / 2.0;
    let cy = size / 2.0;
    let r = (size / 2.0) * 0.874;
    let pt = Proj::new(t * 0.18, 0.38, cx, cy, 1.0);
    let rs = radius_scale(size, 0.6);
    let rings = 9_usize; // round(15 * sqrt(0.341))
    let lon_density = 23.0; // round(40 * sqrt(0.341))

    let mut dots = Vec::with_capacity(180);
    for ri in 0..=rings {
        let lat = -PI / 2.0 + (ri as f64) / (rings as f64) * PI;
        let cos_lat = lat.cos();
        let sin_lat = lat.sin();
        let w = 0.62 * (t * 2.1 - (ri as f64) * 0.52).sin()
            + 0.38 * (t * 1.27 + (ri as f64) * 0.83).sin();
        let rr = r * (0.88 + 0.105 * w);
        let lon_count = (cos_lat.abs() * lon_density).round().max(1.0) as usize;
        for lj in 0..lon_count {
            let lon = (lj as f64) / (lon_count as f64) * 2.0 * PI;
            let (px, py, z) = pt.project(
                cos_lat * lon.cos() * rr,
                sin_lat * rr,
                cos_lat * lon.sin() * rr,
            );
            let depth = (z / r + 1.0) / 2.0;
            let crest = w.max(0.0);
            dots.push(Dot {
                x: px,
                y: py,
                z,
                r: (0.6 + 1.7 * depth) * (1.0 + 0.4 * crest) * rs,
                white: 0.66 - 0.56 * depth - 0.1 * crest,
                a: 1.0,
            });
        }
    }

    finalize_frame(dots, Vec::new(), 0.3)
}

fn frame_web(size: f64, t: f64) -> OrbFrame {
    let cx = size / 2.0;
    let cy = size / 2.0;
    let r = (size / 2.0) * 0.8;
    let pt = Proj::new(t * 0.12, 0.32, cx, cy, r);
    let rs = radius_scale(size, 0.6);

    let node_n = 41_usize; // round(30 * 1.35)
    let signals = 7_usize; // round(5 * 1.35)
    let thr = 0.72;
    let node_r = 1.4 * 0.95;
    let node_r_depth = 1.8 * 0.95;

    let mut nodes = Vec::with_capacity(node_n);
    for i in 0..node_n {
        let d = fib_dir(i, node_n);
        let x = d[0] + 0.3 * (vnoise((i as f64) * 0.31 + 9.0, t * 0.24) - 0.5) * 2.0;
        let y = d[1] + 0.3 * (vnoise((i as f64) * 0.53 + 27.0, t * 0.21) - 0.5) * 2.0;
        let z = d[2] + 0.3 * (vnoise((i as f64) * 0.77 + 55.0, t * 0.27) - 0.5) * 2.0;
        let l = (x * x + y * y + z * z).sqrt().max(1e-6);
        nodes.push([x / l, y / l, z / l]);
    }

    let projected: Vec<(f64, f64, f64)> = nodes
        .iter()
        .map(|n| pt.project(n[0], n[1], n[2]))
        .collect();

    let mut lines = Vec::new();
    for i in 0..node_n {
        for j in (i + 1)..node_n {
            let dx = nodes[i][0] - nodes[j][0];
            let dy = nodes[i][1] - nodes[j][1];
            let dz = nodes[i][2] - nodes[j][2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist >= thr {
                continue;
            }
            let (x1, y1, z1) = projected[i];
            let (x2, y2, z2) = projected[j];
            let depth = ((z1 + z2) / 2.0 + 1.0) / 2.0;
            lines.push(Line {
                x1,
                y1,
                x2,
                y2,
                white: 0.42,
                a: (1.0 - dist / thr) * (0.3 + 0.55 * depth),
                w: (0.8 * rs).max(0.6),
            });
        }
    }

    let mut dots = Vec::with_capacity(node_n + signals);
    for (i, &(px, py, z)) in projected.iter().enumerate() {
        let depth = (z + 1.0) / 2.0;
        let pulse = 1.0 + 0.25 * (t * 1.4 + (i as f64) * 2.7).sin();
        dots.push(Dot {
            x: px,
            y: py,
            z,
            r: (node_r + node_r_depth * depth) * pulse * rs,
            white: 0.55 - 0.45 * depth,
            a: 1.0,
        });
    }

    for s in 0..signals {
        let phase = t * 0.55 + (s as f64) * 7.31;
        let seg = phase.floor();
        let a = (hash_d(seg, (s as f64) * 3.1 + 1.7) * (node_n as f64)).floor() as usize;
        let b = (hash_d(seg, (s as f64) * 5.7 + 4.2) * (node_n as f64)).floor() as usize;
        if a == b || a >= node_n || b >= node_n {
            continue;
        }
        let f = frac(phase);
        let x = lerp(nodes[a][0], nodes[b][0], f);
        let y = lerp(nodes[a][1], nodes[b][1], f);
        let z = lerp(nodes[a][2], nodes[b][2], f);
        let l = (x * x + y * y + z * z).sqrt().max(1e-6);
        let (px, py, zr) = pt.project(x / l, y / l, z / l);
        let depth = (zr + 1.0) / 2.0;
        dots.push(Dot {
            x: px,
            y: py,
            z: zr,
            r: (node_r * 1.5 + node_r_depth * depth) * rs,
            white: 0.05,
            a: 0.5 + 0.5 * depth,
        });
    }

    finalize_frame(dots, lines, 0.3)
}

fn frame_braid(size: f64, t: f64) -> OrbFrame {
    let cx = size / 2.0;
    let cy = size / 2.0;
    let r = (size / 2.0) * 0.76;
    let pt = Proj::new(t * 0.4, 0.3, cx, cy, 1.0);
    let rs = radius_scale(size, 0.6);

    let ghost_n = 75_usize; // round(150 * 0.5)
    let strand_n = 26_usize; // round(52 * 0.5)
    let turns = 3.0;
    let mut dots = Vec::with_capacity(ghost_n + strand_n * 3);

    for i in 0..ghost_n {
        let d = fib_dir(i, ghost_n);
        let (px, py, z) = pt.project(d[0] * r, d[1] * r, d[2] * r);
        let depth = (z / r + 1.0) / 2.0;
        dots.push(Dot {
            x: px,
            y: py,
            z,
            r: 0.8 * rs,
            white: 0.78,
            a: 0.1 + 0.22 * depth,
        });
    }

    for s in 0..3 {
        let phase = (s as f64) / 3.0 * 2.0 * PI;
        for i in 0..strand_n {
            let u = (frac((i as f64) / (strand_n as f64) + t * 0.045) * 2.0 - 1.0) * 0.96;
            let surf = (1.0 - u * u).max(0.0).sqrt();
            let end_fade = ((1.0 - u.abs()) / 0.1).min(1.0);
            let a = u * PI * turns + phase;
            let weave = 1.0 + 0.075 * (u * PI * turns * 2.0 + phase * 2.0 + t * 0.8).sin();
            let rr = surf * r * weave;
            let (px, py, zr) = pt.project(a.cos() * rr, u * r * weave, a.sin() * rr);
            let depth = (zr / r + 1.0) / 2.0;
            dots.push(Dot {
                x: px,
                y: py,
                z: zr,
                r: (1.2 + 1.8 * depth) * rs,
                white: 0.55 - 0.45 * depth,
                a: end_fade * (0.45 + 0.55 * depth),
            });
        }
    }

    finalize_frame(dots, Vec::new(), 0.3)
}

fn frame_ribbon(size: f64, t: f64, face_on: bool) -> OrbFrame {
    let cx = size / 2.0;
    let cy = size / 2.0;
    let r = (size / 2.0) * 0.78;
    let spin = 0.0; // both ribbon and ring presets set spin: 0 at size 64
    let cam_tilt = 0.3;
    let pt = Proj::new(t * 0.1 * spin, cam_tilt, cx, cy, 1.0);
    let rs = radius_scale(size, 0.6);

    let (ghost_n, r_base, r_depth, band_mul, wob_mul) = if face_on {
        (0_usize, 1.1 * 0.956, 1.7 * 0.956, 3.627, 0.368)
    } else {
        (38_usize, 1.1 * 0.85, 1.7 * 0.85, 3.9, 1.0)
    };

    let base_lanes: f64 = 3.0; // Math.round(5 * Math.sqrt(0.25)) === 3
    let segs = 44_usize; // Math.round(88 * Math.sqrt(0.25)) === 44
    let lanes = ((base_lanes * band_mul).round() as usize).max(1);
    let mut dots = Vec::with_capacity(ghost_n + lanes * segs);

    for i in 0..ghost_n {
        let d = fib_dir(i, ghost_n);
        let (px, py, z) = pt.project(d[0] * r, d[1] * r, d[2] * r);
        let depth = (z / r + 1.0) / 2.0;
        dots.push(Dot {
            x: px,
            y: py,
            z,
            r: 0.8 * rs,
            white: 0.78,
            a: 0.1 + 0.22 * depth,
        });
    }

    let ya = t * 0.24 * spin;
    let ta = if face_on {
        -cam_tilt
    } else {
        0.55 + 0.3 * (t * 0.18).sin() * spin
    };
    let ux = ya.cos();
    let uy = 0.0;
    let uz = ya.sin();
    let vx = -uz * ta.sin();
    let vy = ta.cos();
    let vz = ux * ta.sin();
    let nx = uy * vz - uz * vy;
    let ny = uz * vx - ux * vz;
    let nz = ux * vy - uy * vx;

    let wob_amp = 0.23 * wob_mul;
    let base_r = if face_on {
        r / (1.0 + 0.85 * wob_amp)
    } else {
        r
    };
    let half_lanes = ((lanes - 1) as f64) / 2.0;
    let norm_denom = half_lanes.max(1.0);

    for w in 0..lanes {
        let lane_off = (w as f64 - half_lanes) * 0.075;
        let edge = (w as f64 - half_lanes).abs() / norm_denom;
        for k in 0..segs {
            let a = (k as f64) / (segs as f64) * 2.0 * PI;
            let wob = (0.16 * (a * 3.0 - t * 1.7 + (w as f64) * 0.22).sin()
                + 0.07 * (a * 5.0 + t * 1.1).sin())
                * wob_mul;
            let radial = if face_on { 1.0 + wob } else { 1.0 };
            let off = if face_on { lane_off } else { lane_off + wob };
            let x = ux * a.cos() + vx * a.sin() + nx * off;
            let y = uy * a.cos() + vy * a.sin() + ny * off;
            let z = uz * a.cos() + vz * a.sin() + nz * off;
            let l = (x * x + y * y + z * z).sqrt().max(1e-6);
            let rr = base_r * radial;
            let (px, py, zr) = pt.project((x / l) * rr, (y / l) * rr, (z / l) * rr);
            let depth = (zr / r + 1.0) / 2.0;
            dots.push(Dot {
                x: px,
                y: py,
                z: zr,
                r: (r_base + r_depth * depth) * (1.0 - 0.25 * edge) * rs,
                white: 0.52 - 0.44 * depth + 0.18 * edge,
                a: 0.4 + 0.6 * depth,
            });
        }
    }

    finalize_frame(dots, Vec::new(), 0.3)
}

fn poly_sample(verts: &[[f64; 2]], f: f64) -> [f64; 2] {
    let v = verts.len();
    let mut lengths = Vec::with_capacity(v);
    let mut total = 0.0;
    for i in 0..v {
        let a = verts[i];
        let b = verts[(i + 1) % v];
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        lengths.push(l);
        total += l;
    }
    let mut target = f * total;
    let mut i = 0;
    while i < v - 1 && target > lengths[i] {
        target -= lengths[i];
        i += 1;
    }
    let a = verts[i];
    let b = verts[(i + 1) % v];
    let ff = if lengths[i] > 0.0 {
        (target / lengths[i]).min(1.0)
    } else {
        0.0
    };
    [a[0] + (b[0] - a[0]) * ff, a[1] + (b[1] - a[1]) * ff]
}

fn sample_shape(shape_idx: usize, f: f64) -> [f64; 2] {
    match shape_idx {
        0 => {
            let a = -PI / 2.0 + f * 2.0 * PI;
            [a.cos() * 0.24, a.sin() * 0.24]
        }
        1 => {
            const TRI: [[f64; 2]; 3] = [[0.0, -0.26], [0.24, 0.16], [-0.24, 0.16]];
            poly_sample(&TRI, f)
        }
        _ => {
            const SQ: [[f64; 2]; 5] = [
                [0.0, -0.2],
                [0.2, -0.2],
                [0.2, 0.2],
                [-0.2, 0.2],
                [-0.2, -0.2],
            ];
            poly_sample(&SQ, f)
        }
    }
}

fn frame_morph(size: f64, t: f64) -> OrbFrame {
    const HOLD: f64 = 1.4;
    const MORPH: f64 = 0.9;
    const SEG: f64 = HOLD + MORPH;
    const K: usize = 3;

    let tc = t.rem_euclid(SEG * (K as f64));
    let k = ((tc / SEG).floor() as usize).min(K - 1);
    let local = tc - (k as f64) * SEG;
    let m = if local > HOLD {
        smooth_e((local - HOLD) / MORPH)
    } else {
        0.0
    };
    let sprd = 1.45;

    const SAMPLES: usize = 160;
    let mut pts = Vec::with_capacity(SAMPLES);
    for i in 0..SAMPLES {
        let f = (i as f64) / (SAMPLES as f64);
        let a = sample_shape(k, f);
        let b = sample_shape((k + 1) % K, f);
        pts.push([(a[0] + (b[0] - a[0]) * m) * sprd, (a[1] + (b[1] - a[1]) * m) * sprd]);
    }

    let mut lengths = Vec::with_capacity(SAMPLES);
    let mut total = 0.0;
    for i in 0..SAMPLES {
        let a = pts[i];
        let b = pts[(i + 1) % SAMPLES];
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        lengths.push(l);
        total += l;
    }

    let icon_d: f64 = 0.702;
    let n = ((34.0 * icon_d).round() as usize).max(6);
    let r_dot = 0.021 * 0.395;
    let re = r_dot * 1.35 * sprd;
    let pulse = 1.0 + 0.02 * (local * 3.1).sin();
    let c2 = size / 2.0;

    let mut dots = Vec::with_capacity(n);
    let mut seg = 0_usize;
    let mut acc = 0.0;
    for k2 in 0..n {
        let target = (k2 as f64) / (n as f64) * total;
        while seg < SAMPLES - 1 && acc + lengths[seg] < target {
            acc += lengths[seg];
            seg += 1;
        }
        let a = pts[seg];
        let b = pts[(seg + 1) % SAMPLES];
        let f = if lengths[seg] > 0.0 {
            ((target - acc) / lengths[seg]).min(1.0)
        } else {
            0.0
        };
        let x = (a[0] + (b[0] - a[0]) * f) * pulse;
        let y = (a[1] + (b[1] - a[1]) * f) * pulse;
        dots.push(Dot {
            x: c2 + x * size,
            y: c2 + y * size,
            z: 0.0,
            r: (re * size).max(0.35),
            white: 0.1,
            a: 1.0,
        });
    }

    finalize_frame(dots, Vec::new(), 0.25)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_states_generate_valid_frames() {
        for &state in &OrbState::ALL {
            let frame = generate_frame(state, 1.25, 1.0);
            assert!(
                !frame.dots.is_empty(),
                "State {:?} produced empty dots",
                state
            );
            for d in &frame.dots {
                assert!(d.x.is_finite() && d.y.is_finite() && d.z.is_finite());
                assert!(d.r > 0.0 && d.r.is_finite());
                assert!(d.a >= 0.02 && d.a <= 1.001);
            }
            for l in &frame.lines {
                assert!(l.x1.is_finite() && l.y1.is_finite() && l.x2.is_finite() && l.y2.is_finite());
                assert!(l.w > 0.0 && l.w.is_finite());
            }
        }
    }
}
