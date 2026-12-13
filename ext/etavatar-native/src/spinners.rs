//! Zero-allocation spinner patterns (exact port of `spinners.ts`).

use std::f64::consts::PI;

use crate::data::SpinnerPattern;
use crate::math::{Vec2, clamp};

pub const SPINNER_PAUSE_SECONDS: f64 = 1.5;
const UNIT: f64 = 114.2705;
const PENCIL_PERIOD: f64 = 2.5;
const PENCIL_WRITES: f64 = 0.68;
pub const INK_STEPS: usize = 48;
pub const MAX_SPINNER_MARKS: usize = 16;

#[inline(always)]
fn units(len: f64) -> f64 {
    len / UNIT
}

#[inline(always)]
fn out_ease(v: f64) -> f64 {
    1.0 - (1.0 - v).powi(3)
}

#[inline(always)]
fn back_ease(v: f64) -> f64 {
    1.0 + 2.70158 * (v - 1.0).powi(3) + 1.70158 * (v - 1.0).powi(2)
}

#[inline(always)]
fn fract(v: f64) -> f64 {
    v - v.floor()
}

#[inline(always)]
fn smoothstep(v: f64) -> f64 {
    let c = clamp(v, 0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

#[inline(always)]
fn in_out(v: f64) -> f64 {
    if v < 0.5 {
        4.0 * v * v * v
    } else {
        1.0 - (-2.0 * v + 2.0).powi(3) * 0.5
    }
}

#[inline(always)]
fn random_of(index: i32) -> f64 {
    let seed = index.wrapping_add(1831565813);
    let mut v = (seed ^ ((seed as u32) >> 15) as i32).wrapping_mul(seed | 1);
    v ^= v.wrapping_add((v ^ ((v as u32) >> 7) as i32).wrapping_mul(v | 61));
    (((v ^ ((v as u32) >> 14) as i32) as u32) as f64) / 4294967296.0
}

#[inline(always)]
pub fn spinner_shot_seconds(p: SpinnerPattern) -> Option<f64> {
    match p {
        SpinnerPattern::Progress => Some(2.5),
        SpinnerPattern::Gather => Some(2.0),
        _ => None,
    }
}

#[inline(always)]
fn core_radius(p: SpinnerPattern) -> f64 {
    match p {
        SpinnerPattern::Dots => 22.0,
        SpinnerPattern::Orbit
        | SpinnerPattern::Radar
        | SpinnerPattern::Progress
        | SpinnerPattern::Gather => 19.0,
        SpinnerPattern::Wave => 16.0,
        SpinnerPattern::Send | SpinnerPattern::Receive | SpinnerPattern::Dock => 20.0,
        SpinnerPattern::Ball => 18.0,
        SpinnerPattern::Pencil => 17.0,
        SpinnerPattern::Bang | SpinnerPattern::Standby => 13.0,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpinnerCore {
    pub radius: f64,
    pub x: f64,
    pub y: f64,
    pub turn: f64,
    pub opacity: f64,
    pub drop: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum SpinnerMark {
    None,
    Disc {
        x: f64,
        y: f64,
        radius: f64,
        opacity: f64,
    },
    Ring {
        x: f64,
        y: f64,
        radius: f64,
        width: f64,
        opacity: f64,
        share: f64, // >= 1.0 means full ring
    },
    Line {
        points: [Vec2; INK_STEPS + 1],
        len: usize,
        width: f64,
        opacity: f64,
    },
    Bar {
        x: f64,
        y: f64,
        top: f64,
        bottom: f64,
        height: f64,
        turn: f64,
        about: Vec2,
        scale: f64,
        opacity: f64,
    },
}

pub struct SpinnerDrawing {
    pub core: SpinnerCore,
    pub marks: [SpinnerMark; MAX_SPINNER_MARKS],
    pub mark_count: usize,
}

impl SpinnerDrawing {
    #[inline(always)]
    fn push(&mut self, mark: SpinnerMark) {
        if self.mark_count < MAX_SPINNER_MARKS {
            self.marks[self.mark_count] = mark;
            self.mark_count += 1;
        }
    }

    #[inline(always)]
    fn push_disc(&mut self, x: f64, y: f64, radius: f64, opacity: f64) {
        if opacity > 0.004 && radius > 0.0 {
            self.push(SpinnerMark::Disc {
                x: units(x),
                y: units(y),
                radius: units(radius),
                opacity,
            });
        }
    }

    #[inline(always)]
    fn push_ring(&mut self, radius: f64, width: f64, opacity: f64, share: f64) {
        if opacity > 0.004 && width > 0.0 {
            self.push(SpinnerMark::Ring {
                x: 0.0,
                y: 0.0,
                radius: units(radius),
                width: units(width),
                opacity,
                share,
            });
        }
    }
}

#[inline(always)]
fn writing_at(share: f64) -> (f64, f64, f64) {
    let wiggle = 3.2
        * (24.0 * share).sin()
        * clamp(share / 0.08, 0.0, 1.0)
        * clamp((1.0 - share) / 0.08, 0.0, 1.0);
    (-54.0 + 118.0 * smoothstep(share), 26.0, wiggle)
}

pub fn draw_spinner(pattern: SpinnerPattern, weight: f64, time: f64, shot: f64) -> SpinnerDrawing {
    let mut d = SpinnerDrawing {
        core: SpinnerCore {
            radius: units(core_radius(pattern)),
            x: 0.0,
            y: 0.0,
            turn: 0.0,
            opacity: 1.0,
            drop: false,
        },
        marks: [SpinnerMark::None; MAX_SPINNER_MARKS],
        mark_count: 0,
    };
    let shown = out_ease(weight);

    match pattern {
        SpinnerPattern::Dots => {
            let phase = fract(time / 1.4 + 0.119);
            let swell_of = |slot: f64| {
                let apart = (phase - slot / 3.0).abs();
                let m = apart.min(1.0 - apart);
                (-(m * m) / 0.045).exp()
            };
            let sides = [
                (-1.0, 0.0, weight),
                (1.0, 2.0, clamp((weight - 0.12) / 0.88, 0.0, 1.0)),
            ];
            for (side, slot, arrived) in sides {
                let sw = swell_of(slot);
                d.push_disc(
                    side * 62.0 * back_ease(arrived),
                    -9.0 * sw * weight,
                    22.0 * out_ease(arrived) * (0.84 + 0.22 * sw) * 1.02,
                    out_ease(arrived) * (0.5 + 0.5 * sw),
                );
            }
            let sw = swell_of(1.0);
            d.core.radius *= 1.0 + (0.84 + 0.22 * sw - 1.0) * weight;
            d.core.y = units(-9.0 * sw * weight) * weight;
            d.core.opacity = 1.0 + (0.5 + 0.5 * sw - 1.0) * weight;
        }
        SpinnerPattern::Orbit => {
            let reach = 52.0 * back_ease(weight);
            for i in 0..5 {
                let angle = 1.7 * time + (i as f64) * (2.0 * PI / 5.0);
                let near = angle.cos();
                d.push_disc(
                    reach * angle.sin(),
                    -0.42 * reach * near,
                    (12.0 * (0.5 + 0.5 * clamp(near, 0.0, 1.0)) * shown).max(0.3),
                    clamp((near + 0.4) / 0.6, 0.18, 1.0) * shown,
                );
            }
        }
        SpinnerPattern::Radar => {
            for i in 0..3 {
                let spread = fract(time / 1.3 + (i as f64) / 3.0);
                d.push_ring(
                    19.0 + (104.0 - 19.0) * spread,
                    3.4 * (1.0 - 0.55 * spread),
                    shown * (1.0 - spread) * 0.9,
                    1.0,
                );
            }
        }
        SpinnerPattern::Progress => {
            let radius = 62.0 * back_ease(weight);
            d.push_ring(radius, 5.0, 0.16 * shown, 1.0);
            d.push_ring(radius, 5.0, shown, clamp(shot / 2.5 / 0.85, 0.0, 1.0));
        }
        SpinnerPattern::Gather => {
            for i in 0..5 {
                let arrived = clamp((shot / 2.0 - (i as f64) * 0.09) / 0.62, 0.0, 1.0);
                if arrived >= 1.0 {
                    continue;
                }
                let eased = out_ease(arrived);
                let angle = 2.4 * (i as f64) + 2.2 * arrived;
                let dist = 96.0 * (1.0 - eased);
                d.push_disc(
                    dist * angle.cos(),
                    0.8 * dist * angle.sin(),
                    9.0 * (0.5 + 0.5 * eased) * shown,
                    shown * clamp(5.0 * arrived, 0.0, 1.0) * (1.0 - 0.25 * eased),
                );
            }
        }
        SpinnerPattern::Wave => {
            let ms = 1000.0 * time;
            for slot in [-2.0f64, -1.0, 1.0, 2.0] {
                let far = slot.abs();
                let arrived = clamp((weight - 0.1 * far) / (1.0 - 0.1 * far), 0.0, 1.0);
                let level = (0.42
                    + 0.29 * (0.0021 * ms).sin() * (0.0034 * ms).sin()
                    + 0.29 * (0.0013 * ms + 1.7).sin())
                    * (0.55 + 0.45 * (0.012 * ms - 1.05 * far).sin());
                d.push_disc(
                    44.0 * slot * back_ease(arrived),
                    -6.0 * clamp(level, 0.0, 1.0) * arrived,
                    (7.0 + 9.0 * clamp(level, 0.08, 1.0)) * out_ease(arrived),
                    arrived,
                );
            }
        }
        SpinnerPattern::Send => {
            let cycle = fract(time / 1.5);
            let flight = |delay: f64| {
                let s = clamp((cycle - 0.18 - delay) / 0.55, 0.0, 1.0);
                s * s * (0.4 + 0.6 * s)
            };
            let packet = flight(0.0);
            d.push_disc(
                0.74 * 108.0 * packet,
                -0.62 * 108.0 * packet,
                10.0 * (1.0 - 0.55 * packet) * shown,
                shown * (1.0 - packet * packet),
            );
            let streak = flight(0.26);
            if cycle > 0.44 {
                d.push_disc(
                    0.74 * 108.0 * streak,
                    -0.62 * 108.0 * streak,
                    5.0 * (1.0 - 0.6 * streak),
                    0.3 * shown * (1.0 - streak),
                );
            }
            let launched = clamp((cycle - 0.18) / 0.3, 0.0, 1.0);
            if cycle > 0.18 {
                d.push_ring(
                    20.0 + 34.0 * out_ease(launched),
                    2.8 * (1.0 - launched),
                    0.8 * shown * (1.0 - launched),
                    1.0,
                );
            }
            if cycle < 0.18 {
                d.core.radius *= 1.0 - 0.06 * (PI * cycle / 0.18).sin() * weight;
            } else if cycle < 0.42 {
                d.core.radius *= 1.0 + 0.05 * (PI * (cycle - 0.18) / 0.24).sin() * weight;
            }
        }
        SpinnerPattern::Receive => {
            let turn = time / 1.7;
            let cycle = fract(turn);
            let angle = -1.25 * PI + random_of(turn.floor() as i32) * 1.5 * PI;
            let coming = clamp(cycle / 0.6, 0.0, 1.0);
            let eased = out_ease(coming);
            let dist = 108.0 * (1.0 - eased);
            let bow = 18.0 * (PI * coming).sin() * (1.0 - 0.7 * eased);
            d.push_disc(
                angle.cos() * dist - angle.sin() * bow,
                angle.sin() * dist + angle.cos() * bow,
                3.5 + 6.5 * eased,
                shown * clamp(3.5 * coming, 0.0, 1.0) * (0.3 + 0.7 * eased),
            );
            let taken = clamp((cycle - 0.58) / 0.32, 0.0, 1.0);
            if cycle > 0.58 {
                d.push_ring(
                    20.0 + 26.0 * out_ease(taken),
                    2.8 * (1.0 - taken),
                    0.8 * shown * (1.0 - taken),
                    1.0,
                );
            }
            d.core.radius *=
                1.0 + 0.11 * (PI * clamp((cycle - 0.58) / 0.34, 0.0, 1.0)).sin() * weight;
        }
        SpinnerPattern::Dock => {
            for i in 0..2 {
                let fi = i as f64;
                let arrived = clamp((time - (0.2 + 1.3 * fi)) / 0.9, 0.0, 1.0);
                let eased = out_ease(arrived);
                let fx = -120.0 + 30.0 * fi;
                let fy = 95.0;
                let tx = 42.0 * (1.1 * time + fi * PI).sin();
                let ty = 21.0 * (1.1 * time + fi * PI).cos() + 2.0 * (3.0 * time + fi).sin();
                d.push_disc(
                    fx + (tx - fx) * eased,
                    fy + (ty - fy) * eased,
                    (7.0 + 3.0 * eased) * shown,
                    shown * clamp(4.0 * arrived, 0.0, 1.0),
                );
            }
        }
        SpinnerPattern::Ball => {
            let fall = 0.2719;
            let height = if time < fall {
                541.1 * time * time
            } else {
                let f = fract((time - fall) / 0.62);
                40.0 - 208.0 * f * (1.0 - f)
            };
            d.core.y = units(height) * weight;
        }
        SpinnerPattern::Pencil => {
            let phase = fract(time / PENCIL_PERIOD);
            let sway = (0.6 * time).sin();
            let (x, y, wiggle, turn, ink_from, ink_to) = if phase < PENCIL_WRITES {
                let share = phase / PENCIL_WRITES;
                let (wx, wy, ww) = writing_at(share);
                (wx, wy, ww, 17.0 + sway, 0.0, share)
            } else {
                let share = in_out((phase - PENCIL_WRITES) / (1.0 - PENCIL_WRITES));
                let ix = 64.0 - 118.0 * share;
                let iy = 26.0 - 20.0 * (PI * share).sin();
                let it = 17.0 - 2.0 * (PI * share).sin() + sway;
                let ifr = clamp(((phase - PENCIL_WRITES) * PENCIL_PERIOD * 120.0) / 64.0, 0.0, 1.0);
                (ix, iy, 0.0, it, ifr, 1.0)
            };
            d.core.drop = true;
            d.core.x = units(x) * weight;
            d.core.y = units(y + 0.5 * wiggle) * weight;
            d.core.turn = turn * weight;
            let ink = clamp(1.2 * weight, 0.0, 1.0);
            if ink_to > ink_from && ink > 0.004 {
                let mut pts = [[0.0; 2]; INK_STEPS + 1];
                for step in 0..=INK_STEPS {
                    let share = ink_from + ((ink_to - ink_from) * (step as f64)) / (INK_STEPS as f64);
                    let (ix, iy, iw) = writing_at(share);
                    pts[step] = [units(ix), units(iy + iw + 19.0)];
                }
                d.push(SpinnerMark::Line {
                    points: pts,
                    len: INK_STEPS + 1,
                    width: units(6.0),
                    opacity: ink,
                });
            }
            let along = ((turn - 90.0) * PI) / 180.0;
            let shaft = clamp(1.6 * weight - 0.3, 0.0, 1.0);
            if shaft > 0.004 {
                let bx = d.core.x + units(68.0 * along.cos()) * weight;
                let by = d.core.y + units(68.0 * along.sin()) * weight;
                d.push(SpinnerMark::Bar {
                    x: bx,
                    y: by,
                    top: units(30.0),
                    bottom: units(30.0),
                    height: units(88.0),
                    turn: turn * weight,
                    about: [bx, by],
                    scale: shown,
                    opacity: shaft,
                });
            }
        }
        SpinnerPattern::Bang => {
            let since = time % 2.2;
            let shake = (-5.5 * since).exp();
            d.core.y = units(58.0) * weight;
            d.core.radius *= 1.0 + 0.04 * shake * weight;
            let op = clamp(1.5 * weight - 0.2, 0.0, 1.0);
            if op > 0.004 {
                d.push(SpinnerMark::Bar {
                    x: 0.0,
                    y: -units(22.0 + 70.0 * (1.0 - out_ease(clamp(1.1 * weight, 0.0, 1.0)))),
                    top: units(30.0),
                    bottom: units(17.0),
                    height: units(96.0),
                    turn: 2.2 * (42.0 * time).sin() * shake,
                    about: [0.0, -units(74.0)],
                    scale: clamp(1.2 * weight, 0.0, 1.0),
                    opacity: op,
                });
            }
        }
        SpinnerPattern::Standby => {
            let breath = 0.5 + 0.5 * (1.6 * time).sin();
            d.push_disc(0.0, 0.0, 26.0 + 7.0 * breath, shown * (0.06 + 0.1 * breath));
            d.core.opacity = 1.0 - (0.28 + 0.2 * (1.6 * time).sin()) * weight;
        }
    }

    d
}
