//! The flat avatar: a silhouette from `shapes.rs` in one colour, with the engine's eyes.
//!
//! The engine still drives everything: zoom, squash, position, gestures, the head's turn, faces,
//! blinks. The head's roll turns the silhouette; its yaw narrows it a little. The eyes are drawn as
//! the round preset draws them, on a sphere the size of the body, so they move as the head turns,
//! and are clipped to the silhouette. In thinking, searching and waiting the silhouette itself
//! moves (see [`OutlineMotion`]); other states that turn into a spinner still do.

use std::f64::consts::PI;

use crate::data::{ColorDef, PRESETS, preset_index};
use crate::engine::{EngineFrame, OutlineFrame, OutlineMotion};
use crate::math::{Vec2, frame_orientation, quat_from_euler, quat_to_euler};
use crate::render::{
    EyeLook, RenderSink, emit_eye, emit_smooth_closed, emit_spinner_core, emit_spinner_marks,
    scene_transform,
};
use crate::shapes::{SHAPE_SAMPLES, ShapeDef};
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

/// How far apart two angles are, 0 to π.
fn angle_between(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(TAU);
    d.min(TAU - d)
}

/// A soft bump of width about 50°, 1 at its centre.
fn lump(a: f64, at: f64) -> f64 {
    (angle_between(a, at) * 1.8)
        .min(PI * 0.5)
        .cos()
        .max(0.0)
        .powi(4)
}

/// What an outline motion does to the body this frame.
struct Motion {
    /// Extra turn of the silhouette, radians.
    turn: f64,
    /// Sideways shift, in body radii.
    shift: f64,
    /// Squash: x scale; y scales by its inverse.
    squash: f64,
    /// Where the eyes look, in body radii.
    look: Vec2,
    /// How shut the eyes are, 0 to 1.
    lids: f64,
    /// For searching: the direction of the wedge that sweeps inside the outline, and its opacity.
    sweep: Option<(f64, f64)>,
}

impl Motion {
    const REST: Motion = Motion {
        turn: 0.0,
        shift: 0.0,
        squash: 1.0,
        look: [0.0, 0.0],
        lids: 0.0,
        sweep: None,
    };

    fn of(outline: Option<OutlineFrame>) -> Motion {
        let Some(o) = outline else {
            return Motion::REST;
        };
        let k = o.amount;
        match o.motion {
            OutlineMotion::Think => {
                let head = o.time * 3.0;
                Motion {
                    squash: 1.0 + k * 0.05 * (head * 2.0).sin(),
                    look: [k * head.cos() * 0.14, k * head.sin() * 0.1],
                    ..Motion::REST
                }
            }
            OutlineMotion::Search => {
                let look = (o.time * 1.7).sin();
                Motion {
                    turn: k * look * 0.55,
                    shift: k * look * 0.12,
                    look: [k * look * 0.2, -k * 0.04],
                    sweep: Some((-PI * 0.5 + look * 1.3, 0.34 * k)),
                    ..Motion::REST
                }
            }
            OutlineMotion::Wait => {
                let swell = (o.time * 1.4).sin();
                Motion {
                    turn: k * (o.time * 0.7).sin() * 0.18,
                    lids: k * (0.6 - 0.15 * swell),
                    ..Motion::REST
                }
            }
        }
    }

    /// The silhouette's radius at body angle `a`, moved by the outline motion.
    fn radius(outline: Option<OutlineFrame>, shape: &ShapeDef, a: f64) -> f64 {
        let r0 = radius_at(shape, a);
        let Some(o) = outline else {
            return r0;
        };
        let k = o.amount;
        match o.motion {
            OutlineMotion::Think => {
                // Two lumps chase each other round the outline.
                let head = o.time * 3.0;
                r0 * (1.0 + k * (0.24 * lump(a, head) + 0.16 * lump(a, head + PI)))
            }
            OutlineMotion::Search => r0,
            OutlineMotion::Wait => {
                // The shape's own features (lumps, corners, tips) swell and relax.
                let swell = (o.time * 1.4).sin();
                1.0 + (r0 - 1.0) * (1.0 + k * 0.45 * swell)
            }
        }
    }
}

pub fn render_flat_frame<S: RenderSink>(
    sink: &mut S,
    width: f64,
    height: f64,
    shape: &ShapeDef,
    frame: &EngineFrame,
    color: &ColorDef,
) {
    let side = width.min(height);
    if side <= 0.0 {
        return;
    }
    let face = &PRESETS[preset_index("strobi")];
    let round = frame.spinner.as_ref().map(|s| s.round).unwrap_or(0.0);
    let scene_opacity = frame.opacity
        * frame
            .spinner
            .as_ref()
            .map(|s| s.core.opacity)
            .unwrap_or(1.0);
    let motion = Motion::of(frame.outline);

    sink.save();
    sink.translate((width * 0.5) as f32, (height * 0.5) as f32);
    sink.scale((side / VIEWBOX_SIZE) as f32, (side / VIEWBOX_SIZE) as f32);

    if let Some(ref sp) = frame.spinner {
        emit_spinner_marks(sink, sp, frame.opacity, color, BODY_RADIUS);
    }

    sink.save();
    sink.global_alpha(scene_opacity as f32);
    sink.transform(scene_transform(frame, BODY_RADIUS, BODY_RADIUS));

    if round < 0.999 {
        let head = frame_orientation(frame.rotation, frame.orientation);
        let [pitch, yaw, roll] = quat_to_euler(head);
        let turn = roll + motion.turn;
        let narrow = 0.9 + 0.1 * yaw.cos().abs();
        let (cos_t, sin_t) = (turn.cos(), turn.sin());
        let shift = motion.shift * BODY_RADIUS;

        let mut pts = [[0.0; 2]; OUTLINE_POINTS];
        for (i, pt) in pts.iter_mut().enumerate() {
            let a = i as f64 / OUTLINE_POINTS as f64 * TAU;
            let r = Motion::radius(frame.outline, shape, a) * BODY_RADIUS;
            let x = a.cos() * r * motion.squash;
            let y = a.sin() * r / motion.squash;
            *pt = [
                (x * cos_t - y * sin_t) * narrow + shift,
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
                    let at = at + turn;
                    sink.save();
                    sink.global_alpha((scene_opacity * opacity) as f32);
                    sink.fill_rgb(color.eye_rgb);
                    sink.begin_path();
                    sink.move_to(shift as f32, 0.0);
                    sink.arc(
                        shift as f32,
                        0.0,
                        (BODY_RADIUS * 1.6) as f32,
                        (at - 0.45) as f32,
                        (at + 0.45) as f32,
                    );
                    sink.close_path();
                    sink.fill();
                    sink.restore();
                }
            }
            sink.translate(
                (shift + motion.look[0] * BODY_RADIUS) as f32,
                (motion.look[1] * BODY_RADIUS) as f32,
            );
            let eye_head = quat_from_euler(pitch * EYE_TURN, yaw * EYE_TURN, roll);
            let pose = PoseTransform::new(eye_head, [0.0, 0.0, 0.0], face.face.perspective);
            let sampler = FrontSampler::new(&face.primary);
            let look = EyeLook {
                size_gain: EYE_GAIN,
                lids: frame.lids.max(motion.lids),
            };
            sink.fill_rgb(color.eye_rgb);
            emit_eye(sink, face, &sampler, &pose, frame, 0, look);
            emit_eye(sink, face, &sampler, &pose, frame, 1, look);
            sink.restore();
        }
    }

    if let Some(ref sp) = frame.spinner {
        emit_spinner_core(sink, sp, scene_opacity, round, color, BODY_RADIUS);
    }

    sink.restore();
    sink.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::COLORS;
    use crate::engine::{AvatarEngine, FreePose};
    use crate::shapes::{SHAPES, shape_index};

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
            let bear = &SHAPES[shape_index("bear")];
            let frame = engine.frame();
            render_flat_frame(&mut sink, 360.0, 360.0, bear, &frame, &COLORS[0]);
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
        let bear = &SHAPES[shape_index("bear")];
        render_flat_frame(&mut sink, 360.0, 360.0, bear, &engine.frame(), &COLORS[0]);
        let [_body, left, right] = sink.filled[..] else {
            panic!("a body and two eyes, got {}", sink.filled.len());
        };
        let tilt = (right[1] - left[1]).atan2(right[0] - left[0]).to_degrees();
        assert!((tilt - 30.0).abs() < 1.0, "the eyes tilt {tilt}° on a body turned 30°");
    }
}
