//! A face turned to its side to speak: the snout, beak or wide jaw it opens there. Everything is
//! placed as the marks of `liquid.rs` are, from the point between the eyes.

use std::f32::consts::{PI, TAU};

use crate::data::ColorDef;
use crate::liquid::{Cone, Mark, MarkAt, P, UNIT, lerp, quadratic, smin, tint};
use crate::render::RenderSink;

/// A round end: where it is and its radius.
type End = [f32; 3];

struct Side {
    /// Where the jaws hang, and how far the upper and the lower one swing when wide open.
    hinge: P,
    swing: [f32; 2],
    /// The upper and the lower jaw, from the root to the tip.
    jaws: Option<[[End; 2]; 2]>,
    /// The pale skin on each jaw, from the front and from the side, and how pale it is.
    pale: Option<([[End; 2]; 2], [[End; 2]; 2], f32)>,
    /// The nose from the front and from the side: its place and radii.
    nose: Option<[[f32; 4]; 2]>,
    /// The line of the shut mouth from the front and from the side.
    line: Option<[[P; 3]; 2]>,
    /// The air between the open jaws, from the throat to past the lips, and how round the lips are.
    gape: [End; 2],
    lips: f32,
    throat: P,
}

static SNOUT: Side = Side {
    hinge: [0.38, 0.41],
    swing: [-0.17, 0.5],
    jaws: Some([
        [[0.42, 0.27, 0.28], [0.94, 0.31, 0.21]],
        [[0.42, 0.49, 0.2], [0.82, 0.52, 0.13]],
    ]),
    pale: Some((
        [[[-0.09, 0.42, 0.27], [0.09, 0.42, 0.27]]; 2],
        [
            [[0.66, 0.43, 0.16], [0.96, 0.39, 0.12]],
            [[0.6, 0.49, 0.17], [0.82, 0.52, 0.115]],
        ],
        0.55,
    )),
    nose: Some([[0.0, 0.27, 0.13, 0.09], [1.07, 0.17, 0.13, 0.1]]),
    line: None,
    gape: [[0.58, 0.43, 0.02], [1.5, 0.43, 0.32]],
    lips: 0.06,
    throat: [0.75, 0.45],
};

static BEAK: Side = Side {
    hinge: [0.46, 0.32],
    swing: [-0.22, 0.42],
    jaws: Some([
        [[0.58, 0.3, 0.15], [1.0, 0.34, 0.045]],
        [[0.56, 0.38, 0.14], [0.9, 0.38, 0.045]],
    ]),
    pale: Some((
        [[[0.0, 0.2, 0.13], [0.0, 0.38, 0.03]]; 2],
        [
            [[0.6, 0.3, 0.12], [0.98, 0.335, 0.03]],
            [[0.58, 0.38, 0.11], [0.88, 0.38, 0.03]],
        ],
        0.72,
    )),
    nose: None,
    line: None,
    gape: [[0.56, 0.335, 0.01], [1.3, 0.34, 0.21]],
    lips: 0.06,
    throat: [0.7, 0.35],
};

static JAW: Side = Side {
    hinge: [0.12, 0.75],
    swing: [0.0, 0.0],
    jaws: None,
    pale: None,
    nose: None,
    line: Some([
        [[-0.32, 0.48], [0.0, 0.62], [0.32, 0.48]],
        [[0.02, 0.69], [0.2, 0.85], [1.25, 0.79]],
    ]),
    gape: [[0.12, 0.75, 0.03], [1.5, 0.81, 0.53]],
    lips: 0.16,
    throat: [0.5, 0.77],
};

/// Jaws closer together than this are shut.
const SHUT: f32 = 0.05;

fn side_of(mark: Mark) -> Option<&'static Side> {
    match mark {
        Mark::None => None,
        Mark::Beak => Some(&BEAK),
        Mark::Muzzle => Some(&SNOUT),
        Mark::Smile => Some(&JAW),
    }
}

impl Side {
    /// `end` once its jaw has swung by `angle`.
    fn swung(&self, [x, y, r]: End, angle: f32) -> End {
        let ([hx, hy], (s, c)) = (self.hinge, angle.sin_cos());
        let (a, b) = (x - hx, y - hy);
        [hx + a * c - b * s, hy + a * s + b * c, r]
    }
}

/// The head of a face in profile on the canvas, grown out of its body.
pub(crate) struct Profile {
    jaws: [Cone; 2],
    gape: Cone,
    lips: f32,
    /// Where words come from.
    pub throat: P,
}

impl Profile {
    /// The profile of a face with `mark` at `place`; none for a face without a mouth.
    pub fn new(mark: Mark, place: &MarkAt) -> Option<Profile> {
        let side = side_of(mark)?;
        let end = |e: End, angle: f32| {
            let [x, y, r] = side.swung(e, angle);
            let [x, y] = place.on_canvas([x, y]);
            [x, y, r * (place.stretch[0] * place.stretch[1]).sqrt()]
        };
        let swing = side.swing.map(|a| a * place.jaws);
        let jaws = side.jaws.map_or([Cone::NONE; 2], |jaws| {
            [0, 1].map(|i| Cone::new(end(jaws[i][0], swing[i]), end(jaws[i][1], swing[i])))
        });
        let gape = if place.jaws < SHUT {
            Cone::NONE
        } else {
            let [root, [x, y, r]] = side.gape;
            let tip = [x, y, lerp(root[2], r, place.jaws)];
            Cone::new(end(root, 0.0), end(tip, (swing[0] + swing[1]) * 0.5))
        };
        Some(Profile {
            jaws,
            gape,
            lips: side.lips,
            throat: place.on_canvas(side.throat),
        })
    }

    /// The distance to the head, from `body`, the distance to its body.
    #[inline]
    pub fn distance(&self, body: f32, x: f32, y: f32) -> f32 {
        let grown = self.jaws.iter().fold(body, |d, jaw| smin(d, jaw.distance(x, y), 0.12));
        -smin(-grown, self.gape.distance(x, y), self.lips)
    }
}

/// Adds the outline of a limb of uneven thickness to the path.
fn limb<S: RenderSink>(sink: &mut S, [ax, ay, ar]: End, [bx, by, br]: End) {
    let (dx, dy) = (bx - ax, by - ay);
    let long = dx.hypot(dy);
    if long <= (ar - br).abs() + 1e-4 {
        let [x, y, r] = if ar > br { [ax, ay, ar] } else { [bx, by, br] };
        sink.arc(x * UNIT, y * UNIT, r * UNIT, 0.0, TAU);
        return sink.close_path();
    }
    let (along, open) = (dy.atan2(dx), ((ar - br) / long).acos());
    let (s, c) = (along + open).sin_cos();
    sink.move_to((ax + ar * c) * UNIT, (ay + ar * s) * UNIT);
    sink.arc(ax * UNIT, ay * UNIT, ar * UNIT, along + open, along + TAU - open);
    let (s, c) = (along - open).sin_cos();
    sink.line_to((bx + br * c) * UNIT, (by + br * s) * UNIT);
    sink.arc(bx * UNIT, by * UNIT, br * UNIT, along - open, along + open);
    sink.close_path();
}

fn mix<const N: usize>(a: [f32; N], b: [f32; N], k: f32) -> [f32; N] {
    std::array::from_fn(|i| lerp(a[i], b[i], k))
}

/// Paints the skin and the shut mouth of a face `place.aside` of the way to its side.
pub(crate) fn paint_mouth<S: RenderSink>(sink: &mut S, mark: Mark, place: &MarkAt, color: &ColorDef) {
    let Some(side) = side_of(mark) else { return };
    sink.save();
    place.enter(sink);
    if let Some((front, aside, k)) = &side.pale {
        sink.fill_rgb(tint(color.body_rgb, *k));
        for i in 0..2 {
            let angle = side.swing[i] * place.jaws;
            let [a, b] = [0, 1].map(|end| {
                side.swung(mix(front[i][end], aside[i][end], place.aside), angle)
            });
            sink.begin_path();
            limb(sink, a, b);
            sink.fill();
        }
    }
    if let Some([front, aside]) = side.line.filter(|_| place.jaws < SHUT) {
        let [a, b, c] = [0, 1, 2].map(|i| mix(front[i], aside[i], place.aside).map(|v| v * UNIT));
        sink.stroke_rgb(color.eye_rgb);
        sink.line_round();
        sink.line_width(0.075 * UNIT);
        sink.begin_path();
        sink.move_to(a[0], a[1]);
        quadratic(sink, a, b, c);
        sink.stroke();
    }
    sink.restore();
}

/// Paints the nose, which stands out of the head at the tip of a snout.
pub(crate) fn paint_nose<S: RenderSink>(sink: &mut S, mark: Mark, place: &MarkAt, color: &ColorDef) {
    let Some((side, [front, aside])) = side_of(mark).and_then(|s| Some((s, s.nose?))) else {
        return;
    };
    let [x, y, rx, ry] = mix(front, aside, place.aside);
    let [x, y, _] = side.swung([x, y, 0.0], side.swing[0] * place.jaws);
    sink.save();
    place.enter(sink);
    sink.fill_rgb(color.eye_rgb);
    sink.begin_path();
    sink.ellipse(x * UNIT, y * UNIT, rx * UNIT, ry * UNIT, 0.0, 0.0, TAU);
    sink.close_path();
    sink.fill();
    sink.restore();
}

/// The shortest way from angle `a` to `b`, `k` of it.
pub(crate) fn turn_between(a: f32, b: f32, k: f32) -> f32 {
    a + ((b - a + PI).rem_euclid(TAU) - PI) * k
}

#[cfg(test)]
mod tests {
    use super::*;

    fn speaking(jaws: f32) -> MarkAt {
        MarkAt {
            at: [0.0, 0.0],
            turn: 0.0,
            stretch: [1.0, 1.0],
            mouth_open: false,
            aside: 1.0,
            jaws,
            looks: [0.0, 0.0],
        }
    }

    #[test]
    fn words_come_from_between_the_jaws_of_the_face() {
        for mark in [Mark::Beak, Mark::Muzzle, Mark::Smile] {
            let inside = |jaws: f32| {
                let head = Profile::new(mark, &speaking(jaws)).unwrap();
                let [x, y] = head.throat;
                head.distance(-0.3, x, y) < 0.0
            };
            assert!(inside(0.0), "{mark:?} is shut between words");
            assert!(!inside(1.0), "{mark:?} is open at a word");
        }
    }
}
