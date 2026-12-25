# etavatar

Native Rust avatar engine & renderer, solid (3D) and flat (2D), packaged as an [nshm](https://nsh.dev/docs/nshm) for [NSH](https://nsh.dev).

## Installation

Add `etavatar` to an NSH app from GitHub:

```sh
nsh add github:0xfe-project/etavatar
```

Then import `NativeAvatar` from `'etavatar'`:

```tsx
import { NativeAvatar } from 'etavatar';

<NativeAvatar
  mode="3d"
  preset="sunee"
  color="coral"
  state="idle"
  stateSeq={0}
  progress={0}
  face=""
  gesture=""
  gestureSeq={0}
  size={240}
  frozen={false}
  compact={false}
  draggable={true}
  followPointer={true}
  handover={true}
/>;
```

### States

`state` is one of `Avatars.states()`. The whole body acts most of them out, flat and solid alike, each
character in its own way: a bear runs while `working`, a dog gallops, a lemon rolls.

- `streaming` lets words out of the mouth: the dog's snout, the hen's beak and the frog's wide jaw turn to
  the side for it, and a face without a mouth opens on its right.
- `blocked` runs into a wall, shoves it, slumps and tries again.
- `sending`, `receiving`, `finished` and `waking` happen once, then the avatar rests. Raise
  `stateSeq` to play one again.
- `progress` fills the body up to the `progress` prop (0 to 1) and celebrates at 1.
- `frozen`, and the system's reduced-motion setting, hold one pose of the state.

### Picking an avatar

`Avatars` lists what there is to pick from and reads and writes the seed a look is kept as:

```tsx
import { Avatars } from 'etavatar';

Avatars.shapes(); // 2D presets: ['claude', 'circle', …]
Avatars.presets(); // 3D presets: ['sunee', 'strobi', …]
Avatars.colors(); // [{ id: 'coral', hex: '#E67E58' }, …]
Avatars.encode('2d', 'dog', 'sky'); // 'etavatar:v3:dog:sky'
Avatars.decode('etavatar:v3:dog:sky'); // { mode: '2d', preset: 'dog', shape: 'dog', color: 'sky' }
Avatars.decode('any other text'); // always the same flat look for the same text
```

## Repository layout

```text
Cargo.toml           etavatar nshm crate manifest
nsh.json             nshm manifest ({"nsh": ">=0.8"})
src/                 Rust avatar engine, renderers, and NativeAvatar component
example/             Interactive playground app ("etavatar": { "path": ".." })
├── App.tsx          Playground entry
├── App.test.tsx     Headless UI test
├── nsh.json         Playground NSH manifest
└── src/             Playground presets, states, and Etavatar wrapper
```

## Development

### Native crate (repo root)

```sh
cargo test                     # Run Rust unit tests
cargo run --release --bin bench # Run headless + painter benchmark
```

### Playground (`example/`)

```sh
cd example
nsh run                        # Run the playground (--target web, macos, linux, windows, ios, android, gpui)
nsh check                      # Type-check TSX against generated declarations
nsh test                       # Run headless UI tests (App.test.tsx)
nsh package --target web       # Build static web bundle (.nsh/out/etavatar)
```
