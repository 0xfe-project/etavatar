//! Native Rust avatar engine & renderer for `etavatar` (`nshm`).
//!
//! Moves the entire 3D avatar simulation (clips, springs, spinners, gaze, gestures,
//! parametric face morphing, analytical/support-function silhouettes) and 2D Canvas
//! drawing into compiled Rust with zero per-frame JS execution and zero SVG string
//! serialization/parsing.

pub mod catalog;
pub mod data;
pub mod engine;
pub mod faces;
pub mod flat;
mod liquid;
pub mod math;
pub mod motions;
mod profile;
pub mod render;
pub mod shapes;
pub mod solid;
pub mod spinners;
pub mod surfaces;

use std::cell::RefCell;
use std::rc::Rc;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::catalog::{Avatars, shape_of_preset};
use crate::data::{COLORS, color_index, preset_index};
use crate::engine::{AvatarEngine, FreePose, seed_of_name};
use crate::flat::render_flat_frame;
use crate::math::{clip_rotation, frame_orientation};
use crate::motions::{FlatPlayer, Motion};
use crate::render::{PainterSink, RenderSink};
use crate::solid::render_solid_frame;
use crate::shapes::shape_index;

fn is_3d_mode(mode: &str) -> bool {
    mode.eq_ignore_ascii_case("3d")
}

/// The place of a preset's silhouette, in either mode.
fn shape_in(is_3d: bool, preset: &str) -> usize {
    if is_3d {
        shape_of_preset(preset_index(preset))
    } else {
        shape_index(preset)
    }
}

/// What the nshm exports to TSX, imported from `etavatar`.
#[native_module("etavatar")]
fn native(registry: &mut Registry) {
    registry
        .register::<Badge>()
        .register::<NativeAvatar>()
        .module::<Avatars>()
        .module::<Format>()
        .class::<Counter>();
}

// --- NativeAvatar component ---

const GRAB_THRESHOLD: f64 = 4.0;
/// An avatar this many points wide or less, as in a list, moves at half the frames: at that size the
/// rest do not show, and a list can hold many at work.
const SMALL: f64 = 48.0;
const SMALL_FRAME: f64 = 1.0 / 34.0;
/// The drawing, in sizes of the avatar's box: it jumps, stretches and throws things out of it.
const OVERDRAW: f64 = 1.5;

#[derive(Clone, Copy)]
struct DragState {
    start_x: f64,
    start_y: f64,
    grabbed: bool,
    head: [f64; 3],
    position: [f64; 2],
    zoom: f64,
}

struct AvatarRuntime {
    engine: AvatarEngine,
    /// Acts out the states that move the whole body.
    player: FlatPlayer,
    /// Which silhouette it is, or the one closest to the solid character it is.
    shape: usize,
    drag: Option<DragState>,
    last_gesture_seq: u32,
    last_status_key: String,
    frame_count: u32,
}

impl AvatarRuntime {
    /// Starts `state`, or holds it still at its most telling moment.
    fn set_state(&mut self, state: &str, still: bool) {
        let motion = Motion::of(state).unwrap_or(Motion::Idle);
        if still {
            self.player.hold(motion);
        } else {
            self.player.play(motion);
        }
        self.engine.set_state(if motion == Motion::Idle { state } else { "idle" });
    }

    fn set_face(&mut self, face: &str) {
        let face = Some(face).filter(|f| !f.is_empty());
        self.engine.set_face(face);
        self.player.set_face(face);
    }
}

/// Props for [`NativeAvatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeAvatarProps {
    /// Render mode: `"3d"` (3D projected presets) or `"2d"` / `"flat"` (2D flat silhouettes).
    pub mode: Prop<SharedString>,
    /// Preset id (3D: `sunee`..`onee`; 2D: `claude`..`frog`).
    pub preset: Prop<SharedString>,
    /// Dopamine color id (`coral`, `tangerine`, `lemon`, `mint`, `sky`, `grape`, `berry`, `obsidian`, ...).
    pub color: Prop<SharedString>,
    /// Lifecycle state id (`idle`, `thinking`, `searching`, ...).
    pub state: Prop<SharedString>,
    /// How much of the job is done, 0 to 1, shown in the `progress` state.
    pub progress: Prop<f64>,
    /// Monotonic counter to replay the current state.
    pub state_seq: Prop<u32>,
    /// Optional face override (`""` for automatic).
    pub face: Prop<SharedString>,
    /// Overlay gesture name (`nod`, `bounce`, `spin`, or `""`).
    pub gesture: Prop<SharedString>,
    /// Monotonic counter to trigger the gesture.
    pub gesture_seq: Prop<u32>,
    /// Canvas width & height in points.
    pub size: Prop<f64>,
    /// Frozen static thumbnail mode (skips 60fps loop); the avatar holds one pose of its state.
    pub frozen: Prop<bool>,
    /// Compact clip list mode.
    pub compact: Prop<bool>,
    /// Allow 3D drag rotation.
    pub draggable: Prop<bool>,
    /// Follow pointer gaze.
    pub follow_pointer: Prop<bool>,
    /// Allow state handover.
    pub handover: Prop<bool>,
}

/// Events emitted by [`NativeAvatar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeAvatarEvent {
    /// Emitted when status changes (`state|clip|face|morph|dragging`).
    StatusChange(SharedString),
}

/// High-performance native Rust 3D avatar canvas.
#[component]
pub fn NativeAvatar(props: NativeAvatarProps, cx: Scope<NativeAvatarEvent>) -> impl IntoElement {
    let initial_preset = props.preset.get();
    let initial_compact = props.compact.get();
    let initial_frozen = props.frozen.get();

    let initial_is_3d = is_3d_mode(props.mode.get().as_ref());
    let mut eng = AvatarEngine::new(seed_of_name(initial_preset.as_ref()), initial_compact);
    eng.set_handover(props.handover.get());
    eng.set_compact(initial_compact);
    eng.set_outline_states(true);
    if initial_frozen {
        eng.set_pose(Some(FreePose {
            rotation: Some([0.0, 0.0, 0.0]),
            orientation: None,
            position: Some([0.0, 0.0]),
            zoom: Some(0.6),
        }));
    }

    let mut runtime = AvatarRuntime {
        engine: eng,
        player: FlatPlayer::default(),
        shape: shape_in(initial_is_3d, initial_preset.as_ref()),
        drag: None,
        last_gesture_seq: 0,
        last_status_key: String::new(),
        frame_count: 0,
    };
    runtime.player.set_progress(props.progress.get());
    runtime.set_state(props.state.get().as_ref(), initial_frozen);
    runtime.set_face(props.face.get().as_ref());
    let rt = Rc::new(RefCell::new(runtime));

    let tick = signal(0u64);
    let bump = move || {
        tick.update(|n| *n = n.wrapping_add(1));
    };

    let emit_status = {
        let rt = Rc::clone(&rt);
        move || {
            let mut r = rt.borrow_mut();
            let (engine_state, clip, face, morph) = r.engine.status();
            let st = match r.player.state() {
                Motion::Idle => engine_state,
                motion => motion.name(),
            };
            let dragging = r.drag.map(|d| d.grabbed).unwrap_or(false);
            let morph_s = morph.unwrap_or("");
            let key = format!(
                "{st}|{clip}|{face}|{morph_s}|{}",
                if dragging { 1 } else { 0 }
            );
            if key != r.last_status_key {
                r.last_status_key = key.clone();
                drop(r);
                cx.emit(NativeAvatarEvent::StatusChange(key.into()));
            }
        }
    };

    // React to render mode, lifecycle state changes & replay triggers
    {
        let rt = Rc::clone(&rt);
        let mode_prop = props.mode.clone();
        let state_prop = props.state.clone();
        let state_seq_prop = props.state_seq.clone();
        let frozen_prop = props.frozen.clone();
        let emit_status = emit_status.clone();
        effect(move || {
            // the other mode picks the state up from its beginning
            let _mode = mode_prop.get();
            let st = state_prop.get();
            let _seq = state_seq_prop.get();
            {
                let mut r = rt.borrow_mut();
                r.set_state(st.as_ref(), frozen_prop.get() || reduce_motion());
            }
            if !frozen_prop.get() {
                emit_status();
            }
            bump();
        });
    }

    // React to the silhouette
    {
        let rt = Rc::clone(&rt);
        let mode_prop = props.mode.clone();
        let preset_prop = props.preset.clone();
        effect(move || {
            let is_3d = is_3d_mode(mode_prop.get().as_ref());
            rt.borrow_mut().shape = shape_in(is_3d, preset_prop.get().as_ref());
        });
    }

    // React to decoupled face override
    {
        let rt = Rc::clone(&rt);
        let face_prop = props.face.clone();
        let emit_status = emit_status.clone();
        effect(move || {
            let f = face_prop.get();
            rt.borrow_mut().set_face(f.as_ref());
            emit_status();
            bump();
        });
    }

    // React to overlay gestures
    {
        let rt = Rc::clone(&rt);
        let gesture_prop = props.gesture.clone();
        let gesture_seq_prop = props.gesture_seq.clone();
        let frozen_prop = props.frozen.clone();
        effect(move || {
            let g = gesture_prop.get();
            let seq = gesture_seq_prop.get();
            if frozen_prop.get() || g.is_empty() {
                return;
            }
            let mut r = rt.borrow_mut();
            if seq == r.last_gesture_seq {
                return;
            }
            r.last_gesture_seq = seq;
            r.engine.poke(g.as_ref());
            r.player.poke(g.as_ref());
            drop(r);
            bump();
        });
    }

    // Native animation loop, a frame at a time (skipped for frozen thumbnails or reduced motion)
    {
        let rt = Rc::clone(&rt);
        let frozen_prop = props.frozen.clone();
        let size_prop = props.size.clone();
        let emit_status = emit_status.clone();
        effect(move || {
            if frozen_prop.get() || reduce_motion() {
                emit_status();
                return;
            }
            emit_status();
            let alive = Rc::new(RefCell::new(true));
            let active_task: Rc<RefCell<Option<Spawned<()>>>> = Rc::new(RefCell::new(None));

            fn schedule(
                rt: Rc<RefCell<AvatarRuntime>>,
                alive: Rc<RefCell<bool>>,
                active_task: Rc<RefCell<Option<Spawned<()>>>>,
                last_time: nsh_core::time::Instant,
                size: Prop<f64>,
                emit_status: impl Fn() + Clone + 'static,
                bump: impl Fn() + Clone + 'static,
            ) {
                let alive_c = Rc::clone(&alive);
                let active_c = Rc::clone(&active_task);
                let rt_c = Rc::clone(&rt);
                let emit_c = emit_status.clone();
                let bump_c = bump.clone();
                let handle = request_animation_frame(move |now| {
                    if !*alive_c.borrow() {
                        return;
                    }
                    let passed = now.saturating_duration_since(last_time).as_secs_f64();
                    if passed < SMALL_FRAME && size.get_untracked() <= SMALL {
                        schedule(rt_c, alive_c, active_c, last_time, size, emit_c, bump_c);
                        return;
                    }
                    let dt = passed.clamp(0.001, 0.05);
                    let should_emit = {
                        let mut r = rt_c.borrow_mut();
                        r.engine.advance(dt);
                        let shape = r.shape;
                        r.player.advance(dt, shape);
                        r.frame_count = r.frame_count.wrapping_add(1);
                        r.frame_count % 6 == 0
                    };
                    if should_emit {
                        emit_c();
                    }
                    bump_c();
                    schedule(rt_c, alive_c, active_c, now, size, emit_c, bump_c);
                });
                *active_task.borrow_mut() = Some(handle);
            }

            schedule(
                Rc::clone(&rt),
                Rc::clone(&alive),
                Rc::clone(&active_task),
                nsh_core::time::Instant::now(),
                size_prop.clone(),
                emit_status.clone(),
                bump,
            );

            cleanup(move || {
                *alive.borrow_mut() = false;
                if let Some(t) = active_task.borrow_mut().take() {
                    t.cancel();
                }
            });
        });
    }

    let end_drag = {
        let rt = Rc::clone(&rt);
        let emit_status = emit_status.clone();
        move || {
            let was_grabbed = {
                let mut r = rt.borrow_mut();
                match r.drag.take() {
                    Some(d) => {
                        if d.grabbed {
                            r.engine.release_pose();
                            r.player.set_held(false);
                        }
                        d.grabbed
                    }
                    None => false,
                }
            };
            if was_grabbed {
                emit_status();
                bump();
            }
        }
    };

    let mode_prop = props.mode.clone();
    let preset_prop = props.preset.clone();
    let color_prop = props.color.clone();
    let size_prop = props.size.clone();
    let draggable_prop = props.draggable.clone();
    let follow_prop = props.follow_pointer.clone();
    let frozen_prop = props.frozen.clone();

    let rt_draw = Rc::clone(&rt);
    let still_prop = props.frozen.clone();
    let progress_prop = props.progress.clone();
    let size_w = size_prop.clone();
    let size_h = size_prop.clone();
    let size_move = size_prop.clone();
    let size_at = size_prop.clone();
    let size_side = size_prop.clone();

    let can_drag = !frozen_prop.get() && draggable_prop.get();
    let can_hover = !frozen_prop.get() && (draggable_prop.get() || follow_prop.get());

    // the drawing reaches past the avatar's box, which the canvas would cut it off at
    let drawing_at = move || px((size_at.get() * (1.0 - OVERDRAW) * 0.5) as f32);
    let drawing_side = move || px((size_side.get() * OVERDRAW) as f32);

    let drawing = canvas(move || {
        let _ = tick.get();
        let side = size_prop.get();
        let is_3d = is_3d_mode(mode_prop.get().as_ref());
        let cid = color_index(color_prop.get().as_ref());
        rt_draw.borrow_mut().player.set_progress(progress_prop.get());
        let r = rt_draw.borrow();
        let mut frame = r.engine.frame();
        if still_prop.get() || reduce_motion() {
            // a blink the picture would be stuck in
            frame.lids = 0.0;
        }
        let mut sink = PainterSink::new();
        let margin = (side * (OVERDRAW - 1.0) * 0.5) as f32;
        sink.translate(margin, margin);
        if is_3d {
            let pid = preset_index(preset_prop.get().as_ref());
            render_solid_frame(&mut sink, side, side, pid, &frame, &COLORS[cid], &r.player);
        } else {
            let sid = shape_index(preset_prop.get().as_ref());
            render_flat_frame(&mut sink, side, side, sid, &frame, &COLORS[cid], &r.player);
        }
        sink.finish()
    })
    .absolute()
    .left(drawing_at.clone())
    .top(drawing_at)
    .w(drawing_side.clone())
    .h(drawing_side)
    .pointer_events(PointerEvents::None);

    let mut el = view()
        .relative()
        .w(move || px(size_w.get() as f32))
        .h(move || px(size_h.get() as f32))
        .child(drawing);

    if can_drag {
        let rt_down = Rc::clone(&rt);
        let drag_down = draggable_prop.clone();
        let frozen_down = frozen_prop.clone();
        let rt_up = Rc::clone(&rt);
        let end_drag_mup = end_drag.clone();
        el = el
            .cursor(Cursor::Grab)
            .on_press_down(move |e: &PressEvent| {
                if !drag_down.get() || frozen_down.get() {
                    return;
                }
                let mut r = rt_down.borrow_mut();
                let frame = r.engine.frame();
                r.drag = Some(DragState {
                    start_x: e.page_position.x.0 as f64,
                    start_y: e.page_position.y.0 as f64,
                    grabbed: false,
                    head: clip_rotation(frame_orientation(frame.rotation, frame.orientation)),
                    position: frame.position,
                    zoom: frame.zoom,
                });
            })
            .on_press_up(move |_: &PressEvent| {
                // A press also ends when the mouse moves off with its button down: a head already
                // grabbed stays so until the button is released.
                let mut r = rt_up.borrow_mut();
                r.drag = r.drag.filter(|d| d.grabbed);
            })
            .on_mouse_up(move |_: &MouseEvent| {
                end_drag_mup();
            });
    }

    if can_hover {
        let rt_move = Rc::clone(&rt);
        let rt_leave = Rc::clone(&rt);
        let drag_move = draggable_prop.clone();
        let frozen_move = frozen_prop.clone();
        let end_drag_move = end_drag.clone();
        let end_drag_leave = end_drag.clone();
        let emit_move = emit_status.clone();
        el = el
            .on_mouse_move(move |e: &MouseEvent| {
                if frozen_move.get() {
                    return;
                }
                if drag_move.get() {
                    let has_drag = rt_move.borrow().drag.is_some();
                    if has_drag {
                        if e.pressed_button.is_none() {
                            end_drag_move();
                            return;
                        }
                        let (newly_grabbed, updated) = {
                            let mut r = rt_move.borrow_mut();
                            let Some(mut d) = r.drag else { return };
                            let dx = (e.page_position.x.0 as f64) - d.start_x;
                            let dy = (e.page_position.y.0 as f64) - d.start_y;
                            let mut newly = false;
                            if !d.grabbed {
                                if dx.hypot(dy) < GRAB_THRESHOLD {
                                    return;
                                }
                                d.grabbed = true;
                                r.engine.set_gaze(None);
                                r.player.set_held(true);
                                newly = true;
                            }
                            r.drag = Some(d);
                            r.engine.set_pose(Some(FreePose {
                                rotation: Some([
                                    d.head[0] - dy * 0.45,
                                    d.head[1] + dx * 0.45,
                                    d.head[2],
                                ]),
                                orientation: None,
                                position: Some(d.position),
                                zoom: Some(d.zoom),
                            }));
                            (newly, true)
                        };
                        if newly_grabbed {
                            emit_move();
                        }
                        if updated {
                            bump();
                        }
                        return;
                    }
                }
                if follow_prop.get() && !reduce_motion() {
                    let s = size_move.get();
                    if s > 0.0 {
                        let nx = (((e.position.x.0 as f64) / s) * 2.0 - 1.0).clamp(-1.0, 1.0);
                        let ny = (1.0 - ((e.position.y.0 as f64) / s) * 2.0).clamp(-1.0, 1.0);
                        rt_move.borrow_mut().engine.set_gaze(Some([nx, ny]));
                    }
                }
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                end_drag_leave();
                if follow_prop.get() {
                    rt_leave.borrow_mut().engine.set_gaze(None);
                }
            });
    }

    el
}

// --- Existing template exports kept for compatibility ---

/// The props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// The text.
    pub label: Prop<SharedString>,
}

/// The events of a [`Badge`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BadgeEvent {
    /// The badge was pressed.
    Press,
}

/// A pill with a label; pressing it reports `onPress`.
#[component]
pub fn Badge(props: BadgeProps, cx: Scope<BadgeEvent>) -> impl IntoElement {
    view()
        .px_4()
        .py_2()
        .rounded_full()
        .bg(move || theme().primary)
        .active(|s| s.bg(move || theme().primary.opacity(0.9)))
        .on_press(move || cx.emit(BadgeEvent::Press))
        .child(text(props.label).text_color(move || theme().primary_foreground))
}

/// Text helpers.
#[module]
pub struct Format;

#[module]
impl Format {
    /// "once", "twice", "3 times".
    pub fn times(count: u32) -> String {
        match count {
            1 => "once".to_owned(),
            2 => "twice".to_owned(),
            n => format!("{n} times"),
        }
    }
}

/// A count kept in Rust.
#[class]
pub struct Counter {
    count: u32,
}

#[class]
impl Counter {
    /// A counter at 0.
    pub fn new() -> Self {
        Counter { count: 0 }
    }

    /// Adds one; the new count.
    pub fn increment(&mut self) -> u32 {
        self.count += 1;
        self.count
    }

    /// The count.
    #[getter]
    pub fn count(&self) -> u32 {
        self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::PRESETS;
    use crate::shapes::SHAPES;
    use crate::render::{HeadlessSink, render_avatar_frame};

    #[test]
    fn engine_size_is_tiny() {
        let sz = std::mem::size_of::<AvatarEngine>();
        assert!(sz <= 1536, "AvatarEngine should be <= 1.5 KB, got {sz} bytes");
    }

    #[test]
    fn renders_all_presets_and_states() {
        let states = ["idle", "thinking", "searching", "working", "sleeping", "finished"];
        let mut sink = HeadlessSink::default();
        for preset in &PRESETS {
            let mut eng = AvatarEngine::new(seed_of_name(preset.id), false);
            for f in 0..60 {
                if f % 10 == 0 {
                    eng.set_state(states[(f / 10) % states.len()]);
                }
                eng.advance(1.0 / 60.0);
                let frame = eng.frame();
                render_avatar_frame(&mut sink, 300.0, 300.0, preset, &frame, &COLORS[0]);
            }
        }
        assert!(sink.ops > 10_000);
        assert!(sink.checksum.is_finite());
    }

    #[test]
    fn renders_all_shapes_and_states() {
        let states = ["idle", "thinking", "searching", "waiting", "sleeping", "finished"];
        let mut sink = HeadlessSink::default();
        let player = FlatPlayer::default();
        for (index, shape) in SHAPES.iter().enumerate() {
            let mut eng = AvatarEngine::new(seed_of_name(shape.id), false);
            eng.set_outline_states(true);
            for f in 0..60 {
                if f % 10 == 0 {
                    eng.set_state(states[(f / 10) % states.len()]);
                }
                eng.advance(1.0 / 60.0);
                let frame = eng.frame();
                render_flat_frame(&mut sink, 300.0, 300.0, index, &frame, &COLORS[0], &player);
            }
        }
        assert!(sink.ops > 10_000);
        assert!(sink.checksum.is_finite());
    }

    #[test]
    fn grabbing_keeps_the_head_where_it_is() {
        for rotation in [[20.0, 0.0, 0.0], [0.0, 0.0, -30.0], [12.0, 25.0, -30.0]] {
            let head = frame_orientation(rotation, None);
            let held = frame_orientation(clip_rotation(head), None);
            for (a, b) in head.iter().zip(held) {
                assert!((a - b).abs() < 1e-9, "{rotation:?}: {head:?} became {held:?}");
            }
        }
    }

    #[test]
    fn mode_parses_3d_vs_2d() {
        assert!(is_3d_mode("3d"));
        assert!(is_3d_mode("3D"));
        assert!(!is_3d_mode("2d"));
        assert!(!is_3d_mode("flat"));
        assert!(!is_3d_mode(""));
    }

    #[test]
    fn searching_keeps_the_shape_instead_of_a_spinner() {
        let mut eng = AvatarEngine::new(1, false);
        eng.set_outline_states(true);
        eng.set_state("searching");
        for _ in 0..60 {
            eng.advance(1.0 / 60.0);
        }
        let frame = eng.frame();
        assert!(frame.spinner.is_none());
        assert!(frame.outline.expect("an outline motion").amount > 0.5);
    }
}
