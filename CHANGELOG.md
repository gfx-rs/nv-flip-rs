# Changelog

All notable changes to this project will be documented in this file.

The format is loosely based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to cargo's version of [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Per Keep a Changelog there are 6 main categories of changes:

- Added
- Changed
- Deprecated
- Removed
- Fixed
- Security

#### Table of Contents

- [Unreleased](#unreleased)
- [v0.2.0](#v020)
- [v0.1.2](#v012)
- [v0.1.1](#v011)
- [v0.1.0](#v010)

## Unreleased

## v0.2.0

Released 2026-12-19

#### Breaking
- `flip` now takes the reference and test images by reference instead of consuming them. @stuartparmenter
- MSRV raised from 1.64 to 1.87. @stuartparmenter
- `nv-flip-sys`: the opaque FFI structs no longer derive `Copy` and `Clone` (bindings regenerated with bindgen 0.73). @stuartparmenter

#### Added
- HDR-FLIP support: `flip_hdr`, taking linear float images (`FlipImageRgbF32`), with `HdrFlipParameters`,
  `Tonemapper` (ACES, Hable, Reinhard) and `HdrFlipOutput`, which includes the per-pixel exposure map. @stuartparmenter
- `FlipImageRgbF32::compute_exposures` to get the exposure range HDR-FLIP would pick for a reference image. @stuartparmenter
- `viridis_lut`, upstream's colormap for visualizing the exposure map. @stuartparmenter

#### Changed
- Updated the bundled ꟻLIP library from v1.2 to v1.7 (NVlabs/flip@d3ab02a). LDR results are unchanged
  within test tolerances. @stuartparmenter
- Internal: Moved CI to Blacksmith runners. Forks keep the GitHub-hosted runners. @cwfitzgerald

#### Fixed
- `nv-flip-sys`: the published crate now includes ꟻLIP's BSD-3-Clause `LICENSE` file. @cwfitzgerald

## v0.1.2

Release 2023-07-15

#### Added
- Documentation on the color space FLIP works in.

#### Fixed
- Added `Send`/`Sync` for `FlipPool` and `FlipHistogram`

## v0.1.1

Release 2023-06-04

#### Fixed
- Minor documentation fixes

## v0.1.0

Released 2023-06-03

#### Added
- First release of `nv-flip` and `nv-flip-sys`.

## Diffs

- [Unreleased](https://github.com/gfx-rs/nv-flip-rs/compare/v0.2.0...HEAD)
- [v0.2.0](https://github.com/gfx-rs/nv-flip-rs/compare/v0.1.2...v0.2.0)
- [v0.1.2](https://github.com/gfx-rs/nv-flip-rs/compare/v0.1.1...v0.1.2)
- [v0.1.1](https://github.com/gfx-rs/nv-flip-rs/compare/v0.1.0...v0.1.1)
