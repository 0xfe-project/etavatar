//! Zero-allocation parametric eye outline and face morphing (exact port of `faces.ts`).

use std::f64::consts::PI;

use crate::data::{FACE_INSPECTING, FACES, FaceEye};
use crate::math::{Vec2, clamp};

const LINE_STEPS: usize = 6;
const CAP_STEPS: usize = 4;
const CLOSED_EYE_RATIO: f64 = 0.42;
const OVAL_FULL: f64 = 0.08;
const INSPECT_TURN: f64 = 20.0;
const EYE_TURN: f64 = 18.38 * PI / 180.0;

pub const MAX_EYE_POINTS: usize = 64;

#[inline(always)]
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

#[inline(always)]
fn smoothstep(v: f64) -> f64 {
    let c = clamp(v, 0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

#[inline(always)]
fn has_oval(eye: &FaceEye) -> bool {
    eye.oval[0] > 1e-4 && eye.oval[1] > 1e-4
}

#[inline(always)]
fn oval_share_of(eye: &FaceEye) -> f64 {
    if eye.oval_mix >= 0.0 {
        eye.oval_mix
    } else {
        smoothstep(eye.oval[0].min(eye.oval[1]) / OVAL_FULL)
    }
}

#[inline(always)]
fn cubic_at(from: f64, first: f64, second: f64, to: f64, t: f64) -> f64 {
    let r = 1.0 - t;
    r * r * r * from + 3.0 * r * r * t * first + 3.0 * r * t * t * second + t * t * t * to
}

fn eye_line(path: &[f64; 18], scale: f64, out: &mut [Vec2; 21]) -> usize {
    let mut n = 0;
    for seg in 0..2 {
        let from = seg * 6;
        let to = from + 6;
        let start = if seg == 0 { 0 } else { 1 };
        for step in start..=LINE_STEPS {
            let t = (step as f64) / (LINE_STEPS as f64);
            out[n] = [
                scale
                    * cubic_at(
                        path[from],
                        path[from] + path[from + 4],
                        path[to] + path[to + 2],
                        path[to],
                        t,
                    ),
                scale
                    * cubic_at(
                        path[from + 1],
                        path[from + 1] + path[from + 5],
                        path[to + 1] + path[to + 3],
                        path[to + 1],
                        t,
                    ),
            ];
            n += 1;
        }
    }
    n
}

fn is_bent(eye: &FaceEye) -> bool {
    if has_oval(eye) {
        return false;
    }
    let mut line = [[0.0; 2]; 21];
    let n = eye_line(&eye.path, 1.0, &mut line);
    let [fx, fy] = line[0];
    let [lx, ly] = line[n - 1];
    let ax = lx - fx;
    let ay = ly - fy;
    let len2 = ax * ax + ay * ay;
    if len2 < 1e-8 {
        return false;
    }
    let mut farthest = 0.0f64;
    for &[x, y] in &line[..n] {
        let share = ((x - fx) * ax + (y - fy) * ay) / len2;
        farthest = farthest.max((x - (fx + share * ax)).hypot(y - (fy + share * ay)));
    }
    farthest > 0.012f64.max(eye.wid * 0.2)
}

#[derive(Clone, Copy)]
struct Capsule {
    center: Vec2,
    angle: f64,
    half_len: f64,
    half_wid: f64,
}

fn capsule_of(eye: &FaceEye) -> Capsule {
    let c = eye.tilt.cos();
    let s = eye.tilt.sin();
    if has_oval(eye) {
        let [across, up] = eye.oval;
        return Capsule {
            center: eye.off,
            angle: eye.tilt + if across >= up { PI * 0.5 } else { 0.0 },
            half_len: across.max(up),
            half_wid: across.min(up),
        };
    }
    let fx = eye.path[0];
    let fy = eye.path[1];
    let lx = eye.path[12];
    let ly = eye.path[13];
    let mx = (fx + lx) * 0.5;
    let my = (fy + ly) * 0.5;
    let reach = (lx - fx).hypot(ly - fy) * 0.5;
    Capsule {
        center: [eye.off[0] + mx * c + my * s, eye.off[1] - mx * s + my * c],
        angle: if reach < 1e-9 {
            eye.tilt
        } else {
            (lx - fx).atan2(ly - fy) + eye.tilt
        },
        half_len: reach + eye.wid,
        half_wid: eye.wid,
    }
}

fn capsule_eye(cap: Capsule, lid_y: f64, oval_mix: f64) -> FaceEye {
    let reach = (cap.half_len - cap.half_wid).max(0.0);
    let third = reach / 3.0;
    FaceEye {
        off: cap.center,
        tilt: cap.angle,
        wid: cap.half_wid,
        lid_y,
        oval: if oval_mix > 1e-4 {
            [cap.half_wid, cap.half_len]
        } else {
            [0.0, 0.0]
        },
        oval_mix: if oval_mix > 1e-4 { oval_mix } else { -1.0 },
        path: [
            0.0, -reach, 0.0, 0.0, 0.0, third, 0.0, 0.0, 0.0, -third, 0.0, third, 0.0, reach, 0.0,
            -third, 0.0, 0.0,
        ],
    }
}

fn turn_between(from: f64, to: f64) -> f64 {
    let mut t = to - from;
    while t > PI * 0.5 {
        t -= PI;
    }
    while t < -PI * 0.5 {
        t += PI;
    }
    t
}

fn capsule_between(from: Capsule, to: Capsule, p: f64) -> Capsule {
    Capsule {
        center: [
            mix(from.center[0], to.center[0], p),
            mix(from.center[1], to.center[1], p),
        ],
        angle: from.angle + turn_between(from.angle, to.angle) * p,
        half_len: mix(from.half_len, to.half_len, p).max(1e-4),
        half_wid: mix(from.half_wid, to.half_wid, p).max(1e-4),
    }
}

fn mix_eye_shapes(from: &FaceEye, to: &FaceEye, p: f64) -> FaceEye {
    let mut path = [0.0; 18];
    for i in 0..18 {
        path[i] = mix(from.path[i], to.path[i], p);
    }
    let oval_mix = if from.oval_mix >= 0.0 || to.oval_mix >= 0.0 {
        mix(oval_share_of(from), oval_share_of(to), p)
    } else {
        -1.0
    };
    FaceEye {
        off: [mix(from.off[0], to.off[0], p), mix(from.off[1], to.off[1], p)],
        tilt: mix(from.tilt, to.tilt, p),
        wid: mix(from.wid, to.wid, p),
        lid_y: mix(from.lid_y, to.lid_y, p),
        oval: [
            mix(from.oval[0], to.oval[0], p),
            mix(from.oval[1], to.oval[1], p),
        ],
        oval_mix,
        path,
    }
}

fn oval_morph(from: &FaceEye, to: &FaceEye, p: f64) -> FaceEye {
    if p <= 1e-4 {
        return *from;
    }
    if p >= 0.995 {
        return *to;
    }
    let start = oval_share_of(from);
    let towards = has_oval(to);
    let eased = if towards {
        1.0 - (1.0 - p).powi(3)
    } else {
        p.powi(3)
    };
    let share = start + (if towards { 1.0 } else { 0.0 } - start) * eased;
    capsule_eye(
        capsule_between(capsule_of(from), capsule_of(to), p),
        mix(from.lid_y, to.lid_y, p),
        share,
    )
}

fn capsule_morph(from: &FaceEye, to: &FaceEye, p: f64) -> FaceEye {
    if p >= 0.9999 {
        return *to;
    }
    let start = capsule_of(from);
    let end = capsule_of(to);
    let half_wid = mix(start.half_wid, end.half_wid, p).max(1e-4);
    let straight = mix(
        (start.half_len - start.half_wid).max(0.0),
        (end.half_len - end.half_wid).max(0.0),
        p,
    );
    let mut mid = capsule_between(start, end, p);
    mid.half_len = straight + half_wid;
    mid.half_wid = half_wid;
    capsule_eye(mid, mix(from.lid_y, to.lid_y, p), 0.0)
}

pub fn morph_eye_shapes(from: &[FaceEye; 2], to: &[FaceEye; 2], p: f64) -> [FaceEye; 2] {
    if p >= 1.0 {
        return *to;
    }
    let bent = is_bent(&from[0]) || is_bent(&from[1]) || is_bent(&to[0]) || is_bent(&to[1]);
    if bent {
        return [
            mix_eye_shapes(&from[0], &to[0], p),
            mix_eye_shapes(&from[1], &to[1], p),
        ];
    }
    let oval = has_oval(&from[0]) || has_oval(&from[1]) || has_oval(&to[0]) || has_oval(&to[1]);
    if oval {
        [
            oval_morph(&from[0], &to[0], p),
            oval_morph(&from[1], &to[1], p),
        ]
    } else {
        [
            capsule_morph(&from[0], &to[0], p),
            capsule_morph(&from[1], &to[1], p),
        ]
    }
}

#[inline(always)]
pub fn inspect_eye_scales(weight: f64, lean: f64) -> [f64; 2] {
    if weight <= 0.0 {
        return [1.0, 1.0];
    }
    let ratio = FACES[FACE_INSPECTING as usize].eyes[1].wid
        / FACES[FACE_INSPECTING as usize].eyes[0].wid;
    let share = (1.0 + clamp(lean, -1.0, 1.0)) * 0.5;
    [
        1.0 + (ratio.powf(share) - 1.0) * weight,
        1.0 + ((1.0 / ratio).powf(share) - 1.0) * weight,
    ]
}

#[inline(always)]
pub fn inspect_lean_of_turn(turn: f64) -> f64 {
    clamp(turn / INSPECT_TURN, -1.0, 1.0)
}

#[inline(always)]
pub fn eye_reach(gap: f64) -> f64 {
    EYE_TURN * gap
}

#[inline(always)]
pub fn eye_point_on_face(side: f64, outward: f64, up: f64, gap: f64) -> Vec2 {
    let turn = EYE_TURN * gap;
    let px = side * turn.sin();
    let pz = turn.cos();
    let reach = outward.hypot(up);
    if reach < 1e-9 {
        return [px, 0.0];
    }
    let along = reach.sin() / reach;
    [reach.cos() * px + along * outward * side * pz, -(along * up)]
}

fn stroke_outline(line: &[Vec2], radius: f64, out: &mut [Vec2; MAX_EYE_POINTS]) -> usize {
    let mut length = 0.0;
    for i in 1..line.len() {
        length += (line[i][0] - line[i - 1][0]).hypot(line[i][1] - line[i - 1][1]);
    }
    if length < 1e-6 {
        let steps = CAP_STEPS * 4;
        for step in 0..steps {
            let a = (step as f64) / (steps as f64) * 2.0 * PI;
            out[step] = [line[0][0] + a.cos() * radius, line[0][1] + a.sin() * radius];
        }
        return steps;
    }
    let last = line.len() - 1;
    let dir_at = |i: usize| -> Vec2 {
        let b = line[i.saturating_sub(1)];
        let a = line[(i + 1).min(last)];
        let x = a[0] - b[0];
        let y = a[1] - b[1];
        let s = x.hypot(y);
        if s == 0.0 { [1.0, 0.0] } else { [x / s, y / s] }
    };
    let mut n = 0;
    for i in 0..=last {
        let [dx, dy] = dir_at(i);
        out[n] = [line[i][0] - dy * radius, line[i][1] + dx * radius];
        n += 1;
    }
    let [ex, ey] = dir_at(last);
    let end_h = ey.atan2(ex);
    for step in 1..CAP_STEPS {
        let a = end_h + PI * 0.5 - (step as f64) / (CAP_STEPS as f64) * PI;
        out[n] = [line[last][0] + a.cos() * radius, line[last][1] + a.sin() * radius];
        n += 1;
    }
    for i in (0..=last).rev() {
        let [dx, dy] = dir_at(i);
        out[n] = [line[i][0] + dy * radius, line[i][1] - dx * radius];
        n += 1;
    }
    let [sx, sy] = dir_at(0);
    let start_h = (-sy).atan2(-sx);
    for step in 1..CAP_STEPS {
        let a = start_h + PI * 0.5 - (step as f64) / (CAP_STEPS as f64) * PI;
        out[n] = [line[0][0] + a.cos() * radius, line[0][1] + a.sin() * radius];
        n += 1;
    }
    n
}

/// Computes the 2D eye outline into `out` with zero heap allocations.
pub fn eye_outline(eye: &FaceEye, size: f64, lids: f64, out: &mut [Vec2; MAX_EYE_POINTS]) -> usize {
    let mut line = [[0.0; 2]; 21];
    let ln = eye_line(&eye.path, size, &mut line);
    let mut n = stroke_outline(&line[..ln], eye.wid * size, out);

    let oval_share = oval_share_of(eye);
    if oval_share > 0.0 {
        let rx = (eye.oval[0] * size).max(1e-6);
        let ry = (eye.oval[1] * size).max(1e-6);
        for pt in &mut out[..n] {
            let dist = pt[0].hypot(pt[1]).max(1e-6);
            let ux = pt[0] / dist;
            let uy = pt[1] / dist;
            let edge = 1.0 / (ux / rx).hypot(uy / ry);
            pt[0] = mix(pt[0], ux * edge, oval_share);
            pt[1] = mix(pt[1], uy * edge, oval_share);
        }
    }

    if lids > 1e-4 {
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for &[x, y] in &out[..n] {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let width = max_x - min_x;
        let open = max_y - min_y;
        let height = open + (CLOSED_EYE_RATIO * width - open) * lids.min(1.0);
        let cx = (min_x + max_x) * 0.5;
        let cy = (min_y + max_y) * 0.5;
        let radius = width.min(height) * 0.5;
        let reach = width.max(height) * 0.5 - radius;
        let bar = if height >= width {
            [[cx, cy - reach], [cx, cy + reach]]
        } else {
            [[cx - reach, cy], [cx + reach, cy]]
        };
        let mut tmp = [[0.0; 2]; MAX_EYE_POINTS];
        n = if reach < 1e-6 {
            stroke_outline(&[bar[0], bar[0]], radius, &mut tmp)
        } else {
            stroke_outline(&bar, radius, &mut tmp)
        };
        out[..n].copy_from_slice(&tmp[..n]);
    }

    let c = eye.tilt.cos();
    let s = eye.tilt.sin();
    for pt in &mut out[..n] {
        let x = pt[0];
        let y = pt[1] * eye.lid_y;
        pt[0] = x * c + y * s + eye.off[0];
        pt[1] = -x * s + y * c + eye.off[1];
    }
    n
}
