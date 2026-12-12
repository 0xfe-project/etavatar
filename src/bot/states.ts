import type { ExpressionId } from './expressions';
import { EYE_H, EYE_SPLIT, EYE_W, REST_GAZE, type HeadGaze } from './face';
import { TAU, clamp, easings } from './math';
import {
  circle,
  hullOfCircles,
  profileFromPolygon,
  type Point,
  type Silhouette,
} from './shape';

export interface EyeCfg {
  w: number;
  h: number;
  open: number;
  tilt?: number;
}

export interface DotRender {
  x: number;
  y: number;
  r: number;
  opacity: number;
  poly?: Point[];
  rot?: number;
}

export interface Pose {
  sil: Silhouette;
  offX: number;
  offY: number;
  gaze: HeadGaze;
  split: number;
  eyes: [EyeCfg, EyeCfg];
  eyeAlpha: number;
  bodyAlpha: number;
  dots: DotRender[];
}

const pair = (w: number, h: number): [EyeCfg, EyeCfg] => [
  { w, h, open: 1 },
  { w, h, open: 1 },
];

function base(over: Partial<Pose> = {}): Pose {
  return {
    sil: circle(1),
    offX: 0,
    offY: 0,
    gaze: { ...REST_GAZE },
    split: EYE_SPLIT,
    eyes: pair(EYE_W, EYE_H),
    eyeAlpha: 1,
    bodyAlpha: 1,
    dots: [],
    ...over,
  };
}

const BAR_ITALIC = profileFromPolygon(
  hullOfCircles(0, -0.2535, 0.1345, 0, 0.2535, 0.1345),
  0,
  0
);

const TEAR_POLY = hullOfCircles(0, 0, 0.118, 0, 0.172, 0.012, 40);

const barItalic = (pose: Partial<Silhouette> = {}): Silhouette => ({
  radii: [...BAR_ITALIC],
  rot: 0,
  cx: 0,
  cy: 0,
  sx: 1,
  sy: 1,
  ...pose,
});

export type StateId = 'idle' | 'wink' | 'wide' | 'alert';

export interface StateDef {
  id: StateId;
  duration: number;
  morph: number;
  blinkIn: boolean;
  baseBody: boolean;
  baseFace: boolean;
  pose(local: number): Pose;
}

export const STATES: StateDef[] = [
  {
    id: 'idle',
    duration: 2.6,
    morph: 0.45,
    blinkIn: false,
    baseFace: true,
    baseBody: true,
    pose: () => base(),
  },
  {
    id: 'wink',
    duration: 1.9,
    morph: 0.3,
    blinkIn: true,
    baseFace: false,
    baseBody: true,
    pose: () =>
      base({
        gaze: { yaw: -5.37, pitch: 4.55, roll: 6.7 },
        split: 16.25,
        eyes: [
          { w: 0.236, h: 0.464, open: 1 },
          { w: 0.447, h: 0.089, open: 1 },
        ],
      }),
  },
  {
    id: 'wide',
    duration: 2.0,
    morph: 0.5,
    blinkIn: true,
    baseFace: false,
    baseBody: true,
    pose: () =>
      base({
        gaze: { yaw: 6.92, pitch: -16, roll: 9 },
        split: 18.43,
        eyes: pair(0.356, 0.72),
      }),
  },
  {
    id: 'alert',
    duration: 2.4,
    morph: 0.45,
    blinkIn: false,
    baseFace: false,
    baseBody: false,
    pose: (t) => {
      const p = clamp(t / 1.5);
      const travel = easings.easeInOutCubic(p) * 0.52 - 0.14;
      const back = t > 1.6 ? clamp((t - 1.6) / 0.4) : 0;
      const x = travel * (1 - back) + 0.04 * back;
      const buzz = Math.sin(t * 2.5 * TAU) * 0.008;
      const tilt = (17.7 * Math.PI) / 180;
      return base({
        sil: barItalic({ rot: tilt, cx: x, cy: -0.325 - buzz }),
        eyeAlpha: 0,
        dots: [
          {
            x: x - Math.sin(tilt) * 0.58,
            y: -0.325 + Math.cos(tilt) * 0.58 + buzz * 2.8,
            r: 0.118,
            poly: TEAR_POLY,
            rot: tilt,
            opacity: 1,
          },
        ],
      });
    },
  },
];

export const STATE_BY_ID = new Map<StateId, StateDef>(STATES.map((s) => [s.id, s]));

export type SessionStateId = 'idle' | 'thinking' | 'tool_call' | 'tool_success' | 'tool_error';

export interface MoodClip {
  id: string;
  label: string;
  state: StateId;
  expression: ExpressionId;
  duration: number;
}

export interface SessionStateSpec {
  id: SessionStateId;
  label: string;
  clips: MoodClip[];
}

export const SESSION_STATES: SessionStateSpec[] = [
  {
    id: 'idle',
    label: '平时',
    clips: [
      { id: 'neutre', label: '平静', state: 'idle', expression: 'neutre', duration: 3.2 },
      { id: 'somnolent', label: '困倦', state: 'idle', expression: 'somnolent', duration: 2.8 },
    ],
  },
  {
    id: 'thinking',
    label: '思考中',
    clips: [
      { id: 'wink', label: '眨眼', state: 'wink', expression: 'neutre', duration: 1.9 },
      { id: 'attentif', label: '专注', state: 'idle', expression: 'attentif', duration: 2.4 },
      { id: 'mefiant', label: '怀疑', state: 'idle', expression: 'mefiant', duration: 2.2 },
      { id: 'confus', label: '困惑', state: 'idle', expression: 'confus', duration: 2.2 },
    ],
  },
  {
    id: 'tool_call',
    label: '工具调用',
    clips: [
      { id: 'wide', label: '睁大眼睛', state: 'wide', expression: 'neutre', duration: 2.1 },
      { id: 'curieux', label: '好奇', state: 'idle', expression: 'curieux', duration: 2.3 },
    ],
  },
  {
    id: 'tool_success',
    label: '调用成功',
    clips: [
      { id: 'heureux', label: '开心', state: 'idle', expression: 'heureux', duration: 2.4 },
      { id: 'hilare', label: '大笑', state: 'idle', expression: 'hilare', duration: 2.2 },
    ],
  },
  {
    id: 'tool_error',
    label: '调用失败',
    clips: [
      { id: 'alert', label: '感叹号', state: 'alert', expression: 'neutre', duration: 2.4 },
      { id: 'colere', label: '生气', state: 'idle', expression: 'colere', duration: 2.2 },
    ],
  },
];

export const SESSION_STATE_BY_ID = new Map<SessionStateId, SessionStateSpec>(
  SESSION_STATES.map((s) => [s.id, s])
);

export function pickRandomClip(sessionState: SessionStateId, avoidId?: string): MoodClip {
  const spec = SESSION_STATE_BY_ID.get(sessionState) ?? SESSION_STATES[0]!;
  const pool = spec.clips;
  if (pool.length <= 1) return pool[0]!;
  const filtered = avoidId ? pool.filter((c) => c.id !== avoidId) : pool;
  const list = filtered.length ? filtered : pool;
  return list[Math.floor(Math.random() * list.length)]!;
}
