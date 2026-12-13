#!/usr/bin/env bun
/**
 * Generates `ext/etavatar-native/src/data.rs` from the canonical TypeScript/JSON
 * definitions (`src/avatar/presets.ts` and `src/avatar-core/catalogue/*.json`).
 *
 * All presets, colors, faces, clips (with pre-baked blinks and sorted face events),
 * and states are emitted as `const` / `static` tables in `.rodata` — zero runtime
 * JSON parsing and zero heap allocation.
 */

import clipsData from '../src/avatar-core/catalogue/clips.json';
import facesData from '../src/avatar-core/catalogue/faces.json';
import statesData from '../src/avatar-core/catalogue/states.json';
import { COLORS, PRESETS } from '../src/avatar/presets.ts';

const BLINK_SECONDS = 0.26;
const BLINK_SHUT_AT = 0.45;
const BLINK_EASE: [number, number, number, number] = [0.42, 0, 0.58, 1];
const LINEAR_EASE: [number, number, number, number] = [0, 0, 1, 1];

const FACE_NAMES = [
  'neutral',
  'happy',
  'surprised',
  'sad',
  'sleepy',
  'squinted',
  'calm',
  'inspecting',
  'confused',
] as const;

const FACE_SMILES: Record<string, number> = {
  neutral: 0,
  happy: 1,
  surprised: 0,
  sad: -1,
  sleepy: 0.15,
  squinted: -0.1,
  calm: 0.4,
  inspecting: 0,
  confused: -0.35,
};

const FACE_ALIASES: Record<string, string> = {
  thinking: 'sad',
  strange: 'inspecting',
  angry: 'neutral',
  inspect: 'inspecting',
  squint: 'squinted',
  idle: 'neutral',
  smile: 'happy',
  sleep: 'sleepy',
};

const SPINNER_OF_MODE: Record<string, string> = {
  thinking: 'Dots',
  orbit: 'Orbit',
  radar: 'Radar',
  progress: 'Progress',
  spawning: 'Gather',
  dictating: 'Wave',
  sending: 'Send',
  receiving: 'Receive',
  uploading: 'Dock',
  bouncing: 'Ball',
  writing: 'Pencil',
  alerting: 'Bang',
  'powering-down': 'Standby',
};

const SURFACE_ENUM: Record<string, string> = {
  sphere: 'SurfaceType::Sphere',
  mickey: 'SurfaceType::Mickey',
  cursor: 'SurfaceType::Cursor',
  cube: 'SurfaceType::Cube',
  capsule: 'SurfaceType::Capsule',
  cylinder: 'SurfaceType::Cylinder',
  cone: 'SurfaceType::Cone',
  diamond: 'SurfaceType::Diamond',
  trapezoid: 'SurfaceType::Trapezoid',
};

function f(n: number): string {
  if (!Number.isFinite(n)) return '0.0';
  const s = Number(n).toString();
  return s.includes('.') || s.includes('e') || s.includes('E') ? s : `${s}.0`;
}

function parseHexRgb(hex: string): [number, number, number] {
  const h = hex.replace('#', '');
  const r = parseInt(h.slice(0, 2), 16);
  const g = parseInt(h.slice(2, 4), 16);
  const b = parseInt(h.slice(4, 6), 16);
  return [r, g, b];
}

function resolveFaceIdx(name: string): number {
  const key = name.trim().toLowerCase();
  const mapped = FACE_ALIASES[key] ?? key;
  const idx = FACE_NAMES.indexOf(mapped as any);
  return idx >= 0 ? idx : 0;
}

const out: string[] = [];
out.push('//! Auto-generated static catalogue & preset tables (`.rodata`, zero heap).');
out.push('//! Regenerate with: `bun scripts/generate-native-data.ts`');
out.push('#![allow(dead_code, clippy::excessive_precision)]');
out.push('');
out.push('use crate::surfaces::{SurfaceConfig, SurfaceType};');
out.push('');

// --- Colors ---
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct ColorDef {');
out.push('    pub id: &\'static str,');
out.push('    pub body_rgb: [u8; 3],');
out.push('    pub eye_rgb: [u8; 3],');
out.push('}');
out.push('');
out.push(`pub const COLORS: [ColorDef; ${COLORS.length}] = [`);
for (const c of COLORS) {
  const b = parseHexRgb(c.hex);
  const e = parseHexRgb(c.eye);
  out.push(
    `    ColorDef { id: ${JSON.stringify(c.id)}, body_rgb: [${b.join(', ')}], eye_rgb: [${e.join(', ')}] },`
  );
}
out.push('];');
out.push('');
out.push('pub fn color_index(id: &str) -> usize {');
out.push('    match id {');
COLORS.forEach((c, i) => {
  out.push(`        ${JSON.stringify(c.id)} => ${i},`);
});
out.push('        _ => 0,');
out.push('    }');
out.push('}');
out.push('');

// --- Presets ---
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct BodyNodeDef {');
out.push('    pub surface: SurfaceConfig,');
out.push('    pub position: [f64; 3],');
out.push('    pub rotation: [f64; 3],');
out.push('    pub follows_head: bool,');
out.push('}');
out.push('');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct CharacterFaceDef {');
out.push('    pub eye_width: f64,');
out.push('    pub eye_height: f64,');
out.push('    pub eye_gap: f64,');
out.push('    pub eye_shift_y: f64,');
out.push('    pub perspective: f64,');
out.push('}');
out.push('');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct PresetDef {');
out.push('    pub id: &\'static str,');
out.push('    pub primary: SurfaceConfig,');
out.push('    pub nodes: &\'static [BodyNodeDef],');
out.push('    pub face: CharacterFaceDef,');
out.push('}');
out.push('');

function fmtSurface(s: any): string {
  return `SurfaceConfig { kind: ${SURFACE_ENUM[s.type]}, width: ${f(s.width)}, height: ${f(s.height)}, depth: ${f(s.depth)}, roundness: ${f(s.roundness ?? 0)}, morph_roundness: ${f(s.morphRoundness ?? 0)}, tip_roundness: ${f(s.tipRoundness ?? 0)}, base_roundness: ${f(s.baseRoundness ?? 0)}, top_scale: ${f(s.topScale ?? 0.82)}, bottom_scale: ${f(s.bottomScale ?? 1.08)} }`;
}

PRESETS.forEach((p, i) => {
  out.push(`static PRESET_NODES_${i}: [BodyNodeDef; ${p.body.nodes.length}] = [`);
  for (const n of p.body.nodes) {
    out.push(
      `    BodyNodeDef { surface: ${fmtSurface(n.surface)}, position: [${n.position.map(f).join(', ')}], rotation: [${n.rotation.map(f).join(', ')}], follows_head: ${n.followsHead !== false} },`
    );
  }
  out.push('];');
});
out.push('');
out.push(`pub const PRESETS: [PresetDef; ${PRESETS.length}] = [`);
PRESETS.forEach((p, i) => {
  const e = p.face.eyes;
  out.push(`    PresetDef {`);
  out.push(`        id: ${JSON.stringify(p.id)},`);
  out.push(`        primary: ${fmtSurface(p.body.primary)},`);
  out.push(`        nodes: &PRESET_NODES_${i},`);
  out.push(
    `        face: CharacterFaceDef { eye_width: ${f(e.width)}, eye_height: ${f(e.height)}, eye_gap: ${f(e.gap)}, eye_shift_y: ${f(e.shiftY)}, perspective: ${f(p.face.perspective)} },`
  );
  out.push(`    },`);
});
out.push('];');
out.push('');
out.push('pub fn preset_index(id: &str) -> usize {');
out.push('    match id {');
PRESETS.forEach((p, i) => {
  out.push(`        ${JSON.stringify(p.id)} => ${i},`);
});
out.push('        _ => 0,');
out.push('    }');
out.push('}');
out.push('');

// --- Faces ---
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct FaceEye {');
out.push('    pub off: [f64; 2],');
out.push('    pub tilt: f64,');
out.push('    pub wid: f64,');
out.push('    pub lid_y: f64,');
out.push('    pub oval: [f64; 2],');
out.push('    pub oval_mix: f64, // < 0.0 means unset');
out.push('    pub path: [f64; 18],');
out.push('}');
out.push('');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct FaceDef {');
out.push('    pub name: &\'static str,');
out.push('    pub blinks: bool,');
out.push('    pub smile: f64,');
out.push('    pub eyes: [FaceEye; 2],');
out.push('}');
out.push('');
out.push(`pub const FACES: [FaceDef; ${FACE_NAMES.length}] = [`);
for (const name of FACE_NAMES) {
  const fd = (facesData as any)[name];
  const fmtEye = (e: any) =>
    `FaceEye { off: [${f(e.off[0])}, ${f(e.off[1])}], tilt: 0.0, wid: ${f(e.wid)}, lid_y: 1.0, oval: [${f(e.oval[0])}, ${f(e.oval[1])}], oval_mix: -1.0, path: [${e.path.map(f).join(', ')}] }`;
  out.push(`    FaceDef {`);
  out.push(`        name: ${JSON.stringify(name)},`);
  out.push(`        blinks: ${fd.blinks},`);
  out.push(`        smile: ${f(FACE_SMILES[name] ?? 0)},`);
  out.push(`        eyes: [${fmtEye(fd.eyes[0])}, ${fmtEye(fd.eyes[1])}],`);
  out.push(`    },`);
}
out.push('];');
out.push('');
out.push('pub const FACE_INSPECTING: u8 = 7;');
out.push('');
out.push('pub fn resolve_face_index(name: &str) -> u8 {');
out.push('    match name.trim() {');
FACE_NAMES.forEach((n, i) => out.push(`        ${JSON.stringify(n)} => ${i},`));
for (const [alias, target] of Object.entries(FACE_ALIASES)) {
  out.push(`        ${JSON.stringify(alias)} => ${FACE_NAMES.indexOf(target as any)},`);
}
out.push('        other => {');
out.push('            let lower = other.to_ascii_lowercase();');
out.push('            match lower.as_str() {');
FACE_NAMES.forEach((n, i) => out.push(`                ${JSON.stringify(n)} => ${i},`));
for (const [alias, target] of Object.entries(FACE_ALIASES)) {
  out.push(`                ${JSON.stringify(alias)} => ${FACE_NAMES.indexOf(target as any)},`);
}
out.push('                _ => 0,');
out.push('            }');
out.push('        }');
out.push('    }');
out.push('}');
out.push('');

// --- Clips ---
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct Key1 { pub t: f64, pub v: f64, pub ease: [f64; 4] }');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct Key2 { pub t: f64, pub v: [f64; 2], pub ease: [f64; 4] }');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct Key3 { pub t: f64, pub v: [f64; 3], pub ease: [f64; 4] }');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct FaceEvent { pub t: f64, pub face: u8 }');
out.push('');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct ClipDef {');
out.push('    pub name: &\'static str,');
out.push('    pub duration: f64,');
out.push('    pub squash_anchor: f64,');
out.push('    pub rest_time: f64,');
out.push('    pub has_inspect: bool,');
out.push('    pub inspect_bias: f64,');
out.push('    pub inspect_follow: bool,');
out.push('    pub position: &\'static [Key2],');
out.push('    pub rotation: &\'static [Key3],');
out.push('    pub squash: &\'static [Key2],');
out.push('    pub scale: &\'static [Key1],');
out.push('    pub lids: &\'static [Key1],');
out.push('    pub opacity: &\'static [Key1],');
out.push('    pub eye_size: &\'static [Key1],');
out.push('    pub events: &\'static [FaceEvent],');
out.push('}');
out.push('');

const clipList = clipsData as any[];
const clipNameToIdx = new Map<string, number>();
clipList.forEach((c, i) => clipNameToIdx.set(c.name, i));

function fmtEase(e?: number[]): string {
  const a = e ?? LINEAR_EASE;
  return `[${a.map(f).join(', ')}]`;
}

clipList.forEach((c, i) => {
  const tr = c.tracks ?? {};
  const emitK1 = (suffix: string, arr: any[]) => {
    out.push(`static C${i}_${suffix}: [Key1; ${arr.length}] = [`);
    for (const k of arr) {
      out.push(`    Key1 { t: ${f(k.t)}, v: ${f(k.v[0])}, ease: ${fmtEase(k.ease)} },`);
    }
    out.push('];');
  };
  const emitK2 = (suffix: string, arr: any[]) => {
    out.push(`static C${i}_${suffix}: [Key2; ${arr.length}] = [`);
    for (const k of arr) {
      out.push(
        `    Key2 { t: ${f(k.t)}, v: [${f(k.v[0])}, ${f(k.v[1])}], ease: ${fmtEase(k.ease)} },`
      );
    }
    out.push('];');
  };
  const emitK3 = (suffix: string, arr: any[]) => {
    out.push(`static C${i}_${suffix}: [Key3; ${arr.length}] = [`);
    for (const k of arr) {
      out.push(
        `    Key3 { t: ${f(k.t)}, v: [${f(k.v[0])}, ${f(k.v[1])}, ${f(k.v[2])}], ease: ${fmtEase(k.ease)} },`
      );
    }
    out.push('];');
  };

  // Pre-bake blink expression keys into lids + sorted face events (matches player.ts `prepare`)
  const lids: any[] = [...(tr.lids ?? [])];
  const events: { t: number; face: number }[] = [];
  for (const key of tr.expression ?? []) {
    if (key.v === 'blink') {
      lids.push(
        { t: key.t, v: [0], ease: BLINK_EASE },
        { t: key.t + BLINK_SECONDS * BLINK_SHUT_AT, v: [1], ease: BLINK_EASE },
        { t: key.t + BLINK_SECONDS, v: [0], ease: BLINK_EASE }
      );
    } else {
      events.push({ t: key.t, face: resolveFaceIdx(key.v) });
    }
  }
  lids.sort((a, b) => a.t - b.t);
  events.sort((a, b) => a.t - b.t);

  if (tr.position?.length) emitK2('POS', tr.position);
  if (tr.rotation?.length) emitK3('ROT', tr.rotation);
  if (tr.squash?.length) emitK2('SQ', tr.squash);
  if (tr.scale?.length) emitK1('SC', tr.scale);
  if (lids.length) emitK1('LIDS', lids);
  if (tr.opacity?.length) emitK1('OP', tr.opacity);
  if (tr.eyeSize?.length) emitK1('ES', tr.eyeSize);
  if (events.length) {
    out.push(`static C${i}_EV: [FaceEvent; ${events.length}] = [`);
    for (const ev of events) {
      out.push(`    FaceEvent { t: ${f(ev.t)}, face: ${ev.face} },`);
    }
    out.push('];');
  }
});

out.push('');
out.push(`pub const CLIPS: [ClipDef; ${clipList.length}] = [`);
clipList.forEach((c, i) => {
  const tr = c.tracks ?? {};
  const hasLids =
    (tr.lids?.length ?? 0) > 0 || (tr.expression ?? []).some((k: any) => k.v === 'blink');
  const hasEv = (tr.expression ?? []).some((k: any) => k.v !== 'blink');
  out.push(`    ClipDef {`);
  out.push(`        name: ${JSON.stringify(c.name)},`);
  out.push(`        duration: ${f(c.duration)},`);
  out.push(`        squash_anchor: ${f(c.squashAnchor ?? 0)},`);
  out.push(`        rest_time: ${f(c.workArea?.start ?? 0)},`);
  out.push(`        has_inspect: ${Boolean(c.inspect)},`);
  out.push(`        inspect_bias: ${f(c.inspect?.bias ?? 0)},`);
  out.push(`        inspect_follow: ${Boolean(c.inspect?.follow)},`);
  out.push(`        position: ${tr.position?.length ? `&C${i}_POS` : '&[]'},`);
  out.push(`        rotation: ${tr.rotation?.length ? `&C${i}_ROT` : '&[]'},`);
  out.push(`        squash: ${tr.squash?.length ? `&C${i}_SQ` : '&[]'},`);
  out.push(`        scale: ${tr.scale?.length ? `&C${i}_SC` : '&[]'},`);
  out.push(`        lids: ${hasLids ? `&C${i}_LIDS` : '&[]'},`);
  out.push(`        opacity: ${tr.opacity?.length ? `&C${i}_OP` : '&[]'},`);
  out.push(`        eye_size: ${tr.eyeSize?.length ? `&C${i}_ES` : '&[]'},`);
  out.push(`        events: ${hasEv ? `&C${i}_EV` : '&[]'},`);
  out.push(`    },`);
});
out.push('];');
out.push('');

// --- States & Bag groups ---
const stateEntries = Object.entries((statesData as any).states) as [string, any][];
const stateNameToIdx = new Map<string, number>();
stateEntries.forEach(([name], i) => stateNameToIdx.set(name, i));

const bagKeyToIdx = new Map<string, number>();
const bagLists: number[][] = [];
function getBagGroup(clipNames: string[]): number {
  const key = clipNames.join('|');
  let id = bagKeyToIdx.get(key);
  if (id === undefined) {
    id = bagLists.length;
    bagKeyToIdx.set(key, id);
    bagLists.push(clipNames.map((n) => clipNameToIdx.get(n) ?? 0));
  }
  return id;
}

const stateDefs = stateEntries.map(([name, def]) => {
  const bagGroup = getBagGroup(def.clips);
  const compactBagGroup = def.compactClips ? getBagGroup(def.compactClips) : -1;
  const nextIdx = def.next !== undefined ? (stateNameToIdx.get(def.next) ?? -1) : -1;
  const faceIdx = def.face !== undefined ? resolveFaceIdx(def.face) : -1;
  const morphName = def.morph ?? null;
  const spinner = morphName ? (SPINNER_OF_MODE[morphName] ?? null) : null;
  return {
    name,
    bagGroup,
    compactBagGroup,
    faceIdx,
    morphName,
    spinner,
    nextIdx,
    holdSeconds: def.holdSeconds ?? -1,
  };
});

out.push('#[derive(Debug, Clone, Copy, PartialEq, Eq)]');
out.push('pub enum SpinnerPattern {');
out.push('    Dots, Orbit, Radar, Progress, Gather, Wave, Send, Receive, Dock, Ball, Pencil, Bang, Standby,');
out.push('}');
out.push('');
out.push(`pub const BAG_COUNT: usize = ${bagLists.length};`);
out.push('pub const MAX_BAG_LEN: usize = 6;');
out.push('');
bagLists.forEach((list, i) => {
  out.push(`static BAG_${i}: [u8; ${list.length}] = [${list.join(', ')}];`);
});
out.push(`pub const BAG_LISTS: [&'static [u8]; ${bagLists.length}] = [`);
bagLists.forEach((_, i) => out.push(`    &BAG_${i},`));
out.push('];');
out.push('');
out.push('#[derive(Debug, Clone, Copy)]');
out.push('pub struct StateDef {');
out.push('    pub name: &\'static str,');
out.push('    pub bag_group: u8,');
out.push('    pub compact_bag_group: i8,');
out.push('    pub face: i8, // -1 = none');
out.push('    pub morph: Option<&\'static str>,');
out.push('    pub spinner: Option<SpinnerPattern>,');
out.push('    pub next_state: i8, // -1 = none');
out.push('    pub hold_seconds: f64, // < 0.0 = none');
out.push('}');
out.push('');
out.push(`pub const STATES: [StateDef; ${stateDefs.length}] = [`);
for (const s of stateDefs) {
  out.push(`    StateDef {`);
  out.push(`        name: ${JSON.stringify(s.name)},`);
  out.push(`        bag_group: ${s.bagGroup},`);
  out.push(`        compact_bag_group: ${s.compactBagGroup},`);
  out.push(`        face: ${s.faceIdx},`);
  out.push(`        morph: ${s.morphName ? `Some(${JSON.stringify(s.morphName)})` : 'None'},`);
  out.push(
    `        spinner: ${s.spinner ? `Some(SpinnerPattern::${s.spinner})` : 'None'},`
  );
  out.push(`        next_state: ${s.nextIdx},`);
  out.push(`        hold_seconds: ${f(s.holdSeconds)},`);
  out.push(`    },`);
}
out.push('];');
out.push('');
out.push('pub fn resolve_state_index(name: &str) -> Option<u8> {');
out.push('    let canonical = match name {');
out.push('        "dots" => "thinking",');
out.push('        "radar" => "searching",');
out.push('        "orbit" => "waiting",');
out.push('        "loading" => "progress",');
out.push('        other => other,');
out.push('    };');
out.push('    match canonical {');
stateDefs.forEach((s, i) => {
  out.push(`        ${JSON.stringify(s.name)} => Some(${i}),`);
});
out.push('        _ => None,');
out.push('    }');
out.push('}');

await Bun.write('ext/etavatar-native/src/data.rs', out.join('\n') + '\n');
console.log(
  `Generated ext/etavatar-native/src/data.rs (${COLORS.length} colors, ${PRESETS.length} presets, ${FACE_NAMES.length} faces, ${clipList.length} clips, ${stateDefs.length} states, ${bagLists.length} bags)`
);
