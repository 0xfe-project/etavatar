import {
  colorScheme,
  computed,
  mount,
  Scroll,
  setColorScheme,
  signal,
  Text,
  View,
  windowSize,
} from 'nsh';
import { Window } from 'nsh/desktop';
import { Avatars } from 'etavatar';
import {
  COLORS,
  DEFAULT_COLOR,
  DEFAULT_MODE,
  DEFAULT_PRESET,
  mapPresetForMode,
  PRESETS,
  RANDOM_COLORS,
  type AvatarMode,
  type AvatarPresetId,
  type ColorId,
} from './src/avatar/presets.js';
import { DEFAULT_SHAPE, SHAPES, type ShapeId } from './src/avatar/shapes.js';
import {
  FACE_LABELS,
  FACE_OPTIONS,
  GESTURE_OPTIONS,
  LIFECYCLE_LABELS,
  PROGRESS_STEPS,
  STUDIO_LIFECYCLE_STATES,
  type FaceName,
  type GestureName,
  type LifecycleStateId,
} from './src/avatar/states.js';
import { Etavatar, type AvatarLiveStatus } from './src/components/Etavatar';

interface Palette {
  paper: string;
  surface: string;
  ink: string;
  muted: string;
  line: string;
  activeBg: string;
  activeInk: string;
  pillBg: string;
}

const LIGHT: Palette = {
  paper: '#F9F9F9',
  surface: '#FFFFFF',
  ink: '#16181F',
  muted: '#6E7382',
  line: '#E3E5EA',
  activeBg: '#16181F',
  activeInk: '#FFFFFF',
  pillBg: '#EFEFF2',
};

const DARK: Palette = {
  paper: '#0A0A0B',
  surface: '#141416',
  ink: '#F2F2F4',
  muted: '#8D8E98',
  line: '#26262B',
  activeBg: '#F2F2F4',
  activeInk: '#0A0A0B',
  pillBg: '#1C1C20',
};

const MODE_OPTIONS: { id: AvatarMode; label: string }[] = [
  { id: '3d', label: '3D 立体' },
  { id: '2d', label: '2D 平面' },
];

function App() {
  const mode = signal<AvatarMode>(DEFAULT_MODE);
  const preset = signal<AvatarPresetId>(DEFAULT_PRESET);
  const color = signal<ColorId>(DEFAULT_COLOR);
  const lifecycleState = signal<LifecycleStateId>('idle');
  const stateSeq = signal(0);
  const progress = signal(0);
  /** The silhouette to come back to from 3D, where several share a character */
  const flatShape = signal<ShapeId>(DEFAULT_SHAPE);
  const faceOverride = signal<FaceName | null>(null);
  const gesture = signal<{ id: GestureName; seq: number } | null>(null);
  const liveStatus = signal<AvatarLiveStatus>({
    state: 'idle',
    clip: '',
    face: 'neutral',
    morph: null,
    dragging: false,
  });

  const dark = computed(() => colorScheme() === 'dark');
  const pal = computed(() => (dark() ? DARK : LIGHT));
  const compact = computed(() => windowSize().width < 820);
  const heroSize = computed(() => {
    const w = windowSize().width;
    const h = windowSize().height;
    if (w < 820) return Math.max(190, Math.min(270, Math.floor(w - 80)));
    return Math.max(230, Math.min(340, Math.floor(Math.min(w - 460, h - 250))));
  });

  const activeShapes = computed<readonly { id: AvatarPresetId; label: string }[]>(() => (mode() === '3d' ? PRESETS : SHAPES));
  const seedText = computed(() => Avatars.encode(mode(), preset(), color()));
  const liveStateLabel = computed(() => {
    const st = liveStatus();
    if (st.dragging) return '转头中';
    return LIFECYCLE_LABELS[st.state] ?? st.state;
  });
  const liveDetailLabel = computed(() => {
    const st = liveStatus();
    if (st.morph) return `Spinner · ${st.morph}`;
    const faceLabel = FACE_LABELS[st.face] ?? st.face;
    return st.clip ? `${faceLabel} · ${st.clip}` : faceLabel;
  });

  const selectState = (id: LifecycleStateId) => {
    lifecycleState.set(id);
    stateSeq.set(stateSeq() + 1);
  };

  const triggerGesture = (id: GestureName) => {
    const nextSeq = (gesture()?.seq ?? 0) + 1;
    gesture.set({ id, seq: nextSeq });
  };

  const switchMode = (nextMode: AvatarMode) => {
    if (nextMode === mode()) return;
    if (nextMode === '3d') {
      flatShape.set(preset() as ShapeId);
      preset.set(mapPresetForMode(preset(), '3d'));
    } else {
      const kept = mapPresetForMode(flatShape(), '3d') === preset();
      preset.set(kept ? flatShape() : mapPresetForMode(preset(), '2d'));
    }
    mode.set(nextMode);
  };

  const randomize = () => {
    const pool = mode() === '3d' ? PRESETS : SHAPES;
    const nextPreset = pool[Math.floor(Math.random() * pool.length)]!;
    const nextColor = RANDOM_COLORS[Math.floor(Math.random() * RANDOM_COLORS.length)]!;
    preset.set(nextPreset.id);
    color.set(nextColor.id);
  };

  const toggleTheme = () => {
    setColorScheme(dark() ? 'light' : 'dark');
  };

  return (
    <View
      style={{
        flex: 1,
        backgroundColor: pal().paper,
        paddingTop: 'env(safe-area-inset-top)',
        paddingRight: 'env(safe-area-inset-right)',
        paddingBottom: 'env(safe-area-inset-bottom)',
        paddingLeft: 'env(safe-area-inset-left)',
      }}
    >
      {/* Top minimal bar */}
      <View
        style={{
          flexDirection: 'row',
          alignItems: 'center',
          justifyContent: 'space-between',
          paddingHorizontal: 24,
          paddingVertical: 14,
          borderBottomWidth: 1,
          borderBottomColor: pal().line,
        }}
      >
        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 10 }}>
          <Text style={{ fontSize: 16, fontWeight: '700', color: pal().ink }}>etavatar</Text>
          <Text style={{ fontSize: 12, color: pal().muted }}>个性化</Text>
        </View>

        <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
          <View
            onPress={randomize}
            style={{
              paddingHorizontal: 12,
              paddingVertical: 6,
              borderRadius: 999,
              borderWidth: 1,
              borderColor: pal().line,
              backgroundColor: pal().surface,
              cursor: 'pointer',
            }}
          >
            <Text style={{ fontSize: 12, fontWeight: '500', color: pal().ink }}>随机搭配</Text>
          </View>
          <View
            onPress={toggleTheme}
            style={{
              paddingHorizontal: 12,
              paddingVertical: 6,
              borderRadius: 999,
              borderWidth: 1,
              borderColor: pal().line,
              backgroundColor: pal().surface,
              cursor: 'pointer',
            }}
          >
            <Text style={{ fontSize: 12, fontWeight: '500', color: pal().ink }}>
              {dark() ? '浅色' : '深色'}
            </Text>
          </View>
        </View>
      </View>

      {/* Main two-column studio (or stacked on compact screens) */}
      <Scroll style={{ flex: 1 }} contentStyle={{ flexGrow: 1 }}>
        <View
          style={{
            flexGrow: 1,
            flexDirection: compact() ? 'column' : 'row',
            alignItems: compact() ? 'stretch' : 'center',
            justifyContent: compact() ? 'flex-start' : 'center',
            gap: compact() ? 24 : 44,
            paddingHorizontal: compact() ? 20 : 40,
            paddingVertical: compact() ? 24 : 32,
          }}
        >
          {/* Left Stage: Hero live avatar + Lifecycle + Face preview + Gestures */}
          <View
            style={{
              flexGrow: compact() ? 0 : 1,
              flexShrink: compact() ? 0 : 1,
              minWidth: 0,
              alignItems: 'center',
              justifyContent: 'center',
              gap: 16,
            }}
          >
            <Etavatar
              mode={mode}
              preset={preset}
              color={color}
              state={lifecycleState}
              stateSeq={stateSeq}
              progress={progress}
              face={faceOverride}
              gesture={gesture}
              size={heroSize}
              draggable
              followPointer
              handover
              onStatusChange={(st) => liveStatus.set(st)}
            />

            {/* Live status pill + drag hint */}
            <View style={{ alignItems: 'center', gap: 6 }}>
              <View
                style={{
                  flexDirection: 'row',
                  alignItems: 'center',
                  gap: 6,
                  paddingHorizontal: 12,
                  paddingVertical: 5,
                  borderRadius: 999,
                  backgroundColor: pal().pillBg,
                }}
              >
                <Text style={{ fontSize: 12, fontWeight: '600', color: pal().ink }}>
                  {liveStateLabel()}
                </Text>
                <Text style={{ fontSize: 12, color: pal().muted }}>·</Text>
                <Text style={{ fontSize: 12, color: pal().muted }}>
                  {liveDetailLabel()}
                </Text>
              </View>
              <Text style={{ fontSize: 11, color: pal().muted }}>
                按住拖拽转头，松手自动回正
              </Text>
            </View>

            {/* Lifecycle states */}
            <View style={{ width: '100%', maxWidth: 460, gap: 8, alignItems: 'center' }}>
              <Text style={{ fontSize: 11, fontWeight: '600', color: pal().muted }}>
                状态 Lifecycle
              </Text>
              <View
                style={{
                  flexDirection: 'row',
                  flexWrap: 'wrap',
                  justifyContent: 'center',
                  gap: 7,
                }}
              >
                <Each of={STUDIO_LIFECYCLE_STATES[mode()]} key={(item) => item.id}>
                  {(item) => {
                    const selected = computed(() => liveStatus().state === item().id);
                    return (
                      <View
                        onPress={() => selectState(item().id)}
                        style={{
                          paddingHorizontal: 12,
                          paddingVertical: 6,
                          borderRadius: 999,
                          borderWidth: 1,
                          borderColor: selected() ? pal().activeBg : pal().line,
                          backgroundColor: selected() ? pal().activeBg : pal().surface,
                          cursor: 'pointer',
                        }}
                      >
                        <Text
                          style={{
                            fontSize: 12,
                            fontWeight: selected() ? '600' : '500',
                            color: selected() ? pal().activeInk : pal().ink,
                          }}
                        >
                          {item().label}
                        </Text>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </View>

            {/* How much of the job is done */}
            <If when={mode() === '2d' && lifecycleState() === 'progress'}>
              <View style={{ flexDirection: 'row', alignItems: 'center', gap: 7 }}>
                <Text style={{ fontSize: 11, color: pal().muted }}>完成度</Text>
                <Each of={PROGRESS_STEPS}>
                  {(step) => {
                    const selected = computed(() => progress() === step());
                    return (
                      <View
                        onPress={() => progress.set(step())}
                        style={{
                          paddingHorizontal: 11,
                          paddingVertical: 5,
                          borderRadius: 999,
                          borderWidth: 1,
                          borderColor: selected() ? pal().activeBg : pal().line,
                          backgroundColor: selected() ? pal().activeBg : pal().surface,
                          cursor: 'pointer',
                        }}
                      >
                        <Text
                          style={{
                            fontSize: 11,
                            fontWeight: selected() ? '600' : '500',
                            color: selected() ? pal().activeInk : pal().ink,
                          }}
                        >
                          {`${step() * 100}%`}
                        </Text>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </If>

            {/* Decoupled Face preview (updates live mid-animation) */}
            <View style={{ width: '100%', maxWidth: 460, gap: 8, alignItems: 'center' }}>
              <Text style={{ fontSize: 11, fontWeight: '600', color: pal().muted }}>
                表情 Face（不打断动作实时变脸）
              </Text>
              <View
                style={{
                  flexDirection: 'row',
                  flexWrap: 'wrap',
                  justifyContent: 'center',
                  gap: 7,
                }}
              >
                <Each of={FACE_OPTIONS}>
                  {(item) => {
                    const selected = computed(() => faceOverride() === item().id);
                    return (
                      <View
                        onPress={() => faceOverride.set(item().id)}
                        style={{
                          paddingHorizontal: 11,
                          paddingVertical: 5,
                          borderRadius: 999,
                          borderWidth: 1,
                          borderColor: selected() ? pal().activeBg : pal().line,
                          backgroundColor: selected() ? pal().activeBg : pal().surface,
                          cursor: 'pointer',
                        }}
                      >
                        <Text
                          style={{
                            fontSize: 11,
                            fontWeight: selected() ? '600' : '500',
                            color: selected() ? pal().activeInk : pal().ink,
                          }}
                        >
                          {item().label}
                        </Text>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </View>

            {/* Overlay Gestures */}
            <View style={{ flexDirection: 'row', alignItems: 'center', gap: 8 }}>
              <Text style={{ fontSize: 11, color: pal().muted }}>手势</Text>
              <Each of={GESTURE_OPTIONS}>
                {(item) => (
                  <View
                    onPress={() => triggerGesture(item().id)}
                    style={{
                      paddingHorizontal: 11,
                      paddingVertical: 5,
                      borderRadius: 999,
                      borderWidth: 1,
                      borderColor: pal().line,
                      backgroundColor: pal().surface,
                      cursor: 'pointer',
                    }}
                  >
                    <Text style={{ fontSize: 11, fontWeight: '500', color: pal().ink }}>
                      {item().label}
                    </Text>
                  </View>
                )}
              </Each>
            </View>
          </View>

          {/* Right Panel: Shapes + Colors */}
          <View
            style={{
              width: compact() ? '100%' : 340,
              flexShrink: 0,
              gap: 24,
              padding: 20,
              borderRadius: 20,
              borderWidth: 1,
              borderColor: pal().line,
              backgroundColor: pal().surface,
            }}
          >
            {/* Render Mode (3D / 2D) */}
            <View style={{ gap: 10 }}>
              <Text style={{ fontSize: 13, fontWeight: '600', color: pal().ink }}>风格</Text>
              <View
                style={{
                  flexDirection: 'row',
                  gap: 8,
                }}
              >
                <Each of={MODE_OPTIONS}>
                  {(item) => {
                    const selected = computed(() => mode() === item().id);
                    return (
                      <View
                        onPress={() => switchMode(item().id)}
                        style={{
                          flex: 1,
                          paddingVertical: 8,
                          paddingHorizontal: 12,
                          borderRadius: 12,
                          borderWidth: 1,
                          borderColor: selected() ? pal().activeBg : pal().line,
                          backgroundColor: selected() ? pal().activeBg : pal().paper,
                          alignItems: 'center',
                          justifyContent: 'center',
                          cursor: 'pointer',
                        }}
                      >
                        <Text
                          style={{
                            fontSize: 12,
                            fontWeight: selected() ? '600' : '500',
                            color: selected() ? pal().activeInk : pal().ink,
                          }}
                        >
                          {item().label}
                        </Text>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </View>

            {/* Shapes */}
            <View style={{ gap: 10 }}>
              <Text style={{ fontSize: 13, fontWeight: '600', color: pal().ink }}>形状</Text>
              <View
                style={{
                  flexDirection: 'row',
                  flexWrap: 'wrap',
                  gap: 8,
                }}
              >
                <Each of={activeShapes()} key={(item) => item.id}>
                  {(item) => {
                    const selected = computed(() => preset() === item().id);
                    return (
                      <View
                        onPress={() => preset.set(item().id)}
                        style={{
                          width: 94,
                          paddingVertical: 8,
                          paddingHorizontal: 4,
                          borderRadius: 14,
                          borderWidth: 2,
                          borderColor: selected() ? pal().ink : 'transparent',
                          backgroundColor: selected() ? pal().pillBg : pal().paper,
                          alignItems: 'center',
                          justifyContent: 'center',
                          gap: 4,
                          cursor: 'pointer',
                        }}
                      >
                        <Etavatar
                          mode={mode}
                          preset={() => item().id}
                          color={color}
                          size={() => 54}
                          frozen
                        />
                        <Text
                          style={{
                            fontSize: 11,
                            fontWeight: selected() ? '600' : '400',
                            color: selected() ? pal().ink : pal().muted,
                          }}
                        >
                          {item().label}
                        </Text>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </View>

            {/* 9 Dopamine Colors (3x3) */}
            <View style={{ gap: 10 }}>
              <Text style={{ fontSize: 13, fontWeight: '600', color: pal().ink }}>颜色</Text>
              <View
                style={{
                  flexDirection: 'row',
                  flexWrap: 'wrap',
                  gap: 8,
                }}
              >
                <Each of={COLORS}>
                  {(item) => {
                    const selected = computed(() => color() === item().id);
                    return (
                      <View
                        onPress={() => color.set(item().id)}
                        style={{
                          width: 94,
                          paddingVertical: 8,
                          paddingHorizontal: 6,
                          borderRadius: 14,
                          borderWidth: 2,
                          borderColor: selected() ? pal().ink : 'transparent',
                          backgroundColor: selected() ? pal().pillBg : pal().paper,
                          alignItems: 'center',
                          justifyContent: 'center',
                          gap: 6,
                          cursor: 'pointer',
                        }}
                      >
                        <View
                          style={{
                            width: 30,
                            height: 30,
                            borderRadius: 15,
                            backgroundColor: item().hex,
                            borderWidth: 1,
                            borderColor: 'rgba(0,0,0,0.08)',
                          }}
                        />
                        <Text
                          style={{
                            fontSize: 11,
                            fontWeight: selected() ? '600' : '400',
                            color: selected() ? pal().ink : pal().muted,
                          }}
                        >
                          {item().label}
                        </Text>
                      </View>
                    );
                  }}
                </Each>
              </View>
            </View>

            {/* Seed readout for Eta integration */}
            <View
              style={{
                flexDirection: 'row',
                alignItems: 'center',
                justifyContent: 'space-between',
                paddingHorizontal: 12,
                paddingVertical: 9,
                borderRadius: 12,
                backgroundColor: pal().paper,
                borderWidth: 1,
                borderColor: pal().line,
              }}
            >
              <Text style={{ fontSize: 11, color: pal().muted }}>Seed</Text>
              <Text style={{ fontSize: 11, fontWeight: '500', color: pal().ink }}>
                {seedText()}
              </Text>
            </View>
          </View>
        </View>
      </Scroll>
    </View>
  );
}

mount(() => (
  <Window id="main" title="etavatar">
    {App}
  </Window>
));
