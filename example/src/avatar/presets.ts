import { DEFAULT_SHAPE, SHAPE_BY_ID, SHAPES, type ShapeId } from './shapes.js';

export type AvatarMode = '3d' | '2d';
export const DEFAULT_MODE: AvatarMode = '3d';

export type PresetId =
  | 'sunee'
  | 'strobi'
  | 'kirby'
  | 'cubee'
  | 'nova'
  | 'triangle'
  | 'hexagon'
  | 'cloudee'
  | 'citrus'
  | 'freddy'
  | 'ghost'
  | 'bean'
  | 'flower'
  | 'diamond'
  | 'leaf'
  | 'onee';

export type AvatarPresetId = PresetId | ShapeId;

export interface AvatarPreset {
  id: PresetId;
  label: string;
}

export const PRESETS: AvatarPreset[] = [
  { id: 'sunee', label: '太阳花' },
  { id: 'strobi', label: '圆球' },
  { id: 'kirby', label: '团子' },
  { id: 'cubee', label: '方糖' },
  { id: 'nova', label: '胶囊' },
  { id: 'triangle', label: '三角' },
  { id: 'hexagon', label: '六边形' },
  { id: 'cloudee', label: '云朵' },
  { id: 'citrus', label: '水滴' },
  { id: 'freddy', label: '小熊' },
  { id: 'ghost', label: '幽灵' },
  { id: 'bean', label: '豆子' },
  { id: 'flower', label: '花朵' },
  { id: 'diamond', label: '菱形' },
  { id: 'leaf', label: '叶子' },
  { id: 'onee', label: '饭团' },
];

export const PRESET_BY_ID = new Map<string, AvatarPreset>(PRESETS.map((p) => [p.id, p]));
export const DEFAULT_PRESET: PresetId = 'sunee';

export type ColorId =
  | 'coral'
  | 'strawberry'
  | 'tangerine'
  | 'lemon'
  | 'mint'
  | 'sky'
  | 'grape'
  | 'berry'
  | 'obsidian';

export interface AvatarColor {
  id: ColorId;
  label: string;
  /** Main swatch & midtone */
  hex: `#${string}`;
}

export const COLORS: AvatarColor[] = [
  { id: 'coral', label: '珊瑚橘', hex: '#E67E58' },
  { id: 'strawberry', label: '草莓粉', hex: '#F45D8B' },
  { id: 'tangerine', label: '活力橙', hex: '#F78E28' },
  { id: 'lemon', label: '柠檬黄', hex: '#F6C927' },
  { id: 'mint', label: '薄荷绿', hex: '#36CC92' },
  { id: 'sky', label: '晴空蓝', hex: '#3E92F7' },
  { id: 'grape', label: '葡萄紫', hex: '#8C5CF7' },
  { id: 'berry', label: '莓果红', hex: '#EA4B52' },
  { id: 'obsidian', label: '曜石黑', hex: '#22242C' },
];

export const COLOR_BY_ID = new Map<string, AvatarColor>(COLORS.map((c) => [c.id, c]));
export const DEFAULT_COLOR: ColorId = 'coral';

/** The colours a random draw takes: all but obsidian, the ink tone. */
export const RANDOM_COLORS: AvatarColor[] = COLORS.filter((c) => c.id !== 'obsidian');

/** The flat silhouette of each 3D preset. */
export const V2_PRESET_TO_SHAPE: Record<PresetId, ShapeId> = {
  sunee: 'claude',
  strobi: 'circle',
  kirby: 'pebble',
  cubee: 'squircle',
  nova: 'capsule',
  triangle: 'triangle',
  hexagon: 'hexagon',
  cloudee: 'cloud',
  citrus: 'droplet',
  freddy: 'bear',
  ghost: 'ghost',
  bean: 'bean',
  flower: 'flower',
  diamond: 'diamond',
  leaf: 'leaf',
  onee: 'onigiri',
};

/** The 3D preset closest to each flat silhouette. */
export const SHAPE_TO_V2_PRESET: Record<ShapeId, PresetId> = {
  claude: 'sunee',
  circle: 'strobi',
  pebble: 'kirby',
  squircle: 'cubee',
  capsule: 'nova',
  triangle: 'triangle',
  hexagon: 'hexagon',
  cloud: 'cloudee',
  droplet: 'citrus',
  bear: 'freddy',
  ghost: 'ghost',
  bean: 'bean',
  flower: 'flower',
  diamond: 'diamond',
  leaf: 'leaf',
  onigiri: 'onee',
  chicken: 'kirby',
  dog: 'freddy',
  lemon: 'citrus',
  frog: 'freddy',
};

export function mapPresetForMode(current: AvatarPresetId, targetMode: AvatarMode): AvatarPresetId {
  if (targetMode === '3d') {
    if (PRESET_BY_ID.has(current)) return current as PresetId;
    return SHAPE_TO_V2_PRESET[current as ShapeId] ?? DEFAULT_PRESET;
  }
  if (SHAPE_BY_ID.has(current)) return current as ShapeId;
  return V2_PRESET_TO_SHAPE[current as PresetId] ?? DEFAULT_SHAPE;
}

export function encodeAvatarSeed(
  preset: AvatarPresetId,
  color: ColorId,
  mode: AvatarMode = '2d'
): string {
  return mode === '3d' ? `etavatar:v2:${preset}:${color}` : `etavatar:v3:${preset}:${color}`;
}

/** A seed that names no shape draws one of the first ones, so that it keeps its look when shapes are added. */
const DRAWN_SHAPES = SHAPES.slice(0, 16);

/**
 * FNV-1a, finished with murmur3's `fmix32` so every character reaches the low bits a shape is
 * picked from: without it, the shape of a seed depends only on the low four bits of each character.
 */
function hashSeed(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  h ^= h >>> 16;
  h = Math.imul(h, 0x85ebca6b);
  h ^= h >>> 13;
  h = Math.imul(h, 0xc2b2ae35);
  h ^= h >>> 16;
  return h >>> 0;
}

/**
 * The mode, preset/shape and colour a seed names.
 * - `etavatar:v2:<preset>:<color>` -> 3D mode
 * - `etavatar:v3:<shape>:<color>` / `etavatar:v1:<shape>:<color>` -> 2D mode
 * - Any other string is hashed deterministically.
 */
export function decodeAvatarSeed(seed?: string | null): {
  mode: AvatarMode;
  preset: AvatarPresetId;
  shape: ShapeId;
  color: ColorId;
} {
  if (!seed) {
    return { mode: DEFAULT_MODE, preset: DEFAULT_PRESET, shape: DEFAULT_SHAPE, color: DEFAULT_COLOR };
  }
  const parts = seed.split(':');
  if (parts[0] === 'etavatar' && parts.length >= 4) {
    const color = COLOR_BY_ID.has(parts[3]!) ? (parts[3] as ColorId) : DEFAULT_COLOR;
    if (parts[1] === 'v2') {
      const preset = PRESET_BY_ID.has(parts[2]!) ? (parts[2] as PresetId) : DEFAULT_PRESET;
      return { mode: '3d', preset, shape: V2_PRESET_TO_SHAPE[preset], color };
    }
    if (parts[1] === 'v3' || parts[1] === 'v1') {
      const shape = SHAPE_BY_ID.has(parts[2]!) ? (parts[2] as ShapeId) : DEFAULT_SHAPE;
      return { mode: '2d', preset: shape, shape, color };
    }
  }
  const h = hashSeed(seed);
  const shape = DRAWN_SHAPES[h % DRAWN_SHAPES.length]!.id;
  const color = RANDOM_COLORS[Math.floor(h / DRAWN_SHAPES.length) % RANDOM_COLORS.length]!.id;
  return { mode: '2d', preset: shape, shape, color };
}
