export type FaceName =
  | 'neutral'
  | 'happy'
  | 'surprised'
  | 'sad'
  | 'sleepy'
  | 'squinted'
  | 'calm'
  | 'inspecting'
  | 'confused';

export type GestureName = 'nod' | 'bounce' | 'spin';

/** Full 17 Lifecycle states supported by etavatar-native */
export type LifecycleStateId =
  | 'idle'
  | 'listening'
  | 'thinking'
  | 'streaming'
  | 'searching'
  | 'reading'
  | 'working'
  | 'coding'
  | 'running'
  | 'computing'
  | 'controlling'
  | 'waiting'
  | 'blocked'
  | 'finished'
  | 'failed'
  | 'sleeping'
  | 'waking';

export interface LifecycleOption {
  id: LifecycleStateId;
  label: string;
  hint: string;
}

/** 11 distinct visual lifecycle states shown in the studio switcher */
export const STUDIO_LIFECYCLE_STATES: LifecycleOption[] = [
  { id: 'idle', label: '待机', hint: 'idle' },
  { id: 'listening', label: '倾听', hint: 'listening' },
  { id: 'thinking', label: '思考', hint: 'thinking' },
  { id: 'searching', label: '搜索', hint: 'searching' },
  { id: 'streaming', label: '输出', hint: 'streaming' },
  { id: 'working', label: '执行', hint: 'working' },
  { id: 'waiting', label: '等待', hint: 'waiting' },
  { id: 'blocked', label: '阻塞', hint: 'blocked' },
  { id: 'finished', label: '完成', hint: 'finished' },
  { id: 'failed', label: '失败', hint: 'failed' },
  { id: 'sleeping', label: '休眠', hint: 'sleeping' },
];

export const LIFECYCLE_LABELS: Record<string, string> = {
  idle: '待机',
  listening: '倾听',
  thinking: '思考',
  streaming: '输出',
  searching: '搜索',
  reading: '阅读',
  working: '执行',
  coding: '编码',
  running: '运行',
  computing: '计算',
  controlling: '操控',
  waiting: '等待',
  blocked: '阻塞',
  finished: '完成',
  failed: '失败',
  sleeping: '休眠',
  waking: '唤醒',
  drowsy: '犯困',
};

export interface FaceOption {
  id: FaceName | null;
  label: string;
}

export const FACE_OPTIONS: FaceOption[] = [
  { id: null, label: '跟随状态' },
  { id: 'neutral', label: '平静' },
  { id: 'happy', label: '开心' },
  { id: 'surprised', label: '惊讶' },
  { id: 'sad', label: '难过' },
  { id: 'sleepy', label: '困倦' },
  { id: 'squinted', label: '眯眼' },
  { id: 'calm', label: '温和' },
  { id: 'inspecting', label: '审视' },
  { id: 'confused', label: '困惑' },
];

export const FACE_LABELS: Record<string, string> = Object.fromEntries(
  FACE_OPTIONS.filter((f): f is { id: FaceName; label: string } => f.id !== null).map((f) => [
    f.id,
    f.label,
  ])
);

export interface GestureOption {
  id: GestureName;
  label: string;
}

export const GESTURE_OPTIONS: GestureOption[] = [
  { id: 'nod', label: '点头' },
  { id: 'bounce', label: '弹跳' },
  { id: 'spin', label: '转圈' },
];
