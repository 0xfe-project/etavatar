//! The flat avatar: a silhouette from `shapes.rs` in one colour, with the engine's eyes.
//!
//! The engine still drives everything: zoom, squash, position, gestures, the head's turn, faces,
//! blinks. The head's roll turns the silhouette; its yaw narrows it a little. The eyes are drawn as
//! the round preset draws them, on a sphere the size of the body, so they move as the head turns,
//! and are clipped to the silhouette. The states of [`FlatPlayer`] move the whole body instead; in
//! searching the silhouette turns (see [`OutlineMotion`]), and other states that turn into a
//! spinner still do.

use std::f64::consts::PI;

use crate::data::{ColorDef, PRESETS, preset_index};
use crate::engine::{EngineFrame, OutlineFrame, OutlineMotion};
use crate::faces::MAX_EYE_POINTS;
use crate::liquid::{
    Eye, EyeKind, FaceSpec, Look, MarkAt, Pen, cells_for, draw_mark, face_of, silhouette,
};
use crate::math::{Vec2, frame_orientation, quat_from_euler, quat_to_euler};
use crate::motions::FlatPlayer;
use crate::render::{
    EyeLook, RenderSink, emit_smooth_closed, emit_spinner_core, emit_spinner_marks,
    project_between_eyes, project_eye, scene_transform,
};
use crate::shapes::{SHAPE_SAMPLES, SHAPES, ShapeDef};
use crate::surfaces::{FrontSampler, PoseTransform};

const VIEWBOX_SIZE: f64 = 360.0;
const TAU: f64 = 2.0 * PI;
/// The body radius in the 360-unit box: the round preset's head.
const BODY_RADIUS: f64 = 120.0;
/// The eyes at this share of the size the round preset draws them, which puts them near the first
/// version's proportions on a flat body.
const EYE_GAIN: f64 = 0.6;
/// How much of the head's nod and turn the eyes follow. The silhouette does not turn in depth, so
/// eyes that followed all of it would slide off the face.
const EYE_TURN: f64 = 0.4;
/// Points along the drawn outline.
const OUTLINE_POINTS: usize = 96;

/// The silhouette's radius at `angle`, between its samples.
fn radius_at(shape: &ShapeDef, angle: f64) -> f64 {
    let t = (angle / TAU).rem_euclid(1.0) * SHAPE_SAMPLES as f64;
    let i = t.floor() as usize % SHAPE_SAMPLES;
    let j = (i + 1) % SHAPE_SAMPLES;
    let f = t - t.floor();
    shape.radii[i] as f64 * (1.0 - f) + shape.radii[j] as f64 * f
}

/// What an outline motion does to the body this frame.
pub(crate) struct Motion {
    /// Extra turn of the silhouette, radians.
    pub turn: f64,
    /// Sideways shift, in body radii.
    pub shift: f64,
    /// Where the eyes look, in body radii.
    pub look: Vec2,
    /// For searching: the direction of the wedge that sweeps inside the outline, and its opacity.
    pub sweep: Option<(f64, f64)>,
}

impl Motion {
    const REST: Motion = Motion {
        turn: 0.0,
        shift: 0.0,
        look: [0.0, 0.0],
        sweep: None,
    };

    pub fn of(outline: Option<OutlineFrame>) -> Motion {
        let Some(o) = outline else {
            return Motion::REST;
        };
        let k = o.amount;
        match o.motion {
            OutlineMotion::Search => {
                let look = (o.time * 1.7).sin();
                Motion {
                    turn: k * look * 0.55,
                    shift: k * look * 0.12,
                    look: [k * look * 0.2, -k * 0.04],
                    sweep: Some((-PI * 0.5 + look * 1.3, 0.34 * k)),
                }
            }
        }
    }
}

/// Where the engine has put the body and its eyes this frame, in the 360-unit box before the
/// scene's own transform.
struct Placed {
    /// Turn of the silhouette and how much its width is left when the head looks aside.
    turn: f64,
    narrow: f64,
    /// Sideways shift.
    shift: f64,
    eyes: [Option<PlacedEye>; 2],
    /// Between the eyes, where the face's mark hangs from; none when the face is turned away.
    mark: Option<MarkAt>,
}

struct PlacedEye {
    points: [Vec2; MAX_EYE_POINTS],
    count: usize,
    centre: Vec2,
    /// Across and along the eye, which tilts with the head.
    size: Vec2,
}

impl Placed {
    fn new(frame: &EngineFrame, motion: &Motion, spec: &FaceSpec, lids: f64) -> Placed {
        let head = frame_orientation(frame.rotation, frame.orientation);
        let [pitch, yaw, roll] = quat_to_euler(head);
        let turn = roll + motion.turn;
        let shift = motion.shift * BODY_RADIUS;

        let face = &PRESETS[preset_index("strobi")];
        let eye_head = quat_from_euler(pitch * EYE_TURN, yaw * EYE_TURN, roll);
        let pose = PoseTransform::new(eye_head, [0.0, 0.0, 0.0], face.face.perspective);
        let sampler = FrontSampler::new(&face.primary);
        let look = EyeLook {
            size_gain: EYE_GAIN * spec.scale as f64,
            lids,
        };
        // the face's own offsets turn with the head
        let (sin_r, cos_r) = roll.sin_cos();
        let along = |x: f64, y: f64| {
            [
                shift + (motion.look[0] + x * cos_r - y * sin_r) * BODY_RADIUS,
                (motion.look[1] + x * sin_r + y * cos_r) * BODY_RADIUS,
            ]
        };
        let eyes = [0, 1].map(|i| {
            let (mut points, count) = project_eye(face, &sampler, &pose, frame, i, look)?;
            let side = if i == 0 { -1.0 } else { 1.0 };
            let [ox, oy] = along(side * spec.dx as f64, spec.dy as f64);
            let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
            for p in &mut points[..count] {
                *p = [p[0] + ox, p[1] + oy];
                let across = [p[0] * cos_r + p[1] * sin_r, p[1] * cos_r - p[0] * sin_r];
                for k in 0..2 {
                    low[k] = low[k].min(across[k]);
                    high[k] = high[k].max(across[k]);
                }
            }
            let [x, y] = [(low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5];
            Some(PlacedEye {
                points,
                count,
                centre: [x * cos_r - y * sin_r, x * sin_r + y * cos_r],
                size: [high[0] - low[0], high[1] - low[1]],
            })
        });
        let mark = project_between_eyes(face, &sampler, &pose).map(|([x, y], facing)| {
            let [ox, oy] = along(0.0, spec.dy as f64);
            MarkAt {
                at: [(x + ox) / BODY_RADIUS, (y + oy) / BODY_RADIUS].map(|v| v as f32),
                turn: roll as f32,
                stretch: [facing.sqrt() as f32, 1.0],
                mouth_open: false,
                aside: 0.0,
                jaws: 0.0,
                looks: [0.0, 0.0],
            }
        });
        Placed {
            turn,
            narrow: 0.9 + 0.1 * yaw.cos().abs(),
            shift,
            eyes,
            mark,
        }
    }
}

/// Draws the silhouette at index `shape`. `player` acts out the states that move the whole body.
pub fn render_flat_frame<S: RenderSink>(
    sink: &mut S,
    width: f64,
    height: f64,
    shape: usize,
    frame: &EngineFrame,
    color: &ColorDef,
    player: &FlatPlayer,
) {
    let side = width.min(height);
    if side <= 0.0 {
        return;
    }
    sink.save();
    sink.translate((width * 0.5) as f32, (height * 0.5) as f32);
    sink.scale((side / VIEWBOX_SIZE) as f32, (side / VIEWBOX_SIZE) as f32);
    if player.is_idle() {
        draw_engine_pose(sink, &SHAPES[shape], frame, color);
    } else {
        let cells = cells_for((side / VIEWBOX_SIZE * BODY_RADIUS) as f32);
        let mut pen = Pen::new(sink, color, silhouette(shape), cells);
        player.draw(&mut pen, |pen| flow_engine_pose(pen, frame));
    }
    sink.restore();
}

/// The beam that sweeps inside the outline while it searches, as wide as it is dim.
pub(crate) fn emit_sweep<S: RenderSink>(
    sink: &mut S,
    x: f64,
    at: f64,
    opacity: f64,
    color: &ColorDef,
) {
    sink.save();
    sink.global_alpha(opacity as f32);
    sink.fill_rgb(color.eye_rgb);
    sink.begin_path();
    sink.move_to(x as f32, 0.0);
    sink.arc(
        x as f32,
        0.0,
        (BODY_RADIUS * 1.6) as f32,
        (at - 0.45) as f32,
        (at + 0.45) as f32,
    );
    sink.close_path();
    sink.fill();
    sink.restore();
}

/// The engine's pose as a liquid body, for flowing out of it and into it.
fn flow_engine_pose<S: RenderSink>(pen: &mut Pen<S>, frame: &EngineFrame) {
    let shape = pen.shape;
    let motion = Motion::of(frame.outline);
    let placed = Placed::new(frame, &motion, &shape.face, 0.0);
    let round = frame.spinner.as_ref().map(|s| s.round).unwrap_or(0.0) as f32;
    let m = scene_transform(frame, BODY_RADIUS, BODY_RADIUS);
    let unit = BODY_RADIUS as f32;
    let det = m[0] * m[3] - m[1] * m[2];
    if det.abs() < 1e-6 {
        return;
    }
    let size = det.abs().sqrt();
    let (st, ct) = (placed.turn as f32).sin_cos();
    let (narrow, shift) = (placed.narrow as f32, placed.shift as f32 / unit);
    pen.body(1.3, |x, y| {
        let (a, b) = (x - m[4] / unit, y - m[5] / unit);
        let (u, v) = ((a * m[3] - b * m[2]) / det, (b * m[0] - a * m[1]) / det);
        let p = (u - shift) / narrow;
        let d = shape.distance(p * ct + v * st, -p * st + v * ct);
        (d + (u.hypot(v) - 1.0 - d) * round) * size
    });
    let to_canvas = |p: Vec2| {
        let (x, y) = (p[0] as f32, p[1] as f32);
        [
            (m[0] * x + m[2] * y + m[4]) / unit,
            (m[1] * x + m[3] * y + m[5]) / unit,
        ]
    };
    let roll = (placed.turn - motion.turn) as f32;
    let eyes = [0, 1].map(|i| {
        let shown = placed.eyes[i].as_ref().filter(|_| round < 0.5);
        let (at, size, kind) = match shown {
            Some(eye) => (eye.centre, eye.size, EyeKind::Pill),
            None => ([0.0, 0.0], [1.0, 1.0], EyeKind::Hidden),
        };
        Eye {
            at: to_canvas(at),
            stretch: [
                size[0] as f32 / (Eye::WIDTH * unit) * m[0].hypot(m[1]),
                size[1] as f32 / (Eye::HEIGHT * unit) * m[2].hypot(m[3]),
            ],
            scale: 1.0,
            tilt: roll,
            kind,
            lids: frame.lids as f32,
            iris: shape.face.iris,
        }
    });
    let mark = placed.mark.filter(|_| round < 0.5).map(|mark| MarkAt {
        at: to_canvas(mark.at.map(|v| v as f64 * BODY_RADIUS)),
        stretch: mark.stretch.map(|k| k * size),
        ..mark
    });
    pen.face(Look { eyes, mark });
}

fn draw_engine_pose<S: RenderSink>(
    sink: &mut S,
    shape: &ShapeDef,
    frame: &EngineFrame,
    color: &ColorDef,
) {
    let round = frame.spinner.as_ref().map(|s| s.round).unwrap_or(0.0);
    let scene_opacity = frame.opacity
        * frame
            .spinner
            .as_ref()
            .map(|s| s.core.opacity)
            .unwrap_or(1.0);
    let motion = Motion::of(frame.outline);

    if let Some(ref sp) = frame.spinner {
        emit_spinner_marks(sink, sp, frame.opacity, color, BODY_RADIUS);
    }

    sink.save();
    sink.global_alpha(scene_opacity as f32);
    sink.transform(scene_transform(frame, BODY_RADIUS, BODY_RADIUS));

    if round < 0.999 {
        let spec = face_of(shape.id);
        let placed = Placed::new(frame, &motion, &spec, frame.lids);
        let (turn, shift) = (placed.turn, placed.shift);
        let (cos_t, sin_t) = (turn.cos(), turn.sin());

        let mut pts = [[0.0; 2]; OUTLINE_POINTS];
        for (i, pt) in pts.iter_mut().enumerate() {
            let a = i as f64 / OUTLINE_POINTS as f64 * TAU;
            let r = radius_at(shape, a) * BODY_RADIUS;
            let (x, y) = (a.cos() * r, a.sin() * r);
            *pt = [
                (x * cos_t - y * sin_t) * placed.narrow + shift,
                x * sin_t + y * cos_t,
            ];
        }

        sink.fill_rgb(color.body_rgb);
        emit_smooth_closed(sink, &pts);
        sink.fill();

        let faceless = frame
            .spinner
            .as_ref()
            .map(|s| s.amount >= 0.5)
            .unwrap_or(false);
        if !faceless {
            sink.save();
            // The current path is still the silhouette.
            sink.clip();
            sink.global_alpha((scene_opacity * (1.0 - round)) as f32);
            if let Some((at, opacity)) = motion.sweep {
                if opacity > 0.001 {
                    emit_sweep(sink, shift, at + turn, scene_opacity * opacity, color);
                }
            }
            let roll = turn - motion.turn;
            if let Some(mark) = placed.mark {
                draw_mark(sink, spec.mark, mark, color);
            }
            for eye in placed.eyes.iter().flatten() {
                let [w, h] = eye.size;
                if let Some(iris) = spec.iris.filter(|_| h > w * 1.4) {
                    sink.fill_rgb(iris);
                    sink.begin_path();
                    let (rx, ry) = ((w * 1.25) as f32, (h * 0.64) as f32);
                    let [x, y] = eye.centre.map(|v| v as f32);
                    sink.ellipse(x, y, rx, ry, roll as f32, 0.0, TAU as f32);
                    sink.close_path();
                    sink.fill();
                }
                sink.fill_rgb(color.eye_rgb);
                emit_smooth_closed(sink, &eye.points[..eye.count]);
                sink.fill();
            }
            sink.restore();
        }
    }

    if let Some(ref sp) = frame.spinner {
        emit_spinner_core(sink, sp, scene_opacity, round, color, BODY_RADIUS);
    }

    sink.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::COLORS;
    use crate::engine::{AvatarEngine, FreePose};
    use crate::shapes::shape_index;

    /// Keeps the middle of every filled path.
    #[derive(Default)]
    struct Middles {
        path: Vec<[f32; 2]>,
        filled: Vec<[f32; 2]>,
    }

    impl RenderSink for Middles {
        fn save(&mut self) {}
        fn restore(&mut self) {}
        fn translate(&mut self, _: f32, _: f32) {}
        fn scale(&mut self, _: f32, _: f32) {}
        fn transform(&mut self, _: [f32; 6]) {}
        fn global_alpha(&mut self, _: f32) {}
        fn fill_rgb(&mut self, _: [u8; 3]) {}
        fn stroke_rgb(&mut self, _: [u8; 3]) {}
        fn line_width(&mut self, _: f32) {}
        fn line_round(&mut self) {}
        fn begin_path(&mut self) {
            self.path.clear();
        }
        fn move_to(&mut self, x: f32, y: f32) {
            self.path.push([x, y]);
        }
        fn line_to(&mut self, x: f32, y: f32) {
            self.path.push([x, y]);
        }
        fn cubic_to(&mut self, _: f32, _: f32, _: f32, _: f32, x: f32, y: f32) {
            self.path.push([x, y]);
        }
        fn ellipse(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {}
        fn arc(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32) {}
        fn close_path(&mut self) {}
        fn fill(&mut self) {
            let n = self.path.len() as f32;
            let [x, y] = self.path.iter().fold([0.0, 0.0], |[a, b], [x, y]| [a + x, b + y]);
            self.filled.push([x / n, y / n]);
        }
        fn stroke(&mut self) {}
        fn clip(&mut self) {}
    }

    #[test]
    fn the_eyes_follow_the_pointer_up_and_down() {
        let eyes_at = |up: f64| {
            let mut engine = AvatarEngine::new(1, false);
            engine.set_gaze(Some([0.0, up]));
            for _ in 0..60 {
                engine.advance(1.0 / 60.0);
            }
            let mut sink = Middles::default();
            let (bear, player) = (shape_index("bear"), FlatPlayer::default());
            let frame = engine.frame();
            render_flat_frame(&mut sink, 360.0, 360.0, bear, &frame, &COLORS[0], &player);
            sink.filled[1][1]
        };
        let (above, below) = (eyes_at(1.0), eyes_at(-1.0));
        assert!(above < below, "eyes at {above} for a pointer above, {below} for one below");
    }

    #[test]
    fn the_eyes_tilt_with_the_body() {
        let mut engine = AvatarEngine::new(1, false);
        engine.set_pose(Some(FreePose {
            rotation: Some([0.0, 0.0, -30.0]),
            orientation: None,
            position: Some([0.0, 0.0]),
            zoom: None,
        }));
        let mut sink = Middles::default();
        let (bear, player) = (shape_index("bear"), FlatPlayer::default());
        render_flat_frame(&mut sink, 360.0, 360.0, bear, &engine.frame(), &COLORS[0], &player);
        let [_body, left, right] = sink.filled[..] else {
            panic!("a body and two eyes, got {}", sink.filled.len());
        };
        let tilt = (right[1] - left[1]).atan2(right[0] - left[0]).to_degrees();
        assert!((tilt - 30.0).abs() < 1.0, "the eyes tilt {tilt}° on a body turned 30°");
    }
}
