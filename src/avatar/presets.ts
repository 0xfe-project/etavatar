export type PresetId =
  | 'sunee'
  | 'strobi'
  | 'cloudee'
  | 'cubee'
  | 'citrus'
  | 'nova'
  | 'freddy'
  | 'kirby'
  | 'onee';

export interface AvatarPreset {
  id: PresetId;
  label: string;
}

export const PRESETS: AvatarPreset[] = [
  { id: 'sunee', label: '太阳花' },
  { id: 'strobi', label: '圆球' },
  { id: 'cloudee', label: '云朵' },
  { id: 'cubee', label: '方糖' },
  { id: 'citrus', label: '水滴' },
  { id: 'nova', label: '胶囊' },
  { id: 'freddy', label: '小熊' },
  { id: 'kirby', label: '团子' },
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

export function encodeAvatarSeed(preset: PresetId, color: ColorId): string {
  return `etavatar:v2:${preset}:${color}`;
}

const V1_SHAPE_TO_V2: Record<string, PresetId> = {
  claude: 'sunee',
  circle: 'strobi',
  pebble: 'kirby',
  squircle: 'cubee',
  capsule: 'nova',
  triangle: 'onee',
  hexagon: 'freddy',
  cloud: 'cloudee',
  droplet: 'citrus',
};

function fnv1a(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

export function decodeAvatarSeed(seed?: string | null): { preset: PresetId; color: ColorId } {
  if (!seed) return { preset: DEFAULT_PRESET, color: DEFAULT_COLOR };
  const parts = seed.split(':');
  if (parts[0] === 'etavatar' && parts[1] === 'v2' && parts.length >= 4) {
    const preset = PRESET_BY_ID.has(parts[2]!) ? (parts[2] as PresetId) : DEFAULT_PRESET;
    const color = COLOR_BY_ID.has(parts[3]!) ? (parts[3] as ColorId) : DEFAULT_COLOR;
    return { preset, color };
  }
  if (parts[0] === 'etavatar' && parts[1] === 'v1' && parts.length >= 4) {
    const preset = V1_SHAPE_TO_V2[parts[2]!] ?? DEFAULT_PRESET;
    const color = COLOR_BY_ID.has(parts[3]!) ? (parts[3] as ColorId) : DEFAULT_COLOR;
    return { preset, color };
  }
  const h = fnv1a(seed);
  const preset = PRESETS[h % PRESETS.length]!.id;
  const color = COLORS[Math.floor(h / PRESETS.length) % COLORS.length]!.id;
  return { preset, color };
}
