import {
  Canvas,
  cleanup,
  effect,
  reduceMotion,
  signal,
  type MouseEvent,
  type PressEvent,
} from 'nsh';
import {
  advanceEngine,
  createAvatarEngine,
  engineFrame,
  frameOrientation,
  pokeEngine,
  quaternionToEuler,
  releaseEnginePose,
  renderCharacterFrame,
  seedOfName,
  setEngineCompact,
  setEngineFace,
  setEngineGaze,
  setEngineHandover,
  setEnginePose,
  setEngineState,
  type FaceName,
  type GestureName,
} from '../avatar-core/index.js';
import {
  buildCharacter,
  COLOR_BY_ID,
  COLORS,
  DEFAULT_COLOR,
  DEFAULT_PRESET,
  type ColorId,
  type PresetId,
} from '../avatar/presets.js';
import { drawCharacterScene } from '../avatar/render.js';
import type { LifecycleStateId } from '../avatar/states.js';

export interface AvatarLiveStatus {
  state: string;
  clip: string;
  face: string;
  morph: string | null;
  dragging: boolean;
}

export interface EtavatarProps {
  preset: () => PresetId;
  color: () => ColorId;
  state?: () => LifecycleStateId;
  stateSeq?: () => number;
  face?: () => FaceName | null;
  gesture?: () => { id: GestureName; seq: number } | null;
  size: () => number;
  frozen?: boolean;
  compact?: boolean;
  draggable?: boolean;
  followPointer?: boolean;
  handover?: boolean;
  onStatusChange?: (status: AvatarLiveStatus) => void;
}

const GRAB_THRESHOLD = 4;

export function Etavatar(props: EtavatarProps) {
  const engine = createAvatarEngine({ seed: seedOfName(props.preset()), compact: props.compact ?? false });
  const tick = signal(0);
  let tickCount = 0;
  const bump = () => {
    tickCount += 1;
    tick.set(tickCount);
  };

  setEngineHandover(engine, props.handover ?? true);
  setEngineCompact(engine, props.compact ?? false);
  setEngineState(engine, props.state?.() ?? 'idle');
  setEngineFace(engine, props.face?.() ?? null);

  if (props.frozen) {
    // Advance a tiny step so the character settles into a crisp neutral pose
    setEnginePose(engine, { rotation: [0, 0, 0], position: [0, 0], zoom: 0.6 });
  }

  let drag: {
    startX: number;
    startY: number;
    grabbed: boolean;
    head: [number, number, number];
    position: [number, number];
    zoom: number;
  } | null = null;

  let lastGestureSeq = 0;
  let lastStatusKey = '';

  const emitStatus = () => {
    if (!props.onStatusChange) return;
    const clip = engine.player.clip?.name ?? '';
    const face = engine.player.face;
    const state = engine.state ?? 'idle';
    const morph = engine.morph;
    const dragging = Boolean(drag?.grabbed);
    const key = `${state}|${clip}|${face}|${morph ?? ''}|${dragging ? 1 : 0}`;
    if (key !== lastStatusKey) {
      lastStatusKey = key;
      props.onStatusChange({ state, clip, face, morph, dragging });
    }
  };

  // React to lifecycle state changes (and explicit replay triggers)
  effect(() => {
    const nextState = props.state?.() ?? 'idle';
    void props.stateSeq?.();
    if (props.frozen) return;
    setEngineState(engine, nextState);
    emitStatus();
    bump();
  });

  // Decoupled face override: updates live mid-animation without restarting clip
  effect(() => {
    const nextFace = props.face?.() ?? null;
    setEngineFace(engine, nextFace);
    emitStatus();
    bump();
  });

  // Overlay gesture trigger (nod / bounce / spin)
  effect(() => {
    const g = props.gesture?.() ?? null;
    if (!g || props.frozen || g.seq === lastGestureSeq) return;
    lastGestureSeq = g.seq;
    pokeEngine(engine, g.id);
    bump();
  });

  // 60fps animation loop (skipped for frozen thumbnails or reduced motion)
  effect(() => {
    if (props.frozen || reduceMotion()) {
      emitStatus();
      return;
    }
    let rafId = 0;
    let last = performance.now();
    let frameCount = 0;

    const step = (now: number) => {
      const dt = Math.min(0.05, Math.max(0.001, (now - last) / 1000));
      last = now;
      advanceEngine(engine, dt);
      frameCount += 1;
      if (frameCount % 6 === 0) emitStatus();
      bump();
      rafId = requestAnimationFrame(step);
    };

    emitStatus();
    rafId = requestAnimationFrame(step);
    cleanup(() => cancelAnimationFrame(rafId));
  });

  const endDrag = () => {
    if (!drag) return;
    const wasGrabbed = drag.grabbed;
    drag = null;
    if (wasGrabbed) {
      releaseEnginePose(engine);
      emitStatus();
      bump();
    }
  };

  const handlePressDown = (e: PressEvent) => {
    if (!props.draggable || props.frozen) return;
    const frame = engineFrame(engine);
    const [rx, ry, rz] = quaternionToEuler(frameOrientation(frame));
    const head: [number, number, number] = [(rx * 180) / Math.PI, (ry * 180) / Math.PI, (rz * 180) / Math.PI];
    drag = {
      startX: e.pagePosition.x,
      startY: e.pagePosition.y,
      grabbed: false,
      head,
      position: [frame.position[0], frame.position[1]],
      zoom: frame.zoom,
    };
  };

  const handleMouseMove = (e: MouseEvent) => {
    if (props.frozen) return;
    if (drag && props.draggable) {
      if (e.pressedButton === null) {
        endDrag();
        return;
      }
      const dx = e.pagePosition.x - drag.startX;
      const dy = e.pagePosition.y - drag.startY;
      if (!drag.grabbed) {
        if (Math.hypot(dx, dy) < GRAB_THRESHOLD) return;
        drag.grabbed = true;
        setEngineGaze(engine, null);
        emitStatus();
      }
      setEnginePose(engine, {
        rotation: [drag.head[0] - dy * 0.45, drag.head[1] + dx * 0.45, drag.head[2]],
        position: drag.position,
        zoom: drag.zoom,
      });
      bump();
      return;
    }

    if (props.followPointer && !reduceMotion()) {
      const s = props.size();
      if (s > 0) {
        const nx = Math.max(-1, Math.min(1, (e.position.x / s) * 2 - 1));
        const ny = Math.max(-1, Math.min(1, 1 - (e.position.y / s) * 2));
        setEngineGaze(engine, [nx, ny]);
      }
    }
  };

  const handleMouseLeave = () => {
    endDrag();
    if (props.followPointer) {
      setEngineGaze(engine, null);
    }
  };

  return (
    <Canvas
      onPressDown={props.draggable ? handlePressDown : undefined}
      onPressUp={props.draggable ? endDrag : undefined}
      onMouseMove={props.draggable || props.followPointer ? handleMouseMove : undefined}
      onMouseUp={props.draggable ? endDrag : undefined}
      onMouseLeave={props.draggable || props.followPointer ? handleMouseLeave : undefined}
      style={{
        width: props.size(),
        height: props.size(),
        cursor: props.draggable ? 'grab' : undefined,
      }}
      draw={(cx, canvasSize) => {
        void tick();
        const presetId = props.preset() ?? DEFAULT_PRESET;
        const colorId = props.color() ?? DEFAULT_COLOR;
        const color = COLOR_BY_ID.get(colorId) ?? COLORS[0]!;
        const character = buildCharacter(presetId, colorId);
        const frame = engineFrame(engine);
        const scene = renderCharacterFrame(character, frame);
        drawCharacterScene(cx, canvasSize.width, canvasSize.height, character, scene, color);
      }}
    />
  );
}
