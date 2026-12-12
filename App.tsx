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
import {
  COLORS,
  DEFAULT_COLOR,
  DEFAULT_SHAPE,
  encodeAvatarSeed,
  SHAPES,
  type ColorId,
  type ShapeId,
} from './src/bot/skins';
import {
  SESSION_STATES,
  type MoodClip,
  type SessionStateId,
} from './src/bot/states';
import { Etavatar } from './src/components/Etavatar';

interface Palette {
  paper: string;
  surface: string;
  surfaceHover: string;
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
  surfaceHover: '#F1F2F5',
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
  surfaceHover: '#1D1D21',
  ink: '#F2F2F4',
  muted: '#8D8E98',
  line: '#26262B',
  activeBg: '#F2F2F4',
  activeInk: '#0A0A0B',
  pillBg: '#1C1C20',
};

function App() {
  const shape = signal<ShapeId>(DEFAULT_SHAPE);
  const color = signal<ColorId>(DEFAULT_COLOR);
  const sessionState = signal<SessionStateId>('idle');
  const activeClip = signal<MoodClip | null>(null);

  const dark = computed(() => colorScheme() === 'dark');
  const pal = computed(() => (dark() ? DARK : LIGHT));
  const compact = computed(() => windowSize().width < 760);
  const heroSize = computed(() => {
    const w = windowSize().width;
    const h = windowSize().height;
    if (w < 760) return Math.max(180, Math.min(260, Math.floor(w - 80)));
    return Math.max(220, Math.min(340, Math.floor(Math.min(w - 440, h - 220))));
  });

  const currentSessionLabel = computed(
    () => SESSION_STATES.find((s) => s.id === sessionState())?.label ?? '平时'
  );
  const seedText = computed(() => encodeAvatarSeed(shape(), color()));

  const randomize = () => {
    const nextShape = SHAPES[Math.floor(Math.random() * SHAPES.length)]!;
    const nextColor = COLORS[Math.floor(Math.random() * COLORS.length)]!;
    shape.set(nextShape.id);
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
            flex: 1,
            flexDirection: compact() ? 'column' : 'row',
            alignItems: compact() ? 'stretch' : 'center',
            justifyContent: 'center',
            gap: compact() ? 24 : 44,
            paddingHorizontal: compact() ? 20 : 40,
            paddingVertical: compact() ? 24 : 32,
          }}
        >
          {/* Left Stage: Hero live avatar + 5-state switcher */}
          <View
            style={{
              flex: compact() ? 0 : 1,
              alignItems: 'center',
              justifyContent: 'center',
              gap: 18,
            }}
          >
            <Etavatar
              shape={shape}
              color={color}
              sessionState={sessionState}
              size={heroSize}
              dropShadow
              onClipChange={(clip) => activeClip.set(clip)}
            />

            {/* Live state + clip readout */}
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
                {currentSessionLabel()}
              </Text>
              <Text style={{ fontSize: 12, color: pal().muted }}>·</Text>
              <Text style={{ fontSize: 12, color: pal().muted }}>
                {activeClip()?.label ?? '平静'}
              </Text>
            </View>

            {/* 5 Session State pills */}
            <View
              style={{
                flexDirection: 'row',
                flexWrap: 'wrap',
                justifyContent: 'center',
                gap: 8,
                maxWidth: 420,
              }}
            >
              <Each of={SESSION_STATES}>
                {(item) => {
                  const selected = computed(() => sessionState() === item().id);
                  return (
                    <View
                      onPress={() => sessionState.set(item().id)}
                      style={{
                        paddingHorizontal: 13,
                        paddingVertical: 7,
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

          {/* Right Panel: 9 Shapes + 9 Dopamine Colors */}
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
            {/* 9 Shapes (3x3) */}
            <View style={{ gap: 10 }}>
              <Text style={{ fontSize: 13, fontWeight: '600', color: pal().ink }}>形状</Text>
              <View
                style={{
                  flexDirection: 'row',
                  flexWrap: 'wrap',
                  gap: 8,
                }}
              >
                <Each of={SHAPES}>
                  {(item) => {
                    const selected = computed(() => shape() === item().id);
                    return (
                      <View
                        onPress={() => shape.set(item().id)}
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
                          shape={() => item().id}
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
                    const grad = computed(
                      () =>
                        `radial-gradient(circle at 32% 30%, ${item().highlight} 0%, ${item().hex} 54%, ${item().shadow} 100%)`
                    );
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
                            backgroundImage: grad(),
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
