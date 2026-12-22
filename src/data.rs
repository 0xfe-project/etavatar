//! Static catalogue & preset tables (`.rodata`, zero heap).
#![allow(dead_code, clippy::excessive_precision)]

use crate::surfaces::{SurfaceConfig, SurfaceType};

#[derive(Debug, Clone, Copy)]
pub struct ColorDef {
    pub id: &'static str,
    pub body_rgb: [u8; 3],
    pub eye_rgb: [u8; 3],
}

pub const COLORS: [ColorDef; 9] = [
    ColorDef { id: "coral", body_rgb: [230, 126, 88], eye_rgb: [24, 20, 20] },
    ColorDef { id: "strawberry", body_rgb: [244, 93, 139], eye_rgb: [26, 18, 22] },
    ColorDef { id: "tangerine", body_rgb: [247, 142, 40], eye_rgb: [26, 20, 16] },
    ColorDef { id: "lemon", body_rgb: [246, 201, 39], eye_rgb: [27, 24, 14] },
    ColorDef { id: "mint", body_rgb: [54, 204, 146], eye_rgb: [16, 26, 22] },
    ColorDef { id: "sky", body_rgb: [62, 146, 247], eye_rgb: [16, 21, 30] },
    ColorDef { id: "grape", body_rgb: [140, 92, 247], eye_rgb: [21, 17, 30] },
    ColorDef { id: "berry", body_rgb: [234, 75, 82], eye_rgb: [26, 17, 18] },
    ColorDef { id: "obsidian", body_rgb: [34, 36, 44], eye_rgb: [245, 246, 250] },
];

pub fn color_index(id: &str) -> usize {
    match id {
        "coral" => 0,
        "strawberry" => 1,
        "tangerine" => 2,
        "lemon" => 3,
        "mint" => 4,
        "sky" => 5,
        "grape" => 6,
        "berry" => 7,
        "obsidian" => 8,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BodyNodeDef {
    pub surface: SurfaceConfig,
    pub position: [f64; 3],
    pub rotation: [f64; 3],
    pub follows_head: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct CharacterFaceDef {
    pub eye_width: f64,
    pub eye_height: f64,
    pub eye_gap: f64,
    pub eye_shift_y: f64,
    pub perspective: f64,
}

/// The colour of a detail, worked out from the avatar's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tone {
    /// The body's colour, this far towards white.
    Pale(f64),
    /// The colour of the eyes.
    Eye,
}

/// A solid part of the face with a colour of its own: a beak, a muzzle, a nose.
#[derive(Debug, Clone, Copy)]
pub struct DetailDef {
    pub part: BodyNodeDef,
    pub tone: Tone,
}

/// What a face carries besides two eyes on the head.
#[derive(Debug, Clone, Copy)]
pub struct FeaturesDef {
    pub details: &'static [DetailDef],
    /// The body nodes the eyes sit on, left and right, instead of the head.
    pub eye_nodes: Option<[usize; 2]>,
    /// A coloured ring round each pupil.
    pub iris: Option<[u8; 3]>,
    /// A closed smile drawn on the head: half its width, the height of its corners and how far its
    /// middle hangs below them.
    pub smile: Option<[f64; 3]>,
}

const PLAIN: FeaturesDef = FeaturesDef { details: &[], eye_nodes: None, iris: None, smile: None };

#[derive(Debug, Clone, Copy)]
pub struct PresetDef {
    pub id: &'static str,
    pub primary: SurfaceConfig,
    pub nodes: &'static [BodyNodeDef],
    pub face: CharacterFaceDef,
    pub features: FeaturesDef,
}

static PRESET_NODES_0: [BodyNodeDef; 8] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 60.0, height: 60.0, depth: 24.375, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-94.483, -95.446, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 59.579, height: 59.579, depth: 24.204, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-6.44, -133.984, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 81.6, height: 81.6, depth: 33.15, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [89.091, -114.301, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 70.121, height: 70.121, depth: 28.487, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [132.248, -11.705, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 61.898, height: 61.898, depth: 25.147, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-138.134, -1.185, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 61.113, height: 61.113, depth: 24.828, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-103.294, 92.404, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 61.726, height: 61.726, depth: 25.077, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-2.488, 133.07, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 64.117, height: 64.117, depth: 26.048, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [109.542, 83.984, -10.398], rotation: [0.0, 0.0, 0.0], follows_head: true },
];
static PRESET_NODES_1: [BodyNodeDef; 0] = [
];
static PRESET_NODES_2: [BodyNodeDef; 4] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 81.6, height: 81.6, depth: 81.6, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-54.211, -19.983, -18.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 108.641, height: 87.1, depth: 90.999, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-64.069, 18.351, -18.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 97.791, height: 96.838, depth: 89.564, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [61.232, 18.962, -18.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 94.349, height: 94.345, depth: 100.535, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [41.489, -37.639, -17.991], rotation: [0.0, 0.0, 0.0], follows_head: true },
];
static PRESET_NODES_3: [BodyNodeDef; 0] = [
];
static PRESET_NODES_4: [BodyNodeDef; 0] = [
];
static PRESET_NODES_5: [BodyNodeDef; 0] = [
];
static PRESET_NODES_6: [BodyNodeDef; 3] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 81.6, height: 81.6, depth: 37.969, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-82.0, -72.0, -18.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 81.6, height: 81.6, depth: 37.025, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [82.0, -72.0, -18.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Cylinder, width: 59.484, height: 63.461, depth: 73.1, roundness: 1.503, morph_roundness: 0.366, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-1.021, -72.0, -18.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
];
static PRESET_NODES_7: [BodyNodeDef; 2] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 108.11, height: 81.6, depth: 81.6, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-103.304, 30.445, -9.785], rotation: [0.0, 0.0, -14.843], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 108.11, height: 81.6, depth: 81.6, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [98.154, 32.55, -9.785], rotation: [0.0, 0.0, 15.175], follows_head: true },
];
static PRESET_NODES_8: [BodyNodeDef; 0] = [
];
static PRESET_NODES_9: [BodyNodeDef; 0] = [
];
static PRESET_NODES_10: [BodyNodeDef; 0] = [
];
static PRESET_NODES_11: [BodyNodeDef; 5] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 82.0, height: 92.0, depth: 76.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-58.0, 74.0, 2.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 84.0, height: 98.0, depth: 78.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [0.0, 80.0, 14.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 82.0, height: 92.0, depth: 76.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [58.0, 74.0, 2.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 78.0, height: 90.0, depth: 74.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-34.0, 74.0, -44.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 78.0, height: 90.0, depth: 74.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [34.0, 74.0, -44.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
];
static PRESET_NODES_12: [BodyNodeDef; 2] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 158.0, height: 146.0, depth: 144.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-62.0, 14.0, -4.0], rotation: [0.0, 0.0, -18.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 158.0, height: 146.0, depth: 144.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [62.0, 14.0, -4.0], rotation: [0.0, 0.0, 18.0], follows_head: true },
];
static PRESET_NODES_13: [BodyNodeDef; 5] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 122.0, height: 122.0, depth: 76.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [0.0, -78.0, -12.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 122.0, height: 122.0, depth: 76.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [74.182, -24.103, -12.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 122.0, height: 122.0, depth: 76.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [45.847, 63.103, -12.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 122.0, height: 122.0, depth: 76.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-45.847, 63.103, -12.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Sphere, width: 122.0, height: 122.0, depth: 76.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [-74.182, -24.103, -12.0], rotation: [0.0, 0.0, 0.0], follows_head: true },
];
static PRESET_NODES_14: [BodyNodeDef; 0] = [
];
static PRESET_NODES_15: [BodyNodeDef; 1] = [
    BodyNodeDef { surface: SurfaceConfig { kind: SurfaceType::Capsule, width: 26.0, height: 54.0, depth: 26.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 }, position: [12.0, 124.0, -10.0], rotation: [0.0, 0.0, -22.0], follows_head: true },
];

const fn ball(size: [f64; 3], position: [f64; 3], rotation: [f64; 3]) -> BodyNodeDef {
    solid(SurfaceType::Sphere, size, [0.0; 3], position, rotation)
}

/// A cone's `rounding` is that of its flanks, its tip and its base.
const fn solid(kind: SurfaceType, size: [f64; 3], rounding: [f64; 3], position: [f64; 3], rotation: [f64; 3]) -> BodyNodeDef {
    let [width, height, depth] = size;
    let [morph_roundness, tip_roundness, base_roundness] = rounding;
    BodyNodeDef { surface: SurfaceConfig { kind, width, height, depth, roundness: 1.0, morph_roundness, tip_roundness, base_roundness, top_scale: 0.82, bottom_scale: 1.08 }, position, rotation, follows_head: true }
}

/// A round hen: a comb of three lobes and two stub wings, held low.
static CHICKEN_NODES: [BodyNodeDef; 5] = [
    ball([46.0, 50.0, 40.0], [-34.0, -90.0, 0.0], [0.0; 3]),
    ball([54.0, 58.0, 44.0], [2.0, -104.0, 0.0], [0.0; 3]),
    ball([44.0, 48.0, 40.0], [38.0, -88.0, 0.0], [0.0; 3]),
    ball([44.0, 76.0, 84.0], [-96.0, 26.0, -6.0], [0.0, 0.0, 24.0]),
    ball([44.0, 76.0, 84.0], [96.0, 26.0, -6.0], [0.0, 0.0, -24.0]),
];
static CHICKEN_DETAILS: [DetailDef; 1] = [
    DetailDef { part: solid(SurfaceType::Cone, [42.0, 50.0, 30.0], [0.5, 0.7, 0.6], [0.0, 28.0, 98.0], [-122.0, 0.0, 0.0]), tone: Tone::Pale(0.72) },
];

/// A broad head between two hanging ears.
static DOG_NODES: [BodyNodeDef; 6] = [
    ball([124.0, 78.0, 60.0], [-54.0, -58.0, -30.0], [0.0, 0.0, -6.0]),
    ball([124.0, 78.0, 60.0], [54.0, -58.0, -30.0], [0.0, 0.0, 6.0]),
    ball([78.0, 112.0, 54.0], [-90.0, -44.0, -22.0], [0.0, 0.0, 20.0]),
    ball([78.0, 112.0, 54.0], [90.0, -44.0, -22.0], [0.0, 0.0, -20.0]),
    ball([66.0, 122.0, 48.0], [-107.0, -17.0, -18.0], [0.0, 0.0, 9.0]),
    ball([66.0, 122.0, 48.0], [107.0, -17.0, -18.0], [0.0, 0.0, -9.0]),
];
static DOG_DETAILS: [DetailDef; 2] = [
    DetailDef { part: ball([84.0, 62.0, 68.0], [0.0, 46.0, 68.0], [0.0; 3]), tone: Tone::Pale(0.55) },
    DetailDef { part: ball([30.0, 21.0, 22.0], [0.0, 28.0, 92.0], [0.0; 3]), tone: Tone::Eye },
];

/// A lemon on a slant: a blunt nub at the low end, a stalk at the high one.
static LEMON_NODES: [BodyNodeDef; 7] = [
    ball([216.0, 184.0, 184.0], [0.0, 0.0, -4.0], [0.0, 0.0, -28.0]),
    ball([136.0, 104.0, 104.0], [-50.0, 27.0, -40.0], [0.0, 0.0, -28.0]),
    ball([96.0, 68.0, 68.0], [-79.0, 42.0, -24.0], [0.0, 0.0, -28.0]),
    ball([64.0, 46.0, 46.0], [-99.0, 53.0, -4.0], [0.0, 0.0, -28.0]),
    ball([124.0, 90.0, 90.0], [57.0, -30.0, -40.0], [0.0, 0.0, -28.0]),
    ball([86.0, 52.0, 52.0], [85.0, -46.0, -24.0], [0.0, 0.0, -28.0]),
    ball([52.0, 32.0, 32.0], [108.0, -59.0, -4.0], [0.0, 0.0, -30.0]),
];

/// A wide frog head, an eye bulging out of each top corner.
static FROG_NODES: [BodyNodeDef; 3] = [
    ball([74.0, 80.0, 74.0], [-62.0, -60.0, 40.0], [0.0; 3]),
    ball([74.0, 80.0, 74.0], [62.0, -60.0, 40.0], [0.0; 3]),
    ball([176.0, 124.0, 140.0], [0.0, -30.0, 0.0], [0.0; 3]),
];

pub const PRESETS: [PresetDef; 20] = [
    PresetDef {
        id: "sunee",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 182.957, height: 185.548, depth: 100.012, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_0,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.077, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "strobi",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 240.0, height: 240.0, depth: 240.037, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_1,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.058, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "cloudee",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 159.787, height: 159.787, depth: 159.78, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_2,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.013, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "cubee",
        primary: SurfaceConfig { kind: SurfaceType::Cube, width: 191.499, height: 191.499, depth: 171.958, roundness: 0.733, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_3,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.073, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "citrus",
        primary: SurfaceConfig { kind: SurfaceType::Cone, width: 252.709, height: 274.967, depth: 225.0, roundness: 0.0, morph_roundness: 1.147, tip_roundness: 0.744, base_roundness: 1.344, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_4,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: 0.182, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "nova",
        primary: SurfaceConfig { kind: SurfaceType::Capsule, width: 205.0, height: 270.0, depth: 205.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_5,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.027, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "freddy",
        primary: SurfaceConfig { kind: SurfaceType::Cube, width: 174.732, height: 149.475, depth: 125.596, roundness: 0.762, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_6,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.058, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "kirby",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 240.0, height: 240.0, depth: 240.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_7,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.058, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "onee",
        primary: SurfaceConfig { kind: SurfaceType::Cone, width: 250.0, height: 182.007, depth: 225.0, roundness: 0.0, morph_roundness: 1.2, tip_roundness: 2.0, base_roundness: 2.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_8,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: 0.205, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "triangle",
        primary: SurfaceConfig { kind: SurfaceType::Cone, width: 256.0, height: 245.0, depth: 220.0, roundness: 0.0, morph_roundness: 0.25, tip_roundness: 0.85, base_roundness: 0.95, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_9,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: 0.16, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "hexagon",
        primary: SurfaceConfig { kind: SurfaceType::Hexagon, width: 248.0, height: 240.0, depth: 165.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_10,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.04, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "ghost",
        primary: SurfaceConfig { kind: SurfaceType::Capsule, width: 196.0, height: 215.0, depth: 182.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_11,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.14, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "bean",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 175.0, height: 152.0, depth: 146.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_12,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.06, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "flower",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 156.0, height: 156.0, depth: 116.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_13,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.04, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "diamond",
        primary: SurfaceConfig { kind: SurfaceType::Diamond, width: 245.0, height: 265.0, depth: 215.0, roundness: 0.75, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_14,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.02, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "leaf",
        primary: SurfaceConfig { kind: SurfaceType::Diamond, width: 196.0, height: 256.0, depth: 132.0, roundness: 1.15, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &PRESET_NODES_15,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.04, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "chicken",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 200.0, height: 190.0, depth: 190.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &CHICKEN_NODES,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.12, perspective: 1.0 },
        features: FeaturesDef { details: &CHICKEN_DETAILS, ..PLAIN },
    },
    PresetDef {
        id: "dog",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 180.0, height: 196.0, depth: 176.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &DOG_NODES,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.1, eye_shift_y: -0.22, perspective: 1.0 },
        features: FeaturesDef { details: &DOG_DETAILS, ..PLAIN },
    },
    PresetDef {
        id: "lemon",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 196.0, height: 180.0, depth: 182.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &LEMON_NODES,
        face: CharacterFaceDef { eye_width: 1.0, eye_height: 1.0, eye_gap: 1.0, eye_shift_y: -0.02, perspective: 1.0 },
        features: PLAIN,
    },
    PresetDef {
        id: "frog",
        primary: SurfaceConfig { kind: SurfaceType::Sphere, width: 240.0, height: 186.0, depth: 190.0, roundness: 1.0, morph_roundness: 0.0, tip_roundness: 0.0, base_roundness: 0.0, top_scale: 0.82, bottom_scale: 1.08 },
        nodes: &FROG_NODES,
        face: CharacterFaceDef { eye_width: 0.76, eye_height: 0.74, eye_gap: 1.0, eye_shift_y: 0.05, perspective: 1.0 },
        features: FeaturesDef { eye_nodes: Some([0, 1]), iris: Some([47, 158, 99]), smile: Some([38.0, 22.0, 9.0]), ..PLAIN },
    },
];

pub fn preset_index(id: &str) -> usize {
    match id {
        "sunee" => 0,
        "strobi" => 1,
        "cloudee" => 2,
        "cubee" => 3,
        "citrus" => 4,
        "nova" => 5,
        "freddy" => 6,
        "kirby" => 7,
        "onee" => 8,
        "triangle" => 9,
        "hexagon" => 10,
        "ghost" => 11,
        "bean" => 12,
        "flower" => 13,
        "diamond" => 14,
        "leaf" => 15,
        "chicken" => 16,
        "dog" => 17,
        "lemon" => 18,
        "frog" => 19,
        _ => 0,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FaceEye {
    pub off: [f64; 2],
    pub tilt: f64,
    pub wid: f64,
    pub lid_y: f64,
    pub oval: [f64; 2],
    pub oval_mix: f64, // < 0.0 means unset
    pub path: [f64; 18],
}

#[derive(Debug, Clone, Copy)]
pub struct FaceDef {
    pub name: &'static str,
    pub blinks: bool,
    pub smile: f64,
    pub eyes: [FaceEye; 2],
}

pub const FACES: [FaceDef; 9] = [
    FaceDef {
        name: "neutral",
        blinks: true,
        smile: 0.0,
        eyes: [FaceEye { off: [0.0, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.0, -0.155, 0.0, 0.0, 0.0, 0.05167, 0.0, 0.0, 0.0, -0.05167, 0.0, 0.05167, 0.0, 0.155, 0.0, -0.05167, 0.0, 0.0] }, FaceEye { off: [0.0, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.0, -0.155, 0.0, 0.0, 0.0, 0.05167, 0.0, 0.0, 0.0, -0.05167, 0.0, 0.05167, 0.0, 0.155, 0.0, -0.05167, 0.0, 0.0] }],
    },
    FaceDef {
        name: "happy",
        blinks: false,
        smile: 1.0,
        eyes: [FaceEye { off: [0.03, 0.03], tilt: 0.0, wid: 0.1305, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.16, -0.04, 0.0, 0.0, 0.0, 0.08837, 0.0, 0.12, 0.08837, 0.0, -0.08837, 0.0, -0.16, -0.04, 0.0, 0.08837, 0.0, 0.0] }, FaceEye { off: [0.03, 0.03], tilt: 0.0, wid: 0.1305, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.16, -0.04, 0.0, 0.0, 0.0, 0.08837, 0.0, 0.12, 0.08837, 0.0, -0.08837, 0.0, -0.16, -0.04, 0.0, 0.08837, 0.0, 0.0] }],
    },
    FaceDef {
        name: "surprised",
        blinks: true,
        smile: 0.0,
        eyes: [FaceEye { off: [0.03, 0.0], tilt: 0.0, wid: 0.21, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.0, -0.22, 0.0, 0.0, 0.0, 0.07333, 0.0, 0.0, 0.0, -0.07333, 0.0, 0.07333, 0.0, 0.22, 0.0, -0.07333, 0.0, 0.0] }, FaceEye { off: [0.03, 0.0], tilt: 0.0, wid: 0.21, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.0, -0.22, 0.0, 0.0, 0.0, 0.07333, 0.0, 0.0, 0.0, -0.07333, 0.0, 0.07333, 0.0, 0.22, 0.0, -0.07333, 0.0, 0.0] }],
    },
    FaceDef {
        name: "sad",
        blinks: false,
        smile: -1.0,
        eyes: [FaceEye { off: [-0.05, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.05634, -0.10595, 0.0, 0.0, -0.01878, 0.03532, 0.0, 0.0, 0.01878, -0.03532, -0.01878, 0.03532, -0.05634, 0.10595, 0.01878, -0.03532, 0.0, 0.0] }, FaceEye { off: [-0.05, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.05634, -0.10595, 0.0, 0.0, -0.01878, 0.03532, 0.0, 0.0, 0.01878, -0.03532, -0.01878, 0.03532, -0.05634, 0.10595, 0.01878, -0.03532, 0.0, 0.0] }],
    },
    FaceDef {
        name: "sleepy",
        blinks: false,
        smile: 0.15,
        eyes: [FaceEye { off: [0.01, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [-0.11, 0.025, 0.0, 0.0, 0.03667, -0.025, 0.0, -0.0125, -0.03667, 0.0, 0.03667, 0.0, 0.11, 0.025, -0.03667, -0.025, 0.0, 0.0] }, FaceEye { off: [0.01, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [-0.11, 0.025, 0.0, 0.0, 0.03667, -0.025, 0.0, -0.0125, -0.03667, 0.0, 0.03667, 0.0, 0.11, 0.025, -0.03667, -0.025, 0.0, 0.0] }],
    },
    FaceDef {
        name: "squinted",
        blinks: false,
        smile: -0.1,
        eyes: [FaceEye { off: [0.01, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [-0.12, 0.0, 0.0, 0.0, 0.04, 0.0, 0.0, 0.0, -0.04, 0.0, 0.04, 0.0, 0.12, 0.0, -0.04, 0.0, 0.0, 0.0] }, FaceEye { off: [0.01, 0.0], tilt: 0.0, wid: 0.13, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [-0.12, 0.0, 0.0, 0.0, 0.04, 0.0, 0.0, 0.0, -0.04, 0.0, 0.04, 0.0, 0.12, 0.0, -0.04, 0.0, 0.0, 0.0] }],
    },
    FaceDef {
        name: "calm",
        blinks: false,
        smile: 0.4,
        eyes: [FaceEye { off: [0.05, 0.0], tilt: 0.0, wid: 0.247, lid_y: 1.0, oval: [0.296, 0.247], oval_mix: -1.0, path: [-0.296, 0.0, 0.0, 0.0, 0.09867, 0.0, 0.0, 0.0, -0.09867, 0.0, 0.09867, 0.0, 0.296, 0.0, -0.09867, 0.0, 0.0, 0.0] }, FaceEye { off: [0.05, 0.0], tilt: 0.0, wid: 0.247, lid_y: 1.0, oval: [0.296, 0.247], oval_mix: -1.0, path: [-0.296, 0.0, 0.0, 0.0, 0.09867, 0.0, 0.0, 0.0, -0.09867, 0.0, 0.09867, 0.0, 0.296, 0.0, -0.09867, 0.0, 0.0, 0.0] }],
    },
    FaceDef {
        name: "inspecting",
        blinks: true,
        smile: 0.0,
        eyes: [FaceEye { off: [0.04, 0.0], tilt: 0.0, wid: 0.27, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] }, FaceEye { off: [0.04, 0.0], tilt: 0.0, wid: 0.18, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] }],
    },
    FaceDef {
        name: "confused",
        blinks: false,
        smile: -0.35,
        eyes: [FaceEye { off: [-0.1, 0.0], tilt: 0.0, wid: 0.1305, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.01, 0.16, 0.0, 0.0, -0.06, -0.05333, -0.08, 0.0, 0.0, 0.05333, 0.0, -0.05333, 0.01, -0.16, -0.06, 0.05333, 0.0, 0.0] }, FaceEye { off: [-0.1, 0.0], tilt: 0.0, wid: 0.1305, lid_y: 1.0, oval: [0.0, 0.0], oval_mix: -1.0, path: [0.01, 0.16, 0.0, 0.0, -0.06, -0.05333, -0.08, 0.0, 0.0, 0.05333, 0.0, -0.05333, 0.01, -0.16, -0.06, 0.05333, 0.0, 0.0] }],
    },
];

pub const FACE_INSPECTING: u8 = 7;

pub fn resolve_face_index(name: &str) -> u8 {
    match name.trim() {
        "neutral" => 0,
        "happy" => 1,
        "surprised" => 2,
        "sad" => 3,
        "sleepy" => 4,
        "squinted" => 5,
        "calm" => 6,
        "inspecting" => 7,
        "confused" => 8,
        "thinking" => 3,
        "strange" => 7,
        "angry" => 0,
        "inspect" => 7,
        "squint" => 5,
        "idle" => 0,
        "smile" => 1,
        "sleep" => 4,
        other => {
            let lower = other.to_ascii_lowercase();
            match lower.as_str() {
                "neutral" => 0,
                "happy" => 1,
                "surprised" => 2,
                "sad" => 3,
                "sleepy" => 4,
                "squinted" => 5,
                "calm" => 6,
                "inspecting" => 7,
                "confused" => 8,
                "thinking" => 3,
                "strange" => 7,
                "angry" => 0,
                "inspect" => 7,
                "squint" => 5,
                "idle" => 0,
                "smile" => 1,
                "sleep" => 4,
                _ => 0,
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Key1 { pub t: f64, pub v: f64, pub ease: [f64; 4] }
#[derive(Debug, Clone, Copy)]
pub struct Key2 { pub t: f64, pub v: [f64; 2], pub ease: [f64; 4] }
#[derive(Debug, Clone, Copy)]
pub struct Key3 { pub t: f64, pub v: [f64; 3], pub ease: [f64; 4] }
#[derive(Debug, Clone, Copy)]
pub struct FaceEvent { pub t: f64, pub face: u8 }

#[derive(Debug, Clone, Copy)]
pub struct ClipDef {
    pub name: &'static str,
    pub duration: f64,
    pub squash_anchor: f64,
    pub rest_time: f64,
    pub has_inspect: bool,
    pub inspect_bias: f64,
    pub inspect_follow: bool,
    pub position: &'static [Key2],
    pub rotation: &'static [Key3],
    pub squash: &'static [Key2],
    pub scale: &'static [Key1],
    pub lids: &'static [Key1],
    pub opacity: &'static [Key1],
    pub eye_size: &'static [Key1],
    pub events: &'static [FaceEvent],
}

static C0_POS: [Key2; 7] = [
    Key2 { t: 0.0, v: [0.0, 0.0], ease: [0.7969, 0.0234, 0.2581, 0.9399] },
    Key2 { t: 0.3864, v: [0.0204, 0.0322], ease: [0.7969, 0.0234, 0.2581, 0.9399] },
    Key2 { t: 0.7461, v: [-0.132, 0.0493], ease: [0.1621, 0.6574, 0.4777, 0.9891] },
    Key2 { t: 0.8661, v: [-0.0027, 0.0508], ease: [0.3472, -0.0088, 0.2695, 1.0252] },
    Key2 { t: 1.0494, v: [-0.1204, 0.0424], ease: [0.2774, 0.2928, 0.3534, 1.0738] },
    Key2 { t: 1.2987, v: [-0.0027, 0.0508], ease: [0.3472, -0.0088, 0.2695, 1.0252] },
    Key2 { t: 1.7569, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C0_ROT: [Key3; 7] = [
    Key3 { t: 0.0, v: [0.0, 0.0, 0.0], ease: [0.82, -0.1753, 0.3549, 0.9588] },
    Key3 { t: 0.3864, v: [6.5964, 26.2666, 6.1226], ease: [0.82, -0.1753, 0.3549, 0.9588] },
    Key3 { t: 0.7461, v: [4.0307, -14.0708, -8.0885], ease: [0.1621, 0.6574, 0.4777, 0.9891] },
    Key3 { t: 0.8661, v: [10.3063, 13.969, 7.5248], ease: [0.3472, -0.0088, 0.2695, 1.0252] },
    Key3 { t: 1.0494, v: [8.0069, -9.2708, -8.5053], ease: [0.2774, 0.2928, 0.3534, 1.0738] },
    Key3 { t: 1.2987, v: [10.3063, 13.969, 7.5248], ease: [0.3472, -0.0088, 0.2695, 1.0252] },
    Key3 { t: 1.7569, v: [0.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C0_SC: [Key1; 4] = [
    Key1 { t: 0.0, v: 0.6, ease: [0.42, 0.0, 0.0694, 0.968] },
    Key1 { t: 0.3864, v: 0.6, ease: [0.42, 0.0, 0.0694, 0.968] },
    Key1 { t: 1.1495, v: 0.5, ease: [0.791, -0.0266, 0.1973, 1.0] },
    Key1 { t: 1.9003, v: 0.6, ease: [0.42, 0.0, 0.0694, 0.968] },
];
static C0_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.4693, face: 8 },
    FaceEvent { t: 1.606, face: 0 },
];
static C1_POS: [Key2; 1] = [
    Key2 { t: 1.2594, v: [0.0043, -0.2232], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C1_ROT: [Key3; 1] = [
    Key3 { t: 1.2594, v: [22.3804, -0.1137, -1.3255], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C1_EV: [FaceEvent; 1] = [
    FaceEvent { t: 0.0, face: 3 },
];
static C2_POS: [Key2; 3] = [
    Key2 { t: 0.0, v: [-0.1016, 0.0006], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.6816, v: [0.0683, 0.0006], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.393, v: [-0.1016, 0.0006], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C2_ROT: [Key3; 3] = [
    Key3 { t: 0.0, v: [22.1006, -15.6576, -4.6814], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.6816, v: [21.9191, 11.3887, 0.7382], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 1.393, v: [22.1006, -15.6576, -4.6814], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C2_EV: [FaceEvent; 1] = [
    FaceEvent { t: 0.0, face: 4 },
];
static C3_POS: [Key2; 10] = [
    Key2 { t: 0.0, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.3317, v: [-0.1, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.6673, v: [-0.1, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.0, v: [0.1, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.3357, v: [0.1, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.6543, v: [0.0, 0.1], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 2.0, v: [0.0, 0.1], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 2.3295, v: [0.0, -0.1], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 2.6676, v: [0.0, -0.1], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 2.9986, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C3_ROT: [Key3; 11] = [
    Key3 { t: 0.0, v: [0.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.3317, v: [0.0, -20.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.6673, v: [0.0, -20.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 1.0, v: [0.0, 20.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 1.3357, v: [0.0, 20.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 1.6543, v: [-20.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 2.0, v: [-20.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 2.3295, v: [20.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 2.6676, v: [20.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 2.9986, v: [0.0, 0.0, 0.0], ease: [0.7341, 0.0, 0.0246, 1.0] },
    Key3 { t: 4.5462, v: [0.0, 360.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C4_POS: [Key2; 11] = [
    Key2 { t: 0.2152, v: [0.0, 0.0], ease: [0.2622, 0.6947, 0.1948, 0.9039] },
    Key2 { t: 0.4114, v: [0.0, 0.2659], ease: [0.6175, -0.1286, 0.9558, 1.4558] },
    Key2 { t: 0.7734, v: [0.0, 0.0028], ease: [0.0954, 0.5879, 0.0799, 0.9425] },
    Key2 { t: 0.9898, v: [0.0, 0.2725], ease: [0.8364, -0.0623, 0.9983, 1.5] },
    Key2 { t: 1.2463, v: [0.0, 0.0041], ease: [0.0028, 0.7476, 0.2903, 1.0759] },
    Key2 { t: 1.4278, v: [0.0, 0.2093], ease: [0.6418, 0.0692, 0.9991, 1.0052] },
    Key2 { t: 1.6155, v: [0.0, -0.0013], ease: [0.1439, 0.5569, 0.4068, 0.8987] },
    Key2 { t: 1.692, v: [0.0, 0.1283], ease: [0.7357, -0.2361, 0.999, 1.0242] },
    Key2 { t: 1.8389, v: [0.0, -0.0041], ease: [0.1678, 0.5983, 0.2605, 0.8845] },
    Key2 { t: 1.8667, v: [0.0, 0.079], ease: [0.4685, -0.4295, 0.9203, 0.8525] },
    Key2 { t: 1.9473, v: [0.0, -0.0062], ease: [0.0028, 1.5, 0.4887, 0.9551] },
];
static C4_ROT: [Key3; 5] = [
    Key3 { t: 0.0789, v: [0.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.5891, v: [-30.1147, -0.3482, 14.221], ease: [0.73, -0.1241, 0.3366, 0.8018] },
    Key3 { t: 1.1422, v: [-22.5779, 6.4129, -21.6556], ease: [0.5833, -0.3376, 0.3205, 1.0964] },
    Key3 { t: 1.9673, v: [-2.0781, 2.7701, -1.1097], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 2.2651, v: [0.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C4_SQ: [Key2; 12] = [
    Key2 { t: 0.0262, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.1712, v: [1.095, 0.95], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.2519, v: [1.0, 1.1], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.5891, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.7128, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.767, v: [1.095, 0.95], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.9898, v: [1.0, 1.05], ease: [0.42, 0.0, 0.8951, 0.3408] },
    Key2 { t: 1.2018, v: [1.0, 1.0], ease: [0.3116, 0.3887, 0.58, 1.0] },
    Key2 { t: 1.2443, v: [1.02, 0.95], ease: [0.42, 0.0, 0.0, 0.9636] },
    Key2 { t: 1.3708, v: [1.0, 1.05], ease: [0.42, -0.0621, 0.58, 1.0] },
    Key2 { t: 1.566, v: [1.0, 1.05], ease: [0.42, -0.0621, 0.58, 1.0] },
    Key2 { t: 1.7225, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C4_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.5404, face: 1 },
    FaceEvent { t: 1.101, face: 0 },
];
static C5_SQ: [Key2; 5] = [
    Key2 { t: 0.0, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.24, v: [1.12, 0.88], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.46, v: [0.93, 1.09], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.68, v: [1.04, 0.97], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.92, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C5_EV: [FaceEvent; 1] = [
    FaceEvent { t: 0.1, face: 1 },
];
static C6_POS: [Key2; 7] = [
    Key2 { t: 0.0, v: [0.0, 0.0], ease: [0.42, 0.0, 0.4073, 1.0182] },
    Key2 { t: 0.3798, v: [-0.1055, 0.1248], ease: [0.6446, 0.0136, 0.2627, 1.0464] },
    Key2 { t: 0.9427, v: [0.1062, 0.1551], ease: [0.8993, 0.0623, 0.6897, 1.0607] },
    Key2 { t: 1.3823, v: [0.0111, -0.1725], ease: [0.537, 0.0964, 0.4243, 0.8656] },
    Key2 { t: 1.5768, v: [0.0097, 0.0242], ease: [0.1029, 0.443, 0.58, 1.0] },
    Key2 { t: 1.7546, v: [0.0056, -0.0865], ease: [0.1139, 0.2084, 0.58, 1.0] },
    Key2 { t: 1.9558, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C6_ROT: [Key3; 7] = [
    Key3 { t: 0.0, v: [0.0, 0.0, 0.0], ease: [0.7522, 0.0, 0.2968, 1.2284] },
    Key3 { t: 0.3798, v: [-31.2537, -5.5335, 13.7468], ease: [0.6651, 0.0819, 0.0274, 1.1754] },
    Key3 { t: 0.9427, v: [-30.6162, 14.1446, -12.7397], ease: [0.8993, 0.0623, 0.6897, 1.0607] },
    Key3 { t: 1.3973, v: [19.3565, 0.123, -1.6698], ease: [0.537, 0.0964, 0.4243, 0.8656] },
    Key3 { t: 1.5873, v: [-4.9652, -1.4108, -0.0856], ease: [0.1029, 0.443, 0.58, 1.0] },
    Key3 { t: 1.7575, v: [12.9452, -0.9549, -1.3542], ease: [0.1139, 0.2084, 0.58, 1.0] },
    Key3 { t: 1.9558, v: [0.0, 0.0, 0.0], ease: [0.7522, 0.0, 0.2968, 1.2284] },
];
static C6_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.0, face: 1 },
    FaceEvent { t: 1.1902, face: 0 },
];
static C7_POS: [Key2; 7] = [
    Key2 { t: 0.4874, v: [0.0, 0.0], ease: [0.3992, -0.1381, 0.1595, 1.0] },
    Key2 { t: 1.3832, v: [-0.1465, 0.0273], ease: [0.5825, 0.3102, 0.0462, 1.3611] },
    Key2 { t: 1.7797, v: [-0.1465, 0.0273], ease: [0.2201, 0.3102, 0.0462, 0.9652] },
    Key2 { t: 2.75, v: [-0.0746, -0.166], ease: [0.7924, 0.082, 0.2026, 0.5709] },
    Key2 { t: 2.9261, v: [-0.0746, -0.166], ease: [0.9024, 0.0953, 0.3119, 0.9286] },
    Key2 { t: 4.0796, v: [0.0, 0.0], ease: [0.8773, 0.094, 0.0, 0.9378] },
    Key2 { t: 5.7542, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C7_ROT: [Key3; 7] = [
    Key3 { t: 0.4874, v: [0.0, 0.0, 0.0], ease: [0.3992, -0.1381, 0.1595, 1.0] },
    Key3 { t: 1.3832, v: [-16.0836, -32.6932, -11.0386], ease: [0.5825, 0.3102, 0.0462, 1.3611] },
    Key3 { t: 1.7797, v: [-13.4713, -31.664, -11.623], ease: [0.2201, 0.3102, 0.0462, 0.9652] },
    Key3 { t: 2.75, v: [10.3738, 13.5834, 10.6662], ease: [0.7924, 0.082, 0.2026, 0.5709] },
    Key3 { t: 2.9261, v: [22.8198, 5.2923, 5.163], ease: [1.0, -0.5, 0.4052, 0.8872] },
    Key3 { t: 4.0796, v: [-24.8752, 31.8128, 15.0744], ease: [0.8773, 0.094, 0.0, 0.9378] },
    Key3 { t: 5.7542, v: [0.0, 360.0, 0.0], ease: [0.9123, 0.0386, 0.4252, 0.8172] },
];
static C7_LIDS: [Key1; 6] = [
    Key1 { t: 1.1629, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.2799, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.4229, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 4.0044, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 4.1214, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 4.2644, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
];
static C7_EV: [FaceEvent; 1] = [
    FaceEvent { t: 5.6433, face: 0 },
];
static C8_POS: [Key2; 1] = [
    Key2 { t: 1.6055, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C8_ROT: [Key3; 4] = [
    Key3 { t: 0.901, v: [0.0, 0.0, 0.0], ease: [0.42, 0.0, 0.2893, 0.9624] },
    Key3 { t: 1.6164, v: [0.1203, -8.6585, -2.5426], ease: [0.8748, -0.0363, 0.2547, 0.898] },
    Key3 { t: 2.4902, v: [0.966, 5.6589, 1.7129], ease: [0.6027, -0.2308, 0.2902, 0.9815] },
    Key3 { t: 3.457, v: [0.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C8_SC: [Key1; 3] = [
    Key1 { t: 0.0, v: 0.6, ease: [0.618, 0.0012, 0.1839, 0.9359] },
    Key1 { t: 1.6055, v: 0.64, ease: [0.8659, -0.08, 0.2998, 1.0195] },
    Key1 { t: 3.8419, v: 0.6, ease: [0.618, 0.0012, 0.1839, 0.9406] },
];
static C8_LIDS: [Key1; 6] = [
    Key1 { t: 1.4811, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.5981, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.7411, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 3.457, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 3.574, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 3.7169999999999996, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
];
static C9_ROT: [Key3; 8] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.6511, 0.0, 0.3268, 1.0] },
    Key3 { t: 0.5867, v: [-34.3234, 16.862, 15.1374], ease: [0.5997, 0.0, 0.2467, 1.0] },
    Key3 { t: 1.0783, v: [-34.3234, 16.862, 15.1374], ease: [0.5997, 0.0, 0.1066, 1.0] },
    Key3 { t: 1.9626, v: [-6.1683, 3.0989, 14.3494], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 2.6717, v: [-6.1683, 3.0989, 14.3494], ease: [0.42, 0.0, 0.2029, 1.0] },
    Key3 { t: 3.9144, v: [7.5729, 40.3869, 25.4739], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 4.7857, v: [7.5729, 40.3869, 25.4739], ease: [0.6316, 0.0, 0.2164, 1.0] },
    Key3 { t: 5.6327, v: [-15.8963, 33.2932, 25.3848], ease: [0.6511, 0.0, 0.3268, 1.0] },
];
static C9_LIDS: [Key1; 12] = [
    Key1 { t: 0.5929, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 0.7099, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 0.8529, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.0691, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.1861, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.3291000000000004, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.3723, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.4893, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.6323, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 4.2475, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 4.3645, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 4.507499999999999, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
];
static C10_ROT: [Key3; 3] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.9403, 0.0, 0.8322, 0.4284] },
    Key3 { t: 0.9325, v: [-15.8963, 290.3613, 25.3848], ease: [0.0837, 0.7822, 0.1762, 1.0] },
    Key3 { t: 1.9568, v: [-15.8963, 393.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C11_ROT: [Key3; 5] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.7732, 0.0, 0.1982, 0.9477] },
    Key3 { t: 0.7185, v: [-11.2878, -33.0023, -21.0624], ease: [0.2718, -0.2637, 0.6005, 0.0235] },
    Key3 { t: 1.1415, v: [-11.3994, -31.3966, -19.9375], ease: [0.9138, 0.0402, 0.8322, 0.4284] },
    Key3 { t: 2.0741, v: [-15.8963, 290.3613, 25.3848], ease: [0.0837, 0.7822, 0.1762, 1.0] },
    Key3 { t: 3.0983, v: [-15.8963, 393.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C12_POS: [Key2; 4] = [
    Key2 { t: 0.6167, v: [0.0, 0.0], ease: [0.5771, 0.0, 0.4165, 1.0] },
    Key2 { t: 1.4191, v: [-0.1639, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 2.2684, v: [-0.1639, 0.059], ease: [0.5807, 0.0, 0.0, 1.0] },
    Key2 { t: 3.161, v: [0.0, 0.0], ease: [0.5771, 0.0, 0.4165, 1.0] },
];
static C12_ROT: [Key3; 8] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.6167, v: [-15.8963, 33.2932, 25.3848], ease: [0.8626, -0.0416, 0.2595, 1.0498] },
    Key3 { t: 1.4191, v: [-2.9759, -26.2345, -3.2544], ease: [0.7818, 0.1535, 0.3269, 1.1174] },
    Key3 { t: 2.2684, v: [-31.5848, -3.7108, 24.0714], ease: [0.3623, -0.1742, 0.2876, 1.2453] },
    Key3 { t: 2.7962, v: [-27.8741, 0.7392, 5.0071], ease: [0.42, 0.0449, 0.58, 1.0] },
    Key3 { t: 3.2726, v: [-19.2556, -17.4141, -7.0231], ease: [0.4942, -0.031, 0.2908, 1.0] },
    Key3 { t: 3.8436, v: [-19.3539, 20.0304, 19.0133], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 3.9806, v: [-15.8963, 33.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C12_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.0596, face: 0 },
    FaceEvent { t: 2.2434, face: 2 },
];
static C13_ROT: [Key3; 6] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.6167, v: [-15.8963, 33.2932, 25.3848], ease: [0.8626, -0.0416, 0.2595, 1.0498] },
    Key3 { t: 1.4191, v: [-2.9759, -26.2345, -3.2544], ease: [0.7818, 0.1535, 0.3269, 1.1174] },
    Key3 { t: 2.2684, v: [20.1657, -20.6444, 22.4727], ease: [0.3623, -0.1742, 0.2876, 1.2453] },
    Key3 { t: 3.2726, v: [-20.9887, -21.2485, -6.2057], ease: [0.4942, -0.031, 0.2908, 1.0] },
    Key3 { t: 4.0, v: [-23.758, 24.8363, 18.8208], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C13_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.0, face: 0 },
    FaceEvent { t: 1.4472, face: 6 },
];
static C14_ROT: [Key3; 6] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.6167, v: [-15.8963, 33.2932, 25.3848], ease: [0.8626, -0.0416, 0.2595, 1.0498] },
    Key3 { t: 1.4191, v: [-2.9759, -26.2345, -3.2544], ease: [0.7818, 0.1535, 0.3269, 1.1174] },
    Key3 { t: 2.2684, v: [20.1657, -20.6444, 22.4727], ease: [0.3623, -0.1742, 0.2876, 1.2453] },
    Key3 { t: 3.2726, v: [-20.9887, -21.2485, -6.2057], ease: [0.4942, -0.031, 0.2908, 1.0] },
    Key3 { t: 4.0, v: [-23.758, 24.8363, 18.8208], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C14_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.0, face: 0 },
    FaceEvent { t: 1.4472, face: 6 },
];
static C15_ROT: [Key3; 5] = [
    Key3 { t: 0.0, v: [-6.3455, 19.7263, 7.2259], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.68, v: [-6.3455, 19.7263, 7.2259], ease: [0.6288, 0.0, 0.1653, 1.0] },
    Key3 { t: 1.8089, v: [7.9463, -27.3724, -13.6116], ease: [0.5888, 0.0, 0.0, 1.0] },
    Key3 { t: 3.4064, v: [0.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 3.8874, v: [-6.3455, 19.7263, 7.2259], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C15_SQ: [Key2; 5] = [
    Key2 { t: 0.68, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.92, v: [1.12, 0.88], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.14, v: [0.93, 1.09], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.36, v: [1.04, 0.97], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.6, v: [1.0, 1.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C15_EV: [FaceEvent; 3] = [
    FaceEvent { t: 0.055, face: 0 },
    FaceEvent { t: 0.7522, face: 1 },
    FaceEvent { t: 3.1884, face: 0 },
];
static C16_ROT: [Key3; 3] = [
    Key3 { t: 0.0, v: [2.3121, -34.6981, 6.2872], ease: [0.001, 0.001, 0.999, 0.999] },
    Key3 { t: 3.0421, v: [-15.8963, 393.2932, 25.3848], ease: [0.001, 0.001, 0.999, 0.999] },
    Key3 { t: 5.6855, v: [-26.2, 719.4, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C17_ROT: [Key3; 2] = [
    Key3 { t: 0.0, v: [-5.8617, -66.4858, 11.0139], ease: [0.001, 0.001, 0.999, 0.999] },
    Key3 { t: 10.0, v: [-5.8617, 293.5142, 11.0139], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C18_POS: [Key2; 1] = [
    Key2 { t: 0.0, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C18_ROT: [Key3; 2] = [
    Key3 { t: 0.0, v: [-35.0, -28.5, 8.9], ease: [0.001, 0.001, 0.999, 0.999] },
    Key3 { t: 3.9549, v: [30.3, -25.0303, 25.8386], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C18_LIDS: [Key1; 3] = [
    Key1 { t: 2.0214, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.1384, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 2.2813999999999997, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
];
static C19_POS: [Key2; 8] = [
    Key2 { t: 0.0081, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.348, v: [0.0, -0.0989], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.5874, v: [0.0, 0.0465], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.8344, v: [0.0, 0.0047], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.2184, v: [0.0, 0.0], ease: [0.42, 0.0, 0.2774, 0.9368] },
    Key2 { t: 1.6186, v: [0.1266, 0.0], ease: [0.6037, -0.0305, 0.2701, 0.9283] },
    Key2 { t: 2.0602, v: [-0.1362, 0.0], ease: [0.4837, -0.0954, 0.2655, 1.0] },
    Key2 { t: 2.5931, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C19_ROT: [Key3; 8] = [
    Key3 { t: 0.0, v: [-17.3309, 2.2633, 15.4436], ease: [0.73, -0.1241, 0.4059, 1.005] },
    Key3 { t: 0.3458, v: [9.6386, 2.0259, -1.2528], ease: [0.4225, 0.0023, 0.58, 0.9927] },
    Key3 { t: 0.5814, v: [-15.366, -2.6198, -2.1655], ease: [0.7322, -0.0117, 0.0, 0.9141] },
    Key3 { t: 0.8344, v: [4.338, 0.4935, -3.7087], ease: [0.158, -0.0761, 0.3205, 1.0964] },
    Key3 { t: 1.2184, v: [-0.2793, 0.0, 0.0], ease: [0.7203, 0.0, 0.4146, 0.9498] },
    Key3 { t: 1.6186, v: [-5.3991, 14.5305, 3.1286], ease: [0.6037, -0.0305, 0.2701, 0.9305] },
    Key3 { t: 2.0602, v: [-2.0883, -10.8142, -20.0094], ease: [0.4837, -0.0954, 0.2655, 1.0] },
    Key3 { t: 2.5931, v: [-17.3309, 2.2633, 15.4436], ease: [0.73, -0.1241, 0.4059, 1.005] },
];
static C20_POS: [Key2; 6] = [
    Key2 { t: 0.0081, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.348, v: [0.0, -0.0989], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 0.8344, v: [0.0, 0.0047], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 1.3657, v: [0.1266, 0.0], ease: [0.6037, -0.0305, 0.2701, 0.9283] },
    Key2 { t: 2.0602, v: [-0.1362, 0.0], ease: [0.4837, -0.0954, 0.2655, 1.0] },
    Key2 { t: 2.5931, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C20_ROT: [Key3; 7] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.73, -0.1241, 0.4059, 1.005] },
    Key3 { t: 0.3458, v: [9.6386, 2.0259, -1.2528], ease: [0.4225, 0.0023, 0.58, 0.9927] },
    Key3 { t: 0.8344, v: [-13.1587, -16.908, -2.9144], ease: [0.158, -0.0761, 0.3205, 1.0964] },
    Key3 { t: 1.2184, v: [3.3337, 21.5432, 4.4617], ease: [0.7203, 0.0, 0.4146, 0.9498] },
    Key3 { t: 1.6186, v: [-5.3991, 14.5305, 3.1286], ease: [0.6037, -0.0305, 0.2701, 0.9305] },
    Key3 { t: 2.0602, v: [-2.0883, -10.8142, -20.0094], ease: [0.4837, -0.0954, 0.2655, 1.0] },
    Key3 { t: 2.5931, v: [-15.8963, 33.2932, 25.3848], ease: [0.73, -0.1241, 0.4059, 1.005] },
];
static C20_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.8344, face: 2 },
    FaceEvent { t: 2.1679, face: 0 },
];
static C21_POS: [Key2; 4] = [
    Key2 { t: 0.0075, v: [0.0, 0.0], ease: [0.807, 0.0607, 0.2218, 1.053] },
    Key2 { t: 0.6967, v: [0.163, 0.1061], ease: [0.6337, 0.0392, 0.2406, 0.9552] },
    Key2 { t: 1.3, v: [-0.1611, 0.1113], ease: [0.807, 0.0607, 0.0597, 0.9976] },
    Key2 { t: 2.3831, v: [0.0, 0.0], ease: [0.7623, -0.3927, 0.2218, 1.053] },
];
static C21_ROT: [Key3; 4] = [
    Key3 { t: 0.0075, v: [-30.1147, -0.3482, 10.6577], ease: [0.807, 0.0607, 0.2218, 1.053] },
    Key3 { t: 0.6967, v: [-25.9839, 7.7676, -17.9788], ease: [0.6337, 0.0392, 0.2406, 0.9552] },
    Key3 { t: 1.3, v: [-27.3163, -1.3907, 11.3016], ease: [0.807, 0.0607, 0.0597, 0.9976] },
    Key3 { t: 2.3831, v: [-30.1147, 359.6518, 10.6577], ease: [0.5459, -0.1649, 0.58, 1.0] },
];
static C21_EV: [FaceEvent; 1] = [
    FaceEvent { t: 0.093, face: 5 },
];
static C22_POS: [Key2; 11] = [
    Key2 { t: 0.4874, v: [0.0, 0.0], ease: [0.3992, -0.1381, 0.1595, 1.0] },
    Key2 { t: 1.3832, v: [-0.1465, 0.0273], ease: [0.5825, 0.3102, 0.0462, 1.3611] },
    Key2 { t: 1.7797, v: [-0.1465, 0.0273], ease: [0.2201, 0.3102, 0.0462, 0.9652] },
    Key2 { t: 2.5961, v: [0.0621, 0.0364], ease: [0.6823, 0.0398, 0.58, 0.7463] },
    Key2 { t: 3.0664, v: [-0.0165, 0.0804], ease: [0.8034, -0.0828, 0.651, 0.8128] },
    Key2 { t: 3.4261, v: [-0.0089, -0.2136], ease: [0.1744, -0.5, 0.8866, -0.2214] },
    Key2 { t: 4.0044, v: [-0.0052, -0.1252], ease: [0.0238, 0.3134, 0.0449, 1.0658] },
    Key2 { t: 5.005, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 6.2988, v: [0.0381, -0.0193], ease: [0.5769, 0.0078, 0.1261, 0.9599] },
    Key2 { t: 6.9524, v: [-0.25, -0.0041], ease: [0.8326, -0.0639, 0.3654, 1.0353] },
    Key2 { t: 7.901, v: [0.0, 0.0], ease: [0.3992, -0.1381, 0.1595, 1.0] },
];
static C22_ROT: [Key3; 11] = [
    Key3 { t: 0.4874, v: [0.0, 0.0, 0.0], ease: [0.3992, -0.1381, 0.1595, 1.0] },
    Key3 { t: 1.3832, v: [-11.0132, -20.0598, -12.8968], ease: [0.5825, 0.3102, 0.0462, 1.3611] },
    Key3 { t: 1.7797, v: [-17.4898, -18.704, -12.6782], ease: [0.2201, 0.3102, 0.0462, 0.9652] },
    Key3 { t: 2.5961, v: [-14.5549, 17.1648, 9.3765], ease: [0.6823, 0.0398, 0.58, 0.924] },
    Key3 { t: 3.1796, v: [-24.5863, 0.1413, -0.7477], ease: [0.8034, -0.0828, 0.9143, 0.4851] },
    Key3 { t: 3.4679, v: [-1.0943, -1.1346, -0.7117], ease: [0.1204, -0.1887, 0.9482, -0.2092] },
    Key3 { t: 4.0019, v: [-147.1107, -0.6758, -0.4239], ease: [0.0313, 0.8645, 0.0449, 1.0658] },
    Key3 { t: 5.005, v: [-360.0, 0.0, 0.0], ease: [0.7971, -0.5, 0.2412, 0.7362] },
    Key3 { t: 6.2988, v: [-364.8932, 18.6262, -0.2598], ease: [0.5769, 0.0078, 0.1261, 0.9743] },
    Key3 { t: 6.9524, v: [-366.8042, -23.3653, -3.3392], ease: [0.8326, -0.0639, 0.3654, 1.0353] },
    Key3 { t: 7.901, v: [-360.0, 0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C22_LIDS: [Key1; 3] = [
    Key1 { t: 1.1672, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.2842, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.4272, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
];
static C22_EV: [FaceEvent; 4] = [
    FaceEvent { t: 1.7797, face: 2 },
    FaceEvent { t: 5.6433, face: 0 },
    FaceEvent { t: 6.2988, face: 7 },
    FaceEvent { t: 7.3115, face: 0 },
];
static C23_POS: [Key2; 4] = [
    Key2 { t: 0.1775, v: [0.0, 0.0], ease: [0.8071, 0.0267, 0.054, 1.052] },
    Key2 { t: 1.4141, v: [-0.1, 0.0], ease: [0.7055, 0.1529, 0.0, 0.9011] },
    Key2 { t: 2.75, v: [0.1, -0.002], ease: [0.824, -0.2479, 0.2994, 1.0] },
    Key2 { t: 4.7824, v: [0.0, 0.0], ease: [0.42, 0.0, 0.0707, 1.3032] },
];
static C23_ROT: [Key3; 6] = [
    Key3 { t: 0.1775, v: [0.0, 0.0, 0.0], ease: [0.8071, 0.0267, 0.054, 1.052] },
    Key3 { t: 1.4141, v: [1.4315, -16.1403, -36.0518], ease: [0.7055, 0.1529, 0.0, 0.9508] },
    Key3 { t: 2.75, v: [-3.7937, 16.145, 23.1116], ease: [0.8145, 0.0587, 0.7187, 0.8221] },
    Key3 { t: 3.3004, v: [-0.6585, 32.0945, 23.0028], ease: [0.9529, -0.0341, 0.7143, 0.5254] },
    Key3 { t: 3.8963, v: [-0.0302, -273.029, 5.7576], ease: [0.1127, 0.669, 0.2317, 0.9738] },
    Key3 { t: 4.7824, v: [-0.0273, -360.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C23_SC: [Key1; 5] = [
    Key1 { t: 0.1778, v: 0.6, ease: [0.8071, 0.0267, 0.054, 0.901] },
    Key1 { t: 1.4141, v: 0.4216, ease: [0.7585, -0.0898, 0.3075, 0.9071] },
    Key1 { t: 2.25, v: 0.5282, ease: [1.0, 0.1253, 0.3852, 0.8426] },
    Key1 { t: 2.9883, v: 0.6153, ease: [0.6186, -0.2688, 0.3417, 1.0] },
    Key1 { t: 4.6082, v: 0.6, ease: [0.8071, 0.0267, 0.054, 1.052] },
];
static C23_EV: [FaceEvent; 3] = [
    FaceEvent { t: 0.7466, face: 7 },
    FaceEvent { t: 2.5561, face: 2 },
    FaceEvent { t: 3.7592, face: 0 },
];
static C24_POS: [Key2; 7] = [
    Key2 { t: 0.1749, v: [-0.0684, 0.0], ease: [0.4805, 0.0614, 0.999, 1.5] },
    Key2 { t: 1.5108, v: [0.0321, -0.002], ease: [0.001, 0.2409, 0.58, 1.0] },
    Key2 { t: 1.7972, v: [-0.0684, 0.0], ease: [0.4805, 0.0614, 0.999, 1.5] },
    Key2 { t: 3.133, v: [0.0321, -0.002], ease: [0.001, 0.2409, 0.58, 1.0] },
    Key2 { t: 3.4083, v: [-0.0684, 0.0], ease: [0.4805, 0.0614, 0.999, 1.5] },
    Key2 { t: 4.7774, v: [0.0321, -0.002], ease: [0.001, 0.2409, 0.58, 1.0] },
    Key2 { t: 5.0, v: [-0.0684, 0.0], ease: [0.4805, 0.0614, 0.999, 1.5] },
];
static C24_ROT: [Key3; 7] = [
    Key3 { t: 0.1749, v: [22.8083, -5.4744, -34.8547], ease: [0.4805, 0.0614, 0.9994, 1.5] },
    Key3 { t: 1.5108, v: [25.8224, 8.1635, 36.3493], ease: [0.0, 0.2409, 0.58, 1.0] },
    Key3 { t: 1.7972, v: [22.8083, -5.4744, -34.8547], ease: [0.4805, 0.0614, 0.9994, 1.5] },
    Key3 { t: 3.133, v: [25.8224, 8.1635, 36.3493], ease: [0.0, 0.2409, 0.58, 1.0] },
    Key3 { t: 3.4083, v: [22.8083, -5.4744, -34.8547], ease: [0.4805, 0.0614, 0.9994, 1.5] },
    Key3 { t: 4.7774, v: [25.8224, 8.1635, 36.3493], ease: [0.0, 0.2409, 0.58, 1.0] },
    Key3 { t: 5.0, v: [22.8083, -5.4744, -34.8547], ease: [0.4805, 0.0614, 0.9994, 1.5] },
];
static C24_EV: [FaceEvent; 1] = [
    FaceEvent { t: 0.0, face: 2 },
];
static C25_POS: [Key2; 3] = [
    Key2 { t: 1.5264, v: [0.0, 0.0], ease: [0.8184, 0.0, 0.4206, 0.8916] },
    Key2 { t: 2.2538, v: [0.133, 0.086], ease: [0.7165, -0.0706, 0.1586, 1.0] },
    Key2 { t: 2.637, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C25_ROT: [Key3; 9] = [
    Key3 { t: 0.0, v: [-2.9759, -26.2345, -3.2544], ease: [0.7818, 0.1535, 0.3269, 1.1174] },
    Key3 { t: 0.0038, v: [2.4616, -24.921, 2.7905], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.5222, v: [20.1657, -20.6444, 22.4727], ease: [0.3623, -0.1742, 0.2876, 1.2453] },
    Key3 { t: 1.5264, v: [-20.9887, -21.2485, -6.2057], ease: [0.4942, -0.031, 0.2908, 1.0] },
    Key3 { t: 2.2538, v: [-23.758, 24.8363, 18.8208], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 2.637, v: [8.3161, -27.3907, -9.5317], ease: [0.1225, -0.0026, 0.7043, 0.5773] },
    Key3 { t: 3.4945, v: [6.3335, -0.1763, 0.6566], ease: [0.42, 0.5038, 0.58, 1.0] },
    Key3 { t: 4.2538, v: [8.1704, 24.7297, 10.3951], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 4.9711, v: [2.4616, -24.921, 2.7905], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C25_EV: [FaceEvent; 1] = [
    FaceEvent { t: 0.0038, face: 6 },
];
static C26_POS: [Key2; 4] = [
    Key2 { t: 0.6167, v: [0.0, 0.0], ease: [0.5771, 0.0, 0.4165, 1.0] },
    Key2 { t: 1.4191, v: [-0.1639, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
    Key2 { t: 2.2684, v: [-0.1639, 0.059], ease: [0.5807, 0.0, 0.0, 1.0] },
    Key2 { t: 3.161, v: [0.0, 0.0], ease: [0.5771, 0.0, 0.4165, 1.0] },
];
static C26_ROT: [Key3; 8] = [
    Key3 { t: 0.0, v: [-15.8963, 33.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 0.6167, v: [-15.8963, 33.2932, 25.3848], ease: [0.8626, -0.0416, 0.2595, 1.0498] },
    Key3 { t: 1.4191, v: [-2.9759, -26.2345, -3.2544], ease: [0.7818, 0.1535, 0.3269, 1.1174] },
    Key3 { t: 2.2684, v: [-31.5848, -3.7108, 24.0714], ease: [0.3623, -0.1742, 0.2876, 1.2453] },
    Key3 { t: 2.7962, v: [-27.8741, 0.7392, 5.0071], ease: [0.42, 0.0449, 0.58, 1.0] },
    Key3 { t: 3.2726, v: [-19.2556, -17.4141, -7.0231], ease: [0.4942, -0.031, 0.2908, 1.0] },
    Key3 { t: 3.8436, v: [-10.0644, 12.9828, 19.1923], ease: [0.42, 0.0, 0.58, 1.0] },
    Key3 { t: 3.9806, v: [-15.8963, 33.2932, 25.3848], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C26_EV: [FaceEvent; 2] = [
    FaceEvent { t: 0.0596, face: 0 },
    FaceEvent { t: 2.2434, face: 2 },
];
static C27_POS: [Key2; 8] = [
    Key2 { t: 0.4874, v: [0.0, 0.0], ease: [0.6778, -0.2244, 0.1595, 1.0] },
    Key2 { t: 1.3832, v: [-0.1465, 0.0273], ease: [0.5825, 0.3102, 0.0462, 1.3611] },
    Key2 { t: 1.7797, v: [-0.1465, 0.0273], ease: [0.2201, 0.3102, 0.0462, 0.9652] },
    Key2 { t: 2.5961, v: [0.0621, 0.0364], ease: [0.6823, 0.0398, 0.58, 0.7463] },
    Key2 { t: 3.0664, v: [-0.0165, 0.0804], ease: [0.8034, -0.0828, 0.651, 0.8128] },
    Key2 { t: 3.4261, v: [-0.0089, -0.2136], ease: [0.1744, -0.5, 0.8866, -0.2214] },
    Key2 { t: 4.0044, v: [-0.0052, -0.1252], ease: [0.0238, 0.3134, 0.0449, 1.0658] },
    Key2 { t: 4.8939, v: [0.0, 0.0], ease: [0.42, 0.0, 0.58, 1.0] },
];
static C27_ROT: [Key3; 8] = [
    Key3 { t: 0.4874, v: [0.0, 0.0, 0.0], ease: [0.6778, -0.2244, 0.1595, 1.0] },
    Key3 { t: 1.3832, v: [-11.0132, -20.0598, -12.8968], ease: [0.5825, 0.3102, 0.0462, 1.3611] },
    Key3 { t: 1.7797, v: [-17.4898, -18.704, -12.6782], ease: [0.2201, 0.3102, 0.0462, 0.9652] },
    Key3 { t: 2.5961, v: [-14.5549, 17.1648, 9.3765], ease: [0.6823, 0.0398, 0.58, 0.924] },
    Key3 { t: 3.1796, v: [-24.5863, 0.1413, -0.7477], ease: [0.8034, -0.0828, 0.9143, 0.4851] },
    Key3 { t: 3.4679, v: [-1.0943, -1.1346, -0.7117], ease: [0.1204, -0.1887, 0.9482, -0.2092] },
    Key3 { t: 4.0019, v: [-147.1107, -0.6758, -0.4239], ease: [0.0313, 0.8645, 0.0449, 1.0658] },
    Key3 { t: 4.8939, v: [-360.0, 0.0, 0.0], ease: [0.7971, -0.5, 0.2412, 0.7362] },
];
static C27_LIDS: [Key1; 3] = [
    Key1 { t: 1.1672, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.2797, v: 1.0, ease: [0.42, 0.0, 0.58, 1.0] },
    Key1 { t: 1.4172, v: 0.0, ease: [0.42, 0.0, 0.58, 1.0] },
];
static C27_EV: [FaceEvent; 2] = [
    FaceEvent { t: 1.8508, face: 2 },
    FaceEvent { t: 4.8939, face: 0 },
];

pub const CLIPS: [ClipDef; 28] = [
    ClipDef {
        name: "Blocked_A",
        duration: 2.12,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C0_POS,
        rotation: &C0_ROT,
        squash: &[],
        scale: &C0_SC,
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C0_EV,
    },
    ClipDef {
        name: "Blocked_B",
        duration: 3.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C1_POS,
        rotation: &C1_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C1_EV,
    },
    ClipDef {
        name: "Blocked_C",
        duration: 1.4,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C2_POS,
        rotation: &C2_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C2_EV,
    },
    ClipDef {
        name: "Bodymoves_A",
        duration: 5.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C3_POS,
        rotation: &C3_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Done_A",
        duration: 3.7,
        squash_anchor: -1.0,
        rest_time: 0.07228455190755256,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C4_POS,
        rotation: &C4_ROT,
        squash: &C4_SQ,
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C4_EV,
    },
    ClipDef {
        name: "Done_B",
        duration: 1.8,
        squash_anchor: -1.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: false,
        position: &[],
        rotation: &[],
        squash: &C5_SQ,
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C5_EV,
    },
    ClipDef {
        name: "Done_C",
        duration: 2.0,
        squash_anchor: -1.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C6_POS,
        rotation: &C6_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C6_EV,
    },
    ClipDef {
        name: "Idle_A",
        duration: 6.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C7_POS,
        rotation: &C7_ROT,
        squash: &[],
        scale: &[],
        lids: &C7_LIDS,
        opacity: &[],
        eye_size: &[],
        events: &C7_EV,
    },
    ClipDef {
        name: "Idle_B",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C8_POS,
        rotation: &C8_ROT,
        squash: &[],
        scale: &C8_SC,
        lids: &C8_LIDS,
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Idle_D",
        duration: 6.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C9_ROT,
        squash: &[],
        scale: &[],
        lids: &C9_LIDS,
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Logo_A",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C10_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Logo_B",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C11_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Marketing_A",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C12_POS,
        rotation: &C12_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C12_EV,
    },
    ClipDef {
        name: "Marketing_B",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C13_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C13_EV,
    },
    ClipDef {
        name: "Marketing_C",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C14_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C14_EV,
    },
    ClipDef {
        name: "Marketing_D",
        duration: 4.0,
        squash_anchor: -1.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C15_ROT,
        squash: &C15_SQ,
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C15_EV,
    },
    ClipDef {
        name: "Rotation_A",
        duration: 6.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C16_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Rotation_B",
        duration: 10.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &[],
        rotation: &C17_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Rotation_C",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C18_POS,
        rotation: &C18_ROT,
        squash: &[],
        scale: &[],
        lids: &C18_LIDS,
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Streaming_A",
        duration: 2.6,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C19_POS,
        rotation: &C19_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &[],
    },
    ClipDef {
        name: "Streaming_B",
        duration: 2.6,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C20_POS,
        rotation: &C20_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C20_EV,
    },
    ClipDef {
        name: "Streaming_C",
        duration: 2.4,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C21_POS,
        rotation: &C21_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C21_EV,
    },
    ClipDef {
        name: "Working_A",
        duration: 8.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C22_POS,
        rotation: &C22_ROT,
        squash: &[],
        scale: &[],
        lids: &C22_LIDS,
        opacity: &[],
        eye_size: &[],
        events: &C22_EV,
    },
    ClipDef {
        name: "Working_B",
        duration: 4.8,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C23_POS,
        rotation: &C23_ROT,
        squash: &[],
        scale: &C23_SC,
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C23_EV,
    },
    ClipDef {
        name: "Working_C",
        duration: 5.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C24_POS,
        rotation: &C24_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C24_EV,
    },
    ClipDef {
        name: "Working_D",
        duration: 5.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C25_POS,
        rotation: &C25_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C25_EV,
    },
    ClipDef {
        name: "Working_E",
        duration: 4.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C26_POS,
        rotation: &C26_ROT,
        squash: &[],
        scale: &[],
        lids: &[],
        opacity: &[],
        eye_size: &[],
        events: &C26_EV,
    },
    ClipDef {
        name: "Working_F",
        duration: 5.0,
        squash_anchor: 0.0,
        rest_time: 0.0,
        has_inspect: true,
        inspect_bias: -1.0,
        inspect_follow: true,
        position: &C27_POS,
        rotation: &C27_ROT,
        squash: &[],
        scale: &[],
        lids: &C27_LIDS,
        opacity: &[],
        eye_size: &[],
        events: &C27_EV,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpinnerPattern {
    Dots, Orbit, Radar, Progress, Gather, Wave, Send, Receive, Dock, Ball, Pencil, Bang, Standby,
}

pub const BAG_COUNT: usize = 20;
pub const MAX_BAG_LEN: usize = 6;

static BAG_0: [u8; 5] = [8, 8, 9, 8, 7];
static BAG_1: [u8; 1] = [8];
static BAG_2: [u8; 1] = [9];
static BAG_3: [u8; 3] = [19, 20, 21];
static BAG_4: [u8; 6] = [22, 23, 24, 25, 26, 27];
static BAG_5: [u8; 1] = [0];
static BAG_6: [u8; 2] = [5, 4];
static BAG_7: [u8; 1] = [1];
static BAG_8: [u8; 1] = [4];
static BAG_9: [u8; 1] = [6];
static BAG_10: [u8; 1] = [5];
static BAG_11: [u8; 1] = [13];
static BAG_12: [u8; 1] = [23];
static BAG_13: [u8; 1] = [3];
static BAG_14: [u8; 1] = [2];
static BAG_15: [u8; 1] = [16];
static BAG_16: [u8; 1] = [18];
static BAG_17: [u8; 2] = [10, 11];
static BAG_18: [u8; 4] = [12, 13, 14, 15];
static BAG_19: [u8; 1] = [17];
pub const BAG_LISTS: [&'static [u8]; 20] = [
    &BAG_0,
    &BAG_1,
    &BAG_2,
    &BAG_3,
    &BAG_4,
    &BAG_5,
    &BAG_6,
    &BAG_7,
    &BAG_8,
    &BAG_9,
    &BAG_10,
    &BAG_11,
    &BAG_12,
    &BAG_13,
    &BAG_14,
    &BAG_15,
    &BAG_16,
    &BAG_17,
    &BAG_18,
    &BAG_19,
];

#[derive(Debug, Clone, Copy)]
pub struct StateDef {
    pub name: &'static str,
    pub bag_group: u8,
    pub compact_bag_group: i8,
    pub face: i8, // -1 = none
    pub morph: Option<&'static str>,
    pub spinner: Option<SpinnerPattern>,
    pub next_state: i8, // -1 = none
    pub hold_seconds: f64, // < 0.0 = none
}

pub const STATES: [StateDef; 50] = [
    StateDef {
        name: "idle",
        bag_group: 0,
        compact_bag_group: 1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "listening",
        bag_group: 2,
        compact_bag_group: -1,
        face: 6,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "thinking",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("thinking"),
        spinner: Some(SpinnerPattern::Dots),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "streaming",
        bag_group: 3,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "searching",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("radar"),
        spinner: Some(SpinnerPattern::Radar),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "reading",
        bag_group: 4,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "working",
        bag_group: 4,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "coding",
        bag_group: 4,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "running",
        bag_group: 4,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "computing",
        bag_group: 4,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "controlling",
        bag_group: 4,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "waiting",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("orbit"),
        spinner: Some(SpinnerPattern::Orbit),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "blocked",
        bag_group: 5,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: 29,
        hold_seconds: 120.0,
    },
    StateDef {
        name: "finished",
        bag_group: 6,
        compact_bag_group: -1,
        face: 1,
        morph: None,
        spinner: None,
        next_state: 0,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "failed",
        bag_group: 7,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: 0,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "sleeping",
        bag_group: 1,
        compact_bag_group: -1,
        face: 4,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "waking",
        bag_group: 1,
        compact_bag_group: -1,
        face: 2,
        morph: None,
        spinner: None,
        next_state: 0,
        hold_seconds: 1.6,
    },
    StateDef {
        name: "happy",
        bag_group: 8,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "excited",
        bag_group: 9,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "laughing",
        bag_group: 10,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "proud",
        bag_group: 11,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "curious",
        bag_group: 12,
        compact_bag_group: -1,
        face: 7,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "playful",
        bag_group: 13,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "shy",
        bag_group: 2,
        compact_bag_group: -1,
        face: 6,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "surprised",
        bag_group: 1,
        compact_bag_group: -1,
        face: 2,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "suspicious",
        bag_group: 2,
        compact_bag_group: -1,
        face: 5,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "angry",
        bag_group: 5,
        compact_bag_group: -1,
        face: 5,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "confused",
        bag_group: 5,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "sad",
        bag_group: 7,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "drowsy",
        bag_group: 14,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "bored",
        bag_group: 1,
        compact_bag_group: -1,
        face: 4,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "scared",
        bag_group: 2,
        compact_bag_group: -1,
        face: 2,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "celebrate",
        bag_group: 15,
        compact_bag_group: -1,
        face: 1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "approving",
        bag_group: 16,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: 0,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "progress",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("progress"),
        spinner: Some(SpinnerPattern::Progress),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "spawning",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("spawning"),
        spinner: Some(SpinnerPattern::Gather),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "dictating",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("dictating"),
        spinner: Some(SpinnerPattern::Wave),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "sending",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("sending"),
        spinner: Some(SpinnerPattern::Send),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "receiving",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("receiving"),
        spinner: Some(SpinnerPattern::Receive),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "uploading",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("uploading"),
        spinner: Some(SpinnerPattern::Dock),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "writing",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("writing"),
        spinner: Some(SpinnerPattern::Pencil),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "alerting",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("alerting"),
        spinner: Some(SpinnerPattern::Bang),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "bouncing",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("bouncing"),
        spinner: Some(SpinnerPattern::Ball),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "powering-down",
        bag_group: 1,
        compact_bag_group: -1,
        face: -1,
        morph: Some("powering-down"),
        spinner: Some(SpinnerPattern::Standby),
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "humming",
        bag_group: 1,
        compact_bag_group: -1,
        face: 6,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "notifying",
        bag_group: 10,
        compact_bag_group: -1,
        face: 2,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "dragging",
        bag_group: 1,
        compact_bag_group: -1,
        face: 2,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "logo",
        bag_group: 17,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "showcase",
        bag_group: 18,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
    StateDef {
        name: "turntable",
        bag_group: 19,
        compact_bag_group: -1,
        face: -1,
        morph: None,
        spinner: None,
        next_state: -1,
        hold_seconds: -1.0,
    },
];

pub fn resolve_state_index(name: &str) -> Option<u8> {
    let canonical = match name {
        "dots" => "thinking",
        "radar" => "searching",
        "orbit" => "waiting",
        "loading" => "progress",
        "queued" => "waiting",
        "stopping" => "powering-down",
        other => other,
    };
    match canonical {
        "idle" => Some(0),
        "listening" => Some(1),
        "thinking" => Some(2),
        "streaming" => Some(3),
        "searching" => Some(4),
        "reading" => Some(5),
        "working" => Some(6),
        "coding" => Some(7),
        "running" => Some(8),
        "computing" => Some(9),
        "controlling" => Some(10),
        "waiting" => Some(11),
        "blocked" => Some(12),
        "finished" => Some(13),
        "failed" => Some(14),
        "sleeping" => Some(15),
        "waking" => Some(16),
        "happy" => Some(17),
        "excited" => Some(18),
        "laughing" => Some(19),
        "proud" => Some(20),
        "curious" => Some(21),
        "playful" => Some(22),
        "shy" => Some(23),
        "surprised" => Some(24),
        "suspicious" => Some(25),
        "angry" => Some(26),
        "confused" => Some(27),
        "sad" => Some(28),
        "drowsy" => Some(29),
        "bored" => Some(30),
        "scared" => Some(31),
        "celebrate" => Some(32),
        "approving" => Some(33),
        "progress" => Some(34),
        "spawning" => Some(35),
        "dictating" => Some(36),
        "sending" => Some(37),
        "receiving" => Some(38),
        "uploading" => Some(39),
        "writing" => Some(40),
        "alerting" => Some(41),
        "bouncing" => Some(42),
        "powering-down" => Some(43),
        "humming" => Some(44),
        "notifying" => Some(45),
        "dragging" => Some(46),
        "logo" => Some(47),
        "showcase" => Some(48),
        "turntable" => Some(49),
        _ => None,
    }
}
