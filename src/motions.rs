//! The states an avatar acts out with its whole body, flat or solid, and how each character does its
//! work and celebrates. A motion is a pure function of the time since it began; [`FlatPlayer`] keeps
//! track of which one is on, and lets one pose flow into the next.

use std::f32::consts::{PI, TAU};

use crate::data::ColorDef;
use crate::liquid::{
    Cone, Cones, Eye, EyeKind, Look, Mark, MarkAt, P, Pen, Silhouette, UNIT, bar, between, lerp, smin,
    tint,
};
use crate::profile::Profile;
use crate::render::RenderSink;
use crate::shapes::{SHAPE_SAMPLES, SHAPES};
use crate::solid::{Seat, Turned};

/// A state acted out with the whole body. The other lifecycle states keep the engine's own motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// The engine's own: breathing, blinking, following the pointer.
    Idle,
    Listening,
    Thinking,
    Working,
    Writing,
    Progress,
    Waiting,
    Blocked,
    Queued,
    Sending,
    Receiving,
    Finished,
    Failed,
    Stopping,
    Sleeping,
    Waking,
}

impl Motion {
    pub const ALL: [Motion; 16] = [
        Motion::Idle,
        Motion::Listening,
        Motion::Thinking,
        Motion::Working,
        Motion::Writing,
        Motion::Progress,
        Motion::Waiting,
        Motion::Blocked,
        Motion::Queued,
        Motion::Sending,
        Motion::Receiving,
        Motion::Finished,
        Motion::Failed,
        Motion::Stopping,
        Motion::Sleeping,
        Motion::Waking,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Motion::Idle => "idle",
            Motion::Listening => "listening",
            Motion::Thinking => "thinking",
            Motion::Working => "working",
            Motion::Writing => "streaming",
            Motion::Progress => "progress",
            Motion::Waiting => "waiting",
            Motion::Blocked => "blocked",
            Motion::Queued => "queued",
            Motion::Sending => "sending",
            Motion::Receiving => "receiving",
            Motion::Finished => "finished",
            Motion::Failed => "failed",
            Motion::Stopping => "stopping",
            Motion::Sleeping => "sleeping",
            Motion::Waking => "waking",
        }
    }

    /// The motion that acts out a lifecycle state.
    pub fn of(state: &str) -> Option<Motion> {
        let name = match state {
            "writing" => "streaming",
            "loading" => "progress",
            "dots" => "thinking",
            "orbit" => "waiting",
            other => other,
        };
        Motion::ALL.into_iter().find(|m| m.name() == name)
    }

    /// The moment that says the most, for a still picture.
    pub fn still_at(self) -> f32 {
        match self {
            Motion::Idle => 0.0,
            Motion::Listening | Motion::Thinking => 0.5,
            Motion::Working => 0.2,
            Motion::Writing => 0.12,
            Motion::Progress => 0.0,
            Motion::Blocked => 1.5,
            Motion::Waiting | Motion::Receiving => 1.4,
            Motion::Queued | Motion::Failed => 1.6,
            Motion::Sending => 1.0,
            Motion::Finished => 0.8,
            Motion::Stopping => 0.55,
            Motion::Sleeping => 0.4,
            Motion::Waking => 1.7,
        }
    }

    /// How long it lasts when it happens once and the avatar then goes back to idle.
    fn lasts(self, shape: &str) -> Option<f32> {
        match self {
            Motion::Sending => Some(2.4),
            Motion::Receiving => Some(2.35),
            Motion::Waking => Some(3.1),
            Motion::Finished => Some(match shape {
                "chicken" => 2.65,
                "dog" => 1.75,
                "lemon" => 2.25,
                "frog" => 2.55,
                _ => 1.2,
            }),
            _ => None,
        }
    }
}

/// How long one pose takes to flow into the next.
const FLOW: f32 = 0.24;
const GESTURE: f32 = 0.7;

/// Which motion a flat avatar is in, and the one it is coming from.
#[derive(Debug, Clone, Copy)]
pub struct FlatPlayer {
    asked: Motion,
    now: Motion,
    time: f32,
    before: Motion,
    before_time: f32,
    since: f32,
    /// How full the progress shows, chasing `goal`.
    shown: f32,
    goal: f32,
    /// Time since the progress jumped.
    jolt: f32,
    /// Held on one pose: progress shows at once instead of filling up.
    still: bool,
    /// In the pointer's hand.
    held: bool,
    gesture: Option<(FlatGesture, f32)>,
    face: Option<EyeKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FlatGesture {
    Nod,
    Bounce,
    Spin,
}

impl Default for FlatPlayer {
    fn default() -> Self {
        FlatPlayer {
            asked: Motion::Idle,
            now: Motion::Idle,
            time: 0.0,
            before: Motion::Idle,
            before_time: 0.0,
            since: FLOW,
            shown: 0.0,
            goal: 0.0,
            jolt: 9.0,
            still: false,
            held: false,
            gesture: None,
            face: None,
        }
    }
}

impl FlatPlayer {
    /// Starts `motion`, from its beginning even when it is already on.
    pub fn play(&mut self, motion: Motion) {
        self.asked = motion;
        self.still = false;
        if motion == Motion::Progress {
            self.shown = self.goal;
        }
        self.go(motion);
    }

    fn go(&mut self, motion: Motion) {
        if motion == Motion::Idle && self.now == Motion::Idle {
            return;
        }
        self.before = self.now;
        self.before_time = self.time;
        self.now = motion;
        self.time = 0.0;
        self.since = 0.0;
    }

    /// Holds `motion` at its most telling moment.
    pub fn hold(&mut self, motion: Motion) {
        self.asked = motion;
        self.now = motion;
        self.time = motion.still_at();
        self.since = FLOW;
        self.still = true;
        self.shown = self.goal;
    }

    /// How much of the job is done, 0 to 1.
    pub fn set_progress(&mut self, value: f64) {
        let goal = value.clamp(0.0, 1.0) as f32;
        if goal - self.goal > 0.08 {
            self.jolt = 0.0;
        }
        let was_done = self.goal >= 1.0;
        self.goal = goal;
        if self.still {
            self.shown = goal;
        } else if self.asked == Motion::Progress && was_done && goal < 1.0 && !self.held {
            // there is more to do after all
            self.shown = goal;
            self.go(Motion::Progress);
        }
    }

    /// Wears `face` over the eyes of every motion, or lets each choose its own.
    pub fn set_face(&mut self, face: Option<&str>) {
        self.face = face.map(|face| match face {
            "happy" => EyeKind::Happy,
            "surprised" => EyeKind::Wide,
            "sad" | "sleepy" => EyeKind::Sad,
            "squinted" | "confused" => EyeKind::Line,
            _ => EyeKind::Pill,
        });
    }

    pub fn poke(&mut self, gesture: &str) {
        let kind = match gesture {
            "nod" => FlatGesture::Nod,
            "bounce" => FlatGesture::Bounce,
            "spin" => FlatGesture::Spin,
            _ => return,
        };
        self.gesture = Some((kind, 0.0));
    }

    /// Moves on by `seconds` for the silhouette at index `shape`.
    pub fn advance(&mut self, seconds: f64, shape: usize) {
        let dt = seconds as f32;
        self.time += dt;
        self.before_time += dt;
        self.since += dt;
        self.jolt += dt;
        self.gesture = self
            .gesture
            .map(|(g, t)| (g, t + dt))
            .filter(|(_, t)| *t < GESTURE);
        self.shown += (self.goal - self.shown) * (1.0 - (-dt * 7.0).exp());
        if self.now == Motion::Progress && self.goal >= 1.0 && self.shown > 0.995 {
            self.go(Motion::Finished);
        }
        if self
            .now
            .lasts(SHAPES[shape].id)
            .is_some_and(|end| self.time >= end)
        {
            self.go(Motion::Idle);
        }
    }

    /// Leaves the body to the engine while it is held by the pointer, then picks up again.
    pub fn set_held(&mut self, held: bool) {
        self.held = held;
        let over = match self.asked {
            Motion::Sending | Motion::Receiving | Motion::Finished | Motion::Waking => true,
            Motion::Progress => self.goal >= 1.0,
            _ => false,
        };
        self.go(if held || over { Motion::Idle } else { self.asked });
    }

    /// The state that was asked for.
    pub fn state(&self) -> Motion {
        self.asked
    }

    /// Nothing but the engine's own idle is on screen.
    pub fn is_idle(&self) -> bool {
        self.now == Motion::Idle && self.since >= FLOW
    }

    /// Draws the avatar: `idle` draws the engine's own pose with the pen, when that is on either side.
    pub(crate) fn draw<S: RenderSink>(&self, pen: &mut Pen<S>, mut idle: impl FnMut(&mut Pen<S>)) {
        if let Some((gesture, t)) = self.gesture.filter(|_| self.now != Motion::Idle) {
            let k = t / GESTURE;
            let (y, turn, sy) = match gesture {
                FlatGesture::Nod => (0.0, 0.0, 1.0 - 0.16 * (k * TAU).sin().max(0.0)),
                FlatGesture::Bounce => (-0.45 * (k * PI).sin(), 0.0, 1.0),
                FlatGesture::Spin => (0.0, ease_in_out(k) * TAU, 1.0),
            };
            let (s, c) = turn.sin_cos();
            let floor = pen.shape.floor * (1.0 - sy);
            pen.sink
                .transform([c, s, -s * sy, c * sy, 0.0, (y + floor) * UNIT]);
        }
        let flowing = self.since < FLOW;
        if flowing {
            pen.leave();
            self.pose(pen, self.before, self.before_time, &mut idle);
            pen.arrive(ease_in_out(self.since / FLOW));
        }
        self.pose(pen, self.now, self.time, &mut idle);
    }

    fn pose<S: RenderSink>(
        &self,
        pen: &mut Pen<S>,
        motion: Motion,
        t: f32,
        idle: &mut impl FnMut(&mut Pen<S>),
    ) {
        let face = self.face;
        match motion {
            Motion::Idle => idle(pen),
            Motion::Listening => listening(pen, t, face),
            Motion::Thinking => thinking(pen, t, face),
            Motion::Working => working(pen, t, face),
            Motion::Writing => writing(pen, t, face),
            Motion::Progress => progress(pen, t, self.shown, self.jolt, face),
            Motion::Waiting => waiting(pen, t, face),
            Motion::Blocked => blocked(pen, t, face),
            Motion::Queued => queued(pen, t, face),
            Motion::Sending => sending(pen, t, face),
            Motion::Receiving => receiving(pen, t, face),
            Motion::Finished => finished(pen, t, face),
            Motion::Failed => failed(pen, t, face),
            Motion::Stopping => stopping(pen, t, face),
            Motion::Sleeping => sleeping(pen, t, face),
            Motion::Waking => waking(pen, t, face),
        }
    }
}

// ---------------------------------------------------------------- time

fn fade(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}
fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
fn ease_in(t: f32) -> f32 {
    t * t * t
}
fn ease_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
    }
}
/// Goes past its end and comes back.
fn ease_back(t: f32) -> f32 {
    const C: f32 = 2.2;
    1.0 + (C + 1.0) * (t - 1.0).powi(3) + C * (t - 1.0).powi(2)
}
/// A damped spring: overshoots, then rests.
fn ease_spring(t: f32) -> f32 {
    1.0 - (t * 9.0).cos() * (-t * 6.0).exp()
}
/// 1 at a knock, dying away.
fn kick(since: f32, die: f32) -> f32 {
    if since < 0.0 {
        0.0
    } else {
        (-since * die).exp()
    }
}
/// A jelly wobble after a knock: 1 at the knock, swinging and dying away.
fn jelly(since: f32, hz: f32, die: f32) -> f32 {
    kick(since, die) * (since * hz * TAU).cos()
}

// ---------------------------------------------------------------- poses

/// How a body stands. Angles in degrees, lengths in body radii.
#[derive(Debug, Clone, Copy)]
struct Pose {
    /// Squash across and down, and size.
    sx: f32,
    sy: f32,
    s: f32,
    /// Turn about the feet, and place.
    rot: f32,
    tx: f32,
    ty: f32,
    /// Bends the top sideways while the feet stay put.
    lean: f32,
    /// Heavier at the bottom; the bottom edge spreads outward.
    pear: f32,
    foot: f32,
    /// How much narrower its right half is, turned away from the viewer.
    away: f32,
    /// Turn about its own centre; lifts its middle off the floor.
    spin: f32,
    arch: f32,
    /// The eyes: shift, size, how far apart, how shut, and their look.
    ex: f32,
    ey: f32,
    eyes: f32,
    gap: f32,
    lids: f32,
    look: EyeKind,
    look_right: Option<EyeKind>,
}

const REST: Pose = Pose {
    sx: 1.0,
    sy: 1.0,
    s: 1.0,
    rot: 0.0,
    tx: 0.0,
    ty: 0.0,
    lean: 0.0,
    pear: 0.0,
    foot: 0.0,
    away: 0.0,
    spin: 0.0,
    arch: 0.0,
    ex: 0.0,
    ey: 0.0,
    eyes: 1.0,
    gap: 1.0,
    lids: 0.0,
    look: EyeKind::Pill,
    look_right: None,
};

impl Pose {
    fn between(a: &Pose, b: &Pose, f: f32) -> Pose {
        let late = f >= 0.35;
        Pose {
            sx: lerp(a.sx, b.sx, f),
            sy: lerp(a.sy, b.sy, f),
            s: lerp(a.s, b.s, f),
            rot: lerp(a.rot, b.rot, f),
            tx: lerp(a.tx, b.tx, f),
            ty: lerp(a.ty, b.ty, f),
            lean: lerp(a.lean, b.lean, f),
            pear: lerp(a.pear, b.pear, f),
            foot: lerp(a.foot, b.foot, f),
            away: lerp(a.away, b.away, f),
            spin: lerp(a.spin, b.spin, f),
            arch: lerp(a.arch, b.arch, f),
            ex: lerp(a.ex, b.ex, f),
            ey: lerp(a.ey, b.ey, f),
            eyes: lerp(a.eyes, b.eyes, f),
            gap: lerp(a.gap, b.gap, f),
            lids: lerp(a.lids, b.lids, f),
            look: if late { b.look } else { a.look },
            look_right: if late { b.look_right } else { a.look_right },
        }
    }
}

/// Keyframes: each changes only what it names, eased from the one before.
struct Keys {
    at: f32,
    from: f32,
    last: Pose,
    found: Option<Pose>,
}

impl Keys {
    fn new(at: f32, first: Pose) -> Self {
        Keys {
            at,
            from: 0.0,
            last: first,
            found: None,
        }
    }

    /// By `time`, `change` is done, eased by `ease`.
    fn to(mut self, time: f32, ease: fn(f32) -> f32, change: impl FnOnce(&mut Pose)) -> Self {
        if self.found.is_none() {
            let mut next = self.last;
            change(&mut next);
            if self.at < time {
                let f = if self.at <= self.from {
                    0.0
                } else {
                    ease((self.at - self.from) / (time - self.from))
                };
                self.found = Some(Pose::between(&self.last, &next, f));
            } else {
                self.last = next;
                self.from = time;
            }
        }
        self
    }

    /// Stays as it is until `time`.
    fn hold(self, time: f32) -> Self {
        self.to(time, ease_out, |_| {})
    }

    fn pose(self) -> Pose {
        self.found.unwrap_or(self.last)
    }
}

/// A silhouette in a pose, as a field.
#[derive(Clone, Copy)]
struct Body {
    shape: &'static Silhouette,
    /// A solid character with its head turned the way the pose looks.
    turned: Option<Turned>,
    q: Pose,
    sx: f32,
    sy: f32,
    turn: (f32, f32),
    spin: (f32, f32),
    height: f32,
    slope: f32,
}

impl Body {
    fn new(shape: &'static Silhouette, mut q: Pose) -> Self {
        q.s *= shape.fit;
        let height = shape.floor + shape.top;
        let sx = q.sx * q.s;
        // tall poses stop short of the edge of the drawing
        let sy = (q.sy * q.s).min((2.16 + shape.floor + q.ty.min(0.0)) / height);
        Body {
            shape,
            turned: turned_as(shape, &q),
            q,
            sx,
            sy,
            turn: q.rot.to_radians().sin_cos(),
            spin: q.spin.to_radians().sin_cos(),
            height,
            slope: sx.min(sy) * 0.5 + (sx * sy).sqrt() * 0.5,
        }
    }

    /// How much wider than at rest it is at height `h`, 0 at the floor and 1 at the top.
    fn width_at(&self, h: f32) -> f32 {
        let k = h.clamp(-0.2, 1.1);
        1.0 + self.q.pear * (0.5 - k) + self.q.foot * (1.0 - k).clamp(0.0, 1.0).powi(3)
    }

    fn hump(&self, x: f32) -> f32 {
        if self.q.arch == 0.0 {
            return 0.0;
        }
        self.q.arch * (1.0 - (x / (0.8 * self.sx)).powi(2)).max(-0.4)
    }

    fn bend(&self, h: f32) -> f32 {
        self.q.lean * self.height * self.sy * h.max(0.0).powi(2)
    }

    /// Where a point of the silhouette at rest is now.
    fn at(&self, x0: f32, y0: f32) -> P {
        let (ss, sc) = self.spin;
        let (x, y) = (x0 * sc - y0 * ss, x0 * ss + y0 * sc);
        let floor = self.shape.floor;
        let h = (floor - y) / self.height;
        let bx = x * self.sx * self.width_at(h) + self.bend(h);
        let by = (y - floor) * self.sy - self.hump(bx);
        let (s, c) = self.turn;
        [
            bx * c - by * s + self.q.tx,
            bx * s + by * c + floor + self.q.ty,
        ]
    }

    #[inline]
    fn distance(&self, x: f32, y: f32) -> f32 {
        let floor = self.shape.floor;
        let (a, b) = (x - self.q.tx, y - floor - self.q.ty);
        let (s, c) = self.turn;
        let bx = a * c + b * s;
        let by = -a * s + b * c + self.hump(bx);
        let h = -by / (self.sy * self.height);
        let u = (bx - self.bend(h)) / (self.sx * self.width_at(h));
        let v = by / self.sy + floor;
        let (ss, sc) = self.spin;
        let (u, v) = (u * sc + v * ss, -u * ss + v * sc);
        let u = if u > 0.0 { u / (1.0 - self.q.away) } else { u };
        let d = match &self.turned {
            Some(solid) => solid.distance(u, v),
            None => self.shape.distance(u, v),
        };
        d * self.slope
    }

    /// The top of the body above canvas `x`.
    fn roof(&self, x: f32) -> f32 {
        let mut y = -2.2;
        while y < 1.2 && self.distance(x, y) > 0.0 {
            y += 0.04;
        }
        y
    }

    /// The eyes and mark riding on it. `face` overrides the look of open, untroubled eyes.
    fn look(&self, face: Option<EyeKind>) -> Look {
        let q = &self.q;
        if let Some(solid) = &self.turned {
            let tilt = (q.rot + q.spin).to_radians();
            let k = (self.sx * self.sy).sqrt().powf(0.55);
            let mark = [(q.sx * q.s).powf(0.8), (q.sy * q.s).powf(0.8)];
            let within = |[x, y]: P| -self.distance(x, y);
            return solid_look(solid, self.shape, q, [k, k], mark, tilt, face, |x, y| self.at(x, y), within);
        }
        let spec = self.shape.face;
        let own = spec.scale != 1.0;
        let left = face.unwrap_or(q.look);
        let right = face.unwrap_or(q.look_right.unwrap_or(q.look));
        let size = if own {
            q.eyes.min(1.5) * spec.scale
        } else {
            q.eyes
        };
        let drop = if own { q.ey * 0.6 } else { q.ey };
        let k = (self.sx * self.sy).sqrt().powf(0.55);
        let ey = EYE_Y + spec.dy + drop;
        let room = 0.0875 * k * size.max(1.0) * if left == EyeKind::Pill { 1.0 } else { 1.7 }
            + if own { 0.045 } else { 0.09 };
        // narrow silhouettes pull the eyes together so the outline never cuts them
        let mut gap = (EYE_X + spec.dx) * q.gap;
        let crowded = |g: f32| {
            [-1.0, 1.0].into_iter().any(|s| {
                let [x, y] = self.at(s * g, ey);
                self.distance(x, y) > -room
            })
        };
        while gap > 0.17 && crowded(gap) {
            gap -= 0.02;
        }
        let tilt = (q.rot + q.spin).to_radians();
        let eye = |side: f32, kind: EyeKind| {
            let wide = if kind == EyeKind::Pill { 1.0 } else { 2.7 };
            let fits = (gap * (q.sx * q.s).sqrt() - 0.03) / (0.0875 * k * wide);
            Eye {
                at: self.at(side * gap + q.ex, ey),
                stretch: [k, k],
                scale: size.min(fits),
                tilt,
                kind,
                lids: q.lids,
                iris: spec.iris,
            }
        };
        let eyes = [eye(-1.0, left), eye(1.0, right)];
        let sink = if own {
            0.0
        } else {
            0.16 * (eyes[0].scale - 1.0).max(0.0)
        };
        let mark = MarkAt {
            at: self.at(0.0, EYE_Y + spec.dy + q.ey + sink),
            turn: tilt,
            stretch: [(q.sx * q.s).powf(0.6), (q.sy * q.s).powf(0.6)],
            mouth_open: false,
            aside: 0.0,
            jaws: 0.0,
            looks: [0.0, 0.0],
        };
        Look {
            eyes,
            mark: Some(mark),
        }
    }
}

fn turned_as(shape: &Silhouette, q: &Pose) -> Option<Turned> {
    shape.solid.map(|preset| Turned::looking(preset, q.ex, q.ey))
}

/// The eyes and details of a solid face. `at` takes a point of the body at rest to where it is now,
/// `within` tells how deep inside the outline a point is; `k` sizes the eyes and `mark` the details.
#[allow(clippy::too_many_arguments)]
fn solid_look(
    solid: &Turned,
    shape: &Silhouette,
    q: &Pose,
    k: P,
    mark: P,
    tilt: f32,
    face: Option<EyeKind>,
    at: impl Fn(f32, f32) -> P,
    within: impl Fn(P) -> f32,
) -> Look {
    let kinds = [q.look, q.look_right.unwrap_or(q.look)].map(|own| face.unwrap_or(own));
    // eyes drawn as wide lines need more room between them
    let wide = kinds.iter().any(|k| !matches!(k, EyeKind::Pill | EyeKind::Dot));
    let more = if wide { 0.3 } else { 0.7 * (q.eyes - 1.0).clamp(0.0, 0.4) };
    let mut gap = q.gap * (1.0 + more);
    let mut seats = solid.eyes(gap);
    let [w, h] = solid.eye_scale();
    let size = h.min(1.15) * if wide { 0.88 } else { 1.0 };
    let depth = |seats: &[Seat; 2]| {
        let [a, b] = seats.map(|seat| within(at(seat.at[0], seat.at[1])));
        a.min(b)
    };
    // narrow bodies pull the eyes together so the outline never cuts them
    let bulging = shape.face.iris.is_some();
    let room = 0.0875 * k[0] * size * q.eyes.clamp(1.0, 1.6) * if wide { 2.2 } else { 1.1 } + 0.03;
    while !bulging && gap > 0.8 && depth(&seats) < room {
        gap -= 0.06;
        seats = solid.eyes(gap);
    }
    let half = (seats[1].at[0] - seats[0].at[0]).abs() * 0.5;
    let shallow = (depth(&seats) - 0.03).max(0.02) / (0.0875 * k[0] * size);
    let eyes = [0, 1].map(|i| {
        let kind = kinds[i];
        let span = match kind {
            EyeKind::Pill | EyeKind::Dot => 1.0,
            EyeKind::Happy | EyeKind::Sad => 3.1,
            _ => 2.7,
        };
        let fits = if bulging {
            // it must not outgrow the bulge it sits on
            1.12
        } else {
            let apart = (half * q.sx * q.s - 0.03) / (0.0875 * k[0] * size * span);
            apart.min((shallow / span * 1.15).max(0.5))
        };
        let [x, y] = seats[i].at;
        Eye {
            at: at(x, y),
            stretch: [k[0] * seats[i].stretch[0] * w / h, k[1] * seats[i].stretch[1]],
            scale: size * q.eyes.min(1.6).min(fits.max(0.4)),
            tilt,
            kind,
            lids: q.lids,
            iris: shape.face.iris,
        }
    });
    let [x, y] = between(solid.eyes(1.0).map(|seat| seat.at));
    Look {
        eyes,
        mark: Some(MarkAt {
            at: at(x, y),
            turn: tilt,
            stretch: mark,
            mouth_open: false,
            aside: 0.0,
            jaws: 0.0,
            looks: [q.ex, q.ey],
        }),
    }
}

/// Where the eyes sit on a plain face.
const EYE_X: f32 = 0.385;
const EYE_Y: f32 = -0.07;

/// Draws a body on its own.
fn plain<S: RenderSink>(pen: &mut Pen<S>, body: Body, face: Option<EyeKind>) {
    pen.body(1.0, |x, y| body.distance(x, y));
    pen.face(body.look(face));
}

/// Draws a body with `parts` flowing out of it one by one.
fn growing<S: RenderSink, const N: usize>(
    pen: &mut Pen<S>,
    body: Body,
    parts: &Cones<N>,
    k: f32,
    look: Look,
) {
    pen.body(1.0, |x, y| parts.flow_into(body.distance(x, y), x, y, k));
    pen.face(look);
}

/// Draws a body on legs: the legs are one piece, joined to it with a fillet of width `k`.
fn on_legs<S: RenderSink, const N: usize>(
    pen: &mut Pen<S>,
    body: Body,
    legs: &Cones<N>,
    k: f32,
    face: Option<EyeKind>,
) {
    pen.body(1.0, |x, y| {
        smin(body.distance(x, y), legs.distance(x, y), k)
    });
    pen.face(body.look(face));
}

// ---------------------------------------------------------------- listening

const KEYSTROKES: [f32; 10] = [0.0, 0.2, 0.36, 0.62, 0.8, 1.06, 1.24, 1.5, 1.7, 1.94];
const TYPING: f32 = 2.5;

/// The body draws in and squeezes two bars out of each side, a voice meter with a face in the
/// middle. Each stroke runs in from the outer bars to the body; in a pause they sink to dots.
fn listening<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t.rem_euclid(4.8);
    // how hard the latest stroke still rings `lag` later, and how long ago it was
    let ring = |lag: f32| {
        let v = u - lag;
        let at = KEYSTROKES
            .iter()
            .rev()
            .find(|k| v >= **k)
            .copied()
            .unwrap_or(-9.0);
        (
            if v < TYPING + 0.2 {
                kick(v - at, 7.0)
            } else {
                0.0
            },
            v - at,
        )
    };
    let pause = if t < 0.12 {
        0.0
    } else if u < 0.12 {
        1.0 - ease_out(u / 0.12)
    } else if u < TYPING {
        0.0
    } else {
        ease_back(fade(u, TYPING, TYPING + 0.25))
    };
    let shake = if pause > 0.5 {
        0.0
    } else {
        jelly(ring(0.14).1, 4.0, 9.0)
    };
    let body = Body::new(
        pen.shape,
        Pose {
            // a wide one draws in further, clear of its bars
            s: 0.78 * (1.13 / (pen.shape.reach * pen.shape.fit)).min(1.0),
            sx: 1.0 + 0.07 * shake,
            sy: 1.0 - 0.09 * shake,
            rot: 11.0 * pause,
            eyes: 1.25 + 0.35 * pause,
            ey: -0.04 * pause,
            lids: if u > 3.5 && u < 3.62 { 1.0 } else { 0.0 },
            ..REST
        },
    );
    let y0 = pen.shape.floor - 0.72;
    let mut bars = Cones::<4>::new();
    for side in [-1.0, 1.0] {
        for (i, (x, w, lag, tall)) in [(1.72, 0.14, 0.0, 0.42), (1.2, 0.17, 0.07, 0.78)]
            .into_iter()
            .enumerate()
        {
            let sway = 1.0 + 0.25 * (u * 9.0 + i as f32 * 2.0 + side).sin();
            let long = 0.12 + tall * (0.3 + 0.7 * ring(lag).0) * sway;
            let half = lerp(long, 0.01, pause.clamp(0.0, 1.0));
            let bob = if pause > 0.5 {
                0.09 * ((u - TYPING) * 5.0 - i as f32 * 0.9).sin()
            } else {
                0.0
            };
            bars.push(Cone::new(
                [side * x, y0 - half + bob, w],
                [side * x, y0 + half + bob, w],
            ));
        }
    }
    on_legs(pen, body, &bars, 0.16, face);
}

// ---------------------------------------------------------------- sleeping and waking

/// A fat Z centred at (`x`, `y`): `open` 0 is a round drop, 1 the letter of height `h`.
fn letter_z(x: f32, y: f32, h: f32, open: f32, tilt: f32, thick: f32, out: &mut Cones<9>) {
    let (s, c) = tilt.sin_cos();
    let (w, v) = (h * 0.42 * open, h * 0.5 * open);
    let r = lerp(0.21, h * 0.155, open) * thick;
    let p = |a: f32, b: f32| [x + a * c - b * s, y + a * s + b * c, r];
    let (a, b, d, e) = (p(-w, -v), p(w, -v), p(-w, v), p(w, v));
    out.push(Cone::new(a, b));
    out.push(Cone::new(b, d));
    out.push(Cone::new(d, e));
}

const BREATH: f32 = 3.2;

/// Melts into a loaf and breathes; each breath out, a drop necks off its head, opens into a Z and
/// drifts away. A bubble swells at the corner of its mouth.
fn sleeping<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t.rem_euclid(BREATH);
    let n = (t / BREATH).floor();
    let full = if u < 1.5 {
        ease_in_out(u / 1.5)
    } else if u < 1.7 {
        1.0
    } else {
        1.0 - ease_in_out(fade(u, 1.7, 2.9))
    };
    let body = Body::new(
        pen.shape,
        Pose {
            sx: lerp(1.34, 1.18, full),
            sy: lerp(0.64, 0.86, full),
            pear: 0.14,
            foot: 0.08,
            lean: 0.1,
            look: EyeKind::Sad,
            eyes: 1.35,
            ey: 0.14 + 0.05 * (1.0 - full),
            gap: 1.02,
            ..REST
        },
    );
    let mut letters = Cones::<9>::new();
    for back in 0..3 {
        let age = t - (n - back as f32) * BREATH - 1.7;
        const LIFE: f32 = 4.6;
        // the first breath out happens after falling asleep
        if age <= 0.0 || age >= LIFE || n < back as f32 {
            continue;
        }
        let rise = ease_out(fade(age, 0.0, 1.1));
        let climb = fade(age, 0.8, LIFE);
        let open = ease_in_out(fade(age, 0.65, 1.15));
        let y0 = body.roof(0.42) + 0.2;
        let x = 0.42 + 0.2 * rise + climb + 0.06 * (age * 2.4).sin();
        let y = (y0 - 0.66 * rise - 1.12 * climb).max(-1.8);
        let end = 1.0 - ease_in_out(fade(age, LIFE - 0.9, LIFE));
        if end > 0.3 {
            let thick = (age * 4.0).min(1.0);
            let h = lerp(0.54, 0.72, climb) * end;
            letter_z(x, y, h, open, 0.16 * (age * 2.0).sin(), thick, &mut letters);
        }
    }
    on_legs(pen, body, &letters, 0.3, face);
    let swell = if u < 1.6 {
        1.0 - ease_in_out(fade(u, 0.0, 1.6))
    } else {
        ease_in_out(fade(u, 1.7, 3.1))
    };
    let r = 0.1 + 0.36 * if t < 1.6 { 0.0 } else { swell };
    let [cx, cy] = pen.shape.face.mouth_corner;
    let [x, y] = body.at(cx, cy);
    let bubble = Cone::ball(x - r * 0.85, y + 0.06 - r * 0.62, r);
    pen.layer(0.62, 1.0, |x, y| bubble.distance(x, y));
}

/// One eye opens; it heaves itself up, gives up and sags back; then it shoots into a long stretch,
/// drops, wobbles off two drops that fall back in, and is itself again.
fn waking<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    use EyeKind::{Happy, Pill, Sad, Wide};
    let mut q = Keys::new(
        t,
        Pose {
            sx: 1.24,
            sy: 0.72,
            pear: 0.22,
            foot: 0.14,
            lean: 0.12,
            look: Sad,
            eyes: 1.35,
            ey: 0.22,
            ..REST
        },
    )
    .to(0.07, ease_out, |q| {
        (q.sx, q.sy, q.lean, q.eyes, q.ey) = (1.5, 0.46, 0.0, 1.25, 0.1);
        (q.look, q.look_right) = (Sad, Some(Wide));
    })
    .hold(0.5)
    .to(0.72, ease_out, |q| {
        (q.sx, q.sy, q.pear, q.lids, q.eyes, q.ey) = (1.0, 0.98, 0.35, 0.6, 1.2, 0.0);
        (q.look, q.look_right) = (Pill, None);
    })
    .hold(0.9)
    .to(1.2, ease_in_out, |q| {
        (q.sx, q.sy, q.pear, q.lids, q.eyes, q.ey) = (1.36, 0.58, 0.25, 0.0, 1.35, 0.22);
        q.look = Sad;
    })
    .hold(1.45)
    .to(1.57, ease_back, |q| {
        (q.sx, q.sy, q.pear, q.foot) = (0.7, 1.5, 0.1, 0.3);
        (q.look, q.eyes, q.gap, q.ey) = (Happy, 1.05, 1.2, -0.05);
    })
    .hold(2.1)
    .to(2.2, ease_out, |q| {
        (q.sx, q.sy, q.foot) = (1.35, 0.7, 0.0);
        (q.look, q.eyes, q.gap, q.ey) = (Pill, 1.3, 1.0, 0.0);
    })
    .to(2.38, ease_out, |q| (q.sx, q.sy, q.pear) = (0.95, 1.08, 0.0))
    .to(2.5, ease_out, |q| (q.sx, q.sy) = (1.0, 1.0))
    .hold(2.95)
    .to(3.1, ease_out, |q| q.eyes = 1.0)
    .pose();
    if t > 2.3 {
        q.lean += 0.3 * jelly(t - 2.2, 3.2, 3.4);
    }
    if (t > 2.72 && t < 2.8) || (t > 2.9 && t < 2.98) {
        q.lids = 1.0;
    }
    let stretch = if t > 1.5 && t < 2.18 {
        ease_back(fade(t, 1.5, 1.62)) * (1.0 - fade(t, 2.08, 2.18))
    } else {
        0.0
    };
    if stretch > 0.5 {
        q.tx += 0.025 * (t * 70.0).sin();
    }
    let body = Body::new(pen.shape, q);
    let mut parts = Cones::<14>::new();
    for s in [-1.0, 1.0] {
        if stretch > 0.02 {
            let [x, y] = body.at(s * 0.45, -0.1);
            let l = 0.62 * stretch;
            let elbow = [x + s * l, y + l * 0.15];
            parts.limb(
                [x, y],
                elbow,
                [x + s * l * 1.3, y - l * 0.75],
                [0.22, 0.18, 0.19],
                6,
            );
        }
        if t > 2.3 && t < 2.85 {
            let k = fade(t, 2.3, 2.85);
            let up = (k * PI).sin();
            parts.push(Cone::ball(
                s * (0.75 + 0.75 * up),
                -0.1 - 1.3 * up * (1.0 - k * 0.4),
                0.17,
            ));
        }
    }
    on_legs(pen, body, &parts, 0.24, face);
}

// ---------------------------------------------------------------- thinking and writing

/// A silhouette whose outline moves in and out along each ray from its centre.
#[derive(Clone, Copy)]
struct Rayed<F: Fn(f32, f32) -> f32 + Copy> {
    shape: &'static Silhouette,
    turned: Option<Turned>,
    q: Pose,
    /// The radius at an angle, from the angle and the radius at rest.
    radius: F,
}

impl<F: Fn(f32, f32) -> f32 + Copy> Rayed<F> {
    fn scale(&self) -> P {
        let s = self.q.s * self.shape.fit;
        [self.q.sx * s, self.q.sy * s]
    }

    fn at(&self, x: f32, y: f32) -> P {
        let [sx, sy] = self.scale();
        let floor = self.shape.floor;
        [x * sx + self.q.tx, (y - floor) * sy + floor + self.q.ty]
    }

    #[inline]
    fn distance(&self, x: f32, y: f32) -> f32 {
        let [sx, sy] = self.scale();
        let floor = self.shape.floor;
        let (u, v) = ((x - self.q.tx) / sx, (y - floor - self.q.ty) / sy + floor);
        let a = v.atan2(u);
        let rest = self.shape.radius(a);
        let now = (self.radius)(a, rest);
        match &self.turned {
            Some(solid) => {
                // each ray is stretched as its outline moved
                let k = (now / rest).max(0.05);
                solid.distance(u / k, v / k) * k.min(1.0) * sx.min(sy)
            }
            None => (u.hypot(v) - now) * sx.min(sy),
        }
    }

    /// The eyes keep more of their own proportions than the body does.
    fn look(&self, face: Option<EyeKind>) -> Look {
        let q = &self.q;
        let spec = self.shape.face;
        let [sx, sy] = self.scale();
        let (kx, ky) = ((q.s / sx).powf(0.6), (q.s / sy).powf(0.6));
        if let Some(solid) = &self.turned {
            let k = [sx * kx, sy * ky];
            let within = |[x, y]: P| -self.distance(x, y);
            let at = |x: f32, y: f32| self.at(x * kx, y * ky);
            return solid_look(solid, self.shape, q, k, k, 0.0, face, at, within);
        }
        let kind = face.unwrap_or(q.look);
        let own = spec.scale != 1.0;
        let size = if own {
            q.eyes.min(1.5) * spec.scale
        } else {
            q.eyes
        };
        let dy = EYE_Y + if own { spec.dy + q.ey * 0.6 } else { q.ey };
        let wide = if kind == EyeKind::Pill { 1.0 } else { 1.6 };
        let mut gap = (EYE_X + spec.dx) * q.gap;
        let crowded = |g: f32| {
            [-1.0, 1.0].into_iter().any(|s| {
                let (x, y) = ((s * g + q.ex) * kx, dy * ky);
                let a = y.atan2(x);
                (self.radius)(a, self.shape.radius(a)) - x.hypot(y)
                    < 0.06 + 0.0875 * size * wide * kx
            })
        };
        let full = gap;
        while gap > full - 0.2 && crowded(gap) {
            gap -= 0.02;
        }
        let fits = (gap - 0.02) / (0.0875 * if kind == EyeKind::Pill { 1.0 } else { 2.7 });
        let eye = |s: f32| Eye {
            at: self.at((s * gap + q.ex) * kx, dy * ky),
            stretch: [sx * kx, sy * ky],
            scale: if gap < full { size.min(fits) } else { size },
            tilt: 0.0,
            kind,
            lids: q.lids,
            iris: spec.iris,
        };
        let sink = if own {
            0.0
        } else {
            0.16 * (size - 1.0).max(0.0)
        };
        let mark = MarkAt {
            at: self.at(q.ex * kx, (dy + sink) * ky),
            turn: 0.0,
            stretch: [sx * kx, sy * ky],
            mouth_open: false,
            aside: 0.0,
            jaws: 0.0,
            looks: [0.0, 0.0],
        };
        Look {
            eyes: [eye(-1.0), eye(1.0)],
            mark: Some(mark),
        }
    }
}

/// A smooth bump round angle `at`, `width` either side, 1 at its centre.
fn bump(a: f32, at: f32, width: f32) -> f32 {
    let d = (a - at).rem_euclid(TAU);
    let d = d.min(TAU - d) / width;
    if d >= 1.0 {
        0.0
    } else {
        (d * PI * 0.5).cos().powi(2)
    }
}

/// How fast a rayed outline's field may change where the outline is steep.
const RAYED: f32 = 2.4;

/// Two lumps chase each other round the outline, and the eyes follow them.
fn thinking<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let head = t / 2.6 * TAU - PI * 0.5;
    let q = Pose {
        eyes: 0.95,
        ex: 0.12 * head.cos(),
        ey: 0.09 * head.sin() - 0.02,
        ..REST
    };
    let body = Rayed {
        shape: pen.shape,
        turned: turned_as(pen.shape, &q),
        q,
        radius: move |a, r| {
            r * (1.0 + 0.28 * (bump(a, head, 0.7) + 0.6 * bump(a, head + PI, 0.55)))
        },
    };
    pen.body(RAYED, |x, y| body.distance(x, y));
    pen.face(body.look(face));
}

/// When each word of a phrase leaves the mouth, and how long the phrase takes.
const WORDS: [f32; 5] = [0.0, 0.3, 0.6, 1.15, 1.45];
const PHRASE: f32 = 2.15;

/// Speaks: the mouth opens at every word and a drop flies out of it to the right.
fn writing<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t.rem_euclid(PHRASE);
    let throat = if pen.shape.face.mark == Mark::None {
        bite_words(pen, u, face)
    } else {
        speak_aside(pen, u, face)
    };
    for word in WORDS {
        let k = ease_out(fade(u, word + 0.04, word + 0.4));
        if u >= word + 0.04 && k < 1.0 {
            pen.around((2.4 * (1.0 - k)).min(1.0), |sink, color| {
                let (x, y) = (throat[0] + k, throat[1] - 0.06 * k);
                disc(sink, x, y, 0.11 + 0.08 * k, color.body_rgb);
            });
        }
    }
}

/// `rest` between words; at each word `say` changes it to the open mouth, and `shut` to the closed.
fn wording(u: f32, rest: Pose, say: fn(&mut Pose), shut: fn(&mut Pose)) -> Pose {
    let look = if u > 1.8 { EyeKind::Line } else { EyeKind::Pill };
    let rest = Pose { look, ..rest };
    let Some(word) = WORDS.iter().find(|w| u >= **w && u < **w + 0.3) else {
        return rest;
    };
    Keys::new(u - word, rest)
        .to(0.07, ease_out, say)
        .hold(0.17)
        .to(0.24, ease_out, shut)
        .to(0.3, ease_out, |q| *q = rest)
        .pose()
}

/// How far a bite `deep` goes into a body at angle `a`, for a mouth at angle `at`.
fn bitten(a: f32, at: f32, deep: f32) -> f32 {
    1.0 - deep * bump(a, at, 0.6).powf(0.7)
}

/// How deep the open mouth of a body without a face mark goes.
const BITE: f32 = 0.6;

/// A body without a mouth opens on its right side. Returns where the words come from.
fn bite_words<S: RenderSink>(pen: &mut Pen<S>, u: f32, face: Option<EyeKind>) -> P {
    let shape = pen.shape;
    let [ex, ey, at] = *shape.speech.get_or_init(|| eyes_clear_of_mouth(shape));
    // the bite rides in `arch`, which a rayed body has no other use for
    let q = wording(
        u,
        Pose { ex, ey, ..REST },
        |q| (q.arch, q.sx, q.sy) = (BITE, 0.9, 1.12),
        |q| (q.arch, q.sx, q.sy) = (0.04, 1.08, 0.92),
    );
    let deep = q.arch;
    let turned = turned_as(shape, &q);
    let body = Rayed { shape, turned, q, radius: move |a, r| r * bitten(a, at, deep) };
    pen.body(RAYED, |x, y| body.distance(x, y));
    // the eyes keep their place and size while the mouth moves
    let whole = Rayed { shape, turned, q, radius: |_, r| r };
    pen.face(whole.look(face));
    let from = shape.radius(at) * 0.6;
    body.at(from * at.cos(), from * at.sin())
}

/// Where a body without a mouth looks while it speaks, aside and down, and the angle its mouth opens
/// at: looking up and away from a mouth straight to the right, or as near to that as keeps both eyes
/// whole on a narrow body.
fn eyes_clear_of_mouth(shape: &'static Silhouette) -> [f32; 3] {
    let far = if shape.solid.is_some() { [-0.08, -0.26] } else { [-0.15, -0.28] };
    // how deep inside the open body the shallowest edge of an eye is
    let depth = |[ex, ey, at]: [f32; 3]| {
        let q = Pose { ex, ey, ..REST };
        let turned = turned_as(shape, &q);
        let whole = Rayed { shape, turned, q, radius: |_, r| r };
        let open = Rayed { shape, turned, q, radius: move |a, r| r * bitten(a, at, BITE) };
        whole.look(None).eyes.iter().fold(f32::INFINITY, |least, eye| {
            let w = Eye::WIDTH * 0.5 * eye.scale * eye.stretch[0];
            let h = Eye::HEIGHT * 0.42 * eye.scale * eye.stretch[1];
            [[-w, -h], [w, -h], [-w, 0.0], [w, 0.0], [-w, h], [w, h]]
                .iter()
                .fold(least, |m, [x, y]| m.min(-open.distance(eye.at[0] + x, eye.at[1] + y)))
        })
    };
    let mut best = ([far[0], far[1], 0.0], f32::NEG_INFINITY);
    for at in [0.0, 0.2, 0.4, 0.6, 0.8, 1.0] {
        for k in [1.0, 0.8, 0.6, 0.4, 0.2, 0.0] {
            let way = [far[0] * k, far[1] * k, at];
            let depth = depth(way);
            if depth > 0.02 {
                return way;
            }
            if depth > best.1 {
                best = (way, depth);
            }
        }
    }
    best.0
}

/// A face with a mouth turns to its side and speaks through it. Returns where the words come from.
fn speak_aside<S: RenderSink>(pen: &mut Pen<S>, u: f32, face: Option<EyeKind>) -> P {
    let shape = pen.shape;
    // a solid head turns; a flat one shifts its eyes and draws its far side in
    let (ex, ey, away) = match (shape.face.mark, shape.solid.is_some()) {
        (Mark::Muzzle, false) => (0.14, -0.05, 0.3),
        (Mark::Muzzle, true) => (0.3, -0.05, 0.16),
        (Mark::Beak, false) => (0.08, -0.12, 0.12),
        (Mark::Beak, true) => (0.24, -0.1, 0.0),
        (_, false) => (0.1, -0.05, 0.06),
        (_, true) => (0.22, -0.05, 0.0),
    };
    let mut q = wording(
        u,
        Pose { ex, ey, away, tx: -0.14, ..REST },
        |q| (q.arch, q.sx, q.sy, q.rot, q.tx) = (1.0, 0.96, 1.06, 5.0, -0.06),
        |q| (q.arch, q.sx, q.sy, q.rot, q.tx) = (0.0, 1.05, 0.94, -2.0, -0.16),
    );
    // the jaws ride in `arch`, as the bite does above
    let jaws = std::mem::take(&mut q.arch);
    let body = Body::new(shape, q);
    let place = MarkAt {
        at: body.at(0.0, EYE_Y + shape.face.dy),
        turn: q.rot.to_radians(),
        stretch: [body.sx, body.sy],
        mouth_open: false,
        aside: 1.0,
        jaws,
        looks: [0.0, 0.0],
    };
    let Some(head) = Profile::new(shape.face.mark, &place) else {
        return place.at;
    };
    pen.body(1.3, |x, y| head.distance(body.distance(x, y), x, y));
    let mark = Some(place);
    pen.face(Look { mark, ..body.look(face) });
    head.throat
}

fn disc<S: RenderSink>(sink: &mut S, x: f32, y: f32, r: f32, rgb: [u8; 3]) {
    if r > 0.0 {
        sink.fill_rgb(rgb);
        sink.begin_path();
        sink.arc(x * UNIT, y * UNIT, r * UNIT, 0.0, TAU);
        sink.close_path();
        sink.fill();
    }
}

// ---------------------------------------------------------------- progress

/// Its own pale footprint fills with colour clockwise from the top; it pumps now and then, and
/// lurches when the work jumps ahead.
fn progress<S: RenderSink>(
    pen: &mut Pen<S>,
    t: f32,
    done: f32,
    since_jump: f32,
    face: Option<EyeKind>,
) {
    let v = t.rem_euclid(2.4);
    let pump = if v > 2.0 {
        (fade(v, 2.0, 2.4) * PI).sin()
    } else {
        0.0
    };
    let lurch = kick(since_jump, 6.0) * (since_jump * 20.0).sin();
    let puff = 0.06 * (pump + lurch);
    let shape = pen.shape;
    let q = Pose {
        sx: 1.0 + puff,
        sy: 1.0 - puff,
        lids: 0.2,
        ..REST
    };
    let body = Body::new(shape, q);
    let rgb = pen.color.body_rgb;
    let end = done.max(0.02) * TAU;
    pen.body_with(
        1.0,
        |x, y| body.distance(x, y),
        |sink| {
            sink.global_alpha(0.36);
            sink.fill_rgb(rgb);
            sink.fill();
            sink.clip();
            sink.global_alpha(1.0);
            sink.begin_path();
            if end >= TAU - 0.001 {
                sink.arc(0.0, 0.0, 3.0 * UNIT, 0.0, TAU);
            } else {
                sink.move_to(0.0, 0.0);
                sink.line_to(0.0, -3.0 * UNIT);
                sink.arc(0.0, 0.0, 3.0 * UNIT, -PI * 0.5, end - PI * 0.5);
            }
            sink.close_path();
            sink.fill();
        },
    );
    pen.face(body.look(face));
}

// ---------------------------------------------------------------- failed

/// Shorts out, melts like water, and the puddle stands up as an exclamation mark before it pulls
/// itself together.
fn failed<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t.rem_euclid(3.2);
    let shape = pen.shape;
    let (floor, height) = (shape.floor, shape.floor + shape.top);
    let melt = if u < 0.45 {
        0.0
    } else if u < 1.0 {
        ease_in_out(fade(u, 0.45, 1.0))
    } else if u < 2.05 {
        1.0
    } else if u < 2.4 {
        1.0 - ease_back(fade(u, 2.05, 2.4))
    } else {
        0.0
    };
    let shorting = u > 0.05 && u < 0.5;
    let jitter = match (shorting, (u / 0.04) as i32 % 2) {
        (false, _) => 0.0,
        (true, 0) => -0.07,
        (true, _) => 0.07,
    };
    // how far the "!" has risen out of the puddle
    let bang = if u < 1.05 {
        0.0
    } else if u < 1.3 {
        ease_back(fade(u, 1.05, 1.3))
    } else if u < 1.85 {
        1.0
    } else if u < 2.0 {
        1.0 - ease_in(fade(u, 1.85, 2.0))
    } else {
        0.0
    };
    let low = 1.0 - 0.8 * melt;
    let spread = move |h: f32| 1.0 + 0.85 * melt * (1.0 - h).max(0.0).powf(1.4) + 0.25 * melt;
    let ripple = move |h: f32, x: f32| melt * h * 0.05 * (x * 5.0 + u * 7.0).sin();
    let puddle = move |x: f32, y: f32| {
        let x = x - jitter;
        // undo the melt: the ripple first, as it hardly moves the point it depends on
        let guess = ((floor - y) / (low * height)).clamp(0.0, 1.0);
        let y = y - ripple(guess, x / spread(guess));
        let h = ((floor - y) / (low * height)).clamp(0.0, 1.0);
        shape.distance(x / spread(h), floor - (floor - y) / low) * low.min(1.0)
    };
    // the "!" stands on the puddle and wobbles
    let wobble = if u > 1.3 && u < 1.85 {
        ((u - 1.3) * 14.0).sin() * 0.16 * (-(u - 1.3) * 2.0).exp()
    } else {
        0.0
    };
    let foot = floor - 0.22;
    let (ws, wc) = wobble.sin_cos();
    let (tall, r) = (1.6 * bang, 0.22 * bang.min(1.0));
    let sign = move |x: f32, y: f32| {
        let (a, b) = (x, y - foot);
        let (px, py) = (a * wc + b * ws, -a * ws + b * wc);
        let dot = px.hypot(py + 0.25 * bang) - r;
        let long = (tall - 0.6 * bang).max(0.0);
        dot.min(bar(
            0.0,
            -tall + long * 0.5,
            0.44,
            long.max(0.01),
            0.22_f32.min(long * 0.5),
            px,
            py,
        ))
    };
    pen.body(2.0, |x, y| {
        let d = puddle(x, y);
        if bang > 0.02 { d.min(sign(x, y)) } else { d }
    });
    let eye_h = ((floor - EYE_Y) / height).clamp(0.0, 1.0);
    let body = Body::new(shape, Pose { tx: jitter, ..REST });
    let mut look = body.look(face);
    let kind = if bang > 0.3 {
        EyeKind::Hidden
    } else if u > 0.05 && u < 2.3 {
        EyeKind::Cross
    } else {
        EyeKind::Pill
    };
    let sink_y = |y: f32| floor - (floor - y) * low - 0.04 * melt;
    for eye in &mut look.eyes {
        eye.at = [
            (eye.at[0] - jitter) * spread(eye_h) + jitter,
            sink_y(eye.at[1]),
        ];
        eye.kind = kind;
        eye.scale = (1.1 - 0.2 * melt) * eye.scale;
        eye.stretch[1] *= low.sqrt();
        eye.lids = if u > 2.5 && u < 2.58 { 1.0 } else { 0.0 };
    }
    if let Some(mark) = &mut look.mark {
        mark.at[1] = sink_y(mark.at[1]);
        mark.stretch[1] *= low;
    }
    if melt > 0.9 {
        look.mark = None;
    }
    pen.face(look);
    if shorting {
        let step = ((u / 0.08) as i32 % 3) as f32;
        let at = [0.55 + step * 0.1, -shape.top - 0.05];
        pen.around(1.0, |sink, color| {
            let (s, c) = (-0.6 + step * 0.5).sin_cos();
            sink.stroke_rgb(tint(color.body_rgb, 0.55));
            sink.line_width(0.09 * UNIT);
            sink.line_round();
            sink.transform([c, s, -s, c, at[0] * UNIT, at[1] * UNIT]);
            let l = 0.45 * UNIT;
            sink.begin_path();
            sink.move_to(0.0, 0.0);
            sink.line_to(l * 0.4, -l * 0.18);
            sink.line_to(l * 0.6, l * 0.12);
            sink.line_to(l, -l * 0.05);
            sink.stroke();
        });
    }
    for i in 0..3 {
        let from = 0.3 + i as f32 * 0.3;
        let k = fade(u, from, from + 1.0);
        if u >= from && k < 1.0 {
            let y = floor - height * low - 0.15 - 0.6 * k;
            let x = -0.5 + 0.12 * (i as f32 * 2.0 + k * 4.0).sin();
            pen.around(0.55 * (1.0 - k), |sink, _| {
                disc(sink, x, y, 0.11 + 0.13 * k, [154, 154, 163]);
            });
        }
    }
}

// ---------------------------------------------------------------- waiting, queued, stopping

/// Squats, then shoots up tall as an "i", its dot necking off the top of its head: over here.
fn waiting<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t.rem_euclid(2.6);
    let tallest = 2.35 / (pen.shape.floor + pen.shape.top);
    let q = Keys::new(
        u,
        Pose {
            sx: 1.25,
            sy: 0.8,
            eyes: 1.9,
            gap: 1.2,
            ey: -0.05,
            ..REST
        },
    )
    .hold(0.9)
    .to(1.0, ease_back, |q| {
        (q.sx, q.sy, q.ey) = (0.8, tallest.min(1.2), -0.2)
    })
    .hold(1.6)
    .to(1.68, |t| t, |q| q.lids = 1.0)
    .to(1.85, ease_out, |q| q.lids = 0.0)
    .hold(2.42)
    .to(2.52, ease_out, |q| (q.sx, q.sy, q.ey) = (1.25, 0.8, -0.05))
    .pose();
    let body = Body::new(pen.shape, q);
    let k = if u < 0.9 {
        0.0
    } else if u < 1.12 {
        ease_back(fade(u, 0.9, 1.12))
    } else if u < 2.4 {
        1.0
    } else {
        1.0 - ease_in(fade(u, 2.4, 2.52))
    };
    let roof = body.roof(0.0).min(body.roof(-0.2)).min(body.roof(0.2));
    let mut dot = Cones::<1>::new();
    dot.push(Cone::ball(0.0, (roof + 0.2 - 0.66 * k).max(-1.98), 0.24));
    growing(pen, body, &dot, 0.2, body.look(face));
}

/// How far right the wall stands that a blocked body runs into.
const WALL: f32 = 0.92;

/// Runs into a wall and goes flat against it, sees stars, leans in and shoves until its feet slip;
/// the wall does not give, so it slumps, looks up at it and backs off for another go.
fn blocked<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    use EyeKind::{Cross, Line, Pill, Wide};
    let u = t.rem_euclid(4.2);
    let shape = pen.shape;
    // where the middle of the body is when its side touches the wall
    let side = (0..SHAPE_SAMPLES).fold(0.0f32, |m, i| {
        m.max((i as f32 / SHAPE_SAMPLES as f32 * TAU).cos() * shape.radii[i])
    });
    let touch = WALL - side * shape.fit;
    let back = Pose { tx: touch - 0.48, ex: 0.05, ..REST };
    let mut q = Keys::new(u, back)
        .to(0.12, ease_out, |q| (q.sx, q.sy, q.lean, q.tx) = (1.12, 0.88, -0.12, touch - 0.54))
        .to(0.3, ease_in, |q| (q.sx, q.sy, q.lean, q.tx) = (1.08, 0.94, 0.14, touch))
        .to(0.36, ease_out, |q| {
            (q.sx, q.sy, q.lean, q.tx) = (0.72, 1.22, 0.0, touch + 0.16);
            (q.look, q.eyes, q.ex) = (Cross, 1.15, -0.1);
        })
        .hold(0.5)
        .to(0.72, ease_back, |q| (q.sx, q.sy, q.tx) = (1.04, 0.96, touch - 0.22))
        .hold(1.05)
        .to(1.25, ease_out, |q| {
            (q.sx, q.sy, q.lean, q.tx) = (0.92, 1.0, 0.2, touch + 0.1);
            (q.look, q.eyes, q.ex, q.foot) = (Line, 1.1, -0.06, 0.1);
        })
        .to(2.15, ease_in_out, |q| (q.lean, q.tx, q.sy) = (0.34, touch + 0.02, 0.9))
        .to(2.32, ease_out, |q| {
            (q.sx, q.sy, q.lean, q.tx) = (1.16, 0.66, 0.0, touch - 0.1);
            (q.pear, q.foot, q.ey) = (0.2, 0.1, 0.06);
        })
        .hold(2.75)
        .to(2.95, ease_out, |q| {
            (q.sx, q.sy, q.pear, q.tx) = (0.98, 1.04, 0.0, touch - 0.16);
            (q.look, q.eyes, q.ex, q.ey, q.foot) = (Wide, 1.0, 0.1, -0.16, 0.0);
        })
        .hold(3.6)
        .to(4.0, ease_in_out, |q| *q = back)
        .pose();
    if q.look == Wide && face.is_none() && (3.2..3.3).contains(&u) {
        (q.look, q.lids) = (Pill, 1.0);
    }
    // it trembles with effort, and wobbles after the knock
    if (1.25..2.15).contains(&u) {
        q.tx += 0.02 * (u * 62.0).sin();
    }
    q.sy *= 1.0 + 0.1 * jelly(u - 0.72, 4.0, 7.0) * f32::from(u > 0.72);
    let jolt = 0.05 * kick(u - 0.33, 9.0) * ((u - 0.33) * 60.0).cos();
    let (wall, floor) = (WALL + jolt.max(0.0), shape.floor);
    pen.layer(0.45, 1.0, |x, y| {
        bar(wall + 0.2, (floor - 1.25) * 0.5, 0.4, floor + 1.25, 0.12, x, y)
    });
    let body = Body::new(shape, q);
    pen.body(1.0, |x, y| -smin(-body.distance(x, y), wall - x, 0.05));
    pen.face(body.look(face));
    let since = u - 0.36;
    if (0.0..0.9).contains(&since) {
        // stars go round its head
        let top = shape.floor - (shape.floor + shape.top) * body.sy;
        for i in 0..3 {
            let a = since * 7.0 + i as f32 * TAU / 3.0;
            let (x, y) = (q.tx + 0.42 * a.cos(), (top - 0.2 + 0.1 * a.sin()).max(-1.75));
            let k = (since * 8.0).min(1.0) * (1.0 - fade(since, 0.65, 0.9));
            pen.around(k, |sink, color| disc(sink, x, y, 0.09, tint(color.body_rgb, 0.3)));
        }
    }
}

/// At the back of a line of pale copies of itself. It stretches to look over them and sinks with a
/// sigh; the front one leaves and it shuffles up, thrilled; then the one ahead splits in two and it
/// is shoved back to the end.
fn queued<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    use EyeKind::{Dot, Happy, Line, Pill, Wide};
    const FRONT: f32 = -1.42;
    const NEAR: f32 = -0.42;
    const END: f32 = 0.82;
    const SMALL: f32 = 0.45;
    let u = t.rem_euclid(7.2);
    let mut q = Keys::new(
        u,
        Pose {
            s: 0.74,
            tx: END,
            lids: 0.5,
            eyes: 1.35,
            ex: -0.14,
            ..REST
        },
    )
    .hold(1.1)
    .to(1.24, ease_back, |q| {
        (q.sx, q.sy, q.foot, q.lean) = (0.7, 1.72, 0.3, -0.24);
        (q.lids, q.eyes, q.ex, q.ey) = (0.0, 1.5, -0.12, -0.1);
    })
    .hold(2.1)
    .to(2.3, ease_out, |q| {
        (q.sx, q.sy, q.lean, q.foot, q.pear) = (1.12, 0.7, 0.0, 0.0, 0.2);
        (q.look, q.ey) = (Line, 0.08);
    })
    .hold(2.95)
    .to(3.1, ease_out, |q| {
        (q.sx, q.sy, q.pear) = (1.0, 1.0, 0.0);
        (q.look, q.eyes, q.ey) = (Pill, 1.5, 0.0);
    })
    .hold(3.5)
    .to(3.85, ease_in_out, |q| {
        (q.tx, q.look, q.eyes, q.gap) = (-0.1, Happy, 1.2, 1.12)
    })
    .hold(4.55)
    .to(4.75, ease_out, |q| {
        (q.tx, q.sx, q.sy, q.lean) = (END + 0.12, 0.72, 1.18, 0.35);
        (q.look, q.eyes, q.gap, q.ex) = (Wide, 1.4, 1.0, 0.0);
    })
    .to(5.0, ease_spring, |q| {
        (q.tx, q.sx, q.sy, q.lean) = (END, 1.0, 1.0, 0.0);
        (q.look, q.look_right, q.eyes, q.ex) = (Line, Some(Dot), 1.35, -0.1);
    })
    .hold(6.1)
    .to(6.3, ease_out, |q| {
        (q.look, q.look_right, q.lids, q.ex) = (Pill, None, 0.5, -0.14);
    })
    .pose();
    if u > 3.5 && u < 3.85 {
        q.ty = -0.35 * (fade(u, 3.5, 3.85) * PI).sin();
    }
    if !(1.0..=6.3).contains(&u) {
        q.lean += 0.1 * ((if u > 6.3 { u - 7.2 } else { u }) * 4.4).sin();
    }
    let copy = |tx: f32, change: Pose| Body::new(pen.shape, Pose { tx, ..change });
    let small = Pose { s: SMALL, ..REST };
    let (first, second) = if u < 3.2 {
        let near = copy(
            NEAR,
            Pose {
                sy: 1.0 + 0.04 * (u * 3.0).sin(),
                ..small
            },
        );
        (
            Some(near),
            Some(copy(
                FRONT,
                Pose {
                    sy: 1.0 + 0.04 * (u * 3.0 + 1.0).sin(),
                    ..small
                },
            )),
        )
    } else if u < 4.2 {
        let k = ease_in_out(fade(u, 3.45, 3.75));
        let moving = copy(
            lerp(NEAR, FRONT, k),
            Pose {
                ty: -0.3 * (k * PI).sin(),
                ..small
            },
        );
        let gone = fade(u, 3.2, 3.55);
        let leaving = (gone < 1.0).then(|| {
            let s = SMALL * (1.0 - ease_in(gone)).max(0.02);
            copy(
                FRONT - 0.55 * gone,
                Pose {
                    s,
                    ty: -0.7 * (gone * 2.2).sin(),
                    sy: 1.15,
                    ..REST
                },
            )
        });
        (Some(moving), leaving)
    } else {
        // the one ahead swells, pulls apart and is two
        let k = ease_in_out(fade(u, 4.45, 4.8));
        let big = (fade(u, 4.2, 4.8) * PI).sin() * 0.4;
        let w = jelly(u - 4.8, 3.0, 5.0) * 0.12;
        let half = Pose {
            s: SMALL * (1.0 + 0.5 * big),
            sx: 1.0 - w,
            sy: 1.0 + w,
            ..REST
        };
        (
            Some(copy(FRONT, half)),
            Some(copy(lerp(FRONT, NEAR, k), half)),
        )
    };
    let join = if (4.2..5.0).contains(&u) { 0.4 } else { 0.02 };
    pen.layer(0.5, 0.75, |x, y| {
        [first, second]
            .iter()
            .flatten()
            .fold(1e9, |d, b| smin(d, b.distance(x, y), join))
    });
    plain(pen, Body::new(pen.shape, q), face);
}

/// Lands with a splat and parts down the middle into a pause sign, one eye on each bar; the halves
/// sink and rise in turn while the work winds down.
fn stopping<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let k = if t < 0.16 {
        0.0
    } else {
        ease_back(fade(t, 0.16, 0.36))
    };
    let q = Keys::new(t, REST)
        .to(0.09, ease_out, |q| {
            (q.sx, q.sy, q.look, q.eyes) = (1.35, 0.68, EyeKind::Line, 1.3);
        })
        .hold(0.16)
        .to(0.3, ease_out, |q| (q.sx, q.sy) = (1.0, 1.0))
        .hold(0.5)
        .to(0.52, ease_out, |q| (q.look, q.eyes) = (EyeKind::Pill, 1.35))
        .pose();
    let body = Body::new(pen.shape, q);
    let beat = (t - 0.6) / 0.42;
    let (dip, side) = if beat < 0.0 {
        (0.0, 0)
    } else {
        ((beat.fract() * PI).sin(), beat as usize % 2)
    };
    let floor = pen.shape.floor;
    let heights = [0, 1].map(|i| (floor + 0.95) * if i == side { 1.0 - 0.24 * dip } else { 1.0 });
    pen.body(1.6, |x, y| {
        let bars = bar(
            -0.52,
            floor - heights[0] * 0.5,
            0.66,
            heights[0],
            0.27,
            x,
            y,
        )
        .min(bar(
            0.52,
            floor - heights[1] * 0.5,
            0.66,
            heights[1],
            0.27,
            x,
            y,
        ));
        lerp(body.distance(x, y), bars, k)
    });
    let mut look = body.look(face);
    let to = k.clamp(0.0, 1.0);
    for (i, eye) in look.eyes.iter_mut().enumerate() {
        let s = if i == 0 { -1.0 } else { 1.0 };
        let inward = if beat > 0.0 { -0.07 * s } else { 0.0 };
        eye.at[0] = lerp(eye.at[0], s * 0.52 + inward, to);
        eye.at[1] = lerp(eye.at[1], floor - heights[i] * 0.66, to);
    }
    if to > 0.05 {
        look.mark = None;
    }
    pen.face(look);
}

// ---------------------------------------------------------------- sending and receiving

/// A fat arrow centred at (`x`, `y`), `dir` −1 up or 1 down; `open` 0 is a round drop, 1 the arrow.
fn arrow(x: f32, y: f32, dir: f32, open: f32, k: f32) -> Cones<4> {
    let p = |a: f32, b: f32, r: f32| {
        [
            x + a * k * open,
            y - dir * b * k * open,
            lerp(0.42, r, open) * k,
        ]
    };
    let tip = p(0.0, -0.5, 0.17);
    let mut out = Cones::new();
    out.push(Cone::new(tip, p(-0.5, 0.02, 0.17)));
    out.push(Cone::new(tip, p(0.5, 0.02, 0.17)));
    out.push(Cone::new(tip, p(0.0, 0.02, 0.3)));
    out.push(Cone::new(p(0.0, 0.0, 0.22), p(0.0, 0.5, 0.22)));
    out
}

const OVERHEAD: f32 = -1.12;

/// Crouches, shoots up, and its top half pulls off into an arrow that bobs twice and flies away.
fn sending<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t;
    let q = Keys::new(u, REST)
        .to(0.12, ease_out, |q| {
            (q.sx, q.sy, q.ey, q.eyes) = (1.3, 0.7, 0.08, 1.2)
        })
        .hold(0.3)
        .to(0.42, ease_out, |q| {
            (q.sx, q.sy, q.ey, q.eyes) = (0.74, 1.5, -0.1, 1.25)
        })
        .to(0.58, ease_out, |q| {
            (q.s, q.sx, q.sy, q.ey, q.eyes) = (0.7, 1.16, 0.72, -0.02, 1.3);
        })
        .hold(1.36)
        .to(1.44, ease_out, |q| (q.sx, q.sy) = (1.3, 0.58))
        .to(1.6, ease_out, |q| (q.sx, q.sy, q.ey) = (1.0, 0.86, -0.12))
        .hold(1.8)
        .to(2.05, ease_back, |q| {
            *q = Pose {
                look: EyeKind::Happy,
                eyes: 1.2,
                ..REST
            }
        })
        .hold(2.3)
        .pose();
    let body = Body::new(pen.shape, q);
    if !(0.36..=1.75).contains(&u) {
        return plain(pen, body, face);
    }
    let bob = -0.13 * (fade(u, 0.66, 1.3) * TAU).sin().abs();
    let go = fade(u, 1.36, 1.72);
    let lift = if go > 0.0 {
        0.16 * ((go * 3.0).min(1.0) * PI).sin() - 2.4 * ease_in(go)
    } else {
        0.0
    };
    let y = lerp(-0.1, OVERHEAD, ease_back(fade(u, 0.36, 0.62))) + bob + lift;
    // it shrinks as it leaves, so the edge of the drawing never cuts it
    let away = arrow(
        0.0,
        y,
        -1.0,
        ease_out(fade(u, 0.46, 0.64)),
        1.0 - 0.75 * ease_in(go),
    );
    let join = 0.3 * (1.0 - fade(u, 0.56, 0.7));
    on_legs(pen, body, &away, join, face);
}

/// The same picture the other way round: an arrow drops in, bobs over its head, dives in and melts
/// into it, and it swells up and squints, full.
fn receiving<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t;
    let q = Keys::new(u, REST)
        .to(0.16, ease_out, |q| {
            (q.s, q.sx, q.sy, q.ey, q.eyes) = (0.7, 1.16, 0.72, -0.02, 1.3);
        })
        .hold(0.98)
        .to(1.12, ease_out, |q| (q.sx, q.sy, q.ey) = (1.36, 0.56, 0.04))
        .to(1.3, ease_back, |q| {
            (q.s, q.sx, q.sy, q.ey, q.eyes) = (1.12, 0.84, 1.26, 0.0, 1.3);
            q.look = EyeKind::Happy;
        })
        .hold(1.95)
        .to(2.3, ease_spring, |q| *q = REST)
        .pose();
    let body = Body::new(pen.shape, q);
    if !(0.04..=1.24).contains(&u) {
        return plain(pen, body, face);
    }
    let arrive = ease_out(fade(u, 0.04, 0.34));
    let bob = 0.13 * (fade(u, 0.36, 0.9) * TAU).sin().abs();
    let dive = ease_in(fade(u, 0.92, 1.1));
    let wind = if u > 0.86 {
        0.14 * (fade(u, 0.86, 1.02) * PI).sin()
    } else {
        0.0
    };
    let y = lerp(lerp(-1.95, OVERHEAD, arrive) + bob - wind, 0.35, dive);
    let size = lerp(0.2, 1.0, arrive) * (1.0 - 0.7 * fade(u, 1.08, 1.22));
    let gift = arrow(0.0, y, 1.0, 1.0 - 0.8 * fade(u, 1.06, 1.18), size);
    on_legs(pen, body, &gift, 0.32 * dive, face);
}

// ---------------------------------------------------------------- at work

/// Hurries along on the spot toward the right, with the body the character has.
fn working<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    match pen.shape.id {
        "dog" => gallop(pen, t, face),
        "chicken" => strut(pen, t, face),
        "frog" => leap(pen, t, face),
        "ghost" => dash(pen, t, face),
        "leaf" => flutter(pen, t, face),
        "droplet" => bounce(pen, t, face),
        "cloud" => rain(pen, t, face),
        "capsule" | "bean" => inch(pen, t, face),
        "circle" => roll(pen, t, 1.1, face),
        "pebble" => roll(pen, t, 1.3, face),
        "lemon" => roll(pen, t, 1.4, face),
        "claude" => roll(pen, t, 1.6, face),
        "flower" => roll(pen, t, 1.5, face),
        "hexagon" => tumble(pen, t, 6.0, face),
        "squircle" | "diamond" => tumble(pen, t, 4.0, face),
        "triangle" => tumble(pen, t, 3.0, face),
        _ => run(pen, t, face),
    }
}

/// Runs on two stubby legs: a foot lands, the body sinks into it and is thrown up again, and the
/// other foot kicks up behind and swings through.
fn run<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let a = t * 2.0;
    let up = -((2.0 * a - 0.16) * TAU).cos();
    let q = Pose {
        s: 0.82,
        sx: 1.0 - 0.07 * up,
        sy: 1.0 + 0.08 * up,
        ty: -0.54 - 0.1 * up,
        lean: 0.06,
        rot: 6.0 + 4.0 * (a * TAU).sin(),
        ex: 0.12,
        ey: 0.03 * up,
        eyes: 1.15,
        look: if t.rem_euclid(4.0) > 3.0 {
            EyeKind::Happy
        } else {
            EyeKind::Pill
        },
        ..REST
    };
    let floor = pen.shape.floor;
    let body = Body::new(pen.shape, q);
    let mut legs = Cones::<14>::new();
    for (x0, phase) in [(0.2, 0.0), (-0.2, 0.5)] {
        let v = (a + phase).rem_euclid(1.0);
        // on the ground for two fifths of a stride, carried back, then lifted and swung forward
        let (x, lift, tilt) = if v < 0.4 {
            let w = v / 0.4;
            (lerp(0.5, -0.52, w), 0.0, 40.0 * fade(w, 0.7, 1.0))
        } else {
            let w = (v - 0.4) / 0.6;
            (
                lerp(-0.52, 0.5, ease_in_out(w)),
                0.36 * (PI * w.powf(0.8)).sin(),
                lerp(40.0, -22.0, w) + 30.0 * (PI * w).sin() * (1.0 - w),
            )
        };
        let (s, c) = tilt.to_radians().sin_cos();
        // the toe stays on the ground while the heel comes up
        let heel = [x0 * 0.6 + x, floor - 0.13 - lift - 0.2 * s.max(0.0)];
        let hip = body.at(x0, floor - 0.3);
        let knee = [
            (hip[0] + heel[0]) * 0.5 + 0.1 + 0.16 * lift,
            (hip[1] + heel[1]) * 0.5 - 0.02,
        ];
        legs.limb(hip, knee, heel, [0.19, 0.15, 0.13], 6);
        legs.push(Cone::new(
            [heel[0], heel[1], 0.13],
            [heel[0] + 0.2 * c, heel[1] + 0.2 * s, 0.12],
        ));
    }
    on_legs(pen, body, &legs, 0.12, face);
}

/// Gallops: hind and front legs swing against each other under a rocking body.
fn gallop<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let a = t * TAU * 1.9;
    let q = Pose {
        s: 0.82,
        rot: 9.0 * a.sin(),
        ty: -0.55 - 0.16 * a.cos().max(0.0),
        sx: 1.06 + 0.08 * a.cos(),
        sy: 0.96 - 0.07 * a.cos(),
        eyes: 1.15,
        ex: 0.08,
        look: if t.rem_euclid(4.0) > 3.1 {
            EyeKind::Happy
        } else {
            EyeKind::Pill
        },
        ..REST
    };
    let floor = pen.shape.floor;
    let mut legs = Cones::<24>::new();
    for (x, phase) in [(-0.42, 0.0), (-0.24, 0.5), (0.24, PI), (0.42, PI + 0.5)] {
        let c = a + phase;
        let hip = [x, floor + q.ty - 0.18];
        let foot = [x + 0.4 * c.cos(), floor - 0.13 - 0.34 * (-c.sin()).max(0.0)];
        let knee = [(hip[0] + foot[0]) * 0.5 + 0.08, (hip[1] + foot[1]) * 0.5];
        legs.limb(hip, knee, foot, [0.15, 0.13, 0.14], 6);
    }
    on_legs(pen, Body::new(pen.shape, q), &legs, 0.12, face);
}

/// Struts on two thin legs, then stops to peck three times.
fn strut<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let u = t.rem_euclid(3.0);
    let walk = u < 1.8;
    let a = if walk { u / 1.8 * 4.0 * TAU } else { 0.0 };
    let peck = if walk || u >= 2.95 {
        0.0
    } else {
        (fade(u, 1.85, 2.95) * 3.0 * TAU - PI * 0.5).sin() * 0.5 + 0.5
    };
    let q = Pose {
        s: 0.82,
        ty: -0.52 - if walk { 0.07 * a.sin().abs() } else { 0.0 } + 0.3 * peck,
        tx: 0.1 * peck,
        rot: if walk { 6.0 * a.sin() } else { 34.0 * peck },
        eyes: 1.15,
        ex: 0.06,
        ey: 0.04 * peck,
        look: if peck > 0.8 {
            EyeKind::Line
        } else {
            EyeKind::Pill
        },
        ..REST
    };
    let floor = pen.shape.floor;
    let mut legs = Cones::<14>::new();
    for side in [-1.0, 1.0] {
        let c = a + if side > 0.0 { PI } else { 0.0 };
        let hip = [0.2 * side, floor - 0.72];
        let foot = if walk {
            [
                hip[0] + 0.36 * c.cos(),
                floor - 0.1 - 0.36 * (-c.sin()).max(0.0),
            ]
        } else {
            [hip[0] - 0.06, floor - 0.1]
        };
        let knee = [(hip[0] + foot[0]) * 0.5 - 0.08, (hip[1] + foot[1]) * 0.5];
        legs.limb(hip, knee, foot, [0.13, 0.09, 0.09], 6);
        legs.push(Cone::new(
            [foot[0], foot[1], 0.09],
            [foot[0] + 0.24, foot[1] + 0.02, 0.08],
        ));
    }
    on_legs(pen, Body::new(pen.shape, q), &legs, 0.08, face);
}

/// Leaps like a frog: squats, springs off in a long arc, lands with its cheeks blown out.
fn leap<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let v = t.rem_euclid(1.0);
    let mut q = Keys::new(
        v,
        Pose {
            sx: 1.1,
            sy: 0.8,
            ..REST
        },
    )
    .to(0.2, ease_out, |q| (q.sx, q.sy, q.ey) = (1.26, 0.6, 0.06))
    .to(0.3, ease_out, |q| (q.sx, q.sy, q.ey) = (0.88, 1.16, -0.05))
    .to(0.62, ease_out, |q| (q.sx, q.sy, q.ey) = (1.0, 1.0, 0.0))
    .to(0.7, ease_out, |q| (q.sx, q.sy) = (1.34, 0.66))
    .to(0.84, ease_out, |q| (q.sx, q.sy) = (0.98, 1.0))
    .to(1.0, ease_out, |q| (q.sx, q.sy) = (1.1, 0.8))
    .pose();
    let air = fade(v, 0.24, 0.66);
    let up = (air * PI).sin();
    let back = if v > 0.66 {
        1.0 - ease_in_out(fade(v, 0.7, 1.0)) * 2.0
    } else {
        1.0
    };
    (q.s, q.ty, q.tx, q.eyes) = (0.84, -0.95 * up, lerp(-0.2, 0.2, air) * back, 1.1);
    q.rot = if up > 0.01 {
        lerp(-14.0, 14.0, air)
    } else {
        0.0
    };
    q.look = if v > 0.7 && v < 0.86 {
        EyeKind::Happy
    } else {
        EyeKind::Pill
    };
    let body = Body::new(pen.shape, q);
    let floor = pen.shape.floor;
    let push = ((air * 1.4).min(1.0) * PI).sin();
    let mut legs = Cones::<2>::new();
    for side in [-1.0, 1.0] {
        let [x, y] = body.at(0.5 * side, floor - 0.28);
        let foot = [
            x + 0.1 * side - 0.42 * push,
            (y + 0.26 + 0.42 * push).min(floor - 0.09),
        ];
        legs.push(Cone::new([x, y, 0.2], [foot[0], foot[1], 0.13]));
    }
    on_legs(pen, body, &legs, 0.14, face);
}

/// Flies low and fast, its hem streaming out behind.
fn dash<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let q = Pose {
        s: 0.88,
        rot: 13.0 + 3.0 * (t * 5.0).sin(),
        ty: -0.42 + 0.12 * (t * 7.0).sin(),
        tx: 0.28 + 0.06 * (t * 3.0).sin(),
        eyes: 1.15,
        ex: 0.12,
        lids: 0.15,
        ..REST
    };
    let body = Body::new(pen.shape, q);
    // each streamer joins the body as one piece
    let hem = [-0.62, -0.12, 0.38].map(|x| {
        let i = ((x + 0.62) / 0.5f32).round();
        let [px, py] = body.at(x, 0.55);
        let w = (t * 13.0 - i * 1.3).sin();
        let len = 1.15 - 0.2 * i;
        let mut limb = Cones::<6>::new();
        limb.limb(
            [px, py],
            [px - 0.4 * len, py + 0.34 + 0.16 * w],
            [px - len, py + 0.3 - 0.2 * w],
            [0.3, 0.19, 0.07],
            6,
        );
        limb
    });
    pen.body(1.0, |x, y| {
        hem.iter()
            .fold(body.distance(x, y), |d, l| smin(d, l.distance(x, y), 0.12))
    });
    pen.face(body.look(face));
}

/// Swoops from side to side like a leaf the wind will not put down.
fn flutter<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let a = t * TAU / 1.5;
    let q = Pose {
        s: 0.9,
        rot: 34.0 * a.cos(),
        tx: 0.62 * a.sin(),
        ty: -0.42 + 0.3 * (2.0 * a).cos(),
        lean: 0.14 * (a + 0.9).cos(),
        eyes: 1.15,
        ex: 0.1 * a.cos(),
        ..REST
    };
    plain(pen, Body::new(pen.shape, q), face);
}

/// Bounces: stretches in the air, bursts flat on landing with two drops thrown out and caught again.
fn bounce<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let v = t.rem_euclid(0.8) / 0.8;
    let air = if v < 0.7 { (v / 0.7 * PI).sin() } else { 0.0 };
    let hit = if v >= 0.7 {
        (fade(v, 0.7, 1.0) * PI).sin()
    } else {
        0.0
    };
    let q = Pose {
        s: 0.88,
        ty: -0.95 * air,
        sx: 1.0 - 0.14 * air + 0.42 * hit,
        sy: 1.0 + 0.16 * air - 0.42 * hit,
        lean: 0.1 * air,
        eyes: 1.15,
        ex: 0.08,
        ey: 0.05 * hit,
        look: if hit > 0.5 {
            EyeKind::Line
        } else {
            EyeKind::Pill
        },
        ..REST
    };
    let floor = pen.shape.floor;
    let w = fade(if v < 0.7 { v + 0.3 } else { v - 0.7 }, 0.0, 0.62);
    let mut drops = Cones::<2>::new();
    if w < 1.0 && t > 0.56 {
        let up = (w * PI).sin();
        for s in [-1.0, 1.0] {
            let r = 0.15 * (1.0 - 0.3 * w);
            drops.push(Cone::ball(
                s * (0.75 + 0.55 * up),
                floor - 0.12 - 0.75 * up,
                r,
            ));
        }
    }
    let body = Body::new(pen.shape, q);
    growing(pen, body, &drops, 0.2, body.look(face));
}

/// Rains hard: scoots along on the drops that keep swelling and falling out of its underside.
fn rain<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let q = Pose {
        s: 0.9,
        ty: -0.62 + 0.07 * (t * 9.0).sin(),
        tx: 0.05 * (t * 4.5).sin(),
        sx: 1.06 + 0.05 * (t * 9.0).sin(),
        sy: 0.94 - 0.05 * (t * 9.0).sin(),
        rot: 4.0 * (t * 4.5).sin(),
        eyes: 1.15,
        ex: 0.1,
        lids: 0.12,
        ..REST
    };
    let floor = pen.shape.floor;
    let mut drops = Cones::<4>::new();
    for (i, phase) in [0.0, 0.5, 0.25, 0.75].into_iter().enumerate() {
        let v = (t * 1.9 + phase).rem_euclid(1.0);
        let x = -0.54 + 0.36 * i as f32;
        let y0 = floor + q.ty - 0.14;
        let y = y0 + 0.3 * fade(v, 0.0, 0.35) + ease_in(fade(v, 0.3, 1.0));
        let r = 0.13 * (v * 5.0).min(1.0) * (1.0 - fade(v, 0.9, 1.0));
        drops.push(Cone::new(
            [x - 0.06 * v, y - 0.2 * v, r.min(0.07)],
            [x, y, r],
        ));
    }
    on_legs(pen, Body::new(pen.shape, q), &drops, 0.14, face);
}

/// Inches along: hunches its middle up, then throws itself out flat.
fn inch<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let v = t.rem_euclid(0.95) / 0.95;
    let k = if v < 0.5 {
        ease_in_out(v / 0.5)
    } else {
        1.0 - ease_back(fade(v, 0.5, 0.72))
    };
    let q = Pose {
        arch: 0.46 * k,
        sx: 1.12 - 0.34 * k,
        sy: 1.0 + 0.06 * k,
        tx: if v < 0.5 {
            0.18 - 0.3 * k
        } else {
            -0.12 + 0.3 * (1.0 - k)
        },
        eyes: 1.1,
        ex: 0.12,
        lids: if k > 0.7 { 0.35 } else { 0.0 },
        ..REST
    };
    plain(pen, Body::new(pen.shape, q), face);
}

/// A body turned by `spin` that keeps touching the floor.
fn rolling<S: RenderSink>(pen: &mut Pen<S>, spin: f32, q: Pose, face: Option<EyeKind>) {
    let ty = (pen.shape.floor - pen.shape.lowest(spin)) * q.s;
    plain(
        pen,
        Body::new(
            pen.shape,
            Pose {
                spin,
                ty,
                eyes: 1.1,
                ..q
            },
        ),
        face,
    );
}

/// Rolls in shoves: quick, slower, quick; `every` seconds to a turn.
fn roll<S: RenderSink>(pen: &mut Pen<S>, t: f32, every: f32, face: Option<EyeKind>) {
    let v = t.rem_euclid(every) / every;
    let turn = v - 0.1 * (v * TAU).sin();
    let push = (v * TAU).cos();
    let q = Pose {
        s: 0.94,
        sx: 1.0 + 0.05 * push,
        sy: 1.0 - 0.05 * push,
        tx: 0.08 * (v * TAU).sin(),
        ..REST
    };
    rolling(pen, turn * 360.0, q, face);
}

/// Tips over its corners, `corners` to a turn: heaves up on one, drops onto the next side.
fn tumble<S: RenderSink>(pen: &mut Pen<S>, t: f32, corners: f32, face: Option<EyeKind>) {
    const BEAT: f32 = 0.62;
    let n = (t / BEAT).floor();
    let v = (t - n * BEAT) / BEAT;
    let k = if v < 0.62 { ease_in(v / 0.62) } else { 1.0 };
    let thud = if v >= 0.62 {
        jelly((v - 0.62) * BEAT, 5.0, 11.0)
    } else {
        0.0
    };
    let q = Pose {
        s: 0.94,
        sx: 1.0 + 0.12 * thud,
        sy: 1.0 - 0.14 * thud,
        tx: 0.16
            * if k < 1.0 {
                k - 0.5
            } else {
                0.5 - fade(v, 0.62, 1.0)
            },
        ..REST
    };
    rolling(pen, ((n + k) * 360.0 / corners).rem_euclid(360.0), q, face);
}

// ---------------------------------------------------------------- celebrations

fn finished<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    match pen.shape.id {
        "chicken" => lay_egg(pen, t, face),
        "dog" => bark(pen, t, face),
        "lemon" => squirt(pen, t, face),
        "frog" => laugh(pen, t, face),
        _ => cheer(pen, t, face),
    }
}

/// Crumbs thrown out of the body in a ring, `k` 0 to 1.
fn crumbs(y0: f32, k: f32, from: f32) -> Cones<6> {
    let mut out = Cones::new();
    if k > 0.0 && k < 0.88 {
        for i in 0..6 {
            let a = -PI * 0.5 + from + i as f32 * TAU / 6.0;
            let d = 0.8 + 0.85 * ease_out(k);
            out.push(Cone::ball(
                a.cos() * d,
                y0 + a.sin() * d,
                0.17 * (1.0 - ease_in(k)),
            ));
        }
    }
    out
}

/// Crouches, jumps and bursts, its own bumps thrown wide.
fn cheer<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    // how far the bumps are thrown rides in `arch`, which a rayed body has no other use for
    let (size, bumps) = if pen.shape.plain {
        (1.25, 0.0)
    } else {
        (1.1, 0.6)
    };
    let q = Keys::new(t, REST)
        .to(0.08, ease_out, |q| {
            (q.sx, q.sy, q.look) = (1.25, 0.8, EyeKind::Line)
        })
        .hold(0.2)
        .to(0.3, ease_out, |q| (q.sx, q.sy, q.ty) = (0.8, 1.25, -0.35))
        .to(0.38, ease_out, |q| {
            (q.s, q.sx, q.sy, q.arch) = (size, 1.0, 1.0, bumps);
            (q.look, q.eyes) = (EyeKind::Happy, 1.5);
        })
        .hold(0.73)
        .to(0.83, ease_out, |q| {
            (q.s, q.sx, q.sy, q.ty, q.arch, q.eyes) = (1.0, 1.3, 0.77, 0.0, 0.0, 1.2);
        })
        .hold(0.93)
        .to(1.18, ease_out, |q| *q = REST)
        .pose();
    let (mean, more) = (pen.shape.mean, 1.0 + q.arch);
    let body = Rayed {
        shape: pen.shape,
        turned: turned_as(pen.shape, &q),
        q,
        radius: move |_, r| mean + (r - mean) * more,
    };
    pen.body(RAYED, |x, y| body.distance(x, y));
    pen.face(body.look(face));
    if t > 0.38 && t < 0.75 {
        let d = 1.25 + 0.45 * ease_out(fade(t, 0.38, 0.75));
        pen.around(1.0 - fade(t, 0.6, 0.75), |sink, color| {
            for i in 0..6 {
                let a = -PI * 0.5 + i as f32 * TAU / 6.0 + 0.3;
                disc(sink, a.cos() * d, -0.35 + a.sin() * d, 0.16, color.body_rgb);
            }
        });
    }
}

/// Lays an egg: strains, pops up off it, sits on it proudly, sinks back over it.
fn lay_egg<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let mut q = Keys::new(t, REST)
        .to(0.12, ease_out, |q| {
            (q.sx, q.sy, q.look, q.eyes) = (1.2, 0.78, EyeKind::Line, 1.2)
        })
        .hold(0.6)
        .to(0.72, ease_out, |q| {
            (q.sx, q.sy, q.ty, q.look) = (0.9, 1.12, -1.0, EyeKind::Wide)
        })
        .to(0.86, ease_out, |q| {
            (q.sx, q.sy, q.ty, q.look, q.eyes) = (0.92, 0.92, -0.78, EyeKind::Happy, 1.35);
        })
        .hold(2.1)
        .to(2.35, ease_in_out, |q| {
            (q.sx, q.sy, q.ty, q.eyes) = (1.15, 0.88, 0.0, 1.2)
        })
        .to(2.6, ease_spring, |q| *q = REST)
        .pose();
    if t > 0.12 && t < 0.6 {
        q.tx = 0.04 * (t * 60.0).sin();
    }
    if t > 0.9 && t < 2.1 {
        q.rot = 5.0 * ((t - 0.9) * 9.0).sin();
    }
    if t > 0.62 && t < 2.33 {
        let y0 = pen.shape.floor - 0.42;
        pen.layer(0.72, 1.0, |x, y| {
            ((x / 0.42).hypot((y - y0) / 0.5) - 1.0) * 0.42
        });
    }
    let body = Body::new(pen.shape, q);
    growing(
        pen,
        body,
        &crumbs(-0.3, fade(t, 0.62, 1.15), 0.3),
        0.15,
        body.look(face),
    );
}

/// Barks twice with its whole body, mouth wide open.
fn bark<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let first = t < 0.75;
    let on = (t > 0.2 && t < 0.55) || (t > 0.75 && t < 1.25);
    let j = if on {
        kick(if first { t - 0.2 } else { t - 0.75 }, 5.0)
    } else {
        0.0
    };
    let crouch = t < 0.2 || (t > 0.55 && t < 0.75);
    let happy = on || (t > 1.25 && t < 1.7);
    let q = Pose {
        s: 1.0 + 0.1 * j,
        sx: if on {
            0.94
        } else if crouch {
            1.14
        } else {
            1.0
        },
        sy: if on {
            1.1
        } else if crouch {
            0.84
        } else {
            1.0
        },
        ty: -0.35 * j,
        rot: -7.0 * j,
        eyes: 1.25,
        ey: if on { -0.14 } else { 0.0 },
        look: if happy { EyeKind::Happy } else { EyeKind::Pill },
        ..REST
    };
    let k = if first {
        fade(t, 0.2, 0.7)
    } else {
        fade(t, 0.75, 1.3)
    };
    let body = Body::new(pen.shape, q);
    let mut look = body.look(face);
    if let Some(mark) = &mut look.mark {
        mark.mouth_open = on;
    }
    growing(
        pen,
        body,
        &crumbs(-0.1, k, if first { 0.3 } else { 0.8 }),
        0.15,
        look,
    );
}

/// Squeezes itself until juice shoots out of the top, screws up its face at how sour it is, beams.
fn squirt<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let mut q = Keys::new(t, REST)
        .to(0.14, ease_out, |q| {
            (q.sx, q.sy, q.look, q.eyes) = (0.7, 1.2, EyeKind::Line, 1.25)
        })
        .hold(0.75)
        .to(0.9, ease_out, |q| {
            (q.sx, q.sy, q.look, q.eyes) = (1.24, 0.74, EyeKind::Cross, 1.1)
        })
        .hold(1.4)
        .to(1.55, ease_out, |q| {
            (q.sx, q.sy, q.look, q.eyes) = (0.95, 1.08, EyeKind::Happy, 1.35)
        })
        .hold(1.95)
        .to(2.2, ease_spring, |q| *q = REST)
        .pose();
    if t > 0.14 && t < 0.75 {
        q.tx = 0.03 * (t * 70.0).sin();
    }
    if t > 0.9 && t < 1.4 {
        q.rot = 6.0 * (t * 42.0).sin();
    }
    let body = Body::new(pen.shape, q);
    let top = body.roof(0.0);
    let mut jets = Cones::<7>::new();
    for (i, dir) in [-1.0, 0.9, -0.45, 0.4, -0.8, 1.05, 0.1]
        .into_iter()
        .enumerate()
    {
        let k = (t - 0.2 - i as f32 * 0.075) / 0.75;
        if k > 0.0 && k < 1.0 {
            let y = top + 0.1 - 3.0 * k + 3.6 * k * k;
            jets.push(Cone::ball(dir * 1.35 * k, y, 0.17 * (1.0 - k * k * 0.6)));
        }
    }
    growing(pen, body, &jets, 0.12, body.look(face));
}

/// Laughs with its mouth wide open, throwing itself back and doubling over.
fn laugh<S: RenderSink>(pen: &mut Pen<S>, t: f32, face: Option<EyeKind>) {
    let on = ease_out(fade(t, 0.15, 0.3)) * (1.0 - fade(t, 2.3, 2.5));
    let h = (t * TAU * 5.2).sin() * on;
    let sway = ((t - 0.3) * TAU).cos();
    let dip = if t < 0.15 { -0.18 * t / 0.15 } else { 0.0 };
    let q = Pose {
        sx: 1.0 + 0.1 * on + 0.07 * h,
        sy: 1.0 - 0.1 * h + dip,
        rot: -15.0 * on * sway,
        lean: -0.1 * on * sway,
        ty: -0.1 * h.max(0.0),
        eyes: 1.0 + 0.3 * on,
        look: if on > 0.4 {
            EyeKind::Happy
        } else {
            EyeKind::Pill
        },
        ..REST
    };
    let body = Body::new(pen.shape, q);
    let mut look = body.look(face);
    if let Some(mark) = &mut look.mark {
        mark.mouth_open = on > 0.4;
    }
    growing(
        pen,
        body,
        &crumbs(-0.1, fade(t, 0.25, 0.85), 0.3),
        0.15,
        look,
    );
}

/// Paints one motion at one moment, for tests and tools: by the silhouette at index `body`, or by
/// the solid character at that index.
#[allow(clippy::too_many_arguments)]
pub fn paint_motion<S: RenderSink>(
    sink: &mut S,
    side: f64,
    solid: bool,
    body: usize,
    color: &ColorDef,
    motion: Motion,
    time: f32,
    done: f32,
) {
    use crate::liquid::{cells_for, silhouette, solid_silhouette};
    let player = FlatPlayer {
        now: motion,
        time,
        shown: done,
        ..FlatPlayer::default()
    };
    let shape = if solid { solid_silhouette(body) } else { silhouette(body) };
    sink.save();
    let k = (side / 3.0) as f32 / UNIT;
    sink.translate(side as f32 * 0.5, side as f32 * 0.5);
    sink.scale(k, k);
    let mut pen = Pen::new(sink, color, shape, cells_for((side / 3.0) as f32));
    player.draw(&mut pen, |pen| plain(pen, Body::new(shape, REST), None));
    sink.restore();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{COLORS, PRESETS};
    use crate::render::HeadlessSink;
    use crate::shapes::shape_index;

    fn after(player: &mut FlatPlayer, seconds: f64) {
        for _ in 0..(seconds * 60.0) as usize {
            player.advance(1.0 / 60.0, shape_index("bear"));
        }
    }

    #[test]
    fn every_character_draws_every_state() {
        let flat = SHAPES.iter().enumerate().map(|(i, s)| (false, i, s.id));
        let solid = PRESETS.iter().enumerate().map(|(i, p)| (true, i, p.id));
        for (is_solid, body, id) in flat.chain(solid) {
            for motion in Motion::ALL {
                let mut sink = HeadlessSink::default();
                for step in 0..24 {
                    let time = step as f32 * 0.31;
                    paint_motion(&mut sink, 96.0, is_solid, body, &COLORS[0], motion, time, 0.6);
                }
                assert!(sink.checksum.is_finite(), "{id} {}", motion.name());
                assert!(sink.ops > 24 * 20, "{id} {}", motion.name());
            }
        }
    }

    #[test]
    fn what_happens_once_ends_at_rest() {
        for motion in [
            Motion::Sending,
            Motion::Receiving,
            Motion::Finished,
            Motion::Waking,
        ] {
            let mut player = FlatPlayer::default();
            player.play(motion);
            after(&mut player, 0.5);
            assert!(!player.is_idle(), "{}", motion.name());
            after(&mut player, 4.0);
            assert!(player.is_idle(), "{}", motion.name());
            assert_eq!(player.state(), motion);
        }
    }

    #[test]
    fn a_state_that_lasts_goes_on() {
        for state in ["stopping", "blocked"] {
            let mut player = FlatPlayer::default();
            player.play(Motion::of(state).unwrap());
            after(&mut player, 20.0);
            assert!(!player.is_idle(), "{state}");
        }
    }

    #[test]
    fn progress_ends_at_rest_once_the_job_is_done() {
        let mut player = FlatPlayer::default();
        player.play(Motion::Progress);
        player.set_progress(0.7);
        after(&mut player, 10.0);
        assert!(!player.is_idle());
        player.set_progress(1.0);
        after(&mut player, 5.0);
        assert!(player.is_idle());
    }

    #[test]
    fn progress_goes_on_when_there_is_more_to_do() {
        let mut player = FlatPlayer::default();
        player.play(Motion::Progress);
        player.set_progress(1.0);
        after(&mut player, 5.0);
        assert!(player.is_idle());
        player.set_held(true);
        player.set_held(false);
        assert!(player.is_idle(), "what is done stays done after a grab");
        player.set_progress(0.3);
        after(&mut player, 1.0);
        assert!(!player.is_idle());
    }

    #[test]
    fn a_held_avatar_picks_its_state_up_again() {
        let mut player = FlatPlayer::default();
        player.play(Motion::Working);
        player.set_held(true);
        after(&mut player, 1.0);
        assert!(player.is_idle());
        player.set_held(false);
        assert!(!player.is_idle());
    }
}
