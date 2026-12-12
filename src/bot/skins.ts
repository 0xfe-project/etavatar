import { TAU } from './math';
import {
  PROFILE_SAMPLES,
  hullOfCircles,
  profileFromPolygon,
  regularPolygonProfile,
  superellipseProfile,
  unionOfCirclesProfile,
} from './shape';

export type ShapeId =
  | 'claude'
  | 'circle'
  | 'pebble'
  | 'squircle'
  | 'capsule'
  | 'triangle'
  | 'hexagon'
  | 'cloud'
  | 'droplet';

export interface BotShape {
  id: ShapeId;
  label: string;
  radii: number[];
}

function normalize(radii: number[], max = 1): number[] {
  const peak = Math.max(...radii);
  if (peak <= 0) return radii;
  const k = max / peak;
  return radii.map((r) => r * k);
}

const ANGLES = Array.from({ length: PROFILE_SAMPLES }, (_, i) => (i / PROFILE_SAMPLES) * TAU);

// Claude-inspired rounded 8-lobe silhouette: central disc + 8 evenly-spaced round nubs
const claude = normalize(
  unionOfCirclesProfile([
    { x: 0, y: 0, r: 0.78 },
    ...Array.from({ length: 8 }, (_, k) => {
      const a = ((k + 0.5) / 8) * TAU;
      return { x: Math.cos(a) * 0.8, y: Math.sin(a) * 0.8, r: 0.24 };
    }),
  ]),
  1.06
);

const pebble = normalize(
  ANGLES.map((a) => 1 + 0.075 * Math.cos(2 * a + 0.5) + 0.035 * Math.cos(3 * a + 2.1)),
  1.02
);

const cloud = normalize(
  unionOfCirclesProfile([
    { x: -0.44, y: 0.2, r: 0.54 },
    { x: 0.46, y: 0.2, r: 0.5 },
    { x: 0.02, y: 0.3, r: 0.6 },
    { x: -0.24, y: -0.3, r: 0.48 },
    { x: 0.3, y: -0.24, r: 0.44 },
  ]),
  1.02
);

const droplet = normalize(
  profileFromPolygon(hullOfCircles(0, 0.28, 0.66, 0, -0.96, 0.05), 0, 0),
  1.04
);

const capsule = profileFromPolygon(hullOfCircles(-0.42, 0, 0.62, 0.42, 0, 0.62), 0, 0);

export const SHAPES: BotShape[] = [
  { id: 'claude', label: '花瓣', radii: claude },
  { id: 'circle', label: '圆形', radii: new Array(PROFILE_SAMPLES).fill(1) },
  { id: 'pebble', label: '鹅卵石', radii: pebble },
  { id: 'squircle', label: '方圆', radii: normalize(superellipseProfile(4.2), 1.14) },
  { id: 'capsule', label: '胶囊', radii: capsule },
  { id: 'triangle', label: '三角', radii: regularPolygonProfile(3, 1.12, 0.34, -90) },
  { id: 'hexagon', label: '六边形', radii: regularPolygonProfile(6, 1.04, 0.26, 0) },
  { id: 'cloud', label: '云朵', radii: cloud },
  { id: 'droplet', label: '水滴', radii: droplet },
];

export const SHAPE_BY_ID = new Map<string, BotShape>(SHAPES.map((s) => [s.id, s]));
export const DEFAULT_SHAPE: ShapeId = 'claude';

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

export interface BotColor {
  id: ColorId;
  label: string;
  /** Main swatch & midtone */
  hex: string;
  /** Warm top-left highlight for faux-3D volume */
  highlight: string;
  /** Saturated cool-shifted shadow (never muddy gray) */
  shadow: string;
  /** Soft ambient bounce light along the bottom-right rim */
  rim: string;
  /** Minimal capsule eye fill */
  eye: string;
  /** Soft drop shadow tint under the body */
  dropShadow: string;
}

export const COLORS: BotColor[] = [
  {
    id: 'coral',
    label: '珊瑚橘',
    hex: '#E67E58',
    highlight: '#FFAE8C',
    shadow: '#B84A2E',
    rim: '#FFC6A8',
    eye: '#181414',
    dropShadow: 'rgba(184, 74, 46, 0.24)',
  },
  {
    id: 'strawberry',
    label: '草莓粉',
    hex: '#F45D8B',
    highlight: '#FF9AB8',
    shadow: '#B9295B',
    rim: '#FFC2D6',
    eye: '#1A1216',
    dropShadow: 'rgba(185, 41, 91, 0.24)',
  },
  {
    id: 'tangerine',
    label: '活力橙',
    hex: '#F78E28',
    highlight: '#FFC26B',
    shadow: '#C2550A',
    rim: '#FFD699',
    eye: '#1A1410',
    dropShadow: 'rgba(194, 85, 10, 0.24)',
  },
  {
    id: 'lemon',
    label: '柠檬黄',
    hex: '#F6C927',
    highlight: '#FFF08A',
    shadow: '#C68B06',
    rim: '#FFF5B3',
    eye: '#1B180E',
    dropShadow: 'rgba(198, 139, 6, 0.22)',
  },
  {
    id: 'mint',
    label: '薄荷绿',
    hex: '#36CC92',
    highlight: '#82F2C3',
    shadow: '#148A62',
    rim: '#B5FCE0',
    eye: '#101A16',
    dropShadow: 'rgba(20, 138, 98, 0.24)',
  },
  {
    id: 'sky',
    label: '晴空蓝',
    hex: '#3E92F7',
    highlight: '#8AC5FF',
    shadow: '#1B56B8',
    rim: '#BDDCFF',
    eye: '#10151E',
    dropShadow: 'rgba(27, 86, 184, 0.24)',
  },
  {
    id: 'grape',
    label: '葡萄紫',
    hex: '#8C5CF7',
    highlight: '#C2A3FF',
    shadow: '#542BB8',
    rim: '#DAC7FF',
    eye: '#15111E',
    dropShadow: 'rgba(84, 43, 184, 0.24)',
  },
  {
    id: 'berry',
    label: '莓果红',
    hex: '#EA4B52',
    highlight: '#FF8A8F',
    shadow: '#A81C2C',
    rim: '#FFB5BA',
    eye: '#1A1112',
    dropShadow: 'rgba(168, 28, 44, 0.24)',
  },
  {
    id: 'obsidian',
    label: '曜石黑',
    hex: '#22242C',
    highlight: '#4A4E5E',
    shadow: '#0D0E12',
    rim: '#686E82',
    eye: '#F5F6FA',
    dropShadow: 'rgba(13, 14, 18, 0.3)',
  },
];

export const COLOR_BY_ID = new Map<string, BotColor>(COLORS.map((c) => [c.id, c]));
export const DEFAULT_COLOR: ColorId = 'coral';

export function encodeAvatarSeed(shape: ShapeId, color: ColorId): string {
  return `etavatar:v1:${shape}:${color}`;
}
