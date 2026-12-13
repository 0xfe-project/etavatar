#!/usr/bin/env bun
/**
 * Writes `ext/etavatar-native/src/shapes.rs`: the outline of every silhouette in
 * `src/avatar/shapes.ts`, as one static table in `.rodata`.
 *
 * Every silhouette is star-shaped about its centre and stored the same way: its radius at
 * `SHAPE_SAMPLES` evenly spaced angles, from the +x axis towards +y (down, as on a canvas), in units
 * of the body radius. Sharing one form lets any silhouette turn into any other point by point, and
 * lets the outline motions of the thinking, searching and waiting states warp any of them alike.
 *
 * Run with `bun scripts/generate-shape-data.ts` after changing a silhouette below.
 */

import { SHAPES, type ShapeId } from '../src/avatar/shapes.ts';

const SHAPE_SAMPLES = 128;
const TAU = Math.PI * 2;
const ANGLES = Array.from({ length: SHAPE_SAMPLES }, (_, i) => (i / SHAPE_SAMPLES) * TAU);

interface Point {
  x: number;
  y: number;
}

interface Circle extends Point {
  r: number;
}

function normalize(radii: number[], max = 1): number[] {
  const peak = Math.max(...radii);
  return radii.map((r) => (r * max) / peak);
}

/** The far crossing of each ray with a union of circles. */
function unionOfCircles(circles: Circle[]): number[] {
  return ANGLES.map((a) => {
    const dx = Math.cos(a);
    const dy = Math.sin(a);
    let best = 0;
    for (const c of circles) {
      const b = dx * c.x + dy * c.y;
      const disc = b * b - (c.x * c.x + c.y * c.y - c.r * c.r);
      if (disc >= 0) best = Math.max(best, b + Math.sqrt(disc));
    }
    return best;
  });
}

/** The far crossing of each ray with a closed polygon. */
function fromPolygon(poly: Point[]): number[] {
  return ANGLES.map((a) => {
    const dx = Math.cos(a);
    const dy = Math.sin(a);
    let best = 0;
    for (let i = 0; i < poly.length; i++) {
      const p = poly[i]!;
      const q = poly[(i + 1) % poly.length]!;
      const ex = q.x - p.x;
      const ey = q.y - p.y;
      const den = dx * ey - dy * ex;
      if (Math.abs(den) < 1e-9) continue;
      const t = (p.x * ey - p.y * ex) / den;
      const u = (p.x * dy - p.y * dx) / den;
      if (t > best && u >= 0 && u <= 1) best = t;
    }
    return best;
  });
}

/** The convex hull of two circles, as a polygon. */
function hullOfCircles(a: Circle, b: Circle, steps = 96): Point[] {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const dist = Math.hypot(dx, dy) || 1e-6;
  const base = Math.atan2(dy, dx);
  const spread = Math.acos(Math.max(-1, Math.min(1, (a.r - b.r) / dist)));
  const pts: Point[] = [];
  for (let i = 0; i <= steps / 2; i++) {
    const t = base + spread + ((TAU - 2 * spread) * i) / (steps / 2);
    pts.push({ x: a.x + Math.cos(t) * a.r, y: a.y + Math.sin(t) * a.r });
  }
  for (let i = 0; i <= steps / 2; i++) {
    const t = base - spread + (2 * spread * i) / (steps / 2);
    pts.push({ x: b.x + Math.cos(t) * b.r, y: b.y + Math.sin(t) * b.r });
  }
  return pts;
}

function superellipse(n: number): number[] {
  return ANGLES.map((a) => (Math.abs(Math.cos(a)) ** n + Math.abs(Math.sin(a)) ** n) ** (-1 / n));
}

/** A superellipse of exponent `n`, half-axes `sx` and `sy`, centred at (`cx`, `cy`). */
function superellipseAt(n: number, cx: number, cy: number, sx: number, sy: number): number[] {
  return fromPolygon(
    Array.from({ length: 160 }, (_, i) => {
      const t = (i / 160) * TAU;
      const c = Math.cos(t);
      const s = Math.sin(t);
      return {
        x: cx + sx * Math.sign(c) * Math.abs(c) ** (2 / n),
        y: cy + sy * Math.sign(s) * Math.abs(s) ** (2 / n),
      };
    })
  );
}

/** A regular polygon of circumradius `radius`, its corners rounded by `rc`, a vertex at `rotationDeg`. */
function roundedPolygon(sides: number, radius: number, rc: number, rotationDeg: number): number[] {
  const rot = (rotationDeg * Math.PI) / 180;
  const verts = Array.from({ length: sides }, (_, i) => {
    const a = rot + (i / sides) * TAU;
    return { x: Math.cos(a) * (radius - rc), y: Math.sin(a) * (radius - rc) };
  });
  const normal = (p: Point, q: Point) => Math.atan2(-(q.x - p.x), q.y - p.y);
  const out: Point[] = [];
  for (let i = 0; i < sides; i++) {
    const prev = verts[(i - 1 + sides) % sides]!;
    const cur = verts[i]!;
    const next = verts[(i + 1) % sides]!;
    const a0 = normal(prev, cur);
    let d = normal(cur, next) - a0;
    while (d > Math.PI) d -= TAU;
    while (d < -Math.PI) d += TAU;
    for (let k = 0; k <= 10; k++) {
      const a = a0 + (d * k) / 10;
      out.push({ x: cur.x + Math.cos(a) * rc, y: cur.y + Math.sin(a) * rc });
    }
  }
  return fromPolygon(out);
}

const union = (...profiles: number[][]) =>
  ANGLES.map((_, i) => Math.max(...profiles.map((r) => r[i]!)));

const OUTLINES: Record<ShapeId, () => number[]> = {
  claude: () =>
    normalize(
      unionOfCircles([
        { x: 0, y: 0, r: 0.78 },
        ...Array.from({ length: 8 }, (_, k) => {
          const a = ((k + 0.5) / 8) * TAU;
          return { x: Math.cos(a) * 0.8, y: Math.sin(a) * 0.8, r: 0.24 };
        }),
      ]),
      1.06
    ),
  circle: () =>
    ANGLES.map(() => 1),
  pebble: () =>
    normalize(
      ANGLES.map((a) => 1 + 0.075 * Math.cos(2 * a + 0.5) + 0.035 * Math.cos(3 * a + 2.1)),
      1.02
    ),
  squircle: () =>
    normalize(superellipse(4.2), 1.14),
  capsule: () =>
    fromPolygon(hullOfCircles({ x: -0.42, y: 0, r: 0.62 }, { x: 0.42, y: 0, r: 0.62 })),
  triangle: () =>
    roundedPolygon(3, 1.12, 0.34, -90),
  hexagon: () =>
    roundedPolygon(6, 1.04, 0.26, 0),
  cloud: () =>
    normalize(
      unionOfCircles([
        { x: -0.44, y: 0.2, r: 0.54 },
        { x: 0.46, y: 0.2, r: 0.5 },
        { x: 0.02, y: 0.3, r: 0.6 },
        { x: -0.24, y: -0.3, r: 0.48 },
        { x: 0.3, y: -0.24, r: 0.44 },
      ]),
      1.02
    ),
  droplet: () =>
    normalize(
      fromPolygon(hullOfCircles({ x: 0, y: 0.28, r: 0.66 }, { x: 0, y: -0.96, r: 0.05 })),
      1.04
    ),
  bear: () =>
    normalize(
      union(
        superellipseAt(3.4, 0, 0.12, 0.92, 0.8),
        unionOfCircles([
          { x: -0.6, y: -0.6, r: 0.27 },
          { x: 0.6, y: -0.6, r: 0.27 },
        ])
      ),
      1.06
    ),
  ghost: () =>
    normalize(
      ANGLES.map((a) => {
        const s = Math.sin(a);
        return s > 0 ? 1 + 0.18 * s + 0.07 * s * Math.cos(a * 8) : 1;
      }),
      1.1
    ),
  bean: () =>
    normalize(
      ANGLES.map((a) => 1 + 0.22 * Math.cos(2 * a) - 0.16 * Math.max(0, Math.sin(a)) ** 3),
      1.08
    ),
  flower: () =>
    normalize(
      unionOfCircles([
        { x: 0, y: 0, r: 0.5 },
        ...Array.from({ length: 5 }, (_, k) => {
          const a = (k / 5) * TAU - Math.PI / 2;
          return { x: Math.cos(a) * 0.52, y: Math.sin(a) * 0.52, r: 0.44 };
        }),
      ]),
      1.08
    ),
  diamond: () =>
    normalize(roundedPolygon(4, 1.12, 0.3, -90), 1.12),
  leaf: () =>
    normalize(
      fromPolygon(
        Array.from({ length: 120 }, (_, i) => {
          const t = (i / 120) * TAU;
          const x = 0.62 * Math.sin(t) * Math.abs(Math.sin(t)) ** 0.15;
          const y = -Math.cos(t);
          return { x: x * Math.cos(0.5) - y * Math.sin(0.5), y: x * Math.sin(0.5) + y * Math.cos(0.5) };
        })
      ),
      1.12
    ),
  onigiri: () =>
    normalize(roundedPolygon(3, 1.08, 0.6, -90), 1.04),
};

const f = (v: number) => {
  const s = v.toFixed(5);
  return s.includes('.') ? s : `${s}.0`;
};

const out: string[] = [
  '//! Generated by `scripts/generate-shape-data.ts` from `src/avatar/shapes.ts`. Do not edit.',
  '//!',
  '//! Flat silhouettes: each is its radius at `SHAPE_SAMPLES` evenly spaced angles, from the +x axis',
  '//! towards +y (down), in units of the body radius.',
  '',
  `pub const SHAPE_SAMPLES: usize = ${SHAPE_SAMPLES};`,
  '',
  'pub struct ShapeDef {',
  "    pub id: &'static str,",
  '    pub radii: [f32; SHAPE_SAMPLES],',
  '}',
  '',
  `pub static SHAPES: [ShapeDef; ${SHAPES.length}] = [`,
];

for (const shape of SHAPES) {
  const radii = OUTLINES[shape.id]();
  out.push('    ShapeDef {');
  out.push(`        id: "${shape.id}",`);
  out.push(`        radii: [${radii.map(f).join(', ')}],`);
  out.push('    },');
}

out.push('];');
out.push('');
out.push('/// The index of the silhouette called `id`, or of the first one.');
out.push('pub fn shape_index(id: &str) -> usize {');
out.push('    SHAPES.iter().position(|s| s.id == id).unwrap_or(0)');
out.push('}');

await Bun.write('ext/etavatar-native/src/shapes.rs', out.join('\n') + '\n');
console.log(`Generated ext/etavatar-native/src/shapes.rs (${SHAPES.length} shapes × ${SHAPE_SAMPLES} radii)`);
