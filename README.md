# Advent of Code 2026

Rust solutions, one crate per day (`day01`, `day02`, ...) in a single Cargo workspace.

## Setup

```sh
cp .env.example .env   # then paste your adventofcode.com `session` cookie
```

## Workflow

| Command                       | What it does                                                                |
| ----------------------------- | --------------------------------------------------------------------------- |
| `just init 1`                 | create `day01`, download `input.txt`, write the full puzzle into its README |
| `just run 1 [part]`           | run the solution                                                            |
| `just test 1`                 | run the day's tests                                                         |
| `just submit 1 1`             | run part 1 and submit its answer (or `just submit 1 1 12345`)               |
| `just readme 1`               | refresh the day's README (e.g. to pick up part 2)                           |
| `just art`                    | refresh the calendar below                                                  |

A correct submission refreshes the day's README and the calendar below.
