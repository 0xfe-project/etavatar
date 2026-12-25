//! A solid character as a body for the liquid motions: its parts are projected with the head turned
//! the way the pose looks, and their union takes the place of a flat silhouette. The eyes and the
//! details of the face sit where they are on the solid, so they turn with it.
//!
//! Lengths are in units of [`UNIT`], y down, as in `liquid.rs`.

use std::f32::consts::TAU;

use crate::data::{BodyNodeDef, ColorDef, PRESETS, PresetDef, Tone};
use crate::engine::EngineFrame;
use crate::faces::eye_point_on_face;
use crate::flat::Motion;
use crate::liquid::{
    Eye, EyeKind, Look, MarkAt, P, Pen, UNIT, between, cells_for, lerp, smin, solid_silhouette,
    tint,
};
use crate::math::{
    Quat, Vec3, mul_quat, quat_from_axis_angle, quat_from_euler, quat_to_euler, radians,
    rotate_quat,
};
use crate::motions::FlatPlayer;
use crate::render::{
    RenderSink, SMILE_FACING, SMILE_POINTS, SMILE_WIDTH, head_of, render_avatar_frame,
    scene_transform,
};
use crate::surfaces::{
    FrontSampler, PoseTransform, SILHOUETTE_SAMPLES, SurfaceConfig, SurfaceType,
    compute_silhouette, projected_ellipsoid,
};

const MAX_PARTS: usize = 10;
const ROUND_SAMPLES: usize = 48;
/// Parts meet with a fillet this wide.
const JOIN: f32 = 0.015;
/// How far the head turns, in radians, for eyes that look one body radius aside.
const TURN: f32 = 1.7;
const MOST_TURN: f32 = 0.75;

/// The outline of one part on the canvas.
#[derive(Clone, Copy)]
enum Part {
    Ellipse {
        at: P,
        r: P,
        turn: P,
    },
    /// Convex, by its radius at even angles round `at`; `slope` turns a difference in radius into a
    /// distance.
    Round {
        at: P,
        radii: [f32; ROUND_SAMPLES],
        slope: [f32; ROUND_SAMPLES],
    },
}

impl Part {
    fn new(pose: &PoseTransform, surface: &SurfaceConfig) -> Part {
        if surface.kind == SurfaceType::Sphere {
            let axes = [
                surface.width * 0.5,
                surface.height * 0.5,
                surface.depth * 0.5,
            ];
            if let Some(e) = projected_ellipsoid(pose, axes, [0.0; 3]) {
                let (s, c) = (e.rotation as f32).sin_cos();
                return Part::Ellipse {
                    at: [e.cx as f32 / UNIT, e.cy as f32 / UNIT],
                    r: [e.rx as f32 / UNIT, e.ry as f32 / UNIT],
                    turn: [s, c],
                };
            }
        }
        let mut ring = [[0.0f64; 2]; SILHOUETTE_SAMPLES];
        let n = compute_silhouette(pose, surface, &mut ring);
        let ring = ring.map(|p| p.map(|v| v as f32 / UNIT));
        let at = [0, 1].map(|k| ring[..n].iter().map(|p| p[k]).sum::<f32>() / n as f32);
        let mut radii = [0.0f32; ROUND_SAMPLES];
        for (i, r) in radii.iter_mut().enumerate() {
            let (s, c) = (i as f32 / ROUND_SAMPLES as f32 * TAU).sin_cos();
            // where the ray leaves the ring
            for k in 0..n {
                let (a, b) = (ring[k], ring[(k + 1) % n]);
                let (ax, ay) = (a[0] - at[0], a[1] - at[1]);
                let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
                let across = c * ey - s * ex;
                if across.abs() < 1e-9 {
                    continue;
                }
                let along = (ax * ey - ay * ex) / across;
                let share = (ax * s - ay * c) / across;
                if along > 0.0 && (-1e-4..=1.0001).contains(&share) {
                    *r = r.max(along);
                }
            }
        }
        let step = TAU / ROUND_SAMPLES as f32;
        let slope = std::array::from_fn(|i| {
            let (before, after) = (
                radii[(i + ROUND_SAMPLES - 1) % ROUND_SAMPLES],
                radii[(i + 1) % ROUND_SAMPLES],
            );
            1.0 / (1.0 + ((after - before) / (2.0 * step * radii[i].max(1e-3))).powi(2)).sqrt()
        });
        Part::Round { at, radii, slope }
    }

    #[inline]
    fn distance(&self, x: f32, y: f32) -> f32 {
        match self {
            Part::Ellipse {
                at,
                r,
                turn: [s, c],
            } => {
                let (dx, dy) = (x - at[0], y - at[1]);
                let (a, b) = (dx * c + dy * s, -dx * s + dy * c);
                let (u, v) = (a / r[0], b / r[1]);
                let near = u.hypot(v);
                let steep = (u / r[0]).hypot(v / r[1]);
                if steep < 1e-3 {
                    -r[0].min(r[1])
                } else {
                    near * (near - 1.0) / steep
                }
            }
            Part::Round { at, radii, slope } => {
                let (dx, dy) = (x - at[0], y - at[1]);
                let t = (dy.atan2(dx) / TAU).rem_euclid(1.0) * ROUND_SAMPLES as f32;
                let (i, f) = (t as usize % ROUND_SAMPLES, t.fract());
                let j = (i + 1) % ROUND_SAMPLES;
                (dx.hypot(dy) - lerp(radii[i], radii[j], f)) * lerp(slope[i], slope[j], f)
            }
        }
    }
}

/// Where an eye sits, and how the surface there shortens it across and down.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seat {
    pub at: P,
    pub stretch: P,
}

/// A solid character with its head turned one way.
#[derive(Clone, Copy)]
pub(crate) struct Turned {
    preset: &'static PresetDef,
    head: Quat,
    parts: [Part; MAX_PARTS],
    count: usize,
}

fn part_pose(node: &BodyNodeDef, head: Quat, perspective: f64) -> PoseTransform {
    let [x, y, z] = node.rotation.map(radians);
    PoseTransform::new(
        mul_quat(head, quat_from_euler(x, y, z)),
        rotate_quat(head, node.position),
        perspective,
    )
}

impl Turned {
    /// The head turned so that its eyes look `ex` aside and `ey` down, in body radii.
    pub fn looking(preset: usize, ex: f32, ey: f32) -> Turned {
        let turn = |v: f32| (v * TURN).clamp(-MOST_TURN, MOST_TURN) as f64;
        Turned::new(
            preset,
            mul_quat(
                quat_from_axis_angle([0.0, 1.0, 0.0], turn(ex)),
                quat_from_axis_angle([1.0, 0.0, 0.0], -turn(ey)),
            ),
        )
    }

    pub fn new(preset: usize, head: Quat) -> Turned {
        let preset = &PRESETS[preset];
        let perspective = preset.face.perspective;
        let whole = Part::new(
            &PoseTransform::new(head, [0.0; 3], perspective),
            &preset.primary,
        );
        let mut parts = [whole; MAX_PARTS];
        let mut count = 1;
        for node in preset.nodes.iter().take(MAX_PARTS - 1) {
            parts[count] = Part::new(&part_pose(node, head, perspective), &node.surface);
            count += 1;
        }
        Turned {
            preset,
            head,
            parts,
            count,
        }
    }

    #[inline]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        self.parts[1..self.count]
            .iter()
            .fold(self.parts[0].distance(x, y), |d, p| {
                smin(d, p.distance(x, y), JOIN)
            })
    }

    fn face_radius(&self) -> f64 {
        self.preset.primary.width.min(self.preset.primary.height) * 0.5
    }

    fn pose(&self) -> PoseTransform {
        PoseTransform::new(self.head, [0.0; 3], self.preset.face.perspective)
    }

    /// The eyes, `gap` times as far apart as the character has them.
    pub fn eyes(&self, gap: f32) -> [Seat; 2] {
        let face = &self.preset.face;
        let radius = self.face_radius();
        let (sampler, poses) = match self.preset.features.eye_nodes {
            None => (FrontSampler::new(&self.preset.primary), [self.pose(); 2]),
            Some(on) => (
                FrontSampler::new(&self.preset.nodes[on[0]].surface),
                on.map(|i| part_pose(&self.preset.nodes[i], self.head, face.perspective)),
            ),
        };
        let own = self.preset.features.eye_nodes.is_some();
        [0, 1].map(|i| {
            let side = if i == 0 { -1.0 } else { 1.0 };
            let x = if own {
                0.0
            } else {
                eye_point_on_face(side, 0.0, 0.0, face.eye_gap * gap as f64)[0] * radius
            };
            let y = face.eye_shift_y * radius;
            let at = |x: f64, y: f64| -> P {
                poses[i]
                    .project_local(sampler.sample(x, y).point)
                    .map(|v| v as f32 / UNIT)
            };
            const NEAR: f64 = 4.0;
            let ends = [
                at(x - NEAR, y),
                at(x + NEAR, y),
                at(x, y - NEAR),
                at(x, y + NEAR),
            ];
            let size = |a: P, b: P| (b[0] - a[0]).hypot(b[1] - a[1]) * UNIT / (2.0 * NEAR as f32);
            Seat {
                at: at(x, y),
                stretch: [size(ends[0], ends[1]), size(ends[2], ends[3])],
            }
        })
    }

    /// The size of the eyes next to those of a flat avatar, across and down.
    pub fn eye_scale(&self) -> P {
        let radius = self.face_radius() as f32 / UNIT;
        let face = &self.preset.face;
        [
            0.26 * radius * face.eye_width as f32 / Eye::WIDTH,
            0.57 * radius * face.eye_height as f32 / Eye::HEIGHT,
        ]
    }
}

/// Paints the details of a solid face round the point between its eyes, as [`MarkAt`] places it.
pub(crate) fn draw_details<S: RenderSink>(
    sink: &mut S,
    turned: &Turned,
    from: P,
    place: MarkAt,
    body_rgb: [u8; 3],
    eye_rgb: [u8; 3],
) {
    let features = &turned.preset.features;
    let perspective = turned.preset.face.perspective;
    let from = from.map(|v| v * UNIT);
    sink.save();
    let (s, c) = place.turn.sin_cos();
    let [kx, ky] = place.stretch;
    sink.transform([
        c * kx,
        s * kx,
        -s * ky,
        c * ky,
        place.at[0] * UNIT,
        place.at[1] * UNIT,
    ]);
    sink.translate(-from[0], -from[1]);
    if let Some([reach, corner, sag]) = features.smile {
        let (sampler, pose) = (FrontSampler::new(&turned.preset.primary), turned.pose());
        let mut line = [[0.0f32; 2]; SMILE_POINTS];
        let mut n = 0;
        for i in 0..SMILE_POINTS {
            let t = i as f64 / (SMILE_POINTS - 1) as f64 * 2.0 - 1.0;
            let sample = sampler.sample(t * reach, corner + sag * (1.0 - t * t));
            if rotate_quat(turned.head, sample.normal)[2] > SMILE_FACING {
                line[n] = pose.project_local(sample.point).map(|v| v as f32);
                n += 1;
            }
        }
        if n * 2 >= SMILE_POINTS {
            sink.stroke_rgb(eye_rgb);
            sink.line_width(SMILE_WIDTH as f32);
            sink.line_round();
            sink.begin_path();
            sink.move_to(line[0][0], line[0][1]);
            for [x, y] in &line[1..n] {
                sink.line_to(*x, *y);
            }
            sink.stroke();
        }
    }
    for detail in features.details {
        let pose = part_pose(&detail.part, turned.head, perspective);
        sink.fill_rgb(match detail.tone {
            Tone::Pale(k) => tint(body_rgb, k as f32),
            Tone::Eye => eye_rgb,
        });
        crate::render::emit_surface_path(sink, &pose, &detail.part.surface);
        sink.fill();
    }
    sink.restore();
}

/// Where the middle of the mouth is, for a flat mouth thrown open over it.
pub(crate) fn mouth(turned: &Turned) -> Option<P> {
    let features = &turned.preset.features;
    let at: Vec3 = match (features.details.first(), features.smile) {
        (Some(detail), _) => rotate_quat(turned.head, detail.part.position),
        (None, Some([_, corner, _])) => {
            let sampler = FrontSampler::new(&turned.preset.primary);
            rotate_quat(turned.head, sampler.sample(0.0, corner).point)
        }
        _ => return None,
    };
    Some(crate::math::project_point(at, turned.preset.face.perspective).map(|v| v as f32 / UNIT))
}

/// Draws the solid character at index `preset`. `player` acts out the states that move the whole
/// body, the same ones as in the flat mode; the engine draws the others.
pub fn render_solid_frame<S: RenderSink>(
    sink: &mut S,
    width: f64,
    height: f64,
    preset: usize,
    frame: &EngineFrame,
    color: &ColorDef,
    player: &FlatPlayer,
) {
    let side = width.min(height);
    if side <= 0.0 {
        return;
    }
    if player.is_idle() {
        return render_avatar_frame(sink, width, height, &PRESETS[preset], frame, color);
    }
    let k = (side / 3.0) as f32 / UNIT;
    sink.save();
    sink.translate((width * 0.5) as f32, (height * 0.5) as f32);
    sink.scale(k, k);
    let mut pen = Pen::new(sink, color, solid_silhouette(preset), cells_for(k * UNIT));
    player.draw(&mut pen, |pen| flow_engine_pose(pen, preset, frame));
    sink.restore();
}

/// The engine's pose as a liquid body, for flowing out of it and into it.
fn flow_engine_pose<S: RenderSink>(pen: &mut Pen<S>, preset: usize, frame: &EngineFrame) {
    let primary = &PRESETS[preset].primary;
    let radius = (primary.width + primary.height) * 0.25;
    let motion = Motion::of(frame.outline);
    let turned = Turned::new(preset, head_of(frame, &motion));
    let round = frame.spinner.as_ref().map(|s| s.round).unwrap_or(0.0) as f32;
    let mut m = scene_transform(frame, radius, primary.height * 0.5);
    m[4] += (motion.shift * radius) as f32;
    let det = m[0] * m[3] - m[1] * m[2];
    if det.abs() < 1e-6 {
        return;
    }
    let size = det.abs().sqrt();
    let disc = radius as f32 / UNIT;
    pen.body(1.3, |x, y| {
        let (a, b) = (x - m[4] / UNIT, y - m[5] / UNIT);
        let (u, v) = ((a * m[3] - b * m[2]) / det, (b * m[0] - a * m[1]) / det);
        let d = turned.distance(u, v);
        (d + (u.hypot(v) - disc - d) * round) * size
    });
    let to_canvas = |[x, y]: P| {
        [
            m[0] * x + m[2] * y + m[4] / UNIT,
            m[1] * x + m[3] * y + m[5] / UNIT,
        ]
    };
    let [pitch, yaw, roll] = quat_to_euler(turned.head);
    let shown = round < 0.5;
    let seats = turned.eyes(1.0);
    let scale = turned.eye_scale();
    let eyes = seats.map(|seat| Eye {
        at: to_canvas(seat.at),
        stretch: [
            seat.stretch[0] * scale[0] * m[0].hypot(m[1]),
            seat.stretch[1] * scale[1] * m[2].hypot(m[3]),
        ],
        scale: 1.0,
        tilt: roll as f32,
        kind: if shown {
            EyeKind::Pill
        } else {
            EyeKind::Hidden
        },
        lids: frame.lids as f32,
        iris: pen.shape.face.iris,
    });
    let mark = shown.then(|| MarkAt {
        at: to_canvas(between(seats.map(|seat| seat.at))),
        turn: roll as f32,
        stretch: [size, size],
        mouth_open: false,
        aside: 0.0,
        jaws: 0.0,
        looks: [yaw as f32 / TURN, -pitch as f32 / TURN],
    });
    pen.face(Look { eyes, mark });
}
