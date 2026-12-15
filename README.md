# etavatar

Native Rust 3D avatar engine & renderer packaged as an [nshm](https://nsh.dev/docs/nshm) for [NSH](https://nsh.dev).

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

## Repository layout

```text
Cargo.toml           etavatar nshm crate manifest
nsh.json             nshm manifest ({"nsh": ">=0.8"})
src/                 Rust 3D avatar engine, renderer, and NativeAvatar component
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
