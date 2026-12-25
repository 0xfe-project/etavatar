//! Liquid drawing for the flat avatars: a body and everything that grows out of it are one signed
//! distance field, so ears, legs, drops and symbols share a single outline that necks, splits and
//! merges like water. The field is sampled on a small grid and its zero line traced into a path.
//!
//! Lengths are in body radii, centred on the canvas, y down; paths are emitted at [`UNIT`] per
//! radius.

use std::cell::RefCell;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use crate::catalog::shape_of_preset;
use crate::data::{ColorDef, PRESETS};
use crate::profile;
use crate::render::RenderSink;
use crate::shapes::{SHAPE_COUNT, SHAPE_SAMPLES, SHAPES};
use crate::solid::{self, Turned};

/// Canvas units per body radius, before the canvas is scaled to its size.
pub(crate) const UNIT: f32 = 120.0;
/// The field covers ± this many radii.
pub(crate) const HALF: f32 = 2.25;

pub(crate) type P = [f32; 2];

#[inline(always)]
pub(crate) fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Union of two distances with a liquid fillet of width `k`.
#[inline(always)]
pub(crate) fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

// ---------------------------------------------------------------- silhouettes as fields

const GRID: usize = 81;
const GRID_HALF: f32 = 2.0;

/// A body may reach this far before it acts smaller than it is.
const ROOM: f32 = 1.25;

/// Where a silhouette's eyes sit when not in the usual place, and what else its face carries.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FaceSpec {
    /// How much further apart than usual, and further down, in radii.
    pub dx: f32,
    pub dy: f32,
    /// Size of the eyes.
    pub scale: f32,
    /// A coloured ring round each pupil.
    pub iris: Option<[u8; 3]>,
    /// The corner of the mouth, where the sleeping bubble grows.
    pub mouth_corner: P,
    pub mark: Mark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    None,
    Beak,
    Muzzle,
    Smile,
}

const PLAIN_FACE: FaceSpec = FaceSpec {
    dx: 0.0,
    dy: 0.0,
    scale: 1.0,
    iris: None,
    mouth_corner: [-0.6, 0.42],
    mark: Mark::None,
};

pub(crate) fn face_of(id: &str) -> FaceSpec {
    match id {
        "chicken" => FaceSpec {
            mark: Mark::Beak,
            ..PLAIN_FACE
        },
        "dog" => FaceSpec {
            mark: Mark::Muzzle,
            ..PLAIN_FACE
        },
        "frog" => FaceSpec {
            dx: 0.11,
            dy: -0.32,
            scale: 0.86,
            iris: Some([47, 158, 99]),
            mouth_corner: [-0.72, 0.36],
            mark: Mark::Smile,
        },
        _ => PLAIN_FACE,
    }
}

/// A silhouette with its measures and its distance field, computed once per shape.
pub(crate) struct Silhouette {
    pub id: &'static str,
    pub radii: [f32; SHAPE_SAMPLES],
    /// The solid character it is the front of, by its place in the presets.
    pub solid: Option<usize>,
    /// How far the outline reaches below and above its centre.
    pub floor: f32,
    pub top: f32,
    pub mean: f32,
    /// How far it reaches, and how much smaller a wide one acts to leave room for what it grows and
    /// throws.
    pub reach: f32,
    pub fit: f32,
    /// Nearly round, or in pieces: nothing to stretch when it celebrates.
    pub plain: bool,
    pub face: FaceSpec,
    /// Where it looks and opens to speak, found the first time it does.
    pub speech: OnceLock<[f32; 3]>,
    grid: Box<[f32]>,
}

static SILHOUETTES: [OnceLock<Silhouette>; SHAPE_COUNT] = [const { OnceLock::new() }; SHAPE_COUNT];

static SOLIDS: [OnceLock<Silhouette>; PRESETS.len()] = [const { OnceLock::new() }; PRESETS.len()];

pub(crate) fn silhouette(index: usize) -> &'static Silhouette {
    SILHOUETTES[index].get_or_init(|| {
        let def = &SHAPES[index];
        Silhouette::measure(def.id, def.radii, None)
    })
}

/// The front of a solid character, which acts as the flat one of the same name does.
pub(crate) fn solid_silhouette(preset: usize) -> &'static Silhouette {
    SOLIDS[preset].get_or_init(|| {
        let front = Turned::looking(preset, 0.0, 0.0);
        let radii = std::array::from_fn(|i| {
            let (s, c) = (i as f32 / SHAPE_SAMPLES as f32 * TAU).sin_cos();
            let mut r = GRID_HALF;
            while r > 0.1 && front.distance(c * r, s * r) > 0.0 {
                r -= 0.004;
            }
            r
        });
        Silhouette::measure(SHAPES[shape_of_preset(preset)].id, radii, Some((preset, front)))
    })
}

impl Silhouette {
    fn measure(
        id: &'static str,
        radii: [f32; SHAPE_SAMPLES],
        solid: Option<(usize, Turned)>,
    ) -> Self {
        let mut pts = [[0.0f32; 2]; SHAPE_SAMPLES];
        let (mut floor, mut top, mut sum, mut max) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for (i, pt) in pts.iter_mut().enumerate() {
            let (s, c) = (i as f32 / SHAPE_SAMPLES as f32 * TAU).sin_cos();
            let r = radii[i];
            *pt = [c * r, s * r];
            floor = floor.max(s * r);
            top = top.max(-s * r);
            sum += r;
            max = max.max(r);
        }
        let mean = sum / SHAPE_SAMPLES as f32;
        let mut shape = Silhouette {
            id,
            radii,
            solid: solid.map(|(preset, _)| preset),
            floor,
            top,
            mean,
            reach: max,
            fit: (ROOM / max).min(1.0),
            plain: max - mean < 0.06 || max > ROOM,
            face: face_of(id),
            speech: OnceLock::new(),
            grid: Box::default(),
        };
        let mut grid = vec![0.0f32; GRID * GRID].into_boxed_slice();
        for j in 0..GRID {
            for i in 0..GRID {
                let x = -GRID_HALF + 2.0 * GRID_HALF * i as f32 / (GRID - 1) as f32;
                let y = -GRID_HALF + 2.0 * GRID_HALF * j as f32 / (GRID - 1) as f32;
                grid[j * GRID + i] = match &solid {
                    Some((_, front)) => front.distance(x, y),
                    None => {
                        let inside = x.hypot(y) < shape.radius(y.atan2(x));
                        let d = distance_to_ring(&pts, x, y);
                        if inside { -d } else { d }
                    }
                };
            }
        }
        shape.grid = grid;
        shape
    }

    /// The outline's radius at `angle`, between its samples.
    #[inline]
    pub fn radius(&self, angle: f32) -> f32 {
        let at = (angle / TAU).rem_euclid(1.0) * SHAPE_SAMPLES as f32;
        let i = at as usize % SHAPE_SAMPLES;
        lerp(
            self.radii[i],
            self.radii[(i + 1) % SHAPE_SAMPLES],
            at.fract(),
        )
    }

    /// Signed distance to the silhouette at rest, negative inside.
    #[inline]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        let cx = x.clamp(-GRID_HALF, GRID_HALF);
        let cy = y.clamp(-GRID_HALF, GRID_HALF);
        let step = (GRID - 1) as f32 / (2.0 * GRID_HALF);
        let (u, v) = ((cx + GRID_HALF) * step, (cy + GRID_HALF) * step);
        let (i, j) = ((u as usize).min(GRID - 2), (v as usize).min(GRID - 2));
        let (f, h, o) = (u - i as f32, v - j as f32, j * GRID + i);
        let above = lerp(self.grid[o], self.grid[o + 1], f);
        let below = lerp(self.grid[o + GRID], self.grid[o + GRID + 1], f);
        lerp(above, below, h) + (x - cx).hypot(y - cy)
    }

    /// How far the lowest point lies under the centre once turned by `spin` degrees.
    pub fn lowest(&self, spin: f32) -> f32 {
        let turn = spin.to_radians();
        (0..SHAPE_SAMPLES).fold(0.0f32, |m, i| {
            m.max((i as f32 / SHAPE_SAMPLES as f32 * TAU + turn).sin() * self.radii[i])
        })
    }
}

fn distance_to_ring(pts: &[P], x: f32, y: f32) -> f32 {
    let mut best = f32::INFINITY;
    for k in 0..pts.len() {
        let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let t =
            (((x - a[0]) * ex + (y - a[1]) * ey) / (ex * ex + ey * ey).max(1e-12)).clamp(0.0, 1.0);
        let (dx, dy) = (x - a[0] - ex * t, y - a[1] - ey * t);
        best = best.min(dx * dx + dy * dy);
    }
    best.sqrt()
}

// ---------------------------------------------------------------- limbs and drops

/// A limb of uneven thickness between two round ends `[x, y, radius]`; a drop when they coincide.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cone {
    a: [f32; 3],
    b: [f32; 3],
}

impl Cone {
    pub const NONE: Cone = Cone {
        a: [0.0, 0.0, -9.0],
        b: [0.0, 0.0, -9.0],
    };

    pub fn new(a: [f32; 3], b: [f32; 3]) -> Self {
        Cone { a, b }
    }

    pub fn ball(x: f32, y: f32, r: f32) -> Self {
        Cone {
            a: [x, y, r],
            b: [x, y, r],
        }
    }

    #[inline(always)]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        let ([ax, ay, ar], [bx, by, br]) = (self.a, self.b);
        let (ex, ey) = (bx - ax, by - ay);
        let len = ex * ex + ey * ey;
        let t = if len > 1e-9 {
            (((x - ax) * ex + (y - ay) * ey) / len).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (x - ax - ex * t).hypot(y - ay - ey * t) - lerp(ar, br, t)
    }
}

/// A handful of cones, kept on the stack.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cones<const N: usize> {
    items: [Cone; N],
    len: usize,
}

impl<const N: usize> Cones<N> {
    pub fn new() -> Self {
        Cones {
            items: [Cone::NONE; N],
            len: 0,
        }
    }

    pub fn push(&mut self, cone: Cone) {
        self.items[self.len] = cone;
        self.len += 1;
    }

    /// A bent limb along the curve `p0` → `p1` → `p2`, as `steps` cones; `r` is its radius at the
    /// root, the middle and the tip.
    pub fn limb(&mut self, p0: P, p1: P, p2: P, r: [f32; 3], steps: usize) {
        let at = |i: usize| {
            let t = i as f32 / steps as f32;
            let (a, b, c) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            [
                a * p0[0] + b * p1[0] + c * p2[0],
                a * p0[1] + b * p1[1] + c * p2[1],
                a * r[0] + b * r[1] + c * r[2],
            ]
        };
        for i in 0..steps {
            self.push(Cone::new(at(i), at(i + 1)));
        }
    }

    /// Distance to the nearest.
    #[inline(always)]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        self.items[..self.len]
            .iter()
            .fold(1e9f32, |d, c| d.min(c.distance(x, y)))
    }

    /// `d` with every cone flowing into it with a fillet of width `k`.
    #[inline(always)]
    pub fn flow_into(&self, d: f32, x: f32, y: f32, k: f32) -> f32 {
        self.items[..self.len]
            .iter()
            .fold(d, |d, c| smin(d, c.distance(x, y), k))
    }
}

/// Distance to a rounded upright bar centred at (`x0`, `y0`).
#[inline(always)]
pub(crate) fn bar(x0: f32, y0: f32, w: f32, h: f32, r: f32, x: f32, y: f32) -> f32 {
    let qx = (x - x0).abs() - w * 0.5 + r;
    let qy = (y - y0).abs() - h * 0.5 + r;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
}

// ---------------------------------------------------------------- tracing

#[derive(Default)]
struct Scratch {
    /// The field being drawn, and the one it flows from.
    field: Vec<f32>,
    from: Vec<f32>,
    /// For each cell edge the outline leaves by, the edge it goes on to.
    next: Vec<u32>,
    starts: Vec<u32>,
    line: Vec<P>,
}

thread_local! {
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::default());
}

const NO_EDGE: u32 = u32::MAX;
const BLOCK: usize = 8;

/// Cells across the field for a body of `radius_px`: fine enough that the outline is smooth.
pub(crate) fn cells_for(radius_px: f32) -> usize {
    ((2.0 * HALF * radius_px / 3.0) as usize).clamp(48, 184) / BLOCK * BLOCK
}

/// Samples `f` over the field. With `cull`, blocks the outline cannot cross take the value at their
/// centre; `slope` is how fast `f` may change per unit of length.
fn sample(field: &mut Vec<f32>, n: usize, cull: bool, slope: f32, f: impl Fn(f32, f32) -> f32) {
    let w = n + 1;
    let step = 2.0 * HALF / n as f32;
    field.clear();
    field.resize(w * w, 1.0);
    let reach = BLOCK as f32 * step * 0.75 * slope;
    let at = |i: usize| -HALF + i as f32 * step;
    // the outermost samples stay outside, so every outline closes
    for bj in (0..w).step_by(BLOCK) {
        for bi in (0..w).step_by(BLOCK) {
            let (rows, cols) = (
                bj.max(1)..(bj + BLOCK).min(n),
                bi.max(1)..(bi + BLOCK).min(n),
            );
            if cull {
                let mid = BLOCK as f32 * 0.5;
                let c = f(
                    -HALF + (bi as f32 + mid) * step,
                    -HALF + (bj as f32 + mid) * step,
                );
                if c.abs() > reach {
                    for j in rows {
                        field[j * w + cols.start..j * w + cols.end.max(cols.start)].fill(c);
                    }
                    continue;
                }
            }
            for j in rows {
                for i in cols.clone() {
                    field[j * w + i] = f(at(i), at(j));
                }
            }
        }
    }
}

/// Emits the zero line of the sampled field as the current path (marching squares).
fn trace<S: RenderSink>(sink: &mut S, scratch: &mut Scratch, n: usize) {
    let Scratch {
        field: v,
        next,
        starts,
        line,
        ..
    } = scratch;
    let w = n + 1;
    let step = 2.0 * HALF / n as f32;
    next.clear();
    next.resize(2 * w * w, NO_EDGE);
    starts.clear();
    let mut link = |from: usize, to: usize| {
        next[from] = to as u32;
        starts.push(from as u32);
    };
    // An edge is 2·cell for a cell's top side and 2·cell + 1 for its left side.
    for j in 0..n {
        for i in 0..n {
            let c = j * w + i;
            let (a, b) = (v[c] < 0.0, v[c + 1] < 0.0);
            let (e, d) = (v[c + w] < 0.0, v[c + w + 1] < 0.0);
            if a == b && b == d && d == e {
                continue;
            }
            let (top, left, right, bottom) = (2 * c, 2 * c + 1, 2 * (c + 1) + 1, 2 * (c + w));
            // Walking the cell clockwise, each run of inside corners is entered and left once.
            let sides = [(a, b, top), (b, d, right), (d, e, bottom), (e, a, left)];
            if a == d && b == e {
                if a {
                    link(top, left);
                    link(bottom, right);
                } else {
                    link(right, top);
                    link(left, bottom);
                }
                continue;
            }
            let entered = sides.iter().find(|(p, q, _)| !p && *q);
            let left_by = sides.iter().find(|(p, q, _)| *p && !q);
            if let (Some(entered), Some(left_by)) = (entered, left_by) {
                link(left_by.2, entered.2);
            }
        }
    }
    let point = |edge: usize| -> P {
        let c = edge >> 1;
        let (i, j) = ((c % w) as f32, (c / w) as f32);
        let a = v[c];
        let (x, y) = if edge & 1 == 1 {
            (i, j + a / (a - v[c + w]))
        } else {
            (i + a / (a - v[c + 1]), j)
        };
        [(-HALF + x * step) * UNIT, (-HALF + y * step) * UNIT]
    };
    sink.begin_path();
    for &start in starts.iter() {
        if next[start as usize] == NO_EDGE {
            continue;
        }
        line.clear();
        let mut edge = start as usize;
        while next[edge] != NO_EDGE {
            line.push(point(edge));
            let to = next[edge] as usize;
            next[edge] = NO_EDGE;
            edge = to;
        }
        smooth_loop(sink, line);
    }
}

/// Adds a closed loop to the path, rounded through the midpoints of its sides.
fn smooth_loop<S: RenderSink>(sink: &mut S, line: &[P]) {
    let m = line.len();
    if m < 4 {
        return;
    }
    let mid = |i: usize| {
        let (p, q) = (line[i % m], line[(i + 1) % m]);
        [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5]
    };
    let mut from = mid(0);
    sink.move_to(from[0], from[1]);
    for i in 1..=m {
        let to = mid(i);
        quadratic(sink, from, line[i % m], to);
        from = to;
    }
    sink.close_path();
}

pub(crate) fn quadratic<S: RenderSink>(sink: &mut S, from: P, by: P, to: P) {
    const K: f32 = 2.0 / 3.0;
    sink.cubic_to(
        lerp(from[0], by[0], K),
        lerp(from[1], by[1], K),
        lerp(to[0], by[0], K),
        lerp(to[1], by[1], K),
        to[0],
        to[1],
    );
}

// ---------------------------------------------------------------- eyes

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EyeKind {
    Pill,
    Wide,
    Line,
    Dot,
    Happy,
    Sad,
    Cross,
    Hidden,
}

/// One eye, placed on the canvas.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Eye {
    pub at: P,
    /// The size of the body it sits on, across and down, and its own.
    pub stretch: P,
    pub scale: f32,
    pub tilt: f32,
    pub kind: EyeKind,
    /// How shut it is, 0 to 1.
    pub lids: f32,
    pub iris: Option<[u8; 3]>,
}

impl Eye {
    pub const WIDTH: f32 = 0.175;
    pub const HEIGHT: f32 = 0.41;

    fn draw<S: RenderSink>(&self, sink: &mut S, ink: [u8; 3]) {
        if self.kind == EyeKind::Hidden {
            return;
        }
        let w = Self::WIDTH * UNIT * self.scale;
        let h = Self::HEIGHT * UNIT * self.scale;
        sink.save();
        let (s, c) = self.tilt.sin_cos();
        let [kx, ky] = self.stretch;
        sink.transform([
            c * kx,
            s * kx,
            -s * ky,
            c * ky,
            self.at[0] * UNIT,
            self.at[1] * UNIT,
        ]);
        if let (Some(iris), EyeKind::Pill, true) = (self.iris, self.kind, self.lids < 0.6) {
            sink.fill_rgb(iris);
            sink.begin_path();
            sink.ellipse(0.0, 0.0, w * 1.25, h * 0.64, 0.0, 0.0, TAU);
            sink.close_path();
            sink.fill();
        }
        sink.fill_rgb(ink);
        sink.stroke_rgb(ink);
        sink.line_round();
        // the shapes that have no lids shut by flattening
        if !matches!(self.kind, EyeKind::Pill | EyeKind::Wide) && self.lids > 0.0 {
            sink.scale(1.0, 1.0 - 0.85 * self.lids.min(1.0));
        }
        match self.kind {
            EyeKind::Pill | EyeKind::Wide => {
                let w = if self.kind == EyeKind::Wide {
                    w * 1.5
                } else {
                    w
                };
                let open = (h * (1.0 - self.lids.clamp(0.0, 1.0))).max(w * 0.4);
                pill(sink, w, open, (h - open) * 0.35);
                sink.fill();
            }
            EyeKind::Line => {
                sink.line_width(w * 0.75);
                sink.begin_path();
                sink.move_to(-w * 0.9, h * 0.1);
                sink.line_to(w * 0.9, h * 0.1);
                sink.stroke();
            }
            EyeKind::Dot => {
                sink.begin_path();
                sink.arc(0.0, 0.0, w * 0.62, 0.0, TAU);
                sink.close_path();
                sink.fill();
            }
            EyeKind::Happy | EyeKind::Sad => {
                let (y, from, to) = if self.kind == EyeKind::Happy {
                    (h * 0.2, PI * 1.15, PI * 1.85)
                } else {
                    (-h * 0.25, PI * 0.15, PI * 0.85)
                };
                sink.line_width(w * 0.8);
                sink.begin_path();
                sink.move_to(w * 1.1 * from.cos(), y + w * 1.1 * from.sin());
                sink.arc(0.0, y, w * 1.1, from, to);
                sink.stroke();
            }
            EyeKind::Cross => {
                let d = w * 0.85;
                sink.line_width(w * 0.7);
                for s in [-1.0, 1.0] {
                    sink.begin_path();
                    sink.move_to(-d, -d * s);
                    sink.line_to(d, d * s);
                    sink.stroke();
                }
            }
            EyeKind::Hidden => {}
        }
        sink.restore();
    }
}

/// An upright pill `w` by `h` centred at (0, `y`), as the current path. Lying down when wider.
fn pill<S: RenderSink>(sink: &mut S, w: f32, h: f32, y: f32) {
    sink.begin_path();
    let r = w.min(h) * 0.5;
    if h >= w {
        let e = h * 0.5 - r;
        sink.move_to(-r, y - e);
        sink.arc(0.0, y - e, r, PI, TAU);
        sink.line_to(r, y + e);
        sink.arc(0.0, y + e, r, 0.0, PI);
    } else {
        let e = w * 0.5 - r;
        sink.move_to(e, y - r);
        sink.arc(e, y, r, -PI * 0.5, PI * 0.5);
        sink.line_to(-e, y + r);
        sink.arc(-e, y, r, PI * 0.5, PI * 1.5);
    }
    sink.close_path();
}

// ---------------------------------------------------------------- the marks on some faces

/// Where a face's mark sits: the point between the eyes, the body's turn and its stretch.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MarkAt {
    pub at: P,
    pub turn: f32,
    pub stretch: P,
    pub mouth_open: bool,
    /// How far the face has turned to its side to speak, 0 to 1, and how far its jaws are apart.
    pub aside: f32,
    pub jaws: f32,
    /// How far a solid head is turned: its eyes look this far aside and down.
    pub looks: P,
}

impl MarkAt {
    /// Where a point of the mark is on the canvas.
    pub fn on_canvas(&self, [x, y]: P) -> P {
        let (s, c) = self.turn.sin_cos();
        let (x, y) = (x * self.stretch[0], y * self.stretch[1]);
        [self.at[0] + x * c - y * s, self.at[1] + x * s + y * c]
    }

    /// Moves the sink to the mark's own place.
    pub fn enter<S: RenderSink>(&self, sink: &mut S) {
        let (s, c) = self.turn.sin_cos();
        let ([kx, ky], [x, y]) = (self.stretch, self.at);
        sink.transform([c * kx, s * kx, -s * ky, c * ky, x * UNIT, y * UNIT]);
    }

    fn between(a: &MarkAt, b: &MarkAt, k: f32) -> MarkAt {
        let mix = |a: P, b: P| [lerp(a[0], b[0], k), lerp(a[1], b[1], k)];
        MarkAt {
            at: mix(a.at, b.at),
            turn: profile::turn_between(a.turn, b.turn, k),
            stretch: mix(a.stretch, b.stretch),
            mouth_open: false,
            aside: lerp(a.aside, b.aside, k),
            jaws: lerp(a.jaws, b.jaws, k),
            looks: [0.0, 0.0],
        }
    }
}

pub(crate) fn tint(rgb: [u8; 3], k: f32) -> [u8; 3] {
    rgb.map(|v| (v as f32 + (255.0 - v as f32) * k).round() as u8)
}

fn oval<S: RenderSink>(sink: &mut S, y: f32, rx: f32, ry: f32) {
    sink.begin_path();
    sink.ellipse(0.0, y * UNIT, rx * UNIT, ry * UNIT, 0.0, 0.0, TAU);
    sink.close_path();
    sink.fill();
}

/// Paints what the face of `shape` carries besides its eyes.
fn draw_features<S: RenderSink>(
    sink: &mut S,
    shape: &Silhouette,
    place: MarkAt,
    color: &ColorDef,
) {
    let Some(preset) = shape.solid else {
        return draw_mark(sink, shape.face.mark, place, color);
    };
    let turned = Turned::looking(preset, place.looks[0], place.looks[1]);
    let from = between(turned.eyes(1.0).map(|seat| seat.at));
    if place.mouth_open {
        draw_mark(sink, shape.face.mark, as_flat(shape, place), color);
    } else {
        solid::draw_details(sink, &turned, from, place, color.body_rgb, color.eye_rgb);
    }
}

/// Where a flat mark goes so that its mouth is over that of the solid face at `place`.
fn as_flat(shape: &Silhouette, place: MarkAt) -> MarkAt {
    let turned = |preset| Turned::looking(preset, place.looks[0], place.looks[1]);
    let Some(turned) = shape.solid.map(turned).filter(|_| place.aside == 0.0) else {
        return place;
    };
    let Some(mouth) = solid::mouth(&turned) else {
        return place;
    };
    let from = between(turned.eyes(1.0).map(|seat| seat.at));
    let at = place.on_canvas([mouth[0] - from[0], mouth[1] - from[1] - 0.44]);
    MarkAt { at, ..place }
}

pub(crate) fn between([a, b]: [P; 2]) -> P {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

pub(crate) fn draw_mark<S: RenderSink>(sink: &mut S, mark: Mark, place: MarkAt, color: &ColorDef) {
    if mark == Mark::None {
        return;
    }
    let p = |x: f32, y: f32| [x * UNIT, y * UNIT];
    sink.save();
    let (s, c) = place.turn.sin_cos();
    let [kx, ky] = place.stretch;
    let [x, y] = p(place.at[0], place.at[1]);
    sink.transform([c * kx, s * kx, -s * ky, c * ky, x, y]);
    match mark {
        Mark::None => {}
        Mark::Beak => {
            sink.fill_rgb(tint(color.body_rgb, 0.72));
            let corners = [[-0.17, 0.17], [0.17, 0.17], [0.0, 0.42]].map(|[x, y]| p(x, y));
            let bends = [[0.0, 0.02], [0.05, 0.36], [-0.05, 0.36]].map(|[x, y]| p(x, y));
            sink.begin_path();
            sink.move_to(corners[0][0], corners[0][1]);
            for i in 0..3 {
                quadratic(sink, corners[i], bends[i], corners[(i + 1) % 3]);
            }
            sink.close_path();
            sink.fill();
        }
        Mark::Muzzle => {
            sink.fill_rgb(tint(color.body_rgb, 0.55));
            if place.mouth_open {
                oval(sink, 0.46, 0.44, 0.38);
                sink.fill_rgb(color.eye_rgb);
                oval(sink, 0.24, 0.13, 0.08);
                let r = 0.24 * UNIT;
                let ([l, t], [e, b]) = (p(-0.29, 0.4), p(0.29, 0.76));
                sink.begin_path();
                sink.move_to(l, t);
                sink.line_to(e, t);
                sink.line_to(e, b - r);
                sink.arc(e - r, b - r, r, 0.0, PI * 0.5);
                sink.line_to(l + r, b);
                sink.arc(l + r, b - r, r, PI * 0.5, PI);
                sink.close_path();
                sink.fill();
                sink.fill_rgb([255, 255, 255]);
                let ([l, t], [e, b]) = (p(-0.24, 0.4), p(0.24, 0.52));
                sink.begin_path();
                sink.move_to(l, t);
                for [x, y] in [[e, t], [e, b], [l, b]] {
                    sink.line_to(x, y);
                }
                sink.close_path();
                sink.fill();
            } else {
                oval(sink, 0.42, 0.36, 0.27);
                sink.fill_rgb(color.eye_rgb);
                oval(sink, 0.27, 0.13, 0.09);
            }
        }
        Mark::Smile => {
            sink.fill_rgb(color.eye_rgb);
            sink.stroke_rgb(color.eye_rgb);
            sink.line_round();
            sink.begin_path();
            if place.mouth_open {
                let (l, r) = (p(-0.42, 0.42), p(0.42, 0.42));
                sink.move_to(l[0], l[1]);
                quadratic(sink, l, p(0.0, 0.52), r);
                let (a, b) = (p(0.36, 1.06), p(-0.36, 1.06));
                sink.cubic_to(a[0], a[1], b[0], b[1], l[0], l[1]);
                sink.close_path();
                sink.fill();
            } else {
                let (l, r) = (p(-0.32, 0.48), p(0.32, 0.48));
                sink.line_width(0.075 * UNIT);
                sink.move_to(l[0], l[1]);
                quadratic(sink, l, p(0.0, 0.62), r);
                sink.stroke();
            }
        }
    }
    sink.restore();
}

// ---------------------------------------------------------------- the pen

/// The eyes and mark of the pose being left, to close before the new ones open.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Look {
    pub eyes: [Eye; 2],
    pub mark: Option<MarkAt>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Nothing is painted: the body becomes the field the next pose flows from.
    Leaving,
    /// Painted; the body is `k` of the way from the field left behind.
    Arriving(f32),
}

/// Draws one pose: layers behind, the body, the face on it, layers in front.
pub(crate) struct Pen<'a, S: RenderSink> {
    pub sink: &'a mut S,
    pub color: &'a ColorDef,
    pub shape: &'static Silhouette,
    cells: usize,
    stage: Stage,
    left: Option<Look>,
}

impl<'a, S: RenderSink> Pen<'a, S> {
    pub fn new(
        sink: &'a mut S,
        color: &'a ColorDef,
        shape: &'static Silhouette,
        cells: usize,
    ) -> Self {
        Pen {
            sink,
            color,
            shape,
            cells,
            stage: Stage::Arriving(1.0),
            left: None,
        }
    }

    /// Records what is drawn next as the pose being left.
    pub fn leave(&mut self) {
        self.stage = Stage::Leaving;
    }

    /// Paints what is drawn next, `k` of the way from the pose left.
    pub fn arrive(&mut self, k: f32) {
        self.stage = Stage::Arriving(k);
    }

    /// How present the things around the body are: they come in as the body arrives.
    fn presence(&self) -> f32 {
        match self.stage {
            Stage::Leaving => 0.0,
            Stage::Arriving(k) => ((k - 0.4) / 0.6).clamp(0.0, 1.0),
        }
    }

    /// A layer of its own, `whiten` of the way from the body's colour to white.
    pub fn layer(&mut self, whiten: f32, alpha: f32, f: impl Fn(f32, f32) -> f32) {
        let alpha = alpha * self.presence();
        if alpha <= 0.0 {
            return;
        }
        SCRATCH.with_borrow_mut(|scratch| {
            sample(&mut scratch.field, self.cells, true, 1.0, f);
            trace(self.sink, scratch, self.cells);
        });
        self.sink.save();
        self.sink.global_alpha(alpha);
        self.sink.fill_rgb(tint(self.color.body_rgb, whiten));
        self.sink.fill();
        self.sink.restore();
    }

    /// The body, left as the current path. `slope` is how fast `f` may change per unit of length.
    pub fn body(&mut self, slope: f32, f: impl Fn(f32, f32) -> f32) {
        let rgb = self.color.body_rgb;
        self.trace_body(slope, f);
        if self.stage != Stage::Leaving {
            self.sink.fill_rgb(rgb);
            self.sink.fill();
        }
    }

    /// The body painted by `paint`, which finds it as the current path; then the path once more.
    pub fn body_with(
        &mut self,
        slope: f32,
        f: impl Fn(f32, f32) -> f32 + Copy,
        paint: impl FnOnce(&mut S),
    ) {
        self.trace_body(slope, f);
        if self.stage != Stage::Leaving {
            self.sink.save();
            paint(self.sink);
            self.sink.restore();
            self.retrace();
        }
    }

    fn retrace(&mut self) {
        SCRATCH.with_borrow_mut(|scratch| trace(self.sink, scratch, self.cells));
    }

    fn trace_body(&mut self, slope: f32, f: impl Fn(f32, f32) -> f32) {
        SCRATCH.with_borrow_mut(|scratch| match self.stage {
            Stage::Leaving => sample(&mut scratch.from, self.cells, false, slope, f),
            Stage::Arriving(k) => {
                let whole = k >= 1.0 || scratch.from.len() != (self.cells + 1) * (self.cells + 1);
                sample(&mut scratch.field, self.cells, whole, slope, f);
                if !whole {
                    for (to, from) in scratch.field.iter_mut().zip(&scratch.from) {
                        *to = lerp(*from, *to, k);
                    }
                }
                trace(self.sink, scratch, self.cells);
            }
        });
    }

    /// The face, clipped to the body just drawn.
    pub fn face(&mut self, look: Look) {
        let k = match self.stage {
            Stage::Leaving => {
                self.left = Some(look);
                return;
            }
            Stage::Arriving(k) => k,
        };
        // a mouth that turns to the side, or back, slides there
        let mark = match (self.left.and_then(|left| left.mark), look.mark) {
            (Some(a), Some(b)) if k < 1.0 && a.aside != b.aside => {
                let [a, b] = [a, b].map(|mark| as_flat(self.shape, mark));
                Some(MarkAt::between(&a, &b, k))
            }
            _ => None,
        };
        let (mut look, shut) = match self.left {
            Some(left) if k < 0.5 => (left, k * 2.0),
            Some(_) if k < 1.0 => (look, 2.0 - k * 2.0),
            _ => (look, 0.0),
        };
        look.mark = mark.or(look.mark);
        self.draw_look(look, shut);
    }

    /// Draws `look` with its eyes at least `shut`, clipped to the current path.
    pub fn draw_look(&mut self, look: Look, shut: f32) {
        let solid = self.shape.solid.is_some();
        let kind = self.shape.face.mark;
        let aside = look.mark.filter(|mark| mark.aside > 0.0);
        let front = look.mark.filter(|mark| mark.aside == 0.0);
        self.sink.save();
        self.sink.clip();
        if let Some(mark) = front.filter(|_| !solid) {
            draw_features(self.sink, self.shape, mark, self.color);
        }
        if let Some(mark) = aside {
            profile::paint_mouth(self.sink, kind, &mark, self.color);
        }
        for mut eye in look.eyes {
            eye.lids = eye.lids.max(shut);
            eye.draw(self.sink, self.color.eye_rgb);
        }
        self.sink.restore();
        // a beak or a muzzle stands out of a solid face
        if let Some(mark) = front.filter(|_| solid) {
            draw_features(self.sink, self.shape, mark, self.color);
        }
        if let Some(mark) = aside {
            profile::paint_nose(self.sink, kind, &mark, self.color);
        }
    }

    /// Paints around the body with the plain sink, faded in as the body arrives.
    pub fn around(&mut self, alpha: f32, paint: impl FnOnce(&mut S, &ColorDef)) {
        let alpha = alpha * self.presence();
        if alpha > 0.0 {
            self.sink.save();
            self.sink.global_alpha(alpha);
            paint(self.sink, self.color);
            self.sink.restore();
        }
    }
}
