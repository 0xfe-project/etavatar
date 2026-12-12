import { Canvas, cleanup, effect, reduceMotion, signal } from 'nsh';
import { BotEngine } from '../bot/engine';
import { DEFAULT_EXPRESSION, EXPRESSION_BY_ID, type ExpressionId } from '../bot/expressions';
import { drawAvatarFrame } from '../bot/render';
import {
  COLOR_BY_ID,
  DEFAULT_COLOR,
  DEFAULT_SHAPE,
  SHAPE_BY_ID,
  type ColorId,
  type ShapeId,
} from '../bot/skins';
import {
  pickRandomClip,
  type MoodClip,
  type SessionStateId,
  type StateId,
} from '../bot/states';

export interface EtavatarProps {
  shape: () => ShapeId;
  color: () => ColorId;
  sessionState?: () => SessionStateId;
  state?: () => StateId;
  expression?: () => ExpressionId;
  size: () => number;
  frozen?: boolean;
  dropShadow?: boolean;
  onClipChange?: (clip: MoodClip) => void;
}

export function Etavatar(props: EtavatarProps) {
  const engine = new BotEngine('idle');
  const tick = signal(0);
  let clock = 0;
  let clipEndAt = 0;
  let currentClip: MoodClip | null = null;

  const applyClip = (clip: MoodClip, now: number) => {
    currentClip = clip;
    clipEndAt = now + clip.duration;
    engine.setState(clip.state, now);
    const expr = EXPRESSION_BY_ID.get(clip.expression) ?? EXPRESSION_BY_ID.get(DEFAULT_EXPRESSION)!;
    engine.setExpression(expr, now);
    props.onClipChange?.(clip);
  };

  // Sync shape changes smoothly
  effect(() => {
    const shapeDef = SHAPE_BY_ID.get(props.shape()) ?? SHAPE_BY_ID.get(DEFAULT_SHAPE)!;
    engine.setShape(shapeDef.radii, props.frozen ? 0 : clock);
    if (props.frozen) tick.update((n) => n + 1);
  });

  // Sync explicit state/expression or sessionState
  effect(() => {
    if (props.sessionState) {
      const sess = props.sessionState();
      const clip = pickRandomClip(sess);
      applyClip(clip, props.frozen ? 0 : clock);
    } else {
      const st = props.state ? props.state() : 'idle';
      const exId = props.expression ? props.expression() : DEFAULT_EXPRESSION;
      engine.setState(st, props.frozen ? 0 : clock);
      const expr = EXPRESSION_BY_ID.get(exId) ?? EXPRESSION_BY_ID.get(DEFAULT_EXPRESSION)!;
      engine.setExpression(expr, props.frozen ? 0 : clock);
    }
    if (props.frozen) tick.update((n) => n + 1);
  });

  // Drive 60fps loop only for live (non-frozen) avatars
  if (!props.frozen) {
    effect(() => {
      if (reduceMotion()) {
        tick.update((n) => n + 1);
        return;
      }
      let raf = 0;
      let last = 0;
      const loop = (ms: number) => {
        raf = requestAnimationFrame(loop);
        const dt = last ? Math.min((ms - last) / 1000, 0.064) : 0;
        last = ms;
        clock += dt;
        if (props.sessionState && clock >= clipEndAt) {
          const next = pickRandomClip(props.sessionState(), currentClip?.id);
          applyClip(next, clock);
        }
        tick.update((n) => n + 1);
      };
      raf = requestAnimationFrame(loop);
      cleanup(() => cancelAnimationFrame(raf));
    });
  }

  return (
    <Canvas
      style={{ width: props.size(), height: props.size(), flexShrink: 0 }}
      draw={(cx, { width, height }) => {
        tick();
        const color = COLOR_BY_ID.get(props.color()) ?? COLOR_BY_ID.get(DEFAULT_COLOR)!;
        const frozen = Boolean(props.frozen || reduceMotion());
        const sampleTime = props.frozen ? 1 : clock;
        const frame = engine.sample(sampleTime, frozen);
        drawAvatarFrame(cx, width, height, frame, color, { dropShadow: props.dropShadow });
      }}
    />
  );
}
