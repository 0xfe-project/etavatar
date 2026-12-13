import type { AvatarBodyDefinition, AvatarCharacter, CharacterFace, HexColor } from '../avatar-core/index.js';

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
  source: string;
  body: AvatarBodyDefinition;
  face: CharacterFace;
}

export const PRESETS: AvatarPreset[] = [
  {
    "id": "sunee",
    "label": "太阳花",
    "source": "Sunee",
    "body": {
      "primary": {
        "type": "sphere",
        "width": 182.957,
        "height": 185.548,
        "depth": 100.012,
        "roundness": 1
      },
      "nodes": [
        {
          "surface": {
            "type": "sphere",
            "width": 60,
            "height": 60,
            "depth": 24.375,
            "roundness": 1
          },
          "position": [
            -94.483,
            -95.446,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 59.579,
            "height": 59.579,
            "depth": 24.204,
            "roundness": 1
          },
          "position": [
            -6.44,
            -133.984,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 81.6,
            "height": 81.6,
            "depth": 33.15,
            "roundness": 1
          },
          "position": [
            89.091,
            -114.301,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 70.121,
            "height": 70.121,
            "depth": 28.487,
            "roundness": 1
          },
          "position": [
            132.248,
            -11.705,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 61.898,
            "height": 61.898,
            "depth": 25.147,
            "roundness": 1
          },
          "position": [
            -138.134,
            -1.185,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 61.113,
            "height": 61.113,
            "depth": 24.828,
            "roundness": 1
          },
          "position": [
            -103.294,
            92.404,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 61.726,
            "height": 61.726,
            "depth": 25.077,
            "roundness": 1
          },
          "position": [
            -2.488,
            133.07,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 64.117,
            "height": 64.117,
            "depth": 26.048,
            "roundness": 1
          },
          "position": [
            109.542,
            83.984,
            -10.398
          ],
          "rotation": [
            0,
            0,
            0
          ]
        }
      ]
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": -0.077
      },
      "perspective": 1
    }
  },
  {
    "id": "strobi",
    "label": "圆球",
    "source": "Strobi",
    "body": {
      "primary": {
        "type": "sphere",
        "width": 240,
        "height": 240,
        "depth": 240.037,
        "roundness": 1
      },
      "nodes": []
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": -0.058
      },
      "perspective": 1
    }
  },
  {
    "id": "cloudee",
    "label": "云朵",
    "source": "Cloudee",
    "body": {
      "primary": {
        "type": "sphere",
        "width": 159.787,
        "height": 159.787,
        "depth": 159.78,
        "roundness": 1
      },
      "nodes": [
        {
          "surface": {
            "type": "sphere",
            "width": 81.6,
            "height": 81.6,
            "depth": 81.6,
            "roundness": 1
          },
          "position": [
            -54.211,
            -19.983,
            -18
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 108.641,
            "height": 87.1,
            "depth": 90.999,
            "roundness": 1
          },
          "position": [
            -64.069,
            18.351,
            -18
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 97.791,
            "height": 96.838,
            "depth": 89.564,
            "roundness": 1
          },
          "position": [
            61.232,
            18.962,
            -18
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 94.349,
            "height": 94.345,
            "depth": 100.535,
            "roundness": 1
          },
          "position": [
            41.489,
            -37.639,
            -17.991
          ],
          "rotation": [
            0,
            0,
            0
          ]
        }
      ]
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": -0.013
      },
      "perspective": 1
    }
  },
  {
    "id": "cubee",
    "label": "方糖",
    "source": "Cubee",
    "body": {
      "primary": {
        "type": "cube",
        "width": 191.499,
        "height": 191.499,
        "depth": 171.958,
        "roundness": 0.733
      },
      "nodes": []
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": -0.073
      },
      "perspective": 1
    }
  },
  {
    "id": "citrus",
    "label": "水滴",
    "source": "Citrus",
    "body": {
      "primary": {
        "type": "cone",
        "width": 252.709,
        "height": 274.967,
        "depth": 225,
        "roundness": 0,
        "morphRoundness": 1.147,
        "tipRoundness": 0.744,
        "baseRoundness": 1.344
      },
      "nodes": []
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": 0.182
      },
      "perspective": 1
    }
  },
  {
    "id": "nova",
    "label": "胶囊",
    "source": "Nova",
    "body": {
      "primary": {
        "type": "capsule",
        "width": 205,
        "height": 270,
        "depth": 205,
        "roundness": 1
      },
      "nodes": []
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": -0.027
      },
      "perspective": 1
    }
  },
  {
    "id": "freddy",
    "label": "小熊",
    "source": "Freddy",
    "body": {
      "primary": {
        "type": "cube",
        "width": 174.732,
        "height": 149.475,
        "depth": 125.596,
        "roundness": 0.762
      },
      "nodes": [
        {
          "surface": {
            "type": "sphere",
            "width": 81.6,
            "height": 81.6,
            "depth": 37.969,
            "roundness": 1
          },
          "position": [
            -82,
            -72,
            -18
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 81.6,
            "height": 81.6,
            "depth": 37.025,
            "roundness": 1
          },
          "position": [
            82,
            -72,
            -18
          ],
          "rotation": [
            0,
            0,
            0
          ]
        },
        {
          "surface": {
            "type": "cylinder",
            "width": 59.484,
            "height": 63.461,
            "depth": 73.1,
            "roundness": 1.503,
            "morphRoundness": 0.366
          },
          "position": [
            -1.021,
            -72,
            -18
          ],
          "rotation": [
            0,
            0,
            0
          ]
        }
      ]
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": -0.058
      },
      "perspective": 1
    }
  },
  {
    "id": "kirby",
    "label": "团子",
    "source": "Kirby",
    "body": {
      "primary": {
        "type": "sphere",
        "width": 240,
        "height": 240,
        "depth": 240,
        "roundness": 1
      },
      "nodes": [
        {
          "surface": {
            "type": "sphere",
            "width": 108.11,
            "height": 81.6,
            "depth": 81.6,
            "roundness": 1
          },
          "position": [
            -103.304,
            30.445,
            -9.785
          ],
          "rotation": [
            0,
            0,
            -14.843
          ]
        },
        {
          "surface": {
            "type": "sphere",
            "width": 108.11,
            "height": 81.6,
            "depth": 81.6,
            "roundness": 1
          },
          "position": [
            98.154,
            32.55,
            -9.785
          ],
          "rotation": [
            0,
            0,
            15.175
          ]
        }
      ]
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": -0.058
      },
      "perspective": 1
    }
  },
  {
    "id": "onee",
    "label": "饭团",
    "source": "Onee",
    "body": {
      "primary": {
        "type": "cone",
        "width": 250,
        "height": 182.007,
        "depth": 225,
        "roundness": 0,
        "morphRoundness": 1.2,
        "tipRoundness": 2,
        "baseRoundness": 2
      },
      "nodes": []
    },
    "face": {
      "eyes": {
        "width": 1,
        "height": 1,
        "gap": 1,
        "shiftY": 0.205
      },
      "perspective": 1
    }
  }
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
  hex: HexColor;
  /** Warm top-left highlight for faux-3D volume */
  highlight: HexColor;
  /** Saturated cool-shifted shadow (never muddy gray) */
  shadow: HexColor;
  /** Soft ambient bounce light along the bottom-right rim */
  rim: HexColor;
  /** Minimal capsule eye fill */
  eye: HexColor;
}

export const COLORS: AvatarColor[] = [
  {
    id: 'coral',
    label: '珊瑚橘',
    hex: '#E67E58',
    highlight: '#FFAE8C',
    shadow: '#D86E4B',
    rim: '#FFC6A8',
    eye: '#181414',
  },
  {
    id: 'strawberry',
    label: '草莓粉',
    hex: '#F45D8B',
    highlight: '#FF9AB8',
    shadow: '#E34E7D',
    rim: '#FFC2D6',
    eye: '#1A1216',
  },
  {
    id: 'tangerine',
    label: '活力橙',
    hex: '#F78E28',
    highlight: '#FFC26B',
    shadow: '#E77D20',
    rim: '#FFD699',
    eye: '#1A1410',
  },
  {
    id: 'lemon',
    label: '柠檬黄',
    hex: '#F6C927',
    highlight: '#FFF08A',
    shadow: '#EAB71C',
    rim: '#FFF5B3',
    eye: '#1B180E',
  },
  {
    id: 'mint',
    label: '薄荷绿',
    hex: '#36CC92',
    highlight: '#82F2C3',
    shadow: '#2CBA86',
    rim: '#B5FCE0',
    eye: '#101A16',
  },
  {
    id: 'sky',
    label: '晴空蓝',
    hex: '#3E92F7',
    highlight: '#8AC5FF',
    shadow: '#3381E6',
    rim: '#BDDCFF',
    eye: '#10151E',
  },
  {
    id: 'grape',
    label: '葡萄紫',
    hex: '#8C5CF7',
    highlight: '#C2A3FF',
    shadow: '#7C4FE8',
    rim: '#DAC7FF',
    eye: '#15111E',
  },
  {
    id: 'berry',
    label: '莓果红',
    hex: '#EA4B52',
    highlight: '#FF8A8F',
    shadow: '#D93E48',
    rim: '#FFB5BA',
    eye: '#1A1112',
  },
  {
    id: 'obsidian',
    label: '曜石黑',
    hex: '#22242C',
    highlight: '#4A4E5E',
    shadow: '#1B1D24',
    rim: '#686E82',
    eye: '#F5F6FA',
  },
];

export const COLOR_BY_ID = new Map<string, AvatarColor>(COLORS.map((c) => [c.id, c]));
export const DEFAULT_COLOR: ColorId = 'coral';

export function buildCharacter(presetId: PresetId, colorId: ColorId): AvatarCharacter {
  const preset = PRESET_BY_ID.get(presetId) ?? PRESETS[0]!;
  const color = COLOR_BY_ID.get(colorId) ?? COLORS[0]!;
  return {
    name: preset.source,
    body: preset.body,
    colors: { body: color.hex, eyes: color.eye },
    face: preset.face,
  };
}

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
