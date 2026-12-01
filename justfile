set dotenv-load := true

aoc := "python3 scripts/aoc.py"

# list recipes
default:
    @just --list

# create crate dayNN, fetch its input and puzzle text into its README
init day:
    {{aoc}} init {{day}}

# (re)download the puzzle input
input day:
    {{aoc}} input {{day}}

# (re)download the full puzzle text into the day's README
readme day:
    {{aoc}} readme {{day}}

# run a day (release); optional part: `just run 1 2`
run day *part:
    {{aoc}} run {{day}} {{part}}

# run a day's tests
test day:
    {{aoc}} test {{day}}

# submit a part's answer (computed by the crate unless given); on success refreshes the day README and the root README art
submit day part answer="":
    {{aoc}} submit {{day}} {{part}} {{answer}}

# refresh the calendar ASCII art in the root README
art:
    {{aoc}} art
