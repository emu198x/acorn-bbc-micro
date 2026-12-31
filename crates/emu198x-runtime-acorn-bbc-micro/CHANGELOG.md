# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.3](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-runtime-acorn-bbc-micro-v0.54.2...emu198x-runtime-acorn-bbc-micro-v0.54.3) - 2026-12-31

### Fixed

- play noise at the right speed on the BBC Micro

## [0.54.2](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-runtime-acorn-bbc-micro-v0.54.1...emu198x-runtime-acorn-bbc-micro-v0.54.2) - 2026-12-30

### Dependencies

- updated the following local packages: emu198x-common-acorn-bbc-micro, emu198x-machine-acorn-bbc-master-128, emu198x-machine-acorn-bbc-micro, emu198x-machine-acorn-bbc-micro-b-plus

## [0.54.1](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-runtime-acorn-bbc-micro-v0.54.0...emu198x-runtime-acorn-bbc-micro-v0.54.1) - 2026-12-29

### Performance

- halve the work the BBC Micro takes to emulate

## [0.54.0](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-runtime-acorn-bbc-micro-v0.53.6...emu198x-runtime-acorn-bbc-micro-v0.54.0) - 2026-12-22

### Added

- [**breaking**] move the runtime to shell 0.45

## [0.53.6](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-runtime-acorn-bbc-micro-v0.53.5...emu198x-runtime-acorn-bbc-micro-v0.53.6) - 2026-12-22

### Added

- recognise the BBC's ROMs by checksum

## [0.53.5](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-runtime-acorn-bbc-micro-v0.53.4...emu198x-runtime-acorn-bbc-micro-v0.53.5) - 2026-12-16

### Fixed

- stop SAVE spoiling a tape's first block

## [0.53.4](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-runtime-acorn-bbc-micro-v0.53.3...emu198x-runtime-acorn-bbc-micro-v0.53.4) - 2026-12-12

### Added

- expose CPU bus activity for deterministic replay

### Changed

- First release under the `emu198x-runtime-acorn-bbc-micro` name. Until now the crate was
  `runtime-acorn-bbc-micro`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/runtime-acorn-bbc-micro-v0.2.0) - 2026-06-04

### Added

- BBC Micro renders MODE 7 — model the SAA5050 teletext generator
- 6502 group on the shared debug tools (8 machines + Atari 800XL)
- *(bbc)* operational parity — runtime crate, MCP server, shell-backed script

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- workspace clippy autofix sweep
