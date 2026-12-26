# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/2.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.2.0 - 2026-12-19

### Added
- Added a `new()` method to `KeccakP1600`. This is equivalent to `default()`.

### Changed
- **Breaking:** `KeccakP1600` is no longer fieldless. Construct with
  `default()` or `new()` instead.
- `KeccakF1600` is now a type alias to `KeccakP1600` with the maximum number of rounds.
- Increased MSRV to `1.85`.
- Internal: Updated `keccak` dependency to version `0.2`.

## 0.1.0 - 2023-07-10

Initial release.
