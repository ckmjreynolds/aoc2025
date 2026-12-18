# Contributing

Thanks for your interest in contributing to `aoc2025`!

## How decisions are made (technical merit)

All discussions and changes are evaluated on technical merit: correctness, tests,
clarity, performance, API design, maintainability, and documentation. Decisions
are not based on who proposes a change. Please keep threads focused on the work
at hand and support claims with evidence (tests, benchmarks, minimal repros, or
references).

## Repository layout

- `src/`: the library.
- `tests/`: tests that use only the public API.
- `benches/`: Divan benchmarks.
- `docs/rust-guidelines.txt`: the coding guidelines this project follows.

Package metadata, dependency versions, and lints live in `Cargo.toml`.

## Setup

You need [rustup](https://rustup.rs) and these toolchains and tools:

```sh
rustup toolchain install stable nightly
rustup toolchain install 1.100                   # the MSRV: `rust-version` in Cargo.toml
rustup component add llvm-tools-preview --toolchain nightly
cargo install --locked cargo-nextest cargo-llvm-cov cargo-deny
cargo install --locked cargo-outdated bacon      # optional
cargo install --locked cargo-codspeed            # optional: only CI needs it
```

## Checking your change

Run `./build.sh` before opening a pull request. CI runs the same script, one step
per job, so a clean local run means CI will pass the same checks. You can also run
single steps:

```sh
./build.sh lint doc       # clippy and rustdoc, warnings are errors
./build.sh test           # nextest + doctests on stable
./build.sh test beta      # ... or on another toolchain
./build.sh cov            # instrumented test run, writes lcov.info
./coverage.sh             # open the HTML coverage report from the last run
./build.sh bench          # Divan benchmarks, wall-clock (not part of the default run)
```

The full list of steps is at the top of `build.sh`. For a watch loop, run `bacon`:
`t` runs nextest, `T` runs the doctests.

## Benchmarks

Benchmarks live in `benches/` and use [Divan](https://docs.rs/divan) (through
`codspeed-divan-compat`, imported as `divan`). Local runs measure wall-clock time; in CI,
[CodSpeed](https://codspeed.io) runs them on every PR and flags regressions against `main`.

Benches are separate crates and only see the public API. To benchmark crate internals, add a
wrapper function to `aoc2025::__bench` in `src/lib.rs` (compiled only with the `bench` feature),
and give each `[[bench]]` target `required-features = ["bench"]`.

## What we look for

### Correctness and tests

- Bug fixes include a regression test when reasonable.
- New behavior comes with tests for its edge cases.
- Prefer property tests (`proptest`) where an invariant can be stated.
- Tests that only use the public API go under `tests/`, not in `mod tests`.
- Tests check behavior, not restated constants or a copy of the implementation.

### Style and lints

- Formatting is enforced by `rustfmt`, and clippy warnings are errors.
- The lint set in `Cargo.toml` follows the guidelines. Project-specific changes go
  only under the "custom opt-outs / opt-ins" markers, each with a reason.
- Override a lint locally with `#[expect(..., reason = "...")]`, not `#[allow]`.
- `unsafe` code is forbidden.

### Performance

Performance matters:

- Avoid unnecessary allocations and cloning.
- Prefer iterator-friendly APIs when possible.
- If you change algorithms or invariants, include benchmarks or reasoning. For
  profiling, build with `cargo build --profile profiling` (release plus debug info).

### Public API

- Changes to the public API should be clearly motivated and documented.
- Every public item has documentation; consider adding an example.

## Commit and PR guidance

- Keep PRs focused (one logical change).
- Include a clear description:
  - What changed and why
  - How it was tested
  - Any trade-offs

## Release-related changes

If your PR is intended to ship in the next release, please also:

- Note whether it is breaking/change/add/fix/perf/docs.
- Add an entry under `[Unreleased]` in `CHANGELOG.md`.

## Security issues

Please do not open public issues for security vulnerabilities. Follow the instructions in `SECURITY.md`.
