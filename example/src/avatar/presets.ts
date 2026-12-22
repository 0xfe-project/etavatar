import { DEFAULT_SHAPE, SHAPE_BY_ID, type ShapeId } from './shapes.js';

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
  | 'onee'
  | 'chicken'
  | 'dog'
  | 'lemon'
  | 'frog';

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
  { id: 'chicken', label: '叮咚鸡' },
  { id: 'dog', label: '大狗' },
  { id: 'lemon', label: '柠檬' },
  { id: 'frog', label: '奶呱' },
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
  chicken: 'chicken',
  dog: 'dog',
  lemon: 'lemon',
  frog: 'frog',
};

/** The 3D preset of each flat silhouette. */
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
  chicken: 'chicken',
  dog: 'dog',
  lemon: 'lemon',
  frog: 'frog',
};

export function mapPresetForMode(current: AvatarPresetId, targetMode: AvatarMode): AvatarPresetId {
  if (targetMode === '3d') {
    if (PRESET_BY_ID.has(current)) return current as PresetId;
    return SHAPE_TO_V2_PRESET[current as ShapeId] ?? DEFAULT_PRESET;
  }
  if (SHAPE_BY_ID.has(current)) return current as ShapeId;
  return V2_PRESET_TO_SHAPE[current as PresetId] ?? DEFAULT_SHAPE;
}
