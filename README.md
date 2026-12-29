# aoc2025

My solutions to [Advent of Code 2025](https://adventofcode.com/2025) in Rust. All twelve days, both parts.

This is a second playthrough. I solved these puzzles in 2025, deleted the code, and came back a year later to solve them
again as Rust practice. The aim was to learn the language, not to write the fastest or shortest solutions, so expect a
mix of styles as things improve from day to day.

The repository is archived: it's finished, and kept here for reference.

## Puzzle data is not included

Advent of Code [asks people not to share](https://adventofcode.com/about) puzzle text or inputs, so neither is in this
repository. To run the solutions, add your own files to a `data/` directory:

| File                                             | Contents                                |
| ------------------------------------------------ | --------------------------------------- |
| `data/dayNN_input.txt`                           | Your puzzle input                       |
| `data/dayNN_example.txt`                         | The example from the puzzle description |
| `data/day11_example1.txt`, `day11_example2.txt`  | Day 11 has one example for each part    |

The expected answers in the tests are for my inputs, so the `input` tests will fail with yours until you change them.

## Running

Each day is a module in `src/`, and its tests are the way to run it. The tests are marked `#[ignore]` because they need
the data files, so ask for them explicitly:

```sh
cargo nextest run --release --run-ignored all          # everything
cargo nextest run --release --run-ignored all day07    # one day
```

Plain `cargo test --release -- --ignored` works too. Use `--release`: day 10 part 2 takes several minutes even then.

## Notes on a few days

- **Day 9, part 2** checks that no edge of the shape cuts through a rectangle. It doesn't check that the rectangle is
  inside the shape, so a rectangle that exactly fills a notch would be accepted. That didn't affect my input.
- **Day 10, part 2** is a depth-first branch and bound search. It gets the right answer, slowly.
- **Day 12** settles every region in my input with two quick area checks. The backtracking packer is only needed for the
  example.

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
