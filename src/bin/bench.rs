//! Reproducible native Rust benchmark for `etavatar` with exact heap allocation tracking.
//!
//! Run with:
//!   cargo run --release --bin bench

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use etavatar::data::{COLORS, PRESETS};
use etavatar::engine::{AvatarEngine, seed_of_name};
use etavatar::motions::{Motion, paint_motion};
use etavatar::render::{HeadlessSink, PainterSink, render_avatar_frame};
use etavatar::shapes::SHAPES;

struct CountingAlloc;

static ALLOC_BYTES: AtomicUsize = AtomicUsize::new(0);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);
static LIVE_BYTES: AtomicUsize = AtomicUsize::new(0);
static PEAK_LIVE_BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let sz = layout.size();
            ALLOC_BYTES.fetch_add(sz, Ordering::Relaxed);
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
            let live = LIVE_BYTES.fetch_add(sz, Ordering::Relaxed) + sz;
            PEAK_LIVE_BYTES.fetch_max(live, Ordering::Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE_BYTES.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

fn reset_alloc_counters() {
    ALLOC_BYTES.store(0, Ordering::SeqCst);
    ALLOC_COUNT.store(0, Ordering::SeqCst);
    PEAK_LIVE_BYTES.store(LIVE_BYTES.load(Ordering::SeqCst), Ordering::SeqCst);
}

fn read_rss_bytes() -> usize {
    if let Ok(s) = std::fs::read_to_string("/proc/self/statm") {
        if let Some(pages_str) = s.split_whitespace().nth(1) {
            if let Ok(pages) = pages_str.parse::<usize>() {
                return pages * 4096;
            }
        }
    }
    0
}

fn main() {
    let states = ["idle", "thinking", "searching", "working", "sleeping", "finished"];
    let frames_per_preset = 60usize;
    let runs = 15usize;
    let total_frames = PRESETS.len() * frames_per_preset;

    // Warmup
    {
        let mut eng = AvatarEngine::new(seed_of_name("sunee"), false);
        eng.set_state("idle");
        let mut sink = HeadlessSink::default();
        for _ in 0..30 {
            eng.advance(1.0 / 60.0);
            let f = eng.frame();
            render_avatar_frame(&mut sink, 300.0, 300.0, &PRESETS[0], &f, &COLORS[0]);
        }
        black_box(sink.checksum);
    }

    // --- Mode A: Pure engine + geometry + path emission (HeadlessSink) ---
    let mut run_ms = Vec::with_capacity(runs);
    let mut per_preset_us = vec![0.0f64; PRESETS.len()];
    let mut total_alloc_bytes = 0usize;
    let mut total_alloc_count = 0usize;
    let mut peak_live_delta = 0usize;
    let mut retained_live_delta = 0usize;

    for r in 0..runs {
        let live_before = LIVE_BYTES.load(Ordering::SeqCst);
        reset_alloc_counters();
        let t0 = Instant::now();
        let mut sink = HeadlessSink::default();
        for (pi, preset) in PRESETS.iter().enumerate() {
            let pt0 = Instant::now();
            let mut eng = AvatarEngine::new(seed_of_name(preset.id), false);
            for f in 0..frames_per_preset {
                if f % 10 == 0 {
                    eng.set_state(states[(f / 10) % states.len()]);
                }
                eng.advance(1.0 / 60.0);
                let frame = eng.frame();
                render_avatar_frame(&mut sink, 300.0, 300.0, preset, &frame, &COLORS[0]);
            }
            if r == runs - 1 {
                per_preset_us[pi] = pt0.elapsed().as_secs_f64() * 1e6 / (frames_per_preset as f64);
            }
        }
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1e3;
        black_box(sink.checksum);
        run_ms.push(elapsed_ms);
        if r == runs - 1 {
            total_alloc_bytes = ALLOC_BYTES.load(Ordering::SeqCst);
            total_alloc_count = ALLOC_COUNT.load(Ordering::SeqCst);
            let peak = PEAK_LIVE_BYTES.load(Ordering::SeqCst);
            let live_after = LIVE_BYTES.load(Ordering::SeqCst);
            peak_live_delta = peak.saturating_sub(live_before);
            retained_live_delta = live_after.saturating_sub(live_before);
        }
    }
    run_ms.sort_by(|a, b| a.total_cmp(b));
    let med_ms = run_ms[runs / 2];
    let med_us_per_frame = (med_ms * 1000.0) / (total_frames as f64);

    // --- Mode B: Full nsh_core::Painter Drawing construction ---
    let mut painter_ms = Vec::with_capacity(runs);
    let mut painter_alloc_bytes = 0usize;
    let mut painter_peak_live = 0usize;
    let mut painter_retained = 0usize;
    for r in 0..runs {
        let live_before = LIVE_BYTES.load(Ordering::SeqCst);
        reset_alloc_counters();
        let t0 = Instant::now();
        let mut op_sum = 0usize;
        for preset in &PRESETS {
            let mut eng = AvatarEngine::new(seed_of_name(preset.id), false);
            for f in 0..frames_per_preset {
                if f % 10 == 0 {
                    eng.set_state(states[(f / 10) % states.len()]);
                }
                eng.advance(1.0 / 60.0);
                let frame = eng.frame();
                let mut sink = PainterSink::new();
                render_avatar_frame(&mut sink, 300.0, 300.0, preset, &frame, &COLORS[0]);
                let drawing = sink.finish().finish();
                op_sum += drawing.ops.len();
                black_box(drawing);
            }
        }
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1e3;
        black_box(op_sum);
        painter_ms.push(elapsed_ms);
        if r == runs - 1 {
            painter_alloc_bytes = ALLOC_BYTES.load(Ordering::SeqCst);
            let peak = PEAK_LIVE_BYTES.load(Ordering::SeqCst);
            let live_after = LIVE_BYTES.load(Ordering::SeqCst);
            painter_peak_live = peak.saturating_sub(live_before);
            painter_retained = live_after.saturating_sub(live_before);
        }
    }
    painter_ms.sort_by(|a, b| a.total_cmp(b));
    let painter_med_ms = painter_ms[runs / 2];
    let painter_us_per_frame = (painter_med_ms * 1000.0) / (total_frames as f64);

    // --- Mode C: the states, over every character of a mode, at a list's size and at the studio's ---
    let state_us = |solid: bool, motion: Motion, side: f64| {
        let bodies = if solid { PRESETS.len() } else { SHAPES.len() };
        let mut sink = HeadlessSink::default();
        let t0 = Instant::now();
        for body in 0..bodies {
            for f in 0..frames_per_preset {
                let time = f as f32 / 20.0;
                paint_motion(&mut sink, side, solid, body, &COLORS[0], motion, time, 0.5);
            }
        }
        black_box(sink.checksum);
        t0.elapsed().as_secs_f64() * 1e6 / (bodies * frames_per_preset) as f64
    };
    state_us(false, Motion::Listening, 32.0);
    state_us(true, Motion::Listening, 32.0);
    let per_motion_us = [false, true].map(|solid| {
        Motion::ALL.map(|m| (m.name(), state_us(solid, m, 32.0), state_us(solid, m, 300.0)))
    });

    let rss = read_rss_bytes();
    let engine_size = std::mem::size_of::<AvatarEngine>();

    // Output JSON for bench/run-bench.ts
    println!("{{");
    println!("  \"runs\": {runs},");
    println!("  \"totalFrames\": {total_frames},");
    println!("  \"engineStructBytes\": {engine_size},");
    println!("  \"headless\": {{");
    println!("    \"medianTotalMs\": {med_ms:.4},");
    println!("    \"medianUsPerFrame\": {med_us_per_frame:.4},");
    println!("    \"fps\": {:.1},", (total_frames as f64) / (med_ms / 1000.0));
    println!("    \"allocBytesTotal\": {total_alloc_bytes},");
    println!("    \"allocCountTotal\": {total_alloc_count},");
    println!("    \"peakLiveDeltaBytes\": {peak_live_delta},");
    println!("    \"retainedLiveDeltaBytes\": {retained_live_delta}");
    println!("  }},");
    println!("  \"painter\": {{");
    println!("    \"medianTotalMs\": {painter_med_ms:.4},");
    println!("    \"medianUsPerFrame\": {painter_us_per_frame:.4},");
    println!("    \"fps\": {:.1},", (total_frames as f64) / (painter_med_ms / 1000.0));
    println!("    \"allocBytesTotal\": {painter_alloc_bytes},");
    println!("    \"allocBytesPerFrame\": {:.1},", (painter_alloc_bytes as f64) / (total_frames as f64));
    println!("    \"peakLiveDeltaBytes\": {painter_peak_live},");
    println!("    \"retainedLiveDeltaBytes\": {painter_retained}");
    println!("  }},");
    println!("  \"perPresetUs\": {{");
    for (i, p) in PRESETS.iter().enumerate() {
        let comma = if i + 1 < PRESETS.len() { "," } else { "" };
        println!("    \"{}\": {:.3}{comma}", p.id, per_preset_us[i]);
    }
    println!("  }},");
    for (mode, per_motion_us) in ["flat", "solid"].into_iter().zip(&per_motion_us) {
        println!("  \"{mode}StatesUs\": {{");
        for (i, (name, small, large)) in per_motion_us.iter().enumerate() {
            let comma = if i + 1 < per_motion_us.len() { "," } else { "" };
            println!("    \"{name}\": {{ \"at32\": {small:.1}, \"at300\": {large:.1} }}{comma}");
        }
        println!("  }},");
    }
    println!("  \"rssBytes\": {rss}");
    println!("}}");
}
