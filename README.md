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

In 2D the whole body acts most of them out, each character in
its own way: a bear runs while `working`, a dog gallops, a lemon rolls.

- `sending`, `receiving`, `finished` and `waking` happen once, then the avatar rests. Raise
  `stateSeq` to play one again.
- `progress` fills the silhouette up to the `progress` prop (0 to 1) and celebrates at 1.
- `frozen`, and the system's reduced-motion setting, hold one pose of the state.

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
