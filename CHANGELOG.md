# Changelog

All notable changes to spanwise are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-25

### Added

- The portion 2.6.4 interface: `Interval` with every operator, property and method, the six
  constructors, `inf`, `Bound`, `iterate`, `IntervalDict`, `to_string`/`from_string`,
  `to_data`/`from_data`, `create_api` and `AbstractDiscreteInterval`, with the same module
  layout (`spanwise.const`, `.interval`, `.func`, `.io`, `.dict`, `.api`).
- A Rust core generic over bound comparison and subclass hooks: sorted atomics, linear-time
  union, intersection, complement and difference, binary-search containment, native keys for
  int, float and infinity bounds and Python comparisons for every other type.
- An `IntervalDict` that indexes its keys (binary search over owned atomics) and its values.
- Proof: portion's own test suite (246 tests) run in CI, 4,297 recorded behaviours, differential
  tests against portion, property tests and a fuzz target.
- Benchmarks against portion 2.6.4 on GitHub-hosted runners.

[Unreleased]: https://github.com/Avarok-Cybersecurity/spanwise/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/spanwise/releases/tag/v0.1.0
