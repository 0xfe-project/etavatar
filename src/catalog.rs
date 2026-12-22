//! What an app needs to let people pick an avatar and to read the seed it is kept as.

use nsh_core::prelude::*;

use crate::data::{COLORS, PRESETS};
use crate::shapes::SHAPES;

/// The states an avatar's owner can be in.
const STATES: [&str; 22] = [
    "idle",
    "listening",
    "thinking",
    "streaming",
    "searching",
    "reading",
    "working",
    "coding",
    "running",
    "computing",
    "controlling",
    "progress",
    "waiting",
    "queued",
    "blocked",
    "sending",
    "receiving",
    "finished",
    "failed",
    "stopping",
    "sleeping",
    "waking",
];

/// A seed that names no look draws one from the first shapes and colours of the tables. The pool
/// stays this size so that a drawn avatar keeps its look when the tables grow.
const DRAWN_SHAPES: usize = 16;
const DRAWN_COLORS: usize = 8;

/// The flat silhouette closest to each 3D preset.
const PRESET_SHAPES: [(&str, &str); 20] = [
    ("sunee", "claude"),
    ("strobi", "circle"),
    ("kirby", "pebble"),
    ("cubee", "squircle"),
    ("nova", "capsule"),
    ("triangle", "triangle"),
    ("hexagon", "hexagon"),
    ("cloudee", "cloud"),
    ("citrus", "droplet"),
    ("freddy", "bear"),
    ("ghost", "ghost"),
    ("bean", "bean"),
    ("flower", "flower"),
    ("diamond", "diamond"),
    ("leaf", "leaf"),
    ("onee", "onigiri"),
    ("chicken", "chicken"),
    ("dog", "dog"),
    ("lemon", "lemon"),
    ("frog", "frog"),
];

/// The place in the silhouettes of the one closest to the preset at `index`.
pub(crate) fn shape_of_preset(index: usize) -> usize {
    let id = PRESETS[index].id;
    let shape = PRESET_SHAPES.iter().find(|(preset, _)| *preset == id).map_or(id, |(_, s)| s);
    crate::shapes::shape_index(shape)
}

/// A colour an avatar can have.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AvatarColor {
    /// The `color` of [`NativeAvatar`](crate::NativeAvatar).
    pub id: String,
    /// The body's colour, `#RRGGBB`.
    pub hex: String,
}

/// The look a seed names.
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AvatarLook {
    /// `3d` or `2d`.
    pub mode: String,
    /// The `preset` of [`NativeAvatar`](crate::NativeAvatar) in that mode.
    pub preset: String,
    /// The flat silhouette: the preset itself in 2D, the closest one to it in 3D.
    pub shape: String,
    /// The `color` of [`NativeAvatar`](crate::NativeAvatar).
    pub color: String,
}

/// The looks and states avatars come in, and the seeds that name a look.
#[module]
pub struct Avatars;

#[module]
impl Avatars {
    /// The flat silhouettes, the `preset` of a 2D avatar.
    pub fn shapes() -> Vec<String> {
        SHAPES.iter().map(|s| s.id.to_owned()).collect()
    }

    /// The solid characters, the `preset` of a 3D avatar.
    pub fn presets() -> Vec<String> {
        PRESETS.iter().map(|p| p.id.to_owned()).collect()
    }

    /// The colours.
    pub fn colors() -> Vec<AvatarColor> {
        let hex = |[r, g, b]: [u8; 3]| format!("#{r:02X}{g:02X}{b:02X}");
        COLORS
            .iter()
            .map(|c| AvatarColor {
                id: c.id.to_owned(),
                hex: hex(c.body_rgb),
            })
            .collect()
    }

    /// The lifecycle states.
    pub fn states() -> Vec<String> {
        STATES.map(str::to_owned).to_vec()
    }

    /// The look `seed` names: `etavatar:v3:<shape>:<color>` (or `v1`) a flat one,
    /// `etavatar:v2:<preset>:<color>` a solid one. Any other text always draws the same flat one.
    pub fn decode(seed: String) -> AvatarLook {
        decode(&seed)
    }

    /// The seed that names a look.
    pub fn encode(mode: String, preset: String, color: String) -> String {
        let version = if crate::is_3d_mode(&mode) { "v2" } else { "v3" };
        format!("etavatar:{version}:{preset}:{color}")
    }
}

fn decode(seed: &str) -> AvatarLook {
    let look = |mode: &str, preset: &str, shape: &str, color: &str| AvatarLook {
        mode: mode.to_owned(),
        preset: preset.to_owned(),
        shape: shape.to_owned(),
        color: color.to_owned(),
    };
    let parts: Vec<&str> = seed.split(':').collect();
    if let ["etavatar", version, preset, color, ..] = parts[..] {
        let color = COLORS
            .iter()
            .find(|c| c.id == color)
            .unwrap_or(&COLORS[0])
            .id;
        match version {
            "v2" => {
                let known = PRESET_SHAPES.iter().find(|(id, _)| *id == preset);
                let (preset, shape) = known.unwrap_or(&PRESET_SHAPES[0]);
                return look("3d", preset, shape, color);
            }
            "v1" | "v3" => {
                let shape = SHAPES
                    .iter()
                    .find(|s| s.id == preset)
                    .unwrap_or(&SHAPES[0])
                    .id;
                return look("2d", shape, shape, color);
            }
            _ => {}
        }
    }
    let h = hash(seed) as usize;
    let shape = SHAPES[h % DRAWN_SHAPES].id;
    look(
        "2d",
        shape,
        shape,
        COLORS[h / DRAWN_SHAPES % DRAWN_COLORS].id,
    )
}

/// FNV-1a over the UTF-16 units, finished with murmur3's `fmix32` so every character reaches the
/// low bits a shape is picked from.
fn hash(text: &str) -> u32 {
    let mut h = text.encode_utf16().fold(2_166_136_261u32, |h, unit| {
        (h ^ unit as u32).wrapping_mul(16_777_619)
    });
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(seed: &str) -> [String; 4] {
        let look = decode(seed);
        [look.mode, look.preset, look.shape, look.color]
    }

    #[test]
    fn seeds_name_their_look() {
        assert_eq!(
            named("etavatar:v3:frog:lemon"),
            ["2d", "frog", "frog", "lemon"]
        );
        assert_eq!(named("etavatar:v1:bear:sky"), ["2d", "bear", "bear", "sky"]);
        assert_eq!(
            named("etavatar:v2:cloudee:mint"),
            ["3d", "cloudee", "cloud", "mint"]
        );
        assert_eq!(named("etavatar:v2:frog:lemon"), ["3d", "frog", "frog", "lemon"]);
        assert_eq!(
            named("etavatar:v3:unicorn:mauve"),
            ["2d", "claude", "claude", "coral"]
        );
    }

    #[test]
    fn a_drawn_look_stays_the_same() {
        assert_eq!(named("agent"), ["2d", "ghost", "ghost", "tangerine"]);
        assert_eq!(named("captain"), ["2d", "squircle", "squircle", "mint"]);
        assert_eq!(named("a1b2c3d4"), ["2d", "circle", "circle", "tangerine"]);
        assert_eq!(named("小助手"), ["2d", "pebble", "pebble", "tangerine"]);
        assert_eq!(named("7f3e9c21"), ["2d", "squircle", "squircle", "mint"]);
        assert_eq!(named("writer-2"), ["2d", "flower", "flower", "lemon"]);
    }

    #[test]
    fn every_preset_has_a_silhouette() {
        for preset in &PRESETS {
            let look = decode(&format!("etavatar:v2:{}:sky", preset.id));
            assert_eq!(look.preset, preset.id);
            assert!(SHAPES.iter().any(|s| s.id == look.shape), "{}", look.shape);
        }
    }
}
