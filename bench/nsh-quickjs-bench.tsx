/**
 * Runs the original JS `src/avatar-core` benchmark inside `nsh`'s actual QuickJS runtime.
 *
 * Usage:
 *   echo 'console.log(app.texts().join("\n"))' | nsh test bench/nsh-quickjs-bench.tsx
 */
import { mount, Text, View } from 'nsh';
import {
  advanceEngine,
  createAvatarEngine,
  engineFrame,
  renderCharacterFrame,
  seedOfName,
  setEngineState,
} from '../src/avatar-core/index.js';
import { buildCharacter, PRESETS } from '../src/avatar/presets.js';

const STATES = ['idle', 'thinking', 'searching', 'working', 'sleeping', 'finished'] as const;
const FRAMES_PER_PRESET = 20; // 9 * 20 = 180 frames per run
const RUNS = 3;

function runBench(): string {
  const runMs: number[] = [];
  for (let r = 0; r < RUNS; r++) {
    const t0 = performance.now();
    for (const p of PRESETS) {
      const eng = createAvatarEngine({ seed: seedOfName(p.id) });
      const ch = buildCharacter(p.id, 'coral');
      for (let f = 0; f < FRAMES_PER_PRESET; f++) {
        if (f % 10 === 0) setEngineState(eng, STATES[(f / 10) % STATES.length]!);
        advanceEngine(eng, 1 / 60);
        const frame = engineFrame(eng);
        renderCharacterFrame(ch, frame);
      }
    }
    runMs.push(performance.now() - t0);
  }
  runMs.sort((a, b) => a - b);
  const medMs = runMs[Math.floor(runMs.length / 2)]!;
  const totalFrames = PRESETS.length * FRAMES_PER_PRESET;
  const usPerFrame = (medMs * 1000) / totalFrames;
  const line = `[nsh-QuickJS-baseline] runs=${RUNS} frames=${totalFrames} medianTotalMs=${medMs.toFixed(2)} medianUsPerFrame=${usPerFrame.toFixed(2)} fps=${(totalFrames / (medMs / 1000)).toFixed(2)}`;
  console.log(line);
  return line;
}

const summary = runBench();

mount(() => (
  <View>
    <Text>{summary}</Text>
  </View>
));
