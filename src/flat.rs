//! The flat avatar: a silhouette from `shapes.rs` in one colour, with the engine's eyes.
//!
//! The engine drives everything: zoom, squash, position, gestures, the head's turn, faces, blinks.
//! The body is a solid built from the silhouette: a rounded core with a flattened front, and what
//! sticks out of the core (petals, corners, tips) as a plate through its middle, 60% as deep as the
//! core. A shape can instead name its parts, as the bear names its ears and the knob between them:
//! ellipsoids standing off the body. The solid turns with the head and is drawn, without
//! perspective, as its outline in one flat colour, so a nodding head shows its top and a turned
//! bear's ears pass in front of and behind each other. The eyes sit on the core's front, keep their
//! shape from the round preset, and narrow as they near its edge. In thinking, searching and
//! waiting the silhouette itself moves (see [`OutlineMotion`]); other states that turn the 3D
//! avatars into a spinner turn this one into it too.

use std::f64::consts::PI;

use crate::data::{ColorDef, PRESETS, PresetDef, preset_index};
use crate::engine::{EngineFrame, OutlineFrame, OutlineMotion};
use crate::faces::{MAX_EYE_POINTS, eye_outline, eye_point_on_face, eye_reach};
use crate::math::{
    Vec2, frame_orientation, mul_quat, quat_from_axis_angle, quat_to_euler, rotate_quat,
};
use crate::render::{
    EYE_CLEARANCE, RenderSink, emit_smooth_closed, emit_spinner_core, emit_spinner_marks,
    scene_transform,
};
use crate::shapes::{SHAPE_SAMPLES, ShapeDef, ShapePart};
use crate::surfaces::{PoseTransform, projected_ellipsoid};

const VIEWBOX_SIZE: f64 = 360.0;
const TAU: f64 = 2.0 * PI;
/// The body radius in the 360-unit box: the round preset's head.
const BODY_RADIUS: f64 = 120.0;
/// The eyes at this share of the size the round preset draws them.
const EYE_GAIN: f64 = 0.6;
/// How far out from the centre the eyes may sit, as a share of the core's radius there.
const EYE_ROOM: f64 = 0.85;
/// The plate's half depth, as a share of the core's.
const PLATE: f64 = 0.6;
/// The core follows the silhouette averaged over this many radians either side.
const CORE_SPAN: f64 = 0.3;
/// Slices through the solid its outline is sampled from, front to back, the first and last at its
/// front and back: enough that the steps between them stay under 2% of the radius seen side on.
const SLICES: usize = 15;
/// Points sampled along each slice.
const SLICE_POINTS: usize = 128;
/// Points sampled round each part's outline.
const PART_POINTS: usize = 64;
/// Directions the turned outline is measured in, and points along the drawn outline.
const OUTLINE_POINTS: usize = 128;

/// An outline's radius at `angle`, between its samples.
fn radius_at(radii: &[f32; SHAPE_SAMPLES], angle: f64) -> f64 {
    let t = (angle / TAU).rem_euclid(1.0) * SHAPE_SAMPLES as f64;
    let i = t.floor() as usize % SHAPE_SAMPLES;
    let j = (i + 1) % SHAPE_SAMPLES;
    let f = t - t.floor();
    radii[i] as f64 * (1.0 - f) + radii[j] as f64 * f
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

    /// The body's radius at angle `a`, moved by the outline motion.
    fn radius(outline: Option<OutlineFrame>, radii: &[f32; SHAPE_SAMPLES], a: f64) -> f64 {
        let r0 = radius_at(radii, a);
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

    /// How much the parts (ears) are scaled by the outline motion: waiting swells them with the
    /// body's features.
    fn part_scale(outline: Option<OutlineFrame>) -> f64 {
        match outline {
            Some(o) if o.motion == OutlineMotion::Wait => {
                1.0 + o.amount * 0.2 * (o.time * 1.4).sin()
            }
            _ => 1.0,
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
        let sweep_turn = quat_to_euler(head)[2] + motion.turn;
        let pose = PoseTransform::new(
            mul_quat(quat_from_axis_angle([0.0, 0.0, 1.0], motion.turn), head),
            [0.0, 0.0, 0.0],
            // No perspective: at rest the outline is the silhouette as drawn.
            0.0,
        );
        sink.save();
        sink.translate((motion.shift * BODY_RADIUS) as f32, 0.0);

        let solid = Solid::of(shape, frame.outline);
        let pts = solid.outline(&pose, motion.squash);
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
                    let at = at + sweep_turn;
                    sink.save();
                    sink.global_alpha((scene_opacity * opacity) as f32);
                    sink.fill_rgb(color.eye_rgb);
                    sink.begin_path();
                    sink.move_to(0.0, 0.0);
                    sink.arc(
                        0.0,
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
            let eyes = EyeSet {
                face,
                pose: &pose,
                solid: &solid,
                look: motion.look,
                lids: frame.lids.max(motion.lids),
                squash: motion.squash,
            };
            sink.fill_rgb(color.eye_rgb);
            eyes.emit(sink, frame, 0);
            eyes.emit(sink, frame, 1);
            sink.restore();
        }
        sink.restore();
    }

    if let Some(ref sp) = frame.spinner {
        emit_spinner_core(sink, sp, scene_opacity, round, color, BODY_RADIUS);
    }

    sink.restore();
    sink.restore();
}

/// The avatar as a solid: the body's radii this frame, its smooth core's, and the parts that stand
/// off it.
struct Solid<'a> {
    radii: [f64; SLICE_POINTS],
    core: [f64; SLICE_POINTS],
    parts: &'a [ShapePart],
    part_scale: f64,
    /// The core's half depth.
    depth: f64,
    /// The exponent of the core's profile front to back.
    front: i32,
}

impl<'a> Solid<'a> {
    fn of(shape: &'a ShapeDef, outline: Option<OutlineFrame>) -> Solid<'a> {
        let mut radii = [0.0f64; SLICE_POINTS];
        for (i, r) in radii.iter_mut().enumerate() {
            let a = i as f64 / SLICE_POINTS as f64 * TAU;
            *r = Motion::radius(outline, &shape.body, a) * BODY_RADIUS;
        }
        // A shape that names its parts has a body without them: that body is the core.
        let core = if shape.parts.is_empty() {
            core_of(&radii)
        } else {
            radii
        };
        Solid {
            core,
            radii,
            parts: shape.parts,
            part_scale: Motion::part_scale(outline),
            depth: shape.depth as f64 * BODY_RADIUS,
            front: shape.front,
        }
    }

    /// The core's radius at `angle`, between its samples.
    fn core_at(&self, angle: f64) -> f64 {
        let t = (angle / TAU).rem_euclid(1.0) * SLICE_POINTS as f64;
        let i = t.floor() as usize % SLICE_POINTS;
        let f = t - t.floor();
        self.core[i] * (1.0 - f) + self.core[(i + 1) % SLICE_POINTS] * f
    }

    /// The outline of the turned solid, from the slices through its body and its parts.
    fn outline(&self, pose: &PoseTransform, squash: f64) -> [Vec2; OUTLINE_POINTS] {
        // The pose has no perspective, so a point projects linearly: each slice is the same two
        // projected rings (core and plate), scaled and moved along the projected depth axis.
        let [ax, ay, az] = pose.axes;
        let project = |x: f64, y: f64| [ax[0] * x + ay[0] * y, ax[1] * x + ay[1] * y];
        let mut core_ring = [[0.0; 2]; SLICE_POINTS];
        let mut plate_ring = [[0.0; 2]; SLICE_POINTS];
        for i in 0..SLICE_POINTS {
            let a = i as f64 / SLICE_POINTS as f64 * TAU;
            let (cx, cy) = (a.cos() * squash, a.sin() / squash);
            let plate = self.radii[i] - self.core[i];
            core_ring[i] = project(cx * self.core[i], cy * self.core[i]);
            plate_ring[i] = project(cx * plate, cy * plate);
        }

        let mut far = [([0.0f64; 2], 0.0f64); OUTLINE_POINTS];
        let mut reach_to = |p: Vec2| {
            let d = p[0] * p[0] + p[1] * p[1];
            let bin = ((fast_atan2(p[1], p[0]) / TAU).rem_euclid(1.0) * OUTLINE_POINTS as f64)
                as usize
                % OUTLINE_POINTS;
            if d > far[bin].1 {
                far[bin] = (p, d);
            }
        };
        for s in 0..SLICES {
            // Denser towards front and back, where a turned outline is shaped by few slices.
            let along = (PI * s as f64 / (SLICES - 1) as f64).cos();
            let core_size = (1.0 - along.abs().powi(self.front)).powf(1.0 / self.front as f64);
            let plate = along.abs() / PLATE;
            let plate_size = if plate < 1.0 {
                (1.0 - plate * plate).sqrt()
            } else {
                0.0
            };
            let z = along * self.depth;
            let (zx, zy) = (az[0] * z, az[1] * z);
            for i in 0..SLICE_POINTS {
                let [cx, cy] = core_ring[i];
                let [px, py] = plate_ring[i];
                reach_to([
                    cx * core_size + px * plate_size + zx,
                    cy * core_size + py * plate_size + zy,
                ]);
            }
        }
        for part in self.parts {
            let [x, y, z] = part.centre.map(|v| v as f64 * BODY_RADIUS);
            let axes = part.axes.map(|v| v as f64 * BODY_RADIUS * self.part_scale);
            let Some(e) = projected_ellipsoid(pose, axes, [x * squash, y / squash, z]) else {
                continue;
            };
            let (cos_e, sin_e) = (e.rotation.cos(), e.rotation.sin());
            for i in 0..PART_POINTS {
                let t = i as f64 / PART_POINTS as f64 * TAU;
                let (u, v) = (e.rx * t.cos(), e.ry * t.sin());
                reach_to([e.cx + u * cos_e - v * sin_e, e.cy + u * sin_e + v * cos_e]);
            }
        }
        // A direction no sample landed in takes its neighbour's farthest point.
        for i in 0..OUTLINE_POINTS {
            if far[i].1 == 0.0 {
                far[i] = far[(i + OUTLINE_POINTS - 1) % OUTLINE_POINTS];
            }
        }
        // Each direction keeps the farthest point any slice or part reaches in it; this traces the
        // turned outline because the solid is star-shaped about its centre. A light average over
        // neighbours smooths the steps between slices.
        let mut pts = [[0.0; 2]; OUTLINE_POINTS];
        for (i, pt) in pts.iter_mut().enumerate() {
            let [px, py] = far[(i + OUTLINE_POINTS - 1) % OUTLINE_POINTS].0;
            let [cx, cy] = far[i].0;
            let [nx, ny] = far[(i + 1) % OUTLINE_POINTS].0;
            *pt = [0.25 * (px + nx) + 0.5 * cx, 0.25 * (py + ny) + 0.5 * cy];
        }
        pts
    }
}

/// `atan2` to within 0.01°, cheaper than the library's.
fn fast_atan2(y: f64, x: f64) -> f64 {
    let (ax, ay) = (x.abs(), y.abs());
    let (lo, hi) = if ax < ay { (ax, ay) } else { (ay, ax) };
    if hi == 0.0 {
        return 0.0;
    }
    let a = lo / hi;
    let s = a * a;
    let mut r = ((-0.046_496_474_9 * s + 0.159_314_22) * s - 0.327_622_764) * s * a + a;
    if ay > ax {
        r = PI * 0.5 - r;
    }
    if x < 0.0 {
        r = PI - r;
    }
    if y < 0.0 { -r } else { r }
}

/// The smooth core under a silhouette: its radii averaged over `CORE_SPAN` either side, never past
/// the silhouette itself.
fn core_of(radii: &[f64; SLICE_POINTS]) -> [f64; SLICE_POINTS] {
    let span = (CORE_SPAN / TAU * SLICE_POINTS as f64).round() as usize;
    let width = (2 * span + 1) as f64;
    let mut sum: f64 = (0..=2 * span)
        .map(|k| radii[(k + SLICE_POINTS - span) % SLICE_POINTS])
        .sum();
    let mut core = [0.0f64; SLICE_POINTS];
    for i in 0..SLICE_POINTS {
        core[i] = (sum / width).min(radii[i]);
        sum +=
            radii[(i + span + 1) % SLICE_POINTS] - radii[(i + SLICE_POINTS - span) % SLICE_POINTS];
    }
    core
}

/// The eyes on the solid's front.
struct EyeSet<'a> {
    face: &'a PresetDef,
    pose: &'a PoseTransform,
    solid: &'a Solid<'a>,
    /// Where the eyes look, in body radii.
    look: Vec2,
    lids: f64,
    /// The body's squash: x scale; y scales by its inverse.
    squash: f64,
}

impl EyeSet<'_> {
    /// The point of the core's front over `(x, y)`, kept within `EYE_ROOM` of the core's rim, and
    /// its normal.
    fn front(&self, x: f64, y: f64) -> ([f64; 3], [f64; 3]) {
        let rim = self.solid.core_at(fast_atan2(y, x));
        let rho = x.hypot(y).max(1e-6);
        let keep = (EYE_ROOM * rim / rho).min(1.0);
        let (x, y, rho) = (x * keep, y * keep, rho * keep);
        let depth = self.solid.depth;
        let u = rho / rim;
        let front = self.solid.front;
        let w = (1.0 - u.powi(front)).max(0.0).powf(1.0 / front as f64);
        let slope = u.powi(front - 1) / rim;
        let normal = [slope * x / rho, slope * y / rho, w.powi(front - 1) / depth];
        ([x * self.squash, y / self.squash, depth * w], normal)
    }

    fn emit<S: RenderSink>(&self, sink: &mut S, frame: &EngineFrame, index: usize) {
        let build = &self.face.face;
        let face_radius = self.face.primary.width.min(self.face.primary.height) * 0.5;
        let side = if index == 0 { -1.0 } else { 1.0 };
        let size = frame.eye_scales[index] * frame.eye_size * EYE_GAIN;

        let mut raw = [[0.0; 2]; MAX_EYE_POINTS];
        let n = eye_outline(&frame.eyes[index], size, self.lids, &mut raw);
        if n < 3 {
            return;
        }
        let mut innermost = f64::INFINITY;
        for &[ox, _] in &raw[..n] {
            innermost = innermost.min(ox * build.eye_width);
        }
        let clear = (EYE_CLEARANCE - (eye_reach(build.eye_gap) + innermost)).max(0.0);

        let mut projected = [[0.0; 2]; MAX_EYE_POINTS];
        let mut facing = 0.0;
        for i in 0..n {
            let [ox, oy] = raw[i];
            let [fx, fy] = eye_point_on_face(
                side,
                ox * build.eye_width + clear,
                oy * build.eye_height,
                build.eye_gap,
            );
            let (point, normal) = self.front(
                (fx + self.look[0]) * face_radius,
                (fy + build.eye_shift_y + self.look[1]) * face_radius,
            );
            projected[i] = self.pose.project_local(point);
            let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2])
                .sqrt()
                .max(1e-9);
            facing += rotate_quat(self.pose.orientation, normal)[2] / length;
        }
        if facing > 0.0 {
            emit_smooth_closed(sink, &projected[..n]);
            sink.fill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::COLORS;
    use crate::engine::{AvatarEngine, FreePose, seed_of_name};
    use crate::render::render_avatar_frame;
    use crate::shapes::{SHAPES, shape_index};

    /// Records the points of every filled path.
    #[derive(Default)]
    struct Fills {
        path: Vec<Vec2>,
        filled: Vec<Vec<Vec2>>,
    }

    impl RenderSink for Fills {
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
            self.path.push([x as f64, y as f64]);
        }
        fn line_to(&mut self, x: f32, y: f32) {
            self.path.push([x as f64, y as f64]);
        }
        fn cubic_to(&mut self, _: f32, _: f32, _: f32, _: f32, x: f32, y: f32) {
            self.path.push([x as f64, y as f64]);
        }
        fn ellipse(&mut self, cx: f32, cy: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {
            self.path.push([cx as f64, cy as f64]);
        }
        fn arc(&mut self, cx: f32, cy: f32, _: f32, _: f32, _: f32) {
            self.path.push([cx as f64, cy as f64]);
        }
        fn close_path(&mut self) {}
        fn fill(&mut self) {
            self.filled.push(self.path.clone());
        }
        fn stroke(&mut self) {}
        fn clip(&mut self) {}
    }

    fn inside(poly: &[Vec2], [x, y]: Vec2) -> bool {
        let mut hit = false;
        for i in 0..poly.len() {
            let [ax, ay] = poly[i];
            let [bx, by] = poly[(i + 1) % poly.len()];
            if (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax) {
                hit = !hit;
            }
        }
        hit
    }

    fn mean_y(points: &[Vec2]) -> f64 {
        points.iter().map(|p| p[1]).sum::<f64>() / points.len() as f64
    }

    fn posed(id: &str, rotation: [f64; 3]) -> AvatarEngine {
        let mut eng = AvatarEngine::new(seed_of_name(id), false);
        eng.set_outline_states(true);
        eng.set_state("idle");
        eng.set_pose(Some(FreePose {
            rotation: Some(rotation),
            orientation: None,
            position: Some([0.0, 0.0]),
            zoom: None,
        }));
        for _ in 0..90 {
            eng.advance(1.0 / 60.0);
        }
        eng
    }

    #[test]
    fn turned_eyes_stay_inside_the_outline() {
        for shape in &SHAPES {
            for rotation in [
                [0.0, 0.0, 0.0],
                [0.0, -60.0, 0.0],
                [0.0, 60.0, 0.0],
                [-30.0, 0.0, 0.0],
                [30.0, 0.0, 0.0],
            ] {
                let eng = posed(shape.id, rotation);
                let mut fills = Fills::default();
                render_flat_frame(&mut fills, 300.0, 300.0, shape, &eng.frame(), &COLORS[0]);
                let (body, eyes) = body_and_eyes(&fills);
                assert!(!eyes.is_empty(), "{} at {rotation:?} has no eye", shape.id);
                for eye in eyes {
                    for &p in eye {
                        // 2% for the outline's sampling where an eye passes its edge, seen side on.
                        assert!(
                            inside(body, [p[0] / 1.02, p[1] / 1.02]),
                            "{} at {rotation:?}: eye at {p:?}",
                            shape.id
                        );
                    }
                }
            }
        }
    }

    /// The body is the fill with the most points; eyes are the fills drawn after it.
    fn body_and_eyes(fills: &Fills) -> (&[Vec2], &[Vec<Vec2>]) {
        let at = (0..fills.filled.len())
            .max_by_key(|&i| fills.filled[i].len())
            .expect("a body");
        (&fills.filled[at], &fills.filled[at + 1..])
    }

    #[test]
    fn eyes_stay_inside_the_outline_in_every_state() {
        let states = [
            "idle",
            "listening",
            "thinking",
            "searching",
            "streaming",
            "working",
            "waiting",
            "blocked",
            "finished",
            "failed",
            "sleeping",
        ];
        for shape in &SHAPES {
            for state in states {
                let mut eng = AvatarEngine::new(seed_of_name(shape.id), false);
                eng.set_outline_states(true);
                eng.set_state(state);
                for frame in 0..90 {
                    eng.advance(1.0 / 30.0);
                    if frame < 30 {
                        continue;
                    }
                    let mut fills = Fills::default();
                    render_flat_frame(&mut fills, 300.0, 300.0, shape, &eng.frame(), &COLORS[0]);
                    let (body, eyes) = body_and_eyes(&fills);
                    for &p in eyes.iter().flatten() {
                        // 2% for the outline's sampling where an eye passes its edge, seen side on.
                        assert!(
                            inside(body, [p[0] / 1.02, p[1] / 1.02]),
                            "{} {state} frame {frame}: eye at {p:?}",
                            shape.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_still_head_shows_the_silhouette_at_its_drawn_size() {
        for shape in &SHAPES {
            let eng = posed(shape.id, [0.0, 0.0, 0.0]);
            let mut fills = Fills::default();
            render_flat_frame(&mut fills, 300.0, 300.0, shape, &eng.frame(), &COLORS[0]);
            let (body, _) = body_and_eyes(&fills);
            let mean = |r: &dyn Fn(Vec2) -> f64| {
                body.iter().map(|&p| r(p)).sum::<f64>() / body.len() as f64
            };
            let drawn = mean(&|[x, y]: Vec2| x.hypot(y));
            let wanted = mean(&|[x, y]: Vec2| radius_at(&shape.radii, y.atan2(x)) * BODY_RADIUS);
            assert!(
                (drawn / wanted - 1.0).abs() < 0.01,
                "{}: {drawn:.1} against {wanted:.1}",
                shape.id
            );
        }
    }

    #[test]
    fn eyes_follow_a_nod_the_way_the_3d_head_does() {
        let shape = &SHAPES[shape_index("circle")];
        let round = &PRESETS[preset_index("strobi")];
        let eye_y = |pitch: f64, flat: bool| {
            let eng = posed(shape.id, [pitch, 0.0, 0.0]);
            let mut fills = Fills::default();
            if flat {
                render_flat_frame(&mut fills, 300.0, 300.0, shape, &eng.frame(), &COLORS[0]);
            } else {
                render_avatar_frame(&mut fills, 300.0, 300.0, round, &eng.frame(), &COLORS[0]);
            }
            mean_y(fills.filled.last().expect("an eye"))
        };
        let flat = eye_y(30.0, true) - eye_y(-30.0, true);
        let volume = eye_y(30.0, false) - eye_y(-30.0, false);
        assert!(flat * volume > 0.0, "flat {flat}, 3D {volume}");
    }
}
