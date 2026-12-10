# acorn-bbc-micro

The Acorn BBC Micro family: shared BBC wiring, the Model B, B+ and Master 128 boards, and the headless runtime.

| Crate | Registry |
|---|---|
| [`emu198x-common-acorn-bbc-micro`](crates/emu198x-common-acorn-bbc-micro) | [crates.io](https://crates.io/crates/emu198x-common-acorn-bbc-micro) |
| [`emu198x-machine-acorn-bbc-micro`](crates/emu198x-machine-acorn-bbc-micro) | [crates.io](https://crates.io/crates/emu198x-machine-acorn-bbc-micro) |
| [`emu198x-machine-acorn-bbc-micro-b-plus`](crates/emu198x-machine-acorn-bbc-micro-b-plus) | [crates.io](https://crates.io/crates/emu198x-machine-acorn-bbc-micro-b-plus) |
| [`emu198x-machine-acorn-bbc-master-128`](crates/emu198x-machine-acorn-bbc-master-128) | [crates.io](https://crates.io/crates/emu198x-machine-acorn-bbc-master-128) |
| [`emu198x-runtime-acorn-bbc-micro`](crates/emu198x-runtime-acorn-bbc-micro) | [crates.io](https://crates.io/crates/emu198x-runtime-acorn-bbc-micro) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Acorn BBC Micro binary and the browser fleet.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed GPL-2.0-or-later.
