# Advent of Code 2026

Rust solutions, one crate per day (`day01`, `day02`, ...) in a single Cargo workspace.

Puzzles are at [adventofcode.com/2026](https://adventofcode.com/2026). Advent of Code asks people not to
republish puzzle text or inputs, so neither is in this repository.

## Requirements

- A recent stable Rust (tested with 1.100); `cargo fmt` needs nightly, see `.rustfmt.toml`
- An x86-64 CPU (some days use x86 intrinsics)
- [`just`](https://github.com/casey/just) and Python 3 for the workflow below

## Setup

```sh
cp .env.example .env   # then paste your adventofcode.com `session` cookie
```

## Workflow

| Command                  | What it does                                                       |
| ------------------------ | ------------------------------------------------------------------ |
| `just init 1`            | create `day01` and download `input.txt` and `puzzle.md`            |
| `just run 1 [part]`      | run the solution                                                   |
| `just test 1`            | run the day's tests                                                |
| `just submit 1 1`        | run part 1 and submit its answer (or `just submit 1 1 12345`)      |
| `just puzzle 1`          | refresh `day01/puzzle.md` (e.g. to pick up part 2)                 |
| `just art`               | download your calendar into `calendar.md`                          |

A correct submission refreshes `puzzle.md` and `calendar.md`. `input.txt`, `puzzle.md` and `calendar.md`
are all gitignored, so run `just input 1` to fetch your own input after cloning.

## License

[MIT](LICENSE)
