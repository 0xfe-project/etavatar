//! Zero-allocation 3D avatar renderer emitting directly to `nsh_core::Painter` or a headless sink.

use std::f64::consts::PI;

use nsh_core::canvas::{LineCap, LineJoin};
use nsh_core::prelude::*;

use crate::data::{BodyNodeDef, ColorDef, PresetDef, Tone};
use crate::engine::{EngineFrame, REST_ZOOM, SpinnerFrame};
use crate::flat::{Motion, emit_sweep};
use crate::faces::{MAX_EYE_POINTS, eye_outline, eye_point_on_face, eye_reach};
use crate::liquid::tint;
use crate::math::{
    Quat, Vec2, frame_orientation, mul_quat, quat_from_axis_angle, quat_from_euler, radians, rotate_quat,
};
use crate::spinners::SpinnerMark;
use crate::surfaces::{
    FrontSampler, PoseTransform, SILHOUETTE_SAMPLES, SurfaceConfig, SurfaceType,
    compute_silhouette, node_camera_depth_radius, projected_ellipsoid,
};

const VIEWBOX_SIZE: f64 = 360.0;
const EYE_CLEARANCE: f64 = 0.02;
const DROP_DISC: f64 = 0.77;
const BAR_END_STEPS: usize = 10;
const ACCESSORY_FRONT_CROSSING_RATIO: f64 = 0.1;
const MAX_NODES: usize = 16;
/// How far a head turns, in radians, for eyes that look one body radius aside.
const LOOK_TURN: f64 = 2.8;
/// The line of a smile and the points it is drawn through.
pub(crate) const SMILE_WIDTH: f64 = 8.0;
pub(crate) const SMILE_POINTS: usize = 13;
/// How squarely a point of it has to face the viewer; with less than half left it is not drawn.
pub(crate) const SMILE_FACING: f64 = 0.22;

pub trait RenderSink {
    fn save(&mut self);
    fn restore(&mut self);
    fn translate(&mut self, x: f32, y: f32);
    fn scale(&mut self, x: f32, y: f32);
    fn transform(&mut self, m: [f32; 6]);
    fn global_alpha(&mut self, alpha: f32);
    fn fill_rgb(&mut self, rgb: [u8; 3]);
    fn stroke_rgb(&mut self, rgb: [u8; 3]);
    fn line_width(&mut self, w: f32);
    fn line_round(&mut self);
    fn begin_path(&mut self);
    fn move_to(&mut self, x: f32, y: f32);
    fn line_to(&mut self, x: f32, y: f32);
    fn cubic_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32);
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, start: f32, end: f32);
    fn arc(&mut self, cx: f32, cy: f32, r: f32, start: f32, end: f32);
    fn close_path(&mut self);
    fn fill(&mut self);
    fn stroke(&mut self);
    fn clip(&mut self);
}

#[inline(always)]
fn rgb_to_hsla(c: [u8; 3]) -> Hsla {
    rgba(((c[0] as u32) << 24) | ((c[1] as u32) << 16) | ((c[2] as u32) << 8) | 0xFF).into()
}

pub struct PainterSink {
    painter: Option<Painter>,
}

impl PainterSink {
    pub fn new() -> Self {
        Self {
            painter: Some(Painter::new()),
        }
    }

    pub fn finish(mut self) -> Painter {
        self.painter.take().unwrap_or_default()
    }

    #[inline(always)]
    fn map(&mut self, f: impl FnOnce(Painter) -> Painter) {
        let p = self.painter.take().unwrap();
        self.painter = Some(f(p));
    }
}

impl RenderSink for PainterSink {
    #[inline(always)]
    fn save(&mut self) {
        self.map(|p| p.save());
    }
    #[inline(always)]
    fn restore(&mut self) {
        self.map(|p| p.restore());
    }
    #[inline(always)]
    fn translate(&mut self, x: f32, y: f32) {
        self.map(|p| p.translate(x, y));
    }
    #[inline(always)]
    fn scale(&mut self, x: f32, y: f32) {
        self.map(|p| p.scale(x, y));
    }
    #[inline(always)]
    fn transform(&mut self, m: [f32; 6]) {
        self.map(|p| p.transform(m));
    }
    #[inline(always)]
    fn global_alpha(&mut self, alpha: f32) {
        self.map(|p| p.global_alpha(alpha));
    }
    #[inline(always)]
    fn fill_rgb(&mut self, rgb: [u8; 3]) {
        let c = rgb_to_hsla(rgb);
        self.map(|p| p.fill_color(c));
    }
    #[inline(always)]
    fn stroke_rgb(&mut self, rgb: [u8; 3]) {
        let c = rgb_to_hsla(rgb);
        self.map(|p| p.stroke_color(c));
    }
    #[inline(always)]
    fn line_width(&mut self, w: f32) {
        self.map(|p| p.line_width(w));
    }
    #[inline(always)]
    fn line_round(&mut self) {
        self.map(|p| p.line_cap(LineCap::Round).line_join(LineJoin::Round));
    }
    #[inline(always)]
    fn begin_path(&mut self) {
        self.map(|p| p.begin_path());
    }
    #[inline(always)]
    fn move_to(&mut self, x: f32, y: f32) {
        self.map(|p| p.move_to(x, y));
    }
    #[inline(always)]
    fn line_to(&mut self, x: f32, y: f32) {
        self.map(|p| p.line_to(x, y));
    }
    #[inline(always)]
    fn cubic_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        self.map(|p| {
            p.bezier_curve_to(
                point(px(c1x), px(c1y)),
                point(px(c2x), px(c2y)),
                point(px(x), px(y)),
            )
        });
    }
    #[inline(always)]
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, start: f32, end: f32) {
        self.map(|p| {
            p.ellipse(
                point(px(cx), px(cy)),
                size(px(rx), px(ry)),
                nsh_core::prelude::radians(rot),
                nsh_core::prelude::radians(start),
                nsh_core::prelude::radians(end),
                false,
            )
        });
    }
    #[inline(always)]
    fn arc(&mut self, cx: f32, cy: f32, r: f32, start: f32, end: f32) {
        self.map(|p| p.arc(cx, cy, r, start, end));
    }
    #[inline(always)]
    fn close_path(&mut self) {
        self.map(|p| p.close_path());
    }
    #[inline(always)]
    fn fill(&mut self) {
        self.map(|p| p.fill());
    }
    #[inline(always)]
    fn stroke(&mut self) {
        self.map(|p| p.stroke());
    }
    #[inline(always)]
    fn clip(&mut self) {
        self.map(|p| p.clip());
    }
}

/// Zero-allocation headless sink for benchmarks & deterministic equivalence checks.
#[derive(Default)]
pub struct HeadlessSink {
    pub ops: u64,
    pub checksum: f64,
}

impl RenderSink for HeadlessSink {
    #[inline(always)]
    fn save(&mut self) {
        self.ops += 1;
    }
    #[inline(always)]
    fn restore(&mut self) {
        self.ops += 1;
    }
    #[inline(always)]
    fn translate(&mut self, x: f32, y: f32) {
        self.ops += 1;
        self.checksum += (x + y) as f64;
    }
    #[inline(always)]
    fn scale(&mut self, x: f32, y: f32) {
        self.ops += 1;
        self.checksum += (x + y) as f64;
    }
    #[inline(always)]
    fn transform(&mut self, m: [f32; 6]) {
        self.ops += 1;
        self.checksum += (m[0] + m[3] + m[4] + m[5]) as f64;
    }
    #[inline(always)]
    fn global_alpha(&mut self, alpha: f32) {
        self.ops += 1;
        self.checksum += alpha as f64;
    }
    #[inline(always)]
    fn fill_rgb(&mut self, rgb: [u8; 3]) {
        self.ops += 1;
        self.checksum += (rgb[0] as f64) * 0.001;
    }
    #[inline(always)]
    fn stroke_rgb(&mut self, rgb: [u8; 3]) {
        self.ops += 1;
        self.checksum += (rgb[0] as f64) * 0.001;
    }
    #[inline(always)]
    fn line_width(&mut self, w: f32) {
        self.ops += 1;
        self.checksum += w as f64;
    }
    #[inline(always)]
    fn line_round(&mut self) {
        self.ops += 1;
    }
    #[inline(always)]
    fn begin_path(&mut self) {
        self.ops += 1;
    }
    #[inline(always)]
    fn move_to(&mut self, x: f32, y: f32) {
        self.ops += 1;
        self.checksum += (x + y) as f64;
    }
    #[inline(always)]
    fn line_to(&mut self, x: f32, y: f32) {
        self.ops += 1;
        self.checksum += (x + y) as f64;
    }
    #[inline(always)]
    fn cubic_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        self.ops += 1;
        self.checksum += (c1x + c1y + c2x + c2y + x + y) as f64;
    }
    #[inline(always)]
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, _s: f32, _e: f32) {
        self.ops += 1;
        self.checksum += (cx + cy + rx + ry + rot) as f64;
    }
    #[inline(always)]
    fn arc(&mut self, cx: f32, cy: f32, r: f32, _s: f32, _e: f32) {
        self.ops += 1;
        self.checksum += (cx + cy + r) as f64;
    }
    #[inline(always)]
    fn close_path(&mut self) {
        self.ops += 1;
    }
    #[inline(always)]
    fn fill(&mut self) {
        self.ops += 1;
    }
    #[inline(always)]
    fn stroke(&mut self) {
        self.ops += 1;
    }
    #[inline(always)]
    fn clip(&mut self) {
        self.ops += 1;
    }
}

pub(crate) fn emit_smooth_closed<S: RenderSink>(sink: &mut S, pts: &[Vec2]) {
    let n = pts.len();
    if n < 3 {
        return;
    }
    sink.begin_path();
    sink.move_to(pts[0][0] as f32, pts[0][1] as f32);
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let curr = pts[i];
        let next = pts[(i + 1) % n];
        let after = pts[(i + 2) % n];
        let c1x = curr[0] + (next[0] - prev[0]) / 6.0;
        let c1y = curr[1] + (next[1] - prev[1]) / 6.0;
        let c2x = next[0] - (after[0] - curr[0]) / 6.0;
        let c2y = next[1] - (after[1] - curr[1]) / 6.0;
        sink.cubic_to(
            c1x as f32,
            c1y as f32,
            c2x as f32,
            c2y as f32,
            next[0] as f32,
            next[1] as f32,
        );
    }
    sink.close_path();
}

pub(crate) fn emit_surface_path<S: RenderSink>(sink: &mut S, pose: &PoseTransform, surface: &SurfaceConfig) {
    if matches!(surface.kind, SurfaceType::Sphere | SurfaceType::Mickey) {
        let axes = [
            surface.width * 0.5,
            surface.height * 0.5,
            surface.depth * 0.5,
        ];
        if let Some(el) = projected_ellipsoid(pose, axes, [0.0, 0.0, 0.0]) {
            sink.begin_path();
            sink.ellipse(
                el.cx as f32,
                el.cy as f32,
                el.rx as f32,
                el.ry as f32,
                el.rotation as f32,
                0.0,
                (2.0 * PI) as f32,
            );
            sink.close_path();
            return;
        }
    }
    let mut pts = [[0.0; 2]; SILHOUETTE_SAMPLES];
    let n = compute_silhouette(pose, surface, &mut pts);
    emit_smooth_closed(sink, &pts[..n]);
}

/// How an eye is drawn on top of what the frame asks: `size_gain` times its size, `lids` shut
/// (0 open, 1 closed).
#[derive(Debug, Clone, Copy)]
pub(crate) struct EyeLook {
    pub size_gain: f64,
    pub lids: f64,
}

/// The outline of an eye on the canvas and how many points it has; none when it faces away.
pub(crate) fn project_eye(
    preset: &PresetDef,
    front_sampler: &FrontSampler,
    pose: &PoseTransform,
    frame: &EngineFrame,
    index: usize,
    look: EyeLook,
) -> Option<([Vec2; MAX_EYE_POINTS], usize)> {
    let build = &preset.face;
    let face_radius = preset.primary.width.min(preset.primary.height) * 0.5;
    let side = if index == 0 { -1.0 } else { 1.0 };
    let eye = &frame.eyes[index];
    let size = frame.eye_scales[index] * frame.eye_size * look.size_gain;

    let mut raw = [[0.0; 2]; MAX_EYE_POINTS];
    let n = eye_outline(eye, size, look.lids, &mut raw);
    if n < 3 {
        return None;
    }

    let mut innermost = f64::INFINITY;
    for &[ox, _] in &raw[..n] {
        innermost = innermost.min(ox * build.eye_width);
    }
    let clear = (EYE_CLEARANCE - (eye_reach(build.eye_gap) + innermost)).max(0.0);

    let mut projected = [[0.0; 2]; MAX_EYE_POINTS];
    let mut normal_z_sum = 0.0;
    for i in 0..n {
        let [ox, oy] = raw[i];
        let [fx, fy] = eye_point_on_face(
            side,
            ox * build.eye_width + clear,
            oy * build.eye_height,
            build.eye_gap,
        );
        let sample = front_sampler.sample(fx * face_radius, (fy + build.eye_shift_y) * face_radius);
        projected[i] = pose.project_local(sample.point);
        normal_z_sum += rotate_quat(pose.orientation, sample.normal)[2];
    }

    (normal_z_sum > 0.0).then_some((projected, n))
}

/// Where the point between the eyes is on the canvas and how squarely it faces the viewer (1 fully);
/// none when it faces away.
pub(crate) fn project_between_eyes(
    preset: &PresetDef,
    front_sampler: &FrontSampler,
    pose: &PoseTransform,
) -> Option<(Vec2, f64)> {
    let face_radius = preset.primary.width.min(preset.primary.height) * 0.5;
    let sample = front_sampler.sample(0.0, preset.face.eye_shift_y * face_radius);
    let facing = rotate_quat(pose.orientation, sample.normal)[2];
    (facing > 0.0).then(|| (pose.project_local(sample.point), facing))
}

pub(crate) fn emit_eye<S: RenderSink>(
    sink: &mut S,
    preset: &PresetDef,
    front_sampler: &FrontSampler,
    pose: &PoseTransform,
    frame: &EngineFrame,
    index: usize,
    look: EyeLook,
) {
    if let Some((points, n)) = project_eye(preset, front_sampler, pose, frame, index, look) {
        emit_smooth_closed(sink, &points[..n]);
        sink.fill();
    }
}

/// The marks of a spinner, drawn behind the body.
pub(crate) fn emit_spinner_marks<S: RenderSink>(
    sink: &mut S,
    sp: &SpinnerFrame,
    frame_opacity: f64,
    color: &ColorDef,
    body_radius: f64,
) {
    for i in 0..sp.mark_count {
        match sp.marks[i] {
            SpinnerMark::None => {}
            SpinnerMark::Disc {
                x,
                y,
                radius,
                opacity,
            } => {
                let op = opacity * frame_opacity;
                if op <= 0.001 {
                    continue;
                }
                sink.save();
                sink.global_alpha(op as f32);
                sink.fill_rgb(color.body_rgb);
                sink.begin_path();
                sink.arc(
                    (x * body_radius) as f32,
                    (y * body_radius) as f32,
                    (radius * body_radius) as f32,
                    0.0,
                    (2.0 * PI) as f32,
                );
                sink.close_path();
                sink.fill();
                sink.restore();
            }
            SpinnerMark::Ring {
                x,
                y,
                radius,
                width: rw,
                opacity,
                share,
            } => {
                let op = opacity * frame_opacity;
                if op <= 0.001 || share <= 0.001 {
                    continue;
                }
                sink.save();
                sink.global_alpha(op as f32);
                sink.stroke_rgb(color.body_rgb);
                sink.line_width((rw * body_radius) as f32);
                sink.line_round();
                sink.begin_path();
                let start = (-PI * 0.5) as f32;
                let end = if share >= 0.999 {
                    (1.5 * PI) as f32
                } else {
                    (-PI * 0.5 + share * 2.0 * PI) as f32
                };
                sink.arc(
                    (x * body_radius) as f32,
                    (y * body_radius) as f32,
                    (radius * body_radius) as f32,
                    start,
                    end,
                );
                sink.stroke();
                sink.restore();
            }
            SpinnerMark::Line {
                points,
                len,
                width: lw,
                opacity,
            } => {
                let op = opacity * frame_opacity;
                if op <= 0.001 || len < 2 {
                    continue;
                }
                sink.save();
                sink.global_alpha(op as f32);
                sink.stroke_rgb(color.body_rgb);
                sink.line_width((lw * body_radius) as f32);
                sink.line_round();
                sink.begin_path();
                sink.move_to(
                    (points[0][0] * body_radius) as f32,
                    (points[0][1] * body_radius) as f32,
                );
                for p in &points[1..len] {
                    sink.line_to((p[0] * body_radius) as f32, (p[1] * body_radius) as f32);
                }
                sink.stroke();
                sink.restore();
            }
            SpinnerMark::Bar {
                x,
                y,
                top,
                bottom,
                height: bh,
                turn,
                about,
                scale: bscale,
                opacity,
            } => {
                let op = opacity * frame_opacity;
                if op <= 0.001 {
                    continue;
                }
                let top_r = top * 0.5;
                let bot_r = bottom * 0.5;
                let reach = bh * 0.5;
                let tr = radians(turn);
                let cos_t = tr.cos();
                let sin_t = tr.sin();
                sink.save();
                sink.global_alpha(op as f32);
                sink.fill_rgb(color.body_rgb);
                sink.begin_path();
                let mut first = true;
                for step in 0..=BAR_END_STEPS {
                    let a = PI + (step as f64 / BAR_END_STEPS as f64) * PI;
                    let lx = top_r * a.cos();
                    let ly = -reach + top_r + top_r * a.sin();
                    let px = x + lx * bscale - about[0];
                    let py = y + ly * bscale - about[1];
                    let tx = (about[0] + px * cos_t - py * sin_t) * body_radius;
                    let ty = (about[1] + px * sin_t + py * cos_t) * body_radius;
                    if first {
                        sink.move_to(tx as f32, ty as f32);
                        first = false;
                    } else {
                        sink.line_to(tx as f32, ty as f32);
                    }
                }
                for step in 0..=BAR_END_STEPS {
                    let a = (step as f64 / BAR_END_STEPS as f64) * PI;
                    let lx = bot_r * a.cos();
                    let ly = reach - bot_r + bot_r * a.sin();
                    let px = x + lx * bscale - about[0];
                    let py = y + ly * bscale - about[1];
                    let tx = (about[0] + px * cos_t - py * sin_t) * body_radius;
                    let ty = (about[1] + px * sin_t + py * cos_t) * body_radius;
                    sink.line_to(tx as f32, ty as f32);
                }
                sink.close_path();
                sink.fill();
                sink.restore();
            }
        }
    }
}

/// The transform of the moved body group: zoom, squash and position, or the spinner's while it
/// takes the body's place. `half_height` is how far the body reaches below its centre.
pub(crate) fn scene_transform(frame: &EngineFrame, body_radius: f64, half_height: f64) -> [f32; 6] {
    if let Some(ref sp) = frame.spinner {
        let left = 1.0 - sp.amount;
        let base = frame.zoom / REST_ZOOM;
        let sz = base * left + sp.core.radius * sp.amount;
        let turn = radians(sp.core.turn);
        let ct = turn.cos();
        let st = turn.sin();
        [
            (sz * frame.squash[0] * ct) as f32,
            (sz * frame.squash[0] * st) as f32,
            (-sz * frame.squash[1] * st) as f32,
            (sz * frame.squash[1] * ct) as f32,
            ((base * frame.position[0] + sp.core.x) * body_radius) as f32,
            ((-base * frame.position[1] + sp.core.y) * body_radius) as f32,
        ]
    } else {
        let sz = frame.zoom / REST_ZOOM;
        let anchored = -frame.squash_anchor * (1.0 - frame.squash[1]) * half_height;
        [
            (sz * frame.squash[0]) as f32,
            0.0,
            0.0,
            (sz * frame.squash[1]) as f32,
            (sz * frame.position[0] * body_radius) as f32,
            (sz * (-frame.position[1] * body_radius + anchored)) as f32,
        ]
    }
}

/// The spinner's core, the disc or drop the body turns into.
pub(crate) fn emit_spinner_core<S: RenderSink>(
    sink: &mut S,
    sp: &SpinnerFrame,
    scene_opacity: f64,
    round: f64,
    color: &ColorDef,
    body_radius: f64,
) {
    if round > 0.001 {
        sink.save();
        sink.global_alpha((scene_opacity * round) as f32);
        sink.fill_rgb(color.body_rgb);
        sink.begin_path();
        if sp.core.drop {
            let disc = body_radius * DROP_DISC;
            let lean = (disc / body_radius).acos();
            let x = disc * lean.sin();
            let y = disc * lean.cos();
            sink.move_to(0.0, body_radius as f32);
            sink.line_to(x as f32, y as f32);
            sink.arc(
                0.0,
                0.0,
                disc as f32,
                (PI * 0.5 - lean) as f32,
                (PI * 0.5 + lean - 2.0 * PI) as f32,
            );
            sink.close_path();
        } else {
            sink.arc(0.0, 0.0, body_radius as f32, 0.0, (2.0 * PI) as f32);
            sink.close_path();
        }
        sink.fill();
        sink.restore();
    }
}

/// How a solid head is held this frame, with the turn that looking for something gives it.
pub(crate) fn head_of(frame: &EngineFrame, motion: &Motion) -> Quat {
    let head = frame_orientation(frame.rotation, frame.orientation);
    if motion.sweep.is_none() {
        return head;
    }
    let [ex, ey] = motion.look;
    let aside = quat_from_axis_angle([0.0, 1.0, 0.0], ex * LOOK_TURN);
    let down = quat_from_axis_angle([1.0, 0.0, 0.0], -ey * LOOK_TURN);
    let roll = quat_from_axis_angle([0.0, 0.0, 1.0], motion.turn * 0.4);
    mul_quat(roll, mul_quat(mul_quat(aside, down), head))
}

/// The pose of a part that sits on the head, or beside it.
fn node_pose(node: &BodyNodeDef, head_orient: Quat, perspective: f64) -> PoseTransform {
    let base = if node.follows_head { head_orient } else { [1.0, 0.0, 0.0, 0.0] };
    let [x, y, z] = node.rotation.map(radians);
    PoseTransform::new(
        mul_quat(base, quat_from_euler(x, y, z)),
        rotate_quat(base, node.position),
        perspective,
    )
}

/// How far a part is towards the viewer, and whether it is drawn over the head.
fn node_depth(node: &BodyNodeDef, head_orient: Quat) -> (f64, bool) {
    let base = if node.follows_head { head_orient } else { [1.0, 0.0, 0.0, 0.0] };
    let depth = rotate_quat(base, node.position)[2];
    let radius = node_camera_depth_radius(base, node.rotation.map(radians), &node.surface);
    (depth, depth > radius * ACCESSORY_FRONT_CROSSING_RATIO)
}

/// The outline of an eye that sits on a ball of its own, level with the ball's middle.
fn project_eye_on_node(
    preset: &PresetDef,
    node: &BodyNodeDef,
    pose: &PoseTransform,
    frame: &EngineFrame,
    index: usize,
) -> Option<([Vec2; MAX_EYE_POINTS], usize)> {
    let side = if index == 0 { -1.0 } else { 1.0 };
    let face_radius = preset.primary.width.min(preset.primary.height) * 0.5;
    let size = frame.eye_scales[index] * frame.eye_size;
    let mut raw = [[0.0; 2]; MAX_EYE_POINTS];
    let n = eye_outline(&frame.eyes[index], size, frame.lids, &mut raw);
    if n < 3 {
        return None;
    }
    let sampler = FrontSampler::new(&node.surface);
    let mut facing = 0.0;
    for p in &mut raw[..n] {
        let sample = sampler.sample(
            side * p[0] * preset.face.eye_width * face_radius,
            (preset.face.eye_shift_y - p[1] * preset.face.eye_height) * face_radius,
        );
        *p = pose.project_local(sample.point);
        facing += rotate_quat(pose.orientation, sample.normal)[2];
    }
    (facing > 0.0).then_some((raw, n))
}

/// An eye on its own ball, cut off where the ball ends. The path drawn last is the ball's outline.
fn emit_eye_on_node<S: RenderSink>(
    sink: &mut S,
    preset: &PresetDef,
    node: &BodyNodeDef,
    pose: &PoseTransform,
    frame: &EngineFrame,
    index: usize,
    color: &ColorDef,
) {
    let Some((points, n)) = project_eye_on_node(preset, node, pose, frame, index) else {
        return;
    };
    sink.save();
    sink.clip();
    if let Some(iris) = preset.features.iris {
        let centre = [0, 1].map(|k| points[..n].iter().map(|p| p[k]).sum::<f64>() / n as f64);
        // wide open only: a closed or smiling eye is a line
        let across = |angle: f64| {
            let (s, c) = angle.sin_cos();
            points[..n]
                .iter()
                .map(|p| ((p[0] - centre[0]) * c + (p[1] - centre[1]) * s).abs())
                .fold(0.0, f64::max)
        };
        let up = rotate_quat(pose.orientation, [0.0, 1.0, 0.0]);
        let along = up[1].atan2(up[0]);
        let (rx, ry) = (across(along + PI * 0.5), across(along));
        if ry > rx * 1.4 {
            sink.fill_rgb(iris);
            sink.begin_path();
            sink.ellipse(
                centre[0] as f32,
                centre[1] as f32,
                (ry * 1.28) as f32,
                (rx * 2.5) as f32,
                along as f32,
                0.0,
                (2.0 * PI) as f32,
            );
            sink.close_path();
            sink.fill();
        }
    }
    sink.fill_rgb(color.eye_rgb);
    emit_smooth_closed(sink, &points[..n]);
    sink.fill();
    sink.restore();
}

/// A smile drawn on the head, as much of it as faces the viewer.
fn emit_smile<S: RenderSink>(
    sink: &mut S,
    [reach, corner, sag]: [f64; 3],
    front_sampler: &FrontSampler,
    pose: &PoseTransform,
    color: &ColorDef,
) {
    let mut line = [[0.0f32; 2]; SMILE_POINTS];
    let mut n = 0;
    for i in 0..SMILE_POINTS {
        let t = i as f64 / (SMILE_POINTS - 1) as f64 * 2.0 - 1.0;
        let sample = front_sampler.sample(t * reach, corner + sag * (1.0 - t * t));
        if rotate_quat(pose.orientation, sample.normal)[2] > SMILE_FACING {
            line[n] = pose.project_local(sample.point).map(|v| v as f32);
            n += 1;
        }
    }
    if n * 2 < SMILE_POINTS {
        return;
    }
    sink.stroke_rgb(color.eye_rgb);
    sink.line_width(SMILE_WIDTH as f32);
    sink.line_round();
    sink.begin_path();
    sink.move_to(line[0][0], line[0][1]);
    for [x, y] in &line[1..n] {
        sink.line_to(*x, *y);
    }
    sink.stroke();
}

pub fn render_avatar_frame<S: RenderSink>(
    sink: &mut S,
    width: f64,
    height: f64,
    preset: &PresetDef,
    frame: &EngineFrame,
    color: &ColorDef,
) {
    let side = width.min(height);
    if side <= 0.0 {
        return;
    }
    let scale = side / VIEWBOX_SIZE;
    let body_radius = (preset.primary.width + preset.primary.height) * 0.25;
    let round = frame.spinner.as_ref().map(|s| s.round).unwrap_or(0.0);
    let scene_opacity =
        frame.opacity * frame.spinner.as_ref().map(|s| s.core.opacity).unwrap_or(1.0);

    sink.save();
    sink.translate((width * 0.5) as f32, (height * 0.5) as f32);
    sink.scale(scale as f32, scale as f32);

    // 1. Spinner marks drawn behind the body
    if let Some(ref sp) = frame.spinner {
        emit_spinner_marks(sink, sp, frame.opacity, color, body_radius);
    }

    // 2. Scene transform for moved body group
    let motion = Motion::of(frame.outline);
    let mut transform = scene_transform(frame, body_radius, preset.primary.height * 0.5);
    transform[4] += (motion.shift * body_radius) as f32;

    sink.save();
    sink.global_alpha(scene_opacity as f32);
    sink.transform(transform);

    let head_orient = head_of(frame, &motion);
    let head_pose = PoseTransform::new(head_orient, [0.0, 0.0, 0.0], preset.face.perspective);

    let faceless = frame
        .spinner
        .as_ref()
        .map(|s| s.amount >= 0.5)
        .unwrap_or(false);

    // The body nodes, then the details of the face, from the farthest to the nearest (stack only)
    let nodes = &preset.nodes[..preset.nodes.len().min(MAX_NODES)];
    let details = &preset.features.details[..preset.features.details.len().min(MAX_NODES - nodes.len())];
    let part_count = nodes.len() + details.len();
    let part = |i: usize| match i.checked_sub(nodes.len()) {
        None => &nodes[i],
        Some(d) => &details[d].part,
    };
    let mut order = [(0usize, 0.0f64, false); MAX_NODES];
    for i in 0..part_count {
        let (depth, front) = node_depth(part(i), head_orient);
        order[i] = (i, depth, front);
    }
    // Insertion sort by depth ascending; a detail is painted on the body, so it comes after it
    let after = |a: (usize, f64, bool), b: (usize, f64, bool)| {
        (a.0 >= nodes.len(), a.1) > (b.0 >= nodes.len(), b.1)
    };
    for i in 1..part_count {
        let key = order[i];
        let mut j = i;
        while j > 0 && after(order[j - 1], key) {
            order[j] = order[j - 1];
            j -= 1;
        }
        order[j] = key;
    }

    let emit_parts = |sink: &mut S, front: bool| {
        if round >= 0.999 || !order[..part_count].iter().any(|o| o.2 == front) {
            return;
        }
        sink.save();
        sink.global_alpha((scene_opacity * (1.0 - round)) as f32);
        sink.fill_rgb(color.body_rgb);
        for &(i, _, _) in order[..part_count].iter().filter(|o| o.2 == front) {
            let node = part(i);
            let pose = node_pose(node, head_orient, preset.face.perspective);
            let detail = i.checked_sub(nodes.len()).map(|d| details[d].tone);
            if detail.is_some() && faceless {
                continue;
            }
            if let Some(tone) = detail {
                sink.fill_rgb(match tone {
                    Tone::Pale(k) => tint(color.body_rgb, k as f32),
                    Tone::Eye => color.eye_rgb,
                });
            }
            emit_surface_path(sink, &pose, &node.surface);
            sink.fill();
            let eye = preset.features.eye_nodes.and_then(|on| on.iter().position(|&n| n == i));
            if let Some(index) = eye.filter(|_| !faceless) {
                emit_eye_on_node(sink, preset, node, &pose, frame, index, color);
            }
        }
        sink.restore();
    };

    // 3. Parts behind the head
    emit_parts(sink, false);

    // 4. Primary head + 5. Eyes clipped to head silhouette
    if round < 0.999 {
        sink.fill_rgb(color.body_rgb);
        emit_surface_path(sink, &head_pose, &preset.primary);
        sink.fill();

        if !faceless {
            let front_sampler = FrontSampler::new(&preset.primary);
            let look = EyeLook {
                size_gain: 1.0,
                lids: frame.lids,
            };
            sink.save();
            // Current path is still the head silhouette from `emit_surface_path` above.
            sink.clip();
            sink.global_alpha((scene_opacity * (1.0 - round)) as f32);
            if let Some((at, opacity)) = motion.sweep.filter(|(_, o)| *o > 0.001) {
                emit_sweep(sink, 0.0, at + motion.turn, scene_opacity * opacity, color);
            }
            if let Some(smile) = preset.features.smile {
                emit_smile(sink, smile, &front_sampler, &head_pose, color);
            }
            if preset.features.eye_nodes.is_none() {
                sink.fill_rgb(color.eye_rgb);
                emit_eye(sink, preset, &front_sampler, &head_pose, frame, 0, look);
                emit_eye(sink, preset, &front_sampler, &head_pose, frame, 1, look);
            }
            sink.restore();
        }
    }

    // 6. Parts in front of the head
    emit_parts(sink, true);

    // 7. Spinner core disc / drop
    if let Some(ref sp) = frame.spinner {
        emit_spinner_core(sink, sp, scene_opacity, round, color, body_radius);
    }

    sink.restore();
    sink.restore();
}
