//! Zero-allocation AvatarEngine + Player + Clip sampler (exact port of `clips.ts`, `player.ts`, `engine.ts`).
//!
//! Entire engine state fits in a single stack-allocatable struct (~800 bytes) with ZERO
//! `HashMap`, `Vec`, or `String` allocations at runtime.

use std::f64::consts::PI;

use crate::data::{
    BAG_COUNT, BAG_LISTS, CLIPS, ClipDef, FACE_INSPECTING, FACES, FaceEye, Key1, Key2, Key3,
    MAX_BAG_LEN, STATES, SpinnerPattern, resolve_face_index, resolve_state_index,
};
use crate::faces::{inspect_eye_scales, inspect_lean_of_turn, morph_eye_shapes};
use crate::math::{Quat, Vec2, Vec3, clamp, frame_orientation, slerp_quat};
use crate::spinners::{
    MAX_SPINNER_MARKS, SPINNER_PAUSE_SECONDS, SpinnerCore, SpinnerMark, draw_spinner,
    spinner_shot_seconds,
};

pub const REST_ZOOM: f64 = 0.6;
const MIN_ZOOM: f64 = 0.25;
const MAX_ZOOM: f64 = 2.5;
const MIN_EYE_SIZE: f64 = 0.2;
const MAX_EYE_SIZE: f64 = 3.0;
const JOIN_SECONDS: f64 = 0.35;
const JOIN_EASE: [f64; 4] = [0.4, 0.0, 0.2, 1.0];
const FACE_SECONDS: f64 = 0.28;
const FACE_EASE: [f64; 4] = [0.4, 0.06, 0.18, 1.0];
const MAX_STEP_SECONDS: f64 = 0.1;
const OPEN_LIDS: f64 = 1e-4;
const SPRING_STEP: f64 = 1.0 / 120.0;
const GAZE_CATCH_UP: f64 = 0.14;
const ROUND_BY: f64 = 0.62;
const MAX_GESTURES: usize = 8;

#[inline(always)]
fn bezier_at(first: f64, second: f64, t: f64) -> f64 {
    let r = 1.0 - t;
    3.0 * r * r * t * first + 3.0 * r * t * t * second + t * t * t
}

#[inline(always)]
fn bezier_slope_at(first: f64, second: f64, t: f64) -> f64 {
    let r = 1.0 - t;
    3.0 * r * r * first + 6.0 * r * t * (second - first) + 3.0 * t * t * (1.0 - second)
}

#[inline]
pub fn clip_ease_at(ease: [f64; 4], time: f64) -> f64 {
    if time <= 0.0 {
        return 0.0;
    }
    if time >= 1.0 {
        return 1.0;
    }
    let [x1, y1, x2, y2] = ease;
    if x1 == y1 && x2 == y2 {
        return time;
    }
    let mut p = time;
    for _ in 0..8 {
        let err = bezier_at(x1, x2, p) - time;
        if err.abs() < 1e-6 {
            return bezier_at(y1, y2, p);
        }
        let slope = bezier_slope_at(x1, x2, p);
        if slope.abs() < 1e-6 {
            break;
        }
        p -= err / slope;
    }
    let mut lo = 0.0;
    let mut hi = 1.0;
    p = time;
    for _ in 0..24 {
        let r = bezier_at(x1, x2, p);
        if (r - time).abs() < 1e-6 {
            break;
        }
        if r < time {
            lo = p;
        } else {
            hi = p;
        }
        p = (lo + hi) * 0.5;
    }
    bezier_at(y1, y2, p)
}

#[inline]
fn sample_k1(keys: &[Key1], time: f64, default: f64) -> f64 {
    if keys.is_empty() {
        return default;
    }
    if time <= keys[0].t {
        return keys[0].v;
    }
    let last = keys.len() - 1;
    if time >= keys[last].t {
        return keys[last].v;
    }
    let mut i = 0;
    while keys[i + 1].t <= time {
        i += 1;
    }
    let from = &keys[i];
    let to = &keys[i + 1];
    let span = to.t - from.t;
    let p = if span > 0.0 {
        clip_ease_at(from.ease, (time - from.t) / span)
    } else {
        1.0
    };
    from.v + (to.v - from.v) * p
}

#[inline]
fn sample_k2(keys: &[Key2], time: f64, default: Vec2) -> Vec2 {
    if keys.is_empty() {
        return default;
    }
    if time <= keys[0].t {
        return keys[0].v;
    }
    let last = keys.len() - 1;
    if time >= keys[last].t {
        return keys[last].v;
    }
    let mut i = 0;
    while keys[i + 1].t <= time {
        i += 1;
    }
    let from = &keys[i];
    let to = &keys[i + 1];
    let span = to.t - from.t;
    let p = if span > 0.0 {
        clip_ease_at(from.ease, (time - from.t) / span)
    } else {
        1.0
    };
    [
        from.v[0] + (to.v[0] - from.v[0]) * p,
        from.v[1] + (to.v[1] - from.v[1]) * p,
    ]
}

#[inline]
fn sample_k3(keys: &[Key3], time: f64, default: Vec3) -> Vec3 {
    if keys.is_empty() {
        return default;
    }
    if time <= keys[0].t {
        return keys[0].v;
    }
    let last = keys.len() - 1;
    if time >= keys[last].t {
        return keys[last].v;
    }
    let mut i = 0;
    while keys[i + 1].t <= time {
        i += 1;
    }
    let from = &keys[i];
    let to = &keys[i + 1];
    let span = to.t - from.t;
    let p = if span > 0.0 {
        clip_ease_at(from.ease, (time - from.t) / span)
    } else {
        1.0
    };
    [
        from.v[0] + (to.v[0] - from.v[0]) * p,
        from.v[1] + (to.v[1] - from.v[1]) * p,
        from.v[2] + (to.v[2] - from.v[2]) * p,
    ]
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerPose {
    pub position: Vec2,
    pub rotation: Vec3,
    pub squash: Vec2,
    pub zoom: f64,
    pub lids: f64,
    pub opacity: f64,
    pub eye_size: f64,
}

impl PlayerPose {
    pub const fn rest() -> Self {
        Self {
            position: [0.0, 0.0],
            rotation: [0.0, 0.0, 0.0],
            squash: [1.0, 1.0],
            zoom: REST_ZOOM,
            lids: 0.0,
            opacity: 1.0,
            eye_size: 1.0,
        }
    }
}

fn pose_at(clip: &ClipDef, time: f64, zoom: f64) -> PlayerPose {
    PlayerPose {
        position: sample_k2(clip.position, time, [0.0, 0.0]),
        rotation: sample_k3(clip.rotation, time, [0.0, 0.0, 0.0]),
        squash: sample_k2(clip.squash, time, [1.0, 1.0]),
        zoom: clamp(sample_k1(clip.scale, time, zoom), MIN_ZOOM, MAX_ZOOM),
        lids: clamp(sample_k1(clip.lids, time, 0.0), 0.0, 1.0),
        opacity: clamp(sample_k1(clip.opacity, time, 1.0), 0.0, 1.0),
        eye_size: clamp(
            sample_k1(clip.eye_size, time, 1.0),
            MIN_EYE_SIZE,
            MAX_EYE_SIZE,
        ),
    }
}

fn face_at(clip: &ClipDef, time: f64) -> u8 {
    let mut face = 0u8;
    for ev in clip.events {
        if ev.t > time {
            break;
        }
        face = ev.face;
    }
    face
}

fn rest_face(clip: &ClipDef) -> u8 {
    if clip.events.is_empty() {
        return 0;
    }
    if clip.events[0].t > clip.rest_time {
        clip.events[0].face
    } else {
        face_at(clip, clip.rest_time)
    }
}

#[derive(Debug, Clone, Copy)]
struct Join {
    from: PlayerPose,
    to: PlayerPose,
    time: f64,
    target_clip: u8,
    phase: f64,
}

#[derive(Debug, Clone, Copy)]
struct Spring {
    at: f64,
    speed: f64,
}

impl Spring {
    #[inline]
    fn pull(&mut self, target: f64, stiffness: f64, seconds: f64) {
        let steps = (seconds / SPRING_STEP).ceil().max(1.0) as u32;
        let step = seconds / (steps as f64);
        let k2 = stiffness * stiffness;
        let d2 = 2.0 * stiffness;
        for _ in 0..steps {
            self.speed += (-d2 * self.speed - k2 * (self.at - target)) * step;
            self.at += self.speed * step;
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct ShownPattern {
    pattern: SpinnerPattern,
    time: f64,
    shot: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestureKind {
    Nod,
    Bounce,
    Spin,
}

#[derive(Debug, Clone, Copy)]
struct Gesture {
    kind: GestureKind,
    time: f64,
    turns: u8,
}

impl Gesture {
    fn duration(&self) -> f64 {
        match self.kind {
            GestureKind::Spin => 0.9 + 0.4 * ((self.turns as f64) - 1.0),
            GestureKind::Nod => 0.5,
            GestureKind::Bounce => 0.62,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FreePose {
    pub rotation: Option<Vec3>,
    pub orientation: Option<Quat>,
    pub position: Option<Vec2>,
    pub zoom: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
struct Release {
    from_orientation: Quat,
    from_position: Vec2,
    from_zoom: f64,
    time: f64,
}

pub struct SpinnerFrame {
    pub amount: f64,
    pub round: f64,
    pub core: SpinnerCore,
    pub marks: [SpinnerMark; MAX_SPINNER_MARKS],
    pub mark_count: usize,
}

/// How the silhouette itself moves in a state that would otherwise turn into a spinner, so each
/// shape keeps its own outline while it works.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlineMotion {
    /// Thinking: lumps chase each other round the outline.
    Think,
    /// Searching: the body turns to look one way, then the other.
    Search,
    /// Waiting: the shape's own features swell and relax.
    Wait,
}

impl OutlineMotion {
    /// The motion that takes the place of a spinner pattern, if any.
    fn of(pattern: Option<SpinnerPattern>) -> Option<Self> {
        match pattern? {
            SpinnerPattern::Dots => Some(Self::Think),
            SpinnerPattern::Radar => Some(Self::Search),
            SpinnerPattern::Orbit => Some(Self::Wait),
            _ => None,
        }
    }
}

/// The outline motion shown in a frame: `amount` eases from 0 to 1 when it starts and back when it
/// ends; `time` runs in seconds.
#[derive(Debug, Clone, Copy)]
pub struct OutlineFrame {
    pub motion: OutlineMotion,
    pub amount: f64,
    pub time: f64,
}

pub struct EngineFrame {
    pub position: Vec2,
    pub rotation: Vec3,
    pub orientation: Option<Quat>,
    pub squash: Vec2,
    pub zoom: f64,
    pub lids: f64,
    pub opacity: f64,
    pub eye_size: f64,
    pub squash_anchor: f64,
    pub eyes: [FaceEye; 2],
    pub eye_scales: [f64; 2],
    pub spinner: Option<SpinnerFrame>,
    pub outline: Option<OutlineFrame>,
}

#[inline(always)]
pub fn seed_of_name(name: &str) -> u32 {
    let mut hash: u32 = 2166136261;
    for b in name.bytes() {
        hash = (hash ^ (b as u32)).wrapping_mul(16777619);
    }
    hash
}

#[inline(always)]
fn next_random(seed: &mut u32) -> f64 {
    *seed = seed.wrapping_add(1831565813);
    let mut v = (*seed ^ (*seed >> 15)).wrapping_mul(*seed | 1);
    v ^= v.wrapping_add((v ^ (v >> 7)).wrapping_mul(v | 61));
    ((v ^ (v >> 14)) as f64) / 4294967296.0
}

pub struct AvatarEngine {
    // Player fields
    clip: Option<u8>,
    clip_time: f64,
    playing: bool,
    loop_count: u32,
    pose: PlayerPose,
    squash_anchor: f64,
    join: Option<Join>,
    clip_face: u8,
    face_override: Option<u8>,
    held_face: Option<u8>,
    face: u8,
    face_from: [FaceEye; 2],
    inspect_from: f64,
    face_time: f64,
    lids_blocked: bool,

    // Director fields
    rng: u32,
    state: Option<u8>,
    bags: [[u8; MAX_BAG_LEN]; BAG_COUNT],
    bag_len: [u8; BAG_COUNT],
    last_clip: Option<u8>,
    index: usize,
    state_time: f64,
    loops_seen: u32,
    started: bool,
    compact: bool,
    handover: bool,
    outline_states: bool,
    outline: Option<OutlineMotion>,
    outline_shown: Option<OutlineMotion>,
    outline_amount: Spring,
    outline_time: f64,

    // Morphing fields
    morph_name: Option<&'static str>,
    morph_pattern: Option<SpinnerPattern>,
    morph_current: Option<ShownPattern>,
    morph_leaving: Option<ShownPattern>,
    morph_amount: Spring,
    morph_swap: Spring,
    morph_spin: Spring,
    morph_spin_target: f64,
    morph_spin_way: f64,
    morph_showing: bool,
    morph_rng: u32,
    morph_rest: Vec3,

    // Gestures, gaze, free pose, release
    gestures: [Gesture; MAX_GESTURES],
    gesture_count: usize,
    gaze_target: Option<Vec2>,
    gaze_at: Vec2,
    gaze_hold: f64,
    gaze_over_clip: f64,
    gaze_weight: f64,
    free_pose: Option<FreePose>,
    release: Option<Release>,
}

impl AvatarEngine {
    pub fn new(seed: u32, compact: bool) -> Self {
        Self {
            clip: None,
            clip_time: 0.0,
            playing: false,
            loop_count: 0,
            pose: PlayerPose::rest(),
            squash_anchor: 0.0,
            join: None,
            clip_face: 0,
            face_override: None,
            held_face: None,
            face: 0,
            face_from: FACES[0].eyes,
            inspect_from: 0.0,
            face_time: FACE_SECONDS,
            lids_blocked: false,
            rng: seed,
            state: None,
            bags: [[0; MAX_BAG_LEN]; BAG_COUNT],
            bag_len: [0; BAG_COUNT],
            last_clip: None,
            index: 0,
            state_time: 0.0,
            loops_seen: 0,
            started: false,
            compact,
            handover: true,
            outline_states: false,
            outline: None,
            outline_shown: None,
            outline_amount: Spring { at: 0.0, speed: 0.0 },
            outline_time: 0.0,
            morph_name: None,
            morph_pattern: None,
            morph_current: None,
            morph_leaving: None,
            morph_amount: Spring { at: 0.0, speed: 0.0 },
            morph_swap: Spring { at: 1.0, speed: 0.0 },
            morph_spin: Spring { at: 0.0, speed: 0.0 },
            morph_spin_target: 0.0,
            morph_spin_way: 1.0,
            morph_showing: false,
            morph_rng: 2654435769,
            morph_rest: [0.0, 0.0, 0.0],
            gestures: [Gesture {
                kind: GestureKind::Nod,
                time: 0.0,
                turns: 1,
            }; MAX_GESTURES],
            gesture_count: 0,
            gaze_target: None,
            gaze_at: [0.0, 0.0],
            gaze_hold: 0.0,
            gaze_over_clip: 0.0,
            gaze_weight: 0.0,
            free_pose: None,
            release: None,
        }
    }

    pub fn set_handover(&mut self, handover: bool) {
        self.handover = handover;
    }

    pub fn set_compact(&mut self, compact: bool) {
        self.compact = compact;
    }

    /// Whether thinking, searching and waiting move the outline instead of turning into a spinner.
    /// Applies from the next state set.
    pub fn set_outline_states(&mut self, on: bool) {
        self.outline_states = on;
    }

    pub fn set_face(&mut self, face: Option<&str>) {
        self.face_override = face.filter(|s| !s.is_empty()).map(resolve_face_index);
    }

    pub fn set_pose(&mut self, pose: Option<FreePose>) {
        self.free_pose = pose;
        self.release = None;
    }

    pub fn release_pose(&mut self) {
        if self.free_pose.is_none() {
            return;
        }
        let frame = self.frame();
        self.release = Some(Release {
            from_orientation: frame_orientation(frame.rotation, frame.orientation),
            from_position: frame.position,
            from_zoom: frame.zoom,
            time: 0.0,
        });
        self.free_pose = None;
    }

    pub fn poke(&mut self, name: &str) {
        let kind = match name {
            "nod" => GestureKind::Nod,
            "bounce" => GestureKind::Bounce,
            "spin" => GestureKind::Spin,
            _ => return,
        };
        if self.gesture_count < MAX_GESTURES {
            self.gestures[self.gesture_count] = Gesture {
                kind,
                time: 0.0,
                turns: 1,
            };
            self.gesture_count += 1;
        }
    }

    pub fn set_gaze(&mut self, target: Option<Vec2>) {
        match target {
            None => self.gaze_target = None,
            Some([x, y]) => {
                let c = [clamp(x, -1.0, 1.0), clamp(y, -1.0, 1.0)];
                if self.gaze_hold == 0.0 {
                    self.gaze_at = c;
                }
                self.gaze_target = Some(c);
            }
        }
    }

    pub fn set_state(&mut self, asked: &str) {
        let Some(idx) = resolve_state_index(asked) else {
            return;
        };
        self.set_state_index(idx);
    }

    pub fn set_state_index(&mut self, idx: u8) {
        let st = &STATES[idx as usize];
        self.state = Some(idx);
        let motion = if self.outline_states {
            OutlineMotion::of(st.spinner)
        } else {
            None
        };
        if motion.is_some() {
            self.set_morph(None, None);
            self.outline_shown = motion;
        } else {
            self.set_morph(st.morph, st.spinner);
        }
        self.outline = motion;
        self.held_face = if st.face >= 0 {
            Some(st.face as u8)
        } else {
            None
        };
        self.index = 0;
        self.state_time = 0.0;
        self.pick();
    }

    fn set_morph(&mut self, name: Option<&'static str>, pattern: Option<SpinnerPattern>) {
        self.morph_name = name;
        self.morph_pattern = pattern;
        let Some(pat) = pattern else {
            if let Some(cur) = self.morph_current.as_mut() {
                cur.shot = 0.0;
            }
            return;
        };
        if let Some(cur) = self.morph_current.as_mut() {
            if cur.pattern == pat {
                cur.shot = 0.0;
                return;
            }
        }
        if let Some(cur) = self.morph_current {
            if self.morph_amount.at > 0.02 {
                self.morph_leaving = Some(cur);
                self.morph_swap = Spring { at: 0.0, speed: 0.0 };
            } else {
                self.morph_leaving = None;
                self.morph_swap = Spring { at: 1.0, speed: 0.0 };
            }
        } else {
            self.morph_leaving = None;
            self.morph_swap = Spring { at: 1.0, speed: 0.0 };
        }
        self.morph_current = Some(ShownPattern {
            pattern: pat,
            time: 0.0,
            shot: 0.0,
        });
    }

    fn draw_from_bag(&mut self, bag_idx: usize) -> u8 {
        if self.bag_len[bag_idx] == 0 {
            let src = BAG_LISTS[bag_idx];
            let n = src.len();
            self.bags[bag_idx][..n].copy_from_slice(src);
            self.bag_len[bag_idx] = n as u8;
            for i in (1..n).rev() {
                let other = (next_random(&mut self.rng) * ((i + 1) as f64)) as usize;
                self.bags[bag_idx].swap(i, other);
            }
            if let Some(last) = self.last_clip {
                if let Some(pos) = self.bags[bag_idx][..n].iter().position(|&c| c != last) {
                    if pos > 0 {
                        self.bags[bag_idx].swap(0, pos);
                    }
                }
            }
        }
        let n = self.bag_len[bag_idx] as usize;
        let picked = self.bags[bag_idx][0];
        for i in 1..n {
            self.bags[bag_idx][i - 1] = self.bags[bag_idx][i];
        }
        self.bag_len[bag_idx] -= 1;
        picked
    }

    fn pick(&mut self) {
        let Some(sidx) = self.state else { return };
        let st = &STATES[sidx as usize];
        let bag_idx = if self.compact && st.compact_bag_group >= 0 {
            st.compact_bag_group as usize
        } else {
            st.bag_group as usize
        };
        let list = BAG_LISTS[bag_idx];
        let ordered = st.next_state >= 0 && st.hold_seconds < 0.0;
        let clip_idx = if ordered {
            list[self.index.min(list.len() - 1)]
        } else {
            self.draw_from_bag(bag_idx)
        };
        self.last_clip = Some(clip_idx);
        let phase = if self.started || ordered {
            0.0
        } else {
            next_random(&mut self.rng)
        };
        self.started = true;
        self.loops_seen = self.loop_count;
        if self.clip == Some(clip_idx) && self.playing {
            return;
        }
        self.play_clip(clip_idx, phase);
        self.loops_seen = self.loop_count;
    }

    fn start_join(&mut self, target_clip: u8, phase: f64) {
        let clip = &CLIPS[target_clip as usize];
        let rest = pose_at(clip, clip.rest_time, REST_ZOOM);
        let nearest = |a: f64, from: f64| a + 360.0 * ((from - a) / 360.0).round();
        let mut to = rest;
        to.rotation = [
            nearest(rest.rotation[0], self.pose.rotation[0]),
            nearest(rest.rotation[1], self.pose.rotation[1]),
            nearest(rest.rotation[2], self.pose.rotation[2]),
        ];
        self.join = Some(Join {
            from: self.pose,
            to,
            time: 0.0,
            target_clip,
            phase,
        });
        self.clip = Some(target_clip);
        self.clip_face = rest_face(clip);
        self.playing = true;
    }

    fn start_clip(&mut self, clip_idx: u8, phase: f64) {
        let clip = &CLIPS[clip_idx as usize];
        self.clip = Some(clip_idx);
        self.join = None;
        self.clip_time = clamp(phase, 0.0, 1.0) * clip.duration;
        self.squash_anchor = clip.squash_anchor;
        self.clip_face = face_at(clip, self.clip_time);
        self.pose = pose_at(clip, self.clip_time, self.pose.zoom);
        self.playing = true;
    }

    fn play_clip(&mut self, clip_idx: u8, phase: f64) {
        let joins = self.clip.is_some() && (self.join.is_some() || self.clip != Some(clip_idx));
        if joins {
            self.start_join(clip_idx, phase);
        } else {
            self.start_clip(clip_idx, phase);
        }
    }

    fn fire_faces(&mut self, clip: &ClipDef, after: f64, up_to: f64) {
        for ev in clip.events {
            if ev.t > up_to {
                break;
            }
            if ev.t > after {
                self.clip_face = ev.face;
            }
        }
    }

    fn advance_clip(&mut self, seconds: f64) {
        let Some(cidx) = self.clip else { return };
        if let Some(mut j) = self.join {
            j.time += seconds;
            if j.time >= JOIN_SECONDS {
                self.start_clip(j.target_clip, j.phase);
                return;
            }
            let p = clip_ease_at(JOIN_EASE, j.time / JOIN_SECONDS);
            let lerp = |a: f64, b: f64| a + (b - a) * p;
            self.pose = PlayerPose {
                position: [
                    lerp(j.from.position[0], j.to.position[0]),
                    lerp(j.from.position[1], j.to.position[1]),
                ],
                rotation: [
                    lerp(j.from.rotation[0], j.to.rotation[0]),
                    lerp(j.from.rotation[1], j.to.rotation[1]),
                    lerp(j.from.rotation[2], j.to.rotation[2]),
                ],
                squash: [
                    lerp(j.from.squash[0], j.to.squash[0]),
                    lerp(j.from.squash[1], j.to.squash[1]),
                ],
                zoom: lerp(j.from.zoom, j.to.zoom),
                lids: lerp(j.from.lids, j.to.lids),
                opacity: lerp(j.from.opacity, j.to.opacity),
                eye_size: lerp(j.from.eye_size, j.to.eye_size),
            };
            self.join = Some(j);
            return;
        }
        let clip = &CLIPS[cidx as usize];
        let reached = self.clip_time + seconds;
        if reached < clip.duration {
            self.fire_faces(clip, self.clip_time, reached);
            self.clip_time = reached;
            self.pose = pose_at(clip, reached, self.pose.zoom);
            return;
        }
        self.fire_faces(clip, self.clip_time, clip.duration);
        self.loop_count += 1;
        self.pose = pose_at(clip, clip.duration, self.pose.zoom);
        let rest = pose_at(clip, clip.rest_time, REST_ZOOM);
        if !near_pose(&self.pose, &rest) {
            self.start_join(cidx, 0.0);
            return;
        }
        let wrapped = reached - clip.duration;
        self.clip_time = if wrapped >= clip.duration {
            0.0
        } else {
            wrapped
        };
        self.fire_faces(clip, -1e-9, self.clip_time);
        self.pose = pose_at(clip, self.clip_time, self.pose.zoom);
    }

    fn current_eyes(&self) -> [FaceEye; 2] {
        let target = FACES[self.face as usize].eyes;
        if self.face_time >= FACE_SECONDS {
            return target;
        }
        let p = clip_ease_at(FACE_EASE, (self.face_time / FACE_SECONDS).min(1.0));
        morph_eye_shapes(&self.face_from, &target, p)
    }

    fn inspect_weight(&self) -> f64 {
        let target = if self.face == FACE_INSPECTING {
            1.0
        } else {
            0.0
        };
        if self.face_time >= FACE_SECONDS {
            return target;
        }
        let p = clip_ease_at(FACE_EASE, (self.face_time / FACE_SECONDS).min(1.0));
        self.inspect_from + (target - self.inspect_from) * p
    }

    pub fn advance(&mut self, seconds: f64) {
        let step = clamp(seconds, 0.0, MAX_STEP_SECONDS);

        // Director
        if let Some(sidx) = self.state {
            let st = &STATES[sidx as usize];
            self.state_time += step;
            let mut switched = false;
            if st.next_state >= 0 && st.hold_seconds >= 0.0 && self.state_time >= st.hold_seconds {
                let next = if self.handover {
                    st.next_state as u8
                } else {
                    sidx
                };
                self.set_state_index(next);
                switched = true;
            }
            if !switched && self.loop_count != self.loops_seen {
                self.loops_seen = self.loop_count;
                let ordered = st.next_state >= 0 && st.hold_seconds < 0.0;
                if ordered {
                    self.index += 1;
                    let bag_idx = if self.compact && st.compact_bag_group >= 0 {
                        st.compact_bag_group as usize
                    } else {
                        st.bag_group as usize
                    };
                    if self.index >= BAG_LISTS[bag_idx].len() {
                        let next = if self.handover {
                            st.next_state as u8
                        } else {
                            sidx
                        };
                        self.set_state_index(next);
                        switched = true;
                    }
                }
                if !switched {
                    self.pick();
                }
            }
        }

        // Morphing
        let mut showing = false;
        if let Some(cur) = self.morph_current.as_mut() {
            if self.morph_pattern == Some(cur.pattern) {
                cur.shot += step;
                showing = true;
                if let Some(ss) = spinner_shot_seconds(cur.pattern) {
                    if cur.shot >= ss {
                        showing = false;
                        if cur.shot >= ss + SPINNER_PAUSE_SECONDS {
                            cur.shot = 0.0;
                            showing = true;
                        }
                    }
                }
            }
            cur.time += step;
        }
        if let Some(lv) = self.morph_leaving.as_mut() {
            lv.time += step;
        }
        if showing != self.morph_showing {
            self.morph_showing = showing;
            if showing {
                self.morph_spin_way = if next_random(&mut self.morph_rng) < 0.5 {
                    1.0
                } else {
                    -1.0
                };
                let t = self.pose.rotation;
                self.morph_rest = [
                    (t[0] / 360.0).round() * 360.0,
                    (t[1] / 360.0).round() * 360.0,
                    (t[2] / 360.0).round() * 360.0,
                ];
            }
            self.morph_spin_target += PI * self.morph_spin_way;
        }
        self.morph_amount
            .pull(if showing { 1.0 } else { 0.0 }, 14.0, step);
        self.morph_swap.pull(1.0, 11.0, step);
        self.morph_spin.pull(self.morph_spin_target, 14.0, step);
        if self.morph_leaving.is_some() && self.morph_swap.at > 0.996 {
            self.morph_leaving = None;
        }
        if !showing
            && self.morph_pattern.is_none()
            && self.morph_amount.at < 0.001
            && self.morph_current.is_some()
        {
            self.morph_current = None;
            self.morph_leaving = None;
            self.morph_amount = Spring { at: 0.0, speed: 0.0 };
        }

        // Outline motion
        self.outline_time += step;
        self.outline_amount
            .pull(if self.outline.is_some() { 1.0 } else { 0.0 }, 9.0, step);
        if self.outline.is_none() && self.outline_amount.at < 0.001 {
            self.outline_shown = None;
            self.outline_amount = Spring { at: 0.0, speed: 0.0 };
        }

        // Player
        let clip_rate = 1.0 - clamp(self.morph_amount.at, 0.0, 1.0);
        if self.playing {
            self.advance_clip(step * clip_rate);
        }
        self.face_time = (self.face_time + step).min(FACE_SECONDS);
        let changing = self.face_time < FACE_SECONDS;
        if !FACES[self.face as usize].blinks || changing {
            self.lids_blocked = true;
        } else if self.pose.lids <= OPEN_LIDS {
            self.lids_blocked = false;
        }
        let wanted = self
            .face_override
            .or(self.held_face)
            .unwrap_or(self.clip_face);
        let shown_lids = if self.lids_blocked {
            0.0
        } else {
            self.pose.lids
        };
        if wanted != self.face && shown_lids <= OPEN_LIDS {
            self.face_from = self.current_eyes();
            self.inspect_from = self.inspect_weight();
            self.face = wanted;
            self.face_time = 0.0;
            self.lids_blocked = true;
        }

        // Release
        if let Some(rel) = self.release.as_mut() {
            rel.time += step;
            if rel.time >= JOIN_SECONDS {
                self.release = None;
            }
        }

        // Gestures (in-place compact, zero alloc)
        let mut w = 0;
        for i in 0..self.gesture_count {
            let mut g = self.gestures[i];
            g.time += step;
            if g.time < g.duration() {
                self.gestures[w] = g;
                w += 1;
            }
        }
        self.gesture_count = w;

        // Gaze
        let share = 1.0 - (1.0 - GAZE_CATCH_UP).powf(step * 60.0);
        let wanted_g = if self.gaze_target.is_some() { 1.0 } else { 0.0 };
        self.gaze_hold += (wanted_g - self.gaze_hold) * share;
        if (wanted_g - self.gaze_hold).abs() < 0.001 {
            self.gaze_hold = wanted_g;
        }
        self.gaze_weight += (self.gaze_over_clip - self.gaze_weight) * share;
        if (self.gaze_over_clip - self.gaze_weight).abs() < 0.001 {
            self.gaze_weight = self.gaze_over_clip;
        }
        if let Some(tgt) = self.gaze_target {
            self.gaze_at[0] += (tgt[0] - self.gaze_at[0]) * share;
            self.gaze_at[1] += (tgt[1] - self.gaze_at[1]) * share;
        }
    }

    pub fn frame(&self) -> EngineFrame {
        let mut position = self.pose.position;
        let mut rotation = self.pose.rotation;
        let mut orientation: Option<Quat> = None;
        let mut squash = self.pose.squash;
        let mut zoom = self.pose.zoom;
        let lids = if self.lids_blocked {
            0.0
        } else {
            self.pose.lids
        };
        let opacity = self.pose.opacity;
        let eye_size = self.pose.eye_size;
        let eyes = self.current_eyes();
        let iw = self.inspect_weight();
        let clip_inspect = self.clip.map(|i| &CLIPS[i as usize]);
        let lean = match clip_inspect {
            Some(c) if c.has_inspect && !c.inspect_follow => c.inspect_bias,
            _ => inspect_lean_of_turn(rotation[1]),
        };
        let mut eye_scales = inspect_eye_scales(iw, lean);

        // Spinner
        let amount = clamp(self.morph_amount.at, 0.0, 1.0);
        let spinner = if let Some(cur) = self.morph_current {
            if amount > 0.0005 {
                let swap = clamp(self.morph_swap.at, 0.0, 1.0);
                let arr_w = amount * if self.morph_leaving.is_some() { swap } else { 1.0 };
                let arr = draw_spinner(cur.pattern, arr_w, cur.time, cur.shot);
                let mut core = arr.core;
                let mut marks = arr.marks;
                let mut mark_count = arr.mark_count;
                if let Some(lv) = self.morph_leaving {
                    let lvd = draw_spinner(lv.pattern, amount * (1.0 - swap), lv.time, lv.shot);
                    core = SpinnerCore {
                        radius: lvd.core.radius + (arr.core.radius - lvd.core.radius) * swap,
                        x: lvd.core.x + arr.core.x,
                        y: lvd.core.y + arr.core.y,
                        turn: lvd.core.turn + arr.core.turn,
                        opacity: lvd.core.opacity + (arr.core.opacity - lvd.core.opacity) * swap,
                        drop: if swap > 0.5 {
                            arr.core.drop
                        } else {
                            lvd.core.drop
                        },
                    };
                    let mut combined = [SpinnerMark::None; MAX_SPINNER_MARKS];
                    let mut cnt = 0;
                    for i in 0..lvd.mark_count {
                        if cnt < MAX_SPINNER_MARKS {
                            combined[cnt] = lvd.marks[i];
                            cnt += 1;
                        }
                    }
                    for i in 0..mark_count {
                        if cnt < MAX_SPINNER_MARKS {
                            combined[cnt] = marks[i];
                            cnt += 1;
                        }
                    }
                    marks = combined;
                    mark_count = cnt;
                }
                let share = clamp(amount / ROUND_BY, 0.0, 1.0);
                let round = if share < 0.5 {
                    4.0 * share * share * share
                } else {
                    1.0 - (-2.0 * share + 2.0).powi(3) * 0.5
                };
                Some(SpinnerFrame {
                    amount,
                    round,
                    core,
                    marks,
                    mark_count,
                })
            } else {
                None
            }
        } else {
            None
        };

        if let Some(ref sp) = spinner {
            let left = 1.0 - sp.amount;
            let rest = self.morph_rest;
            rotation[0] = rest[0] + (rotation[0] - rest[0]) * left;
            rotation[1] = rest[1] + (rotation[1] - rest[1]) * left;
            rotation[2] = rest[2] + (rotation[2] - rest[2]) * left;
            position[0] *= left;
            position[1] *= left;
            squash[0] = 1.0 + (squash[0] - 1.0) * left;
            squash[1] = 1.0 + (squash[1] - 1.0) * left;
        }

        if let Some(fp) = self.free_pose {
            if let Some(r) = fp.rotation {
                rotation = r;
            }
            if let Some(p) = fp.position {
                position = p;
            }
            if let Some(z) = fp.zoom {
                zoom = z;
            }
            if let Some(o) = fp.orientation {
                orientation = Some(o);
                rotation = [0.0, 0.0, 0.0];
            }
        }

        if let Some(rel) = self.release {
            if self.free_pose.is_none() {
                let p = clip_ease_at(JOIN_EASE, (rel.time / JOIN_SECONDS).min(1.0));
                orientation = Some(slerp_quat(
                    rel.from_orientation,
                    frame_orientation(rotation, orientation),
                    p,
                ));
                rotation = [0.0, 0.0, 0.0];
                position = [
                    rel.from_position[0] + (position[0] - rel.from_position[0]) * p,
                    rel.from_position[1] + (position[1] - rel.from_position[1]) * p,
                ];
                zoom = rel.from_zoom + (zoom - rel.from_zoom) * p;
            }
        }

        if self.gaze_hold > 0.0 {
            let tx = -14.0 * self.gaze_at[1];
            let ty = 18.0 * self.gaze_at[0];
            let mx = 0.03 * self.gaze_at[0];
            let my = 0.024 * self.gaze_at[1];
            if self.playing {
                if self.gaze_weight > 0.0 {
                    let w = self.gaze_weight * self.gaze_hold;
                    rotation[0] += tx * w;
                    rotation[1] += ty * w;
                    position[0] += mx * w;
                    position[1] += my * w;
                }
            } else {
                rotation[0] += (tx - rotation[0]) * self.gaze_hold;
                rotation[1] += (ty - rotation[1]) * self.gaze_hold;
                rotation[2] *= 1.0 - self.gaze_hold;
                position[0] += (mx - position[0]) * self.gaze_hold;
                position[1] += (my - position[1]) * self.gaze_hold;
            }
        }

        for i in 0..self.gesture_count {
            let g = self.gestures[i];
            let p = (g.time / g.duration()).min(1.0);
            match g.kind {
                GestureKind::Spin => {
                    rotation[1] += 180.0 * (g.turns as f64) * (1.0 - (PI * p).cos());
                }
                GestureKind::Nod => {
                    let s = (PI * p).sin();
                    rotation[0] += 16.0 * s * s;
                }
                GestureKind::Bounce => {
                    let crouch = swell(p, 0.0, 0.18) + swell(p, 0.82, 1.0);
                    let flight = swell(p, 0.18, 0.82);
                    let air = clamp((p - 0.14) / 0.72, 0.0, 1.0);
                    position[1] += 0.3 * (PI * air).sin();
                    squash[0] *= 1.0 + 0.08 * crouch - 0.04 * flight;
                    squash[1] *= 1.0 - 0.1 * crouch + 0.06 * flight;
                }
            }
        }

        if iw > 0.0
            && clip_inspect
                .map(|c| !c.has_inspect || c.inspect_follow)
                .unwrap_or(true)
        {
            eye_scales = inspect_eye_scales(iw, inspect_lean_of_turn(rotation[1]));
        }

        let spin = self.morph_spin.at % (2.0 * PI);
        if spin.abs() > 1e-6 {
            rotation[1] += (spin * 180.0) / PI;
        }

        EngineFrame {
            position,
            rotation,
            orientation,
            squash,
            zoom,
            lids,
            opacity,
            eye_size,
            squash_anchor: self.squash_anchor,
            eyes,
            eye_scales,
            spinner,
            outline: self.outline_shown.map(|motion| OutlineFrame {
                motion,
                amount: clamp(self.outline_amount.at, 0.0, 1.0),
                time: self.outline_time,
            }),
        }
    }

    pub fn status(&self) -> (&'static str, &'static str, &'static str, Option<&'static str>) {
        let state = self.state.map(|i| STATES[i as usize].name).unwrap_or("idle");
        let clip = self.clip.map(|i| CLIPS[i as usize].name).unwrap_or("");
        let face = FACES[self.face as usize].name;
        (state, clip, face, self.morph_name)
    }
}

#[inline(always)]
fn swell(p: f64, from: f64, to: f64) -> f64 {
    if p > from && p < to {
        let s = (PI * (p - from) / (to - from)).sin();
        s * s
    } else {
        0.0
    }
}

#[inline(always)]
fn angle_apart(l: f64, r: f64) -> f64 {
    let t = (((l - r) % 360.0) + 360.0) % 360.0;
    t.min(360.0 - t)
}

fn near_pose(a: &PlayerPose, b: &PlayerPose) -> bool {
    angle_apart(a.rotation[0], b.rotation[0]) < 4.0
        && angle_apart(a.rotation[1], b.rotation[1]) < 4.0
        && angle_apart(a.rotation[2], b.rotation[2]) < 4.0
        && (a.position[0] - b.position[0]).abs() < 0.015
        && (a.position[1] - b.position[1]).abs() < 0.015
        && (a.squash[0] - b.squash[0]).abs() < 0.02
        && (a.squash[1] - b.squash[1]).abs() < 0.02
        && (a.zoom - b.zoom).abs() < 0.02
        && (a.lids - b.lids).abs() < 0.05
        && (a.opacity - b.opacity).abs() < 0.02
        && (a.eye_size - b.eye_size).abs() < 0.02
}
