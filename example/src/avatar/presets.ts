import { DEFAULT_SHAPE, SHAPE_BY_ID, SHAPES, type ShapeId } from './shapes.js';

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

export function encodeAvatarSeed(shape: ShapeId, color: ColorId): string {
  return `etavatar:v3:${shape}:${color}`;
}

/** The 3D presets of the second version, and the silhouettes that take their place. */
const V2_PRESET_TO_SHAPE: Record<string, ShapeId> = {
  sunee: 'claude',
  strobi: 'circle',
  cloudee: 'cloud',
  cubee: 'squircle',
  citrus: 'droplet',
  nova: 'capsule',
  freddy: 'bear',
  kirby: 'pebble',
  onee: 'onigiri',
};

function fnv1a(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

/**
 * The shape and colour a seed names. `etavatar:v3` and `etavatar:v1` seeds name a shape directly,
 * `etavatar:v2` seeds a 3D preset, mapped to its silhouette; any other string is hashed into a shape
 * and a colour of a random draw.
 */
export function decodeAvatarSeed(seed?: string | null): { shape: ShapeId; color: ColorId } {
  if (!seed) return { shape: DEFAULT_SHAPE, color: DEFAULT_COLOR };
  const parts = seed.split(':');
  if (parts[0] === 'etavatar' && parts.length >= 4) {
    const color = COLOR_BY_ID.has(parts[3]!) ? (parts[3] as ColorId) : DEFAULT_COLOR;
    if (parts[1] === 'v3' || parts[1] === 'v1') {
      const shape = SHAPE_BY_ID.has(parts[2]!) ? (parts[2] as ShapeId) : DEFAULT_SHAPE;
      return { shape, color };
    }
    if (parts[1] === 'v2') {
      return { shape: V2_PRESET_TO_SHAPE[parts[2]!] ?? DEFAULT_SHAPE, color };
    }
  }
  const h = fnv1a(seed);
  const shape = SHAPES[h % SHAPES.length]!.id;
  const color = RANDOM_COLORS[Math.floor(h / SHAPES.length) % RANDOM_COLORS.length]!.id;
  return { shape, color };
}
