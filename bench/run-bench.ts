#!/usr/bin/env bun
/**
 * Reproducible before/after benchmark for `etavatar`.
 *
 * Compares:
 *   1. Baseline JS in `nsh` QuickJS (the actual runtime `etavatar` executes in)
 *   2. Baseline JS in Bun JIT (`src/avatar-core` + `buildCharacter`)
 *   3. Optimized Native Rust (`ext/etavatar-native` `--release`: `.rodata` catalogues,
 *      zero-alloc engine & geometry, analytical/support silhouettes, direct `nsh_core::Painter`)
 *
 * Usage:
 *   bun bench/run-bench.ts
 */

import { execSync } from 'node:child_process';
import os from 'node:os';

import {
  advanceEngine,
  createAvatarEngine,
  engineFrame,
  renderCharacterFrame,
  seedOfName,
  setEngineState,
} from '../src/avatar-core/index.ts';
import { buildCharacter, PRESETS } from '../src/avatar/presets.ts';

const STATES = ['idle', 'thinking', 'searching', 'working', 'sleeping', 'finished'] as const;
const FRAMES_PER_PRESET = 60;
const RUNS = 15;
const TOTAL_FRAMES = PRESETS.length * FRAMES_PER_PRESET;

function median(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)]!;
}

function runJsBaseline() {
  // Warmup
  {
    const eng = createAvatarEngine({ seed: seedOfName('sunee') });
    setEngineState(eng, 'idle');
    const ch = buildCharacter('sunee', 'coral');
    for (let i = 0; i < 30; i++) {
      advanceEngine(eng, 1 / 60);
      renderCharacterFrame(ch, engineFrame(eng));
    }
  }

  Bun.gc(true);
  const memBefore = process.memoryUsage();

  const runMs: number[] = [];
  const perPresetUs: Record<string, number> = {};
  let pathBytesLastRun = 0;
  let peakHeapUsed = memBefore.heapUsed;

  for (let r = 0; r < RUNS; r++) {
    let pathBytes = 0;
    const t0 = performance.now();
    for (const p of PRESETS) {
      const pt0 = performance.now();
      const eng = createAvatarEngine({ seed: seedOfName(p.id) });
      const ch = buildCharacter(p.id, 'coral');
      for (let f = 0; f < FRAMES_PER_PRESET; f++) {
        if (f % 10 === 0) setEngineState(eng, STATES[(f / 10) % STATES.length]!);
        advanceEngine(eng, 1 / 60);
        const frame = engineFrame(eng);
        const scene = renderCharacterFrame(ch, frame);
        pathBytes +=
          scene.geometry.headPath.length +
          scene.geometry.leftPath.length +
          scene.geometry.rightPath.length;
        for (const d of scene.geometry.backPaths) pathBytes += d.length;
        for (const d of scene.geometry.frontPaths) pathBytes += d.length;
      }
      if (r === RUNS - 1) {
        perPresetUs[p.id] = ((performance.now() - pt0) * 1000) / FRAMES_PER_PRESET;
      }
    }
    const elapsed = performance.now() - t0;
    runMs.push(elapsed);
    pathBytesLastRun = pathBytes;
    const curHeap = process.memoryUsage().heapUsed;
    if (curHeap > peakHeapUsed) peakHeapUsed = curHeap;
  }

  const memAfterNoGC = process.memoryUsage();
  Bun.gc(true);
  const memAfterGC = process.memoryUsage();

  const medMs = median(runMs);
  return {
    runs: RUNS,
    totalFrames: TOTAL_FRAMES,
    medianTotalMs: medMs,
    medianUsPerFrame: (medMs * 1000) / TOTAL_FRAMES,
    fps: TOTAL_FRAMES / (medMs / 1000),
    pathBytesPerFrame: pathBytesLastRun / TOTAL_FRAMES,
    heapBeforeBytes: memBefore.heapUsed,
    heapPeakDeltaBytes: Math.max(0, peakHeapUsed - memBefore.heapUsed),
    heapPreGcDeltaBytes: Math.max(0, memAfterNoGC.heapUsed - memBefore.heapUsed),
    heapRetainedDeltaBytes: Math.max(0, memAfterGC.heapUsed - memBefore.heapUsed),
    rssBytes: memAfterGC.rss,
    perPresetUs,
  };
}

function runNshQuickJsBaseline(): { medianUsPerFrame: number; fps: number; medianTotalMs: number } | null {
  try {
    const out = execSync(
      'nsh test bench/nsh-quickjs-bench.tsx 2>&1',
      { input: 'console.log(app.texts().join("\\n"))\n', encoding: 'utf8' }
    );
    const m = out.match(
      /\[nsh-QuickJS-baseline\] runs=\d+ frames=\d+ medianTotalMs=([\d.]+) medianUsPerFrame=([\d.]+) fps=([\d.]+)/
    );
    if (!m) return null;
    return {
      medianTotalMs: Number(m[1]),
      medianUsPerFrame: Number(m[2]),
      fps: Number(m[3]),
    };
  } catch {
    return null;
  }
}

function runRustNative() {
  const out = execSync(
    'cargo run --release --quiet --manifest-path ext/etavatar-native/Cargo.toml --bin bench',
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }
  );
  return JSON.parse(out.trim());
}

const nshVersion = (() => {
  try {
    return execSync('nsh --version', { encoding: 'utf8' }).trim();
  } catch {
    return 'unavailable';
  }
})();

const rustcVersion = (() => {
  try {
    return execSync('rustc --version', { encoding: 'utf8' }).trim();
  } catch {
    return 'unavailable';
  }
})();

console.log('=== etavatar Reproducible Benchmark ===');
console.log(`CPU:   ${os.cpus()[0]?.model ?? 'unknown'} (${os.cpus().length} vCPUs, ${os.arch()})`);
console.log(`OS:    ${os.type()} ${os.release()}`);
console.log(`RAM:   ${(os.totalmem() / 1024 / 1024 / 1024).toFixed(1)} GiB`);
console.log(`nsh:   ${nshVersion}`);
console.log(`Rust:  ${rustcVersion}`);
console.log(`Bun:   ${Bun.version}`);
console.log(
  `Workload: ${RUNS} runs x ${TOTAL_FRAMES} frames (${PRESETS.length} presets x ${FRAMES_PER_PRESET} frames across ${STATES.length} lifecycle states)`
);
console.log('');

const qjs = runNshQuickJsBaseline();
const js = runJsBaseline();
const rs = runRustNative();

const fmtKb = (b: number) => `${(b / 1024).toFixed(2)} KB`;
const fmtMb = (b: number) => `${(b / 1024 / 1024).toFixed(2)} MB`;

console.log('--- 1. Performance (Median) ---');
if (qjs) {
  console.log(
    `Baseline JS (nsh QuickJS, actual runtime): ${qjs.medianUsPerFrame.toFixed(2)} us/frame  (${qjs.fps.toFixed(1)} fps, 3 runs x 180 frames)`
  );
}
console.log(
  `Baseline JS (Bun JIT):                     ${js.medianUsPerFrame.toFixed(2)} us/frame  (${js.fps.toFixed(1)} fps, ${RUNS} runs x ${TOTAL_FRAMES} frames)`
);
console.log(
  `Optimized Rust (Headless geometry):        ${rs.headless.medianUsPerFrame.toFixed(2)} us/frame  (${rs.headless.fps.toFixed(1)} fps, ${rs.runs} runs x ${rs.totalFrames} frames)`
);
console.log(
  `Optimized Rust (Full nsh Painter):         ${rs.painter.medianUsPerFrame.toFixed(2)} us/frame  (${rs.painter.fps.toFixed(1)} fps, ${rs.runs} runs x ${rs.totalFrames} frames)`
);
if (qjs) {
  console.log(
    `Speedup vs nsh QuickJS (Headless):         ${(qjs.medianUsPerFrame / rs.headless.medianUsPerFrame).toFixed(1)}x`
  );
  console.log(
    `Speedup vs nsh QuickJS (Full Painter):     ${(qjs.medianUsPerFrame / rs.painter.medianUsPerFrame).toFixed(1)}x`
  );
}
console.log(
  `Speedup vs Bun JIT (Headless):             ${(js.medianUsPerFrame / rs.headless.medianUsPerFrame).toFixed(1)}x`
);
console.log(
  `Speedup vs Bun JIT (Full Painter):         ${(js.medianUsPerFrame / rs.painter.medianUsPerFrame).toFixed(1)}x`
);
console.log('');

console.log('--- 2. Per-Preset Frame Time (Bun JIT vs Rust Headless, us/frame) ---');
for (const p of PRESETS) {
  const j = js.perPresetUs[p.id]!;
  const r = rs.perPresetUs[p.id] as number;
  console.log(
    `  ${p.id.padEnd(10)} JS(Bun): ${j.toFixed(1).padStart(7)} us  ->  Rust: ${r.toFixed(2).padStart(6)} us  (${(j / r).toFixed(1)}x)`
  );
}
console.log('');

console.log('--- 3. Memory ---');
console.log(
  `Baseline JS retained heap delta (post-GC): ${fmtMb(js.heapRetainedDeltaBytes)} (${js.heapRetainedDeltaBytes} B)`
);
console.log(
  `Baseline JS peak heap delta (pre-GC):      ${fmtMb(js.heapPeakDeltaBytes)} (${js.heapPeakDeltaBytes} B)`
);
console.log(`Baseline JS SVG path bytes/frame:          ${js.pathBytesPerFrame.toFixed(0)} B/frame`);
console.log(`Rust AvatarEngine struct size:             ${rs.engineStructBytes} B`);
console.log(
  `Rust Headless total heap alloc (540 fr):   ${rs.headless.allocBytesTotal} B (${rs.headless.allocCountTotal} allocs)`
);
console.log(`Rust Headless retained live delta:         ${rs.headless.retainedLiveDeltaBytes} B`);
console.log(
  `Rust Painter peak live delta:              ${fmtKb(rs.painter.peakLiveDeltaBytes)} (${rs.painter.peakLiveDeltaBytes} B)`
);
console.log(`Rust Painter retained live delta:          ${rs.painter.retainedLiveDeltaBytes} B`);
if (js.heapRetainedDeltaBytes > 0) {
  const ratioEngine = rs.engineStructBytes / js.heapRetainedDeltaBytes;
  const ratioPainterPeak = rs.painter.peakLiveDeltaBytes / Math.max(1, js.heapPeakDeltaBytes);
  console.log(
    `Memory ratio (Engine struct vs JS retained heap):  ${ratioEngine.toFixed(5)}x (${(ratioEngine * 100).toFixed(3)}%)`
  );
  console.log(
    `Memory ratio (Painter peak vs JS peak heap delta): ${ratioPainterPeak.toFixed(5)}x (${(ratioPainterPeak * 100).toFixed(3)}%)`
  );
}
console.log(
  `Full process RSS: JS (Bun) ${fmtMb(js.rssBytes)} vs Rust binary ${fmtMb(rs.rssBytes)} (${(rs.rssBytes / js.rssBytes).toFixed(3)}x)`
);
