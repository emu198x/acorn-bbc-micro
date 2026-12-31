# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.53.8](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-common-acorn-bbc-micro-v0.53.7...emu198x-common-acorn-bbc-micro-v0.53.8) - 2026-12-31

### Fixed

- play noise at the right speed on the BBC Micro

## [0.53.7](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-common-acorn-bbc-micro-v0.53.6...emu198x-common-acorn-bbc-micro-v0.53.7) - 2026-12-30

### Performance

- draw the BBC Micro's screen a run of characters at a time

## [0.53.6](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-common-acorn-bbc-micro-v0.53.5...emu198x-common-acorn-bbc-micro-v0.53.6) - 2026-12-29

### Performance

- halve the work the BBC Micro takes to emulate

## [0.53.5](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-common-acorn-bbc-micro-v0.53.4...emu198x-common-acorn-bbc-micro-v0.53.5) - 2026-12-16

### Fixed

- stop SAVE spoiling a tape's first block

## [0.53.4](https://github.com/emu198x/acorn-bbc-micro/compare/emu198x-common-acorn-bbc-micro-v0.53.3...emu198x-common-acorn-bbc-micro-v0.53.4) - 2026-12-12

### Added

- expose CPU bus activity for deterministic replay

### Fixed

- preserve unwind safety when tracing CPU bus activity

### Changed

- First release under the `emu198x-common-acorn-bbc-micro` name. Until now the crate was
  `common-acorn-bbc-micro`, versioned with the Emu198x suite and unpublished.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-acorn-bbc-micro-v0.2.0) - 2026-06-04

### Added

- BBC Micro renders MODE 7 — model the SAA5050 teletext generator
- 6502 group on the shared debug tools (8 machines + Atari 800XL)
- *(bbc)* operational parity — runtime crate, MCP server, shell-backed script
- *(acorn-bbc-micro)* port machine + binary + Acorn OS v1.2 bank-scan live

### Fixed

- BBC Micro boots to BASIC — wire the keyboard to System VIA PA7
- *(6502)* move items before the test module (clippy items_after_test_module)

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- clear remaining workspace clippy issues
