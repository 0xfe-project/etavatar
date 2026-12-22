/**
 * The flat silhouettes the avatar is drawn with, by id and label. Their outlines live in the
 * native crate (`src/shapes.rs`), written by `scripts/generate-shape-data.ts`.
 * The first nine are the silhouettes of etavatar's first version; the rest were added to them.
 */

export type ShapeId =
  | 'claude'
  | 'circle'
  | 'pebble'
  | 'squircle'
  | 'capsule'
  | 'triangle'
  | 'hexagon'
  | 'cloud'
  | 'droplet'
  | 'bear'
  | 'ghost'
  | 'bean'
  | 'flower'
  | 'diamond'
  | 'leaf'
  | 'onigiri'
  | 'chicken'
  | 'dog'
  | 'lemon'
  | 'frog';

export interface AvatarShape {
  id: ShapeId;
  label: string;
}

export const SHAPES: AvatarShape[] = [
  { id: 'claude', label: '花瓣' },
  { id: 'circle', label: '圆形' },
  { id: 'pebble', label: '鹅卵石' },
  { id: 'squircle', label: '方圆' },
  { id: 'capsule', label: '胶囊' },
  { id: 'triangle', label: '三角' },
  { id: 'hexagon', label: '六边形' },
  { id: 'cloud', label: '云朵' },
  { id: 'droplet', label: '水滴' },
  { id: 'bear', label: '小熊' },
  { id: 'ghost', label: '幽灵' },
  { id: 'bean', label: '豆子' },
  { id: 'flower', label: '花朵' },
  { id: 'diamond', label: '菱形' },
  { id: 'leaf', label: '叶子' },
  { id: 'onigiri', label: '饭团' },
  { id: 'chicken', label: '叮咚鸡' },
  { id: 'dog', label: '大狗' },
  { id: 'lemon', label: '柠檬' },
  { id: 'frog', label: '青蛙' },
];

export const SHAPE_BY_ID = new Map<string, AvatarShape>(SHAPES.map((s) => [s.id, s]));
export const DEFAULT_SHAPE: ShapeId = 'claude';
