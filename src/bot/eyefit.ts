import { EXPRESSIONS, type BotExpression } from './expressions';
import { eyePoses } from './face';
import { radiusAtAngle, toPoints, type Point } from './shape';
import { SHAPES } from './skins';
import { STATES, type Pose, type StateDef, type StateId } from './states';

const R = 100;
const DERIVE_YAW = 5.5 + 1.6;
const DERIVE_PITCH = 4.2 + 1.3;
const DIRECTIONS = 36;
const DICHOTOMIE = 12;

interface Visage {
  gaze: Pose['gaze'];
  split: number;
  eyes: Pose['eyes'];
}

interface Empreinte {
  x: number;
  y: number;
  ax: number;
  ay: number;
  r: number;
  m: [number, number, number, number];
}

interface Epreuve {
  empreintes: Empreinte[];
  reference: Empreinte[];
  contour: Point[];
  calContour: Point[];
}

function empreintes(visage: Visage, sil: Pose['sil'], radii: number[]): Empreinte[] {
  const out: Empreinte[] = [];
  const poses = eyePoses(visage.gaze, R, visage.split);
  for (let i = 0; i < 2; i++) {
    const e = poses[i]!;
    if (e.depth <= 0.02) continue;
    const cfg = visage.eyes[i]!;
    const phi = ((cfg.tilt ?? 0) * Math.PI) / 180;
    const cp = Math.cos(phi);
    const sp = Math.sin(phi);
    const ax = e.a * cp + e.c * sp;
    const ay = e.b * cp + e.d * sp;
    const cx = -e.a * sp + e.c * cp;
    const cy = -e.b * sp + e.d * cp;

    const hw = Math.max(cfg.w * R, 0.01) / 2;
    const hh = Math.max(cfg.h * R, 0.01) / 2;
    const r = Math.min(hw, hh);
    const long = hh > hw;
    const demi = long ? hh - r : hw - r;
    const fit = radiusAtAngle(radii, Math.atan2(e.y, e.x) - sil.rot);
    out.push({
      x: e.x * fit,
      y: e.y * fit,
      ax: (long ? cx : ax) * demi,
      ay: (long ? cy : ay) * demi,
      r,
      m: [ax, ay, cx, cy],
    });
  }
  return out;
}

function approche(pts: Point[], x0: number, y0: number, x1: number, y1: number) {
  const sx = x1 - x0;
  const sy = y1 - y0;
  const len2 = sx * sx + sy * sy;
  let best = Infinity;
  let vx = 0;
  let vy = 0;
  for (let i = 0; i < pts.length; i++) {
    const p = pts[i]!;
    const q = pts[(i + 1) % pts.length]!;
    const ex = q.x - p.x;
    const ey = q.y - p.y;
    const eLen2 = ex * ex + ey * ey;
    for (const [qx, qy] of [
      [x0, y0],
      [x1, y1],
    ] as const) {
      const u = eLen2 > 1e-9 ? Math.max(0, Math.min(1, ((qx - p.x) * ex + (qy - p.y) * ey) / eLen2)) : 0;
      const dx = qx - (p.x + ex * u);
      const dy = qy - (p.y + ey * u);
      const d = Math.hypot(dx, dy);
      if (d < best) {
        best = d;
        vx = dx;
        vy = dy;
      }
    }
    if (len2 > 1e-9) {
      const u = Math.max(0, Math.min(1, ((p.x - x0) * sx + (p.y - y0) * sy) / len2));
      const dx = x0 + sx * u - p.x;
      const dy = y0 + sy * u - p.y;
      const d = Math.hypot(dx, dy);
      if (d < best) {
        best = d;
        vx = dx;
        vy = dy;
      }
    }
  }
  return { dist: best, vx, vy };
}

function dedans(pts: Point[], x: number, y: number): boolean {
  let inside = false;
  for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
    const a = pts[i]!;
    const b = pts[j]!;
    if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) {
      inside = !inside;
    }
  }
  return inside;
}

function pire(contour: Point[], emps: Empreinte[], tx: number, ty: number) {
  let best = Infinity;
  for (const e of emps) {
    const cx = e.x + tx;
    const cy = e.y + ty;
    const x0 = cx - e.ax;
    const y0 = cy - e.ay;
    const x1 = cx + e.ax;
    const y1 = cy + e.ay;
    const { dist, vx, vy } = approche(contour, x0, y0, x1, y1);
    const len = Math.hypot(vx, vy) || 1;
    const ux = vx / len;
    const uy = vy / len;
    const [a, b, c, d] = e.m;
    const rx = a * ux + b * uy;
    const ry = c * ux + d * uy;
    const rayon = e.r * Math.hypot(rx, ry);
    const signe = dedans(contour, x0, y0) && dedans(contour, x1, y1) ? 1 : -1;
    const m = signe * dist - rayon;
    if (m < best) best = m;
  }
  return { marge: best };
}

function resous(epreuves: Epreuve[]): { x: number; y: number } {
  if (!epreuves.length) return { x: 0, y: 0 };
  const marge = (tx: number, ty: number) => {
    let m = Infinity;
    for (const ep of epreuves) m = Math.min(m, pire(ep.contour, ep.empreintes, tx, ty).marge);
    return m;
  };

  let requis = Infinity;
  for (const ep of epreuves) {
    requis = Math.min(requis, pire(ep.calContour, ep.reference, 0, 0).marge);
  }
  let mx = 0;
  let my = 0;
  const emps = epreuves[0]!.empreintes;
  for (const e of emps) {
    mx -= e.x / emps.length;
    my -= e.y / emps.length;
  }
  const course = Math.max(0.35 * R, Math.hypot(mx, my) * 1.25);
  requis = Math.min(requis, marge(mx, my));

  const depart = marge(0, 0);
  if (depart >= requis && depart >= 0) return { x: 0, y: 0 };
  const cible = Math.max(requis, 0);

  let meilleurX = 0;
  let meilleurY = 0;
  let meilleureNorme = Infinity;
  let secoursX = 0;
  let secoursY = 0;
  let secours = depart;

  for (let d = 0; d < DIRECTIONS; d++) {
    const a = (d / DIRECTIONS) * Math.PI * 2;
    const ux = Math.cos(a);
    const uy = Math.sin(a);
    if (marge(ux * course, uy * course) < cible) {
      for (const k of [0.3, 0.6, 1]) {
        const m = marge(ux * course * k, uy * course * k);
        if (m > secours) {
          secours = m;
          secoursX = ux * course * k;
          secoursY = uy * course * k;
        }
      }
      continue;
    }
    let bas = 0;
    let haut = course;
    for (let i = 0; i < DICHOTOMIE; i++) {
      const mid = (bas + haut) / 2;
      if (marge(ux * mid, uy * mid) >= cible) haut = mid;
      else bas = mid;
    }
    if (haut < meilleureNorme) {
      meilleureNorme = haut;
      meilleurX = ux * haut;
      meilleurY = uy * haut;
    }
  }

  const x = meilleureNorme === Infinity ? secoursX : meilleurX;
  const y = meilleureNorme === Infinity ? secoursY : meilleurY;
  return { x: +(x / R).toFixed(6), y: +(y / R).toFixed(6) };
}

function decalagePour(def: StateDef, radii: number[], expr: BotExpression | null) {
  const pose = def.pose(0);
  const contour = toPoints({ ...pose.sil, radii }, R);
  const calContour = toPoints(pose.sil, R);
  const v: Visage =
    def.baseFace && expr
      ? { gaze: expr.gaze, split: expr.split, eyes: expr.eyes }
      : { gaze: pose.gaze, split: pose.split, eyes: pose.eyes };
  const epreuves: Epreuve[] = [];
  for (const dy of [-DERIVE_YAW, DERIVE_YAW]) {
    for (const dp of [-DERIVE_PITCH, DERIVE_PITCH]) {
      const c: Visage = {
        ...v,
        gaze: { yaw: v.gaze.yaw + dy, pitch: v.gaze.pitch + dp, roll: v.gaze.roll },
      };
      epreuves.push({
        empreintes: empreintes(c, pose.sil, radii),
        reference: empreintes(c, pose.sil, pose.sil.radii),
        contour,
        calContour,
      });
    }
  }
  return resous(epreuves);
}

const NUL = { x: 0, y: 0 } as const;
const clef = (state: StateId, expr: string | null) => `${state}|${expr ?? ''}`;

const DECALAGES = new Map(
  SHAPES.map((forme) => {
    const par = new Map<string, { x: number; y: number }>();
    for (const def of STATES) {
      if (!def.baseBody) continue;
      const expressions = def.baseFace ? [null, ...EXPRESSIONS] : [null];
      for (const expr of expressions) {
        par.set(clef(def.id, expr?.id ?? null), decalagePour(def, forme.radii, expr));
      }
    }
    return [forme.radii, par] as const;
  })
);

export function decalageDesYeux(
  radii: number[] | null,
  state: StateId,
  expr: string | null
): { x: number; y: number } {
  if (!radii) return NUL;
  const par = DECALAGES.get(radii);
  if (!par) return NUL;
  return par.get(clef(state, expr)) ?? par.get(clef(state, null)) ?? NUL;
}
